//! Match replays: the starting state, every order in the order it was
//! applied, and which seats the computer played. The simulation is
//! deterministic, so playing the orders back on the starting state rebuilds
//! the match exactly; checksums taken while recording catch a replay made by
//! a different build of the game.
//!
//! A [`Recorder`] is fed by whatever drives the match (a skirmish, a LAN host
//! or a LAN guest). [`Playback`] runs a finished [`Replay`] and can seek in
//! both directions: it keeps a copy of the state every
//! [`KEYFRAME_TICKS`] so going back does not start over from the beginning.
use crate::sim::{Command, Game, TICKS_PER_SECOND};
use serde::{Deserialize, Serialize};

/// Bumped when the file layout changes.
pub const REPLAY_FORMAT: u32 = 1;
/// A checksum of the state is kept this often while recording.
pub const CHECK_TICKS: u64 = 10 * TICKS_PER_SECOND as u64;
/// Playback keeps a copy of the state this often for seeking back.
pub const KEYFRAME_TICKS: u64 = 30 * TICKS_PER_SECOND as u64;

/// One order as the simulation received it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ReplayOrder {
    pub tick: u64,
    pub player: usize,
    pub cmd: Command,
}

/// Computer seats from `tick` on: `(seat, from_tick, level)`, the same shape
/// LAN play uses.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AiSchedule {
    pub tick: u64,
    pub seats: Vec<(usize, u64, u8)>,
}

/// How a seat shows in the replay list and the observer panel.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct ReplaySeat {
    pub name: String,
    pub color: usize,
    /// Faction key (see [`crate::Faction::key`]).
    pub faction: String,
    pub team: u8,
    pub general: String,
    /// Computer level when a bot played the seat from the start.
    #[serde(default)]
    pub ai: Option<u8>,
}

/// What the replay list shows without loading the match.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct ReplayInfo {
    pub map: String,
    pub seats: Vec<ReplaySeat>,
    /// Seconds since 1970 when the match was saved.
    pub saved: u64,
    /// Last tick recorded.
    pub ticks: u64,
    /// Winning team, if the match ended with one.
    pub win_team: Option<u8>,
    /// The seat that recorded it (`None` when observing).
    pub recorded_by: Option<usize>,
    /// "Skirmish", "LAN host", "LAN guest"...
    pub kind: String,
    /// Build that recorded it (e.g. the crate version and git commit).
    pub build: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Replay {
    pub format: u32,
    pub info: ReplayInfo,
    /// The state the recording starts from (tick 0 for a skirmish; a guest
    /// that joined late starts later).
    pub start: Game,
    /// Skirmish orders go in before the computer seats think each tick; LAN
    /// play runs the computer seats first.
    pub ai_first: bool,
    pub ai: Vec<AiSchedule>,
    pub orders: Vec<ReplayOrder>,
    /// `(tick, fingerprint)` at the start of that tick.
    pub checks: Vec<(u64, u64)>,
    /// States the recording jumped to (a LAN guest resyncing with the host).
    #[serde(default)]
    pub jumps: Vec<Game>,
}

impl Replay {
    pub fn start_tick(&self) -> u64 {
        self.start.tick
    }
    pub fn end_tick(&self) -> u64 {
        self.info.ticks.max(self.start.tick)
    }
    pub fn to_json(&self) -> Result<Vec<u8>, String> {
        serde_json::to_vec(self).map_err(|e| e.to_string())
    }
    pub fn from_json(bytes: &[u8]) -> Result<Self, String> {
        let r: Self = serde_json::from_slice(bytes).map_err(|e| format!("not a replay: {e}"))?;
        if r.format > REPLAY_FORMAT {
            return Err("This replay was saved by a newer version of the game.".into());
        }
        Ok(r)
    }
    /// The header alone, read without building the starting state.
    pub fn info_from_json(bytes: &[u8]) -> Result<ReplayInfo, String> {
        #[derive(Deserialize)]
        struct Head {
            info: ReplayInfo,
        }
        serde_json::from_slice::<Head>(bytes).map(|h| h.info).map_err(|e| format!("not a replay: {e}"))
    }
    fn ai_at(&self, tick: u64) -> &[(usize, u64, u8)] {
        self.ai.iter().rev().find(|s| s.tick <= tick).map_or(&[], |s| s.seats.as_slice())
    }
}

/// Builds a [`Replay`] while a match runs. A saved game keeps it, so the
/// replay of a match carried on later still starts at the beginning.
#[derive(Serialize, Deserialize, Clone)]
pub struct Recorder {
    replay: Replay,
    next_check: u64,
}

impl Recorder {
    /// Start from `game` as it is now, before this tick's orders.
    pub fn start(game: &Game, ai_first: bool) -> Self {
        let mut start = game.clone();
        start.events.clear();
        let tick = start.tick;
        Self {
            replay: Replay {
                format: REPLAY_FORMAT,
                info: ReplayInfo { ticks: tick, ..ReplayInfo::default() },
                start,
                ai_first,
                ai: Vec::new(),
                orders: Vec::new(),
                checks: vec![(tick, game.fingerprint())],
                jumps: Vec::new(),
            },
            next_check: tick + CHECK_TICKS,
        }
    }
    pub fn start_tick(&self) -> u64 {
        self.replay.start.tick
    }
    /// An order about to be applied at `tick`.
    pub fn order(&mut self, tick: u64, player: usize, cmd: &Command) {
        self.replay.orders.push(ReplayOrder { tick, player, cmd: cmd.clone() });
    }
    /// The computer seats in use at `tick`; only changes are stored.
    pub fn ai(&mut self, tick: u64, seats: &[(usize, u64, u8)]) {
        if self.replay.ai.last().is_some_and(|s| s.seats == seats) {
            return;
        }
        self.replay.ai.push(AiSchedule { tick, seats: seats.to_vec() });
    }
    /// After a tick was stepped.
    pub fn stepped(&mut self, game: &Game) {
        self.replay.info.ticks = game.tick;
        if game.tick >= self.next_check {
            self.replay.checks.push((game.tick, game.fingerprint()));
            self.next_check = game.tick + CHECK_TICKS;
        }
    }
    /// The state was replaced from outside (a resync): play jumps to it.
    pub fn jumped(&mut self, game: &Game) {
        let mut g = game.clone();
        g.events.clear();
        // Orders queued for ticks the jump skipped never ran.
        let tick = g.tick;
        self.replay.orders.retain(|o| o.tick < tick);
        self.replay.checks.retain(|c| c.0 < tick);
        self.replay.jumps.retain(|j| j.tick < tick);
        self.replay.checks.push((tick, g.fingerprint()));
        self.replay.info.ticks = tick;
        self.next_check = tick + CHECK_TICKS;
        self.replay.jumps.push(g);
    }
    pub fn ticks(&self) -> u64 {
        self.replay.info.ticks.saturating_sub(self.replay.start.tick)
    }
    /// A copy of the replay so far, with this header.
    pub fn snapshot(&self, mut info: ReplayInfo, game: &Game) -> Replay {
        let mut r = self.replay.clone();
        info.ticks = self.replay.info.ticks;
        info.win_team = info.win_team.or(game.win_team);
        r.info = info;
        r
    }
}

/// Plays a [`Replay`] back.
pub struct Playback {
    pub replay: Replay,
    pub game: Game,
    /// Index of the next order to apply.
    next: usize,
    /// The first tick whose checksum did not match, if any.
    pub desync: Option<u64>,
    keyframes: Vec<(Game, usize)>,
}

impl Playback {
    pub fn new(replay: Replay) -> Self {
        let mut game = replay.start.clone();
        game.events.clear();
        let mut p = Self { game, next: 0, desync: None, keyframes: Vec::new(), replay };
        p.keyframes.push((p.game.clone(), 0));
        p
    }
    pub fn tick(&self) -> u64 {
        self.game.tick
    }
    pub fn end_tick(&self) -> u64 {
        self.replay.end_tick()
    }
    pub fn finished(&self) -> bool {
        self.game.tick >= self.end_tick()
    }
    /// Run one tick the way the match ran it. Returns false at the end.
    pub fn step(&mut self) -> bool {
        if self.finished() {
            return false;
        }
        let tick = self.game.tick;
        if self.replay.ai_first {
            self.run_ai(tick);
            self.apply_orders(tick);
        } else {
            self.apply_orders(tick);
            self.run_ai(tick);
        }
        self.game.step();
        // A guest that resynced picked up the host's state here.
        if let Some(j) = self.replay.jumps.iter().find(|j| j.tick == self.game.tick) {
            let events = std::mem::take(&mut self.game.events);
            self.game = j.clone();
            self.game.events = events;
        }
        let now = self.game.tick;
        if self.desync.is_none() {
            if let Ok(i) = self.replay.checks.binary_search_by_key(&now, |c| c.0) {
                if self.replay.checks[i].1 != self.game.fingerprint() {
                    self.desync = Some(now);
                }
            }
        }
        if now.is_multiple_of(KEYFRAME_TICKS) && self.keyframes.last().is_none_or(|k| k.0.tick < now) {
            let mut k = self.game.clone();
            k.events.clear();
            self.keyframes.push((k, self.next));
        }
        true
    }
    fn apply_orders(&mut self, tick: u64) {
        while let Some(o) = self.replay.orders.get(self.next) {
            if o.tick > tick {
                break;
            }
            if o.tick == tick {
                let _ = self.game.command(o.player, o.cmd.clone());
            }
            self.next += 1;
        }
    }
    fn run_ai(&mut self, tick: u64) {
        let seats = self.replay.ai_at(tick).to_vec();
        for (player, from, level) in seats {
            if tick >= from {
                let _ = self.game.ai_step(player, level);
            }
        }
    }
    /// Go to `tick` (clamped to the recording). Going back restarts from
    /// the nearest kept state; going forward runs at most `budget` ticks and
    /// returns false when it has more to do (call again next frame).
    pub fn seek(&mut self, tick: u64, budget: u64) -> bool {
        let tick = tick.clamp(self.replay.start_tick(), self.end_tick());
        if tick < self.game.tick {
            let (k, next) = self
                .keyframes
                .iter()
                .rev()
                .find(|k| k.0.tick <= tick)
                .cloned()
                .unwrap_or_else(|| (self.keyframes[0].0.clone(), 0));
            self.game = k;
            self.next = next;
        }
        let mut n = 0;
        while self.game.tick < tick && n < budget {
            self.step();
            self.game.events.clear();
            n += 1;
        }
        self.game.tick >= tick
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Config, Faction, PlayerConfig};

    #[test]
    fn info_reads_without_the_state() {
        let g = Game::new_on_map_at(
            Config {
                seed: 1,
                half_extent_milli: 1,
                players: vec![
                    PlayerConfig { faction: Faction::PLAYABLE[0], team: 0, starting_credits: 5000 },
                    PlayerConfig { faction: Faction::PLAYABLE[1], team: 1, starting_credits: 5000 },
                ],
            },
            "dustdevil",
            &[],
        )
        .unwrap();
        let r = Recorder::start(&g, false);
        let info = ReplayInfo { map: "dustdevil".into(), kind: "Skirmish".into(), ..Default::default() };
        let bytes = r.snapshot(info, &g).to_json().unwrap();
        let head = Replay::info_from_json(&bytes).unwrap();
        assert_eq!(head.map, "dustdevil");
        assert_eq!(head.kind, "Skirmish");
    }
}
