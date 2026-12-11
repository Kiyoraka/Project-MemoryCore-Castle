//! Memory copies (Phase 89.2): in an edition with its own database, each person's memory is copied
//! one way from their own PC to the company's database at Save diary, and kept private to them. The
//! copy never comes back down and never overwrites anything on the PC.
//!
//! ```text
//!  their PC (memdb)                         the company's database
//!  diary_entries, projects,     Save diary   memory_copies   <- nobody is granted this table
//!  memory_files, session_sections, --------> my_memory       <- each person: their own rows only
//!  reminders                     changed     memory_activity <- the CEO: counts and times, no text
//!                                rows only
//! ```
//!
//! The guard is the view, not the app (resources/edition-schema/003_memory_copies.sql): my_memory
//! runs as its definer and shows only the rows whose sign_in is the name the person signed in with
//! (USER(), cut at the last @), and WITH CHECK OPTION refuses a row written under another name. So
//! the CEO, granted memory_activity alone, sees how much each person keeps and when, never a word of
//! it. This file is the pure part: what is copied, what changed since the last copy, the grants, the
//! statements. Nothing here touches a network or a database.

use sha2::{Digest, Sha256};
use std::collections::HashMap;

use crate::edition_db::account;
use crate::edition_unlock::database_name_ok;

/// One kind of memory and the local table (resources/schema) it is read from: the column that names
/// a row for good (`reference`), its title, its text.
#[derive(Debug, Clone, PartialEq)]
pub struct Kind {
    pub kind: &'static str,
    pub table: &'static str,
    pub reference: &'static str,
    pub title: &'static str,
    pub body: &'static str,
}

/// The memory that is copied. Left out on purpose: the history tables (the copy keeps the latest
/// only), skills (shared plugin files, not a person's memory) and project_plans (not sure yet which
/// column keeps a plan for good).
pub const KINDS: [Kind; 5] = [
    Kind { kind: "diary", table: "diary_entries", reference: "id", title: "title", body: "body" },
    Kind { kind: "projects", table: "projects", reference: "name", title: "name", body: "body" },
    Kind { kind: "memory_files", table: "memory_files", reference: "path", title: "title", body: "body" },
    Kind { kind: "session_memory", table: "session_sections", reference: "heading", title: "heading", body: "body" },
    Kind { kind: "reminders", table: "reminders", reference: "id", title: "title", body: "detail" },
];

/// The largest body copied: a bigger one is skipped with a reason, never cut.
pub const MOST_BODY: usize = 1024 * 1024;
/// memory_copies.ref is VARCHAR(190) (a key of utf8mb4 columns keeps under InnoDB's limit).
pub const MOST_REF: usize = 190;
/// memory_copies.title is VARCHAR(255).
pub const MOST_TITLE: usize = 255;

/// One local row as it is copied.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub kind: String,
    pub reference: String,
    pub title: String,
    pub body: String,
}

/// What Save diary does with one row: send it, or leave it on the PC and say why.
#[derive(Debug, Clone, PartialEq)]
pub enum Copy {
    Send { row: Row, digest: String },
    Skip { kind: String, reference: String, reason: String },
}

/// sha256 (hex) of kind, ref, title and body, each length-prefixed so no two rows share one by
/// moving text from one field to the next.
pub fn digest(row: &Row) -> String {
    let mut hash = Sha256::new();
    for part in [&row.kind, &row.reference, &row.title, &row.body] {
        hash.update((part.len() as u64).to_be_bytes());
        hash.update(part.as_bytes());
    }
    format!("{:x}", hash.finalize())
}

/// Why a row cannot be copied, when it cannot.
pub fn too_big(row: &Row) -> Option<String> {
    if row.body.len() > MOST_BODY {
        return Some(format!("{} \"{}\" is over 1 MiB, so it stays on this PC only.", row.kind, row.title));
    }
    if row.reference.chars().count() > MOST_REF {
        return Some(format!("{} \"{}\" has a name longer than {MOST_REF} characters, so it stays on this PC only.", row.kind, row.title));
    }
    if row.title.chars().count() > MOST_TITLE {
        return Some(format!("{} has a title longer than {MOST_TITLE} characters, so it stays on this PC only.", row.kind));
    }
    None
}

/// The rows to copy: new ones, and ones whose digest differs from the one kept (kind, ref) -> digest
/// that my_memory gave back. A row that has not changed is left out; one too big is a Skip.
pub fn changed(rows: Vec<Row>, kept: &HashMap<(String, String), String>) -> Vec<Copy> {
    let mut out = Vec::new();
    for row in rows {
        let now = digest(&row);
        if kept.get(&(row.kind.clone(), row.reference.clone())) == Some(&now) {
            continue;
        }
        match too_big(&row) {
            Some(reason) => out.push(Copy::Skip { kind: row.kind, reference: row.reference, reason }),
            None => out.push(Copy::Send { row, digest: now }),
        }
    }
    out
}

/// The digests already copied, read through the person's own view.
pub const KEPT_QUERY: &str = "SELECT kind, ref, digest FROM my_memory";

/// What a person is given: their own view and nothing on memory_copies. `sign_in` is checked by
/// edition_db::account, the database name by edition_unlock::database_name_ok.
pub fn view_grants(database: &str, sign_in: &str) -> Result<Vec<String>, String> {
    if !database_name_ok(database) {
        return Err("The company's database name cannot be used.".into());
    }
    let who = account(sign_in)?;
    Ok(vec![format!("GRANT SELECT, INSERT, UPDATE ON `{database}`.`my_memory` TO {who}")])
}

/// What the CEO is given to watch everyone: counts and times only, never memory_copies or my_memory.
pub fn activity_grants(database: &str, sign_in: &str) -> Result<Vec<String>, String> {
    if !database_name_ok(database) {
        return Err("The company's database name cannot be used.".into());
    }
    let who = account(sign_in)?;
    Ok(vec![format!("GRANT SELECT ON `{database}`.`memory_activity` TO {who}")])
}

/// The one statement that writes a row: (sign_in, kind, ref, title, body, digest).
///
/// To be PROVEN on the real MySQL 8.4 before it is used: INSERT ... ON DUPLICATE KEY UPDATE through
/// an updatable view WITH CHECK OPTION, run by a person granted only the view. If MySQL refuses it,
/// use fallback_statements.
pub fn upsert_statement() -> &'static str {
    "INSERT INTO my_memory (sign_in, kind, ref, title, body, digest) VALUES (?, ?, ?, ?, ?, ?) \
     ON DUPLICATE KEY UPDATE title = VALUES(title), body = VALUES(body), digest = VALUES(digest)"
}

/// The fallback pair: the UPDATE first (title, body, digest, kind, ref), and when it touched 0 rows
/// the INSERT (sign_in, kind, ref, title, body, digest). my_memory already holds only the person's
/// own rows, so the UPDATE names no sign_in. Only a changed row is sent, so its digest always
/// differs and a found row always counts as touched.
pub fn fallback_statements() -> (&'static str, &'static str) {
    (
        "UPDATE my_memory SET title = ?, body = ?, digest = ? WHERE kind = ? AND ref = ?",
        "INSERT INTO my_memory (sign_in, kind, ref, title, body, digest) VALUES (?, ?, ?, ?, ?, ?)",
    )
}

/// The name part of what USER() returns (name@host), cut at the last @ as my_memory cuts it: a
/// sign-in name may itself be an email.
pub fn user_name(user: &str) -> &str {
    user.rsplit_once('@').map_or(user, |(name, _)| name)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIGRATION: &str = include_str!("../resources/edition-schema/003_memory_copies.sql");

    fn row(kind: &str, reference: &str, title: &str, body: &str) -> Row {
        Row { kind: kind.into(), reference: reference.into(), title: title.into(), body: body.into() }
    }

    #[test]
    fn digest_is_stable_and_sensitive() {
        let a = row("diary", "7", "A day", "We built the gate.");
        assert_eq!(digest(&a), digest(&a.clone()));
        assert_eq!(digest(&a).len(), 64);
        assert!(digest(&a).chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
        for other in [
            row("projects", "7", "A day", "We built the gate."),
            row("diary", "8", "A day", "We built the gate."),
            row("diary", "7", "A day.", "We built the gate."),
            row("diary", "7", "A day", "We built the gate"),
            row("diary", "7", "A da", "yWe built the gate."),
        ] {
            assert_ne!(digest(&a), digest(&other), "{other:?}");
        }
    }

    #[test]
    fn changed_picks_new_and_edited_only() {
        let same = row("diary", "1", "One", "kept as it was");
        let edited = row("diary", "2", "Two", "written again");
        let new = row("reminders", "3", "Three", "never copied");
        let mut kept = HashMap::new();
        kept.insert(("diary".to_string(), "1".to_string()), digest(&same));
        kept.insert(("diary".to_string(), "2".to_string()), digest(&row("diary", "2", "Two", "first words")));
        let out = changed(vec![same, edited.clone(), new.clone()], &kept);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0], Copy::Send { digest: digest(&edited), row: edited });
        assert_eq!(out[1], Copy::Send { digest: digest(&new), row: new });
    }

    #[test]
    fn a_body_over_one_mib_is_skipped_with_a_reason() {
        let big = row("memory_files", "main.md", "Main", &"x".repeat(MOST_BODY + 1));
        let just = row("memory_files", "master.md", "Master", &"x".repeat(MOST_BODY));
        let long_ref = row("projects", &"p".repeat(MOST_REF + 1), "Long", "body");
        let out = changed(vec![big, just.clone(), long_ref], &HashMap::new());
        assert!(matches!(&out[0], Copy::Skip { reference, reason, .. } if reference == "main.md" && reason.contains("1 MiB")));
        assert_eq!(out[1], Copy::Send { digest: digest(&just), row: just });
        assert!(matches!(&out[2], Copy::Skip { .. }));
    }

    #[test]
    fn grants_name_only_the_view() {
        let grants = view_grants("edition", "ali@example.com").unwrap();
        assert_eq!(grants, vec!["GRANT SELECT, INSERT, UPDATE ON `edition`.`my_memory` TO 'ali@example.com'@'%'".to_string()]);
        assert!(grants.iter().all(|g| !g.contains("memory_copies") && !g.contains("memory_activity")));
        assert!(view_grants("edition", "ali' OR '1").is_err());
        assert!(view_grants("edition", "Ali").is_err(), "a name sign_in_name would change is refused");
    }

    #[test]
    fn the_ceo_sees_activity_never_memory() {
        let grants = activity_grants("edition", "ceo").unwrap();
        assert_eq!(grants, vec!["GRANT SELECT ON `edition`.`memory_activity` TO 'ceo'@'%'".to_string()]);
        assert!(grants.iter().all(|g| !g.contains("memory_copies") && !g.contains("my_memory")));
    }

    #[test]
    fn a_bad_database_name_is_refused() {
        for bad in ["", "edi`tion", "x; DROP", "a.b", &"d".repeat(65)] {
            assert!(view_grants(bad, "ali").is_err(), "{bad}");
            assert!(activity_grants(bad, "ali").is_err(), "{bad}");
        }
    }

    #[test]
    fn statements_write_through_the_view_only() {
        assert!(upsert_statement().starts_with("INSERT INTO my_memory (sign_in, kind, ref, title, body, digest)"));
        assert_eq!(upsert_statement().matches('?').count(), 6);
        let (update, insert) = fallback_statements();
        assert!(update.starts_with("UPDATE my_memory ") && update.matches('?').count() == 5);
        assert!(insert.starts_with("INSERT INTO my_memory ") && insert.matches('?').count() == 6);
        for s in [upsert_statement(), update, insert, KEPT_QUERY] {
            assert!(!s.contains("memory_copies"), "{s}");
        }
    }

    #[test]
    fn the_name_is_cut_at_the_last_at() {
        assert_eq!(user_name("ali@10.0.0.4"), "ali");
        assert_eq!(user_name("ali@example.com@10.0.0.4"), "ali@example.com");
        assert_eq!(user_name("ali"), "ali");
    }

    #[test]
    fn kinds_come_from_real_local_tables() {
        let schema = [
            include_str!("../resources/schema/001_core.sql"),
            include_str!("../resources/schema/003_memory_skills.sql"),
            include_str!("../resources/schema/005_memory_title.sql"),
        ]
        .join("\n");
        for k in KINDS {
            assert!(schema.contains(&format!("CREATE TABLE {} (", k.table)), "{}", k.table);
            assert!(k.kind.len() <= 32, "memory_copies.kind is VARCHAR(32)");
        }
        let names: Vec<&str> = KINDS.iter().map(|k| k.kind).collect();
        assert_eq!(names, ["diary", "projects", "memory_files", "session_memory", "reminders"]);
    }

    #[test]
    fn the_migration_has_its_shape() {
        assert!(!MIGRATION.trim_start().starts_with("--"), "a migration never opens with a comment");
        let comments: Vec<&str> = MIGRATION.lines().filter(|l| l.trim_start().starts_with("--")).collect();
        assert!(!comments.is_empty() && comments.iter().all(|l| !l.contains(';')), "no ; inside a comment");
        let statements = crate::memdb::statements(MIGRATION);
        assert_eq!(statements.len(), 3);
        assert!(statements[0].starts_with("CREATE TABLE IF NOT EXISTS memory_copies "));
        assert!(statements[0].contains("PRIMARY KEY (sign_in, kind, ref)"));
        assert!(statements[0].contains("utf8mb4_bin"), "sign_in compares byte for byte");
        let mine = &statements[1];
        assert!(mine.starts_with("CREATE OR REPLACE SQL SECURITY DEFINER VIEW my_memory AS"));
        assert!(mine.contains("WHERE sign_in = ") && mine.contains("USER()") && !mine.contains("CURRENT_USER"));
        assert!(mine.contains("REVERSE(USER())"), "the name is cut at the last @");
        assert!(mine.ends_with("WITH CHECK OPTION"));
        let activity = &statements[2];
        assert!(activity.starts_with("CREATE OR REPLACE SQL SECURITY DEFINER VIEW memory_activity AS"));
        assert!(activity.contains("GROUP BY sign_in"));
        for never in ["title", "body", "ref"] {
            assert!(!activity.contains(never), "memory_activity never shows {never}");
        }
    }
}
