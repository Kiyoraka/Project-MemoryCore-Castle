//! Echo for the members: a diary memory found from the member's own words (Castle Echo, Part B).
//!
//! ```text
//!  castle-memory recall "<the memory as said>" ["<another wording>" ...] [--from D] [--to D] [--limit 10] [--json]
//!  DIARY room > Find a memory                    the same finder, for the member
//! ```
//!
//! Words first (this file): every wording is searched as a whole phrase and word by word. A word
//! weighs `ln(1 + pool / (1 + pages that hold it))`, so a rare word weighs several times a common
//! one; the whole phrase weighs most; a word seen only inside a longer word counts for little;
//! common English and Malay words are not searched. A page that answers less than half of every
//! wording is not shown. Several wordings are merged by reciprocal-rank fusion, weighed by how much
//! of each wording a page answers. The meaning half (meaning.rs) joins the same fusion when the
//! member switched it on. Everything is read on the member's computer; nothing leaves it.

use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Reciprocal-rank fusion: 1 / (K + rank). Home's recall and the Portfolio's use the same K.
pub const FUSE_K: f64 = 60.0;
/// How much a word found only inside a longer word counts, against a whole word.
const INSIDE: f64 = 0.2;
/// How many places each wording keeps before the fusion.
const POOL: usize = 40;

/// Words never searched: English and Malay filler.
const FILLER: [&str; 95] = [
    "a", "an", "the", "and", "or", "but", "of", "to", "in", "on", "at", "for", "with", "from", "by", "about", "as", "into", "is", "are", "was",
    "were", "be", "been", "it", "its", "this", "that", "these", "those", "i", "me", "my", "we", "our", "you", "your", "he", "she", "they",
    "them", "his", "her", "their", "what", "when", "where", "which", "who", "how", "do", "did", "does", "so", "if", "then", "there", "have",
    "has", "had", "not", "no", "yes", "just", "very", "can", "will", "would", "could", "time", "day", "dan", "yang", "di", "ke", "dari",
    "untuk", "dengan", "ini", "itu", "ada", "tak", "tidak", "saya", "aku", "kita", "kami", "dia", "mereka", "pada", "akan", "sudah", "lagi",
    "juga", "pun",
];

/// One diary page as recall reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    pub date: Option<String>,
    pub title: String,
    pub body: String,
    /// the key the DIARY room opens it by (`db/diary/<id>.md` or a path in the memory folder)
    pub file: String,
}

/// One page found, with what found it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    pub date: Option<String>,
    pub title: String,
    pub file: String,
    /// the words that found it; "meaning" when the model did
    pub by: Vec<String>,
    pub snippet: String,
    /// how many of the wordings it answers (at least half of each)
    pub answers: usize,
    pub score: f64,
}

/// The words of a wording: lowercase, letters and digits only, filler left out, each once.
pub fn words_of(text: &str) -> Vec<String> {
    let mut seen = BTreeSet::new();
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 2 && !FILLER.contains(w))
        .filter(|w| seen.insert(w.to_string()))
        .map(str::to_string)
        .collect()
}

/// A page's whole words, for whole-word matching.
fn page_words(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_string).collect()
}

struct Indexed<'a> {
    page: &'a Page,
    lower: String,
    words: BTreeSet<String>,
}

/// One wording's ranking: (page index, score, cover, the words that matched), best first, only the
/// pages that answer at least half of it.
fn rank_wording(wording: &str, pages: &[Indexed]) -> Vec<(usize, f64, f64, Vec<String>)> {
    let words = words_of(wording);
    if words.is_empty() {
        return Vec::new();
    }
    let pool = pages.len() as f64;
    let weight: BTreeMap<&str, f64> = words
        .iter()
        .map(|w| {
            let df = pages.iter().filter(|p| p.words.contains(w)).count() as f64;
            (w.as_str(), (1.0 + pool / (1.0 + df)).ln())
        })
        .collect();
    let total: f64 = weight.values().sum();
    let phrase = wording.trim().to_lowercase();
    let mut ranked = Vec::new();
    for (i, p) in pages.iter().enumerate() {
        let mut score = 0.0;
        let mut covered = 0.0;
        let mut by = Vec::new();
        for w in &words {
            let wt = weight[w.as_str()];
            if p.words.contains(w) {
                score += wt;
                covered += wt;
                by.push(w.clone());
            } else if p.lower.contains(w.as_str()) {
                score += wt * INSIDE;
                covered += wt * INSIDE;
            }
        }
        if words.len() > 1 && p.lower.contains(&phrase) {
            score += 2.0 * total;
        }
        let cover = if total > 0.0 { covered / total } else { 0.0 };
        if cover >= 0.5 && score > 0.0 {
            ranked.push((i, score, cover, by));
        }
    }
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal).then_with(|| newest_first(pages[a.0].page, pages[b.0].page)));
    ranked.truncate(POOL);
    ranked
}

fn newest_first(a: &Page, b: &Page) -> std::cmp::Ordering {
    b.date.cmp(&a.date)
}

/// A short piece of the page around the first word that found it.
pub fn snippet(page: &Page, by: &[String]) -> String {
    let body: String = page.body.split_whitespace().collect::<Vec<_>>().join(" ");
    let lower = body.to_lowercase();
    let at = by.iter().filter_map(|w| lower.find(w.as_str())).min().unwrap_or(0);
    let start = body.char_indices().map(|(i, _)| i).filter(|&i| i <= at).rev().nth(70).unwrap_or(0);
    let piece: String = body[start..].chars().take(180).collect();
    if start > 0 { format!("...{piece}") } else { piece }
}

/// The pages the member's wordings find, by words alone, best first.
pub fn by_words(pages: &[Page], wordings: &[String], limit: usize) -> Vec<Found> {
    let indexed: Vec<Indexed> = pages
        .iter()
        .map(|p| {
            let lower = format!("{}\n{}", p.title, p.body).to_lowercase();
            let words = page_words(&lower);
            Indexed { page: p, lower, words }
        })
        .collect();
    let mut fused: BTreeMap<usize, (f64, usize, BTreeSet<String>)> = BTreeMap::new();
    for wording in wordings {
        for (rank, (i, _, cover, by)) in rank_wording(wording, &indexed).into_iter().enumerate() {
            let entry = fused.entry(i).or_insert((0.0, 0, BTreeSet::new()));
            entry.0 += cover / (FUSE_K + rank as f64 + 1.0);
            entry.1 += 1;
            entry.2.extend(by);
        }
    }
    let mut found: Vec<Found> = fused
        .into_iter()
        .map(|(i, (score, answers, by))| {
            let page = indexed[i].page;
            let by: Vec<String> = by.into_iter().collect();
            Found { date: page.date.clone(), title: page.title.clone(), file: page.file.clone(), snippet: snippet(page, &by), by, answers, score }
        })
        .collect();
    found.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal).then_with(|| b.date.cmp(&a.date)));
    found.truncate(limit);
    found
}

/// The words' pages and the meaning's entries merged by reciprocal-rank fusion: a page both found
/// rises, and one only the meaning found shows with its nearest piece as the snippet.
pub fn join_meaning(pages: &[Page], by_words: Vec<Found>, near: &[crate::meaning::Near], limit: usize) -> Vec<Found> {
    let mut fused: Vec<(f64, Found)> = by_words.into_iter().enumerate().map(|(rank, f)| (1.0 / (FUSE_K + rank as f64 + 1.0), f)).collect();
    for (rank, n) in near.iter().enumerate() {
        let key = crate::store::diary_page_key(n.entry_id);
        let add = 1.0 / (FUSE_K + rank as f64 + 1.0);
        if let Some((score, f)) = fused.iter_mut().find(|(_, f)| f.file == key) {
            *score += add;
            if !f.by.iter().any(|b| b == "meaning") {
                f.by.push("meaning".into());
            }
        } else if let Some(page) = pages.iter().find(|p| p.file == key) {
            let snippet = n.preview.clone();
            fused.push((add, Found { date: page.date.clone(), title: page.title.clone(), file: key, by: vec!["meaning".into()], snippet, answers: 0, score: 0.0 }));
        }
    }
    fused.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal).then_with(|| b.1.date.cmp(&a.1.date)));
    fused.into_iter().take(limit).map(|(score, f)| Found { score, ..f }).collect()
}

/// One whole recall over the memory database: the words, and the meaning when the member switched
/// it on. Returns the pages and how they were found.
pub fn recall_rows(conn: &mut mysql::Conn, wordings: &[String], from: Option<&str>, to: Option<&str>, limit: usize) -> (Vec<Found>, &'static str) {
    let pages = within(pages_of_rows(conn), from, to);
    let words = by_words(&pages, wordings, POOL);
    match wordings.first().and_then(|q| crate::meaning::near_for(conn, q)) {
        Some(near) => (join_meaning(&pages, words, &near, limit), "by words and meaning"),
        None => (words.into_iter().take(limit).collect(), "by words - meaning is off (Settings > Database > Recall by meaning)"),
    }
}

/// Keeps the pages inside a date range (pages with no date are kept only when no range is given).
pub fn within(pages: Vec<Page>, from: Option<&str>, to: Option<&str>) -> Vec<Page> {
    if from.is_none() && to.is_none() {
        return pages;
    }
    pages
        .into_iter()
        .filter(|p| p.date.as_deref().is_some_and(|d| from.is_none_or(|f| d >= f) && to.is_none_or(|t| d <= t)))
        .collect()
}

/// Every diary page of the memory: its rows when the memory lives in the database, else its files.
pub fn pages(folder: &Path) -> Vec<Page> {
    if let Some(mut conn) = crate::store::source(folder) {
        return pages_of_rows(&mut conn);
    }
    crate::memory::diary_files(folder)
        .into_iter()
        .filter_map(|path| {
            let body = std::fs::read_to_string(&path).ok()?;
            let title = crate::memory::diary_title(&body).unwrap_or_else(|| path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default());
            let date = path
                .ancestors()
                .filter_map(|a| a.file_stem().and_then(|s| s.to_str()))
                .find(|s| crate::door::is_date(s))
                .map(str::to_string);
            let file = path.strip_prefix(folder).map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default();
            Some(Page { date, title, body, file })
        })
        .collect()
}

/// Every diary row as a page, and the pages of the companion's three books (decisions, lessons and
/// topics, each titled with its book).
pub fn pages_of_rows(conn: &mut impl mysql::prelude::Queryable) -> Vec<Page> {
    let mut pages: Vec<Page> = conn
        .query::<(u64, Option<String>, String, String), _>("SELECT id, DATE_FORMAT(entry_date, '%Y-%m-%d'), title, body FROM diary_entries")
        .unwrap_or_default()
        .into_iter()
        .map(|(id, date, title, body)| Page { date, title, body, file: crate::store::diary_page_key(id) })
        .collect();
    pages.extend(crate::books::recall_pages(conn));
    pages
}

/// What the DIARY room's Find a memory shows: the days found, and how they were found.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Answer {
    pub found: Vec<Found>,
    pub how: String,
}

/// DIARY > Find a memory: the member's own words, found by the same finder the companion uses.
#[tauri::command]
pub async fn memory_recall(question: String, store: tauri::State<'_, crate::settings::SettingsStore>) -> Result<Answer, String> {
    let s = store.get();
    if !s.room_on("diary") {
        return Err(crate::rooms::off_line("diary"));
    }
    let folder = s.memory_folder.map(std::path::PathBuf::from).ok_or("No MemoryCore folder is chosen yet.")?;
    let wordings: Vec<String> = vec![question.trim().to_string()].into_iter().filter(|w| !w.is_empty()).collect();
    if wordings.is_empty() {
        return Ok(Answer { found: Vec::new(), how: String::new() });
    }
    tauri::async_runtime::spawn_blocking(move || match crate::store::source(&folder) {
        Some(mut conn) => {
            let _ = crate::memdb::migrate(&mut conn);
            let (found, how) = recall_rows(&mut conn, &wordings, None, None, 20);
            Answer { found, how: how.to_string() }
        }
        None => Answer { found: by_words(&pages(&folder), &wordings, 20), how: "by words - meaning comes once your memory lives in its database".into() },
    })
    .await
    .map_err(|_| "The search stopped.".to_string())
}

/// The door's lines for what was found.
pub fn lines(found: &[Found], wordings: usize, how: &str) -> String {
    if found.is_empty() {
        return format!("RECALL nothing found · {wordings} wording(s) · {how}");
    }
    let mut out: Vec<String> = found
        .iter()
        .map(|f| {
            let date = f.date.clone().unwrap_or_else(|| "earlier".into());
            let read = crate::books::read_command(&f.file, f.date.as_deref());
            format!("FOUND {date} · {} · {} of {wordings} wording(s) · by: {} · {} · read: {read}", f.title, f.answers, f.by.join(", "), f.snippet)
        })
        .collect();
    out.push(format!("RECALL {} page(s) · {wordings} wording(s) · {how}", found.len()));
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(date: &str, title: &str, body: &str) -> Page {
        Page { date: Some(date.into()), title: title.into(), body: body.into(), file: format!("{date}.md") }
    }

    fn diary() -> Vec<Page> {
        vec![
            page("2026-11-01", "Garden morning", "We planted tomatoes and the cat sat in the sun."),
            page("2026-11-02", "The green tests", "We stayed up late until the build finally passed and every test went green."),
            page("2026-11-03", "Rainy walk", "A long walk in the rain, then hot tea at home."),
            page("2026-11-04", "Deliberate choices", "We spoke about choices, deliberately and slowly."),
        ]
    }

    #[test]
    fn the_meaning_lifts_a_page_the_words_missed() {
        let mut rows = diary();
        for (i, p) in rows.iter_mut().enumerate() {
            p.file = crate::store::diary_page_key(i as u64 + 1);
        }
        let words = by_words(&rows, &["build passed".into()], 20);
        let near = vec![
            crate::meaning::Near { entry_id: 3, score: 0.9, preview: "A long walk in the rain".into() },
            crate::meaning::Near { entry_id: 2, score: 0.8, preview: "late night".into() },
        ];
        let joined = join_meaning(&rows, words, &near, 10);
        assert_eq!(joined[0].title, "The green tests", "found by both, it stays first");
        assert!(joined[0].by.contains(&"meaning".to_string()) && joined[0].by.contains(&"build".to_string()));
        let walk = joined.iter().find(|f| f.title == "Rainy walk").expect("the meaning alone found it");
        assert_eq!((walk.by.clone(), walk.snippet.as_str()), (vec!["meaning".to_string()], "A long walk in the rain"));
    }

    #[test]
    fn the_index_never_travels_in_the_backup() {
        assert!(crate::door::CACHE_TABLES.contains(&"recall_chunks") && crate::door::CACHE_TABLES.contains(&"recall_vectors"));
    }

    #[test]
    fn filler_is_never_searched_and_each_word_counts_once() {
        assert_eq!(words_of("The build, the BUILD and the tests yang lulus"), vec!["build", "tests", "lulus"]);
    }

    #[test]
    fn the_right_page_comes_first_and_says_what_found_it() {
        let found = by_words(&diary(), &["the night the build passed".into()], 10);
        assert_eq!(found[0].title, "The green tests");
        assert!(found[0].by.contains(&"build".to_string()));
        assert!(found[0].snippet.contains("build"));
    }

    #[test]
    fn a_page_that_answers_less_than_half_is_not_shown() {
        let found = by_words(&diary(), &["tomatoes rocket spaceship moon".into()], 10);
        assert!(found.is_empty(), "one word of four is not enough");
    }

    #[test]
    fn a_word_inside_a_longer_word_counts_for_little() {
        // "liber" is inside "deliberate" only; with a whole word beside it the page still has to earn it
        let found = by_words(&diary(), &["liber choices".into()], 10);
        assert_eq!(found[0].title, "Deliberate choices");
        assert_eq!(found[0].by, vec!["choices"]);
    }

    #[test]
    fn several_wordings_lift_the_page_that_answers_them_all() {
        let found = by_words(&diary(), &["walk in the rain".into(), "hot tea at home".into(), "planted tomatoes".into()], 10);
        assert_eq!(found[0].title, "Rainy walk");
        assert_eq!(found[0].answers, 2);
    }

    #[test]
    fn a_date_range_narrows_the_pages() {
        let kept = within(diary(), Some("2026-11-02"), Some("2026-11-03"));
        assert_eq!(kept.len(), 2);
        assert_eq!(within(diary(), None, None).len(), 4);
    }

    #[test]
    fn the_door_lines_name_the_way_to_read_the_page() {
        let found = by_words(&diary(), &["build passed".into()], 10);
        let text = lines(&found, 1, "by words");
        assert!(text.starts_with("FOUND 2026-11-02 · The green tests"));
        assert!(text.contains("read: castle-memory diary show --date 2026-11-02"));
        assert!(text.ends_with("RECALL 1 page(s) · 1 wording(s) · by words"));
        assert_eq!(lines(&[], 2, "by words"), "RECALL nothing found · 2 wording(s) · by words");
    }

    #[test]
    fn the_diary_in_files_is_read_with_its_dates() {
        let root = std::env::temp_dir().join(format!("castle-recall-files-{}", std::process::id()));
        let day = root.join("daily-diary").join("current");
        std::fs::create_dir_all(day.join("2026-11-10")).unwrap();
        std::fs::write(day.join("2026-11-09.md"), "# The quiet harbour\nBoats and gulls.").unwrap();
        std::fs::write(day.join("2026-11-10").join("diary-1.md"), "# Lanterns\nPaper lanterns over the river.").unwrap();
        let read = pages(&root);
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(read.len(), 2);
        assert!(read.iter().any(|p| p.date.as_deref() == Some("2026-11-10") && p.file.ends_with("2026-11-10/diary-1.md")));
        let found = by_words(&read, &["lanterns on the river".into()], 5);
        assert_eq!(found[0].date.as_deref(), Some("2026-11-10"));
    }
}
