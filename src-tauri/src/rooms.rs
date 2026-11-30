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
    let mut rows = Vec::new();
    for p in packs {
        for need in p.needs.iter().filter_map(|n| n.technology.as_ref()) {
            rows.push(LeanRow { who: p.id.clone(), pack: true, label: p.name.clone(), on: need.clone(), lean: Lean::Need });
        }
        for used in &p.uses {
            rows.push(LeanRow { who: p.id.clone(), pack: true, label: p.name.clone(), on: used.clone(), lean: Lean::Use });
        }
    }
    rows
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

/// Saves the switches, then pauses what runs for a room just turned off (and brings back what a
/// room just turned on needs at once).
#[tauri::command]
pub async fn rooms_apply(app: AppHandle, rooms: BTreeMap<String, bool>, store: State<'_, SettingsStore>) -> Result<BTreeMap<String, bool>, String> {
    let before = store.get();
    let mut next = before.clone();
    next.rooms = rooms;
    let next = next.normalized();
    settings::save(&store.path, &next).map_err(|_| "The rooms could not be saved.".to_string())?;
    let saved = next.rooms.clone();
    let story = (before.room_on("story"), next.room_on("story"));
    let world = (before.room_on("world"), next.room_on("world"));
    let worldsmith = (before.room_on(crate::worldsmith::ROOM), next.room_on(crate::worldsmith::ROOM));
    let scriptorium = (before.room_on(crate::scriptorium_host::ROOM), next.room_on(crate::scriptorium_host::ROOM));
    let music = (before.room_on(crate::music_studio::ROOM), next.room_on(crate::music_studio::ROOM));
    *store.current.lock().unwrap() = next;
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
    Ok(saved)
}

/// Every lean Castle knows now: its own rooms' and the installed packs'.
fn all_leans(app: &AppHandle) -> (Vec<LeanRow>, BTreeSet<String>) {
    let packs = crate::packs::base_of(app).map(|base| crate::packs::list(&base, crate::packs::CASTLE_VERSION)).unwrap_or_default();
    let ids = packs.iter().map(|p| p.id.clone()).collect();
    let mut leans = builtin_leans();
    leans.extend(pack_leans(&packs));
    (leans, ids)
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
    let (leans, packs) = tauri::async_runtime::spawn_blocking(move || all_leans(&app2)).await.map_err(|_| "The rooms could not be read.".to_string())?;
    Ok(removal(&room, &leans, &|id| packs.contains(id) || settings.room_on(id)))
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
}
