//! The member's own search sites for BROWSER: a short name and the site's search address, `%s` where the words go.
//! Castle comes with none. `wiki rose garden` in the address bar searches the site named `wiki`; the companion's door
//! (`castle-memory sites list | search`) only makes the link, and the member opens it.

use crate::browser_tabs::{may_load, search_words};
use crate::door::Ask;

/// Where the words go in a site's address.
const WORDS: &str = "%s";
const MAX_SITES: usize = 40;
const MAX_NAME: usize = 20;
const MAX_ADDRESS: usize = 500;

/// One line the member wrote, `wiki https://example.org/search?q=%s`, as (name, address). Pure. The words may stand
/// only after the site's own name, so what is typed never chooses the site.
fn site_of(line: &str) -> Option<(String, String)> {
    let (name, address) = line.trim().split_once(char::is_whitespace)?;
    let (name, address) = (name.to_lowercase(), address.trim());
    let named = name.chars().count() <= MAX_NAME && name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_');
    let (host, rest) = address.split_once("://")?.1.split_once(['/', '?'])?;
    let whole = !host.is_empty() && host.chars().all(|c| c.is_alphanumeric() || ".-_:[]".contains(c)) && rest.contains(WORDS);
    (named && whole && address.chars().count() <= MAX_ADDRESS && may_load(address)).then(|| (name, address.to_string()))
}

/// The member's list as it is kept: whole lines only, each name once, in the order written.
pub fn own_sites(lines: &[String]) -> Vec<String> {
    let mut seen = std::collections::BTreeSet::new();
    lines.iter().filter_map(|l| site_of(l)).filter(|(name, _)| seen.insert(name.clone())).take(MAX_SITES).map(|(name, address)| format!("{name} {address}")).collect()
}

/// `wiki rose garden` as (wiki, rose garden, the address of that search), when `wiki` is one of the member's sites.
pub fn search(input: &str, sites: &[String]) -> Option<(String, String, String)> {
    let (first, words) = input.trim().split_once(char::is_whitespace)?;
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    // "." and ".." alone would climb out of the words' place in a path
    if words.chars().all(|c| c == '.') {
        return None;
    }
    let (name, address) = sites.iter().filter_map(|l| site_of(l)).find(|(name, _)| *name == first.to_lowercase())?;
    // a space as %20: a `+` is a space only after the `?`
    let url = address.replace(WORDS, &search_words(&words).replace('+', "%20"));
    Some((name, words, url))
}

/// `castle-memory sites list` and `sites search --site <name> --words "..."`: the link, never an opened page.
pub fn door_cli(ask: &Ask, sites: &[String]) -> Result<String, String> {
    if sites.is_empty() {
        return Err("No search sites yet. Your person adds their own in Settings > Rooms > Look > BROWSER > Search sites.".into());
    }
    match ask.words.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["sites", "list"] => Ok(sites.join("\n")),
        ["sites", "search"] => search(&format!("{} {}", ask.get("site").ok_or("--site is needed.")?.trim(), ask.get("words").ok_or("--words is needed.")?), sites)
            .map(|(_, _, url)| url)
            .ok_or_else(|| "That is not one of the search sites, or there are no words. `castle-memory sites list` names them.".into()),
        _ => Err("castle-memory sites list, or sites search --site <name> --words \"...\".".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn only_whole_lines_are_kept_each_name_once() {
        let kept = own_sites(&lines(&["  Wiki   https://example.org/w?search=%s ", "wiki https://other.example/?q=%s", "path http://localhost:8080/find/%s/all", "noplace https://example.org/?q=", "bare", "a.b https://example.org/?q=%s", "file file:///c:/%s", "js javascript:alert('%s')", "host https://%s.example/", "who https://me@example.org/?q=%s", "back https://\\/%s", "big HTTPS://example.org/?q=%s", "cap https://example.org/?q=%S", "two https://example.org/?q=%s and more"]));
        assert_eq!(kept, ["wiki https://example.org/w?search=%s", "path http://localhost:8080/find/%s/all"]);
        assert_eq!(own_sites(&kept), kept);
    }

    #[test]
    fn a_name_and_words_search_that_site_and_nothing_typed_leaves_it() {
        let sites = lines(&["wiki https://example.org/w?search=%s&go=1", "path https://example.net/find/%s"]);
        assert_eq!(search(" WIKI rose   garden ", &sites).unwrap(), ("wiki".into(), "rose garden".into(), "https://example.org/w?search=rose%20garden&go=1".into()));
        assert_eq!(search("path a/../b?c#d&e", &sites).unwrap().2, "https://example.net/find/a%2F..%2Fb%3Fc%23d%26e");
        assert_eq!(search("wiki 50%s+1", &sites).unwrap().2, "https://example.org/w?search=50%25s%2B1&go=1");
        for other in ["wiki", "wiki  ", "wikis rose", "rose wiki", "path ..", "path .", "", "https://example.org/ wiki"] {
            assert!(search(other, &sites).is_none(), "{other}");
        }
        assert!(search("wiki rose", &[]).is_none(), "Castle comes with none");
    }

    #[test]
    fn the_door_gives_the_link() {
        let ask = |line: &[&str]| crate::door::parse(&lines(line)).unwrap();
        let sites = lines(&["wiki https://example.org/w?search=%s"]);
        assert_eq!(door_cli(&ask(&["sites", "list"]), &sites).unwrap(), sites[0]);
        assert_eq!(door_cli(&ask(&["sites", "search", "--site", "Wiki", "--words", "rose garden"]), &sites).unwrap(), "https://example.org/w?search=rose%20garden");
        assert!(door_cli(&ask(&["sites", "search", "--site", "other", "--words", "rose"]), &sites).is_err());
        assert!(door_cli(&ask(&["sites", "add"]), &sites).is_err(), "only the member adds one");
        assert!(door_cli(&ask(&["sites", "list"]), &[]).unwrap_err().contains("Search sites"));
    }
}
