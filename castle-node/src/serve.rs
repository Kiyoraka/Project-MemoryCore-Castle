//! The node's server: every address in node.json, until asked to stop. `castle-node serve` and the windowless
//! `castle-node-agent` both run it.

use std::sync::Arc;

use crate::{http, memory_cli, App};

pub fn serve(app: Arc<App>) -> Result<(), String> {
    let addresses = app.options.listen_addresses()?;
    memory_cli::write_shim(&app.options);
    // the hardware is read once; on some machines the first read is slow, so it is done now, not when asked
    std::thread::spawn(|| {
        crate::hardware::read();
    });
    let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build().map_err(|e| e.to_string())?;
    runtime.block_on(async move {
        let mut servers = Vec::new();
        for address in addresses {
            let listener = tokio::net::TcpListener::bind(address)
                .await
                .map_err(|e| format!("The node could not listen on {address}: {e}"))?;
            eprintln!("castle-node {} listens on http://{address}", env!("CARGO_PKG_VERSION"));
            let router = http::router(app.clone());
            servers.push(tokio::spawn(async move { axum::serve(listener, router).await }));
        }
        eprintln!("data folder: {}", app.options.data_folder.display());
    // `uninstall` and a second `install` find the running node by this file.
    let pid = crate::install::pid_file(&app.options.data_folder);
    let _ = std::fs::write(&pid, std::process::id().to_string());
        tokio::select! {
            _ = asked_to_stop() => { eprintln!("stopping"); let _ = std::fs::remove_file(&pid); Ok(()) }
            ended = futures_first(servers) => Err(format!("A listener ended: {ended}")),
        }
    })
}

/// Ctrl+C anywhere; on Linux also the stop a service manager sends (SIGTERM), so a stop is a clean exit.
async fn asked_to_stop() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        if let Ok(mut term) = signal(SignalKind::terminate()) {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {}
                _ = term.recv() => {}
            }
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}

/// Waits for the first listener task to end and says why.
async fn futures_first(servers: Vec<tokio::task::JoinHandle<std::io::Result<()>>>) -> String {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(1);
    for server in servers {
        let tx = tx.clone();
        tokio::spawn(async move {
            let why = match server.await {
                Ok(Ok(())) => "it closed".to_string(),
                Ok(Err(e)) => e.to_string(),
                Err(e) => e.to_string(),
            };
            let _ = tx.send(why).await;
        });
    }
    rx.recv().await.unwrap_or_else(|| "no listener".to_string())
}
