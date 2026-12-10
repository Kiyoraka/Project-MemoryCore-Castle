//! Answers that arrive after a bridge reply was sent: a companion that started background work
//! ends its turn ("I've started it"), and Claude Code wakes the session again when that work is
//! done. Nobody types that turn, so `send_and_await` has already stopped watching. For a while
//! after each reply, the bridge keeps following the same record and sends the answer of every turn
//! that a finished background task opened, to the chat that asked - approved chats only.
//! Turns the member types (in HOME or from a phone) and messages from other sessions are not sent.

/// How long after a reply the record is followed.
pub const WINDOW: std::time::Duration = std::time::Duration::from_secs(30 * 60);
/// A turn a background task opened just before the window closed may still finish this long after.
pub const GRACE: std::time::Duration = std::time::Duration::from_secs(10 * 60);
/// Quiet this long ends a woken turn (the end-of-turn line is not written for every turn).
pub const QUIET: std::time::Duration = std::time::Duration::from_secs(30);
/// The most answers one reply's watch sends on.
pub const MOST: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Opened {
    #[default]
    Unknown,
    Notice,
    Other,
}

/// What the record says, line by line: the words of each turn a finished background task opened.
#[derive(Debug, Default)]
pub struct Turns {
    opened: Opened,
    said: Option<String>,
    /// Tools called whose results have not come back: quiet then is work, not the end.
    open_tools: usize,
}

impl Turns {
    /// One record line; the answer of a woken turn when this line finishes it.
    pub fn feed(&mut self, line: &str) -> Option<String> {
        let Ok(row) = serde_json::from_str::<serde_json::Value>(line) else { return None };
        match row["type"].as_str() {
            // a line with an origin opens a turn: who opened it decides whether it is sent
            Some("user") => {
                let results = row["message"]["content"].as_array().map_or(0, |c| c.iter().filter(|b| b["type"] == "tool_result").count());
                if results > 0 {
                    self.open_tools = self.open_tools.saturating_sub(results);
                    return None;
                }
                // a prompt with no origin (an older Claude Code) counts as typed; a summary or a
                // reminder line opens nothing
                let kind = match row["origin"]["kind"].as_str() {
                    Some(kind) => kind,
                    None if row["isMeta"] == true || row["isCompactSummary"] == true => return None,
                    None => "human",
                };
                self.open_tools = 0;
                let ended = self.finish();
                self.opened = if kind == "task-notification" { Opened::Notice } else { Opened::Other };
                ended
            }
            Some("assistant") if self.opened == Opened::Notice => {
                self.open_tools += row["message"]["content"].as_array().map_or(0, |c| c.iter().filter(|b| b["type"] == "tool_use").count());
                let words = row["message"]["content"].as_array()?.iter().filter(|b| b["type"] == "text").filter_map(|b| b["text"].as_str()).map(str::trim).filter(|t| !t.is_empty()).last()?;
                self.said = Some(words.to_string());
                None
            }
            Some("system") if row["subtype"] == "turn_duration" => {
                self.open_tools = 0;
                let ended = self.finish();
                self.opened = Opened::Other;
                ended
            }
            _ => None,
        }
    }

    /// The words a woken turn said so far (taken, so they are sent once).
    fn finish(&mut self) -> Option<String> {
        if self.opened == Opened::Notice { self.said.take() } else { None }
    }

    /// The record has been quiet: a woken turn's last words so far, if any.
    pub fn quiet(&mut self) -> Option<String> {
        if self.open_tools > 0 { None } else { self.finish() }
    }

    /// A woken turn is under way (it may still finish after the window).
    pub fn in_woken_turn(&self) -> bool {
        self.opened == Opened::Notice
    }
}

/// Complete lines written to `path` after `from`, and the offset after the last of them (a line
/// still being written is left for the next read).
pub fn new_lines(path: &std::path::Path, from: u64) -> (Vec<String>, u64) {
    read_lines(path, from, 16 * 1024 * 1024)
}

/// `new_lines` reading at most `most` bytes; a line longer than that is passed over.
fn read_lines(path: &std::path::Path, from: u64, most: u64) -> (Vec<String>, u64) {
    use std::io::{Read, Seek, SeekFrom};
    let mut bytes = Vec::new();
    let read = std::fs::File::open(path).and_then(|mut f| {
        f.seek(SeekFrom::Start(from))?;
        f.take(most).read_to_end(&mut bytes)
    });
    if read.is_err() {
        return (Vec::new(), from);
    }
    let Some(last) = bytes.iter().rposition(|&b| b == b'\n') else {
        let skip = if bytes.len() as u64 >= most { bytes.len() as u64 } else { 0 };
        return (Vec::new(), from + skip);
    };
    let lines = String::from_utf8_lossy(&bytes[..last]).split('\n').map(|l| l.trim_end_matches('\r').to_string()).collect();
    (lines, from + last as u64 + 1)
}

/// Whether the watch goes on, `elapsed` after the reply.
pub fn keep_watching(elapsed: std::time::Duration, in_woken_turn: bool) -> bool {
    elapsed <= WINDOW || (in_woken_turn && elapsed <= WINDOW + GRACE)
}

/// A watch starts only for a Claude Code session (Codex records its background work another way)
/// and only when the message came from the chat approved for notices on that bridge.
pub fn should_watch(cli: crate::settings::Cli, approved: Option<&str>, from_chat: &str) -> bool {
    cli == crate::settings::Cli::Claude && approved.is_some_and(|id| id == from_chat)
}

/// The newest watch. One session answers every bridge, so there is one watch: any phone message,
/// on any bridge, ends the one before it (`begin`, called before the message is typed in).
static LATEST: std::sync::Mutex<u64> = std::sync::Mutex::new(0);

/// Ends the watch under way; the number of the next one.
pub fn begin() -> u64 {
    let mut latest = LATEST.lock().unwrap();
    *latest += 1;
    *latest
}

/// A line that is the session's own activity (not a progress or bookkeeping line).
fn activity(line: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(line).is_ok_and(|row| matches!(row["type"].as_str(), Some("user" | "assistant" | "system")))
}

/// Watch `mine` (from `begin`): follows `path` from `from` (where the phone's words were typed in)
/// for the window after a reply sent on `platform` to `chat`, sending
/// each woken turn's answer to that chat while it stays the approved one.
pub fn watch(app: tauri::AppHandle, mine: u64, platform: &'static str, chat: String, path: std::path::PathBuf, from: u64) {
    use std::time::{Duration, Instant};
    std::thread::spawn(move || {
        let started = Instant::now();
        let (mut turns, mut at, mut heard, mut sent) = (Turns::default(), from, Instant::now(), 0);
        loop {
            std::thread::sleep(Duration::from_secs(2));
            if *LATEST.lock().unwrap() != mine {
                return;
            }
            if !keep_watching(started.elapsed(), turns.in_woken_turn()) {
                // the window closed: a woken turn's finished words still go
                if let Some(last) = turns.quiet() {
                    if sent < MOST {
                        let _ = send(&app, platform, &chat, &last);
                    }
                }
                return;
            }
            let (lines, next) = new_lines(&path, at);
            at = next;
            let mut answers: Vec<String> = Vec::new();
            if lines.is_empty() {
                if heard.elapsed() >= QUIET {
                    answers.extend(turns.quiet());
                }
            } else {
                if lines.iter().any(|l| activity(l)) {
                    heard = Instant::now();
                }
                answers.extend(lines.iter().filter_map(|l| turns.feed(l)));
            }
            for answer in answers {
                if sent >= MOST || send(&app, platform, &chat, &answer).is_err() {
                    return;
                }
                sent += 1;
            }
        }
    });
}

/// One answer, in parts, through the bridge's own notice sender (each checks the chat is still the
/// approved one before it sends).
fn send(app: &tauri::AppHandle, platform: &str, chat: &str, text: &str) -> Result<(), String> {
    use tauri::Manager;
    let store = app.state::<crate::settings::SettingsStore>();
    for part in super::notify::parts(&crate::transcript::plain_dev_markers(text)) {
        match platform {
            "telegram" => super::telegram::notify(&store, chat, &part)?,
            "discord" => super::discord::notify(&store, chat, &part)?,
            "whatsapp" => super::whatsapp::notify(app, &store, chat, &part)?,
            _ => return Err("Not a bridge.".into()),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    const NOTICE: &str = r#"{"type":"user","origin":{"kind":"task-notification","producer":"session-task"},"message":{"role":"user","content":"<task-notification>done</task-notification>"}}"#;
    const TYPED: &str = r#"{"type":"user","origin":{"kind":"human"},"message":{"role":"user","content":"hello"}}"#;
    const PEER: &str = r#"{"type":"user","origin":{"kind":"peer"},"isMeta":true,"message":{"role":"user","content":"Another Claude session sent a message"}}"#;
    const TOOL_RESULT: &str = r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"t","content":"ok"}]}}"#;
    const END: &str = r#"{"type":"system","subtype":"turn_duration","durationMs":5}"#;

    fn said(text: &str) -> String {
        serde_json::json!({"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text": text}]}}).to_string()
    }
    fn tool_use() -> String {
        serde_json::json!({"type":"assistant","message":{"role":"assistant","content":[{"type":"tool_use","id":"t","name":"Bash","input":{}}]}}).to_string()
    }

    #[test]
    fn watches_only_a_claude_session_and_only_for_the_approved_chat() {
        use crate::settings::Cli;
        assert!(should_watch(Cli::Claude, Some("123"), "123"));
        assert!(!should_watch(Cli::Codex, Some("123"), "123"), "Codex records background work another way");
        assert!(!should_watch(Cli::Claude, Some("123"), "456"), "a member known by number alone in another chat");
        assert!(!should_watch(Cli::Claude, None, "123"), "no approved chat, nowhere to send");
    }

    #[test]
    fn a_turn_a_finished_task_opened_is_sent_when_it_ends() {
        let mut t = Turns::default();
        assert_eq!(t.feed(NOTICE), None);
        assert!(t.in_woken_turn());
        assert_eq!(t.feed(&said("Let me look.")), None);
        assert_eq!(t.feed(&tool_use()), None);
        assert_eq!(t.feed(TOOL_RESULT), None, "a tool result does not open a turn");
        assert_eq!(t.feed(&said("All 22 passed.")), None);
        assert_eq!(t.feed(END).as_deref(), Some("All 22 passed."), "the last words, not the first");
        assert!(!t.in_woken_turn());
        assert_eq!(t.feed(END), None, "sent once");
    }

    #[test]
    fn typed_turns_and_other_sessions_are_not_sent() {
        let mut t = Turns::default();
        assert_eq!(t.feed(TYPED), None);
        assert_eq!(t.feed(&said("Hi Tuan.")), None);
        assert_eq!(t.feed(END), None);
        assert_eq!(t.quiet(), None);
        assert_eq!(t.feed(PEER), None);
        assert_eq!(t.feed(&said("Noted for the other tab.")), None);
        assert_eq!(t.quiet(), None);
        assert!(!t.in_woken_turn());
    }

    #[test]
    fn the_turn_under_way_when_the_watch_starts_is_not_sent() {
        // the bridge's own turn ended on quiet; its late words are not a woken turn's
        let mut t = Turns::default();
        assert_eq!(t.feed(&said("And one more thing.")), None);
        assert_eq!(t.feed(END), None);
        assert_eq!(t.quiet(), None);
    }

    #[test]
    fn a_woken_turn_ends_on_quiet_or_when_the_next_turn_opens() {
        let mut t = Turns::default();
        t.feed(NOTICE);
        t.feed(&said("Build passed."));
        assert_eq!(t.quiet().as_deref(), Some("Build passed."));
        assert_eq!(t.quiet(), None, "nothing new, nothing sent");
        t.feed(&said("And the tests too."));
        assert_eq!(t.quiet().as_deref(), Some("And the tests too."), "words after a quiet spell in the same turn go too");
        t.feed(NOTICE);
        t.feed(&said("Second job done."));
        assert_eq!(t.feed(TYPED).as_deref(), Some("Second job done."), "the member typing ends the woken turn");
        assert_eq!(t.feed(&said("Answer to the member.")), None);
        assert_eq!(t.quiet(), None);
    }

    #[test]
    fn quiet_while_a_tool_runs_is_not_the_end() {
        let mut t = Turns::default();
        t.feed(NOTICE);
        let working = serde_json::json!({"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"Running the suites."},{"type":"tool_use","id":"t","name":"Bash","input":{}}]}}).to_string();
        t.feed(&working);
        assert_eq!(t.quiet(), None, "a ten-minute test run is quiet, not finished");
        t.feed(TOOL_RESULT);
        t.feed(&said("All green."));
        assert_eq!(t.quiet().as_deref(), Some("All green."));
    }

    #[test]
    fn parallel_tools_keep_the_turn_open_until_every_result_is_back() {
        let mut t = Turns::default();
        t.feed(NOTICE);
        let two = serde_json::json!({"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"Two checks."},{"type":"tool_use","id":"a","name":"Bash","input":{}},{"type":"tool_use","id":"b","name":"Bash","input":{}}]}}).to_string();
        t.feed(&two);
        t.feed(TOOL_RESULT);
        assert_eq!(t.quiet(), None, "one of two results back");
        t.feed(TOOL_RESULT);
        t.feed(&said("Both pass."));
        assert_eq!(t.quiet().as_deref(), Some("Both pass."));
    }

    #[test]
    fn a_prompt_line_without_an_origin_ends_a_woken_turn_and_is_not_sent() {
        let mut t = Turns::default();
        t.feed(NOTICE);
        t.feed(&said("Job done."));
        let old_style = r#"{"type":"user","message":{"role":"user","content":"typed on an older Claude Code"}}"#;
        assert_eq!(t.feed(old_style).as_deref(), Some("Job done."));
        assert_eq!(t.feed(&said("A private answer.")), None);
        assert_eq!(t.quiet(), None);
        let summary = r#"{"type":"user","isCompactSummary":true,"message":{"role":"user","content":"This session is being continued"}}"#;
        let meta = r#"{"type":"user","isMeta":true,"message":{"role":"user","content":"a reminder"}}"#;
        t.feed(NOTICE);
        t.feed(summary);
        t.feed(meta);
        t.feed(&said("Still the woken turn."));
        assert_eq!(t.quiet().as_deref(), Some("Still the woken turn."), "a summary or meta line does not end it");
    }

    #[test]
    fn a_line_too_long_to_read_is_passed_over() {
        use std::io::Write;
        let path = std::env::temp_dir().join(format!("castle-followup-long-{}.jsonl", std::process::id()));
        let mut f = std::fs::File::create(&path).unwrap();
        write!(f, "0123456789abcdef\nnext\n").unwrap();
        f.flush().unwrap();
        let (lines, at) = read_lines(&path, 0, 8);
        assert!(lines.is_empty() && at == 8, "an endless line is skipped, never waited on");
        assert_eq!(read_lines(&path, at, 8).1, 16);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_woken_turn_with_no_words_sends_nothing() {
        let mut t = Turns::default();
        t.feed(NOTICE);
        t.feed(&tool_use());
        t.feed(&said("   "));
        assert_eq!(t.feed(END), None);
        assert_eq!(t.feed("not json"), None, "a broken line is passed over");
    }

    #[test]
    fn reads_only_whole_new_lines() {
        use std::io::Write;
        let path = std::env::temp_dir().join(format!("castle-followup-{}.jsonl", std::process::id()));
        let mut f = std::fs::File::create(&path).unwrap();
        write!(f, "old\n").unwrap();
        f.flush().unwrap();
        let start = std::fs::metadata(&path).unwrap().len();
        write!(f, "one\r\ntwo\nthr").unwrap();
        f.flush().unwrap();
        let (lines, at) = new_lines(&path, start);
        assert_eq!(lines, ["one", "two"]);
        let (none, same) = new_lines(&path, at);
        assert!(none.is_empty() && same == at, "a half-written line waits");
        write!(f, "ee\n").unwrap();
        f.flush().unwrap();
        assert_eq!(new_lines(&path, at).0, ["three"]);
        assert_eq!(new_lines(&std::env::temp_dir().join("castle-followup-none.jsonl"), 7), (Vec::<String>::new(), 7));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn the_watch_ends_with_its_window_unless_a_woken_turn_is_finishing() {
        assert!(keep_watching(Duration::from_secs(60), false));
        assert!(!keep_watching(WINDOW + Duration::from_secs(1), false));
        assert!(keep_watching(WINDOW + Duration::from_secs(60), true));
        assert!(!keep_watching(WINDOW + GRACE + Duration::from_secs(1), true));
    }
}
