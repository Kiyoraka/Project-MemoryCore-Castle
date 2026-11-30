//! The companion's three books (MemoryCore's Decision Log, Post-Mortem and Topic Diary), kept in the
//! memory database (041_books.sql). The companion writes them through the door; the DIARY room reads
//! them as Decisions, Lessons and Topics; recall searches them beside the diary.
//!
//! ```text
//!  castle-memory decision add --title ".." --choice ".." --why ".." [--set-aside ".."] [--project ..] [--date D]
//!  castle-memory postmortem add --title ".." --what ".." --cause ".." --fix ".." --lesson ".." [--project ..] [--date D]
//!  castle-memory topic add --topic "<name>" --kind fix|command|lesson|discovery (--text ".." | --file <words>) [--date D]
//!  <book> list [--project p]   <book> show --id N   topic list   topic show --topic "<name>"
//! ```
//! Each page has a key the DIARY room opens it by: `db/decision/N.md`, `db/lesson/N.md` and
//! `db/topic/N.md` (N = the topic's id: one page per topic, its entries newest last).

use crate::door::Ask;
use crate::memory::{Page, Shelf};
use mysql::prelude::Queryable;

/// What a topic entry can be.
pub const KINDS: [&str; 4] = ["fix", "command", "lesson", "discovery"];

/// The DIARY room's three lists, by the word its switch sends.
pub const BOOKS: [&str; 3] = ["decision", "lesson", "topic"];

fn sql(what: &'static str) -> impl Fn(mysql::Error) -> String {
    move |_| format!("{what} did not work in the memory database.")
}

fn need<'a>(ask: &'a Ask, name: &str) -> Result<&'a str, String> {
    ask.get(name).filter(|v| !v.trim().is_empty()).ok_or(format!("--{name} is needed."))
}

fn day(ask: &Ask) -> Result<String, String> {
    match ask.get("date") {
        Some(d) if crate::door::is_date(d) => Ok(d.to_string()),
        Some(d) => Err(format!("{d} is not a date like 2026-11-10.")),
        None => Ok(chrono::Local::now().format("%Y-%m-%d").to_string()),
    }
}

fn id_of(ask: &Ask) -> Result<u64, String> {
    need(ask, "id")?.parse().map_err(|_| "--id is a number.".to_string())
}

/// The key a book's page opens by in the DIARY room.
pub fn page_key(book: &str, id: u64) -> String {
    format!("{}{book}/{id}.md", crate::store::PAGE_PREFIX)
}

// ---------- the pages as text ----------

/// A decision as a page.
pub fn decision_text(date: &str, title: &str, choice: &str, reasons: &str, set_aside: &str, project: &str) -> String {
    let mut out = format!("# {title}\n\n*Decided {date}{}*\n\n## The choice\n{}\n\n## Why\n{}\n", if project.is_empty() { String::new() } else { format!(" · {project}") }, choice.trim(), reasons.trim());
    if !set_aside.trim().is_empty() {
        out.push_str(&format!("\n## Set aside\n{}\n", set_aside.trim()));
    }
    out
}

/// A post-mortem as a page.
pub fn lesson_text(date: &str, title: &str, what: &str, cause: &str, fix: &str, lesson: &str, project: &str) -> String {
    format!(
        "# {title}\n\n*{date}{}*\n\n## What happened\n{}\n\n## The cause\n{}\n\n## The fix\n{}\n\n## The lesson\n{}\n",
        if project.is_empty() { String::new() } else { format!(" · {project}") },
        what.trim(),
        cause.trim(),
        fix.trim(),
        lesson.trim()
    )
}

/// A topic as a page: its entries, oldest first.
pub fn topic_text(name: &str, entries: &[(String, String, String)]) -> String {
    let mut out = format!("# {name}\n");
    for (date, kind, body) in entries {
        out.push_str(&format!("\n## {date} · {kind}\n{}\n", body.trim()));
    }
    out
}

// ---------- the door ----------

/// `castle-memory decision ...`
pub fn decision_door(conn: &mut mysql::Conn, ask: &Ask, words: &[&str]) -> Result<String, String> {
    match words {
        ["add"] => {
            let (title, choice) = (need(ask, "title")?, need(ask, "choice")?);
            let reasons = match ask.text()? { Some(t) if !t.trim().is_empty() => t, _ => need(ask, "why")?.to_string() };
            let date = day(ask)?;
            conn.exec_drop(
                "INSERT INTO decisions (decided_on, title, choice, reasons, set_aside, project) VALUES (?, ?, ?, ?, ?, ?)",
                (&date, title, choice, reasons.trim(), ask.get("set-aside").unwrap_or(""), ask.get("project").unwrap_or("")),
            )
            .map_err(sql("Keeping the decision"))?;
            Ok(format!("DECISION kept #{}: {title}", conn.last_insert_id()))
        }
        ["list"] => {
            let rows: Vec<(u64, String, String, String)> = conn
                .exec("SELECT id, DATE_FORMAT(decided_on, '%Y-%m-%d'), title, project FROM decisions WHERE ? = '' OR project = ? ORDER BY decided_on DESC, id DESC", (ask.get("project").unwrap_or(""), ask.get("project").unwrap_or("")))
                .map_err(sql("Reading the decisions"))?;
            Ok(if rows.is_empty() { "DECISIONS none yet".into() } else { rows.into_iter().map(|(id, d, t, p)| format!("#{id} {d} · {t}{}", if p.is_empty() { String::new() } else { format!(" · {p}") })).collect::<Vec<_>>().join("\n") })
        }
        ["show"] => read_decision(conn, id_of(ask)?),
        _ => Err("decision add --title .. --choice .. --why .. [--set-aside ..] [--project ..] [--date D] | decision list [--project ..] | decision show --id N".into()),
    }
}

/// `castle-memory postmortem ...`
pub fn postmortem_door(conn: &mut mysql::Conn, ask: &Ask, words: &[&str]) -> Result<String, String> {
    match words {
        ["add"] => {
            let title = need(ask, "title")?;
            let what = match ask.text()? { Some(t) if !t.trim().is_empty() => t, _ => need(ask, "what")?.to_string() };
            let (cause, fix, lesson) = (need(ask, "cause")?, need(ask, "fix")?, need(ask, "lesson")?);
            let date = day(ask)?;
            conn.exec_drop(
                "INSERT INTO post_mortems (happened_on, title, what_happened, cause, fix, lesson, project) VALUES (?, ?, ?, ?, ?, ?, ?)",
                (&date, title, what.trim(), cause, fix, lesson, ask.get("project").unwrap_or("")),
            )
            .map_err(sql("Keeping the post-mortem"))?;
            Ok(format!("POSTMORTEM kept #{}: {title}", conn.last_insert_id()))
        }
        ["list"] => {
            let rows: Vec<(u64, String, String, String)> = conn
                .exec("SELECT id, DATE_FORMAT(happened_on, '%Y-%m-%d'), title, lesson FROM post_mortems WHERE ? = '' OR project = ? ORDER BY happened_on DESC, id DESC", (ask.get("project").unwrap_or(""), ask.get("project").unwrap_or("")))
                .map_err(sql("Reading the post-mortems"))?;
            Ok(if rows.is_empty() { "POSTMORTEMS none yet".into() } else { rows.into_iter().map(|(id, d, t, l)| format!("#{id} {d} · {t} · lesson: {}", one_line(&l, 120))).collect::<Vec<_>>().join("\n") })
        }
        ["show"] => read_lesson(conn, id_of(ask)?),
        _ => Err("postmortem add --title .. --what .. --cause .. --fix .. --lesson .. [--project ..] [--date D] | postmortem list [--project ..] | postmortem show --id N".into()),
    }
}

/// `castle-memory topic ...`
pub fn topic_door(conn: &mut impl Queryable, ask: &Ask, words: &[&str]) -> Result<String, String> {
    match words {
        ["add"] => {
            let name = need(ask, "topic")?.trim().to_string();
            let kind = need(ask, "kind")?;
            if !KINDS.contains(&kind) {
                return Err(format!("--kind is one of {}.", KINDS.join(", ")));
            }
            let body = match ask.text()? { Some(t) if !t.trim().is_empty() => t, _ => need(ask, "text")?.to_string() };
            let date = day(ask)?;
            conn.exec_drop("INSERT INTO topics (name) VALUES (?) ON DUPLICATE KEY UPDATE name = name", (&name,)).map_err(sql("Keeping the topic"))?;
            let id: u64 = conn.exec_first("SELECT id FROM topics WHERE name = ?", (&name,)).map_err(sql("Keeping the topic"))?.ok_or("The topic could not be kept.")?;
            conn.exec_drop("INSERT INTO topic_entries (topic_id, noted_on, kind, body) VALUES (?, ?, ?, ?)", (id, &date, kind, body.trim())).map_err(sql("Keeping the topic"))?;
            Ok(format!("TOPIC {name}: {kind} kept"))
        }
        ["list"] => {
            let rows: Vec<(String, u64)> = conn
                .query("SELECT t.name, COUNT(e.id) FROM topics t LEFT JOIN topic_entries e ON e.topic_id = t.id GROUP BY t.id, t.name ORDER BY t.name")
                .map_err(sql("Reading the topics"))?;
            Ok(if rows.is_empty() { "TOPICS none yet".into() } else { rows.into_iter().map(|(n, c)| format!("{n} · {c} entr{}", if c == 1 { "y" } else { "ies" })).collect::<Vec<_>>().join("\n") })
        }
        ["show"] => {
            let name = need(ask, "topic")?;
            let id: Option<u64> = conn.exec_first("SELECT id FROM topics WHERE name = ?", (name.trim(),)).map_err(sql("Reading the topic"))?;
            read_topic(conn, id.ok_or(format!("TOPIC no topic named {name}"))?)
        }
        _ => Err(format!("topic add --topic <name> --kind {} (--text .. | --file <words>) [--date D] | topic list | topic show --topic <name>", KINDS.join("|"))),
    }
}

fn one_line(text: &str, max: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= max { flat } else { format!("{}...", flat.chars().take(max).collect::<String>()) }
}

// ---------- reading one page ----------

fn read_decision(conn: &mut impl Queryable, id: u64) -> Result<String, String> {
    let row: Option<(String, String, String, String, String, String)> = conn
        .exec_first("SELECT DATE_FORMAT(decided_on, '%Y-%m-%d'), title, choice, reasons, set_aside, project FROM decisions WHERE id = ?", (id,))
        .map_err(sql("Reading the decision"))?;
    let (d, t, c, r, s, p) = row.ok_or(format!("DECISION no #{id}"))?;
    Ok(decision_text(&d, &t, &c, &r, &s, &p))
}

fn read_lesson(conn: &mut impl Queryable, id: u64) -> Result<String, String> {
    let row: Option<(String, String, String, String, String, String, String)> = conn
        .exec_first("SELECT DATE_FORMAT(happened_on, '%Y-%m-%d'), title, what_happened, cause, fix, lesson, project FROM post_mortems WHERE id = ?", (id,))
        .map_err(sql("Reading the post-mortem"))?;
    let (d, t, w, c, f, l, p) = row.ok_or(format!("POSTMORTEM no #{id}"))?;
    Ok(lesson_text(&d, &t, &w, &c, &f, &l, &p))
}

fn read_topic(conn: &mut impl Queryable, id: u64) -> Result<String, String> {
    let name: Option<String> = conn.exec_first("SELECT name FROM topics WHERE id = ?", (id,)).map_err(sql("Reading the topic"))?;
    let name = name.ok_or("That topic is not in the database any more.")?;
    let entries: Vec<(String, String, String)> = conn
        .exec("SELECT DATE_FORMAT(noted_on, '%Y-%m-%d'), kind, body FROM topic_entries WHERE topic_id = ? ORDER BY noted_on, id", (id,))
        .map_err(sql("Reading the topic"))?;
    Ok(topic_text(&name, &entries))
}

/// A book's page by its key's kind and id, for the DIARY room's reader.
pub fn read(conn: &mut impl Queryable, book: &str, id: u64) -> Result<String, String> {
    match book {
        "decision" => read_decision(conn, id),
        "lesson" => read_lesson(conn, id),
        _ => read_topic(conn, id),
    }
}

// ---------- the DIARY room's lists, and recall ----------

/// One book as the DIARY room lists it: decisions and lessons by month, newest first; topics by name.
pub fn shelves(conn: &mut impl Queryable, book: &str) -> Result<Vec<Shelf>, String> {
    let pages: Vec<(u64, Option<String>, String)> = match book {
        "decision" => conn.query("SELECT id, DATE_FORMAT(decided_on, '%Y-%m-%d'), title FROM decisions ORDER BY decided_on DESC, id DESC"),
        "lesson" => conn.query("SELECT id, DATE_FORMAT(happened_on, '%Y-%m-%d'), title FROM post_mortems ORDER BY happened_on DESC, id DESC"),
        "topic" => conn.query("SELECT t.id, DATE_FORMAT(MAX(e.noted_on), '%Y-%m-%d'), t.name FROM topics t JOIN topic_entries e ON e.topic_id = t.id GROUP BY t.id, t.name ORDER BY t.name"),
        _ => return Err("Castle does not know that book.".into()),
    }
    .map_err(sql("Reading the book"))?;
    if book == "topic" {
        let pages: Vec<Page> = pages.into_iter().map(|(id, date, title)| Page { title, file: page_key(book, id), date, tree: None }).collect();
        return Ok(if pages.is_empty() { Vec::new() } else { vec![Shelf { name: "Topics".into(), pages }] });
    }
    let mut out: Vec<Shelf> = Vec::new();
    for (id, date, title) in pages {
        let month = date.as_deref().map(|d| d[..7].to_string()).unwrap_or_default();
        let page = Page { title, file: page_key(book, id), date, tree: None };
        match out.last_mut() {
            Some(shelf) if shelf.name == month => shelf.pages.push(page),
            _ => out.push(Shelf { name: month, pages: vec![page] }),
        }
    }
    Ok(out)
}

/// Every page of the three books for recall: each title says which book it came from.
pub fn recall_pages(conn: &mut impl Queryable) -> Vec<crate::recall::Page> {
    let mut out = Vec::new();
    let decisions: Vec<(u64, String, String, String, String, String, String)> = conn
        .query("SELECT id, DATE_FORMAT(decided_on, '%Y-%m-%d'), title, choice, reasons, set_aside, project FROM decisions")
        .unwrap_or_default();
    for (id, d, t, c, r, s, p) in decisions {
        out.push(crate::recall::Page { date: Some(d.clone()), title: format!("Decision: {t}"), body: decision_text(&d, &t, &c, &r, &s, &p), file: page_key("decision", id) });
    }
    let lessons: Vec<(u64, String, String, String, String, String, String, String)> = conn
        .query("SELECT id, DATE_FORMAT(happened_on, '%Y-%m-%d'), title, what_happened, cause, fix, lesson, project FROM post_mortems")
        .unwrap_or_default();
    for (id, d, t, w, c, f, l, p) in lessons {
        out.push(crate::recall::Page { date: Some(d.clone()), title: format!("Lesson: {t}"), body: lesson_text(&d, &t, &w, &c, &f, &l, &p), file: page_key("lesson", id) });
    }
    let topics: Vec<(u64, String)> = conn.query("SELECT id, name FROM topics").unwrap_or_default();
    for (id, name) in topics {
        let entries: Vec<(String, String, String)> = conn
            .exec("SELECT DATE_FORMAT(noted_on, '%Y-%m-%d'), kind, body FROM topic_entries WHERE topic_id = ? ORDER BY noted_on, id", (id,))
            .unwrap_or_default();
        let date = entries.last().map(|(d, _, _)| d.clone());
        out.push(crate::recall::Page { date, title: format!("Topic: {name}"), body: topic_text(&name, &entries), file: page_key("topic", id) });
    }
    out
}

/// The door command that reads a page recall found, by its key: a diary day, or a book's page.
pub fn read_command(file: &str, date: Option<&str>) -> String {
    match crate::store::page_of(file) {
        Some(("decision", id)) => format!("castle-memory decision show --id {id}"),
        Some(("lesson", id)) => format!("castle-memory postmortem show --id {id}"),
        Some(("topic", _)) => "castle-memory topic list (then topic show --topic <name>)".into(),
        _ => date.map(|d| format!("castle-memory diary show --date {d}")).unwrap_or_else(|| "castle-memory diary list".into()),
    }
}

// ---------- the way out and back in (Export, Move back to files, Move in) ----------

/// Where the books go when the memory is written out as files: readable pages, and one JSON file
/// that moving in again reads back whole.
pub const BOOKS_DIR: &str = "books";
pub const BOOKS_FILE: &str = "books/books.json";

/// The three books written out: `books/decisions.md`, `lessons.md`, `topics.md` to read, and
/// `books/books.json` to move back in. Nothing is written when the books are empty.
pub fn write_back(conn: &mut impl Queryable, to: &std::path::Path) -> Result<usize, String> {
    let decisions: Vec<(String, String, String, String, String, String)> = conn
        .query("SELECT DATE_FORMAT(decided_on, '%Y-%m-%d'), title, choice, reasons, set_aside, project FROM decisions ORDER BY decided_on, id")
        .map_err(sql("Reading the decisions"))?;
    let lessons: Vec<(String, String, String, String, String, String, String)> = conn
        .query("SELECT DATE_FORMAT(happened_on, '%Y-%m-%d'), title, what_happened, cause, fix, lesson, project FROM post_mortems ORDER BY happened_on, id")
        .map_err(sql("Reading the post-mortems"))?;
    let names: Vec<(u64, String)> = conn.query("SELECT id, name FROM topics ORDER BY name").map_err(sql("Reading the topics"))?;
    let mut topics = Vec::new();
    for (id, name) in names {
        let entries: Vec<(String, String, String)> = conn
            .exec("SELECT DATE_FORMAT(noted_on, '%Y-%m-%d'), kind, body FROM topic_entries WHERE topic_id = ? ORDER BY noted_on, id", (id,))
            .map_err(sql("Reading the topic"))?;
        topics.push((name, entries));
    }
    if decisions.is_empty() && lessons.is_empty() && topics.is_empty() {
        return Ok(0);
    }
    let dir = to.join(BOOKS_DIR);
    std::fs::create_dir_all(&dir).map_err(|_| "The books folder could not be written.".to_string())?;
    let put = |name: &str, text: String| std::fs::write(dir.join(name), text).map_err(|_| format!("books/{name} could not be written."));
    let mut n = 0;
    if !decisions.is_empty() {
        put("decisions.md", decisions.iter().map(|(d, t, c, r, s, p)| decision_text(d, t, c, r, s, p)).collect::<Vec<_>>().join("\n---\n\n"))?;
        n += 1;
    }
    if !lessons.is_empty() {
        put("lessons.md", lessons.iter().map(|(d, t, w, c, f, l, p)| lesson_text(d, t, w, c, f, l, p)).collect::<Vec<_>>().join("\n---\n\n"))?;
        n += 1;
    }
    if !topics.is_empty() {
        put("topics.md", topics.iter().map(|(name, entries)| topic_text(name, entries)).collect::<Vec<_>>().join("\n---\n\n"))?;
        n += 1;
    }
    let json = serde_json::json!({
        "decisions": decisions.iter().map(|(d, t, c, r, s, p)| serde_json::json!({"date": d, "title": t, "choice": c, "reasons": r, "setAside": s, "project": p})).collect::<Vec<_>>(),
        "lessons": lessons.iter().map(|(d, t, w, c, f, l, p)| serde_json::json!({"date": d, "title": t, "what": w, "cause": c, "fix": f, "lesson": l, "project": p})).collect::<Vec<_>>(),
        "topics": topics.iter().map(|(name, entries)| serde_json::json!({"name": name, "entries": entries.iter().map(|(d, k, b)| serde_json::json!({"date": d, "kind": k, "body": b})).collect::<Vec<_>>()})).collect::<Vec<_>>(),
    });
    put("books.json", serde_json::to_string_pretty(&json).unwrap_or_default())?;
    Ok(n + 1)
}

/// Moving in again: `books/books.json` read back into the three books (a page already there, by
/// its date and title, is not doubled), kept whole in `imported_files`, then the `books/` files
/// removed. Returns how many pages came in.
pub fn take_in(conn: &mut mysql::Conn, memory: &std::path::Path) -> Result<usize, String> {
    let file = memory.join(BOOKS_FILE);
    let Ok(text) = std::fs::read_to_string(&file) else { return Ok(0) };
    let v: serde_json::Value = serde_json::from_str(&text).map_err(|_| "books/books.json could not be read.".to_string())?;
    let s = |x: &serde_json::Value, k: &str| x[k].as_str().unwrap_or_default().to_string();
    let mut n = 0;
    let mut tx = conn.start_transaction(mysql::TxOpts::default()).map_err(sql("Opening the database"))?;
    for d in v["decisions"].as_array().into_iter().flatten() {
        let there: Option<u64> = tx.exec_first("SELECT id FROM decisions WHERE decided_on = ? AND title = ?", (s(d, "date"), s(d, "title"))).map_err(sql("Reading the decisions"))?;
        if there.is_none() {
            tx.exec_drop("INSERT INTO decisions (decided_on, title, choice, reasons, set_aside, project) VALUES (?, ?, ?, ?, ?, ?)", (s(d, "date"), s(d, "title"), s(d, "choice"), s(d, "reasons"), s(d, "setAside"), s(d, "project")))
                .map_err(sql("Keeping a decision"))?;
            n += 1;
        }
    }
    for l in v["lessons"].as_array().into_iter().flatten() {
        let there: Option<u64> = tx.exec_first("SELECT id FROM post_mortems WHERE happened_on = ? AND title = ?", (s(l, "date"), s(l, "title"))).map_err(sql("Reading the post-mortems"))?;
        if there.is_none() {
            tx.exec_drop(
                "INSERT INTO post_mortems (happened_on, title, what_happened, cause, fix, lesson, project) VALUES (?, ?, ?, ?, ?, ?, ?)",
                (s(l, "date"), s(l, "title"), s(l, "what"), s(l, "cause"), s(l, "fix"), s(l, "lesson"), s(l, "project")),
            )
            .map_err(sql("Keeping a post-mortem"))?;
            n += 1;
        }
    }
    for t in v["topics"].as_array().into_iter().flatten() {
        let name = s(t, "name");
        tx.exec_drop("INSERT INTO topics (name) VALUES (?) ON DUPLICATE KEY UPDATE name = name", (&name,)).map_err(sql("Keeping a topic"))?;
        let id: u64 = tx.exec_first("SELECT id FROM topics WHERE name = ?", (&name,)).map_err(sql("Keeping a topic"))?.ok_or("A topic could not be kept.")?;
        for e in t["entries"].as_array().into_iter().flatten() {
            let there: Option<u64> = tx.exec_first("SELECT id FROM topic_entries WHERE topic_id = ? AND noted_on = ? AND body = ?", (id, s(e, "date"), s(e, "body"))).map_err(sql("Reading a topic"))?;
            if there.is_none() {
                tx.exec_drop("INSERT INTO topic_entries (topic_id, noted_on, kind, body) VALUES (?, ?, ?, ?)", (id, s(e, "date"), s(e, "kind"), s(e, "body"))).map_err(sql("Keeping a topic"))?;
                n += 1;
            }
        }
    }
    tx.exec_drop(
        "INSERT INTO imported_files (path, body, sha256) VALUES (?, ?, ?) ON DUPLICATE KEY UPDATE body = VALUES(body), sha256 = VALUES(sha256), imported_at = NOW()",
        (BOOKS_FILE, &text, crate::db::sha256_hex(text.as_bytes())),
    )
    .map_err(sql("Keeping the books file"))?;
    tx.commit().map_err(sql("Keeping the books"))?;
    // read back whole before the files go
    let kept: Option<String> = conn.exec_first("SELECT body FROM imported_files WHERE path = ?", (BOOKS_FILE,)).map_err(sql("Checking the books file"))?;
    if kept.as_deref() == Some(text.as_str()) {
        for name in ["books.json", "decisions.md", "lessons.md", "topics.md"] {
            let _ = std::fs::remove_file(memory.join(BOOKS_DIR).join(name));
        }
        let _ = std::fs::remove_dir(memory.join(BOOKS_DIR));
    }
    Ok(n)
}

/// DIARY > Decisions, Lessons and Topics: one book's list.
#[tauri::command]
pub async fn memory_books(book: String, store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<Vec<Shelf>, String> {
    let s = store.get();
    if !s.room_on("diary") {
        return Err(crate::rooms::off_line("diary"));
    }
    if !BOOKS.contains(&book.as_str()) {
        return Err("Castle does not know that book.".into());
    }
    let folder = s.memory_folder.map(std::path::PathBuf::from).ok_or("No MemoryCore folder is chosen yet.")?;
    tauri::async_runtime::spawn_blocking(move || {
        let Some(mut conn) = crate::store::source(&folder) else { return Ok(Vec::new()) };
        crate::memdb::migrate(&mut conn)?;
        shelves(&mut conn, &book)
    })
    .await
    .map_err(|_| "The book could not be read.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_book_reads_as_a_page() {
        let d = decision_text("2026-12-01", "Rows over files", "Keep stories in the database", "One truth; Export gives the files back", "", "Castle");
        assert!(d.starts_with("# Rows over files\n\n*Decided 2026-12-01 · Castle*") && d.contains("## Why\nOne truth") && !d.contains("Set aside"));
        assert!(decision_text("2026-12-01", "T", "c", "r", "Files", "").contains("## Set aside\nFiles"));
        let l = lesson_text("2026-12-01", "The stale count", "A test failed", "Twelve skills were added", "Count them", "Count from the list, not a number", "");
        assert!(l.contains("## The cause\nTwelve skills were added") && l.contains("## The lesson\nCount from the list"));
        let t = topic_text("Git", &[("2026-11-30".into(), "command".into(), "git log -1".into()), ("2026-12-01".into(), "fix".into(), "fetch first".into())]);
        assert_eq!(t, "# Git\n\n## 2026-11-30 · command\ngit log -1\n\n## 2026-12-01 · fix\nfetch first\n");
    }

    #[test]
    fn a_found_page_says_how_to_read_it() {
        assert_eq!(read_command(&page_key("decision", 4), Some("2026-12-01")), "castle-memory decision show --id 4");
        assert_eq!(read_command(&page_key("lesson", 2), None), "castle-memory postmortem show --id 2");
        assert!(read_command(&page_key("topic", 9), None).starts_with("castle-memory topic list"));
        assert_eq!(read_command(&crate::store::diary_page_key(3), Some("2026-11-30")), "castle-memory diary show --date 2026-11-30");
    }

    /// Against a real server: the three books written through the door, listed, shown, read by
    /// their page keys, shelved for DIARY, and found by recall with the book named.
    #[test]
    #[ignore]
    fn live_the_books_are_written_read_and_found() {
        let config = std::env::var("CASTLE_TEST_DB").unwrap_or_else(|_| {
            // platform: windows-only - an on-demand live test run on Windows, where Castle's settings live under APPDATA
            let folder = std::env::var("APPDATA").unwrap() + "/com.memorycore.castle/settings.json";
            let port = serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(folder).unwrap()).unwrap()["dbPort"].as_u64().unwrap();
            format!("{port}:root:{}", crate::key::db_root().unwrap_or_default())
        });
        let mut p = config.splitn(3, ':');
        let port = p.next().unwrap().parse().unwrap();
        let (user, pass) = (p.next().unwrap().to_string(), p.next().unwrap_or("").to_string());
        let access = crate::memdb::provision(port, &user, &pass, &format!("Books Test {}", std::process::id())).unwrap();
        let mut c = crate::memdb::open(&access).unwrap();
        crate::memdb::migrate(&mut c).unwrap();
        let memory = std::env::temp_dir();
        let mut door = |line: &[&str]| crate::door::run(&mut c, &crate::door::parse(&line.iter().map(|s| s.to_string()).collect::<Vec<_>>()).unwrap(), &memory);

        assert!(door(&["decision", "add", "--title", "Rows over files", "--choice", "Keep the stories in the database", "--why", "One truth, and Export gives the files back", "--project", "Castle", "--date", "2026-12-01"]).unwrap().starts_with("DECISION kept #1"));
        assert!(door(&["decision", "add", "--title", "No"]).is_err(), "a choice is needed");
        assert!(door(&["postmortem", "add", "--title", "The stale count", "--what", "A live test failed", "--cause", "Twelve built-in skills", "--fix", "Count from the list", "--lesson", "Never hard-code a count of a growing list", "--date", "2026-11-30"]).unwrap().starts_with("POSTMORTEM kept #1"));
        assert_eq!(door(&["topic", "add", "--topic", "Git", "--kind", "command", "--text", "git log -1 --format=%h", "--date", "2026-11-29"]).unwrap(), "TOPIC Git: command kept");
        assert_eq!(door(&["topic", "add", "--topic", "Git", "--kind", "fix", "--text", "fetch and rebase before a push"]).unwrap(), "TOPIC Git: fix kept");
        assert!(door(&["topic", "add", "--topic", "Git", "--kind", "gossip", "--text", "x"]).is_err());

        assert_eq!(door(&["decision", "list"]).unwrap(), "#1 2026-12-01 · Rows over files · Castle");
        assert!(door(&["postmortem", "show", "--id", "1"]).unwrap().contains("## The lesson\nNever hard-code"));
        assert_eq!(door(&["topic", "list"]).unwrap(), "Git · 2 entries");
        assert!(door(&["topic", "show", "--topic", "Git"]).unwrap().contains("command\ngit log -1"));

        // the DIARY room's lists and reader
        let decisions = shelves(&mut c, "decision").unwrap();
        assert_eq!((decisions[0].name.as_str(), decisions[0].pages[0].file.as_str()), ("2026-12", "db/decision/1.md"));
        assert_eq!(shelves(&mut c, "topic").unwrap()[0].pages[0].title, "Git");
        let folder = crate::store::page_of("db/lesson/1.md").unwrap();
        assert_eq!(folder, ("lesson", 1));
        assert!(read(&mut c, "topic", 1).unwrap().starts_with("# Git"));

        // recall finds a book's page and names the book
        let (found, _) = crate::recall::recall_rows(&mut c, &["hard-code a count".to_string()], None, None, 10);
        let hit = found.iter().find(|f| f.file == "db/lesson/1.md").expect("the lesson is found");
        assert!(hit.title.starts_with("Lesson: "));
        assert!(crate::recall::lines(&found, 1, "by words").contains("read: castle-memory postmortem show --id 1"));

        // Export / Move back to files, then Move in again: every page comes back once
        let out = std::env::temp_dir().join(format!("castle-books-out-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        assert_eq!(write_back(&mut c, &out).unwrap(), 4);
        assert!(std::fs::read_to_string(out.join("books/lessons.md")).unwrap().contains("## The lesson\nNever hard-code"));
        c.query_drop("DELETE FROM decisions").unwrap();
        c.query_drop("DELETE FROM topics").unwrap();
        assert_eq!(take_in(&mut c, &out).unwrap(), 3, "the decision and the two topic entries; the lesson was still there");
        assert!(!out.join("books").exists(), "the files go once they read back");
        let mut door = |line: &[&str]| crate::door::run(&mut c, &crate::door::parse(&line.iter().map(|s| s.to_string()).collect::<Vec<_>>()).unwrap(), &memory);
        assert_eq!(door(&["decision", "list"]).unwrap(), "#2 2026-12-01 · Rows over files · Castle");
        assert_eq!(door(&["topic", "list"]).unwrap(), "Git · 2 entries");
        assert_eq!(take_in(&mut c, &out).unwrap(), 0, "nothing left to take in");
        let _ = std::fs::remove_dir_all(&out);

        c.query_drop(format!("DROP DATABASE `{}`", access.name)).unwrap();
    }
}
