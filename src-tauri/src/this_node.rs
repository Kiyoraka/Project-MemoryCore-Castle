//! "This computer is a node" (COMMAND): Castle runs a node on its own computer while Castle is open, so the
//! member's other Castles (and this one) can open conversations here. Windows only for now.
//!
//! Castle starts the node itself and nothing is written to start it at sign-in (antivirus takes a hidden program
//! started at sign-in for malware): the node runs while Castle runs, and a job object ends it with Castle, even
//! when Castle is ended by force. Castle pairs with it by a code, like any Castle, so "the first Castle to pair
//! is the node's main Castle" holds here too, and a code for another Castle can be shown at any time.

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

use crate::node_release::{self, Target};
use crate::settings::SettingsStore;

/// The node Castle runs, while it runs.
static RUNNING: Mutex<Option<Running>> = Mutex::new(None);
/// One start or stop at a time.
static BUSY: Mutex<()> = Mutex::new(());

struct Running {
    child: std::process::Child,
    #[cfg(windows)]
    _tree: Tree,
    url: String,
}

/// The node's data folder: the one castle-node uses by itself on Windows.
pub fn data_folder() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("CastleNode"))
}

/// What `castle-node prepare` printed: the port it chose and the program it put in the data folder. Pure.
pub fn read_prepared(printed: &str) -> Option<(u16, PathBuf)> {
    let line = |key: &str| printed.lines().find_map(|l| l.trim().strip_prefix(key).map(|v| v.trim().to_string()));
    let port = line("PORT=")?.parse().ok()?;
    let program = PathBuf::from(line("PROGRAM=")?);
    Some((port, program))
}

/// The code `castle-node pair` printed (`Pairing code: ABCD-EFGH`). Pure.
pub fn read_code(printed: &str) -> Option<String> {
    printed.lines().find_map(|l| l.trim().strip_prefix("Pairing code:").map(|c| c.trim().to_string())).filter(|c| c.len() == 9)
}

/// The addresses another Castle can reach, from `castle-node pair`'s `This node:` lines (loopback left out). Pure.
pub fn read_addresses(printed: &str) -> Vec<String> {
    printed
        .lines()
        .filter_map(|l| l.trim().strip_prefix("This node:").map(|u| u.trim().to_string()))
        .filter(|u| !u.contains("://127.0.0.1") && !u.contains("://localhost"))
        .collect()
}

/// The node's name in this Castle's list: the computer's own, else "This computer". Pure.
pub fn card_name(computer: &str) -> String {
    let computer = computer.trim();
    if computer.is_empty() { "This computer".into() } else { computer.chars().take(40).collect() }
}

/// What the room shows about it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThisNode {
    /// this kind of computer can be a node from Castle (Windows)
    pub supported: bool,
    /// the member's switch
    pub on: bool,
    /// Castle's node process is alive
    pub running: bool,
    /// its loopback address, when it runs
    pub url: Option<String>,
    /// the program: released, a developer's build, here already
    pub program: node_release::TargetState,
}

fn view(app: &AppHandle) -> ThisNode {
    let running = RUNNING.lock().unwrap_or_else(|e| e.into_inner()).as_mut().and_then(|r| alive(r).then(|| r.url.clone()));
    ThisNode {
        supported: cfg!(windows),
        on: app.state::<SettingsStore>().get().this_node,
        running: running.is_some(),
        url: running,
        program: node_release::state(Target::Windows),
    }
}

fn alive(r: &mut Running) -> bool {
    matches!(r.child.try_wait(), Ok(None))
}

/// Runs the program with these words and no window, and gives what it printed (or its own words for why not).
fn run(program: &Path, args: &[&str]) -> Result<String, String> {
    let mut command = std::process::Command::new(program);
    command.args(args).stdin(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let out = command.output().map_err(|e| format!("The Castle node could not be run: {e}"))?;
    let printed = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() {
        Ok(printed)
    } else {
        let said = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if said.is_empty() { "The Castle node stopped with an error.".into() } else { said })
    }
}

/// Starts the node (the switch on, or Castle starting with it on): puts the program in the data folder, runs
/// it as Castle's own child, waits for it to answer, and pairs with it when this Castle has no key for it yet.
pub fn start(app: &AppHandle) -> Result<ThisNode, String> {
    if !cfg!(windows) {
        return Err("For now only a Windows computer can be a node from Castle. Set up a Linux computer with COMMAND > Add a node.".into());
    }
    let _one = BUSY.lock().unwrap_or_else(|e| e.into_inner());
    if RUNNING.lock().unwrap_or_else(|e| e.into_inner()).as_mut().is_some_and(alive) {
        return Ok(view(app));
    }
    let data = data_folder().ok_or("Castle could not find your local app folder.")?;
    let data_arg = data.display().to_string();
    let source = node_release::get(app, Target::Windows)?;
    let (port, program) = read_prepared(&run(&source, &["--data", &data_arg, "prepare"])?).ok_or("The Castle node did not say which port it took.")?;
    let url = format!("http://127.0.0.1:{port}");

    let mut child = spawn(&program, &data)?;
    #[cfg(windows)]
    let tree = match Tree::attach(&child) {
        Ok(tree) => tree,
        Err(problem) => {
            // not tied to Castle, so it must not outlive this call
            let _ = child.kill();
            let _ = child.wait();
            return Err(problem);
        }
    };
    *RUNNING.lock().unwrap_or_else(|e| e.into_inner()) = Some(Running {
        child,
        #[cfg(windows)]
        _tree: tree,
        url: url.clone(),
    });
    if let Err(problem) = wait_until_answering(&url, Duration::from_secs(15)) {
        stop_now();
        return Err(problem);
    }
    keep_paired(&program, &data_arg, &url)?;
    Ok(view(app))
}

fn spawn(program: &Path, data: &Path) -> Result<std::process::Child, String> {
    let mut command = std::process::Command::new(program);
    command
        .arg("--data")
        .arg(data)
        .arg("serve")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    command.spawn().map_err(|e| format!("The Castle node could not be started: {e}"))
}

/// Any answer at all (a 401 without a key is one) means the node listens.
fn wait_until_answering(url: &str, within: Duration) -> Result<(), String> {
    let client = reqwest::blocking::Client::builder().timeout(Duration::from_secs(2)).build().map_err(|_| "Castle could not make a connection.".to_string())?;
    let until = Instant::now() + within;
    while Instant::now() < until {
        if RUNNING.lock().unwrap_or_else(|e| e.into_inner()).as_mut().is_some_and(|r| !alive(r)) {
            return Err("The Castle node ended as soon as it started.".into());
        }
        if client.get(format!("{url}/status")).send().is_ok() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    Err(format!("The Castle node did not answer at {url}."))
}

/// This Castle keeps a working key for the node: an old card whose key the node no longer takes (its data was
/// cleared) is replaced by a new pairing.
fn keep_paired(program: &Path, data_arg: &str, url: &str) -> Result<(), String> {
    if let Some(card) = crate::nodes::list().into_iter().find(|n| n.url == url) {
        // only a refused key (the node's data was cleared) or no kept key means pair again; anything else is
        // said, not repaired, so a slow answer never costs the member the node's main-Castle key
        let refused = crate::nodes::refusal_words(401, url);
        match crate::nodes::key_of(&card).and_then(|_| crate::nodes::ask(&card, "/status")) {
            Ok(_) => return Ok(()),
            Err(e) if e == refused || crate::nodes::key_of(&card).is_err() => crate::nodes::remove(&card.id)?,
            Err(e) => return Err(e),
        }
    }
    let code = read_code(&run(program, &["--data", data_arg, "pair"])?).ok_or("The Castle node gave no pairing code.")?;
    let computer = std::env::var("COMPUTERNAME").unwrap_or_default();
    let name = card_name(&computer);
    match crate::nodes::pair(&name, url, &code) {
        Ok(_) => Ok(()),
        // a card of another node already has this computer's name
        Err(e) if e.starts_with("There is already a node called") => {
            let code = read_code(&run(program, &["--data", data_arg, "pair"])?).ok_or("The Castle node gave no pairing code.")?;
            crate::nodes::pair(&format!("{} (this computer)", name.chars().take(24).collect::<String>()), url, &code).map(|_| ())
        }
        Err(e) => Err(e),
    }
}

/// Stops the node Castle runs (the switch off, or Castle leaving). Its card stays in the list.
pub fn stop_now() {
    if let Some(mut r) = RUNNING.lock().unwrap_or_else(|e| e.into_inner()).take() {
        let _ = r.child.kill();
        let _ = r.child.wait();
    }
}

/// A pairing code for another Castle, with the addresses it can reach this node at.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Code {
    pub code: String,
    pub addresses: Vec<String>,
}

fn code_for_another() -> Result<Code, String> {
    if !RUNNING.lock().unwrap_or_else(|e| e.into_inner()).as_mut().is_some_and(alive) {
        return Err("Turn on This computer is a node first.".into());
    }
    let data = data_folder().ok_or("Castle could not find your local app folder.")?;
    let program = data.join("app").join("castle-node.exe");
    let printed = run(&program, &["--data", &data.display().to_string(), "pair"])?;
    let code = read_code(&printed).ok_or("The Castle node gave no pairing code.")?;
    Ok(Code { code, addresses: read_addresses(&printed) })
}

/// Castle starting: the node comes up again when the switch was on.
pub fn start_with_castle(app: &AppHandle) {
    if !cfg!(windows) || !app.state::<SettingsStore>().get().this_node {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        if let Err(problem) = start(&app) {
            eprintln!("MemoryCore Castle: this computer's node did not start: {problem}");
        }
    });
}

#[tauri::command]
pub async fn command_this_node(app: AppHandle) -> ThisNode {
    view(&app)
}

/// The switch. On: start (and pair); off: stop. Saved either way, so Castle's next start follows it.
#[tauri::command]
pub async fn command_this_node_set(app: AppHandle, on: bool) -> Result<ThisNode, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<SettingsStore>();
        let mut next = store.get();
        next.this_node = on;
        crate::settings::save(&store.path, &next).map_err(|_| "The switch could not be saved.".to_string())?;
        *store.current.lock().unwrap() = next;
        if on {
            start(&app)
        } else {
            let _one = BUSY.lock().unwrap_or_else(|e| e.into_inner());
            stop_now();
            Ok(view(&app))
        }
    })
    .await
    .map_err(|_| "The work stopped unexpectedly.".to_string())?
}

#[tauri::command]
pub async fn command_this_node_code() -> Result<Code, String> {
    tauri::async_runtime::spawn_blocking(code_for_another).await.map_err(|_| "The work stopped unexpectedly.".to_string())?
}

/// The node in a job that ends it when Castle ends, even by force.
#[cfg(windows)]
pub(crate) struct Tree(windows_sys::Win32::Foundation::HANDLE);
#[cfg(windows)]
unsafe impl Send for Tree {}
#[cfg(windows)]
impl Tree {
    pub(crate) fn attach(child: &std::process::Child) -> Result<Self, String> {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::{Foundation::CloseHandle, System::JobObjects::*};
        unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if job.is_null() {
                return Err("Castle could not tie the node to itself.".into());
            }
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            if SetInformationJobObject(job, JobObjectExtendedLimitInformation, &info as *const _ as *const _, std::mem::size_of_val(&info) as u32) == 0
                || AssignProcessToJobObject(job, child.as_raw_handle() as _) == 0
            {
                CloseHandle(job);
                return Err("Castle could not tie the node to itself.".into());
            }
            Ok(Self(job))
        }
    }
}
#[cfg(windows)]
impl Drop for Tree {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn castle_reads_the_port_and_program_prepare_printed() {
        let printed = "PORT=5188\nURLS=http://127.0.0.1:5188;http://100.64.1.2:5188\nPROGRAM=C:\\Users\\m\\AppData\\Local\\CastleNode\\app\\castle-node.exe\n";
        assert_eq!(read_prepared(printed), Some((5188, PathBuf::from(r"C:\Users\m\AppData\Local\CastleNode\app\castle-node.exe"))));
        assert_eq!(read_prepared("PORT=abc\nPROGRAM=x"), None);
        assert_eq!(read_prepared("nothing useful"), None);
    }

    #[test]
    fn castle_reads_the_code_and_the_addresses_another_castle_can_reach() {
        let printed = "Pairing code: K7MP-2XQR\nType it into Castle ...\nThis node: http://127.0.0.1:5188\nThis node: http://100.64.1.2:5188\n";
        assert_eq!(read_code(printed).as_deref(), Some("K7MP-2XQR"));
        assert_eq!(read_addresses(printed), vec!["http://100.64.1.2:5188"], "loopback is no use to another computer");
        assert_eq!(read_code("Pairing code: short"), None);
    }

    #[test]
    fn the_card_is_named_after_the_computer() {
        assert_eq!(card_name("DESKTOP-1A2B3C"), "DESKTOP-1A2B3C");
        assert_eq!(card_name("  "), "This computer");
        assert_eq!(card_name(&"x".repeat(60)).len(), 40);
    }
}
