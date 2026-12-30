//! The downloader in BROWSER (ported from the Alice Keep's Phase 192, browser-downloads-2). Every download
//! a page starts comes here, a pasted link too.
//!
//! - **Parts at once**: a server that allows ranges gives a big file in up to eight parts fetched together
//!   into one pre-sized `.part` file; otherwise one stream.
//! - **Pause and resume**: each download keeps a state file beside its `.part` (the address, the size, each
//!   part's reached byte, the ETag); resume goes on from there, after a pause, a closed Castle or a dropped
//!   line. A changed file (its ETag) or a server that stops allowing ranges starts it over, and the card
//!   says so.
//! - **The queue**: three at a time. **Folders**: the member's folder, sorted by type unless turned off.
//! - **Windows' mark**: on Windows every finished file carries `Zone.Identifier` (ZoneId=3), so
//!   SmartScreen and Defender still check it when it is opened.
//! - **The guards**: the address goes through the browser's guard and Google's lists first; a dangerous
//!   one is refused.
//! - **The list** survives a restart in the settings folder (`downloads.json`); a private tab's download is
//!   never written there.

use serde::{Deserialize, Serialize};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

/// The most downloads running at once, and parts per file.
pub const RUNNING: usize = 3;
pub const PARTS: usize = 8;
/// A file smaller than this is one stream; each part is at least this big.
const PART_MIN: u64 = 1024 * 1024;
const LIST_FILE: &str = "downloads.json";
pub const STATE_EVENT: &str = "downloads-state";
const AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

// ---------------------------------------------------------------------------------------------------
// Pure rules
// ---------------------------------------------------------------------------------------------------

/// The folder a file is sorted into, by its extension.
pub fn category_of(name: &str) -> &'static str {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "mp4" | "mkv" | "webm" | "mov" | "avi" | "wmv" | "flv" | "m4v" | "3gp" | "ts" => "Video",
        "mp3" | "m4a" | "aac" | "flac" | "wav" | "ogg" | "opus" | "wma" => "Music",
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "txt" | "csv" | "rtf" | "odt" | "epub" | "md" => "Documents",
        "exe" | "msi" | "msix" | "appx" | "bat" | "cmd" | "apk" | "dmg" => "Programs",
        "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "iso" | "tgz" => "Compressed",
        _ => "Other",
    }
}

/// A file name made safe for Windows: no path, no reserved characters, never empty, at most 180 characters.
pub fn safe_name(name: &str) -> String {
    let last = name.rsplit(['/', '\\']).next().unwrap_or("");
    let clean: String = last.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '_' } else { c }).collect();
    let clean = clean.trim().trim_matches('.').to_string();
    let reserved = ["CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "LPT1", "LPT2", "LPT3"];
    let stem = clean.split('.').next().unwrap_or("").to_ascii_uppercase();
    let clean = if clean.is_empty() || reserved.contains(&stem.as_str()) { format!("download{}", if clean.is_empty() { String::new() } else { format!("-{clean}") }) } else { clean };
    clean.chars().take(180).collect()
}

/// The file name from a `Content-Disposition` header, else from the address's last part.
pub fn name_from(disposition: Option<&str>, url: &str) -> String {
    if let Some(d) = disposition {
        let lower = d.to_ascii_lowercase();
        if let Some(i) = lower.find("filename*=") {
            let v = d[i + 10..].split(';').next().unwrap_or("").trim();
            let v = v.rsplit("''").next().unwrap_or(v).trim_matches('"');
            let decoded = percent_decode(v);
            if !decoded.is_empty() {
                return safe_name(&decoded);
            }
        }
        if let Some(i) = lower.find("filename=") {
            let v = d[i + 9..].split(';').next().unwrap_or("").trim().trim_matches('"');
            if !v.is_empty() {
                return safe_name(v);
            }
        }
    }
    let path = url.split(['?', '#']).next().unwrap_or("");
    let last = path.rsplit('/').next().unwrap_or("");
    safe_name(&percent_decode(last))
}

pub(crate) fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Some(Ok(v)) = s.get(i + 1..i + 3).map(|hex| u8::from_str_radix(hex, 16)) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A path in the folder that does not overwrite anything: `name (1).ext`, `name (2).ext` and so on. A name another
/// download has `taken` is passed over too: its file may not be on the disk yet.
fn free_path(folder: &Path, name: &str, taken: impl Fn(&Path) -> bool) -> PathBuf {
    let free = |p: &Path| !p.exists() && !part_of(p).exists() && !taken(p);
    let first = folder.join(name);
    if free(&first) {
        return first;
    }
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i..]),
        _ => (name, ""),
    };
    (1..10_000).map(|n| folder.join(format!("{stem} ({n}){ext}"))).find(|p| free(p)).unwrap_or(first)
}

/// Whether a download on the list still holds this name. A finished one does not: its file speaks for itself. Letters are compared without case, as Windows and macOS keep names.
fn name_taken(items: &[Item], path: &Path) -> bool {
    let key = |p: &str| p.replace('\\', "/").to_lowercase();
    let want = key(&path.display().to_string());
    items.iter().any(|i| !i.path.is_empty() && i.state != "done" && key(&i.path) == want)
}

pub fn part_of(path: &Path) -> PathBuf {
    PathBuf::from(format!("{}.part", path.display()))
}

fn state_of(path: &Path) -> PathBuf {
    PathBuf::from(format!("{}.part.json", path.display()))
}

/// The byte ranges of a file split into parts (inclusive ends), each at least PART_MIN.
pub fn split_parts(size: u64, most: usize) -> Vec<Part> {
    if size == 0 {
        return vec![Part { start: 0, end: 0, pos: 0 }];
    }
    let n = ((size / PART_MIN).max(1) as usize).min(most.max(1)) as u64;
    let step = size / n;
    (0..n)
        .map(|i| {
            let start = i * step;
            let end = if i == n - 1 { size - 1 } else { (i + 1) * step - 1 };
            Part { start, end, pos: start }
        })
        .collect()
}

/// Whether a saved download must start over: the file changed, or ranges are no longer allowed.
pub fn must_restart(saved_etag: &str, now_etag: &str, ranges: bool) -> bool {
    !ranges || (!saved_etag.is_empty() && !now_etag.is_empty() && saved_etag != now_etag)
}

/// A page's cookies as one `Cookie` header, so a signed-in download still works when Castle fetches it.
pub fn cookie_header(pairs: &[(String, String)]) -> String {
    pairs.iter().filter(|(n, _)| !n.is_empty()).map(|(n, v)| format!("{n}={v}")).collect::<Vec<_>>().join("; ")
}

/// Whether Castle's own fetch was refused in a way the webview's own download may still get past (a
/// sign-in wall, or the page instead of the file).
pub fn needs_native(error: &str) -> bool {
    error.starts_with("The server refused") || error.starts_with("The server sent a web page")
}

/// Marks a finished file as from the internet (Windows' `Zone.Identifier` stream); nothing elsewhere. A private
/// tab's file carries the mark without its addresses.
pub fn mark_from_internet(path: &Path, url: &str, referer: &str, private: bool) {
    let (url, referer) = if private { (PRIVATE_SOURCE, "") } else { (url, referer) };
    // the mark is a stream of the file: written to a path with no file, it would make an empty one
    #[cfg(windows)]
    if path.is_file() {
        let _ = std::fs::write(format!("{}:Zone.Identifier", path.display()), zone_text(url, referer));
    }
    // macOS keeps its own quarantine mark for what a person opens; the words are not written there
    #[cfg(not(windows))]
    let _ = (path, zone_text(url, referer));
}

/// What the mark of a private tab's file names in place of its address.
const PRIVATE_SOURCE: &str = "about:internet";

/// The words Windows reads to know a file came from the internet.
pub fn zone_text(url: &str, referer: &str) -> String {
    let mut s = String::from("[ZoneTransfer]\r\nZoneId=3\r\n");
    if !referer.is_empty() {
        s.push_str(&format!("ReferrerUrl={referer}\r\n"));
    }
    s.push_str(&format!("HostUrl={url}\r\n"));
    s
}

// ---------------------------------------------------------------------------------------------------
// The state of one download
// ---------------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
pub struct Part {
    pub start: u64,
    pub end: u64,
    /// The next byte to fetch.
    pub pos: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Saved {
    url: String,
    size: Option<u64>,
    etag: String,
    ranges: bool,
    parts: Vec<Part>,
}

/// How far each private download got, by its path: it holds the address, so it is kept in memory and never on the disk.
static PRIVATE: Mutex<Vec<(PathBuf, Saved)>> = Mutex::new(Vec::new());

fn read_state(path: &Path, private: bool) -> Option<Saved> {
    if private {
        return PRIVATE.lock().unwrap().iter().find(|(p, _)| p == path).map(|(_, s)| s.clone());
    }
    std::fs::read_to_string(state_of(path)).ok().and_then(|t| serde_json::from_str(&t).ok())
}

fn write_state(path: &Path, private: bool, state: Saved) {
    // a cancelled one whose line has gone quiet may take long to stop: it writes nothing meanwhile
    // (the list stays locked while it writes, so a cancel's clean-up always comes after)
    let name = path.display().to_string();
    let b = book().lock().unwrap();
    if b.items.iter().any(|i| i.state == "removed" && i.path == name) {
        return;
    }
    if private {
        let mut kept = PRIVATE.lock().unwrap();
        kept.retain(|(p, _)| p != path);
        kept.push((path.to_path_buf(), state));
    } else if let Ok(t) = serde_json::to_string(&state) {
        let _ = std::fs::write(state_of(path), t);
    }
}

fn drop_state(path: &Path) {
    PRIVATE.lock().unwrap().retain(|(p, _)| p != path);
    let _ = std::fs::remove_file(state_of(path));
}

/// A cancelled download leaves nothing: its half file and its state go.
fn forget_half(path: &str) {
    if !path.is_empty() {
        remove_half(Path::new(path));
        drop_state(Path::new(path));
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Item {
    pub id: u64,
    pub url: String,
    pub name: String,
    pub path: String,
    pub category: String,
    /// queued | running | paused | done | failed
    pub state: String,
    pub size: Option<u64>,
    pub done: u64,
    pub parts: u32,
    pub speed: u64,
    pub line: String,
    pub private: bool,
    pub referer: String,
    /// file | video
    pub kind: String,
    /// The video's chosen format.
    pub format: String,
    pub finished_at: u64,
    /// Only Castle's own fetch can pause; the webview's own fallback cannot.
    pub pausable: bool,
    /// The tab it came from (0: a pasted link or a pop-up), for the webview's own fallback.
    pub tab: u32,
    #[serde(skip)]
    pub cookies: String,
}

/// A page's own download that failed gives its name back. Resume then makes it one of Castle's own, with a name taken
/// afresh, and Cancel has no file to touch.
fn give_back(i: &mut Item) {
    if i.state == "failed" && !i.pausable {
        i.path.clear();
        i.pausable = true;
    }
}

/// The items worth keeping on disk: never a private tab's, nor one that was cancelled and is still stopping.
pub fn persisted(items: &[Item]) -> Vec<Item> {
    items.iter().filter(|i| !i.private && i.state != "removed").cloned().map(|mut i| {
        match i.state.as_str() {
            // nothing starts by itself after a restart
            "running" | "queued" => {
                i.state = "paused".into();
                i.speed = 0;
            }
            // the page that carried it is gone
            "native" => {
                i.state = "failed".into();
                i.line = "Castle closed before the page's own download finished.".into();
            }
            _ => {}
        }
        give_back(&mut i);
        i.cookies.clear();
        i
    }).collect()
}

// ---------------------------------------------------------------------------------------------------
// Fetching
// ---------------------------------------------------------------------------------------------------

pub struct Probe {
    pub size: Option<u64>,
    pub ranges: bool,
    pub etag: String,
    pub name: String,
    /// The server answered with a web page, not a file (a sign-in wall).
    pub page: bool,
}

fn client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .user_agent(AGENT)
        .connect_timeout(Duration::from_secs(15))
        .timeout(None::<Duration>)
        .build()
        .map_err(|e| e.to_string())
}

fn request(c: &reqwest::blocking::Client, url: &str, referer: &str, cookies: &str) -> reqwest::blocking::RequestBuilder {
    let mut r = c.get(url);
    if !referer.is_empty() {
        r = r.header("Referer", referer);
    }
    if !cookies.is_empty() {
        r = r.header("Cookie", cookies);
    }
    r
}

/// One small ask (`bytes=0-0`) for the size, whether ranges work, the ETag and the name.
pub fn probe(url: &str, referer: &str, cookies: &str) -> Result<Probe, String> {
    let c = client()?;
    let resp = request(&c, url, referer, cookies).header("Range", "bytes=0-0").send().map_err(|_| "The server could not be reached.".to_string())?;
    let status = resp.status().as_u16();
    if status == 401 || status == 403 {
        return Err(format!("The server refused the download ({status})."));
    }
    if !(200..300).contains(&status) {
        return Err(format!("The server answered {status}."));
    }
    let h = resp.headers();
    let text = |k: &str| h.get(k).and_then(|v| v.to_str().ok()).map(str::to_string);
    let etag = text("etag").unwrap_or_default();
    let name = name_from(text("content-disposition").as_deref(), url);
    let page = text("content-type").is_some_and(|t| t.starts_with("text/html")) && text("content-disposition").is_none();
    let (size, ranges) = if status == 206 {
        let total = text("content-range").and_then(|r| r.rsplit('/').next().and_then(|n| n.trim().parse::<u64>().ok()));
        (total, total.is_some())
    } else {
        (text("content-length").and_then(|n| n.parse::<u64>().ok()), false)
    };
    Ok(Probe { size, ranges, etag, name, page })
}

/// Fetches one part into the file at its offset, moving `pos` as it goes; stops when `stop` is set.
fn fetch_part(c: &reqwest::blocking::Client, url: &str, referer: &str, cookies: &str, file: &Path, part: Arc<Mutex<Part>>, ranged: bool, stop: Arc<AtomicBool>, moved: Arc<AtomicU64>) -> Result<(), String> {
    let (pos, end) = {
        let p = part.lock().unwrap();
        (p.pos, p.end)
    };
    if ranged && pos > end {
        return Ok(());
    }
    let mut req = request(c, url, referer, cookies);
    if ranged {
        req = req.header("Range", format!("bytes={pos}-{end}"));
    }
    let mut resp = req.send().map_err(|_| "The line dropped.".to_string())?;
    if ranged && resp.status().as_u16() != 206 {
        return Err("The server stopped allowing parts.".into());
    }
    let mut out = std::fs::OpenOptions::new().write(true).open(file).map_err(|_| "The file could not be written.".to_string())?;
    out.seek(SeekFrom::Start(if ranged { pos } else { 0 })).map_err(|_| "The file could not be written.".to_string())?;
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        if stop.load(Ordering::Relaxed) {
            return Ok(());
        }
        let n = resp.read(&mut buf).map_err(|_| "The line dropped.".to_string())?;
        if n == 0 {
            return Ok(());
        }
        out.write_all(&buf[..n]).map_err(|_| "The disk would not take more.".to_string())?;
        part.lock().unwrap().pos += n as u64;
        moved.fetch_add(n as u64, Ordering::Relaxed);
    }
}

/// Fetches a whole file into `path.part` (resuming from its state file), then moves it into place and
/// marks it as from the internet. `progress` hears (bytes done, bytes per second) about twice a second.
/// The answer is where the file landed (a name taken meanwhile gives the next free one), or None when it was stopped.
pub fn fetch(url: &str, referer: &str, cookies: &str, path: &Path, private: bool, stop: Arc<AtomicBool>, progress: &dyn Fn(u64, u64, u32, &str)) -> Result<Option<PathBuf>, String> {
    let probe = probe(url, referer, cookies)?;
    if probe.page {
        return Err("The server sent a web page, not a file.".into());
    }
    let part_path = part_of(path);
    let saved = read_state(path, private);
    let mut note = "";
    let mut plan = match saved {
        Some(s) if s.url == url && part_path.exists() && !must_restart(&s.etag, &probe.etag, probe.ranges) && s.size == probe.size => s,
        Some(_) => {
            note = "The file changed on the server - started again.";
            Saved { url: url.into(), size: probe.size, etag: probe.etag.clone(), ranges: probe.ranges, parts: Vec::new() }
        }
        None => Saved { url: url.into(), size: probe.size, etag: probe.etag.clone(), ranges: probe.ranges, parts: Vec::new() },
    };
    if plan.parts.is_empty() {
        plan.parts = match (plan.ranges, plan.size) {
            (true, Some(size)) => split_parts(size, PARTS),
            _ => vec![Part::default()],
        };
        let f = std::fs::File::create(&part_path).map_err(|_| "The file could not be made.".to_string())?;
        if let (true, Some(size)) = (plan.ranges, plan.size) {
            f.set_len(size).map_err(|_| "There is not room on the disk.".to_string())?;
        }
    }
    let ranged = plan.ranges && plan.size.is_some();
    let c = client()?;
    let parts: Vec<Arc<Mutex<Part>>> = plan.parts.iter().map(|p| Arc::new(Mutex::new(*p))).collect();
    let moved = Arc::new(AtomicU64::new(0));
    let failed: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let handles: Vec<_> = parts
        .iter()
        .cloned()
        .map(|part| {
            let (c, url, referer, cookies, file, stop, moved, failed) = (c.clone(), url.to_string(), referer.to_string(), cookies.to_string(), part_path.clone(), stop.clone(), moved.clone(), failed.clone());
            std::thread::spawn(move || {
                let mut tries = 0;
                loop {
                    match fetch_part(&c, &url, &referer, &cookies, &file, part.clone(), ranged, stop.clone(), moved.clone()) {
                        Ok(()) => return,
                        Err(e) if tries < 3 && ranged => {
                            tries += 1;
                            std::thread::sleep(Duration::from_secs(2 * tries));
                            let _ = e;
                        }
                        Err(e) => {
                            *failed.lock().unwrap() = Some(e);
                            stop.store(true, Ordering::Relaxed);
                            return;
                        }
                    }
                }
            })
        })
        .collect();
    let done_of = |parts: &[Arc<Mutex<Part>>]| -> u64 {
        parts.iter().map(|p| {
            let p = p.lock().unwrap();
            p.pos - p.start
        }).sum()
    };
    let save = |parts: &[Arc<Mutex<Part>>]| {
        write_state(path, private, Saved { parts: parts.iter().map(|p| *p.lock().unwrap()).collect(), ..plan.clone() });
    };
    let mut last = Instant::now();
    let mut last_moved = 0u64;
    while handles.iter().any(|h| !h.is_finished()) {
        std::thread::sleep(Duration::from_millis(250));
        if last.elapsed() >= Duration::from_millis(500) {
            let now = moved.load(Ordering::Relaxed);
            let speed = ((now - last_moved) as f64 / last.elapsed().as_secs_f64()) as u64;
            last_moved = now;
            last = Instant::now();
            save(&parts);
            progress(done_of(&parts), speed, parts.len() as u32, note);
        }
    }
    for h in handles {
        let _ = h.join();
    }
    save(&parts);
    if let Some(e) = failed.lock().unwrap().take() {
        return Err(e);
    }
    if stop.load(Ordering::Relaxed) {
        return Ok(None); // paused or cancelled: the state file stays for resume
    }
    let complete = match (ranged, plan.size) {
        (true, Some(_)) => parts.iter().all(|p| {
            let p = p.lock().unwrap();
            p.pos > p.end
        }),
        _ => true,
    };
    if !complete {
        return Err("The download stopped short.".into());
    }
    // something else may have been saved under this name while it came down
    let landed = if path.exists() { claim_landing(path) } else { path.to_path_buf() };
    std::fs::rename(&part_path, &landed).map_err(|_| "The finished file could not be moved into place.".to_string())?;
    drop_state(path);
    mark_from_internet(&landed, url, referer, private);
    progress(done_of(&parts), 0, parts.len() as u32, note);
    Ok(Some(landed))
}

// ---------------------------------------------------------------------------------------------------
// The book: the list, the queue, the commands
// ---------------------------------------------------------------------------------------------------

#[derive(Default)]
struct Book {
    items: Vec<Item>,
    next: u64,
    stops: Vec<(u64, Arc<AtomicBool>)>,
    folder: PathBuf,
}

fn book() -> &'static Mutex<Book> {
    static BOOK: OnceLock<Mutex<Book>> = OnceLock::new();
    BOOK.get_or_init(|| Mutex::new(Book::default()))
}

fn app() -> Option<&'static AppHandle> {
    APP.get()
}
static APP: OnceLock<AppHandle> = OnceLock::new();

fn tell() {
    let (items, folder) = {
        let b = book().lock().unwrap();
        (shown(&b.items), b.folder.clone())
    };
    // the browser's own window, and Castle's main window for the room inside it
    if let Some(app) = app() {
        let _ = app.emit_to("main", STATE_EVENT, &items);
        let _ = app.emit_to(crate::browser::UI, STATE_EVENT, &items);
    }
    if let Ok(text) = serde_json::to_string(&persisted(&items)) {
        let _ = std::fs::write(folder.join(LIST_FILE), text);
    }
}

/// What the panel shows: a cancelled download is gone from it at once, though it may still be stopping.
fn shown(items: &[Item]) -> Vec<Item> {
    items.iter().filter(|i| i.state != "removed").cloned().collect()
}

fn update(id: u64, f: impl FnOnce(&mut Item)) {
    if let Some(i) = book().lock().unwrap().items.iter_mut().find(|i| i.id == id) {
        f(i);
    }
}

/// The list from disk at start (a download that was running is paused), and the app kept for the events.
pub fn start(app: &AppHandle, settings_folder: PathBuf) {
    let _ = APP.set(app.clone());
    let items: Vec<Item> = std::fs::read_to_string(settings_folder.join(LIST_FILE)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let items = persisted(&items);
    let mut b = book().lock().unwrap();
    b.next = items.iter().map(|i| i.id).max().unwrap_or(0);
    b.items = items;
    b.folder = settings_folder;
}

/// The folder a new file lands in: the member's folder, and its type's folder when sorting is on.
fn folder_for(app: &AppHandle, name: &str) -> PathBuf {
    let s = app.state::<crate::settings::SettingsStore>().get();
    let base = s.downloads_folder.clone().map(PathBuf::from).filter(|p| !p.as_os_str().is_empty()).or_else(|| app.path().download_dir().ok()).unwrap_or_else(|| PathBuf::from("."));
    let folder = if s.downloads_sort { base.join(category_of(name)) } else { base };
    let _ = std::fs::create_dir_all(&folder);
    folder
}

/// Moves a finished video out of its working folder: to the name kept for it, with the ending it really has.
pub(crate) fn land(made: &Path, target: &Path) -> Result<PathBuf, String> {
    let named = made.extension().map(|e| target.with_extension(e)).unwrap_or_else(|| target.to_path_buf());
    let to = if named != target || named.exists() { claim_landing(&named) } else { named };
    std::fs::rename(made, &to).map_err(|_| "The finished file could not be moved into place.".to_string())?;
    Ok(to)
}

/// Removes a download's half file, or a video's working folder.
pub(crate) fn remove_half(path: &Path) {
    let half = part_of(path);
    match std::fs::symlink_metadata(&half) {
        Ok(m) if m.is_dir() => {
            let _ = std::fs::remove_dir_all(&half);
        }
        Ok(_) => {
            let _ = std::fs::remove_file(&half);
        }
        Err(_) => {}
    }
}

/// The next free name for a finished file whose own was taken meanwhile.
fn claim_landing(path: &Path) -> PathBuf {
    let b = book().lock().unwrap();
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    // its own `.part` is still beside it, so the name itself is passed over by the file that took it
    free_path(path.parent().unwrap_or(Path::new(".")), &name, |p| name_taken(&b.items, p))
}

/// Gives a download its own name in the folder and keeps it on the list at once, so two that start together never
/// share one file.
pub(crate) fn claim(id: u64, folder: &Path, name: &str) -> PathBuf {
    let mut b = book().lock().unwrap();
    let path = free_path(folder, name, |p| name_taken(&b.items, p));
    if let Some(i) = b.items.iter_mut().find(|i| i.id == id) {
        i.name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| name.to_string());
        i.category = category_of(&i.name).into();
        i.path = path.display().to_string();
    }
    path
}

/// The folder a file of this name lands in (for the video runner).
pub fn folder_of(app: &AppHandle, name: &str) -> PathBuf {
    folder_for(app, name)
}

/// A new download in the queue (a pasted link, or one a page started).
pub fn add(app: &AppHandle, url: &str, referer: &str, cookies: &str, private: bool) -> Result<u64, String> {
    if !crate::browser_tabs::may_load(url) || url == "about:blank" {
        return Err("That is not a web address.".into());
    }
    let name = name_from(None, url);
    let id = {
        let mut b = book().lock().unwrap();
        b.next += 1;
        let id = b.next;
        b.items.insert(0, Item {
            id,
            url: url.into(),
            name: name.clone(),
            category: category_of(&name).into(),
            state: "queued".into(),
            private,
            referer: referer.into(),
            cookies: cookies.into(),
            kind: "file".into(),
            pausable: true,
            ..Item::default()
        });
        id
    };
    tell();
    pump(app);
    Ok(id)
}

/// Castle is quitting: nothing new starts.
static LEAVING: AtomicBool = AtomicBool::new(false);

/// Castle quits: every download stops where it is, and the queue rests.
pub fn leave() {
    LEAVING.store(true, Ordering::SeqCst);
    for (_, stop) in book().lock().unwrap_or_else(|p| p.into_inner()).stops.iter() {
        stop.store(true, Ordering::Relaxed);
    }
}

/// Castle stays after all: the queue may go on.
#[cfg_attr(not(feature = "official"), allow(dead_code))]
pub fn stay() {
    LEAVING.store(false, Ordering::SeqCst);
}

/// Starts queued downloads while fewer than three run.
fn pump(app: &AppHandle) {
    loop {
        if LEAVING.load(Ordering::SeqCst) {
            return;
        }
        let next = next_up(&mut book().lock().unwrap());
        let Some((item, stop)) = next else { return };
        let app = app.clone();
        std::thread::spawn(move || run(&app, item, stop));
    }
}

/// The next queued download, marked running with its stop in place at once: a cancel always finds something to stop.
fn next_up(b: &mut Book) -> Option<(Item, Arc<AtomicBool>)> {
    if b.items.iter().filter(|i| i.state == "running").count() >= RUNNING {
        return None;
    }
    let next = b.items.iter_mut().rev().find(|i| i.state == "queued")?;
    next.state = "running".into();
    let item = next.clone();
    let stop = Arc::new(AtomicBool::new(false));
    b.stops.push((item.id, stop.clone()));
    Some((item, stop))
}

/// What a run's end makes of its card. One cancelled meanwhile stays cancelled, whatever the run says, unless its file
/// is already whole.
fn settle(i: &mut Item, result: &Result<bool, String>, now: u64) {
    i.speed = 0;
    match result {
        Ok(true) => {
            i.state = "done".into();
            i.finished_at = now;
            if let Some(s) = i.size {
                i.done = s;
            }
        }
        _ if i.state == "removed" => {}
        Ok(false) => i.state = "paused".into(),
        Err(e) => {
            i.state = "failed".into();
            i.line = e.clone();
        }
    }
}

const DANGEROUS: &str = "This address is dangerous - it is not downloaded.";

/// The browser's guard (what it keeps in memory) and, when the address hashes to a prefix on Google's
/// lists, Google's own answer. Blocks on the network for a listed prefix: call it off the main thread.
fn is_dangerous(url: &str) -> bool {
    let host = url.parse::<tauri::Url>().ok().and_then(|u| u.host_str().and_then(crate::site_rules::clean_host));
    if let Some(host) = &host {
        if crate::browser_guard::check(url, host).is_some() {
            return true;
        }
    }
    if !crate::browser_safe::local_hits(url).is_empty() && crate::browser_safe::confirm(url, crate::key::load(crate::browser_safe::KEY).as_deref()).is_some() {
        return true;
    }
    false
}

/// A run is over: its card says how it went. True when it was cancelled: then its card goes, and only its own, and so
/// does what the run wrote after the cancel had cleared its files.
fn end(id: u64, result: &Result<bool, String>, now: u64) -> bool {
    let path = {
        let mut b = book().lock().unwrap();
        b.stops.retain(|(i, _)| *i != id);
        let Some(i) = b.items.iter_mut().find(|i| i.id == id) else { return true };
        settle(i, result, now);
        if i.state != "removed" {
            return false;
        }
        i.path.clone()
    };
    // a video tool that was just ended may hold its files a moment longer
    for _ in 0..10 {
        forget_half(&path);
        if path.is_empty() || !part_of(Path::new(&path)).exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    // the name is held until here, so nothing new could take it while its files went
    book().lock().unwrap().items.retain(|i| i.id != id);
    true
}

/// One download, from the guard to the finished file.
fn run(app: &AppHandle, item: Item, stop: Arc<AtomicBool>) {
    let result = (|| -> Result<bool, String> {
        // the guards first: a dangerous address never downloads
        if is_dangerous(&item.url) {
            return Err(DANGEROUS.into());
        }
        if item.kind == "video" {
            return crate::downloads_video::run(app, &item, stop.clone());
        }
        let path = if item.path.is_empty() {
            let p = probe(&item.url, &item.referer, &item.cookies)?;
            let name = if p.name.is_empty() { item.name.clone() } else { p.name };
            let path = claim(item.id, &folder_for(app, &name), &name);
            update(item.id, |i| i.size = p.size);
            path
        } else {
            PathBuf::from(&item.path)
        };
        let id = item.id;
        let landed = fetch(&item.url, &item.referer, &item.cookies, &path, item.private, stop.clone(), &|done, speed, parts, note| {
            update(id, |i| {
                i.done = done;
                i.speed = speed;
                i.parts = parts;
                if !note.is_empty() {
                    i.line = note.into();
                }
            });
            tell();
        })?;
        if let Some(at) = landed.as_ref().filter(|at| **at != path) {
            update(id, |i| {
                i.name = at.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                i.path = at.display().to_string();
            });
        }
        Ok(landed.is_some())
    })();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let cancelled = end(item.id, &result, now);
    // refused with the page's cookies: the page itself takes it (its own card replaces this one)
    if let Err(e) = &result {
        if !cancelled && item.kind == "file" && needs_native(e) && fallback(app, &item) {
            book().lock().unwrap().items.retain(|i| i.id != item.id);
        }
    }
    tell();
    // a .torrent goes on to TORRENTS
    if matches!(result, Ok(true)) {
        hand_torrent(app, item.id);
    }
    pump(app);
}

// ---------- the webview's own downloads: made inside a page, or Castle's fetch was refused ----------

/// Addresses the next webview download may take itself (the fallback), once each.
static NATIVE: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Takes an address's one native pass.
pub fn native_allowed(url: &str) -> bool {
    let mut n = NATIVE.lock().unwrap();
    match n.iter().position(|u| u == url) {
        Some(i) => {
            n.remove(i);
            true
        }
        None => false,
    }
}

/// A download the webview does itself, into the member's folder: its card (no pause), and where the file goes.
pub fn begin_native(app: &AppHandle, url: &str, suggested: &str, referer: &str, private: bool, tab: u32) -> PathBuf {
    let name = if suggested.trim().is_empty() { name_from(None, url) } else { safe_name(suggested) };
    let folder = folder_for(app, &name);
    let id = add_item(app, Item {
        url: url.into(),
        name: name.clone(),
        category: category_of(&name).into(),
        state: "native".into(),
        private,
        referer: referer.into(),
        kind: "file".into(),
        pausable: false,
        tab,
        parts: 1,
        line: "Saved by the page itself".into(),
        ..Item::default()
    });
    let path = claim(id, &folder, &name);
    tell();
    path
}

/// Addresses whose webview download Castle cancelled to fetch them itself: their Finished is ignored.
static CANCELLED: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn note_cancelled(url: &str) {
    CANCELLED.lock().unwrap().push(url.to_string());
}

/// The referrer a page download is fetched with (pure): the page it came from, but never the file's
/// own address (a file opened straight from the address bar has no page; some servers refuse a file
/// that names itself as its referrer) and never anything but a web page.
pub fn referer_for(page: &str, file: &str) -> String {
    let bare = |u: &str| u.split('#').next().unwrap_or("").trim_end_matches('/').to_string();
    if !(page.starts_with("https://") || page.starts_with("http://")) || bare(page) == bare(file) {
        String::new()
    } else {
        page.to_string()
    }
}

/// A file whose name says it is a `.torrent` (and nothing after it). Pure.
pub fn is_torrent_file(name: &str) -> bool {
    name.trim().to_ascii_lowercase().ends_with(".torrent")
}

/// The largest `.torrent` file handed over to TORRENTS.
const TORRENT_FILE_MAX: u64 = 20 * 1024 * 1024;

/// A finished `.torrent` download goes to TORRENTS (torrents.rs) and leaves FILES. True when it went.
pub fn hand_torrent(app: &AppHandle, id: u64) -> bool {
    let item = book().lock().unwrap().items.iter().find(|i| i.id == id).cloned();
    let Some(item) = item.filter(|i| i.state == "done" && is_torrent_file(&i.name)) else { return false };
    let path = PathBuf::from(&item.path);
    if std::fs::metadata(&path).map(|m| m.len() > TORRENT_FILE_MAX).unwrap_or(true) {
        return false;
    }
    crate::torrents::offer_file(app, &path, item.private);
    book().lock().unwrap().items.retain(|i| i.id != id);
    tell();
    true
}

/// The webview's own download finished (or failed). The Finished of a try Castle cancelled is ignored,
/// and a "finished" with no file on disk is a failure, never a done card with nothing behind it.
/// The card's id when the file landed.
pub fn finish_native(url: &str, success: bool) -> Option<u64> {
    {
        let mut cancelled = CANCELLED.lock().unwrap();
        if let Some(at) = cancelled.iter().position(|u| u == url) {
            cancelled.remove(at);
            return None;
        }
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    // of two from one address, the one whose file is there
    let id = book().lock().unwrap().items.iter().filter(|i| i.url == url && i.state == "native").max_by_key(|i| Path::new(&i.path).is_file()).map(|i| i.id);
    if let Some(id) = id {
        set(id, |i| {
            let landed = success && std::path::Path::new(&i.path).is_file();
            i.state = if landed { "done" } else { "failed" }.into();
            i.finished_at = now;
            if landed {
                i.done = std::fs::metadata(&i.path).map(|m| m.len()).unwrap_or(0);
                i.size = Some(i.done);
            } else {
                i.line = "The page's own download did not finish.".into();
                give_back(i);
            }
        });
    }
    id.filter(|id| book().lock().unwrap().items.iter().any(|i| i.id == *id && i.state == "done"))
}

/// Castle's fetch was refused: the page downloads it itself, once, into the same folder.
fn fallback(app: &AppHandle, item: &Item) -> bool {
    if item.tab == 0 {
        return false;
    }
    let Some(view) = app.get_webview(&crate::browser::tab_label(item.tab)) else { return false };
    let Ok(to) = item.url.parse() else { return false };
    NATIVE.lock().unwrap().push(item.url.clone());
    view.navigate(to).is_ok()
}

/// A download a page started: Castle fetches it with the page's cookies and address as the referrer.
pub fn add_from_page(app: &AppHandle, url: &str, referer: &str, cookies: &str, private: bool, tab: u32) -> Result<u64, String> {
    let id = add(app, url, referer, cookies, private)?;
    update(id, |i| i.tab = tab);
    Ok(id)
}

#[tauri::command]
pub fn downloads_list() -> Vec<Item> {
    shown(&book().lock().unwrap().items)
}

/// A pasted link (never private: the paste field is not a tab).
#[tauri::command]
pub async fn download_add(app: AppHandle, url: String) -> Result<u64, String> {
    let url = url.trim().to_string();
    add(&app, &url, "", "", false)
}

#[tauri::command]
pub fn download_pause(id: u64) -> Result<(), String> {
    {
        let mut b = book().lock().unwrap();
        if let Some((_, s)) = b.stops.iter().find(|(i, _)| *i == id) {
            s.store(true, Ordering::Relaxed);
        }
        b.items.iter_mut().filter(|i| i.id == id && i.state == "queued").for_each(|i| i.state = "paused".into());
    }
    tell();
    Ok(())
}

#[tauri::command]
pub fn download_resume(app: AppHandle, id: u64) -> Result<(), String> {
    update(id, |i| {
        if i.state == "paused" || i.state == "failed" {
            i.state = "queued".into();
            i.line.clear();
        }
    });
    tell();
    pump(&app);
    Ok(())
}

/// Cancel: it stops, its `.part` and state file go, and it leaves the list.
#[tauri::command]
pub fn download_cancel(id: u64) -> Result<(), String> {
    cancel(id);
    tell();
    Ok(())
}

fn cancel(id: u64) {
    let path = {
        // under one lock, so the queue cannot start it in between
        let mut b = book().lock().unwrap();
        let path = b.items.iter().find(|i| i.id == id && i.state != "native").map(|i| i.path.clone()).unwrap_or_default();
        match b.stops.iter().find(|(i, _)| *i == id).map(|(_, s)| s.clone()) {
            Some(s) => {
                s.store(true, Ordering::Relaxed);
                b.items.iter_mut().filter(|i| i.id == id).for_each(|i| i.state = "removed".into());
            }
            None => b.items.retain(|i| i.id != id),
        }
        path
    };
    forget_half(&path);
}

/// Removed from the list only (the file stays).
#[tauri::command]
pub fn download_remove(id: u64) -> Result<(), String> {
    book().lock().unwrap().items.retain(|i| i.id != id || i.state == "running");
    tell();
    Ok(())
}

/// The card's file, mended when it is missing or empty: a file of the same name in the same folder, told
/// apart only by characters a misread name lost (`Sparkle  Your Name AMV.mp4` for the real
/// `Sparkle ｜ Your Name AMV.mp4`), the largest such one. The card then points at it. None when nothing
/// real is there.
fn real_file(id: u64) -> Option<PathBuf> {
    let path = PathBuf::from(book().lock().unwrap().items.iter().find(|i| i.id == id).map(|i| i.path.clone())?);
    let found = mended(&path)?;
    if found != path {
        let name = found.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let size = std::fs::metadata(&found).map(|m| m.len()).unwrap_or(0);
        set(id, |i| {
            i.path = found.display().to_string();
            i.name = name;
            i.done = size;
            i.size = Some(size);
        });
    }
    Some(found)
}

/// The file itself when it is there and not empty, else its twin in the same folder (pure but for reading
/// the folder): the same letters and digits in its name, not a half file, not empty, the largest.
pub fn mended(path: &Path) -> Option<PathBuf> {
    let real = |p: &Path| std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.len() > 0);
    if real(path) {
        return Some(path.to_path_buf());
    }
    let key = |p: &Path| p.file_name().map(|n| n.to_string_lossy().chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase()).unwrap_or_default();
    let want = key(path);
    if want.is_empty() {
        return None;
    }
    std::fs::read_dir(path.parent()?)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| real(p) && key(p) == want)
        .max_by_key(|p| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0))
}

#[tauri::command]
pub fn download_open(id: u64) -> Result<(), String> {
    if !book().lock().unwrap().items.iter().any(|i| i.id == id && i.state == "done") {
        return Err("That download is not finished.".into());
    }
    // never a path that is not there: Explorer would open Documents instead
    let path = real_file(id).ok_or("The file is not where it was saved - it may have been moved or deleted.")?;
    open_file(&path)
}

/// The file in its folder, selected (Explorer on Windows, Finder on macOS); its folder alone when the
/// file is gone.
#[tauri::command]
pub fn download_show(id: u64) -> Result<(), String> {
    if let Some(path) = real_file(id) {
        return show_file(&path);
    }
    let saved = book().lock().unwrap().items.iter().find(|i| i.id == id).map(|i| i.path.clone()).ok_or("That download is gone.")?;
    let folder = Path::new(&saved).parent().filter(|f| f.is_dir()).ok_or("The folder it was saved in is gone.")?;
    open_file(folder)
}

/// Opens a file (or a folder) with the program the system picks for it.
pub(crate) fn open_file(path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    let started = std::process::Command::new("explorer.exe").arg(path).spawn(); // platform: windows-only
    #[cfg(not(windows))]
    let started = std::process::Command::new("open").arg(path).spawn();
    started.map(|_| ()).map_err(|_| "The file could not be opened.".to_string())
}

/// Explorer's own form for "this file, selected": the path in quotes after the comma. Explorer cannot
/// read `"/select,C:\a b.mp4"` (the quoting Rust gives one argument with a space) and opens Documents.
pub fn select_arg(path: &Path) -> String {
    // a resolved path carries Windows' `\\?\` prefix, which Explorer cannot read either
    let text = path.display().to_string();
    let plain = match text.strip_prefix(r"\\?\") {
        Some(share) if share.starts_with(r"UNC\") => format!(r"\\{}", &share[4..]),
        Some(rest) => rest.to_string(),
        None => text,
    };
    format!("/select,\"{}\"", plain.replace('/', "\\"))
}

/// Shows a file selected in its folder.
fn show_file(path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    let started = {
        use std::os::windows::process::CommandExt; // platform: windows-only
        std::process::Command::new("explorer.exe").raw_arg(select_arg(path)).spawn() // platform: windows-only
    };
    #[cfg(not(windows))]
    let started = std::process::Command::new("open").arg("-R").arg(path).spawn();
    started.map(|_| ()).map_err(|_| "The folder could not be opened.".to_string())
}

/// Adds an item that is already decided (a video, or the webview's own download) and runs the queue.
pub fn add_item(app: &AppHandle, mut item: Item) -> u64 {
    let id = {
        let mut b = book().lock().unwrap();
        b.next += 1;
        item.id = b.next;
        let id = item.id;
        b.items.insert(0, item);
        id
    };
    tell();
    pump(app);
    id
}

/// Changes one item and tells the room (for the video runner and the webview's own downloads).
pub fn set(id: u64, f: impl FnOnce(&mut Item)) {
    update(id, f);
    tell();
}

#[cfg(test)]
mod referer_tests {
    use super::*;

    #[test]
    fn a_card_with_a_misread_or_empty_file_finds_its_real_one() {
        let dir = std::env::temp_dir().join(format!("castle-mend-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let real = dir.join("Sparkle \u{ff5c} Your Name AMV.mp4");
        std::fs::write(&real, b"the video").unwrap();
        let twin = dir.join("Sparkle  Your Name AMV.mp4");
        std::fs::write(&twin, b"").unwrap();
        std::fs::write(dir.join("Other.mp4"), b"another").unwrap();
        // the empty twin and a name that was never written both lead to the real file
        assert_eq!(mended(&twin), Some(real.clone()));
        assert_eq!(mended(&dir.join("Sparkle ? Your Name AMV.mp4")), Some(real.clone()));
        // a real file is itself; nothing alike is nothing
        assert_eq!(mended(&real), Some(real.clone()));
        assert_eq!(mended(&dir.join("Gone.mp4")), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn explorer_is_asked_to_select_a_file_in_its_own_form() {
        let p = Path::new(r"C:\Users\x\Downloads\Video\Marshmello - Alone (Official Music Video).mp4");
        assert_eq!(select_arg(p), r#"/select,"C:\Users\x\Downloads\Video\Marshmello - Alone (Official Music Video).mp4""#);
        assert_eq!(select_arg(Path::new(r"\\?\D:\My Memory\a b.png")), r#"/select,"D:\My Memory\a b.png""#, "a resolved path, without its prefix");
        assert_eq!(select_arg(Path::new(r"\\?\UNC\nas\share\a b.png")), r#"/select,"\\nas\share\a b.png""#);
        assert_eq!(select_arg(Path::new("D:/My Memory/a b.png")), r#"/select,"D:\My Memory\a b.png""#);
    }

    #[test]
    fn a_file_is_never_its_own_referrer() {
        let file = "http://ipv4.download.thinkbroadband.com/1GB.zip";
        assert_eq!(referer_for(file, file), "", "opened straight from the address bar: no referrer");
        assert_eq!(referer_for(&format!("{file}#x"), file), "");
        assert_eq!(referer_for("https://www.thinkbroadband.com/download", file), "https://www.thinkbroadband.com/download");
        assert_eq!(referer_for("about:blank", file), "");
        assert_eq!(referer_for("", file), "");
    }

    #[test]
    fn a_torrent_file_is_known_by_its_name() {
        assert!(is_torrent_file("Big Buck Bunny.torrent") && is_torrent_file(" UBUNTU.TORRENT "));
        assert!(!is_torrent_file("film.torrent.exe") && !is_torrent_file("notes.txt"));
    }

    #[test]
    fn a_cancelled_tries_finish_never_ends_a_native_card() {
        note_cancelled("https://x.example/a.zip");
        // the cancelled try's Finished is swallowed (no card, nothing to change, no panic)
        finish_native("https://x.example/a.zip", true);
        assert!(!CANCELLED.lock().unwrap().iter().any(|u| u == "https://x.example/a.zip"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    /// A small file server for the tests: ranges (unless `ranges` is false) and an ETag.
    fn serve(body: Vec<u8>, etag: &'static str, ranges: bool) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut s) = stream else { continue };
                let body = body.clone();
                std::thread::spawn(move || {
                    let mut req = Vec::new();
                    let mut buf = [0u8; 1024];
                    while !req.windows(4).any(|w| w == b"\r\n\r\n") {
                        let Ok(n) = s.read(&mut buf) else { return };
                        if n == 0 {
                            return;
                        }
                        req.extend_from_slice(&buf[..n]);
                    }
                    let text = String::from_utf8_lossy(&req).to_lowercase();
                    let range = text.lines().find_map(|l| l.strip_prefix("range: bytes=")).map(|r| r.trim().to_string());
                    let (status, from, to) = match (ranges, range) {
                        (true, Some(r)) => {
                            let (a, b) = r.split_once('-').unwrap();
                            let a: usize = a.parse().unwrap();
                            let b: usize = if b.is_empty() { body.len() - 1 } else { b.parse::<usize>().unwrap().min(body.len() - 1) };
                            (206, a, b)
                        }
                        _ => (200, 0, body.len() - 1),
                    };
                    let chunk = &body[from..=to];
                    let mut head = format!("HTTP/1.1 {status} OK\r\nContent-Length: {}\r\nETag: {etag}\r\nContent-Type: application/octet-stream\r\nConnection: close\r\n", chunk.len());
                    if status == 206 {
                        head.push_str(&format!("Content-Range: bytes {from}-{to}/{}\r\n", body.len()));
                    }
                    head.push_str("\r\n");
                    let _ = s.write_all(head.as_bytes());
                    let _ = s.write_all(chunk);
                });
            }
        });
        format!("http://{addr}/files/test.bin")
    }

    fn body(n: usize) -> Vec<u8> {
        (0..n).map(|i| (i * 7 % 251) as u8).collect()
    }

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("castle-dl-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_big_file_splits_into_parts_and_a_small_one_does_not() {
        let p = split_parts(10 * PART_MIN, PARTS);
        assert_eq!(p.len(), 8);
        assert_eq!((p[0].start, p[7].end), (0, 10 * PART_MIN - 1));
        assert!(p.windows(2).all(|w| w[0].end + 1 == w[1].start));
        assert_eq!(split_parts(PART_MIN / 2, PARTS).len(), 1);
        assert_eq!(split_parts(3 * PART_MIN, PARTS).len(), 3);
    }

    #[test]
    fn a_file_downloads_in_parts_and_comes_out_whole_and_marked() {
        let data = body(3 * PART_MIN as usize + 12345);
        let url = serve(data.clone(), "\"v1\"", true);
        let dir = temp("parts");
        let path = dir.join("test.bin");
        let done = fetch(&url, "https://example.com/page", "", &path, false, Arc::new(AtomicBool::new(false)), &|_, _, _, _| {}).unwrap().is_some();
        assert!(done);
        assert_eq!(std::fs::read(&path).unwrap(), data);
        assert!(!part_of(&path).exists() && !state_of(&path).exists());
        #[cfg(windows)]
        {
            let zone = std::fs::read_to_string(format!("{}:Zone.Identifier", path.display())).unwrap_or_default();
            assert!(zone.contains("ZoneId=3"), "Windows' mark is written (NTFS)");
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_download_resumes_from_its_saved_bytes() {
        let data = body(2 * PART_MIN as usize + 999);
        let url = serve(data.clone(), "\"v1\"", true);
        let dir = temp("resume");
        let path = dir.join("test.bin");
        // half of each part was fetched before a pause: the rest comes on resume
        let mut parts = split_parts(data.len() as u64, PARTS);
        let mut f = std::fs::File::create(part_of(&path)).unwrap();
        f.set_len(data.len() as u64).unwrap();
        for p in parts.iter_mut() {
            let half = p.start + (p.end - p.start) / 2;
            f.seek(SeekFrom::Start(p.start)).unwrap();
            f.write_all(&data[p.start as usize..half as usize]).unwrap();
            p.pos = half;
        }
        drop(f);
        let saved = Saved { url: url.clone(), size: Some(data.len() as u64), etag: "\"v1\"".into(), ranges: true, parts };
        std::fs::write(state_of(&path), serde_json::to_string(&saved).unwrap()).unwrap();
        assert!(fetch(&url, "", "", &path, false, Arc::new(AtomicBool::new(false)), &|_, _, _, _| {}).unwrap().is_some());
        assert_eq!(std::fs::read(&path).unwrap(), data);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_server_without_ranges_is_one_stream_and_a_changed_file_starts_over() {
        let data = body(PART_MIN as usize * 2);
        let url = serve(data.clone(), "\"v2\"", false);
        let dir = temp("noranges");
        let path = dir.join("test.bin");
        // a state file from an older copy of the file: started over
        let old = Saved { url: url.clone(), size: Some(5), etag: "\"v1\"".into(), ranges: true, parts: vec![Part { start: 0, end: 4, pos: 3 }] };
        std::fs::write(state_of(&path), serde_json::to_string(&old).unwrap()).unwrap();
        std::fs::write(part_of(&path), b"abc").unwrap();
        assert!(fetch(&url, "", "", &path, false, Arc::new(AtomicBool::new(false)), &|_, _, _, _| {}).unwrap().is_some());
        assert_eq!(std::fs::read(&path).unwrap(), data);
        assert!(must_restart("\"v1\"", "\"v2\"", true));
        assert!(must_restart("", "", false));
        assert!(!must_restart("\"v1\"", "\"v1\"", true));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn files_sort_by_type_and_names_are_safe_and_never_overwrite() {
        assert_eq!(category_of("Sunset_Drive_4K.mp4"), "Video");
        assert_eq!(category_of("Lofi.MP3"), "Music");
        assert_eq!(category_of("Design_Spec.pdf"), "Documents");
        assert_eq!(category_of("Castle_Setup.exe"), "Programs");
        assert_eq!(category_of("ubuntu.iso"), "Compressed");
        assert_eq!(category_of("photos.zip"), "Compressed");
        assert_eq!(category_of("thing"), "Other");
        assert_eq!(safe_name("..\\..\\evil:name?.exe"), "evil_name_.exe");
        assert_eq!(safe_name("CON.txt"), "download-CON.txt");
        assert_eq!(safe_name(""), "download");
        assert_eq!(name_from(Some("attachment; filename=\"Report Q3.pdf\""), "https://x.com/dl?id=1"), "Report Q3.pdf");
        assert_eq!(name_from(Some("attachment; filename*=UTF-8''%E6%97%A5%E6%9C%AC.zip"), "https://x.com/a"), "日本.zip");
        assert_eq!(name_from(None, "https://x.com/files/My%20File.pdf?sig=abc"), "My File.pdf");
        let dir = temp("unique");
        std::fs::write(dir.join("a.pdf"), b"x").unwrap();
        assert_eq!(free_path(&dir, "a.pdf", |_| false), dir.join("a (1).pdf"));
        assert_eq!(free_path(&dir, "b.pdf", |_| false), dir.join("b.pdf"));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The list is one for the whole program: each test uses ids and folders of its own.
    fn listed(id: u64, state: &str, path: &str) -> Item {
        Item { id, state: state.into(), path: path.into(), kind: "file".into(), pausable: true, ..Item::default() }
    }

    #[test]
    fn two_downloads_of_one_name_started_together_get_a_file_each() {
        let dir = temp("together");
        book().lock().unwrap().items.extend([listed(9101, "running", ""), listed(9102, "running", ""), listed(9103, "running", "")]);
        // nothing is on the disk yet: only the list knows the name is taken
        let first = claim(9101, &dir, "report.pdf");
        let second = claim(9102, &dir, "Report.pdf");
        let third = claim(9103, &dir, "report.pdf");
        assert_eq!((first, second, third), (dir.join("report.pdf"), dir.join("Report (1).pdf"), dir.join("report (2).pdf")));
        let mut b = book().lock().unwrap();
        let shown = b.items.iter().find(|i| i.id == 9102).cloned().unwrap();
        assert_eq!((shown.name.as_str(), shown.category.as_str()), ("Report (1).pdf", "Documents"));
        b.items.retain(|i| !(9101..=9103).contains(&i.id));
        drop(b);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_video_lands_beside_what_is_there_and_its_working_folder_goes() {
        let dir = temp("land");
        let target = dir.join("Intro.mp4");
        let work = part_of(&target);
        std::fs::create_dir(&work).unwrap();
        // while it is at work, or left over, its name is not free
        assert_eq!(free_path(&dir, "Intro.mp4", |_| false), dir.join("Intro (1).mp4"));
        std::fs::write(dir.join("Intro.webm"), b"mine").unwrap();
        std::fs::write(work.join("video.webm"), b"new").unwrap();
        std::fs::write(work.join("video.f137.mp4.part"), b"piece").unwrap();
        assert_eq!(land(&work.join("video.webm"), &target).unwrap(), dir.join("Intro (1).webm"));
        assert_eq!(std::fs::read(dir.join("Intro.webm")).unwrap(), b"mine");
        std::fs::write(work.join("video.mp4"), b"new").unwrap();
        assert_eq!(land(&work.join("video.mp4"), &target).unwrap(), target);
        remove_half(&target);
        assert!(!work.exists() && target.exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_name_is_held_until_the_download_is_done_or_cannot_go_on() {
        let path = Path::new("C:/dl/a.zip");
        for state in ["queued", "running", "paused", "failed", "removed"] {
            assert!(name_taken(&[listed(1, state, "C:\\DL\\A.zip")], path), "{state}");
        }
        assert!(!name_taken(&[listed(1, "done", "C:/dl/a.zip")], path), "its file speaks for itself");
        assert!(name_taken(&[Item { pausable: false, ..listed(1, "native", "C:/dl/a.zip") }], path));
        // one that failed in the page gives its name back, now or read from an older list, and can be resumed
        let mut gone = Item { pausable: false, ..listed(1, "failed", "C:/dl/a.zip") };
        let read = persisted(&[gone.clone(), Item { pausable: false, ..listed(2, "native", "C:/dl/b.zip") }]);
        assert!(read.iter().all(|i| i.state == "failed" && i.path.is_empty() && i.pausable));
        give_back(&mut gone);
        assert!(!name_taken(&[gone], path));
        let mut own = listed(1, "failed", "C:/dl/a.zip");
        give_back(&mut own);
        assert_eq!(own.path, "C:/dl/a.zip", "Castle's own keeps its half file for a resume");
    }

    #[test]
    fn a_file_saved_under_the_name_meanwhile_is_never_replaced() {
        let data = body(5000);
        let url = serve(data.clone(), "\"v1\"", true);
        let dir = temp("meanwhile");
        let path = dir.join("test.bin");
        std::fs::write(&path, b"mine").unwrap();
        let landed = fetch(&url, "", "", &path, false, Arc::new(AtomicBool::new(false)), &|_, _, _, _| {}).unwrap().unwrap();
        assert_eq!(landed, dir.join("test (1).bin"));
        assert_eq!((std::fs::read(&path).unwrap(), std::fs::read(&landed).unwrap()), (b"mine".to_vec(), data));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_private_download_keeps_its_address_off_the_disk_and_still_resumes() {
        let data = body(2 * PART_MIN as usize + 77);
        let url = serve(data.clone(), "\"v1\"", true);
        let dir = temp("private");
        let path = dir.join("test.bin");
        // stopped at once: the state is kept, but in memory
        assert!(fetch(&url, "", "", &path, true, Arc::new(AtomicBool::new(true)), &|_, _, _, _| {}).unwrap().is_none());
        assert!(!state_of(&path).exists() && part_of(&path).exists());
        // half of the first part is there: a resume goes on from it, and does not fetch it again
        let mut kept = read_state(&path, true).unwrap();
        let half = kept.parts[0].end / 2;
        kept.parts[0].pos = half;
        write_state(&path, true, kept);
        let mut f = std::fs::OpenOptions::new().write(true).open(part_of(&path)).unwrap();
        f.write_all(&vec![1u8; half as usize]).unwrap();
        drop(f);
        assert!(fetch(&url, "", "", &path, true, Arc::new(AtomicBool::new(false)), &|_, _, _, _| {}).unwrap().is_some());
        let got = std::fs::read(&path).unwrap();
        assert!(got[..half as usize].iter().all(|b| *b == 1) && got[half as usize..] == data[half as usize..]);
        assert!(read_state(&path, true).is_none() && !state_of(&path).exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_cancelled_download_leaves_nothing_and_does_not_come_back() {
        let url = serve(body(PART_MIN as usize), "\"v1\"", true);
        let dir = temp("cancel");
        let path = dir.join("test.bin");
        let name = path.display().to_string();
        let mine = |id: u64| book().lock().unwrap().items.iter().any(|i| i.id == id);
        let stop = Arc::new(AtomicBool::new(false));
        {
            let mut b = book().lock().unwrap();
            b.items.extend([listed(9201, "running", &name), listed(9202, "running", "")]);
            b.stops.push((9201, stop.clone()));
        }
        assert!(fetch(&url, "", "", &path, false, Arc::new(AtomicBool::new(true)), &|_, _, _, _| {}).unwrap().is_none());
        assert!(state_of(&path).exists(), "a stop alone keeps it for a resume");
        // cancelled while its run is still at work: the run makes its half file again, but writes no address
        cancel(9201);
        assert!(stop.load(Ordering::Relaxed) && std::fs::read_dir(&dir).unwrap().count() == 0);
        assert!(fetch(&url, "", "", &path, false, stop, &|_, _, _, _| {}).unwrap().is_none());
        assert!(part_of(&path).exists() && !state_of(&path).exists());
        // another download ends first: it takes only its own card
        assert!(!end(9202, &Ok(false), 5));
        let all = book().lock().unwrap().items.clone();
        assert!(mine(9201) && !shown(&all).iter().any(|i| i.id == 9201) && !persisted(&all).iter().any(|i| i.id == 9201));
        assert!(end(9201, &Err("The server refused the download (403).".into()), 5), "and it is not tried again by the page");
        assert!(!mine(9201) && std::fs::read_dir(&dir).unwrap().count() == 0);
        // not running: it goes at once, with a video's working folder
        std::fs::create_dir(part_of(&path)).unwrap();
        std::fs::write(part_of(&path).join("video.f137.mp4.part"), b"piece").unwrap();
        update(9202, |i| i.path = name.clone());
        cancel(9202);
        assert!(!mine(9202) && std::fs::read_dir(&dir).unwrap().count() == 0);
        let after = |state: &str, result: Result<bool, String>| {
            let mut i = listed(1, state, "");
            settle(&mut i, &result, 5);
            i.state
        };
        assert_eq!(after("removed", Ok(false)), "removed");
        assert_eq!(after("removed", Err("The line dropped.".into())), "removed", "it never comes back as failed");
        assert_eq!(after("removed", Ok(true)), "done", "the file was whole already");
        assert_eq!(after("running", Ok(false)), "paused");
        assert_eq!(after("running", Err("x".into())), "failed");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_download_can_be_stopped_from_the_moment_it_runs() {
        let mut b = Book { items: vec![listed(3, "queued", ""), listed(2, "queued", ""), listed(1, "paused", "")], ..Book::default() };
        let (item, stop) = next_up(&mut b).unwrap();
        assert_eq!((item.id, b.items[1].state.as_str()), (2, "running"), "the oldest first");
        assert!(Arc::ptr_eq(&b.stops[0].1, &stop) && b.stops[0].0 == 2);
        next_up(&mut b).unwrap();
        assert!(next_up(&mut b).is_none(), "nothing left in the queue");
    }

    #[test]
    fn a_pages_cookies_travel_and_a_refusal_falls_back_to_the_page() {
        let pairs = vec![("sid".to_string(), "abc".to_string()), ("lang".to_string(), "en".to_string()), (String::new(), "x".to_string())];
        assert_eq!(cookie_header(&pairs), "sid=abc; lang=en");
        assert!(needs_native("The server refused the download (403)."));
        assert!(needs_native("The server sent a web page, not a file."));
        assert!(!needs_native("The line dropped."));
        NATIVE.lock().unwrap().push("https://x.com/f.zip".into());
        assert!(native_allowed("https://x.com/f.zip"));
        assert!(!native_allowed("https://x.com/f.zip")); // once
    }

    #[test]
    fn no_download_is_left_waiting_for_ever_after_a_restart() {
        let at = |state: &str| persisted(&[Item { state: state.into(), ..Item::default() }])[0].state.clone();
        assert_eq!(["running", "queued", "native", "paused", "done", "failed"].map(at), ["paused", "paused", "failed", "paused", "done", "failed"]);
    }

    #[test]
    fn a_private_download_is_never_written_and_windows_mark_reads_right() {
        let items = vec![
            Item { id: 1, private: true, state: "done".into(), ..Item::default() },
            Item { id: 2, state: "running".into(), speed: 9, cookies: "sid=1".into(), ..Item::default() },
        ];
        let kept = persisted(&items);
        assert_eq!(kept.len(), 1);
        assert_eq!((kept[0].id, kept[0].state.as_str(), kept[0].speed, kept[0].cookies.as_str()), (2, "paused", 0, ""));
        assert!(!serde_json::to_string(&items[1]).unwrap().contains("sid=1")); // cookies never written
        #[cfg(windows)]
        {
            let file = std::env::temp_dir().join(format!("castle-mark-{}.txt", std::process::id()));
            let marked = |private| {
                std::fs::write(&file, "x").unwrap();
                mark_from_internet(&file, "https://x.com/f.exe", "https://x.com/", private);
                std::fs::read_to_string(format!("{}:Zone.Identifier", file.display())).unwrap()
            };
            assert!(marked(false).contains("HostUrl=https://x.com/f.exe"));
            assert_eq!(marked(true), "[ZoneTransfer]\r\nZoneId=3\r\nHostUrl=about:internet\r\n", "still from the internet, never from where");
            std::fs::remove_file(&file).unwrap();
        }
        assert_eq!(zone_text("https://x.com/f.exe", "https://x.com/"), "[ZoneTransfer]\r\nZoneId=3\r\nReferrerUrl=https://x.com/\r\nHostUrl=https://x.com/f.exe\r\n");
    }
}
