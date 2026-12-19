//! Her look: the name, the face and the theme the page shows. Castle keeps all three in its settings folder
//! (`settings.json` has `companionName` and `theme`, `avatar.png` is the face, `themes/<id>` the theme).
//!
//! A node on a machine with a Castle reads that folder live (`castleFolder` in node.json). A node without one
//! is sent the look by a rig (`PUT /look`) and keeps it in `<data>/look`, laid out the same way, so both
//! cases are read by the same code. The look is shown, never run, and never enters a session's wake text.

use std::path::{Path, PathBuf};

use base64::Engine;
use serde_json::{json, Value};

use crate::config::NodeOptions;

/// The whole push document.
pub const MAX_PUSH_BYTES: usize = 16 * 1024 * 1024;
/// Castle's own face file may be large; a pushed one is expected to be made small by the sender.
const MAX_FACE_BYTES: u64 = 8 * 1024 * 1024;
const MAX_PUSHED_FACE_BYTES: usize = 2 * 1024 * 1024;
const MAX_SETTINGS_BYTES: u64 = 4 * 1024 * 1024;
const MAX_THEME_BYTES: usize = 256 * 1024;
const FACE_NAMES: [(&str, &str); 4] = [("avatar.png", "image/png"), ("avatar.jpg", "image/jpeg"), ("avatar.jpeg", "image/jpeg"), ("avatar.webp", "image/webp")];

/// Where a pushed look is kept.
pub fn pushed_folder(data: &Path) -> PathBuf {
    data.join("look")
}

/// The folder the look is read from: the Castle this node follows, else a look that was pushed to it.
pub fn folder_of(options: &NodeOptions) -> Option<PathBuf> {
    if let Some(castle) = &options.castle_folder {
        return Some(castle.clone());
    }
    let pushed = pushed_folder(&options.data_folder);
    pushed.join("settings.json").is_file().then_some(pushed)
}

/// Her name as Castle has it: printable, at most 40 characters.
pub fn name(folder: &Path) -> Option<String> {
    let file = folder.join("settings.json");
    if std::fs::metadata(&file).ok()?.len() > MAX_SETTINGS_BYTES {
        return None;
    }
    let text = std::fs::read_to_string(&file).ok()?;
    let json: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    clean_name(json.get("companionName")?.as_str()?)
}

fn clean_name(raw: &str) -> Option<String> {
    let name: String = raw.trim().chars().filter(|c| !c.is_control()).take(40).collect();
    (!name.is_empty()).then_some(name)
}

fn face_file(folder: &Path) -> Option<(PathBuf, &'static str)> {
    FACE_NAMES.iter().map(|(name, kind)| (folder.join(name), *kind)).find(|(file, _)| std::fs::metadata(file).is_ok_and(|m| m.is_file() && m.len() <= MAX_FACE_BYTES))
}

pub fn has_face(folder: &Path) -> bool {
    face_file(folder).is_some()
}

/// Changes when the face file does (its size and the second it was written), so a page knows to fetch it again.
pub fn face_stamp(folder: &Path) -> Option<String> {
    let meta = std::fs::metadata(face_file(folder)?.0).ok()?;
    let written = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    Some(format!("{}-{written}", meta.len()))
}

/// The face's bytes and content type, when the file really is that kind of picture.
pub fn face(folder: &Path) -> Option<(Vec<u8>, &'static str)> {
    let (file, kind) = face_file(folder)?;
    let bytes = std::fs::read(file).ok()?;
    (kind_of(&bytes) == Some(kind)).then_some((bytes, kind))
}

/// A picture's kind by its first bytes, never by what the sender calls it.
fn kind_of(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("image/jpeg")
    } else if bytes.len() > 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        None
    }
}

fn extension(kind: &str) -> &'static str {
    match kind {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        _ => "webp",
    }
}

/// A picture in the push document: `{ "data": "<base64>" }`. `Ok(None)` when it is absent or null.
fn picture(document: &Value, key: &str, max: usize) -> Result<Option<(Vec<u8>, &'static str)>, String> {
    let Some(part) = document.get(key).filter(|v| !v.is_null()) else { return Ok(None) };
    let data = part.get("data").and_then(Value::as_str).ok_or_else(|| format!("{key}.data must be the picture in base64."))?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(data.trim()).map_err(|_| format!("{key}.data is not base64."))?;
    if bytes.len() > max {
        return Err(format!("The {key} is larger than {} KB.", max / 1024));
    }
    let kind = kind_of(&bytes).ok_or_else(|| format!("The {key} is not a PNG, JPEG or WebP picture."))?;
    Ok(Some((bytes, kind)))
}

/// What a push stored, for the answer.
#[derive(Debug, PartialEq, Eq)]
pub struct Stored {
    pub name: Option<String>,
    pub theme: Option<String>,
    pub face: bool,
    pub wallpaper: bool,
}

/// Replaces the pushed look with a document:
/// `{ "name", "themeId", "theme": {id,name,colors,wallpaperPosition}, "wallpaper": {"data"}, "face": {"data"} }`.
/// Every part is optional. It is written beside the old look and swapped in, so a refused push changes nothing.
/// One pushed look at a time: they share the folder they are written into before the swap.
static STORING: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub fn store(data: &Path, body: &[u8]) -> Result<Stored, String> {
    let _one = STORING.lock().unwrap_or_else(|e| e.into_inner());
    let document: Value = serde_json::from_slice(body).map_err(|_| "The look must be a JSON document.".to_string())?;
    if !document.is_object() {
        return Err("The look must be a JSON object.".to_string());
    }
    let name = document.get("name").and_then(Value::as_str).and_then(clean_name);
    let theme_id = match document.get("themeId").and_then(Value::as_str) {
        None => None,
        Some(id) if !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') => Some(id.to_string()),
        Some(_) => return Err("themeId must be a plain name: letters, digits, - and _.".to_string()),
    };
    let face = picture(&document, "face", MAX_PUSHED_FACE_BYTES)?;
    let wallpaper = picture(&document, "wallpaper", crate::theme::MAX_WALLPAPER_BYTES as usize)?;
    let theme = document.get("theme").filter(|v| v.is_object());
    if theme.is_some() && theme_id.is_none() {
        return Err("A theme needs its themeId.".to_string());
    }

    let fresh = data.join("look.new");
    let _ = std::fs::remove_dir_all(&fresh);
    let io = |e: std::io::Error| format!("The look could not be kept: {e}");
    std::fs::create_dir_all(&fresh).map_err(io)?;
    let mut settings = serde_json::Map::new();
    if let Some(n) = &name {
        settings.insert("companionName".into(), json!(n));
    }
    if let Some(id) = &theme_id {
        settings.insert("theme".into(), json!(id));
    }
    std::fs::write(fresh.join("settings.json"), Value::Object(settings).to_string()).map_err(io)?;
    if let Some((bytes, kind)) = &face {
        std::fs::write(fresh.join(format!("avatar.{}", extension(kind))), bytes).map_err(io)?;
    }
    let mut kept_wallpaper = false;
    if let (Some(theme), Some(id)) = (theme, &theme_id) {
        // Only what the page uses is kept; the colours are checked again every time the theme is read.
        let mut kept = serde_json::Map::new();
        for key in ["id", "name", "wallpaperPosition"] {
            if let Some(v) = theme.get(key).filter(|v| v.is_string()) {
                kept.insert(key.into(), v.clone());
            }
        }
        if let Some(colors) = theme.get("colors").filter(|v| v.is_object()) {
            kept.insert("colors".into(), colors.clone());
        }
        let folder = fresh.join("themes").join(id);
        std::fs::create_dir_all(&folder).map_err(io)?;
        if let Some((bytes, kind)) = &wallpaper {
            let file = format!("wallpaper.{}", extension(kind));
            std::fs::write(folder.join(&file), bytes).map_err(io)?;
            kept.insert("wallpaper".into(), json!(file));
            kept_wallpaper = true;
        }
        let text = Value::Object(kept).to_string();
        if text.len() > MAX_THEME_BYTES {
            let _ = std::fs::remove_dir_all(&fresh);
            return Err("The theme is larger than 256 KB.".to_string());
        }
        std::fs::write(folder.join("theme.json"), text).map_err(io)?;
    }
    let live = pushed_folder(data);
    let old = data.join("look.old");
    let _ = std::fs::remove_dir_all(&old);
    if live.exists() {
        std::fs::rename(&live, &old).map_err(io)?;
    }
    if let Err(e) = std::fs::rename(&fresh, &live) {
        let _ = std::fs::rename(&old, &live);
        return Err(io(e));
    }
    let _ = std::fs::remove_dir_all(&old);
    Ok(Stored { name, theme: theme_id, face: face.is_some(), wallpaper: kept_wallpaper })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\nrest-of-a-picture";
    const JPEG: &[u8] = &[0xff, 0xd8, 0xff, 0xe0, 1, 2, 3];

    fn data(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("castle-node-look-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn b64(bytes: &[u8]) -> String {
        base64::engine::general_purpose::STANDARD.encode(bytes)
    }

    #[test]
    fn a_pushed_look_reads_back_like_a_castle_folder() {
        let dir = data("whole");
        let body = json!({
            "name": " Aria ", "themeId": "evening-garden",
            "theme": { "id": "evening-garden", "name": "Evening garden", "colors": { "--background": "#0b1f1c", "--accent": "#d4af37" }, "wallpaperPosition": "center top", "widgets": { "x": 1 } },
            "wallpaper": { "data": b64(JPEG) }, "face": { "data": b64(PNG) }
        });
        let stored = store(&dir, body.to_string().as_bytes()).unwrap();
        assert_eq!(stored, Stored { name: Some("Aria".into()), theme: Some("evening-garden".into()), face: true, wallpaper: true });
        let options = NodeOptions { data_folder: dir.clone(), ..NodeOptions::default() };
        let folder = folder_of(&options).unwrap();
        assert_eq!(name(&folder).as_deref(), Some("Aria"));
        assert_eq!(face(&folder).unwrap(), (PNG.to_vec(), "image/png"));
        let theme = crate::theme::resolve(Some(&folder), None).unwrap();
        assert_eq!((theme.id.as_str(), theme.colors.len(), theme.wallpaper, theme.wallpaper_position.as_str()), ("evening-garden", 2, true, "center top"));
        assert_eq!(crate::theme::wallpaper(&theme).unwrap(), (JPEG.to_vec(), "image/jpeg"));
        let kept = std::fs::read_to_string(folder.join("themes/evening-garden/theme.json")).unwrap();
        assert!(!kept.contains("widgets"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn one_of_castles_own_themes_travels_by_its_id_alone() {
        let dir = data("builtin");
        store(&dir, json!({ "name": "Aria", "themeId": "sunset-shore" }).to_string().as_bytes()).unwrap();
        let theme = crate::theme::resolve(Some(&pushed_folder(&dir)), None).unwrap();
        assert_eq!(theme.id, "sunset-shore");
        assert!(!theme.wallpaper && !has_face(&pushed_folder(&dir)));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_refused_push_leaves_the_old_look() {
        let dir = data("refused");
        store(&dir, json!({ "name": "Aria", "face": { "data": b64(PNG) } }).to_string().as_bytes()).unwrap();
        for bad in [
            json!({ "name": "Other", "face": { "data": b64(b"<svg onload=x>") } }),
            json!({ "name": "Other", "face": { "data": "not base64 !!" } }),
            json!({ "name": "Other", "themeId": "../up" }),
            json!({ "name": "Other", "theme": { "colors": {} } }),
            json!(["not", "an", "object"]),
        ] {
            assert!(store(&dir, bad.to_string().as_bytes()).is_err(), "{bad}");
        }
        let folder = pushed_folder(&dir);
        assert_eq!(name(&folder).as_deref(), Some("Aria"));
        assert!(has_face(&folder));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_file_that_is_not_the_picture_it_is_named_is_not_served() {
        let dir = data("fake");
        std::fs::write(dir.join("settings.json"), r#"{"companionName":"Aria"}"#).unwrap();
        std::fs::write(dir.join("avatar.png"), b"<html>").unwrap();
        assert!(has_face(&dir));
        assert!(face(&dir).is_none());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_followed_castle_wins_over_a_pushed_look() {
        let dir = data("follow");
        store(&dir, json!({ "name": "Pushed" }).to_string().as_bytes()).unwrap();
        let castle = dir.join("castle");
        std::fs::create_dir_all(&castle).unwrap();
        let options = NodeOptions { data_folder: dir.clone(), castle_folder: Some(castle.clone()), ..NodeOptions::default() };
        assert_eq!(folder_of(&options), Some(castle));
        let _ = std::fs::remove_dir_all(dir);
    }
}
