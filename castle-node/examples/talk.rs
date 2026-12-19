//! A small client for walking the session stream by hand.
//!
//!   NODE_KEY=<rig key> cargo run --example talk -- <ws://host:port> <session id> <seconds> [<at>:<text> ...]
//!
//! Attaches from offset 0, writes the terminal's raw bytes to stdout, and types each `<text>` at second `<at>`.
//! In `<text>`, `\r` is Enter, `\e` is Escape and `\d` is the down arrow. The key is read from the environment,
//! never from the command line.

use std::io::Write;
use std::time::{Duration, Instant};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        return Err("usage: talk <ws://host:port> <session id> <seconds> [<at>:<text> ...]".into());
    }
    let key = std::env::var("NODE_KEY").map_err(|_| "set NODE_KEY to the rig key")?;
    let (session, seconds) = (args[1].clone(), args[2].parse::<u64>()?);
    let mut script: Vec<(u64, String)> = Vec::new();
    for item in &args[3..] {
        let (at, text) = item.split_once(':').ok_or("a script item is <at>:<text>")?;
        script.push((at.parse()?, text.replace("\\r", "\r").replace("\\e", "\x1b").replace("\\d", "\x1b[B")));
    }
    script.sort_by_key(|(at, _)| *at);
    script.reverse();

    let mut request = format!("{}/hub", args[0].trim_end_matches('/')).into_client_request()?;
    request.headers_mut().insert("authorization", format!("Bearer {key}").parse()?);
    let (mut socket, _) = tokio_tungstenite::connect_async(request).await?;
    socket.send(Message::Text(json!({ "call": "attach", "id": 0, "session": session, "fromOffset": 0 }).to_string())).await?;

    let started = Instant::now();
    let (mut received, mut calls) = (0usize, 0u64);
    let out = std::io::stdout();
    while started.elapsed() < Duration::from_secs(seconds) {
        if script.last().is_some_and(|(at, _)| started.elapsed() >= Duration::from_secs(*at)) {
            let (_, text) = script.pop().unwrap();
            calls += 1;
            socket.send(Message::Text(json!({ "call": "input", "id": calls, "session": session, "base64": STANDARD.encode(&text) }).to_string())).await?;
        }
        let Ok(message) = tokio::time::timeout(Duration::from_millis(100), socket.next()).await else { continue };
        let Some(Ok(Message::Text(text))) = message else { break };
        let m: Value = serde_json::from_str(&text)?;
        match m["event"].as_str() {
            Some("output") => {
                let bytes = STANDARD.decode(m["base64"].as_str().unwrap_or(""))?;
                received += bytes.len();
                let mut o = out.lock();
                o.write_all(&bytes)?;
                o.flush()?;
            }
            Some(_) => eprintln!("\n[talk] {m}"),
            None if m.get("error").is_some() => eprintln!("\n[talk] refused: {m}"),
            None => {}
        }
    }
    eprintln!("\n[talk] {received} terminal bytes in {:.1}s", started.elapsed().as_secs_f32());
    Ok(())
}
