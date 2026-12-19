//! The node, in Rust. It follows `docs/command-node.md`, section by section.
//!
//! Built so far (plan step 1): the host check and the key (contract 1), the rig commands (1.4),
//! `GET /status` (2) and `GET /projects` (3). Plan step 2: the sessions of contract 3 (start, list, stop,
//! resume, the cap). Plan step 3: the session stream (`stream`), over a plain WebSocket.
//! Plan step 4: the memory of contract 5 (`memory`), the small wake text (`wake`) and the memory command.
//! Plan step 5: a session's transcript as raw bytes from an offset (`transcript`).
//! Plan step 6: the node's own page (`page`, files under `page/`): a chat drawn from the transcript, the terminal
//! (the Log) beside it. The page can wear a Castle theme folder (`theme`, node.json `themeFolder`).

pub mod auth;
pub mod autostart;
pub mod clock;
pub mod config;
pub mod hardware;
pub mod http;
pub mod install;
pub mod look;
pub mod vitals;
pub mod memory;
pub mod memory_cli;
pub mod page;
pub mod projects;
pub mod pty;
pub mod question;
pub mod rigs;
pub mod serve;
pub mod sessions;
pub mod stream;
pub mod theme;
pub mod tool;
pub mod transcript;
pub mod wake;
pub mod why;

use std::sync::Arc;

use config::NodeOptions;
use memory::Memory;
use pty::{Locator, PathLocator, RealPty, Spawner};
use rigs::Rigs;
use sessions::Sessions;

/// What every request handler can reach.
pub struct App {
    pub options: NodeOptions,
    pub rigs: Rigs,
    pub sessions: Sessions,
    pub memory: Arc<Memory>,
    /// Where the CLI keeps its records; `None` when no home folder is known.
    pub claude_folder: Option<std::path::PathBuf>,
    /// When this process started, in the contract's offset form.
    pub started_at_utc: String,
    /// How the machine is doing, read when asked.
    pub vitals: vitals::Vitals,
}

impl App {
    /// Opens (or makes) the node's database in the data folder, with a real terminal and `claude` from PATH.
    pub fn open(options: NodeOptions) -> Result<Arc<App>, String> {
        Self::open_with(options, Arc::new(RealPty), Arc::new(PathLocator))
    }

    /// The same, with the terminal and the CLI's place given (tests give fakes).
    pub fn open_with(options: NodeOptions, spawner: Arc<dyn Spawner>, locator: Arc<dyn Locator>) -> Result<Arc<App>, String> {
        std::fs::create_dir_all(&options.data_folder)
            .map_err(|e| format!("The data folder {} could not be made: {e}", options.data_folder.display()))?;
        let rigs = Rigs::open(&options.database_path())?;
        let memory = Arc::new(Memory::open(&options.database_path())?);
        let default_tool = match options.default_cli.as_deref().filter(|c| !c.trim().is_empty()) {
            None => tool::Tool::Claude,
            Some(name) => tool::Tool::from_name(name)
                .ok_or_else(|| format!("defaultCli in node.json is `{name}`, which the node does not know. Use claude, codex, agy or grok."))?,
        };
        let default_mode = match options.permission_mode.as_deref().filter(|c| !c.trim().is_empty()) {
            None => tool::Mode::Auto,
            Some(name) => tool::Mode::from_name(name)
                .ok_or_else(|| format!("permissionMode in node.json is `{name}`, which the node does not know. Use manual, auto or bypass."))?,
        };
        let sessions = Sessions::open(
            &options.database_path(),
            &options.data_folder,
            options.session_cap(),
            memory.clone(),
            options.wake_files.clone(),
            default_tool,
            default_mode,
            spawner,
            locator,
        )?;
        let vitals = vitals::Vitals::new(&options.data_folder);
        Ok(Arc::new(App { options, rigs, sessions, memory, claude_folder: transcript::claude_folder(), started_at_utc: clock::now(), vitals }))
    }
}
