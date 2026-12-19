//! A Castle theme for the node's page. Castle keeps a theme as a folder: `theme.json` (its `colors` are
//! CSS variables such as `--background`, `--text`, `--accent`) and a wallpaper picture beside it. The node
//! is pointed at such a folder (`themeFolder` in node.json) and the page wears it, or it follows a Castle on
//! the same machine (`castleFolder`: Castle's settings folder) and wears whichever theme Castle has chosen.
//! Everything is read on every call, so an edit to the theme or a change of theme shows at the next look.
//!
//! Only colours and one picture are taken; the rest of a Castle theme (widgets, motion, sound) is Castle's.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value;

/// A theme.json larger than this is not a theme.
const MAX_THEME_BYTES: u64 = 256 * 1024;
/// A wallpaper larger than this is not sent.
pub const MAX_WALLPAPER_BYTES: u64 = 8 * 1024 * 1024;
const MAX_COLORS: usize = 64;
const MAX_VALUE: usize = 160;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Theme {
    pub id: String,
    pub name: String,
    /// CSS variable name -> value, only the ones that passed `safe_color`.
    pub colors: BTreeMap<String, String>,
    pub wallpaper: bool,
    pub wallpaper_position: String,
    #[serde(skip)]
    pub wallpaper_file: Option<PathBuf>,
}

/// A variable name is `--` and small letters, digits and dashes.
fn safe_name(name: &str) -> bool {
    name.len() > 2 && name.len() <= 48 && name.starts_with("--") && name[2..].chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// A value is a colour or a length: no address to fetch, nothing that could end the declaration.
fn safe_value(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_VALUE
        && !value.to_ascii_lowercase().contains("url(")
        && value.chars().all(|c| c.is_ascii_alphanumeric() || " #(),.%-/".contains(c))
}

fn picture_type(file: &Path) -> Option<&'static str> {
    match file.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" => Some("image/jpeg"),
        "png" => Some("image/png"),
        "webp" => Some("image/webp"),
        _ => None,
    }
}

/// The wallpaper named in theme.json, when it is a plain picture file inside the theme's own folder.
fn wallpaper_in(folder: &Path, named: Option<&str>) -> Option<PathBuf> {
    let name = named?;
    if name.is_empty() || name.contains(['/', '\\', ':']) || name.contains("..") {
        return None;
    }
    let file = folder.join(name);
    picture_type(&file)?;
    let meta = std::fs::metadata(&file).ok()?;
    (meta.is_file() && meta.len() <= MAX_WALLPAPER_BYTES).then_some(file)
}

/// The theme in a folder, or None when there is no usable theme there.
pub fn read(folder: &Path) -> Option<Theme> {
    let file = folder.join("theme.json");
    if std::fs::metadata(&file).ok()?.len() > MAX_THEME_BYTES {
        return None;
    }
    let text = std::fs::read_to_string(&file).ok()?;
    let json: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let mut theme = from_json(&json)?;
    theme.wallpaper_file = wallpaper_in(folder, json.get("wallpaper").and_then(Value::as_str));
    theme.wallpaper = theme.wallpaper_file.is_some();
    Some(theme)
}

/// A theme's id, name and safe colours from its JSON; no wallpaper.
fn from_json(json: &Value) -> Option<Theme> {
    let colors: BTreeMap<String, String> = json
        .get("colors")?
        .as_object()?
        .iter()
        .filter_map(|(name, value)| Some((name.clone(), value.as_str()?.trim().to_string())))
        .filter(|(name, value)| safe_name(name) && safe_value(value))
        .take(MAX_COLORS)
        .collect();
    if colors.is_empty() {
        return None;
    }
    let word = |key: &str, max: usize| json.get(key).and_then(Value::as_str).unwrap_or("").chars().filter(|c| !c.is_control()).take(max).collect::<String>();
    let position = word("wallpaperPosition", 40);
    Some(Theme {
        id: word("id", 64),
        name: word("name", 80),
        colors,
        wallpaper: false,
        wallpaper_position: if safe_value(&position) { position } else { "center".into() },
        wallpaper_file: None,
    })
}

/// The colours of the themes Castle ships with (id, name, colors), copied from Castle's own theme files at
/// the time this node was built. Their pictures are inside Castle's program and are not here.
const CASTLE_BUILT_IN: &str = include_str!("../page/castle-themes.json");

/// One of Castle's own themes by id: its colours, no wallpaper.
pub fn built_in(id: &str) -> Option<Theme> {
    let all: Value = serde_json::from_str(CASTLE_BUILT_IN).ok()?;
    all.as_array()?.iter().find(|t| t.get("id").and_then(Value::as_str) == Some(id)).and_then(from_json)
}

/// Castle's settings file is read for one word only: the id of the chosen theme.
const MAX_SETTINGS_BYTES: u64 = 4 * 1024 * 1024;

/// The folder of the theme Castle has chosen: `<castle>/themes/<id>`, where the id is `theme` in
/// `<castle>/settings.json`. None when Castle wears a built-in theme (those are inside its program, not on
/// disk), or when the id is not a plain name.
pub fn chosen_in(castle: &Path) -> Option<PathBuf> {
    let folder = castle.join("themes").join(chosen_id(castle)?);
    folder.join("theme.json").is_file().then_some(folder)
}

/// The id of the theme Castle has chosen, when it is a plain name.
pub fn chosen_id(castle: &Path) -> Option<String> {
    let file = castle.join("settings.json");
    if std::fs::metadata(&file).ok()?.len() > MAX_SETTINGS_BYTES {
        return None;
    }
    let text = std::fs::read_to_string(&file).ok()?;
    let json: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let id = json.get("theme")?.as_str()?;
    if id.is_empty() || id.len() > 64 || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return None;
    }
    Some(id.to_string())
}

/// The theme the page wears. Following a Castle: the chosen theme from its folder on disk (the member's own
/// themes, with the wallpaper), else Castle's own theme of that id by its colours. Otherwise, or when that
/// gives nothing, the fixed folder.
pub fn resolve(castle: Option<&Path>, fixed: Option<&Path>) -> Option<Theme> {
    let followed = castle.and_then(|c| chosen_in(c).as_deref().and_then(read).or_else(|| chosen_id(c).as_deref().and_then(built_in)));
    followed.or_else(|| fixed.and_then(read))
}

/// Which folder the page wears: the theme Castle has chosen when the node follows a Castle (`castleFolder`)
/// and that theme is on disk, else the fixed one (`themeFolder`).
pub fn folder_of(castle: Option<&Path>, fixed: Option<&Path>) -> Option<PathBuf> {
    castle.and_then(chosen_in).or_else(|| fixed.map(Path::to_path_buf))
}

/// The wallpaper's bytes and content type.
pub fn wallpaper(theme: &Theme) -> Option<(Vec<u8>, &'static str)> {
    let file = theme.wallpaper_file.as_deref()?;
    Some((std::fs::read(file).ok()?, picture_type(file)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str, theme: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("castle-node-theme-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("theme.json"), theme).unwrap();
        dir
    }

    #[test]
    fn a_castle_theme_gives_its_colours_and_its_wallpaper() {
        let dir = folder("whole", r##"{"id":"soul","name":"Soul","wallpaper":"wall.jpg","wallpaperPosition":"center top",
            "colors":{"--background":"#050b1f","--line":"rgba(150, 190, 255, 0.34)","--glass-blur":"12px"},"widgets":{}}"##);
        std::fs::write(dir.join("wall.jpg"), b"picture").unwrap();
        let theme = read(&dir).unwrap();
        assert_eq!((theme.id.as_str(), theme.name.as_str()), ("soul", "Soul"));
        assert_eq!(theme.colors.len(), 3);
        assert_eq!(theme.colors["--line"], "rgba(150, 190, 255, 0.34)");
        assert!(theme.wallpaper);
        assert_eq!(theme.wallpaper_position, "center top");
        assert_eq!(wallpaper(&theme).unwrap(), (b"picture".to_vec(), "image/jpeg"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_value_that_could_fetch_or_break_out_is_left_out() {
        let dir = folder("unsafe", r##"{"colors":{"--background":"#000","--a":"url(http://x/y.png)","--b":"red; } body { display:none",
            "background":"#fff","--C":"#fff","--d":"var(--x)"}}"##);
        let theme = read(&dir).unwrap();
        assert_eq!(theme.colors.keys().collect::<Vec<_>>(), ["--background", "--d"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_wallpaper_outside_the_folder_or_not_a_picture_is_not_taken() {
        for name in ["../secret.jpg", "C:\\x.png", "sub/wall.jpg", "notes.txt", "missing.jpg"] {
            let dir = folder("wall", &format!(r##"{{"wallpaper":{name:?},"colors":{{"--background":"#000"}}}}"##));
            std::fs::write(dir.join("notes.txt"), b"x").unwrap();
            let theme = read(&dir).unwrap();
            assert!(!theme.wallpaper, "{name}");
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn the_theme_castle_has_chosen_is_followed_and_a_change_is_seen_at_once() {
        let castle = std::env::temp_dir().join(format!("castle-node-castle-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&castle);
        for id in ["soul", "moon"] {
            std::fs::create_dir_all(castle.join("themes").join(id)).unwrap();
            std::fs::write(castle.join("themes").join(id).join("theme.json"), format!(r##"{{"id":"{id}","colors":{{"--background":"#000"}}}}"##)).unwrap();
        }
        let fixed = castle.join("themes").join("moon");
        assert_eq!(folder_of(Some(&castle), None), None, "no settings file yet");
        std::fs::write(castle.join("settings.json"), r#"{"theme":"soul","other":{"password":"not read"}}"#).unwrap();
        assert_eq!(read(&folder_of(Some(&castle), None).unwrap()).unwrap().id, "soul");
        std::fs::write(castle.join("settings.json"), r#"{"theme":"moon"}"#).unwrap();
        assert_eq!(read(&folder_of(Some(&castle), None).unwrap()).unwrap().id, "moon");
        // one of Castle's own themes is not on disk: it is worn by its colours, without a wallpaper
        std::fs::write(castle.join("settings.json"), r#"{"theme":"constellation"}"#).unwrap();
        assert_eq!(folder_of(Some(&castle), None), None);
        let own = resolve(Some(&castle), Some(&fixed)).unwrap();
        assert_eq!((own.id.as_str(), own.colors["--accent"].as_str(), own.wallpaper), ("constellation", "#8fb8ff", false));
        // an id nobody knows: the fixed folder
        std::fs::write(castle.join("settings.json"), r#"{"theme":"nowhere"}"#).unwrap();
        assert_eq!(resolve(Some(&castle), Some(&fixed)).unwrap().id, "moon");
        assert_eq!(resolve(Some(&castle), None), None);
        // an id that is not a plain name never leaves the themes folder
        for bad in [r#"{"theme":"../soul"}"#, r#"{"theme":"themes\soul"}"#, r#"{"theme":""}"#, r#"{"theme":5}"#] {
            std::fs::write(castle.join("settings.json"), bad).unwrap();
            assert_eq!(folder_of(Some(&castle), None), None, "{bad}");
        }
        let _ = std::fs::remove_dir_all(castle);
    }

    #[test]
    fn every_theme_castle_ships_with_can_be_worn() {
        let all: Value = serde_json::from_str(CASTLE_BUILT_IN).unwrap();
        let ids: Vec<&str> = all.as_array().unwrap().iter().map(|t| t["id"].as_str().unwrap()).collect();
        assert_eq!(ids.len(), 14);
        for id in ids {
            let theme = built_in(id).unwrap();
            let given = all.as_array().unwrap().iter().find(|t| t["id"] == id).unwrap()["colors"].as_object().unwrap().len();
            assert_eq!(theme.colors.len(), given, "{id}: a colour was dropped");
            for must in ["--background", "--text", "--accent"] {
                assert!(theme.colors.contains_key(must), "{id} has no {must}");
            }
        }
        assert!(built_in("a-theme-of-my-own").is_none());
    }

    #[test]
    fn no_theme_file_or_no_colours_is_no_theme() {
        assert!(read(&std::env::temp_dir().join("castle-node-theme-none")).is_none());
        let dir = folder("empty", r#"{"id":"x","colors":{}}"#);
        assert!(read(&dir).is_none());
        let _ = std::fs::remove_dir_all(dir);
    }
}
