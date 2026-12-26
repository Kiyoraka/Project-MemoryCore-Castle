//! Gemini's record (Google's Antigravity CLI, `agy`), read only; its lines as seen on a real install are in
//! docs/provider-records.md. One file a conversation:
//! `~/.gemini/antigravity-cli/brain/<id>/.system_generated/logs/transcript_full.jsonl`, a line for each step. Which
//! conversation a folder is in stands in `cache/last_conversations.json` (folder -> id), changed by a /clear too.

use super::{media_paths, short, strip_insight, ChatEntry, Follower, WORK_DETAIL_LIMIT};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

fn home() -> Option<PathBuf> {
    Some(crate::env::home_dir()?.join(".gemini").join("antigravity-cli"))
}

fn record_in(home: &Path, id: &str) -> Option<PathBuf> {
    crate::resume::is_id(id).then(|| home.join("brain").join(id).join(".system_generated").join("logs").join("transcript_full.jsonl")).filter(|p| p.is_file())
}

/// The record of the conversation with this id.
pub fn record_with_id(id: &str) -> Option<PathBuf> {
    record_in(&home()?, id)
}

/// The conversation a record belongs to: the name of its folder under `brain`.
pub fn id_of_record(record: &Path) -> Option<String> {
    let id = record.ancestors().nth(3)?.file_name()?.to_str()?;
    crate::resume::is_id(id).then(|| id.to_string())
}

/// The record of the conversation `folder` is in, when it was written since the session began.
/// Until a fresh session's first step the folder still names the talk before it, so no grace is given: that talk is
/// Castle's already, and read again it would stand in Chat twice.
pub fn newest_record(folder: &Path, since: SystemTime) -> Option<PathBuf> {
    newest_record_in(&home()?, folder, since)
}

fn newest_record_in(home: &Path, folder: &Path, since: SystemTime) -> Option<PathBuf> {
    let last: Value = serde_json::from_str(&std::fs::read_to_string(home.join("cache").join("last_conversations.json")).ok()?).ok()?;
    let wanted = folder.display().to_string();
    let id = last.as_object()?.iter().find(|(place, _)| super::codex::same_folder(place, &wanted))?.1.as_str()?;
    let record = record_in(home, id)?;
    (record.metadata().and_then(|m| m.modified()).ok()? >= since).then_some(record)
}

fn word<'a>(step: &'a Value, name: &str) -> &'a str {
    step.get(name).and_then(Value::as_str).unwrap_or("")
}

/// The member's own words out of a step that also carries the time and settings. Pure.
fn members_words(content: &str) -> &str {
    content.split_once("<USER_REQUEST>").and_then(|(_, rest)| rest.split_once("</USER_REQUEST>")).map_or("", |(words, _)| words.trim())
}

/// A few words on a tool call for the "working:" line: the tool, and the command or file it is about. Pure.
fn work_text(call: &Value) -> String {
    let name = Some(word(call, "name")).filter(|n| !n.is_empty()).unwrap_or("a tool");
    let args = &call["args"];
    let about = ["CommandLine", "Path", "Query", "Url", "SearchTerm", "Pattern", "toolSummary"].iter().find_map(|k| args.get(*k).and_then(Value::as_str)).map(|d| short(d, WORK_DETAIL_LIMIT)).unwrap_or_default();
    if about.is_empty() { name.to_string() } else { format!("{name}: {about}") }
}

/// One step of the record as the chat entries it holds (often none).
pub fn parse_line(line: &str) -> Vec<ChatEntry> {
    let Ok(step) = serde_json::from_str::<Value>(line) else { return Vec::new() };
    let at = Some(word(&step, "created_at")).filter(|a| !a.is_empty()).map(str::to_string);
    let number = step["step_index"].as_i64().unwrap_or(-1);
    let entry = |part: usize, role: &str, text: String| ChatEntry { id: format!("agy-{}-{number}-{part}", at.as_deref().unwrap_or("")), role: role.into(), text, at: at.clone(), path: None, pictures: Vec::new(), state: None };
    match word(&step, "type") {
        "USER_INPUT" if word(&step, "source") == "USER_EXPLICIT" => Some(members_words(word(&step, "content"))).filter(|w| !w.is_empty()).map(|w| vec![entry(0, "member", w.to_string())]).unwrap_or_default(),
        "PLANNER_RESPONSE" => {
            let said = strip_insight(word(&step, "content"));
            let mut out = if said.is_empty() { Vec::new() } else { vec![entry(0, "companion", said)] };
            out.extend(step["tool_calls"].as_array().into_iter().flatten().enumerate().map(|(i, call)| entry(i + 1, "work", work_text(call))));
            out
        }
        // Google's servers refused this try; the program asks again by itself
        "ERROR_MESSAGE" => {
            let code = step["error_code"].as_i64().map(|c| format!(" ({c})")).unwrap_or_default();
            vec![entry(0, "work", format!("Google did not answer{code}, trying again"))]
        }
        _ => Vec::new(),
    }
}

/// Whether a step ends the turn (Some(true)), shows one going on (Some(false)), or says nothing of it. Pure.
pub fn ends_turn(line: &str) -> Option<bool> {
    let step: Value = serde_json::from_str(line).ok()?;
    match word(&step, "type") {
        "PLANNER_RESPONSE" => Some(step["tool_calls"].as_array().is_none_or(Vec::is_empty) && !word(&step, "content").trim().is_empty() && word(&step, "status") == "DONE"),
        "USER_INPUT" | "GENERIC" | "ERROR_MESSAGE" => Some(false),
        _ => None,
    }
}

/// The paths in a step that may name a file the companion made: a tool's arguments and result, and its own words.
pub fn media_candidates(line: &str) -> Vec<String> {
    let Ok(step) = serde_json::from_str::<Value>(line) else { return Vec::new() };
    if word(&step, "source") != "MODEL" {
        return Vec::new();
    }
    // its links are `file:///C:/...`
    let words = format!("{}\n{}", word(&step, "content"), step["tool_calls"]).replace("\\\\", "\\").replace("file:///", "");
    let mut found = media_paths(&words);
    let mut seen = std::collections::HashSet::new();
    found.retain(|p| seen.insert(p.to_lowercase()));
    found
}

pub fn follower(path: PathBuf, since: SystemTime) -> Follower {
    Follower::new(path, since, parse_line, media_candidates)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// A made-up talk with the real agy 1.6.4, its paths and ids changed.
    const RECORD: &str = include_str!("../../tests/fixtures/records/agy.jsonl");
    const ID: &str = "6fa92052-0000-4000-8000-000000000001";

    #[test]
    fn the_talk_is_read_and_nothing_the_member_did_not_write_is_shown() {
        let talk: Vec<ChatEntry> = RECORD.lines().flat_map(parse_line).collect();
        let told: Vec<(&str, &str)> = talk.iter().map(|e| (e.role.as_str(), e.text.as_str())).collect();
        assert_eq!(told[0], ("member", "Read notes.md and tell me the shop's name in one short sentence."));
        assert_eq!(told[1], ("work", "read_file: C:\\made-up\\notes.md"));
        assert!(told[2].0 == "companion" && told[2].1.contains("Rumah Daun"));
        assert!(told.contains(&("work", "run_command: echo heron")) && told.contains(&("work", "Google did not answer (503), trying again")));
        assert!(!talk.iter().any(|e| e.text.contains("SYSTEM_MESSAGE") || e.text.contains("ADDITIONAL_METADATA") || e.text.contains("Model Selection")));
        let ids: std::collections::HashSet<&str> = talk.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids.len(), talk.len(), "each entry has an id of its own");
        assert!(parse_line("half a li").is_empty());
    }

    #[test]
    fn a_turn_ends_with_words_and_no_tool() {
        let ends: Vec<bool> = RECORD.lines().filter_map(ends_turn).collect();
        assert_eq!(ends, [false, false, false, true, false, false, false, false, false, false, false, true]);
        let both = r#"{"type":"PLANNER_RESPONSE","status":"DONE","content":"Let me look.","tool_calls":[{"name":"read_file","args":{}}]}"#;
        assert_eq!(ends_turn(both), Some(false), "words before a tool are not the end");
        assert_eq!(parse_line(both).len(), 2);
    }

    #[test]
    fn the_folders_own_conversation_is_found() {
        let home = std::env::temp_dir().join(format!("castle-agy-{}", std::process::id()));
        let logs = home.join("brain").join(ID).join(".system_generated").join("logs");
        std::fs::create_dir_all(&logs).unwrap();
        std::fs::create_dir_all(home.join("cache")).unwrap();
        std::fs::write(logs.join("transcript_full.jsonl"), RECORD).unwrap();
        let (mine, other) = if cfg!(windows) { ("c:\\Made-Up\\Shop", "C:\\made-up\\shop\\") } else { ("/made-up/shop", "/made-up/shop/") };
        std::fs::write(home.join("cache").join("last_conversations.json"), serde_json::json!({ mine: ID, "elsewhere": "../../x" }).to_string()).unwrap();
        let (before, soon) = (SystemTime::now() - Duration::from_secs(5), SystemTime::now() + Duration::from_secs(2));
        let found = newest_record_in(&home, Path::new(other), before).unwrap();
        assert_eq!(id_of_record(&found).as_deref(), Some(ID));
        assert!(newest_record_in(&home, Path::new(other), soon).is_none(), "a talk that ended just before this session is not its record");
        assert!(newest_record_in(&home, Path::new("elsewhere"), before).is_none() && newest_record_in(&home, Path::new("nowhere"), before).is_none());
        let _ = std::fs::remove_dir_all(&home);
    }
}
