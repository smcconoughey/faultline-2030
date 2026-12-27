//! Byte streams the LAN/internet lockstep runs over.
//!
//! [`Conn`] is either a plain TCP connection (LAN, port forward, router
//! mapping, or a relay through the match service) or a [`UdpStream`]: a
//! small reliable, ordered byte stream over a hole-punched UDP path. Both look
//! the same to the game's line-framed [`Link`](crate::lan) pump.
//!
//! The UDP stream is deliberately simple: numbered segments under the
//! smallest IPv6 MTU, cumulative plus selective acknowledgements, retransmit
//! timers from measured round trips, fast retransmit, and an AIMD window so a
//! big snapshot doesn't flood a home uplink. Every packet carries a 64-bit
//! session tag only the two peers (and the match service that introduced
//! them) know, and once the path is up only packets from that one address are
//! accepted.
use std::collections::{BTreeMap, VecDeque};
use std::io::{self, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream, UdpSocket};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

// ---------------------------------------------------------------------------
// Conn

pub(crate) enum Conn {
    Tcp(TcpStream),
    Udp(UdpStream),
}

impl Conn {
    pub(crate) fn try_clone(&self) -> io::Result<Conn> {
        Ok(match self {
            Conn::Tcp(s) => Conn::Tcp(s.try_clone()?),
            Conn::Udp(s) => Conn::Udp(s.clone()),
        })
    }
    pub(crate) fn set_read_timeout(&self, t: Option<Duration>) -> io::Result<()> {
        match self {
            Conn::Tcp(s) => s.set_read_timeout(t),
            Conn::Udp(s) => {
                s.lock().read_timeout = t;
                Ok(())
            }
        }
    }
    pub(crate) fn set_write_timeout(&self, t: Option<Duration>) -> io::Result<()> {
        match self {
            Conn::Tcp(s) => s.set_write_timeout(t),
            Conn::Udp(s) => {
                s.lock().write_timeout = t;
                Ok(())
            }
        }
    }
    /// Blocking mode and no Nagle delay (lockstep sends many small lines).
    pub(crate) fn prepare(&self) -> io::Result<()> {
        if let Conn::Tcp(s) = self {
            s.set_nonblocking(false)?;
            s.set_nodelay(true)?;
        }
        Ok(())
    }
    pub(crate) fn shutdown(&self, how: Shutdown) -> io::Result<()> {
        match self {
            Conn::Tcp(s) => s.shutdown(how),
            Conn::Udp(s) => {
                s.shutdown(how);
                Ok(())
            }
        }
    }
}

impl Read for Conn {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            Conn::Tcp(s) => s.read(buf),
            Conn::Udp(s) => s.read(buf),
        }
    }
}

impl Write for Conn {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Conn::Tcp(s) => s.write(buf),
            Conn::Udp(s) => s.write(buf),
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        match self {
            Conn::Tcp(s) => s.flush(),
            Conn::Udp(s) => s.flush(),
        }
    }
}

/// Read one newline-terminated line byte by byte, so nothing after it is
/// taken from the stream. Empty lines (keepalives) are skipped.
pub(crate) fn read_line(stream: &mut impl Read, max: usize) -> io::Result<Vec<u8>> {
    let mut line = Vec::new();
    loop {
        let mut byte = [0u8; 1];
        stream.read_exact(&mut byte)?;
        if byte[0] == b'\n' {
            if line.is_empty() {
                continue;
            }
            return Ok(line);
        }
        if line.len() >= max {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "oversized line"));
        }
        line.push(byte[0]);
    }
}

// ---------------------------------------------------------------------------
// Packets

const MAGIC: [u8; 2] = *b"FU";
const HEADER: usize = 24;
const DATA_HEADER: usize = HEADER + 4;
/// Payload per segment: the whole datagram stays under 1280 bytes.
pub(crate) const SEGMENT: usize = 1180;
pub(crate) const KIND_DATA: u8 = 1;
pub(crate) const KIND_ACK: u8 = 2;
pub(crate) const KIND_PROBE: u8 = 3;
pub(crate) const KIND_PROBE_ACK: u8 = 4;
const KIND_CLOSE: u8 = 5;
const FLAG_FIN: u8 = 1;
/// Segments the receiver keeps ahead of the next expected one.
const RECV_WINDOW: u32 = 2048;
/// Delivered bytes waiting for the reader before new data is refused (the
/// sender retransmits it later): backpressure toward a slow reader.
const RECV_BUFFER: usize = 4 * 1024 * 1024;
/// Bytes a writer may queue before `write` blocks.
const SEND_BUFFER: usize = 2 * 1024 * 1024;
const MAX_CWND: f64 = 1024.0;
const MIN_RTO: Duration = Duration::from_millis(150);
const MAX_RTO: Duration = Duration::from_secs(3);
/// Nothing at all from the peer for this long ends the stream.
const SILENCE: Duration = Duration::from_secs(20);
/// A quiet path still sends something this often (NAT mappings expire).
const PING_EVERY: Duration = Duration::from_secs(2);
/// After the last handle is dropped, keep delivering queued data this long.
const LINGER: Duration = Duration::from_secs(5);

pub(crate) fn header(kind: u8, flags: u8, session: u64, ack: u32, sack: u64) -> Vec<u8> {
    let mut p = Vec::with_capacity(HEADER + 4 + SEGMENT);
    p.extend_from_slice(&MAGIC);
    p.push(kind);
    p.push(flags);
    p.extend_from_slice(&session.to_le_bytes());
    p.extend_from_slice(&ack.to_le_bytes());
    p.extend_from_slice(&sack.to_le_bytes());
    p
}

pub(crate) struct Packet<'a> {
    pub kind: u8,
    pub flags: u8,
    pub session: u64,
    pub ack: u32,
    pub sack: u64,
    pub seq: u32,
    pub payload: &'a [u8],
}

pub(crate) fn parse(bytes: &[u8]) -> Option<Packet<'_>> {
    if bytes.len() < HEADER || bytes[..2] != MAGIC {
        return None;
    }
    let u32_at = |i: usize| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
    let u64_at = |i: usize| u64::from_le_bytes(bytes[i..i + 8].try_into().unwrap());
    let kind = bytes[2];
    let (seq, payload) = if kind == KIND_DATA {
        if bytes.len() < DATA_HEADER || bytes.len() > DATA_HEADER + SEGMENT {
            return None;
        }
        (u32_at(HEADER), &bytes[DATA_HEADER..])
    } else {
        (0, &bytes[HEADER..])
    };
    Some(Packet {
        kind,
        flags: bytes[3],
        session: u64_at(4),
        ack: u32_at(12),
        sack: u64_at(16),
        seq,
        payload,
    })
}

// ---------------------------------------------------------------------------
// UdpStream

struct State {
    /// In-order bytes for the reader.
    incoming: VecDeque<u8>,
    /// Bytes written but not yet cut into segments.
    outgoing: VecDeque<u8>,
    /// The peer finished sending (its FIN was delivered in order).
    eof: bool,
    /// The stream broke (silence, peer close, local shutdown).
    error: Option<String>,
    /// Local side asked to finish sending.
    write_closed: bool,
    read_timeout: Option<Duration>,
    write_timeout: Option<Duration>,
}

struct Shared {
    state: Mutex<State>,
    readable: Condvar,
    writable: Condvar,
}

/// A reliable byte stream over a UDP socket that is "connected" to one peer
/// (see [`traversal`](crate::traversal) for how the path is punched).
#[derive(Clone)]
pub struct UdpStream {
    shared: Arc<Shared>,
    peer: SocketAddr,
}

impl UdpStream {
    /// Run a stream over `socket` to `peer`. Packets must carry `session`.
    pub(crate) fn start(socket: UdpSocket, peer: SocketAddr, session: u64) -> io::Result<Self> {
        Self::start_lossy(socket, peer, session, 0)
    }

    /// Like [`start`](Self::start), but drops `loss_percent` of the packets it
    /// sends (tests only).
    pub(crate) fn start_lossy(
        socket: UdpSocket,
        peer: SocketAddr,
        session: u64,
        loss_percent: u8,
    ) -> io::Result<Self> {
        socket.set_nonblocking(false)?;
        socket.set_read_timeout(Some(Duration::from_millis(5)))?;
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                incoming: VecDeque::new(),
                outgoing: VecDeque::new(),
                eof: false,
                error: None,
                write_closed: false,
                read_timeout: None,
                write_timeout: None,
            }),
            readable: Condvar::new(),
            writable: Condvar::new(),
        });
        let engine = Engine::new(socket, peer, session, shared.clone(), loss_percent);
        thread::Builder::new()
            .name("udp-stream".into())
            .spawn(move || engine.run())?;
        Ok(Self { shared, peer })
    }

    pub fn peer_addr(&self) -> SocketAddr {
        self.peer
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.shared.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn shutdown(&self, how: Shutdown) {
        let mut st = self.lock();
        match how {
            Shutdown::Write => st.write_closed = true,
            _ => {
                st.write_closed = true;
                if st.error.is_none() {
                    st.error = Some("connection closed locally".into());
                }
                st.outgoing.clear();
            }
        }
        drop(st);
        self.shared.readable.notify_all();
        self.shared.writable.notify_all();
    }
}

impl Read for UdpStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let shared = self.shared.clone();
        let mut st = self.lock();
        let deadline = st.read_timeout.map(|t| Instant::now() + t);
        loop {
            if !st.incoming.is_empty() {
                let n = buf.len().min(st.incoming.len());
                for (slot, byte) in buf.iter_mut().zip(st.incoming.drain(..n)) {
                    *slot = byte;
                }
                return Ok(n);
            }
            if st.eof {
                return Ok(0);
            }
            if let Some(e) = &st.error {
                return Err(io::Error::new(io::ErrorKind::ConnectionAborted, e.clone()));
            }
            st = match deadline {
                None => shared.readable.wait(st).unwrap_or_else(|e| e.into_inner()),
                Some(d) => {
                    let now = Instant::now();
                    if now >= d {
                        return Err(io::Error::new(io::ErrorKind::TimedOut, "read timed out"));
                    }
                    shared
                        .readable
                        .wait_timeout(st, d - now)
                        .unwrap_or_else(|e| e.into_inner())
                        .0
                }
            };
        }
    }
}

impl Write for UdpStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let shared = self.shared.clone();
        let mut st = self.lock();
        let deadline = st.write_timeout.map(|t| Instant::now() + t);
        loop {
            if let Some(e) = &st.error {
                return Err(io::Error::new(io::ErrorKind::BrokenPipe, e.clone()));
            }
            if st.write_closed {
                return Err(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "stream shut down",
                ));
            }
            if st.outgoing.len() < SEND_BUFFER {
                let n = buf.len().min(SEND_BUFFER - st.outgoing.len());
                st.outgoing.extend(&buf[..n]);
                return Ok(n);
            }
            st = match deadline {
                None => shared.writable.wait(st).unwrap_or_else(|e| e.into_inner()),
                Some(d) => {
                    let now = Instant::now();
                    if now >= d {
                        return Err(io::Error::new(io::ErrorKind::TimedOut, "write timed out"));
                    }
                    shared
                        .writable
                        .wait_timeout(st, d - now)
                        .unwrap_or_else(|e| e.into_inner())
                        .0
                }
            };
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

struct Segment {
    data: Vec<u8>,
    fin: bool,
    sent: Instant,
    sends: u32,
    /// Already fast-retransmitted for the current hole.
    fast: bool,
    /// Times it went along again with later data, unasked.
    copies: u32,
}

/// Small segments (a match's ticks and orders) go along again with the next
/// two on a path that lost something in the last while. Everything after a
/// lost one waits for it, and asking for it again takes a round trip and
/// then some: long enough to see.
const COPY_BYTES: usize = 600;
const COPIES: u32 = 2;
const LOSSY_FOR: Duration = Duration::from_secs(60);

/// The I/O thread of one stream; owns the socket and all protocol state.
struct Engine {
    socket: UdpSocket,
    peer: SocketAddr,
    session: u64,
    shared: Arc<Shared>,
    loss: u8,
    rng: u64,
    // sending
    next_seq: u32,
    unacked: BTreeMap<u32, Segment>,
    fin_queued: bool,
    cwnd: f64,
    ssthresh: f64,
    srtt: Option<Duration>,
    rttvar: Duration,
    rto: Duration,
    last_cut: Option<Instant>,
    /// When the path last lost a segment.
    lost_at: Option<Instant>,
    // receiving
    rcv_next: u32,
    ahead: BTreeMap<u32, (Vec<u8>, bool)>,
    peer_fin: bool,
    ack_due: bool,
    last_heard: Instant,
    last_sent: Instant,
    orphaned_at: Option<Instant>,
}

impl Engine {
    fn new(
        socket: UdpSocket,
        peer: SocketAddr,
        session: u64,
        shared: Arc<Shared>,
        loss: u8,
    ) -> Self {
        let now = Instant::now();
        Self {
            socket,
            peer,
            session,
            shared,
            loss,
            rng: session | 1,
            next_seq: 0,
            unacked: BTreeMap::new(),
            fin_queued: false,
            cwnd: 16.0,
            ssthresh: MAX_CWND,
            srtt: None,
            rttvar: Duration::from_millis(50),
            rto: Duration::from_millis(400),
            last_cut: None,
            lost_at: None,
            rcv_next: 0,
            ahead: BTreeMap::new(),
            peer_fin: false,
            ack_due: false,
            last_heard: now,
            last_sent: now,
            orphaned_at: None,
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.shared.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn send_raw(&mut self, packet: &[u8]) {
        if self.loss > 0 {
            self.rng ^= self.rng << 13;
            self.rng ^= self.rng >> 7;
            self.rng ^= self.rng << 17;
            if (self.rng % 100) < u64::from(self.loss) {
                return;
            }
        }
        let _ = self.socket.send_to(packet, self.peer);
        self.last_sent = Instant::now();
    }

    fn sack(&self) -> u64 {
        let mut bits = 0u64;
        for &seq in self.ahead.keys() {
            let off = seq.wrapping_sub(self.rcv_next).wrapping_sub(1);
            if off < 64 {
                bits |= 1 << off;
            }
        }
        bits
    }

    fn fail(&mut self, why: &str) {
        let mut st = self.lock();
        if st.error.is_none() {
            st.error = Some(why.to_owned());
        }
        drop(st);
        self.shared.readable.notify_all();
        self.shared.writable.notify_all();
    }

    fn run(mut self) {
        let mut buf = vec![0u8; 2048];
        loop {
            // 1. Everything that arrived.
            let mut first = true;
            loop {
                if !first {
                    let _ = self.socket.set_nonblocking(true);
                }
                let got = self.socket.recv_from(&mut buf);
                if !first {
                    let _ = self.socket.set_nonblocking(false);
                }
                first = false;
                match got {
                    Ok((n, from)) if from == self.peer => {
                        let packet = buf[..n].to_vec();
                        self.receive(&packet);
                    }
                    Ok(_) => continue,
                    Err(_) => break,
                }
            }
            let now = Instant::now();
            // 2. Local state: closed, orphaned, or data to cut.
            let orphan = Arc::strong_count(&self.shared) == 1;
            let (broken, write_closed) = {
                let st = self.lock();
                (st.error.is_some(), st.write_closed)
            };
            if broken {
                let p = header(KIND_CLOSE, 0, self.session, self.rcv_next, 0);
                self.send_raw(&p);
                return;
            }
            if orphan && self.orphaned_at.is_none() {
                self.orphaned_at = Some(now);
            }
            self.cut_segments(write_closed || orphan);
            // 3. Retransmissions.
            self.retransmit(now);
            // 4. Acks and pings.
            if self.ack_due || now.duration_since(self.last_sent) >= PING_EVERY {
                let p = header(KIND_ACK, 0, self.session, self.rcv_next, self.sack());
                self.send_raw(&p);
                self.ack_due = false;
            }
            // 5. Done?
            if now.duration_since(self.last_heard) > SILENCE {
                self.fail("connection timed out");
                return;
            }
            let all_sent = self.fin_queued && self.unacked.is_empty();
            if all_sent && (self.peer_fin || orphan) {
                // Make sure the peer hears our last ack.
                let p = header(KIND_ACK, 0, self.session, self.rcv_next, self.sack());
                self.send_raw(&p);
                return;
            }
            if self
                .orphaned_at
                .is_some_and(|t| now.duration_since(t) > LINGER)
            {
                let p = header(KIND_CLOSE, 0, self.session, self.rcv_next, 0);
                self.send_raw(&p);
                return;
            }
        }
    }

    fn cut_segments(&mut self, finish: bool) {
        let now = Instant::now();
        let mut cut = Vec::new();
        let mut fin = false;
        {
            let mut st = self.shared.state.lock().unwrap_or_else(|e| e.into_inner());
            let room = (self.cwnd as usize).saturating_sub(self.unacked.len());
            for _ in 0..room {
                if st.outgoing.is_empty() {
                    break;
                }
                let n = st.outgoing.len().min(SEGMENT);
                cut.push(st.outgoing.drain(..n).collect::<Vec<u8>>());
            }
            if finish && st.outgoing.is_empty() && !self.fin_queued && cut.len() < room.max(1) {
                fin = true;
            }
        }
        if !cut.is_empty() {
            self.shared.writable.notify_all();
        }
        if !cut.is_empty() && self.lost_at.is_some_and(|t| now.duration_since(t) < LOSSY_FOR) {
            self.send_copies();
        }
        for data in cut {
            self.push_segment(data, false, now);
        }
        if fin {
            self.fin_queued = true;
            self.push_segment(Vec::new(), true, now);
        }
    }

    /// Send the last few small segments again before the new ones.
    fn send_copies(&mut self) {
        let again: Vec<u32> = self
            .unacked
            .iter()
            .rev()
            .take(COPIES as usize)
            .filter(|(_, s)| s.copies < COPIES && s.sends == 1 && s.data.len() <= COPY_BYTES)
            .map(|(seq, _)| *seq)
            .collect();
        for seq in again.into_iter().rev() {
            let Some(seg) = self.unacked.get_mut(&seq) else {
                continue;
            };
            seg.copies += 1;
            let seg = &self.unacked[&seq];
            let packet = self.data_packet(seq, &seg.data, seg.fin);
            self.send_raw(&packet);
        }
    }

    fn push_segment(&mut self, data: Vec<u8>, fin: bool, now: Instant) {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.wrapping_add(1);
        let packet = self.data_packet(seq, &data, fin);
        self.send_raw(&packet);
        self.unacked.insert(
            seq,
            Segment {
                data,
                fin,
                sent: now,
                sends: 1,
                fast: false,
                copies: 0,
            },
        );
    }

    fn data_packet(&self, seq: u32, data: &[u8], fin: bool) -> Vec<u8> {
        let mut p = header(
            KIND_DATA,
            if fin { FLAG_FIN } else { 0 },
            self.session,
            self.rcv_next,
            self.sack(),
        );
        p.extend_from_slice(&seq.to_le_bytes());
        p.extend_from_slice(data);
        p
    }

    fn retransmit(&mut self, now: Instant) {
        let mut due = Vec::new();
        for (&seq, seg) in &self.unacked {
            if now.duration_since(seg.sent) >= self.rto {
                due.push(seq);
            }
        }
        if due.is_empty() {
            return;
        }
        // A timeout: the path is congested or the peer went away.
        self.lost_at = Some(now);
        self.ssthresh = (self.cwnd / 2.0).max(4.0);
        self.cwnd = self.ssthresh;
        self.rto = (self.rto * 2).min(MAX_RTO);
        for seq in due.into_iter().take(self.cwnd as usize) {
            self.resend(seq, now);
        }
    }

    fn resend(&mut self, seq: u32, now: Instant) {
        let Some(seg) = self.unacked.get(&seq) else {
            return;
        };
        let packet = self.data_packet(seq, &seg.data, seg.fin);
        self.send_raw(&packet);
        if let Some(seg) = self.unacked.get_mut(&seq) {
            seg.sent = now;
            seg.sends += 1;
        }
    }

    fn receive(&mut self, bytes: &[u8]) {
        let Some(p) = parse(bytes) else {
            return;
        };
        if p.session != self.session {
            return;
        }
        self.last_heard = Instant::now();
        match p.kind {
            KIND_CLOSE => {
                self.fail("connection closed by peer");
                return;
            }
            KIND_PROBE => {
                // The peer is still punching: it hasn't heard us yet.
                let reply = header(KIND_PROBE_ACK, 0, self.session, 0, 0);
                self.send_raw(&reply);
                return;
            }
            KIND_PROBE_ACK => return,
            _ => {}
        }
        self.on_ack(p.ack, p.sack);
        if p.kind == KIND_DATA {
            self.ack_due = true;
            self.on_data(p.seq, p.payload, p.flags & FLAG_FIN != 0);
        }
    }

    fn on_ack(&mut self, ack: u32, sack: u64) {
        let now = Instant::now();
        let mut newly = 0usize;
        let acked: Vec<u32> = self.unacked.range(..ack).map(|(s, _)| *s).collect();
        for seq in acked {
            if let Some(seg) = self.unacked.remove(&seq) {
                if seg.sends == 1 {
                    self.sample_rtt(now.duration_since(seg.sent));
                }
                newly += 1;
            }
        }
        let mut highest_sacked = None;
        for bit in 0..64u32 {
            if sack & (1 << bit) != 0 {
                let seq = ack.wrapping_add(1 + bit);
                if let Some(seg) = self.unacked.remove(&seq) {
                    if seg.sends == 1 {
                        self.sample_rtt(now.duration_since(seg.sent));
                    }
                    newly += 1;
                }
                highest_sacked = Some(seq);
            }
        }
        if newly > 0 {
            for _ in 0..newly {
                if self.cwnd < self.ssthresh {
                    self.cwnd += 1.0;
                } else {
                    self.cwnd += 1.0 / self.cwnd;
                }
            }
            self.cwnd = self.cwnd.min(MAX_CWND);
        }
        // Fast retransmit: holes below selectively acked segments.
        if let Some(high) = highest_sacked {
            let holes: Vec<u32> = self
                .unacked
                .range(..high)
                .filter(|(s, seg)| high.wrapping_sub(**s) >= 3 && !seg.fast)
                .map(|(s, _)| *s)
                .collect();
            if !holes.is_empty() {
                self.lost_at = Some(now);
                let cut_ok = self
                    .last_cut
                    .is_none_or(|t| now.duration_since(t) >= self.srtt.unwrap_or(self.rto));
                if cut_ok {
                    self.ssthresh = (self.cwnd / 2.0).max(4.0);
                    self.cwnd = self.ssthresh;
                    self.last_cut = Some(now);
                }
                for seq in holes {
                    self.resend(seq, now);
                    if let Some(seg) = self.unacked.get_mut(&seq) {
                        seg.fast = true;
                    }
                }
            }
        }
    }

    fn sample_rtt(&mut self, rtt: Duration) {
        match self.srtt {
            None => {
                self.srtt = Some(rtt);
                self.rttvar = rtt / 2;
            }
            Some(srtt) => {
                let diff = if srtt > rtt { srtt - rtt } else { rtt - srtt };
                self.rttvar = (self.rttvar * 3 + diff) / 4;
                self.srtt = Some((srtt * 7 + rtt) / 8);
            }
        }
        let srtt = self.srtt.unwrap_or(rtt);
        self.rto = (srtt + self.rttvar * 4).clamp(MIN_RTO, MAX_RTO);
    }

    fn on_data(&mut self, seq: u32, payload: &[u8], fin: bool) {
        let off = seq.wrapping_sub(self.rcv_next);
        if off >= RECV_WINDOW {
            // Old (already delivered) or too far ahead: the ack covers it.
            return;
        }
        let mut st = self.shared.state.lock().unwrap_or_else(|e| e.into_inner());
        if st.incoming.len() > RECV_BUFFER {
            // The reader is behind: drop it, the sender will try again.
            return;
        }
        if off != 0 {
            self.ahead
                .entry(seq)
                .or_insert_with(|| (payload.to_vec(), fin));
            return;
        }
        let mut delivered = false;
        let mut segment = Some((payload.to_vec(), fin));
        while let Some((data, is_fin)) = segment.take() {
            st.incoming.extend(data);
            self.rcv_next = self.rcv_next.wrapping_add(1);
            delivered = true;
            if is_fin {
                self.peer_fin = true;
                st.eof = true;
                self.ahead.clear();
                break;
            }
            segment = self.ahead.remove(&self.rcv_next);
        }
        drop(st);
        if delivered {
            self.shared.readable.notify_all();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(loss: u8) -> (UdpStream, UdpStream) {
        let a = UdpSocket::bind("127.0.0.1:0").unwrap();
        let b = UdpSocket::bind("127.0.0.1:0").unwrap();
        let (aa, ba) = (a.local_addr().unwrap(), b.local_addr().unwrap());
        (
            UdpStream::start_lossy(a, ba, 42, loss).unwrap(),
            UdpStream::start_lossy(b, aa, 42, loss).unwrap(),
        )
    }

    fn transfer(loss: u8, size: usize) {
        let (mut a, mut b) = pair(loss);
        let data: Vec<u8> = (0..size).map(|i| (i * 7 + i / 251) as u8).collect();
        let sent = data.clone();
        let writer = thread::spawn(move || {
            a.write_all(&sent).unwrap();
            a.shutdown(Shutdown::Write);
            // Keep the handle until the peer has it all.
            thread::sleep(Duration::from_millis(200));
            a
        });
        b.lock().read_timeout = Some(Duration::from_secs(30));
        let mut got = Vec::new();
        b.read_to_end(&mut got).unwrap();
        assert_eq!(got.len(), data.len());
        assert!(got == data, "bytes differ");
        drop(writer.join().unwrap());
    }

    #[test]
    fn a_clean_path_delivers_in_order() {
        transfer(0, 3 * 1024 * 1024);
    }

    #[test]
    fn a_lossy_path_still_delivers_everything_in_order() {
        transfer(15, 600 * 1024);
    }

    /// A match's small steady messages over a path that loses one packet in
    /// ten: with copies, hardly any is held up by a loss.
    #[test]
    fn small_steady_messages_ride_out_losses() {
        let (mut a, mut b) = pair(10);
        b.lock().read_timeout = Some(Duration::from_secs(10));
        let start = Instant::now();
        let writer = thread::spawn(move || {
            for i in 0..300u32 {
                thread::sleep((start + Duration::from_millis(u64::from(i) * 15)).saturating_duration_since(Instant::now()));
                a.write_all(&i.to_le_bytes()).unwrap();
            }
            a
        });
        let mut late = 0;
        for i in 0..300u32 {
            let mut n = [0u8; 4];
            b.read_exact(&mut n).unwrap();
            assert_eq!(u32::from_le_bytes(n), i);
            late += u32::from(start.elapsed() > Duration::from_millis(u64::from(i) * 15 + 60));
        }
        drop(writer.join().unwrap());
        assert!(late < 15, "{late} of 300 came late");
    }

    #[test]
    fn closing_one_side_breaks_the_other() {
        let (a, mut b) = pair(0);
        b.lock().read_timeout = Some(Duration::from_secs(5));
        a.shutdown(Shutdown::Both);
        let mut buf = [0u8; 8];
        assert!(b.read(&mut buf).is_err());
    }
}
