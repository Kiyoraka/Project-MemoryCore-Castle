//! The door's decree verbs (`castle-memory decree list | show`), kept apart from door.rs: the
//! companion reads her person's decrees. There is no verb here that adds, changes or lifts one,
//! and that is the whole guard: only the member writes a decree, on PROFILE.

use crate::decrees::{self, Decree};
use crate::door::Ask;
use crate::door_plan::number;
use mysql::Conn;

/// The decree verbs may run before Castle's background migration has made the table: make sure.
fn ready(conn: &mut Conn) -> Result<(), String> {
    crate::memdb::migrate(conn).map(|_| ())
}

/// "DECREE 2 [active] Never publish a page unless I say so."
fn row_line(d: &Decree) -> String {
    format!("DECREE {} [{}] {}", d.number, d.status, d.words)
}

pub(crate) fn decree_list(conn: &mut Conn, ask: &Ask) -> Result<String, String> {
    ready(conn)?;
    let status = ask.get("status").map(str::trim).filter(|s| !s.is_empty());
    if let Some(s) = status {
        if !decrees::STATUSES.contains(&s) {
            return Err("--status is active or lifted.".into());
        }
    }
    let rows = decrees::list(conn, status)?;
    if rows.is_empty() {
        return Ok("DECREES none yet".into());
    }
    Ok(rows.iter().map(row_line).collect::<Vec<_>>().join("\n"))
}

pub(crate) fn decree_show(conn: &mut Conn, ask: &Ask) -> Result<String, String> {
    ready(conn)?;
    let n = number::<u32>(ask, "number")?.ok_or("--number is needed (the decree's number, like 2).")?;
    let d = decrees::get(conn, n)?.ok_or_else(|| format!("There is no Decree {n}."))?;
    let said = d.said_on.as_deref().map(|day| format!("Said on {day} | ")).unwrap_or_default();
    Ok(format!("{}\n{said}changed {}\n\nWhy: {}", row_line(&d), d.updated_at, d.reason.as_deref().unwrap_or("(no reason written)")))
}

/// Any other decree verb: said plainly, so she tells her person where a decree is written.
pub(crate) fn decree_other() -> Result<String, String> {
    Err("Only your person writes a decree, on the PROFILE tab. You can read them: `castle-memory decree list` and `decree show --number <n>`.".into())
}
