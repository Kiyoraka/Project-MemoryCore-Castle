//! The contract's sessions (section 3) as a client sees them, through the real router, with a terminal
//! that is only pretended. The last test starts a real one.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use http_body_util::BodyExt;
use castle_node::config::NodeOptions;
use castle_node::pty::{Control, CursorAnswer, Killer, Launch, Locator, RealPty, Spawned, Spawner, CURSOR_ANSWER};
use castle_node::{http, App};
use serde_json::{json, Value};
use tower::ServiceExt;

/// A terminal that starts nothing. Each start is remembered; a test ends it with `exit`, or the node's stop does.
#[derive(Default)]
struct FakePty {
    launches: Mutex<Vec<Launch>>,
    exits: Mutex<Vec<mpsc::Sender<Option<i64>>>>,
    fail: AtomicBool,
}

impl FakePty {
    fn exit(&self, start: usize, code: Option<i64>) {
        let _ = self.exits.lock().unwrap()[start].send(code);
    }
    fn launch(&self, start: usize) -> Launch {
        self.launches.lock().unwrap()[start].clone()
    }
    fn starts(&self) -> usize {
        self.launches.lock().unwrap().len()
    }
}

struct FakeControl;
impl Control for FakeControl {
    fn write(&mut self, _: &[u8]) -> std::io::Result<()> {
        Ok(())
    }
    fn resize(&mut self, _: u16, _: u16) -> std::io::Result<()> {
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
    fn spawn(&self, launch: &Launch) -> Result<Spawned, String> {
        if self.fail.load(Ordering::SeqCst) {
            return Err("pretended failure".into());
        }
        let (tx, rx) = mpsc::channel();
        self.launches.lock().unwrap().push(launch.clone());
        self.exits.lock().unwrap().push(tx.clone());
        Ok(Spawned {
            reader: Box::new(std::io::Cursor::new(b"hello from the terminal".to_vec())),
            control: Box::new(FakeControl),
            killer: Box::new(FakeKiller(tx)),
            wait: Box::new(move || rx.recv().ok().flatten()),
        })
    }
}

struct FakeLocator(AtomicBool);
impl Locator for FakeLocator {
    fn find(&self, tool: castle_node::tool::Tool) -> Option<PathBuf> {
        self.0.load(Ordering::SeqCst).then(|| PathBuf::from(format!("/pretend/{}", tool.command())))
    }
}

struct Node {
    app: Arc<App>,
    pty: Arc<FakePty>,
    locator: Arc<FakeLocator>,
    folder: PathBuf,
    key: String,
}

impl Drop for Node {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

fn fresh_folder() -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    std::env::temp_dir().join(format!("castle-node-sessions-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)))
}

/// A node with one project, `scratch`, in a folder that exists.
fn node(cap: i64) -> Node {
    let folder = fresh_folder();
    let options = NodeOptions { data_folder: folder.clone(), max_sessions: cap, ..NodeOptions::default() };
    let pty = Arc::new(FakePty::default());
    let locator = Arc::new(FakeLocator(AtomicBool::new(true)));
    let app = App::open_with(options, pty.clone(), locator.clone()).unwrap();
    let key = app.rigs.add("home-rig", false).unwrap();
    let n = Node { app, pty, locator, folder, key };
    projects(&n, json!([{ "name": "scratch", "folder": work_folder(&n), "arguments": ["--model", "opus"] }]));
    n
}

fn work_folder(n: &Node) -> String {
    let work = n.folder.join("work");
    std::fs::create_dir_all(&work).unwrap();
    work.to_string_lossy().into_owned()
}

fn projects(n: &Node, list: Value) {
    std::fs::write(n.app.options.projects_path(), list.to_string()).unwrap();
}

struct Answer {
    status: StatusCode,
    location: Option<String>,
    content_type: Option<String>,
    body: String,
}

impl Answer {
    fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap()
    }
}

async fn call(n: &Node, method: Method, path: &str, body: Option<&str>) -> Answer {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header(header::HOST, "localhost")
        .header(header::AUTHORIZATION, format!("Bearer {}", n.key))
        .body(body.map(|b| Body::from(b.to_string())).unwrap_or_else(Body::empty))
        .unwrap();
    let response = http::router(n.app.clone()).oneshot(request).await.unwrap();
    let status = response.status();
    let text = |name| response.headers().get(name).map(|v: &header::HeaderValue| v.to_str().unwrap().to_string());
    let (location, content_type) = (text(header::LOCATION), text(header::CONTENT_TYPE));
    let body = String::from_utf8(response.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap();
    Answer { status, location, content_type, body }
}

async fn start(n: &Node, body: Value) -> Answer {
    call(n, Method::POST, "/sessions", Some(&body.to_string())).await
}

async fn listed(n: &Node, id: &str) -> Value {
    let list = call(n, Method::GET, "/sessions", None).await.json();
    list.as_array().unwrap().iter().find(|s| s["id"] == id).cloned().unwrap_or(Value::Null)
}

/// Waits until the session's end is in the list (the end is written on another thread).
async fn ended(n: &Node, id: &str) -> Value {
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        let s = listed(n, id).await;
        if s["running"] == false && !s["endedAtUtc"].is_null() {
            return s;
        }
        assert!(Instant::now() < until, "the session never ended: {s}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

fn refused(a: &Answer, status: StatusCode, message: &str) {
    assert_eq!((a.status, a.body.as_str()), (status, message));
    assert_eq!(a.content_type.as_deref(), Some("text/plain; charset=utf-8"));
}

#[tokio::test]
async fn a_start_runs_the_cli_in_the_projects_folder_and_is_listed() {
    let n = node(6);
    let a = start(&n, json!({ "project": "scratch" })).await;
    assert_eq!(a.status, StatusCode::CREATED);
    let v = a.json();
    let id = v["id"].as_str().unwrap().to_string();
    assert_eq!(id.len(), 36);
    assert_eq!(a.location.as_deref(), Some(format!("/sessions/{id}").as_str()));
    assert_eq!(v["project"], "scratch");
    assert!(v["startedAtUtc"].as_str().unwrap().ends_with("+00:00"));

    let launch = n.pty.launch(0);
    assert_eq!(launch.program, PathBuf::from("/pretend/claude"));
    assert_eq!(launch.arguments, ["--permission-mode", "auto", "--session-id", id.as_str(), "--model", "opus"]);
    assert_eq!(launch.folder, n.folder.join("work"));
    assert_eq!((launch.cols, launch.rows), (120, 30));

    let s = listed(&n, &id).await;
    assert_eq!(s["running"], true);
    assert!(s["endedAtUtc"].is_null() && s["exitCode"].is_null());
    assert_eq!(call(&n, Method::GET, "/status", None).await.json()["sessionsRunning"], 1);

    // The terminal's output is kept for the stream.
    let until = Instant::now() + Duration::from_secs(5);
    while n.app.sessions.snapshot(&id).unwrap().bytes.is_empty() && Instant::now() < until {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let kept = n.app.sessions.snapshot(&id).unwrap();
    assert_eq!((kept.generation, kept.offset, kept.bytes.as_slice()), (1, 0, &b"hello from the terminal"[..]));
}

#[tokio::test]
async fn a_session_that_ends_by_itself_keeps_its_exit_code() {
    let n = node(6);
    let id = start(&n, json!({ "project": "scratch" })).await.json()["id"].as_str().unwrap().to_string();
    n.pty.exit(0, Some(0));
    let s = ended(&n, &id).await;
    assert_eq!(s["exitCode"], 0);
    assert!(s["endedAtUtc"].as_str().unwrap().ends_with("+00:00"));
    assert_eq!(call(&n, Method::GET, "/status", None).await.json()["sessionsRunning"], 0);
}

#[tokio::test]
async fn a_stop_ends_the_terminal_and_keeps_the_row() {
    let n = node(6);
    let id = start(&n, json!({ "project": "scratch" })).await.json()["id"].as_str().unwrap().to_string();

    let a = call(&n, Method::DELETE, &format!("/sessions/{id}"), None).await;
    assert_eq!((a.status, a.body.as_str()), (StatusCode::NO_CONTENT, ""));
    let s = listed(&n, &id).await; // the stop waited for the end to be written
    assert_eq!(s["running"], false);
    assert!(!s["endedAtUtc"].is_null());

    // Already ended: the same answer.
    assert_eq!(call(&n, Method::DELETE, &format!("/sessions/{id}"), None).await.status, StatusCode::NO_CONTENT);
    refused(&call(&n, Method::DELETE, "/sessions/NOT-AN-ID", None).await, StatusCode::BAD_REQUEST, "That is not a session id.");
    refused(
        &call(&n, Method::DELETE, "/sessions/00000000-0000-0000-0000-000000000000", None).await,
        StatusCode::NOT_FOUND,
        "There is no such session on this node.",
    );
}

#[tokio::test]
async fn a_resume_starts_the_given_id_as_the_next_generation() {
    let n = node(6);
    let id = start(&n, json!({ "project": "scratch" })).await.json()["id"].as_str().unwrap().to_string();

    refused(
        &start(&n, json!({ "project": "scratch", "resume": id })).await,
        StatusCode::CONFLICT,
        "That session is running already. Attach to it instead of resuming it again.",
    );
    n.pty.exit(0, Some(3));
    assert_eq!(ended(&n, &id).await["exitCode"], 3);

    let a = start(&n, json!({ "Project": "scratch", "Resume": id })).await; // names without regard to case
    assert_eq!(a.status, StatusCode::CREATED);
    assert_eq!(a.json()["id"], id.as_str());
    assert_eq!(n.pty.launch(1).arguments, ["--permission-mode", "auto", "--resume", id.as_str(), "--model", "opus"]);
    assert_eq!(n.app.sessions.snapshot(&id).unwrap().generation, 2);
    let s = listed(&n, &id).await; // the row is overwritten: running again, end and exit code cleared
    assert_eq!(s["running"], true);
    assert!(s["endedAtUtc"].is_null() && s["exitCode"].is_null());
    assert_eq!(call(&n, Method::GET, "/sessions", None).await.json().as_array().unwrap().len(), 1);

    // An id the node has never seen is started too; it does not check.
    let unseen = "3f2b8c1e-0a4d-4e6f-9b7a-2c5d8e1f0a3b";
    assert_eq!(start(&n, json!({ "project": "scratch", "resume": unseen })).await.status, StatusCode::CREATED);
    assert_eq!(n.app.sessions.snapshot(unseen).unwrap().generation, 1);
}

#[tokio::test]
async fn the_refusals_come_with_the_contracts_words() {
    let n = node(6);
    for body in [None, Some("{}"), Some(r#"{"project":""}"#), Some("not json")] {
        refused(&call(&n, Method::POST, "/sessions", body).await, StatusCode::BAD_REQUEST, "Name a project.");
    }
    for bad in [json!("3F2B8C1E-0A4D-4E6F-9B7A-2C5D8E1F0A3B"), json!("short"), json!(7)] {
        refused(&start(&n, json!({ "project": "scratch", "resume": bad })).await, StatusCode::BAD_REQUEST, "That is not a session id.");
    }
    refused(&start(&n, json!({ "project": "Scratch" })).await, StatusCode::NOT_FOUND, "There is no project by that name on this node.");

    let work = work_folder(&n);
    projects(&n, json!([
        { "name": "picks", "folder": work, "arguments": ["--continue"] },
        { "name": "gone", "folder": n.folder.join("no-such-folder").to_string_lossy() },
        { "name": "relative", "folder": "work" },
        { "name": "scratch", "folder": work },
    ]));
    refused(
        &start(&n, json!({ "project": "picks" })).await,
        StatusCode::CONFLICT,
        "This project's arguments already pick a session (--resume, --continue, --session-id or --fork-session), so the node will not start it.",
    );
    for missing in ["gone", "relative"] {
        refused(&start(&n, json!({ "project": missing })).await, StatusCode::CONFLICT, "This project's folder does not exist on this node.");
    }

    n.locator.0.store(false, Ordering::SeqCst);
    refused(
        &start(&n, json!({ "project": "scratch" })).await,
        StatusCode::SERVICE_UNAVAILABLE,
        "claude was not found on this node's PATH. Install Claude Code on this computer, then try again.",
    );
    n.locator.0.store(true, Ordering::SeqCst);

    n.pty.fail.store(true, Ordering::SeqCst);
    refused(&start(&n, json!({ "project": "scratch" })).await, StatusCode::INTERNAL_SERVER_ERROR, "The terminal could not be started on this node.");
    n.pty.fail.store(false, Ordering::SeqCst);

    std::fs::write(n.app.options.projects_path(), "[\n  {\"name\":\"a\",\"folder\":\"/a\"},\n]").unwrap();
    let a = start(&n, json!({ "project": "scratch" })).await;
    assert_eq!(a.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(a.body.starts_with("projects.json could not be read"), "{}", a.body);

    // None of those started anything or left a row.
    assert_eq!(n.pty.starts(), 0);
    assert_eq!(call(&n, Method::GET, "/sessions", None).await.body, "[]");
}

#[tokio::test]
async fn the_cap_refuses_one_more_and_frees_when_a_session_ends() {
    let n = node(2);
    let first = start(&n, json!({ "project": "scratch" })).await.json()["id"].as_str().unwrap().to_string();
    assert_eq!(start(&n, json!({ "project": "scratch" })).await.status, StatusCode::CREATED);
    refused(
        &start(&n, json!({ "project": "scratch" })).await,
        StatusCode::TOO_MANY_REQUESTS,
        "2 sessions are running on this node, the most it allows (Node:MaxSessions). End one first.",
    );
    assert_eq!(call(&n, Method::DELETE, &format!("/sessions/{first}"), None).await.status, StatusCode::NO_CONTENT);
    assert_eq!(start(&n, json!({ "project": "scratch" })).await.status, StatusCode::CREATED);

    // Newest start first.
    let list = call(&n, Method::GET, "/sessions", None).await.json();
    let list = list.as_array().unwrap();
    assert_eq!(list.len(), 3);
    assert_eq!(list[2]["id"], first.as_str());
}

#[tokio::test]
async fn a_row_left_open_by_an_earlier_run_is_ended_when_the_node_starts() {
    let n = node(6);
    let id = start(&n, json!({ "project": "scratch" })).await.json()["id"].as_str().unwrap().to_string();

    // The node "starts again" on the same data folder; the first run never wrote an end.
    let options = NodeOptions { data_folder: n.folder.clone(), ..NodeOptions::default() };
    let again = Node { app: App::open_with(options, n.pty.clone(), n.locator.clone()).unwrap(), pty: n.pty.clone(), locator: n.locator.clone(), folder: fresh_folder(), key: n.key.clone() };
    let s = listed(&again, &id).await;
    assert_eq!(s["running"], false);
    assert!(!s["endedAtUtc"].is_null() && s["exitCode"].is_null());
    // No slot after a restart, but the row is known: a stop is still 204.
    assert_eq!(call(&again, Method::DELETE, &format!("/sessions/{id}"), None).await.status, StatusCode::NO_CONTENT);
}

/// A real terminal on this computer: a small program runs in it, its output is kept and its exit code is read.
#[test]
fn a_real_terminal_runs_a_program_and_reports_its_end() {
    let (program, arguments): (PathBuf, Vec<String>) = if cfg!(windows) {
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
        (PathBuf::from(root).join("System32").join("cmd.exe"), vec!["/c".into(), "echo real-terminal-here& exit 5".into()])
    } else {
        (PathBuf::from("/bin/sh"), vec!["-c".into(), "echo real-terminal-here; exit 5".into()])
    };
    let launch = Launch { program, arguments, folder: std::env::temp_dir(), env: vec![], cols: 120, rows: 30 };
    let spawned = RealPty.spawn(&launch).unwrap();
    let (tx, rx) = mpsc::channel();
    let mut reader = spawned.reader;
    let control = Arc::new(Mutex::new(Some(spawned.control)));
    std::thread::spawn({
        let control = control.clone();
        move || {
            let mut cursor = CursorAnswer::new();
            let mut all = Vec::new();
            let mut buffer = [0u8; 4096];
            while let Ok(n) = std::io::Read::read(&mut reader, &mut buffer) {
                if n == 0 {
                    break;
                }
                if cursor.asked(&buffer[..n]) {
                    if let Some(c) = control.lock().unwrap().as_mut() {
                        c.write(CURSOR_ANSWER).unwrap();
                    }
                }
                all.extend_from_slice(&buffer[..n]);
                let _ = tx.send(all.clone());
            }
        }
    });
    let code = (spawned.wait)();
    control.lock().unwrap().take();
    assert_eq!(code, Some(5));
    let until = Instant::now() + Duration::from_secs(10);
    let mut seen = Vec::new();
    while !String::from_utf8_lossy(&seen).contains("real-terminal-here") {
        assert!(Instant::now() < until, "the output never came: {:?}", String::from_utf8_lossy(&seen));
        if let Ok(more) = rx.recv_timeout(Duration::from_millis(200)) {
            seen = more;
        }
    }
}

// ---- Memory (contract 5) through the router, the wake text at a start, and the memory command ----

fn export(items: Value) -> String {
    json!({ "version": 1, "source": "home-rig", "items": items }).to_string()
}

fn memory_command(n: &Node, args: &[&str], input: &str) -> (i32, String) {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let mut output = Vec::new();
    let code = castle_node::memory_cli::run(&args, &n.app.options, &mut output, &mut input.as_bytes());
    (code, String::from_utf8(output).unwrap())
}

#[tokio::test]
async fn memory_is_imported_read_saved_and_brought_home() {
    let n = node(6);
    let status = call(&n, Method::GET, "/memory/status", None).await.json();
    assert!(status["lastImportUtc"].is_null() && status["lastImportSource"].is_null());
    assert_eq!((status["counts"].as_object().unwrap().len(), status["outboxPending"].as_i64()), (10, Some(0)));

    let a = call(&n, Method::PUT, "/memory/import", Some(&export(json!([
        { "kind": "file", "key": "main/core.md", "title": "Core", "content": "core text", "position": 0 },
        { "kind": "diary", "key": "2026-12-15", "content": "a page" },
    ])))).await;
    assert_eq!(a.status, StatusCode::OK);
    let v = a.json();
    assert_eq!((v["counts"]["file"].as_i64(), v["counts"]["diary"].as_i64(), v["verified"].as_bool()), (Some(1), Some(1), Some(true)));
    assert_eq!(v["hash"].as_str().unwrap().len(), 64);
    assert_eq!(v["keptLocal"], json!([]));
    assert!(!call(&n, Method::GET, "/status", None).await.json()["lastMemoryImportUtc"].is_null());

    // A session reads and saves with the memory command.
    assert_eq!(memory_command(&n, &["show", "--kind", "file", "--key", "main/core.md"], ""), (0, "core text".to_string()));
    assert_eq!(memory_command(&n, &["show", "--kind", "file", "--key", "nope"], ""), (1, "no item file/nope on this node\n".to_string()));
    assert_eq!(memory_command(&n, &["show", "--kind", "mood", "--key", "x"], "").0, 1);
    assert_eq!(memory_command(&n, &["show", "--kind", "file"], "").0, 2);
    assert_eq!(memory_command(&n, &["dance"], "").0, 2);
    let (code, said) = memory_command(&n, &["save", "--kind", "session-section", "--key", "away walk", "--title", "Walk", "--stdin"], "a note from the node");
    assert_eq!((code, said.as_str()), (0, "SAVED session-section/away walk (20 characters), waiting to go home\n"));
    let (_, listed) = memory_command(&n, &["list", "--kind", "session-section"], "");
    assert!(listed.starts_with("kind\tkey\ttitle\tsize\tupdated\nsession-section\taway walk\tWalk\t20\t") && listed.trim_end().ends_with(" UTC"), "{listed}");
    let (_, counted) = memory_command(&n, &["status"], "");
    assert!(counted.contains("file: 1\n") && counted.contains("session-section: 1\n") && counted.contains("outbox pending: 1\n"), "{counted}");
    let (_, boot) = memory_command(&n, &["boot", "--project", "scratch"], "");
    assert!(boot.starts_with("# Your memory on this node") && boot.contains("a note from the node") && !boot.contains("core text"), "{boot}");

    // Home takes the outbox, then acks it.
    let rows = call(&n, Method::GET, "/memory/outbox", None).await.json();
    assert_eq!(rows.as_array().unwrap().len(), 1);
    assert_eq!((rows[0]["seq"].as_i64(), rows[0]["kind"].as_str(), rows[0]["key"].as_str(), rows[0]["title"].as_str(), rows[0]["content"].as_str()),
        (Some(1), Some("session-section"), Some("away walk"), Some("Walk"), Some("a note from the node")));
    assert!(rows[0]["writtenAtUtc"].as_str().unwrap().ends_with("+00:00"));
    assert_eq!(call(&n, Method::GET, "/memory/outbox?after=1", None).await.body, "[]");
    for bad in ["take=0", "take=501", "take=x"] {
        let a = call(&n, Method::GET, &format!("/memory/outbox?{bad}"), None).await;
        assert_eq!((a.status, a.body.as_str()), (StatusCode::BAD_REQUEST, r#"{"error":"take must be 1 to 500."}"#));
    }
    for body in [None, Some("{}"), Some(r#"{"upTo":null}"#)] {
        let a = call(&n, Method::POST, "/memory/outbox/ack", body).await;
        assert_eq!((a.status, a.body.as_str()), (StatusCode::BAD_REQUEST, r#"{"error":"upTo is required."}"#));
    }
    let a = call(&n, Method::POST, "/memory/outbox/ack", Some(r#"{"upTo":1}"#)).await;
    assert_eq!((a.status, a.body.as_str()), (StatusCode::NO_CONTENT, ""));
    assert_eq!(call(&n, Method::GET, "/memory/outbox", None).await.body, "[]");
    assert_eq!(call(&n, Method::GET, "/memory/status", None).await.json()["outboxPending"], 0);

    // The refusals: a bad document, and the guard with its way through.
    let a = call(&n, Method::PUT, "/memory/import", Some("not json")).await;
    assert_eq!((a.status, a.body.as_str()), (StatusCode::BAD_REQUEST, r#"{"error":"The body is not a readable export document."}"#));
    let a = call(&n, Method::PUT, "/memory/import", Some(&export(json!([])))).await;
    assert_eq!(a.status, StatusCode::CONFLICT);
    assert_eq!(a.json()["error"], "This import would remove 3 of the 3 memory items on the node (more than half), so nothing was changed. If that is what you mean, send it again with ?replaceAll=true (sync push --replace-all).");
    assert_eq!(call(&n, Method::PUT, "/memory/import?replaceAll=TRUE", Some(&export(json!([])))).await.status, StatusCode::OK);
    assert_eq!(call(&n, Method::GET, "/memory/status", None).await.json()["counts"]["file"], 0);
}

#[tokio::test]
async fn a_session_wakes_with_a_small_text_only_when_there_is_memory() {
    let n = node(6);
    // An empty memory: no wake file, no argument.
    start(&n, json!({ "project": "scratch" })).await;
    assert!(!n.pty.launch(0).arguments.iter().any(|a| a == "--append-system-prompt-file"));

    let big = "B".repeat(100_000);
    call(&n, Method::PUT, "/memory/import", Some(&export(json!([
        { "kind": "file", "key": "main/core.md", "content": "CORE TEXT" },
        { "kind": "file", "key": "main/big.md", "content": big },
        { "kind": "session-section", "key": "latest", "content": "where we left off" },
    ])))).await;
    projects(&n, json!([
        { "name": "scratch", "folder": work_folder(&n) },
        { "name": "named", "folder": work_folder(&n), "wake": ["main/core.md"], "arguments": ["--model", "opus"] },
    ]));

    let id = start(&n, json!({ "project": "named" })).await.json()["id"].as_str().unwrap().to_string();
    let launch = n.pty.launch(1);
    let wake_file = n.folder.join("wake").join(format!("{id}.md"));
    assert_eq!(
        launch.arguments,
        ["--permission-mode", "auto", "--session-id", id.as_str(), "--append-system-prompt-file", wake_file.to_str().unwrap(), "--model", "opus"]
    );
    let text = std::fs::read_to_string(&wake_file).unwrap();
    assert!(text.contains("This session is for the project \"named\"."));
    assert!(text.contains("CORE TEXT") && text.contains("where we left off"));
    assert!(!text.contains("BBBB") && text.contains("- file/main/big.md (about 100000 characters)"));
    assert!(text.len() < 3_000, "only the important part wakes: {} bytes", text.len());

    // A project that names nothing (and a node with no wakeFiles) wakes every file that came from
    // home, as Castle sends only what wakes there.
    let other = start(&n, json!({ "project": "scratch" })).await.json()["id"].as_str().unwrap().to_string();
    let plain = std::fs::read_to_string(n.folder.join("wake").join(format!("{other}.md"))).unwrap();
    assert!(plain.contains("CORE TEXT") && plain.contains("where we left off"));

    // The wake file holds memory text, so it goes when its session ends.
    n.pty.exit(1, Some(0));
    ended(&n, &id).await;
    let until = Instant::now() + Duration::from_secs(5);
    while wake_file.exists() && Instant::now() < until {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(!wake_file.exists());
}

#[tokio::test]
async fn a_sessions_transcript_is_served_from_an_offset_only_for_this_nodes_sessions() {
    let n = node(6);
    let id = start(&n, json!({ "project": "scratch" })).await.json()["id"].as_str().unwrap().to_string();
    let path = format!("/sessions/{id}/transcript");

    // Started, but the CLI has written no record yet (the node's CLI folder here is the real one; this id is new).
    let a = call(&n, Method::GET, &path, None).await;
    assert_eq!((a.status, a.body.as_str(), a.content_type.as_deref()), (StatusCode::OK, "", Some("application/octet-stream")));

    refused(&call(&n, Method::GET, "/sessions/NOT-AN-ID/transcript", None).await, StatusCode::BAD_REQUEST, "That is not a session id.");
    refused(&call(&n, Method::GET, &format!("{path}?offset=-1"), None).await, StatusCode::BAD_REQUEST, "offset must be a whole number, 0 or more.");
    // A record that exists on this computer but belongs to no session of this node is not served.
    refused(
        &call(&n, Method::GET, "/sessions/00000000-0000-0000-0000-000000000000/transcript", None).await,
        StatusCode::NOT_FOUND,
        "There is no such session on this node.",
    );
}

#[tokio::test]
async fn each_project_runs_its_own_tool_in_its_own_words() {
    let n = node(6);
    let work = work_folder(&n);
    projects(&n, json!([
        { "name": "c", "folder": work, "cli": "codex", "arguments": ["--model", "x"] },
        { "name": "a", "folder": work, "cli": "agy" },
        { "name": "g", "folder": work, "cli": "Grok" },
        { "name": "w", "folder": work, "cli": "cursor" },
        { "name": "r", "folder": work, "cli": "codex", "arguments": ["resume", "x"] },
    ]));

    // Codex names its own conversation: nothing but the project's arguments (no memory, no first prompt).
    let c = start(&n, json!({ "project": "c" })).await;
    assert_eq!(c.status, StatusCode::CREATED);
    let cid = c.json()["id"].as_str().unwrap().to_string();
    assert_eq!(n.pty.launch(0).program, PathBuf::from("/pretend/codex"));
    assert_eq!(n.pty.launch(0).arguments, ["--approve-for-me", "--model", "x"]);
    assert_eq!(listed(&n, &cid).await["cli"], "codex");

    // Antigravity starts plainly and cannot be picked up again.
    let aid = start(&n, json!({ "project": "a" })).await.json()["id"].as_str().unwrap().to_string();
    assert_eq!((n.pty.launch(1).program, n.pty.launch(1).arguments.clone()), (PathBuf::from("/pretend/agy"), vec!["--mode".to_string(), "auto".to_string()]));
    let s = listed(&n, &aid).await;
    assert_eq!((s["cli"].as_str(), s.get("recordFound")), (Some("gemini"), None), "no record to wait for");
    refused(&start(&n, json!({ "project": "a", "resume": aid })).await, StatusCode::CONFLICT, "Antigravity cannot pick a conversation up again. Start a new one.");

    // Grok is told the node's id; its own modes are not known, so only Manual starts it.
    refused(&start(&n, json!({ "project": "g" })).await, StatusCode::CONFLICT, "The node does not know Grok's own permission modes yet. Start it in Manual.");
    let gid = start(&n, json!({ "project": "g", "mode": "manual" })).await.json()["id"].as_str().unwrap().to_string();
    assert_eq!(n.pty.launch(2).arguments, ["--session-id", gid.as_str()]);

    refused(&start(&n, json!({ "project": "w" })).await, StatusCode::CONFLICT, "This project names the tool `cursor`, which the node does not know. Use claude, codex, agy or grok.");
    assert_eq!(start(&n, json!({ "project": "r" })).await.status, StatusCode::CONFLICT, "codex resume in the project's arguments");

    // A Codex conversation whose record never appeared cannot be picked up.
    n.app.sessions.stop(&cid).unwrap();
    ended(&n, &cid).await;
    refused(&start(&n, json!({ "project": "c", "resume": cid })).await, StatusCode::CONFLICT, "Codex never wrote a record of this conversation, so it cannot be picked up. Start a new one.");

    // A tool that is not installed says which.
    n.locator.0.store(false, Ordering::SeqCst);
    refused(&start(&n, json!({ "project": "g", "mode": "manual" })).await, StatusCode::SERVICE_UNAVAILABLE, "grok was not found on this node's PATH. Install Grok on this computer, then try again.");
}

#[tokio::test]
async fn codex_is_asked_to_read_its_memory_when_there_is_some() {
    let n = node(6);
    call(&n, Method::PUT, "/memory/import", Some(&export(json!([{ "kind": "file", "key": "main/core.md", "content": "CORE" }])))).await;
    projects(&n, json!([{ "name": "c", "folder": work_folder(&n), "cli": "codex" }]));
    start(&n, json!({ "project": "c" })).await;
    assert_eq!(n.pty.launch(0).arguments, ["--approve-for-me", castle_node::tool::READ_MEMORY]);
    assert!(!n.folder.join("wake").read_dir().map(|mut d| d.next().is_some()).unwrap_or(false), "no wake file for Codex");
}

#[test]
fn a_batch_file_refuses_an_argument_cmd_would_read() {
    let cmd = std::path::Path::new("C:/npm/codex.cmd");
    let v = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(castle_node::pty::unsafe_for_batch(cmd, &v(&["--model", "a&b"])).as_deref(), Some("a&b"));
    assert_eq!(castle_node::pty::unsafe_for_batch(cmd, &v(&["--model", "x", castle_node::tool::READ_MEMORY])), None);
    assert_eq!(castle_node::pty::unsafe_for_batch(std::path::Path::new("C:/x/agy.exe"), &v(&["a&b"])), None);
}

#[tokio::test]
async fn the_person_chooses_the_mode_and_a_wake_keeps_it() {
    let n = node(6);
    let a = start(&n, json!({ "project": "scratch", "mode": "bypass" })).await;
    let id = a.json()["id"].as_str().unwrap().to_string();
    assert_eq!(n.pty.launch(0).arguments[..3], ["--dangerously-skip-permissions", "--session-id", id.as_str()]);
    assert_eq!(listed(&n, &id).await["mode"], "bypass");
    n.app.sessions.stop(&id).unwrap();
    ended(&n, &id).await;
    start(&n, json!({ "project": "scratch", "resume": id })).await;
    assert_eq!(n.pty.launch(1).arguments[0], "--dangerously-skip-permissions", "a wake keeps the mode it was started in");
    n.app.sessions.stop(&id).unwrap();
    ended(&n, &id).await;
    start(&n, json!({ "project": "scratch", "resume": id, "mode": "manual" })).await;
    assert_eq!(n.pty.launch(2).arguments[..2], ["--permission-mode", "manual"]);

    assert_eq!(start(&n, json!({ "project": "scratch", "mode": "yolo" })).await.status, StatusCode::BAD_REQUEST);
    projects(&n, json!([{ "name": "set", "folder": work_folder(&n), "arguments": ["--permission-mode", "plan"] }]));
    assert_eq!(start(&n, json!({ "project": "set" })).await.status, StatusCode::CONFLICT, "a project may not set the mode itself");
}
