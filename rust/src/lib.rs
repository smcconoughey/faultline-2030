//! Faultline 2030 — deterministic simulation foundation.
//!
//! This is an incremental port. The JavaScript game remains the behavioral
//! reference until its factions, maps, combat, economy, AI and network protocol
//! have parity tests. All simulation state is independent of rendering.
//!
//! No OS clocks, threads, randomness from the host, or renderer calls are used.
pub mod sim;
pub use sim::{
    Command, Config, Entity, EntityId, EntityKind, Faction, Game, GameError,
    Order, Player, PlayerConfig, TICKS_PER_SECOND, UnitClass, UnitSpec,
};
