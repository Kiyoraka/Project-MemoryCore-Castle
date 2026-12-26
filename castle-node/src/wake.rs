//! The text a session wakes with (`--append-system-prompt-file`): who she is here, how to use the memory
//! command, the files named to wake for this project, the newest session section that fits its cap, and a
//! short list of what is asleep. `None` when the memory is empty.
//!
//! It is small on purpose: a file wakes only when the owner names it (`wake` in projects.json, or `wakeFiles`
//! in node.json). Everything else is one `node-memory show` away. Sizes here are counted in UTF-8 bytes.

use std::collections::HashSet;

use crate::memory::{Item, DECREES_KEY, KINDS};

/// The ceiling for the whole text, named files included.
pub const BUDGET: usize = 240_000;
/// The most one session section may hold to wake; a longer one stays asleep.
pub const SECTION_CAP: usize = 8_000;
pub const COMMAND: &str = "node-memory";

const ASLEEP_HEADING: &str = "## Asleep in memory (not loaded; read one with its command)\n\n";

/// This computer's name, for the wake text.
pub fn machine_name() -> String {
    for variable in ["COMPUTERNAME", "HOSTNAME"] {
        if let Some(name) = std::env::var(variable).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty()) {
            return name;
        }
    }
    std::fs::read_to_string("/etc/hostname").ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty()).unwrap_or_else(|| "this node".to_string())
}

/// A file key with either slash and any letter case.
pub(crate) fn normal(key: &str) -> String {
    key.replace('\\', "/").trim().trim_matches('/').to_lowercase()
}

pub fn compose(all: &[Item], project: &str, wake_files: &[String], machine: &str) -> Option<String> {
    compose_within(all, project, wake_files, machine, BUDGET, SECTION_CAP)
}

pub fn compose_within(all: &[Item], project: &str, wake_files: &[String], machine: &str, budget: usize, section_cap: usize) -> Option<String> {
    if all.is_empty() {
        return None;
    }
    let wake: HashSet<String> = wake_files.iter().map(|k| normal(k)).filter(|k| !k.is_empty()).collect();
    let header = header(project, machine);
    let mut loaded: HashSet<(&str, &str)> = HashSet::new();
    // The member's decrees go above everything, whole, and the rest has what is left of the budget.
    let mut decrees = String::new();
    if let Some(item) = all.iter().find(|i| i.kind == "file" && i.key == DECREES_KEY) {
        decrees = format!("{}\n\n", item.content.trim());
        loaded.insert((&item.kind, &item.key));
    }
    let budget = budget.saturating_sub(decrees.len());
    // The asleep list is reserved for at its longest (nothing loaded), so loading never pushes the total over the budget.
    let reserved: usize = asleep_lines(all, &loaded).iter().map(String::len).sum();
    let mut available = budget.saturating_sub(header.len() + ASLEEP_HEADING.len() + reserved);
    let mut text = header;

    for file in all.iter().filter(|i| i.kind == "file" && i.key != DECREES_KEY && wake.contains(&normal(&i.key))) {
        let rendered = render(file);
        if rendered.len() > available {
            continue;
        }
        available -= rendered.len();
        loaded.insert((&file.kind, &file.key));
        text.push_str(&rendered);
    }
    // One section wakes: the newest that fits its cap and what is left. The ones before it are a command away.
    for section in all.iter().filter(|i| i.kind == "session-section").rev() {
        let rendered = render(section);
        if rendered.len() > section_cap || rendered.len() > available {
            continue;
        }
        loaded.insert((&section.kind, &section.key));
        text.push_str(&rendered);
        break;
    }

    let lines = asleep_lines(all, &loaded);
    if !lines.is_empty() && text.len() + ASLEEP_HEADING.len() <= budget {
        text.push_str(ASLEEP_HEADING);
        // When even the list does not fit, it ends with one line that says how many more there are.
        for (n, line) in lines.iter().enumerate() {
            let after = lines.len() - n - 1;
            let tail = if after > 0 { more(after).len() } else { 0 };
            if text.len() + line.len() + tail <= budget {
                text.push_str(line);
                continue;
            }
            if text.len() + more(lines.len() - n).len() <= budget {
                text.push_str(&more(lines.len() - n));
            }
            break;
        }
    }
    if text.len() > budget {
        // Only when the header alone is over a tiny budget.
        let mut cut = budget;
        while !text.is_char_boundary(cut) {
            cut -= 1;
        }
        text.truncate(cut);
    }
    Some(decrees + &text)
}

/// Each sleeping file by name; each other kind (sleeping session sections too) as one line with its count.
fn asleep_lines(all: &[Item], loaded: &HashSet<(&str, &str)>) -> Vec<String> {
    let asleep = |i: &&Item| !loaded.contains(&(i.kind.as_str(), i.key.as_str()));
    let mut lines: Vec<String> = all
        .iter()
        .filter(|i| i.kind == "file")
        .filter(asleep)
        .map(|i| format!("- {}/{} (about {} characters): {COMMAND} show --kind {} --key {}\n", i.kind, i.key, i.content.chars().count(), i.kind, i.key))
        .collect();
    for kind in KINDS.iter().filter(|k| **k != "file") {
        let items: Vec<&Item> = all.iter().filter(|i| i.kind == *kind).filter(asleep).collect();
        if items.is_empty() {
            continue;
        }
        let size: usize = items.iter().map(|i| i.content.chars().count()).sum();
        lines.push(format!(
            "- {kind}: {} item(s), about {size} characters in all: {COMMAND} list --kind {kind}, then {COMMAND} show --kind {kind} --key <key>\n",
            items.len()
        ));
    }
    lines
}

fn more(count: usize) -> String {
    format!("- and {count} more: {COMMAND} list\n")
}

fn header(project: &str, machine: &str) -> String {
    format!(
        "# Your memory on this node\n\
         \n\
         You are the companion of this computer's owner, woken on the node {machine} from their Castle. This session is for the project \"{project}\".\n\
         Little of your memory is loaded here, to leave you room: what is below, and whatever this folder's own\n\
         instructions bring. The rest is asleep on this node and listed at the end; read a part when it matters.\n\
         \n\
         Use the memory command from your terminal: `{COMMAND} boot`, `{COMMAND} list [--kind <kind>]`,\n\
         `{COMMAND} show --kind <kind> --key <key>`, `{COMMAND} status`, and\n\
         `{COMMAND} save --kind <kind> --key <key> [--title <title>] --file <path>` (or `--stdin`).\n\
         What you save here goes home through the outbox: it waits on this node until their Castle takes it.\n\
         \n\
         \n"
    )
}

fn render(item: &Item) -> String {
    let title = if item.title.is_empty() { String::new() } else { format!(" - {}", item.title) };
    format!("## {}/{}{title}\n\n{}\n\n", item.kind, item.key, item.content)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(kind: &str, key: &str, content: &str) -> Item {
        Item { kind: kind.into(), key: key.into(), title: String::new(), content: content.into(), position: 0, updated_utc: String::new() }
    }

    fn memory() -> Vec<Item> {
        vec![
            item("file", "main/core.md", "CORE TEXT"),
            item("file", "main/big.md", &"B".repeat(50_000)),
            item("session-section", "old", "an older section"),
            item("session-section", "huge", &"H".repeat(9_000)),
            item("diary", "2026-12-13", "a page"),
            item("diary", "2026-12-14", "another page"),
        ]
    }

    #[test]
    fn an_empty_memory_wakes_nothing() {
        assert_eq!(compose(&[], "scratch", &[], "home-server"), None);
    }

    #[test]
    fn only_the_named_files_wake_and_the_rest_is_listed_asleep() {
        let text = compose(&memory(), "scratch", &["Main\\Core.md".to_string()], "home-server").unwrap();
        assert!(text.starts_with("# Your memory on this node\n\nYou are the companion of this computer's owner, woken on the node home-server from their Castle. This session is for the project \"scratch\"."));
        assert!(text.contains("## file/main/core.md\n\nCORE TEXT\n\n"));
        assert!(!text.contains("BBBB"), "a file nobody named stays asleep");
        assert!(text.contains("- file/main/big.md (about 50000 characters): node-memory show --kind file --key main/big.md\n"));
        assert!(!text.contains("- file/main/core.md (about"), "a woken file is not listed asleep");
        assert!(text.contains("- diary: 2 item(s), about 18 characters in all: node-memory list --kind diary, then node-memory show --kind diary --key <key>\n"));
        assert!(text.len() < 3_000, "small on purpose: {}", text.len());
    }

    #[test]
    fn the_newest_section_that_fits_its_cap_wakes() {
        let text = compose(&memory(), "scratch", &[], "home-server").unwrap();
        // "huge" is the newest but over the cap, so the one before it wakes.
        assert!(text.contains("## session-section/old\n\nan older section\n\n"));
        assert!(!text.contains("HHHH"));
        assert!(text.contains("- session-section: 1 item(s), about 9000 characters in all"));
        assert!(!text.contains("CORE TEXT"), "no file wakes when none is named");
    }

    #[test]
    fn the_text_never_passes_its_budget() {
        let all = memory();
        for budget in [200, 900, 1_200, 2_000, 60_000] {
            let text = compose_within(&all, "scratch", &["main/core.md".into(), "main/big.md".into()], "home-server", budget, SECTION_CAP).unwrap();
            assert!(text.len() <= budget, "{budget}: {}", text.len());
        }
        // With room, a named big file wakes whole.
        let roomy = compose_within(&all, "scratch", &["main/big.md".into()], "home-server", 60_000, SECTION_CAP).unwrap();
        assert!(roomy.contains(&"B".repeat(50_000)));
        // With too little room it stays asleep and is listed.
        let tight = compose_within(&all, "scratch", &["main/big.md".into()], "home-server", 20_000, SECTION_CAP).unwrap();
        assert!(!tight.contains("BBBB") && tight.contains("- file/main/big.md (about 50000 characters)"));
    }

    #[test]
    fn the_decrees_wake_first_and_whole_whatever_the_budget() {
        let mut all = memory();
        let words = format!("===== your person's decrees =====\n- Decree 1: {}", "Ask first. ".repeat(60));
        all.push(item("file", DECREES_KEY, &format!("\n{words}\n")));
        for budget in [200, 900, 2_000, 60_000] {
            let text = compose_within(&all, "scratch", &["main/big.md".into(), DECREES_KEY.into()], "home-server", budget, SECTION_CAP).unwrap();
            assert!(text.starts_with(&format!("{}\n\n", words.trim())), "{budget}: {text:.80}");
            assert_eq!(text.matches("Decree 1:").count(), 1);
            assert!(!text.contains(DECREES_KEY), "never listed as asleep");
            assert!(text.len() <= budget.max(words.len() + 2), "{budget}: the rest gives way, {}", text.len());
        }
        let text = compose(&all, "scratch", &[], "home-server").unwrap();
        assert!(text.contains("# Your memory on this node") && text.contains("- file/main/core.md (about"));
    }
}
