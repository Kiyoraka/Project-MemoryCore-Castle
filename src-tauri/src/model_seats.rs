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
        Cli::Codex => &["minimal", "low", "medium", "high", "xhigh", "max", "ultra", "persistent"],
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
    // Codex with nothing chosen: the first model of the member's own list, never Codex's built-in
    // default, which their account may not have (gpt-5.5 was refused on his login, Dec 14 2026)
    let model = match (cli, choice.model.as_deref()) {
        (Cli::Codex, None) => codex_first_model(),
        (_, m) => m.map(str::to_string),
    };
    let mut out = crate::oneshot::model_args(cli, model.as_deref());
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

// ---------- the model lists (the catalog) ----------

/// One model the page lists: its id (what the CLI is given), its name, and Castle's own note and
/// rank for its family - a guide, not a benchmark.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub note: String,
    /// 1 to 5 dots
    pub rank: u8,
}

/// The family word in a model's id, or "" when Castle does not know it.
pub fn family_of(id: &str) -> &'static str {
    let id = id.to_lowercase();
    ["fable", "mythos", "opus", "sonnet", "haiku", "gpt"].into_iter().find(|f| id.contains(f)).unwrap_or("")
}

/// The note and the rank for a family.
pub fn note_of(family: &str) -> (&'static str, u8) {
    match family {
        "fable" | "mythos" => ("The deepest thinker, for the hardest work.", 5),
        "opus" => ("A strong all-rounder for code, analysis and long writing.", 4),
        "sonnet" => ("Fast and capable for everyday replies and edits.", 3),
        "haiku" => ("The quickest and cheapest, for simple commands.", 2),
        "gpt" => ("The model Codex runs.", 4),
        _ => ("New - no note yet.", 0),
    }
}

fn info(id: &str, name: &str) -> ModelInfo {
    let (note, rank) = note_of(family_of(id));
    ModelInfo { id: id.to_string(), name: name.to_string(), note: note.to_string(), rank }
}

/// What every CLI can always be given, when no list can be read.
pub fn aliases(cli: Cli) -> Vec<ModelInfo> {
    match cli {
        Cli::Claude => vec![info("opus", "Opus"), info("sonnet", "Sonnet"), info("haiku", "Haiku")],
        // Codex: none - a made-up name is one the member's account may refuse; with no list read,
        // Codex starts on its own default
        Cli::Codex | Cli::Gemini | Cli::Grok => Vec::new(),
    }
}

/// Pure: the models in an answer from Anthropic's /v1/models, in the order it lists them.
pub fn models_in(answer: &serde_json::Value) -> Vec<ModelInfo> {
    answer["data"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|m| {
                    let id = m["id"].as_str()?;
                    Some(info(id, m["display_name"].as_str().unwrap_or(id)))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The member's own Claude models, read with the sign-in Claude Code keeps.
fn claude_models() -> Result<Vec<ModelInfo>, String> {
    let token = crate::quota::claude_token().ok_or("Claude Code is not signed in on this computer.")?;
    let client = reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(10)).build().map_err(|_| "The model list could not be fetched just now.".to_string())?;
    let answer = client
        .get("https://api.anthropic.com/v1/models?limit=100")
        .bearer_auth(token)
        .header("anthropic-beta", "oauth-2025-04-20")
        .header("anthropic-version", "2023-06-01")
        .send()
        .map_err(|_| "The model list could not be fetched just now.".to_string())?;
    if !answer.status().is_success() {
        return Err("The model list could not be fetched just now.".into());
    }
    let list = models_in(&answer.json().map_err(|_| "The model list could not be read.".to_string())?);
    if list.is_empty() {
        Err("The model list came back empty.".into())
    } else {
        Ok(list)
    }
}

/// The model a Codex config.toml names, when it names one Castle may pass on.
pub fn codex_config_model(config: &str) -> Option<String> {
    config
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("model") && !l.starts_with("model_"))
        .find_map(|l| l.split_once('=').map(|(_, v)| v.trim().trim_matches('"').to_string()))
        .filter(|m| crate::oneshot::clean_model(m).is_some())
}

/// Pure: the models a `codex debug models` answer lists for the member (visibility `list`, in its
/// order, by their display names), and the efforts any of them takes, in Castle's own order.
pub fn codex_catalog(answer: &serde_json::Value) -> (Vec<ModelInfo>, Vec<&'static str>) {
    let listed: Vec<&serde_json::Value> = answer["models"].as_array().map(|all| all.iter().filter(|m| m["visibility"].as_str() == Some("list")).collect()).unwrap_or_default();
    let models = listed
        .iter()
        .filter_map(|m| {
            let id = m["slug"].as_str().filter(|s| crate::oneshot::clean_model(s).is_some())?;
            Some(info(id, m["display_name"].as_str().filter(|n| !n.trim().is_empty()).unwrap_or(id)))
        })
        .collect();
    let taken: Vec<&str> = listed.iter().flat_map(|m| m["supported_reasoning_levels"].as_array().into_iter().flatten()).filter_map(|l| l["effort"].as_str()).collect();
    let efforts = efforts(Cli::Codex).iter().copied().filter(|e| taken.contains(e)).collect();
    (models, efforts)
}

/// What Codex's catalog says when it is Codex's own built-in list rather than the member's: an older
/// Codex cannot read OpenAI's newer answer, so it falls back to names the account may refuse.
pub fn codex_list_is_stale(stderr: &str) -> bool {
    stderr.contains("failed to refresh available models")
}

/// The line the Codex tab shows when the member's own list could not be read.
pub const CODEX_TOO_OLD: &str = "Codex could not read your account's models; it is older than OpenAI's server. Update Codex to see the right list.";

/// The member's own Codex models, read from their Codex itself (`codex debug models`, with their own
/// sign-in), the model their config names first; the efforts those models take; and a line when the
/// list is not the member's.
fn codex_models() -> (Vec<ModelInfo>, Vec<&'static str>, Option<String>) {
    let config = crate::env::home_dir().map(|h| h.join(".codex").join("config.toml")).and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
    let mut out: Vec<ModelInfo> = codex_config_model(&config).map(|m| info(&m, &m)).into_iter().collect();
    let Some(program) = crate::env::find_on_path(Cli::Codex.command()) else {
        return (out, efforts(Cli::Codex).to_vec(), Some("Codex is not installed on this computer.".into()));
    };
    let answer = crate::setup::run_cli(&program, &["debug", "models"], std::time::Duration::from_secs(15));
    let read = answer.as_ref().filter(|o| o.status.success()).and_then(|o| serde_json::from_slice::<serde_json::Value>(&o.stdout).ok());
    let Some(read) = read else {
        return (out, efforts(Cli::Codex).to_vec(), Some(CODEX_TOO_OLD.into()));
    };
    let (models, taken) = codex_catalog(&read);
    for m in models {
        if !out.iter().any(|o| o.id == m.id) {
            out.push(m);
        }
    }
    let stale = answer.as_ref().is_some_and(|o| codex_list_is_stale(&String::from_utf8_lossy(&o.stderr)));
    let efforts = if taken.is_empty() { efforts(Cli::Codex).to_vec() } else { taken };
    (out, efforts, stale.then(|| CODEX_TOO_OLD.to_string()))
}

/// The models a plan's program offers the member, by id (BRAIN's own list).
pub fn model_ids(cli: Cli) -> Vec<String> {
    let list = match cli {
        Cli::Codex => codex_models().0,
        Cli::Claude => claude_models().unwrap_or_else(|_| aliases(cli)),
        Cli::Gemini | Cli::Grok => aliases(cli),
    };
    list.into_iter().map(|m| m.id).collect()
}

/// Pure: the model a Codex start takes when the member chose none - the first of their own list (the
/// config's model leads it), or none when no list could be read.
pub fn first_listed(models: &[ModelInfo]) -> Option<String> {
    models.first().map(|m| m.id.clone())
}

/// How long a read of the member's Codex list is kept before it is read again.
const CODEX_FIRST_KEPT: std::time::Duration = std::time::Duration::from_secs(600);

/// The member's own first Codex model, read from their Codex (about a second) and kept ten minutes so
/// the starts that follow are not slowed. Never read in tests: no Codex is started there.
pub fn codex_first_model() -> Option<String> {
    if cfg!(test) {
        return None;
    }
    static KEPT: std::sync::Mutex<Option<(std::time::Instant, Option<String>)>> = std::sync::Mutex::new(None);
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((at, model)) = kept.as_ref() {
        if at.elapsed() < CODEX_FIRST_KEPT {
            return model.clone();
        }
    }
    let model = first_listed(&codex_models().0);
    *kept = Some((std::time::Instant::now(), model.clone()));
    model
}

/// The model flag for a Codex start that has no seat (a DEV tab, reading a picture, drawing): the
/// member's own first model, or nothing when none could be read.
pub fn codex_default_args() -> Vec<String> {
    crate::oneshot::model_args(Cli::Codex, codex_first_model().as_deref())
}

/// One seat as a tab shows it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeatView {
    pub id: &'static str,
    pub label: &'static str,
    pub choice: SeatChoice,
}

/// One CLI's tab: its models (fetched, or the aliases with a line why), its efforts and its seats.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tab {
    pub cli: &'static str,
    pub fetched: bool,
    pub problem: Option<String>,
    pub models: Vec<ModelInfo>,
    pub efforts: Vec<&'static str>,
    pub seats: Vec<SeatView>,
    /// Gemini and Grok: Castle cannot choose for them yet
    pub fixed: bool,
}

pub fn tab(settings: &Settings, cli: Cli, fetch: bool) -> Tab {
    let (models, fetched, problem, taken) = match cli {
        Cli::Claude if fetch => match claude_models() {
            Ok(m) => (m, true, None, efforts(cli).to_vec()),
            Err(why) => (aliases(cli), false, Some(format!("{why} The catalog shows Opus, Sonnet and Haiku.")), efforts(cli).to_vec()),
        },
        Cli::Claude => (aliases(cli), false, None, efforts(cli).to_vec()),
        Cli::Codex => {
            let (models, taken, problem) = codex_models();
            (models, problem.is_none(), problem, taken)
        }
        Cli::Gemini | Cli::Grok => (Vec::new(), false, None, Vec::new()),
    };
    let seats = visible(settings).into_iter().map(|s| SeatView { id: s.id, label: s.label, choice: choice_for(settings, cli, s.id) }).collect();
    Tab { cli: cli.id(), fetched, problem, models, efforts: taken, seats, fixed: matches!(cli, Cli::Gemini | Cli::Grok) }
}

/// Settings > Models: one tab's models and seats (Refresh fetches the Claude list again).
#[tauri::command]
pub async fn model_tab(cli: String, refresh: bool, store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<Tab, String> {
    let cli = Cli::from_id(&cli).ok_or("That is not a CLI Castle knows.")?;
    let settings = store.get();
    tauri::async_runtime::spawn_blocking(move || tab(&settings, cli, refresh)).await.map_err(|_| "The models could not be read.".to_string())
}

/// Settings > Models: one seat's model and effort for one CLI.
#[tauri::command]
pub fn model_seat_set(cli: String, seat: String, model: Option<String>, effort: Option<String>, store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<SeatChoice, String> {
    let cli = Cli::from_id(&cli).ok_or("That is not a CLI Castle knows.")?;
    let next = with_choice(store.get(), cli, &seat, SeatChoice { model, effort })?;
    crate::settings::save(&store.path, &next).map_err(|_| "The choice could not be saved.".to_string())?;
    let kept = choice_for(&next, cli, &seat);
    *store.current.lock().unwrap() = next;
    Ok(kept)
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
        // Codex takes max, ultra and persistent since OpenAI's catalog offers them (Dec 14 2026); "turbo" no CLI takes
        let c = SeatChoice { model: Some("--dangerously".into()), effort: Some("turbo".into()) };
        assert_eq!(args(Cli::Codex, &c), Vec::<String>::new(), "a flag in the model and a word Codex does not take both drop");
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
    fn the_catalog_names_each_family_and_reads_the_answer() {
        assert_eq!(family_of("claude-opus-5-5"), "opus");
        assert_eq!(note_of("fable").1, 5);
        assert_eq!(note_of("").0, "New - no note yet.");
        let answer = serde_json::json!({"data": [{"id": "claude-sonnet-5-5", "display_name": "Sonnet 5.5"}, {"id": "claude-new-1"}]});
        let list = models_in(&answer);
        assert_eq!((list[0].name.as_str(), list[0].rank), ("Sonnet 5.5", 3));
        assert_eq!((list[1].name.as_str(), list[1].rank), ("claude-new-1", 0));
        assert_eq!(aliases(Cli::Claude).iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), vec!["opus", "sonnet", "haiku"]);
    }

    #[test]
    fn codex_s_own_catalog_lists_the_members_models_and_their_efforts() {
        // the shape `codex debug models` printed on his PC, Dec 14 2026 (cut to what Castle reads)
        let level = |e: &str| serde_json::json!({ "effort": e, "description": "" });
        let model = |slug: &str, name: &str, vis: &str, levels: &[&str]| serde_json::json!({ "slug": slug, "display_name": name, "visibility": vis, "supported_reasoning_levels": levels.iter().map(|e| level(e)).collect::<Vec<_>>() });
        let answer = serde_json::json!({ "models": [
            model("gpt-5.5", "GPT-5.5", "list", &["low", "medium", "high", "xhigh"]),
            model("gpt-5.4", "gpt-5.4", "list", &["low", "medium", "high", "xhigh"]),
            model("gpt-5.4-mini", "GPT-5.4-Mini", "list", &["low", "medium", "high"]),
            model("gpt-5.3-codex", "gpt-5.3-codex", "list", &["low", "medium", "high", "xhigh"]),
            model("gpt-5.2", "gpt-5.2", "list", &["low", "medium", "high"]),
            model("codex-auto-review", "Codex Auto Review", "hide", &["low", "max"]),
        ]});
        let (models, efforts) = codex_catalog(&answer);
        assert_eq!(models.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), vec!["gpt-5.5", "gpt-5.4", "gpt-5.4-mini", "gpt-5.3-codex", "gpt-5.2"], "the hidden one is left out");
        assert_eq!(models[2].name, "GPT-5.4-Mini");
        assert_eq!(efforts, vec!["low", "medium", "high", "xhigh"], "a hidden model's max is not offered");
        // a newer catalog with max: offered, and a seat may keep it
        let newer = serde_json::json!({ "models": [model("gpt-5.6", "GPT-5.6", "list", &["low", "high", "max", "none"])] });
        assert_eq!(codex_catalog(&newer).1, vec!["low", "high", "max"], "Castle's own order, an effort it does not take left out");
        assert_eq!(clean_effort(Cli::Codex, Some("max")).as_deref(), Some("max"));
        // a slug that could carry a flag is never listed; nothing at all reads as empty
        assert!(codex_catalog(&serde_json::json!({ "models": [model("--yolo", "x", "list", &[])] })).0.is_empty());
        assert_eq!(codex_catalog(&serde_json::json!({})), (Vec::new(), Vec::new()));
        assert!(aliases(Cli::Codex).is_empty(), "no made-up Codex model names");
    }

    #[test]
    fn codex_starts_on_the_first_model_of_the_members_own_list() {
        // his account's catalog from Codex 0.177.4, Dec 14 2026: gpt-5.5 is not on it
        let model = |slug: &str, vis: &str, levels: &[&str]| serde_json::json!({ "slug": slug, "display_name": slug, "visibility": vis, "supported_reasoning_levels": levels.iter().map(|e| serde_json::json!({ "effort": e })).collect::<Vec<_>>() });
        let answer = serde_json::json!({ "models": [
            model("gpt-6.3-astra", "list", &["low", "medium", "high", "xhigh", "max", "ultra", "persistent"]),
            model("gpt-6.2-sol", "list", &["low", "high", "max", "ultra"]),
            model("gpt-reserve", "hide", &["low"]),
            model("gpt-6-luna", "list", &["low", "max"]),
            model("gpt-5.6-sol", "hide", &["low"]),
        ]});
        let (models, efforts) = codex_catalog(&answer);
        assert_eq!(models.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), vec!["gpt-6.3-astra", "gpt-6.2-sol", "gpt-6-luna"]);
        assert_eq!(efforts, vec!["low", "medium", "high", "xhigh", "max", "ultra", "persistent"]);
        assert_eq!(first_listed(&models).as_deref(), Some("gpt-6.3-astra"));
        assert_eq!(first_listed(&[]), None);
        // a chosen model still wins, and the new efforts are passed on
        let c = SeatChoice { model: Some("gpt-6-luna".into()), effort: Some("ultra".into()) };
        assert_eq!(args(Cli::Codex, &c), vec!["-m", "gpt-6-luna", "-c", "model_reasoning_effort=ultra"]);
        // in tests no Codex is read, so nothing chosen passes nothing
        assert!(codex_default_args().is_empty());
    }

    #[test]
    fn an_old_codex_says_its_list_is_not_the_members() {
        assert!(codex_list_is_stale("2026-12-13T17:37:09Z ERROR codex_models_manager::manager: failed to refresh available models: stream disconnected"));
        assert!(!codex_list_is_stale(""));
    }

    #[test]
    fn codex_s_config_model_comes_first_when_it_is_safe() {
        assert_eq!(codex_config_model("model = \"gpt-5.5\"\nmodel_reasoning_effort = \"high\""), Some("gpt-5.5".into()));
        assert_eq!(codex_config_model("model_reasoning_effort = \"high\""), None);
        assert_eq!(codex_config_model("model = \"--bad\""), None);
    }

    #[test]
    fn a_tab_never_fetches_unless_asked_and_gemini_is_fixed() {
        let s = settings(Cli::Claude);
        let t = tab(&s, Cli::Claude, false);
        assert!(!t.fetched && t.problem.is_none() && t.models.len() == 3);
        assert_eq!(t.efforts, vec!["low", "medium", "high", "xhigh", "max"]);
        assert!(tab(&s, Cli::Gemini, false).fixed);
    }

    #[test]
    fn every_room_starts_on_a_real_seat() {
        use crate::session::Room;
        for room in [Room::Main, Room::Story, Room::Worldsmith, Room::Scriptorium, Room::Music] {
            assert!(SEATS.iter().any(|s| s.id == room.seat()), "{:?}", room.seat());
        }
        for seat in ["chat-room", "market", "automations", "helpers"] {
            assert!(SEATS.iter().any(|s| s.id == seat), "{seat}");
        }
    }

    #[test]
    fn sonnet_for_story_reaches_its_cli_on_claude_and_on_codex() {
        let s = with_choice(settings(Cli::Claude), Cli::Claude, "story", SeatChoice { model: Some("sonnet".into()), effort: Some("medium".into()) }).unwrap();
        assert_eq!(args_for(&s, crate::session::Room::Story.seat(), None), vec!["--model", "sonnet", "--effort", "medium"]);
        let mut s = with_choice(s, Cli::Codex, "story", SeatChoice { model: Some("gpt-5.5-mini".into()), effort: Some("low".into()) }).unwrap();
        s.cli = Cli::Codex;
        assert_eq!(args_for(&s, "story", None), vec!["-m", "gpt-5.5-mini", "-c", "model_reasoning_effort=low"]);
    }

    /// Opt-in and live: the member's own Claude list, read with Claude Code's sign-in on this PC.
    #[test]
    #[ignore]
    fn the_members_own_claude_list_comes_back() {
        let t = tab(&settings(Cli::Claude), Cli::Claude, true);
        assert!(t.fetched, "{:?}", t.problem);
        assert!(t.models.iter().any(|m| m.rank >= 3), "a known family is in the list");
        eprintln!("LIVE {} models: {:?}", t.models.len(), t.models.iter().map(|m| m.name.as_str()).collect::<Vec<_>>());
    }

    #[test]
    fn a_removed_rooms_seat_is_hidden() {
        let mut s = settings(Cli::Claude);
        s.rooms.insert("market".into(), false);
        let ids: Vec<&str> = visible(&s).iter().map(|s| s.id).collect();
        assert!(!ids.contains(&"market") && ids.contains(&"companion") && ids.contains(&"helpers"));
    }
}
