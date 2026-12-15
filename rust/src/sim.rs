use std::collections::BTreeMap;

pub const TICKS_PER_SECOND: u32 = 30;
pub type EntityId = u32;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Faction { Coalition, Meridian, Ashfall }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnitClass { Infantry, LightVehicle, HeavyVehicle, Aircraft, Building }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EntityKind { Unit, Building }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitSpec {
    pub hp: i32,
    /// Units per second, converted to a fixed-point delta at each tick.
    pub speed_milli: i32,
    pub damage: i32,
    pub range_milli: i32,
    pub reload_ticks: u32,
    pub cost: i32,
    pub class: UnitClass,
}

impl UnitSpec {
    pub const fn infantry() -> Self {
        Self { hp: 100, speed_milli: 5500, damage: 10, range_milli: 16000,
            reload_ticks: 12, cost: 150, class: UnitClass::Infantry }
    }
    pub const fn tank() -> Self {
        Self { hp: 800, speed_milli: 9000, damage: 80, range_milli: 24000,
            reload_ticks: 60, cost: 1200, class: UnitClass::HeavyVehicle }
    }
    pub fn valid(&self) -> bool {
        self.hp > 0 && self.speed_milli >= 0 && self.damage >= 0
            && self.range_milli >= 0 && self.reload_ticks > 0 && self.cost >= 0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    Idle,
    Move { x: i32, z: i32 },
    Attack { target: EntityId },
    AttackMove { x: i32, z: i32 },
    Guard { x: i32, z: i32, radius: i32 },
}

#[derive(Clone, Debug)]
pub struct Entity {
    pub id: EntityId,
    pub owner: usize,
    pub kind: EntityKind,
    pub x: i32,
    pub z: i32,
    pub hp: i32,
    pub spec: UnitSpec,
    pub order: Order,
    pub cooldown: u32,
}

#[derive(Clone, Debug)]
pub struct PlayerConfig {
    pub faction: Faction,
    pub team: u8,
    pub starting_credits: i32,
}

#[derive(Clone, Debug)]
pub struct Player {
    pub faction: Faction,
    pub team: u8,
    pub credits: i32,
    pub defeated: bool,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub seed: u32,
    pub players: Vec<PlayerConfig>,
    /// Playable coordinates in [-half_extent_milli, half_extent_milli].
    pub half_extent_milli: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Move { ids: Vec<EntityId>, x: i32, z: i32 },
    Attack { ids: Vec<EntityId>, target: EntityId },
    AttackMove { ids: Vec<EntityId>, x: i32, z: i32 },
    Stop { ids: Vec<EntityId> },
    Guard { ids: Vec<EntityId>, x: i32, z: i32, radius: i32 },
    Spawn { x: i32, z: i32, spec: UnitSpec },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameError {
    InvalidPlayer, InvalidConfig, InvalidCommand, Unauthorized,
    InsufficientCredits, EntityNotFound, IdExhausted,
}

/// Mulberry32, with exactly specified wrapping semantics.
/// The original JavaScript implementation is in src/util.js.
#[derive(Clone, Debug)]
pub struct Rng { state: u32 }
impl Rng {
    pub fn new(seed: u32) -> Self { Self { state: seed } }
    pub fn next_u32(&mut self) -> u32 {
        self.state = self.state.wrapping_add(0x6D2B79F5);
        let mut t = self.state;
        t = (t ^ (t >> 15)).wrapping_mul(1 | t);
        t = (t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t))) ^ t;
        t ^ (t >> 14)
    }
}

#[derive(Clone, Debug)]
pub struct Game {
    pub tick: u64,
    pub players: Vec<Player>,
    pub entities: BTreeMap<EntityId, Entity>,
    pub half_extent_milli: i32,
    pub rng: Rng,
    next_id: EntityId,
}

impl Game {
    pub fn new(cfg: Config) -> Result<Self, GameError> {
        if cfg.players.is_empty() || cfg.players.len() > 8
            || cfg.half_extent_milli <= 0 || cfg.half_extent_milli > 1_000_000
            || cfg.players.iter().any(|p| p.starting_credits < 0)
        { return Err(GameError::InvalidConfig); }
        Ok(Self {
            tick: 0,
            players: cfg.players.into_iter().map(|p| Player {
                faction: p.faction, team: p.team,
                credits: p.starting_credits, defeated: false,
            }).collect(),
            entities: BTreeMap::new(),
            half_extent_milli: cfg.half_extent_milli,
            rng: Rng::new(cfg.seed.wrapping_mul(977).wrapping_add(5)),
            next_id: 1,
        })
    }

    fn in_bounds(&self, x: i32, z: i32) -> bool {
        i64::from(x).abs() <= i64::from(self.half_extent_milli)\n            && i64::from(z).abs() <= i64::from(self.half_extent_milli)
    }

    pub fn command(&mut self, owner: usize, cmd: Command) -> Result<(), GameError> {
        if owner >= self.players.len() { return Err(GameError::InvalidPlayer); }
        match cmd {
            Command::Spawn { x, z, spec } => {
                if !self.in_bounds(x,z) || !spec.valid() { return Err(GameError::InvalidCommand); }
                if self.players[owner].credits < spec.cost { return Err(GameError::InsufficientCredits); }
                let id = self.next_id;
                self.next_id = id.checked_add(1).ok_or(GameError::IdExhausted)?;
                self.players[owner].credits -= spec.cost;
                self.entities.insert(id, Entity {
                    id, owner, kind: EntityKind::Unit, x, z, hp: spec.hp,
                    spec, order: Order::Idle, cooldown: 0,
                });
                Ok(())
            }
            cmd => {
                let (ids, order) = match cmd {
                    Command::Move { ids, x, z } => {
                        if !self.in_bounds(x,z) { return Err(GameError::InvalidCommand); }
                        (ids, Order::Move { x, z })
                    }
                    Command::AttackMove { ids, x, z } => {
                        if !self.in_bounds(x,z) { return Err(GameError::InvalidCommand); }
                        (ids, Order::AttackMove { x, z })
                    }
                    Command::Guard { ids, x, z, radius } => {
                        if !self.in_bounds(x,z) || radius < 0 || radius > self.half_extent_milli
                        { return Err(GameError::InvalidCommand); }
                        (ids, Order::Guard { x, z, radius })
                    }
                    Command::Attack { ids, target } => {
                        if !self.entities.contains_key(&target) { return Err(GameError::EntityNotFound); }
                        if self.entities[&target].owner == owner
                            || self.players[self.entities[&target].owner].team == self.players[owner].team
                        { return Err(GameError::InvalidCommand); }
                        (ids, Order::Attack { target })
                    }
                    Command::Stop { ids } => (ids, Order::Idle),
                    Command::Spawn { .. } => unreachable!(),
                };
                if ids.is_empty() || ids.len() > 80 { return Err(GameError::InvalidCommand); }
                // Validate the entire batch before mutating any entity.
                for id in &ids {
                    match self.entities.get(id) {
                        None => return Err(GameError::EntityNotFound),
                        Some(e) if e.owner != owner => return Err(GameError::Unauthorized),
                        Some(_) => {}
                    }
                }
                for id in ids {
                    if let Some(entity) = self.entities.get_mut(&id) {
                        entity.order = order.clone();
                    }
                }
                Ok(())
            }
        }
    }

    /// Integer-only integration prevents platform-specific floating point drift.
    /// Coordinates and speed are in thousandths of a map unit.
    pub fn step(&mut self) {
        let mut damage: BTreeMap<EntityId, i32> = BTreeMap::new();
        let snapshot = self.entities.clone();
        for entity in self.entities.values_mut() {
            if entity.cooldown > 0 { entity.cooldown -= 1; }
            match entity.order.clone() {
                Order::Move { x, z } | Order::AttackMove { x, z } => {
                    move_toward(entity, x, z);
                }
                Order::Guard { x, z, radius } => {
                    let dx = i64::from(x) - i64::from(entity.x);
                    let dz = i64::from(z) - i64::from(entity.z);
                    if dx*dx + dz*dz > i64::from(radius)*i64::from(radius) {
                        move_toward(entity, x, z);
                    }
                }
                Order::Attack { target } => {
                    if let Some(other) = snapshot.get(&target) {
                        let dx = i64::from(entity.x) - i64::from(other.x);
                        let dz = i64::from(entity.z) - i64::from(other.z);
                        let range = i64::from(entity.spec.range_milli);
                        if dx*dx + dz*dz <= range*range {
                            if entity.cooldown == 0 {
                                *damage.entry(target).or_default() += entity.spec.damage;
                                entity.cooldown = entity.spec.reload_ticks;
                            }
                        } else { move_toward(entity, other.x, other.z); }
                    } else { entity.order = Order::Idle; }
                }
                Order::Idle => {}
            }
        }
        for (id, amount) in damage {
            if let Some(e) = self.entities.get_mut(&id) { e.hp = e.hp.saturating_sub(amount); }
        }
        self.entities.retain(|_, e| e.hp > 0);
        self.tick += 1;
    }

    /// Stable state fingerprint for deterministic replay comparisons.
    pub fn fingerprint(&self) -> u64 {
        let mut h = 0xcbf29ce484222325u64;
        fn mix(h: &mut u64, v: u64) { *h = (*h ^ v).wrapping_mul(0x100000001b3); }
        mix(&mut h, self.tick);
        for p in &self.players {
            mix(&mut h, p.credits as u64);
            mix(&mut h, u64::from(p.team));
        }
        for e in self.entities.values() {
            for v in [e.id as u64,e.owner as u64,e.x as u64,e.z as u64,
                      e.hp as u64,e.cooldown as u64] { mix(&mut h, v); }
        }
        h
    }
}

fn move_toward(e: &mut Entity, x: i32, z: i32) {
    let dx = i64::from(x) - i64::from(e.x);
    let dz = i64::from(z) - i64::from(e.z);
    let length = isqrt((dx*dx + dz*dz) as u64) as i64;
    let max_step = i64::from(e.spec.speed_milli) / i64::from(TICKS_PER_SECOND);
    if length == 0 || max_step == 0 { return; }
    if length <= max_step {
        e.x = x; e.z = z;
        if matches!(e.order, Order::Move { .. } | Order::AttackMove { .. }) {
            e.order = Order::Idle;
        }
    } else {
        e.x = (i64::from(e.x) + dx * max_step / length) as i32;
        e.z = (i64::from(e.z) + dz * max_step / length) as i32;
    }
}

fn isqrt(n: u64) -> u64 {
    if n < 2 { return n; }
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x { x = y; y = (x + n / x) / 2; }
    x
}
