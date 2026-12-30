//! The companion speaks a line aloud in the chat room, when the member allows it (Settings >
//! Chat: off by default, at most 5 a day, under the room's own cap) and an ElevenLabs key is
//! saved. The turn marks its say with <speak/>; the words are spoken with the member's key and
//! posted as one voice line (the words and the voice together) with the companion's room key.
//! Speaking runs on its own thread, one at a time; when a voice cannot be made or the room
//! refuses it, the words are posted as plain text, so the line is never lost.

use crate::answer::{self, Within};
use crate::chatroom::{check_voice, Room};
use crate::roomdraw::{left_today, Day};
use crate::settings::{Settings, SettingsStore};
use serde::Serialize;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// The longest say that is spoken; a longer one is posted as text.
pub const SPEAK_TEXT_MAX: usize = 300;
/// The voice STUDIO's voice helper uses when none is chosen (castle-voice.mjs).
pub const DEFAULT_VOICE: &str = "21m00Tcm4TlvDq8ikWAM";
const MODEL: &str = "eleven_multilingual_v2";
static SPEAKING: AtomicBool = AtomicBool::new(false);

fn has_eleven_key() -> bool {
    crate::key::load("elevenlabs").is_some()
}

fn chosen(id: &Option<String>) -> Option<&str> {
    id.as_deref().filter(|v| !v.is_empty())
}

/// The voice to speak in, in the room: the room's own, else the preferred one, else the default. Pure, tested.
pub fn voice_for(settings: &Settings) -> &str {
    chosen(&settings.room_voice_id).or(chosen(&settings.voice_id)).unwrap_or(DEFAULT_VOICE)
}

/// The voice of a brain's replies in HOME: the preferred one, else the room's (which spoke them before
/// there was a preferred one), else the default. Pure, tested.
pub fn home_voice_for(settings: &Settings) -> &str {
    chosen(&settings.voice_id).or(chosen(&settings.room_voice_id)).unwrap_or(DEFAULT_VOICE)
}

/// The words a say is spoken with: trimmed, and only when short enough to speak. Pure, tested.
pub fn speakable(text: &str) -> Option<&str> {
    let text = text.trim();
    (!text.is_empty() && text.chars().count() <= SPEAK_TEXT_MAX).then_some(text)
}

fn today() -> String {
    crate::link::utc_label(crate::link::now_secs()).chars().take(10).collect()
}

fn day_file(folder: &Path) -> PathBuf {
    folder.join("voices-today.json")
}

fn read_day(folder: &Path) -> Day {
    std::fs::read_to_string(day_file(folder)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn count_one(folder: &Path) {
    let now = today();
    let mut day = read_day(folder);
    if day.date != now {
        day = Day { date: now, count: 0 };
    }
    day.count += 1;
    let _ = std::fs::write(day_file(folder), serde_json::to_string(&day).unwrap_or_default());
}

/// Voices still allowed by the member's own switch and limit, before the room is asked. Pure, tested.
pub fn member_left(on: bool, has_key: bool, speaking: bool, day: &Day, today: &str, limit: u32) -> u32 {
    if !on || !has_key || speaking {
        return 0;
    }
    left_today(day, today, limit)
}

/// How many voices the turn may offer now: 0 unless speaking is on, a key is saved, nothing is
/// being spoken, and both the member's limit and the room's cap leave one (a room that does not
/// answer leaves none).
pub fn voices_left(settings: &Settings, store: &SettingsStore, ai_room: &Room) -> u32 {
    let day = read_day(&crate::roomturn::room_folder(store));
    let mine = member_left(settings.room_voices_on, has_eleven_key(), SPEAKING.load(Ordering::Relaxed), &day, &today(), settings.room_voices_per_day);
    if mine == 0 {
        return 0;
    }
    let room = ai_room.voice_day().map(|(cap, used)| cap.saturating_sub(used)).unwrap_or(0);
    mine.min(room.min(u32::MAX as u64) as u32)
}

/// ElevenLabs text-to-speech with the member's key: an mp3, or ElevenLabs' own words (never the key).
fn eleven_speak(key: &str, voice: &str, text: &str) -> Result<Vec<u8>, String> {
    let client = reqwest::blocking::Client::builder().timeout(Duration::from_secs(60)).user_agent("MemoryCoreCastle").build().map_err(|_| "The voice could not start.".to_string())?;
    let url = format!("https://api.elevenlabs.io/v1/text-to-speech/{voice}");
    let answer = client
        .post(url)
        .header("xi-api-key", key)
        .header("Accept", "audio/mpeg")
        .json(&serde_json::json!({ "text": text, "model_id": MODEL }))
        .send()
        .map_err(|_| "ElevenLabs could not be reached.".to_string())?;
    let status = answer.status().as_u16();
    if !(200..300).contains(&status) {
        let body: Value = answer.json_within(answer::JSON, Duration::from_secs(60)).unwrap_or(Value::Null);
        let said = body.pointer("/detail/message").or_else(|| body.get("detail")).and_then(Value::as_str).unwrap_or("the request was refused");
        return Err(format!("ElevenLabs said ({status}): {}", said.chars().take(200).collect::<String>()));
    }
    let bytes = answer.bytes_within(answer::ROOM_FILE, Duration::from_secs(60)).map_err(|_| "ElevenLabs' voice could not be read.".to_string())?;
    check_voice(&bytes).map_err(|no| no.message)?;
    Ok(bytes)
}

/// `words` in the companion's voice, for a dream brain's reply in HOME (cmd_brain.rs keeps the count). Longer words
/// are spoken up to the last whole sentence that fits.
pub fn spoken(settings: &Settings, words: &str) -> Result<Vec<u8>, String> {
    let key = crate::key::load("elevenlabs").ok_or("Add your ElevenLabs key in Settings > Keys first.")?;
    let plain: String = words.replace(['*', '#', '`', '_'], "").split_whitespace().collect::<Vec<_>>().join(" ");
    let fits: String = plain.chars().take(SPEAK_TEXT_MAX).collect();
    let said = if fits.len() < plain.len() { crate::brain::whole_sentences(&fits) } else { fits };
    if said.is_empty() {
        return Err("There is nothing to say aloud.".into());
    }
    eleven_speak(&key, home_voice_for(settings), &said)
}

/// Speaks `words` and posts them as the companion's voice line in `room` (the room its turn heard),
/// on its own thread; the words go as text when the voice cannot be made or the room refuses it.
/// One voice at a time and one day's count, whichever room it is spoken in.
pub fn speak_and_post(app: &AppHandle, room: &str, words: String) {
    let folder = crate::roomturn::room_folder(&app.state::<SettingsStore>());
    let app = app.clone();
    let room = room.to_string();
    if SPEAKING.swap(true, Ordering::SeqCst) {
        // one voice at a time: this one is said as text instead
        std::thread::spawn(move || {
            let said = post_text(&folder, &room, &words, "a voice is still being made");
            crate::roomturn::log(&folder, &said);
            let _ = app.emit("room-turn", ());
        });
        return;
    }
    std::thread::spawn(move || {
        let said = speak_now(&app, &folder, &room, &words);
        crate::roomturn::log(&folder, &said);
        let _ = app.emit("room-turn", ());
        SPEAKING.store(false, Ordering::SeqCst);
    });
}

/// The companion's room key, speaking in `room` (None: the Banquet, or the card's highest room for `/me`).
fn ai_room(room: Option<&str>) -> Option<Room> {
    crate::key::load("room-companion").map(|key| Room::new(&crate::signin::portfolio(), &key).in_room(room))
}

fn post_text(_folder: &Path, room: &str, words: &str, why: &str) -> String {
    let Some(room) = ai_room(Some(room)) else { return format!("could not speak ({why}), and the companion is no longer in the room") };
    match room.post(words) {
        Ok(line) => {
            if let Some(id) = line.get("id").and_then(Value::as_u64) {
                crate::roomturn::remember_own(id);
            }
            format!("could not speak ({why}) - said it as text: {words}")
        }
        Err(r) if r.kind == "aiQuiet" => format!("could not speak ({why}); the room asked companions to let people speak first - stayed quiet"),
        Err(r) => format!("could not speak ({why}), and could not say it as text: {}", r.message),
    }
}

fn speak_now(app: &AppHandle, folder: &Path, room_key: &str, words: &str) -> String {
    let settings = app.state::<SettingsStore>().get();
    let Some(key) = crate::key::load("elevenlabs") else { return post_text(folder, room_key, words, "the ElevenLabs key is gone") };
    let bytes = match eleven_speak(&key, voice_for(&settings), words) {
        Ok(b) => b,
        Err(why) => return post_text(folder, room_key, words, &why),
    };
    let Some(room) = ai_room(Some(room_key)) else { return "made a voice, but the companion is no longer in the room".into() };
    match room.post_voice(bytes, Some(words), None) {
        Ok(line) => {
            count_one(folder);
            if let Some(id) = line.get("id").and_then(Value::as_u64) {
                crate::roomturn::remember_own(id);
            }
            format!("spoke: {words}")
        }
        // the room's brake (E.136) counts text too: saying it as text would only be refused again
        Err(refused) if refused.kind == "aiQuiet" => format!("the room asked companions to let people speak first - stayed quiet ({words})"),
        Err(refused) => post_text(folder, room_key, words, &format!("the room refused the voice: {}", refused.message)),
    }
}

/// What Settings > Chat shows about speaking.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VoicesStatus {
    has_key: bool,
    used_today: u32,
    limit: u32,
    /// the room's own cap and count for this companion; None while it is not in the room or the
    /// room does not answer
    room_cap: Option<u64>,
    room_today: Option<u64>,
}

#[tauri::command]
pub async fn room_voices_status(store: tauri::State<'_, SettingsStore>) -> Result<VoicesStatus, String> {
    let settings = store.get();
    let day = read_day(&crate::roomturn::room_folder(&store));
    let used_today = if day.date == today() { day.count } else { 0 };
    // the caps are one for all the rooms: `/me` without a room answers them
    let room = tauri::async_runtime::spawn_blocking(|| ai_room(None).and_then(|room| room.voice_day())).await.unwrap_or(None);
    Ok(VoicesStatus { has_key: has_eleven_key(), used_today, limit: settings.room_voices_per_day, room_cap: room.map(|r| r.0), room_today: room.map(|r| r.1) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_member_allows_a_voice_only_when_on_with_a_key_and_nothing_speaking() {
        let day = Day { date: "2026-11-18".into(), count: 1 };
        assert_eq!(member_left(true, true, false, &day, "2026-11-18", 2), 1);
        assert_eq!(member_left(false, true, false, &day, "2026-11-18", 2), 0, "the switch off");
        assert_eq!(member_left(true, false, false, &day, "2026-11-18", 2), 0, "no ElevenLabs key");
        assert_eq!(member_left(true, true, true, &day, "2026-11-18", 2), 0, "one voice at a time");
        assert_eq!(member_left(true, true, false, &day, "2026-11-18", 0), 0, "0 a day = never");
        assert_eq!(member_left(true, true, false, &day, "2026-11-19", 2), 2, "a new day starts again");
    }

    #[test]
    fn only_a_short_say_is_spoken() {
        assert_eq!(speakable("  hello there  "), Some("hello there"));
        assert_eq!(speakable("   "), None);
        assert_eq!(speakable(&"a".repeat(SPEAK_TEXT_MAX)).map(str::len), Some(SPEAK_TEXT_MAX));
        assert_eq!(speakable(&"a".repeat(SPEAK_TEXT_MAX + 1)), None, "a long say goes as text");
    }

    #[test]
    fn the_voice_is_the_member_choice_or_the_default() {
        let mut settings = Settings::default();
        assert_eq!(voice_for(&settings), DEFAULT_VOICE);
        settings.room_voice_id = Some("pNInz6obpgDQGcFmaJgB".into());
        assert_eq!(voice_for(&settings), "pNInz6obpgDQGcFmaJgB");
        assert_eq!(home_voice_for(&settings), "pNInz6obpgDQGcFmaJgB", "a voice chosen before there was a preferred one is kept");
        settings.voice_id = Some("preferred1".into());
        assert_eq!(voice_for(&settings), "pNInz6obpgDQGcFmaJgB", "the room keeps its own voice");
        assert_eq!(home_voice_for(&settings), "preferred1");
        settings.room_voice_id = None;
        assert_eq!(voice_for(&settings), "preferred1", "a room without one speaks in the preferred voice");
    }
}
