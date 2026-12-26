//! Reality's own copy of a project: a dream brain never works in the member's folder. It gets a full copy of the
//! project's saved state, in Castle's own folder, with no remote and so nowhere to push, on a branch of its own.
//!
//! ```text
//!  D:\shop  (the member's: files, branch and unsaved work are never touched)
//!     |  begin: a clone with no shared files, its remote taken out, on dream/codex/20261225-fix-prices
//!     v
//!  <settings>/dreams/<name>   the brain works here, behind its wall
//!     |  save:  Castle commits (the brain cannot), git's hooks off
//!     |  bring: only that branch comes into the member's project
//!     v
//!  See changes · Merge (refused with unsaved work or a clash) · Drop       nothing here ever pushes
//! ```

use crate::git::{git, run};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;

const QUICK: Duration = Duration::from_secs(30);
const LONG: Duration = Duration::from_secs(300);
/// The branches this file may make, merge or delete: never another.
const PREFIX: &str = "dream/";
/// A diff longer than this is shown cut.
const DIFF_MOST: usize = 400_000;

/// One piece of work in progress.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Copy {
    pub project: String,
    pub copy: String,
    pub branch: String,
    /// the member's project has unsaved changes the copy does not have
    pub unsaved: bool,
}

/// One changed file: lines added and taken away (none for a file that is not text).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Changed {
    pub path: String,
    pub added: Option<u32>,
    pub removed: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Changes {
    pub files: Vec<Changed>,
    pub diff: String,
}

/// git with nothing of a repository's own run beside it: no hook, no file watcher, no signing that would ask.
fn quiet<'a>(args: &[&'a str]) -> Vec<&'a str> {
    let mut out = vec!["-c", "core.hooksPath=/dev/null", "-c", "core.fsmonitor=false", "-c", "commit.gpgsign=false", "-c", "core.longpaths=true"];
    out.extend(args);
    out
}

/// A few plain words of the task, as a branch's name takes them. Pure.
fn slug(task: &str) -> String {
    let words: String = task.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { ' ' }).collect();
    let out = words.split_whitespace().take(5).collect::<Vec<_>>().join("-");
    let out: String = out.chars().take(40).collect();
    if out.is_empty() { "work".into() } else { out.trim_matches('-').to_string() }
}

/// The project's own top folder, as `begin` names it.
pub fn top_of(project: &Path) -> Result<String, String> {
    git(project, &["rev-parse", "--show-toplevel"], QUICK).map(|t| PathBuf::from(t.trim()).display().to_string())
}

/// A branch of ours: `dream/<brain>/<name>`, plain letters only. Pure.
pub fn is_dream(branch: &str) -> bool {
    let parts: Vec<&str> = branch.split('/').collect();
    branch.starts_with(PREFIX) && parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && !p.starts_with('-') && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
}

fn ours(branch: &str) -> Result<(), String> {
    if is_dream(branch) { Ok(()) } else { Err("That is not a dream's branch.".into()) }
}

fn dreams(settings: &Path) -> PathBuf {
    settings.join("dreams")
}

fn there(project: &Path, branch: &str) -> bool {
    run(project, &["rev-parse", "--verify", "-q", &format!("refs/heads/{branch}")], QUICK).is_ok_and(|r| r.ok)
}

/// A new copy of `project` for `brain` (its id) and this task; `day` is YYYYMMDD.
pub fn begin(settings: &Path, project: &Path, brain: &str, task: &str, day: &str) -> Result<Copy, String> {
    if !run(project, &["rev-parse", "--verify", "-q", "HEAD"], QUICK)?.ok {
        return Err("This project has nothing saved in git yet. Commit it once, then a brain can work in a copy.".into());
    }
    let top = PathBuf::from(git(project, &["rev-parse", "--show-toplevel"], QUICK)?.trim());
    let named = format!("{PREFIX}{brain}/{day}-{}", slug(task));
    let branch = (1..100).map(|n| if n == 1 { named.clone() } else { format!("{named}-{n}") }).find(|b| !there(&top, b) && !dreams(settings).join(b.replace('/', "_")).exists()).ok_or("Too many dreams have this name today.")?;
    ours(&branch)?;
    let copy = dreams(settings).join(branch.replace('/', "_"));
    std::fs::create_dir_all(dreams(settings)).map_err(|_| "A folder for the copy could not be made.".to_string())?;
    let (from, to) = (top.display().to_string(), copy.display().to_string());
    let made = (|| {
        // --no-hardlinks: not one file is shared with the member's own .git
        git(dreams(settings).as_path(), &quiet(&["clone", "-q", "--no-hardlinks", "--no-tags", "--single-branch", "--", &from, &to]), LONG)?;
        for remote in git(&copy, &["remote"], QUICK)?.lines().map(str::trim).filter(|r| !r.is_empty()) {
            git(&copy, &["remote", "remove", remote], QUICK)?;
        }
        git(&copy, &quiet(&["checkout", "-q", "-b", &branch]), QUICK)
    })();
    if let Err(why) = made {
        let _ = std::fs::remove_dir_all(&copy);
        return Err(why);
    }
    let unsaved = !git(&top, &["status", "--porcelain"], QUICK)?.trim().is_empty();
    Ok(Copy { project: from, copy: to, branch, unsaved })
}

/// Commits what the brain left in its copy (it cannot itself) and brings the branch, and only it, into the member's
/// project. False when nothing changed.
pub fn save(work: &Copy, title: &str, brain: &str) -> Result<bool, String> {
    ours(&work.branch)?;
    let (copy, project) = (Path::new(&work.copy), Path::new(&work.project));
    git(copy, &quiet(&["add", "-A"]), LONG)?;
    if run(copy, &quiet(&["diff", "--cached", "--quiet"]), LONG)?.ok {
        return Ok(false);
    }
    // the member's own name as their project gives it; the message says whose work it is
    let who = |key: &str, or: &str| git(project, &["config", key], QUICK).map(|v| v.trim().to_string()).ok().filter(|v| !v.is_empty()).unwrap_or_else(|| or.into());
    let (name, email) = (format!("user.name={}", who("user.name", "MemoryCore Castle")), format!("user.email={}", who("user.email", "castle@localhost")));
    let title: String = title.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(100).collect();
    let mut args = quiet(&["-c", &name, "-c", &email, "commit", "-q", "--no-verify", "-m"]);
    let (message, by) = (if title.is_empty() { "Work in a copy".to_string() } else { title }, format!("Dream brain: {brain}"));
    args.extend([message.as_str(), "-m", by.as_str()]);
    git(copy, &args, LONG)?;
    git(project, &quiet(&["fetch", "-q", "--no-tags", "--no-write-fetch-head", &work.copy, &format!("refs/heads/{0}:refs/heads/{0}", work.branch)]), LONG)?;
    Ok(true)
}

/// What the branch changes against the project's own branch now.
pub fn changes(project: &Path, branch: &str) -> Result<Changes, String> {
    ours(branch)?;
    let range = format!("HEAD...refs/heads/{branch}");
    let files = git(project, &["-c", "core.quotepath=false", "diff", "--no-ext-diff", "--no-textconv", "--no-renames", "--numstat", &range], LONG)?
        .lines()
        .filter_map(|l| {
            let mut parts = l.trim_end_matches('\r').splitn(3, '\t');
            Some(Changed { added: parts.next()?.parse().ok(), removed: parts.next()?.parse().ok(), path: parts.next()?.to_string() })
        })
        .collect();
    let mut diff = git(project, &["-c", "core.quotepath=false", "diff", "--no-ext-diff", "--no-textconv", "--no-renames", &range], LONG)?;
    if diff.len() > DIFF_MOST {
        let cut = (0..=DIFF_MOST).rev().find(|i| diff.is_char_boundary(*i)).unwrap_or(0);
        diff.truncate(cut);
        diff.push_str("\n... the rest is in the branch itself");
    }
    Ok(Changes { files, diff })
}

/// Merges the branch into the one the member stands on, by their own press. Refused, with nothing touched, while
/// they have unsaved work or when the two clash.
pub fn merge(project: &Path, branch: &str) -> Result<(), String> {
    ours(branch)?;
    if !there(project, branch) {
        return Err("That branch is not here any more.".into());
    }
    if !git(project, &["status", "--porcelain"], QUICK)?.trim().is_empty() {
        return Err("You have unsaved changes in this project. Commit them first, then merge.".into());
    }
    let target = format!("refs/heads/{branch}");
    // tried in git's own memory first: the member's files are not touched
    let tried = run(project, &["merge-tree", "--write-tree", "--name-only", "--no-messages", "HEAD", &target], LONG)?;
    if !tried.ok {
        let files: Vec<&str> = tried.stdout.lines().skip(1).map(str::trim).filter(|l| !l.is_empty()).take(6).collect();
        return Err(if files.is_empty() { "This git could not try the merge first, so nothing was merged.".into() } else { format!("It clashes with your own changes in {}. Nothing was merged.", files.join(", ")) });
    }
    if let Err(why) = git(project, &quiet(&["merge", "-q", "--no-ff", "-m", &format!("Merge {branch}"), &target]), LONG) {
        let _ = run(project, &quiet(&["merge", "--abort"]), QUICK);
        return Err(why);
    }
    Ok(())
}

/// Forgets the branch and the copy, by the member's own press.
pub fn drop_dream(settings: &Path, project: &Path, branch: &str) -> Result<(), String> {
    ours(branch)?;
    if there(project, branch) {
        git(project, &["branch", "-q", "-D", branch], QUICK)?;
    }
    forget_copy(settings, branch)
}

/// Deletes the copy alone (after a merge): only ever a folder of this branch's name inside Castle's own dreams.
pub fn forget_copy(settings: &Path, branch: &str) -> Result<(), String> {
    ours(branch)?;
    let copy = dreams(settings).join(branch.replace('/', "_"));
    if !copy.exists() {
        return Ok(());
    }
    // git writes its objects read-only, which Windows will not delete
    fn open(dir: &Path) {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let Ok(kind) = e.file_type() else { continue };
            if kind.is_dir() {
                open(&e.path());
            } else if let Ok(meta) = e.path().symlink_metadata().filter_file() {
                let mut rights = meta.permissions();
                #[allow(clippy::permissions_set_readonly_false)]
                rights.set_readonly(false);
                let _ = std::fs::set_permissions(e.path(), rights);
            }
        }
    }
    open(&copy.join(".git"));
    std::fs::remove_dir_all(&copy).map_err(|_| "The copy could not be deleted. Close what still has it open.".to_string())
}

/// A plain file's own rights; a link is left alone, so nothing outside the copy is ever changed.
trait FilterFile {
    fn filter_file(self) -> Result<std::fs::Metadata, ()>;
}
impl FilterFile for std::io::Result<std::fs::Metadata> {
    fn filter_file(self) -> Result<std::fs::Metadata, ()> {
        self.ok().filter(|m| m.is_file()).ok_or(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_dreams_own_branch_is_ever_touched() {
        assert_eq!(slug("Fix the PRICE rounding, please & thanks now"), "fix-the-price-rounding-please");
        assert_eq!((slug("日本語"), slug("--")), ("work".into(), "work".into()));
        assert!(is_dream("dream/codex/20261225-fix-prices"));
        for bad in ["main", "dream/codex", "dream/codex/../main", "dream/codex/a b", "dream//x", "dream/codex/-D", "xdream/codex/a", "dream/codex/a/b"] {
            assert!(!is_dream(bad), "{bad}");
            assert!(merge(Path::new("."), bad).is_err() && drop_dream(Path::new("."), Path::new("."), bad).is_err() && changes(Path::new("."), bad).is_err());
        }
    }

    #[test]
    fn a_dream_works_in_its_copy_and_the_members_project_stays_as_it_was() {
        let root = std::env::temp_dir().join(format!("castle-dream-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (project, settings) = (root.join("shop"), root.join("settings"));
        std::fs::create_dir_all(&project).unwrap();
        if run(&project, &["--version"], QUICK).is_err() {
            return; // no git on this computer
        }
        let g = |args: &[&str]| git(&project, args, QUICK).unwrap();
        let write = |at: &Path, name: &str, text: &str| std::fs::write(at.join(name), text).unwrap();
        g(&["init", "-q"]);
        g(&["symbolic-ref", "HEAD", "refs/heads/main"]);
        for (k, v) in [("user.name", "Sam"), ("user.email", "sam@example.com"), ("commit.gpgsign", "false"), ("core.autocrlf", "false")] {
            g(&["config", k, v]);
        }
        assert!(begin(&settings, &project, "codex", "x", "20261225").is_err(), "nothing saved yet");
        write(&project, ".gitignore", ".env\n");
        write(&project, ".env", "SECRET=1");
        write(&project, "prices.js", "one\ntwo\nthree\n");
        g(&["add", "-A"]);
        g(&["commit", "-q", "-m", "first"]);
        g(&["remote", "add", "origin", "https://example.com/shop.git"]);
        // a hook of the project's own never runs for a dream
        let hooks = project.join(".git").join("hooks");
        std::fs::create_dir_all(&hooks).unwrap();
        write(&hooks, "post-merge", "#!/bin/sh\necho ran > hook-ran.txt\n");
        write(&project, "notes.txt", "unsaved");

        let work = begin(&settings, &project, "codex", "Fix the prices", "20261225").unwrap();
        let copy = PathBuf::from(&work.copy);
        assert!(work.unsaved && work.branch == "dream/codex/20261225-fix-the-prices");
        assert!(!copy.join(".env").exists() && !copy.join("notes.txt").exists(), "nothing ignored and nothing unsaved is in the copy");
        assert!(git(&copy, &["remote"], QUICK).unwrap().trim().is_empty(), "nowhere to push");
        assert!(!save(&work, "nothing", "Codex").unwrap(), "no change, no commit");

        write(&copy, "prices.js", "one\nTWO\nthree\n");
        write(&copy, "new.js", "x\n");
        assert!(save(&work, "Fix the prices", "Codex").unwrap());
        assert_eq!(std::fs::read_to_string(project.join("prices.js")).unwrap(), "one\ntwo\nthree\n");
        assert_eq!((g(&["branch", "--show-current"]).trim(), std::fs::read_to_string(project.join("notes.txt")).unwrap().as_str()), ("main", "unsaved"));
        assert!(g(&["log", "-1", "--format=%an %b", &work.branch]).contains("Sam Dream brain: Codex"));
        let seen = changes(&project, &work.branch).unwrap();
        assert_eq!(seen.files.iter().map(|f| (f.path.as_str(), f.added, f.removed)).collect::<Vec<_>>(), [("new.js", Some(1), Some(0)), ("prices.js", Some(1), Some(1))]);
        assert!(seen.diff.contains("+TWO"));

        assert!(merge(&project, &work.branch).unwrap_err().contains("unsaved"));
        g(&["add", "-A"]);
        g(&["commit", "-q", "-m", "notes"]);
        merge(&project, &work.branch).unwrap();
        assert_eq!(std::fs::read_to_string(project.join("prices.js")).unwrap(), "one\nTWO\nthree\n");
        assert!(!project.join("hook-ran.txt").exists() && !copy.join("hook-ran.txt").exists());

        // a second one that clashes: refused with the file's name, and nothing touched
        let other = begin(&settings, &project, "codex", "Fix the prices", "20261225").unwrap();
        assert!(other.branch.ends_with("-2"), "{}", other.branch);
        write(Path::new(&other.copy), "prices.js", "one\nTHEIRS\nthree\n");
        assert!(save(&other, "t", "Codex").unwrap());
        write(&project, "prices.js", "one\nMINE\nthree\n");
        g(&["commit", "-qam", "mine"]);
        let head = g(&["rev-parse", "HEAD"]);
        assert!(merge(&project, &other.branch).unwrap_err().contains("prices.js"));
        assert_eq!((g(&["rev-parse", "HEAD"]), std::fs::read_to_string(project.join("prices.js")).unwrap()), (head, "one\nMINE\nthree\n".to_string()));

        drop_dream(&settings, &project, &other.branch).unwrap();
        assert!(!there(&project, &other.branch) && !Path::new(&other.copy).exists() && there(&project, &work.branch));
        forget_copy(&settings, &work.branch).unwrap();
        assert!(!copy.exists() && there(&project, "main"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
