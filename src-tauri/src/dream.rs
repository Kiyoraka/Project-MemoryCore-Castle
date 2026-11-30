//! Dreams as reviewed proposals (S-1130-5, Part D): a pass over the recent diary and the session memory
//! that never edits memory itself. Each change is a row with its own id, the old words and the new,
//! a reason and a proof the door checks. The member accepts or undoes each one in Settings; accept writes
//! through the session door (so the history holds it and caps apply), undo puts the text back and keeps
//! the row. Session memory only, for now.
//!
//! ```text
//!  castle-memory dream propose --file changes.json     the companion proposes (checked, stored as proposed)
//!  castle-memory dream list                            what waits for the member
//!  Settings > Database > What your companion carries   Dream · Accept · Undo   (the member decides; never the door)
//! ```

use mysql::prelude::Queryable;
use serde::{Deserialize, Serialize};

/// How many changes one dream may propose.
pub const MOST: usize = 5;

/// One proposed change as the companion writes it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Proposal {
    pub target: String,
    pub old_body: String,
    pub new_body: String,
    pub reason: String,
    pub proof: String,
}

/// One change as it is kept.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Change {
    pub id: u64,
    pub target: String,
    pub old_body: String,
    pub new_body: String,
    pub reason: String,
    pub proof: String,
    pub state: String,
}

fn sql(what: &'static str) -> impl Fn(mysql::Error) -> String {
    move |_| format!("{what} did not work in the memory database.")
}

/// A section's text as `set_section` takes it: its stored body without the `## heading` line.
pub fn content_of(body: &str, heading: &str) -> String {
    let body = body.strip_prefix(&format!("## {heading}\n")).unwrap_or(body);
    body.trim_end().to_string()
}

fn section_content(conn: &mut impl Queryable, heading: &str) -> Result<Option<String>, String> {
    let body: Option<String> = conn.exec_first("SELECT body FROM session_sections WHERE heading = ?", (heading,)).map_err(sql("Reading the section"))?;
    Ok(body.map(|b| content_of(&b, heading)))
}

/// Whether a proof names something that is there: a diary day or a session section.
fn proof_holds(conn: &mut impl Queryable, proof: &str) -> Result<bool, String> {
    if let Some(day) = proof.strip_prefix("diary:") {
        if !crate::door::is_date(day) {
            return Ok(false);
        }
        let n: Option<u64> = conn.exec_first("SELECT COUNT(*) FROM diary_entries WHERE entry_date = ?", (day,)).map_err(sql("Reading the diary"))?;
        return Ok(n.unwrap_or(0) > 0);
    }
    if let Some(heading) = proof.strip_prefix("section:") {
        return Ok(section_content(conn, heading.trim())?.is_some());
    }
    Ok(false)
}

/// Checks each proposal and keeps the good ones as proposed; says why the others were refused.
pub fn propose(conn: &mut impl Queryable, proposals: &[Proposal]) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    for p in proposals.iter().take(MOST) {
        let target = p.target.trim().trim_start_matches('#').trim();
        let why = match section_content(conn, target)? {
            None => Some("there is no such section"),
            Some(now) if now != p.old_body.trim_end() => Some("its old words are not the section's words now"),
            Some(_) if p.new_body.trim_end() == p.old_body.trim_end() => Some("it changes nothing"),
            Some(_) if p.reason.trim().is_empty() => Some("it gives no reason"),
            Some(_) if !proof_holds(conn, p.proof.trim())? => Some("its proof is not there"),
            Some(_) => None,
        };
        match why {
            Some(why) => lines.push(format!("DREAM refused \"{target}\": {why}")),
            None => {
                conn.exec_drop(
                    "INSERT INTO dream_changes (target, old_body, new_body, reason, proof) VALUES (?, ?, ?, ?, ?)",
                    (target, p.old_body.trim_end(), p.new_body.trim_end(), p.reason.trim().chars().take(500).collect::<String>(), p.proof.trim()),
                )
                .map_err(sql("Keeping the change"))?;
                let id: Option<u64> = conn.query_first("SELECT LAST_INSERT_ID()").map_err(sql("Keeping the change"))?;
                lines.push(format!("DREAM proposed #{} \"{target}\" - waiting for the member in Settings", id.unwrap_or(0)));
            }
        }
    }
    Ok(lines)
}

/// The changes, newest first: those waiting first, then what was decided.
pub fn list(conn: &mut impl Queryable) -> Result<Vec<Change>, String> {
    let rows: Vec<(u64, String, String, String, String, String, String)> = conn
        .query("SELECT id, target, old_body, new_body, reason, proof, state FROM dream_changes ORDER BY state <> 'proposed', id DESC LIMIT 50")
        .map_err(sql("Reading the dream"))?;
    Ok(rows.into_iter().map(|(id, target, old_body, new_body, reason, proof, state)| Change { id, target, old_body, new_body, reason, proof, state }).collect())
}

fn one(conn: &mut impl Queryable, id: u64) -> Result<Change, String> {
    list(conn)?.into_iter().find(|c| c.id == id).ok_or_else(|| format!("There is no change #{id}."))
}

/// The member accepts a change: written through the session door, so the history holds the old words
/// and a cap still applies. Refused when the section changed since it was proposed.
pub fn accept(conn: &mut impl Queryable, id: u64) -> Result<Change, String> {
    let c = one(conn, id)?;
    if c.state != "proposed" {
        return Err(format!("Change #{id} was already {}.", c.state));
    }
    if section_content(conn, &c.target)?.as_deref() != Some(c.old_body.as_str()) {
        return Err(format!("\"{}\" changed since this was proposed, so it was left as it is. Dream again for a fresh look.", c.target));
    }
    crate::mirror::set_section(conn, &c.target, &c.new_body)?;
    conn.exec_drop("UPDATE dream_changes SET state = 'accepted', decided_at = NOW() WHERE id = ?", (id,)).map_err(sql("Saving the change"))?;
    one(conn, id)
}

/// The member undoes a change: an accepted one puts its old words back (the row stays, marked undone);
/// one still waiting is simply set aside.
pub fn undo(conn: &mut impl Queryable, id: u64) -> Result<Change, String> {
    let c = one(conn, id)?;
    match c.state.as_str() {
        "accepted" => {
            crate::mirror::set_section(conn, &c.target, &c.old_body)?;
        }
        "proposed" => {}
        other => return Err(format!("Change #{id} was already {other}.")),
    }
    conn.exec_drop("UPDATE dream_changes SET state = 'undone', decided_at = NOW() WHERE id = ?", (id,)).map_err(sql("Saving the change"))?;
    one(conn, id)
}

/// The changes in the last `<changes>[...]</changes>` block of an answer.
pub fn read_changes(answer: &str) -> Vec<Proposal> {
    let Some(start) = answer.rfind("<changes>") else { return Vec::new() };
    let rest = &answer[start + "<changes>".len()..];
    let json = rest.split("</changes>").next().unwrap_or("");
    serde_json::from_str::<Vec<Proposal>>(json.trim()).unwrap_or_default()
}

/// What the dreamer is given: each session section, then the recent diary.
pub fn dream_words(sections: &[(String, String)], diary: &[(String, String)]) -> String {
    let mut out = String::from("Your session memory, section by section:\n");
    for (heading, body) in sections {
        out.push_str(&format!("\n### {heading}\n{}\n", content_of(body, heading)));
    }
    out.push_str("\nYour most recent diary pages:\n");
    for (title, body) in diary {
        out.push_str(&format!("\n--- {title} ---\n{body}\n"));
    }
    out.push_str("\nPropose your changes now, in one <changes> block.");
    out
}

/// The door's lines.
pub fn lines(changes: &[Change]) -> String {
    if changes.is_empty() {
        return "DREAM nothing waiting".into();
    }
    changes.iter().map(|c| format!("#{} · {} · \"{}\" · {} · proof {}", c.id, c.state, c.target, c.reason, c.proof)).collect::<Vec<_>>().join("\n")
}

// ---------- Settings > Database ----------

fn memory_conn(store: &crate::settings::SettingsStore) -> Result<mysql::Conn, String> {
    let folder = store.get().memory_folder.ok_or("No MemoryCore folder is chosen yet.")?;
    let mut conn = crate::store::source(std::path::Path::new(&folder)).ok_or("Dreams need the memory database: move your memory in first.")?;
    crate::memdb::migrate(&mut conn)?;
    Ok(conn)
}

#[tauri::command]
pub async fn dream_changes(app: tauri::AppHandle) -> Result<Vec<Change>, String> {
    use tauri::Manager;
    tauri::async_runtime::spawn_blocking(move || list(&mut memory_conn(&app.state::<crate::settings::SettingsStore>())?)).await.map_err(|_| "The dream could not be read.".to_string())?
}

#[tauri::command]
pub async fn dream_accept(app: tauri::AppHandle, id: u64) -> Result<Change, String> {
    use tauri::Manager;
    tauri::async_runtime::spawn_blocking(move || accept(&mut memory_conn(&app.state::<crate::settings::SettingsStore>())?, id)).await.map_err(|_| "The change stopped.".to_string())?
}

#[tauri::command]
pub async fn dream_undo(app: tauri::AppHandle, id: u64) -> Result<Change, String> {
    use tauri::Manager;
    tauri::async_runtime::spawn_blocking(move || undo(&mut memory_conn(&app.state::<crate::settings::SettingsStore>())?, id)).await.map_err(|_| "The change stopped.".to_string())?
}

const RULES: &str = include_str!("../resources/dream-rules.md");

/// The Dream button: one pass over the recent diary and the session memory, on the Helpers seat. The
/// companion only proposes; what comes back is checked like any proposal and waits for the member.
#[tauri::command]
pub async fn dream_now(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    use tauri::Manager;
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<crate::settings::SettingsStore>();
        let settings = store.get();
        let mut conn = memory_conn(&store)?;
        let folder = std::path::PathBuf::from(settings.memory_folder.clone().unwrap_or_default());
        let sections: Vec<(String, String)> = conn.query("SELECT heading, body FROM session_sections ORDER BY position, id").map_err(sql("Reading the session memory"))?;
        if sections.is_empty() {
            return Err("There is no session memory to dream over yet.".into());
        }
        let diary = crate::memory::recent_diary(&folder, 7, 4000, 24000);
        let place = store.folder().join("dream");
        std::fs::create_dir_all(&place).map_err(|_| "The dream folder could not be made.".to_string())?;
        let member = settings.member_name.clone().unwrap_or_else(|| "your person".into());
        let rules = RULES.replace("{{AI_NAME}}", &settings.companion_label()).replace("{{USER_NAME}}", &member);
        for name in std::iter::once("rules.md").chain(crate::setup::INSTRUCTION_FILES) {
            crate::oneshot::write_if_changed(&place.join(name), &rules);
        }
        let answer = crate::oneshot::run_seat(&settings, "helpers", &place, "rules.md", &dream_words(&sections, &diary), std::time::Duration::from_secs(300))?;
        let proposals = read_changes(&answer);
        if proposals.is_empty() {
            return Ok(vec!["DREAM nothing to tidy this time".into()]);
        }
        propose(&mut conn, &proposals)
    })
    .await
    .map_err(|_| "The dream stopped.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sections_text_is_its_body_without_the_heading() {
        assert_eq!(content_of("## Open threads\n- call Rin\n\n", "Open threads"), "- call Rin");
        assert_eq!(content_of("top words\n", "top"), "top words");
    }

    #[test]
    fn the_changes_come_from_the_last_block() {
        let answer = r#"thinking <changes>[]</changes>
<changes>[{"target":"Open threads","oldBody":"a","newBody":"b","reason":"done","proof":"diary:2026-11-30"}]</changes>"#;
        let c = read_changes(answer);
        assert_eq!(c.len(), 1);
        assert_eq!((c[0].target.as_str(), c[0].new_body.as_str(), c[0].proof.as_str()), ("Open threads", "b", "diary:2026-11-30"));
        assert!(read_changes("no block").is_empty());
        assert!(read_changes("<changes>not json</changes>").is_empty());
    }

    #[test]
    fn the_dreamer_is_given_each_section_then_the_diary() {
        let words = dream_words(&[("Open threads".into(), "## Open threads\n- call Rin\n".into())], &[("2026-11-30 - Rain".into(), "We walked.".into())]);
        assert!(words.contains("### Open threads\n- call Rin\n"));
        assert!(words.contains("--- 2026-11-30 - Rain ---\nWe walked."));
    }

    #[test]
    fn the_door_lines_name_each_change() {
        let c = Change { id: 3, target: "Open threads".into(), old_body: "a".into(), new_body: "b".into(), reason: "Rin was called".into(), proof: "diary:2026-11-30".into(), state: "proposed".into() };
        assert_eq!(lines(&[c]), "#3 · proposed · \"Open threads\" · Rin was called · proof diary:2026-11-30");
        assert_eq!(lines(&[]), "DREAM nothing waiting");
    }
}

#[cfg(test)]
mod live_tests {
    use super::*;

    /// Opt-in, isolated database (CASTLE_TEST_DB=port:admin:password): a proposal is checked, accept
    /// writes through the history, undo puts the words back, and a stale proposal is refused.
    #[test]
    #[ignore]
    fn propose_accept_and_undo() {
        let spec = std::env::var("CASTLE_TEST_DB").expect("CASTLE_TEST_DB=port:admin:password");
        let mut bits = spec.splitn(3, ':');
        let port = bits.next().unwrap().parse().unwrap();
        let admin = bits.next().unwrap();
        let pw = bits.next().unwrap_or("");
        let access = crate::memdb::provision(port, admin, pw, &format!("Dream Test {}", std::process::id())).unwrap();
        let mut c = crate::memdb::open(&access).unwrap();
        crate::memdb::migrate(&mut c).unwrap();
        crate::mirror::set_section(&mut c, "Open threads", "- call Rin\n- buy tea").unwrap();
        c.exec_drop("INSERT INTO diary_entries (entry_date, title, body) VALUES ('2026-11-30', 'Rain', 'We called Rin.')", ()).unwrap();
        let good = Proposal { target: "Open threads".into(), old_body: "- call Rin\n- buy tea".into(), new_body: "- buy tea".into(), reason: "Rin was called".into(), proof: "diary:2026-11-30".into() };
        let bad = Proposal { proof: "diary:2026-01-01".into(), ..good.clone() };
        let said = propose(&mut c, &[good, bad]).unwrap();
        assert!(said[0].starts_with("DREAM proposed #") && said[1].contains("its proof is not there"));
        let id = list(&mut c).unwrap()[0].id;
        accept(&mut c, id).unwrap();
        assert_eq!(section_content(&mut c, "Open threads").unwrap().as_deref(), Some("- buy tea"));
        assert!(accept(&mut c, id).is_err(), "decided once");
        undo(&mut c, id).unwrap();
        assert_eq!(section_content(&mut c, "Open threads").unwrap().as_deref(), Some("- call Rin\n- buy tea"));
        assert_eq!(list(&mut c).unwrap()[0].state, "undone", "the row stays");
    }
}
