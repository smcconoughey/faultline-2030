//! Field works: mines and roadside charges, concertina wire, sandbag lines,
//! engineers clearing them (`sweep`), ported from `src/sim.js`.
//!
//! Group entrenchment (Rust only): six or more idle infantry that can dig
//! (`dig` in data.js: conscripts, raiders, militia and the rest, not
//! workers) standing together dig in, and the position improves the longer
//! they stay put: a trench, then woven wattle walls, sandbags, a belt of
//! razor wire, and finally camouflage nets. Moving off the spot starts over.

use crate::data::Look;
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
    pub fn taken(&self) -> i64 {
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
            // Humanoids fight from a trench like anyone.
            .chain(raw["units"].as_object().into_iter().flatten().filter_map(|(id, d)| {
                d["tags"].as_array()?.iter().any(|t| t == "humanoid").then(|| id.clone())
            }))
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
    /// Tick it was laid out.
    #[serde(default)]
    pub laid_at: u64,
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

fn n(def: Option<&'static serde_json::Value>, key: &'static str) -> f64 {
    def.and_then(|d| d.look(key).as_f64()).unwrap_or(0.0)
}
fn truthy(def: Option<&'static serde_json::Value>, key: &'static str) -> bool {
    def.is_some_and(|d| match d.look(key) {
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
                // (Ordered away on purpose sets `out_until` in `command`;
                // being jostled or chasing a target briefly does not.)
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
            if e.dig.idle < 2 {
                continue;
            }
            // Sent somewhere on purpose a moment ago: not pulled into a
            // trench that was already there, but free to fill one its own
            // group lays out where it was sent (or to dig in itself).
            // Locked units dig in on the spot too, but go to no older trench.
            let ordered_at = if e.tac.lock { e.tac.told } else { e.dig.out_until.saturating_sub(OUT_SECS * TPS) };
            let recalled = e.tac.lock || tick < e.dig.out_until;
            let mut best: Option<(i64, (i32, i32))> = None;
            for t in self
                .trenches
                .iter()
                .filter(|t| !recalled || t.laid_at > ordered_at)
            {
                let held = t.manned.iter().flatten().count() > 0;
                if held && teams[t.owner] != teams[owner] {
                    continue;
                }
                // Close to the line: any free position along it will do.
                let d2 = |s: &(i32, i32)| (i64::from(s.0 - x)).pow(2) + (i64::from(s.1 - z)).pow(2);
                if t.slots
                    .iter()
                    .map(d2)
                    .min()
                    .is_none_or(|d| d >= MAN_REACH * MAN_REACH)
                {
                    continue;
                }
                for &s in &t.slots {
                    let d = d2(&s);
                    if !taken.contains(&s) && best.is_none_or(|b| d < b.0) {
                        best = Some((d, s));
                    }
                }
            }
            // Every position in reach is held: lengthen the nearest line of
            // its own side at the end closest to it (latecomers to a squad
            // that has already dug in join the line).
            if best.is_none() {
                let near = self
                    .trenches
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| !recalled || t.laid_at > ordered_at)
                    .filter(|(_, t)| teams[t.owner] == teams[owner] && t.slots.len() < 24)
                    .filter_map(|(ti, t)| {
                        let d = t
                            .slots
                            .iter()
                            .map(|s| (i64::from(s.0 - x)).pow(2) + (i64::from(s.1 - z)).pow(2))
                            .min()?;
                        (d < MAN_REACH * MAN_REACH).then_some((d, ti))
                    })
                    .min();
                if let Some((_, ti)) = near {
                    if let Some((s, at_start)) = self.trench_extension(ti, (x, z)) {
                        let t = &mut self.trenches[ti];
                        if at_start {
                            t.slots.insert(0, s);
                            t.manned.insert(0, None);
                        } else {
                            t.slots.push(s);
                            t.manned.push(None);
                        }
                        best = Some((0, s));
                    }
                }
            }
            match best {
                Some((_, s)) => {
                    taken.insert(s);
                    sends.push((id, s));
                }
                None => {
                    if e.dig.idle >= 4 {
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
        // Groups with no trench to hand dig a new line. A group is everyone
        // linked by chains of diggers standing within `DIG_REACH` of each
        // other, so a big squad spread over a formation digs as one.
        let mut used: std::collections::BTreeSet<EntityId> = std::collections::BTreeSet::new();
        for i in 0..loose.len() {
            let (seed, owner, _, _) = loose[i];
            if used.contains(&seed) {
                continue;
            }
            let mut member = vec![false; loose.len()];
            member[i] = true;
            let mut queue = vec![i];
            while let Some(j) = queue.pop() {
                let (_, _, jx, jz) = loose[j];
                for (k, o) in loose.iter().enumerate() {
                    if !member[k]
                        && o.1 == owner
                        && !used.contains(&o.0)
                        && (o.2 - jx).pow(2) + (o.3 - jz).pow(2) <= DIG_REACH * DIG_REACH
                    {
                        member[k] = true;
                        queue.push(k);
                    }
                }
            }
            let group: Vec<(EntityId, i64, i64)> = loose
                .iter()
                .zip(&member)
                .filter(|(_, m)| **m)
                .map(|(o, _)| (o.0, o.2, o.3))
                .collect();
            if group.len() < DIG_GROUP {
                continue;
            }
            // A line too short for everyone (broken ground): the rest dig a
            // second line of their own next to it.
            let mut rest = group;
            let mut min = DIG_GROUP;
            while rest.len() >= min {
                let Some(t) = self.lay_trench(owner, &rest, min) else {
                    break;
                };
                // Each digger to the nearest free position, in id order.
                let mut free: Vec<(i32, i32)> = t.slots.clone();
                let mut left = Vec::new();
                for &(id, gx, gz) in &rest {
                    let Some((k, _)) = free.iter().enumerate().min_by_key(|(_, s)| {
                        (i64::from(s.0) - gx).pow(2) + (i64::from(s.1) - gz).pow(2)
                    }) else {
                        left.push((id, gx, gz));
                        continue;
                    };
                    let s = free.remove(k);
                    used.insert(id);
                    if let Some(e) = self.entities.get_mut(&id) {
                        e.order = Order::Move { x: s.0, z: s.1 };
                        e.path.clear();
                        e.path_index = 0;
                        e.path_target = None;
                    }
                }
                self.trenches.push(t);
                rest = left;
                min = 3;
            }
        }
        self.events.extend(events);
    }

    /// One more firing position for trench `ti`, at the end nearer
    /// `toward`, carrying on the line and its zigzag: (position, at the
    /// start). None when the ground there is not open.
    fn trench_extension(&self, ti: usize, toward: (i32, i32)) -> Option<((i32, i32), bool)> {
        let t = &self.trenches[ti];
        let (&first, &last) = (t.slots.first()?, t.slots.last()?);
        let d2 =
            |p: (i32, i32)| (i64::from(p.0 - toward.0)).pow(2) + (i64::from(p.1 - toward.1)).pow(2);
        let near_start = d2(first) < d2(last);
        [near_start, !near_start]
            .into_iter()
            .find_map(|at_start| self.trench_end_step(ti, at_start).map(|p| (p, at_start)))
    }

    /// The next position past one end of trench `ti`, if the ground is open.
    fn trench_end_step(&self, ti: usize, at_start: bool) -> Option<(i32, i32)> {
        let t = &self.trenches[ti];
        let end = if at_start {
            *t.slots.first()?
        } else {
            *t.slots.last()?
        };
        let (fx, fz) = (i64::from(t.front.0), i64::from(t.front.1));
        let (cx, cz) = t.centre();
        // Lateral, pointing out past this end.
        let (mut lx, mut lz) = (fz, -fx);
        if (i64::from(end.0 - cx)) * lx + (i64::from(end.1 - cz)) * lz < 0 {
            (lx, lz) = (-lx, -lz);
        }
        // The end position sits forward or back of the line; the next one
        // goes the other way.
        let fwd_end = (i64::from(end.0 - cx)) * fx + (i64::from(end.1 - cz)) * fz > 0;
        let (zig_end, zig_new) = if fwd_end {
            (i64::from(SLOT_ZIG), -i64::from(SLOT_ZIG))
        } else {
            (-i64::from(SLOT_ZIG), i64::from(SLOT_ZIG))
        };
        let step = i64::from(SLOT_STEP);
        let x = i64::from(end.0) + (lx * step + fx * (zig_new - zig_end)) / 1000;
        let z = i64::from(end.1) + (lz * step + fz * (zig_new - zig_end)) / 1000;
        let lim = i64::from(self.half_extent_milli) - 6000;
        if x.abs() > lim || z.abs() > lim {
            return None;
        }
        let p = (x as i32, z as i32);
        let clash = self.trenches.iter().enumerate().any(|(k, o)| {
            o.slots.iter().any(|s| {
                let d = (i64::from(s.0 - p.0)).pow(2) + (i64::from(s.1 - p.1)).pow(2);
                d < if k == ti {
                    1500_i64.pow(2)
                } else {
                    2200_i64.pow(2)
                }
            })
        });
        if clash {
            return None;
        }
        if let Some(terrain) = self.terrain.as_ref() {
            let grid = super::BuildingGrid::new(Some(terrain), &self.entities);
            let (a, b) = terrain.world_cell(p.0, p.1);
            if !terrain.walkable_cell(a, b, true)
                || terrain.bridge_cell(a, b)
                || grid.blocked(a, b)
                // line_clear walks cells from its first point, so it can
                // differ by direction: a position added at the start is read
                // p -> end along the line, one at the end end -> p.
                || !terrain.line_clear(end.0, end.1, p.0, p.1, true)
                || !terrain.line_clear(p.0, p.1, end.0, end.1, true)
            {
                return None;
            }
        }
        Some(p)
    }

    /// Lay out a trench line for `group` (id, x, z): across the way to the
    /// nearest enemy start, through the group's middle, one firing position
    /// per digger and four spare, zigzagging, on open ground clear of
    /// buildings and other trenches.
    fn lay_trench(
        &self,
        owner: usize,
        group: &[(EntityId, i64, i64)],
        min: usize,
    ) -> Option<Trench> {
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
        let want = (group.len() + 4).min(24);
        let need = group.len().clamp(min, 24);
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
        let open = |x: i64, z: i64| {
            x.abs() <= lim
                && z.abs() <= lim
                && !near_other(x, z)
                && grid.as_ref().is_none_or(|(t, g)| {
                    let (a, b) = t.world_cell(x as i32, z as i32);
                    t.walkable_cell(a, b, true) && !t.bridge_cell(a, b) && !g.blocked(a, b)
                })
        };
        // Try the line square to the front through the group's middle first,
        // then turned a little and set back or forward, and keep the first
        // that fits everyone in one unbroken run of open ground (the longest
        // otherwise): a line broken by a building or water would be drawn
        // straight through it.
        const TURNS: [(i64, i64); 7] = [
            (1000, 0),
            (940, 342),
            (940, -342),
            (766, 643),
            (766, -643),
            (500, 866),
            (500, -866),
        ];
        const SHIFTS: [i64; 4] = [0, -4000, 4000, -8000];
        // Positions either side of the middle to search for a run.
        let reach = want as i64 + 6;
        let mut best: Option<(Vec<(i32, i32)>, (i64, i64))> = None;
        'search: for shift in SHIFTS {
            for (c, s) in TURNS {
                let (gx, gz) = ((fx * c - fz * s) / 1000, (fx * s + fz * c) / 1000);
                // Lateral: right of the front.
                let (lx, lz) = (gz, -gx);
                let (ox, oz) = (cx + gx * shift / 1000, cz + gz * shift / 1000);
                let spots: Vec<Option<(i32, i32)>> = (-reach..=reach)
                    .map(|k| {
                        let along = k * i64::from(SLOT_STEP);
                        let fwd = if k.rem_euclid(2) == 0 {
                            i64::from(SLOT_ZIG)
                        } else {
                            -i64::from(SLOT_ZIG)
                        };
                        let x = ox + (lx * along + gx * fwd) / 1000;
                        let z = oz + (lz * along + gz * fwd) / 1000;
                        open(x, z).then_some((x as i32, z as i32))
                    })
                    .collect();
                // Neighbouring positions joined by open ground (no cliff,
                // water or wood between them).
                let terrain = self.terrain.as_ref();
                let joined = |a: (i32, i32), b: (i32, i32)| {
                    terrain.is_none_or(|t| t.line_clear(a.0, a.1, b.0, b.1, true))
                };
                // Someone in the group can walk straight to it.
                let reachable = |p: (i32, i32)| {
                    terrain.is_none_or(|t| {
                        group
                            .iter()
                            .any(|g| t.line_clear(g.1 as i32, g.2 as i32, p.0, p.1, true))
                    })
                };
                // The run of `want` (or as many as there are) joined open
                // positions nearest the middle.
                let mut pick: Option<(usize, usize, i64)> = None;
                let mut i = 0;
                while i < spots.len() {
                    if spots[i].is_none() {
                        i += 1;
                        continue;
                    }
                    let mut j = i + 1;
                    while j < spots.len()
                        && spots[j]
                            .zip(spots[j - 1])
                            .is_some_and(|(b, a)| joined(a, b))
                    {
                        j += 1;
                    }
                    if !(i..j).filter_map(|k| spots[k]).any(reachable) {
                        i = j;
                        continue;
                    }
                    let len = (j - i).min(want);
                    for start in i..=(j - len) {
                        let mid = (start + len / 2) as i64 - reach;
                        let score = (len as i64) * 1000 - mid.abs();
                        if pick.is_none_or(|p| score > p.2) {
                            pick = Some((start, len, score));
                        }
                    }
                    i = j;
                }
                let Some((start, len, _)) = pick else {
                    continue;
                };
                if best.as_ref().is_none_or(|b| len > b.0.len()) {
                    let slots = spots[start..start + len]
                        .iter()
                        .flatten()
                        .copied()
                        .collect();
                    best = Some((slots, (gx, gz)));
                }
                if len >= need {
                    break 'search;
                }
            }
        }
        let (slots, (fx, fz)) = best?;
        if slots.len() < min {
            return None;
        }
        Some(Trench {
            id: self.trenches.iter().map(|t| t.id).max().unwrap_or(0) + 1,
            owner,
            secs: 0,
            front: (fx as i16, fz as i16),
            manned: vec![None; slots.len()],
            laid_at: self.tick,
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
                d.look("mine").is_object() || truthy(Some(d), "wire") || truthy(Some(d), "bags")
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
            if d.look("mine").is_object() {
                if (tick + u64::from(id)) % 3 != 0 {
                    continue;
                }
                let darts = d.look("role") == "ied" && self.players[owner].upgrades.contains(super::national::DARTS);
                let r = if darts { super::national::DART_REACH } else { d.look("mine").look("r").as_f64().unwrap_or(2.6) };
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
            let m = d.look("mine");
            let splash = (m.look("splash").as_f64().unwrap_or(4.5) * 1000.0) as i32;
            let dmg = m.look("dmg").as_f64().unwrap_or(300.0) as i32;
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
                    catalog_id: d.look("id").as_str().map(String::from),
                    by: None,
                    at: (x, z),
                });
                self.blast(x, z, splash, dmg, DamageKind::Bomb, team, 500);
                // A star-metal charge throws its lid through the nearest one.
                if d["role"] == "ied" && self.players[owner].upgrades.contains(super::national::DARTS) {
                    let near = |t: &&Entity| {
                        t.kind == EntityKind::Unit && t.inside.is_none() && teams[t.owner] != team && !super::airborne(t) && t.spec.class != UnitClass::Infantry && dist(t, x, z) < super::national::DART_REACH + radius(t)
                    };
                    let hit = self.entities.values().filter(near).min_by(|a, b| dist(a, x, z).total_cmp(&dist(b, x, z)).then(a.id.cmp(&b.id))).map(|t| (t.x, t.z));
                    if let Some(at) = hit {
                        self.events.push(GameEvent::MineBlast { id, at, splash_milli: 1800 });
                        self.blast(at.0, at.1, 1800, super::national::DART, DamageKind::Bomb, team, 500);
                    }
                }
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
