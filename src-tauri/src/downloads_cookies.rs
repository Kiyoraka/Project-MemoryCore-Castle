//! The video tool goes in as the member. yt-dlp asks a site as a stranger, so a video shown only to someone
//! signed in (a Facebook reel, say) "could not be read". The browser's own cookies for that one site, read
//! from a page that is not private, are handed to the tool in a Netscape cookie file beside it, and the file is
//! deleted the moment the tool ends, whatever happened. A private tab's cookies are never written, a video
//! chosen in a private tab is asked for as a stranger, and no other site's cookies are in the file.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::{AppHandle, Manager};

/// The start of a cookie file's name, so one left by a crash is found and deleted.
const NAME: &str = "cookies-";
static NEXT: AtomicU64 = AtomicU64::new(1);

/// One cookie as the file needs it.
#[derive(Debug, Clone, PartialEq)]
pub struct Jar {
    pub domain: String,
    pub path: String,
    pub secure: bool,
    /// unix seconds; 0 for a cookie that ends with the session
    pub expires: i64,
    pub name: String,
    pub value: String,
}

/// The Netscape cookie file yt-dlp reads (pure). A cookie without a domain or a name is left out; tabs and
/// line breaks never reach a field.
pub fn netscape(jars: &[Jar]) -> String {
    let clean = |s: &str| s.replace(['\t', '\r', '\n'], "");
    let mut out = String::from("# Netscape HTTP Cookie File\n");
    for j in jars.iter().filter(|j| !j.domain.is_empty() && !j.name.is_empty()) {
        let domain = clean(&j.domain);
        let yes = |on: bool| if on { "TRUE" } else { "FALSE" };
        let path = if j.path.is_empty() { "/".to_string() } else { clean(&j.path) };
        out.push_str(&format!("{domain}\t{}\t{path}\t{}\t{}\t{}\t{}\n", yes(domain.starts_with('.')), yes(j.secure), j.expires.max(0), clean(&j.name), clean(&j.value)));
    }
    out
}

/// The cookie file for one run; deleted when it goes out of scope.
pub struct CookieFile(PathBuf);

impl CookieFile {
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for CookieFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Deletes cookie files a crash left in `folder`; called once, before this run writes its first.
fn forget_old(folder: &Path) {
    for file in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        if file.file_name().to_string_lossy().starts_with(NAME) {
            let _ = std::fs::remove_file(file.path());
        }
    }
}

/// The browser's cookies for `url`, read from an open page that is not private, written in `folder` for the
/// tool. None when no such page is open or the site has no cookie. Call it off the main thread.
pub fn for_tool(app: &AppHandle, url: &str, folder: &Path) -> Option<CookieFile> {
    static CLEARED: std::sync::Once = std::sync::Once::new();
    CLEARED.call_once(|| forget_old(folder));
    let page = url.parse::<tauri::Url>().ok()?;
    let open: Vec<u32> = crate::browser::tabs(app).list.iter().filter(|t| !t.private).map(|t| t.id).collect();
    let view = open.into_iter().find_map(|id| app.get_webview(&crate::browser::tab_label(id)))?;
    let jars: Vec<Jar> = view
        .cookies_for_url(page)
        .ok()?
        .iter()
        .map(|c| Jar {
            domain: c.domain().unwrap_or_default().to_string(),
            path: c.path().unwrap_or("/").to_string(),
            secure: c.secure().unwrap_or(false),
            expires: c.expires().and_then(|e| e.datetime()).map(|d| d.unix_timestamp()).unwrap_or(0),
            name: c.name().to_string(),
            value: c.value().to_string(),
        })
        .collect();
    if jars.is_empty() {
        return None;
    }
    let file = folder.join(format!("{NAME}{}-{}.txt", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    // made first, so a half-written file is deleted too
    let kept = CookieFile(file);
    std::fs::write(&kept.0, netscape(&jars)).ok()?;
    Some(kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tool_reads_the_cookies_in_netscape_form() {
        let jars = vec![
            Jar { domain: ".facebook.com".into(), path: "/".into(), secure: true, expires: 1_800_000_000, name: "c_user".into(), value: "1".into() },
            Jar { domain: "www.facebook.com".into(), path: String::new(), secure: false, expires: 0, name: "wd".into(), value: "a\tb".into() },
            Jar { domain: String::new(), path: "/".into(), secure: false, expires: 0, name: "lost".into(), value: "x".into() },
        ];
        let text = netscape(&jars);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], "# Netscape HTTP Cookie File");
        assert_eq!(lines[1], ".facebook.com\tTRUE\t/\tTRUE\t1800000000\tc_user\t1");
        assert_eq!(lines[2], "www.facebook.com\tFALSE\t/\tFALSE\t0\twd\tab", "no tab inside a field");
        assert_eq!(lines.len(), 3, "a cookie without a domain is left out");
    }

    #[test]
    fn a_cookie_file_is_gone_when_the_run_ends_and_a_crashed_one_at_the_next() {
        let folder = std::env::temp_dir().join(format!("castle-cookies-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("cookies-1-1.txt");
        std::fs::write(&path, "x").unwrap();
        assert!(CookieFile(path.clone()).path().is_file());
        assert!(!path.exists());
        std::fs::write(&path, "x").unwrap();
        std::fs::write(folder.join("yt-dlp.exe"), "x").unwrap();
        forget_old(&folder);
        assert!(!path.exists() && folder.join("yt-dlp.exe").exists(), "only cookie files go");
        let _ = std::fs::remove_dir_all(&folder);
    }
}
