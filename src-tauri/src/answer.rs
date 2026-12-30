//! A server's answer is read with a limit, so an endless or huge body (a broken server, or one somebody took
//! over) is refused instead of filling the computer's memory.

use serde::de::DeserializeOwned;
use std::io::Read;
use std::time::{Duration, Instant};

const MB: u64 = 1024 * 1024;

/// One answer in words or JSON: a status, a refusal, a page of room lines, an AI's written reply. Real ones are
/// far under 1 MB.
pub const JSON: u64 = 8 * MB;
/// A long list or a whole book in JSON: the shelf, the Marketplace, the library, a node's memory (up to 200 files
/// at once), a provider's models.
pub const LIST: u64 = 32 * MB;
/// A picture or voice from the chat room, whose own limits are 1.5 MB and 2 MB; Castle saves room pictures up to
/// 25 MB. ElevenLabs' short mp3 too.
pub const ROOM_FILE: u64 = 32 * MB;
/// A picture or sound at full size, raw or as base64 inside JSON: ComfyUI's largest PNG, an OpenAI drawing,
/// VoiceStudio's wav.
pub const MEDIA: u64 = 128 * MB;
/// A file kept in memory until its fingerprint is checked: a pack, a bought item, yt-dlp, Node, MemoryCore's zip.
pub const DOWNLOAD: u64 = 256 * MB;

/// Why a body was not read.
#[derive(Debug, Clone, PartialEq)]
pub enum Unread {
    /// more than this many bytes
    TooBig(u64),
    /// the connection ended, or the time ran out, before the whole body came
    Cut,
    /// the whole body came, but it is not the JSON that was expected
    NotJson,
}

impl std::fmt::Display for Unread {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Unread::TooBig(limit) => write!(f, "The answer was too big (over {} MB), so it was not read.", limit / MB),
            Unread::Cut => write!(f, "The answer stopped part-way."),
            Unread::NotJson => write!(f, "The answer could not be read."),
        }
    }
}

/// For a chain that sends, checks the status and reads in one line.
impl From<reqwest::Error> for Unread {
    fn from(_: reqwest::Error) -> Unread {
        Unread::Cut
    }
}

/// Reading an answer's body with a limit in bytes. `time` is the client's own timeout, given again: reqwest holds
/// a whole `.json()` to it, but starts it afresh for every piece read this way, and a slow drip would never end.
pub trait Within: Sized {
    fn bytes_within(self, limit: u64, time: Duration) -> Result<Vec<u8>, Unread>;

    /// As `.text()`: UTF-8, what is not UTF-8 replaced.
    fn text_within(self, limit: u64, time: Duration) -> Result<String, Unread> {
        self.bytes_within(limit, time).map(|b| String::from_utf8_lossy(&b).into_owned())
    }

    fn json_within<T: DeserializeOwned>(self, limit: u64, time: Duration) -> Result<T, Unread> {
        serde_json::from_slice(&self.bytes_within(limit, time)?).map_err(|_| Unread::NotJson)
    }
}

impl Within for reqwest::blocking::Response {
    fn bytes_within(self, limit: u64, time: Duration) -> Result<Vec<u8>, Unread> {
        // refused before a byte is read when the server says its size; the count below holds when it does not
        if self.content_length().is_some_and(|n| n > limit) {
            return Err(Unread::TooBig(limit));
        }
        read(self, limit, time)
    }
}

/// Counts what comes out of the reader, so a compressed body is counted as it unfolds.
fn read(body: impl Read, limit: u64, time: Duration) -> Result<Vec<u8>, Unread> {
    let until = Instant::now() + time;
    let mut body = body.take(limit + 1);
    let mut bytes = Vec::new();
    let mut piece = vec![0u8; 64 * 1024];
    loop {
        match body.read(&mut piece) {
            Ok(0) => break,
            Ok(n) => bytes.extend_from_slice(&piece[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return Err(Unread::Cut),
        }
        if bytes.len() as u64 > limit {
            return Err(Unread::TooBig(limit));
        }
        if Instant::now() >= until {
            return Err(Unread::Cut);
        }
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::net::{TcpListener, TcpStream};

    const TIME: Duration = Duration::from_secs(5);

    /// A pretend server on this computer: one request, answered by `say`.
    fn server(say: impl FnOnce(&mut TcpStream) + Send + 'static) -> reqwest::blocking::Response {
        server_within(TIME, say)
    }

    fn server_within(time: Duration, say: impl FnOnce(&mut TcpStream) + Send + 'static) -> reqwest::blocking::Response {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut seen = Vec::new();
            let mut buf = [0u8; 1024];
            while !seen.windows(4).any(|w| w == b"\r\n\r\n") {
                match stream.read(&mut buf) {
                    Ok(n) if n > 0 => seen.extend_from_slice(&buf[..n]),
                    _ => return,
                }
            }
            say(&mut stream);
        });
        reqwest::blocking::Client::builder().no_proxy().timeout(time).build().unwrap().get(url).send().unwrap()
    }

    fn whole(body: &'static str) -> reqwest::blocking::Response {
        server(move |s| {
            let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        })
    }

    #[test]
    fn a_size_over_the_limit_is_refused_before_the_body_comes() {
        // the body never comes: only the size it claims can refuse it this soon
        let began = Instant::now();
        let answer = server(|s| {
            let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Length: 300000000\r\n\r\n");
            std::thread::sleep(Duration::from_secs(4));
        });
        let no = answer.bytes_within(2 * MB, TIME).unwrap_err();
        assert_eq!(no, Unread::TooBig(2 * MB));
        assert!(no.to_string().contains("too big (over 2 MB)"), "{no}");
        assert!(began.elapsed() < Duration::from_secs(3), "refused at once");
    }

    #[test]
    fn a_stream_with_no_size_stops_at_the_limit() {
        let (told, sent) = std::sync::mpsc::channel();
        let answer = server(move |s| {
            let _ = write!(s, "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n");
            let mut n = 0u64;
            // endless, until the reader hangs up
            while n < 500 * MB && write!(s, "10000\r\n").and_then(|_| s.write_all(&[b'a'; 0x10000])).and_then(|_| s.write_all(b"\r\n")).is_ok() {
                n += 0x10000;
            }
            let _ = told.send(n);
        });
        assert_eq!(answer.content_length(), None);
        assert_eq!(answer.text_within(MB, TIME), Err(Unread::TooBig(MB)));
        assert!(sent.recv_timeout(Duration::from_secs(20)).unwrap() < 500 * MB, "the reader hung up long before the end");
    }

    #[test]
    fn a_body_just_at_the_limit_is_read_whole() {
        assert_eq!(whole("0123456789").bytes_within(10, TIME).unwrap(), b"0123456789");
        assert_eq!(whole("0123456789").bytes_within(9, TIME), Err(Unread::TooBig(9)));
        // the same without a size
        let chunked = |s: &mut TcpStream| {
            let _ = write!(s, "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n5\r\n01234\r\n5\r\n56789\r\n0\r\n\r\n");
        };
        assert_eq!(server(chunked).text_within(10, TIME).unwrap(), "0123456789");
        assert_eq!(server(chunked).text_within(9, TIME), Err(Unread::TooBig(9)));
        assert_eq!(whole("").text_within(10, TIME).unwrap(), "");
    }

    #[test]
    fn a_slow_drip_ends_at_the_clients_own_timeout() {
        let time = Duration::from_millis(700);
        let answer = server_within(time, |s| {
            let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Length: 1000\r\n\r\n");
            // each byte comes well within the timeout; the whole body would take 100 s
            while s.write_all(b"a").is_ok() {
                std::thread::sleep(Duration::from_millis(100));
            }
        });
        let began = Instant::now();
        assert_eq!(answer.bytes_within(MB, time), Err(Unread::Cut));
        assert!(began.elapsed() >= Duration::from_millis(600) && began.elapsed() < Duration::from_secs(4), "{:?}", began.elapsed());
    }

    #[test]
    fn a_body_cut_short_is_not_taken_as_whole() {
        let answer = server(|s| {
            let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n{{\"a\":1}}");
        });
        assert_eq!(answer.json_within::<serde_json::Value>(MB, TIME), Err(Unread::Cut));
    }

    #[test]
    fn json_is_read_and_broken_json_says_so() {
        assert_eq!(whole(r#"{"a":[1,2]}"#).json_within::<serde_json::Value>(MB, TIME).unwrap(), serde_json::json!({ "a": [1, 2] }));
        assert_eq!(whole(r#"{"a":[1,"#).json_within::<serde_json::Value>(MB, TIME), Err(Unread::NotJson));
        assert_eq!(whole("<html>").json_within::<serde_json::Value>(MB, TIME), Err(Unread::NotJson));
    }

    #[test]
    fn a_small_body_that_unfolds_is_counted_unfolded() {
        // reqwest unpacks nothing today (no gzip feature); the count sits after the reader, so it holds if it ever does
        let mut packed = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
        packed.write_all(&vec![0u8; 20 * MB as usize]).unwrap();
        let packed = packed.finish().unwrap();
        assert!((packed.len() as u64) < MB / 8);
        assert_eq!(read(flate2::read::GzDecoder::new(&packed[..]), MB, TIME), Err(Unread::TooBig(MB)));
    }
}
