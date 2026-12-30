//! The COMMAND room's nodes: other computers of the member's that run a node (a small server that
//! starts the companion's sessions there and answers over HTTP with a key). The list lives in
//! `nodes.json` in Castle's settings folder: a name and an address each. Each node's key is kept in
//! Windows Credential Manager (key.rs), never in the file, never returned to the page, and only ever
//! sent to that node's own address.
//!
//! The list's rules are pure and tested here; the commands at the bottom read and write the file and
//! ask a node for its status.

use crate::answer::{self, Within};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

pub const FILE_NAME: &str = "nodes.json";
/// More than anyone keeps; a guard against a runaway file, not a plan.
pub const MAX_NODES: usize = 32;
pub const MAX_NAME: usize = 40;
const MIN_KEY: usize = 16;
const MAX_KEY: usize = 512;
/// A node that does not answer in this long is shown as not answering.
pub const ASK_TIMEOUT: Duration = Duration::from_secs(6);

/// Only one change to the file at a time.
static WRITING: Mutex<()> = Mutex::new(());

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Node {
    pub id: String,
    pub name: String,
    pub url: String,
}

/// A node as the page sees it: never its key, only whether one is kept.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeView {
    pub id: String,
    pub name: String,
    pub url: String,
    pub has_key: bool,
}

#[derive(Serialize, Deserialize, Default)]
struct NodesFile {
    #[serde(default)]
    nodes: Vec<Node>,
}

// ---------- The rules (pure) ----------

/// A node's name as it is kept: trimmed, one space between words, 1 to 40 characters, no control
/// characters.
pub fn clean_name(name: &str) -> Result<String, String> {
    if name.chars().any(char::is_control) {
        return Err("A node's name cannot hold control characters.".into());
    }
    let words = name.split_whitespace().collect::<Vec<_>>().join(" ");
    match words.chars().count() {
        0 => Err("Give the node a name.".into()),
        n if n > MAX_NAME => Err(format!("A node's name is at most {MAX_NAME} characters.")),
        _ => Ok(words),
    }
}

/// A node's address as it is kept: `http://` or `https://`, a host, an optional port, nothing else
/// (no path, query, fragment or user name). The trailing slash is dropped.
pub fn clean_url(url: &str) -> Result<String, String> {
    let url = url.trim().trim_end_matches('/');
    let rest = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))
        .ok_or("A node's address starts with http:// or https://.")?;
    if rest.is_empty() {
        return Err("A node's address needs a host, such as http://100.64.0.1:5187.".into());
    }
    if rest.contains(['/', '?', '#', '@', ' ', '\\']) {
        return Err("A node's address is only the host and port, such as http://100.64.0.1:5187.".into());
    }
    // [v6 address] or name/v4, then an optional :port
    let (host, port) = if let Some(inner) = rest.strip_prefix('[') {
        let (address, after) = inner.split_once(']').ok_or("A node's address has an unclosed [.")?;
        (address, after.strip_prefix(':').map(Some).unwrap_or(if after.is_empty() { None } else { Some("x") }))
    } else {
        match rest.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (rest, None),
        }
    };
    if let Some(port) = port {
        if !port.chars().all(|c| c.is_ascii_digit()) || port.parse::<u16>().map_or(true, |p| p == 0) {
            return Err("A node's port is a number from 1 to 65535.".into());
        }
    }
    if host.is_empty() {
        return Err("A node's address needs a host, such as http://100.64.0.1:5187.".into());
    }
    Ok(url.to_string())
}

/// A key as the node gave it: trimmed, 16 to 512 visible ASCII characters.
pub fn clean_key(key: &str) -> Result<String, String> {
    let key = key.trim();
    if key.len() < MIN_KEY || key.len() > MAX_KEY || !key.chars().all(|c| c.is_ascii_graphic()) {
        return Err("That does not look like a node's key: paste the whole key the node gave, on one line.".into());
    }
    Ok(key.to_string())
}

/// A pairing code as typed: letter case, spaces and dashes do not matter; eight letters and digits.
pub fn clean_code(code: &str) -> Result<String, String> {
    let code: String = code.chars().filter(|c| !c.is_whitespace() && *c != '-').map(|c| c.to_ascii_uppercase()).collect();
    if code.len() != 8 || !code.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err("A pairing code has 8 letters and digits, such as K7MQ-42XZ. Make one on that computer with castle-node pair.".into());
    }
    Ok(code)
}

/// Words for a node's refusal of a pairing code. Pure.
pub fn pair_refusal(status: u16, said: &str, url: &str) -> String {
    let said = said.trim();
    match status {
        400 if said.starts_with("This node does not answer for that host name") => refusal_words(400, url),
        401 | 409 | 400 if !said.is_empty() && said.len() <= 200 && !said.starts_with('<') => said.to_string(),
        401 => "The node refused that code. Make a new one on that computer.".into(),
        404 | 405 => "That node is older and cannot pair with a code. Update it, or paste its key instead.".into(),
        _ => refusal_words(status, url),
    }
}

fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// The list with one node added, or why not.
pub fn with_added(list: &[Node], node: Node) -> Result<Vec<Node>, String> {
    if list.len() >= MAX_NODES {
        return Err(format!("Castle keeps at most {MAX_NODES} nodes."));
    }
    if list.iter().any(|n| same_name(&n.name, &node.name)) {
        return Err(format!("There is already a node called {}.", node.name));
    }
    if list.iter().any(|n| n.url == node.url) {
        return Err(format!("{} is already in the list.", node.url));
    }
    let mut next = list.to_vec();
    next.push(node);
    Ok(next)
}

/// The list with one node renamed, or why not.
pub fn with_renamed(list: &[Node], id: &str, name: String) -> Result<Vec<Node>, String> {
    if !list.iter().any(|n| n.id == id) {
        return Err("That node is no longer in the list.".into());
    }
    if list.iter().any(|n| n.id != id && same_name(&n.name, &name)) {
        return Err(format!("There is already a node called {name}."));
    }
    Ok(list.iter().cloned().map(|n| if n.id == id { Node { name: name.clone(), ..n } } else { n }).collect())
}

/// The list without one node.
pub fn without(list: &[Node], id: &str) -> Vec<Node> {
    list.iter().filter(|n| n.id != id).cloned().collect()
}

/// Reads the list; a missing or broken file is an empty list, and an entry that breaks the rules
/// (hand-edited) is left out rather than trusted.
pub fn parse(text: &str) -> Vec<Node> {
    let file: NodesFile = serde_json::from_str(text).unwrap_or_default();
    let mut kept: Vec<Node> = Vec::new();
    for node in file.nodes {
        let (Ok(name), Ok(url)) = (clean_name(&node.name), clean_url(&node.url)) else { continue };
        let ok_id = !node.id.is_empty() && node.id.len() <= 32 && node.id.chars().all(|c| c.is_ascii_alphanumeric());
        if ok_id && !kept.iter().any(|n| n.id == node.id) {
            if let Ok(next) = with_added(&kept, Node { id: node.id, name, url }) {
                kept = next;
            }
        }
    }
    kept
}

/// The text of the file for a list.
pub fn render(list: &[Node]) -> String {
    serde_json::to_string_pretty(&NodesFile { nodes: list.to_vec() }).unwrap_or_else(|_| "{\"nodes\":[]}".into())
}

/// A new id: 16 hex characters from the system's randomness.
pub fn new_id() -> String {
    let mut bytes = [0u8; 8];
    if getrandom::fill(&mut bytes).is_err() {
        // Not expected; the clock still gives an id that is unique enough for a short list.
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        bytes = (nanos as u64).to_le_bytes();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The words for a failed ask, without the key and without the node's own text when it is long.
pub fn refusal_words(status: u16, url: &str) -> String {
    match status {
        401 => "The node refused the key. Paste the key again, or make a new one on that computer.".into(),
        400 => format!("The node refused the address {url}: add this address to the node's allowed hosts."),
        403 => "The node does not allow that.".into(),
        404 => "The node does not have that.".into(),
        429 => "The node is busy: it runs as many conversations as it allows.".into(),
        _ => format!("The node answered with an error ({status})."),
    }
}

// ---------- The file ----------

fn file_path() -> Result<PathBuf, String> {
    crate::settings::disk_folder().map(|f| f.join(FILE_NAME)).ok_or_else(|| "Castle's settings folder could not be named.".into())
}

fn read_from(path: &Path) -> Vec<Node> {
    fs::read_to_string(path).map(|t| parse(&t)).unwrap_or_default()
}

fn write_to(path: &Path, list: &[Node]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let partial = path.with_extension("json.partial");
    fs::write(&partial, render(list))?;
    fs::rename(&partial, path)
}

pub fn list() -> Vec<Node> {
    file_path().map(|p| read_from(&p)).unwrap_or_default()
}

fn view(node: &Node) -> NodeView {
    NodeView { id: node.id.clone(), name: node.name.clone(), url: node.url.clone(), has_key: crate::key::node_key_load(&node.id).is_some() }
}

pub fn find(id: &str) -> Result<Node, String> {
    list().into_iter().find(|n| n.id == id).ok_or_else(|| "That node is no longer in the list.".into())
}

// ---------- Asking a node ----------

/// The node's key, or the words for none kept.
pub fn key_of(node: &Node) -> Result<String, String> {
    crate::key::node_key_load(&node.id).ok_or_else(|| "Castle keeps no key for this node: paste its key first.".to_string())
}

/// One request to a node with its key; a refusal becomes words (the node's own short text when it
/// gave one). The key goes only to the node's own address, and redirects are never followed.
pub fn request(node: &Node, method: reqwest::Method, path: &str, body: Option<serde_json::Value>) -> Result<reqwest::blocking::Response, String> {
    let key = key_of(node)?;
    let client = reqwest::blocking::Client::builder()
        .timeout(ASK_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| "Castle could not make a connection.".to_string())?;
    let mut call = client.request(method, format!("{}{path}", node.url)).bearer_auth(key);
    if let Some(body) = body {
        call = call.json(&body);
    }
    let answer = call.send().map_err(|_| format!("The node did not answer at {}.", node.url))?;
    let status = answer.status();
    if status.is_success() {
        return Ok(answer);
    }
    // The node's own refusal words are short plain text (its contract); anything else gets ours.
    let said = answer.text_within(answer::JSON, ASK_TIMEOUT).unwrap_or_default();
    let said = said.trim();
    if status.as_u16() != 401 && !said.is_empty() && said.len() <= 200 && !said.starts_with('<') && !said.starts_with('{') {
        return Err(said.to_string());
    }
    Err(refusal_words(status.as_u16(), &node.url))
}

/// GET a path on a node with its key, as JSON.
pub fn ask(node: &Node, path: &str) -> Result<serde_json::Value, String> {
    request(node, reqwest::Method::GET, path, None)?.json_within(answer::LIST, ASK_TIMEOUT).map_err(|_| "The node answered with something Castle could not read.".to_string())
}

/// What a node says about itself: its status, conversations and projects; its machine's numbers and
/// hardware when it has them (an older node has no /vitals or /hardware, and that is not an error).
pub fn status_of(node: &Node) -> Result<serde_json::Value, String> {
    let status = ask(node, "/status")?;
    let sessions = ask(node, "/sessions")?;
    let projects = ask(node, "/projects").unwrap_or(serde_json::Value::Array(Vec::new()));
    let vitals = ask(node, "/vitals").ok();
    // what the machine is (read once by the node, so asking again is cheap); an older node has none
    let hardware = ask(node, "/hardware").ok();
    Ok(serde_json::json!({ "status": status, "sessions": sessions, "projects": projects, "vitals": vitals, "hardware": hardware }))
}

// ---------- Commands ----------

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(|_| "The work stopped unexpectedly.".to_string())?
}

#[tauri::command]
pub async fn command_nodes() -> Result<Vec<NodeView>, String> {
    blocking(|| Ok(list().iter().map(view).collect())).await
}

/// Adds a node to the list, its key into the Credential Manager. Also used by a setup over SSH.
pub fn add(name: &str, url: &str, key: &str) -> Result<NodeView, String> {
    let _one = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let path = file_path()?;
    let node = Node { id: new_id(), name: clean_name(name)?, url: clean_url(url)? };
    let key = clean_key(key)?;
    let next = with_added(&read_from(&path), node.clone())?;
    crate::key::node_key_save(&node.id, &key)?;
    if write_to(&path, &next).is_err() {
        let _ = crate::key::node_key_forget(&node.id);
        return Err("The node list could not be saved.".into());
    }
    Ok(view(&node))
}

#[tauri::command]
pub async fn command_node_add(name: String, url: String, key: String) -> Result<NodeView, String> {
    blocking(move || add(&name, &url, &key)).await
}

/// Pairs with a node by the code it showed: the node makes a rig for this Castle and answers its key, which
/// goes straight into the Credential Manager. The name and address are checked first, so a code is never
/// spent on a node Castle would then refuse to keep. -> the node, and whether this Castle is its approver
pub fn pair(name: &str, url: &str, code: &str) -> Result<(NodeView, bool), String> {
    let name = clean_name(name)?;
    let url = clean_url(url)?;
    let code = clean_code(code)?;
    with_added(&list(), Node { id: String::new(), name: name.clone(), url: url.clone() })?;
    let client = reqwest::blocking::Client::builder()
        .timeout(ASK_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| "Castle could not make a connection.".to_string())?;
    let rig = crate::node_setup::this_rig_name();
    let answer = client
        .post(format!("{url}/pair"))
        .json(&serde_json::json!({ "code": code, "name": rig }))
        .send()
        .map_err(|_| format!("The node did not answer at {url}."))?;
    let status = answer.status().as_u16();
    if status != 201 {
        return Err(pair_refusal(status, &answer.text_within(answer::JSON, ASK_TIMEOUT).unwrap_or_default(), &url));
    }
    let paired: serde_json::Value = answer.json_within(answer::JSON, ASK_TIMEOUT).map_err(|_| "The node answered with something Castle could not read.".to_string())?;
    let key = paired.get("key").and_then(|k| k.as_str()).ok_or("The node gave no key.")?;
    let approver = paired.get("approver").and_then(|a| a.as_bool()).unwrap_or(false);
    Ok((add(&name, &url, key)?, approver))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Paired {
    node: NodeView,
    approver: bool,
}

#[tauri::command]
pub async fn command_node_pair(name: String, url: String, code: String) -> Result<Paired, String> {
    blocking(move || pair(&name, &url, &code).map(|(node, approver)| Paired { node, approver })).await
}

#[tauri::command]
pub async fn command_node_rename(id: String, name: String) -> Result<(), String> {
    blocking(move || {
        let _one = WRITING.lock().unwrap_or_else(|e| e.into_inner());
        let path = file_path()?;
        let next = with_renamed(&read_from(&path), &id, clean_name(&name)?)?;
        write_to(&path, &next).map_err(|_| "The node list could not be saved.".to_string())
    })
    .await
}

#[tauri::command]
pub async fn command_node_set_key(id: String, key: String) -> Result<(), String> {
    blocking(move || {
        let node = find(&id)?;
        crate::key::node_key_save(&node.id, &clean_key(&key)?)
    })
    .await
}

/// Takes a node off the list and forgets its key.
pub fn remove(id: &str) -> Result<(), String> {
    let _one = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let path = file_path()?;
    let list = read_from(&path);
    write_to(&path, &without(&list, id)).map_err(|_| "The node list could not be saved.".to_string())?;
    crate::key::node_key_forget(id)
}

#[tauri::command]
pub async fn command_node_remove(id: String) -> Result<(), String> {
    blocking(move || remove(&id)).await
}

/// A project's name as one piece of a URL path. Pure.
pub fn path_piece(name: &str) -> String {
    name.bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

/// Adds a project on the node: a name, a folder there (made when missing; the node picks one when empty)
/// and a tool (claude, codex, agy, grok; empty: the node's default). -> the node's view of the project
#[tauri::command]
pub async fn command_node_project_add(id: String, name: String, folder: Option<String>, cli: Option<String>) -> Result<serde_json::Value, String> {
    blocking(move || {
        let node = find(&id)?;
        let mut body = serde_json::json!({ "name": name.trim() });
        if let Some(f) = folder.map(|f| f.trim().to_string()).filter(|f| !f.is_empty()) {
            body["folder"] = f.into();
        }
        if let Some(c) = cli.map(|c| c.trim().to_string()).filter(|c| !c.is_empty()) {
            body["cli"] = c.into();
        }
        request(&node, reqwest::Method::POST, "/projects", Some(body))?
            .json_within(answer::JSON, ASK_TIMEOUT)
            .map_err(|_| "The node answered with something Castle could not read.".to_string())
    })
    .await
}

/// Takes a project off the node's list; its folder and files stay there.
#[tauri::command]
pub async fn command_node_project_remove(id: String, name: String) -> Result<(), String> {
    blocking(move || {
        let node = find(&id)?;
        request(&node, reqwest::Method::DELETE, &format!("/projects/{}", path_piece(&name)), None).map(|_| ())
    })
    .await
}

#[tauri::command]
pub async fn command_node_status(id: String) -> Result<serde_json::Value, String> {
    blocking(move || status_of(&find(&id)?)).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_name_travels_as_one_path_piece() {
        assert_eq!(path_piece("Notes app"), "Notes%20app");
        assert_eq!(path_piece("a/b?c"), "a%2Fb%3Fc");
        assert_eq!(path_piece("web-1.x_y"), "web-1.x_y");
    }

    fn node(id: &str, name: &str, url: &str) -> Node {
        Node { id: id.into(), name: name.into(), url: url.into() }
    }

    #[test]
    fn names_are_tidied_and_bounded() {
        assert_eq!(clean_name("  the   home   server ").unwrap(), "the home server");
        assert!(clean_name("   ").is_err());
        assert!(clean_name(&"x".repeat(41)).is_err());
        assert_eq!(clean_name(&"x".repeat(40)).unwrap().len(), 40);
        assert!(clean_name("a\u{7}b").is_err());
    }

    #[test]
    fn a_pairing_code_is_eight_letters_however_it_is_typed() {
        assert_eq!(clean_code(" vqhh-cgz8 ").unwrap(), "VQHHCGZ8");
        assert_eq!(clean_code("VQHH CGZ8").unwrap(), "VQHHCGZ8");
        assert!(clean_code("VQHH-CGZ").is_err());
        assert!(clean_code("VQHH-CGZ8!").is_err());
        assert!(clean_code("").is_err());
    }

    #[test]
    fn a_refused_code_is_said_in_the_nodes_words_or_ours() {
        let url = "http://100.64.0.7:5188";
        assert_eq!(pair_refusal(401, "That code is not right, or it has ended.", url), "That code is not right, or it has ended.");
        assert!(pair_refusal(401, "", url).contains("refused that code"));
        assert!(pair_refusal(404, "", url).contains("older"));
        assert!(pair_refusal(400, "This node does not answer for that host name.", url).contains("allowed hosts"));
        assert!(pair_refusal(409, "There has been a rig of that name on this node already.", url).contains("rig of that name"));
    }

    #[test]
    fn addresses_are_only_scheme_host_and_port() {
        assert_eq!(clean_url(" http://100.64.0.7:5187/ ").unwrap(), "http://100.64.0.7:5187");
        assert_eq!(clean_url("https://node.example.com").unwrap(), "https://node.example.com");
        assert_eq!(clean_url("http://mei:5187").unwrap(), "http://mei:5187");
        assert_eq!(clean_url("http://[fd7a::1]:5187").unwrap(), "http://[fd7a::1]:5187");
        for bad in ["100.64.0.7:5187", "ftp://x", "http://", "http://x/path", "http://x?a=1", "http://u@x", "http://x:port", "http://x:0", "http://x:70000", "http://:5187"] {
            assert!(clean_url(bad).is_err(), "{bad} should be refused");
        }
    }

    #[test]
    fn keys_are_one_line_of_visible_characters() {
        assert_eq!(clean_key("  abcdefghijklmnop_-XYZ0123456789abcdefghij \r\n").unwrap(), "abcdefghijklmnop_-XYZ0123456789abcdefghij");
        assert!(clean_key("short").is_err());
        assert!(clean_key("abcdefgh ijklmnopqrstuvwxyz").is_err());
        assert!(clean_key(&"k".repeat(513)).is_err());
    }

    #[test]
    fn adding_refuses_a_second_name_or_address() {
        let one = vec![node("a1", "Home server", "http://100.64.0.7:5187")];
        assert!(with_added(&one, node("b2", "home server", "http://x:1")).unwrap_err().contains("already a node called"));
        assert!(with_added(&one, node("b2", "Laptop", "http://100.64.0.7:5187")).unwrap_err().contains("already in the list"));
        assert_eq!(with_added(&one, node("b2", "Laptop", "http://100.64.0.8:5187")).unwrap().len(), 2);
        let full: Vec<Node> = (0..MAX_NODES).map(|i| node(&format!("n{i}"), &format!("n{i}"), &format!("http://h:{}", i + 1))).collect();
        assert!(with_added(&full, node("z", "z", "http://z:1")).is_err());
    }

    #[test]
    fn renaming_keeps_names_apart() {
        let two = vec![node("a1", "Home server", "http://a:1"), node("b2", "Laptop", "http://b:1")];
        assert!(with_renamed(&two, "a1", "laptop".into()).is_err());
        assert_eq!(with_renamed(&two, "a1", "home server".into()).unwrap()[0].name, "home server");
        assert!(with_renamed(&two, "gone", "x".into()).is_err());
        assert_eq!(without(&two, "a1"), vec![node("b2", "Laptop", "http://b:1")]);
    }

    #[test]
    fn a_hand_edited_file_keeps_only_what_obeys_the_rules() {
        let text = r#"{"nodes":[
            {"id":"a1","name":"Home server","url":"http://a:1/"},
            {"id":"a1","name":"Copy","url":"http://c:1"},
            {"id":"b 2","name":"Bad id","url":"http://b:1"},
            {"id":"c3","name":"","url":"http://d:1"},
            {"id":"d4","name":"No scheme","url":"e:1"},
            {"id":"e5","name":"home server","url":"http://f:1"},
            {"id":"f6","name":"Laptop","url":"http://g:1"}
        ]}"#;
        assert_eq!(parse(text), vec![node("a1", "Home server", "http://a:1"), node("f6", "Laptop", "http://g:1")]);
        assert!(parse("not json").is_empty());
        assert_eq!(parse(&render(&parse(text))), parse(text));
    }

    #[test]
    fn ids_are_sixteen_hex_characters_and_differ() {
        let (a, b) = (new_id(), new_id());
        assert_eq!(a.len(), 16);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }

    #[test]
    fn refusals_never_carry_the_key() {
        assert!(refusal_words(401, "http://a:1").contains("refused the key"));
        assert!(refusal_words(400, "http://a:1").contains("allowed hosts"));
        assert!(refusal_words(500, "http://a:1").contains("500"));
    }

    #[test]
    fn the_file_is_written_whole_and_read_back() {
        let dir = std::env::temp_dir().join(format!("castle-nodes-test-{}", new_id()));
        let path = dir.join(FILE_NAME);
        let list = vec![node("a1", "Home server", "http://a:1")];
        write_to(&path, &list).unwrap();
        assert_eq!(read_from(&path), list);
        assert!(!path.with_extension("json.partial").exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
