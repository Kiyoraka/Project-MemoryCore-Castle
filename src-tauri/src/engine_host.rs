//! Castle's own engine (`castle-engine/`): a model of the member's own, run on their own computer, with no other
//! program. Castle starts it when the engine brain is asked, and it ends when another answers, when Castle ends (it
//! watches Castle's process) or after 30 idle minutes.
//!
//! It listens on 127.0.0.1 alone, on a port the system picks, and answers only an ask that carries this run's key, so
//! no web page and no other program can use it. What it has read is kept in one file for each brain
//! (`<settings>/brain/state/`), so the next line after a restart reads only what is new; Clear deletes it.

use crate::answer::{self, Within};
use crate::brain::EngineChoice;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::Duration;

pub const EXE: &str = if cfg!(windows) { "castle-engine.exe" } else { "castle-engine" };
/// Another build of the engine, for a developer's computer (debug builds only: a released Castle runs only the
/// build it downloaded and checked).
const EXE_VAR: &str = "CASTLE_ENGINE";
/// The builds a member may choose: any graphics card, or NVIDIA's own.
pub const BUILDS: [&str; 2] = ["vulkan", "cuda"];
const START_LIMIT: Duration = Duration::from_secs(30);

/// Where the running engine answers, and the key it wants.
#[derive(Debug, Clone, PartialEq)]
pub struct Door {
    pub base: String,
    pub key: String,
}

static RUNNING: Mutex<Option<(Child, Door, PathBuf)>> = Mutex::new(None);

/// Where a build is kept once downloaded.
pub fn build_folder(settings: &Path, build: &str) -> PathBuf {
    settings.join("engine").join(build)
}

/// The engine's program: the override, the member's chosen build, or this repo's own (a developer's build of Castle).
fn exe(settings: &Path, build: &str) -> Option<PathBuf> {
    let named = cfg!(debug_assertions).then(|| std::env::var_os(EXE_VAR)).flatten().map(PathBuf::from);
    let chosen = BUILDS.contains(&build).then(|| build_folder(settings, build).join(EXE));
    // scripts/castle-engine.mjs keeps each build in a folder of its own
    // platform: windows-only - a developer's own build of the engine, which is Windows only
    let built = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default().join("castle-engine-build");
    let own = BUILDS.iter().filter(|_| cfg!(debug_assertions)).map(|b| built.join(b).join("release").join(EXE));
    [named, chosen].into_iter().flatten().chain(own).find(|p| p.is_file())
}

/// Why the engine cannot be used yet, in words.
pub fn missing(settings: &Path, engine: &EngineChoice) -> Option<String> {
    if !cfg!(windows) {
        return Some("The engine is for Windows only for now.".into());
    }
    if exe(settings, &engine.build).is_none() {
        return Some("Download the engine first.".into());
    }
    if engine.models_folder.is_empty() {
        return Some("Choose the folder your .gguf models are in.".into());
    }
    None
}

// ---------- the download ----------

/// One build of the engine as GitHub published it. Castle fetches only this file, and throws away one that does not
/// match its SHA-256.
pub struct Release {
    pub build: &'static str,
    pub sha256: &'static str,
    pub bytes: u64,
}
/// The engine release Castle takes (its own tag, `castle-engine-v<VERSION>`), pinned here once it is published
/// (.github/workflows/castle-engine.yml prints both numbers).
pub const VERSION: &str = "0.1.0";
pub const RELEASES: &[Release] = &[];
/// The page hears the download: { build, done, total }.
const INSTALL_EVENT: &str = "engine-install";

fn file_of(build: &str) -> String {
    format!("castle-engine-{build}-windows-x64.zip")
}

/// Which builds this Castle can fetch, and which are here.
pub fn builds(settings: &Path) -> Vec<Value> {
    BUILDS
        .iter()
        .map(|build| {
            let release = RELEASES.iter().find(|r| r.build == *build);
            json!({ "build": build, "bytes": release.map(|r| r.bytes), "here": exe(settings, build).is_some() })
        })
        .collect()
}

/// The member pressed Download: fetched (it goes on where it stopped), checked, and put in place whole.
pub fn install(app: &tauri::AppHandle, settings: &Path, build: &str) -> Result<(), String> {
    use tauri::Emitter;
    if !cfg!(windows) {
        return Err("The engine is for Windows only for now.".into());
    }
    let release = RELEASES.iter().find(|r| r.build == build).ok_or("The engine is not released yet, so nothing was downloaded.")?;
    let (home, file) = (settings.join("engine"), file_of(release.build));
    std::fs::create_dir_all(&home).map_err(|_| "A folder for the engine could not be made.".to_string())?;
    let part = home.join(format!("{file}.part"));
    let url = format!("https://github.com/Kiyoraka/Project-MemoryCore-Castle/releases/download/castle-engine-v{VERSION}/{file}");
    let bytes = crate::fetch::download_resumable(&url, release.bytes, "The engine", &part, |done, total| {
        let _ = app.emit(INSTALL_EVENT, json!({ "build": build, "done": done, "total": total }));
    })?;
    if !crate::fetch::matches(&bytes, release.sha256) {
        crate::fetch::discard(&part);
        return Err("The download did not match the engine's checksum, so Castle threw it away.".into());
    }
    stop();
    let (place, fresh) = (build_folder(settings, release.build), home.join(format!("{}.new", release.build)));
    let _ = std::fs::remove_dir_all(&fresh);
    crate::fetch::unzip_dropping_top(&bytes, &fresh, |_| true, "The engine")?;
    if !fresh.join(EXE).is_file() {
        return Err("The download did not hold the engine.".into());
    }
    let _ = std::fs::remove_dir_all(&place);
    std::fs::rename(&fresh, &place).map_err(|_| "The engine could not be put in place.".to_string())?;
    crate::fetch::discard(&part);
    Ok(())
}

// ---------- the models ----------

/// A model's name as the page shows it: its file without `.gguf`, a split model without its part. Pure.
fn short_name(file: &str) -> &str {
    let name = file.strip_suffix(".gguf").unwrap_or(file);
    name.find("-00001-of-").map_or(name, |at| &name[..at])
}

/// The model files among a folder's names: `.gguf`, a split model by its first part alone, a picture-reader's side
/// file (mmproj) left out. Pure.
fn model_files(mut names: Vec<String>) -> Vec<String> {
    names.retain(|n| {
        let part = n.rfind("-of-").filter(|_| n.ends_with(".gguf")).and_then(|at| n[..at].rsplit('-').next()).filter(|p| p.len() == 5 && p.chars().all(|c| c.is_ascii_digit()));
        n.ends_with(".gguf") && !n.contains("mmproj") && part.is_none_or(|p| p == "00001")
    });
    names.sort();
    names
}

/// Every model file of the folder, one level deep, with its folder.
fn found(folder: &Path) -> Vec<PathBuf> {
    let list = |dir: &Path| -> (Vec<String>, Vec<PathBuf>) {
        let (mut files, mut folders) = (Vec::new(), Vec::new());
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            if e.path().is_dir() { folders.push(e.path()) } else { files.push(e.file_name().to_string_lossy().into_owned()) }
        }
        (files, folders)
    };
    if folder.as_os_str().is_empty() {
        return Vec::new();
    }
    let (files, folders) = list(folder);
    let mut out: Vec<PathBuf> = model_files(files).into_iter().map(|f| folder.join(f)).collect();
    for inner in folders {
        out.extend(model_files(list(&inner).0).into_iter().map(|f| inner.join(f)));
    }
    out
}

fn name_of(path: &Path) -> String {
    short_name(&path.file_name().unwrap_or_default().to_string_lossy()).to_string()
}

pub fn models(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = found(folder).iter().map(|p| name_of(p)).collect();
    names.sort();
    names.dedup();
    names
}

/// The chosen model's file, found by its name in the member's folder (a name can never be a path).
pub fn model_path(engine: &EngineChoice) -> Result<PathBuf, String> {
    found(Path::new(&engine.models_folder)).into_iter().find(|p| name_of(p) == engine.model).ok_or_else(|| format!("{} is not in your models folder any more.", engine.model))
}

/// An ask with the model's own file in place of its name.
pub fn with_model_path(mut body: Value, engine: &EngineChoice) -> Result<Value, String> {
    body["model"] = json!(model_path(engine)?.display().to_string());
    Ok(body)
}

// ---------- its life ----------

/// The port in the engine's first line, `{"ok":true,"port":N}`. Pure.
fn port_of(line: &str) -> Option<u16> {
    let v: Value = serde_json::from_str(line.trim()).ok()?;
    (v["ok"].as_bool()? && v["port"].as_u64()? > 0).then(|| v["port"].as_u64().and_then(|p| u16::try_from(p).ok())).flatten()
}

/// The engine running and ready, started when it is not.
pub fn ensure(settings: &Path, engine: &EngineChoice) -> Result<Door, String> {
    if let Some(why) = missing(settings, engine) {
        return Err(why);
    }
    let program = exe(settings, &engine.build).ok_or("Download the engine first.")?;
    let mut running = RUNNING.lock().unwrap_or_else(|p| p.into_inner());
    if let Some((child, door, of)) = running.as_mut() {
        if *of == program && matches!(child.try_wait(), Ok(None)) {
            return Ok(door.clone());
        }
        let _ = child.kill();
        let _ = child.wait();
        *running = None;
    }
    let key = crate::memdb::random_password()?;
    let _ = std::fs::create_dir_all(settings.join("brain").join("state"));
    let mut command = Command::new(&program);
    command.args(["serve", "--parent", &std::process::id().to_string()]).env("CASTLE_ENGINE_KEY", &key).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    if let Some(folder) = program.parent() {
        command.current_dir(folder);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let mut child = command.spawn().map_err(|_| "The engine could not be started.".to_string())?;
    let out = child.stdout.take().ok_or("The engine could not be started.")?;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut lines = BufReader::new(out).lines();
        let _ = tx.send(lines.next().and_then(Result::ok).and_then(|l| port_of(&l)));
        // its later lines are read away, so it never waits on a full pipe
        for _ in lines {}
    });
    match rx.recv_timeout(START_LIMIT) {
        Ok(Some(port)) => {
            let door = Door { base: format!("http://127.0.0.1:{port}"), key };
            *running = Some((child, door.clone(), program));
            Ok(door)
        }
        _ => {
            let _ = child.kill();
            let _ = child.wait();
            Err(if engine.build == "cuda" { "The engine did not start. The CUDA build needs an NVIDIA card with a recent driver; the Vulkan build runs on any card.".into() } else { "The engine did not start. Update your graphics driver, then try again.".into() })
        }
    }
}

/// Ends the engine, when it runs.
pub fn stop() {
    if let Some((mut child, _, _)) = RUNNING.lock().unwrap_or_else(|p| p.into_inner()).take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

fn post(door: &Door, path: &str, body: &Value, limit: Duration) -> Result<Value, String> {
    let said = || "The engine did not answer.".to_string();
    let v: Value = reqwest::blocking::Client::builder().timeout(limit).build().map_err(|_| said())?.post(format!("{}{path}", door.base)).bearer_auth(&door.key).json(body).send().map_err(|_| said())?.json_within(answer::JSON, limit).map_err(|_| said())?;
    match v.get("error").and_then(Value::as_str) {
        Some(why) => Err(format!("The engine said: {why}")),
        None => Ok(v),
    }
}

/// What this computer holds for the chosen model: its own window and the largest one that fits here.
pub fn info(settings: &Path, engine: &EngineChoice) -> Result<Value, String> {
    let body = json!({ "model": model_path(engine)?.display().to_string(), "window": engine.window(), "half": engine.half.contains(&engine.model) });
    post(&ensure(settings, engine)?, "/info", &body, Duration::from_secs(180))
}

/// Starts the engine and loads the model beside whatever Castle is doing, so the first line is quick.
pub fn warm(settings: PathBuf, engine: EngineChoice) {
    std::thread::spawn(move || {
        if let Err(why) = info(&settings, &engine) {
            eprintln!("MemoryCore Castle: the engine did not warm up: {why}");
        }
    });
}

// ---------- what it has read ----------

pub fn state_file(settings: &Path, brain_id: &str) -> PathBuf {
    settings.join("brain").join("state").join(format!("{brain_id}.state"))
}

/// Forgets what was read for one brain: in the engine when it runs, and on the disk.
pub fn drop_state(settings: &Path, brain_id: &str) {
    let file = state_file(settings, brain_id);
    let door = RUNNING.lock().unwrap_or_else(|p| p.into_inner()).as_ref().map(|(_, door, _)| door.clone());
    if let Some(door) = door {
        let _ = post(&door, "/state/drop", &json!({ "state": file.display().to_string() }), Duration::from_secs(10));
    }
    let _ = std::fs::remove_file(file);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_split_model_is_one_model_and_a_side_file_is_none() {
        let names = ["b-00002-of-00002.gguf", "b-00001-of-00002.gguf", "a.gguf", "mmproj-a.gguf", "notes.txt", "part-of-me.gguf"].map(String::from).to_vec();
        assert_eq!(model_files(names), ["a.gguf", "b-00001-of-00002.gguf", "part-of-me.gguf"]);
        assert_eq!((short_name("b-00001-of-00002.gguf"), short_name("a.gguf")), ("b", "a"));
    }

    #[test]
    fn a_model_is_found_by_its_name_one_folder_deep_and_never_by_a_path() {
        let root = std::env::temp_dir().join(format!("castle-models-{}", std::process::id()));
        std::fs::create_dir_all(root.join("inner")).unwrap();
        for f in ["one.gguf", "inner/two-00001-of-00002.gguf", "inner/two-00002-of-00002.gguf"] {
            std::fs::write(root.join(f), "x").unwrap();
        }
        assert_eq!(models(&root), ["one", "two"]);
        let e = |model: &str| EngineChoice { models_folder: root.display().to_string(), model: model.into(), ..Default::default() };
        assert!(model_path(&e("two")).unwrap().ends_with("two-00001-of-00002.gguf"));
        for bad in ["../one", "inner/two", "", "three"] {
            assert!(model_path(&e(bad)).is_err(), "{bad}");
        }
        assert!(models(Path::new("")).is_empty(), "no folder chosen, nothing looked at");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_first_line_gives_the_port() {
        assert_eq!(port_of(r#"{"ok":true,"port":53346}"#), Some(53346));
        for bad in [r#"{"ok":false,"port":1}"#, r#"{"ok":true,"port":0}"#, "ERROR", ""] {
            assert_eq!(port_of(bad), None, "{bad}");
        }
    }

    /// The real engine with a real model (run by hand): CASTLE_ENGINE=<castle-engine.exe>, CASTLE_ENGINE_MODELS=<a folder
    /// with one .gguf>. It starts, answers only with its key, remembers across a restart, and ends when told.
    #[test]
    #[ignore]
    fn the_real_engine_answers_remembers_and_ends() {
        let settings = std::env::temp_dir().join(format!("castle-engine-live-{}", std::process::id()));
        let folder = std::env::var("CASTLE_ENGINE_MODELS").expect("set CASTLE_ENGINE_MODELS");
        let model = models(Path::new(&folder)).first().cloned().expect("a .gguf in the folder");
        let mut engine = EngineChoice { models_folder: folder, model, ..Default::default() };
        engine.windows.insert(engine.model.clone(), 8192);
        engine.words.insert(engine.model.clone(), 40);
        let measured = info(&settings, &engine).unwrap();
        eprintln!("measured {measured}");
        assert!(measured["trained"].as_u64().unwrap() > 0 && measured["reachable"].as_u64().unwrap() > 0);

        let door = ensure(&settings, &engine).unwrap();
        let plain = reqwest::blocking::Client::new().post(format!("{}/health", door.base)).json(&json!({})).send().unwrap();
        assert_eq!(plain.status().as_u16(), 401, "no key, no answer");

        let state = state_file(&settings, "engine_test");
        let mut turn = vec![json!({ "role": "system", "content": format!("You are Lyra, Sam's companion. Answer in one short sentence. {}", "Sam keeps a garden shop called Rumah Daun. ".repeat(60)) }), json!({ "role": "user", "content": "Say hello to Sam." })];
        let say = |turn: &[Value]| {
            let door = ensure(&settings, &engine).unwrap();
            let body = with_model_path(crate::brain::engine_body(&engine, &state.display().to_string(), turn), &engine).unwrap();
            let pieces = std::cell::Cell::new(0);
            let began = std::time::Instant::now();
            let a = crate::brain::chat(&format!("{}/api/chat", door.base), Some(&door.key), &body, Duration::from_secs(300), &|_| pieces.set(pieces.get() + 1)).unwrap();
            eprintln!("{} ms, {} pieces, read {:?}, wrote {:?}: {}", began.elapsed().as_millis(), pieces.get(), a.tokens_in, a.tokens_out, crate::brain::shown(&a.text));
            assert!(pieces.get() > 1, "the words come as they are written");
            a
        };
        let first = say(&turn);
        assert!(state.is_file(), "what was read is kept");
        stop();
        assert!(RUNNING.lock().unwrap().is_none());
        turn.extend([json!({ "role": "assistant", "content": crate::brain::shown(&first.text) }), json!({ "role": "user", "content": "And good night." })]);
        let second = say(&turn);
        assert!(second.tokens_in.unwrap() < first.tokens_in.unwrap() / 2, "after a restart only the new lines are read: {:?} then {:?}", first.tokens_in, second.tokens_in);
        drop_state(&settings, "engine_test");
        assert!(!state.exists(), "Clear forgets it");
        stop();
        let _ = std::fs::remove_dir_all(&settings);
    }
}
