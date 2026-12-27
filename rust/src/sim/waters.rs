//! Weather that lies: rain fills hollows over the length of a front and
//! drains in the minutes after, lakes, rivers and the sea rise a little with
//! it, and a blizzard leaves snow. How high and how deep where, `basins.rs`
//! knows; how much of it there is now follows from the fronts alone.
//!
//! In play: shallow water slows, deep water closes a way to boots and wheels
//! (not to tracks, not to what floats: `going.json`), deep snow slows wheels.
//! Whoever stands where water comes goes to the nearest dry ground and back
//! afterwards; buildings standing in it suffer a little while it rains. At the
//! start every base, site and pile is tried at the highest water: a hollow
//! that would cut one off, or make the way there absurdly long, stays a ford.
use super::theater::{Front, Sky, Theater};
use super::*;
use crate::basins::{Basins, CLOSED, SHALLOW, SHUT, WET};
use crate::data::Look;
use crate::terrain::{Foot, TerrainMap, DIRS};
use std::collections::VecDeque;
use std::sync::OnceLock;

const TPS: u64 = TICKS_PER_SECOND as u64;
/// The water on the cells moves in steps of this many thousandths, so that
/// ways are looked at again only a few times in a storm.
const STEP: i64 = 125;
/// Nobody who could stand elsewhere stands in water this deep, metres.
const LEAVE: f32 = 0.25;
/// They go this long before it comes.
const AHEAD: u64 = 12 * TPS;
/// Water this deep over a third of a building's ground harms it, metres:
/// so much of its health (in ten thousandths) every so many ticks.
const STANDS: f32 = 0.2;
const DAMP: u64 = 5 * TPS;
const HARM: i64 = 45;
/// Longest way round a flood that still counts as a way: half as long again and 40 m.
const ROUND_ABOUT: fn(u32) -> u32 = |dry| dry + dry / 2 + 200;
/// How many are sent off at once.
const LOT: usize = 10;

/// What the rules keep of it.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Waters {
    /// How high the water stands on the cells, in `STEP`s.
    pub step: i64,
    /// Who made way for it.
    pub away: BTreeMap<EntityId, Away>,
    /// Buildings standing in it.
    pub wet: BTreeSet<EntityId>,
}

/// Where somebody stood before the water came, and where he waits.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Away {
    pub home: (i32, i32),
    pub to: (i32, i32),
}

/// How vehicles get about: which of the armoured ones run on wheels, and what
/// floats, at how many percent of its speed (and how it does it).
#[derive(Deserialize)]
struct Going {
    wheels: BTreeSet<String>,
    floats: BTreeMap<String, (u8, String)>,
}

fn going() -> &'static Going {
    static DATA: OnceLock<Going> = OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(include_str!("../../data/going.json")).expect("going.json"))
}

/// Whether this unit crosses deep water afloat.
pub fn afloat(id: &str) -> bool {
    going().floats.contains_key(id)
}

fn floats(e: &Entity) -> Option<u8> {
    going().floats.get(e.catalog_id.as_deref()?).map(|f| f.0)
}

fn tracked(e: &Entity) -> bool {
    abilities::unit_def(e).is_some_and(|d| matches!(d.look("mk").as_str(), Some("tank" | "ifv" | "spg" | "dozer"))) && e.catalog_id.as_deref().is_some_and(|id| !going().wheels.contains(id))
}

/// How a vehicle takes the ground.
pub(super) fn foot(e: &Entity) -> Foot {
    if tracked(e) || floats(e).is_some() { Foot::Tracks } else { Foot::Wheels }
}

/// How many percent of its speed the water or snow under `e` leaves it, 0 for all.
pub(super) fn mire(e: &Entity, t: &TerrainMap, foot: Foot) -> u8 {
    if t.lay.cells.is_empty() && t.lay.snow < 400 {
        return 0;
    }
    let (cx, cz) = t.world_cell(e.x, e.z);
    let boots = matches!(foot, Foot::Boots | Foot::Fins);
    let tracks = !boots && tracked(e);
    let water = match t.standing(cx, cz) {
        SHUT if foot == Foot::Fins => 65,
        SHUT => floats(e).unwrap_or(if tracks { 40 } else { 50 }),
        SHALLOW => if tracks { 90 } else { 80 },
        _ => 100,
    };
    let deep = t.lay.snow > 0 && cx >= 0 && cz >= 0 && (cx as usize) < t.n && (cz as usize) < t.n && !t.bridge_cell(cx, cz) && Basins::of(t).snow(cz as usize * (t.n + 1) + cx as usize, t.lay.snow) >= 0.45;
    let snow = match (deep, boots, tracks) {
        (false, ..) => 100,
        (_, true, _) => 80,
        (_, _, true) => 93,
        _ => 60,
    };
    let left = water.min(snow);
    if left == 100 { 0 } else { left }
}

/// Water over a place, metres: rain on land, nothing on bridges and lakes.
fn over(t: &TerrainMap, b: &Basins, (cx, cz): (i32, i32), full: i64) -> f32 {
    if full <= 0 || cx < 0 || cz < 0 || cx >= t.n as i32 || cz >= t.n as i32 || t.navigable_cell(cx, cz) || t.bridge_cell(cx, cz) {
        return 0.0;
    }
    b.over(t, cx as usize, cz as usize, full)
}

/// Deep enough to close the way, where the map means it to.
fn shut(t: &TerrainMap, b: &Basins, c: (i32, i32), full: i64) -> bool {
    over(t, b, c, full) >= CLOSED && {
        let (x, z) = t.cell_center(c.0, c.1);
        t.lay.meant(f64::from(x) / 1000.0, f64::from(z) / 1000.0)
    }
}

/// `Lay::cells` with the water at `full`.
fn flooded(t: &TerrainMap, full: i64) -> Vec<u8> {
    let mut cells = Vec::new();
    if full <= 0 {
        return cells;
    }
    let b = Basins::of(t);
    for &i in &b.low {
        let c = ((i as usize % t.n) as i32, (i as usize / t.n) as i32);
        if over(t, &b, c, full) >= WET {
            cells.resize(t.n * t.n, 0);
            cells[i as usize] = if shut(t, &b, c, full) { SHUT } else { SHALLOW };
        }
    }
    cells
}

/// Whether a third of the ground of `f` stands in water.
fn in_water(t: &TerrainMap, b: &Basins, f: &footprint::Footprint, full: i64) -> bool {
    let reach = f.extent() as i32;
    let ((x0, z0), (x1, z1), mid) = (t.world_cell(f.x - reach, f.z - reach), t.world_cell(f.x + reach, f.z + reach), t.world_cell(f.x, f.z));
    let (mut all, mut wet) = (0, 0);
    for c in (z0..=z1).flat_map(|cz| (x0..=x1).map(move |cx| (cx, cz))) {
        let (x, z) = t.cell_center(c.0, c.1);
        if c == mid || f.gap(x, z) == 0 {
            all += 1;
            wet += i32::from(over(t, b, c, full) >= STANDS);
        }
    }
    wet * 3 >= all && wet > 0
}

/// Ways from one cell to all others over a table of [`ways::ground`], ten to a cell.
fn spread(steps: &[u16], near: &[isize; 8], from: usize) -> Vec<u32> {
    let mut cost = vec![u32::MAX; steps.len()];
    let mut ring: [Vec<u32>; 16] = Default::default();
    let (mut now, mut waiting) = (0u32, 1);
    cost[from] = 0;
    ring[0].push(from as u32);
    while waiting > 0 {
        let mut list = std::mem::take(&mut ring[(now % 16) as usize]);
        waiting -= list.len();
        for i in list.drain(..) {
            let i = i as usize;
            if cost[i] != now {
                continue;
            }
            for (k, by) in near.iter().enumerate().filter(|k| steps[i] >> k.0 & 1 == 1) {
                let (j, c) = (i.wrapping_add_signed(*by), now + PACE[k]);
                if c < cost[j] {
                    cost[j] = c;
                    ring[(c % 16) as usize].push(j as u32);
                    waiting += 1;
                }
            }
        }
        ring[(now % 16) as usize] = list;
        now += 1;
    }
    cost
}

/// Straight and slantwise, in the order of [`DIRS`].
const PACE: [u32; 8] = [10, 10, 10, 10, 14, 14, 14, 14];

fn beside(n: usize, i: usize, d: (i32, i32)) -> Option<usize> {
    let (x, z) = ((i % n) as i32 + d.0, (i / n) as i32 + d.1);
    (x >= 0 && z >= 0 && x < n as i32 && z < n as i32).then(|| z as usize * n + x as usize)
}

/// The open cell closest to a place, up to `reach` cells off, in such a table.
fn close(t: &TerrainMap, steps: &[u16], (x, z): (i32, i32), reach: i32) -> Option<usize> {
    let c = t.world_cell(x, z);
    (0..=reach).find_map(|r| {
        (-r..=r)
            .flat_map(|b| (-r..=r).map(move |a| (a, b)))
            .filter(|q| q.0.abs().max(q.1.abs()) == r)
            .filter_map(|q| Some((q.0 * q.0 + q.1 * q.1, q.1, q.0, beside(t.n, 0, (c.0 + q.0, c.1 + q.1)).map(|j| (j / t.n + 1) * (t.n + 2) + j % t.n + 1).filter(|&j| steps[j] != 0)?)))
            .min()
            .map(|k| k.3)
    })
}

/// What lies on the ground, each 0 to 1000.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lying {
    /// How wet everything is.
    pub soak: i64,
    /// How far hollows have filled and open water has risen.
    pub full: i64,
    /// How deep snow lies.
    pub snow: i64,
}

/// Up from `a` to `b`, down again from `c` to `d`, 0 to 1000.
fn tide(tick: u64, [a, b, c, d]: [u64; 4]) -> i64 {
    let k = |from: u64, to: u64| ((tick.saturating_sub(from)).min(to - from) * 1000 / (to - from)) as i64;
    k(a, b).min(1000 - k(c, d))
}

impl Theater {
    /// The rain falling now.
    fn rain(&self, tick: u64) -> Option<&Front> {
        self.fronts.iter().find(|f| f.sky == Sky::Rain && (f.from..f.until).contains(&tick))
    }

    fn rainy(&self) -> bool {
        self.fronts.iter().any(|f| f.sky == Sky::Rain)
    }

    /// What the fronts so far have left on the ground.
    pub fn lying(&self, tick: u64) -> Lying {
        let mut l = Lying::default();
        for f in self.fronts.iter().filter(|f| f.from <= tick) {
            let (from, until, s) = (f.from, f.until.max(f.from + 60 * TPS), TPS);
            match f.sky {
                Sky::Rain => {
                    l.soak = l.soak.max(tide(tick, [from, from + 45 * s, until, until + 240 * s]));
                    l.full = l.full.max(tide(tick, [from + 15 * s, until - (until - from) / 5, until, until + 180 * s]));
                }
                Sky::Blizzard => {
                    l.snow = l.snow.max(tide(tick, [from + 5 * s, until, until + 30 * s, until + 330 * s]));
                    // It melts.
                    l.soak = l.soak.max(tide(tick, [until + 20 * s, until + 90 * s, until + 300 * s, until + 420 * s]) * 6 / 10);
                }
                Sky::Fog => l.soak = l.soak.max(tide(tick, [from, from + 60 * s, until, until + 90 * s]) / 4),
                Sky::Sandstorm => {}
            }
        }
        l
    }
}

impl Game {
    /// Before the first tick: which starts stay dry, and which hollows stay
    /// fords because the water would cut the map there.
    pub(super) fn lay_waters(&mut self) {
        self.waters = Waters::default();
        let (Some(t), Some(map)) = (&mut self.terrain, &self.map) else { return };
        let plots: Vec<(i32, i32)> = map.starts.iter().map(|p| (ai::milli(p.x), ai::milli(p.z))).chain(self.entities.values().filter(|e| hq::is_hq(e)).map(|e| (e.x, e.z))).collect();
        t.lay.plots = plots.iter().map(|p| (f64::from(p.0) / 1000.0, f64::from(p.1) / 1000.0)).collect();
        (t.lay.cells, t.lay.snow) = (Default::default(), 0);
        for h in &mut t.lay.hollows {
            h.ford = false;
        }
        t.lay.forget();
        if t.lay.hollows.is_empty() || self.theater.fronts.is_empty() {
            return;
        }
        let n = t.n;
        let grid = BuildingGrid::new(Some(t), &self.entities);
        // Boots and tracks get wherever wheels do.
        let ground = |t: &TerrainMap| ways::ground(t, &grid, VEHICLE_CLEARANCE, Foot::Wheels);
        let near = ways::around(n + 2);
        let dry = ground(t);
        let from: BTreeSet<usize> = plots.iter().filter_map(|&p| close(t, &dry, p, 14)).collect();
        let sites = self.objectives.iter().map(|o| (o.x, o.z)).chain(self.piles.iter().map(|p| (p.x, p.z)));
        let goals: BTreeSet<usize> = sites.filter_map(|p| close(t, &dry, p, 8)).chain(from.iter().copied()).collect();
        let was: Vec<Vec<u32>> = from.iter().map(|&f| spread(&dry, &near, f)).collect();
        for _ in 0..=t.lay.hollows.len() {
            t.lay.cells = flooded(t, 1000).into();
            let wet = ground(t);
            let mut cut: BTreeSet<usize> = BTreeSet::new();
            for (&f, was) in from.iter().zip(&was) {
                let now = spread(&wet, &near, f);
                for &g in goals.iter().filter(|&&g| was[g] != u32::MAX && now[g] > ROUND_ABOUT(was[g])) {
                    // Back along the dry way: what is under water on it?
                    let mut i = g;
                    loop {
                        let cell = (i / (n + 2) - 1) * n + i % (n + 2) - 1;
                        if t.lay.at(cell) == SHUT {
                            cut.insert(cell);
                        }
                        let Some(j) = (0..8).map(|k| (i.wrapping_add_signed(near[k]), PACE[k])).find(|&(j, c)| was[j] != u32::MAX && was[j] + c == was[i]) else { break };
                        i = j.0;
                    }
                }
            }
            if cut.is_empty() {
                break;
            }
            for i in cut {
                let (x, z) = t.cell_center((i % n) as i32, (i / n) as i32);
                let (x, z) = (f64::from(x) / 1000.0, f64::from(z) / 1000.0);
                for h in t.lay.hollows.iter_mut().filter(|h| (h.x - x) * (h.x - x) + (h.z - z) * (h.z - z) < h.r * h.r) {
                    h.ford = true;
                }
            }
            t.lay.forget();
        }
        t.lay.cells = Default::default();
    }

    /// Whether rain will put `def`, built there, under water.
    pub fn floods(&self, def: &serde_json::Value, x: i32, z: i32, rot: u8) -> bool {
        let Some(t) = self.terrain.as_ref().filter(|_| self.theater.rainy()) else { return false };
        !drains(def) && in_water(t, &Basins::of(t), &footprint::Footprint::at(def, x, z, rot), 1000)
    }

    /// Water now closes this place to wheels and people.
    pub fn under_water(&self, x: i32, z: i32) -> bool {
        self.terrain.as_ref().is_some_and(|t| {
            let c = t.world_cell(x, z);
            t.standing(c.0, c.1) == SHUT
        })
    }

    /// Whether `e` gets through water that is closed to wheels and people.
    pub fn wades(e: &Entity) -> bool {
        e.spec.class == UnitClass::Aircraft || naval::is_naval(e) || matches!(commandos::foot_of(e), Foot::Tracks | Foot::Fins)
    }

    pub(super) fn update_waters(&mut self) {
        if self.theater.fronts.is_empty() {
            return;
        }
        let tick = self.tick;
        let l = self.theater.lying(tick);
        let step = (l.full + STEP / 2) / STEP;
        if let Some(t) = &mut self.terrain {
            t.lay.snow = l.snow / 50 * 50;
            if step != self.waters.step {
                self.waters.step = step;
                t.lay.cells = flooded(t, step * STEP).into();
                self.look_again();
            }
        }
        if tick % 15 == 0 && (step > 0 || !self.waters.away.is_empty() || self.theater.rain(tick + AHEAD).is_some()) {
            self.make_way();
        }
        if tick % DAMP == 0 && (step > 0 || !self.waters.wet.is_empty()) {
            self.seep();
        }
    }

    /// Whoever is on a way that has just closed looks for another.
    fn look_again(&mut self) {
        let Some(t) = &self.terrain else { return };
        if !t.lay.cells.contains(&SHUT) {
            return;
        }
        for e in self.entities.values_mut().filter(|e| e.kind == EntityKind::Unit && e.path_index < e.path.len() && e.spec.class != UnitClass::Aircraft) {
            if naval::is_naval(e) || !matches!(commandos::foot_of(e), Foot::Wheels | Foot::Boots) {
                continue;
            }
            let mut a = (e.x, e.z);
            let closed = e.path[e.path_index..].iter().any(|&b| {
                let k = (i64::from((b.0 - a.0).abs().max((b.1 - a.1).abs())) / 1500 + 1).max(1);
                let hit = (1..=k).any(|i| {
                    let c = t.world_cell(a.0 + (i64::from(b.0 - a.0) * i / k) as i32, a.1 + (i64::from(b.1 - a.1) * i / k) as i32);
                    t.standing(c.0, c.1) == SHUT
                });
                a = b;
                hit
            });
            if closed {
                e.path.clear();
                (e.path_index, e.path_target, e.path_retry) = (0, None, 0);
            }
        }
    }

    /// Out of rising water, and back once it is gone.
    fn make_way(&mut self) {
        let tick = self.tick;
        let Some(t) = &self.terrain else { return };
        let b = Basins::of(t);
        let now = self.waters.step * STEP;
        let soon = self.theater.rain(tick + AHEAD).map_or(now, |_| self.theater.lying(tick + AHEAD).full.max(now));
        let falls = soon == now && self.theater.rain(tick).is_none();
        let since = self.theater.rain(tick).map_or(tick, |f| f.from + 20 * TPS);
        let mut orders: Vec<(EntityId, Order)> = Vec::new();
        let mut leave: Vec<EntityId> = Vec::new();
        for e in self.entities.values() {
            if e.kind != EntityKind::Unit || e.hp <= 0 || e.inside.is_some() || e.spec.class == UnitClass::Aircraft || e.tac.raid || naval::is_naval(e) {
                continue;
            }
            let foot = commandos::foot_of(e);
            if foot == Foot::Fins || floats(e).is_some() {
                continue;
            }
            // Sent into the water: as near as it gets will do.
            if let (Order::Move { x, z } | Order::AttackMove { x, z }, true, true) = (&e.order, e.path.is_empty() && e.path_retry > 0, foot != Foot::Tracks) {
                let c = t.world_cell(*x, *z);
                if t.standing(c.0, c.1) == SHUT && distance_sq(e.x, e.z, *x, *z) < 40_000_i64.pow(2) {
                    orders.push((e.id, Order::Idle));
                    continue;
                }
            }
            let c = t.world_cell(e.x, e.z);
            if leave.len() >= LOT || over(t, &b, c, soon) < LEAVE {
                continue;
            }
            // One told to stand there does, like one that holds, until it gets too deep.
            let free = !falls && e.order == Order::Idle && e.resume.is_none() && !e.tac.lock && !e.tac.stay && e.tac.told < since && !edges::fires::planted(e);
            let drowns = foot != Foot::Tracks && matches!(e.order, Order::Idle | Order::Attack { .. } | Order::Guard { .. } | Order::FireAt { .. }) && shut(t, &b, c, soon);
            if free || drowns {
                leave.push(e.id);
            }
        }
        if !leave.is_empty() {
            let grid = BuildingGrid::new(Some(t), &self.entities);
            let going: BTreeSet<EntityId> = leave.iter().copied().collect();
            let mut taken: Vec<(i32, i32, i64)> = self
                .entities
                .values()
                .filter(|e| e.kind == EntityKind::Unit && e.inside.is_none() && e.spec.class != UnitClass::Aircraft && !going.contains(&e.id))
                .map(|e| self.waters.away.get(&e.id).map_or((e.x, e.z, motion::radius(e)), |a| (a.to.0, a.to.1, motion::radius(e))))
                .collect();
            for id in leave {
                let e = &self.entities[&id];
                let Some(to) = dry_spot(t, &b, &grid, e, &taken) else { continue };
                taken.push((to.0, to.1, motion::radius(e)));
                let home = self.waters.away.get(&id).map_or(e.rest.unwrap_or((e.x, e.z)), |a| a.home);
                self.waters.away.insert(id, Away { home, to });
                orders.push((id, Order::Move { x: to.0, z: to.1 }));
            }
        }
        // Another order, and it is no longer waiting for the water to go.
        let entities = &self.entities;
        self.waters.away.retain(|id, a| {
            let Some(e) = entities.get(id).filter(|e| e.inside.is_none()) else { return false };
            if orders.iter().any(|o| o.0 == *id) {
                return true;
            }
            let waits = match &e.order {
                Order::Move { x, z } => (*x, *z) == a.to,
                Order::Idle => distance_sq(e.x, e.z, a.to.0, a.to.1) < 9000_i64.pow(2),
                Order::Attack { .. } => e.resume.is_some(),
                _ => false,
            };
            let back = waits && falls && e.order == Order::Idle && over(t, &b, t.world_cell(a.home.0, a.home.1), now) < WET;
            if back && (tick / 15 + u64::from(*id)) % 4 == 0 {
                orders.push((*id, Order::Move { x: a.home.0, z: a.home.1 }));
                return false;
            }
            waits
        });
        for (id, order) in orders {
            if let Some(e) = self.entities.get_mut(&id) {
                autoload::halt(e, order, None);
            }
        }
    }

    /// Water in the houses.
    fn seep(&mut self) {
        let Some(t) = &self.terrain else { return };
        let b = Basins::of(t);
        let (now, rain) = (self.waters.step * STEP, self.theater.rain(self.tick).is_some());
        let mut wet = BTreeSet::new();
        for e in self.entities.values_mut().filter(|e| e.kind == EntityKind::Building && e.construction.is_none() && e.hp > 0) {
            let Some(d) = abilities::unit_def(e).filter(|d| !drains(d)) else { continue };
            if self.players.get(e.owner).is_none() || !in_water(t, &b, &footprint::Footprint::at(d, e.x, e.z, e.facing), now) {
                continue;
            }
            wet.insert(e.id);
            let least = e.spec.hp / 4;
            if rain && e.hp > least {
                e.hp = (e.hp - (i64::from(e.spec.hp) * HARM / 10_000).max(1) as i32).max(least);
            }
            if rain && !self.waters.wet.contains(&e.id) {
                self.events.push(GameEvent::Flooding { id: e.id, owner: e.owner, at: (e.x, e.z) });
            }
        }
        self.waters.wet = wet;
    }
}

/// Buildings that do not mind: yards at the water, mines, walls and wire,
/// decoys, and what belongs to nobody.
fn drains(def: &serde_json::Value) -> bool {
    naval::is_yard(def) || ["obst", "soft", "bait", "mine", "trap", "field", "civ", "neutral"].iter().any(|k| tactics::has(&def[*k]))
}

/// The nearest ground that stays dry, with room for `e`: over the cells round
/// it, not through water that is closed already.
fn dry_spot(t: &TerrainMap, b: &Basins, grid: &BuildingGrid, e: &Entity, taken: &[(i32, i32, i64)]) -> Option<(i32, i32)> {
    let n = t.n;
    let (need, r) = (path_clearance(e), motion::radius(e));
    let foot = if commandos::foot_of(e) == Foot::Boots { Foot::Boots } else { Foot::Wheels };
    let at = |i: usize| ((i % n) as i32, (i / n) as i32);
    let start = t.world_cell(e.x, e.z);
    let start = beside(n, 0, start)?;
    let mut seen = vec![false; n * n];
    let mut queue = VecDeque::from([start]);
    seen[start] = true;
    let mut left = 3000;
    while let Some(i) = queue.pop_front() {
        let c = at(i);
        let (x, z) = t.cell_center(c.0, c.1);
        let room = |&(ox, oz, or): &(i32, i32, i64)| distance_sq(x, z, ox, oz) >= ((r + or) * 11 / 10 + 300).pow(2);
        if i != start && over(t, b, c, 1000) < WET && taken.iter().all(room) {
            return Some((x, z));
        }
        left -= 1;
        if left == 0 {
            break;
        }
        for d in DIRS {
            let Some(j) = beside(n, i, d).filter(|&j| !seen[j]) else { continue };
            let q = at(j);
            seen[j] = true;
            if crate::terrain::walks(t.blockers()[j], foot) && !grid.blocked_for(q.0, q.1, need) && (t.lay.at(j) != SHUT || t.lay.at(i) == SHUT) {
                queue.push_back(j);
            }
        }
    }
    None
}
