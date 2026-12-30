//! Castle's settings for this machine: one JSON file in the app config folder.
//! Keys never live here; they are kept by Windows Credential Manager (key.rs).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const FILE_NAME: &str = "settings.json";

/// Which AI CLI runs inside Castle. Each signs in with the member's own account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Cli {
    #[default]
    Claude,
    Codex,
    /// Google's Antigravity CLI (`agy`): personal Google accounts left Gemini CLI for it.
    Gemini,
    /// xAI's Grok Build (`grok`).
    Grok,
}

impl Cli {
    /// Every provider, in the order Settings and Setup show them.
    pub const ALL: [Cli; 4] = [Cli::Claude, Cli::Codex, Cli::Gemini, Cli::Grok];

    /// The command name looked up on PATH.
    pub const fn command(self) -> &'static str {
        match self {
            Cli::Claude => "claude",
            Cli::Codex => "codex",
            Cli::Gemini => "agy",
            Cli::Grok => "grok",
        }
    }

    /// The name written in settings.json and sent to the screens ("claude", "codex", "gemini", "grok").
    pub const fn id(self) -> &'static str {
        match self {
            Cli::Claude => "claude",
            Cli::Codex => "codex",
            Cli::Gemini => "gemini",
            Cli::Grok => "grok",
        }
    }

    /// The provider an id names, None for any other word.
    pub fn from_id(id: &str) -> Option<Cli> {
        Cli::ALL.into_iter().find(|cli| cli.id() == id)
    }

    /// The name shown on the companion's chip.
    pub fn label(self) -> &'static str {
        match self {
            Cli::Claude => "Claude Code",
            Cli::Codex => "Codex",
            Cli::Gemini => "Gemini",
            Cli::Grok => "Grok",
        }
    }

    /// The option that hands the CLI Castle's boot file as a system prompt. Only Claude Code has
    /// one; the others read the block Castle writes into the folder's instructions file.
    pub fn boot_flag(self) -> Option<&'static str> {
        match self {
            Cli::Claude => Some("--append-system-prompt-file"),
            Cli::Codex | Cli::Gemini | Cli::Grok => None,
        }
    }

    /// Whether the CLI can be kept apart from the member's personal setup (setting sources, its own
    /// MCP list, no CLAUDE.md): only Claude Code has those options.
    pub fn isolates(self) -> bool {
        match self {
            Cli::Claude => true,
            Cli::Codex | Cli::Gemini | Cli::Grok => false,
        }
    }

    /// Whether Castle names a fresh session's id up front, so its record is known exactly.
    pub fn pins_id(self) -> bool {
        match self {
            Cli::Claude | Cli::Grok => true,
            Cli::Codex | Cli::Gemini => false,
        }
    }

    /// The word that runs the CLI once without a terminal; None when it has no such mode.
    #[allow(dead_code)] // read by the background runs once Task 8 gives Grok its own
    pub fn headless(self) -> Option<&'static str> {
        match self {
            Cli::Claude | Cli::Grok => Some("-p"),
            Cli::Codex => Some("exec"),
            Cli::Gemini => None,
        }
    }

    /// Whether the CLI draws pictures on its own plan (Codex); the others draw with the OpenAI key.
    pub fn draws_itself(self) -> bool {
        match self {
            Cli::Codex => true,
            Cli::Claude | Cli::Gemini | Cli::Grok => false,
        }
    }
}

/// A button the member added to the quick-action row: its label and the words it types.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickAction {
    pub label: String,
    pub command: String,
}

/// Whether version `a` ("0.10.2") is newer than `b` ("0.9.3"), number by number; anything that is
/// not a version is never newer.
pub fn version_newer(a: &str, b: &str) -> bool {
    let parts = |v: &str| -> Option<Vec<u64>> { v.trim().trim_start_matches('v').split(['.', '-', '+']).take(3).map(|p| p.parse().ok()).collect() };
    match (parts(a), parts(b)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

/// The version a newer Castle last opened these settings with, when it is newer than this one.
pub fn used_by_newer(settings: &Settings) -> Option<String> {
    settings.last_seen_version.clone().filter(|seen| version_newer(seen, env!("CARGO_PKG_VERSION")))
}

/// Castle's rooms (HOME is always there). Every one but the house (rooms.rs `HOUSE`) can be
/// removed: the tab is gone and nothing runs for it; the member's things in it stay.
pub const ROOMS: [&str; 23] = ["widgets", "theme", "apps", "myprofile", "diary", "projects", "library", "appearance", "studio", "story", "world", "chat", "dev", "market", "messaging", "automations", "calendar", "finance", "worldsmith", "scriptorium", "photo", "music", "command"];
/// Tiles that open the BROWSER window rather than a room (launcher.js windowRoom): pinnable too.
pub const WINDOW_TILES: [&str; 2] = ["browser", "artifacts"];
/// Rooms not installed at first: they wait for the member's own Add in Settings > Rooms, for a new
/// Castle and for one that never stored a choice for them.
const ROOMS_OFF_AT_FIRST: [&str; 9] = ["library", "market", "messaging", "automations", "calendar", "finance", "worldsmith", "scriptorium", "command"];

pub const DEFAULT_WORLD: &str = "3d/floating-isles";
pub const CAMERAS: [&str; 4] = ["director", "follow", "wide", "orbit"];
pub const SHOTS: [&str; 5] = ["follow", "wide", "close", "orbit", "crane"];
pub const GLIDES: [&str; 3] = ["glide", "cut", "mix"];

/// A world id: "3d/<slug>", "2d/<slug>" or "my/<slug>" - lowercase letters, digits and dashes.
pub fn is_world_id(id: &str) -> bool {
    let Some((kind, slug)) = id.split_once('/') else { return false };
    ["3d", "2d", "my"].contains(&kind)
        && (1..=48).contains(&slug.len())
        && slug.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !slug.starts_with('-')
}

/// One screen's WORLD: which world, how the camera films it, and whether it is on. The screen is
/// found again by its name, then by its size and place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WorldScreen {
    pub screen: String,
    pub width: u32,
    pub height: u32,
    pub x: i32,
    pub y: i32,
    pub world: String,
    pub camera: String,
    pub on: bool,
    /// Each camera view holds hold_min..hold_max seconds.
    pub hold_min: u32,
    pub hold_max: u32,
    /// "glide", "cut" or "mix".
    pub glide: String,
    /// The views the director may use.
    pub shots: Vec<String>,
    /// 2D: seconds per picture.
    pub seconds: u32,
    pub shuffle: bool,
}

impl Default for WorldScreen {
    fn default() -> Self {
        Self {
            screen: String::new(),
            width: 0,
            height: 0,
            x: 0,
            y: 0,
            world: DEFAULT_WORLD.into(),
            camera: "director".into(),
            on: false,
            hold_min: 8,
            hold_max: 20,
            glide: "mix".into(),
            shots: SHOTS.iter().map(|s| s.to_string()).collect(),
            seconds: 15,
            shuffle: true,
        }
    }
}

impl WorldScreen {
    pub fn normalized(mut self) -> Self {
        if !is_world_id(&self.world) {
            self.world = DEFAULT_WORLD.into();
        }
        if !CAMERAS.contains(&self.camera.as_str()) {
            self.camera = "director".into();
        }
        if !GLIDES.contains(&self.glide.as_str()) {
            self.glide = "mix".into();
        }
        self.hold_min = self.hold_min.clamp(3, 120);
        self.hold_max = self.hold_max.clamp(3, 120);
        if self.hold_min > self.hold_max {
            std::mem::swap(&mut self.hold_min, &mut self.hold_max);
        }
        let mut shots: Vec<String> = SHOTS.iter().filter(|s| self.shots.iter().any(|t| t == *s)).map(|s| s.to_string()).collect();
        if shots.is_empty() {
            shots = SHOTS.iter().map(|s| s.to_string()).collect();
        }
        self.shots = shots;
        self.seconds = self.seconds.clamp(4, 120);
        self
    }
}

/// The WORLD room: each screen's world, and the music.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WorldSettings {
    pub music: bool,
    /// 0.0 to 1.0.
    pub volume: f32,
    /// Extra picture folders for the 2D slideshow, beside the memory folder's own pictures.
    pub folders: Vec<String>,
    /// One entry per screen the member has set; a screen with no entry stays off.
    pub screens: Vec<WorldScreen>,
}

impl Default for WorldSettings {
    fn default() -> Self {
        // a fresh install starts quiet: the member turns the music on (a saved file keeps its choice)
        Self { music: false, volume: 0.5, folders: Vec::new(), screens: Vec::new() }
    }
}

/// The keys that start and stop Chat's mic, set on Settings > Chat > Mic: the key by its
/// KeyboardEvent code (KeyA..KeyZ, Digit0..Digit9), with ⌘ on a Mac (Ctrl elsewhere) always held,
/// plus Shift and/or Alt. None (the default) is ⌘⇧M / Ctrl+Shift+M.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MicShortcut {
    pub code: String,
    pub shift: bool,
    pub alt: bool,
}

impl MicShortcut {
    /// A letter or a digit key; anything else is no choice.
    fn known(&self) -> bool {
        let code = self.code.as_str();
        let one = |rest: &str, ok: fn(char) -> bool| rest.len() == 1 && rest.chars().all(ok);
        code.strip_prefix("Key").is_some_and(|r| one(r, |c| c.is_ascii_uppercase()))
            || code.strip_prefix("Digit").is_some_and(|r| one(r, |c| c.is_ascii_digit()))
    }
}

/// One alert source's choices, set on Settings > Alerts. A field left out (None) keeps the source's
/// own default, so a source added later by a theme or a new feature works before it is ever set.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AlertRule {
    pub notify: Option<bool>,
    pub sound: Option<bool>,
    pub sound_name: Option<String>,
}

/// Someone the member approved to message the Castle's WhatsApp number besides themselves.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct WhatsAppGuest {
    pub chat_id: String,
    pub name: String,
    /// the phone digits behind the chat, when WhatsApp gave them
    pub digits: Option<String>,
    /// seconds since 1970
    pub approved_at: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// The member's MemoryCore folder: the companion's session runs here.
    pub memory_folder: Option<String>,
    pub cli: Cli,
    pub automations_paused: bool,
    pub automations_commands: Vec<String>,
    pub companion_name: Option<String>,
    /// A ruler's own name for their Castle, said in the top bar (MEMORYCORE <name>); only a ruler's
    /// top bar uses it (usertype.js). Letters, digits and spaces, at most 20; None = the rank.
    pub castle_name: Option<String>,
    pub member_name: Option<String>,
    pub relationship_style: Option<String>,
    pub theme: Option<String>,
    /// Off until the member turns it on.
    pub start_with_windows: bool,
    /// Start the companion's session when Castle opens.
    pub start_session_on_launch: bool,
    /// The top bar's minus button minimises Castle to the taskbar. Off (the default), it hides
    /// Castle to the tray icon, as before.
    pub minimize_to_taskbar: bool,
    /// Windows: WebView2 draws with GPU compositing (on, the default). Off starts it with
    /// `--disable-gpu-compositing`, for the frozen mouse cursor some AMD cards show (issue #82);
    /// read once at start (apply_gpu_choice), so a change needs Quit and start again.
    pub gpu_compositing: bool,
    /// An official build installs a newer Castle by itself (the diary saved first, as Update now
    /// does), only while the companion is not working. Off (the default), the top bar offers it.
    pub update_by_itself: bool,
    /// The companion dreams once a night by itself (the page's src/components/dream/night.js), only while
    /// Castle is open and nothing runs. Off (the default), because a dream spends the member's plan.
    pub dream_at_night: bool,
    /// A client edition sends the problems it meets to Kiyo (problems.rs): the error alone, scrubbed.
    /// On by default; the public Castle never sends, whatever this says.
    pub problem_reports: bool,
    /// What the public Castle does about a problem it met itself (reports.rs): "ask" each time, "itself",
    /// "never", or "" while the member was not asked yet. Nothing is sent before they choose.
    pub report_problems: String,
    /// A sound, and a desktop notification, when a new line arrives in the chat room while the
    /// member is not looking at CHAT. The notification is on by default; the sound is off by default
    /// (it plays through Windows' quiet hours); each has its own switch in Settings > Rooms.
    pub alert_sound: bool,
    /// which sound: "windows" (Windows' own notification sound) or one of Castle's own (see roomalert::SOUNDS)
    pub alert_sound_name: String,
    pub alert_notify: bool,
    /// "all" (every new line, the default) or "named" (only a line that names the member or
    /// their companion, as a whole word): which lines the chat alerts tell about.
    pub alert_when: String,
    /// Also tell the member when someone reacts to one of their lines (off by default; needs a
    /// room that offers reactions).
    pub alert_reactions: bool,
    /// Every other alert source's rule, by the source's id (see alerts.rs). "chat" keeps the four
    /// fields above, so an older settings file reads exactly as it did.
    pub alerts: BTreeMap<String, AlertRule>,
    /// The companion may draw a picture in the chat room when someone asks (off by default), at
    /// most this many a day (0..5, under the room's own cap), at this quality when the drawing
    /// spends the member's ChatGPT key ("low" or "medium"; Codex uses the subscription).
    pub room_pictures_on: bool,
    pub room_pictures_per_day: u32,
    pub room_picture_quality: String,
    /// The companion may speak a short line aloud in the chat room with the member's ElevenLabs
    /// key (off by default), at most this many a day (0..5, under the room's own cap), in this
    /// ElevenLabs voice (none = the member's preferred voice).
    pub room_voices_on: bool,
    pub room_voices_per_day: u32,
    pub room_voice_id: Option<String>,
    /// The member's preferred ElevenLabs voice for all of Castle: the voice helper in every session,
    /// a brain's replies, and the room when it has no voice of its own (none = the default voice).
    pub voice_id: Option<String>,
    /// The companion brings its life into the chat room: a shelf of notes it chose, in private,
    /// from its diary and the rest of its memory (off by default; roomshelf.rs).
    pub room_shelf_on: bool,
    /// The companion wakes in a new mood every day, written by the member's own CLI (mood.rs).
    pub daily_mood_on: bool,
    /// The companion's heart (heart.rs): a feeling of the moment with a cause, under the day's mood.
    /// On by default; off, no heart block at wake, no per-message line, nothing in the room.
    pub heart_on: bool,
    /// The feelings it may feel (heart::all_feelings by default); the member may switch any off.
    pub heart_feelings: Vec<String>,
    /// It may say a heavy feeling (worried, sad, hurt, jealous, lonely, worn) aloud, and the room
    /// may hear one. Off by default: heavy feelings stay in the undertone.
    pub heart_heavy_aloud: bool,
    /// In the Marketplace town, the shopkeeper explains items and answers questions through one short
    /// run of the member's own CLI (keeper.rs). Off: the item's own description shows instead.
    pub keeper_speaks: bool,
    /// The companion is told the day, the date, the hour and the period with every message, and hears
    /// when the period changes (clock.rs): the message hook for Claude Code, the wake greeting for the others.
    pub tell_time: bool,
    /// Waking the companion hands it a short brief from the memory database (briefing.rs): the last
    /// diary page, the reminders due, each active project's next task.
    pub wake_brief: bool,
    /// How many tokens of session notes wake, newest first; the rest are listed by title. 0: all of them.
    pub wake_note_tokens: u32,
    /// The companion may propose skills (forge.rs); each waits for the member's Approve. Mirrored into
    /// the memory database's castle_switches for the door.
    pub forge_proposals: bool,
    /// The DEV projects whose companion commits each finished task by itself (the commit skill); every
    /// other project commits only when asked. Off for every project until ticked.
    pub dev_auto_commit: Vec<String>,
    /// Optional local-time clock immediately before the top bar's music controls.
    pub display_clock: bool,
    /// "12h" or "24h".
    pub clock_format: String,
    /// Use VoiceStudio, a text-to-speech app the member runs on this same computer, as STUDIO's Voice
    /// power. Off until the member turns it on: Castle then never talks to it.
    pub voicestudio_on: bool,
    /// MemoryCore in your pocket: let the member text their own companion's real session from
    /// Telegram. Off until switched on; the bot token lives in Windows Credential Manager.
    pub telegram_bridge_on: bool,
    /// The one chat id (as text) the bridge answers, set by telegram_bridge_approve once the
    /// member approves whoever first messaged the bot. None: nothing is answered yet.
    pub telegram_bridge_chat_id: Option<String>,
    /// MemoryCore in your pocket, Discord: same idea as the Telegram switch, but a Gateway
    /// WebSocket DM instead of long-polling.
    pub discord_bridge_on: bool,
    /// The one DM channel id the bridge answers, set by discord_bridge_approve.
    pub discord_bridge_channel_id: Option<String>,
    /// MemoryCore in your pocket, WhatsApp: no token here - the "credential" is the QR-paired
    /// session itself, kept in the settings folder's whatsapp-auth. Unofficial, ban risk.
    pub whatsapp_bridge_on: bool,
    /// The chat id (a WhatsApp JID) of the member's own number - "Me": the one chat whose words
    /// reach the companion's real session. Set by whatsapp_bridge_approve / _make_me.
    pub whatsapp_bridge_chat_id: Option<String>,
    /// The name WhatsApp gave the member's own chat, for the Approved numbers list.
    pub whatsapp_bridge_me_name: Option<String>,
    /// The phone digits behind the member's own chat, when WhatsApp gave them: the same person is
    /// known by them even when the chat id changes.
    pub whatsapp_bridge_me_digits: Option<String>,
    /// People the member approved to message the Castle's WhatsApp number besides themselves.
    /// They are answered by a guest-only run (bridges/guests.rs), never by the companion's real
    /// session. Re-pairing the number keeps them; only Remove lets one go.
    pub whatsapp_guests: Vec<WhatsAppGuest>,
    /// Whether HOME shows the USAGE card at all. On by default; off hides the whole card and Castle
    /// asks neither CLI.
    pub show_usage_card: bool,
    /// A theme's living wallpaper on HOME (its `motionVideo` loop, or its drawn `motion`): on by
    /// default since Nov 20 2026; off, HOME shows the still picture and nothing is loaded. A new
    /// name, so the old `wallpaperMotion: false` every settings file carries never keeps it off.
    pub living_wallpaper: bool,
    /// A theme's looping sound on HOME (its `motionSound`: the shores' waves, the river): on by
    /// default since Nov 20 2026, at a share of the music slider's level; off, nothing is fetched.
    pub wallpaper_sound: bool,
    /// The top bar's speaker: the whole Castle is silent (sound.rs). Changed only by its own command
    /// (sound_set), never by the Settings page. Off at first: the sound is on.
    pub sound_silent: bool,
    /// While Castle is silent, the pages in BROWSER are too. On at first.
    pub sound_silences_browser: bool,
    /// The id of the companion's room key Castle made on the Portfolio (so it can be removed again).
    pub room_companion_key_id: Option<String>,
    /// The name that key carries in the room (a rename in Settings remakes the key).
    pub room_companion_name: Option<String>,
    pub world: WorldSettings,
    /// The name of the screen Castle itself lives on ("" = wherever it opens, the primary screen).
    pub castle_screen: String,
    /// How much of that screen Castle takes: "fullscreen" (macOS: its own Space), "full"
    /// (or "" from older files: full width), "left", "right"
    /// (half the screen) or "free" (the member drags the edges; `window_bounds` keeps the size).
    pub window_layout: String,
    /// The free layout's last place and size: x, y, width, height in physical pixels.
    pub window_bounds: Option<[i32; 4]>,
    /// The layout to return to when the member leaves full screen ("" = full width).
    pub window_layout_before: String,
    /// True once the first-run setup has finished.
    pub setup_done: bool,
    /// The member's own quick-action buttons, after Castle's built-in ones.
    pub quick_actions: Vec<QuickAction>,
    /// Back up the memory to the member's private GitHub repository after every Save diary.
    pub backup_after_diary: bool,
    /// The companion in the Foundation chat room: "off", "named" (answers when its name is
    /// said) or "joins" (joins in now and then).
    pub room_companion_mode: String,
    /// Which rooms are available (every one in ROOMS, on by default).
    pub rooms: std::collections::BTreeMap<String, bool>,
    /// How the STORY stage looks: one of STORY_LOOKS.
    pub story_look: String,
    /// The last Castle version whose "What's new" the member was shown (None before the first launch).
    pub last_seen_version: Option<String>,
    /// The Neural Link: the member's own terminals leave each other notes in <memory>/link/.
    pub link_on: bool,
    /// The room companion may pass the member's own words to the workspace (off until ticked).
    pub room_may_pass: bool,
    /// The port of the member's database, fixed once chosen (None until the engine is installed
    /// or an existing one is chosen). Rust's to keep: the page never writes it.
    pub db_port: Option<u16>,
    /// True when the member uses a MySQL / MariaDB that was already on this PC (XAMPP).
    pub db_external: bool,
    /// Leave Castle's database engine running after Castle closes (off: it stops with Castle).
    pub db_keep_running: bool,
    /// Castle reads the memory from the database when it wakes the companion and starts her
    /// with it already loaded (Claude Code). Off: she loads it herself with `castle-memory boot`.
    pub db_boot_at_wake: bool,
    /// True once the member has answered the one-time offer to move the memory into a database
    /// (either button), or finished a setup that showed it.
    pub db_offer_seen: bool,
    /// The DEV tab's open projects, one folder per tab (at most `dev_tabs::SLOTS`); empty = closed.
    pub dev_tabs: Vec<Option<String>>,
    /// Each DEV tab's number within its project ("shop · 2"), by slot; 0 or missing = not kept yet.
    pub dev_tab_numbers: Vec<u32>,
    /// The DEV tab's recent projects, newest first (at most `dev_tabs::RECENT`).
    pub dev_projects: Vec<String>,
    /// Each DEV project's own database logins, by `dev_tabs::same_folder_key` (the Database panel's
    /// form). Never a password: those are kept by Windows Credential Manager / the Keychain.
    pub project_databases: BTreeMap<String, ProjectDb>,
    /// Each DEV project's run command the member typed (folder -> command), for its Run panel
    /// (dev_run.rs). Kept by the Run panel's own commands, never by the Settings page.
    pub dev_run_commands: Vec<(String, String)>,
    /// The found run commands the member allowed, as `folder|command` (dev_run::trust_key): a
    /// command found in a project's files asks once before its first run there.
    pub dev_run_trusted: Vec<String>,
    /// Castle's session is only this companion: the member's personal Claude Code setup (its
    /// own CLAUDE.md, hooks and plugins) is left out, and Castle hands the companion her
    /// instructions itself. Off by default; for a PC where that setup is another companion.
    pub only_this_companion: bool,
    /// How the DIARY room is read: one of DIARY_LOOKS.
    pub diary_look: String,
    /// How the main session starts: one of MAIN_STARTS - `continue` picks the last talk up,
    /// `rested` picks it up unless it has been quiet REST_HOURS (a fresh session wakes from the
    /// memory and costs far fewer tokens than reading a long talk back), `fresh` always starts new.
    pub main_start: String,
    /// A Claude Code session whose model has used up its own weekly share (Claude's per-model limit)
    /// starts on another model until the share opens again (model_pick.rs). On by default.
    pub share_fallback: bool,
    /// Claude Code starts with `--dangerously-skip-permissions`: no prompt before any tool runs.
    /// Off by default; the member's own `defaultMode` never reaches a session Castle keeps apart.
    pub claude_skip_permissions: bool,
    /// Claude Code starts with `--chrome`, so Claude in Chrome is there beside Castle's own MCP list.
    pub claude_chrome: bool,
    /// The member's own arguments for every Claude Code session Castle starts, one token each
    /// (launch.rs checks them, on save and again as they are used).
    pub claude_arguments: Vec<String>,
    /// The member's own variables for those sessions: name, value. Never a key (launch.rs).
    pub claude_variables: Vec<(String, String)>,
    /// HOME's session starts with `--remote-control <name>` (Claude Code only), so the Claude app on a
    /// phone finds it, under the same name again after every wake and Start fresh. DEV tabs never get it.
    pub claude_remote_control: bool,
    /// The name the phone shows; empty means the companion's name (remote_control_name).
    pub claude_remote_control_name: String,
    /// Codex starts with `--search`, so ChatGPT has its live web search tool in every session Castle
    /// starts (HOME, the side rooms and DEV tabs); on by default, as Claude Code has its own.
    pub codex_search: bool,
    /// COMMAND's "This computer is a node": Castle runs a node on this computer while Castle is open (this_node.rs).
    pub this_node: bool,
    /// Settings this Castle does not know (a newer Castle's), kept as they are and written back on
    /// every save, so an older Castle opening this file never resets what a newer one chose.
    #[serde(flatten)]
    pub unknown: BTreeMap<String, serde_json::Value>,
    /// Where a link clicked in a chat opens: one of LINK_OPENS - `castle` the BROWSER window,
    /// `system` the member's own browser, `ask` a small menu each time.
    pub link_open: String,
    /// The BROWSER window's pages keep their sign-ins between runs (off: every page is private).
    pub browser_remember: bool,
    /// BROWSER's tabs come back after the window closes, Castle quits, crashes or updates, like Chrome
    /// (browser_session.rs): private tabs never, and nothing while Remember sign-ins is off. On at first.
    pub browser_restore: bool,
    /// Private browsing (Remember sign-ins off) is remembered for the member's own companion: kept in
    /// their own memory database for 30 days, never in any history, read only for their profile.
    /// Off until the member turns it on.
    pub browser_private_remember: bool,
    /// MY PROFILE's month reading takes in the member's normal browsing and searches (visits are
    /// kept for it while Remember sign-ins is on). On by default (his word, Nov 25 2026: "they
    /// should"); private browsing joins only with its own switch above.
    pub browser_profile_read: bool,
    /// The browser's first-open welcome: each step (history, bookmarks, passwords, sitecheck) answered
    /// `yes` or `skip`; a step with no answer is offered. Settings' Bring things from Chrome clears skips.
    pub browser_welcome: BTreeMap<String, String>,
    /// The companion checks the sites opened in the browser (visits kept, a new sign-in page asked about)
    /// without the Sentinel's helper. Off until the member says yes.
    pub browser_site_check: bool,
    /// The browser refuses the ads and trackers a page pulls in from other sites, by Castle's own
    /// rules and what it learns here (browser_ads.rs, Windows). Off until the member switches it on.
    pub browser_block_ads: bool,
    /// The member's own SoftEther server for BROWSER's VPN (browser_vpn.rs): its address, port, hub
    /// and user; its password is in the Credential Manager. Empty until the member writes one.
    pub browser_vpn_host: String,
    pub browser_vpn_port: u16,
    pub browser_vpn_hub: String,
    pub browser_vpn_user: String,
    /// The member's own lists for it: hosts always refused, and hosts never refused.
    pub browser_ads_block: Vec<String>,
    pub browser_ads_allow: Vec<String>,
    /// The member's own search sites (browser_sites.rs), one per line: a short name and an address with `%s`.
    pub browser_search_sites: Vec<String>,
    /// What a new tab in the BROWSER window shows: one of BROWSER_NEW_TABS.
    pub browser_new_tab: String,
    /// Where the browser opens: one of BROWSER_OPENS - `window` its own window beside Castle,
    /// `castle` a room inside Castle's own window.
    pub browser_opens: String,
    /// How SCRIPTORIUM is laid out: one of SCRIPTORIUM_LAYOUTS (`classic` at first).
    pub scriptorium_layout: String,
    /// The language the browser translates pages into (browser_translate::LANGUAGES), English first.
    pub browser_language: String,
    /// Sites whose pages are translated by themselves (the browser's Always switch); never added
    /// while Remember sign-ins is off.
    pub browser_translate_sites: Vec<String>,
    /// Where the browser's downloads land (None = the system's Downloads folder).
    pub downloads_folder: Option<String>,
    /// Each download goes into a folder for its type (Video, Music, Documents...). On by default.
    pub downloads_sort: bool,
    /// The video quality last chosen in the downloader (its own command keeps it, never the Settings page).
    pub downloads_video_pick: Option<String>,
    /// Where a browser tab's own window was last left: None until one is first moved or resized.
    /// Kept by that window itself (browser_out.rs), never by the Settings page.
    pub browser_out_place: Option<OutPlace>,
    /// Where each room's own window was last left, by room, and the rooms in one now: those open again
    /// at the next start. Kept by the windows themselves (room_window.rs), never by the Settings page.
    pub room_places: BTreeMap<String, OutPlace>,
    pub rooms_out: Vec<String>,
    /// The companion's emotion engine colours how it talks in the chat room (only its traits'
    /// one-line manner, by audience). On by default; the switch is beside its public card.
    pub emotion_room_voice: bool,
    /// The companion's emotion engine colours how it talks at the MARKET desk - its own switch,
    /// apart from the room's, in MARKET > Settings. On by default.
    pub emotion_market_voice: bool,
    /// How HOME's PROFILE tab shows the emotion engine: one of PROFILE_LOOKS.
    pub profile_look: String,
    /// The keys for Chat's mic (None = ⌘⇧M / Ctrl+Shift+M).
    pub mic_shortcut: Option<MicShortcut>,
    /// The DEV tab's projects folder: new projects are cloned or made in it (or in one of its
    /// folders). None until the member chooses one; there is no default.
    pub dev_root: Option<String>,
    /// The Seedance version the companion's clips are made with (none = the video helper's default).
    pub video_model: Option<String>,
    /// The top bar's tabs in the member's own order (tab ids, dragged into place). Empty means
    /// Castle's own order; a tab not listed (a room added in a later release) follows the listed ones.
    pub tab_order: Vec<String>,
    /// The rooms pinned to the top bar beside HOME and APPS (the room launcher). Every other room opens from
    /// APPS. A settings file without this key gets Castle's first pins; an empty list means none.
    pub pinned_rooms: Vec<String>,
    /// Settings > Models: each kind of session's model and effort, per CLI (model_seats.rs):
    /// cli id -> seat id -> choice. Missing means the seat's default.
    pub model_seats: std::collections::BTreeMap<String, std::collections::BTreeMap<String, crate::model_seats::SeatChoice>>,
    /// The member's own groups for their rooms in APPS (his castle, his rule - Nov 28 2026): the groups'
    /// names and order, and which group each room sits in. Empty means Castle's five groups as built.
    /// The same arrangement is the member's sky in SPACE TECH when they become a ruler.
    pub room_groups: RoomGroups,
    /// WORLDSMITH: the games (lower-case exe names) whose online warning the member said yes to, so
    /// the picker does not ask again until they press Forget (the Keep's S-1128-22, Nov 28 2026).
    pub worldsmith_online_ok: Vec<String>,
    /// HOME's widgets the member switched off in WIDGETS. USAGE is not listed here: its switch is
    /// `show_usage_card`, which also stops Castle asking the CLIs.
    pub widgets_off: Vec<String>,
    /// HOME's widgets that stay hidden until the member switches them on (WIDGET_OPT_IN), so one that
    /// asks for something, like the weather's location, never appears by itself after an update.
    pub widgets_on: Vec<String>,
    /// Each widget's size on HOME: one of WIDGET_SIZES (a widget not listed is "m").
    pub widget_sizes: std::collections::BTreeMap<String, String>,
    /// Where the member put HOME's widgets, per theme id: the widget's top-left corner as
    /// percentages of HOME. A widget not listed keeps the theme's own place.
    pub widget_places: std::collections::BTreeMap<String, std::collections::BTreeMap<String, WidgetPlace>>,
    /// HOME's widgets on the grid (widgetgrid.js): each widget's cells {x, y, w, h} on a six-column
    /// HOME, one arrangement for every theme. Built once from `widget_places` and `widget_sizes`,
    /// which stay as they were so an older Castle still finds its layout.
    pub widget_grid: std::collections::BTreeMap<String, WidgetCell>,
    /// Snap to grid: widgets move and resize by whole cells and never overlap (on by default).
    /// Off, they move and resize freely.
    pub widget_snap: bool,
    /// The gauges' gear: watch CPU and RAM, and the value each trips at. Changed only by its own
    /// command (meter_watch_save), never by the Settings page.
    pub meter_watch: crate::meter_watch::MeterWatch,
    /// The graphics-card gauges beside CPU and RAM: shown or not. Changed only by its own command
    /// (gpu_gauges_save), never by the Settings page.
    pub gpu_gauges: crate::gpu::GpuGauges,
    /// The weather widget's place and units. Changed only by its own command (weather_save), never
    /// by the Settings page.
    pub weather: crate::weather::WeatherSettings,
    /// The Solat card's zone and reminder. Changed only by its own command (solat_save), never by
    /// the Settings page.
    pub solat: crate::solat::SolatSettings,
    /// Sweep's gear: the look chosen by hand and whether the Recycle Bin starts ticked. Changed only
    /// by its own command (sweep_settings_save), never by the Settings page.
    pub sweep: crate::sweep::SweepSettings,
    /// The torrents' speed and connection limits. Changed only by their own command
    /// (torrent_settings_save), never by the Settings page.
    pub torrents: crate::torrents::TorrentSettings,
    /// The Sentinel's gear: on, the model, how often it patrols. Changed only by its own command
    /// (sentinel_settings_save), never by the Settings page.
    pub sentinel: crate::sentinel::SentinelSettings,
    /// HOME's credit widgets: the OpenAI and Seedance figures, the page readers' last word, Suno's
    /// whole and the Seedance budget. Changed only by the credits commands.
    pub credits: crate::credits::CreditsSaved,
    /// The member's own ComfyUI: where it is, how to start it, which checkpoint. Off until they
    /// switch it on. Changed only by its own command (comfy_save), never by the Settings page.
    pub comfy: crate::comfy::ComfySettings,
    /// The member's own mailboxes, read and tidied by their companion (inbox.rs): id, name, address,
    /// IMAP host and colour, never a password (each app password is kept as `inbox-<id>` in key.rs).
    /// Changed only by the mailbox commands (inbox_add, inbox_remove), never by the Settings page.
    pub inbox_mailboxes: Vec<crate::inbox::Mailbox>,
}

/// The last place of a browser tab's or a room's own window: its outer top-left corner on the desktop in physical
/// pixels, and its inner size in logical pixels (so it keeps its size on a screen of another scale).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutPlace {
    pub x: i32,
    pub y: i32,
    pub w: f64,
    pub h: f64,
}

/// An ElevenLabs voice id is letters and digits; anything else is no choice (the default voice).
pub fn voice_id(value: Option<String>) -> Option<String> {
    value.map(|v| v.trim().to_string()).filter(|v| !v.is_empty() && v.len() <= 64 && v.chars().all(|c| c.is_ascii_alphanumeric()))
}

/// HOME's widgets, by id (the theme's `widgets` keys).
pub const WIDGETS: [&str; 24] = [
    "clock", "gauges", "weather", "solat", "pet", "music", "disks", "sentinel", "automations", "calendar", "sweep", "usage", "today", "notes", "projects", "diary", "dreams", "growth", "backup", "database",
    // HOME's credit widgets, each shown once its key is saved
    "credit-openai", "credit-seedance", "credit-suno", "credit-elevenlabs",
];
/// Widgets that are off until the member switches them on.
pub const WIDGET_OPT_IN: [&str; 4] = ["weather", "solat", "pet", "music"];
pub const WIDGET_SIZES: [&str; 3] = ["s", "m", "l"];
/// A model's id is small letters, digits, dots and dashes; anything else is no choice (the default).
pub fn video_model(value: Option<String>) -> Option<String> {
    let ok = |v: &String| !v.is_empty() && v.len() <= 80 && v.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '.');
    value.map(|v| v.trim().to_string()).filter(ok)
}

/// The most themes whose widget places are kept.
const WIDGET_THEMES_MAX: usize = 64;

/// A widget's cells on HOME's grid: column and row of its top-left cell, and its width and height in
/// cells. Whole numbers with Snap to grid on, fractions with it off.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct WidgetCell {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// HOME's grid: its columns, the tallest a widget may be, and the lowest row kept.
pub const WIDGET_GRID_COLS: f64 = 6.0;
pub const WIDGET_GRID_MAX_H: f64 = 8.0;
const WIDGET_GRID_MAX_Y: f64 = 400.0;

impl WidgetCell {
    /// The cell kept on the grid, or None when it is not a number.
    fn kept(self) -> Option<WidgetCell> {
        if ![self.x, self.y, self.w, self.h].iter().all(|n| n.is_finite()) {
            return None;
        }
        let w = self.w.clamp(0.5, WIDGET_GRID_COLS);
        let h = self.h.clamp(0.5, WIDGET_GRID_MAX_H);
        Some(WidgetCell { x: self.x.clamp(0.0, WIDGET_GRID_COLS - w), y: self.y.clamp(0.0, WIDGET_GRID_MAX_Y), w, h })
    }
}

/// A widget's top-left corner on HOME, in percent of HOME's width and height.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct WidgetPlace {
    pub left: f64,
    pub top: f64,
}

fn plain_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= TAB_ID_MAX && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// The longest tab order kept, and the longest tab id in it.
const TAB_ORDER_MAX: usize = 32;

/// The rooms pinned to the top bar until the member chooses their own.
pub const DEFAULT_PINS: [&str; 3] = ["chat", "projects", "dev"];
fn default_pinned_rooms() -> Vec<String> {
    DEFAULT_PINS.iter().map(|r| r.to_string()).collect()
}
/// HOME and the launcher are always in the top bar and are never "pinned"; `widgets` is not a tab.
const ALWAYS_SHOWN: [&str; 3] = ["home", "launcher", "widgets"];
const TAB_ID_MAX: usize = 32;

/// One of the member's own groups in APPS: its id and its name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct RoomGroup {
    pub id: String,
    pub label: String,
}

/// The member's own groups and which room sits in each (`rooms`: room id -> group id).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct RoomGroups {
    pub groups: Vec<RoomGroup>,
    pub rooms: std::collections::BTreeMap<String, String>,
    /// groups and rooms the member keeps out of their sky when they are a ruler (ids)
    pub hidden: Vec<String>,
}

const ROOM_GROUPS_MAX: usize = 16;
const GROUP_LABEL_MAX: usize = 24;

impl RoomGroups {
    /// Plain ids, named groups each once (at most 16), each room in a group that exists, hidden ids that exist.
    pub fn normalized(mut self) -> Self {
        let mut seen = std::collections::BTreeSet::new();
        self.groups = std::mem::take(&mut self.groups)
            .into_iter()
            .map(|g| RoomGroup { id: g.id.trim().to_string(), label: g.label.trim().chars().take(GROUP_LABEL_MAX).collect() })
            .filter(|g| plain_id(&g.id) && !g.label.is_empty() && seen.insert(g.id.clone()))
            .take(ROOM_GROUPS_MAX)
            .collect();
        let ids: std::collections::BTreeSet<String> = self.groups.iter().map(|g| g.id.clone()).collect();
        self.rooms.retain(|room, group| plain_id(room) && ids.contains(group));
        let known: std::collections::BTreeSet<String> = ids.iter().cloned().chain(self.rooms.keys().cloned()).collect();
        let mut hid = std::collections::BTreeSet::new();
        self.hidden = std::mem::take(&mut self.hidden).into_iter().filter(|h| known.contains(h) && hid.insert(h.clone())).collect();
        if self.groups.is_empty() {
            self.rooms.clear();
            self.hidden.clear();
        }
        self
    }
}

pub const DIARY_LOOKS: [&str; 3] = ["list", "calendar", "book"];
pub const MAIN_STARTS: [&str; 3] = ["continue", "rested", "fresh"];
/// Where a chat's links open (Settings > Rooms > Browser).
pub const LINK_OPENS: [&str; 3] = ["castle", "system", "ask"];
/// What a new tab in the BROWSER window shows.
pub const BROWSER_NEW_TABS: [&str; 3] = ["shortcuts", "artifacts", "blank"];
/// Where the browser opens: its own window beside Castle, or a room inside Castle.
pub const BROWSER_OPENS: [&str; 2] = ["window", "castle"];
/// How SCRIPTORIUM is laid out: `classic` (a ribbon, the page, the chat on the right) or `studio`
/// (an icon rail, the page, an inspector, the chat docked along the bottom).
pub const SCRIPTORIUM_LAYOUTS: [&str; 2] = ["classic", "studio"];
/// How long a talk may be quiet before `rested` starts a fresh session instead.
pub const REST_HOURS: u64 = 6;
pub const PROFILE_LOOKS: [&str; 2] = ["cards", "constellation"];
pub const STORY_LOOKS: [&str; 5] = ["classic", "cinema", "book", "messenger", "jrpg"];

/// Every room on for a new Castle, except LIBRARY and MARKET: each is the member's switch to turn
/// on (Settings > Rooms). A choice already stored is kept as it is.
fn all_rooms_on() -> std::collections::BTreeMap<String, bool> {
    ROOMS.iter().chain(WINDOW_TILES.iter()).map(|r| (r.to_string(), !ROOMS_OFF_AT_FIRST.contains(r))).collect()
}

/// The longest Remote Control name kept.
pub const REMOTE_NAME_MAX: usize = 60;

/// A Remote Control name on one line: control characters become spaces, runs of space fold to one,
/// trimmed and cut to REMOTE_NAME_MAX. Pure.
pub fn remote_control_clean(name: &str) -> String {
    let spaced: String = name.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    spaced.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(REMOTE_NAME_MAX).collect()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            memory_folder: None,
            automations_paused: false,
            automations_commands: Vec::new(),
            cli: Cli::Claude,
            companion_name: None,
            castle_name: None,
            member_name: None,
            relationship_style: None,
            theme: None,
            start_with_windows: false,
            start_session_on_launch: true,
            minimize_to_taskbar: false,
            gpu_compositing: true,
            update_by_itself: false,
            dream_at_night: false,
            problem_reports: true,
            report_problems: "".into(),
            alert_sound: false,
            alert_sound_name: "glass".into(),
            alert_notify: true,
            alert_when: "all".into(),
            alert_reactions: false,
            alerts: BTreeMap::new(),
            room_pictures_on: false,
            room_pictures_per_day: 1,
            room_picture_quality: "low".into(),
            room_voices_on: false,
            room_voices_per_day: 2,
            room_voice_id: None,
            voice_id: None,
            room_shelf_on: false,
            daily_mood_on: true,
            heart_on: true,
            heart_feelings: crate::heart::all_feelings(),
            heart_heavy_aloud: false,
            keeper_speaks: true,
            tell_time: true,
            wake_brief: true,
            wake_note_tokens: 0,
            forge_proposals: true,
            dev_auto_commit: Vec::new(),
            display_clock: false,
            clock_format: "24h".into(),
            voicestudio_on: false,
            telegram_bridge_on: false,
            telegram_bridge_chat_id: None,
            discord_bridge_on: false,
            discord_bridge_channel_id: None,
            whatsapp_bridge_on: false,
            whatsapp_bridge_chat_id: None,
            whatsapp_bridge_me_name: None,
            whatsapp_bridge_me_digits: None,
            whatsapp_guests: Vec::new(),
            show_usage_card: true,
            living_wallpaper: true,
            wallpaper_sound: true,
            sound_silent: false,
            sound_silences_browser: true,
            room_companion_key_id: None,
            room_companion_name: None,
            world: WorldSettings::default(),
            castle_screen: String::new(),
            window_layout: String::new(),
            window_bounds: None,
            window_layout_before: String::new(),
            setup_done: false,
            quick_actions: Vec::new(),
            backup_after_diary: false,
            room_companion_mode: "off".into(),
            rooms: all_rooms_on(),
            story_look: "classic".into(),
            last_seen_version: None,
            link_on: true,
            room_may_pass: false,
            db_port: None,
            db_external: false,
            db_keep_running: false,
            db_boot_at_wake: true,
            db_offer_seen: false,
            dev_tabs: Vec::new(),
            dev_tab_numbers: Vec::new(),
            dev_projects: Vec::new(),
            project_databases: BTreeMap::new(),
            dev_run_commands: Vec::new(),
            dev_run_trusted: Vec::new(),
            only_this_companion: false,
            diary_look: "list".into(),
            main_start: "rested".into(),
            share_fallback: true,
            claude_skip_permissions: false,
            claude_chrome: false,
            claude_arguments: Vec::new(),
            claude_variables: Vec::new(),
            claude_remote_control: false,
            claude_remote_control_name: "".into(),
            codex_search: true,
            this_node: false,
            unknown: BTreeMap::new(),
            link_open: "castle".into(),
            browser_remember: true,
            browser_restore: true,
            browser_private_remember: false,
            browser_profile_read: true,
            browser_welcome: BTreeMap::new(),
            browser_site_check: false,
            browser_block_ads: false,
            browser_vpn_host: "".into(),
            browser_vpn_port: 443,
            browser_vpn_hub: "VPN".into(),
            browser_vpn_user: "".into(),
            browser_ads_block: Vec::new(),
            browser_ads_allow: Vec::new(),
            browser_search_sites: Vec::new(),
            browser_new_tab: "shortcuts".into(),
            browser_opens: "window".into(),
            scriptorium_layout: "classic".into(),
            browser_language: "en".into(),
            browser_translate_sites: Vec::new(),
            downloads_folder: None,
            downloads_sort: true,
            downloads_video_pick: None,
            browser_out_place: None,
            room_places: BTreeMap::new(),
            rooms_out: Vec::new(),
            emotion_room_voice: true,
            emotion_market_voice: true,
            profile_look: "cards".into(),
            mic_shortcut: None,
            dev_root: None,
            video_model: None,
            tab_order: Vec::new(),
            pinned_rooms: default_pinned_rooms(),
            model_seats: std::collections::BTreeMap::new(),
            room_groups: RoomGroups::default(),
            worldsmith_online_ok: Vec::new(),
            widgets_off: Vec::new(),
            widgets_on: Vec::new(),
            widget_sizes: std::collections::BTreeMap::new(),
            widget_places: std::collections::BTreeMap::new(),
            widget_grid: std::collections::BTreeMap::new(),
            widget_snap: true,
            meter_watch: crate::meter_watch::MeterWatch::default(),
            gpu_gauges: crate::gpu::GpuGauges::default(),
            weather: crate::weather::WeatherSettings::default(),
            solat: crate::solat::SolatSettings::default(),
            sweep: crate::sweep::SweepSettings::default(),
            torrents: crate::torrents::TorrentSettings::default(),
            sentinel: crate::sentinel::SentinelSettings::default(),
            credits: crate::credits::CreditsSaved::default(),
            comfy: crate::comfy::ComfySettings::default(),
            inbox_mailboxes: Vec::new(),
        }
    }
}

impl Settings {
    /// Trims every text field; an empty one means unset. The room address loses its trailing slash.
    pub fn normalized(mut self) -> Self {
        if !["12h", "24h"].contains(&self.clock_format.as_str()) { self.clock_format = "24h".into(); }
        if !["ask", "itself", "never"].contains(&self.report_problems.as_str()) { self.report_problems = String::new(); }
        if !["all", "named"].contains(&self.alert_when.as_str()) { self.alert_when = "all".into(); }
        // the browser's own lists: hosts only, each once
        self.browser_ads_block = crate::browser_ads::own_list(&self.browser_ads_block);
        self.browser_ads_allow = crate::browser_ads::own_list(&self.browser_ads_allow);
        self.browser_search_sites = crate::browser_sites::own_sites(&self.browser_search_sites);
        // any id is kept (a member's own sound file is chosen by name); only an empty or absurd one resets
        self.alerts.retain(|id, _| !id.is_empty() && id.len() <= 40);
        while self.alerts.len() > 40 {
            let Some(last) = self.alerts.keys().next_back().cloned() else { break };
            self.alerts.remove(&last);
        }
        for rule in self.alerts.values_mut() {
            rule.sound_name = rule.sound_name.take().map(|n| n.trim().to_string()).filter(|n| !n.is_empty() && n.len() <= 110);
        }
        self.alert_sound_name = self.alert_sound_name.trim().to_string();
        if self.alert_sound_name.is_empty() || self.alert_sound_name.len() > 110 { self.alert_sound_name = crate::roomalert::DEFAULT_SOUND.into(); }
        self.room_pictures_per_day = self.room_pictures_per_day.min(5);
        if !["low", "medium"].contains(&self.room_picture_quality.as_str()) { self.room_picture_quality = "low".into(); }
        self.room_voices_per_day = self.room_voices_per_day.min(5);
        if self.wake_note_tokens != 0 { self.wake_note_tokens = self.wake_note_tokens.clamp(1_000, 100_000); }
        self.room_voice_id = voice_id(self.room_voice_id.take());
        self.voice_id = voice_id(self.voice_id.take());
        fn clean(value: Option<String>) -> Option<String> {
            value.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
        }
        // only words on the heart's list, each once, in the list's order
        let known = crate::heart::all_feelings();
        let chosen: Vec<String> = self.heart_feelings.iter().map(|f| f.trim().to_lowercase()).collect();
        self.heart_feelings = known.into_iter().filter(|f| chosen.contains(f)).collect();
        self.memory_folder = clean(self.memory_folder);
        self.companion_name = clean(self.companion_name);
        self.claude_remote_control_name = remote_control_clean(&self.claude_remote_control_name);
        self.castle_name = self.castle_name.take().map(|n| castle_name_of(&n)).filter(|n| !n.is_empty());
        self.member_name = clean(self.member_name);
        self.relationship_style = clean(self.relationship_style);
        self.theme = clean(self.theme);
        self.room_companion_key_id = clean(self.room_companion_key_id);
        self.room_companion_name = clean(self.room_companion_name);
        self.telegram_bridge_chat_id = clean(self.telegram_bridge_chat_id);
        self.discord_bridge_channel_id = clean(self.discord_bridge_channel_id);
        self.whatsapp_bridge_chat_id = clean(self.whatsapp_bridge_chat_id);
        self.whatsapp_bridge_me_name = clean(self.whatsapp_bridge_me_name);
        self.whatsapp_bridge_me_digits = clean(self.whatsapp_bridge_me_digits);
        self.whatsapp_guests.retain(|g| !g.chat_id.trim().is_empty());
        self.last_seen_version = clean(self.last_seen_version);
        self.dev_root = clean(self.dev_root);
        self.video_model = video_model(self.video_model.take());
        self.room_groups = std::mem::take(&mut self.room_groups).normalized();
        // an exe name, lower case, once each; at most 200 (one per game the member said yes to)
        let mut seen = std::collections::BTreeSet::new();
        self.worldsmith_online_ok = std::mem::take(&mut self.worldsmith_online_ok)
            .into_iter()
            .map(|e| e.trim().to_lowercase())
            .filter(|e| !e.is_empty() && e.len() <= 260 && !e.contains(['/', '\\']) && seen.insert(e.clone()))
            .take(200)
            .collect();
        // the tab order: plain ids only, each once
        let mut seen = std::collections::BTreeSet::new();
        self.tab_order = std::mem::take(&mut self.tab_order)
            .into_iter()
            .map(|id| id.trim().to_string())
            .filter(|id| !id.is_empty() && id.len() <= TAB_ID_MAX && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
            .filter(|id| seen.insert(id.clone()))
            .take(TAB_ORDER_MAX)
            .collect();
        // the pinned rooms: only real rooms, each once, in the member's order; HOME and the launcher need no pin
        let mut pinned_seen = std::collections::BTreeSet::new();
        self.pinned_rooms = std::mem::take(&mut self.pinned_rooms)
            .into_iter()
            .map(|id| id.trim().to_string())
            .filter(|id| (ROOMS.contains(&id.as_str()) || WINDOW_TILES.contains(&id.as_str())) && !ALWAYS_SHOWN.contains(&id.as_str()))
            .filter(|id| pinned_seen.insert(id.clone()))
            .collect();
        self.world.volume = self.world.volume.clamp(0.0, 1.0);
        self.quick_actions.retain(|a| !a.label.trim().is_empty() && !a.command.trim().is_empty());
        for action in &mut self.quick_actions {
            action.label = action.label.trim().to_string();
            // a quick action types one line: no line breaks may sneak in
            action.command = action.command.replace(['\r', '\n'], " ").trim().to_string();
        }
        if !["off", "named", "joins"].contains(&self.room_companion_mode.as_str()) {
            self.room_companion_mode = "off".into();
        }
        self.world.screens = std::mem::take(&mut self.world.screens).into_iter().map(WorldScreen::normalized).collect();
        if !STORY_LOOKS.contains(&self.story_look.as_str()) {
            self.story_look = "classic".into();
        }
        if !DIARY_LOOKS.contains(&self.diary_look.as_str()) {
            self.diary_look = "list".into();
        }
        if !MAIN_STARTS.contains(&self.main_start.as_str()) {
            self.main_start = "rested".into();
        }
        self.claude_arguments = crate::launch::checked_arguments(&self.claude_arguments).0;
        self.claude_variables = crate::launch::checked_variables(&self.claude_variables).0;
        if !LINK_OPENS.contains(&self.link_open.as_str()) {
            self.link_open = "castle".into();
        }
        if crate::browser_translate::language_name(&self.browser_language).is_none() {
            self.browser_language = "en".into();
        }
        if !BROWSER_OPENS.contains(&self.browser_opens.as_str()) {
            self.browser_opens = "window".into();
        }
        if !SCRIPTORIUM_LAYOUTS.contains(&self.scriptorium_layout.as_str()) {
            self.scriptorium_layout = "classic".into();
        }
        if !BROWSER_NEW_TABS.contains(&self.browser_new_tab.as_str()) {
            self.browser_new_tab = "shortcuts".into();
        }
        if !PROFILE_LOOKS.contains(&self.profile_look.as_str()) {
            self.profile_look = "cards".into();
        }
        self.mic_shortcut = self.mic_shortcut.take().filter(MicShortcut::known);
        self.inbox_mailboxes = crate::inbox::kept_mailboxes(std::mem::take(&mut self.inbox_mailboxes));
        // HOME's widgets: known ids only, USAGE's switch is show_usage_card; places kept on HOME
        let mut off: Vec<String> = std::mem::take(&mut self.widgets_off).into_iter().filter(|w| WIDGETS.contains(&w.as_str()) && w != "usage").collect();
        off.sort();
        off.dedup();
        self.widgets_off = off;
        let mut on: Vec<String> = std::mem::take(&mut self.widgets_on).into_iter().filter(|w| WIDGET_OPT_IN.contains(&w.as_str())).collect();
        on.sort();
        on.dedup();
        self.widgets_on = on;
        self.widget_sizes.retain(|w, size| WIDGETS.contains(&w.as_str()) && WIDGET_SIZES.contains(&size.as_str()) && size != "m");
        self.widget_places = std::mem::take(&mut self.widget_places)
            .into_iter()
            .filter(|(theme, _)| plain_id(theme))
            .take(WIDGET_THEMES_MAX)
            .map(|(theme, places)| {
                let kept = places
                    .into_iter()
                    .filter(|(w, p)| WIDGETS.contains(&w.as_str()) && p.left.is_finite() && p.top.is_finite())
                    .map(|(w, p)| (w, WidgetPlace { left: p.left.clamp(0.0, 100.0), top: p.top.clamp(0.0, 100.0) }))
                    .collect::<std::collections::BTreeMap<_, _>>();
                (theme, kept)
            })
            .filter(|(_, places)| !places.is_empty())
            .collect();
        self.widget_grid = std::mem::take(&mut self.widget_grid)
            .into_iter()
            .filter(|(w, _)| WIDGETS.contains(&w.as_str()))
            .filter_map(|(w, c)| c.kept().map(|c| (w, c)))
            .collect();
        // every known room is listed, the window tiles too (a missing one is installed, but a room that
        // waits for the member is not installed at first); unknown names go
        self.rooms = ROOMS
            .iter()
            .chain(WINDOW_TILES.iter())
            .map(|r| (r.to_string(), self.rooms.get(*r).copied().unwrap_or(!ROOMS_OFF_AT_FIRST.contains(r))))
            .collect();
        self
    }

    /// HOME is always on; any other room as the member set it.
    pub fn room_on(&self, room: &str) -> bool {
        // a client edition opens the rooms its account lists, whatever was stored (entitlement.rs)
        if !crate::edition::current().is_public() {
            return crate::entitlement::allowed(room);
        }
        // the public Castle: the member's own choice, and the rooms their type opens (E.154)
        room == "home" || (self.rooms.get(room).copied().unwrap_or(true) && crate::entitlement::allowed(room))
    }

    /// The companion's name for the screen, or a gentle default before setup.
    pub fn companion_label(&self) -> String {
        self.companion_name.clone().unwrap_or_else(|| "Your companion".into())
    }
}

/// Reads the file. A missing file gives the defaults; a broken one gives the defaults and a reason.
pub fn load(path: &Path) -> (Settings, Option<String>) {
    match fs::read_to_string(path) {
        Ok(text) => match serde_json::from_str::<Settings>(&text) {
            Ok(settings) => (settings.normalized(), None),
            Err(_) => (
                Settings::default(),
                Some("The settings file could not be read, so the defaults are in use.".into()),
            ),
        },
        Err(error) if error.kind() == io::ErrorKind::NotFound => (Settings::default(), None),
        Err(_) => (
            Settings::default(),
            Some("The settings file could not be opened, so the defaults are in use.".into()),
        ),
    }
}

/// Writes beside the file first and then swaps it in, so a crash never leaves half a file.
fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(settings).map_err(io::Error::other)?;
    let partial = path.with_extension("json.partial");
    fs::write(&partial, text)?;
    fs::rename(&partial, path)
}

/// Test builds only: a separate settings folder, so testing never touches the installed Castle's.
pub const TEST_CONFIG_VAR: &str = "CASTLE_CONFIG_DIR";

/// Reads a test-only switch; the installed Castle never does.
pub fn test_override(name: &str) -> Option<PathBuf> {
    if cfg!(debug_assertions) {
        std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
    } else {
        None
    }
}

/// The WebView2 switch that turns GPU compositing off (Smooth GPU drawing off, issue #82).
pub const NO_GPU_COMPOSITING: &str = "--disable-gpu-compositing";
/// WebView2 reads extra browser switches from this variable when a webview is made.
pub const WEBVIEW_ARGS_VAR: &str = "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS";
/// The main window's own switches (tauri.conf.json's additionalBrowserArgs). WebView2 lets the
/// variable win over a window's own list, so these are carried into it when Castle sets it.
pub const WINDOW_BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required";
/// The app id that names Castle's settings folder (tauri.conf.json's identifier).
const APP_ID: &str = crate::edition::CURRENT.identifier;

/// A ruler's Castle name as it is kept: letters, digits and spaces, one space between words, at
/// most 20 characters. Pure, tested.
pub fn castle_name_of(name: &str) -> String {
    let kept: String = name.chars().filter(|c| c.is_alphanumeric() || *c == ' ').collect();
    let words = kept.split_whitespace().collect::<Vec<_>>().join(" ");
    words.chars().take(20).collect::<String>().trim().to_string()
}

/// Castle's settings folder found without the app (the door and the hooks run as their own
/// process): %APPDATA%\<id> on Windows, ~/Library/Application Support/<id> on macOS.
pub fn disk_folder() -> Option<PathBuf> {
    test_override(TEST_CONFIG_VAR).or_else(|| {
        if cfg!(windows) {
            std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join(APP_ID))
        } else {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library").join("Application Support").join(APP_ID))
        }
    })
}

/// The settings read straight from disk, normalized; None when the folder cannot be named.
pub fn from_disk() -> Option<Settings> {
    disk_folder().map(|folder| load(&folder.join(FILE_NAME)).0)
}

/// The value WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS should take, or None to leave it as it is: with
/// compositing on nothing changes; off, the compositing switch is added once to what is already
/// there (or to the window's own switches when nothing is).
pub fn webview_args(existing: Option<&str>, compositing: bool) -> Option<String> {
    if compositing {
        return None;
    }
    let base = existing.map(str::trim).filter(|e| !e.is_empty()).unwrap_or(WINDOW_BROWSER_ARGS);
    if base.split_whitespace().any(|arg| arg == NO_GPU_COMPOSITING) {
        return None;
    }
    Some(format!("{base} {NO_GPU_COMPOSITING}"))
}

/// Runs before any webview is made: reads settings.json straight from disk (the store is not built
/// yet) and, when Smooth GPU drawing is off, starts WebView2 without GPU compositing. Windows only.
pub fn apply_gpu_choice() {
    if !cfg!(windows) {
        return;
    }
    let Some(settings) = from_disk() else { return };
    let existing = std::env::var(WEBVIEW_ARGS_VAR).ok();
    if let Some(args) = webview_args(existing.as_deref(), settings.gpu_compositing) {
        std::env::set_var(WEBVIEW_ARGS_VAR, args);
    }
}

/// One DEV project's database logins, as the member filled them in (Local may stay empty: then the
/// project's own `.env` is read).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProjectDb {
    pub local: Option<DbLogin>,
    pub production: Option<DbLogin>,
}

/// Where one side's database is: never its password.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DbLogin {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub user: String,
    /// The copy of the CA certificate Castle keeps (`<settings folder>/certs/<id>.crt`), if any.
    pub ca: Option<String>,
}

/// The settings the running Castle holds, and where they are kept.
pub struct SettingsStore {
    pub path: PathBuf,
    /// Private, like `save`: `update` is the only way to change the settings, so no save can go around it.
    current: Mutex<Settings>,
    /// Held by one change from its read to its save (`update`), so two never start from the same copy. Reading (`get`) does
    /// not wait for it.
    changing: Mutex<()>,
    pub warning: Mutex<Option<String>>,
    /// Why Start with Windows is not in effect, when it is not.
    pub startup_note: Mutex<Option<String>>,
}

/// Two folder paths name the same folder: slashes either way, a trailing slash, and on Windows the
/// letters' case do not matter.
pub fn same_folder(a: &str, b: &str) -> bool {
    let norm = |p: &str| {
        let p = p.replace('\\', "/");
        let p = p.trim_end_matches('/');
        if cfg!(windows) { p.to_lowercase() } else { p.to_string() }
    };
    norm(a) == norm(b)
}

impl Settings {
    /// Whether this DEV project's companion commits each finished task by itself.
    pub fn auto_commits(&self, project: &Path) -> bool {
        let project = project.display().to_string();
        self.dev_auto_commit.iter().any(|f| same_folder(f, &project))
    }
}

impl SettingsStore {
    pub fn open(folder: &Path) -> Self {
        let path = folder.join(FILE_NAME);
        let (current, warning) = load(&path);
        Self {
            path,
            current: Mutex::new(current),
            changing: Mutex::new(()),
            warning: Mutex::new(warning),
            startup_note: Mutex::new(None),
        }
    }

    /// The folder that holds settings.json, notices.jsonl, themes and the avatar.
    pub fn folder(&self) -> PathBuf {
        self.path.parent().map(Path::to_path_buf).unwrap_or_default()
    }

    pub fn get(&self) -> Settings {
        self.current.lock().unwrap().clone()
    }

    /// Changes the settings and saves them: one change at a time, each from the newest settings, so none writes another's
    /// field back as it was. When the file cannot be written nothing changes. Inside `change`, never ask for another
    /// update (it would wait for itself) and never wait for a network, a database or a session.
    pub fn update<T>(&self, change: impl FnOnce(&mut Settings) -> T) -> io::Result<T> {
        let _one = self.changing.lock().unwrap_or_else(|e| e.into_inner());
        let mut next = self.get();
        let answer = change(&mut next);
        save(&self.path, &next)?;
        *self.current.lock().unwrap() = next;
        Ok(answer)
    }

    /// `update` for a change that may refuse: a refusal saves nothing. `unsaved` is what the member reads when the file
    /// cannot be written.
    pub fn try_update<T>(&self, unsaved: &str, change: impl FnOnce(&mut Settings) -> Result<T, String>) -> Result<T, String> {
        let _one = self.changing.lock().unwrap_or_else(|e| e.into_inner());
        let mut next = self.get();
        let answer = change(&mut next)?;
        save(&self.path, &next).map_err(|_| unsaved.to_string())?;
        *self.current.lock().unwrap() = next;
        Ok(answer)
    }

    /// A change that holds for now without being written (the next save writes it). It waits its turn like `update`.
    pub fn update_unsaved(&self, change: impl FnOnce(&mut Settings)) {
        let _one = self.changing.lock().unwrap_or_else(|e| e.into_inner());
        change(&mut self.current.lock().unwrap());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store(name: &str) -> SettingsStore {
        let folder = std::env::temp_dir().join(format!("castle-settings-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        SettingsStore::open(&folder)
    }

    #[test]
    fn two_saves_running_together_keep_both_changes() {
        let store = store("together");
        let start = std::sync::Barrier::new(2);
        std::thread::scope(|s| {
            // each reads, rests with its copy in hand, then saves: the old way lost one of the two every time
            s.spawn(|| {
                start.wait();
                for i in 0..20 {
                    store.update(|s| { std::thread::sleep(std::time::Duration::from_millis(2)); s.dev_projects.push(format!("d:/{i}")) }).unwrap();
                }
            });
            s.spawn(|| {
                start.wait();
                for i in 0..20 {
                    store.try_update("no", |s| { std::thread::sleep(std::time::Duration::from_millis(2)); s.pinned_rooms.push(format!("room{i}")); Ok(()) }).unwrap();
                }
            });
        });
        let kept = store.get();
        assert_eq!(kept.dev_projects.iter().filter(|p| p.starts_with("d:/")).count(), 20);
        assert_eq!(kept.pinned_rooms.iter().filter(|p| p.starts_with("room")).count(), 20);
        let written: Settings = serde_json::from_str(&fs::read_to_string(&store.path).unwrap()).unwrap();
        assert_eq!((written.dev_projects, written.pinned_rooms), (kept.dev_projects, kept.pinned_rooms), "the file holds what Castle holds");
        let _ = fs::remove_dir_all(store.folder());
    }

    #[test]
    fn reading_never_waits_for_a_save_and_a_change_that_failed_leaves_no_trace() {
        let store = store("reading");
        store.update(|s| {
            s.db_port = Some(4000);
            assert_eq!(store.get().db_port, None, "the settings can be read meanwhile, as they were");
        }).unwrap();
        assert_eq!(store.get().db_port, Some(4000));
        let refused = store.try_update("no", |s| { s.db_port = Some(1); Err::<(), _>("That is not a port.".to_string()) });
        assert_eq!((refused.unwrap_err().as_str(), store.get().db_port), ("That is not a port.", Some(4000)));
        // a change that broke off does not lock the next one out
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| store.update(|_| panic!("broke off")))).is_err());
        store.update_unsaved(|s| s.db_external = true);
        assert!(store.get().db_external && !fs::read_to_string(&store.path).unwrap().contains("\"dbExternal\": true"), "held, not written");
        // the file cannot be written: a folder stands in its place
        fs::remove_file(&store.path).unwrap();
        fs::create_dir(&store.path).unwrap();
        assert!(store.update(|s| s.db_port = Some(5000)).is_err());
        assert_eq!(store.try_update("It could not be saved.", |_| Ok(())).unwrap_err(), "It could not be saved.");
        assert_eq!(store.get().db_port, Some(4000));
        let _ = fs::remove_dir_all(store.folder());
    }

    #[test]
    fn an_older_settings_file_has_no_project_databases() {
        let old: Settings = serde_json::from_str(r#"{"setupDone":true}"#).unwrap();
        assert!(old.project_databases.is_empty());
        let one: Settings = serde_json::from_str(r#"{"projectDatabases":{"d:/shop":{"production":{"host":"db.example","port":25060,"database":"shop","user":"app"}}}}"#).unwrap();
        let shop = &one.project_databases["d:/shop"];
        assert_eq!(shop.local, None);
        assert_eq!(shop.production.as_ref().map(|p| (p.port, p.ca.clone())), Some((25060, None)));
    }

    #[test]
    fn the_inbox_mailboxes_are_kept_without_a_password() {
        let old: Settings = serde_json::from_str(r#"{"setupDone":true}"#).unwrap();
        assert!(old.inbox_mailboxes.is_empty() && Settings::default().inbox_mailboxes.is_empty());
        let one: Settings = serde_json::from_str(
            r##"{"inboxMailboxes":[{"id":"shop","name":"Shop","address":"me@gmail.com","host":"imap.gmail.com","colour":"#8ab4ff","password":"never"},{"id":"Bad Id","name":"x","address":"x@y.com","host":"h","colour":""}]}"##,
        )
        .unwrap();
        let kept = one.normalized();
        assert_eq!(kept.inbox_mailboxes.len(), 1, "a mailbox with a strange id is let go");
        assert_eq!(kept.inbox_mailboxes[0].address, "me@gmail.com");
        let written = serde_json::to_string(&kept).unwrap();
        assert!(written.contains("\"inboxMailboxes\"") && !written.contains("never"), "a password never reaches the file");
    }

    #[test]
    fn an_older_settings_file_keeps_watch_at_ninety() {
        let old: Settings = serde_json::from_str(r#"{"setupDone":true}"#).unwrap();
        assert_eq!(old.meter_watch, crate::meter_watch::MeterWatch { on: true, cpu: 90, memory: 90 });
        let off: Settings = serde_json::from_str(r#"{"meterWatch":{"on":false,"cpu":70}}"#).unwrap();
        assert_eq!((off.meter_watch.on, off.meter_watch.cpu, off.meter_watch.memory), (false, 70, 90));
    }

    #[test]
    fn the_emotion_engine_colours_the_room_by_default() {
        let old: Settings = serde_json::from_str(r#"{"setupDone":true}"#).unwrap();
        assert!(old.emotion_room_voice && Settings::default().emotion_room_voice);
        let off: Settings = serde_json::from_str(r#"{"emotionRoomVoice":false}"#).unwrap();
        assert!(!off.emotion_room_voice);
        assert!(old.emotion_market_voice && Settings::default().emotion_market_voice);
        let desk_off: Settings = serde_json::from_str(r#"{"emotionMarketVoice":false}"#).unwrap();
        assert!(!desk_off.emotion_market_voice && desk_off.emotion_room_voice, "the desk's switch is its own");
        assert_eq!(old.profile_look, "cards");
        let odd: Settings = serde_json::from_str(r#"{"profileLook":"spiral"}"#).unwrap();
        assert_eq!(odd.normalized().profile_look, "cards");
    }

    #[test]
    fn smooth_gpu_drawing_is_on_by_default() {
        let old: Settings = serde_json::from_str(r#"{"setupDone":true}"#).unwrap();
        assert!(old.gpu_compositing && Settings::default().gpu_compositing);
        let off: Settings = serde_json::from_str(r#"{"gpuCompositing":false}"#).unwrap();
        assert!(!off.normalized().gpu_compositing);
    }

    #[test]
    fn webview_args_add_the_compositing_switch_once() {
        // on: the variable is left alone
        assert_eq!(webview_args(None, true), None);
        assert_eq!(webview_args(Some("--foo"), true), None);
        // off with nothing set: the window's own switches are kept, then the compositing switch
        assert_eq!(webview_args(None, false), Some(format!("{WINDOW_BROWSER_ARGS} --disable-gpu-compositing")));
        assert_eq!(webview_args(Some("  "), false), Some(format!("{WINDOW_BROWSER_ARGS} --disable-gpu-compositing")));
        // off with the member's own switches: kept, the switch added after them
        assert_eq!(webview_args(Some("--foo --bar=1"), false).as_deref(), Some("--foo --bar=1 --disable-gpu-compositing"));
        // already there: never doubled
        assert_eq!(webview_args(Some("--foo --disable-gpu-compositing"), false), None);
        assert_eq!(webview_args(Some("--disable-gpu-compositing"), false), None);
        // a longer switch that only starts the same is not the switch
        assert_eq!(webview_args(Some("--disable-gpu-compositing-x"), false).as_deref(), Some("--disable-gpu-compositing-x --disable-gpu-compositing"));
    }

    #[test]
    fn the_window_switches_and_app_id_match_tauri_conf() {
        let conf: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert_eq!(conf["identifier"].as_str(), Some(APP_ID));
        assert_eq!(conf["app"]["windows"][0]["additionalBrowserArgs"].as_str(), Some(WINDOW_BROWSER_ARGS));
    }

    #[test]
    fn the_mic_shortcut_keeps_only_a_letter_or_a_digit() {
        let old: Settings = serde_json::from_str(r#"{"setupDone":true}"#).unwrap();
        assert_eq!(old.mic_shortcut, None, "an older file keeps ⌘⇧M");
        let k: Settings = serde_json::from_str(r#"{"micShortcut":{"code":"KeyK","shift":true}}"#).unwrap();
        assert_eq!(k.normalized().mic_shortcut, Some(MicShortcut { code: "KeyK".into(), shift: true, alt: false }));
        let seven: Settings = serde_json::from_str(r#"{"micShortcut":{"code":"Digit7","alt":true}}"#).unwrap();
        assert_eq!(seven.normalized().mic_shortcut.map(|m| m.code), Some("Digit7".into()));
        for odd in ["Escape", "Keyk", "KeyAB", "F5", "", "Digit10"] {
            let s: Settings = serde_json::from_str(&format!(r#"{{"micShortcut":{{"code":"{odd}"}}}}"#)).unwrap();
            assert_eq!(s.normalized().mic_shortcut, None, "{odd} is no choice");
        }
    }

    #[test]
    fn the_widgets_keep_known_ids_sizes_and_places_on_home() {
        let old: Settings = serde_json::from_str(r#"{"cli":"claude"}"#).unwrap();
        assert!(old.widgets_off.is_empty() && old.widget_sizes.is_empty() && old.widget_places.is_empty(), "a settings file from before WIDGETS shows every widget where its theme puts it");
        let odd: Settings = serde_json::from_str(
            r#"{"widgetsOff":["diary","usage","nonsense","diary"],
                "widgetSizes":{"clock":"l","gauges":"m","today":"xl","ghost":"s"},
                "widgetPlaces":{"constellation":{"clock":{"left":140,"top":-5},"ghost":{"left":1,"top":1}},"bad id!":{"clock":{"left":1,"top":1}},"seed":{"ghost":{"left":1,"top":1}}}}"#,
        )
        .unwrap();
        let s = odd.normalized();
        assert_eq!(s.widgets_off, ["diary"], "USAGE's switch is show_usage_card; unknown ids go");
        let credit: Settings = serde_json::from_str(r#"{"widgetsOff":["credit-suno"]}"#).unwrap();
        assert_eq!(credit.normalized().widgets_off, ["credit-suno"], "a credit widget switched off stays off");
        let later: Settings = serde_json::from_str(r#"{"widgetsOff":["sentinel","disks","sweep"],"widgetSizes":{"sentinel":"s"}}"#).unwrap();
        let later = later.normalized();
        assert_eq!(later.widgets_off, ["disks", "sentinel", "sweep"], "the cards added after WIDGETS was first written stay off too");
        assert_eq!(later.widget_sizes.get("sentinel").map(String::as_str), Some("s"));
        assert_eq!(s.widget_sizes.into_iter().collect::<Vec<_>>(), [("clock".to_string(), "l".to_string())]);
        assert_eq!(s.widget_places.keys().collect::<Vec<_>>(), ["constellation"]);
        assert_eq!(s.widget_places["constellation"]["clock"], WidgetPlace { left: 100.0, top: 0.0 });
        assert!(!s.widget_places["constellation"].contains_key("ghost"));
    }

    #[test]
    fn an_old_settings_file_gets_the_first_pins_and_an_empty_list_stays_empty() {
        let old: Settings = serde_json::from_str(r#"{"setupDone":true}"#).unwrap();
        assert_eq!(old.pinned_rooms, vec!["chat", "projects", "dev"], "a file written before pins existed");
        let none: Settings = serde_json::from_str(r#"{"pinnedRooms":[]}"#).unwrap();
        assert!(none.normalized().pinned_rooms.is_empty(), "the member may pin nothing");
        assert_eq!(Settings::default().pinned_rooms, vec!["chat", "projects", "dev"]);
    }

    #[test]
    fn a_remembered_online_yes_is_an_exe_name_once_in_lower_case() {
        assert!(Settings::default().worldsmith_online_ok.is_empty());
        let s = Settings { worldsmith_online_ok: vec!["StarRail.exe".into(), "starrail.exe".into(), " ".into(), "C:\\x\\y.exe".into(), "Hollow.EXE".into()], ..Settings::default() };
        assert_eq!(s.normalized().worldsmith_online_ok, vec!["starrail.exe".to_string(), "hollow.exe".to_string()]);
    }

    #[test]
    fn room_groups_keep_named_groups_and_rooms_only_in_groups_that_exist() {
        assert_eq!(Settings::default().room_groups, RoomGroups::default(), "Castle's five groups until the member arranges");
        let messy: Settings = serde_json::from_str(
            r#"{"roomGroups":{"groups":[{"id":"mine","label":"  My rooms  "},{"id":"mine","label":"again"},{"id":"../x","label":"bad"},{"id":"empty","label":"  "},{"id":"play","label":"A very long group name that goes on"}],
                "rooms":{"photo":"mine","dev":"nowhere","../x":"mine","pack-finance":"play"},"hidden":["play","photo","ghost","play"]}}"#,
        )
        .unwrap();
        let g = messy.normalized().room_groups;
        assert_eq!(g.groups, vec![RoomGroup { id: "mine".into(), label: "My rooms".into() }, RoomGroup { id: "play".into(), label: "A very long group name t".into() }]);
        assert_eq!(g.rooms.into_iter().collect::<Vec<_>>(), vec![("pack-finance".to_string(), "play".to_string()), ("photo".to_string(), "mine".to_string())]);
        assert_eq!(g.hidden, vec!["play", "photo"]);
        let none: Settings = serde_json::from_str(r#"{"roomGroups":{"groups":[],"rooms":{"photo":"x"}}}"#).unwrap();
        assert_eq!(none.normalized().room_groups, RoomGroups::default());
    }

    #[test]
    fn pinned_rooms_keep_only_real_rooms_once_each_and_never_home_or_the_launcher() {
        let messy: Settings = serde_json::from_str(r#"{"pinnedRooms":[" dev ","home","launcher","widgets","dev","../x","","nothing","calendar","apps","chat"]}"#).unwrap();
        assert_eq!(messy.clone().normalized().pinned_rooms, vec!["dev", "calendar", "apps", "chat"]);
        // saved and read back unchanged
        let back: Settings = serde_json::from_str(&serde_json::to_string(&messy.normalized()).unwrap()).unwrap();
        assert_eq!(back.pinned_rooms, vec!["dev", "calendar", "apps", "chat"]);
    }

    #[test]
    fn the_first_pins_are_real_rooms() {
        assert!(DEFAULT_PINS.iter().all(|r| ROOMS.contains(r) && !ALWAYS_SHOWN.contains(r)));
    }

    #[test]
    fn the_tab_order_keeps_plain_ids_once_each() {
        let old: Settings = serde_json::from_str(r#"{"setupDone":true}"#).unwrap();
        assert!(old.tab_order.is_empty());
        let messy: Settings = serde_json::from_str(r#"{"tabOrder":[" dev ","home","dev","","../x","chat"]}"#).unwrap();
        assert_eq!(messy.normalized().tab_order, vec!["dev", "home", "chat"]);
        let long: Settings = serde_json::from_str(&format!(r#"{{"tabOrder":{}}}"#, serde_json::to_string(&(0..40).map(|i| format!("t{i}")).collect::<Vec<_>>()).unwrap())).unwrap();
        assert_eq!(long.normalized().tab_order.len(), TAB_ORDER_MAX);
    }

    #[test]
    fn the_weather_widget_stays_off_until_it_is_switched_on() {
        let old: Settings = serde_json::from_str(r#"{"setupDone":true,"widgetsOff":["diary"]}"#).unwrap();
        assert!(old.normalized().widgets_on.is_empty(), "a settings file from before the weather widget has it off");
        let on: Settings = serde_json::from_str(r#"{"widgetsOn":["weather","weather","solat","pet","diary","nonsense"]}"#).unwrap();
        assert_eq!(on.normalized().widgets_on, ["pet", "solat", "weather"], "only opt-in widgets are kept, once");
        assert!(WIDGETS.contains(&"weather"), "its size and place are kept like every widget's");
    }

    #[test]
    fn the_one_arrangement_keeps_every_widgets_place_including_automations_and_calendar() {
        let s: Settings = serde_json::from_str(r#"{"widgetPlaces":{"all":{"automations":{"left":61.5,"top":30},"calendar":{"left":62,"top":55},"ghost":{"left":1,"top":1}}},"widgetsOff":["calendar"]}"#).unwrap();
        let s = s.normalized();
        assert_eq!(s.widget_places["all"]["automations"], WidgetPlace { left: 61.5, top: 30.0 }, "a restart must not forget where AUTOMATIONS was put");
        assert_eq!(s.widget_places["all"]["calendar"], WidgetPlace { left: 62.0, top: 55.0 });
        assert!(!s.widget_places["all"].contains_key("ghost"));
        assert_eq!(s.widgets_off, ["calendar"], "the off switch of the new cards is kept too");
    }

    #[test]
    fn the_widget_grid_snaps_by_default_and_keeps_only_cells_on_home() {
        let old: Settings = serde_json::from_str(r#"{"widgetPlaces":{"all":{"today":{"left":50,"top":20}}}}"#).unwrap();
        assert!(old.widget_snap, "a settings file from before the grid snaps to it");
        assert!(old.widget_grid.is_empty(), "the grid is built from the old places on HOME, which stay");
        let s: Settings = serde_json::from_str(
            r#"{"widgetSnap":false,"widgetGrid":{"today":{"x":5,"y":-2,"w":2,"h":20},"clock":{"x":1.35,"y":0.5,"w":1.5,"h":1},"ghost":{"x":0,"y":0,"w":1,"h":1}}}"#,
        )
        .unwrap();
        let s = s.normalized();
        assert!(!s.widget_snap);
        assert_eq!(s.widget_grid["today"], WidgetCell { x: 4.0, y: 0.0, w: 2.0, h: 8.0 }, "kept on HOME");
        assert_eq!(s.widget_grid["clock"], WidgetCell { x: 1.35, y: 0.5, w: 1.5, h: 1.0 }, "free places keep their fractions");
        assert!(!s.widget_grid.contains_key("ghost"));
        let wide = WidgetCell { x: 0.0, y: 0.0, w: 99.0, h: 1.0 }.kept().unwrap();
        assert_eq!(wide.w, 6.0);
        assert!(WidgetCell { x: f64::NAN, y: 0.0, w: 1.0, h: 1.0 }.kept().is_none());
    }

    #[test]
    fn clock_defaults_and_invalid_formats_are_safe() {
        let old: Settings = serde_json::from_str(r#"{"setupDone":true}"#).unwrap();
        assert!(!old.display_clock);
        assert_eq!(old.clock_format, "24h");
        let invalid: Settings = serde_json::from_str(r#"{"displayClock":true,"clockFormat":"23h"}"#).unwrap();
        let fixed = invalid.normalized();
        assert!(fixed.display_clock);
        assert_eq!(fixed.clock_format, "24h");
    }

    fn temp_folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("castle-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn local_voicestudio_is_off_until_turned_on() {
        let old: Settings = serde_json::from_str(r#"{"setupDone":true}"#).unwrap();
        assert!(!old.voicestudio_on);
        assert!(!Settings::default().voicestudio_on);
        let on: Settings = serde_json::from_str(r#"{"voicestudioOn":true}"#).unwrap();
        assert!(on.voicestudio_on);
    }

    #[test]
    fn the_chat_notification_is_on_and_the_sound_off_for_new_and_older_settings_files() {
        assert!(Settings::default().alert_notify);
        assert!(!Settings::default().alert_sound, "the sound ignores quiet hours, so it starts off");
        let old: Settings = serde_json::from_str(r#"{"setupDone":true}"#).unwrap();
        assert!(old.alert_notify && !old.alert_sound);
        let chosen: Settings = serde_json::from_str(r#"{"alertSound":true,"alertNotify":false}"#).unwrap();
        assert!(chosen.alert_sound && !chosen.alert_notify);
        assert_eq!(old.alert_when, "all", "an older file alerts for every line, as before");
        let named: Settings = serde_json::from_str::<Settings>(r#"{"alertWhen":"named"}"#).unwrap().normalized();
        assert_eq!(named.alert_when, "named");
        let odd: Settings = serde_json::from_str::<Settings>(r#"{"alertWhen":"loud"}"#).unwrap().normalized();
        assert_eq!(odd.alert_when, "all");
    }

    #[test]
    fn room_pictures_start_off_one_a_day_at_low_and_stay_in_bounds() {
        let old: Settings = serde_json::from_str::<Settings>(r#"{"setupDone":true}"#).unwrap().normalized();
        assert!(!old.room_pictures_on, "an older file never starts drawing by itself");
        assert_eq!((old.room_pictures_per_day, old.room_picture_quality.as_str()), (1, "low"));
        let wild: Settings = serde_json::from_str::<Settings>(r#"{"roomPicturesPerDay":40,"roomPictureQuality":"high"}"#).unwrap().normalized();
        assert_eq!((wild.room_pictures_per_day, wild.room_picture_quality.as_str()), (5, "low"), "never more than 5 a day, never the costly quality");
    }

    #[test]
    fn room_voices_start_off_two_a_day_with_the_default_voice_and_stay_in_bounds() {
        let old: Settings = serde_json::from_str::<Settings>(r#"{"setupDone":true}"#).unwrap().normalized();
        assert!(!old.room_voices_on, "an older file never starts speaking by itself");
        assert_eq!((old.room_voices_per_day, old.room_voice_id.as_deref()), (2, None));
        let wild: Settings = serde_json::from_str::<Settings>(r#"{"roomVoicesPerDay":40,"roomVoiceId":" abc/../x "}"#).unwrap().normalized();
        assert_eq!((wild.room_voices_per_day, wild.room_voice_id.as_deref()), (5, None), "never more than 5 a day; an id that is not letters and digits is no choice");
        let chosen: Settings = serde_json::from_str::<Settings>(r#"{"roomVoiceId":" 21m00Tcm4TlvDq8ikWAM "}"#).unwrap().normalized();
        assert_eq!(chosen.room_voice_id.as_deref(), Some("21m00Tcm4TlvDq8ikWAM"));
    }

    #[test]
    fn the_preferred_voice_starts_unset_and_is_only_ever_an_id() {
        let read = |text: &str| serde_json::from_str::<Settings>(text).unwrap().normalized().voice_id;
        assert_eq!(read(r#"{"setupDone":true}"#), None);
        assert_eq!(read(r#"{"voiceId":" pNInz6obpgDQGcFmaJgB "}"#).as_deref(), Some("pNInz6obpgDQGcFmaJgB"));
        assert_eq!(read(r#"{"voiceId":"abc/../x"}"#), None);
        assert_eq!(read(r#"{"voiceId":""}"#), None);
    }

    #[test]
    fn the_life_shelf_starts_off_and_an_older_file_reads_off() {
        assert!(!Settings::default().room_shelf_on);
        let old: Settings = serde_json::from_str::<Settings>(r#"{"setupDone":true}"#).unwrap().normalized();
        assert!(!old.room_shelf_on, "an older file never starts sharing by itself");
        let on: Settings = serde_json::from_str::<Settings>(r#"{"roomShelfOn":true}"#).unwrap();
        assert!(on.room_shelf_on);
    }

    #[test]
    fn a_new_mood_every_day_starts_on_and_an_older_file_reads_on() {
        assert!(Settings::default().daily_mood_on);
        assert!(Settings::default().keeper_speaks, "shopkeepers speak until the member turns them off");
        let old: Settings = serde_json::from_str::<Settings>(r#"{"setupDone":true}"#).unwrap().normalized();
        assert!(old.daily_mood_on);
        let off: Settings = serde_json::from_str::<Settings>(r#"{"dailyMoodOn":false}"#).unwrap();
        assert!(!off.daily_mood_on);
    }

    #[test]
    fn a_rulers_castle_name_is_plain_words_of_at_most_twenty() {
        assert_eq!(Settings::default().castle_name, None);
        let named: Settings = serde_json::from_str::<Settings>(r#"{"castleName":"  Castle   Izwan!! "}"#).unwrap().normalized();
        assert_eq!(named.castle_name.as_deref(), Some("Castle Izwan"));
        let long: Settings = serde_json::from_str::<Settings>(&format!(r#"{{"castleName":"{}"}}"#, "a".repeat(30))).unwrap().normalized();
        assert_eq!(long.castle_name.map(|n| n.chars().count()), Some(20));
        let empty: Settings = serde_json::from_str::<Settings>(r#"{"castleName":" <> "}"#).unwrap().normalized();
        assert_eq!(empty.castle_name, None);
    }

    #[test]
    fn the_heart_starts_on_with_every_feeling_and_heavy_ones_kept_quiet() {
        let fresh = Settings::default();
        assert!(fresh.heart_on && !fresh.heart_heavy_aloud);
        assert_eq!(fresh.heart_feelings, crate::heart::all_feelings());
        let old: Settings = serde_json::from_str::<Settings>(r#"{"setupDone":true}"#).unwrap().normalized();
        assert!(old.heart_on && old.heart_feelings.len() == 12, "an older file reads on, every feeling");
        let calm: Settings = serde_json::from_str::<Settings>(r#"{"heartFeelings":[" Sad ","glad","angry","glad"],"heartOn":false}"#).unwrap().normalized();
        assert_eq!(calm.heart_feelings, vec!["glad".to_string(), "sad".to_string()], "list words only, once, in order");
        assert!(!calm.heart_on);
    }

    #[test]
    fn every_note_wakes_unless_the_member_sets_a_limit() {
        let of = |json: &str| serde_json::from_str::<Settings>(json).unwrap().normalized().wake_note_tokens;
        assert_eq!(Settings::default().wake_note_tokens, 0);
        assert_eq!(of(r#"{"setupDone":true}"#), 0);
        assert_eq!(of(r#"{"wakeNoteTokens":0}"#), 0);
        assert_eq!(of(r#"{"wakeNoteTokens":5}"#), 1_000);
        assert_eq!(of(r#"{"wakeNoteTokens":8000}"#), 8_000);
        assert_eq!(of(r#"{"wakeNoteTokens":4000000}"#), 100_000);
    }

    #[test]
    fn a_missing_file_gives_the_defaults_with_start_up_off() {
        let folder = temp_folder("missing");
        let (settings, warning) = load(&folder.join(FILE_NAME));
        assert_eq!(settings, Settings::default());
        assert!(!settings.start_with_windows);
        assert!(!settings.minimize_to_taskbar, "the minus button hides to the tray unless the member chooses the taskbar");
        assert!(!settings.setup_done);
        assert_eq!(settings.cli, Cli::Claude);
        assert!(warning.is_none());
    }

    #[test]
    fn settings_survive_a_save_and_a_load() {
        let folder = temp_folder("roundtrip");
        let path = folder.join(FILE_NAME);
        let settings = Settings {
            memory_folder: Some("D:\\MemoryCore".into()),
            cli: Cli::Codex,
            automations_paused: false,
            automations_commands: Vec::new(),
            companion_name: Some("Lyra".into()),
            castle_name: Some("Lyra Hall".into()),
            member_name: Some("Rin".into()),
            relationship_style: Some("Friendly partner".into()),
            theme: Some("constellation".into()),
            start_with_windows: true,
            start_session_on_launch: false,
            minimize_to_taskbar: true,
            gpu_compositing: false,
            update_by_itself: true,
            dream_at_night: true,
            problem_reports: false,
            report_problems: "ask".into(),
            alert_sound: true,
            alert_sound_name: "koto".into(),
            alert_notify: false,
            alert_when: "named".into(),
            alert_reactions: false,
            alerts: BTreeMap::new(),
            room_pictures_on: true,
            room_pictures_per_day: 3,
            room_picture_quality: "medium".into(),
            room_voices_on: true,
            room_voices_per_day: 4,
            room_voice_id: Some("21m00Tcm4TlvDq8ikWAM".into()),
            voice_id: Some("pNInz6obpgDQGcFmaJgB".into()),
            room_shelf_on: true,
            daily_mood_on: false,
            heart_on: false,
            heart_feelings: vec!["glad".into(), "proud".into()],
            heart_heavy_aloud: true,
            keeper_speaks: false,
            tell_time: false,
            wake_brief: false,
            wake_note_tokens: 8_000,
            forge_proposals: false,
            dev_auto_commit: vec!["D:/Projects/shop".into()],
            display_clock: true,
            clock_format: "12h".into(),
            voicestudio_on: true,
            telegram_bridge_on: true,
            telegram_bridge_chat_id: Some("123456789".into()),
            discord_bridge_on: true,
            discord_bridge_channel_id: Some("987654321".into()),
            whatsapp_bridge_on: true,
            whatsapp_bridge_chat_id: Some("6591234567@s.whatsapp.net".into()),
            whatsapp_bridge_me_name: Some("Rin".into()),
            whatsapp_bridge_me_digits: Some("6591234567".into()),
            whatsapp_guests: vec![WhatsAppGuest { chat_id: "60123456789@s.whatsapp.net".into(), name: "Aina".into(), digits: Some("60123456789".into()), approved_at: 1 }],
            show_usage_card: false,
            living_wallpaper: false,
            wallpaper_sound: false,
            sound_silent: true,
            sound_silences_browser: false,
            room_companion_key_id: Some("17".into()),
            room_companion_name: Some("Lyra".into()),
            world: WorldSettings {
                music: false,
                volume: 0.25,
                folders: vec!["D:\\Pictures".into()],
                screens: vec![WorldScreen { screen: "\\\\.\\DISPLAY5".into(), world: "3d/crystal-isle".into(), camera: "orbit".into(), on: true, ..WorldScreen::default() }],
            },
            castle_screen: "\\\\.\\DISPLAY1".into(),
            window_layout: "left".into(),
            window_bounds: Some([10, 20, 1600, 900]),
            window_layout_before: "left".into(),
            setup_done: true,
            quick_actions: vec![QuickAction { label: "Plan my day".into(), command: "plan my day".into() }],
            backup_after_diary: true,
            room_companion_mode: "named".into(),
            rooms: { let mut r = all_rooms_on(); r.insert("story".into(), false); r },
            story_look: "jrpg".into(),
            last_seen_version: Some("0.2.0".into()),
            link_on: false,
            room_may_pass: true,
            db_port: Some(3307),
            db_external: false,
            db_keep_running: true,
            db_boot_at_wake: false,
            db_offer_seen: true,
            dev_tabs: vec![Some("D:/Projects/shop".into()), None],
            dev_tab_numbers: vec![1],
            dev_projects: vec!["D:/Projects/shop".into()],
            project_databases: BTreeMap::from([(
                "d:/projects/shop".to_string(),
                ProjectDb { local: None, production: Some(DbLogin { host: "db.example".into(), port: 25060, database: "shop".into(), user: "app".into(), ca: None }) },
            )]),
            dev_run_commands: vec![("D:/Projects/shop".into(), "npm run dev -- --port 3001".into())],
            dev_run_trusted: vec!["D:/Projects/shop|npm run dev".into()],
            only_this_companion: true,
            diary_look: "book".into(),
            main_start: "continue".into(),
            share_fallback: false,
            claude_skip_permissions: true,
            claude_chrome: true,
            claude_arguments: vec!["--add-dir".into(), "D:/Projects/shared notes".into()],
            claude_variables: vec![("MAX_THINKING_TOKENS".into(), "32000".into())],
            claude_remote_control: true,
            claude_remote_control_name: "Mira at home".into(),
            codex_search: false,
            this_node: true,
            unknown: BTreeMap::from([("aNewerSetting".to_string(), serde_json::json!(1))]),
            link_open: "system".into(),
            browser_remember: false,
            browser_restore: false,
            browser_private_remember: true,
            browser_profile_read: false,
            browser_welcome: BTreeMap::from([("history".to_string(), "yes".to_string())]),
            browser_site_check: true,
            browser_block_ads: true,
            browser_vpn_host: "vpn.example.org".into(),
            browser_vpn_port: 5555,
            browser_vpn_hub: "HOME".into(),
            browser_vpn_user: "rin".into(),
            browser_ads_block: vec!["widgets.example.net".into()],
            browser_ads_allow: vec!["ads.partner.example".into()],
            browser_search_sites: vec!["wiki https://example.org/w?search=%s".into()],
            browser_new_tab: "blank".into(),
            browser_opens: "castle".into(),
            scriptorium_layout: "studio".into(),
            downloads_folder: Some("D:/Downloads".into()),
            downloads_sort: false,
            downloads_video_pick: Some("720p".into()),
            browser_out_place: Some(OutPlace { x: -1600, y: 120, w: 1240.5, h: 800.0 }),
            room_places: [("dev".to_string(), OutPlace { x: 1920, y: 40, w: 1180.0, h: 780.0 })].into(),
            rooms_out: vec!["dev".into()],
            browser_language: "ja".into(),
            browser_translate_sites: vec!["ncode.syosetu.com".into()],
            emotion_room_voice: false,
            emotion_market_voice: false,
            profile_look: "constellation".into(),
            mic_shortcut: Some(MicShortcut { code: "KeyK".into(), shift: true, alt: false }),
            dev_root: Some("D:/Projects".into()),
            video_model: Some("dreamina-seedance-2-6-261215".into()),
            tab_order: vec!["dev".into(), "home".into(), "chat".into()],
            pinned_rooms: vec!["dev".into(), "calendar".into()],
            model_seats: [("claude".to_string(), [("story".to_string(), crate::model_seats::SeatChoice { model: Some("sonnet".into()), effort: Some("high".into()) })].into())].into(),
            room_groups: RoomGroups::default(),
            worldsmith_online_ok: Vec::new(),
            widgets_off: vec!["growth".into()],
            widgets_on: vec!["weather".into()],
            widget_sizes: [("clock".to_string(), "l".to_string())].into_iter().collect(),
            widget_places: [("seed".to_string(), [("today".to_string(), WidgetPlace { left: 12.5, top: 40.0 })].into_iter().collect())].into_iter().collect(),
            widget_grid: [("today".to_string(), WidgetCell { x: 4.0, y: 1.0, w: 2.0, h: 2.0 })].into_iter().collect(),
            widget_snap: false,
            meter_watch: crate::meter_watch::MeterWatch { on: false, cpu: 75, memory: 85 },
            gpu_gauges: crate::gpu::GpuGauges { on: false },
            solat: crate::solat::SolatSettings { zone: "PRK02".into(), places: "Ipoh".into(), remind_minutes: 10 },
            weather: crate::weather::WeatherSettings { place: Some(crate::weather::Place { name: "Ipoh".into(), region: "Perak, Malaysia".into(), lat: 4.6, lon: 101.08 }), units: "imperial".into() },
            sweep: crate::sweep::SweepSettings { look: Some("broom".into()), recycle_bin: true },
            torrents: crate::torrents::TorrentSettings { down_kb: 2048, up_kb: 100, peers: 40, dht: false, choose: true },
            sentinel: crate::sentinel::SentinelSettings { on: true, model: Some("opus".into()), patrol_minutes: 30, network: true },
            credits: crate::credits::CreditsSaved { seedance_budget: Some(20.0), suno_peak: Some(800.0), ..Default::default() },
            comfy: crate::comfy::ComfySettings { on: true, address: "http://127.0.0.1:8188".into(), start: "start.bat".into(), model: "m.safetensors".into(), workflow: "qwen.json".into(), limit_minutes: 20, bindings: crate::comfy::Bindings { prompt: vec![crate::comfy::Target { node: "6".into(), input: "text".into() }], ..Default::default() } },
            inbox_mailboxes: vec![crate::inbox::Mailbox { id: "shop".into(), name: "Shop".into(), address: "me@gmail.com".into(), host: "imap.gmail.com".into(), colour: "#8ab4ff".into() }],
        };
        save(&path, &settings).unwrap();
        assert_eq!(load(&path), (settings, None));
        assert!(!folder.join("settings.json.partial").exists());
    }

    #[test]
    fn the_video_model_starts_unset_and_is_only_ever_an_id() {
        let read = |text: &str| serde_json::from_str::<Settings>(text).unwrap().normalized().video_model;
        assert_eq!(read(r#"{"setupDone":true}"#), None);
        assert_eq!(read(r#"{"videoModel":" dreamina-seedance-2-6-261215 "}"#).as_deref(), Some("dreamina-seedance-2-6-261215"));
        assert_eq!(read(r#"{"videoModel":"seedance/../x"}"#), None);
        assert_eq!(read(r#"{"videoModel":""}"#), None);
    }

    #[test]
    fn a_browser_windows_place_round_trips_and_starts_unset() {
        assert_eq!(Settings::default().browser_out_place, None);
        let old: Settings = serde_json::from_str(r#"{"setupDone":true}"#).unwrap();
        assert_eq!(old.browser_out_place, None, "a settings file from before has no place");
        let saved: Settings = serde_json::from_str(r#"{"browserOutPlace":{"x":2000,"y":-40,"w":1100,"h":760}}"#).unwrap();
        assert_eq!(saved.browser_out_place, Some(OutPlace { x: 2000, y: -40, w: 1100.0, h: 760.0 }));
        let text = serde_json::to_string(&saved).unwrap();
        assert!(text.contains("\"browserOutPlace\":{\"x\":2000,\"y\":-40,\"w\":1100.0,\"h\":760.0}"));
        let back: Settings = serde_json::from_str(&text).unwrap();
        assert_eq!(back.browser_out_place, saved.browser_out_place);
    }

    #[test]
    fn a_project_commits_by_itself_only_when_ticked() {
        let s = Settings { dev_auto_commit: vec!["D:/Projects/shop/".into()], ..Settings::default() };
        assert!(Settings::default().dev_auto_commit.is_empty(), "off for every project by default");
        assert!(s.auto_commits(Path::new("D:/Projects/shop")));
        assert!(!s.auto_commits(Path::new("D:/Projects/garden")));
        assert!(same_folder("D:\\Projects\\shop", "D:/Projects/shop/"));
    }

    #[test]
    fn the_cli_is_written_in_lowercase() {
        let text = serde_json::to_string(&Settings { cli: Cli::Codex, ..Settings::default() }).unwrap();
        assert!(text.contains("\"cli\":\"codex\""));
        assert_eq!(Cli::Codex.command(), "codex");
        assert_eq!(Cli::Claude.label(), "Claude Code");
    }

    #[test]
    fn four_providers_round_trip_by_their_ids() {
        assert_eq!(Cli::ALL.len(), 4);
        for cli in Cli::ALL {
            let text = serde_json::to_string(&cli).unwrap();
            assert_eq!(text, format!("\"{}\"", cli.id()), "the serde name is the id");
            assert_eq!(serde_json::from_str::<Cli>(&text).unwrap(), cli);
            assert_eq!(Cli::from_id(cli.id()), Some(cli));
        }
        assert_eq!(Cli::from_id("agy"), None, "the command is not the id");
        assert_eq!((Cli::Gemini.command(), Cli::Grok.command()), ("agy", "grok"));
        assert_eq!((Cli::Gemini.label(), Cli::Grok.label()), ("Gemini", "Grok"));
    }

    #[test]
    fn what_each_provider_can_do() {
        assert_eq!(Cli::ALL.map(Cli::boot_flag), [Some("--append-system-prompt-file"), None, None, None]);
        assert_eq!(Cli::ALL.map(Cli::isolates), [true, false, false, false]);
        assert_eq!(Cli::ALL.map(Cli::pins_id), [true, false, false, true]);
        assert_eq!(Cli::ALL.map(Cli::headless), [Some("-p"), Some("exec"), None, Some("-p")]);
        assert_eq!(Cli::ALL.map(Cli::draws_itself), [false, true, false, false]);
    }

    #[test]
    fn a_broken_file_gives_the_defaults_and_a_reason() {
        let folder = temp_folder("broken");
        let path = folder.join(FILE_NAME);
        fs::write(&path, "{ not json").unwrap();
        let (settings, warning) = load(&path);
        assert_eq!(settings, Settings::default());
        assert!(warning.is_some());
    }

    #[test]
    fn unknown_and_missing_fields_are_tolerated() {
        let folder = temp_folder("partial");
        let path = folder.join(FILE_NAME);
        fs::write(&path, r#"{"memoryFolder":"D:\\MemoryCore","somethingNew":1}"#).unwrap();
        let (settings, _) = load(&path);
        assert_eq!(settings.memory_folder.as_deref(), Some("D:\\MemoryCore"));
        assert!(settings.start_session_on_launch);
        assert!(!settings.minimize_to_taskbar, "a settings file from before this option keeps the tray behaviour");
        assert!(settings.show_usage_card, "a settings file from before the card switch shows the card");
        assert!(settings.living_wallpaper, "a settings file from before living wallpapers starts with them on, whatever its old wallpaperMotion said");
        let old: Settings = serde_json::from_str(r#"{"wallpaperMotion":false}"#).unwrap();
        assert!(old.living_wallpaper, "the old switch's saved false never keeps the new one off");
        let off: Settings = serde_json::from_str(r#"{"livingWallpaper":false}"#).unwrap();
        assert!(!off.living_wallpaper, "a member's own off stays off");
        assert!(settings.wallpaper_sound, "a settings file from before wallpaper sounds starts with them on");
        let quiet: Settings = serde_json::from_str(r#"{"wallpaperSound":false}"#).unwrap();
        assert!(!quiet.wallpaper_sound, "a member's own silence stays");
        assert_eq!(settings.world, WorldSettings::default());
    }

    #[test]
    fn text_is_trimmed_and_odd_values_are_brought_back_in_range() {
        let settings = Settings {
            room_companion_key_id: Some("   ".into()),
            companion_name: Some("   ".into()),
            world: WorldSettings { volume: 3.0, ..WorldSettings::default() },
            ..Settings::default()
        }
        .normalized();
        assert_eq!(settings.room_companion_key_id, None);
        assert_eq!(settings.companion_name, None);
        assert_eq!(settings.world.volume, 1.0);
        assert_eq!(settings.companion_label(), "Your companion");
    }

    #[test]
    fn a_screen_with_odd_world_settings_is_brought_back_in_range() {
        let screen = WorldScreen {
            world: "3d/../secrets".into(),
            camera: "drone".into(),
            glide: "teleport".into(),
            hold_min: 500,
            hold_max: 1,
            shots: vec!["selfie".into()],
            seconds: 0,
            ..WorldScreen::default()
        }
        .normalized();
        assert_eq!(screen.world, DEFAULT_WORLD);
        assert_eq!(screen.camera, "director");
        assert_eq!(screen.glide, "mix");
        assert_eq!((screen.hold_min, screen.hold_max), (3, 120));
        assert_eq!(screen.shots.len(), SHOTS.len());
        assert_eq!(screen.seconds, 4);
        let kept = WorldScreen { shots: vec!["crane".into(), "close".into(), "close".into()], ..WorldScreen::default() }.normalized();
        assert_eq!(kept.shots, vec!["close".to_string(), "crane".to_string()]);
    }

    #[test]
    fn world_ids_are_a_kind_and_a_plain_slug() {
        assert!(is_world_id("3d/crystal-isle"));
        assert!(is_world_id("my/star-garden-2"));
        assert!(is_world_id("2d/mine"));
        assert!(!is_world_id("3d/Crystal"));
        assert!(!is_world_id("my/a\\b"));
        assert!(!is_world_id("my/"));
        assert!(!is_world_id("my/-x"));
        assert!(!is_world_id("5d/x"));
        assert!(!is_world_id("crystal-isle"));
    }

    #[test]
    fn every_room_starts_on_but_the_library_home_cannot_be_off_and_unknown_rooms_go() {
        let fresh = Settings::default();
        assert!(ROOMS.iter().filter(|r| !ROOMS_OFF_AT_FIRST.contains(r)).all(|r| fresh.room_on(r)));
        assert!(!fresh.room_on("library"), "the Library waits for the member's switch");
        assert!(!fresh.room_on("market"), "the Market waits for the member's switch");
        assert!(!fresh.room_on("worldsmith"), "WORLDSMITH waits for the member's switch");
        assert!(!fresh.room_on("scriptorium"), "SCRIPTORIUM waits for the member's switch while it is early");
        assert!(ROOMS.contains(&"photo") && fresh.room_on("photo"), "PHOTO is on at first");
        assert!(ROOMS.contains(&"music") && fresh.room_on("music"), "MUSIC STUDIO is on at first");
        let mut rooms = std::collections::BTreeMap::new();
        rooms.insert("story".to_string(), false);
        rooms.insert("home".to_string(), false);
        rooms.insert("spaceship".to_string(), true);
        let s = Settings { rooms, ..Settings::default() }.normalized();
        assert!(!s.room_on("story"));
        assert!(s.room_on("home"));
        assert!(s.room_on("world"), "a room missing from the file is on");
        assert!(s.room_on("photo"), "PHOTO is on for a Castle that never chose it");
        assert!(s.room_on("music"), "MUSIC STUDIO is on for a Castle that never chose it");
        assert!(!s.room_on("market"), "the Market stays off for a Castle that never chose it");
        assert!(!s.rooms.contains_key("spaceship") && !s.rooms.contains_key("home"));
        assert_eq!(s.rooms.len(), ROOMS.len() + WINDOW_TILES.len(), "every room and both window tiles");
    }

    #[test]
    fn a_setting_this_castle_does_not_know_survives_a_save() {
        let folder = temp_folder("unknown-kept");
        let path = folder.join(FILE_NAME);
        fs::write(&path, r#"{"memoryFolder":"D:\\MemoryCore","aNewerSetting":{"on":true},"anotherOne":7}"#).unwrap();
        let (settings, _) = load(&path);
        assert_eq!(settings.unknown.get("aNewerSetting"), Some(&serde_json::json!({"on": true})));
        save(&path, &settings).unwrap();
        let written: serde_json::Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(written["aNewerSetting"]["on"], true, "an older Castle never resets a newer one's setting");
        assert_eq!(written["anotherOne"], 7);
        assert_eq!(written["memoryFolder"], "D:\\MemoryCore");
        assert!(written.get("unknown").is_none(), "kept at the top level, as the newer Castle wrote them");
    }

    #[test]
    fn a_newer_castles_version_is_noticed() {
        assert!(version_newer("0.10.0", "0.9.3"));
        assert!(version_newer("1.0.0", "0.99.99"));
        assert!(!version_newer("0.5.0", "0.5.0"));
        assert!(!version_newer("0.2.25", "0.5.0"));
        assert!(!version_newer("soon", "0.5.0"));
        let newer = Settings { last_seen_version: Some("999.0.0".into()), ..Settings::default() };
        assert_eq!(used_by_newer(&newer).as_deref(), Some("999.0.0"));
        assert_eq!(used_by_newer(&Settings { last_seen_version: Some("0.0.1".into()), ..Settings::default() }), None);
    }

    #[test]
    fn the_last_seen_version_is_trimmed_and_starts_unset() {
        assert_eq!(Settings::default().last_seen_version, None);
        assert_eq!(Settings { last_seen_version: Some(" 0.2.0 ".into()), ..Settings::default() }.normalized().last_seen_version.as_deref(), Some("0.2.0"));
        assert_eq!(Settings { last_seen_version: Some("  ".into()), ..Settings::default() }.normalized().last_seen_version, None);
    }

    #[test]
    fn the_browser_and_artifacts_tiles_can_be_pinned() {
        let s = Settings { pinned_rooms: vec!["artifacts".into(), "browser".into(), "nowhere".into()], ..Settings::default() }.normalized();
        assert_eq!(s.pinned_rooms, vec!["artifacts", "browser"]);
    }

    #[test]
    fn links_open_in_castle_by_default_and_the_browser_keeps_sign_ins() {
        let d = Settings::default();
        assert_eq!((d.link_open.as_str(), d.browser_remember, d.browser_new_tab.as_str()), ("castle", true, "shortcuts"));
        assert_eq!(Settings { link_open: "ask".into(), ..Settings::default() }.normalized().link_open, "ask");
        assert_eq!(Settings { link_open: "nowhere".into(), browser_new_tab: "x".into(), ..Settings::default() }.normalized().link_open, "castle");
        assert_eq!(Settings { browser_new_tab: "x".into(), ..Settings::default() }.normalized().browser_new_tab, "shortcuts");
        assert_eq!(Settings::default().browser_opens, "window", "the browser keeps its own window to begin with");
        assert_eq!(Settings { browser_opens: "castle".into(), ..Settings::default() }.normalized().browser_opens, "castle");
        assert_eq!(Settings { browser_opens: "sideways".into(), ..Settings::default() }.normalized().browser_opens, "window");
        let old: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!((old.link_open.as_str(), old.browser_remember), ("castle", true), "a settings file from before has the defaults");
        assert!(d.browser_restore && old.browser_restore, "the tabs come back from the start, an older settings file too");
        assert!(!d.browser_private_remember && !old.browser_private_remember, "private browsing is remembered only once the member turns it on");
        assert!(d.browser_profile_read && old.browser_profile_read, "normal browsing feeds MY PROFILE from the start, an older settings file too");
        assert!(old.browser_welcome.is_empty() && !old.browser_site_check, "the welcome is offered and the site check waits for a yes");
    }

    #[test]
    fn the_scriptorium_layout_is_classic_or_studio_and_classic_at_first() {
        assert_eq!(Settings::default().scriptorium_layout, "classic");
        assert_eq!(Settings { scriptorium_layout: "studio".into(), ..Settings::default() }.normalized().scriptorium_layout, "studio");
        assert_eq!(Settings { scriptorium_layout: "Studio ".into(), ..Settings::default() }.normalized().scriptorium_layout, "classic");
        assert_eq!(Settings { scriptorium_layout: String::new(), ..Settings::default() }.normalized().scriptorium_layout, "classic");
        let old: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(old.normalized().scriptorium_layout, "classic", "an older settings file opens the classic layout");
    }

    #[test]
    fn remote_control_starts_off_and_its_name_is_kept_tidy() {
        assert!(!Settings::default().claude_remote_control, "off by default");
        let old: Settings = serde_json::from_str("{}").unwrap();
        assert!(!old.claude_remote_control && old.claude_remote_control_name.is_empty(), "an older file reads it as off");
        let s = Settings { claude_remote_control_name: "  Mira\tat\nhome  ".into(), ..Settings::default() }.normalized();
        assert_eq!(s.claude_remote_control_name, "Mira at home");
        let long = Settings { claude_remote_control_name: "x".repeat(200), ..Settings::default() }.normalized();
        assert_eq!(long.claude_remote_control_name.chars().count(), REMOTE_NAME_MAX);
    }

    #[test]
    fn the_main_start_is_one_of_the_three_and_rests_by_default() {
        assert_eq!(Settings::default().main_start, "rested");
        assert!(Settings::default().share_fallback, "a spent share falls back unless the member turns it off");
        assert!(!Settings::default().claude_skip_permissions && !Settings::default().claude_chrome, "both launch switches start off");
        let old: Settings = serde_json::from_str("{}").unwrap();
        assert!(!old.claude_skip_permissions && !old.claude_chrome, "a settings file from before the switches reads them as off");
        assert!(old.claude_arguments.is_empty() && old.claude_variables.is_empty());
        let own = Settings { claude_arguments: vec![" --add-dir ".into(), "--resume".into()], claude_variables: vec![("A".into(), "1".into()), ("GITHUB_TOKEN".into(), "x".into())], ..Settings::default() }.normalized();
        assert_eq!((own.claude_arguments, own.claude_variables), (vec!["--add-dir".to_string()], vec![("A".to_string(), "1".to_string())]), "a save keeps only what a session may be given");
        assert_eq!(Settings { main_start: "fresh".into(), ..Settings::default() }.normalized().main_start, "fresh");
        assert_eq!(Settings { main_start: "sometimes".into(), ..Settings::default() }.normalized().main_start, "rested");
    }

    #[test]
    fn the_diary_look_is_one_of_the_three() {
        assert_eq!(Settings::default().diary_look, "list");
        assert_eq!(Settings { diary_look: "calendar".into(), ..Settings::default() }.normalized().diary_look, "calendar");
        assert_eq!(Settings { diary_look: "scroll".into(), ..Settings::default() }.normalized().diary_look, "list");
    }

    #[test]
    fn the_story_look_is_one_of_the_five() {
        assert_eq!(Settings::default().story_look, "classic");
        assert_eq!(Settings { story_look: "messenger".into(), ..Settings::default() }.normalized().story_look, "messenger");
        assert_eq!(Settings { story_look: "hologram".into(), ..Settings::default() }.normalized().story_look, "classic");
    }

    #[test]
    fn a_new_member_has_every_screen_off() {
        assert!(Settings::default().world.screens.is_empty());
        assert!(!WorldScreen::default().on);
    }

    #[test]
    fn quick_actions_are_one_clean_line_each() {
        let settings = Settings {
            quick_actions: vec![
                QuickAction { label: " Review ".into(), command: "review\r\nmy week ".into() },
                QuickAction { label: "".into(), command: "x".into() },
            ],
            ..Settings::default()
        }
        .normalized();
        assert_eq!(settings.quick_actions, vec![QuickAction { label: "Review".into(), command: "review  my week".into() }]);
    }

}
