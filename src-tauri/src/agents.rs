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
pub fn write_out(conn: &mut impl Queryable, folder: &Path) -> Result<Plan, String> {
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

/// One value on one line, read exactly as YAML reads it, or None. Quoted text is unquoted; plain
/// words become text, a whole number, a decimal or lowercase true/false. Anything YAML might read
/// another way (null, ~, True, an anchor, a tag, a hex number, a flow or block start) is None: such
/// an agent is named and left out, never guessed.
fn scalar(value: &str) -> Option<serde_json::Value> {
    use serde_json::Value;
    let mut chars = value.char_indices();
    match chars.next().map(|(_, c)| c) {
        Some('"') => {
            let mut text = String::new();
            let mut escaped = false;
            for (at, c) in chars {
                if escaped {
                    text.push(match c {
                        'n' => '\n',
                        't' => '\t',
                        '"' | '\\' | '/' => c,
                        _ => return None,
                    });
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == '"' {
                    return rest_is_comment(&value[at + 1..]).then_some(Value::String(text));
                } else {
                    text.push(c);
                }
            }
            None
        }
        Some('\'') => {
            let body = &value[1..];
            let mut text = String::new();
            let mut at = 0;
            while let Some(found) = body[at..].find('\'') {
                text.push_str(&body[at..at + found]);
                at += found + 1;
                if body[at..].starts_with('\'') {
                    text.push('\'');
                    at += 1;
                } else {
                    return rest_is_comment(&body[at..]).then_some(Value::String(text));
                }
            }
            None
        }
        None => None,
        Some(first) => {
            if "#*&!%@`|>[]{},?:-".contains(first) {
                return None;
            }
            let words = plain_words(value);
            if words.is_empty() || words.contains(": ") || words.ends_with(':') || words.contains(" #") || words.contains('\t') {
                return None;
            }
            let lower = words.to_ascii_lowercase();
            match words {
                "true" => return Some(Value::Bool(true)),
                "false" => return Some(Value::Bool(false)),
                _ if matches!(lower.as_str(), "true" | "false" | "null" | "~" | ".inf" | "-.inf" | "+.inf" | ".nan") => return None,
                _ => {}
            }
            let digits = words.strip_prefix(['-', '+']).unwrap_or(words);
            if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
                return words.parse::<i64>().ok().map(Value::from);
            }
            // one word starting like a number is a number or nothing: hex, octal, dates are not guessed
            let looks_numeric = !words.contains(' ') && digits.bytes().next().is_some_and(|b| b.is_ascii_digit() || b == b'.');
            if looks_numeric {
                // a decimal as YAML writes one; hex, octal and other number forms are not guessed
                let decimal = digits.bytes().all(|b| b.is_ascii_digit() || b".eE+-".contains(&b));
                return decimal.then(|| words.parse::<f64>().ok()).flatten().and_then(serde_json::Number::from_f64).map(Value::Number);
            }
            Some(Value::String(words.to_string()))
        }
    }
}

/// How far a line is indented, in spaces only (None when a tab or other blank is mixed in).
fn indent_of(line: &str) -> Option<usize> {
    let spaces = line.len() - line.trim_start_matches(' ').len();
    (!line[spaces..].starts_with(char::is_whitespace)).then_some(spaces)
}

/// A front matter's fields as JSON, `name` left out (it is the agent's key). None when any line is
/// in a form this reader cannot read exactly.
fn front_fields(inner: &str) -> Option<serde_json::Map<String, serde_json::Value>> {
    let lines: Vec<&str> = inner.lines().map(|l| l.trim_end_matches('\r')).collect();
    // only plain spaces as blanks: a line of only spaces, or a non-ASCII blank, is not guessed
    if lines.iter().any(|l| l.chars().any(|c| c.is_whitespace() && c != ' ' && c != '\t') || (!l.is_empty() && l.trim().is_empty())) {
        return None;
    }
    let mut fields = serde_json::Map::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        i += 1;
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line.split_once(':')?;
        let key_ok = key.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if !key_ok || !(value.is_empty() || value.starts_with(' ')) || fields.contains_key(key) {
            return None;
        }
        // the lines below that belong to this value (blank lines at its end belong to none)
        let start = i;
        while i < lines.len() && (lines[i].trim().is_empty() || lines[i].starts_with(char::is_whitespace) || lines[i].starts_with("- ")) {
            i += 1;
        }
        let mut end = i;
        while end > start && lines[end - 1].trim().is_empty() {
            end -= 1;
        }
        let made = value_of(value.trim(), &lines[start..end])?;
        fields.insert(key.to_string(), typed(key, made));
    }
    fields.remove("name");
    Some(fields)
}

/// One field's value: what follows its colon, and the lines below that belong to it.
fn value_of(value: &str, below: &[&str]) -> Option<serde_json::Value> {
    use serde_json::Value;
    if below.is_empty() {
        if let Some(inner) = value.strip_prefix('[') {
            let inner = inner.strip_suffix(']')?;
            if inner.contains(['[', ']', '{', '}']) {
                return None;
            }
            if inner.trim().is_empty() {
                return Some(Value::Array(Vec::new()));
            }
            // an empty slot ([a, , b]) is not guessed
            return inner.split(',').map(str::trim).map(|t| if t.is_empty() { None } else { scalar(t) }).collect::<Option<Vec<_>>>().map(Value::Array);
        }
        return scalar(value);
    }
    // below: one equal indent, spaces only, no blank line inside
    let indents: Option<Vec<usize>> = below.iter().map(|l| if l.trim().is_empty() { None } else { indent_of(l) }).collect();
    let indents = indents?;
    let indent = indents[0];
    if indents.iter().any(|&n| n != indent) {
        return None;
    }
    let parts: Vec<&str> = below.iter().map(|l| &l[indent..]).collect();
    match value {
        "|" | ">" if indent > 0 => Some(Value::String(format!("{}\n", parts.join(if value == "|" { "\n" } else { " " })))),
        "" => parts
            .iter()
            .map(|p| p.strip_prefix("- ").map(str::trim).filter(|item| !item.starts_with(['-', '[', '{'])).and_then(scalar))
            .collect::<Option<Vec<_>>>()
            .map(Value::Array),
        _ => None,
    }
}

/// Tool lists written as one line of names ("Read, Grep") become lists, as Claude Code reads them.
fn typed(key: &str, value: serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    match (key, value) {
        ("tools" | "disallowedTools" | "skills", Value::String(text)) => Value::Array(text.split(',').map(str::trim).filter(|t| !t.is_empty()).map(|t| Value::String(t.to_string())).collect()),
        (_, value) => value,
    }
}

/// The kept agents as the JSON Claude Code's `--agents` option takes (name -> its fields and its
/// instructions as `prompt`), and the agents left out: name, why. Castle's own sessions do not read
/// `~/.claude/agents` (they leave the member's personal setup out), so they are handed this instead.
pub fn as_json(kept: &[(String, String)]) -> (serde_json::Value, Vec<(String, String)>) {
    let mut agents = serde_json::Map::new();
    let mut refused = Vec::new();
    for (name, text) in kept {
        let text = unmarked(text);
        if let Err(why) = check(name, &text) {
            refused.push((name.clone(), why));
            continue;
        }
        let front = crate::mirror::front_matter(&text).unwrap_or_default();
        match front_fields(&front[3..front.len() - 3]) {
            Some(mut fields) => {
                fields.insert("prompt".into(), serde_json::Value::String(text[front.len()..].trim_start_matches(['\r', '\n']).to_string()));
                agents.insert(name.clone(), serde_json::Value::Object(fields));
            }
            None => refused.push((name.clone(), format!("AGENT {name}: its front matter has a value Castle cannot pass on to Castle's own sessions (a {{ }} map, or a quoted value over several lines); write it on one line."))),
        }
    }
    (serde_json::Value::Object(agents), refused)
}

/// Writes the kept agents to `file` for a session Castle starts, when the member switched them on:
/// how many went in. Ok(None) when switched off (the file is then not handed over).
pub fn session_file(conn: &mut impl Queryable, file: &Path) -> Result<Option<usize>, String> {
    if !switched_on(conn) {
        return Ok(None);
    }
    let (agents, _) = as_json(&kept(conn)?);
    let count = agents.as_object().map_or(0, |a| a.len());
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|_| "Castle's settings folder could not be made.".to_string())?;
    }
    std::fs::write(file, agents.to_string()).map_err(|_| "The agents file could not be written.".to_string())?;
    Ok(Some(count))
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
    fn turns_each_agent_into_what_claude_codes_agents_option_takes() {
        let kitsune = "---\nname: kitsune\ndescription: \"Backend logic: API, services\"\nmodel: claude-sonnet-5-5\ntools: Agent, Read, Write\neffort: medium # the usual\n---\n\n# Kitsune\nWrites the service.\n";
        let block = "---\nname: owl\ndescription: >\n  Reviews first,\n  escalates the rest.\ntools:\n  - Read\n  - Grep\npermissionMode: plan\nmaxTurns: 7\nbackground: false\n---\nLook closely.";
        let (agents, refused) = as_json(&[
            ("kitsune".into(), rendered(kitsune)),
            ("owl".into(), block.into()),
            ("odd".into(), "---\nname: odd\ndescription: fine\nhooks: {a: 1}\n---\nx".into()),
            ("bad".into(), "---\nname: bad\ndescription: a: b\n---\nx".into()),
        ]);
        assert_eq!(
            agents["kitsune"],
            serde_json::json!({"description": "Backend logic: API, services", "model": "claude-sonnet-5-5", "tools": ["Agent", "Read", "Write"], "effort": "medium", "prompt": "# Kitsune\nWrites the service.\n"}),
            "the mark is not in the prompt"
        );
        assert_eq!(
            agents["owl"],
            serde_json::json!({"description": "Reviews first, escalates the rest.\n", "tools": ["Read", "Grep"], "permissionMode": "plan", "maxTurns": 7, "background": false, "prompt": "Look closely."})
        );
        assert!(agents.get("odd").is_none() && agents.get("bad").is_none());
        assert_eq!(refused.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["odd", "bad"], "an agent the reader is not sure of is named, never guessed");
    }

    #[test]
    fn refuses_every_form_it_cannot_read_exactly() {
        let head = |rest: &str| format!("---\nname: x\ndescription: fine\n{rest}\n---\np");
        for rest in [
            "tools: # note\n  - Read",
            "model: # note",
            "maxTurns: 7\n  # note",
            "description2: |-\n  a",
            "notes: |\n  a\n\n  b",
            "notes: >\n  a\n    b",
            "notes: |\n\ta",
            "mcpServers:\n  - s: {type: stdio}",
            "tools:\n  - Read\n    - nested",
            "tools: null",
            "tools: ~",
            "background: True",
            "model: *alias",
            "model: !tag x",
            "model: a\n  b",
            "extra:\n  k: v",
            "maxTurns: 0x1a",
            "when: 2026-12-11",
            "extra: [a:\tb]",
            "description2: a:\tb",
            "notes: |\n  hello\n    ",
            "model: \u{00A0}hi\u{00A0}",
            "extra: [a, , b]",
            "extra: [,]",
        ] {
            let (agents, refused) = as_json(&[("x".into(), head(rest))]);
            assert!(agents.get("x").is_none() && refused.len() == 1, "should refuse: {rest:?}");
        }
        let (agents, refused) = as_json(&[("x".into(), head("tools: [\"Read\", Grep]\nmaxTurns: 3 # three"))]);
        assert!(refused.is_empty(), "{refused:?}");
        assert_eq!((agents["x"]["tools"].clone(), agents["x"]["maxTurns"].clone()), (serde_json::json!(["Read", "Grep"]), serde_json::json!(3)));
    }

    #[test]
    fn reads_quoted_values_as_yaml_does() {
        let text = "---\nname: q\ndescription: 'It''s \"fine\"'\nmodel: \"a \\\"b\\\" c\"\n---\np";
        let (agents, refused) = as_json(&[("q".into(), text.into())]);
        assert!(refused.is_empty(), "{refused:?}");
        assert_eq!((agents["q"]["description"].as_str(), agents["q"]["model"].as_str()), (Some("It's \"fine\""), Some("a \"b\" c")));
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

        set_switch(&mut conn, true).unwrap();
        assert!(switched_on(&mut conn));
        set_switch(&mut conn, false).unwrap();

        std::fs::remove_dir_all(&root).unwrap();
        conn.query_drop(format!("DROP DATABASE `{name}`")).unwrap();
    }
}

