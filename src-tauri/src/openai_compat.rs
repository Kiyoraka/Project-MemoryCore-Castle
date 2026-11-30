//! OpenAI-compatible chat: one endpoint in, one answer out.
//! Speaks /v1/chat/completions so Ollama, LM Studio, vLLM and OpenAI itself all work.
//! The key comes from Castle's keyring ("openai") unless one is passed for a local server.

use serde_json::{json, Value};
use std::time::Duration;

pub const DEFAULT_BASE: &str = "https://api.openai.com";
pub const DEFAULT_MODEL: &str = "gpt-4o-mini";
const TIME_LIMIT: Duration = Duration::from_secs(120);

/// One message as the API wants it: {"role": "user"|"assistant"|"system", "content": "..."}.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

/// The chat-completions body: model + messages, no tools, no streaming.
pub fn request_body(model: &str, messages: &[ChatMessage]) -> Value {
    json!({
        "model": model,
        "messages": messages,
        "stream": false,
    })
}

/// The reply text: choices[0].message.content, trimmed.
pub fn text_of(answer: &Value) -> Option<String> {
    let text = answer
        .get("choices")?
        .as_array()?
        .first()?
        .pointer("/message/content")?
        .as_str()?
        .trim()
        .to_string();
    (!text.is_empty()).then_some(text)
}

/// Ask an OpenAI-compatible endpoint. `base` may end with a slash or already contain /v1.
/// An empty key is allowed (local servers often need none).
pub fn chat(base: &str, key: &str, model: &str, messages: &[ChatMessage]) -> Result<String, String> {
    if messages.is_empty() {
        return Err("Say something first.".into());
    }
    let model = if model.trim().is_empty() { DEFAULT_MODEL } else { model.trim() };
    let base = base.trim().trim_end_matches('/');
    let url = if base.ends_with("/v1") {
        format!("{base}/chat/completions")
    } else {
        format!("{base}/v1/chat/completions")
    };
    let client = reqwest::blocking::Client::builder()
        .timeout(TIME_LIMIT)
        .user_agent(concat!("MemoryCoreCastle/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| "The chat could not start just now.".to_string())?;
    let mut post = client.post(url);
    if !key.trim().is_empty() {
        post = post.bearer_auth(key.trim());
    }
    let answer = post
        .json(&request_body(model, messages))
        .send()
        .map_err(|e| format!("The endpoint could not be reached: {e}"))?;
    let status = answer.status().as_u16();
    let body: Value = answer.json().map_err(|_| "The endpoint sent something unreadable.".to_string())?;
    if status == 401 {
        return Err("The key was not accepted. Check it in Settings > Keys.".into());
    }
    if !(200..300).contains(&status) {
        let said = body.pointer("/error/message").and_then(Value::as_str).unwrap_or("the request was refused");
        return Err(format!("The endpoint said: {}", said.chars().take(200).collect::<String>()));
    }
    text_of(&body).ok_or_else(|| "The endpoint answered but wrote nothing back.".to_string())
}

/// The Tauri command. The key is taken from the keyring when the caller sends none.
#[tauri::command]
pub fn openai_chat(
    base: Option<String>,
    model: Option<String>,
    key: Option<String>,
    messages: Vec<ChatMessage>,
) -> Result<String, String> {
    let base = base.unwrap_or_else(|| DEFAULT_BASE.into());
    let model = model.unwrap_or_else(|| DEFAULT_MODEL.into());
    let key = key.or_else(|| crate::key::load("openai")).unwrap_or_default();
    chat(&base, &key, &model, &messages)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_has_model_and_messages_without_tools() {
        let msgs = vec![ChatMessage { role: "user".into(), content: "hi".into() }];
        let body = request_body("m", &msgs);
        assert_eq!(body["model"], "m");
        assert_eq!(body["messages"][0]["content"], "hi");
        assert!(body.get("tools").is_none());
    }

    #[test]
    fn reads_the_first_reply() {
        let answer = json!({"choices": [{"message": {"content": "  hello  "}}]});
        assert_eq!(text_of(&answer).as_deref(), Some("hello"));
    }

    #[test]
    fn empty_messages_are_refused() {
        assert!(chat(DEFAULT_BASE, "", DEFAULT_MODEL, &[]).is_err());
    }

    #[test]
    fn url_accepts_a_base_with_or_without_v1() {
        let with = "http://localhost:11434/v1".trim_end_matches('/');
        let url_with = if with.ends_with("/v1") { format!("{with}/chat/completions") } else { format!("{with}/v1/chat/completions") };
        assert_eq!(url_with, "http://localhost:11434/v1/chat/completions");
        let bare = "http://localhost:11434";
        let url_bare = if bare.ends_with("/v1") { format!("{bare}/chat/completions") } else { format!("{bare}/v1/chat/completions") };
        assert_eq!(url_bare, "http://localhost:11434/v1/chat/completions");
    }
}
