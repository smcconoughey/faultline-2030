//! Faultline 2030 — deterministic simulation foundation.
//!
//! This is an incremental simulation port. The JavaScript game remains the
//! behavioral reference while the remaining mechanics, interface and network
//! layers are implemented. Simulation state is independent of rendering.
//!
//! No OS clocks, threads, randomness from the host, or renderer calls are used.
pub mod basins;
pub mod campaign;
pub mod career;
pub mod data;
pub mod lan;
pub mod matchmaker;
pub mod network;
pub mod pool;
pub mod portmap;
pub mod replay;
pub mod shared;
pub mod sim;
pub mod signal;
pub mod terrain;
pub mod transport;
pub mod traversal;
pub use career::{Career, MatchAward};
pub use data::{CatalogCounts, GameCatalog, MapLayout, MapPoint};
pub use lan::{
    LanAdvertisement, LanClient, LanEvent, LanHost, LanScanner, MatchRules, SeatSetup, StartKind, MAX_COLORS, NO_TEAM, DEFAULT_DISCOVERY_PORT, DEFAULT_TCP_PORT, DIRECTORY_PAD,
    SEAT_RESERVATION, TAKEOVER_LEVEL,
    LAN_PROTOCOL,
};
pub use network::{CommandFrame, Lockstep};
pub use pool::{PoolMap, MAP_POOL_1V1};
pub use replay::{Playback, Recorder, Replay, ReplayInfo, ReplaySeat};
pub use portmap::{MapState, PortMapper};
pub use traversal::{Invite, PathKind, Paths, Route};
pub use matchmaker::DEFAULT_SERVICE_PORT;
pub use sim::{
    FINALE_START,
    airborne, quad_up,
    BotMemory, Command, Config, DamageKind, Entity, EntityId, EntityKind, Faction, Game, GameError,
    GameEvent, HaulPhase, Objective, PowerSlot, Research, RANK_XP, ObjectiveKind, Order, Player, PlayerConfig, ResourcePile,
    Stance, TeamVision, UnitClass, UnitSpec, Vision, TICKS_PER_SECOND, VISION_CELL, VISION_TICKS,
    Crate, CrateKind, Drops, RANKS, Strain, StrategicPoints, Mission,
    Round, Tactics, Wreck, MARK_AFTER_SECS, MARK_COST, Reveal, Perks, Dig, DigStage, Trench, BUILD_QUEUE, PlaceBlock,
    Covert, Person, Role, BatteryState, Gun, SQUAD,
};
pub use sim::battery;
pub use sim::covert;
pub use sim::theater;
pub use sim::landpad;
pub use sim::orders;
pub use terrain::TerrainMap;
