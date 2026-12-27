//! Every dream brain its own house: one database per brain that answers in HOME's chat while the main companion
//! rests (`resources/schema/brain_house.sql`). Only what was said and done is kept there.
//!
//! ```text
//!  lyra_memorycoredb                     the companion's memory - only the main companion writes it
//!  lyra_memorycoredb_dream_codex         a brain's house: talk, notes, dream diary, log, work, rooms
//!  castle_lyra_dream@localhost (or @'%') the houses' own user: rights on lyra_memorycoredb_dream_* and nothing else
//! ```
//!
//! The promise is the database's own: the houses' user has no right at all on the memory, so no brain can touch it,
//! even by a mistake in Castle. Its password is kept with the keys, never in the memory folder's `.env`.

use crate::memdb::Access;
use mysql::prelude::Queryable;
use mysql::Conn;
use serde::{Deserialize, Serialize};

const SCHEMA: &str = include_str!("../resources/schema/brain_house.sql");
const SCHEMA_VERSION: i64 = 1;
/// The longest a database's name may be.
const NAME_MOST: usize = 64;
/// The most rows of one day a page is given.
const DAY_MOST: usize = 2000;

/// One brain as its house knows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Brain {
    /// the house's name after the prefix (`codex`, `deepseek_deepseek_chat`)
    pub id: String,
    pub kind: String,
    pub model: String,
    pub label: String,
}

/// One line of a brain's talk. `who` is `member` or `companion`; a `mark` (`clear`, `compact`) is no line of either.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TalkLine {
    pub at: String,
    pub at_ms: i64,
    pub who: String,
    pub model: String,
    pub text: String,
    pub picture: Option<String>,
    pub voice: Option<String>,
    pub tokens_in: Option<i64>,
    pub tokens_out: Option<i64>,
    pub ctx: Option<i64>,
    pub ms: Option<i64>,
    pub mark: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub day: String,
    pub at_ms: i64,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiaryEntry {
    pub day: String,
    pub written_at: String,
    pub entry: String,
    pub words: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogRow {
    pub at: String,
    pub at_ms: i64,
    pub kind: String,
    pub detail: String,
}

/// One piece of work in a project. `state`: `waiting`, `unsaved` (its copy is kept), `merged`, `dropped` or `nothing`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Work {
    pub at: String,
    pub at_ms: i64,
    pub place: String,
    pub branch: String,
    pub task: String,
    pub account: String,
    pub proof: String,
    pub state: String,
    pub state_at: Option<String>,
}

// ---------- names ----------

/// The houses' names all begin with this: the memory's own name, then `_dream_`. A memory elsewhere may have a name
/// Castle did not give (`Castle-DB`): what a house's name cannot hold becomes `_`, with a short hash of the whole name so
/// two memories on one server never share their houses.
pub fn prefix(memory_db: &str) -> String {
    let name: String = memory_db.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
    if name == memory_db {
        return format!("{name}_dream_");
    }
    use sha2::{Digest, Sha256};
    let hash: String = Sha256::digest(memory_db.as_bytes()).iter().take(4).map(|b| format!("{b:02x}")).collect();
    format!("{name}_{hash}_dream_")
}

/// The houses' own user, beside the memory's (`castle_lyra` -> `castle_lyra_dream`).
pub fn user_of(memory_user: &str) -> String {
    format!("{memory_user}_dream")
}

/// A word a name may hold: lower-case letters, digits and single underscores.
fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('_') {
            out.push('_');
        }
    }
    out.trim_end_matches('_').to_string()
}

/// The house a brain lives in. Codex and Claude have one each, whatever the model; a provider or the engine has one
/// for each model, since another model is another mind. Pure.
pub fn house_id(kind: &str, model: &str, provider: &str) -> String {
    let id = match kind {
        "codex" | "claude" | "gemini" | "grok" => kind.to_string(),
        "engine" => format!("engine_{}", slug(model)),
        _ => format!("{}_{}", slug(provider), slug(model)),
    };
    id.trim_matches('_').to_string()
}

/// The house's database name. One too long for the server is cut, with a short hash of the whole so two brains never
/// share a house. Pure.
pub fn house_name(memory_db: &str, id: &str) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let whole = format!("{}{id}", prefix(memory_db));
    if id.is_empty() || !whole.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
        return Err("That is not a brain's house.".into());
    }
    if whole.len() <= NAME_MOST {
        return Ok(whole);
    }
    let hash: String = Sha256::digest(whole.as_bytes()).iter().take(4).map(|b| format!("{b:02x}")).collect();
    let cut = NAME_MOST - hash.len() - 1;
    if prefix(memory_db).len() >= cut {
        return Err("The companion's name is too long for a brain's house.".into());
    }
    Ok(format!("{}_{hash}", whole[..cut].trim_end_matches('_')))
}

/// The grant's pattern: `_` and `%` stand for themselves, only the last `%` is open. Pure.
fn grant_pattern(memory_db: &str) -> String {
    format!("{}%", prefix(memory_db).replace('_', "\\_"))
}

// ---------- the houses' own user ----------

/// Makes the houses' user as the server's admin, with rights on the houses alone; safe to run again (a new password,
/// nothing dropped). Returns how the houses are reached.
pub fn provision(admin: &mut Conn, memory: &Access) -> Result<Access, String> {
    let access = Access { user: user_of(&memory.user), password: crate::memdb::random_password()?, ..memory.clone() };
    let ran = |what: &'static str| move |_: mysql::Error| format!("{what} did not work.");
    // names are [a-z0-9_] only and the password is hex: nothing here needs escaping
    house_name(&memory.name, "check")?;
    // the server's own word on where Castle comes from: through a container or a network it is not this computer
    let from: String = admin.query_first("SELECT SUBSTRING_INDEX(USER(), '@', -1)").map_err(ran("Asking the server"))?.unwrap_or_default();
    let near = from.eq_ignore_ascii_case("localhost") || from.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback());
    let hosts: &[&str] = if near { &["localhost", crate::memdb::HOST] } else { &["%"] };
    let tls = if memory.encrypted() { " REQUIRE SSL" } else { "" };
    for host in hosts {
        admin.query_drop(format!("CREATE USER IF NOT EXISTS '{}'@'{host}' IDENTIFIED BY '{}'", access.user, access.password)).map_err(ran("Creating the brains' own user"))?;
        admin.query_drop(format!("ALTER USER '{}'@'{host}' IDENTIFIED BY '{}'{tls}", access.user, access.password)).map_err(ran("Setting the brains' password"))?;
        admin.query_drop(format!("GRANT ALL PRIVILEGES ON `{}`.* TO '{}'@'{host}'", grant_pattern(&memory.name), access.user)).map_err(ran("Giving the brains their houses"))?;
    }
    Ok(access)
}

/// Why the houses cannot be opened yet, for the page to offer the one step that is missing.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotReady {
    /// `memory` (no memory database), `stopped` (it is not running), `make` (the houses' user is still to be made)
    /// or `admin` (to be made, with the admin login of the member's own server)
    pub need: &'static str,
    pub message: String,
}

fn not_ready(need: &'static str, message: &str) -> NotReady {
    NotReady { need, message: message.into() }
}

/// The memory's own database, from the memory folder.
fn memory_access(settings: &crate::settings::Settings) -> Option<Access> {
    let folder = std::path::PathBuf::from(settings.memory_folder.as_ref()?);
    crate::memdb::access_from_env(&std::fs::read_to_string(folder.join(".env")).ok()?)
}

/// The name the houses' password is kept under: a memory elsewhere has its own, so going back finds the first again. Pure.
fn kept_as(memory: &Access) -> String {
    if crate::memdb::on_this_computer(&memory.host) {
        memory.name.clone()
    } else {
        format!("{}@{}:{}", memory.name, memory.host.to_lowercase(), memory.port)
    }
}

/// Whether the memory is in Castle's own engine, whose admin login Castle keeps.
fn own_engine(settings: &crate::settings::Settings, memory: &Access) -> bool {
    !settings.db_external && crate::db::knows(settings, crate::db::installed(&crate::db::home()), memory)
}

/// The houses of this companion, or what is missing first.
pub fn open(settings: &crate::settings::Settings) -> Result<Houses, NotReady> {
    let memory = memory_access(settings).ok_or_else(|| not_ready("memory", "BRAIN needs the memory database. Set it up in Settings > Data > Database."))?;
    let user = user_of(&memory.user);
    if let Some(password) = crate::key::houses_password(&kept_as(&memory)) {
        if crate::memdb::connect_as(&memory, &user, &password).is_ok() {
            return Ok(Houses::new(Access { user, password, ..memory }));
        }
    }
    if crate::memdb::open(&memory).is_err() {
        return Err(not_ready("stopped", "The memory database is not running. Start it in Settings > Data > Database."));
    }
    let own = own_engine(settings, &memory);
    Err(not_ready(if own { "make" } else { "admin" }, if own { "Each brain keeps a house of its own. Make them once." } else { "Each brain keeps a house of its own. Your database server's admin login makes them once; it is not kept." }))
}

/// Makes the houses' user: silently on Castle's own engine, with the admin login the member types on their own server
/// (used here and never kept).
pub fn make_ready(settings: &crate::settings::Settings, admin: Option<(String, String)>) -> Result<(), String> {
    let memory = memory_access(settings).ok_or("BRAIN needs the memory database first.")?;
    let (user, password) = if !own_engine(settings, &memory) {
        admin.ok_or("Your database server's admin login is needed once.")?
    } else {
        let root = crate::memdb::secure_root(memory.port, crate::key::db_root())?;
        crate::key::keep_db_root(&root)?;
        ("root".to_string(), root)
    };
    let access = provision(&mut crate::memdb::connect_as(&memory, &user, &password)?, &memory)?;
    crate::key::keep_houses_password(&kept_as(&memory), &access.password)
}

// ---------- the store ----------

/// The houses of one companion, reached as their own user.
#[derive(Debug, Clone)]
pub struct Houses {
    access: Access,
}

fn down(_: mysql::Error) -> String {
    "The brain's database could not be reached. Is it running?".to_string()
}

/// One row of `talk`, its columns in the order `talk_of_day` asks for them.
fn line_of(mut row: mysql::Row) -> TalkLine {
    fn get<T: mysql::prelude::FromValue>(row: &mut mysql::Row, i: usize) -> Option<T> {
        row.take_opt::<Option<T>, _>(i).and_then(Result::ok).flatten()
    }
    let r = &mut row;
    TalkLine {
        at: get(r, 0).unwrap_or_default(),
        at_ms: get(r, 1).unwrap_or_default(),
        who: get(r, 2).unwrap_or_default(),
        model: get(r, 3).unwrap_or_default(),
        text: get(r, 4).unwrap_or_default(),
        picture: get(r, 5),
        voice: get(r, 6),
        tokens_in: get(r, 7),
        tokens_out: get(r, 8),
        ctx: get(r, 9),
        ms: get(r, 10),
        mark: get(r, 11),
    }
}

impl Houses {
    /// `access.name` is the memory's database; `user` and `password` are the houses' own.
    pub fn new(access: Access) -> Houses {
        Houses { access }
    }

    fn conn(&self) -> Result<Conn, String> {
        // no database named: this user cannot open the memory's
        crate::memdb::connect_as(&self.access, &self.access.user, &self.access.password)
    }

    fn house(&self, id: &str) -> Result<String, String> {
        house_name(&self.access.name, id)
    }

    /// Whether two ids are one house: a long one is listed by its cut name.
    pub fn same_house(&self, a: &str, b: &str) -> bool {
        matches!((self.house(a), self.house(b)), (Ok(a), Ok(b)) if a == b)
    }

    /// The brain's house, made when it is not there yet (its first turn).
    pub fn ensure(&self, brain: &Brain) -> Result<(), String> {
        let db = self.house(&brain.id)?;
        let mut conn = self.conn()?;
        let there: Option<i64> = conn.exec_first("SELECT 1 FROM information_schema.TABLES WHERE TABLE_SCHEMA = ? AND TABLE_NAME = 'rooms'", (&db,)).map_err(down)?;
        if there.is_none() {
            conn.query_drop(format!("CREATE DATABASE IF NOT EXISTS `{db}` CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci")).map_err(|_| "The brain's house could not be made.".to_string())?;
            for statement in crate::memdb::statements(&SCHEMA.replace("{db}", &db)) {
                conn.query_drop(statement).map_err(|_| "The brain's house could not be made.".to_string())?;
            }
        }
        conn.exec_drop(
            format!("INSERT INTO `{db}`.`self` (id, kind, model, label, schema_version) VALUES (1, ?, ?, ?, ?) ON DUPLICATE KEY UPDATE model = VALUES(model), label = VALUES(label)"),
            (&brain.kind, &brain.model, &brain.label, SCHEMA_VERSION),
        )
        .map_err(down)
    }

    /// Every brain that has a house.
    pub fn brains(&self) -> Result<Vec<Brain>, String> {
        let mut conn = self.conn()?;
        let start = prefix(&self.access.name);
        let found: Vec<String> = conn.query("SHOW DATABASES").map_err(down)?;
        let mut out = Vec::new();
        for db in found.into_iter().filter(|db| db.starts_with(&start)) {
            // a house half made (its first turn stopped) has no `self` row yet and is not listed
            let me: Option<(String, String, String)> = conn.query_first(format!("SELECT kind, model, label FROM `{db}`.`self` WHERE id = 1")).unwrap_or(None);
            if let Some((kind, model, label)) = me {
                out.push(Brain { id: db[start.len()..].to_string(), kind, model, label });
            }
        }
        Ok(out)
    }

    pub fn append(&self, id: &str, day: &str, l: &TalkLine) -> Result<(), String> {
        let db = self.house(id)?;
        let values: Vec<mysql::Value> = vec![
            day.into(),
            l.at.as_str().into(),
            l.at_ms.into(),
            l.who.as_str().into(),
            l.model.as_str().into(),
            l.text.as_str().into(),
            l.picture.clone().into(),
            l.voice.clone().into(),
            l.tokens_in.into(),
            l.tokens_out.into(),
            l.ctx.into(),
            l.ms.into(),
            l.mark.clone().into(),
        ];
        self.conn()?
            .exec_drop(format!("INSERT INTO `{db}`.`talk` (day, at, at_ms, who, model, text, picture, voice, tokens_in, tokens_out, ctx, ms, mark) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"), values)
            .map_err(down)
    }

    /// The newest day before `day` on which something was said, done or told here.
    pub fn last_day_before(&self, id: &str, day: &str) -> Result<Option<String>, String> {
        let db = self.house(id)?;
        let newest = |table: &str| format!("SELECT MAX(day) AS day FROM `{db}`.`{table}` WHERE day < ?");
        let sql = format!("SELECT MAX(day) FROM ({} UNION ALL {} UNION ALL {}) AS days", newest("talk"), newest("work"), newest("rooms"));
        self.conn()?.exec_first::<Option<String>, _, _>(sql, (day, day, day)).map(Option::flatten).map_err(down)
    }

    /// One day's talk, oldest first (the newest lines when a day is very long).
    pub fn talk_of_day(&self, id: &str, day: &str) -> Result<Vec<TalkLine>, String> {
        let db = self.house(id)?;
        let mut rows: Vec<TalkLine> = self
            .conn()?
            .exec_map(
                format!("SELECT at, at_ms, who, model, text, picture, voice, CAST(tokens_in AS SIGNED), CAST(tokens_out AS SIGNED), CAST(ctx AS SIGNED), CAST(ms AS SIGNED), mark FROM `{db}`.`talk` WHERE day = ? ORDER BY at_ms DESC, id DESC LIMIT {DAY_MOST}"),
                (day,),
                line_of,
            )
            .map_err(down)?;
        rows.reverse();
        Ok(rows)
    }

    /// The companion's line at `at_ms` given its voice or its picture.
    pub fn set_media(&self, id: &str, at_ms: i64, voice: Option<&str>, picture: Option<&str>) -> Result<(), String> {
        let db = self.house(id)?;
        self.conn()?
            .exec_drop(format!("UPDATE `{db}`.`talk` SET voice = COALESCE(?, voice), picture = COALESCE(?, picture) WHERE at_ms = ? AND who = 'companion'"), (voice, picture, at_ms))
            .map_err(down)
    }

    pub fn add_note(&self, id: &str, n: &Note) -> Result<(), String> {
        let db = self.house(id)?;
        self.conn()?.exec_drop(format!("INSERT INTO `{db}`.`notes` (day, at_ms, summary) VALUES (?, ?, ?)"), (&n.day, n.at_ms, &n.summary)).map_err(down)
    }

    pub fn notes_since(&self, id: &str, day: &str) -> Result<Vec<Note>, String> {
        let db = self.house(id)?;
        self.conn()?
            .exec_map(format!("SELECT day, at_ms, summary FROM `{db}`.`notes` WHERE day >= ? ORDER BY at_ms, id"), (day,), |(day, at_ms, summary)| Note { day, at_ms, summary })
            .map_err(down)
    }

    /// Its dream diary, newest first.
    pub fn diary(&self, id: &str) -> Result<Vec<DiaryEntry>, String> {
        let db = self.house(id)?;
        self.conn()?
            .query_map(format!("SELECT day, written_at, entry, CAST(words AS SIGNED) FROM `{db}`.`dream_diary` ORDER BY day DESC"), |(day, written_at, entry, words)| DiaryEntry { day, written_at, entry, words })
            .map_err(down)
    }

    pub fn diary_of_day(&self, id: &str, day: &str) -> Result<Option<DiaryEntry>, String> {
        Ok(self.diary(id)?.into_iter().find(|e| e.day == day))
    }

    /// The day's entry, in place of the one it had.
    pub fn put_diary(&self, id: &str, e: &DiaryEntry) -> Result<(), String> {
        let db = self.house(id)?;
        self.conn()?.exec_drop(format!("REPLACE INTO `{db}`.`dream_diary` (day, written_at, entry, words) VALUES (?, ?, ?, ?)"), (&e.day, &e.written_at, &e.entry, e.words)).map_err(down)
    }

    pub fn log(&self, id: &str, day: &str, r: &LogRow) -> Result<(), String> {
        let db = self.house(id)?;
        self.conn()?.exec_drop(format!("INSERT INTO `{db}`.`log` (day, at, at_ms, kind, detail) VALUES (?, ?, ?, ?, ?)"), (day, &r.at, r.at_ms, &r.kind, &r.detail)).map_err(down)
    }

    pub fn log_of_day(&self, id: &str, day: &str) -> Result<Vec<LogRow>, String> {
        let db = self.house(id)?;
        self.conn()?
            .exec_map(format!("SELECT at, at_ms, kind, detail FROM `{db}`.`log` WHERE day = ? ORDER BY at_ms, id LIMIT {DAY_MOST}"), (day,), |(at, at_ms, kind, detail)| LogRow { at, at_ms, kind, detail })
            .map_err(down)
    }

    /// A piece of work kept; the same branch of the same project again brings its account up to date.
    pub fn put_work(&self, id: &str, day: &str, w: &Work) -> Result<(), String> {
        let db = self.house(id)?;
        self.conn()?
            .exec_drop(
                format!(
                    "INSERT INTO `{db}`.`work` (day, at, at_ms, place, branch, task, account, proof, state) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) \
                     ON DUPLICATE KEY UPDATE account = VALUES(account), proof = VALUES(proof), state = VALUES(state)"
                ),
                (day, &w.at, w.at_ms, &w.place, &w.branch, &w.task, &w.account, &w.proof, &w.state),
            )
            .map_err(down)
    }

    pub fn set_work_state(&self, id: &str, place: &str, branch: &str, state: &str, at: &str) -> Result<(), String> {
        let db = self.house(id)?;
        self.conn()?.exec_drop(format!("UPDATE `{db}`.`work` SET state = ?, state_at = ? WHERE place = ? AND branch = ?"), (state, at, place, branch)).map_err(down)
    }

    /// Its work, newest first: one day's, or all that still waits (saved or not) when no day is named.
    pub fn work(&self, id: &str, day: Option<&str>) -> Result<Vec<Work>, String> {
        let db = self.house(id)?;
        let sql = format!(
            "SELECT at, at_ms, place, branch, task, account, proof, state, state_at FROM `{db}`.`work` WHERE {} ORDER BY at_ms DESC",
            if day.is_some() { "day = ?" } else { "state IN (?, 'unsaved')" }
        );
        self.conn()?
            .exec_map(sql, (day.unwrap_or("waiting"),), |(at, at_ms, place, branch, task, account, proof, state, state_at)| Work { at, at_ms, place, branch, task, account, proof, state, state_at })
            .map_err(down)
    }

    pub fn put_beat(&self, id: &str, day: &str, at_ms: i64, room: &str, visit: &str, beat: i64, card: &str) -> Result<(), String> {
        let db = self.house(id)?;
        self.conn()?.exec_drop(format!("REPLACE INTO `{db}`.`rooms` (day, at_ms, room, visit, beat, card) VALUES (?, ?, ?, ?, ?, ?)"), (day, at_ms, room, visit, beat, card)).map_err(down)
    }

    /// The visits of one room, the newest first: (visit, its beats, when it was last played).
    pub fn visits(&self, id: &str, room: &str) -> Result<Vec<(String, i64, i64)>, String> {
        let db = self.house(id)?;
        self.conn()?.exec(format!("SELECT visit, COUNT(*), MAX(at_ms) FROM `{db}`.`rooms` WHERE room = ? GROUP BY visit ORDER BY MAX(at_ms) DESC"), (room,)).map_err(down)
    }

    /// The beats of one day, over every room, in order: (when, visit, card).
    pub fn beats_of_day(&self, id: &str, day: &str) -> Result<Vec<(i64, String, String)>, String> {
        let db = self.house(id)?;
        self.conn()?.exec(format!("SELECT at_ms, visit, card FROM `{db}`.`rooms` WHERE day = ? ORDER BY at_ms, id LIMIT {DAY_MOST}"), (day,)).map_err(down)
    }

    /// The beats of one visit, in order.
    pub fn beats(&self, id: &str, room: &str, visit: &str) -> Result<Vec<(i64, String)>, String> {
        let db = self.house(id)?;
        self.conn()?.exec(format!("SELECT CAST(beat AS SIGNED), card FROM `{db}`.`rooms` WHERE room = ? AND visit = ? ORDER BY beat"), (room, visit)).map_err(down)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_brain_has_a_house_of_its_own_beside_the_memory() {
        let id = |k, m, p| house_id(k, m, p);
        assert_eq!(id("codex", "gpt-5", ""), "codex", "Codex keeps one house whatever the model");
        assert_eq!(id("provider", "deepseek-chat", "DeepSeek"), "deepseek_deepseek_chat");
        assert_eq!(id("engine", "Qwen4-35B-A3B", ""), "engine_qwen4_35b_a3b");
        assert_eq!(house_name("lyra_memorycoredb", "codex").unwrap(), "lyra_memorycoredb_dream_codex");
        for bad in ["", "co`dex", "../x", "Codex", "a b"] {
            assert!(house_name("lyra_memorycoredb", bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_long_name_is_cut_and_never_shared() {
        let long = |end: &str| format!("provider_{}_{end}", "x".repeat(60));
        let (a, b) = (house_name("lyra_memorycoredb", &long("a")).unwrap(), house_name("lyra_memorycoredb", &long("b")).unwrap());
        assert!(a.len() <= NAME_MOST && b.len() <= NAME_MOST && a != b, "{a} {b}");
        assert!(a.starts_with("lyra_memorycoredb_dream_"));
        assert!(house_name(&"n".repeat(60), "codex").is_err(), "a house never loses its prefix");
    }

    #[test]
    fn a_long_brain_is_known_by_its_listed_name() {
        let houses = Houses::new(Access::local(0, "lyra_memorycoredb".into(), String::new(), String::new()));
        let id = house_id("provider", &format!("vendor/{}", "very-long-model-".repeat(5)), "OpenRouter");
        let db = house_name("lyra_memorycoredb", &id).unwrap();
        let listed = &db[prefix("lyra_memorycoredb").len()..];
        assert_ne!(listed, id);
        assert!(houses.same_house(listed, &id) && houses.same_house("codex", "codex"));
        assert!(!houses.same_house(listed, &format!("{id}2")) && !houses.same_house("", ""));
    }

    #[test]
    fn the_right_covers_the_houses_and_never_the_memory() {
        assert_eq!(grant_pattern("lyra_memorycoredb"), "lyra\\_memorycoredb\\_dream\\_%");
        assert_eq!(user_of("castle_lyra"), "castle_lyra_dream");
    }

    #[test]
    fn a_house_holds_its_seven_tables_and_no_self_description() {
        let made = crate::memdb::statements(&SCHEMA.replace("{db}", "x"));
        let tables: Vec<&str> = made.iter().filter_map(|s| s.split('`').nth(3)).collect();
        assert_eq!(tables, ["self", "talk", "notes", "dream_diary", "log", "work", "rooms"]);
        assert!(!SCHEMA.to_lowercase().contains("personality varchar") && !SCHEMA.contains("DROP"));
    }

    #[test]
    fn a_memory_elsewhere_keeps_its_own_password_and_asks_for_its_own_admin() {
        let here = Access::local(3306, "lyra_memorycoredb".into(), "castle_lyra".into(), "p".into());
        let far = Access { host: "DB.example.com".into(), ..here.clone() };
        assert_eq!((kept_as(&here), kept_as(&far)), ("lyra_memorycoredb".to_string(), "lyra_memorycoredb@db.example.com:3306".to_string()));
        let mut settings = crate::settings::Settings { db_port: Some(3306), ..Default::default() };
        let knows = crate::db::knows;
        assert!(knows(&settings, true, &here) && !knows(&settings, true, &far));
        assert!(!knows(&settings, true, &Access { port: 3310, ..here.clone() }), "a container on this computer is not Castle's engine");
        assert!(!knows(&settings, false, &here), "nor is one on 3306 when no engine was ever installed");
        settings.db_external = true;
        assert!(knows(&settings, false, &here) && !own_engine(&settings, &here), "the member's own server: known, its admin login asked for");
        let house = house_name("Castle-DB", "codex").unwrap();
        assert!(house.starts_with("castle_db_") && house.ends_with("_dream_codex") && house != house_name("castle_db", "codex").unwrap(), "{house}");
    }

    /// Against a real server: CASTLE_TEST_DB="<port>:<admin>:<password>". Its databases and users are its own and go after.
    #[test]
    #[ignore]
    fn a_brain_lives_in_its_house_and_is_refused_at_the_memory() {
        let spec = std::env::var("CASTLE_TEST_DB").expect("set CASTLE_TEST_DB");
        let mut parts = spec.splitn(3, ':').map(str::to_string);
        let (port, admin, password) = (parts.next().unwrap().parse().unwrap(), parts.next().unwrap(), parts.next().unwrap_or_default());
        let memory = crate::memdb::provision(port, &admin, &password, &format!("Dream Test {}", std::process::id())).unwrap();
        let mut root = crate::memdb::connect_as(&memory, &admin, &password).unwrap();
        let access = provision(&mut root, &memory).unwrap();
        // the promise: no right on the memory, not even to look
        let mut dreamer = crate::memdb::connect_as(&memory, &access.user, &access.password).unwrap();
        for tried in [format!("SELECT COUNT(*) FROM `{}`.diary_entries", memory.name), format!("INSERT INTO `{}`.reminders (title, detail) VALUES ('x', 'x')", memory.name), "CREATE DATABASE some_other_db".to_string()] {
            assert!(dreamer.query_drop(&tried).is_err(), "refused: {tried}");
        }
        let houses = Houses::new(access.clone());
        let codex = Brain { id: "codex".into(), kind: "codex".into(), model: "gpt-5".into(), label: "Codex".into() };
        houses.ensure(&codex).unwrap();
        houses.ensure(&codex).unwrap();
        assert_eq!(houses.brains().unwrap(), vec![codex]);
        let line = |at_ms, who: &str, text: &str| TalkLine { at: "t".into(), at_ms, who: who.into(), model: "gpt-5".into(), text: text.into(), tokens_out: Some(5), ..Default::default() };
        houses.append("codex", "2026-12-25", &line(2, "companion", "hello 💜")).unwrap();
        houses.append("codex", "2026-12-25", &line(1, "member", "hi")).unwrap();
        houses.set_media("codex", 2, Some("v.mp3"), None).unwrap();
        let talk = houses.talk_of_day("codex", "2026-12-25").unwrap();
        assert_eq!(talk.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), ["hi", "hello 💜"]);
        assert_eq!((talk[1].voice.as_deref(), talk[1].picture.as_deref(), talk[1].tokens_out), (Some("v.mp3"), None, Some(5)));
        let entry = |text: &str| DiaryEntry { day: "2026-12-25".into(), written_at: "t".into(), entry: text.into(), words: 2 };
        houses.put_diary("codex", &entry("one")).unwrap();
        houses.put_diary("codex", &entry("two")).unwrap();
        assert_eq!(houses.diary("codex").unwrap(), vec![entry("two")]);
        houses.add_note("codex", &Note { day: "2026-12-24".into(), at_ms: 1, summary: "s".into() }).unwrap();
        assert_eq!((houses.notes_since("codex", "2026-12-20").unwrap().len(), houses.notes_since("codex", "2026-12-25").unwrap().len()), (1, 0));
        houses.log("codex", "2026-12-25", &LogRow { at: "t".into(), at_ms: 1, kind: "turn".into(), detail: "d".into() }).unwrap();
        assert_eq!(houses.log_of_day("codex", "2026-12-25").unwrap().len(), 1);
        let work = Work { at: "t".into(), at_ms: 1, place: "D:\\shop".into(), branch: "dream/codex/20261225-a".into(), task: "t".into(), account: "a".into(), proof: "p".into(), state: "waiting".into(), state_at: None };
        houses.put_work("codex", "2026-12-25", &work).unwrap();
        houses.put_work("codex", "2026-12-25", &Work { account: "b".into(), ..work.clone() }).unwrap();
        assert_eq!(houses.work("codex", None).unwrap(), vec![Work { account: "b".into(), ..work.clone() }]);
        houses.set_work_state("codex", &work.place, &work.branch, "dropped", "later").unwrap();
        assert!(houses.work("codex", None).unwrap().is_empty() && houses.work("codex", Some("2026-12-25")).unwrap()[0].state == "dropped");
        houses.put_beat("codex", "2026-12-25", 1, "story", "world-1", 1, "{}").unwrap();
        assert_eq!(houses.beats("codex", "story", "world-1").unwrap(), vec![(1, "{}".to_string())]);
        assert_eq!(houses.visits("codex", "story").unwrap(), vec![("world-1".to_string(), 1, 1)]);
        assert_eq!(houses.beats_of_day("codex", "2026-12-25").unwrap(), vec![(1, "world-1".to_string(), "{}".to_string())]);
        assert_eq!(houses.last_day_before("codex", "2026-12-28").unwrap().as_deref(), Some("2026-12-25"));
        assert_eq!(houses.last_day_before("codex", "2026-12-25").unwrap(), None);
        // the test's own things go
        for db in [house_name(&memory.name, "codex").unwrap(), memory.name.clone()] {
            root.query_drop(format!("DROP DATABASE IF EXISTS `{db}`")).unwrap();
        }
        for (user, host) in [(&memory.user, "localhost"), (&memory.user, "127.0.0.1"), (&access.user, "localhost"), (&access.user, "127.0.0.1")] {
            let _ = root.query_drop(format!("DROP USER IF EXISTS '{user}'@'{host}'"));
        }
    }
}
