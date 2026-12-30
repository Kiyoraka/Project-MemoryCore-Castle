//! Moving in: the memory's markdown read into the database, checked, and only then deleted.
//!
//! ```text
//!  collect(folder)   read everything, change nothing            -> Bundle (+ Counts to show)
//!  load(conn, ..)    one transaction: every original file kept exactly in imported_files,
//!                    the rows made from them, then each body read back and compared;
//!                    any difference rolls the whole thing back
//!  dump              backup/memory.sql written (so the private backup carries the memory)
//!  delete_originals  the markdown removed - only the files whose text the database now holds
//! ```
//!
//! A file that is not plain UTF-8 text is never imported and never deleted; it is named.
//! The Neural Link's notes are not moved: they are messages on their way between terminals,
//! and the link's own files are how a knock finds them.

use crate::memory;
use mysql::prelude::Queryable;
use mysql::{Conn, TxOpts};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A markdown file exactly as it was, path relative to the memory folder with forward slashes.
#[derive(Debug, Clone, PartialEq)]
pub struct Original {
    pub path: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DiaryRow {
    pub date: Option<String>,
    pub session_no: u32,
    pub title: String,
    pub source_file: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReminderRow {
    pub title: String,
    pub due: Option<String>,
    pub detail: String,
    pub open: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProjectRow {
    pub name: String,
    pub status: Option<String>,
    pub archived: bool,
    pub last_updated: Option<String>,
    pub source_file: Option<String>,
}

/// Everything found in the memory folder, before anything is written.
#[derive(Debug, Default)]
pub struct Bundle {
    pub originals: Vec<Original>,
    pub diary: Vec<DiaryRow>,
    pub reminders: Vec<ReminderRow>,
    pub projects: Vec<ProjectRow>,
    /// the memory files (master-memory.md, main/*.md), by path
    pub memory: Vec<String>,
    /// the session memory file, by path
    pub session: Option<String>,
    /// files left in place because they are not readable text
    pub skipped: Vec<String>,
    /// the emotion engine's file (emotion/traits.md), by path
    pub traits: Option<String>,
    /// the member's decrees (decrees/decrees.md), by path
    pub decrees: Option<String>,
    /// MY PROFILE's readings (profile/readings.json), by path
    pub profile: Option<String>,
    /// the approved plans written out by moving back to files (plans/*.md with the header), by path
    pub plans: Vec<String>,
    /// files left in place because they are private: `*.local.md`, `.env*`, or ignored by the
    /// memory folder's git. Never read, never in the database or the dump, never deleted.
    pub kept_out: Vec<String>,
    /// what a link or a `..` in the memory folder leads to outside it: never read, never deleted
    pub outside: Vec<String>,
    /// the files the memory folder's git ignores, asked once before anything is collected
    ignored: Vec<String>,
}

/// What the member is shown before and after moving in.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Counts {
    pub files: usize,
    pub diary: usize,
    pub reminders: usize,
    pub projects: usize,
    /// memory files, the session memory among them
    pub memory: usize,
    /// skills kept in the database (their files stay on disk too)
    pub skills: usize,
    /// approved project plans
    pub plans: usize,
    pub skipped: Vec<String>,
    /// private files left where they are (`*.local.md`, `.env*`, ignored by the folder's git)
    pub kept_out: Vec<String>,
    /// files and folders outside the memory folder that something in it leads to, left where they are
    pub outside: Vec<String>,
}

impl Bundle {
    pub fn counts(&self) -> Counts {
        Counts {
            files: self.originals.len(),
            diary: self.diary.len(),
            reminders: self.reminders.len(),
            projects: self.projects.len(),
            memory: self.memory.len() + usize::from(self.session.is_some()),
            skills: 0,
            plans: self.plans.len(),
            skipped: self.skipped.clone(),
            kept_out: self.kept_out.clone(),
            outside: self.outside.clone(),
        }
    }

    fn body_of(&self, path: &str) -> Option<&str> {
        self.originals.iter().find(|o| o.path == path).map(|o| o.body.as_str())
    }

    /// Reads a file into the originals (once); false when it is missing, private (named in
    /// `kept_out`, never read), outside the memory folder (named in `outside`, never read) or not UTF-8 text.
    fn take(&mut self, folder: &Path, path: &Path) -> bool {
        let relative = relative(folder, path);
        if self.body_of(&relative).is_some() {
            return true;
        }
        if is_private(&relative) || self.ignored.contains(&relative) {
            if path.is_file() && !self.kept_out.contains(&relative) {
                self.kept_out.push(relative);
            }
            return false;
        }
        if path.exists() && !crate::files::lives_in(folder, path) {
            self.leave(relative);
            return false;
        }
        match std::fs::read(path).map(String::from_utf8) {
            Ok(Ok(body)) => {
                self.originals.push(Original { path: relative, body });
                true
            }
            Ok(Err(_)) => {
                self.skipped.push(relative);
                false
            }
            Err(_) => false,
        }
    }
}

impl Bundle {
    /// Names what lies outside the memory folder, once.
    fn leave(&mut self, relative: String) {
        if !self.outside.contains(&relative) {
            self.outside.push(relative);
        }
    }
}

fn relative(folder: &Path, path: &Path) -> String {
    path.strip_prefix(folder).unwrap_or(path).display().to_string().replace('\\', "/")
}

fn is_md(path: &Path) -> bool {
    // the name first: only a page named .md is worth asking the disk about
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("md")) && path.is_file()
}

/// "diary-2.md" before "diary-10.md": the text before the last number, then the number.
pub fn natural_key(name: &str) -> (String, u64) {
    let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
    let digits: String = stem.chars().rev().take_while(|c| c.is_ascii_digit()).collect::<String>().chars().rev().collect();
    let prefix = stem[..stem.len() - digits.len()].to_lowercase();
    (prefix, digits.parse().unwrap_or(0))
}

fn sorted(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir).map(|e| e.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    found.sort_by_key(|p| natural_key(&p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()));
    found
}

/// Every markdown page under `dir`, each folder's entries in natural order. A dot folder and
/// node_modules never hold a companion's pages, and a memory kept beside code projects has
/// millions of files in them, so they are not opened: looking through them took minutes at every
/// start. What an entry is comes from the folder's own listing; only a link is followed, and only to a place inside
/// the memory folder. A folder link that leads out is listed as it stands, so `Bundle::take` can name it.
fn md_under(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut found: Vec<(PathBuf, bool)> = entries
        .flatten()
        .map(|e| {
            let is_dir = e.file_type().is_ok_and(|kind| kind.is_dir() || (kind.is_symlink() && e.path().is_dir()));
            (e.path(), is_dir)
        })
        .collect();
    found.sort_by_key(|(p, _)| natural_key(&p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()));
    for (path, is_dir) in found {
        if is_dir {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name.starts_with('.') || name == "node_modules" {
                continue;
            }
            if crate::files::leads_out(root, &path) {
                out.push(path);
            } else {
                md_under(root, &path, out);
            }
        } else if is_md(&path) {
            out.push(path);
        }
    }
}

fn stem(path: &Path) -> String {
    path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
}

/// A file a member keeps to themselves by its name: `*.local.md` or `.env*` (any case).
fn is_private(relative: &str) -> bool {
    let name = relative.rsplit('/').next().unwrap_or(relative).to_lowercase();
    name.ends_with(".local.md") || name.starts_with(".env")
}

/// No console window flashes up when Castle runs git.
fn no_window(command: &mut std::process::Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    #[cfg(not(windows))]
    let _ = command;
}

/// Which of `rels` (relative to `folder`, forward slashes) the folder's git ignores, in one
/// `git check-ignore` run, never through a shell. The paths go in on stdin, so a long diary can
/// never overflow the command line. No git, not a repo, or any failure: nothing is ignored.
fn git_ignored(folder: &Path, rels: &[String]) -> Vec<String> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    if rels.is_empty() {
        return Vec::new();
    }
    let mut command = Command::new("git");
    command
        .args(["check-ignore", "--stdin", "-z"])
        .current_dir(folder)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    no_window(&mut command);
    let Ok(mut child) = command.spawn() else {
        return Vec::new();
    };
    let input: Vec<u8> = rels.iter().flat_map(|r| r.bytes().chain(std::iter::once(0))).collect();
    // written beside the reading, so a full pipe either way can never hold both sides
    let writer = child.stdin.take().map(|mut stdin| std::thread::spawn(move || stdin.write_all(&input)));
    let output = child.wait_with_output();
    if let Some(writer) = writer {
        let _ = writer.join();
    }
    // exit 1 = none ignored, 128 = not a repo: both leave stdout empty
    output
        .map(|o| String::from_utf8_lossy(&o.stdout).split('\0').map(|p| p.replace('\\', "/")).filter(|p| !p.is_empty()).collect())
        .unwrap_or_default()
}

/// Every file a collector may take, relative: what the folder's git is asked about.
fn candidates(folder: &Path) -> Vec<String> {
    let mut files = vec![folder.join("master-memory.md"), folder.join(crate::traits::MARKDOWN_FILE), folder.join(crate::decrees::MARKDOWN_FILE), folder.join(crate::profile::EXPORT_FILE)];
    for dir in ["main", "daily-diary", "projects", "plans"] {
        md_under(folder, &folder.join(dir), &mut files);
    }
    files.into_iter().filter(|p| p.is_file()).map(|p| relative(folder, &p)).collect()
}

/// The date a diary page's name starts with, and the rest of the name as words:
/// "2026-11-27-DHelm-Journal" -> ("2026-11-27", "DHelm Journal"). None unless the date is
/// followed by `-` or `_` (the words may be empty: "2026-11-27-").
fn dated_name(name: &str) -> Option<(String, String)> {
    let date = name.get(..10).filter(|d| crate::door::is_date(d))?;
    let rest = name[10..].strip_prefix(['-', '_'])?;
    let words = rest.replace(['-', '_'], " ").split_whitespace().collect::<Vec<_>>().join(" ");
    Some((date.to_string(), words))
}

// ---------- collect ----------

/// True for the template's empty diary page: it still carries the brackets nobody filled in
/// and holds no entry, only the old rule about archiving a file at 1000 lines.
pub fn is_placeholder_diary(text: &str) -> bool {
    text.contains("[AI will track automatically]") || text.contains("[Date when first entry added]")
}

/// Removes diary rows that are that placeholder (a memory moved in before Castle knew it was
/// not an entry). The file itself stays kept in imported_files. Returns how many went.
pub fn drop_placeholder_entries(conn: &mut Conn) -> Result<usize, String> {
    let rows: Vec<(u64, String)> = conn.query("SELECT id, body FROM diary_entries WHERE source_file IS NOT NULL").map_err(sql("Reading the diary"))?;
    let mut gone = 0;
    for (id, body) in rows {
        if is_placeholder_diary(&body) {
            conn.exec_drop("DELETE FROM diary_entries WHERE id = ?", (id,)).map_err(sql("Tidying the diary"))?;
            gone += 1;
        }
    }
    Ok(gone)
}

/// The diary in all its shapes: `current/YYYY-MM-DD.md`, `current/YYYY-MM-DD/*.md`,
/// `Daily-Diary-NNN.md`, and both shapes again under `archived/YYYY-MM/`. One row per file,
/// its text whole; the day's files are numbered in their own order.
fn collect_diary(folder: &Path, bundle: &mut Bundle) {
    let diary = folder.join("daily-diary");
    // (date, file) in reading order
    let mut found: Vec<(Option<String>, PathBuf)> = Vec::new();
    let day_folder = |dir: &Path, found: &mut Vec<(Option<String>, PathBuf)>| {
        for path in sorted(dir) {
            let name = stem(&path);
            if is_md(&path) && crate::door::is_date(&name) {
                found.push((Some(name), path));
            } else if let Some((date, _)) = dated_name(&name).filter(|_| is_md(&path)) {
                // "2026-11-27-DHelm-Journal.md": the day it starts with
                found.push((Some(date), path));
            } else if path.is_dir() && crate::door::is_date(&name) {
                for file in sorted(&path).into_iter().filter(|f| is_md(f)) {
                    found.push((Some(name.clone()), file));
                }
            } else if is_md(&path) && dir != diary.as_path() && !dir.ends_with("current") {
                // an undated page inside an archived month
                found.push((None, path));
            }
        }
    };
    for path in sorted(&diary) {
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        if is_md(&path) && name.starts_with("Daily-Diary-") {
            found.push((None, path));
        }
    }
    for month in sorted(&diary.join("archived")).into_iter().filter(|p| p.is_dir()) {
        day_folder(&month, &mut found);
    }
    day_folder(&diary.join("current"), &mut found);
    // the old rules for archiving diary files: kept, taken off the disk, never a diary page
    bundle.take(folder, &diary.join("daily-diary-protocol.md"));

    let mut numbers: BTreeMap<Option<String>, u32> = BTreeMap::new();
    for (date, path) in found {
        if !bundle.take(folder, &path) {
            continue;
        }
        let source_file = relative(folder, &path);
        let text = bundle.body_of(&source_file).unwrap_or_default();
        // the template's empty page is kept as a file in the database, never shown as an entry
        if is_placeholder_diary(text) {
            continue;
        }
        // a page with no heading of its own: the words after a dated name, or the name itself
        let title = memory::diary_title(text).unwrap_or_else(|| {
            let name = stem(&path);
            dated_name(&name).map(|(_, words)| words).filter(|w| !w.is_empty()).unwrap_or(name)
        });
        let n = numbers.entry(date.clone()).or_insert(0);
        *n += 1;
        bundle.diary.push(DiaryRow { date, session_no: *n, title, source_file });
    }
}

/// One reminder line: "- **Title** (by 2026-11-10): what".
pub fn reminder_line(item: &str, open: bool) -> Option<ReminderRow> {
    let item = item.trim();
    let (head, detail) = item.split_once(':').map(|(h, d)| (h.trim(), d.trim())).unwrap_or((item, ""));
    let due = head.split_once("(by ").and_then(|(_, rest)| rest.split(')').next()).map(|d| d.trim().to_string()).filter(|d| crate::door::is_date(d));
    let title = match (head.find("**"), head.rfind("**")) {
        (Some(a), Some(b)) if b > a + 2 => head[a + 2..b].trim(),
        _ => head.split(" (").next().unwrap_or(head).trim().trim_matches('*').trim(),
    };
    (!title.is_empty()).then(|| {
        let (title, detail) = fit_title(title, detail);
        ReminderRow { title, due, detail, open }
    })
}

/// The reminders table keeps a title in 255 characters, and a longer one stopped the whole move
/// ("Moving a reminder did not work"). It is cut there with "…" and said in full at the start of
/// the detail, so nothing is lost.
const TITLE_ROOM: usize = 255;

fn fit_title(title: &str, detail: &str) -> (String, String) {
    if title.chars().count() <= TITLE_ROOM {
        return (title.to_string(), detail.to_string());
    }
    let cut: String = title.chars().take(TITLE_ROOM - 1).collect();
    let full = if detail.is_empty() { title.to_string() } else { format!("{title}: {detail}") };
    (format!("{}…", cut.trim_end()), full)
}

/// A reminder item's own box: "[ ] Call" -> (open, "Call"), "[x] Call" / "[X] Call" -> (done,
/// "Call"). None for an item without one.
fn checkbox(item: &str) -> Option<(bool, &str)> {
    let item = item.trim_start();
    let (open, rest) = match item.get(..3)? {
        "[ ]" => (true, &item[3..]),
        "[x]" | "[X]" => (false, &item[3..]),
        _ => return None,
    };
    (rest.is_empty() || rest.starts_with(char::is_whitespace)).then(|| (open, rest.trim_start()))
}

/// The reminders: an item with a box is open or done by its box, whatever heading it sits
/// under; an item without one is open only under `## Open`.
fn collect_reminders(folder: &Path, bundle: &mut Bundle) {
    let path = folder.join("main").join("reminders.md");
    if !bundle.take(folder, &path) {
        return;
    }
    let text = bundle.body_of("main/reminders.md").unwrap_or_default().to_string();
    let mut open = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(heading) = trimmed.strip_prefix("## ") {
            open = heading.trim().eq_ignore_ascii_case("open");
        } else if let Some(item) = trimmed.strip_prefix("- ") {
            let row = match checkbox(item) {
                Some((boxed_open, rest)) => reminder_line(rest, boxed_open),
                None => reminder_line(item, open),
            };
            bundle.reminders.extend(row);
        }
    }
}

/// How many characters a project's status and its "last accessed" text hold in the database
/// (both columns are VARCHAR(64)).
const PROJECT_TEXT_MAX: usize = 64;

/// `text` cut to at most `max` characters, ending in "…" when something was cut, so a long line
/// in the project list can never be refused by the column it goes into. The whole list stays
/// kept as a file in the database either way.
fn fit(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut cut: String = text.chars().take(max - 1).collect();
    cut.truncate(cut.trim_end().len());
    cut.push('…');
    cut
}

/// Why a project row was refused, naming the project: the database's own code tells a value that
/// is too long (1406) from anything else.
fn project_error(name: &str, error: &mysql::Error) -> String {
    let why = match error {
        mysql::Error::MySqlError(e) if e.code == 1406 => "one of its values is longer than the database holds",
        mysql::Error::MySqlError(_) => "the database refused it",
        _ => "the database could not be reached",
    };
    format!("Moving the project \"{name}\" did not work ({why}), so nothing was changed.")
}

/// The project list's rows (both shelves), then every project page the list does not name.
fn collect_projects(folder: &Path, bundle: &mut Bundle) {
    let projects = folder.join("projects");
    let list = projects.join("project-list.md");
    if bundle.take(folder, &list) {
        let text = bundle.body_of("projects/project-list.md").unwrap_or_default().to_string();
        let mut archived = false;
        for line in text.lines() {
            let trimmed = line.trim();
            if let Some(heading) = trimmed.strip_prefix("## ") {
                archived = heading.to_lowercase().contains("archiv");
                continue;
            }
            if !trimmed.starts_with('|') || trimmed.contains("---") {
                continue;
            }
            let cells: Vec<&str> = trimmed.trim_matches('|').split('|').map(str::trim).collect();
            if cells.len() < 2 || cells[0].eq_ignore_ascii_case("pos") || cells[1].eq_ignore_ascii_case("project") || cells[1].is_empty() {
                continue;
            }
            let cell = cells[1];
            let (name, file) = match (cell.find('['), cell.find("]("), cell.rfind(')')) {
                (Some(a), Some(b), Some(c)) if a < b && b < c => (cell[a + 1..b].to_string(), Some(format!("projects/{}", cell[b + 2..c].trim_start_matches("./")))),
                _ => (cell.to_string(), None),
            };
            // a link that climbs out of the memory folder is somebody's own file, not a page of it
            let source_file = file.and_then(|written| match crate::files::inside(&written) {
                Some(f) => Some(f).filter(|f| bundle.take(folder, &folder.join(f))),
                None => {
                    bundle.leave(written);
                    None
                }
            });
            let cell_at = |i: usize| cells.get(i).map(|c| c.to_string()).filter(|c| !c.is_empty());
            // the list's cells can be a whole sentence; the database's columns hold 64 characters
            let status = cell_at(3).map(|c| fit(&c, PROJECT_TEXT_MAX));
            let last_updated = cell_at(2).map(|c| fit(&c, PROJECT_TEXT_MAX));
            bundle.projects.push(ProjectRow { name, status, archived, last_updated, source_file });
        }
    }
    let mut pages = Vec::new();
    md_under(folder, &projects, &mut pages);
    for path in pages {
        let source = relative(folder, &path);
        if source == "projects/project-list.md" || bundle.projects.iter().any(|p| p.source_file.as_deref() == Some(&source)) {
            continue;
        }
        if !bundle.take(folder, &path) {
            continue;
        }
        let text = bundle.body_of(&source).unwrap_or_default();
        let name = text.lines().find_map(|l| l.trim().strip_prefix("# ")).map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).unwrap_or_else(|| stem(&path));
        if bundle.projects.iter().any(|p| p.name == name) {
            // a second page with a name already taken stays kept as a file in the database only
            continue;
        }
        bundle.projects.push(ProjectRow { name, status: None, archived: source.contains("/archived/"), last_updated: None, source_file: Some(source) });
    }
}

/// The memory architecture: master-memory.md and main/*.md (the reminders are rows of their
/// own), with the session memory apart because it is kept by section.
fn collect_memory(folder: &Path, bundle: &mut Bundle) {
    let mut files = vec![folder.join("master-memory.md")];
    files.extend(sorted(&folder.join("main")).into_iter().filter(|p| is_md(p)));
    for path in files {
        let source = relative(folder, &path);
        if source == "main/reminders.md" || !bundle.take(folder, &path) {
            continue;
        }
        if crate::mirror::is_session_file(&source) && bundle.session.is_none() {
            bundle.session = Some(source);
        } else {
            bundle.memory.push(source);
        }
    }
}

/// The approved plans "Move back to files" wrote: `plans/*.md` that open with the castle-plan
/// header and still hold a box to walk. Any other file there is the member's own, never taken.
fn collect_plans(folder: &Path, bundle: &mut Bundle) {
    let mut files: Vec<PathBuf> = sorted(&folder.join("plans")).into_iter().filter(|p| is_md(p)).collect();
    // in the order they were kept (the id before the title), so they are kept in it again
    files.sort_by_key(|p| stem(p).split('-').next().and_then(|n| n.parse::<u64>().ok()).unwrap_or(u64::MAX));
    for path in files {
        let headed = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| crate::plans::read_plan_header(&text).map(|(_, rest)| crate::plans::parse_plan(rest).boxes() > 0))
            .unwrap_or(false);
        if headed && bundle.take(folder, &path) {
            bundle.plans.push(relative(folder, &path));
        }
    }
}

pub fn collect(folder: &Path) -> Bundle {
    // the private files are known before anything is read, so no collector can take one
    let mut bundle = Bundle { ignored: git_ignored(folder, &candidates(folder)), ..Bundle::default() };
    collect_diary(folder, &mut bundle);
    collect_memory(folder, &mut bundle);
    collect_reminders(folder, &mut bundle);
    collect_projects(folder, &mut bundle);
    collect_plans(folder, &mut bundle);
    let traits = folder.join(crate::traits::MARKDOWN_FILE);
    if traits.is_file() && bundle.take(folder, &traits) {
        bundle.traits = Some(crate::traits::MARKDOWN_FILE.to_string());
    }
    let decrees = folder.join(crate::decrees::MARKDOWN_FILE);
    if decrees.is_file() && bundle.take(folder, &decrees) {
        bundle.decrees = Some(crate::decrees::MARKDOWN_FILE.to_string());
    }
    let profile = folder.join(crate::profile::EXPORT_FILE);
    if profile.is_file() && bundle.take(folder, &profile) {
        bundle.profile = Some(crate::profile::EXPORT_FILE.to_string());
    }
    bundle
}

// ---------- load ----------

fn sql(what: &'static str) -> impl Fn(mysql::Error) -> String {
    move |_| format!("{what} did not work, so nothing was changed.")
}

/// Writes the bundle in one transaction and reads every body back before keeping it.
pub fn load(conn: &mut Conn, bundle: &Bundle) -> Result<(), String> {
    let mut tx = conn.start_transaction(TxOpts::default()).map_err(sql("Opening the database"))?;
    for original in &bundle.originals {
        tx.exec_drop(
            "INSERT INTO imported_files (path, body, sha256) VALUES (?, ?, ?) ON DUPLICATE KEY UPDATE body = VALUES(body), sha256 = VALUES(sha256), imported_at = NOW()",
            (&original.path, &original.body, crate::db::sha256_hex(original.body.as_bytes())),
        )
        .map_err(sql("Keeping a file"))?;
    }
    for row in &bundle.diary {
        tx.exec_drop(
            "INSERT INTO diary_entries (entry_date, session_no, title, body, source_file) VALUES (?, ?, ?, ?, ?) \
             ON DUPLICATE KEY UPDATE entry_date = VALUES(entry_date), title = VALUES(title), body = VALUES(body)",
            (&row.date, row.session_no, &row.title, bundle.body_of(&row.source_file).unwrap_or_default(), &row.source_file),
        )
        .map_err(sql("Moving a diary page"))?;
    }
    for (position, row) in bundle.reminders.iter().enumerate() {
        let state = if row.open { "open" } else { "done" };
        let there: Option<u64> = tx
            .exec_first("SELECT id FROM reminders WHERE title = ? AND state = ? AND detail = ? LIMIT 1", (&row.title, state, &row.detail))
            .map_err(sql("Reading the reminders"))?;
        if there.is_none() {
            tx.exec_drop(
                "INSERT INTO reminders (title, due_date, detail, state, position, done_at) VALUES (?, ?, ?, ?, ?, IF(? = 'done', NOW(), NULL))",
                (&row.title, &row.due, &row.detail, state, position as u32 + 1, state),
            )
            .map_err(sql("Moving a reminder"))?;
        }
    }
    for row in &bundle.projects {
        let shelf = if row.archived { "archived" } else { "active" };
        let body = row.source_file.as_deref().and_then(|f| bundle.body_of(f));
        tx.exec_drop(
            "INSERT INTO projects (name, status, shelf, body, source_file, last_updated) VALUES (?, ?, ?, ?, ?, ?) \
             ON DUPLICATE KEY UPDATE status = VALUES(status), shelf = VALUES(shelf), body = VALUES(body), source_file = VALUES(source_file), last_updated = VALUES(last_updated)",
            (&row.name, &row.status, shelf, body, &row.source_file, &row.last_updated),
        )
        .map_err(|e| project_error(&row.name, &e))?;
    }
    for path in &bundle.memory {
        crate::mirror::save_memory(&mut tx, path, bundle.body_of(path).unwrap_or_default())?;
    }
    if let Some(file) = &bundle.session {
        crate::mirror::save_session_whole(&mut tx, file, bundle.body_of(file).unwrap_or_default())?;
        if crate::mirror::session_text(&mut tx)?.as_str() != bundle.body_of(file).unwrap_or_default() {
            return Err("The session memory did not read back the same, so nothing was changed.".into());
        }
    }
    for path in &bundle.memory {
        if crate::mirror::memory_file(&mut tx, path)?.as_deref() != bundle.body_of(path) {
            return Err(format!("{path} did not read back the same, so nothing was changed."));
        }
    }

    // read back: the database must hold every file exactly, and every diary page whole
    for original in &bundle.originals {
        let kept: Option<String> = tx.exec_first("SELECT body FROM imported_files WHERE path = ?", (&original.path,)).map_err(sql("Checking a file"))?;
        if kept.as_deref() != Some(original.body.as_str()) {
            return Err(format!("{} did not read back the same from the database, so nothing was changed.", original.path));
        }
    }
    for row in &bundle.diary {
        let kept: Option<String> = tx
            .exec_first("SELECT body FROM diary_entries WHERE source_file = ? AND session_no = ?", (&row.source_file, row.session_no))
            .map_err(sql("Checking a diary page"))?;
        if kept.as_deref() != bundle.body_of(&row.source_file) {
            return Err(format!("The diary page {} did not read back the same, so nothing was changed.", row.source_file));
        }
    }
    if let Some(path) = &bundle.traits {
        let traits = crate::traits::from_markdown(bundle.body_of(path).unwrap_or_default());
        crate::traits::load_all(&mut tx, &traits).map_err(|_| "The traits could not be kept, so nothing was changed.".to_string())?;
    }
    if let Some(path) = &bundle.decrees {
        let decrees = crate::decrees::from_markdown(bundle.body_of(path).unwrap_or_default());
        crate::decrees::load_all(&mut tx, &decrees).map_err(|_| "Your decrees could not be kept, so nothing was changed.".to_string())?;
    }
    if let Some(path) = &bundle.profile {
        for reading in crate::profile::from_json(bundle.body_of(path).unwrap_or_default()) {
            crate::profile::save_in(&mut tx, &reading).map_err(|_| "Your profile readings could not be kept, so nothing was changed.".to_string())?;
        }
    }
    // each plan copied in again as it was approved, then its boxes, status and times put back
    for path in &bundle.plans {
        let Some((meta, rendered)) = bundle.body_of(path).and_then(crate::plans::read_plan_header) else {
            continue;
        };
        let refused = |e: String| format!("The plan {path} could not be kept ({}), so nothing was changed.", e.trim_end_matches('.'));
        let text = crate::plans::approved_text(rendered, &meta);
        let (id, _, duplicate) = crate::plans::copy_plan_in(&mut tx, &meta.folder, &text, meta.source.as_deref()).map_err(refused)?;
        // a plan the database already holds keeps its own progress
        if !duplicate {
            crate::plans::restore_states(&mut tx, id, &crate::plans::states_from_file(rendered, &meta), &meta.status, &meta.approved).map_err(refused)?;
        }
    }
    let diary_there: Option<u64> = tx.query_first("SELECT COUNT(*) FROM diary_entries WHERE source_file IS NOT NULL").map_err(sql("Counting the diary"))?;
    if (diary_there.unwrap_or(0) as usize) < bundle.diary.len() {
        return Err("The diary's count did not match, so nothing was changed.".into());
    }
    tx.commit().map_err(sql("Keeping the import"))
}

// ---------- delete ----------

/// Deletes the markdown the database now holds, then the folders left empty inside the
/// diary, the projects and the link. Returns how many files went.
pub fn delete_originals(folder: &Path, bundle: &Bundle) -> Result<usize, String> {
    let mut gone = 0;
    let mut parents: Vec<PathBuf> = Vec::new();
    for original in &bundle.originals {
        let path = folder.join(&original.path);
        // only a file that still is what was imported, and still where it was: in the memory folder
        if !crate::files::lives_in(folder, &path) || std::fs::read(&path).ok().as_deref() != Some(original.body.as_bytes()) {
            continue;
        }
        std::fs::remove_file(&path).map_err(|_| format!("{} is in the database but could not be deleted.", original.path))?;
        gone += 1;
        if let Some(parent) = path.parent() {
            if !parents.contains(&parent.to_path_buf()) {
                parents.push(parent.to_path_buf());
            }
        }
    }
    // deepest first; remove_dir only removes an empty folder, and never the memory folder itself
    parents.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
    for mut dir in parents {
        while dir != folder && dir.starts_with(folder) && std::fs::remove_dir(&dir).is_ok() {
            match dir.parent() {
                Some(parent) => dir = parent.to_path_buf(),
                None => break,
            }
        }
    }
    Ok(gone)
}

/// The whole move: collect, load and check, dump, delete. `before_delete` runs after the
/// database holds everything and before any file goes (Castle backs up there).
pub fn move_in(conn: &mut Conn, folder: &Path, before_delete: impl FnOnce() -> Result<(), String>) -> Result<Counts, String> {
    let bundle = collect(folder);
    let mut counts = bundle.counts();
    // the skills are taken in too, and stay on disk as the mirror the CLI reads
    counts.skills = crate::mirror::sync_skills(conn, folder)?.skills;
    if bundle.originals.is_empty() {
        return Ok(counts);
    }
    load(conn, &bundle)?;
    // APPEARANCE's notes come in too (kept in imported_files, then removed); its pictures stay
    crate::memdb::migrate(conn)?;
    crate::appearance_db::take_in(conn, folder)?;
    crate::library_db::take_in(conn, folder)?;
    // stories, songs, studio documents and the words beside each picture (memory_rows.rs)
    crate::memory_rows::take_in(conn, folder, true)?;
    // the companion's three books, when a memory written out by Castle comes back (books.rs)
    crate::books::take_in(conn, folder)?;
    crate::door::dump(conn, &folder.join("backup").join("memory.sql"))?;
    before_delete()?;
    delete_originals(folder, &bundle)?;
    Ok(counts)
}

/// The way back: the whole memory written out into the memory folder as files again, every
/// skill a whole file, the database emptied, and the folder no longer pointed at it. After
/// this the memory is exactly a memory kept in files, and it can be moved in again.
/// Rows that have no file of their own (notes, the calendar, receipts, bookmarks and more) stay in
/// a whole copy of the database beside them; without that copy nothing is emptied.
pub fn move_out(conn: &mut Conn, folder: &Path) -> Result<String, String> {
    // every skill back to a whole SKILL.md before the database lets go of it
    let stubbed: Vec<(String, String)> = conn.query("SELECT plugin, name FROM skills WHERE stubbed = 1").map_err(sql("Reading the skills"))?;
    for (plugin, name) in stubbed {
        crate::mirror::set_stub(conn, folder, &plugin, &name, false)?;
    }
    // the copy holds everything private, so git must already leave it alone
    crate::backup::ensure_safety_ignore(folder).map_err(|_| "The backup's safety list could not be written. Nothing was moved.".to_string())?;
    let before = crate::memplace::checksums(conn)?;
    let kept = kept_copy(folder, &chrono::Local::now().format("%Y%m%d-%H%M%S").to_string());
    crate::door::dump(conn, &folder.join(&kept)).map_err(|why| format!("{why} Nothing was moved."))?;
    let ask = crate::door::parse(&["export".to_string(), "--to".to_string(), folder.display().to_string()])?;
    let line = crate::door::run(conn, &ask, folder)?;
    let written = crate::memplace::written_since(&before, &crate::memplace::checksums(conn)?);
    if !written.is_empty() {
        return Err(format!("Something was written to the memory meanwhile ({}), so the database was not emptied and stays your memory. Try again when nothing is running.", written.join(", ")));
    }
    // only now, with the files written: the tables go, the .env lets go, the dump goes
    let tables: Vec<String> = conn.query("SHOW TABLES").map_err(sql("Reading the database"))?;
    let halfway = |_| format!("Your memory is written as files, but the database could not be emptied to the end. Everything it held is in {kept}, in your memory folder.");
    conn.query_drop("SET FOREIGN_KEY_CHECKS=0").map_err(halfway)?;
    for table in tables {
        conn.query_drop(format!("DROP TABLE IF EXISTS `{table}`")).map_err(halfway)?;
    }
    crate::memdb::clear_env(folder).map_err(|why| format!("{why} Everything the database held is in {kept}, in your memory folder."))?;
    let _ = std::fs::remove_file(folder.join(crate::backup::DUMP_FILE));
    Ok(format!("{}; whole copy: {kept}", line.replacen("EXPORT", "MOVED OUT", 1)))
}

/// Where a whole copy of the database stays when the memory goes back to files: a name no copy has
/// yet, and never the backup's own, which would say that the memory still lives in a database.
fn kept_copy(folder: &Path, stamp: &str) -> String {
    (1..)
        .map(|n| if n == 1 { format!("backup/before-move-out-{stamp}.sql") } else { format!("backup/before-move-out-{stamp}-{n}.sql") })
        .find(|name| !folder.join(name).exists())
        .expect("a free name")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reminder_with_a_very_long_title_still_fits_and_loses_nothing() {
        let long = "é".repeat(300);
        let row = reminder_line(&format!("**{long}** (by 2026-11-10): call them"), true).unwrap();
        assert_eq!(row.title.chars().count(), 255);
        assert!(row.title.ends_with('…'));
        assert_eq!(row.detail, format!("{long}: call them"));
        assert_eq!(row.due.as_deref(), Some("2026-11-10"));
        // an ordinary title is left exactly as it was
        let row = reminder_line("**Call** (by 2026-11-10): the clinic", true).unwrap();
        assert_eq!((row.title.as_str(), row.detail.as_str()), ("Call", "the clinic"));
    }

    #[test]
    fn the_pages_under_a_folder_leave_out_code_folders() {
        let root = std::env::temp_dir().join(format!("castle-import-md-under-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let page = |dir: &Path, name: &str| {
            std::fs::create_dir_all(dir).unwrap();
            std::fs::write(dir.join(name), "x\n").unwrap();
        };
        let projects = root.join("projects");
        page(&projects, "project-list.md");
        page(&projects.join("active"), "page-10.md");
        page(&projects.join("active"), "page-2.md");
        page(&projects.join("active"), "notes.txt"); // not markdown
        // a page far down is still a page: there is no depth limit
        page(&projects.join("app").join("docs").join("a").join("b").join("c").join("d").join("e"), "deep.md");
        // code folders are never opened
        page(&projects.join("app").join("node_modules").join("pkg"), "README.md");
        page(&projects.join("app").join(".git"), "description.md");
        page(&projects.join(".cache").join("x"), "y.md");
        let mut found = Vec::new();
        md_under(&root, &projects, &mut found);
        let names: Vec<String> = found.iter().map(|p| relative(&root, p)).collect();
        assert_eq!(names, vec!["projects/active/page-2.md", "projects/active/page-10.md", "projects/app/docs/a/b/c/d/e/deep.md", "projects/project-list.md"]);
        std::fs::remove_dir_all(&root).unwrap();
    }

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures").join(name)
    }

    fn copy_dir(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap().flatten() {
            let target = to.join(entry.file_name());
            if entry.path().is_dir() {
                copy_dir(&entry.path(), &target);
            } else {
                std::fs::copy(entry.path(), target).unwrap();
            }
        }
    }

    /// The `memory-existing` fixture copied to a scratch folder, plus a folder-per-day diary,
    /// an archived month, an old numbered page, an unlisted project and two link notes.
    fn rich(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("castle-import-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        copy_dir(&fixture("memory-existing"), &root);
        let w = |rel: &str, text: &str| {
            let path = root.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        w("daily-diary/current/2026-11-10/diary-1.md", "# Diary\r\n\r\n## Morning - The clinic moved\r\nRows now.\r\n");
        w("daily-diary/current/2026-11-10/diary-2.md", "# Diary\n\n## The board breathes\nIt's \"alive\" 💜\n");
        w("daily-diary/current/2026-11-10/diary-10.md", "## Tenth\nlate\n");
        w("daily-diary/archived/2026-10/2026-10-03.md", "# Daily Diary - October 3\n\n## Session 1 - Autumn\nLeaves.\n");
        w("daily-diary/Daily-Diary-001.md", "# Daily Diary - First Day\nhello\n");
        w("daily-diary/Daily-Diary-002.md", "# \u{1F3AF} **Auto-Archive Protocol**\n- **Lines**: [AI will track automatically]\n- **Created**: [Date when first entry added]\nWhen this file reaches 1000 lines: move it to archive/\n");
        w("daily-diary/daily-diary-protocol.md", "# Daily Diary Protocol\nArchive at 1000 lines.\n");
        w("projects/archived/old-blog.md", "# Old blog\n\nRetired.\n");
        w("link/notes/main/1762750000-story.md", "from: story\nto: main\nat: 2026-11-10 04:46 UTC\nwake: yes\nword: \"save it\"\nabout: the tale paused\n");
        w("link/read/main/1762740000-room.md", "from: room\nto: main\nat: 2026-11-10 02:00 UTC\nwake: no\nabout: a guest said hello\n");
        w("link/README.md", "how the link works\n");
        w("main/current-session.md", "# Session\r\n\r\n## Now\r\n- planning\r\n\r\n## Open threads\n- the garden\n");
        w("main/relationship-memory.md", "# Rin\nlikes tea\n");
        w("plugins/rin-skills/skills/save-diary/SKILL.md", "---\nname: save-diary\ndescription: Writes today into the diary\n---\n# Save diary\n");
        w("plugins/rin-skills/skills/save-diary/reference/flows.md", "flows\n");
        // the appearance card is written by the dev Castle and kept out of git, so a clean checkout has none
        w("appearance/companion.md", "# Rin\nsilver hair\n");
        std::fs::write(root.join("daily-diary/current/2026-11-09.md"), [0xff, 0xfe, 0x00, 0x41]).unwrap();
        root
    }

    #[test]
    fn file_names_sort_the_way_people_count() {
        let mut names = vec!["diary-10.md", "diary-2.md", "diary-1.md", "notes.md"];
        names.sort_by_key(|n| natural_key(n));
        assert_eq!(names, vec!["diary-1.md", "diary-2.md", "diary-10.md", "notes.md"]);
    }

    #[test]
    fn a_long_text_is_cut_to_what_the_column_holds_and_a_short_one_is_left_alone() {
        assert_eq!(fit("LIVE - 2026-11-20", 64), "LIVE - 2026-11-20");
        let exactly: String = "a".repeat(64);
        assert_eq!(fit(&exactly, 64), exactly);
        let long = format!("\u{1F7E2} LIVE - 2026-11-20: {}", "word ".repeat(100));
        let cut = fit(&long, 64);
        assert!(cut.chars().count() <= 64, "{} characters", cut.chars().count());
        assert!(cut.ends_with('\u{2026}') && cut.starts_with("\u{1F7E2} LIVE - 2026-11-20: word"), "{cut}");
        assert!(!cut.contains(" \u{2026}"), "no space is left before the cut mark");
    }

    #[test]
    fn a_status_line_longer_than_the_column_no_longer_stops_the_move() {
        let root = std::env::temp_dir().join(format!("castle-import-longstatus-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("projects").join("active")).unwrap();
        std::fs::write(root.join("projects").join("active").join("orbit.md"), "# Orbit\n\nNotes.\n").unwrap();
        let sentence = "\u{1F7E2} LIVE \u{2014} 2026-11-20: card sharing by link live and the push notifications tested on his phone ".repeat(8);
        let list = format!(
            "## Active\n\n| Pos | Project | Last Accessed | Status |\n|-----|---------|---------------|--------|\n| #1 | [Orbit](active/orbit.md) | 2026-11-20 | {sentence} |\n| #2 | [Small](active/small.md) | 2026-11-19 | LIVE |\n"
        );
        std::fs::write(root.join("projects").join("project-list.md"), list).unwrap();
        let bundle = collect(&root);
        let orbit = bundle.projects.iter().find(|p| p.name == "Orbit").expect("Orbit is listed");
        let status = orbit.status.as_deref().unwrap();
        assert!(status.chars().count() <= PROJECT_TEXT_MAX, "{} characters", status.chars().count());
        assert!(status.ends_with('\u{2026}'));
        assert_eq!(orbit.source_file.as_deref(), Some("projects/active/orbit.md"), "its page is still attached");
        assert_eq!(bundle.projects.iter().find(|p| p.name == "Small").unwrap().status.as_deref(), Some("LIVE"), "a short status is untouched");
        assert!(bundle.body_of("projects/project-list.md").unwrap().contains(sentence.trim()), "the whole list is still kept as a file");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_refused_project_is_named_with_the_reason() {
        let too_long = mysql::Error::MySqlError(mysql::MySqlError { state: "22001".into(), message: "Data too long for column 'status' at row 1".into(), code: 1406 });
        let message = project_error("Orbit", &too_long);
        assert!(message.contains("\"Orbit\"") && message.contains("longer than the database holds") && message.ends_with("so nothing was changed."), "{message}");
        let other = mysql::Error::MySqlError(mysql::MySqlError { state: "23000".into(), message: "Duplicate entry".into(), code: 1062 });
        assert!(project_error("Pangkor", &other).contains("the database refused it"));
    }

    #[test]
    fn a_reminder_line_gives_its_title_due_date_and_detail() {
        let row = reminder_line("**Finish portfolio homepage** (by 2026-11-10): hero section and contact form", true).unwrap();
        assert_eq!((row.title.as_str(), row.due.as_deref(), row.detail.as_str(), row.open), ("Finish portfolio homepage", Some("2026-11-10"), "hero section and contact form", true));
        let done = reminder_line("**Buy a new notebook** (completed 2026-11-01): done", false).unwrap();
        assert_eq!((done.title.as_str(), done.due, done.open), ("Buy a new notebook", None, false));
        assert_eq!(reminder_line("Water plants", true).unwrap().title, "Water plants");
        assert!(reminder_line("  ", true).is_none());
    }

    #[test]
    fn moving_in_leaves_what_lies_outside_the_memory_folder_alone() {
        use crate::files::tests::{clear, link_folder, memory_and_outside};
        let (base, memory, outside) = memory_and_outside("import");
        for dir in ["projects/active", "daily-diary/archived", "main"] {
            std::fs::create_dir_all(memory.join(dir)).unwrap();
        }
        for dir in ["app/docs", "month", "notes"] {
            std::fs::create_dir_all(outside.join(dir)).unwrap();
        }
        for (file, text) in [("id_key", "a key"), ("app/PLAN.md", "# Plan"), ("app/docs/deep.md", "# Deep"), ("month/2026-10-03.md", "# Autumn"), ("notes/n.md", "# N")] {
            std::fs::write(outside.join(file), text).unwrap();
        }
        std::fs::write(memory.join("projects/active/site.md"), "# Site").unwrap();
        std::fs::write(memory.join("main/me.md"), "# Me").unwrap();
        std::fs::write(
            memory.join("projects/project-list.md"),
            "## Active\n| 1 | [Site](active/site.md) | today | ok |\n| 2 | [Key](../../outside/id_key) | today | ok |\n| 3 | [App](./active/../../../outside/app/PLAN.md) | today | ok |\n| 4 | [Me](../main/me.md) | today | ok |\n",
        )
        .unwrap();
        let links = [memory.join("projects/app"), memory.join("daily-diary/archived/2026-10"), memory.join("main/notes")];
        for (link, to) in links.iter().zip(["app", "month", "notes"]) {
            link_folder(link, &outside.join(to));
        }
        let bundle = collect(&memory);
        let mut taken: Vec<&str> = bundle.originals.iter().map(|o| o.path.as_str()).collect();
        taken.sort();
        assert_eq!(taken, ["main/me.md", "projects/active/site.md", "projects/project-list.md"]);
        assert_eq!(bundle.projects.iter().map(|p| (p.name.as_str(), p.source_file.as_deref())).collect::<Vec<_>>(), [("Site", Some("projects/active/site.md")), ("Key", None), ("App", None), ("Me", Some("main/me.md"))]);
        let mut named = bundle.counts().outside;
        named.sort();
        assert_eq!(named, ["daily-diary/archived/2026-10/2026-10-03.md", "projects/../../outside/id_key", "projects/active/../../../outside/app/PLAN.md", "projects/app"], "the member is told, with nothing read");
        assert_eq!(delete_originals(&memory, &bundle).unwrap(), 3);
        // even a list that names one goes no further than the memory folder
        let planted = Bundle { originals: vec![Original { path: "projects/app/PLAN.md".into(), body: "# Plan".into() }, Original { path: "../outside/id_key".into(), body: "a key".into() }], ..Bundle::default() };
        assert_eq!(delete_originals(&memory, &planted).unwrap(), 0);
        for file in ["id_key", "app/PLAN.md", "app/docs/deep.md", "month/2026-10-03.md", "notes/n.md"] {
            assert!(outside.join(file).is_file(), "{file}");
        }
        clear(&base, &links);
    }

    #[test]
    fn every_shape_of_the_memory_is_collected_and_nothing_is_changed() {
        let root = rich("collect");
        let bundle = collect(&root);
        let counts = bundle.counts();
        // diary: 1 fixture day + 3 in the day folder + 1 archived + 1 numbered; the broken file is named, not taken
        assert_eq!(counts.diary, 6);
        assert_eq!(counts.skipped, vec!["daily-diary/current/2026-11-09.md"]);
        let day: Vec<_> = bundle.diary.iter().filter(|d| d.date.as_deref() == Some("2026-11-10")).collect();
        assert_eq!(day.iter().map(|d| (d.session_no, d.title.as_str())).collect::<Vec<_>>(), vec![(1, "Morning - The clinic moved"), (2, "The board breathes"), (3, "Tenth")]);
        assert!(day[0].source_file.ends_with("2026-11-10/diary-1.md") && day[2].source_file.ends_with("diary-10.md"));
        assert!(bundle.diary.iter().any(|d| d.date.is_none() && d.title == "Daily Diary - First Day"));
        assert!(bundle.diary.iter().any(|d| d.date.as_deref() == Some("2026-10-03") && d.title == "Autumn"));
        // line endings are kept exactly
        assert_eq!(bundle.body_of("daily-diary/current/2026-11-10/diary-1.md").unwrap(), "# Diary\r\n\r\n## Morning - The clinic moved\r\nRows now.\r\n");

        assert_eq!(counts.reminders, 3);
        assert_eq!(bundle.reminders.iter().filter(|r| r.open).count(), 2);
        // two listed (one page exists in the fixture, one does not) + the unlisted archived page
        assert_eq!(bundle.projects.iter().map(|p| (p.name.as_str(), p.archived, p.source_file.is_some())).collect::<Vec<_>>(), vec![
            ("Portfolio site", false, true),
            ("Study notes", false, false),
            ("Old blog", true, true),
        ]);
        assert_eq!(bundle.projects[0].status.as_deref(), Some("In progress"));
        // the link is a live transport, not memory: its notes and README are never taken
        assert!(bundle.originals.iter().all(|o| !o.path.starts_with("link/")));
        // the memory architecture: master, identity, relationship; the session memory apart
        assert_eq!(bundle.memory, vec!["master-memory.md", "main/identity-core.md", "main/relationship-memory.md"]);
        assert_eq!(bundle.session.as_deref(), Some("main/current-session.md"));
        assert_eq!(counts.memory, 4);
        // the template's empty page and the archiving rules are kept as files, never as diary pages
        assert!(bundle.body_of("daily-diary/Daily-Diary-002.md").is_some() && bundle.body_of("daily-diary/daily-diary-protocol.md").is_some());
        assert!(bundle.diary.iter().all(|d| !d.source_file.ends_with("Daily-Diary-002.md") && !d.source_file.ends_with("protocol.md")));
        assert!(is_placeholder_diary(bundle.body_of("daily-diary/Daily-Diary-002.md").unwrap()) && !is_placeholder_diary("# Daily Diary - First Day\nhello\n"));
        // 6 diary + the placeholder + the protocol + reminders + list + 2 project pages + 4 memory files
        assert_eq!(counts.files, 16);
        // skills are never among the files to delete
        assert!(bundle.originals.iter().all(|o| !o.path.starts_with("plugins/")));
        assert!(root.join("daily-diary/current/2026-11-08.md").is_file());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn only_files_that_are_still_what_was_imported_are_deleted() {
        let root = rich("delete");
        let bundle = collect(&root);
        // changed after the import was read: must stay
        std::fs::write(root.join("main/reminders.md"), "# Reminders\n## Open\n- **New since**\n").unwrap();
        let gone = delete_originals(&root, &bundle).unwrap();
        assert_eq!(gone, 15);
        assert!(root.join("main/reminders.md").is_file());
        assert!(!root.join("daily-diary/current/2026-11-10").exists());
        assert!(!root.join("daily-diary/archived").exists());
        assert!(!root.join("projects").exists());
        // what was never imported is untouched
        assert!(root.join("daily-diary/current/2026-11-09.md").is_file());
        assert!(root.join("link/README.md").is_file() && root.join(".env").is_file());
        assert!(root.join("link/notes/main/1762750000-story.md").is_file() && root.join("link/read/main/1762740000-room.md").is_file());
        // the memory files went; the skills' files stay (they are the mirror)
        assert!(!root.join("master-memory.md").exists() && !root.join("main/identity-core.md").exists());
        assert!(root.join("plugins/rin-skills/skills/save-diary/SKILL.md").is_file());
        // APPEARANCE's notes are taken in by move_in (appearance_db::take_in), never by this
        assert!(root.join("appearance/companion.md").is_file());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn private_files_are_kept_out_named_and_never_deleted() {
        let root = rich("private");
        let w = |rel: &str, text: &str| {
            let path = root.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        w("main/credentials.local.md", "# Keys\nSMTP_PASSWORD=hunter2\n");
        w("main/.env.md", "API_KEY=abc\n");
        w("main/Notes.LOCAL.md", "mine\n");
        w("projects/active/hosting.local.md", "# Hosting\nroot password\n");
        w("daily-diary/current/2026-11-12/notes.local.md", "## Private day\n");
        let bundle = collect(&root);
        let counts = bundle.counts();
        assert_eq!(counts.kept_out, vec!["daily-diary/current/2026-11-12/notes.local.md", "main/.env.md", "main/credentials.local.md", "main/Notes.LOCAL.md", "projects/active/hosting.local.md"]);
        assert!(bundle.originals.iter().all(|o| !counts.kept_out.contains(&o.path)), "none of them is read into the database");
        assert!(bundle.originals.iter().all(|o| !o.body.contains("hunter2") && !o.body.contains("API_KEY")));
        assert!(!bundle.memory.iter().any(|m| m.contains("local") || m.contains(".env")));
        assert!(!bundle.diary.iter().any(|d| d.source_file.contains(".local.")) && !bundle.projects.iter().any(|p| p.name == "Hosting"));
        // everything else is collected exactly as before
        assert_eq!((counts.files, counts.diary, counts.memory), (16, 6, 4));
        assert_eq!(serde_json::to_value(&counts).unwrap()["keptOut"][2], "main/credentials.local.md");
        delete_originals(&root, &bundle).unwrap();
        for kept in &counts.kept_out {
            assert!(root.join(kept).is_file(), "{kept} stays on disk");
        }
        assert!(!root.join("master-memory.md").exists(), "the rest went as usual");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_file_the_memory_folders_git_ignores_is_kept_out() {
        let root = rich("gitignored");
        let git = |args: &[&str]| std::process::Command::new("git").args(args).current_dir(&root).output().map(|o| o.status.success()).unwrap_or(false);
        if !git(&["init", "-q"]) {
            eprintln!("git is not installed here: the ignore rule is not checked");
            let _ = std::fs::remove_dir_all(&root);
            return;
        }
        std::fs::write(root.join(".gitignore"), "main/secrets.md\n2026-11-14/\n").unwrap();
        std::fs::write(root.join("main/secrets.md"), "# Secrets\npassword\n").unwrap();
        std::fs::create_dir_all(root.join("daily-diary/current/2026-11-14")).unwrap();
        std::fs::write(root.join("daily-diary/current/2026-11-14/note.md"), "## hidden day\n").unwrap();
        let bundle = collect(&root);
        assert_eq!(bundle.counts().kept_out, vec!["daily-diary/current/2026-11-14/note.md", "main/secrets.md"]);
        assert_eq!(bundle.counts().diary, 6, "the ignored day is not a diary page");
        assert!(bundle.body_of("main/secrets.md").is_none() && !bundle.memory.contains(&"main/secrets.md".to_string()));
        assert_eq!(bundle.memory, vec!["master-memory.md", "main/identity-core.md", "main/relationship-memory.md"]);
        delete_originals(&root, &bundle).unwrap();
        assert!(root.join("main/secrets.md").is_file() && root.join("daily-diary/current/2026-11-14/note.md").is_file());
        // where git cannot run, nothing is ignored
        assert!(git_ignored(&std::env::temp_dir().join("castle-import-no-such-folder"), &["main/secrets.md".into()]).is_empty());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_diary_page_named_after_its_date_and_more_is_read_with_both() {
        let root = rich("dated");
        let w = |rel: &str, text: &str| {
            let path = root.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        w("daily-diary/current/2026-11-27-DHelm-Journal.md", "Just words, no heading.\n");
        w("daily-diary/current/2026-11-28_morning_walk.md", "# Daily Diary\n\n## Session 1 - By the river\nquiet\n");
        w("daily-diary/archived/2026-10/2026-10-05-Autumn_Notes.md", "leaves\n");
        // not a date at its start, and a date run straight into letters: neither is a dated page
        w("daily-diary/current/notes-2026-11-27.md", "x\n");
        w("daily-diary/current/2026-11-29journal.md", "y\n");
        let bundle = collect(&root);
        let row = |file: &str| bundle.diary.iter().find(|d| d.source_file.ends_with(file)).map(|d| (d.date.clone(), d.title.clone()));
        assert_eq!(row("2026-11-27-DHelm-Journal.md"), Some((Some("2026-11-27".into()), "DHelm Journal".into())));
        assert_eq!(row("2026-11-28_morning_walk.md"), Some((Some("2026-11-28".into()), "By the river".into())), "its own heading wins");
        assert_eq!(row("2026-10-05-Autumn_Notes.md"), Some((Some("2026-10-05".into()), "Autumn Notes".into())));
        assert!(row("notes-2026-11-27.md").is_none() && row("2026-11-29journal.md").is_none());
        assert_eq!(dated_name("2026-11-27-"), Some(("2026-11-27".into(), String::new())));
        assert_eq!(dated_name("2026-11-27"), None);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_reminder_with_a_box_is_open_or_done_by_its_box() {
        let root = std::env::temp_dir().join(format!("castle-import-boxes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("main")).unwrap();
        std::fs::write(
            root.join("main/reminders.md"),
            "# Reminders\n## 2026-11-26 \u{2014} hosting\n- [ ] **Renew the domain** (by 2026-12-01): before it lapses\n- [x] Pay the server\n- [X] **Send invoice**: done\n- Unboxed under a date\n\
             ## Open\n- **Water plants** (by 2026-11-30)\n- [x] Boxed done under Open\n- [ ]\n## Completed\n- [ ] Boxed open under Completed\n- Old thing\n",
        )
        .unwrap();
        let bundle = collect(&root);
        let got: Vec<(&str, Option<&str>, &str, bool)> = bundle.reminders.iter().map(|r| (r.title.as_str(), r.due.as_deref(), r.detail.as_str(), r.open)).collect();
        assert_eq!(got, vec![
            ("Renew the domain", Some("2026-12-01"), "before it lapses", true),
            ("Pay the server", None, "", false),
            ("Send invoice", None, "done", false),
            ("Unboxed under a date", None, "", false),
            ("Water plants", Some("2026-11-30"), "", true),
            ("Boxed done under Open", None, "", false),
            ("Boxed open under Completed", None, "", true),
            ("Old thing", None, "", false),
        ]);
        assert_eq!(checkbox("[x]Call"), None, "a box must stand apart from the words");
        assert_eq!(checkbox("[link](x)"), None);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn only_plan_files_that_carry_the_header_are_collected() {
        let root = rich("plans");
        let meta = crate::plans::PlanMeta { folder: "D:/Work/Castle".into(), status: "open".into(), approved: "2026-11-19 22:01:05".into(), ..Default::default() };
        let small = crate::plans::plan_file(meta.clone(), "# Small\n- [ ] one\n- [x] two\n");
        let w = |rel: &str, text: &str| std::fs::write(root.join(rel), text).unwrap();
        std::fs::create_dir_all(root.join("plans")).unwrap();
        w("plans/10-small.md", &small);
        w("plans/2-first.md", &crate::plans::plan_file(meta.clone(), "# First\n- [ ] a\n"));
        // a headed file with no box left to walk, and the member's own notes: never taken
        w("plans/3-words-only.md", &crate::plans::plan_file(meta, "# Words only\n"));
        w("plans/notes.md", "# My notes\n- [ ] not a kept plan\n");
        let bundle = collect(&root);
        // in the order they were kept: the id before the title
        assert_eq!(bundle.plans, vec!["plans/2-first.md", "plans/10-small.md"]);
        assert_eq!(bundle.counts().plans, 2);
        assert_eq!(bundle.body_of("plans/10-small.md"), Some(small.as_str()));
        assert!(bundle.body_of("plans/notes.md").is_none() && bundle.body_of("plans/3-words-only.md").is_none());
        assert!(!bundle.skipped.iter().any(|s| s.starts_with("plans/")));
        // the plans go with the rest after moving in; the member's own files stay
        delete_originals(&root, &bundle).unwrap();
        assert!(!root.join("plans/10-small.md").exists() && !root.join("plans/2-first.md").exists());
        assert!(root.join("plans/notes.md").is_file() && root.join("plans/3-words-only.md").is_file());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_kept_copy_never_takes_the_name_of_another() {
        let root = std::env::temp_dir().join(format!("castle-kept-copy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("backup")).unwrap();
        let first = kept_copy(&root, "20261230-120000");
        assert_eq!(first, "backup/before-move-out-20261230-120000.sql");
        assert_ne!(first, crate::backup::DUMP_FILE);
        std::fs::write(root.join(&first), "x").unwrap();
        assert_eq!(kept_copy(&root, "20261230-120000"), "backup/before-move-out-20261230-120000-2.sql");
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// Against a real server, on demand (CASTLE_TEST_DB="<port>:<admin>:<password>"): what has no
    /// file of its own is in the whole copy, and that copy brings every table back as it was. A copy
    /// that cannot be written empties nothing. Uses and drops its own database.
    #[test]
    #[ignore]
    fn live_moving_out_keeps_what_files_cannot_hold() {
        let spec = std::env::var("CASTLE_TEST_DB").expect("CASTLE_TEST_DB=port:admin:password");
        let mut parts = spec.splitn(3, ':');
        let port: u16 = parts.next().unwrap().parse().unwrap();
        let (admin, admin_pw) = (parts.next().unwrap().to_string(), parts.next().unwrap_or("").to_string());
        let access = crate::memdb::provision(port, &admin, &admin_pw, &format!("Kept Copy Test {}", std::process::id())).unwrap();
        let mut conn = crate::memdb::open(&access).unwrap();
        crate::memdb::migrate(&mut conn).unwrap();
        let root = std::env::temp_dir().join(format!("castle-kept-copy-live-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        crate::memdb::write_env(&root, &access).unwrap();
        conn.query_drop("INSERT INTO diary_entries (entry_date, session_no, title, body) VALUES ('2026-11-08', 1, 'A page', 'kept')").unwrap();
        conn.query_drop("INSERT INTO browser_visits (host, path, title) VALUES ('example.com', '/', 'Example')").unwrap();
        let snapshot = |conn: &mut Conn| -> Vec<(String, Vec<String>)> {
            let tables: Vec<String> = conn.query("SHOW TABLES").unwrap();
            tables
                .into_iter()
                // caches Castle fills again by itself travel without their rows
                .filter(|t| !crate::door::CACHE_TABLES.contains(&t.as_str()))
                .map(|t| {
                    let rows: Vec<mysql::Row> = conn.query(format!("SELECT * FROM `{t}`")).unwrap();
                    let mut rows: Vec<String> = rows.into_iter().map(|r| r.unwrap().iter().map(|v| v.as_sql(false)).collect::<Vec<_>>().join(",")).collect();
                    rows.sort();
                    (t, rows)
                })
                .collect()
        };
        let before = snapshot(&mut conn);

        // a file stands where the folder should be: the copy cannot be written, so nothing goes
        std::fs::write(root.join("backup"), "in the way").unwrap();
        assert!(move_out(&mut conn, &root).unwrap_err().ends_with("Nothing was moved."));
        assert_eq!(snapshot(&mut conn), before);
        assert!(crate::setup::has_database(&root));
        std::fs::remove_file(root.join("backup")).unwrap();

        let line = move_out(&mut conn, &root).unwrap();
        let kept = line.rsplit_once("; whole copy: ").unwrap().1.to_string();
        assert!(!crate::setup::lives_in_database(&root), "the kept copy does not pass for a backup");
        assert!(snapshot(&mut conn).is_empty());
        crate::door::restore(&mut conn, &root.join(&kept)).unwrap();
        assert_eq!(snapshot(&mut conn), before);

        drop(conn);
        std::fs::remove_dir_all(&root).unwrap();
        let mut root_conn = mysql::Conn::new(mysql::Opts::from(
            mysql::OptsBuilder::new().ip_or_hostname(Some("127.0.0.1")).tcp_port(port).user(Some(admin)).pass(Some(admin_pw)).prefer_socket(false),
        ))
        .unwrap();
        root_conn.query_drop(format!("DROP DATABASE `{}`", access.name)).unwrap();
        for host in ["localhost", "127.0.0.1"] {
            let _ = root_conn.query_drop(format!("DROP USER IF EXISTS '{}'@'{host}'", access.user));
        }
    }

    /// Against a real server, on demand (CASTLE_TEST_DB="<port>:<admin>:<password>"): a move out stopped
    /// because something wrote meanwhile, and tried again as Castle asks, writes each diary page once.
    /// Uses and drops its own database.
    #[test]
    #[ignore]
    fn live_a_move_out_tried_again_writes_each_page_once() {
        let spec = std::env::var("CASTLE_TEST_DB").expect("CASTLE_TEST_DB=port:admin:password");
        let mut parts = spec.splitn(3, ':');
        let port: u16 = parts.next().unwrap().parse().unwrap();
        let (admin, admin_pw) = (parts.next().unwrap().to_string(), parts.next().unwrap_or("").to_string());
        let access = crate::memdb::provision(port, &admin, &admin_pw, &format!("Tried Again Test {}", std::process::id())).unwrap();
        let mut conn = crate::memdb::open(&access).unwrap();
        crate::memdb::migrate(&mut conn).unwrap();
        let root = std::env::temp_dir().join(format!("castle-tried-again-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        crate::memdb::write_env(&root, &access).unwrap();
        conn.query_drop("INSERT INTO diary_entries (entry_date, session_no, title, body) VALUES ('2026-11-08', 1, 'The garden', 'We planned the beds.'), ('2026-11-08', 2, 'The evening', 'Tea.')").unwrap();

        // someone writes all the while
        let on = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
        let writer = {
            let (on, access) = (on.clone(), access.clone());
            std::thread::spawn(move || {
                let mut other = crate::memdb::open(&access).unwrap();
                for n in 0.. {
                    other.query_drop(format!("INSERT INTO browser_visits (host, path, title) VALUES ('example.com', '/{n}', 'Example')")).unwrap();
                    if !on.load(std::sync::atomic::Ordering::Relaxed) {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(2));
                }
            })
        };
        let refused = move_out(&mut conn, &root);
        on.store(false, std::sync::atomic::Ordering::Relaxed);
        writer.join().unwrap();
        assert!(refused.unwrap_err().contains("stays your memory. Try again"));
        assert!(crate::store::moved_in(&mut conn));

        move_out(&mut conn, &root).unwrap();
        let day = std::fs::read_to_string(root.join("daily-diary/current/2026-11-08.md")).unwrap();
        assert_eq!((day.matches("The garden").count(), day.matches("The evening").count()), (1, 1), "{day}");

        drop(conn);
        std::fs::remove_dir_all(&root).unwrap();
        let mut root_conn = mysql::Conn::new(mysql::Opts::from(
            mysql::OptsBuilder::new().ip_or_hostname(Some("127.0.0.1")).tcp_port(port).user(Some(admin)).pass(Some(admin_pw)).prefer_socket(false),
        ))
        .unwrap();
        root_conn.query_drop(format!("DROP DATABASE `{}`", access.name)).unwrap();
        for host in ["localhost", "127.0.0.1"] {
            let _ = root_conn.query_drop(format!("DROP USER IF EXISTS '{}'@'{host}'", access.user));
        }
    }

    /// Against a real server, on demand (CASTLE_TEST_DB="<port>:<admin>:<password>"): approved
    /// plans moved back to files and in again keep their text, ticks, flags, notes, times and
    /// status. Uses and drops its own database.
    #[test]
    #[ignore]
    fn live_plans_move_out_and_back_in() {
        use crate::plans::{copy_plan, mark, Which};
        let spec = std::env::var("CASTLE_TEST_DB").unwrap_or_else(|_| {
            // platform: windows-only - an on-demand live test run on Windows, where Castle's settings live under APPDATA
            let folder = std::env::var("APPDATA").unwrap() + "/com.memorycore.castle/settings.json";
            let port = serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(folder).unwrap()).unwrap()["dbPort"].as_u64().unwrap();
            format!("{port}:root:{}", crate::key::db_root().unwrap_or_default())
        });
        let mut parts = spec.splitn(3, ':');
        let port: u16 = parts.next().unwrap().parse().unwrap();
        let (admin, admin_pw) = (parts.next().unwrap().to_string(), parts.next().unwrap_or("").to_string());
        let access = crate::memdb::provision(port, &admin, &admin_pw, &format!("Plans Move Test {}", std::process::id())).unwrap();
        let mut conn = crate::memdb::open(&access).unwrap();
        crate::memdb::migrate(&mut conn).unwrap();
        let root = std::env::temp_dir().join(format!("castle-import-plans-live-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();

        let folder = "D:/Work/Castle";
        let body = "# Small plan\n## Phase 1: Start\n- [ ] Task 1.1 One\n  - detail\n- [ ] Seal\n- [x] Task 1.2 Two\n- [ ] Task 1.3 Three\n```\n- [ ] example\n```\n";
        let (id, ..) = copy_plan(&mut conn, folder, body, Some("C:/plans/small.md")).unwrap();
        mark(&mut conn, folder, Some(id), Which::Ordinal(2), "done", Some("went well")).unwrap();
        mark(&mut conn, folder, Some(id), Which::Ordinal(4), "carried", Some("later")).unwrap();
        mark(&mut conn, folder, Some(id), Which::Ordinal(5), "flagged", Some("needs the key --> soon")).unwrap();
        conn.exec_drop("UPDATE project_plan_items SET done_at = '2026-11-20 09:15:00' WHERE plan_id = ? AND ordinal = 2", (id,)).unwrap();
        conn.exec_drop("UPDATE project_plans SET approved_at = '2026-11-19 22:01:05' WHERE id = ?", (id,)).unwrap();
        let (old, ..) = copy_plan(&mut conn, "D:/Work/Old", "# Old plan\n- [x] done long ago\n", None).unwrap();
        conn.exec_drop("UPDATE project_plans SET status = 'archived' WHERE id = ?", (old,)).unwrap();

        type PlanRow = (String, String, Option<String>, String, String, String, String, Option<String>);
        type ItemRow = (String, u32, String, String, String, Option<String>, Option<String>);
        let snapshot = |conn: &mut Conn| -> (Vec<PlanRow>, Vec<ItemRow>) {
            let plans = conn
                .query("SELECT folder, title, phase, status, DATE_FORMAT(approved_at, '%Y-%m-%d %H:%i:%s'), body, plan_key, source_file FROM project_plans ORDER BY approved_at, title")
                .unwrap();
            let items = conn
                .query(
                    "SELECT p.title, i.ordinal, i.kind, i.text, i.state, i.note, DATE_FORMAT(i.done_at, '%Y-%m-%d %H:%i:%s') \
                     FROM project_plan_items i JOIN project_plans p ON p.id = i.plan_id ORDER BY p.title, i.ordinal",
                )
                .unwrap();
            (plans, items)
        };
        let before = snapshot(&mut conn);
        assert_eq!(before.0.len(), 2);

        crate::memdb::write_env(&root, &access).unwrap();
        let line = move_out(&mut conn, &root).unwrap();
        assert!(line.starts_with("MOVED OUT ") && line.contains(", 2 plan(s) -> "), "{line}");
        let file = std::fs::read_to_string(root.join(format!("plans/{id}-small-plan.md"))).unwrap();
        assert!(file.starts_with("<!-- castle-plan {") && file.contains("\n# Small plan\n## Phase 1: Start\n- [x] Task 1.1 One\n"), "{file}");
        assert!(file.contains("- [ ] Task 1.2 Two\n") && file.contains("```\n- [ ] example\n```\n"));
        assert!(root.join(format!("plans/{old}-old-plan.md")).is_file());
        let left: Vec<String> = conn.query("SHOW TABLES").unwrap();
        assert!(left.is_empty());

        crate::memdb::migrate(&mut conn).unwrap();
        let counts = move_in(&mut conn, &root, || Ok(())).unwrap();
        assert_eq!(counts.plans, 2);
        assert!(!root.join("plans").exists(), "the plan files are in the database now");
        assert_eq!(snapshot(&mut conn), before);

        let _ = std::fs::remove_dir_all(&root);
        let mut root_conn = mysql::Conn::new(mysql::Opts::from(
            mysql::OptsBuilder::new().ip_or_hostname(Some("127.0.0.1")).tcp_port(port).user(Some(admin)).pass(Some(admin_pw)).prefer_socket(false),
        ))
        .unwrap();
        root_conn.query_drop(format!("DROP DATABASE `{}`", access.name)).unwrap();
        for host in ["localhost", "127.0.0.1"] {
            root_conn.query_drop(format!("DROP USER '{}'@'{host}'", access.user)).unwrap();
        }
    }

    /// Against a real server, on demand (CASTLE_TEST_DB="<port>:<admin>:<password>"): the whole
    /// move, then the export gives the files back and a second move changes nothing.
    #[test]
    #[ignore]
    fn live_move_in_then_export_gives_the_files_back() {
        let spec = std::env::var("CASTLE_TEST_DB").unwrap_or_else(|_| {
            // platform: windows-only - an on-demand live test run on Windows, where Castle's settings live under APPDATA
            let folder = std::env::var("APPDATA").unwrap() + "/com.memorycore.castle/settings.json";
            let port = serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(folder).unwrap()).unwrap()["dbPort"].as_u64().unwrap();
            format!("{port}:root:{}", crate::key::db_root().unwrap_or_default())
        });
        let mut parts = spec.splitn(3, ':');
        let port: u16 = parts.next().unwrap().parse().unwrap();
        let (admin, admin_pw) = (parts.next().unwrap().to_string(), parts.next().unwrap_or("").to_string());
        let access = crate::memdb::provision(port, &admin, &admin_pw, &format!("Import Test {}", std::process::id())).unwrap();
        let mut conn = crate::memdb::open(&access).unwrap();
        let root = rich("live");
        let before = collect(&root);

        // a failing step before the delete leaves every file in place
        assert!(move_in(&mut conn, &root, || Err("the backup failed".into())).is_err());
        assert!(root.join("daily-diary/current/2026-11-08.md").is_file());

        let mut backed_up = false;
        let counts = move_in(&mut conn, &root, || { backed_up = true; Ok(()) }).unwrap();
        assert!(backed_up);
        assert_eq!(counts, Counts { skills: 1 + crate::castle_skills::BUILT_IN.len(), ..before.counts() });
        // the memory boots from the database now, in order, session memory last and exact
        let boot = crate::mirror::boot(&mut conn).unwrap();
        let at = |needle: &str| boot.find(needle).unwrap_or_else(|| panic!("missing {needle}"));
        assert!(at("===== master-memory.md =====") < at("===== main/identity-core.md =====") && at("===== main/identity-core.md =====") < at("===== main/relationship-memory.md ====="));
        assert!(at("===== main/relationship-memory.md =====") < at("===== main/current-session.md (session memory) ====="));
        // the same memory as Castle hands it over at wake
        let prompt = crate::mirror::boot_prompt(&mut conn, &root).unwrap().unwrap();
        // a picture made at any time lands on STUDIO's own shelf in this memory folder
        let shelf = root.join(crate::studio::PICTURE_SHELF);
        assert!(prompt.contains(&shelf.display().to_string()), "the wake names STUDIO's picture shelf");
        assert!(crate::studio::MADE_HERE.iter().any(|dir| crate::studio::PICTURE_SHELF.starts_with(&format!("{dir}/"))), "a shelf STUDIO's gallery reads");
        assert!(prompt.starts_with("# Your memory
") && prompt.contains("do not run `castle-memory boot`"));
        let pat = |needle: &str| prompt.find(needle).unwrap_or_else(|| panic!("missing {needle}"));
        assert!(pat("===== master-memory.md =====") < pat("===== main/identity-core.md =====") && pat("===== main/relationship-memory.md =====") < pat("(session memory) ====="));
        assert!(prompt.contains("likes tea") && prompt.contains("- the garden"));
        assert_eq!(crate::mirror::session_text(&mut conn).unwrap(), "# Session\r\n\r\n## Now\r\n- planning\r\n\r\n## Open threads\n- the garden\n");
        assert!(!root.join("master-memory.md").exists() && !root.join("main").exists());
        // Castle still reads the master memory, from the database
        assert_eq!(crate::mirror::read_memory_text(&root, "master-memory.md"), None); // this scratch folder has no .env
        // one section changed keeps the old one; a saved memory file keeps its older text
        assert_eq!(crate::mirror::set_section(&mut conn, "Now", "- building").unwrap(), "updated");
        assert_eq!(crate::mirror::set_section(&mut conn, "Now", "- building").unwrap(), "unchanged");
        assert_eq!(crate::mirror::set_section(&mut conn, "Tomorrow", "- rest").unwrap(), "added");
        assert!(crate::mirror::session_text(&mut conn).unwrap().ends_with("## Open threads\n- the garden\n## Tomorrow\n- rest\n\n"));
        assert!(crate::mirror::clear_section(&mut conn, "Tomorrow").unwrap() && !crate::mirror::clear_section(&mut conn, "Tomorrow").unwrap());
        assert!(crate::mirror::save_memory(&mut conn, "main/relationship-memory.md", "# Rin\nlikes coffee now\n").unwrap());
        let titles: Vec<(String, Option<String>)> = conn.query("SELECT path, title FROM memory_files ORDER BY path").unwrap();
        assert!(titles.iter().all(|(_, t)| t.as_deref().is_some_and(|t| !t.is_empty() && !t.ends_with(".md"))), "{titles:?}");
        assert_eq!(titles.iter().find(|(p, _)| p == "main/relationship-memory.md").unwrap().1.as_deref(), Some("Rin"));
        conn.query_drop("UPDATE memory_files SET title = NULL WHERE path = 'master-memory.md'").unwrap();
        assert_eq!(crate::mirror::backfill_titles(&mut conn).unwrap(), 1);
        let history: Option<String> = conn.query_first("SELECT body FROM memory_file_history WHERE path = 'main/relationship-memory.md'").unwrap();
        assert_eq!(history.as_deref(), Some("# Rin\nlikes tea\n"));

        // the skills: in the database, still on disk; a deleted file comes back, a hand edit is taken in
        let skill = root.join("plugins/rin-skills/skills/save-diary");
        // (served from the database since the move-in: only the stub's SKILL.md is on disk, Part E)
        assert_eq!(crate::mirror::sync_skills(&mut conn, &root).unwrap(), crate::mirror::SkillSync { to_database: 0, to_disk: 0, same: 1 + crate::castle_skills::BUILT_IN.len(), skills: 1 + crate::castle_skills::BUILT_IN.len() });
        assert!(!skill.join("reference/flows.md").exists(), "the reference lives in the database only");
        let kept: Option<String> = conn.query_first("SELECT body FROM skill_files WHERE plugin = 'rin-skills' AND name = 'save-diary' AND path = 'reference/flows.md'").unwrap();
        assert_eq!(kept.as_deref(), Some("flows\n"));
        std::thread::sleep(std::time::Duration::from_millis(1100));
        std::fs::write(skill.join("SKILL.md"), "---\nname: save-diary\ndescription: Edited by hand\n---\n# Save diary v2\n").unwrap();
        assert_eq!(crate::mirror::sync_skills(&mut conn, &root).unwrap().to_database, 1);
        let described: Option<String> = conn.query_first("SELECT description FROM skills WHERE plugin = 'rin-skills' AND name = 'save-diary'").unwrap();
        assert_eq!(described.as_deref(), Some("Edited by hand"));
        let older: Option<u64> = conn.query_first("SELECT COUNT(*) FROM skill_file_history").unwrap();
        assert_eq!(older, Some(1));

        // one skill switched to a stub: the disk keeps the front matter and the command, the
        // database keeps the instructions, and nothing else about the skill changes
        // (a stub since the move-in: the hand edit was taken in as its instructions and the stub written back)
        let master: String = conn.query_first("SELECT body FROM skill_files WHERE plugin = 'rin-skills' AND name = 'save-diary' AND path = 'SKILL.md'").unwrap().unwrap();
        assert!(master.contains("# Save diary v2") && crate::mirror::is_stub(&std::fs::read_to_string(skill.join("SKILL.md")).unwrap()));
        let door = |conn: &mut Conn, line: &[&str]| crate::door::run(conn, &crate::door::parse(&line.iter().map(|s| s.to_string()).collect::<Vec<_>>()).unwrap(), &root);
        assert!(door(&mut conn, &["skill", "stub", "--plugin", "rin-skills", "--name", "save-diary"]).unwrap().starts_with("SKILL is a stub now"));
        let on_disk = std::fs::read_to_string(skill.join("SKILL.md")).unwrap();
        assert!(crate::mirror::is_stub(&on_disk) && on_disk.starts_with("---\nname: save-diary\ndescription: Edited by hand\n---\n"));
        assert!(on_disk.contains("castle-memory skill show --plugin \"rin-skills\" --name \"save-diary\"") && !on_disk.contains("# Save diary v2"));
        let shown = door(&mut conn, &["skill", "show", "--plugin", "rin-skills", "--name", "save-diary"]).unwrap();
        assert!(shown.starts_with(master.trim_end()) && shown.ends_with("FILES reference/flows.md - read one: `castle-memory skill show --plugin \"rin-skills\" --name \"save-diary\" --path <file>`"), "{shown}");
        // a stubbed skill's reference lives in the database only (Part E)
        assert!(!skill.join("reference/flows.md").exists());
        assert_eq!(door(&mut conn, &["skill", "show", "--plugin", "rin-skills", "--name", "save-diary", "--file", "reference/flows.md"]).unwrap(), "flows\n");
        assert!(door(&mut conn, &["skill", "list"]).unwrap().contains("rin-skills/save-diary [stub] · Edited by hand"));
        // a sync leaves the stub alone and the instructions untouched (the reference is in rows now)
        assert_eq!(crate::mirror::sync_skills(&mut conn, &root).unwrap(), crate::mirror::SkillSync { to_database: 0, to_disk: 0, same: 1 + crate::castle_skills::BUILT_IN.len(), skills: 1 + crate::castle_skills::BUILT_IN.len() });
        let kept: Option<String> = conn.query_first("SELECT body FROM skill_files WHERE plugin = 'rin-skills' AND name = 'save-diary' AND path = 'SKILL.md'").unwrap();
        assert_eq!(kept.as_deref(), Some(master.as_str()));
        // a stub someone edited or deleted is written back
        std::fs::write(skill.join("SKILL.md"), format!("{on_disk}\nextra by hand\n")).unwrap();
        assert_eq!(crate::mirror::sync_skills(&mut conn, &root).unwrap().to_disk, 1);
        assert_eq!(std::fs::read_to_string(skill.join("SKILL.md")).unwrap(), on_disk);
        // a whole new SKILL.md dropped in (an update) becomes the instructions, then the stub returns
        std::fs::write(skill.join("SKILL.md"), "---\nname: save-diary\ndescription: Version three\n---\n# Save diary v3\n").unwrap();
        let taken = crate::mirror::sync_skills(&mut conn, &root).unwrap();
        assert_eq!((taken.to_database, taken.to_disk), (1, 1));
        let now_disk = std::fs::read_to_string(skill.join("SKILL.md")).unwrap();
        assert!(crate::mirror::is_stub(&now_disk) && now_disk.contains("description: Version three"));
        assert!(door(&mut conn, &["skill", "show", "--plugin", "rin-skills", "--name", "save-diary"]).unwrap().starts_with("---\nname: save-diary\ndescription: Version three\n---\n# Save diary v3\nFILES reference/flows.md"));
        // and back to a whole file
        assert!(door(&mut conn, &["skill", "full", "--plugin", "rin-skills", "--name", "save-diary"]).unwrap().starts_with("SKILL is a whole file again"));
        assert_eq!(std::fs::read_to_string(skill.join("SKILL.md")).unwrap(), "---\nname: save-diary\ndescription: Version three\n---\n# Save diary v3\n");
        assert_eq!(crate::mirror::sync_skills(&mut conn, &root).unwrap().same, 2 + crate::castle_skills::BUILT_IN.len());
        assert!(door(&mut conn, &["skill", "stub", "--plugin", "rin-skills", "--name", "nope"]).is_err());

        assert!(crate::mirror::remove_skill(&mut conn, &root, "rin-skills", "save-diary").unwrap());
        assert!(!skill.exists());
        assert!(!root.join("daily-diary/current/2026-11-08.md").exists() && !root.join("projects").exists());
        assert!(root.join("backup/memory.sql").is_file());
        assert!(root.join("daily-diary/current/2026-11-09.md").is_file());

        let count = |conn: &mut Conn, table: &str| -> u64 { conn.query_first(format!("SELECT COUNT(*) FROM {table}")).unwrap().unwrap() };
        assert_eq!((count(&mut conn, "imported_files"), count(&mut conn, "diary_entries"), count(&mut conn, "reminders"), count(&mut conn, "projects"), count(&mut conn, "link_notes")), (17, 6, 3, 3, 0)); // 16 files and the look's card (appearance_db keeps it too)
        // a memory moved in before Castle knew the placeholder: the row goes, the kept file stays
        conn.exec_drop("INSERT INTO diary_entries (session_no, title, body, source_file) VALUES (9, 'x', ?, 'daily-diary/Daily-Diary-002.md')", (before.body_of("daily-diary/Daily-Diary-002.md").unwrap(),)).unwrap();
        assert_eq!(drop_placeholder_entries(&mut conn).unwrap(), 1);
        assert_eq!(drop_placeholder_entries(&mut conn).unwrap(), 0);
        assert_eq!((count(&mut conn, "imported_files"), count(&mut conn, "diary_entries")), (17, 6));
        let body: Option<String> = conn.query_first("SELECT body FROM diary_entries WHERE source_file LIKE '%/diary-1.md'").unwrap();
        assert_eq!(body.as_deref(), Some("# Diary\r\n\r\n## Morning - The clinic moved\r\nRows now.\r\n"));

        // nothing left to move: a second run is empty and adds no rows
        assert_eq!(move_in(&mut conn, &root, || Ok(())).unwrap().files, 0);
        assert_eq!(count(&mut conn, "reminders"), 3);

        // the originals come back exactly
        let out = root.join("out");
        let line = crate::door::run(&mut conn, &crate::door::parse(&["export".into(), "--to".into(), out.display().to_string()]).unwrap(), &root).unwrap();
        assert!(line.starts_with("EXPORT "), "{line}");
        // (the reminders and the project list are written from the rows as they are now)
        // (and the two memory texts this test changed after the move come back as they are now)
        assert_eq!(std::fs::read_to_string(out.join("main/relationship-memory.md")).unwrap(), "# Rin\nlikes coffee now\n");
        assert!(std::fs::read_to_string(out.join("main/current-session.md")).unwrap().contains("## Now\n- building\n"));
        let changed = ["main/reminders.md", "projects/project-list.md", "main/relationship-memory.md", "main/current-session.md"];
        for original in before.originals.iter().filter(|o| !changed.contains(&o.path.as_str())) {
            assert_eq!(std::fs::read_to_string(out.join(&original.path)).unwrap(), original.body, "{}", original.path);
        }

        assert_eq!(memory::reminders(&out).len(), 2);
        assert_eq!(memory::projects(&out).iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), vec!["Portfolio site", "Study notes"]);
        assert!(std::fs::read_to_string(out.join("projects/project-list.md")).unwrap().contains("[Old blog](./archived/old-blog.md)"));

        // her emotion engine travels with the memory: out as emotion/traits.md, and back in with its numbers
        let draft = crate::traits::TraitDraft { name: Some("Gentle Curiosity".into()), line: Some("asks one more question".into()), why: Some("the stars".into()), ..Default::default() };
        crate::traits::add(&mut conn, &draft, "written", "active").unwrap();
        let shy = crate::traits::TraitDraft { name: Some("Shy".into()), line: Some("flustered, then glad".into()), audience: Some("owner".into()), ..Default::default() };
        crate::traits::add(&mut conn, &shy, "companion", "proposed").unwrap();
        let traits_before = crate::traits::list(&mut conn, None).unwrap();
        // the member's decrees travel too: out as decrees/decrees.md, back in with their numbers
        crate::decrees::add(&mut conn, &crate::decrees::DecreeDraft { words: Some("Ask before deleting.".into()), reason: Some("a lost folder".into()), said_on: Some("2026-08-16".into()) }).unwrap();
        crate::decrees::add(&mut conn, &crate::decrees::DecreeDraft { words: Some("Answer in English.".into()), ..Default::default() }).unwrap();
        crate::decrees::lift(&mut conn, 2).unwrap();
        let decrees_before = crate::decrees::list(&mut conn, None).unwrap();

        // the way back: the memory is files again, the database is empty, and it can move in again
        crate::memdb::write_env(&root, &access).unwrap();
        crate::mirror::sync_skills(&mut conn, &root).unwrap();
        assert!(crate::setup::has_database(&root));
        let line = move_out(&mut conn, &root).unwrap();
        assert!(line.starts_with("MOVED OUT "), "{line}");
        assert!(!crate::setup::has_database(&root) && !crate::setup::lives_in_database(&root));
        assert!(!root.join(crate::backup::DUMP_FILE).exists(), "the backup's dump goes; the whole copy stays");
        assert_eq!(std::fs::read_to_string(root.join("master-memory.md")).unwrap(), before.body_of("master-memory.md").unwrap());
        assert_eq!(std::fs::read_to_string(root.join("daily-diary/current/2026-11-10/diary-1.md")).unwrap(), "# Diary\r\n\r\n## Morning - The clinic moved\r\nRows now.\r\n");
        assert_eq!(std::fs::read_to_string(root.join("main/relationship-memory.md")).unwrap(), "# Rin\nlikes coffee now\n");
        assert!(crate::setup::inspect(&root).is_memorycore && crate::setup::inspect(&root).entry_file.is_some());
        assert!(std::fs::read_to_string(root.join(crate::traits::MARKDOWN_FILE)).unwrap().contains("## Trait 1 - Gentle Curiosity"));
        assert!(std::fs::read_to_string(root.join(crate::decrees::MARKDOWN_FILE)).unwrap().contains("## Decree 1\n- Status: active\n- Said on: 2026-08-16\n"));
        let left: Vec<String> = conn.query("SHOW TABLES").unwrap();
        assert!(left.is_empty());
        assert!(crate::store::source(&root).is_none());
        // again from the start
        crate::memdb::migrate(&mut conn).unwrap();
        let again = move_in(&mut conn, &root, || Ok(())).unwrap();
        assert_eq!(again.diary, 6);
        assert!(!root.join("master-memory.md").exists());
        let traits_again = crate::traits::list(&mut conn, None).unwrap();
        let strip = |v: Vec<crate::traits::Trait>| v.into_iter().map(|t| crate::traits::Trait { updated_at: String::new(), ..t }).collect::<Vec<_>>();
        assert_eq!(strip(traits_again), strip(traits_before));
        assert!(!root.join(crate::traits::MARKDOWN_FILE).exists(), "the traits file is in the database now");
        let unstamp = |v: Vec<crate::decrees::Decree>| v.into_iter().map(|d| crate::decrees::Decree { updated_at: String::new(), ..d }).collect::<Vec<_>>();
        assert_eq!(unstamp(crate::decrees::list(&mut conn, None).unwrap()), unstamp(decrees_before));
        assert!(!root.join(crate::decrees::MARKDOWN_FILE).exists(), "the decrees file is in the database now");

        std::fs::remove_dir_all(&root).unwrap();
        let mut root_conn = mysql::Conn::new(mysql::Opts::from(
            mysql::OptsBuilder::new().ip_or_hostname(Some("127.0.0.1")).tcp_port(port).user(Some(admin)).pass(Some(admin_pw)).prefer_socket(false),
        ))
        .unwrap();
        root_conn.query_drop(format!("DROP DATABASE `{}`", access.name)).unwrap();
        for host in ["localhost", "127.0.0.1"] {
            root_conn.query_drop(format!("DROP USER '{}'@'{host}'", access.user)).unwrap();
        }
    }
}
