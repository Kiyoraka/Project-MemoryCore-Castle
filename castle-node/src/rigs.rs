//! The rig key model (contract 1.4). A rig is a machine that holds a key; the node stores only the key's SHA-256.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use base64::Engine;
use rusqlite::{params, Connection, OptionalExtension};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::clock;

/// Who a request comes from. Put on the request once the key is accepted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rig {
    pub name: String,
    pub approver: bool,
}

/// One row of `rig list`.
#[derive(Debug, PartialEq, Eq)]
pub struct RigRow {
    pub name: String,
    pub approver: bool,
    pub created_utc: String,
    pub last_seen_utc: Option<String>,
    pub revoked_utc: Option<String>,
}

pub struct Rigs {
    db: Mutex<Connection>,
    /// "Last seen" is written at most once a minute per rig.
    seen: Mutex<HashMap<String, Instant>>,
}

const SEEN_EVERY: Duration = Duration::from_secs(60);

impl Rigs {
    pub fn open(path: &Path) -> Result<Rigs, String> {
        let db = Connection::open(path).map_err(|e| format!("The node's database could not be opened: {e}"))?;
        Self::with(db)
    }

    pub fn in_memory() -> Rigs {
        Self::with(Connection::open_in_memory().expect("sqlite in memory")).expect("schema")
    }

    fn with(db: Connection) -> Result<Rigs, String> {
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS rigs (
                 name          TEXT PRIMARY KEY,
                 key_hash      TEXT NOT NULL,
                 approver      INTEGER NOT NULL,
                 created_utc   TEXT NOT NULL,
                 last_seen_utc TEXT,
                 revoked_utc   TEXT
             );
             CREATE TABLE IF NOT EXISTS pair_codes (
                 code_hash    TEXT NOT NULL,
                 expires_unix INTEGER NOT NULL,
                 tries        INTEGER NOT NULL
             );",
        )
        .map_err(|e| format!("The node's database could not be prepared: {e}"))?;
        Ok(Rigs { db: Mutex::new(db), seen: Mutex::new(HashMap::new()) })
    }

    /// Makes a rig and returns its key. The key is shown this once; only its hash is kept.
    pub fn add(&self, name: &str, approver: bool) -> Result<String, String> {
        if !valid_name(name) {
            return Err("A rig's name is 1 to 40 letters, digits or dashes.".to_string());
        }
        let db = self.db.lock().unwrap();
        let taken: Option<String> = db
            .query_row("SELECT name FROM rigs WHERE name = ?1", params![name], |r| r.get(0))
            .optional()
            .map_err(|e| e.to_string())?;
        if taken.is_some() {
            return Err(format!("There has been a rig named {name} on this node already. A name can be used once, even after it is revoked."));
        }
        insert(&db, name, approver)
    }

    /// Makes a pairing code and ends any code made before: one code lives at a time. The code is shown
    /// once (`ABCD-EFGH`); only its hash is kept. -> (code as shown, when it ends in Unix seconds)
    pub fn new_pair_code(&self) -> Result<(String, i64), String> {
        let code = new_code()?;
        let ends = unix_now() + PAIR_LIFETIME_SECS;
        let db = self.db.lock().unwrap();
        db.execute("DELETE FROM pair_codes", []).map_err(|e| e.to_string())?;
        db.execute("INSERT INTO pair_codes (code_hash, expires_unix, tries) VALUES (?1, ?2, 0)", params![hash_of(&code), ends])
            .map_err(|e| e.to_string())?;
        Ok((format!("{}-{}", &code[..4], &code[4..]), ends))
    }

    /// Trades a living pairing code for a new rig and its key. The first rig paired while the node has no
    /// approver (in its table, or configured in node.json: `main_configured`) becomes the approver: that is
    /// the member's main Castle. Later ones are plain until an approver raises them. A wrong code counts a
    /// try; the fifth wrong try, or the code's end, ends it. A refused name leaves the code alive.
    pub fn pair(&self, code: &str, name: &str, main_configured: bool) -> Result<Paired, PairRefused> {
        if !valid_name(name) {
            return Err(PairRefused::BadName);
        }
        let presented = hash_of(&normal_code(code));
        let db = self.db.lock().unwrap();
        let fail = |_| PairRefused::Failed;
        let row: Option<(String, i64, i64)> = db
            .query_row("SELECT code_hash, expires_unix, tries FROM pair_codes LIMIT 1", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .optional()
            .map_err(fail)?;
        let Some((hash, ends, tries)) = row else { return Err(PairRefused::Code) };
        if ends <= unix_now() || tries >= PAIR_TRIES {
            db.execute("DELETE FROM pair_codes", []).map_err(fail)?;
            return Err(PairRefused::Code);
        }
        if !same(&presented, &hash) {
            if tries + 1 >= PAIR_TRIES {
                db.execute("DELETE FROM pair_codes", []).map_err(fail)?;
            } else {
                db.execute("UPDATE pair_codes SET tries = tries + 1", []).map_err(fail)?;
            }
            return Err(PairRefused::Code);
        }
        let taken: bool = db.query_row("SELECT EXISTS(SELECT 1 FROM rigs WHERE name = ?1)", params![name], |r| r.get(0)).map_err(fail)?;
        if taken {
            return Err(PairRefused::NameTaken);
        }
        let has_main: bool = main_configured
            || db
                .query_row("SELECT EXISTS(SELECT 1 FROM rigs WHERE approver = 1 AND revoked_utc IS NULL)", [], |r| r.get(0))
                .map_err(fail)?;
        let key = insert(&db, name, !has_main).map_err(|_| PairRefused::Failed)?;
        db.execute("DELETE FROM pair_codes", []).map_err(fail)?;
        Ok(Paired { name: name.to_string(), key, approver: !has_main })
    }

    /// An approver raises another rig to approver. False when there is no such living rig.
    pub fn make_approver(&self, name: &str) -> Result<bool, String> {
        let db = self.db.lock().unwrap();
        let n = db
            .execute("UPDATE rigs SET approver = 1 WHERE name = ?1 AND revoked_utc IS NULL", params![name])
            .map_err(|e| e.to_string())?;
        Ok(n > 0)
    }

    pub fn list(&self) -> Result<Vec<RigRow>, String> {
        let db = self.db.lock().unwrap();
        let mut q = db
            .prepare("SELECT name, approver, created_utc, last_seen_utc, revoked_utc FROM rigs ORDER BY created_utc, name")
            .map_err(|e| e.to_string())?;
        let rows = q
            .query_map([], |r| {
                Ok(RigRow { name: r.get(0)?, approver: r.get(1)?, created_utc: r.get(2)?, last_seen_utc: r.get(3)?, revoked_utc: r.get(4)? })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    /// Revokes the rig; the row stays. False when there is no such rig or it was revoked before.
    pub fn remove(&self, name: &str) -> Result<bool, String> {
        let db = self.db.lock().unwrap();
        let n = db
            .execute("UPDATE rigs SET revoked_utc = ?2 WHERE name = ?1 AND revoked_utc IS NULL", params![name, clock::now()])
            .map_err(|e| e.to_string())?;
        Ok(n > 0)
    }

    /// The rig a presented key belongs to: every non-revoked rig of the table first, then the configured hashes
    /// (named rig-1, rig-2, ... by position). Each comparison takes the same time whether it matches or not.
    pub fn find(&self, key: &str, configured: &[String], configured_approve: bool) -> Option<Rig> {
        let presented = hash_of(key);
        let mut found: Option<Rig> = None;
        {
            let db = self.db.lock().unwrap();
            let mut q = db.prepare("SELECT name, key_hash, approver FROM rigs WHERE revoked_utc IS NULL").ok()?;
            let rows = q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, bool>(2)?))).ok()?;
            for (name, hash, approver) in rows.flatten() {
                if same(&presented, &hash) && found.is_none() {
                    found = Some(Rig { name, approver });
                }
            }
        }
        if found.is_none() {
            for (i, hash) in configured.iter().enumerate() {
                if same(&presented, &hash.trim().to_ascii_lowercase()) && found.is_none() {
                    found = Some(Rig { name: format!("rig-{}", i + 1), approver: configured_approve });
                }
            }
            return found; // a configured rig has no row to stamp
        }
        let rig = found?;
        self.touch(&rig.name);
        Some(rig)
    }

    fn touch(&self, name: &str) {
        let now = Instant::now();
        {
            let mut seen = self.seen.lock().unwrap();
            if seen.get(name).is_some_and(|at| now.duration_since(*at) < SEEN_EVERY) {
                return;
            }
            seen.insert(name.to_string(), now);
        }
        let db = self.db.lock().unwrap();
        let _ = db.execute("UPDATE rigs SET last_seen_utc = ?2 WHERE name = ?1", params![name, clock::now()]);
    }
}

/// How long a pairing code lives, in seconds, and how many wrong tries end it.
pub const PAIR_LIFETIME_SECS: i64 = 600;
pub const PAIR_TRIES: i64 = 5;
/// Letters and digits a person cannot mix up when reading them off a screen: no 0/O, 1/I/L.
const PAIR_LETTERS: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";

/// A rig made by pairing, with its key shown this once.
#[derive(Debug)]
pub struct Paired {
    pub name: String,
    pub key: String,
    pub approver: bool,
}

/// Why a pairing was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum PairRefused {
    /// No living code, a wrong one, an ended one: all look the same to the caller.
    Code,
    BadName,
    NameTaken,
    Failed,
}

fn insert(db: &Connection, name: &str, approver: bool) -> Result<String, String> {
    let key = new_key()?;
    db.execute(
        "INSERT INTO rigs (name, key_hash, approver, created_utc) VALUES (?1, ?2, ?3, ?4)",
        params![name, hash_of(&key), approver, clock::now()],
    )
    .map_err(|e| e.to_string())?;
    Ok(key)
}

/// Eight letters from `PAIR_LETTERS` (about 40 bits), drawn without bias.
fn new_code() -> Result<String, String> {
    let limit = (256 / PAIR_LETTERS.len() * PAIR_LETTERS.len()) as u8;
    let mut code = String::with_capacity(8);
    while code.len() < 8 {
        let mut bytes = [0u8; 16];
        getrandom::getrandom(&mut bytes).map_err(|e| format!("This computer gave no random bytes for a code: {e}"))?;
        for b in bytes {
            if b < limit && code.len() < 8 {
                code.push(PAIR_LETTERS[b as usize % PAIR_LETTERS.len()] as char);
            }
        }
    }
    Ok(code)
}

/// A code as typed: letter case, spaces and dashes do not matter.
pub fn normal_code(typed: &str) -> String {
    typed.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_uppercase()).collect()
}

fn unix_now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// `^[A-Za-z0-9-]{1,40}$`
pub fn valid_name(name: &str) -> bool {
    (1..=40).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// 32 random bytes as base64url without padding: 43 characters.
fn new_key() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes).map_err(|e| format!("This computer gave no random bytes for a key: {e}"))?;
    Ok(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes))
}

/// Lower-case SHA-256 hex of the key's UTF-8 text.
pub fn hash_of(key: &str) -> String {
    let digest = Sha256::digest(key.as_bytes());
    let mut hex = String::with_capacity(64);
    for b in digest {
        hex.push_str(&format!("{b:02x}"));
    }
    hex
}

fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && bool::from(a.as_bytes().ct_eq(b.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_43_base64url_characters_and_is_found_again() {
        let rigs = Rigs::in_memory();
        let key = rigs.add("home-rig", true).unwrap();
        assert_eq!(key.len(), 43);
        assert!(key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'));
        assert_eq!(rigs.find(&key, &[], false), Some(Rig { name: "home-rig".into(), approver: true }));
        assert_eq!(rigs.find("not-the-key", &[], false), None);
    }

    #[test]
    fn only_the_hash_is_stored() {
        let rigs = Rigs::in_memory();
        let key = rigs.add("laptop", false).unwrap();
        let db = rigs.db.lock().unwrap();
        let stored: String = db.query_row("SELECT key_hash FROM rigs", [], |r| r.get(0)).unwrap();
        assert_eq!(stored, hash_of(&key));
        assert_ne!(stored, key);
        assert_eq!(hash_of("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn a_name_follows_the_rule_and_is_used_once_even_after_revoking() {
        let rigs = Rigs::in_memory();
        assert!(rigs.add("", false).is_err());
        assert!(rigs.add("has space", false).is_err());
        assert!(rigs.add(&"a".repeat(41), false).is_err());
        assert!(rigs.add(&"a".repeat(40), false).is_ok());
        rigs.add("home-server", false).unwrap();
        assert!(rigs.remove("home-server").unwrap());
        assert!(rigs.add("home-server", false).unwrap_err().contains("can be used once"));
    }

    #[test]
    fn a_revoked_rig_is_refused_at_once_and_its_row_stays() {
        let rigs = Rigs::in_memory();
        let key = rigs.add("office", false).unwrap();
        assert!(rigs.find(&key, &[], false).is_some());
        assert!(rigs.remove("office").unwrap());
        assert!(!rigs.remove("office").unwrap());
        assert_eq!(rigs.find(&key, &[], false), None);
        let rows = rigs.list().unwrap();
        assert_eq!(rows.len(), 1);
        assert!(rows[0].revoked_utc.is_some());
    }

    #[test]
    fn a_configured_hash_is_a_rig_named_by_its_place_and_a_table_rig_wins() {
        let rigs = Rigs::in_memory();
        let configured = vec![hash_of("first"), hash_of("second").to_ascii_uppercase()];
        assert_eq!(rigs.find("second", &configured, false), Some(Rig { name: "rig-2".into(), approver: false }));
        assert_eq!(rigs.find("first", &configured, true), Some(Rig { name: "rig-1".into(), approver: true }));
        let key = rigs.add("table", false).unwrap();
        let both = vec![hash_of(&key)];
        assert_eq!(rigs.find(&key, &both, true), Some(Rig { name: "table".into(), approver: false }));
    }

    fn code_of(shown: &str) -> String {
        normal_code(shown)
    }

    #[test]
    fn a_code_is_eight_plain_letters_shown_in_two_halves() {
        let rigs = Rigs::in_memory();
        let (shown, ends) = rigs.new_pair_code().unwrap();
        assert_eq!(shown.len(), 9);
        assert_eq!(&shown[4..5], "-");
        assert!(code_of(&shown).bytes().all(|b| PAIR_LETTERS.contains(&b)));
        assert!(ends > unix_now() + PAIR_LIFETIME_SECS - 5);
        let db = rigs.db.lock().unwrap();
        let stored: String = db.query_row("SELECT code_hash FROM pair_codes", [], |r| r.get(0)).unwrap();
        assert_eq!(stored, hash_of(&code_of(&shown)), "only the hash is kept");
    }

    #[test]
    fn the_first_castle_to_pair_is_the_main_one_and_later_ones_are_plain() {
        let rigs = Rigs::in_memory();
        let (code, _) = rigs.new_pair_code().unwrap();
        let main = rigs.pair(&code.to_ascii_lowercase().replace('-', " "), "castle-home", false).unwrap();
        assert!(main.approver);
        assert_eq!(rigs.find(&main.key, &[], false), Some(Rig { name: "castle-home".into(), approver: true }));
        assert_eq!(rigs.pair(&code, "castle-again", false).unwrap_err(), PairRefused::Code, "a code is used once");

        let (code, _) = rigs.new_pair_code().unwrap();
        let second = rigs.pair(&code, "castle-laptop", false).unwrap();
        assert!(!second.approver);
        assert!(rigs.make_approver("castle-laptop").unwrap());
        assert!(rigs.find(&second.key, &[], false).unwrap().approver);
        assert!(!rigs.make_approver("nobody").unwrap());
    }

    #[test]
    fn a_main_castle_in_node_json_or_a_revoked_main_decides_who_becomes_main() {
        let rigs = Rigs::in_memory();
        let (code, _) = rigs.new_pair_code().unwrap();
        assert!(!rigs.pair(&code, "after-configured", true).unwrap().approver);

        let rigs = Rigs::in_memory();
        rigs.add("old-main", true).unwrap();
        rigs.remove("old-main").unwrap();
        let (code, _) = rigs.new_pair_code().unwrap();
        assert!(rigs.pair(&code, "new-main", false).unwrap().approver, "a revoked main is no main");
    }

    #[test]
    fn five_wrong_tries_end_the_code_and_a_new_code_ends_the_old() {
        let rigs = Rigs::in_memory();
        let (code, _) = rigs.new_pair_code().unwrap();
        for _ in 0..PAIR_TRIES {
            assert_eq!(rigs.pair("WRNG-CODE", "guess", false).unwrap_err(), PairRefused::Code);
        }
        assert_eq!(rigs.pair(&code, "late", false).unwrap_err(), PairRefused::Code);

        let (old, _) = rigs.new_pair_code().unwrap();
        let (new, _) = rigs.new_pair_code().unwrap();
        assert_eq!(rigs.pair(&old, "old", false).unwrap_err(), PairRefused::Code);
        assert!(rigs.pair(&new, "new", false).is_ok());
        assert_eq!(rigs.pair(&new, "x", false).unwrap_err(), PairRefused::Code, "no code is left");
    }

    #[test]
    fn an_ended_code_is_refused() {
        let rigs = Rigs::in_memory();
        let (code, _) = rigs.new_pair_code().unwrap();
        rigs.db.lock().unwrap().execute("UPDATE pair_codes SET expires_unix = 1", []).unwrap();
        assert_eq!(rigs.pair(&code, "late", false).unwrap_err(), PairRefused::Code);
    }

    #[test]
    fn a_bad_or_used_name_is_refused_and_the_code_stays_alive() {
        let rigs = Rigs::in_memory();
        rigs.add("taken", false).unwrap();
        let (code, _) = rigs.new_pair_code().unwrap();
        assert_eq!(rigs.pair(&code, "has space", false).unwrap_err(), PairRefused::BadName);
        assert_eq!(rigs.pair(&code, "taken", false).unwrap_err(), PairRefused::NameTaken);
        assert!(rigs.pair(&code, "free", false).is_ok());
    }

    #[test]
    fn last_seen_is_written_on_the_first_use() {
        let rigs = Rigs::in_memory();
        let key = rigs.add("seen", false).unwrap();
        assert!(rigs.list().unwrap()[0].last_seen_utc.is_none());
        rigs.find(&key, &[], false);
        assert!(rigs.list().unwrap()[0].last_seen_utc.is_some());
    }
}
