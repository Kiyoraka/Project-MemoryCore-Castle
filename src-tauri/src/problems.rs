//! Problem reports (his word, Dec 5 2026: "i think better make automatic report right ? in taht special
//! edition taht give out error"). Every Castle keeps the problems it meets - a page error, a pack that
//! will not start, a core panic - in `problems.json` in its settings folder (the last 200), shown in
//! Settings > About. Only a client edition sends them, to the Portfolio, while its switch is on (Settings
//! `problemReports`, on by default): at most 20 a day, the same problem once a day.
//!
//! A report is the error alone, scrubbed: no user folder, email, key or long number survives, and it
//! never carries a book, a chat, a file or anything a pack found. The member is told so in Settings.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

pub const FILE_NAME: &str = "problems.json";
/// How many problems the PC keeps.
pub const KEEP: usize = 200;
/// How many an edition sends in a day, and how long one message may be.
pub const SENT_A_DAY: usize = 20;
pub const MESSAGE: usize = 300;
pub const KINDS: [&str; 3] = ["page", "pack", "core"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Problem {
    pub kind: String,
    pub message: String,
    /// the room in front, or the pack's id
    pub place: String,
    pub version: String,
    /// the edition's slug ("" for the public Castle)
    pub edition: String,
    pub os: String,
    /// seconds since 1970
    pub at: u64,
    pub fingerprint: String,
    /// sent to the Portfolio (or passed over as the same problem already sent that day)
    #[serde(default)]
    pub sent: bool,
}

pub(crate) fn rules() -> &'static [(regex::Regex, &'static str)] {
    static RULES: OnceLock<Vec<(regex::Regex, &'static str)>> = OnceLock::new();
    RULES.get_or_init(|| {
        [
            (r"(?i)\b([a-z]):[\\/]+users[\\/]+[^\\/'\x22]+", r"$1:\Users\~"),
            (r"(?i)/(home|users)/[^/\s'\x22]+", "/$1/~"),
            (r"[\w.+-]+@[\w-]+(\.[\w-]+)+", "[hidden]"),
            (r"(?i)\bbearer\s+\S+", "Bearer [hidden]"),
            (r"\b(sk-|ghp_|gho_|github_pat_|xox[bpa]-|AKIA|AIza)[A-Za-z0-9_\-]{6,}", "[hidden]"),
            (r"\b[A-Za-z0-9_\-]{32,}\b", "[hidden]"),
            (r"\d{6,}", "[hidden]"),
        ]
        .into_iter()
        .map(|(re, to)| (regex::Regex::new(re).expect("a problem rule"), to))
        .collect()
    })
}

/// The words a report may carry: no user folder, email, key, token or long number, one line, at most
/// MESSAGE characters. Pure.
pub fn scrub(text: &str) -> String {
    let mut out: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    for (re, to) in rules() {
        out = re.replace_all(&out, *to).into_owned();
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(MESSAGE).collect()
}

/// The same problem keeps the same fingerprint whatever numbers it carries. Pure.
pub fn fingerprint(kind: &str, message: &str, place: &str) -> String {
    let bare: String = scrub(message).chars().filter(|c| !c.is_ascii_digit()).collect();
    let digest = Sha256::digest(format!("{kind}|{place}|{bare}").as_bytes());
    digest.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// A problem as it is kept, from what was met. Pure but for the version and the clock given.
pub fn problem(kind: &str, message: &str, place: &str, edition: &str, os: &str, at: u64) -> Problem {
    let kind = if KINDS.contains(&kind) { kind } else { "page" };
    let place: String = place.chars().filter(|c| c.is_ascii_alphanumeric() || "-_.".contains(*c)).take(60).collect();
    let message = scrub(message);
    Problem { fingerprint: fingerprint(kind, &message, &place), kind: kind.into(), message, place, version: env!("CARGO_PKG_VERSION").into(), edition: edition.into(), os: os.into(), at, sent: false }
}

/// The list with one more problem, the oldest dropped past KEEP. Pure.
pub fn kept_with(mut list: Vec<Problem>, p: Problem) -> Vec<Problem> {
    list.push(p);
    let over = list.len().saturating_sub(KEEP);
    list.drain(..over);
    list
}

fn day_of(at: u64) -> u64 {
    at / 86_400
}

/// Which waiting problems go now (their indexes), and which are passed over as the same problem already
/// sent today: at most SENT_A_DAY a day, each fingerprint once a day. Pure.
pub fn to_send(list: &[Problem], now: u64) -> (Vec<usize>, Vec<usize>) {
    let today = day_of(now);
    let mut sent_today: Vec<&str> = list.iter().filter(|p| p.sent && day_of(p.at) == today).map(|p| p.fingerprint.as_str()).collect();
    let (mut go, mut skip) = (Vec::new(), Vec::new());
    for (i, p) in list.iter().enumerate() {
        if p.sent {
            continue;
        }
        if day_of(p.at) != today || sent_today.contains(&p.fingerprint.as_str()) {
            skip.push(i);
        } else if sent_today.len() < SENT_A_DAY {
            sent_today.push(&p.fingerprint);
            go.push(i);
        }
    }
    (go, skip)
}

/// Whether this Castle sends: a client edition with its switch on. Pure.
pub fn sends(edition: &crate::edition::Edition, switch_on: bool) -> bool {
    !edition.is_public() && switch_on
}

// ---------- the file ----------

static FOLDER: OnceLock<PathBuf> = OnceLock::new();
static LOCK: Mutex<()> = Mutex::new(());

/// Called once at start with Castle's settings folder (the panic hook writes there too).
pub fn start(folder: &Path, sending: bool) {
    let _ = FOLDER.set(folder.to_path_buf());
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let place = info.location().map(|l| format!("{}-{}", l.file().rsplit(['/', '\\']).next().unwrap_or("core"), l.line())).unwrap_or_default();
        let message = info.payload().downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| info.payload().downcast_ref::<String>().cloned()).unwrap_or_else(|| "a panic".into());
        record("core", &message, &place);
        previous(info);
    }));
    if sending {
        std::thread::spawn(send_waiting);
    }
}

fn file() -> Option<PathBuf> {
    FOLDER.get().map(|f| f.join(FILE_NAME))
}

pub(crate) fn read(path: &Path) -> Vec<Problem> {
    std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn write(path: &Path, list: &[Problem]) {
    let _ = std::fs::write(path, serde_json::to_vec(list).unwrap_or_default());
}

pub(crate) fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub(crate) fn os() -> String {
    sysinfo::System::long_os_version().unwrap_or_else(|_| std::env::consts::OS.to_string())
}

/// Keeps one problem on the PC. Never fails loudly: a problem report must not become a problem.
pub fn record(kind: &str, message: &str, place: &str) {
    let Some(path) = file() else { return };
    let Ok(_guard) = LOCK.try_lock() else { return };
    let p = problem(kind, message, place, crate::edition::current().slug, &os(), now());
    write(&path, &kept_with(read(&path), p));
    // a report by itself or a question about one, where the member wants it (reports.rs)
    crate::reports::met(kind);
}

/// Sends what waits, by the day's rules, when this Castle sends and the card is signed in.
fn send_waiting() {
    let Some(path) = file() else { return };
    let Ok(token) = crate::market_shop::token() else { return };
    let list = {
        let Ok(_guard) = LOCK.lock() else { return };
        read(&path)
    };
    let (go, skip) = to_send(&list, now());
    if go.is_empty() && skip.is_empty() {
        return;
    }
    let batch: Vec<&Problem> = go.iter().map(|&i| &list[i]).collect();
    let ok = batch.is_empty() || crate::market_shop::call(&crate::signin::portfolio(), &token, reqwest::Method::POST, "/api/member/castle/problems", Some(serde_json::json!({ "problems": batch }))).is_ok();
    let Ok(_guard) = LOCK.lock() else { return };
    let mut now_list = read(&path);
    for p in now_list.iter_mut() {
        let went = go.iter().any(|&i| list[i].at == p.at && list[i].fingerprint == p.fingerprint) && ok;
        let passed = skip.iter().any(|&i| list[i].at == p.at && list[i].fingerprint == p.fingerprint);
        if went || passed {
            p.sent = true;
        }
    }
    write(&path, &now_list);
}

// ---------- the commands ----------

/// What Settings > About shows: the newest problems first, and whether this Castle sends them.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProblemsView {
    pub sends: bool,
    pub recent: Vec<Problem>,
}

/// A problem the page met (an error on a page, a pack that will not start).
#[tauri::command]
pub async fn problem_report(kind: String, message: String, place: String, store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<(), String> {
    let sending = sends(crate::edition::current(), store.get().problem_reports);
    tauri::async_runtime::spawn_blocking(move || {
        record(&kind, &message, &place);
        if sending {
            send_waiting();
        }
    })
    .await
    .map_err(|_| "The problem could not be kept.".to_string())
}

#[tauri::command]
pub fn problems_recent(store: tauri::State<'_, crate::settings::SettingsStore>) -> ProblemsView {
    let mut recent = file().map(|p| read(&p)).unwrap_or_default();
    recent.reverse();
    recent.truncate(20);
    ProblemsView { sends: sends(crate::edition::current(), store.get().problem_reports), recent }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_carries_no_folder_email_key_or_long_number() {
        let s = scrub("Cannot read C:\\Users\\Izwan Rahman\\Documents\\thesis.md for izwan@uni.edu.my with Bearer abc.def and sk-proj-AbCdEf123456 at 9876543210");
        assert!(!s.contains("Izwan") && !s.contains("izwan@") && !s.contains("abc.def") && !s.contains("AbCdEf") && !s.contains("9876543210"), "{s}");
        assert!(s.contains(r"C:\Users\~") && s.contains("[hidden]"));
        assert_eq!(scrub("/home/izwan/x and /Users/kiyo/y"), "/home/~/x and /Users/~/y");
        assert_eq!(scrub(&"word ".repeat(300)).chars().count(), MESSAGE, "a long message is cut");
        assert_eq!(scrub("line one\nline two"), "line one line two");
    }

    #[test]
    fn the_same_problem_keeps_its_fingerprint_whatever_its_numbers() {
        assert_eq!(fingerprint("page", "Cannot read row 12", "library"), fingerprint("page", "Cannot read row 345", "library"));
        assert_ne!(fingerprint("page", "Cannot read row 12", "library"), fingerprint("page", "Cannot read row 12", "theme"));
        let p = problem("weird", "x", "pack-rider caster/../", "izwan", "Windows 11", 0);
        assert_eq!((p.kind.as_str(), p.place.as_str()), ("page", "pack-ridercaster.."));
    }

    #[test]
    fn the_pc_keeps_the_last_two_hundred() {
        let mut list = Vec::new();
        for i in 0..(KEEP as u64 + 5) {
            list = kept_with(list, problem("page", &format!("e{i}"), "home", "", "", i));
        }
        assert_eq!(list.len(), KEEP);
        assert_eq!(list[0].at, 5);
    }

    #[test]
    fn twenty_a_day_and_each_problem_once_a_day() {
        let day = 20_000 * 86_400;
        let mut list: Vec<Problem> = (0..30).map(|i| problem("page", &format!("error kind {}", char::from(b'a' + (i % 26) as u8)), "home", "izwan", "", day + i)).collect();
        list.push(problem("page", "error kind a", "home", "izwan", "", day + 40)); // the same as the first
        list.push(problem("page", "yesterday", "home", "izwan", "", day - 10));
        let (go, skip) = to_send(&list, day + 100);
        assert_eq!(go.len(), SENT_A_DAY);
        assert!(skip.contains(&30), "the same problem again today is passed over");
        assert!(skip.contains(&31), "yesterday's waiting problem is passed over, never sent late");
        // once sent, today's count is spent
        for &i in &go {
            list[i].sent = true;
        }
        let (go2, _) = to_send(&list, day + 100);
        assert!(go2.is_empty());
    }

    #[test]
    fn only_a_client_edition_with_its_switch_on_sends() {
        let izwan = crate::edition::Edition { slug: "izwan", product_name: "MemoryCore Castle Izwan", identifier: "com.memorycore.castle.izwan", scheme: "memorycore-castle-izwan", feed: None, colours: None, db: None };
        assert!(sends(&izwan, true));
        assert!(!sends(&izwan, false));
        assert!(!sends(&crate::edition::PUBLIC, true), "the public Castle keeps its problems on the PC");
    }
}
