//! The session briefing (MemoryCore's Session Briefing): when Castle wakes the companion it hands a
//! few lines built from the memory database, so it can open with where you two left off - the last
//! diary page, the reminders that are due, and each active project's next task - and the time of
//! day. A part with nothing in it is left out, and no brief at all when every part is empty. It
//! travels in the wake file when the memory does (Claude Code, HOME and DEV), and in the wake
//! greeting otherwise (Codex). Settings > You > Companion > Open with a brief switches it off.

use mysql::prelude::Queryable;

/// The most projects named in one brief (the rest wait in PROJECTS).
const PROJECTS: usize = 6;
/// The most reminders named in one brief.
const REMINDERS: usize = 5;

/// What one brief says, read from the rows.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Parts {
    /// the time line (clock.rs), when the member lets the companion be told the time
    pub time: Option<String>,
    /// the newest diary page: its date and its title
    pub last_page: Option<(String, String)>,
    /// open reminders due today or before: title, due date, and whether the date has passed
    pub due: Vec<(String, String, bool)>,
    /// active projects: the name and the next open task, if there is one
    pub projects: Vec<(String, Option<String>)>,
}

/// The brief's text, or None when there is nothing to say.
pub fn compose(parts: &Parts) -> Option<String> {
    let mut lines = Vec::new();
    if let Some((date, title)) = &parts.last_page {
        lines.push(format!("- Where you left off: the diary of {date}, \"{title}\"."));
    }
    if !parts.due.is_empty() {
        let due: Vec<String> = parts.due.iter().map(|(t, d, late)| if *late { format!("\"{t}\" (was due {d})") } else { format!("\"{t}\" (due today)") }).collect();
        lines.push(format!("- Reminders due: {}.", due.join("; ")));
    }
    if !parts.projects.is_empty() {
        let projects: Vec<String> = parts.projects.iter().map(|(name, next)| match next {
            Some(task) => format!("{name} - next: \"{task}\""),
            None => format!("{name} - no open task"),
        }).collect();
        lines.push(format!("- Projects: {}.", projects.join("; ")));
    }
    if lines.is_empty() {
        return None;
    }
    let mut text = String::from("## Your brief for this wake\n\nOpen with it in a few lines, in your own words: where you two left off, what is due, and what each project does next. Leave out what does not matter today.\n");
    if let Some(time) = &parts.time {
        text.push_str(&format!("- Now: {time}.\n"));
    }
    text.push_str(&lines.join("\n"));
    text.push('\n');
    Some(text)
}

fn sql(what: &'static str) -> impl Fn(mysql::Error) -> String {
    move |_| format!("{what} did not work in the memory database.")
}

/// The brief's parts from the memory database.
pub fn parts(conn: &mut impl Queryable, time: Option<String>) -> Result<Parts, String> {
    let last_page: Option<(String, String)> = conn
        .query_first("SELECT DATE_FORMAT(entry_date, '%Y-%m-%d'), title FROM diary_entries WHERE entry_date IS NOT NULL ORDER BY entry_date DESC, session_no DESC LIMIT 1")
        .map_err(sql("Reading the diary"))?;
    let due: Vec<(String, String, u8)> = conn
        .query(format!(
            "SELECT title, DATE_FORMAT(due_date, '%Y-%m-%d'), due_date < CURDATE() FROM reminders \
             WHERE state = 'open' AND due_date IS NOT NULL AND due_date <= CURDATE() ORDER BY due_date, position LIMIT {REMINDERS}"
        ))
        .map_err(sql("Reading the reminders"))?;
    let projects: Vec<(String, Option<String>)> = conn
        .query(format!(
            "SELECT p.name, (SELECT t.title FROM project_tasks t WHERE t.project_id = p.id AND t.done_at IS NULL ORDER BY t.position, t.id LIMIT 1) \
             FROM projects p WHERE p.shelf = 'active' ORDER BY p.updated_at DESC LIMIT {PROJECTS}"
        ))
        .map_err(sql("Reading the projects"))?;
    Ok(Parts { time, last_page, due: due.into_iter().map(|(t, d, late)| (t, d, late != 0)).collect(), projects })
}

/// The brief for this wake, or None when there is nothing to say or the rows cannot be read (a
/// wake never waits on its brief).
pub fn brief(conn: &mut impl Queryable, tell_time: bool) -> Option<String> {
    let time = tell_time.then(|| crate::clock::line(&chrono::Local::now()));
    compose(&parts(conn, time).ok()?)
}

/// The brief for the memory folder's database, when the member wants one and it answers.
pub fn for_folder(memory: &std::path::Path, settings: &crate::settings::Settings) -> Option<String> {
    if !settings.wake_brief {
        return None;
    }
    crate::store::source(memory).and_then(|mut conn| brief(&mut conn, settings.tell_time))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_brief_says_each_part_and_leaves_out_the_empty_ones() {
        let all = Parts {
            time: Some("Tuesday, December 1, 2026 9:05 AM | MORNING".into()),
            last_page: Some(("2026-11-30".into(), "The afternoon we chose the tomatoes".into())),
            due: vec![("Call the clinic".into(), "2026-11-29".into(), true), ("Water the garden".into(), "2026-12-01".into(), false)],
            projects: vec![("Castle".into(), Some("Update chip".into())), ("Garden".into(), None)],
        };
        let text = compose(&all).unwrap();
        assert!(text.starts_with("## Your brief for this wake\n"));
        assert!(text.contains("- Now: Tuesday, December 1, 2026 9:05 AM | MORNING."));
        assert!(text.contains("- Where you left off: the diary of 2026-11-30, \"The afternoon we chose the tomatoes\"."));
        assert!(text.contains("- Reminders due: \"Call the clinic\" (was due 2026-11-29); \"Water the garden\" (due today)."));
        assert!(text.contains("- Projects: Castle - next: \"Update chip\"; Garden - no open task."));

        let only_projects = Parts { projects: vec![("Castle".into(), None)], ..Parts::default() };
        let text = compose(&only_projects).unwrap();
        assert!(!text.contains("Where you left off") && !text.contains("Reminders") && !text.contains("Now:"));
    }

    #[test]
    fn nothing_to_say_is_no_brief_even_with_the_time() {
        assert_eq!(compose(&Parts::default()), None);
        assert_eq!(compose(&Parts { time: Some("now".into()), ..Parts::default() }), None, "the time alone is not a brief");
    }

    /// Against a real server: the brief reads the newest page, only open reminders due by today,
    /// and each active project's first open task.
    #[test]
    #[ignore]
    fn live_the_brief_is_read_from_the_rows() {
        let config = std::env::var("CASTLE_TEST_DB").unwrap_or_else(|_| {
            // platform: windows-only - an on-demand live test run on Windows, where Castle's settings live under APPDATA
            let folder = std::env::var("APPDATA").unwrap() + "/com.memorycore.castle/settings.json";
            let port = serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(folder).unwrap()).unwrap()["dbPort"].as_u64().unwrap();
            format!("{port}:root:{}", crate::key::db_root().unwrap_or_default())
        });
        let mut p = config.splitn(3, ':');
        let port = p.next().unwrap().parse().unwrap();
        let (user, pass) = (p.next().unwrap().to_string(), p.next().unwrap_or("").to_string());
        let access = crate::memdb::provision(port, &user, &pass, &format!("Brief Test {}", std::process::id())).unwrap();
        let mut c = crate::memdb::open(&access).unwrap();
        crate::memdb::migrate(&mut c).unwrap();
        assert_eq!(brief(&mut c, true), None, "an empty memory has no brief");

        c.query_drop("INSERT INTO diary_entries (entry_date, title, body) VALUES ('2026-11-01', 'Old page', 'x'), ('2026-11-30', 'The tomatoes', 'x')").unwrap();
        c.query_drop("INSERT INTO reminders (title, due_date, detail) VALUES ('Late', CURDATE() - INTERVAL 2 DAY, ''), ('Today', CURDATE(), ''), ('Later', CURDATE() + INTERVAL 3 DAY, '')").unwrap();
        c.query_drop("INSERT INTO reminders (title, due_date, detail, state) VALUES ('Done', CURDATE(), '', 'done')").unwrap();
        c.query_drop("INSERT INTO projects (name, shelf) VALUES ('Castle', 'active'), ('Resting', 'paused')").unwrap();
        c.query_drop("INSERT INTO project_tasks (project_id, title, done_at, position) SELECT id, 'Finished', NOW(), 0 FROM projects WHERE name = 'Castle'").unwrap();
        c.query_drop("INSERT INTO project_tasks (project_id, title, position) SELECT id, 'Update chip', 1 FROM projects WHERE name = 'Castle'").unwrap();

        let got = parts(&mut c, None).unwrap();
        assert_eq!(got.last_page, Some(("2026-11-30".into(), "The tomatoes".into())));
        assert_eq!(got.due.iter().map(|(t, _, late)| (t.as_str(), *late)).collect::<Vec<_>>(), vec![("Late", true), ("Today", false)]);
        assert_eq!(got.projects, vec![("Castle".to_string(), Some("Update chip".to_string()))]);
        assert!(brief(&mut c, true).unwrap().contains("- Now: "));
        assert!(!brief(&mut c, false).unwrap().contains("- Now: "));

        c.query_drop(format!("DROP DATABASE `{}`", access.name)).unwrap();
    }
}
