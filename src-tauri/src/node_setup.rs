//! COMMAND sets a node up on another computer over SSH, so the member never installs it by hand.
//!
//! Castle signs in with the member's own SSH (the `ssh` program and its keys, as in a terminal; it never
//! asks for an SSH password). On a Linux computer it copies the node program over, then runs one script
//! with sudo: a user `castle-node` with no sudo and no keys of its own, the program in /opt/castle-node,
//! a systemd service, the next free port from 5187, and a rig key for this Castle. The sudo password the
//! member types goes to `sudo -S` over that SSH connection and is kept nowhere. The key comes back over
//! the same connection, goes straight into the Credential Manager and is never shown.

use crate::node_release::{self, Target};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::net::{IpAddr, ToSocketAddrs};
use std::process::{Command, Stdio};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

/// The event the page hears while a setup runs: { step }.
pub const SETUP_EVENT: &str = "castle://node-setup";
/// The service unit, the same file the node's own folder documents.
const UNIT: &str = include_str!("../../castle-node/deploy/castle-node.service");

/// No Debug: it carries the sudo password, which must never reach a log.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupRequest {
    /// The name the node gets in COMMAND.
    pub name: String,
    /// The computer's address as the member reaches it: a name or an IP.
    pub address: String,
    pub user: String,
    #[serde(default = "ssh_port")]
    pub port: u16,
    /// The sudo password, when the user is not root and sudo asks for one.
    #[serde(default)]
    pub sudo_password: Option<String>,
    /// The member says the address is on their own network (not loopback, not Tailscale).
    #[serde(default)]
    pub own_network: bool,
    /// The computer's SSH host keys as `command_node_host_key` read them, when the member has seen their fingerprints and
    /// said yes (`command_node_host_key`). Castle checks them again before it trusts them.
    #[serde(default)]
    pub trusted_keys: Vec<String>,
}

fn ssh_port() -> u16 {
    22
}

/// What kind of network the node will listen on. Pure.
#[derive(Debug, PartialEq, Eq)]
pub enum Reach {
    Loopback,
    Tailscale,
    Other,
}

pub fn reach_of(ip: IpAddr) -> Reach {
    match ip {
        IpAddr::V4(v4) if v4.is_loopback() => Reach::Loopback,
        IpAddr::V4(v4) => {
            let [a, b, ..] = v4.octets();
            if a == 100 && (64..128).contains(&b) {
                Reach::Tailscale
            } else {
                Reach::Other
            }
        }
        IpAddr::V6(v6) if v6.is_loopback() => Reach::Loopback,
        IpAddr::V6(_) => Reach::Other,
    }
}

/// A user name and host safe to hand to `ssh` as one argument. Pure.
pub fn clean_target(user: &str, address: &str) -> Result<(String, String), String> {
    let user = user.trim();
    let address = address.trim();
    let user_ok = !user.is_empty() && user.len() <= 64 && user.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c)) && !user.starts_with('-');
    if !user_ok {
        return Err("Type the user Castle signs in as on that computer (letters, digits, dot, dash, underscore).".into());
    }
    let address_ok = !address.is_empty()
        && address.len() <= 253
        && address.chars().all(|c| c.is_ascii_alphanumeric() || ".-:".contains(c))
        && !address.starts_with('-');
    if !address_ok {
        return Err("Type the computer's address: a name such as my-server, or an IP such as 100.64.0.7.".into());
    }
    Ok((user.to_string(), address.to_string()))
}

/// The address the node listens on: the one this Castle reaches the computer by.
fn resolve(address: &str, port: u16) -> Result<IpAddr, String> {
    let found: Vec<IpAddr> = (address, port)
        .to_socket_addrs()
        .map_err(|_| format!("Castle could not find {address} on the network. Check the address, and that this computer can reach it."))?
        .map(|a| a.ip())
        .collect();
    found
        .iter()
        .find(|ip| ip.is_ipv4())
        .or(found.first())
        .copied()
        .ok_or_else(|| format!("Castle could not find {address} on the network."))
}

/// The name of this Castle's rig on the node: unique per setup, safe in a shell. Pure.
/// The rig name this Castle gives itself on a node: its computer's name and the time now.
pub fn this_rig_name() -> String {
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0).to_string();
    let computer = std::env::var("COMPUTERNAME").or_else(|_| std::env::var("HOSTNAME")).unwrap_or_default();
    rig_name(&computer, &stamp)
}

pub fn rig_name(computer: &str, stamp: &str) -> String {
    let mut name: String = computer.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(22).collect::<String>().to_lowercase();
    if name.is_empty() {
        name = "castle".into();
    }
    format!("castle-{name}-{stamp}")
}

/// The script run with sudo on a Linux computer. `$1` is the folder the program was copied into. Pure.
pub fn linux_script(ip: IpAddr, own_network: bool, rig: &str) -> String {
    let ip = match ip {
        IpAddr::V6(v6) => format!("[{v6}]"),
        IpAddr::V4(v4) => v4.to_string(),
    };
    let lan = if own_network { "true" } else { "false" };
    let unit = UNIT.replace('\r', "");
    format!(
        r#"#!/bin/sh
# Written by Castle's COMMAND room: sets up the Castle node on this computer.
set -eu
d="$1"
data=/var/lib/castle-node
command -v systemctl >/dev/null 2>&1 || {{ echo "ERROR=This computer has no systemd, so Castle cannot keep the node running there."; exit 3; }}
command -v useradd >/dev/null 2>&1 || {{ echo "ERROR=This computer has no useradd, so Castle cannot make the node's own user."; exit 3; }}
if ! id castle-node >/dev/null 2>&1; then
  useradd --system --user-group --create-home --home-dir /home/castle-node --shell /bin/sh castle-node
fi
mkdir -p /opt/castle-node
install -m 0755 "$d/castle-node" /opt/castle-node/castle-node.new
mv -f /opt/castle-node/castle-node.new /opt/castle-node/castle-node
mkdir -p "$data"
chown castle-node:castle-node "$data"
chmod 700 "$data"
if [ -f "$data/node.json" ]; then
  port=$(sed -n 's/.*127\.0\.0\.1:\([0-9][0-9]*\).*/\1/p' "$data/node.json" | head -n 1)
  # set up again, maybe under a new address: the node must answer to the address Castle now uses
  [ -z "$port" ] || sed -i "s|\"urls\": *\"[^\"]*\"|\"urls\": \"http://127.0.0.1:$port;http://{ip}:$port\"|" "$data/node.json"
else
  port=""
  p=5187
  while [ "$p" -le 5299 ]; do
    hex=$(printf '%04X' "$p")
    if ! cat /proc/net/tcp /proc/net/tcp6 2>/dev/null | awk '{{print $2, $4}}' | grep -q ":$hex 0A$"; then port=$p; break; fi
    p=$((p + 1))
  done
  [ -n "$port" ] || {{ echo "ERROR=No free port between 5187 and 5299."; exit 4; }}
  printf '{{\n  "urls": "http://127.0.0.1:%s;http://%s:%s",\n  "allowLanBind": %s,\n  "maxSessions": 2\n}}\n' "$port" "{ip}" "$port" "{lan}" > "$data/node.json"
  chown castle-node:castle-node "$data/node.json"
  chmod 600 "$data/node.json"
fi
[ -n "$port" ] || {{ echo "ERROR=The node's settings on this computer name no port Castle can read."; exit 5; }}
cat > /etc/systemd/system/castle-node.service <<'CASTLE_UNIT'
{unit}CASTLE_UNIT
if ! made=$(su -s /bin/sh castle-node -c "CASTLE_NODE_DATA=$data /opt/castle-node/castle-node rig add {rig} --approver" 2>"$d/rig.err"); then
  echo "ERROR=The node could not make a key for this Castle: $(tail -n 1 "$d/rig.err")"
  exit 6
fi
key=$(printf '%s\n' "$made" | tail -n 1)
systemctl daemon-reload
systemctl enable castle-node >/dev/null 2>&1
systemctl restart castle-node
rm -f "$d/castle-node" "$d/setup.sh" "$d/rig.err"
rmdir "$d" 2>/dev/null || true
echo "PORT=$port"
echo "KEY=$key"
"#
    )
}

/// What the script said: the port and the key, or its own error line. Pure.
pub fn read_answer(out: &str) -> Result<(u16, String), String> {
    if let Some(error) = out.lines().find_map(|l| l.strip_prefix("ERROR=")) {
        return Err(error.trim().to_string());
    }
    let port = out.lines().find_map(|l| l.strip_prefix("PORT=")).and_then(|p| p.trim().parse::<u16>().ok());
    let key = out.lines().find_map(|l| l.strip_prefix("KEY=")).map(|k| k.trim().to_string());
    match (port, key) {
        (Some(port), Some(key)) if crate::nodes::clean_key(&key).is_ok() => Ok((port, key)),
        _ => Err("The setup finished without the node's port and key, so Castle could not add it.".into()),
    }
}

/// An SSH failure in words a member can act on. Pure on ssh's own message.
pub fn ssh_words(stderr: &str, target: &str) -> String {
    let s = stderr.to_lowercase();
    if s.contains("remote host identification has changed") {
        format!("{target} shows a different SSH host key than before. If the computer was reinstalled, remove its old line from your known_hosts file; if not, do not go on.")
    } else if s.contains("host key verification failed") {
        format!("Castle does not know {target}'s SSH key yet. Set the node up again from COMMAND: Castle shows the key's fingerprint and asks you first.")
    } else if s.contains("permission denied") {
        format!("{target} refused your SSH key. Castle signs in with your own key, as ssh does in a terminal: add your public key to that user's ~/.ssh/authorized_keys, then try again.")
    } else if s.contains("connection refused") {
        format!("{target} refused the connection: its SSH server is not running on that port.")
    } else if s.contains("timed out") || s.contains("no route") || s.contains("could not resolve") {
        format!("Castle could not reach {target}. Check the address, and that this computer and that one are on the same network.")
    } else if s.contains("incorrect password") || s.contains("sorry, try again") || s.contains("a password is required") || s.contains("no password was provided") {
        "sudo refused the password, so nothing was set up. Type the password of that user on that computer.".into()
    } else if s.contains("not in the sudoers") || s.contains("may not run sudo") {
        "That user may not use sudo on that computer. Sign in as a user who may, or as root.".into()
    } else {
        let line = stderr.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim();
        format!("The setup on {target} stopped: {line}")
    }
}

struct Ssh {
    user: String,
    host: String,
    port: u16,
}

impl Ssh {
    fn command(&self, remote: &str) -> Command {
        let mut c = Command::new("ssh");
        // strict: a key is trusted only after the member saw its fingerprint (command_node_host_key)
        c.args(["-o", "BatchMode=yes", "-o", "ConnectTimeout=15", "-o", "StrictHostKeyChecking=yes", "-p"])
            .arg(self.port.to_string())
            .arg(format!("{}@{}", self.user, self.host))
            .arg("--")
            .arg(remote)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            c.creation_flags(0x0800_0000); // no console window
        }
        c
    }

    /// Runs `remote` there with `input` on its standard input. -> standard output, or the failure in words.
    fn run(&self, remote: &str, input: &[u8]) -> Result<String, String> {
        let target = self.host.clone();
        let mut child = self.command(remote).spawn().map_err(|_| "Castle could not start ssh. Install the OpenSSH client on this computer, then try again.".to_string())?;
        {
            let mut stdin = child.stdin.take().ok_or("ssh could not be fed.")?;
            // a closed pipe means ssh stopped early; its own words come below
            let _ = stdin.write_all(input);
        }
        let out = child.wait_with_output().map_err(|_| "ssh stopped unexpectedly.".to_string())?;
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        if out.status.success() {
            return Ok(stdout);
        }
        if stdout.lines().any(|l| l.starts_with("ERROR=")) {
            return Ok(stdout);
        }
        Err(ssh_words(&String::from_utf8_lossy(&out.stderr), &target))
    }
}

fn step(app: &AppHandle, words: &str) {
    let _ = app.emit(SETUP_EVENT, serde_json::json!({ "step": words }));
}

/// Waits for the new node to answer with its key: it may need a moment to start.
fn wait_for(url: &str, key: &str) -> Result<(), String> {
    let client = reqwest::blocking::Client::builder().timeout(Duration::from_secs(5)).build().map_err(|e| e.to_string())?;
    for _ in 0..15 {
        if let Ok(answer) = client.get(format!("{url}/status")).bearer_auth(key).send() {
            if answer.status().is_success() {
                return Ok(());
            }
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    Err(format!("The node was set up but does not answer at {url}. A firewall on that computer may be closing the port."))
}

fn setup_blocking(app: &AppHandle, request: SetupRequest) -> Result<crate::nodes::NodeView, String> {
    let name = crate::nodes::clean_name(&request.name)?;
    let (user, host) = clean_target(&request.user, &request.address)?;
    let ip = resolve(&host, request.port)?;
    match reach_of(ip) {
        Reach::Loopback => return Err("That address is this computer itself. Type the other computer's address.".into()),
        Reach::Other if !request.own_network => {
            return Err(format!(
                "{ip} is neither a Tailscale address nor this computer. The node's key would travel without encryption there: tick \"This is my own network\" only if it is."
            ))
        }
        _ => {}
    }
    // the computer's SSH key: known already, or seen and confirmed by the member just now
    if !host_is_known(&host, request.port) {
        if request.trusted_keys.is_empty() {
            return Err(format!("Castle has not seen {host}'s SSH key yet. Press Set it up again to see its fingerprint."));
        }
        let now = scan_host(&host, request.port)?;
        if !same_keys(&now, &request.trusted_keys) {
            return Err(format!("{host} showed a different SSH key than the one you confirmed a moment ago, so nothing was sent. Do not go on unless you know why."));
        }
        trust_keys(&now)?;
    }
    let ssh = Ssh { user, host: host.clone(), port: request.port };

    step(app, "Signing in over SSH");
    let probe = ssh.run("uname -sm; id -u", b"")?;
    let mut lines = probe.lines();
    let system = lines.next().unwrap_or("").trim().to_string();
    let root = lines.next().map(str::trim) == Some("0");
    if system != "Linux x86_64" {
        return Err(format!("{host} says it is \"{system}\". Castle sets nodes up on Linux x86_64 for now."));
    }

    step(app, "Getting the node program");
    let program = node_release::get(app, Target::Linux)?;
    let bytes = std::fs::read(&program).map_err(|_| "The node program could not be read.".to_string())?;

    step(app, "Copying the node over");
    let folder = ssh.run("umask 077; d=$(mktemp -d) && cat > \"$d/castle-node\" && echo \"$d\"", &bytes)?.trim().to_string();
    if !folder.starts_with('/') || folder.contains(char::is_whitespace) || folder.contains('\'') {
        return Err("The other computer gave Castle no folder to copy into.".into());
    }
    let rig = this_rig_name();
    let script = linux_script(ip, request.own_network, &rig);
    ssh.run(&format!("cat > '{folder}/setup.sh'"), script.as_bytes())?;

    step(app, "Setting the node up");
    let answer = if root {
        ssh.run(&format!("sh '{folder}/setup.sh' '{folder}'"), b"")?
    } else {
        // sudo reads the one line it needs; with no password asked (NOPASSWD), it reads nothing
        let mut input = request.sudo_password.unwrap_or_default().into_bytes();
        input.push(b'\n');
        let ran = ssh.run(&format!("sudo -S -p '' sh '{folder}/setup.sh' '{folder}'"), &input);
        input.iter_mut().for_each(|b| *b = 0);
        ran?
    };
    let (port, key) = read_answer(&answer)?;
    let shown = match ip {
        IpAddr::V6(v6) => format!("[{v6}]"),
        IpAddr::V4(v4) => v4.to_string(),
    };
    let url = format!("http://{shown}:{port}");

    step(app, "Waiting for the node to answer");
    wait_for(&url, &key)?;
    crate::nodes::add(&name, &url, &key)
}

// ---------- The computer's SSH key ----------

/// One of the computer's SSH host keys, as the member sees it before trusting it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HostKey {
    pub kind: String,
    /// `SHA256:...`, the form `ssh-keygen -lf` prints on that computer
    pub fingerprint: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HostKeys {
    /// already in the member's known_hosts: nothing to ask
    pub known: bool,
    pub keys: Vec<HostKey>,
    /// the lines to send back with the member's yes
    pub lines: Vec<String>,
}

/// A known_hosts line's fingerprint: SHA-256 of the key, unpadded base64. Pure.
pub fn fingerprint(line: &str) -> Option<HostKey> {
    use base64::Engine;
    use sha2::Digest;
    let mut parts = line.split_whitespace();
    let (_host, kind, blob) = (parts.next()?, parts.next()?, parts.next()?);
    let bytes = base64::engine::general_purpose::STANDARD.decode(blob).ok()?;
    let digest = sha2::Sha256::digest(&bytes);
    Some(HostKey { kind: kind.to_string(), fingerprint: format!("SHA256:{}", base64::engine::general_purpose::STANDARD_NO_PAD.encode(digest)) })
}

/// The same set of keys, whatever the order. Pure.
pub fn same_keys(a: &[String], b: &[String]) -> bool {
    let tidy = |v: &[String]| {
        let mut v: Vec<String> = v.iter().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|l| !l.is_empty()).collect();
        v.sort();
        v
    };
    let (a, b) = (tidy(a), tidy(b));
    !a.is_empty() && a == b
}

/// How known_hosts names the computer: the bare host on port 22, else `[host]:port`. Pure.
pub fn known_name(host: &str, port: u16) -> String {
    if port == 22 { host.to_string() } else { format!("[{host}]:{port}") }
}

fn quiet(program: &str) -> Command {
    let mut c = Command::new(program);
    c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // no console window
    }
    c
}

fn host_is_known(host: &str, port: u16) -> bool {
    quiet("ssh-keygen").args(["-F", &known_name(host, port)]).output().is_ok_and(|o| o.status.success() && !o.stdout.is_empty())
}

fn scan_host(host: &str, port: u16) -> Result<Vec<String>, String> {
    // ssh itself, not ssh-keyscan: Windows' own ssh-keyscan cannot agree a key exchange with a newer OpenSSH
    // server. It writes the key it is shown into a scratch known_hosts file and signs in with nothing, so it
    // sends no key and no password; the sign-in failing is expected.
    let scratch = std::env::temp_dir().join(format!("castle-hostkey-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)));
    let _ = std::fs::write(&scratch, b"");
    let ran = quiet("ssh")
        .args(["-o", "BatchMode=yes", "-o", "ConnectTimeout=10", "-o", "StrictHostKeyChecking=accept-new", "-o", "HashKnownHosts=no"])
        .args(["-o", "PreferredAuthentications=none", "-o", "PubkeyAuthentication=no", "-o", "PasswordAuthentication=no", "-o", "KbdInteractiveAuthentication=no"])
        .arg("-o")
        .arg(format!("UserKnownHostsFile={}", scratch.display()))
        .args(["-o", "GlobalKnownHostsFile=none", "-p", &port.to_string(), &format!("castle-probe@{host}"), "exit"])
        .output();
    let written = std::fs::read_to_string(&scratch).unwrap_or_default();
    let _ = std::fs::remove_file(&scratch);
    if ran.is_err() {
        return Err("Castle could not start ssh. Install the OpenSSH client on this computer, then try again.".into());
    }
    let lines: Vec<String> = written.lines().map(str::trim).filter(|l| !l.starts_with('#') && fingerprint(l).is_some()).map(str::to_string).collect();
    if lines.is_empty() {
        return Err(format!("Castle could not read {host}'s SSH key. Check the address and the port, and that its SSH server runs."));
    }
    Ok(lines)
}

fn trust_keys(lines: &[String]) -> Result<(), String> {
    // ssh reads known_hosts from the home folder: USERPROFILE on Windows, HOME on macOS and Linux
    let home = if cfg!(windows) { std::env::var_os("USERPROFILE") } else { std::env::var_os("HOME") };
    let home = home.ok_or("Castle could not find your home folder.")?;
    let folder = std::path::PathBuf::from(home).join(".ssh");
    std::fs::create_dir_all(&folder).map_err(|_| "Castle could not write your known_hosts file.".to_string())?;
    let file = folder.join("known_hosts");
    let needs_break = std::fs::read(&file).map(|b| !b.is_empty() && !b.ends_with(b"\n")).unwrap_or(false);
    let mut out = std::fs::OpenOptions::new().create(true).append(true).open(&file).map_err(|_| "Castle could not write your known_hosts file.".to_string())?;
    let text = format!("{}{}\n", if needs_break { "\n" } else { "" }, lines.join("\n"));
    out.write_all(text.as_bytes()).map_err(|_| "Castle could not write your known_hosts file.".to_string())
}

/// Before setting up: the computer's SSH key, for the member to check before Castle trusts it.
#[tauri::command]
pub async fn command_node_host_key(address: String, user: String, port: u16) -> Result<HostKeys, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (_, host) = clean_target(&user, &address)?;
        if host_is_known(&host, port) {
            return Ok(HostKeys { known: true, keys: Vec::new(), lines: Vec::new() });
        }
        let lines = scan_host(&host, port)?;
        let keys = lines.iter().filter_map(|l| fingerprint(l)).collect();
        Ok(HostKeys { known: false, keys, lines })
    })
    .await
    .map_err(|_| "The check stopped unexpectedly.".to_string())?
}

/// Sets a node up on another computer over SSH and adds it to COMMAND. -> the new node
#[tauri::command]
pub async fn command_node_setup(app: AppHandle, request: SetupRequest) -> Result<crate::nodes::NodeView, String> {
    tauri::async_runtime::spawn_blocking(move || setup_blocking(&app, request))
        .await
        .map_err(|_| "The setup stopped unexpectedly.".to_string())?
}

// ---------- updating the tools on a Linux node ----------

/// The event the page hears while the tools are updated: { step }.
pub const UPDATE_EVENT: &str = "castle://node-update";

/// No Debug: it carries the password the member typed.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRequest {
    /// The node in COMMAND; its address is the computer's.
    pub id: String,
    pub user: String,
    #[serde(default = "ssh_port")]
    pub port: u16,
    /// The password the member types: sudo's, when the user is not root. Kept nowhere.
    #[serde(default)]
    pub password: Option<String>,
}

/// One tool after the update: before and after are its own `--version` words.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolUpdate {
    pub tool: String,
    pub before: String,
    pub after: String,
    /// apt, npm, or the words for why it was left as it is
    pub how: String,
}

/// The script run with root: each CLI the node knows, updated the way it was installed. apt packages
/// with `--only-upgrade` (never a new package), npm globals with npm; anything else is left and said so.
/// One `TOOL=name|before|after|how` line per tool found.
pub fn tools_script() -> String {
    r#"set -u
export DEBIAN_FRONTEND=noninteractive
updated_lists=no
ver() { "$1" --version 2>/dev/null | head -n 1 | tr '|' '/' ; }
for t in claude codex agy grok; do
  p=$(command -v "$t" 2>/dev/null) || continue
  real=$(readlink -f "$p")
  before=$(ver "$p")
  how=""
  if pkg=$(dpkg -S "$real" 2>/dev/null | head -n 1 | cut -d: -f1) && [ -n "$pkg" ]; then
    if [ "$updated_lists" = no ]; then apt-get update -qq >/dev/null 2>&1; updated_lists=yes; fi
    if apt-get install -y -qq --only-upgrade "$pkg" >/dev/null 2>&1; then how="apt $pkg"; else how="apt $pkg could not be updated"; fi
  elif command -v npm >/dev/null 2>&1 && root=$(npm root -g 2>/dev/null) && case "$real" in "$root"/*) true;; *) false;; esac; then
    name=$(printf '%s' "${real#"$root"/}" | awk -F/ '{ if ($1 ~ /^@/) print $1 "/" $2; else print $1 }')
    if npm install -g --silent "$name@latest" >/dev/null 2>&1; then how="npm $name"; else how="npm $name could not be updated"; fi
  else
    how="installed by its own installer: it updates itself"
  fi
  echo "TOOL=$t|$before|$(ver "$p")|$how"
done
echo "DONE=1"
"#
    .to_string()
}

/// The tools from the script's answer. Pure.
pub fn read_tools(out: &str) -> Result<Vec<ToolUpdate>, String> {
    if let Some(error) = out.lines().find_map(|l| l.strip_prefix("ERROR=")) {
        return Err(error.trim().to_string());
    }
    if !out.lines().any(|l| l.trim() == "DONE=1") {
        return Err("The update stopped before it finished.".into());
    }
    Ok(out
        .lines()
        .filter_map(|l| l.strip_prefix("TOOL="))
        .filter_map(|rest| {
            let parts: Vec<&str> = rest.splitn(4, '|').map(str::trim).collect();
            (parts.len() == 4).then(|| ToolUpdate { tool: parts[0].into(), before: parts[1].into(), after: parts[2].into(), how: parts[3].into() })
        })
        .collect())
}

/// The computer a node's address names, for SSH. Pure.
pub fn host_of(url: &str) -> Result<String, String> {
    let parsed = reqwest::Url::parse(url).map_err(|_| "That node's address cannot be read.".to_string())?;
    let host = parsed.host_str().ok_or("That node's address names no computer.")?;
    Ok(host.trim_start_matches('[').trim_end_matches(']').to_string())
}

fn update_blocking(app: &AppHandle, request: UpdateRequest) -> Result<Vec<ToolUpdate>, String> {
    let node = crate::nodes::find(&request.id)?;
    let host = host_of(&node.url)?;
    let (user, host) = clean_target(&request.user, &host)?;
    if let Ok(ip) = resolve(&host, request.port) {
        if reach_of(ip) == Reach::Loopback {
            return Err("That node is this computer: update its tools here.".into());
        }
    }
    let ssh = Ssh { user, host: host.clone(), port: request.port };
    let say = |words: &str| {
        let _ = app.emit(UPDATE_EVENT, serde_json::json!({ "step": words }));
    };
    say("Signing in over SSH");
    let probe = ssh.run("uname -s; id -u", b"")?;
    let mut lines = probe.lines();
    if lines.next().map(str::trim) != Some("Linux") {
        return Err(format!("{host} is not a Linux computer. Update tools works on Linux nodes for now."));
    }
    let root = lines.next().map(str::trim) == Some("0");
    say("Updating the tools");
    let folder = ssh.run("umask 077; d=$(mktemp -d) && cat > \"$d/update.sh\" && echo \"$d\"", tools_script().as_bytes())?.trim().to_string();
    if !folder.starts_with('/') || folder.contains(char::is_whitespace) || folder.contains('\'') {
        return Err("The other computer gave Castle no folder to copy into.".into());
    }
    let remote = format!("sh '{folder}/update.sh'; rc=$?; rm -rf '{folder}'; exit $rc");
    let answer = if root {
        ssh.run(&remote, b"")?
    } else {
        let mut input = request.password.unwrap_or_default().into_bytes();
        input.push(b'\n');
        let ran = ssh.run(&format!("sudo -S -p '' sh -c \"sh '{folder}/update.sh'\"; rc=$?; rm -rf '{folder}'; exit $rc"), &input);
        input.iter_mut().for_each(|b| *b = 0);
        ran?
    };
    read_tools(&answer)
}

/// Updates the CLIs on a Linux node over SSH, the way each was installed. -> each tool, before and after
#[tauri::command]
pub async fn command_node_update_tools(app: AppHandle, request: UpdateRequest) -> Result<Vec<ToolUpdate>, String> {
    tauri::async_runtime::spawn_blocking(move || update_blocking(&app, request))
        .await
        .map_err(|_| "The update stopped unexpectedly.".to_string())?
}

#[cfg(test)]
mod tests {

    #[test]
    fn the_hosts_key_is_shown_as_ssh_keygen_shows_it() {
        let line = "100.64.1.2 ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
        let key = fingerprint(line).unwrap();
        assert_eq!(key.kind, "ssh-ed25519");
        assert!(key.fingerprint.starts_with("SHA256:") && !key.fingerprint.ends_with('='));
        assert_eq!(fingerprint("host ssh-ed25519 not-base64!"), None);
        assert_eq!(fingerprint("only-two words"), None);
    }

    #[test]
    fn a_confirmed_key_must_be_the_same_set_when_castle_looks_again() {
        let a = vec!["h ssh-ed25519 AAAA".to_string(), "h ecdsa-sha2-nistp256 BBBB".to_string()];
        let b = vec!["h  ecdsa-sha2-nistp256 BBBB ".to_string(), "h ssh-ed25519 AAAA".to_string()];
        assert!(same_keys(&a, &b), "order and spacing do not matter");
        assert!(!same_keys(&a, &["h ssh-ed25519 AAAA".to_string()]), "a missing key is a different set");
        assert!(!same_keys(&[], &[]), "nothing confirmed is never the same");
        assert_eq!(known_name("100.64.1.2", 22), "100.64.1.2");
        assert_eq!(known_name("100.64.1.2", 2222), "[100.64.1.2]:2222");
    }

    use super::*;

    #[test]
    fn the_network_decides_whether_the_member_must_say_it_is_theirs() {
        assert_eq!(reach_of("100.64.0.7".parse().unwrap()), Reach::Tailscale);
        assert_eq!(reach_of("100.127.255.1".parse().unwrap()), Reach::Tailscale);
        assert_eq!(reach_of("100.128.0.1".parse().unwrap()), Reach::Other);
        assert_eq!(reach_of("192.168.1.20".parse().unwrap()), Reach::Other);
        assert_eq!(reach_of("127.0.0.1".parse().unwrap()), Reach::Loopback);
        assert_eq!(reach_of("::1".parse().unwrap()), Reach::Loopback);
    }

    #[test]
    fn only_plain_users_and_addresses_reach_ssh() {
        assert_eq!(clean_target(" ash ", "my-server").unwrap(), ("ash".into(), "my-server".into()));
        assert!(clean_target("ash", "100.64.0.7").is_ok());
        assert!(clean_target("-oProxyCommand=x", "h").is_err(), "an option is not a user");
        assert!(clean_target("ash", "-oProxyCommand=x").is_err(), "an option is not a host");
        assert!(clean_target("ash", "h;rm").is_err());
        assert!(clean_target("a b", "h").is_err());
        assert!(clean_target("", "h").is_err());
    }

    #[test]
    fn a_rig_name_is_unique_and_safe_in_a_shell() {
        assert_eq!(rig_name("DESKTOP-ABC1", "1765950000"), "castle-desktop-abc1-1765950000");
        assert_eq!(rig_name("my pc; rm", "1"), "castle-mypcrm-1");
        assert_eq!(rig_name("", "1"), "castle-castle-1");
        // a node takes rig names of at most 40 characters: "castle-" + 22 + "-" + a 10-digit time
        assert_eq!(rig_name(&"W".repeat(60), "1765950000").len(), 40);
    }

    #[test]
    fn the_script_carries_the_address_the_rig_and_the_unit() {
        let s = linux_script("100.64.0.7".parse().unwrap(), false, "castle-pc-1");
        assert!(s.contains(r#""http://127.0.0.1:%s;http://%s:%s""#) && s.contains(r#""$port" "100.64.0.7" "$port" "false""#));
        assert!(s.contains("rig add castle-pc-1 --approver"));
        assert!(s.contains("ExecStart=/opt/castle-node/castle-node serve\n") && !s.contains('\r'));
        assert!(s.contains("\nCASTLE_UNIT\n"), "the unit's end marker stands on its own line");
        assert!(!s.contains("sudoers"), "the node's user gets no sudo");
        assert!(linux_script("192.168.1.20".parse().unwrap(), true, "r").contains(r#""192.168.1.20" "$port" "true""#));
        assert!(linux_script("fd00::7".parse().unwrap(), true, "r").contains("[fd00::7]"));
    }

    /// Writes the script to CASTLE_SETUP_SCRIPT_OUT, for a walk in a throwaway Linux container.
    #[test]
    #[ignore]
    fn write_the_script_for_a_walk() {
        let out = std::env::var("CASTLE_SETUP_SCRIPT_OUT").expect("CASTLE_SETUP_SCRIPT_OUT");
        std::fs::write(out, linux_script("100.64.0.7".parse().unwrap(), false, "castle-walk-1")).unwrap();
    }

    #[test]
    fn the_answer_gives_port_and_key_or_the_scripts_own_words() {
        let key = "A".repeat(43);
        assert_eq!(read_answer(&format!("noise\nPORT=5188\nKEY={key}\n")).unwrap(), (5188, key.clone()));
        assert_eq!(read_answer("ERROR=No free port between 5187 and 5299.\n").unwrap_err(), "No free port between 5187 and 5299.");
        assert!(read_answer("PORT=5188\nKEY=\n").is_err());
        assert!(read_answer("PORT=x\nKEY=abc\n").is_err());
    }

    #[test]
    fn ssh_failures_come_in_words_a_member_can_act_on() {
        assert!(ssh_words("ash@h: Permission denied (publickey).", "h").contains("authorized_keys"));
        assert!(ssh_words("ssh: connect to host h port 22: Connection timed out", "h").contains("could not reach"));
        assert!(ssh_words("Sorry, try again.\nsudo: 1 incorrect password attempt", "h").contains("sudo refused"));
        assert!(ssh_words("ash is not in the sudoers file.", "h").contains("may not use sudo"));
        assert!(ssh_words("@@@ WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED! @@@", "h").contains("known_hosts"));
        assert_eq!(ssh_words("odd\nlast words\n", "h"), "The setup on h stopped: last words");
    }
    #[test]
    fn the_update_says_each_tool_before_and_after() {
        let out = "TOOL=claude|2.1.329 (Claude Code)|2.1.350 (Claude Code)|apt claude-code\nTOOL=codex|codex 0.9|codex 0.9|npm @openai/codex\nDONE=1\n";
        let tools = read_tools(out).unwrap();
        assert_eq!(tools.len(), 2);
        assert_eq!(tools[0], ToolUpdate { tool: "claude".into(), before: "2.1.329 (Claude Code)".into(), after: "2.1.350 (Claude Code)".into(), how: "apt claude-code".into() });
        assert!(read_tools("TOOL=claude|a|b|apt x\n").unwrap_err().contains("before it finished"));
        assert_eq!(read_tools("DONE=1\n").unwrap(), vec![]);
        let script = tools_script();
        assert!(script.contains("--only-upgrade") && script.contains("echo \"DONE=1\""));
        assert!(!script.contains('\r'));
        assert_eq!(host_of("http://100.64.0.7:5188").unwrap(), "100.64.0.7");
        assert_eq!(host_of("http://[fd7a::1]:5188").unwrap(), "fd7a::1");
    }

}
