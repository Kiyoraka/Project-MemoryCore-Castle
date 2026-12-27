//! The memory on the node (contract 5): items unique by (kind, key), the import from home, and the outbox
//! that carries a session's saves home. A save on the node never overwrites home: it waits in the outbox,
//! and until a rig acks it the node's version of that item stays through an import.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::clock;

/// Exactly these ten kinds; anything else is refused.
pub const KINDS: [&str; 10] = ["file", "session-section", "diary", "project", "task", "reminder", "library", "auto-memory", "skill", "agent"];
pub const MAX_SOURCE: usize = 200;
/// The member's decrees as home sends them, a "file". Read here, never changed here.
pub const DECREES_KEY: &str = "castle/decrees.md";
pub const OUTBOX_TAKE_DEFAULT: i64 = 200;
pub const OUTBOX_TAKE_MAX: i64 = 500;
/// One outbox page holds at most this much content, but always at least one row.
pub const OUTBOX_PAGE_BYTES: usize = 8 * 1024 * 1024;

pub fn is_kind(kind: &str) -> bool {
    KINDS.contains(&kind)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub kind: String,
    pub key: String,
    pub title: String,
    pub content: String,
    pub position: i64,
    pub updated_utc: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ImportOutcome {
    Invalid(String),
    /// The import would remove more than half of the items there now; nothing changed.
    TooManyRemoved { removed: usize, current: usize },
    /// The read-back differed in this kind; nothing changed.
    Mismatch(String),
    Imported { counts: BTreeMap<String, i64>, hash: String, kept_local: Vec<(String, String)> },
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub last_import_utc: Option<String>,
    pub last_import_source: Option<String>,
    /// All ten kinds, in the contract's order, 0 when none.
    pub counts: serde_json::Map<String, Value>,
    pub outbox_pending: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutboxRow {
    pub seq: i64,
    pub kind: String,
    pub key: String,
    pub title: String,
    pub content: String,
    pub written_at_utc: String,
}

pub struct Memory {
    db: Mutex<Connection>,
}

type Sent = (String, String, String, String, i64);

impl Memory {
    pub fn open(path: &Path) -> Result<Memory, String> {
        let db = Connection::open(path).map_err(|e| format!("The node's database could not be opened: {e}"))?;
        // The memory command opens the same file beside the running node; each waits for the other.
        db.busy_timeout(Duration::from_secs(10)).map_err(|e| e.to_string())?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS memory_items (
                 id          INTEGER PRIMARY KEY,
                 kind        TEXT NOT NULL,
                 key         TEXT NOT NULL,
                 title       TEXT NOT NULL,
                 content     TEXT NOT NULL,
                 position    INTEGER NOT NULL,
                 updated_utc TEXT NOT NULL,
                 UNIQUE (kind, key)
             );
             CREATE TABLE IF NOT EXISTS memory_outbox (
                 seq         INTEGER PRIMARY KEY AUTOINCREMENT,
                 kind        TEXT NOT NULL,
                 key         TEXT NOT NULL,
                 title       TEXT NOT NULL,
                 content     TEXT NOT NULL,
                 written_utc TEXT NOT NULL,
                 acked_utc   TEXT
             );
             CREATE TABLE IF NOT EXISTS memory_state (
                 id                 INTEGER PRIMARY KEY,
                 last_import_utc    TEXT,
                 last_import_source TEXT,
                 last_import_hash   TEXT
             );",
        )
        .map_err(|e| format!("The node's database could not be prepared: {e}"))?;
        Ok(Memory { db: Mutex::new(db) })
    }

    pub fn get(&self, kind: &str, key: &str) -> Result<Option<Item>, String> {
        self.db
            .lock()
            .unwrap()
            .query_row(
                "SELECT kind, key, title, content, position, updated_utc FROM memory_items WHERE kind = ?1 AND key = ?2",
                params![kind, key],
                item_of,
            )
            .optional()
            .map_err(text)
    }

    /// Every item of one kind, by position then key.
    pub fn list(&self, kind: &str) -> Result<Vec<Item>, String> {
        let db = self.db.lock().unwrap();
        let mut query = db.prepare("SELECT kind, key, title, content, position, updated_utc FROM memory_items WHERE kind = ?1").map_err(text)?;
        let mut items: Vec<Item> = query.query_map(params![kind], item_of).map_err(text)?.collect::<Result<_, _>>().map_err(text)?;
        items.sort_by(|a, b| a.position.cmp(&b.position).then_with(|| ordinal(&a.key).cmp(&ordinal(&b.key))));
        Ok(items)
    }

    /// All items, kind by kind in the contract's order.
    pub fn all(&self) -> Result<Vec<Item>, String> {
        let mut out = Vec::new();
        for kind in KINDS {
            out.extend(self.list(kind)?);
        }
        Ok(out)
    }

    /// A session's save: the item is written and a row is added to the outbox, in one transaction.
    pub fn save_from_session(&self, kind: &str, key: &str, title: &str, content: &str) -> Result<(), String> {
        if !is_kind(kind) {
            return Err("Unknown memory kind.".into());
        }
        if key.is_empty() {
            return Err("A memory item needs a key.".into());
        }
        if kind == "file" && crate::wake::normal(key) == DECREES_KEY {
            return Err("These are your person's decrees. You can read them here; only your person changes them, in their Castle.".into());
        }
        let now = clock::now();
        let mut db = self.db.lock().unwrap();
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(text)?;
        let known: Option<i64> = tx.query_row("SELECT id FROM memory_items WHERE kind = ?1 AND key = ?2", params![kind, key], |r| r.get(0)).optional().map_err(text)?;
        match known {
            Some(id) => {
                tx.execute("UPDATE memory_items SET title = ?1, content = ?2, updated_utc = ?3 WHERE id = ?4", params![title, content, now, id]).map_err(text)?;
            }
            None => {
                let last: Option<i64> = tx.query_row("SELECT MAX(position) FROM memory_items WHERE kind = ?1", params![kind], |r| r.get(0)).map_err(text)?;
                tx.execute(
                    "INSERT INTO memory_items (kind, key, title, content, position, updated_utc) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![kind, key, title, content, last.unwrap_or(-1) + 1, now],
                )
                .map_err(text)?;
            }
        }
        tx.execute("INSERT INTO memory_outbox (kind, key, title, content, written_utc) VALUES (?1, ?2, ?3, ?4, ?5)", params![kind, key, title, content, now])
            .map_err(text)?;
        tx.commit().map_err(text)
    }

    /// Replaces the memory with an export document (5.2): one transaction, read back, compare; any difference
    /// rolls everything back. Never writes the outbox.
    pub fn import(&self, body: &[u8], replace_all: bool) -> Result<ImportOutcome, String> {
        let (source, sent) = match read_document(body) {
            Ok(document) => document,
            Err(error) => return Ok(ImportOutcome::Invalid(error)),
        };
        let now = clock::now();
        let mut db = self.db.lock().unwrap();
        // The write lock from the start: a session's save cannot land between reading the outbox and replacing the items.
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(text)?;

        let pending: HashSet<(String, String)> = pairs(&tx, "SELECT DISTINCT kind, key FROM memory_outbox WHERE acked_utc IS NULL")?.into_iter().collect();
        let current = pairs(&tx, "SELECT kind, key FROM memory_items")?;
        // What the node wrote and no rig has taken yet stays as the node has it.
        let mut kept_local: Vec<(String, String)> = current.iter().filter(|p| pending.contains(*p)).cloned().collect();
        let kept: HashSet<&(String, String)> = kept_local.iter().collect();

        if !replace_all && !current.is_empty() {
            let incoming: HashSet<(&str, &str)> = sent.iter().map(|i| (i.0.as_str(), i.1.as_str())).collect();
            let removed = current.iter().filter(|p| !kept.contains(*p) && !incoming.contains(&(p.0.as_str(), p.1.as_str()))).count();
            if removed * 2 > current.len() {
                return Ok(ImportOutcome::TooManyRemoved { removed, current: current.len() });
            }
        }

        for (kind, key) in current.iter().filter(|p| !kept.contains(*p)) {
            tx.execute("DELETE FROM memory_items WHERE kind = ?1 AND key = ?2", params![kind, key]).map_err(text)?;
        }
        let to_write: Vec<&Sent> = sent.iter().filter(|i| !kept.contains(&(i.0.clone(), i.1.clone()))).collect();
        {
            let mut insert = tx
                .prepare("INSERT INTO memory_items (kind, key, title, content, position, updated_utc) VALUES (?1, ?2, ?3, ?4, ?5, ?6)")
                .map_err(text)?;
            for (kind, key, title, content, position) in to_write.iter().copied() {
                insert.execute(params![kind, key, title, content, position, now]).map_err(text)?;
            }
        }

        // Read back and compare, kind by kind, by count and by hash.
        let read_back: Vec<Sent> = {
            let mut query = tx.prepare("SELECT kind, key, title, content, position FROM memory_items").map_err(text)?;
            let rows = query.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))).map_err(text)?;
            rows.collect::<Result<Vec<Sent>, _>>().map_err(text)?.into_iter().filter(|i| !kept.contains(&(i.0.clone(), i.1.clone()))).collect()
        };
        for kind in KINDS {
            let wrote: Vec<&Sent> = to_write.iter().copied().filter(|i| i.0 == kind).collect();
            let got: Vec<&Sent> = read_back.iter().filter(|i| i.0 == kind).collect();
            if wrote.len() != got.len() || hash_of(&wrote) != hash_of(&got) {
                return Ok(ImportOutcome::Mismatch(kind.to_string())); // the transaction is dropped: rolled back
            }
        }

        let hash = hash_of(&to_write);
        tx.execute(
            "INSERT INTO memory_state (id, last_import_utc, last_import_source, last_import_hash) VALUES (1, ?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET last_import_utc = excluded.last_import_utc, last_import_source = excluded.last_import_source,
                 last_import_hash = excluded.last_import_hash",
            params![now, source, hash],
        )
        .map_err(text)?;
        let mut counts = BTreeMap::new();
        for item in &sent {
            *counts.entry(item.0.clone()).or_insert(0) += 1;
        }
        drop(to_write);
        drop(kept);
        tx.commit().map_err(text)?;
        kept_local.sort_by(|a, b| ordinal(&a.0).cmp(&ordinal(&b.0)).then_with(|| ordinal(&a.1).cmp(&ordinal(&b.1))));
        Ok(ImportOutcome::Imported { counts, hash, kept_local })
    }

    pub fn last_import_utc(&self) -> Option<String> {
        self.db.lock().unwrap().query_row("SELECT last_import_utc FROM memory_state WHERE id = 1", [], |r| r.get(0)).optional().ok().flatten().flatten()
    }

    pub fn status(&self) -> Result<Status, String> {
        let db = self.db.lock().unwrap();
        let state: Option<(Option<String>, Option<String>)> =
            db.query_row("SELECT last_import_utc, last_import_source FROM memory_state WHERE id = 1", [], |r| Ok((r.get(0)?, r.get(1)?))).optional().map_err(text)?;
        let mut counts = serde_json::Map::new();
        for kind in KINDS {
            let n: i64 = db.query_row("SELECT COUNT(*) FROM memory_items WHERE kind = ?1", params![kind], |r| r.get(0)).map_err(text)?;
            counts.insert(kind.to_string(), n.into());
        }
        let outbox_pending: i64 = db.query_row("SELECT COUNT(*) FROM memory_outbox WHERE acked_utc IS NULL", [], |r| r.get(0)).map_err(text)?;
        let (last_import_utc, last_import_source) = state.unwrap_or((None, None));
        Ok(Status { last_import_utc, last_import_source, counts, outbox_pending })
    }

    /// The rows no rig has acked, by `seq`, after `after`, at most `take` and at most 8 MB of content.
    pub fn outbox(&self, after: i64, take: i64) -> Result<Vec<OutboxRow>, String> {
        let db = self.db.lock().unwrap();
        let mut query = db
            .prepare("SELECT seq, kind, key, title, content, written_utc FROM memory_outbox WHERE acked_utc IS NULL AND seq > ?1 ORDER BY seq LIMIT ?2")
            .map_err(text)?;
        let rows = query
            .query_map(params![after, take], |r| {
                Ok(OutboxRow { seq: r.get(0)?, kind: r.get(1)?, key: r.get(2)?, title: r.get(3)?, content: r.get(4)?, written_at_utc: r.get(5)? })
            })
            .map_err(text)?;
        let (mut page, mut bytes) = (Vec::new(), 0usize);
        for row in rows {
            let row = row.map_err(text)?;
            if !page.is_empty() && bytes + row.content.len() > OUTBOX_PAGE_BYTES {
                break;
            }
            bytes += row.content.len();
            page.push(row);
        }
        Ok(page)
    }

    /// Marks every un-acked row up to `up_to` as acked. Rows are never deleted. Returns how many were marked.
    pub fn ack(&self, up_to: i64) -> Result<usize, String> {
        self.db
            .lock()
            .unwrap()
            .execute("UPDATE memory_outbox SET acked_utc = ?1 WHERE acked_utc IS NULL AND seq <= ?2", params![clock::now(), up_to])
            .map_err(text)
    }
}

fn text(e: rusqlite::Error) -> String {
    e.to_string()
}

fn item_of(r: &rusqlite::Row) -> rusqlite::Result<Item> {
    Ok(Item { kind: r.get(0)?, key: r.get(1)?, title: r.get(2)?, content: r.get(3)?, position: r.get(4)?, updated_utc: r.get(5)? })
}

fn pairs(db: &Connection, sql: &str) -> Result<Vec<(String, String)>, String> {
    let mut query = db.prepare(sql).map_err(text)?;
    let rows = query.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(text)?;
    rows.collect::<Result<_, _>>().map_err(text)
}

/// Ordinal order: by UTF-16 code unit (as .NET's ordinal compare, so a hash matches the one Castle's other node made).
fn ordinal(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// The export document (version 1) as `(source, items)`, or the contract's words for what is wrong with it.
fn read_document(body: &[u8]) -> Result<(Option<String>, Vec<Sent>), String> {
    const UNREADABLE: &str = "The body is not a readable export document.";
    let document: Value = serde_json::from_slice(body).map_err(|_| UNREADABLE.to_string())?;
    let object = match &document {
        Value::Null => return Err("The body must be an export document.".into()),
        Value::Object(o) => o,
        _ => return Err(UNREADABLE.into()),
    };
    // Property names match without regard to case (1.6).
    fn field<'a>(o: &'a serde_json::Map<String, Value>, name: &str) -> &'a Value {
        o.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v).unwrap_or(&Value::Null)
    }
    let words = |v: &Value| match v {
        Value::Null => Ok(None),
        Value::String(s) => Ok(Some(s.clone())),
        _ => Err(UNREADABLE.to_string()),
    };
    let number = |v: &Value| match v {
        Value::Null => Ok(0),
        Value::Number(n) => n.as_i64().filter(|n| i32::try_from(*n).is_ok()).ok_or_else(|| UNREADABLE.to_string()),
        _ => Err(UNREADABLE.to_string()),
    };
    if number(field(object, "version"))? != 1 {
        return Err("Only export version 1 is understood.".into());
    }
    words(field(object, "exportedAtUtc"))?; // read, not used
    let source = words(field(object, "source"))?;
    if source.as_ref().is_some_and(|s| s.encode_utf16().count() > MAX_SOURCE) {
        return Err(format!("The source may be at most {MAX_SOURCE} characters."));
    }
    let items = match field(object, "items") {
        Value::Null => return Err("The document has no items list.".into()),
        Value::Array(a) => a,
        _ => return Err(UNREADABLE.into()),
    };
    // Every item must be readable before any is judged, as a document that cannot be read is refused whole.
    let mut read = Vec::new();
    for item in items {
        read.push(match item {
            Value::Null => None,
            Value::Object(o) => Some((words(field(o, "kind"))?, words(field(o, "key"))?, words(field(o, "title"))?, words(field(o, "content"))?, number(field(o, "position"))?)),
            _ => return Err(UNREADABLE.into()),
        });
    }
    let mut seen = HashSet::new();
    let mut sent = Vec::new();
    for (n, item) in read.into_iter().enumerate() {
        let Some((kind, key, title, content, position)) = item else { return Err(format!("Item {n} is empty.")) };
        let Some(kind) = kind.filter(|k| !k.is_empty()) else { return Err(format!("Item {n} has no kind.")) };
        if !is_kind(&kind) {
            return Err(format!("Item {n} has an unknown kind."));
        }
        let Some(key) = key.filter(|k| !k.is_empty()) else { return Err(format!("Item {n} has no key.")) };
        let Some(content) = content else { return Err(format!("Item {n} has no content.")) };
        if !seen.insert((kind.clone(), key.clone())) {
            return Err(format!("Item {n} repeats a kind and key already in the document."));
        }
        sent.push((kind, key, title.unwrap_or_default(), content, position));
    }
    Ok((source, sent))
}

/// The contract's hash (5.2): items by kind then key; each text as its UTF-8 length (8 bytes, little-endian)
/// and its bytes; the position as 8 bytes, little-endian; SHA-256 as lower-case hex.
pub fn hash_of(items: &[&Sent]) -> String {
    let mut ordered: Vec<&Sent> = items.to_vec();
    ordered.sort_by(|a, b| ordinal(&a.0).cmp(&ordinal(&b.0)).then_with(|| ordinal(&a.1).cmp(&ordinal(&b.1))));
    let mut hash = Sha256::new();
    for (kind, key, title, content, position) in ordered {
        for field in [kind, key, title, content] {
            hash.update((field.len() as i64).to_le_bytes());
            hash.update(field.as_bytes());
        }
        hash.update(position.to_le_bytes());
    }
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn memory() -> (Memory, std::path::PathBuf) {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!("castle-node-memory-{}-{n}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        (Memory::open(&path).unwrap(), path)
    }

    fn document(items: Value) -> Vec<u8> {
        json!({ "version": 1, "exportedAtUtc": "2026-12-14T01:09:58+00:00", "source": "home-rig", "items": items }).to_string().into_bytes()
    }

    fn item(kind: &str, key: &str, content: &str) -> Value {
        json!({ "kind": kind, "key": key, "title": "T", "content": content, "position": 0 })
    }

    #[test]
    fn the_hash_is_the_contracts() {
        // Worked by hand from 5.2 for one item: kind "file", key "a", title "", content "x", position 2.
        let one: Sent = ("file".into(), "a".into(), "".into(), "x".into(), 2);
        let mut bytes = Vec::new();
        for field in ["file", "a", "", "x"] {
            bytes.extend((field.len() as i64).to_le_bytes());
            bytes.extend(field.as_bytes());
        }
        bytes.extend(2i64.to_le_bytes());
        let expected: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(hash_of(&[&one]), expected);
        // The order given does not matter; the items are ordered by kind then key.
        let two: Sent = ("diary".into(), "b".into(), "".into(), "y".into(), 0);
        assert_eq!(hash_of(&[&one, &two]), hash_of(&[&two, &one]));
        assert_ne!(hash_of(&[&one, &two]), hash_of(&[&one]));
    }

    #[test]
    fn an_import_replaces_everything_and_reports_counts_and_hash() {
        let (m, path) = memory();
        let done = m.import(&document(json!([item("file", "main/core.md", "core"), item("diary", "2026-12-13", "page"), item("file", "b.md", "b")])), false).unwrap();
        let ImportOutcome::Imported { counts, hash, kept_local } = done else { panic!("{done:?}") };
        assert_eq!(counts, BTreeMap::from([("diary".to_string(), 1), ("file".to_string(), 2)]));
        assert_eq!(hash.len(), 64);
        assert!(kept_local.is_empty());
        assert_eq!(m.get("file", "main/core.md").unwrap().unwrap().content, "core");

        // A second import is a full replace, not a merge.
        m.import(&document(json!([item("file", "main/core.md", "core 2"), item("file", "b.md", "b")])), false).unwrap();
        assert_eq!(m.get("file", "main/core.md").unwrap().unwrap().content, "core 2");
        assert!(m.get("diary", "2026-12-13").unwrap().is_none());
        let status = m.status().unwrap();
        assert_eq!((status.counts["file"].as_i64(), status.counts["diary"].as_i64(), status.counts.len()), (Some(2), Some(0), 10));
        assert_eq!(status.last_import_source.as_deref(), Some("home-rig"));
        assert!(m.last_import_utc().is_some());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn the_guard_refuses_an_import_that_removes_more_than_half() {
        let (m, path) = memory();
        m.import(&document(json!([item("file", "a", "1"), item("file", "b", "2"), item("file", "c", "3"), item("file", "d", "4")])), false).unwrap();
        // Removing 2 of 4 is exactly half: allowed.
        assert!(matches!(m.import(&document(json!([item("file", "a", "1"), item("file", "b", "2")])), false).unwrap(), ImportOutcome::Imported { .. }));
        // Removing 2 of 2 is refused, and nothing changed.
        assert_eq!(m.import(&document(json!([])), false).unwrap(), ImportOutcome::TooManyRemoved { removed: 2, current: 2 });
        assert_eq!(m.list("file").unwrap().len(), 2);
        // With replaceAll it goes through.
        assert!(matches!(m.import(&document(json!([])), true).unwrap(), ImportOutcome::Imported { .. }));
        assert!(m.list("file").unwrap().is_empty());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_sessions_save_waits_in_the_outbox_and_stays_through_an_import_until_acked() {
        let (m, path) = memory();
        m.import(&document(json!([item("file", "a", "home 1"), item("file", "b", "b")])), false).unwrap();
        m.save_from_session("file", "a", "A", "from the node").unwrap();
        m.save_from_session("diary", "2026-12-16", "Wed", "a new page").unwrap();
        assert_eq!(m.status().unwrap().outbox_pending, 2);

        // Home imports again before taking the outbox: the node's versions stay.
        let done = m.import(&document(json!([item("file", "a", "home 2"), item("file", "b", "b")])), false).unwrap();
        let ImportOutcome::Imported { kept_local, counts, .. } = done else { panic!("{done:?}") };
        assert_eq!(kept_local, [("diary".to_string(), "2026-12-16".to_string()), ("file".to_string(), "a".to_string())]);
        assert_eq!(counts["file"], 2, "counts cover the whole document, the kept-local ones too");
        assert_eq!(m.get("file", "a").unwrap().unwrap().content, "from the node");
        assert_eq!(m.get("diary", "2026-12-16").unwrap().unwrap().content, "a new page");

        // The outbox, in order; then the ack; then home's version lands.
        let rows = m.outbox(0, 200).unwrap();
        assert_eq!(rows.iter().map(|r| (r.seq, r.key.as_str())).collect::<Vec<_>>(), [(1, "a"), (2, "2026-12-16")]);
        assert_eq!(m.outbox(1, 200).unwrap().len(), 1);
        assert_eq!(m.ack(2).unwrap(), 2);
        assert_eq!(m.ack(2).unwrap(), 0, "calling it twice is harmless");
        assert!(m.outbox(0, 200).unwrap().is_empty());
        m.import(&document(json!([item("file", "a", "home 3"), item("file", "b", "b"), item("diary", "2026-12-16", "a new page")])), false).unwrap();
        assert_eq!(m.get("file", "a").unwrap().unwrap().content, "home 3");
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_session_reads_the_decrees_and_cannot_change_them() {
        let (m, path) = memory();
        m.import(&document(json!([item("file", DECREES_KEY, "RULES")])), false).unwrap();
        for key in [DECREES_KEY, "Castle\\Decrees.MD", "/castle/decrees.md "] {
            let why = m.save_from_session("file", key, "", "mine now").unwrap_err();
            assert!(why.contains("decrees"), "{why}");
        }
        assert_eq!(m.get("file", DECREES_KEY).unwrap().unwrap().content, "RULES");
        assert_eq!(m.status().unwrap().outbox_pending, 0);
        m.save_from_session("file", "castle/notes.md", "", "fine").unwrap();
        // none at home any more: a replacing import takes the old one away
        m.import(&document(json!([item("file", "a", "1")])), true).unwrap();
        assert!(m.get("file", DECREES_KEY).unwrap().is_none());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_new_save_goes_to_the_end_of_its_kind() {
        let (m, path) = memory();
        m.save_from_session("file", "z", "", "1").unwrap();
        m.save_from_session("file", "a", "", "2").unwrap();
        m.save_from_session("file", "z", "", "1 again").unwrap();
        assert_eq!(m.list("file").unwrap().iter().map(|i| (i.key.as_str(), i.position)).collect::<Vec<_>>(), [("z", 0), ("a", 1)]);
        assert!(m.save_from_session("mood", "x", "", "").is_err());
        assert!(m.save_from_session("file", "", "", "").is_err());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_bad_document_is_refused_with_the_contracts_words() {
        let (m, path) = memory();
        let cases: Vec<(Vec<u8>, &str)> = vec![
            (b"not json".to_vec(), "The body is not a readable export document."),
            (b"[1]".to_vec(), "The body is not a readable export document."),
            (b"null".to_vec(), "The body must be an export document."),
            (json!({ "version": 2, "items": [] }).to_string().into_bytes(), "Only export version 1 is understood."),
            (json!({ "items": [] }).to_string().into_bytes(), "Only export version 1 is understood."),
            (json!({ "version": 1, "source": "s".repeat(201), "items": [] }).to_string().into_bytes(), "The source may be at most 200 characters."),
            (json!({ "version": 1 }).to_string().into_bytes(), "The document has no items list."),
            (document(json!([item("file", "a", ""), null])), "Item 1 is empty."),
            (document(json!([{ "key": "a", "content": "" }])), "Item 0 has no kind."),
            (document(json!([{ "kind": "mood", "key": "a", "content": "" }])), "Item 0 has an unknown kind."),
            (document(json!([{ "kind": "file", "key": "", "content": "" }])), "Item 0 has no key."),
            (document(json!([{ "kind": "file", "key": "a" }])), "Item 0 has no content."),
            (document(json!([item("file", "a", ""), item("diary", "a", ""), item("file", "a", "again")])), "Item 2 repeats a kind and key already in the document."),
            (document(json!([{ "kind": "file", "key": "a", "content": 7 }])), "The body is not a readable export document."),
        ];
        for (body, error) in cases {
            assert_eq!(m.import(&body, false).unwrap(), ImportOutcome::Invalid(error.to_string()));
        }
        // Names without regard to case, a null title, a missing position, empty content: all fine.
        let fine = json!({ "Version": 1, "Items": [{ "Kind": "file", "KEY": "a", "title": null, "content": "" }] }).to_string();
        assert!(matches!(m.import(fine.as_bytes(), false).unwrap(), ImportOutcome::Imported { .. }));
        assert_eq!(m.get("file", "a").unwrap().unwrap().title, "");
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn an_outbox_page_holds_at_most_8_mb_but_always_one_row() {
        let (m, path) = memory();
        let big = "x".repeat(5 * 1024 * 1024);
        for key in ["a", "b", "c"] {
            m.save_from_session("file", key, "", &big).unwrap();
        }
        assert_eq!(m.outbox(0, 200).unwrap().len(), 1);
        assert_eq!(m.outbox(1, 200).unwrap()[0].key, "b");
        assert_eq!(m.outbox(0, 2).unwrap().len(), 1);
        let _ = std::fs::remove_file(path);
    }
}
