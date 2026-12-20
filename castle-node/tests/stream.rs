//! The session stream (contract 4) as a client sees it: a real socket to the real router, with a terminal
//! that is only pretended (the test says what it prints, and sees what was typed into it).

use std::io::Read;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use futures_util::{SinkExt, StreamExt};
use castle_node::config::NodeOptions;
use castle_node::pty::{Control, Killer, Launch, Locator, Spawned, Spawner};
use castle_node::sessions::{StreamItem, MAX_PENDING};
use castle_node::{http, App};
use serde_json::{json, Value};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message;

type Socket = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

/// One pretended start: what the test can make it print, and what reached it.
struct Start {
    output: Option<mpsc::Sender<Vec<u8>>>,
    exit: mpsc::Sender<Option<i64>>,
    typed: Arc<Mutex<Vec<u8>>>,
    sizes: Arc<Mutex<Vec<(u16, u16)>>>,
}

#[derive(Default)]
struct FakePty {
    starts: Mutex<Vec<Start>>,
}

impl FakePty {
    fn print(&self, start: usize, bytes: &[u8]) {
        self.starts.lock().unwrap()[start].output.as_ref().unwrap().send(bytes.to_vec()).unwrap();
    }
    /// The program ends: its terminal closes, then its exit code is known.
    fn exit(&self, start: usize, code: Option<i64>) {
        let mut starts = self.starts.lock().unwrap();
        starts[start].output = None;
        let _ = starts[start].exit.send(code);
    }
    fn typed(&self, start: usize) -> Vec<u8> {
        self.starts.lock().unwrap()[start].typed.lock().unwrap().clone()
    }
    fn sizes(&self, start: usize) -> Vec<(u16, u16)> {
        self.starts.lock().unwrap()[start].sizes.lock().unwrap().clone()
    }
}

struct Printed(mpsc::Receiver<Vec<u8>>, Vec<u8>);
impl Read for Printed {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if self.1.is_empty() {
            match self.0.recv() {
                Ok(more) => self.1 = more,
                Err(_) => return Ok(0),
            }
        }
        let n = buffer.len().min(self.1.len());
        buffer[..n].copy_from_slice(&self.1[..n]);
        self.1.drain(..n);
        Ok(n)
    }
}

struct FakeControl(Arc<Mutex<Vec<u8>>>, Arc<Mutex<Vec<(u16, u16)>>>);
impl Control for FakeControl {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(())
    }
    fn resize(&mut self, cols: u16, rows: u16) -> std::io::Result<()> {
        self.1.lock().unwrap().push((cols, rows));
        Ok(())
    }
}

struct FakeKiller(mpsc::Sender<Option<i64>>);
impl Killer for FakeKiller {
    fn kill(&mut self) {
        let _ = self.0.send(Some(1));
    }
}

impl Spawner for FakePty {
    fn spawn(&self, _: &Launch) -> Result<Spawned, String> {
        let (output, printed) = mpsc::channel();
        let (exit, exited) = mpsc::channel();
        let (typed, sizes) = (Arc::new(Mutex::new(Vec::new())), Arc::new(Mutex::new(Vec::new())));
        self.starts.lock().unwrap().push(Start { output: Some(output), exit: exit.clone(), typed: typed.clone(), sizes: sizes.clone() });
        Ok(Spawned {
            reader: Box::new(Printed(printed, Vec::new())),
            control: Box::new(FakeControl(typed, sizes)),
            killer: Box::new(FakeKiller(exit)),
            wait: Box::new(move || exited.recv().ok().flatten()),
        })
    }
}

struct Here;
impl Locator for Here {
    fn find(&self, _tool: castle_node::tool::Tool) -> Option<PathBuf> {
        Some(PathBuf::from("/pretend/claude"))
    }
}

struct Node {
    app: Arc<App>,
    pty: Arc<FakePty>,
    folder: PathBuf,
    key: String,
    address: std::net::SocketAddr,
}

impl Drop for Node {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// A node listening on a free loopback port, with one project and one rig.
async fn node(trust: Duration) -> Node {
    static N: AtomicU32 = AtomicU32::new(0);
    let folder = std::env::temp_dir().join(format!("castle-node-stream-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
    let options = NodeOptions { data_folder: folder.clone(), rig_trust: trust, ..NodeOptions::default() };
    let pty = Arc::new(FakePty::default());
    let app = App::open_with(options, pty.clone(), Arc::new(Here)).unwrap();
    let key = app.rigs.add("home-rig", false).unwrap();
    let work = folder.join("work");
    std::fs::create_dir_all(&work).unwrap();
    std::fs::write(app.options.projects_path(), json!([{ "name": "scratch", "folder": work.to_string_lossy() }]).to_string()).unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let router = http::router(app.clone());
    tokio::spawn(async move { axum::serve(listener, router).await });
    Node { app, pty, folder, key, address }
}

fn session(n: &Node) -> String {
    n.app.sessions.start("scratch", None, Some("home-rig")).unwrap().id
}

async fn connect(n: &Node) -> Socket {
    let mut request = format!("ws://{}/hub", n.address).into_client_request().unwrap();
    request.headers_mut().insert("authorization", format!("Bearer {}", n.key).parse().unwrap());
    tokio_tungstenite::connect_async(request).await.unwrap().0
}

async fn send(socket: &mut Socket, message: Value) {
    socket.send(Message::Text(message.to_string())).await.unwrap();
}

/// The next JSON message, or `Null` when the connection closed.
async fn next(socket: &mut Socket) -> Value {
    loop {
        match tokio::time::timeout(Duration::from_secs(5), socket.next()).await.expect("nothing came within 5 s") {
            Some(Ok(Message::Text(text))) => return serde_json::from_str(&text).unwrap(),
            Some(Ok(Message::Close(_))) | Some(Err(_)) | None => return Value::Null,
            Some(Ok(_)) => {}
        }
    }
}

/// Sends a call and returns its answer; the events that came before the answer are pushed to `events`.
async fn call(socket: &mut Socket, message: Value, events: &mut Vec<Value>) -> Value {
    let id = message["id"].clone();
    send(socket, message).await;
    loop {
        let m = next(socket).await;
        if m.get("done").is_some() || m.is_null() {
            assert!(m.is_null() || m["done"] == id);
            return m;
        }
        events.push(m);
    }
}

/// Reads output events until `want` bytes have come; returns (generation, first offset, the bytes).
async fn output(socket: &mut Socket, id: &str, want: usize) -> (u64, u64, Vec<u8>) {
    let mut all = Vec::new();
    let mut first = None;
    while all.len() < want {
        let m = next(socket).await;
        assert_eq!((m["event"].as_str(), m["session"].as_str()), (Some("output"), Some(id)), "{m}");
        let offset = m["offset"].as_u64().unwrap();
        let (generation, start) = *first.get_or_insert((m["generation"].as_u64().unwrap(), offset));
        assert_eq!(m["generation"].as_u64().unwrap(), generation);
        assert_eq!(offset, start + all.len() as u64, "no gap and no repeat");
        let piece = STANDARD.decode(m["base64"].as_str().unwrap()).unwrap();
        assert!(piece.len() <= 64 * 1024);
        all.extend(piece);
    }
    let (generation, start) = first.unwrap();
    (generation, start, all)
}

async fn until(what: &str, mut holds: impl FnMut() -> bool) {
    let end = std::time::Instant::now() + Duration::from_secs(5);
    while !holds() {
        assert!(std::time::Instant::now() < end, "never: {what}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test]
async fn the_stream_needs_the_key_and_takes_it_from_the_query_too() {
    let n = node(Duration::from_secs(30)).await;
    let refused = tokio_tungstenite::connect_async(format!("ws://{}/hub", n.address)).await.unwrap_err();
    assert!(refused.to_string().contains("401"), "{refused}");
    let wrong = tokio_tungstenite::connect_async(format!("ws://{}/hub?access_token=wrong", n.address)).await.unwrap_err();
    assert!(wrong.to_string().contains("401"), "{wrong}");

    let (mut socket, _) = tokio_tungstenite::connect_async(format!("ws://{}/hub?access_token={}", n.address, n.key)).await.unwrap();
    let answer = call(&mut socket, json!({ "call": "attach", "id": 1, "session": "00000000-0000-0000-0000-000000000000" }), &mut vec![]).await;
    assert_eq!(answer, json!({ "done": 1, "error": "There is no such session on this node." }));
}

#[tokio::test]
async fn attach_replays_what_is_kept_then_live_output_follows_and_typing_arrives() {
    let n = node(Duration::from_secs(30)).await;
    let id = session(&n);
    n.pty.print(0, b"first ");
    until("the first output is kept", || n.app.sessions.snapshot(&id).unwrap().bytes.len() == 6).await;

    let mut socket = connect(&n).await;
    let mut early = vec![];
    assert_eq!(call(&mut socket, json!({ "call": "attach", "id": 1, "session": id, "fromOffset": 0 }), &mut early).await, json!({ "done": 1 }));
    assert!(early.is_empty(), "nothing flows before attach returns");
    assert_eq!(output(&mut socket, &id, 6).await, (1, 0, b"first ".to_vec()));

    n.pty.print(0, b"second");
    assert_eq!(output(&mut socket, &id, 6).await, (1, 6, b"second".to_vec()));

    // Typing: the bytes arrive as they are. Empty input does nothing.
    assert_eq!(call(&mut socket, json!({ "call": "input", "id": 2, "session": id, "base64": STANDARD.encode("hello\r") }), &mut vec![]).await, json!({ "done": 2 }));
    assert_eq!(call(&mut socket, json!({ "call": "input", "id": 3, "session": id, "base64": "" }), &mut vec![]).await, json!({ "done": 3 }));
    assert_eq!(n.pty.typed(0), b"hello\r");

    assert_eq!(call(&mut socket, json!({ "call": "resize", "id": 4, "session": id, "cols": 100, "rows": 40 }), &mut vec![]).await, json!({ "done": 4 }));
    assert_eq!(n.pty.sizes(0), [(100, 40)]);

    // A second connection that already has the first 6 bytes asks only for the rest.
    let mut other = connect(&n).await;
    call(&mut other, json!({ "call": "attach", "id": 1, "session": id, "fromOffset": 6 }), &mut vec![]).await;
    assert_eq!(output(&mut other, &id, 6).await, (1, 6, b"second".to_vec()));
    // An offset outside what is kept gets everything kept.
    let mut third = connect(&n).await;
    call(&mut third, json!({ "call": "attach", "id": 1, "session": id, "fromOffset": 9999 }), &mut vec![]).await;
    assert_eq!(output(&mut third, &id, 12).await, (1, 0, b"first second".to_vec()));
}

#[tokio::test]
async fn the_exit_comes_after_the_output_and_a_resume_arrives_as_the_next_generation() {
    let n = node(Duration::from_secs(30)).await;
    let id = session(&n);
    let mut socket = connect(&n).await;
    call(&mut socket, json!({ "call": "attach", "id": 1, "session": id }), &mut vec![]).await;

    n.pty.print(0, b"last words");
    n.pty.exit(0, Some(7));
    assert_eq!(output(&mut socket, &id, 10).await.2, b"last words");
    assert_eq!(next(&mut socket).await, json!({ "event": "exited", "session": id, "exitCode": 7 }));

    // Typing and resizing an ended session are accepted and ignored.
    assert_eq!(call(&mut socket, json!({ "call": "input", "id": 2, "session": id, "base64": "eA==" }), &mut vec![]).await, json!({ "done": 2 }));
    assert_eq!(call(&mut socket, json!({ "call": "resize", "id": 3, "session": id, "cols": 80, "rows": 24 }), &mut vec![]).await, json!({ "done": 3 }));

    // An attach to an ended session: the replay, then Exited.
    let mut late = connect(&n).await;
    call(&mut late, json!({ "call": "attach", "id": 1, "session": id }), &mut vec![]).await;
    assert_eq!(output(&mut late, &id, 10).await, (1, 0, b"last words".to_vec()));
    assert_eq!(next(&mut late).await, json!({ "event": "exited", "session": id, "exitCode": 7 }));

    // The attachment stays after the exit: the resume's output arrives on it, as generation 2 from offset 0.
    until("the end is written", || n.app.sessions.list().unwrap()[0].ended_at_utc.is_some()).await;
    n.app.sessions.start("scratch", Some(&id), Some("home-rig")).unwrap();
    n.pty.print(1, b"back again");
    assert_eq!(output(&mut socket, &id, 10).await, (2, 0, b"back again".to_vec()));
}

#[tokio::test]
async fn a_long_replay_comes_in_pieces_of_at_most_64_kb() {
    let n = node(Duration::from_secs(30)).await;
    let id = session(&n);
    let long: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
    n.pty.print(0, &long);
    until("all of it is kept", || n.app.sessions.snapshot(&id).unwrap().bytes.len() == long.len()).await;
    let mut socket = connect(&n).await;
    call(&mut socket, json!({ "call": "attach", "id": 1, "session": id }), &mut vec![]).await;
    assert_eq!(output(&mut socket, &id, long.len()).await, (1, 0, long));
}

#[tokio::test]
async fn the_refusals_come_with_the_contracts_words() {
    let n = node(Duration::from_secs(30)).await;
    let id = session(&n);
    let unknown = "00000000-0000-0000-0000-000000000000";
    let mut socket = connect(&n).await;
    let big = STANDARD.encode(vec![0u8; 64 * 1024 + 1]);
    let fits = STANDARD.encode(vec![b'x'; 64 * 1024]);
    let cases = [
        (json!({ "call": "attach", "session": "NOT-AN-ID" }), "That is not a session id."),
        (json!({ "call": "input", "session": "short", "base64": "" }), "That is not a session id."),
        (json!({ "call": "attach", "session": unknown }), "There is no such session on this node."),
        (json!({ "call": "input", "session": unknown, "base64": "" }), "There is no such session on this node."),
        (json!({ "call": "resize", "session": unknown, "cols": 80, "rows": 24 }), "There is no such session on this node."),
        (json!({ "call": "input", "session": id }), "One input message may hold at most 64 KB."),
        (json!({ "call": "input", "session": id, "base64": big }), "One input message may hold at most 64 KB."),
        (json!({ "call": "input", "session": id, "base64": "not base64!" }), "That input is not base64."),
        (json!({ "call": "resize", "session": id, "cols": 0, "rows": 24 }), "That terminal size is not possible."),
        (json!({ "call": "resize", "session": id, "cols": 80, "rows": 65536 }), "That terminal size is not possible."),
        // a huge grid would fill the node's memory: the largest is 1000 x 500
        (json!({ "call": "resize", "session": id, "cols": 65535, "rows": 65535 }), "That terminal size is not possible."),
        (json!({ "call": "resize", "session": id, "cols": 1001, "rows": 24 }), "That terminal size is not possible."),
        (json!({ "call": "resize", "session": id, "cols": 80, "rows": 501 }), "That terminal size is not possible."),
        (json!({ "call": "dance", "session": id }), "That message is not a call this node knows."),
    ];
    for (i, (mut message, error)) in cases.into_iter().enumerate() {
        message["id"] = json!(i);
        assert_eq!(call(&mut socket, message.clone(), &mut vec![]).await, json!({ "done": i, "error": error }), "{message}");
    }
    send(&mut socket, json!("not a call")).await;
    assert_eq!(next(&mut socket).await, json!({ "done": null, "error": "That message is not a call this node knows." }));

    // Exactly 64 KB fits in one input.
    assert_eq!(call(&mut socket, json!({ "call": "input", "id": "full", "session": id, "base64": fits }), &mut vec![]).await, json!({ "done": "full" }));
    assert_eq!(n.pty.typed(0).len(), 64 * 1024);
}

#[tokio::test]
async fn a_revoked_rig_loses_its_open_connection_on_its_next_call() {
    let n = node(Duration::ZERO).await; // no trust period: every call checks the rig
    let id = session(&n);
    let mut socket = connect(&n).await;
    assert_eq!(call(&mut socket, json!({ "call": "attach", "id": 1, "session": id }), &mut vec![]).await, json!({ "done": 1 }));
    assert!(n.app.rigs.remove("home-rig").unwrap());
    let answer = call(&mut socket, json!({ "call": "input", "id": 2, "session": id, "base64": "eA==" }), &mut vec![]).await;
    assert_eq!(answer, json!({ "done": 2, "error": "This rig's key is no longer accepted by this node; the connection was closed." }));
    assert_eq!(n.pty.typed(0), b"", "the input was not typed");
    assert!(next(&mut socket).await.is_null(), "the connection is closed");
}

#[tokio::test]
async fn a_revoked_rig_that_only_watches_is_closed_by_the_clock() {
    let n = node(Duration::from_secs(1)).await;
    let id = session(&n);
    let mut socket = connect(&n).await;
    assert_eq!(call(&mut socket, json!({ "call": "attach", "id": 1, "session": id }), &mut vec![]).await, json!({ "done": 1 }));
    assert!(n.app.rigs.remove("home-rig").unwrap());
    // it sends nothing more; within a few seconds the node says so and closes
    let told = tokio::time::timeout(Duration::from_secs(6), async {
        loop {
            let frame = next(&mut socket).await;
            if frame.is_null() || frame.get("error").is_some() {
                break frame;
            }
        }
    })
    .await
    .expect("the node never closed the watcher");
    assert_eq!(told, json!({ "done": null, "error": "This rig's key is no longer accepted by this node; the connection was closed." }));
    assert!(next(&mut socket).await.is_null(), "the connection is closed");
}

#[tokio::test]
async fn a_watcher_that_falls_too_far_behind_is_dropped_and_told_so() {
    let n = node(Duration::from_secs(30)).await;
    let id = session(&n);
    // A watcher that never takes anything off its queue.
    let mut slow = n.app.sessions.attach(&id, 0).unwrap();
    let chunk = vec![b'.'; 256 * 1024];
    for _ in 0..(MAX_PENDING / chunk.len() + 2) {
        n.pty.print(0, &chunk);
    }
    let mut got = 0usize;
    let lagged = loop {
        match tokio::time::timeout(Duration::from_secs(10), slow.items.recv()).await.expect("no Lagged came") {
            Some(StreamItem::Output { bytes, .. }) => got += bytes.len(),
            Some(StreamItem::Lagged) => break true,
            other => panic!("{other:?}"),
        }
    };
    assert!(lagged && got <= MAX_PENDING);
    // Nothing more arrives for it: the sender is gone.
    assert!(tokio::time::timeout(Duration::from_secs(5), slow.items.recv()).await.unwrap().is_none());
    // The session itself is unharmed: a fresh attach gets what is kept.
    until("the rest is kept", || n.app.sessions.snapshot(&id).unwrap().bytes.len() == 512 * 1024).await;
    assert!(n.app.sessions.attach(&id, 0).is_some());
}
