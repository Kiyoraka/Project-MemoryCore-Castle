//! The session stream, over a plain WebSocket at `/hub`: plain JSON text frames; `STREAM.md` beside the source
//! describes the wire.
//!
//!   client: {"call":"attach","id":1,"session":"<id>","fromOffset":0}
//!           {"call":"input","id":2,"session":"<id>","base64":"..."}
//!           {"call":"resize","id":3,"session":"<id>","cols":120,"rows":30}
//!   node:   {"done":1}   or   {"done":1,"error":"..."}
//!           {"event":"output","session":"<id>","generation":1,"offset":0,"base64":"..."}
//!           {"event":"exited","session":"<id>","exitCode":0}
//!           {"event":"lagged","session":"<id>"}

use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Instant;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::http::{HeaderMap, Uri};
use axum::response::Response;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde_json::{json, Value};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use crate::auth;
use crate::sessions::{is_session_id, Attachment, StreamItem, NO_SUCH_SESSION};
use crate::App;

/// The largest message the node accepts from a client: one 64 KB input as base64, plus framing.
pub const MAX_MESSAGE: usize = 128 * 1024;
/// One output event carries at most this many raw bytes.
pub const MAX_OUTPUT_PIECE: usize = 64 * 1024;
pub const MAX_INPUT: usize = 64 * 1024;
const MAX_INPUT_BASE64: usize = 87384;

const NOT_AN_ID: &str = "That is not a session id.";
const INPUT_TOO_LARGE: &str = "One input message may hold at most 64 KB.";
const NOT_BASE64: &str = "That input is not base64.";
const BAD_SIZE: &str = "That terminal size is not possible.";
/// The largest terminal a client may ask for: the screen reader keeps a grid this size in memory.
pub const MAX_COLS: i64 = 1000;
pub const MAX_ROWS: i64 = 500;
const UNKNOWN_CALL: &str = "That message is not a call this node knows.";
pub const RIG_GONE: &str = "This rig's key is no longer accepted by this node; the connection was closed.";

pub async fn hub(State(app): State<Arc<App>>, headers: HeaderMap, uri: Uri, upgrade: WebSocketUpgrade) -> Response {
    // The gate has checked this key already; it is kept to check again on later calls (4.6).
    let key = auth::key_of(&headers, &uri);
    upgrade.max_message_size(MAX_MESSAGE).on_upgrade(move |socket| serve(socket, app, key))
}

struct Connection {
    app: Arc<App>,
    key: Option<String>,
    checked: Instant,
    /// Events on their way to the socket. Small, so a slow client holds its sessions' output back in the
    /// watcher's queue, where falling too far behind is noticed.
    out: mpsc::Sender<String>,
    /// Session id to its watcher and the task that forwards it.
    attached: HashMap<String, (u64, JoinHandle<()>)>,
}

async fn serve(mut socket: WebSocket, app: Arc<App>, key: Option<String>) {
    let (out, mut outgoing) = mpsc::channel::<String>(32);
    let mut connection = Connection { app, key, checked: Instant::now(), out, attached: HashMap::new() };
    // a client that only watches sends no calls, so the rig is also checked on a clock
    let mut recheck = tokio::time::interval(connection.app.options.rig_trust.max(std::time::Duration::from_secs(1)));
    recheck.tick().await;
    loop {
        tokio::select! {
            _ = recheck.tick() => {
                if !connection.still_holds() {
                    let _ = socket.send(Message::Text(json!({ "done": Value::Null, "error": RIG_GONE }).to_string())).await;
                    break;
                }
            }
            incoming = socket.recv() => match incoming {
                Some(Ok(Message::Text(text))) => {
                    let (answer, close) = connection.call(&text).await;
                    if socket.send(Message::Text(answer.to_string())).await.is_err() || close {
                        break;
                    }
                }
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                Some(Ok(_)) => {} // pings are answered by the socket itself
            },
            Some(event) = outgoing.recv() => {
                if socket.send(Message::Text(event)).await.is_err() {
                    break;
                }
            }
        }
    }
    connection.detach_all();
    let _ = socket.close().await;
}

impl Connection {
    /// Whether the rig's key is still accepted; a pass is trusted again for `rig_trust`.
    fn still_holds(&mut self) -> bool {
        let options = &self.app.options;
        let holds = self.key.as_deref().and_then(|k| self.app.rigs.find(k, &options.rig_key_hashes, options.config_rigs_approve)).is_some();
        if holds {
            self.checked = Instant::now();
        }
        holds
    }

    /// One call from the client. The answer, and whether the connection closes after it.
    async fn call(&mut self, text: &str) -> (Value, bool) {
        let message: Value = serde_json::from_str(text).unwrap_or(Value::Null);
        let id = message.get("id").cloned().unwrap_or(Value::Null);
        // A check that passed is trusted for a while; then the rig must still hold.
        if self.checked.elapsed() >= self.app.options.rig_trust && !self.still_holds() {
            return (json!({ "done": id, "error": RIG_GONE }), true);
        }
        match self.act(&message).await {
            Ok(()) => (json!({ "done": id }), false),
            Err(error) => (json!({ "done": id, "error": error }), false),
        }
    }

    async fn act(&mut self, message: &Value) -> Result<(), &'static str> {
        let call = message.get("call").and_then(Value::as_str).ok_or(UNKNOWN_CALL)?;
        if !matches!(call, "attach" | "input" | "resize") {
            return Err(UNKNOWN_CALL);
        }
        let session = message.get("session").and_then(Value::as_str).filter(|s| is_session_id(s)).ok_or(NOT_AN_ID)?.to_string();
        match call {
            "attach" => {
                let from = message.get("fromOffset").and_then(Value::as_i64).unwrap_or(0);
                let attachment = self.app.sessions.attach(&session, from).ok_or(NO_SUCH_SESSION)?;
                let watcher = attachment.watcher;
                let task = tokio::spawn(forward(session.clone(), attachment, self.out.clone()));
                // A second attach to the same session on this connection replaces the first.
                if let Some((old, old_task)) = self.attached.insert(session.clone(), (watcher, task)) {
                    old_task.abort();
                    self.app.sessions.detach(&session, old);
                }
                Ok(())
            }
            "input" => {
                if self.app.sessions.snapshot(&session).is_none() {
                    return Err(NO_SUCH_SESSION);
                }
                let text = message.get("base64").and_then(Value::as_str).filter(|t| t.len() <= MAX_INPUT_BASE64).ok_or(INPUT_TOO_LARGE)?;
                let bytes = STANDARD.decode(text).map_err(|_| NOT_BASE64)?;
                if bytes.len() > MAX_INPUT {
                    return Err(INPUT_TOO_LARGE);
                }
                // A write into a full terminal may block, so it runs off the async threads. Awaited, so inputs keep their order.
                let app = self.app.clone();
                tokio::task::spawn_blocking(move || app.sessions.input(&session, &bytes)).await.unwrap_or(Err("The terminal is busy. Send that again."))
            }
            _ => {
                if self.app.sessions.snapshot(&session).is_none() {
                    return Err(NO_SUCH_SESSION);
                }
                let side = |name: &str, most: i64| message.get(name).and_then(Value::as_i64).filter(|n| (1..=most).contains(n)).map(|n| n as u16);
                let (cols, rows) = side("cols", MAX_COLS).zip(side("rows", MAX_ROWS)).ok_or(BAD_SIZE)?;
                self.app.sessions.resize(&session, cols, rows)
            }
        }
    }

    fn detach_all(&mut self) {
        for (session, (watcher, task)) in self.attached.drain() {
            task.abort();
            self.app.sessions.detach(&session, watcher);
        }
    }
}

/// One attachment's items to the socket, in order. Ends when the watcher lagged or the connection went away.
async fn forward(session: String, mut attachment: Attachment, out: mpsc::Sender<String>) {
    while let Some(item) = attachment.items.recv().await {
        match item {
            StreamItem::Output { generation, offset, bytes } => {
                attachment.pending.fetch_sub(bytes.len(), Ordering::SeqCst);
                let mut at = 0;
                for piece in bytes.chunks(MAX_OUTPUT_PIECE) {
                    let event = json!({ "event": "output", "session": session, "generation": generation, "offset": offset + at as u64, "base64": STANDARD.encode(piece) });
                    if out.send(event.to_string()).await.is_err() {
                        return;
                    }
                    at += piece.len();
                }
            }
            StreamItem::Exited { exit_code } => {
                if out.send(json!({ "event": "exited", "session": session, "exitCode": exit_code }).to_string()).await.is_err() {
                    return;
                }
            }
            StreamItem::Lagged => {
                let _ = out.send(json!({ "event": "lagged", "session": session }).to_string()).await;
                return;
            }
        }
    }
}
