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
/// Enemy barracks units this close to a wire belt are caught in it.
const WIRE_REACH: i64 = 1_800;
/// How far in front of the trench line the wire belt runs.
pub const WIRE_OUT: i32 = 11_000;

/// Squared distance from `p` to the segment a-b.
fn seg_dist2(a: (i32, i32), b: (i32, i32), p: (i32, i32)) -> i64 {
    let (ax, az, bx, bz) = (
        i64::from(a.0),
        i64::from(a.1),
        i64::from(b.0),
        i64::from(b.1),
    );
    let (px, pz) = (i64::from(p.0), i64::from(p.1));
    let (dx, dz) = (bx - ax, bz - az);
    let l2 = dx * dx + dz * dz;
    let k = if l2 == 0 {
        0
    } else {
        (((px - ax) * dx + (pz - az) * dz) * 1000 / l2).clamp(0, 1000)
    };
    let (qx, qz) = (ax + dx * k / 1000, az + dz * k / 1000);
    (px - qx).pow(2) + (pz - qz).pow(2)
}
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

/// Entrenchment state of one unit: copied from the trench it mans.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Dig {
    /// Seconds of work in the trench it mans (0 when not in one).
    pub secs: u16,
    /// The firing position it holds.
    pub at: Option<(i32, i32)>,
    /// Seconds idle and still.
    pub idle: u16,
    /// The trench it mans.
    pub trench: Option<u32>,
    /// Tick before which it is not sent back into a trench (it was ordered out).
    pub out_until: u64,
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

/// Units trained at a barracks (any faction): they man trenches and dig.
pub(crate) fn barracks_unit(e: &Entity) -> bool {
    use std::collections::BTreeSet;
    use std::sync::OnceLock;
    static IDS: OnceLock<BTreeSet<String>> = OnceLock::new();
    let ids = IDS.get_or_init(|| {
        let raw = crate::data::GameCatalog::embedded().raw();
        raw["factions"]
            .as_object()
            .into_iter()
            .flat_map(|f| f.values())
            .filter_map(|f| f["trains"]["barracks"].as_array())
            .flatten()
            .filter_map(|v| v.as_str().map(String::from))
            .collect()
    });
    e.kind == EntityKind::Unit && e.catalog_id.as_deref().is_some_and(|id| ids.contains(id))
}

/// A trench line: firing positions in a zigzag across the front, dug by a
/// group of idle barracks units. It stays on the map when they leave; any
/// barracks unit of the side holding it (or of anyone, once it stands
/// empty) can man a free position. It improves while three or more man it.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Trench {
    pub id: u32,
    pub owner: usize,
    /// Seconds of work put in (see `DIG_SECS`).
    pub secs: u16,
    /// Toward the enemy, thousandths.
    pub front: (i16, i16),
    /// Firing positions along the line, in order, alternating forward and
    /// back of the line (the zigzag).
    pub slots: Vec<(i32, i32)>,
    /// Who holds each position right now.
    #[serde(default)]
    pub manned: Vec<Option<EntityId>>,
}

impl Trench {
    pub fn stage(&self) -> DigStage {
        Dig {
            secs: self.secs,
            ..Dig::default()
        }
        .stage()
    }
    pub fn centre(&self) -> (i32, i32) {
        let n = self.slots.len().max(1) as i64;
        (
            (self.slots.iter().map(|s| i64::from(s.0)).sum::<i64>() / n) as i32,
            (self.slots.iter().map(|s| i64::from(s.1)).sum::<i64>() / n) as i32,
        )
    }
    /// The wire belt: a line `WIRE_OUT` in front of the trench, past each
    /// end by 4 m, bent back round both flanks to behind the line.
    pub fn wire_belt(&self) -> Vec<(i32, i32)> {
        let (Some(&a), Some(&b)) = (self.slots.first(), self.slots.last()) else {
            return Vec::new();
        };
        let (fx, fz) = (i64::from(self.front.0), i64::from(self.front.1));
        // Lateral: from the first position toward the last.
        let (dx, dz) = (i64::from(b.0 - a.0), i64::from(b.1 - a.1));
        let l = super::isqrt((dx * dx + dz * dz) as u64).max(1) as i64;
        let (lx, lz) = (dx * 1000 / l, dz * 1000 / l);
        let at = |p: (i32, i32), along: i64, fwd: i64| {
            (
                (i64::from(p.0) + (lx * along + fx * fwd) / 1000) as i32,
                (i64::from(p.1) + (lz * along + fz * fwd) / 1000) as i32,
            )
        };
        let out = i64::from(WIRE_OUT);
        vec![
            at(a, -7000, -5000),
            at(a, -4000, out),
            at(b, 4000, out),
            at(b, 7000, -5000),
        ]
    }
    fn free(&self, k: usize) -> bool {
        self.manned.get(k).is_none_or(|m| m.is_none())
    }
}

/// Spacing of firing positions along a trench and their zigzag offset.
pub const SLOT_STEP: i32 = 2600;
pub const SLOT_ZIG: i32 = 800;
/// Barracks units this close to a trench with room go and man it.
const MAN_REACH: i64 = 30_000;
/// Within this of a position counts as manning it.
const AT_SLOT: i64 = 1_500;
/// Seconds a unit ordered out of a trench is left alone before it may be
/// sent back into one.
const OUT_SECS: u64 = 45;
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

    /// Once a second: idle barracks units man trench positions near them,
    /// groups of six or more with no trench to hand dig a new line, and
    /// manned trenches improve.
    fn update_trenches(&mut self) {
        let tick = self.tick;
        let teams: Vec<u8> = self.players.iter().map(|p| p.team).collect();
        // Idle, or firing from the trench it mans.
        let idle_ok = |e: &Entity| {
            e.inside.is_none()
                && e.hp > 0
                && e.path.is_empty()
                && (matches!(e.order, Order::Idle | Order::Guard { .. })
                    || (e.dig.trench.is_some() && matches!(e.order, Order::Attack { .. })))
        };
        // Who is idle; who left a trench by order.
        for e in self.entities.values_mut() {
            if !barracks_unit(e) {
                continue;
            }
            if idle_ok(e) {
                if matches!(e.order, Order::Idle | Order::Guard { .. }) {
                    e.dig.idle = e.dig.idle.saturating_add(1);
                }
            } else {
                if e.dig.trench.is_some() && e.hp > 0 {
                    e.dig.out_until = tick + OUT_SECS * TPS;
                }
                e.dig = Dig {
                    out_until: e.dig.out_until,
                    ..Dig::default()
                };
            }
        }
        // Who mans which position now.
        for t in &mut self.trenches {
            t.manned = vec![None; t.slots.len()];
        }
        let idle: Vec<(EntityId, usize, i32, i32)> = self
            .entities
            .values()
            .filter(|e| barracks_unit(e) && idle_ok(e))
            .map(|e| (e.id, e.owner, e.x, e.z))
            .collect();
        let mut manning: Vec<(EntityId, usize, usize)> = Vec::new();
        for &(id, owner, x, z) in &idle {
            let mut best: Option<(i64, usize, usize)> = None;
            for (ti, t) in self.trenches.iter().enumerate() {
                for (k, &(sx, sz)) in t.slots.iter().enumerate() {
                    let d = (i64::from(sx - x)).pow(2) + (i64::from(sz - z)).pow(2);
                    if d < AT_SLOT * AT_SLOT && t.free(k) && best.is_none_or(|b| d < b.0) {
                        best = Some((d, ti, k));
                    }
                }
            }
            if let Some((_, ti, k)) = best {
                let t = &mut self.trenches[ti];
                // Someone else's trench: only once nobody of theirs is left in it.
                let theirs =
                    t.manned.iter().flatten().count() > 0 && teams[t.owner] != teams[owner];
                if !theirs {
                    t.manned[k] = Some(id);
                    manning.push((id, ti, k));
                }
            }
        }
        // Progress, change of hands, stage news.
        let mut events = Vec::new();
        for t in &mut self.trenches {
            let crew: Vec<EntityId> = t.manned.iter().flatten().copied().collect();
            let Some(&first) = crew.first() else { continue };
            let owner = self.entities.get(&first).map_or(t.owner, |e| e.owner);
            if teams[owner] != teams[t.owner] {
                t.owner = owner;
                // The new side turns it round: no wire or nets facing them.
                t.secs = t.secs.min(DIG_SECS[2]);
                t.front = (-t.front.0, -t.front.1);
            }
            if crew.len() >= 3 {
                let before = t.stage();
                t.secs = t.secs.saturating_add(1);
                if t.stage() != before {
                    let (x, z) = t.centre();
                    events.push(GameEvent::DugIn {
                        id: first,
                        owner: t.owner,
                        stage: t.stage() as u8,
                        at: (x, z),
                    });
                }
            }
        }
        for &(id, ti, k) in &manning {
            let (t_id, secs, slot) = {
                let t = &self.trenches[ti];
                (t.id, t.secs, t.slots[k])
            };
            if let Some(e) = self.entities.get_mut(&id) {
                e.dig.trench = Some(t_id);
                e.dig.at = Some(slot);
                e.dig.secs = secs;
            }
        }
        let in_trench: std::collections::BTreeSet<EntityId> = manning.iter().map(|m| m.0).collect();
        for e in self.entities.values_mut() {
            if barracks_unit(e) && !in_trench.contains(&e.id) && e.dig.trench.is_some() {
                e.dig = Dig {
                    idle: e.dig.idle,
                    out_until: e.dig.out_until,
                    ..Dig::default()
                };
            }
        }
        // Positions already being walked to.
        let mut taken: std::collections::BTreeSet<(i32, i32)> = self
            .entities
            .values()
            .filter(|e| barracks_unit(e))
            .filter_map(|e| match e.order {
                Order::Move { x, z } => Some((x, z)),
                _ => None,
            })
            .collect();
        for t in &self.trenches {
            for (k, s) in t.slots.iter().enumerate() {
                if !t.free(k) {
                    taken.insert(*s);
                }
            }
        }
        // Idle barracks units close to a trench with room go and man it.
        let mut sends: Vec<(EntityId, (i32, i32))> = Vec::new();
        let mut loose: Vec<(EntityId, usize, i64, i64)> = Vec::new();
        for &(id, owner, x, z) in &idle {
            if in_trench.contains(&id) {
                continue;
            }
            let Some(e) = self.entities.get(&id) else {
                continue;
            };
            if e.dig.idle < 2 || tick < e.dig.out_until {
                continue;
            }
            let mut best: Option<(i64, (i32, i32))> = None;
            for t in &self.trenches {
                let held = t.manned.iter().flatten().count() > 0;
                if held && teams[t.owner] != teams[owner] {
                    continue;
                }
                for &s in &t.slots {
                    let d = (i64::from(s.0 - x)).pow(2) + (i64::from(s.1 - z)).pow(2);
                    if d < MAN_REACH * MAN_REACH
                        && !taken.contains(&s)
                        && best.is_none_or(|b| d < b.0)
                    {
                        best = Some((d, s));
                    }
                }
            }
            match best {
                Some((_, s)) => {
                    taken.insert(s);
                    sends.push((id, s));
                }
                None => {
                    if e.dig.idle >= 4 && tick >= e.dig.out_until {
                        loose.push((id, owner, i64::from(x), i64::from(z)));
                    }
                }
            }
        }
        for (id, (x, z)) in sends {
            if let Some(e) = self.entities.get_mut(&id) {
                e.order = Order::Move { x, z };
                e.path.clear();
                e.path_index = 0;
                e.path_target = None;
            }
        }
        // Groups with no trench to hand dig a new line.
        let mut used: std::collections::BTreeSet<EntityId> = std::collections::BTreeSet::new();
        for i in 0..loose.len() {
            let (seed, owner, x, z) = loose[i];
            if used.contains(&seed) {
                continue;
            }
            let group: Vec<(EntityId, i64, i64)> = loose
                .iter()
                .filter(|o| o.1 == owner && !used.contains(&o.0))
                .filter(|o| (o.2 - x).pow(2) + (o.3 - z).pow(2) <= DIG_REACH * DIG_REACH)
                .map(|o| (o.0, o.2, o.3))
                .collect();
            if group.len() < DIG_GROUP {
                continue;
            }
            if let Some(t) = self.lay_trench(owner, &group) {
                used.extend(group.iter().map(|g| g.0));
                // Each digger to the nearest free position, in id order.
                let mut free: Vec<(i32, i32)> = t.slots.clone();
                for &(id, gx, gz) in &group {
                    let Some((k, _)) = free.iter().enumerate().min_by_key(|(_, s)| {
                        (i64::from(s.0) - gx).pow(2) + (i64::from(s.1) - gz).pow(2)
                    }) else {
                        break;
                    };
                    let s = free.remove(k);
                    if let Some(e) = self.entities.get_mut(&id) {
                        e.order = Order::Move { x: s.0, z: s.1 };
                        e.path.clear();
                        e.path_index = 0;
                        e.path_target = None;
                    }
                }
                self.trenches.push(t);
            }
        }
        self.events.extend(events);
    }

    /// Lay out a trench line for `group` (id, x, z): across the way to the
    /// nearest enemy start, through the group's middle, one firing position
    /// per digger and four spare, zigzagging, on open ground clear of
    /// buildings and other trenches.
    fn lay_trench(&self, owner: usize, group: &[(EntityId, i64, i64)]) -> Option<Trench> {
        let n = group.len() as i64;
        let (cx, cz) = (
            group.iter().map(|g| g.1).sum::<i64>() / n,
            group.iter().map(|g| g.2).sum::<i64>() / n,
        );
        let team = self.players[owner].team;
        let foe = self
            .starts
            .iter()
            .enumerate()
            .filter(|(i, _)| self.players.get(*i).is_some_and(|p| p.team != team))
            .map(|(_, s)| *s)
            .min_by_key(|s| (i64::from(s.0) - cx).pow(2) + (i64::from(s.1) - cz).pow(2));
        let (dx, dz) = foe.map_or((0, 1000), |s| (i64::from(s.0) - cx, i64::from(s.1) - cz));
        let l = super::isqrt((dx * dx + dz * dz) as u64).max(1) as i64;
        let (fx, fz) = if l < 1000 {
            (0, 1000)
        } else {
            (dx * 1000 / l, dz * 1000 / l)
        };
        // Lateral: right of the front.
        let (lx, lz) = (fz, -fx);
        let count = (group.len() + 4).min(24) as i64;
        let grid = self
            .terrain
            .as_ref()
            .map(|t| (t, super::BuildingGrid::new(Some(t), &self.entities)));
        let near_other = |x: i64, z: i64| {
            self.trenches.iter().flat_map(|t| t.slots.iter()).any(|s| {
                (i64::from(s.0) - x).pow(2) + (i64::from(s.1) - z).pow(2) < 2200_i64.pow(2)
            })
        };
        let lim = i64::from(self.half_extent_milli) - 6000;
        let mut slots = Vec::new();
        for k in 0..count {
            let along = (2 * k - (count - 1)) * i64::from(SLOT_STEP) / 2;
            let fwd = if k % 2 == 0 {
                i64::from(SLOT_ZIG)
            } else {
                -i64::from(SLOT_ZIG)
            };
            let x = cx + (lx * along + fx * fwd) / 1000;
            let z = cz + (lz * along + fz * fwd) / 1000;
            if x.abs() > lim || z.abs() > lim || near_other(x, z) {
                continue;
            }
            let ok = grid.as_ref().is_none_or(|(t, g)| {
                let (a, b) = t.world_cell(x as i32, z as i32);
                t.walkable_cell(a, b, true) && !t.bridge_cell(a, b) && !g.blocked(a, b)
            });
            if ok {
                slots.push((x as i32, z as i32));
            }
        }
        if slots.len() < DIG_GROUP {
            return None;
        }
        Some(Trench {
            id: self.trenches.iter().map(|t| t.id).max().unwrap_or(0) + 1,
            owner,
            secs: 0,
            front: (fx as i16, fz as i16),
            manned: vec![None; slots.len()],
            slots,
        })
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
        // Sandbags from stage 3 for whoever mans the position; from stage 4
        // a wire belt out in front of (and round the ends of) the line holds
        // up enemy barracks units crossing it.
        let belts: Vec<(u8, Vec<(i32, i32)>)> = self
            .trenches
            .iter()
            .filter(|t| t.stage() >= DigStage::Wire)
            .map(|t| (teams[t.owner], t.wire_belt()))
            .collect();
        for t in self.entities.values_mut() {
            if t.kind != EntityKind::Unit || t.inside.is_some() {
                continue;
            }
            if t.dig.stage() >= DigStage::Sandbags {
                t.bagged = true;
            }
            if belts.is_empty() || !barracks_unit(t) {
                continue;
            }
            for (team, belt) in &belts {
                if *team != teams[t.owner]
                    && belt
                        .windows(2)
                        .any(|w| seg_dist2(w[0], w[1], (t.x, t.z)) < WIRE_REACH * WIRE_REACH)
                {
                    t.wired = true;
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
                            && crate::sim::exact_hypot(
                                f64::from(w.2 - x) / 1000.0,
                                f64::from(w.3 - z) / 1000.0,
                            ) < 6.0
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
