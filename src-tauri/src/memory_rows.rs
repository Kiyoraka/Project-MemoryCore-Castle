//! Everything of the member's words in the database (Part E): stories, songs and albums, paint and
//! photo documents, and each picture's prompt - taken in from the memory folder the way the library and
//! the look are (`library_db::take_in`): every file is kept whole in `imported_files` first, its rows
//! written in one transaction, and the text file removed only when asked (`remove`) and only after the
//! commit. Binary files (pictures, audio, video) never move. Worlds stay files: their folder is a craft
//! folder (castle-world.mjs, My tech, the WORLD room).
//!
//! ```text
//!  adventures/<world>/setting.md, summary.md        -> stories (world, title, setting, summary)
//!  adventures/<world>/story/story-N.md               -> story_parts (story, N, body)
//!  adventures/<world>/stage/beat-NNNN.json           -> story_beats (story, NNNN, card)
//!  music/<album>/album.json, <slug>.song.json        -> albums, songs
//!  media-generation/paint/<name>/painting.json       -> studio_docs (paint, name, doc)
//!  media-generation/photo/<name>/doc.json            -> studio_docs (photo, name, doc)
//!  <file>.prompt.md | .lyrics.md | .line.txt         -> media (kind, path of the file it describes, prompt)
//! ```

use mysql::prelude::Queryable;
use mysql::TxOpts;
use std::path::{Path, PathBuf};

/// One text file taken in: where it was (relative), its words, and the row it becomes.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub rel: String,
    pub body: String,
    pub row: Row,
}

/// The row a file becomes.
#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    Setting { world: String, title: String },
    Summary { world: String },
    Part { world: String, part: u32 },
    Beat { world: String, number: u32 },
    Album { slug: String },
    Song { album: String, slug: String },
    Doc { kind: &'static str, name: String },
    Media { kind: &'static str, path: String },
}

fn rel_of(memory: &Path, p: &Path) -> String {
    p.strip_prefix(memory).map(|r| r.display().to_string().replace('\\', "/")).unwrap_or_default()
}

fn dirs(p: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(p).map(|e| e.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect()).unwrap_or_default();
    out.sort();
    out
}

fn files(p: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(p).map(|e| e.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect()).unwrap_or_default();
    out.sort();
    out
}

fn name_of(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
}

/// The number at the end of a name: "story-12" -> 12, "beat-0007" -> 7.
pub fn trailing_number(stem: &str) -> Option<u32> {
    stem.rsplit(['-', '_']).next().and_then(|n| n.parse().ok())
}

/// Every text file of the member's words, as rows to be.
pub fn collect(memory: &Path) -> Vec<Found> {
    let mut out = Vec::new();
    let read = |p: &Path| std::fs::read_to_string(p).ok().filter(|t| t.len() <= 4 * 1024 * 1024);
    // stories
    for world_dir in dirs(&memory.join("adventures")) {
        let world = name_of(&world_dir);
        if let Some(body) = read(&world_dir.join("setting.md")) {
            let title = body.lines().find_map(|l| l.trim().strip_prefix("# ").map(|h| h.trim().to_string())).unwrap_or_else(|| world.replace('-', " "));
            out.push(Found { rel: rel_of(memory, &world_dir.join("setting.md")), body, row: Row::Setting { world: world.clone(), title } });
        } else {
            continue;
        }
        if let Some(body) = read(&world_dir.join("summary.md")) {
            out.push(Found { rel: rel_of(memory, &world_dir.join("summary.md")), body, row: Row::Summary { world: world.clone() } });
        }
        for p in files(&world_dir.join("story")).into_iter().filter(|p| p.extension().and_then(|x| x.to_str()) == Some("md")) {
            if let (Some(part), Some(body)) = (trailing_number(&p.file_stem().unwrap_or_default().to_string_lossy()), read(&p)) {
                out.push(Found { rel: rel_of(memory, &p), body, row: Row::Part { world: world.clone(), part } });
            }
        }
        for p in files(&world_dir.join("stage")).into_iter().filter(|p| name_of(p).starts_with("beat-") && p.extension().and_then(|x| x.to_str()) == Some("json")) {
            if let (Some(number), Some(body)) = (trailing_number(&p.file_stem().unwrap_or_default().to_string_lossy()), read(&p)) {
                out.push(Found { rel: rel_of(memory, &p), body, row: Row::Beat { world: world.clone(), number } });
            }
        }
    }
    // albums and songs
    for album_dir in dirs(&memory.join("music")) {
        let album = name_of(&album_dir);
        for p in files(&album_dir) {
            let name = name_of(&p);
            let row = if name == "album.json" {
                Row::Album { slug: album.clone() }
            } else if let Some(slug) = name.strip_suffix(".song.json") {
                Row::Song { album: album.clone(), slug: slug.to_string() }
            } else {
                continue;
            };
            if let Some(body) = read(&p) {
                out.push(Found { rel: rel_of(memory, &p), body, row });
            }
        }
    }
    // paint and photo documents
    for (kind, folder, file) in [("paint", "paint", "painting.json"), ("photo", "photo", "doc.json")] {
        for doc_dir in dirs(&memory.join("media-generation").join(folder)) {
            if let Some(body) = read(&doc_dir.join(file)) {
                out.push(Found { rel: rel_of(memory, &doc_dir.join(file)), body, row: Row::Doc { kind, name: name_of(&doc_dir) } });
            }
        }
    }
    // the words beside each picture, video, song or voice
    for root in [memory.join("media-generation"), memory.join("music")] {
        walk_prompts(memory, &root, &mut out);
    }
    out
}

/// The prompt files under a folder: what each describes and its kind.
fn walk_prompts(memory: &Path, dir: &Path, out: &mut Vec<Found>) {
    for d in dirs(dir) {
        walk_prompts(memory, &d, out);
    }
    for p in files(dir) {
        let name = name_of(&p);
        let (stem, kind) = if let Some(s) = name.strip_suffix(".prompt.md") {
            (s.to_string(), media_kind(&p))
        } else if let Some(s) = name.strip_suffix(".lyrics.md") {
            (s.to_string(), "song")
        } else if let Some(s) = name.strip_suffix(".line.txt") {
            (s.to_string(), "voice")
        } else {
            continue;
        };
        let Ok(body) = std::fs::read_to_string(&p) else { continue };
        // the file it describes: one beside it with the same stem and a media extension, else the stem
        let target = files(dir)
            .into_iter()
            .find(|f| f.file_stem().map(|s| s.to_string_lossy() == stem).unwrap_or(false) && is_media(f))
            .unwrap_or_else(|| dir.join(&stem));
        out.push(Found { rel: rel_of(memory, &p), body, row: Row::Media { kind, path: rel_of(memory, &target) } });
    }
}

fn is_media(p: &Path) -> bool {
    matches!(p.extension().and_then(|x| x.to_str()).map(str::to_lowercase).as_deref(), Some("png" | "jpg" | "jpeg" | "webp" | "gif" | "mp4" | "webm" | "mp3" | "wav" | "ogg" | "m4a"))
}

fn media_kind(prompt_file: &Path) -> &'static str {
    let s = prompt_file.to_string_lossy().to_lowercase();
    if s.contains("video") {
        "video"
    } else if s.contains("music") || s.contains("song") {
        "song"
    } else if s.contains("voice") {
        "voice"
    } else {
        "picture"
    }
}

fn sql(what: &'static str) -> impl Fn(mysql::Error) -> String {
    move |_| format!("{what} did not work in the memory database.")
}

fn story_id(tx: &mut impl Queryable, world: &str) -> Result<u64, String> {
    tx.exec_drop("INSERT INTO stories (world, setting, summary) VALUES (?, '', '') ON DUPLICATE KEY UPDATE world = world", (world,)).map_err(sql("Keeping a story"))?;
    tx.exec_first::<u64, _, _>("SELECT id FROM stories WHERE world = ?", (world,)).map_err(sql("Keeping a story"))?.ok_or_else(|| "A story could not be kept.".to_string())
}

/// Writes one file's row (inside the caller's transaction).
fn write_row(tx: &mut impl Queryable, memory: &Path, f: &Found) -> Result<(), String> {
    match &f.row {
        Row::Setting { world, title } => {
            let id = story_id(tx, world)?;
            tx.exec_drop("UPDATE stories SET title = ?, setting = ? WHERE id = ?", (title, &f.body, id)).map_err(sql("Keeping a story"))
        }
        Row::Summary { world } => {
            let id = story_id(tx, world)?;
            tx.exec_drop("UPDATE stories SET summary = ? WHERE id = ?", (&f.body, id)).map_err(sql("Keeping a story"))
        }
        Row::Part { world, part } => {
            let id = story_id(tx, world)?;
            tx.exec_drop("INSERT INTO story_parts (story_id, part, body) VALUES (?, ?, ?) ON DUPLICATE KEY UPDATE body = VALUES(body)", (id, part, &f.body)).map_err(sql("Keeping a story part"))
        }
        Row::Beat { world, number } => {
            let id = story_id(tx, world)?;
            tx.exec_drop("INSERT INTO story_beats (story_id, number, card) VALUES (?, ?, ?) ON DUPLICATE KEY UPDATE card = VALUES(card)", (id, number, &f.body)).map_err(sql("Keeping a beat"))
        }
        Row::Album { slug } => {
            let title = serde_json::from_str::<serde_json::Value>(&f.body).ok().and_then(|v| v["title"].as_str().map(str::to_string)).unwrap_or_default();
            tx.exec_drop("INSERT INTO albums (slug, title, album) VALUES (?, ?, ?) ON DUPLICATE KEY UPDATE title = VALUES(title), album = VALUES(album)", (slug, title, &f.body)).map_err(sql("Keeping an album"))
        }
        Row::Song { album, slug } => {
            let title = serde_json::from_str::<serde_json::Value>(&f.body).ok().and_then(|v| v["title"].as_str().map(str::to_string)).unwrap_or_default();
            tx.exec_drop("INSERT INTO songs (album, slug, title, song) VALUES (?, ?, ?, ?) ON DUPLICATE KEY UPDATE title = VALUES(title), song = VALUES(song)", (album, slug, title, &f.body)).map_err(sql("Keeping a song"))
        }
        Row::Doc { kind, name } => {
            tx.exec_drop("INSERT INTO studio_docs (kind, name, doc) VALUES (?, ?, ?) ON DUPLICATE KEY UPDATE doc = VALUES(doc)", (kind, name, &f.body)).map_err(sql("Keeping a document"))
        }
        Row::Media { kind, path } => {
            let full = memory.join(path);
            let (bytes, sha) = match std::fs::read(&full) {
                Ok(b) => (b.len() as u64, crate::db::sha256_hex(&b)),
                Err(_) => (0, String::new()),
            };
            tx.exec_drop(
                "INSERT INTO media (kind, path, prompt, bytes, sha256) VALUES (?, ?, ?, ?, ?) ON DUPLICATE KEY UPDATE prompt = VALUES(prompt), bytes = VALUES(bytes), sha256 = VALUES(sha256)",
                (kind, path, &f.body, bytes, sha),
            )
            .map_err(sql("Keeping a picture's words"))
        }
    }
}

/// Takes the member's words in: every file kept whole in `imported_files`, its row written, all in one
/// transaction; the text files are removed afterwards only when `remove` (once the rooms read rows).
/// Returns how many files were taken in.
pub fn take_in(conn: &mut mysql::Conn, memory: &Path, remove: bool) -> Result<usize, String> {
    let found = collect(memory);
    if found.is_empty() {
        return Ok(0);
    }
    let mut tx = conn.start_transaction(TxOpts::default()).map_err(sql("Opening the database"))?;
    for f in &found {
        tx.exec_drop(
            "INSERT INTO imported_files (path, body, sha256) VALUES (?, ?, ?) ON DUPLICATE KEY UPDATE body = VALUES(body), sha256 = VALUES(sha256), imported_at = NOW()",
            (&f.rel, &f.body, crate::db::sha256_hex(f.body.as_bytes())),
        )
        .map_err(sql("Keeping a file"))?;
        write_row(&mut tx, memory, f)?;
    }
    tx.commit().map_err(sql("Keeping the words"))?;
    if remove {
        for f in &found {
            // read back whole before the file goes
            let kept: Option<String> = conn.exec_first("SELECT body FROM imported_files WHERE path = ?", (&f.rel,)).map_err(sql("Checking a file"))?;
            if kept.as_deref() == Some(f.body.as_str()) {
                let _ = std::fs::remove_file(memory.join(&f.rel));
            }
        }
    }
    Ok(found.len())
}

/// The way back (Move back to files, Export): every row written to the file it came from.
pub fn write_back(conn: &mut impl Queryable, memory: &Path) -> Result<usize, String> {
    let mut n = 0;
    let mut put = |rel: String, body: &str| -> Result<(), String> {
        let path = memory.join(&rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|_| format!("{rel} could not be written."))?;
        }
        std::fs::write(&path, body).map_err(|_| format!("{rel} could not be written."))?;
        n += 1;
        Ok(())
    };
    let stories: Vec<(u64, String, String, String)> = conn.query("SELECT id, world, setting, summary FROM stories").map_err(sql("Reading the stories"))?;
    for (id, world, setting, summary) in stories {
        if !setting.is_empty() {
            put(format!("adventures/{world}/setting.md"), &setting)?;
        }
        if !summary.is_empty() {
            put(format!("adventures/{world}/summary.md"), &summary)?;
        }
        let parts: Vec<(u32, String)> = conn.exec("SELECT part, body FROM story_parts WHERE story_id = ? ORDER BY part", (id,)).map_err(sql("Reading the story"))?;
        for (part, body) in parts {
            put(format!("adventures/{world}/story/story-{part}.md"), &body)?;
        }
        let beats: Vec<(u32, String)> = conn.exec("SELECT number, card FROM story_beats WHERE story_id = ? ORDER BY number", (id,)).map_err(sql("Reading the beats"))?;
        for (number, card) in beats {
            put(format!("adventures/{world}/stage/beat-{number:04}.json"), &card)?;
        }
    }
    let albums: Vec<(String, String)> = conn.query("SELECT slug, album FROM albums").map_err(sql("Reading the albums"))?;
    for (slug, album) in albums {
        put(format!("music/{slug}/album.json"), &album)?;
    }
    let songs: Vec<(String, String, String)> = conn.query("SELECT album, slug, song FROM songs").map_err(sql("Reading the songs"))?;
    for (album, slug, song) in songs {
        put(format!("music/{album}/{slug}.song.json"), &song)?;
    }
    let docs: Vec<(String, String, String)> = conn.query("SELECT kind, name, doc FROM studio_docs").map_err(sql("Reading the documents"))?;
    for (kind, name, doc) in docs {
        let file = if kind == "paint" { "painting.json" } else { "doc.json" };
        put(format!("media-generation/{kind}/{name}/{file}"), &doc)?;
    }
    let media: Vec<(String, String, String)> = conn.query("SELECT kind, path, prompt FROM media WHERE prompt <> ''").map_err(sql("Reading the pictures' words"))?;
    for (kind, path, prompt) in media {
        let base = std::path::Path::new(&path);
        let stem = base.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let dir = base.parent().map(|d| d.display().to_string().replace('\\', "/")).unwrap_or_default();
        let suffix = match kind.as_str() {
            "voice" => ".line.txt",
            "song" if path.starts_with("music/") => ".lyrics.md",
            _ => ".prompt.md",
        };
        put(format!("{dir}/{stem}{suffix}").trim_start_matches('/').to_string(), &prompt)?;
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("castle-rows-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn the_number_at_the_end_of_a_name() {
        assert_eq!((trailing_number("story-12"), trailing_number("beat-0007"), trailing_number("story")), (Some(12), Some(7), None));
    }

    #[test]
    fn every_kind_of_word_is_found_and_binary_files_are_not() {
        let m = folder("collect");
        let w = m.join("adventures").join("glass-sea");
        std::fs::create_dir_all(w.join("story")).unwrap();
        std::fs::create_dir_all(w.join("stage")).unwrap();
        std::fs::write(w.join("setting.md"), "# The Glass Sea\n- Status: In Progress").unwrap();
        std::fs::write(w.join("summary.md"), "So far.").unwrap();
        std::fs::write(w.join("story").join("story-2.md"), "Part two.").unwrap();
        std::fs::write(w.join("stage").join("beat-0003.json"), "{\"say\":\"hi\"}").unwrap();
        let a = m.join("music").join("rain-city");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::write(a.join("album.json"), "{\"title\":\"Rain City\"}").unwrap();
        std::fs::write(a.join("under-rain.song.json"), "{\"title\":\"Under the Rain\"}").unwrap();
        std::fs::write(a.join("01-under-rain.mp3"), b"ID3").unwrap();
        let p = m.join("media-generation").join("images");
        std::fs::create_dir_all(&p).unwrap();
        std::fs::write(p.join("sunset.png"), b"\x89PNG").unwrap();
        std::fs::write(p.join("sunset.prompt.md"), "a sunset over the sea").unwrap();
        let d = m.join("media-generation").join("paint").join("first");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("painting.json"), "{}").unwrap();
        let found = collect(&m);
        let _ = std::fs::remove_dir_all(&m);
        let rows: Vec<&Row> = found.iter().map(|f| &f.row).collect();
        assert!(rows.contains(&&Row::Setting { world: "glass-sea".into(), title: "The Glass Sea".into() }));
        assert!(rows.contains(&&Row::Part { world: "glass-sea".into(), part: 2 }));
        assert!(rows.contains(&&Row::Beat { world: "glass-sea".into(), number: 3 }));
        assert!(rows.contains(&&Row::Song { album: "rain-city".into(), slug: "under-rain".into() }));
        assert!(rows.contains(&&Row::Doc { kind: "paint", name: "first".into() }));
        assert!(rows.contains(&&Row::Media { kind: "picture", path: "media-generation/images/sunset.png".into() }));
        assert!(found.iter().all(|f| !f.rel.ends_with(".mp3") && !f.rel.ends_with(".png")), "binary files never move");
        assert_eq!(found.len(), 8);
    }

    #[test]
    fn a_world_without_its_setting_is_not_a_story() {
        let m = folder("nosetting");
        std::fs::create_dir_all(m.join("adventures").join("x").join("story")).unwrap();
        std::fs::write(m.join("adventures").join("x").join("story").join("story-1.md"), "lost").unwrap();
        assert!(collect(&m).is_empty());
        let _ = std::fs::remove_dir_all(&m);
    }
}
