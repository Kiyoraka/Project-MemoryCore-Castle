//! Claude Code's record: one jsonl per session in %USERPROFILE%\.claude\projects\<folder name>.

use super::{media_kind, media_paths, native, relative_media_paths, SEP, strip_insight, work_detail, ChatEntry, Follower};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// The paths in a record line that may name a file the companion made: its tool results' text, its
/// commands' arguments (a Write's file path, a shell command), the files Claude Code lists as
/// changed by a shell command, and drive-less paths read against the record's own folder.
pub fn media_candidates(line: &str) -> Vec<String> {
    let Ok(record) = serde_json::from_str::<Value>(line) else {
        return Vec::new();
    };
    let mut found: Vec<String> = record
        .get("toolUseResult")
        .and_then(|r| r.get("bashEditDiff"))
        .and_then(|d| d.get("changedFiles"))
        .and_then(Value::as_array)
        .map(|files| {
            files
                .iter()
                .filter_map(Value::as_str)
                .filter(|path| media_kind(path).is_some())
                .map(native)
                .collect()
        })
        .unwrap_or_default();
    let cwd = record.get("cwd").and_then(Value::as_str).map(|c| native(c.trim_end_matches(['\\', '/'])));
    let Some(Value::Array(blocks)) = record.get("message").and_then(|m| m.get("content")) else {
        return found;
    };
    let mut texts = Vec::new();
    for block in blocks {
        match block.get("type").and_then(Value::as_str) {
            Some("tool_result") => match block.get("content") {
                Some(Value::String(text)) => texts.push(text.clone()),
                Some(Value::Array(parts)) => texts.extend(
                    parts.iter().filter_map(|p| p.get("text").and_then(Value::as_str)).map(str::to_string),
                ),
                _ => {}
            },
            Some("tool_use") => {
                let name = block.get("name").and_then(Value::as_str).unwrap_or("");
                // Reading a picture is looking, not making.
                if name == "Read" {
                    continue;
                }
                if let Some(input) = block.get("input") {
                    for key in ["file_path", "command"] {
                        if let Some(text) = input.get(key).and_then(Value::as_str) {
                            texts.push(text.to_string());
                        }
                    }
                }
            }
            _ => {}
        }
    }
    for text in &texts {
        found.extend(media_paths(text));
        if let Some(cwd) = &cwd {
            found.extend(relative_media_paths(text).into_iter().map(|p| format!("{cwd}{SEP}{p}")));
        }
    }
    let mut seen = std::collections::HashSet::new();
    found.retain(|p| seen.insert(p.to_lowercase()));
    found
}

/// Claude Code's folder name for a working folder: every character that is not a letter or
/// digit becomes `-`.
pub fn project_folder_name(folder: &str) -> String {
    folder.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect()
}

/// Where Claude Code keeps the records for this computer's user.
pub fn projects_root() -> Option<PathBuf> {
    crate::env::home_dir().map(|home| home.join(".claude").join("projects"))
}

/// Where Claude Code keeps every session's plan files.
pub fn plans_root() -> Option<PathBuf> {
    crate::env::home_dir().map(|home| home.join(".claude").join("plans"))
}

/// A path that is a plan file: `<anything>/.claude/plans/<name>.md` (either slash, any case), the
/// name plain letters, digits, dashes and underscores. Returns the file's name.
pub fn plan_file_name(path: &str) -> Option<&str> {
    let (folder, name) = path.rsplit_once(['\\', '/'])?;
    let stem = name.strip_suffix(".md")?;
    let plain = !stem.is_empty() && stem.len() <= 120 && stem.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    let folder = folder.replace('\\', "/").to_lowercase();
    (plain && folder.ends_with("/.claude/plans")).then_some(name)
}

/// The text of a plan file. Only a plain `.md` name is taken from `path`, and it is read from this
/// user's own plans folder, whatever folder the path claims.
pub fn read_plan_file(path: &str) -> Result<String, String> {
    const LIMIT: u64 = 512 * 1024;
    let name = plan_file_name(path).ok_or("That is not a plan file.")?;
    let file = plans_root().ok_or("The plans folder could not be found.")?.join(name);
    let size = std::fs::metadata(&file).map_err(|_| "The plan file is not there.".to_string())?.len();
    if size > LIMIT {
        return Err("That is too large to be a plan.".into());
    }
    let text = std::fs::read_to_string(&file).map_err(|_| "The plan file could not be read.".to_string())?;
    Ok(text.trim().to_string())
}

/// The record of the session Castle started at `since`. Castle launches a fresh Claude Code session
/// each time, so its own record is a file CREATED after that moment; a record the member keeps
/// writing from a terminal of their own in the same folder is older and must not be taken for it
/// (it would be followed in Chat and would hold a provider switch waiting for ever). With no file
/// born since then (the first moments of a session, or a resumed one), the newest record written
/// since `since` is used, a minute's grace for clocks - but never one over 64 MB: Chat reads a
/// record on the thread that keeps the window alive, and a terminal's long record read from its
/// start froze Castle for a minute and a half.
/// Castle's own session, when its id is known (Castle gave it to Claude Code, or resumed it): its
/// record is then that one file, and nothing is guessed among the folder's other records.
static OWN_SESSION: std::sync::Mutex<Option<(PathBuf, String)>> = std::sync::Mutex::new(None);

pub fn set_own_session(records_folder: PathBuf, id: String) {
    if let Ok(mut own) = OWN_SESSION.lock() {
        *own = Some((records_folder, id));
    }
}

/// The id Castle's own session runs under, when it is known (the fresh start's log names it).
pub fn own_session_id() -> Option<String> {
    OWN_SESSION.lock().ok()?.as_ref().map(|(_, id)| id.clone())
}

/// How long after a turn Castle sent a record born in the folder counts as that turn's.
pub const CLEAR_GRACE: Duration = Duration::from_secs(20);

/// After a /clear Claude Code goes on under a new id, in a new record, and Chat pinned to the
/// old one would never see another line. The pin moves to a record Castle caused: born within
/// CLEAR_GRACE after a turn Castle sent (`enters`), and after the pinned record's last write (the
/// old talk went quiet). A conversation the member starts in a terminal of their own in the same
/// folder is not born of Castle's turn, and Castle's own record keeps growing beside it, so the
/// pin stays. Returns the new id when the pin moved.
pub fn follow_clear(folder: &Path, enters: &[SystemTime]) -> Option<String> {
    let (dir, id) = OWN_SESSION.lock().ok()?.clone()?;
    if dir != folder || enters.is_empty() {
        return None;
    }
    let pinned = dir.join(format!("{id}.jsonl"));
    let quiet_since = pinned.metadata().and_then(|m| m.modified()).ok()?;
    let candidates: Vec<(PathBuf, SystemTime, u64)> = std::fs::read_dir(&dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("jsonl"))
        .filter_map(|p| {
            let meta = p.metadata().ok()?;
            Some((p, meta.created().ok()?, meta.len()))
        })
        .collect();
    let found = pick_cleared(candidates, &pinned, quiet_since, enters)?;
    let new_id = found.file_stem()?.to_str()?.to_string();
    set_own_session(dir, new_id.clone());
    Some(new_id)
}

/// Whether a record was born right after one of the turns Castle sent (two seconds of clock grace
/// before, CLEAR_GRACE after).
pub fn born_after_a_turn(born: SystemTime, enters: &[SystemTime]) -> bool {
    enters.iter().any(|sent| {
        let early = sent.checked_sub(Duration::from_secs(2)).unwrap_or(*sent);
        born >= early && born <= *sent + CLEAR_GRACE
    })
}

fn pick_cleared(candidates: Vec<(PathBuf, SystemTime, u64)>, pinned: &Path, quiet_since: SystemTime, enters: &[SystemTime]) -> Option<PathBuf> {
    candidates
        .into_iter()
        .filter(|(path, born, len)| path != pinned && *born > quiet_since && *len <= FALLBACK_LIMIT && born_after_a_turn(*born, enters))
        .max_by_key(|(_, born, _)| *born)
        .map(|(path, _, _)| path)
}

pub fn newest_record(folder: &Path, since: SystemTime) -> Option<PathBuf> {
    let own = OWN_SESSION.lock().ok().and_then(|own| own.clone());
    if let Some((dir, id)) = own.filter(|(dir, _)| dir == folder) {
        // not there yet in a session's first moments: wait for it, do not take another record
        let record = dir.join(format!("{id}.jsonl"));
        return record.is_file().then_some(record);
    }
    let candidates: Vec<Candidate> = std::fs::read_dir(folder)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("jsonl"))
        .filter_map(|p| {
            let meta = p.metadata().ok()?;
            Some((meta.modified().ok()?, meta.created().ok(), meta.len(), p))
        })
        .collect();
    pick_record(candidates, since)
}

/// A record file: when written, when created, its size, where it is.
type Candidate = (SystemTime, Option<SystemTime>, u64, PathBuf);

const FALLBACK_LIMIT: u64 = 64 * 1024 * 1024;

fn pick_record(candidates: Vec<Candidate>, since: SystemTime) -> Option<PathBuf> {
    let floor = since.checked_sub(Duration::from_secs(60)).unwrap_or(since);
    let born_floor = since.checked_sub(Duration::from_secs(5)).unwrap_or(since);
    let recent: Vec<_> = candidates.into_iter().filter(|(modified, _, _, _)| *modified >= floor).collect();
    let own = recent.iter().filter(|(_, created, _, _)| created.is_some_and(|c| c >= born_floor)).max_by_key(|(modified, _, _, _)| *modified);
    own.or_else(|| recent.iter().filter(|(_, _, len, _)| *len <= FALLBACK_LIMIT).max_by_key(|(modified, _, _, _)| *modified))
        .map(|(_, _, _, path)| path.clone())
}

/// Who a message from another Claude Code session came from: its `from-name` and its `from`
/// address, one per line, read from the `<cross-session-message>` tag in the isMeta user record
/// Claude Code writes for it ("Another Claude session sent a message: <cross-session-message ...>";
/// the tag may be left open). None for anything else.
fn peer_in(text: &str) -> Option<String> {
    const TAG: &str = "<cross-session-message";
    let start = text.find(TAG).filter(|at| *at <= 200)?;
    let rest = &text[start + TAG.len()..];
    if !rest.starts_with([' ', '>', '\n']) {
        return None;
    }
    let head = &rest[..rest.find('>')?];
    let attribute = |name: &str| {
        let key = format!(" {name}=\"");
        let at = head.find(&key)? + key.len();
        head[at..].find('"').map(|end| head[at..at + end].trim().to_string())
    };
    let (name, from) = (attribute("from-name").unwrap_or_default(), attribute("from").unwrap_or_default());
    (!name.is_empty() || !from.is_empty()).then(|| format!("{name}\n{from}"))
}

/// A user record's words, as a string or as its text blocks joined.
fn meta_text(record: &Value) -> Option<String> {
    match record.get("message").and_then(|m| m.get("content")) {
        Some(Value::String(text)) => Some(text.clone()),
        Some(Value::Array(blocks)) => Some(blocks.iter().filter_map(|b| b.get("text").and_then(Value::as_str)).collect::<Vec<_>>().join("\n")),
        _ => None,
    }
}

/// Turns one record line into the chat entries it holds (often none).
pub fn parse_line(line: &str) -> Vec<ChatEntry> {
    let Ok(record) = serde_json::from_str::<Value>(line) else {
        return Vec::new();
    };
    let kind = record.get("type").and_then(Value::as_str).unwrap_or("");
    // isCompactSummary / isVisibleInTranscriptOnly: the summary a /compact writes as a user record,
    // which is not the member's words.
    let flag = |name: &str| record.get(name).and_then(Value::as_bool) == Some(true);
    // A message heard from another Claude Code session (a DEV tab reporting back) is written as an
    // isMeta user record: never the member's words or a bubble, only the trail that says which tab
    // HOME heard from. Read from this record alone (its queue-operation twin is left out), so one
    // message is one trail entry. An agent's hand-back (<agent-message>) is no DEV tab.
    if kind == "user" && flag("isMeta") && !flag("isSidechain") {
        let heard = meta_text(&record).as_deref().and_then(peer_in);
        return heard
            .map(|heard| {
                let id = record.get("uuid").and_then(Value::as_str).unwrap_or("");
                vec![ChatEntry {
                    id: format!("{id}-peer"),
                    role: "peer".into(),
                    text: heard,
                    at: record.get("timestamp").and_then(Value::as_str).map(str::to_string),
                    path: None,
                    pictures: Vec::new(),
                    state: Some("from".into()),
                }]
            })
            .unwrap_or_default();
    }
    if flag("isMeta") || flag("isSidechain") || flag("isCompactSummary") || flag("isVisibleInTranscriptOnly") {
        return Vec::new();
    }
    // "Prompt is too long" is the CLI's own error, never the companion's words: it is not a chat
    // bubble or a reply sent to the phone (the fresh start answers that message instead).
    if flag("isApiErrorMessage") && line.to_lowercase().contains("prompt is too long") {
        return Vec::new();
    }
    let id = record.get("uuid").and_then(Value::as_str).unwrap_or("").to_string();
    let at = record.get("timestamp").and_then(Value::as_str).map(str::to_string);
    let content = record.get("message").and_then(|m| m.get("content"));
    let entry = |n: usize, role: &str, text: String| ChatEntry {
        id: format!("{id}-{n}"),
        role: role.to_string(),
        text,
        at: at.clone(),
        path: None,
        pictures: Vec::new(),
        state: None,
    };
    // the other session's name and address, one per line (devchips.js reads them back)
    let peer = |n: usize, way: &str, text: String| ChatEntry { state: Some(way.to_string()), ..entry(n, "peer", text) };
    let marker = |role: &str, path: &str| {
        let stamp = at.clone().unwrap_or_default();
        vec![ChatEntry {
            id: format!("{role}-{stamp}-{id}"),
            role: role.to_string(),
            text: path.to_string(),
            at: at.clone(),
            path: None,
            pictures: Vec::new(),
            state: None,
        }]
    };

    // Where the plan is being written: the record names the plan file when plan mode starts and each
    // time the file is written - before the "present the plan" step, which Claude Code may write only
    // after the member has answered. Chat reads the file itself when the question is already on
    // screen and no plan card came. Leaving plan mode is the plan's end, never a new write.
    let attachment = record.get("attachment");
    let attachment_type = attachment.and_then(|a| a.get("type")).and_then(Value::as_str);
    let attachment_plan = attachment
        .and_then(|a| a.get("planFilePath"))
        .and_then(Value::as_str)
        .filter(|p| plan_file_name(p).is_some());
    if kind == "attachment" && attachment_type == Some("plan_mode_exit") {
        return attachment_plan.map(|path| marker("plan-end", path)).unwrap_or_default();
    }
    let plan_file = match kind {
        "attachment" if attachment_type.is_some_and(|t| t.starts_with("plan_mode")) => attachment_plan,
        "file-history-delta" => record.get("trackingPath").and_then(Value::as_str).filter(|p| plan_file_name(p).is_some()),
        _ => None,
    };
    if let Some(path) = plan_file {
        return marker("plan-file", path);
    }

    match kind {
        // A message sent while the companion was busy: it waits in the queue, then leaves it (taken in
        // mid-turn, or as the next turn's words).
        "queue-operation" => {
            let raw = record.get("content").and_then(Value::as_str).unwrap_or("");
            let text = unwrap_paste(raw);
            if text.is_empty() || starts_with_tag(raw) {
                return Vec::new();
            }
            let stamp = at.clone().unwrap_or_default();
            match record.get("operation").and_then(Value::as_str) {
                Some("enqueue") => vec![ChatEntry {
                    id: format!("queued-{stamp}"),
                    state: Some("queued".into()),
                    ..entry(0, "member", text)
                }],
                Some("remove") => vec![ChatEntry {
                    id: format!("receipt-{stamp}"),
                    state: Some(record.get("reason").and_then(Value::as_str).unwrap_or("removed").to_string()),
                    ..entry(0, "receipt", text)
                }],
                _ => Vec::new(),
            }
        }
        "user" => {
            if record.get("toolUseResult").is_some() {
                return Vec::new();
            }
            let raw = match content {
                Some(Value::String(text)) => text.clone(),
                Some(Value::Array(blocks)) => blocks
                    .iter()
                    .filter(|b| b.get("type").and_then(Value::as_str) == Some("text"))
                    .filter_map(|b| b.get("text").and_then(Value::as_str))
                    .collect::<Vec<_>>()
                    .join("\n"),
                _ => String::new(),
            };
            // A paste comes wrapped in tags and a picture as `[Image #N]`: the wrapping goes before the
            // words are shown.
            let text = unwrap_paste(&raw);
            // Slash commands, hook and system wrappers arrive as tags; they are not the member's words.
            if starts_with_tag(&raw) {
                Vec::new()
            } else if text.is_empty() {
                // a picture sent with no words (the phone app) is still the member's message
                if super::pictures::embedded(line).is_empty() { Vec::new() } else { vec![entry(0, "member", String::new())] }
            } else {
                vec![entry(0, "member", text)]
            }
        }
        "assistant" => {
            let Some(Value::Array(blocks)) = content else {
                return Vec::new();
            };
            let mut out: Vec<ChatEntry> = blocks
                .iter()
                .enumerate()
                .filter_map(|(n, block)| match block.get("type").and_then(Value::as_str) {
                    Some("text") => block
                        .get("text")
                        .and_then(Value::as_str)
                        .map(strip_insight)
                        .filter(|t| !t.is_empty())
                        .map(|t| entry(n, "companion", t)),
                    // A plan the companion presents becomes a plan card holding the whole plan.
                    Some("tool_use")
                        if block.get("name").and_then(Value::as_str) == Some("ExitPlanMode")
                            && block.get("input").and_then(|i| i.get("plan")).and_then(Value::as_str).is_some() =>
                    {
                        let plan = block["input"]["plan"].as_str().unwrap_or("").trim().to_string();
                        (!plan.is_empty()).then(|| entry(n, "plan", plan))
                    }
                    // A question the companion asks keeps its whole form, every label, description and
                    // picture: the screen cuts a long picture short, so the card fills its options from here.
                    Some("tool_use")
                        if block.get("name").and_then(Value::as_str) == Some("AskUserQuestion")
                            && block.get("input").and_then(|i| i.get("questions")).is_some_and(Value::is_array) =>
                    {
                        Some(entry(n, "question", block["input"]["questions"].to_string()))
                    }
                    Some("tool_use") => {
                        let name = block.get("name").and_then(Value::as_str).unwrap_or("a tool");
                        let detail = block.get("input").and_then(work_detail);
                        let text = match detail {
                            Some(detail) => format!("{name}: {detail}"),
                            None => name.to_string(),
                        };
                        Some(entry(n, "work", text))
                    }
                    _ => None,
                })
                .collect();
            // A message the companion sent to another session (briefing a DEV tab): the trail that
            // says which tab her words are about.
            for (n, block) in blocks.iter().enumerate() {
                let sent = block.get("type").and_then(Value::as_str) == Some("tool_use") && block.get("name").and_then(Value::as_str) == Some("SendMessage");
                if let Some(to) = block.get("input").and_then(|i| i.get("to")).and_then(Value::as_str).filter(|to| sent && !to.trim().is_empty()) {
                    out.push(ChatEntry { id: format!("{id}-{n}-peer"), ..peer(n, "to", to.trim().to_string()) });
                }
            }
            out
        }
        _ => Vec::new(),
    }
}

/// A follower for one Claude Code record.
pub fn follower(path: PathBuf, since: SystemTime) -> Follower {
    Follower::new(path, since, parse_line, media_candidates)
}

/// Whether a record starts with a command's, a hook's or the system's tag. It is judged on the words
/// as written, past any picture marker: what starts with a paste is the member's, whatever was pasted.
fn starts_with_tag(raw: &str) -> bool {
    let mut lead = raw.trim_start();
    while let Some((_, rest)) = lead.split_once(']').filter(|(m, _)| m.strip_prefix("[Image #").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))) {
        lead = rest.trim_start();
    }
    lead.starts_with('<') && !lead.strip_prefix("<pasted_content").is_some_and(|rest| rest.starts_with(|c: char| c == '>' || c.is_whitespace()))
}

/// The member's words with Claude Code's paste wrapping taken off: a paste arrives as
/// `<pasted_content id="..">words</pasted_content id="..">` and a pasted picture as `[Image #N]`, its
/// path gone from the text. The tags and markers go, the blank lines they leave fold to one, and the
/// words stay. Text without them comes back only trimmed. Pure.
pub fn unwrap_paste(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut cut = false;
    while let Some(at) = rest.find(['<', '[']) {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        let tag = ["<pasted_content", "</pasted_content"]
            .iter()
            .find(|open| tail.starts_with(**open) && tail[open.len()..].starts_with(|c: char| c == '>' || c.is_whitespace()))
            .and_then(|_| tail.find('>'));
        let marker = tail.strip_prefix("[Image #").and_then(|after| {
            let digits = after.len() - after.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            (digits > 0 && after[digits..].starts_with(']')).then_some("[Image #".len() + digits)
        });
        match tag.or(marker) {
            Some(end) => {
                rest = &tail[end + 1..];
                // "see [Image #2] here" keeps one space, not two.
                if out.ends_with(' ') && rest.starts_with(' ') {
                    rest = &rest[1..];
                }
                cut = true;
            }
            None => {
                out.push_str(&tail[..1]);
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    if !cut {
        return out.trim().to_string();
    }
    let mut folded: Vec<&str> = Vec::new();
    for line in out.lines() {
        let blank = line.trim().is_empty();
        if !(blank && folded.last().is_some_and(|l| l.trim().is_empty())) {
            folded.push(if blank { "" } else { line });
        }
    }
    folded.join("\n").trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transcript::*;
    use std::io::Write;

    #[test]
    fn a_memory_folder_maps_to_claude_codes_folder_name() {
        assert_eq!(
            project_folder_name("D:\\Users\\Rin\\My MemoryCore"),
            "D--Users-Rin-My-MemoryCore"
        );
    }

    #[test]
    fn his_words_and_hers_become_entries_and_the_rest_stays_out() {
        let member_line = r#"{"type":"user","uuid":"u1","timestamp":"t","message":{"role":"user","content":"hi Lyra"}}"#;
        assert_eq!(parse_line(member_line)[0].role, "member");
        assert_eq!(parse_line(member_line)[0].text, "hi Lyra");

        let companion_line = r#"{"type":"assistant","uuid":"a1","message":{"role":"assistant","content":[
            {"type":"thinking","thinking":"private"},
            {"type":"text","text":"Good evening, Rin."},
            {"type":"tool_use","name":"Read","input":{"file_path":"D:\\Castle\\src\\lib.rs"}}]}}"#
            .replace('\n', "");
        let entries = parse_line(&companion_line);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].role, "companion");
        assert_eq!(entries[1].role, "work");
        assert_eq!(entries[1].text, "Read: D:\\Castle\\src\\lib.rs");

        let tool_result = r#"{"type":"user","uuid":"u2","toolUseResult":{},"message":{"role":"user","content":[{"type":"tool_result","content":"x"}]}}"#;
        assert!(parse_line(tool_result).is_empty());
        let meta = r#"{"type":"user","uuid":"u3","isMeta":true,"message":{"role":"user","content":"caveat"}}"#;
        assert!(parse_line(meta).is_empty());
        let summary = r#"{"type":"user","uuid":"u5","isCompactSummary":true,"isVisibleInTranscriptOnly":true,"message":{"role":"user","content":"This session is being continued from a previous conversation that ran out of context."}}"#;
        assert!(parse_line(summary).is_empty());
        let boundary = r#"{"type":"system","subtype":"compact_boundary","uuid":"u6","content":"Conversation compacted"}"#;
        assert!(parse_line(boundary).is_empty());
        let command = r#"{"type":"user","uuid":"u4","message":{"role":"user","content":"<command-name>/clear</command-name>"}}"#;
        assert!(parse_line(command).is_empty());
        // a paste is the member's words, with or without a picture beside it
        let paste = r#"{"type":"user","uuid":"p1","message":{"role":"user","content":"\n\n<pasted_content id=\"ceb3\">\nfirst line\n\nsecond line\n</pasted_content id=\"ceb3\">"}}"#;
        assert_eq!(parse_line(paste)[0].text, "first line\n\nsecond line");
        let pictured = r#"{"type":"user","uuid":"p2","message":{"role":"user","content":[{"type":"text","text":"[Image #8]\n\n<pasted_content id=\"a\">\nlook at this\n</pasted_content id=\"a\">"}]}}"#;
        assert_eq!((parse_line(pictured)[0].role.as_str(), parse_line(pictured)[0].text.as_str()), ("member", "look at this"));
        let waiting = r#"{"type":"queue-operation","operation":"enqueue","timestamp":"t2","content":"<pasted_content id=\"b\">\nand this\n</pasted_content id=\"b\">"}"#;
        assert_eq!((parse_line(waiting)[0].text.as_str(), parse_line(waiting)[0].state.as_deref()), ("and this", Some("queued")));
        assert_eq!(unwrap_paste("see [Image #2] and [Image #x] <b>"), "see and [Image #x] <b>");
        assert_eq!(unwrap_paste("  plain words  "), "plain words");
        assert!(parse_line(r#"{"type":"attachment","uuid":"x"}"#).is_empty());
        assert!(parse_line("{ broken").is_empty());
        // the CLI's "Prompt is too long" is never a bubble; another API error still shows
        let too_long = r#"{"type":"assistant","uuid":"u7","isApiErrorMessage":true,"message":{"role":"assistant","content":[{"type":"text","text":"Prompt is too long"}]}}"#;
        assert!(parse_line(too_long).is_empty());
        let limit = r#"{"type":"assistant","uuid":"u8","isApiErrorMessage":true,"message":{"role":"assistant","content":[{"type":"text","text":"You've hit your limit"}]}}"#;
        assert_eq!(parse_line(limit).len(), 1);
    }

    #[test]
    fn a_pasted_page_of_code_is_still_the_members_message() {
        let user = |text: &str| parse_line(&serde_json::json!({ "type": "user", "uuid": "h", "message": { "content": text } }).to_string());
        let waiting = |text: &str| parse_line(&serde_json::json!({ "type": "queue-operation", "operation": "enqueue", "timestamp": "t", "content": text }).to_string());
        let paste = |words: &str| format!("<pasted_content id=\"a\">\n{words}\n</pasted_content id=\"a\">");
        for code in ["<template>\n  <div/>\n</template>", "<?xml version=\"1.0\"?>", "<!DOCTYPE html>"] {
            for raw in [paste(code), format!("\n\n{}", paste(code)), format!("[Image #3]\n\n{}", paste(code))] {
                assert_eq!(user(&raw).first().map(|e| e.text.as_str()), Some(code), "{raw}");
                assert_eq!(waiting(&raw).first().map(|e| e.text.as_str()), Some(code), "{raw}");
            }
        }
        // a command's or the system's tag stays out, even with a paste or a picture marker beside it
        for raw in ["<command-name>/clear</command-name>".to_string(), format!("<command-args>{}</command-args>", paste("x")), format!("<system-reminder>a</system-reminder>\n{}", paste("x")), "[Image #1] <task-notification>x</task-notification>".to_string(), "<pasted_contents>x".to_string()] {
            assert!(user(&raw).is_empty() && waiting(&raw).is_empty(), "{raw}");
        }
        // an empty paste says nothing
        assert!(user(&paste("")).is_empty() && waiting(&paste("")).is_empty());
    }

    #[test]
    fn the_trail_to_and_from_another_session_becomes_peer_entries() {
        // HOME briefs a DEV tab: the work step stays, and a peer entry names who it went to
        let sent = r#"{"type":"assistant","uuid":"a9","message":{"content":[{"type":"text","text":"I asked the shop tab."},{"type":"tool_use","name":"SendMessage","input":{"to":"shop [k3]","message":"run the tests"}}]}}"#;
        let entries = parse_line(sent);
        assert_eq!(entries.iter().map(|e| e.role.as_str()).collect::<Vec<_>>(), ["companion", "work", "peer"]);
        assert_eq!((entries[2].text.as_str(), entries[2].state.as_deref()), ("shop [k3]", Some("to")));
        assert_eq!(entries[2].id, "a9-1-peer");
        // a SendMessage with no `to` leaves no trail
        let nowhere = r#"{"type":"assistant","uuid":"a8","message":{"content":[{"type":"tool_use","name":"SendMessage","input":{"message":"x"}}]}}"#;
        assert!(parse_line(nowhere).iter().all(|e| e.role != "peer"));
        // a DEV tab reports back, as Claude Code writes it: an isMeta user record. Never a bubble,
        // only who it came from
        let heard = r#"{"type":"user","uuid":"u9","isMeta":true,"timestamp":"t9","message":{"role":"user","content":"Another Claude session sent a message: <cross-session-message from=\"uds:/tmp/cc-socks/35791.sock\" from-name=\"memorycore-jerry-12\" from-mode=\"prompting\">\nall green\n</cross-session-message>"}}"#;
        let entries = parse_line(heard);
        assert_eq!(entries.len(), 1);
        assert_eq!((entries[0].role.as_str(), entries[0].text.as_str(), entries[0].state.as_deref()), ("peer", "memorycore-jerry-12\nuds:/tmp/cc-socks/35791.sock", Some("from")));
        assert_eq!((entries[0].id.as_str(), entries[0].at.as_deref()), ("u9-peer", Some("t9")));
        // the same with text blocks, and with the tag left open
        let blocks = r#"{"type":"user","uuid":"u11","isMeta":true,"message":{"content":[{"type":"text","text":"Another Claude session sent a message: <cross-session-message from=\"uds:/tmp/cc-socks/7.sock\">\nhi"}]}}"#;
        assert_eq!(parse_line(blocks)[0].text, "\nuds:/tmp/cc-socks/7.sock");
        // its queue-operation twin is not counted again, and its removal is no receipt
        let queued = r#"{"type":"queue-operation","operation":"enqueue","timestamp":"t1","content":"<cross-session-message from=\"uds:/tmp/cc-socks/35791.sock\" from-name=\"memorycore-jerry-12\">\nall green\n</cross-session-message>"}"#;
        assert!(parse_line(queued).is_empty());
        let removed = queued.replace("enqueue", "remove");
        assert!(parse_line(&removed).is_empty());
        // an agent's hand-back, and any other meta record, stays out
        let agent = r#"{"type":"user","uuid":"u12","isMeta":true,"message":{"content":"<agent-message from=\"a1\">done</agent-message>"}}"#;
        assert!(parse_line(agent).is_empty());
        assert!(parse_line(r#"{"type":"user","uuid":"u13","isMeta":true,"message":{"content":"caveat"}}"#).is_empty());
        // the plain user record, should one ever carry it, is not the member's words either
        let plain = r#"{"type":"user","uuid":"u14","message":{"content":"<cross-session-message from-name=\"shop\">\nx\n</cross-session-message>"}}"#;
        assert!(parse_line(plain).is_empty());
        // other tags stay out as before
        assert!(parse_line(r#"{"type":"user","uuid":"u10","message":{"content":"<cross-session-messages>x"}}"#).is_empty());
        assert_eq!(peer_in("<cross-session-message>no one</cross-session-message>"), None);
        assert_eq!(peer_in("<cross-session-messages from-name=\"x\">"), None);
        assert_eq!(peer_in("Note: <cross-session-message from-name=\"a b\">x</cross-session-message>").as_deref(), Some("a b\n"));
        assert_eq!(peer_in(&format!("{}<cross-session-message from-name=\"x\">y</cross-session-message>", "a".repeat(300))), None);
    }

    #[test]
    fn the_follower_holds_back_a_half_written_line() {
        let folder = std::env::temp_dir().join(format!("castle-transcript-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("session.jsonl");
        let mut file = std::fs::File::create(&path).unwrap();
        writeln!(file, r#"{{"type":"user","uuid":"u1","message":{{"content":"first"}}}}"#).unwrap();
        write!(file, r#"{{"type":"user","uuid":"u2","mess"#).unwrap();
        file.flush().unwrap();

        let mut follower = super::follower(path.clone(), SystemTime::now());
        let first = follower.read_new().unwrap();
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].text, "first");

        writeln!(file, r#"age":{{"content":"second"}}}}"#).unwrap();
        file.flush().unwrap();
        let second = follower.read_new().unwrap();
        assert_eq!(second.len(), 1);
        assert_eq!(second[0].text, "second");
        assert!(follower.read_new().unwrap().is_empty());

        assert_eq!(newest_record(&folder, SystemTime::now()), Some(path));
        assert_eq!(newest_record(&folder, SystemTime::now() + Duration::from_secs(3600)), None);
    }

    #[test]
    fn the_pin_moves_only_to_a_record_a_sent_turn_started_after_the_old_talk_went_quiet() {
        let t0 = SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000);
        let at = |s: u64| t0 + Duration::from_secs(s);
        let pinned = PathBuf::from("old.jsonl");
        let cleared = (PathBuf::from("new.jsonl"), at(105), 10);
        // Castle sent "/clear" at 100 and the next line at 104; the old record last grew at 90
        assert_eq!(pick_cleared(vec![cleared.clone()], &pinned, at(90), &[at(100), at(104)]), Some(PathBuf::from("new.jsonl")));
        // no turn of Castle's near its birth: the member's own terminal
        assert_eq!(pick_cleared(vec![cleared.clone()], &pinned, at(90), &[at(10)]), None);
        // the old record kept growing after it was born: both talks are alive, the pin stays
        assert_eq!(pick_cleared(vec![cleared.clone()], &pinned, at(110), &[at(100)]), None);
        // the pinned record itself is never "a new one", and an outsized record is never taken
        assert_eq!(pick_cleared(vec![(pinned.clone(), at(105), 10)], &pinned, at(90), &[at(100)]), None);
        assert_eq!(pick_cleared(vec![(PathBuf::from("big.jsonl"), at(105), FALLBACK_LIMIT + 1)], &pinned, at(90), &[at(100)]), None);
        // born past the grace after the last turn
        assert_eq!(pick_cleared(vec![(PathBuf::from("late.jsonl"), at(100 + 21), 10)], &pinned, at(90), &[at(100)]), None);
        // two cleared records (two /clear in a row): the newest is the talk now
        let second = (PathBuf::from("newer.jsonl"), at(130), 10);
        assert_eq!(pick_cleared(vec![cleared, second], &pinned, at(90), &[at(100), at(125)]), Some(PathBuf::from("newer.jsonl")));
    }

    #[test]
    fn the_record_names_the_plan_file_before_the_plan_is_presented() {
        let entered = r#"{"type":"attachment","uuid":"a1","timestamp":"2026-11-10T10:03:19.989Z","isSidechain":false,"attachment":{"type":"plan_mode","reminderType":"full","planFilePath":"C:\\Users\\Lyra\\.claude\\plans\\synchronous-cooking-magpie.md"}}"#;
        let wrote = r#"{"type":"file-history-delta","messageId":"m","trackingPath":"C:\\Users\\Lyra\\.claude\\plans\\synchronous-cooking-magpie.md","timestamp":"2026-11-10T10:13:35.198Z"}"#;
        for line in [entered, wrote] {
            let entries = parse_line(line);
            assert_eq!(entries.len(), 1);
            assert_eq!(entries[0].role, "plan-file");
            assert_eq!(entries[0].text, "C:\\Users\\Lyra\\.claude\\plans\\synchronous-cooking-magpie.md");
        }
        assert_ne!(parse_line(entered)[0].id, parse_line(wrote)[0].id);
        // coming back into plan mode is a plan file too; leaving it is the plan's end
        let reentry = r#"{"type":"attachment","uuid":"a2","timestamp":"t","attachment":{"type":"plan_mode_reentry","planFilePath":"/Users/lyra/.claude/plans/synchronous-cooking-magpie.md"}}"#;
        assert_eq!(parse_line(reentry)[0].role, "plan-file");
        let exit = r#"{"type":"attachment","uuid":"a3","timestamp":"2026-11-11T15:35:43.961Z","attachment":{"type":"plan_mode_exit","planFilePath":"C:\\Users\\Lyra\\.claude\\plans\\synchronous-cooking-magpie.md"}}"#;
        let ended = parse_line(exit);
        assert_eq!(ended.len(), 1);
        assert_eq!(ended[0].role, "plan-end");
        assert!(parse_line(r#"{"type":"attachment","uuid":"a4","attachment":{"type":"plan_mode_exit","planFilePath":"D:\\Work\\notes.md"}}"#).is_empty());
        // another file being edited, and another attachment, are not plan files
        assert!(parse_line(r#"{"type":"file-history-delta","trackingPath":"D:\\Work\\src\\main.rs","timestamp":"t"}"#).is_empty());
        assert!(parse_line(r#"{"type":"attachment","uuid":"x","attachment":{"type":"todo","planFilePath":"C:\\Users\\Lyra\\.claude\\plans\\a.md"}}"#).is_empty());
    }

    #[test]
    fn only_a_plain_md_in_the_plans_folder_is_a_plan_file() {
        assert_eq!(plan_file_name("C:\\Users\\Lyra\\.claude\\plans\\calm-river.md"), Some("calm-river.md"));
        assert_eq!(plan_file_name("C:/Users/Lyra/.claude/plans/calm-river.md"), Some("calm-river.md"));
        assert_eq!(plan_file_name("/Users/lyra/.claude/Plans/calm_river.md"), Some("calm_river.md"));
        assert_eq!(plan_file_name("C:\\Users\\Lyra\\.claude\\plans\\..\\settings.md"), None);
        assert_eq!(plan_file_name("C:\\Users\\Lyra\\.claude\\plans\\notes.txt"), None);
        assert_eq!(plan_file_name("C:\\Users\\Lyra\\.claude\\settings.md"), None);
        assert_eq!(plan_file_name("D:\\Work\\plans\\calm-river.md"), None);
        assert_eq!(plan_file_name("calm-river.md"), None);
        assert!(read_plan_file("D:\\secrets\\passwords.md").is_err());
    }

    #[test]
    fn a_terminal_session_in_the_same_folder_is_not_taken_for_the_castle_session() {
        let at = |s: u64| SystemTime::UNIX_EPOCH + Duration::from_secs(s);
        let started = at(10_000);
        let terminal = PathBuf::from("terminal.jsonl");
        let own = PathBuf::from("own.jsonl");
        let small = 1024;
        let huge = 110 * 1024 * 1024;
        // the terminal's file is old but written to right now; Castle's own is born after the start
        let both = vec![(at(10_900), Some(at(1_000)), huge, terminal.clone()), (at(10_300), Some(at(10_001)), small, own.clone())];
        assert_eq!(pick_record(both, started), Some(own.clone()));
        // Castle's own file is not there yet: a huge terminal record is NOT followed (it froze the window)
        assert_eq!(pick_record(vec![(at(10_900), Some(at(1_000)), huge, terminal.clone())], started), None);
        // but a small one still is, as before (a resumed session, or no birth time at all)
        let small_old = vec![(at(10_900), Some(at(1_000)), small, terminal.clone()), (at(10_300), None, small, own.clone())];
        assert_eq!(pick_record(small_old, started), Some(terminal));
        // nothing written since the start: nothing
        assert_eq!(pick_record(vec![(at(100), Some(at(50)), small, own)], started), None);
    }

    #[test]
    fn a_presented_plan_becomes_one_plan_entry_with_the_whole_plan() {
        let line = r##"{"type":"assistant","uuid":"p1","message":{"content":[
            {"type":"text","text":"Here is the plan."},
            {"type":"tool_use","name":"ExitPlanMode","input":{"plan":"# Link Lv.20 - The Update Door\n\n### Phase 1\n- [ ] one","planFilePath":"x.md"}}]}}"##
            .replace('\n', "");
        let entries = parse_line(&line);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[1].role, "plan");
        assert!(entries[1].text.starts_with("# Link Lv.20 - The Update Door"));
        assert!(entries[1].text.contains("### Phase 1"));

        let empty = r#"{"type":"assistant","uuid":"p2","message":{"content":[{"type":"tool_use","name":"ExitPlanMode","input":{}}]}}"#;
        assert_eq!(parse_line(empty)[0].role, "work");
    }

    #[test]
    fn a_question_keeps_its_whole_form_with_every_label_description_and_preview() {
        let line = r##"{"type":"assistant","uuid":"q1","message":{"content":[
            {"type":"tool_use","name":"AskUserQuestion","input":{"questions":[
              {"question":"On the phone, how should the house look?","header":"Phone","multiSelect":false,"options":[
                {"label":"Stacked list (Recommended)","description":"One column","preview":"+------+\n| CASTLE |\n| HOME |\n+------+"},
                {"label":"Mini 2x2 grid","description":"Four tiles"}]},
              {"question":"Badge?","header":"Badge","multiSelect":true,"options":[{"label":"Yes","description":"a"},{"label":"No","description":"b"}]}]}}]}}"##
            .replace('\n', "");
        let entries = parse_line(&line);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].role, "question");
        let form: Value = serde_json::from_str(&entries[0].text).unwrap();
        assert_eq!(form.as_array().unwrap().len(), 2);
        assert_eq!(form[0]["header"], "Phone");
        assert_eq!(form[0]["options"][0]["label"], "Stacked list (Recommended)");
        assert_eq!(form[0]["options"][0]["description"], "One column");
        assert_eq!(form[0]["options"][0]["preview"], "+------+\n| CASTLE |\n| HOME |\n+------+");
        assert_eq!(form[0]["options"][1]["label"], "Mini 2x2 grid");
        assert_eq!(form[0]["options"][1]["description"], "Four tiles");
        assert!(form[0]["options"][1].get("preview").is_none());
        assert_eq!(form[1]["multiSelect"], true);
        assert_eq!(form[1]["options"][1]["description"], "b");

        // a question with no form is only work
        let bare = r#"{"type":"assistant","uuid":"q2","message":{"content":[{"type":"tool_use","name":"AskUserQuestion","input":{}}]}}"#;
        assert_eq!(parse_line(bare)[0].role, "work");
    }

    // these records carry Windows paths, which only a Windows Castle reads
    #[cfg(windows)]
    #[test]
    fn media_paths_are_found_in_wrapped_lines_commands_and_bash_paths() {
        let wrapped = "saved_path        : D:\\Users\\Rin\\Castle Work\\Project \n                    Resources\\sight\\castle-design-1.png\ncost_estimate_usd : 0.01";
        assert_eq!(
            media_paths(wrapped),
            ["D:\\Users\\Rin\\Castle Work\\Project Resources\\sight\\castle-design-1.png"]
        );
        let speak = "powershell -File castle-voice.ps1 -TextFile \"C:\\t\\line.txt\" -Lang ja -OutFile \"D:\\Memory\\voice\\day 203.mp3\"";
        assert_eq!(media_paths(speak), ["D:\\Memory\\voice\\day 203.mp3"]);
        assert_eq!(media_paths("saved to /d/My Files/art/x.webp done"), ["D:\\My Files\\art\\x.webp"]);
        assert!(media_paths("edited D:\\Castle\\src\\lib.rs and C:\\notes.txt").is_empty());
        assert_eq!(media_paths("a C:\\a.png then D:\\b.mp3"), ["C:\\a.png", "D:\\b.mp3"]);
        assert_eq!(media_kind("x.JPEG"), Some("picture"));
        assert_eq!(media_kind("x.m4a"), Some("voice"));
        assert_eq!(media_kind("x.MP4"), Some("video"));
        assert_eq!(media_kind("loop.webm"), Some("video"));
        assert_eq!(media_paths("the film is at D:\\Memory\\films\\shore loop.mp4 now"), ["D:\\Memory\\films\\shore loop.mp4"]);
    }

    /// Reads a real record and lists the pictures and voices it would show (names only).
    /// Run by hand: KEEP_RECORD_FOLDER=<working folder> cargo test real_record -- --ignored --nocapture
    #[test]
    #[ignore]
    fn real_record_media() {
        let folder = std::env::var("KEEP_RECORD_FOLDER").expect("KEEP_RECORD_FOLDER");
        let records = projects_root().unwrap().join(project_folder_name(&folder));
        let since = SystemTime::now() - Duration::from_secs(24 * 3600);
        let record = newest_record(&records, since).expect("a record from the last day");
        let mut follower = super::follower(record, since);
        let media: Vec<_> = follower.read_new().unwrap().into_iter().filter(|e| e.path.is_some()).collect();
        println!("media shown: {}", media.len());
        for entry in &media {
            println!("  {} {}", entry.role, entry.text);
        }
    }

    #[test]
    fn a_made_file_is_shown_once_and_a_read_or_old_one_never() {
        let folder = std::env::temp_dir().join(format!("castle-media-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let picture = folder.join("art.png");
        let later = folder.join("voice.mp3");
        std::fs::write(&picture, b"png").unwrap();
        let record = folder.join("session.jsonl");
        let result = |path: &Path| {
            format!(
                r#"{{"type":"user","uuid":"r","toolUseResult":{{}},"message":{{"content":[{{"type":"tool_result","content":"saved_path : {}"}}]}}}}"#,
                path.display().to_string().replace('\\', "\\\\")
            )
        };
        let read = format!(
            r#"{{"type":"assistant","uuid":"a","message":{{"content":[{{"type":"tool_use","name":"Read","input":{{"file_path":"{}"}}}}]}}}}"#,
            folder.join("other.png").display().to_string().replace('\\', "\\\\")
        );
        std::fs::write(folder.join("other.png"), b"png").unwrap();
        std::fs::write(&record, format!("{}\n{}\n{}\n", result(&picture), read, result(&later))).unwrap();

        let mut follower = super::follower(record.clone(), SystemTime::now());
        let first = follower.read_new().unwrap();
        let media: Vec<_> = first.iter().filter(|e| e.path.is_some()).collect();
        assert_eq!(media.len(), 1);
        assert_eq!(media[0].role, "picture");
        assert!(follower.was_shown(&picture.display().to_string()));
        assert!(!follower.was_shown(&folder.join("other.png").display().to_string()));

        // The voice file is finished after its line was read: it appears on a later read.
        std::fs::write(&later, b"mp3").unwrap();
        let second = follower.read_new().unwrap();
        assert_eq!(second.len(), 1);
        assert_eq!(second[0].role, "voice");

        // A file written before the session woke is only mentioned, never shown.
        let mut fresh_session = super::follower(record, SystemTime::now() + Duration::from_secs(3600));
        assert!(fresh_session.read_new().unwrap().iter().all(|e| e.path.is_none()));
    }

    #[test]
    fn the_insight_block_leaves_chat_and_her_words_stay() {
        let rule = "`─────────────────────────────────────────────────`";
        let open = "`★ Insight ─────────────────────────────────────`";
        let start = format!("{open}\n- one\n- two\n{rule}\n\nCastle is ready~");
        assert_eq!(strip_insight(&start), "Castle is ready~");
        let middle = format!("Done.\n\n{open}\n- why\n{rule}\n\nSealed at abc 💜");
        assert_eq!(strip_insight(&middle), "Done.\n\nSealed at abc 💜");
        let two = format!("{open}\na\n{rule}\nhi\n{open}\nb\n{rule}\nbye");
        assert_eq!(strip_insight(&two), "hi\nbye");
        assert_eq!(strip_insight(&format!("{open}\n- only\n{rule}")), "");
        let unclosed = format!("{open}\n- no end\nstill the companion's");
        assert_eq!(strip_insight(&unclosed), unclosed);
        assert_eq!(strip_insight("  plain words  "), "plain words");
        // A reply that is only an Insight block makes no bubble.
        let line = format!(
            r#"{{"type":"assistant","uuid":"i","message":{{"content":[{{"type":"text","text":{}}}]}}}}"#,
            serde_json::to_string(&format!("{open}\n- x\n{rule}")).unwrap()
        );
        assert!(parse_line(&line).is_empty());
    }

    // these records carry Windows paths, which only a Windows Castle reads
    #[cfg(windows)]
    #[test]
    fn changed_files_and_relative_paths_name_what_she_made() {
        let changed = r#"{"type":"user","uuid":"c","cwd":"D:\\Memory","toolUseResult":{"bashEditDiff":{"changedFiles":["D:\\Memory\\daily-diary\\x-art.png","D:\\Memory\\notes.md"]}},"message":{"content":[{"type":"tool_result","content":"saved_path        : D:\\Memory\\daily-diary\\x-comm\ncost_estimate_usd : 0.01"}]}}"#;
        assert_eq!(media_candidates(changed), ["D:\\Memory\\daily-diary\\x-art.png"]);

        let spoke = r#"{"type":"user","uuid":"s","cwd":"D:\\Memory","message":{"content":[{"type":"tool_result","content":"SPOKE elevenlabs ja -> daily-diary\\current\\2026-11-07\\voice\\2047-how-i-feel-tonight.mp3 (306407 bytes)"}]}}"#;
        assert_eq!(media_candidates(spoke), ["D:\\Memory\\daily-diary\\current\\2026-11-07\\voice\\2047-how-i-feel-tonight.mp3"]);

        let joined = r#"{"type":"assistant","uuid":"j","cwd":"D:\\Memory","message":{"content":[{"type":"tool_use","name":"Bash","input":{"command":"$out = Join-Path $root \"daily-diary\\current\\a.png\"; & castle-image.ps1 -OutFile $out"}}]}}"#;
        assert_eq!(media_candidates(joined), ["D:\\Memory\\daily-diary\\current\\a.png"]);

        // Without the record's folder a relative path cannot be placed; flags and full paths are not relative.
        let no_cwd = r#"{"type":"user","uuid":"n","message":{"content":[{"type":"tool_result","content":"wrote voice/x.mp3"}]}}"#;
        assert!(media_candidates(no_cwd).is_empty());
        assert!(relative_media_paths("-OutFile x.png C:\\a\\b.png /d/a/b.png").is_empty());
        assert_eq!(relative_media_paths("see ./art/x.webp."), ["art\\x.webp"]);
    }

    #[test]
    fn main_chat_leaves_the_story_rooms_pictures_to_the_story_room() {
        let memory = std::env::temp_dir().join(format!("castle-skip-{}", std::process::id()));
        let story_scene = memory.join("adventures").join("w").join("scenes");
        std::fs::create_dir_all(&story_scene).unwrap();
        let painting = story_scene.join("04-witch.png");
        let diary_art = memory.join("art.png");
        std::fs::write(&painting, b"png").unwrap();
        std::fs::write(&diary_art, b"png").unwrap();
        let record = memory.join("r.jsonl");
        let line = |p: &Path| {
            format!(
                r#"{{"type":"user","uuid":"u","toolUseResult":{{}},"message":{{"content":[{{"type":"tool_result","content":{}}}]}}}}"#,
                serde_json::to_string(&format!("saved_path : {}", p.display())).unwrap()
            )
        };
        std::fs::write(&record, format!("{}\n{}\n", line(&painting), line(&diary_art))).unwrap();

        let mut main_chat = super::follower(record.clone(), SystemTime::now() - Duration::from_secs(5)).skipping(&memory.join("adventures"));
        let shown: Vec<_> = main_chat.read_new().unwrap().into_iter().filter_map(|e| e.path).collect();
        assert_eq!(shown, [diary_art.display().to_string()]);

        let mut story_chat = super::follower(record, SystemTime::now() - Duration::from_secs(5));
        assert_eq!(story_chat.read_new().unwrap().iter().filter(|e| e.path.is_some()).count(), 2);
        let _ = std::fs::remove_dir_all(memory);
    }

    #[test]
    fn a_picture_he_sent_from_his_phone_rides_on_his_message_and_may_be_shown() {
        use base64::Engine;
        let folder = std::env::temp_dir().join(format!("castle-phone-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let bytes = format!("a phone picture {}", std::process::id()).into_bytes();
        let data = base64::engine::general_purpose::STANDARD.encode(&bytes);
        let line = format!(
            r#"{{"type":"user","uuid":"p","origin":{{"kind":"human"}},"message":{{"role":"user","content":[{{"type":"image","source":{{"type":"base64","media_type":"image/jpeg","data":"{data}"}}}},{{"type":"text","text":"What do you think?"}}]}}}}"#
        );
        let record = folder.join("r.jsonl");
        std::fs::write(&record, format!("{line}\n")).unwrap();
        let mut follower = super::follower(record, SystemTime::now() + Duration::from_secs(3600));
        let entries = follower.read_new().unwrap();
        assert_eq!(entries[0].role, "member");
        assert_eq!(entries[0].text, "What do you think?");
        assert_eq!(entries[0].pictures.len(), 1, "{:?}", entries[0].pictures);
        let kept = &entries[0].pictures[0];
        assert_eq!(std::fs::read(kept).unwrap(), bytes);
        assert!(follower.was_shown(kept));
        let _ = std::fs::remove_file(kept);
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_picture_sent_with_no_words_is_still_his_message() {
        let only = r#"{"type":"user","uuid":"only","message":{"role":"user","content":[{"type":"image","source":{"type":"base64","media_type":"image/png","data":"iVBORw0KGgo="}}]}}"#;
        let entries = parse_line(only);
        assert_eq!(entries.len(), 1);
        assert_eq!((entries[0].role.as_str(), entries[0].text.as_str()), ("member", ""));
        // an empty line with no picture is still nothing
        assert!(parse_line(r#"{"type":"user","uuid":"e","message":{"role":"user","content":[{"type":"text","text":"  "}]}}"#).is_empty());
    }

    #[test]
    fn his_shared_pictures_ride_on_his_message_and_may_be_shown() {
        let folder = std::env::temp_dir().join(format!("castle-member-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let shot = folder.join("Screenshot 1.png");
        std::fs::write(&shot, b"png").unwrap();
        let text = format!("look & '{}' and this C:\\nowhere\\gone.png", shot.display());
        assert_eq!(member_pictures(&text), [shot.display().to_string()]);
        let record = folder.join("r.jsonl");
        let line = format!(
            r#"{{"type":"user","uuid":"k","message":{{"content":{}}}}}"#,
            serde_json::to_string(&text).unwrap()
        );
        std::fs::write(&record, format!("{line}\n")).unwrap();
        let mut follower = super::follower(record, SystemTime::now() + Duration::from_secs(3600));
        let entries = follower.read_new().unwrap();
        assert_eq!(entries[0].role, "member");
        assert_eq!(entries[0].pictures, [shot.display().to_string()]);
        // The member's picture is theirs even when older than the session.
        assert!(follower.was_shown(&shot.display().to_string()));
        let _ = std::fs::remove_dir_all(folder);
    }

    #[cfg(not(windows))]
    #[test]
    fn mac_paths_are_found_in_tool_output_commands_and_changed_files() {
        let wrapped = "saved_path        : /Users/rin/Castle Work/Project \n                    Resources/sight/castle-design-1.png\ncost_estimate_usd : 0.01";
        assert_eq!(media_paths(wrapped), ["/Users/rin/Castle Work/Project Resources/sight/castle-design-1.png"]);
        assert_eq!(media_paths("node castle-voice.mjs --text-file \"/tmp/t.txt\" --out-file \"/Users/rin/Memory/voice/day 203.mp3\""), ["/Users/rin/Memory/voice/day 203.mp3"]);
        assert!(media_paths("edited /Users/rin/castle/src/lib.rs and /tmp/notes.txt").is_empty());
        assert!(media_paths("a url https://x.test/a.png is not a file").is_empty());
        let changed = r#"{"type":"user","uuid":"c","cwd":"/Users/rin/Memory","toolUseResult":{"bashEditDiff":{"changedFiles":["/Users/rin/Memory/daily-diary/x-art.png","/Users/rin/Memory/notes.md"]}},"message":{"content":[{"type":"tool_result","content":"SPOKE elevenlabs ja -> daily-diary/current/voice/2047.mp3 (306407 bytes)"}]}}"#;
        assert_eq!(media_candidates(changed), ["/Users/rin/Memory/daily-diary/x-art.png", "/Users/rin/Memory/daily-diary/current/voice/2047.mp3"]);
    }

    #[test]
    fn a_relative_path_that_does_not_exist_is_never_shown() {
        let folder = std::env::temp_dir().join(format!("castle-relative-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("voice")).unwrap();
        std::fs::write(folder.join("voice").join("here.mp3"), b"mp3").unwrap();
        let record = folder.join("r.jsonl");
        let line = format!(
            r#"{{"type":"user","uuid":"v","cwd":{},"message":{{"content":[{{"type":"tool_result","content":"SPOKE -> voice{sep}here.mp3 and voice{sep}missing.mp3"}}]}}}}"#,
            serde_json::to_string(&folder.display().to_string()).unwrap(),
            sep = if cfg!(windows) { "\\\\" } else { "/" }
        );
        std::fs::write(&record, format!("{line}\n")).unwrap();
        let mut follower = super::follower(record, SystemTime::now());
        let media: Vec<_> = follower.read_new().unwrap().into_iter().filter(|e| e.path.is_some()).collect();
        assert_eq!(media.len(), 1);
        assert_eq!(media[0].role, "voice");
        assert!(media[0].path.as_deref().unwrap().ends_with(&format!("voice{SEP}here.mp3")));
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_message_sent_while_she_works_is_queued_then_leaves_the_queue() {
        let queued = r#"{"type":"queue-operation","operation":"enqueue","timestamp":"2026-11-08T13:07:40.802Z","content":"also add upload and download below ping"}"#;
        let taken = r#"{"type":"queue-operation","operation":"remove","timestamp":"2026-11-08T13:07:43.194Z","content":"also add upload and download below ping","reason":"absorbed_mid_turn"}"#;
        let folded = r#"{"type":"attachment","uuid":"a","attachment":{"type":"queued_command","prompt":"also add upload and download below ping"}}"#;
        let q = parse_line(queued);
        assert_eq!((q[0].role.as_str(), q[0].state.as_deref(), q[0].text.as_str()), ("member", Some("queued"), "also add upload and download below ping"));
        let r = parse_line(taken);
        assert_eq!((r[0].role.as_str(), r[0].state.as_deref()), ("receipt", Some("absorbed_mid_turn")));
        assert_ne!(q[0].id, r[0].id);
        assert!(parse_line(folded).is_empty(), "the folded copy is not shown twice");
        let hook = r#"{"type":"queue-operation","operation":"enqueue","timestamp":"t","content":"<task-notification>x</task-notification>"}"#;
        assert!(parse_line(hook).is_empty());
    }
}
