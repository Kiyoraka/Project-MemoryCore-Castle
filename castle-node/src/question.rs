//! A question the CLI asks in its terminal: one of Claude Code's choice menus ("Do you trust the files in this
//! folder?", the bypass-permissions warning, a permission prompt). The node keeps a real screen per session
//! (`vt100`), so this reads the screen as a person sees it, not the raw bytes, where the marked choice is often
//! redrawn by moving the cursor.
//!
//! The person answers it, never the node: `answer_keys` only turns the person's pick into the keys that reach it.

use serde::Serialize;

/// How far above the menu's footer its choices and its question may stand.
const REACH: usize = 30;
/// The most question lines kept above the first choice.
const QUESTION_LINES: usize = 8;
/// Without a footer, how many lines may stand below the last choice (a hint, a description).
const NO_FOOTER_SLACK: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Question {
    /// The words above the choices, top to bottom, without the box drawn around them.
    pub lines: Vec<String>,
    pub choices: Vec<Choice>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Choice {
    pub number: u32,
    pub text: String,
    /// The choice the menu's marker stands on now: Enter would pick it.
    pub selected: bool,
}

/// The menu on the screen, if one is waiting: a footer saying "Enter to confirm" with at least two numbered
/// choices, 1 to n, above it. Pure.
pub fn read(screen: &str) -> Option<Question> {
    let lines: Vec<&str> = screen.lines().map(str::trim_end).collect();
    // The bottom of the menu: its footer, or (some menus have none, such as the login one) the screen's last line.
    let footer = lines.iter().rposition(|line| line.to_lowercase().contains("enter to confirm"));
    let bottom = footer.unwrap_or_else(|| lines.iter().rposition(|l| !l.trim().is_empty()).map_or(0, |i| i + 1));
    let top = bottom.saturating_sub(REACH);
    let region = &lines[top..bottom];

    let mut choices: Vec<Choice> = Vec::new();
    let mut first_choice = None;
    let mut last_choice = 0;
    for (i, line) in region.iter().enumerate() {
        if let Some(choice) = choice_of(line) {
            first_choice.get_or_insert(i);
            last_choice = i;
            // A redraw can leave a choice twice on the screen: the lower one is the menu's.
            choices.retain(|c| c.number != choice.number);
            choices.push(choice);
        }
    }
    choices.sort_by_key(|c| c.number);
    if choices.len() < 2 || choices.iter().enumerate().any(|(i, c)| c.number != i as u32 + 1) {
        return None;
    }
    // Without a footer only a menu counts: a choice marked with ❯, and the choices at the bottom of the screen.
    // A numbered list in her answer has no marker and has her prompt box below it.
    if footer.is_none() {
        let below = region[last_choice + 1..].iter().filter(|l| !l.trim().is_empty()).count();
        if !choices.iter().any(|c| c.selected) || below > NO_FOOTER_SLACK {
            return None;
        }
    }
    // With no marker seen, Claude Code's menus stand on the first choice.
    if !choices.iter().any(|c| c.selected) {
        choices[0].selected = true;
    }
    let above = &region[..first_choice.unwrap_or(0)];
    // Lines without words (the logo drawn in blocks, rules, stars) are not part of the question.
    let mut words: Vec<String> = above.iter().map(|l| unboxed(l)).filter(|l| l.chars().filter(|c| c.is_alphabetic()).count() >= 2).collect();
    if words.len() > QUESTION_LINES {
        words.drain(..words.len() - QUESTION_LINES);
    }
    Some(Question { lines: words, choices })
}

/// A numbered choice line: `❯ 1. Yes, proceed` or `  2. No, exit`, inside a box or not.
fn choice_of(line: &str) -> Option<Choice> {
    let inner = line.trim_matches(|c: char| c.is_whitespace() || BOX.contains(&c));
    let (selected, rest) = match inner.strip_prefix('❯').or_else(|| inner.strip_prefix('>')) {
        Some(rest) => (true, rest.trim_start()),
        None => (false, inner),
    };
    let (number, text) = rest.split_once('.')?;
    if number.is_empty() || number.len() > 2 || !number.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    // "1.5 GB free" is not a choice: a choice's number is followed by a space.
    if !text.starts_with(' ') {
        return None;
    }
    let text = text.trim().to_string();
    if text.is_empty() {
        return None;
    }
    Some(Choice { number: number.parse().ok()?, text, selected })
}

/// The characters Claude Code draws boxes and rules with.
const BOX: &[char] = &['│', '╭', '╮', '╰', '╯', '─', '┃', '━', '┌', '┐', '└', '┘', '├', '┤', '╌', '┄', '|'];

/// A line without the box around it; a line that is only a rule comes back empty.
fn unboxed(line: &str) -> String {
    line.trim_matches(|c: char| c.is_whitespace() || BOX.contains(&c)).to_string()
}

/// The keys that move the menu's marker from the selected choice to `number` and press Enter: arrows one by one,
/// then a carriage return. `None` when the question has no such choice. Pure.
pub fn answer_keys(question: &Question, number: u32) -> Option<Vec<&'static [u8]>> {
    let target = question.choices.iter().position(|c| c.number == number)?;
    let at = question.choices.iter().position(|c| c.selected).unwrap_or(0);
    let mut keys: Vec<&'static [u8]> = Vec::new();
    let (key, steps): (&'static [u8], usize) = if target >= at { (b"\x1b[B", target - at) } else { (b"\x1b[A", at - target) };
    keys.extend(std::iter::repeat_n(key, steps));
    keys.push(b"\r");
    Some(keys)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRUST: &str = "\
╭──────────────────────────────────────────────────────────────╮
│ Do you trust the files in this folder?                       │
│                                                              │
│ /home/castle-node/work                                        │
│                                                              │
│ Claude Code may read, write, or execute files contained in   │
│ this directory.                                              │
│                                                              │
│ ❯ 1. Yes, proceed                                            │
│   2. No, exit                                                │
╰──────────────────────────────────────────────────────────────╯
   Enter to confirm · Esc to exit
";

    const BYPASS: &str = "\
 WARNING: Claude Code running in Bypass Permissions mode

 In Bypass Permissions mode, Claude Code will not ask for your approval before running potentially dangerous
 commands.

 By proceeding, you accept all responsibility for actions taken while running in Bypass Permissions mode.

   1. No, exit
 ❯ 2. Yes, I accept

 Enter to confirm · Esc to cancel
";

    #[test]
    fn the_trust_question_is_read_with_its_words_and_choices() {
        let q = read(TRUST).expect("a question");
        assert_eq!(q.lines.first().map(String::as_str), Some("Do you trust the files in this folder?"));
        assert!(q.lines.iter().any(|l| l == "/home/castle-node/work"));
        assert_eq!(q.choices.len(), 2);
        assert_eq!((q.choices[0].number, q.choices[0].text.as_str(), q.choices[0].selected), (1, "Yes, proceed", true));
        assert_eq!((q.choices[1].number, q.choices[1].text.as_str(), q.choices[1].selected), (2, "No, exit", false));
    }

    #[test]
    fn the_bypass_warning_is_read_with_its_marker_on_the_second_choice() {
        let q = read(BYPASS).expect("a question");
        assert!(q.lines[0].contains("Bypass Permissions mode"));
        assert_eq!(q.choices.iter().map(|c| (c.number, c.selected)).collect::<Vec<_>>(), vec![(1, false), (2, true)]);
    }

    #[test]
    fn a_screen_without_a_menu_has_no_question() {
        assert_eq!(read(""), None);
        assert_eq!(read("❯ Try \"fix typecheck errors\"\n  ⏵⏵ bypass permissions on (shift+tab to cycle)\n"), None);
        // A numbered list in her answer, with no footer, is not a question.
        assert_eq!(read("Steps:\n1. Build it\n2. Test it\n"), None);
        // A footer with only one choice, or numbers that do not start at 1, is not one either.
        assert_eq!(read("❯ 1. Only this\nEnter to confirm\n"), None);
        assert_eq!(read("2. Two\n3. Three\nEnter to confirm\n"), None);
        // "1.5 GB" is not a choice.
        assert_eq!(read("1.5 GB free\n2.0 GB used\nEnter to confirm\n"), None);
    }

    #[test]
    fn a_menu_without_a_footer_counts_when_marked_and_at_the_bottom() {
        // The login menu as Claude Code 2.1.351 drew it on 17 Dec 2026: no footer.
        let login = " Claude Code can be used with your Claude subscription or billed based on API usage.\n\n Select login method:\n\n ❯ 1. Claude account with subscription · Individual, Team, or Enterprise\n\n   2. Anthropic Console account · API usage billing\n\n   3. 3rd-party platform · Bedrock, Microsoft Foundry, Google Vertex AI\n\n\n";
        let q = read(login).expect("a question");
        assert_eq!(q.lines.last().map(String::as_str), Some("Select login method:"));
        let with_logo = format!("  ░░░░░░░░\n  █████████   *\n.......█ █   █ █......\n{login}");
        assert_eq!(read(&with_logo).unwrap().lines.first().map(String::as_str), q.lines.first().map(String::as_str));
        assert_eq!(q.choices.len(), 3);
        assert!(q.choices[0].selected);
        // A marked list with her prompt box and status lines below it is not a menu.
        let answer = "❯ 1. Done\n  2. Next\n\nmore words\n───\n❯ \n───\n  ⏵⏵ bypass permissions on\n";
        assert_eq!(read(answer), None);
    }

    #[test]
    fn a_choice_left_twice_by_a_redraw_counts_once() {
        let screen = "Pick\n❯ 1. A\n  2. B\n  1. A\n❯ 2. B\nEnter to confirm\n";
        let q = read(screen).unwrap();
        assert_eq!(q.choices.iter().map(|c| (c.number, c.selected)).collect::<Vec<_>>(), vec![(1, false), (2, true)]);
    }

    #[test]
    fn the_answer_moves_the_marker_then_presses_enter() {
        let trust = read(TRUST).unwrap();
        assert_eq!(answer_keys(&trust, 1).unwrap(), vec![b"\r" as &[u8]]);
        assert_eq!(answer_keys(&trust, 2).unwrap(), vec![b"\x1b[B" as &[u8], b"\r"]);
        let bypass = read(BYPASS).unwrap();
        assert_eq!(answer_keys(&bypass, 1).unwrap(), vec![b"\x1b[A" as &[u8], b"\r"]);
        assert_eq!(answer_keys(&bypass, 3), None);
    }
}
