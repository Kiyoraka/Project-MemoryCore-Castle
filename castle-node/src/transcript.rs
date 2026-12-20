//! A session's transcript: the record the CLI itself keeps of the conversation
//! (`<claude folder>/projects/<project>/<session id>.jsonl`), served as raw bytes from an offset.
//!
//!   GET /sessions/{id}/transcript?offset=N
//!
//! 200, `application/octet-stream`: the bytes from `offset`, at most 4 MB of them. The header
//! `X-Transcript-Size` is the file's whole size now; a reader asks again from `offset + bytes received` until
//! that reaches the size. A session with no record yet answers 200 with nothing and size 0. The bytes are
//! as the CLI wrote them: lines of JSON, and the last line may be half written.
//!
//! Only sessions this node started are served: the id must be a session id and be known to the node.

use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// The most one answer carries.
pub const MAX_PIECE: u64 = 4 * 1024 * 1024;

/// Where the CLI keeps its records: `CLAUDE_CONFIG_DIR`, else `.claude` in the home folder.
pub fn claude_folder() -> Option<PathBuf> {
    if let Some(given) = std::env::var_os("CLAUDE_CONFIG_DIR").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(given));
    }
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).filter(|v| !v.is_empty())?;
    Some(PathBuf::from(home).join(".claude"))
}

/// The record of one session: `<claude folder>/projects/*/<id>.jsonl`. The project folder's name is not
/// guessed; each is looked into. `id` must already be checked as a session id.
pub fn find(claude_folder: &Path, id: &str) -> Option<PathBuf> {
    let name = format!("{id}.jsonl");
    std::fs::read_dir(claude_folder.join("projects")).ok()?.flatten().map(|project| project.path().join(&name)).find(|file| file.is_file())
}

/// The bytes from `offset` (at most `MAX_PIECE`) and the file's size now.
pub fn read_from(file: &Path, offset: u64) -> std::io::Result<(Vec<u8>, u64)> {
    let mut handle = std::fs::File::open(file)?;
    let size = handle.metadata()?.len();
    if offset >= size {
        return Ok((Vec::new(), size));
    }
    handle.seek(SeekFrom::Start(offset))?;
    let mut bytes = Vec::new();
    handle.take((size - offset).min(MAX_PIECE)).read_to_end(&mut bytes)?;
    Ok((bytes, size))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_is_found_in_any_project_folder_and_read_from_an_offset() {
        let root = std::env::temp_dir().join(format!("castle-node-transcript-{}", std::process::id()));
        let id = "3f2b8c1e-0a4d-4e6f-9b7a-2c5d8e1f0a3b";
        std::fs::create_dir_all(root.join("projects").join("-home-node-other")).unwrap();
        std::fs::create_dir_all(root.join("projects").join("-home-node-scratch")).unwrap();
        assert_eq!(find(&root, id), None);
        let file = root.join("projects").join("-home-node-scratch").join(format!("{id}.jsonl"));
        std::fs::write(&file, b"{\"a\":1}\n{\"b\":2}\n").unwrap();
        assert_eq!(find(&root, id), Some(file.clone()));
        assert_eq!(read_from(&file, 0).unwrap(), (b"{\"a\":1}\n{\"b\":2}\n".to_vec(), 16));
        assert_eq!(read_from(&file, 8).unwrap(), (b"{\"b\":2}\n".to_vec(), 16));
        assert_eq!(read_from(&file, 16).unwrap(), (Vec::new(), 16));
        assert_eq!(read_from(&file, 999).unwrap(), (Vec::new(), 16));
        let _ = std::fs::remove_dir_all(root);
    }
}
