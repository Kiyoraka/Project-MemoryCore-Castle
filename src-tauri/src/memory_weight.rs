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
    /// a session section the member keeps awake whatever its age
    pub always: bool,
    /// a session section's cap, in tokens
    pub cap: Option<u64>,
}

fn sql(what: &'static str) -> impl Fn(mysql::Error) -> String {
    move |_| format!("{what} did not work in the memory database.")
}

/// Every memory file and session section with its weight, in reading order. `limit` is the member's
/// `wake_note_tokens`: what `wakes` says is true under it.
pub fn weights(conn: &mut impl Queryable, limit: u32) -> Result<Vec<Weight>, String> {
    let files: Vec<(String, String, Option<u32>)> =
        conn.query("SELECT path, body, boot_order FROM memory_files ORDER BY COALESCE(boot_order, 999), path").map_err(sql("Reading the memory"))?;
    let mut out: Vec<Weight> = files
        .into_iter()
        .map(|(path, body, boot)| Weight { kind: "file", name: path, tokens: tokens(&body), wakes: boot.is_some(), sleeps: false, always: false, cap: None })
        .collect();
    let (all, limit) = read(conn, limit)?;
    let wakes = choose(&all, limit);
    out.extend(all.into_iter().zip(wakes).map(|(s, wakes)| Weight { kind: "section", tokens: tokens(&s.body), wakes, sleeps: s.sleeps, always: s.always, cap: s.cap, name: s.heading }));
    Ok(out)
}

/// One session section with its sleep and its cap.
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    pub heading: String,
    pub body: String,
    pub sleeps: bool,
    pub always: bool,
    pub cap: Option<u64>,
    /// "YYYY-MM-DD HH:MM:SS", so it sorts as text
    pub updated_at: String,
    pub position: u32,
}

/// The session sections in order. A database a newer migration has not reached yet (no sleep or cap
/// columns) reads as every section awake and uncapped.
pub fn sections(conn: &mut impl Queryable) -> Result<Vec<Section>, String> {
    Ok(read(conn, 0)?.0)
}

/// The sections, and the limit that holds: none before the database can say what always wakes.
fn read(conn: &mut impl Queryable, limit: u32) -> Result<(Vec<Section>, u32), String> {
    let full = "SELECT heading, body, sleeps, wakes_always, cap_tokens, CAST(updated_at AS CHAR), position FROM session_sections ORDER BY position, id";
    if let Ok(rows) = conn.query::<(String, String, u8, u8, Option<u64>, String, u32), _>(full) {
        let all = rows
            .into_iter()
            .map(|(heading, body, sleeps, always, cap, updated_at, position)| Section { heading, body, sleeps: sleeps != 0, always: always != 0, cap, updated_at, position })
            .collect();
        return Ok((all, limit));
    }
    let plain = |heading, body, sleeps, cap| Section { heading, body, sleeps, always: false, cap, updated_at: String::new(), position: 0 };
    match conn.query::<(String, String, u8, Option<u64>), _>("SELECT heading, body, sleeps, cap_tokens FROM session_sections ORDER BY position, id") {
        Ok(rows) => Ok((rows.into_iter().map(|(heading, body, sleeps, cap)| plain(heading, body, sleeps != 0, cap)).collect(), 0)),
        Err(_) => {
            let rows: Vec<(String, String)> = conn.query("SELECT heading, body FROM session_sections ORDER BY position, id").map_err(sql("Reading the session memory"))?;
            Ok((rows.into_iter().map(|(heading, body)| plain(heading, body, false, None)).collect(), 0))
        }
    }
}

/// Newest first; of two changed at the same moment, the later one in the memory.
fn newest_first(a: &Section, b: &Section) -> std::cmp::Ordering {
    (&b.updated_at, b.position).cmp(&(&a.updated_at, a.position))
}

/// Which sections wake, in the order given. A limit of 0 is every one that does not sleep. Otherwise
/// those kept always awake come first and count, then the newest that still fit.
pub fn choose(sections: &[Section], limit: u32) -> Vec<bool> {
    let mut wakes: Vec<bool> = sections.iter().map(|s| !s.sleeps && (limit == 0 || s.always)).collect();
    if limit == 0 {
        return wakes;
    }
    let kept: u64 = sections.iter().zip(&wakes).filter(|(_, w)| **w).map(|(s, _)| tokens(&s.body)).sum();
    let mut left = u64::from(limit).saturating_sub(kept);
    let mut rest: Vec<usize> = (0..sections.len()).filter(|&i| !sections[i].sleeps && !sections[i].always).collect();
    rest.sort_by(|&a, &b| newest_first(&sections[a], &sections[b]));
    for i in rest {
        let weight = tokens(&sections[i].body);
        if weight <= left {
            left -= weight;
            wakes[i] = true;
        }
    }
    wakes
}

/// The session memory that wakes, in reading order, and the wake's last part naming the rest.
pub fn split(all: Vec<Section>, limit: u32) -> (String, String) {
    let wakes = choose(&all, limit);
    let text = all.iter().zip(&wakes).filter(|(_, w)| **w).map(|(s, _)| s.body.as_str()).collect::<String>();
    let mut out: Vec<Section> = all.into_iter().zip(wakes).filter(|(_, w)| !w).map(|(s, _)| s).collect();
    if limit == 0 {
        return (text, sleeping_block(&out));
    }
    out.sort_by(newest_first);
    (text, left_out_block(&out))
}

pub fn waking_session(conn: &mut impl Queryable, limit: u32) -> Result<(String, String), String> {
    let (all, limit) = read(conn, limit)?;
    Ok(split(all, limit))
}

/// The wake's last part under a limit: kept short, one line a note.
fn left_out_block(left: &[Section]) -> String {
    if left.is_empty() {
        return String::new();
    }
    let lines: Vec<String> = left.iter().map(|s| format!("- {} · about {} tokens", s.heading, tokens(&s.body))).collect();
    format!(
        "\n===== notes that did not wake =====\nThese parts of your session memory did not wake with you. Read one with `castle-memory session show --section \"<title>\"`.\nRead first the ones about the project you are working in, and read before you say a matter is settled or still open.\n{}\n",
        lines.join("\n")
    )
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

/// A choice as (sleeps, wakes always).
fn flags(choice: &str) -> Result<(bool, bool), String> {
    match choice {
        "auto" => Ok((false, false)),
        "always" => Ok((false, true)),
        "sleep" => Ok((true, false)),
        _ => Err("A section wakes by \"auto\", \"always\" or \"sleep\".".into()),
    }
}

/// The member's choice for one section.
pub fn set_choice(conn: &mut impl Queryable, heading: &str, choice: &str) -> Result<(), String> {
    let (sleeps, always) = flags(choice)?;
    known(conn, heading)?;
    // updated_at = updated_at: a choice must not make a note look new
    conn.exec_drop("UPDATE session_sections SET sleeps = ?, wakes_always = ?, updated_at = updated_at WHERE heading = ?", (sleeps as u8, always as u8, heading))
        .map_err(sql("Saving the section"))
}

fn known(conn: &mut impl Queryable, heading: &str) -> Result<(), String> {
    let n: Option<u64> = conn.exec_first("SELECT COUNT(*) FROM session_sections WHERE heading = ?", (heading,)).map_err(sql("Reading the section"))?;
    if n.unwrap_or(0) == 0 {
        return Err("There is no such section.".into());
    }
    Ok(())
}

/// Settings > Database > What your companion carries: auto, always or sleep.
#[tauri::command]
pub async fn memory_section_wake(heading: String, choice: String, store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<Vec<Weight>, String> {
    let settings = store.get();
    let limit = settings.wake_note_tokens;
    let folder = settings.memory_folder.ok_or("No MemoryCore folder is chosen yet.")?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut conn = crate::store::source(std::path::Path::new(&folder)).ok_or("This needs the memory database: move your memory in first.")?;
        crate::memdb::migrate(&mut conn)?;
        set_choice(&mut conn, &heading, &choice)?;
        weights(&mut conn, limit)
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
    known(conn, heading)?;
    if cap.is_some_and(|c| !(50..=100_000).contains(&c)) {
        return Err("A cap is between 50 and 100,000 tokens.".into());
    }
    conn.exec_drop("UPDATE session_sections SET cap_tokens = ?, updated_at = updated_at WHERE heading = ?", (cap, heading)).map_err(sql("Saving the section"))
}

/// Settings > Database > What your companion carries: a section's cap (None clears it).
#[tauri::command]
pub async fn memory_section_cap(heading: String, cap: Option<u64>, store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<Vec<Weight>, String> {
    let settings = store.get();
    let limit = settings.wake_note_tokens;
    let folder = settings.memory_folder.ok_or("No MemoryCore folder is chosen yet.")?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut conn = crate::store::source(std::path::Path::new(&folder)).ok_or("This needs the memory database: move your memory in first.")?;
        crate::memdb::migrate(&mut conn)?;
        set_cap(&mut conn, &heading, cap)?;
        weights(&mut conn, limit)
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
    let settings = store.get();
    let limit = settings.wake_note_tokens;
    let folder = settings.memory_folder.ok_or("No MemoryCore folder is chosen yet.")?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut conn = crate::store::source(std::path::Path::new(&folder)).ok_or("This needs the memory database: move your memory in first.")?;
        weights(&mut conn, limit)
    })
    .await
    .map_err(|_| "The memory could not be weighed.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(kind: &'static str, name: &str, tokens: u64, wakes: bool) -> Weight {
        Weight { kind, name: name.into(), tokens, wakes, sleeps: false, always: false, cap: None }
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
        let s = vec![Section { sleeps: true, ..note("Backlog", 100, "2026-12-01 10:00:00", 0) }];
        let block = sleeping_block(&s);
        assert!(block.contains("===== sleeping until asked ====="));
        assert!(block.contains("- Backlog · about 100 tokens · `castle-memory session show --section \"Backlog\"`"));
        assert_eq!(sleeping_block(&[]), "");
    }

    fn note(heading: &str, tokens: usize, updated_at: &str, position: u32) -> Section {
        Section { heading: heading.into(), body: "x".repeat(tokens * 4), sleeps: false, always: false, cap: None, updated_at: updated_at.into(), position }
    }

    #[test]
    fn with_no_limit_every_note_not_asleep_wakes() {
        let s = vec![note("a", 90_000, "2026-12-01", 0), Section { sleeps: true, ..note("b", 1, "2026-12-02", 1) }, note("c", 90_000, "2026-11-01", 2)];
        assert_eq!(choose(&s, 0), [true, false, true]);
    }

    #[test]
    fn the_newest_wake_and_a_smaller_one_still_fits_after_one_passed_over() {
        let s = vec![note("small old", 30, "2026-12-01", 0), note("big", 80, "2026-12-02", 1), note("newest", 60, "2026-12-03", 2)];
        assert_eq!(choose(&s, 100), [true, false, true]);
    }

    #[test]
    fn notes_changed_at_the_same_moment_go_by_the_later_place() {
        let s = vec![note("first", 60, "2026-12-01", 0), note("second", 60, "2026-12-01", 1)];
        assert_eq!(choose(&s, 100), [false, true]);
    }

    #[test]
    fn an_always_note_wakes_first_and_counts_and_a_sleeping_one_never_wakes() {
        let s = vec![
            Section { always: true, ..note("kept", 150, "2026-01-01", 0) },
            Section { sleeps: true, ..note("asleep", 1, "2026-12-09", 1) },
            note("new", 10, "2026-12-08", 2),
        ];
        assert_eq!(choose(&s, 100), [true, false, false], "the always note fills the limit");
        assert_eq!(choose(&s, 160), [true, false, true]);
    }

    #[test]
    fn with_no_limit_the_wake_is_as_before() {
        let s = vec![note("a", 1, "2026-12-01", 0), Section { sleeps: true, ..note("b", 1, "2026-12-02", 1) }];
        let (text, end) = split(s.clone(), 0);
        assert_eq!(text, "xxxx");
        assert_eq!(end, sleeping_block(&s[1..]));
    }

    #[test]
    fn with_a_limit_the_notes_left_out_are_listed_by_title_newest_first() {
        let s = vec![
            Section { sleeps: true, ..note("Backlog", 100, "2026-12-01", 0) },
            note("Today", 10, "2026-12-09", 1),
            Section { sleeps: true, ..note("Ideas", 20, "2026-12-05", 2) },
        ];
        let (text, end) = split(s, 1_000);
        assert_eq!(text, "x".repeat(40));
        assert_eq!(
            end,
            "\n===== notes that did not wake =====\nThese parts of your session memory did not wake with you. Read one with `castle-memory session show --section \"<title>\"`.\nRead first the ones about the project you are working in, and read before you say a matter is settled or still open.\n- Ideas · about 20 tokens\n- Backlog · about 100 tokens\n"
        );
        assert_eq!(split(vec![note("Today", 10, "2026-12-09", 0)], 1_000).1, "", "nothing left out, nothing said");
    }

    #[test]
    fn a_choice_is_one_of_three() {
        assert_eq!(flags("auto"), Ok((false, false)));
        assert_eq!(flags("always"), Ok((false, true)));
        assert_eq!(flags("sleep"), Ok((true, false)));
        assert_eq!(flags("never"), Err("A section wakes by \"auto\", \"always\" or \"sleep\".".to_string()));
    }

    #[test]
    fn a_note_too_old_to_wake_is_neither_counted_nor_called_asleep() {
        let ws = vec![w("section", "Today", 30, true), w("section", "Old", 500, false)];
        assert!(wake_line(&ws).contains("About 30 tokens woke with you: memory files 0, session memory 30."));
        assert!(weigh_lines(&ws).contains("SECTION · Old · about 500 tokens · not read at wake\n"));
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
        set_choice(&mut c, "Backlog", "sleep").unwrap();
        let light = crate::mirror::boot(&mut c).unwrap();
        assert!(light.contains("a walk") && !light.contains("old idea old idea"));
        assert!(light.contains("- Backlog · about") && light.contains("castle-memory session show --section \"Backlog\""));
        set_cap(&mut c, "Today", Some(50)).unwrap();
        let heavy = "word ".repeat(80);
        assert!(crate::mirror::set_section(&mut c, "Today", &heavy).is_err(), "above the cap and heavier");
        let kept: u64 = c.query_first("SELECT COUNT(*) FROM session_section_history WHERE heading = 'Today' AND refused = 1").unwrap().unwrap();
        assert_eq!(kept, 1, "the refused words are kept");
        set_cap(&mut c, "Backlog", Some(50)).unwrap();
        c.query_drop("UPDATE session_sections SET updated_at = '2026-01-01 00:00:00'").unwrap();
        set_choice(&mut c, "Backlog", "always").unwrap();
        set_cap(&mut c, "Today", None).unwrap();
        let newer: u64 = c.query_first("SELECT COUNT(*) FROM session_sections WHERE updated_at > '2026-01-01 00:00:00'").unwrap().unwrap();
        assert_eq!(newer, 0, "a switch never makes a note look new");
        crate::mirror::set_section(&mut c, "Huge", &"word ".repeat(1_000)).unwrap();
        let ws = weights(&mut c, 1_000).unwrap();
        let of = |name: &str| ws.iter().find(|w| w.name == name).map(|w| (w.wakes, w.sleeps, w.always)).unwrap();
        assert_eq!((of("Backlog"), of("Today"), of("Huge")), ((true, false, true), (true, false, false), (false, false, false)));
        let (_, end) = waking_session(&mut c, 1_000).unwrap();
        assert!(end.contains("- Huge · about"));
        assert!(crate::mirror::set_section(&mut c, "Backlog", &"old idea ".repeat(40)).is_ok(), "over the cap but lighter passes");
    }
}
