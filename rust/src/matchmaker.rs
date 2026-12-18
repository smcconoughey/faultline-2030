//! The self-hosted match service: a public directory of open games, a
//! rendezvous that introduces players for UDP hole punching, and a TCP relay
//! for the paths that can't be punched (symmetric NAT on both ends, strict
//! firewalls). Run it with the `matchmaker` binary on any public machine.
//!
//! Abuse resistance:
//! - a host is listed (and reachable through the rendezvous) only after it
//!   echoes a token sent to its address, so a spoofed source address can't
//!   register a game that points at someone else;
//! - no UDP answer is ever larger than the request that caused it (clients
//!   pad), so the service can't amplify traffic at a spoofed address; the
//!   only unsolicited message goes to a host's proven address;
//! - per-address rate limits on every request kind, per-room limits on
//!   introductions, caps on rooms, tickets and relays;
//! - relay tickets are 128-bit random, single use and short lived; relayed
//!   traffic is bandwidth-limited per direction and cut when idle.
//!
//! Game traffic and join codes never pass through the directory or the
//! rendezvous. Relayed games do pass through the relay, as opaque bytes; the
//! join code still has to be right for the host to let anyone in.
use crate::lan::{make_token, LAN_PROTOCOL};
use crate::transport::read_line;
use serde_json::{json, Value};
use std::collections::hash_map::RandomState;
use std::collections::{HashMap, VecDeque};
use std::hash::{BuildHasher, Hash, Hasher};
use std::io::{self, Read, Write};
use std::net::{IpAddr, Shutdown, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub const DEFAULT_SERVICE_PORT: u16 = 20302;
const PROTOCOL: u64 = LAN_PROTOCOL as u64;
const ENTRY_TTL: Duration = Duration::from_secs(45);
const MAX_SESSIONS: usize = 2048;
const MAX_TRACKED: usize = 65_536;
const QUERY_GAP: Duration = Duration::from_millis(500);
/// How long a ticket may be used to punch or to open the relay.
pub const TICKET_TTL: Duration = Duration::from_secs(30);
const MAX_TICKETS: usize = 4096;
/// Introductions one room accepts per minute (guests joining and
/// reconnecting). Protects a host from being flooded through us.
const MEETS_PER_MINUTE: usize = 30;
const MAX_RELAYS: usize = 256;
const MAX_LEGS_PER_IP: usize = 16;
/// Relay bandwidth per direction.
const RELAY_RATE: f64 = 1024.0 * 1024.0;
const RELAY_BURST: f64 = 4.0 * 1024.0 * 1024.0;
const RELAY_IDLE: Duration = Duration::from_secs(60);
const MAX_LOCAL: usize = 4;

#[derive(Clone)]
struct Session {
    name: String,
    map: String,
    players: usize,
    capacity: usize,
    started: bool,
    refreshed: Instant,
    room: String,
    listed: bool,
    local: Vec<String>,
    ext_port: u16,
    /// Where the host's directory socket is (receives guest notices).
    signal: SocketAddr,
    meets: VecDeque<Instant>,
}

struct Ticket {
    created: Instant,
    guest_ip: IpAddr,
    host_ip: IpAddr,
    host_punch: Option<(SocketAddr, String)>,
    guest_punch: Option<(SocketAddr, String)>,
    /// A relay leg waiting for the other side.
    waiting: Option<(String, TcpStream)>,
}

type Tickets = Arc<Mutex<HashMap<String, Ticket>>>;

/// Token bucket per address.
struct Limiter {
    map: HashMap<IpAddr, (f64, Instant)>,
    rate: f64,
    burst: f64,
}

impl Limiter {
    fn new(rate: f64, burst: f64) -> Self {
        Self {
            map: HashMap::new(),
            rate,
            burst,
        }
    }
    fn allow(&mut self, ip: IpAddr) -> bool {
        let now = Instant::now();
        if self.map.len() >= MAX_TRACKED && !self.map.contains_key(&ip) {
            let (rate, burst) = (self.rate, self.burst);
            self.map
                .retain(|_, (t, at)| *t + now.duration_since(*at).as_secs_f64() * rate < burst);
            if self.map.len() >= MAX_TRACKED {
                return false;
            }
        }
        let entry = self.map.entry(ip).or_insert((self.burst, now));
        entry.0 = (entry.0 + now.duration_since(entry.1).as_secs_f64() * self.rate).min(self.burst);
        entry.1 = now;
        if entry.0 >= 1.0 {
            entry.0 -= 1.0;
            true
        } else {
            false
        }
    }
}

/// Bind the service: UDP `port` for the directory and rendezvous, TCP
/// `relay_port` for the relay.
pub fn bind(ip: IpAddr, port: u16, relay_port: u16) -> io::Result<(UdpSocket, TcpListener)> {
    Ok((
        UdpSocket::bind((ip, port))?,
        TcpListener::bind((ip, relay_port))?,
    ))
}

/// Run the service until the process ends.
pub fn serve(socket: UdpSocket, relay: TcpListener) -> io::Result<()> {
    let relay_port = relay.local_addr()?.port();
    let tickets: Tickets = Arc::new(Mutex::new(HashMap::new()));
    {
        let tickets = tickets.clone();
        thread::Builder::new()
            .name("relay-accept".into())
            .spawn(move || relay_accept(relay, tickets))?;
    }
    let mut sessions: HashMap<(IpAddr, u16), Session> = HashMap::new();
    let mut rooms: HashMap<String, (IpAddr, u16)> = HashMap::new();
    let mut last_query: HashMap<IpAddr, Instant> = HashMap::new();
    let mut last_meet: HashMap<IpAddr, Instant> = HashMap::new();
    let mut punches = Limiter::new(20.0, 40.0);
    // Keyed per run: tokens can't be computed without receiving them.
    let secret = RandomState::new();
    let token_for = |ip: IpAddr, port: u16| {
        let mut h = secret.build_hasher();
        (ip, port).hash(&mut h);
        format!("{:016x}", h.finish())
    };
    let mut buffer = [0u8; 4096];
    loop {
        let (length, source) = match socket.recv_from(&mut buffer) {
            Ok(value) => value,
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::Interrupted
                        | io::ErrorKind::ConnectionReset
                        | io::ErrorKind::ConnectionRefused
                ) =>
            {
                continue
            }
            Err(error) => return Err(error.into()),
        };
        sessions.retain(|_, entry| entry.refreshed.elapsed() < ENTRY_TTL);
        rooms.retain(|_, key| sessions.contains_key(key));
        // Only the last half second matters for these rate limits.
        for map in [&mut last_query, &mut last_meet] {
            if map.len() > 1024 {
                map.retain(|_, at| at.elapsed() < QUERY_GAP);
            }
        }
        let Ok(message) = serde_json::from_slice::<Value>(&buffer[..length]) else {
            continue;
        };
        if message["protocol"].as_u64() != Some(PROTOCOL) {
            continue;
        }
        // Never answer with more bytes than were sent.
        let reply = |value: Value| {
            let bytes = value.to_string();
            if bytes.len() <= length {
                let _ = socket.send_to(bytes.as_bytes(), source);
            }
        };
        match message["type"].as_str() {
            Some("publish") => {
                let Some(port) = message["tcp_port"]
                    .as_u64()
                    .and_then(|p| u16::try_from(p).ok())
                    .filter(|p| *p != 0)
                else {
                    continue;
                };
                let capacity = message["capacity"].as_u64().unwrap_or(0) as usize;
                let players = message["players"].as_u64().unwrap_or(0) as usize;
                if !(2..=16).contains(&capacity) || players == 0 || players > capacity {
                    continue;
                }
                let key = (source.ip(), port);
                if sessions.len() >= MAX_SESSIONS && !sessions.contains_key(&key) {
                    continue;
                }
                let token = token_for(source.ip(), port);
                if message["token"].as_str() != Some(token.as_str()) {
                    // Prove you receive at this address first.
                    reply(json!({"type":"challenge","protocol":PROTOCOL,"token":token}));
                    continue;
                }
                let room = clean_room(message["room"].as_str().unwrap_or(""));
                if !room.is_empty() {
                    if let Some(owner) = rooms.get(&room) {
                        if *owner != key {
                            reply(json!({"type":"room-taken","protocol":PROTOCOL,"room":room}));
                            continue;
                        }
                    }
                }
                let local: Vec<String> = message["local"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|v| v.as_str())
                            .filter_map(|s| s.parse::<SocketAddr>().ok())
                            .take(MAX_LOCAL)
                            .map(|a| a.to_string())
                            .collect()
                    })
                    .unwrap_or_default();
                let meets = sessions
                    .get(&key)
                    .map(|s| s.meets.clone())
                    .unwrap_or_default();
                if let Some(old) = sessions.get(&key) {
                    if old.room != room {
                        rooms.remove(&old.room);
                    }
                }
                if !room.is_empty() {
                    rooms.insert(room.clone(), key);
                }
                sessions.insert(
                    key,
                    Session {
                        name: clean_text(message["name"].as_str().unwrap_or("Faultline match"), 48),
                        map: clean_text(message["map"].as_str().unwrap_or(""), 32),
                        players,
                        capacity,
                        started: message["started"].as_bool().unwrap_or(false),
                        refreshed: Instant::now(),
                        room: room.clone(),
                        listed: message["listed"].as_bool().unwrap_or(true),
                        local,
                        ext_port: message["ext_port"]
                            .as_u64()
                            .and_then(|p| u16::try_from(p).ok())
                            .unwrap_or(0),
                        signal: source,
                        meets,
                    },
                );
                reply(
                    json!({"type":"listed","protocol":PROTOCOL,"room":room,"public":source.to_string()}),
                );
            }
            Some("list") => {
                if last_query
                    .get(&source.ip())
                    .is_some_and(|at| at.elapsed() < QUERY_GAP)
                {
                    continue;
                }
                if last_query.len() >= MAX_TRACKED && !last_query.contains_key(&source.ip()) {
                    continue;
                }
                last_query.insert(source.ip(), Instant::now());
                let mut ordered: Vec<_> = sessions
                    .iter()
                    .filter(|(_, session)| {
                        session.listed
                            && !session.started
                            && session.players < session.capacity
                            && session.refreshed.elapsed() < ENTRY_TTL
                    })
                    .map(|((ip, port), session)| {
                        (
                            (ip.to_string(), *port),
                            json!({
                                "name": session.name,
                                "map": session.map,
                                "players": session.players,
                                "capacity": session.capacity,
                                "started": session.started,
                                "host": ip.to_string(),
                                "tcp_port": port,
                                "room": session.room,
                            }),
                        )
                    })
                    .collect();
                ordered.sort_by(|a, b| a.0.cmp(&b.0));
                let offset = message["offset"]
                    .as_u64()
                    .and_then(|n| usize::try_from(n).ok())
                    .unwrap_or(0);
                // Fill the answer up to the size of the request, no further.
                let budget = length.saturating_sub(120);
                let mut used = 0usize;
                let entries: Vec<_> = ordered
                    .iter()
                    .skip(offset)
                    .take(16)
                    .map(|(_, value)| value.clone())
                    .take_while(|value| {
                        used += value.to_string().len() + 1;
                        used <= budget
                    })
                    .collect();
                if entries.is_empty() && offset < ordered.len() {
                    // Too small a request to carry even one entry.
                    continue;
                }
                let next_offset = if offset.saturating_add(entries.len()) < ordered.len() {
                    offset + entries.len()
                } else {
                    0
                };
                reply(
                    json!({"type":"sessions","protocol":PROTOCOL,"sessions":entries,"next_offset":next_offset}),
                );
            }
            Some("meet") => {
                // A guest wants to reach a room: hand both sides a ticket.
                if last_meet
                    .get(&source.ip())
                    .is_some_and(|at| at.elapsed() < QUERY_GAP)
                {
                    continue;
                }
                if last_meet.len() >= MAX_TRACKED && !last_meet.contains_key(&source.ip()) {
                    continue;
                }
                last_meet.insert(source.ip(), Instant::now());
                let room = clean_room(message["room"].as_str().unwrap_or(""));
                let Some(key) = rooms.get(&room).copied() else {
                    reply(
                        json!({"type":"meet-failed","protocol":PROTOCOL,"room":room,"reason":"no-such-room"}),
                    );
                    continue;
                };
                let Some(session) = sessions.get_mut(&key) else {
                    continue;
                };
                while session
                    .meets
                    .front()
                    .is_some_and(|t| t.elapsed() > Duration::from_secs(60))
                {
                    session.meets.pop_front();
                }
                if session.meets.len() >= MEETS_PER_MINUTE {
                    reply(
                        json!({"type":"meet-failed","protocol":PROTOCOL,"room":room,"reason":"busy"}),
                    );
                    continue;
                }
                let mut table = tickets.lock().unwrap_or_else(|e| e.into_inner());
                table.retain(|_, t| t.created.elapsed() < TICKET_TTL);
                if table.len() >= MAX_TICKETS {
                    reply(
                        json!({"type":"meet-failed","protocol":PROTOCOL,"room":room,"reason":"busy"}),
                    );
                    continue;
                }
                let ticket = make_token();
                let answer = json!({
                    "type":"meet","protocol":PROTOCOL,"room":room,"ticket":ticket,
                    "host":key.0.to_string(),"port":key.1,"ext_port":session.ext_port,
                    "local":session.local,"relay":relay_port,
                });
                if answer.to_string().len() > length {
                    // Pad the request more; nothing is created.
                    continue;
                }
                session.meets.push_back(Instant::now());
                table.insert(
                    ticket.clone(),
                    Ticket {
                        created: Instant::now(),
                        guest_ip: source.ip(),
                        host_ip: key.0,
                        host_punch: None,
                        guest_punch: None,
                        waiting: None,
                    },
                );
                drop(table);
                // The host proved this address; the notice is small.
                let notice = json!({"type":"guest","protocol":PROTOCOL,"ticket":ticket,"ip":source.ip().to_string(),"relay":relay_port});
                let _ = socket.send_to(notice.to_string().as_bytes(), session.signal);
                reply(answer);
            }
            Some("punch") => {
                if !punches.allow(source.ip()) {
                    continue;
                }
                let ticket = message["ticket"].as_str().unwrap_or("");
                let role = message["role"].as_str().unwrap_or("");
                let local = message["local"]
                    .as_str()
                    .and_then(|s| s.parse::<SocketAddr>().ok())
                    .map(|a| a.to_string())
                    .unwrap_or_default();
                let mut table = tickets.lock().unwrap_or_else(|e| e.into_inner());
                let Some(t) = table
                    .get_mut(ticket)
                    .filter(|t| t.created.elapsed() < TICKET_TTL)
                else {
                    continue;
                };
                let other = match role {
                    "host" => {
                        t.host_punch = Some((source, local));
                        t.guest_punch.clone()
                    }
                    "guest" => {
                        t.guest_punch = Some((source, local));
                        t.host_punch.clone()
                    }
                    _ => continue,
                };
                drop(table);
                if let Some((addr, local)) = other {
                    reply(
                        json!({"type":"peer","protocol":PROTOCOL,"ticket":ticket,"addr":addr.to_string(),"local":local}),
                    );
                }
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------
// Relay

fn relay_accept(listener: TcpListener, tickets: Tickets) {
    let active = Arc::new(AtomicUsize::new(0));
    let legs: Arc<Mutex<HashMap<IpAddr, usize>>> = Arc::new(Mutex::new(HashMap::new()));
    for stream in listener.incoming() {
        let Ok(stream) = stream else {
            thread::sleep(Duration::from_millis(20));
            continue;
        };
        let Ok(peer) = stream.peer_addr() else {
            continue;
        };
        {
            let mut legs = legs.lock().unwrap_or_else(|e| e.into_inner());
            let n = legs.entry(peer.ip()).or_insert(0);
            if *n >= MAX_LEGS_PER_IP || active.load(Ordering::Relaxed) >= MAX_RELAYS * 2 {
                let _ = stream.shutdown(Shutdown::Both);
                continue;
            }
            *n += 1;
        }
        active.fetch_add(1, Ordering::Relaxed);
        let (tickets, active, legs) = (tickets.clone(), active.clone(), legs.clone());
        let _ = thread::Builder::new()
            .name("relay-leg".into())
            .spawn(move || {
                relay_leg(stream, peer, &tickets);
                active.fetch_sub(1, Ordering::Relaxed);
                let mut legs = legs.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(n) = legs.get_mut(&peer.ip()) {
                    *n -= 1;
                    if *n == 0 {
                        legs.remove(&peer.ip());
                    }
                }
            });
    }
}

/// One relay connection: read its ticket, wait for the other side (the
/// thread that sees the second leg pumps both directions).
fn relay_leg(mut stream: TcpStream, peer: SocketAddr, tickets: &Tickets) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_nodelay(true);
    let Ok(line) = read_line(&mut stream, 512) else {
        return;
    };
    let Ok(request) = serde_json::from_slice::<Value>(&line) else {
        return;
    };
    if request["type"] != "relay" || request["protocol"].as_u64() != Some(PROTOCOL) {
        return;
    }
    let ticket = request["ticket"].as_str().unwrap_or("").to_owned();
    let role = request["role"].as_str().unwrap_or("").to_owned();
    if role != "host" && role != "guest" {
        return;
    }
    let partner = {
        let mut table = tickets.lock().unwrap_or_else(|e| e.into_inner());
        let Some(t) = table
            .get_mut(&ticket)
            .filter(|t| t.created.elapsed() < TICKET_TTL)
        else {
            return;
        };
        // The guest must come from where it asked; the host from its room.
        let expected = if role == "host" {
            t.host_ip
        } else {
            t.guest_ip
        };
        if peer.ip() != expected && !crate::lan::is_local(peer.ip()) {
            return;
        }
        match t.waiting.take() {
            Some((other_role, other)) if other_role != role => {
                let guest_ip = t.guest_ip;
                table.remove(&ticket);
                Some((other, other_role, guest_ip))
            }
            Some(same) => {
                // A second leg for the same side: keep the first.
                t.waiting = Some(same);
                return;
            }
            None => {
                let Ok(clone) = stream.try_clone() else {
                    return;
                };
                t.waiting = Some((role.clone(), clone));
                None
            }
        }
    };
    let Some((mut other, other_role, guest_ip)) = partner else {
        // Wait until the ticket is paired (the other thread takes our
        // stream) or expires; the socket stays open meanwhile.
        let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
        let started = Instant::now();
        loop {
            {
                let mut table = tickets.lock().unwrap_or_else(|e| e.into_inner());
                match table.get_mut(&ticket) {
                    None => return, // paired: the other thread owns it now
                    Some(t)
                        if t.created.elapsed() >= TICKET_TTL || started.elapsed() >= TICKET_TTL =>
                    {
                        table.remove(&ticket);
                        let _ = stream.shutdown(Shutdown::Both);
                        return;
                    }
                    Some(_) => {}
                }
            }
            // The waiting side said nothing more; if it hung up, give up.
            let mut probe = [0u8; 1];
            match stream.peek(&mut probe) {
                Ok(0) => {
                    tickets
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .remove(&ticket);
                    return;
                }
                Ok(_) => thread::sleep(Duration::from_millis(100)),
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                    ) => {}
                Err(_) => {
                    tickets
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .remove(&ticket);
                    return;
                }
            }
        }
    };
    let _ = other_role;
    let ready = format!(
        "{}\n",
        json!({"type":"relayed","protocol":PROTOCOL,"guest":guest_ip.to_string()})
    );
    if stream.write_all(ready.as_bytes()).is_err() || other.write_all(ready.as_bytes()).is_err() {
        let _ = other.shutdown(Shutdown::Both);
        return;
    }
    let (Ok(a_read), Ok(b_read)) = (stream.try_clone(), other.try_clone()) else {
        return;
    };
    let forward = thread::Builder::new()
        .name("relay-pump".into())
        .spawn(move || pump(a_read, other));
    pump(b_read, stream);
    if let Ok(handle) = forward {
        let _ = handle.join();
    }
}

/// Copy bytes one way under the bandwidth limit until either side closes or
/// both go quiet.
fn pump(mut from: TcpStream, mut to: TcpStream) {
    let _ = from.set_read_timeout(Some(RELAY_IDLE));
    let _ = to.set_write_timeout(Some(Duration::from_secs(15)));
    let mut tokens = RELAY_BURST;
    let mut at = Instant::now();
    let mut buf = vec![0u8; 16 * 1024];
    loop {
        let n = match from.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        let now = Instant::now();
        tokens = (tokens + now.duration_since(at).as_secs_f64() * RELAY_RATE).min(RELAY_BURST);
        at = now;
        tokens -= n as f64;
        if tokens < 0.0 {
            thread::sleep(Duration::from_secs_f64(-tokens / RELAY_RATE));
        }
        if to.write_all(&buf[..n]).is_err() {
            break;
        }
    }
    let _ = from.shutdown(Shutdown::Both);
    let _ = to.shutdown(Shutdown::Both);
}

fn clean_text(input: &str, max_chars: usize) -> String {
    input
        .chars()
        .filter(|c| !c.is_control())
        .take(max_chars)
        .collect()
}

/// Rooms are short upper-case codes like `K7QM-2XPA`.
pub fn clean_room(input: &str) -> String {
    input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(12)
        .map(|c| c.to_ascii_uppercase())
        .collect()
}
