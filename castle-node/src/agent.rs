//! `castle-node-agent`: the node with no window. With no words it serves (Task Scheduler and the Start menu start
//! it so). It also takes the few commands the installer and the Start menu run, so that nothing flashes a console
//! window and the installer needs no helper of its own:
//!
//!   castle-node-agent [--data <folder>]                    serve
//!   castle-node-agent [--data <folder>] start | stop       the node, now
//!   castle-node-agent [--data <folder>] autostart on|off   the task at this user's sign-in
//!
//! Every other command is `castle-node`'s. With no console to write to, it puts why it failed in agent.log in the
//! data folder.

#![cfg_attr(windows, windows_subsystem = "windows")]

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use castle_node::config::{default_data_folder, NodeOptions};
use castle_node::App;

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let data = match args.iter().position(|a| a == "--data") {
        Some(at) if at + 1 < args.len() => {
            let folder = PathBuf::from(args.remove(at + 1));
            args.remove(at);
            Some(folder)
        }
        _ => None,
    };
    let folder = NodeOptions::load(data.as_deref()).map(|o| o.data_folder).unwrap_or_else(|_| data.clone().unwrap_or_else(default_data_folder));
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let usual = default_data_folder();
    let result = match words.as_slice() {
        [] | ["serve"] => NodeOptions::load(data.as_deref()).and_then(App::open).and_then(castle_node::serve::serve),
        ["start"] => castle_node::install::start_agent(&folder, &usual).map(|_| ()),
        ["stop"] => castle_node::install::stop(&folder).map(|_| ()),
        ["autostart", "on"] => std::env::current_exe()
            .map_err(|e| format!("This program could not find itself: {e}"))
            .and_then(|me| castle_node::autostart::on(&me, (folder != usual).then_some(folder.as_path())))
            .map(|_| ()),
        ["autostart", "off"] => castle_node::autostart::off().map(|_| ()),
        _ => Err(format!("castle-node-agent does not know `{}`. It takes: start, stop, autostart on|off (or nothing, to serve).", words.join(" "))),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => said(&folder, &words.join(" "), &why),
    }
}

fn said(folder: &PathBuf, what: &str, why: &str) -> ExitCode {
    let _ = std::fs::create_dir_all(folder);
    if let Ok(mut log) = std::fs::OpenOptions::new().create(true).append(true).open(folder.join("agent.log")) {
        let what = if what.is_empty() { "serve" } else { what };
        let _ = writeln!(log, "{} castle-node-agent {what}: {why}", castle_node::clock::now());
    }
    ExitCode::FAILURE
}
