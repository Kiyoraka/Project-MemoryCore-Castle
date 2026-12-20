//! The checks every request passes, in the contract's order (1.1): the host check, then the key.

use std::net::IpAddr;
use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::App;

pub const WRONG_HOST: &str = "This node does not answer for that host name.";

/// Paths whose key may also come as `?access_token=` (contract 1.3): the session stream, which a browser
/// cannot give a header.
const QUERY_KEY_PREFIXES: [&str; 1] = ["/hub"];

/// The host check alone, for the page's files: they need no key (contract 9).
pub async fn host_gate(State(app): State<Arc<App>>, request: Request, next: Next) -> Response {
    if !host_of(&request).is_some_and(|h| host_allowed(&h, &app)) {
        return plain(StatusCode::BAD_REQUEST, WRONG_HOST);
    }
    next.run(request).await
}

fn host_of(request: &Request) -> Option<String> {
    request
        .headers()
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string)
        .or_else(|| request.uri().authority().map(|a| a.as_str().to_string()))
}

pub async fn gate(State(app): State<Arc<App>>, mut request: Request, next: Next) -> Response {
    // 1. Host, before anything else.
    let host = request
        .headers()
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string)
        .or_else(|| request.uri().authority().map(|a| a.as_str().to_string()));
    if !host.is_some_and(|h| host_allowed(&h, &app)) {
        return plain(StatusCode::BAD_REQUEST, WRONG_HOST);
    }

    // 2. The key. No key and a wrong key look the same: 401, no body, no header.
    let key = key_of(request.headers(), request.uri());
    let rig = key.and_then(|k| app.rigs.find(&k, &app.options.rig_key_hashes, app.options.config_rigs_approve));
    match rig {
        Some(rig) => {
            request.extensions_mut().insert(rig);
            next.run(request).await
        }
        None => StatusCode::UNAUTHORIZED.into_response(),
    }
}

/// The key a request presents (1.3): the header, or `?access_token=` on the paths that allow it.
pub fn key_of(headers: &HeaderMap, uri: &axum::http::Uri) -> Option<String> {
    bearer(headers).or_else(|| {
        let lower = uri.path().to_ascii_lowercase();
        if QUERY_KEY_PREFIXES.iter().any(|p| lower.starts_with(p)) {
            query_value(uri.query().unwrap_or(""), "access_token")
        } else {
            None
        }
    })
}

pub fn plain(status: StatusCode, message: impl Into<String>) -> Response {
    (status, [(header::CONTENT_TYPE, "text/plain; charset=utf-8")], message.into()).into_response()
}

/// `Authorization: Bearer <key>`: the word without regard to case, the key trimmed. An empty key is no key.
fn bearer(headers: &HeaderMap) -> Option<String> {
    let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?.trim();
    let (word, key) = value.split_once(char::is_whitespace)?;
    if !word.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let key = key.trim();
    (!key.is_empty()).then(|| key.to_string())
}

fn query_value(query: &str, name: &str) -> Option<String> {
    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// The host part of a Host header: the port is ignored, as are letter case, a trailing dot and `[` `]`.
pub fn host_only(value: &str) -> String {
    let value = value.trim();
    let host = if let Some(inner) = value.strip_prefix('[') {
        inner.split(']').next().unwrap_or("")
    } else if value.matches(':').count() == 1 {
        value.split(':').next().unwrap_or("")
    } else {
        value // no port, or a bare IPv6 address
    };
    host.trim_end_matches('.').to_ascii_lowercase()
}

fn host_allowed(header_value: &str, app: &App) -> bool {
    let host = host_only(header_value);
    if host.is_empty() {
        return false;
    }
    if host == "localhost" || host.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback()) {
        return true;
    }
    app.options.url_hosts().iter().any(|h| host_only(h) == host)
        || app.options.allowed_hosts.iter().any(|h| host_only(h) == host)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_port_case_dot_and_brackets_are_ignored() {
        assert_eq!(host_only("Box.Tail1234.ts.net.:5187"), "box.tail1234.ts.net");
        assert_eq!(host_only("100.64.0.7:5187"), "100.64.0.7");
        assert_eq!(host_only("[::1]:5187"), "::1");
        assert_eq!(host_only("::1"), "::1");
        assert_eq!(host_only("LOCALHOST"), "localhost");
    }

    #[test]
    fn bearer_is_matched_without_case_and_the_key_is_trimmed() {
        let mut h = HeaderMap::new();
        h.insert(header::AUTHORIZATION, "bEaReR   abc  ".parse().unwrap());
        assert_eq!(bearer(&h).as_deref(), Some("abc"));
        h.insert(header::AUTHORIZATION, "Basic abc".parse().unwrap());
        assert_eq!(bearer(&h), None);
        h.insert(header::AUTHORIZATION, "Bearer".parse().unwrap());
        assert_eq!(bearer(&h), None);
    }

    #[test]
    fn the_query_key_is_read_by_name() {
        assert_eq!(query_value("id=7&access_token=k1", "access_token").as_deref(), Some("k1"));
        assert_eq!(query_value("access_token=", "access_token"), None);
        assert_eq!(query_value("token=k1", "access_token"), None);
    }
}
