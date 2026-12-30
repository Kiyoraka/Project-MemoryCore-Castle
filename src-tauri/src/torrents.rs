//! TORRENTS in BROWSER's Downloads panel, mapped from the Alice Keep's Phase 22 (the Castle's
//! S-1202-7: a real client, every torrent in quarantine until the Sentinel has looked).
//!
//! - **The engine**: one librqbit `Session`, its state (fastresume) in Castle's settings folder, so a
//!   download goes on after a restart. Every torrent downloads into its own folder under
//!   `<the member's downloads>/Castle Torrents/Quarantine/<infohash>`.
//! - **Never seeding**: a torrent that completes leaves the session with its files kept - the upload
//!   stops and the file handles are let go before the Sentinel looks.
//! - **The Sentinel's check** (`torrent_check.rs`): its rules on the file list, then the system's own
//!   scanner. Clean moves the folder to `Castle Torrents/<name>` with Windows' internet mark on every
//!   file; held stays in quarantine with its reasons. An alert says which (Settings > Alerts).
//! - **The book**: `torrents.json` keeps what librqbit does not (the name, when it came, the verdict,
//!   where it went); a private tab's torrent is never written there, and it runs in an engine of its own that keeps
//!   nothing on disk, so it does not come back after a restart.
//! - **Its own folder only**: the engine asks `OwnFolder` before it makes a torrent's files, on every road in
//!   (a magnet once its file list has come, a .torrent, a torrent carried on after a restart, a private tab's),
//!   and a torrent with a file name that could lead elsewhere is refused with nothing written.
//! - **Direct**: torrents connect from this computer; the panel says so.

use librqbit::api::TorrentIdOrHash;
use librqbit::limits::LimitsConfig;
use librqbit::storage::filesystem::{FilesystemStorage, FilesystemStorageFactory};
use librqbit::storage::{BoxStorageFactory, StorageFactory, StorageFactoryExt};
use librqbit::{AddTorrent, AddTorrentOptions, AddTorrentResponse, DhtSessionConfig, ManagedTorrent, ManagedTorrentShared, Session, SessionOptions, SessionPersistenceConfig, TorrentMetadata, TorrentStatsState};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// The panel's two events: every torrent's card, and "a page handed one over" (the panel turns to TORRENTS).
pub const STATE_EVENT: &str = "torrents-state";
pub const OFFERED_EVENT: &str = "torrents-offered";
const BOOK_FILE: &str = "torrents.json";
const SESSION_FOLDER: &str = "torrents-session";
/// The DHT's own state (its node list and its port), never librqbit's shared default file: another
/// program on this PC using librqbit (the Alice Keep) holds that one and its port.
const DHT_FILE: &str = "torrents-dht.json";

/// The DHT kept in `folder`, on its own port (random the first time, then kept).
fn dht_in(folder: &Path) -> DhtSessionConfig {
    DhtSessionConfig {
        persistence: Some(librqbit::dht::DhtPersistenceConfig { config_filename: Some(folder.join(DHT_FILE)), ..Default::default() }),
        ..Default::default()
    }
}

/// What the member chose for the torrents (the panel's Limits). 0 is no limit, or for the connections the engine's own 128.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TorrentSettings {
    /// KB a second (1,024 bytes), over all torrents together
    pub down_kb: u32,
    /// while a torrent downloads; a finished one sends nothing
    pub up_kb: u32,
    /// connections for each torrent
    pub peers: u16,
    /// peers found through other peers (the DHT), beside the torrent's own trackers
    pub dht: bool,
    /// a torrent of more than one file waits until the member has chosen its files
    pub choose: bool,
}

impl Default for TorrentSettings {
    fn default() -> Self {
        Self { down_kb: 0, up_kb: 0, peers: 0, dht: true, choose: false }
    }
}

impl TorrentSettings {
    /// Kept inside what works: a speed under one block a second (16 KB) would stop every peer, and with
    /// only a few connections the addresses that never answer hold every place (seen with 10 on a real torrent).
    fn clean(self) -> Self {
        let speed = |kb: u32| if kb == 0 { 0 } else { kb.clamp(50, 1024 * 1024) };
        Self { down_kb: speed(self.down_kb), up_kb: speed(self.up_kb), peers: if self.peers == 0 { 0 } else { self.peers.clamp(20, 500) }, dht: self.dht, choose: self.choose }
    }

    fn limits(&self) -> LimitsConfig {
        let bytes = |kb: u32| std::num::NonZeroU32::new(kb.saturating_mul(1024));
        LimitsConfig { upload_bps: bytes(self.up_kb), download_bps: bytes(self.down_kb) }
    }

    /// Always said, so that a cleared field gives the next torrent the engine's own number and not the last start's.
    fn peer_limit(&self) -> Option<usize> {
        Some(if self.peers > 0 { self.peers.into() } else { 128 })
    }

    /// An engine's options with the member's choices in them, and the guard over where its files go.
    fn within(&self, options: SessionOptions) -> SessionOptions {
        SessionOptions { ratelimits: self.limits(), peer_limit: self.peer_limit(), dht: options.dht.filter(|_| self.dht), default_storage_factory: Some(OwnFolder.boxed()), ..options }
    }
}

fn chosen(app: &AppHandle) -> TorrentSettings {
    app.state::<crate::settings::SettingsStore>().get().torrents.clean()
}

/// The room kept free on the disk beyond the torrent itself.
pub const ROOM_SPARE: u64 = 1024 * 1024 * 1024;
/// The longest magnet link taken.
pub const MAGNET_CAP: usize = 4_000;

// ---------------------------------------------------------------- pure helpers

/// A magnet link the Keep takes (pure): `magnet:?` with a BitTorrent hash (40 hex or 32 base32), one line, at most
/// 4,000 characters.
pub fn good_magnet(text: &str) -> bool {
    let t = text.trim();
    if t.len() > MAGNET_CAP || t.chars().any(|c| c.is_whitespace() || c.is_control()) || !t.starts_with("magnet:?") {
        return false;
    }
    btih_of(t).is_some()
}

/// The BitTorrent hash a magnet names, lower case (pure).
pub fn btih_of(magnet: &str) -> Option<String> {
    let query = magnet.split_once('?')?.1;
    query.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        if k != "xt" {
            return None;
        }
        let h = v.strip_prefix("urn:btih:").or_else(|| v.strip_prefix("urn%3Abtih%3A"))?;
        let ok = (h.len() == 40 && h.chars().all(|c| c.is_ascii_hexdigit())) || (h.len() == 32 && h.chars().all(|c| c.is_ascii_alphanumeric()));
        ok.then(|| h.to_ascii_lowercase())
    })
}

/// A name safe for a Windows folder (pure): no reserved characters, no trailing dots or spaces, at most 120 chars.
pub fn folder_name(name: &str) -> String {
    let cleaned: String = name.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '_' } else { c }).collect();
    let trimmed = cleaned.trim().trim_end_matches(['.', ' ']).chars().take(120).collect::<String>();
    if trimmed.is_empty() || is_device(&trimmed) {
        "torrent".into()
    } else {
        trimmed
    }
}

/// A name Windows keeps for a device, whatever follows its first dot: `NUL`, `com1.txt` (pure).
fn is_device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or("").trim_end().to_uppercase();
    let numbered = |rest: &str| matches!(rest, "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "\u{b9}" | "\u{b2}" | "\u{b3}");
    matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$") || stem.strip_prefix("COM").or(stem.strip_prefix("LPT")).is_some_and(numbered)
}

/// One name from a torrent, a file's or a folder's, that stays where it is put (pure). No system takes a
/// separator, `.`, `..` or an empty name. Windows also reads a drive or a second stream in a `:`, opens a device
/// by its name, and drops a dot or space at the end; on a Mac those are ordinary names (`Part 1: Intro`, the
/// Finder's own `Icon\r`) and cannot lead out of the folder.
fn plain_name(name: &str, windows: bool) -> bool {
    let anywhere = !matches!(name, "" | "." | "..") && !name.contains(['/', '\\', '\0']);
    anywhere && !(windows && (name.contains(|c: char| c == ':' || c.is_control()) || name.ends_with(['.', ' ']) || is_device(name)))
}

/// Why a torrent with these names is refused, or None (pure). It reads on after "The torrent could not start:".
fn refusal<'a>(names: impl IntoIterator<Item = std::borrow::Cow<'a, str>>, windows: bool) -> Option<String> {
    let bad = names.into_iter().find(|n| !plain_name(n, windows))?;
    let shown: String = bad.chars().map(|c| if c.is_control() { ' ' } else { c }).take(60).collect();
    Some(format!("it has a file or folder name that is not safe on this computer (\"{shown}\"), so Castle refused it."))
}

/// The engine's error, by the one name for it that the engine gives out.
type EngineError = <TorrentIdOrHash as TryFrom<&'static str>>::Error;

/// The engine's own way to keep files, with a look at the torrent's names first. The engine asks it for every
/// torrent, whichever way it came in, before it makes the first folder or file.
#[derive(Clone, Copy)]
struct OwnFolder;

impl StorageFactory for OwnFolder {
    type Storage = FilesystemStorage;

    fn create(&self, shared: &ManagedTorrentShared, metadata: &TorrentMetadata) -> Result<FilesystemStorage, EngineError> {
        let info = &metadata.info;
        // the names as they are written in the torrent: joined to a path, one with a drive has already lost its folder.
        // What a torrent of many files is called ("Film: Part 2") is only shown, never a place on the disk; a torrent
        // of one file has that name as its file's
        let names = info.iter_file_details().flat_map(|f| f.filename.iter_components());
        if let Some(why) = refusal(names, cfg!(windows)) {
            // one carried on from an older Castle has a card already
            with_entry(&shared.info_hash.as_string(), |e| e.line = format!("The torrent could not start: {why}"));
            return Err(EngineError::msg(why));
        }
        FilesystemStorageFactory::default().create(shared, metadata)
    }

    /// The engine keeps its list of torrents only for files on the disk, which these are.
    fn is_type_id(&self, id: std::any::TypeId) -> bool {
        FilesystemStorageFactory::default().is_type_id(id)
    }

    fn clone_box(&self) -> BoxStorageFactory {
        self.boxed()
    }
}

/// Whether the disk has room (pure): the torrent plus a spare gigabyte.
pub fn room_ok(free: u64, need: u64) -> bool {
    free >= need.saturating_add(ROOM_SPARE)
}

/// A card's state (pure): the Sentinel's word wins; then librqbit's state; no size yet means the file list is still coming.
pub fn state_of(verdict: &str, live: &str, total: u64) -> &'static str {
    match verdict {
        "checking" => return "checking",
        "clean" => return "clean",
        "held" => return "held",
        "failed" => return "failed",
        _ => {}
    }
    match live {
        "error" => "failed",
        "paused" => "paused",
        _ if total == 0 => "metadata",
        _ => "running",
    }
}

/// The first free folder for a released torrent: `name`, then `name (2)`, `name (3)` ... (pure over `exists`).
pub fn free_folder(base: &Path, name: &str, exists: impl Fn(&Path) -> bool) -> PathBuf {
    let first = base.join(name);
    if !exists(&first) {
        return first;
    }
    (2..1000).map(|n| base.join(format!("{name} ({n})"))).find(|p| !exists(p)).unwrap_or_else(|| base.join(format!("{name} (new)")))
}

// ---------------------------------------------------------------- the book

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Entry {
    /// the info hash, lower-case hex
    pub id: String,
    pub name: String,
    pub added: u64,
    /// '' while it downloads; then checking, clean, held or failed
    pub verdict: String,
    pub reasons: Vec<String>,
    /// the quarantine folder, or where a clean torrent was moved
    pub path: String,
    /// where a clean torrent is being moved, written before the move and emptied after it
    pub moving_to: String,
    /// a finished torrent's files the member left out, as they are named in it: the engine makes every file at the start,
    /// so these go before the Sentinel looks
    pub skip: Vec<String>,
    /// it waits for the member to choose its files
    pub choosing: bool,
    /// its choice is being changed just now: not called finished meanwhile
    #[serde(skip)]
    pub changing: bool,
    pub size: u64,
    #[serde(skip)]
    pub private: bool,
    /// a message for the card (no room on the disk ...)
    #[serde(skip)]
    pub line: String,
}

/// One card, as the panel draws it.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TItem {
    pub id: String,
    pub name: String,
    pub state: String,
    pub size: u64,
    pub done: u64,
    pub speed: u64,
    pub peers: u32,
    pub reasons: Vec<String>,
    pub line: String,
    pub path: String,
    pub private: bool,
    /// how many files it has, 0 until their list has come
    pub files: usize,
    pub choosing: bool,
}

/// One file of a torrent, for the member to choose.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TFile {
    pub index: usize,
    pub path: String,
    pub size: u64,
    pub wanted: bool,
}

struct Book {
    entries: Vec<Entry>,
    folder: PathBuf,
    quarantine: PathBuf,
    released: PathBuf,
}

fn book() -> &'static Mutex<Book> {
    static B: OnceLock<Mutex<Book>> = OnceLock::new();
    B.get_or_init(|| Mutex::new(Book { entries: Vec::new(), folder: PathBuf::new(), quarantine: PathBuf::new(), released: PathBuf::new() }))
}

fn session() -> Option<Arc<Session>> {
    SESSION.get().cloned()
}

static SESSION: OnceLock<Arc<Session>> = OnceLock::new();
/// The private tabs' own engine, made at their first torrent.
static PRIVATE: tokio::sync::OnceCell<Arc<Session>> = tokio::sync::OnceCell::const_new();

/// The engine of private tabs keeps nothing: no list of its torrents, no progress, no DHT file. Pure.
fn private_options() -> SessionOptions {
    SessionOptions { persistence: None, fastresume: false, dht: Some(DhtSessionConfig { persistence: None, ..Default::default() }), ..Default::default() }
}

async fn private_session(quarantine: PathBuf, chosen: &TorrentSettings) -> Result<Arc<Session>, String> {
    PRIVATE.get_or_try_init(|| Session::new_with_opts(quarantine, chosen.within(private_options()))).await.cloned().map_err(|e| format!("The torrent engine did not start: {e}"))
}

/// Both engines, each with whether it is the private one.
fn sessions() -> Vec<(Arc<Session>, bool)> {
    session().map(|s| (s, false)).into_iter().chain(PRIVATE.get().cloned().map(|s| (s, true))).collect()
}

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn save(b: &Book) {
    if b.folder.as_os_str().is_empty() {
        return;
    }
    let kept: Vec<&Entry> = b.entries.iter().filter(|e| !e.private).collect();
    if let Ok(text) = serde_json::to_string_pretty(&kept) {
        let tmp = b.folder.join(format!("{BOOK_FILE}.tmp"));
        if std::fs::write(&tmp, text).is_ok() {
            let _ = std::fs::rename(&tmp, b.folder.join(BOOK_FILE));
        }
    }
}

fn with_entry<R>(id: &str, f: impl FnOnce(&mut Entry) -> R) -> Option<R> {
    let mut b = book().lock().unwrap();
    let r = b.entries.iter_mut().find(|e| e.id == id).map(f);
    save(&b);
    r
}

// ---------------------------------------------------------------- the engine

/// The folders under his downloads folder (the one FILES uses).
fn folders(app: &AppHandle) -> (PathBuf, PathBuf) {
    let s = app.state::<crate::settings::SettingsStore>().get();
    let base = s.downloads_folder.clone().map(PathBuf::from).filter(|p| !p.as_os_str().is_empty()).or_else(|| app.path().download_dir().ok()).unwrap_or_else(|| PathBuf::from("."));
    let released = base.join("Castle Torrents");
    (released.join("Quarantine"), released)
}

/// At Castle's start: the book read, the session made (its torrents carried on), the cards sent every second.
pub fn start(app: &AppHandle, settings_folder: PathBuf) {
    let (quarantine, released) = folders(app);
    let _ = std::fs::create_dir_all(&quarantine);
    let entries: Vec<Entry> = std::fs::read_to_string(settings_folder.join(BOOK_FILE)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    {
        let mut b = book().lock().unwrap();
        b.entries = entries;
        b.folder = settings_folder.clone();
        b.quarantine = quarantine.clone();
        b.released = released;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let opts = chosen(&app).within(SessionOptions {
            persistence: Some(SessionPersistenceConfig::Json { folder: Some(settings_folder.join(SESSION_FOLDER)) }),
            fastresume: true,
            dht: Some(dht_in(&settings_folder)),
            ..Default::default()
        });
        match Session::new_with_opts(quarantine, opts).await {
            Ok(s) => {
                let _ = SESSION.set(s);
                check_again(&app);
            }
            Err(e) => {
                eprintln!("torrents: the engine did not start: {e:#}");
                return;
            }
        }
        let mut last = String::new();
        loop {
            let cards = list_now();
            finish_completed(&app);
            let key = serde_json::to_string(&cards).unwrap_or_default();
            if key != last {
                tell(&app, &cards);
                last = key;
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    });
}

/// The cards to the main window and the browser's own window, as the downloader tells them.
fn tell(app: &AppHandle, cards: &[TItem]) {
    let _ = app.emit_to("main", STATE_EVENT, cards);
    let _ = app.emit_to(crate::browser::UI, STATE_EVENT, cards);
}

/// A page handed a torrent over: the panel turns to TORRENTS, in either window.
fn offered(app: &AppHandle, id: &str) {
    let said = serde_json::json!({ "id": id });
    let _ = app.emit_to("main", OFFERED_EVENT, &said);
    let _ = app.emit_to(crate::browser::UI, OFFERED_EVENT, &said);
}

/// An alert (Settings > Alerts, the torrent source): it stays quiet while BROWSER is on screen.
fn alert(app: &AppHandle, title: &str, body: &str) {
    crate::alerts::fire(app, "torrent", title, body);
}

fn handle_of(id: &str) -> Option<(Arc<Session>, usize, Arc<ManagedTorrent>)> {
    sessions().into_iter().find_map(|(s, _)| {
        let found = s.with_torrents(|it| {
            for (n, h) in it {
                if h.info_hash().as_string() == id {
                    return Some((n, h.clone()));
                }
            }
            None
        });
        found.map(|(n, h)| (s, n, h))
    })
}

fn live_word(state: &TorrentStatsState) -> &'static str {
    match state {
        TorrentStatsState::Paused => "paused",
        TorrentStatsState::Error => "error",
        TorrentStatsState::Live => "live",
        _ => "initializing",
    }
}

/// Every card: the session's torrents with the book's words, then the book's torrents that left the session.
fn list_now() -> Vec<TItem> {
    let mut cards: Vec<TItem> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for (s, private) in sessions() {
        let handles: Vec<Arc<ManagedTorrent>> = s.with_torrents(|it| it.map(|(_, h)| h.clone()).collect());
        for h in handles {
            let id = h.info_hash().as_string();
            let stats = h.stats();
            let name = h.name().unwrap_or_default();
            let entry = {
                let mut b = book().lock().unwrap();
                if !b.entries.iter().any(|e| e.id == id) {
                    let path = b.quarantine.join(&id).display().to_string();
                    b.entries.push(Entry { id: id.clone(), name: name.clone(), added: now_secs(), path, private, ..Entry::default() });
                }
                let e = b.entries.iter_mut().find(|e| e.id == id).unwrap();
                if e.name.is_empty() && !name.is_empty() {
                    e.name = name.clone();
                }
                // only the chosen files are counted, once the engine has looked at what is there
                if stats.total_bytes > 0 && !matches!(stats.state, TorrentStatsState::Initializing { .. }) {
                    e.size = stats.total_bytes;
                }
                let e = e.clone();
                save(&b);
                e
            };
            // while the engine still looks at what is there, it counts the files left out too
            if stats.total_bytes > 0 && !matches!(stats.state, TorrentStatsState::Initializing { .. }) && entry.line.is_empty() && !entry.choosing && !stats.finished {
                check_room(&s, &id, &entry.path, stats.total_bytes.saturating_sub(stats.progress_bytes), &h);
            }
            let live = stats.live.as_ref();
            let speed = live.map(|l| (l.download_speed.mbps * 1024.0 * 1024.0) as u64).unwrap_or(0);
            let peers = live.map(|l| l.snapshot.peer_stats.live as u32).unwrap_or(0);
            seen.push(id.clone());
            cards.push(TItem {
                id: id.clone(),
                name: if entry.name.is_empty() { format!("Torrent {}", &id[..8.min(id.len())]) } else { entry.name.clone() },
                state: state_of(&entry.verdict, live_word(&stats.state), stats.total_bytes).into(),
                size: stats.total_bytes,
                done: stats.progress_bytes,
                speed,
                peers,
                reasons: entry.reasons.clone(),
                line: entry.line.clone(),
                path: entry.path.clone(),
                private: entry.private,
                files: files_of(&h).len(),
                choosing: entry.choosing,
            });
        }
    }
    let b = book().lock().unwrap();
    for e in b.entries.iter().filter(|e| !seen.contains(&e.id)) {
        let state = if e.verdict.is_empty() { "failed" } else { state_of(&e.verdict, "", e.size) };
        cards.push(TItem {
            id: e.id.clone(),
            name: e.name.clone(),
            state: state.into(),
            size: e.size,
            done: e.size,
            reasons: e.reasons.clone(),
            line: e.line.clone(),
            path: e.path.clone(),
            private: e.private,
            ..TItem::default()
        });
    }
    cards.sort_by_key(|c| std::cmp::Reverse(b.entries.iter().find(|e| e.id == c.id).map(|e| e.added).unwrap_or(0)));
    cards
}

/// A torrent's files; the padding some torrents carry between them is not one.
fn files_of(h: &ManagedTorrent) -> Vec<TFile> {
    let only = h.only_files();
    h.with_metadata(|m| {
        let files = m.file_infos.iter().enumerate().filter(|(_, f)| !f.attrs.padding);
        files.map(|(index, f)| TFile { index, path: f.relative_filename.display().to_string().replace('\\', "/"), size: f.len, wanted: only.as_ref().is_none_or(|o| o.contains(&index)) }).collect()
    })
    .unwrap_or_default()
}

/// A name as Windows may see it: `Film.mkv`, `film.mkv.` and `film.mkv::$DATA` are one file. Pure.
fn on_disk(path: &str) -> String {
    let part = |p: &str| p.split(':').next().unwrap_or("").trim_end_matches(['.', ' ']).to_lowercase();
    path.split('/').map(part).collect::<Vec<_>>().join("/")
}

/// The names the member leaves out by wanting only `wanted`. Pure. A name that may be a wanted file's on the disk is
/// never left out.
fn left_out(files: &[TFile], wanted: &[usize]) -> Result<Vec<String>, String> {
    if wanted.is_empty() || !wanted.iter().all(|w| files.iter().any(|f| f.index == *w)) {
        return Err("Choose at least one of the torrent's files.".into());
    }
    let (keep, rest): (Vec<&TFile>, Vec<&TFile>) = files.iter().partition(|f| wanted.contains(&f.index));
    let kept: std::collections::HashSet<String> = keep.iter().map(|f| on_disk(&f.path)).collect();
    Ok(rest.iter().filter(|f| !kept.contains(&on_disk(&f.path))).map(|f| f.path.clone()).collect())
}

/// Takes the files the member left out, and the folders they leave empty, out of a finished torrent's own quarantine
/// folder. A name that would lead anywhere else is passed over. False when one of them would not go (another program
/// holds it, say).
fn clear_left_out(folder: &Path, skip: &[String]) -> bool {
    let mut all = true;
    for name in skip {
        let relative = Path::new(name);
        if relative.as_os_str().is_empty() || !relative.components().all(|c| matches!(c, std::path::Component::Normal(_))) {
            continue;
        }
        let file = folder.join(relative);
        if !file.is_file() {
            continue;
        }
        // a scanner may look at it for a moment
        let gone = (0..5).any(|n| {
            std::thread::sleep(Duration::from_millis(n * 200));
            std::fs::remove_file(&file).is_ok()
        });
        all &= gone;
        // a folder that still holds something stays by itself
        for parent in file.ancestors().skip(1).take_while(|p| gone && *p != folder) {
            if std::fs::remove_dir(parent).is_err() {
                break;
            }
        }
    }
    all
}

/// Free space on the disk that holds this folder (sysinfo; unknown is treated as room).
fn free_space(path: &Path) -> Option<u64> {
    let disks = sysinfo::Disks::new_with_refreshed_list().ok()?;
    let target = path.display().to_string().to_ascii_lowercase();
    disks
        .iter()
        .filter(|d| target.starts_with(&d.mount_point().display().to_string().to_ascii_lowercase()))
        .max_by_key(|d| d.mount_point().as_os_str().len())
        .map(|d| d.available_space())
}

fn check_room(s: &Arc<Session>, id: &str, path: &str, need: u64, h: &Arc<ManagedTorrent>) {
    if let Some(free) = free_space(Path::new(path)) {
        if !room_ok(free, need) {
            with_entry(id, |e| e.line = "Not enough room on the disk - free some space, then press Resume".into());
            let (s, h) = (s.clone(), h.clone());
            tauri::async_runtime::spawn(async move {
                let _ = s.pause(&h).await;
            });
        }
    }
}

/// The torrents whose check a closed Castle cut off. Pure.
fn cut_off(entries: &[Entry]) -> Vec<String> {
    entries.iter().filter(|e| e.verdict == "checking").map(|e| e.id.clone()).collect()
}

/// At Castle's start: a check that was cut off is made again, or its torrent would say "checking" for ever.
fn check_again(app: &AppHandle) {
    let ids = cut_off(&book().lock().unwrap().entries);
    for id in ids {
        tauri::async_runtime::spawn(look_at(app.clone(), id));
    }
}

/// A finished torrent out of its session (files kept), looked at by the Sentinel, the verdict carried out.
async fn look_at(app: AppHandle, id: String) {
    if let Some((s, n, _)) = handle_of(&id) {
        let _ = s.delete(TorrentIdOrHash::Id(n), false).await;
    }
    let entry = book().lock().unwrap().entries.iter().find(|e| e.id == id).cloned();
    let Some(entry) = entry else { return };
    if let Some(target) = moved_already(&entry) {
        return moved_out(&app, &entry, &target);
    }
    let verdict = tauri::async_runtime::spawn_blocking(move || {
        let folder = PathBuf::from(&entry.path);
        let cleared = clear_left_out(&folder, &entry.skip);
        let mut verdict = crate::torrent_check::check(&folder, &entry.name);
        if !cleared {
            verdict.clean = false;
            verdict.reasons.push("a file you left out could not be cleared".into());
        }
        (verdict, entry)
    })
    .await;
    if let Ok((v, entry)) = verdict {
        release(&app, &entry, v);
    }
}

/// A torrent that completed: out of the session (files kept, no seeding), then the Sentinel looks.
fn finish_completed(app: &AppHandle) {
    for (s, _) in sessions() {
        finish_in(app, s);
    }
}

fn finish_in(app: &AppHandle, s: Arc<Session>) {
    let done: Vec<Arc<ManagedTorrent>> = s.with_torrents(|it| it.filter(|(_, h)| h.stats().finished).map(|(_, h)| h.clone()).collect());
    for h in done {
        let id = h.info_hash().as_string();
        let fresh = with_entry(&id, |e| {
            // asked again under the book's lock: a choice may have been made since
            if e.verdict.is_empty() && !e.choosing && !e.changing && h.stats().finished {
                // the engine's own word on what was left out, kept with the verdict in case Castle closes now
                let files = files_of(&h);
                let wanted: Vec<usize> = files.iter().filter(|f| f.wanted).map(|f| f.index).collect();
                e.skip = left_out(&files, &wanted).unwrap_or_default();
                e.verdict = "checking".into();
                true
            } else {
                false
            }
        })
        .unwrap_or(false);
        if !fresh {
            continue;
        }
        drop(h);
        tauri::async_runtime::spawn(look_at(app.clone(), id));
    }
}

/// The Sentinel's verdict carried out: clean moves the folder out with Windows' mark on every file; held stays put.
fn release(app: &AppHandle, entry: &Entry, v: crate::torrent_check::Verdict) {
    let name = if entry.name.is_empty() { entry.id.clone() } else { entry.name.clone() };
    if !v.clean {
        let first = v.reasons.first().cloned().unwrap_or_else(|| "the Sentinel held it".into());
        with_entry(&entry.id, |e| {
            e.verdict = "held".into();
            e.reasons = v.reasons.clone();
        });
        alert(app, "A torrent is held", &format!("{name} is held in quarantine - {first}"));
        return;
    }
    let released = book().lock().unwrap().released.clone();
    let target = free_folder(&released, &folder_name(&name), |p| p.exists());
    let from = PathBuf::from(&entry.path);
    // marked while still in quarantine, and the way out written down first: Castle may be closed at any moment
    mark_all(&from, &entry.id, entry.private);
    with_entry(&entry.id, |e| e.moving_to = target.display().to_string());
    let moved = std::fs::create_dir_all(&released).and_then(|_| std::fs::rename(&from, &target));
    match moved {
        Ok(()) => moved_out(app, entry, &target),
        Err(_) => {
            with_entry(&entry.id, |e| {
                e.verdict = "held".into();
                e.moving_to.clear();
                e.reasons = vec!["clean, but it could not be moved out of quarantine".into()];
            });
        }
    }
}

/// A clean torrent that is out of quarantine: written down, and said.
fn moved_out(app: &AppHandle, entry: &Entry, target: &Path) {
    with_entry(&entry.id, |e| {
        e.verdict = "clean".into();
        e.path = target.display().to_string();
        e.moving_to.clear();
        e.reasons.clear();
    });
    let name = if entry.name.is_empty() { &entry.id } else { &entry.name };
    alert(app, "A torrent is clean", &format!("{name} is clean - moved to Castle Torrents"));
}

/// Where a torrent went whose move was done, but not written down before Castle closed.
fn moved_already(entry: &Entry) -> Option<PathBuf> {
    let target = PathBuf::from(&entry.moving_to);
    (!entry.moving_to.is_empty() && !Path::new(&entry.path).exists() && target.exists()).then_some(target)
}

/// Windows' mark from the internet on every file of a released torrent.
fn mark_all(folder: &Path, id: &str, private: bool) {
    let source = format!("magnet:?xt=urn:btih:{id}");
    let mut stack = vec![folder.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else {
                crate::downloads::mark_from_internet(&p, &source, "", private);
            }
        }
    }
}

// ---------------------------------------------------------------- adding

/// The torrents being added: a magnet is in no engine until its file list has come.
static ADDING: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct Adding(String);

impl Adding {
    /// None while the same torrent is being added already, in either engine.
    fn begin(id: &str) -> Option<Adding> {
        let mut now = ADDING.lock().unwrap_or_else(|p| p.into_inner());
        if now.iter().any(|a| a == id) {
            return None;
        }
        now.push(id.into());
        Some(Adding(id.into()))
    }
}

impl Drop for Adding {
    fn drop(&mut self) {
        ADDING.lock().unwrap_or_else(|p| p.into_inner()).retain(|a| *a != self.0);
    }
}

async fn add(app: &AppHandle, magnet: Option<String>, bytes: Option<Vec<u8>>, private: bool) -> Result<String, String> {
    let s = session().ok_or("The torrent engine is still starting - try again in a moment.")?;
    let quarantine = book().lock().unwrap().quarantine.clone();
    let s = if private { private_session(quarantine.clone(), &chosen(app)).await? } else { s };
    let (add, id) = match (magnet, bytes) {
        (Some(m), _) => {
            let m = m.trim().to_string();
            if !good_magnet(&m) {
                return Err("That is not a magnet link Castle can read.".into());
            }
            let id = btih_of(&m).unwrap_or_default();
            (AddTorrent::from_url(m), id)
        }
        (None, Some(b)) => {
            // a .torrent file: its hash first (list only), so it gets its own folder
            let probe = s
                .add_torrent(AddTorrent::from_bytes(b.clone()), Some(AddTorrentOptions { list_only: true, ..Default::default() }))
                .await
                .map_err(|e| format!("That torrent file could not be read: {e}"))?;
            let id = match probe {
                AddTorrentResponse::ListOnly(r) => r.info_hash.as_string(),
                AddTorrentResponse::AlreadyManaged(_, h) | AddTorrentResponse::Added(_, h) => h.info_hash().as_string(),
            };
            (AddTorrent::from_bytes(b), id)
        }
        (None, None) => return Err("Paste a magnet link first.".into()),
    };
    // never the same torrent in both engines: they would write into one folder
    let Some(_adding) = Adding::begin(&id) else { return Ok(id) };
    if id.len() == 40 && handle_of(&id).is_some() {
        return Ok(id);
    }
    let folder = quarantine.join(if id.len() == 40 { id.clone() } else { format!("t{}", now_secs()) });
    let set = chosen(app);
    let opts = AddTorrentOptions { output_folder: Some(folder.display().to_string()), overwrite: true, paused: set.choose, peer_limit: set.peer_limit(), ..Default::default() };
    let resp = s.add_torrent(add, Some(opts)).await.map_err(|e| format!("The torrent could not start: {e}"))?;
    let h = resp.into_handle().ok_or("The torrent could not start.")?;
    let id = h.info_hash().as_string();
    let choosing = set.choose && files_of(&h).len() > 1;
    {
        let mut b = book().lock().unwrap();
        b.entries.retain(|e| e.id != id);
        b.entries.push(Entry { id: id.clone(), name: h.name().unwrap_or_default(), added: now_secs(), path: folder.display().to_string(), private, choosing, ..Entry::default() });
        save(&b);
    }
    if set.choose && !choosing {
        go_on(&s, &h).await?;
    }
    tell(app, &list_now());
    Ok(id)
}

/// A magnet a page handed over (its link clicked): added, and the panel turns to TORRENTS.
pub fn offer(app: &AppHandle, url: &str, private: bool) {
    let app = app.clone();
    let url = url.to_string();
    tauri::async_runtime::spawn(async move {
        match add(&app, Some(url), None, private).await {
            Ok(id) => offered(&app, &id),
            Err(why) => alert(&app, "The torrent did not start", &why),
        }
    });
}

/// A finished `.torrent` download handed over.
pub fn offer_file(app: &AppHandle, path: &Path, private: bool) {
    let Ok(bytes) = std::fs::read(path) else { return };
    if bytes.len() > 20 * 1024 * 1024 {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        match add(&app, None, Some(bytes), private).await {
            Ok(id) => offered(&app, &id),
            Err(why) => alert(&app, "The torrent did not start", &why),
        }
    });
}

// ---------------------------------------------------------------- the commands

#[tauri::command]
pub async fn torrent_add(app: AppHandle, magnet: Option<String>, file: Option<String>) -> Result<String, String> {
    let bytes = match file.as_deref().map(str::trim).filter(|f| !f.is_empty()) {
        Some(f) if f.to_ascii_lowercase().ends_with(".torrent") => Some(std::fs::read(f).map_err(|_| "That torrent file is not there any more.".to_string())?),
        Some(_) => return Err("Only a .torrent file can be added.".into()),
        None => None,
    };
    add(&app, magnet.filter(|m| !m.trim().is_empty()), bytes, false).await
}

/// Add a .torrent file: the system's own file picker, then the same road. None when nothing was chosen.
#[tauri::command]
pub async fn torrent_choose_file(app: AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let picker = app.clone();
    let picked = tauri::async_runtime::spawn_blocking(move || picker.dialog().file().set_title("Choose a .torrent file").add_filter("Torrent", &["torrent"]).blocking_pick_file().and_then(|p| p.into_path().ok()))
        .await
        .map_err(|_| "The file picker closed.".to_string())?;
    let Some(path) = picked else { return Ok(None) };
    let bytes = std::fs::read(&path).map_err(|_| "That torrent file could not be read.".to_string())?;
    if bytes.len() > 20 * 1024 * 1024 {
        return Err("That torrent file is too large to be one.".into());
    }
    add(&app, None, Some(bytes), false).await.map(Some)
}

#[tauri::command]
pub fn torrents_list() -> Vec<TItem> {
    list_now()
}

/// The panel's Limits.
#[tauri::command]
pub fn torrent_settings(app: AppHandle) -> TorrentSettings {
    chosen(&app)
}

/// Keeps the Limits. The speeds hold from now on (blocks already asked for still come); the connections from the next torrent added; those of older torrents, and
/// the way peers are found, from Castle's next start. The Settings page never overwrites them.
#[tauri::command]
pub fn torrent_settings_save(app: AppHandle, settings: TorrentSettings) -> Result<TorrentSettings, String> {
    let store = app.state::<crate::settings::SettingsStore>();
    let kept = settings.clean();
    store.update(|s| s.torrents = kept.clone()).map_err(|_| "The limits could not be saved.".to_string())?;
    for (engine, _) in sessions() {
        engine.ratelimits.set_download_bps(kept.limits().download_bps);
        engine.ratelimits.set_upload_bps(kept.limits().upload_bps);
    }
    Ok(kept)
}

#[tauri::command]
pub async fn torrent_pause(id: String) -> Result<(), String> {
    let (s, _, h) = handle_of(&id).ok_or("That torrent is not running.")?;
    s.pause(&h).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn torrent_resume(id: String) -> Result<(), String> {
    let (s, _, h) = handle_of(&id).ok_or("That torrent is not running.")?;
    with_entry(&id, |e| {
        e.line.clear();
        e.choosing = false;
    });
    s.unpause(&h).await.map_err(|e| e.to_string())
}

/// A paused torrent goes on, once the engine has looked at the files it has.
async fn go_on(s: &Arc<Session>, h: &Arc<ManagedTorrent>) -> Result<(), String> {
    looked(h).await?;
    if matches!(h.stats().state, TorrentStatsState::Paused) {
        s.unpause(h).await.map_err(|e| format!("The torrent could not start: {e}"))?;
    }
    Ok(())
}

async fn looked(h: &Arc<ManagedTorrent>) -> Result<(), String> {
    match tokio::time::timeout(Duration::from_secs(60), h.wait_until_initialized()).await {
        Ok(done) => done.map_err(|e| format!("The torrent could not start: {e}")),
        Err(_) => Err("The files already here are still being checked. Try again in a moment.".into()),
    }
}

/// The files of a torrent that still downloads.
#[tauri::command]
pub fn torrent_files(id: String) -> Result<Vec<TFile>, String> {
    let (_, _, h) = handle_of(&id).ok_or("That torrent is not running.")?;
    Ok(files_of(&h))
}

/// Downloads only these files of a torrent, from now on.
#[tauri::command]
pub async fn torrent_choose(id: String, files: Vec<usize>) -> Result<(), String> {
    let (s, _, h) = handle_of(&id).ok_or("That torrent is not running.")?;
    let all = files_of(&h);
    left_out(&all, &files)?;
    looked(&h).await?;
    // held while the choice changes: the torrent may have everything it wanted until now
    if !with_entry(&id, |e| e.verdict.is_empty().then(|| e.changing = true).is_some()).unwrap_or(false) {
        return Err("That torrent has already been downloaded.".into());
    }
    // everything: the padding between the files too
    let wanted = if files.len() >= all.len() { h.with_metadata(|m| (0..m.file_infos.len()).collect()).unwrap_or_default() } else { files.into_iter().collect() };
    let changed = s.update_only_files(&h, &wanted).await;
    with_entry(&id, |e| {
        e.changing = false;
        if changed.is_ok() {
            e.line.clear();
            e.choosing = false;
        }
    });
    changed.map_err(|e| format!("The files could not be chosen: {e}"))?;
    go_on(&s, &h).await
}

/// Remove a torrent: out of the session and the book; its files deleted unless he keeps them.
#[tauri::command]
pub async fn torrent_remove(app: AppHandle, id: String, keep_files: bool) -> Result<(), String> {
    if let Some((s, n, _)) = handle_of(&id) {
        s.delete(TorrentIdOrHash::Id(n), !keep_files).await.map_err(|e| e.to_string())?;
    } else if !keep_files {
        // a held or failed torrent already out of the session: its quarantine folder only, never a released one
        let entry = book().lock().unwrap().entries.iter().find(|e| e.id == id).cloned();
        if let Some(e) = entry.filter(|e| e.verdict != "clean") {
            let quarantine = book().lock().unwrap().quarantine.clone();
            let p = PathBuf::from(&e.path);
            if p.starts_with(&quarantine) && p != quarantine {
                let _ = std::fs::remove_dir_all(&p);
            }
        }
    }
    {
        let mut b = book().lock().unwrap();
        b.entries.retain(|e| e.id != id);
        save(&b);
    }
    tell(&app, &list_now());
    Ok(())
}

/// Open quarantine / Show in folder: the torrent's own folder, in Explorer or the Finder.
#[tauri::command]
pub fn torrent_open_folder(id: String) -> Result<(), String> {
    let path = book().lock().unwrap().entries.iter().find(|e| e.id == id).map(|e| e.path.clone()).ok_or("That torrent is not in the list.")?;
    let p = PathBuf::from(&path);
    let target = if p.exists() { p } else { book().lock().unwrap().quarantine.clone() };
    crate::downloads::open_file(&target).map_err(|_| "The folder could not be opened.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_check_cut_off_by_a_closed_castle_is_made_again() {
        let entry = |id: &str, verdict: &str| Entry { id: id.into(), verdict: verdict.into(), ..Entry::default() };
        let book = [entry("loading", ""), entry("cut", "checking"), entry("done", "clean"), entry("kept", "held"), entry("broken", "failed")];
        assert_eq!(cut_off(&book), ["cut"]);
    }

    #[test]
    fn a_move_finished_before_castle_closed_is_known() {
        let root = std::env::temp_dir().join(format!("castle-torrent-move-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (from, to) = (root.join("quarantine"), root.join("Film"));
        std::fs::create_dir_all(&from).unwrap();
        let entry = |moving_to: String| Entry { path: from.display().to_string(), moving_to, ..Entry::default() };
        let moving = entry(to.display().to_string());
        assert_eq!(moved_already(&moving), None, "not moved yet: it is checked again");
        std::fs::rename(&from, &to).unwrap();
        assert_eq!(moved_already(&moving), Some(to));
        assert_eq!(moved_already(&entry(String::new())), None, "no move was begun");
        let _ = std::fs::remove_dir_all(root);
    }

    const BBB: &str = "magnet:?xt=urn:btih:dd8255ecdc7ca55fb0bbf81323d87062db1f6d1c&dn=Big+Buck+Bunny&tr=udp%3A%2F%2Fexplodie.org%3A6969";

    #[test]
    fn a_magnet_link_is_read_strictly() {
        assert!(good_magnet(BBB));
        assert_eq!(btih_of(BBB).as_deref(), Some("dd8255ecdc7ca55fb0bbf81323d87062db1f6d1c"));
        assert!(good_magnet("magnet:?xt=urn:btih:MFRGGZDFMZTWQ2LKNNWG23TPOBYXE43U"), "a base32 hash");
        assert!(!good_magnet("magnet:?dn=no+hash"));
        assert!(!good_magnet("https://example.com/a.torrent"));
        assert!(!good_magnet(&format!("{BBB} rm")), "no spaces");
        assert!(!good_magnet(&format!("{BBB}&x={}", "a".repeat(4100))), "too long");
        assert!(!good_magnet("magnet:?xt=urn:btih:zz8255ecdc7ca55fb0bbf81323d87062db1f6d1c"), "not hex");
    }

    #[test]
    fn a_folder_name_is_safe_for_windows() {
        assert_eq!(folder_name("Big Buck Bunny"), "Big Buck Bunny");
        assert_eq!(folder_name("a/b:c*?"), "a_b_c__");
        assert_eq!(folder_name("  name.. "), "name");
        assert_eq!(folder_name("CON"), "torrent");
        assert_eq!(folder_name(""), "torrent");
        assert_eq!(folder_name(&"x".repeat(300)).len(), 120);
    }

    #[test]
    fn the_state_follows_the_guard_then_the_engine() {
        assert_eq!(state_of("", "initializing", 0), "metadata");
        assert_eq!(state_of("", "live", 0), "metadata");
        assert_eq!(state_of("", "live", 5_000), "running");
        assert_eq!(state_of("", "paused", 5_000), "paused");
        assert_eq!(state_of("", "error", 5_000), "failed");
        assert_eq!(state_of("checking", "live", 5_000), "checking");
        assert_eq!(state_of("held", "", 5_000), "held");
        assert_eq!(state_of("clean", "", 5_000), "clean");
    }

    #[test]
    fn the_disk_keeps_a_spare_gigabyte() {
        assert!(room_ok(5 * ROOM_SPARE, 2 * ROOM_SPARE));
        assert!(!room_ok(ROOM_SPARE, 100));
        assert!(room_ok(ROOM_SPARE + 100, 100));
    }

    #[test]
    fn a_released_folder_never_overwrites() {
        let base = Path::new("D:/Downloads/Castle Torrents");
        let taken = [base.join("Film"), base.join("Film (2)")];
        assert_eq!(free_folder(base, "Film", |p| taken.contains(&p.to_path_buf())), base.join("Film (3)"));
        assert_eq!(free_folder(base, "Other", |p| taken.contains(&p.to_path_buf())), base.join("Other"));
    }

    #[test]
    fn a_private_tabs_torrent_is_not_kept_for_the_next_start() {
        let mut file = b"d4:infod6:lengthi4e4:name5:a.txt12:piece lengthi16384e6:pieces20:".to_vec();
        file.extend_from_slice(&[7; 20]);
        file.extend_from_slice(b"ee");
        let files_of = |folder: &Path| std::fs::read_dir(folder).map(|d| d.flatten().map(|f| f.file_name()).collect::<Vec<_>>()).unwrap_or_default();
        tauri::async_runtime::block_on(async {
            let dir = std::env::temp_dir().join(format!("castle-private-torrent-{}", std::process::id()));
            let kept = dir.join("kept");
            assert!(private_options().dht.is_some_and(|d| d.persistence.is_none()));
            // no network in a test
            let private = SessionOptions { dht: None, ..private_options() };
            let normal = SessionOptions { dht: None, persistence: Some(SessionPersistenceConfig::Json { folder: Some(kept.clone()) }), fastresume: true, ..Default::default() };
            for (options, written) in [(private, false), (normal, true)] {
                let s = Session::new_with_opts(dir.join("files"), options).await.unwrap();
                let add = AddTorrentOptions { paused: true, overwrite: true, ..Default::default() };
                s.add_torrent(AddTorrent::from_bytes(file.clone()), Some(add)).await.unwrap().into_handle().unwrap();
                assert_eq!(!files_of(&kept).is_empty(), written);
                s.stop().await;
            }
            let _ = std::fs::remove_dir_all(&dir);
        });
    }

    #[test]
    fn the_limits_reach_the_engine_and_stay_inside_what_works() {
        let old: TorrentSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(old, TorrentSettings { down_kb: 0, up_kb: 0, peers: 0, dht: true, choose: false }, "a settings file from before has no limits");
        let as_before = old.within(private_options());
        assert_eq!((as_before.ratelimits, as_before.peer_limit, as_before.dht.is_some()), (LimitsConfig::default(), Some(128), true));
        let odd = TorrentSettings { down_kb: 1, up_kb: u32::MAX, peers: 2, dht: false, choose: true }.clean();
        assert_eq!(odd, TorrentSettings { down_kb: 50, up_kb: 1024 * 1024, peers: 20, dht: false, choose: true });
        tauri::async_runtime::block_on(async {
            let dir = std::env::temp_dir().join(format!("castle-torrent-limits-{}", std::process::id()));
            // no network in a test: the DHT is off by the member's own choice
            let s = Session::new_with_opts(dir.clone(), odd.within(private_options())).await.unwrap();
            assert!(s.get_dht().is_none());
            assert_eq!(s.ratelimits.get_config(), odd.limits());
            assert_eq!((s.ratelimits.get_download_bps().map(|b| b.get()), s.peer_limit), (Some(50 * 1024), Some(20)));
            s.stop().await;
            let _ = std::fs::remove_dir_all(&dir);
        });
    }

    #[test]
    fn a_name_from_a_torrent_stays_in_its_folder() {
        let bad = |name: &str, windows| refusal([std::borrow::Cow::from(name)], windows).is_some();
        for name in ["Film.mkv", "Season 1", ".pad", "a..b", "...and more", "Console.txt", "COM10", "Комедия.mkv", "映画"] {
            assert!(!bad(name, true) && !bad(name, false), "{name}");
        }
        for name in ["", ".", "..", "/", "/etc", "\\evil.txt", "a/b", "..\\up", "C:\\evil.txt", "\\\\server\\share", "a\0b"] {
            assert!(bad(name, true) && bad(name, false), "{name:?}");
        }
        for name in ["C:evil.txt", "c:", "film.mkv:hidden", "film.mkv::$DATA", "Part 1: Intro", "CON", "nul", "NUL.txt", "com1.tar.gz", "LPT9", "COM\u{b9}", "aux .txt", "CONOUT$", "end.", "end ", "a\nb", "Icon\r"] {
            assert!(bad(name, true), "{name:?}");
            assert!(!bad(name, false), "an ordinary name on a Mac: {name:?}");
        }
        let why = refusal(["ok".into(), "C:evil\n.txt".into()], true).unwrap();
        assert!(why.contains("\"C:evil .txt\"") && !why.contains('\n'), "{why}");
    }

    /// A .torrent written by hand: one small file for each path, each path a list of names.
    fn a_torrent(name: &str, files: &[&[&str]]) -> Vec<u8> {
        let text = |t: &str| format!("{}:{t}", t.len());
        let list: String = files.iter().map(|path| format!("d6:lengthi4e4:pathl{}ee", path.iter().map(|p| text(p)).collect::<String>())).collect();
        let mut out = format!("d4:infod5:filesl{list}e4:name{}12:piece lengthi16384e6:pieces20:", text(name)).into_bytes();
        out.extend_from_slice(&[7; 20]);
        out.extend_from_slice(b"ee");
        out
    }

    /// Everything under a folder, by name.
    fn all_under(folder: &Path) -> Vec<PathBuf> {
        std::fs::read_dir(folder).into_iter().flatten().flatten().flat_map(|f| if f.path().is_dir() { [vec![f.path()], all_under(&f.path())].concat() } else { vec![f.path()] }).collect()
    }

    #[test]
    fn a_torrent_that_names_a_file_elsewhere_is_refused_with_nothing_written() {
        tauri::async_runtime::block_on(async {
            let dir = std::env::temp_dir().join(format!("castle-torrent-names-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            // no network in a test
            let off = TorrentSettings { dht: false, ..Default::default() };
            let s = Session::new_with_opts(dir.clone(), SessionOptions { disable_local_service_discovery: true, ..off.within(private_options()) }).await.unwrap();
            let folder = dir.join("q");
            let add = |bytes: Vec<u8>| {
                let opts = AddTorrentOptions { output_folder: Some(folder.display().to_string()), overwrite: true, paused: true, ..Default::default() };
                s.add_torrent(AddTorrent::from_bytes(bytes), Some(opts))
            };
            let mut bad = vec![a_torrent("Film", &[&["fine.txt"], &["sub", ".", "x.txt"]])];
            let elsewhere = format!("castle-escaped-{}.txt", std::process::id());
            if cfg!(windows) {
                let drive = std::env::current_dir().unwrap().display().to_string().chars().next().unwrap();
                let named = format!("{drive}:{elsewhere}");
                bad.push(a_torrent("Film", &[&["fine.txt"], &[&named]]));
                bad.push(a_torrent("Film", &[&["fine.txt"], &["sub", &named]]));
                bad.push(a_torrent("Film", &[&["fine.txt"], &["NUL.txt"]]));
            }
            for torrent in bad {
                let why = add(torrent).await.err().expect("refused").to_string();
                assert!(why.contains("not safe on this computer"), "{why}");
                assert_eq!(all_under(&dir), Vec::<PathBuf>::new(), "nothing was written");
                assert_eq!(s.with_torrents(|it| it.count()), 0);
            }
            assert!(!Path::new(&elsewhere).exists());
            let h = add(a_torrent("Film: Part 2", &[&["fine.txt"], &["sub", "x.txt"]])).await.unwrap().into_handle().unwrap();
            looked(&h).await.unwrap();
            assert!(folder.join("fine.txt").exists() && folder.join("sub/x.txt").exists(), "an ordinary torrent is as before");
            drop(h);
            s.stop().await;
            let _ = std::fs::remove_dir_all(&dir);
        });
    }

    #[test]
    fn a_torrent_kept_by_an_older_castle_is_looked_at_too() {
        tauri::async_runtime::block_on(async {
            let dir = std::env::temp_dir().join(format!("castle-torrent-older-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            let kept = || SessionOptions { dht: None, disable_local_service_discovery: true, persistence: Some(SessionPersistenceConfig::Json { folder: Some(dir.join("kept")) }), fastresume: true, ..Default::default() };
            let add = |s: Arc<Session>, bytes: Vec<u8>, folder: &str| {
                let opts = AddTorrentOptions { output_folder: Some(dir.join(folder).display().to_string()), overwrite: true, paused: true, ..Default::default() };
                async move { s.add_torrent(AddTorrent::from_bytes(bytes), Some(opts)).await.unwrap().into_handle().unwrap().info_hash().as_string() }
            };
            // the engine as it was, without the look at the names
            let s = Session::new_with_opts(dir.join("files"), kept()).await.unwrap();
            add(s.clone(), a_torrent("Old", &[&["a.txt"], &["sub", ".", "x.txt"]]), "bad").await;
            let good = add(s.clone(), a_torrent("Good", &[&["a.txt"], &["b.txt"]]), "good").await;
            s.stop().await;
            drop(s);
            std::fs::remove_dir_all(dir.join("bad")).unwrap();
            // the engine of today carries on the good one only, and still keeps its list
            let s = Session::new_with_opts(dir.join("files"), TorrentSettings::default().within(kept())).await.unwrap();
            let here: Vec<String> = s.with_torrents(|it| it.map(|(_, h)| h.info_hash().as_string()).collect());
            assert_eq!(here, [good]);
            assert!(!dir.join("bad").exists());
            add(s.clone(), a_torrent("New", &[&["c.txt"], &["d.txt"]]), "new").await;
            s.stop().await;
            let _ = std::fs::remove_dir_all(&dir);
        });
    }

    fn a_file(index: usize, path: &str) -> TFile {
        TFile { index, path: path.into(), size: 1, wanted: true }
    }

    #[test]
    fn the_files_left_out_are_named_and_never_a_wanted_one() {
        let files = [a_file(0, "film.mkv"), a_file(2, "extra/Info.txt"), a_file(3, "extra/info.TXT"), a_file(4, "extra/ad.exe")];
        assert_eq!(left_out(&files, &[0, 2, 3, 4]).unwrap(), Vec::<String>::new());
        assert_eq!(left_out(&files, &[0]).unwrap(), ["extra/Info.txt", "extra/info.TXT", "extra/ad.exe"]);
        assert_eq!(left_out(&files, &[2]).unwrap(), ["film.mkv", "extra/ad.exe"], "one file on Windows' disk");
        for same in ["Film.mkv.", "film.mkv ", "film.mkv::$DATA"] {
            assert_eq!(left_out(&[a_file(0, "film.mkv"), a_file(1, same)], &[0]).unwrap(), Vec::<String>::new(), "{same}");
        }
        assert!(left_out(&files, &[]).is_err());
        assert!(left_out(&files, &[0, 1]).is_err(), "1 is padding, not a file");
    }

    #[test]
    fn only_the_files_left_out_are_cleared_and_only_inside_the_folder() {
        let dir = std::env::temp_dir().join(format!("castle-left-out-{}", std::process::id()));
        let folder = dir.join("q");
        std::fs::create_dir_all(folder.join("a/b")).unwrap();
        std::fs::create_dir_all(folder.join("c")).unwrap();
        for f in ["q/film.mkv", "q/a/b/ad.exe", "q/c/keep.txt", "q/c/drop.txt", "outside.txt"] {
            std::fs::write(dir.join(f), "x").unwrap();
        }
        let outside = dir.join("outside.txt").display().to_string();
        assert!(clear_left_out(&folder, &["a/b/ad.exe".into(), "c/drop.txt".into(), "../outside.txt".into(), outside, String::new(), "gone.txt".into()]));
        assert!(!folder.join("a").exists(), "a folder left empty goes too");
        assert!(folder.join("film.mkv").exists() && folder.join("c/keep.txt").exists() && !folder.join("c/drop.txt").exists());
        assert!(dir.join("outside.txt").exists());
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(folder.join("film.mkv")).unwrap();
            assert!(!clear_left_out(&folder, &["film.mkv".into()]), "another program holds it: said, not passed over");
            drop(held);
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_torrent_is_done_when_its_chosen_files_are() {
        tauri::async_runtime::block_on(async {
            let dir = std::env::temp_dir().join(format!("castle-chosen-{}", std::process::id()));
            let (from, to) = (dir.join("from"), dir.join("to"));
            std::fs::create_dir_all(from.join("sub")).unwrap();
            std::fs::create_dir_all(&to).unwrap();
            std::fs::write(from.join("wanted.bin"), vec![7u8; 32768]).unwrap();
            std::fs::write(from.join("sub/other.bin"), vec![9u8; 49152]).unwrap();
            let made = librqbit::create_torrent(&from, librqbit::CreateTorrentOptions { piece_length: Some(16384), ..Default::default() }, &librqbit::spawn_utils::BlockingSpawner::new(1)).await.unwrap();
            // the wanted file is here already, the other is not
            std::fs::copy(from.join("wanted.bin"), to.join("wanted.bin")).unwrap();
            let s = Session::new_with_opts(dir.clone(), SessionOptions { dht: None, disable_local_service_discovery: true, ..private_options() }).await.unwrap();
            let add = AddTorrentOptions { output_folder: Some(to.display().to_string()), overwrite: true, paused: true, ..Default::default() };
            let h = s.add_torrent(AddTorrent::from_bytes(made.as_bytes().unwrap()), Some(add)).await.unwrap().into_handle().unwrap();
            looked(&h).await.unwrap();
            let files = files_of(&h);
            assert_eq!((files.len(), h.stats().finished, h.stats().total_bytes), (2, false, 81920));
            assert!(to.join("sub/other.bin").exists(), "the engine makes every file at the start");
            let wanted = files.iter().find(|f| f.path == "wanted.bin").unwrap().index;
            s.update_only_files(&h, &[wanted].into()).await.unwrap();
            assert_eq!((h.stats().finished, h.stats().total_bytes), (true, 32768));
            assert_eq!(files_of(&h).iter().filter(|f| f.wanted).map(|f| f.path.as_str()).collect::<Vec<_>>(), ["wanted.bin"]);
            s.delete(TorrentIdOrHash::Id(h.id()), false).await.unwrap();
            drop(h);
            assert!(clear_left_out(&to, &left_out(&files, &[wanted]).unwrap()));
            assert!(to.join("wanted.bin").exists() && !to.join("sub").exists());
            s.stop().await;
            let _ = std::fs::remove_dir_all(&dir);
        });
    }

    #[test]
    fn a_torrent_is_added_once_at_a_time() {
        let first = Adding::begin("one").unwrap();
        assert!(Adding::begin("one").is_none() && Adding::begin("other").is_some());
        drop(first);
        assert!(Adding::begin("one").is_some(), "an add that ended, well or not, lets the next one in");
    }

    /// Run by hand once: `cargo test torrents::tests::big_buck_bunny_downloads -- --ignored --nocapture`.
    /// Big Buck Bunny is the Blender Foundation's open film (Creative Commons).
    #[test]
    #[ignore]
    fn big_buck_bunny_downloads() {
        tauri::async_runtime::block_on(async {
            let dir = std::env::temp_dir().join(format!("castle-torrent-test-{}", now_secs()));
            std::fs::create_dir_all(&dir).unwrap();
            let s = Session::new_with_opts(dir.clone(), SessionOptions { persistence: None, dht: Some(dht_in(&dir)), ..Default::default() }).await.unwrap();
            let h = s.add_torrent(AddTorrent::from_url(BBB), None).await.unwrap().into_handle().unwrap();
            for _ in 0..120 {
                let st = h.stats();
                eprintln!("{} / {} bytes, finished {}", st.progress_bytes, st.total_bytes, st.finished);
                if st.progress_bytes > 0 {
                    s.pause(&h).await.unwrap();
                    assert!(matches!(h.stats().state, TorrentStatsState::Paused));
                    s.unpause(&h).await.unwrap();
                    break;
                }
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            assert!(h.stats().total_bytes > 0, "the file list arrived");
        });
    }
}
