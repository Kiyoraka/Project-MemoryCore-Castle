//! Giving memory back. ComfyUI keeps its model in memory after a picture so the next one starts
//! fast; on a computer that is short of memory that can stop other programs (Castle itself
//! included). "Free memory" asks ComfyUI to unload its models (its own `POST /free`) and keeps it
//! running; "Stop" ends a ComfyUI that Castle started. A ComfyUI the member started is never
//! stopped by Castle.
use super::{status_of, stop_started, Launcher, Server, Status, ASK_LIMIT};
use crate::settings::SettingsStore;
use serde_json::json;
use tauri::{AppHandle, Manager};

impl Server {
    /// Asks ComfyUI to unload its models and give their memory back. ComfyUI keeps running.
    pub fn free(&self) -> Result<(), String> {
        let response = self.post("/free", &json!({ "unload_models": true, "free_memory": true }), ASK_LIMIT)?;
        if response.status().is_success() {
            Ok(())
        } else {
            Err(format!("ComfyUI at {} would not free its memory ({}).", self.address(), response.status().as_u16()))
        }
    }
}

/// Whether Castle may stop this ComfyUI: only one Castle started and that is still running.
pub fn may_stop(launcher: &Launcher) -> Result<(), String> {
    if launcher.running() {
        Ok(())
    } else {
        Err("Castle did not start this ComfyUI, so it leaves it running. Close it where you started it.".into())
    }
}

/// Frees ComfyUI's memory, then reads its state again.
#[tauri::command]
pub async fn comfy_free(app: AppHandle) -> Result<Status, String> {
    let comfy = app.state::<SettingsStore>().get().comfy;
    let server = comfy.server()?;
    tauri::async_runtime::spawn_blocking(move || {
        server.free()?;
        Ok(status_of(&server, &app.state::<Launcher>(), &comfy))
    })
    .await
    .map_err(|_| "Freeing stopped before it finished.".to_string())?
}

/// Stops the ComfyUI Castle started (never one the member started), then reads the state again.
#[tauri::command]
pub async fn comfy_stop(app: AppHandle) -> Result<Status, String> {
    let comfy = app.state::<SettingsStore>().get().comfy;
    let server = comfy.server()?;
    tauri::async_runtime::spawn_blocking(move || {
        let launcher = app.state::<Launcher>();
        may_stop(&launcher)?;
        stop_started(&launcher);
        Ok(status_of(&server, &launcher, &comfy))
    })
    .await
    .map_err(|_| "Stopping stopped before it finished.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::super::parse_address;
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    /// A one-request server: answers `status` and hands back the request it got.
    fn one_answer(status: u16) -> (Server, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let server = parse_address(&format!("http://{}", listener.local_addr().unwrap())).unwrap();
        let seen = std::thread::spawn(move || {
            // waits at most 5 s: a request that never comes is an empty string, never a hang
            listener.set_nonblocking(true).unwrap();
            let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
            let mut stream = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(_) if std::time::Instant::now() < until => std::thread::sleep(std::time::Duration::from_millis(10)),
                    Err(_) => return String::new(),
                }
            };
            stream.set_nonblocking(false).unwrap();
            stream.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
            let mut got = Vec::new();
            let mut buf = [0u8; 4096];
            // read the head, then the body its Content-Length names
            loop {
                let n = stream.read(&mut buf).unwrap_or(0);
                if n == 0 {
                    break;
                }
                got.extend_from_slice(&buf[..n]);
                let text = String::from_utf8_lossy(&got).to_string();
                if let Some(head_end) = text.find("\r\n\r\n") {
                    let length = text[..head_end].lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap_or(0))).unwrap_or(0);
                    if got.len() >= head_end + 4 + length {
                        break;
                    }
                }
            }
            let _ = write!(stream, "HTTP/1.1 {status} X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            String::from_utf8_lossy(&got).to_string()
        });
        (server, seen)
    }

    #[test]
    fn free_asks_comfyui_to_unload_its_models() {
        let (server, seen) = one_answer(200);
        assert_eq!(server.free(), Ok(()));
        let request = seen.join().unwrap();
        assert!(request.starts_with("POST /free "), "{request}");
        let body: serde_json::Value = serde_json::from_str(request.split("\r\n\r\n").nth(1).unwrap()).unwrap();
        assert_eq!(body, json!({"unload_models": true, "free_memory": true}));
    }

    #[test]
    fn free_says_so_when_comfyui_refuses_or_is_not_there() {
        let (server, seen) = one_answer(500);
        let said = server.free().unwrap_err();
        seen.join().unwrap();
        assert!(said.contains("500"), "{said}");
        let gone = parse_address("http://127.0.0.1:9").unwrap();
        assert!(gone.free().unwrap_err().contains("did not answer"));
    }

    #[test]
    fn a_stop_while_starting_ends_the_wait_at_once() {
        #[cfg(windows)]
        const LONG: &str = "ping -n 30 127.0.0.1 > nul";
        #[cfg(not(windows))]
        const LONG: &str = "sleep 30";
        let launcher = Launcher::default();
        let log = std::env::temp_dir().join(format!("castle-comfy-stop-{}.log", std::process::id()));
        let nobody = parse_address("http://127.0.0.1:9").unwrap();
        let began = std::time::Instant::now();
        let said = std::thread::scope(|scope| {
            scope.spawn(|| {
                // Stop is pressed once the start command is going
                while !launcher.running() {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                std::thread::sleep(std::time::Duration::from_millis(200));
                stop_started(&launcher);
            });
            super::super::ensure_up(&nobody, LONG, &launcher, &log, std::time::Duration::from_secs(20), std::time::Duration::from_millis(20), &|| false).unwrap_err()
        });
        let _ = std::fs::remove_file(&log);
        assert!(began.elapsed() < std::time::Duration::from_secs(5), "waited {:?}", began.elapsed());
        assert!(said.contains("stopped"), "{said}");
    }

    #[test]
    fn only_a_comfyui_castle_started_may_be_stopped() {
        let launcher = Launcher::default();
        let said = may_stop(&launcher).unwrap_err();
        assert!(said.contains("did not start"), "{said}");
    }
}
