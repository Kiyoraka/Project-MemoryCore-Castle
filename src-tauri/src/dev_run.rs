//! Run, Restart and Stop for a DEV project's own dev server (#116). Each DEV tab gets its own run
//! console, apart from the companion's session, so the chat never sees the server's output - the
//! same way phone_run.rs runs a phone app. The command comes from the project's own files
//! (`detect`), or the member types one; it is saved per project in settings. A command Castle FOUND
//! asks once before its first run, because a cloned repo's package.json can contain anything; a
//! command the member typed is trusted by being typed. Stop and Restart end only the process tree
//! this tab started: LiveServers stays view-only, Castle never stops anyone else's server.

use crate::dev_tabs::SLOTS;
use crate::pty::PtyHost;
use crate::settings::{same_folder, Settings, SettingsStore};
use portable_pty::CommandBuilder;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};

pub const OUTPUT: [&str; SLOTS] = ["run-output-0", "run-output-1", "run-output-2", "run-output-3", "run-output-4", "run-output-5", "run-output-6", "run-output-7"];
pub const EXIT: [&str; SLOTS] = ["run-exit-0", "run-exit-1", "run-exit-2", "run-exit-3", "run-exit-4", "run-exit-5", "run-exit-6", "run-exit-7"];

/// How many saved commands and trusted pairs settings keeps (the oldest go first).
const KEPT: usize = 200;

/// What a project's own files say starts it.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    /// the command, e.g. `npm run dev`; empty when none was found
    pub command: String,
    /// the file it came from, e.g. `package.json`
    pub source: String,
    /// "flutter" or "android": a phone project, which the Phone button runs; empty otherwise
    pub phone: String,
}

/// What the Run panel shows before anything runs.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub found: Found,
    /// the command the member saved for this project ('' = none)
    pub saved: String,
    /// what the command box starts with: the saved command, else the found one
    pub command: String,
    /// the found command still needs the member's one yes
    pub ask: bool,
}

/// What a tab's run is.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunInfo {
    pub running: bool,
    /// the command it runs
    pub command: String,
    /// the run's text so far (its tail), for a panel opened again
    pub tail: String,
    /// a found command's question: nothing ran, the member answers first ('' = no question)
    pub question: String,
}

/// Every DEV tab's run console and what it runs (managed state).
#[derive(Default)]
pub struct DevRuns {
    pub hosts: [PtyHost; SLOTS],
    pub info: Mutex<[RunInfo; SLOTS]>,
}

fn read_json(path: &Path) -> Option<serde_json::Value> {
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

/// The command a project's own files start it with, in this order: package.json's `dev` script
/// (else `start`), run by the project's own package manager; a Laravel `artisan` (composer's `dev`
/// script when composer.json has one, else `php artisan serve`); a compose file; a Flutter or Android
/// project points to the Phone button; anything else has none and the member types one.
pub fn detect(folder: &Path) -> Found {
    let found = |command: String, source: &str| Found { command, source: source.into(), phone: String::new() };
    // Laravel first: its package.json almost always has `"dev": "vite"`, which starts only the assets, not the app
    if folder.join("artisan").is_file() {
        let composer_dev = read_json(&folder.join("composer.json")).is_some_and(|c| !c["scripts"]["dev"].is_null());
        return if composer_dev { found("composer run dev".into(), "composer.json") } else { found("php artisan serve".into(), "artisan") };
    }
    if let Some(package) = read_json(&folder.join("package.json")) {
        let has = |name: &str| package["scripts"][name].as_str().is_some_and(|s| !s.trim().is_empty());
        if let Some(script) = ["dev", "start"].into_iter().find(|s| has(s)) {
            let command = if folder.join("pnpm-lock.yaml").is_file() {
                format!("pnpm run {script}")
            } else if folder.join("yarn.lock").is_file() {
                format!("yarn {script}")
            } else {
                format!("npm run {script}")
            };
            return found(command, "package.json");
        }
    }
    for file in ["compose.yaml", "compose.yml", "docker-compose.yml", "docker-compose.yaml"] {
        if folder.join(file).is_file() {
            return found("docker compose up".into(), file);
        }
    }
    let phone = match crate::mobile::kind_of(folder) {
        Some(crate::mobile::Kind::Flutter) => "flutter",
        Some(crate::mobile::Kind::Android) => "android",
        None if folder.join("pubspec.yaml").is_file() => "flutter",
        None if (folder.join("gradlew").is_file() || folder.join("gradlew.bat").is_file()) && folder.join("app").is_dir() => "android",
        None => "",
    };
    Found { command: String::new(), source: String::new(), phone: phone.into() }
}

/// A command line split into the program and its arguments: spaces split, "double" and 'single'
/// quotes keep a part whole. Castle runs one program, so `&&`, pipes and redirects are refused (on
/// Windows cmd.exe would read them, elsewhere nothing would: the two must not differ).
pub fn split_command(line: &str) -> Result<Vec<String>, String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut in_part = false;
    let mut quote: Option<char> = None;
    for c in line.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {
                if "&|<>".contains(c) {
                    return Err(one_program());
                }
                current.push(c);
            }
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                in_part = true;
            }
            None if c.is_whitespace() => {
                if in_part {
                    parts.push(std::mem::take(&mut current));
                    in_part = false;
                }
            }
            None if "&|<>;".contains(c) => return Err(one_program()),
            None => {
                current.push(c);
                in_part = true;
            }
        }
    }
    if quote.is_some() {
        return Err("A quote in the command is not closed.".into());
    }
    if in_part {
        parts.push(current);
    }
    if parts.is_empty() {
        return Err("Type the command that starts this project.".into());
    }
    Ok(parts)
}

fn one_program() -> String {
    "Castle runs one program: put `&&`, pipes and redirects in a package.json or composer script.".into()
}

/// The program a command names: a path (relative to the project) as it is, a bare name found on PATH.
pub fn program_path(program: &str, folder: &Path) -> Result<PathBuf, String> {
    if program.contains('/') || program.contains('\\') {
        let path = Path::new(program);
        let path = if path.is_absolute() { path.to_path_buf() } else { folder.join(path) };
        return if path.is_file() { Ok(path) } else { Err(format!("`{program}` was not found in this project.")) };
    }
    crate::env::find_on_path(program).ok_or_else(|| format!("`{program}` was not found on this computer - is it installed?"))
}

/// A trusted pair, as settings keeps it: `folder|command`.
pub fn trust_key(folder: &str, command: &str) -> String {
    format!("{}|{}", folder.trim_end_matches(['/', '\\']), command.trim())
}

/// The member allowed this command in this project.
pub fn is_trusted(trusted: &[String], folder: &str, command: &str) -> bool {
    trusted.iter().any(|pair| pair.split_once('|').is_some_and(|(f, c)| same_folder(f, folder) && c == command.trim()))
}

/// The one question: only a command Castle FOUND in the project's files, not yet allowed there. A
/// command the member typed (anything else in the box) is trusted by being typed.
pub fn needs_yes(found: &Found, command: &str, trusted: &[String], folder: &str) -> bool {
    !found.command.is_empty() && found.command == command.trim() && !is_trusted(trusted, folder, command)
}

/// The found command's question, in the member's words.
pub fn question(found: &Found) -> String {
    format!("Run `{}` from this project's {}?", found.command, found.source)
}

/// The command the member saved for this project.
pub fn saved_command(saved: &[(String, String)], folder: &str) -> Option<String> {
    saved.iter().rev().find(|(f, _)| same_folder(f, folder)).map(|(_, c)| c.clone())
}

/// What the panel starts with for this project.
pub fn plan_for(settings: &Settings, folder: &Path) -> Plan {
    let text = folder.display().to_string();
    let found = detect(folder);
    let saved = saved_command(&settings.dev_run_commands, &text).unwrap_or_default();
    let command = if saved.is_empty() { found.command.clone() } else { saved.clone() };
    let ask = needs_yes(&found, &command, &settings.dev_run_trusted, &text);
    Plan { found, saved, command, ask }
}

/// After a run starts: a typed command is saved for the project (the box back on the found one
/// forgets the saved one), and the member's yes to a found command is kept.
pub fn remember(settings: &mut Settings, folder: &str, command: &str, found: &Found, allowed: bool) {
    let command = command.trim();
    settings.dev_run_commands.retain(|(f, _)| !same_folder(f, folder));
    if command != found.command {
        settings.dev_run_commands.push((folder.to_string(), command.to_string()));
    } else if allowed && !is_trusted(&settings.dev_run_trusted, folder, command) {
        settings.dev_run_trusted.push(trust_key(folder, command));
    }
    let over = settings.dev_run_commands.len().saturating_sub(KEPT);
    settings.dev_run_commands.drain(..over);
    let over = settings.dev_run_trusted.len().saturating_sub(KEPT);
    settings.dev_run_trusted.drain(..over);
}

/// The process Stop may end: only the one this tab's console started, never Castle itself or the
/// system's first process.
pub fn stop_target(started: Option<u32>) -> Option<u32> {
    started.filter(|pid| *pid > 1 && *pid != std::process::id())
}

/// The command that ends a process and everything it started: `taskkill /T /F` on Windows (run
/// directly, no shell); elsewhere a signal to its process group (the console made it a group leader).
pub fn tree_kill(pid: u32, signal: &str) -> (String, Vec<String>) {
    if cfg!(windows) {
        ("taskkill".into(), vec!["/T".into(), "/F".into(), "/PID".into(), pid.to_string()])
    } else {
        ("kill".into(), vec![format!("-{signal}"), format!("-{pid}")])
    }
}

fn run_tree_kill(pid: u32, signal: &str) {
    let (program, args) = tree_kill(pid, signal);
    let mut command = std::process::Command::new(program);
    command.args(args).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // no console window
    }
    let _ = command.status();
}

/// Ends the tab's run tree at once (a tab closing, Castle quitting): nothing is waited for.
pub fn end(runs: &DevRuns, slot: usize) {
    let Some(host) = runs.hosts.get(slot) else { return };
    if !host.is_running() {
        return;
    }
    if let Some(pid) = stop_target(host.pid()) {
        run_tree_kill(pid, "TERM");
    }
    host.kill();
}

fn console(program: &Path, args: &[String], folder: &Path) -> CommandBuilder {
    let (first, rest) = crate::phone_run::console_parts(program, args);
    let mut command = CommandBuilder::new(first);
    for a in rest {
        command.arg(a);
    }
    command.cwd(folder);
    command.env("TERM", "xterm-256color");
    for key in crate::env::NEVER_INHERITED {
        command.env_remove(key);
    }
    command
}

fn set_info(app: &AppHandle, slot: usize, change: impl FnOnce(&mut RunInfo)) {
    let runs = app.state::<DevRuns>();
    let mut all = runs.info.lock().unwrap();
    change(&mut all[slot]);
}

fn save(store: &SettingsStore, change: impl FnOnce(&mut Settings)) -> Result<(), String> {
    let mut next = store.get();
    change(&mut next);
    crate::settings::save(&store.path, &next).map_err(|_| "The run command could not be saved.".to_string())?;
    *store.current.lock().unwrap() = next;
    Ok(())
}

/// Starts the tab's run with `command`. A found command not yet allowed comes back with its question
/// and nothing runs, unless `allow` is the member's yes.
pub fn run(app: &AppHandle, store: &SettingsStore, slot: usize, folder: &Path, command: &str, allow: bool) -> Result<RunInfo, String> {
    let runs = app.state::<DevRuns>();
    if runs.hosts[slot].is_running() {
        return Ok(runs.info.lock().unwrap()[slot].clone());
    }
    let command = command.trim().to_string();
    let parts = split_command(&command)?;
    let text = folder.display().to_string();
    let found = detect(folder);
    if needs_yes(&found, &command, &store.get().dev_run_trusted, &text) && !allow {
        return Ok(RunInfo { running: false, command, tail: String::new(), question: question(&found) });
    }
    let program = program_path(&parts[0], folder)?;
    let args = parts[1..].to_vec();
    let _ = app.emit(OUTPUT[slot], format!("> {command}\r\n"));
    let out_app = app.clone();
    let exit_app = app.clone();
    runs.hosts[slot].start(
        console(&program, &args, folder),
        120,
        30,
        move |text| {
            let _ = out_app.emit(OUTPUT[slot], text);
        },
        move |id, code| {
            exit_app.state::<DevRuns>().hosts[slot].finished(id);
            set_info(&exit_app, slot, |i| i.running = false);
            let _ = exit_app.emit(EXIT[slot], code);
        },
    )?;
    save(store, |s| remember(s, &text, &command, &found, allow))?;
    let info = RunInfo { running: true, command, tail: String::new(), question: String::new() };
    set_info(app, slot, |i| *i = info.clone());
    Ok(info)
}

/// Stops the tab's run: its process tree asked to end, then the console ended if it is still there
/// after a few seconds.
pub fn stop(app: &AppHandle, slot: usize) {
    let runs = app.state::<DevRuns>();
    let host = &runs.hosts[slot];
    if !host.is_running() {
        return;
    }
    if let Some(pid) = stop_target(host.pid()) {
        run_tree_kill(pid, "TERM");
    }
    for _ in 0..40 {
        if !host.is_running() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    if let Some(pid) = stop_target(host.pid()) {
        run_tree_kill(pid, "KILL");
    }
    host.kill();
}

/// Restart: the tab's run stopped, then started again with `command`.
pub fn restart(app: &AppHandle, store: &SettingsStore, slot: usize, folder: &Path, command: &str, allow: bool) -> Result<RunInfo, String> {
    stop(app, slot);
    for _ in 0..30 {
        if !app.state::<DevRuns>().hosts[slot].is_running() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    run(app, store, slot, folder, command, allow)
}

/// What the tab's run is, with its text so far.
pub fn info(app: &AppHandle, slot: usize) -> RunInfo {
    let runs = app.state::<DevRuns>();
    let mut info = runs.info.lock().unwrap()[slot].clone();
    info.running = runs.hosts[slot].is_running();
    info.question = String::new();
    let all = runs.hosts[slot].snapshot();
    info.tail = all.chars().rev().take(6000).collect::<Vec<_>>().into_iter().rev().collect();
    info
}

fn slot_of(slot: u8) -> Result<usize, String> {
    let s = slot as usize;
    if s < SLOTS {
        Ok(s)
    } else {
        Err("That tab does not exist.".into())
    }
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|_| "The run could not be reached.".to_string())
}

/// The Run panel's start: the command found in the project, the one the member saved, and whether
/// the found one still asks.
#[tauri::command]
pub fn dev_run_plan(slot: u8, store: State<SettingsStore>) -> Result<Plan, String> {
    let settings = store.get();
    let folder = crate::dev::folder_of(&settings, slot_of(slot)?)?;
    Ok(plan_for(&settings, &folder))
}

#[tauri::command]
pub async fn dev_run_start(slot: u8, command: String, allow: bool, app: AppHandle) -> Result<RunInfo, String> {
    let s = slot_of(slot)?;
    blocking(move || {
        let store = app.state::<SettingsStore>();
        let folder = crate::dev::folder_of(&store.get(), s)?;
        run(&app, &store, s, &folder, &command, allow)
    })
    .await?
}

#[tauri::command]
pub async fn dev_run_restart(slot: u8, command: String, allow: bool, app: AppHandle) -> Result<RunInfo, String> {
    let s = slot_of(slot)?;
    blocking(move || {
        let store = app.state::<SettingsStore>();
        let folder = crate::dev::folder_of(&store.get(), s)?;
        restart(&app, &store, s, &folder, &command, allow)
    })
    .await?
}

#[tauri::command]
pub async fn dev_run_stop(slot: u8, app: AppHandle) -> Result<(), String> {
    let s = slot_of(slot)?;
    blocking(move || stop(&app, s)).await
}

#[tauri::command]
pub fn dev_run_info(slot: u8, app: AppHandle) -> Result<RunInfo, String> {
    Ok(info(&app, slot_of(slot)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_laravel_project_with_vite_runs_the_app_not_only_the_assets() {
        let dir = std::env::temp_dir().join(format!("castle-run-laravel-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("package.json"), r#"{"scripts":{"dev":"vite"}}"#).unwrap();
        std::fs::write(dir.join("artisan"), "#!/usr/bin/env php").unwrap();
        assert_eq!(detect(&dir).command, "php artisan serve");
        std::fs::write(dir.join("composer.json"), r#"{"scripts":{"dev":["npx concurrently"]}}"#).unwrap();
        assert_eq!(detect(&dir).command, "composer run dev");
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn temp(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("castle-devrun-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for (file, text) in files {
            let path = dir.join(file);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).unwrap();
            }
            std::fs::write(path, text).unwrap();
        }
        dir
    }

    fn command_of(dir: &Path) -> (String, String) {
        let found = detect(dir);
        let _ = std::fs::remove_dir_all(dir);
        (found.command, found.source)
    }

    #[test]
    fn package_json_runs_its_dev_script_by_its_own_package_manager() {
        let both = r#"{"scripts":{"dev":"vite","start":"node server.js"}}"#;
        assert_eq!(command_of(&temp("npm", &[("package.json", both)])), ("npm run dev".into(), "package.json".into()));
        let start = r#"{"scripts":{"start":"node server.js","build":"tsc"}}"#;
        assert_eq!(command_of(&temp("start", &[("package.json", start)])).0, "npm run start");
        assert_eq!(command_of(&temp("pnpm", &[("package.json", both), ("pnpm-lock.yaml", "")])).0, "pnpm run dev");
        assert_eq!(command_of(&temp("yarn", &[("package.json", both), ("yarn.lock", "")])).0, "yarn dev");
        // a package.json with neither script falls through to the next rule
        let none = r#"{"scripts":{"build":"tsc"}}"#;
        assert_eq!(command_of(&temp("nodev", &[("package.json", none), ("compose.yaml", "services: {}")])).0, "docker compose up");
    }

    #[test]
    fn laravel_runs_composers_dev_script_or_artisan_serve() {
        let dev = r#"{"scripts":{"dev":["Composer\\Config::disableProcessTimeout","npx concurrently ..."]}}"#;
        assert_eq!(command_of(&temp("composer", &[("artisan", "<?php"), ("composer.json", dev)])), ("composer run dev".into(), "composer.json".into()));
        let plain = r#"{"scripts":{"test":"phpunit"}}"#;
        assert_eq!(command_of(&temp("artisan", &[("artisan", "<?php"), ("composer.json", plain)])), ("php artisan serve".into(), "artisan".into()));
    }

    #[test]
    fn a_compose_file_runs_docker_compose() {
        for file in ["compose.yaml", "compose.yml", "docker-compose.yml"] {
            assert_eq!(command_of(&temp(&format!("compose-{file}"), &[(file, "services: {}")])), ("docker compose up".into(), file.into()));
        }
    }

    #[test]
    fn a_phone_project_points_to_the_phone_and_anything_else_has_none() {
        let dir = temp("flutter", &[("pubspec.yaml", "name: demo\nflutter:\n  uses-material-design: true\n")]);
        let found = detect(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!((found.command.as_str(), found.phone.as_str()), ("", "flutter"));
        let dir = temp("android", &[("gradlew", "#!/bin/sh"), ("app/build.gradle.kts", "plugins { id(\"com.android.application\") }")]);
        let found = detect(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!((found.command.as_str(), found.phone.as_str()), ("", "android"));
        let dir = temp("plain", &[("README.md", "hello")]);
        assert_eq!(detect(&dir), Found::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_command_line_splits_with_its_quotes_kept_whole() {
        assert_eq!(split_command("npm run dev").unwrap(), vec!["npm", "run", "dev"]);
        assert_eq!(split_command("  php   artisan serve --port=8001 ").unwrap(), vec!["php", "artisan", "serve", "--port=8001"]);
        assert_eq!(split_command(r#""C:\Program Files\nodejs\npm.cmd" run "my dev""#).unwrap(), vec![r"C:\Program Files\nodejs\npm.cmd", "run", "my dev"]);
        assert_eq!(split_command("node -e 'console.log(1)'").unwrap(), vec!["node", "-e", "console.log(1)"]);
        assert_eq!(split_command(r#"echo "" x"#).unwrap(), vec!["echo", "", "x"]);
        assert!(split_command("npm run \"dev").is_err(), "an open quote is refused");
        assert!(split_command("   ").is_err());
        for chained in ["npm i && npm run dev", "npm run dev | tee log", "a; b", "x > out.txt", "a \"&\" b"] {
            assert!(split_command(chained).is_err(), "{chained} is one program only");
        }
    }

    #[test]
    fn a_found_command_asks_once_and_a_typed_one_never() {
        let found = Found { command: "npm run dev".into(), source: "package.json".into(), phone: String::new() };
        let folder = "D:/Projects/shop";
        assert!(needs_yes(&found, "npm run dev", &[], folder), "found, never allowed: asks");
        assert!(!needs_yes(&found, "npm run dev -- --host", &[], folder), "typed or edited: trusted by being typed");
        assert!(!needs_yes(&Found::default(), "php -S localhost:8000", &[], folder), "nothing found: typed");
        assert_eq!(question(&found), "Run `npm run dev` from this project's package.json?");

        let mut s = Settings::default();
        remember(&mut s, folder, "npm run dev", &found, true);
        assert!(!needs_yes(&found, "npm run dev", &s.dev_run_trusted, folder), "the yes is kept for that folder");
        assert!(!needs_yes(&found, "npm run dev", &s.dev_run_trusted, "D:\\Projects\\shop\\"), "the same folder written another way");
        assert!(needs_yes(&found, "npm run dev", &s.dev_run_trusted, "D:/Projects/other"), "another project asks again");
        assert!(s.dev_run_commands.is_empty(), "a found command is not saved as typed");

        // a typed command is saved for its project; the box back on the found one forgets it
        remember(&mut s, folder, "npm run dev -- --port 3001", &found, false);
        assert_eq!(saved_command(&s.dev_run_commands, folder).as_deref(), Some("npm run dev -- --port 3001"));
        remember(&mut s, folder, "npm run dev", &found, false);
        assert_eq!(saved_command(&s.dev_run_commands, folder), None);

        // a run without the yes never adds trust
        let mut fresh = Settings::default();
        remember(&mut fresh, folder, "npm run dev", &found, false);
        assert!(fresh.dev_run_trusted.is_empty());
    }

    #[test]
    fn stop_never_targets_a_process_this_tab_did_not_start() {
        assert_eq!(stop_target(None), None, "nothing started: nothing stopped");
        assert_eq!(stop_target(Some(0)), None);
        assert_eq!(stop_target(Some(1)), None);
        assert_eq!(stop_target(Some(std::process::id())), None, "never Castle itself");
        assert_eq!(stop_target(Some(4242)), Some(4242));
        let (program, args) = tree_kill(4242, "TERM");
        if cfg!(windows) {
            assert_eq!(program, "taskkill");
            assert_eq!(args, vec!["/T", "/F", "/PID", "4242"]);
        } else {
            assert_eq!((program.as_str(), args), ("kill", vec!["-TERM".to_string(), "-4242".to_string()]));
        }
        // a tab with no run ends nothing
        let runs = DevRuns::default();
        end(&runs, 0);
        end(&runs, SLOTS + 3);
        assert!(!runs.hosts[0].is_running());
    }

    #[test]
    fn a_program_is_found_in_the_project_or_on_path() {
        let dir = temp("program", &[("bin/serve", "#!/bin/sh")]);
        assert_eq!(program_path("bin/serve", &dir).unwrap(), dir.join("bin/serve"));
        assert!(program_path("./missing", &dir).is_err());
        assert!(program_path("castle-no-such-program-xyz", &dir).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_plan_starts_from_the_saved_command_else_the_found_one() {
        let dir = temp("plan", &[("package.json", r#"{"scripts":{"dev":"vite"}}"#)]);
        let text = dir.display().to_string();
        let mut s = Settings::default();
        let plan = plan_for(&s, &dir);
        assert_eq!((plan.command.as_str(), plan.ask), ("npm run dev", true));
        s.dev_run_commands.push((text.clone(), "npm run dev -- --open".into()));
        let plan = plan_for(&s, &dir);
        assert_eq!((plan.command.as_str(), plan.saved.as_str(), plan.ask), ("npm run dev -- --open", "npm run dev -- --open", false));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
