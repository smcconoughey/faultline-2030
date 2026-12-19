//! Internet games with no server of our own.
//!
//! Two players behind home routers can't reach each other until both have
//! sent a packet towards the other: each router only lets in replies. To do
//! that, each side must learn the address its router shows the internet
//! (asked of public **STUN** servers) and tell the other one. The telling
//! goes through free public message boards (an **ntfy** server over HTTP and
//! two **MQTT** brokers, all tried at once so one being down doesn't
//! matter). Then both sides send UDP probes at each other, which opens both
//! routers, and the game runs over a reliable [`UdpStream`] on that path.
//!
//! Everyone reading the boards sees only a topic derived from the room and
//! join code, and messages signed with the join code: nobody without the
//! invite can find the game or send a guest elsewhere.
//!
//! IPv6 rides along: when both players have it there is no NAT at all, only
//! firewalls, and the same probes open those.
use crate::transport::{self, UdpStream, KIND_PROBE, KIND_PROBE_ACK};
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Public STUN servers (`FL_STUN=host:port,...` overrides).
const STUN_SERVERS: &[&str] = &["stun.l.google.com:19302", "stun.cloudflare.com:3478", "stun1.l.google.com:19302"];
/// Public message boards (`FL_SIGNAL=ntfy:host:port,mqtt:host:port,...`
/// overrides; `FL_SIGNAL=off` turns no-server internet play off).
const BOARDS: &[&str] = &["ntfy:ntfy.sh:80", "mqtt:broker.hivemq.com:1883", "mqtt:test.mosquitto.org:1883"];
const TOPIC_PREFIX: &str = "faultline2030-";
/// How long a guest keeps trying before giving up on this path.
pub(crate) const PUNCH_TIME: Duration = Duration::from_secs(14);

// ---------------------------------------------------------------------------
// SHA-256 / HMAC (signing board messages with the join code)

fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
        0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
        0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = data.to_vec();
    let bits = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for (a, b) in h.iter_mut().zip(v) {
            *a = a.wrapping_add(b);
        }
    }
    let mut out = [0u8; 32];
    for (i, x) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&x.to_be_bytes());
    }
    out
}

fn hmac(key: &[u8], data: &[u8]) -> [u8; 32] {
    let mut k = [0u8; 64];
    if key.len() > 64 {
        k[..32].copy_from_slice(&sha256(key));
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let mut inner: Vec<u8> = k.iter().map(|b| b ^ 0x36).collect();
    inner.extend_from_slice(data);
    let mut outer: Vec<u8> = k.iter().map(|b| b ^ 0x5c).collect();
    outer.extend_from_slice(&sha256(&inner));
    sha256(&outer)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Where one game meets its guests on the boards: a topic only invite
/// holders can work out, and the key that signs every message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rendezvous {
    pub topic: String,
    key: String,
}

impl Rendezvous {
    pub fn new(room: &str, code: &str) -> Self {
        let room = crate::matchmaker::clean_room(room);
        let code = code.trim().to_ascii_uppercase();
        let digest = sha256(format!("faultline-topic\n{room}\n{code}").as_bytes());
        Self {
            topic: format!("{TOPIC_PREFIX}{}", hex(&digest[..12])),
            key: format!("{room}\n{code}"),
        }
    }

    fn seal(&self, mut msg: Value) -> String {
        msg["ts"] = json!(unix_now());
        let body = msg.to_string();
        let mac = hex(&hmac(self.key.as_bytes(), body.as_bytes())[..16]);
        json!({"b": body, "m": mac}).to_string()
    }

    /// The message inside a sealed one, if the join code signed it and it
    /// is recent.
    fn open(&self, sealed: &str) -> Option<Value> {
        let outer: Value = serde_json::from_str(sealed).ok()?;
        let body = outer["b"].as_str()?;
        let mac = hex(&hmac(self.key.as_bytes(), body.as_bytes())[..16]);
        if outer["m"].as_str() != Some(mac.as_str()) {
            return None;
        }
        let v: Value = serde_json::from_str(body).ok()?;
        let age = unix_now().abs_diff(v["ts"].as_u64()?);
        (age <= 120).then_some(v)
    }
}

fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Is no-server internet play turned on (`FL_SIGNAL=off` turns it off)?
pub fn enabled() -> bool {
    std::env::var("FL_SIGNAL").map_or(true, |v| v.trim() != "off")
}

// ---------------------------------------------------------------------------
// STUN (RFC 5389 binding request)

fn stun_servers() -> Vec<String> {
    match std::env::var("FL_STUN") {
        Ok(v) => v.split(',').map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()).collect(),
        Err(_) => STUN_SERVERS.iter().map(|s| (*s).to_owned()).collect(),
    }
}

fn resolve_all(name: &str, v6: bool) -> Vec<SocketAddr> {
    name.to_socket_addrs().map(|a| a.filter(|a| a.is_ipv6() == v6).collect()).unwrap_or_default()
}

fn stun_request(txid: &[u8; 12]) -> [u8; 20] {
    let mut p = [0u8; 20];
    p[1] = 0x01; // binding request
    p[4..8].copy_from_slice(&0x2112_A442u32.to_be_bytes());
    p[8..].copy_from_slice(txid);
    p
}

/// The mapped address in a STUN binding success for `txid`.
pub(crate) fn parse_stun(p: &[u8], txid: &[u8; 12]) -> Option<SocketAddr> {
    if p.len() < 20 || p[0] != 0x01 || p[1] != 0x01 || p[4..8] != 0x2112_A442u32.to_be_bytes() || &p[8..20] != txid {
        return None;
    }
    let mut i = 20;
    let mut plain = None;
    while i + 4 <= p.len() {
        let kind = u16::from_be_bytes([p[i], p[i + 1]]);
        let len = usize::from(u16::from_be_bytes([p[i + 2], p[i + 3]]));
        let v = p.get(i + 4..i + 4 + len)?;
        let xor = kind == 0x0020;
        if (xor || kind == 0x0001) && v.len() >= 8 {
            let mut port = u16::from_be_bytes([v[2], v[3]]);
            if xor {
                port ^= 0x2112;
            }
            let ip = match v[1] {
                1 => {
                    let mut o = [v[4], v[5], v[6], v[7]];
                    if xor {
                        for (b, m) in o.iter_mut().zip(0x2112_A442u32.to_be_bytes()) {
                            *b ^= m;
                        }
                    }
                    IpAddr::V4(Ipv4Addr::from(o))
                }
                2 if v.len() >= 20 => {
                    let mut o: [u8; 16] = v[4..20].try_into().ok()?;
                    if xor {
                        let mut mask = [0u8; 16];
                        mask[..4].copy_from_slice(&0x2112_A442u32.to_be_bytes());
                        mask[4..].copy_from_slice(txid);
                        for (b, m) in o.iter_mut().zip(mask) {
                            *b ^= m;
                        }
                    }
                    IpAddr::V6(Ipv6Addr::from(o))
                }
                _ => return None,
            };
            let addr = SocketAddr::new(ip, port);
            if xor {
                return Some(addr);
            }
            plain = Some(addr);
        }
        i += 4 + ((len + 3) & !3);
    }
    plain
}

/// The address `socket` shows the internet, asked of the STUN servers (the
/// first answer wins). `None` if none answered in time.
pub(crate) fn reflexive(socket: &UdpSocket, timeout: Duration) -> Option<SocketAddr> {
    let v6 = socket.local_addr().ok()?.is_ipv6();
    let servers: Vec<SocketAddr> = stun_servers().iter().flat_map(|s| resolve_all(s, v6).into_iter().take(1)).collect();
    if servers.is_empty() {
        return None;
    }
    let txid: [u8; 12] = {
        let a = crate::lan::random_u64().to_le_bytes();
        let b = crate::lan::random_u64().to_le_bytes();
        let mut t = [0u8; 12];
        t[..8].copy_from_slice(&a);
        t[8..].copy_from_slice(&b[..4]);
        t
    };
    let request = stun_request(&txid);
    let old = socket.read_timeout().ok().flatten();
    socket.set_read_timeout(Some(Duration::from_millis(50))).ok()?;
    let start = Instant::now();
    let mut sent: Option<Instant> = None;
    let mut buf = [0u8; 512];
    let mut found = None;
    while start.elapsed() < timeout {
        if sent.is_none_or(|t| t.elapsed() >= Duration::from_millis(400)) {
            for s in &servers {
                let _ = socket.send_to(&request, s);
            }
            sent = Some(Instant::now());
        }
        if let Ok((n, _)) = socket.recv_from(&mut buf) {
            if let Some(a) = parse_stun(&buf[..n], &txid) {
                found = Some(a);
                break;
            }
        }
    }
    let _ = socket.set_read_timeout(old);
    found
}

/// This machine's global IPv6 address, if it has one (no packet is sent).
pub fn global_ipv6() -> Option<Ipv6Addr> {
    let s = UdpSocket::bind(("::", 0)).ok()?;
    s.connect(("2001:4860:4860::8888", 53)).ok()?;
    match s.local_addr().ok()?.ip() {
        IpAddr::V6(v6) if is_global_v6(v6) => Some(v6),
        _ => None,
    }
}

fn is_global_v6(ip: Ipv6Addr) -> bool {
    let s = ip.segments();
    // 2000::/3 is all of today's global unicast.
    (s[0] & 0xe000) == 0x2000
}

// ---------------------------------------------------------------------------
// Message boards

#[derive(Clone, Debug)]
enum Board {
    Ntfy(String),
    Mqtt(String),
}

fn boards() -> Vec<Board> {
    let list: Vec<String> = match std::env::var("FL_SIGNAL") {
        Ok(v) if v.trim() != "off" => v.split(',').map(|s| s.trim().to_owned()).collect(),
        Ok(_) => Vec::new(),
        Err(_) => BOARDS.iter().map(|s| (*s).to_owned()).collect(),
    };
    list.iter()
        .filter_map(|s| {
            let (kind, addr) = s.split_once(':')?;
            match kind {
                "ntfy" => Some(Board::Ntfy(addr.to_owned())),
                "mqtt" => Some(Board::Mqtt(addr.to_owned())),
                _ => None,
            }
        })
        .collect()
}

fn connect(addr: &str, timeout: Duration) -> io::Result<TcpStream> {
    let mut last = io::Error::new(io::ErrorKind::NotFound, "no address");
    for a in addr.to_socket_addrs()? {
        match TcpStream::connect_timeout(&a, timeout) {
            Ok(s) => {
                s.set_nodelay(true)?;
                return Ok(s);
            }
            Err(e) => last = e,
        }
    }
    Err(last)
}

fn host_only(addr: &str) -> &str {
    addr.rsplit_once(':').map_or(addr, |(h, _)| h)
}

fn ntfy_publish(addr: &str, topic: &str, body: &str) -> io::Result<()> {
    let mut s = connect(addr, Duration::from_secs(4))?;
    s.set_read_timeout(Some(Duration::from_secs(4)))?;
    s.set_write_timeout(Some(Duration::from_secs(4)))?;
    write!(
        s,
        "POST /{topic} HTTP/1.1\r\nHost: {}\r\nUser-Agent: faultline2030\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        host_only(addr),
        body.len()
    )?;
    let mut status = String::new();
    BufReader::new(s).read_line(&mut status)?;
    if status.split_whitespace().nth(1).is_some_and(|c| c.starts_with('2')) {
        Ok(())
    } else {
        Err(io::Error::other(format!("ntfy: {}", status.trim())))
    }
}

/// Follow a topic until `stop`; every message body goes to `out`.
fn ntfy_follow(addr: &str, topic: &str, since: u64, out: &Sender<String>, stop: &AtomicBool) -> io::Result<()> {
    let s = connect(addr, Duration::from_secs(5))?;
    s.set_read_timeout(Some(Duration::from_millis(500)))?;
    let mut w = s.try_clone()?;
    write!(w, "GET /{topic}/json?since={since} HTTP/1.1\r\nHost: {}\r\nUser-Agent: faultline2030\r\nConnection: close\r\n\r\n", host_only(addr))?;
    let mut r = BufReader::new(s);
    let mut line = String::new();
    let mut chunked = false;
    // Headers.
    loop {
        line.clear();
        if stop.load(Ordering::Relaxed) {
            return Ok(());
        }
        match r.read_line(&mut line) {
            Ok(0) => return Err(io::Error::other("ntfy closed")),
            Ok(_) => {}
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => continue,
            Err(e) => return Err(e),
        }
        let l = line.trim();
        if l.is_empty() {
            break;
        }
        if l.to_ascii_lowercase().starts_with("http/") && !l.split_whitespace().nth(1).is_some_and(|c| c.starts_with('2')) {
            return Err(io::Error::other(format!("ntfy: {l}")));
        }
        if l.to_ascii_lowercase().replace(' ', "") == "transfer-encoding:chunked" {
            chunked = true;
        }
    }
    // Body: one JSON object per line (inside chunks, when chunked; chunk
    // size lines are simply not JSON).
    let _ = chunked;
    let mut idle = Instant::now();
    loop {
        if stop.load(Ordering::Relaxed) {
            return Ok(());
        }
        line.clear();
        match r.read_line(&mut line) {
            Ok(0) => return Err(io::Error::other("ntfy closed")),
            Ok(_) => {
                idle = Instant::now();
                if let Ok(v) = serde_json::from_str::<Value>(line.trim()) {
                    if v["event"] == "message" {
                        if let Some(m) = v["message"].as_str() {
                            let _ = out.send(m.to_owned());
                        }
                    }
                }
            }
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {
                // ntfy sends a keepalive every 45 s.
                if idle.elapsed() > Duration::from_secs(70) {
                    return Err(io::Error::other("ntfy went quiet"));
                }
            }
            Err(e) => return Err(e),
        }
    }
}

fn mqtt_str(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&(s.len() as u16).to_be_bytes());
    out.extend_from_slice(s.as_bytes());
}

fn mqtt_packet(kind: u8, body: &[u8]) -> Vec<u8> {
    let mut p = vec![kind];
    let mut len = body.len();
    loop {
        let mut b = (len % 128) as u8;
        len /= 128;
        if len > 0 {
            b |= 0x80;
        }
        p.push(b);
        if len == 0 {
            break;
        }
    }
    p.extend_from_slice(body);
    p
}

fn mqtt_read(s: &mut TcpStream) -> io::Result<(u8, Vec<u8>)> {
    let mut head = [0u8; 1];
    s.read_exact(&mut head)?;
    let mut len = 0usize;
    let mut mult = 1usize;
    for _ in 0..4 {
        let mut b = [0u8; 1];
        s.read_exact(&mut b)?;
        len += usize::from(b[0] & 0x7f) * mult;
        mult *= 128;
        if b[0] & 0x80 == 0 {
            break;
        }
    }
    if len > 64 * 1024 {
        return Err(io::Error::other("mqtt packet too big"));
    }
    let mut body = vec![0u8; len];
    s.read_exact(&mut body)?;
    Ok((head[0], body))
}

fn mqtt_connect(addr: &str) -> io::Result<TcpStream> {
    let mut s = connect(addr, Duration::from_secs(5))?;
    s.set_read_timeout(Some(Duration::from_secs(5)))?;
    s.set_write_timeout(Some(Duration::from_secs(5)))?;
    let mut body = Vec::new();
    mqtt_str(&mut body, "MQTT");
    body.push(4); // 3.1.1
    body.push(0x02); // clean session
    body.extend_from_slice(&60u16.to_be_bytes());
    mqtt_str(&mut body, &format!("fl{:016x}", crate::lan::random_u64()));
    s.write_all(&mqtt_packet(0x10, &body))?;
    let (kind, ack) = mqtt_read(&mut s)?;
    if kind >> 4 != 2 || ack.get(1) != Some(&0) {
        return Err(io::Error::other("mqtt refused"));
    }
    Ok(s)
}

fn mqtt_publish(addr: &str, topic: &str, body: &str) -> io::Result<()> {
    let mut s = mqtt_connect(addr)?;
    let mut p = Vec::new();
    mqtt_str(&mut p, &format!("faultline2030/{topic}"));
    p.extend_from_slice(body.as_bytes());
    s.write_all(&mqtt_packet(0x30, &p))?;
    s.write_all(&[0xe0, 0])?; // DISCONNECT
    Ok(())
}

fn mqtt_follow(addr: &str, topic: &str, out: &Sender<String>, stop: &AtomicBool) -> io::Result<()> {
    let mut s = mqtt_connect(addr)?;
    let mut body = vec![0, 1];
    mqtt_str(&mut body, &format!("faultline2030/{topic}"));
    body.push(0); // QoS 0
    s.write_all(&mqtt_packet(0x82, &body))?;
    s.set_read_timeout(Some(Duration::from_millis(500)))?;
    let mut last_ping = Instant::now();
    let mut heard = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        if last_ping.elapsed() > Duration::from_secs(25) {
            s.write_all(&[0xc0, 0])?;
            last_ping = Instant::now();
        }
        if heard.elapsed() > Duration::from_secs(70) {
            return Err(io::Error::other("mqtt went quiet"));
        }
        // Peek so a timeout never splits a packet.
        let mut b = [0u8; 1];
        match s.peek(&mut b) {
            Ok(0) => return Err(io::Error::other("mqtt closed")),
            Ok(_) => {}
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => continue,
            Err(e) => return Err(e),
        }
        s.set_read_timeout(Some(Duration::from_secs(5)))?;
        let (kind, p) = mqtt_read(&mut s)?;
        s.set_read_timeout(Some(Duration::from_millis(500)))?;
        heard = Instant::now();
        if kind >> 4 == 3 && p.len() >= 2 {
            let tl = usize::from(u16::from_be_bytes([p[0], p[1]]));
            let mut at = 2 + tl;
            if (kind >> 1) & 3 > 0 {
                at += 2;
            }
            if let Some(msg) = p.get(at..).and_then(|m| std::str::from_utf8(m).ok()) {
                let _ = out.send(msg.to_owned());
            }
        }
    }
    Ok(())
}

/// Send a message to a topic on every board (in the background).
fn publish(rv: &Rendezvous, msg: Value) {
    let sealed = rv.seal(msg);
    for b in boards() {
        let (topic, sealed) = (rv.topic.clone(), sealed.clone());
        thread::spawn(move || {
            let _ = match &b {
                Board::Ntfy(a) => ntfy_publish(a, &topic, &sealed),
                Board::Mqtt(a) => mqtt_publish(a, &topic, &sealed),
            };
        });
    }
}

/// Follow a topic on every board until `stop`. Each signed message
/// arrives once, however many boards carried it.
pub(crate) fn follow(rv: &Rendezvous, stop: Arc<AtomicBool>) -> Receiver<Value> {
    let (raw_tx, raw_rx) = mpsc::channel::<String>();
    let since = unix_now().saturating_sub(5);
    for b in boards() {
        let (raw_tx, stop, topic) = (raw_tx.clone(), stop.clone(), rv.topic.clone());
        thread::spawn(move || {
            let mut wait = Duration::from_millis(500);
            while !stop.load(Ordering::Relaxed) {
                let started = Instant::now();
                let _ = match &b {
                    Board::Ntfy(a) => ntfy_follow(a, &topic, since.max(unix_now().saturating_sub(60)), &raw_tx, &stop),
                    Board::Mqtt(a) => mqtt_follow(a, &topic, &raw_tx, &stop),
                };
                if started.elapsed() > Duration::from_secs(30) {
                    wait = Duration::from_millis(500);
                }
                let until = Instant::now() + wait;
                while Instant::now() < until && !stop.load(Ordering::Relaxed) {
                    thread::sleep(Duration::from_millis(50));
                }
                wait = (wait * 2).min(Duration::from_secs(15));
            }
        });
    }
    drop(raw_tx);
    let (tx, rx) = mpsc::channel();
    let rv = rv.clone();
    thread::spawn(move || {
        let mut seen: VecDeque<String> = VecDeque::new();
        while let Ok(raw) = raw_rx.recv() {
            let Some(v) = rv.open(&raw) else { continue };
            let id = v["id"].as_str().unwrap_or("").to_owned();
            if id.is_empty() || seen.contains(&id) {
                continue;
            }
            seen.push_back(id);
            if seen.len() > 256 {
                seen.pop_front();
            }
            if tx.send(v).is_err() {
                return;
            }
        }
    });
    rx
}

// ---------------------------------------------------------------------------
// Punching

/// A UDP socket per address family, with what the internet sees of it.
struct Sockets {
    v4: Option<UdpSocket>,
    v6: Option<UdpSocket>,
    candidates: Vec<SocketAddr>,
}

fn open_sockets() -> Sockets {
    let v4 = UdpSocket::bind(("0.0.0.0", 0)).ok();
    let v6 = global_ipv6().and_then(|ip| UdpSocket::bind((ip, 0)).ok());
    let mut candidates = Vec::new();
    // The two STUN asks run side by side.
    let (tx, rx) = mpsc::channel();
    for s in [&v4, &v6].into_iter().flatten() {
        if let Ok(c) = s.try_clone() {
            let tx = tx.clone();
            thread::spawn(move || {
                let _ = tx.send(reflexive(&c, Duration::from_millis(1500)));
            });
        }
    }
    drop(tx);
    while let Ok(r) = rx.recv() {
        candidates.extend(r);
    }
    if let Some(s) = &v4 {
        if let (Some(ip), Ok(local)) = (crate::portmap::local_ipv4(), s.local_addr()) {
            candidates.push(SocketAddr::from((ip, local.port())));
        }
    }
    if let Some(a) = v6.as_ref().and_then(|s| s.local_addr().ok()) {
        if !candidates.contains(&a) {
            candidates.push(a);
        }
    }
    Sockets { v4, v6, candidates }
}

fn parse_candidates(v: &Value) -> Vec<SocketAddr> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| a.as_str()?.parse::<SocketAddr>().ok())
        .filter(|a| !a.ip().is_unspecified() && a.port() != 0)
        .take(8)
        .collect()
}

fn session_for(rv: &Rendezvous, nonce: &str) -> u64 {
    let d = sha256(format!("{}\n{nonce}", rv.topic).as_bytes());
    u64::from_le_bytes(d[..8].try_into().unwrap())
}

/// Probe `peer` candidates from both sockets until a packet of this session
/// comes back; that path is open both ways.
fn punch_loop(
    sockets: Sockets,
    session: u64,
    peers: &Mutex<Vec<SocketAddr>>,
    deadline: Instant,
    cancel: &AtomicBool,
) -> Result<UdpStream, String> {
    let probe = transport::header(KIND_PROBE, 0, session, 0, 0);
    let probe_ack = transport::header(KIND_PROBE_ACK, 0, session, 0, 0);
    let socks: Vec<UdpSocket> = [sockets.v4, sockets.v6].into_iter().flatten().collect();
    for s in &socks {
        s.set_nonblocking(true).map_err(|e| e.to_string())?;
    }
    let mut last_probe: Option<Instant> = None;
    let mut buf = [0u8; 2048];
    while Instant::now() < deadline && !cancel.load(Ordering::Relaxed) {
        if last_probe.is_none_or(|t| t.elapsed() >= Duration::from_millis(60)) {
            let targets = peers.lock().unwrap_or_else(|e| e.into_inner()).clone();
            for t in targets {
                for s in &socks {
                    if s.local_addr().is_ok_and(|a| a.is_ipv6() == t.is_ipv6()) {
                        let _ = s.send_to(&probe, t);
                    }
                }
            }
            last_probe = Some(Instant::now());
        }
        let mut got = None;
        for (i, s) in socks.iter().enumerate() {
            if let Ok((n, from)) = s.recv_from(&mut buf) {
                if let Some(p) = transport::parse(&buf[..n]) {
                    if p.session == session {
                        if p.kind == KIND_PROBE {
                            let _ = s.send_to(&probe_ack, from);
                        }
                        got = Some((i, from));
                        break;
                    }
                }
            }
        }
        if let Some((i, from)) = got {
            let socket = socks.into_iter().nth(i).expect("index from the loop");
            // A few more acks so the other side surely hears us too.
            for _ in 0..3 {
                let _ = socket.send_to(&probe_ack, from);
            }
            return UdpStream::start(socket, from, session).map_err(|e| e.to_string());
        }
        thread::sleep(Duration::from_millis(5));
    }
    Err("Both routers are too strict for a peer-to-peer path. A match service with a relay gets through any network (Internet play options).".into())
}

/// Guest: ask the host through the boards for its addresses, send ours,
/// and punch.
pub(crate) fn dial(rv: &Rendezvous, timeout: Duration, cancel: &AtomicBool) -> Result<UdpStream, String> {
    if boards().is_empty() {
        return Err("no-server internet play is off".into());
    }
    let deadline = Instant::now() + timeout;
    let stop = Arc::new(AtomicBool::new(false));
    let inbox = follow(rv, stop.clone());
    let sockets = open_sockets();
    if sockets.candidates.is_empty() {
        stop.store(true, Ordering::Relaxed);
        return Err("no network".into());
    }
    let nonce = format!("{:016x}", crate::lan::random_u64());
    let mine: Vec<String> = sockets.candidates.iter().map(ToString::to_string).collect();
    let peers = Arc::new(Mutex::new(Vec::<SocketAddr>::new()));
    let heard = Arc::new(AtomicBool::new(false));
    // Ask (again every few seconds until the host answers) and listen.
    {
        let (rv, nonce, peers, heard, stop) = (rv.clone(), nonce.clone(), peers.clone(), heard.clone(), stop.clone());
        thread::spawn(move || {
            let mut asked: Option<Instant> = None;
            let mut n = 0;
            while !stop.load(Ordering::Relaxed) {
                if !heard.load(Ordering::Relaxed) && n < 5 && asked.is_none_or(|t| t.elapsed() >= Duration::from_secs(3)) {
                    n += 1;
                    publish(&rv, json!({"t":"guest","id":format!("{nonce}-{n}"),"n":nonce,"c":mine}));
                    asked = Some(Instant::now());
                }
                match inbox.recv_timeout(Duration::from_millis(100)) {
                    Ok(v) if v["t"] == "host" && v["n"] == nonce.as_str() => {
                        let c = parse_candidates(&v["c"]);
                        let mut p = peers.lock().unwrap_or_else(|e| e.into_inner());
                        for a in c {
                            if !p.contains(&a) {
                                p.push(a);
                            }
                        }
                        heard.store(true, Ordering::Relaxed);
                    }
                    Ok(_) | Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Err(mpsc::RecvTimeoutError::Disconnected) => thread::sleep(Duration::from_millis(100)),
                }
            }
        });
    }
    let r = punch_loop(sockets, session_for(rv, &nonce), &peers, deadline, cancel);
    stop.store(true, Ordering::Relaxed);
    match r {
        Err(_) if !heard.load(Ordering::Relaxed) => Err("the host did not answer through the public message boards: check the invite is whole and the game is still open".into()),
        r => r,
    }
}

/// Host: answer guests that ask on the boards until `stop`, handing each
/// punched stream to `out`.
pub(crate) fn serve(rv: Rendezvous, out: Sender<(crate::transport::Conn, IpAddr)>, stop: Arc<AtomicBool>) {
    if boards().is_empty() {
        return;
    }
    thread::spawn(move || {
        let inbox = follow(&rv, stop.clone());
        let mut recent: VecDeque<Instant> = VecDeque::new();
        let mut answered: VecDeque<String> = VecDeque::new();
        while !stop.load(Ordering::Relaxed) {
            let v = match inbox.recv_timeout(Duration::from_millis(200)) {
                Ok(v) => v,
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            };
            if v["t"] != "guest" {
                continue;
            }
            let Some(nonce) = v["n"].as_str().filter(|n| !n.is_empty() && n.len() <= 32).map(str::to_owned) else {
                continue;
            };
            let theirs = parse_candidates(&v["c"]);
            // A repeated ask (they didn't hear us yet) gets the answer again.
            if answered.contains(&nonce) {
                continue;
            }
            while recent.front().is_some_and(|t| t.elapsed() > Duration::from_secs(60)) {
                recent.pop_front();
            }
            if recent.len() >= 30 {
                continue;
            }
            recent.push_back(Instant::now());
            answered.push_back(nonce.clone());
            if answered.len() > 64 {
                answered.pop_front();
            }
            let (rv, out, stop) = (rv.clone(), out.clone(), stop.clone());
            thread::spawn(move || {
                let sockets = open_sockets();
                let mine: Vec<String> = sockets.candidates.iter().map(ToString::to_string).collect();
                let peers = Mutex::new(theirs);
                let answer = |k: u32| publish(&rv, json!({"t":"host","id":format!("{nonce}-h{k}"),"n":nonce,"c":mine}));
                answer(0);
                let session = session_for(&rv, &nonce);
                let (done_tx, done_rx) = mpsc::channel::<()>();
                {
                    // Say it twice more in case a board dropped it.
                    let answer2 = {
                        let (rv, nonce, mine) = (rv.clone(), nonce.clone(), mine.clone());
                        move |k: u32| publish(&rv, json!({"t":"host","id":format!("{nonce}-h{k}"),"n":nonce,"c":mine}))
                    };
                    thread::spawn(move || {
                        for k in 1..3 {
                            if done_rx.recv_timeout(Duration::from_secs(3)).is_ok() {
                                return;
                            }
                            answer2(k);
                        }
                    });
                }
                let r = punch_loop(sockets, session, &peers, Instant::now() + PUNCH_TIME + Duration::from_secs(4), &stop);
                let _ = done_tx.send(());
                if let Ok(s) = r {
                    let ip = s.peer_addr().ip();
                    let _ = out.send((crate::transport::Conn::Udp(s), ip));
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_known_answers() {
        assert_eq!(hex(&sha256(b"")), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(hex(&sha256(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        // RFC 4231 test case 2.
        assert_eq!(
            hex(&hmac(b"Jefe", b"what do ya want for nothing?")),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    #[test]
    fn only_the_invite_holder_can_sign() {
        let rv = Rendezvous::new("K7QM2XPA", "abcd2345");
        let other = Rendezvous::new("K7QM2XPA", "ZZZZ2345");
        assert_ne!(rv.topic, other.topic);
        let sealed = rv.seal(json!({"t":"guest","id":"x"}));
        assert_eq!(rv.open(&sealed).unwrap()["t"], "guest");
        assert!(other.open(&sealed).is_none());
        let tampered = sealed.replace("guest", "host!");
        assert!(rv.open(&tampered).is_none());
    }

    #[test]
    fn stun_answers_parse() {
        let txid = [7u8; 12];
        // XOR-MAPPED-ADDRESS 203.0.113.5:40000
        let mut p = vec![0x01, 0x01, 0, 12];
        p.extend_from_slice(&0x2112_A442u32.to_be_bytes());
        p.extend_from_slice(&txid);
        p.extend_from_slice(&[0x00, 0x20, 0, 8, 0, 1]);
        p.extend_from_slice(&(40000u16 ^ 0x2112).to_be_bytes());
        for (b, m) in [203u8, 0, 113, 5].iter().zip(0x2112_A442u32.to_be_bytes()) {
            p.push(b ^ m);
        }
        assert_eq!(parse_stun(&p, &txid), Some("203.0.113.5:40000".parse().unwrap()));
        assert_eq!(parse_stun(&p, &[8u8; 12]), None);
    }
}

/// A tiny stand-in for the public services, for tests and the NAT lab: an
/// ntfy-style board over HTTP on `tcp` and a STUN server on `udp`. Runs
/// until the process ends.
#[doc(hidden)]
pub mod lab {
    use super::*;
    use std::net::TcpListener;

    type Subs = Arc<Mutex<Vec<(String, TcpStream)>>>;

    pub fn serve(tcp: TcpListener, udp: UdpSocket) {
        thread::spawn(move || {
            let mut buf = [0u8; 512];
            while let Ok((n, from)) = udp.recv_from(&mut buf) {
                let p = &buf[..n];
                if n < 20 || p[0] != 0 || p[1] != 1 {
                    continue;
                }
                let mut r = vec![0x01, 0x01, 0, 12];
                r.extend_from_slice(&p[4..20]);
                r.extend_from_slice(&[0x00, 0x20, 0, 8, 0]);
                let SocketAddr::V4(v4) = from else { continue };
                r.push(1);
                r.extend_from_slice(&(v4.port() ^ 0x2112).to_be_bytes());
                for (b, m) in v4.ip().octets().iter().zip(0x2112_A442u32.to_be_bytes()) {
                    r.push(b ^ m);
                }
                let _ = udp.send_to(&r, from);
            }
        });
        let log: Arc<Mutex<Vec<(String, u64, String)>>> = Arc::default();
        let subs: Subs = Arc::default();
        thread::spawn(move || {
            for s in tcp.incoming().flatten() {
                let (log, subs) = (log.clone(), subs.clone());
                thread::spawn(move || {
                    let _ = handle(s, &log, &subs);
                });
            }
        });
    }

    fn handle(s: TcpStream, log: &Mutex<Vec<(String, u64, String)>>, subs: &Subs) -> io::Result<()> {
        s.set_read_timeout(Some(Duration::from_secs(5)))?;
        let mut r = BufReader::new(s.try_clone()?);
        let mut first = String::new();
        r.read_line(&mut first)?;
        let mut len = 0usize;
        loop {
            let mut h = String::new();
            r.read_line(&mut h)?;
            let h = h.trim().to_ascii_lowercase();
            if h.is_empty() {
                break;
            }
            if let Some(v) = h.strip_prefix("content-length:") {
                len = v.trim().parse().unwrap_or(0);
            }
        }
        let mut parts = first.split_whitespace();
        let (method, path) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
        let mut w = s;
        if method == "POST" {
            let mut body = vec![0u8; len.min(64 * 1024)];
            r.read_exact(&mut body)?;
            let topic = path.trim_start_matches('/').to_owned();
            let msg = String::from_utf8_lossy(&body).into_owned();
            log.lock().unwrap().push((topic.clone(), unix_now(), msg.clone()));
            let line = format!("{}\n", json!({"event":"message","topic":topic,"message":msg}));
            subs.lock().unwrap().retain_mut(|(t, sub)| *t != topic || sub.write_all(line.as_bytes()).is_ok());
            w.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}")?;
        } else {
            let (topic, query) = path.trim_start_matches('/').split_once("/json").unwrap_or(("", ""));
            let since: u64 = query.split("since=").nth(1).and_then(|v| v.split('&').next()?.parse().ok()).unwrap_or(0);
            w.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/x-ndjson\r\nConnection: close\r\n\r\n")?;
            w.write_all(format!("{}\n", json!({"event":"open"})).as_bytes())?;
            for (t, at, m) in log.lock().unwrap().iter() {
                if t == topic && *at >= since {
                    w.write_all(format!("{}\n", json!({"event":"message","message":m})).as_bytes())?;
                }
            }
            subs.lock().unwrap().push((topic.to_owned(), w));
        }
        Ok(())
    }
}
