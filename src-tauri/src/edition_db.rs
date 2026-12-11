//! An edition with its own database (docs/editions.md, "An edition with its own database"): its
//! people sign in there with their own account, and the database itself decides what each may read
//! or change (the grants their role and the CEO's feature flags give them). This file is the door:
//! connecting over TLS, signing in, the first password changed before anything opens, and the login
//! kept in the keyring. The CEO's door (Google, then the CEO key) arrives through the same sign-in.
//!
//! ```text
//!  edition.rs DbDoor (host, port, name, ca)   built in; never a user or password
//!        |
//!  sign_in(email, password) --TLS--> MySQL checks the password itself
//!        |  members row: role, must_change, active
//!        v
//!  must_change? -> change_password (ALTER USER CURRENT_USER(), always allowed)
//!  the login -> keyring "edition-login"; sign out forgets it
//! ```
//!
//! Proven on DigitalOcean's managed MySQL 8.4 (Dec 11 2026, 20/20): per-person users, per-table
//! grants, ACCOUNT LOCK. PASSWORD EXPIRE is not used: an expired account refuses the client's own
//! first statement, so `members.must_change` asks for the new password instead.

use mysql::prelude::Queryable;
use mysql::{Conn, OptsBuilder, SslOpts};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::edition::DbDoor;

/// MySQL's own longest user name.
pub const MOST_NAME: usize = 32;
/// Wrong passwords in a row before the app waits.
pub const MOST_TRIES: u32 = 5;
/// How long it waits then.
pub const WAIT: Duration = Duration::from_secs(60);
/// The shortest password a person may choose.
pub const LEAST_PASSWORD: usize = 10;

/// The three roles, each with its own dashboard.
pub const ROLES: [&str; 3] = ["ceo", "bizdev", "staff"];

// ---------- pure ----------

/// The sign-in name for what a person types: their email (lower-case) when it fits MySQL's 32
/// characters, or the short name the CEO gave them. Only letters, digits and `. _ @ + -`.
pub fn sign_in_name(typed: &str) -> Result<String, String> {
    let name = typed.trim().to_lowercase();
    if name.is_empty() {
        return Err("Type your email.".into());
    }
    if name.chars().count() > MOST_NAME {
        return Err("That email is longer than a sign-in name may be: use the short sign-in name your CEO gave you.".into());
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || "._@+-".contains(c)) {
        return Err("A sign-in name holds only letters, digits and . _ @ + -".into());
    }
    Ok(name)
}

/// Characters a password may not hold: it is written into `IDENTIFIED BY '...'` as a literal (MySQL
/// takes no placeholder there), so a quote or a backslash could never change the statement.
pub const NOT_IN_PASSWORD: [char; 4] = ['\'', '"', '`', '\\'];

/// A password a person chooses: long enough, with a letter and a digit, never their sign-in name,
/// printable, and none of NOT_IN_PASSWORD.
pub fn password_ok(name: &str, password: &str) -> Result<(), String> {
    if password.chars().count() < LEAST_PASSWORD {
        return Err(format!("A password needs at least {LEAST_PASSWORD} characters."));
    }
    if password.chars().any(|c| NOT_IN_PASSWORD.contains(&c) || c.is_control()) {
        return Err("A password may not hold ' \" ` or \\.".into());
    }
    if !password.chars().any(|c| c.is_alphabetic()) || !password.chars().any(|c| c.is_ascii_digit()) {
        return Err("A password needs a letter and a digit.".into());
    }
    if password.to_lowercase().contains(&name.to_lowercase()) {
        return Err("A password may not hold your sign-in name.".into());
    }
    Ok(())
}

/// What the database's refusal means, in a sentence (MySQL's error codes).
pub fn words_for(code: Option<u16>, text: &str) -> String {
    match code {
        Some(1045) => "The email or password is not right.".into(),
        Some(3118) => "Your account is switched off. Ask your CEO.".into(),
        Some(1049) => "The company's database is not there yet. Ask your CEO.".into(),
        Some(1142) | Some(1044) | Some(1227) => "Your account may not do that. Ask your CEO.".into(),
        Some(1146) => "The company's database is not set up yet: it is made at the unlock.".into(),
        _ if text.contains("timed out") || text.contains("10060") || text.contains("refused") || text.contains("resolve") => {
            "The company's database could not be reached. Check the internet, or ask your CEO whether this place may reach it.".into()
        }
        _ if text.to_lowercase().contains("certificate") || text.contains("tls") || text.contains("TLS") => {
            "The company's database did not prove who it is, so Castle did not send your password.".into()
        }
        _ => "The company's database could not be reached.".into(),
    }
}

/// `IDENTIFIED BY '<password>'` for a password password_ok accepted or Castle made: never anything else.
pub fn identified_by(password: &str) -> Result<String, String> {
    if password.is_empty() || password.chars().any(|c| NOT_IN_PASSWORD.contains(&c) || c.is_control()) {
        return Err("That password cannot be set.".into());
    }
    Ok(format!("IDENTIFIED BY '{password}'"))
}

/// `'<name>'@'%'` for a sign-in name sign_in_name accepted: never anything else.
pub fn account(name: &str) -> Result<String, String> {
    let checked = sign_in_name(name)?;
    if checked != name {
        return Err("That sign-in name cannot be used.".into());
    }
    Ok(format!("'{name}'@'%'"))
}

/// The MySQL error code inside a mysql crate error, when there is one.
fn code_of(e: &mysql::Error) -> Option<u16> {
    match e {
        mysql::Error::MySqlError(m) => Some(m.code),
        _ => None,
    }
}

fn sentence(e: mysql::Error) -> String {
    words_for(code_of(&e), &e.to_string())
}

/// A person's row in `members`, as sign-in reads it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Member {
    pub sign_in: String,
    pub full_name: String,
    pub role: String,
    pub must_change: bool,
    pub active: bool,
}

/// The role as the dashboards know it: one of ROLES, else the least (staff).
pub fn role_of(raw: &str) -> &'static str {
    ROLES.iter().find(|r| r.eq_ignore_ascii_case(raw.trim())).copied().unwrap_or("staff")
}

/// Wrong tries in a row, and when the wait began. Pure: the caller keeps it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Tries {
    pub wrong: u32,
    pub since: Option<Instant>,
}

impl Tries {
    /// How long is left to wait before another try, if any.
    pub fn wait_left(&self, now: Instant) -> Option<Duration> {
        let since = self.since?;
        let gone = now.saturating_duration_since(since);
        (self.wrong >= MOST_TRIES && gone < WAIT).then(|| WAIT - gone)
    }

    /// After a try: a wrong password counts, anything else starts again.
    pub fn after(self, wrong_password: bool, now: Instant) -> Tries {
        if !wrong_password {
            return Tries::default();
        }
        let wrong = if self.wait_left(now).is_none() && self.wrong >= MOST_TRIES { 1 } else { self.wrong + 1 };
        Tries { wrong, since: if wrong >= MOST_TRIES { Some(now) } else { self.since } }
    }
}

/// The login kept in the keyring.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Login {
    pub user: String,
    pub password: String,
}

/// The feature the Portfolio lists on the CEO's own Google account for this edition.
pub const CEO_FEATURE: &str = "ceo";
/// What the CEO door answers when this PC holds no CEO key yet: the page asks for it once.
pub const CEO_KEY_NEEDED: &str = "CEO_KEY_NEEDED";
/// The shortest secret part of a CEO key.
const LEAST_CEO_SECRET: usize = 24;

/// The CEO key shown once at the unlock: `<sign-in name>#<secret>`, the CEO's database login in one line.
pub fn ceo_key(user: &str, secret: &str) -> String {
    format!("{user}#{secret}")
}

/// A typed or kept CEO key, read back into a login.
pub fn parse_ceo_key(key: &str) -> Result<Login, String> {
    let (user, secret) = key.trim().split_once('#').ok_or("That is not a CEO key. It looks like name#secret.")?;
    let user = sign_in_name(user).map_err(|_| "That is not a CEO key. It looks like name#secret.".to_string())?;
    if secret.chars().count() < LEAST_CEO_SECRET || secret.chars().any(char::is_whitespace) {
        return Err("That CEO key is not whole. Copy it again.".into());
    }
    Ok(Login { user, password: secret.to_string() })
}

/// Whether this Google account is this edition's CEO: signed in, this edition's, holding `ceo`.
pub fn ceo_allowed(status: &crate::signin::MemberStatus, slug: &str) -> Result<(), String> {
    if !status.signed_in || status.expired {
        return Err("Sign in with Google first.".into());
    }
    if status.edition.as_deref() != Some(slug) {
        return Err("This Google account is not part of this company's Castle.".into());
    }
    if !status.features.as_ref().is_some_and(|f| f.iter().any(|x| x == CEO_FEATURE)) {
        return Err("This Google account is not this company's CEO. Sign in below with your email instead.".into());
    }
    Ok(())
}

/// What a re-check of the kept login means for the gate. Pure.
#[derive(Debug, PartialEq)]
pub enum Recheck {
    /// still good: the rooms stay open (the check time moves on)
    Open,
    /// no login, a new password elsewhere, switched off, gone from the list: the gate shuts
    Shut,
    /// the database could not be reached: the last answer holds for its grace
    Hold,
}

pub fn recheck_of(read: &Result<Option<SignedIn>, String>) -> Recheck {
    match read {
        Ok(Some(s)) if s.member.active && !s.member.must_change => Recheck::Open,
        Ok(_) => Recheck::Shut,
        Err(words) if *words == words_for(Some(1045), "") || *words == words_for(Some(3118), "") || words.contains("not on the company's list") => Recheck::Shut,
        Err(_) => Recheck::Hold,
    }
}

/// Every core room: the person gets the whole Castle, and the COMPANY room shows their role's dashboard.
fn open_rooms() {
    crate::entitlement::remember(Some(crate::edition::current().slug.to_string()), crate::entitlement::database_rooms(), false);
}

// ---------- the connection ----------

/// Where the edition's CA is written for the TLS check (the mysql crate reads it from a file).
fn ca_file(folder: &Path, ca: &str) -> Result<PathBuf, String> {
    let file = folder.join("edition-db-ca.pem");
    crate::oneshot::write_if_changed(&file, ca);
    if file.is_file() {
        Ok(file)
    } else {
        Err("The company database's certificate could not be kept.".into())
    }
}

/// One connection as one person, over TLS, to the edition's own database.
pub fn connect(door: &DbDoor, settings_folder: &Path, user: &str, password: &str) -> Result<Conn, String> {
    let mut ssl = SslOpts::default();
    if let Some(ca) = door.ca {
        ssl = ssl.with_root_cert_path(Some(ca_file(settings_folder, ca)?));
    }
    let opts = OptsBuilder::new()
        .ip_or_hostname(Some(door.host.to_string()))
        .tcp_port(door.port())
        .user(Some(user.to_string()))
        .pass(Some(password.to_string()))
        .db_name(Some(door.name.to_string()))
        .ssl_opts(Some(ssl))
        .tcp_connect_timeout(Some(Duration::from_secs(10)))
        .read_timeout(Some(Duration::from_secs(30)))
        .write_timeout(Some(Duration::from_secs(30)));
    Conn::new(opts).map_err(sentence)
}

/// The signed-in person's own row.
fn member_of(conn: &mut Conn, user: &str) -> Result<Member, String> {
    let row: Option<(String, String, String, u8, u8)> = conn
        .exec_first("SELECT sign_in, full_name, role, must_change, active FROM members WHERE sign_in = ?", (user,))
        .map_err(sentence)?;
    let (sign_in, full_name, role, must_change, active) = row.ok_or("Your account is not on the company's list. Ask your CEO.")?;
    Ok(Member { sign_in, full_name, role: role_of(&role).to_string(), must_change: must_change != 0, active: active != 0 })
}

// ---------- the commands ----------

/// What the page hears after a sign-in.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SignedIn {
    pub member: Member,
}

static TRIES: Mutex<Tries> = Mutex::new(Tries { wrong: 0, since: None });

fn door() -> Result<&'static DbDoor, String> {
    crate::edition::current().db.as_ref().ok_or_else(|| "This Castle has no company database.".to_string())
}

/// Signs in with an email (or short name) and password: the database checks them, the person's
/// row says their role, and the login is kept for the next start.
pub fn sign_in_with(settings_folder: &Path, typed: &str, password: &str) -> Result<SignedIn, String> {
    let door = door()?;
    if let Some(left) = TRIES.lock().unwrap().wait_left(Instant::now()) {
        return Err(format!("Too many wrong passwords. Try again in {} seconds.", left.as_secs().max(1)));
    }
    let user = sign_in_name(typed)?;
    let tried = connect(door, settings_folder, &user, password);
    let wrong = matches!(&tried, Err(words) if words == &words_for(Some(1045), ""));
    {
        let mut tries = TRIES.lock().unwrap();
        *tries = tries.after(wrong, Instant::now());
    }
    let mut conn = tried?;
    let member = member_of(&mut conn, &user)?;
    if !member.active {
        return Err(words_for(Some(3118), ""));
    }
    let login = serde_json::to_string(&Login { user, password: password.to_string() }).map_err(|_| "The sign-in could not be kept.".to_string())?;
    crate::key::edition_login_save(&login)?;
    // a first password is changed before anything opens
    if !member.must_change {
        open_rooms();
    }
    Ok(SignedIn { member })
}

/// The CEO's door: their Google account (the Portfolio says it is this edition's CEO), then the CEO
/// key - typed once on a new PC, kept by Windows after. Answers CEO_KEY_NEEDED when none is held.
pub fn ceo_sign_in_with(settings_folder: &Path, typed_key: Option<&str>) -> Result<SignedIn, String> {
    let door = door()?;
    ceo_allowed(&crate::signin::member_status_now(), crate::edition::current().slug)?;
    let typed = typed_key.map(str::trim).filter(|k| !k.is_empty());
    let key = match typed {
        Some(k) => k.to_string(),
        None => crate::key::edition_ceo_key_load().ok_or(CEO_KEY_NEEDED)?,
    };
    let login = parse_ceo_key(&key)?;
    let mut conn = match connect(door, settings_folder, &login.user, &login.password) {
        Ok(conn) => conn,
        // a kept key the database refuses was replaced by a Recover: forget it and ask for the new one
        Err(words) if typed.is_none() && words == words_for(Some(1045), "") => {
            crate::key::edition_ceo_key_forget()?;
            return Err(CEO_KEY_NEEDED.into());
        }
        Err(words) => return Err(words),
    };
    let member = member_of(&mut conn, &login.user)?;
    if member.role != "ceo" || !member.active {
        return Err("That key is not the CEO's.".into());
    }
    crate::key::edition_ceo_key_save(&key)?;
    let kept = serde_json::to_string(&login).map_err(|_| "The sign-in could not be kept.".to_string())?;
    crate::key::edition_login_save(&kept)?;
    open_rooms();
    Ok(SignedIn { member })
}

/// The kept login checked again (the gate's half-hourly read): still good keeps the rooms open, a
/// refused login shuts them, an unreachable database leaves the last answer to its grace.
pub fn recheck(settings_folder: &Path) {
    match recheck_of(&signed_in(settings_folder)) {
        Recheck::Open => open_rooms(),
        Recheck::Shut => crate::entitlement::forget(),
        Recheck::Hold => {}
    }
}

/// The kept login, signed in again (a start of Castle, the gate's re-check).
pub fn signed_in(settings_folder: &Path) -> Result<Option<SignedIn>, String> {
    let Some(kept) = crate::key::edition_login_load() else { return Ok(None) };
    let Ok(login) = serde_json::from_str::<Login>(&kept) else { return Ok(None) };
    let mut conn = connect(door()?, settings_folder, &login.user, &login.password)?;
    Ok(Some(SignedIn { member: member_of(&mut conn, &login.user)? }))
}

/// The person's own new password: checked, set by `ALTER USER CURRENT_USER()` (every account may),
/// `must_change` cleared, and the kept login updated.
pub fn change_password_with(settings_folder: &Path, new_password: &str) -> Result<SignedIn, String> {
    let kept = crate::key::edition_login_load().ok_or("Sign in first.")?;
    let login: Login = serde_json::from_str(&kept).map_err(|_| "Sign in first.".to_string())?;
    password_ok(&login.user, new_password)?;
    let mut conn = connect(door()?, settings_folder, &login.user, &login.password)?;
    // the text protocol: MySQL takes no placeholder in IDENTIFIED BY
    conn.query_drop(format!("ALTER USER CURRENT_USER() {}", identified_by(new_password)?)).map_err(sentence)?;
    conn.exec_drop("UPDATE members SET must_change = 0 WHERE sign_in = ?", (&login.user,)).map_err(sentence)?;
    let next = serde_json::to_string(&Login { user: login.user.clone(), password: new_password.to_string() }).map_err(|_| "The new password could not be kept.".to_string())?;
    crate::key::edition_login_save(&next)?;
    let member = member_of(&mut conn, &login.user)?;
    if member.active && !member.must_change {
        open_rooms();
    }
    Ok(SignedIn { member })
}

#[tauri::command]
pub async fn edition_db_sign_in(email: String, password: String, store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<SignedIn, String> {
    let folder = store.folder();
    tauri::async_runtime::spawn_blocking(move || sign_in_with(&folder, &email, &password))
        .await
        .map_err(|_| "The sign-in stopped halfway. Try again.".to_string())?
}

#[tauri::command]
pub async fn edition_db_status(store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<Option<SignedIn>, String> {
    let folder = store.folder();
    tauri::async_runtime::spawn_blocking(move || signed_in(&folder))
        .await
        .map_err(|_| "The sign-in could not be read. Try again.".to_string())?
}

#[tauri::command]
pub async fn edition_db_change_password(password: String, store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<SignedIn, String> {
    let folder = store.folder();
    tauri::async_runtime::spawn_blocking(move || change_password_with(&folder, &password))
        .await
        .map_err(|_| "The password could not be changed. Try again.".to_string())?
}

#[tauri::command]
pub async fn edition_db_ceo_sign_in(key: Option<String>, store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<SignedIn, String> {
    let folder = store.folder();
    tauri::async_runtime::spawn_blocking(move || ceo_sign_in_with(&folder, key.as_deref()))
        .await
        .map_err(|_| "The sign-in stopped halfway. Try again.".to_string())?
}

/// Signs out of the company's database: the login is forgotten and the rooms shut. The CEO key stays
/// on this PC, so the CEO's next Google sign-in opens again without typing it.
#[tauri::command]
pub fn edition_db_sign_out() -> Result<(), String> {
    crate::key::edition_login_forget()?;
    crate::entitlement::forget();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sign_in_name_is_the_email_when_it_fits_and_never_anything_else() {
        assert_eq!(sign_in_name("  Aina@Example.com ").unwrap(), "aina@example.com");
        assert_eq!(sign_in_name("aina.k").unwrap(), "aina.k");
        assert!(sign_in_name("").is_err());
        assert!(sign_in_name("a-very-long-name-for-a-person@some-company.example").unwrap_err().contains("short sign-in name"));
        assert!(sign_in_name("aina'@x.com").is_err(), "a quote never reaches a statement");
        assert!(sign_in_name("ai na@x.com").is_err());
    }

    #[test]
    fn a_chosen_password_is_long_mixed_and_never_the_name() {
        assert!(password_ok("aina", "short1").is_err());
        assert!(password_ok("aina", "onlyletterslong").is_err());
        assert!(password_ok("aina", "1234567890123").is_err());
        assert!(password_ok("aina", "Aina2026-garden").unwrap_err().contains("sign-in name"));
        assert!(password_ok("aina", "blue-river-42x").is_ok());
        assert!(password_ok("aina", "blue'river-42x").unwrap_err().contains("may not hold"));
        assert!(password_ok("aina", "blue\\river-42x").is_err());
    }

    #[test]
    fn a_statement_only_ever_holds_a_checked_name_and_password() {
        assert_eq!(identified_by("blue-river-42x").unwrap(), "IDENTIFIED BY 'blue-river-42x'");
        assert!(identified_by("x' OR '1").is_err());
        assert!(identified_by("").is_err());
        assert_eq!(account("aina@example.com").unwrap(), "'aina@example.com'@'%'");
        assert!(account("Aina@example.com").is_err(), "only the name as sign-in made it");
        assert!(account("a'b").is_err());
    }

    #[test]
    fn each_refusal_is_a_sentence_a_person_understands() {
        assert_eq!(words_for(Some(1045), ""), "The email or password is not right.");
        assert!(words_for(Some(3118), "").contains("switched off"));
        assert!(words_for(Some(1142), "").contains("may not do that"));
        assert!(words_for(None, "connection timed out").contains("could not be reached"));
        assert!(words_for(None, "invalid peer certificate").contains("did not prove who it is"));
    }

    #[test]
    fn a_role_is_one_of_three_and_an_unknown_one_is_the_least() {
        assert_eq!(role_of("CEO"), "ceo");
        assert_eq!(role_of(" bizdev "), "bizdev");
        assert_eq!(role_of("owner"), "staff");
    }

    #[test]
    fn five_wrong_passwords_make_it_wait_a_minute_and_a_right_one_starts_again() {
        let t0 = Instant::now();
        let mut tries = Tries::default();
        for _ in 0..4 {
            tries = tries.after(true, t0);
        }
        assert_eq!(tries.wait_left(t0), None, "four is not yet a wait");
        tries = tries.after(true, t0);
        assert_eq!(tries.wait_left(t0), Some(WAIT));
        assert!(tries.wait_left(t0 + Duration::from_secs(30)).is_some());
        assert_eq!(tries.wait_left(t0 + WAIT), None, "after a minute it may try again");
        assert_eq!(tries.after(true, t0 + WAIT).wrong, 1, "a wrong try after the wait counts from one");
        assert_eq!(tries.after(false, t0), Tries::default(), "a right password starts again");
    }

    #[test]
    fn a_ceo_key_is_a_name_and_a_long_secret_in_one_line() {
        let key = ceo_key("aina@example.com", "Q3v9_kL2-mN8pR4sT6wY0zA1");
        assert_eq!(parse_ceo_key(&format!("  {key} ")).unwrap(), Login { user: "aina@example.com".into(), password: "Q3v9_kL2-mN8pR4sT6wY0zA1".into() });
        assert!(parse_ceo_key("no-hash-here").unwrap_err().contains("not a CEO key"));
        assert!(parse_ceo_key("aina@example.com#short").unwrap_err().contains("not whole"));
        assert!(parse_ceo_key("bad name#Q3v9_kL2-mN8pR4sT6wY0zA1").is_err());
    }

    #[test]
    fn only_this_editions_ceo_may_use_the_google_door() {
        use crate::signin::MemberStatus;
        let ceo = MemberStatus { signed_in: true, edition: Some("own".into()), features: Some(vec!["ceo".into(), "home".into()]), ..MemberStatus::default() };
        assert!(ceo_allowed(&ceo, "own").is_ok());
        assert!(ceo_allowed(&MemberStatus::default(), "own").unwrap_err().contains("Sign in with Google"));
        assert!(ceo_allowed(&MemberStatus { edition: Some("other".into()), ..ceo.clone() }, "own").unwrap_err().contains("not part of"));
        assert!(ceo_allowed(&MemberStatus { features: Some(vec!["home".into()]), ..ceo.clone() }, "own").unwrap_err().contains("not this company's CEO"));
        assert!(ceo_allowed(&MemberStatus { expired: true, ..ceo }, "own").is_err());
    }

    #[test]
    fn a_recheck_shuts_on_a_refusal_and_holds_when_unreachable() {
        let member = Member { sign_in: "a".into(), full_name: "A".into(), role: "staff".into(), must_change: false, active: true };
        assert_eq!(recheck_of(&Ok(Some(SignedIn { member: member.clone() }))), Recheck::Open);
        assert_eq!(recheck_of(&Ok(Some(SignedIn { member: Member { must_change: true, ..member.clone() } }))), Recheck::Shut);
        assert_eq!(recheck_of(&Ok(Some(SignedIn { member: Member { active: false, ..member } }))), Recheck::Shut);
        assert_eq!(recheck_of(&Ok(None)), Recheck::Shut);
        assert_eq!(recheck_of(&Err(words_for(Some(1045), ""))), Recheck::Shut);
        assert_eq!(recheck_of(&Err(words_for(Some(3118), ""))), Recheck::Shut);
        assert_eq!(recheck_of(&Err(words_for(None, "connection timed out"))), Recheck::Hold);
    }

    #[test]
    fn a_kept_login_reads_back() {
        let login = Login { user: "aina@example.com".into(), password: "blue-river-42x".into() };
        let text = serde_json::to_string(&login).unwrap();
        assert_eq!(serde_json::from_str::<Login>(&text).unwrap(), login);
    }
}
