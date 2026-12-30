//! Handing a file to the screen safely: only from inside a folder Castle may read, and only
//! pictures and sound, as data the screen draws or plays.

use std::path::{Path, PathBuf};

/// `path` resolved and checked to lie inside `root` (both resolved first, so `..` or a link
/// cannot step outside). The error is a sentence for the screen.
pub fn fenced(root: &Path, path: &str) -> Result<PathBuf, String> {
    let root = root.canonicalize().map_err(|_| "That folder is not here.".to_string())?;
    let file = Path::new(path).canonicalize().map_err(|_| "The file is gone.".to_string())?;
    if file.starts_with(&root) && file.is_file() {
        Ok(file)
    } else {
        Err("That file is outside what Castle may open.".into())
    }
}

/// Like `fenced`, but a relative path (as an index file writes them) is taken inside `root`.
pub fn fenced_in(root: &Path, path: &str) -> Result<PathBuf, String> {
    let given = Path::new(path);
    if given.is_absolute() {
        fenced(root, path)
    } else {
        fenced(root, &root.join(given).display().to_string())
    }
}

/// Whether what stands at `path` really lies inside `root` (both resolved, so neither `..` nor a link steps
/// outside). False when nothing is there.
pub fn lives_in(root: &Path, path: &Path) -> bool {
    match (root.canonicalize(), path.canonicalize()) {
        (Ok(root), Ok(real)) => real.starts_with(root),
        _ => false,
    }
}

/// Whether a file written at `path` would lie inside `root`: the nearest folder above it that is there is asked.
pub fn would_live_in(root: &Path, path: &Path) -> bool {
    let climbs = path.strip_prefix(root).unwrap_or(path).components().any(|part| part == std::path::Component::ParentDir);
    !climbs && path.ancestors().find(|at| at.symlink_metadata().is_ok()).is_some_and(|at| lives_in(root, at))
}

/// Whether `path`, met on a walk through `root`, is a link that leads out of it, or back to a folder that holds the
/// link itself (a walk would never end). Whoever reads the memory folder to
/// take its files in, or to clear old ones away, leaves such a place alone: what lies there is not the memory's.
/// Only a link is resolved, so a walk past thousands of plain files costs nothing more.
pub fn leads_out(root: &Path, path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|meta| crate::sweep::is_link(&meta)) && (!lives_in(root, path) || path.parent().is_some_and(|holder| lives_in(path, holder)))
}

/// A relative path as written in a file, with its `.` and `..` worked out: None when it steps out of its root. Pure.
pub fn inside(relative: &str) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    for part in relative.split(['/', '\\']) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            // a drive (`C:`) begins a path of its own on Windows
            _ if cfg!(windows) && part.contains(':') => return None,
            _ => parts.push(part),
        }
    }
    Some(parts.join("/")).filter(|p| !p.is_empty())
}

/// A letter or digit a name keeps, in any script. The accents, vowel signs and tone marks that stand on
/// a letter count as part of it (some, as in Thai or Hindi, are not letters by themselves).
pub fn name_letter(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '\u{300}'..='\u{36f}' | '\u{610}'..='\u{61a}' | '\u{64b}'..='\u{65f}' | '\u{900}'..='\u{dff}' | '\u{e31}'..='\u{e4e}' | '\u{eb1}'..='\u{ece}' | '\u{1000}'..='\u{109f}' | '\u{1780}'..='\u{17d3}')
}

/// `name`, or the first of `name 2`, `name 3`... that nothing else has: a new thing never lands on
/// another of the same name. At most `max` characters.
pub fn free_name(name: &str, max: usize, taken: impl Fn(&str) -> bool) -> String {
    let mut free = name.to_string();
    let mut n = 2;
    while taken(&free) {
        let number = format!(" {n}");
        let short: String = name.chars().take(max.saturating_sub(number.len())).collect();
        free = format!("{}{number}", short.trim_end());
        n += 1;
    }
    free
}

/// The type the screen needs for a picture or sound file, or None for anything else.
pub fn mime(path: &Path) -> Option<&'static str> {
    match path.extension()?.to_str()?.to_lowercase().as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "mp3" => Some("audio/mpeg"),
        "wav" => Some("audio/wav"),
        "ogg" => Some("audio/ogg"),
        "m4a" => Some("audio/mp4"),
        _ => None,
    }
}

/// A picture (up to 25 MB) or sound (up to 30 MB) as a data URL.
pub fn data_url(path: &Path) -> Result<String, String> {
    use base64::Engine;
    let mime = mime(path).ok_or("That file is not a picture or a sound.")?;
    let limit: u64 = if mime.starts_with("audio") { 30 } else { 25 } * 1024 * 1024;
    let size = std::fs::metadata(path).map_err(|_| "The file is gone.".to_string())?.len();
    if size > limit {
        return Err("The file is too large to show here.".into());
    }
    let bytes = std::fs::read(path).map_err(|_| "The file could not be read.".to_string())?;
    Ok(format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A folder link: a junction on Windows (no admin needed), a symlink elsewhere.
    pub(crate) fn link_folder(link: &Path, to: &Path) {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let done = std::process::Command::new("cmd").raw_arg(format!("/c mklink /J \"{}\" \"{}\"", link.display(), to.display())).output().unwrap();
            assert!(done.status.success(), "{done:?}");
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink(to, link).unwrap();
    }

    /// Takes a test's folder away, its links first so nothing behind them is touched.
    pub(crate) fn clear(root: &Path, links: &[PathBuf]) {
        for link in links {
            #[cfg(windows)]
            std::fs::remove_dir(link).unwrap();
            #[cfg(unix)]
            std::fs::remove_file(link).unwrap();
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    /// `<base>/memory` and `<base>/outside`, both there and empty.
    pub(crate) fn memory_and_outside(name: &str) -> (PathBuf, PathBuf, PathBuf) {
        let base = std::env::temp_dir().join(format!("castle-outside-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (memory, outside) = (base.join("memory"), base.join("outside"));
        std::fs::create_dir_all(&memory).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        (base, memory, outside)
    }

    #[test]
    fn what_a_link_or_dots_lead_to_outside_is_known() {
        let (base, memory, outside) = memory_and_outside("lead");
        std::fs::create_dir_all(memory.join("notes")).unwrap();
        std::fs::write(memory.join("notes/a.md"), "a").unwrap();
        std::fs::write(outside.join("b.md"), "b").unwrap();
        let (away, home, round) = (memory.join("away"), memory.join("home"), memory.join("notes/round"));
        link_folder(&away, &outside);
        link_folder(&home, &memory.join("notes"));
        link_folder(&round, &memory);
        assert!(lives_in(&memory, &memory.join("notes/a.md")) && lives_in(&memory, &home.join("a.md")));
        for out in [away.join("b.md"), memory.join("../outside/b.md"), memory.join("gone.md"), outside.join("b.md")] {
            assert!(!lives_in(&memory, &out), "{out:?}");
        }
        assert!(leads_out(&memory, &away) && leads_out(&memory, &round), "out of the memory, or round in a ring");
        assert!(!leads_out(&memory, &home) && !leads_out(&memory, &memory.join("notes")) && !leads_out(&memory, &memory.join("gone")));
        assert!(would_live_in(&memory, &memory.join("new/deep/c.md")) && would_live_in(&memory, &home.join("c.md")));
        assert!(!would_live_in(&memory, &away.join("new/c.md")) && !would_live_in(&memory, &memory.join("new/../../outside/c.md")));
        clear(&base, &[away, home, round]);
    }

    #[test]
    fn a_written_path_is_worked_out_and_never_climbs_out() {
        for (written, is) in [("projects/a.md", "projects/a.md"), ("projects/./active//a.md", "projects/active/a.md"), ("projects/../main/a.md", "main/a.md")] {
            assert_eq!(inside(written).as_deref(), Some(is));
        }
        for out in ["projects/../../a.md", "..", "../a.md", "a/..", "", "projects\\..\\..\\a.md"] {
            assert_eq!(inside(out), None, "{out}");
        }
        #[cfg(windows)]
        assert_eq!(inside("projects/C:/a.md"), None);
    }

    #[test]
    fn a_free_name_is_the_name_or_its_next_number_and_stays_short() {
        assert_eq!(free_name("Beach", 60, |_| false), "Beach");
        assert_eq!(free_name("Beach", 60, |n| ["Beach", "Beach 2"].contains(&n)), "Beach 3");
        assert_eq!(free_name(&"x".repeat(10), 10, |n| n.len() == 10 && !n.contains(' ')), format!("{} 2", "x".repeat(8)));
    }

    #[test]
    fn only_files_inside_the_folder_pass() {
        let base = std::env::temp_dir().join(format!("castle-fence-{}", std::process::id()));
        let inside = base.join("diary");
        std::fs::create_dir_all(inside.join("day")).unwrap();
        std::fs::write(inside.join("day").join("a.png"), b"png").unwrap();
        std::fs::write(base.join("secret.png"), b"png").unwrap();

        assert!(fenced(&inside, &inside.join("day").join("a.png").display().to_string()).is_ok());
        let escape = inside.join("day").join("..").join("..").join("secret.png");
        assert!(fenced(&inside, &escape.display().to_string()).is_err());
        assert!(fenced(&inside, &base.join("secret.png").display().to_string()).is_err());
        assert!(fenced(&inside, &inside.join("day").display().to_string()).is_err());
        assert_eq!(data_url(&inside.join("day").join("a.png")).unwrap(), "data:image/png;base64,cG5n");
        assert!(data_url(&base.join("notes.txt")).is_err());
        // an index writes paths relative to the folder: taken inside it, and still fenced
        assert!(fenced_in(&inside, "day/a.png").is_ok());
        assert!(fenced_in(&inside, "../secret.png").is_err());
        assert!(fenced_in(&inside, &inside.join("day").join("a.png").display().to_string()).is_ok());
        let _ = std::fs::remove_dir_all(base);
    }
}
