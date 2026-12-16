//! Versioned LAN lockstep host/client over TCP, with UDP discovery.
//! The socket pump is non-blocking; simulation state stays on the caller's
//! thread and remains deterministic on every peer.
use crate::network::{CommandFrame, Lockstep};
use crate::sim::{
    Command, Config, DamageKind, Faction, Game, GameError, PlayerConfig, UnitClass, UnitSpec,
};
use serde_json::{json, Value};
use std::collections::{hash_map::RandomState, VecDeque};
use std::hash::{BuildHasher, Hash, Hasher};
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const LAN_PROTOCOL: u32 = 3;
pub const DEFAULT_TCP_PORT: u16 = 20300;
pub const DEFAULT_DISCOVERY_PORT: u16 = 20301;
const MAX_LINE: usize = 16 * 1024;
const MAX_PLAYERS: usize = 16;
const MAX_PENDING_PEERS: usize = 64;
const HEARTBEAT: Duration = Duration::from_secs(3);
const PEER_TIMEOUT: Duration = Duration::from_secs(12);
const SEAT_RESERVATION: Duration = Duration::from_secs(60);
const MAX_HISTORY_FRAMES: usize = 100_000;
const MAX_HISTORY_BYTES: usize = 3 * 1024 * 1024;
const MAX_QUEUED_BYTES: usize = 16 * 1024 * 1024;
const MAX_SNAPSHOT_BYTES: usize = 8 * 1024 * 1024;
const SNAPSHOT_CHUNK_BYTES: usize = 8 * 1024;
const RESYNC_COOLDOWN: Duration = Duration::from_secs(2);
const MAX_EVENTS: usize = 4096;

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
    Disconnected(String),
    Resyncing,
    Resynced,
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
}

struct Peer {
    stream: TcpStream,
    input: Vec<u8>,
    output: VecDeque<Vec<u8>>,
    output_offset: usize,
    player: Option<usize>,
    name: String,
    resume: String,
    last_seen: Instant,
    last_heartbeat: Instant,
}

struct Seat {
    resume: String,
    connected: bool,
    reserved_until: Instant,
    ready: bool,
}

struct SnapshotBuffer {
    tick: u64,
    hash: u64,
    total_bytes: usize,
    chunks: usize,
    next_chunk: usize,
    bytes: Vec<u8>,
}

/// Match settings every peer applies to the same new game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatchRules {
    pub fog: bool,
    pub drops: bool,
    pub vp: bool,
}

impl Default for MatchRules {
    fn default() -> Self {
        Self { fog: true, drops: false, vp: false }
    }
}

impl MatchRules {
    fn json(&self) -> Value {
        json!({"fog":self.fog,"drops":self.drops,"vp":self.vp})
    }
    fn parse(v: &Value) -> Self {
        let d = Self::default();
        Self {
            fog: v["fog"].as_bool().unwrap_or(d.fog),
            drops: v["drops"].as_bool().unwrap_or(d.drops),
            vp: v["vp"].as_bool().unwrap_or(d.vp),
        }
    }
    /// Apply to a freshly made game.
    pub fn apply(&self, game: &mut Game, seed: u32) {
        game.set_fog(self.fog);
        game.set_drops(self.drops, seed);
        game.set_strategic_points(self.vp);
    }
}

pub struct LanHost {
    pub game: Game,
    pub seed: u32,
    pub rules: MatchRules,
    setup_players: Vec<PlayerConfig>,
    listener: TcpListener,
    discovery: UdpSocket,
    pub code: String,
    pub map_id: String,
    pub tcp_port: u16,
    pub discovery_port: u16,
    peers: Vec<Peer>,
    seats: Vec<Seat>,
    lockstep: Lockstep,
    history: Vec<CommandFrame>,
    history_bytes: usize,
    started: bool,
    running: bool,
    next_sequence: Vec<u32>,
    lobby: String,
    events: VecDeque<LanEvent>,
    last_resync: Option<Instant>,
    directory: Option<SocketAddr>,
    last_directory_publish: Option<Instant>,
}

impl LanHost {
    pub fn bind(
        map_id: &str,
        seed: u32,
        players: Vec<PlayerConfig>,
        tcp_port: u16,
        discovery_port: u16,
    ) -> Result<Self, String> {
        if !(2..=MAX_PLAYERS).contains(&players.len()) {
            return Err(format!("LAN matches require 2 to {MAX_PLAYERS} players"));
        }
        let game = Game::new_on_map(
            Config {
                seed,
                half_extent_milli: 120_000,
                players,
            },
            map_id,
        )
        .map_err(|e| format!("game setup: {e:?}"))?;
        let setup_players = game
            .players
            .iter()
            .map(|p| PlayerConfig {
                faction: p.faction,
                team: p.team,
                starting_credits: p.credits,
            })
            .collect();
        let listener =
            TcpListener::bind(("0.0.0.0", tcp_port)).map_err(|e| format!("TCP bind: {e}"))?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let discovery = UdpSocket::bind(("0.0.0.0", discovery_port))
            .map_err(|e| format!("UDP discovery bind: {e}"))?;
        discovery.set_nonblocking(true).map_err(|e| e.to_string())?;
        let actual_tcp = listener.local_addr().map_err(|e| e.to_string())?.port();
        let actual_udp = discovery.local_addr().map_err(|e| e.to_string())?.port();
        let now = Instant::now();
        let seat_count = game.players.len();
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
            seats: (0..seat_count)
                .map(|_| Seat {
                    resume: make_token(),
                    connected: false,
                    reserved_until: now,
                    ready: false,
                })
                .collect(),
            lockstep: Lockstep::default(),
            history: Vec::new(),
            history_bytes: 0,
            started: false,
            running: false,
            next_sequence: vec![0; seat_count],
            lobby: "Faultline LAN Match".into(),
            events: VecDeque::new(),
            last_resync: None,
            directory: None,
            last_directory_publish: None,
        })
    }

    /// Fog, supply drops and strategic points for this match; only before it
    /// starts. Joining players get the same rules.
    pub fn set_rules(&mut self, rules: MatchRules) -> Result<(), String> {
        if self.started || self.game.tick > 0 {
            return Err("the match has already started".into());
        }
        self.rules = rules;
        rules.apply(&mut self.game, self.seed);
        Ok(())
    }

    pub fn join_code(&self) -> &str {
        &self.code
    }
    pub fn is_started(&self) -> bool {
        self.running
    }
    pub fn connected_players(&self) -> usize {
        self.peers
            .iter()
            .filter(|peer| peer.player.is_some())
            .count()
            + 1
    }
    pub fn player_capacity(&self) -> usize {
        self.game.players.len()
    }
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }
    pub fn drain_events(&mut self) -> Vec<LanEvent> {
        self.events.drain(..).collect()
    }
    pub fn publish_to_directory(&mut self, address: SocketAddr) -> io::Result<()> {
        self.directory = Some(address);
        self.publish_directory()
    }

    /// Accept new peers, answer discovery probes, validate commands and flush
    /// queued writes. Call this frequently from the host event loop.
    pub fn poll(&mut self) {
        if self.directory.is_some()
            && self
                .last_directory_publish
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(10))
        {
            if let Err(error) = self.publish_directory() {
                self.record_event(LanEvent::Disconnected(format!(
                    "directory publish failed: {error}"
                )));
            }
        }
        self.answer_discovery();
        self.accept_peers();
        let mut dropped = Vec::new();
        for i in 0..self.peers.len() {
            if let Err(error) = self.read_peer(i) {
                self.record_event(LanEvent::Disconnected(format!("peer I/O: {error}")));
                dropped.push(i);
                continue;
            }
            if self.peers[i].player.is_some() && self.peers[i].last_heartbeat.elapsed() >= HEARTBEAT
            {
                self.queue(i, json!({"type":"heartbeat","protocol":LAN_PROTOCOL,"tick":self.game.tick,"hash":self.game.fingerprint()}));
                self.peers[i].last_heartbeat = Instant::now();
            }
            if self.peers[i].last_seen.elapsed() > PEER_TIMEOUT {
                dropped.push(i);
                continue;
            }
            if self.flush_peer(i).is_err() {
                dropped.push(i);
            }
        }
        dropped.sort_unstable();
        dropped.dedup();
        for index in dropped.into_iter().rev() {
            self.remove_peer(index);
        }
        self.expire_seats();
    }

    fn publish_directory(&mut self) -> io::Result<()> {
        let Some(directory) = self.directory else {
            return Ok(());
        };
        let players = self.peers.iter().filter(|p| p.player.is_some()).count() + 1;
        let message = json!({
            "type":"publish", "protocol":LAN_PROTOCOL, "name":self.lobby,
            "map":self.map_id, "players":players, "capacity":self.game.players.len(),
            "started":self.started, "tcp_port":self.tcp_port,
        });
        let result = self
            .discovery
            .send_to(message.to_string().as_bytes(), directory);
        self.last_directory_publish = Some(Instant::now());
        result.map(|_| ())
    }

    pub fn submit_local(&mut self, command: Command) -> Result<u64, GameError> {
        self.submit(0, command)
    }

    fn submit(&mut self, player: usize, command: Command) -> Result<u64, GameError> {
        if command.is_debug() {
            return Err(GameError::InvalidCommand);
        }
        if self.started && !self.running {
            return Err(GameError::InvalidCommand);
        }
        if self.history.len() >= MAX_HISTORY_FRAMES {
            return Err(GameError::InvalidCommand);
        }
        let tick = self.game.tick.saturating_add(2);
        let mut probe = self.game.clone();
        probe.command(player, command.clone())?;
        let sequence = self.next_sequence[player];
        self.next_sequence[player] = sequence.checked_add(1).ok_or(GameError::InvalidCommand)?;
        let frame = CommandFrame {
            tick,
            player,
            sequence,
            command,
        };
        if self.history_bytes.saturating_add(frame_size(&frame)) > MAX_HISTORY_BYTES {
            return Err(GameError::InvalidCommand);
        }
        self.lockstep.submit(self.game.tick, frame.clone())?;
        self.history.push(frame.clone());
        self.history_bytes += frame_size(&frame);
        self.broadcast(frame_value(&frame));
        self.record_event(LanEvent::CommandAccepted {
            player,
            tick,
            sequence,
        });
        Ok(tick)
    }

    /// Advance one fixed simulation tick, then announce the authoritative
    /// checksum. The host and clients must call this on the same 30 Hz clock.
    pub fn step(&mut self) {
        self.poll();
        if self.seats.iter().skip(1).any(|s| !s.connected || !s.ready) {
            self.running = false;
            return;
        }
        if !self.running {
            self.broadcast(json!({"type":"start","protocol":LAN_PROTOCOL,"tick":self.game.tick,"hash":self.game.fingerprint()}));
            self.started = true;
            self.running = true;
        }
        if let Err(error) = self.lockstep.advance(&mut self.game) {
            self.record_event(LanEvent::Disconnected(format!(
                "simulation step failed: {error:?}"
            )));
            self.running = false;
            return;
        }
        self.broadcast(json!({"type":"state","protocol":LAN_PROTOCOL,"tick":self.game.tick,"hash":self.game.fingerprint()}));
    }

    fn answer_discovery(&mut self) {
        let mut buf = [0u8; 1024];
        loop {
            match self.discovery.recv_from(&mut buf) {
                Ok((n, addr)) => {
                    let Ok(msg) = serde_json::from_slice::<Value>(&buf[..n]) else {
                        continue;
                    };
                    if msg["type"] == "discover"
                        && msg["protocol"].as_u64() == Some(u64::from(LAN_PROTOCOL))
                    {
                        let connected =
                            self.peers.iter().filter(|p| p.player.is_some()).count() + 1;
                        let value = json!({"type":"advert","protocol":LAN_PROTOCOL,"name":self.lobby,"map":self.map_id,"players":connected,"capacity":self.game.players.len(),"started":self.started,"tcp_port":self.tcp_port,"code":self.code});
                        let _ = self.discovery.send_to(value.to_string().as_bytes(), addr);
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => {
                    self.record_event(LanEvent::Disconnected(format!("discovery socket: {error}")));
                    break;
                }
            }
        }
    }

    fn accept_peers(&mut self) {
        loop {
            match self.listener.accept() {
                Ok((stream, _address)) => {
                    if self.peers.len() >= MAX_PENDING_PEERS {
                        let _ = stream.shutdown(std::net::Shutdown::Both);
                        continue;
                    }
                    if stream.set_nonblocking(true).is_err() {
                        continue;
                    }
                    let now = Instant::now();
                    self.peers.push(Peer {
                        stream,
                        input: Vec::new(),
                        output: VecDeque::new(),
                        output_offset: 0,
                        player: None,
                        name: String::new(),
                        resume: String::new(),
                        last_seen: now,
                        last_heartbeat: now,
                    });
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => {
                    self.record_event(LanEvent::Disconnected(format!("TCP accept: {error}")));
                    break;
                }
            }
        }
    }

    fn read_peer(&mut self, index: usize) -> io::Result<()> {
        let mut chunk = [0u8; 4096];
        loop {
            match self.peers[index].stream.read(&mut chunk) {
                Ok(0) => {
                    return Err(io::Error::new(
                        io::ErrorKind::ConnectionReset,
                        "peer closed",
                    ))
                }
                Ok(n) => {
                    self.peers[index].last_seen = Instant::now();
                    self.peers[index].input.extend_from_slice(&chunk[..n]);
                    if self.peers[index].input.len() > MAX_LINE {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "oversized frame",
                        ));
                    }
                    let mut lines = Vec::new();
                    while let Some(end) = self.peers[index].input.iter().position(|b| *b == b'\n') {
                        let line: Vec<u8> = self.peers[index].input.drain(..=end).collect();
                        lines.push(line);
                    }
                    for line in lines {
                        self.handle_message(index, &line[..line.len() - 1]);
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    fn handle_message(&mut self, index: usize, bytes: &[u8]) {
        let Ok(value) = serde_json::from_slice::<Value>(bytes) else {
            self.queue(index, json!({"type":"error","reason":"invalid-json"}));
            return;
        };
        if self.peers[index].player.is_none() {
            self.handle_hello(index, &value);
            return;
        }
        let player = self.peers[index].player.unwrap();
        if value["protocol"].as_u64() != Some(u64::from(LAN_PROTOCOL)) {
            self.queue(index, json!({"type":"error","reason":"protocol-mismatch"}));
            return;
        }
        match value["type"].as_str() {
            Some("ping") => self.queue(
                index,
                json!({"type":"pong","protocol":LAN_PROTOCOL,"tick":self.game.tick}),
            ),
            Some("command") => {
                let Some(command) = value.get("command").and_then(parse_command) else {
                    self.queue(index, json!({"type":"error","reason":"invalid-command"}));
                    return;
                };
                // A client runs behind the host by its network delay, so a
                // frame aimed at a tick the host has already simulated is
                // moved to the next host tick instead of being refused. The
                // host broadcasts the frame with its final tick before any
                // client can simulate that tick, so every peer applies it at
                // the same point.
                let tick = value["tick"]
                    .as_u64()
                    .unwrap_or(0)
                    .max(self.game.tick.saturating_add(1));
                let sequence = value["sequence"].as_u64().unwrap_or(u64::MAX);
                let Some(sequence) = sequence.try_into().ok() else {
                    self.queue(
                        index,
                        json!({"type":"error","reason":"invalid-command","recoverable":true}),
                    );
                    return;
                };
                let frame = CommandFrame {
                    tick,
                    player,
                    sequence,
                    command,
                };
                let mut probe = self.game.clone();
                if (self.started && !self.running)
                    || self.history.len() >= MAX_HISTORY_FRAMES
                    || self.history_bytes.saturating_add(frame_size(&frame)) > MAX_HISTORY_BYTES
                    || tick < self.game.tick.saturating_add(1)
                    || tick > self.game.tick.saturating_add(8)
                    || probe.command(player, frame.command.clone()).is_err()
                    || self.lockstep.submit(self.game.tick, frame.clone()).is_err()
                {
                    self.queue(index,json!({"type":"error","reason":"command-rejected","sequence":frame.sequence,"expected_sequence":self.next_sequence[player],"recoverable":true}));
                } else {
                    self.history.push(frame.clone());
                    self.history_bytes += frame_size(&frame);
                    self.next_sequence[player] =
                        self.next_sequence[player].max(frame.sequence.saturating_add(1));
                    self.record_event(LanEvent::CommandAccepted {
                        player,
                        tick,
                        sequence: frame.sequence,
                    });
                    self.broadcast(frame_value(&frame));
                }
            }
            Some("ready") => {
                let tick = value["tick"].as_u64().unwrap_or(u64::MAX);
                let hash = value["hash"].as_u64().unwrap_or(0);
                if tick == self.game.tick && hash == self.game.fingerprint() {
                    self.seats[player].ready = true;
                } else {
                    self.begin_resync(index);
                }
            }
            Some("resync") => self.begin_resync(index),
            _ => self.queue(index, json!({"type":"error","reason":"unknown-message"})),
        }
    }

    fn handle_hello(&mut self, index: usize, value: &Value) {
        if value["type"] != "hello"
            || value["protocol"].as_u64() != Some(u64::from(LAN_PROTOCOL))
            || value["code"].as_str() != Some(&self.code)
        {
            self.queue(index, json!({"type":"error","reason":"join-rejected"}));
            return;
        }
        let now = Instant::now();
        let resume = value["resume"].as_str().unwrap_or("");
        let seat = if !resume.is_empty() {
            self.seats
                .iter()
                .enumerate()
                .skip(1)
                .find(|(_, s)| s.resume == resume && !s.connected && s.reserved_until > now)
                .map(|(i, _)| i)
        } else if !self.started {
            self.seats
                .iter()
                .enumerate()
                .skip(1)
                .find(|(_, s)| !s.connected && s.reserved_until <= now)
                .map(|(i, _)| i)
        } else {
            None
        };
        let Some(player) = seat else {
            self.queue(index, json!({"type":"error","reason":"lobby-full"}));
            return;
        };
        if self.started && resume.is_empty() {
            self.queue(
                index,
                json!({"type":"error","reason":"match-already-started"}),
            );
            return;
        }
        let name = value["name"]
            .as_str()
            .unwrap_or("Commander")
            .chars()
            .take(24)
            .collect::<String>();
        self.seats[player].connected = true;
        self.seats[player].ready = false;
        self.seats[player].reserved_until = now + SEAT_RESERVATION;
        self.peers[index].player = Some(player);
        self.peers[index].name = name.clone();
        self.peers[index].resume = self.seats[player].resume.clone();
        let roster: Vec<_> = self
            .peers
            .iter()
            .filter_map(|p| p.player.map(|i| json!({"player":i,"name":p.name})))
            .collect();
        let players: Vec<_> = self
            .setup_players
            .iter()
            .map(|p| json!({"faction":p.faction.key(),"team":p.team,"credits":p.starting_credits}))
            .collect();
        self.queue(index,json!({"type":"welcome","protocol":LAN_PROTOCOL,"player":player,"resume":self.seats[player].resume,"next_sequence":self.next_sequence[player],"map":self.map_id,"seed":self.seed,"players":players,"tick":0,"roster":roster,"rules":self.rules.json()}));
        let history = self.history.clone();
        for frame in &history {
            self.queue(index, frame_value(frame));
        }
        self.queue(index, json!({"type":"replay-end","protocol":LAN_PROTOCOL,"tick":self.game.tick,"hash":self.game.fingerprint()}));
        self.record_event(LanEvent::PeerJoined { player, name });
        self.broadcast(json!({"type":"roster","protocol":LAN_PROTOCOL,"roster":roster}));
    }

    fn begin_resync(&mut self, requester: usize) {
        if self
            .last_resync
            .is_some_and(|t| t.elapsed() < RESYNC_COOLDOWN)
        {
            self.queue(requester, json!({"type":"error","reason":"resync-busy"}));
            return;
        }
        let mut snapshot_game = self.game.clone();
        snapshot_game.events.clear();
        let Ok(snapshot) = serde_json::to_vec(&snapshot_game) else {
            return;
        };
        if snapshot.len() > MAX_SNAPSHOT_BYTES {
            self.queue(
                requester,
                json!({"type":"error","reason":"snapshot-too-large"}),
            );
            return;
        }
        self.last_resync = Some(Instant::now());
        self.running = false;
        for seat in self.seats.iter_mut().skip(1) {
            if seat.connected {
                seat.ready = false;
            }
        }
        let tick = self.game.tick;
        let hash = self.game.fingerprint();
        let pending = self.lockstep.queued_frames();
        self.broadcast(json!({"type":"pause","protocol":LAN_PROTOCOL,"tick":tick,"hash":hash,"reason":"state-recovery"}));
        let players: Vec<_> = self
            .setup_players
            .iter()
            .map(|p| json!({"faction":p.faction.key(),"team":p.team,"credits":p.starting_credits}))
            .collect();
        let peers: Vec<_> = self
            .peers
            .iter()
            .enumerate()
            .filter_map(|(i, p)| p.player.map(|_| i))
            .collect();
        for index in peers {
            if let Some(peer) = self.peers.get_mut(index) {
                let partial = peer.output.front().and_then(|data| {
                    (peer.output_offset > 0).then(|| data[peer.output_offset..].to_vec())
                });
                peer.output.clear();
                if let Some(data) = partial {
                    peer.output.push_back(data);
                }
                peer.output_offset = 0;
            }
            let chunks = (snapshot.len() + SNAPSHOT_CHUNK_BYTES - 1) / SNAPSHOT_CHUNK_BYTES;
            self.queue(index, json!({"type":"snapshot-begin","protocol":LAN_PROTOCOL,"map":self.map_id,"seed":self.seed,"players":players,"tick":tick,"hash":hash,"bytes":snapshot.len(),"chunks":chunks}));
            for (chunk_index, chunk) in snapshot.chunks(SNAPSHOT_CHUNK_BYTES).enumerate() {
                self.queue(index, json!({"type":"snapshot-chunk","protocol":LAN_PROTOCOL,"index":chunk_index,"data":base64_encode(chunk)}));
            }
            self.queue(
                index,
                json!({"type":"snapshot-end","protocol":LAN_PROTOCOL}),
            );
            for frame in &pending {
                self.queue(index, frame_value(frame));
            }
        }
        self.record_event(LanEvent::Resyncing);
    }

    fn remove_peer(&mut self, index: usize) {
        if index >= self.peers.len() {
            return;
        }
        let peer = self.peers.remove(index);
        let _ = peer.stream.shutdown(std::net::Shutdown::Both);
        if let Some(player) = peer.player {
            self.seats[player].connected = false;
            self.seats[player].ready = false;
            self.seats[player].reserved_until = Instant::now() + SEAT_RESERVATION;
            self.record_event(LanEvent::PeerLeft {
                player,
                resumable: true,
            });
            self.broadcast(json!({"type":"peer-left","protocol":LAN_PROTOCOL,"player":player,"resume-seconds":60}));
            let roster: Vec<_> = self
                .peers
                .iter()
                .filter_map(|p| p.player.map(|i| json!({"player":i,"name":p.name})))
                .collect();
            self.broadcast(json!({"type":"roster","protocol":LAN_PROTOCOL,"roster":roster}));
        }
    }

    fn expire_seats(&mut self) {
        let now = Instant::now();
        let mut expired = Vec::new();
        for (i, s) in self.seats.iter_mut().enumerate().skip(1) {
            if !s.connected && s.reserved_until <= now && !s.resume.is_empty() {
                s.resume.clear();
                expired.push(i);
            }
        }
        for player in expired {
            self.record_event(LanEvent::PeerLeft {
                player,
                resumable: false,
            });
        }
    }
    fn record_event(&mut self, event: LanEvent) {
        if self.events.len() >= MAX_EVENTS {
            self.events.pop_front();
        }
        self.events.push_back(event);
    }
    fn queue(&mut self, index: usize, mut value: Value) {
        // Clients drop any message without the protocol version, so stamp it
        // on replies (errors in particular) that were built without one.
        if let Value::Object(map) = &mut value {
            map.entry("protocol").or_insert(json!(LAN_PROTOCOL));
        }
        if let Some(p) = self.peers.get_mut(index) {
            let mut data = value.to_string().into_bytes();
            data.push(b'\n');
            let queued: usize = p.output.iter().map(Vec::len).sum::<usize>() + p.output_offset;
            if data.len() <= MAX_LINE + 1 && queued.saturating_add(data.len()) <= MAX_QUEUED_BYTES {
                p.output.push_back(data);
            } else {
                p.last_seen = Instant::now() - PEER_TIMEOUT;
            }
        }
    }
    fn broadcast(&mut self, mut value: Value) {
        if let Value::Object(map) = &mut value {
            map.entry("protocol").or_insert(json!(LAN_PROTOCOL));
        }
        let mut data = value.to_string().into_bytes();
        data.push(b'\n');
        for p in &mut self.peers {
            if p.player.is_some() {
                let queued: usize = p.output.iter().map(Vec::len).sum::<usize>() + p.output_offset;
                if data.len() <= MAX_LINE + 1
                    && queued.saturating_add(data.len()) <= MAX_QUEUED_BYTES
                {
                    p.output.push_back(data.clone());
                } else {
                    p.last_seen = Instant::now() - PEER_TIMEOUT;
                }
            }
        }
    }
    fn flush_peer(&mut self, index: usize) -> io::Result<()> {
        let p = &mut self.peers[index];
        while let Some(front) = p.output.front() {
            match p.stream.write(&front[p.output_offset..]) {
                Ok(0) => {
                    return Err(io::Error::new(
                        io::ErrorKind::WriteZero,
                        "peer write closed",
                    ))
                }
                Ok(n) => {
                    p.output_offset += n;
                    if p.output_offset >= front.len() {
                        p.output.pop_front();
                        p.output_offset = 0;
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
}

pub struct LanClient {
    pub game: Game,
    pub map_id: String,
    pub player: usize,
    pub name: String,
    pub address: SocketAddr,
    pub invite_code: String,
    pub resume_token: String,
    stream: TcpStream,
    input: Vec<u8>,
    output: VecDeque<Vec<u8>>,
    output_offset: usize,
    lockstep: Lockstep,
    next_sequence: u32,
    last_seen: Instant,
    last_heartbeat: Instant,
    host_state: Option<(u64, u64)>,
    connected_players: usize,
    state_hashes: std::collections::BTreeMap<u64, u64>,
    replay_target: Option<(u64, u64)>,
    ready_sent: bool,
    started: bool,
    disconnected: bool,
    resync_requested: bool,
    retry_resync_at: Option<Instant>,
    snapshot: Option<SnapshotBuffer>,
    events: VecDeque<LanEvent>,
}

impl LanClient {
    pub fn is_started(&self) -> bool {
        self.started
    }
    pub fn connected_players(&self) -> usize {
        self.connected_players
    }
    pub fn player_capacity(&self) -> usize {
        self.game.players.len()
    }
    fn disconnect(&mut self, reason: String) {
        if !self.disconnected {
            if self.events.len() >= MAX_EVENTS {
                self.events.pop_front();
            }
            self.events.push_back(LanEvent::Disconnected(reason));
            self.disconnected = true;
            let _ = self.stream.shutdown(std::net::Shutdown::Both);
        }
    }
    fn record_event(&mut self, event: LanEvent) {
        if self.events.len() >= MAX_EVENTS {
            self.events.pop_front();
        }
        self.events.push_back(event);
    }
    fn request_resync(&mut self) {
        if !self.resync_requested && !self.disconnected {
            self.resync_requested = true;
            self.started = false;
            self.enqueue(json!({"type":"resync","protocol":LAN_PROTOCOL,"tick":self.game.tick,"hash":self.game.fingerprint()}));
            self.record_event(LanEvent::Resyncing);
        }
    }

    pub fn reconnect(&mut self, timeout: Duration) -> Result<(), String> {
        let replacement = Self::connect(
            self.address,
            &self.invite_code,
            &self.name,
            Some(&self.resume_token),
            timeout,
        )?;
        *self = replacement;
        Ok(())
    }

    pub fn discover(timeout: Duration, discovery_port: u16) -> io::Result<Vec<LanAdvertisement>> {
        let socket = UdpSocket::bind(("0.0.0.0", 0))?;
        socket.set_broadcast(true)?;
        socket.set_read_timeout(Some(Duration::from_millis(150)))?;
        let request = json!({"type":"discover","protocol":LAN_PROTOCOL}).to_string();
        let _ = socket.send_to(request.as_bytes(), ("255.255.255.255", discovery_port));
        let start = Instant::now();
        let mut found = Vec::new();
        let mut buf = [0u8; 2048];
        while start.elapsed() < timeout {
            match socket.recv_from(&mut buf) {
                Ok((n, addr)) => {
                    if let Ok(v) = serde_json::from_slice::<Value>(&buf[..n]) {
                        if v["type"] == "advert"
                            && v["protocol"].as_u64() == Some(u64::from(LAN_PROTOCOL))
                        {
                            let Some(port) = v["tcp_port"]
                                .as_u64()
                                .and_then(|port| u16::try_from(port).ok())
                                .filter(|port| *port != 0)
                            else {
                                continue;
                            };
                            let players = v["players"]
                                .as_u64()
                                .and_then(|n| usize::try_from(n).ok())
                                .unwrap_or(0);
                            let capacity = v["capacity"]
                                .as_u64()
                                .and_then(|n| usize::try_from(n).ok())
                                .unwrap_or(0);
                            if !(2..=MAX_PLAYERS).contains(&capacity) || players > capacity {
                                continue;
                            }
                            found.push(LanAdvertisement {
                                name: v["name"].as_str().unwrap_or("Faultline Match").to_owned(),
                                map: v["map"].as_str().unwrap_or("").to_owned(),
                                players,
                                capacity,
                                started: v["started"].as_bool().unwrap_or(false),
                                tcp_port: port,
                                code: v["code"].as_str().unwrap_or("").to_owned(),
                                address: SocketAddr::new(addr.ip(), port),
                            });
                        }
                    }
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
        loop {
            if start.elapsed() >= timeout {
                break;
            }
            let request =
                json!({"type":"list","protocol":LAN_PROTOCOL,"offset":offset}).to_string();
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
                    std::thread::sleep(Duration::from_millis(510));
                }
                Err(e)
                    if e.kind() == io::ErrorKind::WouldBlock
                        || e.kind() == io::ErrorKind::TimedOut => {}
                Err(e)
                    if e.kind() == io::ErrorKind::WouldBlock
                        || e.kind() == io::ErrorKind::TimedOut =>
                {
                    break
                }
                Err(e) => return Err(e),
            }
        }
        found.sort_by(|a, b| a.address.cmp(&b.address));
        found.dedup_by(|a, b| a.address == b.address);
        Ok(found)
    }

    pub fn connect(
        address: SocketAddr,
        code: &str,
        name: &str,
        resume: Option<&str>,
        timeout: Duration,
    ) -> Result<Self, String> {
        let mut stream =
            TcpStream::connect_timeout(&address, timeout).map_err(|e| e.to_string())?;
        stream
            .set_read_timeout(Some(timeout))
            .map_err(|e| e.to_string())?;
        let hello = json!({"type":"hello","protocol":LAN_PROTOCOL,"code":code,"name":name,"resume":resume.unwrap_or("")});
        stream
            .write_all(format!("{hello}\n").as_bytes())
            .map_err(|e| e.to_string())?;
        let mut line = Vec::new();
        loop {
            let mut byte = [0u8; 1];
            stream.read_exact(&mut byte).map_err(|e| e.to_string())?;
            if byte[0] == b'\n' {
                break;
            }
            if line.len() >= MAX_LINE {
                return Err("oversized welcome frame".into());
            }
            line.push(byte[0]);
        }
        let welcome: Value = serde_json::from_slice(&line).map_err(|e| e.to_string())?;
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
        let configs = welcome["players"]
            .as_array()
            .ok_or("host omitted player setup")?
            .iter()
            .map(|p| {
                Ok(PlayerConfig {
                    faction: parse_faction(p["faction"].as_str().ok_or("invalid faction")?)?,
                    team: p["team"]
                        .as_u64()
                        .and_then(|n| u8::try_from(n).ok())
                        .ok_or("invalid team")?,
                    starting_credits: p["credits"]
                        .as_i64()
                        .and_then(|n| i32::try_from(n).ok())
                        .ok_or("invalid credits")?,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let connected_players = welcome["roster"].as_array().map_or(1, Vec::len);
        let next_sequence = welcome["next_sequence"]
            .as_u64()
            .and_then(|sequence| u32::try_from(sequence).ok())
            .ok_or("host omitted valid next sequence")?;
        let mut game = Game::new_on_map(
            Config {
                seed,
                half_extent_milli: 120_000,
                players: configs,
            },
            map,
        )
        .map_err(|e| format!("map setup: {e:?}"))?;
        MatchRules::parse(&welcome["rules"]).apply(&mut game, seed);
        stream.set_nonblocking(true).map_err(|e| e.to_string())?;
        let now = Instant::now();
        Ok(Self {
            game,
            map_id: map.to_owned(),
            player: welcome["player"]
                .as_u64()
                .and_then(|n| usize::try_from(n).ok())
                .ok_or("host omitted valid seat")?,
            name: name.to_owned(),
            address,
            invite_code: code.to_owned(),
            resume_token: welcome["resume"].as_str().unwrap_or("").to_owned(),
            stream,
            input: Vec::new(),
            output: VecDeque::new(),
            output_offset: 0,
            lockstep: Lockstep::default(),
            next_sequence,
            last_seen: now,
            last_heartbeat: now,
            host_state: None,
            connected_players,
            state_hashes: std::collections::BTreeMap::new(),
            replay_target: None,
            ready_sent: false,
            started: false,
            disconnected: false,
            resync_requested: false,
            retry_resync_at: None,
            snapshot: None,
            events: VecDeque::new(),
        })
    }

    pub fn submit(&mut self, command: Command) -> Result<u64, GameError> {
        if command.is_debug() || self.disconnected || !self.started || self.resync_requested {
            return Err(GameError::InvalidCommand);
        }
        let tick = self.game.tick + 2;
        let mut probe = self.game.clone();
        probe.command(self.player, command.clone())?;
        let sequence = self.next_sequence;
        self.next_sequence = sequence.checked_add(1).ok_or(GameError::InvalidCommand)?;
        let frame = CommandFrame {
            tick,
            player: self.player,
            sequence,
            command,
        };
        let mut value = frame_value(&frame);
        value["type"] = Value::String("command".into());
        self.enqueue(value);
        Ok(tick)
    }
    pub fn poll(&mut self) {
        if self.disconnected {
            return;
        }
        let mut chunk = [0u8; 4096];
        loop {
            match self.stream.read(&mut chunk) {
                Ok(0) => {
                    self.disconnect("host closed the connection".into());
                    return;
                }
                Ok(n) => {
                    self.last_seen = Instant::now();
                    self.input.extend_from_slice(&chunk[..n]);
                    if self.input.len() > MAX_LINE {
                        self.disconnect("oversized host frame".into());
                        return;
                    }
                    while let Some(end) = self.input.iter().position(|b| *b == b'\n') {
                        let line: Vec<u8> = self.input.drain(..=end).collect();
                        self.handle(&line[..line.len() - 1]);
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => {
                    self.disconnect(e.to_string());
                    return;
                }
            }
        }
        if self.last_seen.elapsed() > PEER_TIMEOUT {
            self.disconnect("host heartbeat timed out".into());
        }
        if self.retry_resync_at.is_some_and(|at| Instant::now() >= at) && !self.disconnected {
            self.retry_resync_at = None;
            self.request_resync();
        }
        if self.last_heartbeat.elapsed() >= HEARTBEAT {
            self.enqueue(json!({"type":"ping","protocol":LAN_PROTOCOL}));
            self.last_heartbeat = Instant::now();
        }
        let _ = self.flush();
    }
    fn handle(&mut self, bytes: &[u8]) {
        let Ok(v) = serde_json::from_slice::<Value>(bytes) else {
            return;
        };
        if v["protocol"].as_u64() != Some(u64::from(LAN_PROTOCOL)) {
            self.disconnect("protocol version mismatch".into());
            return;
        }
        match v["type"].as_str() {
            Some("command") => {
                if let Some(frame) = decode_frame(&v) {
                    if self.lockstep.submit_replay(self.game.tick, frame).is_err() {
                        self.disconnect("invalid replay command sequence".into());
                    }
                }
            }
            Some("replay-end") => {
                self.replay_target = Some((
                    v["tick"].as_u64().unwrap_or(0),
                    v["hash"].as_u64().unwrap_or(0),
                ));
            }
            Some("start") => {
                let tick = v["tick"].as_u64().unwrap_or(u64::MAX);
                let hash = v["hash"].as_u64().unwrap_or(0);
                if tick == self.game.tick && hash == self.game.fingerprint() {
                    self.started = true;
                } else {
                    self.record_event(LanEvent::Desync {
                        host_tick: tick,
                        local_tick: self.game.tick,
                        host_hash: hash,
                        local_hash: self.game.fingerprint(),
                    });
                    self.request_resync();
                }
            }
            Some("pause") => {
                self.started = false;
                self.record_event(LanEvent::Resyncing);
                self.host_state = Some((
                    v["tick"].as_u64().unwrap_or(self.game.tick),
                    v["hash"].as_u64().unwrap_or(0),
                ));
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
                if bytes > MAX_SNAPSHOT_BYTES
                    || chunks > MAX_SNAPSHOT_BYTES / SNAPSHOT_CHUNK_BYTES + 1
                {
                    self.disconnect("snapshot exceeds client limit".into());
                    return;
                }
                self.snapshot = Some(SnapshotBuffer {
                    tick: v["tick"].as_u64().unwrap_or(u64::MAX),
                    hash: v["hash"].as_u64().unwrap_or(0),
                    total_bytes: bytes,
                    chunks,
                    next_chunk: 0,
                    bytes: Vec::with_capacity(bytes),
                });
                self.started = false;
                self.resync_requested = true;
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
            Some("snapshot-end") => {
                let Some(snapshot) = self.snapshot.take() else {
                    return;
                };
                if snapshot.next_chunk != snapshot.chunks
                    || snapshot.bytes.len() != snapshot.total_bytes
                {
                    self.record_event(LanEvent::Desync {
                        host_tick: snapshot.tick,
                        local_tick: self.game.tick,
                        host_hash: snapshot.hash,
                        local_hash: self.game.fingerprint(),
                    });
                    self.resync_requested = false;
                    self.request_resync();
                    return;
                }
                let Ok(game) = serde_json::from_slice::<Game>(&snapshot.bytes) else {
                    self.resync_requested = false;
                    self.request_resync();
                    return;
                };
                if game.tick != snapshot.tick || game.fingerprint() != snapshot.hash {
                    self.record_event(LanEvent::Desync {
                        host_tick: snapshot.tick,
                        local_tick: game.tick,
                        host_hash: snapshot.hash,
                        local_hash: game.fingerprint(),
                    });
                    self.resync_requested = false;
                    self.request_resync();
                    return;
                }
                self.game = game;
                self.lockstep = Lockstep::default();
                self.host_state = Some((snapshot.tick, snapshot.hash));
                self.state_hashes.clear();
                self.enqueue(json!({"type":"ready","protocol":LAN_PROTOCOL,"tick":snapshot.tick,"hash":snapshot.hash}));
                self.resync_requested = false;
                self.record_event(LanEvent::Resynced);
            }
            Some("state") | Some("heartbeat") => {
                let tick = v["tick"].as_u64().unwrap_or(0);
                let hash = v["hash"].as_u64().unwrap_or(0);
                self.host_state = Some((tick, hash));
                self.state_hashes.insert(tick, hash);
                while self.state_hashes.len() > 512 {
                    if let Some(oldest) = self.state_hashes.keys().next().copied() {
                        self.state_hashes.remove(&oldest);
                    }
                }
                if self.game.tick == tick && self.game.fingerprint() != hash {
                    self.record_event(LanEvent::Desync {
                        host_tick: tick,
                        local_tick: self.game.tick,
                        host_hash: hash,
                        local_hash: self.game.fingerprint(),
                    });
                    self.request_resync();
                }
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
            Some("roster") => {
                self.connected_players = v["roster"]
                    .as_array()
                    .map_or(self.connected_players, Vec::len);
            }
            Some("error") if v["reason"] == "resync-busy" => {
                self.resync_requested = false;
                self.retry_resync_at = Some(Instant::now() + RESYNC_COOLDOWN);
            }
            Some("error") if v["recoverable"].as_bool() == Some(true) => {
                self.record_event(LanEvent::CommandRejected(
                    v["reason"]
                        .as_str()
                        .unwrap_or("command rejected")
                        .to_owned(),
                ));
                if v["reason"] == "command-rejected" {
                    if let Some(expected) = v["expected_sequence"]
                        .as_u64()
                        .and_then(|n| u32::try_from(n).ok())
                    {
                        self.next_sequence = expected;
                    }
                    self.request_resync();
                }
            }
            Some("error") => self.disconnect(
                v["reason"]
                    .as_str()
                    .unwrap_or("host rejected message")
                    .to_owned(),
            ),
            _ => {}
        }
    }
    pub fn step(&mut self) {
        if let Some((target_tick, target_hash)) = self.replay_target {
            if self.game.tick < target_tick {
                if self.lockstep.advance(&mut self.game).is_err() {
                    self.disconnect("simulation replay failed".into());
                }
                return;
            }
            if self.game.tick == target_tick && !self.ready_sent {
                let local_hash = self.game.fingerprint();
                if local_hash == target_hash {
                    self.enqueue(json!({"type":"ready","protocol":LAN_PROTOCOL,"tick":target_tick,"hash":local_hash}));
                    let _ = self.flush();
                    self.ready_sent = true;
                    self.replay_target = None;
                } else {
                    self.record_event(LanEvent::Desync {
                        host_tick: target_tick,
                        local_tick: self.game.tick,
                        host_hash: target_hash,
                        local_hash,
                    });
                    self.replay_target = None;
                    self.request_resync();
                }
            }
            return;
        }
        if !self.started {
            return;
        }
        let Some((host_tick, _)) = self.host_state else {
            return;
        };
        if self.game.tick >= host_tick {
            return;
        }
        let _ = self.lockstep.advance(&mut self.game);
        if let Some(hash) = self.state_hashes.remove(&self.game.tick) {
            let local_hash = self.game.fingerprint();
            if local_hash != hash {
                self.record_event(LanEvent::Desync {
                    host_tick: self.game.tick,
                    local_tick: self.game.tick,
                    host_hash: hash,
                    local_hash,
                });
                self.request_resync();
                return;
            }
        }
        if let Some((tick, hash)) = self.host_state {
            if self.game.tick == tick && self.game.fingerprint() != hash {
                self.record_event(LanEvent::Desync {
                    host_tick: tick,
                    local_tick: self.game.tick,
                    host_hash: hash,
                    local_hash: self.game.fingerprint(),
                });
            }
            if self.game.tick > tick {
                self.host_state = None;
            }
        }
    }
    pub fn drain_events(&mut self) -> Vec<LanEvent> {
        self.events.drain(..).collect()
    }
    fn enqueue(&mut self, value: Value) {
        let mut bytes = value.to_string().into_bytes();
        bytes.push(b'\n');
        let queued: usize = self.output.iter().map(Vec::len).sum::<usize>() + self.output_offset;
        if queued.saturating_add(bytes.len()) <= MAX_QUEUED_BYTES {
            self.output.push_back(bytes);
        } else {
            self.disconnect("outbound queue limit exceeded".into());
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        while let Some(front) = self.output.front() {
            match self.stream.write(&front[self.output_offset..]) {
                Ok(0) => return Err(io::Error::new(io::ErrorKind::WriteZero, "host closed")),
                Ok(n) => {
                    self.output_offset += n;
                    if self.output_offset >= front.len() {
                        self.output.pop_front();
                        self.output_offset = 0;
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
}

fn frame_value(f: &CommandFrame) -> Value {
    json!({"type":"command","protocol":LAN_PROTOCOL,"tick":f.tick,"player":f.player,"sequence":f.sequence,"command":command_value(&f.command)})
}
fn frame_size(f: &CommandFrame) -> usize {
    frame_value(f).to_string().len() + 1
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
    match s {
        "coalition" => Ok(Faction::Coalition),
        "meridian" => Ok(Faction::Meridian),
        "ashfall" => Ok(Faction::Ashfall),
        _ => Err("unknown faction".into()),
    }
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
fn make_token() -> String {
    format!("{:016x}{:016x}", random_u64(), random_u64())
}
fn random_u64() -> u64 {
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
        } => json!({"k":"construct","builders":builders,"building_id":building_id,"x":x,"z":z}),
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
        Command::Unload { carrier, one } => json!({"k":"unload","carrier":carrier,"one":one}),
        Command::Rally { building, x, z } => json!({"k":"rally","building":building,"x":x,"z":z}),
        Command::Sell { building } => json!({"k":"sell","building":building}),
        Command::Dark { building } => json!({"k":"dark","building":building}),
        Command::Firebase { building, to } => json!({"k":"firebase","building":building,"to":to}),
        Command::MarkPower { power_id } => json!({"k":"pmark","id":power_id}),
        Command::Choose { id } => json!({"k":"choose","id":id}),
        Command::BuyLogistics => json!({"k":"buy-logi"}),
        Command::Mission { ids, doc, x, z } => json!({"k":"mission","ids":ids,"doc":doc,"x":x,"z":z}),
        Command::Aim { ids, x, z, fx, fz, width, attack } => {
            json!({"k":"aim","ids":ids,"x":x,"z":z,"fx":fx,"fz":fz,"w":width,"a":attack})
        }
        Command::QueueBuild { builders, building_id, x, z } => {
            json!({"k":"qbuild","builders":builders,"building_id":building_id,"x":x,"z":z})
        }
        Command::Sweep { ids, x, z } => json!({"k":"sweep","ids":ids,"x":x,"z":z}),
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
        "buy-logi" => Command::BuyLogistics,
        "aim" => Command::Aim {
            ids: ids()??,
            x: x()?,
            z: z()?,
            fx: i32_value(&v["fx"])?,
            fz: i32_value(&v["fz"])?,
            width: i32_value(&v["w"])?,
            attack: v["a"].as_bool()?,
        },
        "qbuild" => Command::QueueBuild {
            builders: builders()??,
            building_id: v["building_id"].as_str()?.to_owned(),
            x: x()?,
            z: z()?,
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
        "firebase" => Command::Firebase {
            building: u32_value(&v["building"])?,
            to: v["to"].as_str()?.to_owned(),
        },
        "pmark" => Command::MarkPower {
            power_id: v["id"].as_str()?.to_owned(),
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
                    secondary_damage: 0,
                    secondary_range_milli: 0,
                    secondary_reload_ticks: 1,
                    secondary_damage_kind: DamageKind::None,
                    secondary_splash_milli: 0,
                },
            }
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
