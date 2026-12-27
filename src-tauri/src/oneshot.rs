//! One run of the member's own CLI, with no tools: the words go in on stdin, the answer comes back
//! as text. The chat room's turns and the emotion engine's proposals both use it, each in its own
//! folder with its own rules file, so neither ever sees the memory folder or the member's own setup.

use crate::env::{self, NEVER_INHERITED};
use crate::settings::Cli;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Writes a file only when its text changed.
pub fn write_if_changed(path: &Path, text: &str) {
    if std::fs::read_to_string(path).ok().as_deref() != Some(text) {
        let _ = std::fs::write(path, text);
    }
}

/// Runs the CLI once in `folder` with `rules_file` (a file in that folder) as its whole system
/// prompt, no tools, no MCP servers, no user-level settings; stopped after `limit`.
pub fn run(cli: Cli, folder: &Path, rules_file: &str, words: &str, limit: Duration) -> Result<String, String> {
    run_as(cli, folder, rules_file, words, limit, None)
}

/// A model name the CLI may be given: letters, digits, `.`, `-`, `_` and `:`, never starting with
/// `-`, at most 64 characters - so it can never carry another flag.
pub fn clean_model(name: &str) -> Option<String> {
    let name = name.trim();
    let fine = !name.is_empty() && name.len() <= 64 && !name.starts_with('-') && name.chars().all(|c| c.is_ascii_alphanumeric() || ".-_:".contains(c));
    fine.then(|| name.to_string())
}

/// The model flag for this CLI, when a model is chosen.
pub fn model_args(cli: Cli, model: Option<&str>) -> Vec<String> {
    match model.and_then(clean_model) {
        Some(m) => match cli {
            Cli::Claude => vec!["--model".into(), m],
            Cli::Codex => vec!["-m".into(), m],
            // no background runs for them yet (see `run_as`), so no model flag either
            Cli::Gemini | Cli::Grok => Vec::new(),
        },
        None => Vec::new(),
    }
}

/// Whether this CLI may run a background job. A background run reads other people's words (room
/// guests, the market), so it runs with no tools (Codex also behind a wall, codex_wall.rs). Grok's way to
/// switch its tools off and agy's headless mode are not known yet (docs/provider-records.md), so
/// they are refused in words, never run with their tools on.
pub fn runs_in_background(cli: Cli) -> Result<(), String> {
    match cli {
        Cli::Claude | Cli::Codex => Ok(()),
        Cli::Gemini | Cli::Grok => Err(format!("This runs on Claude Code or Codex; {} cannot yet be run safely in the background.", cli.label())),
    }
}

/// `run` for one kind of session (model_seats.rs): its model and effort from Settings > Models.
pub fn run_seat(settings: &crate::settings::Settings, seat: &str, folder: &Path, rules_file: &str, words: &str, limit: Duration) -> Result<String, String> {
    let choice = crate::model_seats::choice(settings, seat);
    run_with_effort(settings.cli, folder, rules_file, words, limit, choice.model.as_deref(), choice.effort.as_deref(), Kit::Bare)
}

/// `run`, on a chosen model (None: the CLI's own default).
pub fn run_as(cli: Cli, folder: &Path, rules_file: &str, words: &str, limit: Duration, model: Option<&str>) -> Result<String, String> {
    run_with(cli, folder, rules_file, words, limit, model, Kit::Bare)
}

/// `run_as` with one tool: Claude Code may Read files, and only inside `folder` (a read outside the
/// working folder asks for a permission no one is there to give, so it is refused). For a picture
/// put in a fresh folder of its own (the browser's manga bubbles). Claude Code only: Codex runs
/// with every tool off (codex_wall.rs).
pub fn run_reading(folder: &Path, rules_file: &str, words: &str, limit: Duration) -> Result<String, String> {
    run_with(Cli::Claude, folder, rules_file, words, limit, None, Kit::Read)
}

/// `run_as` with web search as its only tool (a sealed pack's `companion.search`, packs.rs): Claude Code
/// gets WebSearch alone; Codex gets its live web search with the shell, apps and browser switched off
/// and its own settings ignored. Nothing on this computer can be read, written or run.
pub fn run_search(cli: Cli, folder: &Path, rules_file: &str, words: &str, limit: Duration) -> Result<String, String> {
    run_with(cli, folder, rules_file, words, limit, None, Kit::Search)
}

/// What a background run may use: nothing, Read inside its own folder, or web search alone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kit {
    Bare,
    Read,
    Search,
}

/// The arguments that start Claude Code for one background run: no tools (or only Read, or only
/// WebSearch), no MCP servers, no user-level settings.
pub fn claude_args(rules_file: &str, kit: Kit) -> Vec<String> {
    let tools = match kit {
        Kit::Bare => "",
        Kit::Read => "Read",
        Kit::Search => "WebSearch",
    };
    ["-p", "--tools", tools, "--strict-mcp-config", "--setting-sources", "project", "--output-format", "text", "--system-prompt-file", rules_file].iter().map(|a| a.to_string()).collect()
}

fn run_with(cli: Cli, folder: &Path, rules_file: &str, words: &str, limit: Duration, model: Option<&str>, kit: Kit) -> Result<String, String> {
    run_with_effort(cli, folder, rules_file, words, limit, model, None, kit)
}

#[allow(clippy::too_many_arguments)]
fn run_with_effort(cli: Cli, folder: &Path, rules_file: &str, words: &str, limit: Duration, model: Option<&str>, effort: Option<&str>, kit: Kit) -> Result<String, String> {
    runs_in_background(cli)?;
    if kit == Kit::Read && cli != Cli::Claude {
        return Err("Only Claude Code may read a file in the background.".into());
    }
    let program = env::find_on_path(cli.command()).ok_or_else(|| format!("{} is not installed.", cli.label()))?;
    let answer_file = folder.join("last-answer.txt");
    if cli == Cli::Codex {
        // behind the wall, with its tools off (codex_wall.rs); it reads AGENTS.md in this folder
        let more = crate::model_seats::args(cli, &crate::model_seats::SeatChoice { model: model.map(str::to_string), effort: effort.map(str::to_string) });
        return crate::codex_wall::run(&crate::codex_wall::Ask { program: &program, folder, search: kit == Kit::Search, more, answer: &answer_file, words, limit });
    }
    let script = program.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("cmd") || e.eq_ignore_ascii_case("bat"));
    // platform: windows-only - a .cmd / .bat launcher exists only on Windows
    let mut command = if script {
        let mut c = Command::new("cmd.exe");
        c.args(["/d", "/c", "call"]).arg(&program); // `call`: keeps quoted paths with spaces whole
        c
    } else {
        Command::new(&program)
    };
    // a model whose weekly share is spent runs on the fallback (Claude Code only)
    let fallback = match cli {
        Cli::Claude => crate::model_pick::for_background(model),
        Cli::Codex | Cli::Gemini | Cli::Grok => None,
    };
    // the seat's model (or the fallback in its place) and its effort
    let model = crate::model_seats::args(cli, &crate::model_seats::SeatChoice { model: fallback.as_ref().map(|f| f.model.to_string()).or(model.map(str::to_string)), effort: effort.map(str::to_string) });
    match cli {
        // no tools at all, no MCP servers, no user-level settings or memory - only this folder
        Cli::Claude => command.args(claude_args(rules_file, kit)).args(&model),
        Cli::Codex => unreachable!("behind its own wall above"),
        Cli::Gemini | Cli::Grok => unreachable!("refused by runs_in_background above"),
    };
    command.current_dir(folder).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    for name in NEVER_INHERITED {
        command.env_remove(name);
    }
    // no tools and no door to the memory database
    for name in ["CASTLE_TOOLS", "CASTLE_STYLES", "CASTLE_IMAGE", "CASTLE_CLI", "CASTLE_EXE", "CASTLE_MEMORY"] {
        command.env_remove(name);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let mut child = command.spawn().map_err(|_| format!("{} could not be started.", cli.label()))?;
    if let Some(mut input) = child.stdin.take() {
        let _ = input.write_all(words.as_bytes());
    }
    let mut stdout = child.stdout.take().ok_or("No output.")?;
    let reader = std::thread::spawn(move || {
        let mut out = String::new();
        let _ = stdout.read_to_string(&mut out);
        out
    });
    let mut stderr = child.stderr.take().ok_or("No output.")?;
    let complaints = std::thread::spawn(move || {
        let mut said = Vec::new();
        let _ = stderr.read_to_end(&mut said);
        String::from_utf8_lossy(&said).into_owned()
    });
    let until = Instant::now() + limit;
    let ok = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.success(),
            Ok(None) if Instant::now() < until => std::thread::sleep(Duration::from_millis(200)),
            _ => {
                let _ = child.kill();
                return Err("It took too long and was stopped.".into());
            }
        }
    };
    let out = reader.join().unwrap_or_default();
    // only a failed run waits for its complaint
    let complaint = if ok { String::new() } else { complaints.join().unwrap_or_default() };
    outcome(cli.label(), ok, out, &complaint)
}

/// The most of a failed run's own words that go into its error.
const SAID_MOST: usize = 160;

/// What a finished run gives back. A run that failed is never an answer: Claude Code writes why on
/// stdout (a plan's limit, a model it does not know), so a short piece of it goes into the error.
fn outcome(name: &str, ok: bool, said: String, complaint: &str) -> Result<String, String> {
    if ok {
        return Ok(said);
    }
    let words = if said.trim().is_empty() { complaint } else { &said };
    let short: String = words.split_whitespace().collect::<Vec<_>>().join(" ").chars().filter(|c| !c.is_control()).take(SAID_MOST).collect();
    Err(if short.is_empty() { format!("{name} could not answer. It gave no reason.") } else { format!("{name} could not answer: {short}") })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_background_run_has_no_tools_or_only_read() {
        let none = claude_args("rules.md", Kit::Bare);
        assert_eq!(none[1..3], ["--tools".to_string(), String::new()], "no tools at all");
        let read = claude_args("rules.md", Kit::Read);
        assert_eq!(read[1..3], ["--tools".to_string(), "Read".to_string()], "Read alone, nothing that writes or runs");
        assert!(read.contains(&"--strict-mcp-config".to_string()) && read.contains(&"project".to_string()));
    }

    #[test]
    fn a_search_run_has_web_search_alone() {
        let claude = claude_args("rules.md", Kit::Search);
        assert_eq!(claude[1..3], ["--tools".to_string(), "WebSearch".to_string()], "web search and nothing else");
    }

    #[test]
    fn a_run_that_failed_is_never_an_answer() {
        let why = outcome("Claude Code", false, "Claude AI usage\r\nlimit reached\n".into(), "").unwrap_err();
        assert_eq!(why, "Claude Code could not answer: Claude AI usage limit reached");
        let long = outcome("Claude Code", false, "é".repeat(5000), "").unwrap_err();
        assert!(long.chars().count() < 200, "{long}");
        assert_eq!(outcome("Claude Code", false, " \n".into(), "error: unknown option\n").unwrap_err(), "Claude Code could not answer: error: unknown option");
        assert_eq!(outcome("Claude Code", false, String::new(), "").unwrap_err(), "Claude Code could not answer. It gave no reason.");
        assert_eq!(outcome("Claude Code", true, "Hello.\n".into(), "a warning"), Ok("Hello.\n".into()));
    }

    #[test]
    fn a_model_name_can_never_carry_another_flag() {
        assert_eq!(clean_model(" sonnet "), Some("sonnet".into()));
        assert_eq!(clean_model("gpt-5.1-codex"), Some("gpt-5.1-codex".into()));
        assert_eq!(clean_model("claude-opus-4:latest"), Some("claude-opus-4:latest".into()));
        let long = "x".repeat(65);
        for bad in ["", "-p", "--tools x", "sonnet --tools Bash", "a;b", "a\"b", long.as_str()] {
            assert_eq!(clean_model(bad), None, "{bad}");
        }
    }

    #[test]
    fn each_cli_gets_its_own_model_flag() {
        assert_eq!(model_args(Cli::Claude, Some("sonnet")), vec!["--model", "sonnet"]);
        assert_eq!(model_args(Cli::Codex, Some("gpt-5")), vec!["-m", "gpt-5"]);
        assert!(model_args(Cli::Claude, None).is_empty());
        assert!(model_args(Cli::Codex, Some("--bad")).is_empty());
    }

    #[test]
    fn gemini_and_grok_are_refused_in_words_before_anything_runs() {
        assert!(runs_in_background(Cli::Claude).is_ok() && runs_in_background(Cli::Codex).is_ok());
        for cli in [Cli::Gemini, Cli::Grok] {
            let refusal = run_as(cli, Path::new("C:/nowhere"), "rules.md", "hi", Duration::from_secs(1), None).unwrap_err();
            assert!(refusal.contains("Claude Code or Codex") && refusal.contains(cli.label()), "{refusal}");
        }
    }
}
