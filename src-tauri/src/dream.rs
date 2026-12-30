//! Dreams as reviewed proposals (S-1130-5, Part D): a pass over the recent diary and the session memory
//! that never edits memory itself. Each change is a row with its own id, a kind, the old words and the new,
//! a reason and a proof the door checks. The member answers each one on the Dreams page (HOME's DREAMS card
//! and Settings open it); accept writes through the session door (so the history holds it and caps apply),
//! undo puts the text back and keeps the row. Session memory only, for now.
//!
//! ```text
//!  castle-memory dream propose --file changes.json     the companion proposes (checked, stored as proposed)
//!  castle-memory dream list                            what waits for the member
//!  the Dreams page                                     Dream now, Accept, No, Undo   (the member decides; never the door)
//!
//!  proposed --Accept--> accepted --Undo--> undone
//!     |
//!     +------No-------> dismissed
//! ```

use mysql::prelude::Queryable;
use serde::{Deserialize, Serialize};

/// How many changes one dream may propose.
pub const MOST: usize = 5;

/// How many waiting sections the DREAMS card may name.
const NAMED: usize = 3;

/// What a change does to its section.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// the whole section gets new words
    Replace,
    /// lines that are finished leave
    Drop,
    /// two or more lines that say the same become one
    Merge,
    /// one new line joins the end
    Add,
}

impl Kind {
    /// The kind a proposal names; none named is a replace, as every proposal was before the kinds.
    pub fn read(word: &str) -> Option<Kind> {
        match word.trim().to_ascii_lowercase().as_str() {
            "" | "replace" => Some(Kind::Replace),
            "drop" => Some(Kind::Drop),
            "merge" => Some(Kind::Merge),
            "add" => Some(Kind::Add),
            _ => None,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Kind::Replace => "replace",
            Kind::Drop => "drop",
            Kind::Merge => "merge",
            Kind::Add => "add",
        }
    }
}

/// One proposed change as the companion writes it. What a kind does not use is left out: a replace gives
/// `oldBody` and `newBody`, a drop `lines`, a merge `lines` and `newLine`, an add `newLine`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Proposal {
    pub kind: String,
    pub target: String,
    pub old_body: String,
    pub new_body: String,
    pub lines: Vec<String>,
    pub new_line: String,
    pub reason: String,
    pub proof: String,
}

/// One change as it is kept.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Change {
    pub id: u64,
    pub target: String,
    pub kind: String,
    /// the whole section before and after, for every kind
    pub old_body: String,
    pub new_body: String,
    /// only the words the change is about: the lines of a drop, a merge or an add, or the whole section
    pub was: String,
    pub becomes: String,
    pub reason: String,
    pub proof: String,
    pub state: String,
    pub proposed_at: String,
    pub decided_at: String,
}

/// What waits for the member, for HOME's card.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Waiting {
    pub count: usize,
    /// the newest sections named, at most `NAMED`
    pub titles: Vec<String>,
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

/// A proposal worked out against its section: the whole new section, and the lines it is about (None: all of it).
#[derive(Debug, Clone, PartialEq)]
pub struct Shaped {
    pub kind: Kind,
    pub new_body: String,
    pub was: Option<String>,
    pub becomes: Option<String>,
}

/// Where the named lines stand in the section. Every one must be there, and named as often as it stands
/// there, so it is never unclear which of two equal lines is meant. Spaces around a line do not count.
fn places(now: &str, lines: &[String]) -> Result<Vec<usize>, &'static str> {
    let named: Vec<&str> = lines.iter().flat_map(|l| l.split('\n')).map(str::trim).filter(|l| !l.is_empty()).collect();
    if named.is_empty() {
        return Err("it names no line");
    }
    let there: Vec<&str> = now.split('\n').map(str::trim).collect();
    for line in &named {
        match there.iter().filter(|t| *t == line).count() {
            0 => return Err("a line it names is not in the section"),
            stands if stands != named.iter().filter(|n| *n == line).count() => return Err("it does not name a line as often as the section holds it"),
            _ => {}
        }
    }
    Ok((0..there.len()).filter(|&i| named.contains(&there[i])).collect())
}

/// The new line of a merge or an add: one line, with words in it.
fn one_line(text: &str) -> Result<&str, &'static str> {
    let line = text.trim();
    if line.is_empty() {
        return Err("it gives no new line");
    }
    if line.contains('\n') {
        return Err("its new line is more than one line");
    }
    Ok(line)
}

/// Works a proposal out against the section's words as they are now, or says why it cannot stand.
pub fn shape(now: &str, p: &Proposal) -> Result<Shaped, &'static str> {
    let kind = Kind::read(&p.kind).ok_or("there is no such kind of change")?;
    let all: Vec<&str> = now.split('\n').collect();
    let words = |at: &[usize]| at.iter().map(|&i| all[i].trim_end()).collect::<Vec<_>>().join("\n");
    let without = |at: &[usize]| all.iter().enumerate().filter(|(i, _)| !at.contains(i)).map(|(_, l)| l.to_string()).collect::<Vec<_>>();
    let (new_body, was, becomes) = match kind {
        Kind::Replace => {
            if now != p.old_body.trim_end() {
                return Err("its old words are not the section's words now");
            }
            (p.new_body.clone(), None, None)
        }
        Kind::Drop => {
            let at = places(now, &p.lines)?;
            (without(&at).join("\n"), Some(words(&at)), Some(String::new()))
        }
        Kind::Merge => {
            let at = places(now, &p.lines)?;
            if at.len() < 2 {
                return Err("a merge names two lines or more");
            }
            // the one line stands where the first stood, as far in as it was
            let first = all[at[0]];
            let line = format!("{}{}", &first[..first.len() - first.trim_start().len()], one_line(&p.new_line)?);
            let mut left = without(&at);
            left.insert(at[0], line.clone());
            (left.join("\n"), Some(words(&at)), Some(line))
        }
        Kind::Add => {
            let line = one_line(&p.new_line)?;
            if all.iter().any(|l| l.trim() == line) {
                return Err("that line is already in the section");
            }
            (if now.is_empty() { line.to_string() } else { format!("{now}\n{line}") }, Some(String::new()), Some(line.to_string()))
        }
    };
    let new_body = new_body.trim_end().to_string();
    if new_body == now {
        return Err("it changes nothing");
    }
    Ok(Shaped { kind, new_body, was, becomes })
}

/// How many changes to this section, as its words are now, stand in one state (and with these new words, when given).
fn standing(conn: &mut impl Queryable, state: &str, target: &str, now: &str, new_body: Option<&str>) -> Result<u64, String> {
    let n: Option<u64> = conn
        .exec_first(
            "SELECT COUNT(*) FROM dream_changes WHERE state = ? AND target = ? AND old_body = ? AND new_body = COALESCE(?, new_body)",
            (state, target, now, new_body),
        )
        .map_err(sql("Reading the dream"))?;
    Ok(n.unwrap_or(0))
}

/// The section's words now and the change worked out, or the reason the change is refused.
fn check(conn: &mut impl Queryable, target: &str, p: &Proposal) -> Result<Result<(String, Shaped), &'static str>, String> {
    let Some(now) = section_content(conn, target)? else { return Ok(Err("there is no such section")) };
    let shaped = match shape(&now, p) {
        Ok(shaped) => shaped,
        Err(why) => return Ok(Err(why)),
    };
    if p.reason.trim().is_empty() {
        return Ok(Err("it gives no reason"));
    }
    if !proof_holds(conn, p.proof.trim())? {
        return Ok(Err("its proof is not there"));
    }
    // accepting one change makes a second one to the same words impossible, and a dream every night would
    // pile the same proposal up while the first still waits
    if standing(conn, "proposed", target, &now, None)? > 0 {
        return Ok(Err("a change to this section already waits for the member"));
    }
    if standing(conn, "dismissed", target, &now, Some(&shaped.new_body))? > 0 {
        return Ok(Err("the member already said No to this"));
    }
    Ok(Ok((now, shaped)))
}

/// Checks each proposal and keeps the good ones as proposed; says why the others were refused.
pub fn propose(conn: &mut impl Queryable, proposals: &[Proposal]) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    for p in proposals.iter().take(MOST) {
        let target = p.target.trim().trim_start_matches('#').trim();
        match check(conn, target, p)? {
            Err(why) => lines.push(format!("DREAM refused \"{target}\": {why}")),
            Ok((now, s)) => {
                conn.exec_drop(
                    "INSERT INTO dream_changes (target, kind, old_body, new_body, was_lines, becomes_lines, reason, proof) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
                    (target, s.kind.word(), now, s.new_body, s.was, s.becomes, p.reason.trim().chars().take(500).collect::<String>(), p.proof.trim()),
                )
                .map_err(sql("Keeping the change"))?;
                let id: Option<u64> = conn.query_first("SELECT LAST_INSERT_ID()").map_err(sql("Keeping the change"))?;
                lines.push(format!("DREAM proposed #{} {} \"{target}\" - waiting for the member on the Dreams page", id.unwrap_or(0), s.kind.word()));
            }
        }
    }
    Ok(lines)
}

const READ: &str = "SELECT id, target, kind, old_body, new_body, was_lines, becomes_lines, reason, proof, state, \
     DATE_FORMAT(proposed_at, '%Y-%m-%d %H:%i'), DATE_FORMAT(decided_at, '%Y-%m-%d %H:%i') FROM dream_changes";

type Row = (u64, String, String, String, String, Option<String>, Option<String>, String, String, String, Option<String>, Option<String>);

fn change_of((id, target, kind, old_body, new_body, was, becomes, reason, proof, state, proposed_at, decided_at): Row) -> Change {
    Change {
        id,
        target,
        kind,
        was: was.unwrap_or_else(|| old_body.clone()),
        becomes: becomes.unwrap_or_else(|| new_body.clone()),
        old_body,
        new_body,
        reason,
        proof,
        state,
        proposed_at: proposed_at.unwrap_or_default(),
        decided_at: decided_at.unwrap_or_default(),
    }
}

/// The changes, newest first: those waiting first, then what was decided.
pub fn list(conn: &mut impl Queryable) -> Result<Vec<Change>, String> {
    let rows: Vec<Row> = conn.query(format!("{READ} ORDER BY state <> 'proposed', id DESC LIMIT 50")).map_err(sql("Reading the dream"))?;
    Ok(rows.into_iter().map(change_of).collect())
}

/// How many changes wait, and the newest sections they are about.
pub fn waiting(conn: &mut impl Queryable) -> Result<Waiting, String> {
    let mut titles: Vec<String> = conn.query("SELECT target FROM dream_changes WHERE state = 'proposed' ORDER BY id DESC").map_err(sql("Reading the dream"))?;
    let count = titles.len();
    titles.truncate(NAMED);
    Ok(Waiting { count, titles })
}

fn one(conn: &mut impl Queryable, id: u64) -> Result<Change, String> {
    let row: Option<Row> = conn.exec_first(format!("{READ} WHERE id = ?"), (id,)).map_err(sql("Reading the dream"))?;
    row.map(change_of).ok_or_else(|| format!("There is no change #{id}."))
}

/// Why a press does not fit where the change stands, or None when it does. Accept and No answer a waiting
/// change; Undo takes back an accepted one, and is never a No.
fn not_now(id: u64, state: &str, needs: &str) -> Option<String> {
    if state == needs {
        return None;
    }
    Some(match state {
        "proposed" => format!("Change #{id} still waits for your answer, so there is nothing to undo."),
        "accepted" => format!("You already accepted change #{id}."),
        "dismissed" => format!("You already said No to change #{id}."),
        _ => format!("Change #{id} was already undone."),
    })
}

fn decide(conn: &mut impl Queryable, id: u64, state: &str) -> Result<Change, String> {
    conn.exec_drop("UPDATE dream_changes SET state = ?, decided_at = NOW() WHERE id = ?", (state, id)).map_err(sql("Saving the change"))?;
    one(conn, id)
}

/// The member accepts a change: written through the session door, so the history holds the old words
/// and a cap still applies. Refused when the section changed since it was proposed.
pub fn accept(conn: &mut impl Queryable, id: u64) -> Result<Change, String> {
    let c = one(conn, id)?;
    if let Some(why) = not_now(id, &c.state, "proposed") {
        return Err(why);
    }
    if section_content(conn, &c.target)?.as_deref() != Some(c.old_body.as_str()) {
        return Err(format!("\"{}\" changed since this was proposed, so it was left as it is. Dream again for a fresh look.", c.target));
    }
    crate::mirror::set_section(conn, &c.target, &c.new_body)?;
    decide(conn, id, "accepted")
}

/// The member says No: the waiting change is set aside and the memory stays as it is.
pub fn dismiss(conn: &mut impl Queryable, id: u64) -> Result<Change, String> {
    let c = one(conn, id)?;
    if let Some(why) = not_now(id, &c.state, "proposed") {
        return Err(why);
    }
    decide(conn, id, "dismissed")
}

/// The member undoes an accepted change: its old words go back and the row stays, marked undone. Refused
/// when the section has newer words since, which the old ones would write over.
pub fn undo(conn: &mut impl Queryable, id: u64) -> Result<Change, String> {
    let c = one(conn, id)?;
    if let Some(why) = not_now(id, &c.state, "accepted") {
        return Err(why);
    }
    if section_content(conn, &c.target)?.as_deref() != Some(c.new_body.as_str()) {
        return Err(format!("\"{}\" has newer words since you accepted this, so it was left as it is.", c.target));
    }
    crate::mirror::set_section(conn, &c.target, &c.old_body)?;
    decide(conn, id, "undone")
}

/// The changes in the last `<changes>[...]</changes>` block of an answer. One written wrongly is left out
/// and the others still count.
pub fn read_changes(answer: &str) -> Vec<Proposal> {
    let Some(start) = answer.rfind("<changes>") else { return Vec::new() };
    let rest = &answer[start + "<changes>".len()..];
    let json = rest.split("</changes>").next().unwrap_or("");
    let all: Vec<serde_json::Value> = serde_json::from_str(json.trim()).unwrap_or_default();
    all.into_iter().filter_map(|one| serde_json::from_value(one).ok()).collect()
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
    changes.iter().map(|c| format!("#{} · {} · {} · \"{}\" · {} · proof {}", c.id, c.state, c.kind, c.target, c.reason, c.proof)).collect::<Vec<_>>().join("\n")
}

// ---------- the Dreams page ----------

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

/// The DREAMS card on HOME: how many wait. An error while the memory is not in its database.
#[tauri::command]
pub async fn dream_waiting(app: tauri::AppHandle) -> Result<Waiting, String> {
    use tauri::Manager;
    tauri::async_runtime::spawn_blocking(move || waiting(&mut memory_conn(&app.state::<crate::settings::SettingsStore>())?)).await.map_err(|_| "The dream could not be read.".to_string())?
}

#[tauri::command]
pub async fn dream_dismiss(app: tauri::AppHandle, id: u64) -> Result<Change, String> {
    use tauri::Manager;
    tauri::async_runtime::spawn_blocking(move || dismiss(&mut memory_conn(&app.state::<crate::settings::SettingsStore>())?, id)).await.map_err(|_| "The change stopped.".to_string())?
}

#[tauri::command]
pub async fn dream_undo(app: tauri::AppHandle, id: u64) -> Result<Change, String> {
    use tauri::Manager;
    tauri::async_runtime::spawn_blocking(move || undo(&mut memory_conn(&app.state::<crate::settings::SettingsStore>())?, id)).await.map_err(|_| "The change stopped.".to_string())?
}

const RULES: &str = include_str!("../resources/dream-rules.md");

/// Dream now, and the night's dream: one pass over the recent diary and the session memory, on the Helpers seat. The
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
        // one written wrongly does not take the others with it
        let mixed = r#"<changes>[{"kind":"drop","lines":7},{"kind":"drop","target":"Today","lines":["- a"]}]</changes>"#;
        assert_eq!(read_changes(mixed).iter().map(|c| c.target.as_str()).collect::<Vec<_>>(), ["Today"]);
    }

    #[test]
    fn the_rules_show_one_example_of_every_kind() {
        let shown: Vec<Option<Kind>> = read_changes(RULES).iter().map(|p| Kind::read(&p.kind)).collect();
        assert_eq!(shown, [Some(Kind::Replace), Some(Kind::Drop), Some(Kind::Merge), Some(Kind::Add)]);
    }

    const NOW: &str = "- call Rin\n  - buy tea\n- get tea\n- fix the gate";

    fn asks(kind: &str, lines: &[&str], new_line: &str) -> Proposal {
        Proposal { kind: kind.into(), lines: lines.iter().map(|l| l.to_string()).collect(), new_line: new_line.into(), ..Default::default() }
    }

    fn refused(p: Proposal) -> &'static str {
        shape(NOW, &p).unwrap_err()
    }

    #[test]
    fn a_change_without_a_kind_is_a_replace_of_the_whole_section() {
        let p = Proposal { old_body: NOW.into(), new_body: "- fix the gate\n".into(), ..Default::default() };
        assert_eq!(shape(NOW, &p).unwrap(), Shaped { kind: Kind::Replace, new_body: "- fix the gate".into(), was: None, becomes: None });
        assert_eq!(refused(Proposal { old_body: "other words".into(), ..p.clone() }), "its old words are not the section's words now");
        assert_eq!(refused(Proposal { new_body: NOW.into(), ..p.clone() }), "it changes nothing");
        assert_eq!(refused(Proposal { kind: "burn".into(), ..p }), "there is no such kind of change");
    }

    #[test]
    fn a_drop_takes_out_only_lines_that_are_there() {
        let s = shape(NOW, &asks("drop", &["- call Rin", "- get tea"], "")).unwrap();
        assert_eq!(s, Shaped { kind: Kind::Drop, new_body: "  - buy tea\n- fix the gate".into(), was: Some("- call Rin\n- get tea".into()), becomes: Some(String::new()) });
        assert_eq!(refused(asks("drop", &["- call Ran"], "")), "a line it names is not in the section");
        assert_eq!(refused(asks("drop", &["- call Rin", "- call Ran"], "")), "a line it names is not in the section");
        assert_eq!(refused(asks("drop", &["call"], "")), "a line it names is not in the section", "a piece of a line is not a line");
        assert_eq!(refused(asks("drop", &["", " "], "")), "it names no line");
        assert_eq!(refused(asks("drop", &[], "")), "it names no line");
    }

    #[test]
    fn a_line_that_stands_twice_is_named_twice() {
        let twice = "- a\n- b\n- a";
        let why = "it does not name a line as often as the section holds it";
        assert_eq!(shape(twice, &asks("drop", &["- a"], "")), Err(why));
        assert_eq!(shape(twice, &asks("drop", &["- b", "- b"], "")), Err(why));
        assert_eq!(shape(twice, &asks("merge", &["- a", "- a"], "- a")).unwrap().new_body, "- a\n- b");
    }

    #[test]
    fn a_merge_puts_one_line_where_the_first_stood() {
        let s = shape(NOW, &asks("merge", &["- get tea", "- buy tea"], "- buy green tea")).unwrap();
        assert_eq!(s, Shaped { kind: Kind::Merge, new_body: "- call Rin\n  - buy green tea\n- fix the gate".into(), was: Some("  - buy tea\n- get tea".into()), becomes: Some("  - buy green tea".into()) });
        assert_eq!(refused(asks("merge", &["- buy tea"], "- x")), "a merge names two lines or more");
        assert_eq!(refused(asks("merge", &["- buy tea", "- gone"], "- x")), "a line it names is not in the section");
        assert_eq!(refused(asks("merge", &["- buy tea", "- get tea"], " ")), "it gives no new line");
        assert_eq!(refused(asks("merge", &["- buy tea", "- get tea"], "- x\n- y")), "its new line is more than one line");
    }

    #[test]
    fn an_add_joins_the_end_once() {
        let s = shape(NOW, &asks("add", &[], "- water the plants\n")).unwrap();
        assert_eq!((s.new_body.as_str(), s.was.as_deref(), s.becomes.as_deref()), ("- call Rin\n  - buy tea\n- get tea\n- fix the gate\n- water the plants", Some(""), Some("- water the plants")));
        assert_eq!(shape("", &asks("add", &[], "- first")).unwrap().new_body, "- first");
        assert_eq!(refused(asks("add", &[], "- buy tea")), "that line is already in the section");
        assert_eq!(refused(asks("add", &[], "")), "it gives no new line");
    }

    #[test]
    fn no_is_for_a_waiting_change_and_undo_for_an_accepted_one() {
        assert_eq!(not_now(3, "proposed", "proposed"), None);
        assert_eq!(not_now(3, "accepted", "accepted"), None);
        assert_eq!(not_now(3, "proposed", "accepted").unwrap(), "Change #3 still waits for your answer, so there is nothing to undo.");
        assert_eq!(not_now(3, "dismissed", "accepted").unwrap(), "You already said No to change #3.");
        assert_eq!(not_now(3, "accepted", "proposed").unwrap(), "You already accepted change #3.");
        assert_eq!(not_now(3, "undone", "proposed").unwrap(), "Change #3 was already undone.");
    }

    #[test]
    fn a_change_from_before_the_kinds_shows_its_whole_section() {
        let row = |was: Option<&str>, becomes: Option<&str>| {
            change_of((1, "Today".into(), "replace".into(), "old".into(), "new".into(), was.map(Into::into), becomes.map(Into::into), "r".into(), "p".into(), "proposed".into(), None, None))
        };
        assert_eq!((row(None, None).was, row(None, None).becomes), ("old".into(), "new".into()));
        assert_eq!((row(Some("- a"), Some("")).was, row(Some("- a"), Some("")).becomes), ("- a".into(), String::new()));
    }

    #[test]
    fn the_dreamer_is_given_each_section_then_the_diary() {
        let words = dream_words(&[("Open threads".into(), "## Open threads\n- call Rin\n".into())], &[("2026-11-30 - Rain".into(), "We walked.".into())]);
        assert!(words.contains("### Open threads\n- call Rin\n"));
        assert!(words.contains("--- 2026-11-30 - Rain ---\nWe walked."));
    }

    #[test]
    fn the_door_lines_name_each_change() {
        let c = Change { id: 3, target: "Open threads".into(), kind: "drop".into(), reason: "Rin was called".into(), proof: "diary:2026-11-30".into(), state: "proposed".into(), ..Default::default() };
        assert_eq!(lines(&[c]), "#3 · proposed · drop · \"Open threads\" · Rin was called · proof diary:2026-11-30");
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
        let good = Proposal { target: "Open threads".into(), old_body: "- call Rin\n- buy tea".into(), new_body: "- buy tea".into(), reason: "Rin was called".into(), proof: "diary:2026-11-30".into(), ..Default::default() };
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

    /// Opt-in, isolated database (CASTLE_TEST_DB=port:admin:password): a change from before the kinds is
    /// answered as before; a drop, a merge and an add are written by Accept alone; No leaves the memory as
    /// it is and is not asked again; a section that changed meanwhile is never written over.
    #[test]
    #[ignore]
    fn every_kind_is_proposed_and_answered() {
        let spec = std::env::var("CASTLE_TEST_DB").expect("CASTLE_TEST_DB=port:admin:password");
        let mut bits = spec.splitn(3, ':');
        let port = bits.next().unwrap().parse().unwrap();
        let admin = bits.next().unwrap();
        let pw = bits.next().unwrap_or("");
        let access = crate::memdb::provision(port, admin, pw, &format!("Dream Kinds Test {}", std::process::id())).unwrap();
        let mut c = crate::memdb::open(&access).unwrap();
        // the database as Castle left it before the kinds, with one change waiting in it
        for table in c.query::<String, _>("SHOW TABLES").unwrap() {
            c.query_drop("SET FOREIGN_KEY_CHECKS=0").unwrap();
            c.query_drop(format!("DROP TABLE `{table}`")).unwrap();
        }
        c.query_drop("SET FOREIGN_KEY_CHECKS=1").unwrap();
        crate::memdb::migrate_first(&mut c, 50).unwrap();
        crate::mirror::set_section(&mut c, "Today", "- old words").unwrap();
        c.query_drop("INSERT INTO dream_changes (target, old_body, new_body, reason, proof) VALUES ('Today', '- old words', '- new words', 'r', 'section:Today')").unwrap();
        assert_eq!(crate::memdb::migrate(&mut c).unwrap(), ["051_dream_kinds"]);
        let old = list(&mut c).unwrap().remove(0);
        assert_eq!((old.kind.as_str(), old.was.as_str(), old.becomes.as_str()), ("replace", "- old words", "- new words"));
        assert!(undo(&mut c, old.id).unwrap_err().contains("still waits"), "Undo is not a No");
        accept(&mut c, old.id).unwrap();
        assert!(dismiss(&mut c, old.id).is_err(), "No is not an Undo");
        undo(&mut c, old.id).unwrap();
        assert_eq!(section_content(&mut c, "Today").unwrap().as_deref(), Some("- old words"));

        crate::mirror::set_section(&mut c, "Open threads", "- call Rin\n- buy tea\n- get tea").unwrap();
        c.exec_drop("INSERT INTO diary_entries (entry_date, title, body) VALUES ('2026-11-30', 'Rain', 'We called Rin.')", ()).unwrap();
        let ask = |kind: &str, lines: &[&str], new_line: &str| Proposal {
            kind: kind.into(),
            target: "Open threads".into(),
            lines: lines.iter().map(|l| l.to_string()).collect(),
            new_line: new_line.into(),
            reason: "it is done".into(),
            proof: "diary:2026-11-30".into(),
            ..Default::default()
        };
        let now = |c: &mut mysql::Conn| section_content(c, "Open threads").unwrap().unwrap();
        let said = propose(&mut c, &[ask("drop", &["- call Ran"], ""), ask("drop", &["- call Rin"], ""), ask("add", &[], "- rest")]).unwrap();
        assert!(said[0].contains("a line it names is not in the section"), "{said:?}");
        assert!(said[1].starts_with("DREAM proposed #") && said[2].contains("already waits"), "{said:?}");
        assert_eq!(waiting(&mut c).unwrap(), Waiting { count: 1, titles: vec!["Open threads".into()] });
        assert_eq!(now(&mut c), "- call Rin\n- buy tea\n- get tea", "a proposal writes nothing");

        // No: the memory stays, and the same change is not asked again
        let id = list(&mut c).unwrap()[0].id;
        assert_eq!(dismiss(&mut c, id).unwrap().state, "dismissed");
        assert!(accept(&mut c, id).is_err() && undo(&mut c, id).is_err(), "answered once");
        assert_eq!(now(&mut c), "- call Rin\n- buy tea\n- get tea");
        assert!(propose(&mut c, &[ask("drop", &["- call Rin"], "")]).unwrap()[0].contains("already said No"));

        // merge, then add: each written by Accept
        propose(&mut c, &[ask("merge", &["- buy tea", "- get tea"], "- buy green tea")]).unwrap();
        let merged = list(&mut c).unwrap()[0].id;
        accept(&mut c, merged).unwrap();
        assert_eq!(now(&mut c), "- call Rin\n- buy green tea");
        propose(&mut c, &[ask("add", &[], "- rest")]).unwrap();
        let added = list(&mut c).unwrap()[0].id;
        accept(&mut c, added).unwrap();
        assert_eq!(now(&mut c), "- call Rin\n- buy green tea\n- rest");
        assert!(undo(&mut c, merged).unwrap_err().contains("newer words"), "an older change is not undone over newer words");
        undo(&mut c, added).unwrap();
        undo(&mut c, merged).unwrap();
        assert_eq!(now(&mut c), "- call Rin\n- buy tea\n- get tea");

        // the section changes while a drop waits
        propose(&mut c, &[ask("drop", &["- get tea"], "")]).unwrap();
        let stale = list(&mut c).unwrap()[0].id;
        crate::mirror::set_section(&mut c, "Open threads", "- get tea\n- something new").unwrap();
        assert!(accept(&mut c, stale).unwrap_err().contains("changed since this was proposed"));
        assert_eq!(now(&mut c), "- get tea\n- something new");
    }
}
