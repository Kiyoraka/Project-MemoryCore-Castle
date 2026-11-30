//! A lighter wake (S-1130-5, Part D): what the companion carries at every wake, weighed. Each memory
//! file and each session section has a weight in tokens - an estimate, said as one - shown to the
//! member in Settings > Database and printed by the door (`castle-memory memory weigh`); the wake ends
//! with one line giving the total.
//!
//! A token is about four characters of text; the figure is a guide for "is this growing?", never a bill.

use mysql::prelude::Queryable;
use serde::Serialize;

/// About how many tokens a text is: four characters a token, rounded up.
pub fn tokens(text: &str) -> u64 {
    (text.chars().count() as u64).div_ceil(4)
}

/// One part of the memory and its weight.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Weight {
    /// "file" (a memory file) or "section" (a session section)
    pub kind: &'static str,
    pub name: String,
    pub tokens: u64,
    /// read at every wake
    pub wakes: bool,
    /// a session section the member put to sleep until asked
    pub sleeps: bool,
    /// a session section's cap, in tokens
    pub cap: Option<u64>,
}

fn sql(what: &'static str) -> impl Fn(mysql::Error) -> String {
    move |_| format!("{what} did not work in the memory database.")
}

/// Every memory file and session section with its weight, in reading order.
pub fn weights(conn: &mut impl Queryable) -> Result<Vec<Weight>, String> {
    let files: Vec<(String, String, Option<u32>)> =
        conn.query("SELECT path, body, boot_order FROM memory_files ORDER BY COALESCE(boot_order, 999), path").map_err(sql("Reading the memory"))?;
    let mut out: Vec<Weight> =
        files.into_iter().map(|(path, body, boot)| Weight { kind: "file", name: path, tokens: tokens(&body), wakes: boot.is_some(), sleeps: false, cap: None }).collect();
    out.extend(sections(conn)?.into_iter().map(|s| Weight { kind: "section", tokens: tokens(&s.body), wakes: !s.sleeps, sleeps: s.sleeps, cap: s.cap, name: s.heading }));
    Ok(out)
}

/// One session section with its sleep and its cap.
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    pub heading: String,
    pub body: String,
    pub sleeps: bool,
    pub cap: Option<u64>,
}

/// The session sections in order. A database a newer migration has not reached yet (no sleep or cap
/// columns) reads as every section awake and uncapped.
pub fn sections(conn: &mut impl Queryable) -> Result<Vec<Section>, String> {
    match conn.query::<(String, String, u8, Option<u64>), _>("SELECT heading, body, sleeps, cap_tokens FROM session_sections ORDER BY position, id") {
        Ok(rows) => Ok(rows.into_iter().map(|(heading, body, sleeps, cap)| Section { heading, body, sleeps: sleeps != 0, cap }).collect()),
        Err(_) => {
            let rows: Vec<(String, String)> = conn.query("SELECT heading, body FROM session_sections ORDER BY position, id").map_err(sql("Reading the session memory"))?;
            Ok(rows.into_iter().map(|(heading, body)| Section { heading, body, sleeps: false, cap: None }).collect())
        }
    }
}

/// The session memory that wakes (every section not asleep, in order) and the sleeping ones.
pub fn waking_session(conn: &mut impl Queryable) -> Result<(String, Vec<Section>), String> {
    let all = sections(conn)?;
    let text = all.iter().filter(|s| !s.sleeps).map(|s| s.body.as_str()).collect::<String>();
    Ok((text, all.into_iter().filter(|s| s.sleeps).collect()))
}

/// The wake's last part when some sections sleep: one line each, with its weight and the command that
/// brings it.
pub fn sleeping_block(sleeping: &[Section]) -> String {
    if sleeping.is_empty() {
        return String::new();
    }
    let lines: Vec<String> = sleeping
        .iter()
        .map(|s| format!("- {} · about {} tokens · `castle-memory session show --section \"{}\"`", s.heading, tokens(&s.body), s.heading))
        .collect();
    format!("\n===== sleeping until asked =====\nThese parts of your session memory did not wake with you. Read one when it matters:\n{}\n", lines.join("\n"))
}

/// Puts a session section to sleep, or wakes it (the member's switch).
pub fn set_sleeps(conn: &mut impl Queryable, heading: &str, sleeps: bool) -> Result<(), String> {
    let n: Option<u64> = conn.exec_first("SELECT COUNT(*) FROM session_sections WHERE heading = ?", (heading,)).map_err(sql("Reading the section"))?;
    if n.unwrap_or(0) == 0 {
        return Err("There is no such section.".into());
    }
    conn.exec_drop("UPDATE session_sections SET sleeps = ? WHERE heading = ?", (sleeps as u8, heading)).map_err(sql("Saving the section"))
}

/// Settings > Database > What your companion carries: a section's Sleeps switch.
#[tauri::command]
pub async fn memory_section_sleep(heading: String, sleeps: bool, store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<Vec<Weight>, String> {
    let folder = store.get().memory_folder.ok_or("No MemoryCore folder is chosen yet.")?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut conn = crate::store::source(std::path::Path::new(&folder)).ok_or("This needs the memory database: move your memory in first.")?;
        crate::memdb::migrate(&mut conn)?;
        set_sleeps(&mut conn, &heading, sleeps)?;
        weights(&mut conn)
    })
    .await
    .map_err(|_| "The section could not be changed.".to_string())?
}

/// The weight that wakes with the companion: (memory files, session memory).
pub fn waking(weights: &[Weight]) -> (u64, u64) {
    let files = weights.iter().filter(|w| w.kind == "file" && w.wakes).map(|w| w.tokens).sum();
    let session = weights.iter().filter(|w| w.kind == "section" && w.wakes).map(|w| w.tokens).sum();
    (files, session)
}

/// The wake's last line: how much woke with the companion.
pub fn wake_line(weights: &[Weight]) -> String {
    let (files, session) = waking(weights);
    format!("\n===== how much you carry =====\nAbout {} tokens woke with you: memory files {files}, session memory {session}. `castle-memory memory weigh` shows each part.\n", files + session)
}

/// The door's `memory weigh`: one line a part, then the total.
pub fn weigh_lines(weights: &[Weight]) -> String {
    if weights.is_empty() {
        return "MEMORY nothing in the database".into();
    }
    let mut out: Vec<String> = weights
        .iter()
        .map(|w| format!("{} · {} · about {} tokens{}", if w.kind == "file" { "FILE" } else { "SECTION" }, w.name, w.tokens, if w.sleeps { " · sleeps until asked" } else if w.wakes { "" } else { " · not read at wake" }))
        .collect();
    let (files, session) = waking(weights);
    out.push(format!("WEIGHT about {} tokens at every wake (files {files}, session {session}) - an estimate", files + session));
    out.join("\n")
}

/// Settings > Database > What your companion carries.
#[tauri::command]
pub async fn memory_weights(store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<Vec<Weight>, String> {
    let folder = store.get().memory_folder.ok_or("No MemoryCore folder is chosen yet.")?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut conn = crate::store::source(std::path::Path::new(&folder)).ok_or("This needs the memory database: move your memory in first.")?;
        weights(&mut conn)
    })
    .await
    .map_err(|_| "The memory could not be weighed.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(kind: &'static str, name: &str, tokens: u64, wakes: bool) -> Weight {
        Weight { kind, name: name.into(), tokens, wakes, sleeps: false, cap: None }
    }

    #[test]
    fn a_sleeping_section_is_named_with_the_way_to_read_it() {
        let s = vec![Section { heading: "Backlog".into(), body: "x".repeat(400), sleeps: true, cap: None }];
        let block = sleeping_block(&s);
        assert!(block.contains("===== sleeping until asked ====="));
        assert!(block.contains("- Backlog · about 100 tokens · `castle-memory session show --section \"Backlog\"`"));
        assert_eq!(sleeping_block(&[]), "");
    }

    #[test]
    fn a_token_is_about_four_characters() {
        assert_eq!((tokens(""), tokens("abcd"), tokens("abcde"), tokens("アリス")), (0, 1, 2, 1));
    }

    #[test]
    fn only_what_wakes_counts_in_the_total() {
        let ws = vec![w("file", "master-memory.md", 100, true), w("file", "notes.md", 50, false), w("section", "Open threads", 30, true)];
        assert_eq!(waking(&ws), (100, 30));
        assert!(wake_line(&ws).contains("About 130 tokens woke with you: memory files 100, session memory 30."));
    }

    #[test]
    fn the_door_lists_each_part_then_the_total() {
        let ws = vec![w("file", "master-memory.md", 100, true), w("file", "notes.md", 50, false), w("section", "Open threads", 30, true)];
        let text = weigh_lines(&ws);
        assert!(text.starts_with("FILE · master-memory.md · about 100 tokens\nFILE · notes.md · about 50 tokens · not read at wake\nSECTION · Open threads · about 30 tokens"));
        assert!(text.ends_with("WEIGHT about 130 tokens at every wake (files 100, session 30) - an estimate"));
        assert_eq!(weigh_lines(&[]), "MEMORY nothing in the database");
    }
}
