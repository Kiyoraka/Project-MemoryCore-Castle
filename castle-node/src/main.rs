//! The node's command line.
//!
//!   castle-node [--data <folder>] serve
//!   castle-node [--data <folder>] rig add <name> [--approver]
//!   castle-node [--data <folder>] rig list
//!   castle-node [--data <folder>] rig remove <name>
//!   castle-node [--data <folder>] memory boot|list|show|save|status ...   (a session calls it as node-memory)
//!   castle-node [--data <folder>] pair
//!   castle-node [--data <folder>] install | prepare | uninstall           (Windows; a double-click = install)
//!   castle-node [--data <folder>] start | stop | autostart on|off|status  (Windows, the MSI's program)
//!   castle-node [--data <folder>] pair --wait                             (the Start menu's pairing code window)
//!   castle-node version

use std::path::PathBuf;
use std::process::ExitCode;

use castle_node::config::NodeOptions;
use castle_node::{memory_cli, App};

const USAGE: &str = "usage: castle-node [--data <folder>] serve | rig add <name> [--approver] | rig list | rig remove <name> | pair [--wait] | install | prepare | uninstall | start | stop | autostart on|off|status | version";

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut data: Option<PathBuf> = None;
    if let Some(at) = args.iter().position(|a| a == "--data") {
        if at + 1 >= args.len() {
            eprintln!("--data needs a folder.");
            return ExitCode::from(2);
        }
        data = Some(PathBuf::from(args.remove(at + 1)));
        args.remove(at);
    }
    if args.first().is_some_and(|a| a == "memory") {
        // Opens node.db beside the running node; never starts the server, never makes a database.
        return match NodeOptions::load(data.as_deref()) {
            Ok(options) => ExitCode::from(memory_cli::run(&args[1..], &options, &mut std::io::stdout().lock(), &mut std::io::stdin().lock()) as u8),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::FAILURE
            }
        };
    }
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    // A double-click on Windows: no words, no folder. It installs, shows the code and waits for Enter.
    let double_click = cfg!(windows) && words.is_empty() && data.is_none();
    if double_click || words.as_slice() == ["install"] {
        let result = install(data);
        if let Err(message) = &result {
            eprintln!("{message}");
        }
        if double_click {
            println!();
            println!("Press Enter to close this window.");
            let _ = std::io::stdin().read_line(&mut String::new());
        }
        return if result.is_ok() { ExitCode::SUCCESS } else { ExitCode::FAILURE };
    }
    let result = match words.as_slice() {
        ["version"] => {
            println!("{}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        [] | ["serve"] => open(data).and_then(castle_node::serve::serve),
        ["uninstall"] => uninstall(data),
        ["prepare"] => prepare(data),
        ["rig", "add", name] => open(data).and_then(|app| rig_add(&app, name, false)),
        ["rig", "add", name, "--approver"] | ["rig", "add", "--approver", name] => open(data).and_then(|app| rig_add(&app, name, true)),
        ["rig", "list"] => open(data).and_then(|app| rig_list(&app)),
        ["rig", "remove", name] => open(data).and_then(|app| rig_remove(&app, name)),
        ["pair"] => open(data).and_then(|app| pair_code(&app)),
        ["pair", "--wait"] => {
            // the Start menu's window: it stays until the member has read the code
            let result = open(data).and_then(|app| pair_code(&app));
            if let Err(message) = &result {
                eprintln!("{message}");
            }
            println!();
            println!("Press Enter to close this window.");
            let _ = std::io::stdin().read_line(&mut String::new());
            result
        }
        ["start"] => start(data),
        ["stop"] => stop(data),
        ["autostart", "on"] => autostart_on(data),
        ["autostart", "off"] => castle_node::autostart::off().map(|was| {
            println!("{}", if was { "The node no longer starts when you sign in." } else { "The node was not set to start when you sign in." });
        }),
        ["autostart", "status"] => castle_node::autostart::status().map(|task| match task {
            Some(name) => println!("The node starts when you sign in (Task Scheduler: {name})."),
            None => println!("The node does not start by itself. Turn it on with: castle-node autostart on"),
        }),
        _ => Err(USAGE.to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn open(data: Option<PathBuf>) -> Result<std::sync::Arc<App>, String> {
    App::open(NodeOptions::load(data.as_deref())?)
}

fn rig_add(app: &App, name: &str, approver: bool) -> Result<(), String> {
    let key = app.rigs.add(name, approver)?;
    println!("Rig {name} is made{}.", if approver { ", an approver" } else { "" });
    println!("Its key, shown this once (the node keeps only its hash):");
    println!("{key}");
    Ok(())
}

fn rig_list(app: &App) -> Result<(), String> {
    let rows = app.rigs.list()?;
    if rows.is_empty() {
        println!("No rigs yet. Make one with: rig add <name>");
        return Ok(());
    }
    println!("{:<24} {:<9} {:<34} {:<34} {}", "name", "approver", "created", "last seen", "revoked");
    for r in rows {
        println!(
            "{:<24} {:<9} {:<34} {:<34} {}",
            r.name,
            if r.approver { "yes" } else { "no" },
            r.created_utc,
            r.last_seen_utc.as_deref().unwrap_or("never"),
            r.revoked_utc.as_deref().unwrap_or("no")
        );
    }
    Ok(())
}

fn install(data: Option<PathBuf>) -> Result<(), String> {
    let folder = NodeOptions::load(data.as_deref())?.data_folder;
    let usual = castle_node::config::default_data_folder();
    println!("Setting up Castle's node on this computer...");
    let done = castle_node::install::install(&folder, &usual, true)?;
    println!("The node runs until you sign out or restart Windows; double-click castle-node.exe to start it again.");
    println!("On a computer where Castle runs, Castle can start it for you instead (COMMAND > This computer is a node).");
    if done.kept_settings {
        println!("Its settings were kept (port {}).", done.port);
    }
    println!();
    let app = App::open(NodeOptions::load(Some(&folder))?)?;
    pair_code(&app)?;
    println!();
    println!("Its data folder: {}", folder.display());
    println!("To take it off this computer: castle-node uninstall");
    Ok(())
}

/// Castle's "This computer is a node": everything `install` does but the start, then the port and addresses
/// printed for Castle to read (`PORT=` and `URLS=` lines), since Castle runs the node itself.
fn prepare(data: Option<PathBuf>) -> Result<(), String> {
    let folder = NodeOptions::load(data.as_deref())?.data_folder;
    let done = castle_node::install::install(&folder, &castle_node::config::default_data_folder(), false)?;
    println!("PORT={}", done.port);
    println!("URLS={}", done.urls);
    println!("PROGRAM={}", castle_node::install::program_in(&folder).display());
    Ok(())
}

/// The MSI's Start menu "Start Castle node" and its last step: the windowless agent, now.
fn start(data: Option<PathBuf>) -> Result<(), String> {
    let usual = castle_node::config::default_data_folder();
    let folder = NodeOptions::load(data.as_deref())?.data_folder;
    let done = castle_node::install::start_agent(&folder, &usual)?;
    println!("The node runs (port {}): {}", done.port, done.urls);
    Ok(())
}

fn stop(data: Option<PathBuf>) -> Result<(), String> {
    let folder = NodeOptions::load(data.as_deref())?.data_folder;
    castle_node::install::stop(&folder)?;
    println!("The node is stopped. It starts again when you sign in, if autostart is on.");
    Ok(())
}

/// The task at sign-in runs the agent beside this program, with this data folder.
fn autostart_on(data: Option<PathBuf>) -> Result<(), String> {
    let usual = castle_node::config::default_data_folder();
    let folder = NodeOptions::load(data.as_deref())?.data_folder;
    let me = std::env::current_exe().map_err(|e| format!("This program could not find itself: {e}"))?;
    let agent = castle_node::install::agent_beside(&me);
    let other = (folder != usual).then_some(folder.as_path());
    let name = castle_node::autostart::on(&agent, other)?;
    println!("The node starts when you sign in (Task Scheduler: {name}).");
    Ok(())
}

fn uninstall(data: Option<PathBuf>) -> Result<(), String> {
    let folder = NodeOptions::load(data.as_deref())?.data_folder;
    castle_node::install::uninstall(&folder, &castle_node::config::default_data_folder())?;
    println!("The node is stopped and its program is taken away.");
    println!("Its data (settings, rigs, projects) stays in {}: remove that folder yourself if you want it gone.", folder.display());
    Ok(())
}

fn pair_code(app: &App) -> Result<(), String> {
    let (code, _) = app.rigs.new_pair_code()?;
    println!("Pairing code: {code}");
    println!("Type it into Castle (COMMAND > Add a node > I have a pairing code) within {} minutes.", castle_node::rigs::PAIR_LIFETIME_SECS / 60);
    println!("It works once. The first Castle to pair becomes this node's main Castle.");
    for url in app.options.urls.split(';').map(str::trim).filter(|u| !u.is_empty()) {
        println!("This node: {url}");
    }
    Ok(())
}

fn rig_remove(app: &App, name: &str) -> Result<(), String> {
    if app.rigs.remove(name)? {
        println!("Rig {name} is revoked. Its next request gets 401.");
        Ok(())
    } else {
        Err(format!("There is no rig named {name} to revoke (or it was revoked before)."))
    }
}

