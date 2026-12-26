//! Bridges: heavy fire brings them down, builders put them back.
//!
//! Every connected run of bridge-deck cells in the match's terrain is one
//! [`Bridge`] with its own health. Shells, rockets, bombs, missiles and
//! charges that land on a deck wear it down, and units told to strike a
//! bridge fire on it directly. At zero it falls: its cells turn to open
//! water (blocker [`BROKEN`]) that nothing on the ground can cross, and
//! whatever stood on the deck goes into the river. Builders (dozers,
//! tractors, work crews) sent to a bridge rebuild it, paying as they go,
//! and patch up one that is only damaged. So do engineers, recovery vehicles
//! and, slowest of all, line infantry, so that nobody is stuck without a
//! builder (`span` in data.js). Boats pass under a bridge whether it stands
//! or not.
//!
//! The state lives in [`Game::bridges`] and the terrain's blocker codes, so
//! it travels in snapshots and every peer does the same from the same
//! ticks. Integer maths only.
use super::{
    clearing::is_builder, naval, Entity, EntityId, EntityKind, Game, GameError, GameEvent, Order,
    UnitClass, TICKS_PER_SECOND,
};
use crate::terrain::{TerrainMap, BRIDGE, BROKEN};
use crate::DamageKind;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// `Fired::target` of a shot at a bridge (there is no entity to name).
pub const BRIDGE_TARGET: EntityId = EntityId::MAX;
/// Credits to rebuild a fallen bridge from nothing; patching damage costs
/// the same share of it as the share of health put back.
pub const REBUILD_COST: i32 = 400;
/// Seconds one dozer takes to rebuild a fallen bridge (the others take
/// longer, see [`bridge_work`]); several together are quicker.
pub const REBUILD_SECS: i32 = 24;
/// A builder works a bridge from within this of its nearest deck cell.
const REACH: i64 = 5_500;
/// Payment comes in this many instalments over a whole rebuild.
const CHUNKS: i32 = 20;
/// Credits for one of them.
pub const INSTALMENT: i32 = REBUILD_COST / CHUNKS;
/// Weapons that do less than this (thousandths) of their damage to
/// structures leave a bridge alone (rifles, lasers, SAMs).
const MIN_VS_STRUCTURE: i32 = 300;

/// One bridge on the map.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Bridge {
    /// Its deck cells (`cz * n + cx`), sorted.
    pub cells: Vec<u32>,
    /// Middle of the deck.
    pub at: (i32, i32),
    pub hp: i32,
    pub max_hp: i32,
    /// Fallen: the deck cells are open water until it is rebuilt (`hp`
    /// counts the rebuild up to `max_hp`).
    pub down: bool,
    /// Health already paid for by the builders working it.
    #[serde(default)]
    pub paid: i32,
    /// Tick it last fell or was rebuilt.
    #[serde(default)]
    pub changed: u64,
}

impl Bridge {
    pub fn has(&self, cell: u32) -> bool {
        self.cells.binary_search(&cell).is_ok()
    }

    /// Whether builders would have anything to do on it.
    pub fn needs_work(&self) -> bool {
        self.down || self.hp < self.max_hp
    }

    /// Health one instalment pays for.
    fn chunk(&self) -> i32 {
        (self.max_hp + CHUNKS - 1) / CHUNKS
    }

    /// What it still costs to make it whole.
    pub fn bill(&self) -> i32 {
        let open = (self.max_hp - self.paid).max(0);
        (open + self.chunk() - 1) / self.chunk() * INSTALMENT
    }
}

/// How fast a unit works on a bridge, in thousandths of what a dozer does
/// (`None`: not at all). `span` in data.js, or what its trade says.
pub fn bridge_work(e: &Entity) -> Option<i32> {
    let d = super::abilities::unit_def(e).filter(|_| e.kind == EntityKind::Unit)?;
    if let Some(k) = d["span"].as_f64() {
        return Some((k * 1000.0).round() as i32);
    }
    let on_foot = e.spec.class == UnitClass::Infantry;
    if is_builder(e) {
        return Some(if on_foot { 400 } else { 1000 });
    }
    super::json_truthy(&d["eng"]).then_some(400)
}

/// Every bridge in a terrain: connected (8-way) runs of deck cells.
pub fn find(t: &TerrainMap) -> Vec<Bridge> {
    let n = t.n;
    let blk = t.blockers();
    let mut seen = vec![false; n * n];
    let mut out = Vec::new();
    for start in 0..n * n {
        if seen[start] || blk[start] != BRIDGE {
            continue;
        }
        let mut cells = Vec::new();
        let mut stack = vec![start];
        seen[start] = true;
        while let Some(i) = stack.pop() {
            cells.push(i as u32);
            let (cx, cz) = ((i % n) as i32, (i / n) as i32);
            for dz in -1..=1 {
                for dx in -1..=1 {
                    let (x, z) = (cx + dx, cz + dz);
                    if x < 0 || z < 0 || x >= n as i32 || z >= n as i32 {
                        continue;
                    }
                    let j = z as usize * n + x as usize;
                    if !seen[j] && blk[j] == BRIDGE {
                        seen[j] = true;
                        stack.push(j);
                    }
                }
            }
        }
        if cells.len() < 3 {
            continue;
        }
        cells.sort_unstable();
        let (mut sx, mut sz) = (0i64, 0i64);
        for &c in &cells {
            let (x, z) = t.cell_center((c as usize % n) as i32, (c as usize / n) as i32);
            sx += i64::from(x);
            sz += i64::from(z);
        }
        let k = cells.len() as i64;
        let max_hp = (3_000 + 10 * cells.len() as i32).min(5_000);
        out.push(Bridge {
            at: ((sx / k) as i32, (sz / k) as i32),
            cells,
            hp: max_hp,
            max_hp,
            down: false,
            paid: max_hp,
            changed: 0,
        });
    }
    out
}

/// A unit's share of its primary weapon's damage that a structure takes,
/// thousandths (0 when it cannot hurt a bridge).
fn vs_structure(e: &Entity) -> i32 {
    if e.spec.damage <= 0 || !e.spec.ag {
        return 0;
    }
    let m = super::damage_multiplier_milli(e.spec.damage_kind, UnitClass::Building);
    if m < MIN_VS_STRUCTURE {
        0
    } else {
        m * e.spec.bld_bonus_milli.max(0) / 1000
    }
}

/// Whether a unit can be told to strike a bridge: armed with something
/// heavy, on the ground (aircraft and ships are left to their own fire).
pub fn can_strike(e: &Entity) -> bool {
    e.kind == EntityKind::Unit
        && e.spec.class != UnitClass::Aircraft
        && !naval::is_naval(e)
        && vs_structure(e) > 0
}

/// Blast kinds that hurt a deck they land on, and how hard for a blast of
/// unknown strength `r` milli-units across (powers' bombs and the like).
fn blast_damage(kind: DamageKind, r: i32) -> i32 {
    let per_m = match kind {
        DamageKind::Bomb | DamageKind::Thermo | DamageKind::Charge => 120,
        DamageKind::Arty | DamageKind::Rocket | DamageKind::Kamikaze | DamageKind::None => 60,
        DamageKind::Missile | DamageKind::Cannon => 30,
        _ => 0,
    };
    per_m * r / 1000
}

impl Game {
    /// The bridges of the map (built when the match starts).
    pub(crate) fn init_bridges(&mut self) {
        self.bridges = self.terrain.as_ref().map(find).unwrap_or_default();
    }

    /// The bridge whose deck (standing or fallen) is under or right beside
    /// a point, if any.
    pub fn bridge_at(&self, x: i32, z: i32) -> Option<usize> {
        let t = self.terrain.as_ref()?;
        let (cx, cz) = t.world_cell(x, z);
        let n = t.n as i32;
        for dz in -1..=1 {
            for dx in -1..=1 {
                let (a, b) = (cx + dx, cz + dz);
                if a < 0 || b < 0 || a >= n || b >= n {
                    continue;
                }
                let c = (b * n + a) as u32;
                if let Some(i) = self.bridges.iter().position(|br| br.has(c)) {
                    return Some(i);
                }
            }
        }
        None
    }

    /// Centre of the bridge's deck cell nearest (x, z), and the distance
    /// to it squared.
    fn nearest_deck(&self, i: usize, x: i32, z: i32) -> Option<((i32, i32), i64)> {
        let t = self.terrain.as_ref()?;
        let n = t.n;
        self.bridges
            .get(i)?
            .cells
            .iter()
            .map(|&c| {
                let p = t.cell_center((c as usize % n) as i32, (c as usize / n) as i32);
                (p, i64::from(p.0 - x).pow(2) + i64::from(p.1 - z).pow(2))
            })
            .min_by_key(|&(_, d)| d)
    }

    /// Send units to bridge `bridge`: whoever of `owner`'s can work on it to
    /// rebuild or patch it (`repair`), or units with heavy weapons to strike it.
    pub(crate) fn order_bridge(
        &mut self,
        owner: usize,
        ids: &[EntityId],
        bridge: u32,
        repair: bool,
    ) -> Result<(), GameError> {
        if ids.is_empty() || ids.len() > super::MAX_ORDER_IDS {
            return Err(GameError::InvalidCommand);
        }
        let Some(b) = self.bridges.get(bridge as usize) else {
            return Err(GameError::InvalidCommand);
        };
        if (repair && !b.needs_work()) || (!repair && b.down) {
            return Err(GameError::InvalidCommand);
        }
        let mut any = false;
        for id in ids {
            let Some(e) = self.entities.get_mut(id) else {
                continue;
            };
            let fits = if repair { bridge_work(e).is_some() } else { can_strike(e) };
            if e.owner != owner || e.inside.is_some() || !fits {
                continue;
            }
            e.order = Order::Bridge { bridge, repair };
            e.tac.queue.clear();
            e.tac.clear_at = None;
            e.tac.clear_go = None;
            e.tac.clear_ticks = 0;
            e.tac.clear_stall = 0;
            e.resume = None;
            e.path.clear();
            e.path_index = 0;
            e.path_target = None;
            e.path_retry = 0;
            any = true;
        }
        if any {
            Ok(())
        } else {
            Err(GameError::InvalidCommand)
        }
    }

    /// Units on a bridge order: walk up to it, then rebuild or fire on it.
    pub(crate) fn update_bridges(&mut self) {
        let ids: Vec<EntityId> = self
            .entities
            .values()
            .filter(|e| matches!(e.order, Order::Bridge { .. }))
            .map(|e| e.id)
            .collect();
        let tick = self.tick;
        for id in ids {
            let Some(e) = self.entities.get(&id) else {
                continue;
            };
            let Order::Bridge { bridge, repair } = e.order else {
                continue;
            };
            let i = bridge as usize;
            let done =
                self.bridges
                    .get(i)
                    .is_none_or(|b| if repair { !b.needs_work() } else { b.down });
            if done || e.inside.is_some() {
                let e = self.entities.get_mut(&id).expect("listed above");
                e.order = Order::Idle;
                e.tac.clear_go = None;
                e.tac.clear_at = None;
                continue;
            }
            let (x, z) = (e.x, e.z);
            let Some((deck, d)) = self.nearest_deck(i, x, z) else {
                continue;
            };
            let reach = if repair {
                REACH
            } else {
                i64::from(e.spec.range_milli) + 1_000
            };
            let stalled = e.tac.clear_stall >= TICKS_PER_SECOND * 2 && d <= (reach * 2).pow(2);
            if d <= reach.pow(2) || stalled {
                let e = self.entities.get_mut(&id).expect("listed above");
                e.tac.clear_at = Some(deck);
                e.tac.clear_go = None;
                e.path.clear();
                e.path_index = 0;
                e.path_target = None;
                if repair {
                    self.rebuild_tick(i, id);
                } else if e.cooldown == 0 {
                    e.cooldown = e.spec.reload_ticks.max(1);
                    e.fired_at = Some(tick);
                    let (kind, splash) = (e.spec.damage_kind, e.spec.splash_milli);
                    let amount = e.spec.damage * vs_structure(e) / 1000;
                    self.events.push(GameEvent::Fired {
                        by: id,
                        target: BRIDGE_TARGET,
                        kind,
                        splash_milli: splash,
                        from: (x, z),
                        to: deck,
                        flight: 0,
                        round: 0,
                    });
                    self.hurt_bridge(i, amount);
                }
                continue;
            }
            // Walk to the open ground nearest the deck (a builder at a
            // fallen bridge stands on the bank at its end).
            let infantry = e.spec.class == UnitClass::Infantry;
            let t = self.terrain.as_ref().expect("bridges need terrain");
            let goal = if repair || self.bridges[i].down {
                let (cx, cz) = t.world_cell(deck.0, deck.1);
                t.nearest_walkable(cx, cz, infantry, 12)
                    .filter(|&(a, b)| !t.bridge_cell(a, b))
                    .map_or(deck, |(a, b)| t.cell_center(a, b))
            } else {
                deck
            };
            let e = self.entities.get_mut(&id).expect("listed above");
            if e.tac.clear_at == Some(deck) && e.tac.clear_go.is_some() {
                if d >= e.tac.clear_best {
                    e.tac.clear_stall += 1;
                } else {
                    e.tac.clear_stall = 0;
                    e.tac.clear_best = d;
                }
            } else {
                e.tac.clear_stall = 0;
                e.tac.clear_best = d;
            }
            e.tac.clear_at = Some(deck);
            e.tac.clear_go = Some(goal);
        }
    }

    /// One builder's tick of work on bridge `i`: health back, paid for in
    /// instalments as it goes (no money, no work).
    fn rebuild_tick(&mut self, i: usize, id: EntityId) {
        let Some(e) = self.entities.get(&id) else {
            return;
        };
        let owner = e.owner;
        let speed = i64::from(bridge_work(e).unwrap_or(0));
        let b = &self.bridges[i];
        let full = b.max_hp;
        // Slow hands don't get a whole point done every tick.
        let whole = 1000 * i64::from(REBUILD_SECS) * i64::from(TICKS_PER_SECOND);
        let done = |tick: u64| (tick as i64 * i64::from(full) * speed) / whole;
        let t = self.tick + u64::from(id);
        let add = ((done(t + 1) - done(t)) as i32).min(full - b.hp);
        if add <= 0 {
            return;
        }
        if b.hp + add > b.paid {
            let chunk = b.chunk();
            let p = &mut self.players[owner];
            if p.credits < INSTALMENT {
                return;
            }
            p.credits -= INSTALMENT;
            self.bridges[i].paid = (self.bridges[i].paid + chunk).min(full);
        }
        let b = &mut self.bridges[i];
        b.hp = (b.hp + add).min(b.paid.max(b.hp));
        if b.down && b.hp >= b.max_hp {
            self.restore_bridge(i, Some(owner));
        }
    }

    /// Take `amount` off bridge `i`; at zero it falls.
    pub(crate) fn hurt_bridge(&mut self, i: usize, amount: i32) {
        let Some(b) = self.bridges.get_mut(i) else {
            return;
        };
        if b.down || amount <= 0 {
            return;
        }
        b.hp -= amount;
        b.paid = b.paid.min(b.hp.max(0));
        if b.hp <= 0 {
            self.drop_bridge(i);
        }
    }

    /// Bridge `i` falls: its deck becomes open water, and everything on
    /// the ground standing on it goes in (they die next tick); anyone with
    /// a route over it looks for another.
    fn drop_bridge(&mut self, i: usize) {
        let tick = self.tick;
        let b = &mut self.bridges[i];
        b.down = true;
        b.hp = 0;
        b.paid = 0;
        b.changed = tick;
        let cells = b.cells.clone();
        let at = b.at;
        let Some(t) = self.terrain.as_mut() else {
            return;
        };
        let n = t.n;
        for &c in &cells {
            t.set_blocker((c as usize % n) as i32, (c as usize / n) as i32, BROKEN);
        }
        let t = self.terrain.as_ref().expect("checked above");
        let on = |x: i32, z: i32| {
            let (cx, cz) = t.world_cell(x, z);
            cells
                .binary_search(&((cz as usize * n + cx as usize) as u32))
                .is_ok()
        };
        let mut falls = Vec::new();
        for e in self.entities.values_mut() {
            if e.kind != EntityKind::Unit
                || e.inside.is_some()
                || e.spec.class == UnitClass::Aircraft
                || naval::is_naval(e)
            {
                continue;
            }
            if on(e.x, e.z) {
                falls.push(e.id);
            } else if e.path.iter().any(|&(x, z)| on(x, z)) {
                e.path.clear();
                e.path_index = 0;
                e.path_target = None;
                e.path_retry = 0;
            }
        }
        self.bridge_falls.extend(falls);
        self.events.push(GameEvent::BridgeDown {
            bridge: i as u32,
            at,
        });
    }

    /// Bridge `i` stands again.
    fn restore_bridge(&mut self, i: usize, by: Option<usize>) {
        let tick = self.tick;
        let b = &mut self.bridges[i];
        b.down = false;
        b.hp = b.max_hp;
        b.paid = b.max_hp;
        b.changed = tick;
        let (cells, at) = (b.cells.clone(), b.at);
        if let Some(t) = self.terrain.as_mut() {
            let n = t.n;
            for &c in &cells {
                t.set_blocker((c as usize % n) as i32, (c as usize / n) as i32, BRIDGE);
            }
        }
        self.events.push(GameEvent::BridgeRebuilt {
            bridge: i as u32,
            at,
            owner: by,
        });
    }

    /// Units that went down with a bridge die (start of a tick, into its
    /// damage).
    pub(crate) fn take_bridge_falls(&mut self, damage: &mut BTreeMap<EntityId, i32>) {
        for id in std::mem::take(&mut self.bridge_falls) {
            if let Some(e) = self.entities.get(&id) {
                *damage.entry(id).or_default() += e.hp.max(1);
            }
        }
    }

    /// Shells, rockets, bombs and charges this tick (events from `from` on)
    /// that burst on a deck wear it down.
    pub(crate) fn bridge_blasts(&mut self, from: usize) {
        if self.bridges.is_empty() || from >= self.events.len() {
            return;
        }
        let hits: Vec<((i32, i32), i32, i32)> = self.events[from..]
            .iter()
            .filter_map(|ev| match ev {
                GameEvent::Fired {
                    by,
                    target,
                    kind,
                    splash_milli,
                    flight: 0,
                    to,
                    ..
                } if *target != BRIDGE_TARGET && *splash_milli > 0 => {
                    let e = self.entities.get(by)?;
                    let m = super::damage_multiplier_milli(*kind, UnitClass::Building);
                    (m >= MIN_VS_STRUCTURE)
                        .then(|| (*to, *splash_milli, e.spec.damage * m / 1000 / 2))
                }
                GameEvent::RoundLanded {
                    kind,
                    splash_milli,
                    at,
                    damage,
                    ..
                } => {
                    let m = super::damage_multiplier_milli(*kind, UnitClass::Building);
                    let amount = if *damage > 0 {
                        damage * m / 1000 / 2
                    } else {
                        blast_damage(*kind, *splash_milli)
                    };
                    (m >= MIN_VS_STRUCTURE).then_some((*at, *splash_milli, amount))
                }
                GameEvent::Blast { at, r, kind } => Some((*at, *r, blast_damage(*kind, *r))),
                _ => None,
            })
            .filter(|&(_, _, amount)| amount > 0)
            .collect();
        for (at, splash, amount) in hits {
            let r = i64::from(splash.max(1_000)) + 1_000;
            for i in 0..self.bridges.len() {
                if self.bridges[i].down {
                    continue;
                }
                let near = self
                    .nearest_deck(i, at.0, at.1)
                    .is_some_and(|(_, d)| d <= r * r);
                if near {
                    self.hurt_bridge(i, amount);
                }
            }
        }
    }
}
