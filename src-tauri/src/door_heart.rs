//! The door's heart verbs (`castle-memory heart show | feel | ease`): the companion reads what it
//! feels right now, feels something new when it is truly moved (always with a cause), and eases a
//! feeling whose cause has passed. Each change writes the hook file in the memory folder so the
//! next message carries it (heart.rs).

use crate::door::Ask;
use crate::heart;
use mysql::Conn;
use std::path::Path;

/// The heart verbs may run before Castle's background migration has made the table: make sure.
fn ready(conn: &mut Conn) -> Result<(), String> {
    crate::memdb::migrate(conn).map(|_| ())
}

/// The member's heart choices, read from Castle's settings on disk (the door is its own process).
/// No settings file: the defaults (on, every feeling, heavy ones kept quiet).
fn choices() -> (bool, Vec<String>) {
    let settings = crate::settings::from_disk().unwrap_or_default();
    (settings.heart_on, settings.heart_feelings)
}

/// "#4 worried (clearly, since 14:10, fades 2026-12-04 22:10): the build failed twice". Pure.
pub fn line(f: &heart::Feeling) -> String {
    let end = match (&f.eased_at, &f.eased_why) {
        (Some(at), why) => format!("eased {at}{}", why.as_deref().map(|w| format!(" - {w}")).unwrap_or_default()),
        _ => format!("fades {}", f.fades_at),
    };
    format!("#{} {} ({}, since {}, {end}): {}", f.id, f.feeling, f.strength, f.felt_at, f.cause)
}

pub(crate) fn heart_show(conn: &mut Conn, memory: &Path) -> Result<String, String> {
    ready(conn)?;
    let (on, allowed) = choices();
    if !on {
        return Ok("HEART off - your member keeps you without a heart for now".into());
    }
    let live = heart::live(conn)?;
    heart::write_now(memory, &live);
    let today = heart::today(conn)?;
    let now = if live.is_empty() { "HEART settled".to_string() } else { format!("HEART\n{}", live.iter().map(line).collect::<Vec<_>>().join("\n")) };
    let earlier: Vec<String> = today.iter().filter(|f| !live.iter().any(|l| l.id == f.id)).map(line).collect();
    let earlier = if earlier.is_empty() { String::new() } else { format!("\nEarlier today:\n{}", earlier.join("\n")) };
    let left = heart::MAX_A_DAY.saturating_sub(today.len() as u64);
    Ok(format!("{now}{earlier}\nNew feelings left today: {left}\nYours to feel: {}", allowed.join(", ")))
}

pub(crate) fn heart_feel(conn: &mut Conn, ask: &Ask, memory: &Path) -> Result<String, String> {
    ready(conn)?;
    let (on, allowed) = choices();
    if !on {
        return Err("Your member keeps you without a heart for now (Settings > Companion > Heart).".into());
    }
    let feeling = ask.get("feeling").ok_or("--feeling is needed: one word from the heart's list.")?;
    let strength = ask.get("strength").unwrap_or("little");
    let cause = ask.get("cause").ok_or("--cause is needed: no cause, no feeling.")?;
    let kept = heart::feel(conn, feeling, strength, cause, &allowed)?;
    heart::write_now(memory, &heart::live(conn)?);
    Ok(format!("HEART feel {}", line(&kept)))
}

pub(crate) fn heart_ease(conn: &mut Conn, ask: &Ask, memory: &Path) -> Result<String, String> {
    ready(conn)?;
    let id: u64 = ask.get("id").ok_or("--id is needed: the feeling's number (castle-memory heart show).")?.trim().trim_start_matches('#').parse().map_err(|_| "--id is the feeling's number (castle-memory heart show).".to_string())?;
    let why = ask.get("why").ok_or("--why is needed: a few words on what changed.")?;
    heart::ease(conn, id, why)?;
    heart::write_now(memory, &heart::live(conn)?);
    Ok(format!("HEART eased #{id}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(eased: bool) -> heart::Feeling {
        heart::Feeling {
            id: 4,
            feeling: "worried".into(),
            strength: "clearly".into(),
            cause: "the build failed twice".into(),
            felt_at: "14:10".into(),
            fades_at: "2026-12-04 22:10".into(),
            fades_epoch: 0,
            eased_at: eased.then(|| "15:00".into()),
            eased_why: eased.then(|| "it passed".into()),
            heavy: true,
        }
    }

    #[test]
    fn a_feeling_reads_as_one_line_live_or_eased() {
        assert_eq!(line(&f(false)), "#4 worried (clearly, since 14:10, fades 2026-12-04 22:10): the build failed twice");
        assert_eq!(line(&f(true)), "#4 worried (clearly, since 14:10, eased 15:00 - it passed): the build failed twice");
    }
}
