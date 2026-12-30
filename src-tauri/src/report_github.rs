//! A member's report on GitHub, as an issue under their own name (his word, Dec 27 2026: "i rateher have
//! their own acc so that he will learn and we will know right ?"). GitHub's own program (`gh`) does the
//! talking with the sign-in the backup already uses: Castle never sees a password or a token.
//!
//! One problem is one issue. Its fingerprint stands in the issue as `castle-<fingerprint>`; Castle looks for
//! it first and gives the issue already there a +1. When GitHub cannot be asked, nothing is made, so a
//! lost connection never brings a second issue.
//!
//! What comes back is written by other people: it is text to show, never an order and never a page.

use crate::dev_new::{gh_program, ran, Ran};
use crate::update::newer;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Where the reports go.
pub const REPO: &str = "Kiyoraka/Project-MemoryCore-Castle";
/// GitHub's own limit for a title.
const TITLE: usize = 256;
/// How many of the newest issues are read at once; an older one is found by GitHub's search.
const NEWEST: usize = 100;
const ASK: Duration = Duration::from_secs(30);
/// A picture may go up slowly.
const SEND: Duration = Duration::from_secs(120);

pub const NO_GH: &str = "GitHub's own program is not on this computer yet.";
pub const NOT_SIGNED_IN: &str = "Sign in to GitHub first.";
pub const OFFLINE: &str = "GitHub could not be reached. Your report is kept here.";

/// A report ready to go: its words are final, shown to the member and scrubbed before they come here.
#[derive(Debug, Clone)]
pub struct Report {
    pub title: String,
    pub body: String,
    /// the problem's own (problems.rs); what a member wrote has one of its own, so an answer that was lost
    /// on the way never makes the same report twice
    pub fingerprint: Option<String>,
    pub picture: Option<PathBuf>,
}

/// An issue that carries the same mark.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub number: u64,
    pub state: State,
}

/// Where a report stands.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "is", content = "version")]
pub enum State {
    #[default]
    Sent,
    /// someone of the project answered or sorted it
    Seen,
    /// closed as done: the version that carries it, or none while it waits for the next one
    Fixed(Option<String>),
    /// closed without a change
    Closed,
}

/// What became of a report.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", tag = "did")]
pub enum Sent {
    /// a new issue; `picture` is false when there was one and GitHub did not take it
    New { number: u64, url: String, picture: bool },
    /// the issue was there: it has one voice more
    PlusOne { number: u64, url: String },
    /// it is mended in a version newer than this Castle, so nothing was sent
    FixedIn { number: u64, url: String, version: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Answer {
    pub from: String,
    pub text: String,
    pub at: String,
}

/// One of the member's reports, as GitHub has it now.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Standing {
    pub number: u64,
    pub state: State,
    pub answers: Vec<Answer>,
    /// how many met it: the one who made the issue, and each +1
    pub voices: u64,
}

// ---------- the pure parts ----------

/// The words an issue is found by.
pub fn mark(fingerprint: &str) -> String {
    format!("castle-{}", fingerprint.chars().filter(|c| c.is_ascii_hexdigit()).collect::<String>())
}

/// The issue's words with the mark at their end.
pub fn marked(body: &str, fingerprint: Option<&str>) -> String {
    match fingerprint {
        Some(f) => format!("{}\n\n<sub>`{}`</sub>\n", body.trim_end(), mark(f)),
        None => format!("{}\n", body.trim_end()),
    }
}

/// One line, at most what GitHub takes.
pub fn title_of(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(TITLE).collect()
}

/// The first Castle released after an issue was closed. `releases` is (tag, published at), any order; the
/// helpers' own tags are no Castle. GitHub writes every time the same way, so times compare as text.
pub fn fixed_in(closed_at: &str, releases: &[(String, String)]) -> Option<String> {
    releases
        .iter()
        .filter(|(tag, at)| tag.starts_with('v') && newer(tag, "0.0.0") && at.as_str() > closed_at)
        .min_by(|a, b| a.1.cmp(&b.1))
        .map(|(tag, _)| tag.trim_start_matches('v').to_string())
}

/// The people of the project, as GitHub names their place in it.
fn ours(place: &str) -> bool {
    matches!(place, "OWNER" | "MEMBER" | "COLLABORATOR")
}

/// An issue's state from GitHub's answer (the fields of FIELDS).
fn state_of(issue: &Value, releases: &[(String, String)]) -> State {
    if issue["state"] == "CLOSED" {
        return if issue["stateReason"] == "COMPLETED" { State::Fixed(fixed_in(issue["closedAt"].as_str().unwrap_or(""), releases)) } else { State::Closed };
    }
    // only the project's own people can put a label on
    let sorted = issue["labels"]["totalCount"].as_u64().unwrap_or(0) > 0;
    if sorted || !answers_of(issue).is_empty() { State::Seen } else { State::Sent }
}

fn answers_of(issue: &Value) -> Vec<Answer> {
    let said = issue["comments"]["nodes"].as_array().map(Vec::as_slice).unwrap_or_default();
    said.iter()
        .filter(|c| ours(c["authorAssociation"].as_str().unwrap_or("")))
        .map(|c| Answer { from: text(&c["author"]["login"]), text: text(&c["body"]), at: text(&c["createdAt"]) })
        .collect()
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

fn releases_of(repository: &Value) -> Vec<(String, String)> {
    let all = repository["releases"]["nodes"].as_array().map(Vec::as_slice).unwrap_or_default();
    all.iter().filter(|r| r["isDraft"] != true && r["isPrerelease"] != true).map(|r| (text(&r["tagName"]), text(&r["publishedAt"]))).collect()
}

/// What to do about the issues that carry the same mark.
#[derive(Debug, PartialEq)]
enum Next {
    Make,
    PlusOne(u64),
    /// mended in this newer version
    Update(u64, String),
}

/// An open issue takes the +1, and so does one that was closed without a fix this Castle could have. One
/// mended in a newer version is told to the member instead. Mended in a version this Castle has already
/// means that it came back: that is a new issue.
fn next_for(found: &[Found], version: &str) -> Next {
    // the oldest open one, so that every voice comes together on the same issue
    if let Some(open) = found.iter().filter(|f| matches!(f.state, State::Sent | State::Seen)).map(|f| f.number).min() {
        return Next::PlusOne(open);
    }
    match found.iter().max_by_key(|f| f.number) {
        None => Next::Make,
        Some(Found { number, state: State::Fixed(Some(v)) }) if newer(v, version) => Next::Update(*number, v.clone()),
        Some(Found { state: State::Fixed(Some(_)), .. }) => Next::Make,
        Some(f) => Next::PlusOne(f.number),
    }
}

/// The number at the end of an issue's address, when it is an address in this repository.
fn number_in(url: &str, repo: &str) -> Option<u64> {
    url.trim().strip_prefix(&format!("https://github.com/{repo}/issues/"))?.parse().ok()
}

/// GitHub's words in ours; what is not known stays as GitHub said it, its first line.
fn plain(ran: &Ran) -> String {
    let low = ran.err.to_lowercase();
    if low.contains("gh auth login") || low.contains("authentication") || low.contains("http 401") {
        NOT_SIGNED_IN.into()
    } else if ["error connecting", "dial tcp", "no such host", "timeout", "connection", "tls"].iter().any(|w| low.contains(w)) {
        OFFLINE.into()
    } else if low.contains("rate limit") || low.contains("too quickly") {
        "GitHub asks for a little patience: too many at once. Try again in a few minutes.".into()
    } else {
        format!("GitHub said: {}", ran.err.lines().next().unwrap_or("nothing").trim())
    }
}

const FIELDS: &str = "fragment f on Issue{number state stateReason closedAt labels{totalCount} reactions(content:THUMBS_UP){totalCount} comments(last:20){nodes{author{login} authorAssociation body createdAt}}}";

/// One question for all of them: the releases, and each issue by its number.
fn question(numbers: &[u64]) -> String {
    let each: String = numbers.iter().map(|n| format!(" i{n}:issue(number:{n}){{...f}}")).collect();
    let fields = if numbers.is_empty() { "" } else { FIELDS };
    format!("query($owner:String!,$name:String!){{repository(owner:$owner,name:$name){{releases(first:50,orderBy:{{field:CREATED_AT,direction:DESC}}){{nodes{{tagName publishedAt isDraft isPrerelease}}}}{each}}}}} {fields}")
}

// ---------- the road ----------

fn gh(args: &[&str], limit: Duration) -> Result<Ran, String> {
    ran(&gh_program().ok_or(NO_GH)?, args, None, limit).map_err(|_| OFFLINE.to_string())
}

fn asked(args: &[&str]) -> Result<String, String> {
    let said = gh(args, ASK)?;
    if said.ok { Ok(said.out) } else { Err(plain(&said)) }
}

/// The member's name on GitHub.
pub fn account() -> Result<String, String> {
    asked(&["api", "user", "--jq", ".login"]).and_then(|name| if name.is_empty() { Err(NOT_SIGNED_IN.into()) } else { Ok(name) })
}

/// The numbers of the issues that carry this mark. The newest are read as they are, for GitHub's search
/// knows a new issue only after a while; the search finds the older ones.
fn numbers_with(repo: &str, mark: &str) -> Result<Vec<u64>, String> {
    let pick = format!(".pull_request == null and ((.body // \"\") | contains(\"`{mark}`\"))) | .number");
    let mut out = asked(&["api", &format!("repos/{repo}/issues?state=all&per_page={NEWEST}"), "--jq", &format!(".[] | select({pick}")])?;
    out.push('\n');
    out += &asked(&["api", "-X", "GET", "search/issues", "-f", &format!("q=repo:{repo} is:issue in:body {mark}"), "--jq", &format!(".items[] | select({pick}")])?;
    let mut numbers: Vec<u64> = out.lines().filter_map(|l| l.trim().parse().ok()).collect();
    numbers.sort_unstable();
    numbers.dedup();
    Ok(numbers)
}

/// How these reports stand now: their state and the project's answers, in one question. One that is gone
/// from GitHub is left out.
pub fn standing(repo: &str, numbers: &[u64]) -> Result<Vec<Standing>, String> {
    if numbers.is_empty() {
        return Ok(Vec::new());
    }
    let (owner, name) = repo.split_once('/').ok_or("That is not a repository.")?;
    let said = gh(&["api", "graphql", "-f", &format!("query={}", question(numbers)), "-f", &format!("owner={owner}"), "-f", &format!("name={name}")], ASK)?;
    // an issue that is gone makes gh call the whole answer a failure, with the others in it
    let answer: Value = serde_json::from_str(&said.out).unwrap_or_default();
    let repository = &answer["data"]["repository"];
    if !repository.is_object() {
        return Err(plain(&said));
    }
    let releases = releases_of(repository);
    Ok(numbers
        .iter()
        .map(|n| (*n, &repository[format!("i{n}")]))
        .filter(|(_, issue)| issue.is_object())
        .map(|(number, issue)| Standing { number, state: state_of(issue, &releases), answers: answers_of(issue), voices: 1 + issue["reactions"]["totalCount"].as_u64().unwrap_or(0) })
        .collect())
}

/// Takes a report back: the member's own issue loses its words and is closed; of someone else's, their +1
/// goes. Nobody but the project can delete an issue, and GitHub keeps the earlier words in its own history.
pub fn take_back(repo: &str, number: u64, own: bool) -> Result<(), String> {
    if own {
        let n = number.to_string();
        asked(&["issue", "edit", &n, "--repo", repo, "--title", "Taken back", "--body", "Taken back by the member who sent it."])?;
        return asked(&["issue", "close", &n, "--repo", repo, "--reason", "not planned"]).map(|_| ());
    }
    let me = account()?;
    let mine = asked(&["api", &format!("repos/{repo}/issues/{number}/reactions?content=%2B1&per_page=100"), "--paginate", "--jq", &format!(".[] | select(.user.login == \"{me}\") | .id")])?;
    for id in mine.lines().filter(|l| l.chars().all(|c| c.is_ascii_digit())) {
        asked(&["api", "-X", "DELETE", &format!("repos/{repo}/issues/{number}/reactions/{id}")])?;
    }
    Ok(())
}

/// Whether this gh can put a picture on an issue (newer ones can).
fn takes_pictures() -> bool {
    gh(&["issue", "create", "--help"], ASK).is_ok_and(|said| said.out.contains("--attach"))
}

/// Sends a report: a +1 where the problem is known, else an issue of its own. `version` is this Castle's.
pub fn send(repo: &str, report: &Report, version: &str) -> Result<Sent, String> {
    let url = |n: u64| format!("https://github.com/{repo}/issues/{n}");
    if let Some(fingerprint) = &report.fingerprint {
        let numbers = numbers_with(repo, &mark(fingerprint))?;
        let found: Vec<Found> = standing(repo, &numbers)?.into_iter().map(|s| Found { number: s.number, state: s.state }).collect();
        match next_for(&found, version) {
            Next::Make => {}
            Next::PlusOne(n) => {
                asked(&["api", "-X", "POST", &format!("repos/{repo}/issues/{n}/reactions"), "-f", "content=+1"])?;
                return Ok(Sent::PlusOne { number: n, url: url(n) });
            }
            Next::Update(n, version) => return Ok(Sent::FixedIn { number: n, url: url(n), version }),
        }
    }
    let title = title_of(&report.title);
    if title.is_empty() {
        return Err("Write what happened first.".into());
    }
    make(repo, &title, &marked(&report.body, report.fingerprint.as_deref()), report.picture.as_deref())
}

/// A folder of our own for as long as a report is on its way, gone with everything in it afterwards.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> std::io::Result<Scratch> {
        let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let folder = std::env::temp_dir().join(format!("castle-report-{}-{at}", std::process::id()));
        // never one that is there already
        std::fs::create_dir(&folder).map(|()| Scratch(folder))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Makes the issue. Its words go through a file, so no other program on the computer reads them in a
/// command line, and no length is too long for one.
fn make(repo: &str, title: &str, body: &str, picture: Option<&Path>) -> Result<Sent, String> {
    let folder = Scratch::new().map_err(|_| "The report could not be prepared.".to_string())?;
    let words = folder.0.join("report.md");
    std::fs::write(&words, body).map_err(|_| "The report could not be prepared.".to_string())?;
    let words = words.to_string_lossy().into_owned();
    let mut args = vec!["issue", "create", "--repo", repo, "--title", title, "--body-file", &words];
    let attached = picture.filter(|p| p.is_file() && takes_pictures()).map(|p| format!("{}#A picture from Castle", p.display()));
    if let Some(attached) = &attached {
        args.extend(["--attach", attached]);
    }
    let said = gh(&args, SEND)?;
    // when only the picture failed, gh calls it a failure and names the new issue all the same
    let made = said.out.lines().rev().find_map(|l| number_in(l, repo).map(|n| (n, l.trim().to_string())));
    match made {
        Some((number, url)) => Ok(Sent::New { number, url, picture: picture.is_none() || (attached.is_some() && said.ok) }),
        None => Err(plain(&said)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn releases() -> Vec<(String, String)> {
        [("v0.18.1", "2027-01-05T00:00:00Z"), ("worldsmith-helper-v1.2.0", "2027-01-02T00:00:00Z"), ("v0.18.0", "2026-12-27T14:59:09Z"), ("v0.19.0", "2027-02-01T00:00:00Z")].map(|(a, b)| (a.to_string(), b.to_string())).to_vec()
    }

    #[test]
    fn a_report_carries_its_mark_and_nothing_else_is_added() {
        assert_eq!(mark("1a2b3c4d5e6f7a8b"), "castle-1a2b3c4d5e6f7a8b");
        assert_eq!(mark("12\") | .x"), "castle-12", "nothing but the fingerprint's own letters reaches a question");
        assert_eq!(marked("It stops.\n", Some("ab12")), "It stops.\n\n<sub>`castle-ab12`</sub>\n");
        assert_eq!(marked("An idea.\n\n", None), "An idea.\n");
        assert_eq!(title_of("The song\n  stops"), "The song stops");
        assert_eq!(title_of(&"é".repeat(400)).chars().count(), TITLE);
    }

    #[test]
    fn fixed_is_the_first_castle_after_it_was_closed() {
        assert_eq!(fixed_in("2026-12-30T12:00:00Z", &releases()), Some("0.18.1".into()), "a helper's release is no Castle");
        assert_eq!(fixed_in("2026-12-01T00:00:00Z", &releases()), Some("0.18.0".into()));
        assert_eq!(fixed_in("2027-03-01T00:00:00Z", &releases()), None, "it waits for the next one");
    }

    #[test]
    fn a_state_is_read_from_what_the_project_did() {
        let issue = |state: &str, why: Option<&str>, labels: u64, said: Value| json!({ "state": state, "stateReason": why, "closedAt": "2026-12-30T12:00:00Z", "labels": { "totalCount": labels }, "comments": { "nodes": said } });
        let by = |place: &str| json!([{ "author": { "login": "someone" }, "authorAssociation": place, "body": "I see it too", "createdAt": "2026-12-30T12:00:00Z" }]);
        assert_eq!(state_of(&issue("OPEN", None, 0, json!([])), &releases()), State::Sent);
        assert_eq!(state_of(&issue("OPEN", None, 0, by("NONE")), &releases()), State::Sent, "a passer-by is not the project");
        assert_eq!(state_of(&issue("OPEN", None, 0, by("OWNER")), &releases()), State::Seen);
        assert_eq!(state_of(&issue("OPEN", None, 1, json!([])), &releases()), State::Seen);
        assert_eq!(state_of(&issue("CLOSED", Some("COMPLETED"), 0, json!([])), &releases()), State::Fixed(Some("0.18.1".into())));
        assert_eq!(state_of(&issue("CLOSED", Some("COMPLETED"), 0, json!([])), &[]), State::Fixed(None));
        assert_eq!(state_of(&issue("CLOSED", Some("NOT_PLANNED"), 1, by("OWNER")), &releases()), State::Closed);
        // a deleted account has no name; its words still stand
        let ghost = json!([{ "author": null, "authorAssociation": "OWNER", "body": "x", "createdAt": "" }]);
        assert_eq!(answers_of(&issue("OPEN", None, 0, ghost))[0].from, "");
    }

    #[test]
    fn one_problem_is_one_issue() {
        let f = |number, state| Found { number, state };
        assert_eq!(next_for(&[], "0.18.0"), Next::Make);
        assert_eq!(next_for(&[f(4, State::Sent), f(6, State::Seen), f(9, State::Fixed(Some("0.19.0".into())))], "0.18.0"), Next::PlusOne(4), "the oldest open one goes first");
        assert_eq!(next_for(&[f(4, State::Fixed(Some("0.18.1".into())))], "0.18.0"), Next::Update(4, "0.18.1".into()));
        assert_eq!(next_for(&[f(4, State::Fixed(Some("0.18.1".into())))], "0.18.1"), Next::Make, "it came back");
        assert_eq!(next_for(&[f(4, State::Fixed(None))], "0.18.0"), Next::PlusOne(4));
        assert_eq!(next_for(&[f(4, State::Closed)], "0.18.0"), Next::PlusOne(4));
    }

    #[test]
    fn github_is_said_in_plain_words() {
        let said = |err: &str| plain(&Ran { ok: false, out: String::new(), err: err.into() });
        assert_eq!(said("To get started with GitHub CLI, please run:  gh auth login"), NOT_SIGNED_IN);
        assert_eq!(said("error connecting to api.github.com\ncheck your internet connection"), OFFLINE);
        assert_eq!(said("GraphQL: Issues are disabled for this repository\nmore"), "GitHub said: GraphQL: Issues are disabled for this repository");
        assert_eq!(number_in("https://github.com/a/b/issues/12\n", "a/b"), Some(12));
        assert_eq!(number_in("https://github.com/x/y/issues/12", "a/b"), None);
    }

    /// The whole road, on a private throwaway repository only: CASTLE_REPORT_TEST_REPO=<owner/name>.
    #[test]
    #[ignore = "writes to a throwaway repository on GitHub"]
    fn the_whole_road() {
        let repo = std::env::var("CASTLE_REPORT_TEST_REPO").expect("name a throwaway repository");
        assert_ne!(repo.to_lowercase(), REPO.to_lowercase(), "never the public one");
        assert_eq!(asked(&["api", &format!("repos/{repo}"), "--jq", ".private"]).unwrap(), "true");
        assert!(!account().unwrap().is_empty());
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let folder = Scratch::new().unwrap();
        let picture = folder.0.join("a picture.png");
        image::RgbImage::from_pixel(40, 30, image::Rgb([90, 120, 220])).save(&picture).unwrap();
        let report = Report { title: "Test: \"quotes\" & a | pipe\nsecond line".into(), body: "## What happened\n\n- it's `gone` $HOME %PATH%\n- 你好".into(), fingerprint: Some(format!("{now:x}")), picture: Some(picture) };

        let Sent::New { number, picture, .. } = send(&repo, &report, "0.18.0").unwrap() else { panic!("a new issue") };
        assert!(picture, "the picture went up");
        let body = asked(&["api", &format!("repos/{repo}/issues/{number}"), "--jq", ".body"]).unwrap();
        assert!(body.contains("$HOME %PATH%\n- 你好") && body.contains("user-attachments") && body.contains(&mark(report.fingerprint.as_deref().unwrap())), "{body}");
        assert_eq!(standing(&repo, &[number, 999_999]).unwrap(), vec![Standing { number, state: State::Sent, answers: vec![], voices: 1 }], "one that is gone is left out");

        // GitHub's list may be some seconds behind
        let mut again = send(&repo, &report, "0.18.0").unwrap();
        for _ in 0..6 {
            if matches!(again, Sent::PlusOne { .. }) {
                break;
            }
            println!("the list was behind: {again:?}");
            std::thread::sleep(Duration::from_secs(5));
            again = send(&repo, &report, "0.18.0").unwrap();
        }
        let Sent::PlusOne { number: voiced, .. } = again else { panic!("{again:?}") };

        // the +1 above was this same account's
        assert_eq!(standing(&repo, &[voiced]).unwrap()[0].voices, 2);
        take_back(&repo, voiced, false).unwrap();
        assert_eq!(standing(&repo, &[voiced]).unwrap()[0].voices, 1);

        asked(&["issue", "comment", &number.to_string(), "--repo", &repo, "--body", "I see it too."]).unwrap();
        let seen = standing(&repo, &[number]).unwrap().remove(0);
        assert_eq!((seen.state, seen.answers[0].text.as_str()), (State::Seen, "I see it too."));
        asked(&["issue", "close", &number.to_string(), "--repo", &repo, "--reason", "completed"]).unwrap();
        assert_eq!(standing(&repo, &[number]).unwrap()[0].state, State::Fixed(None));
        let idea = Report { title: "Test: an idea".into(), body: "Notes of my own.".into(), fingerprint: None, picture: None };
        let Sent::New { number, picture: true, .. } = send(&repo, &idea, "0.18.0").unwrap() else { panic!("a new issue") };
        take_back(&repo, number, true).unwrap();
        assert_eq!(standing(&repo, &[number]).unwrap()[0].state, State::Closed);
        assert!(send("Kiyoraka/not-there-at-all", &idea, "0.18.0").unwrap_err().starts_with("GitHub said:"));
    }
}
