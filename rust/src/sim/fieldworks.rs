//! Field works: mines and roadside charges, concertina wire, sandbag lines,
//! engineers clearing them (`sweep`), ported from `src/sim.js`.
//!
//! Group entrenchment (Rust only): six or more idle infantry that can dig
//! (`dig` in data.js: conscripts, raiders, militia and the rest, not
//! workers) standing together dig in, and the position improves the longer
//! they stay put: a trench, then woven wattle walls, sandbags, a belt of
//! razor wire, and finally camouflage nets. Moving off the spot starts over.

use super::abilities::unit_def;
use super::{
    DamageKind, Entity, EntityId, EntityKind, Game, GameError, GameEvent, Order, UnitClass,
    TICKS_PER_SECOND,
};

const TPS: u64 = TICKS_PER_SECOND as u64;

/// Idle diggers that must stand together before a position is dug.
pub const DIG_GROUP: usize = 6;
/// How close (milli-units) a digger must be to count as part of the group.
const DIG_REACH: i64 = 10_000;
/// Seconds dug in before each stage (trench, wattle, sandbags, wire, nets).
pub const DIG_SECS: [u16; 5] = [8, 25, 45, 70, 100];
/// Enemy infantry this close to a wired position is caught in the wire.
const WIRE_REACH: i64 = 6_500;
/// Enemies this close spot a concealed position.
pub(crate) const CONCEAL_SPOT: i64 = 10_000;

/// How far a group position has come along.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DigStage {
    None = 0,
    Trench = 1,
    Wattle = 2,
    Sandbags = 3,
    Wire = 4,
    Concealed = 5,
}

/// Entrenchment state of one infantry unit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Dig {
    /// Seconds spent dug in with the group.
    pub secs: u16,
    /// Where it dug in; shoved more than 1.5 m off it, it starts over.
    pub at: Option<(i32, i32)>,
    /// Seconds idle and still, before the group starts digging.
    pub idle: u16,
}

impl Dig {
    pub fn stage(&self) -> DigStage {
        match DIG_SECS.iter().filter(|&&s| self.secs >= s).count() {
            0 => DigStage::None,
            1 => DigStage::Trench,
            2 => DigStage::Wattle,
            3 => DigStage::Sandbags,
            4 => DigStage::Wire,
            _ => DigStage::Concealed,
        }
    }
    /// Damage taken, thousandths, for each stage.
    pub(crate) fn taken(&self) -> i64 {
        match self.stage() {
            DigStage::None => 1000,
            DigStage::Trench => 780,
            // Sandbags add their own cut against direct fire on top.
            DigStage::Wattle | DigStage::Sandbags | DigStage::Wire | DigStage::Concealed => 700,
        }
    }
}

fn can_dig(e: &Entity) -> bool {
    e.kind == EntityKind::Unit && e.spec.class == UnitClass::Infantry && truthy(unit_def(e), "dig")
}
/// Sweep area radius and seconds to clear one obstacle (`SWEEP_R`, `SWEEP_T`).
const SWEEP_R: i32 = 14_000;
const SWEEP_T: u32 = 2;

fn n(def: Option<&serde_json::Value>, key: &str) -> f64 {
    def.and_then(|d| d[key].as_f64()).unwrap_or(0.0)
}
fn truthy(def: Option<&serde_json::Value>, key: &str) -> bool {
    def.is_some_and(|d| match &d[key] {
        serde_json::Value::Bool(b) => *b,
        serde_json::Value::Number(x) => x.as_f64() != Some(0.0),
        serde_json::Value::Null => false,
        _ => true,
    })
}
fn dist(a: &Entity, x: i32, z: i32) -> f64 {
    crate::sim::exact_hypot(f64::from(a.x - x) / 1000.0, f64::from(a.z - z) / 1000.0)
}
fn radius(e: &Entity) -> f64 {
    n(unit_def(e), "r").max(0.5)
}

impl Game {
    /// Obstacles an engineer of `team` may clear: enemy mines, charges,
    /// wire, tank traps and sandbags it can see.
    fn clearable(&self, team: u8, t: &Entity) -> bool {
        let d = unit_def(t);
        t.kind == EntityKind::Building
            && self.players[t.owner].team != team
            && (d.is_some_and(|d| d["mine"].is_object())
                || truthy(d, "wire")
                || truthy(d, "trap")
                || truthy(d, "bags")
                || d.is_some_and(|d| d["role"] == "traps"))
            && self.sees(team, t)
    }

    /// Send engineers to clear an area.
    pub(crate) fn order_sweep(
        &mut self,
        owner: usize,
        ids: &[EntityId],
        x: i32,
        z: i32,
    ) -> Result<(), GameError> {
        let lim = self.half_extent_milli - 6000;
        let (x, z) = (x.clamp(-lim, lim), z.clamp(-lim, lim));
        let mut any = false;
        for id in ids {
            if let Some(e) = self.entities.get_mut(id) {
                if e.owner == owner && e.inside.is_none() && truthy(unit_def(e), "eng") {
                    e.order = Order::Move { x, z };
                    e.path.clear();
                    e.path_target = None;
                    e.resume = None;
                    e.sweep = Some((x, z, SWEEP_R));
                    e.sweep_work = 0;
                    any = true;
                }
            }
        }
        if any {
            Ok(())
        } else {
            Err(GameError::InvalidCommand)
        }
    }

    fn clear_work(&mut self, id: EntityId) {
        if let Some(t) = self.entities.remove(&id) {
            self.events.push(GameEvent::Cleared { id, at: (t.x, t.z) });
            self.events.push(GameEvent::EntityDestroyed {
                id,
                owner: t.owner,
                building: true,
                catalog_id: t.catalog_id,
                by: None,
                at: (t.x, t.z),
            });
        }
    }

    /// Once a second: idle infantry groups dig in and improve their
    /// position; units that moved off their spot start over.
    fn update_trenches(&mut self) {
        let idle_ok = |e: &Entity| {
            e.inside.is_none()
                && e.hp > 0
                && matches!(e.order, Order::Idle | Order::Guard { .. })
                && e.path.is_empty()
        };
        // Keep or lose the dig, count idle seconds.
        for e in self.entities.values_mut() {
            if !can_dig(e) {
                continue;
            }
            if !idle_ok(e) {
                e.dig = Dig::default();
                continue;
            }
            if let Some((x, z)) = e.dig.at {
                let d2 = i64::from(e.x - x).pow(2) + i64::from(e.z - z).pow(2);
                if d2 > 1500_i64 * 1500 {
                    e.dig = Dig::default();
                }
            }
            e.dig.idle = e.dig.idle.saturating_add(1);
        }
        // Groups: ready diggers with enough ready friends close by.
        let ready: Vec<(EntityId, usize, i64, i64)> = self
            .entities
            .values()
            .filter(|e| can_dig(e) && idle_ok(e) && e.dig.idle >= 3)
            .map(|e| (e.id, e.owner, i64::from(e.x), i64::from(e.z)))
            .collect();
        const B: i64 = DIG_REACH;
        let mut buckets: std::collections::HashMap<(i64, i64), Vec<usize>> =
            std::collections::HashMap::new();
        for (i, u) in ready.iter().enumerate() {
            buckets
                .entry((u.2.div_euclid(B), u.3.div_euclid(B)))
                .or_default()
                .push(i);
        }
        let mut digging: Vec<EntityId> = Vec::new();
        for u in &ready {
            let (bx, bz) = (u.2.div_euclid(B), u.3.div_euclid(B));
            let mut n = 0usize;
            for gx in bx - 1..=bx + 1 {
                for gz in bz - 1..=bz + 1 {
                    for &j in buckets.get(&(gx, gz)).map_or(&[][..], |v| v.as_slice()) {
                        let o = &ready[j];
                        if o.1 == u.1 && (o.2 - u.2).pow(2) + (o.3 - u.3).pow(2) <= B * B {
                            n += 1;
                        }
                    }
                }
            }
            if n >= DIG_GROUP {
                digging.push(u.0);
            }
        }
        let mut events = Vec::new();
        for id in digging {
            if let Some(e) = self.entities.get_mut(&id) {
                if e.dig.at.is_none() {
                    e.dig.at = Some((e.x, e.z));
                }
                let before = e.dig.stage();
                e.dig.secs = e.dig.secs.saturating_add(1);
                if e.dig.stage() != before {
                    events.push(GameEvent::DugIn {
                        id,
                        owner: e.owner,
                        stage: e.dig.stage() as u8,
                        at: (e.x, e.z),
                    });
                }
            }
        }
        self.events.extend(events);
    }

    /// Runs every tick before movement.
    pub(crate) fn update_fieldworks(&mut self) {
        let tick = self.tick;
        if tick % TPS == 0 {
            self.update_trenches();
        }
        let teams: Vec<u8> = self.players.iter().map(|p| p.team).collect();
        // Field works around the map.
        let works: Vec<(EntityId, u8, i32, i32, &'static serde_json::Value, usize)> = self
            .entities
            .values()
            .filter(|e| e.kind == EntityKind::Building && e.construction.is_none() && e.hp > 0)
            .filter_map(|e| unit_def(e).map(|d| (e.id, teams[e.owner], e.x, e.z, d, e.owner)))
            .filter(|(_, _, _, _, d, _)| {
                d["mine"].is_object() || truthy(Some(d), "wire") || truthy(Some(d), "bags")
            })
            .collect();
        for e in self.entities.values_mut() {
            e.wired = false;
            e.bagged = false;
        }
        // Dug-in positions: sandbags from stage 3, a wire belt from stage 4.
        let posts: Vec<(u8, i32, i32, DigStage)> = self
            .entities
            .values()
            .filter(|e| e.dig.stage() >= DigStage::Sandbags && e.inside.is_none())
            .map(|e| (teams[e.owner], e.x, e.z, e.dig.stage()))
            .collect();
        if !posts.is_empty() {
            for t in self.entities.values_mut() {
                if t.kind != EntityKind::Unit
                    || t.inside.is_some()
                    || t.spec.class != UnitClass::Infantry
                {
                    continue;
                }
                for &(team, x, z, stage) in &posts {
                    let d2 = i64::from(t.x - x).pow(2) + i64::from(t.z - z).pow(2);
                    if teams[t.owner] == team {
                        if d2 < 1200_i64.pow(2) {
                            t.bagged = true;
                        }
                    } else if stage >= DigStage::Wire && d2 < WIRE_REACH.pow(2) {
                        t.wired = true;
                    }
                }
            }
        }
        let mut blasts = Vec::new();
        let mut crushed = Vec::new();
        for &(id, team, x, z, d, owner) in &works {
            if d["mine"].is_object() {
                if (tick + u64::from(id)) % 3 != 0 {
                    continue;
                }
                let r = d["mine"]["r"].as_f64().unwrap_or(2.6);
                let hit = self.entities.values().any(|t| {
                    t.kind == EntityKind::Unit
                        && t.inside.is_none()
                        && teams[t.owner] != team
                        && !super::airborne(t)
                        && t.spec.class != UnitClass::Infantry
                        && dist(t, x, z) < r + radius(t) * 0.5
                });
                if hit {
                    blasts.push((id, team, x, z, d, owner));
                }
                continue;
            }
            let wire = n(Some(d), "wire");
            let bags = n(Some(d), "bags");
            let mut crush = false;
            for t in self.entities.values_mut() {
                if t.kind != EntityKind::Unit || t.inside.is_some() || super::airborne(t) {
                    continue;
                }
                let dd = dist(t, x, z);
                let infantry = t.spec.class == UnitClass::Infantry;
                if teams[t.owner] == team {
                    if bags > 0.0 && infantry && dd < bags {
                        t.bagged = true;
                    }
                } else if wire > 0.0 {
                    if infantry {
                        if dd < wire {
                            t.wired = true;
                        }
                    } else if dd < wire * 0.6 + radius(t) * 0.6 && t.still_since + 1 >= tick {
                        crush = true;
                    }
                }
            }
            if crush {
                crushed.push(id);
            }
        }
        for (id, team, x, z, d, owner) in blasts {
            let m = &d["mine"];
            let splash = (m["splash"].as_f64().unwrap_or(4.5) * 1000.0) as i32;
            let dmg = m["dmg"].as_f64().unwrap_or(300.0) as i32;
            if self.entities.remove(&id).is_some() {
                self.events.push(GameEvent::MineBlast {
                    id,
                    at: (x, z),
                    splash_milli: splash,
                });
                self.events.push(GameEvent::EntityDestroyed {
                    id,
                    owner,
                    building: true,
                    catalog_id: d["id"].as_str().map(String::from),
                    by: None,
                    at: (x, z),
                });
                self.blast(x, z, splash, dmg, DamageKind::Bomb, team, 500);
            }
        }
        for id in crushed {
            self.clear_work(id);
        }
        // Engineers find hidden mines close by and pull them up.
        let engineers: Vec<(EntityId, u8, i32, i32)> = self
            .entities
            .values()
            .filter(|e| {
                e.kind == EntityKind::Unit
                    && e.inside.is_none()
                    && e.emp_ticks == 0
                    && truthy(unit_def(e), "eng")
            })
            .map(|e| (e.id, teams[e.owner], e.x, e.z))
            .collect();
        if tick % 10 == 0 {
            for &(_, team, x, z) in &engineers {
                let found: Vec<EntityId> = works
                    .iter()
                    .filter(|w| {
                        w.4["mine"].is_object()
                            && w.1 != team
                            && crate::sim::exact_hypot(f64::from(w.2 - x) / 1000.0, f64::from(w.3 - z) / 1000.0)
                                < 6.0
                    })
                    .map(|w| w.0)
                    .collect();
                for id in found {
                    self.clear_work(id);
                }
            }
        }
        // Sweep orders.
        for (eid, team, ex, ez) in engineers {
            let Some(e) = self.entities.get(&eid) else {
                continue;
            };
            let Some((sx, sz, sr)) = e.sweep else {
                continue;
            };
            // Another order cancels the sweep.
            if !matches!(e.order, Order::Move { .. } | Order::Idle) {
                self.entities.get_mut(&eid).expect("live").sweep = None;
                continue;
            }
            let r2 = f64::from(sr + 2000) / 1000.0;
            let target = self
                .entities
                .values()
                .filter(|t| self.clearable(team, t) && dist(t, sx, sz) <= r2)
                .min_by(|a, b| {
                    dist(a, ex, ez)
                        .total_cmp(&dist(b, ex, ez))
                        .then(a.id.cmp(&b.id))
                })
                .map(|t| (t.id, t.x, t.z, n(unit_def(t), "size")));
            let e = self.entities.get_mut(&eid).expect("live");
            match target {
                Some((tid, tx, tz, size)) => {
                    if dist(e, tx, tz) <= size + 2.5 {
                        e.order = Order::Idle;
                        e.path.clear();
                        e.sweep_work += 1;
                        if e.sweep_work >= SWEEP_T * TPS as u32 {
                            e.sweep_work = 0;
                            self.clear_work(tid);
                        }
                    } else {
                        e.sweep_work = 0;
                        if !matches!(e.order, Order::Move { x, z } if x == tx && z == tz) {
                            e.order = Order::Move { x: tx, z: tz };
                            e.path.clear();
                            e.path_target = None;
                        }
                    }
                }
                None => {
                    if matches!(e.order, Order::Idle) {
                        if dist(e, sx, sz) < 4.0 || e.sweep_work > 0 {
                            // Looked around: the area is clear.
                            e.sweep_work += 1;
                            if e.sweep_work > SWEEP_T * TPS as u32 {
                                e.sweep = None;
                                e.sweep_work = 0;
                            }
                        } else {
                            e.order = Order::Move { x: sx, z: sz };
                        }
                    }
                }
            }
        }
    }
}
