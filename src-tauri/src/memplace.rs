//! Where her memory lives: the database on this computer (Castle's own engine, XAMPP, a Docker
//! container) or one elsewhere (another computer, a cloud). Settings > Database checks a new place
//! before anything moves, copies the memory over when the new place is empty, compares the rows,
//! and only then points the .env at it. The database before is kept in the .env so the member can
//! go back.
//!
//! ```text
//!  check   connect (encrypted when elsewhere), cipher really on, server version, counts; nothing is written
//!  switch  check again -> copy (dump + restore + row compare) when the new place is empty -> .env
//!  back    the .env points at the database before; nothing is copied back
//! ```

use crate::memdb::{self, Access};
use crate::settings::SettingsStore;
use mysql::prelude::Queryable;
use mysql::Conn;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

/// A place the member typed in Settings.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Elsewhere {
    pub host: String,
    pub port: u16,
    pub name: String,
    pub user: String,
    pub password: String,
    #[serde(default)]
    pub tls_ca: Option<String>,
}

/// What Settings shows about where the memory lives now.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    /// "this computer, port 3306" or "db.example.com:3306"; None before a database exists
    pub place: Option<String>,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub name: Option<String>,
    pub user: Option<String>,
    pub tls_ca: Option<String>,
    pub on_this_computer: bool,
    /// it is in the server Settings knows on this computer (Castle's engine, or the member's own it was told to use):
    /// not a container on another port, nor another computer
    pub known_server: bool,
    pub encrypted: bool,
    /// the database before the last switch, in the same words, when the .env keeps one
    pub previous: Option<String>,
}

/// What a check found at a place.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Checked {
    pub place: String,
    pub encrypted: bool,
    /// the cipher the server and Castle agreed, when encrypted
    pub cipher: Option<String>,
    pub server: String,
    /// rows of memory already there (diary entries, files, reminders, projects)
    pub there: Counts,
    /// rows of memory in the database Castle uses now, when it can be read
    pub here: Option<Counts>,
    /// the place is the database Castle uses now
    pub same: bool,
    /// the same place, with another password, user or certificate than the ones Castle keeps
    pub changed: bool,
    /// a copy to it was cut off before the end: it counts as empty and is made again from the start
    pub unfinished: bool,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Counts {
    pub diary: u64,
    pub files: u64,
    pub reminders: u64,
    pub projects: u64,
    /// every other row of a memory: decrees, traits, books, notes...
    pub other: u64,
}

impl Counts {
    pub fn any(&self) -> bool {
        self.diary + self.files + self.reminders + self.projects + self.other > 0
    }
}

// ---------- pure ----------

/// The member's words as an Access, or what is wrong with them.
pub fn access_of(e: &Elsewhere) -> Result<Access, String> {
    let host = e.host.trim().to_string();
    if !memdb::host_ok(&host) {
        return Err("Write the database's address: a name like db.example.com or an address like 100.64.0.7.".into());
    }
    if e.port == 0 {
        return Err("Write the database's port (3306 is the usual one).".into());
    }
    let word = |v: &str| !v.is_empty() && v.len() <= 64 && v.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '$'));
    if !word(e.name.trim()) {
        return Err("Write the database's name (letters, digits and _ only).".into());
    }
    if !word(e.user.trim()) {
        return Err("Write the database user's name.".into());
    }
    if e.password.is_empty() {
        return Err("Write that user's password.".into());
    }
    if e.password.contains(['\r', '\n']) {
        return Err("A password cannot hold a line break.".into());
    }
    // the .env is read back without them, so the password would work now and be refused ever after
    if e.password.trim() != e.password || e.password.starts_with('"') || e.password.ends_with('"') {
        return Err("Castle cannot keep a password that begins or ends with a space or a \". Give that user another one.".into());
    }
    let tls_ca = e.tls_ca.as_deref().map(str::trim).filter(|c| !c.is_empty()).map(str::to_string);
    if let Some(ca) = &tls_ca {
        if !Path::new(ca).is_file() {
            return Err(format!("The certificate file {ca} was not found."));
        }
    }
    Ok(Access {
        host,
        port: e.port,
        name: e.name.trim().into(),
        user: e.user.trim().into(),
        password: e.password.clone(),
        tls_ca,
    })
}

/// Two databases point at the same place when host, port and name agree (the password may differ).
pub fn same_place(a: &Access, b: &Access) -> bool {
    let host = |h: &str| if memdb::on_this_computer(h) { "this computer".to_string() } else { h.trim().trim_start_matches('[').trim_end_matches(']').to_lowercase() };
    host(&a.host) == host(&b.host) && a.port == b.port && a.name == b.name
}

/// The tables whose rows changed between two readings of one database's checksums. Pure.
pub(crate) fn written_since(before: &BTreeMap<String, Option<u64>>, after: &BTreeMap<String, Option<u64>>) -> Vec<String> {
    after.iter().filter(|(table, sum)| !memdb_cache(table) && before.get(*table) != Some(*sum)).map(|(table, _)| table.clone()).collect()
}

/// The tables whose row counts differ after a copy, in words ("diary_entries 120 / 119"). Pure.
pub fn differences(before: &BTreeMap<String, u64>, after: &BTreeMap<String, u64>) -> Vec<String> {
    before
        .iter()
        .filter(|(table, _)| !memdb_cache(table))
        .filter_map(|(table, n)| {
            let m = after.get(table).copied().unwrap_or(0);
            (m != *n).then(|| format!("{table} {n} / {m}"))
        })
        .collect()
}

fn memdb_cache(table: &str) -> bool {
    crate::door::CACHE_TABLES.contains(&table)
}

pub fn place_of(text: Option<&str>, known: impl Fn(&Access) -> bool) -> Place {
    let Some(access) = text.and_then(memdb::access_from_env) else { return Place::default() };
    Place {
        place: Some(access.place()),
        on_this_computer: memdb::on_this_computer(&access.host),
        known_server: known(&access),
        encrypted: access.encrypted(),
        host: Some(access.host.clone()),
        port: Some(access.port),
        name: Some(access.name.clone()),
        user: Some(access.user.clone()),
        tls_ca: access.tls_ca.clone(),
        previous: text.and_then(memdb::previous_from_env).map(|p| p.place()),
    }
}

// ---------- the database ----------

/// Stands in a database while a memory is copied into it, and goes last: a copy cut off is never taken for a memory.
const UNFINISHED: &str = "castle_copy_unfinished";
/// Tables whose rows are no memory: Castle's own list of its changes, and what a migration writes by itself.
const NO_MEMORY: [&str; 2] = ["schema_migrations", "market_setting"];

/// What the rows of a database's tables come to. Pure.
fn counts(rows: &BTreeMap<String, u64>) -> Counts {
    let n = |table: &str| rows.get(table).copied().unwrap_or(0);
    let mut c = Counts { diary: n("diary_entries"), files: n("memory_files") + n("imported_files"), reminders: n("reminders"), projects: n("projects"), other: 0 };
    let all: u64 = rows.iter().filter(|(t, _)| !memdb_cache(t) && !NO_MEMORY.contains(&t.as_str())).map(|(_, n)| n).sum();
    c.other = all - (c.diary + c.files + c.reminders + c.projects);
    c
}

/// What a database holds before anything is written there, and whether a copy to it was cut off. One with tables that
/// are not Castle's is refused: a copy replaces tables by name.
fn holds(conn: &mut Conn) -> Result<(Counts, bool), String> {
    let rows = table_rows(conn)?;
    if rows.contains_key(UNFINISHED) {
        return Ok((Counts::default(), true));
    }
    // other programs keep a schema_migrations too: Castle's own first entry tells them apart
    // (alone and empty, it is a first set-up that was cut off)
    let begun = rows.len() == 1 && rows.get("schema_migrations") == Some(&0);
    let castles = rows.is_empty() || begun || matches!(conn.exec_first::<u8, _, _>("SELECT 1 FROM schema_migrations WHERE name = ?", (memdb::MIGRATIONS[0].0,)), Ok(Some(1)));
    if !castles {
        return Err("That database holds something else's tables. Make an empty one for the memory.".into());
    }
    Ok((counts(&rows), false))
}

fn table_rows(conn: &mut Conn) -> Result<BTreeMap<String, u64>, String> {
    let tables: Vec<String> = conn.query("SHOW TABLES").map_err(|_| "The tables could not be read.".to_string())?;
    let mut rows = BTreeMap::new();
    for table in tables {
        let n: Option<u64> = conn.query_first(format!("SELECT COUNT(*) FROM `{table}`")).map_err(|_| format!("The table {table} could not be read."))?;
        rows.insert(table, n.unwrap_or(0));
    }
    Ok(rows)
}

pub(crate) fn checksums(conn: &mut Conn) -> Result<BTreeMap<String, Option<u64>>, String> {
    let unread = |_| "The tables could not be read.".to_string();
    let tables: Vec<String> = conn.query("SHOW TABLES").map_err(unread)?;
    let list = tables.iter().map(|t| format!("`{t}`")).collect::<Vec<_>>().join(", ");
    let rows: Vec<(String, Option<u64>)> = conn.query(format!("CHECKSUM TABLE {list}")).map_err(unread)?;
    Ok(rows.into_iter().map(|(name, sum)| (name.rsplit('.').next().unwrap_or(&name).to_string(), sum)).collect())
}

/// Opens a place and proves the connection is what it should be: encrypted when it must be.
fn open_checked(access: &Access) -> Result<(Conn, Option<String>, String), String> {
    let mut conn = memdb::open(access)?;
    let cipher: Option<String> = conn
        .query_first::<(String, String), _>("SHOW SESSION STATUS LIKE 'Ssl_cipher'")
        .ok()
        .flatten()
        .map(|(_, v)| v)
        .filter(|v| !v.is_empty());
    if access.encrypted() && cipher.is_none() {
        return Err(format!("{} answered without encryption, so Castle closed the connection before sending anything.", access.place()));
    }
    let server: String = conn.query_first("SELECT VERSION()").ok().flatten().unwrap_or_default();
    Ok((conn, cipher, server))
}

fn memory_folder(store: &SettingsStore) -> Result<PathBuf, String> {
    store.get().memory_folder.map(PathBuf::from).filter(|f| f.is_dir()).ok_or_else(|| "Choose your MemoryCore folder first.".to_string())
}

fn env_text(folder: &Path) -> String {
    std::fs::read_to_string(folder.join(".env")).unwrap_or_default()
}

pub fn check_blocking(folder: &Path, access: &Access) -> Result<Checked, String> {
    let (mut conn, cipher, server) = open_checked(access)?;
    let (there, unfinished) = holds(&mut conn)?;
    let now = memdb::access_from_env(&env_text(folder));
    let same = now.as_ref().is_some_and(|n| same_place(n, access));
    let changed = same && now.as_ref() != Some(access);
    let here = now.filter(|_| !same).and_then(|n| memdb::open(&n).ok()).and_then(|mut c| table_rows(&mut c).ok()).map(|rows| counts(&rows));
    Ok(Checked { place: access.place(), encrypted: cipher.is_some(), cipher, server, there, here, same, changed, unfinished })
}

/// Castle's tables made at a new place, or why its user may not.
fn prepare(conn: &mut Conn) -> Result<(), String> {
    memdb::migrate(conn).map(|_| ()).map_err(|why| format!("{why} That user needs every right on its own database (CREATE, ALTER, INDEX, DROP, SELECT, INSERT, UPDATE, DELETE, REFERENCES)."))
}

const DUMP_PREFIX: &str = "castle-memory-move-";

/// The dump holds the whole memory: it goes however the copy ends.
struct Dump(PathBuf);

impl Drop for Dump {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Removes a dump left by a Castle that was closed in the middle of a copy (an hour old: no copy still uses it).
pub fn sweep_dumps(folder: &Path) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let old = entry.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|age| age.as_secs() > 3600);
        if old && name.starts_with(DUMP_PREFIX) && name.ends_with(".sql") {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// Copies every table from `from` into `to` (which `holds` found empty), then compares the row counts, and that nothing
/// was written here meanwhile.
fn copy(from: &mut Conn, to: &mut Conn) -> Result<(), String> {
    let dump = Dump(std::env::temp_dir().join(format!("{DUMP_PREFIX}{}.sql", std::process::id())));
    let before = checksums(from)?;
    crate::door::dump(from, &dump.0)?;
    to.query_drop(format!("CREATE TABLE IF NOT EXISTS `{UNFINISHED}` (since DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP)")).map_err(|_| "That user may not make tables in its database.".to_string())?;
    crate::door::restore(to, &dump.0)?;
    prepare(to)?;
    let wrong = differences(&table_rows(from)?, &table_rows(to)?);
    if !wrong.is_empty() {
        return Err(format!("The copy did not match, so Castle stayed where it was: {}.", wrong.join(", ")));
    }
    let written = written_since(&before, &checksums(from)?);
    if !written.is_empty() {
        return Err(format!("Something was written to the memory during the copy ({}), so Castle stayed where it was. Try again when nothing is running.", written.join(", ")));
    }
    to.query_drop(format!("DROP TABLE `{UNFINISHED}`")).map_err(|_| "The copy could not be finished. Try again.".to_string())
}

/// Points the memory at `access`: copies the memory over when the new place is empty and the
/// current one holds a memory; refuses to copy over a memory already there unless `use_there`.
pub fn switch_blocking(folder: &Path, access: &Access, use_there: bool) -> Result<String, String> {
    let text = env_text(folder);
    let now = memdb::access_from_env(&text);
    if now.as_ref().is_some_and(|n| same_place(n, access) && n == access) {
        return Ok(format!("The memory already lives at {}.", access.place()));
    }
    let (mut to, _, _) = open_checked(access)?;
    let (there, unfinished) = holds(&mut to)?;
    if unfinished && use_there {
        return Err(format!("The copy at {} was cut off before the end, so there is no whole memory to use. Move the memory there again.", access.place()));
    }
    let mut line = format!("The memory now lives at {}.", access.place());
    let mut copied = false;
    // "use what is there" never needs the database before: it may be the one that is down
    if let Some(now) = now.as_ref().filter(|n| !same_place(n, access) && !(use_there && there.any())) {
        let mut from = memdb::open(now).map_err(|why| format!("{why} Castle copies the memory from there, so it has to answer first."))?;
        let here = counts(&table_rows(&mut from)?);
        if here.any() && there.any() && !use_there {
            return Err(format!(
                "{} already holds a memory ({} diary entries, {} files), so Castle copied nothing over it. Choose \"Use what is there\" to switch to it as it is.",
                access.place(),
                there.diary,
                there.files
            ));
        }
        if here.any() && !there.any() {
            copy(&mut from, &mut to)?;
            copied = true;
            line = format!("The memory was copied to {} and checked table by table; it lives there now. The database before is kept untouched.", access.place());
        }
    }
    if !copied {
        if unfinished {
            return Err(format!("The copy at {} was cut off before the end, and the memory here has nothing to copy. Make an empty database there.", access.place()));
        }
        prepare(&mut to)?;
    }
    std::fs::write(folder.join(".env"), memdb::env_switched(&text, access)).map_err(|_| "The .env could not be written.".to_string())?;
    crate::backup::ensure_safety_ignore(folder).map_err(|_| "The backup's safety list could not be written.".to_string())?;
    Ok(line)
}

pub fn back_blocking(folder: &Path) -> Result<String, String> {
    let text = env_text(folder);
    let before = memdb::previous_from_env(&text).ok_or("There is no database before this one to go back to.")?;
    open_checked(&before)?;
    let back = memdb::env_back(&text).ok_or("There is no database before this one to go back to.")?;
    std::fs::write(folder.join(".env"), back).map_err(|_| "The .env could not be written.".to_string())?;
    Ok(format!("The memory lives at {} again, as it was when Castle left it. What was written since stays where it was.", before.place()))
}

// ---------- commands ----------

#[tauri::command]
pub fn db_place(app: AppHandle) -> Place {
    let store = app.state::<SettingsStore>();
    let (settings, installed) = (store.get(), crate::db::installed(&crate::db::home()));
    memory_folder(&store).map(|f| place_of(Some(&env_text(&f)), |a| crate::db::knows(&settings, installed, a))).unwrap_or_default()
}

#[tauri::command]
pub async fn db_place_check(app: AppHandle, place: Elsewhere) -> Result<Checked, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let folder = memory_folder(&app.state::<SettingsStore>())?;
        check_blocking(&folder, &access_of(&place)?)
    })
    .await
    .map_err(|_| "The check stopped.".to_string())?
}

#[tauri::command]
pub async fn db_place_switch(app: AppHandle, place: Elsewhere, use_there: Option<bool>) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let folder = memory_folder(&app.state::<SettingsStore>())?;
        switch_blocking(&folder, &access_of(&place)?, use_there.unwrap_or(false))
    })
    .await
    .map_err(|_| "The switch stopped.".to_string())?
}

#[tauri::command]
pub async fn db_place_back(app: AppHandle) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || back_blocking(&memory_folder(&app.state::<SettingsStore>())?))
        .await
        .map_err(|_| "Going back stopped.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn memdb_here(a: &Access) -> bool {
        memdb::on_this_computer(&a.host)
    }

    fn typed(host: &str) -> Elsewhere {
        Elsewhere { host: host.into(), port: 3306, name: "lyra_memorycoredb".into(), user: "castle_lyra".into(), password: "pw".into(), tls_ca: None }
    }

    #[test]
    fn the_members_words_become_a_place_or_say_what_is_wrong() {
        let far = access_of(&typed(" 100.64.0.7 ")).unwrap();
        assert_eq!((far.host.as_str(), far.encrypted()), ("100.64.0.7", true));
        for bad in [" pw", "pw ", "\"pw", "pw\"", "p\nw"] {
            assert!(access_of(&Elsewhere { password: bad.into(), ..typed("db") }).unwrap_err().contains("password"), "{bad:?}");
        }
        assert!(access_of(&typed("")).unwrap_err().contains("address"));
        assert!(access_of(&typed("a b")).is_err());
        assert!(access_of(&Elsewhere { port: 0, ..typed("db") }).unwrap_err().contains("port"));
        assert!(access_of(&Elsewhere { name: "x;DROP".into(), ..typed("db") }).unwrap_err().contains("name"));
        assert!(access_of(&Elsewhere { password: String::new(), ..typed("db") }).unwrap_err().contains("password"));
        assert!(access_of(&Elsewhere { tls_ca: Some("Z:/no/such/ca.pem".into()), ..typed("db") }).unwrap_err().contains("not found"));
    }

    #[test]
    fn a_place_is_the_same_by_host_port_and_name() {
        let a = Access::local(3306, "n".into(), "u".into(), "p".into());
        assert!(same_place(&a, &Access { host: "localhost".into(), password: "q".into(), ..a.clone() }));
        assert!(!same_place(&a, &Access { host: "db.example.com".into(), ..a.clone() }));
        assert!(!same_place(&a, &Access { port: 3307, ..a.clone() }));
        assert!(same_place(&Access { host: "DB.example.com".into(), ..a.clone() }, &Access { host: "db.example.com".into(), ..a.clone() }));
    }

    #[test]
    fn a_copy_is_checked_table_by_table_and_caches_do_not_count() {
        let before: BTreeMap<String, u64> = [("diary_entries", 120), ("reminders", 4), ("recall_chunks", 900)].into_iter().map(|(t, n)| (t.to_string(), n)).collect();
        let mut after = before.clone();
        after.insert("recall_chunks".into(), 0);
        assert!(differences(&before, &after).is_empty(), "the meaning index is rebuilt, not copied");
        after.insert("diary_entries".into(), 119);
        after.remove("reminders");
        assert_eq!(differences(&before, &after), vec!["diary_entries 120 / 119", "reminders 4 / 0"]);
    }

    #[test]
    fn a_row_written_during_the_copy_is_seen() {
        let before: BTreeMap<String, Option<u64>> = [("diary_entries", Some(1)), ("reminders", Some(2)), ("recall_chunks", Some(3))].into_iter().map(|(t, n)| (t.to_string(), n)).collect();
        let mut after = before.clone();
        after.insert("recall_chunks".into(), Some(9));
        assert!(written_since(&before, &after).is_empty());
        after.insert("diary_entries".into(), Some(7));
        assert_eq!(written_since(&before, &after), ["diary_entries"]);
    }

    #[test]
    fn only_a_dump_left_behind_is_swept() {
        let dir = std::env::temp_dir().join(format!("castle-sweep-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, old) in [("castle-memory-move-1.sql", true), ("castle-memory-move-2.sql", false), ("other.sql", true)] {
            let file = std::fs::File::create(dir.join(name)).unwrap();
            if old {
                file.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(7200)).unwrap();
            }
        }
        sweep_dumps(&dir);
        let left = |name: &str| dir.join(name).exists();
        assert!(!left("castle-memory-move-1.sql") && left("castle-memory-move-2.sql") && left("other.sql"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn any_row_of_a_memory_counts_and_castles_own_rows_do_not() {
        let rows = |list: &[(&str, u64)]| list.iter().map(|(t, n)| (t.to_string(), *n)).collect::<BTreeMap<String, u64>>();
        assert!(!counts(&rows(&[("schema_migrations", 50), ("market_setting", 1), ("market_feed_state", 1), ("diary_entries", 0)])).any());
        let c = counts(&rows(&[("schema_migrations", 50), ("decrees", 3), ("diary_entries", 2), ("imported_files", 1)]));
        assert_eq!((c.diary, c.files, c.other), (2, 1, 3));
        assert!(counts(&rows(&[("decrees", 1)])).any(), "a memory with no diary yet is still a memory");
    }

    #[test]
    fn settings_hear_where_the_memory_lives_and_where_it_was() {
        assert_eq!(place_of(None, |_| true).place, None);
        let here = Access::local(3306, "lyra_memorycoredb".into(), "castle_lyra".into(), "a".into());
        let far = Access { host: "100.64.0.7".into(), ..here.clone() };
        let text = memdb::env_switched(&memdb::env_with("", &here), &far);
        let place = place_of(Some(&text), memdb_here);
        assert!(!place.known_server && place_of(Some(&memdb::env_with("", &here)), memdb_here).known_server);
        assert_eq!(place.place.as_deref(), Some("100.64.0.7:3306"));
        assert!(place.encrypted && !place.on_this_computer);
        assert_eq!(place.previous.as_deref(), Some("this computer, port 3306"));
        let json = serde_json::to_value(&place).unwrap();
        assert!(json.get("password").is_none(), "the password never goes to the page");
    }

    /// The refusals, against real servers: CASTLE_TEST_TLS="<host>:<tls port>:<plain port>:<db>:<user>:<password>:<ca file>",
    /// the first requiring TLS under the CA, the second without TLS.
    #[test]
    #[ignore]
    fn live_a_database_elsewhere_is_encrypted_or_refused() {
        crate::tls::choose();
        let spec = std::env::var("CASTLE_TEST_TLS").expect("set CASTLE_TEST_TLS");
        let p: Vec<&str> = spec.splitn(7, ':').collect();
        let at = |host: &str, port: &str, ca: Option<&str>| {
            access_of(&Elsewhere { host: host.into(), port: port.parse().unwrap(), name: p[3].into(), user: p[4].into(), password: p[5].into(), tls_ca: ca.map(str::to_string) }).unwrap()
        };
        // the server's own authority named: encrypted, its address checked against the certificate
        let (_, cipher, server) = open_checked(&at(p[0], p[1], Some(p[6]))).unwrap();
        // the same server and authority under an address the certificate does not carry
        let other = memdb::open(&at("127.0.0.1", p[1], Some(p[6]))).unwrap_err();
        assert!(other.contains("certificate Castle could not trust"), "{other}");
        assert!(cipher.is_some() && server.contains("MariaDB"), "{cipher:?} {server}");
        // no authority named: the certificate is not trusted, and nothing is sent
        let untrusted = memdb::open(&at(p[0], p[1], None)).unwrap_err();
        assert!(untrusted.contains("certificate Castle could not trust"), "{untrusted}");
        // a server without TLS: refused before the password is sent
        let plain = memdb::open(&at(p[0], p[2], None)).unwrap_err();
        assert!(plain.contains("does not offer an encrypted connection"), "{plain}");
    }

    /// Against two real servers, on demand: CASTLE_TEST_PLACE="<host>:<port>:<db>:<user>:<password>[:<ca file>]"
    /// is the place elsewhere (empty database), CASTLE_TEST_DB the local admin as in memdb's live test.
    #[test]
    #[ignore]
    fn live_switch_copies_checks_and_goes_back() {
        crate::tls::choose();
        let spec = std::env::var("CASTLE_TEST_PLACE").expect("set CASTLE_TEST_PLACE");
        let p: Vec<&str> = spec.splitn(6, ':').collect();
        let far = access_of(&Elsewhere {
            host: p[0].into(),
            port: p[1].parse().unwrap(),
            name: p[2].into(),
            user: p[3].into(),
            password: p[4].into(),
            tls_ca: p.get(5).map(|s| s.to_string()),
        })
        .unwrap();
        let local = std::env::var("CASTLE_TEST_DB").expect("set CASTLE_TEST_DB");
        let mut l = local.splitn(3, ':');
        let port: u16 = l.next().unwrap().parse().unwrap();
        let (admin, admin_pw) = (l.next().unwrap().to_string(), l.next().unwrap_or("").to_string());
        // made by the admin for any host: through Docker the connection comes from another address
        let id = std::process::id();
        let here = Access::local(port, format!("place_test_{id}_memorycoredb"), format!("castle_place_{id}"), memdb::random_password().unwrap());
        let mut root = mysql::Conn::new(mysql::Opts::from(memdb::opts_for(&Access::local(port, String::new(), admin.clone(), admin_pw.clone()), None))).unwrap();
        root.query_drop(format!("CREATE DATABASE `{}` CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci", here.name)).unwrap();
        root.query_drop(format!("CREATE USER '{}'@'%' IDENTIFIED BY '{}'", here.user, here.password)).unwrap();
        root.query_drop(format!("GRANT ALL PRIVILEGES ON `{}`.* TO '{}'@'%'", here.name, here.user)).unwrap();
        let mut c = memdb::open(&here).unwrap();
        memdb::migrate(&mut c).unwrap();
        c.exec_drop("INSERT INTO diary_entries (entry_date, title, body) VALUES (?, ?, ?)", ("2026-12-18", "アリス 💜", "travels encrypted")).unwrap();
        let folder = std::env::temp_dir().join(format!("castle-place-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        memdb::write_env(&folder, &here).unwrap();

        let checked = check_blocking(&folder, &far).unwrap();
        assert!(checked.encrypted && checked.cipher.is_some() && !checked.there.any());
        assert_eq!(checked.here.as_ref().map(|h| h.diary), Some(1));
        assert!(switch_blocking(&folder, &far, false).unwrap().contains("copied"));
        let mut f = memdb::open_for(&folder).unwrap();
        let title: Option<String> = f.query_first("SELECT title FROM diary_entries").unwrap();
        assert_eq!(title.as_deref(), Some("アリス 💜"));
        assert!(back_blocking(&folder).unwrap().contains("again"));
        assert!(same_place(&memdb::access_from_env(&env_text(&folder)).unwrap(), &here));
        // a copy cut off is never taken for a memory, and is made again
        f.query_drop(format!("CREATE TABLE {UNFINISHED} (since DATETIME)")).unwrap();
        f.query_drop("DELETE FROM diary_entries").unwrap();
        assert!(check_blocking(&folder, &far).unwrap().unfinished);
        assert!(switch_blocking(&folder, &far, true).unwrap_err().contains("cut off"));
        assert!(switch_blocking(&folder, &far, false).unwrap().contains("copied"));
        let again: Option<u64> = f.query_first("SELECT COUNT(*) FROM diary_entries").unwrap();
        assert_eq!(again, Some(1));
        back_blocking(&folder).unwrap();
        // a second switch finds a memory there and copies nothing over it
        assert!(switch_blocking(&folder, &far, false).unwrap_err().contains("already holds a memory"));

        // new details for the same place: nothing copied, the way back kept
        let renewed = Access { user: here.user.clone(), password: here.password.clone(), ..here.clone() };
        memdb::write_env(&folder, &Access { password: "old".into(), ..here.clone() }).unwrap();
        let seen = check_blocking(&folder, &renewed).unwrap();
        assert!(seen.same && seen.changed);
        assert!(switch_blocking(&folder, &renewed, false).unwrap().contains("now lives"));
        assert!(!check_blocking(&folder, &renewed).unwrap().changed);
        // another program's database is refused, also one that keeps its own schema_migrations
        f.query_drop("SET FOREIGN_KEY_CHECKS=0").unwrap();
        for table in f.query::<String, _>("SHOW TABLES").unwrap() {
            f.query_drop(format!("DROP TABLE `{table}`")).unwrap();
        }
        f.query_drop("CREATE TABLE posts (id INT)").unwrap();
        f.query_drop("CREATE TABLE schema_migrations (version VARCHAR(20))").unwrap();
        assert!(check_blocking(&folder, &far).unwrap_err().contains("something else"));
        assert!(switch_blocking(&folder, &far, false).unwrap_err().contains("something else"));
        f.query_drop("DROP TABLE posts").unwrap();
        assert!(check_blocking(&folder, &far).is_ok(), "a first set-up cut off may be tried again");
        f.query_drop("DROP TABLE schema_migrations").unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
        root.query_drop(format!("DROP DATABASE `{}`", here.name)).unwrap();
        root.query_drop(format!("DROP USER '{}'@'%'", here.user)).unwrap();
    }
}
