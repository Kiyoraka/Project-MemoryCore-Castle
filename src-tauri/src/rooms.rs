//! Rooms the member removed in Settings. A removed room has no tab, its commands answer that it is
//! not there, and what Castle ran for it stops (the story session ends, the world windows close).
//! The member's things in it stay: adding it back finds them as they were.
//!
//! ```text
//!  HOUSE      home, launcher (APPS), widgets, settings      never removed
//!  removable  every other room in settings::ROOMS, and the BROWSER / ARTIFACTS window tiles
//!  LEANS      (room, other, Need | Use)   a room that NEEDS another goes with it; one that USES it stays
//! ```
//!
//! Packs lean the same way: a pack whose manifest needs a technology (a room id) is a Need on it,
//! one that lists it under `uses` is a Use - the words the packs' own Remove already speaks.

use crate::session::StoryHost;
use crate::settings::{self, SettingsStore};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use tauri::{AppHandle, Manager, State};

/// The core of Castle: never removed.
pub const HOUSE: [&str; 4] = ["home", "launcher", "widgets", "settings"];

/// How one room leans on another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Lean {
    /// cannot work without it: removed together with it
    Need,
    /// works better with it: keeps working, with less
    Use,
}

/// Castle's own rooms that lean on one another. No built-in room needs another today; a new Need is
/// written here and nowhere else.
pub const LEANS: [(&str, &str, Lean); 4] = [
    ("calendar", "diary", Lean::Use),
    ("calendar", "projects", Lean::Use),
    ("calendar", "automations", Lean::Use),
    ("automations", "messaging", Lean::Use),
];

/// Every room the member may remove: Castle's rooms that are not the house, and the window tiles.
pub fn removable() -> Vec<&'static str> {
    settings::ROOMS.iter().chain(settings::WINDOW_TILES.iter()).copied().filter(|r| !HOUSE.contains(r)).collect()
}

/// Whether the member may remove this room.
pub fn is_removable(room: &str) -> bool {
    removable().contains(&room)
}

/// One lean, owned: `who` leans on `on`. `who` is a room id or a pack id (`pack` says which).
#[derive(Debug, Clone, PartialEq)]
pub struct LeanRow {
    pub who: String,
    pub pack: bool,
    pub label: String,
    pub on: String,
    pub lean: Lean,
}

/// Castle's own leans as rows.
pub fn builtin_leans() -> Vec<LeanRow> {
    LEANS.iter().map(|(who, on, lean)| LeanRow { who: who.to_string(), pack: false, label: who.to_uppercase(), on: on.to_string(), lean: *lean }).collect()
}

/// The installed packs' leans on rooms (or on other packs) as rows.
pub fn pack_leans(packs: &[crate::packs::PackInfo]) -> Vec<LeanRow> {
    packs
        .iter()
        .flat_map(|p| {
            let needs: Vec<String> = p.needs.iter().filter_map(|n| n.technology.clone()).collect();
            leans_of_pack(&p.id, &p.name, &needs, &p.uses, p.holds_data)
        })
        .collect()
}

/// One pack's leans. A pack that holds the member's records never goes as a side effect: it stays,
/// and only stops opening until the room it needs is back.
pub fn leans_of_pack(id: &str, name: &str, needs: &[String], uses: &[String], holds_data: bool) -> Vec<LeanRow> {
    let need = if holds_data { Lean::Use } else { Lean::Need };
    let row = |on: &String, lean| LeanRow { who: id.to_string(), pack: true, label: name.to_string(), on: on.clone(), lean };
    needs.iter().map(|on| row(on, need)).chain(uses.iter().map(|on| row(on, Lean::Use))).collect()
}

/// A room or pack that a removal or an addition touches, and the one it leans on.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Touched {
    pub id: String,
    pub pack: bool,
    pub label: String,
    /// the room (or pack) it leans on, which is why it is listed
    pub because: String,
}

/// What one removal or addition does, walked all the way down, for the member to confirm.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Effect {
    pub room: String,
    /// removal: the rooms and packs that need it (and whatever needs those) and go too;
    /// addition: the rooms it needs that come back with it
    pub goes: Vec<Touched>,
    /// removal only: the rooms and packs that use something that goes and keep working, with less
    pub uses: Vec<Touched>,
    /// removal only: each removed room's own download and its size in bytes
    pub downloads: Vec<Download>,
}

/// A room's own download, deleted when the room is removed.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Download {
    pub room: String,
    pub what: String,
    pub bytes: u64,
}

/// Every room that goes when `room` is removed: the walk over the Need rows, loops ended.
/// `installed` says whether a room or pack is there now; a house room is never taken.
pub fn removal(room: &str, leans: &[LeanRow], installed: &dyn Fn(&str) -> bool) -> Effect {
    let mut gone: BTreeSet<String> = BTreeSet::from([room.to_string()]);
    let mut queue = vec![room.to_string()];
    let mut goes = Vec::new();
    while let Some(next) = queue.pop() {
        for l in leans.iter().filter(|l| l.lean == Lean::Need && l.on == next) {
            if gone.contains(&l.who) || HOUSE.contains(&l.who.as_str()) || !installed(&l.who) {
                continue;
            }
            gone.insert(l.who.clone());
            queue.push(l.who.clone());
            goes.push(Touched { id: l.who.clone(), pack: l.pack, label: l.label.clone(), because: next.clone() });
        }
    }
    let mut uses: Vec<Touched> = Vec::new();
    for l in leans.iter().filter(|l| l.lean == Lean::Use && gone.contains(&l.on)) {
        if gone.contains(&l.who) || !installed(&l.who) || uses.iter().any(|u| u.id == l.who && u.because == l.on) {
            continue;
        }
        uses.push(Touched { id: l.who.clone(), pack: l.pack, label: l.label.clone(), because: l.on.clone() });
    }
    Effect { room: room.to_string(), goes, uses, downloads: Vec::new() }
}

/// Every room that comes back with `room`: the rooms it needs that are not there, and theirs.
pub fn addition(room: &str, leans: &[LeanRow], installed: &dyn Fn(&str) -> bool) -> Effect {
    let mut back: BTreeSet<String> = BTreeSet::from([room.to_string()]);
    let mut queue = vec![room.to_string()];
    let mut goes = Vec::new();
    while let Some(next) = queue.pop() {
        for l in leans.iter().filter(|l| l.lean == Lean::Need && l.who == next) {
            if back.contains(&l.on) || installed(&l.on) || !is_removable(&l.on) {
                continue;
            }
            back.insert(l.on.clone());
            queue.push(l.on.clone());
            goes.push(Touched { id: l.on.clone(), pack: false, label: l.on.to_uppercase(), because: next.clone() });
        }
    }
    Effect { room: room.to_string(), goes, ..Effect::default() }
}

/// Ok when the room is on; else a plain line for the page.
pub fn need(store: &SettingsStore, room: &str) -> Result<(), String> {
    if store.get().room_on(room) {
        Ok(())
    } else {
        Err(off_line(room))
    }
}

pub fn off_line(room: &str) -> String {
    format!("The {} room is turned off in Settings.", room.to_uppercase())
}

/// Stops what runs for a room just removed (and brings back what a room just added needs at once).
fn pause_changed(app: &AppHandle, before: &settings::Settings, next: &settings::Settings) {
    let app = app.clone();
    // a removed room's own window closes with it
    crate::room_window::close_removed(&app, before, next);
    let story = (before.room_on("story"), next.room_on("story"));
    let world = (before.room_on("world"), next.room_on("world"));
    let worldsmith = (before.room_on(crate::worldsmith::ROOM), next.room_on(crate::worldsmith::ROOM));
    let scriptorium = (before.room_on(crate::scriptorium_host::ROOM), next.room_on(crate::scriptorium_host::ROOM));
    let music = (before.room_on(crate::music_studio::ROOM), next.room_on(crate::music_studio::ROOM));
    if worldsmith == (true, false) {
        // the game let go, every frozen value stopped, the helper ended
        crate::worldsmith::pipe::stop(&app);
        app.state::<crate::session::WorldsmithHost>().0.kill();
    }
    if scriptorium == (true, false) {
        // the companion's session ends and the door's inbox stops being read
        crate::scriptorium_host::stop(&app);
    }
    if music == (true, false) {
        // the companion's session ends; the follower answers the door that the room is off
        app.state::<crate::session::MusicHost>().0.kill();
    }
    if story == (true, false) {
        app.state::<StoryHost>().0.kill();
    }
    match world {
        (true, false) => crate::world::close_all(&app),
        (false, true) => crate::world::restore(&app),
        _ => {}
    }
}

// ---------- the choice as rows (036_castle_rooms) ----------

pub const INSTALLED: &str = "installed";
pub const REMOVED: &str = "removed";

/// The member's choices as the table holds them (room -> installed). Empty when nothing is stored yet.
pub fn load(conn: &mut impl mysql::prelude::Queryable) -> Result<BTreeMap<String, bool>, String> {
    let rows: Vec<(String, String)> = conn.query("SELECT room, state FROM castle_rooms").map_err(|_| "The rooms could not be read from the memory database.".to_string())?;
    Ok(rows.into_iter().filter(|(room, _)| is_removable(room)).map(|(room, state)| (room, state != REMOVED)).collect())
}

/// Writes each choice as a row, all in one go (a removal and what goes with it never land halfway).
pub fn save(conn: &mut mysql::Conn, choices: &BTreeMap<String, bool>) -> Result<(), String> {
    use mysql::prelude::Queryable;
    let mut tx = conn.start_transaction(mysql::TxOpts::default()).map_err(|_| "The rooms could not be saved.".to_string())?;
    for (room, installed) in choices.iter().filter(|(room, _)| is_removable(room)) {
        tx.exec_drop(
            "INSERT INTO castle_rooms (room, state) VALUES (?, ?) ON DUPLICATE KEY UPDATE state = VALUES(state)",
            (room, if *installed { INSTALLED } else { REMOVED }),
        )
        .map_err(|_| "The rooms could not be saved.".to_string())?;
    }
    tx.commit().map_err(|_| "The rooms could not be saved.".to_string())
}

/// What the rooms become at launch: the table wins when it holds choices; an empty table is filled
/// once from the member's switches (a room they had off was already not there for them, so it is
/// removed). Returns the rooms to use and whether the table must be written.
pub fn settled(stored: &BTreeMap<String, bool>, switches: &BTreeMap<String, bool>) -> (BTreeMap<String, bool>, bool) {
    if stored.is_empty() {
        return (switches.clone(), true);
    }
    let mut rooms = switches.clone();
    for (room, installed) in stored {
        rooms.insert(room.clone(), *installed);
    }
    // a room this Castle has that the table never heard of (new in this version) is written too
    let missing = rooms.keys().any(|r| is_removable(r) && !stored.contains_key(r));
    (rooms, missing)
}

/// One change of the rooms at a time, from the reading to the settings copy: the rows are written first, and no other save
/// has to wait for the database meanwhile.
static CHANGING: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// At launch, once the memory database answers: the table and the settings copy made the same,
/// and whatever runs for a room the table says is removed is stopped.
pub fn settle(app: &AppHandle, conn: &mut mysql::Conn) -> Result<(), String> {
    let _one = CHANGING.lock().unwrap_or_else(|e| e.into_inner());
    let store = app.state::<SettingsStore>();
    let before = store.get();
    let stored = load(conn)?;
    let (rooms, write) = settled(&stored, &before.rooms);
    if write {
        save(conn, &rooms)?;
    }
    if rooms != before.rooms {
        let next = keep(&store, rooms)?;
        pause_changed(app, &before, &next);
    }
    Ok(())
}

/// The settings copy of the rooms; the settings after it.
fn keep(store: &SettingsStore, rooms: BTreeMap<String, bool>) -> Result<settings::Settings, String> {
    store
        .update(|s| {
            s.rooms = rooms;
            *s = std::mem::take(s).normalized();
            s.clone()
        })
        .map_err(|_| "The rooms could not be saved.".to_string())
}

/// Every lean Castle knows now: its own rooms' and the installed packs'.
fn all_leans(app: &AppHandle) -> (Vec<LeanRow>, BTreeSet<String>) {
    let packs = crate::packs::base_of(app).map(|base| crate::packs::list(&base, crate::packs::CASTLE_VERSION)).unwrap_or_default();
    let ids = packs.iter().map(|p| p.id.clone()).collect();
    let mut leans = builtin_leans();
    leans.extend(pack_leans(&packs));
    (leans, ids)
}

/// A room's own downloads: what each is and where it lives. Deleted when the room is removed; the
/// room downloads them again when it is added back and asks for them.
pub fn downloads_of(room: &str) -> Vec<(&'static str, std::path::PathBuf)> {
    match room {
        "worldsmith" => vec![("WORLDSMITH's helper", crate::worldsmith::helper::home())],
        // Echo's model and ONNX Runtime belong to the diary they read
        "diary" => vec![("Recall by meaning's model", crate::meaning::home())],
        _ => Vec::new(),
    }
}

/// Bytes on disk under a folder (or one file).
fn bytes_under(path: &std::path::Path) -> u64 {
    match std::fs::metadata(path) {
        Ok(m) if m.is_file() => m.len(),
        Ok(_) => std::fs::read_dir(path).map(|e| e.flatten().map(|e| bytes_under(&e.path())).sum()).unwrap_or(0),
        Err(_) => 0,
    }
}

/// The downloads every room that goes takes with it: only those that are on disk.
fn with_downloads(mut effect: Effect) -> Effect {
    let rooms: Vec<String> = std::iter::once(effect.room.clone()).chain(effect.goes.iter().filter(|t| !t.pack).map(|t| t.id.clone())).collect();
    effect.downloads = rooms
        .iter()
        .flat_map(|room| downloads_of(room).into_iter().map(move |(what, path)| (room.clone(), what, path)))
        .filter(|(_, _, path)| path.exists())
        .map(|(room, what, path)| Download { room, what: what.to_string(), bytes: bytes_under(&path) })
        .collect();
    effect
}

/// What removing a room would do, for the popup: every room and pack that goes with it, those that
/// keep working with less, and the downloads deleted.
#[tauri::command]
pub async fn room_removal(app: AppHandle, room: String, store: State<'_, SettingsStore>) -> Result<Effect, String> {
    if !is_removable(&room) {
        return Err(format!("{} is part of Castle and always stays.", room.to_uppercase()));
    }
    let settings = store.get();
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (leans, packs) = all_leans(&app2);
        with_downloads(removal(&room, &leans, &|id| packs.contains(id) || settings.room_on(id)))
    })
    .await
    .map_err(|_| "The rooms could not be read.".to_string())
}

/// The answer to one Remove or Add back: `done` when it happened; otherwise the list changed since
/// the member saw it, and `effect` is the new one to show.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetOutcome {
    pub done: bool,
    pub effect: Effect,
    pub rooms: BTreeMap<String, bool>,
}

/// Whether the member confirmed exactly what the effect does (the ids of everything that goes).
pub fn confirmed_matches(effect: &Effect, confirmed: &[String]) -> bool {
    let mut want: Vec<&str> = effect.goes.iter().map(|t| t.id.as_str()).collect();
    let mut got: Vec<&str> = confirmed.iter().map(String::as_str).collect();
    want.sort_unstable();
    got.sort_unstable();
    want == got
}

/// The rooms after one confirmed change: the room and every room that goes (or comes back) with it.
pub fn rooms_after(rooms: &BTreeMap<String, bool>, effect: &Effect, installed: bool) -> BTreeMap<String, bool> {
    let mut next = rooms.clone();
    next.insert(effect.room.clone(), installed);
    for t in effect.goes.iter().filter(|t| !t.pack) {
        next.insert(t.id.clone(), installed);
    }
    next
}

/// Removes a room (and what needs it) or adds it back (and what it needs), once the member confirmed
/// exactly that list in the popup. The house is refused; a list that changed meanwhile is handed
/// back and nothing happens. The rows are written first, then the settings copy, then what ran for
/// each removed room stops, the packs that needed it go (their data kept) and its downloads are
/// deleted. The member's own things in a room are never touched.
#[tauri::command]
pub async fn rooms_set(app: AppHandle, room: String, installed: bool, confirmed: Vec<String>, store: State<'_, SettingsStore>) -> Result<SetOutcome, String> {
    if !is_removable(&room) {
        return Err(format!("{} is part of Castle and always stays.", room.to_uppercase()));
    }
    let before = store.get();
    let app2 = app.clone();
    let snapshot = before.clone();
    let room2 = room.clone();
    let effect = tauri::async_runtime::spawn_blocking(move || {
        let (leans, packs) = all_leans(&app2);
        let on = |id: &str| packs.contains(id) || snapshot.room_on(id);
        if installed { addition(&room2, &leans, &on) } else { with_downloads(removal(&room2, &leans, &on)) }
    })
    .await
    .map_err(|_| "The rooms could not be read.".to_string())?;
    if !confirmed_matches(&effect, &confirmed) {
        return Ok(SetOutcome { done: false, effect, rooms: before.rooms.clone() });
    }
    let (before, next) = {
        let _one = CHANGING.lock().unwrap_or_else(|e| e.into_inner());
        let before = store.get();
        let mut next = before.clone();
        next.rooms = rooms_after(&before.rooms, &effect, installed);
        let next = next.normalized();
        if let Some(mut conn) = next.memory_folder.as_deref().and_then(|f| crate::store::source(std::path::Path::new(f))) {
            save(&mut conn, &next.rooms)?;
        }
        let next = keep(&store, next.rooms)?;
        (before, next)
    };
    pause_changed(&app, &before, &next);
    if !installed {
        if let Ok(base) = crate::packs::base_of(&app) {
            for pack in effect.goes.iter().filter(|t| t.pack) {
                let _ = crate::packs::remove_with_room(&base, &pack.id);
            }
        }
        for (_, _, path) in std::iter::once(effect.room.clone())
            .chain(effect.goes.iter().filter(|t| !t.pack).map(|t| t.id.clone()))
            .flat_map(|r| downloads_of(&r).into_iter().map(move |(w, p)| (r.clone(), w, p)))
        {
            if path == crate::meaning::home() {
                crate::meaning::unload();
            }
            let _ = if path.is_dir() { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) };
        }
    }
    Ok(SetOutcome { done: true, effect, rooms: next.rooms })
}

/// What adding a room back would do: the rooms it needs that come back with it.
#[tauri::command]
pub async fn room_addition(app: AppHandle, room: String, store: State<'_, SettingsStore>) -> Result<Effect, String> {
    if !is_removable(&room) {
        return Err(format!("{} is part of Castle and always stays.", room.to_uppercase()));
    }
    let settings = store.get();
    let app2 = app.clone();
    let (leans, packs) = tauri::async_runtime::spawn_blocking(move || all_leans(&app2)).await.map_err(|_| "The rooms could not be read.".to_string())?;
    Ok(addition(&room, &leans, &|id| packs.contains(id) || settings.room_on(id)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(who: &str, on: &str, lean: Lean) -> LeanRow {
        LeanRow { who: who.into(), pack: false, label: who.to_uppercase(), on: on.into(), lean }
    }
    fn ids(t: &[Touched]) -> Vec<&str> {
        t.iter().map(|t| t.id.as_str()).collect()
    }

    #[test]
    fn every_room_is_either_the_house_or_removable() {
        let removable = removable();
        for room in settings::ROOMS.iter().chain(settings::WINDOW_TILES.iter()) {
            assert!(HOUSE.contains(room) != removable.contains(room), "{room}: decide whether it is the house or removable");
        }
        for room in HOUSE {
            assert!(!is_removable(room), "{room} always stays");
        }
        assert!(is_removable("browser") && is_removable("artifacts") && is_removable("dev") && is_removable("projects"));
    }

    #[test]
    fn castle_leans_name_real_rooms_and_need_nothing_today() {
        for (who, on, lean) in LEANS {
            assert!(is_removable(who) && is_removable(on), "{who} -> {on}");
            assert_eq!(lean, Lean::Use, "no built-in room needs another today");
        }
    }

    #[test]
    fn a_need_chain_goes_all_the_way_and_a_loop_ends() {
        let leans = vec![row("b", "a", Lean::Need), row("c", "b", Lean::Need), row("a", "c", Lean::Need), row("d", "c", Lean::Use)];
        let e = removal("a", &leans, &|_| true);
        assert_eq!(ids(&e.goes), vec!["b", "c"]);
        assert_eq!(ids(&e.uses), vec!["d"]);
        assert_eq!(e.uses[0].because, "c");
    }

    #[test]
    fn a_room_only_used_stays_and_one_not_installed_is_not_listed() {
        let leans = builtin_leans();
        let e = removal("diary", &leans, &|_| true);
        assert!(e.goes.is_empty());
        assert_eq!(ids(&e.uses), vec!["calendar"]);
        let e = removal("diary", &leans, &|id| id != "calendar");
        assert!(e.uses.is_empty());
    }

    #[test]
    fn the_house_is_never_taken_by_a_need() {
        let leans = vec![row("home", "diary", Lean::Need), row("x", "diary", Lean::Need)];
        assert_eq!(ids(&removal("diary", &leans, &|_| true).goes), vec!["x"]);
    }

    #[test]
    fn a_pack_that_needs_a_room_goes_with_it() {
        let rows = vec![LeanRow { who: "habits".into(), pack: true, label: "Habit Tracker".into(), on: "calendar".into(), lean: Lean::Need }];
        let e = removal("calendar", &rows, &|_| true);
        assert_eq!(e.goes, vec![Touched { id: "habits".into(), pack: true, label: "Habit Tracker".into(), because: "calendar".into() }]);
    }

    #[test]
    fn adding_back_brings_what_it_needs() {
        let leans = vec![row("calendar", "diary", Lean::Need), row("diary", "projects", Lean::Need)];
        let e = addition("calendar", &leans, &|id| id == "projects");
        assert_eq!(ids(&e.goes), vec!["diary"]);
        let e = addition("calendar", &leans, &|_| false);
        assert_eq!(ids(&e.goes), vec!["diary", "projects"]);
    }

    fn map(pairs: &[(&str, bool)]) -> BTreeMap<String, bool> {
        pairs.iter().map(|(r, on)| (r.to_string(), *on)).collect()
    }

    #[test]
    fn the_first_launch_fills_the_table_from_the_switches() {
        let switches = map(&[("diary", true), ("market", false)]);
        let (rooms, write) = settled(&BTreeMap::new(), &switches);
        assert_eq!(rooms, switches, "a room that was off is removed, one that was on stays");
        assert!(write);
    }

    #[test]
    fn the_table_wins_over_the_settings_copy() {
        let stored = map(&[("diary", false), ("market", true)]);
        let switches = map(&[("diary", true), ("market", false)]);
        let (rooms, write) = settled(&stored, &switches);
        assert_eq!(rooms, stored);
        assert!(!write, "nothing new to write");
    }

    #[test]
    fn a_confirmation_must_match_the_list_exactly() {
        let leans = vec![row("b", "a", Lean::Need), row("c", "b", Lean::Need)];
        let e = removal("a", &leans, &|_| true);
        assert!(confirmed_matches(&e, &["c".into(), "b".into()]), "order does not matter");
        assert!(!confirmed_matches(&e, &["b".into()]), "a list that grew since is refused");
        assert!(!confirmed_matches(&e, &[]));
        assert!(confirmed_matches(&removal("x", &leans, &|_| true), &[]));
    }

    #[test]
    fn the_rooms_after_a_change_take_the_room_and_its_needers_not_packs() {
        let rows = vec![row("b", "a", Lean::Need), LeanRow { who: "p".into(), pack: true, label: "P".into(), on: "a".into(), lean: Lean::Need }];
        let e = removal("a", &rows, &|_| true);
        let after = rooms_after(&map(&[("a", true), ("b", true), ("c", true)]), &e, false);
        assert_eq!(after, map(&[("a", false), ("b", false), ("c", true)]));
        assert!(!after.contains_key("p"), "a pack is removed as a pack, never as a room switch");
    }

    #[test]
    fn a_pack_that_holds_records_never_goes_as_a_side_effect() {
        let needs = vec!["calendar".to_string()];
        assert_eq!(leans_of_pack("habits", "Habit Tracker", &needs, &[], true)[0].lean, Lean::Use);
        let rows = leans_of_pack("habits", "Habit Tracker", &needs, &["diary".to_string()], false);
        assert_eq!(rows[0].lean, Lean::Need);
        assert_eq!((rows[1].on.as_str(), rows[1].lean), ("diary", Lean::Use));
    }

    #[test]
    fn worldsmiths_helper_is_its_download_and_others_have_none() {
        assert_eq!(downloads_of("worldsmith").len(), 1);
        assert_eq!(downloads_of("diary").len(), 1, "the recall model goes with DIARY");
        assert!(downloads_of("market").is_empty());
    }

    #[test]
    fn what_ran_on_its_own_now_asks_whether_its_room_is_there() {
        assert!(include_str!("market/engine.rs").contains("room_on(\"market\")"));
        assert!(include_str!("market/companion.rs").contains("room_on(\"market\")"));
        for bridge in [include_str!("bridges/telegram.rs"), include_str!("bridges/discord.rs"), include_str!("bridges/whatsapp.rs")] {
            assert!(bridge.contains("room_on(\"messaging\")"));
        }
    }

    #[test]
    fn a_room_new_in_this_castle_is_written_to_the_table() {
        let stored = map(&[("diary", false)]);
        let switches = map(&[("diary", true), ("music", true)]);
        let (rooms, write) = settled(&stored, &switches);
        assert_eq!(rooms, map(&[("diary", false), ("music", true)]));
        assert!(write);
    }
}

#[cfg(test)]
mod live_tests {
    use super::*;

    /// Opt-in, isolated database (CASTLE_TEST_DB=port:admin:password): the choice is a row that
    /// reads back the same, and a dump carries it.
    #[test]
    #[ignore]
    fn the_choice_is_a_row_and_travels_in_the_dump() {
        let spec = std::env::var("CASTLE_TEST_DB").expect("CASTLE_TEST_DB=port:admin:password");
        let mut bits = spec.splitn(3, ':');
        let port = bits.next().unwrap().parse().unwrap();
        let admin = bits.next().unwrap();
        let pw = bits.next().unwrap_or("");
        let access = crate::memdb::provision(port, admin, pw, &format!("Rooms Test {}", std::process::id())).unwrap();
        let mut c = crate::memdb::open(&access).unwrap();
        crate::memdb::migrate(&mut c).unwrap();
        assert!(load(&mut c).unwrap().is_empty());
        let choices: BTreeMap<String, bool> = [("market".to_string(), false), ("dev".to_string(), true), ("home".to_string(), false)].into();
        save(&mut c, &choices).unwrap();
        let back = load(&mut c).unwrap();
        assert_eq!(back.get("market"), Some(&false));
        assert_eq!(back.get("dev"), Some(&true));
        assert!(!back.contains_key("home"), "the house is never a row");
        let dir = std::env::temp_dir().join(format!("castle-rooms-dump-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("memory.sql");
        crate::door::dump(&mut c, &file).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains("INSERT INTO `castle_rooms` VALUES ('market','removed'"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
