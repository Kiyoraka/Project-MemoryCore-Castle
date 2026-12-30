//! A room in a window of its own: the member moves CHAT, DEV, STORY or STUDIO out of Castle's main
//! window (onto another monitor, say) and back again.
//!
//! - The window `room-<id>` runs Castle's own page, told before it loads that it shows one room
//!   (`window.__CASTLE_VIEW__ = { view: 'room', room }`), so the room is the same component the main
//!   window shows. What a room keeps lives in the core (a session's screen, a chat's lines), so the
//!   room draws itself again in the window it moves to.
//! - The main window is told with the `room-window` event (`{ room, out }`): it puts a card where the
//!   room was, with a button that brings it back.
//! - Closing the window (its x, or the card's button) brings the room back. Nothing a room runs is
//!   stopped by the move.
//! - A window whose page holds unsaved work (`room_window_unsaved`: STUDIO's painting) does not close
//!   at the first word: its page asks (`room-window-ask`), and closes it when the member says so.
//! - Each room's window opens where it was last left, at the size it had; the rooms out when Castle
//!   quits come out again at the next start (`room_windows_restore`, asked by the main window once
//!   Castle has loaded). A room removed in Settings takes its window with it.
//! - Windows are built only in async commands (a window built in a synchronous one deadlocks, wry#583).
//! - The window is named by `capabilities/default.json` (`room-*`).

use crate::settings::{OutPlace, Settings, SettingsStore};
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};

/// The event both windows hear when a room moves out or comes back.
pub const EVENT: &str = "room-window";
/// Told to a room's window that was asked to close while it holds unsaved work.
const ASK: &str = "room-window-ask";
const PREFIX: &str = "room-";
/// A room's window's size (logical pixels) until it is resized, and the smallest it can be.
const DEFAULT_SIZE: (f64, f64) = (1180.0, 780.0);
const MIN_SIZE: (f64, f64) = (640.0, 480.0);
/// How long a window rests after a move or resize before its place is kept.
const PLACE_REST: Duration = Duration::from_millis(400);
/// How long a window's page has to show the question before it counts as hung.
const ANSWER: Duration = Duration::from_secs(3);

/// The rooms that can live in a window of their own: each one draws itself again from the core.
/// BROWSER has its own windows (browser_out.rs); HOME and the pages opened from APPS stay in Castle.
/// WORLDSMITH, SCRIPTORIUM and MUSIC end their session when their view is taken down, and PHOTO and
/// MUSIC keep an open picture or song only in the page: moving them would stop or lose the member's
/// work, so they stay in Castle until a move can carry them.
pub const ROOMS: [&str; 4] = ["chat", "dev", "story", "studio"];

/// The window a room moves into, or None for a room that stays in Castle.
pub fn label_of(room: &str) -> Option<String> {
    ROOMS.contains(&room).then(|| format!("{PREFIX}{room}"))
}

/// The room a window holds, read from its label; None for every other window.
pub fn room_of(label: &str) -> Option<&str> {
    label.strip_prefix(PREFIX).filter(|room| ROOMS.contains(room))
}

/// The rooms out of Castle, read from the windows' labels, in ROOMS' order.
pub fn out_of<'a>(labels: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let out: Vec<&str> = labels.into_iter().filter_map(room_of).collect();
    ROOMS.iter().filter(|room| out.contains(room)).map(|room| room.to_string()).collect()
}

/// The size a room's window opens at: the one it was left at, never under the smallest.
pub fn size_of(place: Option<OutPlace>) -> (f64, f64) {
    place.map_or(DEFAULT_SIZE, |p| (p.w.max(MIN_SIZE.0), p.h.max(MIN_SIZE.1)))
}

/// The list of rooms out after one room moved, in ROOMS' order, each once.
pub fn list_after(list: &[String], room: &str, out: bool) -> Vec<String> {
    ROOMS.iter().filter(|r| if **r == room { out } else { list.iter().any(|l| l == *r) }).map(|r| r.to_string()).collect()
}

/// The rooms that come out again at a start: out when Castle quit, still on, and not out already.
pub fn to_restore(settings: &Settings, out_now: &[String]) -> Vec<String> {
    ROOMS
        .iter()
        .filter(|r| settings.rooms_out.iter().any(|l| l == *r) && settings.room_on(r) && !out_now.iter().any(|o| o == *r))
        .map(|r| r.to_string())
        .collect()
}

/// The rooms with a window that a change of the settings removes.
pub fn removed(before: &Settings, next: &Settings) -> Vec<&'static str> {
    ROOMS.iter().copied().filter(|r| before.room_on(r) && !next.room_on(r)).collect()
}

/// The rooms whose window holds work only its page has, and since when its page owes an answer to
/// the question (it answers by saying `room_window_unsaved` again).
static UNSAVED: Mutex<BTreeMap<String, Option<Instant>>> = Mutex::new(BTreeMap::new());

fn set_unsaved(room: &str, on: bool) {
    let mut rooms = UNSAVED.lock().unwrap_or_else(|e| e.into_inner());
    if on {
        rooms.insert(room.to_string(), None);
    } else {
        rooms.remove(room);
    }
}

/// Whether a room's window asks before it closes. Castle leaving never waits for an answer, and a
/// page that has not shown the question after ANSWER is gone: the window closes at the next word.
fn asks_first(room: &str, leaving: bool, now: Instant) -> bool {
    let mut rooms = UNSAVED.lock().unwrap_or_else(|e| e.into_inner());
    match rooms.get_mut(room) {
        Some(owed) if !leaving => now.duration_since(*owed.get_or_insert(now)) < ANSWER,
        _ => false,
    }
}

fn keep_out(app: &AppHandle, room: &str, out: bool) {
    let store = app.state::<SettingsStore>();
    if store.get().rooms_out.iter().any(|r| r == room) != out {
        let _ = store.update(|s| s.rooms_out = list_after(&s.rooms_out, room, out));
    }
}

fn keep_place(app: &AppHandle, room: &str) {
    let Some(place) = label_of(room).and_then(|label| crate::browser_out::place_of(app, &label)) else { return };
    let store = app.state::<SettingsStore>();
    if store.get().room_places.get(room) != Some(&place) {
        let _ = store.update(|s| s.room_places.insert(room.to_string(), place));
    }
}

/// Each room's own count of moves and resizes, so two windows moved together both keep their place.
static ROUNDS: Mutex<BTreeMap<String, u64>> = Mutex::new(BTreeMap::new());

fn keep_place_soon(app: &AppHandle, room: &str) {
    let round = {
        let mut rounds = ROUNDS.lock().unwrap_or_else(|e| e.into_inner());
        let n = rounds.entry(room.to_string()).or_default();
        *n += 1;
        *n
    };
    let (app, room) = (app.clone(), room.to_string());
    std::thread::spawn(move || {
        std::thread::sleep(PLACE_REST);
        let last = ROUNDS.lock().unwrap_or_else(|e| e.into_inner()).get(&room).copied();
        if last == Some(round) {
            keep_place(&app, &room);
        }
    });
}

#[derive(Debug, Clone, Serialize)]
struct Moved<'a> {
    room: &'a str,
    out: bool,
}

/// The rooms that are in a window of their own now.
#[tauri::command]
pub fn room_windows(app: AppHandle) -> Vec<String> {
    let windows = app.webview_windows();
    out_of(windows.keys().map(String::as_str))
}

/// A room's own window says whether it holds work that is not saved. Any other window says nothing.
#[tauri::command]
pub fn room_window_unsaved(window: tauri::WebviewWindow, on: bool) {
    if let Some(room) = room_of(window.label()) {
        set_unsaved(room, on);
    }
}

/// Moves a room into a window of its own; asked again, the window comes to the front.
#[tauri::command]
pub async fn room_window_open(app: AppHandle, room: String, store: State<'_, SettingsStore>) -> Result<(), String> {
    let label = label_of(&room).ok_or("This room stays in Castle.")?;
    crate::rooms::need(&store, &room)?;
    if let Some(existing) = app.get_webview_window(&label) {
        let _ = existing.unminimize();
        let _ = existing.show();
        let _ = existing.set_focus();
        return Ok(());
    }
    build(&app, &room, &label)
}

/// The room's window, built where it was last left. Async commands only (see above).
fn build(app: &AppHandle, room: &str, label: &str) -> Result<(), String> {
    let place = app.state::<SettingsStore>().get().room_places.get(room).copied();
    let size = size_of(place);
    let init = serde_json::json!({ "view": "room", "room": room }).to_string();
    let window = WebviewWindowBuilder::new(app, label, WebviewUrl::App("index.html".into()))
        .title(crate::edition::current().window_title_of(&room.to_uppercase()))
        .inner_size(size.0, size.1)
        .min_inner_size(MIN_SIZE.0, MIN_SIZE.1)
        .visible(false)
        .initialization_script(&format!("window.__CASTLE_VIEW__ = {init};{}", crate::world::NO_START_SCREEN))
        .build()
        .map_err(|_| "The room's window could not be opened.".to_string())?;
    let handle = app.clone();
    let mine = room.to_string();
    set_unsaved(room, false);
    crate::browser_out::put(app, &window, place, size);
    window.on_window_event(move |event| match event {
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => keep_place_soon(&handle, &mine),
        // closed right after a move: kept before the window goes
        WindowEvent::CloseRequested { api, .. } => {
            keep_place(&handle, &mine);
            if asks_first(&mine, crate::browser_session::leaving(), Instant::now()) {
                api.prevent_close();
                if let Some(window) = label_of(&mine).and_then(|label| handle.get_webview_window(&label)) {
                    let _ = window.unminimize();
                    let _ = window.set_focus();
                    let _ = handle.emit_to(window.label(), ASK, ());
                }
            }
        }
        WindowEvent::Destroyed => {
            set_unsaved(&mine, false);
            // Castle quitting closes the window too: the room stays on the list and comes out next time
            if !crate::browser_session::leaving() {
                keep_out(&handle, &mine, false);
            }
            let _ = handle.emit(EVENT, Moved { room: &mine, out: false });
        }
        _ => {}
    });
    let _ = window.show();
    keep_out(app, room, true);
    let _ = app.emit(EVENT, Moved { room, out: true });
    Ok(())
}

/// The rooms that were out when Castle quit, out again. A page that asks twice gets nothing new.
#[tauri::command]
pub async fn room_windows_restore(app: AppHandle, store: State<'_, SettingsStore>) -> Result<(), String> {
    let rooms = to_restore(&store.get(), &room_windows(app.clone()));
    if rooms.is_empty() {
        return Ok(());
    }
    let main = app.get_window("main").filter(|w| w.is_focused().unwrap_or(false));
    for room in rooms {
        let Some(label) = label_of(&room) else { continue };
        if let Err(problem) = build(&app, &room, &label) {
            eprintln!("MemoryCore Castle: {room}: {problem}");
        }
    }
    // Castle itself stays in front when it was
    if let Some(main) = main {
        let _ = main.set_focus();
    }
    Ok(())
}

/// The windows of rooms just removed in Settings close.
pub fn close_removed(app: &AppHandle, before: &Settings, next: &Settings) {
    for room in removed(before, next) {
        if let Some(window) = label_of(room).and_then(|label| app.get_webview_window(&label)) {
            let _ = window.close();
        }
    }
}

/// Brings a room back into Castle: its window closes, and the main window shows the room again.
/// `anyway`: the member said its unsaved work may go.
#[tauri::command]
pub fn room_window_close(app: AppHandle, room: String, anyway: Option<bool>) -> Result<(), String> {
    let label = label_of(&room).ok_or("This room stays in Castle.")?;
    if anyway == Some(true) {
        set_unsaved(&room, false);
    }
    match app.get_webview_window(&label) {
        Some(window) => window.close().map_err(|_| "The room's window could not be closed.".to_string()),
        None => {
            // already gone: say so again, so a card left behind lets go
            let _ = app.emit(EVENT, Moved { room: &room, out: false });
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_room_and_its_window_name_each_other() {
        assert_eq!(label_of("dev").as_deref(), Some("room-dev"));
        assert_eq!(room_of("room-dev"), Some("dev"));
        for room in ROOMS {
            assert_eq!(room_of(&label_of(room).unwrap()), Some(room));
        }
    }

    #[test]
    fn only_a_window_with_unsaved_work_asks_and_never_while_castle_leaves() {
        let now = Instant::now();
        let later = now + ANSWER;
        assert!(!asks_first("studio", false, now));
        set_unsaved("studio", true);
        assert!(!asks_first("studio", true, now), "a quit is not held up by a question");
        assert!(!asks_first("chat", false, now), "each room for itself");
        assert!(asks_first("studio", false, now));
        assert!(asks_first("studio", false, now), "a second press at once still asks");
        set_unsaved("studio", true);
        assert!(asks_first("studio", false, later), "its page showed the question, so it stands");
        assert!(!asks_first("studio", false, later + ANSWER), "a page that never answers does not keep its window");
        set_unsaved("studio", false);
        assert!(!asks_first("studio", false, now));
    }

    #[test]
    fn only_the_listed_rooms_move_out() {
        for stays in ["home", "browser", "launcher", "settings", "", "DEV", "dev/../chat", "worldsmith", "scriptorium", "photo", "music"] {
            assert_eq!(label_of(stays), None, "{stays} stays in Castle");
        }
        for other in ["main", "world-0", "browser-out-1", "room-", "room-home", "room-dev-2", "room-music"] {
            assert_eq!(room_of(other), None, "{other} is no room's window");
        }
    }

    #[test]
    fn the_rooms_out_are_read_from_the_windows() {
        assert_eq!(out_of(["main", "room-studio", "world-1", "room-chat", "room-nope", "room-photo"]), vec!["chat", "studio"]);
        assert!(out_of(["main"]).is_empty());
    }

    #[test]
    fn a_window_opens_at_the_size_it_was_left() {
        assert_eq!(size_of(None), DEFAULT_SIZE);
        assert_eq!(size_of(Some(OutPlace { x: -900, y: 20, w: 900.0, h: 1000.0 })), (900.0, 1000.0));
        assert_eq!(size_of(Some(OutPlace { x: 0, y: 0, w: 10.0, h: -5.0 })), MIN_SIZE);
    }

    #[test]
    fn the_list_of_rooms_out_follows_each_move() {
        let list = list_after(&[], "studio", true);
        let list = list_after(&list, "chat", true);
        assert_eq!(list_after(&list, "chat", true), vec!["chat", "studio"], "each once, in the rooms' order");
        assert_eq!(list_after(&list, "studio", false), vec!["chat"]);
        assert_eq!(list_after(&["music".to_string()], "home", true), Vec::<String>::new(), "only rooms that can move out");
    }

    #[test]
    fn only_rooms_still_on_and_not_out_come_back_at_a_start() {
        let mut settings = Settings { rooms_out: vec!["studio".into(), "dev".into(), "chat".into(), "music".into()], ..Settings::default() };
        assert_eq!(to_restore(&settings, &[]), vec!["chat", "dev", "studio"]);
        assert_eq!(to_restore(&settings, &["dev".to_string()]), vec!["chat", "studio"]);
        settings.rooms.insert("chat".into(), false);
        assert_eq!(to_restore(&settings, &[]), vec!["dev", "studio"]);
        assert!(to_restore(&Settings::default(), &[]).is_empty());
    }

    #[test]
    fn a_removed_room_loses_its_window_and_no_other_does() {
        let before = Settings::default();
        let mut next = before.clone();
        next.rooms.insert("dev".into(), false);
        next.rooms.insert("music".into(), false);
        assert_eq!(removed(&before, &next), vec!["dev"]);
        assert!(removed(&next, &before).is_empty(), "a room added back has no window to close");
    }
}
