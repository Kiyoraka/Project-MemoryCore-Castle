//! The CLI a session runs: Claude Code, Codex, Antigravity (`agy`) or Grok, as Castle knows them.
//!
//! A project names its tool (`"cli"` in projects.json), else the node's own default (`defaultCli` in
//! node.json), else Claude Code. Each tool is started and resumed in its own words, and keeps its own record
//! of the conversation:
//!
//! - Claude Code and Grok are told the node's session id (`--session-id`, `--resume`).
//! - Codex names a fresh conversation itself; the node finds its rollout file afterwards and keeps Codex's id,
//!   which is what `codex resume <id>` needs.
//! - Antigravity has no resume by id the node knows of: waking it again is refused, a new one is started.
//!
//! Only Claude Code takes the wake text as a file and the "no asking" switch. Codex is asked, in its first
//! prompt, to read its memory with the node's memory command; Grok and Antigravity wake without it for now.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Claude,
    Codex,
    Agy,
    Grok,
}

pub const ALL: [Tool; 4] = [Tool::Claude, Tool::Codex, Tool::Agy, Tool::Grok];

/// What the first prompt asks a tool that cannot be handed the wake text as a file.
pub const READ_MEMORY: &str = "Before anything else, run node-memory boot in your terminal and read what it prints: it is your memory on this node. Then say you are ready.";

impl Tool {
    /// A tool by the name a person writes. `agy` and `gemini` are the same tool (Castle calls it gemini).
    pub fn from_name(name: &str) -> Option<Tool> {
        match name.trim().to_ascii_lowercase().as_str() {
            "claude" | "claude-code" => Some(Tool::Claude),
            "codex" => Some(Tool::Codex),
            "agy" | "gemini" | "antigravity" => Some(Tool::Agy),
            "grok" => Some(Tool::Grok),
            _ => None,
        }
    }

    /// The tool's id as Castle writes it.
    pub fn id(self) -> &'static str {
        match self {
            Tool::Claude => "claude",
            Tool::Codex => "codex",
            Tool::Agy => "gemini",
            Tool::Grok => "grok",
        }
    }

    /// The program on PATH.
    pub fn command(self) -> &'static str {
        match self {
            Tool::Claude => "claude",
            Tool::Codex => "codex",
            Tool::Agy => "agy",
            Tool::Grok => "grok",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Tool::Claude => "Claude Code",
            Tool::Codex => "Codex",
            Tool::Agy => "Antigravity",
            Tool::Grok => "Grok",
        }
    }

    /// Whether the tool is told the node's own session id, so its record carries that id.
    pub fn takes_node_id(self) -> bool {
        matches!(self, Tool::Claude | Tool::Grok)
    }

    /// The tool's arguments for a start: fresh (`resume` None) or picking a conversation up by the tool's own
    /// id. `Err` is the plain reason it cannot be picked up.
    pub fn start_args(self, node_id: &str, resume: Option<&str>) -> Result<Vec<String>, String> {
        let mut args = Vec::new();
        match (self, resume) {
            (Tool::Claude | Tool::Grok, Some(id)) => args.extend(["--resume".to_string(), id.to_string()]),
            (Tool::Claude | Tool::Grok, None) => args.extend(["--session-id".to_string(), node_id.to_string()]),
            (Tool::Codex, Some(id)) => args.extend(["resume".to_string(), id.to_string()]),
            (Tool::Codex, None) => {}
            (Tool::Agy, Some(_)) => return Err("Antigravity cannot pick a conversation up again. Start a new one.".to_string()),
            (Tool::Agy, None) => {}
        }
        Ok(args)
    }

    /// How the tool is told the permission mode, in its own words.
    pub fn mode_args(self, mode: Mode) -> Result<Vec<String>, String> {
        let words: &[&str] = match (self, mode) {
            (Tool::Claude, Mode::Manual) => &["--permission-mode", "manual"],
            (Tool::Claude, Mode::Auto) => &["--permission-mode", "auto"],
            (Tool::Claude, Mode::Bypass) => &["--dangerously-skip-permissions"],
            (Tool::Codex, Mode::Manual) => &["--ask-for-approval", "on-request"],
            (Tool::Codex, Mode::Auto) => &["--approve-for-me"],
            (Tool::Codex, Mode::Bypass) => &["--dangerously-bypass-approvals-and-sandbox"],
            (Tool::Agy, Mode::Manual) => &[],
            (Tool::Agy, Mode::Auto) => &["--mode", "auto"],
            (Tool::Agy, Mode::Bypass) => &["--dangerously-skip-permissions"],
            (Tool::Grok, Mode::Manual) => &[],
            (Tool::Grok, _) => return Err("The node does not know Grok's own permission modes yet. Start it in Manual.".into()),
        };
        Ok(words.iter().map(|w| w.to_string()).collect())
    }

    /// Project arguments that set the permission mode themselves: the mode is chosen at the start instead.
    pub fn sets_mode(self, arguments: &[String]) -> bool {
        const FLAGS: [&str; 8] = [
            "--permission-mode",
            "--dangerously-skip-permissions",
            "--allow-dangerously-skip-permissions",
            "--ask-for-approval",
            "-a",
            "--approve-for-me",
            "--dangerously-bypass-approvals-and-sandbox",
            "--mode",
        ];
        arguments.iter().any(|a| FLAGS.iter().any(|f| a == f || a.strip_prefix(f).is_some_and(|rest| rest.starts_with('='))))
    }

    /// The project arguments that would pick another conversation than the node's own.
    pub fn picks_session(self, arguments: &[String]) -> bool {
        const FLAGS: [&str; 6] = ["--resume", "-r", "--continue", "-c", "--session-id", "--fork-session"];
        let flag = arguments.iter().any(|a| FLAGS.iter().any(|f| a == f || a.strip_prefix(f).is_some_and(|rest| rest.starts_with('='))));
        let codex_word = self == Tool::Codex && arguments.first().is_some_and(|a| a == "resume" || a == "fork");
        flag || codex_word
    }

    /// The names the program may have in a folder of PATH. On Windows a tool installed by npm is a `.cmd`
    /// file (Claude Code's own installer gives an `.exe`, and its `.cmd` is not taken, as before).
    pub fn file_names(self) -> Vec<String> {
        let command = self.command();
        if cfg!(windows) {
            if self == Tool::Claude {
                vec![format!("{command}.exe")]
            } else {
                vec![format!("{command}.exe"), format!("{command}.cmd")]
            }
        } else {
            vec![command.to_string()]
        }
    }
}

/// The home folder.
fn home() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).filter(|v| !v.is_empty()).map(PathBuf::from)
}

fn folder_from(variable: &str, default: &str) -> Option<PathBuf> {
    match std::env::var_os(variable).filter(|v| !v.is_empty()) {
        Some(given) => Some(PathBuf::from(given)),
        None => Some(home()?.join(default)),
    }
}

/// Codex's sessions folder: `CODEX_HOME`, else `~/.codex`, then `sessions`.
pub fn codex_sessions() -> Option<PathBuf> {
    folder_from("CODEX_HOME", ".codex").map(|f| f.join("sessions"))
}

/// Grok's sessions folder: `GROK_HOME`, else `~/.grok`, then `sessions`.
pub fn grok_sessions() -> Option<PathBuf> {
    folder_from("GROK_HOME", ".grok").map(|f| f.join("sessions"))
}

fn is_id(text: &str) -> bool {
    text.len() == 36
        && text.char_indices().all(|(i, c)| if [8, 13, 18, 23].contains(&i) { c == '-' } else { c.is_ascii_hexdigit() })
}

/// Grok's record of a session: `<sessions>/<folder key>/<id>/updates.jsonl`, under whichever key.
pub fn grok_record(sessions: &Path, id: &str) -> Option<PathBuf> {
    if !is_id(id) {
        return None;
    }
    std::fs::read_dir(sessions).ok()?.flatten().map(|e| e.path().join(id).join("updates.jsonl")).find(|p| p.is_file())
}

/// Codex's id in a rollout's file name (`rollout-<time>-<id>.jsonl`).
pub fn codex_id_of(rollout: &Path) -> Option<String> {
    let stem = rollout.file_stem()?.to_str()?;
    let id = stem.get(stem.len().checked_sub(36)?..)?;
    is_id(id).then(|| id.to_string())
}

/// The working folder a rollout names on its first line (`session_meta`).
fn rollout_folder(rollout: &Path) -> Option<String> {
    use std::io::BufRead;
    let file = std::fs::File::open(rollout).ok()?;
    let mut first = String::new();
    std::io::BufReader::new(file).take(256 * 1024).read_line(&mut first).ok()?;
    let line: serde_json::Value = serde_json::from_str(first.trim()).ok()?;
    line.get("payload")?.get("cwd")?.as_str().map(str::to_string)
}

use std::io::Read as _;

fn same_folder(a: &str, b: &str) -> bool {
    let tidy = |s: &str| {
        let s = s.trim_end_matches(['/', '\\']).replace('\\', "/");
        if cfg!(windows) { s.to_lowercase() } else { s }
    };
    tidy(a) == tidy(b)
}

/// Codex's rollout of the conversation it started in `folder` since `since`: the newest rollout of the last
/// two days' folders, written since then (a minute's grace for clocks), whose first line names that folder.
pub fn codex_record_since(sessions: &Path, folder: &Path, since: SystemTime) -> Option<PathBuf> {
    let floor = since.checked_sub(Duration::from_secs(60)).unwrap_or(since);
    let wanted = folder.display().to_string();
    let mut found: Option<(SystemTime, PathBuf)> = None;
    for year in std::fs::read_dir(sessions).ok()?.flatten() {
        for month in std::fs::read_dir(year.path()).into_iter().flatten().flatten() {
            for day in std::fs::read_dir(month.path()).into_iter().flatten().flatten() {
                for file in std::fs::read_dir(day.path()).into_iter().flatten().flatten() {
                    let path = file.path();
                    let named = path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("rollout-") && n.ends_with(".jsonl"));
                    let Some(written) = file.metadata().ok().and_then(|m| m.modified().ok()) else { continue };
                    if !named || written < floor || found.as_ref().is_some_and(|(t, _)| *t >= written) {
                        continue;
                    }
                    if rollout_folder(&path).is_some_and(|cwd| same_folder(&cwd, &wanted)) {
                        found = Some((written, path));
                    }
                }
            }
        }
    }
    found.map(|(_, path)| path)
}

/// Codex's rollout with this id, in any dated folder.
pub fn codex_record_with_id(sessions: &Path, id: &str) -> Option<PathBuf> {
    if !is_id(id) {
        return None;
    }
    let tail = format!("{id}.jsonl");
    for year in std::fs::read_dir(sessions).ok()?.flatten() {
        for month in std::fs::read_dir(year.path()).into_iter().flatten().flatten() {
            for day in std::fs::read_dir(month.path()).into_iter().flatten().flatten() {
                for file in std::fs::read_dir(day.path()).into_iter().flatten().flatten() {
                    if file.file_name().to_str().is_some_and(|n| n.ends_with(&tail)) {
                        return Some(file.path());
                    }
                }
            }
        }
    }
    None
}

/// How freely a session may act: Manual asks before changes, Auto lets ordinary work through and stops
/// on risky actions, Bypass checks nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Manual,
    Auto,
    Bypass,
}

impl Mode {
    pub fn from_name(name: &str) -> Option<Mode> {
        match name.trim().to_ascii_lowercase().as_str() {
            "manual" | "default" | "ask" => Some(Mode::Manual),
            "auto" => Some(Mode::Auto),
            "bypass" | "bypasspermissions" | "skip" | "dangerously-skip-permissions" => Some(Mode::Bypass),
            _ => None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Mode::Manual => "manual",
            Mode::Auto => "auto",
            Mode::Bypass => "bypass",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "3f2b8c1e-0a4d-4e6f-9b7a-2c5d8e1f0a3b";

    #[test]
    fn names_are_read_as_castle_writes_them() {
        assert_eq!(Tool::from_name(" Codex "), Some(Tool::Codex));
        assert_eq!(Tool::from_name("agy"), Some(Tool::Agy));
        assert_eq!(Tool::from_name("gemini"), Some(Tool::Agy));
        assert_eq!(Tool::from_name("cursor"), None);
        assert_eq!(ALL.map(Tool::id), ["claude", "codex", "gemini", "grok"]);
        assert_eq!(ALL.map(Tool::command), ["claude", "codex", "agy", "grok"]);
    }

    #[test]
    fn each_tool_starts_and_resumes_in_its_own_words() {
        assert_eq!(Tool::Claude.start_args(ID, None).unwrap(), ["--session-id", ID]);
        assert_eq!(Tool::Claude.start_args(ID, Some(ID)).unwrap(), ["--resume", ID]);
        assert_eq!(Tool::Grok.start_args(ID, None).unwrap(), ["--session-id", ID]);
        assert_eq!(Tool::Grok.start_args(ID, Some(ID)).unwrap(), ["--resume", ID]);
        assert!(Tool::Codex.start_args(ID, None).unwrap().is_empty());
        assert_eq!(Tool::Codex.start_args(ID, Some("c0dec0de-0000-4000-8000-000000000001")).unwrap(), ["resume", "c0dec0de-0000-4000-8000-000000000001"]);
        assert!(Tool::Agy.start_args(ID, None).unwrap().is_empty());
        assert!(Tool::Agy.start_args(ID, Some(ID)).unwrap_err().contains("cannot pick"));
    }

    #[test]
    fn project_arguments_that_pick_another_conversation_are_seen() {
        let v = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(Tool::Claude.picks_session(&v(&["--resume=x"])));
        assert!(Tool::Grok.picks_session(&v(&["-c"])));
        assert!(Tool::Codex.picks_session(&v(&["resume", "x"])));
        assert!(!Tool::Claude.picks_session(&v(&["resume"])), "a word, not a flag, for Claude Code");
        assert!(!Tool::Codex.picks_session(&v(&["--model", "x"])));
    }

    #[test]
    fn records_are_found_where_each_tool_keeps_them() {
        let root = std::env::temp_dir().join(format!("castle-node-tool-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        // Grok: under any folder key
        let grok = root.join("grok");
        std::fs::create_dir_all(grok.join("key-a").join(ID)).unwrap();
        assert_eq!(grok_record(&grok, ID), None);
        std::fs::write(grok.join("key-a").join(ID).join("updates.jsonl"), b"{}\n").unwrap();
        assert_eq!(grok_record(&grok, ID), Some(grok.join("key-a").join(ID).join("updates.jsonl")));
        assert_eq!(grok_record(&grok, "../x"), None);
        // Codex: the rollout of this folder, written since the start
        let codex = root.join("codex");
        let day = codex.join("2026").join("12").join("17");
        std::fs::create_dir_all(&day).unwrap();
        let work = root.join("work");
        let other = day.join(format!("rollout-2026-12-17T07-00-00-aaaaaaaa-0000-4000-8000-000000000001.jsonl"));
        let mine = day.join(format!("rollout-2026-12-17T07-01-00-{ID}.jsonl"));
        let meta = |folder: &Path| format!("{{\"type\":\"session_meta\",\"payload\":{{\"cwd\":{}}}}}\n", serde_json::to_string(&folder.display().to_string()).unwrap());
        std::fs::write(&other, meta(&root.join("elsewhere"))).unwrap();
        let started = SystemTime::now();
        std::fs::write(&mine, meta(&work)).unwrap();
        assert_eq!(codex_record_since(&codex, &work, started), Some(mine.clone()));
        assert_eq!(codex_id_of(&mine).as_deref(), Some(ID));
        assert_eq!(codex_record_with_id(&codex, ID), Some(mine.clone()));
        assert_eq!(codex_record_since(&codex, &root.join("nobody"), started), None);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn each_tool_hears_the_mode_in_its_own_words() {
        assert_eq!(Tool::Claude.mode_args(Mode::Auto).unwrap(), ["--permission-mode", "auto"]);
        assert_eq!(Tool::Claude.mode_args(Mode::Manual).unwrap(), ["--permission-mode", "manual"]);
        assert_eq!(Tool::Claude.mode_args(Mode::Bypass).unwrap(), ["--dangerously-skip-permissions"]);
        assert_eq!(Tool::Codex.mode_args(Mode::Auto).unwrap(), ["--approve-for-me"]);
        assert_eq!(Tool::Codex.mode_args(Mode::Bypass).unwrap(), ["--dangerously-bypass-approvals-and-sandbox"]);
        assert_eq!(Tool::Agy.mode_args(Mode::Auto).unwrap(), ["--mode", "auto"]);
        assert!(Tool::Agy.mode_args(Mode::Manual).unwrap().is_empty());
        assert!(Tool::Grok.mode_args(Mode::Manual).unwrap().is_empty());
        assert!(Tool::Grok.mode_args(Mode::Auto).is_err());
        assert_eq!(Mode::from_name(" Bypass "), Some(Mode::Bypass));
        assert_eq!(Mode::from_name("yolo"), None);
        assert!(Tool::Claude.sets_mode(&["--permission-mode=plan".into()]));
        assert!(!Tool::Claude.sets_mode(&["--model".into(), "opus".into()]));
    }

}
