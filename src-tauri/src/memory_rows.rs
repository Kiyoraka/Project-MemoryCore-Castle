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

/// What a folder of the memory holds; nothing of a link that leads out of the memory folder.
fn listed(memory: &Path, p: &Path) -> Vec<PathBuf> {
    if crate::files::leads_out(memory, p) {
        return Vec::new();
    }
    std::fs::read_dir(p).map(|e| e.flatten().map(|e| e.path()).filter(|p| !crate::files::leads_out(memory, p)).collect()).unwrap_or_default()
}

fn dirs(memory: &Path, p: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = listed(memory, p).into_iter().filter(|p| p.is_dir()).collect();
    out.sort();
    out
}

fn files(memory: &Path, p: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = listed(memory, p).into_iter().filter(|p| p.is_file()).collect();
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
    let read = |p: &Path| if crate::files::leads_out(memory, p) { None } else { std::fs::read_to_string(p).ok().filter(|t| t.len() <= 4 * 1024 * 1024) };
    // stories
    for world_dir in dirs(memory, &memory.join("adventures")) {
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
        for p in files(memory, &world_dir.join("story")).into_iter().filter(|p| p.extension().and_then(|x| x.to_str()) == Some("md")) {
            if let (Some(part), Some(body)) = (trailing_number(&p.file_stem().unwrap_or_default().to_string_lossy()), read(&p)) {
                out.push(Found { rel: rel_of(memory, &p), body, row: Row::Part { world: world.clone(), part } });
            }
        }
        for p in files(memory, &world_dir.join("stage")).into_iter().filter(|p| name_of(p).starts_with("beat-") && p.extension().and_then(|x| x.to_str()) == Some("json")) {
            if let (Some(number), Some(body)) = (trailing_number(&p.file_stem().unwrap_or_default().to_string_lossy()), read(&p)) {
                out.push(Found { rel: rel_of(memory, &p), body, row: Row::Beat { world: world.clone(), number } });
            }
        }
    }
    // albums and songs
    for album_dir in dirs(memory, &memory.join("music")) {
        let album = name_of(&album_dir);
        for p in files(memory, &album_dir) {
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
    let media = memory.join("media-generation");
    for (kind, folder, file) in [("paint", "paint", "painting.json"), ("photo", "photo", "doc.json")] {
        if crate::files::leads_out(memory, &media) {
            break;
        }
        for doc_dir in dirs(memory, &media.join(folder)) {
            if let Some(body) = read(&doc_dir.join(file)) {
                out.push(Found { rel: rel_of(memory, &doc_dir.join(file)), body, row: Row::Doc { kind, name: name_of(&doc_dir) } });
            }
        }
    }
    // the words beside each picture, video, song or voice
    for root in [media, memory.join("music")] {
        walk_prompts(memory, &root, &mut out);
    }
    out
}

/// The prompt files under a folder: what each describes and its kind.
fn walk_prompts(memory: &Path, dir: &Path, out: &mut Vec<Found>) {
    for d in dirs(memory, dir) {
        walk_prompts(memory, &d, out);
    }
    for p in files(memory, dir) {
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
        let target = files(memory, dir)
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

/// A part's words after a file arrives: a file that holds the row's words (a whole rewrite) replaces
/// them; any other file (new scenes written to a fresh file) is added after them. Never a loss.
pub fn merged_part(old: Option<&str>, new: &str) -> String {
    match old {
        None => new.to_string(),
        Some(old) if new.starts_with(old.trim_end()) || old.trim().is_empty() => new.to_string(),
        Some(old) if old.contains(new.trim()) => old.to_string(),
        Some(old) => format!("{}\n\n{}", old.trim_end(), new.trim_start()),
    }
}

/// A song's new words with the member's approvals kept (only the member's button writes them).
pub fn keep_approvals(old: Option<&str>, new: &str) -> String {
    let (Some(old), Ok(mut next)) = (old.and_then(|o| serde_json::from_str::<serde_json::Value>(o).ok()), serde_json::from_str::<serde_json::Value>(new)) else {
        return new.to_string();
    };
    if let (Some(approved), Some(map)) = (old.get("approved").cloned(), next.as_object_mut()) {
        map.insert("approved".into(), approved);
    }
    next.to_string()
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
            let old: Option<String> = tx.exec_first("SELECT body FROM story_parts WHERE story_id = ? AND part = ?", (id, part)).map_err(sql("Reading a story part"))?;
            let body = merged_part(old.as_deref(), &f.body);
            tx.exec_drop("INSERT INTO story_parts (story_id, part, body) VALUES (?, ?, ?) ON DUPLICATE KEY UPDATE body = VALUES(body)", (id, part, body)).map_err(sql("Keeping a story part"))
        }
        Row::Beat { world, number } => {
            let id = story_id(tx, world)?;
            // the helper numbers from the files it sees; once they are taken in it starts again at 1,
            // so a number already holding another card goes to the next free one (never overwritten)
            let held: Option<String> = tx.exec_first("SELECT card FROM story_beats WHERE story_id = ? AND number = ?", (id, number)).map_err(sql("Reading a beat"))?;
            let number = match held {
                Some(card) if card == f.body => return Ok(()),
                Some(_) => tx.exec_first::<u32, _, _>("SELECT COALESCE(MAX(number), 0) + 1 FROM story_beats WHERE story_id = ?", (id,)).map_err(sql("Keeping a beat"))?.unwrap_or(1),
                None => *number,
            };
            tx.exec_drop("INSERT INTO story_beats (story_id, number, card) VALUES (?, ?, ?)", (id, number, &f.body)).map_err(sql("Keeping a beat"))
        }
        Row::Album { slug } => {
            let title = serde_json::from_str::<serde_json::Value>(&f.body).ok().and_then(|v| v["title"].as_str().map(str::to_string)).unwrap_or_default();
            tx.exec_drop("INSERT INTO albums (slug, title, album) VALUES (?, ?, ?) ON DUPLICATE KEY UPDATE title = VALUES(title), album = VALUES(album)", (slug, title, &f.body)).map_err(sql("Keeping an album"))
        }
        Row::Song { album, slug } => {
            let old: Option<String> = tx.exec_first("SELECT song FROM songs WHERE album = ? AND slug = ?", (album, slug)).map_err(sql("Reading a song"))?;
            let body = keep_approvals(old.as_deref(), &f.body);
            let title = serde_json::from_str::<serde_json::Value>(&body).ok().and_then(|v| v["title"].as_str().map(str::to_string)).unwrap_or_default();
            tx.exec_drop("INSERT INTO songs (album, slug, title, song) VALUES (?, ?, ?, ?) ON DUPLICATE KEY UPDATE title = VALUES(title), song = VALUES(song)", (album, slug, title, body)).map_err(sql("Keeping a song"))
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

/// Takes in only the files under one folder of the memory (STORY's inbox: `adventures/`), removing
/// each after the commit and a read-back.
pub fn take_in_under(conn: &mut mysql::Conn, memory: &Path, prefix: &str) -> Result<usize, String> {
    let found: Vec<Found> = collect(memory).into_iter().filter(|f| f.rel.starts_with(prefix)).collect();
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
    for f in &found {
        let kept: Option<String> = conn.exec_first("SELECT body FROM imported_files WHERE path = ?", (&f.rel,)).map_err(sql("Checking a file"))?;
        if kept.as_deref() == Some(f.body.as_str()) {
            let _ = std::fs::remove_file(memory.join(&f.rel));
        }
    }
    Ok(found.len())
}

/// The way back (Move back to files, Export): every row written to the file it came from.
pub fn write_back(conn: &mut impl Queryable, memory: &Path) -> Result<usize, String> {
    let mut n = 0;
    let mut put = |rel: String, body: &str| -> Result<(), String> {
        let path = memory.join(&rel);
        if !crate::files::would_live_in(memory, &path) {
            return Err(format!("{rel} could not be written: a link there leads out of your memory folder. Remove that link, then try again."));
        }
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
        put(words_file(&kind, &path), &prompt)?;
    }
    Ok(n)
}

/// The file a media row's words are kept in beside what they describe (relative): `<stem>.prompt.md`,
/// a song's `<stem>.lyrics.md` under music/, a voice's `<stem>.line.txt`.
pub fn words_file(kind: &str, path: &str) -> String {
    let base = std::path::Path::new(path);
    let stem = base.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let dir = base.parent().map(|d| d.display().to_string().replace('\\', "/")).unwrap_or_default();
    let suffix = match kind {
        "voice" => ".line.txt",
        "song" if path.starts_with("music/") => ".lyrics.md",
        _ => ".prompt.md",
    };
    format!("{dir}/{stem}{suffix}").trim_start_matches('/').to_string()
}

// ---------- PAINT and PHOTO documents as rows ----------

/// The memory folder above a studio document's folder (`<memory>/media-generation/<kind>/<name>`).
pub fn memory_above(doc_dir: &Path) -> Option<&Path> {
    doc_dir.parent()?.parent()?.parent()
}

/// Keeps a document as its row when the memory lives in the database (an old file beside it goes);
/// None when it does not (the caller writes the file).
pub fn doc_save(memory: &Path, kind: &str, name: &str, doc: &str) -> Option<()> {
    let mut conn = crate::store::source(memory)?;
    crate::memdb::migrate(&mut conn).ok()?;
    conn.exec_drop("INSERT INTO studio_docs (kind, name, doc) VALUES (?, ?, ?) ON DUPLICATE KEY UPDATE doc = VALUES(doc)", (kind, name, doc)).ok()?;
    let file = if kind == "paint" { "painting.json" } else { "doc.json" };
    let old = memory.join("media-generation").join(kind).join(name).join(file);
    if crate::files::lives_in(memory, &old) {
        let _ = std::fs::remove_file(old);
    }
    Some(())
}

/// A document's words from its row (any file written since is taken in first).
pub fn doc_load(memory: &Path, kind: &str, name: &str) -> Option<String> {
    let mut conn = crate::store::source(memory)?;
    crate::memdb::migrate(&mut conn).ok()?;
    let _ = take_in_under(&mut conn, memory, &format!("media-generation/{kind}/{name}/"));
    conn.exec_first("SELECT doc FROM studio_docs WHERE kind = ? AND name = ?", (kind, name)).ok()?
}

/// Whether a saved picture or painting already has this name: a folder with anything in it, or a row
/// (the database reads some names as one that are two folders: "Cafe" and "Café").
pub fn doc_taken(memory: &Path, kind: &str, name: &str) -> bool {
    let folder = memory.join("media-generation").join(kind).join(name);
    std::fs::read_dir(folder).is_ok_and(|mut inside| inside.next().is_some()) || doc_load(memory, kind, name).is_some()
}

/// The name a picture or painting is saved under: `name` while it is the one it already has (`was`, in
/// small or capital letters), else the first free one, so it never replaces another.
pub fn doc_name(memory: &Path, kind: &str, name: &str, was: Option<String>) -> String {
    match was {
        Some(was) if was.to_lowercase() == name.to_lowercase() => was,
        _ => crate::files::free_name(name, 60, |n| doc_taken(memory, kind, n)),
    }
}

/// The names of a studio's documents kept as rows (after taking in any files).
pub fn doc_names(memory: &Path, kind: &str) -> Option<Vec<String>> {
    let mut conn = crate::store::source(memory)?;
    crate::memdb::migrate(&mut conn).ok()?;
    let _ = take_in_under(&mut conn, memory, &format!("media-generation/{kind}/"));
    conn.exec("SELECT name FROM studio_docs WHERE kind = ?", (kind,)).ok()
}

// ---------- the door (castle-memory story | media | song) ----------

fn need<'a>(ask: &'a crate::door::Ask, name: &str) -> Result<&'a str, String> {
    ask.get(name).map(str::trim).filter(|v| !v.is_empty()).ok_or(format!("--{name} is needed."))
}

/// `story list` · `story show --world <w> [--part N]` · `story beat add --world <w> --file <card.json>`
/// · `story part save --world <w> --part N --file <text>` · `story setting save|summary save --world <w> --file <text>`
pub fn story_door(conn: &mut mysql::Conn, ask: &crate::door::Ask, words: &[&str]) -> Result<String, String> {
    crate::memdb::migrate(conn)?;
    match words {
        ["list"] => {
            let rows: Vec<(String, String, u64)> = conn
                .query("SELECT s.world, s.title, (SELECT COUNT(*) FROM story_parts p WHERE p.story_id = s.id) FROM stories s ORDER BY s.world")
                .map_err(sql("Reading the stories"))?;
            Ok(if rows.is_empty() { "STORY none yet".into() } else { rows.into_iter().map(|(w, t, n)| format!("{w} · {t} · {n} part(s)")).collect::<Vec<_>>().join("\n") })
        }
        ["show"] => {
            let world = need(ask, "world")?;
            let row: Option<(u64, String, String)> = conn.exec_first("SELECT id, setting, summary FROM stories WHERE world = ?", (world,)).map_err(sql("Reading the story"))?;
            let (id, setting, summary) = row.ok_or(format!("STORY no world named {world}"))?;
            if let Some(part) = ask.get("part").and_then(|p| p.parse::<u32>().ok()) {
                let body: Option<String> = conn.exec_first("SELECT body FROM story_parts WHERE story_id = ? AND part = ?", (id, part)).map_err(sql("Reading the story"))?;
                return body.ok_or(format!("STORY no part {part}"));
            }
            let parts: Vec<u32> = conn.exec("SELECT part FROM story_parts WHERE story_id = ? ORDER BY part", (id,)).map_err(sql("Reading the story"))?;
            Ok(format!("{setting}\n\n===== summary =====\n{summary}\n\n===== parts =====\n{}", parts.iter().map(|p| format!("part {p}: castle-memory story show --world {world} --part {p}")).collect::<Vec<_>>().join("\n")))
        }
        ["beat", "add"] => {
            let world = need(ask, "world")?;
            let card = ask.text()?.ok_or("--file <card.json> is needed.")?;
            serde_json::from_str::<serde_json::Value>(&card).map_err(|_| "The beat card is not JSON.".to_string())?;
            let id = story_id(conn, world)?;
            let next: Option<u32> = conn.exec_first("SELECT COALESCE(MAX(number), 0) + 1 FROM story_beats WHERE story_id = ?", (id,)).map_err(sql("Keeping a beat"))?;
            let n = next.unwrap_or(1);
            conn.exec_drop("INSERT INTO story_beats (story_id, number, card) VALUES (?, ?, ?)", (id, n, card.trim())).map_err(sql("Keeping a beat"))?;
            Ok(format!("STORY beat {n} kept for {world}"))
        }
        ["part", "append"] => {
            let world = need(ask, "world")?;
            let part: u32 = need(ask, "part")?.parse().map_err(|_| "--part is a number.".to_string())?;
            let more = ask.text()?.ok_or("--file <the new prose> is needed.")?;
            let id = story_id(conn, world)?;
            let old: Option<String> = conn.exec_first("SELECT body FROM story_parts WHERE story_id = ? AND part = ?", (id, part)).map_err(sql("Reading a story part"))?;
            let body = match old {
                Some(old) if !old.trim().is_empty() => format!("{}\n\n{}", old.trim_end(), more.trim_start()),
                _ => more,
            };
            conn.exec_drop("INSERT INTO story_parts (story_id, part, body) VALUES (?, ?, ?) ON DUPLICATE KEY UPDATE body = VALUES(body)", (id, part, body)).map_err(sql("Keeping a story part"))?;
            Ok(format!("STORY part {part} of {world}: scenes added"))
        }
        ["part", "save"] => {
            let world = need(ask, "world")?;
            let part: u32 = need(ask, "part")?.parse().map_err(|_| "--part is a number.".to_string())?;
            let body = ask.text()?.ok_or("--file is needed.")?;
            let id = story_id(conn, world)?;
            conn.exec_drop("INSERT INTO story_parts (story_id, part, body) VALUES (?, ?, ?) ON DUPLICATE KEY UPDATE body = VALUES(body)", (id, part, &body)).map_err(sql("Keeping a story part"))?;
            Ok(format!("STORY part {part} saved for {world}"))
        }
        [which @ ("setting" | "summary"), "save"] => {
            let world = need(ask, "world")?;
            let body = ask.text()?.ok_or("--file is needed.")?;
            let id = story_id(conn, world)?;
            if *which == "setting" {
                let title = body.lines().find_map(|l| l.trim().strip_prefix("# ").map(|h| h.trim().to_string())).unwrap_or_else(|| world.replace('-', " "));
                conn.exec_drop("UPDATE stories SET setting = ?, title = ? WHERE id = ?", (&body, title, id)).map_err(sql("Keeping a story"))?;
            } else {
                conn.exec_drop("UPDATE stories SET summary = ? WHERE id = ?", (&body, id)).map_err(sql("Keeping a story"))?;
            }
            Ok(format!("STORY {which} saved for {world}"))
        }
        _ => Err("story list | story show --world <w> [--part N] | story beat add --world <w> --file <card.json> | story part save --world <w> --part N --file <text> | story setting save | summary save --world <w> --file <text>".into()),
    }
}

/// `media add --kind picture|video|song|voice --path <relative path> --file <prompt>` · `media list [--kind k]`
pub fn media_door(conn: &mut mysql::Conn, ask: &crate::door::Ask, memory: &Path, words: &[&str]) -> Result<String, String> {
    crate::memdb::migrate(conn)?;
    match words {
        ["add"] => {
            let kind = need(ask, "kind")?;
            if !["picture", "video", "song", "voice"].contains(&kind) {
                return Err("--kind is picture, video, song or voice.".into());
            }
            let path = need(ask, "path")?.replace('\\', "/");
            if path.contains("..") || Path::new(&path).is_absolute() {
                return Err("--path is a path inside the memory folder, like media-generation/images/sunset.png.".into());
            }
            let prompt = ask.text()?.unwrap_or_default();
            let f = Found { rel: String::new(), body: prompt, row: Row::Media { kind: match kind { "video" => "video", "song" => "song", "voice" => "voice", _ => "picture" }, path: path.clone() } };
            write_row(conn, memory, &f)?;
            Ok(format!("MEDIA kept {path}"))
        }
        ["list"] => {
            let rows: Vec<(String, String, u64)> = match ask.get("kind") {
                Some(k) => conn.exec("SELECT kind, path, bytes FROM media WHERE kind = ? ORDER BY made_at DESC LIMIT 50", (k,)),
                None => conn.query("SELECT kind, path, bytes FROM media ORDER BY made_at DESC LIMIT 50"),
            }
            .map_err(sql("Reading the media"))?;
            Ok(if rows.is_empty() { "MEDIA none yet".into() } else { rows.into_iter().map(|(k, p, b)| format!("{k} · {p}{}", if b == 0 { " · the file is missing" } else { "" })).collect::<Vec<_>>().join("\n") })
        }
        _ => Err("media add --kind picture|video|song|voice --path <relative path> --file <prompt> | media list [--kind k]".into()),
    }
}

/// `song show --album <a> --slug <s>` · `song save --album <a> --slug <s> --file <song.json>`
pub fn song_door(conn: &mut mysql::Conn, ask: &crate::door::Ask, words: &[&str]) -> Result<String, String> {
    crate::memdb::migrate(conn)?;
    let album = need(ask, "album")?;
    let slug = need(ask, "slug")?;
    match words {
        ["show"] => {
            let song: Option<String> = conn.exec_first("SELECT song FROM songs WHERE album = ? AND slug = ?", (album, slug)).map_err(sql("Reading the song"))?;
            song.ok_or(format!("SONG no {slug} in {album}"))
        }
        ["save"] => {
            let body = ask.text()?.ok_or("--file <song.json> is needed.")?;
            serde_json::from_str::<serde_json::Value>(&body).map_err(|_| "The song is not JSON.".to_string())?;
            let f = Found { rel: String::new(), body, row: Row::Song { album: album.to_string(), slug: slug.to_string() } };
            write_row(conn, Path::new(""), &f)?;
            Ok(format!("SONG {slug} saved in {album}"))
        }
        _ => Err("song show|save --album <a> --slug <s> [--file <song.json>]".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stories_songs_and_pictures_behind_a_link_out_are_not_the_memorys() {
        use crate::files::tests::{clear, link_folder, memory_and_outside};
        let (base, memory, outside) = memory_and_outside("rows");
        for dir in ["world/story", "album", "pictures"] {
            std::fs::create_dir_all(outside.join(dir)).unwrap();
        }
        std::fs::write(outside.join("world/setting.md"), "# Theirs").unwrap();
        std::fs::write(outside.join("album/album.json"), "{}").unwrap();
        std::fs::write(outside.join("pictures/a.prompt.md"), "a cat").unwrap();
        for dir in ["adventures/mine", "music", "media-generation/image-generation"] {
            std::fs::create_dir_all(memory.join(dir)).unwrap();
        }
        std::fs::write(memory.join("adventures/mine/setting.md"), "# Mine").unwrap();
        std::fs::write(memory.join("media-generation/image-generation/b.prompt.md"), "a dog").unwrap();
        let links = [memory.join("adventures/world"), memory.join("music/album"), memory.join("media-generation/theirs"), memory.join("media-generation/round")];
        for (link, to) in links.iter().zip([outside.join("world"), outside.join("album"), outside.join("pictures"), memory.clone()]) {
            link_folder(link, &to);
        }
        let found: Vec<String> = collect(&memory).into_iter().map(|f| f.rel).collect();
        assert_eq!(found, ["adventures/mine/setting.md", "media-generation/image-generation/b.prompt.md"], "and a link that goes round ends");
        clear(&base, &links);
    }

    fn folder(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("castle-rows-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    /// An isolated database for one live test: `CASTLE_TEST_DB=port:admin:password`, or the installed
    /// database's port and stored root key.
    fn live_database(label: &str) -> (crate::memdb::Access, mysql::Conn) {
        let config = std::env::var("CASTLE_TEST_DB").unwrap_or_else(|_| {
            // platform: windows-only - an on-demand live test run on Windows, where Castle's settings live under APPDATA
            let folder = std::env::var("APPDATA").unwrap() + "/com.memorycore.castle/settings.json";
            let port = serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(folder).unwrap()).unwrap()["dbPort"].as_u64().unwrap();
            format!("{port}:root:{}", crate::key::db_root().unwrap_or_default())
        });
        let mut parts = config.splitn(3, ':');
        let port = parts.next().unwrap().parse().unwrap();
        let (user, pass) = (parts.next().unwrap().to_string(), parts.next().unwrap_or("").to_string());
        let access = crate::memdb::provision(port, &user, &pass, &format!("{label} {}", std::process::id())).unwrap();
        let mut conn = crate::memdb::open(&access).unwrap();
        crate::memdb::migrate(&mut conn).unwrap();
        (access, conn)
    }

    /// Part E end to end against a real server: an older Castle's words move in at launch (read back
    /// whole before any file goes, binary files untouched), a second launch finds nothing, the helper's
    /// files written since are taken in without a loss, and Move back to files gives every file back.
    #[test]
    #[ignore]
    fn live_every_word_moves_in_reads_back_and_moves_out() {
        let (access, mut conn) = live_database("Rows Test");
        let m = folder("live");
        let w = |rel: &str, body: &[u8]| {
            let p = m.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, body).unwrap();
        };
        let words: Vec<(&str, &str)> = vec![
            ("adventures/moon-road/setting.md", "# The Moon Road\n\nA road of silver dust.\n"),
            ("adventures/moon-road/summary.md", "They met at the inn.\n"),
            ("adventures/moon-road/story/story-1.md", "The inn was warm.\n"),
            ("adventures/moon-road/stage/beat-0001.json", r#"{"lines":["Hello"]}"#),
            ("music/first-light/album.json", r#"{"title":"First Light"}"#),
            ("music/first-light/rain.song.json", r#"{"title":"Rain","lyrics":"la","approved":[1]}"#),
            ("media-generation/paint/sky/painting.json", r#"{"layers":[]}"#),
            ("media-generation/photo/beach/doc.json", r#"{"edits":[]}"#),
            ("media-generation/pictures/cat.prompt.md", "A cat on a windowsill.\n"),
        ];
        for (rel, body) in &words {
            w(rel, body.as_bytes());
        }
        w("media-generation/pictures/cat.png", b"\x89PNG picture");

        // the launch move-in: an older layout, taken in with removal
        assert_eq!(take_in(&mut conn, &m, true).unwrap(), words.len());
        for (rel, body) in &words {
            assert!(!m.join(rel).exists(), "{rel} is removed once it reads back");
            let kept: Option<String> = conn.exec_first("SELECT body FROM imported_files WHERE path = ?", (rel,)).unwrap();
            assert_eq!(kept.as_deref(), Some(*body), "{rel} kept whole in imported_files");
        }
        assert!(m.join("media-generation/pictures/cat.png").is_file(), "a picture never moves");
        let story: Option<(String, String, String)> = conn.query_first("SELECT title, setting, summary FROM stories WHERE world = 'moon-road'").unwrap();
        assert_eq!(story.unwrap(), ("The Moon Road".into(), words[0].1.into(), words[1].1.into()));
        let media: Option<(String, String, u64, String)> = conn.query_first("SELECT kind, prompt, bytes, sha256 FROM media WHERE path = 'media-generation/pictures/cat.png'").unwrap();
        let (kind, prompt, bytes, sha) = media.unwrap();
        assert_eq!((kind.as_str(), prompt.as_str(), bytes), ("picture", "A cat on a windowsill.\n", 12));
        assert_eq!(sha, crate::db::sha256_hex(b"\x89PNG picture"));

        // the next launch: nothing left to take in
        assert_eq!(take_in(&mut conn, &m, true).unwrap(), 0);

        // the helper writes again from 1: a new scene file is added, a taken beat number moves on,
        // and a song sent again keeps the member's approvals
        w("adventures/moon-road/setting.md", words[0].1.as_bytes());
        w("adventures/moon-road/story/story-1.md", b"Snow began to fall.\n");
        w("adventures/moon-road/stage/beat-0001.json", br#"{"lines":["Snow"]}"#);
        w("music/first-light/rain.song.json", br#"{"title":"Rain","lyrics":"la la"}"#);
        assert_eq!(take_in_under(&mut conn, &m, "adventures/").unwrap(), 3);
        assert_eq!(take_in(&mut conn, &m, true).unwrap(), 1);
        let part: Option<String> = conn.query_first("SELECT p.body FROM story_parts p JOIN stories s ON s.id = p.story_id WHERE s.world = 'moon-road' AND p.part = 1").unwrap();
        let part = part.unwrap();
        assert!(part.contains("The inn was warm.") && part.contains("Snow began to fall."), "never a loss: {part}");
        let beats: Vec<(u32, String)> = conn.query("SELECT number, card FROM story_beats ORDER BY number").unwrap();
        assert_eq!(beats, vec![(1, r#"{"lines":["Hello"]}"#.into()), (2, r#"{"lines":["Snow"]}"#.into())]);
        let song: Option<String> = conn.query_first("SELECT song FROM songs WHERE album = 'first-light' AND slug = 'rain'").unwrap();
        let song: serde_json::Value = serde_json::from_str(&song.unwrap()).unwrap();
        assert_eq!((song["lyrics"].as_str(), song["approved"][0].as_u64()), (Some("la la"), Some(1)));

        // the door reads what the rooms read
        let shown = crate::door::run(&mut conn, &crate::door::parse(&["story", "show", "--world", "moon-road", "--part", "1"].map(String::from)).unwrap(), &m).unwrap();
        assert!(shown.contains("Snow began to fall."));

        // Move back to files: every row is a file again, where it came from
        let out = folder("live-out");
        assert!(write_back(&mut conn, &out).unwrap() >= words.len());
        for (rel, body) in &words[..] {
            let back = std::fs::read_to_string(out.join(rel)).unwrap_or_else(|_| panic!("{rel} written back"));
            match *rel {
                "adventures/moon-road/story/story-1.md" => assert_eq!(back, part),
                "music/first-light/rain.song.json" => assert!(back.contains("la la") && back.contains("approved")),
                _ => assert_eq!(back, *body, "{rel} comes back word for word"),
            }
        }
        assert_eq!(std::fs::read_to_string(out.join("adventures/moon-road/stage/beat-0002.json")).unwrap(), r#"{"lines":["Snow"]}"#);
        // and what comes back reads the same way in again
        assert_eq!(collect(&out).len(), words.len() + 1);

        let _ = std::fs::remove_dir_all(&m);
        let _ = std::fs::remove_dir_all(&out);
        conn.query_drop(format!("DROP DATABASE `{}`", access.name)).unwrap();
    }

    #[test]
    fn a_songs_new_words_keep_the_members_approvals() {
        let kept = keep_approvals(Some(r#"{"title":"Rain","approved":[2]}"#), r#"{"title":"Rain","lyrics":"new"}"#);
        let v: serde_json::Value = serde_json::from_str(&kept).unwrap();
        assert_eq!((v["approved"][0].as_u64(), v["lyrics"].as_str()), (Some(2), Some("new")));
        assert_eq!(keep_approvals(None, "{}"), "{}");
    }

    #[test]
    fn a_part_is_never_lost_to_a_new_file() {
        assert_eq!(merged_part(None, "Chapter 1"), "Chapter 1");
        assert_eq!(merged_part(Some("Chapter 1"), "Chapter 1\n\nChapter 2"), "Chapter 1\n\nChapter 2", "a whole rewrite replaces");
        assert_eq!(merged_part(Some("Chapter 1"), "Chapter 2"), "Chapter 1\n\nChapter 2", "new scenes alone are added");
        assert_eq!(merged_part(Some("Chapter 1\n\nChapter 2"), "Chapter 2"), "Chapter 1\n\nChapter 2", "words already there change nothing");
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
