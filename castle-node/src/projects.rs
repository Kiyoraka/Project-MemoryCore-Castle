//! `projects.json` in the data folder (contract 3): a list of `{ name, folder, cli?, arguments?, wake? }`.
//! `cli` names the tool a session runs (tool.rs); without it the node's default.
//! Read on every call, so an edit needs no restart. A missing file is an empty list.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectEntry {
    pub name: String,
    pub folder: String,
    /// The tool, as written (tool.rs reads it); None: the node's default.
    pub cli: Option<String>,
    pub arguments: Option<Vec<String>>,
    pub wake: Option<Vec<String>>,
}

const SLIPS: &str =
    " The usual slips: a comma missing between two entries, a comma after the last one, or a single backslash in a path (write two).";

/// The projects a session can start in. `Err` is the message for the owner: where the fault is, never the file's text.
pub fn read(path: &Path) -> Result<Vec<ProjectEntry>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(_) => return Err(fault(None)),
    };
    parse(&text)
}

pub fn parse(text: &str) -> Result<Vec<ProjectEntry>, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let value: Value = serde_json::from_str(text).map_err(|e| fault(Some((e.line(), e.column()))))?;
    let entries = match value {
        Value::Null => return Ok(Vec::new()),
        Value::Array(a) => a,
        _ => return Err(fault(None)), // valid JSON, but not a list: the parser knows no place for that
    };
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for entry in entries {
        let object = match entry {
            Value::Null => continue,
            Value::Object(o) => o,
            _ => return Err(fault(None)),
        };
        // Property names match without regard to case, as the contract's request bodies do (1.6).
        let field = |name: &str| object.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v);
        let name = text_of(field("name"))?;
        let folder = text_of(field("folder"))?;
        let cli = text_of(field("cli"))?.filter(|c| !c.trim().is_empty());
        let arguments = list_of(field("arguments"))?;
        let wake = list_of(field("wake"))?;
        let (Some(name), Some(folder)) = (name, folder) else { continue };
        if name.is_empty() || folder.is_empty() || !seen.insert(name.clone()) {
            continue; // no name, no folder, or a repeated name: dropped
        }
        out.push(ProjectEntry { name, folder, cli, arguments, wake });
    }
    Ok(out)
}

pub fn find(path: &Path, name: &str) -> Result<Option<ProjectEntry>, String> {
    Ok(read(path)?.into_iter().find(|p| p.name == name))
}

fn text_of(v: Option<&Value>) -> Result<Option<String>, String> {
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.clone())),
        Some(_) => Err(fault(None)),
    }
}

fn list_of(v: Option<&Value>) -> Result<Option<Vec<String>>, String> {
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(a)) => a
            .iter()
            .map(|x| x.as_str().map(str::to_string).ok_or_else(|| fault(None)))
            .collect::<Result<Vec<_>, _>>()
            .map(Some),
        Some(_) => Err(fault(None)),
    }
}

/// A change of the list refused, with the status it answers.
#[derive(Debug, PartialEq, Eq)]
pub struct Refused {
    pub status: u16,
    pub message: String,
}

fn refused(status: u16, message: impl Into<String>) -> Refused {
    Refused { status, message: message.into() }
}

/// A project's name: what a person reads in COMMAND. Pure.
pub fn clean_name(name: &str) -> Result<String, Refused> {
    let name = name.trim();
    let ok = !name.is_empty() && name.chars().count() <= 40 && name.chars().all(|c| c.is_alphanumeric() || " ._-".contains(c));
    if ok {
        Ok(name.to_string())
    } else {
        Err(refused(400, "A project's name is 1 to 40 letters, digits, spaces, dots, dashes or underscores."))
    }
}

/// The folder a project gets when none is named: `<home>/projects/<name>`, lower case with dashes. Pure.
pub fn default_folder(home: &Path, name: &str) -> PathBuf {
    let slug: String = name.to_lowercase().chars().map(|c| if c.is_alphanumeric() || c == '.' || c == '_' { c } else { '-' }).collect();
    home.join("projects").join(slug.trim_matches('-'))
}

/// Makes the folder when it is missing and proves the node may write in it.
fn ready_folder(folder: &Path) -> Result<(), Refused> {
    if !folder.is_absolute() {
        return Err(refused(400, "The folder must be a full path on this computer, such as /home/castle-node/projects/notes."));
    }
    std::fs::create_dir_all(folder).map_err(|_| refused(409, format!("The node may not make {} on this computer. Name a folder its user can write to.", folder.display())))?;
    let probe = folder.join(format!(".castle-node-probe-{}", std::process::id()));
    std::fs::write(&probe, b"").map_err(|_| refused(409, format!("The node may not write in {}. Name a folder its user can write to.", folder.display())))?;
    let _ = std::fs::remove_file(&probe);
    Ok(())
}

/// The file as a list of raw entries, so a change keeps every other entry exactly as it was written.
fn raw_list(path: &Path) -> Result<Vec<Value>, Refused> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(_) => return Err(refused(500, fault(None))),
    };
    parse(&text).map_err(|m| refused(409, m))?;
    match serde_json::from_str::<Value>(text.strip_prefix('\u{feff}').unwrap_or(&text)) {
        Ok(Value::Array(a)) => Ok(a),
        _ => Ok(Vec::new()),
    }
}

fn write_list(path: &Path, list: &[Value]) -> Result<(), Refused> {
    let text = serde_json::to_string_pretty(list).map_err(|_| refused(500, "The project list could not be written."))? + "\n";
    let temp = path.with_extension("json.new");
    std::fs::write(&temp, text).and_then(|_| std::fs::rename(&temp, path)).map_err(|_| refused(500, "The project list could not be written."))
}

fn name_of(entry: &Value) -> Option<&str> {
    entry.as_object()?.iter().find(|(k, _)| k.eq_ignore_ascii_case("name")).and_then(|(_, v)| v.as_str())
}

/// Adds a project: a name, a folder (made when missing; under `home` when none is named) and a tool.
/// One edit of projects.json at a time: each is read, change, write, and two at once would lose one.
static EDITING: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub fn add(path: &Path, name: &str, folder: Option<&str>, cli: Option<&str>, home: Option<&Path>) -> Result<ProjectEntry, Refused> {
    let _one = EDITING.lock().unwrap_or_else(|e| e.into_inner());
    let name = clean_name(name)?;
    let cli = match cli.map(str::trim).filter(|c| !c.is_empty()) {
        None => None,
        Some(c) => Some(
            crate::tool::Tool::from_name(c)
                .ok_or_else(|| refused(400, format!("The node does not know the tool `{c}`. Use claude, codex, agy or grok.")))?
                .id()
                .to_string(),
        ),
    };
    let mut list = raw_list(path)?;
    if let Some(there) = list.iter().filter_map(name_of).find(|n| n.eq_ignore_ascii_case(&name)) {
        return Err(refused(409, format!("This node has a project named {there} already.")));
    }
    let folder = match folder.map(str::trim).filter(|f| !f.is_empty()) {
        Some(f) => PathBuf::from(f),
        None => default_folder(home.ok_or_else(|| refused(409, "The node does not know its user's home folder. Name a folder."))?, &name),
    };
    ready_folder(&folder)?;
    let folder = folder.to_string_lossy().into_owned();
    let mut entry = serde_json::json!({ "name": name, "folder": folder });
    if let Some(c) = &cli {
        entry["cli"] = Value::String(c.clone());
    }
    list.push(entry);
    write_list(path, &list)?;
    Ok(ProjectEntry { name, folder, cli, arguments: None, wake: None })
}

/// Takes a project off the list. Its folder and files stay as they are.
pub fn remove(path: &Path, name: &str) -> Result<(), Refused> {
    let _one = EDITING.lock().unwrap_or_else(|e| e.into_inner());
    let mut list = raw_list(path)?;
    let before = list.len();
    list.retain(|e| name_of(e) != Some(name));
    if list.len() == before {
        return Err(refused(404, format!("This node has no project named {name}.")));
    }
    write_list(path, &list)
}

/// Line and column are counted from 1, as an editor shows them.
fn fault(place: Option<(usize, usize)>) -> String {
    let place = match place {
        Some((line, column)) => format!(" The fault is at line {line}, column {column}."),
        None => String::new(),
    };
    format!("projects.json could not be read: it is not valid JSON.{place}{SLIPS}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch() -> PathBuf {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let d = std::env::temp_dir().join(format!("castle-node-projects-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_project_is_added_with_its_folder_made_and_others_kept_as_written() {
        let d = scratch();
        let file = d.join("projects.json");
        std::fs::write(&file, r#"[{"name":"old","folder":"/x","arguments":["--model","opus"],"wake":["a.md"]}]"#).unwrap();
        let added = add(&file, " Notes app ", None, Some("agy"), Some(&d)).unwrap();
        assert_eq!(added.folder, d.join("projects").join("notes-app").to_string_lossy());
        assert_eq!(added.cli.as_deref(), Some("gemini"));
        assert!(d.join("projects").join("notes-app").is_dir());
        assert_eq!(std::fs::read_dir(d.join("projects").join("notes-app")).unwrap().count(), 0, "the probe is gone");
        let list = read(&file).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].arguments.as_deref(), Some(&["--model".to_string(), "opus".to_string()][..]), "the old entry is untouched");
        assert_eq!((list[1].name.as_str(), list[1].cli.as_deref()), ("Notes app", Some("gemini")));

        let again = add(&file, "notes APP", None, None, Some(&d)).unwrap_err();
        assert_eq!((again.status, again.message.as_str()), (409, "This node has a project named Notes app already."), "names are one per node, in any case");
        assert_eq!(add(&file, "x", None, Some("cursor"), Some(&d)).unwrap_err().status, 400);
        assert_eq!(add(&file, "a/b", None, None, Some(&d)).unwrap_err().status, 400);
        assert_eq!(add(&file, "rel", Some("work/rel"), None, Some(&d)).unwrap_err().status, 400, "a folder is a full path");
        let own = d.join("chosen");
        assert_eq!(add(&file, "chosen", Some(own.to_str().unwrap()), None, None).unwrap().folder, own.to_string_lossy());
        assert_eq!(add(&file, "nohome", None, None, None).unwrap_err().status, 409);

        remove(&file, "Notes app").unwrap();
        assert!(d.join("projects").join("notes-app").is_dir(), "removing a project never removes its folder");
        assert_eq!(read(&file).unwrap().iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["old", "chosen"]);
        assert_eq!(remove(&file, "Notes app").unwrap_err().status, 404);
        std::fs::write(&file, "[ broken").unwrap();
        assert_eq!(add(&file, "y", None, None, Some(&d)).unwrap_err().status, 409, "a broken file is never overwritten");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_missing_file_is_an_empty_list() {
        assert_eq!(read(Path::new("no-such-folder-here/projects.json")).unwrap(), vec![]);
    }

    #[test]
    fn entries_without_a_name_or_folder_and_repeated_names_are_dropped() {
        let list = parse(
            r#"[ {"name":"scratch","folder":"/home/node/scratch","arguments":["--model","opus"],"wake":["main/core.md"]},
                 {"name":"","folder":"/x"}, {"name":"nofolder"}, null,
                 {"name":"scratch","folder":"/other"}, {"Name":"Second","FOLDER":"/home/node/second"} ]"#,
        )
        .unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].folder, "/home/node/scratch");
        assert_eq!(list[0].arguments.as_deref(), Some(&["--model".to_string(), "opus".to_string()][..]));
        assert_eq!(list[0].wake.as_deref(), Some(&["main/core.md".to_string()][..]));
        assert_eq!((list[1].name.as_str(), list[1].folder.as_str()), ("Second", "/home/node/second"));
    }

    #[test]
    fn a_broken_file_says_where_and_never_quotes_the_file() {
        let text = "[\n  {\"name\":\"a\",\"folder\":\"D:\\secret\\path\"}\n  {\"name\":\"b\",\"folder\":\"/b\"}\n]";
        let message = parse(text).unwrap_err();
        assert!(message.starts_with("projects.json could not be read: it is not valid JSON. The fault is at line 2, column "), "{message}");
        assert!(message.ends_with("or a single backslash in a path (write two)."));
        assert!(!message.contains("secret"));
    }

    #[test]
    fn valid_json_of_the_wrong_shape_is_a_fault_without_a_place() {
        for text in [r#"{"name":"a"}"#, r#"[{"name":7,"folder":"/a"}]"#, r#"["a"]"#, r#"[{"name":"a","folder":"/a","wake":"x"}]"#] {
            let message = parse(text).unwrap_err();
            assert!(message.starts_with("projects.json could not be read: it is not valid JSON. The usual slips"), "{text}: {message}");
        }
    }

    #[test]
    fn a_byte_order_mark_and_a_null_document_are_fine() {
        assert_eq!(parse("\u{feff}[]").unwrap(), vec![]);
        assert_eq!(parse("null").unwrap(), vec![]);
    }
}
