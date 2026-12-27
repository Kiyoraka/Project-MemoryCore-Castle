//! `castle-node install` / `prepare` / `uninstall` on Windows: the node puts itself on the member's own computer,
//! with no SSH, no admin rights and no installer window. A double-click on castle-node.exe does the same as
//! `install`.
//!
//! ```text
//!  %LOCALAPPDATA%\CastleNode\            the data folder (node.json, node.db, projects.json), as always
//!    app\castle-node.exe                  the program, copied here
//!    node.pid                             the running node's process id (written by `serve`)
//! ```
//!
//! The node runs as the member's own user, so the CLIs it starts are the ones the member signed in to. Nothing is
//! written to start it at sign-in (antivirus takes a hidden program started at sign-in for malware): `install`
//! starts it now, and it runs until the member signs out; Castle's "This computer is a node" uses `prepare`
//! (everything but the start) and runs the node itself while Castle is open. Installing again keeps node.json,
//! the rigs and the projects; it only replaces the program. Uninstall stops it and takes the program away (and a
//! sign-in entry an older version wrote); the data folder stays, and the command says where it is.

use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener};
#[cfg(windows)]
use std::net::TcpStream;
use std::path::{Path, PathBuf};
#[cfg(windows)]
use std::time::{Duration, Instant};

#[cfg(windows)]
use crate::config::NodeOptions;

/// The first port tried; the next free one after it is taken.
pub const FIRST_PORT: u16 = 5187;
const LAST_PORT: u16 = 5287;
#[cfg(windows)]
const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

/// The settings a fresh install writes: loopback, and the Tailscale address when the computer has one. Pure.
pub fn urls_for(port: u16, tailscale: Option<Ipv4Addr>) -> String {
    match tailscale {
        Some(ip) => format!("http://127.0.0.1:{port};http://{ip}:{port}"),
        None => format!("http://127.0.0.1:{port}"),
    }
}

/// The first port from `FIRST_PORT` that `free` says is free on every address. Pure but for `free`.
pub fn next_free_port(free: impl Fn(u16) -> bool) -> Option<u16> {
    (FIRST_PORT..=LAST_PORT).find(|p| free(*p))
}

/// True when this computer may listen on `port` at each of `addresses` just now.
pub fn port_is_free(port: u16, addresses: &[IpAddr]) -> bool {
    addresses.iter().all(|ip| TcpListener::bind(SocketAddr::new(*ip, port)).is_ok())
}

/// A Tailscale address (100.64.0.0/10) out of what `tailscale ip -4` printed. Pure.
pub fn tailscale_from(printed: &str) -> Option<Ipv4Addr> {
    printed.lines().filter_map(|l| l.trim().parse::<Ipv4Addr>().ok()).find(|ip| {
        let [a, b, ..] = ip.octets();
        a == 100 && (64..128).contains(&b)
    })
}

/// The name of the sign-in entry an older version wrote: `CastleNode` for the usual data folder, another name
/// for any other folder. Uninstall takes such an entry away. Pure.
pub fn run_name(data: &Path, usual: &Path) -> String {
    if same_path(data, usual) {
        return "CastleNode".to_string();
    }
    let lower = data.to_string_lossy().to_lowercase();
    let digest = crate::rigs::hash_of(&lower);
    format!("CastleNode-{}", &digest[..8])
}

fn same_path(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().trim_end_matches(['\\', '/']).eq_ignore_ascii_case(b.to_string_lossy().trim_end_matches(['\\', '/']))
}

/// Where the program lives inside the data folder.
pub fn program_in(data: &Path) -> PathBuf {
    data.join("app").join(if cfg!(windows) { "castle-node.exe" } else { "castle-node" })
}

pub fn pid_file(data: &Path) -> PathBuf {
    data.join("node.pid")
}

/// What an install did, for the words shown to the member.
pub struct Installed {
    pub urls: String,
    pub port: u16,
    pub kept_settings: bool,
}

#[cfg(not(windows))]
pub fn install(_data: &Path, _usual: &Path, _start: bool) -> Result<Installed, String> {
    Err("`install` is for Windows. On Linux, Castle sets the node up over SSH (COMMAND > Add a node), or use deploy/castle-node.service.".into())
}

#[cfg(not(windows))]
pub fn start_agent(_data: &Path, _usual: &Path) -> Result<Installed, String> {
    Err("`start` is for Windows. On Linux the node is a systemd service: systemctl start castle-node.".into())
}

#[cfg(not(windows))]
pub fn stop(_data: &Path) -> Result<bool, String> {
    Err("`stop` is for Windows. On Linux the node is a systemd service: systemctl stop castle-node.".into())
}

#[cfg(not(windows))]
pub fn uninstall(_data: &Path, _usual: &Path) -> Result<(), String> {
    Err("`uninstall` is for Windows. On Linux: systemctl disable --now castle-node.".into())
}

/// Puts the node in the data folder; `start`: and starts it now (a double-click), or leaves the start to Castle
/// (`prepare`).
#[cfg(windows)]
pub fn install(data: &Path, usual: &Path, start: bool) -> Result<Installed, String> {
    std::fs::create_dir_all(data.join("app")).map_err(|e| format!("The folder {} could not be made: {e}", data.display()))?;

    // 1. A node running from this folder is stopped first, so its program can be replaced.
    stop_running(data)?;

    // 2. The program, copied in (unless this is that copy already).
    let me = std::env::current_exe().map_err(|e| format!("This program could not find itself: {e}"))?;
    let program = program_in(data);
    if !same_path(&me, &program) {
        copy_with_retry(&me, &program)?;
    }

    // 3. Settings: kept when there are some; otherwise loopback + Tailscale on the next free port.
    let (urls, port, kept_settings) = ensure_settings(data)?;
    let options_urls = urls;
    // 4. Started now, and given ten seconds to answer (not for Castle, which starts it itself).
    if start {
        start_detached(&program, data, usual)?;
        wait_until_listening(port, Duration::from_secs(10))?;
    }
    Ok(Installed { urls: options_urls, port, kept_settings })
}

/// The node's settings: kept when there are some; otherwise loopback + Tailscale on the next free port.
/// -> its addresses, its port, and whether they were kept.
#[cfg(windows)]
pub fn ensure_settings(data: &Path) -> Result<(String, u16, bool), String> {
    std::fs::create_dir_all(data).map_err(|e| format!("The folder {} could not be made: {e}", data.display()))?;
    let settings = data.join("node.json");
    let kept_settings = settings.exists();
    if !kept_settings {
        let tailscale = tailscale_address();
        let mut addresses: Vec<IpAddr> = vec![IpAddr::V4(Ipv4Addr::LOCALHOST)];
        if let Some(ip) = tailscale {
            addresses.push(IpAddr::V4(ip));
        }
        let port = next_free_port(|p| port_is_free(p, &addresses))
            .ok_or_else(|| format!("No port from {FIRST_PORT} to {LAST_PORT} is free on this computer."))?;
        let json = serde_json::json!({ "urls": urls_for(port, tailscale) });
        std::fs::write(&settings, serde_json::to_string_pretty(&json).unwrap_or_default() + "\n")
            .map_err(|e| format!("node.json could not be written: {e}"))?;
    }
    let options = NodeOptions::load(Some(data))?;
    let port = options
        .listen_addresses()?
        .first()
        .map(SocketAddr::port)
        .ok_or_else(|| "node.json names no address to listen on.".to_string())?;

    Ok((options.urls, port, kept_settings))
}

/// The installed program's way to start (the MSI's Start menu and its last step): the windowless agent beside
/// this program, started now, after a node already running from this data folder is stopped.
#[cfg(windows)]
pub fn start_agent(data: &Path, usual: &Path) -> Result<Installed, String> {
    let (urls, port, kept_settings) = ensure_settings(data)?;
    stop_running(data)?;
    let me = std::env::current_exe().map_err(|e| format!("This program could not find itself: {e}"))?;
    let agent = agent_beside(&me);
    if !agent.exists() {
        return Err(format!("{} is not there; install Castle node again.", agent.display()));
    }
    start_detached_as(&agent, data, usual, false)?;
    wait_until_listening(port, Duration::from_secs(15))?;
    Ok(Installed { urls, port, kept_settings })
}

/// Stops the node running from this data folder, if one runs. -> whether one was running.
#[cfg(windows)]
pub fn stop(data: &Path) -> Result<bool, String> {
    let was = std::fs::metadata(pid_file(data)).is_ok();
    stop_running(data)?;
    Ok(was)
}

/// The windowless agent that sits beside the console program. Pure.
pub fn agent_beside(program: &Path) -> PathBuf {
    program.with_file_name(if cfg!(windows) { "castle-node-agent.exe" } else { "castle-node-agent" })
}

#[cfg(windows)]
pub fn uninstall(data: &Path, usual: &Path) -> Result<(), String> {
    stop_running(data)?;
    // A sign-in entry an older version wrote; "not found" is fine (the usual case).
    let _ = run_hidden("reg", &["delete", RUN_KEY, "/v", &run_name(data, usual), "/f"]);
    let program = program_in(data);
    let me = std::env::current_exe().ok();
    if me.as_deref().is_some_and(|m| same_path(m, &program)) {
        // A running program cannot remove its own file on Windows; it goes after this one has ended.
        let _ = std::process::Command::new("cmd")
            .args(["/c", "ping", "-n", "3", "127.0.0.1", ">nul", "&", "del", "/q"])
            .arg(&program)
            .spawn();
    } else if program.exists() {
        std::fs::remove_file(&program).map_err(|e| format!("{} could not be removed: {e}", program.display()))?;
    }
    let _ = std::fs::remove_dir(data.join("app")); // only when empty
    Ok(())
}

/// Ends the node this data folder's node.pid names, after checking that the id is still castle-node.
#[cfg(windows)]
fn stop_running(data: &Path) -> Result<(), String> {
    let Ok(text) = std::fs::read_to_string(pid_file(data)) else { return Ok(()) };
    let Ok(pid) = text.trim().parse::<u32>() else { return Ok(()) };
    if pid == std::process::id() {
        return Ok(());
    }
    let listed = run_hidden("tasklist", &["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"]).unwrap_or_default();
    if !listed.to_ascii_lowercase().contains("castle-node") {
        let _ = std::fs::remove_file(pid_file(data)); // an old id from before a restart
        return Ok(());
    }
    run_hidden("taskkill", &["/PID", &pid.to_string(), "/F"]).map_err(|e| format!("The running node (process {pid}) could not be stopped: {e}"))?;
    let until = Instant::now() + Duration::from_secs(5);
    while Instant::now() < until {
        let still = run_hidden("tasklist", &["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"]).unwrap_or_default();
        if !still.to_ascii_lowercase().contains("castle-node") {
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    let _ = std::fs::remove_file(pid_file(data));
    Ok(())
}

#[cfg(windows)]
fn copy_with_retry(from: &Path, to: &Path) -> Result<(), String> {
    let mut last = String::new();
    for _ in 0..20 {
        match std::fs::copy(from, to) {
            Ok(_) => return Ok(()),
            Err(e) => last = e.to_string(),
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    Err(format!("The program could not be copied to {}: {last}", to.display()))
}

#[cfg(windows)]
fn start_detached(program: &Path, data: &Path, usual: &Path) -> Result<(), String> {
    start_detached_as(program, data, usual, true)
}

/// `serve_word`: the console program needs `serve`; the agent only serves and takes none.
#[cfg(windows)]
fn start_detached_as(program: &Path, data: &Path, usual: &Path, serve_word: bool) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    // Started straight, in a hidden console of its own (conhost --headless is for the sign-in entry; started
    // from a program it ends at once). Its own process group keeps it alive when the window that installed it
    // is closed; leaving the parent's job (when the job allows it) keeps it alive when a terminal ends its job.
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
    let command = |flags: u32| {
        let mut c = std::process::Command::new(program);
        if !same_path(data, usual) {
            c.arg("--data").arg(data);
        }
        if serve_word {
            c.arg("serve");
        }
        c.stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .creation_flags(flags);
        c
    };
    keep_own_handles();
    let base = CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW;
    command(base | CREATE_BREAKAWAY_FROM_JOB)
        .spawn()
        .or_else(|_| command(base).spawn())
        .map(|_| ())
        .map_err(|e| format!("The node could not be started: {e}"))
}

/// Windows hands every inheritable handle to a child, so the node would hold the installer's own output pipe
/// open for as long as it runs, and whoever reads that output (Castle, a terminal) would wait for ever. The
/// installer's standard handles are made not inheritable just before the node is started.
#[cfg(windows)]
fn keep_own_handles() {
    type Handle = *mut core::ffi::c_void;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetStdHandle(which: u32) -> Handle;
        fn SetHandleInformation(handle: Handle, mask: u32, flags: u32) -> i32;
    }
    const HANDLE_FLAG_INHERIT: u32 = 1;
    for which in [-10i32, -11, -12] {
        // SAFETY: a standard handle of this process, or null / invalid, which SetHandleInformation refuses.
        unsafe {
            let handle = GetStdHandle(which as u32);
            if !handle.is_null() && handle as isize != -1 {
                SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0);
            }
        }
    }
}

#[cfg(windows)]
fn wait_until_listening(port: u16, within: Duration) -> Result<(), String> {
    let until = Instant::now() + within;
    let address = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
    while Instant::now() < until {
        if TcpStream::connect_timeout(&address, Duration::from_millis(300)).is_ok() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    Err(format!("The node was started but does not answer on port {port}. Run `castle-node serve` in a terminal to see why."))
}

/// The computer's Tailscale address, from Tailscale's own command when it is there.
#[cfg(windows)]
fn tailscale_address() -> Option<Ipv4Addr> {
    for program in ["tailscale", r"C:\Program Files\Tailscale\tailscale.exe"] {
        if let Ok(printed) = run_hidden(program, &["ip", "-4"]) {
            if let Some(ip) = tailscale_from(&printed) {
                return Some(ip);
            }
        }
    }
    None
}

/// Runs a Windows command with no window; its output when it succeeds, its own words when it fails.
#[cfg(windows)]
fn run_hidden(program: &str, args: &[&str]) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let out = std::process::Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        let words = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if words.is_empty() { format!("{program} ended with {}", out.status) } else { words })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn settings_name_loopback_and_tailscale_on_one_port() {
        assert_eq!(urls_for(5188, Some(Ipv4Addr::new(100, 126, 1, 2))), "http://127.0.0.1:5188;http://100.126.1.2:5188");
        assert_eq!(urls_for(5187, None), "http://127.0.0.1:5187");
    }

    #[test]
    fn the_next_free_port_is_taken_never_a_random_one() {
        assert_eq!(next_free_port(|p| p != 5187), Some(5188));
        assert_eq!(next_free_port(|_| true), Some(5187));
        assert_eq!(next_free_port(|_| false), None);
    }

    #[test]
    fn a_port_someone_listens_on_is_not_free() {
        let held = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = held.local_addr().unwrap().port();
        assert!(!port_is_free(port, &[IpAddr::V4(Ipv4Addr::LOCALHOST)]));
        drop(held);
        // a program another test starts just then may hold a copy of the port for a moment
        let until = Instant::now() + Duration::from_secs(5);
        while !port_is_free(port, &[IpAddr::V4(Ipv4Addr::LOCALHOST)]) {
            assert!(Instant::now() < until, "the port stayed taken");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn only_a_tailscale_address_is_taken_from_what_tailscale_prints() {
        assert_eq!(tailscale_from("100.101.102.103\r\n"), Some(Ipv4Addr::new(100, 101, 102, 103)));
        assert_eq!(tailscale_from("192.168.1.5\n100.64.0.7\n"), Some(Ipv4Addr::new(100, 64, 0, 7)));
        assert_eq!(tailscale_from("100.200.0.1\n"), None, "outside 100.64.0.0/10");
        assert_eq!(tailscale_from("Tailscale is stopped."), None);
    }

    #[test]
    fn an_older_sign_in_entry_is_found_by_its_folder() {
        let usual = Path::new(r"C:\Users\m\AppData\Local\CastleNode");
        let other = Path::new(r"D:\walk\node");
        assert_eq!(run_name(usual, Path::new(r"c:\users\M\AppData\Local\CastleNode\")), "CastleNode");
        let name = run_name(other, usual);
        assert!(name.starts_with("CastleNode-") && name.len() == 19, "{name}");
        assert_eq!(name, run_name(Path::new(r"d:\WALK\node"), usual), "the same folder, the same entry");
    }
}
