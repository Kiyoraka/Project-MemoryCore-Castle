use super::*;
use mysql::prelude::Queryable;
use std::time::{Duration, Instant};
pub fn room_capacity(ids: &BTreeSet<u64>, id: u64) -> bool {
    ids.len() < 2 && !ids.contains(&id)
}
/// Caller holds Running.0, shared by startup recovery and every launch.
pub(super) fn recover_once(c: &mut Conn, state: &Running) -> Result<(), String> {
    let mut recovered = state.1.lock().map_err(|_| "Recovery state unavailable.")?;
    if !*recovered {
        store::recover(c)?;
        *recovered = true;
    }
    Ok(())
}
fn begin_run(c: &mut Conn, j: &Value, cause: &str) -> Result<u64, String> {
    if cause == "schedule" {
        store::begin_scheduled(c, j)
    } else {
        store::begin(c, j["id"].as_u64().ok_or("Missing job id.")?, cause)
    }
}
struct ActiveRun(AppHandle, u64);
impl Drop for ActiveRun {
    fn drop(&mut self) {
        self.0
            .state::<Running>()
            .0
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(&self.1);
    }
}
/// What came of a start.
#[derive(Debug, PartialEq)]
pub enum Launch {
    Started(u64),
    /// Written in the history as skipped, with the reason.
    Skipped(u64, &'static str),
    /// Nothing was written: the caller tries again.
    Later(&'static str),
}
impl Launch {
    /// The run in the history, whichever way it went.
    fn run(self) -> Option<u64> {
        match self {
            Launch::Started(run) | Launch::Skipped(run, _) => Some(run),
            Launch::Later(_) => None,
        }
    }
}
pub const BUSY: &str = "A job is already running or both run slots are occupied.";
pub const HOURLY: &str = "Hourly run limit reached.";
pub const UNREAD: &str = "The memory database did not answer.";
/// Something that happened once is not written off because the database was silent for a moment: it is tried again.
fn unread(cause: &str, e: String) -> Result<Launch, String> {
    if cause != "schedule" && waits(cause, false) { Ok(Launch::Later(UNREAD)) } else { Err(e) }
}
/// Whether a start that finds no room is tried again instead of being written off. What happened once (a file, a
/// message, an event, a follow-up) waits its turn. A time waits for a free slot, but not for its own job still at work:
/// that one simply comes round again. Run now and a web request are answered at once.
fn waits(cause: &str, own_running: bool) -> bool {
    match cause {
        "file" | "message" | "event" | "chain" => true,
        "schedule" => !own_running,
        _ => false,
    }
}
/// Whether a job is still the one that was read a moment ago. What changes as it runs is not a change of the job.
fn same_job(a: &Value, b: &Value) -> bool {
    let fixed = |j: &Value| {
        let mut j = j.clone();
        if let Some(o) = j.as_object_mut() {
            o.remove("lastStatus");
            o.remove("nextRun");
        }
        j
    };
    fixed(a) == fixed(b)
}
pub fn launch(app: &AppHandle, id: u64, cause: &str) -> Result<Launch, String> {
    let payload = json!({"cause":cause,"time":schedule::stamp(chrono::Local::now()),"text":if cause == "test" {"Sample invoice message"} else {""}});
    try_launch(app, id, cause, payload, None)
}
/// Starts a job a person or the companion asked for by hand: a run in the history, whichever way it went.
pub fn launch_now(app: &AppHandle, id: u64, cause: &str) -> Result<u64, String> {
    launch(app, id, cause)?.run().ok_or_else(|| BUSY.to_string())
}
pub fn try_launch(
    app: &AppHandle,
    id: u64,
    cause: &str,
    payload: Value,
    expected: Option<&Value>,
) -> Result<Launch, String> {
    let state = app.state::<Running>();
    let mut active = state.0.lock().unwrap();
    if !allowed(&app.state::<SettingsStore>().get()) {
        return Err("Automations are off or paused.".into());
    }
    let read = connection(&app.state::<SettingsStore>()).and_then(|mut c| {
        recover_once(&mut c, &state)?;
        let jobs = store::list(&mut c)?;
        Ok((c, jobs))
    });
    let (mut c, jobs) = match read {
        Ok(read) => read,
        Err(e) => return unread(cause, e),
    };
    let j = jobs.into_iter().find(|j| j["id"].as_u64() == Some(id)).ok_or("That job no longer exists.")?;
    if j["state"] != "active" {
        return Err("Only approved active jobs may run.".into());
    }
    validate(&j)?;
    if matches!(cause, "message" | "file" | "webhook" | "event")
        && (j["enabled"] != 1 || j["triggerKind"] != cause || !expected.is_some_and(|e| same_job(e, &j)))
    {
        return Err(format!(
            "The {cause} job changed or was switched off before it started."
        ));
    }
    let payload = chains::payload(payload, id, cause, &j);
    if cause == "chain" {
        if j["enabled"] != 1 || !expected.is_some_and(|e| same_job(e, &j)) {
            return Err("Follow-up changed or was disabled.".into());
        }
        let mut origin = payload.clone();
        origin["_chain"]
            .as_array_mut()
            .ok_or("Missing chain path.")?
            .pop();
        chains::guard(&origin, id, &j)?;
    }
    if !room_capacity(&active, id) {
        if waits(cause, active.contains(&id)) {
            return Ok(Launch::Later(BUSY));
        }
        let run = begin_run(&mut c, &j, cause)?;
        store::finish(
            &mut c,
            run,
            "skipped",
            "",
            Some(BUSY),
            json!([]),
        )?;
        return Ok(Launch::Skipped(run, BUSY));
    }
    let recent:Result<Option<u64>,_>=c.exec_first("SELECT COUNT(*) FROM automation_runs WHERE job_id=? AND started_at>DATE_SUB(NOW(),INTERVAL 1 HOUR) AND status NOT IN ('skipped','cancelled')",(id,));
    let Ok(recent) = recent else { return unread(cause, "Run limit could not be checked.".into()) };
    if recent.unwrap_or(0) >= j["policy"]["rate_per_hour"].as_u64().unwrap_or(6) {
        // the file is still in its folder: it comes up again when the hour allows
        if cause == "file" {
            return Ok(Launch::Later(HOURLY));
        }
        let run = begin_run(&mut c, &j, cause)?;
        store::finish(
            &mut c,
            run,
            "skipped",
            "",
            Some(HOURLY),
            json!([]),
        )?;
        return Ok(Launch::Skipped(run, HOURLY));
    }
    let run = match begin_run(&mut c, &j, cause) {
        Ok(run) => run,
        Err(e) => return unread(cause, e),
    };
    active.insert(id);
    drop(active);
    let app = app.clone();
    let test = cause == "test";
    std::thread::spawn(move || {
        let active_guard = ActiveRun(app.clone(), id);
        let mut attempt = 0;
        let retries = j["policy"]["retries"].as_u64().unwrap_or(0);
        let result = loop {
            if !allowed(&app.state::<SettingsStore>().get()) {
                break actions::Report {
                    status: "cancelled",
                    output: String::new(),
                    error: Some("Cancelled: automations paused or switched off.".into()),
                };
            }
            let result = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                actions::perform(&app, &j, run, &payload)
            })) {
                Ok(result) => result,
                Err(_) => {
                    break actions::Report {
                        status: "failed",
                        output: String::new(),
                        error: Some("The action stopped unexpectedly. It was not repeated.".into()),
                    }
                }
            };
            if result.status == "ok" || attempt >= retries {
                break result;
            }
            let until = Instant::now() + Duration::from_secs([60, 300, 900][attempt as usize]);
            attempt += 1;
            while Instant::now() < until && allowed(&app.state::<SettingsStore>().get()) {
                std::thread::sleep(Duration::from_secs(1));
            }
        };
        let actions::Report {
            status,
            output,
            error,
        } = result;
        let mut pending = Some(health::Pending::new(&app));
        // Persist before delivery. Failed persistence must never look like a completed job.
        loop {
            if let Ok(mut c) = connection(&app.state::<SettingsStore>()) {
                if store::finish(&mut c, run, status, &output, error.as_deref(), json!([])).is_ok()
                {
                    drop(pending.take());
                    let delivered = deliver::all(
                        &app,
                        &mut c,
                        &j,
                        run,
                        status,
                        error.as_deref().unwrap_or(&output),
                        test,
                    );
                    let _ = c.exec_drop(
                        "UPDATE automation_runs SET delivered=? WHERE id=?",
                        (delivered.to_string(), run),
                    );
                    break;
                }
            }
            std::thread::sleep(Duration::from_secs(15));
        }
        drop(active_guard);
        if !test && allowed(&app.state::<SettingsStore>().get()) {
            // what came while this job ran goes first; its follow-up stands behind it
            waiting::start(&app);
            chains::follow(&app, &j, run, status, &payload);
        }
    });
    Ok(Launch::Started(run))
}
pub fn due(j: &Value, now: &str) -> bool {
    j["triggerKind"].as_str().unwrap_or("schedule") == "schedule"
        && j["enabled"].as_i64() == Some(1)
        && j["state"] == "active"
        && j["nextRun"].as_str().is_some_and(|t| t <= now)
}
pub fn missed_skip(interrupted: bool, missed: &str) -> bool {
    interrupted && missed != "run_once"
}
/// Skip at most one missed occurrence. A resumed run-once job uses the same atomic claim.
pub(super) fn skip_missed(c: &mut Conn, j: &Value, reason: Option<&str>) -> Result<bool, String> {
    if missed_skip(
        reason.is_some(),
        j["policy"]["missed"].as_str().unwrap_or("skip"),
    ) {
        let run = store::begin_scheduled(c, j)?;
        store::finish(
            c,
            run,
            "skipped",
            "",
            Some(&format!(
                "Missed while the runner was unavailable: {}.",
                reason.unwrap()
            )),
            json!([]),
        )?;
        return Ok(true);
    }
    Ok(false)
}
pub fn start(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let mut recovered = false;
        let mut continuity = health::Continuity::default();
        let mut retention = Instant::now() - Duration::from_secs(86400);
        loop {
            waiting::awake();
            let h = app.state::<health::Health>();
            if let Some(reason) = h.take_interruption() {
                continuity.interrupted(reason);
            }
            let interruption = continuity.tick(chrono::Utc::now().timestamp_millis());
            h.beat(chrono::Utc::now().timestamp_millis());
            if !allowed(&app.state::<SettingsStore>().get()) {
                continuity.interrupted("Automations were off or paused");
            } else {
                let scan = (|| -> Result<(), String> {
                    let mut c = connection(&app.state::<SettingsStore>())?;
                    h.database(true, None);
                    if !recovered {
                        let state = app.state::<Running>();
                        let _active = state.0.lock().unwrap();
                        recover_once(&mut c, &state)?;
                        recovered = true;
                    }
                    let jobs = store::list(&mut c)?;
                    companion::requests(&app, &mut c);
                    let now = schedule::stamp(chrono::Local::now());
                    let mut problems = Vec::new();
                    let mut paused = false;
                    for j in jobs {
                        if !allowed(&app.state::<SettingsStore>().get()) {
                            continuity.interrupted("Automations were off or paused");
                            paused = true;
                            break;
                        }
                        if !due(&j, &now) {
                            continue;
                        }
                        let result = skip_missed(&mut c, &j, interruption).and_then(|skip| {
                            if skip {
                                Ok(())
                            } else {
                                launch(&app, j["id"].as_u64().ok_or("Missing job id.")?, "schedule")
                                    .map(|_| ())
                            }
                        });
                        if let Err(e) = result {
                            problems.push(e);
                        }
                    }
                    if !paused {
                        waiting::start(&app);
                        if problems.is_empty() {
                            if let Some(reason) = interruption {
                                h.interruption(reason);
                            }
                            continuity.scanned();
                        } else {
                            continuity.interrupted("A schedule check failed");
                        }
                    }
                    h.scan((!problems.is_empty()).then(|| problems.join(" ")));
                    if retention.elapsed() >= Duration::from_secs(86400) {
                        store::retain(&mut c)?;
                        c.query_drop("DELETE FROM automation_messages WHERE created_at<DATE_SUB(NOW(),INTERVAL 30 DAY)").map_err(|_|"Message receipt retention failed.")?;
                        retention = Instant::now();
                    }
                    Ok(())
                })();
                if let Err(problem) = scan {
                    h.database(false, Some(problem));
                    continuity.interrupted("Database was unavailable");
                }
            }
            let _ = app.emit("castle://automations", json!({"health":true}));
            // CALENDAR's reminders ride this tick but never depend on automations being on or paused.
            crate::calendar::notices::tick(&app);
            crate::calendar::subscriptions::tick(&app);
            std::thread::sleep(Duration::from_secs(15));
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_happened_once_waits_and_a_press_is_answered_at_once() {
        for cause in ["file", "message", "event", "chain"] {
            assert!(waits(cause, true) && waits(cause, false), "{cause}");
        }
        assert!(waits("schedule", false), "both slots taken by others: its time still counts");
        assert!(!waits("schedule", true), "its own last run is not finished: it comes round again");
        for cause in ["manual", "test", "webhook"] {
            assert!(!waits(cause, true) && !waits(cause, false), "{cause}");
            assert!(unread(cause, "x".into()).is_err(), "{cause} is told");
        }
        assert_eq!(unread("message", "x".into()), Ok(Launch::Later(UNREAD)), "a silent database loses no message");
        assert!(unread("schedule", "x".into()).is_err(), "the runner shows it, and the time stays due");
    }
    #[test]
    fn a_job_that_ran_is_still_the_same_job() {
        let j = json!({"id":1,"name":"A","enabled":1,"action":{"kind":"castle"},"lastStatus":null,"nextRun":null});
        let mut ran = j.clone();
        ran["lastStatus"] = json!("running");
        ran["nextRun"] = json!("2026-12-30 08:00:00");
        assert!(same_job(&j, &ran));
        for (key, value) in [("enabled", json!(0)), ("name", json!("B")), ("action", json!({"kind":"command"}))] {
            let mut other = ran.clone();
            other[key] = value;
            assert!(!same_job(&j, &other), "{key}");
        }
    }
    #[test]
    fn concurrency_and_same_job() {
        let mut ids = BTreeSet::new();
        assert!(room_capacity(&ids, 1));
        ids.insert(1);
        assert!(!room_capacity(&ids, 1));
        assert!(room_capacity(&ids, 2));
        ids.insert(2);
        assert!(!room_capacity(&ids, 3));
    }
    #[test]
    fn missed_runs_never_replay_every_occurrence() {
        assert!(missed_skip(true, "skip"));
        assert!(!missed_skip(true, "run_once"));
        assert!(!missed_skip(false, "skip"));
    }
}

#[cfg(test)]
mod selection_tests {
    use super::*;
    #[test]
    fn only_enabled_approved_due_schedules_run() {
        let mut j = json!({"enabled":1,"state":"active","nextRun":"2026-11-21 08:00:00"});
        assert!(due(&j, "2026-11-21 09:00:00"));
        assert!(!due(&j, "2026-11-20 09:00:00"));
        j["state"] = json!("proposed");
        assert!(!due(&j, "2026-11-21 09:00:00"));
        j["state"] = json!("active");
        j["enabled"] = json!(0);
        assert!(!due(&j, "2026-11-21 09:00:00"));
    }
}
#[cfg(test)]
mod reliability_tests {
    use super::*;
    #[test]
    #[ignore]
    fn live_interruption_policy_and_atomic_schedule_claims() {
        let cfg = std::env::var("CASTLE_TEST_DB").expect("CASTLE_TEST_DB=port:admin:password");
        let mut b = cfg.splitn(3, ':');
        let port = b.next().unwrap().parse().unwrap();
        let user = b.next().unwrap();
        let pw = b.next().unwrap_or("");
        let access = crate::memdb::provision(
            port,
            user,
            pw,
            &format!("Phase8 Test {}", std::process::id()),
        )
        .unwrap();
        eprintln!(
            "Owned fixture: database={}, user={}",
            access.name, access.user
        );
        let mut c = crate::memdb::open(&access).unwrap();
        let mut skip = json!({"name":"Skip after interruption","enabled":true,"trigger":{"every_minutes":1},"action":{"kind":"castle","action":"check_database"},"delivery":[],"policy":{"missed":"skip"}});
        let id = store::save(&mut c, &skip).unwrap();
        skip["id"] = json!(id);
        store::save(&mut c, &skip).unwrap();
        c.exec_drop(
            "UPDATE automation_jobs SET next_run_at=DATE_SUB(NOW(),INTERVAL 10 MINUTE) WHERE id=?",
            (id,),
        )
        .unwrap();
        let due = store::get(&mut c, id).unwrap();
        let run = store::begin(&mut c, id, "event").unwrap();
        let ran = store::get(&mut c, id).unwrap();
        assert!(ran != due && same_job(&ran, &due), "a run at work does not make it another job");
        store::finish(&mut c, run, "ok", "", None, json!([])).unwrap();
        assert!(skip_missed(&mut c, &due, Some("Database was unavailable")).unwrap());
        assert_eq!(store::runs(&mut c, id).unwrap()[0]["status"], "skipped");
        assert!(store::begin_scheduled(&mut c, &due).is_err());
        let mut once = skip.clone();
        once.as_object_mut().unwrap().remove("id");
        once["name"] = json!("Run once after interruption");
        once["policy"]["missed"] = json!("run_once");
        let id = store::save(&mut c, &once).unwrap();
        once["id"] = json!(id);
        store::save(&mut c, &once).unwrap();
        c.exec_drop(
            "UPDATE automation_jobs SET next_run_at=DATE_SUB(NOW(),INTERVAL 10 MINUTE) WHERE id=?",
            (id,),
        )
        .unwrap();
        let due = store::get(&mut c, id).unwrap();
        assert!(!skip_missed(&mut c, &due, Some("Execution or clock gap")).unwrap());
        c.query_drop("CREATE TRIGGER phase8_refuse_advance BEFORE UPDATE ON automation_jobs FOR EACH ROW SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT='owned rollback fixture'").unwrap();
        assert!(store::begin_scheduled(&mut c, &due).is_err());
        assert!(store::runs(&mut c, id).unwrap().is_empty());
        assert_eq!(store::get(&mut c, id).unwrap()["nextRun"], due["nextRun"]);
        c.query_drop("DROP TRIGGER phase8_refuse_advance").unwrap();
        let gate = std::sync::Arc::new(std::sync::Barrier::new(2));
        let mut threads = Vec::new();
        for _ in 0..2 {
            let mut conn = crate::memdb::open(&access).unwrap();
            let gate = gate.clone();
            let due = due.clone();
            threads.push(std::thread::spawn(move || {
                gate.wait();
                store::begin_scheduled(&mut conn, &due)
            }));
        }
        let results: Vec<_> = threads.into_iter().map(|t| t.join().unwrap()).collect();
        assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
        assert_eq!(store::runs(&mut c, id).unwrap().len(), 1);
        let run = results.into_iter().find_map(Result::ok).unwrap();
        store::finish(&mut c, run, "ok", "one completed result", None, json!([])).unwrap();
        store::finish(&mut c, run, "ok", "must not overwrite", None, json!([])).unwrap();
        assert_eq!(
            store::runs(&mut c, id).unwrap()[0]["output"],
            "one completed result"
        );
        c.query_drop(format!("DROP DATABASE `{}`", access.name))
            .unwrap();
        let mut admin = Conn::new(
            mysql::OptsBuilder::new()
                .ip_or_hostname(Some("127.0.0.1"))
                .tcp_port(port)
                .user(Some(user))
                .pass(Some(pw)),
        )
        .unwrap();
        for host in ["localhost", "127.0.0.1"] {
            admin
                .query_drop(format!("DROP USER IF EXISTS '{}'@'{host}'", access.user))
                .unwrap();
        }
    }
}
