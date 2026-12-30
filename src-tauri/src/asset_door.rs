//! Who may read files through Castle's own file address (`asset.localhost`, on a Mac `asset://localhost`).
//!
//! Castle's pages show the member's pictures, songs and videos by that address, and the memory folder is open to it.
//! Tauri answers it in **every** window and lets the page a window began with read the answer. In a BROWSER tab, a
//! sign-in pop-up or a service's own page, that page is a website: it could read any file of the memory folder whose
//! place it knew or guessed. So Castle answers the address itself, and only to windows that hold its own pages:
//!
//! - the window is known by its label. Those named in the capabilities are Castle's; every other label, also one added
//!   next year, is a website's and gets 403 whatever it asks, so it cannot even learn whether a file is there
//! - only a page at Castle's own address may read an answer. A pack's sealed frame may show a picture, as before, and
//!   not read it
//! - which files may be opened at all is still the asset scope's word

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use tauri::http::{header, HeaderMap, Method, Request, Response, StatusCode};
use tauri::path::SafePathBuf;
use tauri::utils::mime_type::MimeType;
use tauri::{Manager, Runtime, UriSchemeContext, UriSchemeResponder};

/// The windows that hold Castle's own pages, as the capabilities name them (a `*` at the end: any that begins so).
const OWN_WINDOWS: [&str; 7] = ["main", "room-*", "world-*", "worldsmith-overlay", "browser-ui", "browser-out-*", "browser-ghost-*"];

/// The most one answer to a part carries; the page asks for the next part by itself.
const PART_MAX: u64 = 1000 * 1024;

/// Whether this window holds Castle's own pages, and no website. Pure.
pub fn is_own_window(label: &str) -> bool {
    OWN_WINDOWS.iter().any(|own| own.strip_suffix('*').map_or(*own == label, |front| label.len() > front.len() && label.starts_with(front)))
}

/// Whether a page at this origin is Castle's own. Pure.
fn is_own_origin(origin: &str) -> bool {
    let dev = |rest: &str| cfg!(debug_assertions) && !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit());
    matches!(origin, "http://tauri.localhost" | "https://tauri.localhost" | "tauri://localhost") || origin.strip_prefix("http://localhost:").is_some_and(dev)
}

/// The one part a `Range` header asks for, both ends counted. `Ok(None)` for a header that is answered with the whole
/// file (several parts, or none that is understood); `Err` for a part outside the file. Pure.
fn part_of(range: &str, len: u64) -> Result<Option<(u64, u64)>, ()> {
    let Some((from, to)) = range.trim().strip_prefix("bytes=").filter(|r| !r.contains(',')).and_then(|r| r.split_once('-')) else { return Ok(None) };
    let (start, end) = match (from.trim().parse::<u64>(), to.trim().parse::<u64>()) {
        (Ok(start), Ok(end)) if start <= end => (start, end.min(len.saturating_sub(1))),
        (Ok(start), Err(_)) if to.trim().is_empty() => (start, len.saturating_sub(1)),
        // the last so many
        (Err(_), Ok(last)) if from.trim().is_empty() && last > 0 => (len.saturating_sub(last), len.saturating_sub(1)),
        _ => return Ok(None),
    };
    if start >= len {
        return Err(());
    }
    Ok(Some((start, end.min(start + PART_MAX - 1))))
}

fn plain(status: StatusCode) -> Response<Vec<u8>> {
    let mut answer = Response::new(Vec::new());
    *answer.status_mut() = status;
    answer
}

/// The file, or the part of it that was asked for.
fn read(path: &Path, address: &str, method: &Method, headers: &HeaderMap) -> std::io::Result<Response<Vec<u8>>> {
    let mut file = std::fs::File::open(path)?;
    let len = file.metadata()?.len();
    let mut first = Vec::new();
    (&mut file).take(8192).read_to_end(&mut first)?;
    let kind = MimeType::parse(&first, address);
    let asked = headers.get(header::RANGE).and_then(|r| r.to_str().ok()).map_or(Ok(None), |r| part_of(r, len));
    let answer = Response::builder().header(header::CONTENT_TYPE, kind).header(header::ACCEPT_RANGES, "bytes");
    let answer = match asked {
        Err(()) => Response::builder().status(StatusCode::RANGE_NOT_SATISFIABLE).header(header::CONTENT_RANGE, format!("bytes */{len}")).body(Vec::new()),
        Ok(Some((start, end))) => {
            let mut body = Vec::with_capacity((end + 1 - start) as usize);
            file.seek(SeekFrom::Start(start))?;
            file.take(end + 1 - start).read_to_end(&mut body)?;
            answer
                .status(StatusCode::PARTIAL_CONTENT)
                .header(header::CONTENT_RANGE, format!("bytes {start}-{end}/{len}"))
                .header(header::CONTENT_LENGTH, body.len())
                .header(header::ACCESS_CONTROL_EXPOSE_HEADERS, "content-range")
                .body(body)
        }
        Ok(None) if method == Method::HEAD => answer.header(header::CONTENT_LENGTH, len).body(Vec::new()),
        Ok(None) => {
            file.read_to_end(&mut first)?;
            answer.header(header::CONTENT_LENGTH, first.len()).body(first)
        }
    };
    answer.map_err(std::io::Error::other)
}

/// The whole answer to one request, but for who asked.
fn answer(request: &Request<Vec<u8>>, allowed: impl Fn(&Path) -> bool) -> Response<Vec<u8>> {
    let asked = request.uri().path();
    let path = crate::downloads::percent_decode(asked.strip_prefix('/').unwrap_or(asked));
    let mut out = match SafePathBuf::new(path.clone().into()) {
        Ok(safe) if allowed(safe.as_ref()) => read(safe.as_ref(), &path, request.method(), request.headers()).unwrap_or_else(|e| {
            plain(match e.kind() {
                std::io::ErrorKind::NotFound => StatusCode::NOT_FOUND,
                std::io::ErrorKind::PermissionDenied => StatusCode::FORBIDDEN,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            })
        }),
        _ => plain(StatusCode::FORBIDDEN),
    };
    if let Some(origin) = request.headers().get(header::ORIGIN).filter(|o| o.to_str().is_ok_and(is_own_origin)) {
        out.headers_mut().insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin.clone());
        out.headers_mut().insert(header::VARY, header::HeaderValue::from_static("Origin"));
    }
    out
}

/// The `asset` address, in place of Tauri's own.
pub fn protocol<R: Runtime>(ctx: UriSchemeContext<'_, R>, request: Request<Vec<u8>>, responder: UriSchemeResponder) {
    if !is_own_window(ctx.webview_label()) {
        return responder.respond(plain(StatusCode::FORBIDDEN));
    }
    let scope = ctx.app_handle().asset_protocol_scope();
    tauri::async_runtime::spawn_blocking(move || responder.respond(answer(&request, |path| scope.is_allowed(path))));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(path: &Path, headers: &[(&str, &str)]) -> Request<Vec<u8>> {
        let place: String = path.display().to_string().bytes().map(|b| format!("%{b:02X}")).collect();
        headers.iter().fold(Request::builder().uri(format!("http://asset.localhost/{place}")), |r, (k, v)| r.header(*k, *v)).body(Vec::new()).unwrap()
    }

    fn file(name: &str, body: &[u8]) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("castle-asset-{}-{name}", std::process::id()));
        std::fs::write(&path, body).unwrap();
        path
    }

    #[test]
    fn every_window_of_castles_own_is_answered_and_no_websites() {
        // the capabilities say which windows are Castle's: the two lists are the same
        let mut named: Vec<String> = Vec::new();
        for text in [include_str!("../capabilities/default.json"), include_str!("../capabilities/browser.json"), include_str!("../capabilities/browser-out.json")] {
            let capability: serde_json::Value = serde_json::from_str(text).unwrap();
            for list in ["windows", "webviews"] {
                named.extend(capability[list].as_array().into_iter().flatten().map(|n| n.as_str().unwrap().to_string()));
            }
        }
        named.sort();
        let mut own: Vec<String> = OWN_WINDOWS.iter().map(|o| o.to_string()).collect();
        own.sort();
        assert_eq!(own, named);
        for label in ["main", "room-studio", "world-1", "worldsmith-overlay", "browser-ui", "browser-out-2", "browser-ghost-7"] {
            assert!(is_own_window(label), "{label}");
        }
        let tab = crate::browser::tab_label(3);
        for label in [tab.as_str(), "browser-popup-1", "ytmusic", "a-window-of-next-year", "", "main2", "Main", "room-", "browser-ui2"] {
            assert!(!is_own_window(label), "{label}");
        }
    }

    #[test]
    fn only_castles_own_page_may_read_an_answer() {
        let path = file("note.md", b"a note");
        for origin in ["http://tauri.localhost", "https://tauri.localhost", "tauri://localhost", "http://localhost:5173"] {
            let got = answer(&ask(&path, &[("origin", origin)]), |_| true);
            assert_eq!(got.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN], origin);
        }
        for origin in ["https://example.com", "null", "http://tauri.localhost.example.com", "http://localhost", "http://localhost:80@example.com", "http://castlepack.localhost"] {
            let got = answer(&ask(&path, &[("origin", origin)]), |_| true);
            assert!(!got.headers().contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN), "{origin}");
        }
        assert!(!answer(&ask(&path, &[]), |_| true).headers().contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn the_file_comes_whole_or_in_the_part_that_was_asked_for() {
        // its kind is read from its first bytes, as a song has them
        let body: Vec<u8> = b"ID3".iter().copied().chain((3..20_000u32).map(|n| (n % 251) as u8)).collect();
        let path = file("a song #1.mp3", &body);
        let whole = answer(&ask(&path, &[]), |_| true);
        assert_eq!((whole.status(), whole.body() == &body, whole.headers()[header::CONTENT_TYPE].to_str().unwrap()), (StatusCode::OK, true, "audio/mpeg"));
        let part = answer(&ask(&path, &[("range", "bytes=10000-10009")]), |_| true);
        assert_eq!((part.status(), part.body().as_slice()), (StatusCode::PARTIAL_CONTENT, &body[10_000..10_010]));
        assert_eq!(part.headers()[header::CONTENT_RANGE], "bytes 10000-10009/20000");
        assert_eq!(answer(&ask(&path, &[("range", "bytes=30000-")]), |_| true).status(), StatusCode::RANGE_NOT_SATISFIABLE);
        assert_eq!(answer(&ask(&path, &[]), |_| false).status(), StatusCode::FORBIDDEN, "the scope still has its word");
        assert_eq!(answer(&ask(&path.with_extension("gone"), &[]), |_| true).status(), StatusCode::NOT_FOUND);
        assert_eq!(answer(&ask(&path.join("..").join("x"), &[]), |_| true).status(), StatusCode::FORBIDDEN, "no way up");
        let empty = file("empty.txt", b"");
        assert_eq!(answer(&ask(&empty, &[("range", "bytes=0-")]), |_| true).status(), StatusCode::RANGE_NOT_SATISFIABLE);
        assert_eq!(answer(&ask(&empty, &[]), |_| true).status(), StatusCode::OK);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(empty).unwrap();
    }

    #[test]
    fn a_part_is_read_as_the_engines_ask_for_it() {
        assert_eq!(part_of("bytes=0-", 100), Ok(Some((0, 99))));
        assert_eq!(part_of("bytes=5-7", 100), Ok(Some((5, 7))));
        assert_eq!(part_of("bytes=-10", 100), Ok(Some((90, 99))));
        assert_eq!(part_of("bytes=90-500", 100), Ok(Some((90, 99))));
        assert_eq!(part_of("bytes=0-", 9 * PART_MAX), Ok(Some((0, PART_MAX - 1))), "a long video in steps");
        assert_eq!(part_of("bytes=100-", 100), Err(()));
        for whole in ["bytes=0-1,5-6", "items=0-1", "bytes=x-y", "bytes=7-5", "bytes=-0", ""] {
            assert_eq!(part_of(whole, 100), Ok(None), "{whole}");
        }
    }
}
