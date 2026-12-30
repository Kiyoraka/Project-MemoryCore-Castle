//! Gemini (Google's Antigravity CLI, `agy`) and Grok (`grok`) installed by one press, with no terminal. Their makers
//! hand out a script to run from the web; Castle never runs one. It downloads the program itself from the maker's own
//! place and keeps it only when it is the maker's:
//!
//! ```text
//!  release list / version -> download (carries on when it stops) -> checksum, where the maker gives one
//!                         -> Windows' own signature check, signed by exactly Google LLC / X Corp.
//!                         -> renamed into the folder the maker uses, so its own updates keep working
//! ```
//!
//! A program already there is never replaced, and the member's own PATH is left alone: Castle looks in these folders.

use crate::answer::{self, Within};
use crate::settings::Cli;
use std::path::{Path, PathBuf};
use std::time::Duration;

const GOOGLE_LIST: &str = "https://antigravity-cli-auto-updater-974169037036.us-central1.run.app/manifests";
const GOOGLE_FILES: &str = "storage.googleapis.com";
const GROK_FILES: &str = "https://x.ai/cli";

/// One program as its maker offers it now.
#[derive(Debug, Clone, PartialEq)]
struct Release {
    version: String,
    url: String,
    /// lowercase hex; Grok's maker gives none, so its signature alone answers for it
    sha512: Option<String>,
}

/// Whether Castle can install this app from its maker here. The Mac's builds are other files with another check.
pub fn can(cli: Cli) -> bool {
    cfg!(windows) && signer(cli).is_some()
}

/// The company whose signature the program must carry.
fn signer(cli: Cli) -> Option<&'static str> {
    match cli {
        Cli::Gemini => Some("Google LLC"),
        Cli::Grok => Some("X Corp."),
        Cli::Claude | Cli::Codex => None,
    }
}

/// Where the maker's own installer puts the program.
pub fn folder(cli: Cli) -> Option<PathBuf> {
    match cli {
        Cli::Gemini if cfg!(windows) => std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()).map(|d| PathBuf::from(d).join("agy").join("bin")),
        Cli::Gemini => crate::env::home_dir().map(|h| h.join(".local").join("bin")),
        Cli::Grok => crate::transcript::grok::home().map(|h| h.join("bin")),
        Cli::Claude | Cli::Codex => None,
    }
}

fn program_name(cli: Cli) -> String {
    format!("{}{}", cli.command(), std::env::consts::EXE_SUFFIX)
}

/// Castle finds a program its maker's installer put in place, also when that folder is not on the PATH it started with.
pub fn adopt_folders() {
    for cli in [Cli::Gemini, Cli::Grok] {
        if let Some(folder) = folder(cli).filter(|f| f.join(program_name(cli)).is_file()) {
            crate::env::adopt_folder_last(&folder);
        }
    }
}

/// The processor's name as Windows gives it, also to a 64-bit Castle run on an ARM one. Pure but for the two names.
fn is_arm() -> bool {
    ["PROCESSOR_ARCHITEW6432", "PROCESSOR_ARCHITECTURE"].iter().find_map(|v| std::env::var(v).ok().filter(|a| !a.is_empty())).is_some_and(|a| a.eq_ignore_ascii_case("ARM64"))
}

/// `1.0.116`, or with an ending such as `-rc.1`: nothing that could change the address it goes into. Pure.
fn is_version(text: &str) -> bool {
    let (numbers, ending) = text.split_once('-').map_or((text, None), |(n, e)| (n, Some(e)));
    let parts: Vec<&str> = numbers.split('.').collect();
    text.len() <= 40
        && parts.len() == 3
        && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
        && ending.is_none_or(|e| !e.is_empty() && !e.contains("..") && e.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_'))
}

/// Google's release list read: a version, an address on Google's own file store and its SHA-512. Pure.
fn google_release(text: &str) -> Result<Release, String> {
    let bad = || "Google's release list could not be read, so nothing was downloaded.".to_string();
    let v: serde_json::Value = serde_json::from_str(text).map_err(|_| bad())?;
    let word = |name: &str| v[name].as_str().map(str::trim).unwrap_or("").to_string();
    let (version, url, sha512) = (word("version"), word("url"), word("sha512").to_ascii_lowercase());
    let from = tauri::Url::parse(&url).ok();
    let fine = is_version(&version)
        && from.is_some_and(|u| u.scheme() == "https" && u.host_str() == Some(GOOGLE_FILES) && u.port().is_none() && u.username().is_empty())
        && sha512.len() == 128
        && sha512.chars().all(|c| c.is_ascii_hexdigit());
    fine.then_some(Release { version, url, sha512: Some(sha512) }).ok_or_else(bad)
}

/// xAI's stable version read. Pure.
fn grok_release(text: &str, arm: bool) -> Result<Release, String> {
    let version = text.trim().to_string();
    if !is_version(&version) {
        return Err("xAI's newest version could not be read, so nothing was downloaded.".into());
    }
    let url = format!("{GROK_FILES}/grok-{version}-windows-{}.exe", if arm { "aarch64" } else { "x86_64" });
    Ok(Release { version, url, sha512: None })
}

fn client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder().user_agent(concat!("MemoryCore-Castle/", env!("CARGO_PKG_VERSION"))).timeout(Duration::from_secs(30)).build().map_err(|_| "The download could not be started.".into())
}

fn newest(cli: Cli) -> Result<Release, String> {
    let read = |url: &str| {
        client()?.get(url).send().and_then(|r| r.error_for_status()).map_err(answer::Unread::from).and_then(|r| r.text_within(answer::JSON, Duration::from_secs(30))).map_err(|_| format!("{} could not be reached at its maker's address. Check the internet connection and try again.", cli.label()))
    };
    match cli {
        Cli::Gemini => google_release(&read(&format!("{GOOGLE_LIST}/windows_{}.json", if is_arm() { "arm64" } else { "amd64" }))?),
        Cli::Grok => grok_release(&read(&format!("{GROK_FILES}/stable"))?, is_arm()),
        Cli::Claude | Cli::Codex => Err(format!("{} installs with npm.", cli.label())),
    }
}

/// The program put in its maker's folder; `progress` hears `(done, total)` in bytes.
pub fn install(cli: Cli, progress: impl Fn(u64, u64)) -> Result<(), String> {
    let folder = folder(cli).filter(|_| can(cli)).ok_or_else(|| format!("{} installs from its maker's own page here.", cli.label()))?;
    if !folder.join(program_name(cli)).is_file() {
        put(cli, &newest(cli)?, &folder, &progress)?;
    }
    crate::env::adopt_folder_last(&folder);
    Ok(())
}

/// One release downloaded, checked and renamed into `folder`. What fails a check is deleted.
fn put(cli: Cli, release: &Release, folder: &Path, progress: &dyn Fn(u64, u64)) -> Result<(), String> {
    let label = cli.label();
    std::fs::create_dir_all(folder).map_err(|_| format!("The folder for {label} could not be made."))?;
    // the size the maker's server gives, so a stopped download is known from a whole one
    let size = client()?.head(&release.url).send().ok().filter(|r| r.status().is_success()).and_then(|r| r.headers().get(reqwest::header::CONTENT_LENGTH)?.to_str().ok()?.parse::<u64>().ok());
    let size = size.filter(|n| *n > 0).ok_or_else(|| format!("{label} could not be downloaded from its maker. Try again a little later."))?;
    // one part for each version, so two releases are never glued together
    let part = folder.join(format!("{}.{}.castle-part", cli.command(), release.version));
    for old in std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()) {
        if old != part && old.extension().is_some_and(|x| x == "castle-part") {
            crate::fetch::discard(&old);
        }
    }
    crate::fetch::download_to(&release.url, size, label, &part, progress)?;
    let checked = match &release.sha512 {
        Some(sum) if crate::fetch::sha512_of(&part).as_deref() != Some(sum.as_str()) => Err(format!("The download was not {label} as its maker published it, so it was deleted. Try again.")),
        _ => signer(cli).ok_or_else(String::new).and_then(|who| signed_by(&part, who).map_err(|why| format!("{why} It was deleted, not opened."))),
    };
    if let Err(why) = checked {
        crate::fetch::discard(&part);
        return Err(why);
    }
    std::fs::rename(&part, folder.join(program_name(cli))).map_err(|_| format!("{label} was downloaded, but could not be put in its folder. Try again."))
}

/// Windows' own check of a program's signature: whole, trusted, not revoked, and made by exactly this company.
#[cfg(windows)]
fn signed_by(file: &Path, company: &str) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Security::Cryptography::{CertGetNameStringW, CERT_NAME_ATTR_TYPE};
    use windows_sys::Win32::Security::WinTrust::*;
    /// WINTRUST_ACTION_GENERIC_VERIFY_V2
    const VERIFY: windows_sys::core::GUID = windows_sys::core::GUID::from_u128(0x00aac56b_cd44_11d0_8cc2_00c04fc295ee);
    const ORGANIZATION: &[u8] = b"2.5.4.10\0";
    const COULD_NOT_ASK: [u32; 2] = [0x8009_2013, 0x800B_010E];

    let path: Vec<u16> = file.as_os_str().encode_wide().chain([0]).collect();
    let mut about = WINTRUST_FILE_INFO { cbStruct: std::mem::size_of::<WINTRUST_FILE_INFO>() as u32, pcwszFilePath: path.as_ptr(), ..Default::default() };
    let mut ask = WINTRUST_DATA {
        cbStruct: std::mem::size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_WHOLECHAIN,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut about },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT,
        ..Default::default()
    };
    let mut action = VERIFY;
    let ask_ptr = &mut ask as *mut WINTRUST_DATA;
    // SAFETY: `path`, `about` and `ask` live until the close call below; the signer's certificate belongs to the
    // state that call frees, and is only read before it.
    unsafe {
        let said = WinVerifyTrust(std::ptr::null_mut(), &mut action, ask_ptr.cast());
        let mut name = String::new();
        if said == 0 {
            let data = WTHelperProvDataFromStateData((*ask_ptr).hWVTStateData);
            let signer = if data.is_null() { std::ptr::null_mut() } else { WTHelperGetProvSignerFromChain(data, 0, 0, 0) };
            let cert = if signer.is_null() { std::ptr::null_mut() } else { WTHelperGetProvCertFromChain(signer, 0) };
            if !cert.is_null() && !(*cert).pCert.is_null() {
                let mut text = [0u16; 256];
                let n = CertGetNameStringW((*cert).pCert, CERT_NAME_ATTR_TYPE, 0, ORGANIZATION.as_ptr().cast(), text.as_mut_ptr(), text.len() as u32);
                name = String::from_utf16_lossy(&text[..(n as usize).saturating_sub(1)]);
            }
        }
        (*ask_ptr).dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(std::ptr::null_mut(), &mut action, ask_ptr.cast());
        match said as u32 {
            0 if name == company => Ok(()),
            0 => Err(format!("The program is not signed by {company}.")),
            n if COULD_NOT_ASK.contains(&n) => Err("Windows could not check the program's signature right now. Check the internet connection and try again.".into()),
            _ => Err(format!("The program does not carry a whole signature of {company}.")),
        }
    }
}

#[cfg(not(windows))]
fn signed_by(_: &Path, _: &str) -> Result<(), String> {
    Err("This program's signature cannot be checked on this computer.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_googles_own_file_with_its_checksum_is_a_release() {
        let sum = "AB".repeat(64);
        let list = |version: &str, url: &str, sum: &str| serde_json::json!({ "version": version, "url": url, "sha512": sum }).to_string();
        let good = google_release(&list("1.6.4", "https://storage.googleapis.com/antigravity-public/x/cli.exe", &sum)).unwrap();
        assert_eq!((good.version.as_str(), good.sha512.as_deref()), ("1.6.4", Some("ab".repeat(64).as_str())));
        for (version, url, s) in [
            ("1.6.4", "http://storage.googleapis.com/x.exe", sum.as_str()),
            ("1.6.4", "https://storage.googleapis.com.evil.example/x.exe", &sum),
            ("1.6.4", "https://storage.googleapis.com@evil.example/x.exe", &sum),
            ("1.6.4", "", &sum),
            ("1.6.4", "https://storage.googleapis.com/x.exe", "abc"),
            ("..\\..\\x", "https://storage.googleapis.com/x.exe", &sum),
            ("", "https://storage.googleapis.com/x.exe", &sum),
        ] {
            assert!(google_release(&list(version, url, s)).is_err(), "{version} {url}");
        }
        assert!(google_release("<html>").is_err());
    }

    #[test]
    fn groks_version_can_never_change_the_address() {
        assert_eq!(grok_release("1.0.116\r\n", false).unwrap().url, "https://x.ai/cli/grok-1.0.116-windows-x86_64.exe");
        assert!(grok_release("1.2.3-rc.1", true).unwrap().url.ends_with("grok-1.2.3-rc.1-windows-aarch64.exe"));
        for bad in ["", "1.0", "1.0.0/../../x", "<html>", "1.0.0-", "1.0.0-a..b", "1.0.0 x", "1.a.0"] {
            assert!(grok_release(bad, false).is_err(), "{bad}");
        }
    }

    #[test]
    fn only_these_two_come_from_their_makers() {
        for cli in Cli::ALL {
            assert_eq!(can(cli), cfg!(windows) && matches!(cli, Cli::Gemini | Cli::Grok));
            assert_eq!(folder(cli).is_some(), matches!(cli, Cli::Gemini | Cli::Grok));
        }
    }

    /// Windows' own Explorer: a real, whole signature, of another company.
    #[cfg(windows)]
    #[test]
    fn a_program_is_kept_only_with_its_makers_whole_signature() {
        let explorer = PathBuf::from(std::env::var("WINDIR").unwrap()).join("explorer.exe");
        assert_eq!(signed_by(&explorer, "Microsoft Corporation"), Ok(()));
        assert!(signed_by(&explorer, "Google LLC").unwrap_err().contains("not signed by Google LLC"));
        assert!(signed_by(&explorer, "Microsoft").is_err(), "the whole name, never a part of it");
        assert!(signed_by(&std::env::current_exe().unwrap(), "Google LLC").is_err(), "this test program is not signed");
        let dir = std::env::temp_dir().join(format!("castle-maker-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut bytes = std::fs::read(&explorer).unwrap();
        let middle = bytes.len() / 2;
        bytes[middle] ^= 1;
        let changed = dir.join("changed.castle-part");
        std::fs::write(&changed, bytes).unwrap();
        assert!(signed_by(&changed, "Microsoft Corporation").is_err(), "one changed byte");
        assert!(signed_by(&dir.join("none.exe"), "Microsoft Corporation").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The real programs, downloaded into a scratch folder and never opened (run by hand: about 530 MB).
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn the_makers_real_programs_arrive() {
        std::thread::scope(|s| {
            for cli in [Cli::Gemini, Cli::Grok] {
                s.spawn(move || {
                    let dir = std::env::temp_dir().join(format!("castle-maker-live-{}-{}", cli.id(), std::process::id()));
                    let release = newest(cli).unwrap();
                    put(cli, &release, &dir, &|_, _| {}).unwrap();
                    let left: Vec<String> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
                    assert_eq!(left, [program_name(cli)]);
                    let other = if cli == Cli::Gemini { "X Corp." } else { "Google LLC" };
                    assert!(signed_by(&dir.join(program_name(cli)), other).is_err());
                    eprintln!("{} {}", cli.label(), release.version);
                    let _ = std::fs::remove_dir_all(&dir);
                });
            }
        });
    }
}
