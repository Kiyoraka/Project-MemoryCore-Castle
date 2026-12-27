//! A client edition takes the public Castle's place (docs/editions.md). The edition's installer
//! removes the public Castle and keeps its data (windows/edition-takeover.nsh); on the edition's
//! first start the setup offers to bring that Castle across: its settings, its keys, its database,
//! its models, its Node and its worlds. Small files are copied and the originals stay where they
//! were; the big folders are moved, so nothing is held twice. The member's memory folder is never
//! touched: the copied settings simply point at it.
//!
//! ```text
//!  %APPDATA%\com.memorycore.castle\*        copied into the edition's settings folder
//!  %APPDATA%\MemoryCore Castle\*            copied into %APPDATA%\<edition name>
//!  Windows Credential Manager, 13 keys      copied to the edition's keyring service
//!  %LOCALAPPDATA%\MemoryCore Castle\mariadb, models, node, worldsmith
//!                                           moved to %LOCALAPPDATA%\<edition name>
//! ```

// platform: windows-only - only a Windows edition brings the public Castle across; the rest is unused elsewhere
#![cfg_attr(not(windows), allow(dead_code))]

use crate::edition::{self, Edition};
use serde::Serialize;
use std::path::{Path, PathBuf};

/// The public Castle, whose place an edition takes.
const OLD: Edition = edition::PUBLIC;

/// The keyring accounts beside the ones Settings lists (key.rs KEYS): the ruler's seal and the
/// database's root password (key.rs), and the browser vault's key (vault.rs).
const HIDDEN_ACCOUNTS: [&str; 3] = ["ruler-seal", "db-root", "browser-vault"];

/// The folders under LocalAppData that move to the edition. The Sentinel's folder stays: its old
/// tasks still point at it until an administrator removes them.
const MOVED: [&str; 4] = ["mariadb", "models", "node", "worldsmith"];

/// Every keyring account the public Castle may hold. Pure.
pub fn accounts() -> Vec<&'static str> {
    crate::key::KEYS.iter().map(|(name, _)| *name).chain(HIDDEN_ACCOUNTS).collect()
}

/// Whether a file of the old settings or data folder stays behind: the account's answer (the
/// edition asks its own), the caches and the boot files Castle remakes, and half-written files.
/// `relative` is the path inside the folder. Pure.
pub fn skipped(relative: &Path) -> bool {
    let first = relative.components().next().map(|c| c.as_os_str().to_string_lossy().to_lowercase());
    if matches!(first.as_deref(), Some("cache") | Some("boot")) {
        return true;
    }
    if relative.components().count() == 1 && first.as_deref() == Some("entitlement.json") {
        return true;
    }
    relative.extension().is_some_and(|e| e.eq_ignore_ascii_case("partial"))
}

/// The old Castle's folders and the edition's, from the two AppData folders Windows names.
#[derive(Debug, Clone, PartialEq)]
pub struct Places {
    /// %APPDATA%\com.memorycore.castle
    pub old_config: PathBuf,
    /// the edition's settings folder (the one its settings.json lives in)
    pub new_config: PathBuf,
    /// %APPDATA%\MemoryCore Castle
    pub old_roaming: PathBuf,
    /// %APPDATA%\<edition name>
    pub new_roaming: PathBuf,
    /// %LOCALAPPDATA%\MemoryCore Castle
    pub old_local: PathBuf,
    /// %LOCALAPPDATA%\<edition name>
    pub new_local: PathBuf,
}

/// The folders, built from the environment's values. Pure.
pub fn places(appdata: &Path, local: &Path, new_config: &Path, edition: &Edition) -> Places {
    Places {
        old_config: appdata.join(OLD.identifier),
        new_config: new_config.to_path_buf(),
        old_roaming: appdata.join(OLD.data_folder()),
        new_roaming: appdata.join(edition.data_folder()),
        old_local: local.join(OLD.data_folder()),
        new_local: local.join(edition.data_folder()),
    }
}

impl Places {
    fn old_settings(&self) -> PathBuf {
        self.old_config.join("settings.json")
    }

    fn old_database(&self) -> PathBuf {
        self.old_local.join("mariadb")
    }
}

/// The port a my.ini names (its first `port=` line). Pure.
pub fn port_of(ini: &str) -> Option<u16> {
    ini.lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;
        (name.trim().eq_ignore_ascii_case("port")).then(|| value.trim().parse().ok()).flatten()
    })
}

/// Copies every file of `from` into `to` that is not skipped and not already there. settings.json
/// at the top may replace the edition's own when `replace_settings`. The originals stay. The
/// number copied and the notes for the ones that could not be.
pub fn copy_tree(from: &Path, to: &Path, replace_settings: bool) -> (usize, Vec<String>) {
    let mut copied = 0;
    let mut notes = Vec::new();
    let mut waiting = vec![from.to_path_buf()];
    while let Some(dir) = waiting.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(relative) = path.strip_prefix(from) else { continue };
            if skipped(relative) {
                continue;
            }
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() {
                waiting.push(path);
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            let target = to.join(relative);
            let is_settings = relative == Path::new("settings.json");
            if target.exists() && !(is_settings && replace_settings) {
                continue;
            }
            let made = target.parent().map_or(Ok(()), std::fs::create_dir_all);
            match made.and_then(|_| std::fs::copy(&path, &target)) {
                Ok(_) => copied += 1,
                Err(_) => notes.push(format!("{} could not be copied.", relative.display())),
            }
        }
    }
    (copied, notes)
}

/// What the old Castle left on this computer, for the setup's card.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    pub found: bool,
    pub memory_folder: Option<String>,
    pub theme: Option<String>,
    pub has_database: bool,
    pub key_count: usize,
    /// the public Castle's per-user uninstall entry is still there
    pub still_installed: bool,
    /// a copy installed for every user of the PC is there (only an administrator removes it)
    pub machine_wide: bool,
}

/// What bringing it across did.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub copied_files: usize,
    pub keys: usize,
    pub moved_folders: Vec<String>,
    pub notes: Vec<String>,
    /// the old database still answered, so it stayed behind and setup stays open to bring it later
    pub database_left: bool,
}

/// The old settings file as written (field names as settings.rs keeps them), or nothing.
fn old_settings(places: &Places) -> Option<serde_json::Value> {
    let text = std::fs::read_to_string(places.old_settings()).ok()?;
    serde_json::from_str(&text).ok()
}

fn text_field(settings: &Option<serde_json::Value>, field: &str) -> Option<String> {
    settings.as_ref()?.get(field)?.as_str().map(str::to_string).filter(|s| !s.trim().is_empty())
}

fn has_key(service: &str, account: &str) -> Option<String> {
    keyring::Entry::new(service, account).ok()?.get_password().ok().filter(|k| !k.is_empty())
}

#[cfg(windows)]
mod windows_side {
    use std::path::Path;
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RRF_SUBKEY_WOW6432KEY, RRF_SUBKEY_WOW6464KEY};

    pub const UNINSTALL: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\MemoryCore Castle";

    /// One text value from the registry (`value` empty for the key's default), the way
    /// install_check.rs reads the uninstall entry.
    fn string(root: HKEY, subkey: &str, value: &str, flags: u32) -> Option<String> {
        let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
        let (key, name) = (wide(subkey), wide(value));
        let flags = RRF_RT_REG_SZ | flags;
        let mut size: u32 = 0;
        // SAFETY: both strings end in a zero; the first call only asks for the size
        let first = unsafe { RegGetValueW(root, key.as_ptr(), name.as_ptr(), flags, std::ptr::null_mut(), std::ptr::null_mut(), &mut size) };
        if first != 0 || size < 2 {
            return None;
        }
        let mut buf = vec![0u16; (size as usize).div_ceil(2)];
        // SAFETY: the buffer holds `size` bytes, as Windows asked
        let read = unsafe { RegGetValueW(root, key.as_ptr(), name.as_ptr(), flags, std::ptr::null_mut(), buf.as_mut_ptr().cast(), &mut size) };
        if read != 0 {
            return None;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]))
    }

    pub fn user_string(subkey: &str, value: &str) -> Option<String> {
        string(HKEY_CURRENT_USER, subkey, value, 0)
    }

    /// The public Castle's per-user uninstall entry is there.
    pub fn still_installed() -> bool {
        user_string(UNINSTALL, "UninstallString").is_some()
    }

    /// A per-machine copy's uninstall entry is there, in either registry view.
    pub fn machine_wide() -> bool {
        [RRF_SUBKEY_WOW6464KEY, RRF_SUBKEY_WOW6432KEY].into_iter().any(|view| string(HKEY_LOCAL_MACHINE, UNINSTALL, "UninstallString", view).is_some())
    }

    fn hidden(program: &str) -> std::process::Command {
        use std::os::windows::process::CommandExt;
        let mut command = std::process::Command::new(program);
        command.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).creation_flags(0x0800_0000);
        command
    }

    /// Removes the public Castle's notification address when the program it opens is gone. The
    /// note when it was removed.
    pub fn forget_old_address(scheme: &str) -> Option<String> {
        let key = format!("Software\\Classes\\{scheme}");
        let command = user_string(&format!("{key}\\shell\\open\\command"), "")?;
        let program = crate::install_check::program_of(&command);
        if program.is_empty() || Path::new(&program).exists() {
            return None;
        }
        let removed = hidden("reg").args(["delete", &format!("HKCU\\{key}"), "/f"]).status().is_ok_and(|s| s.success());
        removed.then(|| "The old Castle's notification address was removed.".to_string())
    }

    /// Whether the public Castle's Sentinel tasks are still in the Task Scheduler.
    pub fn old_sentinel_tasks(folder: &str) -> bool {
        crate::sentinel::hand::TASKS.iter().any(|task| hidden("schtasks.exe").args(["/Query", "/TN", &format!("\\{folder}\\{task}")]).status().is_ok_and(|s| s.success()))
    }

}

#[cfg(windows)]
fn the_places(new_config: &Path) -> Option<Places> {
    let appdata = std::env::var_os("APPDATA").filter(|v| !v.is_empty())?;
    let local = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty())?;
    Some(places(Path::new(&appdata), Path::new(&local), new_config, edition::current()))
}

/// What the old Castle left behind. Only an edition looks, and only on Windows.
#[cfg(windows)]
fn found(new_config: &Path) -> Found {
    if edition::current().is_public() {
        return Found::default();
    }
    let Some(places) = the_places(new_config) else { return Found::default() };
    let settings = old_settings(&places);
    let has_database = places.old_database().join("data").join("mysql").is_dir();
    let key_count = accounts().into_iter().filter(|account| has_key(OLD.identifier, account).is_some()).count();
    let memory_folder = text_field(&settings, "memoryFolder");
    Found {
        found: memory_folder.is_some() || has_database || key_count > 0,
        theme: text_field(&settings, "theme"),
        memory_folder,
        has_database,
        key_count,
        still_installed: windows_side::still_installed(),
        machine_wide: windows_side::machine_wide(),
    }
}

#[cfg(not(windows))]
fn found(_new_config: &Path) -> Found {
    Found::default()
}

/// Copies the old Castle's keys to the edition's keyring service, never over one it holds. How many.
fn copy_keys(notes: &mut Vec<String>) -> usize {
    let mut copied = 0;
    for account in accounts() {
        let Some(key) = has_key(OLD.identifier, account) else { continue };
        if has_key(crate::key::SERVICE, account).is_some() {
            continue;
        }
        match keyring::Entry::new(crate::key::SERVICE, account).and_then(|e| e.set_password(&key)) {
            Ok(()) => copied += 1,
            Err(_) => notes.push(format!("The {account} key could not be copied.")),
        }
    }
    copied
}

/// Stops the old Castle's own database when it still answers on its port, and waits for the port
/// to free. The port it used, and whether it is quiet now.
fn stop_old_database(places: &Places, external: bool, notes: &mut Vec<String>) -> (Option<u16>, bool) {
    let home = places.old_database();
    let port = std::fs::read_to_string(crate::db::ini_path(&home)).ok().and_then(|ini| port_of(&ini));
    let Some(port) = port else { return (None, true) };
    // a database the member kept elsewhere (XAMPP) is theirs, never stopped here
    if external || crate::db::probe_port(port) != crate::db::PortUse::MySql {
        return (Some(port), true);
    }
    match has_key(OLD.identifier, "db-root") {
        Some(root) => {
            let _ = crate::memdb::shutdown(port, &root);
        }
        None => {
            let _ = crate::db::stop(&home, port);
        }
    }
    let started = std::time::Instant::now();
    while started.elapsed() < std::time::Duration::from_secs(10) {
        if crate::db::probe_port(port) == crate::db::PortUse::Free {
            return (Some(port), true);
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    notes.push(format!("The old Castle's database still answers on port {port}, so it stayed where it is. Restart the computer and open this edition again: setup will offer to bring it across once more."));
    (Some(port), false)
}

/// Moves the old Castle's big folders where the edition looks for them, never over one it has.
fn move_folders(places: &Places, port: Option<u16>, database_quiet: bool, report: &mut Report) {
    for name in MOVED {
        let from = places.old_local.join(name);
        let to = places.new_local.join(name);
        if !from.is_dir() || from == to {
            continue;
        }
        if name == "mariadb" && !database_quiet {
            continue;
        }
        if to.exists() {
            report.notes.push(format!("This edition already has its own {name} folder, so the old one stayed in {}.", from.display()));
            continue;
        }
        let moved = std::fs::create_dir_all(&places.new_local).and_then(|_| std::fs::rename(&from, &to));
        if moved.is_err() {
            report.notes.push(format!("The {name} folder could not be moved; it is still in {}.", from.display()));
            continue;
        }
        report.moved_folders.push(name.to_string());
        if name == "mariadb" {
            if let Some(port) = port {
                if crate::db::write_ini(&to, port).is_err() {
                    report.notes.push("The database moved, but its settings could not be rewritten.".into());
                }
            }
        }
    }
}

/// Takes the copied settings into the running store, with setup done when they name a memory folder
/// and nothing was left behind (`finish` false keeps setup open, so its card offers the rest again).
fn reload_settings(store: &crate::settings::SettingsStore, finish: bool, notes: &mut Vec<String>) {
    let (mut settings, warning) = crate::settings::load(&store.path);
    let done = finish && settings.memory_folder.is_some();
    settings.setup_done |= done;
    if !done {
        store.update_unsaved(|s| *s = settings);
    } else if store.update(|s| *s = settings.clone()).is_err() {
        notes.push("The settings came across but could not be saved.".into());
        store.update_unsaved(|s| *s = settings);
    }
    *store.warning.lock().unwrap() = warning;
}

#[cfg(windows)]
fn bring(app: &tauri::AppHandle) -> Result<Report, String> {
    use tauri::Manager;
    let current = edition::current();
    if current.is_public() {
        return Err("Only a client edition brings MemoryCore Castle across.".into());
    }
    let store = app.state::<crate::settings::SettingsStore>();
    let places = the_places(&store.folder()).ok_or("Windows did not name the AppData folders.")?;
    let settings = old_settings(&places);
    let mut report = Report::default();

    // (a) the settings and the small data files, copied; the originals stay
    let replace_settings = !store.get().setup_done;
    for (from, to, settings_folder) in [(&places.old_config, &places.new_config, true), (&places.old_roaming, &places.new_roaming, false)] {
        if from == to || !from.is_dir() {
            continue;
        }
        let (copied, notes) = copy_tree(from, to, settings_folder && replace_settings);
        report.copied_files += copied;
        report.notes.extend(notes);
    }

    // (b) the keys
    report.keys = copy_keys(&mut report.notes);

    // (c) the old database stopped, (d) the big folders moved
    let external = settings.as_ref().and_then(|s| s.get("dbExternal")).and_then(|v| v.as_bool()).unwrap_or(false);
    let (port, quiet) = stop_old_database(&places, external, &mut report.notes);
    move_folders(&places, port, quiet, &mut report);
    report.database_left = !quiet && places.old_database().is_dir();

    // (e) the settings taken in, and what the old Castle left in Windows
    reload_settings(&store, !report.database_left, &mut report.notes);
    if current.scheme != OLD.scheme {
        if let Some(note) = windows_side::forget_old_address(OLD.scheme) {
            report.notes.push(note);
        }
    }
    if windows_side::old_sentinel_tasks(&OLD.sentinel_tasks()) {
        let install = places.old_local.join("sentinel").join("install.ps1");
        report.notes.push(if install.is_file() {
            format!("The old Castle's Sentinel is still set up. Removing it needs Administrator: open PowerShell as administrator and run {}", crate::sentinel::hand::uninstall_line(&install))
        } else {
            "The old Castle's Sentinel is still set up. Removing it needs Administrator: remove the \"MemoryCore Castle Sentinel\" folder from the Task Scheduler.".to_string()
        });
    }
    if windows_side::machine_wide() {
        report.notes.push("A MemoryCore Castle installed for every user of this PC is still here. Remove it from Windows' Installed apps (it needs Administrator).".into());
    }
    Ok(report)
}

#[cfg(not(windows))]
fn bring(_app: &tauri::AppHandle) -> Result<Report, String> {
    Err("Bringing MemoryCore Castle across works on Windows only.".into())
}

/// What the public Castle left on this computer, for the edition's setup.
#[tauri::command]
pub async fn takeover_found(store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<Found, String> {
    let folder = store.folder();
    tauri::async_runtime::spawn_blocking(move || found(&folder)).await.map_err(|_| "Looking for MemoryCore Castle stopped.".to_string())
}

/// Brings the public Castle's settings, keys, database, models, Node and worlds into this edition.
#[tauri::command]
pub async fn takeover_bring(app: tauri::AppHandle) -> Result<Report, String> {
    tauri::async_runtime::spawn_blocking(move || bring(&app)).await.map_err(|_| "Bringing MemoryCore Castle across stopped.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEMO: Edition = Edition {
        slug: "demo",
        product_name: "MemoryCore Castle Demo",
        identifier: "com.memorycore.castle.demo",
        scheme: "memorycore-castle-demo",
        feed: None,
        colours: None,
        db: None,
    };

    #[test]
    fn the_fourteen_accounts_are_the_listed_keys_and_the_three_hidden_ones() {
        let mut expected: Vec<&str> = crate::key::KEYS.iter().map(|(name, _)| *name).collect();
        expected.extend(["ruler-seal", "db-root", "browser-vault"]);
        assert_eq!(accounts(), expected);
        assert_eq!(accounts().len(), 14);
    }

    #[test]
    fn the_account_answer_caches_boot_files_and_half_files_stay_behind() {
        assert!(skipped(Path::new("entitlement.json")));
        assert!(skipped(Path::new("cache")));
        assert!(skipped(Path::new("cache/pictures/a.png")));
        assert!(skipped(Path::new("Boot/castle.md")), "any case");
        assert!(skipped(Path::new("settings.json.partial")));
        assert!(skipped(Path::new("themes/mine/theme.json.PARTIAL")));
        assert!(!skipped(Path::new("settings.json")));
        assert!(!skipped(Path::new("notices.jsonl")));
        assert!(!skipped(Path::new("themes/entitlement.json")), "only the one at the top");
        assert!(!skipped(Path::new("themes/cache-blue/theme.json")));
    }

    #[test]
    fn the_folders_are_built_from_the_two_appdata_folders() {
        let p = places(Path::new("C:/U/AppData/Roaming"), Path::new("C:/U/AppData/Local"), Path::new("C:/U/AppData/Roaming/com.memorycore.castle.demo"), &DEMO);
        assert_eq!(p.old_config, Path::new("C:/U/AppData/Roaming").join("com.memorycore.castle"));
        assert_eq!(p.new_config, Path::new("C:/U/AppData/Roaming/com.memorycore.castle.demo"));
        assert_eq!(p.old_roaming, Path::new("C:/U/AppData/Roaming").join("MemoryCore Castle"));
        assert_eq!(p.new_roaming, Path::new("C:/U/AppData/Roaming").join("MemoryCore Castle Demo"));
        assert_eq!(p.old_local, Path::new("C:/U/AppData/Local").join("MemoryCore Castle"));
        assert_eq!(p.new_local, Path::new("C:/U/AppData/Local").join("MemoryCore Castle Demo"));
        assert_eq!(p.old_database(), p.old_local.join("mariadb"));
        assert_eq!(p.old_settings(), p.old_config.join("settings.json"));
    }

    #[test]
    fn the_port_is_read_from_my_ini() {
        let ini = crate::db::my_ini(Path::new("C:/x/mariadb/data"), 3307);
        assert_eq!(port_of(&ini), Some(3307));
        assert_eq!(port_of("[mysqld]\n  Port = 3310 \n"), Some(3310));
        assert_eq!(port_of("[mysqld]\nport=x\nport=3311\n"), Some(3311));
        assert_eq!(port_of("[mysqld]\nbind-address=127.0.0.1\n"), None);
        assert_eq!(port_of(""), None);
    }

    #[test]
    fn copying_keeps_the_originals_and_never_overwrites_but_settings_when_asked() {
        let root = std::env::temp_dir().join(format!("castle-takeover-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (from, to) = (root.join("old"), root.join("new"));
        std::fs::create_dir_all(from.join("themes/mine")).unwrap();
        std::fs::create_dir_all(from.join("cache")).unwrap();
        std::fs::create_dir_all(&to).unwrap();
        std::fs::write(from.join("settings.json"), "old").unwrap();
        std::fs::write(from.join("notices.jsonl"), "old").unwrap();
        std::fs::write(from.join("entitlement.json"), "old").unwrap();
        std::fs::write(from.join("cache/x"), "old").unwrap();
        std::fs::write(from.join("themes/mine/theme.json"), "old").unwrap();
        std::fs::write(to.join("settings.json"), "new").unwrap();
        std::fs::write(to.join("notices.jsonl"), "new").unwrap();

        let (copied, notes) = copy_tree(&from, &to, false);
        assert_eq!((copied, notes.len()), (1, 0), "only the theme");
        assert_eq!(std::fs::read_to_string(to.join("settings.json")).unwrap(), "new");
        assert_eq!(std::fs::read_to_string(to.join("themes/mine/theme.json")).unwrap(), "old");
        assert!(!to.join("entitlement.json").exists() && !to.join("cache").exists());

        let (copied, _) = copy_tree(&from, &to, true);
        assert_eq!(copied, 1, "settings.json when the edition's setup is not done");
        assert_eq!(std::fs::read_to_string(to.join("settings.json")).unwrap(), "old");
        assert_eq!(std::fs::read_to_string(to.join("notices.jsonl")).unwrap(), "new");
        assert!(from.join("settings.json").is_file(), "the original stays");
        let _ = std::fs::remove_dir_all(root);
    }
}
