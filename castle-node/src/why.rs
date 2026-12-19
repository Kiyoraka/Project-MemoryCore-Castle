//! Why is this program running? Mei's Sojō 遡上 asks it upstream: from the program back through the programs
//! that started it, with the Windows service it belongs to (and for IIS, its app pool) or on Linux its systemd
//! unit. Read only: nothing here stops or changes a program. The full command line is never given, because
//! command lines carry passwords; for IIS only the pool's name is taken from it.

use serde::Serialize;
use std::collections::HashMap;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

#[derive(Clone, Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Link {
    pub pid: u32,
    pub name: String,
    /// The Windows services this program carries, or its systemd unit on Linux.
    pub service: Option<String>,
}

#[derive(Clone, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Why {
    pub pid: u32,
    pub name: String,
    pub exe: Option<String>,
    pub started_utc: Option<String>,
    pub memory_bytes: u64,
    /// Windows services (or the Linux systemd unit) this program belongs to.
    pub service: Option<String>,
    /// For an IIS worker (w3wp.exe): its app pool, when this node may read it.
    pub iis_pool: Option<String>,
    /// The programs that started it, nearest first, up to the first program of the system.
    pub chain: Vec<Link>,
    /// The program that started the last one in the chain has ended (so the chain stops early).
    pub parent_ended: bool,
    /// A plain sentence that sums it up.
    pub summary: String,
}

/// Why `pid` is running, or `None` when there is no such program.
pub fn why(pid: u32) -> Option<Why> {
    let mut system = System::new().ok()?;
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_memory().with_exe(UpdateKind::OnlyIfNotSet).with_cmd(UpdateKind::OnlyIfNotSet).without_tasks(),
    );
    let processes = system.processes();
    let me = processes.get(&Pid::from_u32(pid))?;
    let services = services();
    let service_of = |p: u32| services.get(&p).cloned().or_else(|| systemd_unit(p));
    let name = me.name().to_string_lossy().to_string();

    let mut chain = Vec::new();
    let mut parent_ended = false;
    let mut at = me.parent();
    let mut seen = vec![pid];
    while let Some(parent) = at {
        let id = parent.as_u32();
        if seen.contains(&id) || chain.len() >= 32 {
            break; // a loop, or deeper than any real chain
        }
        seen.push(id);
        match processes.get(&parent) {
            Some(p) => {
                chain.push(Link { pid: id, name: p.name().to_string_lossy().to_string(), service: service_of(id) });
                at = p.parent();
            }
            None => {
                // Windows keeps the number of a parent that has ended; the program it named is gone
                parent_ended = id != 0;
                break;
            }
        }
    }

    let iis_pool = if name.eq_ignore_ascii_case("w3wp.exe") {
        let cmd: Vec<String> = me.cmd().iter().map(|a| a.to_string_lossy().to_string()).collect();
        Some(iis_pool(&cmd).unwrap_or_else(|| "unknown (reading it needs administrator)".into()))
    } else {
        None
    };
    let service = service_of(pid);
    let started_utc = (me.start_time() > 0)
        .then(|| time::OffsetDateTime::from_unix_timestamp(me.start_time() as i64).ok())
        .flatten()
        .map(crate::clock::offset_form);
    let summary = summary(&name, service.as_deref(), iis_pool.as_deref(), &chain, parent_ended);
    Some(Why {
        pid,
        name,
        exe: me.exe().map(|e| e.display().to_string()),
        started_utc,
        memory_bytes: me.memory(),
        service,
        iis_pool,
        chain,
        parent_ended,
        summary,
    })
}

/// One sentence, the way Sojō answers.
pub fn summary(name: &str, service: Option<&str>, pool: Option<&str>, chain: &[Link], parent_ended: bool) -> String {
    let mut text = match (pool, service) {
        (Some(pool), _) => format!("{name} is an IIS worker for the app pool {pool}"),
        (None, Some(service)) => format!("{name} runs the service {service}"),
        (None, None) => match chain.first() {
            Some(parent) => format!("{name} was started by {}", parent.name),
            None => format!("{name} has no program above it"),
        },
    };
    // the whole chain is in `chain`; the sentence keeps to who is directly responsible
    if parent_ended {
        text.push_str("; the program that started it has since ended");
    }
    text.push('.');
    text
}

// ---- services: Windows ------------------------------------------------------------------------------------------

fn services() -> HashMap<u32, String> {
    if !cfg!(windows) {
        return HashMap::new();
    }
    let mut command = std::process::Command::new("tasklist");
    command.args(["/svc", "/fo", "csv", "/nh"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    match command.output() {
        Ok(out) if out.status.success() => parse_tasklist_services(&String::from_utf8_lossy(&out.stdout)),
        _ => HashMap::new(),
    }
}

/// `tasklist /svc /fo csv /nh`: `"name","pid","Service1,Service2"` a line, `N/A` when it carries none.
pub fn parse_tasklist_services(out: &str) -> HashMap<u32, String> {
    let mut map = HashMap::new();
    for line in out.lines() {
        let fields: Vec<&str> = line.split("\",\"").map(|f| f.trim_matches(|c| c == '"' || c == '\r')).collect();
        if fields.len() < 3 {
            continue;
        }
        let (Ok(pid), services) = (fields[1].parse::<u32>(), fields[2]) else { continue };
        if !services.is_empty() && services != "N/A" {
            map.insert(pid, services.replace(',', ", "));
        }
    }
    map
}

/// `w3wp.exe -ap "Pool Name" ...`: the pool's name, and nothing else of the command line.
pub fn iis_pool(cmd: &[String]) -> Option<String> {
    let at = cmd.iter().position(|a| a.eq_ignore_ascii_case("-ap"))?;
    cmd.get(at + 1).map(|p| p.trim_matches('"').to_string()).filter(|p| !p.is_empty())
}

// ---- services: Linux --------------------------------------------------------------------------------------------

fn systemd_unit(pid: u32) -> Option<String> {
    if cfg!(windows) {
        return None;
    }
    unit_from_cgroup(&std::fs::read_to_string(format!("/proc/{pid}/cgroup")).ok()?)
}

/// `/proc/<pid>/cgroup`, e.g. `0::/system.slice/nginx.service`: the systemd unit, when the program is in a service.
pub fn unit_from_cgroup(text: &str) -> Option<String> {
    let path = text.lines().find_map(|l| l.strip_prefix("0::")).or_else(|| text.lines().find_map(|l| l.splitn(3, ':').nth(2)))?;
    path.split('/').rev().find(|part| part.ends_with(".service")).map(|s| s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tasklist_gives_each_programs_services() {
        let out = "\"System Idle Process\",\"0\",\"N/A\"\r\n\"svchost.exe\",\"1234\",\"Dnscache,LanmanWorkstation\"\r\n\"w3wp.exe\",\"8124\",\"N/A\"\r\n\"sshd.exe\",\"77\",\"sshd\"\r\n";
        let got = parse_tasklist_services(out);
        assert_eq!(got.get(&1234).map(String::as_str), Some("Dnscache, LanmanWorkstation"));
        assert_eq!(got.get(&77).map(String::as_str), Some("sshd"));
        assert!(!got.contains_key(&8124) && !got.contains_key(&0));
    }

    #[test]
    fn only_the_pool_name_is_taken_from_a_command_line() {
        let cmd = |s: &[&str]| s.iter().map(|a| a.to_string()).collect::<Vec<_>>();
        assert_eq!(iis_pool(&cmd(&[r"c:\windows\system32\inetsrv\w3wp.exe", "-ap", "My Site Pool", "-v", "v4.0"])).as_deref(), Some("My Site Pool"));
        assert_eq!(iis_pool(&cmd(&["w3wp.exe"])), None);
    }

    #[test]
    fn a_linux_program_in_a_service_names_its_unit() {
        assert_eq!(unit_from_cgroup("0::/system.slice/meian-node.service\n").as_deref(), Some("meian-node.service"));
        assert_eq!(unit_from_cgroup("0::/user.slice/user-1000.slice/session-3.scope\n"), None);
        assert_eq!(unit_from_cgroup("12:pids:/system.slice/ssh.service\n").as_deref(), Some("ssh.service"));
    }

    #[test]
    fn the_summary_reads_like_sojo() {
        let link = |pid, name: &str| Link { pid, name: name.into(), service: None };
        let chain = vec![link(20, "svchost.exe"), link(4, "services.exe"), link(1, "wininit.exe")];
        assert_eq!(
            summary("w3wp.exe", None, Some("iDexPool"), &chain, false),
            "w3wp.exe is an IIS worker for the app pool iDexPool."
        );
        assert_eq!(summary("claude", None, None, &[link(3, "castle-node")], true), "claude was started by castle-node; the program that started it has since ended.");
        assert_eq!(summary("sshd", Some("ssh.service"), None, &[], false), "sshd runs the service ssh.service.");
    }

    #[test]
    fn this_very_program_can_be_explained() {
        let me = std::process::id();
        let answer = why(me).expect("this program is running");
        assert_eq!(answer.pid, me);
        assert!(!answer.name.is_empty() && answer.memory_bytes > 0);
        assert!(!answer.chain.is_empty() || answer.parent_ended, "a test is started by something");
        assert!(why(u32::MAX - 7).is_none());
        let text = serde_json::to_string(&answer).unwrap();
        assert!(!text.contains("--test-threads") && !text.contains("--nocapture"), "no command line in the answer");
    }
}
