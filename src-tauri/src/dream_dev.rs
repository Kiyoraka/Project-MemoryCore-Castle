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
use std::collections::HashSet;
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

/// The folder of this branch's copy.
pub fn copy_of(settings: &Path, branch: &str) -> PathBuf {
    dreams(settings).join(branch.replace('/', "_"))
}

/// A file Castle keeps beside a copy, named after it.
fn beside(copy: &Path, what: &str) -> PathBuf {
    let mut name = copy.as_os_str().to_owned();
    name.push(what);
    name.into()
}

/// Finished work whose saving is not done yet has its account beside the copy, from before the first try until one
/// succeeds: such a copy is the only place the work is.
pub fn keep_account(work: &Copy, account: &str) -> Result<(), String> {
    std::fs::write(beside(Path::new(&work.copy), ".kept.txt"), account).map_err(|_| "The account of the work could not be written beside its copy.".to_string())
}

pub fn account_saved(work: &Copy) {
    let _ = std::fs::remove_file(beside(Path::new(&work.copy), ".kept.txt"));
}

pub fn not_saved_yet(settings: &Path, branch: &str) -> bool {
    is_dream(branch) && beside(&copy_of(settings, branch), ".kept.txt").exists()
}

/// The branch checked out in `project`, or "" when HEAD is on none.
pub fn branch_now(project: &Path) -> String {
    git(project, &["symbolic-ref", "-q", "HEAD"], QUICK).ok().and_then(|r| r.trim().strip_prefix("refs/heads/").map(String::from)).unwrap_or_default()
}

/// Where `begin` notes the branch the member stood on: in the project's own config, which git clears with the branch.
fn base_key(branch: &str) -> String {
    format!("branch.{branch}.castle-base")
}

/// The branch the member stood on when this dream's work began, or "" when unknown.
pub fn base_of(project: &Path, branch: &str) -> String {
    git(project, &["config", "--get", &base_key(branch)], QUICK).map(|b| b.trim().to_string()).unwrap_or_default()
}

/// The same as the copy keeps it, for while the branch is not in the project yet.
pub fn begun_on(copy: &Path) -> String {
    git(copy, &["config", "--get", "castle.base"], QUICK).map(|b| b.trim().to_string()).unwrap_or_default()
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
    let base = branch_now(&top);
    let made = (|| {
        // --no-hardlinks: not one file is shared with the member's own .git
        git(dreams(settings).as_path(), &quiet(&["clone", "-q", "--no-hardlinks", "--no-tags", "--single-branch", "--", &from, &to]), LONG)?;
        for remote in git(&copy, &["remote"], QUICK)?.lines().map(str::trim).filter(|r| !r.is_empty()) {
            git(&copy, &["remote", "remove", remote], QUICK)?;
        }
        git(&copy, &quiet(&["checkout", "-q", "-b", &branch]), QUICK)?;
        // where the copy began, so a later try at saving still knows there is something to bring
        git(&copy, &["update-ref", "refs/castle/base", "HEAD"], QUICK)?;
        git(&copy, &["config", "castle.base", &base], QUICK)
    })();
    if let Err(why) = made {
        let _ = std::fs::remove_dir_all(&copy);
        return Err(why);
    }
    let unsaved = !git(&top, &["status", "--porcelain"], QUICK)?.trim().is_empty();
    Ok(Copy { project: from, copy: to, branch, unsaved })
}

/// What `git add` gets wrong is looked for before it, in one walk of the copy that follows no link and leaves out what
/// git ignores, so a deep node_modules is not read:
/// - it goes through a junction: a link that leads outside the copy (or nowhere) is refused by name;
/// - it cannot hold a repository within the repository, or files in a submodule's folder: both are refused;
/// - it does not see a rename by letters' case alone where the disk takes no notice of case: those are given back,
///   (the saved name, the name on disk), for `save` to tell it.
fn look_over(copy: &Path) -> Result<Vec<(String, String)>, String> {
    let lost = |_| "The copy could not be looked through, so nothing was saved.".to_string();
    let root = copy.canonicalize().map_err(lost)?;
    let list = |args: &[&str]| git(copy, &quiet(args), LONG);
    let ignored: HashSet<String> = list(&["ls-files", "-z", "-o", "-i", "--exclude-standard", "--directory"])?.split_terminator('\0').map(|p| p.trim_end_matches('/').to_string()).collect();
    // "mode hash stage<tab>path" of every saved file
    let tracked = list(&["ls-files", "-z", "-s"])?;
    let tracked: Vec<(&str, &str)> = tracked.split_terminator('\0').filter_map(|l| l.split_once('\t')).collect();
    let own = |folder: &str| Err(format!("The brain put work in {folder}, a repository of its own or a submodule's folder, which a commit cannot hold. Nothing was saved. In the copy at {}, move what you want to keep out of that folder (a new repository: delete its .git instead), then press Try again.", copy.display()));
    let (mut folders, mut on_disk) = (vec![String::new()], HashSet::new());
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(copy.join(&folder)).map_err(lost)? {
            let entry = entry.map_err(lost)?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = if folder.is_empty() { name.clone() } else { format!("{folder}/{name}") };
            let kind = entry.file_type().map_err(lost)?;
            if name == ".git" && !folder.is_empty() && !tracked.iter().any(|(_, p)| p.starts_with(&format!("{folder}/"))) {
                return own(&folder);
            }
            if name == ".git" || (kind.is_dir() && ignored.contains(&path)) {
                continue;
            }
            on_disk.insert(path.clone());
            if kind.is_dir() {
                // a submodule's folder may be there, and empty
                if !tracked.iter().any(|(m, p)| m.starts_with("160000") && *p == path) {
                    folders.push(path);
                } else if std::fs::read_dir(entry.path()).map_err(lost)?.next().is_some() {
                    return own(&path);
                }
            } else if kind.is_symlink() {
                let under = format!("{path}/");
                // ignored counts only with nothing saved below it: git adds those changes however the folder is named
                let left_out = !tracked.iter().any(|(_, p)| p.starts_with(&under)) && (ignored.contains(&path) || run(copy, &quiet(&["check-ignore", "-q", "--", &path]), QUICK)?.ok);
                // a link the project already saved, as it was
                let saved = || tracked.iter().any(|(m, p)| m.starts_with("120000") && *p == path) && run(copy, &quiet(&["diff", "--quiet", "HEAD", "--", &path]), QUICK).is_ok_and(|r| r.ok);
                if left_out || saved() || entry.path().canonicalize().is_ok_and(|to| to.starts_with(&root)) {
                    continue;
                }
                return Err(format!("The brain left a link that leads outside its copy, or nowhere: {path}. Nothing was saved. Remove that link (not what it points to) from the copy at {}.", copy.display()));
            }
        }
    }
    let by_case: std::collections::HashMap<String, &String> = on_disk.iter().map(|p| (p.to_lowercase(), p)).collect();
    Ok(tracked.iter().filter(|(_, p)| !on_disk.contains(*p)).filter_map(|(_, p)| Some((p.to_string(), by_case.get(&p.to_lowercase())?.to_string()))).collect())
}

/// Commits what the brain left in its copy (it cannot itself) and brings the branch, and only it, into the member's
/// project. False when nothing changed.
pub fn save(work: &Copy, title: &str, brain: &str) -> Result<bool, String> {
    ours(&work.branch)?;
    let (copy, project) = (Path::new(&work.copy), Path::new(&work.project));
    // a name whose case alone changed is taken out and put in again as it is on disk, a few at a time
    let renamed = look_over(copy)?;
    for some in renamed.chunks(50) {
        let mut args = quiet(&["update-index", "--force-remove", "--"]);
        args.extend(some.iter().map(|(was, _)| was.as_str()));
        git(copy, &args, LONG)?;
    }
    for some in renamed.chunks(50) {
        // -f: it was saved although ignored, and stays so
        let mut args = quiet(&["--literal-pathspecs", "add", "-f", "--"]);
        args.extend(some.iter().map(|(_, is)| is.as_str()));
        git(copy, &args, LONG)?;
    }
    git(copy, &quiet(&["add", "-A"]), LONG)?;
    // --no-renames: asked quietly, an older git (2.46) calls a file that only moved "no difference"
    let staged = !run(copy, &quiet(&["diff", "--cached", "--no-renames", "--quiet"]), LONG)?.ok;
    if staged {
        commit(copy, project, title, brain)?;
    }
    // nothing to commit is not nothing to bring: an earlier try may have committed and got no further
    // "nothing" is said only when both could be read and are the same: anything unsure keeps the copy
    let at = |name: &str| git(copy, &["rev-parse", "-q", "--verify", name], QUICK).map_err(|_| "Castle could not tell whether anything was changed, so nothing was thrown away.".to_string());
    if !staged && at("refs/castle/base")? == at("HEAD")? {
        return Ok(false);
    }
    carry_large(copy, project)?;
    git(project, &quiet(&["fetch", "-q", "--no-tags", "--no-write-fetch-head", &work.copy, &format!("HEAD:refs/heads/{}", work.branch)]), LONG)?;
    // the branch is in the project now; without this note its base is only unknown
    let _ = git(project, &["config", &base_key(&work.branch), &begun_on(copy)], QUICK);
    Ok(true)
}

fn commit(copy: &Path, project: &Path, title: &str, brain: &str) -> Result<(), String> {
    // the member's own name as their project gives it; the message says whose work it is
    let who = |key: &str, or: &str| git(project, &["config", key], QUICK).map(|v| v.trim().to_string()).ok().filter(|v| !v.is_empty()).unwrap_or_else(|| or.into());
    let (name, email) = (format!("user.name={}", who("user.name", "MemoryCore Castle")), format!("user.email={}", who("user.email", "castle@localhost")));
    let title: String = title.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(100).collect();
    let mut args = quiet(&["-c", &name, "-c", &email, "commit", "-q", "--no-verify", "-m"]);
    let (message, by) = (if title.is_empty() { "Work in a copy".to_string() } else { title }, format!("Dream brain: {brain}"));
    args.extend([message.as_str(), "-m", by.as_str()]);
    git(copy, &args, LONG)?;
    Ok(())
}

/// Large files (Git LFS) the copy alone holds go into the project's store, each one checked against its name.
fn carry_large(copy: &Path, project: &Path) -> Result<(), String> {
    use sha2::{Digest, Sha256};
    let store = |at: &Path| git(at, &["rev-parse", "--git-common-dir"], QUICK).map(|d| at.join(d.trim()).join("lfs").join("objects"));
    let (from, to) = (store(copy)?, store(project)?);
    // real folders and files only, never a link
    let under = |dir: &Path, folders: bool| std::fs::read_dir(dir).into_iter().flatten().flatten().filter(move |e| e.file_type().is_ok_and(|k| if folders { k.is_dir() } else { k.is_file() })).map(|e| e.path()).collect::<Vec<_>>();
    for file in under(&from, true).iter().flat_map(|a| under(a, true)).flat_map(|b| under(&b, false)) {
        let Some(name) = file.file_name().and_then(|n| n.to_str()).filter(|n| n.len() == 64 && n.bytes().all(|b| b.is_ascii_hexdigit())) else { continue };
        let home = to.join(&name[..2]).join(&name[2..4]);
        if home.join(name).exists() {
            continue;
        }
        let failed = |_| "A large file (Git LFS) could not be brought into your project. Look at the free space on its drive.".to_string();
        let mut sum = Sha256::new();
        std::fs::File::open(&file).and_then(|mut f| std::io::copy(&mut f, &mut sum)).map_err(failed)?;
        if sum.finalize().iter().map(|b| format!("{b:02x}")).collect::<String>() != name {
            continue;
        }
        let half = home.join(format!("{name}.castle"));
        std::fs::create_dir_all(&home).and_then(|_| std::fs::copy(&file, &half)).and_then(|_| std::fs::rename(&half, home.join(name))).map_err(failed)?;
    }
    Ok(())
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

/// What git said it would not write over, at most six names: the indented lines of its complaint, or its `Entry 'x'`.
fn named(why: &str) -> String {
    let lines = why.lines().filter_map(|l| l.strip_prefix('\t').or_else(|| l.split_once("Entry '")?.1.split_once('\'').map(|(name, _)| name)));
    lines.take(6).collect::<Vec<_>>().join(", ")
}

/// One path the merge writes: the old commit's content and the merge's (None where that side has no file), and what
/// stood on disk just before.
struct Write {
    path: String,
    old: Option<String>,
    new: Option<String>,
    before: Option<Stamp>,
}

/// Enough to tell whether a path was written since: (a folder, its length, when).
type Stamp = (bool, u64, Option<std::time::SystemTime>);

fn stamp(at: &Path) -> Option<Stamp> {
    at.symlink_metadata().ok().map(|m| (m.is_dir(), m.len(), m.modified().ok()))
}

fn writes(top: &Path, head: &str, tree: &str) -> Result<Vec<Write>, String> {
    let out = git(top, &["diff-tree", "-r", "-z", "--no-renames", head, tree], LONG)?;
    let mut parts = out.split_terminator('\0');
    let mut all = Vec::new();
    while let (Some(sides), Some(path)) = (parts.next(), parts.next()) {
        // ":oldmode newmode oldid newid letter"; a submodule's line is no file of ours
        let sides: Vec<&str> = sides.trim_start_matches(':').split(' ').collect();
        let &[was, is, old, new, _] = sides.as_slice() else { return Err("git's list of what the merge changes could not be read.".into()) };
        if was != "160000" && is != "160000" {
            let file = |mode: &str, id: &str| (mode != "000000").then(|| id.to_string());
            all.push(Write { path: path.into(), old: file(was, old), new: file(is, new), before: stamp(&top.join(path)) });
        }
    }
    Ok(all)
}

/// After a merge that failed part way: each file git wrote goes back to the old commit, and only when it holds the
/// merge's own content or is gone. One that holds anything else (saved meanwhile, or half written) is left and named.
/// Nothing that was not written is looked at twice, so an edit git was told to overlook stays. Returns how many were
/// put back, and what was left.
fn undo(top: &Path, head: &str, tree: &str, writes: &[Write], new_folders: &[String]) -> (usize, Vec<String>) {
    // a commit made meanwhile is never taken back
    if !git(top, &["rev-parse", "HEAD"], QUICK).is_ok_and(|now| now.trim() == head) {
        return (0, vec!["your branch (its commit changed while Merge ran)".into()]);
    }
    let index_is = |commit: &str| run(top, &quiet(&["diff", "--cached", "--no-renames", "--quiet", commit]), LONG).is_ok_and(|r| r.ok);
    // git got as far as writing its index, and no further
    if !index_is(head) && index_is(tree) {
        let _ = run(top, &quiet(&["reset", "-q", head]), LONG);
    }
    let (mut put, mut left) = (0, Vec::new());
    let twin = |path: &str| writes.iter().find(|w| w.path != path && w.path.to_lowercase() == path.to_lowercase());
    // what the merge added goes first, so that a file it made into a folder can come back
    for adding in [true, false] {
        for w in writes.iter().filter(|w| w.old.is_none() == adding) {
            let at = top.join(&w.path);
            let now = stamp(&at);
            if now == w.before || now.is_some_and(|n| n.0) {
                continue;
            }
            let holds = now.and_then(|_| git(top, &["hash-object", "--", &w.path], LONG).ok()).map(|id| id.trim().to_string());
            let back = if adding {
                // a rename by letters' case alone is mended from its other name
                if now.is_none() || (w.before.is_some_and(|b| !b.0) && twin(&w.path).is_some()) {
                    continue;
                }
                holds == w.new && std::fs::remove_file(&at).is_ok()
            } else {
                if holds == w.old {
                    continue;
                }
                let merged = now.is_none() || holds == w.new || twin(&w.path).is_some_and(|t| holds == t.new);
                merged && run(top, &quiet(&["--literal-pathspecs", "checkout", "-q", head, "--", &w.path]), LONG).is_ok_and(|r| r.ok)
            };
            if back { put += 1 } else { left.push(w.path.clone()) }
        }
        if adding {
            // the folders made for them, the deepest first, while they are empty
            for folder in new_folders.iter().rev() {
                let _ = std::fs::remove_dir(top.join(folder));
            }
        }
    }
    (put, left)
}

/// The one thing git's own merge does not guard: where it adds a file and a folder on the way is a link or junction
/// of the member's, it writes through it, out of the project. A symlink the project saved is replaced, not followed.
fn through_links(top: &Path, head: &str, writes: &[Write]) -> Result<Vec<String>, String> {
    let mut links: Vec<String> = Vec::new();
    for path in writes.iter().filter(|w| w.old.is_none()).map(|w| &w.path) {
        let link = path.match_indices('/').map(|(end, _)| &path[..end]).find(|part| top.join(part).symlink_metadata().is_ok_and(|m| m.is_symlink()));
        let Some(link) = link.filter(|l| links.len() < 6 && !links.iter().any(|known| known == l)) else { continue };
        if !git(top, &["--literal-pathspecs", "ls-tree", "--full-tree", head, "--", link], QUICK)?.starts_with("120000") {
            links.push(link.into());
        }
    }
    Ok(links)
}

/// Merges the branch into the one the member stands on, by their own press. `into` is the branch their press was
/// meant for: when it is given and they stand elsewhere or on no branch, nothing is touched. Refused too while they
/// have unsaved work or when the two clash.
pub fn merge(project: &Path, branch: &str, into: Option<&str>) -> Result<(), String> {
    merge_within(project, branch, into, LONG, &|| {})
}

/// `merge`, with git's time limit and what happens between the check and the merge in a test's hands.
fn merge_within(project: &Path, branch: &str, into: Option<&str>, limit: Duration, between: &dyn Fn()) -> Result<(), String> {
    ours(branch)?;
    if !there(project, branch) {
        return Err("That branch is not here any more.".into());
    }
    if let Some(meant) = into {
        let on = branch_now(project);
        if on.is_empty() {
            return Err("Your project is not on a branch (a detached HEAD). Check out the branch you want the work in, then merge.".into());
        }
        if meant != on {
            return Err(format!("Your project is on {on} now, not {meant}. Nothing was merged. Check out {meant} again, or look once more and merge into {on}."));
        }
    }
    if !git(project, &["status", "--porcelain"], QUICK)?.trim().is_empty() {
        return Err("You have unsaved changes in this project. Commit them first, then merge.".into());
    }
    let at = |name: &str| git(project, &["rev-parse", "--verify", "-q", name], QUICK).map(|c| c.trim().to_string());
    let (head, theirs) = (at("HEAD")?, at(&format!("refs/heads/{branch}^{{commit}}"))?);
    if run(project, &["merge-base", "--is-ancestor", &theirs, &head], QUICK)?.ok {
        return Ok(());
    }
    // tried in git's own memory first: the member's files are not touched
    let tried = run(project, &["merge-tree", "--write-tree", "--name-only", "--no-messages", &head, &theirs], LONG)?;
    if !tried.ok {
        let files: Vec<&str> = tried.stdout.lines().skip(1).map(str::trim).filter(|l| !l.is_empty()).take(6).collect();
        return Err(if files.is_empty() { "This git could not try the merge first, so nothing was merged.".into() } else { format!("It clashes with your own changes in {}. Nothing was merged.", files.join(", ")) });
    }
    let tree = tried.stdout.lines().next().unwrap_or("").trim().to_string();
    // names from git are from the top of the repository, which the project may be a folder of
    let top = PathBuf::from(top_of(project)?);
    let writes = writes(&top, &head, &tree)?;
    let links = through_links(&top, &head, &writes)?;
    if !links.is_empty() {
        return Err(format!("A link in this project leads elsewhere, and the merge would write through it: {}. Nothing was merged. Put a real folder there, then merge.", links.join(", ")));
    }
    // the merge commit is made without touching a file; the one step that writes is then git's own fast-forward,
    // which keeps ignored files and edits it was told to overlook, and refuses if anything changed meanwhile
    let commit = git(project, &quiet(&["commit-tree", &tree, "-p", &head, "-p", &theirs, "-m", &format!("Merge {branch}")]), QUICK)?.trim().to_string();
    let lock = top.join(git(&top, &["rev-parse", "--git-path", "index.lock"], QUICK)?.trim());
    let locked = lock.exists();
    let mut new_folders: Vec<String> = writes.iter().filter(|w| w.old.is_none()).flat_map(|w| w.path.match_indices('/').map(|(end, _)| w.path[..end].to_string())).filter(|f| !top.join(f).is_dir()).collect();
    new_folders.sort();
    new_folders.dedup();
    between();
    let forward = ["-c", "core.quotepath=false", "merge", "-q", "--ff-only", "--no-squash", "--no-autostash", "--no-overwrite-ignore", &commit];
    let Err(why) = git(project, &quiet(&forward), limit) else {
        return if at("HEAD")? == commit { Ok(()) } else { Err("git did not move your branch to the merge. Look at `git status` before anything else.".into()) };
    };
    // stopped at the limit, the whole of git has ended (git.rs): a lock it left is nobody's
    if why == crate::git::TOO_LONG && !locked {
        let _ = std::fs::remove_file(&lock);
    }
    if at("HEAD")? == commit {
        return Err(format!("{why}\nThe merge went through all the same. Look at `git status`."));
    }
    let names = named(&why);
    // an edit git finds only now is one `git status` did not show: it was told to overlook that file
    let look = if why.contains("local changes") { " git was told to overlook it: `git update-index --no-assume-unchanged` and its name first." } else { "" };
    let refusal = format!("Merging would write over what you have in this project: {names}. Nothing was merged. Move or rename it, or commit it, then merge.{look}");
    // git's own words for having stopped before it wrote anything: then nothing here is touched either
    if !names.is_empty() && why.lines().any(|l| l == "Aborting" || l.ends_with("Cannot merge.")) {
        return Err(refusal);
    }
    let (put, left) = undo(&top, &head, &tree, &writes, &new_folders);
    Err(if left.is_empty() {
        format!("{why}\nNothing was merged: your project is as it was.")
    } else {
        let short = &head[..head.len().min(10)];
        format!("{why}\nThe merge failed half way ({put} put back) and your project is not back as it was. Left as they are, because they could not be put back or hold something new: {}. Its last commit before was {short}. Look at them first: `git reset --hard {short}` brings everything back, but loses edits you have not committed, and ones you told git to overlook, so copy those files elsewhere before.", left.iter().take(6).cloned().collect::<Vec<_>>().join(", "))
    })
}

/// Forgets the branch and the copy, by the member's own press.
pub fn drop_dream(settings: &Path, project: &Path, branch: &str) -> Result<(), String> {
    ours(branch)?;
    // the copy first: when it cannot go, nothing has changed
    forget_copy(settings, branch)?;
    if there(project, branch) {
        git(project, &["branch", "-q", "-D", branch], QUICK)?;
    }
    Ok(())
}

/// Clears what a quit or a crash left in Castle's own dreams folder: a copy (and the answer file beside it) under a
/// dream's name that is not in `used` (folder names) and holds no finished work still to be saved, and what a deletion
/// set aside and could not finish. Never a branch.
pub fn sweep(settings: &Path, used: &HashSet<String>) {
    for entry in std::fs::read_dir(dreams(settings)).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(kind) = entry.file_type() else { continue };
        let (folder, aside) = match (name.strip_suffix(".answer.txt"), name.strip_suffix(".gone")) {
            (Some(folder), _) if kind.is_file() => (folder, false),
            (_, Some(folder)) if kind.is_dir() => (folder, true),
            (None, None) if kind.is_dir() => (name.as_str(), false),
            _ => continue,
        };
        // dream_<brain>_<day>-<words>, as `begin` names them
        let branch = folder.replacen('_', "/", 2);
        let dated = branch.rsplit('/').next().and_then(|n| n.split_once('-')).is_some_and(|(day, _)| day.len() == 8 && day.bytes().all(|b| b.is_ascii_digit()));
        if !is_dream(&branch) || !dated {
            continue;
        }
        if aside {
            let _ = delete(&entry.path());
        } else if !used.contains(folder) && !not_saved_yet(settings, &branch) {
            let _ = forget_copy(settings, &branch);
        }
    }
}

/// Deletes the copy alone (after a merge): only ever a folder of this branch's name inside Castle's own dreams.
pub fn forget_copy(settings: &Path, branch: &str) -> Result<(), String> {
    ours(branch)?;
    let copy = copy_of(settings, branch);
    let aside = beside(&copy, ".gone");
    if copy.exists() {
        // renamed aside first: a file held open refuses that, and then nothing at all has changed. Half a copy left
        // under its own name would be saved as if the brain had deleted the rest.
        let _ = delete(&aside);
        std::fs::rename(&copy, &aside).map_err(|_| "The copy could not be deleted. Close what still has it open.".to_string())?;
    }
    let _ = std::fs::remove_file(beside(&copy, ".answer.txt"));
    let _ = std::fs::remove_file(beside(&copy, ".kept.txt"));
    // what will not go now is cleared later
    let _ = delete(&aside);
    Ok(())
}

fn delete(copy: &Path) -> std::io::Result<()> {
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
    // a .git that became a link is not gone into
    if copy.join(".git").symlink_metadata().is_ok_and(|m| m.is_dir()) {
        open(&copy.join(".git"));
    }
    std::fs::remove_dir_all(copy)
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
            assert!(merge(Path::new("."), bad, None).is_err() && drop_dream(Path::new("."), Path::new("."), bad).is_err() && changes(Path::new("."), bad).is_err());
        }
    }

    #[test]
    fn work_that_only_moves_a_file_is_work() {
        let root = std::env::temp_dir().join(format!("castle-dream-move-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let project = root.join("shop");
        std::fs::create_dir_all(&project).unwrap();
        if run(&project, &["--version"], QUICK).is_err() {
            return; // no git on this computer
        }
        std::fs::write(project.join("prices.js"), "one\ntwo\n").unwrap();
        for args in [&["init", "-q"][..], &["config", "user.name", "Sam"], &["config", "user.email", "sam@example.com"], &["config", "commit.gpgsign", "false"], &["add", "-A"], &["commit", "-q", "-m", "first"]] {
            git(&project, args, QUICK).unwrap();
        }
        let work = begin(&root.join("settings"), &project, "codex", "Move the prices", "20261225").unwrap();
        let copy = PathBuf::from(&work.copy);
        std::fs::rename(copy.join("prices.js"), copy.join("costs.js")).unwrap();
        assert!(save(&work, "Move the prices", "Codex").unwrap(), "a move is never thrown away as nothing");
        assert_eq!(git(&project, &["ls-tree", "-r", "--name-only", &work.branch], QUICK).unwrap().trim(), "costs.js");
        let _ = std::fs::remove_dir_all(&root);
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

        assert!(merge(&project, &work.branch, None).unwrap_err().contains("unsaved"));
        g(&["add", "-A"]);
        g(&["commit", "-q", "-m", "notes"]);
        merge(&project, &work.branch, None).unwrap();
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
        assert!(merge(&project, &other.branch, None).unwrap_err().contains("prices.js"));
        assert_eq!((g(&["rev-parse", "HEAD"]), std::fs::read_to_string(project.join("prices.js")).unwrap()), (head, "one\nMINE\nthree\n".to_string()));

        drop_dream(&settings, &project, &other.branch).unwrap();
        assert!(!there(&project, &other.branch) && !Path::new(&other.copy).exists() && there(&project, &work.branch));
        forget_copy(&settings, &work.branch).unwrap();
        assert!(!copy.exists() && there(&project, "main"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A throwaway project with one commit on main, or None where there is no git.
    fn made(tag: &str) -> Option<(PathBuf, PathBuf)> {
        let root = std::env::temp_dir().join(format!("castle-dream-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let project = root.join("shop");
        std::fs::create_dir_all(&project).unwrap();
        if run(&project, &["--version"], QUICK).is_err() {
            return None;
        }
        g(&project, &["init", "-q"]);
        g(&project, &["symbolic-ref", "HEAD", "refs/heads/main"]);
        for (k, v) in [("user.name", "Sam"), ("user.email", "sam@example.com"), ("commit.gpgsign", "false"), ("core.autocrlf", "false")] {
            g(&project, &["config", k, v]);
        }
        Some((root, project))
    }

    fn g(at: &Path, args: &[&str]) -> String {
        git(at, args, QUICK).unwrap()
    }

    fn put(at: &Path, name: &str, text: &str) {
        let file = at.join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }

    fn read(at: &Path, name: &str) -> String {
        std::fs::read_to_string(at.join(name)).unwrap()
    }

    fn commit_all(at: &Path) {
        g(at, &["add", "-A"]);
        g(at, &["commit", "-q", "--allow-empty", "-m", "more"]);
    }

    /// A dream's branch that adds these files (ignored or not), made beside the member's main.
    fn branch_adding(project: &Path, branch: &str, files: &[&str]) {
        g(project, &["checkout", "-q", "-b", branch]);
        for name in files {
            put(project, name, "THEIRS");
            g(project, &["add", "-f", "--", name]);
        }
        g(project, &["commit", "-q", "-m", "theirs"]);
        g(project, &["checkout", "-q", "main"]);
    }

    /// A junction on Windows (no admin needed), a symlink elsewhere.
    fn link_dir(link: &Path, to: &Path) {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let done = std::process::Command::new("cmd").raw_arg(format!("/c mklink /J \"{}\" \"{}\"", link.display(), to.display())).output().unwrap();
            assert!(done.status.success(), "{done:?}");
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink(to, link).unwrap();
    }

    #[test]
    fn a_merge_never_writes_over_what_git_ignores() {
        let Some((root, project)) = made("ignored") else { return };
        put(&project, ".gitignore", ".env\n.ENV\nlogs/\n/build\n*.local\nout\n");
        put(&project, "a.txt", "a");
        commit_all(&project);
        let refused = |branch: &str, files: &[&str], mine: &[&str], named: &str| {
            branch_adding(&project, branch, files);
            // switching back took the branch's files away again; the member's own come after
            for name in mine {
                put(&project, name, "MINE");
            }
            let head = g(&project, &["rev-parse", "HEAD"]);
            let why = merge(&project, branch, None).unwrap_err();
            assert!(why.contains(named) && why.contains("Nothing was merged"), "{branch}: {why}");
            assert_eq!(g(&project, &["rev-parse", "HEAD"]), head);
            for name in mine {
                assert_eq!(read(&project, name), "MINE", "{branch}");
                std::fs::remove_file(project.join(name)).unwrap();
            }
        };
        refused("dream/codex/env", &[".env"], &[".env"], ".env");
        refused("dream/codex/names", &["my notes é.local"], &["my notes é.local"], "my notes é.local");
        refused("dream/codex/folder", &["logs"], &["logs/today.txt"], "logs");
        refused("dream/codex/file", &["build/x.js"], &["build"], "build");
        if cfg!(windows) {
            refused("dream/codex/case", &["keys.local"], &["KEYS.local"], "keys.local");
        }
        // a link where the merge wants a folder: never written through
        let outside = root.join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::create_dir_all(&project.join("logs")).unwrap();
        link_dir(&project.join("out"), &outside);
        branch_adding_in_a_clone(&root, &project, "dream/codex/link", "out/new.txt");
        assert!(merge(&project, "dream/codex/link", None).unwrap_err().contains("out"));
        assert!(!outside.join("new.txt").exists());

        // the project opened at a folder inside the repository: the names are from the top
        put(&project, "web/page.js", "p");
        commit_all(&project);
        branch_adding(&project, "dream/codex/sub", &["web/.env"]);
        put(&project, "web/.env", "MINE");
        assert!(merge(&project.join("web"), "dream/codex/sub", None).unwrap_err().contains("web/.env"));
        assert_eq!(read(&project, "web/.env"), "MINE");

        // what the merge itself replaces or renames is no obstacle
        put(&project, "lib", "a file the branch turns into a folder");
        put(&project, "Readme.md", "read me, long enough to be one and the same file\n");
        commit_all(&project);
        g(&project, &["checkout", "-q", "-b", "dream/codex/turn"]);
        g(&project, &["rm", "-q", "lib"]);
        put(&project, "lib/x.js", "x");
        g(&project, &["mv", "-f", "Readme.md", "README.md"]);
        commit_all(&project);
        g(&project, &["checkout", "-q", "main"]);
        merge(&project, "dream/codex/turn", None).unwrap();
        assert_eq!(read(&project, "lib/x.js"), "x");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// For a path the member's folder has something else at: the branch is made in a clone and fetched.
    fn branch_adding_in_a_clone(root: &Path, project: &Path, branch: &str, file: &str) {
        let other = root.join("other");
        g(root, &["clone", "-q", &project.display().to_string(), &other.display().to_string()]);
        g(&other, &["config", "user.name", "o"]);
        g(&other, &["config", "user.email", "o@o"]);
        g(&other, &["checkout", "-q", "-b", branch]);
        put(&other, file, "THEIRS");
        g(&other, &["add", "-f", "--", file]);
        g(&other, &["commit", "-q", "-m", "theirs"]);
        g(project, &["fetch", "-q", &other.display().to_string(), &format!("{branch}:{branch}")]);
        std::fs::remove_dir_all(&other).ok();
    }

    #[test]
    fn an_edit_git_was_told_to_overlook_is_never_merged_over() {
        let Some((root, project)) = made("overlooked") else { return };
        put(&project, "a.conf", "shared\n");
        commit_all(&project);
        g(&project, &["checkout", "-q", "-b", "dream/codex/conf"]);
        put(&project, "a.conf", "THEIRS\n");
        commit_all(&project);
        g(&project, &["checkout", "-q", "main"]);
        g(&project, &["update-index", "--assume-unchanged", "a.conf"]);
        put(&project, "a.conf", "MINE\n");
        let head = g(&project, &["rev-parse", "HEAD"]);
        let why = merge(&project, "dream/codex/conf", None).unwrap_err();
        assert!(why.contains("a.conf") && why.contains("Nothing was merged"), "{why}");
        assert_eq!((g(&project, &["rev-parse", "HEAD"]), read(&project, "a.conf")), (head.clone(), "MINE\n".into()));
        // without the edit it is a merge commit of the two, and a second press changes nothing
        g(&project, &["update-index", "--no-assume-unchanged", "a.conf"]);
        put(&project, "a.conf", "shared\n");
        merge(&project, "dream/codex/conf", None).unwrap();
        assert_eq!(g(&project, &["log", "-1", "--format=%P %s"]).trim(), format!("{} {} Merge dream/codex/conf", head.trim(), g(&project, &["rev-parse", "dream/codex/conf"]).trim()));
        let merged = g(&project, &["rev-parse", "HEAD"]);
        merge(&project, "dream/codex/conf", None).unwrap();
        assert_eq!(g(&project, &["rev-parse", "HEAD"]), merged);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Main with `files`, and a dream's branch that writes `theirs`.
    fn two(tag: &str, files: &[(&str, &str)], theirs: &[(&str, &str)]) -> Option<(PathBuf, PathBuf, String)> {
        let (root, project) = made(tag)?;
        for (name, text) in files {
            put(&project, name, text);
        }
        commit_all(&project);
        let head = g(&project, &["rev-parse", "HEAD"]);
        g(&project, &["checkout", "-q", "-b", "dream/codex/x"]);
        for (name, text) in theirs {
            put(&project, name, text);
        }
        commit_all(&project);
        g(&project, &["checkout", "-q", "main"]);
        Some((root, project, head))
    }

    fn slow_filter(project: &Path, smudge: &str) {
        g(project, &["config", "filter.boom.clean", "cat"]);
        g(project, &["config", "filter.boom.smudge", smudge]);
        g(project, &["config", "filter.boom.required", "true"]);
    }

    fn overlook(project: &Path, name: &str) {
        put(project, name, "MINE\n");
        g(project, &["update-index", "--assume-unchanged", name]);
    }

    fn changed(project: &Path) -> String {
        g(project, &["status", "--porcelain", "--untracked-files=all"])
    }

    // a required filter that cannot write the new content, as with a large file that never came
    const NO_NEW: &str = "c=$(cat); case \"$c\" in *NEW*) exit 1;; esac; printf '%s\\n' \"$c\"";

    #[test]
    fn a_merge_that_fails_halfway_leaves_the_project_as_it_was() {
        let Some((root, project, head)) = two("halfway", &[(".gitignore", ".env\n"), (".gitattributes", "*.bin filter=boom\n"), ("x.bin", "old\n"), ("local.conf", "shared\n")], &[("0new/deep/first.txt", "new"), ("x.bin", "NEW\n")]) else { return };
        put(&project, ".env", "SECRET");
        overlook(&project, "local.conf");
        slow_filter(&project, NO_NEW);
        let why = merge(&project, "dream/codex/x", None).unwrap_err();
        assert!(why.contains("as it was"), "{why}");
        assert_eq!((g(&project, &["rev-parse", "HEAD"]), changed(&project)), (head.clone(), String::new()), "{why}");
        assert!(!project.join("0new").exists());
        assert_eq!((read(&project, "x.bin"), read(&project, ".env"), read(&project, "local.conf")), ("old\n".into(), "SECRET".into(), "MINE\n".into()));

        // a merge of the member's own, not committed yet, is left alone
        g(&project, &["merge", "-q", "-s", "ours", "--no-commit", "--no-ff", "dream/codex/x"]);
        let why = merge(&project, "dream/codex/x", None).unwrap_err();
        assert!(why.contains("Nothing was merged") && project.join(".git/MERGE_HEAD").exists(), "{why}");
        g(&project, &["merge", "--abort"]);

        // one that cannot be undone says so, where it was, and what the way back would cost
        g(&project, &["config", "filter.boom.smudge", "exit 1"]);
        let why = merge(&project, "dream/codex/x", None).unwrap_err();
        assert!(why.contains("not back as it was") && why.contains(&head[..10]) && why.contains("x.bin") && why.contains("copy those files"), "{why}");
        assert_eq!((read(&project, ".env"), read(&project, "local.conf")), ("SECRET".into(), "MINE\n".into()));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_branch_that_cannot_be_moved_after_the_files_were_written_is_undone() {
        // files into folders and folders into files, so both ways round are mended
        let Some((root, project, head)) = two("reflock", &[("a.txt", "a\n"), ("lib", "file\n"), ("d/y.txt", "y\n"), ("local.conf", "shared\n")], &[("a.txt", "A2\n")]) else { return };
        g(&project, &["checkout", "-q", "dream/codex/x"]);
        g(&project, &["rm", "-q", "-r", "lib", "d"]);
        put(&project, "lib/x.js", "x");
        put(&project, "d", "now a file");
        commit_all(&project);
        g(&project, &["checkout", "-q", "main"]);
        overlook(&project, "local.conf");
        put(&project, ".git/refs/heads/main.lock", "");
        let why = merge(&project, "dream/codex/x", None).unwrap_err();
        assert!(why.contains("as it was"), "{why}");
        assert_eq!((g(&project, &["rev-parse", "HEAD"]), changed(&project)), (head, String::new()), "{why}");
        assert_eq!((read(&project, "lib"), read(&project, "d/y.txt"), read(&project, "local.conf")), ("file\n".into(), "y\n".into(), "MINE\n".into()));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(windows)]
    #[test]
    fn a_file_held_open_stops_the_merge_and_an_overlooked_edit_elsewhere_stays() {
        use std::os::windows::fs::OpenOptionsExt;
        let Some((root, project, head)) = two("held", &[("a.txt", "a\n"), ("m.txt", "m\n"), ("over.conf", "shared\n")], &[("a.txt", "A2\n"), ("b/new.txt", "n\n"), ("m.txt", "M2\n")]) else { return };
        overlook(&project, "over.conf");
        // others may read it, none may delete it
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(project.join("m.txt")).unwrap();
        let why = merge(&project, "dream/codex/x", None).unwrap_err();
        drop(held);
        assert!(why.contains("as it was"), "{why}");
        assert_eq!((g(&project, &["rev-parse", "HEAD"]), changed(&project)), (head, String::new()), "{why}");
        assert_eq!((read(&project, "a.txt"), read(&project, "over.conf"), project.join("b").exists()), ("a\n".into(), "MINE\n".into(), false));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn what_the_member_saves_while_merge_runs_is_theirs() {
        let Some((root, project, head)) = two("meanwhile", &[("a.txt", "a\n")], &[("a.txt", "A2\n"), ("new.txt", "n\n")]) else { return };
        // saved between the check and the merge: git refuses and nothing is touched
        let why = merge_within(&project, "dream/codex/x", None, LONG, &|| {
            put(&project, "a.txt", "MY EDIT\n");
            put(&project, "new.txt", "MY NEW FILE\n");
        })
        .unwrap_err();
        assert!(why.contains("Nothing was merged") && why.contains("new.txt"), "{why}");
        assert_eq!((g(&project, &["rev-parse", "HEAD"]), read(&project, "a.txt"), read(&project, "new.txt")), (head, "MY EDIT\n".into(), "MY NEW FILE\n".into()));
        let _ = std::fs::remove_dir_all(&root);

        // saved while git was part way through a merge that then fails
        let Some((root, project, _)) = two("during", &[(".gitattributes", "*.bin filter=boom\n"), ("a.txt", "a\n"), ("z.bin", "old\n")], &[("a.txt", "A2\n"), ("z.bin", "NEW\n")]) else { return };
        slow_filter(&project, "c=$(cat); case \"$c\" in *NEW*) sleep 4; exit 1;; esac; printf '%s\\n' \"$c\"");
        let at = project.join("a.txt");
        let member = std::thread::spawn(move || {
            // as soon as git has written it
            for _ in 0..600 {
                if std::fs::read_to_string(&at).is_ok_and(|t| t == "A2\n") {
                    std::fs::write(&at, "MY EDIT DURING\n").unwrap();
                    return;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
        });
        let why = merge(&project, "dream/codex/x", None).unwrap_err();
        member.join().unwrap();
        assert!(why.contains("not back as it was") && why.contains("a.txt"), "{why}");
        assert_eq!((read(&project, "a.txt"), read(&project, "z.bin")), ("MY EDIT DURING\n".into(), "old\n".into()));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_merge_stopped_at_its_time_limit_stays_stopped() {
        let Some((root, project, head)) = two("limit", &[(".gitattributes", "*.bin filter=boom\n"), ("a.txt", "a\n")], &[("a.txt", "A2\n"), ("z.bin", "NEW\n")]) else { return };
        slow_filter(&project, "sleep 8; cat");
        let why = merge_within(&project, "dream/codex/x", None, Duration::from_secs(3), &|| {}).unwrap_err();
        assert!(why.starts_with(crate::git::TOO_LONG), "{why}");
        std::thread::sleep(Duration::from_secs(8));
        assert_eq!((g(&project, &["rev-parse", "HEAD"]), read(&project, "a.txt")), (head, "a\n".into()), "{why}");
        assert!(!project.join(".git/index.lock").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn large_files_the_copy_alone_has_come_home_with_its_branch() {
        let Some((root, project)) = made("lfs") else { return };
        put(&project, "a.txt", "a");
        commit_all(&project);
        let work = begin(&root.join("settings"), &project, "codex", "big", "20261225").unwrap();
        let copy = PathBuf::from(&work.copy);
        let store = |id: &str, text: &str| put(&copy, &format!(".git/lfs/objects/{}/{}/{id}", &id[..2], &id[2..4]), text);
        let good = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
        let bad = "ab".repeat(32);
        store(good, "hello");
        store(&bad, "not what its name says");
        put(&copy, "b.txt", "b");
        assert!(save(&work, "big", "Codex").unwrap());
        assert_eq!(read(&project, &format!(".git/lfs/objects/2c/f2/{good}")), "hello");
        assert!(!project.join(format!(".git/lfs/objects/ab/ab/{bad}")).exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn nothing_from_outside_the_copy_is_ever_committed_through_a_link() {
        let Some((root, project)) = made("links") else { return };
        put(&project, ".gitignore", "node_modules\nvendor/\n");
        put(&project, "src/a.js", "a");
        put(&project, "vendor/kept.js", "kept");
        g(&project, &["add", "-A"]);
        g(&project, &["add", "-f", "vendor/kept.js"]);
        g(&project, &["commit", "-q", "-m", "first"]);
        let outside = root.join("outside");
        put(&outside, "secret.txt", "SECRET");
        put(&outside, "kept.js", "SECRET");
        put(&outside, "a.js", "SECRET");
        let work = begin(&root.join("settings"), &project, "codex", "links", "20261225").unwrap();
        let copy = PathBuf::from(&work.copy);
        let unlink = |name: &str| if cfg!(windows) { std::fs::remove_dir(copy.join(name)).unwrap() } else { std::fs::remove_file(copy.join(name)).unwrap() };
        let refused = |name: &str| {
            let why = save(&work, "t", "Codex").unwrap_err();
            assert!(why.contains(name) && why.contains("outside"), "{name}: {why}");
            assert_eq!(g(&copy, &["diff", "--cached", "--name-only"]), "", "{name}");
            assert!(!there(&project, &work.branch));
        };
        link_dir(&copy.join("src/out"), &outside);
        refused("src/out");
        unlink("src/out");
        // a saved folder turned into a link, ignored by name or not
        for (folder, file) in [("src", "src/a.js"), ("vendor", "vendor/kept.js")] {
            std::fs::remove_dir_all(copy.join(folder)).unwrap();
            link_dir(&copy.join(folder), &outside);
            refused(folder);
            unlink(folder);
            put(&copy, file, &read(&project, file));
        }
        link_dir(&copy.join("gone"), &root.join("never-there"));
        refused("gone");
        unlink("gone");
        // ignored links, and links that stay inside, are no obstacle
        put(&copy, "node_modules/pkg/index.js", "p");
        link_dir(&copy.join("node_modules/pkg/deep"), &outside);
        link_dir(&copy.join("within"), &copy.join("src"));
        put(&copy, "src/b.js", "b");
        assert!(save(&work, "t", "Codex").unwrap());
        let files = g(&project, &["ls-tree", "-r", "--name-only", &work.branch]);
        assert!(files.contains("src/b.js") && !files.contains("secret") && !files.contains("node_modules"), "{files}");
        forget_copy(&root.join("settings"), &work.branch).unwrap();
        assert_eq!(read(&outside, "secret.txt"), "SECRET", "deleting the copy never goes through a link");

        // the whole of node_modules as one link, as package managers make them
        let next = begin(&root.join("settings"), &project, "codex", "more", "20261225").unwrap();
        link_dir(&PathBuf::from(&next.copy).join("node_modules"), &outside);
        put(Path::new(&next.copy), "c.js", "c");
        assert!(save(&next, "t", "Codex").unwrap());
        assert!(!g(&project, &["ls-tree", "-r", "--name-only", &next.branch]).contains("node_modules"));
        forget_copy(&root.join("settings"), &next.branch).unwrap();
        assert_eq!(read(&outside, "secret.txt"), "SECRET");

        // a symlink the project saved long ago is its own business, until it is changed
        put(&project, "far", "../../elsewhere");
        let blob = g(&project, &["hash-object", "-w", "far"]);
        g(&project, &["update-index", "--add", "--cacheinfo", &format!("120000,{},far", blob.trim())]);
        g(&project, &["commit", "-q", "-m", "a link"]);
        std::fs::remove_file(project.join("far")).unwrap();
        let last = begin(&root.join("settings"), &project, "codex", "old link", "20261225").unwrap();
        let copy = PathBuf::from(&last.copy);
        std::fs::remove_file(copy.join("far")).unwrap();
        #[cfg(windows)]
        let linked = std::os::windows::fs::symlink_file("..\\..\\elsewhere", copy.join("far")).is_ok();
        #[cfg(unix)]
        let linked = std::os::unix::fs::symlink("../../elsewhere", copy.join("far")).is_ok();
        if linked {
            g(&copy, &["config", "core.symlinks", "true"]);
            put(&copy, "d.js", "d");
            assert!(save(&last, "t", "Codex").unwrap());
        } else {
            eprintln!("this computer makes no symlinks without rights: the tracked link was not tried");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn what_cannot_be_told_is_unsaved_never_nothing() {
        let Some((root, project)) = made("unsure") else { return };
        put(&project, "a.txt", "a");
        commit_all(&project);
        let work = begin(&root.join("settings"), &project, "codex", "unsure", "20261225").unwrap();
        let copy = PathBuf::from(&work.copy);
        put(&copy, ".git/refs/castle/base", "");
        assert!(save(&work, "t", "Codex").is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(windows)]
    #[test]
    fn a_copy_that_cannot_be_deleted_whole_is_not_touched() {
        use std::os::windows::fs::OpenOptionsExt;
        let Some((root, project)) = made("held-copy") else { return };
        put(&project, "a.txt", "a");
        put(&project, "z.txt", "z");
        commit_all(&project);
        let settings = root.join("settings");
        let work = begin(&settings, &project, "codex", "held", "20261225").unwrap();
        let copy = PathBuf::from(&work.copy);
        keep_account(&work, "done").unwrap();
        let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(copy.join("z.txt")).unwrap();
        assert!(drop_dream(&settings, &project, &work.branch).unwrap_err().contains("Close"));
        assert!(copy.join("a.txt").exists() && copy.join(".git/HEAD").exists() && not_saved_yet(&settings, &work.branch));
        drop(held);
        drop_dream(&settings, &project, &work.branch).unwrap();
        assert_eq!(std::fs::read_dir(dreams(&settings)).unwrap().count(), 0);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn copies_left_behind_are_cleared_and_nothing_else() {
        let Some((root, project)) = made("sweep") else { return };
        put(&project, "a.txt", "a");
        commit_all(&project);
        let settings = root.join("settings");
        let begun = |task: &str| begin(&settings, &project, "codex", task, "20261225").unwrap();
        let (left, used, kept) = (begun("left"), begun("used"), begun("kept"));
        keep_account(&kept, "done").unwrap();
        g(&project, &["branch", "dream/codex/20261225-left"]);
        let outside = root.join("outside");
        put(&outside, "mine.txt", "MINE");
        link_dir(&PathBuf::from(&left.copy).join("out"), &outside);
        let at = dreams(&settings);
        put(&at, "dream_codex_20261225-left.answer.txt", "x");
        put(&at, "dream_codex_20261225-gone.answer.txt", "x");
        put(&at, "dream_codex_20261225-used.gone/half.txt", "x");
        put(&at, "notes/keep.txt", "x");
        put(&at, "dream_codex_undated/keep.txt", "x");
        link_dir(&at.join("dream_codex_20261225-link"), &outside);

        sweep(&settings, &HashSet::from(["dream_codex_20261225-used".to_string()]));
        assert!(!Path::new(&left.copy).exists() && !at.join("dream_codex_20261225-left.answer.txt").exists() && !at.join("dream_codex_20261225-gone.answer.txt").exists());
        assert!(Path::new(&used.copy).is_dir() && Path::new(&kept.copy).is_dir() && not_saved_yet(&settings, &kept.branch));
        assert!(at.join("notes/keep.txt").exists() && at.join("dream_codex_undated/keep.txt").exists() && at.join("dream_codex_20261225-link").exists());
        assert!(!at.join("dream_codex_20261225-used.gone").exists(), "what was set aside to be deleted goes");
        assert_eq!(read(&outside, "mine.txt"), "MINE");
        assert!(there(&project, "dream/codex/20261225-left"), "a branch is never deleted here");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_merge_goes_into_the_branch_the_member_means() {
        let Some((root, project)) = made("base") else { return };
        put(&project, "a.txt", "a");
        commit_all(&project);
        let settings = root.join("settings");
        let work = begin(&settings, &project, "codex", "one", "20261225").unwrap();
        put(Path::new(&work.copy), "b.txt", "b");
        assert!(save(&work, "one", "Codex").unwrap());
        assert_eq!((base_of(&project, &work.branch), branch_now(&project)), ("main".to_string(), "main".to_string()));
        // the member moved on: what was meant is no longer what is checked out
        g(&project, &["checkout", "-q", "-b", "other"]);
        let head = g(&project, &["rev-parse", "HEAD"]);
        let why = merge(&project, &work.branch, Some("main")).unwrap_err();
        assert!(why.contains("other") && why.contains("main") && why.contains("Nothing was merged"), "{why}");
        g(&project, &["checkout", "-q", "--detach"]);
        for into in [Some("other"), Some("")] {
            assert!(merge(&project, &work.branch, into).unwrap_err().contains("detached"));
        }
        assert_eq!((g(&project, &["rev-parse", "HEAD"]), branch_now(&project)), (head, String::new()));
        assert!(!project.join("b.txt").exists());
        // no base for a copy begun on no branch
        let loose = begin(&settings, &project, "codex", "two", "20261225").unwrap();
        put(Path::new(&loose.copy), "c.txt", "c");
        assert!(save(&loose, "two", "Codex").unwrap());
        assert_eq!(base_of(&project, &loose.branch), "");
        g(&project, &["checkout", "-q", "other"]);
        merge(&project, &work.branch, Some("other")).unwrap();
        assert!(project.join("b.txt").exists());
        // git takes the note away with the branch
        g(&project, &["checkout", "-q", "--detach"]);
        merge(&project, &loose.branch, None).unwrap();
        assert!(project.join("c.txt").exists(), "a press that names no branch merges as it always did");
        g(&project, &["checkout", "-q", "other"]);
        g(&project, &["branch", "-q", "-D", &work.branch]);
        assert_eq!(base_of(&project, &work.branch), "");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_rename_by_letters_case_alone_is_saved() {
        let Some((root, project)) = made("casing") else { return };
        g(&project, &["config", "core.ignorecase", if cfg!(any(windows, target_os = "macos")) { "true" } else { "false" }]);
        put(&project, ".gitignore", "*.gen\n");
        put(&project, "src/user.js", "u\n");
        put(&project, "lib/deep/one.js", "1\n");
        put(&project, "kept.gen", "saved although ignored\n");
        g(&project, &["add", "-A"]);
        g(&project, &["add", "-f", "kept.gen"]);
        g(&project, &["commit", "-q", "-m", "first"]);
        let work = begin(&root.join("settings"), &project, "codex", "casing", "20261225").unwrap();
        let copy = PathBuf::from(&work.copy);
        let rename = |from: &str, to: &str| std::fs::rename(copy.join(from), copy.join(to)).unwrap();
        let files = || g(&project, &["ls-tree", "-r", "--name-only", &work.branch]);
        // alone, it must not read as nothing changed
        rename("src/user.js", "src/User.js");
        assert!(save(&work, "t", "Codex").unwrap());
        assert_eq!(files(), ".gitignore\nkept.gen\nlib/deep/one.js\nsrc/User.js\n");
        rename("lib", "Lib");
        rename("kept.gen", "Kept.gen");
        put(&copy, "other.js", "o");
        g(&project, &["branch", "-q", "-D", &work.branch]);
        assert!(save(&work, "t", "Codex").unwrap());
        assert_eq!(files(), ".gitignore\nKept.gen\nLib/deep/one.js\nother.js\nsrc/User.js\n");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn work_in_a_repository_of_its_own_is_never_thrown_away_unsaid() {
        let Some((root, project)) = made("nested") else { return };
        let Some((other_root, other)) = made("nested-lib") else { return };
        put(&other, "l.txt", "1");
        commit_all(&other);
        put(&project, "a.txt", "a");
        put(&project, ".gitignore", "node_modules/\n");
        g(&project, &["-c", "protocol.file.allow=always", "submodule", "add", "-q", &other.display().to_string(), "libs"]);
        commit_all(&project);
        let settings = root.join("settings");
        let begun = |task: &str| begin(&settings, &project, "codex", task, "20261225").unwrap();
        // an empty submodule folder, and a repository git ignores, are no obstacle
        let work = begun("plain");
        let copy = PathBuf::from(&work.copy);
        assert_eq!(std::fs::read_dir(copy.join("libs")).unwrap().count(), 0);
        put(&copy, "node_modules/dep/.git/HEAD", "x");
        put(&copy, "b.txt", "b");
        assert!(save(&work, "t", "Codex").unwrap());
        for (task, folder, commit) in [("repo", "app", true), ("bare", "tools/fresh", false), ("sub", "libs", false)] {
            let work = begun(task);
            let copy = PathBuf::from(&work.copy);
            put(&copy, &format!("{folder}/main.js"), "WORK");
            if folder != "libs" {
                g(&copy.join(folder), &["init", "-q"]);
            }
            if commit {
                g(&copy.join(folder), &["add", "-A"]);
                g(&copy.join(folder), &["-c", "user.name=x", "-c", "user.email=x@x", "commit", "-q", "-m", "i"]);
            }
            let why = save(&work, "t", "Codex").unwrap_err();
            assert!(why.contains(folder) && why.contains("Try again"), "{task}: {why}");
            assert!(!there(&project, &work.branch));
        }
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&other_root);
    }
}
