//! The rulers' seal keys Kiyo approved (his word, Dec 4 2026: "every pack must carry my seal but
//! castle can have their own seal"; "better i approve right ?"). A ruler's pack counts only when it
//! is sealed by its maker with one of these keys (packs.rs `tier_with`). The list comes from the
//! Portfolio's public door (`GET /api/public/castle/seal-keys`, approved keys only: a key he takes
//! back leaves it), is kept in Castle's settings folder (`seal-keys.json`), read again at start and
//! once a day, and the last list stays in use offline. His own seal is built in (packs.rs
//! `SEAL_PUBLIC_KEY`) and never needs this list.

use crate::answer::{self, Within};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::sync::RwLock;
use std::time::Duration;

pub const FILE_NAME: &str = "seal-keys.json";
const DOOR: &str = "/api/public/castle/seal-keys";
const EVERY: Duration = Duration::from_secs(24 * 3600);

/// One approved key: whose it is (the ruler's GitHub login, the name a pack's `maker` carries) and
/// its public half (base64 of 32 raw Ed25519 bytes).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SealKey {
    pub key_id: String,
    pub login: String,
    pub public_key: String,
}

/// A key's id: the first 16 lowercase hex of the sha256 of its 32 raw bytes. None for a value that
/// is not a 32-byte base64 key. Pure, tested.
pub fn key_id_of(public_key: &str) -> Option<String> {
    use base64::Engine;
    let raw = base64::engine::general_purpose::STANDARD.decode(public_key.trim()).ok()?;
    if raw.len() != 32 {
        return None;
    }
    let hex: String = Sha256::digest(&raw).iter().map(|b| format!("{b:02x}")).collect();
    Some(hex[..16].to_string())
}

/// The keys in the door's answer that are whole: a login, a 32-byte key and the id that key gives
/// (an id that does not match its key is dropped, never trusted). Pure, tested.
pub fn parse(text: &str) -> Vec<SealKey> {
    let Ok(list) = serde_json::from_str::<Vec<SealKey>>(text) else { return Vec::new() };
    list.into_iter()
        .filter(|k| !k.login.trim().is_empty() && key_id_of(&k.public_key).as_deref() == Some(k.key_id.trim().to_lowercase().as_str()))
        .map(|k| SealKey { key_id: k.key_id.trim().to_lowercase(), login: k.login.trim().to_string(), public_key: k.public_key.trim().to_string() })
        .collect()
}

/// The approved key with this id, if any. Pure, tested.
pub fn find<'a>(keys: &'a [SealKey], key_id: &str) -> Option<&'a SealKey> {
    let id = key_id.trim().to_lowercase();
    keys.iter().find(|k| k.key_id == id)
}

// ---------- the kept list ----------

static KEPT: RwLock<Option<Vec<SealKey>>> = RwLock::new(None);

fn file() -> Option<PathBuf> {
    crate::settings::disk_folder().map(|folder| folder.join(FILE_NAME))
}

/// The approved keys now: the last list read (from memory, else from disk; none before the first read).
pub fn approved() -> Vec<SealKey> {
    if let Some(known) = KEPT.read().ok().and_then(|k| k.clone()) {
        return known;
    }
    let read = file().and_then(|f| std::fs::read_to_string(f).ok()).map(|t| parse(&t)).unwrap_or_default();
    if let Ok(mut k) = KEPT.write() {
        *k = Some(read.clone());
    }
    read
}

/// Reads the list from the Portfolio and keeps it; a door that cannot be read (offline, not there
/// yet) keeps the last list. Answers whether a new list was kept.
pub fn refresh() -> bool {
    let Ok(http) = reqwest::blocking::Client::builder().timeout(Duration::from_secs(15)).build() else { return false };
    let Ok(answer) = http.get(format!("{}{DOOR}", crate::signin::portfolio())).send() else { return false };
    if !answer.status().is_success() {
        return false;
    }
    let Ok(text) = answer.text_within(answer::JSON, Duration::from_secs(15)) else { return false };
    // a body that is not a list at all is not an empty list: keep the last one
    if serde_json::from_str::<Vec<serde_json::Value>>(&text).is_err() {
        return false;
    }
    let keys = parse(&text);
    if let Some(f) = file() {
        let _ = std::fs::write(f, serde_json::to_string(&keys).unwrap_or_else(|_| "[]".into()));
    }
    if let Ok(mut k) = KEPT.write() {
        *k = Some(keys);
    }
    true
}

/// Reads the list at start and once a day after, in the background.
pub fn start() {
    std::thread::spawn(|| loop {
        refresh();
        std::thread::sleep(EVERY);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    // a fixed 32-byte key for the tests (the public half of a throwaway pair)
    const KEY: &str = "JhNsrRWMschdlGrfzexcY8SLDvfD0y1nvJm/eJR0HBs=";

    #[test]
    fn a_keys_id_is_the_start_of_its_sha256() {
        let id = key_id_of(KEY).unwrap();
        assert_eq!(id.len(), 16);
        assert!(id.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
        assert_eq!(key_id_of(&format!(" {KEY} ")), Some(id), "spaces around it do not matter");
        assert_eq!(key_id_of("c2hvcnQ="), None, "not 32 bytes");
        assert_eq!(key_id_of("not base64!"), None);
    }

    #[test]
    fn only_whole_keys_whose_id_matches_are_kept() {
        let id = key_id_of(KEY).unwrap();
        let text = format!(
            r#"[{{"keyId":"{}","login":"ashranhelmi","publicKey":"{KEY}"}},
                {{"keyId":"0000000000000000","login":"mallory","publicKey":"{KEY}"}},
                {{"keyId":"{id}","login":"  ","publicKey":"{KEY}"}}]"#,
            id.to_uppercase()
        );
        let keys = parse(&text);
        assert_eq!(keys.len(), 1, "a wrong id and an empty login are dropped");
        assert_eq!(keys[0].login, "ashranhelmi");
        assert_eq!(find(&keys, &id).map(|k| k.login.as_str()), Some("ashranhelmi"));
        assert!(find(&keys, "0000000000000000").is_none());
        assert!(parse("not json").is_empty() && parse("{}").is_empty());
    }
}
