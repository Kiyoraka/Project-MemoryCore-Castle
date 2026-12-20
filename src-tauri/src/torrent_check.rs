//! The Sentinel at the torrents' quarantine door (BROWSER's TORRENTS, mapped from the Alice Keep's
//! Phase 22, the Castle's S-1202-7): a finished torrent waits in its own folder until the Sentinel says
//! clean or held. The rules read the file list (pure), locked archives are read from their first
//! bytes, and the system's own virus scanner (Windows Defender) looks at the folder last. Any reason at
//! all holds it, and a scanner that could not be asked is a reason (a Mac has none Castle can call, so
//! its torrents stay held for the member to open themselves). Each reason is one plain line. Nothing
//! about a torrent is ever shared with the Aegis Network.

use serde::Serialize;
use std::collections::HashSet;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Verdict {
    pub clean: bool,
    pub reasons: Vec<String>,
}

/// The most reasons one verdict carries.
const MAX_REASONS: usize = 8;

const PROGRAM: [&str; 13] = ["exe", "scr", "bat", "cmd", "com", "pif", "lnk", "msi", "vbs", "js", "ps1", "hta", "jar"];
const VIDEO: [&str; 6] = ["mp4", "mkv", "avi", "mov", "webm", "m4v"];
const AUDIO: [&str; 7] = ["mp3", "flac", "wav", "m4a", "ogg", "aac", "opus"];
const IMAGE: [&str; 5] = ["jpg", "jpeg", "png", "gif", "webp"];
const DOCS: [&str; 5] = ["pdf", "epub", "mobi", "srt", "ass"];
const FONTS: [&str; 4] = ["ttf", "otf", "woff", "woff2"];
/// Readmes that ride along with anything (a program's own `readme.txt` too): they never make a
/// torrent "media", so an installer with its readme is not called a book.
const FILLER: [&str; 2] = ["txt", "nfo"];

/// Words in a torrent's name that promise a film or an album.
const MEDIA_WORDS: [&str; 13] =
    ["1080p", "720p", "2160p", "4k", "bluray", "webrip", "web-dl", "x264", "x265", "hevc", "album", "flac", "mp3"];

/// Name-flipping and isolate controls that make `exe.mp4` look like `4pm.exe`.
const BIDI: [char; 6] = ['\u{202E}', '\u{202D}', '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}'];

const ONE_MB: u64 = 1024 * 1024;

/// How long Defender may take on one torrent before she gives up and holds it.
const DEFENDER_CAP: Duration = Duration::from_secs(15 * 60);

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Video,
    Audio,
    Image,
    Docs,
    Fonts,
}

impl Kind {
    const ALL: [Kind; 5] = [Kind::Video, Kind::Audio, Kind::Fonts, Kind::Docs, Kind::Image];

    fn of(ext: &str) -> Option<Kind> {
        if VIDEO.contains(&ext) {
            Some(Kind::Video)
        } else if AUDIO.contains(&ext) {
            Some(Kind::Audio)
        } else if IMAGE.contains(&ext) {
            Some(Kind::Image)
        } else if DOCS.contains(&ext) {
            Some(Kind::Docs)
        } else if FONTS.contains(&ext) {
            Some(Kind::Fonts)
        } else {
            None
        }
    }

    fn word(self) -> &'static str {
        match self {
            Kind::Video => "film",
            Kind::Audio => "music album",
            Kind::Fonts => "font pack",
            Kind::Docs => "book",
            Kind::Image => "picture set",
        }
    }
}

/// The last part of a relative path, whichever slash it uses.
fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// The lower-case extension of a file name, without the dot.
fn ext_of(name: &str) -> Option<String> {
    let (stem, ext) = name.rsplit_once('.')?;
    if stem.is_empty() || ext.is_empty() {
        return None;
    }
    Some(ext.to_ascii_lowercase())
}

fn without_bidi(name: &str) -> String {
    name.chars().filter(|c| !BIDI.contains(c)).collect()
}

fn is_program(ext: &str) -> bool {
    PROGRAM.contains(&ext)
}

fn is_media_or_doc(ext: &str) -> bool {
    Kind::of(ext).is_some() || FILLER.contains(&ext)
}

/// Adds a reason once, and only while there is room.
fn push_reason(reasons: &mut Vec<String>, reason: String) {
    if reasons.len() < MAX_REASONS && !reasons.contains(&reason) {
        reasons.push(reason);
    }
}

/// Her rules on the file list (PURE, no disk access): `files` are (path relative to the torrent's
/// folder using '/' or '\\', size in bytes); `name` is the torrent's name.
pub fn rules(files: &[(String, u64)], name: &str) -> Vec<String> {
    let mut reasons = Vec::new();

    // 1. A program inside a media/document torrent.
    let mut program_exts: Vec<String> = Vec::new();
    let mut counted = 0usize; // the other files, readmes left out
    let mut media = 0usize;
    let mut bytes = [0u64; 5];
    for (path, size) in files {
        let Some(ext) = ext_of(file_name(path)) else {
            counted += 1;
            continue;
        };
        if is_program(&ext) {
            if !program_exts.contains(&ext) {
                program_exts.push(ext);
            }
        } else if !FILLER.contains(&ext.as_str()) {
            counted += 1;
            if let Some(kind) = Kind::of(&ext) {
                media += 1;
                let at = Kind::ALL.iter().position(|k| *k == kind).unwrap_or(0);
                bytes[at] = bytes[at].saturating_add(*size);
            }
        }
    }
    if !program_exts.is_empty() && media > 0 && media * 2 > counted {
        // The kind is the one holding most of the media's bytes (a film's .mkv outweighs its
        // .srt, .jpg and .nfo), and only when it holds more than half of them.
        let total: u64 = bytes.iter().sum();
        let (at, top) = bytes.iter().enumerate().max_by_key(|(_, b)| **b).map(|(i, b)| (i, *b)).unwrap_or((0, 0));
        let kind = if top.saturating_mul(2) > total { Kind::ALL[at].word() } else { "download" };
        for ext in &program_exts {
            push_reason(&mut reasons, format!("an .{ext} inside a {kind}"));
        }
    }

    for (path, _) in files {
        let raw = file_name(path);
        let shown = without_bidi(raw);

        // 2. A double extension: a media/doc extension right before a program extension.
        let parts: Vec<String> = raw.split('.').map(|p| without_bidi(p).to_ascii_lowercase()).collect();
        if parts.len() >= 3 {
            let last = &parts[parts.len() - 1];
            let before = &parts[parts.len() - 2];
            if is_program(last) && is_media_or_doc(before) {
                push_reason(&mut reasons, format!("a hidden program: {shown}"));
            }
        }

        // 3. A right-to-left override or isolate in the name.
        if raw.chars().any(|c| BIDI.contains(&c)) {
            push_reason(&mut reasons, format!("a disguised name: {shown}"));
        }
    }

    // 4. A "film" or "album" with nothing in it.
    let lower = name.to_lowercase();
    if MEDIA_WORDS.iter().any(|w| lower.contains(w)) {
        let largest = files.iter().map(|(_, s)| *s).max().unwrap_or(0);
        if largest < ONE_MB {
            push_reason(&mut reasons, "a film or album whose largest file is under 1 MB".to_string());
        }
    }

    reasons
}

/// Reads up to `limit` bytes from the start of a file.
fn head(file: &mut File, limit: u64) -> std::io::Result<Vec<u8>> {
    let mut buf = Vec::new();
    file.take(limit).read_to_end(&mut buf)?;
    Ok(buf)
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// A RAR5 variable-length integer: seven bits a byte, high bit means more.
fn vint(buf: &[u8], at: &mut usize) -> Option<u64> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let byte = *buf.get(*at)?;
        *at += 1;
        value |= u64::from(byte & 0x7F) << shift;
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    None
}

const ZIP_SIG: &[u8] = b"PK\x03\x04";
const RAR5_SIG: &[u8] = b"Rar!\x1A\x07\x01\x00";
const RAR4_SIG: &[u8] = b"Rar!\x1A\x07\x00";
const SEVEN_SIG: &[u8] = b"7z\xBC\xAF\x27\x1C";
const SEVEN_AES: &[u8] = &[0x06, 0xF1, 0x07, 0x01];

/// zip: bit 0 of the first local file header's general-purpose flags (offset 6, u16 LE).
fn zip_locked(buf: &[u8]) -> bool {
    buf.len() >= 8 && buf.starts_with(ZIP_SIG) && u16::from_le_bytes([buf[6], buf[7]]) & 0x0001 != 0
}

/// RAR5: an archive-encryption header (type 4) means every header is locked; otherwise the first
/// file header (type 2) carrying a file-encryption extra record (type 1) means its contents are.
fn rar5_locked(buf: &[u8]) -> bool {
    let mut at = RAR5_SIG.len();
    for _ in 0..8 {
        let start = at;
        at += 4; // header CRC32
        let Some(size) = vint(buf, &mut at) else { return false };
        let body = at;
        let Some(end) = body.checked_add(size as usize) else { return false };
        let Some(kind) = vint(buf, &mut at) else { return false };
        let Some(flags) = vint(buf, &mut at) else { return false };
        let extra = if flags & 0x0001 != 0 { vint(buf, &mut at).unwrap_or(0) } else { 0 };
        let data = if flags & 0x0002 != 0 { vint(buf, &mut at).unwrap_or(0) } else { 0 };
        match kind {
            4 => return true,
            2 => {
                // The extra area is the last `extra` bytes of the header.
                if extra == 0 || end > buf.len() || (extra as usize) > end - body {
                    return false;
                }
                let mut rec = end - extra as usize;
                while rec < end {
                    let Some(rec_size) = vint(buf, &mut rec) else { return false };
                    let rec_body = rec;
                    let Some(rec_type) = vint(buf, &mut rec) else { return false };
                    if rec_type == 1 {
                        return true;
                    }
                    rec = rec_body + rec_size as usize;
                }
                return false;
            }
            5 => return false, // end of archive
            _ => {}
        }
        let Some(next) = end.checked_add(data as usize) else { return false };
        if next <= start || next >= buf.len() {
            return false;
        }
        at = next;
    }
    false
}

/// RAR4: the main header's 0x0080 flag means locked headers; the first file header's 0x0004 flag
/// means a locked file.
fn rar4_locked(buf: &[u8]) -> bool {
    let main = RAR4_SIG.len();
    if buf.len() < main + 7 || buf[main + 2] != 0x73 {
        return false;
    }
    let flags = u16::from_le_bytes([buf[main + 3], buf[main + 4]]);
    if flags & 0x0080 != 0 {
        return true;
    }
    let next = main + u16::from_le_bytes([buf[main + 5], buf[main + 6]]) as usize;
    buf.len() >= next + 5 && buf[next + 2] == 0x74 && u16::from_le_bytes([buf[next + 3], buf[next + 4]]) & 0x0004 != 0
}

/// Whether an archive at this path is password-locked: zip (first local header's flag bit 0), RAR5
/// and RAR4 (see above), and 7z by a simple heuristic: the 7z signature plus the AES coder id
/// `06 F1 07 01` somewhere in the first or last 1 MB. A 7z keeps its header at the end and may pack
/// it, so that heuristic can miss a locked one and, rarely, flag a plain one. False on any read error.
pub fn locked_archive(path: &Path) -> bool {
    let Ok(mut file) = File::open(path) else { return false };
    let Ok(buf) = head(&mut file, ONE_MB) else { return false };
    if buf.starts_with(ZIP_SIG) {
        return zip_locked(&buf);
    }
    if buf.starts_with(RAR5_SIG) {
        return rar5_locked(&buf);
    }
    if buf.starts_with(RAR4_SIG) {
        return rar4_locked(&buf);
    }
    if buf.starts_with(SEVEN_SIG) {
        if contains(&buf, SEVEN_AES) {
            return true;
        }
        let Ok(len) = file.metadata().map(|m| m.len()) else { return false };
        if len > ONE_MB {
            let from = len.saturating_sub(ONE_MB).max(ONE_MB.saturating_sub(SEVEN_AES.len() as u64));
            if file.seek(SeekFrom::Start(from)).is_ok() {
                if let Ok(tail) = head(&mut file, ONE_MB) {
                    return contains(&tail, SEVEN_AES);
                }
            }
        }
    }
    false
}

/// The threat Defender named in its output: a `Threat : <name>` line, or a line with "found" that
/// carries a name shaped like `Type:Platform/Family`.
fn threat_in(stdout: &str) -> Option<String> {
    for line in stdout.lines() {
        if let Some((key, value)) = line.split_once(':') {
            let value = value.trim();
            if key.trim().eq_ignore_ascii_case("threat") && !value.is_empty() {
                return Some(value.to_string());
            }
        }
    }
    for line in stdout.lines() {
        if !line.to_ascii_lowercase().contains("found") {
            continue;
        }
        for word in line.split_whitespace() {
            let word = word.trim_matches(|c: char| c == ',' || c == '.' || c == '"' || c == '\'');
            if let Some((kind, rest)) = word.split_once(':') {
                if kind.len() > 1 && kind.chars().all(|c| c.is_ascii_alphabetic()) && rest.contains('/') {
                    return Some(word.to_string());
                }
            }
        }
    }
    None
}

/// What a computer without a scanner Castle can call says (a Mac).
#[cfg_attr(windows, allow(dead_code))]
pub const NO_SCANNER: &str = "no virus scanner on this computer could look at it";

/// Defender's command-line scanner under Program Files.
#[cfg(windows)]
fn scanner() -> Option<std::path::PathBuf> {
    ["ProgramFiles", "ProgramW6432"]
        .iter()
        .filter_map(|var| std::env::var_os(var))
        .map(|root| Path::new(&root).join("Windows Defender").join("MpCmdRun.exe"))
        .find(|p| p.is_file())
}

/// Windows Defender on a folder: Ok(None) clean, Ok(Some(threat)) a threat named, Err(reason) when it
/// could not be asked.
pub fn defender(folder: &Path) -> Result<Option<String>, String> {
    #[cfg(windows)]
    return defender_on(folder);
    #[cfg(not(windows))]
    {
        let _ = folder;
        Err(NO_SCANNER.to_string())
    }
}

/// Windows Defender's scan of the folder (see [`defender`]).
#[cfg(windows)]
fn defender_on(folder: &Path) -> Result<Option<String>, String> {
    let exe = scanner().ok_or_else(|| "Defender's scanner is not on this PC".to_string())?;
    let mut cmd = Command::new(exe);
    cmd.arg("-Scan")
        .arg("-ScanType")
        .arg("3")
        .arg("-File")
        .arg(folder)
        .arg("-DisableRemediation")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW; platform: windows-only
    }
    let mut child = cmd.spawn().map_err(|e| format!("Defender could not be started ({e})"))?;

    // Drained on their own threads so a long report can never fill the pipe and stall the scan.
    let drain = |pipe: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut text = String::new();
            if let Some(mut p) = pipe {
                let mut raw = Vec::new();
                let _ = p.read_to_end(&mut raw);
                text = String::from_utf8_lossy(&raw).into_owned();
            }
            text
        })
    };
    let out = drain(child.stdout.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    let err = drain(child.stderr.take().map(|p| Box::new(p) as Box<dyn Read + Send>));

    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() >= DEFENDER_CAP => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("Defender took longer than 15 minutes".to_string());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(500)),
            Err(e) => return Err(format!("Defender could not be watched ({e})")),
        }
    };
    let stdout = out.join().unwrap_or_default();
    let _ = err.join();

    match status.code() {
        Some(0) => Ok(None),
        Some(2) => Ok(Some(threat_in(&stdout).unwrap_or_else(|| "a threat Defender found".to_string()))),
        Some(code) => Err(format!("Defender could not scan it (exit {code})")),
        None => Err("Defender could not scan it (exit unknown)".to_string()),
    }
}

/// Every file under the folder as (relative path with '/', size). Links are not followed.
fn listing(folder: &Path) -> std::io::Result<Vec<(String, u64)>> {
    let mut files = Vec::new();
    let mut stack = vec![(folder.to_path_buf(), String::new())];
    let mut first = true;
    while let Some((dir, prefix)) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(e) => e,
            Err(e) if first => return Err(e),
            Err(_) => continue,
        };
        first = false;
        for entry in entries.flatten() {
            let Ok(meta) = std::fs::symlink_metadata(entry.path()) else { continue };
            let name = entry.file_name().to_string_lossy().into_owned();
            let rel = if prefix.is_empty() { name } else { format!("{prefix}/{name}") };
            if meta.file_type().is_symlink() {
                files.push((rel, 0));
            } else if meta.is_dir() {
                stack.push((entry.path(), rel));
            } else {
                files.push((rel, meta.len()));
            }
        }
    }
    files.sort();
    Ok(files)
}

/// The whole check on a finished torrent's folder: walk the files (relative paths + sizes), rules(),
/// locked archives, then defender(). Clean only when no reason at all.
pub fn check(folder: &Path, name: &str) -> Verdict {
    let mut found: Vec<String> = Vec::new();
    match listing(folder) {
        Ok(files) => {
            found.extend(rules(&files, name));
            for (rel, _) in &files {
                let ext = ext_of(file_name(rel)).unwrap_or_default();
                if matches!(ext.as_str(), "zip" | "rar" | "7z") && locked_archive(&folder.join(rel)) {
                    found.push(format!("a password-locked archive: {}", without_bidi(file_name(rel))));
                }
            }
        }
        Err(e) => found.push(format!("the torrent's folder could not be read ({e})")),
    }
    // Defender's word goes first so the cap can never drop it.
    let mut reasons = Vec::new();
    match defender(folder) {
        Ok(None) => {}
        Ok(Some(threat)) => push_reason(&mut reasons, format!("Defender found {threat}")),
        Err(e) => push_reason(&mut reasons, e),
    }
    let mut seen: HashSet<String> = reasons.iter().cloned().collect();
    for r in found {
        if seen.insert(r.clone()) {
            push_reason(&mut reasons, r);
        }
    }
    Verdict { clean: reasons.is_empty(), reasons }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn files(list: &[(&str, u64)]) -> Vec<(String, u64)> {
        list.iter().map(|(p, s)| (p.to_string(), *s)).collect()
    }

    fn temp(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("castle_torrent_check_{tag}_{}_{nanos}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A minimal zip local file header for one stored, empty file named "a.txt".
    fn zip_bytes(flags: u16) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(ZIP_SIG);
        b.extend_from_slice(&20u16.to_le_bytes()); // version needed
        b.extend_from_slice(&flags.to_le_bytes()); // general-purpose flags
        b.extend_from_slice(&0u16.to_le_bytes()); // method: stored
        b.extend_from_slice(&0u16.to_le_bytes()); // time
        b.extend_from_slice(&0u16.to_le_bytes()); // date
        b.extend_from_slice(&0u32.to_le_bytes()); // crc32
        b.extend_from_slice(&0u32.to_le_bytes()); // compressed size
        b.extend_from_slice(&0u32.to_le_bytes()); // uncompressed size
        b.extend_from_slice(&5u16.to_le_bytes()); // name length
        b.extend_from_slice(&0u16.to_le_bytes()); // extra length
        b.extend_from_slice(b"a.txt");
        b
    }

    #[test]
    fn font_pack_with_a_hidden_exe() {
        let list = files(&[("fonts/arial.ttf", 300_000), ("fonts/times.otf", 280_000), ("fonts/arial.ttf.exe", 2_000_000)]);
        let r = rules(&list, "Classic Fonts Pack");
        assert!(r.contains(&"a hidden program: arial.ttf.exe".to_string()), "{r:?}");
        assert!(r.contains(&"an .exe inside a font pack".to_string()), "{r:?}");
    }

    #[test]
    fn a_plain_film_has_no_reasons() {
        let list = files(&[("Movie.2024.1080p.mkv", 2_500_000_000), ("sample.txt", 400)]);
        assert!(rules(&list, "Movie.2024.1080p.WEBRip.x264").is_empty());
    }

    #[test]
    fn an_empty_film_is_named() {
        let list = files(&[("Movie.2024.1080p.mkv", 300_000), ("info.nfo", 2_000)]);
        let r = rules(&list, "Movie.2024.1080p.BluRay");
        assert_eq!(r, vec!["a film or album whose largest file is under 1 MB".to_string()]);
    }

    #[test]
    fn a_film_with_a_program_is_named_a_film() {
        let list = files(&[("Movie.mkv", 2_000_000_000), ("Movie.srt", 90_000), ("cover.jpg", 200_000), ("codec.exe", 500_000)]);
        assert_eq!(rules(&list, "Movie 2024"), vec!["an .exe inside a film".to_string()]);
    }

    #[test]
    fn a_right_to_left_name_is_disguised() {
        let list = files(&[("photos/holiday\u{202E}gpj.exe", 50_000), ("photos/a.jpg", 900_000), ("photos/b.jpg", 900_000)]);
        let r = rules(&list, "Holiday pictures");
        assert!(r.contains(&"a disguised name: holidaygpj.exe".to_string()), "{r:?}");
        assert!(r.contains(&"an .exe inside a picture set".to_string()), "{r:?}");
    }

    #[test]
    fn an_all_program_torrent_has_no_program_inside_reason() {
        let list = files(&[("setup.exe", 80_000_000), ("readme.txt", 1_000)]);
        let r = rules(&list, "Some Tool Installer");
        assert!(!r.iter().any(|x| x.contains("inside a")), "{r:?}");
        assert!(r.is_empty(), "{r:?}");
    }

    #[test]
    fn backslash_paths_and_the_cap() {
        let mut list = vec![("music\\a.mp3".to_string(), 5_000_000)];
        for i in 0..12 {
            list.push((format!("music\\song{i}.mp3.scr"), 10_000));
        }
        list.push(("music\\b.mp3".to_string(), 5_000_000));
        let r = rules(&list, "Best Of");
        assert_eq!(r.len(), MAX_REASONS);
        assert!(r.contains(&"a hidden program: song0.mp3.scr".to_string()), "{r:?}");
    }

    #[test]
    fn threat_is_read_from_defender_output() {
        let out = "Scan starting...\r\nScan finished.\r\nScanning C:\\Users\\x\\Downloads\\q found 1 threats.\r\n\r\n\
<===========================LIST OF DETECTED THREATS==========================>\r\n\
----------------------------- Threat information ------------------------------\r\n\
Threat                  : Trojan:Win32/Wacatac.B!ml\r\n\
Resources               : 1 total\r\n\
    file                : C:\\Users\\x\\Downloads\\q\\codec.exe\r\n";
        assert_eq!(threat_in(out), Some("Trojan:Win32/Wacatac.B!ml".to_string()));
        assert_eq!(threat_in("Threat : Virus:DOS/EICAR_Test_File"), Some("Virus:DOS/EICAR_Test_File".to_string()));
        assert_eq!(threat_in("found Virus:DOS/EICAR_Test_File in C:\\q"), Some("Virus:DOS/EICAR_Test_File".to_string()));
        assert_eq!(threat_in("Scanning C:\\q found 1 threats."), None);
    }

    #[test]
    fn a_locked_zip_is_told_from_a_plain_one() {
        let dir = temp("zip");
        let locked = dir.join("locked.zip");
        let plain = dir.join("plain.zip");
        std::fs::write(&locked, zip_bytes(0x0001)).unwrap();
        std::fs::write(&plain, zip_bytes(0x0000)).unwrap();
        assert!(locked_archive(&locked));
        assert!(!locked_archive(&plain));
        assert!(!locked_archive(&dir.join("missing.zip")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rar_headers_are_read() {
        // RAR4: signature, then a main header (crc, type 0x73, flags, size 13).
        let mut rar4 = RAR4_SIG.to_vec();
        rar4.extend_from_slice(&[0, 0, 0x73, 0x80, 0x00, 13, 0, 0, 0, 0, 0, 0, 0]);
        assert!(rar4_locked(&rar4));
        rar4[RAR4_SIG.len() + 3] = 0;
        assert!(!rar4_locked(&rar4));
        // RAR5: signature, then an archive-encryption header (crc, size 2, type 4, flags 0).
        let mut rar5 = RAR5_SIG.to_vec();
        rar5.extend_from_slice(&[0, 0, 0, 0, 2, 4, 0]);
        assert!(rar5_locked(&rar5));
        // RAR5: a main archive header (type 1) and nothing locked.
        let mut plain5 = RAR5_SIG.to_vec();
        plain5.extend_from_slice(&[0, 0, 0, 0, 3, 1, 0, 0, 0, 0, 0, 0, 3, 5, 0]);
        assert!(!rar5_locked(&plain5));
    }

    #[test]
    fn a_plain_folder_has_no_rule_reasons() {
        let dir = temp("plain");
        std::fs::write(dir.join("notes.txt"), b"just words").unwrap();
        let list = listing(&dir).unwrap();
        assert_eq!(list, vec![("notes.txt".to_string(), 10)]);
        assert!(rules(&list, "notes").is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    // run by hand: cargo test torrent_check -- --ignored
    #[test]
    #[ignore]
    fn a_plain_folder_is_clean_with_defender() {
        let dir = temp("defender");
        std::fs::write(dir.join("notes.txt"), b"just words").unwrap();
        let v = check(&dir, "notes");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(v, Verdict { clean: true, reasons: vec![] });
    }
}
