//! The companion's subagents, kept in the memory database (`agents`) and written out for Claude Code.
//!
//! Claude Code finds subagents only as files: `~/.claude/agents/<name>.md`, a front matter (name,
//! description, model, tools) and the agent's instructions. Here the database holds the one true
//! copy; when the member switches it on (`castle-memory agent on`), Castle writes each agent to that
//! folder at launch and after every change, marked as written by Castle. A file without the mark is
//! the member's own and is never touched; a marked file whose agent was removed goes with it.
//!
//! Every front matter is checked before it is kept or written: a header Claude Code cannot read
//! (an unquoted value holding `: `) makes it drop the agent, so such an agent is refused and named.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use mysql::prelude::Queryable;

/// The line Castle puts under the front matter of every agent file it writes.
pub const MARK: &str = "<!-- castle:agent written from the memory database; change it with castle-memory agent save -->";
/// The `castle_switches` row that turns the writing on.
pub const SWITCH: &str = "agents_to_claude";

/// What writing the folder would do: pure, so it is tested without a disk.
#[derive(Debug, Default, PartialEq)]
pub struct Plan {
    /// name -> the file's whole text
    pub write: Vec<(String, String)>,
    /// marked files whose agent is no longer kept
    pub remove: Vec<String>,
    /// the member's own files, left as they are, though an agent of that name is kept
    pub theirs: Vec<String>,
    /// agents not written: name, why
    pub refused: Vec<(String, String)>,
    pub same: usize,
}

fn sql(what: &'static str) -> impl Fn(mysql::Error) -> String {
    move |_| format!("{what} did not work in the memory database.")
}

/// An agent's name as Claude Code names agents: lowercase letters, digits, dashes, underscores.
pub fn name_ok(name: &str) -> bool {
    !name.is_empty() && name.len() <= 100 && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// After a closed quote: nothing, or a ` #` comment.
fn rest_is_comment(rest: &str) -> bool {
    rest.is_empty() || rest.starts_with(" #") || rest.starts_with("\t#") || rest.trim().is_empty()
}

/// A double-quoted value: closed by an unescaped quote, then nothing but a comment. Not closed on its
/// line: it may run on to the next (valid YAML), so it is taken.
fn double_quoted_ok(value: &str) -> bool {
    let mut escaped = false;
    for (at, c) in value.char_indices().skip(1) {
        match (escaped, c) {
            (true, _) => escaped = false,
            (false, '\\') => escaped = true,
            (false, '"') => return rest_is_comment(&value[at + 1..]),
            _ => {}
        }
    }
    true
}

/// A single-quoted value: closed by a lone quote (an inner one is written twice), then a comment. Not
/// closed on its line: it may run on, so it is taken.
fn single_quoted_ok(value: &str) -> bool {
    let mut chars = value.char_indices().skip(1).peekable();
    while let Some((at, c)) = chars.next() {
        if c == '\'' {
            if chars.peek().is_some_and(|(_, n)| *n == '\'') {
                chars.next();
                continue;
            }
            return rest_is_comment(&value[at + 1..]);
        }
    }
    true
}

/// A plain value without its ` # comment`.
fn plain_words(value: &str) -> &str {
    if value.starts_with('#') {
        return "";
    }
    value.find(" #").map_or(value, |at| &value[..at]).trim()
}

/// A top-level value YAML surely cannot read: an unclosed or stray quote, or plain words holding
/// `: `. Blocks, lists, maps and anything else are left to YAML: when unsure, the agent is taken.
fn surely_bad(value: &str) -> bool {
    match value.chars().next() {
        Some('"') => !double_quoted_ok(value),
        Some('\'') => !single_quoted_ok(value),
        None | Some('|') | Some('>') | Some('[') | Some('{') | Some('#') => false,
        _ => {
            let words = plain_words(value);
            words.contains(": ") || words.ends_with(':')
        }
    }
}

/// Checks an agent before it is kept or written: a name Claude Code takes, and a front matter that
/// names the agent and says when to use it. It refuses only what YAML surely drops (Claude Code then
/// drops the agent without a word); anything it is unsure of is taken.
pub fn check(name: &str, body: &str) -> Result<(), String> {
    if !name_ok(name) {
        return Err(format!("AGENT {name}: an agent's name is lowercase letters, digits and dashes, like code-reviewer."));
    }
    let front = crate::mirror::front_matter(body).ok_or_else(|| format!("AGENT {name}: the file needs front matter: ---, name, description, ---"))?;
    let inner = &front[3..front.len() - 3];
    let bad = |key: &str| format!("AGENT {name}: the {key} line is not one YAML can read (a `: ` or a quote inside, a tab, or no space after the colon); put its value in \"quotes\", or Claude Code drops the agent.");
    let (mut named, mut described, mut description_below) = (false, false, false);
    for line in inner.lines().map(|l| l.trim_end_matches('\r')) {
        if line.trim().is_empty() {
            continue;
        }
        if line.starts_with('\t') {
            return Err(bad("indented"));
        }
        // an indented line belongs to the value above it: left to YAML, though it can be the description
        if line.starts_with(' ') {
            described |= description_below && !line.trim_start().starts_with('#');
            continue;
        }
        description_below = false;
        if line.starts_with('#') || line.starts_with('-') {
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            return Err(format!("AGENT {name}: the front matter line `{line}` is not `key: value`."));
        };
        let key = key.trim();
        if !(value.is_empty() || value.starts_with(' ') || value.starts_with('\t')) {
            return Err(bad(key));
        }
        let value = value.trim();
        if surely_bad(value) {
            return Err(bad(key));
        }
        match key {
            "name" => {
                let words = if value.starts_with('"') || value.starts_with('\'') { value.rsplit_once(value.chars().next().unwrap_or('"')).map_or(value, |(v, _)| v) } else { plain_words(value) };
                let bare = words.strip_prefix(['"', '\'']).unwrap_or(words);
                if bare != name {
                    return Err(format!("AGENT {name}: the front matter's name must be {name}."));
                }
                named = true;
            }
            "description" => {
                let words = plain_words(value);
                let empty = words.is_empty() || words == "\"\"" || words == "''";
                let block = words.starts_with('|') || words.starts_with('>');
                described = !empty && !block;
                description_below = empty || block;
            }
            _ => {}
        }
    }
    if !named {
        return Err(format!("AGENT {name}: the front matter needs name: {name}."));
    }
    if !described {
        return Err(format!("AGENT {name}: the front matter needs a description: when to use the agent."));
    }
    Ok(())
}

/// The front matter's end in `text` and the line break after it: (front, break).
fn split(text: &str) -> Option<(&str, &'static str)> {
    let front = crate::mirror::front_matter(text)?;
    let nl = if text[front.len()..].starts_with("\r\n") { "\r\n" } else { "\n" };
    Some((front, nl))
}

/// The agent's file as Castle writes it: the mark on the line under the front matter.
pub fn rendered(body: &str) -> String {
    let body = unmarked(body);
    match split(&body) {
        Some((front, nl)) => format!("{front}{nl}{MARK}{}", &body[front.len()..]),
        None => body,
    }
}

/// The agent as kept, the mark taken out.
pub fn unmarked(text: &str) -> String {
    match split(text) {
        Some((front, nl)) if text[front.len()..].starts_with(&format!("{nl}{MARK}")) => format!("{front}{}", &text[front.len() + nl.len() + MARK.len()..]),
        _ => text.to_string(),
    }
}

/// Castle wrote this file: the mark on the line under its front matter (a mark elsewhere is the
/// member's own words).
pub fn is_generated(text: &str) -> bool {
    unmarked(text).len() != text.len()
}

/// What writing the folder would do. `kept`: name -> the agent as kept; `disk`: name -> file text.
pub fn plan(kept: &[(String, String)], disk: &BTreeMap<String, String>) -> Plan {
    let mut out = Plan::default();
    for (name, body) in kept {
        if let Err(why) = check(name, body) {
            out.refused.push((name.clone(), why));
            continue;
        }
        let text = rendered(body);
        match disk.get(name) {
            Some(file) if !is_generated(file) => out.theirs.push(name.clone()),
            Some(file) if *file == text => out.same += 1,
            _ => out.write.push((name.clone(), text)),
        }
    }
    for (name, file) in disk {
        if is_generated(file) && !kept.iter().any(|(k, _)| k == name) {
            out.remove.push(name.clone());
        }
    }
    out
}

/// Where Claude Code looks for the member's own agents.
pub fn claude_folder() -> Option<PathBuf> {
    crate::env::home_dir().map(|home| home.join(".claude").join("agents"))
}

/// The folder's agent files: lowercase name -> (the file, its text). Names are matched without case
/// (Windows and macOS see `Tanuki.md` and `tanuki.md` as one file); on a case-sensitive disk where
/// both exist, the lowercase `<name>.md` is the one kept. `None` for a file Castle cannot read as
/// text or that is not a plain file (a link): it counts as the member's own and is never written
/// over. A folder that is not there is empty; one that cannot be read is an error, so nothing is
/// written blind.
fn on_disk(folder: &Path) -> Result<BTreeMap<String, (PathBuf, Option<String>)>, String> {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(_) => return Err("The agents folder could not be read, so nothing was written.".into()),
    };
    let mut out: BTreeMap<String, (PathBuf, Option<String>)> = BTreeMap::new();
    for entry in entries {
        let entry = entry.map_err(|_| "The agents folder could not be read, so nothing was written.".to_string())?;
        let path = entry.path();
        if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("md")) {
            continue;
        }
        let Some(name) = path.file_stem().and_then(|s| s.to_str()).map(str::to_lowercase) else { continue };
        let plain = entry.file_type().is_ok_and(|t| t.is_file());
        let text = if plain { std::fs::read_to_string(&path).ok() } else { None };
        // two names differing only in case (a case-sensitive disk): Castle's is the lowercase one
        let exact = path.file_name().and_then(|n| n.to_str()) == Some(&format!("{name}.md"));
        match out.get(&name) {
            Some((seen, _)) if seen.file_name().and_then(|n| n.to_str()) == Some(&format!("{name}.md")) => {}
            Some(_) if !exact => {}
            _ => {
                out.insert(name, (path, text));
            }
        }
    }
    Ok(out)
}

// ---------- the database ----------

pub fn kept(conn: &mut impl Queryable) -> Result<Vec<(String, String)>, String> {
    conn.query("SELECT name, body FROM agents ORDER BY name").map_err(sql("Reading the agents"))
}

pub fn body_of(conn: &mut impl Queryable, name: &str) -> Result<Option<String>, String> {
    conn.exec_first("SELECT body FROM agents WHERE name = ?", (name,)).map_err(sql("Reading the agent"))
}

/// Keeps one agent (checked first; its old text goes to the history). True when it changed.
pub fn save(conn: &mut impl Queryable, name: &str, text: &str) -> Result<bool, String> {
    let body = unmarked(text);
    check(name, &body)?;
    in_transaction(conn, |conn| {
        let before: Option<String> = conn.exec_first("SELECT body FROM agents WHERE name = ? FOR UPDATE", (name,)).map_err(sql("Reading the agent"))?;
        if before.as_deref() == Some(body.as_str()) {
            return Ok(false);
        }
        if let Some(old) = before {
            conn.exec_drop("INSERT INTO agent_history (name, body) VALUES (?, ?)", (name, old)).map_err(sql("Keeping the agent's history"))?;
        }
        conn.exec_drop("INSERT INTO agents (name, body) VALUES (?, ?) ON DUPLICATE KEY UPDATE body = VALUES(body)", (name, &body)).map_err(sql("Saving the agent"))?;
        Ok(true)
    })
}

/// Removes one agent (its last text goes to the history). True when there was one.
pub fn remove(conn: &mut impl Queryable, name: &str) -> Result<bool, String> {
    in_transaction(conn, |conn| {
        let Some(old) = conn.exec_first::<String, _, _>("SELECT body FROM agents WHERE name = ? FOR UPDATE", (name,)).map_err(sql("Reading the agent"))? else { return Ok(false) };
        conn.exec_drop("INSERT INTO agent_history (name, body) VALUES (?, ?)", (name, old)).map_err(sql("Keeping the agent's history"))?;
        conn.exec_drop("DELETE FROM agents WHERE name = ?", (name,)).map_err(sql("Removing the agent"))?;
        Ok(true)
    })
}

/// Runs `work` as one transaction: the history row and the change land together or not at all.
fn in_transaction<C: Queryable, T>(conn: &mut C, work: impl FnOnce(&mut C) -> Result<T, String>) -> Result<T, String> {
    conn.query_drop("START TRANSACTION").map_err(sql("Starting the change"))?;
    match work(conn) {
        Ok(done) => {
            conn.query_drop("COMMIT").map_err(sql("Saving the change"))?;
            Ok(done)
        }
        Err(why) => {
            let _ = conn.query_drop("ROLLBACK");
            Err(why)
        }
    }
}

/// Takes in every `<name>.md` of a folder. -> (saved, unchanged, refused: name and why)
pub fn import(conn: &mut impl Queryable, folder: &Path) -> Result<(usize, usize, Vec<(String, String)>), String> {
    if !folder.is_dir() {
        return Err("That folder is not there.".into());
    }
    let (mut saved, mut same, mut refused) = (0, 0, Vec::new());
    let entries = std::fs::read_dir(folder).map_err(|_| "That folder could not be read.".to_string())?;
    for path in entries.flatten().map(|e| e.path()) {
        if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("md")) {
            continue;
        }
        let Some(name) = path.file_stem().and_then(|s| s.to_str()).map(str::to_string) else { continue };
        // read through a link (a dotfiles folder): taking in only reads
        let Ok(text) = std::fs::read_to_string(&path) else {
            refused.push((name, format!("AGENT {}: could not be read as a text file.", path.display())));
            continue;
        };
        match save(conn, &name, &text) {
            Ok(true) => saved += 1,
            Ok(false) => same += 1,
            Err(why) => refused.push((name, why)),
        }
    }
    Ok((saved, same, refused))
}

pub fn switched_on(conn: &mut impl Queryable) -> bool {
    conn.exec_first::<u8, _, _>("SELECT is_on FROM castle_switches WHERE name = ?", (SWITCH,)).ok().flatten().is_some_and(|on| on != 0)
}

pub fn set_switch(conn: &mut impl Queryable, on: bool) -> Result<(), String> {
    conn.exec_drop("INSERT INTO castle_switches (name, is_on) VALUES (?, ?) ON DUPLICATE KEY UPDATE is_on = VALUES(is_on)", (SWITCH, on)).map_err(sql("Saving the switch"))
}

/// Writes the kept agents into `folder` as `plan` says: new and changed ones written, marked files
/// of removed agents taken away, the member's own files and refused agents left alone.
/// Refused while the member has it switched off, whoever asks.
pub fn write_out(conn: &mut impl Queryable, folder: &Path) -> Result<Plan, String> {
    if !switched_on(conn) {
        return Err("Writing the agents out is switched off. It is the member's to switch on: ask them first, then run `castle-memory agent on --confirmed`.".into());
    }
    let disk = on_disk(folder)?;
    // a file that could not be read stands as the member's own: no mark, never written over
    let plan = plan(&kept(conn)?, &disk.iter().map(|(name, (_, text))| (name.clone(), text.clone().unwrap_or_default())).collect());
    if !plan.write.is_empty() {
        std::fs::create_dir_all(folder).map_err(|_| "The agents folder could not be made.".to_string())?;
    }
    for (name, text) in &plan.write {
        // a file Castle wrote before keeps its own spelling of the name
        let file = disk.get(name).map_or_else(|| folder.join(format!("{name}.md")), |(path, _)| path.clone());
        std::fs::write(file, text).map_err(|_| format!("{name}.md could not be written."))?;
    }
    for name in &plan.remove {
        let file = disk.get(name).map_or_else(|| folder.join(format!("{name}.md")), |(path, _)| path.clone());
        std::fs::remove_file(file).map_err(|_| format!("{name}.md could not be taken away."))?;
    }
    Ok(plan)
}

/// At launch and after a change: written out when the member switched it on. Quiet otherwise.
pub fn settle(conn: &mut impl Queryable) -> Result<Option<Plan>, String> {
    if !switched_on(conn) {
        return Ok(None);
    }
    let folder = claude_folder().ok_or("There is no home folder to write the agents into.")?;
    write_out(conn, &folder).map(Some)
}

/// The name Castle's own sessions see the kept agents under: `castle:<name>`. Claude Code puts a
/// plugin's name in front of each of its agents, and that cannot be turned off.
pub const PLUGIN_NAME: &str = "castle";

/// Writes the kept agents into `folder` as a plugin for a session Castle starts, when the member
/// switched them on. Castle's own sessions leave the member's personal setup out, `~/.claude/agents`
/// with it, so the agents travel by `--plugin-dir`: Claude Code takes `--agents <file>` only with
/// `-p`, and inline JSON of real agents is longer than a Windows command line allows. The files
/// are the same ones `write_out` writes, so Claude Code reads each agent exactly as it would read
/// it from `~/.claude/agents`. Ok(None) when switched off (the folder is then not handed over).
pub fn session_plugin(conn: &mut impl Queryable, folder: &Path) -> Result<Option<Plan>, String> {
    if !switched_on(conn) {
        return Ok(None);
    }
    let manifest = folder.join(".claude-plugin");
    std::fs::create_dir_all(&manifest).map_err(|_| "Castle's agents plugin folder could not be made.".to_string())?;
    let text = serde_json::json!({ "name": PLUGIN_NAME, "version": "1.0.0", "description": "The companion's agents, kept in the memory database." }).to_string();
    let file = manifest.join("plugin.json");
    if std::fs::read_to_string(&file).ok().as_deref() != Some(text.as_str()) {
        std::fs::write(&file, text).map_err(|_| "Castle's agents plugin could not be written.".to_string())?;
    }
    write_out(conn, &folder.join("agents")).map(Some)
}


/// One line for the door: what writing did.
pub fn summary(plan: &Plan) -> String {
    let mut line = format!("AGENTS written {}, unchanged {}, taken away {}", plan.write.len(), plan.same, plan.remove.len());
    if !plan.theirs.is_empty() {
        line.push_str(&format!("; left your own file: {}", plan.theirs.join(", ")));
    }
    for (_, why) in &plan.refused {
        line.push_str(&format!("\n{why}"));
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    fn soul(name: &str, description: &str) -> String {
        format!("---\nname: {name}\nmodel: claude-sonnet-5-5\ndescription: {description}\ntools: Read, Grep\n---\n\nYou are {name}.\n")
    }

    #[test]
    fn checks_a_header_before_it_is_kept() {
        assert!(check("tanuki", &soul("tanuki", "Scout. Use for search, reading.")).is_ok());
        assert!(check("tanuki", &soul("tanuki", "\"Scout: quoted, so the colon is fine\"")).is_ok());
        assert!(check("tanuki", "---\nname: tanuki\ndescription: >\n  Folded: a colon here is fine.\n---\nbody\n").is_ok());
        let bare = check("tanuki", &soul("tanuki", "Scout: an unquoted colon")).unwrap_err();
        assert!(bare.contains("description"), "{bare}");
        assert!(check("tanuki", &soul("tanuki", "\"never closed")).is_ok(), "a quote open at the line end may run on: taken");
        assert!(check("tanuki", &soul("kitsune", "Logic.")).is_err(), "the name must match");
        assert!(check("tanuki", "no front matter\n").is_err());
        assert!(check("tanuki", "---\nname: tanuki\n---\nbody\n").is_err(), "a description is needed");
        assert!(check("../x", &soul("../x", "Bad.")).is_err());
        assert!(check("Tanuki", &soul("Tanuki", "Bad.")).is_err(), "lowercase, as Claude Code names agents");
    }

    #[test]
    fn refuses_only_what_it_is_sure_yaml_drops() {
        let with = |line: &str| check("tanuki", &format!("---\nname: tanuki\ndescription: Scout.\n{line}\n---\nbody\n"));
        // good headers are never refused
        for good in [
            "model: claude-sonnet-5-5 # the cheap one",
            "note: \"ends in a backslash \\\\\"",
            "note: \"a \\\"quoted\\\" word\" # and a comment",
            "note: 'it''s fine'",
            "tools: [Read, Grep]",
            "tools: [\"a: b\", \"c # d\"]",
            "meta: {a: 1, b: 2}",
            "tools:\n  - Read\n  - k: v",
            "note: >-\n  Folded: with a colon.\n  nested:\n    deeper: yes",
            "note: \"Scout: searches the repo\n  and reports back.\"",
            "note: 'runs on\n  to the next line'",
        ] {
            assert!(with(good).is_ok(), "{good:?} should be taken: {:?}", with(good));
        }
        assert!(check("tanuki", "---\nname: tanuki # the scout\ndescription: Scout.\n---\nbody\n").is_ok());
        assert!(check("tanuki", "---\nname: tanuki\ndescription:\n  Scout, on the next line.\n---\nbody\n").is_ok());
        assert!(check("tanuki", "---\nname: \"tanuki\"\ndescription: Scout.\n---\nbody\n").is_ok());
        // what YAML surely drops is refused
        for bad in ["note: \"a\" b: c\"", "note: 'it's'", "note:value", "\tnote: tabbed", "note: a plain value: with a colon"] {
            assert!(with(bad).is_err(), "{bad:?} should be refused");
        }
        assert!(check("tanuki", "---\nname: tanuki\ndescription:\n---\nbody\n").is_err(), "an empty description");
        assert!(check("tanuki", "---\nname: tanuki\ndescription: # nothing\n---\nbody\n").is_err());
        assert!(check("tanuki", "---\nname: \"\"tanuki\"\"\ndescription: Scout.\n---\nbody\n").is_err());
    }

    #[test]
    fn counts_the_mark_only_under_the_front_matter() {
        let theirs = format!("{}\nI keep a note about {MARK} in my own agent.\n", soul("mine", "Mine."));
        assert!(!is_generated(&theirs), "the member's file that mentions the mark is still theirs");
        assert!(is_generated(&rendered(&soul("mine", "Mine."))));
    }

    #[test]
    fn marks_a_written_file_and_reads_it_back_the_same() {
        let body = soul("tanuki", "Scout.");
        let file = rendered(&body);
        assert!(file.starts_with("---\nname: tanuki\n"), "the front matter stays first");
        assert!(file.contains(MARK));
        assert!(is_generated(&file));
        assert!(!is_generated(&body));
        assert_eq!(unmarked(&file), body);
        assert_eq!(rendered(&file), file, "marking twice changes nothing");
        let crlf = body.replace('\n', "\r\n");
        assert_eq!(unmarked(&rendered(&crlf)), crlf);
    }

    #[test]
    fn plans_the_folder_and_never_touches_the_members_own_file() {
        let kept = vec![
            ("tanuki".to_string(), soul("tanuki", "Scout.")),
            ("kitsune".to_string(), soul("kitsune", "Logic.")),
            ("kodama".to_string(), soul("kodama", "Craft.")),
            ("broken".to_string(), soul("broken", "Bad: colon")),
        ];
        let mut disk = BTreeMap::new();
        disk.insert("tanuki".to_string(), rendered(&soul("tanuki", "Scout.")));
        disk.insert("kitsune".to_string(), rendered(&soul("kitsune", "Old words.")));
        disk.insert("kodama".to_string(), soul("kodama", "The member's own."));
        disk.insert("gone".to_string(), rendered(&soul("gone", "Removed.")));
        disk.insert("mine".to_string(), soul("mine", "Never ours."));
        let plan = plan(&kept, &disk);
        assert_eq!(plan.same, 1);
        assert_eq!(plan.write, vec![("kitsune".to_string(), rendered(&soul("kitsune", "Logic.")))]);
        assert_eq!(plan.theirs, vec!["kodama".to_string()]);
        assert_eq!(plan.remove, vec!["gone".to_string()]);
        assert_eq!(plan.refused.len(), 1);
        assert_eq!(plan.refused[0].0, "broken");
    }
    /// Against a real MariaDB/MySQL: CASTLE_TEST_DB=port:admin:password. Writes only into a temp
    /// folder, never the member's ~/.claude/agents.
    #[test]
    #[ignore]
    fn live_keeps_agents_and_writes_the_folder() {
        use mysql::prelude::Queryable;
        let spec = std::env::var("CASTLE_TEST_DB").expect("set CASTLE_TEST_DB");
        let mut parts = spec.splitn(3, ':');
        let port: u16 = parts.next().unwrap().parse().unwrap();
        let (admin, admin_pw) = (parts.next().unwrap().to_string(), parts.next().unwrap_or("").to_string());
        // a database of its own, opened as the admin (a container sees the host from another address)
        let name = format!("castle_agents_test_{}", std::process::id());
        let login = |db: Option<&str>| {
            mysql::Conn::new(mysql::Opts::from(
                mysql::OptsBuilder::new().ip_or_hostname(Some("127.0.0.1")).tcp_port(port).user(Some(&admin)).pass(Some(&admin_pw)).db_name(db).prefer_socket(false),
            ))
            .unwrap()
        };
        login(None).query_drop(format!("CREATE DATABASE `{name}` CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci")).unwrap();
        let mut conn = login(Some(&name));
        crate::memdb::migrate(&mut conn).unwrap();

        let root = std::env::temp_dir().join(format!("castle-agents-{}", std::process::id()));
        let (from, out) = (root.join("from"), root.join("agents"));
        std::fs::create_dir_all(&from).unwrap();
        std::fs::create_dir_all(&out).unwrap();
        std::fs::write(from.join("tanuki.md"), soul("tanuki", "Scout.")).unwrap();
        std::fs::write(from.join("kitsune.md"), soul("kitsune", "Logic.").replace('\n', "\r\n")).unwrap();
        std::fs::write(from.join("broken.md"), soul("broken", "Bad: colon")).unwrap();
        std::fs::write(from.join("notes.txt"), "not an agent").unwrap();

        let (saved, same, refused) = import(&mut conn, &from).unwrap();
        assert_eq!((saved, same, refused.len()), (2, 0, 1));
        assert_eq!(import(&mut conn, &from).unwrap().1, 2, "taking in again changes nothing");
        assert_eq!(body_of(&mut conn, "kitsune").unwrap().unwrap(), soul("kitsune", "Logic.").replace('\n', "\r\n"), "kept byte for byte");

        // off by default: nothing is written anywhere
        assert!(!switched_on(&mut conn));
        assert_eq!(settle(&mut conn).unwrap(), None);
        assert!(write_out(&mut conn, &out).unwrap_err().contains("switched off"), "not even when asked for by name");
        assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0);
        set_switch(&mut conn, true).unwrap();

        std::fs::write(out.join("Kitsune.MD"), "---\nname: kitsune\ndescription: the member's own\n---\nmine\n").unwrap();
        let plan = write_out(&mut conn, &out).unwrap();
        assert_eq!(plan.write.len(), 1);
        assert_eq!(plan.theirs, vec!["kitsune".to_string()]);
        let written = std::fs::read_to_string(out.join("tanuki.md")).unwrap();
        assert!(is_generated(&written));
        assert_eq!(unmarked(&written), soul("tanuki", "Scout."));
        assert!(std::fs::read_to_string(out.join("Kitsune.MD")).unwrap().ends_with("mine\n"), "the member's file is untouched, whatever its case");

        // a change is kept with its history; a file written by Castle follows, a removed one goes
        assert!(save(&mut conn, "tanuki", &soul("tanuki", "Scout, sharper.")).unwrap());
        assert!(save(&mut conn, "tanuki", &soul("tanuki", "Bad: again")).is_err());
        let history: Option<u64> = conn.query_first("SELECT COUNT(*) FROM agent_history WHERE name = 'tanuki'").unwrap();
        assert_eq!(history, Some(1));
        assert_eq!(write_out(&mut conn, &out).unwrap().write.len(), 1);
        assert!(std::fs::read_to_string(out.join("tanuki.md")).unwrap().contains("Scout, sharper."));
        assert!(remove(&mut conn, "tanuki").unwrap());
        assert_eq!(write_out(&mut conn, &out).unwrap().remove, vec!["tanuki".to_string()]);
        assert!(!out.join("tanuki.md").exists());
        assert!(out.join("Kitsune.MD").exists());
        // a file Castle cannot read as text is never written over
        std::fs::remove_file(out.join("Kitsune.MD")).unwrap();
        std::fs::write(out.join("kitsune.md"), [0xff, 0xfe, 0x00, 0x41]).unwrap();
        assert_eq!(write_out(&mut conn, &out).unwrap().theirs, vec!["kitsune".to_string()]);
        assert_eq!(std::fs::read(out.join("kitsune.md")).unwrap(), vec![0xff, 0xfe, 0x00, 0x41]);
        // taking in such a file names it, and a folder that cannot be read stops the write
        let odd = root.join("odd");
        std::fs::create_dir_all(&odd).unwrap();
        std::fs::write(odd.join("kitsune.md"), [0xff, 0xfe, 0x00, 0x41]).unwrap();
        let (_, _, refused) = import(&mut conn, &odd).unwrap();
        assert!(refused[0].1.contains("could not be read"), "{refused:?}");
        assert!(write_out(&mut conn, &odd.join("kitsune.md")).is_err(), "a file is not a folder to write into");

        // Castle's own sessions: nothing handed over while off, a plugin folder of the same files when on
        let plugin = root.join("plugin");
        set_switch(&mut conn, false).unwrap();
        assert!(session_plugin(&mut conn, &plugin).unwrap().is_none());
        assert!(!plugin.exists());
        assert!(save(&mut conn, "tanuki", &soul("tanuki", "Scout.")).unwrap());
        set_switch(&mut conn, true).unwrap();
        assert!(switched_on(&mut conn));
        assert_eq!(session_plugin(&mut conn, &plugin).unwrap().unwrap().write.len(), 2, "tanuki, and kitsune kept from before");
        let manifest: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(plugin.join(".claude-plugin").join("plugin.json")).unwrap()).unwrap();
        assert_eq!(manifest["name"], PLUGIN_NAME);
        assert_eq!(unmarked(&std::fs::read_to_string(plugin.join("agents").join("tanuki.md")).unwrap()), soul("tanuki", "Scout."));
        assert_eq!(session_plugin(&mut conn, &plugin).unwrap().unwrap().same, 2, "a second start rewrites nothing");
        set_switch(&mut conn, false).unwrap();

        std::fs::remove_dir_all(&root).unwrap();
        conn.query_drop(format!("DROP DATABASE `{name}`")).unwrap();
    }
}

