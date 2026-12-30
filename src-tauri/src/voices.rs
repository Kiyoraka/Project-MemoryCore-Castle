//! The voices on the member's ElevenLabs account, for Settings > Keys > Voice: asked for only when
//! that page opens or the member presses Refresh. The key stays here; the page gets names and ids.
//! A voice's sample is the one ElevenLabs keeps ready (`preview_url`), so hearing it makes no speech.
//! The page may not play sound from another site, so the sample is fetched here and handed over whole.

use crate::answer::{self, Within};
use base64::Engine;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

const LIST: &str = "https://api.elevenlabs.io/v2/voices";
/// ElevenLabs gives at most 100 voices at a time; this many turns is more than an account's list needs.
const TURNS: usize = 10;
const ASK_TIMEOUT: Duration = Duration::from_secs(20);
/// The largest sample taken (a ready-made one is a few seconds of mp3).
const SAMPLE_MAX: u64 = 5 * 1024 * 1024;

/// One voice as the page shows it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Voice {
    id: String,
    name: String,
    /// its accent and gender, as ElevenLabs labels them
    about: String,
    /// whether ElevenLabs keeps a sample of it
    sample: bool,
}

/// Where each listed voice's sample is: the page asks by id, so it can never name an address.
static SAMPLES: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

/// One turn of the list (pure): the voices with their samples' addresses, and the next turn's token.
fn turn_of(answer: &Value) -> (Vec<(Voice, Option<String>)>, Option<String>) {
    let said = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    let voices = answer.get("voices").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    let list = voices
        .iter()
        .filter_map(|v| {
            let id = crate::settings::voice_id(said(v, "voice_id"))?;
            let name = said(v, "name").unwrap_or_else(|| id.clone());
            let labels = v.get("labels").cloned().unwrap_or(Value::Null);
            let about = ["accent", "gender"].iter().filter_map(|k| said(&labels, k)).collect::<Vec<_>>().join(", ");
            let address = said(v, "preview_url").filter(|u| u.starts_with("https://"));
            Some((Voice { id, name, about, sample: address.is_some() }, address))
        })
        .collect();
    let more = answer.get("has_more").and_then(Value::as_bool).unwrap_or(false);
    (list, said(answer, "next_page_token").filter(|_| more))
}

/// What a refused list means (pure): a key made without Voices: Read still speaks.
fn refusal(status: u16, body: &str) -> String {
    if body.contains("voices_read") {
        "This ElevenLabs key cannot list your voices. Give it Voices: Read on elevenlabs.io (API keys), or write a voice's ID below.".into()
    } else {
        crate::credits::eleven_refusal(status, body)
    }
}

fn client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .user_agent(concat!("MemoryCoreCastle/", env!("CARGO_PKG_VERSION")))
        .timeout(ASK_TIMEOUT)
        .https_only(true)
        .build()
        .map_err(|_| "Castle could not ask ElevenLabs.".to_string())
}

fn ask() -> Result<Vec<Voice>, String> {
    let key = crate::key::load("elevenlabs").ok_or("Add your ElevenLabs key first.")?;
    let client = client()?;
    let mut voices: Vec<Voice> = Vec::new();
    let mut samples = HashMap::new();
    let mut token: Option<String> = None;
    for _ in 0..TURNS {
        let mut query = vec![("page_size", "100".to_string())];
        query.extend(token.take().map(|t| ("next_page_token", t)));
        let answer = client.get(LIST).query(&query).header("xi-api-key", &key).send().map_err(|_| "ElevenLabs could not be reached.".to_string())?;
        let status = answer.status();
        if !status.is_success() {
            return Err(refusal(status.as_u16(), &answer.text_within(answer::JSON, ASK_TIMEOUT).unwrap_or_default()));
        }
        let (list, next) = turn_of(&answer.json_within::<Value>(answer::LIST, ASK_TIMEOUT).map_err(|_| "ElevenLabs' answer could not be read.".to_string())?);
        for (voice, address) in list {
            // the first turn may bring the default voices again
            if voices.iter().any(|v| v.id == voice.id) {
                continue;
            }
            samples.extend(address.map(|a| (voice.id.clone(), a)));
            voices.push(voice);
        }
        token = next;
        if token.is_none() {
            break;
        }
    }
    voices.sort_by_key(|v| v.name.to_lowercase());
    // added to what is known: an older, slower list never takes a newer one's samples away
    SAMPLES.lock().unwrap().get_or_insert_with(HashMap::new).extend(samples);
    Ok(voices)
}

/// A listed voice's own sample, as a sound the page can play. The key is not sent with it.
fn sample(id: &str) -> Result<String, String> {
    let address = SAMPLES.lock().unwrap().as_ref().and_then(|s| s.get(id).cloned()).ok_or("ElevenLabs keeps no sample of this voice.")?;
    let lost = || "The sample could not be fetched.".to_string();
    let answer = client()?.get(address).send().map_err(|_| lost())?;
    if !answer.status().is_success() {
        return Err(lost());
    }
    let bytes = answer.bytes_within(SAMPLE_MAX, ASK_TIMEOUT).map_err(|_| lost())?;
    if bytes.is_empty() {
        return Err(lost());
    }
    Ok(format!("data:audio/mpeg;base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

/// The voices on the member's ElevenLabs account, by name.
#[tauri::command]
pub async fn voices_list() -> Result<Vec<Voice>, String> {
    tauri::async_runtime::spawn_blocking(ask).await.map_err(|_| "The list stopped.".to_string())?
}

/// One listed voice's ready-made sample.
#[tauri::command]
pub async fn voice_sample(id: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || sample(&id)).await.map_err(|_| "The sample stopped.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turn_of_the_list_gives_names_ids_and_the_next_turn() {
        let answer = serde_json::json!({
            "voices": [
                { "voice_id": "aaa111", "name": "Rin", "labels": { "accent": "british", "gender": "female" }, "preview_url": "https://example.com/rin.mp3" },
                { "voice_id": "bbb222", "name": " ", "labels": {}, "preview_url": null },
                { "voice_id": "ccc333", "name": "Plain", "preview_url": "http://example.com/plain.mp3" },
                { "voice_id": "../evil", "name": "Not an id" },
                { "name": "No id" }
            ],
            "has_more": true, "next_page_token": "t2", "total_count": 5
        });
        let (list, next) = turn_of(&answer);
        assert_eq!(list.iter().map(|(v, _)| (v.id.as_str(), v.name.as_str(), v.about.as_str(), v.sample)).collect::<Vec<_>>(),
            [("aaa111", "Rin", "british, female", true), ("bbb222", "bbb222", "", false), ("ccc333", "Plain", "", false)]);
        assert_eq!(list[0].1.as_deref(), Some("https://example.com/rin.mp3"));
        assert_eq!(next.as_deref(), Some("t2"));
        let last = serde_json::json!({ "voices": [], "has_more": false, "next_page_token": "t3" });
        assert_eq!(turn_of(&last), (vec![], None), "no more turns once ElevenLabs says so");
        assert_eq!(turn_of(&Value::Null), (vec![], None));
    }

    #[test]
    fn a_key_that_cannot_list_voices_is_told_which_permission_it_needs() {
        let closed = r#"{"detail":{"status":"missing_permissions","message":"The API key you used is missing the permission voices_read to execute this operation."}}"#;
        assert!(refusal(401, closed).contains("Voices: Read"));
        assert!(refusal(401, "{}").contains("refused this key"));
        assert!(refusal(500, "").contains("500"));
    }

    #[test]
    fn a_voice_never_listed_has_no_sample_to_fetch() {
        assert!(sample("https://example.com/anything.mp3").is_err());
    }
}
