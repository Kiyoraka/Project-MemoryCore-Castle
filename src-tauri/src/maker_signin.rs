//! Signing in to Gemini or Grok with no terminal: Castle runs the program's own sign-in with no window, the program
//! opens the member's browser and waits for the answer there. Castle opens no address itself and never sees, reads or
//! keeps a password, a code or a token; it only asks the program afterwards whether someone is signed in.

use crate::settings::Cli;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(5 * 60);

/// The stop of the sign-in going on; one at a time.
static GOING: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);

/// The program's own words for signing in through the browser on this computer.
pub fn words(cli: Cli) -> Option<&'static [&'static str]> {
    match cli {
        Cli::Gemini => Some(&["login"]),
        // without `--oauth` it may choose a code to type instead of the browser
        Cli::Grok => Some(&["login", "--oauth"]),
        Cli::Claude | Cli::Codex => None,
    }
}

/// Whether someone is signed in to Gemini, by its own answer (0 yes, 1 no); None when it gave none.
pub fn gemini_signed_in() -> Option<bool> {
    let program = crate::env::find_on_path(Cli::Gemini.command())?;
    match crate::setup::run_cli(&program, &["login", "--status"], Duration::from_secs(15))?.status.code()? {
        0 => Some(true),
        1 => Some(false),
        _ => None,
    }
}

/// The last thing a failed sign-in said, without any address or code in it. Pure.
fn why(said: &str, label: &str) -> String {
    let line = said.lines().map(str::trim).rfind(|l| !l.is_empty()).unwrap_or("");
    let plain: Vec<&str> = line.split_whitespace().filter(|w| !w.contains("://") && w.len() < 40).collect();
    let plain = plain.join(" ").chars().take(160).collect::<String>();
    if plain.is_empty() { format!("{label} did not finish signing in. Try again.") } else { format!("{label} did not finish signing in: {plain}") }
}

/// The browser sign-in, from its start to its end, a cancel or five minutes.
pub fn sign_in(cli: Cli) -> Result<(), String> {
    let label = cli.label();
    let words = words(cli).ok_or_else(|| format!("{label} signs in from its Log."))?;
    let program = crate::env::find_on_path(cli.command()).ok_or_else(|| format!("{label} is not installed."))?;
    let stop = Arc::new(AtomicBool::new(false));
    {
        let mut going = GOING.lock().unwrap_or_else(|p| p.into_inner());
        if going.is_some() {
            return Err("A sign-in is open already. Finish it in your browser, or cancel it.".into());
        }
        *going = Some(stop.clone());
    }
    let ended = run(&program, words, label, LIMIT, &stop);
    *GOING.lock().unwrap_or_else(|p| p.into_inner()) = None;
    ended
}

pub fn cancel() {
    if let Some(stop) = GOING.lock().unwrap_or_else(|p| p.into_inner()).as_ref() {
        stop.store(true, Ordering::Relaxed);
    }
}

fn run(program: &Path, words: &[&str], label: &str, limit: Duration, stop: &AtomicBool) -> Result<(), String> {
    let mut command = Command::new(program);
    command.args(words).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    // a key in the environment would sign in with that instead of the member's own account
    for name in crate::env::NEVER_INHERITED.iter().chain(&["XAI_API_KEY", "GEMINI_API_KEY", "GOOGLE_API_KEY"]) {
        command.env_remove(name);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // no console window
    }
    let mut child = command.spawn().map_err(|_| format!("{label} could not be started."))?;
    // held open to the end: a program that also takes a typed code would read a closed one as "cancelled"
    let _typed = child.stdin.take();
    let said = Arc::new(Mutex::new(String::new()));
    let pipes: [Option<Box<dyn Read + Send>>; 2] = [child.stdout.take().map(|p| Box::new(p) as _), child.stderr.take().map(|p| Box::new(p) as _)];
    for pipe in pipes.into_iter().flatten() {
        let said = said.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(pipe).lines().map_while(Result::ok) {
                let mut kept = said.lock().unwrap_or_else(|p| p.into_inner());
                if kept.len() < 16_000 {
                    kept.push_str(&line);
                    kept.push('\n');
                }
            }
        });
    }
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(_)) => {
                std::thread::sleep(Duration::from_millis(100)); // its last line
                return Err(why(&said.lock().unwrap_or_else(|p| p.into_inner()), label));
            }
            Ok(None) if stop.load(Ordering::Relaxed) => {
                crate::automations::actions::kill_tree(&mut child);
                return Err("The sign-in was cancelled.".into());
            }
            Ok(None) if started.elapsed() < limit => std::thread::sleep(Duration::from_millis(150)),
            _ => {
                crate::automations::actions::kill_tree(&mut child);
                return Err("The sign-in was not finished in five minutes, so Castle closed it. Try again.".into());
            }
        }
    }
}

/// The program's own sign-in in the member's browser, then a fresh check of the app.
#[tauri::command]
pub async fn setup_sign_in(cli: Cli) -> Result<crate::setup::CliCheck, String> {
    tauri::async_runtime::spawn_blocking(move || {
        sign_in(cli)?;
        let check = crate::setup::check_cli(cli);
        if check.signed_in == Some(false) { Err(format!("{} finished, but says no one is signed in. Try again.", cli.label())) } else { Ok(check) }
    })
    .await
    .map_err(|_| "The sign-in stopped unexpectedly.".to_string())?
}

#[tauri::command]
pub fn setup_sign_in_cancel() {
    cancel();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failure_is_said_without_an_address_or_a_code() {
        let said = "Open https://auth.example/x?code=SECRET\n\nError: access denied for https://auth.example/?token=SECRET ABCDEFGHIJKLMNOPQRSTUVWXYZABCDEFGHIJKLMNOPQRSTUVWXYZ\n\n";
        let told = why(said, "Gemini");
        assert!(told.contains("access denied") && !told.contains("SECRET") && !told.contains("://") && !told.contains("ABCDEFGH"), "{told}");
        assert_eq!(why("", "Grok"), "Grok did not finish signing in. Try again.");
    }

    #[test]
    fn only_the_two_that_have_it_sign_in_here() {
        assert!(words(Cli::Gemini).is_some() && words(Cli::Grok).is_some() && words(Cli::Claude).is_none() && words(Cli::Codex).is_none());
        assert!(sign_in(Cli::Claude).unwrap_err().contains("Log"));
    }

    #[cfg(windows)]
    #[test]
    fn a_sign_in_ends_well_badly_cancelled_or_late_and_leaves_nothing_running() {
        let cmd = std::path::PathBuf::from(std::env::var("ComSpec").unwrap());
        let long = Duration::from_secs(20);
        let no = AtomicBool::new(false);
        assert_eq!(run(&cmd, &["/d", "/c", "exit 0"], "Test", long, &no), Ok(()));
        assert!(run(&cmd, &["/d", "/c", "echo Error: denied& exit 1"], "Test", long, &no).unwrap_err().ends_with("Error: denied"));
        // both wait on a child of their own, which must go with them
        let wait = ["/d", "/c", "ping -n 30 127.0.0.1 >nul"];
        let started = Instant::now();
        assert!(run(&cmd, &wait, "Test", long, &AtomicBool::new(true)).unwrap_err().contains("cancelled"));
        assert!(run(&cmd, &wait, "Test", Duration::from_millis(300), &no).unwrap_err().contains("five minutes"));
        assert!(started.elapsed() < Duration::from_secs(15));
    }
}
