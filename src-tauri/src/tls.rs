//! One encryption library for every secure connection of Castle's own process.
//!
//! rustls holds two here: `ring` (the database, the updater) and `aws-lc-rs` (brought by the torrent engine). With two
//! and none chosen, the first secure web socket ends its thread instead of connecting.

/// Chooses `ring`, once; a choice already made stays.
pub fn choose() {
    let _ = rustls::crypto::ring::default_provider().install_default();
}

#[cfg(test)]
mod tests {
    /// Castle's own web sockets (Discord's bridge, COMMAND's sessions) begin a secure connection the same way.
    #[test]
    fn a_secure_web_socket_begins() {
        super::choose();
        super::choose();
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let stream = std::net::TcpStream::connect(port.local_addr().unwrap()).unwrap();
        let hung_up = std::thread::spawn(move || drop(port.accept()));
        assert!(tungstenite::client_tls("wss://localhost/", stream).is_err(), "nobody answers, and nothing panics");
        hung_up.join().unwrap();
    }
}
