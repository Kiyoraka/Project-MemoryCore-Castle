//! Her memory on a node: Castle sends the part that wakes at home (the memory files that wake, her
//! traits, the session sections that are awake) and brings home what she saved while there.
//!
//! Nothing at home is overwritten by a node: a file she saved there comes home as
//! `nodes/<node>/<its key>`, a session section as a section named "<heading> (from <node>)". So the
//! member reads what came back and decides what to keep where.

use crate::answer::{self, Within};
use crate::nodes::{self, Node};
use mysql::prelude::Queryable;
use serde::Serialize;
use serde_json::{json, Value};

/// The file her traits travel as (the node has no traits of its own).
pub const TRAITS_KEY: &str = "emotion/traits.md";
/// The file the member's decrees travel as. An ordinary "file", so an older node takes it too.
pub const DECREES_KEY: &str = "castle/decrees.md";
/// Outbox rows taken in one call (the node allows up to 500).
const TAKE: i64 = 200;

/// The export document the node imports (its contract 5): version 1, kind/key/title/content/position. Pure.
pub fn document(source: &str, files: &[(String, String)], traits: &str, decrees: &str, sections: &[(String, String)]) -> Value {
    let mut items = Vec::new();
    for (i, (path, body)) in files.iter().enumerate() {
        items.push(json!({ "kind": "file", "key": path, "title": path, "content": body, "position": i }));
    }
    if !traits.trim().is_empty() {
        items.push(json!({ "kind": "file", "key": TRAITS_KEY, "title": "Her traits", "content": traits, "position": files.len() }));
    }
    if !decrees.is_empty() {
        items.push(json!({ "kind": "file", "key": DECREES_KEY, "title": "Your decrees", "content": decrees, "position": items.len() }));
    }
    for (i, (heading, body)) in sections.iter().enumerate() {
        items.push(json!({ "kind": "session-section", "key": heading, "title": heading, "content": body, "position": i }));
    }
    json!({ "version": 1, "source": source, "items": items })
}

/// A node's name as one folder name. Pure.
pub fn folder_of(node_name: &str) -> String {
    let slug: String = node_name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let slug = slug.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    if slug.is_empty() {
        "node".into()
    } else {
        slug
    }
}

/// Where a note from the node lands at home: a memory path, or a session section's heading. Pure.
#[derive(Debug, PartialEq, Eq)]
pub enum Home {
    File(String),
    Section(String),
}

pub fn home_of(node_name: &str, kind: &str, key: &str) -> Option<Home> {
    let folder = folder_of(node_name);
    let clean: String = key.trim().trim_start_matches('/').replace('\\', "/");
    if kind == "session-section" {
        let heading = clean.trim();
        return (!heading.is_empty()).then(|| Home::Section(format!("{heading} (from {node_name})")));
    }
    // only home writes the decrees: an older node may still send a changed copy, and it is not kept
    if kind == "file" && clean.trim().trim_matches('/').eq_ignore_ascii_case(DECREES_KEY) {
        return None;
    }
    let mut path = if kind == "file" { format!("nodes/{folder}/{clean}") } else { format!("nodes/{folder}/{kind}/{clean}") };
    if !path.ends_with(".md") {
        path.push_str(".md");
    }
    crate::mirror::memory_path_ok(&path).then_some(Home::File(path))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Synced {
    pub sent_files: usize,
    pub sent_sections: usize,
    pub brought_home: usize,
    /// items in the outbox with a name that cannot be kept at home (a path that walks out of the memory, an
    /// empty heading): let go on the node and counted here, so the member hears of them
    pub not_kept: usize,
    /// items the node kept because their newer text had not come home yet
    pub kept_on_node: usize,
}

/// Files, traits, decrees, sections.
type Waking = (Vec<(String, String)>, String, String, Vec<(String, String)>);

/// What a node is given, read from the memory database: files that wake (not the session file), traits, decrees, and every
/// section not put to sleep. The member's limit on notes is for home; a node picks what wakes there itself (wake.rs).
fn waking(conn: &mut mysql::Conn) -> Result<Waking, String> {
    let files: Vec<(String, String)> = conn
        .query("SELECT path, body FROM memory_files WHERE boot_order IS NOT NULL ORDER BY boot_order, path")
        .map_err(|e| format!("Reading the memory did not work: {e}"))?;
    let files = files.into_iter().filter(|(p, _)| !crate::mirror::is_session_file(p)).collect();
    let traits = crate::traits::engine_for_wake(conn);
    // a read that fails stops the sync: sent without them, the node would let its decrees go
    let decrees = crate::decrees::node_text(&crate::decrees::list(conn, Some("active"))?);
    let sections = crate::memory_weight::sections(conn)?.into_iter().filter(|s| !s.sleeps).map(|s| (s.heading, s.body)).collect();
    Ok((files, traits, decrees, sections))
}

/// Brings home everything in the node's outbox, then says so to the node.
fn bring_home(conn: &mut mysql::Conn, node: &Node) -> Result<(usize, usize), String> {
    let (mut count, mut not_kept) = (0, 0);
    let mut after = 0i64;
    loop {
        let rows = nodes::ask(node, &format!("/memory/outbox?after={after}&take={TAKE}"))?;
        let rows = rows.as_array().cloned().unwrap_or_default();
        if rows.is_empty() {
            break;
        }
        for row in &rows {
            let seq = row.get("seq").and_then(Value::as_i64).unwrap_or(after);
            let kind = row.get("kind").and_then(Value::as_str).unwrap_or("");
            let key = row.get("key").and_then(Value::as_str).unwrap_or("");
            let content = row.get("content").and_then(Value::as_str).unwrap_or("");
            match home_of(&node.name, kind, key) {
                Some(Home::File(path)) => {
                    crate::mirror::save_memory(conn, &path, content)?;
                }
                Some(Home::Section(heading)) => {
                    crate::mirror::set_section(conn, &heading, content)?;
                }
                None => {
                    not_kept += 1;
                    after = after.max(seq);
                    continue;
                }
            }
            count += 1;
            after = after.max(seq);
        }
        nodes::request(node, reqwest::Method::POST, "/memory/outbox/ack", Some(json!({ "upTo": after })))?;
        if (rows.len() as i64) < TAKE {
            break;
        }
    }
    Ok((count, not_kept))
}

fn sync_blocking(folder: Option<String>, id: &str) -> Result<Synced, String> {
    let node = nodes::find(id)?;
    let folder = folder.map(std::path::PathBuf::from).filter(|f| f.is_dir()).ok_or("Choose your MemoryCore folder first.")?;
    let mut conn = crate::store::source(&folder).ok_or("Her memory lives in the memory database. Move it in first (Settings > Database).")?;
    crate::memdb::migrate(&mut conn)?;
    // home first, so nothing she saved there is lost when the new memory goes over
    let (brought_home, not_kept) = bring_home(&mut conn, &node)?;
    let (files, traits, decrees, sections) = waking(&mut conn)?;
    // the node's memory is replaced by what wakes here (a file put to sleep at home leaves the node too), so an
    // empty read never goes over it
    if files.is_empty() {
        return Err("No memory file wakes at home, so nothing was sent: the node keeps what it has.".into());
    }
    let source = std::env::var("COMPUTERNAME").or_else(|_| std::env::var("HOSTNAME")).unwrap_or_else(|_| "Castle".into());
    let doc = document(&source, &files, &traits, &decrees, &sections);
    let answer: Value = nodes::request(&node, reqwest::Method::PUT, "/memory/import?replaceAll=true", Some(doc))?
        .json_within(answer::LIST, nodes::ASK_TIMEOUT)
        .map_err(|_| "The node answered with something Castle could not read.".to_string())?;
    let kept = answer.get("keptLocal").and_then(Value::as_array).map(Vec::len).unwrap_or(0);
    Ok(Synced { sent_files: files.len() + usize::from(!traits.trim().is_empty()) + usize::from(!decrees.is_empty()), sent_sections: sections.len(), brought_home, not_kept, kept_on_node: kept })
}

/// Brings home what she saved on the node, then sends her waking memory there.
#[tauri::command]
pub async fn command_node_memory_sync(store: tauri::State<'_, crate::settings::SettingsStore>, id: String) -> Result<Synced, String> {
    let folder = store.get().memory_folder;
    tauri::async_runtime::spawn_blocking(move || sync_blocking(folder, &id)).await.map_err(|_| "The memory sync stopped unexpectedly.".to_string())?
}

/// What the node holds of her memory: { lastImportUtc, lastImportSource, counts, outboxPending }.
#[tauri::command]
pub async fn command_node_memory_status(id: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || nodes::ask(&nodes::find(&id)?, "/memory/status"))
        .await
        .map_err(|_| "The node could not be asked.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_document_carries_files_traits_and_sections_in_order() {
        let files = vec![("main/core.md".to_string(), "CORE".to_string()), ("main/rules.md".to_string(), "RULES".to_string())];
        let sections = vec![("Today".to_string(), "where we left off".to_string())];
        let doc = document("PC", &files, "- Trait 1", "", &sections);
        assert_eq!(doc["version"], 1);
        let items = doc["items"].as_array().unwrap();
        assert_eq!(items.len(), 4);
        assert_eq!((items[0]["kind"].as_str(), items[0]["key"].as_str(), items[0]["position"].as_i64()), (Some("file"), Some("main/core.md"), Some(0)));
        assert_eq!((items[2]["key"].as_str(), items[2]["content"].as_str()), (Some(TRAITS_KEY), Some("- Trait 1")));
        assert_eq!((items[3]["kind"].as_str(), items[3]["key"].as_str()), (Some("session-section"), Some("Today")));
        assert_eq!(document("PC", &[], "  ", "", &[])["items"].as_array().unwrap().len(), 0, "no traits, no traits file");
    }

    #[test]
    fn the_decrees_travel_as_one_file_and_never_come_home() {
        let doc = document("PC", &[("main/core.md".into(), "CORE".into())], "- Trait 1", "\n- Decree 1: Ask first.\n", &[]);
        let last = &doc["items"][2];
        assert_eq!((last["kind"].as_str(), last["key"].as_str(), last["content"].as_str()), (Some("file"), Some(DECREES_KEY), Some("\n- Decree 1: Ask first.\n")));
        assert_eq!(document("PC", &[], "", "", &[])["items"].as_array().unwrap().len(), 0, "no decree, no file");
        for key in [DECREES_KEY, "Castle\\Decrees.MD", "/castle/decrees.md "] {
            assert_eq!(home_of("Home server", "file", key), None, "{key}");
        }
        assert!(home_of("Home server", "file", "castle/notes.md").is_some());
    }

    #[test]
    fn what_comes_home_never_lands_on_a_home_file() {
        assert_eq!(home_of("Home server", "file", "main/core.md"), Some(Home::File("nodes/home-server/main/core.md".into())));
        assert_eq!(home_of("Home server", "file", "notes"), Some(Home::File("nodes/home-server/notes.md".into())));
        assert_eq!(home_of("Home server", "diary", "2026-12-17"), Some(Home::File("nodes/home-server/diary/2026-12-17.md".into())));
        assert_eq!(home_of("Home server", "session-section", "Evening"), Some(Home::Section("Evening (from Home server)".into())));
        assert_eq!(home_of("Home server", "file", "../../main/core.md"), None, "a key that walks out is dropped");
        assert_eq!(home_of("Home server", "session-section", "  "), None);
        assert_eq!(folder_of("  NUC castle-node! "), "nuc-castle-node");
        assert_eq!(folder_of("!!!"), "node");
    }
}
