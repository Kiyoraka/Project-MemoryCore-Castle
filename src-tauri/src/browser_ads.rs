//! Ad blocking for the BROWSER window (Settings > Rooms > BROWSER, "Block ads", off at first).
//!
//! Castle keeps one host list on this computer: StevenBlack's hosts file with its adult extension
//! (MIT licence; ads, trackers, malware and adult sites), fetched only once the member switches
//! this on and refreshed once a week. A page asking for something from a listed host is refused
//! before the request leaves (browser_native::block_ads, WebView2 only). The page the member opened
//! is never refused, nor anything from that page's own site: this blocks what a page pulls in, not
//! where the member goes. What is refused is counted while Castle runs.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::time::{Duration, SystemTime};

/// The list: StevenBlack's unified hosts with the adult extension.
pub const LIST_URL: &str = "https://raw.githubusercontent.com/StevenBlack/hosts/master/alternates/porn/hosts";
/// The file it is kept in, inside the folder `start` is given.
const FILE: &str = "hosts.txt";
/// How old the kept list may be before it is fetched again.
pub const FRESH_FOR: Duration = Duration::from_secs(7 * 24 * 3600);
/// The most Castle reads from the list's address; the real list is a few megabytes.
const MOST_BYTES: u64 = 32 * 1024 * 1024;

/// The hosts on a hosts-file list, lower-cased. Comments, the file's own local names and anything
/// that is not a host name are left out.
pub fn parse_hosts(text: &str) -> HashSet<String> {
    const LOCAL: [&str; 6] = ["localhost", "localhost.localdomain", "local", "broadcasthost", "0.0.0.0", "ip6-localhost"];
    text.lines()
        .filter_map(|line| {
            let line = line.split('#').next().unwrap_or("").trim();
            let mut words = line.split_whitespace();
            let first = words.next()?;
            // "0.0.0.0 host" or a bare "host"
            let host = match words.next() {
                Some(host) if words.next().is_none() => host,
                Some(_) => return None,
                None => first,
            };
            let host = host.trim_end_matches('.').to_ascii_lowercase();
            let shaped = host.contains('.')
                && host.len() <= 253
                && host.split('.').all(|label| !label.is_empty() && label.len() <= 63 && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'));
            (shaped && !LOCAL.contains(&host.as_str()) && host.parse::<std::net::IpAddr>().is_err()).then_some(host)
        })
        .collect()
}

/// Whether a host, or a site it belongs to, is on the list.
pub fn listed(list: &HashSet<String>, host: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    let mut rest = host.as_str();
    loop {
        if list.contains(rest) {
            return true;
        }
        match rest.split_once('.') {
            // never down to a bare ending such as "com"
            Some((_, parent)) if parent.contains('.') => rest = parent,
            _ => return false,
        }
    }
}

/// The two-part endings that are not a site of their own (so "a.com.my" and "b.com.my" are
/// different sites). Not the whole public suffix list: the common ones, Malaysia's first.
const TWO_PART: [&str; 16] = ["com.my", "net.my", "org.my", "gov.my", "edu.my", "co.uk", "org.uk", "ac.uk", "com.au", "net.au", "co.jp", "co.id", "com.sg", "com.br", "co.in", "co.nz"];

/// The site a host belongs to: its last two labels, or three under a two-part ending.
fn site_of(host: &str) -> String {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    let labels: Vec<&str> = host.split('.').collect();
    let take = if labels.len() >= 3 && TWO_PART.contains(&labels[labels.len() - 2..].join(".").as_str()) { 3 } else { 2 };
    labels[labels.len().saturating_sub(take)..].join(".")
}

fn web_host(address: &str) -> Option<String> {
    let url = tauri::Url::parse(address).ok()?;
    matches!(url.scheme(), "http" | "https").then(|| url.host_str().map(str::to_string)).flatten()
}

/// Whether a request from a page is refused: only with blocking on, never the page itself, never
/// the page's own site, and only when the request's host is listed.
pub fn refuse(list: &HashSet<String>, page: Option<&str>, request: &str) -> bool {
    let Some(asked) = web_host(request) else { return false };
    let Some(page) = page.and_then(web_host) else { return false };
    site_of(&asked) != site_of(&page) && listed(list, &asked)
}

/// Whether a list written at `written` must be fetched again at `now`.
pub fn stale(written: Option<SystemTime>, now: SystemTime) -> bool {
    match written {
        None => true,
        Some(at) => now.duration_since(at).map(|age| age > FRESH_FOR).unwrap_or(false),
    }
}

// ---------- while Castle runs ----------

#[derive(Default)]
struct Kept {
    hosts: Option<Arc<HashSet<String>>>,
    updated: Option<SystemTime>,
    problem: Option<String>,
}

fn kept() -> &'static RwLock<Kept> {
    static KEPT: OnceLock<RwLock<Kept>> = OnceLock::new();
    KEPT.get_or_init(RwLock::default)
}

/// Each tab's page, by its label: the address its top frame is going to.
fn pages() -> &'static Mutex<HashMap<String, String>> {
    static PAGES: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    PAGES.get_or_init(Mutex::default)
}

static ON: AtomicBool = AtomicBool::new(false);
static BLOCKED: AtomicU64 = AtomicU64::new(0);
static FOLDER: OnceLock<PathBuf> = OnceLock::new();

/// The member's switch, kept here so a page's request never waits on the settings file.
pub fn set_on(on: bool) {
    ON.store(on, Ordering::SeqCst);
}

pub fn is_on() -> bool {
    ON.load(Ordering::SeqCst)
}

/// A tab's top frame is going to `url` (the browser's navigation guard tells this).
pub fn navigating(label: &str, url: &str) {
    pages().lock().unwrap().insert(label.to_string(), url.to_string());
}

/// A closed tab's page goes with it.
pub fn forget(label: &str) {
    pages().lock().unwrap().remove(label);
}

/// Whether tab `label`'s request for `request` is refused now; a refusal is counted.
pub fn judge(label: &str, request: &str) -> bool {
    if !is_on() {
        return false;
    }
    let Some(hosts) = kept().read().unwrap().hosts.clone() else { return false };
    let page = pages().lock().unwrap().get(label).cloned();
    let no = refuse(&hosts, page.as_deref(), request);
    if no {
        BLOCKED.fetch_add(1, Ordering::Relaxed);
    }
    no
}

fn file_in(folder: &Path) -> PathBuf {
    folder.join(FILE)
}

/// Reads the kept list from disk, when there is one.
fn load(folder: &Path) {
    let file = file_in(folder);
    let Ok(text) = std::fs::read_to_string(&file) else { return };
    let hosts = parse_hosts(&text);
    let mut k = kept().write().unwrap();
    k.updated = std::fs::metadata(&file).and_then(|m| m.modified()).ok();
    k.hosts = (!hosts.is_empty()).then(|| Arc::new(hosts));
}

/// Fetches the list into `folder` and takes it; a list too short to be the real one is refused.
fn fetch(folder: &Path) -> Result<usize, String> {
    use std::io::Read;
    let refused = || "The ad list could not be fetched. Castle tries again later.".to_string();
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(120))
        .user_agent("MemoryCore-Castle")
        .build()
        .map_err(|_| refused())?;
    let response = client.get(LIST_URL).send().map_err(|_| refused())?;
    if !response.status().is_success() {
        return Err(refused());
    }
    let mut text = String::new();
    response.take(MOST_BYTES).read_to_string(&mut text).map_err(|_| refused())?;
    let hosts = parse_hosts(&text);
    if hosts.len() < 1000 {
        return Err("The ad list that came back was not the real list. Castle keeps the one it had.".into());
    }
    std::fs::create_dir_all(folder).map_err(|_| refused())?;
    // one fetch at a time (Update list and the weekly refresh may meet): the later waits
    static FETCHING: Mutex<()> = Mutex::new(());
    let _one = FETCHING.lock().unwrap_or_else(|p| p.into_inner());
    let part = folder.join(format!("{FILE}.part"));
    std::fs::write(&part, &text).map_err(|_| refused())?;
    std::fs::rename(&part, file_in(folder)).map_err(|_| refused())?;
    let count = hosts.len();
    let mut k = kept().write().unwrap();
    k.hosts = Some(Arc::new(hosts));
    k.updated = Some(SystemTime::now());
    k.problem = None;
    Ok(count)
}

/// Keeps the list while Castle runs, once started (the browser window's first open): read from
/// disk at once, fetched only while blocking is on and the list is missing or a week old.
pub fn start(folder: PathBuf, on: bool) {
    set_on(on);
    if FOLDER.set(folder.clone()).is_err() {
        return;
    }
    std::thread::spawn(move || {
        load(&folder);
        let mut wait_until = SystemTime::UNIX_EPOCH;
        loop {
            let now = SystemTime::now();
            if is_on() && now >= wait_until && stale(kept().read().unwrap().updated, now) {
                if let Err(problem) = fetch(&folder) {
                    kept().write().unwrap().problem = Some(problem);
                    wait_until = now + Duration::from_secs(3600);
                }
            }
            std::thread::sleep(Duration::from_secs(20));
        }
    });
}

/// What the settings row shows.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdsState {
    pub on: bool,
    pub hosts: usize,
    /// when the list was last fetched, in seconds since 1970
    pub updated: Option<u64>,
    pub blocked: u64,
    pub problem: Option<String>,
}

fn state_now() -> AdsState {
    let k = kept().read().unwrap();
    AdsState {
        on: is_on(),
        hosts: k.hosts.as_ref().map_or(0, |h| h.len()),
        updated: k.updated.and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok()).map(|d| d.as_secs()),
        blocked: BLOCKED.load(Ordering::Relaxed),
        problem: k.problem.clone(),
    }
}

#[tauri::command]
pub fn browser_ads_state() -> AdsState {
    state_now()
}

/// Fetches the list now (Settings' "Update list").
#[tauri::command]
pub async fn browser_ads_update(app: tauri::AppHandle) -> Result<AdsState, String> {
    use tauri::Manager;
    let folder = match FOLDER.get() {
        Some(folder) => folder.clone(),
        None => app.path().app_local_data_dir().map_err(|_| "Castle's data folder could not be found.".to_string())?.join("ad-block"),
    };
    tauri::async_runtime::spawn_blocking(move || fetch(&folder))
        .await
        .map_err(|_| "The update stopped before it finished.".to_string())??;
    Ok(state_now())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tab_refuses_only_while_on_and_counts_what_it_refuses() {
        kept().write().unwrap().hosts = Some(Arc::new(["ads.example.com".to_string()].into_iter().collect()));
        navigating("tab-test-1", "https://news.example/");
        set_on(false);
        assert!(!judge("tab-test-1", "https://ads.example.com/x.js"), "off lets everything through");
        set_on(true);
        let before = BLOCKED.load(Ordering::Relaxed);
        assert!(judge("tab-test-1", "https://ads.example.com/x.js"));
        assert!(!judge("tab-test-1", "https://cdn.news.example/app.js"));
        assert_eq!(BLOCKED.load(Ordering::Relaxed), before + 1);
        forget("tab-test-1");
        assert!(!judge("tab-test-1", "https://ads.example.com/x.js"), "a tab with no page refuses nothing");
        set_on(false);
    }

    fn list(hosts: &[&str]) -> HashSet<String> {
        hosts.iter().map(|h| h.to_string()).collect()
    }

    #[test]
    fn a_hosts_file_gives_its_hosts_and_nothing_else() {
        let text = "# StevenBlack\n127.0.0.1 localhost\n127.0.0.1 localhost.localdomain\n0.0.0.0 0.0.0.0\n::1 localhost\n\n0.0.0.0 Ads.Example.com # banner network\n0.0.0.0 tracker.example.net\n0.0.0.0 not a host!\n255.255.255.255 broadcasthost\n0.0.0.0 x\r\n";
        let got = parse_hosts(text);
        assert_eq!(got, list(&["ads.example.com", "tracker.example.net"]));
    }

    #[test]
    fn a_listed_host_and_its_subdomains_are_listed_but_not_its_parent() {
        let l = list(&["ads.example.com"]);
        assert!(listed(&l, "ads.example.com"));
        assert!(listed(&l, "cdn.ads.example.com"));
        assert!(listed(&l, "ADS.example.com."));
        assert!(!listed(&l, "example.com"));
        assert!(!listed(&l, "notads.example.com"));
        assert!(!listed(&l, "com"));
    }

    #[test]
    fn a_page_pulling_from_a_listed_host_is_refused() {
        let l = list(&["doubleclick.net"]);
        assert!(refuse(&l, Some("https://news.example/story"), "https://ad.doubleclick.net/x.js"));
        assert!(!refuse(&l, Some("https://news.example/story"), "https://cdn.news.example/app.js"), "an unlisted host loads");
    }

    #[test]
    fn the_page_itself_and_its_own_site_are_never_refused() {
        let l = list(&["adultsite.example"]);
        // the member went there: the page and everything from its own site load
        assert!(!refuse(&l, Some("https://www.adultsite.example/"), "https://www.adultsite.example/"));
        assert!(!refuse(&l, Some("https://www.adultsite.example/"), "https://img.adultsite.example/a.jpg"));
        // with no page known yet, the request is the page
        assert!(!refuse(&l, None, "https://adultsite.example/"));
    }

    #[test]
    fn only_web_addresses_are_judged() {
        let l = list(&["ads.example.com"]);
        assert!(!refuse(&l, Some("https://a.example/"), "data:text/plain,ads.example.com"));
        assert!(!refuse(&l, Some("https://a.example/"), "not an address"));
        assert!(refuse(&l, Some("https://a.example/"), "http://ads.example.com/b.gif"));
    }

    #[test]
    fn a_list_is_fetched_again_after_a_week_or_when_there_is_none() {
        let now = SystemTime::now();
        assert!(stale(None, now));
        assert!(!stale(Some(now - Duration::from_secs(3600)), now));
        assert!(stale(Some(now - FRESH_FOR - Duration::from_secs(1)), now));
        // a clock that went back keeps the list
        assert!(!stale(Some(now + Duration::from_secs(60)), now));
    }
}
