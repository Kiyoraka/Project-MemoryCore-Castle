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

/// One piece of work as the page shows it. `state`: working, waiting, nothing, failed, stopped.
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
}

/// The work of this run of Castle, the newest last, and the stop of the one going on. What waits from before is read
/// from the brain's house.
static DREAMS: Mutex<Vec<Dream>> = Mutex::new(Vec::new());
static STOP: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);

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
        for w in houses(&settings).and_then(|h| h.work(&me.id, None)).unwrap_or_default().into_iter().rev() {
            if w.place == top && !out.iter().any(|d| d.branch == w.branch) {
                out.insert(0, Dream { project: w.place, branch: w.branch, brain: me.label.clone(), task: w.task, steps: Vec::new(), state: "waiting".into(), account: w.account, unsaved: false });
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
        let work = match dream_dev::begin(&home, &project, WORKER, &task, &chrono::Local::now().format("%Y%m%d").to_string()) {
            Ok(w) => w,
            Err(why) => {
                free();
                return Err(why);
            }
        };
        let dream = Dream { project: work.project.clone(), branch: work.branch.clone(), brain: me.label.clone(), task: task.clone(), steps: Vec::new(), state: "working".into(), account: String::new(), unsaved: work.unsaved };
        DREAMS.lock().unwrap_or_else(|p| p.into_inner()).push(dream.clone());
        std::thread::spawn(move || {
            let ended = go(&app, &home, &choice, &work, &task, &program, &stop);
            let (at_ms, at, day) = now();
            let (state, account) = match ended {
                Ok((true, account)) => {
                    let row = Work { at: at.clone(), at_ms, place: work.project.clone(), branch: work.branch.clone(), task: task.clone(), account: account.clone(), proof: String::new(), state: "waiting".into(), state_at: None };
                    let _ = houses.put_work(&me.id, &day, &row);
                    ("waiting", account)
                }
                Ok((false, account)) => ("nothing", account),
                Err(why) => (if stop.load(Ordering::Relaxed) { "stopped" } else { "failed" }, why),
            };
            if state != "waiting" {
                let _ = dream_dev::drop_dream(&home, Path::new(&work.project), &work.branch);
            }
            let detail = match state {
                "waiting" => format!("worked on {}: its branch waits for Merge or Drop", work.branch),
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

/// The work itself: the brain in its copy, then what it left saved on its branch and brought home. (changed, account)
fn go(app: &AppHandle, home: &Path, choice: &Choice, work: &Copy, task: &str, program: &Path, stop: &AtomicBool) -> Result<(bool, String), String> {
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
    let _ = home;
    let account = codex_wall::work(&Ask { program, folder: Path::new(&work.copy), search: false, more, answer: &answer, words: &words, limit: LIMIT }, &heard, stop);
    // its last words are kept in its house; the file they came in goes, however the work ended
    let _ = std::fs::remove_file(&answer);
    let account = account?;
    Ok((dream_dev::save(work, task, &choice.label_of(WORKER))?, account))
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
pub async fn reality_decide(folder: String, branch: String, merge: bool, app: AppHandle, store: State<'_, SettingsStore>) -> Result<(), String> {
    let (home, settings) = (store.folder().to_path_buf(), store.get());
    off_main(move || {
        let project = project_of(&settings, &folder)?;
        let top = dream_dev::top_of(&project)?;
        if DREAMS.lock().unwrap_or_else(|p| p.into_inner()).iter().any(|d| d.branch == branch && d.state == "working") {
            return Err("It is still at work. Stop it first.".into());
        }
        if merge {
            dream_dev::merge(&project, &branch)?;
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
