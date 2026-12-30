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

use crate::answer::{self, Within};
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
        .filter(|t| !bought(&settings_folder.join("themes").join(&t.folder)))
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
        .filter(|w| !bought(&memory.join("worlds").join(&w.slug)))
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
        if plugin == "castle" || bought(&memory.join("plugins").join(&plugin).join("skills").join(&name)) {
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

/// The mark an item that came by research carries beside it ({"source":"bought"}), like a bought workflow's.
const ORIGIN: &str = "origin.json";

fn bought(dir: &Path) -> bool {
    std::fs::read_to_string(dir.join(ORIGIN)).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()).is_some_and(|o| o.get("source").and_then(|s| s.as_str()) == Some("bought"))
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

/// The room a thing was made for (Stage 5): a theme circles THEME, a world WORLD, a skill the companion's
/// CHAT, a workflow the room its workflow.json names, else STUDIO. Pure but for reading the workflow.
pub fn room_for(kind: &str, item: &Path) -> String {
    let named = || -> Option<String> {
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(item).ok()?).ok()?;
        let r = v.get("room")?.as_str()?.trim().to_ascii_lowercase();
        (!r.is_empty() && r.len() <= 64 && r.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')).then_some(r)
    };
    match kind {
        "theme" => "theme".into(),
        "world" => "world".into(),
        "skill" => "chat".into(),
        _ => named().unwrap_or_else(|| "studio".into()),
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
        .text("room", room_for(&o.kind, item))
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
        crate::market_shop::answer(crate::market_shop::client(std::time::Duration::from_secs(120))?.post(format!("{base}/api/member/market/offers")).bearer_auth(crate::market_shop::token()?).multipart(form).send(), std::time::Duration::from_secs(120))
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

// ---------- the tree: a ruler's items, research, download, install by kind, report ----------

/// A folder name free under `root`, from a wished one (letters, digits, - and _; "item" when empty).
fn free_folder(root: &Path, wish: &str) -> String {
    let base: String = wish.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c.to_ascii_lowercase() } else { '-' }).collect::<String>().trim_matches('-').chars().take(60).collect();
    let base = if base.is_empty() { "item".to_string() } else { base };
    if !root.join(&base).exists() {
        return base;
    }
    (2..10_000).map(|n| format!("{base}-{n}")).find(|n| !root.join(n).exists()).unwrap_or_else(|| format!("{base}-x"))
}

/// Installs a researched item where its kind belongs, never over the member's own: a theme into
/// `<settings>/themes`, a world into `<memory>/worlds`, a skill into `<memory>/plugins/bought/skills`,
/// a workflow into STUDIO (its origin.json), each with the bought mark. `sha` is the shelf's
/// X-Item-Sha256, checked before anything is written. Answers where it went.
pub fn install_item(settings_folder: &Path, memory: Option<&Path>, item_id: &str, kind: &str, title: &str, bytes: &[u8], sha: &str) -> Result<String, String> {
    if sha.is_empty() || crate::packs::sha256_hex(bytes) != sha.to_lowercase() {
        return Err("What came down does not match what the shelf said, so nothing was installed.".into());
    }
    if kind == "workflow" {
        let workflow: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| "The workflow could not be read.".to_string())?;
        return crate::workflows::install_bought(settings_folder, &format!("tech-{item_id}"), workflow);
    }
    let (root, marker) = match kind {
        "theme" => (settings_folder.join("themes"), "theme.json"),
        "world" => (memory.ok_or("Choose your memory folder first.")?.join("worlds"), "world.json"),
        "skill" => (memory.ok_or("Choose your memory folder first.")?.join("plugins").join("bought").join("skills"), "SKILL.md"),
        _ => return Err("That is not a kind of technology Castle installs.".into()),
    };
    std::fs::create_dir_all(&root).map_err(|_| "Its place could not be made.".to_string())?;
    let staging = root.join(format!(".download-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&staging);
    let result = (|| {
        crate::packs::unzip_pack(bytes, &staging).map_err(|p| p.words())?;
        if !staging.join(marker).is_file() {
            return Err(format!("It has no {marker} at its top, so it is not a {kind}."));
        }
        std::fs::write(staging.join(ORIGIN), serde_json::json!({ "source": "bought", "item": item_id }).to_string()).map_err(|_| "It could not be marked.".to_string())?;
        let name = free_folder(&root, title);
        std::fs::rename(&staging, root.join(&name)).map_err(|_| "It could not be put in its place.".to_string())?;
        Ok(name)
    })();
    let _ = std::fs::remove_dir_all(&staging);
    result
}

fn tree_get(path: &str) -> Result<serde_json::Value, String> {
    crate::market_shop::call(&crate::signin::portfolio(), &crate::market_shop::token()?, reqwest::Method::GET, path, None)
}

/// The universe (Stage 5, E.151): every galaxy, its rulers and forming stars, their groups, rooms and
/// things - one read with the member's own card.
#[tauri::command]
pub async fn tech_universe() -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(|| tree_get("/api/member/tech/universe")).await.map_err(|_| "The sky could not be read.".to_string())?
}

fn star_put(path: &str, body: serde_json::Value) -> Result<serde_json::Value, String> {
    crate::market_shop::call(&crate::signin::portfolio(), &crate::market_shop::token()?, reqwest::Method::PUT, path, Some(body))
}

/// The member's star as the Portfolio keeps it: { country, label, arrangement, savedAt, state }.
#[tauri::command]
pub async fn tech_star() -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(|| tree_get("/api/member/tech/star")).await.map_err(|_| "Your star could not be read.".to_string())?
}

/// The country the ruler declares ("" = Wanderers): an ISO 3166-1 alpha-2 code.
#[tauri::command]
pub async fn tech_star_country(country: String) -> Result<serde_json::Value, String> {
    let c = country.trim().to_ascii_uppercase();
    if !(c.is_empty() || (c.len() == 2 && c.chars().all(|x| x.is_ascii_uppercase()))) {
        return Err("That is not a country code.".into());
    }
    tauri::async_runtime::spawn_blocking(move || star_put("/api/member/tech/star/country", serde_json::json!({ "country": c }))).await.map_err(|_| "Your country could not be saved.".to_string())?
}

/// The ruler's own groups and rooms for the sky (the last one sent is kept whole).
#[tauri::command]
pub async fn tech_star_arrangement(arrangement: serde_json::Value) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || star_put("/api/member/tech/star/arrangement", arrangement)).await.map_err(|_| "Your groups could not be sent.".to_string())?
}

/// A ruler's items in the tree (or every ruler's when none is named).
#[tauri::command]
pub async fn tech_items(ruler: Option<u64>) -> Result<serde_json::Value, String> {
    let path = match ruler {
        Some(n) => format!("/api/member/tech/items?ruler={n}"),
        None => "/api/member/tech/items".to_string(),
    };
    tauri::async_runtime::spawn_blocking(move || tree_get(&path)).await.map_err(|_| "The tree could not be read.".to_string())?
}

/// Research: by points (owned at once, the points landing on the maker's card) or by money (the
/// Marketplace's checkout: the answer carries the page to open; points take money off his share only).
#[tauri::command]
pub async fn tech_research(id: String, by: String, points: Option<i64>) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if !["money", "points"].contains(&by.as_str()) {
            return Err("Choose points or money.".to_string());
        }
        let path = format!("/api/member/tech/items/{}/research", crate::market_shop::plain(&id)?);
        let mut body = serde_json::json!({ "by": by });
        if let Some(p) = points.filter(|p| *p > 0) {
            body["points"] = serde_json::json!(p);
        }
        crate::market_shop::call(&crate::signin::portfolio(), &crate::market_shop::token()?, reqwest::Method::POST, &path, Some(body))
    })
    .await
    .map_err(|_| "The research could not finish.".to_string())?
}

/// Downloads an owned item byte for byte and installs it by its kind (checked by its sha256 first).
#[tauri::command]
pub async fn tech_install(id: String, kind: String, title: String, store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<String, String> {
    let folder = store.folder();
    let memory = store.get().memory_folder.map(std::path::PathBuf::from);
    tauri::async_runtime::spawn_blocking(move || {
        let base = crate::signin::portfolio();
        let path = format!("{base}/api/member/tech/items/{}/download", crate::market_shop::plain(&id)?);
        let r = crate::market_shop::client(std::time::Duration::from_secs(120))?.get(path).bearer_auth(crate::market_shop::token()?).send().map_err(|_| "The tree could not be reached.".to_string())?;
        let status = r.status().as_u16();
        let sha = r.headers().get("X-Item-Sha256").and_then(|h| h.to_str().ok()).unwrap_or("").to_string();
        let bytes = r.bytes_within(answer::DOWNLOAD, std::time::Duration::from_secs(120)).map_err(|_| "The download stopped.".to_string())?;
        if status != 200 {
            return Err(crate::market_shop::words_for(status, &String::from_utf8_lossy(&bytes)));
        }
        install_item(&folder, memory.as_deref(), &id, &kind, &title, &bytes, &sha)
    })
    .await
    .map_err(|_| "The install stopped.".to_string())?
}

/// "It does not start": reported once per buyer; enough reports pause the item for his refund.
#[tauri::command]
pub async fn tech_report(id: String) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let path = format!("/api/member/tech/items/{}/report", crate::market_shop::plain(&id)?);
        crate::market_shop::call(&crate::signin::portfolio(), &crate::market_shop::token()?, reqwest::Method::POST, &path, Some(serde_json::json!({})))
    })
    .await
    .map_err(|_| "The report could not be sent.".to_string())?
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

    fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
        use std::io::Write;
        let mut out = std::io::Cursor::new(Vec::new());
        {
            let mut zip = zip::ZipWriter::new(&mut out);
            for (name, bytes) in files {
                zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
                zip.write_all(bytes).unwrap();
            }
            zip.finish().unwrap();
        }
        out.into_inner()
    }

    #[test]
    fn a_researched_item_installs_in_its_place_marked_bought_and_never_over_the_members_own() {
        let settings = temp("tree-settings");
        let memory = temp("tree-memory");
        let theme = zip_of(&[("theme.json", br#"{"id":"aurora","name":"Aurora"}"#), ("wallpaper.png", b"png")]);
        let sha = crate::packs::sha256_hex(&theme);
        // the member's own Aurora is already there: the bought one gets a new name beside it
        std::fs::create_dir_all(settings.join("themes/aurora")).unwrap();
        std::fs::write(settings.join("themes/aurora/theme.json"), "{}").unwrap();
        let name = install_item(&settings, Some(&memory), "41", "theme", "Aurora", &theme, &sha).unwrap();
        assert_eq!(name, "aurora-2");
        assert!(settings.join("themes/aurora-2/origin.json").is_file());
        // the member's own Aurora is listed; the bought one beside it never is
        assert_eq!(themes(&settings).iter().map(|t| t.id.clone()).collect::<Vec<_>>(), vec!["aurora".to_string()]);
        // a sha that does not match: nothing written
        assert!(install_item(&settings, Some(&memory), "41", "theme", "Other", &theme, "00").is_err());
        assert!(!settings.join("themes/other").exists());
        // a zip without its marker is refused
        let not_a_world = zip_of(&[("readme.txt", b"hi")]);
        assert!(install_item(&settings, Some(&memory), "42", "world", "Isle", &not_a_world, &crate::packs::sha256_hex(&not_a_world)).unwrap_err().contains("world.json"));
        // a skill lands under the bought plugin and stays out of My tech
        let skill = zip_of(&[("SKILL.md", b"---\nname: greet\n---\n")]);
        install_item(&settings, Some(&memory), "43", "skill", "Greet", &skill, &crate::packs::sha256_hex(&skill)).unwrap();
        assert!(memory.join("plugins/bought/skills/greet/SKILL.md").is_file());
        assert!(skills(&memory).is_empty());
    }

    #[test]
    fn each_offer_names_the_room_it_was_made_for() {
        let dir = temp("offer-room");
        let named = dir.join("named.json");
        std::fs::write(&named, r#"{"name":"Retouch","room":"photo"}"#).unwrap();
        let plain = dir.join("plain.json");
        std::fs::write(&plain, r#"{"name":"Poster"}"#).unwrap();
        let odd = dir.join("odd.json");
        std::fs::write(&odd, r#"{"room":"../etc"}"#).unwrap();
        assert_eq!(room_for("workflow", &named), "photo");
        assert_eq!(room_for("workflow", &plain), "studio");
        assert_eq!(room_for("workflow", &odd), "studio", "a room name a key may not hold is never sent");
        assert_eq!((room_for("theme", &dir), room_for("world", &dir), room_for("skill", &dir)), ("theme".into(), "world".into(), "chat".into()));
    }
}
