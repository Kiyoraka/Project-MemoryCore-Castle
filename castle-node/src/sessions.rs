//! Sessions (contract 3): one terminal running the CLI in a project's folder.
//!
//! A slot is one session id and its terminal. A resume of an id whose slot is still in memory is the next
//! generation on the same slot (4.3). The rows in the database outlive the node; the slots do not.

use std::collections::{HashMap, HashSet, VecDeque};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use time::OffsetDateTime;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

use crate::clock;
use crate::memory::Memory;
use crate::projects::{self, ProjectEntry};
use crate::wake;
use crate::pty::{Control, CursorAnswer, Killer, Launch, Locator, Spawner, CURSOR_ANSWER};
use crate::question::{self, Question};
use crate::tool::{self, Mode, Tool};
use crate::transcript;

pub const COLUMNS: u16 = 120;
pub const ROWS: u16 = 30;
/// The last bytes of the current generation that the node keeps (4.3).
pub const KEPT_BYTES: usize = 512 * 1024;
/// How long an ended session's slot (and its kept bytes) stays in memory. Its row stays.
pub const KEEP_ENDED_SLOTS_FOR: Duration = Duration::from_secs(6 * 60 * 60);
/// How long a stop, or a resume, waits for the end to be written.
const END_WAIT: Duration = Duration::from_secs(30);
/// How long the last output may trail the program's end before the session counts as ended.
const DRAIN_WAIT: Duration = Duration::from_millis(500);

/// The most output one watcher may hold unsent. Past it the watcher is dropped and told `Lagged` (4.5).
pub const MAX_PENDING: usize = 4 * 1024 * 1024;

/// The pause between the keys of an answer, so the menu takes each arrow before the next.
const KEY_GAP: Duration = Duration::from_millis(60);

pub const NO_SUCH_SESSION: &str = "There is no such session on this node.";

/// A start the node will not do, with the HTTP status and a plain message for the person.
#[derive(Debug, PartialEq, Eq)]
pub struct Refusal {
    pub status: u16,
    pub message: String,
}

fn refuse(status: u16, message: impl Into<String>) -> Refusal {
    Refusal { status, message: message.into() }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Started {
    pub id: String,
    pub project: String,
    pub started_at_utc: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionView {
    pub id: String,
    pub project: String,
    pub running: bool,
    pub started_at_utc: String,
    pub ended_at_utc: Option<String>,
    pub exit_code: Option<i64>,
    /// The tool the session runs, as Castle names it (claude, codex, gemini, grok).
    pub cli: &'static str,
    /// How freely it acts: manual, auto or bypass (None for a session from before modes).
    pub mode: Option<&'static str>,
    /// While running: a question the CLI is asking in its terminal (question.rs), for the person to answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asking: Option<Question>,
    /// While running: whether the conversation's record (`<id>.jsonl`) exists yet. The CLI writes it after the
    /// first message; still missing long after one, the CLI did not keep the id it was given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_found: Option<bool>,
}

/// The kept bytes of one generation. `end` is the offset after the last byte ever written.
struct Ring {
    bytes: VecDeque<u8>,
    end: u64,
}

impl Ring {
    fn new() -> Ring {
        Ring { bytes: VecDeque::new(), end: 0 }
    }

    fn push(&mut self, more: &[u8]) {
        self.end += more.len() as u64;
        self.bytes.extend(more);
        let over = self.bytes.len().saturating_sub(KEPT_BYTES);
        self.bytes.drain(..over);
    }
}

struct SlotState {
    generation: u64,
    running: bool,
    exit_code: Option<i64>,
    ended_at: Option<Instant>,
    /// True once the current start's end is in the database.
    end_written: bool,
    killer: Option<Box<dyn Killer>>,
    ring: Ring,
    /// The terminal's screen as a person would see it, kept from the same output (question.rs reads it).
    screen: vt100::Parser,
    watchers: Vec<Watcher>,
    next_watcher: u64,
}

struct Slot {
    id: String,
    state: Mutex<SlotState>,
    /// Apart from `state`: a write into a full terminal may block, and the output must keep flowing meanwhile.
    control: Mutex<Option<Box<dyn Control>>>,
    /// Holds memory text, so it goes when the session ends.
    wake_file: PathBuf,
    changed: Condvar,
}

/// What a watcher of a session is sent, in order (4.5).
#[derive(Debug, PartialEq, Eq)]
pub enum StreamItem {
    Output { generation: u64, offset: u64, bytes: Vec<u8> },
    Exited { exit_code: Option<i64> },
    /// The watcher fell too far behind and was dropped; it attaches again from its next offset.
    Lagged,
}

struct Watcher {
    id: u64,
    tx: UnboundedSender<StreamItem>,
    pending: Arc<AtomicUsize>,
}

/// One watcher's end of a session's stream. Whoever takes an `Output` item off `items` subtracts its length
/// from `pending`.
pub struct Attachment {
    pub watcher: u64,
    pub items: UnboundedReceiver<StreamItem>,
    pub pending: Arc<AtomicUsize>,
}

/// What the stream (plan step 3) starts from: the generation, the offset of the first kept byte, the bytes.
pub struct Snapshot {
    pub generation: u64,
    pub offset: u64,
    pub bytes: Vec<u8>,
    pub running: bool,
}

struct Registry {
    slots: HashMap<String, Arc<Slot>>,
    starting: HashSet<String>,
}

pub struct Sessions {
    db: Arc<Mutex<Connection>>,
    registry: Mutex<Registry>,
    spawner: Arc<dyn Spawner>,
    locator: Arc<dyn Locator>,
    data_folder: PathBuf,
    cap: i64,
    memory: Arc<Memory>,
    /// The files that wake when a project names none (`wakeFiles` in node.json).
    wake_files: Vec<String>,
    /// The tool a project runs when it names none (`defaultCli` in node.json).
    default_tool: Tool,
    /// How freely a session acts when its start names no mode (`permissionMode` in node.json).
    default_mode: Mode,
}

/// What the node keeps about a session besides its terminal: its tool, the tool's own id of the
/// conversation (Codex names its own), the project's folder and when it started.
struct Row {
    tool: Tool,
    mode: Option<Mode>,
    tool_id: Option<String>,
    folder: Option<String>,
    started: std::time::SystemTime,
}

impl Sessions {
    /// Opens the session rows. A row left without an end by an earlier run of the node is marked ended now,
    /// with no exit code.
    pub fn open(
        database: &Path,
        data_folder: &Path,
        cap: i64,
        memory: Arc<Memory>,
        wake_files: Vec<String>,
        default_tool: Tool,
        default_mode: Mode,
        spawner: Arc<dyn Spawner>,
        locator: Arc<dyn Locator>,
    ) -> Result<Sessions, String> {
        let db = Connection::open(database).map_err(|e| format!("The node's database could not be opened: {e}"))?;
        db.busy_timeout(Duration::from_secs(5)).map_err(|e| e.to_string())?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS sessions (
                 id            TEXT PRIMARY KEY,
                 project       TEXT NOT NULL,
                 rig           TEXT,
                 started_utc   TEXT NOT NULL,
                 started_order INTEGER NOT NULL,
                 ended_utc     TEXT,
                 exit_code     INTEGER
             );",
        )
        .map_err(|e| format!("The node's database could not be prepared: {e}"))?;
        // Columns an older node did not have: the tool (Claude Code when empty), its own id, the folder.
        let have: Vec<String> = db
            .prepare("PRAGMA table_info(sessions)")
            .and_then(|mut q| q.query_map([], |r| r.get::<_, String>(1))?.collect())
            .map_err(|e| e.to_string())?;
        for column in ["tool", "tool_id", "folder", "mode"] {
            if !have.iter().any(|c| c == column) {
                db.execute(&format!("ALTER TABLE sessions ADD COLUMN {column} TEXT"), []).map_err(|e| format!("The node's database could not be prepared: {e}"))?;
            }
        }
        db.execute("UPDATE sessions SET ended_utc = ?1, exit_code = NULL WHERE ended_utc IS NULL", params![clock::now()])
            .map_err(|e| e.to_string())?;
        sweep_wake_files(&data_folder.join("wake"));
        Ok(Sessions {
            db: Arc::new(Mutex::new(db)),
            registry: Mutex::new(Registry { slots: HashMap::new(), starting: HashSet::new() }),
            spawner,
            locator,
            data_folder: data_folder.to_path_buf(),
            cap: cap.max(1),
            memory,
            wake_files,
            default_tool,
            default_mode,
        })
    }

    fn row(&self, id: &str) -> Result<Option<Row>, String> {
        self.db
            .lock()
            .unwrap()
            .query_row("SELECT tool, tool_id, folder, started_order, mode FROM sessions WHERE id = ?1", params![id], |r| {
                Ok((r.get::<_, Option<String>>(0)?, r.get::<_, Option<String>>(1)?, r.get::<_, Option<String>>(2)?, r.get::<_, i64>(3)?, r.get::<_, Option<String>>(4)?))
            })
            .optional()
            .map(|found| {
                found.map(|(tool, tool_id, folder, order, mode)| Row {
                    tool: tool.as_deref().and_then(Tool::from_name).unwrap_or(Tool::Claude),
                    mode: mode.as_deref().and_then(Mode::from_name),
                    tool_id,
                    folder,
                    started: std::time::UNIX_EPOCH + Duration::from_nanos(order.max(0) as u64),
                })
            })
            .map_err(|e| e.to_string())
    }

    /// The tool's own record of a session this node started, when it exists. Codex's is found once after
    /// its start (by folder and time) and its id kept, so `codex resume` can pick it up later.
    pub fn record_of(&self, id: &str) -> Result<Option<PathBuf>, String> {
        let Some(row) = self.row(id)? else { return Ok(None) };
        Ok(match row.tool {
            Tool::Claude => transcript::claude_folder().and_then(|folder| transcript::find(&folder, id)),
            Tool::Grok => tool::grok_sessions().and_then(|folder| tool::grok_record(&folder, id)),
            Tool::Agy => None,
            Tool::Codex => {
                let Some(sessions) = tool::codex_sessions() else { return Ok(None) };
                match (&row.tool_id, &row.folder) {
                    (Some(known), _) => tool::codex_record_with_id(&sessions, known),
                    (None, Some(folder)) => {
                        let found = tool::codex_record_since(&sessions, Path::new(folder), row.started);
                        if let Some(codex_id) = found.as_deref().and_then(tool::codex_id_of) {
                            let _ = self.db.lock().unwrap().execute("UPDATE sessions SET tool_id = ?1 WHERE id = ?2", params![codex_id, id]);
                        }
                        found
                    }
                    (None, None) => None,
                }
            }
        })
    }

    /// The tool a project runs when it names none.
    pub fn default_tool(&self) -> Tool {
        self.default_tool
    }

    /// Sessions whose terminal runs now.
    pub fn running_count(&self) -> i64 {
        let registry = self.registry.lock().unwrap();
        registry.slots.values().filter(|s| s.state.lock().unwrap().running).count() as i64
    }

    /// Starts the CLI in a project's folder. Blocks while the terminal starts; call it off the async threads.
    /// The refusals come in the contract's order.
    pub fn start(&self, project_name: &str, resume: Option<&str>, rig: Option<&str>) -> Result<Started, Refusal> {
        self.start_in_mode(project_name, resume, rig, None)
    }

    /// The same, with the mode the person chose; without one a resume keeps its earlier mode, a new
    /// session takes the node's default.
    pub fn start_in_mode(&self, project_name: &str, resume: Option<&str>, rig: Option<&str>, mode: Option<Mode>) -> Result<Started, Refusal> {
        if resume.is_some_and(|id| !is_session_id(id)) {
            return Err(refuse(400, "That is not a session id."));
        }
        let project = projects::find(&self.data_folder.join("projects.json"), project_name)
            .map_err(|message| refuse(500, message))?
            .ok_or_else(|| refuse(404, "There is no project by that name on this node."))?;
        // A resume keeps the tool it was started with; a new session runs the project's tool, else the default.
        let earlier = match resume {
            Some(id) => self.row(id).map_err(|m| refuse(500, m))?,
            None => None,
        };
        let tool = match (&earlier, project.cli.as_deref()) {
            (Some(row), _) => row.tool,
            (None, None) => self.default_tool,
            (None, Some(name)) => Tool::from_name(name).ok_or_else(|| {
                refuse(409, format!("This project names the tool `{name}`, which the node does not know. Use claude, codex, agy or grok."))
            })?,
        };
        // How the tool picks this conversation up: by the node's id, by its own (Codex), or not at all.
        let resume_with = match (resume, tool) {
            (None, _) => None,
            (Some(id), t) if t.takes_node_id() => Some(id.to_string()),
            (Some(id), Tool::Codex) => {
                let known = earlier.as_ref().and_then(|r| r.tool_id.clone());
                let known = match known {
                    Some(k) => Some(k),
                    None => self.record_of(id).ok().flatten().as_deref().and_then(tool::codex_id_of),
                };
                Some(known.ok_or_else(|| refuse(409, "Codex never wrote a record of this conversation, so it cannot be picked up. Start a new one."))?)
            }
            (Some(id), _) => Some(id.to_string()),
        };
        tool.start_args("", resume_with.as_deref()).map_err(|m| refuse(409, m))?;
        let mode = mode.or(earlier.as_ref().and_then(|r| r.mode)).unwrap_or(self.default_mode);
        tool.mode_args(mode).map_err(|m| refuse(409, m))?;
        if tool.sets_mode(project.arguments.as_deref().unwrap_or_default()) {
            return Err(refuse(409, "This project's arguments set the permission mode themselves. Remove them: the mode is chosen when a conversation starts."));
        }
        // The session is the one the node names, never one a project argument picks.
        if tool.picks_session(project.arguments.as_deref().unwrap_or_default()) {
            return Err(refuse(
                409,
                "This project's arguments already pick a session (--resume, --continue, --session-id or --fork-session), so the node will not start it.",
            ));
        }
        let folder = Path::new(&project.folder);
        if !folder.is_absolute() || !folder.is_dir() {
            return Err(refuse(409, "This project's folder does not exist on this node."));
        }
        let program = self
            .locator
            .find(tool)
            .ok_or_else(|| refuse(503, format!("{} was not found on this node's PATH. Install {} on this computer, then try again.", tool.command(), tool.label())))?;

        let id = resume.map(str::to_string).unwrap_or_else(new_id);
        let existing = {
            let mut registry = self.registry.lock().unwrap();
            forget_old_ended_slots(&mut registry);
            let existing = registry.slots.get(&id).cloned();
            if registry.starting.contains(&id) || existing.as_ref().is_some_and(|s| s.state.lock().unwrap().running) {
                return Err(refuse(409, "That session is running already. Attach to it instead of resuming it again."));
            }
            let busy = registry.slots.values().filter(|s| s.state.lock().unwrap().running).count() + registry.starting.len();
            if busy as i64 >= self.cap {
                return Err(refuse(429, format!("{busy} sessions are running on this node, the most it allows (Node:MaxSessions). End one first.")));
            }
            registry.starting.insert(id.clone());
            existing
        };
        let result = self.start_marked(&id, &project, tool, mode, resume_with.as_deref(), rig, program, existing);
        self.registry.lock().unwrap().starting.remove(&id);
        result
    }

    #[allow(clippy::too_many_arguments)]
    fn start_marked(&self, id: &str, entry: &ProjectEntry, tool: Tool, mode: Mode, resume_with: Option<&str>, rig: Option<&str>, program: PathBuf, existing: Option<Arc<Slot>>) -> Result<Started, Refusal> {
        let project = entry.name.as_str();
        // The previous start's end may still be being written; let it finish so its row is not overwritten under it.
        if let Some(slot) = &existing {
            let state = slot.state.lock().unwrap();
            let _ = slot.changed.wait_timeout_while(state, END_WAIT, |s| !s.end_written).unwrap();
        }

        let mut arguments = tool.mode_args(mode).map_err(|m| refuse(409, m))?;
        arguments.extend(tool.start_args(id, resume_with).map_err(|m| refuse(409, m))?);
        // The wake text: small, and only when the node's memory is not empty. Claude Code is handed it as a
        // file; Codex, on a fresh start, is asked to read it with the memory command; the others wake without.
        let wake_file = wake_file(&self.data_folder, id);
        let named: Vec<String> = entry.wake.as_ref().map(|list| list.iter().filter(|k| !k.trim().is_empty()).cloned().collect()).unwrap_or_else(|| self.wake_files.clone());
        let mut first_prompt = None;
        let composed = self.memory.all().map(|all| {
            // with no list anywhere, every file that came from home wakes: Castle sends only what wakes there
            let wake_files = if named.is_empty() { all.iter().filter(|i| i.kind == "file").map(|i| i.key.clone()).collect() } else { named.clone() };
            wake::compose(&all, project, &wake_files, &wake::machine_name())
        });
        match composed {
            Ok(Some(text)) if tool == Tool::Claude => match write_private(&wake_file, &text) {
                Ok(()) => {
                    arguments.push("--append-system-prompt-file".to_string());
                    arguments.push(wake_file.to_string_lossy().into_owned());
                }
                Err(e) => eprintln!("session {id}: its wake text could not be written ({e}); it starts without"),
            },
            Ok(Some(_)) if tool == Tool::Codex && resume_with.is_none() => first_prompt = Some(tool::READ_MEMORY.to_string()),
            Ok(_) => {}
            Err(e) => eprintln!("session {id}: the memory could not be read ({e}); it starts without a wake text"),
        }
        let plugin = self.data_folder.join("plugin");
        if tool == Tool::Claude && plugin.join(".claude-plugin").join("plugin.json").is_file() {
            arguments.push("--plugin-dir".to_string());
            arguments.push(plugin.to_string_lossy().into_owned());
        }
        arguments.extend(entry.arguments.clone().unwrap_or_default());
        arguments.extend(first_prompt);
        if let Some(bad) = crate::pty::unsafe_for_batch(&program, &arguments) {
            let _ = std::fs::remove_file(&wake_file);
            return Err(refuse(409, format!("{} is a batch file here, and the argument `{bad}` holds a character cmd.exe would read as its own. Remove it from the project.", tool.command())));
        }
        // The memory command sits first on the session's PATH.
        let mut env = Vec::new();
        let bin = self.data_folder.join("bin");
        if bin.is_dir() {
            let mut path = vec![bin];
            path.extend(std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect::<Vec<_>>()).unwrap_or_default());
            if let Ok(joined) = std::env::join_paths(path) {
                env.push(("PATH".to_string(), joined.to_string_lossy().into_owned()));
            }
        }
        let launch = Launch { program, arguments, folder: PathBuf::from(&entry.folder), env, cols: COLUMNS, rows: ROWS };

        let spawned = self.spawner.spawn(&launch).map_err(|e| {
            let _ = std::fs::remove_file(&wake_file);
            eprintln!("session {id}: the terminal could not be started ({e})");
            refuse(500, "The terminal could not be started on this node.")
        })?;

        let now = OffsetDateTime::now_utc();
        let started_at_utc = clock::offset_form(now);
        let slot = existing.unwrap_or_else(|| {
            Arc::new(Slot {
                id: id.to_string(),
                state: Mutex::new(SlotState {
                    generation: 0,
                    running: false,
                    exit_code: None,
                    ended_at: None,
                    end_written: true,
                    killer: None,
                    ring: Ring::new(),
                    screen: vt100::Parser::new(ROWS, COLUMNS, 0),
                    watchers: Vec::new(),
                    next_watcher: 0,
                }),
                control: Mutex::new(None),
                wake_file: wake_file.clone(),
                changed: Condvar::new(),
            })
        });
        *slot.control.lock().unwrap() = Some(spawned.control);
        let generation = {
            let mut state = slot.state.lock().unwrap();
            state.generation += 1;
            state.running = true;
            state.exit_code = None;
            state.ended_at = None;
            state.end_written = false;
            state.killer = Some(spawned.killer);
            state.ring = Ring::new();
            state.screen = vt100::Parser::new(ROWS, COLUMNS, 0);
            state.generation
        };

        // The row first, then the threads: the end can never be written before the start.
        let written = self.db.lock().unwrap().execute(
            "INSERT INTO sessions (id, project, rig, started_utc, started_order, ended_utc, exit_code, tool, tool_id, folder, mode)
             VALUES (?1, ?2, ?3, ?4, ?5, NULL, NULL, ?6, ?7, ?8, ?9)
             ON CONFLICT(id) DO UPDATE SET project = excluded.project, rig = excluded.rig, started_utc = excluded.started_utc,
                 started_order = excluded.started_order, ended_utc = NULL, exit_code = NULL, tool = excluded.tool,
                 tool_id = COALESCE(excluded.tool_id, sessions.tool_id), folder = excluded.folder, mode = excluded.mode",
            params![id, project, rig, started_at_utc, now.unix_timestamp_nanos() as i64, tool.id(), if tool == Tool::Codex { resume_with } else { None }, entry.folder, mode.id()],
        );
        if let Err(e) = written {
            eprintln!("session {id}: its start could not be written ({e})");
        }
        self.registry.lock().unwrap().slots.insert(id.to_string(), slot.clone());

        let (drained, drained_seen) = mpsc::channel::<()>();
        std::thread::spawn({
            let slot = slot.clone();
            let mut reader = spawned.reader;
            move || {
                pump(&slot, generation, &mut *reader);
                let _ = drained.send(());
            }
        });
        std::thread::spawn({
            let slot = slot.clone();
            let db = self.db.clone();
            let wait = spawned.wait;
            move || {
                let code = wait();
                ended(&slot, generation, code, &db, &drained_seen);
            }
        });

        Ok(Started { id: id.to_string(), project: project.to_string(), started_at_utc })
    }

    /// Every row, newest start first.
    pub fn list(&self) -> Result<Vec<SessionView>, String> {
        type Listed = (String, String, String, Option<String>, Option<i64>, Option<String>, Option<String>);
        let rows: Vec<Listed> = {
            let db = self.db.lock().unwrap();
            let mut query = db
                .prepare("SELECT id, project, started_utc, ended_utc, exit_code, tool, mode FROM sessions ORDER BY started_order DESC")
                .map_err(|e| e.to_string())?;
            let found = query.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?))).map_err(|e| e.to_string())?;
            found.collect::<Result<_, _>>().map_err(|e| e.to_string())?
        };
        let running: HashSet<String> = {
            let registry = self.registry.lock().unwrap();
            rows.iter().filter(|r| registry.slots.get(&r.0).is_some_and(|s| s.state.lock().unwrap().running)).map(|r| r.0.clone()).collect()
        };
        Ok(rows
            .into_iter()
            .map(|(id, project, started_at_utc, ended, code, tool, mode)| {
                let running = running.contains(&id);
                let tool = tool.as_deref().and_then(Tool::from_name).unwrap_or(Tool::Claude);
                let asking = if running { self.question(&id) } else { None };
                // Antigravity keeps no record the node knows of: nothing to wait for.
                let record_found = if running && tool != Tool::Agy { Some(self.record_of(&id).ok().flatten().is_some()) } else { None };
                SessionView {
                    cli: tool.id(),
                    mode: mode.as_deref().and_then(Mode::from_name).map(Mode::id),
                    id,
                    project,
                    running,
                    started_at_utc,
                    ended_at_utc: if running { None } else { ended },
                    exit_code: if running { None } else { code },
                    asking,
                    record_found,
                }
            })
            .collect())
    }

    /// True when this node started a session by that id: a slot in memory, or a row.
    pub fn knows(&self, id: &str) -> Result<bool, String> {
        if self.registry.lock().unwrap().slots.contains_key(id) {
            return Ok(true);
        }
        let known: Option<i64> =
            self.db.lock().unwrap().query_row("SELECT 1 FROM sessions WHERE id = ?1", params![id], |r| r.get(0)).optional().map_err(|e| e.to_string())?;
        Ok(known.is_some())
    }

    /// Stops a session's terminal; the row stays. `false` when the node knows no such session. Blocks up to
    /// 30 seconds for the end to be written.
    pub fn stop(&self, id: &str) -> Result<bool, String> {
        let slot = self.registry.lock().unwrap().slots.get(id).cloned();
        let Some(slot) = slot else {
            let known: Option<i64> = self
                .db
                .lock()
                .unwrap()
                .query_row("SELECT 1 FROM sessions WHERE id = ?1", params![id], |r| r.get(0))
                .optional()
                .map_err(|e| e.to_string())?;
            return Ok(known.is_some());
        };
        let mut state = slot.state.lock().unwrap();
        if state.running {
            if let Some(killer) = state.killer.as_mut() {
                killer.kill();
            }
            let (_state, timed_out) = slot.changed.wait_timeout_while(state, END_WAIT, |s| !s.end_written).unwrap();
            if timed_out.timed_out() {
                // The stop was sent; its end is still being written. Not an error for the caller.
                eprintln!("session {id}: stopped, but its end was not written within {} s", END_WAIT.as_secs());
            }
        }
        Ok(true)
    }

    /// Watches a session (4.4 Attach): the kept bytes from `from_offset` (everything kept when that lies outside
    /// what is kept), then the live output with no gap and no repeat, and `Exited` when it has ended. The watcher
    /// stays through an exit and receives a resume's new generation. `None` when no slot is in memory.
    pub fn attach(&self, id: &str, from_offset: i64) -> Option<Attachment> {
        let slot = self.registry.lock().unwrap().slots.get(id).cloned()?;
        let mut state = slot.state.lock().unwrap();
        let end = state.ring.end;
        let start = end - state.ring.bytes.len() as u64;
        let from = if from_offset >= 0 && (start..=end).contains(&(from_offset as u64)) { from_offset as u64 } else { start };
        let bytes: Vec<u8> = state.ring.bytes.iter().skip((from - start) as usize).copied().collect();
        let (tx, items) = unbounded_channel();
        let pending = Arc::new(AtomicUsize::new(bytes.len()));
        let _ = tx.send(StreamItem::Output { generation: state.generation, offset: from, bytes });
        if !state.running {
            let _ = tx.send(StreamItem::Exited { exit_code: state.exit_code });
        }
        state.next_watcher += 1;
        let watcher = state.next_watcher;
        state.watchers.push(Watcher { id: watcher, tx, pending: pending.clone() });
        Some(Attachment { watcher, items, pending })
    }

    pub fn detach(&self, id: &str, watcher: u64) {
        if let Some(slot) = self.registry.lock().unwrap().slots.get(id).cloned() {
            slot.state.lock().unwrap().watchers.retain(|w| w.id != watcher);
        }
    }

    /// Types bytes into the terminal as they are (4.4 Input). Input to an ended session is ignored. May block
    /// while the terminal is full.
    pub fn input(&self, id: &str, bytes: &[u8]) -> Result<(), &'static str> {
        self.with_control(id, "The terminal is busy. Send that again.", |control| if bytes.is_empty() { Ok(()) } else { control.write(bytes) })
    }

    /// Resizes the one terminal all watchers share (4.4 Resize). A resize of an ended session is ignored.
    pub fn resize(&self, id: &str, cols: u16, rows: u16) -> Result<(), &'static str> {
        self.with_control(id, "The terminal could not be resized.", |control| control.resize(cols, rows))?;
        if let Some(slot) = self.registry.lock().unwrap().slots.get(id) {
            slot.state.lock().unwrap().screen.set_size(rows.max(1), cols.max(1));
        }
        Ok(())
    }

    /// The question the CLI is asking in a running session's terminal now, if any.
    pub fn question(&self, id: &str) -> Option<Question> {
        let slot = self.registry.lock().unwrap().slots.get(id).cloned()?;
        let state = slot.state.lock().unwrap();
        if !state.running {
            return None;
        }
        question::read(&state.screen.screen().contents())
    }

    /// The person's pick for the question on the screen: the marker moved to `number`, then Enter. Refused when
    /// no question is waiting or it has no such choice, so a stale page cannot type into the conversation.
    pub fn answer(&self, id: &str, number: u32) -> Result<(), Refusal> {
        if !self.registry.lock().unwrap().slots.contains_key(id) {
            return Err(refuse(404, NO_SUCH_SESSION));
        }
        let asked = self.question(id).ok_or_else(|| refuse(409, "No question is waiting in that conversation now."))?;
        let keys = question::answer_keys(&asked, number).ok_or_else(|| refuse(409, "That question has no such choice."))?;
        for (i, key) in keys.iter().enumerate() {
            if i > 0 {
                std::thread::sleep(KEY_GAP);
            }
            self.input(id, key).map_err(|message| refuse(503, message))?;
        }
        Ok(())
    }

    fn with_control(&self, id: &str, failed: &'static str, act: impl FnOnce(&mut dyn Control) -> std::io::Result<()>) -> Result<(), &'static str> {
        let slot = self.registry.lock().unwrap().slots.get(id).cloned().ok_or(NO_SUCH_SESSION)?;
        let mut control = slot.control.lock().unwrap();
        let Some(control) = control.as_mut() else { return Ok(()) };
        match act(control.as_mut()) {
            Ok(()) => Ok(()),
            Err(_) if !slot.state.lock().unwrap().running => Ok(()),
            Err(_) => Err(failed),
        }
    }

    /// The kept bytes of a session's current generation. `None` when no slot is in memory.
    pub fn snapshot(&self, id: &str) -> Option<Snapshot> {
        let slot = self.registry.lock().unwrap().slots.get(id).cloned()?;
        let state = slot.state.lock().unwrap();
        let bytes: Vec<u8> = state.ring.bytes.iter().copied().collect();
        Some(Snapshot { generation: state.generation, offset: state.ring.end - bytes.len() as u64, bytes, running: state.running })
    }
}

/// Terminal to ring and to every watcher, until the terminal closes.
fn pump(slot: &Slot, generation: u64, reader: &mut dyn Read) {
    let mut buffer = [0u8; 8192];
    let mut cursor = CursorAnswer::new();
    loop {
        let n = match reader.read(&mut buffer) {
            Ok(0) | Err(_) => return,
            Ok(n) => n,
        };
        let chunk = &buffer[..n];
        {
            let mut state = slot.state.lock().unwrap();
            if state.generation != generation {
                return;
            }
            let offset = state.ring.end;
            state.ring.push(chunk);
            state.screen.process(chunk);
            state.watchers.retain(|w| {
                if w.pending.fetch_add(n, Ordering::SeqCst) + n > MAX_PENDING {
                    let _ = w.tx.send(StreamItem::Lagged);
                    return false;
                }
                w.tx.send(StreamItem::Output { generation, offset, bytes: chunk.to_vec() }).is_ok()
            });
        }
        if cursor.asked(chunk) {
            if let Some(control) = slot.control.lock().unwrap().as_mut() {
                let _ = control.write(CURSOR_ANSWER);
            }
        }
    }
}

/// The program ended: close the terminal, let the last output land, then tell the watchers and write the end.
fn ended(slot: &Slot, generation: u64, code: Option<i64>, db: &Mutex<Connection>, drained: &mpsc::Receiver<()>) {
    {
        let mut state = slot.state.lock().unwrap();
        if state.generation != generation {
            return;
        }
        state.killer = None;
    }
    let control = slot.control.lock().unwrap().take();
    drop(control); // on Windows the reader only ends once the terminal is closed
    let _ = drained.recv_timeout(DRAIN_WAIT);

    {
        let mut state = slot.state.lock().unwrap();
        if state.generation != generation {
            return;
        }
        state.running = false;
        state.exit_code = code;
        state.ended_at = Some(Instant::now());
        state.watchers.retain(|w| w.tx.send(StreamItem::Exited { exit_code: code }).is_ok());
    }
    let written = db.lock().unwrap().execute("UPDATE sessions SET ended_utc = ?1, exit_code = ?2 WHERE id = ?3", params![clock::now(), code, slot.id]);
    if let Err(e) = written {
        // The next start of the node marks a row left open as ended.
        eprintln!("session {}: its end could not be written ({e})", slot.id);
    }
    // Before the end counts as written: a resume waits for that, then writes its own wake file.
    let _ = std::fs::remove_file(&slot.wake_file);
    let mut state = slot.state.lock().unwrap();
    if state.generation == generation {
        state.end_written = true;
    }
    drop(state);
    slot.changed.notify_all();
}

/// `<data>/wake/<session id>.md`.
fn wake_file(data_folder: &Path, id: &str) -> PathBuf {
    data_folder.join("wake").join(format!("{id}.md"))
}

/// The wake text holds memory: on Linux only the node's own user may read it.
fn write_private(file: &Path, text: &str) -> std::io::Result<()> {
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    std::io::Write::write_all(&mut options.open(file)?, text.as_bytes())
}

/// At start: a wake file left by an earlier run is removed. Exactly `<data>/wake/<session id>.md`, nothing else.
fn sweep_wake_files(folder: &Path) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.strip_suffix(".md").is_some_and(is_session_id) && entry.file_type().is_ok_and(|t| t.is_file()) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// Drops slots whose session ended more than 6 hours ago and whose end is written.
fn forget_old_ended_slots(registry: &mut Registry) {
    let starting = &registry.starting;
    registry.slots.retain(|id, slot| {
        let state = slot.state.lock().unwrap();
        let old = !state.running && state.end_written && state.ended_at.is_some_and(|at| at.elapsed() > KEEP_ENDED_SLOTS_FOR);
        starting.contains(id) || !old
    });
}

/// `^[0-9a-f-]{36}$`: upper case is refused.
pub fn is_session_id(id: &str) -> bool {
    id.len() == 36 && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b) || b == b'-')
}

/// True when a project's own arguments pick a session, also in the `flag=value` form.
/// Claude Code's flags that pick a conversation (kept for callers; each tool has its own in tool.rs).
pub fn picks_session(arguments: &[String]) -> bool {
    Tool::Claude.picks_session(arguments)
}

/// A new session id: a random GUID, lower case with dashes.
fn new_id() -> String {
    let mut b = [0u8; 16];
    getrandom::getrandom(&mut b).expect("the system's random source");
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let hex: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!("{}-{}-{}-{}-{}", &hex[0..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..32])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_id_is_36_lower_hex_and_dashes() {
        assert!(is_session_id("3f2b8c1e-0a4d-4e6f-9b7a-2c5d8e1f0a3b"));
        assert!(is_session_id(&new_id()));
        assert!(!is_session_id("3F2B8C1E-0A4D-4E6F-9B7A-2C5D8E1F0A3B"));
        assert!(!is_session_id("3f2b8c1e-0a4d-4e6f-9b7a-2c5d8e1f0a3"));
        assert!(!is_session_id("3f2b8c1e-0a4d-4e6f-9b7a-2c5d8e1f0a3g"));
    }

    #[test]
    fn project_arguments_that_pick_a_session_are_seen() {
        let args = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for picks in [&["--resume"][..], &["-r"], &["--continue"], &["-c"], &["--session-id", "x"], &["--fork-session"], &["--model", "x", "--resume=abc"]] {
            assert!(picks_session(&args(picks)), "{picks:?}");
        }
        for free in [&["--model", "opus"][..], &["--resumed"], &["-rc"], &[]] {
            assert!(!picks_session(&args(free)), "{free:?}");
        }
    }

    #[test]
    fn the_ring_keeps_only_the_last_bytes_and_counts_all_of_them() {
        let mut ring = Ring::new();
        ring.push(&vec![1u8; KEPT_BYTES]);
        ring.push(&[2u8; 10]);
        assert_eq!(ring.bytes.len(), KEPT_BYTES);
        assert_eq!(ring.end, KEPT_BYTES as u64 + 10);
        assert_eq!(ring.bytes.back(), Some(&2));
        assert_eq!(ring.bytes.front(), Some(&1));
    }
}
