//! HOME on the phone (Remote Control in HOME, issue #152). The 85% and 95% card sits in Castle's own
//! Chat, which a member on the phone never sees, so when the card asks Castle also types one notice
//! into the session: the companion tells the member in her own words, and a yes from the phone comes
//! back as the fresh-start line, which the watch (unstick.rs) answers with HOME's own Start fresh.
//! Only with Remote Control in HOME on, and only after a notice in that same session.

use crate::settings::{Cli, SettingsStore};
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::{AppHandle, Manager};

/// What every notice begins with: Chat leaves such a line out (providers::castle_wrote), and so
/// does a handoff, so it is never shown as the member's own words.
pub const NOTICE_START: &str = "[Castle, not your person]";

/// The session the last notice went into (0: none yet). A fresh-start line counts only there.
static ARMED: AtomicU64 = AtomicU64::new(0);

/// The notice typed into the session: one line, so the knock's Enter sends all of it. Pure.
pub fn notice(percent: u8, companion: &str) -> String {
    format!(
        "{NOTICE_START} Your memory of this talk is {percent}% full. Your person may be on their phone through Remote Control and cannot see Castle's card: tell them in your own words, in a line or two, and ask whether to start fresh (nothing is lost: Chat keeps every word, you keep your memory and carry the latest talk). If they say yes, end your answer with one line of its own and nothing after it: your name in capitals, {}.",
        crate::unstick::fresh_line_told(companion)
    )
}

/// Whether the phone's notice goes out at all: HOME's Remote Control on, with Claude Code. Pure.
pub fn on(settings: &crate::settings::Settings) -> bool {
    settings.claude_remote_control && settings.cli == Cli::Claude
}

/// Whether the watch starts HOME fresh: the fresh-start line is her last word, in the session a
/// notice went into, and that session was not started fresh this way already. Pure.
pub fn acts_on(asks: bool, armed: u64, session: u64, done: Option<u64>) -> bool {
    asks && armed != 0 && armed == session && done != Some(session)
}

/// The session the last notice went into, for the watch.
pub fn armed() -> u64 {
    ARMED.load(Ordering::SeqCst)
}

/// The card has just asked (85%, or 95% after Not now): tell the companion, so the phone hears it.
/// False when Remote Control in HOME is off or no home session runs; nothing is typed then.
#[tauri::command]
pub async fn fresh_phone_notice(app: AppHandle, percent: u8) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let settings = app.state::<SettingsStore>().get();
        if !on(&settings) {
            return Ok(false);
        }
        let main = &app.state::<crate::session::MainHost>().0;
        let Some((id, _)) = main.started() else {
            return Ok(false);
        };
        // asked only once, so it waits for a question to be answered instead of giving up
        if !crate::unstick::wait_until_free(main, id) {
            return Ok(false);
        }
        main.knock(&notice(percent.min(100), &settings.companion_label()))?;
        ARMED.store(id, Ordering::SeqCst);
        Ok(true)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    #[test]
    fn the_notice_is_one_line_from_castle_that_tells_the_fresh_line() {
        let words = notice(85, "Lyra");
        assert!(words.starts_with(NOTICE_START), "Chat and the handoff leave it out");
        assert!(words.contains("85% full"));
        assert!(words.contains("LYRA, then the words \"ASKS: FRESH START\"") && !words.contains("ALICE"), "the line she answers a yes with");
        assert!(!words.contains('\n'), "one knock, one Enter");
    }

    #[test]
    fn the_notice_on_the_screen_is_never_taken_for_her_answer() {
        for name in ["Lyra", "ALICE", "Your companion", "Mei 2", "アリス"] {
            let words = notice(85, name);
            for width in 8..300 {
                // broken at the spaces, as Claude Code does, and at the edge, as a terminal does
                let (mut spaced, mut line) = (Vec::new(), String::new());
                for word in words.split(' ') {
                    if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
                        spaced.push(std::mem::take(&mut line));
                    }
                    line = if line.is_empty() { word.into() } else { format!("{line} {word}") };
                }
                spaced.push(line);
                let edge: Vec<String> = words.chars().collect::<Vec<_>>().chunks(width).map(|c| c.iter().collect()).collect();
                for lines in [spaced, edge] {
                    for end in 1..=lines.len() {
                        assert!(!crate::unstick::asks_fresh(&lines[..end].join("\n")), "{name}, {width} wide:\n{}", lines[..end].join("\n"));
                    }
                }
            }
            assert!(crate::unstick::asks_fresh(&crate::unstick::fresh_line(name)), "her own answer is still read: {name}");
        }
    }

    #[test]
    fn only_remote_control_with_claude_code_sends_it() {
        assert!(!on(&Settings::default()));
        let rc = Settings { claude_remote_control: true, ..Settings::default() };
        assert!(on(&rc));
        assert!(!on(&Settings { cli: Cli::Codex, ..rc }));
    }

    #[test]
    fn a_fresh_line_counts_only_in_the_session_that_was_told_and_only_once() {
        assert!(acts_on(true, 7, 7, None));
        assert!(!acts_on(false, 7, 7, None), "no line, nothing");
        assert!(!acts_on(true, 0, 7, None), "no notice yet");
        assert!(!acts_on(true, 6, 7, None), "the notice went into an older session");
        assert!(!acts_on(true, 7, 7, Some(7)), "once per session");
        assert!(acts_on(true, 7, 7, Some(6)));
    }
}
