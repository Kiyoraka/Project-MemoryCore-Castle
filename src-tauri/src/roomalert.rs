//! A new line in the Foundation room: a sound and a desktop notification when the member is not
//! looking at the CHAT tab. The notification is on by default and the sound off (the sound ignores
//! Windows quiet hours); each has its own switch in Settings > Chat, with the choice of every line
//! or only the lines that name the member or their companion.
//! The room reader (roomread.rs) runs from the moment Castle starts, also while Castle is hidden in
//! the tray, so this reaches the member then too. An alert is best effort: it never stops a read.

use crate::settings::{Settings, SettingsStore};
use serde_json::Value;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

const PREVIEW: usize = 80;

/// The notification for a batch of new lines, leaving out lines the member posted from Castle
/// (`mine`, by id): (title, body), or None when nothing is left to tell. Pure, tested.
/// The line answers one of `mine`. Pure.
pub fn replies_to(line: &Value, mine: &[u64]) -> bool {
    line.pointer("/replyTo/id").and_then(Value::as_u64).is_some_and(|id| mine.contains(&id))
}

fn reaction(line: &Value, emoji: &str) -> (u64, bool) {
    line.get("reactions")
        .and_then(Value::as_array)
        .and_then(|r| r.iter().find(|x| x.get("emoji").and_then(Value::as_str) == Some(emoji)))
        .map(|x| (x.get("count").and_then(Value::as_u64).unwrap_or(0), x.get("mine").and_then(Value::as_bool).unwrap_or(false)))
        .unwrap_or((0, false))
}

/// The news of reactions on the member's own lines (before, after): only a count that grew by
/// someone else's tap, never the member's own. Pure, tested.
pub fn reaction_news(changed: &[(Value, Value)], mine: &[u64]) -> Option<(String, String)> {
    let mut told = Vec::new();
    for (before, after) in changed {
        if !after.get("id").and_then(Value::as_u64).is_some_and(|id| mine.contains(&id)) {
            continue;
        }
        for r in after.get("reactions").and_then(Value::as_array).cloned().unwrap_or_default() {
            let emoji = r.get("emoji").and_then(Value::as_str).unwrap_or("").to_string();
            let (now, mine_now) = reaction(after, &emoji);
            let (was, mine_before) = reaction(before, &emoji);
            let by_me = u64::from(mine_now && !mine_before);
            if now > was + by_me {
                let said = after.get("text").and_then(Value::as_str).unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
                let what = if said.is_empty() { "your picture or voice line".to_string() } else { preview(&said) };
                told.push(format!("{emoji} on \"{what}\""));
            }
        }
    }
    let first = told.first()?.clone();
    let body = if told.len() > 1 { format!("{} new reactions. Latest: {}", told.len(), told.last().unwrap()) } else { format!("Someone reacted {first}") };
    let room = told_room(changed.iter().map(|(_, after)| after));
    Some((format!("A reaction in the {}", room_title(room)), body))
}

/// The room a line was said in (its `room` key), the Banquet when it names none or no room. Pure.
pub fn room_of(line: &Value) -> &'static str {
    line.get("room").and_then(Value::as_str).and_then(crate::chatroom::room_key).unwrap_or(crate::chatroom::DEFAULT_ROOM)
}

/// The room of the latest of these lines (a read is one room's, so they all share it). Pure.
fn told_room<'a, I: IntoIterator<Item = &'a Value>>(lines: I) -> &'static str {
    lines.into_iter().last().map_or(crate::chatroom::DEFAULT_ROOM, room_of)
}

/// A room's name as the member reads it ("Lord's Banquet"), from its key. Pure.
pub fn room_title(key: &str) -> &'static str {
    let key = crate::chatroom::room_key(key).unwrap_or(crate::chatroom::DEFAULT_ROOM);
    crate::chatroom::ROOMS.iter().find(|(k, _)| *k == key).map_or("room", |(_, name)| *name)
}

/// Reactions to the member's own lines, told only when Settings > Chat > Reaction alerts is on.
pub fn reactions(app: &AppHandle, changed: &[(Value, Value)], chat_shown: bool) {
    let store = app.state::<SettingsStore>();
    let settings = store.get();
    if !settings.alert_reactions || !(settings.alert_sound || settings.alert_notify) || looking(app, chat_shown) {
        return;
    }
    let Some((title, body)) = reaction_news(changed, &crate::chatroom::my_line_ids(&store)) else { return };
    if settings.alert_sound {
        beep(app, &settings.alert_sound_name);
    }
    if settings.alert_notify {
        toast_to(app, &title, &body, "chat", Some(told_room(changed.iter().map(|(_, after)| after))));
    }
}

pub fn summary(fresh: &[Value], mine: &[u64]) -> Option<(String, String)> {
    let others: Vec<&Value> = fresh.iter().filter(|l| l.get("id").and_then(Value::as_u64).is_none_or(|id| !mine.contains(&id))).collect();
    let last = others.last()?;
    let who = last.pointer("/author/name").and_then(Value::as_str).map(str::trim).filter(|n| !n.is_empty()).unwrap_or("Someone");
    let said = last.get("text").and_then(Value::as_str).unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
    let said = if said.is_empty() { "sent a picture or a voice line".to_string() } else { preview(&said) };
    let body = if others.len() > 1 { format!("{} new messages. Latest, {who}: {said}", others.len()) } else { format!("{who}: {said}") };
    Some((format!("New in the {}", room_title(room_of(last))), body))
}

fn preview(text: &str) -> String {
    let mut short: String = text.chars().take(PREVIEW).collect();
    if text.chars().count() > PREVIEW {
        short.push('…');
    }
    short
}

/// Castle's own default pack, as WAV bytes Windows can play straight from memory. It is only the
/// starting set: any `.wav` the member (or a future theme) drops into the `alert-sounds` folder in
/// Castle's data folder is offered too, so nothing here limits what can be chosen.
const BUILT_IN: &[(&str, &str, &[u8])] = &[
    ("glass", "Glass", include_bytes!("../resources/alerts/glass.wav")),
    ("chord", "Chord", include_bytes!("../resources/alerts/chord.wav")),
    ("koto", "Koto", include_bytes!("../resources/alerts/koto.wav")),
    ("woodblock", "Woodblock", include_bytes!("../resources/alerts/woodblock.wav")),
    ("bell", "Information bell", include_bytes!("../resources/alerts/bell.wav")),
    ("flute", "Flit flute", include_bytes!("../resources/alerts/flute.wav")),
    ("glisten", "Glisten", include_bytes!("../resources/alerts/glisten.wav")),
];
/// The sound a fresh install (or a choice that has since gone missing) uses.
pub const DEFAULT_SOUND: &str = "glass";
/// A member's own file is chosen as "file:<name>.wav", so it can never be mistaken for a built-in.
const FILE_PREFIX: &str = "file:";

/// Where the member's own alert sounds go.
fn user_dir(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("alert-sounds"))
}

/// A bare `.wav` file name (no folders, so a setting can never point outside the sounds folder).
fn is_wav_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".wav") && !name.contains(['/', '\\', ':']) && !name.contains("..") && name.len() <= 100
}

/// One choice in Settings' sound list.
#[derive(serde::Serialize)]
pub struct SoundChoice {
    pub id: String,
    pub label: String,
    pub built_in: bool,
}

/// Every sound the member can choose: Windows' own, Castle's pack, then their own files.
pub fn sound_choices(dir: Option<&std::path::Path>) -> Vec<SoundChoice> {
    // the system's own sound keeps the id "windows" on every platform; macOS names it its own way
    let system = if cfg!(target_os = "macos") { "macOS's own sound" } else { "Windows' own sound" };
    let mut all = vec![SoundChoice { id: "windows".into(), label: system.into(), built_in: true }];
    all.extend(BUILT_IN.iter().map(|(id, label, _)| SoundChoice { id: (*id).into(), label: (*label).into(), built_in: true }));
    if let Some(dir) = dir {
        let mut own: Vec<String> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| is_wav_name(n))
            .collect();
        own.sort_by_key(|n| n.to_ascii_lowercase());
        all.extend(own.into_iter().map(|n| SoundChoice { id: format!("{FILE_PREFIX}{n}"), label: n.trim_end_matches(".wav").trim_end_matches(".WAV").to_string(), built_in: false }));
    }
    all
}

/// The WAV bytes for a choice, or None for Windows' own sound or a choice that is gone.
fn wav_for(name: &str, dir: Option<&std::path::Path>) -> Option<Vec<u8>> {
    if let Some((_, _, wav)) = BUILT_IN.iter().find(|(id, _, _)| *id == name) {
        return Some(wav.to_vec());
    }
    let file = name.strip_prefix(FILE_PREFIX).filter(|n| is_wav_name(n))?;
    std::fs::read(dir?.join(file)).ok().filter(|b| b.len() > 44)
}

/// The sounds Windows plays from memory: it reads a sound while it plays, after the call that started it
/// has returned, so the bytes have to stay. Each sound is kept once and used again.
#[cfg(any(windows, test))]
mod kept {
    use super::{is_wav_name, wav_for, BUILT_IN, FILE_PREFIX};
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::time::{Duration, Instant, SystemTime};

    /// The most sounds of the member's own that are kept.
    pub const MOST: usize = 16;
    /// How long a sound stays after another has taken its place: far longer than Windows needs to stop it.
    pub const REST: Duration = Duration::from_secs(60);

    /// The bytes of a sound: Castle's own pack is always in memory, the member's are read from their file.
    #[derive(Clone)]
    pub enum Sound {
        Pack(&'static [u8]),
        Own(Arc<[u8]>),
    }

    impl std::ops::Deref for Sound {
        type Target = [u8];
        fn deref(&self) -> &[u8] {
            match self {
                Sound::Pack(wav) => wav,
                Sound::Own(wav) => wav,
            }
        }
    }

    /// One of the member's sounds, with its file's length and time of change when it was read.
    struct Own {
        file: PathBuf,
        size: u64,
        changed: Option<SystemTime>,
        wav: Arc<[u8]>,
    }

    pub struct Sounds {
        /// the one used last at the end
        own: Vec<Own>,
        playing: Option<Sound>,
        /// sounds another one has taken the place of, and when
        resting: Vec<(Instant, Sound)>,
    }

    impl Sounds {
        pub const fn new() -> Self {
            Self { own: Vec::new(), playing: None, resting: Vec::new() }
        }

        /// The same choice as `wav_for`, but the same bytes each time. A file is read again only when it
        /// has changed, and then takes the place of its older self.
        pub fn get(&mut self, name: &str, dir: Option<&Path>) -> Option<Sound> {
            if let Some((_, _, wav)) = BUILT_IN.iter().find(|(id, _, _)| *id == name) {
                return Some(Sound::Pack(wav));
            }
            let file = dir?.join(name.strip_prefix(FILE_PREFIX).filter(|n| is_wav_name(n))?);
            let now = std::fs::metadata(&file).ok()?;
            let (size, changed) = (now.len(), now.modified().ok());
            let before = self.own.iter().position(|k| k.file == file).map(|at| self.own.remove(at));
            let sound = match before {
                Some(k) if k.size == size && k.changed == changed => k,
                _ => Own { wav: wav_for(name, dir)?.into(), file, size, changed },
            };
            let wav = sound.wav.clone();
            self.own.push(sound);
            if self.own.len() > MOST {
                self.own.remove(0);
            }
            Some(Sound::Own(wav))
        }

        /// Windows took this sound, which stops the one before. That one is let go only after a rest, as
        /// Windows may still be reading it for a moment.
        pub fn started(&mut self, sound: Sound, now: Instant) {
            self.resting.retain(|(since, _)| now.saturating_duration_since(*since) < REST);
            if let Some(before) = self.playing.replace(sound) {
                self.resting.push((now, before));
            }
        }
    }
}

/// Plays the chosen alert sound at once, without waiting for it to end. Windows' own notification
/// sound follows the member's sound scheme and volume; the others are played from memory. A choice
/// that has gone missing falls back to the default rather than to silence. Nothing plays while the top
/// bar's speaker is off (sound.rs), and Settings' Play button is no exception.
#[cfg(windows)]
pub(crate) fn beep(app: &AppHandle, name: &str) -> bool {
    use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ALIAS, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
    if crate::sound::silent() {
        return false;
    }
    if name == "windows" {
        let alias: Vec<u16> = "SystemNotification\0".encode_utf16().collect();
        return unsafe { PlaySoundW(alias.as_ptr(), std::ptr::null_mut(), SND_ALIAS | SND_ASYNC | SND_NODEFAULT) != 0 };
    }
    static SOUNDS: Mutex<kept::Sounds> = Mutex::new(kept::Sounds::new());
    let dir = user_dir(app);
    let mut sounds = SOUNDS.lock().unwrap_or_else(|p| p.into_inner());
    let sound = sounds.get(name, dir.as_deref()).or_else(|| sounds.get(DEFAULT_SOUND, None));
    let Some(sound) = sound else { return false };
    let played = unsafe { PlaySoundW(sound.as_ptr() as *const u16, std::ptr::null_mut(), SND_MEMORY | SND_ASYNC | SND_NODEFAULT) != 0 };
    // one that was not taken leaves the one before playing on
    if played {
        sounds.started(sound, std::time::Instant::now());
    }
    played
}

/// macOS: the system's own notification sound for "windows" (the default system choice), else the
/// chosen WAV, written once to the temp folder and played by `afplay` without waiting.
/// Quiet while the top bar's speaker is off, as on Windows.
#[cfg(target_os = "macos")]
pub(crate) fn beep(app: &AppHandle, name: &str) -> bool {
    if crate::sound::silent() {
        return false;
    }
    let play = |file: &std::path::Path| std::process::Command::new("afplay").arg(file).spawn().is_ok();
    if name == "windows" {
        return play(std::path::Path::new("/System/Library/Sounds/Glass.aiff"));
    }
    let dir = user_dir(app);
    let wav = wav_for(name, dir.as_deref()).or_else(|| wav_for(DEFAULT_SOUND, None));
    let Some(wav) = wav else { return false };
    let file = std::env::temp_dir().join(format!("castle-alert-{}.wav", name.replace(|c: char| !c.is_ascii_alphanumeric(), "-")));
    std::fs::write(&file, wav).is_ok() && play(&file)
}

#[cfg(all(unix, not(target_os = "macos")))]
pub(crate) fn beep(_app: &AppHandle, _name: &str) -> bool {
    false
}

/// Settings' sound list.
#[tauri::command]
pub fn alert_sounds(app: AppHandle) -> Vec<SoundChoice> {
    sound_choices(user_dir(&app).as_deref())
}

/// Settings' "Play" button: the member hears the sound they are choosing.
#[tauri::command]
pub fn alert_sound_preview(app: AppHandle, name: String) -> bool {
    beep(&app, &name)
}

/// Settings' "Open sounds folder": makes the folder if it is not there yet and shows it, so the
/// member can drop their own `.wav` files in. Returns the folder's path.
#[tauri::command]
pub fn alert_sounds_folder(app: AppHandle) -> Result<String, String> {
    let dir = user_dir(&app).ok_or("Castle could not find its data folder.")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("explorer.exe").arg(&dir).creation_flags(0x0800_0000).spawn();
    }
    Ok(dir.to_string_lossy().into_owned())
}

/// The member is looking at the room when CHAT is the tab on screen in a visible, focused Castle.
fn looking(app: &AppHandle, chat_shown: bool) -> bool {
    chat_shown && app.get_window("main").is_some_and(|w| w.is_visible().unwrap_or(false) && w.is_focused().unwrap_or(false))
}

/// Does the text name one of `names` as a whole word (or phrase), case and spacing aside?
/// "Ali" never matches inside "Alice", and "Kiyo," or "@Kiyo" still name Kiyo. Pure, tested.
pub fn names_someone(text: &str, names: &[String]) -> bool {
    let squeeze = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let text = squeeze(text);
    names.iter().map(|n| squeeze(n)).filter(|n| !n.is_empty()).any(|name| {
        let mut from = 0;
        while let Some(at) = text[from..].find(&name) {
            let start = from + at;
            let end = start + name.len();
            let before = text[..start].chars().next_back();
            let after = text[end..].chars().next();
            if !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric) {
                return true;
            }
            from = start + text[start..].chars().next().map_or(1, char::len_utf8);
        }
        false
    })
}

/// The member's display name in the room (their Foundation name), asked once and kept until
/// sign-in, sign-out or a display-name change forgets it.
static ROOM_NAME: Mutex<Option<String>> = Mutex::new(None);

fn room_name() -> Option<String> {
    if let Some(name) = ROOM_NAME.lock().unwrap().clone() {
        return Some(name);
    }
    let token = crate::key::load("member")?;
    let me = crate::chatroom::Room::new(&crate::signin::portfolio(), &token).me().ok()?;
    let name = me.get("name").and_then(Value::as_str).map(str::trim).filter(|n| !n.is_empty())?.to_string();
    *ROOM_NAME.lock().unwrap() = Some(name.clone());
    Some(name)
}

/// The kept room name is out of date (signed in or out, or the display name changed).
pub fn forget_name() {
    *ROOM_NAME.lock().unwrap() = None;
}

/// The names that make a line worth an alert in "named" mode: the member's name in Settings,
/// their name in the room, and their companion's name.
fn names_to_hear(settings: &Settings) -> Vec<String> {
    let mut names: Vec<String> = [settings.member_name.clone(), room_name(), settings.companion_name.clone()].into_iter().flatten().collect();
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup_by_key(|n| n.to_lowercase());
    names
}

/// Called with the lines a read just found (never the first read after start or sign-in).
pub fn new_lines(app: &AppHandle, fresh: &[Value], chat_shown: bool) {
    let store = app.state::<SettingsStore>();
    let settings = store.get();
    if !(settings.alert_sound || settings.alert_notify) || looking(app, chat_shown) {
        return;
    }
    // the member's own companion speaking is not news to tell them about
    let mut fresh: Vec<Value> = fresh.iter().filter(|l| !crate::roomturn::companion_said(&settings, l)).cloned().collect();
    if settings.alert_when == "named" {
        let names = names_to_hear(&settings);
        let mine = crate::chatroom::my_line_ids(&store);
        // a reply to one of the member's own lines counts as naming them
        fresh.retain(|l| l.get("text").and_then(Value::as_str).is_some_and(|t| names_someone(t, &names)) || replies_to(l, &mine));
    }
    let Some((title, body)) = summary(&fresh, &crate::chatroom::my_line_ids(&store)) else { return };
    if settings.alert_sound {
        beep(app, &settings.alert_sound_name);
    }
    if settings.alert_notify {
        // No `.sound(..)`: with tauri-plugin-notification 2.8 / notify-rust 4.19 a Windows toast built
        // without one is `<audio silent="true"/>`, so the Sound switch is the only sound (checked in
        // the dependency source, not by ear). The address carries the line's room, so a click opens it.
        toast_to(app, &title, &body, "chat", Some(told_room(&fresh)));
    }
}

/// The address a notification carries, one per room: clicking it (live, or later from the Action
/// Center, even when Castle was closed in between) starts Castle with it, and Castle opens that room.
/// `room` is always the Castle tab; a CHAT alert adds the chat room it came from as `channel`
/// (`open?room=chat&channel=banquet`), so the click opens that room too.
#[cfg_attr(not(windows), allow(dead_code))] // the Windows notification's parts
pub fn room_url(room: &str, channel: Option<&str>) -> String {
    let channel = channel.and_then(crate::chatroom::room_key).map(|key| format!("&channel={key}")).unwrap_or_default();
    format!("{}open?room={room}{channel}", crate::edition::current().address_prefix())
}

/// A room id as the page names its tabs: lower-case letters only, so an address can't carry more.
fn clean_room(room: &str) -> Option<String> {
    let room = room.trim().to_ascii_lowercase();
    (!room.is_empty() && room.len() <= 24 && room.chars().all(|c| c.is_ascii_lowercase())).then_some(room)
}

/// Brings Castle forward and shows a room (`"chat"`, `"home"`, ...).
pub fn open_room(app: &AppHandle, room: &str) {
    use tauri::Emitter;
    crate::tray::show_main(app);
    // If Windows still kept the keyboard focus from Castle (it may when Castle was not the program the
    // member just clicked), the window is at least raised above the others, not just flashed.
    if let Some(window) = app.get_window("main") {
        let _ = window.set_always_on_top(true);
        let _ = window.set_always_on_top(false);
    }
    let _ = app.emit("castle-open-room", room);
}

/// Tells CHAT which of its rooms to show (`"square"`, `"banquet"`, `"court"`).
pub fn open_chat_room(app: &AppHandle, key: &str) {
    use tauri::Emitter;
    if let Some(key) = crate::chatroom::room_key(key) {
        let _ = app.emit("castle-open-chat-room", key);
    }
}

/// A launch by Castle's own address (a clicked notification): brings Castle forward on the tab it
/// names and, for a CHAT alert, on the chat room it came from. Nothing for any other launch.
pub fn open_wanted(app: &AppHandle, args: Vec<String>) {
    let Some(room) = wanted_room(args.iter().cloned()) else { return };
    open_room(app, &room);
    if let Some(key) = wanted_channel(args) {
        open_chat_room(app, key);
    }
}

/// Castle's own address among a launch's arguments, as (path, query): lower-case, without quotes or
/// the "/" Windows may add after the name or at the end. `memorycore-castle://chat` gives ("chat", "").
fn address_parts<I: IntoIterator<Item = String>>(args: I) -> Option<(String, String)> {
    let prefix = crate::edition::current().address_prefix().to_ascii_lowercase();
    args.into_iter().find_map(|a| {
        let lower = a.trim().trim_matches('"').trim_end_matches('/').to_ascii_lowercase();
        let rest = lower.strip_prefix(prefix.as_str())?.trim_end_matches('/');
        match rest.split_once('?') {
            Some((path, query)) => Some((path.trim_end_matches('/').to_string(), query.to_string())),
            None => Some((rest.to_string(), String::new())),
        }
    })
}

/// The room a launch asked for (Castle's own address, from a clicked notification), if it did.
/// `memorycore-castle://chat` from the first version still means CHAT.
pub fn wanted_room<I: IntoIterator<Item = String>>(args: I) -> Option<String> {
    let (path, query) = address_parts(args)?;
    if path == "chat" && query.is_empty() {
        return Some("chat".to_string());
    }
    // Windows hands a clicked notification's address over as `memorycore-castle://open/?room=chat`
    // (it adds a "/" after the name), so a "/" before the "?" is accepted as well
    if path != "open" {
        return None;
    }
    query.split('&').find_map(|kv| kv.strip_prefix("room=")).and_then(clean_room)
}

/// The chat room a CHAT alert's address names (`open?room=chat&channel=court`), checked against the
/// rooms there are; None for an older address, another tab, or a channel that is not a room. Pure, tested.
pub fn wanted_channel<I: IntoIterator<Item = String>>(args: I) -> Option<&'static str> {
    let args: Vec<String> = args.into_iter().collect();
    if wanted_room(args.iter().cloned()).as_deref() != Some("chat") {
        return None;
    }
    let (_, query) = address_parts(args)?;
    query.split('&').find_map(|kv| kv.strip_prefix("channel=")).and_then(crate::chatroom::room_key)
}

#[cfg_attr(not(windows), allow(dead_code))] // the Windows notification's parts
fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

/// The toast's XML: silent (the Sound choice is the only sound) and carrying the room's address, so a click
/// opens Castle through Windows itself and does not depend on this process still listening for it.
#[cfg_attr(not(windows), allow(dead_code))] // the Windows notification's parts
fn toast_xml(title: &str, body: &str, room: &str, channel: Option<&str>) -> String {
    format!(
        r#"<toast activationType="protocol" launch="{url}"><visual><binding template="ToastGeneric"><text>{}</text><text>{}</text></binding></visual><audio silent="true"/></toast>"#,
        xml_escape(title),
        xml_escape(body),
        url = xml_escape(&room_url(room, channel))
    )
}

/// Teaches Windows Castle's address, once per run: `memorycore-castle://chat` starts this exe (or,
/// with Castle already running, brings it forward through the single-instance hand-off). Skipped for
/// a build running from its own build folder, so a test build never claims the installed address.
#[cfg(windows)]
pub fn register_address() {
    use std::os::windows::process::CommandExt;
    let Ok(exe) = std::env::current_exe() else { return };
    if exe.parent().is_some_and(|d| d.ends_with("target/release") || d.ends_with("target/debug")) {
        return;
    }
    std::thread::spawn(move || {
        let edition = crate::edition::current();
        let key = format!(r"HKCU\Software\Classes\{}", edition.scheme);
        let command = format!("\"{}\" \"%1\"", exe.display());
        for (path, name, value) in [
            (key.to_string(), None, format!("URL:{}", edition.product_name)),
            (key.to_string(), Some("URL Protocol"), String::new()),
            (format!(r"{key}\shell\open\command"), None, command),
        ] {
            let mut cmd = std::process::Command::new("reg");
            cmd.args(["add", &path]);
            match name {
                Some(n) => cmd.args(["/v", n]),
                None => cmd.arg("/ve"),
            };
            let _ = cmd.args(["/d", &value, "/f"]).creation_flags(0x0800_0000).status();
        }
    });
}

#[cfg(not(windows))]
pub fn register_address() {}

/// The desktop notification. On Windows it is built here (not through the plugin) so a click brings
/// Castle forward and opens the room: through the room's address, which works for a notification that has sat in
/// the Action Center too, not only one clicked while it is still on screen. Elsewhere it is the
/// plugin's plain notification.
pub(crate) fn toast(app: &AppHandle, title: &str, body: &str, room: &str) {
    toast_to(app, title, body, room, None);
}

/// The desktop notification whose click opens `room` and, inside CHAT, the chat room `channel`.
#[cfg(windows)]
pub(crate) fn toast_to(app: &AppHandle, title: &str, body: &str, room: &str, channel: Option<&str>) {
    use windows::{core::HSTRING, Data::Xml::Dom::XmlDocument, UI::Notifications::{ToastNotification, ToastNotificationManager}};
    // the id the plugin uses: Castle's own when installed, PowerShell's while running from a build folder
    let app_id = match std::env::current_exe() {
        Ok(exe) if exe.parent().is_some_and(|d| d.ends_with("target/release") || d.ends_with("target/debug")) => {
            r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe".to_string()
        }
        _ => app.config().identifier.clone(),
    };
    let xml = toast_xml(title, body, room, channel);
    let shown = (|| -> windows::core::Result<()> {
        let doc = XmlDocument::new()?;
        doc.LoadXml(&HSTRING::from(xml))?;
        let notice = ToastNotification::CreateToastNotification(&doc)?;
        ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(app_id))?.Show(&notice)
    })();
    if shown.is_err() {
        // the toast could not be made: the plugin's plain one still tells the member
        let _ = app.notification().builder().title(title).body(body).show();
    }
}

#[cfg(not(windows))]
pub(crate) fn toast_to(app: &AppHandle, title: &str, body: &str, _room: &str, _channel: Option<&str>) {
    let _ = app.notification().builder().title(title).body(body).show();
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn line(id: u64, who: &str, text: &str) -> Value {
        json!({ "id": id, "text": text, "author": { "name": who, "kind": "member" } })
    }

    #[test]
    fn a_notification_carries_castles_address_so_a_late_click_still_opens_chat() {
        let xml = toast_xml("A & B", "<hi> \"there\"", "home", None);
        assert!(xml.contains(r#"activationType="protocol" launch="memorycore-castle://open?room=home""#));
        assert!(xml.contains("A &amp; B") && xml.contains("&lt;hi&gt; &quot;there&quot;"), "text is escaped");
        assert!(xml.contains(r#"<audio silent="true"/>"#), "the Sound choice is the only sound");
    }

    #[test]
    fn a_chat_alert_carries_its_room_in_the_address() {
        assert_eq!(room_url("chat", Some("court")), "memorycore-castle://open?room=chat&channel=court");
        assert_eq!(room_url("chat", Some("Square")), "memorycore-castle://open?room=chat&channel=square");
        assert_eq!(room_url("chat", None), "memorycore-castle://open?room=chat");
        assert_eq!(room_url("chat", Some("../x")), "memorycore-castle://open?room=chat", "only a real room is carried");
        let xml = toast_xml("t", "b", "chat", Some("banquet"));
        assert!(xml.contains(r#"launch="memorycore-castle://open?room=chat&amp;channel=banquet""#), "the & is escaped in the XML");
    }

    #[test]
    fn a_launch_by_castles_address_names_the_chat_room() {
        let args = |a: &str| vec!["castle.exe".to_string(), a.to_string()];
        assert_eq!(wanted_channel(args("memorycore-castle://open?room=chat&channel=court")), Some("court"));
        assert_eq!(wanted_room(args("memorycore-castle://open?room=chat&channel=court")), Some("chat".into()), "room= is still the tab");
        assert_eq!(wanted_channel(args("\"memorycore-castle://open/?room=chat&channel=Square/\"")), Some("square"));
        assert_eq!(wanted_channel(args("memorycore-castle://open/?channel=banquet&room=chat")), Some("banquet"), "either order");
        // older addresses open CHAT with no room named (CHAT keeps the room it shows)
        assert_eq!(wanted_channel(args("memorycore-castle://open?room=chat")), None);
        assert_eq!(wanted_channel(args("memorycore-castle://chat")), None);
        assert_eq!(wanted_channel(args("memorycore-castle://chat/")), None);
        // a channel that is not a room, or on another tab, or no address at all
        assert_eq!(wanted_channel(args("memorycore-castle://open?room=chat&channel=cellar")), None);
        assert_eq!(wanted_channel(args("memorycore-castle://open?room=chat&channel=")), None);
        assert_eq!(wanted_channel(args("memorycore-castle://open?room=chat&channel=../court")), None);
        assert_eq!(wanted_channel(args("memorycore-castle://open?room=home&channel=court")), None);
        assert_eq!(wanted_channel(args("memorycore-castle://chat?channel=court")), None);
        assert_eq!(wanted_channel(args("--sign-in")), None);
    }

    #[test]
    fn an_alert_names_the_room_it_came_from() {
        let in_room = |id: u64, who: &str, text: &str, room: &str| json!({ "id": id, "text": text, "room": room, "author": { "name": who } });
        let (title, body) = summary(&[in_room(1, "Rin", "hello", "square")], &[]).unwrap();
        assert_eq!((title.as_str(), body.as_str()), ("New in the Town Square", "Rin: hello"));
        let (title, _) = summary(&[in_room(1, "Rin", "hi", "court")], &[]).unwrap();
        assert_eq!(title, "New in the Ruler's Court");
        // no room on the line (an older Portfolio) or one that is not a room: the Banquet
        let (title, _) = summary(&[line(1, "Rin", "hi")], &[]).unwrap();
        assert_eq!(title, "New in the Lord's Banquet");
        assert_eq!(room_of(&json!({ "room": "cellar" })), "banquet");
        assert_eq!(room_of(&json!({ "room": "COURT" })), "court");
        assert_eq!(told_room(&[in_room(1, "a", "b", "square"), in_room(2, "a", "b", "court")]), "court", "the latest line's room");
        assert_eq!(told_room(&[]), "banquet");
        assert_eq!(room_title("square"), "Town Square");
        assert_eq!(room_title("nowhere"), "Lord's Banquet");
        // a reaction names its room too
        let before = json!({"id": 4, "text": "my line", "room": "court", "reactions": [{"emoji": "👍", "count": 1, "mine": false}]});
        let after = json!({"id": 4, "text": "my line", "room": "court", "reactions": [{"emoji": "👍", "count": 2, "mine": false}]});
        let (title, _) = reaction_news(&[(before, after)], &[4]).unwrap();
        assert_eq!(title, "A reaction in the Ruler's Court");
    }

    #[test]
    fn a_launch_by_castles_address_names_the_room() {
        let args = |a: &str| vec!["castle.exe".to_string(), a.to_string()];
        assert_eq!(wanted_room(args("memorycore-castle://open?room=home")), Some("home".into()));
        assert_eq!(wanted_room(args("\"MEMORYCORE-CASTLE://open?room=Market/\"")), Some("market".into()));
        assert_eq!(wanted_room(args("memorycore-castle://chat")), Some("chat".into()), "the first version's address still works");
        assert_eq!(wanted_room(args("memorycore-castle://open?room=../x")), None);
        assert_eq!(wanted_room(args("memorycore-castle://open?room=")), None);
        // the forms Windows really passes for a clicked notification (checked on Windows 10: it inserts
        // a "/" after "open", and may end the address with one)
        assert_eq!(wanted_room(args("memorycore-castle://open/?room=chat")), Some("chat".into()));
        assert_eq!(wanted_room(args("memorycore-castle://open/?room=chat/")), Some("chat".into()));
        assert_eq!(wanted_room(args("\"memorycore-castle://open/?room=home\"")), Some("home".into()));
        assert_eq!(wanted_room(args("memorycore-castle://chat/")), Some("chat".into()));
        assert_eq!(wanted_room(args("memorycore-castle://open/?room=../x")), None);
        assert_eq!(wanted_room(args("memorycore-castle://open/?foo=bar")), None);
        assert_eq!(wanted_room(args("--sign-in")), None);
    }

    #[test]
    fn the_sound_list_is_the_pack_plus_whatever_the_member_added() {
        let none = sound_choices(None);
        assert_eq!(none[0].id, "windows");
        assert!(none.iter().any(|c| c.id == DEFAULT_SOUND), "the default is always offered");
        let dir = std::env::temp_dir().join(format!("castle-alert-sounds-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("My Ping.wav"), vec![0u8; 100]).unwrap();
        std::fs::write(dir.join("notes.txt"), b"not a sound").unwrap();
        let with = sound_choices(Some(&dir));
        let mine = with.iter().find(|c| c.id == "file:My Ping.wav").expect("their own wav is offered");
        assert_eq!((mine.label.as_str(), mine.built_in), ("My Ping", false));
        assert!(!with.iter().any(|c| c.id.contains("notes")), "only .wav files are offered");
        assert_eq!(wav_for("file:My Ping.wav", Some(&dir)).map(|b| b.len()), Some(100));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_choice_can_only_name_a_wav_inside_the_sounds_folder() {
        for bad in ["file:..\\secret.wav", "file:/etc/x.wav", "file:C:\\x.wav", "file:a.txt", "file:", "nope"] {
            assert!(wav_for(bad, Some(std::path::Path::new("."))).is_none(), "{bad} must not resolve");
        }
        assert!(wav_for("glass", None).is_some_and(|b| b.starts_with(b"RIFF")), "the pack is real WAV data");
        assert!(wav_for("windows", None).is_none(), "Windows' own sound is not a file");
    }

    #[test]
    fn a_sound_is_kept_once_however_often_it_plays() {
        let dir = std::env::temp_dir().join(format!("castle-kept-sounds-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut sounds = kept::Sounds::new();
        let pack = sounds.get("glass", None).unwrap();
        assert!((0..1000).all(|_| sounds.get("glass", None).unwrap().as_ptr() == pack.as_ptr()));

        std::fs::write(dir.join("Mine.wav"), vec![1u8; 100]).unwrap();
        let own = sounds.get("file:Mine.wav", Some(&dir)).unwrap();
        assert!((0..1000).all(|_| sounds.get("file:Mine.wav", Some(&dir)).unwrap().as_ptr() == own.as_ptr()));

        // changed on the disk: the new sound is heard, and that one is kept from then on
        std::fs::write(dir.join("Mine.wav"), vec![2u8; 120]).unwrap();
        let changed = sounds.get("file:Mine.wav", Some(&dir)).unwrap();
        assert_eq!(changed.to_vec(), vec![2u8; 120]);
        assert_eq!(sounds.get("file:Mine.wav", Some(&dir)).unwrap().as_ptr(), changed.as_ptr());
        // the same length, changed at another time
        std::fs::write(dir.join("Mine.wav"), vec![3u8; 120]).unwrap();
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(10);
        std::fs::File::options().write(true).open(dir.join("Mine.wav")).unwrap().set_modified(later).unwrap();
        assert_eq!(sounds.get("file:Mine.wav", Some(&dir)).unwrap().to_vec(), vec![3u8; 120]);

        std::fs::remove_file(dir.join("Mine.wav")).unwrap();
        assert!(sounds.get("file:Mine.wav", Some(&dir)).is_none(), "a sound that is gone falls back to the default");
        assert!(sounds.get("file:../Mine.wav", Some(&dir)).is_none());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_kept_sound_is_let_go_only_when_it_has_long_stopped() {
        use std::sync::{Arc, Weak};
        let dir = std::env::temp_dir().join(format!("castle-let-go-sounds-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut sounds = kept::Sounds::new();
        let start = std::time::Instant::now();
        let mut play = |n: usize, at: std::time::Duration| -> Weak<[u8]> {
            std::fs::write(dir.join(format!("{n}.wav")), vec![n as u8; 100]).unwrap();
            let sound = sounds.get(&format!("file:{n}.wav"), Some(&dir)).unwrap();
            let kept::Sound::Own(wav) = &sound else { panic!("a file of the member's own") };
            let seen = Arc::downgrade(wav);
            sounds.started(sound, start + at);
            seen
        };
        let first = play(0, std::time::Duration::ZERO);
        // more sounds than are kept, all within the rest: the first is out of the list, but still there
        let rest: Vec<_> = (1..=kept::MOST).map(|n| play(n, std::time::Duration::from_secs(1))).collect();
        assert!(first.upgrade().is_some() && rest.iter().all(|w| w.upgrade().is_some()));
        // long after another took its place it goes, so the memory stays bounded; the one playing never does
        let last = play(kept::MOST + 1, std::time::Duration::from_secs(1) + kept::REST);
        assert!(first.upgrade().is_none() && last.upgrade().is_some());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn several_lines_are_counted_and_the_latest_is_shown() {
        let (_, body) = summary(&[line(1, "Kiyo", "a"), line(2, "Alice", "b")], &[]).unwrap();
        assert_eq!(body, "2 new messages. Latest, Alice: b");
    }

    #[test]
    fn the_members_own_lines_never_alert() {
        assert!(summary(&[line(7, "Bernard", "hi")], &[7]).is_none());
        let (_, body) = summary(&[line(7, "Bernard", "hi"), line(8, "Kiyo", "hey")], &[7]).unwrap();
        assert_eq!(body, "Kiyo: hey");
        assert!(summary(&[], &[]).is_none());
    }

    #[test]
    fn long_and_empty_lines_are_handled() {
        let long = "x".repeat(200);
        let (_, body) = summary(&[line(1, "Kiyo", &long)], &[]).unwrap();
        assert_eq!(body.chars().count(), "Kiyo: ".len() + PREVIEW + 1);
        assert!(body.ends_with('…'));
        let (_, body) = summary(&[json!({ "id": 2, "text": "", "author": { "name": "  " } })], &[]).unwrap();
        assert_eq!(body, "Someone: sent a picture or a voice line");
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|n| n.to_string()).collect()
    }

    #[test]
    fn a_name_counts_only_as_a_whole_word() {
        let heard = names(&["Kiyo", "Ali"]);
        assert!(names_someone("hi Kiyo, how are you?", &heard));
        assert!(names_someone("@kiyo look at this", &heard), "case aside, an @ in front is fine");
        assert!(names_someone("thanks KIYO!", &heard));
        assert!(!names_someone("Kiyoraka pushed the PR", &heard), "not inside a longer word");
        assert!(!names_someone("Alice said hello", &heard), "Ali is not inside Alice");
        assert!(names_someone("Ali: are you there", &heard));
    }

    #[test]
    fn a_name_of_two_words_is_heard_as_a_phrase() {
        let heard = names(&["Alice Test"]);
        assert!(names_someone("what do you think, alice   test?", &heard), "spacing aside");
        assert!(!names_someone("Alice is a test", &heard));
        assert!(!names_someone("Alice Tester", &heard));
    }

    #[test]
    fn no_names_hear_nothing() {
        assert!(!names_someone("hello everyone", &[]));
        assert!(!names_someone("hello everyone", &names(&["", "   "])), "empty names never match everything");
        assert!(!names_someone("", &names(&["Kiyo"])));
    }

    #[test]
    fn a_reply_to_my_line_counts_and_only_others_reactions_are_news() {
        use serde_json::json;
        assert!(replies_to(&json!({"id": 9, "replyTo": {"id": 4, "name": "Me", "text": "hi"}}), &[4]));
        assert!(!replies_to(&json!({"id": 9, "replyTo": {"id": 5}}), &[4]));
        assert!(!replies_to(&json!({"id": 9}), &[4]));
        let before = json!({"id": 4, "text": "my line", "reactions": [{"emoji": "👍", "count": 1, "mine": false}]});
        let after = json!({"id": 4, "text": "my line", "reactions": [{"emoji": "👍", "count": 2, "mine": false}]});
        let (title, body) = reaction_news(&[(before.clone(), after)], &[4]).unwrap();
        assert_eq!(title, "A reaction in the Lord's Banquet", "a line with no room is the Banquet's");
        assert!(body.contains("👍") && body.contains("my line"));
        // the member's own tap is not news
        let mine = json!({"id": 4, "text": "my line", "reactions": [{"emoji": "👍", "count": 2, "mine": true}]});
        assert!(reaction_news(&[(before.clone(), mine)], &[4]).is_none());
        // someone else's line is not the member's news
        let other = json!({"id": 7, "text": "x", "reactions": [{"emoji": "👍", "count": 5, "mine": false}]});
        assert!(reaction_news(&[(json!({"id": 7}), other)], &[4]).is_none());
    }
}
