//! Getting a connection to a host on the internet through NATs and
//! firewalls.
//!
//! A guest that knows the host's room on the match service races several
//! paths and keeps the first one that works:
//! 1. **direct TCP** to the address typed in, to the router port the host
//!    mapped (UPnP / NAT-PMP / PCP), and to the host's LAN addresses (for a
//!    guest on the same network whose router can't hairpin). Each is checked
//!    with a "knock" that the host answers with its room, so a different
//!    game on the same address is never joined by mistake;
//! 2. **UDP hole punching**: both sides send to the addresses the service saw
//!    them at, which opens both NATs (and both stateful host firewalls, since
//!    each side's traffic is a reply to its own) for a reliable
//!    [`UdpStream`];
//! 3. **TCP relay** through the service, after the punch fails or takes too
//!    long. Every machine can open an outgoing TCP connection, so this works
//!    behind symmetric/carrier-grade NAT and strict firewalls.
//!
//! The host never needs an inbound firewall rule for paths 2 and 3.
use crate::lan::LAN_PROTOCOL;
use crate::matchmaker::clean_room;
use crate::transport::{self, read_line, Conn, UdpStream, KIND_PROBE, KIND_PROBE_ACK};
use serde_json::{json, Value};
use std::io::{self, Write};
use std::net::{IpAddr, SocketAddr, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

/// Bytes a meet/punch request is padded to (the service never answers
/// bigger than the request).
const MEET_PAD: usize = 700;
const PUNCH_PAD: usize = 300;
/// How long the punch gets before the relay is tried as well.
const RELAY_AFTER: Duration = Duration::from_millis(2500);
const PUNCH_TIME: Duration = Duration::from_secs(8);
const DIRECT_HEAD_START: Duration = Duration::from_millis(600);
const KNOCK_TIMEOUT: Duration = Duration::from_millis(1500);

/// Which paths a guest may use (all of them, normally).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paths {
    pub direct: bool,
    pub punch: bool,
    pub relay: bool,
}

impl Default for Paths {
    fn default() -> Self {
        Self {
            direct: true,
            punch: true,
            relay: true,
        }
    }
}

/// How a guest reaches its host.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Route {
    /// An address to try directly (LAN, port forward, VPN).
    pub address: Option<SocketAddr>,
    /// The match service and the host's room on it.
    pub service: Option<SocketAddr>,
    pub room: Option<String>,
    pub paths: Paths,
}

impl Route {
    pub fn direct(address: SocketAddr) -> Self {
        Self {
            address: Some(address),
            ..Self::default()
        }
    }
    pub fn room(service: SocketAddr, room: &str) -> Self {
        Self {
            service: Some(service),
            room: Some(clean_room(room)),
            ..Self::default()
        }
    }
}

/// How a connection was made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathKind {
    Direct,
    Punched,
    Relayed,
}

impl PathKind {
    pub fn label(self) -> &'static str {
        match self {
            PathKind::Direct => "direct",
            PathKind::Punched => "peer-to-peer (UDP)",
            PathKind::Relayed => "relayed",
        }
    }
}

/// What the service told us about a room.
#[derive(Clone, Debug)]
pub(crate) struct Meeting {
    pub ticket: String,
    pub host_ip: IpAddr,
    pub port: u16,
    pub ext_port: u16,
    pub local: Vec<SocketAddr>,
    pub relay_port: u16,
}

/// Both peers derive the UDP session tag from the ticket.
pub(crate) fn session_of(ticket: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in ticket.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

fn padded(mut v: Value, size: usize) -> Vec<u8> {
    let len = v.to_string().len();
    v["pad"] = json!("0".repeat(size.saturating_sub(len + 10)));
    v.to_string().into_bytes()
}

/// Ask the service to introduce us to a room's host.
pub(crate) fn meet(service: SocketAddr, room: &str, timeout: Duration) -> Result<Meeting, String> {
    let socket = UdpSocket::bind(unspecified(service)).map_err(|e| e.to_string())?;
    socket
        .set_read_timeout(Some(Duration::from_millis(100)))
        .map_err(|e| e.to_string())?;
    let request = padded(
        json!({"type":"meet","protocol":LAN_PROTOCOL,"room":clean_room(room)}),
        MEET_PAD,
    );
    let start = Instant::now();
    let mut sent: Option<Instant> = None;
    let mut buf = [0u8; 2048];
    while start.elapsed() < timeout {
        // The service answers each address at most twice a second.
        if sent.is_none_or(|t| t.elapsed() >= Duration::from_millis(600)) {
            socket
                .send_to(&request, service)
                .map_err(|e| e.to_string())?;
            sent = Some(Instant::now());
        }
        let Ok((n, from)) = socket.recv_from(&mut buf) else {
            continue;
        };
        if from != service {
            continue;
        }
        let Ok(v) = serde_json::from_slice::<Value>(&buf[..n]) else {
            continue;
        };
        match v["type"].as_str() {
            Some("meet-failed") => {
                return Err(match v["reason"].as_str() {
                    Some("no-such-room") => "No game with that room code is open.".into(),
                    _ => "The match service is busy; try again in a moment.".into(),
                })
            }
            Some("meet") => {
                let parse_port = |k: &str| {
                    v[k].as_u64()
                        .and_then(|p| u16::try_from(p).ok())
                        .unwrap_or(0)
                };
                return Ok(Meeting {
                    ticket: v["ticket"]
                        .as_str()
                        .unwrap_or("")
                        .chars()
                        .take(64)
                        .collect(),
                    host_ip: v["host"]
                        .as_str()
                        .and_then(|s| s.parse().ok())
                        .ok_or("bad meet answer")?,
                    port: parse_port("port"),
                    ext_port: parse_port("ext_port"),
                    local: v["local"]
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .filter_map(|x| x.as_str()?.parse().ok())
                                .take(4)
                                .collect()
                        })
                        .unwrap_or_default(),
                    relay_port: parse_port("relay"),
                });
            }
            _ => {}
        }
    }
    Err("The match service did not answer.".into())
}

fn unspecified(peer: SocketAddr) -> SocketAddr {
    match peer {
        SocketAddr::V4(_) => SocketAddr::from(([0, 0, 0, 0], 0)),
        SocketAddr::V6(_) => SocketAddr::from(([0u16; 8], 0)),
    }
}

/// TCP straight to `address`; with a room, check the host answers for it.
pub(crate) fn direct(
    address: SocketAddr,
    room: Option<&str>,
    timeout: Duration,
) -> Result<Conn, String> {
    let mut stream = TcpStream::connect_timeout(&address, timeout).map_err(|e| e.to_string())?;
    stream.set_nodelay(true).map_err(|e| e.to_string())?;
    if let Some(room) = room {
        stream
            .set_read_timeout(Some(KNOCK_TIMEOUT))
            .map_err(|e| e.to_string())?;
        stream
            .set_write_timeout(Some(KNOCK_TIMEOUT))
            .map_err(|e| e.to_string())?;
        let knock = json!({"type":"knock","protocol":LAN_PROTOCOL,"room":room});
        stream
            .write_all(format!("{knock}\n").as_bytes())
            .map_err(|e| e.to_string())?;
        let line = read_line(&mut stream, 512).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&line).map_err(|e| e.to_string())?;
        if v["type"] != "knock" || v["room"].as_str().map(clean_room).as_deref() != Some(room) {
            return Err("a different game answered".into());
        }
    }
    Ok(Conn::Tcp(stream))
}

/// Punch a UDP path to the other side of `ticket`.
pub(crate) fn punch(
    service: SocketAddr,
    ticket: &str,
    role: &str,
    timeout: Duration,
    cancel: &AtomicBool,
) -> Result<UdpStream, String> {
    let socket = UdpSocket::bind(unspecified(service)).map_err(|e| e.to_string())?;
    socket
        .set_read_timeout(Some(Duration::from_millis(30)))
        .map_err(|e| e.to_string())?;
    let port = socket.local_addr().map_err(|e| e.to_string())?.port();
    let local = crate::portmap::local_ipv4()
        .map(|ip| SocketAddr::from((ip, port)).to_string())
        .unwrap_or_default();
    let session = session_of(ticket);
    let request = padded(
        json!({"type":"punch","protocol":LAN_PROTOCOL,"ticket":ticket,"role":role,"local":local}),
        PUNCH_PAD,
    );
    let probe = transport::header(KIND_PROBE, 0, session, 0, 0);
    let probe_ack = transport::header(KIND_PROBE_ACK, 0, session, 0, 0);
    let mut candidates: Vec<SocketAddr> = Vec::new();
    let start = Instant::now();
    let mut last_register: Option<Instant> = None;
    let mut last_probe: Option<Instant> = None;
    let mut buf = [0u8; 2048];
    while start.elapsed() < timeout && !cancel.load(Ordering::Relaxed) {
        if last_register.is_none_or(|t| {
            t.elapsed() >= Duration::from_millis(if candidates.is_empty() { 250 } else { 1000 })
        }) {
            let _ = socket.send_to(&request, service);
            last_register = Some(Instant::now());
        }
        if !candidates.is_empty()
            && last_probe.is_none_or(|t| t.elapsed() >= Duration::from_millis(80))
        {
            for c in &candidates {
                let _ = socket.send_to(&probe, *c);
            }
            last_probe = Some(Instant::now());
        }
        let (n, from) = match socket.recv_from(&mut buf) {
            Ok(v) => v,
            Err(_) => continue,
        };
        if from == service {
            let Ok(v) = serde_json::from_slice::<Value>(&buf[..n]) else {
                continue;
            };
            if v["type"] == "peer" && v["ticket"] == ticket {
                for key in ["addr", "local"] {
                    if let Some(a) = v[key].as_str().and_then(|s| s.parse::<SocketAddr>().ok()) {
                        if !candidates.contains(&a) && !a.ip().is_unspecified() {
                            candidates.push(a);
                        }
                    }
                }
            }
            continue;
        }
        let Some(p) = transport::parse(&buf[..n]) else {
            continue;
        };
        if p.session != session {
            continue;
        }
        if p.kind == KIND_PROBE {
            let _ = socket.send_to(&probe_ack, from);
        }
        // Any packet of ours from there: the path is open both ways (it got
        // through our NAT, and the peer only sends after hearing about us).
        return UdpStream::start(socket, from, session).map_err(|e| e.to_string());
    }
    Err("hole punching did not get through".into())
}

/// Open our leg of the relay for `ticket` and wait for the other side.
/// Returns the stream and the guest's address (as the service saw it).
pub(crate) fn relay(
    service: SocketAddr,
    relay_port: u16,
    ticket: &str,
    role: &str,
    timeout: Duration,
    cancel: &AtomicBool,
) -> Result<(TcpStream, IpAddr), String> {
    if relay_port == 0 {
        return Err("the match service has no relay".into());
    }
    let address = SocketAddr::new(service.ip(), relay_port);
    let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(4))
        .map_err(|e| format!("relay: {e}"))?;
    stream.set_nodelay(true).map_err(|e| e.to_string())?;
    stream
        .set_write_timeout(Some(Duration::from_secs(4)))
        .map_err(|e| e.to_string())?;
    let request = json!({"type":"relay","protocol":LAN_PROTOCOL,"ticket":ticket,"role":role});
    stream
        .write_all(format!("{request}\n").as_bytes())
        .map_err(|e| e.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_millis(250)))
        .map_err(|e| e.to_string())?;
    let start = Instant::now();
    let mut line = Vec::new();
    loop {
        if start.elapsed() > timeout || cancel.load(Ordering::Relaxed) {
            return Err("the relay did not connect".into());
        }
        let mut byte = [0u8; 1];
        match io::Read::read(&mut stream, &mut byte) {
            Ok(0) => return Err("the relay closed the connection".into()),
            Ok(_) if byte[0] == b'\n' => {
                if !line.is_empty() {
                    break;
                }
            }
            Ok(_) => {
                if line.len() > 512 {
                    return Err("bad relay answer".into());
                }
                line.push(byte[0]);
            }
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) => {}
            Err(e) => return Err(format!("relay: {e}")),
        }
    }
    let v: Value = serde_json::from_slice(&line).map_err(|e| e.to_string())?;
    if v["type"] != "relayed" {
        return Err("bad relay answer".into());
    }
    let guest = v["guest"]
        .as_str()
        .and_then(|s| s.parse().ok())
        .unwrap_or(service.ip());
    Ok((stream, guest))
}

enum Attempt {
    Won(Conn, PathKind),
    Lost(String),
    /// More attempts were started.
    More(usize),
}

/// Race every allowed path to the host; the first that connects wins.
pub(crate) fn dial(route: &Route, timeout: Duration) -> Result<(Conn, PathKind), String> {
    let (tx, rx) = mpsc::channel::<Attempt>();
    let done = Arc::new(AtomicBool::new(false));
    let room = route.room.clone().filter(|r| !r.is_empty());
    let mut outstanding = 0usize;
    let connect_each = timeout.min(Duration::from_secs(3));
    if let (true, Some(address)) = (route.paths.direct, route.address) {
        outstanding += 1;
        let (tx, room) = (tx.clone(), room.clone());
        thread::spawn(move || {
            let _ = tx.send(match direct(address, room.as_deref(), connect_each) {
                Ok(c) => Attempt::Won(c, PathKind::Direct),
                Err(e) => Attempt::Lost(format!("{address}: {e}")),
            });
        });
    }
    if let (Some(service), Some(room)) = (route.service, room.clone()) {
        outstanding += 1;
        let (tx, done, paths, typed) = (tx.clone(), done.clone(), route.paths, route.address);
        thread::spawn(move || {
            let m = match meet(service, &room, timeout.min(Duration::from_secs(4))) {
                Ok(m) => m,
                Err(e) => {
                    let _ = tx.send(Attempt::Lost(e));
                    return;
                }
            };
            let mut targets: Vec<SocketAddr> = Vec::new();
            if paths.direct {
                if m.ext_port != 0 {
                    targets.push(SocketAddr::new(m.host_ip, m.ext_port));
                }
                if m.port != 0 {
                    targets.push(SocketAddr::new(m.host_ip, m.port));
                }
                targets.extend(m.local.iter().copied());
                targets.retain(|t| Some(*t) != typed);
                targets.dedup();
            }
            let started = targets.len() + usize::from(paths.punch) + usize::from(paths.relay);
            let _ = tx.send(Attempt::More(started));
            let directs = Arc::new(std::sync::atomic::AtomicUsize::new(targets.len()));
            for t in targets {
                let (tx, room, directs) = (tx.clone(), room.clone(), directs.clone());
                thread::spawn(move || {
                    let r = direct(t, Some(&room), connect_each);
                    directs.fetch_sub(1, Ordering::Relaxed);
                    let _ = tx.send(match r {
                        Ok(c) => Attempt::Won(c, PathKind::Direct),
                        Err(e) => Attempt::Lost(format!("{t}: {e}")),
                    });
                });
            }
            let punch_over = Arc::new(AtomicBool::new(!paths.punch));
            if paths.punch {
                let (tx, done, over, ticket) = (
                    tx.clone(),
                    done.clone(),
                    punch_over.clone(),
                    m.ticket.clone(),
                );
                thread::spawn(move || {
                    // Direct TCP gets a short head start: when it works it is
                    // the simplest path.
                    let start = Instant::now();
                    while directs.load(Ordering::Relaxed) > 0
                        && start.elapsed() < DIRECT_HEAD_START
                        && !done.load(Ordering::Relaxed)
                    {
                        thread::sleep(Duration::from_millis(10));
                    }
                    let r = punch(service, &ticket, "guest", PUNCH_TIME.min(timeout), &done);
                    over.store(true, Ordering::Relaxed);
                    let _ = tx.send(match r {
                        Ok(s) => Attempt::Won(Conn::Udp(s), PathKind::Punched),
                        Err(e) => Attempt::Lost(e),
                    });
                });
            }
            if paths.relay {
                let start = Instant::now();
                while !punch_over.load(Ordering::Relaxed)
                    && start.elapsed() < RELAY_AFTER
                    && !done.load(Ordering::Relaxed)
                {
                    thread::sleep(Duration::from_millis(25));
                }
                if done.load(Ordering::Relaxed) {
                    let _ = tx.send(Attempt::Lost("not needed".into()));
                    return;
                }
                let left = timeout
                    .saturating_sub(start.elapsed())
                    .max(Duration::from_secs(3));
                let _ = tx.send(
                    match relay(service, m.relay_port, &m.ticket, "guest", left, &done) {
                        Ok((s, _)) => Attempt::Won(Conn::Tcp(s), PathKind::Relayed),
                        Err(e) => Attempt::Lost(e),
                    },
                );
            }
            let _ = tx.send(Attempt::Lost(String::new()));
        });
    }
    drop(tx);
    if outstanding == 0 {
        return Err("no address or room to connect to".into());
    }
    let deadline = Instant::now() + timeout + Duration::from_secs(2);
    let mut errors: Vec<String> = Vec::new();
    while outstanding > 0 {
        let left = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(left) {
            Ok(Attempt::Won(conn, kind)) => {
                done.store(true, Ordering::Relaxed);
                return Ok((conn, kind));
            }
            Ok(Attempt::More(n)) => outstanding += n,
            Ok(Attempt::Lost(e)) => {
                outstanding -= 1;
                if !e.is_empty() && e != "not needed" {
                    errors.push(e);
                }
            }
            Err(_) => break,
        }
    }
    done.store(true, Ordering::Relaxed);
    // The most useful message: the service's answer, else the first error.
    Err(errors
        .iter()
        .find(|e| e.starts_with("No game") || e.starts_with("The match service"))
        .or(errors.first())
        .cloned()
        .unwrap_or_else(|| "could not reach the host".into()))
}

/// Host side: a guest was introduced; punch and open the relay leg on
/// helper threads, handing whatever connects to the host.
pub(crate) fn answer_guest(
    service: SocketAddr,
    ticket: String,
    guest_ip: IpAddr,
    relay_port: u16,
    out: mpsc::Sender<(Conn, IpAddr)>,
    stop: Arc<AtomicBool>,
) {
    {
        let (out, stop, ticket) = (out.clone(), stop.clone(), ticket.clone());
        thread::spawn(move || {
            if let Ok(s) = punch(
                service,
                &ticket,
                "host",
                PUNCH_TIME + Duration::from_secs(2),
                &stop,
            ) {
                let ip = s.peer_addr().ip();
                let _ = out.send((Conn::Udp(s), ip));
            }
        });
    }
    thread::spawn(move || {
        if let Ok((s, guest)) = relay(
            service,
            relay_port,
            &ticket,
            "host",
            crate::matchmaker::TICKET_TTL,
            &stop,
        ) {
            let ip = if guest.is_unspecified() {
                guest_ip
            } else {
                guest
            };
            let _ = out.send((Conn::Tcp(s), ip));
        }
    });
}
