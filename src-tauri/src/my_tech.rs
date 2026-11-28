//! MY TECH (Knowledge as Currency, Stage 4): the technology a member MADE in their own Castle, which a
//! ruler may offer. Read on this computer only, from where each kind lives:
//!
//! - themes: `<settings>/themes/<folder>/theme.json` (built-in themes are bundled, never on disk)
//! - worlds: `<memory>/worlds/<slug>/world.json` (built-in worlds are bundled)
//! - skills: `<memory>/plugins/<plugin>/skills/<name>/SKILL.md`, every plugin but Castle's own
//! - workflows: `<settings>/workflows/<id>/workflow.json` whose source is "yours" (a bought one carries
//!   its `origin.json` and is left out; built-ins are compiled in)
//!
//! A kind is read from where the file lives, never chosen. Room packs are built outside Castle and
//! offered from their own folder, so they are not listed here. Nothing is sent anywhere by this module.

use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

/// One thing the member made.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MyTech {
    /// theme | world | skill | workflow
    pub kind: String,
    /// its id within its kind (a skill: "plugin/name")
    pub id: String,
    pub title: String,
    /// one line saying what it is, when the file says
    pub line: String,
    /// blocks of a workflow (an asteroid at five or fewer), else None
    pub blocks: Option<usize>,
}

fn text(v: &serde_json::Value, key: &str) -> String {
    v.get(key).and_then(|x| x.as_str()).map(str::trim).unwrap_or("").to_string()
}

/// The member's own themes: every theme on disk that reads (one that does not is left out).
pub fn themes(settings_folder: &Path) -> Vec<MyTech> {
    crate::themes::list(settings_folder)
        .into_iter()
        .filter_map(|t| {
            let theme = t.theme?;
            let id = Some(text(&theme, "id")).filter(|s| !s.is_empty()).unwrap_or(t.folder.clone());
            let title = Some(text(&theme, "name")).filter(|s| !s.is_empty()).unwrap_or(id.clone());
            Some(MyTech { kind: "theme".into(), id, title, line: text(&theme, "description"), blocks: None })
        })
        .collect()
}

/// The member's own worlds.
pub fn worlds(memory: &Path) -> Vec<MyTech> {
    crate::worlds::list(memory)
        .into_iter()
        .map(|w| {
            let title = Some(text(&w.manifest, "title")).filter(|s| !s.is_empty()).unwrap_or(w.slug.clone());
            MyTech { kind: "world".into(), id: w.slug, title, line: text(&w.manifest, "line"), blocks: None }
        })
        .collect()
}

/// The member's own skills: every skill on disk but Castle's built-in plugin.
pub fn skills(memory: &Path) -> Vec<MyTech> {
    let mut seen: BTreeMap<(String, String), String> = BTreeMap::new();
    for ((plugin, name, path), (text, _)) in crate::mirror::skills_on_disk(memory) {
        if plugin == "castle" {
            continue;
        }
        let entry = seen.entry((plugin, name)).or_default();
        if path == "SKILL.md" {
            *entry = crate::mirror::skill_description(&text).unwrap_or_default();
        }
    }
    seen.into_iter().map(|((plugin, name), line)| MyTech { kind: "skill".into(), id: format!("{plugin}/{name}"), title: name, line, blocks: None }).collect()
}

/// The member's own workflows: those Castle reads as "yours" (never built-in, never bought).
pub fn workflows(settings_folder: &Path) -> Vec<MyTech> {
    crate::workflows::list(settings_folder)
        .into_iter()
        .filter(|e| e.source == "yours" && e.error.is_none())
        .filter_map(|e| {
            let w = e.workflow?;
            let title = Some(text(&w, "name")).filter(|s| !s.is_empty()).unwrap_or(e.id.clone());
            let blocks = w.get("blocks").and_then(|b| b.as_array()).map(Vec::len);
            Some(MyTech { kind: "workflow".into(), id: e.id, title, line: text(&w, "description"), blocks })
        })
        .collect()
}

/// Everything the member made, by kind: themes, worlds, skills, workflows.
pub fn collect(settings_folder: &Path, memory: Option<&Path>) -> Vec<MyTech> {
    let mut all = themes(settings_folder);
    if let Some(m) = memory {
        all.extend(worlds(m));
        all.extend(skills(m));
    }
    all.extend(workflows(settings_folder));
    all
}

#[tauri::command]
pub async fn my_tech(store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<Vec<MyTech>, String> {
    let folder = store.folder();
    let memory = store.get().memory_folder.map(std::path::PathBuf::from);
    tauri::async_runtime::spawn_blocking(move || collect(&folder, memory.as_deref())).await.map_err(|_| "Your technology could not be read.".to_string())
}

/// Sends an offer for Kiyo's review. The door is the Portfolio's (Stage 4's contract) and is not open
/// yet: until it is, nothing is sent and the item stays private. The offer is never kept by Castle.
#[tauri::command]
pub async fn tech_offer(offer: serde_json::Value) -> Result<(), String> {
    let _ = offer;
    Err("The Portfolio's shelf is not open yet, so nothing was sent. It stays private until offers open.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("castle-mytech-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn only_what_the_member_made_is_listed() {
        let settings = temp("settings");
        let memory = temp("memory");
        // a skill of the member's own, and Castle's built-in one
        std::fs::create_dir_all(memory.join("plugins/mine/skills/greet")).unwrap();
        std::fs::write(memory.join("plugins/mine/skills/greet/SKILL.md"), "---\nname: greet\ndescription: Says hello.\n---\nHello.").unwrap();
        std::fs::create_dir_all(memory.join("plugins/castle/skills/shard")).unwrap();
        std::fs::write(memory.join("plugins/castle/skills/shard/SKILL.md"), "---\nname: shard\n---\n").unwrap();
        let skills = skills(&memory);
        assert_eq!(skills.len(), 1);
        assert_eq!((skills[0].id.as_str(), skills[0].title.as_str(), skills[0].kind.as_str()), ("mine/greet", "greet", "skill"));
        // nothing on disk: no themes, no worlds; the built-in workflows are never listed
        let all = collect(&settings, Some(&memory));
        assert!(all.iter().all(|t| t.kind == "skill"), "{all:?}");
        assert!(workflows(&settings).is_empty());
    }
}
