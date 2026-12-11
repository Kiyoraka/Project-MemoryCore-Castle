//! Recall by meaning's downloads (Castle Echo, Part B): the model the member chooses and ONNX Runtime,
//! fetched only when they switch it on, each pinned to its exact size and SHA-256, kept beside Castle's
//! database engine and never in the installer.
//!
//! ```text
//!  %LOCALAPPDATA%\MemoryCore Castle\models\              (macOS: ~/Library/Application Support/MemoryCore Castle/models/)
//!    active.json                                         {"model": "e5-small", "runtime": "<the library>"}
//!    e5-small\model.onnx, tokenizer.json                 Xenova/multilingual-e5-small, int8 (MIT, from intfloat)
//!    bge-m3\model.onnx, tokenizer.json                   Xenova/bge-m3, int8 (MIT)
//!    onnxruntime\1.27.0\onnxruntime.dll                  Microsoft's own build, taken from its PyPI wheel (MIT)
//! ```
//!
//! The sources are official: Hugging Face for the models (pinned to a revision), PyPI for Microsoft's
//! ONNX Runtime (its wheel lists the SHA-256). A download that does not match is thrown away.

use crate::meaning::{self, ModelSpec};
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Windows takes 1.27.0: 1.22.1 fell over (an access violation inside the library, which no
/// error can catch) the moment it opened the model on some PCs. macOS stays on the build tested there.
pub const RUNTIME_VERSION: &str = if cfg!(target_os = "windows") { "1.27.0" } else { "1.22.1" };
/// The events the Settings page hears: the download, then the first reading of the diary.
pub const DOWNLOAD_EVENT: &str = "castle://recall-download";
pub const INDEX_EVENT: &str = "castle://recall-index";

/// One pinned file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pinned {
    pub url: &'static str,
    pub sha256: &'static str,
    pub bytes: u64,
    /// its name in the model's folder, or the library to take out of the wheel
    pub name: &'static str,
}

/// Microsoft's ONNX Runtime wheel for this system, and the library inside it.
pub fn runtime() -> Option<(Pinned, &'static str)> {
    if cfg!(target_os = "windows") {
        return Some((
            Pinned {
                url: "https://files.pythonhosted.org/packages/7f/76/59ed932b0244acd7bbbd6449480053a6d958ea66357f022f932872e19287/onnxruntime-1.27.0-cp313-cp313-win_amd64.whl",
                sha256: "760021bca514d64a811837820d351a08a41741f16f8b4c26450da708fecf14e6",
                bytes: 13_357_856,
                name: "onnxruntime.dll",
            },
            "onnxruntime/capi/onnxruntime.dll",
        ));
    }
    if cfg!(target_os = "macos") {
        return Some((
            Pinned {
                url: "https://files.pythonhosted.org/packages/e0/39/77cefa829740bd830915095d8408dce6d731b244e24b1f64fe3df9f18e86/onnxruntime-1.22.1-cp313-cp313-macosx_13_0_universal2.whl",
                sha256: "d29c7d87b6cbed8fecfd09dca471832384d12a69e1ab873e5effbb94adc3e966",
                bytes: 34_342_026,
                name: "libonnxruntime.1.22.1.dylib",
            },
            "onnxruntime/capi/libonnxruntime.1.22.1.dylib",
        ));
    }
    None
}

/// A model's two files, pinned to a revision on Hugging Face.
pub fn files(model: &str) -> Vec<Pinned> {
    match model {
        "e5-small" => vec![
            Pinned {
                url: "https://huggingface.co/Xenova/multilingual-e5-small/resolve/761b726dd34fb83930e26aab4e9ac3899aa1fa78/onnx/model_quantized.onnx",
                sha256: "f80102d3f2a1229f387d3c81909990d8945513e347b0eab049f7de3c6f98c193",
                bytes: 118_308_185,
                name: "model.onnx",
            },
            Pinned {
                url: "https://huggingface.co/Xenova/multilingual-e5-small/resolve/761b726dd34fb83930e26aab4e9ac3899aa1fa78/tokenizer.json",
                sha256: "0b44a9d7b51c3c62626640cda0e2c2f70fdacdc25bbbd68038369d14ebdf4c39",
                bytes: 17_082_730,
                name: "tokenizer.json",
            },
        ],
        "bge-m3" => vec![
            Pinned {
                url: "https://huggingface.co/Xenova/bge-m3/resolve/4de13258303883538bd53b696b452bf8099f0858/onnx/model_quantized.onnx",
                sha256: "0826f8c1ab9edf1801db86c61919d4d108e8bfc0b809ec823ad366882ff0b77d",
                bytes: 569_694_530,
                name: "model.onnx",
            },
            Pinned {
                url: "https://huggingface.co/Xenova/bge-m3/resolve/4de13258303883538bd53b696b452bf8099f0858/tokenizer.json",
                sha256: "6710678b12670bc442b99edc952c4d996ae309a7020c1fa0096dd245c2faf790",
                bytes: 17_082_821,
                name: "tokenizer.json",
            },
        ],
        _ => Vec::new(),
    }
}

pub fn runtime_path() -> Option<PathBuf> {
    runtime().map(|(p, _)| meaning::home().join("onnxruntime").join(RUNTIME_VERSION).join(p.name))
}

/// Whether a model's files are all here, at their exact sizes.
pub fn model_here(model: &str) -> bool {
    let folder = meaning::home().join(model);
    let want = files(model);
    !want.is_empty() && want.iter().all(|f| std::fs::metadata(folder.join(f.name)).is_ok_and(|m| m.len() == f.bytes))
}

/// What still has to come down for a model: the model's own files and the runtime when it is missing.
pub fn bytes_to_get(model: &str) -> u64 {
    let runtime = match (runtime(), runtime_path()) {
        (Some((p, _)), Some(path)) if !path.is_file() => p.bytes,
        _ => 0,
    };
    let model = if model_here(model) { 0 } else { files(model).iter().map(|f| f.bytes).sum() };
    runtime + model
}

/// What the Settings section shows.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    /// this system has ONNX Runtime (Windows and macOS)
    pub supported: bool,
    /// the model in use, when its files are all here
    pub active: Option<String>,
    pub models: Vec<ModelStatus>,
    /// the pieces indexed and the vectors kept, when the memory lives in the database
    pub pieces: Option<u64>,
    pub vectors: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelStatus {
    pub name: String,
    pub here: bool,
    /// what choosing it would download now
    pub download_bytes: u64,
}

pub fn status(conn: Option<&mut mysql::Conn>) -> Status {
    use mysql::prelude::Queryable;
    let (pieces, vectors) = match conn {
        Some(c) => (
            c.query_first::<u64, _>("SELECT COUNT(*) FROM recall_chunks").ok().flatten(),
            c.query_first::<u64, _>("SELECT COUNT(*) FROM recall_vectors").ok().flatten(),
        ),
        None => (None, None),
    };
    Status {
        supported: runtime().is_some(),
        active: meaning::active().map(|(a, _, _)| a.model),
        models: meaning::MODELS.iter().map(|m| ModelStatus { name: m.name.into(), here: model_here(m.name), download_bytes: bytes_to_get(m.name) }).collect(),
        pieces,
        vectors,
    }
}

/// Fetches one pinned file whole (resuming a dropped download), checks it and hands back its bytes.
fn fetch(p: &Pinned, what: &str, part: &Path, done_before: u64, total: u64, progress: &dyn Fn(u64, u64)) -> Result<Vec<u8>, String> {
    let bytes = crate::fetch::download_resumable(p.url, p.bytes, what, part, |done, _| progress(done_before + done, total))?;
    if !crate::fetch::matches(&bytes, p.sha256) {
        crate::fetch::discard(part);
        return Err(format!("The {what} download did not match its fingerprint, so Castle threw it away. Try again later."));
    }
    crate::fetch::discard(part);
    Ok(bytes)
}

/// Takes one file out of a wheel (a zip).
pub fn from_wheel(wheel: &[u8], inside: &str) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(wheel)).map_err(|_| "ONNX Runtime's package could not be opened.".to_string())?;
    let mut file = zip.by_name(inside).map_err(|_| "ONNX Runtime's package does not hold its library.".to_string())?;
    let mut out = Vec::new();
    file.read_to_end(&mut out).map_err(|_| "ONNX Runtime's library could not be read.".to_string())?;
    Ok(out)
}

/// Downloads what a model still needs (the runtime once, then the model), checks every file, and
/// makes it the one in use. `progress(done, total)` is in bytes.
pub fn install(spec: ModelSpec, progress: &dyn Fn(u64, u64)) -> Result<meaning::Active, String> {
    let (wheel, inside) = runtime().ok_or("Recall by meaning runs on Windows and macOS.")?;
    let home = meaning::home();
    let lib = runtime_path().ok_or("Recall by meaning runs on Windows and macOS.")?;
    let total = bytes_to_get(spec.name);
    let mut done = 0u64;
    if !lib.is_file() {
        let bytes = fetch(&wheel, "ONNX Runtime", &home.join("onnxruntime.partial"), done, total, progress)?;
        let library = from_wheel(&bytes, inside)?;
        std::fs::create_dir_all(lib.parent().unwrap_or(&home)).map_err(|_| "A folder for ONNX Runtime could not be made.".to_string())?;
        std::fs::write(&lib, library).map_err(|_| "ONNX Runtime could not be saved.".to_string())?;
        done += wheel.bytes;
    }
    if !model_here(spec.name) {
        let folder = home.join(spec.name);
        std::fs::create_dir_all(&folder).map_err(|_| "A folder for the model could not be made.".to_string())?;
        for f in files(spec.name) {
            let bytes = fetch(&f, spec.name, &folder.join(format!("{}.partial", f.name)), done, total, progress)?;
            std::fs::write(folder.join(f.name), bytes).map_err(|_| "The model could not be saved.".to_string())?;
            done += f.bytes;
        }
    }
    let active = meaning::Active { model: spec.name.into(), runtime: lib };
    std::fs::write(home.join("active.json"), serde_json::to_string_pretty(&active).unwrap_or_default()).map_err(|_| "The choice could not be saved.".to_string())?;
    progress(total, total);
    Ok(active)
}

/// Removes every model, the runtime and the choice; recall goes back to words.
pub fn remove_files() -> Result<(), String> {
    let home = meaning::home();
    if home.exists() {
        std::fs::remove_dir_all(&home).map_err(|_| "The model files could not be removed. Close anything using them and try again.".to_string())?;
    }
    Ok(())
}

// ---------- Settings > Database > Recall by meaning ----------

fn memory_conn(app: &tauri::AppHandle) -> Option<mysql::Conn> {
    use tauri::Manager;
    let folder = app.state::<crate::settings::SettingsStore>().get().memory_folder?;
    crate::store::source(Path::new(&folder))
}

/// Reads the whole diary into the index, saying how far it is.
fn build_index(app: &tauri::AppHandle) -> Result<meaning::Refreshed, String> {
    use tauri::Emitter;
    let mut conn = memory_conn(app).ok_or("Recall by meaning needs the memory database: move your memory in first (Settings > Database).")?;
    crate::memdb::migrate(&mut conn)?;
    let mut guard = meaning::loaded().ok_or("The model could not be loaded.")?;
    let model = guard.as_mut().ok_or("The model could not be loaded.")?;
    let emitter = app.clone();
    meaning::refresh(&mut conn, model, &mut |done, total| {
        let _ = emitter.emit(INDEX_EVENT, serde_json::json!({ "done": done, "total": total }));
    })
}

#[tauri::command]
pub async fn recall_meaning_status(app: tauri::AppHandle) -> Status {
    tauri::async_runtime::spawn_blocking(move || {
        let mut conn = memory_conn(&app);
        if let Some(c) = conn.as_mut() {
            let _ = crate::memdb::migrate(c);
        }
        status(conn.as_mut())
    })
    .await
    .unwrap_or_else(|_| status(None))
}

/// The member chose a model: it comes down (the size was said on the button), then the diary is read.
#[tauri::command]
pub async fn recall_meaning_install(app: tauri::AppHandle, model: String) -> Result<meaning::Refreshed, String> {
    let spec = meaning::spec(&model).ok_or("That is not a model Castle knows.")?;
    tauri::async_runtime::spawn_blocking(move || {
        use tauri::Emitter;
        let emitter = app.clone();
        install(spec, &move |done, total| {
            let _ = emitter.emit(DOWNLOAD_EVENT, serde_json::json!({ "done": done, "total": total }));
        })?;
        build_index(&app)
    })
    .await
    .map_err(|_| "The download stopped.".to_string())?
}

/// Reads the whole diary again (only the texts the index has not seen go through the model).
#[tauri::command]
pub async fn recall_meaning_rebuild(app: tauri::AppHandle) -> Result<meaning::Refreshed, String> {
    tauri::async_runtime::spawn_blocking(move || build_index(&app)).await.map_err(|_| "The reading stopped.".to_string())?
}

/// Removes the models, the runtime and the index rows; recall finds by words again.
#[tauri::command]
pub async fn recall_meaning_remove(app: tauri::AppHandle) -> Result<Status, String> {
    tauri::async_runtime::spawn_blocking(move || {
        use mysql::prelude::Queryable;
        // the model lets go of its files first (Windows keeps an open file from being deleted)
        meaning::unload();
        remove_files()?;
        let mut conn = memory_conn(&app);
        if let Some(c) = conn.as_mut() {
            let _ = c.query_drop("DELETE FROM recall_vectors");
            let _ = c.query_drop("DELETE FROM recall_chunks");
        }
        Ok(status(conn.as_mut()))
    })
    .await
    .map_err(|_| "Removing stopped.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pinned_file_has_a_full_fingerprint_and_size() {
        for model in ["e5-small", "bge-m3"] {
            let f = files(model);
            assert_eq!(f.len(), 2, "{model}: the model and its tokenizer");
            for p in f {
                assert_eq!(p.sha256.len(), 64);
                assert!(p.sha256.chars().all(|c| c.is_ascii_hexdigit()));
                assert!(p.bytes > 1_000_000 && p.url.starts_with("https://huggingface.co/Xenova/") && p.url.contains("/resolve/"));
                assert!(!p.url.contains("/resolve/main/"), "pinned to a revision, never main");
            }
        }
        assert!(files("nope").is_empty());
        if let Some((p, inside)) = runtime() {
            assert!(p.url.starts_with("https://files.pythonhosted.org/") && p.url.contains(RUNTIME_VERSION));
            assert_eq!(p.sha256.len(), 64);
            assert!(inside.ends_with(p.name));
        }
    }

    #[test]
    fn the_small_model_is_the_lighter_choice() {
        let size = |m: &str| files(m).iter().map(|f| f.bytes).sum::<u64>();
        assert!(size("e5-small") < 150_000_000 && size("bge-m3") > 500_000_000);
    }

    /// Opt-in and real (about 143 MB): the pinned runtime and the small model come down into
    /// CASTLE_MODELS_HOME, load, and two sentences that mean the same sit closer than one that does not.
    #[test]
    #[ignore]
    fn the_small_model_comes_down_loads_and_finds_meaning() {
        assert!(std::env::var_os("CASTLE_MODELS_HOME").is_some(), "set CASTLE_MODELS_HOME to a scratch folder");
        let active = install(meaning::E5_SMALL, &|_, _| {}).expect("install");
        let mut model = meaning::Onnx::load(&active.runtime, &meaning::home().join("e5-small"), meaning::E5_SMALL).expect("load");
        use meaning::Embed;
        // Home's Python embedder on the same files gave the same numbers to three places (Nov 30 2026)
        let v = model
            .embed(&["We planted tomatoes in the garden this morning.".into(), "The build finally passed after midnight.".into()], false)
            .expect("embed");
        let q = model.embed(&["menanam tomato di kebun".into()], true).expect("embed").remove(0);
        let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>();
        assert_eq!(v[0].len(), 384, "e5-small gives 384 numbers");
        assert!((dot(&v[0], &v[0]) - 1.0).abs() < 1e-3, "length 1");
        assert!(dot(&q, &v[0]) > dot(&q, &v[1]), "the garden, asked in Malay, is nearer than the build");
    }

    /// Opt-in measure on a real memory (CASTLE_MEMORY = its folder, CASTLE_MODELS_HOME = a scratch
    /// folder): each model's first reading of the whole diary, timed, and what one question finds.
    /// It writes only the index tables, which are rebuilt from the diary at any time.
    #[test]
    #[ignore]
    fn measure_both_models_on_a_real_memory() {
        use mysql::prelude::Queryable;
        let folder = std::path::PathBuf::from(std::env::var("CASTLE_MEMORY").expect("CASTLE_MEMORY"));
        let mut conn = crate::store::source(&folder).expect("the memory lives in its database");
        crate::memdb::migrate(&mut conn).unwrap();
        let question = std::env::var("CASTLE_MEASURE_ASK").unwrap_or_else(|_| "a happy evening together".into());
        for spec in meaning::MODELS {
            let started = std::time::Instant::now();
            let active = install(spec, &|_, _| {}).expect("install");
            let downloaded = started.elapsed();
            conn.exec_drop("DELETE FROM recall_vectors WHERE model = ?", (spec.name,)).unwrap();
            let mut model = meaning::Onnx::load(&active.runtime, &meaning::home().join(spec.name), spec).expect("load");
            let started = std::time::Instant::now();
            let r = meaning::refresh(&mut conn, &mut model, &mut |_, _| {}).expect("refresh");
            let read = started.elapsed();
            let bytes: u64 = conn.exec_first("SELECT COALESCE(SUM(LENGTH(vector)), 0) FROM recall_vectors WHERE model = ?", (spec.name,)).unwrap().unwrap_or(0);
            let near = meaning::nearest(&mut conn, &mut model, &question, 3).unwrap();
            eprintln!(
                "MEASURE {} · download {:.0}s · {} pieces read in {:.1}s ({:.0} ms a piece) · {} KB of vectors · nearest: {:?}",
                spec.name,
                downloaded.as_secs_f64(),
                r.chunks,
                read.as_secs_f64(),
                read.as_secs_f64() * 1000.0 / r.embedded.max(1) as f64,
                bytes / 1024,
                near.iter().map(|n| (n.entry_id, (n.score * 1000.0).round() / 1000.0)).collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn a_library_comes_out_of_its_wheel() {
        let mut wheel = Vec::new();
        {
            let mut z = zip::ZipWriter::new(std::io::Cursor::new(&mut wheel));
            z.start_file("onnxruntime/capi/onnxruntime.dll", zip::write::SimpleFileOptions::default()).unwrap();
            std::io::Write::write_all(&mut z, b"library").unwrap();
            z.finish().unwrap();
        }
        assert_eq!(from_wheel(&wheel, "onnxruntime/capi/onnxruntime.dll").unwrap(), b"library");
        assert!(from_wheel(&wheel, "missing.dll").is_err());
    }
}
