//! The routes. Every one sits behind the host check and the key (see `auth::gate`), an unknown path too:
//! without a key it is 401, never a 404 that tells a stranger what exists. Two exceptions: the page's own
//! files (`page`), which hold no data, and `POST /pair`, which trades a pairing code for a key.

use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, RawQuery, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{middleware, Extension, Json, Router};
use serde::Serialize;
use serde_json::{json, Value};

use crate::auth::{self, plain};
use crate::rigs::Rig;
use crate::memory::{ImportOutcome, OUTBOX_TAKE_DEFAULT, OUTBOX_TAKE_MAX};
use crate::sessions::is_session_id;
use crate::{projects, App};

pub fn router(app: Arc<App>) -> Router {
    Router::new()
        .route("/status", get(status))
        .route("/vitals", get(vitals))
        .route("/hardware", get(hardware))
        .route("/processes/:pid", get(why_running))
        .route("/projects", get(list_projects).post(add_project))
        .route("/projects/:name", axum::routing::delete(remove_project))
        .route("/sessions", get(list_sessions).post(start_session))
        .route("/sessions/:id", get(one_session).delete(stop_session))
        .route("/sessions/:id/answer", post(answer_session))
        .route("/sessions/:id/transcript", get(session_transcript))
        .route("/hub", get(crate::stream::hub))
        .route("/theme", get(theme))
        .route("/theme/wallpaper", get(theme_wallpaper))
        .route("/look", get(look).put(put_look).layer(DefaultBodyLimit::max(crate::look::MAX_PUSH_BYTES)))
        .route("/look/face", get(look_face))
        .route("/memory/import", put(import_memory).layer(DefaultBodyLimit::max(IMPORT_MAX_BYTES)))
        .route("/memory/status", get(memory_status))
        .route("/memory/outbox", get(memory_outbox))
        .route("/memory/outbox/ack", post(ack_outbox))
        .route("/rigs", get(list_rigs))
        .route("/rigs/:name", axum::routing::delete(revoke_rig))
        .route("/rigs/:name/approver", post(raise_rig))
        .fallback(|| async { StatusCode::NOT_FOUND })
        .layer(middleware::from_fn_with_state(app.clone(), auth::gate))
        // The page's files: the host check, no key.
        .merge(crate::page::routes().layer(middleware::from_fn_with_state(app.clone(), auth::host_gate)))
        // Pairing: the host check, no key; the code is the proof.
        .merge(
            Router::new()
                .route("/pair", post(pair))
                .layer(DefaultBodyLimit::max(4 * 1024))
                .layer(middleware::from_fn_with_state(app.clone(), auth::host_gate)),
        )
        .with_state(app)
}

/// Contract 2. Null values are written, not left out.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Status {
    version: &'static str,
    runtime: String,
    started_at_utc: String,
    sessions_running: i64,
    last_memory_import_utc: Option<String>,
}

async fn status(State(app): State<Arc<App>>) -> Json<Status> {
    Json(Status {
        version: env!("CARGO_PKG_VERSION"),
        runtime: format!("Rust ({}-{})", std::env::consts::ARCH, std::env::consts::OS),
        started_at_utc: app.started_at_utc.clone(),
        sessions_running: app.sessions.running_count(),
        last_memory_import_utc: app.memory.last_import_utc(),
    })
}

/// How the machine is doing. The reading touches the system, so it runs off the async threads.
async fn hardware() -> Result<Json<crate::hardware::Hardware>, StatusCode> {
    tokio::task::spawn_blocking(crate::hardware::read).await.map(Json).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

/// Why a program is running (Mei's Sojō): read only, never its command line.
async fn why_running(Path(pid): Path<u32>) -> Result<Json<crate::why::Why>, StatusCode> {
    match tokio::task::spawn_blocking(move || crate::why::why(pid)).await {
        Ok(Some(why)) => Ok(Json(why)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn vitals(State(app): State<Arc<App>>) -> Result<Json<crate::vitals::Reading>, StatusCode> {
    tokio::task::spawn_blocking(move || app.vitals.read()).await.map(Json).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

/// Contract 3: `arguments` and `wake` are not sent.
#[derive(Serialize)]
struct ProjectView {
    name: String,
    folder: String,
    /// The tool a session there runs, as Castle names it; a name the node does not know, as written.
    cli: String,
}

async fn list_projects(State(app): State<Arc<App>>) -> Response {
    match projects::read(&app.options.projects_path()) {
        Ok(list) => Json(
            list.into_iter()
                .map(|p| {
                    let cli = match p.cli.as_deref() {
                        None => app.sessions.default_tool().id().to_string(),
                        Some(name) => crate::tool::Tool::from_name(name).map(|t| t.id().to_string()).unwrap_or_else(|| name.to_string()),
                    };
                    ProjectView { name: p.name, folder: p.folder, cli }
                })
                .collect::<Vec<_>>(),
        )
        .into_response(),
        Err(message) => plain(StatusCode::INTERNAL_SERVER_ERROR, message),
    }
}

const FAILED: &str = "The node could not do that just now.";
pub const PAIR_REFUSED: &str = "That code is not right, or it has ended. Make a new one on that computer.";
const NOT_APPROVER_RIGS: &str = "Only an approver key may see or change this node's rigs.";

#[derive(Serialize)]
struct PairedView {
    name: String,
    key: String,
    approver: bool,
}

/// `POST /pair` { code, name }: a living pairing code becomes a rig; its key is answered this once.
async fn pair(State(app): State<Arc<App>>, body: Bytes) -> Response {
    let body: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let text = |name: &str| body.get(name).and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let (code, name) = (text("code"), text("name"));
    let main_configured = app.options.config_rigs_approve && !app.options.rig_key_hashes.is_empty();
    let done = tokio::task::spawn_blocking(move || app.rigs.pair(&code, &name, main_configured)).await;
    match done {
        Ok(Ok(p)) => (StatusCode::CREATED, Json(PairedView { name: p.name, key: p.key, approver: p.approver })).into_response(),
        Ok(Err(crate::rigs::PairRefused::Code)) => {
            // A wrong guess costs time as well as one of the code's five tries.
            tokio::time::sleep(std::time::Duration::from_millis(400)).await;
            plain(StatusCode::UNAUTHORIZED, PAIR_REFUSED)
        }
        Ok(Err(crate::rigs::PairRefused::BadName)) => plain(StatusCode::BAD_REQUEST, "A rig's name is 1 to 40 letters, digits or dashes."),
        Ok(Err(crate::rigs::PairRefused::NameTaken)) => {
            plain(StatusCode::CONFLICT, "There has been a rig of that name on this node already. Pair under another name.")
        }
        Ok(Err(crate::rigs::PairRefused::Failed)) | Err(_) => plain(StatusCode::INTERNAL_SERVER_ERROR, FAILED),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RigView {
    name: String,
    approver: bool,
    created_utc: String,
    last_seen_utc: Option<String>,
    revoked_utc: Option<String>,
    /// The rig that asks.
    this_one: bool,
}

/// `GET /rigs`: every rig the node has had, revoked ones too. Approvers only.
async fn list_rigs(State(app): State<Arc<App>>, Extension(rig): Extension<Rig>) -> Response {
    if !rig.approver {
        return plain(StatusCode::FORBIDDEN, NOT_APPROVER_RIGS);
    }
    match tokio::task::spawn_blocking(move || app.rigs.list()).await {
        Ok(Ok(rows)) => Json(
            rows.into_iter()
                .map(|r| RigView {
                    this_one: r.name == rig.name,
                    name: r.name,
                    approver: r.approver,
                    created_utc: r.created_utc,
                    last_seen_utc: r.last_seen_utc,
                    revoked_utc: r.revoked_utc,
                })
                .collect::<Vec<_>>(),
        )
        .into_response(),
        _ => plain(StatusCode::INTERNAL_SERVER_ERROR, FAILED),
    }
}

/// `POST /rigs/{name}/approver`: an approver raises another rig.
async fn raise_rig(State(app): State<Arc<App>>, Extension(rig): Extension<Rig>, Path(name): Path<String>) -> Response {
    if !rig.approver {
        return plain(StatusCode::FORBIDDEN, NOT_APPROVER_RIGS);
    }
    match tokio::task::spawn_blocking(move || app.rigs.make_approver(&name)).await {
        Ok(Ok(true)) => StatusCode::NO_CONTENT.into_response(),
        Ok(Ok(false)) => plain(StatusCode::NOT_FOUND, "There is no living rig of that name."),
        _ => plain(StatusCode::INTERNAL_SERVER_ERROR, FAILED),
    }
}

/// `DELETE /rigs/{name}`: an approver revokes a rig (its row stays). Not itself: that would lock out the main Castle.
async fn revoke_rig(State(app): State<Arc<App>>, Extension(rig): Extension<Rig>, Path(name): Path<String>) -> Response {
    if !rig.approver {
        return plain(StatusCode::FORBIDDEN, NOT_APPROVER_RIGS);
    }
    if name == rig.name {
        return plain(StatusCode::CONFLICT, "A rig does not revoke itself. Revoke it from another approver, or with `castle-node rig remove` on that computer.");
    }
    match tokio::task::spawn_blocking(move || app.rigs.remove(&name)).await {
        Ok(Ok(true)) => StatusCode::NO_CONTENT.into_response(),
        Ok(Ok(false)) => plain(StatusCode::NOT_FOUND, "There is no living rig of that name."),
        _ => plain(StatusCode::INTERNAL_SERVER_ERROR, FAILED),
    }
}
const NOT_APPROVER: &str = "Only an approver key may change this node's projects.";

fn home_folder() -> Option<std::path::PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).filter(|v| !v.is_empty()).map(std::path::PathBuf::from)
}

/// `POST /projects` { name, folder?, cli? }: an approver adds a project; its folder is made when missing.
async fn add_project(State(app): State<Arc<App>>, Extension(rig): Extension<Rig>, body: Bytes) -> Response {
    if !rig.approver {
        return plain(StatusCode::FORBIDDEN, NOT_APPROVER);
    }
    let body: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let text = |name: &str| body.as_object().and_then(|o| o.iter().find(|(k, _)| k.eq_ignore_ascii_case(name))).and_then(|(_, v)| v.as_str()).map(str::to_string);
    let (name, folder, cli) = (text("name").unwrap_or_default(), text("folder"), text("cli"));
    let done = tokio::task::spawn_blocking(move || {
        let home = home_folder();
        projects::add(&app.options.projects_path(), &name, folder.as_deref(), cli.as_deref(), home.as_deref()).map(|p| {
            let cli = p.cli.clone().unwrap_or_else(|| app.sessions.default_tool().id().to_string());
            ProjectView { name: p.name, folder: p.folder, cli }
        })
    })
    .await;
    match done {
        Ok(Ok(view)) => (StatusCode::CREATED, Json(view)).into_response(),
        Ok(Err(r)) => plain(StatusCode::from_u16(r.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR), r.message),
        Err(_) => plain(StatusCode::INTERNAL_SERVER_ERROR, FAILED),
    }
}

/// `DELETE /projects/{name}`: an approver takes a project off the list; its folder stays.
async fn remove_project(State(app): State<Arc<App>>, Extension(rig): Extension<Rig>, Path(name): Path<String>) -> Response {
    if !rig.approver {
        return plain(StatusCode::FORBIDDEN, NOT_APPROVER);
    }
    match tokio::task::spawn_blocking(move || projects::remove(&app.options.projects_path(), &name)).await {
        Ok(Ok(())) => StatusCode::NO_CONTENT.into_response(),
        Ok(Err(r)) => plain(StatusCode::from_u16(r.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR), r.message),
        Err(_) => plain(StatusCode::INTERNAL_SERVER_ERROR, FAILED),
    }
}

/// Contract 3, `POST /sessions`. The body is read by hand: property names match without regard to case (1.6),
/// and no body at all is the same refusal as no project.
async fn start_session(State(app): State<Arc<App>>, Extension(rig): Extension<Rig>, body: Bytes) -> Response {
    let body: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let field = |name: &str| body.as_object().and_then(|o| o.iter().find(|(k, _)| k.eq_ignore_ascii_case(name))).map(|(_, v)| v);
    let Some(project) = field("project").and_then(Value::as_str).filter(|p| !p.is_empty()).map(str::to_string) else {
        return plain(StatusCode::BAD_REQUEST, "Name a project.");
    };
    let resume = match field("resume") {
        None | Some(Value::Null) => None,
        Some(Value::String(id)) => Some(id.clone()),
        Some(_) => return plain(StatusCode::BAD_REQUEST, "That is not a session id."),
    };
    // Starting a terminal blocks, so it runs off the async threads.
    let mode = match field("mode") {
        None | Some(Value::Null) => None,
        Some(Value::String(m)) => match crate::tool::Mode::from_name(m) {
            Some(mode) => Some(mode),
            None => return plain(StatusCode::BAD_REQUEST, "The mode is manual, auto or bypass."),
        },
        Some(_) => return plain(StatusCode::BAD_REQUEST, "The mode is manual, auto or bypass."),
    };
    let started = tokio::task::spawn_blocking(move || app.sessions.start_in_mode(&project, resume.as_deref(), Some(&rig.name), mode)).await;
    match started {
        Ok(Ok(session)) => (StatusCode::CREATED, [(header::LOCATION, format!("/sessions/{}", session.id))], Json(session)).into_response(),
        Ok(Err(refusal)) => plain(StatusCode::from_u16(refusal.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR), refusal.message),
        Err(_) => plain(StatusCode::INTERNAL_SERVER_ERROR, FAILED),
    }
}

async fn list_sessions(State(app): State<Arc<App>>) -> Response {
    match tokio::task::spawn_blocking(move || app.sessions.list()).await {
        Ok(Ok(list)) => Json(list).into_response(),
        _ => plain(StatusCode::INTERNAL_SERVER_ERROR, FAILED),
    }
}

/// One session, as the list shows it: with the question it is asking and whether its record exists.
async fn one_session(State(app): State<Arc<App>>, Path(id): Path<String>) -> Response {
    if !is_session_id(&id) {
        return plain(StatusCode::BAD_REQUEST, "That is not a session id.");
    }
    match tokio::task::spawn_blocking(move || app.sessions.list().map(|all| all.into_iter().find(|s| s.id == id))).await {
        Ok(Ok(Some(session))) => Json(session).into_response(),
        Ok(Ok(None)) => plain(StatusCode::NOT_FOUND, "There is no such session on this node."),
        _ => plain(StatusCode::INTERNAL_SERVER_ERROR, FAILED),
    }
}

/// The person's answer to the question on a session's screen: `{ "choice": <number> }`. Not in the contract.
async fn answer_session(State(app): State<Arc<App>>, Path(id): Path<String>, body: Bytes) -> Response {
    if !is_session_id(&id) {
        return plain(StatusCode::BAD_REQUEST, "That is not a session id.");
    }
    let body: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let choice = body.as_object().and_then(|o| o.iter().find(|(k, _)| k.eq_ignore_ascii_case("choice"))).and_then(|(_, v)| v.as_u64());
    let Some(choice) = choice.and_then(|c| u32::try_from(c).ok()) else {
        return plain(StatusCode::BAD_REQUEST, "Name the choice by its number.");
    };
    match tokio::task::spawn_blocking(move || app.sessions.answer(&id, choice)).await {
        Ok(Ok(())) => StatusCode::NO_CONTENT.into_response(),
        Ok(Err(refusal)) => plain(StatusCode::from_u16(refusal.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR), refusal.message),
        Err(_) => plain(StatusCode::INTERNAL_SERVER_ERROR, FAILED),
    }
}

/// Stops the terminal; the row stays. The answer does not tell "stopped now" from "was already stopped".
async fn stop_session(State(app): State<Arc<App>>, Path(id): Path<String>) -> Response {
    if !is_session_id(&id) {
        return plain(StatusCode::BAD_REQUEST, "That is not a session id.");
    }
    match tokio::task::spawn_blocking(move || app.sessions.stop(&id)).await {
        Ok(Ok(true)) => StatusCode::NO_CONTENT.into_response(),
        Ok(Ok(false)) => plain(StatusCode::NOT_FOUND, "There is no such session on this node."),
        _ => plain(StatusCode::INTERNAL_SERVER_ERROR, FAILED),
    }
}

/// The import route's body limit (5.2); every other route keeps the default.
pub const IMPORT_MAX_BYTES: usize = 64 * 1024 * 1024;

fn problem(status: StatusCode, error: impl Into<String>) -> Response {
    (status, Json(json!({ "error": error.into() }))).into_response()
}

fn query_value(query: &Option<String>, name: &str) -> Option<String> {
    query.as_deref().unwrap_or("").split('&').filter_map(|pair| pair.split_once('=')).find(|(k, _)| *k == name).map(|(_, v)| v.to_string())
}

/// Contract 5.2: a full replace, read back and compared, with the "more than half" guard.
async fn import_memory(State(app): State<Arc<App>>, RawQuery(query): RawQuery, body: Bytes) -> Response {
    let replace_all = query_value(&query, "replaceAll").is_some_and(|v| v.eq_ignore_ascii_case("true"));
    let done = tokio::task::spawn_blocking(move || app.memory.import(&body, replace_all)).await;
    match done {
        Ok(Ok(ImportOutcome::Invalid(error))) => problem(StatusCode::BAD_REQUEST, error),
        Ok(Ok(ImportOutcome::TooManyRemoved { removed, current })) => problem(
            StatusCode::CONFLICT,
            format!(
                "This import would remove {removed} of the {current} memory items on the node (more than half), so nothing was changed. \
                 If that is what you mean, send it again with ?replaceAll=true (sync push --replace-all)."
            ),
        ),
        Ok(Ok(ImportOutcome::Mismatch(kind))) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "The import did not read back the same from the database, so nothing was changed.", "kind": kind })),
        )
            .into_response(),
        Ok(Ok(ImportOutcome::Imported { counts, hash, kept_local })) => {
            let kept: Vec<Value> = kept_local.into_iter().map(|(kind, key)| json!({ "kind": kind, "key": key })).collect();
            Json(json!({ "counts": counts, "verified": true, "hash": hash, "keptLocal": kept })).into_response()
        }
        _ => plain(StatusCode::INTERNAL_SERVER_ERROR, FAILED),
    }
}

async fn memory_status(State(app): State<Arc<App>>) -> Response {
    match tokio::task::spawn_blocking(move || app.memory.status()).await {
        Ok(Ok(status)) => Json(status).into_response(),
        _ => plain(StatusCode::INTERNAL_SERVER_ERROR, FAILED),
    }
}

/// Contract 5.4: what the sessions on this node saved, waiting for a rig to take it.
async fn memory_outbox(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let number = |name: &str| query_value(&query, name).map(|v| v.parse::<i64>());
    let take = match number("take") {
        None => OUTBOX_TAKE_DEFAULT,
        Some(Ok(n)) if (1..=OUTBOX_TAKE_MAX).contains(&n) => n,
        Some(_) => return problem(StatusCode::BAD_REQUEST, format!("take must be 1 to {OUTBOX_TAKE_MAX}.")),
    };
    let after = number("after").and_then(Result::ok).unwrap_or(0);
    match tokio::task::spawn_blocking(move || app.memory.outbox(after, take)).await {
        Ok(Ok(rows)) => Json(rows).into_response(),
        _ => plain(StatusCode::INTERNAL_SERVER_ERROR, FAILED),
    }
}

/// Contract 5.5: rows are marked, never deleted.
async fn ack_outbox(State(app): State<Arc<App>>, body: Bytes) -> Response {
    let body: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let up_to = body.as_object().and_then(|o| o.iter().find(|(k, _)| k.eq_ignore_ascii_case("upTo"))).and_then(|(_, v)| v.as_i64());
    let Some(up_to) = up_to else { return problem(StatusCode::BAD_REQUEST, "upTo is required.") };
    match tokio::task::spawn_blocking(move || app.memory.ack(up_to)).await {
        Ok(Ok(_)) => StatusCode::NO_CONTENT.into_response(),
        _ => plain(StatusCode::INTERNAL_SERVER_ERROR, FAILED),
    }
}

/// The session's own record of the conversation, as raw bytes from an offset (see `transcript`).
/// The Castle theme this node was pointed at (node.json `themeFolder`), for the page to wear. Not in the contract.
async fn theme(State(app): State<Arc<App>>) -> Response {
    let (castle, fixed) = (crate::look::folder_of(&app.options), app.options.theme_folder.clone());
    match tokio::task::spawn_blocking(move || crate::theme::resolve(castle.as_deref(), fixed.as_deref())).await {
        Ok(Some(theme)) => Json(theme).into_response(),
        _ => plain(StatusCode::NOT_FOUND, "This node has no Castle theme."),
    }
}

async fn theme_wallpaper(State(app): State<Arc<App>>) -> Response {
    let (castle, fixed) = (crate::look::folder_of(&app.options), app.options.theme_folder.clone());
    let read = tokio::task::spawn_blocking(move || crate::theme::resolve(castle.as_deref(), fixed.as_deref()).as_ref().and_then(crate::theme::wallpaper)).await;
    match read {
        Ok(Some((bytes, content_type))) => ([(header::CONTENT_TYPE, content_type), (header::CACHE_CONTROL, "no-cache")], bytes).into_response(),
        _ => plain(StatusCode::NOT_FOUND, "This theme has no wallpaper."),
    }
}

/// Her name and whether she has a face here, from the Castle this node follows or from a pushed look.
async fn look(State(app): State<Arc<App>>) -> Response {
    let read = tokio::task::spawn_blocking(move || {
        let folder = crate::look::folder_of(&app.options);
        let from = match (&folder, &app.options.castle_folder) {
            (None, _) => Value::Null,
            (Some(_), Some(_)) => json!("castle"),
            (Some(_), None) => json!("pushed"),
        };
        json!({
            "name": folder.as_deref().and_then(crate::look::name),
            "face": folder.as_deref().is_some_and(crate::look::has_face),
            "faceStamp": folder.as_deref().and_then(crate::look::face_stamp),
            "from": from,
        })
    })
    .await;
    match read {
        Ok(look) => Json(look).into_response(),
        Err(_) => plain(StatusCode::INTERNAL_SERVER_ERROR, FAILED),
    }
}

async fn look_face(State(app): State<Arc<App>>) -> Response {
    let read = tokio::task::spawn_blocking(move || crate::look::folder_of(&app.options).as_deref().and_then(crate::look::face)).await;
    match read {
        Ok(Some((bytes, content_type))) => {
            ([(header::CONTENT_TYPE, content_type), (header::CACHE_CONTROL, "no-cache"), (header::X_CONTENT_TYPE_OPTIONS, "nosniff")], bytes).into_response()
        }
        _ => plain(StatusCode::NOT_FOUND, "She has no face on this node."),
    }
}

/// A rig sends her look to a node that has no Castle of its own. Not in the contract.
async fn put_look(State(app): State<Arc<App>>, body: Bytes) -> Response {
    if app.options.castle_folder.is_some() {
        return problem(StatusCode::CONFLICT, "This node follows the Castle on its own machine, so it takes no pushed look.");
    }
    match tokio::task::spawn_blocking(move || crate::look::store(&app.options.data_folder, &body)).await {
        Ok(Ok(stored)) => Json(json!({ "name": stored.name, "theme": stored.theme, "face": stored.face, "wallpaper": stored.wallpaper })).into_response(),
        Ok(Err(error)) => problem(StatusCode::BAD_REQUEST, error),
        Err(_) => plain(StatusCode::INTERNAL_SERVER_ERROR, FAILED),
    }
}

async fn session_transcript(State(app): State<Arc<App>>, Path(id): Path<String>, RawQuery(query): RawQuery) -> Response {
    if !is_session_id(&id) {
        return plain(StatusCode::BAD_REQUEST, "That is not a session id.");
    }
    let offset = match query_value(&query, "offset").map(|v| v.parse::<u64>()) {
        None => 0,
        Some(Ok(n)) => n,
        Some(Err(_)) => return plain(StatusCode::BAD_REQUEST, "offset must be a whole number, 0 or more."),
    };
    let read = tokio::task::spawn_blocking(move || -> Result<Option<(Vec<u8>, u64)>, String> {
        if !app.sessions.knows(&id)? {
            return Ok(None);
        }
        let file = app.sessions.record_of(&id)?;
        match file {
            Some(file) => crate::transcript::read_from(&file, offset).map(Some).map_err(|e| e.to_string()),
            None => Ok(Some((Vec::new(), 0))), // started, but the CLI has written no record yet
        }
    })
    .await;
    match read {
        Ok(Ok(Some((bytes, size)))) => (
            [(header::CONTENT_TYPE, "application/octet-stream".to_string()), (header::HeaderName::from_static("x-transcript-size"), size.to_string())],
            bytes,
        )
            .into_response(),
        Ok(Ok(None)) => plain(StatusCode::NOT_FOUND, "There is no such session on this node."),
        _ => plain(StatusCode::INTERNAL_SERVER_ERROR, FAILED),
    }
}
