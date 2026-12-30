//! The one door: how the companion reads and writes the memory database from its own terminal.
//!
//! ```text
//!  castle-memory diary add --date 2026-11-10 --title "The garden" --file entry.md
//!  castle-memory diary list [--month 2026-11] [--limit 20]      diary show --date 2026-11-10
//!  castle-memory diary rewrite --date 2026-11-10 --session 1 [--title "..."] --file entry.md
//!  castle-memory recall "<the memory as said>" ["<another wording>" ...] [--from D] [--to D] [--limit 10] [--json]
//!  castle-memory recall index                 the meaning index made level with the diary (meaning on)
//!  castle-memory decision add|list|show · postmortem add|list|show · topic add|list|show   the companion's three books
//!  castle-memory reminder add --title "Call Rin" [--due 2026-11-12] [--detail "..."]
//!  castle-memory reminder list | reminder done --id 3
//!  castle-memory project add|update --name "Portfolio site" [--status ..] [--summary ..] [--file notes.md]
//!  castle-memory project list [--deleted] | project show --name "Portfolio site"
//!  castle-memory project pause --name ".." [--note ".."] | resume | archive | restore --name ".."
//!  castle-memory project delete --name ".." --confirmed      30 days on Recently deleted, then gone
//!  castle-memory project add --name "Update chip" --parent "Castle"   a sub-project (--parent "" frees it)
//!  castle-memory project pause|archive|delete|resume|restore .. --with-subprojects   moves its sub-projects too
//!  castle-memory project split                 names like "Castle · X" the member can turn into sub-projects
//!  castle-memory task add --project ".." --title ".." [--due 2026-11-20 [--remind]] | task list --project ".."
//!  castle-memory task done --id 4 | task undo --id 4 | task remove --id 4
//!  castle-memory link send --from main --to story --about "..." [--word "..."] [--no-wake]
//!  castle-memory link inbox --to main | link read --to main --note <file name> | link here --name main
//!  castle-memory boot                         the memory to read at the start of a session
//!  castle-memory memory list | memory show --path master-memory.md | memory save --path .. --file ..
//!  castle-memory memory weigh                  each memory file and session section, weighed in tokens
//!  castle-memory dream propose --file changes.json | dream list   proposals only (replace, drop, merge, add): the member answers each
//!  castle-memory story list | show --world <w> [--part N] | beat add | part save | setting save | summary save
//!  castle-memory media add --kind <k> --path <rel> --file <prompt> | media list     castle-memory song show|save --album <a> --slug <s>
//!  castle-memory session show [--section "Open threads"] | session set --section ".." --file .. | session clear --section ".."
//!  castle-memory skill list | skill show --plugin p --name n [--for flow | --section key | --all | --path <file>] | skill sync
//!  castle-memory skill flows --plugin p --name n [--set <file.json>]   the flows a firing loads by name
//!  castle-memory skill save --plugin p --name n --dir <folder> | skill remove --plugin p --name n
//!  castle-memory skill propose --name n --file <SKILL.md> --why ".."   Forge: waits for the member's Approve
//!  castle-memory skill proposals                     what waits and what was decided
//!  castle-memory skill stub --plugin p --name n      a small SKILL.md on disk, the instructions loaded from here
//!  castle-memory skill full --plugin p --name n      back to the whole SKILL.md on disk
//!  castle-memory agent list | agent show --name n | agent save --name n --file <n.md> --confirmed | agent remove --name n
//!  castle-memory agent import --dir <folder> --confirmed   every <name>.md of a folder into the database
//!  castle-memory agent on --confirmed | agent off | agent write --confirmed   ~/.claude/agents written from the database
//!  castle-memory plan copy [--plan <file.md>] [--folder <dir>]   an approved plan into the project's rows
//!  castle-memory plan status | plan next | plan show [--id N]    the project folder's open plans
//!  castle-memory plan mark [--next | --item N] [--state done|carried|flagged] [--note ".."] [--id N]
//!  castle-memory decree list [--status active|lifted] | decree show --number 2   her person's decrees (read only)
//!  castle-memory trait list [--status active] | trait show --number 3   her emotion engine
//!  castle-memory trait propose --name ".." --line ".." [--audience everyone|owner|never] [--why ".."] [--file ..]
//!  castle-memory trait set --number 3 [--name ..] [--line ..] [--audience ..] [--file ..] | trait retire --number 3
//!  castle-memory heart show | heart feel --feeling worried --strength little|clearly|deeply --cause ".." | heart ease --id 4 --why ".."
//!  castle-memory finance propose --shop ".." --total 12.50 --currency MYR --date 2026-11-24 --category food --picture <file> [--last4 1234] [--note ".."] [--source drop|whatsapp|telegram|chat]
//!  castle-memory finance list [--month 2026-11] [--state proposed|kept|dismissed] | finance show --id 4
//!  castle-memory scriptorium describe | read [--file q.json] | do --file change.json [--label ..] | shot [--page N]
//!                                            the document open in SCRIPTORIUM (through the room's inbox)
//!  castle-memory music look | music act <name> '<json values>' [--file values.json]
//!                                            MUSIC STUDIO's state and one action on its page (through the room's files)
//!  castle-memory sites list | sites search --site <name> --words ".."   a link to a search on the member's own sites
//!  castle-memory export --to <folder>        the memory back out as markdown
//!  castle-memory dump --to backup/memory.sql | restore --from backup/memory.sql --confirmed   (export and dump to a place outside the memory folder ask for --confirmed too)
//! ```
//!
//! `castle-memory` is Castle's own program started with `--memory` (the tools folder holds the
//! small launcher). It finds the database through the memory folder's .env, and the memory
//! folder by `--memory-folder <dir>`, else the CASTLE_MEMORY environment variable, else the
//! nearest folder upward from where it was started.
//!
//! The `plan` verbs work for a project folder: `--folder <dir>`, else the folder the door was
//! started in (so a door started in a project needs CASTLE_MEMORY or `--memory-folder`).
//! `plan copy` without `--plan` takes the newest `*.md` in `%USERPROFILE%\.claude\plans`.

use crate::memdb;
use crate::project_tree;
use crate::mirror;
use crate::door_plan::{next_line, plan_copy, plan_mark, plan_show, plan_status, project_folder};
use crate::door_decree::{decree_list, decree_other, decree_show};
use crate::door_trait::{trait_list, trait_propose, trait_retire, trait_set, trait_show};
use crate::door_look::{look_item_add, look_item_set, look_json, look_set, look_show};
use crate::door_library::{library_add, library_list, library_set, library_show};
use crate::door_heart::{heart_ease, heart_feel, heart_show};
use crate::door_mood::{mood_set, mood_show};
use mysql::prelude::Queryable;
use mysql::{Conn, Row, Value};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The argument that turns Castle's program into the door.
pub const FLAG: &str = "--memory";

/// The environment variable that names the memory folder, for a door started somewhere else
/// (a project folder).
pub const MEMORY_ENV: &str = "CASTLE_MEMORY";

/// The words after `castle-memory`: plain words in order, and `--name value` pairs
/// (`--no-wake` style flags carry "true").
#[derive(Debug, Default, PartialEq)]
pub struct Ask {
    pub words: Vec<String>,
    pub flags: BTreeMap<String, String>,
}

const BARE_FLAGS: [&str; 8] = ["no-wake", "all", "next", "confirmed", "deleted", "with-subprojects", "remind", "json"];

pub fn parse(args: &[String]) -> Result<Ask, String> {
    let mut ask = Ask::default();
    let mut i = 0;
    while i < args.len() {
        if let Some(name) = args[i].strip_prefix("--") {
            if BARE_FLAGS.contains(&name) {
                ask.flags.insert(name.to_string(), "true".into());
            } else {
                let value = args.get(i + 1).ok_or(format!("--{name} needs a value."))?;
                ask.flags.insert(name.to_string(), value.clone());
                i += 1;
            }
        } else {
            ask.words.push(args[i].clone());
        }
        i += 1;
    }
    Ok(ask)
}

impl Ask {
    fn need(&self, name: &str) -> Result<&str, String> {
        self.flags.get(name).map(String::as_str).filter(|v| !v.trim().is_empty()).ok_or(format!("--{name} is needed."))
    }
    pub(crate) fn get(&self, name: &str) -> Option<&str> {
        self.flags.get(name).map(String::as_str)
    }
    /// The long text of a verb: `--file <path>` (read as UTF-8) or `--body "..."`.
    pub(crate) fn text(&self) -> Result<Option<String>, String> {
        if let Some(file) = self.get("file") {
            let text = std::fs::read_to_string(file).map_err(|_| format!("The file {file} could not be read."))?;
            return Ok(Some(text.trim_start_matches('\u{feff}').to_string()));
        }
        Ok(self.get("body").map(str::to_string))
    }
}

/// "2026-11-10": four digits, dash, two, dash, two.
pub fn is_date(value: &str) -> bool {
    value.len() == 10 && value.chars().enumerate().all(|(i, c)| if i == 4 || i == 7 { c == '-' } else { c.is_ascii_digit() })
}

fn date(value: &str) -> Result<&str, String> {
    if is_date(value) { Ok(value) } else { Err(format!("{value} is not a date like 2026-11-10.")) }
}

fn sql(what: &'static str) -> impl Fn(mysql::Error) -> String {
    move |_| format!("{what} did not work.")
}

/// The memory folder: `--memory-folder`, else CASTLE_MEMORY, else the nearest folder upward
/// from here whose .env names a memory database.
pub fn find_memory(ask: &Ask, from: &Path) -> Result<PathBuf, String> {
    find_memory_with(ask, std::env::var_os(MEMORY_ENV), from)
}

fn find_memory_with(ask: &Ask, named: Option<OsString>, from: &Path) -> Result<PathBuf, String> {
    if let Some(folder) = ask.get("memory-folder") {
        return Ok(PathBuf::from(folder));
    }
    if let Some(folder) = named.filter(|f| !f.is_empty()) {
        return Ok(PathBuf::from(folder));
    }
    let mut at = Some(from);
    while let Some(folder) = at {
        if std::fs::read_to_string(folder.join(".env")).is_ok_and(|t| memdb::access_from_env(&t).is_some()) {
            return Ok(folder.to_path_buf());
        }
        at = folder.parent();
    }
    Err(format!("No memory database was found from this folder. Run this inside your MemoryCore folder, or name it with --memory-folder <dir> or {MEMORY_ENV}."))
}

/// Runs one ask against an open database; the text to print. `memory` is the memory folder
/// (the skills' mirror lives there).
pub fn run(conn: &mut Conn, ask: &Ask, memory: &Path) -> Result<String, String> {
    let words: Vec<&str> = ask.words.iter().map(String::as_str).collect();
    // the project tree's columns arrive with migration 017: a door newer than the running app
    // brings the database up to date first, as the library and look verbs do
    if matches!(words.first(), Some(&"project") | Some(&"task")) {
        memdb::migrate(conn)?;
    }
    if words.first()==Some(&"automation") { return crate::automations::companion::door(conn,ask,memory); }
    if words.first()==Some(&"calendar") { return crate::calendar::companion::door(conn,ask); }
    if words.first() == Some(&"worldsmith") {
        return crate::worldsmith::companion::door(conn, ask);
    }
    if words.first() == Some(&"finance") {
        return crate::finance::companion::door(conn, ask, memory);
    }
    match words.as_slice() {
        ["dream", "propose"] => {
            memdb::migrate(conn)?;
            let text = ask.text()?.ok_or("--file <changes.json> is needed: a list of {kind, target, reason, proof} with oldBody and newBody (replace), lines (drop, merge) or newLine (merge, add).")?;
            let proposals: Vec<crate::dream::Proposal> = serde_json::from_str(text.trim()).map_err(|_| "The changes file is not a list of {kind, target, reason, proof} with oldBody and newBody (replace), lines (drop, merge) or newLine (merge, add).".to_string())?;
            Ok(crate::dream::propose(conn, &proposals)?.join("\n"))
        }
        ["dream", "list"] => {
            memdb::migrate(conn)?;
            Ok(crate::dream::lines(&crate::dream::list(conn)?))
        }
        ["memory", "weigh"] => {
            let limit = crate::settings::from_disk().unwrap_or_default().wake_note_tokens;
            Ok(crate::memory_weight::weigh_lines(&crate::memory_weight::weights(conn, limit)?))
        }
        ["story", rest @ ..] => crate::memory_rows::story_door(conn, ask, rest),
        ["media", rest @ ..] => crate::memory_rows::media_door(conn, ask, memory, rest),
        ["song", rest @ ..] => crate::memory_rows::song_door(conn, ask, rest),
        ["recall", "index"] => recall_index(conn),
        ["decision", rest @ ..] => crate::books::decision_door(conn, ask, rest),
        ["postmortem", rest @ ..] => crate::books::postmortem_door(conn, ask, rest),
        ["topic", rest @ ..] => crate::books::topic_door(conn, ask, rest),
        ["recall", wordings @ ..] => recall(conn, ask, wordings),
        ["diary", "add"] => diary_add(conn, ask),
        ["diary", "rewrite"] => diary_rewrite(conn, ask),
        ["diary", "unseed"] => {
            conn.query_drop("DELETE FROM diary_entries WHERE source_file LIKE 'seed/%'").map_err(sql("Removing the seed entries"))?;
            Ok(format!("DIARY {} seed entries removed", conn.affected_rows()))
        }
        ["diary", "list"] => diary_list(conn, ask),
        ["diary", "show"] => diary_show(conn, ask),
        ["reminder", "add"] => reminder_add(conn, ask),
        ["reminder", "list"] => reminder_list(conn, ask),
        ["reminder", "done"] => reminder_done(conn, ask),
        ["project", "add"] | ["project", "update"] => project_save(conn, ask),
        ["project", "list"] => project_list(conn, ask),
        ["project", "show"] => project_show(conn, ask),
        ["project", "split"] => project_split(conn),
        ["task", "add"] => task_add(conn, ask),
        ["task", "list"] => task_list(conn, ask),
        ["task", "done"] => task_tick(conn, ask, true),
        ["task", "undo"] => task_tick(conn, ask, false),
        ["task", "remove"] => {
            let id = task_id(ask)?;
            Ok(format!("TASK #{id} removed: {}", project_tree::task_remove(conn, id)?))
        }
        ["project", "pause"] => project_move(conn, ask, Shelf::Paused),
        ["project", "resume"] | ["project", "restore"] => project_move(conn, ask, Shelf::Active),
        ["project", "archive"] => project_move(conn, ask, Shelf::Archived),
        ["project", "delete"] => {
            if ask.get("confirmed").is_none() {
                return Err("Deleting a project needs the member's yes. Ask them first, naming the project, then run it again with --confirmed.".into());
            }
            project_move(conn, ask, Shelf::Deleted)
        }
        ["link", "send"] => link_send(conn, ask, memory),
        ["link", "inbox"] => link_inbox(ask, memory),
        ["link", "read"] => link_read(conn, ask, memory),
        ["link", "here"] => link_here(ask, memory),
        ["boot"] => mirror::boot(conn),
        ["memory", "list"] => memory_list(conn),
        ["memory", "show"] => mirror::memory_file(conn, ask.need("path")?)?.ok_or_else(|| "No memory file with that path.".to_string()),
        ["memory", "save"] => memory_save(conn, ask),
        ["session", "show"] => session_show(conn, ask),
        ["session", "set"] => {
            let content = ask.text()?.ok_or("--file or --body is needed.")?;
            mirror::set_section(conn, ask.need("section")?, &content).map(|what| format!("SESSION section {what}: {}", ask.need("section").unwrap_or_default()))
        }
        ["session", "clear"] => Ok(if mirror::clear_section(conn, ask.need("section")?)? { "SESSION section cleared".into() } else { "SESSION no such section".into() }),
        ["skill", "list"] => skill_list(conn),
        ["skill", "show"] => skill_show(conn, ask),
        ["skill", "flows"] => skill_flows(conn, ask, memory),
        ["skill", "sync"] => skill_sync(conn, memory),
        ["skill", "propose"] => crate::forge::propose(conn, ask),
        ["skill", "proposals"] => crate::forge::listing(conn),
        ["skill", "save"] => skill_save(conn, ask, memory),
        ["skill", "stub"] | ["skill", "full"] => {
            let on = words[1] == "stub";
            mirror::set_stub(conn, memory, ask.need("plugin")?, ask.need("name")?, on)?;
            Ok(if on {
                "SKILL is a stub now: its SKILL.md on disk only says how to load it, and `skill show` prints the instructions. Start a new session to pick it up.".into()
            } else {
                "SKILL is a whole file again: its SKILL.md on disk holds the instructions.".into()
            })
        }
        ["skill", "remove"] => Ok(if mirror::remove_skill(conn, memory, ask.need("plugin")?, ask.need("name")?)? { "SKILL removed".into() } else { "SKILL not found".into() }),
        ["agent", verb] => agent(conn, verb, ask),
        ["plan", "copy"] => plan_copy(conn, ask),
        ["plan", "status"] => plan_status(conn, ask),
        ["plan", "next"] => next_line(conn, &project_folder(ask)?),
        ["plan", "mark"] => plan_mark(conn, ask),
        ["plan", "show"] => plan_show(conn, ask),
        ["decree", "list"] => decree_list(conn, ask),
        ["decree", "show"] => decree_show(conn, ask),
        ["decree", ..] => decree_other(),
        ["trait", "list"] => trait_list(conn, ask),
        ["trait", "show"] => trait_show(conn, ask),
        ["trait", "propose"] => trait_propose(conn, ask),
        ["trait", "set"] => trait_set(conn, ask),
        ["trait", "retire"] => trait_retire(conn, ask),
        ["mood", "show"] => mood_show(conn),
        ["mood", "set"] => mood_set(conn, ask),
        ["heart", "show"] => heart_show(conn, memory),
        ["heart", "feel"] => heart_feel(conn, ask, memory),
        ["heart", "ease"] => heart_ease(conn, ask, memory),
        ["look", "show"] => look_show(conn, memory),
        ["look", "json"] => look_json(conn, ask, memory),
        ["look", "set"] => look_set(conn, ask, memory),
        ["look", "item", "add"] => look_item_add(conn, ask, memory),
        ["look", "item", "set"] => look_item_set(conn, ask, memory),
        ["library", "list"] => library_list(conn, memory),
        ["library", "show"] => library_show(conn, ask, memory),
        ["library", "add"] => library_add(conn, ask, memory),
        ["library", "set"] => library_set(conn, ask, memory),
        ["export"] => export(conn, going_out(ask, memory)?),
        ["dump"] => dump(conn, going_out(ask, memory)?),
        ["restore"] => {
            agreed(ask, "Putting a backup in the memory's place")?;
            restore(conn, Path::new(ask.need("from")?))
        }
        _ => Err(format!("castle-memory does not know `{}`. Verbs: boot, memory, session, skill, agent, diary, reminder, project, link, plan, trait, decree, mood, heart, look, library, worldsmith, scriptorium, music, sites, export, dump, restore.", words.join(" "))),
    }
}

/// The member said yes: `--confirmed` is only for after they were asked. `what` begins the sentence that says so.
fn agreed(ask: &Ask, what: &str) -> Result<(), String> {
    if ask.get("confirmed").is_some() {
        return Ok(());
    }
    Err(format!("{what} needs the member's yes. Ask them first, saying what it will do, then run it again with --confirmed."))
}

/// Where the memory is written to (`--to`). Out of the memory folder it leaves the member's private place, so they are
/// asked first.
fn going_out<'a>(ask: &'a Ask, memory: &Path) -> Result<&'a Path, String> {
    let to = Path::new(ask.need("to")?);
    let at = std::path::absolute(to).map_err(|_| "That is not a place Castle can write to.".to_string())?;
    if !crate::files::would_live_in(memory, &at) {
        agreed(ask, "Writing the memory outside its own folder")?;
    }
    Ok(to)
}

// ---------- diary ----------

/// True when an entry reads like a report instead of a diary: three or more lines that open
/// with a bold label ("**Summary**: ..."), or more list lines than lines of sentences.
pub fn reads_like_a_report(text: &str) -> bool {
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let labels = lines.iter().filter(|l| l.starts_with("**") && (l.contains("**:") || l.contains(":**"))).count();
    let is_list = |l: &&&str| l.starts_with("- ") || l.starts_with("* ") || l.split_once(". ").is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
    let lists = lines.iter().filter(is_list).count();
    let sentences = lines.iter().filter(|l| !is_list(l) && !l.starts_with('#') && !l.starts_with("**")).count();
    labels >= 3 || (lists >= 3 && lists > sentences)
}

const REPORT_HINT: &str = "\nThis reads like a report. A diary is written in sentences, the way a person writes their own - rewrite it if you like: `castle-memory diary rewrite --date <date> --session <n> --title \"...\" --file <text file>`.";

/// A memory found from the member's own words: each word after `recall` in quotes is one wording
/// (the memory as said first, then other ways of saying it).
fn recall(conn: &mut Conn, ask: &Ask, wordings: &[&str]) -> Result<String, String> {
    let wordings: Vec<String> = wordings.iter().map(|w| w.trim().to_string()).filter(|w| !w.is_empty()).collect();
    if wordings.is_empty() {
        return Err("Say the memory in quotes: castle-memory recall \"the night we fixed the build\" [\"another wording\"].".into());
    }
    for name in ["from", "to"] {
        if let Some(day) = ask.get(name) {
            date(day)?;
        }
    }
    let limit: usize = ask.get("limit").and_then(|v| v.parse().ok()).unwrap_or(10).clamp(1, 50);
    memdb::migrate(conn)?;
    let (found, how) = crate::recall::recall_rows(conn, &wordings, ask.get("from"), ask.get("to"), limit);
    if ask.get("json").is_some() {
        return serde_json::to_string(&found).map_err(|_| "The pages could not be written as data.".to_string());
    }
    Ok(crate::recall::lines(&found, wordings.len(), how))
}

/// Brings the meaning index level with the whole diary (only the texts it has not seen are embedded).
fn recall_index(conn: &mut Conn) -> Result<String, String> {
    memdb::migrate(conn)?;
    let mut guard = crate::meaning::loaded().ok_or("Recall by meaning is off: switch it on in Settings > Database first. Recall still finds by words.")?;
    let model = guard.as_mut().ok_or("The model could not be loaded.")?;
    let r = crate::meaning::refresh(conn, model, &mut |_, _| {})?;
    Ok(format!("ECHO {} piece(s) · {} new, {} changed, {} gone · {} newly embedded", r.chunks, r.added, r.changed, r.gone, r.embedded))
}

/// The main companion this session runs on, as Castle names it to the session; None for anything else.
fn written_by(cli: Option<String>) -> Option<String> {
    // the session knows its program's command (`agy`); the page is signed with the name Castle keeps (`gemini`)
    cli.and_then(|c| crate::settings::Cli::ALL.into_iter().find(|known| known.command() == c)).map(|known| known.id().to_string())
}

fn diary_add(conn: &mut Conn, ask: &Ask) -> Result<String, String> {
    let day = date(ask.need("date")?)?;
    let title = ask.need("title")?;
    let body = ask.text()?.ok_or("--file or --body is needed.")?;
    let next: Option<u32> = conn
        .exec_first("SELECT COALESCE(MAX(session_no), 0) + 1 FROM diary_entries WHERE entry_date = ?", (day,))
        .map_err(sql("Reading the diary"))?;
    let session = next.unwrap_or(1);
    // staging only: a seed entry carries a mark so it can be taken out again
    let seed = ask.get("seed").map(|name| format!("seed/{}.md", file_slug(name)));
    let hint = if reads_like_a_report(&body) { REPORT_HINT } else { "" };
    conn.exec_drop("INSERT INTO diary_entries (entry_date, session_no, title, body, source_file, written_by) VALUES (?, ?, ?, ?, ?, ?)", (day, session, title, body, seed, written_by(std::env::var("CASTLE_CLI").ok())))
        .map_err(sql("Saving the diary entry"))?;
    Ok(format!("DIARY saved {day} session {session}: {title}{hint}"))
}

/// Puts better words in place of one entry; the older title and text are kept.
fn diary_rewrite(conn: &mut Conn, ask: &Ask) -> Result<String, String> {
    let day = date(ask.need("date")?)?;
    let session: u32 = ask.get("session").unwrap_or("1").parse().map_err(|_| "--session is a number, like 1.".to_string())?;
    let body = ask.text()?.ok_or("--file or --body is needed.")?;
    let row: Option<(u64, String, String)> = conn
        .exec_first("SELECT id, title, body FROM diary_entries WHERE entry_date = ? AND session_no = ?", (day, session))
        .map_err(sql("Reading the diary"))?;
    let (id, old_title, old_body) = row.ok_or(format!("No diary entry on {day} session {session}."))?;
    let title = ask.get("title").filter(|t| !t.trim().is_empty()).unwrap_or(&old_title).to_string();
    conn.exec_drop("INSERT INTO diary_entry_history (entry_id, title, body) VALUES (?, ?, ?)", (id, &old_title, old_body)).map_err(sql("Keeping the older words"))?;
    conn.exec_drop("UPDATE diary_entries SET title = ?, body = ? WHERE id = ?", (&title, &body, id)).map_err(sql("Saving the diary entry"))?;
    let hint = if reads_like_a_report(&body) { REPORT_HINT } else { "" };
    Ok(format!("DIARY rewritten {day} session {session}: {title} (the older words are kept){hint}"))
}

fn diary_list(conn: &mut Conn, ask: &Ask) -> Result<String, String> {
    let limit: u32 = ask.get("limit").and_then(|v| v.parse().ok()).unwrap_or(20);
    let month = ask.get("month").map(|m| format!("{m}%")).unwrap_or_else(|| "%".into());
    let rows: Vec<(Option<String>, u32, String)> = conn
        .exec(
            "SELECT DATE_FORMAT(entry_date, '%Y-%m-%d'), session_no, title FROM diary_entries \
             WHERE COALESCE(DATE_FORMAT(entry_date, '%Y-%m-%d'), '') LIKE ? ORDER BY entry_date DESC, session_no DESC LIMIT ?",
            (month, limit),
        )
        .map_err(sql("Reading the diary"))?;
    if rows.is_empty() {
        return Ok("DIARY empty".into());
    }
    Ok(rows.into_iter().map(|(d, n, t)| format!("{} #{n} {t}", d.unwrap_or_else(|| "earlier".into()))).collect::<Vec<_>>().join("\n"))
}

fn diary_show(conn: &mut Conn, ask: &Ask) -> Result<String, String> {
    let day = date(ask.need("date")?)?;
    let rows: Vec<(u32, String, String, Option<String>)> = conn
        .exec("SELECT session_no, title, body, source_file FROM diary_entries WHERE entry_date = ? ORDER BY session_no", (day,))
        .map_err(sql("Reading the diary"))?;
    let wanted: Option<u32> = ask.get("session").and_then(|v| v.parse().ok());
    // a page that was moved in is its own whole text; one written through the door gets its heading
    let parts: Vec<String> = rows
        .into_iter()
        .filter(|(n, _, _, _)| wanted.is_none_or(|w| w == *n))
        .map(|(n, t, b, source)| if source.is_some() { b.trim_end().to_string() } else { format!("## Session {n} - {t}\n{}", b.trim_end()) })
        .collect();
    if parts.is_empty() {
        return Ok(format!("DIARY nothing on {day}"));
    }
    Ok(format!("# Daily Diary - {day}\n\n{}", parts.join("\n\n")))
}

// ---------- reminders ----------

fn reminder_add(conn: &mut Conn, ask: &Ask) -> Result<String, String> {
    let title = ask.need("title")?;
    let due = ask.get("due").map(date).transpose()?;
    conn.exec_drop(
        "INSERT INTO reminders (title, due_date, detail, position) SELECT ?, ?, ?, COALESCE(MAX(position), 0) + 1 FROM reminders",
        (title, due, ask.get("detail").unwrap_or("")),
    )
    .map_err(sql("Saving the reminder"))?;
    Ok(format!("REMINDER saved #{}: {title}", conn.last_insert_id()))
}

fn reminder_list(conn: &mut Conn, ask: &Ask) -> Result<String, String> {
    let state = if ask.get("all").is_some() { "%" } else { "open" };
    let rows: Vec<(u64, String, Option<String>, String, String)> = conn
        .exec(
            "SELECT id, title, DATE_FORMAT(due_date, '%Y-%m-%d'), detail, state FROM reminders WHERE state LIKE ? ORDER BY state DESC, position, id",
            (state,),
        )
        .map_err(sql("Reading the reminders"))?;
    if rows.is_empty() {
        return Ok("REMINDERS none open".into());
    }
    Ok(rows
        .into_iter()
        .map(|(id, title, due, detail, state)| {
            let due = due.map(|d| format!(" (by {d})")).unwrap_or_default();
            let detail = if detail.is_empty() { String::new() } else { format!(": {detail}") };
            let done = if state == "done" { " [done]" } else { "" };
            format!("#{id} {title}{due}{detail}{done}")
        })
        .collect::<Vec<_>>()
        .join("\n"))
}

fn reminder_done(conn: &mut Conn, ask: &Ask) -> Result<String, String> {
    let id: u64 = ask.need("id")?.trim_start_matches('#').parse().map_err(|_| "--id is a number, like 3.".to_string())?;
    crate::store::reminder_set_done(conn, id, true)?;
    Ok(format!("REMINDER #{id} done"))
}

// ---------- projects ----------

/// How long a project's name and status may be (the columns' own sizes).
pub const PROJECT_NAME_MAX: usize = 255;
pub const PROJECT_STATUS_MAX: usize = 64;

/// Why a project's name or status is too long for its column, if it is.
pub fn project_too_long(name: &str, status: Option<&str>) -> Option<String> {
    let n = name.chars().count();
    if n > PROJECT_NAME_MAX {
        return Some(format!("The project name is {n} characters; the limit is {PROJECT_NAME_MAX}. Shorten it and save again."));
    }
    let s = status.map(|s| s.chars().count()).unwrap_or(0);
    (s > PROJECT_STATUS_MAX).then(|| format!("The status is {s} characters; the limit is {PROJECT_STATUS_MAX}. Shorten it (put the rest in --summary) and save again."))
}

fn project_save(conn: &mut Conn, ask: &Ask) -> Result<String, String> {
    let name = ask.need("name")?;
    if let Some(why) = project_too_long(name, ask.get("status")) {
        return Err(why);
    }
    let body = ask.text()?;
    // the parent is checked before anything is saved; "" frees a sub-project
    let parent = match ask.get("parent").map(str::trim) {
        None => None,
        Some("") => Some(None),
        Some(p) => Some(Some(project_tree::need(conn, p)?)),
    };
    // a sub-project is found by "Parent · Child" too, so it is updated, never doubled
    let id = match project_tree::find(conn, name)? {
        Some(id) => {
            conn.exec_drop(
                "UPDATE projects SET status = COALESCE(?, status), shelf = COALESCE(?, shelf), summary = COALESCE(?, summary), \
                 body = COALESCE(?, body), last_updated = DATE_FORMAT(NOW(), '%Y-%m-%d') WHERE id = ?",
                (ask.get("status"), ask.get("shelf"), ask.get("summary"), &body, id),
            )
            .map_err(sql("Saving the project"))?;
            id
        }
        None => {
            if let Some(Some(p)) = parent {
                if let Some(why) = project_tree::parent_refusal(conn, p, None)? {
                    return Err(why);
                }
            }
            conn.exec_drop(
                "INSERT INTO projects (name, status, shelf, summary, body, last_updated) VALUES (?, ?, COALESCE(?, 'active'), ?, ?, DATE_FORMAT(NOW(), '%Y-%m-%d'))",
                (name, ask.get("status"), ask.get("shelf"), ask.get("summary"), &body),
            )
            .map_err(sql("Saving the project"))?;
            conn.last_insert_id()
        }
    };
    match parent {
        Some(Some(p)) => {
            project_tree::set_parent(conn, id, Some(p))?;
            let under: Option<String> = conn.exec_first("SELECT name FROM projects WHERE id = ?", (p,)).map_err(sql("Reading the project"))?;
            Ok(format!("PROJECT saved: {name} (under {})", under.unwrap_or_default()))
        }
        Some(None) => {
            project_tree::set_parent(conn, id, None)?;
            Ok(format!("PROJECT saved: {name} (on its own)"))
        }
        None => Ok(format!("PROJECT saved: {name}")),
    }
}

fn project_list(conn: &mut Conn, ask: &Ask) -> Result<String, String> {
    purge_deleted(conn);
    // Recently deleted only with --deleted; the rest by shelf, active first, each sub-project
    // under its parent
    let deleted = ask.get("deleted").is_some();
    let rows: Vec<(u64, String, Option<String>, String, Option<String>, Option<String>, Option<i64>, Option<u64>)> = conn
        .query(
            "SELECT id, name, status, shelf, last_updated, shelf_note, \
             CASE WHEN shelf = 'deleted' THEN GREATEST(0, 30 - DATEDIFF(NOW(), shelved_at)) END, parent_id \
             FROM projects ORDER BY FIELD(shelf, 'active', 'paused', 'archived', 'deleted'), updated_at DESC, id DESC",
        )
        .map_err(sql("Reading the projects"))?;
    let nodes: Vec<project_tree::Node> =
        rows.iter().map(|r| project_tree::Node { id: r.0, name: r.1.clone(), shelf: r.3.clone(), parent: r.7, status: r.2.clone() }).collect();
    let progress = project_tree::rolled_progress(&nodes, &project_tree::own_progress(conn));
    let name_of = |id: u64| nodes.iter().find(|n| n.id == id).map(|n| n.name.clone()).unwrap_or_default();
    let mut lines: Vec<String> = Vec::new();
    for shelf in ["active", "paused", "archived", "deleted"] {
        if (shelf == "deleted") != deleted {
            continue;
        }
        let on: Vec<project_tree::Node> = nodes.iter().filter(|n| shelf_word(&n.shelf) == shelf).cloned().collect();
        for (node, kid) in project_tree::tree_order(&on) {
            let r = rows.iter().find(|r| r.0 == node.id).expect("listed");
            let indent = if kid { "  ↳ " } else { "" };
            let mut line = format!("[{shelf}] {indent}{} · {} · {}", r.1, r.2.clone().unwrap_or_else(|| "-".into()), r.4.clone().unwrap_or_else(|| "-".into()));
            // a sub-project resting on another shelf than its parent says whose it is
            if let (false, Some(p)) = (kid, r.7) {
                line.push_str(&format!(" · in {}", name_of(p)));
            }
            let kids = nodes.iter().filter(|n| n.parent == Some(node.id)).count();
            if kids > 0 {
                line.push_str(&format!(" · {kids} sub-project(s)"));
            }
            if let Some((done, all)) = progress.get(&node.id).filter(|p| p.1 > 0) {
                line.push_str(&format!(" · {done}/{all} tasks"));
            }
            if let Some(note) = r.5.clone().filter(|n| !n.is_empty()) {
                line.push_str(&format!(" · {note}"));
            }
            if let Some(left) = r.6 {
                line.push_str(&format!(" · removed for good in {left} day(s) unless restored"));
            }
            lines.push(line);
        }
    }
    if lines.is_empty() {
        return Ok(if deleted { "PROJECTS none recently deleted".into() } else { "PROJECTS none".into() });
    }
    Ok(lines.join("\n"))
}

/// A shelf word as Castle knows it (an unknown one stays with the active projects).
fn shelf_word(shelf: &str) -> &'static str {
    Shelf::named(shelf).unwrap_or(Shelf::Active).word()
}

fn project_show(conn: &mut Conn, ask: &Ask) -> Result<String, String> {
    let name = ask.need("name")?;
    let id = project_tree::need(conn, name)?;
    let row: Option<(String, Option<String>, Option<String>, Option<String>, Option<String>)> = conn
        .exec_first("SELECT c.name, c.status, c.summary, c.body, p.name FROM projects c LEFT JOIN projects p ON p.id = c.parent_id WHERE c.id = ?", (id,))
        .map_err(sql("Reading the project"))?;
    let (name, status, summary, body, parent) = row.ok_or(format!("No project called {name}."))?;
    let mut out = format!("# {name}\nStatus: {}\n", status.unwrap_or_else(|| "-".into()));
    if let Some(parent) = parent {
        out.push_str(&format!("Parent: {parent}\n"));
    }
    if let Some(summary) = summary.filter(|s| !s.is_empty()) {
        out.push_str(&format!("Summary: {summary}\n"));
    }
    let kids: Vec<(String, String, Option<String>)> =
        conn.exec("SELECT name, shelf, status FROM projects WHERE parent_id = ? ORDER BY updated_at DESC, id", (id,)).map_err(sql("Reading the sub-projects"))?;
    if !kids.is_empty() {
        out.push_str("Sub-projects:\n");
        for (kid, shelf, status) in kids {
            out.push_str(&format!("- [{shelf}] {kid} · {}\n", status.unwrap_or_else(|| "-".into())));
        }
    }
    let tasks = project_tree::tasks(conn, id)?;
    if !tasks.is_empty() {
        out.push_str(&format!("Tasks ({}/{} done):\n{}\n", tasks.iter().filter(|t| t.done).count(), tasks.len(), task_lines(&tasks)));
    }
    if let Some(body) = body.filter(|b| !b.trim().is_empty()) {
        out.push_str(&format!("\n{}\n", body.trim_end()));
    }
    Ok(out)
}

fn task_lines(tasks: &[project_tree::Task]) -> String {
    tasks
        .iter()
        .map(|t| format!("#{} [{}] {}{}", t.id, if t.done { "x" } else { " " }, t.title, t.due.as_ref().map(|d| format!(" (by {d})")).unwrap_or_default()))
        .collect::<Vec<_>>()
        .join("\n")
}

fn task_id(ask: &Ask) -> Result<u64, String> {
    ask.need("id")?.trim_start_matches('#').parse().map_err(|_| "--id is a number, like 4.".to_string())
}

fn task_add(conn: &mut Conn, ask: &Ask) -> Result<String, String> {
    let project = project_tree::need(conn, ask.need("project")?)?;
    let id = project_tree::task_add(conn, project, ask.need("title")?, ask.get("due"), ask.get("remind").is_some())?;
    Ok(format!("TASK #{id} added{}", if ask.get("remind").is_some() { " with a reminder" } else { "" }))
}

fn task_list(conn: &mut Conn, ask: &Ask) -> Result<String, String> {
    let project = project_tree::need(conn, ask.need("project")?)?;
    let tasks = project_tree::tasks(conn, project)?;
    Ok(if tasks.is_empty() { "TASKS none".into() } else { task_lines(&tasks) })
}

fn task_tick(conn: &mut Conn, ask: &Ask, done: bool) -> Result<String, String> {
    let id = task_id(ask)?;
    let title = project_tree::task_set_done(conn, id, done)?;
    Ok(format!("TASK #{id} {}: {title}", if done { "done" } else { "open again" }))
}

fn project_split(conn: &mut Conn) -> Result<String, String> {
    let found = project_tree::proposals(&project_tree::nodes(conn));
    if found.is_empty() {
        return Ok("PROJECTS no grouped names to split".into());
    }
    let mut out = String::from("These names look grouped. The member can turn them into sub-projects in the PROJECTS room (it is their choice, never renamed here):\n");
    for s in found {
        out.push_str(&format!("{}{}\n", s.parent, if s.parent_exists { "" } else { " (new parent)" }));
        for i in s.items {
            out.push_str(&format!("  ↳ {} -> {}\n", i.name, i.new_name));
        }
    }
    Ok(out.trim_end().to_string())
}

/// Where a project is: running, resting, put away, or on its way out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shelf {
    Active,
    Paused,
    Archived,
    Deleted,
}

impl Shelf {
    pub fn word(self) -> &'static str {
        match self {
            Shelf::Active => "active",
            Shelf::Paused => "paused",
            Shelf::Archived => "archived",
            Shelf::Deleted => "deleted",
        }
    }
    pub fn named(word: &str) -> Option<Shelf> {
        [Shelf::Active, Shelf::Paused, Shelf::Archived, Shelf::Deleted].into_iter().find(|s| s.word() == word)
    }
}

/// How long a deleted project waits on Recently deleted before it is removed for good.
pub const KEEP_DELETED_DAYS: u32 = 30;

/// Removes deleted projects older than KEEP_DELETED_DAYS; how many went.
pub fn purge_deleted(conn: &mut Conn) -> u64 {
    match conn.exec_drop("DELETE FROM projects WHERE shelf = 'deleted' AND shelved_at < NOW() - INTERVAL ? DAY", (KEEP_DELETED_DAYS,)) {
        Ok(()) => conn.affected_rows(),
        Err(_) => 0,
    }
}

/// What the move says back, by where the project went.
pub fn moved_line(name: &str, to: Shelf) -> String {
    match to {
        Shelf::Active => format!("PROJECT active: {name}"),
        Shelf::Paused => format!("PROJECT paused: {name}"),
        Shelf::Archived => format!("PROJECT archived: {name} (still readable on the Archived shelf)"),
        Shelf::Deleted => format!("PROJECT deleted: {name} (on Recently deleted for {KEEP_DELETED_DAYS} days; `project restore` brings it back)"),
    }
}

/// Moves one project, by its row id, to a shelf. A note is kept for a pause (or any move that gives
/// one); going back to active clears it.
pub fn move_project(conn: &mut Conn, id: u64, to: Shelf, note: Option<&str>) -> Result<String, String> {
    let name: Option<String> = conn.exec_first("SELECT name FROM projects WHERE id = ?", (id,)).map_err(sql("Reading the project"))?;
    let name = name.ok_or("That project is no longer there.")?;
    let note = if to == Shelf::Active { None } else { note.map(str::trim).filter(|n| !n.is_empty()).map(|n| n.chars().take(500).collect::<String>()) };
    conn.exec_drop("UPDATE projects SET shelf = ?, shelf_note = ?, shelved_at = NOW() WHERE id = ?", (to.word(), note, id))
        .map_err(sql("Moving the project"))?;
    Ok(moved_line(&name, to))
}

fn project_move(conn: &mut Conn, ask: &Ask, to: Shelf) -> Result<String, String> {
    let name = ask.need("name")?;
    let id = project_tree::need(conn, name)?;
    let mut line = project_tree::move_with_kids(conn, id, to, ask.get("note"), ask.get("with-subprojects").is_some())?;
    if line.ends_with("stayed where they were)") {
        line.push_str("; add --with-subprojects to move them too");
    }
    purge_deleted(conn);
    Ok(line)
}

// ---------- the Neural Link ----------
//
// The link's own files (link/notes/<to>/...) carry a note to its terminal - that is how a knock
// finds it, and how a terminal outside Castle reads it. The database keeps the record.

fn terminal(value: &str) -> Result<&str, String> {
    if crate::link::terminal_ok(value) { Ok(value) } else { Err(format!("{value} is not a terminal name (lowercase letters, digits and dashes).")) }
}

fn link_send(conn: &mut Conn, ask: &Ask, memory: &Path) -> Result<String, String> {
    let (from, to) = (terminal(ask.need("from")?)?, terminal(ask.need("to")?)?);
    let wake = ask.get("no-wake").is_none();
    let note = crate::link::Note {
        from: from.to_string(),
        to: to.to_string(),
        at: crate::link::utc_label(crate::link::now_secs()),
        wake,
        word: ask.get("word").map(str::to_string),
        about: ask.need("about")?.to_string(),
        reply_to: ask.get("reply-to").map(str::to_string),
        context: Vec::new(),
    };
    let file = crate::link::send(&crate::link::link_folder(memory), &note)?;
    let name = file.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    conn.exec_drop(
        "INSERT INTO link_notes (from_terminal, to_terminal, wake, word, about, reply_to, context) VALUES (?, ?, ?, ?, ?, ?, ?)",
        (from, to, wake, &note.word, &note.about, &note.reply_to, &name),
    )
    .map_err(sql("Recording the note"))?;
    Ok(format!("LINK note {name} {from} -> {to}{}", if wake { "" } else { " (no knock)" }))
}

fn link_inbox(ask: &Ask, memory: &Path) -> Result<String, String> {
    let to = terminal(ask.need("to")?)?;
    let notes = crate::link::waiting(&crate::link::link_folder(memory), to);
    if notes.is_empty() {
        return Ok("LINK no notes waiting".into());
    }
    Ok(notes
        .into_iter()
        .map(|(file, note)| {
            let mut out = format!("note: {file}\nfrom: {} at {}\nabout: {}", note.from, note.at, note.about);
            if let Some(word) = note.word {
                out.push_str(&format!("\nword: {word}"));
            }
            if let Some(reply) = note.reply_to {
                out.push_str(&format!("\nreply-to: {reply}"));
            }
            for line in note.context {
                out.push_str(&format!("\ncontext: {line}"));
            }
            out
        })
        .collect::<Vec<_>>()
        .join("\n\n"))
}

fn link_read(conn: &mut Conn, ask: &Ask, memory: &Path) -> Result<String, String> {
    let to = terminal(ask.need("to")?)?;
    let name = ask.need("note")?;
    let link = crate::link::link_folder(memory);
    if name.contains(['/', '\\']) || !link.join("notes").join(to).join(name).is_file() {
        return Err(format!("No waiting note called {name} for {to}."));
    }
    crate::link::mark_read(&link, to, name);
    // the record: the note's file name was kept in `context` when it was sent through the door
    conn.exec_drop("UPDATE link_notes SET read_at = NOW() WHERE to_terminal = ? AND context = ? AND read_at IS NULL", (to, name)).map_err(sql("Recording the note"))?;
    Ok(format!("LINK note {name} read"))
}

fn link_here(ask: &Ask, memory: &Path) -> Result<String, String> {
    let name = terminal(ask.need("name")?)?;
    let here = crate::link::link_folder(memory).join("here");
    std::fs::create_dir_all(&here).map_err(|_| "The link folder could not be written.".to_string())?;
    let row = crate::link::Row { terminal: name.to_string(), place: ask.get("detail").unwrap_or("").to_string(), ..Default::default() };
    std::fs::write(here.join(format!("{name}.json")), serde_json::to_string_pretty(&row).unwrap_or_default()).map_err(|_| "The link folder could not be written.".to_string())?;
    let mut names: Vec<String> = std::fs::read_dir(&here)
        .map(|e| e.flatten().filter_map(|e| e.path().file_stem().map(|s| s.to_string_lossy().to_string())).collect())
        .unwrap_or_default();
    names.sort();
    Ok(format!("LINK here: {}", names.join(", ")))
}

// ---------- memory files, session memory, skills ----------

fn memory_list(conn: &mut Conn) -> Result<String, String> {
    mirror::backfill_titles(conn)?;
    let rows: Vec<(String, Option<String>, Option<u32>, u64)> =
        conn.query("SELECT path, title, boot_order, CHAR_LENGTH(body) FROM memory_files ORDER BY COALESCE(boot_order, 999), path").map_err(sql("Reading the memory"))?;
    if rows.is_empty() {
        return Ok("MEMORY nothing in the database".into());
    }
    Ok(rows
        .into_iter()
        .map(|(path, title, boot, len)| format!("{} · {path} · {len} characters{}", title.unwrap_or_default(), if boot.is_some() { " · read at boot" } else { "" }))
        .collect::<Vec<_>>()
        .join("\n"))
}

fn memory_save(conn: &mut Conn, ask: &Ask) -> Result<String, String> {
    let path = ask.need("path")?;
    if !mirror::memory_path_ok(path) {
        return Err(format!("{path} is not a memory path (like main/identity-core.md)."));
    }
    if mirror::is_session_file(path) {
        return Err("The session memory is kept by section: use `session set --section \"<heading>\" --file <text file>`.".into());
    }
    let body = ask.text()?.ok_or("--file or --body is needed.")?;
    Ok(if mirror::save_memory(conn, path, &body)? { format!("MEMORY saved {path} (the older text is kept)") } else { format!("MEMORY {path} is already the same") })
}

fn session_show(conn: &mut Conn, ask: &Ask) -> Result<String, String> {
    match ask.get("section") {
        Some(section) => {
            let body: Option<String> = conn
                .exec_first("SELECT body FROM session_sections WHERE heading = ?", (section.trim().trim_start_matches('#').trim(),))
                .map_err(sql("Reading the session memory"))?;
            body.ok_or_else(|| "SESSION no such section".to_string())
        }
        None => {
            let text = mirror::session_text(conn)?;
            Ok(if text.is_empty() { "SESSION empty".into() } else { text })
        }
    }
}

fn skill_list(conn: &mut Conn) -> Result<String, String> {
    let rows: Vec<(String, String, Option<String>, bool)> = conn.query("SELECT plugin, name, description, stubbed FROM skills ORDER BY plugin, name").map_err(sql("Reading the skills"))?;
    if rows.is_empty() {
        return Ok("SKILLS none in the database".into());
    }
    Ok(rows
        .into_iter()
        .map(|(plugin, name, description, stubbed)| format!("{plugin}/{name}{} · {}", if stubbed { " [stub]" } else { "" }, description.unwrap_or_else(|| "-".into())))
        .collect::<Vec<_>>()
        .join("\n"))
}

fn skill_show(conn: &mut Conn, ask: &Ask) -> Result<String, String> {
    // `--file` is the same as `--path` here: one of the skill's other files (a reference, an info page)
    let path = ask.get("path").or_else(|| ask.get("file")).unwrap_or("SKILL.md");
    let body: Option<String> = conn
        .exec_first("SELECT body FROM skill_files WHERE plugin = ? AND name = ? AND path = ?", (ask.need("plugin")?, ask.need("name")?, path))
        .map_err(sql("Reading the skill"))?;
    let body = body.ok_or_else(|| "SKILL not found".to_string())?;
    if let (Some(flow), "SKILL.md") = (ask.get("for"), path) {
        let (plugin, name) = (ask.need("plugin")?, ask.need("name")?);
        let flows = mirror::flows_of(conn, plugin, name)?;
        let Some((_, keys, _)) = flows.iter().find(|(f, _, _)| f == flow) else {
            return Err(if flows.is_empty() {
                format!("SKILL {name} has no flows: load it without --for.")
            } else {
                format!("SKILL {name} has no flow `{flow}`. Flows: {}", flows.iter().map(|(f, _, _)| f.as_str()).collect::<Vec<_>>().join(", "))
            });
        };
        let files = other_files_line(conn, plugin, name)?;
        return Ok(format!("{}{files}", mirror::flow_view(name, &body, keys)?));
    }
    // the skill's own instructions print by section when they are long; its other files print whole
    if path == "SKILL.md" {
        let flows = mirror::flows_of(conn, ask.need("plugin")?, ask.need("name")?).unwrap_or_default();
        let view = mirror::skill_view(&body, ask.get("section"), ask.get("all").is_some())?;
        let view = format!("{view}{}", other_files_line(conn, ask.need("plugin")?, ask.need("name")?)?);
        if flows.is_empty() || ask.get("section").is_some() {
            return Ok(view);
        }
        Ok(format!("FLOWS {} - add `--for <flow>` to load only one moment's sections
{view}", flows.iter().map(|(f, _, _)| f.as_str()).collect::<Vec<_>>().join(", ")))
    } else {
        Ok(body)
    }
}

/// The skill's other text files, named after its instructions: served from the database, they are no
/// longer beside its SKILL.md on disk (Part E), so a `Read reference/...` step reads them through here.
fn other_files_line(conn: &mut Conn, plugin: &str, name: &str) -> Result<String, String> {
    let paths: Vec<String> = conn
        .exec("SELECT path FROM skill_files WHERE plugin = ? AND name = ? AND path <> 'SKILL.md' ORDER BY path", (plugin, name))
        .map_err(sql("Reading the skill"))?;
    Ok(if paths.is_empty() {
        String::new()
    } else {
        format!("\nFILES {} - read one: `castle-memory skill show --plugin \"{plugin}\" --name \"{name}\" --path <file>`", paths.join(", "))
    })
}

/// A skill's flows: listed, or replaced from a JSON file (`{"flow": {"sections": [keys], "note": ".."}}`).
fn skill_flows(conn: &mut Conn, ask: &Ask, memory: &Path) -> Result<String, String> {
    let (plugin, name) = (ask.need("plugin")?, ask.need("name")?);
    if let Some(file) = ask.get("set") {
        let json = std::fs::read_to_string(file).map_err(|_| "The flows file could not be read.".to_string())?;
        let n = mirror::set_flows(conn, memory, plugin, name, &json)?;
        return Ok(format!("SKILL {name} has {n} flow(s) now; its stub names them. Start a new session to pick it up."));
    }
    let flows = mirror::flows_of(conn, plugin, name)?;
    if flows.is_empty() {
        return Ok(format!("FLOWS none for {name}: `skill show` prints its opening and sections"));
    }
    Ok(flows
        .into_iter()
        .map(|(flow, keys, note)| format!("FLOW {flow} · {}{}", keys.join(", "), note.map(|n| format!(" · {n}")).unwrap_or_default()))
        .collect::<Vec<_>>()
        .join("\n"))
}

fn skill_sync(conn: &mut Conn, memory: &Path) -> Result<String, String> {
    let done = mirror::sync_skills(conn, memory)?;
    Ok(format!("SKILLS {} skill(s): {} file(s) taken into the database, {} written to disk, {} the same", done.skills, done.to_database, done.to_disk, done.same))
}

/// Takes a skill from a folder (where the companion prepared it) into the memory's plugins,
/// then syncs: the database keeps it and the mirror on disk is what the CLI reads.
fn skill_save(conn: &mut Conn, ask: &Ask, memory: &Path) -> Result<String, String> {
    let (plugin, name) = (ask.need("plugin")?, ask.need("name")?);
    if !mirror::folder_name_ok(plugin) || !mirror::folder_name_ok(name) {
        return Err("That is not a skill name.".into());
    }
    let from = PathBuf::from(ask.need("dir")?);
    if !from.join("SKILL.md").is_file() {
        return Err("That folder has no SKILL.md.".into());
    }
    let target = memory.join("plugins").join(plugin).join("skills").join(name);
    if from != target {
        copy_folder(&from, &target)?;
    }
    skill_sync(conn, memory)
}

/// The companion's subagents (agents.rs): kept here, written to ~/.claude/agents when switched on.
fn agent(conn: &mut Conn, verb: &str, ask: &Ask) -> Result<String, String> {
    use crate::agents;
    // after a change, the folder follows at once when the writing is on
    let follow = |conn: &mut Conn, line: String| -> Result<String, String> {
        Ok(match agents::settle(conn)? {
            Some(plan) => format!("{line}\n{}", agents::summary(&plan)),
            None => line,
        })
    };
    // an agent is instructions, with tools of its own, that later sessions in any folder may follow
    match verb {
        "save" => agreed(ask, "Keeping an agent")?,
        "import" => agreed(ask, "Taking agents in")?,
        "on" | "write" => agreed(ask, "Writing agents to ~/.claude/agents, where every Claude Code session on this computer finds them,")?,
        _ => {}
    }
    match verb {
        "list" => {
            let kept = agents::kept(conn)?;
            if kept.is_empty() {
                return Ok("AGENTS none yet".into());
            }
            let state = if agents::switched_on(conn) { "written to ~/.claude/agents" } else { "not written out (agent on)" };
            let lines: Vec<String> = kept.iter().map(|(name, body)| format!("{name} - {}", mirror::skill_description(body).unwrap_or_default())).collect();
            Ok(format!("AGENTS {} kept, {state}\n{}", kept.len(), lines.join("\n")))
        }
        "show" => agents::body_of(conn, ask.need("name")?)?.ok_or_else(|| "AGENT not found".into()),
        "save" => {
            let name = ask.need("name")?;
            let text = ask.text()?.ok_or("--file or --body is needed.")?;
            let line = if agents::save(conn, name, &text)? { format!("AGENT {name} saved") } else { format!("AGENT {name} unchanged") };
            follow(conn, line)
        }
        "remove" => {
            let name = ask.need("name")?;
            let line = if agents::remove(conn, name)? { format!("AGENT {name} removed") } else { "AGENT not found".to_string() };
            follow(conn, line)
        }
        "import" => {
            let (saved, same, refused) = agents::import(conn, Path::new(ask.need("dir")?))?;
            let mut line = format!("AGENTS taken in {saved}, unchanged {same}, refused {}", refused.len());
            for (_, why) in refused {
                line.push_str(&format!("\n{why}"));
            }
            follow(conn, line)
        }
        "on" => {
            agents::set_switch(conn, true)?;
            follow(conn, "AGENTS on: Castle writes them to ~/.claude/agents at launch and after every change. Start a new session to pick them up.".into())
        }
        "off" => {
            agents::set_switch(conn, false)?;
            Ok("AGENTS off: the files already written stay until you remove them.".into())
        }
        "write" => {
            let folder = agents::claude_folder().ok_or("There is no home folder to write the agents into.")?;
            agents::write_out(conn, &folder).map(|plan| agents::summary(&plan))
        }
        _ => Err(format!("castle-memory agent does not know `{verb}`. Verbs: list, show, save, remove, import, on, off, write.")),
    }
}

fn copy_folder(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|_| "The skill's folder could not be created.".to_string())?;
    for entry in std::fs::read_dir(from).map_err(|_| "The folder could not be read.".to_string())?.flatten() {
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_folder(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target).map_err(|_| "A skill file could not be copied.".to_string())?;
        }
    }
    Ok(())
}

// ---------- export: the memory back out as markdown ----------

fn write(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|_| "A folder could not be created.".to_string())?;
    }
    std::fs::write(path, text).map_err(|_| format!("{} could not be written.", path.display()))
}

/// A file name from a title: lowercase letters, digits and dashes.
pub fn file_slug(title: &str) -> String {
    let mut out = String::new();
    for c in title.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() { "untitled".into() } else { out }
}

/// A day's file with the sessions added that it does not hold yet (pure). Written to the same folder twice, as when
/// moving back to files was stopped and is tried again, each page still stands there once.
fn day_file(day: &str, there: Option<&str>, sessions: &[String]) -> String {
    let Some(there) = there.map(str::trim_end) else { return format!("# Daily Diary - {day}\n\n{}", sessions.join("\n")) };
    let missing = |session: &&String| {
        let page = format!("\n{}", session.trim_end());
        !(there.ends_with(&page) || there.contains(&format!("{page}\n\n## ")))
    };
    let new: Vec<&str> = sessions.iter().filter(missing).map(String::as_str).collect();
    if new.is_empty() { format!("{there}\n") } else { format!("{there}\n\n{}", new.join("\n")) }
}

fn export(conn: &mut Conn, to: &Path) -> Result<String, String> {
    // 1. every file that was moved in comes back exactly as it was
    let originals: Vec<(String, String)> = conn.query("SELECT path, body FROM imported_files ORDER BY path").map_err(sql("Reading the kept files"))?;
    for (path, body) in &originals {
        // a plan file moved in is written again below from its rows, as they are now
        if path.starts_with("plans/") && crate::plans::read_plan_header(body).is_some() {
            continue;
        }
        write(&to.join(path), body)?;
    }

    // stories, songs, studio documents and picture words as they are now (over their old copies)
    crate::memory_rows::write_back(conn, to)?;
    // the companion's three books: readable pages and books/books.json, which moving in reads back
    crate::books::write_back(conn, to)?;

    // the memory files and the session memory as they are now
    let files: Vec<(String, String)> = conn.query("SELECT path, body FROM memory_files ORDER BY path").map_err(sql("Reading the memory"))?;
    for (path, body) in &files {
        write(&to.join(path), body)?;
    }
    if let Some(file) = mirror::session_file(conn)? {
        write(&to.join(file), &mirror::session_text(conn)?)?;
    }
    // her emotion engine as it is now (over any older copy kept from moving in)
    let traits = crate::traits::list(conn, None).unwrap_or_default();
    if !traits.is_empty() {
        write(&to.join(crate::traits::MARKDOWN_FILE), &crate::traits::to_markdown(&traits))?;
    }
    // the member's decrees as they are now, lifted ones too (moving in reads them back)
    let decrees = crate::decrees::list(conn, None).unwrap_or_default();
    if !decrees.is_empty() {
        write(&to.join(crate::decrees::MARKDOWN_FILE), &crate::decrees::to_markdown(&decrees))?;
    }
    // the member's MY PROFILE readings, every month
    let readings = crate::profile::all(conn).unwrap_or_default();
    if !readings.is_empty() {
        write(&to.join(crate::profile::EXPORT_FILE), &crate::profile::to_json(&readings))?;
    }
    // the member's own books, one file each on its shelf (over any older copy kept from moving in)
    for (path, body) in crate::library_db::to_files(conn).unwrap_or_default() {
        write(&to.join(path), &body)?;
    }
    // the look in words, the wardrobe and today's choice, as APPEARANCE's old files (over any
    // older copy kept from moving in); the pictures never left the folder
    if let Ok(Some(look)) = crate::appearance_db::read(conn) {
        let mut items = crate::appearance_db::items(conn, "outfit").unwrap_or_default();
        items.extend(crate::appearance_db::items(conn, "hair").unwrap_or_default());
        for (path, body) in crate::appearance_db::to_files(&look, &items, "Your companion") {
            write(&to.join(path), &body)?;
        }
    }

    // 2. diary entries written since then: appended to their day's file, MemoryCore's own shape
    let rows: Vec<(Option<String>, u32, String, String)> = conn
        .query("SELECT DATE_FORMAT(entry_date, '%Y-%m-%d'), session_no, title, body FROM diary_entries WHERE source_file IS NULL ORDER BY entry_date, session_no, id")
        .map_err(sql("Reading the diary"))?;
    let mut days: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (day, n, title, body) in rows {
        days.entry(day.unwrap_or_else(|| "earlier".into())).or_default().push(format!("## Session {n} - {title}\n{}\n", body.trim_end()));
    }
    for (day, sessions) in &days {
        let path = to.join("daily-diary").join("current").join(format!("{day}.md"));
        write(&path, &day_file(day, std::fs::read_to_string(&path).ok().as_deref(), sessions))?;
    }
    let diary: Option<u64> = conn.query_first("SELECT COUNT(*) FROM diary_entries").map_err(sql("Counting the diary"))?;

    // 3. reminders as they are now
    let rows: Vec<(String, Option<String>, String, String)> = conn
        .query("SELECT title, DATE_FORMAT(due_date, '%Y-%m-%d'), detail, state FROM reminders ORDER BY position, id")
        .map_err(sql("Reading the reminders"))?;
    let reminders = rows.len();
    if reminders > 0 {
        let line = |(title, due, detail, _): &(String, Option<String>, String, String)| {
            let due = due.as_ref().map(|d| format!(" (by {d})")).unwrap_or_default();
            if detail.is_empty() { format!("- **{title}**{due}") } else { format!("- **{title}**{due}: {detail}") }
        };
        let open: Vec<String> = rows.iter().filter(|r| r.3 == "open").map(line).collect();
        let done: Vec<String> = rows.iter().filter(|r| r.3 != "open").map(line).collect();
        write(&to.join("main").join("reminders.md"), &format!("# Reminders\n\n## Open\n{}\n\n## Completed\n{}\n", open.join("\n"), done.join("\n")))?;
    }

    // 4. projects as they are now: the list, and each page at the path it came from
    let rows: Vec<(String, Option<String>, String, Option<String>, Option<String>, Option<String>, Option<String>)> = conn
        .query("SELECT name, status, shelf, summary, body, last_updated, source_file FROM projects ORDER BY shelf, id")
        .map_err(sql("Reading the projects"))?;
    // sub-projects and tasks travel at the end of each page, in markdown's own shape
    let parents: Vec<(String, String)> =
        conn.query("SELECT c.name, p.name FROM projects c JOIN projects p ON p.id = c.parent_id").map_err(sql("Reading the projects"))?;
    let tasks: Vec<(String, String, bool, Option<String>)> = conn
        .query("SELECT p.name, t.title, t.done_at IS NOT NULL, DATE_FORMAT(t.due_date, '%Y-%m-%d') FROM project_tasks t JOIN projects p ON p.id = t.project_id ORDER BY t.project_id, t.position, t.id")
        .map_err(sql("Reading the tasks"))?;
    let tail = |name: &str| {
        let mut out = String::new();
        if let Some((_, parent)) = parents.iter().find(|(c, _)| c == name) {
            out.push_str(&format!("\n\n**Parent:** {parent}"));
        }
        let mine: Vec<String> = tasks
            .iter()
            .filter(|t| t.0 == name)
            .map(|(_, title, done, due)| format!("- [{}] {title}{}", if *done { "x" } else { " " }, due.as_ref().map(|d| format!(" (by {d})")).unwrap_or_default()))
            .collect();
        if !mine.is_empty() {
            out.push_str(&format!("\n\n## Tasks\n{}", mine.join("\n")));
        }
        if out.is_empty() { out } else { out + "\n" }
    };
    let projects = rows.len();
    if projects > 0 {
        let mut list = String::from("# Project List\n");
        for shelf in ["active", "archived"] {
            let on: Vec<_> = rows.iter().filter(|r| (r.2 == "archived") == (shelf == "archived")).collect();
            if on.is_empty() {
                continue;
            }
            let heading = if shelf == "active" { "Active Projects" } else { "Archived Projects" };
            list.push_str(&format!("\n## {heading}\n| Pos | Project | Last Updated | Status |\n|-----|---------|--------------|--------|\n"));
            for (i, (name, status, _, summary, body, updated, source)) in on.iter().enumerate() {
                let page = source.clone().filter(|s| s.starts_with("projects/")).unwrap_or_else(|| format!("projects/{shelf}/{}.md", file_slug(name)));
                list.push_str(&format!(
                    "| {} | [{name}](./{}) | {} | {} |\n",
                    i + 1,
                    page.trim_start_matches("projects/"),
                    updated.clone().unwrap_or_default(),
                    status.clone().unwrap_or_default()
                ));
                let text = match body.as_ref().filter(|b| !b.trim().is_empty()) {
                    Some(body) => body.clone(),
                    None => format!("# {name}\n\n{}\n", summary.clone().unwrap_or_default()),
                };
                let more = tail(name);
                let text = if more.is_empty() { text } else { format!("{}{more}", text.trim_end()) };
                write(&to.join(&page), &text)?;
            }
        }
        write(&to.join("projects").join("project-list.md"), &list)?;
    }

    // 5. every approved plan, whatever its status: its text ticked from its rows, and a header
    // line that carries the rest (folder, status, notes, done times) so it can move in again
    let plans = crate::plans::plan_files(conn)?;
    for (id, title, text) in &plans {
        write(&to.join("plans").join(format!("{id}-{}.md", file_slug(title))), text)?;
    }
    Ok(format!(
        "EXPORT {} diary page(s), {reminders} reminder(s), {projects} project(s), {} original file(s), {} plan(s) -> {}",
        diary.unwrap_or(0),
        originals.len(),
        plans.len(),
        to.display()
    ))
}

// ---------- dump and restore: one statement per line ----------

/// Caches Castle fills again by itself: their table travels in the dump, their rows do not. The
/// diary-by-meaning index is one of them: recall rebuilds it from diary_entries (037).
pub const CACHE_TABLES: [&str; 4] = ["market_instrument", "market_feed_state", "recall_chunks", "recall_vectors"];

pub fn dump(conn: &mut Conn, to: &Path) -> Result<String, String> {
    let mut tables: Vec<String> = conn.query("SHOW TABLES").map_err(sql("Reading the database"))?;
    tables.retain(|t| t != memdb::UNFINISHED);
    let mut out = String::from("-- MemoryCore Castle memory dump: one statement per line. Restore with `castle-memory restore --from <this file>`.\nSET FOREIGN_KEY_CHECKS=0;\n");
    let mut total = 0usize;
    for table in &tables {
        let create: Option<(String, String)> = conn.query_first(format!("SHOW CREATE TABLE `{table}`")).map_err(sql("Reading a table"))?;
        let create = create.ok_or("A table could not be read.")?.1.replace(['\r', '\n'], " ");
        out.push_str(&format!("DROP TABLE IF EXISTS `{table}`;\n{create};\n"));
        if CACHE_TABLES.contains(&table.as_str()) {
            continue;
        }
        let rows: Vec<Row> = conn.query(format!("SELECT * FROM `{table}`")).map_err(sql("Reading a table"))?;
        total += rows.len();
        for row in rows {
            let values: Vec<String> = row.unwrap().iter().map(|v: &Value| v.as_sql(false)).collect();
            out.push_str(&format!("INSERT INTO `{table}` VALUES ({});\n", values.join(",")));
        }
    }
    out.push_str("SET FOREIGN_KEY_CHECKS=1;\n");
    write_whole(to, &out)?;
    Ok(format!("DUMP {} table(s), {total} row(s) -> {}", tables.len(), to.display()))
}

/// Written beside its place, onto the disk itself, then named: a full disk or a power cut never leaves
/// half a dump under the name of a good one.
fn write_whole(path: &Path, text: &str) -> Result<(), String> {
    let mut partial = path.as_os_str().to_owned();
    partial.push(".partial");
    let partial = std::path::PathBuf::from(partial);
    write(&partial, text)?;
    let synced = std::fs::OpenOptions::new().write(true).open(&partial).and_then(|f| f.sync_all());
    synced.and_then(|_| std::fs::rename(&partial, path)).map_err(|_| format!("{} could not be written.", path.display()))
}

/// A dump's own lines, or why it is not one. The last line a dump writes proves that it is whole.
fn dump_lines(from: &Path) -> Result<Vec<String>, String> {
    let text = std::fs::read_to_string(from).map_err(|_| format!("{} could not be read.", from.display()))?;
    let lines: Vec<String> = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("--")).map(str::to_string).collect();
    let ours = |l: &String| ["SET FOREIGN_KEY_CHECKS=", "DROP TABLE IF EXISTS `", "CREATE TABLE `", "INSERT INTO `"].iter().any(|start| l.starts_with(start));
    if lines.last().map(String::as_str) != Some("SET FOREIGN_KEY_CHECKS=1;") || !lines.iter().all(ours) {
        return Err(format!("{} is not a whole memory dump, so nothing was restored.", from.display()));
    }
    Ok(lines)
}

/// Puts a dump's tables and rows in place of what is there. The caller marks the database unfinished
/// around it (memdb::begin_copy), so a copy cut off is never taken for a memory.
pub fn replay(conn: &mut Conn, from: &Path) -> Result<usize, String> {
    let lines = dump_lines(from)?;
    // A backup from an older Castle lacks the newest tables. They go first: the updates that follow
    // a restore make them again, and would stop at one that is already there.
    let holds = |table: &str| lines.contains(&format!("DROP TABLE IF EXISTS `{table}`;"));
    if holds("schema_migrations") {
        conn.query_drop("SET FOREIGN_KEY_CHECKS=0").map_err(sql("Preparing the database"))?;
        for table in memdb::own_tables().iter().filter(|t| !holds(t)) {
            conn.query_drop(format!("DROP TABLE IF EXISTS `{table}`")).map_err(sql("Preparing the database"))?;
        }
    }
    for (n, line) in lines.iter().enumerate() {
        conn.query_drop(line.trim_end_matches(';')).map_err(|_| format!("The dump stopped at statement {}.", n + 1))?;
    }
    Ok(lines.len())
}

/// Brings a memory back from a dump, then applies the updates it lacks. What the database held stays
/// in a file beside the dump. Cut off part way, the database is not a memory until a restore ends.
pub fn restore(conn: &mut Conn, from: &Path) -> Result<String, String> {
    dump_lines(from)?;
    let mut kept = String::new();
    if crate::memplace::has_rows(conn)? {
        let copy = (1..)
            .map(|n| from.with_file_name(format!("before-restore-{}-{n}.sql", chrono::Local::now().format("%Y%m%d-%H%M%S"))))
            .find(|p| !p.exists())
            .expect("a free name");
        dump(conn, &copy).map_err(|why| format!("{why} Nothing was restored."))?;
        kept = format!("; what was there before: {}", copy.display());
    }
    let ended = memdb::begin_copy(conn)
        .and_then(|_| replay(conn, from))
        .and_then(|done| memdb::migrate_all(conn).map(|_| done))
        .and_then(|done| memdb::end_copy(conn).map(|_| done));
    match ended {
        Ok(done) => Ok(format!("RESTORE {done} statement(s) from {}{kept}", from.display())),
        Err(why) => Err(format!("{why} The restore did not end, so this database is no memory yet: restore again{kept}")),
    }
}

// ---------- the program ----------

/// Runs the door for these arguments (everything after `--memory`); the exit code.
pub fn main(args: &[String]) -> i32 {
    let result = (|| {
        let ask = parse(args)?;
        if ask.words.is_empty() {
            return Err("castle-memory needs a verb: diary, reminder, project, task, link, plan, trait, export, dump, restore.".to_string());
        }
        let memory = find_memory(&ask, &std::env::current_dir().map_err(|_| "This folder could not be read.".to_string())?)?;
        // the member's search sites are a setting, not rows
        if ask.words.first().map(String::as_str) == Some("sites") {
            return crate::browser_sites::door_cli(&ask, &crate::settings::from_disk().unwrap_or_default().browser_search_sites);
        }
        // SCRIPTORIUM's door speaks to the open room through its inbox, never the database
        if ask.words.first().map(String::as_str) == Some("scriptorium") {
            return crate::scriptorium_host::door_cli(&ask, &memory);
        }
        // MUSIC STUDIO's door speaks to the open page through the room's files, never the database
        if ask.words.first().map(String::as_str) == Some("music") {
            return crate::music_studio::door_cli(&ask, &memory);
        }
        let mut conn = memdb::open_for(&memory)?;
        run(&mut conn, &ask, &memory)
    })();
    match result {
        Ok(text) => {
            println!("{text}");
            0
        }
        Err(why) => {
            eprintln!("castle-memory: {why}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::door_plan::{newest_md, number};

    fn args(line: &[&str]) -> Vec<String> {
        line.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn words_and_flags_are_told_apart() {
        let ask = parse(&args(&["link", "send", "--from", "main", "--to", "story", "--about", "the garden", "--no-wake"])).unwrap();
        assert_eq!(ask.words, vec!["link", "send"]);
        assert_eq!(ask.get("about"), Some("the garden"));
        assert_eq!(ask.get("no-wake"), Some("true"));
        assert_eq!(ask.need("word").unwrap_err(), "--word is needed.");
        assert_eq!(parse(&args(&["diary", "add", "--title"])).unwrap_err(), "--title needs a value.");
    }

    #[test]
    fn dates_terminals_and_file_names_are_checked() {
        assert!(is_date("2026-11-10"));
        assert!(!is_date("2026-11-1") && !is_date("10-11-2026") && !is_date("2026/11/10"));
        assert!(terminal("main").is_ok() && terminal("room-2").is_ok());
        assert!(terminal("Main").is_err() && terminal("a b").is_err() && terminal("").is_err());
        assert_eq!(file_slug("Portfolio Site (v2)!"), "portfolio-site-v2");
        assert_eq!(file_slug("アリス"), "untitled");
    }

    #[test]
    fn a_report_is_told_from_a_diary() {
        let log = "## Session 3 - Garden Planning\n**Summary**: Discussed garden layout.\n**Key Topics**:\n- Bed placement\n- Tomato varieties\n**Decisions**: Tomatoes by south wall.\n**Action Items**: Buy seeds (Friday).\n**Status**: Complete\n";
        let diary = "Rin came in tired from work and still wanted to talk about the garden. We went back and forth on where the beds should go until she laughed and said the tomatoes get the south wall, final answer.\n\nI liked how sure she sounded. She wants to buy seeds on Friday.\n";
        assert!(reads_like_a_report(log));
        assert!(!reads_like_a_report(diary));
        // a list with no sentences around it is a report; a diary may hold one short list
        assert!(reads_like_a_report("- planned beds\n- chose tomatoes\n- bought seeds\n"));
        assert!(!reads_like_a_report(&format!("{diary}\nWhat she wants from the shop:\n- tomato seeds\n- twine\n")));
        assert!(!reads_like_a_report(""));
    }

    #[test]
    fn the_memory_folder_is_found_upward_from_a_subfolder() {
        let root = std::env::temp_dir().join(format!("castle-door-{}", std::process::id()));
        let deep = root.join("adventures").join("world");
        std::fs::create_dir_all(&deep).unwrap();
        assert!(find_memory_with(&Ask::default(), None, &deep).is_err() || find_memory_with(&Ask::default(), None, &deep).unwrap() != root);
        std::fs::write(root.join(".env"), "MEMORY_DB_HOST=127.0.0.1\nMEMORY_DB_PORT=3307\nMEMORY_DB_NAME=lyra_memorycoredb\nMEMORY_DB_USER=castle_lyra\nMEMORY_DB_PASSWORD=x\n").unwrap();
        assert_eq!(find_memory_with(&Ask::default(), None, &deep).unwrap(), root);
        let named = parse(&args(&["diary", "list", "--memory-folder", "D:\\Mem"])).unwrap();
        assert_eq!(find_memory_with(&named, None, &deep).unwrap(), PathBuf::from("D:\\Mem"));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn castle_memory_names_the_memory_folder_from_a_project() {
        let project = std::env::temp_dir().join(format!("castle-door-project-{}", std::process::id()));
        std::fs::create_dir_all(&project).unwrap();
        let env = Some(OsString::from("D:\\Mem"));
        assert_eq!(find_memory_with(&Ask::default(), env.clone(), &project).unwrap(), PathBuf::from("D:\\Mem"));
        // --memory-folder wins over the variable; an empty variable is no name
        let named = parse(&args(&["plan", "next", "--memory-folder", "E:\\Other"])).unwrap();
        assert_eq!(find_memory_with(&named, env, &project).unwrap(), PathBuf::from("E:\\Other"));
        assert_ne!(find_memory_with(&Ask::default(), Some(OsString::new()), &project).ok(), Some(PathBuf::new()));
        std::fs::remove_dir_all(&project).unwrap();
    }

    #[test]
    fn plan_words_and_the_newest_plan_file() {
        let ask = parse(&args(&["plan", "mark", "--next", "--state", "flagged", "--item", "#4"])).unwrap();
        assert_eq!(ask.get("next"), Some("true"));
        assert_eq!(number::<u32>(&ask, "item").unwrap(), Some(4));
        assert_eq!(number::<u32>(&ask, "id").unwrap(), None);
        assert_eq!(number::<u32>(&parse(&args(&["--id", "four"])).unwrap(), "id").unwrap_err(), "--id is a number, like 3.");
        let here = parse(&args(&["plan", "status", "--folder", "D:\\Work\\Castle"])).unwrap();
        if cfg!(windows) {
            assert_eq!(project_folder(&here).unwrap(), "D:\\Work\\Castle");
        }
        assert!(Path::new(&project_folder(&Ask::default()).unwrap()).is_absolute());

        let plans = std::env::temp_dir().join(format!("castle-door-plans-{}", std::process::id()));
        std::fs::create_dir_all(&plans).unwrap();
        assert_eq!(newest_md(&plans), None);
        std::fs::write(plans.join("old-plan.md"), "# Old\n").unwrap();
        std::fs::write(plans.join("new-plan.MD"), "# New\n").unwrap();
        std::fs::write(plans.join("notes.txt"), "not a plan").unwrap();
        let old = std::fs::File::options().write(true).open(plans.join("old-plan.md")).unwrap();
        old.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(3600)).unwrap();
        drop(old);
        assert_eq!(newest_md(&plans), Some(plans.join("new-plan.MD")));
        assert_eq!(newest_md(&plans.join("missing")), None);
        std::fs::remove_dir_all(&plans).unwrap();
    }

    /// A deleted project older than 30 days is removed; a newer one stays (live server only).
    fn conn_purge_check(access: &memdb::Access) {
        let mut conn = memdb::open(access).unwrap();
        conn.query_drop("INSERT INTO projects (name, shelf, shelved_at) VALUES ('Old gone', 'deleted', NOW() - INTERVAL 31 DAY)").unwrap();
        assert_eq!(purge_deleted(&mut conn), 1);
        let left: Option<String> = conn.query_first("SELECT name FROM projects WHERE shelf = 'deleted'").unwrap();
        assert_eq!(left.as_deref(), Some("Portfolio site"));
    }

    #[test]
    fn shelves_have_words_and_moves_say_where_the_project_went() {
        for shelf in [Shelf::Active, Shelf::Paused, Shelf::Archived, Shelf::Deleted] {
            assert_eq!(Shelf::named(shelf.word()), Some(shelf));
        }
        assert_eq!(Shelf::named("gone"), None);
    }

    #[test]
    fn a_status_too_long_for_its_column_says_so() {
        assert_eq!(project_too_long("Site", Some(&"x".repeat(64))), None);
        assert_eq!(
            project_too_long("Site", Some(&"x".repeat(65))).unwrap(),
            "The status is 65 characters; the limit is 64. Shorten it (put the rest in --summary) and save again."
        );
        // counted in characters, not bytes
        assert_eq!(project_too_long("Site", Some(&"·".repeat(64))), None);
        assert!(project_too_long(&"n".repeat(256), None).unwrap().starts_with("The project name is 256 characters"));
        assert!(moved_line("Site", Shelf::Deleted).contains("30 days"));
        assert_eq!(moved_line("Site", Shelf::Paused), "PROJECT paused: Site");
    }

    /// Against a real server, on demand (CASTLE_TEST_DB="<port>:<admin>:<password>"): every verb
    /// once, then export, dump, wipe, restore, and the same rows are back.
    #[test]
    #[ignore]
    fn live_every_verb_then_dump_and_restore() {
        let spec = std::env::var("CASTLE_TEST_DB").expect("set CASTLE_TEST_DB");
        let mut parts = spec.splitn(3, ':');
        let port: u16 = parts.next().unwrap().parse().unwrap();
        let (admin, admin_pw) = (parts.next().unwrap().to_string(), parts.next().unwrap_or("").to_string());
        let access = memdb::provision(port, &admin, &admin_pw, &format!("Door Test {}", std::process::id())).unwrap();
        let mut conn = memdb::open(&access).unwrap();
        let folder = std::env::temp_dir().join(format!("castle-door-live-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let entry = folder.join("entry.md");
        std::fs::write(&entry, "We planned the garden beds; it's \"ours\".\nLine two 💜\n").unwrap();
        let mut go = |line: &[&str]| run(&mut conn, &parse(&args(line)).unwrap(), &folder);

        assert_eq!(go(&["diary", "add", "--date", "2026-11-10", "--title", "The garden", "--file", entry.to_str().unwrap()]).unwrap(), "DIARY saved 2026-11-10 session 1: The garden");
        assert!(go(&["diary", "add", "--date", "2026-11-10", "--title", "Evening", "--body", "Tea."]).unwrap().contains("session 2"));
        assert!(go(&["diary", "add", "--date", "10 Nov", "--title", "x", "--body", "y"]).is_err());
        assert_eq!(go(&["diary", "list"]).unwrap(), "2026-11-10 #2 Evening\n2026-11-10 #1 The garden");
        assert_eq!(go(&["diary", "list", "--month", "2025-01"]).unwrap(), "DIARY empty");
        // a report is saved all the same, with a kind word; a rewrite keeps the older words
        let logged = go(&["diary", "add", "--date", "2026-11-09", "--title", "Session 3", "--body", "**Summary**: x\n**Decisions**: y\n**Status**: done\n"]).unwrap();
        assert!(logged.starts_with("DIARY saved 2026-11-09 session 1: Session 3\nThis reads like a report."), "{logged}");
        assert_eq!(go(&["diary", "rewrite", "--date", "2026-11-09", "--session", "1", "--title", "The day we chose", "--body", "We chose, and it felt right."]).unwrap(), "DIARY rewritten 2026-11-09 session 1: The day we chose (the older words are kept)");
        assert!(go(&["diary", "show", "--date", "2026-11-09"]).unwrap().ends_with("## Session 1 - The day we chose\nWe chose, and it felt right."));
        assert!(go(&["diary", "rewrite", "--date", "2026-11-01", "--body", "x"]).is_err());
        // staging seeds carry a mark and leave by it, and nothing else does
        go(&["diary", "add", "--date", "2026-10-12", "--title", "A seeded day", "--body", "Seeded.", "--seed", "A seeded day"]).unwrap();
        assert_eq!(go(&["diary", "unseed"]).unwrap(), "DIARY 1 seed entries removed");
        assert_eq!(go(&["diary", "list", "--month", "2026-10"]).unwrap(), "DIARY empty");
        assert_eq!(go(&["diary", "rewrite", "--date", "2026-11-09", "--body", "We chose, and it felt right."]).unwrap(), "DIARY rewritten 2026-11-09 session 1: The day we chose (the older words are kept)");
        let shown = go(&["diary", "show", "--date", "2026-11-10"]).unwrap();
        assert!(shown.starts_with("# Daily Diary - 2026-11-10\n\n## Session 1 - The garden\nWe planned") && shown.contains("Line two 💜") && shown.ends_with("## Session 2 - Evening\nTea."));

        assert!(go(&["reminder", "add", "--title", "Call Rin", "--due", "2026-11-12", "--detail", "about the trip"]).unwrap().starts_with("REMINDER saved #1"));
        go(&["reminder", "add", "--title", "Water plants"]).unwrap();
        assert_eq!(go(&["reminder", "list"]).unwrap(), "#1 Call Rin (by 2026-11-12): about the trip\n#2 Water plants");
        assert_eq!(go(&["reminder", "done", "--id", "#1"]).unwrap(), "REMINDER #1 done");
        assert!(go(&["reminder", "done", "--id", "1"]).is_err());
        assert_eq!(go(&["reminder", "list"]).unwrap(), "#2 Water plants");

        go(&["project", "add", "--name", "Portfolio site", "--status", "building", "--summary", "My site"]).unwrap();
        go(&["project", "update", "--name", "Portfolio site", "--status", "live"]).unwrap();
        let shown = go(&["project", "show", "--name", "Portfolio site"]).unwrap();
        assert!(shown.contains("Status: live") && shown.contains("Summary: My site"));
        assert!(go(&["project", "list"]).unwrap().starts_with("[active] Portfolio site · live · "));
        // a project rests, is put away, deleted (kept 30 days) and brought back
        assert_eq!(go(&["project", "pause", "--name", "Portfolio site", "--note", "waiting on photos"]).unwrap(), "PROJECT paused: Portfolio site");
        assert!(go(&["project", "list"]).unwrap().starts_with("[paused] Portfolio site · live · ") && go(&["project", "list"]).unwrap().ends_with(" · waiting on photos"));
        assert_eq!(go(&["project", "resume", "--name", "Portfolio site"]).unwrap(), "PROJECT active: Portfolio site");
        assert!(!go(&["project", "list"]).unwrap().contains("waiting on photos"), "resuming clears the note");
        assert!(go(&["project", "archive", "--name", "Portfolio site"]).unwrap().starts_with("PROJECT archived"));
        assert!(go(&["project", "delete", "--name", "Portfolio site"]).unwrap_err().contains("--confirmed"));
        assert!(go(&["project", "delete", "--name", "Portfolio site", "--confirmed"]).unwrap().starts_with("PROJECT deleted"));
        assert_eq!(go(&["project", "list"]).unwrap(), "PROJECTS none");
        assert!(go(&["project", "list", "--deleted"]).unwrap().ends_with("removed for good in 30 day(s) unless restored"));
        conn_purge_check(&access);
        assert_eq!(go(&["project", "restore", "--name", "Portfolio site"]).unwrap(), "PROJECT active: Portfolio site");
        assert!(go(&["project", "pause", "--name", "Nope"]).unwrap_err().contains("No project called Nope"));

        // the link: the note travels as a file (so a knock finds it) and the database records it
        let sent = go(&["link", "send", "--from", "story", "--to", "main", "--about", "the tale paused", "--word", "save it"]).unwrap();
        assert!(sent.starts_with("LINK note ") && sent.ends_with("-story.md story -> main"), "{sent}");
        let note_file = sent.split(' ').nth(2).unwrap().to_string();
        assert!(folder.join("link/notes/main").join(&note_file).is_file());
        assert_eq!(crate::link::waiting(&folder.join("link"), "main").len(), 1);
        let inbox = go(&["link", "inbox", "--to", "main"]).unwrap();
        assert!(inbox.starts_with(&format!("note: {note_file}\nfrom: story at ")) && inbox.ends_with("about: the tale paused\nword: save it"), "{inbox}");
        assert_eq!(go(&["link", "read", "--to", "main", "--note", &note_file]).unwrap(), format!("LINK note {note_file} read"));
        assert!(go(&["link", "read", "--to", "main", "--note", &note_file]).is_err());
        assert!(go(&["link", "read", "--to", "main", "--note", "../../.env"]).is_err());
        assert_eq!(go(&["link", "inbox", "--to", "main"]).unwrap(), "LINK no notes waiting");
        assert!(folder.join("link/read/main").join(&note_file).is_file());
        assert_eq!(go(&["link", "here", "--name", "main"]).unwrap(), "LINK here: main");
        assert!(go(&["link", "send", "--from", "Bad Name", "--to", "main", "--about", "x"]).is_err());
        assert!(go(&["sing"]).is_err());

        let out = folder.join("out");
        let away = std::env::temp_dir().join(format!("castle-door-away-{}", std::process::id()));
        for verb in ["export", "dump"] {
            assert!(go(&[verb, "--to", away.to_str().unwrap()]).unwrap_err().contains("--confirmed"), "out of the memory folder: the member is asked");
        }
        assert!(!away.exists());
        assert!(go(&["agent", "save", "--name", "helper", "--body", "x"]).unwrap_err().contains("--confirmed"));
        assert!(go(&["agent", "on"]).unwrap_err().contains("--confirmed") && go(&["agent", "write", "--confirmed"]).unwrap_err().contains("switched off"));
        assert!(go(&["export", "--to", out.to_str().unwrap()]).unwrap().starts_with("EXPORT 3 diary page(s), 2 reminder(s), 1 project(s), 0 original file(s)"));
        let day = std::fs::read_to_string(out.join("daily-diary/current/2026-11-10.md")).unwrap();
        assert!(day.starts_with("# Daily Diary - 2026-11-10\n\n## Session 1 - The garden\n") && day.contains("## Session 2 - Evening\nTea.\n"));
        assert!(std::fs::read_to_string(out.join("main/reminders.md")).unwrap().contains("## Open\n- **Water plants**\n\n## Completed\n- **Call Rin** (by 2026-11-12): about the trip"));
        assert!(std::fs::read_to_string(out.join("projects/project-list.md")).unwrap().contains("| 1 | [Portfolio site](./active/portfolio-site.md) |"));
        // the export reads back through Castle's own file readers
        assert_eq!(crate::memory::newest_diary(&out).unwrap().title, "Evening");
        assert_eq!(crate::memory::reminders(&out)[0].title, "Water plants");
        assert_eq!(crate::memory::projects(&out)[0].name, "Portfolio site");

        // the emotion engine: she may propose, never activate
        assert_eq!(go(&["trait", "list"]).unwrap(), "TRAITS none yet");
        assert!(go(&["trait", "propose", "--name", "Shy When Praised", "--line", "flustered, then glad", "--why", "the thank-you"]).unwrap().starts_with("TRAIT 1 proposed: Shy When Praised"));
        assert_eq!(go(&["trait", "list", "--status", "proposed"]).unwrap(), "TRAIT 1 [proposed, everyone] Shy When Praised - flustered, then glad");
        assert!(go(&["trait", "set", "--number", "1", "--audience", "owner"]).unwrap().contains("[proposed, owner]"));
        assert!(go(&["trait", "show", "--number", "1"]).unwrap().contains("Why (private): the thank-you"));
        assert!(go(&["trait", "list", "--status", "lived"]).is_err());
        assert!(go(&["trait", "show", "--number", "9"]).is_err());
        // her person's decrees: she reads them, and has no verb that writes one
        assert_eq!(go(&["decree", "list"]).unwrap(), "DECREES none yet");
        let mut own = memdb::open(&access).unwrap();
        crate::decrees::add(&mut own, &crate::decrees::DecreeDraft { words: Some("Ask before deleting.".into()), reason: Some("a lost folder".into()), said_on: Some("2026-08-16".into()) }).unwrap();
        assert_eq!(go(&["decree", "list", "--status", "active"]).unwrap(), "DECREE 1 [active] Ask before deleting.");
        assert!(go(&["decree", "show", "--number", "1"]).unwrap().contains("Said on 2026-08-16 | ") && go(&["decree", "show", "--number", "1"]).unwrap().ends_with("Why: a lost folder"));
        for verb in ["add", "set", "lift", "restore", "propose"] {
            assert!(go(&["decree", verb, "--number", "1", "--words", "x"]).unwrap_err().contains("Only your person writes a decree"), "{verb}");
        }
        assert_eq!(crate::decrees::list(&mut own, None).unwrap().len(), 1);
        // castle-memory boot puts them first; the boot file's memory leaves them to HOME and DEV, which put them above everything
        crate::mirror::save_memory(&mut own, "main/decree-walk.md", "# A walk\nWords.").unwrap();
        let booted = crate::mirror::boot(&mut own).unwrap();
        let (decree_at, file_at) = (booted.find("===== your person's decrees =====").unwrap(), booted.find("===== main/decree-walk.md =====").unwrap());
        assert!(decree_at < file_at && booted.contains("- Decree 1: Ask before deleting."), "{booted}");
        let prompt = crate::mirror::boot_prompt(&mut own, &folder).unwrap().unwrap();
        assert!(!prompt.contains("your person's decrees") && prompt.contains("===== main/decree-walk.md ====="));
        drop(own);

        let file = folder.join("backup").join("memory.sql");
        let dumped = go(&["dump", "--to", file.to_str().unwrap()]).unwrap();
        drop(go);
        // every table the migrations made, whatever their number
        let tables: Vec<String> = conn.query("SHOW TABLES").unwrap();
        assert!(dumped.starts_with(&format!("DUMP {} table(s), ", tables.len())), "{dumped}");
        let mut go = |line: &[&str]| run(&mut conn, &parse(&args(line)).unwrap(), &folder);
        let before = go(&["diary", "show", "--date", "2026-11-10"]).unwrap();
        drop(go);
        // the record of the note: sent once, read once
        let recorded: Option<(u64, u64)> = conn.query_first("SELECT COUNT(*), COUNT(read_at) FROM link_notes").unwrap();
        assert_eq!(recorded, Some((1, 1)));
        conn.query_drop("DROP TABLE diary_entries, reminders, project_tasks, projects, link_notes, link_terminals, imported_files, memory_files, memory_file_history, session_sections, session_section_history, skills, skill_files, skill_file_history, diary_entry_history, project_plan_items, project_plans, companion_trait_history, companion_traits, profile_notes, profile_scores, profile_readings, schema_migrations").unwrap();
        let mut go =|line: &[&str]| run(&mut conn, &parse(&args(line)).unwrap(), &folder);
        assert!(go(&["diary", "list"]).is_err());
        assert!(go(&["restore", "--from", file.to_str().unwrap()]).unwrap_err().contains("--confirmed"));
        assert!(go(&["restore", "--from", file.to_str().unwrap(), "--confirmed"]).unwrap().starts_with("RESTORE "));
        assert_eq!(go(&["diary", "show", "--date", "2026-11-10"]).unwrap(), before);
        assert_eq!(go(&["reminder", "list"]).unwrap(), "#2 Water plants");
        drop(go);
        assert!(memdb::migrate(&mut conn).unwrap().is_empty());

        std::fs::remove_dir_all(&folder).unwrap();
        let mut root = mysql::Conn::new(mysql::Opts::from(
            mysql::OptsBuilder::new().ip_or_hostname(Some("127.0.0.1")).tcp_port(port).user(Some(admin)).pass(Some(admin_pw)).prefer_socket(false),
        ))
        .unwrap();
        root.query_drop(format!("DROP DATABASE `{}`", access.name)).unwrap();
        for host in ["localhost", "127.0.0.1"] {
            root.query_drop(format!("DROP USER '{}'@'{host}'", access.user)).unwrap();
        }
    }

    /// Against a real server, on demand (CASTLE_TEST_DB="<port>:<admin>:<password>"): a plan
    /// copied into a project folder, copied again, walked with the plan verbs, and done.
    #[test]
    #[ignore]
    fn live_plan_verbs_walk_a_plan_to_done() {
        let spec = std::env::var("CASTLE_TEST_DB").expect("set CASTLE_TEST_DB");
        let mut parts = spec.splitn(3, ':');
        let port: u16 = parts.next().unwrap().parse().unwrap();
        let (admin, admin_pw) = (parts.next().unwrap().to_string(), parts.next().unwrap_or("").to_string());
        let access = memdb::provision(port, &admin, &admin_pw, &format!("Plan Door Test {}", std::process::id())).unwrap();
        let mut conn = memdb::open(&access).unwrap();
        let folder = std::env::temp_dir().join(format!("castle-door-plan-live-{}", std::process::id()));
        let project = folder.join("project");
        std::fs::create_dir_all(&project).unwrap();
        let plan = folder.join("approved.md");
        std::fs::write(&plan, "# The DEV tab\n## Phase 1: Rows\n- [ ] Task 1.1 The table\n  - with a key\n- [ ] Seal\n").unwrap();
        let (plan, at) = (plan.to_str().unwrap().to_string(), project.to_str().unwrap().to_string());
        let mut go = |line: &[&str]| run(&mut conn, &parse(&args(line)).unwrap(), &folder);

        assert_eq!(go(&["plan", "status", "--folder", &at]).unwrap(), "PLAN none open here - copy an approved plan with `castle-memory plan copy`");
        let copied = go(&["plan", "copy", "--plan", &plan, "--folder", &at]).unwrap();
        assert!(copied.starts_with("PLAN copied #1 · Phase 1 · The DEV tab · 2 items\nNEXT #1 item 2 [task] Task 1.1 The table\n  - with a key\nLEFT 2 open"), "{copied}");
        // the same plan again, the folder named with a trailing slash: not a second plan
        assert_eq!(go(&["plan", "copy", "--plan", &plan, "--folder", &format!("{at}/")]).unwrap(), "PLAN #1 is already here (2 items): the same plan was copied before");
        assert!(go(&["plan", "copy", "--plan", &folder.join("missing.md").to_string_lossy(), "--folder", &at]).is_err());
        assert_eq!(go(&["plan", "status", "--folder", &at]).unwrap(), "PLAN #1 · Phase 1 · The DEV tab · 0/2 done\nNEXT #1 item 2 [task] Task 1.1 The table\n  - with a key\nLEFT 2 open");
        assert!(go(&["plan", "show", "--folder", &at]).unwrap().starts_with("# The DEV tab\n## Phase 1: Rows"));
        assert!(go(&["plan", "show", "--id", "9"]).is_err());

        assert!(go(&["plan", "mark", "--next", "--item", "2", "--folder", &at]).is_err());
        assert!(go(&["plan", "mark", "--item", "2", "--state", "open", "--folder", &at]).is_err());
        assert_eq!(go(&["plan", "mark", "--next", "--folder", &at]).unwrap(), "MARKED #1 item 2 done: Task 1.1 The table\nNEXT #1 item 3 [seal] Seal\nLEFT 1 open");
        assert_eq!(go(&["plan", "mark", "--item", "3", "--state", "flagged", "--note", "no commit yet", "--folder", &at]).unwrap(), "MARKED #1 item 3 flagged: Seal\nNEXT nothing - every open box is walked (1 flagged waiting for you)");
        assert_eq!(go(&["plan", "next", "--folder", &at]).unwrap(), "NEXT nothing - every open box is walked (1 flagged waiting for you)");
        assert_eq!(go(&["plan", "mark", "--item", "3", "--folder", &at]).unwrap(), "MARKED #1 item 3 done: Seal\nPLAN #1 done - every box is ticked\nNEXT nothing - every open box is walked");
        assert!(go(&["plan", "status", "--folder", &at]).unwrap().starts_with("PLAN none open here"));
        assert!(go(&["plan", "show", "--id", "1"]).unwrap().ends_with("- [ ] Seal"));
        drop(go);

        std::fs::remove_dir_all(&folder).unwrap();
        let mut root = mysql::Conn::new(mysql::Opts::from(
            mysql::OptsBuilder::new().ip_or_hostname(Some("127.0.0.1")).tcp_port(port).user(Some(admin)).pass(Some(admin_pw)).prefer_socket(false),
        ))
        .unwrap();
        root.query_drop(format!("DROP DATABASE `{}`", access.name)).unwrap();
        for host in ["localhost", "127.0.0.1"] {
            root.query_drop(format!("DROP USER '{}'@'{host}'", access.user)).unwrap();
        }
    }

    #[test]
    fn a_day_written_twice_holds_each_page_once() {
        let pages = |all: &[(u32, &str, &str)]| all.iter().map(|(n, title, body)| format!("## Session {n} - {title}\n{body}\n")).collect::<Vec<_>>();
        let two = pages(&[(1, "The garden", "We planned the beds."), (2, "The evening", "Tea.")]);
        let first = day_file("2026-11-08", None, &two);
        assert_eq!(first, "# Daily Diary - 2026-11-08\n\n## Session 1 - The garden\nWe planned the beds.\n\n## Session 2 - The evening\nTea.\n");
        assert_eq!(day_file("2026-11-08", Some(&first), &two), first, "nothing twice");
        // a page written since then is added, and one that only begins the same is no copy of it
        let three = pages(&[(1, "The garden", "We planned the beds."), (2, "The evening", "Tea."), (3, "Late", "Rain.")]);
        assert_eq!(day_file("2026-11-08", Some(&first), &three), format!("{first}\n## Session 3 - Late\nRain.\n"));
        let longer = day_file("2026-11-08", None, &pages(&[(2, "The evening", "Tea.\n\nAnd a long walk.")]));
        assert_eq!(day_file("2026-11-08", Some(&longer), &two[1..]).matches("## Session 2 - The evening").count(), 2, "never dropped");
        // a day the member moved in as a file keeps it, the page after it
        assert_eq!(day_file("2026-11-08", Some("# Mine\r\nHello\r\n"), &two[1..]), "# Mine\r\nHello\n\n## Session 2 - The evening\nTea.\n");
    }

    /// Against a real server, on demand (CASTLE_TEST_DB="<port>:<admin>:<password>"): a backup made
    /// by an older Castle comes back into a database this Castle has already prepared, and the
    /// updates it lacks are applied after it. Uses and drops its own database.
    #[test]
    #[ignore]
    fn live_a_backup_from_an_older_castle_restores() {
        let spec = std::env::var("CASTLE_TEST_DB").expect("CASTLE_TEST_DB=port:admin:password");
        let mut parts = spec.splitn(3, ':');
        let port: u16 = parts.next().unwrap().parse().unwrap();
        let (admin, admin_pw) = (parts.next().unwrap().to_string(), parts.next().unwrap_or("").to_string());
        let access = memdb::provision(port, &admin, &admin_pw, &format!("Older Backup Test {}", std::process::id())).unwrap();
        let mut conn = memdb::open(&access).unwrap();
        let root = std::env::temp_dir().join(format!("castle-older-backup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let file = root.join("memory.sql");
        let tables = |conn: &mut Conn| -> Vec<String> { conn.query("SHOW TABLES").unwrap() };

        // every older Castle in turn: the database as it stood after its last update
        for kept in [1, 20, memdb::MIGRATIONS.len() - 3, memdb::MIGRATIONS.len() - 1] {
            conn.query_drop("SET FOREIGN_KEY_CHECKS=0").unwrap();
            for table in tables(&mut conn) {
                conn.query_drop(format!("DROP TABLE `{table}`")).unwrap();
            }
            conn.query_drop("SET FOREIGN_KEY_CHECKS=1").unwrap();
            memdb::migrate_first(&mut conn, kept).unwrap();
            conn.query_drop("INSERT INTO diary_entries (entry_date, session_no, title, body) VALUES ('2026-11-08', 1, 'An old page', 'kept')").unwrap();
            dump(&mut conn, &file).unwrap();

            // a new PC: this Castle makes its own tables, then the backup comes back
            assert_eq!(memdb::migrate(&mut conn).unwrap().len(), memdb::MIGRATIONS.len() - kept);
            let now = tables(&mut conn);
            // a table that is not Castle's is nobody's to drop
            conn.query_drop("CREATE TABLE IF NOT EXISTS someone_elses (id INT)").unwrap();
            // the memory that is there is kept in a file before it goes
            let line = restore(&mut conn, &file).unwrap();
            let copy = line.rsplit_once("; what was there before: ").expect("a memory was there").1.to_string();
            assert!(std::fs::read_to_string(&copy).unwrap().contains("INSERT INTO `diary_entries`"));
            assert_eq!(memdb::migrate(&mut conn), Ok(vec![]), "the restore applied what came after update {kept}");
            let page: Option<String> = conn.query_first("SELECT title FROM diary_entries").unwrap();
            assert_eq!(page.as_deref(), Some("An old page"));
            let mut after = tables(&mut conn);
            after.retain(|t| t != "someone_elses");
            assert_eq!(after, now);
            assert!(tables(&mut conn).contains(&"someone_elses".to_string()));
        }

        // rows no diary stands beside are kept too: a new PC where only the calendar was used
        let whole = std::fs::read_to_string(&file).unwrap();
        conn.query_drop("DELETE FROM diary_entries").unwrap();
        conn.query_drop("INSERT INTO decrees (number, words) VALUES (1, 'Ask first.')").unwrap();
        let line = restore(&mut conn, &file).unwrap();
        let copy = line.rsplit_once("; what was there before: ").expect("a decree was there").1.to_string();
        assert!(std::fs::read_to_string(&copy).unwrap().contains("Ask first."));

        // cut off part way (a statement the server refuses): no memory, no updates, no backup of the
        // half; the good dump then restores
        let broken = whole.replacen("INSERT INTO `diary_entries` VALUES", "INSERT INTO `diary_entries` VALUE_S", 1);
        assert_ne!(broken, whole);
        let bad = root.join("broken.sql");
        std::fs::write(&bad, &broken).unwrap();
        let why = restore(&mut conn, &bad).unwrap_err();
        assert!(why.contains("restore again; what was there before: "), "{why}");
        assert!(!crate::store::moved_in(&mut conn));
        assert!(memdb::migrate(&mut conn).unwrap_err().contains("cut off"));
        dump(&mut conn, &root.join("half.sql")).unwrap();
        assert!(!std::fs::read_to_string(root.join("half.sql")).unwrap().contains(memdb::UNFINISHED), "the mark never travels");
        restore(&mut conn, &file).unwrap();
        assert!(crate::store::moved_in(&mut conn));
        assert_eq!(memdb::migrate(&mut conn), Ok(vec![]));

        // a dump cut short, or a file that is no dump, changes nothing
        let before = tables(&mut conn);
        std::fs::write(&file, &whole[..whole.len() / 2]).unwrap();
        assert!(restore(&mut conn, &file).unwrap_err().contains("not a whole memory dump"));
        std::fs::write(&file, whole.replacen("DROP TABLE", "<<<<<<< HEAD\nDROP TABLE", 1)).unwrap();
        assert!(restore(&mut conn, &file).unwrap_err().contains("not a whole memory dump"));
        std::fs::write(&file, "not a dump\n").unwrap();
        assert!(restore(&mut conn, &file).is_err());
        assert_eq!(tables(&mut conn), before);
        let page: Option<String> = conn.query_first("SELECT title FROM diary_entries").unwrap();
        assert_eq!(page.as_deref(), Some("An old page"));

        drop(conn);
        std::fs::remove_dir_all(&root).unwrap();
        let mut root_conn = Conn::new(mysql::Opts::from(
            mysql::OptsBuilder::new().ip_or_hostname(Some("127.0.0.1")).tcp_port(port).user(Some(admin)).pass(Some(admin_pw)).prefer_socket(false),
        ))
        .unwrap();
        root_conn.query_drop(format!("DROP DATABASE `{}`", access.name)).unwrap();
        for host in ["localhost", "127.0.0.1"] {
            let _ = root_conn.query_drop(format!("DROP USER IF EXISTS '{}'@'{host}'", access.user));
        }
    }
}
