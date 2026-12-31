//! Reading the MemoryCore Foundation room from the moment Castle starts - not only while the
//! CHAT tab is open - so every speaker's lines are there when the member looks, and the
//! companion can answer while the member is away. A held read (20 s) while CHAT is shown, a quick
//! look every 30 s while it is hidden or in the tray. New lines go to the page as `room-lines`; a
//! read that fails is said plainly (`room-read-failed`), never swallowed.

use crate::chatroom::{Room, RoomRefusal, DEFAULT_ROOM};
use crate::key;
use crate::settings::SettingsStore;
use serde::Serialize;
use serde_json::Value;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

const KEEP: usize = 500;
/// How many ids before the newest page a fresh start looks back. A read with no starting point
/// gets only the newest 50 lines, so CHAT began each Castle start with a short room.
const BACKFILL: u64 = 300;
/// At most this many extra pages (200 lines each) are read to fill the room back in.
const BACKFILL_PAGES: usize = 3;

/// One room's reading: its lines, its cursors and what last went wrong.
#[derive(Default)]
pub struct RoomState {
    lines: Vec<Value>,
    cursor: Option<u64>,
    /// the room's time cursors for what was cleared / reacted to since (sent back as they came)
    cleared_at: Option<String>,
    reacted_at: Option<String>,
    problem: Option<RoomRefusal>,
}

/// The three rooms read at once (the Portfolio's E.159): each room keeps its own lines and cursors;
/// the room on screen is held open (a 20 s read), the others are looked at in turn.
pub struct RoomReader {
    visible: AtomicBool,
    /// the room the page shows
    shown: Mutex<String>,
    /// the rooms this card enters, lowest first (from the room's /me), and when that was read
    rooms: Mutex<(Vec<String>, Option<std::time::Instant>)>,
    states: Mutex<BTreeMap<String, RoomState>>,
    /// Which reader loop is the live one. Every start takes the next number; a loop that sees a
    /// newer number stops at its next turn and drops what it was holding, so a reconnect never
    /// leaves two loops reading - and the companion never hears the same lines twice.
    generation: AtomicU64,
}

impl Default for RoomReader {
    fn default() -> Self {
        RoomReader {
            visible: AtomicBool::new(false),
            shown: Mutex::new(DEFAULT_ROOM.to_string()),
            rooms: Mutex::new((vec![DEFAULT_ROOM.to_string()], None)),
            states: Mutex::new(BTreeMap::new()),
            generation: AtomicU64::new(0),
        }
    }
}

/// How often the list of rooms this card enters is read again (a promotion opens a room).
const ROOMS_EVERY: Duration = Duration::from_secs(300);

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Backlog {
    pub room: String,
    pub lines: Vec<Value>,
    pub problem: Option<RoomRefusal>,
}

#[derive(Clone, Serialize)]
struct Fresh {
    room: String,
    lines: Vec<Value>,
    cleared: Vec<u64>,
    /// lines already shown whose reactions changed, whole (the page replaces them by id)
    updated: Vec<Value>,
}

/// A line as one room's: the room's key put on it when the Portfolio left it out (an older room).
fn stamp(mut line: Value, room: &str) -> Value {
    if line.get("room").and_then(Value::as_str).is_none() {
        line["room"] = Value::String(room.to_string());
    }
    line
}

fn id_of(line: &Value) -> Option<u64> {
    line.get("id").and_then(Value::as_u64)
}

/// Where to read from to fill the room back in: BACKFILL ids before the oldest line the first
/// read gave. None when that line is already the first in the room. Pure, tested.
pub fn backfill_start(oldest: u64) -> Option<u64> {
    (oldest > 1).then(|| oldest.saturating_sub(BACKFILL))
}

/// The reactions that changed since the last read, put on the lines still kept: the changed lines,
/// whole, before and after (a line not kept is left out). Pure, tested.
pub fn apply_reacted(lines: &mut [Value], answer: &Value) -> Vec<(Value, Value)> {
    let mut changed = Vec::new();
    for update in answer.get("reacted").and_then(Value::as_array).cloned().unwrap_or_default() {
        let (Some(id), Some(reactions)) = (id_of(&update), update.get("reactions")) else { continue };
        if let Some(line) = lines.iter_mut().find(|l| id_of(l) == Some(id)) {
            let before = line.clone();
            line["reactions"] = reactions.clone();
            changed.push((before, line.clone()));
        }
    }
    changed
}

/// Lines kept so far + one read's answer -> (all lines kept, the ones that are new). Pure, tested.
pub fn merge(kept: &[Value], answer: &Value) -> (Vec<Value>, Vec<Value>) {
    let cleared: Vec<u64> = answer.get("cleared").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_u64).collect()).unwrap_or_default();
    let mut all: Vec<Value> = kept.iter().filter(|l| id_of(l).is_none_or(|id| !cleared.contains(&id))).cloned().collect();
    let mut fresh = Vec::new();
    for line in answer.get("lines").and_then(Value::as_array).cloned().unwrap_or_default() {
        if id_of(&line).is_some_and(|id| !all.iter().any(|l| id_of(l) == Some(id))) {
            all.push(line.clone());
            fresh.push(line);
        }
    }
    all.sort_by_key(|l| id_of(l).unwrap_or(0));
    let keep = all.len().saturating_sub(KEEP);
    (all[keep..].to_vec(), fresh)
}

/// The room a page or a reader names, as a room's key (the Banquet for none or an unknown one). Pure.
pub fn room_or_default(room: Option<&str>) -> String {
    room.and_then(crate::chatroom::room_key).unwrap_or(DEFAULT_ROOM).to_string()
}

/// After the first read of a room (its newest 50 lines), reads the older lines the server still
/// has, a page at a time, and merges them in. A failure just leaves the room as the first read made it.
fn backfill(app: &AppHandle, room: &Room, reader: &RoomReader) {
    let key = room.room().to_string();
    let oldest = reader.states.lock().unwrap().get(&key).and_then(|s| s.lines.first().and_then(id_of));
    let Some(oldest) = oldest else { return };
    let Some(mut after) = backfill_start(oldest) else { return };
    for _ in 0..BACKFILL_PAGES {
        let Ok(answer) = room.lines(Some(after), 0) else { return };
        let fresh = {
            let mut states = reader.states.lock().unwrap();
            let state = states.entry(key.clone()).or_default();
            let (all, fresh) = merge(&state.lines, &answer);
            state.lines = all.into_iter().map(|l| stamp(l, &key)).collect();
            fresh
        };
        if !fresh.is_empty() {
            let lines = fresh.into_iter().map(|l| stamp(l, &key)).collect();
            let _ = app.emit("room-lines", Fresh { room: key.clone(), lines, cleared: Vec::new(), updated: Vec::new() });
        }
        let last = answer.get("lines").and_then(Value::as_array).and_then(|l| l.last()).and_then(id_of);
        let more = answer.get("more").and_then(Value::as_bool).unwrap_or(false);
        match last {
            Some(last) if more && last < oldest => after = last,
            _ => return,
        }
    }
}

/// Whether a loop started as `mine` is still the live one. Pure, tested.
pub fn still_live(generation: &AtomicU64, mine: u64) -> bool {
    generation.load(Ordering::SeqCst) == mine
}

/// The rooms to read now: the list from the room's /me, read again every ROOMS_EVERY. A /me that
/// cannot be read keeps the last list.
fn rooms_now(reader: &RoomReader, token: &str) -> Vec<String> {
    let due = reader.rooms.lock().unwrap().1.is_none_or(|at| at.elapsed() >= ROOMS_EVERY);
    if due {
        if let Ok(me) = Room::new(&crate::signin::portfolio(), token).me() {
            *reader.rooms.lock().unwrap() = (crate::chatroom::rooms_of(&me), Some(std::time::Instant::now()));
        } else {
            reader.rooms.lock().unwrap().1 = Some(std::time::Instant::now());
        }
    }
    reader.rooms.lock().unwrap().0.clone()
}

/// Keeps why a room could not be read, for a tab that opens later.
fn note_problem(reader: &RoomReader, key: &str, refused: &RoomRefusal) {
    // one lock for both cases: a second lock() while the first guard lives never returns
    reader.states.lock().unwrap().entry(key.to_string()).or_default().problem = Some(refused.clone());
}

/// One read of one room: its lines merged in, the page and the companion told. Ok(more) says the
/// room has more lines waiting.
fn read_room(app: &AppHandle, reader: &RoomReader, token: &str, key: &str, held: bool, mine: u64) -> Option<bool> {
    let (cursor, cleared_at, reacted_at) = {
        let states = reader.states.lock().unwrap();
        let s = states.get(key);
        (s.and_then(|s| s.cursor), s.and_then(|s| s.cleared_at.clone()), s.and_then(|s| s.reacted_at.clone()))
    };
    let room = Room::new(&crate::signin::portfolio(), token).in_room(Some(key));
    let read = room.lines_since(cursor, if held && cursor.is_some() { 20 } else { 0 }, cleared_at.as_deref(), reacted_at.as_deref());
    // a reconnect while this read was held: the newer loop owns the rooms now
    if !still_live(&reader.generation, mine) {
        return None;
    }
    match read {
        Ok(answer) => {
            let (fresh, reacted, cleared) = {
                let mut states = reader.states.lock().unwrap();
                let state = states.entry(key.to_string()).or_default();
                let (all, fresh) = merge(&state.lines, &answer);
                let mut all: Vec<Value> = all.into_iter().map(|l| stamp(l, key)).collect();
                let reacted = apply_reacted(&mut all, &answer);
                state.lines = all;
                if let Some(next) = answer.get("cursor").and_then(Value::as_u64) {
                    state.cursor = Some(next);
                }
                if let Some(at) = answer.get("clearedAt").and_then(Value::as_str).filter(|a| !a.is_empty()) {
                    state.cleared_at = Some(at.to_string());
                }
                if let Some(at) = answer.get("reactedAt").and_then(Value::as_str).filter(|a| !a.is_empty()) {
                    state.reacted_at = Some(at.to_string());
                }
                state.problem = None;
                let cleared: Vec<u64> = answer.get("cleared").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_u64).collect()).unwrap_or_default();
                (fresh.into_iter().map(|l| stamp(l, key)).collect::<Vec<_>>(), reacted, cleared)
            };
            if cursor.is_none() {
                backfill(app, &room, reader);
            }
            let updated: Vec<Value> = reacted.iter().map(|(_, after)| after.clone()).collect();
            if !fresh.is_empty() || !cleared.is_empty() || !updated.is_empty() {
                let _ = app.emit("room-lines", Fresh { room: key.to_string(), lines: fresh.clone(), cleared, updated });
            }
            let on_screen = reader.visible.load(Ordering::Relaxed) && *reader.shown.lock().unwrap() == key;
            if !reacted.is_empty() && cursor.is_some() {
                crate::roomalert::reactions(app, &reacted, on_screen);
            }
            if !fresh.is_empty() && cursor.is_some() {
                crate::roomturn::heard(app, &fresh);
                crate::roomalert::new_lines(app, &fresh, on_screen);
            }
            Some(answer.get("more").and_then(Value::as_bool).unwrap_or(false))
        }
        Err(refused) => {
            let pause = refused.kind == "locked";
            note_problem(reader, key, &refused);
            let mut failed = serde_json::to_value(&refused).unwrap_or_default();
            failed["room"] = Value::String(key.to_string());
            let _ = app.emit("room-read-failed", failed);
            std::thread::sleep(Duration::from_secs(if pause { 60 } else { 10 }));
            Some(false)
        }
    }
}

/// Starts the reader with Castle, and again on a reconnect: the new loop takes over at once and
/// the one before it stops at its next turn (after its held read or its pause), keeping nothing.
pub fn start(app: &AppHandle) {
    let app = app.clone();
    let mine = app.state::<RoomReader>().generation.fetch_add(1, Ordering::SeqCst) + 1;
    std::thread::spawn(move || loop {
        if !still_live(&app.state::<RoomReader>().generation, mine) {
            return;
        }
        let settings = app.state::<SettingsStore>().get();
        let token = key::load("member");
        let (true, Some(token)) = (settings.room_on("chat"), token) else {
            std::thread::sleep(Duration::from_secs(15));
            continue;
        };
        let reader = app.state::<RoomReader>();
        let rooms = rooms_now(&reader, &token);
        let visible = reader.visible.load(Ordering::Relaxed);
        let shown = reader.shown.lock().unwrap().clone();
        let mut more = false;
        // the rooms off screen first (a quick look each), then the one on screen held open
        for key in rooms.iter().filter(|k| !(visible && **k == shown)) {
            match read_room(&app, &reader, &token, key, false, mine) {
                None => return,
                Some(m) => more |= m,
            }
        }
        if visible && rooms.contains(&shown) {
            match read_room(&app, &reader, &token, &shown, true, mine) {
                None => return,
                Some(m) => more |= m,
            }
        }
        if !more && !reader.visible.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_secs(30));
        }
    });
}

/// The page says whether CHAT is on screen, and which room it shows (held reads only there).
#[tauri::command]
pub fn room_visible(on: bool, room: Option<String>, reader: State<RoomReader>) {
    if let Some(room) = room {
        *reader.shown.lock().unwrap() = room_or_default(Some(&room));
    }
    reader.visible.store(on, Ordering::Relaxed);
}

/// Everything read so far in one room (the Banquet when none is named), for a tab that opens later.
#[tauri::command]
pub fn room_backlog(room: Option<String>, reader: State<RoomReader>) -> Backlog {
    let key = room_or_default(room.as_deref());
    let states = reader.states.lock().unwrap();
    let state = states.get(&key);
    Backlog { lines: state.map(|s| s.lines.clone()).unwrap_or_default(), problem: state.and_then(|s| s.problem.clone()), room: key }
}

/// The rooms this card enters as the reader last read them, lowest first.
#[tauri::command]
pub fn room_rooms(reader: State<RoomReader>) -> Vec<String> {
    reader.rooms.lock().unwrap().0.clone()
}

/// The member asked to stop waiting and try the room again right now, rather than wait out
/// whatever pause the reader is already sleeping through. A held read can only be cut short by
/// racing it: this starts a fresh reader loop that picks up the shared state and reads at once,
/// and the loop it replaces (stuck in a slow read or mid-pause) stops when it wakes, without
/// applying or sending what it read - so pressing it many times still leaves one reader.
#[tauri::command]
pub fn room_reconnect(app: AppHandle) {
    start(&app);
}

/// After a sign-in or sign-out the reader starts over, in every room, and reads the rooms again.
#[tauri::command]
pub fn room_reset(reader: State<RoomReader>) {
    reader.states.lock().unwrap().clear();
    *reader.rooms.lock().unwrap() = (vec![DEFAULT_ROOM.to_string()], None);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_room_whose_first_read_fails_does_not_lock_the_reader_for_good() {
        let (done, waited) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let reader = RoomReader::default();
            let refused = RoomRefusal { kind: "offline".into(), message: "the room is away".into() };
            note_problem(&reader, DEFAULT_ROOM, &refused);
            let kept = reader.states.lock().unwrap().get(DEFAULT_ROOM).is_some_and(|s| s.problem.is_some());
            let _ = done.send(kept);
        });
        assert_eq!(waited.recv_timeout(Duration::from_secs(5)), Ok(true));
    }

    #[test]
    fn a_fresh_start_looks_back_from_before_the_oldest_line_it_got() {
        assert_eq!(backfill_start(308), Some(8));
        assert_eq!(backfill_start(150), Some(0));
        assert_eq!(backfill_start(2), Some(0));
        assert_eq!(backfill_start(1), None, "the first line of the room has nothing before it");
        assert_eq!(backfill_start(0), None);
    }

    #[test]
    fn a_reconnect_leaves_only_the_newest_reader_live() {
        let generation = AtomicU64::new(0);
        let first = generation.fetch_add(1, Ordering::SeqCst) + 1;
        assert!(still_live(&generation, first));
        let second = generation.fetch_add(1, Ordering::SeqCst) + 1;
        let third = generation.fetch_add(1, Ordering::SeqCst) + 1;
        assert!(!still_live(&generation, first), "the loop from Castle's start stops after a reconnect");
        assert!(!still_live(&generation, second), "pressing Reconnect again retires the loop before");
        assert!(still_live(&generation, third));
    }

    #[test]
    fn older_lines_merge_in_before_the_newest_without_being_counted_twice() {
        let newest = vec![json!({"id": 308, "text": "n"}), json!({"id": 309, "text": "m"})];
        let older = json!({"lines": [{"id": 8, "text": "a"}, {"id": 308, "text": "n"}], "more": false});
        let (all, fresh) = merge(&newest, &older);
        assert_eq!(all.iter().map(|l| l["id"].as_u64().unwrap()).collect::<Vec<_>>(), vec![8, 308, 309]);
        assert_eq!(fresh.len(), 1);
    }

    #[test]
    fn every_speakers_lines_are_kept_once_in_order_and_cleared_ones_go() {
        let kept = vec![json!({"id": 1, "text": "hi", "author": {"name": "Kiyo", "kind": "host"}}), json!({"id": 2, "text": "x"})];
        let answer = json!({"cursor": 4, "lines": [
            {"id": 4, "text": "hello", "author": {"name": "Rin's Mika", "kind": "member_assistant"}},
            {"id": 3, "text": "hey", "author": {"name": "Rin", "kind": "member"}},
            {"id": 1, "text": "hi again"}
        ], "cleared": [2]});
        let (all, fresh) = merge(&kept, &answer);
        assert_eq!(all.iter().map(|l| l["id"].as_u64().unwrap()).collect::<Vec<_>>(), vec![1, 3, 4]);
        assert_eq!(fresh.len(), 2, "a line already kept is not new again");
        assert_eq!(all[0]["text"], "hi");
    }

    #[test]
    fn a_reaction_changes_a_kept_line_in_place_without_counting_it_again() {
        let mut lines = vec![json!({"id": 3, "text": "hi"}), json!({"id": 4, "text": "yo"})];
        let answer = json!({"lines": [], "reacted": [{"id": 3, "reactions": [{"emoji": "👍", "count": 2, "mine": true}]}, {"id": 99, "reactions": []}]});
        let changed = apply_reacted(&mut lines, &answer);
        assert_eq!(changed.len(), 1, "a line not kept is left out");
        assert!(changed[0].0.get("reactions").is_none());
        assert_eq!(lines[0]["reactions"][0]["count"], 2);
        assert_eq!(lines.len(), 2);
        assert!(apply_reacted(&mut lines, &json!({"lines": []})).is_empty(), "a room without reactions changes nothing");
    }
}
