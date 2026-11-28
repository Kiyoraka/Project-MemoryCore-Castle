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

// ---------- offers (Stage 4, the Portfolio's E.150): his review first, private until switched on ----------

/// What the offer sheet sends.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfferIn {
    pub kind: String,
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub price_usd: String,
    pub paid_by: String,
    pub audience: String,
    #[serde(default)]
    pub words: String,
    #[serde(default)]
    pub pictures: Vec<String>,
    #[serde(default)]
    pub needs: Vec<serde_json::Value>,
}

const MAX_BUNDLE: u64 = 50 * 1024 * 1024;

fn plain_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 128 && !s.contains("..") && !s.contains(['/', '\\', ':']) && s.trim() == s
}

/// Where one of the member's OWN items lives: (the folder to zip, or the workflow.json file). A bought
/// item is never found here (workflows: source "yours" only; the other kinds are the member's own folders).
pub fn item_path(settings_folder: &Path, memory: Option<&Path>, kind: &str, id: &str) -> Result<std::path::PathBuf, String> {
    match kind {
        "theme" => crate::themes::list(settings_folder)
            .into_iter()
            .find(|t| t.folder == id || t.theme.as_ref().and_then(|v| v.get("id")).and_then(|v| v.as_str()) == Some(id))
            .map(|t| settings_folder.join("themes").join(t.folder))
            .filter(|p| p.join("theme.json").is_file())
            .ok_or_else(|| "That theme is not one of yours.".to_string()),
        "world" if plain_name(id) => memory.map(|m| m.join("worlds").join(id)).filter(|p| p.join("world.json").is_file()).ok_or_else(|| "That world is not one of yours.".to_string()),
        "skill" => {
            let (plugin, name) = id.split_once('/').ok_or("That skill is not one of yours.")?;
            if !plain_name(plugin) || !plain_name(name) || plugin == "castle" {
                return Err("That skill is not one of yours.".into());
            }
            memory.map(|m| m.join("plugins").join(plugin).join("skills").join(name)).filter(|p| p.join("SKILL.md").is_file()).ok_or_else(|| "That skill is not one of yours.".to_string())
        }
        "workflow" => crate::workflows::list(settings_folder)
            .into_iter()
            .find(|e| e.id == id && e.source == "yours")
            .map(|e| settings_folder.join("workflows").join(e.id).join("workflow.json"))
            .filter(|p| p.is_file())
            .ok_or_else(|| "That workflow is not one of yours.".to_string()),
        _ => Err("That is not a kind of technology Castle offers.".into()),
    }
}

/// A folder as a zip with its files at the top (the marker - theme.json, world.json, SKILL.md - first
/// level), 50 MB at most.
pub fn zip_folder(dir: &Path) -> Result<Vec<u8>, String> {
    use std::io::Write;
    let mut files = Vec::new();
    fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, std::path::PathBuf)>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, base, out);
            } else if let Ok(rel) = p.strip_prefix(base) {
                out.push((rel.to_string_lossy().replace('\\', "/"), p));
            }
        }
    }
    walk(dir, dir, &mut files);
    files.sort();
    let total: u64 = files.iter().filter_map(|(_, p)| std::fs::metadata(p).ok()).map(|m| m.len()).sum();
    if total > MAX_BUNDLE {
        return Err("It is larger than 50 MB, too big to offer.".into());
    }
    let mut out = std::io::Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut out);
        let options = zip::write::SimpleFileOptions::default();
        for (name, path) in files {
            zip.start_file(name, options).map_err(|_| "It could not be packed.".to_string())?;
            zip.write_all(&std::fs::read(&path).map_err(|_| "It could not be read.".to_string())?).map_err(|_| "It could not be packed.".to_string())?;
        }
        zip.finish().map_err(|_| "It could not be packed.".to_string())?;
    }
    Ok(out.into_inner())
}

/// The offer's price in dollars ("2", "2.50"), USD 1 to 9,999 (a points-only item names one too).
pub fn offer_price(typed: &str) -> Result<String, String> {
    let t = typed.trim();
    let ok = t.split_once('.').map_or(t.chars().all(|c| c.is_ascii_digit()) && !t.is_empty(), |(a, b)| !a.is_empty() && a.chars().all(|c| c.is_ascii_digit()) && b.len() <= 2 && b.chars().all(|c| c.is_ascii_digit()));
    match t.parse::<f64>() {
        Ok(v) if ok && (1.0..=9999.0).contains(&v) => Ok(format!("{v:.2}")),
        _ => Err("Set a price from 1 to 9,999 US dollars.".into()),
    }
}

/// The multipart form of an offer, built from the member's own item only.
pub fn offer_form(o: &OfferIn, item: &Path) -> Result<reqwest::blocking::multipart::Form, String> {
    use reqwest::blocking::multipart::{Form, Part};
    if !["money", "points", "either"].contains(&o.paid_by.as_str()) || !["everyone", "rulers"].contains(&o.audience.as_str()) {
        return Err("Choose how it is paid and who it is for.".into());
    }
    if o.pictures.is_empty() || o.pictures.len() > 3 {
        return Err("Add one to three pictures of it.".into());
    }
    let words = o.words.trim();
    if words.is_empty() || words.chars().count() > 400 {
        return Err("Say in a few words (under 400 letters) what it does.".into());
    }
    let price = offer_price(&o.price_usd)?;
    let file = if o.kind == "workflow" {
        Part::bytes(std::fs::read(item).map_err(|_| "The workflow could not be read.".to_string())?).file_name("workflow.json").mime_str("application/json").map_err(|_| "It could not be sent.".to_string())?
    } else {
        Part::bytes(zip_folder(item)?).file_name(format!("{}.zip", o.kind)).mime_str("application/zip").map_err(|_| "It could not be sent.".to_string())?
    };
    let mut form = Form::new()
        .text("kind", o.kind.clone())
        .text("itemRef", o.id.clone())
        .text("title", o.title.trim().chars().take(120).collect::<String>())
        .part("file", file)
        .text("priceUsd", price)
        .text("paidBy", o.paid_by.clone())
        .text("audience", o.audience.clone())
        .text("words", words.to_string())
        .text("needs", serde_json::to_string(&o.needs).unwrap_or_else(|_| "[]".into()))
        .text("gift", "false");
    for p in &o.pictures {
        form = form.part("pictures", crate::market_shop::picture_part(p, "offer")?);
    }
    Ok(form)
}

/// Sends an offer for Kiyo's review: it starts private, and goes on sale only once he approves it and
/// the member switches it on. Answers { id, status, version }.
#[tauri::command]
pub async fn tech_offer(offer: OfferIn, store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<serde_json::Value, String> {
    let folder = store.folder();
    let memory = store.get().memory_folder.map(std::path::PathBuf::from);
    tauri::async_runtime::spawn_blocking(move || {
        let item = item_path(&folder, memory.as_deref(), &offer.kind, &offer.id)?;
        let form = offer_form(&offer, &item)?;
        let base = crate::signin::portfolio();
        crate::market_shop::answer(crate::market_shop::client(std::time::Duration::from_secs(120))?.post(format!("{base}/api/member/market/offers")).bearer_auth(crate::market_shop::token()?).multipart(form).send())
    })
    .await
    .map_err(|_| "The offer could not be sent.".to_string())?
}

/// The member's own offers and where each stands.
#[tauri::command]
pub async fn tech_offers_mine() -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(|| crate::market_shop::call(&crate::signin::portfolio(), &crate::market_shop::token()?, reqwest::Method::GET, "/api/member/market/offers/mine", None))
        .await
        .map_err(|_| "Your offers could not be read.".to_string())?
}

/// Puts an approved offer on sale, or takes it off.
#[tauri::command]
pub async fn tech_offer_switch(id: String, on: bool) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let path = format!("/api/member/market/offers/{}/switch", crate::market_shop::plain(&id)?);
        crate::market_shop::call(&crate::signin::portfolio(), &crate::market_shop::token()?, reqwest::Method::POST, &path, Some(serde_json::json!({ "on": on })))
    })
    .await
    .map_err(|_| "The offer could not be switched.".to_string())?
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

    #[test]
    fn an_offer_packs_only_the_members_own_item_with_its_marker_on_top() {
        let settings = temp("offer-settings");
        let memory = temp("offer-memory");
        std::fs::create_dir_all(memory.join("worlds/isle/hd")).unwrap();
        std::fs::write(memory.join("worlds/isle/world.json"), "{\"slug\":\"isle\",\"title\":\"Isle\"}").unwrap();
        std::fs::write(memory.join("worlds/isle/hd/a.glb"), b"glb").unwrap();
        let dir = item_path(&settings, Some(&memory), "world", "isle").unwrap();
        let bytes = zip_folder(&dir).unwrap();
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        let names: Vec<String> = (0..zip.len()).map(|i| zip.by_index(i).unwrap().name().to_string()).collect();
        assert_eq!(names, vec!["hd/a.glb".to_string(), "world.json".to_string()]);
        // nothing outside the member's own places, nothing of Castle's own
        assert!(item_path(&settings, Some(&memory), "world", "../worlds").is_err());
        assert!(item_path(&settings, Some(&memory), "skill", "castle/shard").is_err());
        assert!(item_path(&settings, Some(&memory), "workflow", "poster").is_err(), "a built-in workflow is not the member's");
        assert!(item_path(&settings, Some(&memory), "pack", "x").is_err());
    }

    #[test]
    fn an_offer_names_a_dollar_price_its_pictures_and_its_words() {
        assert_eq!(offer_price("2").unwrap(), "2.00");
        assert_eq!(offer_price("9.5").unwrap(), "9.50");
        assert!(offer_price("0.50").is_err() && offer_price("10000").is_err() && offer_price("2.505").is_err() && offer_price("abc").is_err());
        let item = temp("offer-file").join("workflow.json");
        std::fs::write(&item, "{}").unwrap();
        let o = |pictures: Vec<String>, words: &str| OfferIn { kind: "workflow".into(), id: "crop".into(), title: "Crop".into(), price_usd: "2".into(), paid_by: "points".into(), audience: "everyone".into(), words: words.into(), pictures, needs: vec![] };
        assert!(offer_form(&o(vec![], "Crops."), &item).unwrap_err().contains("pictures"));
        assert!(offer_form(&o(vec!["a.png".into()], " "), &item).unwrap_err().contains("words"));
        let bad = OfferIn { paid_by: "barter".into(), ..o(vec!["a.png".into()], "Crops.") };
        assert!(offer_form(&bad, &item).is_err());
    }
}
