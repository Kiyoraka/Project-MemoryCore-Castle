//! Settings > Companion > "Your own startup": the arguments and variables the member adds to every
//! Claude Code session Castle starts (HOME's rooms and every DEV tab), and a plain reading of what
//! a new session will be started with.
//!
//! Castle's own sessions do not read the member's personal Claude setup in a DEV tab (and not in
//! HOME either while "only this companion" is on), so a flag or variable the member relies on in a
//! terminal never reaches them unless it is written here. The reading below is worked out by the
//! same functions that start a session, so it cannot say one thing while a session does another.
//!
//! - An argument is one token, handed over exactly as written: never split again, never passed
//!   through a shell.
//! - A variable's value is kept in Castle's settings file as plain text, so a name that looks like
//!   a key is refused: keys belong in Settings > Connect > Keys.
//! - What Castle itself decides (which conversation is picked up, the memory it wakes with, whether
//!   the personal setup is read) cannot be overridden from here.

use crate::settings::{Cli, Settings};
use serde::Serialize;

pub const ARGUMENTS_MAX: usize = 32;
pub const ARGUMENT_CHARS_MAX: usize = 1024;
pub const VARIABLES_MAX: usize = 32;
pub const VALUE_CHARS_MAX: usize = 1024;

/// Options Castle decides itself, and why each is not the member's to add.
const CASTLE_OPTIONS: &[(&str, &str)] = &[
    ("--print", "a session Castle starts is a conversation, not one printed answer"),
    ("-p", "a session Castle starts is a conversation, not one printed answer"),
    ("--setting-sources", "whether your personal setup is read is the \"Only this companion\" switch"),
    ("--strict-mcp-config", "whether your personal setup is read is the \"Only this companion\" switch"),
    ("--append-system-prompt-file", "Castle hands the memory over with it"),
    ("--resume", "Castle picks the conversation up itself (Settings > Companion > When HOME wakes)"),
    ("-r", "Castle picks the conversation up itself (Settings > Companion > When HOME wakes)"),
    ("--continue", "Castle picks the conversation up itself (Settings > Companion > When HOME wakes)"),
    ("-c", "Castle picks the conversation up itself (Settings > Companion > When HOME wakes)"),
    ("--session-id", "Castle names the session itself"),
    ("--", "it ends the options, so everything Castle adds after it would be read as words"),
    ("--agents", "Castle hands your kept agents over itself (castle-memory agent on), and an agents file here would stop the session at once"),
];

/// Variable names Castle sets or takes away itself.
const CASTLE_VARIABLES: &[&str] = &["PATH", "TERM", "DISABLE_AUTO_COMPACT", "CLAUDE_CODE_DISABLE_AUTO_MEMORY", "CLAUDE_CODE_DISABLE_CLAUDE_MDS"];

/// Name endings that mark a secret: its value would sit in the settings file as plain text.
const SECRET_ENDINGS: &[&str] = &["_KEY", "_TOKEN", "_SECRET", "_PASSWORD"];

fn plain_text(text: &str, max: usize) -> bool {
    text.chars().count() <= max && !text.contains(['\0', '\r', '\n'])
}

/// Why this argument cannot be added, or None. Pure.
pub fn argument_refusal(argument: &str) -> Option<String> {
    if argument.is_empty() {
        return Some("An empty line is not an argument.".into());
    }
    if !plain_text(argument, ARGUMENT_CHARS_MAX) {
        return Some(format!("An argument is one line of at most {ARGUMENT_CHARS_MAX} characters."));
    }
    CASTLE_OPTIONS
        .iter()
        .find(|(option, _)| argument == *option || (option.starts_with("--") && argument.starts_with(&format!("{option}="))))
        .map(|(option, why)| format!("{option}: {why}."))
}

/// Why this variable cannot be added, or None. Pure.
pub fn variable_refusal(name: &str, value: &str) -> Option<String> {
    let mut chars = name.chars();
    let named = chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && chars.all(|c| c.is_ascii_alphanumeric() || c == '_') && name.len() <= 80;
    if !named {
        return Some(format!("\"{name}\" is not a variable name (letters, digits and _, not starting with a digit)."));
    }
    let upper = name.to_ascii_uppercase();
    if upper.starts_with("CASTLE_") || CASTLE_VARIABLES.contains(&upper.as_str()) || crate::env::NEVER_INHERITED.contains(&upper.as_str()) {
        return Some(format!("{name}: Castle sets or removes this one itself."));
    }
    if upper == "CLAUDE_CONFIG_DIR" {
        return Some(format!("{name}: Castle reads Claude Code's records in its usual folder, so Chat would stay empty with another one."));
    }
    if SECRET_ENDINGS.iter().any(|ending| upper.ends_with(ending)) {
        return Some(format!("{name}: this looks like a key, and a value here is kept as plain text. Keys belong in Settings > Connect > Keys."));
    }
    if !plain_text(value, VALUE_CHARS_MAX) {
        return Some(format!("{name}: a value is one line of at most {VALUE_CHARS_MAX} characters."));
    }
    None
}

/// The arguments that can be handed over, in the member's order, and why each other one was left
/// out. Edge spaces go (a stray "--flag " would reach the CLI as an unknown option); spaces inside
/// stay. Pure.
pub fn checked_arguments(arguments: &[String]) -> (Vec<String>, Vec<String>) {
    let mut kept = Vec::new();
    let mut refused = Vec::new();
    for argument in arguments.iter().map(|a| a.trim()) {
        match argument_refusal(argument) {
            Some(why) => refused.push(why),
            None if kept.len() >= ARGUMENTS_MAX => refused.push(format!("{argument}: at most {ARGUMENTS_MAX} arguments.")),
            None => kept.push(argument.to_string()),
        }
    }
    (kept, refused)
}

/// The same for variables; a name written twice keeps its last value (names compared without case,
/// as Windows does). Pure.
pub fn checked_variables(variables: &[(String, String)]) -> (Vec<(String, String)>, Vec<String>) {
    let mut kept: Vec<(String, String)> = Vec::new();
    let mut refused = Vec::new();
    for (name, value) in variables.iter().map(|(n, v)| (n.trim(), v.trim())) {
        if let Some(why) = variable_refusal(name, value) {
            refused.push(why);
            continue;
        }
        kept.retain(|(k, _)| !k.eq_ignore_ascii_case(name));
        if kept.len() >= VARIABLES_MAX {
            refused.push(format!("{name}: at most {VARIABLES_MAX} variables."));
            continue;
        }
        kept.push((name.to_string(), value.to_string()));
    }
    (kept, refused)
}

/// The member's own arguments for a Claude Code session, checked again as they are used (a settings
/// file edited by hand is not trusted). Empty for another CLI.
pub fn own_arguments(settings: &Settings) -> Vec<String> {
    if settings.cli != Cli::Claude {
        return Vec::new();
    }
    checked_arguments(&settings.claude_arguments).0
}

/// The member's own variables for a Claude Code session. They go in first, so anything Castle sets
/// after them wins.
pub fn own_variables(settings: &Settings) -> Vec<(String, String)> {
    if settings.cli != Cli::Claude {
        return Vec::new();
    }
    checked_variables(&settings.claude_variables).0
}

/// Whether the wake greeting needs `--` before it: one of the member's arguments may take several
/// values (`--add-dir`, `--mcp-config`), and Claude Code would then read the greeting as one more
/// value. `--` ends the options (seen live, Claude Code 2.1.345).
pub fn prompt_needs_separator(settings: &Settings) -> bool {
    !own_arguments(settings).is_empty()
}

/// The permission mode a session starts in, read from its arguments, and where that came from.
/// `personal_default`: `permissions.defaultMode` of the member's own Claude settings, when this
/// session reads them. Pure.
pub fn permission_mode(arguments: &[String], personal_default: Option<&str>) -> (String, &'static str) {
    if arguments.iter().any(|a| a == "--dangerously-skip-permissions") {
        return ("bypassPermissions".into(), "argument");
    }
    let named = arguments.iter().enumerate().rev().find_map(|(at, a)| match a.strip_prefix("--permission-mode=") {
        Some(mode) => Some(mode.to_string()),
        None if a == "--permission-mode" => arguments.get(at + 1).cloned(),
        None => None,
    });
    match (named, personal_default) {
        (Some(mode), _) => (mode, "argument"),
        (None, Some(mode)) => (mode.to_string(), "personal"),
        (None, None) => (String::new(), "claude"),
    }
}

/// `permissions.defaultMode` from a Claude Code settings file's text, nothing else of it. Pure.
pub fn default_mode_of(text: &str) -> Option<String> {
    let parsed: serde_json::Value = serde_json::from_str(text).ok()?;
    parsed.get("permissions")?.get("defaultMode")?.as_str().filter(|mode| plain_text(mode, 40) && !mode.is_empty()).map(str::to_string)
}

fn personal_default_mode() -> Option<String> {
    let file = crate::env::home_dir()?.join(".claude").join("settings.json");
    default_mode_of(&std::fs::read_to_string(file).ok()?)
}

/// Variables Castle itself was started with that steer Claude Code, which a session inherits
/// unasked: names only. Pure.
pub fn inherited_names(environment: impl Iterator<Item = String>) -> Vec<String> {
    let mut names: Vec<String> = environment
        .filter(|name| {
            let upper = name.to_ascii_uppercase();
            (upper.starts_with("CLAUDE_") || upper.starts_with("ANTHROPIC_") || upper.starts_with("DISABLE_") || upper.starts_with("MAX_THINKING") || upper.starts_with("MCP_"))
                && !crate::env::NEVER_INHERITED.contains(&upper.as_str())
                && !SECRET_ENDINGS.iter().any(|ending| upper.ends_with(ending))
        })
        .collect();
    names.sort();
    names.dedup();
    names
}

/// One kind of session, as it will be started.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Seat {
    /// The launch switches and the member's own arguments, in the order they are handed over.
    pub arguments: Vec<String>,
    /// The member's own variables: names only.
    pub variables: Vec<String>,
    /// The permission mode's name, empty when nothing here sets it (Claude Code then decides).
    pub mode: String,
    /// "argument", "personal" (the member's own Claude settings) or "claude" (Claude Code's default).
    pub mode_from: String,
    /// Whether the member's personal Claude setup is read by this session.
    pub personal: bool,
}

/// What a new session will be started with.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    /// False with another CLI: none of this applies.
    pub claude: bool,
    pub home: Seat,
    pub dev: Seat,
    pub inherited: Vec<String>,
}

/// The reading, from the settings, the member's own default mode, and Castle's environment. Pure.
pub fn preview_of(settings: &Settings, personal_default: Option<&str>, environment: impl Iterator<Item = String>) -> Preview {
    if settings.cli != Cli::Claude {
        return Preview::default();
    }
    let arguments = crate::session::launch_switch_args(settings);
    let variables: Vec<String> = own_variables(settings).into_iter().map(|(name, _)| name).collect();
    let seat = |personal: bool| {
        let (mode, from) = permission_mode(&arguments, personal_default.filter(|_| personal));
        Seat { arguments: arguments.clone(), variables: variables.clone(), mode, mode_from: from.into(), personal }
    };
    let taken: Vec<String> = variables.iter().map(|name| name.to_ascii_uppercase()).collect();
    Preview {
        claude: true,
        // HOME reads the personal setup unless the member keeps Castle to this companion; a DEV tab never does
        home: seat(!settings.only_this_companion),
        dev: seat(false),
        inherited: inherited_names(environment).into_iter().filter(|name| !taken.contains(&name.to_ascii_uppercase())).collect(),
    }
}

/// Settings > Companion: what a new session will be started with, as the settings stand now.
#[tauri::command]
pub fn launch_preview(store: tauri::State<'_, crate::settings::SettingsStore>) -> Preview {
    preview_of(&store.get(), personal_default_mode().as_deref(), std::env::vars_os().filter_map(|(name, _)| name.into_string().ok()))
}

/// What of a draft would be kept, and why the rest would not.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Checked {
    pub arguments: Vec<String>,
    pub variables: Vec<(String, String)>,
    pub refused: Vec<String>,
}

/// Settings > Companion: checks a draft before it is saved, so the page shows what is left out.
#[tauri::command]
pub fn launch_check(arguments: Vec<String>, variables: Vec<(String, String)>) -> Checked {
    let (arguments, mut refused) = checked_arguments(&arguments);
    let (variables, more) = checked_variables(&variables);
    refused.extend(more);
    Checked { arguments, variables, refused }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(list: &[&str]) -> Vec<String> {
        list.iter().map(|w| w.to_string()).collect()
    }

    fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect()
    }

    #[test]
    fn an_argument_is_one_token_kept_as_written() {
        let (kept, refused) = checked_arguments(&words(&["--model ", "  two words", "--add-dir", "C:\\My Projects\\shop", "quote\"inside"]));
        assert_eq!(kept, words(&["--model", "two words", "--add-dir", "C:\\My Projects\\shop", "quote\"inside"]), "edge spaces go, inner ones stay, nothing is split");
        assert!(refused.is_empty());
    }

    #[test]
    fn what_castle_decides_itself_is_refused_with_the_reason() {
        for option in ["-p", "--print", "--resume", "-r", "--continue", "-c", "--session-id", "--setting-sources", "--setting-sources=user", "--strict-mcp-config", "--append-system-prompt-file", "--agents", "--agents={}"] {
            let (kept, refused) = checked_arguments(&words(&[option]));
            assert!(kept.is_empty() && refused.len() == 1, "{option}");
        }
        // a look-alike is the member's own business
        for option in ["--printer", "-pp", "--resumed", "--model", "--add-dir", "--plugin-dir", "--permission-mode", "--dangerously-skip-permissions"] {
            assert!(argument_refusal(option).is_none(), "{option}");
        }
        assert!(argument_refusal("").is_some() && argument_refusal("a\nb").is_some() && argument_refusal(&"x".repeat(ARGUMENT_CHARS_MAX + 1)).is_some());
        let many: Vec<String> = (0..ARGUMENTS_MAX + 3).map(|n| format!("--flag{n}")).collect();
        let (kept, refused) = checked_arguments(&many);
        assert_eq!((kept.len(), refused.len()), (ARGUMENTS_MAX, 3));
    }

    #[test]
    fn the_end_of_options_is_not_the_members_to_add() {
        assert!(argument_refusal("--").unwrap().contains("read as words"));
        assert_eq!(checked_arguments(&[" -- ".into(), "--verbose".into()]).0, ["--verbose"]);
    }

    #[test]
    fn a_variable_needs_a_name_castle_does_not_own_and_is_no_key() {
        let (kept, refused) = checked_variables(&pairs(&[(" MAX_THINKING_TOKENS ", " 32000 "), ("Feature_X", ""), ("max_thinking_tokens", "8000")]));
        assert_eq!(kept, pairs(&[("Feature_X", ""), ("max_thinking_tokens", "8000")]), "trimmed; an empty value is a value; the name written twice keeps its last");
        assert!(refused.is_empty());
        for name in ["PATH", "path", "TERM", "CASTLE_TOOLS", "castle_cli", "CLAUDECODE", "OPENAI_API_KEY", "CLAUDE_CODE_DISABLE_CLAUDE_MDS", "DISABLE_AUTO_COMPACT"] {
            assert!(variable_refusal(name, "1").unwrap().contains("Castle sets or removes"), "{name}");
        }
        for name in ["ANTHROPIC_API_KEY", "GITHUB_TOKEN", "my_secret", "DB_PASSWORD"] {
            assert!(variable_refusal(name, "1").unwrap().contains("Keys"), "{name}");
        }
        for name in ["", "1ST", "A B", "A=B", "É"] {
            assert!(variable_refusal(name, "1").unwrap().contains("not a variable name"), "{name:?}");
        }
        assert!(variable_refusal("Claude_Config_Dir", "D:/claude").unwrap().contains("Chat would stay empty"));
        assert!(variable_refusal("OK", "a\nb").is_some());
        assert!(variable_refusal("TOKENS_MAX", "1").is_none() && variable_refusal("KEYBOARD", "1").is_none(), "only the ending marks a key");
    }

    #[test]
    fn only_claude_code_is_given_them() {
        let own = Settings { claude_arguments: words(&["--add-dir", "D:/x", "--resume"]), claude_variables: pairs(&[("A", "1"), ("PATH", "x")]), ..Settings::default() };
        assert_eq!(own_arguments(&own), words(&["--add-dir", "D:/x"]), "checked again as they are used");
        assert_eq!(own_variables(&own), pairs(&[("A", "1")]));
        assert!(prompt_needs_separator(&own) && !prompt_needs_separator(&Settings::default()));
        let codex = Settings { cli: Cli::Codex, ..own };
        assert!(own_arguments(&codex).is_empty() && own_variables(&codex).is_empty() && !prompt_needs_separator(&codex));
    }

    #[test]
    fn reads_the_permission_mode_from_what_is_handed_over() {
        assert_eq!(permission_mode(&words(&["--chrome"]), None), (String::new(), "claude"));
        assert_eq!(permission_mode(&words(&["--chrome"]), Some("auto")), ("auto".into(), "personal"));
        assert_eq!(permission_mode(&words(&["--permission-mode", "plan"]), Some("auto")), ("plan".into(), "argument"));
        assert_eq!(permission_mode(&words(&["--permission-mode=plan", "--permission-mode", "acceptEdits"]), None), ("acceptEdits".into(), "argument"), "the last one wins");
        assert_eq!(permission_mode(&words(&["--permission-mode", "plan", "--dangerously-skip-permissions"]), None).0, "bypassPermissions");
        assert_eq!(default_mode_of(r#"{"permissions":{"defaultMode":"bypassPermissions","allow":["x"]},"env":{"SECRET":"s"}}"#).as_deref(), Some("bypassPermissions"));
        assert!(default_mode_of("{}").is_none() && default_mode_of("not json").is_none() && default_mode_of(r#"{"permissions":{"defaultMode":7}}"#).is_none());
    }

    #[test]
    fn the_reading_follows_the_settings() {
        let environment = || words(&["CLAUDE_CODE_SOMETHING", "ANTHROPIC_MODEL", "ANTHROPIC_API_KEY", "CLAUDECODE", "HOME", "DISABLE_TELEMETRY", "claude_code_mine"]).into_iter();
        let none = preview_of(&Settings { cli: Cli::Codex, ..Settings::default() }, Some("auto"), environment());
        assert_eq!(none, Preview::default());

        let plain = preview_of(&Settings::default(), Some("bypassPermissions"), environment());
        assert!(plain.claude && plain.home.personal && !plain.dev.personal);
        assert_eq!((plain.home.mode.as_str(), plain.home.mode_from.as_str()), ("bypassPermissions", "personal"), "HOME reads the member's own default");
        assert_eq!((plain.dev.mode.as_str(), plain.dev.mode_from.as_str()), ("", "claude"), "a DEV tab never does");
        assert_eq!(plain.inherited, words(&["ANTHROPIC_MODEL", "CLAUDE_CODE_SOMETHING", "DISABLE_TELEMETRY", "claude_code_mine"]), "names only, no key, nothing Castle removes");

        let own = Settings {
            only_this_companion: true,
            claude_skip_permissions: true,
            claude_arguments: words(&["--add-dir", "D:/x"]),
            claude_variables: pairs(&[("CLAUDE_CODE_MINE", "1")]),
            ..Settings::default()
        };
        let set = preview_of(&own, Some("plan"), environment());
        assert_eq!(set.home.arguments, words(&["--dangerously-skip-permissions", "--add-dir", "D:/x"]));
        assert_eq!(set.home, Seat { personal: false, ..set.dev.clone() });
        assert_eq!((set.dev.mode.as_str(), set.dev.mode_from.as_str()), ("bypassPermissions", "argument"));
        assert_eq!(set.dev.variables, words(&["CLAUDE_CODE_MINE"]));
        assert!(!set.inherited.iter().any(|name| name.eq_ignore_ascii_case("CLAUDE_CODE_MINE")), "the member's own value wins over an inherited one, so it is not listed twice");
    }

    #[test]
    fn a_draft_is_checked_whole() {
        let checked = launch_check(words(&["--add-dir", "-p"]), pairs(&[("A", "1"), ("PATH", "x")]));
        assert_eq!((checked.arguments, checked.variables, checked.refused.len()), (words(&["--add-dir"]), pairs(&[("A", "1")]), 2));
    }
}
