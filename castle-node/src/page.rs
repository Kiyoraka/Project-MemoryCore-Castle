//! The node's own page (contract 9): served without a key, because the files hold no data. All data comes
//! from the other routes, with the key the person types. The host check still applies.
//!
//! The files are built into the program, so the node stays one file. The list is fixed.

use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;

/// (path, content type, bytes). `index.html` is also served at `/`.
pub const FILES: [(&str, &str, &[u8]); 10] = [
    ("/index.html", "text/html; charset=utf-8", include_bytes!("../page/index.html")),
    ("/app.css", "text/css", include_bytes!("../page/app.css")),
    ("/js/app.js", "text/javascript", include_bytes!("../page/js/app.js")),
    ("/js/transcript.js", "text/javascript", include_bytes!("../page/js/transcript.js")),
    ("/js/theme.js", "text/javascript", include_bytes!("../page/js/theme.js")),
    ("/js/machine.js", "text/javascript", include_bytes!("../page/js/machine.js")),
    ("/js/castle.js", "text/javascript", include_bytes!("../page/js/castle.js")),
    ("/vendor/xterm.js", "text/javascript", include_bytes!("../page/vendor/xterm.js")),
    ("/vendor/xterm.css", "text/css", include_bytes!("../page/vendor/xterm.css")),
    ("/vendor/addon-fit.js", "text/javascript", include_bytes!("../page/vendor/addon-fit.js")),
];

/// Only this node's own files and its own routes; a frame only by itself or by a Tauri page.
pub const CONTENT_SECURITY_POLICY: &str = "default-src 'self'; connect-src 'self'; img-src 'self' data:; style-src 'self'; script-src 'self'; \
frame-ancestors 'self' http://tauri.localhost https://tauri.localhost; base-uri 'none'; form-action 'none'";

fn file(content_type: &'static str, bytes: &'static [u8]) -> Response {
    let mut response = (StatusCode::OK, bytes).into_response();
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    headers.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(CONTENT_SECURITY_POLICY));
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    response
}

/// One anonymous GET route for each file.
pub fn routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    let mut router = Router::new().route("/", get(|| async { file(FILES[0].1, FILES[0].2) }));
    for (path, content_type, bytes) in FILES {
        router = router.route(path, get(move || async move { file(content_type, bytes) }));
    }
    router
}
