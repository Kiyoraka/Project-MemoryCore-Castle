//! A stuck session carries on. Claude Code can stop on "Prompt is too long" or "Context limit reached ·
//! /compact or /clear to continue" and then answers nothing. Every 15 seconds Castle reads the end of
//! each running Claude Code session's screen:
//!
//! - A DEV tab is compacted (`/compact`, then `continue` once the screen says it was compacted, and
//!   compacted again when it is still stuck): a summary of coding work loses nothing that matters.
//! - A compact the member typed in a DEV tab (or Claude Code's own) is carried on too: when the
//!   compact's line is near the end and the screen has stayed still for 30 seconds, `continue` is typed
//!   once. A screen that changes (the member typing) gets nothing; one compact is answered once.
//! - A DEV tab that stops by itself near the end of its context to ask for a fresh start ends its turn
//!   with one line: its companion's name in capitals, then `ASKS: FRESH START` (dev_tabs.rs tells it so;
//!   the Keep's `ALICE ASKS: FRESH START` is read from any tab). When that line stands alone
//!   among the last lines and the screen has stayed still for 30 seconds, the tab is compacted and then
//!   `continue` is typed, within the same cap. A tab still writing is never interrupted; one ask is
//!   answered once (the Keep's S-1128-19, his word Nov 28 2026; ported as S-1128-20).
//! - The companion's home chat is never compacted: there the talk is the memory, so a stuck home chat
//!   starts fresh instead (fresh_start.rs), the talk kept in Chat and carried word for word.
//!
//! At most three compacts in thirty minutes for one tab; past that one line in the tab says so and
//! nothing more is typed until it is unstuck. The screen is only read, never stored. The reading and
//! the steps are the Alice Keep's (its unstick.rs, Phase 180), with the member told when a tab waits.

use crate::dev::DevHosts;
use crate::pty::PtyHost;
use crate::settings::Cli;
use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};

/// How often every session's screen is read.
const EVERY: Duration = Duration::from_secs(15);
/// How much of the end of a screen is read, so the watch stays cheap.
const TAIL_BYTES: usize = 16 * 1024;
/// How many of the last non-empty lines are judged.
const TAIL_LINES: usize = 12;
/// How far up the screen a question may reach, its descriptions counted.
const QUESTION_LINES: usize = 30;
/// At most this many compacts...
const CAP: usize = 3;
/// ...within this many seconds.
const WINDOW: u64 = 30 * 60;
/// A compact that still shows the stuck line this long after it was typed has finished without help.
const SETTLE: u64 = 20;
/// A compact that shows nothing for this long is given up on and the tab is watched again.
const PATIENCE: u64 = 10 * 60;
/// A compact Castle did not type (the member's own `/compact`) is carried on once the screen has stayed
/// still this long with the compact's line near its end.
const QUIET: u64 = 30;
/// How near the end the compact's line must be for such a compact to be carried on.
const NEAR_END: usize = 6;
/// The event a panel listens to for its one line: `{ slot, line }`, slot null for the home chat, an
/// empty line clearing it.
pub const EVENT: &str = "session-full";
/// The DEV tab's line once three compacts in thirty minutes did not free it.
pub const GAVE_UP_LINE: &str = "This session keeps filling up, so I stopped compacting it. Start a new session in this tab when you are ready.";

/// The screen without its escape sequences and control characters; `\r\n` and `\r` become `\n`. Pure.
pub fn plain(screen: &str) -> String {
    let mut out = String::with_capacity(screen.len());
    let mut chars = screen.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\x1b' => match chars.next() {
                // CSI: parameters and intermediates, then one final byte in @..~.
                Some('[') => {
                    for c in chars.by_ref() {
                        if ('\x40'..='\x7e').contains(&c) {
                            break;
                        }
                    }
                }
                // OSC (and the other string sequences): up to BEL or ESC \.
                Some(']') | Some('P') | Some('X') | Some('^') | Some('_') => {
                    while let Some(c) = chars.next() {
                        if c == '\x07' {
                            break;
                        }
                        if c == '\x1b' {
                            if chars.peek() == Some(&'\\') {
                                chars.next();
                            }
                            break;
                        }
                    }
                }
                // A character-set choice takes one more character.
                Some('(') | Some(')') | Some('*') | Some('+') => {
                    chars.next();
                }
                // Any other ESC x is two characters long.
                _ => {}
            },
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                out.push('\n');
            }
            '\n' => out.push('\n'),
            // The 8-bit CSI, as some terminals send it.
            '\u{9b}' => {
                for c in chars.by_ref() {
                    if ('\x40'..='\x7e').contains(&c) {
                        break;
                    }
                }
            }
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// The last `n` non-empty lines, oldest first. Pure.
pub fn tail_lines(text: &str, n: usize) -> Vec<&str> {
    let mut lines: Vec<&str> = text.lines().rev().filter(|line| !line.trim().is_empty()).take(n).collect();
    lines.reverse();
    lines
}

/// A line trimmed of the glyphs, boxes and quotes around its words, lowercased.
fn words(line: &str) -> String {
    line.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()
}

/// The line says the session is stuck. "Context limit reached" is known by the `/compact` advice beside
/// it; "Prompt is too long" must begin the line or come in an API error, so a line of code or a diff
/// that merely quotes it is not taken for it.
fn is_stuck_line(line: &str) -> bool {
    let words = words(line);
    (words.contains("context limit reached") && words.contains("/compact"))
        || words.starts_with("prompt is too long")
        || (words.contains("api error") && words.contains("prompt is too long"))
}

/// The line a DEV tab writes when it stops by itself to ask for a fresh start, as the Keep words it. It is
/// still read from any tab, so a tab told the older words is carried on too.
pub const FRESH_LINE: &str = "ALICE ASKS: FRESH START";
/// What follows the companion's name in that line.
const FRESH_ASK: &str = " ASKS: FRESH START";
/// A longer name than this is not put in the line; the Keep's words are used instead.
const FRESH_NAME_MAX: usize = 40;

/// The line a DEV tab of this companion is told to write: her own name in capitals, then the ask
/// (`LYRA ASKS: FRESH START`). A name with no letter or digit, or a very long one, gets the Keep's words. Pure.
pub fn fresh_line(companion: &str) -> String {
    let name = companion.split_whitespace().collect::<Vec<_>>().join(" ").to_uppercase();
    let name = name.trim_matches(|c: char| !c.is_alphanumeric());
    if name.is_empty() || name.chars().count() > FRESH_NAME_MAX || name.contains('`') {
        return FRESH_LINE.to_string();
    }
    format!("{name}{FRESH_ASK}")
}

/// That line told in a sentence, never written out: words typed into a session show on its screen, and a line
/// break of the terminal could leave the ask standing alone there. Pure.
pub fn fresh_line_told(companion: &str) -> String {
    let line = fresh_line(companion);
    format!("{}, then the words \"{}\"", line.strip_suffix(FRESH_ASK).unwrap_or(&line), FRESH_ASK.trim_start())
}

/// The line is the fresh-start ask and nothing else (a bullet or prompt mark before it is allowed): the
/// Keep's words in any case, or a name in capitals and then the ask. A sentence or a line of code that
/// merely mentions it has small letters before the ask, so it is not taken for it.
fn is_fresh_line(line: &str) -> bool {
    if words(line) == FRESH_LINE.to_lowercase() {
        return true;
    }
    let line = line.trim_matches(|c: char| !c.is_alphanumeric());
    line.strip_suffix(FRESH_ASK).is_some_and(|name| {
        name.chars().any(char::is_alphanumeric) && name.chars().count() <= FRESH_NAME_MAX && !name.chars().any(char::is_lowercase)
    })
}

fn is_compacting_line(line: &str) -> bool {
    words(line).contains("compacting conversation")
}

fn is_compacted_line(line: &str) -> bool {
    let words = words(line);
    words.contains("conversation compacted") || words.starts_with("compacted")
}

/// Where among the last lines each kind of line was last seen: (stuck, compacting, compacted).
fn marks(screen_plain: &str) -> (Option<usize>, Option<usize>, Option<usize>) {
    let lines = tail_lines(screen_plain, TAIL_LINES);
    let last = |is: fn(&str) -> bool| lines.iter().rposition(|line| is(line));
    (last(is_stuck_line), last(is_compacting_line), last(is_compacted_line))
}

/// True when the end of the screen is one of Claude Code's own choice menus ("Teach auto mode about
/// your environment?", a trust or update question): its footer `enter to confirm · esc to cancel` among
/// the last lines, with a numbered choice marked `❯` above it. Such a menu takes only the arrow keys, a
/// number, Enter or Esc, so anything typed in Chat goes into it and does nothing. Pure.
pub fn asks_choice(screen_plain: &str) -> bool {
    let lines = tail_lines(screen_plain, TAIL_LINES);
    let Some(footer) = lines.iter().rposition(|line| {
        let low = line.to_lowercase();
        low.contains("enter to confirm") && low.contains("esc to cancel")
    }) else {
        return false;
    };
    let choice = |line: &&str| {
        let rest = line.trim_start().trim_start_matches(['❯', '>']).trim_start();
        line.trim_start().starts_with(['❯', '>']) && rest.split_once('.').is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
    };
    lines.len() - footer <= 2 && lines[..footer].iter().any(choice)
}

/// True when the session shows a question to pick an answer for: one of the menus above, or a permission or a
/// question of the companion's own ("Do you want to proceed?" with a marked `❯ 1. Yes`). An Enter typed now would
/// answer it. The menu counts only at the end of the screen, with no prompt of its own after it; a list the
/// member is still writing in the message box is not one. Pure.
pub fn waits_for_answer(screen_plain: &str) -> bool {
    let drawn = tail_lines(screen_plain, QUESTION_LINES);
    // the box's own border may carry a name; a table's border has corners and is not one
    let rule = |l: &&str| {
        let l = l.trim();
        l.starts_with('─') && l.ends_with('─') && l.chars().filter(|c| *c == '─').count() >= 8
    };
    let in_the_box = |at: usize| at > 0 && rule(&drawn[at - 1]) && drawn[at..].iter().any(rule);
    // only the last mark is the box: the member's words stay on the screen above, with a mark of their own
    if drawn.iter().rposition(|l| l.trim_start().starts_with(['❯', '›', '>'])).is_some_and(in_the_box) {
        return false;
    }
    let lines: Vec<&str> = drawn.iter().map(|l| l.trim_matches(|c: char| c.is_whitespace() || "│┃║╭╮╰╯─━┌┐└┘".contains(c))).filter(|l| !l.is_empty()).collect();
    let unmarked = |line: &str| line.trim_start_matches(['❯', '›', '>']).trim_start().to_lowercase();
    let option = |line: &str| {
        let rest = unmarked(line);
        let number: String = rest.chars().take_while(char::is_ascii_digit).collect();
        !number.is_empty() && number.len() <= 2 && rest[number.len()..].starts_with(['.', ')']) || rest.starts_with("yes, i trust") || rest.starts_with("no, exit")
    };
    // the mark can stand on a line that is no numbered answer ("More models"): the menu's own footer tells
    let footer = lines.iter().rev().take(2).any(|l| {
        let low = l.to_lowercase();
        low.starts_with("press enter to") || low.contains("enter to submit answer") || low.contains("navigate") && low.contains("enter") || low.contains("esc to cancel") && ["enter to", "tab to amend", "to navigate"].iter().any(|keys| low.contains(keys))
    });
    if footer && lines.iter().filter(|l| option(l)).count() >= 2 {
        return true;
    }
    // a menu whose answers have no numbers (Claude Code's first question, the text style): its own footer
    // under a marked answer, and the message box was ruled out above
    let plain_footer = lines.iter().rev().take(2).any(|l| ["enter to continue", "enter to confirm", "enter to select"].iter().any(|keys| l.to_lowercase().starts_with(keys)));
    if plain_footer && lines.iter().any(|l| l.starts_with('❯')) {
        return true;
    }
    let Some(marked) = lines.iter().rposition(|l| l.starts_with(['❯', '›', '>']) && option(l)) else { return false };
    // a message box without a border (Codex in some versions, other CLIs): a list being written there looks
    // the same, only without the footer; a `>` menu may instead stand under its question
    let mark = lines[marked].chars().next();
    let number = |l: &str| unmarked(l).split(['.', ')']).next().and_then(|n| n.parse::<u32>().ok()).unwrap_or(0);
    // the menu's first answer: its numbers fall going up, where a list above it would start over
    let mut top = marked;
    while top > 0 && option(lines[top - 1]) && number(lines[top - 1]) < number(lines[top]).max(1) {
        top -= 1;
    }
    let asked = top > 0 && lines[top - 1].ends_with('?');
    if mark == Some('›') || mark == Some('>') && !asked {
        return false;
    }
    let last = lines.iter().rposition(|l| option(l)).unwrap_or(marked);
    lines.iter().filter(|l| option(l)).count() >= 2 && lines.len() - last <= 8 && !lines[marked + 1..].iter().any(|l| l.starts_with(['❯', '›', '>']))
}

/// The home chat's line while the session waits on one of Claude Code's menus in the Log.
pub fn choice_line(companion: &str) -> String {
    format!("{companion} is asking you something in the Log: open LOG and answer with the arrow keys and Enter.")
}

/// True when a stuck line is among the last lines and no compact, running or done, came after it. Pure.
pub fn stuck(screen_plain: &str) -> bool {
    let (stuck, compacting, compacted) = marks(screen_plain);
    stuck.is_some_and(|s| compacting.is_none_or(|c| c < s) && compacted.is_none_or(|d| d < s))
}

/// True when the last lines show a compact running and nothing after it. Pure.
pub fn compacting(screen_plain: &str) -> bool {
    let (stuck, compacting, compacted) = marks(screen_plain);
    compacting.is_some_and(|c| stuck.is_none_or(|s| s < c) && compacted.is_none_or(|d| d < c))
}

/// True when the last lines show a compact done and no stuck line after it. Pure.
pub fn compacted(screen_plain: &str) -> bool {
    let (stuck, _, compacted) = marks(screen_plain);
    compacted.is_some_and(|d| stuck.is_none_or(|s| s < d))
}

/// True when a compact done is among the last few lines and no stuck line came after it: a compact
/// that has just finished, not one far up the screen. Pure.
pub fn compacted_recently(screen_plain: &str) -> bool {
    let lines = tail_lines(screen_plain, TAIL_LINES);
    let at = lines.iter().rposition(|line| is_compacted_line(line));
    compacted(screen_plain) && at.is_some_and(|i| lines.len() - i <= NEAR_END)
}

/// True when the fresh-start ask is among the last few lines and nothing came after it: no stuck line and
/// no compact, running or done. Pure.
pub fn asks_fresh(screen_plain: &str) -> bool {
    let lines = tail_lines(screen_plain, TAIL_LINES);
    let Some(at) = lines.iter().rposition(|line| is_fresh_line(line)) else {
        return false;
    };
    let (stuck, compacting, compacted) = marks(screen_plain);
    lines.len() - at <= NEAR_END && [stuck, compacting, compacted].iter().all(|m| m.is_none_or(|i| i < at))
}

/// True when a compact done is the last word: no stuck line, running compact or fresh-start ask came
/// after it. An older compact still on the screen above a newer ask is not taken for the new one. Pure.
pub fn compact_finished(screen_plain: &str) -> bool {
    let lines = tail_lines(screen_plain, TAIL_LINES);
    let last = |is: fn(&str) -> bool| lines.iter().rposition(|line| is(line));
    last(is_compacted_line).is_some_and(|done| [last(is_stuck_line), last(is_compacting_line), last(is_fresh_line)].iter().all(|m| m.is_none_or(|i| i < done)))
}

/// The tail of a screen as one number, so a still screen is known. Pure.
fn tail_hash(screen_plain: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    tail_lines(screen_plain, TAIL_LINES).hash(&mut h);
    h.finish()
}

/// Where one tab stands.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum State {
    #[default]
    Watching,
    /// `/compact` was typed at `since` (unix seconds).
    Compacting { since: u64 },
    /// The compact finished and `continue` was typed; read like Watching until the compact's line is gone.
    Resumed,
}

/// What Castle does for a tab after reading its screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    Nothing,
    /// Type `/compact`.
    Compact,
    /// Type `continue`.
    Continue,
    /// Too many compacts lately: nothing is typed and the tab says so once.
    GiveUp,
    /// The tab that gave up is unstuck: its line is cleared.
    Clear,
}

/// A compact that finished, read from the session's record: the boundary line's own id and when it was written.
#[derive(Debug, Clone, PartialEq)]
pub struct Boundary {
    pub id: String,
    /// Unix seconds; none when the line carries no readable time.
    pub at: Option<u64>,
}

/// A record's ISO time (`2026-12-11T10:59:02.123Z`) as unix seconds. Pure.
pub fn unix_of(iso: &str) -> Option<u64> {
    chrono::DateTime::parse_from_rfc3339(iso).ok().and_then(|t| u64::try_from(t.timestamp()).ok())
}

/// The local-command lines a `/compact` writes as user lines: they tell nothing of a turn.
const LOCAL_TAGS: [&str; 5] = ["<command-name>", "<command-message>", "<local-command-stdout>", "<local-command-stderr>", "<local-command-caveat>"];

/// Whether a record line tells anything after a compact: a boundary, a real user or assistant line, or a turn's
/// end. The compact's own lines (its summary, the caveat, the `/compact` command lines), every non-turn line
/// (attachments, mode lines, data-flow records) and sidechains tell nothing. Pure.
fn tells(line: &str) -> bool {
    if line.trim().is_empty() || line.contains("\"isSidechain\":true") {
        return false;
    }
    if line.contains("\"subtype\":\"compact_boundary\"") || line.contains("\"subtype\":\"turn_duration\"") {
        return true;
    }
    if line.contains("\"type\":\"user\"") {
        if line.contains("\"isCompactSummary\":true") || line.contains("\"isMeta\":true") {
            return false;
        }
        let local = serde_json::from_str::<serde_json::Value>(line)
            .ok()
            .is_some_and(|v| v.pointer("/message/content").and_then(|c| c.as_str()).is_some_and(|c| LOCAL_TAGS.iter().any(|t| c.trim_start().starts_with(t))));
        return !local;
    }
    line.contains("\"type\":\"assistant\"")
}

/// The hand compact that has just finished, from the end of the session's record (pure): walking back past the
/// compact's own lines, the first line that tells anything must be a `compact_boundary` whose trigger is
/// `manual`. A turn's end, a reply, the member's line or an automatic compact (which carries itself on) give none.
pub fn record_compact<'a>(lines: impl DoubleEndedIterator<Item = &'a str>) -> Option<Boundary> {
    for line in lines.rev() {
        if !tells(line) {
            continue;
        }
        if !line.contains("\"subtype\":\"compact_boundary\"") || !line.contains("\"trigger\":\"manual\"") {
            return None;
        }
        let v: serde_json::Value = serde_json::from_str(line).ok()?;
        let text = |k: &str| v.get(k).and_then(|x| x.as_str()).map(str::to_string);
        let at = text("timestamp").and_then(|t| unix_of(&t));
        let id = text("uuid").or_else(|| text("timestamp"))?;
        return Some(Boundary { id, at });
    }
    None
}

/// Whether a boundary belongs to this tab's own session (pure): one written before the tab started is a resumed
/// session's old compact, never answered.
pub fn boundary_is_new(b: &Boundary, tab_started: u64) -> bool {
    b.at.is_none_or(|at| at >= tab_started)
}

/// How much of a record's end is read: a compact writes up to about 324 KB after its boundary.
const RECORD_TAIL: u64 = 2 * 1024 * 1024;

/// The last `RECORD_TAIL` of a record, whole lines only.
fn record_tail(path: &std::path::Path) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = std::fs::File::open(path).ok()?;
    let size = file.metadata().ok()?.len();
    file.seek(SeekFrom::Start(size.saturating_sub(RECORD_TAIL))).ok()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    Some(if size > RECORD_TAIL { text.split_once('\n').map_or(String::new(), |(_, rest)| rest.to_string()) } else { text })
}

/// The watch's look at one DEV tab's record: read again only when the file changed (its path and modified time).
#[derive(Debug, Default)]
struct RecordLook {
    last: Option<(std::path::PathBuf, SystemTime)>,
    found: Option<Boundary>,
}

impl RecordLook {
    /// The finished hand compact of the Claude Code session running in `folder` since `since`, if its record says so.
    fn look(&mut self, folder: &std::path::Path, since: SystemTime) -> Option<Boundary> {
        use crate::transcript::claude;
        let name = claude::project_folder_name(folder.display().to_string().trim_end_matches(['\\', '/']));
        let record = claude::newest_record(&claude::projects_root()?.join(name), since)?;
        let modified = std::fs::metadata(&record).and_then(|m| m.modified()).ok()?;
        if self.last.as_ref() != Some(&(record.clone(), modified)) {
            self.found = record_tail(&record).and_then(|text| record_compact(text.lines()));
            self.last = Some((record, modified));
        }
        let started = since.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        self.found.clone().filter(|b| boundary_is_new(b, started))
    }
}

/// One tab's watch.
#[derive(Debug, Clone, Default)]
pub struct Tab {
    pub state: State,
    /// When each compact was typed (unix seconds); only the last thirty minutes count.
    pub compacts: Vec<u64>,
    /// The member was already told for this stuck stretch.
    pub gave_up: bool,
    /// A hand compact's still screen: its tail and since when.
    pub idle: Option<(u64, u64)>,
    /// The tail of the hand compact already carried on, so one compact is answered once.
    pub answered: Option<u64>,
    /// The record's compact boundary already answered, so one compact is answered once.
    pub boundary: Option<String>,
    /// When `continue` was last typed (unix seconds): a boundary written before it was already carried on.
    pub last_continue: Option<u64>,
}

impl Tab {
    /// The tab is stuck: a compact if the cap allows one, else the member is told once.
    fn stuck(&mut self, now: u64) -> Action {
        self.compacts.retain(|&at| now.saturating_sub(at) < WINDOW);
        if self.compacts.len() < CAP {
            self.compacts.push(now);
            self.state = State::Compacting { since: now };
            self.gave_up = false;
            Action::Compact
        } else {
            self.state = State::Watching;
            if self.gave_up {
                Action::Nothing
            } else {
                self.gave_up = true;
                Action::GiveUp
            }
        }
    }

    /// The screen's tail has stayed the same for QUIET seconds and was not answered yet; when it has,
    /// it is marked answered so one screen is answered once.
    fn settled(&mut self, screen_plain: &str, now: u64) -> bool {
        let hash = tail_hash(screen_plain);
        if self.answered == Some(hash) {
            return false;
        }
        match self.idle {
            Some((h, since)) if h == hash && now.saturating_sub(since) >= QUIET => {
                self.idle = None;
                self.answered = Some(hash);
                true
            }
            Some((h, _)) if h == hash => false,
            _ => {
                self.idle = Some((hash, now));
                false
            }
        }
    }
}

/// One reading of a tab's screen at `now` (unix seconds), the screen alone: `step_full` with no record. Pure.
#[cfg(test)]
pub fn step(tab: &mut Tab, screen_plain: &str, now: u64) -> Action {
    step_full(tab, screen_plain, now, None)
}

/// Whether a boundary read from the record is still to be carried on (pure): not the one already answered, and
/// written after the last `continue` typed (the screen's path may have carried it on first).
fn unanswered(tab: &Tab, boundary: Option<&Boundary>) -> bool {
    let Some(b) = boundary else { return false };
    let after_last = match (b.at, tab.last_continue) {
        (Some(at), Some(c)) => at > c,
        _ => true,
    };
    tab.boundary.as_deref() != Some(b.id.as_str()) && after_last
}

impl Tab {
    /// `continue` is typed now: the boundary it answers (if one was read) is remembered.
    fn carry_on(&mut self, boundary: Option<&Boundary>, now: u64) -> Action {
        if let Some(b) = boundary {
            self.boundary = Some(b.id.clone());
        }
        self.last_continue = Some(now);
        self.idle = None;
        self.state = State::Resumed;
        Action::Continue
    }
}

/// One reading of a tab at `now` (unix seconds): its screen, and the compact its record says just finished
/// (S-1211-7, his word Dec 11 2026 7:03 PM: "after running compact, it doesn't restart itself after finish
/// compact ... on the terminal dev"). The screen is the terminal's raw stream, where the files read back and the
/// redrawn box push the compact's line out of sight; the record's `compact_boundary` is the compact's own word
/// that it finished. Moves the watch on and says what to do. Pure.
pub fn step_full(tab: &mut Tab, screen_plain: &str, now: u64, boundary: Option<&Boundary>) -> Action {
    match tab.state {
        State::Watching | State::Resumed => {
            if stuck(screen_plain) {
                tab.idle = None;
                return tab.stuck(now);
            }
            // a compact the record says just finished (the member's own /compact): carried on at once, once
            if unanswered(tab, boundary) {
                return tab.carry_on(boundary, now);
            }
            // a tab asking for a fresh start is still waiting: its gave-up line stays until it moves on
            let asking = asks_fresh(screen_plain);
            let cleared = !asking && std::mem::take(&mut tab.gave_up);
            if tab.state == State::Resumed && !compacted(screen_plain) {
                tab.state = State::Watching;
            }
            // a tab that stopped by itself to ask for a fresh start: compacted like a stuck one, once the
            // screen is still, within the same cap
            if asking {
                return if tab.settled(screen_plain, now) { tab.stuck(now) } else { Action::Nothing };
            }
            // the gave-up line goes first; a carry-on waits for the next reading
            if cleared {
                return Action::Clear;
            }
            // a compact Castle did not type (the member's own /compact): carried on once the screen is still
            if tab.state == State::Watching && compacted_recently(screen_plain) {
                if tab.settled(screen_plain, now) {
                    return tab.carry_on(boundary, now);
                }
            } else {
                tab.idle = None;
            }
            Action::Nothing
        }
        State::Compacting { since } => {
            if compact_finished(screen_plain) || unanswered(tab, boundary) {
                return tab.carry_on(boundary, now);
            }
            let waited = now.saturating_sub(since);
            if stuck(screen_plain) && !compacting(screen_plain) && waited >= SETTLE {
                return tab.stuck(now);
            }
            if waited > PATIENCE {
                tab.state = State::Watching;
            }
            Action::Nothing
        }
    }
}

/// The end of a screen, cut on a character boundary.
fn screen_tail(screen: &str) -> &str {
    let mut start = screen.len().saturating_sub(TAIL_BYTES);
    while !screen.is_char_boundary(start) {
        start += 1;
    }
    &screen[start..]
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The plain end of a running Claude Code session's screen; None for any other session.
pub fn claude_screen(host: &PtyHost) -> Option<String> {
    (host.is_running() && host.provider() == Some(Cli::Claude)).then(|| plain(screen_tail(&host.snapshot())))
}

/// Why Castle typed nothing: said to the member, and to their phone when the words came from there.
pub const ASKING: &str = "Your companion is asking you something. Answer that first in Castle, in Chat or Log, then send this again.";

/// Whether this session, whoever it runs, shows a question now: read from the drawn screen, for the raw
/// output is written in cursor jumps and hides a question that plainly stands there.
pub fn asks_now(host: &PtyHost) -> bool {
    host.is_running() && waits_for_answer(&host.screen_now())
}

/// How often a waiting Enter looks again.
const ASK_AGAIN: Duration = Duration::from_millis(500);

/// Waits until the session shows no question, on two looks in a row: a menu being redrawn is gone for a
/// moment. False when the session ends or another takes its place meanwhile, or `until` passes.
pub fn when_free(session: impl Fn() -> Option<u64>, asks: impl Fn() -> bool, wait: impl Fn(), until: impl Fn() -> bool) -> bool {
    let first = session();
    if first.is_none() {
        return false;
    }
    let mut looks = 0;
    let mut needed = 1;
    while session() == first && !until() {
        if asks() {
            (looks, needed) = (0, 2);
        } else {
            looks += 1;
            if looks >= needed {
                return true;
            }
        }
        wait();
    }
    false
}

/// How long an Enter waits for the member to answer a question that came up just before it.
const ENTER_WAITS: Duration = Duration::from_secs(10 * 60);

/// Whether the Enter for `text`, typed a moment ago into this `session`, may be pressed. A question that
/// came up meanwhile is waited out, ten minutes or `most`. After such a wait the member may have written in
/// the box or emptied it, so Claude Code's box must still hold the words.
pub fn enter_may_follow(host: &PtyHost, session: Option<u64>, text: &str, most: Option<Duration>) -> bool {
    let started = std::time::Instant::now();
    let most = most.unwrap_or(ENTER_WAITS).min(ENTER_WAITS);
    let waited = std::cell::Cell::new(false);
    let free = when_free(
        || host.started().map(|(id, _)| id).filter(|id| Some(*id) == session),
        || asks_now(host),
        || {
            waited.set(true);
            std::thread::sleep(ASK_AGAIN);
        },
        || started.elapsed() >= most,
    );
    free && still_meant(waited.get(), host.provider(), &host.screen_now(), text)
}

/// After a wait, whether the box still holds the words the Enter is for. Only Claude Code's box can be read.
fn still_meant(waited: bool, cli: Option<Cli>, screen: &str, text: &str) -> bool {
    !waited || cli != Some(Cli::Claude) || crate::messages::prompt_holds(screen, text)
}

/// Waits until the session asks nothing, ten minutes at most. False when it still does or has ended.
pub fn wait_until_free(host: &PtyHost, session: u64) -> bool {
    let started = std::time::Instant::now();
    when_free(|| host.started().map(|(id, _)| id).filter(|id| *id == session), || asks_now(host), || std::thread::sleep(ASK_AGAIN), || started.elapsed() >= ENTER_WAITS)
}

/// Tells a panel its line (`slot` None for the home chat; an empty line clears it).
pub fn tell(app: &AppHandle, slot: Option<usize>, line: &str) {
    let _ = app.emit(EVENT, serde_json::json!({ "slot": slot, "line": line }));
}

/// The home chat is stuck and this session was not tried yet: start it fresh (once per session, so a
/// fresh start that fails is never repeated in a loop). Pure.
pub fn home_starts_fresh(screen_plain: &str, session: u64, tried: Option<u64>) -> bool {
    stuck(screen_plain) && tried != Some(session)
}

/// Starts the watch: one thread reading every running Claude Code DEV tab's screen, and the home
/// chat's, every 15 seconds. A tab's watch starts over when a new session takes it; a stuck home chat
/// is never compacted, it starts fresh.
pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let mut tabs: HashMap<usize, (u64, Tab, RecordLook)> = HashMap::new();
        let mut home_tried: Option<u64> = None;
        // the session the phone asked to start fresh (phone_fresh.rs), once each
        let mut home_phone: Option<u64> = None;
        let mut home_asks = false;
        loop {
            std::thread::sleep(EVERY);
            let main = &app.state::<crate::session::MainHost>().0;
            let screen = claude_screen(main);
            // one of Claude Code's menus waits in the Log: said once in the home chat, cleared when it is gone
            let asks = screen.as_deref().is_some_and(asks_choice);
            if asks != home_asks {
                home_asks = asks;
                let companion = app.state::<crate::settings::SettingsStore>().get().companion_name.filter(|n| !n.trim().is_empty()).unwrap_or_else(|| "Your companion".into());
                tell(&app, None, if asks { choice_line(&companion) } else { String::new() }.as_str());
            }
            if let (Some((id, _)), Some(screen)) = (main.started(), screen) {
                if home_starts_fresh(&screen, id, home_tried) {
                    home_tried = Some(id);
                    let app = app.clone();
                    std::thread::spawn(move || {
                        let _ = crate::fresh_start::start_fresh(&app, true);
                    });
                } else if crate::phone_fresh::on(&app.state::<crate::settings::SettingsStore>().get())
                    && crate::phone_fresh::acts_on(asks_fresh(&screen), crate::phone_fresh::armed(), id, home_phone)
                {
                    // the member said yes on the phone: HOME's own Start fresh, waiting for her turn to end
                    home_phone = Some(id);
                    let app = app.clone();
                    std::thread::spawn(move || {
                        let _ = crate::fresh_start::start_fresh(&app, false);
                    });
                }
            }
            let hosts = app.state::<DevHosts>();
            for (slot, host) in hosts.0.iter().enumerate() {
                let (Some((id, since)), Some(screen)) = (host.started(), claude_screen(host)) else {
                    tabs.remove(&slot);
                    continue;
                };
                let entry = tabs.entry(slot).or_insert_with(|| (id, Tab::default(), RecordLook::default()));
                if entry.0 != id {
                    *entry = (id, Tab::default(), RecordLook::default());
                    tell(&app, Some(slot), "");
                }
                // the compact the tab's record says just finished, read only when the record changed
                let folder = crate::dev::folder_of(&app.state::<crate::settings::SettingsStore>().get(), slot).ok();
                let boundary = folder.as_deref().and_then(|f| entry.2.look(f, since));
                let before = entry.1.clone();
                match step_full(&mut entry.1, &screen, now_secs(), boundary.as_ref()) {
                    // not typed (the tab asks something): nothing happened, so the next look decides again
                    Action::Compact => {
                        if host.knock("/compact").is_err() {
                            entry.1 = before;
                        }
                    }
                    Action::Continue => {
                        if host.knock("continue").is_err() {
                            entry.1 = before;
                        }
                    }
                    Action::GiveUp => tell(&app, Some(slot), GAVE_UP_LINE),
                    Action::Clear => tell(&app, Some(slot), ""),
                    Action::Nothing => {}
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOUNDARY: &str = r#"{"parentUuid":null,"isSidechain":false,"type":"system","subtype":"compact_boundary","content":"Conversation compacted","level":"info","compactMetadata":{"trigger":"manual","preTokens":846276},"uuid":"b-1","timestamp":"2026-12-11T10:59:02.123Z"}"#;
    // the lines a real hand compact writes after its boundary (this tab's own record, Dec 11 2026)
    const AFTER: [&str; 7] = [
        r#"{"type":"data-flow-records","records":[]}"#,
        r#"{"parentUuid":"a","isSidechain":false,"type":"user","message":{"role":"user","content":"This session is being continued from a previous conversation..."},"isVisibleInTranscriptOnly":true,"isCompactSummary":true}"#,
        r#"{"parentUuid":"b","isSidechain":false,"type":"user","message":{"role":"user","content":"<local-command-caveat>The command below was run directly</local-command-caveat>"},"isMeta":true}"#,
        r#"{"parentUuid":"c","isSidechain":false,"type":"user","message":{"role":"user","content":"<command-name>/compact</command-name>\n<command-message>compact</command-message>"}}"#,
        r#"{"parentUuid":"d","isSidechain":false,"type":"user","message":{"role":"user","content":"<local-command-stdout>Compacted (ctrl+o to see full summary)</local-command-stdout>"}}"#,
        r#"{"type":"attachment","attachment":{"type":"compact_file_reference"}}"#,
        r#"{"type":"permission-mode","permissionMode":"default"}"#,
    ];
    const T0: u64 = 1_796_986_742; // 2026-12-11T10:59:02Z

    fn record(extra: &[&str]) -> String {
        let mut lines = vec![r#"{"type":"assistant","message":{"content":"before"}}"#, BOUNDARY];
        lines.extend(AFTER);
        lines.extend(extra);
        lines.join("\n")
    }

    #[test]
    fn her_record_says_a_hand_compact_just_finished() {
        assert_eq!(unix_of("2026-12-11T10:59:02.123Z"), Some(T0));
        assert_eq!(unix_of("nonsense"), None);
        let done = record(&[]);
        assert_eq!(record_compact(done.lines()), Some(Boundary { id: "b-1".into(), at: Some(T0) }));
        let side = record(&[r#"{"isSidechain":true,"type":"assistant","message":{"content":"x"}}"#]);
        assert!(record_compact(side.lines()).is_some(), "a sidechain line is passed over");
        for after in [
            r#"{"parentUuid":"e","isSidechain":false,"type":"user","message":{"role":"user","content":"continue"}}"#,
            r#"{"parentUuid":"f","isSidechain":false,"type":"assistant","message":{"content":"Konbanwa"}}"#,
            r#"{"type":"system","subtype":"turn_duration","durationMs":5}"#,
        ] {
            assert_eq!(record_compact(record(&[after]).lines()), None, "a turn after the compact: {after}");
        }
        let auto = record(&[]).replace("\"trigger\":\"manual\"", "\"trigger\":\"auto\"");
        assert_eq!(record_compact(auto.lines()), None, "an automatic compact carries itself on");
        assert_eq!(record_compact(r#"{"type":"assistant","message":{"content":"x"}}"#.lines()), None);
        let b = Boundary { id: "b-1".into(), at: Some(T0) };
        assert!(boundary_is_new(&b, T0 - 60) && !boundary_is_new(&b, T0 + 60), "an older session's compact is never answered");
    }

    #[test]
    fn a_hand_compact_read_from_her_record_is_carried_on_once() {
        let screen = plain("lots of redraws\r\n\u{2570}\u{2500}\u{256f}\r\n> \r\n  status line\r\n  ? for shortcuts\r\n");
        assert!(!compacted_recently(&screen), "the screen alone cannot see this compact");
        let b = Boundary { id: "b-1".into(), at: Some(T0) };
        let mut tab = Tab::default();
        assert_eq!(step_full(&mut tab, &screen, T0 + 15, Some(&b)), Action::Continue);
        assert_eq!(tab.state, State::Resumed);
        assert_eq!(step_full(&mut tab, &screen, T0 + 30, Some(&b)), Action::Nothing, "one compact is answered once");
        let b2 = Boundary { id: "b-2".into(), at: Some(T0 + 600) };
        assert_eq!(step_full(&mut tab, &screen, T0 + 615, Some(&b2)), Action::Continue, "a later compact is answered too");
        // Castle's own /compact: its line never reaches the screen's end, the record says it finished
        let mut own = Tab { state: State::Compacting { since: T0 - 80 }, ..Tab::default() };
        assert_eq!(step_full(&mut own, &screen, T0 + 15, Some(&b)), Action::Continue);
        // the screen carried it on first: the same boundary, written before that continue, is not typed again
        let mut seen = Tab { last_continue: Some(T0 + 40), ..Tab::default() };
        assert_eq!(step_full(&mut seen, &screen, T0 + 55, Some(&b)), Action::Nothing);
    }

    const TOO_LONG: &str = "\x1b[2K\x1b[1G  \x1b[38;5;246m⎿\x1b[39m  \x1b[31mPrompt is too long\x1b[0m\r\n";
    const LIMIT: &str = "\x1b[2K\x1b[31mContext limit reached · /compact or /clear to continue · auto-compact is off\x1b[0m\r\n";
    const BOX: &str = "\x1b[2m╭──────────────────────────╮\x1b[0m\r\n\x1b[2m│\x1b[0m > \x1b[7m \x1b[0m                      \x1b[2m│\x1b[0m\r\n\x1b[2m╰──────────────────────────╯\x1b[0m\r\n";
    const RUNNING: &str = "\x1b[38;5;174m✻\x1b[39m Compacting conversation… \x1b[2m(esc to interrupt)\x1b[0m\r\n";
    const DONE: &str = "\x1b[2m✻ Conversation compacted · ctrl+o for history\x1b[0m\r\n";

    fn screen(parts: &[&str]) -> String {
        plain(&format!("\x1b]0;claude\x07● Working on the plan.\r\n{}", parts.concat()))
    }

    #[test]
    fn a_compact_by_hand_is_carried_on_once_when_the_screen_is_still() {
        let hand = screen(&[LIMIT, "> /compact\r\n", DONE, BOX]);
        assert!(!stuck(&hand) && compacted_recently(&hand));
        let mut tab = Tab::default();
        assert_eq!(step(&mut tab, &hand, 1000), Action::Nothing, "first seen");
        assert_eq!(step(&mut tab, &hand, 1015), Action::Nothing, "still, not long enough");
        assert_eq!(step(&mut tab, &hand, 1031), Action::Continue, "still for 30 s");
        assert_eq!(tab.state, State::Resumed);
        assert_eq!(step(&mut tab, &hand, 1046), Action::Nothing, "never twice for one compact");
        // the member types inside the 30 s: the tail changes and nothing is typed
        let mut tab = Tab::default();
        assert_eq!(step(&mut tab, &hand, 2000), Action::Nothing);
        let typing = format!("{hand}a word the member is typing\n");
        assert_eq!(step(&mut tab, &typing, 2031), Action::Nothing);
        // an old compact far up the screen is left alone
        let old = format!("{}{}", plain(DONE), (0..10).map(|i| format!("line {i}\n")).collect::<String>());
        assert!(!compacted_recently(&old));
        let mut tab = Tab::default();
        assert_eq!(step(&mut tab, &old, 3000), Action::Nothing);
        assert_eq!(step(&mut tab, &old, 3040), Action::Nothing);
        // a stuck screen still compacts as before
        let mut tab = Tab::default();
        assert_eq!(step(&mut tab, &screen(&[LIMIT]), 4000), Action::Compact);
    }

    #[test]
    fn plain_strips_escapes_and_controls() {
        assert_eq!(plain("\x1b[31mred\x1b[0m\r\nnext\rline\x07"), "red\nnext\nline");
        assert_eq!(plain("\x1b]0;title\x1b\\a\x1b(Bb\x1b=c\x08"), "abc");
        assert_eq!(plain("\x1b[38;2;10;20;30mtrue color\x1b[?25l"), "true color");
    }

    #[test]
    fn tail_lines_keeps_the_last_non_empty_lines() {
        assert_eq!(tail_lines("a\n\nb\n  \nc\n", 2), vec!["b", "c"]);
        assert_eq!(tail_lines("a\n", 5), vec!["a"]);
    }

    #[test]
    fn both_stuck_lines_are_stuck() {
        assert!(stuck(&screen(&[TOO_LONG, BOX])));
        assert!(stuck(&screen(&[LIMIT])));
        assert!(stuck(&screen(&[TOO_LONG, BOX, LIMIT])));
        assert!(!stuck(&screen(&[BOX])));
    }

    #[test]
    fn a_quoted_stuck_line_is_not_stuck() {
        assert!(!stuck("  42 + if line.contains(\"Prompt is too long\") {\n"));
        assert!(!stuck("He said the Context limit reached line is annoying\n"));
    }

    #[test]
    fn a_stuck_line_far_up_the_screen_is_old() {
        let mut parts = vec![TOO_LONG];
        parts.extend(std::iter::repeat_n("● more work\r\n", TAIL_LINES));
        assert!(!stuck(&screen(&parts)));
    }

    #[test]
    fn a_running_compact_is_not_stuck() {
        let s = screen(&[LIMIT, "> /compact\r\n", RUNNING]);
        assert!(!stuck(&s));
        assert!(compacting(&s));
        assert!(!compacted(&s));
    }

    #[test]
    fn a_done_compact_is_compacted() {
        let s = screen(&[LIMIT, RUNNING, DONE, BOX]);
        assert!(!stuck(&s));
        assert!(!compacting(&s));
        assert!(compacted(&s));
        assert!(compacted(&screen(&["  ⎿  Compacted (ctrl+o to see full summary)\r\n"])));
    }

    #[test]
    fn stuck_after_a_compact_is_stuck_again() {
        let s = screen(&[DONE, "> continue\r\n", TOO_LONG, BOX]);
        assert!(stuck(&s));
        assert!(!compacted(&s));
    }

    #[test]
    fn stuck_compact_done_continue() {
        let mut tab = Tab::default();
        assert_eq!(step(&mut tab, &screen(&[BOX]), 0), Action::Nothing);
        assert_eq!(step(&mut tab, &screen(&[LIMIT]), 15), Action::Compact);
        assert_eq!(tab.state, State::Compacting { since: 15 });
        // typed but not shown yet: the stuck line is still last, too soon to call it finished
        assert_eq!(step(&mut tab, &screen(&[LIMIT]), 30), Action::Nothing);
        assert_eq!(step(&mut tab, &screen(&[LIMIT, RUNNING]), 45), Action::Nothing);
        assert_eq!(step(&mut tab, &screen(&[LIMIT, RUNNING, DONE, BOX]), 60), Action::Continue);
        assert_eq!(tab.state, State::Resumed);
        assert_eq!(step(&mut tab, &screen(&[DONE, "> continue\r\n", BOX]), 75), Action::Nothing);
        assert_eq!(step(&mut tab, &screen(&["● Done.\r\n", BOX]), 90), Action::Nothing);
        assert_eq!(tab.state, State::Watching);
    }

    #[test]
    fn still_stuck_after_the_compact_compacts_again() {
        let mut tab = Tab::default();
        assert_eq!(step(&mut tab, &screen(&[TOO_LONG]), 0), Action::Compact);
        let failed = screen(&[TOO_LONG, RUNNING, "  ⎿  Error during compaction\r\n", TOO_LONG, BOX]);
        assert_eq!(step(&mut tab, &failed, 15), Action::Nothing);
        assert_eq!(step(&mut tab, &failed, 30), Action::Compact);
        assert_eq!(tab.compacts, vec![0, 30]);
    }

    #[test]
    fn a_silent_compact_is_given_up_on() {
        let mut tab = Tab::default();
        assert_eq!(step(&mut tab, &screen(&[LIMIT]), 0), Action::Compact);
        assert_eq!(step(&mut tab, &screen(&[LIMIT, RUNNING]), 300), Action::Nothing);
        assert_eq!(step(&mut tab, &screen(&[LIMIT, RUNNING]), 601), Action::Nothing);
        assert_eq!(tab.state, State::Watching);
    }

    #[test]
    fn the_fourth_stuck_in_thirty_minutes_waits_and_says_so_once() {
        let mut tab = Tab::default();
        let stuck_screen = screen(&[DONE, TOO_LONG, BOX]);
        let done_screen = screen(&[TOO_LONG, RUNNING, DONE, BOX]);
        let mut now = 0;
        for _ in 0..CAP {
            assert_eq!(step(&mut tab, &stuck_screen, now), Action::Compact);
            assert_eq!(step(&mut tab, &done_screen, now + 60), Action::Continue);
            now += 120;
        }
        assert_eq!(step(&mut tab, &stuck_screen, now), Action::GiveUp);
        assert_eq!(step(&mut tab, &stuck_screen, now + 15), Action::Nothing);
        assert_eq!(step(&mut tab, &stuck_screen, now + 30), Action::Nothing);
        // thirty minutes after the first compact the cap frees one again
        assert_eq!(step(&mut tab, &stuck_screen, WINDOW + 1), Action::Compact);
    }

    #[test]
    fn a_tab_that_gave_up_clears_its_line_once_unstuck_and_is_told_again_next_time() {
        let mut tab = Tab { compacts: vec![0, 1, 2], ..Tab::default() };
        assert_eq!(step(&mut tab, &screen(&[LIMIT]), 10), Action::GiveUp);
        assert_eq!(step(&mut tab, &screen(&[BOX]), 20), Action::Clear);
        assert_eq!(step(&mut tab, &screen(&[BOX]), 25), Action::Nothing);
        assert_eq!(step(&mut tab, &screen(&[LIMIT]), 30), Action::GiveUp);
    }

    #[test]
    fn a_stuck_home_chat_starts_fresh_once_per_session() {
        assert!(home_starts_fresh(&screen(&[TOO_LONG, BOX]), 7, None));
        assert!(!home_starts_fresh(&screen(&[TOO_LONG, BOX]), 7, Some(7)), "never twice for one session");
        assert!(home_starts_fresh(&screen(&[LIMIT]), 8, Some(7)), "the new session is watched again");
        assert!(!home_starts_fresh(&screen(&[BOX]), 8, None));
    }

    #[test]
    fn the_given_up_line_names_what_to_do() {
        assert!(GAVE_UP_LINE.contains("Start a new session in this tab"));
        assert!(!GAVE_UP_LINE.to_lowercase().contains("alice"));
    }

    const FRESH: &str = "\x1b[1m●\x1b[0m ALICE ASKS: FRESH START\r\n";

    #[test]
    fn the_fresh_start_ask_is_read_only_when_it_stands_alone() {
        assert!(is_fresh_line("● ALICE ASKS: FRESH START"));
        assert!(is_fresh_line("  alice asks: fresh start."));
        assert!(!is_fresh_line("  42 + if line.contains(\"ALICE ASKS: FRESH START\") {"));
        assert!(!is_fresh_line("● When I am done I write ALICE ASKS: FRESH START"));
        // the companion's own name in capitals is the same ask; the Keep's words still are
        assert_eq!(fresh_line("Lyra"), "LYRA ASKS: FRESH START");
        assert_eq!(fresh_line("  Lyra  of the Vale "), "LYRA OF THE VALE ASKS: FRESH START");
        assert_eq!(fresh_line("芽衣"), "芽衣 ASKS: FRESH START");
        assert_eq!(fresh_line(""), FRESH_LINE);
        assert_eq!(fresh_line("★★"), FRESH_LINE);
        assert_eq!(fresh_line(&"a".repeat(41)), FRESH_LINE);
        for name in ["Lyra", "Lyra of the Vale", "芽衣", "★Nova★", "Alice"] {
            assert!(is_fresh_line(&format!("● {}", fresh_line(name))), "{name}");
        }
        assert!(asks_fresh(&screen(&["● Task 3 sealed.\r\n", "\x1b[1m●\x1b[0m LYRA ASKS: FRESH START\r\n", BOX])));
        assert!(!is_fresh_line("● When I am done I write LYRA ASKS: FRESH START"));
        assert!(!is_fresh_line("  42 + if line.contains(\"LYRA ASKS: FRESH START\") {"));
        assert!(!is_fresh_line("● ASKS: FRESH START"));
        assert!(!is_fresh_line("● Lyra asks: fresh start"));
        assert!(asks_fresh(&screen(&["● Task 3 sealed.\r\n", FRESH, BOX])));
        // far up the screen, or a compact after it, is not an ask
        let mut parts = vec![FRESH];
        parts.extend(std::iter::repeat_n("● more work\r\n", NEAR_END));
        assert!(!asks_fresh(&screen(&parts)));
        assert!(!asks_fresh(&screen(&[FRESH, RUNNING])));
        assert!(!asks_fresh(&screen(&[FRESH, DONE, BOX])));
    }

    #[test]
    fn a_tab_that_asks_for_a_fresh_start_is_compacted_when_still_then_carried_on() {
        // an older compact is still on the screen above the ask
        let asked = screen(&[DONE, "> continue\r\n", "● Task 3 sealed.\r\n", FRESH, BOX]);
        assert!(asks_fresh(&asked) && !stuck(&asked) && !compacted_recently(&asked));
        let mut tab = Tab::default();
        assert_eq!(step(&mut tab, &asked, 1000), Action::Nothing); // first seen
        assert_eq!(step(&mut tab, &asked, 1015), Action::Nothing); // still, not long enough
        assert_eq!(step(&mut tab, &asked, 1031), Action::Compact); // still for 30 s
        assert_eq!(tab.state, State::Compacting { since: 1031 });
        // the old compact above the ask is not taken for the new one
        assert_eq!(step(&mut tab, &asked, 1046), Action::Nothing);
        assert_eq!(step(&mut tab, &screen(&[DONE, FRESH, "> /compact\r\n", RUNNING]), 1061), Action::Nothing);
        assert_eq!(step(&mut tab, &screen(&[RUNNING, DONE, BOX]), 1076), Action::Continue);
        assert_eq!(tab.state, State::Resumed);
        assert_eq!(step(&mut tab, &screen(&[DONE, "> continue\r\n", BOX]), 1091), Action::Nothing);
        assert_eq!(tab.compacts, vec![1031]);
    }

    #[test]
    fn a_tab_still_writing_after_its_ask_is_never_interrupted() {
        let mut tab = Tab::default();
        for (i, now) in [0u64, 15, 30, 45, 60].iter().enumerate() {
            let spinner = format!("✻ Thinking… ({i}s)\r\n");
            let moving = screen(&[FRESH, spinner.as_str()]);
            assert_eq!(step(&mut tab, &moving, *now), Action::Nothing);
        }
        // one ask is answered once, even when the tab sits on it
        let asked = screen(&[FRESH, BOX]);
        let mut tab = Tab::default();
        assert_eq!(step(&mut tab, &asked, 0), Action::Nothing);
        assert_eq!(step(&mut tab, &asked, 30), Action::Compact);
        tab.state = State::Watching; // the compact went nowhere and was given up on
        assert_eq!(step(&mut tab, &asked, 45), Action::Nothing);
        assert_eq!(step(&mut tab, &asked, 90), Action::Nothing);
    }

    #[test]
    fn a_fresh_start_ask_shares_the_cap() {
        let asked = screen(&[FRESH, BOX]);
        let mut tab = Tab { compacts: vec![0, 1, 2], ..Tab::default() };
        assert_eq!(step(&mut tab, &asked, 10), Action::Nothing);
        assert_eq!(step(&mut tab, &asked, 40), Action::GiveUp);
        assert_eq!(step(&mut tab, &asked, 55), Action::Nothing); // the line stays while it still asks
        assert_eq!(tab.compacts, vec![0, 1, 2]);
        // the member moves the tab on: its gave-up line is cleared
        assert_eq!(step(&mut tab, &screen(&["> a new word\r\n", BOX]), 70), Action::Clear);
    }

    /// A stream drawn as a terminal draws it, 100 by 30.
    fn drawn(stream: &str) -> String {
        let mut screen = crate::pty::Drawn::blank(100, 30);
        screen.step(|p| p.process(stream.as_bytes()));
        screen.text()
    }

    /// As Claude Code 2.1.358 drew them on Windows: rows joined by cursor jumps, no line end between them.
    #[test]
    fn a_real_question_is_seen_on_the_drawn_screen_and_missed_in_the_raw_output() {
        let line = "─".repeat(100);
        let gap = " ".repeat(76);
        let asked = format!("\x1b[17;1H{line}Bash command\r\n Create directory shop\x1b[23;1H Rule Bash from settings says to ask.\r\n\r\n Do you want to proceed?{gap} ❯ 1. Yes\r\n   2. No\r\n\r\n tab to amend · esc to cancel\x1b[9;1H● Bash(mkdir shop)\r\n  ⎿  Waiting…");
        assert!(waits_for_answer(&drawn(&asked)), "{}", drawn(&asked));
        assert!(!waits_for_answer(&plain(&asked)), "this is why the drawn screen is read");
        // the arrow keys redraw only the mark
        let moved = format!("{asked}\x1b[26;1H  1. Yes\r\n ❯ 2. No");
        assert!(waits_for_answer(&drawn(&moved)), "{}", drawn(&moved));
        // answered: the menu is wiped and the message box is back
        let answered = format!("{moved}\x1b[17;1H\x1b[J● Done.\x1b[26;1H{line}\x1b[27;1H❯ \x1b[28;1H{line}\x1b[30;1H  ⏸ manual mode on");
        assert!(!waits_for_answer(&drawn(&answered)), "{}", drawn(&answered));
        // the mark on a line that is no numbered answer
        assert!(waits_for_answer("Select model\n    4.  Sonnet\n    5.  Haiku ✔\n  ❯     More models\n  enter to expand · esc to cancel"));
    }

    #[test]
    fn a_numbered_list_in_the_message_box_is_no_question() {
        let rule = "─".repeat(60);
        assert!(!waits_for_answer(&format!("● Ready.\n{rule}\n❯ 1. buy milk\n  2. call home\n{rule}\n  ⏸ manual mode on")));
        // a border that carries the session's name
        let named = format!("{} my session ──", "─".repeat(60));
        assert!(!waits_for_answer(&format!("● Ready.\n{named}\n❯ 1. buy milk\n  2. call home\n{rule}\n  ⏸ manual mode on")));
        // Codex's box has no border; its questions end with their own footer
        assert!(!waits_for_answer("• Ready.\n\n› 1. buy milk\n  2. call home\n\n  gpt-5.5 medium · 100% left"));
        assert!(waits_for_answer("  Allow command?\n\n› 1. Yes, proceed (y)\n  2. No, and tell Codex what to do differently (esc)\n\n  Press enter to confirm or esc to cancel"));
        // another CLI's box: none, or one with sides
        assert!(!waits_for_answer("1. Red\n2. Blue\n\n> 1. but darker\n  2. and bigger\n\n  ready"));
        assert!(waits_for_answer("Which one?\n  1. Red\n> 2. Blue\n  3. Green"), "a menu under its question");
        assert!(!waits_for_answer("Which one?\n1. Red\n2. Blue\n\n│ > 1. but darker │\n│   2. bigger │"));
        // the companion's own list above an empty box, and one that speaks of a footer
        assert!(!waits_for_answer(&format!("● 1. Press enter to go on\n  2. esc to cancel\n{rule}\n❯ \n{rule}\n  ⏸ manual mode on")));
    }

    /// The member's last message stays on the screen above, and a table or a welcome box may end just over it.
    #[test]
    fn a_question_under_a_table_and_the_members_own_words_is_seen() {
        let rule = "─".repeat(60);
        let ask = format!("❯ do it\n● Bash(mkdir shop)\n{rule}\n Bash command\n Do you want to proceed?\n ❯ 1. Yes\n   2. No\n tab to amend · esc to cancel");
        for above in ["│ Welcome │\n╰────────────────────────╯", "│ a │ b │\n└──────────┴──────────┘", &rule] {
            assert!(waits_for_answer(&format!("{above}\n{ask}")), "{above}");
        }
        // Antigravity's, as it drew it
        assert!(waits_for_answer("Do you trust the contents of this project?\nAntigravity CLI requires permission to read, edit, and execute files here.\n\n> Yes, I trust this folder\n  No, exit\n\n  ↑/↓ Navigate · enter Confirm\n      auto · Gemini Helium · high"));
        assert!(waits_for_answer("Which size?\n› 1. Small\n  2. Large\n  enter to submit answer | esc to interrupt"));
    }

    #[test]
    fn a_waiting_enter_needs_two_clear_looks_after_a_question() {
        use std::cell::Cell;
        let run = |script: &[bool], sessions: &[Option<u64>], stop: usize| {
            let at = Cell::new(0);
            let done = when_free(|| *sessions.get(at.get()).unwrap_or(&Some(1)), || *script.get(at.get()).unwrap_or(&false), || at.set(at.get() + 1), || at.get() >= stop);
            (done, at.get())
        };
        assert_eq!(run(&[false], &[], 99), (true, 0), "no question: at once");
        assert_eq!(run(&[true, true, false, false], &[], 99), (true, 3));
        assert_eq!(run(&[true, false, true, false, false], &[], 99), (true, 4), "gone for one look only: a redraw");
        assert_eq!(run(&[true, true, true], &[Some(1), Some(1), Some(2)], 99).0, false, "another session took its place");
        assert_eq!(run(&[true], &[Some(1), None], 99).0, false);
        assert_eq!(run(&[true; 50], &[], 5), (false, 5), "no longer than allowed");
    }

    #[test]
    fn after_a_wait_the_enter_is_only_for_the_same_words() {
        let rule = "─".repeat(60);
        let boxed = |words: &str| format!("● Done.\n{rule}\n❯ {words}\n{rule}\n  ⏸ manual mode on");
        assert!(still_meant(true, Some(Cli::Claude), &boxed("save diary"), "save diary"));
        assert!(!still_meant(true, Some(Cli::Claude), &boxed("dear Rin, I"), "save diary"), "the member writes there now");
        assert!(!still_meant(true, Some(Cli::Claude), &boxed(""), "save diary"), "already gone");
        assert!(still_meant(false, Some(Cli::Claude), "", "save diary"), "no question came: as always");
        assert!(still_meant(true, Some(Cli::Codex), "", "save diary"), "its box is not read");
    }

    #[test]
    fn a_question_is_seen_while_it_waits_and_not_after() {
        let ask = "● Bash(cargo test)\r\n╭──────╮\r\n│ Do you want to proceed?   │\r\n│ ❯ 1. Yes   │\r\n│   2. Yes, and don't ask again   │\r\n│   3. No, and tell Claude what to do   │\r\n╰──────╯\r\n";
        assert!(waits_for_answer(&plain(ask)));
        assert!(waits_for_answer(&plain(&format!("{ask}Esc to cancel · Tab to amend\r\n"))));
        // the cursor on a later answer
        assert!(waits_for_answer("Which?\n  1. A\n     a description\n❯ 2. B\n  3. C\nEnter to select"));
        assert!(waits_for_answer("Do you trust the files?\n  No, exit\n❯ Yes, I trust this folder\n"));
        // answered: its own prompt came back
        assert!(!waits_for_answer(&plain(&format!("{ask}● Done.\r\n──────\r\n❯ \r\n──────\r\n"))));
        // as Claude Code 2.1.357 drew it, read raw: the footer runs on after the last answer, and so does what comes next
        let real = "Bash command\n Create directory shop\n ❯ 1. Yes\n   2. Yes, and always allow access toC:\\shop from this project\n   3. Yes, and switch to auto mode\n   4. No tab to amend · ctrl+x r to report unwanted prompt · esc to cancel";
        assert!(waits_for_answer(real));
        assert!(!waits_for_answer(&format!("{real}●Interrupted · What should Claude do instead?────\n❯ \n────\n  ⏸ manual mode on · ? for shortcuts")));
        // a list the companion wrote, and a member's line that begins with a number
        assert!(!waits_for_answer("1. one\n2. two\n3. three\n❯ \n"));
        assert!(!waits_for_answer("● Ready.\n❯ 1. do this first\n"));
        // Claude Code's very first question (2.1.358): its answers have no numbers
        let style = "Choose the text style that looks best with your terminal\nTo change this later, run /theme\n\n❯ ✔ Auto (match terminal)\n    Dark mode\n    Light mode\n\n╌╌╌╌╌╌╌╌\n 1  function greet() {\n 2 -  console.log(\"Hello, World!\");\n 3  }\n╌╌╌╌╌╌╌╌\n\nenter to continue · ctrl+t to disable\nhighlighting";
        assert!(waits_for_answer(style));
        // the companion's words about such a menu, with the message box under them, are none
        assert!(!waits_for_answer(&format!("{style}\n──────────\n❯ \n──────────\n  ? for shortcuts")));
        assert!(!waits_for_answer("● Ready.\n\nenter to continue"));
        assert!(!waits_for_answer(""));
    }

    #[test]
    fn claude_codes_own_menu_in_the_log_is_seen_and_nothing_else() {
        // the home Log as his screenshot showed it, Dec 14 2026 12:31 AM
        let menu = plain(
            "✻ Churned for 25s · done 0:25\r\n\r\n────────\r\n❯ \r\n────────\r\n  ⏵⏵ auto mode on (shift+tab to cycle) · ← 1 agent\r\n\
             ────────\r\n Teach auto mode about your environment?\r\n\r\n Auto mode works better when it knows your environment. Takes\r\n about a minute.\r\n\r\n\
             ❯ 1. Yes\r\n   2. Not now\r\n   3. Don't show again\r\n\r\n enter to confirm · esc to cancel\r\n",
        );
        assert!(asks_choice(&menu));
        // a finished turn waiting at its prompt is not a menu
        let resting = plain("✻ Churned for 25s · done 0:25\r\n────────\r\n❯ \r\n────────\r\n  ⏵⏵ auto mode on (shift+tab to cycle)\r\n");
        assert!(!asks_choice(&resting));
        // the footer far up the screen, the talk gone on after it, is not a menu now
        let after = format!("{menu}{}", "❯ 1. a numbered line she wrote\r\nmore talk\r\n".repeat(3));
        assert!(!asks_choice(&plain(&after)));
        // the footer alone, with no numbered choice above it, is not taken for one
        assert!(!asks_choice(&plain("some text\r\n enter to confirm · esc to cancel\r\n")));
        assert_eq!(choice_line("Shana"), "Shana is asking you something in the Log: open LOG and answer with the arrow keys and Enter.");
    }
}
