//! BRAIN's doors for the page (brain.rs says what a brain is, brain_store.rs where it lives): who answers in HOME's
//! chat, a line to a brain and its reply, Clear and Compact, the dream diaries, the houses.
//!
//! No brain ever steps in by itself: only `brain_use`, the member's own press, changes who answers. A client's own
//! Castle has no BRAIN.

use crate::brain::{self, Choice, Names, Said};
use crate::brain_store::{Brain, DiaryEntry, Houses, LogRow, NotReady, Note, TalkLine, Work};
use crate::settings::{Cli, Settings, SettingsStore};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State};

/// A reply as it is written: `{ atMs, text }`, at most this often.
pub const STREAM_EVENT: &str = "brain-stream";
const TELL_EVERY: Duration = Duration::from_millis(150);
/// Something in a house or the choice changed.
pub const CHANGED_EVENT: &str = "brain-changed";
const REPLY_LIMIT: Duration = Duration::from_secs(300);
/// The first line may load a model and read a whole card.
const ENGINE_LIMIT: Duration = Duration::from_secs(600);
/// The longest line sent to a brain.
const LINE_MOST: usize = 32_000;
/// How often a session that shows a question is looked at again.
const ASK_AGAIN: Duration = Duration::from_secs(2);
/// How many of a day's replies may be spoken and drawn: they can cost the member money.
const VOICES_A_DAY: usize = 20;
const PICTURES_A_DAY: usize = 5;

/// One line at a time, and one voice or picture.
static ANSWERING: AtomicBool = AtomicBool::new(false);
static MAKING: AtomicBool = AtomicBool::new(false);
/// Pages of a diary being written, some of them beside a turn.
static WRITING: AtomicUsize = AtomicUsize::new(0);
/// An engine being fetched.
static FETCHING: AtomicBool = AtomicBool::new(false);
/// The choice is read, changed and saved by one hand at a time.
static CHOOSING: Mutex<()> = Mutex::new(());

/// The choice read, changed and saved in one go.
pub(crate) fn change_choice(settings: &Path, f: impl FnOnce(&mut Choice)) -> Result<(), String> {
    let _one = CHOOSING.lock().unwrap_or_else(|p| p.into_inner());
    let mut choice = brain::load(settings);
    f(&mut choice);
    brain::save(settings, &choice)
}

struct Writing;
impl Writing {
    fn begin() -> Writing {
        WRITING.fetch_add(1, Ordering::SeqCst);
        Writing
    }
}
impl Drop for Writing {
    fn drop(&mut self) {
        WRITING.fetch_sub(1, Ordering::SeqCst);
    }
}

pub(crate) struct Held(&'static AtomicBool);
impl Held {
    pub(crate) fn take(flag: &'static AtomicBool, busy: &str) -> Result<Held, String> {
        if flag.swap(true, Ordering::SeqCst) { Err(busy.into()) } else { Ok(Held(flag)) }
    }
}
impl Drop for Held {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

// ---------- small things ----------

fn now_ms() -> i64 {
    chrono::Local::now().timestamp_millis()
}
fn stamp(ms: i64) -> String {
    use chrono::TimeZone;
    chrono::Local.timestamp_millis_opt(ms).single().unwrap_or_else(chrono::Local::now).to_rfc3339()
}
fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}
fn day_before(day: &str, days: i64) -> String {
    chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").map(|d| (d - chrono::Duration::days(days)).format("%Y-%m-%d").to_string()).unwrap_or_else(|_| day.to_string())
}
/// A day as the page may name it.
fn a_day(day: &str) -> Result<&str, String> {
    chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").map(|_| day).map_err(|_| "That is not a day.".to_string())
}

pub(crate) fn names(settings: &Settings) -> Names {
    let named = |n: &Option<String>, or: &str| n.as_deref().map(str::trim).filter(|n| !n.is_empty()).unwrap_or(or).to_string();
    Names { companion: named(&settings.companion_name, "the companion"), member: named(&settings.member_name, "the member") }
}

fn offered() -> Result<(), String> {
    if crate::edition::current().is_public() { Ok(()) } else { Err("BRAIN is not part of this Castle.".into()) }
}

fn houses(settings: &Settings) -> Result<Houses, String> {
    crate::brain_store::open(settings).map_err(|no| no.message)
}

pub(crate) fn log(houses: &Houses, id: &str, kind: &str, detail: &str) {
    let ms = now_ms();
    let _ = houses.log(id, &today(), &LogRow { at: stamp(ms), at_ms: ms, kind: kind.into(), detail: detail.into() });
}

/// The provider's key belongs to its address: another address never gets it.
fn provider_key(choice: &Choice) -> Option<String> {
    let host = tauri::Url::parse(choice.provider.base.trim()).ok()?.host_str()?.to_ascii_lowercase();
    crate::key::provider_key(&host)
}

async fn off_main<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(|_| "BRAIN stopped before it finished.".to_string())?
}

// ---------- the choice ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrainCard {
    kind: &'static str,
    label: String,
    model: String,
    /// why it cannot answer as it is set, in words
    problem: Option<String>,
    /// what it is told leaves this computer
    leaves: bool,
}

/// What this computer holds for the engine's model: { trained, reachable, perToken, window, half, stops }. The engine
/// is started and the model loaded to say so.
#[tauri::command]
pub async fn brain_engine_info(store: State<'_, SettingsStore>) -> Result<Value, String> {
    offered()?;
    let folder = store.folder().to_path_buf();
    off_main(move || {
        let _turn = Held::take(&ANSWERING, "Wait for the reply first.")?;
        let mut info = crate::engine_host::info(&folder, &brain::load(&folder).engine)?;
        info["stops"] = json!(brain::WINDOW_STOPS);
        Ok(info)
    })
    .await
}

#[tauri::command]
pub async fn brain_engine_install(build: String, app: AppHandle, store: State<'_, SettingsStore>) -> Result<BrainState, String> {
    offered()?;
    let (folder, settings) = (store.folder().to_path_buf(), store.get());
    off_main(move || {
        let _one = Held::take(&FETCHING, "It is downloading already.")?;
        crate::engine_host::install(&app, &folder, &build)?;
        {
            let _one = CHOOSING.lock().unwrap_or_else(|p| p.into_inner());
            let mut choice = brain::load(&folder);
            choice.engine.build = build;
            brain::save(&folder, &choice)?;
        }
        Ok(state(&folder, &settings))
    })
    .await
}

/// Whether a brain is at work: a reply, a page, a voice or a picture, an engine on its way, Reality's task or a story's
/// next beat. "Update by itself" waits for it, because an update restarts Castle.
#[tauri::command]
pub fn brain_busy() -> bool {
    [&ANSWERING, &MAKING, &FETCHING].iter().any(|flag| flag.load(Ordering::SeqCst)) || WRITING.load(Ordering::SeqCst) > 0 || crate::cmd_reality::working() || crate::dream_room::playing()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrainState {
    choice: Choice,
    /// the main companion's id and name
    main: &'static str,
    main_label: &'static str,
    /// what is missing before any brain can answer; none when the houses are open
    not_ready: Option<NotReady>,
    cards: Vec<BrainCard>,
    has_provider_key: bool,
    can_speak: bool,
    can_draw: bool,
    /// the engine's builds: { build, bytes, here }
    builds: Vec<Value>,
}

fn state(settings_folder: &Path, settings: &Settings) -> BrainState {
    let mut choice = brain::load(settings_folder);
    let main = settings.cli.id();
    // a brain the member has since made their main companion is no dream any more
    if choice.answering == main {
        choice.answering.clear();
        let _ = brain::save(settings_folder, &choice);
    }
    let cards = brain::KINDS
        .iter()
        .filter(|k| **k != main)
        .map(|kind| {
            let missing = match *kind {
                "codex" | "claude" => Cli::from_id(kind).and_then(|cli| crate::env::find_on_path(cli.command()).is_none().then(|| format!("{} is not installed.", cli.label()))),
                "engine" => crate::engine_host::missing(settings_folder, &choice.engine),
                _ => None,
            };
            BrainCard { kind, label: choice.label_of(kind), model: choice.model_of(kind), problem: missing.or_else(|| choice.check(kind, main).err()), leaves: brain::leaves_home(kind, &choice.provider.base) }
        })
        .collect();
    BrainState {
        main,
        main_label: settings.cli.label(),
        not_ready: crate::brain_store::open(settings).err(),
        cards,
        has_provider_key: provider_key(&choice).is_some(),
        can_speak: crate::key::load("elevenlabs").is_some(),
        can_draw: crate::roomdraw::can_draw(),
        builds: crate::engine_host::builds(settings_folder),
        choice,
    }
}

#[tauri::command]
pub async fn brain_state(store: State<'_, SettingsStore>) -> Result<BrainState, String> {
    offered()?;
    let (folder, settings) = (store.folder().to_path_buf(), store.get());
    off_main(move || Ok(state(&folder, &settings))).await
}

/// The brains' own database user made once; `admin` is the login of the member's own server, used here and never kept.
#[tauri::command]
pub async fn brain_make_houses(admin_user: Option<String>, admin_password: Option<String>, store: State<'_, SettingsStore>) -> Result<(), String> {
    offered()?;
    let settings = store.get();
    let admin = admin_user.filter(|u| !u.trim().is_empty()).map(|u| (u.trim().to_string(), admin_password.unwrap_or_default()));
    off_main(move || crate::brain_store::make_ready(&settings, admin)).await
}

/// Everything the member sets on the page but who answers and Reality, which have their own presses.
#[tauri::command]
pub async fn brain_set(choice: Choice, app: AppHandle, store: State<'_, SettingsStore>) -> Result<BrainState, String> {
    offered()?;
    if !choice.provider.base.trim().is_empty() {
        brain::base_ok(&choice.provider.base)?;
    }
    for model in choice.models.values().filter(|m| !m.is_empty()) {
        crate::oneshot::clean_model(model).ok_or("That model name has a character Castle cannot pass on.")?;
    }
    let (folder, settings) = (store.folder().to_path_buf(), store.get());
    off_main(move || {
        {
            let _one = CHOOSING.lock().unwrap_or_else(|p| p.into_inner());
            let now = brain::load(&folder);
            brain::save(&folder, &Choice { answering: now.answering, reality: now.reality, rested_at_ms: now.rested_at_ms, ..choice })?;
        }
        let _ = app.emit(CHANGED_EVENT, ());
        Ok(state(&folder, &settings))
    })
    .await
}

/// The provider's key, kept for its address alone; an empty one forgets it.
#[tauri::command]
pub fn brain_provider_key(base: String, key: String) -> Result<(), String> {
    offered()?;
    let base = brain::base_ok(&base)?;
    let host = tauri::Url::parse(&base).ok().and_then(|u| u.host_str().map(str::to_ascii_lowercase)).ok_or("Give the provider's address first.")?;
    crate::key::keep_provider_key(&host, key.trim())
}

/// The models `kind` offers, from the service, the program or the Models folder itself.
#[tauri::command]
pub async fn brain_models(kind: String, store: State<'_, SettingsStore>) -> Result<Vec<String>, String> {
    offered()?;
    let folder = store.folder().to_path_buf();
    off_main(move || {
        let choice = brain::load(&folder);
        match kind.as_str() {
            "provider" => brain::provider_models(&choice.provider.base, provider_key(&choice).as_deref()),
            "engine" => Ok(crate::engine_host::models(Path::new(&choice.engine.models_folder))),
            other => Ok(Cli::from_id(other).map(crate::model_seats::model_ids).unwrap_or_default()),
        }
    })
    .await
}

/// How often the engine was left while its pages are still being written.
static LEAVING: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Whether the engine ends now that it was left and its pages are done. Pure.
fn engine_may_rest(others: bool, choice: &Choice) -> bool {
    !others && choice.answering != "engine"
}

/// Who answers in HOME's chat from now on: a brain, or the main companion again (`kind` empty).
#[tauri::command]
pub async fn brain_use(kind: String, app: AppHandle, store: State<'_, SettingsStore>) -> Result<BrainState, String> {
    offered()?;
    let (folder, settings) = (store.folder().to_path_buf(), store.get());
    off_main(move || {
        let _turn = Held::take(&ANSWERING, "Wait for the reply first.")?;
        let _one = CHOOSING.lock().unwrap_or_else(|p| p.into_inner());
        let mut choice = brain::load(&folder);
        let left = choice.answering.clone();
        if !kind.is_empty() {
            choice.check(&kind, settings.cli.id())?;
            houses(&settings)?.ensure(&choice.brain(&kind))?;
        }
        if left != kind {
            if left.is_empty() {
                choice.rested_at_ms = now_ms();
            }
            choice.answering = kind.clone();
            brain::save(&folder, &choice)?;
            if let Ok(houses) = houses(&settings) {
                if !left.is_empty() {
                    let was = choice.brain(&left);
                    log(&houses, &was.id, "left", if kind.is_empty() { settings.cli.label() } else { &kind });
                    if kind.is_empty() {
                        tell_main(&app, &settings, &choice, &houses);
                    }
                    // its pages of the day and of the one it last had, beside this press and never holding it
                    let (folder, settings, choice) = (folder.clone(), settings.clone(), choice.clone());
                    if was.kind == "engine" {
                        LEAVING.fetch_add(1, Ordering::SeqCst);
                    }
                    std::thread::spawn(move || {
                        last_page(&folder, &settings, &choice, &was, &today());
                        let _ = write_diary(&folder, &settings, &choice, &was, &today(), false);
                        if was.kind == "engine" {
                            // no other page of its own is on its way, and the member did not go back to it meanwhile
                            let _one = CHOOSING.lock().unwrap_or_else(|p| p.into_inner());
                            let others = LEAVING.fetch_sub(1, Ordering::SeqCst) > 1;
                            if engine_may_rest(others, &brain::load(&folder)) {
                                crate::engine_host::stop();
                            }
                        }
                    });
                }
                if !kind.is_empty() {
                    log(&houses, &choice.brain(&kind).id, "came", &choice.model_of(&kind));
                    if kind == "engine" {
                        crate::engine_host::warm(folder.clone(), choice.engine.clone());
                    }
                }
            }
            let _ = app.emit(CHANGED_EVENT, ());
        }
        Ok(state(&folder, &settings))
    })
    .await
}

/// Waits until the session shows no question; false when it ends or another takes its place meanwhile.
fn when_answered(session: impl Fn() -> Option<u64>, asks: impl Fn() -> bool, wait: impl Fn()) -> bool {
    let first = session();
    while first.is_some() && session() == first {
        if !asks() {
            return true;
        }
        wait();
    }
    false
}

/// The days from `ms` to `day`, oldest first: a week at most, and that day alone when the time is not known.
fn days_since(ms: i64, day: &str) -> Vec<String> {
    let first = if ms > 0 { stamp(ms)[..10].to_string() } else { day.to_string() };
    (0..7).rev().map(|n| day_before(day, n)).filter(|d| *d >= first).collect()
}

/// The main companion, when it is awake, hears once who answered while it rested.
fn tell_main(app: &AppHandle, settings: &Settings, choice: &Choice, houses: &Houses) {
    // every brain that answered since the main went to rest, whatever is set up now, by its own house
    let days = days_since(choice.rested_at_ms, &today());
    let who: Vec<(String, Vec<TalkLine>)> = houses
        .brains()
        .unwrap_or_default()
        .into_iter()
        .map(|b| {
            let talk = days.iter().flat_map(|day| houses.talk_of_day(&b.id, day).unwrap_or_default()).filter(|l| l.at_ms >= choice.rested_at_ms).collect();
            (if matches!(b.kind.as_str(), "provider" | "engine") { format!("{} on {}", b.label, b.model) } else { b.label }, talk)
        })
        .collect();
    if let Some(note) = brain::back_note(&who, choice.tell_main_words, &names(settings)) {
        let app = app.clone();
        std::thread::spawn(move || {
            let host = &app.state::<crate::session::MainHost>().0;
            // a question open there would take the note's Enter for its answer
            if when_answered(|| host.started().map(|(id, _)| id), || crate::unstick::asks_now(host), || std::thread::sleep(ASK_AGAIN)) {
                let _ = crate::messages::send_message(note, None, app.clone());
            }
        });
    }
}

// ---------- a line and its reply ----------

/// What a brain is told of the memory: only the ticked parts leave this function.
pub(crate) fn told(card: &str, settings: &Settings, choice: &Choice) -> Vec<(&'static str, String)> {
    let Some(memory) = settings.memory_folder.as_deref().map(PathBuf::from) else { return Vec::new() };
    let mut parts = vec![("companion", card.to_string())];
    parts.extend(crate::roomshelf::gather(&memory));
    if let Some(mood) = crate::store::source(&memory).and_then(|mut c| crate::mood::today(&mut c).ok().flatten()) {
        parts.push(("mood", format!("{}. {}", mood.words.join(", "), mood.tone)));
    }
    brain::ticked(&choice.told, parts)
}

/// One closed run of a plan's program, with no tools, in an empty folder of this turn's own: its rules are all it
/// could read.
pub(crate) fn closed_run(folder: &Path, brain: &Brain, rules: &str, words: &str) -> Result<String, String> {
    static TURN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let cli = Cli::from_id(&brain.kind).ok_or("That is not a brain Castle knows.")?;
    let place = brain::folder(folder).join("turns").join(format!("{}-{}", now_ms(), TURN.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(&place).map_err(|_| "The brain's folder could not be made.".to_string())?;
    crate::oneshot::write_if_changed(&place.join("rules.md"), rules);
    crate::oneshot::write_if_changed(&place.join("AGENTS.md"), rules);
    let said = crate::oneshot::run_as(cli, &place, "rules.md", words, REPLY_LIMIT, Some(brain.model.as_str()).filter(|m| !m.is_empty()));
    let _ = std::fs::remove_dir_all(&place);
    let text = brain::shown(&said?);
    if text.is_empty() { Err(format!("{} gave no answer.", brain.label)) } else { Ok(text) }
}

/// One ask by the brain's own road. `tell` hears the reply grow, from those that stream.
fn ask(folder: &Path, choice: &Choice, brain: &Brain, names: &Names, messages: &[Value], tell: &dyn Fn(&str)) -> Result<brain::Answer, String> {
    match brain.kind.as_str() {
        "codex" | "claude" => {
            let (rules, words) = brain::flatten(messages, names);
            Ok(brain::Answer { text: closed_run(folder, brain, &rules, &words)?, ..Default::default() })
        }
        "engine" => {
            let door = crate::engine_host::ensure(folder, &choice.engine)?;
            let body = brain::engine_body(&choice.engine, &crate::engine_host::state_file(folder, &brain.id).display().to_string(), messages);
            let body = crate::engine_host::with_model_path(body, &choice.engine)?;
            brain::chat(&format!("{}/api/chat", door.base), Some(&door.key), &body, ENGINE_LIMIT, tell)
        }
        _ => brain::chat(&format!("{}/chat/completions", brain::base_ok(&choice.provider.base)?), provider_key(choice).as_deref(), &brain::provider_body(&brain.model, messages), REPLY_LIMIT, tell),
    }
}

/// The member's line to the brain that answers now, and its reply: both kept in its house and given back.
#[tauri::command]
pub async fn brain_say(text: String, recent: Vec<Said>, local_time: String, at_ms: i64, app: AppHandle, store: State<'_, SettingsStore>) -> Result<Vec<TalkLine>, String> {
    offered()?;
    let (folder, settings) = (store.folder().to_path_buf(), store.get());
    let card = crate::roomturn::own_card(&store);
    let text = text.trim().to_string();
    if text.is_empty() || text.len() > LINE_MOST {
        return Err("Say something, shorter than 32 KB.".into());
    }
    off_main(move || {
        let _turn = Held::take(&ANSWERING, "It is still answering your last line.")?;
        let choice = brain::load(&folder);
        if choice.answering.is_empty() {
            return Err("Your main companion answers now.".into());
        }
        choice.check(&choice.answering, settings.cli.id())?;
        let (houses, me, names, day) = (houses(&settings)?, choice.brain(&choice.answering), names(&settings), today());
        houses.ensure(&me)?;
        yesterdays_page(&folder, &settings, &choice, &me, &day);
        let mut talk = brain::since_mark(&houses.talk_of_day(&me.id, &day)?);
        if brain::is_full(&talk) && compact(&folder, &houses, &choice, &me, &names, &day).is_ok() {
            talk.clear();
        }
        let notes = brain::notes_block(&houses.notes_since(&me.id, &day_before(&day, brain::NOTES_DAYS))?);
        let words = (me.kind == "engine").then(|| choice.engine.words.get(&me.model).copied()).flatten();
        let system = brain::system_text(&names, &told(&card, &settings, &choice), &notes, words);
        let recent = if choice.told.recent { recent } else { Vec::new() };
        let messages = brain::messages(&system, &recent, &talk, &brain::with_time(&text, &local_time));
        let member = TalkLine { at: stamp(at_ms), at_ms, who: "member".into(), model: me.model.clone(), text: text.clone(), ..Default::default() };
        houses.append(&me.id, &day, &member)?;

        let (asked, told_at) = (now_ms(), std::cell::Cell::new(Instant::now() - TELL_EVERY));
        let tell = |so_far: &str| {
            if told_at.get().elapsed() >= TELL_EVERY {
                told_at.set(Instant::now());
                let _ = app.emit(STREAM_EVENT, json!({ "atMs": at_ms, "text": so_far }));
            }
        };
        let answer = ask(&folder, &choice, &me, &names, &messages, &tell).map_err(|why| {
            log(&houses, &me.id, "error", &why);
            why
        })?;
        let done = now_ms().max(at_ms + 1);
        let before = talk.iter().rev().find(|l| l.who == "companion").and_then(|l| Some((l.tokens_in?, l.tokens_out.unwrap_or(0))));
        let mut said = brain::shown(&answer.text);
        // a reply the engine stopped at the member's length ends at a whole sentence
        if words.is_some_and(|w| answer.tokens_out.unwrap_or(0) >= brain::tokens_for(w) as i64) {
            said = brain::whole_sentences(&said);
        }
        let reply = TalkLine {
            at: stamp(done),
            at_ms: done,
            who: "companion".into(),
            model: me.model.clone(),
            text: said,
            tokens_in: brain::whole_read(answer.tokens_in, before, text.chars().count()),
            tokens_out: answer.tokens_out,
            ctx: (me.kind == "engine").then(|| choice.engine.window() as i64),
            ms: Some(done - asked),
            ..Default::default()
        };
        houses.append(&me.id, &day, &reply)?;
        log(&houses, &me.id, "turn", &format!("{} s{}", (done - asked + 500) / 1000, reply.tokens_out.map(|n| format!(", {n} tokens written")).unwrap_or_default()));
        Ok(vec![member, reply])
    })
    .await
}

/// Today's talk with the brain that answers, since the newest Clear or Compact, for Chat after a reload.
#[tauri::command]
pub async fn brain_talk(app: AppHandle, store: State<'_, SettingsStore>) -> Result<Vec<TalkLine>, String> {
    offered()?;
    let (folder, settings) = (store.folder().to_path_buf(), store.get());
    off_main(move || {
        let choice = brain::load(&folder);
        if choice.answering.is_empty() {
            return Ok(Vec::new());
        }
        let talk = brain::since_mark(&houses(&settings)?.talk_of_day(&choice.brain(&choice.answering).id, &today())?);
        for file in talk.iter().flat_map(|l| [&l.voice, &l.picture]).flatten() {
            let _ = app.asset_protocol_scope().allow_file(file);
        }
        Ok(talk)
    })
    .await
}

// ---------- Clear, Compact, the dream diary ----------

fn mark(houses: &Houses, folder: &Path, me: &Brain, day: &str, kind: &str) -> Result<(), String> {
    let ms = now_ms();
    houses.append(&me.id, day, &TalkLine { at: stamp(ms), at_ms: ms, who: "mark".into(), model: me.model.clone(), mark: Some(kind.into()), ..Default::default() })?;
    if me.kind == "engine" {
        crate::engine_host::drop_state(folder, &me.id);
    }
    log(houses, &me.id, kind, "");
    Ok(())
}

/// Its talk starts fresh. What was said stays in its house.
#[tauri::command]
pub async fn brain_clear(store: State<'_, SettingsStore>) -> Result<(), String> {
    offered()?;
    let (folder, settings) = (store.folder().to_path_buf(), store.get());
    off_main(move || {
        let _turn = Held::take(&ANSWERING, "Wait for the reply first.")?;
        let choice = brain::load(&folder);
        choice.check(&choice.answering, settings.cli.id())?;
        mark(&houses(&settings)?, &folder, &choice.brain(&choice.answering), &today(), "clear")
    })
    .await
}

/// The same brain folds the talk into short notes of what was said; a failed fold leaves the talk as it was.
fn compact(folder: &Path, houses: &Houses, choice: &Choice, me: &Brain, names: &Names, day: &str) -> Result<(), String> {
    let talk = brain::since_mark(&houses.talk_of_day(&me.id, day)?);
    if talk.is_empty() {
        return Err("There is nothing to fold yet.".into());
    }
    let summary = brain::compact_of(&ask(folder, choice, me, names, &brain::compact_ask(&talk, names), &|_| {})?.text).ok_or("The fold was not a note of what was said, so the talk stays as it was.")?;
    houses.add_note(&me.id, &Note { day: day.into(), at_ms: now_ms(), summary })?;
    mark(houses, folder, me, day, "compact")
}

#[tauri::command]
pub async fn brain_compact(store: State<'_, SettingsStore>) -> Result<(), String> {
    offered()?;
    let (folder, settings) = (store.folder().to_path_buf(), store.get());
    off_main(move || {
        let _turn = Held::take(&ANSWERING, "Wait for the reply first.")?;
        let choice = brain::load(&folder);
        choice.check(&choice.answering, settings.cli.id())?;
        compact(&folder, &houses(&settings)?, &choice, &choice.brain(&choice.answering), &names(&settings), &today())
    })
    .await
}

/// What a brain did on a day, in words for its diary: its work, then its own run of a story. With it, when the newest
/// of it was. A project is named, its path is not.
fn did(houses: &Houses, id: &str, day: &str, names: &Names) -> Result<(Vec<String>, i64), String> {
    let cut = |text: &str, most: usize| text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(most).collect::<String>();
    let (mut out, mut newest) = (Vec::new(), 0);
    for w in houses.work(id, Some(day))?.iter().rev() {
        let project = w.place.rsplit(['/', '\\']).next().unwrap_or("");
        let state = match w.state.as_str() {
            "waiting" => "it waits for them",
            "unsaved" => "it is finished but could not be saved yet",
            "nothing" => "nothing was changed",
            other => other,
        };
        out.push(format!("- In the project {project}, {} asked: {}. Your account: {} ({state})", names.member, cut(&w.task, 400), cut(&w.account, 800)));
        newest = newest.max(w.at_ms);
    }
    for (at_ms, visit, card) in houses.beats_of_day(id, day)? {
        let card: Value = serde_json::from_str(&card).unwrap_or_default();
        let words: Vec<&str> = card["lines"].as_array().into_iter().flatten().filter_map(|l| l["text"].as_str()).collect();
        let said = card["said"].as_str().filter(|s| !s.is_empty()).map(|s| format!("{} chose: {}. ", names.member, cut(s, 200))).unwrap_or_default();
        out.push(format!("- In the story {}, {said}You told: {}", visit.split('/').next().unwrap_or("").replace('-', " "), cut(&words.join(" "), 400)));
        newest = newest.max(at_ms);
    }
    Ok((out, newest))
}

/// The brain's own page of a day, from that day alone. `force` writes it again.
fn write_diary(folder: &Path, settings: &Settings, choice: &Choice, me: &Brain, day: &str, force: bool) -> Result<DiaryEntry, String> {
    let _writing = Writing::begin();
    let (houses, names) = (houses(settings)?, names(settings));
    let (did, newest) = did(&houses, &me.id, day, &names)?;
    let had = brain::Day { talk: houses.talk_of_day(&me.id, day)?, did };
    if !brain::day_is_worth_a_page(&had) {
        return Err(format!("A dream diary needs at least {} lines of yours that day, or something it did.", brain::DIARY_LEAST_LINES));
    }
    if let Some(kept) = houses.diary_of_day(&me.id, day)?.filter(|_| !force) {
        // written already, and nothing said or done since
        let newest = had.talk.last().map_or(0, |l| l.at_ms).max(newest);
        if chrono::DateTime::parse_from_rfc3339(&kept.written_at).is_ok_and(|w| newest <= w.timestamp_millis()) {
            return Ok(kept);
        }
    }
    let entry = ask(folder, choice, me, &names, &brain::diary_ask(day, &had, &names), &|_| {}).and_then(|a| brain::diary_of(&a.text).ok_or_else(|| "The page did not tell of the day, so it was not kept.".to_string()));
    let entry = entry.map_err(|why| {
        log(&houses, &me.id, "diary failed", &why);
        why
    })?;
    let page = DiaryEntry { day: day.into(), written_at: stamp(now_ms()), words: entry.split_whitespace().count() as i64, entry };
    houses.put_diary(&me.id, &page)?;
    log(&houses, &me.id, "diary", day);
    Ok(page)
}

/// The day turned: the page of the last day before `day` it was here, tried once for each run of Castle.
fn last_page(folder: &Path, settings: &Settings, choice: &Choice, me: &Brain, day: &str) {
    static TRIED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
    if !TRIED.lock().unwrap_or_else(|p| p.into_inner()).insert(format!("{} {day}", me.id)) {
        return;
    }
    if let Ok(Some(before)) = houses(settings).and_then(|h| h.last_day_before(&me.id, day)) {
        let _ = write_diary(folder, settings, choice, me, &before, false);
    }
}

/// That page written beside a turn.
pub(crate) fn yesterdays_page(folder: &Path, settings: &Settings, choice: &Choice, me: &Brain, day: &str) {
    let (folder, settings, choice, me, day) = (folder.to_path_buf(), settings.clone(), choice.clone(), me.clone(), day.to_string());
    std::thread::spawn(move || last_page(&folder, &settings, &choice, &me, &day));
}

/// The brain of a house, as it is set now: a house whose brain is no longer set up can be read, never asked.
fn brain_of(choice: &Choice, houses: &Houses, id: &str) -> Result<Brain, String> {
    let kept = houses.brains()?.into_iter().find(|b| b.id == id).ok_or("That brain has no house here.")?;
    let now = choice.brain(&kept.kind);
    if houses.same_house(&now.id, &kept.id) { Ok(now) } else { Err(format!("{} is not set up now, so it cannot write. Choose its model again first.", kept.label)) }
}

#[tauri::command]
pub async fn brain_diary_write(id: String, day: String, store: State<'_, SettingsStore>) -> Result<DiaryEntry, String> {
    offered()?;
    let (folder, settings) = (store.folder().to_path_buf(), store.get());
    off_main(move || {
        let _turn = Held::take(&ANSWERING, "Wait for the reply first.")?;
        let choice = brain::load(&folder);
        let me = brain_of(&choice, &houses(&settings)?, &id)?;
        write_diary(&folder, &settings, &choice, &me, a_day(&day)?, true)
    })
    .await
}

// ---------- the houses, for the page and DIARY ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct House {
    brain: Brain,
    /// the member's lines to it today
    lines_today: usize,
    diary_days: Vec<String>,
    /// today's rows, oldest first
    log: Vec<LogRow>,
    /// its work that waits for the member: `waiting` for Merge or Drop, `unsaved` for Try again or Drop
    waiting: Vec<Work>,
}

/// Every brain's house, with its day (RECENTLY is their rows together).
#[tauri::command]
pub async fn brain_houses(store: State<'_, SettingsStore>) -> Result<Vec<House>, String> {
    offered()?;
    let settings = store.get();
    off_main(move || {
        let (houses, day) = (houses(&settings)?, today());
        houses
            .brains()?
            .into_iter()
            .map(|brain| {
                Ok(House {
                    lines_today: houses.talk_of_day(&brain.id, &day)?.iter().filter(|l| l.who == "member").count(),
                    diary_days: houses.diary(&brain.id)?.into_iter().map(|e| e.day).collect(),
                    log: houses.log_of_day(&brain.id, &day)?,
                    waiting: houses.work(&brain.id, None)?,
                    brain,
                })
            })
            .collect()
    })
    .await
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HouseDay {
    talk: Vec<TalkLine>,
    log: Vec<LogRow>,
    diary: Option<DiaryEntry>,
    notes: Vec<Note>,
    work: Vec<Work>,
    /// the beats it told: { visit, card }
    story: Vec<Value>,
}

/// One day of one house.
#[tauri::command]
pub async fn brain_house_day(id: String, day: String, app: AppHandle, store: State<'_, SettingsStore>) -> Result<HouseDay, String> {
    offered()?;
    let settings = store.get();
    off_main(move || {
        let (houses, day) = (houses(&settings)?, a_day(&day)?.to_string());
        let talk = houses.talk_of_day(&id, &day)?;
        for file in talk.iter().flat_map(|l| [&l.voice, &l.picture]).flatten() {
            let _ = app.asset_protocol_scope().allow_file(file);
        }
        let notes = houses.notes_since(&id, &day)?.into_iter().filter(|n| n.day == day).collect();
        let story = houses.beats_of_day(&id, &day)?.into_iter().map(|(_, visit, card)| json!({ "visit": visit, "card": serde_json::from_str::<Value>(&card).unwrap_or_default() })).collect();
        Ok(HouseDay { story, talk, log: houses.log_of_day(&id, &day)?, diary: houses.diary_of_day(&id, &day)?, notes, work: houses.work(&id, Some(&day))? })
    })
    .await
}

#[derive(Serialize)]
pub struct DreamPage {
    label: String,
    entry: DiaryEntry,
}

/// The dream diaries of one day, for DIARY's own band. Nothing to show is an empty list, never an error: a member
/// who never opened BRAIN sees their diary as always.
#[tauri::command]
pub async fn brain_dreams(day: String, store: State<'_, SettingsStore>) -> Result<Vec<DreamPage>, String> {
    let settings = store.get();
    if offered().is_err() || a_day(&day).is_err() {
        return Ok(Vec::new());
    }
    off_main(move || {
        let Ok(houses) = houses(&settings) else { return Ok(Vec::new()) };
        Ok(houses.brains().unwrap_or_default().into_iter().filter_map(|b| Some(DreamPage { entry: houses.diary_of_day(&b.id, &day).ok()??, label: b.label })).collect())
    })
    .await
}

// ---------- a voice and a picture ----------

/// A reply spoken in the companion's voice, or a picture drawn for it: only when the member switched it on, at most
/// so many a day, and kept beside the brain's own things.
#[tauri::command]
pub async fn brain_media(kind: String, at_ms: i64, app: AppHandle, store: State<'_, SettingsStore>) -> Result<String, String> {
    offered()?;
    let (folder, settings) = (store.folder().to_path_buf(), store.get());
    off_main(move || {
        let _making = Held::take(&MAKING, "One is being made already.")?;
        let choice = brain::load(&folder);
        let voice = kind == "voice";
        if !(if voice { choice.voice } else { kind == "picture" && choice.pictures }) || choice.answering.is_empty() {
            return Err("That is switched off in BRAIN.".into());
        }
        let (houses, me) = (houses(&settings)?, choice.brain(&choice.answering));
        let talk = houses.talk_of_day(&me.id, &today())?;
        let line = talk.iter().find(|l| l.at_ms == at_ms && l.who == "companion").ok_or("That line is not from today.")?;
        let made = talk.iter().filter(|l| if voice { l.voice.is_some() } else { l.picture.is_some() }).count();
        let most = if voice { VOICES_A_DAY } else { PICTURES_A_DAY };
        if made >= most {
            return Err(format!("Today's {most} are made; there are more tomorrow."));
        }
        let place = brain::folder(&folder).join("media");
        std::fs::create_dir_all(&place).map_err(|_| "It could not be kept.".to_string())?;
        let made = if voice { crate::roomvoice::spoken(&settings, &line.text) } else { crate::roomdraw::drawn(&settings, &place, &line.text) };
        let bytes = made.map_err(|why| {
            log(&houses, &me.id, "error", &why);
            why
        })?;
        let ending = if voice { "mp3" } else if bytes.starts_with(&[0x89, b'P', b'N', b'G']) { "png" } else { "jpg" };
        let file = place.join(format!("{}-{at_ms}.{ending}", me.id));
        std::fs::write(&file, &bytes).map_err(|_| "It could not be kept.".to_string())?;
        let path = file.display().to_string();
        houses.set_media(&me.id, at_ms, voice.then_some(path.as_str()), (!voice).then_some(path.as_str()))?;
        log(&houses, &me.id, if voice { "voice" } else { "picture" }, "");
        let _ = app.asset_protocol_scope().allow_file(&file);
        Ok(path)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_is_a_day_and_the_one_before_is_found() {
        assert_eq!(day_before("2026-03-01", 1), "2026-02-28");
        assert_eq!(day_before("2027-01-03", 7), "2026-12-27");
        assert!(a_day("2026-12-25").is_ok() && a_day("2026-13-01").is_err() && a_day("' OR 1").is_err());
    }

    #[test]
    fn a_brain_at_work_is_said() {
        assert!(!brain_busy());
        for flag in [&ANSWERING, &MAKING, &FETCHING] {
            let _held = Held::take(flag, "busy").unwrap();
            assert!(brain_busy());
        }
        let (one, other) = (Writing::begin(), Writing::begin());
        drop(one);
        assert!(brain_busy(), "a page is still being written");
        drop(other);
        crate::cmd_reality::while_working(|| assert!(brain_busy()));
        crate::dream_room::tests::while_playing(|| assert!(brain_busy()));
        assert!(!brain_busy(), "and it ends with the work");
    }

    #[test]
    fn one_line_at_a_time() {
        static FLAG: AtomicBool = AtomicBool::new(false);
        let first = Held::take(&FLAG, "busy").unwrap();
        assert_eq!(Held::take(&FLAG, "busy").err().as_deref(), Some("busy"));
        drop(first);
        assert!(Held::take(&FLAG, "busy").is_ok(), "a turn that ends, well or not, lets the next one in");
    }

    #[test]
    fn the_note_waits_for_the_question_and_goes_only_to_the_same_session() {
        use std::cell::Cell;
        let (waits, at) = (Cell::new(0), Cell::new(Some(7)));
        assert!(when_answered(|| at.get(), || waits.get() < 3, || waits.set(waits.get() + 1)));
        assert_eq!(waits.get(), 3);
        assert!(when_answered(|| at.get(), || false, || panic!("nothing to wait for")));
        assert!(!when_answered(|| at.get(), || true, || at.set(Some(8))), "another session took its place");
        at.set(None);
        assert!(!when_answered(|| at.get(), || false, || {}), "nobody is awake");
    }

    #[test]
    fn the_days_since_the_main_rested_are_at_most_a_week() {
        use chrono::TimeZone;
        let at = |d| chrono::Local.with_ymd_and_hms(2026, 12, d, 23, 0, 0).unwrap().timestamp_millis();
        assert_eq!(days_since(at(26), "2026-12-27"), ["2026-12-26", "2026-12-27"]);
        assert_eq!(days_since(0, "2026-12-27"), ["2026-12-27"], "an older choice does not know the time");
        assert_eq!(days_since(at(1), "2026-12-27").len(), 7);
    }

    #[test]
    fn a_nameless_pair_still_has_words() {
        let n = names(&Settings::default());
        assert!(!n.companion.is_empty() && !n.member.is_empty());
    }

    /// The real programs on this computer, one made-up line each (run by hand: it uses the member's plans).
    #[test]
    #[ignore]
    fn the_plans_brains_really_answer() {
        let folder = std::env::temp_dir().join(format!("castle-brain-live-{}", std::process::id()));
        let who = Names { companion: "Lyra".into(), member: "Sam".into() };
        let system = brain::system_text(&who, &[("look", "a green raincoat".into())], "- 2026-12-24: Sam named the garden shop Rumah Daun.", None);
        let turn = brain::messages(&system, &[], &[], &brain::with_time("What did I name my shop, and what are you wearing? One short sentence.", "Friday 7:40 pm"));
        std::thread::scope(|s| {
            for kind in ["codex", "claude"] {
                let (folder, who, turn) = (&folder, &who, &turn);
                s.spawn(move || {
                    let choice = Choice::default();
                    let said = ask(folder, &choice, &choice.brain(kind), who, turn, &|_| {}).unwrap().text;
                    eprintln!("{kind}: {said}");
                    assert!(said.contains("Rumah Daun") && said.to_lowercase().contains("raincoat"), "{kind}: {said}");
                });
            }
        });
        assert_eq!(std::fs::read_dir(brain::folder(&folder).join("turns")).map(|d| d.count()).unwrap_or(0), 0, "a turn's folder goes after it");
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_engine_rests_only_when_nobody_needs_it() {
        let now = |kind: &str| Choice { answering: kind.into(), ..Choice::default() };
        assert!(engine_may_rest(false, &now("")) && engine_may_rest(false, &now("codex")));
        assert!(!engine_may_rest(false, &now("engine")), "it answers again");
        assert!(!engine_may_rest(true, &now("")), "another page is being written");
    }
}
