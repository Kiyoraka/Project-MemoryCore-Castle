//! BROWSER's VPN, only the browser's, mapped from the Alice Keep's Phase 19 (the Castle's Phase 100,
//! his yes Dec 21 2026: "yes for all six").
//!
//! SoftEther VPN Client (Apache 2.0, the member installs it) does the tunnel. On its own it makes a
//! virtual network adapter that would carry the whole PC; Castle keeps it to the browser:
//!
//! - its **own adapter**, `CASTLE` (Windows names it `VPN - CASTLE`), made once on the member's click
//!   with one admin prompt, its interface metric set so high that Windows never picks it for the PC's
//!   own traffic;
//! - the pages always go through Castle's local proxy (browser_proxy.rs), which binds its outgoing
//!   sockets to this adapter's address only while the VPN is on, and refuses while it is wanted but down.
//!
//! The server is **the member's own** SoftEther server: its host, port, hub and user in the settings,
//! its password in the Credential Manager (key.rs). Public lists of volunteer servers are never offered.
//! `vpncmd /CLIENT localhost /CMD ...` drives the client; every value it is given is a checked host,
//! port or name, so nothing a page says ever reaches it. Windows only.

use serde::Serialize;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;
use crate::browser_proxy::Road;
use std::time::{Duration, Instant};

/// Castle's own adapter and connection setting in SoftEther.
pub const NIC: &str = "CASTLE";
/// The name Windows gives SoftEther's adapter `CASTLE`.
pub const WINDOWS_NIC: &str = "VPN - CASTLE";
const ACCOUNT: &str = "castle-vpn";
/// The Credential Manager's name for the server's password (key.rs).
pub const PASSWORD_KEY: &str = "browser-vpn";
/// How long a connection may take before it is given up.
const CONNECT_CAP: Duration = Duration::from_secs(20);

/// The member's own server, as the settings keep it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Server {
    pub host: String,
    pub port: u16,
    pub hub: String,
    pub user: String,
}

// ---------------------------------------------------------------- pure

/// A host the client may be pointed at: an IPv4 address, or a name of letters, digits, dots and
/// dashes (never a space, a slash or a quote, so it can never carry another command). Pure.
pub fn plain_host(host: &str) -> bool {
    host.parse::<std::net::Ipv4Addr>().is_ok() || crate::site_rules::clean_host(host).is_some_and(|clean| clean == host)
}

/// A hub or a user name: 1 to 64 letters, digits, `-`, `_` or `.`. Pure.
pub fn plain_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && name.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
}

/// The server from the member's settings, every value checked. Pure.
pub fn server_of(host: &str, port: u16, hub: &str, user: &str) -> Result<Server, String> {
    let host = host.trim().to_ascii_lowercase();
    if !plain_host(&host) {
        return Err("The server's address is a name or an IPv4 address, nothing else.".into());
    }
    if port == 0 {
        return Err("The server's port is a number from 1 to 65535.".into());
    }
    if !plain_name(hub.trim()) || !plain_name(user.trim()) {
        return Err("The hub and the user are letters, digits, dashes, dots or underscores.".into());
    }
    Ok(Server { host, port, hub: hub.trim().to_string(), user: user.trim().to_string() })
}

/// A password the client may be given: one line, no quote, at most 255 characters. Pure.
pub fn plain_password(password: &str) -> bool {
    !password.is_empty() && password.len() <= 255 && !password.chars().any(|c| c.is_control() || c == '"')
}

/// The `vpncmd` commands that make Castle's connection to the member's server. Pure.
pub fn connect_commands(server: &Server, password: &str) -> Result<Vec<Vec<String>>, String> {
    let server = server_of(&server.host, server.port, &server.hub, &server.user)?;
    if !plain_password(password) {
        return Err("The server's password is one line with no quote.".into());
    }
    Ok(vec![
        vec!["AccountDelete".into(), ACCOUNT.into()],
        vec![
            "AccountCreate".into(),
            ACCOUNT.into(),
            format!("/SERVER:{}:{}", server.host, server.port),
            format!("/HUB:{}", server.hub),
            format!("/USERNAME:{}", server.user),
            format!("/NICNAME:{NIC}"),
        ],
        vec!["AccountPasswordSet".into(), ACCOUNT.into(), format!("/PASSWORD:{password}"), "/TYPE:standard".into()],
        vec!["AccountConnect".into(), ACCOUNT.into()],
    ])
}

/// Whether `vpncmd AccountStatusGet` says the session is up. Pure.
pub fn status_connected(out: &str) -> bool {
    out.lines().any(|l| l.contains("Session Status") && l.contains("Connection Completed"))
}

/// Whether `vpncmd NicList` lists Castle's own adapter. Pure.
pub fn nic_listed(out: &str) -> bool {
    out.lines().any(|l| {
        let mut parts = l.splitn(2, '|');
        parts.next().map(str::trim) == Some("Virtual Network Adapter Name") && parts.next().map(str::trim) == Some(NIC)
    })
}

/// The adapter's IPv4 from PowerShell's one-line answer, never a self-assigned 169.254 one. Pure.
pub fn adapter_ip_of(out: &str) -> Option<std::net::Ipv4Addr> {
    out.lines().map(str::trim).filter_map(|l| l.parse::<std::net::Ipv4Addr>().ok()).find(|ip| !ip.is_link_local() && !ip.is_loopback() && !ip.is_unspecified())
}

// ---------------------------------------------------------------- SoftEther (Windows)

/// SoftEther VPN Client's command line, where its installer puts it.
pub fn vpncmd() -> Option<PathBuf> {
    if !cfg!(windows) {
        return None;
    }
    let base = std::env::var_os("ProgramFiles").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Program Files"));
    ["vpncmd_x64.exe", "vpncmd.exe"].iter().map(|f| base.join("SoftEther VPN Client").join(f)).find(|p| p.is_file())
}

fn hidden(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW; platform: windows-only
    }
    cmd
}

/// One `vpncmd` command against the local client: its output, or why it failed.
fn run(args: &[String]) -> Result<String, String> {
    let exe = vpncmd().ok_or("SoftEther VPN Client is not installed.")?;
    let mut cmd = Command::new(exe);
    cmd.args(["/CLIENT", "localhost", "/CMD"]).args(args);
    let out = hidden(&mut cmd).output().map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    if out.status.success() || text.contains("The command completed successfully") {
        Ok(text)
    } else {
        Err(text.lines().rev().find(|l| l.contains("Error")).unwrap_or("SoftEther refused the command.").trim().to_string())
    }
}

/// The adapter's address as Windows has it now.
pub fn adapter_ip() -> Option<std::net::Ipv4Addr> {
    // platform: windows-only - BROWSER's own VPN is offered on Windows alone (SoftEther's client)
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-Command", &format!("(Get-NetIPAddress -InterfaceAlias '{WINDOWS_NIC}' -AddressFamily IPv4 -ErrorAction SilentlyContinue).IPAddress")]);
    let out = hidden(&mut cmd).output().ok()?;
    adapter_ip_of(&String::from_utf8_lossy(&out.stdout))
}

// ---------------------------------------------------------------- the state

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Vpn {
    /// Windows (a Mac has no VPN here)
    pub supported: bool,
    /// SoftEther VPN Client is on this PC
    pub installed: bool,
    /// Castle's own proxy is listening (without it the browser cannot be kept to the VPN)
    pub proxy: bool,
    /// Castle's adapter exists (the one admin setup is done)
    pub ready: bool,
    pub connected: bool,
    /// the member's server, when the settings name one
    pub server: Option<Server>,
    /// a password is kept for it
    pub has_password: bool,
    /// the adapter's address while connected (the proxy binds to it)
    pub ip: Option<String>,
    /// what is happening now: "", "setting up", "connecting", "dropped"
    pub doing: String,
    pub problem: Option<String>,
    /// switched on by the member and not off since: the pages never go on the member's own line meanwhile
    #[serde(skip)]
    pub wanted: bool,
}

static NOW: Mutex<Option<Vpn>> = Mutex::new(None);

/// Reads or changes the VPN's state; when the change turns the pages' road, what is open on the old one is closed.
fn with<T>(f: impl FnOnce(&mut Vpn) -> T) -> T {
    let mut g = NOW.lock().unwrap();
    let vpn = g.get_or_insert_with(Vpn::default);
    let before = road_of(vpn);
    let said = f(vpn);
    let after = road_of(vpn);
    drop(g);
    if before != after {
        crate::browser_proxy::close_others(after);
    }
    said
}

impl Vpn {
    /// A setup or a try to connect ended: a VPN that is still wanted is down, not off. Pure.
    fn rest(&mut self) {
        self.doing = if self.wanted && !self.connected { "dropped".into() } else { String::new() };
    }

    /// What SoftEther says now: up, or down since it was up. Pure.
    fn heard(&mut self, up: bool) {
        if self.connected && !up {
            self.doing = "dropped".into();
        }
        self.connected = up;
        self.wanted |= up;
        if self.doing.is_empty() || (up && self.doing == "dropped") {
            self.rest();
        }
    }
}

/// The road the pages take in this state (pure): through the adapter only while connected; wanted, connecting or
/// dropped but not up: none, the proxy fails closed.
fn road_of(v: &Vpn) -> Road {
    match v.ip.as_deref().and_then(|i| i.parse().ok()) {
        Some(ip) if v.connected => Road::Through(ip),
        _ if v.connected || v.wanted || v.doing == "connecting" || v.doing == "dropped" => Road::Refuse,
        _ => Road::Direct,
    }
}

/// The road now, for the proxy.
pub fn road() -> Road {
    with(|v| road_of(v))
}

/// The member's server from the settings, None when none is written yet.
fn server_from(settings: &crate::settings::Settings) -> Option<Server> {
    server_of(&settings.browser_vpn_host, settings.browser_vpn_port, &settings.browser_vpn_hub, &settings.browser_vpn_user).ok()
}

/// The VPN as it stands, read fresh from SoftEther (installed, the adapter, the session).
pub fn state(settings: &crate::settings::Settings) -> Vpn {
    let installed = vpncmd().is_some();
    let ready = installed && run(&["NicList".into()]).map(|o| nic_listed(&o)).unwrap_or(false);
    let up = ready && run(&["AccountStatusGet".into(), ACCOUNT.into()]).map(|o| status_connected(&o)).unwrap_or(false);
    let has_password = crate::key::load(PASSWORD_KEY).is_some();
    with(|v| {
        v.supported = cfg!(windows);
        v.installed = installed;
        v.proxy = crate::browser_proxy::running();
        v.ready = ready;
        v.server = server_from(settings);
        v.has_password = has_password;
        v.heard(up);
        if up {
            // an address that could not be read this once stays the last one: binding to one that is gone only fails
            if let Some(ip) = adapter_ip() {
                v.ip = Some(ip.to_string());
            }
        }
        v.clone()
    })
}

/// The one admin setup: SoftEther's adapter `CASTLE` made, and its metric set so high that Windows
/// never routes the PC's own traffic through it. One admin prompt; Castle waits for it.
pub fn setup(settings: &crate::settings::Settings) -> Result<Vpn, String> {
    let exe = vpncmd().ok_or("SoftEther VPN Client is not installed.")?;
    with(|v| v.doing = "setting up".into());
    let script = format!(
        "& '{}' /CLIENT localhost /CMD NicCreate {NIC} | Out-Null; Start-Sleep -Seconds 3; netsh interface ipv4 set interface \"{WINDOWS_NIC}\" metric=9999 | Out-Null",
        exe.display()
    );
    // platform: windows-only - BROWSER's own VPN is offered on Windows alone (SoftEther's client)
    let mut cmd = Command::new("powershell");
    cmd.args([
        "-NoProfile",
        "-Command",
        &format!("Start-Process powershell -Verb RunAs -Wait -WindowStyle Hidden -ArgumentList '-NoProfile','-Command',\"{}\"", script.replace('"', "`\"")),
    ]);
    let done = hidden(&mut cmd).output().map_err(|e| e.to_string());
    with(Vpn::rest);
    done?;
    let now = state(settings);
    if now.ready {
        Ok(now)
    } else {
        Err("The setup did not finish - the admin prompt may have been closed.".into())
    }
}

/// Connects Castle's adapter to the member's own server and waits for the session (20 s at most).
pub fn connect(settings: &crate::settings::Settings) -> Result<Vpn, String> {
    if !crate::browser_proxy::running() {
        return Err("The browser's proxy is not running, so the VPN could not be kept to the browser - restart Castle.".into());
    }
    let server = server_from(settings).ok_or("Write your server's address, port, hub and user first.")?;
    let password = crate::key::load(PASSWORD_KEY).ok_or("Keep your server's password first.")?;
    let cmds = connect_commands(&server, &password)?;
    with(|v| {
        v.doing = "connecting".into();
        v.server = Some(server.clone());
        v.problem = None;
    });
    for (i, args) in cmds.iter().enumerate() {
        let r = run(args);
        // the first (deleting an older setting) may fail when there is none
        if i > 0 {
            if let Err(why) = r {
                with(|v| {
                    v.rest();
                    v.problem = Some(why.clone());
                });
                return Err(why);
            }
        }
    }
    let start = Instant::now();
    while start.elapsed() < CONNECT_CAP {
        std::thread::sleep(Duration::from_millis(800));
        if run(&["AccountStatusGet".into(), ACCOUNT.into()]).map(|o| status_connected(&o)).unwrap_or(false) {
            // the adapter takes a moment to get its address from the server
            let deadline = Instant::now() + Duration::from_secs(8);
            let mut ip_now = adapter_ip();
            while ip_now.is_none() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(500));
                ip_now = adapter_ip();
            }
            return Ok(with(|v| {
                v.connected = ip_now.is_some();
                v.ip = ip_now.map(|i| i.to_string());
                v.wanted = true; // the session is up, with or without an address yet
                v.rest();
                if ip_now.is_none() {
                    v.problem = Some("Connected, but the adapter got no address.".into());
                }
                v.clone()
            }));
        }
    }
    let _ = run(&["AccountDisconnect".into(), ACCOUNT.into()]);
    let why = "Your server did not answer in time - check its address, port and hub.".to_string();
    with(|v| {
        v.connected = false;
        v.rest();
        v.problem = Some(why.clone());
    });
    Err(why)
}

/// The VPN off: the session ended, the proxy dials directly again.
pub fn disconnect() -> Vpn {
    let _ = run(&["AccountDisconnect".into(), ACCOUNT.into()]);
    with(|v| {
        v.connected = false;
        v.wanted = false;
        v.ip = None;
        v.doing.clear();
        v.clone()
    })
}

// ---------------------------------------------------------------- the commands

#[tauri::command]
pub async fn browser_vpn_state(store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<Vpn, String> {
    let settings = store.get();
    tauri::async_runtime::spawn_blocking(move || state(&settings)).await.map_err(|_| "The VPN could not be read.".to_string())
}

/// The member's own server: written to the settings, its password into the Credential Manager (an
/// empty password keeps the one kept before).
#[tauri::command]
pub async fn browser_vpn_server(app: tauri::AppHandle, host: String, port: u16, hub: String, user: String, password: String) -> Result<Vpn, String> {
    use tauri::Manager;
    let server = server_of(&host, port, &hub, &user)?;
    if !password.is_empty() {
        if !plain_password(&password) {
            return Err("The server's password is one line with no quote.".into());
        }
        crate::key::save(PASSWORD_KEY, &password)?;
    }
    let store = app.state::<crate::settings::SettingsStore>();
    let mut settings = store.get();
    settings.browser_vpn_host = server.host;
    settings.browser_vpn_port = server.port;
    settings.browser_vpn_hub = server.hub;
    settings.browser_vpn_user = server.user;
    crate::settings::save(&store.path, &settings).map_err(|_| "Your server could not be saved.".to_string())?;
    *store.current.lock().unwrap() = settings.clone();
    tauri::async_runtime::spawn_blocking(move || state(&settings)).await.map_err(|_| "The VPN could not be read.".to_string())
}

#[tauri::command]
pub async fn browser_vpn_setup(store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<Vpn, String> {
    let settings = store.get();
    tauri::async_runtime::spawn_blocking(move || setup(&settings)).await.map_err(|_| "The setup could not run.".to_string())?
}

#[tauri::command]
pub async fn browser_vpn_connect(store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<Vpn, String> {
    let settings = store.get();
    tauri::async_runtime::spawn_blocking(move || connect(&settings)).await.map_err(|_| "The VPN could not connect.".to_string())?
}

#[tauri::command]
pub async fn browser_vpn_disconnect() -> Result<Vpn, String> {
    tauri::async_runtime::spawn_blocking(disconnect).await.map_err(|_| "The VPN could not be switched off.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_road_follows_the_vpn_and_never_falls_back_while_it_is_wanted() {
        let at = |connected, doing: &str, ip: Option<&str>| road_of(&Vpn { connected, doing: doing.into(), ip: ip.map(str::to_string), ..Vpn::default() });
        assert_eq!(at(false, "", None), Road::Direct);
        assert_eq!(at(false, "setting up", None), Road::Direct);
        assert_eq!(at(true, "", Some("10.211.5.7")), Road::Through("10.211.5.7".parse().unwrap()));
        assert_eq!(at(true, "", None), Road::Refuse);
        assert_eq!(at(false, "connecting", None), Road::Refuse);
        assert_eq!(at(false, "dropped", Some("10.211.5.7")), Road::Refuse);
    }

    #[test]
    fn a_dropped_vpn_stays_wanted_until_it_is_switched_off() {
        let mut v = Vpn::default();
        v.heard(false);
        assert_eq!((v.doing.as_str(), road_of(&v)), ("", Road::Direct), "never switched on");
        // a first try that fails leaves it off, as before
        v.doing = "connecting".into();
        v.rest();
        assert_eq!(road_of(&v), Road::Direct);
        v.ip = Some("10.211.5.7".into());
        v.heard(true);
        assert!(matches!(road_of(&v), Road::Through(_)));
        v.heard(false);
        assert_eq!((v.doing.as_str(), road_of(&v)), ("dropped", Road::Refuse));
        // setting up or connecting again: refused while it goes on, and after it failed
        for doing in ["setting up", "connecting"] {
            v.doing = doing.into();
            assert_eq!(road_of(&v), Road::Refuse, "{doing}");
            v.heard(false);
            assert_eq!(v.doing, doing, "reading the state does not end it");
            v.rest();
            assert_eq!((v.doing.as_str(), road_of(&v)), ("dropped", Road::Refuse), "{doing}");
        }
        v.heard(true);
        assert_eq!((v.doing.as_str(), v.wanted), ("", true), "it came back");
    }

    fn mine() -> Server {
        server_of("vpn.example.org", 443, "VPN", "rin").unwrap()
    }

    #[test]
    fn the_members_server_is_checked_value_by_value() {
        assert_eq!(server_of(" VPN.Example.org ", 443, "VPN", "rin").unwrap().host, "vpn.example.org");
        assert!(server_of("203.0.113.7", 5555, "DEFAULT", "rin.k").is_ok());
        assert!(server_of("evil.com; calc", 443, "VPN", "rin").is_err());
        assert!(server_of("a b.example", 443, "VPN", "rin").is_err());
        assert!(server_of("vpn.example.org", 0, "VPN", "rin").is_err());
        assert!(server_of("vpn.example.org", 443, "VPN /x", "rin").is_err());
        assert!(server_of("vpn.example.org", 443, "VPN", "").is_err());
        assert!(plain_password("s3cret pass") && !plain_password("a\"b") && !plain_password("") && !plain_password("a\nb"));
    }

    #[test]
    fn the_commands_carry_only_checked_values() {
        let cmds = connect_commands(&mine(), "s3cret").unwrap();
        assert_eq!(cmds[1], vec!["AccountCreate", "castle-vpn", "/SERVER:vpn.example.org:443", "/HUB:VPN", "/USERNAME:rin", "/NICNAME:CASTLE"]);
        assert_eq!(cmds[2], vec!["AccountPasswordSet", "castle-vpn", "/PASSWORD:s3cret", "/TYPE:standard"]);
        assert_eq!(cmds[3], vec!["AccountConnect", "castle-vpn"]);
        assert!(connect_commands(&mine(), "a\"b").is_err());
        let bad = Server { host: "1.2.3.4 /CMD x".into(), ..mine() };
        assert!(connect_commands(&bad, "s3cret").is_err());
    }

    #[test]
    fn softether_and_windows_answers_are_read() {
        assert!(status_connected("Item |Value\n---\nSession Status |Connection Completed (Session Established)\n"));
        assert!(!status_connected("Session Status |Retrying\n"));
        assert!(nic_listed("Item|Value\nVirtual Network Adapter Name|VPN\nVirtual Network Adapter Name|CASTLE\n"));
        assert!(!nic_listed("Virtual Network Adapter Name|VPN\n"));
        assert_eq!(adapter_ip_of("169.254.3.4\n10.211.5.7\n"), Some("10.211.5.7".parse().unwrap()));
        assert_eq!(adapter_ip_of("\n"), None);
    }
}
