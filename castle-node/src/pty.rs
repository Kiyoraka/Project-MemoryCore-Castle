//! The terminal a session runs in, and where the CLI is found. Both sit behind traits so the session
//! rules can be tested without starting a real program.

use std::io::{self, Read, Write};
use std::path::PathBuf;

use portable_pty::{native_pty_system, CommandBuilder, MasterPty, PtySize};

/// What to start, where, and how large the terminal is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launch {
    pub program: PathBuf,
    pub arguments: Vec<String>,
    pub folder: PathBuf,
    /// Variables set on top of this process's own environment.
    pub env: Vec<(String, String)>,
    pub cols: u16,
    pub rows: u16,
}

/// Typing into the terminal and changing its size. Dropping it closes the terminal.
pub trait Control: Send {
    fn write(&mut self, bytes: &[u8]) -> io::Result<()>;
    fn resize(&mut self, cols: u16, rows: u16) -> io::Result<()>;
}

pub trait Killer: Send {
    fn kill(&mut self);
}

/// A started terminal, in the four parts the session code uses from different threads.
pub struct Spawned {
    /// Everything the terminal writes, as raw bytes.
    pub reader: Box<dyn Read + Send>,
    pub control: Box<dyn Control>,
    pub killer: Box<dyn Killer>,
    /// Blocks until the program ends; the exit code when it is known.
    pub wait: Box<dyn FnOnce() -> Option<i64> + Send>,
}

pub trait Spawner: Send + Sync {
    fn spawn(&self, launch: &Launch) -> Result<Spawned, String>;
}

/// Finds a tool's program. `None` when it is not installed.
pub trait Locator: Send + Sync {
    fn find(&self, tool: crate::tool::Tool) -> Option<PathBuf>;
}

/// The tool on PATH, by the names `Tool::file_names` gives (an `.exe` before an npm `.cmd` on Windows).
pub struct PathLocator;

impl Locator for PathLocator {
    fn find(&self, tool: crate::tool::Tool) -> Option<PathBuf> {
        let path = std::env::var_os("PATH")?;
        let folders: Vec<PathBuf> = std::env::split_paths(&path).filter(|d| !d.as_os_str().is_empty()).collect();
        tool.file_names().iter().find_map(|name| folders.iter().map(|d| d.join(name)).find(|p| p.is_file()))
    }
}

/// A batch file (npm's `.cmd`) runs through cmd.exe, which reads `% ^ & | < > ! "` and line breaks as its own.
/// The node refuses such an argument rather than escape it.
pub fn unsafe_for_batch(program: &std::path::Path, arguments: &[String]) -> Option<String> {
    let batch = program.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("cmd") || e.eq_ignore_ascii_case("bat"));
    if !batch {
        return None;
    }
    arguments.iter().find(|a| a.chars().any(|c| "%^&|<>!\"\r\n".contains(c))).cloned()
}

/// A real terminal: ConPTY on Windows, a pty on Linux.
pub struct RealPty;

struct RealControl {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
}

impl Control for RealControl {
    fn write(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.writer.write_all(bytes)?;
        self.writer.flush()
    }

    fn resize(&mut self, cols: u16, rows: u16) -> io::Result<()> {
        self.master.resize(PtySize { rows, cols, pixel_width: 0, pixel_height: 0 }).map_err(io::Error::other)
    }
}

struct RealKiller(Box<dyn portable_pty::ChildKiller + Send + Sync>);

impl Killer for RealKiller {
    fn kill(&mut self) {
        let _ = self.0.kill();
    }
}

impl Spawner for RealPty {
    fn spawn(&self, launch: &Launch) -> Result<Spawned, String> {
        let size = PtySize { rows: launch.rows, cols: launch.cols, pixel_width: 0, pixel_height: 0 };
        let pair = native_pty_system().openpty(size).map_err(|e| e.to_string())?;
        // The program gets this process's own environment.
        let mut command = CommandBuilder::new(&launch.program);
        command.args(&launch.arguments);
        command.cwd(&launch.folder);
        for (name, value) in &launch.env {
            command.env(name, value);
        }
        if !cfg!(windows) && std::env::var_os("TERM").is_none() {
            command.env("TERM", "xterm-256color"); // a service has no TERM of its own
        }
        let mut child = pair.slave.spawn_command(command).map_err(|e| e.to_string())?;
        drop(pair.slave);
        let killer = RealKiller(child.clone_killer());
        let reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
        let writer = pair.master.take_writer().map_err(|e| e.to_string())?;
        Ok(Spawned {
            reader,
            control: Box::new(RealControl { master: pair.master, writer }),
            killer: Box::new(killer),
            wait: Box::new(move || child.wait().ok().map(|status| i64::from(status.exit_code()))),
        })
    }
}

/// Windows only: at start its terminal asks where the cursor is (`ESC [ 6 n`) and holds the program until it
/// is told. With no one attached yet, the node answers once itself. Linux asks nothing.
pub struct CursorAnswer {
    done: bool,
    seen: Vec<u8>,
}

pub const CURSOR_QUESTION: &[u8] = b"\x1b[6n";
pub const CURSOR_ANSWER: &[u8] = b"\x1b[1;1R";

impl CursorAnswer {
    pub fn new() -> CursorAnswer {
        CursorAnswer { done: !cfg!(windows), seen: Vec::new() }
    }

    /// Give it each piece of output. True, once, when the answer should be written now.
    pub fn asked(&mut self, output: &[u8]) -> bool {
        if self.done {
            return false;
        }
        self.seen.extend_from_slice(output);
        if self.seen.windows(CURSOR_QUESTION.len()).any(|w| w == CURSOR_QUESTION) {
            self.done = true;
            self.seen = Vec::new();
            return true;
        }
        if self.seen.len() > 4096 {
            // The question comes first or not at all.
            self.done = true;
            self.seen = Vec::new();
        }
        false
    }
}

impl Default for CursorAnswer {
    fn default() -> Self {
        Self::new()
    }
}
