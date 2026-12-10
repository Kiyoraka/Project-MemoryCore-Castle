//! Settings > Data > Environment: the computer's environment variables as the system keeps them,
//! the member's own and the machine's (not Castle's own process, which may have started before a
//! change). Reading only.
//!
//! The list carries names only. A value leaves the core when the member presses Show on that one
//! row (`env_value`), the way Keys shows a key, so no value sits in the page unasked and none is
//! ever logged.
//!
//! - Windows: `HKEY_CURRENT_USER\Environment` and the machine's
//!   `HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\Session Manager\Environment`, values as
//!   written (`%USERPROFILE%\...` not expanded), as Windows' own Environment Variables window shows.
//! - Linux: `/etc/environment` for the machine, `~/.config/environment.d/*.conf` for the member
//!   (the KEY=VALUE files the login session reads).
//! - macOS keeps no such list; the page says where variables come from instead.

use serde::Serialize;

/// The two lists, names only, and where each came from.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EnvLists {
    /// False on a system with no list to read (macOS): the page shows its instructions.
    pub supported: bool,
    pub user: Vec<String>,
    pub system: Vec<String>,
    /// Where the member's variables are kept, in the system's own words.
    pub user_source: String,
    pub system_source: String,
}

/// KEY=VALUE lines, as `/etc/environment` and environment.d hold them: comments, blank lines, and
/// lines whose name is not a variable name (`export X=1` among them: these files are not shell)
/// skipped, one pair of matching quotes around a value taken off, the value as written (`$HOME`
/// not expanded). A later line with the same name wins. Pure.
pub fn parse_env_file(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, value)) = line.split_once('=') else { continue };
        let name = name.trim();
        let mut chars = name.chars();
        let named = chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && chars.all(|c| c.is_ascii_alphanumeric() || c == '_');
        if !named {
            continue;
        }
        let value = value.trim();
        let unquoted = [('"', '"'), ('\'', '\'')]
            .iter()
            .find_map(|(open, close)| value.strip_prefix(*open).and_then(|v| v.strip_suffix(*close)).filter(|_| value.len() >= 2))
            .unwrap_or(value);
        match out.iter_mut().find(|(n, _)| n == name) {
            Some(pair) => pair.1 = unquoted.to_string(),
            None => out.push((name.to_string(), unquoted.to_string())),
        }
    }
    out
}

/// Names in the order a person looks for them: by name, ignoring case. Pure.
pub fn sorted_names(names: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut names: Vec<String> = names.into_iter().collect();
    names.sort_by_key(|n| n.to_lowercase());
    names
}

/// This computer's two lists, names only.
pub fn lists() -> EnvLists {
    platform::lists()
}

/// One value as written, for the member's Show on that row. `scope`: "user" or "system".
pub fn value(scope: &str, name: &str) -> Result<String, String> {
    if scope != "user" && scope != "system" {
        return Err("There is no such list.".into());
    }
    platform::value(scope == "system", name).ok_or_else(|| format!("{name} is not there any more."))
}

#[tauri::command]
pub fn env_lists() -> EnvLists {
    lists()
}

/// The value of one variable, only when the member presses Show.
#[tauri::command]
pub fn env_value(scope: String, name: String) -> Result<String, String> {
    value(&scope, &name)
}

#[cfg(windows)]
mod platform {
    use super::{sorted_names, EnvLists};
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegEnumValueW, RegGetValueW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, REG_EXPAND_SZ, REG_SZ, RRF_NOEXPAND, RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ,
    };

    const USER: &str = "Environment";
    const SYSTEM: &str = "SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment";

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn place(system: bool) -> (HKEY, &'static str) {
        if system { (HKEY_LOCAL_MACHINE, SYSTEM) } else { (HKEY_CURRENT_USER, USER) }
    }

    /// The text values' names under one key; empty when the key cannot be opened.
    fn names(system: bool) -> Vec<String> {
        let (root, subkey) = place(system);
        let subkey = wide(subkey);
        let mut key: HKEY = std::ptr::null_mut();
        // SAFETY: the subkey ends in a zero; `key` receives the handle, closed below
        if unsafe { RegOpenKeyExW(root, subkey.as_ptr(), 0, KEY_READ, &mut key) } != 0 {
            return Vec::new();
        }
        let mut out = Vec::new();
        // a value name is at most 16,383 characters
        let mut buf = vec![0u16; 16_384];
        for index in 0.. {
            let mut len = buf.len() as u32;
            let mut kind = 0u32;
            // SAFETY: `buf` holds `len` characters; the data itself is not asked for
            let read = unsafe { RegEnumValueW(key, index, buf.as_mut_ptr(), &mut len, std::ptr::null(), &mut kind, std::ptr::null_mut(), std::ptr::null_mut()) };
            if read != 0 {
                break; // ERROR_NO_MORE_ITEMS, or anything that stops the walk
            }
            if kind == REG_SZ || kind == REG_EXPAND_SZ {
                out.push(String::from_utf16_lossy(&buf[..len as usize]));
            }
        }
        // SAFETY: the handle was opened above
        unsafe { RegCloseKey(key) };
        sorted_names(out)
    }

    pub fn lists() -> EnvLists {
        EnvLists {
            supported: true,
            user: names(false),
            system: names(true),
            user_source: format!("HKEY_CURRENT_USER\\{USER}"),
            system_source: format!("HKEY_LOCAL_MACHINE\\{SYSTEM}"),
        }
    }

    /// One text value as written (`%USERPROFILE%` left as it is).
    pub fn value(system: bool, name: &str) -> Option<String> {
        let (root, subkey) = place(system);
        let (key, name) = (wide(subkey), wide(name));
        let flags = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ | RRF_NOEXPAND;
        let mut size: u32 = 0;
        // SAFETY: both strings end in a zero; the first call only asks for the size
        if unsafe { RegGetValueW(root, key.as_ptr(), name.as_ptr(), flags, std::ptr::null_mut(), std::ptr::null_mut(), &mut size) } != 0 {
            return None;
        }
        let mut buf = vec![0u16; (size as usize).div_ceil(2).max(1)];
        // SAFETY: the buffer holds `size` bytes, as Windows asked
        if unsafe { RegGetValueW(root, key.as_ptr(), name.as_ptr(), flags, std::ptr::null_mut(), buf.as_mut_ptr().cast(), &mut size) } != 0 {
            return None;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]))
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use super::{parse_env_file, sorted_names, EnvLists};

    const SYSTEM: &str = "/etc/environment";

    fn user_folder() -> Option<std::path::PathBuf> {
        crate::env::home_dir().map(|home| home.join(".config").join("environment.d"))
    }

    /// The member's pairs: every `*.conf` in environment.d, read in name order, a later file winning.
    fn user_pairs() -> Vec<(String, String)> {
        let Some(folder) = user_folder() else { return Vec::new() };
        let mut files: Vec<_> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "conf")).collect();
        files.sort();
        let text: String = files.iter().filter_map(|f| std::fs::read_to_string(f).ok()).collect::<Vec<_>>().join("\n");
        parse_env_file(&text)
    }

    fn system_pairs() -> Vec<(String, String)> {
        parse_env_file(&std::fs::read_to_string(SYSTEM).unwrap_or_default())
    }

    pub fn lists() -> EnvLists {
        EnvLists {
            supported: true,
            user: sorted_names(user_pairs().into_iter().map(|(n, _)| n)),
            system: sorted_names(system_pairs().into_iter().map(|(n, _)| n)),
            user_source: "~/.config/environment.d/*.conf".into(),
            system_source: SYSTEM.into(),
        }
    }

    pub fn value(system: bool, name: &str) -> Option<String> {
        let pairs = if system { system_pairs() } else { user_pairs() };
        pairs.into_iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
mod platform {
    use super::EnvLists;

    pub fn lists() -> EnvLists {
        EnvLists::default()
    }

    pub fn value(_system: bool, _name: &str) -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_an_environment_file() {
        let text = "# the machine's\nPATH=\"/usr/local/bin:/usr/bin\"\n\nexport EDITOR=vim\nEDITOR=vi\nLANG='en_US.UTF-8'\n  NOTE = spaced  \nbroken line\n=nameless\n9LIVES=no\nmy-var=no\nGOPATH=$HOME/go\nEDITOR=nano\n";
        assert_eq!(
            parse_env_file(text),
            vec![
                ("PATH".to_string(), "/usr/local/bin:/usr/bin".to_string()),
                ("EDITOR".to_string(), "nano".to_string()),
                ("LANG".to_string(), "en_US.UTF-8".to_string()),
                ("NOTE".to_string(), "spaced".to_string()),
                ("GOPATH".to_string(), "$HOME/go".to_string()),
            ],
            "export lines and names that are not variable names are not read; values as written"
        );
        assert_eq!(parse_env_file("A=\"half\nB='x\""), vec![("A".to_string(), "\"half".to_string()), ("B".to_string(), "'x\"".to_string())]);
    }

    #[test]
    fn lists_names_as_a_person_looks_for_them() {
        let names = ["windir", "Path", "TEMP", "ComSpec", "path2"].map(String::from);
        assert_eq!(sorted_names(names), ["ComSpec", "Path", "path2", "TEMP", "windir"]);
    }

    #[cfg(windows)]
    #[test]
    fn reads_this_computers_lists_and_one_value() {
        let lists = lists();
        assert!(lists.supported);
        assert!(lists.user.iter().any(|n| n.eq_ignore_ascii_case("TEMP")), "every Windows account keeps TEMP");
        assert!(lists.system.iter().any(|n| n.eq_ignore_ascii_case("Path")), "the machine keeps Path");
        let temp = value("user", "TEMP").unwrap();
        assert!(temp.contains('%') || temp.contains('\\'), "as written, e.g. %USERPROFILE%\\AppData\\Local\\Temp");
        assert!(value("user", "CASTLE_NO_SUCH_VARIABLE").is_err());
        assert!(value("somewhere", "TEMP").is_err());
    }
}
