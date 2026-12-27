//! Castle's own page, kept alive. When the page's thread is stuck, every tab is, while Castle itself and every
//! session in it are fine: the sessions live here in the core. Ending only the page's renderer and loading the
//! page again brings it back with every session alive.
//!
//! - **Reload page** (the tray): ends only the renderers of Castle's own windows; each page loads again by itself.
//! - **The page comes back by itself**: a renderer that dies (ended, crashed) is answered with a reload, a few
//!   times a minute at most.
//! - **A freeze leaves evidence, on this computer only**: the page beats every two seconds
//!   (`src/components/heartbeat.js`); ten seconds of silence while the window is shown is a freeze. Castle then
//!   asks the page's own engine for a five-second CPU profile (no port is opened), keeps it in `freezes`, writes
//!   one line to `freeze-log.jsonl` naming the hottest functions, and a notification says how to get back.
//!
//! Windows only, but for the tray's Reload page, which on a Mac is a plain reload.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, State};

const MAIN_WINDOW: &str = "main";
/// Silence this long, with the window shown at least this long, is a freeze.
pub const FREEZE_AFTER: Duration = Duration::from_secs(10);
/// Two looks, two seconds apart, that lie this far from each other had the computer asleep between them.
const ASLEEP_AFTER: Duration = Duration::from_secs(5);
/// How long the profiler listens once a freeze is seen.
const PROFILE_FOR: Duration = Duration::from_secs(5);
/// How many profiles stay in `freezes\`.
const KEEP_PROFILES: usize = 5;
const LOG_FILE: &str = "freeze-log.jsonl";
const PROFILE_DIR: &str = "freezes";

/// How many beats are kept for the freeze line: the last minute before the page fell silent.
const KEEP_BEATS: usize = 30;

/// The page's last beat, the tab it was on, the beats before it, and whether a freeze is being reported.
#[derive(Default)]
pub struct PageWatch {
    last: Mutex<Option<(Instant, String)>>,
    /// the last beats with the page's own numbers (script memory, elements, pictures, data URLs)
    beats: Mutex<std::collections::VecDeque<(Instant, String, Value)>>,
    frozen: AtomicBool,
    /// when the freeze began (for the thaw line)
    frozen_at: Mutex<Option<Instant>>,
}

/// The page is alive: its two-second beat, with the tab in front.
#[tauri::command]
pub fn page_beat(app: AppHandle, watch: State<PageWatch>, tab: Option<String>, stats: Option<Value>) {
    let now = Instant::now();
    let tab = tab.unwrap_or_default();
    {
        let mut beats = watch.beats.lock().unwrap();
        beats.push_back((now, tab.clone(), stats.unwrap_or(Value::Null)));
        while beats.len() > KEEP_BEATS {
            beats.pop_front();
        }
    }
    *watch.last.lock().unwrap() = Some((now, tab));
    if watch.frozen.swap(false, Ordering::SeqCst) {
        let after = watch.frozen_at.lock().unwrap().take().map(|t| t.elapsed().as_secs()).unwrap_or(0);
        log_line(&app, &json!({ "at": stamp(), "thawed": true, "frozenSeconds": after }));
    }
}

/// How long the page has been silent while it could have beaten: since its last beat or since the window was
/// last shown, whichever is later (a hidden page's timers are slowed, so hidden time never counts). Pure.
pub fn silent_for(last_beat: Option<Instant>, shown_since: Option<Instant>, now: Instant) -> Option<Duration> {
    let (beat, shown) = (last_beat?, shown_since?);
    Some(now.saturating_duration_since(beat.max(shown)))
}

/// Since when the window counts as shown. A look that comes far too late means the computer slept in between:
/// the page slept with it, so its time starts again. Pure.
fn shown_from(shown: bool, since: Option<Instant>, looked: Instant, now: Instant) -> Option<Instant> {
    let slept = now.saturating_duration_since(looked) >= ASLEEP_AFTER;
    shown.then(|| since.filter(|_| !slept).unwrap_or(now))
}

/// The beats before a freeze as the line shows them: how many seconds before `now`, the tab and the page's
/// numbers, oldest first, every `step`-th beat and always the last one. Pure.
pub fn beats_before(beats: &[(Instant, String, Value)], now: Instant, step: usize) -> Vec<Value> {
    let step = step.max(1);
    let last = beats.len().saturating_sub(1);
    beats
        .iter()
        .enumerate()
        .filter(|(i, _)| i % step == last % step)
        .map(|(_, (at, tab, stats))| {
            let mut line = json!({ "secondsBefore": now.saturating_duration_since(*at).as_secs(), "tab": tab });
            if let (Some(line), Some(stats)) = (line.as_object_mut(), stats.as_object()) {
                for (k, v) in stats {
                    line.insert(k.clone(), v.clone());
                }
            }
            line
        })
        .collect()
}

/// Which profiles to delete so only the newest `keep` stay; names are time stamps, so they sort by time. Pure.
pub fn to_remove(mut names: Vec<String>, keep: usize) -> Vec<String> {
    names.retain(|n| n.ends_with(".cpuprofile"));
    names.sort();
    let extra = names.len().saturating_sub(keep);
    names.into_iter().take(extra).collect()
}

/// The functions that held the thread longest in a V8 `.cpuprofile`, by their own samples, as
/// `(name, percent)`, `(idle)` and `(root)` left out. Pure.
pub fn hottest(profile: &Value, n: usize) -> Vec<(String, f64)> {
    let Some(nodes) = profile["nodes"].as_array() else { return Vec::new() };
    let mut by_name: Vec<(String, u64)> = Vec::new();
    let mut total = 0u64;
    for node in nodes {
        let hits = node["hitCount"].as_u64().unwrap_or(0);
        total += hits;
        let frame = &node["callFrame"];
        let function = frame["functionName"].as_str().unwrap_or("");
        if function == "(idle)" || function == "(root)" || hits == 0 {
            continue;
        }
        let url = frame["url"].as_str().unwrap_or("");
        let file = url.rsplit('/').next().unwrap_or("").split('?').next().unwrap_or("");
        let name = match (function.is_empty(), file.is_empty()) {
            (_, true) => if function.is_empty() { "(anonymous)".to_string() } else { function.to_string() },
            (true, false) => format!("(anonymous) {file}:{}", frame["lineNumber"].as_i64().unwrap_or(-1) + 1),
            (false, false) => format!("{function} {file}:{}", frame["lineNumber"].as_i64().unwrap_or(-1) + 1),
        };
        match by_name.iter_mut().find(|(n, _)| *n == name) {
            Some(entry) => entry.1 += hits,
            None => by_name.push((name, hits)),
        }
    }
    if total == 0 {
        return Vec::new();
    }
    by_name.sort_by(|a, b| b.1.cmp(&a.1));
    by_name
        .into_iter()
        .take(n)
        .map(|(name, hits)| (name, (hits as f64 * 1000.0 / total as f64).round() / 10.0))
        .collect()
}

fn stamp() -> String {
    chrono::Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string()
}

fn folder(app: &AppHandle) -> PathBuf {
    app.state::<crate::settings::SettingsStore>().folder().to_path_buf()
}

fn log_line(app: &AppHandle, line: &Value) {
    use std::io::Write;
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(folder(app).join(LOG_FILE)) {
        let _ = writeln!(file, "{line}");
    }
}

/// Starts the watch: every two seconds, a page silent past `FREEZE_AFTER` while shown is reported once.
pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let mut shown_since: Option<Instant> = None;
        loop {
            let looked = Instant::now();
            std::thread::sleep(Duration::from_secs(2));
            let shown = app
                .get_webview_window(MAIN_WINDOW)
                .map(|w| w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(true))
                .unwrap_or(false);
            shown_since = shown_from(shown, shown_since, looked, Instant::now());
            let watch = app.state::<PageWatch>();
            let (beat, tab) = match watch.last.lock().unwrap().clone() {
                Some((at, tab)) => (Some(at), tab),
                None => (None, String::new()),
            };
            let silent = silent_for(beat, shown_since, Instant::now());
            if silent.is_some_and(|s| s >= FREEZE_AFTER) && !watch.frozen.swap(true, Ordering::SeqCst) {
                *watch.frozen_at.lock().unwrap() = beat;
                report(&app, &tab, silent.unwrap_or_default());
            }
        }
    });
}

/// One freeze: the profile, the log line, the notification.
fn report(app: &AppHandle, tab: &str, silent: Duration) {
    let before = {
        let beats: Vec<_> = app.state::<PageWatch>().beats.lock().unwrap().iter().cloned().collect();
        beats_before(&beats, Instant::now(), 5)
    };
    let renderer_mb = renderer_memory_mb(app);
    let (profile_file, hot, error) = match profile(app) {
        Ok(profile) => {
            let hot = hottest(&profile, 5);
            (save_profile(app, &profile), hot, None)
        }
        Err(e) => (None, Vec::new(), Some(e)),
    };
    let line = json!({
        "at": stamp(),
        "tab": tab,
        "silentSeconds": silent.as_secs(),
        "rendererMb": renderer_mb,
        "profile": profile_file,
        "hottest": hot.iter().map(|(name, pct)| json!({ "name": name, "pct": pct })).collect::<Vec<_>>(),
        "error": error,
        "before": before,
    });
    eprintln!("MemoryCore Castle: the page froze - {line}");
    log_line(app, &line);
    use tauri_plugin_notification::NotificationExt;
    let _ = app
        .notification()
        .builder()
        .title("Castle's page stopped answering")
        .body("Tray > Reload page brings it back with your companion still awake.")
        .show();
}

/// The main page's renderers' memory together, in MB.
fn renderer_memory_mb(app: &AppHandle) -> Option<u64> {
    #[cfg(windows)]
    {
        use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
        let browser = main_browser_pid(app)?;
        let renderers = renderers_of(browser, &processes());
        let Ok(mut system) = System::new() else { return None };
        let pids: Vec<Pid> = renderers.iter().map(|p| Pid::from_u32(*p)).collect();
        system.refresh_processes_specifics(ProcessesToUpdate::Some(&pids), true, ProcessRefreshKind::nothing().with_memory());
        Some(pids.iter().filter_map(|p| system.process(*p)).map(|p| p.memory()).sum::<u64>() / (1024 * 1024))
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        None
    }
}

/// Five seconds of the page's own CPU profile, from its DevTools, as the `profile` object.
fn profile(app: &AppHandle) -> Result<Value, String> {
    cdp(app, "Profiler.enable", "{}")?;
    cdp(app, "Profiler.start", "{}")?;
    std::thread::sleep(PROFILE_FOR);
    let answer = cdp(app, "Profiler.stop", "{}")?;
    let _ = cdp(app, "Profiler.disable", "{}");
    let v: Value = serde_json::from_str(&answer).map_err(|_| "the profile came back in a shape I do not know".to_string())?;
    Ok(v["profile"].clone())
}

/// One DevTools method on the main page, answered within ten seconds.
#[cfg(windows)]
fn cdp(app: &AppHandle, method: &'static str, params: &'static str) -> Result<String, String> {
    use windows::core::HSTRING;
    let window = app.get_webview(MAIN_WINDOW).ok_or("no main window")?;
    let (tx, rx) = std::sync::mpsc::channel::<Result<String, String>>();
    window
        .with_webview(move |pw| {
            let sent = tx.clone();
            let asked = (|| -> windows::core::Result<()> {
                unsafe {
                    let core = pw.controller().CoreWebView2()?;
                    let handler = webview2_com::CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |result, json| {
                        let _ = sent.send(result.map(|_| json).map_err(|e| e.to_string()));
                        Ok(())
                    }));
                    core.CallDevToolsProtocolMethod(&HSTRING::from(method), &HSTRING::from(params), &handler)
                }
            })();
            if let Err(e) = asked {
                let _ = tx.send(Err(e.to_string()));
            }
        })
        .map_err(|_| format!("{method}: the page could not be asked"))?;
    rx.recv_timeout(Duration::from_secs(10)).map_err(|_| format!("{method}: no answer in ten seconds"))?
}

#[cfg(not(windows))]
fn cdp(_app: &AppHandle, method: &'static str, _params: &'static str) -> Result<String, String> {
    Err(format!("{method}: only on Windows"))
}

/// Writes the profile to `freezes\<time>.cpuprofile`, keeps the newest five, and returns the file's name.
fn save_profile(app: &AppHandle, profile: &Value) -> Option<String> {
    let place = folder(app).join(PROFILE_DIR);
    std::fs::create_dir_all(&place).ok()?;
    let name = format!("{}.cpuprofile", stamp().replace(':', "-"));
    std::fs::write(place.join(&name), profile.to_string()).ok()?;
    rotate(&place);
    Some(name)
}

fn rotate(folder: &Path) {
    let names = std::fs::read_dir(folder)
        .map(|it| it.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    for old in to_remove(names, KEEP_PROFILES) {
        let _ = std::fs::remove_file(folder.join(old));
    }
}

/// One process as the renderer search sees it: its id, its parent, and its command line joined with spaces.
pub struct Proc {
    pub pid: u32,
    pub parent: Option<u32>,
    pub cmd: String,
}

/// The renderers the main page's own WebView2 browser process started. Pure.
pub fn renderers_of(browser: u32, procs: &[Proc]) -> Vec<u32> {
    procs
        .iter()
        .filter(|p| p.parent == Some(browser) && p.cmd.contains("--type=renderer") && !p.cmd.contains("--extension-process"))
        .map(|p| p.pid)
        .collect()
}

/// Every process with its parent and command line, read once.
fn processes() -> Vec<Proc> {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
    let Ok(mut system) = System::new() else { return Vec::new() };
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always));
    system
        .processes()
        .iter()
        .map(|(pid, p)| Proc {
            pid: pid.as_u32(),
            parent: p.parent().map(|x| x.as_u32()),
            cmd: p.cmd().iter().map(|s| s.to_string_lossy()).collect::<Vec<_>>().join(" "),
        })
        .collect()
}

/// The id of the main page's WebView2 browser process (the parent of its renderer), read on the UI thread.
#[cfg(windows)]
fn main_browser_pid(app: &AppHandle) -> Option<u32> {
    let window = app.get_webview(MAIN_WINDOW)?;
    let (tx, rx) = std::sync::mpsc::channel::<u32>();
    window
        .with_webview(move |pw| unsafe {
            let mut pid = 0u32;
            if let Ok(core) = pw.controller().CoreWebView2() {
                let _ = core.BrowserProcessId(&mut pid);
            }
            let _ = tx.send(pid);
        })
        .ok()?;
    rx.recv_timeout(std::time::Duration::from_secs(5)).ok().filter(|pid| *pid != 0)
}

/// Asks the main page to load again, on the UI thread.
#[cfg(windows)]
fn reload_main(app: &AppHandle) {
    if let Some(window) = app.get_webview(MAIN_WINDOW) {
        let _ = window.with_webview(|pw| unsafe {
            if let Ok(core) = pw.controller().CoreWebView2() {
                let _ = core.Reload();
            }
        });
    }
}

/// Tray "Reload page": ends only the main page's renderer (a hung page cannot answer a plain reload), and the
/// `ProcessFailed` answer below loads it again. Castle, its sessions and the BROWSER's pages are never touched
/// (a room in a window of its own shares the renderer, and comes back the same way).
/// With no renderer to end, the page is simply loaded again.
#[cfg(windows)]
pub fn reload_page(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let Some(browser) = main_browser_pid(&app) else {
            reload_main(&app);
            return;
        };
        let ended: Vec<u32> = renderers_of(browser, &processes())
            .into_iter()
            .filter(|pid| end_process(*pid))
            .collect();
        if ended.is_empty() {
            reload_main(&app);
        } else {
            eprintln!("MemoryCore Castle: Reload page ended the page's renderer {ended:?}");
        }
    });
}

#[cfg(not(windows))]
pub fn reload_page(app: &AppHandle) {
    if let Some(page) = app.get_webview(MAIN_WINDOW) {
        let _ = page.reload();
    }
}

#[cfg(windows)]
fn end_process(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};
    unsafe {
        let handle = OpenProcess(PROCESS_TERMINATE, 0, pid);
        if handle.is_null() {
            return false;
        }
        let done = TerminateProcess(handle, 1) != 0;
        CloseHandle(handle);
        done
    }
}

/// How often in a minute a page is loaded again by itself: one that dies as it loads is not tried for ever.
const RELOADS_A_MINUTE: usize = 3;

/// Whether a page is one of Castle's own, by its address (a web page in the BROWSER answers for itself). Pure.
pub fn is_castles(address: &str) -> bool {
    ["http://tauri.localhost/", "https://tauri.localhost/", "tauri://localhost", "http://localhost:"].iter().any(|own| address.starts_with(own))
}

/// Whether one more reload is due, by the ones before it (kept to the last minute). Pure over its clock.
pub fn may_reload(before: &mut Vec<Instant>, now: Instant) -> bool {
    before.retain(|at| now.saturating_duration_since(*at) < Duration::from_secs(60));
    let may = before.len() < RELOADS_A_MINUTE;
    if may {
        before.push(now);
    }
    may
}

/// Every page of Castle's own comes back by itself: when its renderer exits (ended by Reload page, or crashed),
/// it is loaded again, and its session re-attaches from its snapshot as at any start.
pub fn plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri::plugin::Builder::new("page-watch")
        .on_webview_ready(|page| {
            #[cfg(windows)]
            reload_when_renderer_dies(&page);
            #[cfg(not(windows))]
            let _ = page;
        })
        .build()
}

#[cfg(windows)]
fn reload_when_renderer_dies(page: &tauri::Webview) {
    let _ = page.with_webview(|platform| {
        use webview2_com::Microsoft::Web::WebView2::Win32::{COREWEBVIEW2_PROCESS_FAILED_KIND, COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED};
        let reloads = Mutex::new(Vec::new());
        let handler = webview2_com::ProcessFailedEventHandler::create(Box::new(move |sender, args| {
            let (Some(core), Some(args)) = (sender, args) else { return Ok(()) };
            let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND(0);
            let mut address = windows::core::PWSTR::null();
            // SAFETY: the failed page's own engine, asked on the window's thread inside its event
            unsafe {
                args.ProcessFailedKind(&mut kind)?;
                core.Source(&mut address)?;
                let own = is_castles(&webview2_com::take_pwstr(address));
                if own && kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED && may_reload(&mut reloads.lock().unwrap(), Instant::now()) {
                    eprintln!("MemoryCore Castle: a page's renderer exited; loading the page again");
                    core.Reload()?;
                }
            }
            Ok(())
        }));
        let mut token = 0i64;
        // SAFETY: the controller is the live page's own, used on the window's thread inside with_webview
        unsafe {
            if let Ok(core) = platform.controller().CoreWebView2() {
                let _ = core.add_ProcessFailed(&handler, &mut token);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(pid: u32, parent: u32, cmd: &str) -> Proc {
        Proc { pid, parent: Some(parent), cmd: cmd.into() }
    }

    #[test]
    fn only_the_main_pages_renderers_are_picked() {
        let procs = vec![
            p(10, 1, "msedgewebview2.exe --type=renderer --user-data-dir=x"),
            p(11, 1, "msedgewebview2.exe --type=gpu-process"),
            p(12, 1, "msedgewebview2.exe --type=utility"),
            p(13, 2, "msedgewebview2.exe --type=renderer"),
            p(14, 1, "msedgewebview2.exe --type=renderer --extension-process"),
            Proc { pid: 15, parent: None, cmd: "--type=renderer".into() },
        ];
        assert_eq!(renderers_of(1, &procs), vec![10]);
        assert!(renderers_of(3, &procs).is_empty());
    }

    #[test]
    fn silence_counts_only_while_shown() {
        let t0 = Instant::now();
        let at = |s: u64| t0 + Duration::from_secs(s);
        // beat at 0, shown since 0, now 12 -> 12 s silent
        assert_eq!(silent_for(Some(at(0)), Some(at(0)), at(12)), Some(Duration::from_secs(12)));
        // shown again at 9 after hours hidden: only 3 s count, not a freeze
        assert_eq!(silent_for(Some(at(0)), Some(at(9)), at(12)), Some(Duration::from_secs(3)));
        // hidden, or no beat yet: nothing counts
        assert_eq!(silent_for(Some(at(0)), None, at(12)), None);
        assert_eq!(silent_for(None, Some(at(0)), at(12)), None);
        // a beat after the clock read never underflows
        assert_eq!(silent_for(Some(at(13)), Some(at(0)), at(12)), Some(Duration::ZERO));
    }

    #[test]
    fn a_computer_that_slept_is_not_a_frozen_page() {
        let t0 = Instant::now();
        let at = |s: u64| t0 + Duration::from_secs(s);
        // awake: the time shown runs on, look after look
        assert_eq!(shown_from(true, Some(at(0)), at(20), at(22)), Some(at(0)));
        // asleep for an hour between two looks: the page gets its time again
        let woke = shown_from(true, Some(at(0)), at(20), at(3620));
        assert_eq!(woke, Some(at(3620)));
        assert_eq!(silent_for(Some(at(19)), woke, at(3622)), Some(Duration::from_secs(2)));
        // a short sleep counts too
        assert_eq!(shown_from(true, Some(at(0)), at(20), at(27)), Some(at(27)));
        // shown just now, and hidden
        assert_eq!(shown_from(true, None, at(20), at(22)), Some(at(22)));
        assert_eq!(shown_from(false, Some(at(0)), at(20), at(22)), None);
    }

    #[test]
    fn the_beats_before_a_freeze_keep_their_numbers() {
        let t0 = Instant::now();
        let at = |s: u64| t0 + Duration::from_secs(s);
        let beats: Vec<(Instant, String, Value)> = (0..7)
            .map(|i| (at(i * 2), if i < 5 { "home".to_string() } else { "gate".to_string() }, json!({ "jsHeapMb": 100 + i * 100 })))
            .collect();
        let lines = beats_before(&beats, at(22), 3);
        // every third beat, counted back from the last one, oldest first
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], json!({ "secondsBefore": 22, "tab": "home", "jsHeapMb": 100 }));
        assert_eq!(lines[2], json!({ "secondsBefore": 10, "tab": "gate", "jsHeapMb": 700 }));
        // a beat without numbers still says when and where
        let bare = vec![(at(0), "chat".to_string(), Value::Null)];
        assert_eq!(beats_before(&bare, at(4), 5), vec![json!({ "secondsBefore": 4, "tab": "chat" })]);
        assert!(beats_before(&[], at(4), 5).is_empty());
    }

    #[test]
    fn only_castles_own_pages_come_back_and_never_in_a_circle() {
        assert!(is_castles("http://tauri.localhost/index.html") && is_castles("tauri://localhost") && is_castles("http://localhost:5174/"));
        assert!(!is_castles("https://www.facebook.com/") && !is_castles("https://tauri.localhost.evil.example/"));
        let t0 = Instant::now();
        let mut before = Vec::new();
        assert!((0..3).all(|_| may_reload(&mut before, t0)));
        assert!(!may_reload(&mut before, t0 + Duration::from_secs(30)), "a page that dies as it loads rests");
        assert!(may_reload(&mut before, t0 + Duration::from_secs(61)));
    }

    #[test]
    fn only_the_newest_profiles_stay() {
        let names = vec![
            "2026-12-20T01-00-00Z.cpuprofile".to_string(),
            "2026-12-20T03-00-00Z.cpuprofile".to_string(),
            "2026-12-20T02-00-00Z.cpuprofile".to_string(),
            "notes.txt".to_string(),
        ];
        assert_eq!(to_remove(names.clone(), 2), vec!["2026-12-20T01-00-00Z.cpuprofile".to_string()]);
        assert!(to_remove(names, 5).is_empty());
    }

    #[test]
    fn the_hottest_functions_are_named_by_their_own_samples() {
        let profile = json!({ "nodes": [
            { "id": 1, "callFrame": { "functionName": "(root)", "url": "", "lineNumber": -1 }, "hitCount": 0 },
            { "id": 2, "callFrame": { "functionName": "(idle)", "url": "", "lineNumber": -1 }, "hitCount": 10 },
            { "id": 3, "callFrame": { "functionName": "readChoices", "url": "http://tauri.localhost/assets/index-abc.js?v=1", "lineNumber": 41 }, "hitCount": 60 },
            { "id": 4, "callFrame": { "functionName": "", "url": "http://tauri.localhost/assets/index-abc.js", "lineNumber": 9 }, "hitCount": 20 },
            { "id": 5, "callFrame": { "functionName": "(garbage collector)", "url": "", "lineNumber": -1 }, "hitCount": 10 },
            { "id": 6, "callFrame": { "functionName": "readChoices", "url": "http://tauri.localhost/assets/index-abc.js?v=1", "lineNumber": 41 }, "hitCount": 0 }
        ]});
        let hot = hottest(&profile, 2);
        assert_eq!(hot, vec![("readChoices index-abc.js:42".to_string(), 60.0), ("(anonymous) index-abc.js:10".to_string(), 20.0)]);
        assert!(hottest(&json!({}), 5).is_empty());
    }
}
