//! The node's settings: `node.json` in the data folder, with the same names as the contract's settings
//! (camelCase). A missing file means every default.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// When set, this environment variable is the data folder, for the server and for every command.
pub const DATA_FOLDER_VARIABLE: &str = "CASTLE_NODE_DATA";
pub const DEFAULT_URLS: &str = "http://127.0.0.1:5187";

#[derive(Clone, Debug, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NodeOptions {
    /// Holds node.db, node.json and projects.json. Never read from node.json itself.
    #[serde(skip)]
    pub data_folder: PathBuf,
    /// Address(es) to listen on, semicolon separated. Loopback by default.
    pub urls: String,
    /// When true, `urls` may name any address. Off by default: the key travels in plain HTTP.
    pub allow_lan_bind: bool,
    /// Host header values answered besides loopback and the hosts of `urls`.
    pub allowed_hosts: Vec<String>,
    /// SHA-256 hex of each accepted rig key. The keys themselves are never stored.
    pub rig_key_hashes: Vec<String>,
    /// When true, the rigs of `rig_key_hashes` are approvers.
    pub config_rigs_approve: bool,
    /// The tool a project runs when it names none: claude, codex, agy (gemini) or grok. Claude Code when unset.
    pub default_cli: Option<String>,
    /// How freely a session may act when the start names no mode: manual, auto or bypass. Auto when unset.
    pub permission_mode: Option<String>,
    /// The most sessions that may run at once.
    pub max_sessions: i64,
    /// The memory files a session wakes with when its project names none.
    pub wake_files: Vec<String>,
    /// When false every /update route answers 403.
    pub allow_updates: bool,
    /// A Castle theme folder (theme.json and its wallpaper) for the page to wear; None: the page's own themes.
    pub theme_folder: Option<PathBuf>,
    /// Castle's settings folder on this machine: the page follows the theme Castle has chosen (when it is on disk).
    pub castle_folder: Option<PathBuf>,
    /// How long a rig check that passed is trusted on an open stream connection (4.6). Not in node.json.
    #[serde(skip, default = "rig_trust")]
    pub rig_trust: std::time::Duration,
}

fn rig_trust() -> std::time::Duration {
    std::time::Duration::from_secs(30)
}

impl Default for NodeOptions {
    fn default() -> Self {
        NodeOptions {
            data_folder: default_data_folder(),
            urls: DEFAULT_URLS.to_string(),
            allow_lan_bind: false,
            allowed_hosts: Vec::new(),
            rig_key_hashes: Vec::new(),
            config_rigs_approve: false,
            default_cli: None,
            permission_mode: None,
            max_sessions: 6,
            wake_files: Vec::new(),
            allow_updates: false,
            theme_folder: None,
            castle_folder: None,
            rig_trust: rig_trust(),
        }
    }
}

/// Its own folder, so it never shares a database with another program.
pub fn default_data_folder() -> PathBuf {
    if cfg!(windows) {
        let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
        return base.join("CastleNode");
    }
    if let Some(x) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(x).join("castle-node");
    }
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    home.join(".local").join("share").join("castle-node")
}

impl NodeOptions {
    /// The settings for a data folder: `given` (the command line) wins, then the variable, then the default.
    pub fn load(given: Option<&Path>) -> Result<NodeOptions, String> {
        let folder = match given {
            Some(p) => p.to_path_buf(),
            None => match std::env::var(DATA_FOLDER_VARIABLE) {
                Ok(v) if !v.trim().is_empty() => PathBuf::from(v.trim()),
                _ => default_data_folder(),
            },
        };
        let folder = std::path::absolute(&folder).unwrap_or(folder);
        let file = folder.join("node.json");
        let mut options = match std::fs::read_to_string(&file) {
            Ok(text) => serde_json::from_str::<NodeOptions>(&text).map_err(|e| {
                format!("node.json could not be read: it is not valid. The fault is at line {}, column {}.", e.line(), e.column())
            })?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => NodeOptions::default(),
            Err(e) => return Err(format!("node.json could not be read: {e}")),
        };
        options.data_folder = folder;
        Ok(options)
    }

    pub fn database_path(&self) -> PathBuf {
        self.data_folder.join("node.db")
    }

    pub fn projects_path(&self) -> PathBuf {
        self.data_folder.join("projects.json")
    }

    /// A value below 1 counts as 1 (contract 3).
    pub fn session_cap(&self) -> i64 {
        self.max_sessions.max(1)
    }

    /// The host part of every address in `urls`, lower case, for the host check. `*` and `+` do not count.
    pub fn url_hosts(&self) -> Vec<String> {
        self.urls
            .split(';')
            .filter_map(|u| split_url(u.trim()))
            .map(|(host, _)| host)
            .filter(|h| h != "*" && h != "+")
            .collect()
    }

    /// Where to listen. Refuses an address that is neither loopback nor inside 100.64.0.0/10 unless `allowLanBind` is true.
    pub fn listen_addresses(&self) -> Result<Vec<SocketAddr>, String> {
        let mut out = Vec::new();
        for raw in self.urls.split(';').map(str::trim).filter(|u| !u.is_empty()) {
            let (host, port) = split_url(raw).ok_or_else(|| format!("`{raw}` is not an address this node can listen on. Write http://<ip>:<port>."))?;
            let ip: IpAddr = if host == "localhost" {
                IpAddr::V4(Ipv4Addr::LOCALHOST)
            } else {
                host.parse().map_err(|_| format!("`{raw}` must name an IP address or localhost."))?
            };
            if !self.allow_lan_bind && !is_private_enough(ip) {
                return Err(format!(
                    "`{raw}` is neither loopback nor a Tailscale address (100.64.0.0/10), so the node will not listen there. \
                     The key travels in plain HTTP. Set allowLanBind to true in node.json if that is what you mean."
                ));
            }
            out.push(SocketAddr::new(ip, port));
        }
        if out.is_empty() {
            return Err("No address to listen on: `urls` is empty.".to_string());
        }
        Ok(out)
    }
}

/// Loopback, or inside 100.64.0.0/10 (the range Tailscale gives out).
pub fn is_private_enough(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_loopback() || (v4.octets()[0] == 100 && (v4.octets()[1] & 0b1100_0000) == 64),
        IpAddr::V6(v6) => v6.is_loopback(),
    }
}

/// `http://host:port` to (host in lower case without brackets, port). Only http.
fn split_url(url: &str) -> Option<(String, u16)> {
    let rest = url.strip_prefix("http://").or_else(|| url.strip_prefix("HTTP://"))?;
    let rest = rest.split('/').next()?;
    let (host, port) = if let Some(inner) = rest.strip_prefix('[') {
        let (h, after) = inner.split_once(']')?;
        (h, after.strip_prefix(':'))
    } else {
        match rest.rsplit_once(':') {
            Some((h, p)) => (h, Some(p)),
            None => (rest, None),
        }
    };
    let port = match port {
        Some(p) => p.parse().ok()?,
        None => 80,
    };
    if host.is_empty() {
        return None;
    }
    Some((host.to_ascii_lowercase(), port))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_urls(urls: &str) -> NodeOptions {
        NodeOptions { urls: urls.to_string(), ..NodeOptions::default() }
    }

    #[test]
    fn loopback_and_tailscale_may_be_listened_on() {
        assert_eq!(with_urls("http://127.0.0.1:5187").listen_addresses().unwrap().len(), 1);
        assert_eq!(with_urls("http://localhost:5187;http://100.64.0.7:5187").listen_addresses().unwrap().len(), 2);
        assert!(with_urls("http://100.127.255.254:1").listen_addresses().is_ok());
    }

    #[test]
    fn a_lan_or_open_address_is_refused_unless_allowed() {
        for bad in ["http://0.0.0.0:5187", "http://192.168.0.10:5187", "http://100.128.0.1:5187", "http://100.63.0.1:5187"] {
            assert!(with_urls(bad).listen_addresses().unwrap_err().contains("neither loopback nor a Tailscale address"), "{bad}");
        }
        let mut open = with_urls("http://0.0.0.0:5187");
        open.allow_lan_bind = true;
        assert!(open.listen_addresses().is_ok());
    }

    #[test]
    fn url_hosts_leave_out_the_wildcards() {
        let o = with_urls("http://*:5187;http://100.64.0.7:5187;http://[::1]:5187;http://+:1");
        assert_eq!(o.url_hosts(), vec!["100.64.0.7".to_string(), "::1".to_string()]);
    }

    #[test]
    fn node_json_uses_the_contracts_names() {
        let o: NodeOptions = serde_json::from_str(r#"{"urls":"http://100.64.0.7:5187","allowedHosts":["box"],"maxSessions":2,"rigKeyHashes":["ab"]}"#).unwrap();
        assert_eq!((o.urls.as_str(), o.allowed_hosts.len(), o.max_sessions, o.rig_key_hashes.len()), ("http://100.64.0.7:5187", 1, 2, 1));
        assert!(!o.allow_lan_bind && !o.allow_updates && !o.config_rigs_approve);
    }

    #[test]
    fn a_cap_below_one_counts_as_one() {
        let mut o = NodeOptions::default();
        o.max_sessions = 0;
        assert_eq!(o.session_cap(), 1);
    }
}
