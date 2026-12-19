//! The node's own command for its memory, as a session uses it: `memory boot|list|show|save|status`.
//! It opens node.db beside the running node and never starts the server. Exit codes: 0 done, 1 refused
//! (unknown kind, no such item, unreadable file), 2 usage.
//!
//! A session reaches it as `node-memory`, a small file the node writes into `<data>/bin` and puts first on
//! the session's PATH.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::Path;

use crate::config::NodeOptions;
use crate::memory::{is_kind, Memory, KINDS};
use crate::{projects, wake};

const USAGE: &str = "usage:
  memory boot [--project <name>]
  memory list [--kind <kind>]
  memory show --kind <kind> --key <key>
  memory save --kind <kind> --key <key> [--title <title>] (--file <path> | --stdin)
  memory status";

/// Runs `memory <verb> ...` (`args` starts at the verb). Output is UTF-8 without a BOM.
pub fn run(args: &[String], options: &NodeOptions, output: &mut dyn Write, input: &mut dyn Read) -> i32 {
    let verb = args.first().map(String::as_str).unwrap_or("");
    let (valued, flags): (&[&str], &[&str]) = match verb {
        "boot" => (&["--project"], &[]),
        "list" => (&["--kind"], &[]),
        "show" => (&["--kind", "--key"], &[]),
        "save" => (&["--kind", "--key", "--title", "--file"], &["--stdin"]),
        "status" => (&[], &[]),
        _ => return usage(output),
    };
    let Some(given) = parse(&args[1..], valued, flags) else { return usage(output) };
    let has = |name: &str| given.contains_key(name);
    if matches!(verb, "show" | "save") && (!has("--kind") || given.get("--key").is_none_or(|k| k.is_empty())) {
        return usage(output);
    }
    if verb == "save" && has("--file") == has("--stdin") {
        return usage(output);
    }
    let kind = given.get("--kind").map(String::as_str);
    if let Some(kind) = kind.filter(|k| !is_kind(k)) {
        let _ = writeln!(output, "unknown memory kind: {kind}. The kinds are: {}", KINDS.join(", "));
        return 1;
    }
    // The node makes its database when it starts; this command never makes one of its own.
    if !options.database_path().is_file() {
        let _ = writeln!(output, "the node has not been started on this machine yet, so it has no memory to read or write");
        return 1;
    }
    let done = Memory::open(&options.database_path()).and_then(|memory| match verb {
        "boot" => boot(&memory, given.get("--project").map(String::as_str).unwrap_or(""), options, output),
        "list" => list(&memory, kind, output),
        "show" => show(&memory, kind.unwrap(), &given["--key"], output),
        "save" => save(&memory, kind.unwrap(), &given, input, output),
        _ => status(&memory, output),
    });
    match done {
        Ok(code) => code,
        Err(error) => {
            let _ = writeln!(output, "the memory could not be reached: {error}");
            1
        }
    }
}

fn usage(output: &mut dyn Write) -> i32 {
    let _ = writeln!(output, "{USAGE}");
    2
}

fn parse(args: &[String], valued: &[&str], flags: &[&str]) -> Option<HashMap<String, String>> {
    let mut given = HashMap::new();
    let mut at = 0;
    while at < args.len() {
        let name = args[at].as_str();
        if flags.contains(&name) {
            given.insert(name.to_string(), String::new());
        } else {
            if !valued.contains(&name) || at + 1 >= args.len() || given.contains_key(name) {
                return None;
            }
            at += 1;
            given.insert(name.to_string(), args[at].clone());
        }
        at += 1;
    }
    Some(given)
}

/// The files that wake for a project: its own `wake` list, else the node's `wakeFiles`. An unreadable
/// projects.json wakes nothing; the start itself reports it.
pub fn wake_files_for(options: &NodeOptions, project: &str) -> Vec<String> {
    match projects::find(&options.projects_path(), project) {
        Ok(Some(entry)) => entry.wake.map(|list| list.into_iter().filter(|k| !k.trim().is_empty()).collect()).unwrap_or_else(|| options.wake_files.clone()),
        Ok(None) => options.wake_files.clone(),
        Err(_) => Vec::new(),
    }
}

/// The same text a started session of this project gets.
fn boot(memory: &Memory, project: &str, options: &NodeOptions, output: &mut dyn Write) -> Result<i32, String> {
    let text = wake::compose(&memory.all()?, project, &wake_files_for(options, project), &wake::machine_name());
    let _ = output.write_all(text.as_deref().unwrap_or("The memory on this node is empty.\n").as_bytes());
    Ok(0)
}

fn list(memory: &Memory, kind: Option<&str>, output: &mut dyn Write) -> Result<i32, String> {
    let _ = writeln!(output, "kind\tkey\ttitle\tsize\tupdated");
    let one_line = |s: &str| s.replace(['\t', '\r', '\n'], " ");
    for k in KINDS.iter().filter(|k| kind.is_none_or(|only| only == **k)) {
        for i in memory.list(k)? {
            let _ = writeln!(output, "{}\t{}\t{}\t{}\t{}", i.kind, i.key, one_line(&i.title), i.content.chars().count(), short_utc(&i.updated_utc));
        }
    }
    Ok(0)
}

fn show(memory: &Memory, kind: &str, key: &str, output: &mut dyn Write) -> Result<i32, String> {
    match memory.get(kind, key)? {
        Some(item) => {
            let _ = output.write_all(item.content.as_bytes());
            Ok(0)
        }
        None => {
            let _ = writeln!(output, "no item {kind}/{key} on this node");
            Ok(1)
        }
    }
}

fn save(memory: &Memory, kind: &str, given: &HashMap<String, String>, input: &mut dyn Read, output: &mut dyn Write) -> Result<i32, String> {
    let bytes = match given.get("--file") {
        Some(path) => match std::fs::read(Path::new(path)) {
            Ok(bytes) => bytes,
            Err(_) => {
                let _ = writeln!(output, "the file could not be read");
                return Ok(1);
            }
        },
        None => {
            let mut bytes = Vec::new();
            input.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
            bytes
        }
    };
    let content = String::from_utf8_lossy(&bytes).into_owned();
    let key = &given["--key"];
    memory.save_from_session(kind, key, given.get("--title").map(String::as_str).unwrap_or(""), &content)?;
    let _ = writeln!(output, "SAVED {kind}/{key} ({} characters), waiting to go home", content.chars().count());
    Ok(0)
}

fn status(memory: &Memory, output: &mut dyn Write) -> Result<i32, String> {
    let status = memory.status()?;
    for kind in KINDS {
        let _ = writeln!(output, "{kind}: {}", status.counts[kind]);
    }
    let _ = writeln!(output, "last import: {}", status.last_import_utc.as_deref().map(short_utc).unwrap_or_else(|| "never".to_string()));
    let _ = writeln!(output, "outbox pending: {}", status.outbox_pending);
    Ok(0)
}

/// A stored time, short and in UTC: `2026-12-16 07:04 UTC`. The stored text as it is when it cannot be read.
fn short_utc(utc: &str) -> String {
    use time::format_description::well_known::Rfc3339;
    use time::macros::format_description;
    time::OffsetDateTime::parse(utc, &Rfc3339)
        .ok()
        .and_then(|t| t.to_offset(time::UtcOffset::UTC).format(format_description!("[year]-[month]-[day] [hour]:[minute]")).ok())
        .map(|t| format!("{t} UTC"))
        .unwrap_or_else(|| utc.to_string())
}

/// Writes the `node-memory` file a session calls into `<data>/bin`, and returns that folder. `None` (with the
/// reason printed) when a path cannot be written into such a file safely.
pub fn write_shim(options: &NodeOptions) -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let (exe, data) = (exe.to_string_lossy().into_owned(), options.data_folder.to_string_lossy().into_owned());
    let unsafe_in = |s: &str| s.chars().any(|c| c.is_control() || if cfg!(windows) { c == '"' || c == '%' } else { c == '\'' });
    if unsafe_in(&exe) || unsafe_in(&data) {
        eprintln!("the memory command was not written: this node's path holds a quote, a percent sign or a control character");
        return None;
    }
    let folder = options.data_folder.join("bin");
    std::fs::create_dir_all(&folder).ok()?;
    if cfg!(windows) {
        std::fs::write(folder.join(format!("{}.cmd", wake::COMMAND)), format!("@\"{exe}\" --data \"{data}\" memory %*\r\n")).ok()?;
        // A session's shell on Windows is often Git Bash, which does not run a .cmd by its bare name.
        if !exe.contains('\'') && !data.contains('\'') {
            std::fs::write(folder.join(wake::COMMAND), format!("#!/bin/sh\nexec '{exe}' --data '{data}' memory \"$@\"\n")).ok()?;
        }
    } else {
        let file = folder.join(wake::COMMAND);
        std::fs::write(&file, format!("#!/bin/sh\nexec '{exe}' --data '{data}' memory \"$@\"\n")).ok()?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).ok()?;
        }
    }
    Some(folder)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stored_time_is_shown_short_in_utc() {
        assert_eq!(short_utc("2026-12-16T07:04:59.1234567+00:00"), "2026-12-16 07:04 UTC");
        assert_eq!(short_utc("2026-12-16T23:30:00+08:00"), "2026-12-16 15:30 UTC");
        assert_eq!(short_utc("not a time"), "not a time");
    }
}
