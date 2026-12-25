//! The engine as Castle's helper: `castle-engine serve --parent <pid> [--port <n>]`.
//!
//! A small HTTP door on 127.0.0.1 only, standard library only, one ask at a time. It speaks the shape of Ollama's
//! `/api/chat` (the request's `model`, `messages`, `options.num_ctx`; the answer's `message.content`,
//! `prompt_eval_count`, `eval_count` and the two durations in nanoseconds), so Castle's brain door talks to it as
//! it talks to a local model today, plus `state`: the file on the SSD where what was read is kept between talks.
//!
//! It ends when Castle ends (its process handle signals) or after 30 minutes with no ask. Its first line on
//! stdout says where it listens: `{"ok":true,"port":N}`.
//!
//! The engine listens for the house: `castle-engine serve --listen [--port 11500] --models <dir>`, so
//! another computer at home can serve the model to Castle over the home network. No `--parent` is
//! needed and no parent is watched; it binds `0.0.0.0` (port 11500 when not given) and talks only to a peer on this
//! computer or the home network (IPv4 10/8, 172.16/12, 192.168/16, loopback; IPv6 ::1, fc00::/7, fe80::/10): any
//! other peer is closed without a word. `GET /api/models` lists the models in the folder by their short names (a
//! split model once), and a request's `model` is such a NAME, found only inside that folder: a path from the wire
//! (`..`, a separator, a drive or an absolute path) is refused. A `state` is a bare name too, kept in
//! `<models>/state/`. After 30 minutes with no ask the model is unloaded (the card and RAM are freed) but the door
//! stays open, and the next ask loads it again. Only the standard library is used on this path, so it builds on
//! Linux as well. The first stdout line is the same `{"ok":true,"port":N}`.

use crate::engine::{self, Context, Model, Sampler, Token};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{IpAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The port the engine listens on for the house when `--port` is not given.
pub const HOUSE_PORT: u16 = 11500;

/// How the engine was asked to serve (pure parse of `serve`'s arguments).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    /// Castle's helper: 127.0.0.1, ends with its parent or after IDLE; a model is a full path.
    Parent { parent: u32, port: u16 },
    /// For the house: 0.0.0.0, home peers only, models by name from one folder; unloads after IDLE.
    Listen { port: u16, models: PathBuf },
}

/// `serve`'s arguments read (pure): `--listen [--port N] --models <dir>` or `--parent <pid> [--port N]`.
pub fn parse_args(args: &[String]) -> Result<Mode, String> {
    let get = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let port = |default: u16| -> Result<u16, String> {
        match get("--port") {
            Some(p) => p.parse().map_err(|_| format!("--port {p} is not a port")),
            None => Ok(default),
        }
    };
    if args.iter().any(|a| a == "--listen") {
        let models = get("--models").filter(|m| !m.starts_with("--")).ok_or("--models <dir> is needed with --listen")?;
        return Ok(Mode::Listen { port: port(HOUSE_PORT)?, models: PathBuf::from(models) });
    }
    let parent: u32 = get("--parent").and_then(|p| p.parse().ok()).ok_or("--parent <pid> is needed (or --listen --models <dir>)")?;
    Ok(Mode::Parent { parent, port: port(0)? })
}

/// Whether a peer may talk to the engine for the house (pure): this computer or the home network only.
pub fn peer_allowed(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_loopback() || v4.is_private(),
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return peer_allowed(IpAddr::V4(v4));
            }
            let first = v6.segments()[0];
            v6.is_loopback() || (first & 0xfe00) == 0xfc00 || (first & 0xffc0) == 0xfe80
        }
    }
}

/// The model files among a folder's file names (pure): `.gguf` files, a
/// split model by its first part only, sorted.
pub fn models_in(names: &[String]) -> Vec<String> {
    let mut out: Vec<String> = names
        .iter()
        .filter(|n| n.to_ascii_lowercase().ends_with(".gguf"))
        .filter(|n| !n.contains("-of-") || n.contains("-00001-of-"))
        .cloned()
        .collect();
    out.sort();
    out
}

/// A model's short name (pure): the file's name without `.gguf` and its
/// split part.
pub fn short_name(model: &str) -> String {
    let name = model.rsplit(['\\', '/']).next().unwrap_or(model);
    let name = name.strip_suffix(".gguf").unwrap_or(name);
    match name.find("-00001-of-") {
        Some(at) => name[..at].to_string(),
        None => name.to_string(),
    }
}

/// Whether a name from the wire is a bare name (pure): never empty, never `..`, a separator, a drive or a path.
pub fn bare_name(name: &str) -> bool {
    !name.trim().is_empty()
        && !name.contains("..")
        && !name.contains(['/', '\\', ':', '\0'])
        && !Path::new(name).is_absolute()
        && Path::new(name).components().count() == 1
        && matches!(Path::new(name).components().next(), Some(std::path::Component::Normal(_)))
}

/// The model file a name from the wire means among a folder's file names (pure): its short name or its own file
/// name, only when it is a bare name and one of the folder's models.
pub fn resolve_in(names: &[String], given: &str) -> Option<String> {
    if !bare_name(given) {
        return None;
    }
    models_in(names).into_iter().find(|f| f == given || short_name(f) == given)
}

/// The file names in a folder (files only).
fn file_names(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .map(|rd| rd.flatten().filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default()
}

/// The models in a folder by their short names (a split model once), sorted.
pub fn listing(dir: &Path) -> Vec<String> {
    models_in(&file_names(dir)).iter().map(|f| short_name(f)).collect()
}

/// The model a request names: a full path from Castle (`--parent`), or a name found only inside the house's
/// models folder (`--listen`).
pub fn resolve_model(models: Option<&Path>, given: &str) -> Result<PathBuf, String> {
    match models {
        None => Ok(PathBuf::from(given)),
        Some(dir) => {
            if !bare_name(given) {
                return Err(format!("model {given:?} must be a name from /api/models, not a path"));
            }
            resolve_in(&file_names(dir), given).map(|f| dir.join(f)).ok_or_else(|| format!("no model {given:?} in the house"))
        }
    }
}

/// The state file a request names: a full path from Castle (`--parent`), or a bare name kept in
/// `<models>/state/` (`--listen`).
pub fn resolve_state(models: Option<&Path>, given: &str) -> Result<PathBuf, String> {
    match models {
        None => Ok(PathBuf::from(given)),
        Some(dir) if bare_name(given) => Ok(dir.join("state").join(given)),
        Some(_) => Err(format!("state {given:?} must be a name, not a path")),
    }
}

/// With no ask for this long the helper ends and frees the card and RAM.
pub const IDLE: Duration = Duration::from_secs(30 * 60);
/// The most a request body may be.
const BODY_MOST: usize = 32 * 1024 * 1024;
/// How many tokens may be written in one answer when the ask does not say.
const WRITE_MOST: usize = 1024;

/// A loaded model and its working memory; the context is listed first, so it is dropped before its model.
struct Loaded {
    ctx: Context,
    model: Model,
    path: PathBuf,
    window: u32,
    /// Half-size memory: the window's keys and values at 8 bits (Task 94.5b).
    half: bool,
    /// The words the context holds now, in order.
    held: Vec<Token>,
}

#[derive(Default)]
pub struct Engine {
    loaded: Option<Loaded>,
    /// The house's models folder (`--listen`): models and states are then names inside it, never paths.
    models: Option<PathBuf>,
}

/// The tokens the model may keep from what it holds for a new prompt (pure): all it holds when that is a prefix of
/// the prompt, else none (a recurrent layer cannot be cut part-way, so a partial match is read again from a saved
/// state or from the start).
pub fn reusable(held: &[Token], prompt: &[Token]) -> usize {
    if !held.is_empty() && held.len() < prompt.len() && prompt[..held.len()] == *held {
        held.len()
    } else {
        0
    }
}

/// Where a turn's state is saved (pure): the end of the talk before the reply's opener, when the closed talk is a
/// true start of the prompt; else the whole prompt.
pub fn state_point(closed: &[Token], prompt: &[Token]) -> usize {
    if !closed.is_empty() && closed.len() < prompt.len() && prompt[..closed.len()] == *closed {
        closed.len()
    } else {
        prompt.len()
    }
}

/// The prompt with the thinking skipped (pure): an empty thought where the answer opens, as Qwen's own templates
/// write it when thinking is off, so it answers at once instead of spending hundreds of tokens thinking first.
pub fn without_thinking(prompt: &str) -> String {
    let trimmed = prompt.trim_end_matches('\n');
    if trimmed.ends_with("<think>") {
        format!("{trimmed}\n\n</think>\n\n")
    } else if prompt.ends_with("assistant\n") {
        format!("{prompt}<think>\n\n</think>\n\n")
    } else {
        prompt.to_string()
    }
}

/// The answer as Castle's reply reader reads it (pure): a prompt that opens the thinking (`<think>`) has the tag
/// put back in front, so the thinking is dropped there as for any brain.
pub fn answer_text(prompt: &str, written: &str) -> String {
    if prompt.trim_end().ends_with("<think>") && !written.contains("<think>") {
        format!("<think>\n{written}")
    } else {
        written.to_string()
    }
}

impl Engine {
    /// The engine for the house: models and states are names inside `models`.
    pub fn for_house(models: PathBuf) -> Engine {
        Engine { loaded: None, models: Some(models) }
    }

    /// The model file a request names (its `model`).
    fn model_of(&self, body: &Value) -> Result<PathBuf, String> {
        let given = body.get("model").and_then(Value::as_str).ok_or("model (the .gguf path, or its name in the house) is needed")?;
        resolve_model(self.models.as_deref(), given)
    }

    /// A model as it is said back: its full path to Castle, its short name to the house.
    fn shown(&self, path: &Path) -> String {
        match self.models {
            Some(_) => short_name(&path.display().to_string()),
            None => path.display().to_string(),
        }
    }

    /// Whether a model is loaded now.
    pub fn is_loaded(&self) -> bool {
        self.loaded.is_some()
    }

    /// The model and its context freed (the card and RAM), the engine itself kept.
    pub fn unload(&mut self) {
        self.loaded = None;
    }

    fn ensure(&mut self, path: &Path, window: u32, half: bool) -> Result<&mut Loaded, String> {
        let same = self.loaded.as_ref().is_some_and(|l| l.path == path && l.window == window && l.half == half);
        if !same {
            self.loaded = None; // the old context and model are freed first
            let model = Model::load(path, 999, true)?;
            // a window larger than the card's free memory keeps its memory in RAM (slower, but it fits)
            let need = window as u64 * engine::kv_bytes(model.kv_bytes_per_token(), half);
            let (card, _) = engine::free_memory();
            let ctx = Context::with_options(&model, window, 0, need + need / 10 < card, half)?;
            self.loaded = Some(Loaded { ctx, model, path: path.to_path_buf(), window, half, held: Vec::new() });
        }
        Ok(self.loaded.as_mut().expect("loaded"))
    }

    /// One `/api/chat` ask.
    pub fn chat(&mut self, body: &Value) -> Result<Value, String> {
        self.chat_with(body, &mut |_| {})
    }

    /// One `/api/chat` ask, each written piece of the answer handed to `on_piece` as it comes (streaming):
    /// whole characters only, the thinking included as written (Castle hides it).
    pub fn chat_with(&mut self, body: &Value, on_piece: &mut dyn FnMut(&str)) -> Result<Value, String> {
        let path = self.model_of(body)?;
        let shown = self.shown(&path);
        let window = body.pointer("/options/num_ctx").and_then(Value::as_u64).unwrap_or(16_384) as u32;
        let most = body.pointer("/options/num_predict").and_then(Value::as_u64).map_or(WRITE_MOST, |n| n as usize);
        let state = match body.get("state").and_then(Value::as_str) {
            Some(s) => Some(resolve_state(self.models.as_deref(), s)?),
            None => None,
        };
        let half = body.pointer("/options/kv_q8").and_then(Value::as_bool).unwrap_or(false);
        let messages: Vec<(String, String)> = body
            .get("messages")
            .and_then(Value::as_array)
            .ok_or("messages are needed")?
            .iter()
            .filter_map(|m| Some((m.get("role")?.as_str()?.to_string(), m.get("content")?.as_str()?.to_string())))
            .collect();
        let l = self.ensure(&path, window, half)?;
        // `think` true lets it think before it answers; off by default, it costs a local brain half a minute
        let think = body.get("think").and_then(Value::as_bool).unwrap_or(false);
        let prompt = if think { l.model.prompt(&messages) } else { without_thinking(&l.model.prompt(&messages)) };
        let tokens = l.model.tokenize(&prompt);
        if tokens.len() >= window as usize {
            return Err(format!("the talk ({} tokens) is longer than the window ({window})", tokens.len()));
        }

        // what it already holds, else what the SSD kept, else from the start
        let mut kept = reusable(&l.held, &tokens);
        if kept == 0 {
            l.ctx.clear();
            if let Some(saved) = state.as_ref().filter(|p| p.is_file()).and_then(|p| l.ctx.load(p).ok()) {
                kept = reusable(&saved, &tokens);
                if kept == 0 {
                    l.ctx.clear();
                }
            }
        }
        // the state is saved where the talk ends, before the reply's opener: the template writes a past
        // answer without the empty thought it was written after, so the next turn's prompt continues the talk from
        // there, never from the opener
        let closed = l.model.tokenize(&l.model.prompt_with(&messages, false));
        let split = state_point(&closed, &tokens).max(kept);
        let t = Instant::now();
        l.held.clear();
        l.ctx.read(&tokens[kept..split], kept)?;
        // what was read is kept on the SSD now, before the answer is written: the next turn begins with exactly these words
        if let Some(s) = &state {
            if let Some(dir) = s.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = l.ctx.save(s, &tokens[..split]);
        }
        if split < tokens.len() {
            l.ctx.read(&tokens[split..], split)?;
        }
        let read_ns = t.elapsed().as_nanos() as u64;
        l.held = tokens.clone();

        let t = Instant::now();
        let mut sampler = Sampler::new(body.pointer("/options/seed").and_then(Value::as_u64).unwrap_or(0) as u32);
        let mut out = Vec::new();
        let mut pending = Vec::new();
        let mut written = 0usize;
        // a prompt that opens the thinking gets its tag back in the stream too, as in the whole answer
        if answer_text(&prompt, "") != "" {
            on_piece("<think>\n");
        }
        for _ in 0..most {
            if l.held.len() + 1 >= window as usize {
                break;
            }
            let tok = sampler.next(&l.ctx);
            if l.model.is_end(tok) {
                break;
            }
            let piece = l.model.piece(tok);
            out.extend(&piece);
            pending.extend(piece);
            let text = take_utf8(&mut pending);
            if !text.is_empty() {
                on_piece(&text);
            }
            let at = l.held.len();
            l.held.push(tok);
            written += 1;
            l.ctx.read(&[tok], at)?;
        }
        let write_ns = t.elapsed().as_nanos() as u64;
        let text = answer_text(&prompt, &String::from_utf8_lossy(&out));
        Ok(json!({
            "model": shown,
            "message": { "role": "assistant", "content": text },
            "done": true,
            "prompt_eval_count": tokens.len() - kept,
            "prompt_tokens": tokens.len(),
            "eval_count": written,
            "prompt_eval_duration": read_ns,
            "eval_duration": write_ns,
            "window": window,
        }))
    }

    /// What a model can hold on this PC (Task 94.5): its own limit, what one token of window costs, and the PC's free
    /// card and RAM memory with the model loaded; `reachable` is the largest window that fits (the current window's
    /// memory counted back in, a tenth kept spare), never above the model's limit.
    pub fn info(&mut self, body: &Value) -> Result<Value, String> {
        let path = self.model_of(body)?;
        let window = body.get("window").and_then(Value::as_u64).map_or_else(|| self.loaded.as_ref().map_or(16_384, |l| l.window), |w| w as u32);
        let half = body.get("half").and_then(Value::as_bool).unwrap_or(false);
        let l = self.ensure(&path, window, half)?;
        let per = engine::kv_bytes(l.model.kv_bytes_per_token(), half).max(1);
        let trained = l.model.trained_window().max(0) as u64;
        let (card, ram) = engine::free_memory();
        let room = card + ram + l.window as u64 * per;
        let reachable = (room - room / 10) / per;
        Ok(json!({ "ok": true, "trained": trained, "perToken": per, "cardFree": card, "ramFree": ram, "window": l.window, "half": half, "reachable": reachable.min(trained) }))
    }

    /// What it has loaded now.
    pub fn health(&self) -> Value {
        match &self.loaded {
            Some(l) => json!({ "ok": true, "model": self.shown(&l.path), "window": l.window, "trained": l.model.trained_window(), "held": l.held.len() }),
            None => json!({ "ok": true, "model": null }),
        }
    }

    /// One ask by its path (POST bodies are JSON).
    pub fn handle(&mut self, path: &str, body: &Value) -> Result<Value, String> {
        match path {
            "/health" => Ok(self.health()),
            "/api/chat" => self.chat(body),
            "/info" => self.info(body),
            "/api/models" => match &self.models {
                Some(dir) => Ok(json!({ "models": listing(dir) })),
                None => Err("no door /api/models (the engine lists models with --listen --models <dir>)".into()),
            },
            "/state/drop" => {
                let p = body.get("state").and_then(Value::as_str).ok_or("state is needed")?;
                let p = resolve_state(self.models.as_deref(), p)?;
                match std::fs::remove_file(&p) {
                    Ok(()) => Ok(json!({ "ok": true, "dropped": true })),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(json!({ "ok": true, "dropped": false })),
                    Err(e) => Err(e.to_string()),
                }
            }
            "/unload" => {
                self.loaded = None;
                Ok(json!({ "ok": true }))
            }
            _ => Err(format!("no door {path}")),
        }
    }
}

/// The whole characters at the front of `pending` (pure): a character split across two tokens waits for its rest;
/// bytes that can never be a character are passed on as the replacement mark.
pub fn take_utf8(pending: &mut Vec<u8>) -> String {
    match std::str::from_utf8(pending) {
        Ok(s) => {
            let s = s.to_string();
            pending.clear();
            s
        }
        Err(e) if e.error_len().is_none() => {
            let n = e.valid_up_to();
            let s = String::from_utf8_lossy(&pending[..n]).into_owned();
            pending.drain(..n);
            s
        }
        Err(_) => {
            let s = String::from_utf8_lossy(pending).into_owned();
            pending.clear();
            s
        }
    }
}

/// One HTTP chunk (pure): its length in hex, the bytes, and the line ends; an empty one ends the answer.
pub fn chunk(data: &[u8]) -> Vec<u8> {
    let mut out = format!("{:x}\r\n", data.len()).into_bytes();
    out.extend_from_slice(data);
    out.extend_from_slice(b"\r\n");
    out
}

/// One streamed line (pure): a piece of the answer in Ollama's stream shape, as one NDJSON line.
pub fn stream_line(piece: &str) -> String {
    format!("{}\n", json!({ "message": { "role": "assistant", "content": piece }, "done": false }))
}

/// The request line's path and the JSON body of one HTTP request (pure over the bytes read).
pub fn parse_request(raw: &[u8]) -> Option<(String, usize, usize)> {
    let end = raw.windows(4).position(|w| w == b"\r\n\r\n")?;
    let head = std::str::from_utf8(&raw[..end]).ok()?;
    let path = head.lines().next()?.split_whitespace().nth(1)?.to_string();
    let len = head
        .lines()
        .find_map(|l| l.split_once(':').filter(|(k, _)| k.trim().eq_ignore_ascii_case("content-length")).and_then(|(_, v)| v.trim().parse().ok()))
        .unwrap_or(0);
    Some((path, end + 4, len))
}

fn answer(stream: &mut TcpStream, code: u16, v: &Value) {
    let body = v.to_string();
    let status = if code == 200 { "200 OK" } else { "500 Internal Server Error" };
    let _ = write!(stream, "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
}

/// Whether an ask carries the key (pure): `Authorization: Bearer <key>` in its head. Compared whole, every letter
/// looked at, so how long it takes says nothing.
pub fn has_key(head: &[u8], key: &str) -> bool {
    let head = String::from_utf8_lossy(head);
    let given = head.lines().skip(1).filter_map(|l| l.split_once(':')).find(|(name, _)| name.trim().eq_ignore_ascii_case("authorization")).and_then(|(_, v)| v.trim().strip_prefix("Bearer ")).unwrap_or("");
    !key.is_empty() && given.len() == key.len() && given.bytes().zip(key.bytes()).fold(0, |d, (a, b)| d | (a ^ b)) == 0
}

fn one(engine: &mut Engine, mut stream: TcpStream, key: &str) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    let mut raw = Vec::new();
    let mut buf = [0u8; 64 * 1024];
    let (path, start, len) = loop {
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => return,
            Ok(n) => raw.extend_from_slice(&buf[..n]),
        }
        if let Some(found) = parse_request(&raw) {
            break found;
        }
        if raw.len() > BODY_MOST {
            return;
        }
    };
    // no page of a browser and no other program may use it
    if !has_key(&raw[..start], key) {
        let _ = stream.write_all(b"HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return;
    }
    if len > BODY_MOST {
        return answer(&mut stream, 500, &json!({ "error": "the ask is too large" }));
    }
    while raw.len() < start + len {
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => return,
            Ok(n) => raw.extend_from_slice(&buf[..n]),
        }
    }
    let body: Value = if len == 0 { json!({}) } else { serde_json::from_slice(&raw[start..start + len]).unwrap_or(json!({})) };
    // the words as they are written: Ollama's stream shape, one NDJSON line per piece, the counts last
    if path == "/api/chat" && body.get("stream").and_then(Value::as_bool) == Some(true) {
        let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/x-ndjson\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n");
        let mut sink = stream.try_clone().ok();
        let result = engine.chat_with(&body, &mut |piece| {
            if let Some(s) = sink.as_mut() {
                let _ = s.write_all(&chunk(stream_line(piece).as_bytes()));
                let _ = s.flush();
            }
        });
        let last = match result {
            Ok(mut v) => {
                // the last line carries the counts; its content stays empty (the pieces already said it)
                v["message"]["content"] = json!("");
                v
            }
            Err(e) => json!({ "error": e, "done": true }),
        };
        let _ = stream.write_all(&chunk(format!("{last}\n").as_bytes()));
        let _ = stream.write_all(&chunk(b""));
        return;
    }
    match engine.handle(&path, &body) {
        Ok(v) => answer(&mut stream, 200, &v),
        Err(e) => answer(&mut stream, 500, &json!({ "error": e })),
    }
}

/// Ends the process when Castle (the parent) ends.
#[cfg(windows)]
fn watch_parent(parent: u32) -> Result<(), String> {
    use windows_sys::Win32::System::Threading::{OpenProcess, WaitForSingleObject, INFINITE, PROCESS_SYNCHRONIZE};
    let h = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, parent) };
    if h.is_null() {
        return Err(format!("the parent process {parent} isn't running"));
    }
    let h = h as usize;
    std::thread::spawn(move || {
        unsafe { WaitForSingleObject(h as _, INFINITE) };
        std::process::exit(0);
    });
    Ok(())
}

#[cfg(not(windows))]
fn watch_parent(_parent: u32) -> Result<(), String> {
    Ok(())
}

/// `serve --parent <pid> [--port <n>]` (Castle's helper) or `serve --listen [--port <n>] --models <dir>` (the
/// house).
pub fn run(args: &[String]) -> Result<(), String> {
    let mode = parse_args(args)?;
    let key = std::env::var("CASTLE_ENGINE_KEY").ok().filter(|k| k.len() >= 16).ok_or("CASTLE_ENGINE_KEY (16 letters or more) is needed: the engine answers only an ask that carries it")?;
    let (host, port, house) = match &mode {
        Mode::Parent { parent, port } => {
            watch_parent(*parent)?;
            ("127.0.0.1", *port, false)
        }
        Mode::Listen { port, models } => {
            if !models.is_dir() {
                return Err(format!("--models {} is not a folder", models.display()));
            }
            ("0.0.0.0", *port, true)
        }
    };
    let listener = TcpListener::bind((host, port)).map_err(|e| format!("listen: {e}"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    engine::init();
    println!("{}", json!({ "ok": true, "port": port }));
    let _ = std::io::stdout().flush();
    let mut engine = match mode {
        Mode::Listen { models, .. } => Engine::for_house(models),
        Mode::Parent { .. } => Engine::default(),
    };
    let mut last = Instant::now();
    loop {
        match listener.accept() {
            Ok((stream, peer)) => {
                // the house talks only to this computer and the home network; anyone else is closed without a word
                if house && !peer_allowed(peer.ip()) {
                    drop(stream);
                    continue;
                }
                let _ = stream.set_nonblocking(false);
                one(&mut engine, stream, &key);
                last = Instant::now();
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if last.elapsed() > IDLE {
                    if !house {
                        return Ok(());
                    }
                    // the house keeps its door open: only the model is freed, and the next ask loads it again
                    if engine.is_loaded() {
                        engine.unload();
                    }
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            // a peer that went away before it was taken (a reset) must not close the house's door
            Err(e) if house && matches!(e.kind(), std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::ConnectionAborted | std::io::ErrorKind::Interrupted) => {
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => return Err(format!("accept: {e}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_it_holds_is_kept_only_when_it_is_the_prompts_start() {
        assert_eq!(reusable(&[1, 2, 3], &[1, 2, 3, 4, 5]), 3);
        assert_eq!(reusable(&[1, 2, 9], &[1, 2, 3, 4]), 0, "a partial match is read again");
        assert_eq!(reusable(&[1, 2, 3], &[1, 2, 3]), 0, "the same prompt still reads its last token");
        assert_eq!(reusable(&[], &[1]), 0);
    }

    #[test]
    fn the_state_is_kept_where_the_talk_ends_before_her_opener() {
        assert_eq!(state_point(&[1, 2, 3], &[1, 2, 3, 7, 8]), 3);
        assert_eq!(state_point(&[1, 2, 9], &[1, 2, 3, 7]), 4, "not a true start: the whole prompt");
        assert_eq!(state_point(&[], &[1, 2]), 2);
        assert_eq!(state_point(&[1, 2], &[1, 2]), 2);
    }

    #[test]
    fn thinking_off_closes_an_empty_thought_where_her_answer_opens() {
        assert_eq!(without_thinking("<|im_start|>assistant\n"), "<|im_start|>assistant\n<think>\n\n</think>\n\n");
        assert_eq!(without_thinking("<|im_start|>assistant\n<think>\n"), "<|im_start|>assistant\n<think>\n\n</think>\n\n");
        assert_eq!(without_thinking("User: hi\nAssistant:"), "User: hi\nAssistant:");
    }

    #[test]
    fn an_open_thought_gets_its_tag_back() {
        assert_eq!(answer_text("<|im_start|>assistant\n<think>\n", "hmm</think>\n\nHi."), "<think>\nhmm</think>\n\nHi.");
        assert_eq!(answer_text("<|im_start|>assistant\n", "Hi."), "Hi.");
    }

    #[test]
    fn a_character_split_across_tokens_waits_for_its_rest() {
        let ja = "おはよう".as_bytes().to_vec();
        let mut pending = ja[..4].to_vec();
        assert_eq!(take_utf8(&mut pending), "お");
        assert_eq!(pending.len(), 1, "half of the second character waits");
        pending.extend(&ja[4..]);
        assert_eq!(take_utf8(&mut pending), "はよう");
        assert!(pending.is_empty());
        let mut bad = vec![0xff, b'a'];
        assert_eq!(take_utf8(&mut bad), "\u{fffd}a");
    }

    #[test]
    fn a_streamed_piece_is_one_chunked_ndjson_line() {
        assert_eq!(chunk(b"hi"), b"2\r\nhi\r\n");
        assert_eq!(chunk(b""), b"0\r\n\r\n");
        let line = stream_line("Good");
        let v: Value = serde_json::from_str(line.trim_end()).unwrap();
        assert_eq!((v["message"]["content"].as_str(), v["done"].as_bool()), (Some("Good"), Some(false)));
        assert!(line.ends_with('\n'));
    }

    #[test]
    fn only_an_ask_with_the_key_is_answered() {
        let ask = |auth: &str| format!("POST /api/chat HTTP/1.1\r\nHost: x\r\n{auth}\r\n\r\n").into_bytes();
        assert!(has_key(&ask("authorization: Bearer 0123456789abcdef"), "0123456789abcdef"));
        for bad in ["X: y", "Authorization: Bearer 0123456789abcdeX", "Authorization: Bearer 0123456789abcdef0", "Authorization: 0123456789abcdef", "Authorization: Bearer "] {
            assert!(!has_key(&ask(bad), "0123456789abcdef"), "{bad}");
        }
        assert!(!has_key(&ask("Authorization: Bearer "), ""), "no key set answers no one");
    }

    #[test]
    fn a_request_is_read_by_its_path_and_length() {
        let raw = b"POST /api/chat HTTP/1.1\r\nHost: x\r\nContent-Length: 2\r\n\r\n{}";
        assert_eq!(parse_request(raw), Some(("/api/chat".to_string(), raw.len() - 2, 2)));
        assert_eq!(parse_request(b"GET /health HTTP/1.1\r\n\r\n"), Some(("/health".to_string(), 24, 0)));
        assert_eq!(parse_request(b"partial"), None);
    }

    fn strings(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn only_this_computer_and_the_home_network_may_talk_to_the_house() {
        let ok = |s: &str| peer_allowed(s.parse().unwrap());
        for good in ["127.0.0.1", "127.8.9.1", "10.0.0.1", "10.255.255.255", "172.16.0.1", "172.31.255.254", "192.168.1.20", "::1", "fc00::1", "fd12:3456::7", "fe80::1", "febf::1", "::ffff:192.168.1.5"] {
            assert!(ok(good), "{good} is home");
        }
        for bad in ["8.8.8.8", "172.15.255.255", "172.32.0.1", "192.169.0.1", "11.0.0.1", "169.254.1.1", "0.0.0.0", "100.64.0.1", "2001:db8::1", "fec0::1", "fbff::1", "::", "::ffff:8.8.8.8"] {
            assert!(!ok(bad), "{bad} is not home");
        }
    }

    #[test]
    fn the_serve_arguments_name_the_house_or_the_keep() {
        assert_eq!(parse_args(&strings(&["--listen", "--models", "D:/m"])), Ok(Mode::Listen { port: HOUSE_PORT, models: PathBuf::from("D:/m") }));
        assert_eq!(parse_args(&strings(&["--listen", "--port", "12000", "--models", "/srv/m"])), Ok(Mode::Listen { port: 12000, models: PathBuf::from("/srv/m") }));
        assert_eq!(parse_args(&strings(&["--models", "/srv/m", "--listen"])), Ok(Mode::Listen { port: HOUSE_PORT, models: PathBuf::from("/srv/m") }));
        assert_eq!(
            parse_args(&strings(&["--listen", "--parent", "42", "--models", "m"])),
            Ok(Mode::Listen { port: HOUSE_PORT, models: PathBuf::from("m") }),
            "the house watches no parent"
        );
        assert!(parse_args(&strings(&["--listen"])).is_err(), "the house needs its models folder");
        assert!(parse_args(&strings(&["--listen", "--models", "--port", "1"])).is_err());
        assert!(parse_args(&strings(&["--listen", "--models", "m", "--port", "x"])).is_err());
        // Castle's helper is as it was
        assert_eq!(parse_args(&strings(&["--parent", "4242"])), Ok(Mode::Parent { parent: 4242, port: 0 }));
        assert_eq!(parse_args(&strings(&["--parent", "4242", "--port", "5000"])), Ok(Mode::Parent { parent: 4242, port: 5000 }));
        assert!(parse_args(&strings(&[])).is_err());
        assert!(parse_args(&strings(&["--port", "5000"])).is_err());
    }

    #[test]
    fn a_split_model_is_listed_once_by_its_short_name() {
        assert_eq!(short_name(r"D:\m\Qwen3-30B-00001-of-00003.gguf"), "Qwen3-30B");
        assert_eq!(short_name("/srv/m/gemma.gguf"), "gemma");
        let dir = std::env::temp_dir().join(format!("castle-engine-house-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("inner.gguf")).unwrap(); // a folder is never a model
        for f in ["big-00001-of-00003.gguf", "big-00002-of-00003.gguf", "big-00003-of-00003.gguf", "small.gguf", "Shout.GGUF", "notes.txt"] {
            std::fs::write(dir.join(f), b"x").unwrap();
        }
        assert_eq!(listing(&dir), vec!["Shout.GGUF", "big", "small"]);
        // a name finds its file, inside the folder only
        assert_eq!(resolve_model(Some(&dir), "big"), Ok(dir.join("big-00001-of-00003.gguf")));
        assert_eq!(resolve_model(Some(&dir), "small"), Ok(dir.join("small.gguf")));
        assert_eq!(resolve_model(Some(&dir), "small.gguf"), Ok(dir.join("small.gguf")));
        assert!(resolve_model(Some(&dir), "big-00002-of-00003.gguf").is_err(), "a later part is not a model");
        assert!(resolve_model(Some(&dir), "missing").is_err());
        assert!(resolve_model(Some(&dir), "inner").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_model_from_the_wire_is_a_name_never_a_path() {
        let names = strings(&["x.gguf", "big-00001-of-00002.gguf", "big-00002-of-00002.gguf"]);
        assert_eq!(resolve_in(&names, "x"), Some("x.gguf".into()));
        assert_eq!(resolve_in(&names, "big"), Some("big-00001-of-00002.gguf".into()));
        for bad in ["../x", "..", ".", "", " ", "a/b", r"a\b", r"C:\x.gguf", "C:x.gguf", "/x.gguf", r"\\server\share\x.gguf", "x/../x"] {
            assert!(!bare_name(bad), "{bad:?} is a path");
            assert_eq!(resolve_in(&names, bad), None, "{bad:?} is refused");
        }
        let house = Path::new("/srv/models");
        assert!(resolve_model(Some(house), r"C:\x.gguf").is_err(), "a full path is refused in the house");
        assert!(resolve_model(Some(house), "../x").is_err());
        assert!(resolve_model(Some(house), "a/b").is_err());
        // Castle's helper still takes the full path it is given
        assert_eq!(resolve_model(None, r"C:\x.gguf"), Ok(PathBuf::from(r"C:\x.gguf")));
        // a state is a name inside the house's state folder, a full path from Castle
        assert_eq!(resolve_state(Some(house), "lyra.state"), Ok(house.join("state").join("lyra.state")));
        assert!(resolve_state(Some(house), "../lyra.state").is_err());
        assert!(resolve_state(Some(house), r"C:\s\lyra.state").is_err());
        assert_eq!(resolve_state(None, r"C:\s\lyra.state"), Ok(PathBuf::from(r"C:\s\lyra.state")));
    }

    #[test]
    fn the_house_lists_its_models_and_the_keep_has_no_such_door() {
        let dir = std::env::temp_dir().join(format!("castle-engine-door-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("one.gguf"), b"x").unwrap();
        let mut house = Engine::for_house(dir.clone());
        assert_eq!(house.handle("/api/models", &json!({})), Ok(json!({ "models": ["one"] })));
        assert!(house.handle("/api/chat", &json!({ "model": "../one", "messages": [] })).is_err());
        assert!(house.handle("/state/drop", &json!({ "state": "../../etc/passwd" })).is_err());
        assert_eq!(house.handle("/health", &json!({})), Ok(json!({ "ok": true, "model": null })));
        assert!(Engine::default().handle("/api/models", &json!({})).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
