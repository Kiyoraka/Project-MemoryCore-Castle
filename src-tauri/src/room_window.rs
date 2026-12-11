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
//! - Windows are built only in async commands (a window built in a synchronous one deadlocks, wry#583).
//! - The window is named by `capabilities/default.json` (`room-*`).

use crate::settings::SettingsStore;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};

/// The event both windows hear when a room moves out or comes back.
pub const EVENT: &str = "room-window";
const PREFIX: &str = "room-";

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
    let init = serde_json::json!({ "view": "room", "room": room }).to_string();
    let window = WebviewWindowBuilder::new(&app, &label, WebviewUrl::App("index.html".into()))
        .title(crate::edition::current().window_title_of(&room.to_uppercase()))
        .inner_size(1180.0, 780.0)
        .min_inner_size(640.0, 480.0)
        .initialization_script(&format!("window.__CASTLE_VIEW__ = {init};{}", crate::world::NO_START_SCREEN))
        .build()
        .map_err(|_| "The room's window could not be opened.".to_string())?;
    let handle = app.clone();
    let gone = room.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::Destroyed = event {
            let _ = handle.emit(EVENT, Moved { room: &gone, out: false });
        }
    });
    let _ = app.emit(EVENT, Moved { room: &room, out: true });
    Ok(())
}

/// Brings a room back into Castle: its window closes, and the main window shows the room again.
#[tauri::command]
pub fn room_window_close(app: AppHandle, room: String) -> Result<(), String> {
    let label = label_of(&room).ok_or("This room stays in Castle.")?;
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
}
