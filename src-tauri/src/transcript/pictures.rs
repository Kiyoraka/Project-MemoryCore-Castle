//! Pictures that came inside the member's message itself: the Claude app on a phone (Remote
//! Control) and a paste straight into Claude Code put the picture into the record as base64, with
//! no file anywhere. HOME's chat shows a member's pictures from files, so each one is kept once,
//! named by its own hash, in Castle's temporary folder, and shown like a dropped picture. The
//! record stays the source: a cleared temporary folder is filled again on the next read.

use std::path::{Path, PathBuf};

/// The largest picture kept from a record (decoded).
const MOST_BYTES: usize = 20 * 1024 * 1024;

/// Where the pictures from records are kept.
pub fn folder() -> PathBuf {
    std::env::temp_dir().join("memorycore-castle").join("chat-pictures")
}

/// The pictures inside a member's own message line: (file ending, bytes), in the order sent.
/// Pictures inside a tool's result, meta lines and side chains are not the member's.
pub fn embedded(line: &str) -> Vec<(&'static str, Vec<u8>)> {
    use base64::Engine;
    use serde_json::Value;
    // most lines carry no picture: not even parsed
    if !line.contains("\"image\"") {
        return Vec::new();
    }
    let Ok(record) = serde_json::from_str::<Value>(line) else { return Vec::new() };
    let flag = |name: &str| record.get(name).and_then(Value::as_bool) == Some(true);
    if record.get("type").and_then(Value::as_str) != Some("user")
        || record.get("toolUseResult").is_some()
        || ["isMeta", "isSidechain", "isCompactSummary", "isVisibleInTranscriptOnly"].iter().any(|f| flag(f))
    {
        return Vec::new();
    }
    let Some(Value::Array(blocks)) = record.get("message").and_then(|m| m.get("content")) else { return Vec::new() };
    blocks
        .iter()
        .filter(|b| b.get("type").and_then(Value::as_str) == Some("image"))
        .filter_map(|b| {
            let source = b.get("source")?;
            if source.get("type").and_then(Value::as_str) != Some("base64") {
                return None;
            }
            let ending = match source.get("media_type").and_then(Value::as_str)? {
                "image/png" => "png",
                "image/jpeg" => "jpg",
                "image/webp" => "webp",
                "image/gif" => "gif",
                _ => return None,
            };
            let data = source.get("data").and_then(Value::as_str)?;
            if data.len() > MOST_BYTES / 3 * 4 + 4 {
                return None;
            }
            let bytes = base64::engine::general_purpose::STANDARD.decode(data).ok()?;
            Some((ending, bytes))
        })
        .collect()
}

/// Keeps one picture in `folder` under its hash, once; the path, or None when it cannot be written.
pub fn keep(folder: &Path, ending: &str, bytes: &[u8]) -> Option<String> {
    use sha2::{Digest, Sha256};
    let hash: String = Sha256::digest(bytes).iter().take(12).map(|b| format!("{b:02x}")).collect();
    let file = folder.join(format!("{hash}.{ending}"));
    if !file.is_file() {
        std::fs::create_dir_all(folder).ok()?;
        // written whole under another name first, so a half-written picture is never shown
        let part = folder.join(format!("{hash}.{ending}.part"));
        std::fs::write(&part, bytes).ok()?;
        std::fs::rename(&part, &file).ok()?;
    }
    Some(file.display().to_string())
}

/// The member's pictures in this line, kept as files: their paths.
pub fn kept_from(line: &str) -> Vec<String> {
    let folder = folder();
    embedded(line).into_iter().filter_map(|(ending, bytes)| keep(&folder, ending, &bytes)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\nnot really a picture";

    fn line_with(blocks: serde_json::Value, extra: serde_json::Value) -> String {
        let mut record = serde_json::json!({"type": "user", "uuid": "u1", "origin": {"kind": "human"}, "message": {"role": "user", "content": blocks}});
        if let (Some(r), Some(e)) = (record.as_object_mut(), extra.as_object()) {
            r.extend(e.clone());
        }
        record.to_string()
    }

    fn image(media: &str, bytes: &[u8]) -> serde_json::Value {
        serde_json::json!({"type": "image", "source": {"type": "base64", "media_type": media, "data": base64::engine::general_purpose::STANDARD.encode(bytes)}})
    }

    #[test]
    fn a_picture_sent_from_the_phone_is_found_in_the_members_line() {
        let line = line_with(serde_json::json!([image("image/jpeg", b"jpeg bytes"), image("image/png", PNG), {"type": "text", "text": "What do you think?"}]), serde_json::json!({}));
        let got = embedded(&line);
        assert_eq!(got, vec![("jpg", b"jpeg bytes".to_vec()), ("png", PNG.to_vec())]);
    }

    #[test]
    fn pictures_that_are_not_the_members_are_left_alone() {
        let in_result = serde_json::json!([{"type": "tool_result", "content": [image("image/png", PNG)]}]);
        assert!(embedded(&line_with(in_result, serde_json::json!({"toolUseResult": {}}))).is_empty(), "a tool's result");
        assert!(embedded(&line_with(serde_json::json!([image("image/png", PNG)]), serde_json::json!({"isMeta": true}))).is_empty(), "a meta line");
        assert!(embedded(&line_with(serde_json::json!([image("image/png", PNG)]), serde_json::json!({"isSidechain": true}))).is_empty(), "a side chain");
        let assistant = serde_json::json!({"type": "assistant", "message": {"content": [image("image/png", PNG)]}}).to_string();
        assert!(embedded(&assistant).is_empty(), "the companion's line");
        assert!(embedded(&line_with(serde_json::json!([image("image/svg+xml", b"<svg/>")]), serde_json::json!({}))).is_empty(), "a kind Chat does not show");
        let broken = serde_json::json!([{"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": "@@not base64@@"}}]);
        assert!(embedded(&line_with(broken, serde_json::json!({}))).is_empty(), "data that does not decode");
        assert!(embedded("not json").is_empty());
    }

    #[test]
    fn a_picture_is_kept_once_under_its_own_hash() {
        let folder = std::env::temp_dir().join(format!("castle-chat-pictures-{}", std::process::id()));
        let first = keep(&folder, "png", PNG).unwrap();
        let again = keep(&folder, "png", PNG).unwrap();
        assert_eq!(first, again, "the same picture is the same file");
        assert!(first.ends_with(".png"));
        assert_eq!(std::fs::read(&first).unwrap(), PNG);
        assert_ne!(keep(&folder, "png", b"another").unwrap(), first);
        let _ = std::fs::remove_dir_all(folder);
    }
}
