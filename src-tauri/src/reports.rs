//! The member's reports (his word, Dec 27 2026: "make feature auto report and manual report"): what they
//! write themselves, and what Castle met and they let it send. The words are made here once, for the preview
//! and for GitHub alike, so what the member saw is what goes. Names, folders, emails, keys and long numbers
//! are taken out first. Everything is kept in `reports.json` in Castle's settings folder; a report that
//! could not go waits there and goes later. The road itself: report_github.rs.
//!
//! The public Castle only. A client edition's problems go to Kiyo in private (problems.rs), never here.

use crate::problems::{self, Problem};
use crate::report_github::{self as github, Answer, Sent, State, REPO};
use crate::settings::{Settings, SettingsStore};
use crate::update::newer;
use base64::Engine;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use tauri::{AppHandle, Emitter};

pub const FILE_NAME: &str = "reports.json";
/// How many Castle sends by itself in a day.
pub const A_DAY: usize = 5;
/// How many reports the PC remembers, and problems the member passed over.
const KEEP: usize = 100;
/// The longest a member may write in one box, and the largest picture.
const WORDS: usize = 4000;
const PICTURE: usize = 10 * 1024 * 1024;
/// A problem was met: the page asks `report_offer` what to do about it.
pub const MET: &str = "castle://problem-met";
const VERSION: &str = env!("CARGO_PKG_VERSION");
/// A developer's build writes to this repository (a throwaway one) and nowhere else.
#[cfg(debug_assertions)]
const TEST_REPO_VAR: &str = "CASTLE_REPORT_REPO";

/// Where this Castle's reports go. Only a released Castle knows the public repository: a developer's build,
/// and the practice Castle of the manual with it, sends nothing unless a throwaway one is named.
fn repo() -> Result<String, String> {
    #[cfg(debug_assertions)]
    {
        let named = std::env::var(TEST_REPO_VAR).unwrap_or_default();
        if named.is_empty() || named.eq_ignore_ascii_case(REPO) {
            return Err("This is a developer's Castle: it sends nothing. Your report is kept here.".into());
        }
        Ok(named)
    }
    #[cfg(not(debug_assertions))]
    Ok(REPO.to_string())
}

/// What a member writes.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Wish {
    /// problem, idea or question
    pub kind: String,
    pub happened: String,
    pub expected: String,
    /// the room's name, as the top bar writes it
    pub room: String,
}

/// The words that everyone will see.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Draft {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Mine {
    pub id: String,
    /// problem, idea or question
    pub kind: String,
    /// Castle met it itself
    pub auto: bool,
    pub title: String,
    pub body: String,
    pub room: String,
    pub fingerprint: String,
    pub version: String,
    /// seconds since 1970
    pub at: u64,
    /// the issue on GitHub; none while the report waits
    pub number: Option<u64>,
    pub url: String,
    /// the issue was there already and got this member's +1
    pub plus_one: bool,
    /// a picture belongs to it, and GitHub has it
    pub picture: bool,
    /// a picture belonged to it and could not go along
    pub picture_left: bool,
    pub state: State,
    pub answers: Vec<Answer>,
    pub voices: u64,
    /// something changed since the member looked
    pub fresh: bool,
    /// why it still waits
    pub problem: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Book {
    reports: Vec<Mine>,
    /// fingerprints the member answered "Not now" to, with this version
    passed: Vec<(String, String)>,
}

// ---------- the words, pure ----------

/// The names nobody on GitHub needs: each with what stands in its place.
fn names(s: &Settings) -> Vec<(String, &'static str)> {
    let mut out = Vec::new();
    let mut add = |name: Option<String>, instead| out.extend(name.map(|n| n.trim().to_string()).filter(|n| n.chars().count() >= 3).map(|n| (n, instead)));
    add(s.member_name.clone(), "[my name]");
    add(s.companion_name.clone(), "my companion");
    add(s.room_companion_name.clone(), "my companion");
    add(std::env::var("USERNAME").or_else(|_| std::env::var("USER")).ok(), "[my name]");
    add(std::env::var("COMPUTERNAME").ok(), "[my computer]");
    out
}

/// A member's words as they may be public: line by line, no name, folder, email, key or long number, and
/// nobody is called by an @.
fn public(text: &str, names: &[(String, &'static str)], most: usize) -> String {
    let mut out: String = text.replace("\r\n", "\n").chars().filter(|c| !c.is_control() || *c == '\n').take(most).collect();
    for (re, to) in problems::rules() {
        out = re.replace_all(&out, *to).into_owned();
    }
    for (name, instead) in names {
        if let Ok(re) = regex::Regex::new(&format!(r"(?i)(^|[^\p{{L}}\p{{N}}]){}($|[^\p{{L}}\p{{N}}])", regex::escape(name))) {
            // twice: two names with one space between them share it
            for _ in 0..2 {
                out = re.replace_all(&out, |c: &regex::Captures| format!("{}{instead}{}", &c[1], &c[2])).into_owned();
            }
        }
    }
    static CALLS: OnceLock<regex::Regex> = OnceLock::new();
    let calls = CALLS.get_or_init(|| regex::Regex::new(r"@(\w)").expect("a call"));
    calls.replace_all(out.trim(), "@\u{200b}$1").into_owned()
}

/// The first line or sentence, short enough for a title.
fn headline(text: &str) -> String {
    const MOST: usize = 80;
    let line = text.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("");
    let end = line.char_indices().find(|(i, c)| ".!?".contains(*c) && line[i + c.len_utf8()..].starts_with(' ')).map(|(i, _)| i).unwrap_or(line.len());
    let line = line[..end].trim_end_matches('.');
    if line.chars().count() <= MOST {
        return line.to_string();
    }
    let cut: String = line.chars().take(MOST).collect();
    format!("{}…", cut.rsplit_once(' ').map(|(a, _)| a).unwrap_or(&cut))
}

/// A table's cell: a room, a version, a system.
fn cell(text: &str) -> String {
    text.chars().filter(|c| c.is_alphanumeric() || " .-_()".contains(*c)).take(60).collect::<String>().trim().to_string()
}

fn facts(version: &str, os: &str, room: &str) -> String {
    let mut out = format!("| Castle | {} |\n|---|---|\n| Computer | {} |\n", cell(version), cell(os));
    if !cell(room).is_empty() {
        out += &format!("| Room | {} |\n", cell(room));
    }
    out
}

/// What a member wrote, as everyone will see it.
pub fn written(wish: &Wish, names: &[(String, &'static str)], os: &str) -> Draft {
    let (before, asked) = match wish.kind.as_str() {
        "idea" => ("Idea: ", "The idea"),
        "question" => ("Question: ", "The question"),
        _ => ("", "What happened"),
    };
    let happened = public(&wish.happened, names, WORDS);
    let expected = public(&wish.expected, names, WORDS);
    let mut body = format!("### {asked}\n\n{happened}\n\n");
    if !expected.is_empty() {
        body += &format!("### What I expected\n\n{expected}\n\n");
    }
    let line = headline(&happened);
    Draft { title: if line.is_empty() { String::new() } else { format!("{before}{line}") }, body: body + &facts(VERSION, os, &wish.room) }
}

/// A problem Castle met itself: the error alone.
pub fn met_itself(p: &Problem, names: &[(String, &'static str)]) -> Draft {
    let room = cell(&p.place).to_uppercase();
    let title = match p.kind.as_str() {
        "pack" => format!("Pack did not start: {}", cell(&p.place)),
        "core" => "Castle stopped by itself".into(),
        _ if room.is_empty() => "Page error".into(),
        _ => format!("Page error in {room}"),
    };
    // a fence longer than any in the error, so its words can never leave it
    let words = public(&p.message, names, problems::MESSAGE);
    let ticks = "`".repeat(words.split(|c| c != '`').map(str::len).max().unwrap_or(0).max(2) + 1);
    Draft { title, body: format!("Castle met this by itself.\n\n{ticks}text\n{words}\n{ticks}\n\n{}", facts(&p.version, &p.os, if p.kind == "page" { &room } else { &p.place })) }
}

/// Whether a problem is a fault in Castle's own code. A sentence the core answered with ("The database is
/// not running") reaches the page as an error too, and is no fault.
fn a_fault(p: &Problem) -> bool {
    match p.kind.as_str() {
        "page" => ["TypeError: ", "ReferenceError: ", "RangeError: ", "SyntaxError: ", "InternalError: "].iter().any(|w| p.message.starts_with(w)),
        _ => true,
    }
}

/// The member's reports know this problem already, unless it was mended in a version they have: then it
/// came back.
fn known(book: &Book, fingerprint: &str) -> bool {
    book.passed.iter().any(|(f, v)| f == fingerprint && v == VERSION)
        || book.reports.iter().any(|r| r.fingerprint == fingerprint && !matches!(&r.state, State::Fixed(Some(v)) if !newer(v, VERSION) && newer(VERSION, &r.version)))
}

fn day(at: u64) -> Option<chrono::NaiveDate> {
    chrono::DateTime::from_timestamp(at as i64, 0).map(|t| t.with_timezone(&chrono::Local).date_naive())
}

/// How many went by themselves today.
fn today(book: &Book, now: u64) -> usize {
    book.reports.iter().filter(|r| r.auto && day(r.at) == day(now)).count()
}

/// The newest problem that may be offered: a fault of the public Castle, of this version, from the last
/// day, that the member has not answered yet.
fn offer<'a>(problems: &'a [Problem], book: &Book, now: u64) -> Option<&'a Problem> {
    if today(book, now) >= A_DAY {
        return None;
    }
    problems.iter().rev().find(|p| p.edition.is_empty() && p.version == VERSION && now.saturating_sub(p.at) < 86_400 && a_fault(p) && !known(book, &p.fingerprint))
}

/// A picture from the page: a PNG, whole and not too large.
fn picture_of(data_url: &str) -> Result<Vec<u8>, String> {
    let odd = || "The picture could not be read.".to_string();
    let bytes = base64::engine::general_purpose::STANDARD.decode(data_url.strip_prefix("data:image/png;base64,").ok_or_else(odd)?).map_err(|_| odd())?;
    if bytes.len() > PICTURE {
        return Err("The picture is too large. Crop it, or leave it out.".into());
    }
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") { Ok(bytes) } else { Err(odd()) }
}

// ---------- the book ----------

static APP: OnceLock<AppHandle> = OnceLock::new();
static LOCK: Mutex<()> = Mutex::new(());
/// One report on its way at a time, so the same one never goes twice.
static ROAD: Mutex<()> = Mutex::new(());

fn read(folder: &Path) -> Book {
    std::fs::read(folder.join(FILE_NAME)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// Changes the book, and answers with what `change` gives. Written beside the file first, then swapped in.
fn change<T>(folder: &Path, change: impl FnOnce(&mut Book) -> T) -> Result<T, String> {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut book = read(folder);
    let out = change(&mut book);
    // the oldest that arrived go first; one that waits is never forgotten
    while book.reports.len() > KEEP {
        let Some(i) = book.reports.iter().position(|r| r.number.is_some()) else { break };
        book.reports.remove(i);
    }
    let over = book.passed.len().saturating_sub(KEEP);
    book.passed.drain(..over);
    let failed = |_| "Your reports could not be kept on this computer.".to_string();
    let partial = folder.join("reports.json.partial");
    std::fs::write(&partial, serde_json::to_vec_pretty(&book).unwrap_or_default()).map_err(failed)?;
    std::fs::rename(&partial, folder.join(FILE_NAME)).map_err(failed)?;
    Ok(out)
}

fn picture_file(folder: &Path, id: &str) -> PathBuf {
    folder.join(format!("report-{id}.png"))
}

fn id_of(at: u64, words: &str) -> String {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    Sha256::digest(format!("{at}|{nanos}|{}|{words}", std::process::id()).as_bytes()).iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// Sends one that waits, and writes down what became of it. A report that cannot go keeps waiting, with why.
fn go(folder: &Path, repo: Result<String, String>, id: &str) -> Result<Mine, String> {
    let _one = ROAD.lock().unwrap_or_else(|e| e.into_inner());
    let gone = || "That report is not here any more.".to_string();
    let mine = read(folder).reports.into_iter().find(|r| r.id == id).ok_or_else(gone)?;
    if mine.number.is_some() {
        return Ok(mine);
    }
    let picture = Some(picture_file(folder, id)).filter(|_| mine.picture);
    let report = github::Report { title: mine.title.clone(), body: mine.body.clone(), fingerprint: Some(mine.fingerprint.clone()), picture };
    let sent = repo.and_then(|repo| github::send(&repo, &report, &mine.version));
    let after = change(folder, |book| {
        let r = book.reports.iter_mut().find(|r| r.id == id)?;
        match &sent {
            Ok(Sent::New { number, url, picture }) => (r.number, r.url, r.picture_left, r.voices) = (Some(*number), url.clone(), r.picture && !picture, 1),
            // a member's own words carry a mark nobody else has: this is their report, whose answer was lost
            Ok(Sent::PlusOne { number, url }) => (r.number, r.url, r.plus_one) = (Some(*number), url.clone(), r.auto),
            Ok(Sent::FixedIn { number, url, version }) => (r.number, r.url, r.plus_one, r.state) = (Some(*number), url.clone(), true, State::Fixed(Some(version.clone()))),
            Err(_) => {}
        }
        r.picture = r.picture && !r.picture_left;
        r.problem = sent.as_ref().err().cloned().unwrap_or_default();
        Some(r.clone())
    })?
    .ok_or_else(gone)?;
    if after.number.is_some() {
        let _ = std::fs::remove_file(picture_file(folder, id));
    }
    Ok(after)
}

/// Everything that waits goes now. Stops at the first that cannot: the next would not either.
fn go_waiting(folder: &Path) {
    let waiting: Vec<String> = read(folder).reports.iter().filter(|r| r.number.is_none()).map(|r| r.id.clone()).collect();
    for id in waiting {
        if go(folder, repo(), &id).is_ok_and(|r| r.number.is_none()) {
            break;
        }
    }
}

/// Reads the states and answers back from GitHub.
fn refresh(folder: &Path, repo: &str) -> Result<(), String> {
    let numbers: Vec<u64> = read(folder).reports.iter().rev().filter_map(|r| r.number).take(50).collect();
    let now = github::standing(repo, &numbers)?;
    change(folder, |book| {
        for r in &mut book.reports {
            let Some(s) = now.iter().find(|s| Some(s.number) == r.number) else { continue };
            r.fresh |= r.state != s.state || r.answers.len() < s.answers.len();
            (r.state, r.answers, r.voices) = (s.state.clone(), s.answers.clone(), s.voices);
        }
    })
}

/// The public Castle's own; a client edition has none of this.
fn here() -> bool {
    crate::edition::current().is_public()
}

/// Called once at start: what waited goes, a while after the start's own work.
pub fn start(app: &AppHandle, folder: PathBuf) {
    let _ = APP.set(app.clone());
    if !here() {
        return;
    }
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(90));
        if read(&folder).reports.iter().any(|r| r.number.is_none()) {
            go_waiting(&folder);
        }
    });
}

/// problems.rs kept a problem. Castle's own stop is left for the next start: nothing more is asked of a
/// Castle that is ending.
pub fn met(kind: &str) {
    if kind != "core" && here() {
        if let Some(app) = APP.get() {
            let _ = app.emit_to("main", MET, ());
        }
    }
}

// ---------- the commands ----------

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    /// false in a client edition: nothing of this is shown there
    pub here: bool,
    /// newest first
    pub reports: Vec<Mine>,
    pub today: usize,
    pub a_day: usize,
}

fn view(folder: &Path) -> View {
    let mut book = read(folder);
    book.reports.reverse();
    View { here: here(), today: today(&book, problems::now()), a_day: A_DAY, reports: book.reports }
}

async fn apart<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    if !here() {
        return Err("This Castle sends its problems to its own maker.".into());
    }
    tauri::async_runtime::spawn_blocking(work).await.map_err(|_| "The report could not be made.".to_string())?
}

type Store<'a> = tauri::State<'a, SettingsStore>;

#[tauri::command]
pub fn reports_list(store: Store<'_>) -> View {
    view(&store.folder())
}

/// What waited goes, and the states are read again.
#[tauri::command]
pub async fn reports_refresh(store: Store<'_>) -> Result<View, String> {
    let folder = store.folder();
    apart(move || {
        go_waiting(&folder);
        if read(&folder).reports.iter().any(|r| r.number.is_some()) {
            refresh(&folder, &repo()?)?;
        }
        Ok(view(&folder))
    })
    .await
}

/// The member looked at their list.
#[tauri::command]
pub async fn reports_looked(store: Store<'_>) -> Result<(), String> {
    let folder = store.folder();
    apart(move || change(&folder, |book| book.reports.iter_mut().for_each(|r| r.fresh = false))).await
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    /// GitHub's own program is on this computer
    pub program: bool,
    pub name: Option<String>,
    /// why there is no name
    pub why: String,
}

#[tauri::command]
pub async fn reports_account() -> Result<Account, String> {
    apart(|| {
        let program = crate::dev_new::gh_program().is_some();
        Ok(match repo().and_then(|_| github::account()) {
            Ok(name) => Account { program, name: Some(name), why: String::new() },
            Err(why) => Account { program, name: None, why },
        })
    })
    .await
}

/// What everyone will see, word for word.
#[tauri::command]
pub async fn report_preview(wish: Wish, store: Store<'_>) -> Result<Draft, String> {
    let names = names(&store.get());
    apart(move || Ok(written(&wish, &names, &problems::os()))).await
}

/// Keeps a report on this computer and sends it. The answer says whether it went or waits.
#[tauri::command]
pub async fn report_send(wish: Wish, picture: Option<String>, store: Store<'_>) -> Result<Mine, String> {
    let (folder, names) = (store.folder(), names(&store.get()));
    apart(move || {
        let draft = written(&wish, &names, &problems::os());
        if draft.title.is_empty() {
            return Err("Write what happened first.".into());
        }
        let at = problems::now();
        let id = id_of(at, &draft.body);
        if let Some(picture) = &picture {
            std::fs::write(picture_file(&folder, &id), picture_of(picture)?).map_err(|_| "The picture could not be kept.".to_string())?;
        }
        let kind = if ["idea", "question"].contains(&wish.kind.as_str()) { wish.kind.clone() } else { "problem".into() };
        let mine = Mine { id: id.clone(), kind, title: draft.title, body: draft.body, room: cell(&wish.room), fingerprint: id.clone(), version: VERSION.into(), at, picture: picture.is_some(), ..Mine::default() };
        change(&folder, |book| book.reports.push(mine))?;
        go(&folder, repo(), &id)
    })
    .await
}

/// A problem Castle met, for the member to decide about.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    pub fingerprint: String,
    pub kind: String,
    pub draft: Draft,
}

fn all_problems(folder: &Path) -> Vec<Problem> {
    problems::read(&folder.join(problems::FILE_NAME))
}

/// The problem to ask about or to send, or none. Nothing is offered once the member said never.
#[tauri::command]
pub async fn report_offer(store: Store<'_>) -> Result<Option<Offer>, String> {
    let settings = store.get();
    let folder = store.folder();
    if !here() || settings.report_problems == "never" {
        return Ok(None);
    }
    apart(move || {
        let list = all_problems(&folder);
        let names = names(&settings);
        Ok(offer(&list, &read(&folder), problems::now()).map(|p| Offer { fingerprint: p.fingerprint.clone(), kind: p.kind.clone(), draft: met_itself(p, &names) }))
    })
    .await
}

/// Sends a problem Castle met: the member pressed Send, or lets Castle send by itself.
#[tauri::command]
pub async fn report_problem(fingerprint: String, store: Store<'_>) -> Result<Mine, String> {
    let (folder, names) = (store.folder(), names(&store.get()));
    apart(move || {
        let list = all_problems(&folder);
        let p = list.iter().rev().find(|p| p.fingerprint == fingerprint && p.edition.is_empty()).ok_or("That problem is not here any more.")?;
        let draft = met_itself(p, &names);
        let at = problems::now();
        let id = id_of(at, &draft.body);
        let mine = Mine { id: id.clone(), kind: "problem".into(), auto: true, title: draft.title, body: draft.body, room: cell(&p.place), fingerprint, version: p.version.clone(), at, ..Mine::default() };
        // asked and written in one hold of the book, so two presses make one report
        change(&folder, |book| {
            if known(book, &mine.fingerprint) {
                return Err("This one is in your list already.".to_string());
            }
            if today(book, at) >= A_DAY {
                return Err(format!("{A_DAY} went today already. It can wait until tomorrow."));
            }
            book.reports.push(mine);
            Ok(())
        })??;
        go(&folder, repo(), &id)
    })
    .await
}

/// "Not now": this problem is not offered again in this version.
#[tauri::command]
pub async fn report_pass(fingerprint: String, store: Store<'_>) -> Result<(), String> {
    let folder = store.folder();
    let fingerprint: String = fingerprint.chars().filter(char::is_ascii_hexdigit).take(16).collect();
    apart(move || change(&folder, |book| book.passed.push((fingerprint, VERSION.into())))).await
}

/// One that waits is simply forgotten; one that went is taken back on GitHub.
#[tauri::command]
pub async fn report_take_back(id: String, store: Store<'_>) -> Result<View, String> {
    let folder = store.folder();
    apart(move || {
        let _one = ROAD.lock().unwrap_or_else(|e| e.into_inner());
        let mine = read(&folder).reports.into_iter().find(|r| r.id == id).ok_or("That report is not here any more.")?;
        if let Some(number) = mine.number {
            github::take_back(&repo()?, number, !mine.plus_one)?;
        }
        let _ = std::fs::remove_file(picture_file(&folder, &mine.id));
        change(&folder, |book| {
            book.reports.retain(|r| r.id != id);
            // a problem taken back is not offered again
            if mine.auto {
                book.passed.push((mine.fingerprint.clone(), VERSION.into()));
            }
        })?;
        Ok(view(&folder))
    })
    .await
}

/// The room as it looks now, as a picture kept only in the page until the member adds it. Windows only: on a
/// Mac the page offers to choose a picture instead.
#[tauri::command]
pub async fn report_picture(window: tauri::WebviewWindow) -> Result<String, String> {
    #[cfg(windows)]
    {
        let data = crate::browser_native::capture(window.as_ref(), r#"{"format":"png"}"#, std::time::Duration::from_secs(8)).await?;
        Ok(format!("data:image/png;base64,{data}"))
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        Err("Choose a picture instead.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn who() -> Vec<(String, &'static str)> {
        vec![("Rin Tan".into(), "[my name]"), ("Lyra".into(), "my companion"), ("rin".into(), "[my name]")]
    }

    fn wish(kind: &str, happened: &str, expected: &str) -> Wish {
        Wish { kind: kind.into(), happened: happened.into(), expected: expected.into(), room: "MUSIC STUDIO".into() }
    }

    #[test]
    fn nothing_private_leaves() {
        let w = wish("problem", "Lyra stops when Rin Tan opens C:\\Users\\Rin Tan\\Music\\a.mp3.\r\nKey sk-proj-AbCdEf123456, mail rin@mail.test, id 0123456789\nLyra Lyra rin", "@Kiyoraka to look at /home/rin/x");
        let d = written(&w, &who(), "Windows 11 (26100)");
        for private in ["Rin", "rin", "Lyra", "AbCdEf", "mail.test", "0123456789", "@K"] {
            assert!(!d.body.contains(private) && !d.title.contains(private), "{private} in {d:?}");
        }
        assert!(d.body.contains("my companion my companion [my name]"), "{}", d.body);
        assert_eq!(public("Lyrar and Lyra's lyrics, during", &who(), 99), "Lyrar and my companion's lyrics, during", "a name inside a word is no name");
    }

    #[test]
    fn a_written_report_has_a_title_its_words_and_the_facts() {
        let d = written(&wish("problem", "The song stops when I open STUDIO. It begins again later.\n\nTwice today.", "It goes on."), &[], "Windows 11 (26100)");
        assert_eq!(d.title, "The song stops when I open STUDIO");
        assert_eq!(d.body, format!("### What happened\n\nThe song stops when I open STUDIO. It begins again later.\n\nTwice today.\n\n### What I expected\n\nIt goes on.\n\n| Castle | {VERSION} |\n|---|---|\n| Computer | Windows 11 (26100) |\n| Room | MUSIC STUDIO |\n"));
        let idea = written(&wish("idea", "Notes of my own", ""), &[], "macOS 15");
        assert!(idea.title == "Idea: Notes of my own" && idea.body.starts_with("### The idea\n\nNotes") && !idea.body.contains("expected"));
        assert_eq!(written(&wish("idea", " \n ", "x"), &[], "").title, "", "nothing written, nothing to send");
        let long = headline(&"word ".repeat(40));
        assert!(long.chars().count() <= 81 && long.ends_with("word…"), "{long}");
        assert_eq!(headline("Version 0.18.0 is slow"), "Version 0.18.0 is slow");
        let odd = written(&Wish { room: "A | B\n| C |".into(), ..wish("problem", "x", "") }, &[], "");
        assert!(odd.body.contains("| Room | A  B C |"), "{}", odd.body);
    }

    fn problem(message: &str, place: &str, at: u64) -> Problem {
        problems::problem("page", message, place, "", "Windows 11", at)
    }

    #[test]
    fn a_problem_of_castles_own_is_the_error_alone() {
        let d = met_itself(&problem("TypeError: x of ``` Lyra @kiyo", "studio", 0), &who());
        assert_eq!(d.title, "Page error in STUDIO");
        assert!(d.body.contains("````text\nTypeError: x of ``` my companion @\u{200b}kiyo\n````\n"), "{}", d.body);
        assert_eq!(met_itself(&Problem { kind: "core".into(), ..problem("a panic", "pty.rs-12", 0) }, &[]).title, "Castle stopped by itself");
    }

    #[test]
    fn only_a_new_fault_is_offered_and_five_a_day() {
        let now = 1_790_000_000;
        let fault = problem("TypeError: a is not a function", "studio", now - 60);
        let words = problem("The database is not running.", "library", now - 30);
        let list = vec![problem("TypeError: old", "home", now - 90_000), fault.clone(), words, Problem { edition: "izwan".into(), ..problem("TypeError: b", "home", now) }, Problem { version: "0.1.0".into(), ..problem("TypeError: c", "home", now) }];
        let mut book = Book::default();
        assert_eq!(offer(&list, &book, now), Some(&fault));
        book.passed.push((fault.fingerprint.clone(), "0.1.0".into()));
        assert_eq!(offer(&list, &book, now), Some(&fault), "passed over in an older version");
        book.passed.push((fault.fingerprint.clone(), VERSION.into()));
        assert_eq!(offer(&list, &book, now), None);

        let sent = |state| Mine { fingerprint: fault.fingerprint.clone(), auto: true, at: now - 200_000, version: "0.1.0".into(), state, ..Mine::default() };
        let with = |state| Book { reports: vec![sent(state)], passed: vec![] };
        assert_eq!(offer(&list, &with(State::Sent), now), None);
        assert_eq!(offer(&list, &with(State::Fixed(Some("99.0.0".into()))), now), None, "mended in a version they do not have");
        assert_eq!(offer(&list, &with(State::Fixed(Some("0.2.0".into()))), now), Some(&fault), "it came back");

        let five = Book { reports: (0..5).map(|i| Mine { fingerprint: format!("{i}"), auto: true, at: now, ..Mine::default() }).collect(), passed: vec![] };
        assert_eq!((today(&five, now), offer(&list, &five, now)), (5, None));
        assert_eq!(today(&five, now + 2 * 86_400), 0);
    }

    #[test]
    fn a_picture_is_a_png_or_nothing() {
        let url = |bytes: &[u8]| format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes));
        assert!(picture_of(&url(b"\x89PNG\r\n\x1a\nrest")).is_ok());
        assert!(picture_of(&url(b"<svg>")).is_err() && picture_of("https://a.b/c.png").is_err());
    }

    #[test]
    fn the_book_keeps_what_waits_and_forgets_the_oldest_that_went() {
        let folder = std::env::temp_dir().join(format!("castle-reports-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        change(&folder, |b| b.reports = (0..KEEP as u64 + 3).map(|i| Mine { id: format!("{i}"), number: (i > 1).then_some(i), ..Mine::default() }).collect()).unwrap();
        let ids: Vec<String> = read(&folder).reports.iter().take(3).map(|r| r.id.clone()).collect();
        assert_eq!(ids, ["0", "1", "5"], "the two that wait stay");
        std::fs::write(folder.join(FILE_NAME), "not json").unwrap();
        assert!(read(&folder).reports.is_empty());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_developers_build_never_writes_to_the_public_repository() {
        assert!(repo().is_err() || !repo().unwrap().eq_ignore_ascii_case(REPO));
    }

    /// Kept, sent, read back: CASTLE_REPORT_TEST_REPO=<owner/name>, a private throwaway one.
    #[test]
    #[ignore = "writes to a throwaway repository on GitHub"]
    fn a_report_goes_and_comes_back() {
        let repo = std::env::var("CASTLE_REPORT_TEST_REPO").expect("name a throwaway repository");
        assert_ne!(repo.to_lowercase(), REPO.to_lowercase(), "never the public one");
        let folder = std::env::temp_dir().join(format!("castle-reports-live-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let d = written(&wish("problem", "Test: the book's own report", ""), &[], "Windows 11");
        let id = id_of(1, &d.body);
        image::RgbImage::from_pixel(20, 20, image::Rgb([200, 90, 120])).save(picture_file(&folder, &id)).unwrap();
        change(&folder, |b| b.reports.push(Mine { id: id.clone(), title: d.title, body: d.body, fingerprint: id.clone(), version: VERSION.into(), picture: true, ..Mine::default() })).unwrap();
        let waits = go(&folder, Ok("Kiyoraka/not-there-at-all".into()), &id).unwrap();
        assert!(waits.number.is_none() && !waits.problem.is_empty() && picture_file(&folder, &id).is_file(), "it waits, whole: {waits:?}");
        let went = go(&folder, Ok(repo.clone()), &id).unwrap();
        assert!(went.number.is_some() && went.picture && !went.plus_one && went.problem.is_empty(), "{went:?}");
        assert!(!picture_file(&folder, &id).exists());
        assert_eq!(go(&folder, Ok(repo.clone()), &id).unwrap().number, went.number, "once");
        refresh(&folder, &repo).unwrap();
        assert_eq!((read(&folder).reports[0].state.clone(), read(&folder).reports[0].fresh), (State::Sent, false));
        github::take_back(&repo, went.number.unwrap(), true).unwrap();
        refresh(&folder, &repo).unwrap();
        assert_eq!((read(&folder).reports[0].state.clone(), read(&folder).reports[0].fresh), (State::Closed, true));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
