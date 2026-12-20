//! The contract's sections 1 to 3 as a client sees them, through the real router.

use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use http_body_util::BodyExt;
use castle_node::config::NodeOptions;
use castle_node::rigs::hash_of;
use castle_node::{http, App};
use tower::ServiceExt;

struct Node {
    app: Arc<App>,
    folder: PathBuf,
}

impl Drop for Node {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

fn node(change: impl FnOnce(&mut NodeOptions)) -> Node {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let folder = std::env::temp_dir().join(format!("castle-node-test-{}-{n}", std::process::id()));
    let mut options = NodeOptions { data_folder: folder.clone(), ..NodeOptions::default() };
    change(&mut options);
    Node { app: App::open(options).unwrap(), folder }
}

struct Answer {
    status: StatusCode,
    content_type: Option<String>,
    www_authenticate: bool,
    body: String,
}

async fn call(node: &Node, path: &str, host: Option<&str>, key: Option<&str>) -> Answer {
    let mut request = Request::builder().uri(path);
    if let Some(h) = host {
        request = request.header(header::HOST, h);
    }
    if let Some(k) = key {
        request = request.header(header::AUTHORIZATION, format!("Bearer {k}"));
    }
    let response = http::router(node.app.clone()).oneshot(request.body(Body::empty()).unwrap()).await.unwrap();
    let status = response.status();
    let content_type = response.headers().get(header::CONTENT_TYPE).map(|v| v.to_str().unwrap().to_string());
    let www_authenticate = response.headers().contains_key(header::WWW_AUTHENTICATE);
    let body = String::from_utf8(response.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap();
    Answer { status, content_type, www_authenticate, body }
}

#[tokio::test]
async fn the_host_is_checked_before_the_key() {
    let n = node(|o| {
        o.urls = "http://100.64.0.7:5187".into();
        o.allowed_hosts = vec!["Box".into()];
    });
    let key = n.app.rigs.add("home-rig", false).unwrap();

    for bad in [Some("evil.example"), Some("100.64.0.9:5187"), None] {
        let a = call(&n, "/status", bad, Some(&key)).await;
        assert_eq!(a.status, StatusCode::BAD_REQUEST, "{bad:?}");
        assert_eq!(a.content_type.as_deref(), Some("text/plain; charset=utf-8"));
        assert_eq!(a.body, "This node does not answer for that host name.");
    }
    for good in ["localhost:5187", "127.0.0.1", "[::1]:5187", "100.64.0.7:5187", "BOX.:5187"] {
        assert_eq!(call(&n, "/status", Some(good), Some(&key)).await.status, StatusCode::OK, "{good}");
    }
    // A wrong host without a key is still the host's 400, not a 401.
    assert_eq!(call(&n, "/status", Some("evil.example"), None).await.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn no_key_and_a_wrong_key_get_401_with_nothing_else() {
    let n = node(|_| {});
    n.app.rigs.add("home-rig", false).unwrap();
    for key in [None, Some("wrong-key")] {
        for path in ["/status", "/projects", "/no-such-path"] {
            let a = call(&n, path, Some("localhost"), key).await;
            assert_eq!(a.status, StatusCode::UNAUTHORIZED, "{path} {key:?}");
            assert_eq!(a.body, "");
            assert!(!a.www_authenticate);
        }
    }
}

#[tokio::test]
async fn the_key_is_never_read_from_the_query_on_ordinary_paths() {
    let n = node(|_| {});
    let key = n.app.rigs.add("home-rig", false).unwrap();
    let a = call(&n, &format!("/status?access_token={key}"), Some("localhost"), None).await;
    assert_eq!(a.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn status_has_the_contracts_fields() {
    let n = node(|_| {});
    let key = n.app.rigs.add("home-rig", false).unwrap();
    let a = call(&n, "/status", Some("localhost"), Some(&key)).await;
    assert_eq!(a.status, StatusCode::OK);
    assert_eq!(a.content_type.as_deref(), Some("application/json"));
    let v: serde_json::Value = serde_json::from_str(&a.body).unwrap();
    assert_eq!(v["version"], env!("CARGO_PKG_VERSION"));
    assert!(v["runtime"].as_str().unwrap().starts_with("Rust"));
    assert!(v["startedAtUtc"].as_str().unwrap().ends_with("+00:00"));
    assert_eq!(v["sessionsRunning"], 0);
    assert!(v.as_object().unwrap().contains_key("lastMemoryImportUtc") && v["lastMemoryImportUtc"].is_null());
}

#[tokio::test]
async fn a_revoked_rig_is_refused_on_its_next_request() {
    let n = node(|_| {});
    let key = n.app.rigs.add("office", false).unwrap();
    assert_eq!(call(&n, "/status", Some("localhost"), Some(&key)).await.status, StatusCode::OK);
    assert!(n.app.rigs.remove("office").unwrap());
    assert_eq!(call(&n, "/status", Some("localhost"), Some(&key)).await.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_configured_hash_is_accepted_as_a_key() {
    let n = node(|o| o.rig_key_hashes = vec![hash_of("configured-key")]);
    assert_eq!(call(&n, "/status", Some("localhost"), Some("configured-key")).await.status, StatusCode::OK);
}

#[tokio::test]
async fn an_unknown_path_is_404_only_for_a_rig() {
    let n = node(|_| {});
    let key = n.app.rigs.add("home-rig", false).unwrap();
    assert_eq!(call(&n, "/no-such-path", Some("localhost"), Some(&key)).await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn projects_are_listed_with_their_tool_and_without_arguments_or_wake() {
    let n = node(|_| {});
    let key = n.app.rigs.add("home-rig", false).unwrap();

    let a = call(&n, "/projects", Some("localhost"), Some(&key)).await;
    assert_eq!((a.status, a.body.as_str()), (StatusCode::OK, "[]"));

    std::fs::write(
        n.app.options.projects_path(),
        r#"[{"name":"scratch","folder":"/home/node/scratch","arguments":["--model","opus"],"wake":["main/core.md"]},{"name":"other","folder":"/home/node/other","cli":"agy"}]"#,
    )
    .unwrap();
    let a = call(&n, "/projects", Some("localhost"), Some(&key)).await;
    assert_eq!(a.status, StatusCode::OK);
    assert_eq!(a.body, r#"[{"name":"scratch","folder":"/home/node/scratch","cli":"claude"},{"name":"other","folder":"/home/node/other","cli":"gemini"}]"#);
}

#[tokio::test]
async fn a_broken_projects_file_is_a_500_that_says_where() {
    let n = node(|_| {});
    let key = n.app.rigs.add("home-rig", false).unwrap();
    std::fs::write(n.app.options.projects_path(), "[\n  {\"name\":\"a\",\"folder\":\"/a\"},\n]").unwrap();
    let a = call(&n, "/projects", Some("localhost"), Some(&key)).await;
    assert_eq!(a.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(a.content_type.as_deref(), Some("text/plain; charset=utf-8"));
    assert!(a.body.starts_with("projects.json could not be read: it is not valid JSON. The fault is at line 3, column 1."), "{}", a.body);
}

#[tokio::test]
async fn the_page_is_served_without_a_key_but_not_to_a_wrong_host() {
    let n = node(|_| {});
    for (path, kind) in [("/", "text/html; charset=utf-8"), ("/index.html", "text/html; charset=utf-8"), ("/app.css", "text/css"), ("/js/app.js", "text/javascript"), ("/vendor/xterm.js", "text/javascript")] {
        let request = Request::builder().uri(path).header(header::HOST, "localhost").body(Body::empty()).unwrap();
        let response = http::router(n.app.clone()).oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK, "{path}");
        let h = response.headers();
        assert_eq!(h.get(header::CONTENT_TYPE).unwrap(), kind, "{path}");
        assert!(h.get(header::CONTENT_SECURITY_POLICY).unwrap().to_str().unwrap().starts_with("default-src 'self'; connect-src 'self';"));
        assert_eq!(h.get(header::X_CONTENT_TYPE_OPTIONS).unwrap(), "nosniff");
        assert_eq!(h.get(header::CACHE_CONTROL).unwrap(), "no-cache");
        assert!(!response.into_body().collect().await.unwrap().to_bytes().is_empty());
    }
    assert_eq!(call(&n, "/", Some("evil.example"), None).await.status, StatusCode::BAD_REQUEST);
    // The page holds no data: everything else still needs the key.
    assert_eq!(call(&n, "/js/secret.js", Some("localhost"), None).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(call(&n, "/sessions", Some("localhost"), None).await.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_pushed_look_is_kept_and_served_behind_the_key() {
    use base64::Engine;
    let n = node(|_| {});
    let key = n.app.rigs.add("home-rig", false).unwrap();
    let a = call(&n, "/look", Some("localhost"), Some(&key)).await;
    assert_eq!(a.body, r#"{"face":false,"faceStamp":null,"from":null,"name":null}"#);
    assert_eq!(call(&n, "/look/face", Some("localhost"), Some(&key)).await.status, StatusCode::NOT_FOUND);

    let png = b"\x89PNG\r\n\x1a\npicture".to_vec();
    let put = |body: String, with_key: bool| {
        let mut request = Request::builder().method("PUT").uri("/look").header(header::HOST, "localhost");
        if with_key {
            request = request.header(header::AUTHORIZATION, format!("Bearer {key}"));
        }
        http::router(n.app.clone()).oneshot(request.body(Body::from(body)).unwrap())
    };
    let look = serde_json::json!({ "name": "Aria", "themeId": "sunset-shore", "face": { "data": base64::engine::general_purpose::STANDARD.encode(&png) } }).to_string();
    assert_eq!(put(look.clone(), false).await.unwrap().status(), StatusCode::UNAUTHORIZED);
    assert_eq!(put(r#"{"face":{"data":"PGh0bWw+"}}"#.to_string(), true).await.unwrap().status(), StatusCode::BAD_REQUEST);
    assert_eq!(put(look, true).await.unwrap().status(), StatusCode::OK);

    let a = call(&n, "/look", Some("localhost"), Some(&key)).await;
    let v: serde_json::Value = serde_json::from_str(&a.body).unwrap();
    assert_eq!((v["face"].as_bool(), v["from"].as_str(), v["name"].as_str()), (Some(true), Some("pushed"), Some("Aria")));
    assert!(v["faceStamp"].as_str().unwrap().starts_with(&format!("{}-", png.len())));
    let request = Request::builder().uri("/look/face").header(header::HOST, "localhost").header(header::AUTHORIZATION, format!("Bearer {key}")).body(Body::empty()).unwrap();
    let response = http::router(n.app.clone()).oneshot(request).await.unwrap();
    assert_eq!(response.headers().get(header::CONTENT_TYPE).unwrap(), "image/png");
    assert_eq!(response.into_body().collect().await.unwrap().to_bytes().to_vec(), png);
    assert_eq!(call(&n, "/look/face", Some("localhost"), None).await.status, StatusCode::UNAUTHORIZED);
    // The pushed theme id is worn too.
    let theme: serde_json::Value = serde_json::from_str(&call(&n, "/theme", Some("localhost"), Some(&key)).await.body).unwrap();
    assert_eq!(theme["id"], "sunset-shore");
}

#[tokio::test]
async fn a_node_that_follows_a_castle_takes_no_pushed_look() {
    let castle = std::env::temp_dir().join(format!("castle-node-look-castle-{}", std::process::id()));
    std::fs::create_dir_all(&castle).unwrap();
    std::fs::write(castle.join("settings.json"), r#"{"companionName":"Aria","theme":"constellation"}"#).unwrap();
    let n = node(|o| o.castle_folder = Some(castle.clone()));
    let key = n.app.rigs.add("home-rig", false).unwrap();
    assert_eq!(call(&n, "/look", Some("localhost"), Some(&key)).await.body, r#"{"face":false,"faceStamp":null,"from":"castle","name":"Aria"}"#);
    let request = Request::builder().method("PUT").uri("/look").header(header::HOST, "localhost").header(header::AUTHORIZATION, format!("Bearer {key}")).body(Body::from(r#"{"name":"Other"}"#)).unwrap();
    assert_eq!(http::router(n.app.clone()).oneshot(request).await.unwrap().status(), StatusCode::CONFLICT);
    let _ = std::fs::remove_dir_all(castle);
}

#[tokio::test]
async fn the_machines_reading_is_behind_the_key() {
    let n = node(|_| {});
    let key = n.app.rigs.add("home-rig", false).unwrap();
    assert_eq!(call(&n, "/vitals", Some("localhost"), None).await.status, StatusCode::UNAUTHORIZED);
    let answer = call(&n, "/vitals", Some("localhost"), Some(&key)).await;
    assert_eq!(answer.status, StatusCode::OK);
    let reading: serde_json::Value = serde_json::from_str(&answer.body).unwrap();
    assert!(reading["cores"].as_u64().unwrap() >= 1 && reading["memoryTotalBytes"].as_u64().unwrap() > 0);
    assert!(reading["cpuPercent"].is_null(), "the first reading has nothing to measure against");
    assert!(reading["busy"].as_array().is_some_and(|b| !b.is_empty() && b.len() <= 6));

    assert_eq!(call(&n, "/hardware", Some("localhost"), None).await.status, StatusCode::UNAUTHORIZED);
    let hardware: serde_json::Value = serde_json::from_str(&call(&n, "/hardware", Some("localhost"), Some(&key)).await.body).unwrap();
    assert!(hardware["goodFor"].as_str().is_some_and(|g| !g.is_empty()) && hardware["gpus"].is_array());

    let me = format!("/processes/{}", std::process::id());
    assert_eq!(call(&n, &me, Some("localhost"), None).await.status, StatusCode::UNAUTHORIZED);
    let why: serde_json::Value = serde_json::from_str(&call(&n, &me, Some("localhost"), Some(&key)).await.body).unwrap();
    assert!(why["summary"].as_str().is_some_and(|s| s.ends_with('.')));
    assert_eq!(call(&n, "/processes/4294967000", Some("localhost"), Some(&key)).await.status, StatusCode::NOT_FOUND);
}

async fn send(node: &Node, method: &str, path: &str, key: &str, body: &str) -> (StatusCode, String) {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header(header::HOST, "localhost")
        .header(header::AUTHORIZATION, format!("Bearer {key}"))
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = http::router(node.app.clone()).oneshot(request).await.unwrap();
    let status = response.status();
    (status, String::from_utf8(response.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap())
}

#[tokio::test]
async fn only_an_approver_adds_or_removes_a_project() {
    let n = node(|_| {});
    let plain_key = n.app.rigs.add("viewer", false).unwrap();
    let approver = n.app.rigs.add("castle", true).unwrap();
    let folder = n.folder.join("work").join("notes");
    let body = serde_json::json!({ "name": "notes", "folder": folder, "cli": "codex" }).to_string();

    let (status, text) = send(&n, "POST", "/projects", &plain_key, &body).await;
    assert_eq!((status, text.as_str()), (StatusCode::FORBIDDEN, "Only an approver key may change this node's projects."));
    let (status, text) = send(&n, "POST", "/projects", &approver, &body).await;
    assert_eq!(status, StatusCode::CREATED, "{text}");
    assert!(folder.is_dir());
    let listed = call(&n, "/projects", Some("localhost"), Some(&approver)).await;
    assert!(listed.body.contains(r#""name":"notes""#) && listed.body.contains(r#""cli":"codex""#), "{}", listed.body);

    assert_eq!(send(&n, "DELETE", "/projects/notes", &plain_key, "").await.0, StatusCode::FORBIDDEN);
    assert_eq!(send(&n, "DELETE", "/projects/notes", &approver, "").await.0, StatusCode::NO_CONTENT);
    assert_eq!(send(&n, "DELETE", "/projects/notes", &approver, "").await.0, StatusCode::NOT_FOUND);
    assert!(folder.is_dir(), "the folder stays");
}

async fn pair_with(node: &Node, host: &str, body: &str) -> (StatusCode, String) {
    let request = Request::builder()
        .method("POST")
        .uri("/pair")
        .header(header::HOST, host)
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = http::router(node.app.clone()).oneshot(request).await.unwrap();
    let status = response.status();
    (status, String::from_utf8(response.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap())
}

#[tokio::test]
async fn a_pairing_code_gives_the_main_castle_its_key_without_a_key() {
    let n = node(|_| {});
    let (code, _) = n.app.rigs.new_pair_code().unwrap();

    // The host check still holds; a wrong code says so in words, with no hint of what exists.
    assert_eq!(pair_with(&n, "evil.example", &format!(r#"{{"code":"{code}","name":"castle-home"}}"#)).await.0, StatusCode::BAD_REQUEST);
    let (status, body) = pair_with(&n, "localhost", r#"{"code":"WRNG-CODE","name":"castle-home"}"#).await;
    assert_eq!((status, body.as_str()), (StatusCode::UNAUTHORIZED, http::PAIR_REFUSED));

    let (status, body) = pair_with(&n, "localhost", &format!(r#"{{"code":"{}","name":"castle-home"}}"#, code.to_lowercase())).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let paired: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(paired["approver"], true);
    let main_key = paired["key"].as_str().unwrap().to_string();
    assert_eq!(call(&n, "/status", Some("localhost"), Some(&main_key)).await.status, StatusCode::OK);

    // A second Castle pairs plain; only the main one sees and raises rigs; nobody revokes itself.
    let (code, _) = n.app.rigs.new_pair_code().unwrap();
    let (_, body) = pair_with(&n, "localhost", &format!(r#"{{"code":"{code}","name":"castle-laptop"}}"#)).await;
    let second: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(second["approver"], false);
    let laptop_key = second["key"].as_str().unwrap();
    assert_eq!(send(&n, "GET", "/rigs", laptop_key, "").await.0, StatusCode::FORBIDDEN);
    let (status, list) = send(&n, "GET", "/rigs", &main_key, "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(list.contains(r#""name":"castle-laptop""#) && list.contains(r#""thisOne":true"#) && !list.contains("key"));
    assert_eq!(send(&n, "DELETE", "/rigs/castle-home", &main_key, "").await.0, StatusCode::CONFLICT);
    assert_eq!(send(&n, "POST", "/rigs/castle-laptop/approver", &main_key, "").await.0, StatusCode::NO_CONTENT);
    assert_eq!(send(&n, "GET", "/rigs", laptop_key, "").await.0, StatusCode::OK);
    assert_eq!(send(&n, "DELETE", "/rigs/castle-laptop", &main_key, "").await.0, StatusCode::NO_CONTENT);
    assert_eq!(call(&n, "/status", Some("localhost"), Some(laptop_key)).await.status, StatusCode::UNAUTHORIZED);
}
