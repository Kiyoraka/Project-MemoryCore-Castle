//! The meaning half of Echo (Castle Echo, Part B): a member's diary found by what it means, not only
//! by its words. Everything runs on the member's computer - the model, the vectors, the question.
//!
//! ```text
//!  diary_entries --pieces--> recall_chunks (one row a piece: entry, date, title, ord, sha, preview)
//!                            recall_vectors (one vector per text and model, f32 of length 1)
//!  a question --model--> a vector --dot--> each entry's nearest piece --RRF with the words--> the days
//! ```
//!
//! The index is never the record: it is rebuilt from the diary rows at any time, and the same text
//! (the same SHA-256) never goes through the model twice. The model and ONNX Runtime are downloaded
//! only when the member switches meaning on (meaning_models.rs); without them a recall answers by
//! words and says so.

use mysql::prelude::Queryable;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// A piece is at most this many characters, and the next opens with the last OVERLAP of it.
pub const MAX: usize = 1500;
pub const OVERLAP: usize = 200;
/// The chunker's version, kept on each row: a change of the cut re-cuts the diary.
pub const CHUNKER: u8 = 1;
/// How many entries the meaning half hands to the fusion.
pub const NEAREST: usize = 20;

/// One model Castle can run: how its token vectors become one vector, and the prefixes it was
/// trained with (Home's tools/echo/embed.py, the same two models).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelSpec {
    pub name: &'static str,
    pub repo: &'static str,
    pub cls: bool,
    pub query: &'static str,
    pub passage: &'static str,
    pub max_tokens: usize,
}

pub const E5_SMALL: ModelSpec = ModelSpec { name: "e5-small", repo: "Xenova/multilingual-e5-small", cls: false, query: "query: ", passage: "passage: ", max_tokens: 512 };
pub const BGE_M3: ModelSpec = ModelSpec { name: "bge-m3", repo: "Xenova/bge-m3", cls: true, query: "", passage: "", max_tokens: 512 };
pub const MODELS: [ModelSpec; 2] = [E5_SMALL, BGE_M3];

pub fn spec(name: &str) -> Option<ModelSpec> {
    MODELS.iter().copied().find(|m| m.name == name)
}

/// What turns texts into vectors: the real model, or a stand-in in tests.
pub trait Embed {
    fn model(&self) -> &str;
    /// One vector per text, each of length 1. `query` picks the question's prefix.
    fn embed(&mut self, texts: &[String], query: bool) -> Result<Vec<Vec<f32>>, String>;
}

// ---------- cutting the diary ----------

pub fn sha(text: &str) -> String {
    Sha256::digest(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// A text cut into pieces of at most `size` characters: by paragraph, then by sentence, then a hard
/// cut. Each piece after the first opens with the last `overlap` characters of the one before.
pub fn pieces(text: &str, size: usize, overlap: usize) -> Vec<String> {
    let text = text.trim();
    if text.chars().count() <= size {
        return if text.is_empty() { Vec::new() } else { vec![text.to_string()] };
    }
    let mut units: Vec<String> = Vec::new();
    for para in text.split("\n\n").map(str::trim).filter(|p| !p.is_empty()) {
        if para.chars().count() <= size {
            units.push(para.to_string());
            continue;
        }
        for sentence in sentences(para) {
            let mut rest: Vec<char> = sentence.chars().collect();
            while rest.len() > size {
                units.push(rest[..size].iter().collect());
                rest = rest[size..].to_vec();
            }
            let tail: String = rest.into_iter().collect();
            if !tail.trim().is_empty() {
                units.push(tail.trim().to_string());
            }
        }
    }
    let mut out: Vec<String> = Vec::new();
    let mut now = String::new();
    for u in units {
        if !now.is_empty() && now.chars().count() + 2 + u.chars().count() > size {
            let carry: String = now.chars().rev().take(overlap).collect::<Vec<_>>().into_iter().rev().collect();
            out.push(std::mem::take(&mut now));
            now = carry;
        }
        if !now.is_empty() {
            now.push_str("\n\n");
        }
        now.push_str(&u);
    }
    if !now.trim().is_empty() {
        out.push(now);
    }
    out
}

fn sentences(para: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut now = String::new();
    let mut chars = para.chars().peekable();
    while let Some(c) = chars.next() {
        now.push(c);
        if matches!(c, '.' | '!' | '?' | '。' | '！' | '？') && chars.peek().is_some_and(|n| n.is_whitespace()) {
            out.push(std::mem::take(&mut now).trim().to_string());
        }
    }
    if !now.trim().is_empty() {
        out.push(now.trim().to_string());
    }
    out
}

/// One piece of one entry, as the index keeps it.
#[derive(Debug, Clone, PartialEq)]
pub struct Chunk {
    pub entry_id: u64,
    pub date: Option<String>,
    pub title: String,
    pub ord: u32,
    pub text: String,
    pub sha: String,
    pub preview: String,
}

/// An entry's pieces: its body split at its `##` headings, then cut; each piece opens with
/// `date - title - heading` so the model knows where it stands.
pub fn chunks_of(entry_id: u64, date: Option<&str>, title: &str, body: &str) -> Vec<Chunk> {
    let mut sections: Vec<(String, String)> = Vec::new();
    let mut heading = String::new();
    let mut text = String::new();
    for line in body.lines() {
        if let Some(h) = line.strip_prefix("## ") {
            if !text.trim().is_empty() {
                sections.push((heading.clone(), std::mem::take(&mut text)));
            }
            heading = h.trim().to_string();
            text.clear();
        } else {
            text.push_str(line);
            text.push('\n');
        }
    }
    if !text.trim().is_empty() {
        sections.push((heading, text));
    }
    let mut out = Vec::new();
    for (heading, text) in sections {
        let head = [date.unwrap_or(""), title, heading.as_str()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" - ");
        for piece in pieces(&text, MAX.saturating_sub(head.chars().count() + 1), OVERLAP) {
            let full = format!("{head}\n{piece}");
            let preview: String = piece.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(240).collect();
            out.push(Chunk { entry_id, date: date.map(str::to_string), title: title.to_string(), ord: out.len() as u32, sha: sha(&full), text: full, preview });
        }
    }
    out
}

// ---------- vectors ----------

pub fn to_bytes(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

pub fn from_bytes(b: &[u8]) -> Vec<f32> {
    b.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
}

pub fn normalized(mut v: Vec<f32>) -> Vec<f32> {
    let len = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if len > 0.0 {
        v.iter_mut().for_each(|x| *x /= len);
    }
    v
}

fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

// ---------- the index ----------

/// What a refresh did.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Refreshed {
    pub chunks: usize,
    pub added: usize,
    pub changed: usize,
    pub gone: usize,
    pub embedded: usize,
}

fn sql(what: &'static str) -> impl Fn(mysql::Error) -> String {
    move |_| format!("{what} did not work in the memory database.")
}

/// Makes the index equal the diary: pieces added, changed or removed, and a vector for every text
/// that has none for this model. `progress(done, total)` hears the embedding.
pub fn refresh(conn: &mut impl Queryable, embedder: &mut dyn Embed, progress: &mut dyn FnMut(usize, usize)) -> Result<Refreshed, String> {
    let rows: Vec<(u64, Option<String>, String, String)> = conn
        .query("SELECT id, DATE_FORMAT(entry_date, '%Y-%m-%d'), title, body FROM diary_entries")
        .map_err(sql("Reading the diary"))?;
    let want: Vec<Chunk> = rows.iter().flat_map(|(id, date, title, body)| chunks_of(*id, date.as_deref(), title, body)).collect();
    let have: Vec<(u64, u64, u32, String, u8)> = conn.query("SELECT id, entry_id, ord, text_sha, chunker FROM recall_chunks").map_err(sql("Reading the index"))?;
    let have_by: BTreeMap<(u64, u32), (u64, String, u8)> = have.into_iter().map(|(id, e, o, s, c)| ((e, o), (id, s, c))).collect();
    let want_keys: BTreeSet<(u64, u32)> = want.iter().map(|c| (c.entry_id, c.ord)).collect();
    let mut out = Refreshed { chunks: want.len(), ..Refreshed::default() };
    for ((entry, ord), (id, _, _)) in &have_by {
        if !want_keys.contains(&(*entry, *ord)) {
            conn.exec_drop("DELETE FROM recall_chunks WHERE id = ?", (id,)).map_err(sql("Tidying the index"))?;
            out.gone += 1;
        }
    }
    for c in &want {
        match have_by.get(&(c.entry_id, c.ord)) {
            Some((_, s, k)) if *s == c.sha && *k == CHUNKER => {}
            Some((id, _, _)) => {
                conn.exec_drop(
                    "UPDATE recall_chunks SET entry_date = ?, title = ?, text_sha = ?, preview = ?, chunker = ? WHERE id = ?",
                    (&c.date, &c.title, &c.sha, &c.preview, CHUNKER, id),
                )
                .map_err(sql("Updating the index"))?;
                out.changed += 1;
            }
            None => {
                conn.exec_drop(
                    "INSERT INTO recall_chunks (entry_id, entry_date, title, ord, text_sha, preview, chunker) VALUES (?, ?, ?, ?, ?, ?, ?)",
                    (c.entry_id, &c.date, &c.title, c.ord, &c.sha, &c.preview, CHUNKER),
                )
                .map_err(sql("Adding to the index"))?;
                out.added += 1;
            }
        }
    }
    let model = embedder.model().to_string();
    let known: BTreeSet<String> = conn
        .exec::<String, _, _>("SELECT text_sha FROM recall_vectors WHERE model = ?", (&model,))
        .map_err(sql("Reading the vectors"))?
        .into_iter()
        .collect();
    let mut missing: Vec<&Chunk> = Vec::new();
    let mut seen = BTreeSet::new();
    for c in &want {
        if !known.contains(&c.sha) && seen.insert(c.sha.clone()) {
            missing.push(c);
        }
    }
    let total = missing.len();
    for batch in missing.chunks(16) {
        let texts: Vec<String> = batch.iter().map(|c| c.text.clone()).collect();
        let vectors = embedder.embed(&texts, false)?;
        for (c, v) in batch.iter().zip(vectors) {
            conn.exec_drop(
                "INSERT IGNORE INTO recall_vectors (text_sha, model, dims, vector) VALUES (?, ?, ?, ?)",
                (&c.sha, &model, v.len() as u16, to_bytes(&v)),
            )
            .map_err(sql("Saving a vector"))?;
            out.embedded += 1;
        }
        progress(out.embedded, total);
    }
    // a vector no piece names any more is dropped (a whole run only sees them all)
    conn.query_drop("DELETE v FROM recall_vectors v LEFT JOIN recall_chunks c ON c.text_sha = v.text_sha WHERE c.id IS NULL").map_err(sql("Tidying the vectors"))?;
    Ok(out)
}

/// One entry near a question: its row id, how near its nearest piece is, and that piece's preview.
#[derive(Debug, Clone, PartialEq)]
pub struct Near {
    pub entry_id: u64,
    pub score: f32,
    pub preview: String,
}

/// The entries whose best piece is nearest the question, nearest first.
pub fn nearest(conn: &mut impl Queryable, embedder: &mut dyn Embed, question: &str, limit: usize) -> Result<Vec<Near>, String> {
    let q = embedder.embed(&[question.to_string()], true)?.into_iter().next().ok_or("The model gave no vector.")?;
    let rows: Vec<(u64, String, Vec<u8>)> = conn
        .exec("SELECT c.entry_id, c.preview, v.vector FROM recall_chunks c JOIN recall_vectors v ON v.text_sha = c.text_sha AND v.model = ?", (embedder.model(),))
        .map_err(sql("Reading the vectors"))?;
    Ok(rank_near(&q, rows, limit))
}

/// Pure: each entry's best piece, best first.
pub fn rank_near(q: &[f32], rows: Vec<(u64, String, Vec<u8>)>, limit: usize) -> Vec<Near> {
    let mut best: BTreeMap<u64, Near> = BTreeMap::new();
    for (entry_id, preview, bytes) in rows {
        let score = dot(q, &from_bytes(&bytes));
        if best.get(&entry_id).is_none_or(|b| score > b.score) {
            best.insert(entry_id, Near { entry_id, score, preview });
        }
    }
    let mut out: Vec<Near> = best.into_values().collect();
    out.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    out.truncate(limit);
    out
}

// ---------- where the model lives (meaning_models.rs downloads it) ----------

/// Castle's own folder for the models and ONNX Runtime, beside its database engine and its Node.
pub fn home() -> std::path::PathBuf {
    if let Some(dir) = std::env::var_os("CASTLE_MODELS_HOME").filter(|v| !v.is_empty()) {
        return std::path::PathBuf::from(dir);
    }
    #[cfg(target_os = "macos")]
    if let Some(user) = std::env::var_os("HOME") {
        return std::path::PathBuf::from(user).join("Library/Application Support/MemoryCore Castle/models");
    }
    let local = std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    local.join(crate::edition::current().data_folder()).join("models")
}

/// The member's chosen model, from `models/active.json` (`{"model": "e5-small", "runtime": "<path>"}`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Active {
    pub model: String,
    pub runtime: std::path::PathBuf,
}

/// The chosen model when all its files are on disk: the choice, its spec and its folder.
pub fn active() -> Option<(Active, ModelSpec, std::path::PathBuf)> {
    let text = std::fs::read_to_string(home().join("active.json")).ok()?;
    let mut active: Active = serde_json::from_str(&text).ok()?;
    // the library an older Castle wrote down is never loaded: only the one this Castle pins
    // (ONNX Runtime 1.22.1 stopped the whole of Castle when it opened the model on some PCs)
    active.runtime = crate::meaning_models::runtime_path()?;
    let spec = spec(&active.model)?;
    let folder = home().join(spec.name);
    (active.runtime.is_file() && folder.join("model.onnx").is_file() && folder.join("tokenizer.json").is_file()).then_some((active, spec, folder))
}

static MODEL: std::sync::Mutex<Option<Onnx>> = std::sync::Mutex::new(None);

/// Lets go of the loaded model (before its files are removed).
pub fn unload() {
    if let Ok(mut guard) = MODEL.lock() {
        *guard = None;
    }
}

/// The chosen model, loaded once for this process (the door's run, or the app's lifetime).
pub fn loaded() -> Option<std::sync::MutexGuard<'static, Option<Onnx>>> {
    let mut guard = MODEL.lock().ok()?;
    let (active, spec, folder) = active()?;
    if guard.as_ref().is_none_or(|m| m.spec.name != spec.name) {
        *guard = Some(Onnx::load(&active.runtime, &folder, spec).ok()?);
    }
    Some(guard)
}

/// The meaning half of one recall: the index brought level first (seconds after a new entry), then
/// the nearest entries. None when meaning is off or fails - the words still answer.
pub fn near_for(conn: &mut impl Queryable, question: &str) -> Option<Vec<Near>> {
    let mut guard = loaded()?;
    let model = guard.as_mut()?;
    refresh(conn, model, &mut |_, _| {}).ok()?;
    nearest(conn, model, question, NEAREST).ok()
}

// ---------- the real model ----------

/// ONNX Runtime allows one environment per process: it is made the first time a model loads and
/// shared by every model after (a member who switches models in one session needs the second).
fn environment(runtime: &Path) -> Result<&'static ort::environment::Environment, String> {
    static ENV: std::sync::OnceLock<Result<ort::environment::Environment, String>> = std::sync::OnceLock::new();
    ENV.get_or_init(|| {
        ort::init_from(runtime).map_err(|e| format!("ONNX Runtime could not be loaded: {e}"))?.build().map_err(|e| format!("ONNX Runtime did not start: {e}"))
    })
    .as_ref()
    .map_err(Clone::clone)
}

/// ONNX Runtime with one model loaded, on the processor. Loaded once and kept.
pub struct Onnx {
    spec: ModelSpec,
    session: ort::session::Session,
    tokenizer: tokenizers::Tokenizer,
    token_types: bool,
}

impl Onnx {
    /// `runtime` is the downloaded ONNX Runtime library, `folder` the model's own folder
    /// (model.onnx and tokenizer.json).
    pub fn load(runtime: &Path, folder: &Path, spec: ModelSpec) -> Result<Onnx, String> {
        let env = environment(runtime)?;
        let threads = std::thread::available_parallelism().map(|n| n.get().clamp(1, 8)).unwrap_or(4);
        let session = ort::session::Session::builder(env)
            .map_err(|e| format!("The model could not be prepared: {e}"))?
            .with_intra_threads(threads)
            .map_err(|e| format!("The model could not be prepared: {e}"))?
            .commit_from_file(folder.join("model.onnx"))
            .map_err(|e| format!("The model could not be opened: {e}"))?;
        let token_types = session.inputs().iter().any(|i| i.name() == "token_type_ids");
        let mut tokenizer = tokenizers::Tokenizer::from_file(folder.join("tokenizer.json")).map_err(|e| format!("The tokenizer could not be read: {e}"))?;
        tokenizer
            .with_truncation(Some(tokenizers::TruncationParams { max_length: spec.max_tokens, ..Default::default() }))
            .map_err(|e| format!("The tokenizer could not be set: {e}"))?;
        tokenizer.with_padding(Some(tokenizers::PaddingParams::default()));
        Ok(Onnx { spec, session, tokenizer, token_types })
    }
}

impl Embed for Onnx {
    fn model(&self) -> &str {
        self.spec.name
    }

    fn embed(&mut self, texts: &[String], query: bool) -> Result<Vec<Vec<f32>>, String> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }
        let prefix = if query { self.spec.query } else { self.spec.passage };
        let input: Vec<String> = texts.iter().map(|t| format!("{prefix}{t}")).collect();
        let enc = self.tokenizer.encode_batch(input, true).map_err(|e| format!("The text could not be read by the tokenizer: {e}"))?;
        let rows = enc.len();
        let cols = enc.iter().map(|e| e.get_ids().len()).max().unwrap_or(0);
        let mut ids = vec![0i64; rows * cols];
        let mut mask = vec![0i64; rows * cols];
        for (r, e) in enc.iter().enumerate() {
            for (c, (&id, &m)) in e.get_ids().iter().zip(e.get_attention_mask()).enumerate() {
                ids[r * cols + c] = id as i64;
                mask[r * cols + c] = m as i64;
            }
        }
        let shape = vec![rows as i64, cols as i64];
        let t = |data: Vec<i64>| ort::value::Tensor::from_array((shape.clone(), data)).map_err(|e| format!("The model's input could not be made: {e}"));
        let mut feed = ort::inputs!["input_ids" => t(ids)?, "attention_mask" => t(mask.clone())?];
        if self.token_types {
            feed.push((std::borrow::Cow::from("token_type_ids"), ort::session::SessionInputValue::from(t(vec![0i64; rows * cols])?)));
        }
        let outputs = self.session.run(feed).map_err(|e| format!("The model did not run: {e}"))?;
        let (dims, data) = outputs[0].try_extract_tensor::<f32>().map_err(|e| format!("The model's answer could not be read: {e}"))?;
        let dims: Vec<usize> = dims.iter().map(|d| *d as usize).collect();
        Ok(pool(&dims, data, &mask, cols, self.spec.cls))
    }
}

/// Token vectors to one vector a text: the first token (CLS) or the mean over the real tokens, then
/// length 1. A model that already pooled (two dimensions) is only normalised.
pub fn pool(dims: &[usize], data: &[f32], mask: &[i64], cols: usize, cls: bool) -> Vec<Vec<f32>> {
    if dims.len() == 2 {
        return data.chunks(dims[1]).map(|v| normalized(v.to_vec())).collect();
    }
    let (rows, tokens, hidden) = (dims[0], dims[1], dims[2]);
    (0..rows)
        .map(|r| {
            let at = |t: usize| &data[(r * tokens + t) * hidden..(r * tokens + t + 1) * hidden];
            let v = if cls {
                at(0).to_vec()
            } else {
                let mut sum = vec![0f32; hidden];
                let mut n = 0f32;
                for t in 0..tokens.min(cols) {
                    if mask[r * cols + t] != 0 {
                        sum.iter_mut().zip(at(t)).for_each(|(s, x)| *s += x);
                        n += 1.0;
                    }
                }
                sum.iter().map(|s| s / n.max(1.0)).collect()
            };
            normalized(v)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_text_is_one_piece_and_a_long_one_overlaps() {
        assert_eq!(pieces("Hello there.", 1500, 200), vec!["Hello there."]);
        assert!(pieces("   ", 1500, 200).is_empty());
        let para = "One sentence here. ".repeat(40);
        let long = format!("{para}\n\n{para}\n\n{para}");
        let cut = pieces(&long, 300, 50);
        assert!(cut.len() > 3);
        assert!(cut.iter().all(|p| p.chars().count() <= 300 + 50 + 2), "a piece stays near its size");
        let tail: String = cut[0].chars().rev().take(50).collect::<Vec<_>>().into_iter().rev().collect();
        assert!(cut[1].starts_with(&tail), "the next piece opens with the last characters of the one before");
    }

    #[test]
    fn an_entry_is_cut_at_its_headings_and_each_piece_knows_where_it_stands() {
        let c = chunks_of(7, Some("2026-11-02"), "The green tests", "Intro line.\n## Night\nWe stayed up.\n## Morning\nCoffee.");
        assert_eq!(c.len(), 3);
        assert_eq!(c[1].text, "2026-11-02 - The green tests - Night\nWe stayed up.");
        assert_eq!(c[0].ord, 0);
        assert_eq!(c[2].ord, 2);
        assert_eq!(c[1].sha, sha(&c[1].text));
        assert_eq!(c[1].preview, "We stayed up.");
    }

    #[test]
    fn the_same_words_give_the_same_sha() {
        let a = chunks_of(1, None, "T", "Same words.");
        let b = chunks_of(2, None, "T", "Same words.");
        assert_eq!(a[0].sha, b[0].sha);
    }

    #[test]
    fn a_vector_round_trips_and_is_length_one() {
        let v = normalized(vec![3.0, 4.0]);
        assert!((v[0] - 0.6).abs() < 1e-6 && (v[1] - 0.8).abs() < 1e-6);
        assert_eq!(from_bytes(&to_bytes(&v)), v);
    }

    #[test]
    fn each_entry_keeps_its_nearest_piece() {
        let q = vec![1.0, 0.0];
        let rows = vec![
            (1, "far".into(), to_bytes(&[0.0, 1.0])),
            (1, "near".into(), to_bytes(&[0.9, 0.1])),
            (2, "middle".into(), to_bytes(&[0.5, 0.5])),
        ];
        let near = rank_near(&q, rows, 10);
        assert_eq!(near.iter().map(|n| n.entry_id).collect::<Vec<_>>(), vec![1, 2]);
        assert_eq!(near[0].preview, "near");
    }

    #[test]
    fn mean_pooling_counts_only_the_real_tokens_and_cls_takes_the_first() {
        // one text, three tokens (the last is padding), two dims
        let data = [1.0, 0.0, 3.0, 0.0, 100.0, 100.0];
        let mask = [1, 1, 0];
        let mean = pool(&[1, 3, 2], &data, &mask, 3, false);
        assert_eq!(mean[0], vec![1.0, 0.0], "the padding is left out, then length 1");
        let cls = pool(&[1, 3, 2], &data, &mask, 3, true);
        assert_eq!(cls[0], vec![1.0, 0.0]);
        let pooled = pool(&[1, 2], &[0.0, 2.0], &[1], 1, false);
        assert_eq!(pooled[0], vec![0.0, 1.0]);
    }

    #[test]
    fn both_models_are_known_with_their_prefixes() {
        assert_eq!(spec("e5-small").unwrap().query, "query: ");
        assert!(spec("bge-m3").unwrap().cls);
        assert!(spec("nope").is_none());
    }
}

#[cfg(test)]
mod live_tests {
    use super::*;

    /// A stand-in model that counts every text it is asked to read.
    struct Counting {
        read: usize,
    }
    impl Embed for Counting {
        fn model(&self) -> &str {
            "counting"
        }
        fn embed(&mut self, texts: &[String], _query: bool) -> Result<Vec<Vec<f32>>, String> {
            self.read += texts.len();
            Ok(texts.iter().map(|t| normalized(vec![t.len() as f32, 1.0])).collect())
        }
    }

    /// Opt-in, isolated database (CASTLE_TEST_DB=port:admin:password): a text goes through the model
    /// once, a changed entry is read again alone, a deleted one leaves the index, and a recall with no
    /// model on disk answers by words and says so.
    #[test]
    #[ignore]
    fn a_text_is_read_once_and_the_index_follows_the_diary() {
        let spec = std::env::var("CASTLE_TEST_DB").expect("CASTLE_TEST_DB=port:admin:password");
        let mut bits = spec.splitn(3, ':');
        let port = bits.next().unwrap().parse().unwrap();
        let admin = bits.next().unwrap();
        let pw = bits.next().unwrap_or("");
        let access = crate::memdb::provision(port, admin, pw, &format!("Meaning Test {}", std::process::id())).unwrap();
        let mut c = crate::memdb::open(&access).unwrap();
        crate::memdb::migrate(&mut c).unwrap();
        c.exec_drop("INSERT INTO diary_entries (entry_date, title, body) VALUES (?, ?, ?)", ("2026-11-01", "Garden", "We planted tomatoes.")).unwrap();
        c.exec_drop("INSERT INTO diary_entries (entry_date, title, body) VALUES (?, ?, ?)", ("2026-11-02", "Build", "The build passed.")).unwrap();
        let mut m = Counting { read: 0 };
        let first = refresh(&mut c, &mut m, &mut |_, _| {}).unwrap();
        assert_eq!((first.chunks, first.added, first.embedded, m.read), (2, 2, 2, 2));
        let again = refresh(&mut c, &mut m, &mut |_, _| {}).unwrap();
        assert_eq!((again.added, again.embedded, m.read), (0, 0, 2), "nothing read twice");
        c.query_drop("UPDATE diary_entries SET body = 'We planted tomatoes and basil.' WHERE title = 'Garden'").unwrap();
        let changed = refresh(&mut c, &mut m, &mut |_, _| {}).unwrap();
        assert_eq!((changed.changed, changed.embedded, m.read), (1, 1, 3), "only the changed piece is read");
        c.query_drop("DELETE FROM diary_entries WHERE title = 'Build'").unwrap();
        let gone = refresh(&mut c, &mut m, &mut |_, _| {}).unwrap();
        assert_eq!(gone.gone, 1);
        let vectors: u64 = c.query_first("SELECT COUNT(*) FROM recall_vectors").unwrap().unwrap();
        assert_eq!(vectors, 1, "a vector no piece names is dropped");
        let near = nearest(&mut c, &mut m, "tomatoes", 5).unwrap();
        assert_eq!(near.len(), 1);
        let empty = std::env::temp_dir().join(format!("castle-no-models-{}", std::process::id()));
        std::env::set_var("CASTLE_MODELS_HOME", &empty);
        let (found, how) = crate::recall::recall_rows(&mut c, &["planted tomatoes".into()], None, None, 5);
        assert_eq!(found[0].title, "Garden");
        assert!(how.starts_with("by words - meaning is off"));
    }
}
