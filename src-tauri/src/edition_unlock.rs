//! The unlock of an edition with its own database: once, on the founder's PC (his word, Dec 11 2026:
//! "mine only superadmin for first unblocked", "the superadmin acc will use their ceo name then after i
//! unlocked then i gave to them"). The founder signs in with Google (the Portfolio says founder), types
//! the database's admin login once - used for this run and never kept - and Castle:
//!
//! ```text
//!  1. makes the edition's database and its tables (resources/edition-schema, in order, each once)
//!  2. makes the CEO's own database account, in the CEO's name, with a long random secret
//!  3. lets that account make the company's people and give them what their features need
//!  4. writes unlocked_at / unlocked_by and shows the CEO key once (name#secret) to hand over
//! ```
//!
//! Recover is the same door later: the CEO's account gets a new secret, so the old key stops working.
//! Proven on DigitalOcean's managed MySQL 8.4 (Dec 11 2026): doadmin holds CREATE USER WITH GRANT
//! OPTION and passes it on. Every name and secret in a statement is checked first (edition_db.rs
//! `account`, `identified_by`); MySQL takes no placeholder where a user or password is named.

use mysql::prelude::Queryable;
use mysql::{Conn, OptsBuilder, SslOpts};
use serde::Serialize;
use std::path::Path;
use std::time::Duration;

use crate::edition::DbDoor;
use crate::edition_db::{account, ceo_key, identified_by, sign_in_name};

/// The edition's own migrations, in order.
pub const MIGRATIONS: [(&str, &str); 1] = [("001_people", include_str!("../resources/edition-schema/001_people.sql"))];

/// How long the CEO's secret is (letters, digits, - and _).
const SECRET_LEN: usize = 40;

// ---------- pure ----------

/// Whether this Google account is the founder's (the Portfolio's ruler block says `founder`).
pub fn founder_allowed(status: &crate::signin::MemberStatus) -> Result<(), String> {
    if !status.signed_in || status.expired {
        return Err("Sign in with Google first.".into());
    }
    if status.ruler.how.as_deref() != Some("founder") {
        return Err("Only Castle's founder can unlock a company's database.".into());
    }
    Ok(())
}

/// A database name the build accepted (scripts/edition-tools.mjs checkDoor): letters, digits and _.
pub fn database_name_ok(name: &str) -> bool {
    (1..=64).contains(&name.len()) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The CEO as the founder types them at the unlock.
#[derive(Debug, Clone, PartialEq)]
pub struct Ceo {
    pub sign_in: String,
    pub email: String,
    pub full_name: String,
}

pub fn ceo_of(email: &str, full_name: &str, short_name: &str) -> Result<Ceo, String> {
    let email = email.trim().to_lowercase();
    if !(email.contains('@') && email.contains('.')) || email.len() > 254 {
        return Err("Type the CEO's email.".into());
    }
    let full_name = full_name.trim().to_string();
    if full_name.is_empty() || full_name.chars().count() > 120 {
        return Err("Type the CEO's full name.".into());
    }
    // the email is the sign-in name when it fits MySQL's 32 characters, else the short one given
    let sign_in = if short_name.trim().is_empty() { sign_in_name(&email)? } else { sign_in_name(short_name)? };
    Ok(Ceo { sign_in, email, full_name })
}

/// A secret of SECRET_LEN from 0..64 indices over A-Z a-z 0-9 - _, from the given random bytes. Pure.
pub fn secret_from(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    bytes.iter().take(SECRET_LEN).map(|b| ALPHABET[(*b & 63) as usize] as char).collect()
}

fn new_secret() -> Result<String, String> {
    let mut bytes = [0u8; SECRET_LEN];
    getrandom::fill(&mut bytes).map_err(|_| "The computer could not make a secret.".to_string())?;
    Ok(secret_from(&bytes))
}

/// The statements that make (or, on Recover, re-key) the CEO's account. Pure, tested.
pub fn ceo_statements(database: &str, ceo: &Ceo, secret: &str, recover: bool) -> Result<Vec<String>, String> {
    if !database_name_ok(database) {
        return Err("The company's database name cannot be used.".into());
    }
    let who = account(&ceo.sign_in)?;
    let key = identified_by(secret)?;
    if recover {
        return Ok(vec![format!("ALTER USER {who} {key}"), format!("ALTER USER {who} ACCOUNT UNLOCK")]);
    }
    Ok(vec![
        format!("CREATE USER IF NOT EXISTS {who} {key}"),
        format!("ALTER USER {who} {key}"),
        format!("GRANT ALL PRIVILEGES ON `{database}`.* TO {who} WITH GRANT OPTION"),
        format!("GRANT CREATE USER ON *.* TO {who}"),
    ])
}

// ---------- the run ----------

fn admin_connect(door: &DbDoor, settings_folder: &Path, user: &str, password: &str) -> Result<Conn, String> {
    let mut ssl = SslOpts::default();
    if let Some(ca) = door.ca {
        let file = settings_folder.join("edition-db-ca.pem");
        crate::oneshot::write_if_changed(&file, ca);
        ssl = ssl.with_root_cert_path(Some(file));
    }
    let opts = OptsBuilder::new()
        .ip_or_hostname(Some(door.host.to_string()))
        .tcp_port(door.port())
        .user(Some(user.to_string()))
        .pass(Some(password.to_string()))
        .ssl_opts(Some(ssl))
        .tcp_connect_timeout(Some(Duration::from_secs(10)))
        .read_timeout(Some(Duration::from_secs(60)))
        .write_timeout(Some(Duration::from_secs(60)));
    Conn::new(opts).map_err(|e| match &e {
        mysql::Error::MySqlError(m) if m.code == 1045 => "The database's admin login is not right.".to_string(),
        _ => crate::edition_db::words_for(None, &e.to_string()),
    })
}

/// Applies the edition's migrations not yet applied; the names it applied.
fn migrate(conn: &mut Conn) -> Result<Vec<String>, String> {
    conn.query_drop("CREATE TABLE IF NOT EXISTS schema_migrations (name VARCHAR(64) NOT NULL PRIMARY KEY, applied_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4")
        .map_err(|_| "The company's database could not be prepared.".to_string())?;
    let done: Vec<String> = conn.query("SELECT name FROM schema_migrations").map_err(|_| "The company's database could not be read.".to_string())?;
    let mut applied = Vec::new();
    for (name, sql) in MIGRATIONS {
        if done.iter().any(|d| d == name) {
            continue;
        }
        for statement in crate::memdb::statements(sql) {
            conn.query_drop(statement).map_err(|_| format!("The company's database update {name} did not finish."))?;
        }
        conn.exec_drop("INSERT INTO schema_migrations (name) VALUES (?)", (name,)).map_err(|_| "The update could not be recorded.".to_string())?;
        applied.push(name.to_string());
    }
    Ok(applied)
}

/// What the founder sees after the unlock: the CEO key, shown once.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Unlocked {
    pub ceo_key: String,
    pub ceo_sign_in: String,
    pub applied: Vec<String>,
}

pub struct UnlockAsk<'a> {
    pub admin_user: &'a str,
    pub admin_password: &'a str,
    pub ceo_email: &'a str,
    pub ceo_name: &'a str,
    pub ceo_short_name: &'a str,
    pub recover: bool,
}

pub fn unlock_with(settings_folder: &Path, ask: UnlockAsk) -> Result<Unlocked, String> {
    let door = crate::edition::current().db.as_ref().ok_or("This Castle has no company database.")?;
    let status = crate::signin::member_status_now();
    founder_allowed(&status)?;
    if !database_name_ok(door.name) {
        return Err("The company's database name cannot be used.".into());
    }
    let mut conn = admin_connect(door, settings_folder, ask.admin_user.trim(), ask.admin_password)?;
    conn.query_drop(format!("CREATE DATABASE IF NOT EXISTS `{}` DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci", door.name))
        .map_err(|_| "The company's database could not be made.".to_string())?;
    conn.query_drop(format!("USE `{}`", door.name)).map_err(|_| "The company's database could not be opened.".to_string())?;
    let applied = migrate(&mut conn)?;
    let ceo = if ask.recover {
        // Recover: the CEO already on the list
        let row: Option<(String, String, String)> = conn
            .query_first("SELECT sign_in, email, full_name FROM members WHERE role = 'ceo' AND active = 1 ORDER BY created_at LIMIT 1")
            .map_err(|_| "The company's people could not be read.".to_string())?;
        let (sign_in, email, full_name) = row.ok_or("There is no CEO to recover yet: unlock first.")?;
        Ceo { sign_in, email, full_name }
    } else {
        ceo_of(ask.ceo_email, ask.ceo_name, ask.ceo_short_name)?
    };
    let secret = new_secret()?;
    for statement in ceo_statements(door.name, &ceo, &secret, ask.recover)? {
        conn.query_drop(statement).map_err(|e| crate::edition_db::words_for(match &e { mysql::Error::MySqlError(m) => Some(m.code), _ => None }, &e.to_string()))?;
    }
    if !ask.recover {
        conn.exec_drop(
            "INSERT INTO members (sign_in, email, full_name, role, must_change, active) VALUES (?, ?, ?, 'ceo', 0, 1) \
             ON DUPLICATE KEY UPDATE email = VALUES(email), full_name = VALUES(full_name), role = 'ceo', must_change = 0, active = 1",
            (&ceo.sign_in, &ceo.email, &ceo.full_name),
        )
        .map_err(|_| "The CEO could not be written to the company's list.".to_string())?;
    }
    let by = status.name.clone().unwrap_or_else(|| "the founder".into());
    let what = if ask.recover { "recovered" } else { "unlocked" };
    conn.exec_drop("INSERT INTO edition_settings (name, value) VALUES (?, NOW()) ON DUPLICATE KEY UPDATE value = NOW()", (format!("{what}_at"),))
        .and_then(|_| conn.exec_drop("INSERT INTO edition_settings (name, value) VALUES (?, ?) ON DUPLICATE KEY UPDATE value = VALUES(value)", (format!("{what}_by"), &by)))
        .map_err(|_| "The unlock could not be recorded.".to_string())?;
    Ok(Unlocked { ceo_key: ceo_key(&ceo.sign_in, &secret), ceo_sign_in: ceo.sign_in, applied })
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn edition_unlock(
    admin_user: String,
    admin_password: String,
    ceo_email: String,
    ceo_name: String,
    ceo_short_name: String,
    recover: bool,
    store: tauri::State<'_, crate::settings::SettingsStore>,
) -> Result<Unlocked, String> {
    let folder = store.folder();
    tauri::async_runtime::spawn_blocking(move || {
        unlock_with(
            &folder,
            UnlockAsk { admin_user: &admin_user, admin_password: &admin_password, ceo_email: &ceo_email, ceo_name: &ceo_name, ceo_short_name: &ceo_short_name, recover },
        )
    })
    .await
    .map_err(|_| "The unlock stopped halfway. Try again.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signin::{MemberStatus, Ruler};

    #[test]
    fn only_the_founder_unlocks() {
        let founder = MemberStatus { signed_in: true, ruler: Ruler { is: true, how: Some("founder".into()), ..Ruler::default() }, ..MemberStatus::default() };
        assert!(founder_allowed(&founder).is_ok());
        assert!(founder_allowed(&MemberStatus::default()).unwrap_err().contains("Sign in"));
        let ruler = MemberStatus { ruler: Ruler { is: true, how: Some("score".into()), ..Ruler::default() }, ..founder.clone() };
        assert!(founder_allowed(&ruler).unwrap_err().contains("founder"));
        assert!(founder_allowed(&MemberStatus { expired: true, ..founder }).is_err());
    }

    #[test]
    fn the_ceo_signs_in_by_email_or_the_short_name_given() {
        let ceo = ceo_of(" Aina@Example.com ", " Aina Karim ", "").unwrap();
        assert_eq!(ceo, Ceo { sign_in: "aina@example.com".into(), email: "aina@example.com".into(), full_name: "Aina Karim".into() });
        assert_eq!(ceo_of("a-very-long-name-for-a-ceo@some-company.example", "A", "aina.ceo").unwrap().sign_in, "aina.ceo");
        assert!(ceo_of("a-very-long-name-for-a-ceo@some-company.example", "A", "").is_err(), "too long without a short name");
        assert!(ceo_of("not-an-email", "A", "").is_err());
        assert!(ceo_of("a@b.co", " ", "").is_err());
    }

    #[test]
    fn a_secret_is_long_and_only_safe_characters() {
        let s = secret_from(&[0, 1, 62, 63, 64, 255, 128, 200].repeat(5));
        assert_eq!(s.len(), SECRET_LEN);
        assert!(s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
        assert!(identified_by(&s).is_ok());
        assert!(crate::edition_db::parse_ceo_key(&ceo_key("aina@example.com", &s)).is_ok(), "a made key reads back");
    }

    #[test]
    fn the_ceos_account_gets_the_edition_and_the_right_to_make_people() {
        let ceo = Ceo { sign_in: "aina@example.com".into(), email: "aina@example.com".into(), full_name: "Aina".into() };
        let made = ceo_statements("edition", &ceo, "S3cretS3cretS3cretS3cret", false).unwrap();
        assert_eq!(made[0], "CREATE USER IF NOT EXISTS 'aina@example.com'@'%' IDENTIFIED BY 'S3cretS3cretS3cretS3cret'");
        assert!(made.contains(&"GRANT ALL PRIVILEGES ON `edition`.* TO 'aina@example.com'@'%' WITH GRANT OPTION".to_string()));
        assert!(made.contains(&"GRANT CREATE USER ON *.* TO 'aina@example.com'@'%'".to_string()));
        let again = ceo_statements("edition", &ceo, "N3wN3wN3wN3wN3wN3wN3wN3w", true).unwrap();
        assert_eq!(again, vec!["ALTER USER 'aina@example.com'@'%' IDENTIFIED BY 'N3wN3wN3wN3wN3wN3wN3wN3w'".to_string(), "ALTER USER 'aina@example.com'@'%' ACCOUNT UNLOCK".to_string()]);
        assert!(ceo_statements("edi`tion", &ceo, "S3cretS3cretS3cretS3cret", false).is_err());
        assert!(ceo_statements("edition", &ceo, "x' OR '1", false).is_err());
    }

    #[test]
    fn the_first_migration_makes_people_features_and_the_ceos_defaults() {
        let statements = crate::memdb::statements(MIGRATIONS[0].1);
        assert!(statements[0].starts_with("CREATE TABLE IF NOT EXISTS members"), "statements first, the comment after");
        for table in ["members", "features", "role_features", "member_features", "edition_settings"] {
            assert!(statements.iter().any(|s| s.starts_with(&format!("CREATE TABLE IF NOT EXISTS {table} "))), "{table}");
        }
        let defaults = statements.iter().find(|s| s.starts_with("INSERT IGNORE INTO role_features")).unwrap();
        assert!(defaults.contains("('ceo', 'people', 1)") && defaults.contains("('bizdev', 'people', 0)") && defaults.contains("('staff', 'people', 0)"), "People is the CEO's alone");
    }
}
