//! Castle engine: a model of the member's own, run on their own computer through llama.cpp, with no other service.
//! What it has read can be saved to the disk and loaded back, so the first line of a talk is quick. MIT, like Castle.
//!
//! `castle-engine serve --parent <pid> [--port <n>]` is Castle's helper on 127.0.0.1 (serve.rs). It answers only an ask
//! that carries the key it was started with (`CASTLE_ENGINE_KEY`).
//!
//! `castle-engine serve --listen [--port 11500] --models <dir>` serves the home network, with a key too.
//!
//! `castle-engine bench --model <gguf> --messages <json> [--ctx N] [--state <file>] [--max-new N] [--gpu-layers N]` loads
//! the model (every split part), reads the turn, writes one answer and prints the seconds of each step.

mod engine;
mod serve;

use std::path::PathBuf;
use std::time::Instant;

struct Args {
    model: PathBuf,
    messages: PathBuf,
    ctx: u32,
    state: Option<PathBuf>,
    max_new: usize,
    gpu_layers: i32,
    think: bool,
    experts_on_card: u32,
    threads: i32,
    half: bool,
    meta: bool,
}

/// What it can be asked to do.
const USAGE: &str = "usage:\n  castle-engine bench --model <gguf> --messages <json> [--ctx N] [--state <file>] [--max-new N] [--gpu-layers N]\n  castle-engine serve --parent <pid> [--port N]                  Castle's helper on 127.0.0.1\n  castle-engine serve --listen [--port 11500] --models <dir>     her engine for the house (home network only)";

fn args() -> Result<Args, String> {
    let all: Vec<String> = std::env::args().skip(1).collect();
    if all.first().map(String::as_str) != Some("bench") {
        return Err(USAGE.into());
    }
    let get = |name: &str| all.iter().position(|a| a == name).and_then(|i| all.get(i + 1)).cloned();
    Ok(Args {
        model: get("--model").map(PathBuf::from).ok_or("--model is needed")?,
        messages: get("--messages").map(PathBuf::from).ok_or("--messages is needed")?,
        ctx: get("--ctx").and_then(|n| n.parse().ok()).unwrap_or(16_384),
        state: get("--state").map(PathBuf::from),
        max_new: get("--max-new").and_then(|n| n.parse().ok()).unwrap_or(200),
        gpu_layers: get("--gpu-layers").and_then(|n| n.parse().ok()).unwrap_or(999),
        think: all.iter().any(|a| a == "--think"),
        experts_on_card: get("--experts-on-card").and_then(|n| n.parse().ok()).unwrap_or(0),
        threads: get("--threads").and_then(|n| n.parse().ok()).unwrap_or(0),
        half: all.iter().any(|a| a == "--half"),
        meta: all.iter().any(|a| a == "--meta"),
    })
}

/// How many tokens two runs share from the start (pure).
fn common_prefix(a: &[engine::Token], b: &[engine::Token]) -> usize {
    a.iter().zip(b).take_while(|(x, y)| x == y).count()
}

fn run() -> Result<(), String> {
    let a = args()?;
    let text = std::fs::read_to_string(&a.messages).map_err(|e| format!("messages: {e}"))?;
    let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("messages: {e}"))?;
    let messages: Vec<(String, String)> = v
        .as_array()
        .ok_or("messages must be a list")?
        .iter()
        .filter_map(|m| Some((m.get("role")?.as_str()?.to_string(), m.get("content")?.as_str()?.to_string())))
        .collect();

    engine::init();
    let t = Instant::now();
    let model = engine::Model::load_split(&a.model, a.gpu_layers, true, a.experts_on_card)?;
    println!("LOAD    {:.1} s  (trained window {})", t.elapsed().as_secs_f64(), model.trained_window());

    let mut ctx = engine::Context::with_options(&model, a.ctx, a.threads, true, a.half)?;
    if a.meta {
        for key in ["general.architecture"] {
            println!("META    {key} = {:?}", model.meta(key));
        }
        let arch = model.meta("general.architecture").unwrap_or_default();
        for k in ["block_count", "attention.head_count_kv", "attention.head_count", "attention.key_length", "attention.value_length", "full_attention_interval", "attention.layer_types", "nextn_predict_layers"] {
            println!("META    {arch}.{k} = {:?}", model.meta(&format!("{arch}.{k}")));
        }
    }
    let prompt = model.prompt(&messages);
    let tokens = model.tokenize(&if a.think { prompt } else { serve::without_thinking(&prompt) });
    println!("PROMPT  {} tokens", tokens.len());

    // what was read before, loaded from the SSD: only the part after the shared start is read again
    let mut kept = 0usize;
    if let Some(state) = a.state.as_ref().filter(|p| p.is_file()) {
        let t = Instant::now();
        match ctx.load(state) {
            Ok(saved) => {
                kept = common_prefix(&saved, &tokens).min(tokens.len().saturating_sub(1));
                println!("STATE   loaded {} tokens in {:.2} s, {kept} still match", saved.len(), t.elapsed().as_secs_f64());
                // all of it still matches: nothing to cut, so a model with a recurrent layer carries straight on
                if kept < saved.len() && !ctx.keep_first(kept) {
                    ctx.clear();
                    println!("STATE   this model's memory cannot be cut part-way; read again whole");
                    kept = 0;
                }
            }
            Err(e) => println!("STATE   not loaded: {e}"),
        }
    }

    let t = Instant::now();
    ctx.read(&tokens[kept..], kept)?;
    let read_s = t.elapsed().as_secs_f64();
    let new = tokens.len() - kept;
    println!("READ    {new} new tokens in {read_s:.1} s ({:.0} tok/s)", new as f64 / read_s.max(0.001));

    // what was read is saved now, before the answer is written: the next turn begins with exactly these words, so nothing has
    // to be cut and only its new lines are read (a recurrent layer cannot be cut part-way)
    if let Some(state) = &a.state {
        let t = Instant::now();
        ctx.save(state, &tokens)?;
        let size = std::fs::metadata(state).map(|m| m.len()).unwrap_or(0);
        println!("SAVED   {} tokens, {:.0} MB in {:.2} s", tokens.len(), size as f64 / 1_048_576.0, t.elapsed().as_secs_f64());
    }

    let t = Instant::now();
    let mut sampler = engine::Sampler::new(1234);
    let mut out = Vec::new();
    let mut all = tokens.clone();
    for _ in 0..a.max_new {
        let tok = sampler.next(&ctx);
        if model.is_end(tok) {
            break;
        }
        out.extend(model.piece(tok));
        all.push(tok);
        ctx.read(&[tok], all.len() - 1)?;
    }
    let wrote = all.len() - tokens.len();
    let write_s = t.elapsed().as_secs_f64();
    println!("WROTE   {wrote} tokens in {write_s:.1} s ({:.1} tok/s)", wrote as f64 / write_s.max(0.001));
    println!("ANSWER  {}", String::from_utf8_lossy(&out).trim());
    Ok(())
}

fn main() {
    let all: Vec<String> = std::env::args().skip(1).collect();
    let result = if all.first().map(String::as_str) == Some("serve") { serve::run(&all[1..]) } else { run() };
    if let Err(e) = result {
        eprintln!("ERROR   {e}");
        std::process::exit(1);
    }
}
