//! A ruler's own seal (his word, Dec 4 2026: "castle can have their own seal"; made in My tech, his
//! answer). Make my seal makes an Ed25519 pair: the private half stays in the ruler's Credential
//! Manager (key.rs `seal_secret_*`) and never leaves it; the public half goes to the Portfolio for
//! Kiyo's approval (`POST /api/member/tech/seal-key`). With an approved key the ruler seals a pack
//! folder: `pack.sig` (the signature over the pack's fingerprint, the same as his seal) and
//! `pack.key` (the key's id), then a `.castlepack` ready to offer. Every Castle checks it against the
//! approved keys (packs.rs `tier_with`, seal_keys.rs).

use crate::answer::{self, Within};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Duration;

const DOOR: &str = "/api/member/tech/seal-key";

/// The ruler's seal as the Portfolio says it is.
#[derive(Debug, Clone, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct SealState {
    /// none | waiting | approved | taken_back | unknown (the Portfolio could not say)
    pub state: String,
    pub key_id: Option<String>,
    /// a private half is kept on this computer
    pub here: bool,
    /// the key kept here is the one the Portfolio knows
    pub matches: bool,
    pub problem: Option<String>,
}

// ---------- pure ----------

/// A new pair from 32 random bytes: (private half, public half), both base64. Pure but for the bytes.
pub fn pair_from(seed: [u8; 32]) -> (String, String) {
    use base64::Engine;
    let b64 = base64::engine::general_purpose::STANDARD;
    let key = ed25519_dalek::SigningKey::from_bytes(&seed);
    (b64.encode(key.to_bytes()), b64.encode(key.verifying_key().to_bytes()))
}

/// The public half of a kept private half. Pure, tested.
pub fn public_of(private: &str) -> Option<String> {
    use base64::Engine;
    let b64 = base64::engine::general_purpose::STANDARD;
    let raw: [u8; 32] = b64.decode(private.trim()).ok()?.try_into().ok()?;
    Some(b64.encode(ed25519_dalek::SigningKey::from_bytes(&raw).verifying_key().to_bytes()))
}

/// The seal over a fingerprint (base64 signature). Pure, tested.
pub fn sign(private: &str, fingerprint: &str) -> Option<String> {
    use base64::Engine;
    use ed25519_dalek::Signer;
    let b64 = base64::engine::general_purpose::STANDARD;
    let raw: [u8; 32] = b64.decode(private.trim()).ok()?.try_into().ok()?;
    Some(b64.encode(ed25519_dalek::SigningKey::from_bytes(&raw).sign(fingerprint.as_bytes()).to_bytes()))
}

/// The Portfolio's answer about a seal, as the page shows it. Pure, tested.
pub fn state_from(status: u16, body: &str, kept_key_id: Option<&str>) -> SealState {
    let here = kept_key_id.is_some();
    match status {
        200..=299 => {
            let v: serde_json::Value = serde_json::from_str(body).unwrap_or_default();
            let state = v.get("state").and_then(|s| s.as_str()).unwrap_or("none").to_lowercase();
            let key_id = v.get("keyId").and_then(|s| s.as_str()).map(|s| s.to_lowercase());
            let matches = here && key_id.as_deref() == kept_key_id;
            SealState { state, key_id, here, matches, problem: None }
        }
        403 => SealState { state: "none".into(), here, problem: Some("Only a ruler makes a seal.".into()), ..Default::default() },
        404 => SealState { state: "unknown".into(), here, problem: Some("The Portfolio does not take seals yet.".into()), ..Default::default() },
        401 => SealState { state: "unknown".into(), here, problem: Some("Your sign-in has run out - sign in again.".into()), ..Default::default() },
        _ => SealState { state: "unknown".into(), here, problem: Some("The Portfolio could not be read just now.".into()), ..Default::default() },
    }
}

/// Seals a pack folder with a private half: checks it whole first, then writes `pack.sig` and
/// `pack.key`. Answers the pack's manifest. The folder is the maker's own.
pub fn seal_folder(dir: &Path, private: &str, castle_version: &str) -> Result<crate::packs::PackManifest, String> {
    let (manifest, fingerprint) = crate::packs::check_folder(dir, castle_version).map_err(|p| p.words())?;
    let public = public_of(private).ok_or("Your seal could not be read. Make it again.")?;
    let key_id = crate::seal_keys::key_id_of(&public).ok_or("Your seal could not be read. Make it again.")?;
    let seal = sign(private, &fingerprint).ok_or("The pack could not be sealed.")?;
    std::fs::write(dir.join("pack.sig"), seal).map_err(|_| "The seal could not be written into the pack's folder.".to_string())?;
    std::fs::write(dir.join(crate::packs::KEY_FILE), key_id).map_err(|_| "The seal could not be written into the pack's folder.".to_string())?;
    Ok(manifest)
}

// ---------- the doors ----------

fn token() -> Result<String, String> {
    crate::key::load("member").ok_or_else(|| "Sign in with your Library card first.".to_string())
}

const ASK_TIMEOUT: Duration = Duration::from_secs(20);

fn http() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder().timeout(ASK_TIMEOUT).build().map_err(|_| "Castle could not reach the internet.".to_string())
}

fn kept_key_id() -> Option<String> {
    crate::key::seal_secret_load().and_then(|p| public_of(&p)).and_then(|pub_| crate::seal_keys::key_id_of(&pub_))
}

pub fn state_now() -> SealState {
    let kept = kept_key_id();
    let Ok(token) = token() else { return SealState { state: "none".into(), here: kept.is_some(), problem: Some("Sign in with your Library card first.".into()), ..Default::default() } };
    let Ok(http) = http() else { return state_from(0, "", kept.as_deref()) };
    match http.get(format!("{}{DOOR}", crate::signin::portfolio())).bearer_auth(token).send() {
        Ok(a) => {
            let status = a.status().as_u16();
            // a good status whose words could not be read says nothing: as if it could not be reached
            match a.text_within(answer::JSON, ASK_TIMEOUT) {
                Err(_) if (200..300).contains(&status) => state_from(0, "", kept.as_deref()),
                body => state_from(status, &body.unwrap_or_default(), kept.as_deref()),
            }
        }
        Err(_) => state_from(0, "", kept.as_deref()),
    }
}

/// Makes the ruler's seal (or sends the one kept here again) and asks for Kiyo's approval.
pub fn make() -> Result<SealState, String> {
    let private = match crate::key::seal_secret_load() {
        Some(p) if public_of(&p).is_some() => p,
        _ => {
            let mut seed = [0u8; 32];
            getrandom::fill(&mut seed).map_err(|_| "This computer could not make a seal.".to_string())?;
            let (private, _) = pair_from(seed);
            crate::key::seal_secret_save(&private)?;
            private
        }
    };
    let public = public_of(&private).ok_or("Your seal could not be read.")?;
    let r = http()?
        .post(format!("{}{DOOR}", crate::signin::portfolio()))
        .bearer_auth(token()?)
        .json(&serde_json::json!({ "publicKey": public }))
        .send()
        .map_err(|_| "The Portfolio could not be reached.".to_string())?;
    let status = r.status().as_u16();
    let body = r.text_within(answer::JSON, ASK_TIMEOUT).unwrap_or_default();
    if !(200..300).contains(&status) {
        return Err(state_from(status, &body, None).problem.unwrap_or_else(|| "The seal could not be sent.".into()));
    }
    Ok(state_now())
}

/// Seals a pack folder with the seal kept here and makes the `.castlepack` beside it.
pub fn seal_pack(dir: &Path) -> Result<PathBuf, String> {
    let private = crate::key::seal_secret_load().ok_or("Make your seal first (My tech).")?;
    let manifest = seal_folder(dir, &private, crate::packs::CASTLE_VERSION)?;
    let bytes = crate::my_tech::zip_folder(dir)?;
    let out = dir.parent().unwrap_or(dir).join(format!("{}-{}.castlepack", manifest.id, manifest.version));
    std::fs::write(&out, bytes).map_err(|_| "The .castlepack could not be written.".to_string())?;
    Ok(out)
}

#[tauri::command]
pub async fn seal_state() -> SealState {
    tauri::async_runtime::spawn_blocking(state_now).await.unwrap_or_default()
}

#[tauri::command]
pub async fn seal_make() -> Result<SealState, String> {
    tauri::async_runtime::spawn_blocking(make).await.map_err(|_| "Making the seal stopped.".to_string())?
}

/// Seals the pack in this folder; answers where the `.castlepack` was written.
#[tauri::command]
pub async fn seal_pack_folder(folder: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || seal_pack(Path::new(&folder)).map(|p| p.display().to_string()))
        .await
        .map_err(|_| "Sealing stopped.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pair_signs_and_its_public_half_checks_it() {
        let (private, public) = pair_from([5u8; 32]);
        assert_eq!(public_of(&private).as_deref(), Some(public.as_str()));
        let seal = sign(&private, "abc123").unwrap();
        assert!(crate::packs::seal_matches("abc123", &seal, &public));
        assert!(!crate::packs::seal_matches("abc124", &seal, &public));
        assert!(public_of("not a key").is_none() && sign("x", "y").is_none());
    }

    #[test]
    fn the_portfolios_answer_reads_as_the_seals_state() {
        let s = state_from(200, r#"{"state":"APPROVED","keyId":"3F9A0C1D22B47E10"}"#, Some("3f9a0c1d22b47e10"));
        assert_eq!((s.state.as_str(), s.key_id.as_deref(), s.here, s.matches), ("approved", Some("3f9a0c1d22b47e10"), true, true));
        assert!(!state_from(200, r#"{"state":"approved","keyId":"aaaa"}"#, Some("bbbb")).matches, "another key than the one kept here");
        assert_eq!(state_from(200, "{}", None).state, "none");
        assert!(state_from(403, "", None).problem.unwrap().contains("Only a ruler"));
        assert_eq!(state_from(404, "", None).state, "unknown");
    }

    #[test]
    fn a_sealed_folder_counts_as_its_rulers_pack_on_the_approved_list() {
        let dir = std::env::temp_dir().join(format!("castle-ruler-seal-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("index.html"), b"<p>tide</p>").unwrap();
        let sha = |b: &[u8]| {
            use sha2::{Digest, Sha256};
            Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect::<String>()
        };
        let manifest = serde_json::json!({
            "id": "tide", "name": "Tide", "version": "1.0.0", "maker": "ashranhelmi",
            "room": { "key": "pack-tide", "label": "Tide" }, "entry": "index.html",
            "permissions": [], "files": { "index.html": sha(b"<p>tide</p>") }
        });
        std::fs::write(dir.join("pack.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
        let (private, public) = pair_from([8u8; 32]);
        seal_folder(&dir, &private, crate::packs::CASTLE_VERSION).unwrap();
        let key_id = crate::seal_keys::key_id_of(&public).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("pack.key")).unwrap(), key_id);
        let keys = vec![crate::seal_keys::SealKey { key_id, login: "ashranhelmi".into(), public_key: public }];
        let (m, fp) = crate::packs::check_folder(&dir, crate::packs::CASTLE_VERSION).unwrap();
        assert_eq!(crate::packs::tier_with(&dir, &m, &fp, None, &keys, false).unwrap(), crate::packs::Tier::Ruler("ashranhelmi".into()));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
