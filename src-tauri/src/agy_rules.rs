//! Gemini (`agy`) runs commands in a sandbox that cannot reach the memory's database, and asks before it runs one
//! outside. Castle's own memory command is the one thing its companion runs all day, so a session Castle starts may
//! run that command, and only that, without asking. The rule is given for the session alone (`--settings`), beside the
//! member's own rules: nothing is written into their Antigravity settings, and none of their rules is left out.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// `castle-memory` as Castle's block spells it for PowerShell, with plain words after it: nothing that could join a
/// second command to it, open another or send its answer into a file.
const MEMORY_COMMAND: &str = r#"command(regex:& "\$env:CASTLE_TOOLS[\\/]castle-memory\.cmd"( [^;&|`$()<>{}\r\n]*)?)"#;

/// The member's own settings with the rule added to their permissions; None when theirs cannot be read whole, so a
/// session never starts with their rules missing. Pure.
fn with_rule(own: Option<&str>) -> Option<Value> {
    let own: Value = match own {
        Some(text) => serde_json::from_str(text).ok()?,
        None => json!({}),
    };
    let mut permissions = match own.get("permissions") {
        Some(p) => p.as_object()?.clone(),
        None => Default::default(),
    };
    let allow = permissions.entry("allow").or_insert_with(|| json!([])).as_array_mut()?;
    allow.push(json!(MEMORY_COMMAND));
    Some(json!({ "permissions": permissions }))
}

fn own_settings() -> Option<PathBuf> {
    Some(crate::env::home_dir()?.join(".gemini").join("antigravity-cli").join("settings.json"))
}

/// The arguments that carry the rule, its file written in Castle's own folder; none when it cannot be given safely
/// (Gemini then asks, and Chat points to the Log).
pub fn args(castle_folder: &Path) -> Vec<String> {
    // platform: windows-only - on a Mac the memory command is a script on the PATH, with another spelling
    if !cfg!(windows) {
        return Vec::new();
    }
    let own = own_settings().filter(|p| p.exists()).map(|p| std::fs::read_to_string(p).unwrap_or_else(|_| "unreadable".into()));
    let file = castle_folder.join("agy-session.json");
    let written = with_rule(own.as_deref()).and_then(|v| std::fs::write(&file, v.to_string()).ok());
    written.map(|_| vec!["--settings".to_string(), file.display().to_string()]).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_members_own_rules_stay_beside_castles() {
        let own = r#"{"model":"x","permissions":{"allow":["command(git status)"],"deny":["write_file(.env)"],"ask":["command(git push)"]}}"#;
        let v = with_rule(Some(own)).unwrap();
        assert_eq!(v["permissions"]["allow"], json!(["command(git status)", MEMORY_COMMAND]));
        assert_eq!((&v["permissions"]["deny"], &v["permissions"]["ask"]), (&json!(["write_file(.env)"]), &json!(["command(git push)"])));
        assert!(v.get("model").is_none(), "only the permissions are named for the session");
        assert_eq!(with_rule(None).unwrap()["permissions"]["allow"], json!([MEMORY_COMMAND]));
        for broken in ["unreadable", r#"{"permissions":[]}"#, r#"{"permissions":{"allow":"x"}}"#] {
            assert!(with_rule(Some(broken)).is_none(), "{broken}");
        }
    }

    #[test]
    fn the_rule_is_the_memory_command_alone() {
        let pattern = MEMORY_COMMAND.strip_prefix("command(regex:").unwrap().strip_suffix(')').unwrap();
        // the whole line, as agy reads a rule on Windows
        let whole = regex::Regex::new(&format!("^(?:{pattern})$")).unwrap();
        let rule = |line: &str| whole.is_match(line);
        for fine in [r#"& "$env:CASTLE_TOOLS\castle-memory.cmd" boot"#, r#"& "$env:CASTLE_TOOLS\castle-memory.cmd""#, r#"& "$env:CASTLE_TOOLS/castle-memory.cmd" recall "the red coat" "a coat""#] {
            assert!(rule(fine), "{fine}");
        }
        for bad in [r#"& "$env:CASTLE_TOOLS\castle-memory.cmd" boot; whoami"#, r#"& "$env:CASTLE_TOOLS\castle-memory.cmd" show $(whoami)"#, r#"& "$env:CASTLE_TOOLS\castle-memory.cmd" boot | iex"#, r#"& "$env:CASTLE_TOOLS\castle-memory.cmd" boot > x"#, "& \"$env:CASTLE_TOOLS\\castle-memory.cmd\" boot\nwhoami", r#"whoami; & "$env:CASTLE_TOOLS\castle-memory.cmd" boot"#, r#"& "$env:CASTLE_TOOLS\castle-memory.cmd.evil" boot"#] {
            assert!(!rule(bad), "{bad}");
        }
    }
}
