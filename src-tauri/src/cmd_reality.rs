//! Reality: a dream brain at work in a DEV project (Kiyo's pick castle-dream-dev-tab-1). The member gives it one task;
//! it works in a copy (dream_dev.rs) behind the wall (codex_wall.rs), with no question it could be waved through by a
//! wrong press; Castle saves its branch and one row in its own house; See changes, Merge and Drop are the member's.
//!
//! The switch is off at first and only the member's own press turns it. Codex on Windows is the one that may work;
//! the others say "not yet".

use crate::brain::{self, Choice};
use crate::brain_store::{Houses, LogRow, Work};
use crate::codex_wall::{self, Ask};
use crate::dream_dev::{self, Changes, Copy};
use crate::settings::{Cli, Settings, SettingsStore};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, State};

/// The one brain that may work, for now.
pub(crate) const WORKER: &str = "codex";
const LIMIT: Duration = Duration::from_secs(45 * 60);
const TASK_MOST: usize = 8_000;
const STEPS_MOST: usize = 200;
/// Something of a dream's work changed.
const EVENT: &str = "reality-work";

/// One piece of work as the page shows it. `state`: working, waiting, unsaved (finished, but saving it failed: its copy is kept), nothing, failed, stopped.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dream {
    pub project: String,
    pub branch: String,
    pub brain: String,
    pub task: String,
    pub steps: Vec<String>,
    pub state: String,
    pub account: String,
    pub unsaved: bool,
    /// the branch the member stood on when the work began, "" when unknown
    pub base: String,
    /// the branch checked out now, "" when HEAD is on none: where a merge would go
    pub into: String,
}

/// The work of this run of Castle, the newest last, and the stop of the one going on. What waits from before is read
/// from the brain's house.
static DREAMS: Mutex<Vec<Dream>> = Mutex::new(Vec::new());
static STOP: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);
/// One Merge, Drop or try at saving again at a time.
static DECIDING: Mutex<()> = Mutex::new(());
const NOT_SAVED: &str = "Not saved: ";
/// Held while a copy is made and while old ones are cleared, so a new one is never taken for an old one.
static COPIES: Mutex<()> = Mutex::new(());
static SWEPT: AtomicBool = AtomicBool::new(false);

/// Once a run, when the brain's house can be read: copies a quit or a crash left behind are cleared. A copy that a
/// work of this run uses, or that a row in any of the worker's houses still waits on, stays.
fn sweep_left(home: &Path, houses: &Houses) {
    let _copies = COPIES.lock().unwrap_or_else(|p| p.into_inner());
    if SWEPT.load(Ordering::Relaxed) {
        return;
    }
    let rows = houses.brains().and_then(|all| all.iter().filter(|b| b.kind == WORKER).map(|b| houses.work(&b.id, None)).collect::<Result<Vec<_>, _>>());
    let Ok(rows) = rows else { return };
    let mut used: std::collections::HashSet<String> = rows.into_iter().flatten().map(|w| w.branch.replace('/', "_")).collect();
    used.extend(DREAMS.lock().unwrap_or_else(|p| p.into_inner()).iter().map(|d| d.branch.replace('/', "_")));
    dream_dev::sweep(home, &used);
    SWEPT.store(true, Ordering::Relaxed);
}

/// A new card. A task given again the same day takes the branch name of one that failed: that old card goes first, or
/// what happens next would be written on it.
fn put_card(dream: Dream) {
    let mut all = DREAMS.lock().unwrap_or_else(|p| p.into_inner());
    all.retain(|d| d.branch != dream.branch);
    all.push(dream);
}

fn change(branch: &str, f: impl FnOnce(&mut Dream)) {
    if let Some(d) = DREAMS.lock().unwrap_or_else(|p| p.into_inner()).iter_mut().find(|d| d.branch == branch) {
        f(d);
    }
}

fn now() -> (i64, String, String) {
    let n = chrono::Local::now();
    (n.timestamp_millis(), n.to_rfc3339(), n.format("%Y-%m-%d").to_string())
}

/// The project, when it is one of the member's own DEV projects.
fn project_of(settings: &Settings, folder: &str) -> Result<PathBuf, String> {
    settings.dev_projects.iter().find(|p| crate::settings::same_folder(p, folder)).map(PathBuf::from).filter(|p| p.is_dir()).ok_or_else(|| "That is not one of your DEV projects.".into())
}

/// Whether the worker may work now: the member's switch, and a brain that is not their main companion.
pub(crate) fn may_work(choice: &Choice, settings: &Settings) -> Result<(), String> {
    if !choice.reality.contains(WORKER) {
        return Err("Reality is off. Switch it on in HOME > BRAIN.".into());
    }
    choice.check(WORKER, settings.cli.id())
}

pub(crate) fn houses(settings: &Settings) -> Result<Houses, String> {
    crate::brain_store::open(settings).map_err(|no| no.message)
}

pub(crate) async fn off_main<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(|_| "It stopped before it finished.".to_string())?
}

/// Reality on or off for one brain: the member's own press.
#[tauri::command]
pub fn reality_set(kind: String, on: bool, app: AppHandle, store: State<'_, SettingsStore>) -> Result<(), String> {
    if !crate::edition::current().is_public() {
        return Err("BRAIN is not part of this Castle.".into());
    }
    if on && (kind != WORKER || !cfg!(windows)) {
        return Err("Only Codex on Windows can work in a copy for now.".into());
    }
    crate::cmd_brain::change_choice(&store.folder(), |c| {
        if on { c.reality.insert(kind.clone()); } else { c.reality.remove(&kind); }
    })?;
    let _ = app.emit(crate::cmd_brain::CHANGED_EVENT, ());
    Ok(())
}

/// The work in one project: what goes on or ended in this run, and what waits in the brain's house from before.
#[tauri::command]
pub async fn reality_list(folder: String, store: State<'_, SettingsStore>) -> Result<Vec<Dream>, String> {
    let (home, settings) = (store.folder().to_path_buf(), store.get());
    off_main(move || {
        let project = project_of(&settings, &folder)?;
        let Ok(top) = dream_dev::top_of(&project) else { return Ok(Vec::new()) };
        let mut out: Vec<Dream> = DREAMS.lock().unwrap_or_else(|p| p.into_inner()).iter().filter(|d| d.project == top).cloned().collect();
        let me = brain::load(&home).brain(WORKER);
        let house = houses(&settings);
        if let Ok(house) = &house {
            sweep_left(&home, house);
        }
        for w in house.and_then(|h| h.work(&me.id, None)).unwrap_or_default().into_iter().rev() {
            if w.place == top && !out.iter().any(|d| d.branch == w.branch) {
                out.insert(0, Dream { project: w.place, branch: w.branch, brain: me.label.clone(), task: w.task, steps: Vec::new(), state: w.state, account: w.account, unsaved: false, base: String::new(), into: String::new() });
            }
        }
        let into = dream_dev::branch_now(&project);
        for d in &mut out {
            d.into = into.clone();
            if d.base.is_empty() {
                d.base = Some(dream_dev::base_of(&project, &d.branch)).filter(|b| !b.is_empty()).unwrap_or_else(|| dream_dev::begun_on(&dream_dev::copy_of(&home, &d.branch)));
            }
        }
        Ok(out)
    })
    .await
}

/// One task given to the brain: the copy is made now, the work goes on beside whatever the member does.
#[tauri::command]
pub async fn reality_start(folder: String, task: String, app: AppHandle, store: State<'_, SettingsStore>) -> Result<Dream, String> {
    let (home, settings) = (store.folder().to_path_buf(), store.get());
    off_main(move || {
        let task = task.trim().to_string();
        if task.is_empty() || task.len() > TASK_MOST {
            return Err("Give it one task, shorter than 8 KB.".into());
        }
        let choice = brain::load(&home);
        may_work(&choice, &settings)?;
        let (project, me) = (project_of(&settings, &folder)?, choice.brain(WORKER));
        let program = crate::env::find_on_path(Cli::Codex.command()).ok_or("Codex is not installed.")?;
        let houses = houses(&settings)?;
        houses.ensure(&me)?;
        sweep_left(&home, &houses);
        crate::cmd_brain::yesterdays_page(&home, &settings, &choice, &me, &now().2);
        let stop = Arc::new(AtomicBool::new(false));
        {
            let mut going = STOP.lock().unwrap_or_else(|p| p.into_inner());
            if going.is_some() {
                return Err(format!("{} is at work already. One task at a time.", me.label));
            }
            *going = Some(stop.clone());
        }
        let free = || *STOP.lock().unwrap_or_else(|p| p.into_inner()) = None;
        let copies = COPIES.lock().unwrap_or_else(|p| p.into_inner());
        let work = match dream_dev::begin(&home, &project, WORKER, &task, &chrono::Local::now().format("%Y%m%d").to_string()) {
            Ok(w) => w,
            Err(why) => {
                free();
                return Err(why);
            }
        };
        let base = dream_dev::begun_on(Path::new(&work.copy));
        let dream = Dream { into: base.clone(), base, project: work.project.clone(), branch: work.branch.clone(), brain: me.label.clone(), task: task.clone(), steps: Vec::new(), state: "working".into(), account: String::new(), unsaved: work.unsaved };
        put_card(dream.clone());
        drop(copies);
        std::thread::spawn(move || {
            let ended = go(&app, &choice, &work, &task, &program, &stop);
            let (at_ms, at, day) = now();
            let (state, account) = match ended {
                Ok(account) => {
                    let row = |state: &str, account: &str| houses.put_work(&me.id, &day, &Work { at: at.clone(), at_ms, place: work.project.clone(), branch: work.branch.clone(), task: task.clone(), account: account.into(), proof: String::new(), state: state.into(), state_at: None });
                    settle(&work, &task, &choice.label_of(WORKER), &account, &row)
                }
                Err(why) => (if stop.load(Ordering::Relaxed) { "stopped" } else { "failed" }, why),
            };
            if state != "waiting" && state != "unsaved" {
                let _ = dream_dev::drop_dream(&home, Path::new(&work.project), &work.branch);
            }
            let detail = match state {
                "waiting" => format!("worked on {}: its branch waits for Merge or Drop", work.branch),
                "unsaved" => format!("worked on {} but could not save it: its copy is kept", work.branch),
                "nothing" => format!("looked at a task in {} and changed nothing", work.project),
                _ => format!("did not finish {}: {account}", work.branch),
            };
            let _ = houses.log(&me.id, &day, &LogRow { at, at_ms, kind: "work".into(), detail });
            change(&work.branch, |d| {
                d.state = state.into();
                d.account = account;
            });
            *STOP.lock().unwrap_or_else(|p| p.into_inner()) = None;
            let _ = app.emit(EVENT, &work.branch);
        });
        Ok(dream)
    })
    .await
}

/// The work itself: the brain in its copy. Its account.
fn go(app: &AppHandle, choice: &Choice, work: &Copy, task: &str, program: &Path, stop: &AtomicBool) -> Result<String, String> {
    let words = format!(
        "You are working alone in a full copy of a project, on a branch of its own. Do this one task, completely and nothing beside it:\n\n{task}\n\n\
         Follow the project's own instructions and style. You can read and write only inside this folder, and there is no internet: nothing can be installed, so use what is here. \
         Run the project's own checks when they can run. Do not use git to commit; what you leave is saved for you. \
         End with a short account in plain words: what you changed, what you checked and how it went, and anything left undone or not checked."
    );
    let answer = PathBuf::from(format!("{}.answer.txt", work.copy));
    let more = crate::model_seats::args(Cli::Codex, &crate::model_seats::SeatChoice { model: Some(choice.model_of(WORKER)).filter(|m| !m.is_empty()), effort: None });
    let heard = |step: String| {
        change(&work.branch, |d| {
            if d.steps.len() < STEPS_MOST {
                d.steps.push(step);
            }
        });
        let _ = app.emit(EVENT, &work.branch);
    };
    let account = codex_wall::work(&Ask { program, folder: Path::new(&work.copy), search: false, more, answer: &answer, words: &words, limit: LIMIT }, &heard, stop);
    // its last words are kept in its house; the file they came in goes, however the work ended
    let _ = std::fs::remove_file(&answer);
    account
}

/// After the brain finished: what it left is saved on its branch and brought home. When that fails the copy is kept,
/// with the reason first in the account. (state, account)
fn keep(work: &Copy, task: &str, brain: &str, account: &str) -> (&'static str, String) {
    match dream_dev::keep_account(work, account).and_then(|()| dream_dev::save(work, task, brain)) {
        Ok(changed) => {
            dream_dev::account_saved(work);
            (if changed { "waiting" } else { "nothing" }, account.into())
        }
        Err(why) => ("unsaved", format!("{NOT_SAVED}{}\n\n{account}", why.split_whitespace().collect::<Vec<_>>().join(" "))),
    }
}

/// `keep`, with the house's row round it: written as unsaved before the saving starts, so an exit half way leaves the
/// work listed, then brought up to date. A house that cannot be written is said in the account.
fn settle(work: &Copy, task: &str, brain: &str, account: &str, write: &dyn Fn(&str, &str) -> Result<(), String>) -> (&'static str, String) {
    let _ = write("unsaved", account);
    let (state, mut account) = keep(work, task, brain, account);
    if write(state, &account).is_err() && state != "nothing" {
        let (branch, copy) = (&work.branch, &work.copy);
        let kept = if state == "waiting" { format!("Its branch, {branch}, is in your project") } else { format!("Its copy stays at {copy}") };
        account.push_str(&format!("\n\nThe brain's house could not be written, so after Castle closes this may not be listed here as it is. {kept}."));
    }
    (state, account)
}

/// The account as the brain gave it, without an earlier try's reason.
fn without_reason(account: &str) -> &str {
    account.strip_prefix(NOT_SAVED).and_then(|rest| rest.split_once("\n\n")).map_or(account, |(_, own)| own)
}

/// One more try at saving work that is kept in its copy: it waits then, or had changed nothing.
#[tauri::command]
pub async fn reality_save_again(folder: String, branch: String, app: AppHandle, store: State<'_, SettingsStore>) -> Result<(), String> {
    let (home, settings) = (store.folder().to_path_buf(), store.get());
    off_main(move || {
        let _one = DECIDING.lock().unwrap_or_else(|p| p.into_inner());
        let top = dream_dev::top_of(&project_of(&settings, &folder)?)?;
        let choice = brain::load(&home);
        let (id, houses) = (choice.brain(WORKER).id, houses(&settings));
        let here = DREAMS.lock().unwrap_or_else(|p| p.into_inner()).iter().find(|d| d.project == top && d.branch == branch && d.state == "unsaved").map(|d| (d.task.clone(), d.account.clone()));
        let row = || houses.as_ref().ok()?.work(&id, None).ok()?.into_iter().find(|w| w.place == top && w.branch == branch && w.state == "unsaved").map(|w| (w.task, w.account));
        let (task, account) = here.or_else(row).ok_or("There is no unsaved work of that name here.")?;
        let work = Copy { project: top.clone(), copy: dream_dev::copy_of(&home, &branch).display().to_string(), branch: branch.clone(), unsaved: false };
        if !dream_dev::is_dream(&branch) || !Path::new(&work.copy).is_dir() {
            return Err("Its copy is not there any more, so it cannot be saved. Drop it.".into());
        }
        let (at_ms, at, day) = now();
        let row = |state: &str, account: &str| houses.as_ref().map_err(Clone::clone)?.put_work(&id, &day, &Work { at: at.clone(), at_ms, place: top.clone(), branch: branch.clone(), task: task.clone(), account: account.into(), proof: String::new(), state: state.into(), state_at: None });
        let (state, account) = settle(&work, &task, &choice.label_of(WORKER), without_reason(&account), &row);
        if state == "nothing" {
            let _ = dream_dev::drop_dream(&home, Path::new(&top), &branch);
        }
        change(&branch, |d| {
            d.state = state.into();
            d.account = account.clone();
        });
        let _ = app.emit(EVENT, &branch);
        // still not saved: the reason is what the member is told
        match state {
            "unsaved" => Err(account.lines().next().unwrap_or(NOT_SAVED).to_string()),
            _ => Ok(()),
        }
    })
    .await
}

/// Whether a brain is at work in a copy now.
pub(crate) fn working() -> bool {
    STOP.lock().unwrap_or_else(|p| p.into_inner()).is_some()
}

#[cfg(test)]
pub(crate) fn while_working(look: impl FnOnce()) {
    *STOP.lock().unwrap() = Some(Arc::new(AtomicBool::new(false)));
    look();
    *STOP.lock().unwrap() = None;
}

/// Ends the work going on; its copy and branch go.
#[tauri::command]
pub fn reality_stop() {
    if let Some(stop) = STOP.lock().unwrap_or_else(|p| p.into_inner()).as_ref() {
        stop.store(true, Ordering::Relaxed);
    }
}

#[tauri::command]
pub async fn reality_changes(folder: String, branch: String, store: State<'_, SettingsStore>) -> Result<Changes, String> {
    let settings = store.get();
    off_main(move || dream_dev::changes(&project_of(&settings, &folder)?, &branch)).await
}

/// The member's own Merge or Drop. Neither pushes; the row in the brain's house stays and says which it was.
#[tauri::command]
pub async fn reality_decide(folder: String, branch: String, merge: bool, into: Option<String>, app: AppHandle, store: State<'_, SettingsStore>) -> Result<(), String> {
    let (home, settings) = (store.folder().to_path_buf(), store.get());
    off_main(move || {
        let _one = DECIDING.lock().unwrap_or_else(|p| p.into_inner());
        let project = project_of(&settings, &folder)?;
        let top = dream_dev::top_of(&project)?;
        if DREAMS.lock().unwrap_or_else(|p| p.into_inner()).iter().any(|d| d.branch == branch && d.state == "working") {
            return Err("It is still at work. Stop it first.".into());
        }
        if merge {
            if dream_dev::not_saved_yet(&home, &branch) {
                return Err("This work is not saved yet, so it cannot be merged. Press Try again first, or Drop it.".into());
            }
            dream_dev::merge(&project, &branch, into.as_deref())?;
            // the branch stays in the member's git; only the copy goes
            let _ = dream_dev::forget_copy(&home, &branch);
        } else {
            dream_dev::drop_dream(&home, &project, &branch)?;
        }
        let state = if merge { "merged" } else { "dropped" };
        if let Ok(houses) = houses(&settings) {
            let (id, (at_ms, at, day)) = (brain::load(&home).brain(WORKER).id, now());
            let _ = houses.set_work_state(&id, &top, &branch, state, &at);
            let _ = houses.log(&id, &day, &LogRow { at, at_ms, kind: "work".into(), detail: format!("{branch} was {state}") });
        }
        DREAMS.lock().unwrap_or_else(|p| p.into_inner()).retain(|d| d.branch != branch);
        let _ = app.emit(EVENT, &branch);
        Ok(())
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::{git, run};

    const QUICK: Duration = Duration::from_secs(30);

    /// A project with one commit and a dream's copy of it, or None where there is no git.
    fn dreaming(tag: &str) -> Option<(PathBuf, PathBuf, Copy)> {
        let root = std::env::temp_dir().join(format!("castle-reality-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let project = root.join("shop");
        std::fs::create_dir_all(&project).unwrap();
        if run(&project, &["--version"], QUICK).is_err() {
            return None;
        }
        std::fs::write(project.join("a.txt"), "a").unwrap();
        for args in [&["init", "-q"][..], &["config", "user.name", "Sam"], &["config", "user.email", "s@example.com"], &["config", "commit.gpgsign", "false"], &["add", "-A"], &["commit", "-q", "-m", "first"]] {
            git(&project, args, QUICK).unwrap();
        }
        let work = dream_dev::begin(&root.join("settings"), &project, WORKER, "a task", "20261225").unwrap();
        Some((root, project, work))
    }

    #[test]
    fn a_task_given_again_has_one_card_and_it_is_the_new_one() {
        let branch = "dream/codex/20261225-the-card-test";
        let card = |task: &str, state: &str| Dream { project: "p".into(), branch: branch.into(), brain: "Codex".into(), task: task.into(), steps: Vec::new(), state: state.into(), account: String::new(), unsaved: false, base: String::new(), into: String::new() };
        put_card(card("first", "failed"));
        put_card(card("again", "working"));
        change(branch, |d| d.state = "waiting".into());
        let cards: Vec<(String, String)> = DREAMS.lock().unwrap_or_else(|p| p.into_inner()).iter().filter(|d| d.branch == branch).map(|d| (d.task.clone(), d.state.clone())).collect();
        assert_eq!(cards, [("again".to_string(), "waiting".to_string())]);
        DREAMS.lock().unwrap_or_else(|p| p.into_inner()).retain(|d| d.branch != branch);
    }

    #[test]
    fn the_house_hears_of_finished_work_before_the_saving_starts() {
        let Some((root, project, work)) = dreaming("settle") else { return };
        std::fs::write(PathBuf::from(&work.copy).join("b.txt"), "b").unwrap();
        let there = || run(&project, &["rev-parse", "-q", "--verify", &work.branch], QUICK).unwrap().ok;
        let rows = std::cell::RefCell::new(Vec::new());
        let (state, account) = settle(&work, "a task", "Codex", "I added b.", &|state, account| {
            rows.borrow_mut().push((state.to_string(), account.to_string(), there()));
            Ok(())
        });
        assert_eq!((state, account.as_str()), ("waiting", "I added b."));
        assert_eq!(*rows.borrow(), [("unsaved".to_string(), "I added b.".to_string(), false), ("waiting".to_string(), "I added b.".to_string(), true)]);
        // saved, and the house cannot be written: the branch is named, so it can still be found
        let (state, account) = settle(&work, "a task", "Codex", "I added b.", &|_, _| Err("down".into()));
        assert_eq!(state, "waiting");
        assert!(account.starts_with("I added b.") && account.contains(&work.branch) && account.contains("house"), "{account}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn finished_work_that_cannot_be_saved_is_kept_and_saved_on_a_later_try() {
        let Some((root, project, work)) = dreaming("unsaved") else { return };
        let copy = PathBuf::from(&work.copy);
        let kept = PathBuf::from(format!("{}.kept.txt", work.copy));
        std::fs::write(copy.join("b.txt"), "b").unwrap();
        // first the commit cannot be made, then the branch cannot be brought into the project
        std::fs::write(copy.join(".git/index.lock"), "").unwrap();
        let (state, account) = keep(&work, "a task", "Codex", "I added b.");
        assert_eq!(state, "unsaved", "{account}");
        assert!(account.starts_with("Not saved: ") && account.ends_with("\n\nI added b."), "{account}");
        assert!(kept.is_file() && copy.join("b.txt").is_file());
        assert!(dream_dev::not_saved_yet(&root.join("settings"), &work.branch), "Merge is refused by this");
        std::fs::remove_file(copy.join(".git/index.lock")).unwrap();
        let lock = project.join(".git/refs/heads").join(format!("{}.lock", work.branch));
        std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
        std::fs::write(&lock, "").unwrap();
        let (state, account) = keep(&work, "a task", "Codex", without_reason(&account));
        assert_eq!((state, account.matches("Not saved: ").count()), ("unsaved", 1), "{account}");
        std::fs::remove_file(&lock).unwrap();
        // committed already by the try before: still work to bring, not "nothing"
        assert_eq!(keep(&work, "a task", "Codex", without_reason(&account)), ("waiting", "I added b.".to_string()));
        assert!(!kept.exists() && !dream_dev::not_saved_yet(&root.join("settings"), &work.branch));
        assert_eq!(git(&project, &["show", &format!("{}:b.txt", work.branch)], QUICK).unwrap(), "b");
        assert!(!project.join("b.txt").exists());

        let other = dream_dev::begin(&root.join("settings"), &project, WORKER, "nothing", "20261225").unwrap();
        assert_eq!(keep(&other, "nothing", "Codex", "I looked.").0, "nothing");
        assert!(!PathBuf::from(format!("{}.kept.txt", other.copy)).exists());

        // Drop takes the copy and what was kept beside it
        std::fs::write(&kept, "x").unwrap();
        dream_dev::drop_dream(&root.join("settings"), &project, &work.branch).unwrap();
        assert!(!copy.exists() && !kept.exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
