//! Signing a member in to the MemoryCore Foundation room through their own browser - the
//! standard loopback sign-in for desktop apps (RFC 8252) with PKCE (RFC 7636), as the Portfolio's
//! room contract describes. Nothing is pasted: Castle makes a secret and its fingerprint, listens
//! on 127.0.0.1, opens the Portfolio's /members/desktop page, takes the one-time code back, and
//! trades code + secret for the member's sign-in token. The token lives in Credential Manager
//! ("member") and never reaches the page.

use crate::answer::{self, Within};
use crate::key;
use base64::Engine;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};

/// Where the MemoryCore Foundation room lives (the Portfolio). Built in, so members never type an
/// address. A dev build may point elsewhere with CASTLE_PORTFOLIO (e.g. a local Portfolio).
pub const PORTFOLIO: &str = "https://www.afifmaahi-portfolio.com";
const USER_AGENT: &str = concat!("MemoryCoreCastle/", env!("CARGO_PKG_VERSION"));
const WAIT_FOR_BROWSER: Duration = Duration::from_secs(5 * 60);
/// Set by Cancel while Castle waits for the browser; the wait ends at its next look.
static CANCEL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub const CANCELLED: &str = "The sign-in was cancelled.";

pub fn portfolio() -> String {
    if cfg!(debug_assertions) {
        if let Some(url) = std::env::var("CASTLE_PORTFOLIO").ok().filter(|u| u.starts_with("http")) {
            return url.trim_end_matches('/').to_string();
        }
    }
    PORTFOLIO.to_string()
}

fn b64url(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

fn random(n: usize) -> Result<Vec<u8>, String> {
    let mut buf = vec![0u8; n];
    getrandom::fill(&mut buf).map_err(|_| "The computer could not make a sign-in secret.".to_string())?;
    Ok(buf)
}

/// The PKCE fingerprint of a secret: base64url(SHA-256(verifier)), no padding (43 characters).
pub fn challenge_of(verifier: &str) -> String {
    b64url(&Sha256::digest(verifier.as_bytes()))
}

/// The one-time code from the browser's callback request line, when its state matches ours.
/// `GET /callback?code=abc&state=xyz HTTP/1.1` -> Ok("abc").
pub fn parse_callback(request_line: &str, state: &str) -> Result<String, String> {
    let target = request_line.split_whitespace().nth(1).ok_or("The browser sent something unreadable.")?;
    let query = target.strip_prefix("/callback?").ok_or("That was not the sign-in coming back.")?;
    let mut code = None;
    let mut got_state = None;
    for pair in query.split('&') {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let v = decode(v);
        match k {
            "code" => code = Some(v),
            "state" => got_state = Some(v),
            _ => {}
        }
    }
    if got_state.as_deref() != Some(state) {
        return Err("The sign-in that came back was not the one Castle started - please try again.".into());
    }
    code.filter(|c| !c.is_empty()).ok_or_else(|| "The sign-in came back without its code - please try again.".into())
}

/// %-decoding for the few characters a code or state may carry.
fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 3 <= bytes.len() {
            if let Some(b) = std::str::from_utf8(&bytes[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(if bytes[i] == b'+' { b' ' } else { bytes[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn open_in_browser(url: &str) -> Result<(), String> {
    // explorer.exe silently fails to hand a URL to the default browser once it has a query
    // string with "&" in it (falls back to opening a plain Explorer window instead) - rundll32's
    // FileProtocolHandler is the long-standing reliable way to open a URL on Windows.
    #[cfg(windows)]
    {
        return std::process::Command::new("rundll32.exe")
            .arg("url.dll,FileProtocolHandler")
            .arg(url)
            .spawn()
            .map(|_| ())
            .map_err(|_| "The browser could not be opened.".to_string());
    }
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut command = std::process::Command::new("xdg-open");
    #[cfg(not(windows))]
    return command.arg(url).spawn().map(|_| ()).map_err(|_| "The browser could not be opened.".to_string());
}

const PAGE: &str = "<!doctype html><meta charset=utf-8><title>MemoryCore Castle</title><body style=\"font:16px system-ui;background:#0b1026;color:#e8e6ff;display:grid;place-items:center;height:100vh;margin:0\"><div style=\"text-align:center\"><h2>You are signed in</h2><p>You can close this tab and go back to MemoryCore Castle.</p></div>";

/// Waits for the browser to come back to 127.0.0.1 with the code (at most five minutes).
fn wait_for_code(listener: &TcpListener, state: &str) -> Result<String, String> {
    listener.set_nonblocking(true).map_err(|_| "Castle could not listen for the sign-in.".to_string())?;
    let until = Instant::now() + WAIT_FOR_BROWSER;
    while Instant::now() < until {
        if CANCEL.swap(false, std::sync::atomic::Ordering::SeqCst) {
            return Err(CANCELLED.into());
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                let _ = stream.set_nonblocking(false);
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..n]).to_string();
                let first = request.lines().next().unwrap_or_default().to_string();
                if !first.contains("/callback") {
                    // a browser asking for a favicon or similar: answer and keep waiting
                    let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                    continue;
                }
                let answer = parse_callback(&first, state);
                let body = if answer.is_ok() { PAGE.to_string() } else { PAGE.replace("You are signed in", "Please try again from Castle") };
                let reply = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                let _ = stream.write_all(reply.as_bytes());
                return answer;
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(150)),
            Err(_) => return Err("Castle stopped listening for the sign-in.".into()),
        }
    }
    Err("The sign-in took too long - press Sign in again when you are ready.".into())
}

fn client(timeout: Duration) -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder().user_agent(USER_AGENT).timeout(timeout).build().map_err(|_| "Castle could not reach the internet.".to_string())
}

fn said(body: &str) -> Option<String> {
    serde_json::from_str::<Value>(body).ok()?.get("error")?.as_str().map(str::to_string)
}

/// Trades the one-time code and the secret for the member's sign-in token.
pub fn exchange(base: &str, code: &str, verifier: &str) -> Result<String, String> {
    let answer = client(Duration::from_secs(20))?
        .post(format!("{base}/api/public/members/desktop/token"))
        .json(&serde_json::json!({ "code": code, "verifier": verifier }))
        .send()
        .map_err(|_| "The Portfolio could not be reached. Check the internet connection.".to_string())?;
    let status = answer.status().as_u16();
    let body = answer.text_within(answer::JSON, Duration::from_secs(20)).unwrap_or_default();
    match status {
        200..=299 => serde_json::from_str::<Value>(&body)
            .ok()
            .and_then(|v| v.get("token").and_then(Value::as_str).map(str::to_string))
            .filter(|t| !t.is_empty())
            .ok_or_else(|| "The Portfolio's answer had no sign-in in it.".to_string()),
        403 => Err(said(&body).unwrap_or_else(|| "Your Library card is not active.".into())),
        429 => Err("Too many sign-ins from here - please wait a while and try again.".into()),
        _ => Err(said(&body).unwrap_or_else(|| format!("The sign-in did not work ({status}) - please try again."))),
    }
}

/// The whole browser sign-in; the token is kept in Credential Manager.
pub fn sign_in() -> Result<(), String> {
    let base = portfolio();
    CANCEL.store(false, std::sync::atomic::Ordering::SeqCst);
    let verifier = b64url(&random(32)?);
    let state = b64url(&random(16)?);
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|_| "Castle could not listen for the sign-in.".to_string())?;
    let port = listener.local_addr().map_err(|_| "Castle could not listen for the sign-in.".to_string())?.port();
    let url = format!("{base}/members/desktop?port={port}&state={state}&challenge={}", challenge_of(&verifier));
    open_in_browser(&url)?;
    let code = wait_for_code(&listener, &state)?;
    let token = exchange(&base, &code, &verifier)?;
    key::save("member", &token)
}

/// The member's door, step by step, from the Portfolio.
#[derive(Debug, Clone, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct MemberStatus {
    pub signed_in: bool,
    /// the Library card: "active" | "inactive" | "unknown"
    pub card: String,
    /// NONE | PENDING | APPROVED | REJECTED | REVOKED
    pub foundation: String,
    /// the Foundation display name, else the card name
    pub name: Option<String>,
    /// the room answered /room/me
    pub room_open: bool,
    /// a sign-in that has run out: sign in again
    pub expired: bool,
    /// a plain line when something could not be read
    pub problem: Option<String>,
    /// STUDIO's Marketplace, as /api/member/me says (all false until the Portfolio's doors are live)
    pub marketplace: Marketplace,
    /// the card's whole balance; None when /me carries no points (an older Portfolio)
    pub points: Option<i64>,
    /// where the balance came from, as /me says: known sources first in their order, then any
    /// newer one (spent, received, ...) by name; zero rows are left out
    pub earned: Vec<Earned>,
    /// the member's GitHub link (Knowledge as Currency, Stage 1)
    pub github: GithubLink,
    /// whether the card is a ruler (Stage 4): only a ruler offers paid technology
    pub ruler: Ruler,
    /// the client edition the account belongs to (None: a normal member; entitlement.rs)
    pub edition: Option<String>,
    /// the room ids this card opens (the Portfolio's E.154: every member's, by edition, own ticks or type)
    pub features: Option<Vec<String>>,
    /// civilian | lord | ruler, as the Portfolio says (None from an older Portfolio)
    pub user_type: Option<String>,
}

/// What /me says of ruling (Stage 4, E.150): `how` is founder | score | hand; a ruler by his hand is
/// shown only as "made a ruler by Kiyo" (his rule).
#[derive(Debug, Clone, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Ruler {
    pub is: bool,
    pub how: Option<String>,
    pub score: i64,
    pub needed: i64,
}

/// The card's ruler block, wherever /me carries it (`card.ruler`, or `ruler` at the top).
fn ruler_of(v: &Value) -> Ruler {
    let r = v.pointer("/card/ruler").or_else(|| v.get("ruler")).cloned().unwrap_or(Value::Null);
    Ruler {
        is: r.get("is").and_then(Value::as_bool).unwrap_or(false),
        how: r.get("how").and_then(Value::as_str).filter(|h| ["founder", "score", "hand"].contains(h)).map(str::to_string),
        score: r.get("score").and_then(Value::as_i64).unwrap_or(0),
        needed: r.get("needed").and_then(Value::as_i64).unwrap_or(100),
    }
}

/// One source of points on the card: `source` is /me's key (welcome, stars, forks, pulls, ...).
#[derive(Debug, Clone, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Earned {
    pub source: String,
    pub points: i64,
}

/// What /me says of GitHub: `available` false means the Portfolio has no GitHub app yet (the Link
/// step is hidden); the dates are the Portfolio's own words, shown as they come.
#[derive(Debug, Clone, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct GithubLink {
    pub available: bool,
    pub linked: bool,
    pub login: Option<String>,
    pub linked_at: Option<String>,
    pub last_counted_at: Option<String>,
}

/// The order the Library lists the sources in; a key not named here follows, by name.
const EARNED_ORDER: [&str; 6] = ["welcome", "stars", "forks", "pulls", "purchases", "daily"];

fn earned_of(v: &Value) -> Vec<Earned> {
    let Some(map) = v.get("earned").and_then(Value::as_object) else { return Vec::new() };
    let mut rows: Vec<Earned> = map
        .iter()
        .filter_map(|(k, n)| n.as_i64().filter(|n| *n != 0).map(|points| Earned { source: k.clone(), points }))
        .collect();
    let rank = |s: &str| EARNED_ORDER.iter().position(|k| *k == s).unwrap_or(EARNED_ORDER.len());
    rows.sort_by(|a, b| rank(&a.source).cmp(&rank(&b.source)).then_with(|| a.source.cmp(&b.source)));
    rows
}

fn github_of(v: &Value) -> GithubLink {
    let text = |name: &str| v.pointer(&format!("/github/{name}")).and_then(Value::as_str).filter(|t| !t.trim().is_empty()).map(str::to_string);
    let flag = |name: &str| v.pointer(&format!("/github/{name}")).and_then(Value::as_bool).unwrap_or(false);
    let login = text("login");
    let linked = flag("linked") && login.is_some();
    GithubLink {
        available: flag("available"),
        linked,
        login: login.filter(|_| linked),
        linked_at: text("linkedAt").filter(|_| linked),
        last_counted_at: text("lastCountedAt").filter(|_| linked),
    }
}

/// What the Marketplace lets this member do: `live` shows the tab, `selling` shows Publish (members
/// wait until Kiyo opens it), `connected` means Stripe onboarding is finished.
#[derive(Debug, Clone, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Marketplace {
    pub live: bool,
    pub selling: bool,
    pub connected: bool,
}

/// What /api/member/me says, as the door's steps (pure, tested).
pub fn status_from_me(status: u16, body: &str) -> MemberStatus {
    let mut s = MemberStatus { signed_in: true, card: "unknown".into(), foundation: "NONE".into(), ..MemberStatus::default() };
    match status {
        200..=299 => {
            let v: Value = serde_json::from_str(body).unwrap_or(Value::Null);
            s.card = "active".into();
            s.foundation = v.pointer("/foundation/status").and_then(Value::as_str).unwrap_or("NONE").to_uppercase();
            s.name = v
                .pointer("/foundation/displayName")
                .and_then(Value::as_str)
                .filter(|n| !n.trim().is_empty())
                .or_else(|| v.get("name").and_then(Value::as_str))
                .map(str::to_string);
            let flag = |name: &str| v.pointer(&format!("/marketplace/{name}")).and_then(Value::as_bool).unwrap_or(false);
            s.marketplace = Marketplace { live: flag("live"), selling: flag("live") && flag("selling"), connected: flag("connected") };
            s.points = v.get("points").and_then(Value::as_i64);
            s.earned = earned_of(&v);
            s.github = github_of(&v);
            s.ruler = ruler_of(&v);
            // a client edition's account (the Portfolio's editions contract): at the top, or under card
            let at = |name: &str| v.get(name).filter(|x| !x.is_null()).or_else(|| v.pointer(&format!("/card/{name}")).filter(|x| !x.is_null()));
            s.edition = at("edition").and_then(Value::as_str).map(str::trim).filter(|e| !e.is_empty()).map(str::to_string);
            s.user_type = at("userType").and_then(Value::as_str).map(|t| t.trim().to_lowercase()).filter(|t| !t.is_empty());
            s.features = at("features").and_then(Value::as_array).map(|list| list.iter().filter_map(Value::as_str).map(|f| f.trim().to_lowercase()).filter(|f| !f.is_empty()).collect());
        }
        401 => {
            s.signed_in = false;
            s.expired = true;
        }
        403 => s.card = "inactive".into(),
        _ => s.problem = Some(said(body).unwrap_or_else(|| "The Portfolio could not be read just now.".into())),
    }
    s
}

/// The door's steps from an answer as it was read. A good status whose words could not be read says nothing about
/// the card, so the rooms already kept hold.
fn me_from(status: u16, body: Result<String, answer::Unread>) -> MemberStatus {
    match body {
        Err(_) if (200..300).contains(&status) => status_from_me(0, ""),
        body => status_from_me(status, &body.unwrap_or_default()),
    }
}

/// The member's status now, and the rooms it opens kept for the gate (entitlement.rs), signed in or not.
pub fn member_status_now() -> MemberStatus {
    let s = status_read();
    crate::entitlement::take(&s);
    s
}

fn status_read() -> MemberStatus {
    let Some(token) = key::load("member") else { return MemberStatus { card: "unknown".into(), foundation: "NONE".into(), ..MemberStatus::default() } };
    let base = portfolio();
    let Ok(http) = client(Duration::from_secs(15)) else { return MemberStatus { signed_in: true, problem: Some("Castle could not reach the internet.".into()), ..MemberStatus::default() } };
    let mut s = match http.get(format!("{base}/api/member/me")).bearer_auth(&token).send() {
        Ok(answer) => {
            let status = answer.status().as_u16();
            me_from(status, answer.text_within(answer::JSON, Duration::from_secs(15)))
        }
        Err(_) => MemberStatus { signed_in: true, card: "unknown".into(), foundation: "NONE".into(), problem: Some("The Portfolio could not be reached. Check the internet connection.".into()), ..MemberStatus::default() },
    };
    // any active card enters the Town Square at least (the three rooms, E.159); the room's own /me says
    if s.card == "active" {
        s.room_open = http.get(format!("{base}/api/room/me")).bearer_auth(&token).send().map(|a| a.status().is_success()).unwrap_or(false);
    }
    s
}

#[tauri::command]
pub async fn member_sign_in() -> Result<MemberStatus, String> {
    tauri::async_runtime::spawn_blocking(|| {
        sign_in()?;
        crate::roomalert::forget_name();
        Ok(member_status_now())
    })
    .await
    .map_err(|_| "The sign-in stopped.".to_string())?
}

/// Cancel on the room's door: stops waiting for the browser, so Sign in can start again at once.
#[tauri::command]
pub fn member_sign_in_cancel() {
    CANCEL.store(true, std::sync::atomic::Ordering::SeqCst);
}

#[tauri::command]
pub async fn member_status() -> MemberStatus {
    tauri::async_runtime::spawn_blocking(member_status_now).await.unwrap_or_default()
}

#[tauri::command]
pub fn member_sign_out(store: tauri::State<crate::settings::SettingsStore>) -> Result<(), String> {
    crate::chatroom::forget_files(&store);
    crate::roomalert::forget_name();
    crate::entitlement::forget();
    key::forget("member")
}

const NOT_SIGNED_IN: &str = "Sign in with your Library card first.";

/// The words for a GitHub door's answer that is not a success.
fn github_problem(status: u16, body: &str) -> String {
    match status {
        401 => "Your sign-in has run out - sign in again.".into(),
        403 => said(body).unwrap_or_else(|| "Your Library card is not active.".into()),
        503 => "GitHub linking is not set up yet.".into(),
        429 => "Too many tries - please wait a while and try again.".into(),
        _ => said(body).unwrap_or_else(|| format!("GitHub could not be linked just now ({status}) - please try again.")),
    }
}

/// Where GitHub's sign-in page may live. A dev build may name a stand-in GitHub with
/// CASTLE_GITHUB_WEB (the local Portfolio's GITHUB_WEB_URL); a released Castle opens github.com only.
fn github_web() -> String {
    if cfg!(debug_assertions) {
        if let Some(url) = std::env::var("CASTLE_GITHUB_WEB").ok().filter(|u| u.starts_with("http")) {
            return format!("{}/", url.trim_end_matches('/'));
        }
    }
    "https://github.com/".to_string()
}

/// Asks the Portfolio for GitHub's sign-in page for this member. Only a github.com page is
/// accepted: Castle opens nothing else in the browser. The GitHub token never reaches Castle.
pub fn github_link_url(base: &str, token: &str) -> Result<String, String> {
    github_link_url_on(base, token, &github_web())
}

fn github_link_url_on(base: &str, token: &str, web: &str) -> Result<String, String> {
    let answer = client(Duration::from_secs(20))?
        .post(format!("{base}/api/member/github/link"))
        .bearer_auth(token)
        .send()
        .map_err(|_| "The Portfolio could not be reached. Check the internet connection.".to_string())?;
    let status = answer.status().as_u16();
    let body = answer.text_within(answer::JSON, Duration::from_secs(20)).unwrap_or_default();
    if !(200..=299).contains(&status) {
        return Err(github_problem(status, &body));
    }
    serde_json::from_str::<Value>(&body)
        .ok()
        .and_then(|v| v.get("url").and_then(Value::as_str).map(str::to_string))
        .filter(|u| u.starts_with(web))
        .ok_or_else(|| "The Portfolio's answer had no GitHub sign-in in it.".to_string())
}

/// Removes the member's GitHub link; the answer is the card. Points already written stay.
pub fn github_unlink(base: &str, token: &str) -> Result<MemberStatus, String> {
    let answer = client(Duration::from_secs(20))?
        .delete(format!("{base}/api/member/github"))
        .bearer_auth(token)
        .send()
        .map_err(|_| "The Portfolio could not be reached. Check the internet connection.".to_string())?;
    let status = answer.status().as_u16();
    let body = answer.text_within(answer::JSON, Duration::from_secs(20));
    if !(200..=299).contains(&status) {
        return Err(github_problem(status, &body.unwrap_or_default()));
    }
    Ok(me_from(status, body))
}

/// Link GitHub: GitHub's sign-in opens in the browser; the Library reads the card again when
/// Castle's window gets focus back.
#[tauri::command]
pub async fn member_github_link() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(|| {
        let token = key::load("member").ok_or_else(|| NOT_SIGNED_IN.to_string())?;
        let url = github_link_url(&portfolio(), &token)?;
        open_in_browser(&url)
    })
    .await
    .map_err(|_| "Linking GitHub stopped.".to_string())?
}

#[tauri::command]
pub async fn member_github_unlink() -> Result<MemberStatus, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let token = key::load("member").ok_or_else(|| NOT_SIGNED_IN.to_string())?;
        let mut s = github_unlink(&portfolio(), &token)?;
        // the room's door is read only by member_status; the unlink answer keeps what it knew
        if s.foundation == "APPROVED" {
            s.room_open = member_status_now().room_open;
        }
        Ok(s)
    })
    .await
    .map_err(|_| "Unlinking GitHub stopped.".to_string())?
}

/// One currency's totals of a seller's earnings, in cents (Knowledge as Currency, Stage 3).
#[derive(Debug, Clone, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct CurrencyTotal {
    pub currency: String,
    pub in_cents: i64,
    pub out_cents: i64,
    pub left_cents: i64,
}

/// One sale or refund: what Stripe settled after its fee, or what a refund took back.
#[derive(Debug, Clone, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct EarningRow {
    /// in | out
    pub kind: String,
    /// sale | refund
    pub category: String,
    pub amount_cents: i64,
    pub currency: String,
    /// None = Stripe's fee is not known
    pub fee_cents: Option<i64>,
    pub occurred_on: String,
}

/// A card's OWN earnings, seen only by that card (his word, Nov 28: "only them see their own
/// money"): the main currency's totals, each other currency apart (never added in), and the rows.
#[derive(Debug, Clone, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Earnings {
    pub currency: String,
    pub in_cents: i64,
    pub out_cents: i64,
    pub left_cents: i64,
    pub other: Vec<CurrencyTotal>,
    pub rows: Vec<EarningRow>,
}

fn cents(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

/// What the earnings door says, as Castle shows it (pure, tested).
pub fn earnings_of(v: &Value) -> Earnings {
    let words = |o: &Value, k: &str| o.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
    let list = |k: &str| v.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
    Earnings {
        currency: words(v, "currency"),
        in_cents: cents(v, "inCents"),
        out_cents: cents(v, "outCents"),
        left_cents: cents(v, "leftCents"),
        other: list("other")
            .iter()
            .map(|o| CurrencyTotal { currency: words(o, "currency"), in_cents: cents(o, "inCents"), out_cents: cents(o, "outCents"), left_cents: cents(o, "leftCents") })
            .filter(|o| !o.currency.is_empty())
            .collect(),
        rows: list("rows")
            .iter()
            .map(|r| EarningRow {
                kind: words(r, "kind"),
                category: words(r, "category"),
                amount_cents: cents(r, "amountCents"),
                currency: words(r, "currency"),
                fee_cents: r.get("feeCents").and_then(Value::as_i64),
                occurred_on: words(r, "occurredOn"),
            })
            .collect(),
    }
}

/// The member's own earnings from the Portfolio, with their sign-in.
pub fn earnings_from(base: &str, token: &str) -> Result<Earnings, String> {
    let answer = client(Duration::from_secs(20))?
        .get(format!("{base}/api/member/library/earnings"))
        .bearer_auth(token)
        .send()
        .map_err(|_| "The Portfolio could not be reached. Check the internet connection.".to_string())?;
    let status = answer.status().as_u16();
    let body = answer.text_within(answer::JSON, Duration::from_secs(20));
    match status {
        200..=299 => Ok(earnings_of(&serde_json::from_str::<Value>(&body.map_err(|_| "Your earnings could not be read just now.".to_string())?).unwrap_or(Value::Null))),
        401 => Err("Your sign-in has run out - sign in again.".into()),
        _ => Err(said(&body.unwrap_or_default()).unwrap_or_else(|| format!("Your earnings could not be read just now ({status})."))),
    }
}

#[tauri::command]
pub async fn member_earnings() -> Result<Earnings, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let token = key::load("member").ok_or_else(|| NOT_SIGNED_IN.to_string())?;
        earnings_from(&portfolio(), &token)
    })
    .await
    .map_err(|_| "Reading your earnings stopped.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fingerprint_matches_the_rfc_example() {
        // RFC 7636, appendix B
        assert_eq!(challenge_of("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
        let verifier = b64url(&random(32).unwrap());
        assert_eq!(verifier.len(), 43);
        assert_eq!(challenge_of(&verifier).len(), 43);
    }

    #[test]
    fn cancel_ends_the_wait_for_the_browser_at_once() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        member_sign_in_cancel();
        let started = Instant::now();
        assert_eq!(wait_for_code(&listener, "s").unwrap_err(), CANCELLED);
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn the_callback_gives_the_code_only_with_our_state() {
        assert_eq!(parse_callback("GET /callback?code=abc123&state=s-1 HTTP/1.1", "s-1").unwrap(), "abc123");
        assert_eq!(parse_callback("GET /callback?state=s-1&code=a%2Db HTTP/1.1", "s-1").unwrap(), "a-b");
        assert!(parse_callback("GET /callback?code=abc&state=other HTTP/1.1", "s-1").is_err());
        assert!(parse_callback("GET /callback?state=s-1 HTTP/1.1", "s-1").is_err());
        assert!(parse_callback("GET /favicon.ico HTTP/1.1", "s-1").is_err());
    }

    #[test]
    fn the_door_steps_come_from_the_card() {
        let s = status_from_me(200, r#"{"name":"Rin Hoshino","email":"x@y","foundation":{"status":"PENDING","displayName":"Rin"}}"#);
        assert_eq!((s.card.as_str(), s.foundation.as_str(), s.name.as_deref()), ("active", "PENDING", Some("Rin")));
        assert_eq!(status_from_me(200, r#"{"name":"Rin"}"#).foundation, "NONE");
        assert_eq!(status_from_me(403, r#"{"error":"inactive"}"#).card, "inactive");
        let gone = status_from_me(401, "");
        assert!(gone.expired && !gone.signed_in);
        // the email never comes through
        assert!(!format!("{:?}", status_from_me(200, r#"{"name":"Rin","email":"secret@mail"}"#)).contains("secret@mail"));
        assert_eq!(status_from_me(200, r#"{"name":"Rin"}"#).marketplace, Marketplace::default(), "no Marketplace until the Portfolio says so");
        // a client edition's account: edition and features at the top (or under card); a normal member has neither
        let plain = status_from_me(200, r#"{"name":"Rin","edition":null,"features":null}"#);
        assert_eq!((plain.edition, plain.features), (None, None));
        let izwan = status_from_me(200, r#"{"name":"Rin","edition":"izwan","features":["chat"," Library ",""]}"#);
        assert_eq!(izwan.edition.as_deref(), Some("izwan"));
        assert_eq!(izwan.features, Some(vec!["chat".to_string(), "library".to_string()]));
        assert_eq!(status_from_me(200, r#"{"card":{"edition":"cassia","features":[]}}"#).edition.as_deref(), Some("cassia"));
        // every member's type and rooms (E.154)
        let lord = status_from_me(200, r#"{"name":"Rin","userType":"LORD","features":["home","chat"]}"#);
        assert_eq!(lord.user_type.as_deref(), Some("lord"));
        assert_eq!(lord.features.map(|f| f.len()), Some(2));
        assert_eq!(status_from_me(200, r#"{"name":"Rin"}"#).user_type, None);
        let open = status_from_me(200, r#"{"name":"Rin","marketplace":{"live":true,"selling":false,"connected":true}}"#).marketplace;
        assert_eq!((open.live, open.selling, open.connected), (true, false, true));
        let closed = status_from_me(200, r#"{"name":"Rin","marketplace":{"live":false,"selling":true}}"#).marketplace;
        assert!(!closed.selling, "no selling while the Marketplace is not live");
    }

    #[test]
    fn the_balance_and_github_come_from_the_card() {
        let s = status_from_me(
            200,
            r#"{"name":"Rin","email":"secret@mail","points":1234,
                "earned":{"daily":4,"pulls":1000,"spent":-30,"welcome":50,"stars":120,"forks":40,"purchases":0,"received":5},
                "github":{"available":true,"linked":true,"login":"Kiyoraka","linkedAt":"2026-11-27T13:10:00","lastCountedAt":null}}"#,
        );
        assert_eq!(s.points, Some(1234));
        let order: Vec<(&str, i64)> = s.earned.iter().map(|e| (e.source.as_str(), e.points)).collect();
        // known sources in their order, a zero row left out, newer keys after them by name
        assert_eq!(order, vec![("welcome", 50), ("stars", 120), ("forks", 40), ("pulls", 1000), ("daily", 4), ("received", 5), ("spent", -30)]);
        assert!(s.github.available && s.github.linked);
        assert_eq!(s.github.login.as_deref(), Some("Kiyoraka"));
        assert_eq!(s.github.linked_at.as_deref(), Some("2026-11-27T13:10:00"));
        assert_eq!(s.github.last_counted_at, None, "not counted yet");
        assert!(!format!("{s:?}").contains("secret@mail"), "the email never comes through");
    }

    #[test]
    fn an_older_card_shows_no_balance_and_no_link_step() {
        let s = status_from_me(200, r#"{"name":"Rin"}"#);
        assert_eq!((s.points, s.earned.len()), (None, 0));
        assert_eq!(s.github, GithubLink::default(), "no GitHub app on an older Portfolio: the Link step stays hidden");
        // linked without a login is not a link; an unlinked card carries no dates
        let odd = status_from_me(200, r#"{"points":0,"github":{"available":true,"linked":true,"login":"  "}}"#);
        assert!(odd.github.available && !odd.github.linked && odd.github.login.is_none());
        assert_eq!(odd.points, Some(0));
        let off = status_from_me(200, r#"{"github":{"available":true,"linked":false,"login":null,"linkedAt":"2026-11-27T13:10:00"}}"#);
        assert!(!off.github.linked && off.github.linked_at.is_none());
        // a card that could not be read carries nothing of it
        assert_eq!(status_from_me(401, "").points, None);
    }

    /// A one-request mock Portfolio.
    fn mock(status: u16, body: &'static str) -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 8192];
            let n = stream.read(&mut buf).unwrap();
            let request = String::from_utf8_lossy(&buf[..n]).to_string();
            let reply = format!("HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            stream.write_all(reply.as_bytes()).unwrap();
            request
        });
        (base, handle)
    }

    #[test]
    fn the_code_and_secret_are_traded_for_the_token() {
        let (base, seen) = mock(200, r#"{"token":"member-jwt","member":{"name":"Rin"}}"#);
        assert_eq!(exchange(&base, "code-1", "verifier-1").unwrap(), "member-jwt");
        let request = seen.join().unwrap();
        assert!(request.starts_with("POST /api/public/members/desktop/token "));
        assert!(request.contains("\"code\":\"code-1\"") && request.contains("\"verifier\":\"verifier-1\""));
        assert!(request.contains("MemoryCoreCastle/"));
        let (base, seen) = mock(400, r#"{"error":"This sign-in code has expired"}"#);
        assert_eq!(exchange(&base, "c", "v").unwrap_err(), "This sign-in code has expired");
        let _ = seen.join();
    }

    #[test]
    fn link_github_asks_the_portfolio_with_the_card_and_opens_only_github() {
        let (base, seen) = mock(200, r#"{"url":"https://github.com/login/oauth/authorize?client_id=x&state=s"}"#);
        assert_eq!(github_link_url(&base, "member-jwt").unwrap(), "https://github.com/login/oauth/authorize?client_id=x&state=s");
        let request = seen.join().unwrap();
        assert!(request.starts_with("POST /api/member/github/link "));
        assert!(request.to_lowercase().contains("authorization: bearer member-jwt"));
        // anything but GitHub's own page is refused, never opened
        let (base, seen) = mock(200, r#"{"url":"https://evil.example/login"}"#);
        assert!(github_link_url(&base, "t").is_err());
        let _ = seen.join();
        let (base, seen) = mock(200, r#"{"url":"https://github.com.evil.example/x"}"#);
        assert!(github_link_url(&base, "t").is_err());
        let _ = seen.join();
        // a dev build's stand-in GitHub is accepted only where it was named
        let (base, seen) = mock(200, r#"{"url":"http://127.0.0.1:9999/login/oauth/authorize?state=s"}"#);
        assert!(github_link_url_on(&base, "t", "http://127.0.0.1:9999/").is_ok());
        let _ = seen.join();
        let (base, seen) = mock(200, r#"{"url":"http://127.0.0.1:9999/login/oauth/authorize?state=s"}"#);
        assert!(github_link_url_on(&base, "t", "https://github.com/").is_err());
        let _ = seen.join();
    }

    #[test]
    fn link_github_says_why_in_plain_words() {
        for (status, body, words) in [
            (503, r#"{"error":"GitHub linking is not set up yet"}"#, "GitHub linking is not set up yet."),
            (429, "", "Too many tries - please wait a while and try again."),
            (401, "", "Your sign-in has run out - sign in again."),
            (400, r#"{"error":"Something odd"}"#, "Something odd"),
        ] {
            let (base, seen) = mock(status, body);
            assert_eq!(github_link_url(&base, "t").unwrap_err(), words);
            let _ = seen.join();
        }
    }

    #[test]
    fn unlink_github_answers_with_the_card() {
        let (base, seen) = mock(200, r#"{"name":"Rin","points":1234,"earned":{"stars":120},"github":{"available":true,"linked":false,"login":null}}"#);
        let s = github_unlink(&base, "member-jwt").unwrap();
        assert!(seen.join().unwrap().starts_with("DELETE /api/member/github "));
        assert_eq!(s.points, Some(1234), "points already written stay");
        assert!(s.github.available && !s.github.linked);
        let (base, seen) = mock(401, "");
        assert_eq!(github_unlink(&base, "t").unwrap_err(), "Your sign-in has run out - sign in again.");
        let _ = seen.join();
    }

    #[test]
    fn earnings_are_read_apart_by_currency_and_keep_an_unknown_fee_unknown() {
        let (base, seen) = mock(
            200,
            r#"{"currency":"myr","inCents":6180,"outCents":2060,"leftCents":4120,
                "other":[{"currency":"usd","inCents":1000,"outCents":0,"leftCents":1000},{"inCents":5}],
                "rows":[{"kind":"in","category":"sale","amountCents":1030,"currency":"myr","feeCents":95,"occurredOn":"2026-11-27"},
                        {"kind":"out","category":"refund","amountCents":2060,"currency":"myr","feeCents":null,"occurredOn":"2026-11-26"}]}"#,
        );
        let e = earnings_from(&base, "member-jwt").unwrap();
        let request = seen.join().unwrap();
        assert!(request.starts_with("GET /api/member/library/earnings "));
        assert!(request.to_lowercase().contains("authorization: bearer member-jwt"));
        assert_eq!((e.currency.as_str(), e.in_cents, e.out_cents, e.left_cents), ("myr", 6180, 2060, 4120));
        assert_eq!(e.other, vec![CurrencyTotal { currency: "usd".into(), in_cents: 1000, out_cents: 0, left_cents: 1000 }], "a total with no currency is dropped");
        assert_eq!((e.rows[0].fee_cents, e.rows[1].fee_cents), (Some(95), None));
        assert_eq!(e.rows[1].category, "refund");
        // a card that sold nothing: zeros and no rows
        assert_eq!(earnings_of(&serde_json::json!({ "currency": "myr", "inCents": 0, "outCents": 0, "leftCents": 0, "rows": [] })).rows.len(), 0);
        let (base, seen) = mock(401, "");
        assert_eq!(earnings_from(&base, "t").unwrap_err(), "Your sign-in has run out - sign in again.");
        let _ = seen.join();
    }

    #[test]
    fn the_card_says_whether_it_is_a_ruler_and_how() {
        let me = |body: &str| status_from_me(200, body).ruler;
        assert_eq!(me(r#"{"card":{"ruler":{"is":true,"how":"hand","score":12,"needed":100}}}"#), Ruler { is: true, how: Some("hand".into()), score: 12, needed: 100 });
        assert_eq!(me(r#"{"ruler":{"is":true,"how":"founder","score":0,"needed":100}}"#).how.as_deref(), Some("founder"));
        assert_eq!(me(r#"{"card":{"ruler":{"is":false,"how":null,"score":37}}}"#), Ruler { is: false, how: None, score: 37, needed: 100 });
        assert_eq!(me(r#"{"ruler":{"is":true,"how":"bribe"}}"#).how, None, "an unknown way is not shown");
        assert_eq!(me("{}"), Ruler { is: false, how: None, score: 0, needed: 100 }, "an older Portfolio: not a ruler");
    }
}
