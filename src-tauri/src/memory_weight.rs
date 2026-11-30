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

// ---------- caps: replace, never grow ----------

/// The one write a cap refuses: one that leaves the section above its cap AND heavier than it was. A
/// lighter write always passes (an over-cap section is cut in steps); a section with no cap never refuses.
pub fn cap_refuses(cap: Option<u64>, old_tokens: u64, new_tokens: u64) -> bool {
    cap.is_some_and(|cap| new_tokens > cap && new_tokens > old_tokens)
}

/// The plain sentence a refused write says.
pub fn refusal(heading: &str, cap: u64, new_tokens: u64) -> String {
    format!("\"{heading}\" has a cap of about {cap} tokens and this would make it about {new_tokens}: replace or shorten what is there instead of adding to it. Your words are kept in the section's history.")
}

/// A section's cap, None when it has none (or the database has no caps yet).
pub fn cap_of(conn: &mut impl Queryable, heading: &str) -> Option<u64> {
    conn.exec_first::<Option<u64>, _, _>("SELECT cap_tokens FROM session_sections WHERE heading = ?", (heading,)).ok().flatten().flatten()
}

/// Keeps refused words in the section's history, marked refused, so nothing is lost.
pub fn keep_refused(conn: &mut impl Queryable, heading: &str, body: &str) {
    if conn.exec_drop("INSERT INTO session_section_history (heading, body, refused) VALUES (?, ?, 1)", (heading, body)).is_err() {
        let _ = conn.exec_drop("INSERT INTO session_section_history (heading, body) VALUES (?, ?)", (heading, body));
    }
}

/// The cap Settings suggests beside a section: its weight now, with room to breathe, in hundreds.
pub fn suggested_cap(tokens: u64) -> u64 {
    (tokens.max(150) * 5 / 4).div_ceil(100) * 100
}

/// Sets or clears a section's cap (the member's own choice in Settings).
pub fn set_cap(conn: &mut impl Queryable, heading: &str, cap: Option<u64>) -> Result<(), String> {
    let n: Option<u64> = conn.exec_first("SELECT COUNT(*) FROM session_sections WHERE heading = ?", (heading,)).map_err(sql("Reading the section"))?;
    if n.unwrap_or(0) == 0 {
        return Err("There is no such section.".into());
    }
    if cap.is_some_and(|c| !(50..=100_000).contains(&c)) {
        return Err("A cap is between 50 and 100,000 tokens.".into());
    }
    conn.exec_drop("UPDATE session_sections SET cap_tokens = ? WHERE heading = ?", (cap, heading)).map_err(sql("Saving the section"))
}

/// Settings > Database > What your companion carries: a section's cap (None clears it).
#[tauri::command]
pub async fn memory_section_cap(heading: String, cap: Option<u64>, store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<Vec<Weight>, String> {
    let folder = store.get().memory_folder.ok_or("No MemoryCore folder is chosen yet.")?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut conn = crate::store::source(std::path::Path::new(&folder)).ok_or("This needs the memory database: move your memory in first.")?;
        crate::memdb::migrate(&mut conn)?;
        set_cap(&mut conn, &heading, cap)?;
        weights(&mut conn)
    })
    .await
    .map_err(|_| "The cap could not be changed.".to_string())?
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
    fn a_cap_refuses_only_a_write_that_grows_past_it() {
        assert!(cap_refuses(Some(100), 90, 120), "past the cap and heavier");
        assert!(!cap_refuses(Some(100), 150, 130), "over the cap but lighter: cut in steps");
        assert!(!cap_refuses(Some(100), 150, 150), "the same weight never grows");
        assert!(!cap_refuses(Some(100), 40, 90), "under the cap");
        assert!(!cap_refuses(None, 10, 100_000), "no cap, never refused");
        assert!(refusal("Backlog", 100, 120).contains("replace or shorten"));
    }

    #[test]
    fn the_suggested_cap_leaves_room_to_breathe() {
        assert_eq!((suggested_cap(0), suggested_cap(400), suggested_cap(1_000)), (200, 500, 1_300));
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

#[cfg(test)]
mod live_tests {
    use super::*;

    /// Opt-in, isolated database (CASTLE_TEST_DB=port:admin:password): a member who never touches this
    /// wakes whole; a sleeping section leaves the wake and is named at its end; a capped section refuses
    /// only a heavier write, keeps the refused words, and lets a lighter one through.
    #[test]
    #[ignore]
    fn sleep_and_caps_on_a_real_database() {
        let spec = std::env::var("CASTLE_TEST_DB").expect("CASTLE_TEST_DB=port:admin:password");
        let mut bits = spec.splitn(3, ':');
        let port = bits.next().unwrap().parse().unwrap();
        let admin = bits.next().unwrap();
        let pw = bits.next().unwrap_or("");
        let access = crate::memdb::provision(port, admin, pw, &format!("Weight Test {}", std::process::id())).unwrap();
        let mut c = crate::memdb::open(&access).unwrap();
        crate::memdb::migrate(&mut c).unwrap();
        crate::mirror::set_section(&mut c, "Today", "a walk").unwrap();
        crate::mirror::set_section(&mut c, "Backlog", &"old idea ".repeat(50)).unwrap();
        let whole = crate::mirror::boot(&mut c).unwrap();
        assert!(whole.contains("a walk") && whole.contains("old idea") && !whole.contains("sleeping until asked"), "untouched, the wake is whole");
        set_sleeps(&mut c, "Backlog", true).unwrap();
        let light = crate::mirror::boot(&mut c).unwrap();
        assert!(light.contains("a walk") && !light.contains("old idea old idea"));
        assert!(light.contains("- Backlog · about") && light.contains("castle-memory session show --section \"Backlog\""));
        set_cap(&mut c, "Today", Some(50)).unwrap();
        let heavy = "word ".repeat(80);
        assert!(crate::mirror::set_section(&mut c, "Today", &heavy).is_err(), "above the cap and heavier");
        let kept: u64 = c.query_first("SELECT COUNT(*) FROM session_section_history WHERE heading = 'Today' AND refused = 1").unwrap().unwrap();
        assert_eq!(kept, 1, "the refused words are kept");
        set_cap(&mut c, "Backlog", Some(50)).unwrap();
        assert!(crate::mirror::set_section(&mut c, "Backlog", &"old idea ".repeat(40)).is_ok(), "over the cap but lighter passes");
    }
}
