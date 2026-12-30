//! The Seedance versions the member's BytePlus key can see, for Settings > Keys > Video: asked for only
//! when that page opens or the member presses Refresh (`GET /models`, free). The key stays here; the page
//! gets ids. BytePlus lists what the account can see, not what it has activated: a version not activated
//! yet is said by the video helper when a clip is asked for (castle-video.mjs).

use crate::answer::{self, Within};
use serde::Serialize;
use serde_json::Value;
use std::time::Duration;

const LIST: &str = "https://ark.ap-southeast.bytepluses.com/api/v3/models";

/// One Seedance version as the page shows it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoModel {
    id: String,
    /// BytePlus will stop it later; it still works now
    retiring: bool,
}

/// The versions that make a clip from words (pure), in BytePlus' order: the newest first.
fn models_of(answer: &Value) -> Vec<VideoModel> {
    let said = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let list = answer.get("data").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    let mut models: Vec<VideoModel> = Vec::new();
    for m in list {
        let Some(id) = crate::settings::video_model(Some(said(m, "id"))) else { continue };
        let status = said(m, "status");
        let callable = status.is_empty() || status == "Published" || status == "Retiring";
        // Castle sends words only: a version that needs a picture first is no choice
        let tasks: Vec<&str> = m.get("task_type").and_then(Value::as_array).map(|t| t.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
        let from_words = tasks.is_empty() || tasks.iter().any(|t| !t.to_lowercase().starts_with("image"));
        if id.contains("seedance") && callable && from_words && !models.iter().any(|known| known.id == id) {
            models.push(VideoModel { id, retiring: status == "Retiring" });
        }
    }
    models
}

/// What a refused list means (pure).
fn refusal(status: u16) -> String {
    match status {
        401 | 403 => "BytePlus refused this Seedance key. Check it and save it again.".into(),
        429 => "BytePlus is busy with this key. Try again in a minute.".into(),
        _ => format!("BytePlus answered {status}. Try again later."),
    }
}

fn ask() -> Result<Vec<VideoModel>, String> {
    let key = crate::key::load("seedance").ok_or("Add your Seedance key first.")?;
    let answer = reqwest::blocking::Client::builder()
        .user_agent(concat!("MemoryCoreCastle/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(20))
        .https_only(true)
        .build()
        .map_err(|_| "Castle could not ask BytePlus.".to_string())?
        .get(LIST)
        .bearer_auth(key)
        .send()
        .map_err(|_| "BytePlus could not be reached.".to_string())?;
    if !answer.status().is_success() {
        return Err(refusal(answer.status().as_u16()));
    }
    Ok(models_of(&answer.json_within::<Value>(answer::JSON, Duration::from_secs(20)).map_err(|_| "BytePlus' answer could not be read.".to_string())?))
}

/// The Seedance versions the member's key can see.
#[tauri::command]
pub async fn video_models() -> Result<Vec<VideoModel>, String> {
    tauri::async_runtime::spawn_blocking(ask).await.map_err(|_| "The list stopped.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_holds_the_seedance_versions_that_can_be_called_with_words() {
        let answer = serde_json::json!({ "data": [
            { "id": "dreamina-seedance-2-6-261215", "status": "Published", "task_type": ["TextToVideo", "ImageToVideo"] },
            { "id": "dreamina-seedance-2-0-260128", "status": "Retiring" },
            { "id": "dreamina-seedance-2-0-260128", "status": "Retiring" },
            { "id": "seedance-old", "status": "Shutdown" },
            { "id": "seedance-from-pictures", "status": "Published", "task_type": ["ImageToVideo"] },
            { "id": "some-language-model", "status": "Published" },
            { "id": "seedance/../x", "status": "Published" },
            { "status": "Published" }
        ] });
        let of = |id: &str, retiring| VideoModel { id: id.into(), retiring };
        assert_eq!(models_of(&answer), vec![of("dreamina-seedance-2-6-261215", false), of("dreamina-seedance-2-0-260128", true)]);
        assert!(models_of(&serde_json::json!({ "data": [] })).is_empty());
        assert!(models_of(&serde_json::json!({ "error": {} })).is_empty());
    }

    #[test]
    fn a_refused_list_says_why() {
        assert!(refusal(401).contains("refused this Seedance key"));
        assert!(refusal(500).contains("500"));
    }
}
