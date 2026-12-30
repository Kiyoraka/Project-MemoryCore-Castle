//! What came once (a message, an event, a follow-up) while its job had no room waits here for its turn, in memory
//! only. A pause, automations switched off, a sleeping computer or a closed Castle lets go of it: nothing from before
//! starts afterwards. A file waits in its folder instead (watch.rs), and a schedule by staying due.
use super::runner::{self, Launch};
use super::*;
use std::collections::{HashSet, VecDeque};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::MutexGuard;

/// Who hears how it went in the end.
#[derive(Clone, Debug, PartialEq)]
pub enum Told {
    /// The room, when it could not start.
    Room,
    /// The history of the run this one follows, and the job that was to follow.
    Parent(u64, u64),
    /// The calendar's own record of this start.
    Calendar(u64),
}
struct Waiting {
    id: u64,
    cause: &'static str,
    payload: Value,
    job: Value,
    told: Told,
    /// Too late to start after this moment (milliseconds).
    until: Option<i64>,
}
const MOST: usize = 50;
/// The runner looks every 15 seconds: a longer silence means the computer slept.
const SLEPT_MS: i64 = 120_000;
const LET_GO: &str = "Automations were paused or the computer slept before its turn came.";
const TOO_LATE: &str = "Its job was busy until it was too late to start.";

struct Line {
    items: VecDeque<Waiting>,
    /// How many times the line was let go.
    let_go: u64,
    /// Let go, with someone still to be told.
    dropped: Vec<Waiting>,
}
impl Line {
    const fn new() -> Line {
        Line { items: VecDeque::new(), let_go: 0, dropped: Vec::new() }
    }
    fn push(&mut self, w: Waiting) -> Result<(), String> {
        if self.items.len() >= MOST {
            return Err("Too much is waiting for a job to finish; the newest was left out.".into());
        }
        self.items.push_back(w);
        Ok(())
    }
    fn drop_all(&mut self, items: impl IntoIterator<Item = Waiting>) {
        self.dropped.extend(items.into_iter().filter(|w| w.told != Told::Room));
    }
    fn discard(&mut self) {
        self.let_go += 1;
        let items = std::mem::take(&mut self.items);
        self.drop_all(items);
    }
    /// What still waits goes back in front of what came meanwhile, unless the line was let go in between.
    fn put_back(&mut self, mut left: VecDeque<Waiting>, let_go: u64) {
        if self.let_go == let_go {
            left.append(&mut self.items);
            self.items = left;
        } else {
            self.drop_all(left);
        }
    }
}
static LINE: Mutex<Line> = Mutex::new(Line::new());
fn line() -> MutexGuard<'static, Line> {
    LINE.lock().unwrap_or_else(|p| p.into_inner())
}
/// When the runner last looked.
static LOOKED: AtomicI64 = AtomicI64::new(0);

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}
fn slept(last: i64, now: i64) -> bool {
    last != 0 && (now < last || now - last > SLEPT_MS)
}
pub fn discard() {
    line().discard();
}
/// The runner is awake: it says so every 15 seconds, whether or not the database answers.
pub fn awake() {
    let now = now_ms();
    if slept(LOOKED.swap(now, Ordering::AcqRel), now) {
        discard();
    }
}

/// Starts a job for something that happened once. With no room for it now it waits its turn (`Later`), and `told`
/// hears how it went; any other answer is the caller's to tell. It may wait at most `wait_s` seconds, if given.
pub fn launch(app: &AppHandle, id: u64, cause: &'static str, payload: Value, job: &Value, told: Told, wait_s: Option<i64>) -> Result<Launch, String> {
    // behind what already waits for the same job
    let (ahead, let_go) = {
        let l = line();
        (l.items.iter().any(|w| w.id == id), l.let_go)
    };
    let went = if ahead { Launch::Later(runner::BUSY) } else { runner::try_launch(app, id, cause, payload.clone(), Some(job))? };
    if matches!(went, Launch::Later(_)) {
        let mut l = line();
        // paused while it was being tried: it does not wait for the time after
        if l.let_go != let_go {
            return Err(LET_GO.into());
        }
        l.push(Waiting { id, cause, payload, job: job.clone(), told, until: wait_s.map(|s| now_ms() + s * 1000) })?;
    }
    Ok(went)
}

/// Gives what waits a try, oldest first, and keeps what still has no room.
pub fn start(app: &AppHandle) {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|p| p.into_inner());
    if slept(LOOKED.load(Ordering::Acquire), now_ms()) {
        discard();
    }
    {
        let l = line();
        if l.items.is_empty() && l.dropped.is_empty() {
            return;
        }
    }
    if connection(&app.state::<SettingsStore>()).is_err() {
        return;
    }
    let (items, let_go, dropped) = {
        let mut l = line();
        (std::mem::take(&mut l.items), l.let_go, std::mem::take(&mut l.dropped))
    };
    for w in &dropped {
        tell(app, w, Err(LET_GO.into()));
    }
    let left = pass(items, now_ms, || line().let_go == let_go, |w| runner::try_launch(app, w.id, w.cause, w.payload.clone(), Some(&w.job)), |w, went| tell(app, w, went));
    line().put_back(left, let_go);
}

/// One pass over the line. It stops trying when the line was let go, or when the database does not answer: what is
/// left then stays as it is. One job's things keep their order.
fn pass(items: VecDeque<Waiting>, now: impl Fn() -> i64, still: impl Fn() -> bool, mut try_one: impl FnMut(&Waiting) -> Result<Launch, String>, mut tell: impl FnMut(&Waiting, Result<Launch, String>)) -> VecDeque<Waiting> {
    let mut left = VecDeque::new();
    let mut busy = HashSet::new();
    let mut halt = false;
    for w in items {
        if w.until.is_some_and(|t| now() > t) {
            tell(&w, Err(TOO_LATE.into()));
            continue;
        }
        halt = halt || !still();
        if halt || busy.contains(&w.id) {
            left.push_back(w);
            continue;
        }
        match try_one(&w) {
            Ok(Launch::Later(why)) => {
                halt = why == runner::UNREAD;
                busy.insert(w.id);
                left.push_back(w);
            }
            went => tell(&w, went),
        }
    }
    left
}

fn tell(app: &AppHandle, w: &Waiting, went: Result<Launch, String>) {
    match &w.told {
        Told::Room => {
            if let Err(e) = went {
                if w.cause == "message" { triggers::trouble(e) } else { events::trouble(e) }
            }
        }
        Told::Parent(run, target) => chains::settled(app, *run, *target, went),
        Told::Calendar(row) => {
            if let Ok(mut c) = connection(&app.state::<SettingsStore>()) {
                crate::calendar::link::settled(&mut c, *row, &went);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn one(id: u64, told: Told) -> Waiting {
        Waiting { id, cause: "event", payload: json!({}), job: json!({}), told, until: None }
    }
    fn ids(items: &VecDeque<Waiting>) -> Vec<u64> {
        items.iter().map(|w| w.id).collect()
    }

    #[test]
    fn a_pass_starts_what_it_can_and_keeps_each_jobs_order() {
        let items: VecDeque<_> = [1, 2, 1, 3].map(|id| one(id, Told::Room)).into();
        let (mut tried, mut told) = (vec![], vec![]);
        let left = pass(items, || 0, || true, |w| { tried.push(w.id); Ok(if w.id == 1 { Launch::Later(runner::BUSY) } else { Launch::Started(9) }) }, |w, _| told.push(w.id));
        assert_eq!((ids(&left), tried, told), (vec![1, 1], vec![1, 2, 3], vec![2, 3]), "the second one of a busy job is not tried before the first");
    }

    #[test]
    fn a_silent_database_or_a_pause_in_the_middle_loses_nothing_and_starts_nothing_more() {
        let items = || [1, 2, 3].map(|id| one(id, Told::Room)).into();
        let left = pass(items(), || 0, || true, |w| Ok(if w.id == 1 { Launch::Started(9) } else { Launch::Later(runner::UNREAD) }), |_, _| {});
        assert_eq!(ids(&left), [2, 3]);
        let tried = std::cell::Cell::new(0);
        let left = pass(items(), || 0, || tried.get() == 0, |_| { tried.set(tried.get() + 1); Ok(Launch::Started(9)) }, |_, _| {});
        assert_eq!((ids(&left), tried.get()), (vec![2, 3], 1));
        // a refusal is told, and is not tried again
        let mut told = vec![];
        let left = pass(items(), || 0, || true, |_| Err("The job changed.".into()), |w, went| told.push((w.id, went.is_err())));
        assert!(left.is_empty() && told == [(1, true), (2, true), (3, true)]);
    }

    #[test]
    fn what_waited_too_long_is_told_so_and_never_starts() {
        let mut late = one(1, Told::Calendar(5));
        late.until = Some(100);
        let mut told = vec![];
        let left = pass([late].into(), || 101, || true, |_| panic!("too late to try"), |_, went| told.push(went));
        assert!(left.is_empty() && told == [Err(TOO_LATE.to_string())]);
    }

    #[test]
    fn the_line_has_an_end_and_a_pause_lets_go_of_it_also_in_the_middle_of_a_pass() {
        let mut l = Line::new();
        for id in 0..MOST as u64 {
            l.push(one(id, Told::Room)).unwrap();
        }
        assert!(l.push(one(99, Told::Room)).is_err());
        let (taken, let_go) = (std::mem::take(&mut l.items), l.let_go);
        l.push(one(77, Told::Room)).unwrap();
        l.put_back(taken, let_go);
        assert_eq!((l.items.len(), l.items[0].id, l.items[MOST].id), (MOST + 1, 0, 77), "what came meanwhile stands behind");
        let mut taken = std::mem::take(&mut l.items);
        taken.push_back(one(5, Told::Parent(1, 2)));
        l.push(one(6, Told::Calendar(3))).unwrap();
        l.discard();
        l.put_back(taken, let_go);
        assert!(l.items.is_empty());
        assert_eq!(l.dropped.iter().map(|w| w.id).collect::<Vec<_>>(), [6, 5], "the calendar and the parent run hear of it");
    }

    #[test]
    fn a_long_silence_is_a_sleep_and_the_first_look_is_not() {
        assert!(!slept(0, 9_000_000) && !slept(1_000, 16_000) && !slept(1_000, 61_000));
        assert!(slept(1_000, 200_000) && slept(200_000, 1_000));
    }
}
