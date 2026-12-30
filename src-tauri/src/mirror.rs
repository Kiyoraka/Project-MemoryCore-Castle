//! The memory architecture in the database: the memory files the companion boots from, the
//! session memory as sections, and the skills - which also stay on disk as a mirror, because
//! Claude Code and Codex only find a skill that is a file.
//!
//! ```text
//!  memory_files       master-memory.md, main/*.md           only in the database
//!  session_sections   main/current-session*.md, one row per "## " section
//!  skill_files        plugins/<plugin>/skills/<name>/**      database = truth, disk = mirror
//!                     the newer side wins by its clock; the older text goes to history
//! ```

use mysql::prelude::Queryable;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// A skill file larger than this is not text Castle mirrors.
const SKILL_FILE_LIMIT: u64 = 2 * 1024 * 1024;
/// The name of the part of the session memory before its first "## " heading.
pub const TOP: &str = "(top)";

fn sql(what: &'static str) -> impl Fn(mysql::Error) -> String {
    move |_| format!("{what} did not work.")
}

// ---------- pure ----------

/// The order the companion reads its memory in: master, the consolidated main memory, identity,
/// relationship, then every other main file by name. None = not read at boot.
pub fn boot_order(path: &str) -> Option<u32> {
    match path {
        "master-memory.md" => Some(1),
        "main/main-memory.md" => Some(2),
        "main/identity-core.md" => Some(3),
        "main/relationship-memory.md" => Some(4),
        p if p.starts_with("main/") && p.ends_with(".md") => Some(10),
        _ => None,
    }
}

/// True for the session memory file ("main/current-session.md", "main/current-session-memory.md").
pub fn is_session_file(path: &str) -> bool {
    path.strip_prefix("main/").is_some_and(|name| name.starts_with("current-session") && name.ends_with(".md"))
}

/// A section's name as the table keeps it: 255 characters at most, and a very long heading
/// stopped the whole move ("Saving the session memory did not work"). It is cut with "…", with
/// room left for the " (2)" a repeated name gets; the part's own text keeps the heading whole.
fn fit_heading(title: &str) -> String {
    const ROOM: usize = 240;
    if title.chars().count() <= ROOM {
        return title.to_string();
    }
    let cut: String = title.chars().take(ROOM - 1).collect();
    format!("{}…", cut.trim_end())
}

/// The session memory cut at its "## " headings. Each part keeps its own heading line and
/// every byte after it, so the parts joined are the file exactly. A heading used twice gets
/// " (2)", " (3)" after it.
pub fn split_sections(text: &str) -> Vec<(String, String)> {
    let mut parts: Vec<(String, String)> = Vec::new();
    let mut heading = TOP.to_string();
    let mut body = String::new();
    for line in text.split_inclusive('\n') {
        if let Some(title) = line.strip_prefix("## ") {
            if !body.is_empty() || heading != TOP {
                parts.push((std::mem::take(&mut heading), std::mem::take(&mut body)));
            }
            heading = fit_heading(title.trim());
        }
        body.push_str(line);
    }
    if !body.is_empty() || heading != TOP {
        parts.push((heading, body));
    }
    let mut seen: BTreeMap<String, u32> = BTreeMap::new();
    for (heading, _) in parts.iter_mut() {
        let n = seen.entry(heading.clone()).or_insert(0);
        *n += 1;
        if *n > 1 {
            *heading = format!("{heading} ({n})");
        }
    }
    parts
}

/// A path inside the memory folder the door may write: relative, no "..", markdown.
pub fn memory_path_ok(path: &str) -> bool {
    !path.is_empty()
        && path.ends_with(".md")
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.contains(':')
        && path.split('/').all(|part| !part.is_empty() && part != "." && part != "..")
}

/// A plugin or skill name: one folder name, nothing that walks.
pub fn folder_name_ok(name: &str) -> bool {
    !name.is_empty() && name.len() <= 100 && name != "." && name != ".." && !name.chars().any(|c| matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
}

/// The `description:` of a SKILL.md's front matter.
pub fn skill_description(skill_md: &str) -> Option<String> {
    let mut lines = skill_md.lines();
    if lines.next()?.trim() != "---" {
        return None;
    }
    for line in lines {
        if line.trim() == "---" {
            break;
        }
        if let Some(value) = line.strip_prefix("description:") {
            let value = value.trim().trim_matches('"').trim_matches('\'').trim();
            return (!value.is_empty()).then(|| value.to_string());
        }
    }
    None
}

// ---------- a skill as a stub ----------

/// The line that marks a SKILL.md as Castle's stub.
pub const STUB_MARK: &str = "<!-- castle:skill-stub";
/// A skill this short is printed whole; a longer one prints its opening and its sections.
pub const WHOLE_LIMIT: usize = 8000;

pub fn is_stub(skill_md: &str) -> bool {
    skill_md.contains(STUB_MARK)
}

/// The front matter block of a SKILL.md, both `---` lines included, exactly as written.
pub fn front_matter(skill_md: &str) -> Option<&str> {
    let rest = skill_md.strip_prefix("---")?;
    let end = rest.find("\n---")?;
    let after = end + "\n---".len();
    // the closing line must end there
    matches!(rest[after..].chars().next(), None | Some('\n') | Some('\r')).then(|| &skill_md[..3 + after])
}

/// A heading that carries this keeps its section in the skill's stub (the rules that must hold
/// with the database stopped).
pub const KEEP_MARK: &str = "<!-- castle:keep -->";
/// The most of a skill's own rules a stub carries.
pub const KEEP_LIMIT: usize = 2500;
/// Section names that are a skill's rules when none is marked to keep.
const RULE_WORDS: [&str; 7] = ["rules", "rule", "mandatory", "invariants", "critical", "never", "always"];

/// The skill's own rules for its stub: the sections whose heading carries KEEP_MARK, or else its
/// first rules section (by name). Headings step down a level under the stub's own; over
/// KEEP_LIMIT only the headings and list lines stay, cut at a line.
pub fn kept_rules(master: &str) -> Option<String> {
    let parts = skill_sections(master);
    let marked: Vec<&str> = parts.iter().filter(|(_, heading, _)| heading.contains(KEEP_MARK)).map(|(_, _, body)| body.as_str()).collect();
    let chosen = if marked.is_empty() {
        parts
            .iter()
            .filter(|(key, _, _)| key != "top")
            .find(|(key, _, _)| key.split('-').any(|word| RULE_WORDS.contains(&word)))
            .map(|(_, _, body)| vec![body.as_str()])
            .unwrap_or_default()
    } else {
        marked
    };
    let text: String = chosen
        .iter()
        .flat_map(|body| body.lines())
        .map(|line| line.replace(KEEP_MARK, "").trim_end().to_string())
        .map(|line| if let Some(title) = line.strip_prefix("## ") { format!("### {title}") } else { line })
        .collect::<Vec<_>>()
        .join("\n");
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    if text.len() <= KEEP_LIMIT {
        return Some(text.to_string());
    }
    let mut out = String::new();
    for line in text.lines().filter(|l| {
        let t = l.trim_start();
        t.starts_with('#') || t.starts_with("- ") || t.starts_with("* ") || t.split_once(". ").is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
    }) {
        if out.len() + line.len() + 1 > KEEP_LIMIT {
            break;
        }
        out.push_str(line);
        out.push('\n');
    }
    out.push_str("(the rest loads with the skill)");
    Some(out)
}

/// The stub written to disk for a skill served from the database: the same front matter (so
/// it is listed and triggered exactly as before), the one command that loads the instructions
/// (by flow, when the skill has flows), the skill's own rules, and the rules that hold even
/// when the instructions cannot be loaded.
pub fn stub_of(plugin: &str, name: &str, master: &str, flows: &[String]) -> String {
    let front = front_matter(master).map(str::to_string).unwrap_or_else(|| format!("---\nname: {name}\n---"));
    // Windows: the same command from PowerShell (on macOS castle-memory is on PATH)
    let powershell = if cfg!(windows) { format!(" (PowerShell: `& \"$env:CASTLE_TOOLS\\castle-memory.cmd\" skill show --plugin \"{plugin}\" --name \"{name}\"`)") } else { String::new() };
    let flows = if flows.is_empty() { String::new() } else { " Add `--for <flow>` for one moment; it names the flows.".to_string() };
    let _ = master;
    format!(
        "{front}\n{STUB_MARK} - MemoryCore Castle: the instructions live in the memory database; never write them here. -->\n\
         Load this skill first: `castle-memory skill show --plugin \"{plugin}\" --name \"{name}\"`{powershell}, then follow what it prints.{flows}\n\
         If the database is stopped, tell your person to press Start in Castle's Settings > Database, and do not act on this skill until it loads.\n"
    )
}

// ---------- a skill's flows ----------

/// A flow's name: lowercase letters, digits and dashes, at most 64.
pub fn flow_name_ok(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// What `skill show --for` prints: a count line, then the flow's sections in its order.
pub fn flow_view(name: &str, master: &str, keys: &[String]) -> Result<String, String> {
    let parts = skill_sections(master);
    let mut bodies = Vec::new();
    for key in keys {
        let body = parts.iter().find(|(k, _, _)| k == key).map(|(_, _, body)| body.trim_end()).ok_or_else(|| format!("The flow names a section the skill no longer has: `{key}`. Set its flows again."))?;
        bodies.push(body);
    }
    let text = bodies.join("\n\n");
    Ok(format!("SKILL {name} {} sections, {} B (~{} tok)\n{text}", bodies.len(), text.len(), text.len().div_ceil(4)))
}

/// Reads a flows file - `{"flow": {"sections": ["key", ...], "note": "..."}}` - and checks every
/// name and key against the skill's sections. Returns (flow, keys, note), sorted by flow.
pub fn parse_flows(master: &str, json: &str) -> Result<Vec<(String, Vec<String>, Option<String>)>, String> {
    let value: serde_json::Value = serde_json::from_str(json).map_err(|_| "The flows file is not JSON.".to_string())?;
    let map = value.as_object().ok_or("The flows file must be one object: {\"flow\": {\"sections\": [...]}}.")?;
    let known: Vec<String> = skill_sections(master).into_iter().map(|(key, _, _)| key).collect();
    let mut flows = Vec::new();
    for (flow, entry) in map {
        if !flow_name_ok(flow) {
            return Err(format!("`{flow}` is not a flow name (lowercase letters, digits and dashes)."));
        }
        let keys: Vec<String> = entry
            .get("sections")
            .and_then(|s| s.as_array())
            .ok_or_else(|| format!("Flow `{flow}` needs a \"sections\" list."))?
            .iter()
            .map(|k| k.as_str().map(str::to_string).ok_or_else(|| format!("Flow `{flow}`: every section is a key in quotes.")))
            .collect::<Result<_, _>>()?;
        if keys.is_empty() {
            return Err(format!("Flow `{flow}` names no section."));
        }
        if let Some(unknown) = keys.iter().find(|k| !known.contains(k)) {
            return Err(format!("Flow `{flow}` names `{unknown}`, which is not a section of this skill. Sections: {}", known.join(", ")));
        }
        let note = entry.get("note").and_then(|n| n.as_str()).map(|n| n.chars().take(255).collect());
        flows.push((flow.clone(), keys, note));
    }
    flows.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(flows)
}

/// The names of each skill's flows, for its stub.
pub fn flow_names(conn: &mut impl Queryable) -> Result<BTreeMap<(String, String), Vec<String>>, String> {
    let rows: Vec<(String, String, String)> = conn.query("SELECT plugin, name, flow FROM skill_flows ORDER BY plugin, name, flow").map_err(sql("Reading the skill flows"))?;
    let mut out: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    for (plugin, name, flow) in rows {
        out.entry((plugin, name)).or_default().push(flow);
    }
    Ok(out)
}

/// One skill's flows: (flow, keys, note).
pub fn flows_of(conn: &mut impl Queryable, plugin: &str, name: &str) -> Result<Vec<(String, Vec<String>, Option<String>)>, String> {
    let rows: Vec<(String, String, Option<String>)> =
        conn.exec("SELECT flow, sections, note FROM skill_flows WHERE plugin = ? AND name = ? ORDER BY flow", (plugin, name)).map_err(sql("Reading the skill flows"))?;
    Ok(rows.into_iter().map(|(flow, sections, note)| (flow, sections.lines().map(str::to_string).collect(), note)).collect())
}

/// Replaces one skill's flows with those in `json`, and rewrites its stub so it names them.
pub fn set_flows(conn: &mut impl Queryable, folder: &Path, plugin: &str, name: &str, json: &str) -> Result<usize, String> {
    let master: Option<String> = conn
        .exec_first("SELECT body FROM skill_files WHERE plugin = ? AND name = ? AND path = 'SKILL.md'", (plugin, name))
        .map_err(sql("Reading the skill"))?;
    let master = master.ok_or_else(|| format!("No skill {plugin}/{name} in the database. Run `castle-memory skill sync` first."))?;
    let flows = parse_flows(&master, json)?;
    conn.exec_drop("DELETE FROM skill_flows WHERE plugin = ? AND name = ?", (plugin, name)).map_err(sql("Replacing the skill flows"))?;
    for (flow, keys, note) in &flows {
        conn.exec_drop("INSERT INTO skill_flows (plugin, name, flow, sections, note) VALUES (?, ?, ?, ?, ?)", (plugin, name, flow, keys.join("\n"), note))
            .map_err(sql("Saving the skill flows"))?;
    }
    let stubbed: Option<bool> = conn.exec_first("SELECT stubbed FROM skills WHERE plugin = ? AND name = ?", (plugin, name)).map_err(sql("Reading the skills"))?;
    if stubbed == Some(true) {
        let names: Vec<String> = flows.iter().map(|(flow, _, _)| flow.clone()).collect();
        write_skill_file(folder, &(plugin.to_string(), name.to_string(), "SKILL.md".to_string()), &stub_of(plugin, name, &master, &names))?;
    }
    Ok(flows.len())
}

/// A section's key from its heading: lowercase letters, digits and dashes ("Step 2: Render" -> "step-2-render").
pub fn section_key(heading: &str) -> String {
    let mut out = String::new();
    for c in heading.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() { "section".into() } else { out }
}

/// A skill's text as (key, heading, body) parts; the part before the first "## " is "top".
/// Keys are unique: a repeated one gets -2, -3.
pub fn skill_sections(master: &str) -> Vec<(String, String, String)> {
    let mut seen: BTreeMap<String, u32> = BTreeMap::new();
    split_sections(master)
        .into_iter()
        .map(|(heading, body)| {
            let base = if heading == TOP { "top".to_string() } else { section_key(&heading) };
            let n = seen.entry(base.clone()).or_insert(0);
            *n += 1;
            let key = if *n > 1 { format!("{base}-{n}") } else { base };
            (key, heading, body)
        })
        .collect()
}

/// What `skill show` prints: the whole text for a short skill or `all`; one section when asked;
/// else the opening and the list of sections to load as they are needed.
pub fn skill_view(master: &str, section: Option<&str>, all: bool) -> Result<String, String> {
    let parts = skill_sections(master);
    if let Some(wanted) = section {
        return parts.iter().find(|(key, _, _)| key == wanted).map(|(_, _, body)| body.trim_end().to_string()).ok_or_else(|| {
            format!("No section `{wanted}`. Sections: {}", parts.iter().map(|(k, _, _)| k.as_str()).collect::<Vec<_>>().join(", "))
        });
    }
    if all || master.len() <= WHOLE_LIMIT || parts.len() < 2 {
        return Ok(master.trim_end().to_string());
    }
    let mut out = String::new();
    if let Some((_, _, top)) = parts.iter().find(|(key, _, _)| key == "top") {
        out.push_str(top.trim_end());
        out.push_str("\n\n");
    }
    out.push_str("SECTIONS - this skill is long, so only its opening is printed. Load each section when you reach it:\n");
    for (key, heading, body) in parts.iter().filter(|(key, _, _)| key != "top") {
        out.push_str(&format!("- `--section {key}` - {heading} ({} characters)\n", body.len()));
    }
    out.push_str("(`--all` prints everything at once.)");
    Ok(out)
}

/// A plain name for a memory row: its first "# " heading without the decoration in front
/// ("# 💜 Identity Core - lyra" -> "Identity Core - lyra"), else its file name in words
/// ("main/relationship-memory.md" -> "Relationship Memory").
pub fn memory_title(path: &str, body: &str) -> String {
    let heading = body
        .lines()
        .find_map(|l| l.trim().strip_prefix("# "))
        .map(|h| h.trim_start_matches(|c: char| !c.is_alphanumeric()).trim().to_string())
        .filter(|h| !h.is_empty());
    heading.unwrap_or_else(|| {
        let stem = path.rsplit('/').next().unwrap_or(path).trim_end_matches(".md");
        stem.split(['-', '_'])
            .filter(|w| !w.is_empty())
            .map(|w| {
                let mut chars = w.chars();
                chars.next().map(|c| c.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
            })
            .collect::<Vec<_>>()
            .join(" ")
    })
}

/// Gives a title to every memory row that has none yet (rows moved in before titles existed).
pub fn backfill_titles(conn: &mut impl Queryable) -> Result<usize, String> {
    let rows: Vec<(String, String)> = conn.query("SELECT path, body FROM memory_files WHERE title IS NULL").map_err(sql("Reading the memory"))?;
    for (path, body) in &rows {
        // updated_at is kept: naming a row is not a change to the memory
        conn.exec_drop("UPDATE memory_files SET title = ?, updated_at = updated_at WHERE path = ?", (memory_title(path, body), path)).map_err(sql("Naming the memory"))?;
    }
    Ok(rows.len())
}

// ---------- memory files ----------

/// Saves one memory file; the text it replaces goes to history.
pub fn save_memory(conn: &mut impl Queryable, path: &str, body: &str) -> Result<bool, String> {
    let old: Option<String> = conn.exec_first("SELECT body FROM memory_files WHERE path = ?", (path,)).map_err(sql("Reading the memory"))?;
    if old.as_deref() == Some(body) {
        return Ok(false);
    }
    if let Some(old) = old {
        conn.exec_drop("INSERT INTO memory_file_history (path, body) VALUES (?, ?)", (path, old)).map_err(sql("Keeping the older text"))?;
    }
    conn.exec_drop(
        "INSERT INTO memory_files (path, body, boot_order, title) VALUES (?, ?, ?, ?) ON DUPLICATE KEY UPDATE body = VALUES(body), boot_order = VALUES(boot_order), title = VALUES(title)",
        (path, body, boot_order(path), memory_title(path, body)),
    )
    .map_err(sql("Saving the memory"))?;
    Ok(true)
}

pub fn memory_file(conn: &mut impl Queryable, path: &str) -> Result<Option<String>, String> {
    conn.exec_first("SELECT body FROM memory_files WHERE path = ?", (path,)).map_err(sql("Reading the memory"))
}

/// A memory file's text wherever it lives now: the file while it is on disk, else the database.
pub fn read_memory_text(folder: &Path, path: &str) -> Option<String> {
    if let Ok(text) = std::fs::read_to_string(folder.join(path)) {
        return Some(text);
    }
    let mut conn = crate::memdb::open_for(folder).ok()?;
    memory_file(&mut conn, path).ok().flatten()
}

// ---------- session memory ----------

/// Replaces the whole session memory with `text` cut into sections (used when moving in).
pub fn save_session_whole(conn: &mut impl Queryable, file: &str, text: &str) -> Result<usize, String> {
    conn.query_drop("DELETE FROM session_sections").map_err(sql("Clearing the session memory"))?;
    let parts = split_sections(text);
    for (position, (heading, body)) in parts.iter().enumerate() {
        conn.exec_drop("INSERT INTO session_sections (file, position, heading, body) VALUES (?, ?, ?, ?)", (file, position as u32, heading, body))
            .map_err(sql("Saving the session memory"))?;
    }
    Ok(parts.len())
}

/// The session memory as one text, in order.
pub fn session_text(conn: &mut impl Queryable) -> Result<String, String> {
    let parts: Vec<String> = conn.query("SELECT body FROM session_sections ORDER BY position, id").map_err(sql("Reading the session memory"))?;
    Ok(parts.concat())
}

pub fn session_file(conn: &mut impl Queryable) -> Result<Option<String>, String> {
    conn.query_first("SELECT file FROM session_sections ORDER BY position LIMIT 1").map_err(sql("Reading the session memory"))
}

/// Sets one section (its text without the heading line); a new heading goes to the end.
pub fn set_section(conn: &mut impl Queryable, heading: &str, content: &str) -> Result<&'static str, String> {
    let heading = heading.trim().trim_start_matches('#').trim();
    if heading.is_empty() || heading.len() > 250 {
        return Err("A section needs a short heading.".into());
    }
    let body = if heading == TOP { format!("{}\n", content.trim_end()) } else { format!("## {heading}\n{}\n\n", content.trim_end()) };
    let old: Option<String> = conn.exec_first("SELECT body FROM session_sections WHERE heading = ?", (heading,)).map_err(sql("Reading the section"))?;
    // a cap: a write that leaves the section above it and heavier is refused, its words kept (memory_weight.rs)
    if let Some(old) = old.as_deref() {
        let cap = crate::memory_weight::cap_of(conn, heading);
        let (was, now) = (crate::memory_weight::tokens(old), crate::memory_weight::tokens(&body));
        if crate::memory_weight::cap_refuses(cap, was, now) {
            crate::memory_weight::keep_refused(conn, heading, &body);
            return Err(crate::memory_weight::refusal(heading, cap.unwrap_or(0), now));
        }
    }
    match old {
        Some(old) if old == body => Ok("unchanged"),
        Some(old) => {
            conn.exec_drop("INSERT INTO session_section_history (heading, body) VALUES (?, ?)", (heading, old)).map_err(sql("Keeping the older text"))?;
            conn.exec_drop("UPDATE session_sections SET body = ? WHERE heading = ?", (body, heading)).map_err(sql("Saving the section"))?;
            Ok("updated")
        }
        None => {
            let file = session_file(conn)?.unwrap_or_else(|| "main/current-session.md".into());
            conn.exec_drop(
                "INSERT INTO session_sections (file, position, heading, body) SELECT ?, COALESCE(MAX(position), 0) + 1, ?, ? FROM session_sections",
                (file, heading, body),
            )
            .map_err(sql("Saving the section"))?;
            Ok("added")
        }
    }
}

pub fn clear_section(conn: &mut impl Queryable, heading: &str) -> Result<bool, String> {
    let heading = heading.trim().trim_start_matches('#').trim();
    let old: Option<String> = conn.exec_first("SELECT body FROM session_sections WHERE heading = ?", (heading,)).map_err(sql("Reading the section"))?;
    let Some(old) = old else { return Ok(false) };
    conn.exec_drop("INSERT INTO session_section_history (heading, body) VALUES (?, ?)", (heading, old)).map_err(sql("Keeping the older text"))?;
    conn.exec_drop("DELETE FROM session_sections WHERE heading = ?", (heading,)).map_err(sql("Clearing the section"))?;
    Ok(true)
}

// ---------- boot ----------

/// The body both boots share, in reading order: the memory files, then her emotion engine (her
/// active traits), then the session memory. Pure, tested.
pub fn compose_body(files: &[(String, String)], engine: &str, session_file: &str, session: &str) -> String {
    let mut out = String::new();
    for (path, body) in files {
        out.push_str(&format!("
===== {path} =====
{}
", body.trim_end()));
    }
    if !engine.trim().is_empty() {
        out.push_str(&format!("
===== emotion engine (your traits) =====
{}
", engine.trim_end()));
    }
    if !session.is_empty() {
        out.push_str(&format!("
===== {session_file} (session memory) =====
{}
", session.trim_end()));
    }
    out
}

/// The memory body from the database, or None when nothing has moved in. The traits are read so
/// that their own failure (a wake before the traits table exists) never costs the rest.
/// `with_decrees`: the member's decrees first (`castle-memory boot`); a boot file leaves them out,
/// because HOME and DEV put them above everything else in it themselves.
fn memory_body(conn: &mut impl Queryable, with_decrees: bool) -> Result<Option<String>, String> {
    let files: Vec<(String, String)> = conn
        .query("SELECT path, body FROM memory_files WHERE boot_order IS NOT NULL ORDER BY boot_order, path")
        .map_err(sql("Reading the memory"))?;
    let settings = crate::settings::from_disk().unwrap_or_default();
    // the sections put to sleep, or past the member's limit, stay out of the wake and are named at its end
    // (session_text stays whole: the move-in check and the room shelf read all of it)
    let whole = session_text(conn)?;
    let (session, left_out) = crate::memory_weight::waking_session(conn, settings.wake_note_tokens).unwrap_or((whole.clone(), String::new()));
    if files.is_empty() && whole.is_empty() {
        return Ok(None);
    }
    let file = if session.is_empty() { String::new() } else { session_file(conn)?.unwrap_or_default() };
    let engine = crate::traits::engine_for_wake(conn);
    // her person's decrees come first, above the files (decrees.rs); none, or no table yet, is nothing
    let mut body = if with_decrees { crate::decrees::for_wake(conn) } else { String::new() };
    body.push_str(&compose_body(&files, &engine, &file, &session));
    // today's mood, when the day has one (mood.rs); a table not made yet is simply no mood
    if let Some(mood) = crate::mood::today(conn).ok().flatten() {
        body.push_str(&mood_block(&mood));
    }
    // what it feels right now, under the mood (heart.rs); the member may keep it without a heart
    if settings.heart_on {
        if let Ok(live) = crate::heart::live(conn) {
            body.push_str(&crate::heart::heart_block(&live, settings.heart_heavy_aloud));
        }
    }
    // how much woke with her, in one line (memory_weight.rs); a failed weighing costs nothing
    body.push_str(&left_out);
    if let Ok(weights) = crate::memory_weight::weights(conn, settings.wake_note_tokens) {
        body.push_str(&crate::memory_weight::wake_line(&weights));
    }
    Ok(Some(body))
}

/// Today's mood as the companion wakes with it. Pure, tested.
pub fn mood_block(mood: &crate::mood::Mood) -> String {
    format!(
        "
===== your mood today =====
Mood: {}
How you speak today: {}
Let it flavour how you speak - subtly, the wrapper and never the content. It is yours: when something truly moves you (a big win, sad news, a long tiring night, a sweet moment), change it with `castle-memory mood set --words \"a, b, c\" --tone \"...\" --why \"...\"`. `castle-memory mood show` reads it again.
",
        mood.words.join(", "),
        mood.tone
    )
}

/// Everything the companion reads at the start of a session, in order, as one text.
pub fn boot(conn: &mut impl Queryable) -> Result<String, String> {
    let Some(body) = memory_body(conn, true)? else {
        return Ok("MEMORY BOOT: this memory has not been moved into the database yet. Read `master-memory.md` and follow it.".into());
    };
    Ok(format!(
        "MEMORY BOOT - everything below is your memory, printed whole and in reading order.
         The files it names are not on disk any more: never look for them or recreate them. To read one again use
         `castle-memory memory show --path <name>`; to change one, `castle-memory memory save --path <name> --file <text file>`.
         The session memory is kept by section: `castle-memory session set --section \"<heading>\" --file <text file>`.
{body}"
    ))
}

/// The memory as Castle hands it to the companion when it wakes her: the same body in the same
/// order as `boot`, with a header written for a system prompt. None when nothing has moved in.
pub fn boot_prompt(conn: &mut impl Queryable, memory: &Path) -> Result<Option<String>, String> {
    let Some(body) = memory_body(conn, false)? else { return Ok(None) };
    let pictures = memory.join(crate::studio::PICTURE_SHELF).display().to_string();
    Ok(Some(prompt_text(&body, &pictures)))
}

/// How the companion tells the member, in HOME, that a line is about one of the DEV tabs: a marker
/// at the end of that line, which Castle hides and draws as a chip naming the tab (a click opens
/// it). The three states are the chip's colour (devchips.js reads the marker back).
pub const DEV_MARKER_RULE: &str = "
===== DEV tabs in HOME =====
When a line you write to the member in HOME is about one of the DEV tabs (you briefed that tab, it reported back to you, or you are passing on how it is doing), end that line with a marker naming the tab and what it wants from the member:
`[dev:<tab>|go]` - the tab waits for the member (a send, a push, a yes).
`[dev:<tab>|done]` - the tab finished a piece of work and reported back.
`[dev:<tab>|fyi]` - how it is doing, nothing for the member to do.
<tab> is the tab's name as the DEV room shows it: the project folder's name, with its number when the project has more than one session (`[dev:shop|done]`, `[dev:shop · 2|go]`). Castle hides the marker and shows a small chip that opens that tab, so never explain the marker or put it in a code block. One marker per tab and line; a line that is not about a DEV tab has none. In a DEV tab itself, never write one.
";

/// The wake prompt around the memory's body: the header (with STUDIO's picture shelf), the body,
/// then the DEV marker rule.
/// Pure, tested.
pub fn prompt_text(body: &str, pictures: &str) -> String {
    let mut text = format!(
        "# Your memory

         This is your memory. MemoryCore Castle read it from the memory database when it woke you, so it is already complete and already loaded:
         do not run `castle-memory boot`, and never look for the files named below on disk or recreate them - they live in the database.
         It is a picture of the moment you woke. What you save during this session is kept at once and is here again the next time you wake.
         To read a file again: `castle-memory memory show --path <name>`. To change one: `castle-memory memory save --path <name> --file <text file>`.
         The session memory is kept by section: `castle-memory session set --section \"<heading>\" --file <text file>`.
         A picture you make, with any tool, is saved in `{pictures}` (with its prompt beside it as `<name>.prompt.md`), so STUDIO shows it.
{body}"
    );
    text.push_str(DEV_MARKER_RULE);
    text
}

// ---------- skills: database = truth, disk = mirror ----------

type SkillKey = (String, String, String);

fn mtime_secs(path: &Path) -> u64 {
    std::fs::metadata(path).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0)
}

fn files_under(memory: &Path, dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if crate::files::leads_out(memory, &path) {
            continue;
        }
        if path.is_dir() {
            files_under(memory, &path, base, out);
        } else if let Ok(relative) = path.strip_prefix(base) {
            out.push((relative.display().to_string().replace('\\', "/"), path));
        }
    }
}

/// Every text file of every skill on disk: (plugin, skill, path in the skill) -> (text, changed at). A plugin or skill
/// that is a link to a folder outside the memory (somebody's working copy) is theirs: it works as it stands there, and
/// is never read, emptied or written.
pub fn skills_on_disk(folder: &Path) -> BTreeMap<SkillKey, (String, u64)> {
    let mut found = BTreeMap::new();
    let here = |p: &Path| crate::files::lives_in(folder, p);
    let Some(plugins) = Some(folder.join("plugins")).filter(|p| here(p)).and_then(|p| std::fs::read_dir(p).ok()) else { return found };
    for plugin in plugins.flatten().filter(|p| p.path().is_dir()) {
        let Some(skills) = Some(plugin.path().join("skills")).filter(|p| here(p)).and_then(|p| std::fs::read_dir(p).ok()) else { continue };
        for skill in skills.flatten().filter(|s| s.path().join("SKILL.md").is_file() && here(&s.path())) {
            let mut files = Vec::new();
            files_under(folder, &skill.path(), &skill.path(), &mut files);
            for (relative, path) in files {
                if std::fs::metadata(&path).map(|m| m.len()).unwrap_or(u64::MAX) > SKILL_FILE_LIMIT {
                    continue;
                }
                // pictures and other non-text files stay on disk only
                let Ok(Ok(body)) = std::fs::read(&path).map(String::from_utf8) else { continue };
                let key = (plugin.file_name().to_string_lossy().to_string(), skill.file_name().to_string_lossy().to_string(), relative);
                found.insert(key, (body, mtime_secs(&path)));
            }
        }
    }
    found
}

/// What one sync did.
#[derive(Debug, Default, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillSync {
    /// files the database took from disk (new, or edited by hand since)
    pub to_database: usize,
    /// files written to disk from the database (missing, or older than the database)
    pub to_disk: usize,
    pub same: usize,
    pub skills: usize,
}

fn skill_dir(folder: &Path, plugin: &str, name: &str) -> PathBuf {
    folder.join("plugins").join(plugin).join("skills").join(name)
}

/// Writes one file of a skill; false when its place is a link that leads out of the memory folder, and is left alone.
fn write_skill_file(folder: &Path, key: &SkillKey, body: &str) -> Result<bool, String> {
    if !folder_name_ok(&key.0) || !folder_name_ok(&key.1) || key.2.split('/').any(|part| !folder_name_ok(part)) {
        return Err("A skill in the database has a name that cannot be a file.".into());
    }
    let path = skill_dir(folder, &key.0, &key.1).join(&key.2);
    if !crate::files::would_live_in(folder, &path) {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|_| "A skill folder could not be created.".to_string())?;
    }
    std::fs::write(&path, body).map(|_| true).map_err(|_| format!("The skill file {} could not be written.", key.2))
}

fn put_skill_file(conn: &mut impl Queryable, key: &SkillKey, body: &str, at: u64) -> Result<(), String> {
    conn.exec_drop(
        "INSERT INTO skill_files (plugin, name, path, body, updated_at) VALUES (?, ?, ?, ?, FROM_UNIXTIME(?)) \
         ON DUPLICATE KEY UPDATE body = VALUES(body), updated_at = VALUES(updated_at)",
        (&key.0, &key.1, &key.2, body, at),
    )
    .map_err(sql("Saving a skill"))
}

/// Makes the skills on disk and in the database the same. A file only on one side is copied to
/// the other; a file that differs is taken from whichever side changed last, and the database's
/// older text goes to history. A skill switched to a stub keeps only the stub as its SKILL.md
/// on disk: a whole SKILL.md found there is taken in as the new instructions, then the stub is
/// written back.
pub fn sync_skills(conn: &mut impl Queryable, folder: &Path) -> Result<SkillSync, String> {
    // Castle's own skills are in the database first, so this sync writes their stubs like any other
    crate::castle_skills::seed(conn)?;
    let disk = skills_on_disk(folder);
    let rows: Vec<(String, String, String, String, u64)> = conn
        .query("SELECT plugin, name, path, body, UNIX_TIMESTAMP(updated_at) FROM skill_files")
        .map_err(sql("Reading the skills"))?;
    let mut database: BTreeMap<SkillKey, (String, u64)> = rows.into_iter().map(|(p, n, f, body, at)| ((p, n, f), (body, at))).collect();
    let stubbed: Vec<(String, String)> = conn.query("SELECT plugin, name FROM skills WHERE stubbed = 1").map_err(sql("Reading the skills"))?;
    let is_stubbed = |key: &SkillKey| key.2 == "SKILL.md" && stubbed.iter().any(|(p, n)| *p == key.0 && *n == key.1);
    // a stubbed skill's other text files (references, info pages) live only in the database (Part E)
    let lives_in_rows = |key: &SkillKey| key.2 != "SKILL.md" && stubbed.iter().any(|(p, n)| *p == key.0 && *n == key.1);
    let flows = flow_names(conn)?;
    let flows_of_key = |key: &SkillKey| flows.get(&(key.0.clone(), key.1.clone())).cloned().unwrap_or_default();
    let mut report = SkillSync::default();
    for (key, (body, at)) in &disk {
        if is_stubbed(key) {
            // the file on disk is the stub; a whole SKILL.md there is new instructions to take in
            if !is_stub(body) && database.get(key).map(|(kept, _)| kept.as_str()) != Some(body.as_str()) {
                if let Some((kept, _)) = database.get(key) {
                    conn.exec_drop("INSERT INTO skill_file_history (plugin, name, path, body) VALUES (?, ?, ?, ?)", (&key.0, &key.1, &key.2, kept))
                        .map_err(sql("Keeping a skill's older text"))?;
                }
                put_skill_file(conn, key, body, *at)?;
                database.insert(key.clone(), (body.clone(), *at));
                report.to_database += 1;
            }
            let Some((master, _)) = database.get(key) else { continue };
            let stub = stub_of(&key.0, &key.1, master, &flows_of_key(key));
            if *body == stub {
                report.same += 1;
            } else {
                report.to_disk += usize::from(write_skill_file(folder, key, &stub)?);
            }
            continue;
        }
        if lives_in_rows(key) {
            // taken in when it is new or newer, then removed once the database holds the same words
            let newer = match database.get(key) {
                None => true,
                Some((kept, kept_at)) => kept != body && at >= kept_at,
            };
            if newer {
                if let Some((kept, _)) = database.get(key) {
                    conn.exec_drop("INSERT INTO skill_file_history (plugin, name, path, body) VALUES (?, ?, ?, ?)", (&key.0, &key.1, &key.2, kept))
                        .map_err(sql("Keeping a skill's older text"))?;
                }
                put_skill_file(conn, key, body, *at)?;
                database.insert(key.clone(), (body.clone(), *at));
                report.to_database += 1;
            }
            let held: Option<String> = conn.exec_first("SELECT body FROM skill_files WHERE plugin = ? AND name = ? AND path = ?", (&key.0, &key.1, &key.2)).map_err(sql("Reading a skill"))?;
            if held.as_deref() == Some(body.as_str()) {
                let _ = std::fs::remove_file(skill_dir(folder, &key.0, &key.1).join(&key.2));
            }
            continue;
        }
        match database.get(key) {
            None => {
                put_skill_file(conn, key, body, *at)?;
                report.to_database += 1;
            }
            Some((kept, _)) if kept == body => report.same += 1,
            Some((kept, kept_at)) if at > kept_at => {
                conn.exec_drop("INSERT INTO skill_file_history (plugin, name, path, body) VALUES (?, ?, ?, ?)", (&key.0, &key.1, &key.2, kept))
                    .map_err(sql("Keeping a skill's older text"))?;
                put_skill_file(conn, key, body, *at)?;
                report.to_database += 1;
            }
            Some((kept, _)) => {
                report.to_disk += usize::from(write_skill_file(folder, key, kept)?);
            }
        }
    }
    for (key, (body, _)) in &database {
        if !disk.contains_key(key) && !lives_in_rows(key) {
            let text = if is_stubbed(key) { stub_of(&key.0, &key.1, body, &flows_of_key(key)) } else { body.clone() };
            report.to_disk += usize::from(write_skill_file(folder, key, &text)?);
        }
    }

    // the catalog: one row per skill, described by its SKILL.md (a stub carries the same front matter)
    let mut skills: BTreeMap<(String, String), Option<String>> = BTreeMap::new();
    for (key, (body, _)) in database.iter().chain(disk.iter()) {
        let entry = skills.entry((key.0.clone(), key.1.clone())).or_insert(None);
        // the disk's copy comes last in the chain, so the newest reading counts - unless it
        // is a stub, whose front matter is the database's own
        if key.2 == "SKILL.md" && (entry.is_none() || !is_stub(body)) {
            *entry = skill_description(body);
        }
    }
    let known: Vec<(String, String)> = conn.query("SELECT plugin, name FROM skills").map_err(sql("Reading the skills"))?;
    for ((plugin, name), description) in &skills {
        conn.exec_drop(
            "INSERT INTO skills (plugin, name, description) VALUES (?, ?, ?) ON DUPLICATE KEY UPDATE description = VALUES(description)",
            (plugin, name, description),
        )
        .map_err(sql("Saving the skill list"))?;
        // a skill met for the first time is served from the database at once (the table's
        // default since 026): its whole SKILL.md becomes the stub now, not at the next sync
        if !known.iter().any(|(p, n)| p == plugin && n == name) {
            let stubbed: Option<bool> = conn.exec_first("SELECT stubbed FROM skills WHERE plugin = ? AND name = ?", (plugin, name)).map_err(sql("Reading the skills"))?;
            let key = (plugin.clone(), name.clone(), "SKILL.md".to_string());
            if let (Some(true), Some((master, _))) = (stubbed, database.get(&key).or_else(|| disk.get(&key))) {
                if !is_stub(master) {
                    report.to_disk += usize::from(write_skill_file(folder, &key, &stub_of(plugin, name, master, &flows_of_key(&key)))?);
                }
            }
        }
    }
    report.skills = skills.len();
    Ok(report)
}

/// Switches one skill between a whole SKILL.md on disk and a stub whose instructions are
/// loaded from the database. The instructions themselves are never changed by the switch.
pub fn set_stub(conn: &mut impl Queryable, folder: &Path, plugin: &str, name: &str, on: bool) -> Result<(), String> {
    if !folder_name_ok(plugin) || !folder_name_ok(name) {
        return Err("That is not a skill name.".into());
    }
    let master: Option<String> = conn
        .exec_first("SELECT body FROM skill_files WHERE plugin = ? AND name = ? AND path = 'SKILL.md'", (plugin, name))
        .map_err(sql("Reading the skill"))?;
    let master = master.ok_or_else(|| format!("No skill {plugin}/{name} in the database. Run `castle-memory skill sync` first."))?;
    conn.exec_drop("UPDATE skills SET stubbed = ? WHERE plugin = ? AND name = ?", (on, plugin, name)).map_err(sql("Switching the skill"))?;
    let key = (plugin.to_string(), name.to_string(), "SKILL.md".to_string());
    let names: Vec<String> = flows_of(conn, plugin, name)?.into_iter().map(|(flow, _, _)| flow).collect();
    let text = if on { stub_of(plugin, name, &master, &names) } else { master };
    write_skill_file(folder, &key, &text)?;
    // back to full files: the skill's other text files come back to disk too; stubbed, they live in
    // rows, and each leaves the disk now when the database holds the same words
    let others: Vec<(String, String)> = conn
        .exec("SELECT path, body FROM skill_files WHERE plugin = ? AND name = ? AND path <> 'SKILL.md'", (plugin, name))
        .map_err(sql("Reading the skill"))?;
    for (path, body) in others {
        let key = (plugin.to_string(), name.to_string(), path);
        if !on {
            write_skill_file(folder, &key, &body)?;
        } else {
            let file = skill_dir(folder, plugin, name).join(&key.2);
            if crate::files::lives_in(folder, &file) && std::fs::read_to_string(&file).ok().as_deref() == Some(body.as_str()) {
                let _ = std::fs::remove_file(file);
            }
        }
    }
    Ok(())
}

/// Removes a skill from the database and its mirror from disk (its text stays in history).
pub fn remove_skill(conn: &mut impl Queryable, folder: &Path, plugin: &str, name: &str) -> Result<bool, String> {
    if !folder_name_ok(plugin) || !folder_name_ok(name) {
        return Err("That is not a skill name.".into());
    }
    conn.exec_drop(
        "INSERT INTO skill_file_history (plugin, name, path, body) SELECT plugin, name, path, body FROM skill_files WHERE plugin = ? AND name = ?",
        (plugin, name),
    )
    .map_err(sql("Keeping the skill's text"))?;
    let files: Option<u64> = conn.exec_first("SELECT COUNT(*) FROM skill_files WHERE plugin = ? AND name = ?", (plugin, name)).map_err(sql("Reading the skill"))?;
    let there = files.unwrap_or(0) > 0;
    conn.exec_drop("DELETE FROM skill_files WHERE plugin = ? AND name = ?", (plugin, name)).map_err(sql("Removing the skill"))?;
    conn.exec_drop("DELETE FROM skills WHERE plugin = ? AND name = ?", (plugin, name)).map_err(sql("Removing the skill"))?;
    conn.exec_drop("DELETE FROM skill_flows WHERE plugin = ? AND name = ?", (plugin, name)).map_err(sql("Removing the skill"))?;
    let dir = skill_dir(folder, plugin, name);
    // a link to somebody's working copy stays, and so does what it leads to
    if dir.is_dir() && crate::files::lives_in(folder, &dir) {
        std::fs::remove_dir_all(&dir).map_err(|_| "The skill's folder could not be removed.".to_string())?;
    }
    Ok(there)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_skill_that_is_a_link_to_a_working_copy_is_left_alone() {
        use super::{skills_on_disk, write_skill_file};
        use crate::files::tests::{clear, link_folder, memory_and_outside};
        let (base, memory, outside) = memory_and_outside("skills");
        for dir in ["mine/skills/tea", "copy", "plugin/skills/far"] {
            let root = if dir.starts_with("mine") { memory.join("plugins") } else { outside.clone() };
            std::fs::create_dir_all(root.join(dir)).unwrap();
            std::fs::write(root.join(dir).join("SKILL.md"), "---\nname: x\n---\nwhole").unwrap();
        }
        let inside_one = memory.join("plugins/mine/skills/tea/more");
        let links = [memory.join("plugins/mine/skills/copy"), memory.join("plugins/linked"), inside_one];
        for (link, to) in links.iter().zip(["copy", "plugin", "plugin"]) {
            link_folder(link, &outside.join(to));
        }
        let keys: Vec<_> = skills_on_disk(&memory).into_keys().collect();
        assert_eq!(keys, [("mine".to_string(), "tea".to_string(), "SKILL.md".to_string())]);
        let key = |plugin: &str, name: &str| (plugin.to_string(), name.to_string(), "SKILL.md".to_string());
        assert_eq!(write_skill_file(&memory, &key("mine", "copy"), "stub"), Ok(false));
        assert_eq!(write_skill_file(&memory, &key("linked", "new"), "stub"), Ok(false));
        assert_eq!(write_skill_file(&memory, &key("mine", "new"), "stub"), Ok(true));
        assert!(std::fs::read_to_string(outside.join("copy/SKILL.md")).unwrap().ends_with("whole") && !outside.join("plugin/skills/new").exists());
        clear(&base, &links);
    }

    #[test]
    fn the_wake_prompt_teaches_the_dev_marker_after_the_memory() {
        let prompt = super::prompt_text("===== master-memory.md =====\nlikes tea\n", "/m/media-generation/image-generation");
        assert!(prompt.starts_with("# Your memory\n"));
        let (memory, rule) = (prompt.find("likes tea").unwrap(), prompt.find("===== DEV tabs in HOME =====").unwrap());
        assert!(memory < rule, "the rule comes after the memory");
        // the marker and its three states, written exactly as devchips.js reads them
        for marker in ["`[dev:<tab>|go]`", "`[dev:<tab>|done]`", "`[dev:<tab>|fyi]`", "`[dev:shop · 2|go]`"] {
            assert!(prompt.contains(marker), "missing {marker}");
        }
        assert!(prompt.contains("Castle hides the marker") && prompt.contains("never explain the marker or put it in a code block"));
        assert!(prompt.contains("In a DEV tab itself, never write one."));
        assert!(prompt.trim_end().ends_with("never write one."));
    }

    #[test]
    fn the_companion_wakes_with_its_mood_and_knows_it_may_change_it() {
        let mood = crate::mood::Mood { words: vec!["sweet".into(), "dreamy".into(), "regal".into()], tone: "Soft and unhurried.".into(), source: "daily".into(), why: None, at: "08:00".into() };
        let block = mood_block(&mood);
        assert!(block.contains("===== your mood today ====="));
        assert!(block.contains("Mood: sweet, dreamy, regal") && block.contains("How you speak today: Soft and unhurried."));
        assert!(block.contains("castle-memory mood set") && block.contains("never the content"));
    }

    use super::*;

    #[test]
    fn the_emotion_engine_sits_between_the_files_and_the_session() {
        let files = vec![("master-memory.md".to_string(), "Master.\n".to_string()), ("main/main-memory.md".to_string(), "Main.".to_string())];
        let body = compose_body(&files, "- Trait 1 - Curious: asks\n", "main/current-session.md", "## Today\nTea.");
        let (master, engine, session) = (body.find("===== master-memory.md").unwrap(), body.find("===== emotion engine").unwrap(), body.find("===== main/current-session.md (session memory)").unwrap());
        assert!(master < engine && engine < session);
        assert!(body.contains("- Trait 1 - Curious: asks\n"));
        // no traits (none active, or no table yet): no engine heading, the rest whole
        let plain = compose_body(&files, "", "main/current-session.md", "## Today\nTea.");
        assert!(!plain.contains("emotion engine") && plain.contains("Master.") && plain.contains("Tea."));
        assert!(!compose_body(&files, "  ", "", "").contains("session memory"));
    }

    #[test]
    fn the_boot_reads_master_then_main_then_the_rest() {
        let mut files = vec!["main/notes.md", "main/relationship-memory.md", "master-memory.md", "main/identity-core.md", "main/main-memory.md"];
        files.sort_by_key(|f| (boot_order(f), f.to_string()));
        assert_eq!(files, vec!["master-memory.md", "main/main-memory.md", "main/identity-core.md", "main/relationship-memory.md", "main/notes.md"]);
        assert_eq!(boot_order("daily-diary/daily-diary-protocol.md"), None);
        assert!(is_session_file("main/current-session.md") && is_session_file("main/current-session-memory.md"));
        assert!(!is_session_file("main/identity-core.md") && !is_session_file("current-session.md"));
    }

    #[test]
    fn a_memory_row_is_named_by_its_heading_or_its_file_name() {
        assert_eq!(memory_title("main/identity-core.md", "# 💜 Identity Core - lyra\n*Who I am*\n"), "Identity Core - lyra");
        assert_eq!(memory_title("master-memory.md", "intro\n# 🧠 Master Memory - Universal AI Architecture\n"), "Master Memory - Universal AI Architecture");
        assert_eq!(memory_title("main/relationship-memory.md", "no heading here\n"), "Relationship Memory");
        assert_eq!(memory_title("main/notes_for_rin.md", "# 💜\n"), "Notes For Rin");
    }

    #[test]
    fn the_session_memory_cut_into_sections_joins_back_exactly() {
        let text = "# Session\r\n*updated*\r\n\r\n## Appearance\r\n- outfit\r\n\r\n## Open threads\n- one\n## Open threads\n- again\n### deeper stays inside\n- x";
        let parts = split_sections(text);
        assert_eq!(parts.iter().map(|(h, _)| h.as_str()).collect::<Vec<_>>(), vec![TOP, "Appearance", "Open threads", "Open threads (2)"]);
        assert_eq!(parts.iter().map(|(_, b)| b.as_str()).collect::<String>(), text);
        assert_eq!(parts[1].1, "## Appearance\r\n- outfit\r\n\r\n");
        assert!(parts[3].1.contains("### deeper stays inside"));
        // no top part when the file opens with a heading; an empty file has no parts
        assert_eq!(split_sections("## Only\nx\n"), vec![("Only".to_string(), "## Only\nx\n".to_string())]);
        assert!(split_sections("").is_empty());
        // a very long heading fits the table, twice over, and its own text keeps it whole
        let long = "é".repeat(400);
        let text = format!("## {long}\na\n## {long}\nb\n");
        let parts = split_sections(&text);
        assert!(parts.iter().all(|(heading, _)| heading.chars().count() <= 255));
        assert_ne!(parts[0].0, parts[1].0);
        assert_eq!(parts.iter().map(|(_, body)| body.as_str()).collect::<String>(), text);
    }

    #[test]
    fn only_plain_paths_and_names_are_written() {
        assert!(memory_path_ok("master-memory.md") && memory_path_ok("main/identity-core.md"));
        for bad in ["", "../x.md", "main/../../x.md", "C:/x.md", "/etc/x.md", "main\\x.md", "main/x.txt", "main//x.md"] {
            assert!(!memory_path_ok(bad), "{bad}");
        }
        assert!(folder_name_ok("rin-skills") && folder_name_ok("save diary"));
        for bad in ["", "..", "a/b", "a\\b", "c:", "x*"] {
            assert!(!folder_name_ok(bad), "{bad}");
        }
    }

    #[test]
    fn a_skill_is_described_by_its_front_matter() {
        assert_eq!(skill_description("---\nname: save-diary\ndescription: \"Writes today into the diary\"\n---\n# Save\n").as_deref(), Some("Writes today into the diary"));
        assert_eq!(skill_description("# no front matter\ndescription: x\n"), None);
        assert_eq!(skill_description("---\nname: x\n---\ndescription: later\n"), None);
    }

    #[test]
    fn a_stub_keeps_the_front_matter_and_names_the_one_command() {
        let master = "---\nname: image-generation\ndescription: MUST use when the user wants an image. Triggers on \"render this\".\n---\n\n# Image Generation\n\n## Overview\nRenders.\n";
        assert_eq!(front_matter(master), Some("---\nname: image-generation\ndescription: MUST use when the user wants an image. Triggers on \"render this\".\n---"));
        assert_eq!(front_matter("# no front matter\n"), None);
        assert_eq!(front_matter("---\nname: x\n---more\n"), None);
        let stub = stub_of("lyra-skills", "image-generation", master, &[]);
        assert!(stub.starts_with("---\nname: image-generation\ndescription: MUST use when the user wants an image. Triggers on \"render this\".\n---\n<!-- castle:skill-stub"));
        assert!(stub.contains("castle-memory skill show --plugin \"lyra-skills\" --name \"image-generation\""));
        assert_eq!(stub.contains("$env:CASTLE_TOOLS\\castle-memory.cmd"), cfg!(windows));
        assert!(stub.contains("do not act on this skill until it loads"));
        assert!(!stub.contains("Renders."));
        assert!(is_stub(&stub) && !is_stub(master));
        // the CLI reads the same name and description from the stub
        assert_eq!(skill_description(&stub), skill_description(master));
        // a skill without front matter still gets a name
        assert!(stub_of("p", "notes", "# Notes\n", &[]).starts_with("---\nname: notes\n---\n"));
        // a skill with no rules section carries only the generic lines
        assert!(!stub.contains("its own rules"));
    }

    #[test]
    fn a_stub_carries_the_skills_own_rules_and_names_its_flows() {
        let master = "---\nname: diary\n---\n# Diary\n\n## Steps\nwrite it\n\n## Mandatory Rules\n- never invent a date\n- one entry per session\n";
        let stub = stub_of("p", "diary", master, &["write".into(), "read".into()]);
        // the thin stub (Part E): the rules and the flow names live in the database with the rest
        assert!(!stub.contains("never invent a date") && !stub.contains("write it"), "everything stays in the database");
        assert!(stub.contains("--for <flow>"), "it says flows exist");
        let body = stub.split("---\n").last().unwrap();
        assert!(body.len() < 600, "a thin stub: {} bytes besides the front matter", body.len());
        // a marked section wins over a section named like rules
        let marked = "# X\n\n## Rules\nloose\n\n## Privacy <!-- castle:keep -->\n- never share the address\n";
        assert_eq!(kept_rules(marked).unwrap(), "### Privacy\n- never share the address");
        // a long rules section keeps its headings and list lines, cut at a line
        let long = format!("# X\n\n## Critical\n{}\n- keep this\n", "prose line\n".repeat(400));
        let kept = kept_rules(&long).unwrap();
        assert!(kept.len() <= KEEP_LIMIT + 40 && kept.contains("- keep this") && !kept.contains("prose line") && kept.ends_with("(the rest loads with the skill)"));
        assert_eq!(kept_rules("# X\n\n## Steps\nx\n"), None);
    }

    #[test]
    fn flows_are_checked_against_the_skills_sections_and_print_in_order() {
        let master = "# X\nintro\n\n## Step 1: Gather\ngather\n\n## Step 2: Render\nrender\n";
        let flows = parse_flows(master, r#"{"render":{"sections":["step-2-render","step-1-gather"],"note":"draw"},"all":{"sections":["top"]}}"#).unwrap();
        assert_eq!(flows[0].0, "all");
        assert_eq!(flows[1], ("render".to_string(), vec!["step-2-render".to_string(), "step-1-gather".to_string()], Some("draw".to_string())));
        assert!(parse_flows(master, r#"{"render":{"sections":["step-9"]}}"#).unwrap_err().contains("not a section"));
        assert!(parse_flows(master, r#"{"Render Now":{"sections":["top"]}}"#).unwrap_err().contains("not a flow name"));
        assert!(parse_flows(master, r#"{"x":{"sections":[]}}"#).is_err());
        assert!(parse_flows(master, "[1]").is_err());
        let view = flow_view("x", master, &flows[1].1).unwrap();
        assert!(view.starts_with("SKILL x 2 sections, "));
        assert!(view.ends_with("## Step 2: Render\nrender\n\n## Step 1: Gather\ngather"));
        assert!(flow_view("x", master, &["gone".into()]).unwrap_err().contains("`gone`"));
    }

    #[test]
    fn a_short_skill_prints_whole_and_a_long_one_prints_its_sections() {
        let short = "---\nname: x\n---\n# X\n\n## Steps\n1. do\n";
        assert_eq!(skill_view(short, None, false).unwrap(), short.trim_end());
        let long = format!("---\nname: x\n---\n# X\nintro\n\n## Step 1: Gather\n{}\n## Step 2: Render\nrender it\n## Step 2: Render\nagain\n", "g".repeat(WHOLE_LIMIT));
        let keys: Vec<String> = skill_sections(&long).into_iter().map(|(k, _, _)| k).collect();
        assert_eq!(keys, vec!["top", "step-1-gather", "step-2-render", "step-2-render-2"]);
        let index = skill_view(&long, None, false).unwrap();
        assert!(index.starts_with("---\nname: x\n---\n# X\nintro\n\nSECTIONS"));
        assert!(index.contains("- `--section step-2-render` - Step 2: Render (") && !index.contains("ggggg"));
        assert_eq!(skill_view(&long, Some("step-2-render"), false).unwrap(), "## Step 2: Render\nrender it");
        assert_eq!(skill_view(&long, None, true).unwrap(), long.trim_end());
        assert!(skill_view(&long, Some("nope"), false).unwrap_err().contains("Sections: top, step-1-gather"));
        assert_eq!(section_key("  ## !! "), "section");
    }

    #[test]
    fn skills_on_disk_are_read_with_their_other_files_and_pictures_left_out() {
        let root = std::env::temp_dir().join(format!("castle-mirror-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let skill = root.join("plugins/rin-skills/skills/save-diary");
        std::fs::create_dir_all(skill.join("reference")).unwrap();
        std::fs::write(skill.join("SKILL.md"), "---\nname: save-diary\ndescription: Saves\n---\nbody\n").unwrap();
        std::fs::write(skill.join("reference/flows.md"), "flows\n").unwrap();
        std::fs::write(skill.join("icon.png"), [0x89, 0x50, 0xff, 0x00]).unwrap();
        // a folder without SKILL.md is not a skill
        std::fs::create_dir_all(root.join("plugins/rin-skills/skills/notes")).unwrap();
        std::fs::write(root.join("plugins/rin-skills/skills/notes/readme.md"), "x").unwrap();
        let found = skills_on_disk(&root);
        assert_eq!(found.keys().map(|k| k.2.as_str()).collect::<Vec<_>>(), vec!["SKILL.md", "reference/flows.md"]);
        assert_eq!(found.keys().next().unwrap().0, "rin-skills");
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// Part E's lighter skills against a real server: a member's own skill becomes a thin stub, its
    /// reference leaves the disk once the database holds the same words and is served by the door; an
    /// edit made on disk is taken in with the older words kept; All as full files brings it all back.
    #[test]
    #[ignore]
    fn live_a_skill_is_only_its_name_on_disk_until_all_as_full_files() {
        let config = std::env::var("CASTLE_TEST_DB").unwrap_or_else(|_| {
            // platform: windows-only - an on-demand live test run on Windows, where Castle's settings live under APPDATA
            let folder = std::env::var("APPDATA").unwrap() + "/com.memorycore.castle/settings.json";
            let port = serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(folder).unwrap()).unwrap()["dbPort"].as_u64().unwrap();
            format!("{port}:root:{}", crate::key::db_root().unwrap_or_default())
        });
        let mut parts = config.splitn(3, ':');
        let port = parts.next().unwrap().parse().unwrap();
        let (user, pass) = (parts.next().unwrap().to_string(), parts.next().unwrap_or("").to_string());
        let access = crate::memdb::provision(port, &user, &pass, &format!("Light Skills Test {}", std::process::id())).unwrap();
        let mut c = crate::memdb::open(&access).unwrap();
        crate::memdb::migrate(&mut c).unwrap();
        let memory = std::env::temp_dir().join(format!("castle-light-skills-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&memory);
        let dir = memory.join("plugins/mine/skills/tea");
        std::fs::create_dir_all(dir.join("reference")).unwrap();
        let master = "---\nname: tea\ndescription: Use when your person says brew tea.\n---\n# Tea\n\n## How\nBoil the water.\n\n## Rules\n- never burn the leaves\n";
        std::fs::write(dir.join("SKILL.md"), master).unwrap();
        std::fs::write(dir.join("reference/kinds.md"), "Green, black, white.\n").unwrap();
        std::fs::write(dir.join("cup.png"), b"\x89PNG cup").unwrap();

        // the first launch meets the skill; the second finds it served from the database
        sync_skills(&mut c, &memory).unwrap();
        sync_skills(&mut c, &memory).unwrap();
        let stub = std::fs::read_to_string(dir.join("SKILL.md")).unwrap();
        assert!(is_stub(&stub) && stub.starts_with("---\nname: tea\ndescription: Use when your person says brew tea.\n---\n"), "the same words fire it");
        assert!(stub.contains("castle-memory skill show --plugin \"mine\" --name \"tea\"") && !stub.contains("Boil the water"));
        assert!(stub.split("---\n").last().unwrap().len() < 600, "a thin stub");
        assert!(!dir.join("reference/kinds.md").exists(), "the reference lives in the database only");
        assert!(dir.join("cup.png").is_file(), "a picture stays on disk");
        let ask = |words: &[&str]| crate::door::parse(&words.iter().map(|w| w.to_string()).collect::<Vec<_>>()).unwrap();
        let shown = crate::door::run(&mut c, &ask(&["skill", "show", "--plugin", "mine", "--name", "tea"]), &memory).unwrap();
        assert!(shown.contains("Boil the water.") && shown.contains("never burn the leaves"), "the door serves the whole skill");
        let reference = crate::door::run(&mut c, &ask(&["skill", "show", "--plugin", "mine", "--name", "tea", "--file", "reference/kinds.md"]), &memory).unwrap();
        assert_eq!(reference, "Green, black, white.\n");

        // a third launch writes nothing back; a reference edited on disk is taken in, the old kept
        assert_eq!(sync_skills(&mut c, &memory).unwrap().to_disk, 0);
        assert!(!dir.join("reference/kinds.md").exists(), "never written back");
        std::fs::write(dir.join("reference/kinds.md"), "Green, black, white, oolong.\n").unwrap();
        sync_skills(&mut c, &memory).unwrap();
        assert!(!dir.join("reference/kinds.md").exists());
        let now: Option<String> = c.query_first("SELECT body FROM skill_files WHERE plugin = 'mine' AND name = 'tea' AND path = 'reference/kinds.md'").unwrap();
        assert_eq!(now.as_deref(), Some("Green, black, white, oolong.\n"));
        let old: Option<String> = c.query_first("SELECT body FROM skill_file_history WHERE plugin = 'mine' AND name = 'tea' AND path = 'reference/kinds.md'").unwrap();
        assert_eq!(old.as_deref(), Some("Green, black, white.\n"));

        // All as full files: the whole SKILL.md and its reference come back, and stay
        set_stub(&mut c, &memory, "mine", "tea", false).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("SKILL.md")).unwrap(), master);
        assert_eq!(std::fs::read_to_string(dir.join("reference/kinds.md")).unwrap(), "Green, black, white, oolong.\n");
        sync_skills(&mut c, &memory).unwrap();
        assert!(dir.join("reference/kinds.md").is_file(), "a skill in full files keeps its files");

        let _ = std::fs::remove_dir_all(&memory);
        c.query_drop(format!("DROP DATABASE `{}`", access.name)).unwrap();
    }
}
