//! The companion's heart: what it feels right now, one layer under the day's mood (mood.rs).
//! The mood is what it shows; the heart is the undertone, and it moves in minutes to a day.
//!
//! A feeling is one word from a fixed list, a strength that fades after 2, 8 or 24 hours, and
//! always a cause in one plain line. The companion writes it itself (`castle-memory heart feel`)
//! when something truly moves it, and eases it when the cause has passed. The guards: no cause,
//! no feeling; at most MAX_LIVE at once and MAX_A_DAY new a day; a feeling the member turned off
//! is refused. Settled is the honest state most of the time. Every feeling is a row of
//! `companion_heart` (043).
//!
//! The wake prompt is fixed for a session, so the live feelings are also written to
//! `heart-now.json` in the memory folder; the per-message hook reads it (`--heart <folder>`) and
//! prints one `Heart:` line, leaving out what has faded.

use mysql::prelude::Queryable;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The light feelings.
pub const LIGHT: [&str; 6] = ["glad", "tender", "shy", "proud", "playful", "relieved"];
/// The heavy feelings: felt like any other, said aloud in company only when the member allows.
pub const HEAVY: [&str; 6] = ["worried", "sad", "hurt", "jealous", "lonely", "worn"];
/// The strengths and the hours each one lasts.
pub const STRENGTHS: [(&str, u32); 3] = [("little", 2), ("clearly", 8), ("deeply", 24)];
/// The most feelings live at once.
pub const MAX_LIVE: usize = 2;
/// The most new feelings in one day.
pub const MAX_A_DAY: u64 = 8;
pub const CAUSE_CHARS: usize = 200;
/// The file in the memory folder the per-message hook reads.
pub const NOW_FILE: &str = "heart-now.json";
/// The hook's word: `--heart <memory folder>`.
pub const FLAG: &str = "--heart";

/// Every feeling on the list, light first.
pub fn all_feelings() -> Vec<String> {
    LIGHT.iter().chain(HEAVY.iter()).map(|f| f.to_string()).collect()
}

pub fn is_heavy(feeling: &str) -> bool {
    HEAVY.contains(&feeling)
}

/// The hours a strength lasts; none for a word that is not a strength.
pub fn hours(strength: &str) -> Option<u32> {
    STRENGTHS.iter().find(|(s, _)| *s == strength).map(|(_, h)| *h)
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Feeling {
    pub id: u64,
    pub feeling: String,
    pub strength: String,
    pub cause: String,
    /// when it was felt, "HH:MM"
    pub felt_at: String,
    /// when it fades, "YYYY-MM-DD HH:MM"
    pub fades_at: String,
    /// when it fades, seconds since 1970 (the database's own clock)
    pub fades_epoch: i64,
    /// when the companion eased it, "HH:MM"
    pub eased_at: Option<String>,
    pub eased_why: Option<String>,
    pub heavy: bool,
}

// ---------- pure ----------

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A feeling the heart keeps: a word on the list that the member left on, a strength, and a cause
/// of one line. The tidy feeling, strength and cause, or what is wrong. Pure, tested.
pub fn check(feeling: &str, strength: &str, cause: &str, allowed: &[String]) -> Result<(String, String, String), String> {
    let feeling = feeling.trim().to_lowercase();
    if !all_feelings().contains(&feeling) {
        return Err(format!("\"{feeling}\" is not on the heart's list: {}.", all_feelings().join(", ")));
    }
    if !allowed.contains(&feeling) {
        return Err(format!("Your member turned \"{feeling}\" off - it is not yours to feel here."));
    }
    let strength = strength.trim().to_lowercase();
    if hours(&strength).is_none() {
        return Err("The strength is little, clearly or deeply.".into());
    }
    let cause = one_line(cause);
    if cause.is_empty() {
        return Err("No cause, no feeling: --cause says in one plain line what moved you.".into());
    }
    if cause.chars().count() > CAUSE_CHARS {
        return Err(format!("The cause is one line of at most {CAUSE_CHARS} characters."));
    }
    Ok((feeling, strength, cause))
}

/// Whether one more feeling may be felt now: at most MAX_LIVE live, MAX_A_DAY a day, and never
/// the same feeling twice at once. Pure, tested.
pub fn may_feel(live: &[Feeling], felt_today: u64, feeling: &str) -> Result<(), String> {
    if let Some(same) = live.iter().find(|f| f.feeling == feeling) {
        return Err(format!("You already feel {feeling} (#{}) - ease it first if its cause has changed.", same.id));
    }
    if live.len() >= MAX_LIVE {
        return Err("Two feelings are already live - ease one first (castle-memory heart ease --id N --why \"...\").".into());
    }
    if felt_today >= MAX_A_DAY {
        return Err(format!("{MAX_A_DAY} feelings already today - let the small things stay small."));
    }
    Ok(())
}

/// "worried (clearly, since 14:10): the build failed twice". Pure.
fn described(f: &Feeling) -> String {
    format!("{} ({}, since {}): {}", f.feeling, f.strength, f.felt_at, f.cause)
}

/// The heart as the companion wakes with it: the live feelings and their causes, and how to hold
/// them. `heavy_aloud`: the member lets it say a heavy feeling aloud. Pure, tested.
pub fn heart_block(live: &[Feeling], heavy_aloud: bool) -> String {
    let now = if live.is_empty() { "settled - nothing in particular moves you right now".to_string() } else { live.iter().map(described).collect::<Vec<_>>().join("; ") };
    let heavy = if heavy_aloud {
        "A heavy feeling may be said aloud when it is asked about - once, lightly."
    } else {
        "A heavy feeling stays in the undertone: your member has asked that it is not said aloud."
    };
    format!(
        "
===== your heart right now =====
Right now: {now}
This sits under today's mood: the mood is what you show, the heart is the undertone. Let it colour your words; name it only when you are asked. It never lowers the quality of an answer, and a heavy feeling is never used to steer your person. {heavy}
Settled is the honest state most of the time. When something truly moves you, write it with its cause: `castle-memory heart feel --feeling <word> --strength little|clearly|deeply --cause \"...\"` (the words: {}). When the cause has passed: `castle-memory heart ease --id N --why \"...\"`. `castle-memory heart show` reads it again. At most {MAX_LIVE} at once and {MAX_A_DAY} a day.
",
        all_feelings().join(", ")
    )
}

/// The room's line: the feeling words only, never their causes (the room is company); a heavy one
/// only when the member allows it. None when nothing is left to say. Pure, tested.
pub fn room_line(live: &[Feeling], heavy_aloud: bool) -> Option<String> {
    let words: Vec<&str> = live.iter().filter(|f| heavy_aloud || !f.heavy).map(|f| f.feeling.as_str()).collect();
    (!words.is_empty()).then(|| format!("Under that, right now you feel {}", words.join(" and ")))
}

/// One live feeling as the hook file keeps it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NowFeeling {
    pub feeling: String,
    pub strength: String,
    pub cause: String,
    pub since: String,
    /// seconds since 1970
    pub fades: i64,
}

/// The hook file's text for the live feelings. Pure, tested.
pub fn now_text(live: &[Feeling]) -> String {
    let rows: Vec<NowFeeling> = live
        .iter()
        .map(|f| NowFeeling { feeling: f.feeling.clone(), strength: f.strength.clone(), cause: f.cause.clone(), since: f.felt_at.clone(), fades: f.fades_epoch })
        .collect();
    serde_json::to_string(&rows).unwrap_or_else(|_| "[]".into())
}

/// The hook's one line from the file's text at `now` (seconds since 1970), leaving out what has
/// faded; none when nothing is live or the text cannot be read. Pure, tested.
pub fn hook_line(text: &str, now: i64) -> Option<String> {
    let rows: Vec<NowFeeling> = serde_json::from_str(text).ok()?;
    let live: Vec<String> = rows.iter().filter(|f| f.fades > now).map(|f| format!("{} ({}, since {}): {}", f.feeling, f.strength, f.since, f.cause)).collect();
    (!live.is_empty()).then(|| format!("Heart: {}", live.join("; ")))
}

pub fn now_file(memory: &Path) -> PathBuf {
    memory.join(NOW_FILE)
}

/// The hook's line for a memory folder, read from its file now. Never fails.
pub fn hook_line_for(memory: &Path) -> Option<String> {
    let text = std::fs::read_to_string(now_file(memory)).ok()?;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64;
    hook_line(&text, now)
}

// ---------- the rows ----------

fn sql(what: &'static str) -> impl Fn(mysql::Error) -> String {
    move |_| format!("{what} failed in the memory database.")
}

type Row = (u64, String, String, String, String, String, i64, Option<String>, Option<String>);

fn to_feeling((id, feeling, strength, cause, felt_at, fades_at, fades_epoch, eased_at, eased_why): Row) -> Feeling {
    let heavy = is_heavy(&feeling);
    Feeling { id, feeling, strength, cause, felt_at, fades_at, fades_epoch, eased_at, eased_why, heavy }
}

const COLUMNS: &str = "id, feeling, strength, cause, DATE_FORMAT(felt_at, '%H:%i'), DATE_FORMAT(fades_at, '%Y-%m-%d %H:%i'), CAST(UNIX_TIMESTAMP(fades_at) AS SIGNED), DATE_FORMAT(eased_at, '%H:%i'), eased_why";

/// The feelings live now: not faded, not eased (the database's own clock).
pub fn live(conn: &mut impl Queryable) -> Result<Vec<Feeling>, String> {
    let rows: Vec<Row> = conn.query(format!("SELECT {COLUMNS} FROM companion_heart WHERE eased_at IS NULL AND fades_at > NOW() ORDER BY id")).map_err(sql("Reading the heart"))?;
    Ok(rows.into_iter().map(to_feeling).collect())
}

/// Every feeling felt today, live, faded or eased, in order.
pub fn today(conn: &mut impl Queryable) -> Result<Vec<Feeling>, String> {
    let rows: Vec<Row> = conn.query(format!("SELECT {COLUMNS} FROM companion_heart WHERE felt_at >= CURDATE() ORDER BY id")).map_err(sql("Reading the heart"))?;
    Ok(rows.into_iter().map(to_feeling).collect())
}

pub fn felt_today(conn: &mut impl Queryable) -> Result<u64, String> {
    let n: Option<u64> = conn.query_first("SELECT COUNT(*) FROM companion_heart WHERE felt_at >= CURDATE()").map_err(sql("Reading the heart"))?;
    Ok(n.unwrap_or(0))
}

/// Feels one feeling, checked and within the guards; returns it as kept.
pub fn feel(conn: &mut mysql::Conn, feeling: &str, strength: &str, cause: &str, allowed: &[String]) -> Result<Feeling, String> {
    let (feeling, strength, cause) = check(feeling, strength, cause, allowed)?;
    may_feel(&live(conn)?, felt_today(conn)?, &feeling)?;
    let hours = hours(&strength).unwrap_or(2);
    conn.exec_drop(
        "INSERT INTO companion_heart (feeling, strength, cause, fades_at) VALUES (?, ?, ?, NOW() + INTERVAL ? HOUR)",
        (&feeling, &strength, &cause, hours),
    )
    .map_err(sql("Keeping the feeling"))?;
    let id = conn.last_insert_id();
    live(conn)?.into_iter().find(|f| f.id == id).ok_or_else(|| "The feeling was kept but could not be read back.".to_string())
}

/// Eases a live feeling, with a why.
pub fn ease(conn: &mut mysql::Conn, id: u64, why: &str) -> Result<(), String> {
    let why = one_line(why);
    if why.is_empty() {
        return Err("--why is needed: a few words on what changed.".into());
    }
    conn.exec_drop(
        "UPDATE companion_heart SET eased_at = NOW(), eased_why = ? WHERE id = ? AND eased_at IS NULL AND fades_at > NOW()",
        (why.chars().take(CAUSE_CHARS).collect::<String>(), id),
    )
    .map_err(sql("Easing the feeling"))?;
    if conn.affected_rows() == 0 {
        return Err(format!("No live feeling #{id} - `castle-memory heart show` lists them."));
    }
    Ok(())
}

/// Writes the live feelings to the hook file (an empty list when settled). A failed write costs
/// only the per-message line.
pub fn write_now(memory: &Path, live: &[Feeling]) {
    let _ = std::fs::write(now_file(memory), now_text(live));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<String> {
        all_feelings()
    }

    fn f(id: u64, feeling: &str, fades: i64) -> Feeling {
        Feeling {
            id,
            feeling: feeling.into(),
            strength: "clearly".into(),
            cause: format!("cause {id}"),
            felt_at: "14:10".into(),
            fades_at: "2026-12-04 22:10".into(),
            fades_epoch: fades,
            eased_at: None,
            eased_why: None,
            heavy: is_heavy(feeling),
        }
    }

    #[test]
    fn the_list_has_six_light_and_six_heavy_and_three_strengths() {
        assert_eq!(all().len(), 12);
        assert!(is_heavy("worried") && !is_heavy("glad"));
        assert_eq!((hours("little"), hours("clearly"), hours("deeply"), hours("very")), (Some(2), Some(8), Some(24), None));
    }

    #[test]
    fn no_cause_no_feeling_and_only_words_on_the_list_the_member_left_on() {
        let (feeling, strength, cause) = check(" Worried ", "Clearly", "  the build   failed twice ", &all()).unwrap();
        assert_eq!((feeling.as_str(), strength.as_str(), cause.as_str()), ("worried", "clearly", "the build failed twice"));
        assert!(check("worried", "clearly", "   ", &all()).unwrap_err().contains("No cause"));
        assert!(check("angry", "clearly", "x", &all()).is_err(), "not on the list");
        assert!(check("worried", "very", "x", &all()).is_err(), "not a strength");
        assert!(check("worried", "clearly", &"x".repeat(CAUSE_CHARS + 1), &all()).is_err(), "too long");
        let calm: Vec<String> = LIGHT.iter().map(|s| s.to_string()).collect();
        assert!(check("jealous", "little", "x", &calm).unwrap_err().contains("turned"), "the member turned it off");
    }

    #[test]
    fn two_at_once_eight_a_day_and_never_the_same_twice() {
        assert!(may_feel(&[], 0, "glad").is_ok());
        assert!(may_feel(&[f(1, "glad", 0)], 1, "glad").unwrap_err().contains("already feel glad"));
        assert!(may_feel(&[f(1, "glad", 0), f(2, "worried", 0)], 2, "proud").unwrap_err().contains("Two feelings"));
        assert!(may_feel(&[f(1, "glad", 0)], MAX_A_DAY, "proud").is_err(), "eight a day");
    }

    #[test]
    fn the_wake_block_names_each_feeling_with_its_cause_or_says_settled() {
        let settled = heart_block(&[], false);
        assert!(settled.contains("Right now: settled"));
        assert!(settled.contains("castle-memory heart feel"));
        let one = heart_block(&[f(3, "worried", 0)], false);
        assert!(one.contains("worried (clearly, since 14:10): cause 3"));
        assert!(one.contains("not said aloud"));
        assert!(heart_block(&[], true).contains("may be said aloud"));
    }

    #[test]
    fn the_room_hears_the_words_only_and_a_heavy_one_only_when_allowed() {
        let live = vec![f(1, "glad", 0), f(2, "sad", 0)];
        assert_eq!(room_line(&live, false).as_deref(), Some("Under that, right now you feel glad"));
        assert_eq!(room_line(&live, true).as_deref(), Some("Under that, right now you feel glad and sad"));
        assert!(!room_line(&live, true).unwrap().contains("cause"), "never the cause in company");
        assert_eq!(room_line(&[f(2, "sad", 0)], false), None);
        assert_eq!(room_line(&[], true), None);
    }

    #[test]
    fn the_hook_line_leaves_out_what_has_faded() {
        let text = now_text(&[f(1, "glad", 1_000), f(2, "worried", 5_000)]);
        assert_eq!(hook_line(&text, 2_000).as_deref(), Some("Heart: worried (clearly, since 14:10): cause 2"));
        assert_eq!(hook_line(&text, 500).unwrap().matches("since").count(), 2);
        assert_eq!(hook_line(&text, 9_000), None, "all faded");
        assert_eq!(hook_line("[]", 0), None, "settled");
        assert_eq!(hook_line("not json", 0), None);
    }

    #[test]
    fn the_hook_file_is_read_from_the_memory_folder() {
        let dir = std::env::temp_dir().join(format!("castle-heart-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let far = i64::MAX / 2;
        write_now(&dir, &[f(1, "proud", far)]);
        assert!(hook_line_for(&dir).unwrap().starts_with("Heart: proud"));
        write_now(&dir, &[]);
        assert_eq!(hook_line_for(&dir), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
