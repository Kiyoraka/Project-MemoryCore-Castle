//! Ad blocking for the BROWSER window (Settings > Rooms > BROWSER, "Block ads", off at first).
//!
//! Castle uses no list from anyone else and fetches nothing. A request a page makes to another
//! site is refused before it leaves (browser_native::block_ads, WebView2 only) when:
//!   1. the member wrote that site in "Always block"; or
//!   2. its host or path is shaped like an ad or a tracker (the rules in this file); or
//!   3. Castle learned it here: a site that reported from three or more of the sites the member
//!      opened, and that the member never opens as a page.
//! "Always allow" passes before all three. The page the member opened is never refused, nor
//! anything from that page's own site: this blocks what a page pulls in, not where the member goes.
//!
//! What is learned is kept in one file on this computer and sent nowhere. The other sites are
//! kept by name; the sites the member opened only as salted hashes.

use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock, RwLock};
use std::time::Duration;

/// The file what Castle learned is kept in, inside the folder `start` is given.
const FILE: &str = "learned.json";
/// On how many of the member's sites another site must report before it is refused.
pub const SITES_TO_LEARN: usize = 3;
/// The most sites kept on each side; past it nothing new is learned until the member forgets.
const MOST_SITES: usize = 4000;
/// The most lines of each of the member's two lists.
pub const OWN_MAX: usize = 500;

// ---------- sites ----------

/// The two-part endings that are not a site of their own (so "a.com.my" and "b.com.my" are
/// different sites). Not the whole public suffix list: the common ones, Malaysia's first.
const TWO_PART: [&str; 16] = ["com.my", "net.my", "org.my", "gov.my", "edu.my", "co.uk", "org.uk", "ac.uk", "com.au", "net.au", "co.jp", "co.id", "com.sg", "com.br", "co.in", "co.nz"];

/// The site a host belongs to: its last two labels, or three under a two-part ending.
pub(crate) fn site_of(host: &str) -> String {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    let labels: Vec<&str> = host.split('.').collect();
    let take = if labels.len() >= 3 && TWO_PART.contains(&labels[labels.len() - 2..].join(".").as_str()) { 3 } else { 2 };
    labels[labels.len().saturating_sub(take)..].join(".")
}

fn web_url(address: &str) -> Option<tauri::Url> {
    let url = tauri::Url::parse(address).ok()?;
    (matches!(url.scheme(), "http" | "https") && url.host_str().is_some()).then_some(url)
}

/// A line of the member's lists as a host: lower-cased, an address cut down to its host, and
/// nothing that is not a host name with a dot in it.
pub fn own_host(line: &str) -> Option<String> {
    let line = line.trim().to_ascii_lowercase();
    let line = line.split_once("://").map_or(line.as_str(), |(_, rest)| rest);
    let host = line.split(['/', '?', '#', ':']).next().unwrap_or("").trim_start_matches("*.").trim_end_matches('.');
    let shaped = host.contains('.')
        && host.len() <= 253
        && host.split('.').all(|label| !label.is_empty() && label.len() <= 63 && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'));
    (shaped && host.parse::<std::net::IpAddr>().is_err()).then(|| host.to_string())
}

/// The member's list as it is kept: hosts only, each once, in the order written.
pub fn own_list(lines: &[String]) -> Vec<String> {
    let mut seen = BTreeSet::new();
    lines.iter().filter_map(|l| own_host(l)).filter(|h| seen.insert(h.clone())).take(OWN_MAX).collect()
}

/// Whether a host, or a site it belongs to, is on one of the member's lists.
fn listed(list: &BTreeSet<String>, host: &str) -> bool {
    let mut rest = host;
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

// ---------- the shape of an ad or a tracker ----------
// Castle's own rules, written here and judged only on a request to another site. They are kept
// narrow on purpose: a rule that is wrong breaks a page, and the member's "Always allow" is the
// only way past it.

/// A host label that is one of these words is an ad or tracking host ("ads.example.com").
const LABEL_IS: [&str; 22] = [
    "ad", "ads", "adserver", "adservice", "adservices", "adsystem", "advert", "adverts", "advertising", "banner", "banners", "tracker", "tracking", "track", "pixel", "pixels",
    "beacon", "beacons", "analytics", "telemetry", "metrics", "pagead",
];
/// A host label holding one of these is one too ("google-analytics", "amazon-adsystem", "pagead2").
const LABEL_HOLDS: [&str; 9] = ["adserv", "adsrv", "adsystem", "adtech", "pubads", "pagead", "analytics", "tracking", "telemetry"];
/// A path part whose name (before its first dot) is one of these ("/pagead/", "/ads.js", "/pixel.gif").
const PART_IS: [&str; 12] = ["ad", "ads", "adsbygoogle", "adserver", "pagead", "pixel", "beacon", "tracker", "tracking", "track", "analytics", "adframe"];

/// "ad" or "ads" followed only by digits, or joined to another word by a hyphen: "ads2",
/// "ad-delivery", "static-ads".
fn numbered_or_joined(label: &str) -> bool {
    let numbered = |word: &str| label.strip_prefix(word).is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()));
    numbered("ad") || numbered("ads") || (label.contains('-') && label.split('-').any(|piece| piece == "ad" || piece == "ads"))
}

fn host_shaped(host: &str) -> bool {
    let labels: Vec<&str> = host.split('.').collect();
    // the last label is the ending ("com"), never judged
    labels[..labels.len().saturating_sub(1)].iter().any(|label| LABEL_IS.contains(label) || LABEL_HOLDS.iter().any(|word| label.contains(word)) || numbered_or_joined(label))
}

fn path_shaped(path: &str) -> bool {
    path.to_ascii_lowercase().split('/').any(|part| PART_IS.contains(&part.split('.').next().unwrap_or("")))
}

/// Whether a request to another site is shaped like an ad or a tracker.
pub fn shaped(url: &tauri::Url) -> bool {
    host_shaped(&url.host_str().unwrap_or("").to_ascii_lowercase()) || path_shaped(url.path())
}

// ---------- learning ----------

/// What kind of request the page's engine says this is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// a beacon (navigator.sendBeacon, a link's ping): sent to report, never to show anything
    Ping,
    Image,
    /// a frame's own page
    Document,
    Other,
}

/// Whether a request reports on the member: a beacon, or an image whose address carries the
/// address of the page it is on (a tracking pixel).
fn reports(url: &tauri::Url, page_host: &str, kind: Kind) -> bool {
    match kind {
        Kind::Ping => true,
        Kind::Image => url.query_pairs().any(|(_, value)| value.to_ascii_lowercase().contains(page_host)),
        Kind::Document | Kind::Other => false,
    }
}

/// What Castle learned, as it is kept in the file.
#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Learned {
    /// this computer's own salt for the hashes below
    salt: String,
    /// another site -> the hashes of the member's sites it reported from (at most SITES_TO_LEARN)
    seen: BTreeMap<String, Vec<String>>,
    /// the hashes of the sites the member opened as a page
    opened: BTreeSet<String>,
    /// sites learned from pop-unders (browser_watch.rs): a missed window or move, or the member's
    /// This was an ad. Refused whatever the member opened, until Forget.
    #[serde(default)]
    popunders: BTreeSet<String>,
}

impl Learned {
    fn hash(&self, site: &str) -> String {
        let digest = Sha256::digest(format!("{}:{site}", self.salt).as_bytes());
        digest[..8].iter().map(|b| format!("{b:02x}")).collect()
    }

    /// The member opened a page of `site`. True when that is news.
    fn open(&mut self, site: &str) -> bool {
        let hash = self.hash(site);
        self.opened.len() < MOST_SITES && self.opened.insert(hash)
    }

    /// `other` reported from the member's `site`. True when that is news.
    fn saw(&mut self, other: &str, site: &str) -> bool {
        let hash = self.hash(site);
        if !self.seen.contains_key(other) && self.seen.len() >= MOST_SITES {
            return false;
        }
        let from = self.seen.entry(other.to_string()).or_default();
        if from.len() >= SITES_TO_LEARN || from.contains(&hash) {
            return false;
        }
        from.push(hash);
        true
    }

    /// Whether `other` is refused: it reported from enough sites, and the member never opens it.
    fn refuses(&self, other: &str) -> bool {
        self.popunders.contains(other) || self.refuses_reporter(other)
    }

    /// Learned from its reports: from enough of the member's sites, and never opened as a page.
    fn refuses_reporter(&self, other: &str) -> bool {
        self.seen.get(other).is_some_and(|from| from.len() >= SITES_TO_LEARN) && !self.opened.contains(&self.hash(other))
    }

    /// The sites refused now, by name, each once.
    fn refused_sites(&self) -> Vec<String> {
        let mut out: BTreeSet<String> = self.seen.keys().filter(|other| self.refuses_reporter(other)).cloned().collect();
        out.extend(self.popunders.iter().cloned());
        out.into_iter().collect()
    }

    /// Learns pop-under sites. The number that were news.
    fn learn_popunders(&mut self, sites: &[String]) -> usize {
        sites.iter().filter(|site| self.popunders.len() < MOST_SITES && self.popunders.insert((*site).clone())).count()
    }
}

fn new_salt() -> String {
    let mut bytes = [0u8; 16];
    // a salt that could not be drawn is still a salt: the hashes only keep names out of the file
    let _ = getrandom::fill(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// ---------- the verdict ----------

/// The member's two lists, as sets.
#[derive(Default)]
struct Own {
    block: BTreeSet<String>,
    allow: BTreeSet<String>,
}

/// Why a request is refused.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    Own,
    Shape,
    Learned,
}

/// Whether a page's request is refused, and whether Castle learned something from it. Never the
/// page itself, never the page's own site, never what the member always allows.
fn verdict(own: &Own, learned: &mut Learned, page: Option<&str>, request: &str, kind: Kind) -> (Option<Why>, bool) {
    let Some(asked) = web_url(request) else { return (None, false) };
    let Some(page) = page.and_then(web_url) else { return (None, false) };
    let asked_host = asked.host_str().unwrap_or("").trim_end_matches('.').to_ascii_lowercase();
    let page_host = page.host_str().unwrap_or("").trim_end_matches('.').to_ascii_lowercase();
    let (other, site) = (site_of(&asked_host), site_of(&page_host));
    if other == site || listed(&own.allow, &asked_host) {
        return (None, false);
    }
    if listed(&own.block, &asked_host) {
        return (Some(Why::Own), false);
    }
    if shaped(&asked) {
        return (Some(Why::Shape), false);
    }
    let news = reports(&asked, &page_host, kind) && learned.saw(&other, &site);
    // a frame's own page is never refused for what was learned: an embed is something the page shows
    let why = (kind != Kind::Document && learned.refuses(&other)).then_some(Why::Learned);
    (why, news)
}

// ---------- while Castle runs ----------

fn own() -> &'static RwLock<Own> {
    static OWN: OnceLock<RwLock<Own>> = OnceLock::new();
    OWN.get_or_init(RwLock::default)
}

fn learned() -> &'static Mutex<Learned> {
    static LEARNED: OnceLock<Mutex<Learned>> = OnceLock::new();
    LEARNED.get_or_init(|| Mutex::new(Learned { salt: new_salt(), ..Learned::default() }))
}

/// Each tab's page, by its label: the address its top frame is going to.
fn pages() -> &'static Mutex<HashMap<String, String>> {
    static PAGES: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    PAGES.get_or_init(Mutex::default)
}

static ON: AtomicBool = AtomicBool::new(false);
static BLOCKED: AtomicU64 = AtomicU64::new(0);
/// What was learned changed since it was last written.
static UNSAVED: AtomicBool = AtomicBool::new(false);
static FOLDER: OnceLock<PathBuf> = OnceLock::new();

/// The member's switch and two lists, kept here so a page's request never waits on the settings file.
pub fn apply(on: bool, block: &[String], allow: &[String]) {
    ON.store(on, Ordering::SeqCst);
    let mut o = own().write().unwrap();
    o.block = own_list(block).into_iter().collect();
    o.allow = own_list(allow).into_iter().collect();
}

pub fn is_on() -> bool {
    ON.load(Ordering::SeqCst)
}

/// A tab's top frame is going to `url` (the browser's navigation guard tells this).
pub fn navigating(label: &str, url: &str) {
    pages().lock().unwrap().insert(label.to_string(), url.to_string());
    if !is_on() {
        return;
    }
    if let Some(host) = web_url(url).and_then(|u| u.host_str().map(str::to_ascii_lowercase)) {
        if learned().lock().unwrap().open(&site_of(&host)) {
            UNSAVED.store(true, Ordering::Relaxed);
        }
    }
}

/// Learns the pop-under sites browser_watch.rs found (a missed window or move, or This was an ad),
/// never one the member always allows. The number that were news.
pub fn learn_popunders(sites: &[String]) -> usize {
    let allow = own().read().unwrap();
    let sites: Vec<String> = sites.iter().filter(|site| own_host(site).is_some() && !listed(&allow.allow, site)).cloned().collect();
    drop(allow);
    let news = learned().lock().unwrap().learn_popunders(&sites);
    if news > 0 {
        UNSAVED.store(true, Ordering::Relaxed);
    }
    news
}

/// Whether a window or a page of `site` is refused as a pop-under it learned (Block ads on).
pub fn refuses_popunder(site: &str) -> bool {
    is_on() && learned().lock().unwrap().popunders.contains(site)
}

/// Whether the member always allows `host`.
pub fn allowed(host: &str) -> bool {
    listed(&own().read().unwrap().allow, host)
}

/// A pop-up or a page Castle stopped, counted with the refused requests.
pub fn count_stopped() {
    BLOCKED.fetch_add(1, Ordering::Relaxed);
}

/// A closed tab's page goes with it.
pub fn forget(label: &str) {
    pages().lock().unwrap().remove(label);
}

/// Whether tab `label`'s request for `request` is refused now; a refusal is counted.
pub fn judge(label: &str, request: &str, kind: Kind) -> bool {
    if !is_on() {
        return false;
    }
    let page = pages().lock().unwrap().get(label).cloned();
    let (why, news) = verdict(&own().read().unwrap(), &mut learned().lock().unwrap(), page.as_deref(), request, kind);
    if news {
        UNSAVED.store(true, Ordering::Relaxed);
    }
    if why.is_some() {
        BLOCKED.fetch_add(1, Ordering::Relaxed);
    }
    why.is_some()
}

fn load(folder: &Path) {
    let Ok(text) = std::fs::read_to_string(folder.join(FILE)) else { return };
    let Ok(mut kept) = serde_json::from_str::<Learned>(&text) else { return };
    if kept.salt.is_empty() {
        return;
    }
    kept.seen.retain(|other, from| own_host(other).is_some() && from.len() <= SITES_TO_LEARN);
    *learned().lock().unwrap() = kept;
}

fn save(folder: &Path) -> std::io::Result<()> {
    let text = serde_json::to_string(&*learned().lock().unwrap()).map_err(std::io::Error::other)?;
    std::fs::create_dir_all(folder)?;
    let part = folder.join(format!("{FILE}.part"));
    std::fs::write(&part, text)?;
    std::fs::rename(&part, folder.join(FILE))
}

/// Keeps what was learned while Castle runs, once started (the browser window's first open):
/// read from disk at once, written again within a minute of something new.
pub fn start(folder: PathBuf) {
    if FOLDER.set(folder.clone()).is_err() {
        return;
    }
    std::thread::spawn(move || {
        load(&folder);
        loop {
            std::thread::sleep(Duration::from_secs(30));
            if UNSAVED.swap(false, Ordering::Relaxed) && save(&folder).is_err() {
                UNSAVED.store(true, Ordering::Relaxed);
            }
        }
    });
}

/// What the settings row shows.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdsState {
    pub on: bool,
    /// the sites Castle learned to refuse, by name
    pub learned: Vec<String>,
    /// the sites seen reporting, not yet from enough of the member's sites
    pub watched: usize,
    pub blocked: u64,
}

fn state_now() -> AdsState {
    let l = learned().lock().unwrap();
    let refused = l.refused_sites();
    let reporters = l.seen.keys().filter(|other| l.refuses_reporter(other)).count();
    AdsState { on: is_on(), watched: l.seen.len().saturating_sub(reporters), learned: refused, blocked: BLOCKED.load(Ordering::Relaxed) }
}

#[tauri::command]
pub fn browser_ads_state() -> AdsState {
    state_now()
}

/// Forgets everything Castle learned (Settings' "Forget"): the file is written empty, with a new salt.
#[tauri::command]
pub fn browser_ads_forget() -> Result<AdsState, String> {
    *learned().lock().unwrap() = Learned { salt: new_salt(), ..Learned::default() };
    if let Some(folder) = FOLDER.get() {
        if save(folder).is_err() {
            UNSAVED.store(true, Ordering::Relaxed);
            return Err("What Castle learned could not be cleared on disk yet. Castle tries again in a moment.".into());
        }
    }
    Ok(state_now())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(address: &str) -> tauri::Url {
        tauri::Url::parse(address).unwrap()
    }

    fn fresh() -> Learned {
        Learned { salt: "test-salt".into(), ..Learned::default() }
    }

    fn set(hosts: &[&str]) -> BTreeSet<String> {
        hosts.iter().map(|h| h.to_string()).collect()
    }

    #[test]
    fn a_learned_pop_under_is_refused_even_once_opened_and_forget_clears_it() {
        let mut l = fresh();
        assert_eq!(l.learn_popunders(&["kk8home.net".to_string(), "kk8home.net".to_string()]), 1);
        l.open("kk8home.net");
        assert!(l.refuses("kk8home.net"), "a pop-under opens itself as a page: that is no word of the member's");
        assert_eq!(l.refused_sites(), vec!["kk8home.net".to_string()]);
        let kept: Learned = serde_json::from_str(&serde_json::to_string(&l).unwrap()).unwrap();
        assert!(kept.refuses("kk8home.net"), "kept on disk");
        let older: Learned = serde_json::from_str(r#"{"salt":"s","seen":{},"opened":[]}"#).unwrap();
        assert!(older.popunders.is_empty(), "an older file reads with none");
    }

    #[test]
    fn a_host_shaped_like_an_ad_or_a_tracker_is_one() {
        for address in [
            "https://ads.example.com/x.js",
            "https://ad.network.example/show",
            "https://ads2.example.com/a",
            "https://static-ads.example.com/a",
            "https://ad-delivery.example.net/a",
            "https://www.google-analytics.com/g.js",
            "https://aax.amazon-adsystem.com/x",
            "https://pagead2.example.com/a",
            "https://securepubads.g.example.net/tag.js",
            "https://pixel.example.com/a.gif",
            "https://telemetry.example.org/v1",
        ] {
            assert!(shaped(&url(address)), "{address}");
        }
    }

    #[test]
    fn a_path_shaped_like_an_ad_or_a_tracker_is_one() {
        for address in ["https://cdn.example.com/pagead/js/show.js", "https://cdn.example.com/js/ads.js", "https://x.example.com/Pixel.gif?id=1", "https://x.example.com/v2/track", "https://x.example.com/analytics.min.js"] {
            assert!(shaped(&url(address)), "{address}");
        }
    }

    #[test]
    fn ordinary_hosts_and_paths_are_left_alone() {
        for address in [
            "https://cdn.example.com/app.js",
            "https://admin.example.com/",
            "https://add.example.com/",
            "https://adsl.example.com/",
            "https://uploads.example.com/a.png",
            "https://downloads.example.com/threads/leads",
            "https://madrid.example.com/",
            "https://fonts.example.com/css?family=Advent",
            "https://api.example.com/address/add",
            "https://img.example.com/trackpad/header.png",
            "https://shop.example.com/products/soundtrack.mp3",
            // the ending is never judged
            "https://example.ad/",
            "https://example.ads/",
        ] {
            assert!(!shaped(&url(address)), "{address}");
        }
    }

    #[test]
    fn what_pages_commonly_need_from_other_sites_is_not_shaped_like_an_ad() {
        for address in [
            "https://cdnjs.cloudflare.com/ajax/libs/vue/3.4.0/vue.global.min.js",
            "https://cdn.jsdelivr.net/npm/bootstrap@5/dist/css/bootstrap.min.css",
            "https://unpkg.com/react@18/umd/react.production.min.js",
            "https://fonts.googleapis.com/css2?family=Inter",
            "https://fonts.gstatic.com/s/inter/v13/a.woff2",
            "https://www.gstatic.com/recaptcha/releases/x/recaptcha__en.js",
            "https://www.google.com/recaptcha/api.js",
            "https://challenges.cloudflare.com/turnstile/v0/api.js",
            "https://js.stripe.com/v3/",
            "https://www.youtube.com/embed/abc",
            "https://i.ytimg.com/vi/abc/hqdefault.jpg",
            "https://player.vimeo.com/video/1",
            "https://platform.twitter.com/widgets.js",
            "https://maps.googleapis.com/maps/api/js",
            "https://accounts.google.com/gsi/client",
            "https://avatars.githubusercontent.com/u/1?v=4",
            "https://static.xx.fbcdn.net/rsrc.php/v3/a.js",
            "https://res.cloudinary.com/demo/image/upload/sample.jpg",
        ] {
            assert!(!shaped(&url(address)), "{address}");
        }
    }

    #[test]
    fn well_known_ad_and_tracking_addresses_the_rules_do_catch() {
        for address in [
            "https://ad.doubleclick.net/ddm/x",
            "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js",
            "https://securepubads.g.doubleclick.net/tag/js/gpt.js",
            "https://www.googleadservices.com/pagead/conversion.js",
            "https://adservice.google.com/adsid/integrator.js",
            "https://www.google-analytics.com/analytics.js",
            "https://analytics.tiktok.com/i18n/pixel/events.js",
            "https://c.amazon-adsystem.com/aax2/apstag.js",
            "https://sb.scorecardresearch.com/beacon.js",
        ] {
            assert!(shaped(&url(address)), "{address}");
        }
        // and ones they do not: left to what Castle learns, or to the member's own list
        for address in ["https://www.googletagmanager.com/gtm.js?id=X", "https://connect.facebook.net/en_US/fbevents.js", "https://static.hotjar.com/c/hotjar-1.js", "https://cdn.taboola.com/libtrc/loader.js", "https://bat.bing.com/bat.js"] {
            assert!(!shaped(&url(address)), "{address}");
        }
    }

    #[test]
    fn the_members_lists_take_hosts_and_whole_addresses() {
        assert_eq!(own_host(" Ads.Example.com "), Some("ads.example.com".into()));
        assert_eq!(own_host("https://www.example.com/page?x=1"), Some("www.example.com".into()));
        assert_eq!(own_host("*.example.com"), Some("example.com".into()));
        assert_eq!(own_host("example.com:8080"), Some("example.com".into()));
        for not in ["", "com", "not a host", "127.0.0.1", "exa mple.com"] {
            assert_eq!(own_host(not), None, "{not}");
        }
        let lines: Vec<String> = ["b.example.com", "nonsense", "B.example.com", "a.example.com"].iter().map(|s| s.to_string()).collect();
        assert_eq!(own_list(&lines), vec!["b.example.com".to_string(), "a.example.com".to_string()]);
    }

    #[test]
    fn a_listed_site_covers_its_hosts_but_never_its_parent() {
        let l = set(&["ads.example.com"]);
        assert!(listed(&l, "ads.example.com"));
        assert!(listed(&l, "cdn.ads.example.com"));
        assert!(!listed(&l, "example.com"));
        assert!(!listed(&l, "notads.example.com"));
    }

    #[test]
    fn the_page_and_its_own_site_are_never_refused() {
        let own = Own { block: set(&["news.example"]), allow: set(&[]) };
        let mut l = fresh();
        let page = Some("https://www.news.example/story");
        assert_eq!(verdict(&own, &mut l, page, "https://www.news.example/story", Kind::Document).0, None);
        assert_eq!(verdict(&own, &mut l, page, "https://ads.news.example/pagead/x.js", Kind::Other).0, None, "its own site, whatever the shape");
        // with no page known yet, the request is the page
        assert_eq!(verdict(&own, &mut l, None, "https://ads.example.com/x.js", Kind::Other).0, None);
        // only web addresses are judged
        assert_eq!(verdict(&own, &mut l, page, "data:text/plain,ads.example.com", Kind::Other).0, None);
    }

    #[test]
    fn the_members_lists_come_first_and_allow_wins() {
        let page = Some("https://news.example/");
        let mut l = fresh();
        let own = Own { block: set(&["widgets.example.net"]), allow: set(&["ads.partner.example"]) };
        assert_eq!(verdict(&own, &mut l, page, "https://cdn.widgets.example.net/w.js", Kind::Other).0, Some(Why::Own));
        assert_eq!(verdict(&own, &mut l, page, "https://ads.partner.example/x.js", Kind::Other).0, None, "allowed, though shaped like an ad");
        assert_eq!(verdict(&own, &mut l, page, "https://ads.other.example/x.js", Kind::Other).0, Some(Why::Shape));
        assert_eq!(verdict(&own, &mut l, page, "https://cdn.other.example/app.js", Kind::Other).0, None);
    }

    fn beacon_from(own: &Own, l: &mut Learned, site: &str) -> Option<Why> {
        verdict(own, l, Some(&format!("https://{site}/")), "https://collect.watcher.example/e", Kind::Ping).0
    }

    #[test]
    fn a_site_that_reports_from_three_of_the_members_sites_is_refused_from_then_on() {
        let own = Own::default();
        let mut l = fresh();
        assert_eq!(beacon_from(&own, &mut l, "one.example"), None);
        assert_eq!(beacon_from(&own, &mut l, "one.example"), None, "the same site twice counts once");
        assert_eq!(beacon_from(&own, &mut l, "www.one.example"), None, "and so does another host of it");
        assert_eq!(beacon_from(&own, &mut l, "two.example"), None);
        assert_eq!(l.refused_sites(), Vec::<String>::new());
        assert_eq!(beacon_from(&own, &mut l, "three.example"), Some(Why::Learned), "the third site's own beacon is the first refused");
        assert_eq!(l.refused_sites(), vec!["watcher.example".to_string()]);
        // everything it serves is refused now, on any site, except a frame's own page
        let page = Some("https://four.example/");
        assert_eq!(verdict(&own, &mut l, page, "https://cdn.watcher.example/lib.js", Kind::Other).0, Some(Why::Learned));
        assert_eq!(verdict(&own, &mut l, page, "https://www.watcher.example/embed", Kind::Document).0, None);
        // and the member's allow list still wins
        let allowing = Own { block: set(&[]), allow: set(&["watcher.example"]) };
        assert_eq!(verdict(&allowing, &mut l, page, "https://cdn.watcher.example/lib.js", Kind::Other).0, None);
    }

    #[test]
    fn a_site_the_member_opens_as_a_page_is_never_learned_away() {
        let own = Own::default();
        let mut l = fresh();
        for site in ["one.example", "two.example", "three.example"] {
            beacon_from(&own, &mut l, site);
        }
        assert!(l.refuses("watcher.example"));
        assert!(l.open("watcher.example"), "the member goes there");
        assert!(!l.refuses("watcher.example"));
        assert_eq!(verdict(&own, &mut l, Some("https://four.example/"), "https://cdn.watcher.example/lib.js", Kind::Other).0, None);
    }

    #[test]
    fn only_a_beacon_or_a_pixel_carrying_the_page_counts_as_reporting() {
        let page = "www.news.example";
        assert!(reports(&url("https://w.example/e"), page, Kind::Ping));
        assert!(reports(&url("https://w.example/i.gif?dl=https%3A%2F%2FWWW.news.example%2Fstory&z=1"), page, Kind::Image));
        assert!(!reports(&url("https://w.example/logo.png?v=3"), page, Kind::Image), "an image that carries nothing");
        assert!(!reports(&url("https://w.example/api?origin=https://www.news.example"), page, Kind::Other), "a script or a call is not a report");
        assert!(!reports(&url("https://w.example/embed?origin=https://www.news.example"), page, Kind::Document));
    }

    #[test]
    fn the_file_holds_the_members_sites_only_as_hashes() {
        let mut l = fresh();
        l.open("my-bank.example");
        l.saw("watcher.example", "my-private-site.example");
        let text = serde_json::to_string(&l).unwrap();
        assert!(text.contains("watcher.example"));
        assert!(!text.contains("my-bank") && !text.contains("my-private-site"), "{text}");
        // another computer's salt gives another hash
        let other = Learned { salt: "other-salt".into(), ..Learned::default() };
        assert_ne!(l.hash("my-bank.example"), other.hash("my-bank.example"));
        // and it reads back the same
        let back: Learned = serde_json::from_str(&text).unwrap();
        assert_eq!(back.seen, l.seen);
        assert_eq!(back.opened, l.opened);
    }

    #[test]
    fn nothing_new_is_learned_past_the_most_it_keeps() {
        let mut l = fresh();
        for n in 0..MOST_SITES {
            assert!(l.saw(&format!("w{n}.example"), "one.example"));
        }
        assert!(!l.saw("one-more.example", "one.example"));
        assert!(l.saw("w0.example", "two.example"), "a site already kept still counts up");
    }

    #[test]
    fn a_tab_refuses_only_while_on_and_counts_what_it_refuses() {
        navigating("tab-test-1", "https://news.example/");
        apply(false, &[], &[]);
        assert!(!judge("tab-test-1", "https://ads.example.com/x.js", Kind::Other), "off lets everything through");
        apply(true, &[], &["ads.friend.example".to_string()]);
        let before = BLOCKED.load(Ordering::Relaxed);
        assert!(judge("tab-test-1", "https://ads.example.com/x.js", Kind::Other));
        assert!(!judge("tab-test-1", "https://ads.friend.example/x.js", Kind::Other));
        assert!(!judge("tab-test-1", "https://cdn.news.example/app.js", Kind::Other));
        assert_eq!(BLOCKED.load(Ordering::Relaxed), before + 1);
        forget("tab-test-1");
        assert!(!judge("tab-test-1", "https://ads.example.com/x.js", Kind::Other), "a tab with no page refuses nothing");
        apply(false, &[], &[]);
    }
}
