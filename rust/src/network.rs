//! Transport-independent lockstep command queue. A WebRTC/WebSocket adapter
//! can exchange these frames without putting sockets in the deterministic sim.
use crate::sim::{Command, Game, GameError};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct CommandFrame {
    pub tick: u64,
    pub player: usize,
    pub sequence: u32,
    pub command: Command,
}

#[derive(Clone, Debug, Default)]
pub struct Lockstep {
    frames: BTreeMap<u64, Vec<CommandFrame>>,
    last_sequence: BTreeMap<usize, u32>,
}

impl Lockstep {
    pub fn submit(&mut self, current_tick: u64, frame: CommandFrame) -> Result<(), GameError> {
        self.submit_with_horizon(current_tick, frame, 100_000)
    }

    /// Insert an already-authorized historical frame while replaying a bounded
    /// authoritative session log. Live transports should continue using
    /// `submit`, which limits how far commands can be queued into the future.
    pub fn submit_replay(
        &mut self,
        current_tick: u64,
        frame: CommandFrame,
    ) -> Result<(), GameError> {
        self.submit_with_horizon(current_tick, frame, u64::MAX)
    }

    fn submit_with_horizon(
        &mut self,
        current_tick: u64,
        frame: CommandFrame,
        horizon: u64,
    ) -> Result<(), GameError> {
        if frame.tick < current_tick || frame.tick > current_tick.saturating_add(horizon) {
            return Err(GameError::InvalidCommand);
        }
        if self
            .last_sequence
            .get(&frame.player)
            .is_some_and(|last| frame.sequence <= *last)
        {
            return Err(GameError::InvalidCommand);
        }
        self.last_sequence.insert(frame.player, frame.sequence);
        self.frames.entry(frame.tick).or_default().push(frame);
        Ok(())
    }

    /// Apply commands in stable player/sequence order and advance exactly one
    /// simulation tick. Missing peer frames are a caller-level pause decision.
    pub fn advance(&mut self, game: &mut Game) -> Result<Vec<(usize, GameError)>, GameError> {
        let mut rejected = Vec::new();
        if let Some(mut frames) = self.frames.remove(&game.tick) {
            frames.sort_by_key(|f| (f.player, f.sequence));
            for frame in frames {
                if let Err(error) = game.command(frame.player, frame.command) {
                    rejected.push((frame.player, error));
                }
            }
        }
        game.step();
        Ok(rejected)
    }

    /// The frames [`Self::advance`] will apply at `tick`, in that order.
    pub fn due(&self, tick: u64) -> Vec<CommandFrame> {
        let mut frames = self.frames.get(&tick).cloned().unwrap_or_default();
        frames.sort_by_key(|f| (f.player, f.sequence));
        frames
    }

    pub fn pending_frames(&self) -> usize {
        self.frames.values().map(Vec::len).sum()
    }

    pub fn queued_frames(&self) -> Vec<CommandFrame> {
        self.frames
            .values()
            .flat_map(|frames| frames.iter().cloned())
            .collect()
    }
}
