//! Settings > Models (S-1129-8, his design A): each kind of session Castle starts sits on the model
//! and the effort its work needs, chosen per CLI. Named from what the code really starts; nothing of
//! anyone's own picks is written into the product.
//!
//! ```text
//!  seat          what starts it                                   hidden when
//!  companion     session.rs MainHost (HOME's chat, the DEV tabs)  never
//!  story         session.rs StoryHost                             STORY removed
//!  worldsmith    session.rs WorldsmithHost                        WORLDSMITH removed
//!  scriptorium   session.rs ScriptoriumHost                       SCRIPTORIUM removed
//!  music         session.rs MusicHost                             MUSIC STUDIO removed
//!  chat-room     roomturn.rs (the companion in the Chat Room)     CHAT removed
//!  market        market/companion.rs                              MARKET removed
//!  automations   automations/actions.rs (a companion job)         AUTOMATIONS removed
//!  helpers       oneshot.rs (short background answers)            never
//! ```
//!
//! The order: the seat decides the model; model_pick.rs's spent-share fallback still steps in on top
//! for Claude Code, unchanged. Gemini and Grok start on their own default for now (their CLIs name no
//! model flag Castle has checked).

use crate::settings::{Cli, Settings};
use serde::{Deserialize, Serialize};

/// One seat's choice for one CLI. None = the seat's default.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SeatChoice {
    pub model: Option<String>,
    pub effort: Option<String>,
}

/// A kind of session: its id, its label on the page and the room it belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Seat {
    pub id: &'static str,
    pub label: &'static str,
    pub room: Option<&'static str>,
}

pub const SEATS: [Seat; 9] = [
    Seat { id: "companion", label: "Companion", room: None },
    Seat { id: "story", label: "Story", room: Some("story") },
    Seat { id: "worldsmith", label: "Worldsmith", room: Some("worldsmith") },
    Seat { id: "scriptorium", label: "Scriptorium", room: Some("scriptorium") },
    Seat { id: "music", label: "Music Studio", room: Some("music") },
    Seat { id: "chat-room", label: "Chat Room", room: Some("chat") },
    Seat { id: "market", label: "Market", room: Some("market") },
    Seat { id: "automations", label: "Automations", room: Some("automations") },
    Seat { id: "helpers", label: "Helpers", room: None },
];

/// The effort words each CLI takes (from its own --help).
pub fn efforts(cli: Cli) -> &'static [&'static str] {
    match cli {
        Cli::Claude => &["low", "medium", "high", "xhigh", "max"],
        Cli::Codex => &["minimal", "low", "medium", "high", "xhigh"],
        Cli::Gemini | Cli::Grok => &[],
    }
}

/// The seats a member sees: every seat whose room is still in their Castle.
pub fn visible(settings: &Settings) -> Vec<Seat> {
    SEATS.iter().copied().filter(|s| s.room.is_none_or(|r| settings.room_on(r))).collect()
}

/// A seat's default: Claude Code on Opus at high effort; every other CLI on its own default.
pub fn default_choice(cli: Cli) -> SeatChoice {
    match cli {
        Cli::Claude => SeatChoice { model: Some("opus".into()), effort: Some("high".into()) },
        Cli::Codex | Cli::Gemini | Cli::Grok => SeatChoice::default(),
    }
}

/// The choice for one seat on the CLI in use (the member's, else the default).
pub fn choice(settings: &Settings, seat: &str) -> SeatChoice {
    choice_for(settings, settings.cli, seat)
}

pub fn choice_for(settings: &Settings, cli: Cli, seat: &str) -> SeatChoice {
    settings.model_seats.get(cli.id()).and_then(|m| m.get(seat)).cloned().unwrap_or_else(|| default_choice(cli))
}

/// An effort word this CLI takes, or None.
fn clean_effort(cli: Cli, effort: Option<&str>) -> Option<String> {
    let e = effort?.trim().to_lowercase();
    efforts(cli).contains(&e.as_str()).then_some(e)
}

/// The flags one seat's choice gives its CLI. A model that could carry another flag is dropped
/// (oneshot::clean_model); so is an effort the CLI does not take.
pub fn args(cli: Cli, choice: &SeatChoice) -> Vec<String> {
    let mut out = crate::oneshot::model_args(cli, choice.model.as_deref());
    if let Some(e) = clean_effort(cli, choice.effort.as_deref()) {
        match cli {
            Cli::Claude => out.extend(["--effort".to_string(), e]),
            Cli::Codex => out.extend(["-c".to_string(), format!("model_reasoning_effort={e}")]),
            Cli::Gemini | Cli::Grok => {}
        }
    }
    out
}

/// The flags for a seat on the CLI in use, with the spent-share fallback on top: a fallback model
/// takes the model's place and keeps the seat's effort.
pub fn args_for(settings: &Settings, seat: &str, fallback: Option<&str>) -> Vec<String> {
    let mut c = choice(settings, seat);
    if let Some(model) = fallback {
        c.model = Some(model.to_string());
    }
    args(settings.cli, &c)
}

/// The settings with one seat's choice set (a choice equal to the default is stored all the same, so
/// the member's pick survives a change of default).
pub fn with_choice(mut settings: Settings, cli: Cli, seat: &str, choice: SeatChoice) -> Result<Settings, String> {
    if !SEATS.iter().any(|s| s.id == seat) {
        return Err("That is not a kind of session Castle starts.".into());
    }
    let model = match choice.model.as_deref().map(str::trim).filter(|m| !m.is_empty()) {
        Some(m) => Some(crate::oneshot::clean_model(m).ok_or("That model name has a character Castle cannot pass on.")?),
        None => None,
    };
    let effort = match choice.effort.as_deref() {
        Some(e) if !e.trim().is_empty() => Some(clean_effort(cli, Some(e)).ok_or("That effort is not one this CLI takes.")?),
        _ => None,
    };
    settings.model_seats.entry(cli.id().to_string()).or_default().insert(seat.to_string(), SeatChoice { model, effort });
    Ok(settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(cli: Cli) -> Settings {
        Settings { cli, ..Settings::default() }
    }

    #[test]
    fn every_seat_names_a_real_room_or_none() {
        for seat in SEATS {
            if let Some(room) = seat.room {
                assert!(crate::settings::ROOMS.contains(&room), "{}: {room}", seat.id);
            }
        }
    }

    #[test]
    fn claude_code_gets_its_model_and_effort_and_codex_its_own_words() {
        let c = SeatChoice { model: Some("sonnet".into()), effort: Some("high".into()) };
        assert_eq!(args(Cli::Claude, &c), vec!["--model", "sonnet", "--effort", "high"]);
        let c = SeatChoice { model: Some("gpt-5.5".into()), effort: Some("minimal".into()) };
        assert_eq!(args(Cli::Codex, &c), vec!["-m", "gpt-5.5", "-c", "model_reasoning_effort=minimal"]);
        assert!(args(Cli::Gemini, &c).is_empty(), "no checked flag for Gemini yet");
    }

    #[test]
    fn a_word_the_cli_does_not_take_is_never_passed() {
        let c = SeatChoice { model: Some("--dangerously".into()), effort: Some("max".into()) };
        assert_eq!(args(Cli::Codex, &c), Vec::<String>::new(), "a flag in the model and Claude's max on Codex both drop");
    }

    #[test]
    fn the_default_is_opus_high_on_claude_and_the_clis_own_elsewhere() {
        let s = settings(Cli::Claude);
        assert_eq!(args_for(&s, "story", None), vec!["--model", "opus", "--effort", "high"]);
        assert!(args_for(&settings(Cli::Codex), "story", None).is_empty());
    }

    #[test]
    fn the_spent_share_fallback_takes_the_models_place_and_keeps_the_effort() {
        let s = with_choice(settings(Cli::Claude), Cli::Claude, "companion", SeatChoice { model: Some("fable".into()), effort: Some("max".into()) }).unwrap();
        assert_eq!(args_for(&s, "companion", Some("opus")), vec!["--model", "opus", "--effort", "max"]);
        assert_eq!(args_for(&s, "companion", None), vec!["--model", "fable", "--effort", "max"]);
    }

    #[test]
    fn a_choice_is_kept_per_cli_and_checked_before_it_is_kept() {
        let s = with_choice(settings(Cli::Claude), Cli::Codex, "story", SeatChoice { model: Some("gpt-5.5-mini".into()), effort: Some("low".into()) }).unwrap();
        assert_eq!(choice_for(&s, Cli::Codex, "story").model.as_deref(), Some("gpt-5.5-mini"));
        assert_eq!(choice_for(&s, Cli::Claude, "story"), default_choice(Cli::Claude), "Claude's seat untouched");
        assert!(with_choice(settings(Cli::Claude), Cli::Claude, "nope", SeatChoice::default()).is_err());
        assert!(with_choice(settings(Cli::Claude), Cli::Claude, "story", SeatChoice { model: Some("a b".into()), effort: None }).is_err());
        assert!(with_choice(settings(Cli::Claude), Cli::Claude, "story", SeatChoice { model: None, effort: Some("minimal".into()) }).is_err());
    }

    #[test]
    fn a_removed_rooms_seat_is_hidden() {
        let mut s = settings(Cli::Claude);
        s.rooms.insert("market".into(), false);
        let ids: Vec<&str> = visible(&s).iter().map(|s| s.id).collect();
        assert!(!ids.contains(&"market") && ids.contains(&"companion") && ids.contains(&"helpers"));
    }
}
