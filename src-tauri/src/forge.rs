//! Forge (MemoryCore's self-improvement): after doing the same kind of task by hand three times, the
//! companion proposes a skill (`castle-memory skill propose`). A proposal only waits: the member reads
//! it in Settings > Database > Skills > Proposed and presses Approve, which installs it as a database
//! skill with its thin stub (replacing an older version of the same name, whose words are kept), or
//! Decline. The companion can never install a skill itself. Settings > Database > Skills > Forge may
//! propose skills switches proposals off; the door reads that switch from `castle_switches`, since it
//! runs outside Castle.

use mysql::prelude::Queryable;
use serde::Serialize;

/// The switch's name in `castle_switches`.
pub const SWITCH: &str = "forge_proposals";
/// Where a proposed skill lives when no plugin is named.
pub const PLUGIN: &str = "forged";

fn sql(what: &'static str) -> impl Fn(mysql::Error) -> String {
    move |_| format!("{what} did not work in the memory database.")
}

/// One waiting (or decided) proposal, as Settings shows it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Proposal {
    pub id: u64,
    pub plugin: String,
    pub name: String,
    pub description: Option<String>,
    pub body: String,
    pub why: String,
    pub state: String,
    /// true when a skill of the same name is installed: approving replaces it
    pub replaces: bool,
    pub proposed_at: String,
}

/// Whether the member lets the companion propose skills (a missing row is on, the default).
pub fn allowed(conn: &mut impl Queryable) -> bool {
    conn.exec_first::<u8, _, _>("SELECT is_on FROM castle_switches WHERE name = ?", (SWITCH,)).ok().flatten().is_none_or(|on| on != 0)
}

/// Mirrors the member's switch into the database, for the door.
pub fn set_allowed(conn: &mut impl Queryable, on: bool) -> Result<(), String> {
    conn.exec_drop("INSERT INTO castle_switches (name, is_on) VALUES (?, ?) ON DUPLICATE KEY UPDATE is_on = VALUES(is_on)", (SWITCH, on)).map_err(sql("Saving the switch"))
}

/// Checks a proposal before it is kept: a skill name that can be a folder, and a SKILL.md whose
/// front matter names it and says when it fires.
pub fn check(plugin: &str, name: &str, body: &str) -> Result<(), String> {
    if !crate::mirror::folder_name_ok(plugin) || !crate::mirror::folder_name_ok(name) || name.chars().any(|c| c.is_uppercase() || c == ' ') {
        return Err("SKILL a skill's name is lowercase words joined by dashes, like release-notes.".into());
    }
    let front = crate::mirror::front_matter(body).ok_or("SKILL the file needs front matter: ---, name: <name>, description: <when it fires>, ---")?;
    if !front.lines().any(|l| l.trim() == format!("name: {name}")) {
        return Err(format!("SKILL the front matter's name must be {name}."));
    }
    if crate::mirror::skill_description(body).is_none_or(|d| d.trim().is_empty()) {
        return Err("SKILL the front matter needs a description that says when the skill fires.".into());
    }
    if crate::mirror::is_stub(body) {
        return Err("SKILL that is a stub; propose the whole skill.".into());
    }
    Ok(())
}

/// `castle-memory skill propose --name n --file <SKILL.md> --why ".." [--plugin p]`.
pub fn propose(conn: &mut mysql::Conn, ask: &crate::door::Ask) -> Result<String, String> {
    if !allowed(conn) {
        return Err("SKILL proposals are off: your person switched them off in Settings > Database > Skills (Forge may propose skills). Do not propose; say so in one line.".into());
    }
    let name = ask.get("name").map(str::trim).filter(|n| !n.is_empty()).ok_or("--name is needed.")?;
    let plugin = ask.get("plugin").map(str::trim).filter(|p| !p.is_empty()).unwrap_or(PLUGIN);
    let body = ask.text()?.ok_or("--file <the whole SKILL.md> is needed.")?;
    let why = ask.get("why").map(str::trim).filter(|w| !w.is_empty()).ok_or("--why \"<what you noticed>\" is needed.")?;
    check(plugin, name, &body)?;
    let waiting: Option<u64> = conn.exec_first("SELECT id FROM skill_proposals WHERE plugin = ? AND name = ? AND state = 'proposed'", (plugin, name)).map_err(sql("Reading the proposals"))?;
    if let Some(id) = waiting {
        conn.exec_drop("UPDATE skill_proposals SET body = ?, why = ?, proposed_at = NOW() WHERE id = ?", (&body, why, id)).map_err(sql("Keeping the proposal"))?;
        return Ok(format!("SKILL proposal #{id} updated: it still waits for your person in Settings > Database > Skills > Proposed."));
    }
    conn.exec_drop("INSERT INTO skill_proposals (plugin, name, body, why) VALUES (?, ?, ?, ?)", (plugin, name, &body, why)).map_err(sql("Keeping the proposal"))?;
    Ok(format!("SKILL proposed #{}: {plugin}/{name} waits for your person in Settings > Database > Skills > Proposed. You cannot install it yourself.", conn.last_insert_id()))
}

/// `castle-memory skill proposals`: what waits and what was decided.
pub fn listing(conn: &mut impl Queryable) -> Result<String, String> {
    let rows: Vec<(u64, String, String, String, String)> =
        conn.query("SELECT id, plugin, name, state, why FROM skill_proposals ORDER BY state = 'proposed' DESC, id DESC LIMIT 30").map_err(sql("Reading the proposals"))?;
    Ok(if rows.is_empty() { "SKILL no proposals yet".into() } else { rows.into_iter().map(|(id, p, n, s, w)| format!("#{id} {p}/{n} · {s} · {w}")).collect::<Vec<_>>().join("\n") })
}

/// The proposals Settings shows: the waiting ones, then the last few decided.
pub fn proposals(conn: &mut impl Queryable) -> Result<Vec<Proposal>, String> {
    let rows: Vec<(u64, String, String, String, String, String, String)> = conn
        .query("SELECT id, plugin, name, body, why, state, DATE_FORMAT(proposed_at, '%Y-%m-%d %H:%i') FROM skill_proposals WHERE state = 'proposed' OR decided_at > NOW() - INTERVAL 7 DAY ORDER BY state = 'proposed' DESC, id DESC")
        .map_err(sql("Reading the proposals"))?;
    let installed: Vec<(String, String)> = conn.query("SELECT plugin, name FROM skills").map_err(sql("Reading the skills"))?;
    Ok(rows
        .into_iter()
        .map(|(id, plugin, name, body, why, state, proposed_at)| {
            let replaces = installed.iter().any(|(p, n)| *p == plugin && *n == name);
            Proposal { id, description: crate::mirror::skill_description(&body), plugin, name, body, why, state, replaces, proposed_at }
        })
        .collect())
}

/// The member's answer: Approve installs the skill as a database skill with its thin stub (an older
/// version's words go to history), Decline drops it. Only a waiting proposal can be answered.
pub fn decide(conn: &mut impl Queryable, folder: &std::path::Path, id: u64, approve: bool) -> Result<String, String> {
    let row: Option<(String, String, String)> = conn.exec_first("SELECT plugin, name, body FROM skill_proposals WHERE id = ? AND state = 'proposed'", (id,)).map_err(sql("Reading the proposal"))?;
    let (plugin, name, body) = row.ok_or("That proposal is not waiting any more.")?;
    if !approve {
        conn.exec_drop("UPDATE skill_proposals SET state = 'declined', decided_at = NOW() WHERE id = ?", (id,)).map_err(sql("Declining the proposal"))?;
        return Ok(format!("Declined {name}."));
    }
    check(&plugin, &name, &body)?;
    conn.exec_drop(
        "INSERT INTO skill_file_history (plugin, name, path, body) SELECT plugin, name, path, body FROM skill_files WHERE plugin = ? AND name = ? AND path = 'SKILL.md'",
        (&plugin, &name),
    )
    .map_err(sql("Keeping the older skill"))?;
    conn.exec_drop(
        "INSERT INTO skill_files (plugin, name, path, body, updated_at) VALUES (?, ?, 'SKILL.md', ?, NOW()) ON DUPLICATE KEY UPDATE body = VALUES(body), updated_at = VALUES(updated_at)",
        (&plugin, &name, &body),
    )
    .map_err(sql("Installing the skill"))?;
    conn.exec_drop(
        "INSERT INTO skills (plugin, name, description, stubbed) VALUES (?, ?, ?, 1) ON DUPLICATE KEY UPDATE description = VALUES(description)",
        (&plugin, &name, crate::mirror::skill_description(&body)),
    )
    .map_err(sql("Installing the skill"))?;
    // its SKILL.md on disk is the thin stub; the whole text is served from the database
    let stubbed: Option<u8> = conn.exec_first("SELECT stubbed FROM skills WHERE plugin = ? AND name = ?", (&plugin, &name)).map_err(sql("Reading the skill"))?;
    crate::mirror::set_stub(conn, folder, &plugin, &name, stubbed.unwrap_or(1) != 0)?;
    let _ = crate::skill_sections::reindex(conn);
    conn.exec_drop("UPDATE skill_proposals SET state = 'approved', decided_at = NOW() WHERE id = ?", (id,)).map_err(sql("Approving the proposal"))?;
    Ok(format!("Installed {name}. It fires from the companion's next session."))
}

fn folder_of(store: &crate::settings::SettingsStore) -> Result<std::path::PathBuf, String> {
    store.get().memory_folder.map(std::path::PathBuf::from).ok_or_else(|| "No MemoryCore folder is chosen yet.".to_string())
}

/// Settings > Database > Skills > Proposed.
#[tauri::command]
pub async fn db_skill_proposals(store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<Vec<Proposal>, String> {
    let folder = folder_of(&store)?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut conn = crate::memdb::open_for(&folder)?;
        crate::memdb::migrate(&mut conn)?;
        proposals(&mut conn)
    })
    .await
    .map_err(|_| "Reading the proposals stopped.".to_string())?
}

/// Approve or Decline one proposal; the list as it is after.
#[tauri::command]
pub async fn db_skill_proposal_decide(id: u64, approve: bool, store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<(String, Vec<Proposal>), String> {
    let folder = folder_of(&store)?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut conn = crate::memdb::open_for(&folder)?;
        crate::memdb::migrate(&mut conn)?;
        let line = decide(&mut conn, &folder, id, approve)?;
        Ok((line, proposals(&mut conn)?))
    })
    .await
    .map_err(|_| "Answering the proposal stopped.".to_string())?
}

/// Forge may propose skills: saved in Settings and mirrored into the database for the door.
#[tauri::command]
pub async fn db_forge_switch(on: bool, store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<bool, String> {
    let mut settings = store.get();
    settings.forge_proposals = on;
    crate::settings::save(&store.path, &settings).map_err(|_| "The switch could not be saved.".to_string())?;
    *store.current.lock().unwrap() = settings;
    let folder = folder_of(&store)?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut conn = crate::memdb::open_for(&folder)?;
        crate::memdb::migrate(&mut conn)?;
        set_allowed(&mut conn, on).map(|_| on)
    })
    .await
    .map_err(|_| "Saving the switch stopped.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "---\nname: release-notes\ndescription: Use when your person says write the release notes.\n---\n# Release notes\n\n1. Read the commits.\n";

    #[test]
    fn a_proposal_must_be_a_whole_skill_with_its_own_name() {
        assert!(check("forged", "release-notes", GOOD).is_ok());
        assert!(check("forged", "Release Notes", GOOD).unwrap_err().contains("lowercase"));
        assert!(check("forged", "other", GOOD).unwrap_err().contains("must be other"));
        assert!(check("forged", "release-notes", "# no front matter").unwrap_err().contains("front matter"));
        assert!(check("forged", "release-notes", "---\nname: release-notes\n---\nbody").unwrap_err().contains("description"));
        assert!(check("../x", "release-notes", GOOD).is_err());
        let stub = crate::mirror::stub_of("forged", "release-notes", GOOD, &[]);
        assert!(check("forged", "release-notes", &stub).unwrap_err().contains("stub"));
    }

    /// Against a real server: a proposal never installs by itself; the switch off refuses it; Approve
    /// installs it as a thin stub served from the database; Decline leaves nothing behind.
    #[test]
    #[ignore]
    fn live_a_skill_is_installed_only_by_approve() {
        let config = std::env::var("CASTLE_TEST_DB").unwrap_or_else(|_| {
            // platform: windows-only - an on-demand live test run on Windows, where Castle's settings live under APPDATA
            let folder = std::env::var("APPDATA").unwrap() + "/com.memorycore.castle/settings.json";
            let port = serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(folder).unwrap()).unwrap()["dbPort"].as_u64().unwrap();
            format!("{port}:root:{}", crate::key::db_root().unwrap_or_default())
        });
        let mut p = config.splitn(3, ':');
        let port = p.next().unwrap().parse().unwrap();
        let (user, pass) = (p.next().unwrap().to_string(), p.next().unwrap_or("").to_string());
        let access = crate::memdb::provision(port, &user, &pass, &format!("Forge Test {}", std::process::id())).unwrap();
        let mut c = crate::memdb::open(&access).unwrap();
        crate::memdb::migrate(&mut c).unwrap();
        let memory = std::env::temp_dir().join(format!("castle-forge-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&memory);
        std::fs::create_dir_all(&memory).unwrap();
        let skill_file = memory.join("proposal.md");
        std::fs::write(&skill_file, GOOD).unwrap();
        let file = skill_file.display().to_string();
        let door = |c: &mut mysql::Conn, line: &[&str]| crate::door::run(c, &crate::door::parse(&line.iter().map(|s| s.to_string()).collect::<Vec<_>>()).unwrap(), &memory);

        // the switch off: refused
        set_allowed(&mut c, false).unwrap();
        assert!(door(&mut c, &["skill", "propose", "--name", "release-notes", "--file", &file, "--why", "three times"]).unwrap_err().contains("proposals are off"));
        set_allowed(&mut c, true).unwrap();
        assert!(door(&mut c, &["skill", "propose", "--name", "release-notes", "--file", &file, "--why", "Wrote the notes by hand three times"]).unwrap().starts_with("SKILL proposed #1"));
        assert!(door(&mut c, &["skill", "propose", "--name", "release-notes", "--file", &file, "--why", "Again"]).unwrap().contains("updated"), "one waiting proposal per skill");
        let waiting = proposals(&mut c).unwrap();
        assert_eq!((waiting.len(), waiting[0].state.as_str(), waiting[0].replaces), (1, "proposed", false));
        let installed: Option<u64> = c.query_first("SELECT COUNT(*) FROM skill_files WHERE name = 'release-notes'").unwrap();
        assert_eq!(installed, Some(0), "a proposal never installs by itself");
        assert!(!memory.join("plugins/forged").exists());

        // Approve: in the database, a thin stub on disk, served whole by the door
        assert!(decide(&mut c, &memory, 1, true).unwrap().starts_with("Installed release-notes"));
        let stub = std::fs::read_to_string(memory.join("plugins/forged/skills/release-notes/SKILL.md")).unwrap();
        assert!(crate::mirror::is_stub(&stub) && !stub.contains("Read the commits"));
        assert!(door(&mut c, &["skill", "show", "--plugin", "forged", "--name", "release-notes"]).unwrap().contains("1. Read the commits."));
        assert!(decide(&mut c, &memory, 1, true).is_err(), "answered once");

        // a better version replaces it once approved, the older words kept; a Decline installs nothing
        std::fs::write(&skill_file, GOOD.replace("1. Read the commits.", "1. Read the commits.\n2. Group them.")).unwrap();
        door(&mut c, &["skill", "propose", "--name", "release-notes", "--file", &file, "--why", "Grouping"]).unwrap();
        assert!(proposals(&mut c).unwrap().iter().any(|p| p.state == "proposed" && p.replaces));
        decide(&mut c, &memory, 2, true).unwrap();
        let old: Option<String> = c.query_first("SELECT body FROM skill_file_history WHERE name = 'release-notes'").unwrap();
        assert!(old.unwrap().ends_with("1. Read the commits.\n"));
        std::fs::write(&skill_file, GOOD.replace("release-notes", "tidy-desk")).unwrap();
        door(&mut c, &["skill", "propose", "--name", "tidy-desk", "--file", &file, "--why", "x"]).unwrap();
        assert_eq!(decide(&mut c, &memory, 3, false).unwrap(), "Declined tidy-desk.");
        let none: Option<u64> = c.query_first("SELECT COUNT(*) FROM skills WHERE name = 'tidy-desk'").unwrap();
        assert_eq!(none, Some(0));

        let _ = std::fs::remove_dir_all(&memory);
        c.query_drop(format!("DROP DATABASE `{}`", access.name)).unwrap();
    }
}
