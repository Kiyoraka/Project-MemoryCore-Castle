//! The Spiral Library: Kiyo's published books on the Portfolio, pulled only by Castle, read-only.
//!   GET  {portfolio}/api/public/library            shelves and their Public book cards
//!   GET  {portfolio}/api/member/read/{ref}         a signed-in member (their purchases, or an
//!                                                  approved Foundation member: every priced book)
//!   GET  {portfolio}/api/public/library/read/{ref} anyone else: a free book, or a priced one's preview
//! Nothing is written to the Portfolio. A book read whole may be kept in My books (spiral_keep).

use serde::Serialize;
use serde_json::Value;
use std::time::Duration;

/// Where the Portfolio keeps the books' covers (each card's `coverUrl`). The page shows them as
/// plain images, so this host must be in `img-src` of `app.security.csp` in tauri.conf.json - a
/// test below fails when the two drift apart (issue 45: the covers were blocked).
#[cfg_attr(not(test), allow(dead_code))]
pub const COVER_HOST: &str = "https://afif-pms.sgp1.digitaloceanspaces.com";

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpiralShelf {
    pub key: String,
    pub label: String,
    pub blurb: String,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpiralCard {
    #[serde(rename = "ref")]
    pub reference: String,
    pub shelf: String,
    pub title: String,
    pub subtitle: String,
    pub summary: String,
    pub cover_url: String,
    pub word_count: u64,
    pub reading_minutes: u64,
    pub free: bool,
    pub price_cents: u64,
    pub currency: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpiralRoom {
    pub shelves: Vec<SpiralShelf>,
    pub books: Vec<SpiralCard>,
    /// a member's token was used for reading (signed in with the Library card)
    pub signed_in: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpiralBook {
    #[serde(rename = "ref")]
    pub reference: String,
    pub title: String,
    pub subtitle: String,
    pub body: String,
    /// only part of the book (a priced book read by someone who does not own it)
    pub preview: bool,
    pub owned: bool,
    pub free: bool,
    /// a free book that asks the reader to sign in for the rest
    pub join_to_read: bool,
    pub word_count: u64,
    pub preview_words: u64,
    /// the edition (the Portfolio's updatedAt), kept beside a book taken into My books
    pub updated_at: String,
}

fn text(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}
fn number(v: &Value, key: &str) -> u64 {
    v.get(key).and_then(Value::as_u64).unwrap_or(0)
}
fn flag(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// The room's answer mapped to what Castle shows. Pure, tested.
pub fn room_of(answer: &Value, signed_in: bool) -> SpiralRoom {
    let list = |k: &str| answer.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
    SpiralRoom {
        shelves: list("shelves").iter().map(|s| SpiralShelf { key: text(s, "key"), label: text(s, "label"), blurb: text(s, "blurb"), color: text(s, "color") }).collect(),
        books: list("books")
            .iter()
            .filter(|b| !text(b, "ref").is_empty())
            .map(|b| SpiralCard {
                reference: text(b, "ref"),
                shelf: text(b, "shelf"),
                title: text(b, "title"),
                subtitle: text(b, "subtitle"),
                summary: text(b, "summary"),
                cover_url: text(b, "coverUrl"),
                word_count: number(b, "wordCount"),
                reading_minutes: number(b, "readingMinutes"),
                free: flag(b, "free"),
                price_cents: number(b, "priceCents"),
                currency: text(b, "currency"),
            })
            .collect(),
        signed_in,
    }
}

/// A book's answer mapped to what Castle shows. Pure, tested.
pub fn book_of(answer: &Value) -> SpiralBook {
    SpiralBook {
        reference: text(answer, "ref"),
        title: text(answer, "title"),
        subtitle: text(answer, "subtitle"),
        body: text(answer, "body"),
        preview: flag(answer, "preview"),
        owned: flag(answer, "owned"),
        free: flag(answer, "free"),
        join_to_read: flag(answer, "joinToRead"),
        word_count: number(answer, "wordCount"),
        preview_words: number(answer, "previewWords"),
        updated_at: text(answer, "updatedAt"),
    }
}

/// The TECH TREE (Knowledge as Currency, Stage 2): every book with its price in points, the books
/// it needs first and where this member stands with it. The maker is whoever the Portfolio says;
/// Castle never assumes one (many rulers publish here from Stage 4 on).
#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TechTree {
    /// the Portfolio's Research switch; off = the tree shows, RESEARCH waits
    pub research_open: bool,
    /// the card's balance; None when signed out or not said
    pub balance: Option<i64>,
    pub signed_in: bool,
    pub books: Vec<TreeBook>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeBook {
    #[serde(rename = "ref")]
    pub reference: String,
    pub shelf: String,
    pub title: String,
    pub subtitle: String,
    pub cover_url: String,
    pub word_count: u64,
    pub reading_minutes: u64,
    /// None = not priced yet (not in the tree), 0 = free
    pub points_price: Option<i64>,
    pub requires: Vec<String>,
    /// free | owned | available | locked | unpriced | signin
    pub state: String,
    pub waiting_for: Vec<String>,
}

const TREE_STATES: [&str; 5] = ["free", "owned", "available", "locked", "unpriced"];

fn refs(v: &Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).filter(|r| !r.trim().is_empty()).map(str::to_string).collect())
        .unwrap_or_default()
}

/// The tree's answer mapped to what Castle shows. Signed in: the member's own tree, its states as
/// the Portfolio says (an unknown state reads as locked, never as researchable). Signed out: the
/// public library, every book shown but none researchable. Pure, tested.
pub fn tree_of(answer: &Value, signed_in: bool) -> TechTree {
    let books = answer.get("books").and_then(Value::as_array).cloned().unwrap_or_default();
    TechTree {
        research_open: signed_in && flag(answer, "researchOpen"),
        balance: if signed_in { answer.get("balance").and_then(Value::as_i64) } else { None },
        signed_in,
        books: books
            .iter()
            .filter(|b| !text(b, "ref").is_empty())
            .map(|b| {
                let points_price = b.get("pointsPrice").and_then(Value::as_i64).filter(|p| *p >= 0);
                let said = text(b, "state");
                let state = if !signed_in {
                    "signin".to_string()
                } else if points_price.is_none() && said != "owned" && said != "free" {
                    "unpriced".to_string()
                } else if TREE_STATES.contains(&said.as_str()) {
                    said
                } else {
                    "locked".to_string()
                };
                TreeBook {
                    reference: text(b, "ref"),
                    shelf: text(b, "shelf"),
                    title: text(b, "title"),
                    subtitle: text(b, "subtitle"),
                    cover_url: text(b, "coverUrl"),
                    word_count: number(b, "wordCount"),
                    reading_minutes: number(b, "readingMinutes"),
                    points_price,
                    requires: refs(b, "requires"),
                    waiting_for: if state == "locked" { refs(b, "waitingFor") } else { Vec::new() },
                    state,
                }
            })
            .collect(),
    }
}

/// The shelf a kept book sits on in My books: the ref's first part ("architecture/books/keys" ->
/// "architecture"), or "general" for a ref with no shelf. Pure, tested.
pub fn shelf_of(reference: &str) -> String {
    let parts: Vec<&str> = reference.split('/').filter(|s| !s.is_empty()).collect();
    crate::library_db::shelf_slug(if parts.len() > 1 { parts[0] } else { "" })
}

/// Only a book read whole may be kept; a preview never is. Pure, tested.
pub fn may_keep(book: &SpiralBook) -> Result<(), String> {
    if book.preview {
        return Err("Only a whole book can be kept. This is a preview.".to_string());
    }
    if book.body.trim().is_empty() {
        return Err("That book came back empty, so nothing was kept.".to_string());
    }
    Ok(())
}

/// A book's ref as a URL path: each segment percent-encoded, the slashes kept. Pure, tested.
pub fn ref_path(reference: &str) -> String {
    reference
        .split('/')
        .filter(|s| !s.is_empty() && *s != "." && *s != "..")
        .map(|s| {
            s.bytes()
                .map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("MemoryCoreCastle")
        .build()
        .map_err(|_| "The Spiral Library could not be reached.".to_string())
}

fn get(url: &str, token: Option<&str>) -> Result<Value, String> {
    let mut request = client()?.get(url);
    if let Some(token) = token {
        request = request.bearer_auth(token);
    }
    let answer = request.send().map_err(|_| "The Spiral Library could not be reached. Check the connection and try Refresh.".to_string())?;
    let status = answer.status().as_u16();
    let body: Value = answer.json().unwrap_or(Value::Null);
    if !(200..300).contains(&status) {
        let said = body.get("error").and_then(Value::as_str).unwrap_or("the library refused the request");
        return Err(format!("The Spiral Library said: {}", said.chars().take(200).collect::<String>()));
    }
    Ok(body)
}

fn member_token() -> Option<String> {
    crate::key::load("member")
}

#[tauri::command]
pub async fn spiral_room(store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<SpiralRoom, String> {
    crate::rooms::need(&store, "library")?;
    tauri::async_runtime::spawn_blocking(|| {
        let base = crate::signin::portfolio();
        let answer = get(&format!("{base}/api/public/library"), None)?;
        Ok(room_of(&answer, member_token().is_some()))
    })
    .await
    .map_err(|_| "The Spiral Library could not finish.".to_string())?
}

/// The TECH TREE: the member's own (with the sign-in) or the public library's prices and needs.
#[tauri::command]
pub async fn spiral_tree(store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<TechTree, String> {
    crate::rooms::need(&store, "library")?;
    tauri::async_runtime::spawn_blocking(|| {
        let base = crate::signin::portfolio();
        // the member's own tree; a sign-in that ran out (or any refusal) shows the public tree
        // with "sign in to research", never an empty board
        if let Some(token) = member_token() {
            if let Ok(answer) = get(&format!("{base}/api/member/library/tree"), Some(&token)) {
                return Ok(tree_of(&answer, true));
            }
        }
        Ok(tree_of(&get(&format!("{base}/api/public/library"), None)?, false))
    })
    .await
    .map_err(|_| "The tech tree could not finish.".to_string())?
}

/// One book from the Portfolio: whole for a member who may read it, else what a guest may read.
fn fetch(reference: &str) -> Result<SpiralBook, String> {
    let base = crate::signin::portfolio();
    let path = ref_path(reference);
    if path.is_empty() {
        return Err("That is not a book of the Spiral Library.".to_string());
    }
    let answer = match member_token() {
        Some(token) => get(&format!("{base}/api/member/read/{path}"), Some(&token)).or_else(|_| get(&format!("{base}/api/public/library/read/{path}"), None))?,
        None => get(&format!("{base}/api/public/library/read/{path}"), None)?,
    };
    Ok(book_of(&answer))
}

/// One book: whole for a member who may read it, else what a guest may read.
#[tauri::command]
pub async fn spiral_read(reference: String, store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<SpiralBook, String> {
    crate::rooms::need(&store, "library")?;
    tauri::async_runtime::spawn_blocking(move || fetch(&reference)).await.map_err(|_| "The Spiral Library could not finish.".to_string())?
}

/// Keep a Spiral book in My books. The book is read again here, on the Portfolio's word (never
/// on what the screen holds), and only a whole read is copied; keeping it again updates the copy.
#[tauri::command]
pub async fn spiral_keep(reference: String, store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<Vec<crate::library_db::Book>, String> {
    let memory = crate::library_db::memory_of(&store)?;
    tauri::async_runtime::spawn_blocking(move || {
        let book = fetch(&reference)?;
        may_keep(&book)?;
        let origin = if book.reference.is_empty() { reference.clone() } else { book.reference.clone() };
        let title = if book.title.trim().is_empty() { origin.rsplit('/').next().unwrap_or("Book").to_string() } else { book.title.clone() };
        let mut conn = crate::library_db::open_at(&memory)?;
        crate::library_db::keep_from(&mut conn, &shelf_of(&origin), &title, &book.body, &origin, &book.updated_at)?;
        crate::library_db::books(&mut conn)
    })
    .await
    .map_err(|_| "The Spiral Library could not finish.".to_string())?
}

/// What a research answers: the card's balance after the spend, and My books with the book in it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Researched {
    pub balance: Option<i64>,
    pub books: Vec<crate::library_db::Book>,
}

/// One research on the Portfolio: the points are spent there, once, by the server alone. Answers
/// the balance after it. Castle never sends it twice on its own.
pub fn research_post(base: &str, token: &str, reference: &str) -> Result<Option<i64>, String> {
    let path = ref_path(reference);
    if path.is_empty() {
        return Err("That is not a book of the tech tree.".to_string());
    }
    let answer = client()?
        .post(format!("{base}/api/member/library/research/{path}"))
        .bearer_auth(token)
        .send()
        .map_err(|_| "The Portfolio could not be reached. Check the connection and try again.".to_string())?;
    let status = answer.status().as_u16();
    let body: Value = answer.json().unwrap_or(Value::Null);
    let said = || body.get("error").and_then(Value::as_str).map(|s| s.chars().take(200).collect::<String>());
    match status {
        200..=299 => Ok(body.get("balance").and_then(Value::as_i64)),
        401 => Err("Your sign-in has run out - sign in again.".to_string()),
        404 => Err("That book is not in the library any more.".to_string()),
        409 => Err(said().unwrap_or_else(|| "That book cannot be researched just now.".to_string())),
        _ => Err(said().unwrap_or_else(|| format!("The research did not go through ({status}) - please try again."))),
    }
}

/// The member's whole book, read with byte progress (received, total; total 0 when unknown).
pub fn read_with_progress(base: &str, token: &str, reference: &str, progress: impl Fn(u64, u64)) -> Result<SpiralBook, String> {
    use std::io::Read;
    let mut answer = client()?
        .get(format!("{base}/api/member/read/{}", ref_path(reference)))
        .bearer_auth(token)
        .send()
        .map_err(|_| "The book could not be downloaded. Check the connection and try again.".to_string())?;
    if !answer.status().is_success() {
        return Err(format!("The book could not be downloaded ({}).", answer.status().as_u16()));
    }
    let total = answer.content_length().unwrap_or(0);
    let mut bytes = Vec::with_capacity(total as usize);
    let mut chunk = [0u8; 16 * 1024];
    progress(0, total);
    loop {
        let n = answer.read(&mut chunk).map_err(|_| "The download stopped. Please try again.".to_string())?;
        if n == 0 {
            break;
        }
        bytes.extend_from_slice(&chunk[..n]);
        progress(bytes.len() as u64, total.max(bytes.len() as u64));
    }
    let value: Value = serde_json::from_slice(&bytes).map_err(|_| "The book came back in a shape Castle cannot read.".to_string())?;
    Ok(book_of(&value))
}

/// RESEARCH: spend the points on the Portfolio, then download the book into My books with its
/// progress (`library-research-progress` { ref, received, total }). A book researched but not yet
/// kept (the download failed) is the member's already: Add to My books keeps it later.
#[tauri::command]
pub async fn spiral_research(app: tauri::AppHandle, reference: String, store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<Researched, String> {
    crate::rooms::need(&store, "library")?;
    let memory = crate::library_db::memory_of(&store)?;
    tauri::async_runtime::spawn_blocking(move || {
        use tauri::Emitter;
        let token = member_token().ok_or_else(|| "Sign in with your Library card first.".to_string())?;
        let base = crate::signin::portfolio();
        let balance = research_post(&base, &token, &reference)?;
        let book = read_with_progress(&base, &token, &reference, |received, total| {
            let _ = app.emit("library-research-progress", serde_json::json!({ "ref": reference, "received": received, "total": total }));
        })
        .map_err(|_| "The book is yours now, but its download did not finish. Use Add to My books in the Spiral Library to keep it.".to_string())?;
        may_keep(&book)?;
        let origin = if book.reference.is_empty() { reference.clone() } else { book.reference.clone() };
        let title = if book.title.trim().is_empty() { origin.rsplit('/').next().unwrap_or("Book").to_string() } else { book.title.clone() };
        let mut conn = crate::library_db::open_at(&memory)?;
        crate::library_db::keep_from(&mut conn, &shelf_of(&origin), &title, &book.body, &origin, &book.updated_at)?;
        Ok(Researched { balance, books: crate::library_db::books(&mut conn)? })
    })
    .await
    .map_err(|_| "The research could not finish.".to_string())?
}

/// Every Spiral book in My books: ref -> the edition kept.
#[tauri::command]
pub async fn spiral_kept(store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<std::collections::BTreeMap<String, String>, String> {
    let memory = crate::library_db::memory_of(&store)?;
    tauri::async_runtime::spawn_blocking(move || Ok(crate::library_db::kept_origins(&mut crate::library_db::open_at(&memory)?)?.into_iter().collect()))
        .await
        .map_err(|_| "The Spiral Library could not finish.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cover_host_is_allowed_to_show_images_and_nothing_wider() {
        let conf: Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let csp = conf["app"]["security"]["csp"].as_str().unwrap();
        let img = csp.split(';').map(str::trim).find(|d| d.starts_with("img-src")).unwrap();
        let sources: Vec<&str> = img.split_whitespace().skip(1).collect();
        assert!(sources.contains(&COVER_HOST), "the covers' host is missing from img-src: {img}");
        assert!(!sources.contains(&"https:") && !sources.contains(&"*"), "img-src stays narrow: {img}");
    }

    #[test]
    fn the_room_maps_shelves_and_public_cards() {
        let answer = serde_json::json!({
            "shelves": [{ "key": "pattern", "label": "Patterns", "blurb": "ways that work", "color": "#88f", "bookCount": 1 }],
            "books": [
                { "ref": "pattern/keys.md", "shelf": "pattern", "title": "Keys", "subtitle": "s", "summary": "why", "coverUrl": "https://x/c.png", "wordCount": 1200, "readingMinutes": 6, "free": false, "priceCents": 300, "currency": "usd" },
                { "title": "no ref" }
            ],
            "storeOpen": true
        });
        let room = room_of(&answer, true);
        assert_eq!(room.shelves[0].label, "Patterns");
        assert_eq!(room.books.len(), 1, "a card without a ref is left out");
        assert_eq!((room.books[0].reference.as_str(), room.books[0].price_cents, room.books[0].free), ("pattern/keys.md", 300, false));
        assert!(room.signed_in);
    }

    #[test]
    fn a_book_says_when_it_is_only_a_preview() {
        let b = book_of(&serde_json::json!({ "ref": "a.md", "title": "A", "body": "first part", "preview": true, "owned": false, "free": false, "wordCount": 1000, "previewWords": 100 }));
        assert!(b.preview && !b.owned);
        assert_eq!((b.word_count, b.preview_words), (1000, 100));
    }

    #[test]
    fn a_kept_book_sits_on_its_refs_first_shelf() {
        assert_eq!(shelf_of("architecture/books/keys"), "architecture");
        assert_eq!(shelf_of("keys.md"), "general");
        assert_eq!(shelf_of(""), "general");
    }

    #[test]
    fn a_preview_is_never_kept() {
        let mut b = book_of(&serde_json::json!({ "ref": "a/b", "title": "B", "body": "first part", "preview": true, "updatedAt": "2026-11-15T10:00:00Z" }));
        assert_eq!(b.updated_at, "2026-11-15T10:00:00Z");
        assert!(may_keep(&b).unwrap_err().contains("preview"));
        b.preview = false;
        assert!(may_keep(&b).is_ok());
        b.body = "  ".to_string();
        assert!(may_keep(&b).is_err(), "an empty body is not kept");
    }

    #[test]
    fn a_ref_keeps_its_slashes_and_nothing_climbs_out() {
        assert_eq!(ref_path("pattern/ai agent keys.md"), "pattern/ai%20agent%20keys.md");
        assert_eq!(ref_path("../../etc/passwd"), "etc/passwd");
        assert_eq!(ref_path(""), "");
    }

    #[test]
    fn the_tree_keeps_the_portfolios_states_and_never_guesses_one() {
        let answer = serde_json::json!({
            "researchOpen": true, "balance": 834,
            "books": [
                { "ref": "mobile/map", "shelf": "mobile", "title": "The map", "pointsPrice": 0, "requires": [], "state": "free" },
                { "ref": "mobile/doors", "shelf": "mobile", "title": "Doors", "pointsPrice": 100, "requires": ["mobile/map"], "state": "available", "waitingFor": [] },
                { "ref": "mobile/fcm", "shelf": "mobile", "title": "FCM", "pointsPrice": 100, "requires": ["mobile/doors", ""], "state": "locked", "waitingFor": ["mobile/doors"] },
                { "ref": "mobile/new", "shelf": "mobile", "title": "New", "pointsPrice": null, "state": "available" },
                { "ref": "mobile/odd", "shelf": "mobile", "title": "Odd", "pointsPrice": 50, "state": "ruler-only", "waitingFor": ["x"] },
                { "ref": "", "title": "no ref" }
            ]
        });
        let tree = tree_of(&answer, true);
        assert!(tree.research_open && tree.signed_in);
        assert_eq!(tree.balance, Some(834));
        let states: Vec<(&str, &str)> = tree.books.iter().map(|b| (b.reference.as_str(), b.state.as_str())).collect();
        assert_eq!(states, vec![("mobile/map", "free"), ("mobile/doors", "available"), ("mobile/fcm", "locked"), ("mobile/new", "unpriced"), ("mobile/odd", "locked")]);
        assert_eq!(tree.books[2].requires, vec!["mobile/doors"], "an empty ref is dropped");
        assert_eq!(tree.books[2].waiting_for, vec!["mobile/doors"]);
        assert!(tree.books[1].waiting_for.is_empty(), "only a locked book waits");
        assert_eq!((tree.books[0].points_price, tree.books[3].points_price), (Some(0), None));
    }

    #[test]
    fn signed_out_the_tree_shows_but_nothing_is_researchable() {
        let public = serde_json::json!({ "books": [{ "ref": "a", "shelf": "s", "title": "A", "pointsPrice": 100, "requires": ["b"], "researchOpen": true }], "researchOpen": true, "balance": 5 });
        let tree = tree_of(&public, false);
        assert!(!tree.research_open && !tree.signed_in);
        assert_eq!(tree.balance, None);
        assert_eq!(tree.books[0].state, "signin");
        assert_eq!(tree.books[0].requires, vec!["b"]);
        // a released Portfolio without the Stage 2 fields: shown, unpriced, nothing assumed
        let old = tree_of(&serde_json::json!({ "books": [{ "ref": "a", "title": "A", "priceCents": 1000 }] }), true);
        assert_eq!((old.books[0].state.as_str(), old.books[0].points_price, old.research_open), ("unpriced", None, false));
        assert_eq!(tree_of(&Value::Null, true), TechTree { signed_in: true, ..TechTree::default() });
    }

    /// A one-request stand-in Portfolio: answers `status` + `body`, hands back the request it saw.
    fn mock(status: u16, body: &'static str) -> (String, std::thread::JoinHandle<String>) {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 8192];
            let n = stream.read(&mut buf).unwrap();
            let request = String::from_utf8_lossy(&buf[..n]).to_string();
            let reply = format!("HTTP/1.1 {status} X
Content-Type: application/json
Content-Length: {}
Connection: close

{body}", body.len());
            stream.write_all(reply.as_bytes()).unwrap();
            request
        });
        (base, handle)
    }

    #[test]
    fn research_spends_on_the_portfolio_with_the_card_and_answers_the_balance() {
        let (base, seen) = mock(200, r#"{"ref":"mobile/books/doors","state":"owned","spent":100,"balance":734}"#);
        assert_eq!(research_post(&base, "member-jwt", "mobile/books/doors").unwrap(), Some(734));
        let request = seen.join().unwrap();
        assert!(request.starts_with("POST /api/member/library/research/mobile/books/doors "), "the whole ref, slashes and all");
        assert!(request.to_lowercase().contains("authorization: bearer member-jwt"));
        assert!(research_post("http://127.0.0.1:1", "t", "../..").is_err(), "no ref, no call");
    }

    #[test]
    fn research_says_the_portfolios_own_words_when_it_cannot() {
        for (status, body, words) in [
            (409, r#"{"error":"Research \"The map\" first","code":"waits-for:mobile/map"}"#, "Research \"The map\" first"),
            (409, r#"{"error":"This book needs 66 more points"}"#, "This book needs 66 more points"),
            (409, r#"{"error":"Research opens soon - books cannot be researched yet"}"#, "Research opens soon - books cannot be researched yet"),
            (401, "", "Your sign-in has run out - sign in again."),
            (404, r#"{"error":"no such book"}"#, "That book is not in the library any more."),
        ] {
            let (base, seen) = mock(status, body);
            assert_eq!(research_post(&base, "t", "a/b").unwrap_err(), words);
            let _ = seen.join();
        }
    }

    #[test]
    fn the_researched_book_downloads_with_its_progress() {
        let (base, seen) = mock(200, r#"{"ref":"mobile/books/doors","title":"Doors","body":"The whole book.","updatedAt":"2026-11-27T23:00:00"}"#);
        let steps = std::sync::Mutex::new(Vec::new());
        let book = read_with_progress(&base, "member-jwt", "mobile/books/doors", |got, total| steps.lock().unwrap().push((got, total))).unwrap();
        assert!(seen.join().unwrap().starts_with("GET /api/member/read/mobile/books/doors "));
        assert_eq!((book.title.as_str(), book.body.as_str()), ("Doors", "The whole book."));
        let steps = steps.into_inner().unwrap();
        let (last, total) = *steps.last().unwrap();
        assert_eq!(steps.first(), Some(&(0, total)));
        assert!(last == total && total > 0, "the bar ends full: {steps:?}");
        let (base, seen) = mock(403, "{}");
        assert!(read_with_progress(&base, "t", "a", |_, _| {}).is_err());
        let _ = seen.join();
    }
}
