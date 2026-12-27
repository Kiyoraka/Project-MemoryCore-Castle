//! BROWSER's only road while its VPN is wanted (browser_vpn.rs), mapped from the Alice Keep's Phase 19.
//! WebView2 takes its proxy only when the pages' browser starts, and every page shares one profile, so
//! on Windows the pages always go through this small local SOCKS5 server and the VPN switch never
//! rebuilds a tab:
//!
//! - **VPN off**: it dials the address directly, as if there were no proxy.
//! - **VPN on**: it binds each outgoing socket to the VPN adapter's IPv4 before connecting, so under
//!   Windows' strong host model the page's traffic leaves through the tunnel only; the rest of the PC
//!   never does.
//! - **VPN wanted but down** (connecting, or dropped): it refuses. The pages wait; they never fall back
//!   to the member's own line without their word.
//!
//! A connection keeps the road it was opened on, so when the road changes every connection on another one is
//! closed (`close_others`): the page opens it again, on the road of now.
//!
//! It listens on 127.0.0.1 only, on a free port chosen at start, CONNECT only, no authentication
//! (nothing outside the PC can reach it). Names are resolved here, so the page's DNS follows the same road.

use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Shutdown, SocketAddr, SocketAddrV4, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

const DIAL_CAP: Duration = Duration::from_secs(15);
const IDLE_CAP: Duration = Duration::from_secs(300);

static PORT: OnceLock<u16> = OnceLock::new();

/// Where a CONNECT asks to go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Name(String, u16),
    Addr(SocketAddr),
}

/// The road for one connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Road {
    Direct,
    Through(Ipv4Addr),
    Refuse,
}

/// The road now: the VPN's address while it is up, a refusal while it is wanted but down, else direct.
pub fn road_now() -> Road {
    crate::browser_vpn::road()
}

/// The connections open now, each with the road it was opened on.
struct Live(Mutex<(u64, Vec<(u64, Road, TcpStream, TcpStream)>)>);

static LIVE: Live = Live::new();

impl Live {
    const fn new() -> Live {
        Live(Mutex::new((0, Vec::new())))
    }

    fn keep(&self, road: Road, client: &TcpStream, upstream: &TcpStream) -> std::io::Result<Kept<'_>> {
        let ends = (client.try_clone()?, upstream.try_clone()?);
        let mut live = self.0.lock().unwrap_or_else(|p| p.into_inner());
        live.0 += 1;
        let id = live.0;
        live.1.push((id, road, ends.0, ends.1));
        Ok(Kept(self, id))
    }

    /// Closes every connection that is not on `road`.
    fn close_others(&self, road: Road) {
        let live = self.0.lock().unwrap_or_else(|p| p.into_inner());
        for (_, _, client, upstream) in live.1.iter().filter(|c| c.1 != road) {
            let _ = client.shutdown(Shutdown::Both);
            let _ = upstream.shutdown(Shutdown::Both);
        }
    }
}

/// One connection on the list, off it when it ends.
struct Kept<'a>(&'a Live, u64);

impl Drop for Kept<'_> {
    fn drop(&mut self) {
        self.0 .0.lock().unwrap_or_else(|p| p.into_inner()).1.retain(|c| c.0 != self.1);
    }
}

/// The road has changed: no page stays on another one.
pub fn close_others(road: Road) {
    LIVE.close_others(road);
}

// ---------------------------------------------------------------- pure

/// The client's greeting (`05 n methods...`): whether it offers "no authentication". Pure.
pub fn greeting_ok(bytes: &[u8]) -> bool {
    bytes.len() >= 2 && bytes[0] == 5 && bytes.len() >= 2 + bytes[1] as usize && bytes[2..2 + bytes[1] as usize].contains(&0)
}

/// A CONNECT request (`05 01 00 atyp addr port`). -> the target, or the SOCKS reply code that refuses it. Pure.
pub fn parse_request(bytes: &[u8]) -> Result<Target, u8> {
    if bytes.len() < 7 || bytes[0] != 5 {
        return Err(1);
    }
    if bytes[1] != 1 {
        return Err(7); // command not supported: CONNECT only
    }
    let port_at = |i: usize| -> Result<u16, u8> { bytes.get(i..i + 2).map(|p| u16::from_be_bytes([p[0], p[1]])).ok_or(1) };
    match bytes[3] {
        1 if bytes.len() >= 10 => {
            let ip = Ipv4Addr::new(bytes[4], bytes[5], bytes[6], bytes[7]);
            Ok(Target::Addr(SocketAddr::new(IpAddr::V4(ip), port_at(8)?)))
        }
        3 => {
            let n = bytes[4] as usize;
            let name = bytes.get(5..5 + n).ok_or(1u8)?;
            let name = std::str::from_utf8(name).map_err(|_| 1u8)?;
            if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.') {
                return Err(1);
            }
            Ok(Target::Name(name.to_ascii_lowercase(), port_at(5 + n)?))
        }
        4 if bytes.len() >= 22 => {
            let mut a = [0u8; 16];
            a.copy_from_slice(&bytes[4..20]);
            Ok(Target::Addr(SocketAddr::new(IpAddr::V6(a.into()), port_at(20)?)))
        }
        _ => Err(8), // address type not supported
    }
}

/// The SOCKS reply with this code (0 = success), its bound address left empty. Pure.
pub fn reply(code: u8) -> [u8; 10] {
    [5, code, 0, 1, 0, 0, 0, 0, 0, 0]
}

/// The addresses to try for a target on a road: through the VPN only IPv4 (the adapter's family). Pure but for
/// the name lookup.
fn addresses(target: &Target, road: Road) -> Vec<SocketAddr> {
    let all: Vec<SocketAddr> = match target {
        Target::Addr(a) => vec![*a],
        Target::Name(n, p) => (n.as_str(), *p).to_socket_addrs().map(|i| i.collect()).unwrap_or_default(),
    };
    match road {
        Road::Through(_) => all.into_iter().filter(|a| a.is_ipv4()).collect(),
        _ => all,
    }
}

// ---------------------------------------------------------------- dialing and relaying

fn dial(addr: SocketAddr, road: Road) -> std::io::Result<TcpStream> {
    match road {
        Road::Refuse => Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "the VPN is down")),
        Road::Direct => TcpStream::connect_timeout(&addr, DIAL_CAP),
        Road::Through(ip) => {
            use socket2::{Domain, Socket, Type};
            let s = Socket::new(Domain::IPV4, Type::STREAM, None)?;
            s.bind(&SocketAddr::V4(SocketAddrV4::new(ip, 0)).into())?;
            s.connect_timeout(&addr.into(), DIAL_CAP)?;
            Ok(s.into())
        }
    }
}

fn pipe(mut from: TcpStream, mut to: TcpStream) {
    let mut buf = [0u8; 16 * 1024];
    loop {
        match from.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                if to.write_all(&buf[..n]).is_err() {
                    break;
                }
            }
        }
    }
    let _ = to.shutdown(Shutdown::Write);
}

/// One page connection, start to end, on the road `road_now` gives.
fn serve(mut client: TcpStream, live: &Live, road_now: impl Fn() -> Road) -> std::io::Result<()> {
    client.set_read_timeout(Some(DIAL_CAP))?;
    let mut buf = [0u8; 300];
    let n = client.read(&mut buf)?;
    if !greeting_ok(&buf[..n]) {
        client.write_all(&[5, 0xff])?;
        return Ok(());
    }
    client.write_all(&[5, 0])?;
    let n = client.read(&mut buf)?;
    let target = match parse_request(&buf[..n]) {
        Ok(t) => t,
        Err(code) => {
            client.write_all(&reply(code))?;
            return Ok(());
        }
    };
    let road = road_now();
    if road == Road::Refuse {
        client.write_all(&reply(2))?; // not allowed by the rules: the VPN is wanted and down
        return Ok(());
    }
    let upstream = addresses(&target, road).into_iter().find_map(|a| dial(a, road).ok());
    let Some(upstream) = upstream else {
        client.write_all(&reply(4))?; // host unreachable
        return Ok(());
    };
    // on the list first, then the road once more: a change while it dialled is not missed
    let _kept = live.keep(road, &client, &upstream)?;
    if road_now() != road {
        client.write_all(&reply(2))?;
        return Ok(());
    }
    client.write_all(&reply(0))?;
    client.set_read_timeout(Some(IDLE_CAP))?;
    upstream.set_read_timeout(Some(IDLE_CAP))?;
    let (c2, u2) = (client.try_clone()?, upstream.try_clone()?);
    let up = std::thread::spawn(move || pipe(c2, u2));
    pipe(upstream, client);
    let _ = up.join();
    Ok(())
}

/// The proxy started on 127.0.0.1 and a free port (once). -> the port, or None if it could not listen.
pub fn start() -> Option<u16> {
    if let Some(p) = PORT.get() {
        return Some(*p);
    }
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).ok()?;
    let port = listener.local_addr().ok()?.port();
    let _ = PORT.set(port);
    std::thread::spawn(move || {
        for conn in listener.incoming().flatten() {
            std::thread::spawn(move || {
                let _ = serve(conn, &LIVE, road_now);
            });
        }
    });
    Some(port)
}

/// The browser's arguments for the proxy, or nothing when it could not start (the pages then go direct, and the
/// card says the VPN is unavailable).
pub fn browser_args() -> String {
    match PORT.get() {
        Some(p) => format!(" --proxy-server=socks5://127.0.0.1:{p} --force-webrtc-ip-handling-policy=disable_non_proxied_udp"),
        None => String::new(),
    }
}

/// Whether the proxy is listening (the VPN can only work when it is).
pub fn running() -> bool {
    PORT.get().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_and_request_are_read_strictly() {
        assert!(greeting_ok(&[5, 1, 0]));
        assert!(greeting_ok(&[5, 2, 2, 0]));
        assert!(!greeting_ok(&[5, 1, 2]));
        assert!(!greeting_ok(&[4, 1, 0]));
        assert_eq!(parse_request(&[5, 1, 0, 1, 127, 0, 0, 1, 0, 80]), Ok(Target::Addr("127.0.0.1:80".parse().unwrap())));
        let mut name = vec![5, 1, 0, 3, 11];
        name.extend_from_slice(b"Example.COM");
        name.extend_from_slice(&443u16.to_be_bytes());
        assert_eq!(parse_request(&name), Ok(Target::Name("example.com".into(), 443)));
        assert_eq!(parse_request(&[5, 2, 0, 1, 1, 1, 1, 1, 0, 80]), Err(7));
        let mut bad = vec![5, 1, 0, 3, 5];
        bad.extend_from_slice(b"a b;c");
        bad.extend_from_slice(&[0, 80]);
        assert_eq!(parse_request(&bad), Err(1));
        assert_eq!(reply(0)[1], 0);
    }

    /// A tiny echo server on 127.0.0.1, its address.
    fn echo() -> SocketAddr {
        let l = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let a = l.local_addr().unwrap();
        std::thread::spawn(move || {
            for mut c in l.incoming().flatten() {
                std::thread::spawn(move || {
                    let mut b = [0u8; 64];
                    while let Ok(n) = c.read(&mut b) {
                        if n == 0 || c.write_all(&b[..n]).is_err() {
                            break;
                        }
                    }
                });
            }
        });
        a
    }

    /// A proxy on its own port with a fixed road, its address.
    fn proxy(road: Road) -> SocketAddr {
        let l = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let a = l.local_addr().unwrap();
        std::thread::spawn(move || {
            for c in l.incoming().flatten() {
                std::thread::spawn(move || {
                    let _ = serve(c, &LIVE, move || road);
                });
            }
        });
        a
    }

    fn connect_through(proxy: SocketAddr, target: SocketAddr) -> (TcpStream, u8) {
        let mut c = TcpStream::connect(proxy).unwrap();
        c.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        c.write_all(&[5, 1, 0]).unwrap();
        let mut hello = [0u8; 2];
        c.read_exact(&mut hello).unwrap();
        assert_eq!(hello, [5, 0]);
        let SocketAddr::V4(t) = target else { panic!() };
        let mut req = vec![5, 1, 0, 1];
        req.extend_from_slice(&t.ip().octets());
        req.extend_from_slice(&t.port().to_be_bytes());
        c.write_all(&req).unwrap();
        let mut r = [0u8; 10];
        c.read_exact(&mut r).unwrap();
        (c, r[1])
    }

    #[test]
    fn a_page_reaches_its_target_directly_when_the_vpn_is_off() {
        let (mut c, code) = connect_through(proxy(Road::Direct), echo());
        assert_eq!(code, 0);
        c.write_all(b"hello keep").unwrap();
        let mut back = [0u8; 10];
        c.read_exact(&mut back).unwrap();
        assert_eq!(&back, b"hello keep");
    }

    #[test]
    fn a_page_waits_when_the_vpn_is_wanted_but_down() {
        let (_, code) = connect_through(proxy(Road::Refuse), echo());
        assert_eq!(code, 2);
    }

    #[test]
    fn a_change_of_road_closes_what_was_opened_on_another() {
        let live: &'static Live = Box::leak(Box::new(Live::new()));
        let now: &'static Mutex<Road> = Box::leak(Box::new(Mutex::new(Road::Direct)));
        let l = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let at = l.local_addr().unwrap();
        std::thread::spawn(move || {
            for c in l.incoming().flatten() {
                std::thread::spawn(move || {
                    let _ = serve(c, live, || *now.lock().unwrap());
                });
            }
        });
        let target = echo();
        let (mut old, _) = connect_through(at, target);
        let vpn = Road::Through(Ipv4Addr::LOCALHOST);
        *now.lock().unwrap() = vpn;
        let (mut new, _) = connect_through(at, target);
        live.close_others(vpn);
        let mut back = [0u8; 2];
        assert!(!matches!(old.read(&mut back), Ok(n) if n > 0), "the old one is closed");
        assert!(old.write_all(b"hi").is_err() || !matches!(old.read(&mut back), Ok(n) if n > 0), "and carries nothing more");
        new.write_all(b"hi").unwrap();
        new.read_exact(&mut back).unwrap();
        assert_eq!(&back, b"hi", "one on the road of now stays");
        drop((old, new));
        let until = std::time::Instant::now() + Duration::from_secs(5);
        while !live.0.lock().unwrap().1.is_empty() {
            assert!(std::time::Instant::now() < until, "an ended connection leaves the list");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn a_road_that_changes_while_it_dials_is_not_used() {
        let asked = std::sync::atomic::AtomicUsize::new(0);
        let l = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let at = l.local_addr().unwrap();
        std::thread::spawn(move || {
            let (c, _) = l.accept().unwrap();
            let _ = serve(c, &Live::new(), || if asked.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 { Road::Direct } else { Road::Refuse });
        });
        assert_eq!(connect_through(at, echo()).1, 2);
    }

    #[test]
    fn a_bound_road_leaves_from_that_address() {
        // bound to loopback stands in for the adapter: the echo server sees the connection come from it
        let (mut c, code) = connect_through(proxy(Road::Through(Ipv4Addr::LOCALHOST)), echo());
        assert_eq!(code, 0);
        c.write_all(b"via").unwrap();
        let mut back = [0u8; 3];
        c.read_exact(&mut back).unwrap();
        assert_eq!(&back, b"via");
    }
}
