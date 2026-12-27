//! Versioned LAN lockstep host/client over TCP, with UDP discovery.
//!
//! Every TCP connection is served by a [`Link`]: a reader and a writer thread
//! that move newline-framed JSON between the socket and channels, batch
//! writes, disable Nagle's algorithm and send keepalives on their own. The
//! connection therefore stays up while the game thread is busy, hitching or
//! minimized. Simulation state stays on the caller's thread and remains
//! deterministic on every peer.
//!
//! Fault recovery:
//! - a client that loses its connection reconnects by itself with its resume
//!   token and gets a snapshot of the current state (no replay from tick 0);
//! - a seat whose player is gone for longer than [`SEAT_RESERVATION`], or who
//!   leaves on purpose, is handed to a computer opponent on every peer at the
//!   same tick so the match goes on;
//! - a desynced client asks for a snapshot; snapshots round-trip exactly.
use crate::network::{CommandFrame, Lockstep};
use crate::replay::Recorder;
use crate::sim::{
    Command, Config, DamageKind, Faction, Game, GameError, PlayerConfig, UnitClass, UnitSpec,
};
use serde_json::{json, Value};
use std::collections::{hash_map::RandomState, BTreeMap, VecDeque};
use std::hash::{BuildHasher, Hash, Hasher};
use std::io::{self, Read, Write};
use crate::transport::{read_line, Conn};
use crate::traversal::{self, PathKind, Route};
use std::net::{IpAddr, Shutdown, SocketAddr, TcpListener, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, SyncSender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const LAN_PROTOCOL: u32 = 23;
pub const DEFAULT_TCP_PORT: u16 = 20300;
pub const DEFAULT_DISCOVERY_PORT: u16 = 20301;
/// How long a disconnected player's seat is held before a computer opponent
/// takes it over.
pub const SEAT_RESERVATION: Duration = Duration::from_secs(60);
/// Difficulty of the computer opponent that takes over an abandoned seat.
pub const TAKEOVER_LEVEL: u8 = 2;
const MAX_LINE: usize = 16 * 1024;
/// Largest encoded command frame. Bigger orders are refused where they are
/// made instead of being dropped (with the connection) by a peer.
const MAX_FRAME: usize = 12 * 1024;
const MAX_PLAYERS: usize = 16;
/// Observers one host takes (they get every order, so each costs upload).
pub const MAX_OBSERVERS: usize = 8;
const MAX_PENDING_PEERS: usize = 64;
/// Sockets that have not said hello yet, in all and from one address.
const MAX_UNJOINED: usize = 16;
const MAX_UNJOINED_PER_IP: usize = 4;
/// Lines a connection may have waiting for the game thread. The reader stops
/// reading (TCP pushes back on the sender) until the game catches up.
const INBOX_LINES: usize = 8192;
/// State recoveries (resync requests, failed ready checks and rejoins) one
/// seat may cause per [`RESYNC_WINDOW`] before its seat goes to the computer.
const RESYNC_BUDGET: usize = 6;
const RESYNC_WINDOW: Duration = Duration::from_secs(60);
/// Lobby setups remembered, so a late confirmation of one is not a desync.
const OLD_SETUPS: usize = 32;
/// Game-level heartbeat: tick, checksum and ping.
const HEARTBEAT: Duration = Duration::from_secs(1);
/// Transport keepalive, sent by the writer thread when it has been idle.
const KEEPALIVE: Duration = Duration::from_secs(1);
const PEER_TIMEOUT: Duration = Duration::from_secs(12);
const HELLO_TIMEOUT: Duration = Duration::from_secs(5);
const WRITE_STALL: Duration = Duration::from_secs(10);
/// Clients keep trying to get back in a little less than the seat is held.
const RECONNECT_WINDOW: Duration = Duration::from_secs(55);
const RECONNECT_EVERY: Duration = Duration::from_millis(1500);
const RECONNECT_TIMEOUT: Duration = Duration::from_secs(3);
const ROOM_RECONNECT_TIMEOUT: Duration = Duration::from_secs(8);
const MAX_LOBBY_HISTORY_BYTES: usize = 1024 * 1024;
const MAX_QUEUED_BYTES: usize = 48 * 1024 * 1024;
const MAX_SNAPSHOT_BYTES: usize = 24 * 1024 * 1024;
const SNAPSHOT_CHUNK_BYTES: usize = 8 * 1024;
const RESYNC_COOLDOWN: Duration = Duration::from_secs(2);
const RESYNC_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_EVENTS: usize = 4096;
/// Padding on a directory "list" request (see the matchmaker).
pub const DIRECTORY_PAD: usize = 1200;
/// Commands a player may send in a burst, and per second after that.
const COMMAND_BURST: f64 = 60.0;
const COMMAND_RATE: f64 = 30.0;
/// Messages handled per connection per poll, so a flood cannot stall a frame.
const MAX_MESSAGES_PER_POLL: usize = 2048;
/// A client this many ticks behind the host, not counting what it holds back
/// for a shaky line (see [`Pace`]), begins to catch up.
const CATCH_UP_AFTER: u64 = 2;
/// Up to this far behind it runs a quarter faster, which nobody notices.
const CATCH_UP_EASY: u64 = 6;
/// Up to this far behind it runs at double speed, and beyond at up to
/// [`CATCH_UP_MAX`] ticks a step.
const CATCH_UP_DOUBLE: u64 = 30;
const CATCH_UP_MAX: u64 = 15;
/// Once a step has caught up for this long the rest waits for the next one,
/// so that a slow machine shows what it has instead of standing still.
const CATCH_UP_TIME: Duration = Duration::from_millis(30);
/// A guest further behind than this, in ticks, which does not catch up by
/// itself, gets longer ticks from the host (see [`LanHost::tick_length`]).
const EASE_AFTER: u64 = 24;
/// Percent a tick can grow longer for the sake of a slow guest. One that
/// needs more still falls behind.
const EASE_MOST: u32 = 50;
/// The running match is checked against the host's this often. The checksum
/// goes over everything there is, so late in a match it costs more than the
/// tick it checks.
const CHECK_EVERY: u64 = 15;
/// Ticks a joining client replays per step call.
const REPLAY_BATCH: u64 = 900;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LanEvent {
    PeerJoined {
        player: usize,
        name: String,
    },
    PeerLeft {
        player: usize,
        resumable: bool,
    },
    CommandAccepted {
        player: usize,
        tick: u64,
        sequence: u32,
    },
    CommandRejected(String),
    Desync {
        host_tick: u64,
        local_tick: u64,
        host_hash: u64,
        local_hash: u64,
    },
    /// The connection is gone for good.
    Disconnected(String),
    Resyncing,
    Resynced,
    /// The host stopped the clock, for instance while a player reconnects.
    Paused {
        reason: String,
    },
    /// The host's clock runs again.
    Resumed,
    /// The connection dropped and the client is trying to get back in.
    Reconnecting {
        attempt: u32,
    },
    Reconnected,
    /// A computer opponent took over a seat whose player left.
    SeatToAi {
        player: usize,
    },
    /// The host closed the match.
    HostLeft,
    /// Before the start: a faction, general or team changed and the game was
    /// set up again.
    SetupChanged,
    /// Someone started watching (host only).
    ObserverJoined {
        name: String,
    },
    /// An observer left (host only).
    ObserverLeft {
        name: String,
    },
    /// Someone wrote a line that is for us too (our own come back as well).
    Chat {
        /// Their seat; observers have none.
        from: Option<usize>,
        name: String,
        /// Only their side reads it.
        allies: bool,
        text: String,
    },
    /// Someone on our side (or we) marked a place on the map.
    MapPing {
        player: usize,
        x: i32,
        z: i32,
    },
}

/// Longest chat line, in characters.
pub const CHAT_CHARS: usize = 200;
/// Chat lines and map pings one person may send at once, and per second
/// after that. The host allows a little more, as a line's delays can bunch up
/// what was sent apart.
const TALK_BURST: f64 = 6.0;
const TALK_RATE: f64 = 1.0;
const HOST_TALK_BURST: f64 = 10.0;

/// How much more someone may say right now.
#[derive(Clone, Copy, Debug)]
struct Talk {
    left: f64,
    burst: f64,
    at: Instant,
}
impl Talk {
    fn new(burst: f64) -> Self {
        Self { left: burst, burst, at: Instant::now() }
    }
    fn spend(&mut self) -> bool {
        let now = Instant::now();
        self.left = (self.left + now.duration_since(self.at).as_secs_f64() * TALK_RATE).min(self.burst);
        self.at = now;
        let ok = self.left >= 1.0;
        if ok {
            self.left -= 1.0;
        }
        ok
    }
}
const TOO_FAST: &str = "Too many messages at once. Wait a moment.";

/// A chat line fit to show: one line, no control or direction characters.
/// Nothing when there is nothing left of it.
fn clean_chat(text: &str) -> Option<String> {
    let hidden = |c: char| matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}');
    let text: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).filter(|c| !hidden(*c)).collect();
    let text: String = text.trim().chars().take(CHAT_CHARS).collect();
    (!text.is_empty()).then_some(text)
}

fn tick_length(slow: u32) -> Duration {
    Duration::from_nanos(10_000_000 / u64::from(crate::sim::TICKS_PER_SECOND) * u64::from(100 + slow))
}

/// One seat of a LAN match, as the host sets it up. Guests change their own
/// seat's faction and general in the lobby; the host changes any seat.
#[derive(Clone, Debug, PartialEq)]
pub struct SeatSetup {
    pub faction: Faction,
    /// `None` keeps the faction's default general for this seat.
    pub general: Option<String>,
    pub team: u8,
    pub credits: i32,
    /// A computer opponent plays this seat from the first tick.
    pub ai: Option<u8>,
    /// The map start (0-based, as numbered on the setup screen) this seat
    /// begins at. `None` takes the first start no other seat asked for.
    pub start: Option<u8>,
    /// The player colour (an index into the game's palette). `None` takes
    /// the first colour no other seat asked for.
    pub color: Option<u8>,
}

impl SeatSetup {
    pub fn human(faction: Faction, team: u8, credits: i32) -> Self {
        Self { faction, general: None, team, credits, ai: None, start: None, color: None }
    }
}

/// What the host puts on a map start in the lobby.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartKind {
    /// Waits for a person. Still empty when the match starts, it is left out.
    Open,
    /// A computer opponent of this difficulty.
    Ai(u8),
    /// Nobody begins here.
    Closed,
}

/// Team numbers from here up mean "no team": each such seat is on its own.
pub const NO_TEAM: u8 = 100;

/// How many player colours a seat may pick from (the palette itself lives
/// with the client; colours are cosmetic and not part of the game state).
pub const MAX_COLORS: u8 = 16;

/// Give every seat a distinct colour: asked-for colours first (a repeat
/// falls back), then the lowest free one for the rest.
pub fn assign_colors(asked: &[Option<u8>]) -> Vec<u8> {
    let mut out: Vec<Option<u8>> = vec![None; asked.len()];
    for (i, a) in asked.iter().enumerate() {
        if let Some(c) = a.filter(|c| *c < MAX_COLORS) {
            if !out.contains(&Some(c)) {
                out[i] = Some(c);
            }
        }
    }
    for i in 0..out.len() {
        if out[i].is_none() {
            let free = (0..MAX_COLORS).find(|c| !out.contains(&Some(*c))).unwrap_or(0);
            out[i] = Some(free);
        }
    }
    out.into_iter().map(|c| c.unwrap_or(0)).collect()
}

/// A seat as every peer builds it: its config, general, and the map start
/// it was given (`None` takes the first free one).
type SeatPlayer = (PlayerConfig, String, Option<u8>);

/// Build the match every peer plays: same map, seed, seats and rules give
/// the same game (checked against the host's fingerprint).
fn setup_game(map: &str, seed: u32, players: &[SeatPlayer], rules: MatchRules) -> Result<Game, String> {
    let spots: Vec<Option<usize>> = players.iter().map(|(_, _, s)| s.map(usize::from)).collect();
    let mut game = Game::new_on_map_at(
        Config {
            seed,
            half_extent_milli: 120_000,
            players: players.iter().map(|(p, _, _)| p.clone()).collect(),
        },
        map,
        &spots,
    )
    .map_err(|e| format!("game setup: {e:?}"))?;
    for (i, (_, general, _)) in players.iter().enumerate() {
        if !general.is_empty() && *general != game.players[i].general {
            game.set_general(i, general)
                .map_err(|_| format!("general {general} does not fit seat {i}"))?;
        }
    }
    rules.apply(&mut game, seed);
    Ok(game)
}

fn players_json(players: &[SeatPlayer]) -> Value {
    Value::Array(
        players
            .iter()
            .map(|(p, g, start)| json!({"faction":p.faction.key(),"team":p.team,"credits":p.starting_credits,"general":g,"start":start}))
            .collect(),
    )
}

fn parse_players(v: &Value) -> Result<Vec<SeatPlayer>, String> {
    let list = v.as_array().ok_or("host omitted player setup")?;
    if list.len() > MAX_PLAYERS {
        return Err("too many players".into());
    }
    list.iter()
        .map(|p| {
            Ok((
                PlayerConfig {
                    faction: parse_faction(p["faction"].as_str().ok_or("invalid faction")?)?,
                    team: p["team"]
                        .as_u64()
                        .and_then(|n| u8::try_from(n).ok())
                        .ok_or("invalid team")?,
                    starting_credits: p["credits"]
                        .as_i64()
                        .and_then(|n| i32::try_from(n).ok())
                        .ok_or("invalid credits")?,
                },
                p["general"].as_str().unwrap_or("").chars().take(48).collect(),
                match &p["start"] {
                    Value::Null => None,
                    v => Some(v.as_u64().and_then(|n| u8::try_from(n).ok()).ok_or("invalid start")?),
                },
            ))
        })
        .collect()
}

/// A deterministic pick from `n` for a seat (random factions and generals).
pub fn seat_roll(seed: u32, seat: usize, salt: u32, n: usize) -> usize {
    let mut x = u64::from(seed) ^ ((seat as u64) << 32) ^ (u64::from(salt) << 48) ^ 0x9e37_79b9_7f4a_7c15;
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    (x % n.max(1) as u64) as usize
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanAdvertisement {
    pub name: String,
    pub map: String,
    pub players: usize,
    pub capacity: usize,
    pub started: bool,
    pub tcp_port: u16,
    pub code: String,
    pub address: SocketAddr,
    /// Room on the match service (directory entries only): join with it to
    /// get through NATs and firewalls.
    pub room: String,
}

// ---------------------------------------------------------------------------
// Transport

enum Wire {
    /// A message, and when it came in (the game may read it a frame later).
    Line(Vec<u8>, Instant),
    Closed(String),
}

/// One TCP connection, pumped by a reader and a writer thread.
struct Link {
    out: Option<Sender<Vec<u8>>>,
    inbox: Receiver<Wire>,
    queued: Arc<AtomicUsize>,
    stream: Conn,
}

impl Link {
    fn spawn(stream: Conn) -> io::Result<Self> {
        // Blocking, and no Nagle: lockstep sends many small messages.
        stream.prepare()?;
        stream.set_read_timeout(Some(Duration::from_millis(250)))?;
        stream.set_write_timeout(Some(WRITE_STALL))?;
        let mut reader = stream.try_clone()?;
        let mut writer = stream.try_clone()?;
        let (out_tx, out_rx) = mpsc::channel::<Vec<u8>>();
        // Bounded: a peer that floods lines stalls on its own socket instead
        // of growing this process's memory.
        let (in_tx, in_rx): (SyncSender<Wire>, Receiver<Wire>) = mpsc::sync_channel(INBOX_LINES);
        let queued = Arc::new(AtomicUsize::new(0));
        let writer_in = in_tx.clone();
        let writer_queued = queued.clone();
        thread::Builder::new()
            .name("lan-write".into())
            .spawn(move || {
                let mut buf = Vec::with_capacity(64 * 1024);
                let mut open = true;
                while open {
                    buf.clear();
                    let mut taken = 0usize;
                    match out_rx.recv_timeout(KEEPALIVE) {
                        Ok(line) => {
                            taken += line.len();
                            buf.extend_from_slice(&line);
                            // Batch whatever else is queued into one write.
                            while buf.len() < 64 * 1024 {
                                match out_rx.try_recv() {
                                    Ok(line) => {
                                        taken += line.len();
                                        buf.extend_from_slice(&line);
                                    }
                                    Err(TryRecvError::Empty) => break,
                                    Err(TryRecvError::Disconnected) => {
                                        open = false;
                                        break;
                                    }
                                }
                            }
                        }
                        // An empty line keeps the peer's timeout from firing.
                        Err(RecvTimeoutError::Timeout) => buf.push(b'\n'),
                        Err(RecvTimeoutError::Disconnected) => open = false,
                    }
                    if !buf.is_empty() {
                        if let Err(error) = writer.write_all(&buf) {
                            let _ = writer_in.try_send(Wire::Closed(format!("write failed: {error}")));
                            let _ = writer.shutdown(Shutdown::Both);
                            return;
                        }
                    }
                    writer_queued.fetch_sub(taken, Ordering::Relaxed);
                }
                // The owner let go: everything queued is written, then close
                // our side gracefully so the last lines are not reset away.
                let _ = writer.flush();
                let _ = writer.shutdown(Shutdown::Write);
            })?;
        thread::Builder::new()
            .name("lan-read".into())
            .spawn(move || {
                let mut input: Vec<u8> = Vec::new();
                let mut chunk = vec![0u8; 16 * 1024];
                let mut last = Instant::now();
                loop {
                    match reader.read(&mut chunk) {
                        Ok(0) => {
                            let _ = in_tx.send(Wire::Closed("connection closed".into()));
                            return;
                        }
                        Ok(n) => {
                            last = Instant::now();
                            input.extend_from_slice(&chunk[..n]);
                            let mut start = 0;
                            while let Some(pos) = input[start..].iter().position(|b| *b == b'\n') {
                                let line = &input[start..start + pos];
                                if !line.is_empty()
                                    && in_tx.send(Wire::Line(line.to_vec(), last)).is_err()
                                {
                                    return;
                                }
                                start += pos + 1;
                            }
                            input.drain(..start);
                            // Only an unfinished line counts against the limit.
                            if input.len() > MAX_LINE {
                                let _ = in_tx.send(Wire::Closed("oversized message".into()));
                                let _ = reader.shutdown(Shutdown::Both);
                                return;
                            }
                        }
                        Err(e)
                            if e.kind() == io::ErrorKind::WouldBlock
                                || e.kind() == io::ErrorKind::TimedOut =>
                        {
                            if last.elapsed() > PEER_TIMEOUT {
                                let _ = in_tx.send(Wire::Closed("connection timed out".into()));
                                let _ = reader.shutdown(Shutdown::Both);
                                return;
                            }
                        }
                        Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                        Err(error) => {
                            let _ = in_tx.send(Wire::Closed(error.to_string()));
                            return;
                        }
                    }
                }
            })?;
        Ok(Self {
            out: Some(out_tx),
            inbox: in_rx,
            queued,
            stream,
        })
    }

    /// Queue one encoded line (ending in a newline). False when the peer is
    /// not keeping up or the connection is gone.
    fn send(&self, line: Vec<u8>) -> bool {
        let Some(out) = &self.out else {
            return false;
        };
        let n = line.len();
        if self.queued.load(Ordering::Relaxed).saturating_add(n) > MAX_QUEUED_BYTES {
            return false;
        }
        self.queued.fetch_add(n, Ordering::Relaxed);
        out.send(line).is_ok()
    }

    fn recv(&self) -> Option<Wire> {
        match self.inbox.try_recv() {
            Ok(wire) => Some(wire),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Wire::Closed("connection closed".into())),
        }
    }

    /// Cut the connection now, without flushing.
    fn kill(&mut self) {
        self.out = None;
        let _ = self.stream.shutdown(Shutdown::Both);
    }
}

fn encode(mut value: Value) -> Vec<u8> {
    // Peers drop any message without the protocol version, so stamp it on
    // replies (errors in particular) that were built without one.
    if let Value::Object(map) = &mut value {
        map.entry("protocol").or_insert(json!(LAN_PROTOCOL));
    }
    let mut data = value.to_string().into_bytes();
    data.push(b'\n');
    data
}

// ---------------------------------------------------------------------------
// Host

struct Peer {
    link: Link,
    ip: IpAddr,
    player: Option<usize>,
    name: String,
    joined: Instant,
    last_heartbeat: Instant,
    /// Dropped at the end of this poll (after its queued lines are written).
    closing: bool,
    /// Command rate limit (token bucket).
    tokens: f64,
    refilled: Instant,
    /// An observer: joined, but with no seat and no orders.
    watching: bool,
    /// Takes the state compressed (guests of an older build do not).
    packed: bool,
    /// Chat lines and map pings left to send.
    talk: Talk,
    /// An observer's last state recovery (they get at most one per
    /// [`RESYNC_COOLDOWN`]; the match does not pause for them).
    last_resync: Option<Instant>,
    /// Ticks this guest was behind at its last ping, and before that.
    behind: (u64, u64),
}

impl Seat {
    /// A new seat, waiting for a person.
    fn open(now: Instant) -> Self {
        Self {
            resume: make_token(),
            recoveries: VecDeque::new(),
            connected: false,
            reserved_until: now,
            ready: false,
            lobby_ready: false,
            ai: None,
        }
    }
}

impl Peer {
    fn joined(&self) -> bool {
        self.player.is_some() || self.watching
    }
}

struct Seat {
    resume: String,
    /// When this seat last needed a state recovery (budgeted).
    recoveries: VecDeque<Instant>,
    connected: bool,
    reserved_until: Instant,
    ready: bool,
    /// The player pressed Ready in the lobby (the host starts once all have).
    lobby_ready: bool,
    /// A computer opponent plays this seat from the given tick.
    ai: Option<(u64, u8)>,
}

struct SnapshotBuffer {
    tick: u64,
    hash: u64,
    total_bytes: usize,
    chunks: usize,
    next_chunk: usize,
    packed: bool,
    bytes: Vec<u8>,
    ai: Vec<(usize, u64, u8)>,
}

/// Match settings every peer applies to the same new game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatchRules {
    pub fog: bool,
    pub drops: bool,
    pub vp: bool,
    /// Day, night and weather.
    pub sky: bool,
}

impl Default for MatchRules {
    fn default() -> Self {
        Self {
            fog: true,
            drops: false,
            vp: false,
            sky: false,
        }
    }
}

impl MatchRules {
    fn json(&self) -> Value {
        json!({"fog":self.fog,"drops":self.drops,"vp":self.vp,"sky":self.sky})
    }
    fn parse(v: &Value) -> Self {
        let d = Self::default();
        Self {
            fog: v["fog"].as_bool().unwrap_or(d.fog),
            drops: v["drops"].as_bool().unwrap_or(d.drops),
            vp: v["vp"].as_bool().unwrap_or(d.vp),
            sky: v["sky"].as_bool().unwrap_or(d.sky),
        }
    }
    /// Apply to a freshly made game.
    pub fn apply(&self, game: &mut Game, seed: u32) {
        game.set_fog(self.fog);
        game.set_drops(self.drops, seed);
        game.set_strategic_points(self.vp);
        game.set_theater(self.sky, seed);
    }
}

/// Run computer seats, then apply this tick's commands and step. Host and
/// clients share this so every peer does the same thing in the same order.
///
/// Every peer also records the match as it is applied (see [`Recorder`]).
fn advance(game: &mut Game, lockstep: &mut Lockstep, ai: &[(usize, u64, u8)], rec: &mut Option<Recorder>) {
    let rec = rec.get_or_insert_with(|| Recorder::start(game, true));
    rec.ai(game.tick, ai);
    for frame in lockstep.due(game.tick) {
        rec.order(game.tick, frame.player, &frame.command);
    }
    for &(player, from, level) in ai {
        if game.tick >= from {
            let _ = game.ai_step(player, level);
        }
    }
    let _ = lockstep.advance(game);
    rec.stepped(game);
}

fn ai_json(ai: &[(usize, u64, u8)]) -> Value {
    Value::Array(ai.iter().map(|(p, t, l)| json!([p, t, l])).collect())
}

fn parse_ai(v: &Value, players: usize) -> Vec<(usize, u64, u8)> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|e| {
                    let p = usize::try_from(e[0].as_u64()?).ok()?;
                    let t = e[1].as_u64()?;
                    let l = u8::try_from(e[2].as_u64()?).ok()?;
                    (p < players).then_some((p, t, l))
                })
                .collect()
        })
        .unwrap_or_default()
}

pub struct LanHost {
    pub game: Game,
    pub seed: u32,
    pub rules: MatchRules,
    setup_players: Vec<SeatPlayer>,
    listener: TcpListener,
    discovery: Option<UdpSocket>,
    pub code: String,
    pub map_id: String,
    pub tcp_port: u16,
    /// 0 when the discovery port was taken (join by address still works).
    pub discovery_port: u16,
    peers: Vec<Peer>,
    seats: Vec<Seat>,
    lockstep: Lockstep,
    /// Lobby orders, replayed to players who join before the start.
    history: Vec<CommandFrame>,
    history_bytes: usize,
    started: bool,
    running: bool,
    /// The pause reason last announced to clients.
    paused: Option<String>,
    next_sequence: Vec<u32>,
    lobby: String,
    events: VecDeque<LanEvent>,
    directory: Option<SocketAddr>,
    last_directory_publish: Option<Instant>,
    /// Our own socket for the directory, and the proof-of-address token it
    /// handed us (it lists nobody who can't receive at their address).
    directory_socket: Option<UdpSocket>,
    directory_token: String,
    /// Put the join code in LAN adverts so guests can join with one click.
    pub advertise_code: bool,
    /// The state at a tick, by whether it is packed.
    snapshot_cache: [Option<(u64, Arc<Vec<u8>>)>; 2],
    seat_hold: Duration,
    setups: Vec<SeatSetup>,
    /// Each seat's colour, all different (cosmetic: changing one does not
    /// set the game up again or clear anyone's Ready).
    colors: Vec<u8>,
    /// Percent the ticks run longer now, for a guest who cannot keep up.
    slow: u32,
    /// Whoever steps this host keeps to [`LanHost::tick_length`].
    pub eases: bool,
    /// Wait for [`LanHost::start`] instead of starting once everyone is in.
    manual_start: bool,
    /// The wait before the first tick, and when it is over.
    opening_wait: Duration,
    opening: Option<Instant>,
    launch: bool,
    /// Fingerprints of the last lobby setups, newest last: a guest may still
    /// confirm one of these while the next is on its way to it.
    old_setups: VecDeque<u64>,
    /// Shown to guests in the roster.
    host_name: String,
    /// Bumped each time the game is set up again before the start.
    pub setup_generation: u64,
    /// What the host may still say (see [`Talk`]).
    talk: Talk,
    /// This game's room on the match service (guests on the internet join
    /// with it and the join code).
    room: String,
    /// Show the game in the service's public list (else invite only).
    pub listed: bool,
    /// Our address as the match service sees it.
    public_address: Option<SocketAddr>,
    traversal_tx: mpsc::Sender<(Conn, IpAddr)>,
    traversal_rx: Receiver<(Conn, IpAddr)>,
    /// Ends helper threads (punches, relay legs) when the host closes.
    traversal_stop: Arc<AtomicBool>,
    /// Introductions answered lately (rate limit).
    introductions: VecDeque<Instant>,
    /// Answering guests on the public boards (no-server internet play).
    signal_stop: Option<Arc<AtomicBool>>,
    /// The match service as the host typed it, put in invites.
    pub invite_service: Option<String>,
    /// Our public IPv4 address, once a STUN server has told us.
    public_ip: Arc<Mutex<Option<IpAddr>>>,
    portmap: Option<crate::portmap::PortMapper>,
    advertised_ext_port: u16,
    /// The match as played so far, for a replay.
    recorder: Option<Recorder>,
}

impl LanHost {
    pub fn bind(
        map_id: &str,
        seed: u32,
        players: Vec<PlayerConfig>,
        tcp_port: u16,
        discovery_port: u16,
    ) -> Result<Self, String> {
        let seats = players
            .into_iter()
            .map(|p| SeatSetup::human(p.faction, p.team, p.starting_credits))
            .collect();
        Self::open(map_id, seed, seats, tcp_port, discovery_port)
    }

    /// Open a match with seats set up one by one: seat 0 is the host, AI
    /// seats are played by the computer from the start, the rest wait for
    /// guests.
    pub fn open(
        map_id: &str,
        seed: u32,
        seats: Vec<SeatSetup>,
        tcp_port: u16,
        discovery_port: u16,
    ) -> Result<Self, String> {
        if !(2..=MAX_PLAYERS).contains(&seats.len()) {
            return Err(format!("LAN matches require 2 to {MAX_PLAYERS} players"));
        }
        if seats[0].ai.is_some() {
            return Err("seat 0 is the host".into());
        }
        // Every seat gets an explicit start, so the lobby can show and swap
        // them.
        let mut seats = seats;
        let asked: Vec<Option<usize>> = seats.iter().map(|s| s.start.map(usize::from)).collect();
        let given = crate::sim::assign_starts(seats.len(), &asked).map_err(|e| format!("start positions: {e:?}"))?;
        for (s, g) in seats.iter_mut().zip(given) {
            s.start = u8::try_from(g).ok();
        }
        let resolved: Vec<SeatPlayer> = seats
            .iter()
            .map(|s| (PlayerConfig { faction: s.faction, team: s.team, starting_credits: s.credits }, s.general.clone().unwrap_or_default(), s.start))
            .collect();
        let game = setup_game(map_id, seed, &resolved, MatchRules::default())?;
        let setup_players: Vec<SeatPlayer> = game
            .players
            .iter()
            .zip(&resolved)
            .map(|(p, (cfg, _, start))| (cfg.clone(), p.general.clone(), *start))
            .collect();
        // A busy port (another game open on this computer) falls back to
        // any free port; the advert carries the real one.
        let listener = TcpListener::bind(("0.0.0.0", tcp_port))
            .or_else(|e| {
                if tcp_port == 0 {
                    Err(e)
                } else {
                    TcpListener::bind(("0.0.0.0", 0))
                }
            })
            .map_err(|e| format!("TCP bind: {e}"))?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let discovery = UdpSocket::bind(("0.0.0.0", discovery_port))
            .ok()
            .filter(|s| s.set_nonblocking(true).is_ok());
        let actual_tcp = listener.local_addr().map_err(|e| e.to_string())?.port();
        let actual_udp = discovery
            .as_ref()
            .and_then(|s| s.local_addr().ok())
            .map_or(0, |a| a.port());
        let now = Instant::now();
        let seat_count = game.players.len();
        let (traversal_tx, traversal_rx) = mpsc::channel();
        Ok(Self {
            game,
            seed,
            rules: MatchRules::default(),
            setup_players,
            listener,
            discovery,
            code: make_join_code(),
            map_id: map_id.to_owned(),
            tcp_port: actual_tcp,
            discovery_port: actual_udp,
            peers: Vec::new(),
            seats: seats
                .iter()
                .map(|s| Seat { ai: s.ai.map(|level| (0, level.min(3))), ..Seat::open(now) })
                .collect(),
            lockstep: Lockstep::default(),
            history: Vec::new(),
            history_bytes: 0,
            started: false,
            running: false,
            paused: None,
            next_sequence: vec![0; seat_count],
            lobby: "Faultline LAN Match".into(),
            events: VecDeque::new(),
            directory: None,
            last_directory_publish: None,
            directory_socket: None,
            directory_token: String::new(),
            advertise_code: true,
            snapshot_cache: [None, None],
            seat_hold: SEAT_RESERVATION,
            colors: assign_colors(&seats.iter().map(|s| s.color).collect::<Vec<_>>()),
            setups: seats,
            slow: 0,
            eases: false,
            manual_start: false,
            opening_wait: Duration::ZERO,
            opening: None,
            launch: false,
            old_setups: VecDeque::new(),
            host_name: "Host".into(),
            setup_generation: 0,
            talk: Talk::new(TALK_BURST),
            room: make_room(),
            listed: true,
            public_address: None,
            traversal_tx,
            traversal_rx,
            traversal_stop: Arc::new(AtomicBool::new(false)),
            introductions: VecDeque::new(),
            signal_stop: None,
            invite_service: None,
            public_ip: Arc::new(Mutex::new(None)),
            portmap: None,
            advertised_ext_port: 0,
            recorder: None,
        })
    }

    /// Fog, supply drops and strategic points for this match; only before it
    /// starts. Joining players get the same rules.
    pub fn set_rules(&mut self, rules: MatchRules) -> Result<(), String> {
        if self.started || self.game.tick > 0 {
            return Err("the match has already started".into());
        }
        self.rules = rules;
        self.rebuild()
    }

    /// The match does not begin after all.
    fn call_off(&mut self) {
        if self.opening.take().is_some() {
            self.broadcast(json!({"type":"opening"}));
        }
    }
    /// How long everybody waits between the order to start and the first tick
    /// (the desktop's flight over the map). Nothing by default.
    pub fn set_opening(&mut self, wait: Duration) {
        self.opening_wait = wait;
    }
    /// When the first tick comes, once the order to start is given.
    pub fn opening(&self) -> Option<Instant> {
        self.opening
    }

    /// Wait for [`Self::start`] before starting, even once every seat is
    /// filled (the desktop lobby). Off by default: the match starts as soon
    /// as everyone is in.
    pub fn set_manual_start(&mut self, manual: bool) {
        self.manual_start = manual;
    }
    /// Start the match once every seat is in and in sync.
    pub fn start(&mut self) {
        self.launch = true;
    }
    /// True when every seat is filled and in sync and every guest has
    /// pressed Ready: the host may start.
    pub fn all_ready(&self) -> bool {
        self.everyone_ready() && self.seats.iter().skip(1).all(|s| !s.connected || s.lobby_ready)
    }
    /// Which seats have pressed Ready (the host's own seat always has).
    pub fn lobby_ready(&self) -> Vec<bool> {
        self.seats.iter().enumerate().map(|(i, s)| i == 0 || (s.connected && s.lobby_ready)).collect()
    }
    /// How many map starts there are to choose from.
    pub fn start_count(&self) -> usize {
        self.game.map.as_ref().map_or(0, |m| m.starts.len()).max(self.setups.len())
    }
    /// Put `seat` on map start `start` (0-based), before the start. A seat
    /// already there swaps onto `seat`'s old start. With `by` set (a guest
    /// asking for itself), a start held by another person is refused.
    pub fn set_seat_start(&mut self, seat: usize, start: u8, by: Option<usize>) -> Result<(), String> {
        if self.started || self.game.tick > 0 {
            return Err("the match has already started".into());
        }
        if seat >= self.setups.len() || usize::from(start) >= self.start_count() {
            return Err("no such start".into());
        }
        let old = self.setups[seat].start;
        if old == Some(start) {
            return Ok(());
        }
        let other = self.setups.iter().position(|s| s.start == Some(start));
        if let (Some(j), Some(_)) = (other, by) {
            let person = j == 0 || (self.seats[j].connected && self.seats[j].ai.is_none());
            if person && j != seat {
                return Err("another player has that start".into());
            }
        }
        if let Some(j) = other {
            self.setups[j].start = old;
        }
        self.setups[seat].start = Some(start);
        self.rebuild()
    }
    /// Each seat's colour.
    pub fn colors(&self) -> &[u8] {
        &self.colors
    }
    /// Give `seat` colour `color`. A seat that already has it swaps onto
    /// `seat`'s old colour. With `by` set (a guest asking for itself), a
    /// colour another person holds is refused. Colours are cosmetic, so this
    /// works in the lobby and during the match alike, and nobody's Ready is
    /// cleared.
    pub fn set_seat_color(&mut self, seat: usize, color: u8, by: Option<usize>) -> Result<(), String> {
        if seat >= self.colors.len() || color >= MAX_COLORS {
            return Err("no such color".into());
        }
        let old = self.colors[seat];
        if old == color {
            return Ok(());
        }
        let other = self.colors.iter().position(|c| *c == color);
        if let (Some(j), Some(_)) = (other, by) {
            let person = j == 0 || (self.seats[j].connected && self.seats[j].ai.is_none());
            if person && j != seat {
                return Err("another player has that color".into());
            }
        }
        if let Some(j) = other {
            self.colors[j] = old;
        }
        self.colors[seat] = color;
        self.send_roster();
        Ok(())
    }
    /// True when every person's seat is filled and in sync.
    pub fn everyone_ready(&self) -> bool {
        (1..self.seats.len()).all(|i| {
            let s = &self.seats[i];
            (s.ai.is_some() && !s.connected) || (s.connected && s.ready)
        })
    }
    pub fn set_host_name(&mut self, name: &str) {
        self.host_name = clean_name(name);
        if !self.peers.is_empty() {
            self.send_roster();
        }
    }
    /// The seats as set up (factions, generals, teams, computer seats).
    pub fn seat_setups(&self) -> &[SeatSetup] {
        &self.setups
    }
    /// Names of the people in the match by seat.
    pub fn names(&self) -> BTreeMap<usize, String> {
        self.roster()
            .iter()
            .filter_map(|v| Some((v["player"].as_u64()? as usize, v["name"].as_str()?.to_owned())))
            .collect()
    }

    /// Change a seat before the start. A general that does not belong to
    /// the faction falls back to the faction's default.
    pub fn configure_seat(
        &mut self,
        seat: usize,
        faction: Faction,
        general: Option<String>,
        team: u8,
    ) -> Result<(), String> {
        if self.started || self.game.tick > 0 {
            return Err("the match has already started".into());
        }
        let Some(s) = self.setups.get_mut(seat) else {
            return Err("no such seat".into());
        };
        let general = general.filter(|g| Game::generals_of(faction).contains(g));
        if s.faction == faction && s.general == general && s.team == team {
            return Ok(());
        }
        s.faction = faction;
        s.general = general;
        s.team = team;
        self.rebuild()
    }

    /// Set the game up again from the seat setups (before the start only),
    /// and send it to everyone in the lobby.
    fn rebuild(&mut self) -> Result<(), String> {
        if self.started || self.game.tick > 0 {
            return Err("the match has already started".into());
        }
        let (game, players) = self.build(&self.map_id, &self.setups)?;
        self.install(game, players);
        Ok(())
    }

    /// The match these seats make on `map`.
    fn build(&self, map: &str, setups: &[SeatSetup]) -> Result<(Game, Vec<SeatPlayer>), String> {
        let resolved: Vec<SeatPlayer> = setups
            .iter()
            .map(|s| (PlayerConfig { faction: s.faction, team: s.team, starting_credits: s.credits }, s.general.clone().unwrap_or_default(), s.start))
            .collect();
        let game = setup_game(map, self.seed, &resolved, self.rules)?;
        let players = game
            .players
            .iter()
            .zip(&resolved)
            .map(|(p, (cfg, _, start))| (cfg.clone(), p.general.clone(), *start))
            .collect();
        Ok((game, players))
    }

    /// Make `game` the lobby's match and send it to everyone.
    fn install(&mut self, game: Game, players: Vec<SeatPlayer>) {
        if self.old_setups.len() >= OLD_SETUPS {
            self.old_setups.pop_front();
        }
        self.old_setups.push_back(self.game.fingerprint());
        self.setup_players = players;
        self.game = game;
        // The host looks at the new setup before starting it.
        self.launch = false;
        self.call_off();
        self.recorder = None;
        self.lockstep = Lockstep::default();
        self.history.clear();
        self.history_bytes = 0;
        self.snapshot_cache = [None, None];
        self.setup_generation += 1;
        for seat in self.seats.iter_mut() {
            if seat.connected {
                seat.ready = false;
            }
            // The setup changed: everyone looks again before saying ready.
            seat.lobby_ready = false;
        }
        self.record_event(LanEvent::SetupChanged);
        let hash = self.game.fingerprint();
        // Seats can move when others open or close, so each guest is told
        // which one is theirs.
        for i in 0..self.peers.len() {
            if self.peers[i].joined() && !self.peers[i].closing {
                let player = self.peers[i].player.unwrap_or(0);
                self.queue(i, json!({"type":"setup","map":self.map_id,"player":player,"players":players_json(&self.setup_players),"rules":self.rules.json(),"ai":ai_json(&self.ai_list()),"setup_hash":hash}));
            }
        }
        self.broadcast(json!({"type":"replay-end","tick":0,"hash":hash}));
        self.send_roster();
    }

    /// Replace the map and the seats before the start. Each new seat names
    /// the old seat it continues (`None`: a new one); the host stays seat 0
    /// and everyone connected must keep a seat. Nothing changes on an error.
    fn arrange(&mut self, map: &str, new: Vec<(Option<usize>, SeatSetup)>) -> Result<(), String> {
        if self.started || self.game.tick > 0 {
            return Err("the match has already started".into());
        }
        if !(2..=MAX_PLAYERS).contains(&new.len()) {
            return Err("a match needs at least two seats".into());
        }
        let (from, mut setups): (Vec<Option<usize>>, Vec<SeatSetup>) = new.into_iter().unzip();
        if from[0] != Some(0) {
            return Err("seat 0 is the host".into());
        }
        if (1..self.seats.len()).any(|i| self.seats[i].connected && !from.contains(&Some(i))) {
            return Err("a player is in that seat".into());
        }
        for (i, s) in setups.iter_mut().enumerate() {
            if s.team >= NO_TEAM {
                s.team = NO_TEAM + i as u8;
            }
        }
        let (game, players) = self.build(map, &setups)?;
        let now = Instant::now();
        let mut old: Vec<Option<Seat>> = std::mem::take(&mut self.seats).into_iter().map(Some).collect();
        self.seats = from
            .iter()
            .zip(&setups)
            .map(|(o, s)| {
                let mut seat = o.and_then(|o| old.get_mut(o)?.take()).unwrap_or_else(|| Seat::open(now));
                seat.ai = s.ai.map(|level| (0, level.min(3)));
                seat
            })
            .collect();
        let colors: Vec<Option<u8>> = from.iter().zip(&setups).map(|(o, s)| o.map_or(s.color, |o| self.colors.get(o).copied())).collect();
        self.colors = assign_colors(&colors);
        self.next_sequence = from.iter().map(|o| o.and_then(|o| self.next_sequence.get(o).copied()).unwrap_or(0)).collect();
        for p in &mut self.peers {
            p.player = p.player.and_then(|i| from.iter().position(|o| *o == Some(i)));
        }
        if self.map_id != map {
            map.clone_into(&mut self.map_id);
            // Tell the match service about it at once.
            self.last_directory_publish = None;
        }
        self.setups = setups;
        self.install(game, players);
        Ok(())
    }

    /// A fresh seat on `start` of `map`, with a rolled faction.
    fn new_seat(&self, map: &str, start: u8, ai: Option<u8>) -> SeatSetup {
        let salt = (self.setup_generation as u32).wrapping_add(17);
        let faction = Faction::PLAYABLE[seat_roll(self.seed, usize::from(start), salt, Faction::PLAYABLE.len())];
        let team = crate::data::GameCatalog::embedded()
            .map(map)
            .and_then(|d| d["teams"][usize::from(start)].as_u64())
            .and_then(|t| u8::try_from(t).ok())
            .filter(|t| *t > 0)
            .unwrap_or(NO_TEAM);
        SeatSetup { faction, general: None, team, credits: self.setups[0].credits, ai, start: Some(start), color: None }
    }

    /// Is a person in this seat? (The host always is.)
    fn person_in(&self, seat: usize) -> bool {
        seat == 0 || (self.seats[seat].connected && self.seats[seat].ai.is_none())
    }

    /// Play on another map. People keep their seats, then computer players
    /// while there is room; each keeps its start if the map has it. Starts
    /// left over are open.
    pub fn set_map(&mut self, map: &str) -> Result<(), String> {
        if map == self.map_id {
            return Ok(());
        }
        let count = crate::data::GameCatalog::embedded().map_layout(map).ok_or("no such map")?.starts.len().min(MAX_PLAYERS);
        let people = (0..self.setups.len()).filter(|&i| self.person_in(i)).count();
        if people > count {
            return Err(format!("That map has {count} starts, and {people} players are here."));
        }
        let mut keep: Vec<usize> = (0..self.setups.len()).filter(|&i| self.person_in(i)).collect();
        keep.extend((0..self.setups.len()).filter(|&i| !self.person_in(i) && self.setups[i].ai.is_some()));
        keep.truncate(count);
        let mut free: std::collections::BTreeSet<u8> = (0..count as u8).collect();
        // Starts the new map also has first, then the free ones in order.
        let mut starts: Vec<Option<u8>> = keep.iter().map(|&i| self.setups[i].start.filter(|s| free.remove(s))).collect();
        for s in starts.iter_mut().filter(|s| s.is_none()) {
            *s = free.pop_first();
        }
        let mut seats: Vec<(Option<usize>, SeatSetup)> =
            keep.iter().zip(starts).map(|(&i, start)| (Some(i), SeatSetup { start, ..self.setups[i].clone() })).collect();
        seats.extend(free.into_iter().map(|start| (None, self.new_seat(map, start, None))));
        // A map made for teams puts everyone on their start's side.
        if let Some(teams) = crate::data::GameCatalog::embedded().map(map).and_then(|d| d["teams"].as_array()) {
            for (_, s) in &mut seats {
                let side = s.start.and_then(|k| teams.get(usize::from(k))?.as_u64());
                s.team = side.and_then(|t| u8::try_from(t).ok()).filter(|t| *t > 0).unwrap_or(NO_TEAM);
            }
        }
        self.arrange(map, seats)
    }

    /// Open a map start (0-based) to a person, give it to the computer, or
    /// close it. A start with a person on it is refused.
    pub fn set_start_kind(&mut self, start: u8, kind: StartKind) -> Result<(), String> {
        if usize::from(start) >= self.start_count() {
            return Err("no such start".into());
        }
        let ai = match kind {
            StartKind::Ai(level) => Some(level.min(3)),
            StartKind::Open | StartKind::Closed => None,
        };
        let at = self.setups.iter().position(|s| s.start == Some(start));
        if at.is_some_and(|i| self.person_in(i)) {
            return Err("a player is on that start".into());
        }
        let mut seats: Vec<(Option<usize>, SeatSetup)> = self.setups.iter().cloned().enumerate().map(|(i, s)| (Some(i), s)).collect();
        match (at, kind) {
            (None, StartKind::Closed) => return Ok(()),
            (Some(i), StartKind::Closed) => {
                seats.remove(i);
            }
            (Some(i), _) if seats[i].1.ai == ai => return Ok(()),
            (Some(i), _) => seats[i].1.ai = ai,
            (None, _) => seats.push((None, self.new_seat(&self.map_id, start, ai))),
        }
        let map = self.map_id.clone();
        self.arrange(&map, seats)
    }

    /// Give every open seat to a computer player, or close them all.
    pub fn fill_open_seats(&mut self, ai: Option<u8>) -> Result<(), String> {
        let seats = (0..self.setups.len())
            .filter_map(|i| {
                let mut s = self.setups[i].clone();
                if !self.person_in(i) && s.ai.is_none() {
                    s.ai = Some(ai?);
                }
                Some((Some(i), s))
            })
            .collect();
        let map = self.map_id.clone();
        self.arrange(&map, seats)
    }

    /// Everyone's starting cash.
    pub fn set_credits(&mut self, credits: i32) -> Result<(), String> {
        if self.started || self.game.tick > 0 {
            return Err("the match has already started".into());
        }
        if self.setups.iter().all(|s| s.credits == credits) {
            return Ok(());
        }
        for s in &mut self.setups {
            s.credits = credits;
        }
        self.rebuild()
    }

    /// Seats still waiting for a person.
    pub fn open_seats(&self) -> usize {
        (0..self.seats.len()).filter(|&i| !self.person_in(i) && self.seats[i].ai.is_none()).count()
    }

    /// Why [`Self::start_lobby`] would refuse now, in the player's words.
    pub fn start_problem(&self) -> Option<&'static str> {
        let filled: Vec<usize> = (0..self.seats.len()).filter(|&i| self.person_in(i) || self.seats[i].ai.is_some()).collect();
        if filled.len() < 2 {
            return Some("Waiting for a player to join. You can also add an AI.");
        }
        if filled.iter().all(|&i| self.setups[i].team == self.setups[0].team) {
            return Some("Everyone is on the same team.");
        }
        if (1..self.seats.len()).any(|i| self.seats[i].connected && !self.seats[i].lobby_ready) {
            return Some("Waiting for everyone to press Ready…");
        }
        None
    }

    /// Start with whoever is here: seats nobody took are left out.
    pub fn start_lobby(&mut self) -> Result<(), String> {
        if let Some(why) = self.start_problem() {
            return Err(why.into());
        }
        if self.open_seats() > 0 {
            self.fill_open_seats(None)?;
        }
        self.launch = true;
        Ok(())
    }

    /// The host pressed start, and the last guests are getting in sync.
    pub fn is_launching(&self) -> bool {
        self.launch && !self.started
    }

    /// A guest's own pick in the lobby ("random" is resolved here so every
    /// peer gets the same answer).
    fn handle_pick(&mut self, index: usize, player: usize, value: &Value) {
        if self.started || self.game.tick > 0 {
            self.queue(index, json!({"type":"error","reason":"match-started","recoverable":true}));
            return;
        }
        let tokens = &mut self.peers[index].tokens;
        if *tokens < 1.0 {
            self.queue(index, json!({"type":"error","reason":"rate-limited","recoverable":true}));
            return;
        }
        *tokens -= 1.0;
        let salt = self.setup_generation as u32;
        let faction = match value["faction"].as_str() {
            Some("random") | None => {
                Faction::PLAYABLE[seat_roll(self.seed, player, salt, Faction::PLAYABLE.len())]
            }
            Some(key) => match Faction::from_key(key) {
                Some(f) => f,
                None => {
                    self.queue(index, json!({"type":"error","reason":"invalid-pick","recoverable":true}));
                    return;
                }
            },
        };
        let gens = Game::generals_of(faction);
        let general = match value["general"].as_str() {
            Some(g) if gens.iter().any(|x| x == g) => Some(g.to_owned()),
            Some("random") if !gens.is_empty() => Some(gens[seat_roll(self.seed, player, salt ^ 0x5a5a, gens.len())].clone()),
            _ => None,
        };
        let team = self.setups[player].team;
        if let Err(reason) = self.configure_seat(player, faction, general, team) {
            self.queue(index, json!({"type":"error","reason":reason,"recoverable":true}));
        }
    }

    /// How long a dropped player's seat is held before a computer opponent
    /// takes it over (default [`SEAT_RESERVATION`]).
    pub fn set_seat_hold(&mut self, hold: Duration) {
        self.seat_hold = hold;
    }
    pub fn join_code(&self) -> &str {
        &self.code
    }
    /// True while the match clock runs.
    pub fn is_started(&self) -> bool {
        self.running
    }
    /// Time from one tick to the next. When someone's machine cannot keep up
    /// it grows a little, for everyone, instead of leaving them ever further
    /// behind.
    pub fn tick_length(&self) -> Duration {
        tick_length(self.slow)
    }
    /// Percent the match runs slower for a guest who cannot keep up.
    pub fn slowed(&self) -> u32 {
        self.slow
    }
    /// Once a second: find the pace the slowest guest can keep.
    fn ease(&mut self) {
        let worst = self
            .peers
            .iter()
            .filter(|p| !p.closing && p.player.is_some_and(|i| self.seats[i].ready))
            // Who catches up needs no help.
            .filter(|p| p.behind.0 + 4 > p.behind.1)
            .map(|p| p.behind.0)
            .max()
            .unwrap_or(0);
        self.slow = match worst.saturating_sub(EASE_AFTER) {
            0 => self.slow.saturating_sub(2),
            over => (self.slow + 2 + (over / 6).min(8) as u32).min(EASE_MOST),
        };
    }
    /// True once the match has started, paused or not.
    pub fn has_started(&self) -> bool {
        self.started
    }
    pub fn connected_players(&self) -> usize {
        self.peers
            .iter()
            .filter(|peer| peer.player.is_some())
            .count()
            + 1
    }
    /// Seats for people (the host included), not computer seats.
    pub fn player_capacity(&self) -> usize {
        self.setups.iter().filter(|s| s.ai.is_none()).count()
    }
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }
    pub fn drain_events(&mut self) -> Vec<LanEvent> {
        self.events.drain(..).collect()
    }
    /// Seats played by a computer opponent after their player left.
    /// The match recorded so far (from the first tick that ran).
    pub fn recording(&self) -> Option<&Recorder> {
        self.recorder.as_ref()
    }
    pub fn ai_seats(&self) -> Vec<usize> {
        self.ai_list().into_iter().map(|(p, _, _)| p).collect()
    }
    /// Players the match is waiting for, with how long their seat is held.
    pub fn waiting_for(&self) -> Vec<(usize, Duration)> {
        let now = Instant::now();
        self.seats
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(i, _)| self.blocks(*i))
            .map(|(i, s)| (i, s.reserved_until.saturating_duration_since(now)))
            .collect()
    }
    /// This game's room code on the match service, like `K7QM-2XPA`.
    pub fn room(&self) -> String {
        format!("{}-{}", &self.room[..4], &self.room[4..])
    }
    /// The match service this game is registered on, if any.
    pub fn match_service(&self) -> Option<SocketAddr> {
        self.directory
    }
    /// Our address as the match service sees it, once it has answered.
    pub fn public_address(&self) -> Option<SocketAddr> {
        self.public_address
    }
    /// Ask the home router to forward our TCP port (UPnP / NAT-PMP / PCP)
    /// for as long as the game is open. Guests then connect directly.
    pub fn open_router_port(&mut self) {
        if self.portmap.is_none() {
            self.portmap = Some(crate::portmap::PortMapper::start(self.tcp_port));
        }
    }
    /// Let guests on the internet join with the [`invite`](Self::invite)
    /// and no match service: they trade addresses with us on public
    /// message boards and punch through both routers. Also learns our
    /// public address (for the router port in the invite, see
    /// [`open_router_port`](Self::open_router_port)).
    pub fn open_internet(&mut self) {
        if let Some(old) = self.signal_stop.take() {
            old.store(true, Ordering::Relaxed);
        }
        if !crate::signal::enabled() {
            return;
        }
        let stop = Arc::new(AtomicBool::new(false));
        crate::signal::serve(
            crate::signal::Rendezvous::new(&self.room, &self.code),
            self.traversal_tx.clone(),
            stop.clone(),
        );
        self.signal_stop = Some(stop);
        let public = self.public_ip.clone();
        thread::spawn(move || {
            if let Ok(s) = UdpSocket::bind(("0.0.0.0", 0)) {
                if let Some(a) = crate::signal::reflexive(&s, Duration::from_secs(3)) {
                    *public.lock().unwrap_or_else(|e| e.into_inner()) = Some(a.ip());
                }
            }
        });
    }

    /// The line guests paste to join: works on this network, and over the
    /// internet with no server (and through [`invite_service`]
    /// (Self::invite_service), the match service as typed, when set).
    pub fn invite(&self) -> crate::traversal::Invite {
        let service = self.invite_service.as_deref();
        let mut addresses = Vec::new();
        if let Some(ip) = crate::portmap::local_ipv4() {
            addresses.push(SocketAddr::from((ip, self.tcp_port)));
        }
        if let Some(crate::portmap::MapState::Mapped { external_ip, external_port, double_nat: false, .. }) = self.router_port() {
            let ip = external_ip
                .map(IpAddr::V4)
                .or(*self.public_ip.lock().unwrap_or_else(|e| e.into_inner()))
                .or(self.public_address.map(|a| a.ip()));
            if let Some(ip) = ip {
                let a = SocketAddr::new(ip, external_port);
                if !addresses.contains(&a) {
                    addresses.push(a);
                }
            }
        }
        crate::traversal::Invite {
            room: self.room.clone(),
            code: self.code.clone(),
            addresses,
            service: service.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()),
        }
    }
    /// Our public address as a STUN server saw it (no-server internet play).
    pub fn public_ip(&self) -> Option<IpAddr> {
        *self.public_ip.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn router_port(&self) -> Option<crate::portmap::MapState> {
        self.portmap.as_ref().map(|m| m.state())
    }
    /// Register on the match service (and list the game there if
    /// [`listed`](Self::listed)). Guests on the internet can then join with
    /// the [`room`](Self::room) and join code, through NATs and firewalls.
    pub fn publish_to_directory(&mut self, address: SocketAddr) -> io::Result<()> {
        self.directory = Some(address);
        self.publish_directory()
    }

    fn ai_list(&self) -> Vec<(usize, u64, u8)> {
        self.seats
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.ai.map(|(t, l)| (i, t, l)))
            .collect()
    }

    /// Does this seat hold the clock?
    fn blocks(&self, seat: usize) -> bool {
        let s = &self.seats[seat];
        if s.connected && s.ready {
            return false;
        }
        if s.ai.is_some() && !s.connected {
            return false;
        }
        if !self.started {
            return true;
        }
        if s.ai.is_some() && !s.connected {
            return false;
        }
        // A beaten player who dropped out is not waited for.
        !(self.game.over || (!s.connected && self.game.players[seat].defeated))
    }

    /// Accept new peers, answer discovery probes, validate commands and queue
    /// writes. Call this frequently from the host event loop.
    pub fn poll(&mut self) {
        // A router mapping that just came up is worth telling guests at once.
        let ext = self.portmap.as_ref().and_then(|m| m.state().public_port()).unwrap_or(0);
        let mapping_changed = ext != self.advertised_ext_port;
        if self.directory.is_some()
            && (mapping_changed
                || self
                    .last_directory_publish
                    .is_none_or(|t| t.elapsed() >= Duration::from_secs(10)))
        {
            if let Err(error) = self.publish_directory() {
                self.record_event(LanEvent::Disconnected(format!(
                    "directory publish failed: {error}"
                )));
            }
        }
        self.poll_directory();
        self.answer_discovery();
        self.accept_peers();
        let mut dropped = Vec::new();
        for i in 0..self.peers.len() {
            for _ in 0..MAX_MESSAGES_PER_POLL {
                if self.peers[i].closing {
                    break;
                }
                match self.peers[i].link.recv() {
                    None => break,
                    Some(Wire::Line(line, _)) => self.handle_message(i, &line),
                    Some(Wire::Closed(reason)) => {
                        if self.peers[i].player.is_some() {
                            self.record_event(LanEvent::Disconnected(format!("peer: {reason}")));
                        }
                        if self.peers[i].watching {
                            let name = self.peers[i].name.clone();
                            self.record_event(LanEvent::ObserverLeft { name });
                        }
                        self.peers[i].link.kill();
                        self.peers[i].closing = true;
                    }
                }
            }
            let peer = &self.peers[i];
            if !peer.joined() && peer.joined.elapsed() > HELLO_TIMEOUT {
                self.peers[i].closing = true;
            }
            if self.peers[i].joined()
                && !self.peers[i].closing
                && self.peers[i].last_heartbeat.elapsed() >= HEARTBEAT
            {
                let inputs: Vec<u32> = self.game.players.iter().map(|p| p.inputs).collect();
                // While the match runs its ticks carry the checksums.
                let hash = (!self.running).then(|| self.game.fingerprint());
                self.queue(i, json!({"type":"heartbeat","tick":self.game.tick,"hash":hash,"inputs":inputs}));
                self.peers[i].last_heartbeat = Instant::now();
            }
            if self.peers[i].closing {
                dropped.push(i);
            }
        }
        for index in dropped.into_iter().rev() {
            self.remove_peer(index);
        }
        self.expire_seats();
    }

    fn publish_directory(&mut self) -> io::Result<()> {
        let Some(directory) = self.directory else {
            return Ok(());
        };
        let local: Vec<String> = crate::portmap::local_ipv4()
            .map(|ip| SocketAddr::from((ip, self.tcp_port)).to_string())
            .into_iter()
            .collect();
        let ext_port = self.portmap.as_ref().and_then(|m| m.state().public_port()).unwrap_or(0);
        self.advertised_ext_port = ext_port;
        let message = json!({
            "type":"publish", "protocol":LAN_PROTOCOL, "name":self.lobby,
            "map":self.map_id, "players":self.connected_players(), "capacity":self.player_capacity(),
            "started":self.started, "tcp_port":self.tcp_port, "token":self.directory_token,
            "room":self.room, "listed":self.listed, "local":local, "ext_port":ext_port,
        });
        self.last_directory_publish = Some(Instant::now());
        if self.directory_socket.is_none() {
            let socket = UdpSocket::bind(("0.0.0.0", 0))?;
            socket.set_nonblocking(true)?;
            self.directory_socket = Some(socket);
        }
        let socket = self.directory_socket.as_ref().expect("bound above");
        socket
            .send_to(message.to_string().as_bytes(), directory)
            .map(|_| ())
    }

    /// Read the directory's answers: a challenge carries the token that
    /// proves we receive at our address (publish again with it at once); a
    /// guest notice starts hole punching and a relay leg for that guest.
    fn poll_directory(&mut self) {
        let (Some(socket), Some(directory)) = (&self.directory_socket, self.directory) else {
            return;
        };
        let mut buf = [0u8; 2048];
        let mut token = None;
        let mut republish = false;
        let mut reopen = false;
        let mut guests = Vec::new();
        for _ in 0..32 {
            match socket.recv_from(&mut buf) {
                Ok((n, from)) if from == directory => {
                    let Ok(msg) = serde_json::from_slice::<Value>(&buf[..n]) else {
                        continue;
                    };
                    match msg["type"].as_str() {
                        Some("challenge") => {
                            if let Some(t) = msg["token"].as_str().filter(|t| t.len() <= 64) {
                                token = Some(t.to_owned());
                            }
                        }
                        Some("listed") => {
                            self.public_address = msg["public"].as_str().and_then(|s| s.parse().ok());
                        }
                        Some("room-taken") => {
                            self.room = make_room();
                            republish = true;
                            reopen = self.signal_stop.is_some();
                        }
                        Some("guest") => {
                            let ticket = msg["ticket"].as_str().unwrap_or("");
                            let ip = msg["ip"].as_str().and_then(|s| s.parse::<IpAddr>().ok());
                            let relay = msg["relay"].as_u64().and_then(|p| u16::try_from(p).ok()).unwrap_or(0);
                            if let (false, Some(ip)) = (ticket.is_empty() || ticket.len() > 64, ip) {
                                guests.push((ticket.to_owned(), ip, relay));
                            }
                        }
                        _ => {}
                    }
                }
                Ok(_) => continue,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(_) => continue,
            }
        }
        for (ticket, ip, relay) in guests {
            while self.introductions.front().is_some_and(|t| t.elapsed() > Duration::from_secs(60)) {
                self.introductions.pop_front();
            }
            // Same budget as the service gives a room; helper threads end on
            // their own within half a minute.
            if self.introductions.len() >= 30 {
                continue;
            }
            self.introductions.push_back(Instant::now());
            traversal::answer_guest(directory, ticket, ip, relay, self.traversal_tx.clone(), self.traversal_stop.clone());
        }
        if let Some(token) = token {
            if token != self.directory_token {
                self.directory_token = token;
                republish = true;
            }
        }
        if republish {
            let _ = self.publish_directory();
        }
        if reopen {
            self.open_internet();
        }
    }

    pub fn submit_local(&mut self, command: Command) -> Result<u64, GameError> {
        if command.is_debug() || (self.started && !self.running) {
            return Err(GameError::InvalidCommand);
        }
        let tick = self.game.tick.saturating_add(2);
        let mut probe = self.game.clone();
        probe.command(0, command.clone())?;
        let frame = CommandFrame {
            tick,
            player: 0,
            sequence: self.next_sequence[0],
            command,
        };
        let size = frame_size(&frame);
        if size > MAX_FRAME
            || (!self.started && self.history_bytes.saturating_add(size) > MAX_LOBBY_HISTORY_BYTES)
        {
            return Err(GameError::InvalidCommand);
        }
        self.lockstep.submit(self.game.tick, frame.clone())?;
        self.next_sequence[0] = frame
            .sequence
            .checked_add(1)
            .ok_or(GameError::InvalidCommand)?;
        self.accept(frame, size);
        Ok(tick)
    }

    /// Record and announce a validated frame.
    fn accept(&mut self, frame: CommandFrame, size: usize) {
        if !self.started {
            self.history.push(frame.clone());
            self.history_bytes += size;
        }
        self.record_event(LanEvent::CommandAccepted {
            player: frame.player,
            tick: frame.tick,
            sequence: frame.sequence,
        });
        self.broadcast(frame_value(&frame));
    }

    /// Advance one fixed simulation tick, then announce it (and now and then
    /// the authoritative checksum). The host and clients must call this on the same 30 Hz clock.
    pub fn step(&mut self) {
        self.poll();
        if !self.started && self.manual_start && !self.launch {
            self.running = false;
            return;
        }
        let waiting: Vec<usize> = (1..self.seats.len()).filter(|&i| self.blocks(i)).collect();
        if !waiting.is_empty() {
            self.running = false;
            if self.started && self.paused.is_none() {
                let reason = if self.seats.iter().any(|s| s.connected && !s.ready) {
                    "syncing-player"
                } else {
                    "waiting-for-player"
                };
                self.paused = Some(reason.into());
                self.broadcast(json!({"type":"pause","tick":self.game.tick,"hash":self.game.fingerprint(),"reason":reason,"players":waiting}));
            }
            return;
        }
        if !self.started && !self.opening_wait.is_zero() {
            if self.opening.is_none() {
                self.opening = Some(Instant::now() + self.opening_wait);
                self.broadcast(json!({"type":"opening","ms":self.opening_wait.as_millis() as u64}));
            }
            if self.opening.is_some_and(|at| Instant::now() < at) {
                return;
            }
        }
        if !self.running {
            if self.started && self.paused.is_some() {
                self.record_event(LanEvent::Resumed);
            }
            self.broadcast(
                json!({"type":"start","tick":self.game.tick,"hash":self.game.fingerprint()}),
            );
            if !self.started {
                // Players who join from here on get a snapshot instead.
                self.history = Vec::new();
                self.history_bytes = 0;
            }
            self.started = true;
            self.running = true;
            self.paused = None;
        }
        let ai = self.ai_list();
        advance(&mut self.game, &mut self.lockstep, &ai, &mut self.recorder);
        let tick = self.game.tick;
        if self.eases && tick.is_multiple_of(u64::from(crate::sim::TICKS_PER_SECOND)) {
            self.ease();
        }
        let mut state = json!({"type":"state","tick":tick});
        if tick.is_multiple_of(CHECK_EVERY) || self.game.over {
            state["hash"] = self.game.fingerprint().into();
        }
        if self.slow > 0 {
            state["slow"] = self.slow.into();
        }
        self.broadcast(state);
    }

    fn answer_discovery(&mut self) {
        let Some(discovery) = &self.discovery else {
            return;
        };
        let mut buf = [0u8; 1024];
        let mut replies = Vec::new();
        for _ in 0..64 {
            match discovery.recv_from(&mut buf) {
                Ok((n, addr)) => {
                    let Ok(msg) = serde_json::from_slice::<Value>(&buf[..n]) else {
                        continue;
                    };
                    // Only this network may browse: never answer (or hand the
                    // join code to) an address from the internet.
                    if msg["type"] == "discover"
                        && msg["protocol"].as_u64() == Some(u64::from(LAN_PROTOCOL))
                        && is_local(addr.ip())
                    {
                        replies.push(addr);
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                // Windows reports an ICMP "port unreachable" from an earlier
                // reply as an error on the next receive; it is harmless.
                Err(_) => continue,
            }
        }
        if replies.is_empty() {
            return;
        }
        let value = json!({"type":"advert","protocol":LAN_PROTOCOL,"name":self.lobby,"map":self.map_id,"players":self.connected_players(),"capacity":self.player_capacity(),"started":self.started,"tcp_port":self.tcp_port,"code":if self.advertise_code { self.code.as_str() } else { "" }}).to_string();
        for addr in replies {
            let _ = discovery.send_to(value.as_bytes(), addr);
        }
    }

    fn accept_peers(&mut self) {
        let mut fresh: Vec<(Conn, IpAddr)> = Vec::new();
        loop {
            match self.listener.accept() {
                Ok((stream, address)) => fresh.push((Conn::Tcp(stream), address.ip())),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => {
                    self.record_event(LanEvent::Disconnected(format!("TCP accept: {error}")));
                    break;
                }
            }
        }
        // Hole-punched and relayed guests (see `traversal`).
        while let Ok(item) = self.traversal_rx.try_recv() {
            fresh.push(item);
        }
        for (stream, ip) in fresh {
            // Sockets that have not joined yet get their own small
            // allowance (and a smaller one per address), so strangers
            // can't fill the host and lock out players coming back.
            let unjoined = self.peers.iter().filter(|p| !p.joined());
            let (all, same) = unjoined.fold((0, 0), |(a, s), p| (a + 1, s + usize::from(p.ip == ip)));
            if self.peers.len() >= MAX_PENDING_PEERS
                || all >= MAX_UNJOINED
                || same >= MAX_UNJOINED_PER_IP
            {
                let _ = stream.shutdown(Shutdown::Both);
                continue;
            }
            let Ok(link) = Link::spawn(stream) else {
                continue;
            };
            let now = Instant::now();
            self.peers.push(Peer {
                link,
                ip,
                player: None,
                name: String::new(),
                joined: now,
                last_heartbeat: now,
                closing: false,
                tokens: COMMAND_BURST,
                refilled: now,
                watching: false,
                packed: false,
                talk: Talk::new(HOST_TALK_BURST),
                last_resync: None,
                behind: (0, 0),
            });
        }
    }

    fn handle_message(&mut self, index: usize, bytes: &[u8]) {
        let Ok(value) = serde_json::from_slice::<Value>(bytes) else {
            self.queue(
                index,
                json!({"type":"error","reason":"invalid-json","recoverable":true}),
            );
            return;
        };
        if self.peers[index].watching {
            self.handle_watcher(index, &value);
            return;
        }
        let Some(player) = self.peers[index].player else {
            self.handle_hello(index, &value);
            return;
        };
        if value["protocol"].as_u64() != Some(u64::from(LAN_PROTOCOL)) {
            self.queue(index, json!({"type":"error","reason":"protocol-mismatch"}));
            self.peers[index].closing = true;
            return;
        }
        match value["type"].as_str() {
            Some("ping") => {
                note_inputs(&mut self.game, player, &value["inputs"]);
                if let Some(at) = value["tick"].as_u64() {
                    let p = &mut self.peers[index];
                    p.behind = (self.game.tick.saturating_sub(at), p.behind.0);
                }
                self.queue(index, json!({"type":"pong","tick":self.game.tick,"t":value["t"]}));
            }
            Some("command") => self.handle_command(index, player, &value),
            Some("pick") => self.handle_pick(index, player, &value),
            Some("chat") => {
                if self.peers[index].talk.spend() {
                    let name = self.peers[index].name.clone();
                    self.relay_chat(Some(player), &name, value["allies"] == true, value["text"].as_str().unwrap_or(""));
                }
            }
            Some("map-ping") => {
                let at = |k: &str| value[k].as_i64().and_then(|n| i32::try_from(n).ok());
                if let (Some(x), Some(z), true) = (at("x"), at("z"), self.peers[index].talk.spend()) {
                    self.relay_ping(player, x, z);
                }
            }
            Some("lobby-ready") => {
                if !self.started {
                    let ready = value["ready"].as_bool().unwrap_or(false);
                    if self.seats[player].lobby_ready != ready {
                        self.seats[player].lobby_ready = ready;
                        self.send_roster();
                    }
                }
            }
            Some("pick-color") => {
                let tokens = &mut self.peers[index].tokens;
                if *tokens < 1.0 {
                    self.queue(index, json!({"type":"error","reason":"rate-limited","recoverable":true}));
                    return;
                }
                *tokens -= 1.0;
                let color = value["color"].as_u64().and_then(|n| u8::try_from(n).ok());
                let result = match color {
                    Some(color) => self.set_seat_color(player, color, Some(player)),
                    None => Err("invalid color".into()),
                };
                if let Err(reason) = result {
                    self.queue(index, json!({"type":"error","reason":reason,"recoverable":true}));
                }
            }
            Some("pick-name") => {
                if !self.spend_token(index) {
                    self.queue(index, json!({"type":"error","reason":"rate-limited","recoverable":true}));
                    return;
                }
                if !self.started {
                    self.peers[index].name = clean_name(value["name"].as_str().unwrap_or(""));
                    self.send_roster();
                }
            }
            Some("pick-start") => {
                let tokens = &mut self.peers[index].tokens;
                if *tokens < 1.0 {
                    self.queue(index, json!({"type":"error","reason":"rate-limited","recoverable":true}));
                    return;
                }
                *tokens -= 1.0;
                let start = value["start"].as_u64().and_then(|n| u8::try_from(n).ok());
                let result = match start {
                    Some(start) => self.set_seat_start(player, start, Some(player)),
                    None => Err("invalid start".into()),
                };
                if let Err(reason) = result {
                    self.queue(index, json!({"type":"error","reason":reason,"recoverable":true}));
                }
            }
            Some("ready") => {
                // A seat that is already in sync has nothing to confirm; a
                // repeated or stale "ready" must not pause the match.
                if self.seats[player].ready {
                    return;
                }
                let tick = value["tick"].as_u64().unwrap_or(u64::MAX);
                let hash = value["hash"].as_u64().unwrap_or(0);
                if tick == self.game.tick && hash == self.game.fingerprint() {
                    self.seats[player].ready = true;
                } else if !self.started && tick == 0 && self.old_setups.contains(&hash) {
                    // They confirm a setup we have since replaced; the new
                    // one is on its way to them.
                } else {
                    self.begin_resync(index);
                }
            }
            Some("resync") => self.begin_resync(index),
            Some("leave") => {
                self.peers[index].player = None;
                self.peers[index].closing = true;
                self.release_seat(player, true);
            }
            _ => self.queue(
                index,
                json!({"type":"error","reason":"unknown-message","recoverable":true}),
            ),
        }
    }

    /// Take one request from a guest's allowance; false when it is used up.
    fn spend_token(&mut self, index: usize) -> bool {
        let peer = &mut self.peers[index];
        let now = Instant::now();
        peer.tokens = (peer.tokens
            + now.duration_since(peer.refilled).as_secs_f64() * COMMAND_RATE)
            .min(COMMAND_BURST);
        peer.refilled = now;
        let ok = peer.tokens >= 1.0;
        if ok {
            peer.tokens -= 1.0;
        }
        ok
    }

    fn handle_command(&mut self, index: usize, player: usize, value: &Value) {
        let Some(command) = value.get("command").and_then(parse_command) else {
            self.queue(
                index,
                json!({"type":"error","reason":"invalid-command","recoverable":true}),
            );
            return;
        };
        let reject = |host: &mut Self, reason: &str, sequence: Value| {
            host.queue(index, json!({"type":"error","reason":reason,"sequence":sequence,"expected_sequence":host.next_sequence[player],"recoverable":true}));
        };
        if !self.spend_token(index) {
            reject(self, "rate-limited", value["sequence"].clone());
            return;
        }
        // A client runs behind the host by its network delay, so a frame
        // aimed at a tick the host has already simulated is moved to the next
        // host tick instead of being refused. The host broadcasts the frame
        // with its final tick before any client can simulate that tick, so
        // every peer applies it at the same point.
        let tick = value["tick"]
            .as_u64()
            .unwrap_or(0)
            .max(self.game.tick.saturating_add(1));
        let Some(sequence) = value["sequence"]
            .as_u64()
            .and_then(|s| u32::try_from(s).ok())
        else {
            reject(self, "invalid-command", Value::Null);
            return;
        };
        let frame = CommandFrame {
            tick,
            player,
            sequence,
            command,
        };
        let size = frame_size(&frame);
        if self.started && !self.running {
            reject(self, "paused", json!(sequence));
            return;
        }
        let mut probe = self.game.clone();
        if size > MAX_FRAME
            || (!self.started && self.history_bytes.saturating_add(size) > MAX_LOBBY_HISTORY_BYTES)
            || tick > self.game.tick.saturating_add(8)
            || probe.command(player, frame.command.clone()).is_err()
            || self.lockstep.submit(self.game.tick, frame.clone()).is_err()
        {
            reject(self, "command-rejected", json!(sequence));
            return;
        }
        self.next_sequence[player] = self.next_sequence[player].max(sequence.saturating_add(1));
        self.accept(frame, size);
    }

    fn roster(&self) -> Vec<Value> {
        std::iter::once(json!({"player":0,"name":self.host_name,"ready":true}))
            .chain(
                self.peers
                    .iter()
                    .filter_map(|p| p.player.map(|i| json!({"player":i,"name":p.name,"ready":self.seats[i].lobby_ready}))),
            )
            .collect()
    }
    fn send_roster(&mut self) {
        let roster = self.roster();
        self.broadcast(json!({"type":"roster","roster":roster,"colors":self.colors}));
    }

    fn handle_hello(&mut self, index: usize, value: &Value) {
        let refuse = |host: &mut Self, reason: &str| {
            host.queue(index, json!({"type":"error","reason":reason}));
            host.peers[index].closing = true;
        };
        if value["type"] == "knock" {
            // A guest racing several addresses checks it found this game.
            let reply = json!({"type":"knock","room":self.room});
            self.queue(index, reply);
            return;
        }
        if value["type"] != "hello" || value["protocol"].as_u64() != Some(u64::from(LAN_PROTOCOL)) {
            return refuse(self, "protocol-mismatch");
        }
        self.peers[index].packed = value["packed"] == true;
        if value["code"].as_str() != Some(&self.code) {
            return refuse(self, "join-rejected");
        }
        if value["watch"].as_bool() == Some(true) {
            return self.welcome_watcher(index, value);
        }
        let now = Instant::now();
        let resume = value["resume"].as_str().unwrap_or("");
        let resumed = (!resume.is_empty())
            .then(|| {
                self.seats
                    .iter()
                    .enumerate()
                    .skip(1)
                    .find(|(_, s)| s.resume == resume && s.ai.is_none())
                    .map(|(i, _)| i)
            })
            .flatten();
        let seat = match resumed {
            Some(seat) => {
                // The old connection may not have timed out yet: the player
                // is back, so that one goes.
                if let Some(old) = self.peers.iter().position(|p| p.player == Some(seat)) {
                    self.peers[old].player = None;
                    self.peers[old].link.kill();
                    self.peers[old].closing = true;
                }
                seat
            }
            None if self.started => {
                return refuse(
                    self,
                    if resume.is_empty() {
                        "match-already-started"
                    } else {
                        "seat-expired"
                    },
                )
            }
            None => {
                let Some(seat) = (1..self.seats.len()).find(|&i| !self.seats[i].connected && self.seats[i].ai.is_none()) else {
                    return refuse(self, "lobby-full");
                };
                // A fresh player in a seat gets a fresh resume token.
                self.seats[seat].resume = make_token();
                seat
            }
        };
        let name = clean_name(value["name"].as_str().unwrap_or("Commander"));
        self.seats[seat].connected = true;
        self.seats[seat].ready = false;
        self.seats[seat].reserved_until = now + self.seat_hold;
        self.peers[index].player = Some(seat);
        self.peers[index].name = name.clone();
        let roster = self.roster();
        let players = players_json(&self.setup_players);
        // Before the start, the client checks its own fresh game against this.
        let setup_hash = (!self.started && self.game.tick == 0).then(|| self.game.fingerprint());
        self.queue(index, json!({"type":"welcome","player":seat,"resume":self.seats[seat].resume,"next_sequence":self.next_sequence[seat],"map":self.map_id,"seed":self.seed,"players":players,"tick":0,"roster":roster,"rules":self.rules.json(),"snapshot":self.started,"setup_hash":setup_hash,"ai":ai_json(&self.ai_list()),"colors":self.colors}));
        if self.started {
            // Rejoining a running match: the current state, not a replay.
            if !self.charge_recovery(index, seat) {
                return;
            }
            self.running = false;
            self.send_snapshot(index);
        } else {
            for frame in self.history.clone() {
                self.queue(index, frame_value(&frame));
            }
            self.queue(
                index,
                json!({"type":"replay-end","tick":self.game.tick,"hash":self.game.fingerprint()}),
            );
        }
        self.record_event(LanEvent::PeerJoined { player: seat, name });
        self.broadcast(json!({"type":"roster","roster":roster,"colors":self.colors}));
    }

    /// Someone who only watches: no seat, every order, and the current state
    /// if the match is already on. The match never waits for them.
    fn welcome_watcher(&mut self, index: usize, value: &Value) {
        if self.peers.iter().filter(|p| p.watching).count() >= MAX_OBSERVERS {
            self.queue(index, json!({"type":"error","reason":"observers-full"}));
            self.peers[index].closing = true;
            return;
        }
        let name = clean_name(value["name"].as_str().unwrap_or("Observer"));
        self.peers[index].watching = true;
        self.peers[index].name = name.clone();
        let roster = self.roster();
        let players = players_json(&self.setup_players);
        let setup_hash = (!self.started && self.game.tick == 0).then(|| self.game.fingerprint());
        self.queue(index, json!({"type":"welcome","observer":true,"player":0,"resume":"","next_sequence":0,"map":self.map_id,"seed":self.seed,"players":players,"tick":0,"roster":roster,"rules":self.rules.json(),"snapshot":self.started,"setup_hash":setup_hash,"ai":ai_json(&self.ai_list()),"colors":self.colors}));
        if self.started {
            self.send_watcher_state(index);
        } else {
            for frame in self.history.clone() {
                self.queue(index, frame_value(&frame));
            }
            self.queue(index, json!({"type":"replay-end","tick":self.game.tick,"hash":self.game.fingerprint()}));
        }
        self.record_event(LanEvent::ObserverJoined { name });
    }

    /// The current state for an observer, and the clock if it runs.
    fn send_watcher_state(&mut self, index: usize) {
        self.peers[index].last_resync = Some(Instant::now());
        if self.send_snapshot(index) && self.running {
            self.queue(index, json!({"type":"start","tick":self.game.tick,"hash":self.game.fingerprint()}));
        }
    }

    fn handle_watcher(&mut self, index: usize, value: &Value) {
        if value["protocol"].as_u64() != Some(u64::from(LAN_PROTOCOL)) {
            self.queue(index, json!({"type":"error","reason":"protocol-mismatch"}));
            self.peers[index].closing = true;
            return;
        }
        match value["type"].as_str() {
            Some("ping") => self.queue(index, json!({"type":"pong","tick":self.game.tick,"t":value["t"]})),
            Some("resync") => {
                if self.peers[index].last_resync.is_some_and(|t| t.elapsed() < RESYNC_COOLDOWN) {
                    self.queue(index, json!({"type":"error","reason":"resync-busy","recoverable":true}));
                } else {
                    self.send_watcher_state(index);
                }
            }
            Some("leave") => {
                self.peers[index].closing = true;
                let name = self.peers[index].name.clone();
                self.record_event(LanEvent::ObserverLeft { name });
            }
            Some("chat") => {
                if self.peers[index].talk.spend() {
                    let name = self.peers[index].name.clone();
                    self.relay_chat(None, &name, false, value["text"].as_str().unwrap_or(""));
                }
            }
            // Orders, picks and ready checks are not theirs to send.
            _ => {}
        }
    }

    /// Write to everyone, or only to your own side.
    pub fn chat(&mut self, text: &str, allies: bool) -> Result<(), String> {
        if clean_chat(text).is_none() {
            return Ok(());
        }
        if !self.talk.spend() {
            return Err(TOO_FAST.into());
        }
        let name = self.host_name.clone();
        self.relay_chat(Some(0), &name, allies, text);
        Ok(())
    }
    /// Mark a place on the map for your side.
    pub fn map_ping(&mut self, x: i32, z: i32) -> Result<(), String> {
        if !self.talk.spend() {
            return Err(TOO_FAST.into());
        }
        self.relay_ping(0, x, z);
        Ok(())
    }

    fn same_side(&self, a: usize, b: usize) -> bool {
        let team = |i: usize| self.game.players.get(i).map(|p| p.team);
        a == b || team(a).is_some() && team(a) == team(b)
    }

    /// Hand a chat line to those it is for, and only to them. Observers see
    /// the whole map, so once the match is on only observers read them.
    fn relay_chat(&mut self, from: Option<usize>, name: &str, allies: bool, text: &str) {
        let Some(text) = clean_chat(text) else { return };
        let hears = |host: &Self, seat: Option<usize>| match (from, seat) {
            (Some(a), Some(b)) => !allies || host.same_side(a, b),
            (Some(_), None) => !allies,
            (None, Some(_)) => !host.started,
            (None, None) => true,
        };
        let line = json!({"type":"chat","from":from,"name":name,"allies":allies,"text":text});
        for i in 0..self.peers.len() {
            if self.peers[i].joined() && !self.peers[i].closing && hears(self, self.peers[i].player) {
                self.queue(i, line.clone());
            }
        }
        if hears(self, Some(0)) {
            self.record_event(LanEvent::Chat { from, name: name.to_owned(), allies, text });
        }
    }

    /// Show a place to `player`'s side.
    fn relay_ping(&mut self, player: usize, x: i32, z: i32) {
        let half = self.game.half_extent_milli;
        if !self.started || x < -half || x > half || z < -half || z > half {
            return;
        }
        for i in 0..self.peers.len() {
            if !self.peers[i].closing && self.peers[i].player.is_some_and(|p| self.same_side(player, p)) {
                self.queue(i, json!({"type":"map-ping","player":player,"x":x,"z":z}));
            }
        }
        if self.same_side(player, 0) {
            self.record_event(LanEvent::MapPing { player, x, z });
        }
    }

    /// Observers watching now.
    pub fn observers(&self) -> Vec<String> {
        self.peers.iter().filter(|p| p.watching && !p.closing).map(|p| p.name.clone()).collect()
    }

    /// The serialized current state, shared by every peer that needs it now.
    fn snapshot_bytes(&mut self, packed: bool) -> Option<Arc<Vec<u8>>> {
        if let Some((tick, bytes)) = &self.snapshot_cache[usize::from(packed)] {
            if *tick == self.game.tick {
                return Some(bytes.clone());
            }
        }
        let mut copy = self.game.clone();
        copy.events.clear();
        let mut bytes = serde_json::to_vec(&copy).ok()?;
        if packed {
            bytes = pack(&bytes)?;
        }
        let bytes = Arc::new(bytes);
        self.snapshot_cache[usize::from(packed)] = Some((self.game.tick, bytes.clone()));
        Some(bytes)
    }

    fn send_snapshot(&mut self, index: usize) -> bool {
        let packed = self.peers[index].packed;
        let Some(snapshot) = self.snapshot_bytes(packed) else {
            self.queue(index, json!({"type":"error","reason":"snapshot-failed"}));
            return false;
        };
        if snapshot.len() > MAX_SNAPSHOT_BYTES {
            self.queue(index, json!({"type":"error","reason":"snapshot-too-large"}));
            return false;
        }
        let tick = self.game.tick;
        let hash = self.game.fingerprint();
        let chunks = snapshot.len().div_ceil(SNAPSHOT_CHUNK_BYTES);
        self.queue(index, json!({"type":"snapshot-begin","map":self.map_id,"seed":self.seed,"tick":tick,"hash":hash,"bytes":snapshot.len(),"chunks":chunks,"packed":packed,"ai":ai_json(&self.ai_list())}));
        for (chunk_index, chunk) in snapshot.chunks(SNAPSHOT_CHUNK_BYTES).enumerate() {
            self.queue(
                index,
                json!({"type":"snapshot-chunk","index":chunk_index,"data":base64_encode(chunk)}),
            );
        }
        self.queue(index, json!({"type":"snapshot-end"}));
        for frame in self.lockstep.queued_frames() {
            self.queue(index, frame_value(&frame));
        }
        true
    }

    /// Count a state recovery against the seat's budget. False (and the
    /// seat handed to a computer opponent) when the seat has used it up: one
    /// player must not be able to keep everyone paused.
    fn charge_recovery(&mut self, index: usize, player: usize) -> bool {
        let now = Instant::now();
        let seat = &mut self.seats[player];
        while seat
            .recoveries
            .front()
            .is_some_and(|t| now.duration_since(*t) > RESYNC_WINDOW)
        {
            seat.recoveries.pop_front();
        }
        if seat.recoveries.len() >= RESYNC_BUDGET {
            self.queue(index, json!({"type":"error","reason":"too-many-resyncs"}));
            self.peers[index].player = None;
            self.peers[index].closing = true;
            if self.started {
                self.release_seat(player, true);
            } else {
                self.release_seat(player, false);
            }
            return false;
        }
        seat.recoveries.push_back(now);
        true
    }

    /// Send the current state to the one player who needs it. The match
    /// waits for them (everyone else stays in sync and is only told why).
    fn begin_resync(&mut self, requester: usize) {
        let Some(player) = self.peers[requester].player else {
            return;
        };
        if self.seats[player]
            .recoveries
            .back()
            .is_some_and(|t| t.elapsed() < RESYNC_COOLDOWN)
        {
            self.queue(
                requester,
                json!({"type":"error","reason":"resync-busy","recoverable":true}),
            );
            return;
        }
        if !self.charge_recovery(requester, player) {
            return;
        }
        self.running = false;
        self.seats[player].ready = false;
        let tick = self.game.tick;
        let hash = self.game.fingerprint();
        self.queue(
            requester,
            json!({"type":"pause","tick":tick,"hash":hash,"reason":"state-recovery"}),
        );
        if self.started {
            let waiting: Vec<usize> = (1..self.seats.len()).filter(|&i| self.blocks(i)).collect();
            self.paused = Some("syncing-player".into());
            let line = encode(json!({"type":"pause","tick":tick,"hash":hash,"reason":"syncing-player","players":waiting}));
            for (i, p) in self.peers.iter_mut().enumerate() {
                if i != requester && p.joined() && !p.closing && !p.link.send(line.clone()) {
                    p.link.kill();
                    p.closing = true;
                }
            }
        }
        self.send_snapshot(requester);
        self.record_event(LanEvent::Resyncing);
    }

    /// A player left: hold the seat for a reconnect, free it in the lobby, or
    /// (once `abandon`ed in a started match) hand it to a computer opponent.
    fn release_seat(&mut self, player: usize, abandon: bool) {
        let hold = self.seat_hold;
        let seat = &mut self.seats[player];
        seat.connected = false;
        seat.ready = false;
        seat.lobby_ready = false;
        if !self.started {
            // Don't start on whoever joins next.
            self.launch = false;
        }
        let now = Instant::now();
        seat.reserved_until = if self.started { now + hold } else { now };
        if !self.started {
            self.call_off();
        }
        let takeover = self.started && abandon;
        self.record_event(LanEvent::PeerLeft {
            player,
            resumable: !takeover,
        });
        self.broadcast(json!({"type":"peer-left","player":player,"resume-seconds":if takeover { 0 } else { hold.as_secs().max(1) }}));
        let roster = self.roster();
        self.broadcast(json!({"type":"roster","roster":roster,"colors":self.colors}));
        if takeover {
            self.hand_to_ai(player);
        }
    }

    fn hand_to_ai(&mut self, player: usize) {
        let seat = &mut self.seats[player];
        if seat.ai.is_some() {
            return;
        }
        seat.resume.clear();
        // The host has not simulated this tick yet and no client is ahead of
        // the host, so every peer starts the computer player at the same tick.
        let tick = self.game.tick;
        seat.ai = Some((tick, TAKEOVER_LEVEL));
        self.record_event(LanEvent::SeatToAi { player });
        self.broadcast(
            json!({"type":"ai-seat","player":player,"tick":tick,"level":TAKEOVER_LEVEL}),
        );
    }

    fn remove_peer(&mut self, index: usize) {
        if index >= self.peers.len() {
            return;
        }
        let peer = self.peers.remove(index);
        if let Some(player) = peer.player {
            self.release_seat(player, false);
        }
        drop(peer);
    }

    fn expire_seats(&mut self) {
        if !self.started {
            return;
        }
        let now = Instant::now();
        let expired: Vec<usize> = (1..self.seats.len())
            .filter(|&i| {
                let s = &self.seats[i];
                !s.connected && s.ai.is_none() && s.reserved_until <= now
            })
            .collect();
        for player in expired {
            self.record_event(LanEvent::PeerLeft {
                player,
                resumable: false,
            });
            self.hand_to_ai(player);
        }
    }
    fn record_event(&mut self, event: LanEvent) {
        if self.events.len() >= MAX_EVENTS {
            self.events.pop_front();
        }
        self.events.push_back(event);
    }
    fn queue(&mut self, index: usize, value: Value) {
        if let Some(p) = self.peers.get_mut(index) {
            let data = encode(value);
            if data.len() > MAX_LINE + 1 || !p.link.send(data) {
                // Too far behind (or gone): drop it; it can reconnect.
                p.link.kill();
                p.closing = true;
            }
        }
    }
    fn broadcast(&mut self, value: Value) {
        let data = encode(value);
        for p in &mut self.peers {
            if p.joined() && !p.closing {
                if data.len() > MAX_LINE + 1 || !p.link.send(data.clone()) {
                    p.link.kill();
                    p.closing = true;
                }
            }
        }
    }
}

impl Drop for LanHost {
    fn drop(&mut self) {
        self.traversal_stop.store(true, Ordering::Relaxed);
        if let Some(s) = &self.signal_stop {
            s.store(true, Ordering::Relaxed);
        }
        // Tell everyone the match is over so they do not try to reconnect.
        self.broadcast(json!({"type":"host-left"}));
    }
}

fn clean_name(name: &str) -> String {
    let name: String = name.chars().filter(|c| !c.is_control()).collect();
    let name: String = name.trim().chars().take(24).collect();
    if name.is_empty() {
        "Commander".into()
    } else {
        name
    }
}

// ---------------------------------------------------------------------------
// Client

/// The setup in a host's welcome.
struct Welcome {
    game: Game,
    seed: u32,
    rules: MatchRules,
    names: BTreeMap<usize, String>,
    lobby_ready: std::collections::BTreeSet<usize>,
    colors: Vec<u8>,
    map: String,
    player: usize,
    resume: String,
    next_sequence: u32,
    connected_players: usize,
    ai: Vec<(usize, u64, u8)>,
    snapshot: bool,
    observer: bool,
}

fn parse_welcome(welcome: &Value) -> Result<Welcome, String> {
    if welcome["type"] != "welcome" {
        return Err(welcome["reason"]
            .as_str()
            .unwrap_or("join rejected")
            .to_owned());
    }
    if welcome["protocol"].as_u64() != Some(u64::from(LAN_PROTOCOL)) {
        return Err("protocol version mismatch".into());
    }
    let map = welcome["map"].as_str().ok_or("host omitted map")?;
    let seed = welcome["seed"]
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or("host omitted valid seed")?;
    let players = parse_players(&welcome["players"])?;
    let player = welcome["player"]
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .filter(|p| *p < players.len())
        .ok_or("host omitted valid seat")?;
    let next_sequence = welcome["next_sequence"]
        .as_u64()
        .and_then(|sequence| u32::try_from(sequence).ok())
        .ok_or("host omitted valid next sequence")?;
    let count = players.len();
    let rules = MatchRules::parse(&welcome["rules"]);
    let game = setup_game(map, seed, &players, rules).map_err(|e| format!("map setup: {e}"))?;
    if let Some(expected) = welcome["setup_hash"].as_u64() {
        if game.fingerprint() != expected {
            return Err("this copy of the game does not match the host's version".into());
        }
    }
    Ok(Welcome {
        game,
        seed,
        rules,
        names: roster_names(&welcome["roster"]),
        lobby_ready: roster_ready(&welcome["roster"]),
        colors: parse_colors(&welcome["colors"], count),
        map: map.to_owned(),
        player,
        resume: welcome["resume"].as_str().unwrap_or("").to_owned(),
        next_sequence,
        connected_players: welcome["roster"].as_array().map_or(1, Vec::len),
        ai: parse_ai(&welcome["ai"], count),
        snapshot: welcome["snapshot"].as_bool().unwrap_or(false),
        observer: welcome["observer"].as_bool() == Some(true),
    })
}

/// Seat colours from the host (an older host sends none: seat order).
fn parse_colors(v: &Value, seats: usize) -> Vec<u8> {
    let asked: Vec<Option<u8>> = (0..seats)
        .map(|i| v.get(i).and_then(Value::as_u64).and_then(|n| u8::try_from(n).ok()))
        .collect();
    assign_colors(&asked)
}

fn roster_ready(v: &Value) -> std::collections::BTreeSet<usize> {
    v.as_array()
        .into_iter()
        .flatten()
        .take(MAX_PLAYERS)
        .filter(|e| e["ready"].as_bool() == Some(true))
        .filter_map(|e| usize::try_from(e["player"].as_u64()?).ok())
        .collect()
}

fn roster_names(v: &Value) -> BTreeMap<usize, String> {
    v.as_array()
        .into_iter()
        .flatten()
        .take(MAX_PLAYERS)
        .filter_map(|e| {
            let p = usize::try_from(e["player"].as_u64()?).ok()?;
            (p < MAX_PLAYERS).then(|| (p, clean_name(e["name"].as_str().unwrap_or(""))))
        })
        .collect()
}

/// Connect (racing every allowed path), say hello and read the welcome
/// line. Blocking.
fn handshake(
    route: &Route,
    code: &str,
    name: &str,
    resume: Option<&str>,
    watch: bool,
    timeout: Duration,
) -> Result<(Conn, Value, PathKind), String> {
    let (mut stream, path) = traversal::dial(route, timeout)?;
    stream.prepare().map_err(|e| e.to_string())?;
    let wait = timeout.max(Duration::from_secs(4));
    stream.set_read_timeout(Some(wait)).map_err(|e| e.to_string())?;
    stream.set_write_timeout(Some(wait)).map_err(|e| e.to_string())?;
    let mut hello = json!({"type":"hello","protocol":LAN_PROTOCOL,"code":code,"name":name,"resume":resume.unwrap_or(""),"packed":true});
    if watch {
        hello["watch"] = json!(true);
    }
    stream
        .write_all(format!("{hello}\n").as_bytes())
        .map_err(|e| e.to_string())?;
    // Byte by byte, so nothing after the welcome is read away from the link.
    let line = read_line(&mut stream, MAX_LINE).map_err(|e| match e.kind() {
        io::ErrorKind::InvalidData => "oversized welcome frame".to_owned(),
        _ => e.to_string(),
    })?;
    let welcome: Value = serde_json::from_slice(&line).map_err(|e| e.to_string())?;
    Ok((stream, welcome, path))
}

/// Join refusals that another try will not fix.
fn final_refusal(reason: &str) -> bool {
    matches!(
        reason,
        "join-rejected"
            | "seat-expired"
            | "match-already-started"
            | "lobby-full"
            | "protocol-mismatch"
            | "protocol version mismatch"
            | "your seat was given to someone else"
    ) || reason.starts_with("this copy of the game")
}

struct Reconnect {
    since: Instant,
    attempt: u32,
    next_at: Instant,
    pending: Option<Receiver<Result<(Conn, Value, PathKind), String>>>,
}

pub struct LanClient {
    pub game: Game,
    pub map_id: String,
    seed: u32,
    rules: MatchRules,
    names: BTreeMap<usize, String>,
    /// Seats that pressed Ready in the lobby (from the host's roster).
    lobby_ready: std::collections::BTreeSet<usize>,
    /// Each seat's colour (from the host's roster).
    colors: Vec<u8>,
    pub player: usize,
    /// Watching only: no seat (`player` means nothing) and no orders.
    pub observer: bool,
    pub name: String,
    /// The host as first reached (for a room join: its public address).
    pub address: SocketAddr,
    /// How to reach the host again after a drop.
    pub route: Route,
    /// How the current connection was made.
    pub path: PathKind,
    pub invite_code: String,
    pub resume_token: String,
    link: Option<Link>,
    lockstep: Lockstep,
    next_sequence: u32,
    epoch: Instant,
    last_ping: Instant,
    rtt_ms: Option<u32>,
    /// The newest tick the host announced; the client may simulate up to it.
    host_tick: u64,
    connected_players: usize,
    state_hashes: BTreeMap<u64, u64>,
    replay_target: Option<(u64, u64)>,
    ready_sent: bool,
    started: bool,
    /// When the first tick comes, once the host has given the order.
    opening: Option<Instant>,
    disconnected: bool,
    left: bool,
    host_left: bool,
    resync_requested: Option<Instant>,
    retry_resync_at: Option<Instant>,
    snapshot: Option<SnapshotBuffer>,
    ai_seats: Vec<(usize, u64, u8)>,
    reconnect: Option<Reconnect>,
    events: VecDeque<LanEvent>,
    /// The match as played so far, for a replay.
    recorder: Option<Recorder>,
    pace: Pace,
    talk: Talk,
    /// Goes up whenever the host sends the game anew.
    pub setup_generation: u64,
}

/// How a client keeps the match flowing over an uneven line.
///
/// The host's ticks leave every 33 ms but do not arrive that way: wifi and
/// lost packets hold some up, and the ones behind them come in all at once.
/// Running each tick as it arrives shows every one of those delays as a
/// freeze and a jump. So a client stays as many ticks behind the host as the
/// line has lately been late, and plays through the next delay from those.
/// On an even line that is none, and nothing is held back.
#[derive(Default)]
struct Pace {
    /// When recent ticks came in, less when they were due, milliseconds from
    /// a fixed but arbitrary point.
    due: VecDeque<f64>,
    /// The latest tick of each second against the quickest around it,
    /// milliseconds; the last entry is the second under way.
    late: VecDeque<f64>,
    epoch: Option<Instant>,
    /// Ticks to keep in hand.
    reserve: u64,
    /// Steps since the last poll, and the most of late: a slow window takes
    /// several at once and needs as many at hand.
    steps: u64,
    most_steps: u64,
    /// Polls until `most_steps` may shrink.
    hold: u32,
    /// Counts the steps of gentle catching up.
    beat: u8,
    /// Percent the host's ticks run longer now, and what that has added up
    /// to, milliseconds.
    slow: u32,
    longer: f64,
}

impl Pace {
    /// Seconds the line is judged by, and the ticks the quickest is looked
    /// for in (2 s, so a host running slow is not taken for lateness).
    const WINDOW: usize = 30;
    const NEAR: usize = 60;
    /// Never hold back more than this: orders should still feel prompt.
    const MOST: u64 = 8;

    fn arrived(&mut self, tick: u64, at: Instant) {
        const TICK_MS: f64 = 1000.0 / crate::sim::TICKS_PER_SECOND as f64;
        let epoch = *self.epoch.get_or_insert(at);
        self.longer += TICK_MS * f64::from(self.slow) / 100.0;
        let due = at.saturating_duration_since(epoch).as_secs_f64() * 1000.0 - tick as f64 * TICK_MS - self.longer;
        if self.due.len() == Self::NEAR {
            self.due.pop_front();
        }
        self.due.push_back(due);
        let quickest = self.due.iter().copied().fold(f64::INFINITY, f64::min);
        if self.late.is_empty() || tick.is_multiple_of(u64::from(crate::sim::TICKS_PER_SECOND)) {
            if self.late.len() == Self::WINDOW {
                self.late.pop_front();
            }
            self.late.push_back(0.0);
        }
        if let Some(worst) = self.late.back_mut() {
            *worst = worst.max(due - quickest);
        }
        // The second worst: a hiccup that does not come back is let pass.
        let (mut first, mut second) = (0.0f64, 0.0f64);
        for &ms in &self.late {
            if ms > first {
                (first, second) = (ms, first);
            } else {
                second = second.max(ms);
            }
        }
        // A few milliseconds are only the threads taking turns.
        self.reserve = (((second - 8.0) / TICK_MS).ceil().max(0.0) as u64).min(Self::MOST);
    }

    /// The host's clock stood still: older arrivals say nothing about new ones.
    fn restart(&mut self) {
        self.due.clear();
    }

    fn polled(&mut self) {
        if self.steps >= self.most_steps {
            self.most_steps = self.steps;
            self.hold = 120;
        } else if self.hold > 0 {
            self.hold -= 1;
        } else {
            self.most_steps -= 1;
            self.hold = 120;
        }
        self.steps = 0;
    }

    /// How many ticks to run in this step, `behind` the host as we are.
    fn ticks(&mut self, behind: u64) -> u64 {
        self.steps += 1;
        let keep = CATCH_UP_AFTER + self.reserve + self.most_steps.saturating_sub(1).min(4);
        match behind.saturating_sub(keep) {
            0 => behind.min(1),
            over if over <= CATCH_UP_EASY => {
                self.beat = (self.beat + 1) % 4;
                1 + u64::from(self.beat == 0)
            }
            over if over <= CATCH_UP_DOUBLE => 2,
            over => over.min(CATCH_UP_MAX),
        }
    }
}

impl LanClient {
    /// True while the match clock runs for this client.
    pub fn is_started(&self) -> bool {
        self.started
    }
    pub fn is_reconnecting(&self) -> bool {
        self.reconnect.is_some()
    }
    pub fn is_disconnected(&self) -> bool {
        self.disconnected
    }
    pub fn connected_players(&self) -> usize {
        self.connected_players
    }
    pub fn player_capacity(&self) -> usize {
        self.game.players.len()
    }
    /// Round trip to the host, from the last ping.
    pub fn rtt_ms(&self) -> Option<u32> {
        self.rtt_ms
    }
    /// Time from one tick to the next (see [`LanHost::tick_length`]).
    pub fn tick_length(&self) -> Duration {
        tick_length(self.pace.slow)
    }
    /// Percent the match runs slower for a guest who cannot keep up.
    pub fn slowed(&self) -> u32 {
        self.pace.slow
    }
    /// Ticks the host is ahead of this client's simulation.
    pub fn lag_ticks(&self) -> u64 {
        self.host_tick.saturating_sub(self.game.tick)
    }
    /// Seats played by a computer opponent after their player left.
    /// The match recorded so far (from the first tick that ran).
    pub fn recording(&self) -> Option<&Recorder> {
        self.recorder.as_ref()
    }
    pub fn ai_seats(&self) -> Vec<usize> {
        self.ai_seats.iter().map(|(p, _, _)| *p).collect()
    }
    fn disconnect(&mut self, reason: String) {
        if !self.disconnected {
            self.record_event(LanEvent::Disconnected(reason));
            self.disconnected = true;
            self.started = false;
            self.reconnect = None;
            if let Some(mut link) = self.link.take() {
                link.kill();
            }
        }
    }
    fn record_event(&mut self, event: LanEvent) {
        if self.events.len() >= MAX_EVENTS {
            self.events.pop_front();
        }
        self.events.push_back(event);
    }
    fn request_resync(&mut self) {
        if self.resync_requested.is_none() && self.link.is_some() && !self.disconnected {
            self.resync_requested = Some(Instant::now());
            self.started = false;
            self.enqueue(
                json!({"type":"resync","tick":self.game.tick,"hash":self.game.fingerprint()}),
            );
            self.record_event(LanEvent::Resyncing);
        }
    }

    /// Reconnect now, blocking up to `timeout`. Clients also reconnect by
    /// themselves when the connection drops; this is for callers that want
    /// to force it.
    pub fn reconnect(&mut self, timeout: Duration) -> Result<(), String> {
        let (stream, welcome, path) = handshake(
            &self.route,
            &self.invite_code,
            &self.name,
            Some(&self.resume_token),
            self.observer,
            timeout,
        )?;
        self.rejoin(stream, &welcome, path)
    }

    /// Take a fresh connection and welcome for our seat.
    fn rejoin(&mut self, stream: Conn, welcome: &Value, path: PathKind) -> Result<(), String> {
        let w = parse_welcome(welcome)?;
        // In the lobby the map and our seat may have changed meanwhile.
        let moved = w.player != self.player || w.map != self.map_id;
        if moved && self.game.tick > 0 {
            return Err("your seat was given to someone else".into());
        }
        let link = Link::spawn(stream).map_err(|e| e.to_string())?;
        self.path = path;
        if let Some(mut old) = self.link.replace(link) {
            old.kill();
        }
        self.reconnect = None;
        self.disconnected = false;
        self.resume_token = w.resume;
        self.next_sequence = w.next_sequence;
        self.connected_players = w.connected_players;
        self.names = w.names;
        self.lobby_ready = w.lobby_ready;
        self.colors = w.colors;
        self.ai_seats = w.ai;
        self.lockstep = Lockstep::default();
        self.state_hashes.clear();
        self.snapshot = None;
        self.replay_target = None;
        self.ready_sent = false;
        self.started = false;
        self.resync_requested = None;
        self.retry_resync_at = None;
        if w.snapshot {
            // The host sends the current state next; until then keep ours.
            self.resync_requested = Some(Instant::now());
            if moved {
                self.setup_generation += 1;
                self.game = w.game;
            }
        } else {
            self.setup_generation += 1;
            self.game = w.game;
            self.recorder = None;
            self.host_tick = 0;
        }
        self.player = w.player;
        self.map_id = w.map;
        self.rules = w.rules;
        self.seed = w.seed;
        self.record_event(LanEvent::Reconnected);
        Ok(())
    }

    /// Ask for the games on this network (blocking for `timeout`). For a menu
    /// that refreshes every frame, use [`LanScanner`] instead.
    pub fn discover(timeout: Duration, discovery_port: u16) -> io::Result<Vec<LanAdvertisement>> {
        let socket = UdpSocket::bind(("0.0.0.0", 0))?;
        socket.set_broadcast(true)?;
        let request = json!({"type":"discover","protocol":LAN_PROTOCOL}).to_string();
        let _ = socket.send_to(request.as_bytes(), ("255.255.255.255", discovery_port));
        let _ = socket.send_to(request.as_bytes(), ("127.0.0.1", discovery_port));
        let start = Instant::now();
        let mut found = Vec::new();
        let mut buf = [0u8; 2048];
        while let Some(left) = timeout
            .checked_sub(start.elapsed())
            .filter(|d| !d.is_zero())
        {
            socket.set_read_timeout(Some(left.max(Duration::from_millis(1))))?;
            match socket.recv_from(&mut buf) {
                Ok((n, addr)) => {
                    if let Some(advert) = parse_advert(&buf[..n], addr) {
                        found.push(advert);
                    }
                }
                Err(e)
                    if e.kind() == io::ErrorKind::WouldBlock
                        || e.kind() == io::ErrorKind::TimedOut => {}
                Err(e) if e.kind() == io::ErrorKind::ConnectionReset => {}
                Err(e) => return Err(e),
            }
        }
        found.sort_by(|a, b| a.address.cmp(&b.address));
        found.dedup_by(|a, b| a.address == b.address);
        Ok(found)
    }

    pub fn discover_directory(
        directory: SocketAddr,
        timeout: Duration,
    ) -> io::Result<Vec<LanAdvertisement>> {
        let socket = UdpSocket::bind(("0.0.0.0", 0))?;
        socket.set_read_timeout(Some(Duration::from_millis(250)))?;
        let start = Instant::now();
        let mut found = Vec::new();
        let mut buf = [0u8; 16 * 1024];
        let mut offset = 0usize;
        while start.elapsed() < timeout {
            // Padded: the directory never answers with more bytes than it was
            // sent, so it can't be used to amplify traffic at someone else.
            let request = json!({"type":"list","protocol":LAN_PROTOCOL,"offset":offset,"pad":"0".repeat(DIRECTORY_PAD)}).to_string();
            socket.send_to(request.as_bytes(), directory)?;
            match socket.recv_from(&mut buf) {
                Ok((n, source)) => {
                    if source != directory {
                        continue;
                    }
                    let Ok(value) = serde_json::from_slice::<Value>(&buf[..n]) else {
                        continue;
                    };
                    if value["type"] != "sessions"
                        || value["protocol"].as_u64() != Some(u64::from(LAN_PROTOCOL))
                    {
                        continue;
                    }
                    let Some(sessions) = value["sessions"].as_array() else {
                        continue;
                    };
                    for item in sessions {
                        let Some(ip) = item["host"].as_str().and_then(|s| s.parse().ok()) else {
                            continue;
                        };
                        let Some(port) = item["tcp_port"]
                            .as_u64()
                            .and_then(|p| u16::try_from(p).ok())
                        else {
                            continue;
                        };
                        found.push(LanAdvertisement {
                            name: item["name"]
                                .as_str()
                                .unwrap_or("Faultline Match")
                                .to_owned(),
                            map: item["map"].as_str().unwrap_or("").to_owned(),
                            players: item["players"]
                                .as_u64()
                                .and_then(|n| usize::try_from(n).ok())
                                .unwrap_or(0),
                            capacity: item["capacity"]
                                .as_u64()
                                .and_then(|n| usize::try_from(n).ok())
                                .unwrap_or(0),
                            started: item["started"].as_bool().unwrap_or(false),
                            tcp_port: port,
                            code: String::new(),
                            address: SocketAddr::new(ip, port),
                            room: crate::matchmaker::clean_room(item["room"].as_str().unwrap_or("")),
                        });
                    }
                    let next = value["next_offset"]
                        .as_u64()
                        .and_then(|n| usize::try_from(n).ok())
                        .unwrap_or(0);
                    if next == 0 || next <= offset {
                        break;
                    }
                    offset = next;
                    // The directory answers each address at most twice a second.
                    std::thread::sleep(Duration::from_millis(510));
                }
                Err(e)
                    if e.kind() == io::ErrorKind::WouldBlock
                        || e.kind() == io::ErrorKind::TimedOut => {}
                Err(e) => return Err(e),
            }
        }
        found.sort_by(|a, b| a.address.cmp(&b.address));
        found.dedup_by(|a, b| a.address == b.address);
        Ok(found)
    }

    /// Join a host at a known address (LAN, port forward, VPN).
    pub fn connect(
        address: SocketAddr,
        code: &str,
        name: &str,
        resume: Option<&str>,
        timeout: Duration,
    ) -> Result<Self, String> {
        Self::connect_route(Route::direct(address), code, name, resume, timeout)
    }

    /// Join a host by its room on the match service: direct if possible,
    /// else hole-punched UDP, else relayed.
    pub fn connect_room(
        service: SocketAddr,
        room: &str,
        code: &str,
        name: &str,
        timeout: Duration,
    ) -> Result<Self, String> {
        Self::connect_route(Route::room(service, room), code, name, None, timeout)
    }

    /// Join with an invite: direct addresses, the public boards and the
    /// match service (already looked up, if the invite names one) all at
    /// once; the first path that works wins.
    pub fn connect_invite(
        invite: &crate::traversal::Invite,
        service: Option<SocketAddr>,
        name: &str,
        timeout: Duration,
    ) -> Result<Self, String> {
        Self::connect_route(invite.route(service), &invite.code, name, None, timeout)
    }

    /// Join a host by any [`Route`].
    pub fn connect_route(
        route: Route,
        code: &str,
        name: &str,
        resume: Option<&str>,
        timeout: Duration,
    ) -> Result<Self, String> {
        Self::join(route, code, name, resume, false, timeout)
    }

    /// Watch a host's match without a seat (any [`Route`]). Observers can
    /// join before or during the match; it never waits for them.
    pub fn watch_route(route: Route, code: &str, name: &str, timeout: Duration) -> Result<Self, String> {
        Self::join(route, code, name, None, true, timeout)
    }

    fn join(route: Route, code: &str, name: &str, resume: Option<&str>, watch: bool, timeout: Duration) -> Result<Self, String> {
        let (stream, welcome, path) = handshake(&route, code, name, resume, watch, timeout)?;
        let w = parse_welcome(&welcome)?;
        if watch && !w.observer {
            return Err("the host runs an older version that cannot take observers".into());
        }
        let address = match &stream {
            Conn::Tcp(s) => s.peer_addr().ok(),
            Conn::Udp(s) => Some(s.peer_addr()),
        }
        .or(route.address)
        .unwrap_or_else(|| SocketAddr::from(([0, 0, 0, 0], 0)));
        let link = Link::spawn(stream).map_err(|e| e.to_string())?;
        let now = Instant::now();
        Ok(Self {
            route,
            path,
            game: w.game,
            map_id: w.map,
            seed: w.seed,
            rules: w.rules,
            names: w.names,
            lobby_ready: w.lobby_ready,
            colors: w.colors,
            player: w.player,
            observer: w.observer,
            name: name.to_owned(),
            address,
            invite_code: code.to_owned(),
            resume_token: w.resume,
            link: Some(link),
            lockstep: Lockstep::default(),
            next_sequence: w.next_sequence,
            epoch: now,
            last_ping: now,
            rtt_ms: None,
            host_tick: 0,
            connected_players: w.connected_players,
            state_hashes: BTreeMap::new(),
            replay_target: None,
            ready_sent: false,
            started: false,
            opening: None,
            disconnected: false,
            left: false,
            host_left: false,
            resync_requested: w.snapshot.then_some(now),
            retry_resync_at: None,
            snapshot: None,
            ai_seats: w.ai,
            reconnect: None,
            events: VecDeque::new(),
            recorder: None,
            pace: Pace::default(),
            talk: Talk::new(TALK_BURST),
            setup_generation: 0,
        })
    }

    /// Names of the people in the match by seat (from the host's roster).
    pub fn names(&self) -> &BTreeMap<usize, String> {
        &self.names
    }
    /// The match rules the host set.
    pub fn rules(&self) -> MatchRules {
        self.rules
    }

    /// Choose this seat's faction and general in the lobby (`None` = random
    /// faction / the faction's default general). The host answers with a new
    /// setup for everyone.
    pub fn pick(&mut self, faction: Option<Faction>, general: Option<&str>) -> Result<(), String> {
        if self.started || self.game.tick > 0 || self.disconnected || self.link.is_none() {
            return Err("the match has already started".into());
        }
        self.enqueue(json!({"type":"pick","faction":faction.map_or("random", Faction::key),"general":general.unwrap_or("")}));
        Ok(())
    }

    /// Say we're ready (or not) in the lobby; the host starts once
    /// everyone is.
    pub fn set_ready(&mut self, ready: bool) -> Result<(), String> {
        if self.started || self.game.tick > 0 || self.disconnected || self.link.is_none() {
            return Err("the match has already started".into());
        }
        self.enqueue(json!({"type":"lobby-ready","ready":ready}));
        Ok(())
    }
    /// Change our name in the lobby. Everyone hears it from the host, and a
    /// reconnect uses it too.
    pub fn set_name(&mut self, name: &str) -> Result<(), String> {
        if self.observer {
            return Err("observers have no seat to name".into());
        }
        if self.started || self.game.tick > 0 || self.disconnected || self.link.is_none() {
            return Err("the match has already started".into());
        }
        self.name = clean_name(name);
        self.names.insert(self.player, self.name.clone());
        self.enqueue(json!({"type":"pick-name","name":self.name}));
        Ok(())
    }
    /// Ask to begin at map start `start` (0-based). A start another person
    /// holds is refused; a computer seat on it swaps with us.
    pub fn pick_start(&mut self, start: u8) -> Result<(), String> {
        if self.started || self.game.tick > 0 || self.disconnected || self.link.is_none() {
            return Err("the match has already started".into());
        }
        self.enqueue(json!({"type":"pick-start","start":start}));
        Ok(())
    }
    /// Each seat's colour.
    pub fn colors(&self) -> &[u8] {
        &self.colors
    }
    /// Ask for colour `color` for our seat. A colour another person holds
    /// is refused; a computer seat with it swaps with us. Works before and
    /// during the match (colours are cosmetic).
    pub fn pick_color(&mut self, color: u8) -> Result<(), String> {
        if self.disconnected || self.link.is_none() {
            return Err("not connected".into());
        }
        if color >= MAX_COLORS {
            return Err("no such color".into());
        }
        self.enqueue(json!({"type":"pick-color","color":color}));
        Ok(())
    }
    /// Write to everyone, or only to our own side (an observer: to everyone
    /// in the lobby, to the other observers once the match is on). The line
    /// comes back as a [`LanEvent::Chat`] once the host has passed it on.
    pub fn chat(&mut self, text: &str, allies: bool) -> Result<(), String> {
        let Some(text) = clean_chat(text) else { return Ok(()) };
        self.may_talk()?;
        self.enqueue(json!({"type":"chat","allies":allies && !self.observer,"text":text}));
        Ok(())
    }
    /// Mark a place on the map for our side.
    pub fn map_ping(&mut self, x: i32, z: i32) -> Result<(), String> {
        if self.observer {
            return Err("Observers can't mark the map.".into());
        }
        self.may_talk()?;
        self.enqueue(json!({"type":"map-ping","x":x,"z":z}));
        Ok(())
    }
    fn may_talk(&mut self) -> Result<(), String> {
        if self.disconnected || self.link.is_none() {
            return Err("Not connected to the host.".into());
        }
        if self.talk.spend() { Ok(()) } else { Err(TOO_FAST.into()) }
    }
    /// The difficulty of the computer player in this seat, if it has one.
    pub fn ai_level(&self, seat: usize) -> Option<u8> {
        self.ai_seats.iter().find(|a| a.0 == seat).map(|a| a.2)
    }
    /// Has this seat pressed Ready in the lobby? (The host always has.)
    pub fn is_ready(&self, seat: usize) -> bool {
        seat == 0 || self.lobby_ready.contains(&seat)
    }
    /// How many map starts there are to choose from.
    pub fn start_count(&self) -> usize {
        self.game.map.as_ref().map_or(0, |m| m.starts.len()).max(self.game.players.len())
    }

    pub fn submit(&mut self, command: Command) -> Result<u64, GameError> {
        if command.is_debug()
            || self.observer
            || self.disconnected
            || self.link.is_none()
            || !self.started
            || self.resync_requested.is_some()
        {
            return Err(GameError::InvalidCommand);
        }
        let tick = self.game.tick + 2;
        let mut probe = self.game.clone();
        probe.command(self.player, command.clone())?;
        let frame = CommandFrame {
            tick,
            player: self.player,
            sequence: self.next_sequence,
            command,
        };
        if frame_size(&frame) > MAX_FRAME {
            return Err(GameError::InvalidCommand);
        }
        self.next_sequence = frame
            .sequence
            .checked_add(1)
            .ok_or(GameError::InvalidCommand)?;
        self.enqueue(frame_value(&frame));
        Ok(tick)
    }

    /// Leave the match on purpose: the host hands the seat to a computer
    /// opponent at once instead of holding it. Also done on drop.
    pub fn leave(&mut self) {
        if !self.left && !self.disconnected && self.link.is_some() {
            self.enqueue(json!({"type":"leave"}));
        }
        self.left = true;
        self.reconnect = None;
        // Dropping the link flushes the goodbye, then closes.
        self.link = None;
        self.disconnected = true;
        self.started = false;
    }

    pub fn poll(&mut self) {
        if self.disconnected {
            return;
        }
        if self.reconnect.is_some() {
            self.poll_reconnect();
            if self.reconnect.is_some() || self.disconnected {
                return;
            }
        }
        let mut lost = None;
        if let Some(link) = &self.link {
            let mut lines = Vec::new();
            for _ in 0..MAX_MESSAGES_PER_POLL * 4 {
                match link.recv() {
                    None => break,
                    Some(Wire::Line(line, at)) => lines.push((line, at)),
                    Some(Wire::Closed(reason)) => {
                        lost = Some(reason);
                        break;
                    }
                }
            }
            self.pace.polled();
            for (line, at) in lines {
                self.handle(&line, at);
                if self.disconnected {
                    return;
                }
            }
        }
        if let Some(reason) = lost {
            self.link_lost(reason);
            return;
        }
        let now = Instant::now();
        if self.retry_resync_at.is_some_and(|at| now >= at) {
            self.retry_resync_at = None;
            self.request_resync();
        }
        if self
            .resync_requested
            .is_some_and(|at| now.duration_since(at) > RESYNC_TIMEOUT)
            && self.snapshot.is_none()
        {
            // No answer: ask again.
            self.resync_requested = None;
            self.request_resync();
        }
        if self.last_ping.elapsed() >= HEARTBEAT {
            let t = self.epoch.elapsed().as_millis() as u64;
            let inputs = self.game.players.get(self.player).filter(|_| !self.observer).map(|p| p.inputs);
            self.enqueue(json!({"type":"ping","t":t,"tick":self.game.tick,"inputs":inputs}));
            self.last_ping = now;
        }
    }

    fn link_lost(&mut self, reason: String) {
        if let Some(mut link) = self.link.take() {
            link.kill();
        }
        if self.host_left || self.left || self.resume_token.is_empty() {
            self.disconnect(reason);
            return;
        }
        self.started = false;
        self.snapshot = None;
        self.pace.restart();
        let now = Instant::now();
        self.reconnect = Some(Reconnect {
            since: now,
            attempt: 0,
            next_at: now,
            pending: None,
        });
    }

    fn poll_reconnect(&mut self) {
        let Some(r) = self.reconnect.as_mut() else {
            return;
        };
        if let Some(rx) = &r.pending {
            match rx.try_recv() {
                Ok(Ok((stream, welcome, path))) => {
                    r.pending = None;
                    if let Err(reason) = self.rejoin(stream, &welcome, path) {
                        if final_refusal(&reason) {
                            self.disconnect(reason);
                        } else if let Some(r) = self.reconnect.as_mut() {
                            r.next_at = Instant::now() + RECONNECT_EVERY;
                        }
                    }
                    return;
                }
                Ok(Err(reason)) => {
                    r.pending = None;
                    if final_refusal(&reason) {
                        self.disconnect(reason);
                        return;
                    }
                    r.next_at = Instant::now() + RECONNECT_EVERY;
                }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => r.pending = None,
            }
        }
        if r.since.elapsed() > RECONNECT_WINDOW {
            self.disconnect("lost the connection to the host".into());
            return;
        }
        if Instant::now() < r.next_at {
            return;
        }
        r.attempt += 1;
        let attempt = r.attempt;
        let (tx, rx) = mpsc::channel();
        r.pending = Some(rx);
        let (route, code, name, token, watch) = (
            self.route.clone(),
            self.invite_code.clone(),
            self.name.clone(),
            self.resume_token.clone(),
            self.observer,
        );
        // Through the match service the relay may be needed: allow for it.
        let wait = if route.signal.is_some() {
            crate::signal::PUNCH_TIME
        } else if route.service.is_some() {
            ROOM_RECONNECT_TIMEOUT
        } else {
            RECONNECT_TIMEOUT
        };
        let spawned = thread::Builder::new()
            .name("lan-reconnect".into())
            .spawn(move || {
                let _ = tx.send(handshake(
                    &route,
                    &code,
                    &name,
                    Some(&token),
                    watch,
                    wait,
                ));
            });
        if spawned.is_err() {
            if let Some(r) = self.reconnect.as_mut() {
                r.pending = None;
                r.next_at = Instant::now() + RECONNECT_EVERY;
            }
        }
        self.record_event(LanEvent::Reconnecting { attempt });
    }

    fn note_host_tick(&mut self, tick: u64, hash: Option<u64>) {
        self.host_tick = self.host_tick.max(tick);
        if let Some(hash) = hash {
            if tick >= self.game.tick {
                self.state_hashes.insert(tick, hash);
            }
            while self.state_hashes.len() > 512 {
                self.state_hashes.pop_first();
            }
            if self.game.tick == tick && self.game.fingerprint() != hash {
                self.desync(tick, hash);
            }
        }
    }

    fn desync(&mut self, host_tick: u64, host_hash: u64) {
        self.record_event(LanEvent::Desync {
            host_tick,
            local_tick: self.game.tick,
            host_hash,
            local_hash: self.game.fingerprint(),
        });
        self.request_resync();
    }

    fn handle(&mut self, bytes: &[u8], at: Instant) {
        let Ok(v) = serde_json::from_slice::<Value>(bytes) else {
            return;
        };
        if v["protocol"].as_u64() != Some(u64::from(LAN_PROTOCOL)) {
            self.disconnect("protocol version mismatch".into());
            return;
        }
        let tick_hash = |v: &Value| (v["tick"].as_u64().unwrap_or(0), v["hash"].as_u64());
        match v["type"].as_str() {
            Some("command") => {
                if let Some(frame) = decode_frame(&v) {
                    if self.snapshot.is_none()
                        && self.lockstep.submit_replay(self.game.tick, frame).is_err()
                    {
                        // A frame we can no longer apply: get the host's state.
                        self.request_resync();
                    }
                }
            }
            Some("replay-end") => {
                let (tick, hash) = tick_hash(&v);
                self.replay_target = Some((tick, hash.unwrap_or(0)));
                self.host_tick = self.host_tick.max(tick);
            }
            Some("opening") if !self.started && self.game.tick == 0 => {
                // Without a time it is called off.
                self.opening = v["ms"].as_u64().map(|ms| Instant::now() + Duration::from_millis(ms.min(60_000)));
            }
            Some("start") => {
                let (tick, hash) = tick_hash(&v);
                if let Some(hash) = hash {
                    self.note_host_tick(tick, Some(hash));
                }
                if self.resync_requested.is_none() {
                    let was_paused = self.game.tick > 0 || tick > 0;
                    self.started = true;
                    if was_paused {
                        self.record_event(LanEvent::Resumed);
                    }
                }
            }
            Some("pause") => {
                self.started = false;
                self.pace.restart();
                let (tick, _) = tick_hash(&v);
                self.host_tick = self.host_tick.max(tick);
                let reason = v["reason"].as_str().unwrap_or("paused").to_owned();
                if reason == "state-recovery" {
                    self.resync_requested.get_or_insert_with(Instant::now);
                    self.record_event(LanEvent::Resyncing);
                } else {
                    self.record_event(LanEvent::Paused { reason });
                }
            }
            Some("snapshot-begin") => {
                let Some(bytes) = v["bytes"].as_u64().and_then(|n| usize::try_from(n).ok()) else {
                    self.disconnect("invalid snapshot size".into());
                    return;
                };
                let Some(chunks) = v["chunks"].as_u64().and_then(|n| usize::try_from(n).ok())
                else {
                    self.disconnect("invalid snapshot chunk count".into());
                    return;
                };
                if bytes > MAX_SNAPSHOT_BYTES || chunks != bytes.div_ceil(SNAPSHOT_CHUNK_BYTES) {
                    self.disconnect("snapshot exceeds client limit".into());
                    return;
                }
                self.snapshot = Some(SnapshotBuffer {
                    tick: v["tick"].as_u64().unwrap_or(u64::MAX),
                    hash: v["hash"].as_u64().unwrap_or(0),
                    total_bytes: bytes,
                    chunks,
                    next_chunk: 0,
                    packed: v["packed"].as_bool().unwrap_or(false),
                    bytes: Vec::with_capacity(bytes),
                    ai: parse_ai(&v["ai"], self.game.players.len()),
                });
                self.started = false;
                self.resync_requested.get_or_insert_with(Instant::now);
            }
            Some("snapshot-chunk") => {
                let Some(index) = v["index"].as_u64().and_then(|n| usize::try_from(n).ok()) else {
                    self.disconnect("invalid snapshot chunk index".into());
                    return;
                };
                let Some(data) = v["data"].as_str().and_then(base64_decode) else {
                    self.disconnect("invalid snapshot chunk".into());
                    return;
                };
                let Some(snapshot) = self.snapshot.as_mut() else {
                    return;
                };
                if index != snapshot.next_chunk
                    || snapshot.bytes.len().saturating_add(data.len()) > snapshot.total_bytes
                {
                    self.disconnect("out-of-order snapshot chunk".into());
                    return;
                }
                snapshot.bytes.extend_from_slice(&data);
                snapshot.next_chunk += 1;
            }
            Some("snapshot-end") => self.finish_snapshot(),
            Some("state") | Some("heartbeat") => {
                let (tick, hash) = tick_hash(&v);
                self.note_host_tick(tick, hash);
                if v["type"] == "state" {
                    self.pace.slow = v["slow"].as_u64().unwrap_or(0).min(u64::from(EASE_MOST)) as u32;
                    self.pace.arrived(tick, at);
                }
                for (i, n) in v["inputs"].as_array().into_iter().flatten().enumerate() {
                    note_inputs(&mut self.game, i, n);
                }
            }
            Some("pong") => {
                if let Some(t) = v["t"].as_u64() {
                    let now = self.epoch.elapsed().as_millis() as u64;
                    self.rtt_ms = u32::try_from(now.saturating_sub(t)).ok();
                }
            }
            Some("ai-seat") => {
                let (Some(player), Some(tick), Some(level)) = (
                    v["player"].as_u64().and_then(|n| usize::try_from(n).ok()),
                    v["tick"].as_u64(),
                    v["level"].as_u64().and_then(|n| u8::try_from(n).ok()),
                ) else {
                    return;
                };
                if player >= self.game.players.len() || self.ai_seats.iter().any(|a| a.0 == player)
                {
                    return;
                }
                if tick < self.game.tick {
                    // We are already past the takeover tick: the host's state
                    // is the only safe source now.
                    self.request_resync();
                }
                self.ai_seats.push((player, tick, level));
                self.record_event(LanEvent::SeatToAi { player });
            }
            Some("peer-left") => {
                let Some(p) = v["player"].as_u64().and_then(|n| usize::try_from(n).ok()) else {
                    return;
                };
                if p >= MAX_PLAYERS {
                    return;
                }
                self.record_event(LanEvent::PeerLeft {
                    player: p,
                    resumable: v["resume-seconds"].as_u64().unwrap_or(0) > 0,
                });
            }
            Some("chat") => {
                if let Some(text) = clean_chat(v["text"].as_str().unwrap_or("")) {
                    let from = v["from"].as_u64().and_then(|n| usize::try_from(n).ok()).filter(|p| *p < self.game.players.len());
                    let name = clean_name(v["name"].as_str().unwrap_or(""));
                    self.record_event(LanEvent::Chat { from, name, allies: v["allies"] == true, text });
                }
            }
            Some("map-ping") => {
                let at = |k: &str| v[k].as_i64().and_then(|n| i32::try_from(n).ok());
                let player = v["player"].as_u64().and_then(|n| usize::try_from(n).ok()).filter(|p| *p < self.game.players.len());
                if let (Some(player), Some(x), Some(z)) = (player, at("x"), at("z")) {
                    self.record_event(LanEvent::MapPing { player, x, z });
                }
            }
            Some("roster") => {
                self.connected_players = v["roster"]
                    .as_array()
                    .map_or(self.connected_players, Vec::len);
                self.names = roster_names(&v["roster"]);
                self.lobby_ready = roster_ready(&v["roster"]);
                if !v["colors"].is_null() {
                    self.colors = parse_colors(&v["colors"], self.game.players.len());
                }
            }
            Some("setup") => {
                // The lobby changed: same seed; the map, the seats and which
                // seat is ours may all be new.
                if self.started || self.game.tick > 0 {
                    return;
                }
                let map = v["map"].as_str().unwrap_or(&self.map_id).to_owned();
                let player = v["player"].as_u64().and_then(|n| usize::try_from(n).ok()).unwrap_or(self.player);
                let built = parse_players(&v["players"]).and_then(|players| {
                    if player >= players.len() {
                        return Err("invalid seat".into());
                    }
                    let rules = MatchRules::parse(&v["rules"]);
                    let game = setup_game(&map, self.seed, &players, rules)?;
                    if v["setup_hash"].as_u64() != Some(game.fingerprint()) {
                        return Err("this copy of the game does not match the host's version".into());
                    }
                    Ok((game, rules, players.len()))
                });
                match built {
                    Ok((game, rules, count)) => {
                        self.setup_generation += 1;
                        self.game = game;
                        self.map_id = map;
                        self.player = player;
                        self.recorder = None;
                        self.rules = rules;
                        self.ai_seats = parse_ai(&v["ai"], count);
                        self.lockstep = Lockstep::default();
                        self.state_hashes.clear();
                        self.replay_target = None;
                        self.ready_sent = false;
                        self.record_event(LanEvent::SetupChanged);
                    }
                    Err(reason) => {
                        self.host_left = true;
                        self.disconnect(reason);
                    }
                }
            }
            Some("host-left") => {
                self.host_left = true;
                self.record_event(LanEvent::HostLeft);
                self.disconnect("the host closed the match".into());
            }
            Some("error") if v["reason"] == "resync-busy" => {
                self.resync_requested = None;
                self.retry_resync_at = Some(Instant::now() + RESYNC_COOLDOWN);
            }
            Some("error") if v["recoverable"].as_bool() == Some(true) => {
                self.record_event(LanEvent::CommandRejected(
                    v["reason"]
                        .as_str()
                        .unwrap_or("command rejected")
                        .to_owned(),
                ));
                // The host skipped this sequence number; carry on from where
                // it expects us. A refused order is not a desync.
                if let Some(expected) = v["expected_sequence"]
                    .as_u64()
                    .and_then(|n| u32::try_from(n).ok())
                {
                    self.next_sequence = self.next_sequence.max(expected);
                }
            }
            Some("error") => {
                self.host_left = true;
                self.disconnect(
                    v["reason"]
                        .as_str()
                        .unwrap_or("host rejected message")
                        .to_owned(),
                )
            }
            _ => {}
        }
    }

    fn finish_snapshot(&mut self) {
        let Some(snapshot) = self.snapshot.take() else {
            return;
        };
        let complete =
            snapshot.next_chunk == snapshot.chunks && snapshot.bytes.len() == snapshot.total_bytes;
        let game = complete
            .then(|| {
                if snapshot.packed {
                    serde_json::from_slice::<Game>(&unpack(&snapshot.bytes)?).ok()
                } else {
                    serde_json::from_slice::<Game>(&snapshot.bytes).ok()
                }
            })
            .flatten();
        let Some(game) =
            game.filter(|g| g.tick == snapshot.tick && g.fingerprint() == snapshot.hash)
        else {
            self.record_event(LanEvent::Desync {
                host_tick: snapshot.tick,
                local_tick: self.game.tick,
                host_hash: snapshot.hash,
                local_hash: self.game.fingerprint(),
            });
            self.resync_requested = None;
            self.request_resync();
            return;
        };
        game.chart();
        let same = game.tick >= self.game.tick;
        self.setup_generation += 1;
        let old = std::mem::replace(&mut self.game, game);
        if same {
            // An older host's state comes without the counts for the report.
            for (p, o) in self.game.players.iter_mut().zip(&old.players) {
                p.inputs = p.inputs.max(o.inputs);
                p.orders = [p.orders[0].max(o.orders[0]), p.orders[1].max(o.orders[1])];
                p.out_at = p.out_at.or(o.out_at.filter(|_| p.defeated));
            }
        }
        if let Some(r) = &mut self.recorder {
            r.jumped(&self.game);
        }
        self.lockstep = Lockstep::default();
        self.host_tick = snapshot.tick;
        self.state_hashes.clear();
        self.ai_seats = snapshot.ai;
        self.replay_target = None;
        self.ready_sent = true;
        self.enqueue(json!({"type":"ready","tick":snapshot.tick,"hash":snapshot.hash}));
        self.resync_requested = None;
        self.retry_resync_at = None;
        self.record_event(LanEvent::Resynced);
    }

    fn advance_one(&mut self) {
        advance(&mut self.game, &mut self.lockstep, &self.ai_seats, &mut self.recorder);
        if let Some(hash) = self.state_hashes.remove(&self.game.tick) {
            if self.game.fingerprint() != hash {
                self.desync(self.game.tick, hash);
            }
        }
        // Checksums for ticks we passed can no longer be checked.
        let tick = self.game.tick;
        self.state_hashes = self.state_hashes.split_off(&tick);
    }

    /// Advance the simulation toward the host. Call on the 30 Hz clock; a
    /// client that fell behind catches up, gently if it can (see [`Pace`]).
    pub fn step(&mut self) {
        if self.snapshot.is_some() || self.reconnect.is_some() || self.disconnected {
            return;
        }
        if let Some((target_tick, target_hash)) = self.replay_target {
            let mut budget = REPLAY_BATCH;
            while self.game.tick < target_tick && budget > 0 {
                advance(&mut self.game, &mut self.lockstep, &self.ai_seats, &mut self.recorder);
                budget -= 1;
            }
            if self.game.tick < target_tick {
                return;
            }
            self.replay_target = None;
            let local_hash = self.game.fingerprint();
            if self.game.tick == target_tick && local_hash == target_hash {
                if !self.ready_sent {
                    self.enqueue(json!({"type":"ready","tick":target_tick,"hash":local_hash}));
                    self.ready_sent = true;
                }
            } else {
                self.desync(target_tick, target_hash);
            }
            return;
        }
        if !self.started || self.resync_requested.is_some() {
            return;
        }
        let n = self.pace.ticks(self.host_tick.saturating_sub(self.game.tick));
        let began = Instant::now();
        for _ in 0..n {
            self.advance_one();
            if self.resync_requested.is_some() || began.elapsed() > CATCH_UP_TIME {
                break;
            }
        }
    }
    /// When the first tick comes, once the host has given the order to start.
    pub fn opening(&self) -> Option<Instant> {
        self.opening
    }
    pub fn drain_events(&mut self) -> Vec<LanEvent> {
        self.events.drain(..).collect()
    }
    /// Cut the connection as a network failure would (for tests and tools).
    #[doc(hidden)]
    pub fn debug_cut_connection(&mut self) {
        if self.link.is_some() {
            self.link_lost("connection cut".into());
        }
    }
    fn enqueue(&mut self, value: Value) {
        let data = encode(value);
        let sent = self.link.as_ref().is_some_and(|link| link.send(data));
        if !sent && self.link.is_some() {
            self.link_lost("outbound queue limit exceeded".into());
        }
    }
}

impl Drop for LanClient {
    fn drop(&mut self) {
        self.leave();
    }
}

// ---------------------------------------------------------------------------
// Discovery

fn parse_advert(bytes: &[u8], from: SocketAddr) -> Option<LanAdvertisement> {
    let v = serde_json::from_slice::<Value>(bytes).ok()?;
    if v["type"] != "advert" || v["protocol"].as_u64() != Some(u64::from(LAN_PROTOCOL)) {
        return None;
    }
    let port = v["tcp_port"]
        .as_u64()
        .and_then(|port| u16::try_from(port).ok())
        .filter(|port| *port != 0)?;
    let players = v["players"]
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or(0);
    let capacity = v["capacity"]
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or(0);
    if !(2..=MAX_PLAYERS).contains(&capacity) || players > capacity {
        return None;
    }
    Some(LanAdvertisement {
        name: clean_name(v["name"].as_str().unwrap_or("Faultline Match")),
        map: v["map"].as_str().unwrap_or("").chars().take(40).collect(),
        players,
        capacity,
        started: v["started"].as_bool().unwrap_or(false),
        tcp_port: port,
        code: v["code"].as_str().unwrap_or("").chars().take(16).collect(),
        address: SocketAddr::new(from.ip(), port),
        room: String::new(),
    })
}

/// Non-blocking LAN game browser: call [`LanScanner::poll`] every frame.
pub struct LanScanner {
    socket: Option<UdpSocket>,
    port: u16,
    last_probe: Option<Instant>,
    found: Vec<(LanAdvertisement, Instant)>,
}

impl LanScanner {
    const PROBE_EVERY: Duration = Duration::from_secs(2);
    const FORGET_AFTER: Duration = Duration::from_secs(7);

    pub fn new(discovery_port: u16) -> Self {
        let socket = UdpSocket::bind(("0.0.0.0", 0))
            .ok()
            .filter(|s| s.set_broadcast(true).is_ok() && s.set_nonblocking(true).is_ok());
        Self {
            socket,
            port: discovery_port,
            last_probe: None,
            found: Vec::new(),
        }
    }

    /// Send a probe when due, collect answers, and return the games heard
    /// from recently, sorted by address.
    pub fn poll(&mut self) -> Vec<LanAdvertisement> {
        let Some(socket) = &self.socket else {
            return Vec::new();
        };
        if self
            .last_probe
            .is_none_or(|t| t.elapsed() >= Self::PROBE_EVERY)
        {
            let request = json!({"type":"discover","protocol":LAN_PROTOCOL}).to_string();
            let _ = socket.send_to(request.as_bytes(), ("255.255.255.255", self.port));
            let _ = socket.send_to(request.as_bytes(), ("127.0.0.1", self.port));
            self.last_probe = Some(Instant::now());
        }
        let mut buf = [0u8; 2048];
        for _ in 0..64 {
            match socket.recv_from(&mut buf) {
                Ok((n, addr)) => {
                    if let Some(advert) = parse_advert(&buf[..n], addr) {
                        let now = Instant::now();
                        match self
                            .found
                            .iter_mut()
                            .find(|(a, _)| a.address == advert.address)
                        {
                            Some(slot) => *slot = (advert, now),
                            None => self.found.push((advert, now)),
                        }
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(_) => continue,
            }
        }
        self.found
            .retain(|(_, at)| at.elapsed() < Self::FORGET_AFTER);
        let mut games: Vec<_> = self.found.iter().map(|(a, _)| a.clone()).collect();
        games.sort_by(|a, b| a.address.cmp(&b.address));
        games
    }
}

fn frame_value(f: &CommandFrame) -> Value {
    json!({"type":"command","protocol":LAN_PROTOCOL,"tick":f.tick,"player":f.player,"sequence":f.sequence,"command":command_value(&f.command)})
}
fn frame_size(f: &CommandFrame) -> usize {
    frame_value(f).to_string().len() + 1
}

/// Compress a state: the match waits while a player is sent one, and it
/// shrinks to a small part of its size.
fn pack(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    z.write_all(bytes).ok()?;
    z.finish().ok()
}

/// Undo [`pack`], up to the size a state may have.
fn unpack(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let most = MAX_SNAPSHOT_BYTES as u64;
    flate2::read::ZlibDecoder::new(bytes).take(most + 1).read_to_end(&mut out).ok()?;
    (out.len() <= MAX_SNAPSHOT_BYTES).then_some(out)
}

fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((bytes.len() + 2) / 3 * 4);
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn base64_decode(input: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() / 4 * 3);
    let mut iter = input.bytes();
    loop {
        let Some(a) = iter.next() else {
            break;
        };
        let b = iter.next()?;
        let c = iter.next()?;
        let d = iter.next()?;
        let value = |byte: u8| -> Option<u32> {
            Some(match byte {
                b'A'..=b'Z' => u32::from(byte - b'A'),
                b'a'..=b'z' => u32::from(byte - b'a' + 26),
                b'0'..=b'9' => u32::from(byte - b'0' + 52),
                b'+' => 62,
                b'/' => 63,
                _ => return None,
            })
        };
        let (a, b) = (value(a)?, value(b)?);
        out.push(((a << 2) | (b >> 4)) as u8);
        if c != b'=' {
            let c = value(c)?;
            out.push(((b << 4) | (c >> 2)) as u8);
            if d != b'=' {
                let d = value(d)?;
                out.push(((c << 6) | d) as u8);
            } else if iter.len() != 0 {
                return None;
            }
        } else if d != b'=' || iter.len() != 0 {
            return None;
        }
    }
    Some(out)
}
fn decode_frame(v: &Value) -> Option<CommandFrame> {
    Some(CommandFrame {
        tick: v["tick"].as_u64()?,
        player: usize::try_from(v["player"].as_u64()?).ok()?,
        sequence: u32::try_from(v["sequence"].as_u64()?).ok()?,
        command: parse_command(v.get("command")?)?,
    })
}
fn parse_faction(s: &str) -> Result<Faction, String> {
    Faction::from_key(s).ok_or_else(|| "unknown faction".into())
}
fn make_room() -> String {
    let mut code = make_join_code();
    code.truncate(8);
    code
}
fn make_join_code() -> String {
    const A: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let n = random_u64();
    let mut x = n;
    let mut out = String::new();
    for _ in 0..8 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        out.push(A[(x as usize) % A.len()] as char);
    }
    out
}
/// Loopback, private (RFC 1918 / unique local) or link-local addresses.
pub(crate) fn is_local(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_loopback() || v4.is_private() || v4.is_link_local(),
        IpAddr::V6(v6) => {
            let seg = v6.segments()[0];
            v6.is_loopback() || (seg & 0xfe00) == 0xfc00 || (seg & 0xffc0) == 0xfe80
                || v6.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback() || v4.is_private() || v4.is_link_local())
        }
    }
}

pub(crate) fn make_token() -> String {
    format!("{:016x}{:016x}", random_u64(), random_u64())
}
pub(crate) fn random_u64() -> u64 {
    let state = RandomState::new();
    let mut hasher = state.build_hasher();
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
        .hash(&mut hasher);
    std::process::id().hash(&mut hasher);
    Instant::now().hash(&mut hasher);
    hasher.finish()
}

/// A seat's click count as another machine reports it. It only shows in the
/// after-action report; older versions do not send it.
fn note_inputs(game: &mut Game, player: usize, n: &Value) {
    // Nobody clicks thirty times a second for long.
    let most = game.tick + 60;
    if let (Some(n), Some(p)) = (n.as_u64(), game.players.get_mut(player)) {
        p.inputs = p.inputs.max(n.min(most) as u32);
    }
}

fn command_value(c: &Command) -> Value {
    match c {
        Command::Move { ids, x, z } => json!({"k":"move","ids":ids,"x":x,"z":z}),
        Command::Attack { ids, target } => json!({"k":"attack","ids":ids,"target":target}),
        Command::AttackMove { ids, x, z } => json!({"k":"attack-move","ids":ids,"x":x,"z":z}),
        Command::Stop { ids } => json!({"k":"stop","ids":ids}),
        Command::Guard { ids, x, z, radius } => {
            json!({"k":"guard","ids":ids,"x":x,"z":z,"radius":radius})
        }
        Command::Capture { ids, objective } => {
            json!({"k":"capture","ids":ids,"objective":objective})
        }
        Command::Haul { ids, pile } => json!({"k":"haul","ids":ids,"pile":pile}),
        Command::ActivatePower { power_id, x, z } => {
            json!({"k":"power","power_id":power_id,"x":x,"z":z})
        }
        Command::Construct {
            builders,
            building_id,
            x,
            z,
            rot,
        } => json!({"k":"construct","builders":builders,"building_id":building_id,"x":x,"z":z,"rot":rot}),
        Command::Work { builders, building } => {
            json!({"k":"work","builders":builders,"building":building})
        }
        Command::Train { building, unit_id } => {
            json!({"k":"train","building":building,"unit_id":unit_id})
        }
        Command::CancelProduction { building, index } => {
            json!({"k":"cancel","building":building,"index":index})
        }
        Command::Research { building, power_id } => {
            json!({"k":"research","building":building,"power_id":power_id})
        }
        Command::Upgrade {
            building,
            upgrade_id,
        } => json!({"k":"upgrade","building":building,"upgrade_id":upgrade_id}),
        Command::Enter { ids, target } => json!({"k":"enter","ids":ids,"target":target}),
        Command::UnloadAt { ids, x, z } => json!({"k":"unload-at","ids":ids,"x":x,"z":z}),
        Command::AutoTroops { ids, on } => json!({"k":"auto-troops","ids":ids,"on":on}),
        Command::Lock { ids, on } => json!({"k":"lock","ids":ids,"on":on}),
        Command::Patrol { ids, on } => json!({"k":"patrol","ids":ids,"on":on}),
        Command::Edge { ids, at, target, on } => json!({"k":"edge","ids":ids,"at":at,"target":target,"on":on}),
        Command::Craft { ids, at, on } => json!({"k":"craft","ids":ids,"at":at,"on":on}),
        Command::Unload { carrier, one } => json!({"k":"unload","carrier":carrier,"one":one}),
        Command::Rally { building, x, z } => json!({"k":"rally","building":building,"x":x,"z":z}),
        Command::RallyPad { pad, x, z } => json!({"k":"rallypad","pad":pad,"x":x,"z":z}),
        Command::Sell { building } => json!({"k":"sell","building":building}),
        Command::Dark { building } => json!({"k":"dark","building":building}),
        Command::Firebase { building, to } => json!({"k":"firebase","building":building,"to":to}),
        Command::Convert { ids, person } => json!({"k":"convert","ids":ids,"person":person}),
        Command::Disguise { ids, on } => json!({"k":"disguise","ids":ids,"on":on}),
        Command::Spot { ids } => json!({"k":"spot","ids":ids}),
        Command::Sabotage { ids, target } => json!({"k":"sabotage","ids":ids,"target":target}),
        Command::MarkPower { power_id } => json!({"k":"pmark","id":power_id}),
        Command::Choose { id } => json!({"k":"choose","id":id}),
        Command::BuyLogistics => json!({"k":"buy-logi"}),
        Command::SellMaterial { n } => json!({"k":"sell-material","n":n}),
        Command::Mission { ids, doc, x, z } => json!({"k":"mission","ids":ids,"doc":doc,"x":x,"z":z}),
        Command::Aim { ids, x, z, fx, fz, width, attack } => {
            json!({"k":"aim","ids":ids,"x":x,"z":z,"fx":fx,"fz":fz,"w":width,"a":attack})
        }
        Command::QueueBuild { builders, building_id, x, z, rot } => {
            json!({"k":"qbuild","builders":builders,"building_id":building_id,"x":x,"z":z,"rot":rot})
        }
        Command::Sweep { ids, x, z } => json!({"k":"sweep","ids":ids,"x":x,"z":z}),
        Command::Clear { ids, x, z } => json!({"k":"clear","ids":ids,"x":x,"z":z}),
        Command::FireAt { ids, x, z } => json!({"k":"fire-at","ids":ids,"x":x,"z":z}),
        Command::Shell { site, target, at } => json!({"k":"shell","site":site,"target":target,"at":at}),
        Command::Bridge { ids, bridge, repair } => json!({"k":"bridge","ids":ids,"bridge":bridge,"repair":repair}),
        Command::Queue { cmd } => json!({"k":"queue","cmd":command_value(cmd)}),
        Command::Kit { ids, id } => json!({"k":"kit","ids":ids,"id":id}),
        Command::SpawnCatalogUnit { unit_id, x, z } => {
            json!({"k":"spawn-catalog","unit_id":unit_id,"x":x,"z":z})
        }
        Command::Spawn { x, z, spec } => {
            json!({"k":"spawn","x":x,"z":z,"spec":{"hp":spec.hp,"speed":spec.speed_milli,"damage":spec.damage,"range":spec.range_milli,"reload":spec.reload_ticks,"cost":spec.cost,"class":spec.class as u8,"damage_kind":spec.damage_kind as u8}})
        }
    }
}
/// Parses a network command. Debug spawn commands are never accepted from
/// the network, whoever sends them.
fn parse_command(v: &Value) -> Option<Command> {
    parse_any_command(v).filter(|command| !command.is_debug())
}
fn parse_any_command(v: &Value) -> Option<Command> {
    fn i32_value(value: &Value) -> Option<i32> {
        i32::try_from(value.as_i64()?).ok()
    }
    fn u32_value(value: &Value) -> Option<u32> {
        u32::try_from(value.as_u64()?).ok()
    }
    let ids = || {
        v["ids"]
            .as_array()
            .map(|a| a.iter().map(u32_value).collect::<Option<Vec<_>>>())
    };
    let builders = || {
        v["builders"]
            .as_array()
            .map(|a| a.iter().map(u32_value).collect::<Option<Vec<_>>>())
    };
    let x = || i32_value(&v["x"]);
    let z = || i32_value(&v["z"]);
    Some(match v["k"].as_str()? {
        "move" => Command::Move {
            ids: ids()??,
            x: x()?,
            z: z()?,
        },
        "attack" => Command::Attack {
            ids: ids()??,
            target: u32_value(&v["target"])?,
        },
        "attack-move" => Command::AttackMove {
            ids: ids()??,
            x: x()?,
            z: z()?,
        },
        "stop" => Command::Stop { ids: ids()?? },
        "guard" => Command::Guard {
            ids: ids()??,
            x: x()?,
            z: z()?,
            radius: i32_value(&v["radius"])?,
        },
        "capture" => Command::Capture {
            ids: ids()??,
            objective: u32_value(&v["objective"])?,
        },
        "haul" => Command::Haul {
            ids: ids()??,
            pile: if v["pile"].is_null() {
                None
            } else {
                Some(u32_value(&v["pile"])?)
            },
        },
        "power" => Command::ActivatePower {
            power_id: v["power_id"].as_str()?.to_owned(),
            x: x()?,
            z: z()?,
        },
        "construct" => Command::Construct {
            builders: builders()??,
            building_id: v["building_id"].as_str()?.to_owned(),
            x: x()?,
            z: z()?,
            rot: v["rot"].as_u64().unwrap_or(0).min(255) as u8,
        },
        "work" => Command::Work {
            builders: builders()??,
            building: u32_value(&v["building"])?,
        },
        "train" => Command::Train {
            building: u32_value(&v["building"])?,
            unit_id: v["unit_id"].as_str()?.to_owned(),
        },
        "cancel" => Command::CancelProduction {
            building: u32_value(&v["building"])?,
            index: usize::try_from(v["index"].as_u64()?).ok()?,
        },
        "research" => Command::Research {
            building: u32_value(&v["building"])?,
            power_id: v["power_id"].as_str()?.to_owned(),
        },
        "upgrade" => Command::Upgrade {
            building: u32_value(&v["building"])?,
            upgrade_id: v["upgrade_id"].as_str()?.to_owned(),
        },
        "enter" => Command::Enter {
            ids: ids()??,
            target: u32_value(&v["target"])?,
        },
        "rallypad" => Command::RallyPad {
            pad: u32_value(&v["pad"])?,
            x: x()?,
            z: z()?,
        },
        "rally" => Command::Rally {
            building: u32_value(&v["building"])?,
            x: x()?,
            z: z()?,
        },
        "sweep" => Command::Sweep {
            ids: ids()??,
            x: x()?,
            z: z()?,
        },
        "clear" => Command::Clear {
            ids: ids()??,
            x: x()?,
            z: z()?,
        },
        "fire-at" => Command::FireAt {
            ids: ids()??,
            x: x()?,
            z: z()?,
        },
        "shell" => Command::Shell {
            site: u32_value(&v["site"])?,
            target: if v["target"].is_null() { None } else { Some(u32_value(&v["target"])?) },
            at: if v["at"].is_null() { None } else { Some((i32_value(&v["at"][0])?, i32_value(&v["at"][1])?)) },
        },
        "bridge" => Command::Bridge {
            ids: ids()??,
            bridge: u32_value(&v["bridge"])?,
            repair: v["repair"].as_bool()?,
        },
        "buy-logi" => Command::BuyLogistics,
        "sell-material" => Command::SellMaterial { n: i32::try_from(v["n"].as_i64()?).ok()? },
        "aim" => Command::Aim {
            ids: ids()??,
            x: x()?,
            z: z()?,
            fx: i32_value(&v["fx"])?,
            fz: i32_value(&v["fz"])?,
            width: i32_value(&v["w"])?,
            attack: v["a"].as_bool()?,
        },
        // One level only: a queued order is a plain unit order.
        "queue" => Command::Queue {
            cmd: Box::new(parse_any_command(&v["cmd"]).filter(|c| !matches!(c, Command::Queue { .. }) && !c.is_debug())?),
        },
        "qbuild" => Command::QueueBuild {
            builders: builders()??,
            building_id: v["building_id"].as_str()?.to_owned(),
            x: x()?,
            z: z()?,
            rot: v["rot"].as_u64().unwrap_or(0).min(255) as u8,
        },
        "mission" => Command::Mission {
            ids: ids()??,
            doc: v["doc"].as_str()?.to_owned(),
            x: x()?,
            z: z()?,
        },
        "choose" => Command::Choose {
            id: v["id"].as_str()?.to_owned(),
        },
        "kit" => Command::Kit {
            ids: ids()??,
            id: v["id"].as_str()?.to_owned(),
        },
        "sell" => Command::Sell {
            building: u32_value(&v["building"])?,
        },
        "dark" => Command::Dark {
            building: u32_value(&v["building"])?,
        },
        "convert" => Command::Convert {
            ids: ids()??,
            person: u32_value(&v["person"])?,
        },
        "lock" => Command::Lock {
            ids: ids()??,
            on: v["on"].as_bool()?,
        },
        "patrol" => Command::Patrol {
            ids: ids()??,
            on: v["on"].as_bool()?,
        },
        "auto-troops" => Command::AutoTroops {
            ids: ids()??,
            on: v["on"].as_bool()?,
        },
        "disguise" => Command::Disguise {
            ids: ids()??,
            on: v["on"].as_bool()?,
        },
        "spot" => Command::Spot { ids: ids()?? },
        "sabotage" => Command::Sabotage {
            ids: ids()??,
            target: u32_value(&v["target"])?,
        },
        "firebase" => Command::Firebase {
            building: u32_value(&v["building"])?,
            to: v["to"].as_str()?.to_owned(),
        },
        "pmark" => Command::MarkPower {
            power_id: v["id"].as_str()?.to_owned(),
        },
        "unload-at" => Command::UnloadAt {
            ids: ids()??,
            x: x()?,
            z: z()?,
        },
        "edge" => Command::Edge {
            ids: ids()??,
            at: match v["at"].as_array() {
                Some(a) if a.len() == 2 => Some((i32_value(&a[0])?, i32_value(&a[1])?)),
                Some(_) => return None,
                None => None,
            },
            target: if v["target"].is_null() { None } else { Some(u32_value(&v["target"])?) },
            on: v["on"].as_bool()?,
        },
        "craft" => Command::Craft {
            ids: ids()??,
            at: match v["at"].as_array() {
                Some(a) if a.len() == 2 => Some((i32_value(&a[0])?, i32_value(&a[1])?)),
                Some(_) => return None,
                None => None,
            },
            on: v["on"].as_bool()?,
        },
        "unload" => Command::Unload {
            carrier: u32_value(&v["carrier"])?,
            one: if v["one"].is_null() {
                None
            } else {
                Some(u32_value(&v["one"])?)
            },
        },
        "spawn-catalog" => Command::SpawnCatalogUnit {
            unit_id: v["unit_id"].as_str()?.to_owned(),
            x: x()?,
            z: z()?,
        },
        "spawn" => {
            let s = &v["spec"];
            Command::Spawn {
                x: x()?,
                z: z()?,
                spec: UnitSpec {
                    hp: i32_value(&s["hp"])?,
                    speed_milli: i32_value(&s["speed"])?,
                    damage: i32_value(&s["damage"])?,
                    range_milli: i32_value(&s["range"])?,
                    reload_ticks: u32_value(&s["reload"])?,
                    cost: i32_value(&s["cost"])?,
                    class: match s["class"].as_u64()? {
                        0 => UnitClass::Infantry,
                        1 => UnitClass::LightVehicle,
                        2 => UnitClass::HeavyVehicle,
                        3 => UnitClass::Aircraft,
                        4 => UnitClass::Building,
                        _ => return None,
                    },
                    damage_kind: match s["damage_kind"].as_u64()? {
                        0 => DamageKind::None,
                        1 => DamageKind::Bullet,
                        2 => DamageKind::Autocannon,
                        3 => DamageKind::Cannon,
                        4 => DamageKind::Missile,
                        5 => DamageKind::Sam,
                        6 => DamageKind::Arty,
                        7 => DamageKind::Rocket,
                        8 => DamageKind::Bomb,
                        9 => DamageKind::Kamikaze,
                        10 => DamageKind::Laser,
                        11 => DamageKind::Thermo,
                        12 => DamageKind::Emp,
                        13 => DamageKind::Charge,
                        _ => return None,
                    },
                    splash_milli: 0,
                    min_range_milli: 0,
                    hill_milli: 0,
                    burst: 1,
                    burst_gap_ticks: 0,
                    aa: true,
                    ag: true,
                    vs_inf_milli: 1000,
                    heavy_milli: 1000,
                    top_milli: 1000,
                    bld_bonus_milli: 1000,
                    emp_ticks: 0,
                    burn_damage: 0,
                    burn_ticks: 0,
                    can_target_ground: true,
                    fire: (0, 0, 0),
                    secondary_damage: 0,
                    secondary_range_milli: 0,
                    secondary_reload_ticks: 1,
                    secondary_damage_kind: DamageKind::None,
                    secondary_splash_milli: 0,
                    secondary_aa: false,
                    secondary_ag: false,
                    secondary_hard: false,
                    secondary_soft: None,
                },
            }
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Play 60 s of ticks arriving `late(tick)` ms late and return, for the
    /// last 30 s, how often the client had nothing to run and the most ticks
    /// it ran at once.
    fn play(late: impl Fn(u64) -> u64) -> (u32, u64, Pace) {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let (mut pace, mut game, mut host, mut arrived) = (Pace::default(), 0u64, 0u64, 0u64);
        let (mut dry, mut most) = (0, 0);
        for step in 1..=1800u64 {
            let now = step * 1000 / 30;
            pace.polled();
            while host < step {
                // In order: a late tick holds up the ones behind it.
                let due = arrived.max((host + 1) * 1000 / 30 + late(host + 1));
                if due > now {
                    break;
                }
                arrived = due;
                host += 1;
                pace.arrived(host, at(due));
            }
            let n = pace.ticks(host - game);
            game += n;
            if step > 900 {
                dry += u32::from(n == 0);
                most = most.max(n);
            }
        }
        (dry, most, pace)
    }

    #[test]
    fn an_even_line_holds_nothing_back() {
        let (dry, most, pace) = play(|_| 0);
        assert_eq!((dry, most, pace.reserve), (0, 1, 0));
    }

    #[test]
    fn a_line_that_stalls_now_and_then_plays_evenly() {
        // Every four seconds something is lost and comes 200 ms later.
        let (dry, most, pace) = play(|t| if t % 120 == 0 { 200 } else { t * 7 % 20 });
        assert_eq!(dry, 0);
        assert!(most <= 2, "{most} ticks at once");
        assert!((5..=8).contains(&pace.reserve), "holds back {}", pace.reserve);
    }

    #[test]
    fn a_packed_state_comes_back_whole_and_small() {
        let g = Game::new_on_map(Config { seed: 1, half_extent_milli: 1, players: vec![PlayerConfig { faction: Faction::PLAYABLE[0], team: 0, starting_credits: 5000 }; 2] }, "dustdevil").unwrap();
        let raw = serde_json::to_vec(&g).unwrap();
        let packed = pack(&raw).unwrap();
        assert!(packed.len() * 3 < raw.len(), "{} of {}", packed.len(), raw.len());
        assert!(unpack(&packed).unwrap() == raw);
        assert!(unpack(&packed[..packed.len() / 2]).is_none());
    }

    #[test]
    fn network_commands_round_trip_and_debug_spawns_do_not() {
        let normal = vec![
            Command::Move {
                ids: vec![1, 2],
                x: -5,
                z: 7,
            },
            Command::Attack {
                ids: vec![3],
                target: 9,
            },
            Command::AttackMove {
                ids: vec![4],
                x: 1,
                z: 2,
            },
            Command::Stop { ids: vec![5] },
            Command::FireAt {
                ids: vec![6],
                x: -3,
                z: 8,
            },
            Command::Shell { site: 2, target: Some(7), at: None },
            Command::Shell { site: 2, target: None, at: Some((-5, 9)) },
            Command::Aim {
                ids: vec![1, 2],
                x: 4,
                z: -6,
                fx: -700,
                fz: 700,
                width: 24_000,
                attack: true,
            },
            Command::QueueBuild {
                builders: vec![3],
                building_id: "coalition_power".into(),
                x: 10,
                z: 12,
                rot: 18,
            },
            Command::Queue {
                cmd: Box::new(Command::AttackMove {
                    ids: vec![1, 2],
                    x: 3,
                    z: -4,
                }),
            },
            Command::Guard {
                ids: vec![6],
                x: 3,
                z: 4,
                radius: 500,
            },
            Command::Capture {
                ids: vec![7],
                objective: 2,
            },
            Command::Haul {
                ids: vec![8],
                pile: Some(1),
            },
            Command::Haul {
                ids: vec![8],
                pile: None,
            },
            Command::ActivatePower {
                power_id: "recon".into(),
                x: 10,
                z: 20,
            },
            Command::Construct {
                builders: vec![9],
                building_id: "coalition_barracks".into(),
                x: 1,
                z: 2,
                rot: 7,
            },
            Command::Work {
                builders: vec![9],
                building: 12,
            },
            Command::Train {
                building: 12,
                unit_id: "c_ranger".into(),
            },
            Command::CancelProduction {
                building: 12,
                index: 0,
            },
            Command::Enter {
                ids: vec![3, 4],
                target: 12,
            },
            Command::UnloadAt { ids: vec![12, 13], x: 5, z: -6 },
            Command::AutoTroops { ids: vec![12, 13], on: true },
            Command::Lock { ids: vec![12, 13], on: true },
            Command::Patrol { ids: vec![12, 13], on: true },
            Command::Edge { ids: vec![12, 13], at: Some((5, -6)), target: None, on: true },
            Command::Edge { ids: vec![14], at: None, target: Some(9), on: false },
            Command::Craft { ids: vec![12, 13], at: Some((5, -6)), on: true },
            Command::Craft { ids: vec![14], at: None, on: false },
            Command::Unload {
                carrier: 12,
                one: None,
            },
            Command::Unload {
                carrier: 12,
                one: Some(3),
            },
            Command::Research {
                building: 12,
                power_id: "recon".into(),
            },
            Command::Upgrade {
                building: 12,
                upgrade_id: "u_c_plates".into(),
            },
        ];
        for command in normal {
            assert_eq!(
                parse_command(&command_value(&command)),
                Some(command.clone())
            );
        }
        let debug = [
            Command::SpawnCatalogUnit {
                unit_id: "c_ranger".into(),
                x: 0,
                z: 0,
            },
            Command::Spawn {
                x: 0,
                z: 0,
                spec: crate::sim::UnitSpec::tank(),
            },
        ];
        for command in debug {
            assert!(parse_any_command(&command_value(&command)).is_some());
            assert_eq!(parse_command(&command_value(&command)), None);
        }
    }
}
