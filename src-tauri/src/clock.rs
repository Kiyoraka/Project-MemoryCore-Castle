//! Time awareness (MemoryCore's Time-Prompt-Inject and Time-based-Aware): the companion is told the
//! day, the date, the hour and the period of the day with every message, and hears once when the
//! period changes. Claude Code runs Castle's hook program on each message (`memorycore-castle
//! --pushed --time <folder>`, written into Castle's session settings while Settings > You >
//! Companion > Tell the time is on); Codex and the other CLIs have no message hook, so their wake
//! greeting carries the same line.
//!
//! ```text
//!  Tuesday, December 1, 2026 2:05 AM | NIGHT
//!  TIME PERIOD CHANGED: EVENING to NIGHT        (only on the first message of a new period)
//! ```

use chrono::{DateTime, Datelike, Local, Timelike};
use std::path::Path;

/// The hook's word for the time line: `--time <Castle's settings folder>`.
pub const FLAG: &str = "--time";

/// The period of the day an hour belongs to: morning 6-12, afternoon 12-18, evening 18-22,
/// night 22-6.
pub fn period(hour: u32) -> &'static str {
    match hour {
        6..=11 => "MORNING",
        12..=17 => "AFTERNOON",
        18..=21 => "EVENING",
        _ => "NIGHT",
    }
}

/// The line the companion reads: `Tuesday, December 1, 2026 2:05 AM | NIGHT`.
pub fn line<Tz: chrono::TimeZone>(now: &DateTime<Tz>) -> String
where
    Tz::Offset: std::fmt::Display,
{
    let (pm, hour12) = now.hour12();
    format!(
        "{}, {} {}, {} {}:{:02} {} | {}",
        now.format("%A"),
        now.format("%B"),
        now.day(),
        now.year(),
        hour12,
        now.minute(),
        if pm { "PM" } else { "AM" },
        period(now.hour())
    )
}

/// The change line when the period differs from the one this session last heard; nothing on the
/// session's first message (there is no "before" to change from) or within the same period.
pub fn change(kept: Option<&str>, now: &str) -> Option<String> {
    let kept = kept.map(str::trim).filter(|k| !k.is_empty())?;
    (kept != now).then(|| format!("TIME PERIOD CHANGED: {kept} to {now}"))
}

/// The session a hook call belongs to, from the JSON Claude Code sends on the hook's input
/// (`session_id`), as a safe file name; "session" when there is none.
pub fn session_key(input: &str) -> String {
    let id = serde_json::from_str::<serde_json::Value>(input).ok().and_then(|v| v["session_id"].as_str().map(str::to_string)).unwrap_or_default();
    let safe: String = id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').take(80).collect();
    if safe.is_empty() { "session".into() } else { safe }
}

/// The lines for one message: the time line, then the change line when the period moved since this
/// session's last message. The last period is kept per session under `<folder>/time-periods/`; a
/// kept period older than a week is cleared away on the way.
pub fn lines_at<Tz: chrono::TimeZone>(folder: &Path, session: &str, now: &DateTime<Tz>) -> Vec<String>
where
    Tz::Offset: std::fmt::Display,
{
    let mut out = vec![line(now)];
    let dir = folder.join("time-periods");
    let file = dir.join(format!("{session}.txt"));
    let current = period(now.hour());
    if let Some(changed) = change(std::fs::read_to_string(&file).ok().as_deref(), current) {
        out.push(changed);
    }
    if std::fs::create_dir_all(&dir).is_ok() {
        let _ = std::fs::write(&file, current);
        prune(&dir);
    }
    out
}

/// The lines for this message, read from the clock and the hook's input.
pub fn lines(folder: &Path, input: &str) -> Vec<String> {
    lines_at(folder, &session_key(input), &Local::now())
}

fn prune(dir: &Path) {
    let week = std::time::Duration::from_secs(7 * 24 * 3600);
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let old = entry.metadata().and_then(|m| m.modified()).ok().and_then(|at| at.elapsed().ok()).is_some_and(|age| age > week);
        if old {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// The wake greeting for a CLI with no message hook, with the time line after it when the member
/// lets the companion be told the time.
pub fn wake_greeting(greeting: &str, tell_time: bool) -> String {
    if tell_time {
        format!("{greeting} (It is {}.)", line(&Local::now()))
    } else {
        greeting.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{FixedOffset, TimeZone};

    fn at(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<FixedOffset> {
        FixedOffset::east_opt(8 * 3600).unwrap().with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap()
    }

    #[test]
    fn the_line_says_the_day_the_date_the_hour_and_the_period() {
        assert_eq!(line(&at(2026, 12, 1, 2, 5)), "Tuesday, December 1, 2026 2:05 AM | NIGHT");
        assert_eq!(line(&at(2026, 12, 1, 12, 0)), "Tuesday, December 1, 2026 12:00 PM | AFTERNOON");
        assert_eq!(line(&at(2026, 7, 25, 0, 30)), "Saturday, July 25, 2026 12:30 AM | NIGHT");
        assert_eq!(line(&at(2026, 7, 25, 21, 59)), "Saturday, July 25, 2026 9:59 PM | EVENING");
    }

    #[test]
    fn the_periods_turn_at_six_noon_six_and_ten() {
        let names: Vec<&str> = [5, 6, 11, 12, 17, 18, 21, 22, 23, 0].iter().map(|h| period(*h)).collect();
        assert_eq!(names, ["NIGHT", "MORNING", "MORNING", "AFTERNOON", "AFTERNOON", "EVENING", "EVENING", "NIGHT", "NIGHT", "NIGHT"]);
    }

    #[test]
    fn a_change_is_said_once_and_never_on_the_first_message() {
        assert_eq!(change(None, "NIGHT"), None);
        assert_eq!(change(Some(""), "NIGHT"), None);
        assert_eq!(change(Some("NIGHT"), "NIGHT"), None);
        assert_eq!(change(Some("EVENING\n"), "NIGHT").as_deref(), Some("TIME PERIOD CHANGED: EVENING to NIGHT"));
    }

    #[test]
    fn each_session_hears_its_own_change() {
        let folder = std::env::temp_dir().join(format!("castle-clock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        assert_eq!(lines_at(&folder, "a", &at(2026, 12, 1, 21, 50)).len(), 1, "the first message has nothing to change from");
        assert_eq!(lines_at(&folder, "a", &at(2026, 12, 1, 21, 55)).len(), 1);
        let turned = lines_at(&folder, "a", &at(2026, 12, 1, 22, 1));
        assert_eq!(turned, vec!["Tuesday, December 1, 2026 10:01 PM | NIGHT".to_string(), "TIME PERIOD CHANGED: EVENING to NIGHT".to_string()]);
        assert_eq!(lines_at(&folder, "a", &at(2026, 12, 1, 22, 2)).len(), 1, "said once");
        assert_eq!(lines_at(&folder, "b", &at(2026, 12, 1, 22, 3)).len(), 1, "another session keeps its own period");
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_session_comes_from_the_hooks_input_as_a_safe_name() {
        assert_eq!(session_key(r#"{"session_id":"4b1e-77_a","prompt":"hi"}"#), "4b1e-77_a");
        assert_eq!(session_key(r#"{"session_id":"../../evil"}"#), "evil");
        assert_eq!(session_key("not json"), "session");
        assert_eq!(session_key(""), "session");
    }

    #[test]
    fn a_wake_greeting_carries_the_time_only_when_allowed() {
        assert_eq!(wake_greeting("Hi.", false), "Hi.");
        let told = wake_greeting("Hi.", true);
        assert!(told.starts_with("Hi. (It is ") && told.contains(" | ") && told.ends_with(".)"), "{told}");
    }
}
