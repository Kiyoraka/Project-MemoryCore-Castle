//! One sound switch for the whole Castle: the speaker in the top bar.
//!
//! While Castle is silent, every window and every BROWSER tab is muted at its own engine, so a sound a
//! room learns to make next year is quiet too without knowing about this file. What a room or a site had
//! on or off is never touched: its players go on as they were, and are heard again when the sound is on.
//! Castle's own alert sounds are played by the system and not by a page, so `roomalert::beep` asks here
//! before it plays; the notice itself still shows.
//!
//! - The engine's switch is WebView2's, so it is there on Windows only. WebKit gives a Mac app no way to
//!   mute a page: there Castle's own pages quiet their own players (src/components/soundquiet.js), and
//!   what that cannot reach keeps its sound: the sites in BROWSER, a pack's or a project's page shown in
//!   a frame, and every other program.
//! - The choice is kept over a restart (`sound_silent`). Whether BROWSER's pages are silenced too is the
//!   member's (Settings > Rooms > Look, `sound_silences_browser`).

use crate::settings::{Settings, SettingsStore};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter, State};

/// The event every window hears when the sound changes: `{ silent, volume }`.
pub const EVENT: &str = "castle-sound";

/// What is in force now. Kept here and not asked of the settings, because the first window is made
/// before the settings are read, and an alert or a new page must never wait for a save to end.
static SILENT: AtomicBool = AtomicBool::new(false);
static BROWSER_TOO: AtomicBool = AtomicBool::new(true);

/// Is the whole Castle silent now?
pub fn silent() -> bool {
    SILENT.load(Ordering::SeqCst)
}

/// A page from outside Castle: a BROWSER tab, or the small window one opens to sign in.
fn is_site(label: &str) -> bool {
    label.starts_with("browser-tab-") || label.starts_with("browser-popup-")
}

/// Whether the page with this label is muted, by the two choices. Pure, tested.
fn muted(label: &str, silent: bool, browser_too: bool) -> bool {
    silent && (browser_too || !is_site(label))
}

/// Mutes or unmutes one page at its engine. The choice is read when the engine is reached and not when
/// it is asked, so two quick presses always end on the last one.
#[cfg(windows)] // platform: windows-only
fn follow(page: &tauri::Webview) {
    let label = page.label().to_string();
    let _ = page.with_webview(move |platform| {
        use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8;
        use windows::core::Interface;
        let on = muted(&label, silent(), BROWSER_TOO.load(Ordering::SeqCst));
        // SAFETY: the controller is the live page's own, used on the window's thread inside with_webview
        let done = unsafe { platform.controller().CoreWebView2().and_then(|core| core.cast::<ICoreWebView2_8>()).and_then(|core| core.SetIsMuted(on)) };
        if let Err(e) = done {
            eprintln!("MemoryCore Castle: sound: {label} could not be {}: {e}", if on { "silenced" } else { "given its sound back" });
        }
    });
}

/// No engine switch here (see the top of this file): the page quiets its own players.
#[cfg(not(windows))]
fn follow(_page: &tauri::Webview) {}

/// Puts a choice in force on every page open now. The choice is written first, so a page opened in the
/// same moment is met either here or by `plugin`.
fn apply(app: &AppHandle, silent: bool, browser_too: bool) {
    use tauri::Manager;
    SILENT.store(silent, Ordering::SeqCst);
    BROWSER_TOO.store(browser_too, Ordering::SeqCst);
    for page in app.webviews().values() {
        follow(page);
    }
}

/// Every page made from now on, in any window, starts silent while Castle is.
pub fn plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri::plugin::Builder::new("castle-sound")
        .on_webview_ready(|page| {
            if silent() {
                follow(&page);
            }
        })
        .build()
}

/// At the start: the choice as it was left, on the window already made.
pub fn start(app: &AppHandle, settings: &Settings) {
    apply(app, settings.sound_silent, settings.sound_silences_browser);
}

/// Settings were saved: BROWSER's own switch may have changed.
pub fn settings_saved(app: &AppHandle, settings: &Settings) {
    if BROWSER_TOO.load(Ordering::SeqCst) != settings.sound_silences_browser {
        apply(app, silent(), settings.sound_silences_browser);
    }
}

#[derive(Debug, Clone, Serialize)]
struct Now {
    silent: bool,
    volume: f32,
}

/// The speaker and the slider in the top bar. The silence is put in force before it is saved: a disk that
/// cannot be written never keeps a member from quieting Castle. The volume is the one WORLD's music has
/// always been kept under, so a choice made in an older Castle still counts.
#[tauri::command]
pub async fn sound_set(app: AppHandle, silent: Option<bool>, volume: Option<f32>, store: State<'_, SettingsStore>) -> Result<(), String> {
    let mut kept = Ok(());
    if let Some(on) = silent {
        apply(&app, on, store.get().sound_silences_browser);
        kept = store.update(|s| s.sound_silent = on).map_err(|_| "The sound changed, but Castle could not save it for the next start.".to_string());
    }
    if let Some(volume) = volume {
        kept = kept.and(crate::world::world_music(app.clone(), None, Some(volume), store.clone()).await);
    }
    let _ = app.emit(EVENT, Now { silent: self::silent(), volume: store.get().world.volume });
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_reaches_every_window_and_the_browser_only_when_the_member_lets_it() {
        for label in ["main", "room-story", "world-0", "browser", "openai-reader", "a-window-made-next-year"] {
            assert!(muted(label, true, true), "{label}");
            assert!(muted(label, true, false), "{label} is Castle's own, whatever BROWSER's switch says");
            assert!(!muted(label, false, true), "{label}");
        }
        for label in [crate::browser::tab_label(7), "browser-popup-2".to_string()] {
            assert!(muted(&label, true, true), "{label}");
            assert!(!muted(&label, true, false), "{label} keeps its sound");
            assert!(!muted(&label, false, true), "{label}");
        }
    }

    #[test]
    fn a_settings_file_from_before_has_its_sound_on_and_the_browser_silenced_with_the_rest() {
        let old: Settings = serde_json::from_str(r#"{"setupDone":true}"#).unwrap();
        assert!(!old.sound_silent);
        assert!(old.sound_silences_browser);
        let kept: Settings = serde_json::from_str(r#"{"soundSilent":true,"soundSilencesBrowser":false}"#).unwrap();
        assert_eq!((kept.sound_silent, kept.sound_silences_browser), (true, false));
    }
}
