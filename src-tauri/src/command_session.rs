//! A conversation on a node, as the COMMAND room shows it. Its Log comes over the node's session
//! stream (a plain WebSocket at /hub, one JSON text frame per message: attach, input, resize; output,
//! exited, lagged). Its Chat comes from the node's copy of the session record, fetched from where
//! Castle last read and kept in a mirror file, so Castle's own record reader (transcript.rs) draws it
//! exactly as it draws a session on this computer.
//!
//! One link per open conversation: a thread owns the socket, sends what the page types, passes the
//! screen on as `command-output-<node>-<session>` events and keeps the recent screen for the Log to
//! draw again. The key never leaves Castle's side; it goes only to the node's own address.

use crate::answer::{self, Within};
use crate::nodes::{self, Node};
use crate::transcript::{claude, ChatEntry, Follower};
use base64::Engine;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::Write;
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};
use tauri::{AppHandle, Emitter, Manager, State};
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

/// The screen kept for the Log to draw again (the node keeps more; this is what the page replays).
const KEPT_TEXT: usize = 512 * 1024;
/// How long a read waits before the thread looks for something to send.
const READ_WAIT: Duration = Duration::from_millis(40);
/// A transcript read asks for at most this many rounds at once (the node answers 4 MB a round).
const TRANSCRIPT_ROUNDS: usize = 8;

// ---------- Pure parts ----------

/// The stream's address for a node's address: http -> ws, https -> wss.
pub fn hub_url(node_url: &str) -> Option<String> {
    if let Some(rest) = node_url.strip_prefix("https://") {
        Some(format!("wss://{rest}/hub"))
    } else {
        node_url.strip_prefix("http://").map(|rest| format!("ws://{rest}/hub"))
    }
}

/// The part of an event name for one conversation: Tauri event names allow letters, digits, '-',
/// '/', ':' and '_', so anything else is dropped (ids are hex and a UUID already).
pub fn event_key(node: &str, session: &str) -> String {
    format!("{node}-{session}").chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect()
}

/// A session id as the node writes them (a UUID): the only shape put into a path or a URL.
pub fn is_session_id(id: &str) -> bool {
    id.len() == 36 && id.chars().enumerate().all(|(i, c)| if [8, 13, 18, 23].contains(&i) { c == '-' } else { c.is_ascii_hexdigit() })
}

/// Terminal bytes into text, a few at a time: a character split across two chunks is carried to the
/// next one instead of being drawn as two broken halves.
#[derive(Default)]
pub struct Utf8Carry {
    held: Vec<u8>,
}

impl Utf8Carry {
    pub fn push(&mut self, bytes: &[u8]) -> String {
        self.held.extend_from_slice(bytes);
        let mut out = String::new();
        loop {
            match std::str::from_utf8(&self.held) {
                Ok(text) => {
                    out.push_str(text);
                    self.held.clear();
                    return out;
                }
                Err(e) => {
                    let good = e.valid_up_to();
                    out.push_str(std::str::from_utf8(&self.held[..good]).unwrap_or_default());
                    match e.error_len() {
                        // a broken byte: shown as the replacement mark, then go on
                        Some(bad) => {
                            out.push('\u{FFFD}');
                            self.held.drain(..good + bad);
                        }
                        // the start of a character whose rest has not come yet
                        None => {
                            self.held.drain(..good);
                            return out;
                        }
                    }
                }
            }
        }
    }
}

/// Text kept to at most `limit` bytes, the oldest dropped, cut on a character boundary.
pub fn keep_tail(text: &mut String, limit: usize) {
    if text.len() <= limit {
        return;
    }
    let mut cut = text.len() - limit;
    while !text.is_char_boundary(cut) {
        cut += 1;
    }
    text.drain(..cut);
}

/// What one frame from the node says.
#[derive(Debug, PartialEq)]
pub enum Said {
    Output(Vec<u8>),
    Exited(Option<i64>),
    Lagged,
    Refused(String),
    Other,
}

/// One text frame from the node, for the conversation `session` only.
pub fn read_frame(text: &str, session: &str) -> Said {
    let Ok(v) = serde_json::from_str::<Value>(text) else { return Said::Other };
    if let Some(error) = v.get("error").and_then(Value::as_str) {
        return Said::Refused(error.to_string());
    }
    if v.get("session").and_then(Value::as_str) != Some(session) {
        return Said::Other;
    }
    match v.get("event").and_then(Value::as_str) {
        Some("output") => v
            .get("base64")
            .and_then(Value::as_str)
            .and_then(|b| base64::engine::general_purpose::STANDARD.decode(b).ok())
            .map_or(Said::Other, Said::Output),
        Some("exited") => Said::Exited(v.get("exitCode").and_then(Value::as_i64)),
        Some("lagged") => Said::Lagged,
        _ => Said::Other,
    }
}

// ---------- The link ----------

/// The largest terminal Castle asks a node for (the node refuses larger: a huge grid would fill its memory).
/// How long Castle waits for a node to take the connection and answer the handshake.
const CONNECT_WAIT: Duration = Duration::from_secs(5);
const MAX_COLS: u16 = 1000;
const MAX_ROWS: u16 = 500;

struct Link {
    /// what the page types or resizes, for the socket's thread
    send: Sender<Value>,
    /// the recent screen, for the Log to draw again
    screen: Mutex<String>,
    /// events go to the page only once it has drawn the kept screen (no doubled text)
    armed: AtomicBool,
    /// the thread is still connected
    alive: AtomicBool,
    /// the page let it go: the thread closes the socket and ends (it holds the link itself, so the
    /// channel alone never tells it)
    stop: AtomicBool,
    problem: Mutex<Option<String>>,
}

#[derive(Default)]
pub struct CommandLinks(Mutex<HashMap<String, Arc<Link>>>);

fn set_read_timeout(stream: &MaybeTlsStream<TcpStream>) {
    let plain = match stream {
        MaybeTlsStream::Plain(s) => Some(s),
        MaybeTlsStream::Rustls(s) => Some(s.get_ref()),
        _ => None,
    };
    if let Some(s) = plain {
        let _ = s.set_read_timeout(Some(READ_WAIT));
    }
}

fn connect(node: &Node) -> Result<WebSocket<MaybeTlsStream<TcpStream>>, String> {
    use tungstenite::client::IntoClientRequest;
    let url = hub_url(&node.url).ok_or("A node's address starts with http:// or https://.")?;
    let mut request = url.into_client_request().map_err(|_| "The node's address could not be used.".to_string())?;
    let key = nodes::key_of(node)?;
    request.headers_mut().insert("Authorization", format!("Bearer {key}").parse().map_err(|_| "The node's key could not be sent.".to_string())?);
    // a node that is off must not hold the call for the system's long TCP wait
    let uri = request.uri().clone();
    let host = uri.host().ok_or("The node's address could not be used.")?.trim_matches(|c| c == '[' || c == ']').to_string();
    let port = uri.port_u16().unwrap_or(if uri.scheme_str() == Some("wss") { 443 } else { 80 });
    let unreachable = || format!("The node did not answer at {}.", node.url);
    let address = std::net::ToSocketAddrs::to_socket_addrs(&(host.as_str(), port)).map_err(|_| unreachable())?.next().ok_or_else(unreachable)?;
    let stream = TcpStream::connect_timeout(&address, CONNECT_WAIT).map_err(|_| unreachable())?;
    let _ = stream.set_read_timeout(Some(CONNECT_WAIT)); // the handshake too
    let (socket, _) = tungstenite::client_tls(request, stream).map_err(|e| match e {
        tungstenite::HandshakeError::Failure(tungstenite::Error::Http(answer)) => nodes::refusal_words(answer.status().as_u16(), &node.url),
        _ => format!("The node did not answer at {}.", node.url),
    })?;
    set_read_timeout(socket.get_ref());
    Ok(socket)
}

fn run(app: AppHandle, node: Node, session: String, link: Arc<Link>, outgoing: Receiver<Value>, mut socket: WebSocket<MaybeTlsStream<TcpStream>>) {
    let key = event_key(&node.id, &session);
    let output_event = format!("command-output-{key}");
    let exit_event = format!("command-exit-{key}");
    let mut carry = Utf8Carry::default();
    let mut next_id = 1u64;
    let attach = |socket: &mut WebSocket<MaybeTlsStream<TcpStream>>, from: u64, id: u64| socket.send(Message::text(json!({ "call": "attach", "id": id, "session": session, "fromOffset": from }).to_string()));
    let mut read_bytes: u64 = 0;
    if attach(&mut socket, 0, next_id).is_err() {
        link.alive.store(false, Ordering::SeqCst);
        return;
    }
    loop {
        if link.stop.load(Ordering::SeqCst) {
            let _ = socket.close(None);
            link.alive.store(false, Ordering::SeqCst);
            return;
        }
        // what the page sent
        loop {
            match outgoing.try_recv() {
                Ok(mut call) => {
                    next_id += 1;
                    call["id"] = json!(next_id);
                    if socket.send(Message::text(call.to_string())).is_err() {
                        break;
                    }
                }
                Err(mpsc::TryRecvError::Empty) => break,
                // the link was dropped: close and end
                Err(mpsc::TryRecvError::Disconnected) => {
                    let _ = socket.close(None);
                    link.alive.store(false, Ordering::SeqCst);
                    return;
                }
            }
        }
        match socket.read() {
            Ok(Message::Text(text)) => match read_frame(text.as_str(), &session) {
                Said::Output(bytes) => {
                    read_bytes += bytes.len() as u64;
                    let text = carry.push(&bytes);
                    if text.is_empty() {
                        continue;
                    }
                    // kept and judged under one lock with the snapshot, so no text is drawn twice
                    let emit = {
                        let mut screen = link.screen.lock().unwrap_or_else(|e| e.into_inner());
                        screen.push_str(&text);
                        keep_tail(&mut screen, KEPT_TEXT);
                        link.armed.load(Ordering::SeqCst)
                    };
                    if emit {
                        let _ = app.emit(&output_event, text);
                    }
                }
                Said::Exited(code) => {
                    let _ = app.emit(&exit_event, code);
                }
                Said::Lagged => {
                    next_id += 1;
                    let _ = attach(&mut socket, read_bytes, next_id);
                }
                Said::Refused(words) => {
                    *link.problem.lock().unwrap_or_else(|e| e.into_inner()) = Some(words);
                }
                Said::Other => {}
            },
            Ok(Message::Close(_)) => break,
            Ok(_) => {}
            Err(tungstenite::Error::Io(e)) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(_) => break,
        }
    }
    if link.problem.lock().unwrap_or_else(|e| e.into_inner()).is_none() {
        *link.problem.lock().unwrap_or_else(|e| e.into_inner()) = Some("The connection to the node closed.".into());
    }
    link.alive.store(false, Ordering::SeqCst);
}

/// The open link for a conversation, connecting when there is none (or the last one closed).
fn link_for(app: &AppHandle, links: &CommandLinks, node: &Node, session: &str) -> Result<Arc<Link>, String> {
    let key = event_key(&node.id, session);
    if let Some(link) = links.0.lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
        if link.alive.load(Ordering::SeqCst) {
            return Ok(link.clone());
        }
    }
    let socket = connect(node)?;
    let (send, outgoing) = mpsc::channel();
    let link = Arc::new(Link { send, screen: Mutex::new(String::new()), armed: AtomicBool::new(false), alive: AtomicBool::new(true), stop: AtomicBool::new(false), problem: Mutex::new(None) });
    let (app2, node2, session2, link2) = (app.clone(), node.clone(), session.to_string(), link.clone());
    std::thread::Builder::new()
        .name("castle-command-link".into())
        .spawn(move || run(app2, node2, session2, link2, outgoing, socket))
        .map_err(|_| "Castle could not start the link to the node.".to_string())?;
    links.0.lock().unwrap_or_else(|e| e.into_inner()).insert(key, link.clone());
    Ok(link)
}

fn checked(node_id: &str, session: &str) -> Result<Node, String> {
    if !is_session_id(session) {
        return Err("That is not a conversation on a node.".into());
    }
    nodes::find(node_id)
}

// ---------- The Chat's mirror of the record ----------

#[derive(Default)]
/// One reader per conversation shown in a Chat; None for a tool whose record Castle cannot read yet.
pub struct CommandChats(Mutex<HashMap<String, Option<Follower>>>);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeChatPoll {
    entries: Vec<ChatEntry>,
    reset: bool,
    status: &'static str,
}

fn mirror_path(node: &str, session: &str) -> Result<PathBuf, String> {
    let folder = crate::settings::disk_folder().ok_or("Castle's settings folder could not be named.")?;
    Ok(folder.join("command").join(node).join(format!("{session}.jsonl")))
}

/// Brings the mirror level with the node's record: only the bytes past what is already kept.
fn catch_up(node: &Node, session: &str, path: &PathBuf) -> Result<u64, String> {
    // one at a time: two polls that both read the mirror's length would both append the same bytes
    static CATCHING_UP: Mutex<()> = Mutex::new(());
    let _one = CATCHING_UP.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|_| "Castle could not keep the conversation's record.".to_string())?;
    }
    let mut have = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    for _ in 0..TRANSCRIPT_ROUNDS {
        let answer = nodes::request(node, reqwest::Method::GET, &format!("/sessions/{session}/transcript?offset={have}"), None)?;
        let total = answer.headers().get("X-Transcript-Size").and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u64>().ok());
        let bytes = answer.bytes_within(answer::LIST, nodes::ASK_TIMEOUT).map_err(|_| "The node's record could not be read.".to_string())?;
        if total.is_some_and(|t| t < have) {
            // the node's record is shorter than the mirror (a new record): start the mirror again
            std::fs::write(path, b"").map_err(|_| "Castle could not keep the conversation's record.".to_string())?;
            have = 0;
            continue;
        }
        if bytes.is_empty() {
            break;
        }
        let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path).map_err(|_| "Castle could not keep the conversation's record.".to_string())?;
        file.write_all(&bytes).map_err(|_| "Castle could not keep the conversation's record.".to_string())?;
        have += bytes.len() as u64;
        if total.is_none_or(|t| have >= t) {
            break;
        }
    }
    Ok(have)
}

// ---------- Commands ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeSessionState {
    running: bool,
    status: Value,
    /// the node's own reading of a question in the terminal, when it has one
    asking: Option<Value>,
    project: Option<String>,
    /// the tool the conversation runs (claude, codex, gemini, grok)
    cli: String,
}

fn state_of(node: &Node, session: &str) -> Result<NodeSessionState, String> {
    let view = nodes::ask(node, &format!("/sessions/{session}"))?;
    Ok(NodeSessionState {
        running: view.get("running").and_then(Value::as_bool).unwrap_or(false),
        status: json!({ "ready": true, "message": "", "fix": null }),
        asking: view.get("asking").cloned().filter(|v| !v.is_null()),
        project: view.get("project").and_then(Value::as_str).map(str::to_string),
        cli: view.get("cli").and_then(Value::as_str).unwrap_or("claude").to_string(),
    })
}

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(|_| "The work stopped unexpectedly.".to_string())?
}

/// The node and a live link to the conversation, found and connected off the async threads (reading the node
/// list and connecting may wait on the disk or the network).
async fn linked(app: &AppHandle, node: String, session: String) -> Result<(Node, Arc<Link>), String> {
    let app = app.clone();
    blocking(move || {
        let found = checked(&node, &session)?;
        let link = link_for(&app, &app.state::<CommandLinks>(), &found, &session)?;
        Ok((found, link))
    })
    .await
}

/// Starts a new conversation in one of the node's projects. -> the node's view of it
#[tauri::command]
pub async fn command_session_start(node: String, project: String, mode: Option<String>) -> Result<Value, String> {
    let mode = match mode.as_deref() {
        None | Some("") => None,
        Some(m @ ("manual" | "auto" | "bypass")) => Some(m.to_string()),
        Some(_) => return Err("The mode is manual, auto or bypass.".into()),
    };
    blocking(move || {
        let node = nodes::find(&node)?;
        let mut body = json!({ "project": project });
        if let Some(m) = mode {
            body["mode"] = m.into();
        }
        nodes::request(&node, reqwest::Method::POST, "/sessions", Some(body))?
            .json_within(answer::JSON, nodes::ASK_TIMEOUT)
            .map_err(|_| "The node answered with something Castle could not read.".to_string())
    })
    .await
}

/// Ends a conversation on the node.
#[tauri::command]
pub async fn command_session_stop(node: String, session: String) -> Result<(), String> {
    blocking(move || {
        let node = checked(&node, &session)?;
        nodes::request(&node, reqwest::Method::DELETE, &format!("/sessions/{session}"), None).map(|_| ())
    })
    .await
}

#[tauri::command]
pub async fn command_session_state(node: String, session: String) -> Result<NodeSessionState, String> {
    blocking(move || state_of(&checked(&node, &session)?, &session)).await
}

/// The screen so far, for the Log to draw; from now on the screen also comes as events.
#[tauri::command]
pub async fn command_session_snapshot(app: AppHandle, node: String, session: String) -> Result<String, String> {
    let (_, link) = linked(&app, node, session).await?;
    // the replay from the node's start of the session lands in a moment
    tokio_sleep(Duration::from_millis(400)).await;
    let screen = link.screen.lock().unwrap_or_else(|e| e.into_inner());
    link.armed.store(true, Ordering::SeqCst);
    Ok(screen.clone())
}

async fn tokio_sleep(wait: Duration) {
    let _ = tauri::async_runtime::spawn_blocking(move || std::thread::sleep(wait)).await;
}

/// Wakes an ended conversation again (the node resumes it under the same id).
#[tauri::command]
pub async fn command_session_wake(app: AppHandle, node: String, session: String, cols: u16, rows: u16) -> Result<NodeSessionState, String> {
    let (id, sid) = (node.clone(), session.clone());
    let found = blocking(move || checked(&id, &sid)).await?;
    let (n, s) = (found.clone(), session.clone());
    let state = blocking(move || {
        let project = state_of(&n, &s)?.project.ok_or("The node does not say which project this conversation is in.")?;
        nodes::request(&n, reqwest::Method::POST, "/sessions", Some(json!({ "project": project, "resume": s })))?;
        state_of(&n, &s)
    })
    .await?;
    let (_, link) = linked(&app, node, session.clone()).await?;
    link.armed.store(true, Ordering::SeqCst);
    let _ = link.send.send(json!({ "call": "resize", "session": session, "cols": cols.clamp(20, MAX_COLS), "rows": rows.clamp(5, MAX_ROWS) }));
    Ok(state)
}

/// Types into the conversation's terminal.
#[tauri::command]
pub async fn command_session_write(app: AppHandle, node: String, session: String, data: String) -> Result<(), String> {
    let (_, link) = linked(&app, node, session.clone()).await?;
    for piece in data.as_bytes().chunks(48 * 1024) {
        let base64 = base64::engine::general_purpose::STANDARD.encode(piece);
        link.send.send(json!({ "call": "input", "session": session, "base64": base64 })).map_err(|_| "The link to the node closed.".to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn command_session_resize(app: AppHandle, node: String, session: String, cols: u16, rows: u16) -> Result<(), String> {
    let (_, link) = linked(&app, node, session.clone()).await?;
    link.send.send(json!({ "call": "resize", "session": session, "cols": cols.clamp(1, MAX_COLS), "rows": rows.clamp(1, MAX_ROWS) })).map_err(|_| "The link to the node closed.".to_string())
}

/// Lets the conversation go: its link closes (the conversation itself goes on on the node).
#[tauri::command]
pub fn command_session_leave(links: State<'_, CommandLinks>, node: String, session: String) {
    if let Some(link) = links.0.lock().unwrap_or_else(|e| e.into_inner()).remove(&event_key(&node, &session)) {
        link.armed.store(false, Ordering::SeqCst);
        link.stop.store(true, Ordering::SeqCst);
    }
}

/// Chat: new entries from the node's record of the conversation, as chat_poll answers for this
/// computer's sessions. Pictures and files in it are the node's own and are not opened here.
#[tauri::command]
pub async fn command_chat_poll(chats: State<'_, CommandChats>, node: String, session: String) -> Result<NodeChatPoll, String> {
    let found = checked(&node, &session)?;
    let path = mirror_path(&found.id, &session)?;
    let (n, s, p) = (found.clone(), session.clone(), path.clone());
    let have = blocking(move || catch_up(&n, &s, &p)).await?;
    if have == 0 {
        return Ok(NodeChatPoll { entries: Vec::new(), reset: false, status: "waiting" });
    }
    let key = event_key(&found.id, &session);
    let known = chats.0.lock().unwrap_or_else(|e| e.into_inner()).contains_key(&key);
    let cli = if known {
        None
    } else {
        let (n, s) = (found.clone(), session.clone());
        Some(blocking(move || state_of(&n, &s)).await?.cli)
    };
    let mut followers = chats.0.lock().unwrap_or_else(|e| e.into_inner());
    let reset = !followers.contains_key(&key);
    // Files named in the record are on the node, so none here counts as the companion's.
    let since = SystemTime::now() + Duration::from_secs(3600);
    let follower = followers.entry(key).or_insert_with(|| reader_for(cli.as_deref().unwrap_or("claude"), path, since));
    let Some(follower) = follower.as_mut() else {
        return Ok(NodeChatPoll { entries: Vec::new(), reset, status: "unreadable" });
    };
    match follower.read_new() {
        Ok(mut entries) => {
            entries.retain(|e| !crate::providers::castle_wrote(e));
            if reset && entries.len() > crate::transcript::FIRST_READ_LIMIT {
                entries = entries.split_off(entries.len() - crate::transcript::FIRST_READ_LIMIT);
            }
            Ok(NodeChatPoll { entries, reset, status: "ok" })
        }
        Err(_) => Ok(NodeChatPoll { entries: Vec::new(), reset, status: "unreadable" }),
    }
}

/// The reader of a tool's record: Claude Code's and Codex's are Castle's own; Grok's and Antigravity's
/// are not built yet, so their Chat says it cannot read them and the Log is used.
fn reader_for(cli: &str, path: PathBuf, since: SystemTime) -> Option<Follower> {
    match cli {
        "claude" => Some(claude::follower(path, since)),
        "codex" => Some(crate::transcript::codex::follower(path, since)),
        _ => None,
    }
}

/// A Chat drawn again reads the record from the beginning.
#[tauri::command]
pub fn command_chat_rewind(chats: State<'_, CommandChats>, node: String, session: String) {
    chats.0.lock().unwrap_or_else(|e| e.into_inner()).remove(&event_key(&node, &session));
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "537ce535-3afa-4663-8482-40f8b423500e";

    #[test]
    fn the_chat_reads_claude_and_codex_records_and_says_so_for_the_others() {
        let at = SystemTime::now();
        assert!(reader_for("claude", PathBuf::from("a.jsonl"), at).is_some());
        assert!(reader_for("codex", PathBuf::from("a.jsonl"), at).is_some());
        assert!(reader_for("grok", PathBuf::from("a.jsonl"), at).is_none());
        assert!(reader_for("gemini", PathBuf::from("a.jsonl"), at).is_none());
    }

    #[test]
    fn the_stream_address_follows_the_node_address() {
        assert_eq!(hub_url("http://100.64.0.7:5187").unwrap(), "ws://100.64.0.7:5187/hub");
        assert_eq!(hub_url("https://node.example.com").unwrap(), "wss://node.example.com/hub");
        assert!(hub_url("ftp://x").is_none());
    }

    #[test]
    fn only_a_uuid_is_a_session_id() {
        assert!(is_session_id(ID));
        assert!(!is_session_id("../../etc/passwd-aaaaaaaaaaaaaaaaaaaaaaaaa"));
        assert!(!is_session_id("537ce535-3afa-4663-8482-40f8b423500"));
        assert!(!is_session_id("537ce535x3afa-4663-8482-40f8b423500e"));
    }

    #[test]
    fn event_names_keep_only_safe_characters() {
        assert_eq!(event_key("a1b2", ID), format!("a1b2-{ID}"));
        assert_eq!(event_key("a b/c", "x.y"), "abc-xy");
    }

    #[test]
    fn a_character_split_across_chunks_arrives_whole() {
        let mut carry = Utf8Carry::default();
        let word = "日本".as_bytes();
        assert_eq!(carry.push(&word[..2]), "");
        assert_eq!(carry.push(&word[2..4]), "日");
        assert_eq!(carry.push(&word[4..]), "本");
        assert_eq!(carry.push(b"ok\xffgo"), "ok\u{FFFD}go");
    }

    #[test]
    fn the_kept_screen_drops_the_oldest_on_a_character_boundary() {
        let mut text = "aé".repeat(10);
        keep_tail(&mut text, 7);
        assert!(text.len() <= 7 + 1 && text.is_char_boundary(0));
        assert!(text.ends_with('é'));
        let mut short = "abc".to_string();
        keep_tail(&mut short, 10);
        assert_eq!(short, "abc");
    }

    #[test]
    fn frames_are_read_for_this_conversation_only() {
        let out = format!(r#"{{"event":"output","session":"{ID}","generation":1,"offset":0,"base64":"aGk="}}"#);
        assert_eq!(read_frame(&out, ID), Said::Output(b"hi".to_vec()));
        assert_eq!(read_frame(&out, "other"), Said::Other);
        assert_eq!(read_frame(&format!(r#"{{"event":"exited","session":"{ID}","exitCode":0}}"#), ID), Said::Exited(Some(0)));
        assert_eq!(read_frame(&format!(r#"{{"event":"exited","session":"{ID}","exitCode":null}}"#), ID), Said::Exited(None));
        assert_eq!(read_frame(&format!(r#"{{"event":"lagged","session":"{ID}"}}"#), ID), Said::Lagged);
        assert_eq!(read_frame(r#"{"done":1,"error":"No session has that id."}"#, ID), Said::Refused("No session has that id.".into()));
        assert_eq!(read_frame(r#"{"done":1}"#, ID), Said::Other);
        assert_eq!(read_frame("not json", ID), Said::Other);
    }
}
