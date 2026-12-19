//! The Castle node program that COMMAND puts on the member's other computers: which file goes to which
//! kind of computer, where Castle keeps it, and fetching it on the member's own press (the
//! `worldsmith/helper.rs` way: a pinned release with a SHA-256, a resumable download, a mismatch thrown
//! away). Nothing is fetched before that press, and a file that is not the pinned one is never sent.

use crate::fetch;
use crate::node_runtime::Release;
use serde::Serialize;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};

/// The node release Castle takes (its own tag, `castle-node-v<VERSION>`, built by castle-node.yml).
pub const VERSION: &str = "0.1.0";
/// The event the page hears while the node downloads: { target, done, total }.
pub const INSTALL_EVENT: &str = "castle://node-install";

pub const NOT_RELEASED: &str = "The Castle node isn't released yet, so there is nothing to set up.";

/// The kinds of computer a node is set up on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    Linux,
    Windows,
}

impl Target {
    /// The file's name in the release, and in Castle's own folder.
    pub fn file(self) -> &'static str {
        match self {
            Target::Linux => "castle-node-linux-x64",
            Target::Windows => "castle-node-windows-x64.exe",
        }
    }

    /// The pinned file, once `castle-node-v<VERSION>` is published (its SHA-256 and size go here).
    pub fn release(self) -> Option<Release> {
        match self {
            Target::Linux => None,
            Target::Windows => None,
        }
    }

    /// A developer's own build, before the release exists (debug builds only).
    pub fn override_var(self) -> &'static str {
        match self {
            Target::Linux => "CASTLE_NODE_LINUX",
            Target::Windows => "CASTLE_NODE_WINDOWS",
        }
    }
}

fn url_of(target: Target) -> String {
    format!("https://github.com/Kiyoraka/Project-MemoryCore-Castle/releases/download/castle-node-v{VERSION}/{}", target.file())
}

/// Castle's own folder for this node version.
pub fn home() -> PathBuf {
    let base = crate::settings::disk_folder().unwrap_or_else(std::env::temp_dir);
    base.join("castle-node").join(VERSION)
}

/// The local build a developer named, in a debug build only. Pure on its input.
pub fn local_build(named: Option<String>, debug: bool) -> Option<PathBuf> {
    named.filter(|v| debug && !v.trim().is_empty()).map(|v| PathBuf::from(v.trim()))
}

fn local(target: Target) -> Option<PathBuf> {
    local_build(std::env::var(target.override_var()).ok(), cfg!(debug_assertions))
}

/// Where the program for `target` is: the local build when one is named, else Castle's own folder.
pub fn path(target: Target) -> PathBuf {
    local(target).unwrap_or_else(|| home().join(target.file()))
}

/// Whether `file` is the pinned release (or the named local build). Checked before every setup, so a
/// file an antivirus swapped or a half-written one is never sent.
pub fn trusted_at(file: &Path, release: Option<&Release>, is_local: bool) -> bool {
    if !file.is_file() {
        return false;
    }
    if is_local {
        return true;
    }
    match release {
        Some(r) => std::fs::read(file).map(|bytes| fetch::matches(&bytes, r.sha256)).unwrap_or(false),
        None => false,
    }
}

/// The program for `target`, ready to send, or None.
pub fn ready(target: Target) -> Option<PathBuf> {
    let file = path(target);
    trusted_at(&file, target.release().as_ref(), local(target).is_some()).then_some(file)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetState {
    pub target: Target,
    pub released: bool,
    pub local: bool,
    pub ready: bool,
}

pub fn state(target: Target) -> TargetState {
    TargetState { target, released: target.release().is_some(), local: local(target).is_some(), ready: ready(target).is_some() }
}

/// The program for `target`, fetched now when it is not here yet: kept only when it is exactly the
/// pinned file.
pub fn get(app: &AppHandle, target: Target) -> Result<PathBuf, String> {
    if let Some(file) = ready(target) {
        return Ok(file);
    }
    let Some(release) = target.release() else { return Err(NOT_RELEASED.into()) };
    let dir = home();
    std::fs::create_dir_all(&dir).map_err(|_| "A folder for the Castle node could not be made.".to_string())?;
    let part = dir.join(format!("{}.part", target.file()));
    let events = app.clone();
    let bytes = fetch::download_resumable(&url_of(target), release.bytes, "The Castle node", &part, move |done, total| {
        let _ = events.emit(INSTALL_EVENT, serde_json::json!({ "target": target, "done": done, "total": total }));
    })?;
    if !fetch::matches(&bytes, release.sha256) {
        fetch::discard(&part);
        return Err("The download did not match the Castle node's checksum, so Castle threw it away.".into());
    }
    let temp = dir.join(format!("{}.partial", target.file()));
    std::fs::write(&temp, &bytes).map_err(|_| "The Castle node could not be saved.".to_string())?;
    let file = dir.join(target.file());
    std::fs::rename(&temp, &file).map_err(|_| "The Castle node could not be saved.".to_string())?;
    fetch::discard(&part);
    Ok(file)
}

/// The node program for both kinds of computer: released, a developer's build, here already.
#[tauri::command]
pub fn command_node_program() -> Vec<TargetState> {
    vec![state(Target::Linux), state(Target::Windows)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_local_build_counts_only_in_a_debug_build_and_only_when_named() {
        assert_eq!(local_build(Some("D:\\build\\castle-node".into()), true), Some(PathBuf::from("D:\\build\\castle-node")));
        assert_eq!(local_build(Some("D:\\build\\castle-node".into()), false), None, "a release build never sends a named file");
        assert_eq!(local_build(Some("  ".into()), true), None);
        assert_eq!(local_build(None, true), None);
    }

    #[test]
    fn only_the_pinned_file_is_trusted() {
        let dir = std::env::temp_dir().join(format!("castle-node-release-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join(Target::Linux.file());
        std::fs::write(&file, b"the node").unwrap();
        let sha = fetch::sha256_hex(b"the node");
        let pinned = Release { file: Target::Linux.file(), sha256: Box::leak(sha.into_boxed_str()), bytes: 8 };
        let other = Release { sha256: "0000", ..pinned };
        assert!(trusted_at(&file, Some(&pinned), false));
        assert!(!trusted_at(&file, Some(&other), false), "a file that is not the release is never sent");
        assert!(!trusted_at(&file, None, false), "nothing is trusted before a release is pinned");
        assert!(trusted_at(&file, None, true), "a developer's named local build is");
        assert!(!trusted_at(&dir.join("missing"), Some(&pinned), false));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_release_comes_from_the_nodes_own_tag() {
        assert_eq!(url_of(Target::Linux), "https://github.com/Kiyoraka/Project-MemoryCore-Castle/releases/download/castle-node-v0.1.0/castle-node-linux-x64");
        assert_eq!(url_of(Target::Windows), "https://github.com/Kiyoraka/Project-MemoryCore-Castle/releases/download/castle-node-v0.1.0/castle-node-windows-x64.exe");
    }
}
