//! `castle-node autostart on|off|status` (Windows): the node starts when this user signs in, through a task in
//! Task Scheduler that anyone can see and switch off there. No admin rights: Windows lets a user make a task
//! whose trigger is their own sign-in (a trigger for every user's sign-in needs admin). The task runs the
//! windowless `castle-node-agent.exe`, with this user's normal rights, never elevated.

use std::path::Path;

/// The task's name: one per user, so two people on one computer each keep their own. Pure.
pub fn task_name(user: &str) -> String {
    let short = user.rsplit('\\').next().unwrap_or(user);
    format!("Castle node ({short})")
}

fn xml_text(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

/// The task as Task Scheduler's XML: at this user's sign-in, run the agent, one copy at a time, no time limit,
/// on battery too, and started again if it stops with an error. Pure.
pub fn task_xml(user: &str, agent: &Path, data: Option<&Path>) -> String {
    let user = xml_text(user);
    let command = xml_text(&agent.display().to_string());
    let arguments = data.map(|d| format!("<Arguments>--data \"{}\"</Arguments>", xml_text(&d.display().to_string()))).unwrap_or_default();
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Author>Castle node</Author><Description>Starts the Castle node when you sign in, so your Castle can reach this computer. Made by castle-node autostart on; castle-node autostart off removes it.</Description></RegistrationInfo>
  <Triggers><LogonTrigger><Enabled>true</Enabled><UserId>{user}</UserId></LogonTrigger></Triggers>
  <Principals><Principal id="Author"><UserId>{user}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal></Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <RestartOnFailure><Interval>PT1M</Interval><Count>3</Count></RestartOnFailure>
    <Enabled>true</Enabled>
  </Settings>
  <Actions Context="Author"><Exec><Command>{command}</Command>{arguments}</Exec></Actions>
</Task>
"#
    )
}

/// This user as Task Scheduler names them: DOMAIN\name.
#[cfg(windows)]
pub fn this_user() -> Result<String, String> {
    let name = std::env::var("USERNAME").map_err(|_| "Windows did not say who is signed in.".to_string())?;
    Ok(match std::env::var("USERDOMAIN") {
        Ok(domain) if !domain.is_empty() => format!("{domain}\\{name}"),
        _ => name,
    })
}

#[cfg(windows)]
fn schtasks(args: &[&str]) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    let out = std::process::Command::new("schtasks").args(args).creation_flags(0x0800_0000).output().map_err(|e| format!("Task Scheduler could not be asked: {e}"))?;
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() {
        Ok(said)
    } else {
        let why = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if why.is_empty() { said.trim().to_string() } else { why })
    }
}

/// Makes (or replaces) the task for this user.
#[cfg(windows)]
pub fn on(agent: &Path, data: Option<&Path>) -> Result<String, String> {
    if !agent.exists() {
        return Err(format!("{} is not there; install Castle node again.", agent.display()));
    }
    let user = this_user()?;
    let name = task_name(&user);
    let file = std::env::temp_dir().join(format!("castle-node-task-{}.xml", std::process::id()));
    // schtasks reads the XML as UTF-16, as Task Scheduler writes it
    let mut bytes = vec![0xFF, 0xFE];
    for unit in task_xml(&user, agent, data).encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    std::fs::write(&file, bytes).map_err(|e| format!("The task could not be written: {e}"))?;
    let made = schtasks(&["/Create", "/TN", &name, "/XML", &file.display().to_string(), "/F"]);
    let _ = std::fs::remove_file(&file);
    made.map(|_| name).map_err(|e| format!("Task Scheduler refused the task: {e}"))
}

/// Removes this user's task. Not there is fine.
#[cfg(windows)]
pub fn off() -> Result<bool, String> {
    let name = task_name(&this_user()?);
    if schtasks(&["/Query", "/TN", &name]).is_err() {
        return Ok(false);
    }
    schtasks(&["/Delete", "/TN", &name, "/F"]).map(|_| true).map_err(|e| format!("Task Scheduler did not remove the task: {e}"))
}

/// Whether this user's task is there.
#[cfg(windows)]
pub fn status() -> Result<Option<String>, String> {
    let name = task_name(&this_user()?);
    Ok(schtasks(&["/Query", "/TN", &name]).ok().map(|_| name))
}

#[cfg(not(windows))]
const NOT_HERE: &str = "`autostart` is for Windows. On Linux the node is a systemd service that starts with the computer.";
#[cfg(not(windows))]
pub fn on(_agent: &Path, _data: Option<&Path>) -> Result<String, String> {
    Err(NOT_HERE.into())
}
#[cfg(not(windows))]
pub fn off() -> Result<bool, String> {
    Err(NOT_HERE.into())
}
#[cfg(not(windows))]
pub fn status() -> Result<Option<String>, String> {
    Err(NOT_HERE.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_user_has_their_own_task() {
        assert_eq!(task_name(r"DESKTOP-1\member"), "Castle node (member)");
        assert_eq!(task_name("kiyo"), "Castle node (kiyo)");
    }

    #[test]
    fn the_task_starts_the_agent_at_this_users_sign_in_with_normal_rights() {
        let xml = task_xml(r"PC\a&b", Path::new(r"C:\Users\a&b\AppData\Local\Programs\Castle node\castle-node-agent.exe"), None);
        assert!(xml.contains(r"<LogonTrigger><Enabled>true</Enabled><UserId>PC\a&amp;b</UserId></LogonTrigger>"), "only this user's sign-in");
        assert!(xml.contains("<RunLevel>LeastPrivilege</RunLevel>"), "never elevated");
        assert!(xml.contains(r"<Command>C:\Users\a&amp;b\AppData\Local\Programs\Castle node\castle-node-agent.exe</Command>"));
        assert!(!xml.contains("<Arguments>"), "the usual data folder needs no words");
        let with = task_xml("u", Path::new("agent.exe"), Some(Path::new(r"D:\nodes\one")));
        assert!(with.contains(r#"<Arguments>--data "D:\nodes\one"</Arguments>"#));
    }
}
