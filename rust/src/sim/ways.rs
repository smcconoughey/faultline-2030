//! How far it is to a place by land. A plain search on a big map gives up
//! before it has found the way round a bay; this measures the ground once per
//! destination and is shared by everyone going there. Nothing here is state:
//! it follows from the terrain and the buildings standing on it.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use super::{walkable_with_buildings, BuildingGrid, VEHICLE_CLEARANCE};
use crate::terrain::{Foot, TerrainMap};

/// Beyond this (thousandths of a cell) a path is led from the start.
pub(super) const FAR: u64 = 120_000;
/// Neighbouring goals share one measurement.
const BLOCK: i32 = 8;
const KEEP: usize = 16;
/// Clearance that lets every vehicle but the very biggest through.
const ROOMY: i64 = 2200;
const NEVER: u32 = u32::MAX;

/// Cost by land from every cell to one place, hundredths of the path costs.
/// Spreads out from there only as far as somebody has asked.
pub(super) struct Way {
    n: i32,
    steps: Rc<Vec<u16>>,
    spread: RefCell<Spread>,
}

struct Spread {
    cost: Vec<u32>,
    /// Steps cost at most 21, so a ring of 32 buckets does for a queue.
    ring: [Vec<u32>; 32],
    /// Whatever costs less than this is final.
    now: u32,
    waiting: usize,
}

impl Way {
    fn index(&self, c: (i32, i32)) -> usize {
        ((c.1 + 1) * (self.n + 2) + c.0 + 1) as usize
    }

    fn inside(&self, c: (i32, i32)) -> bool {
        c.0 >= 0 && c.1 >= 0 && c.0 < self.n && c.1 < self.n
    }

    fn at(&self, c: (i32, i32)) -> Option<u64> {
        if !self.inside(c) {
            return None;
        }
        let i = self.index(c);
        let mut s = self.spread.borrow_mut();
        // Nothing leads to a closed cell, however far it spreads.
        while s.waiting > 0 && s.cost[i] >= s.now && self.steps[i] != 0 {
            s.on(self.n, &self.steps);
        }
        Some(s.cost[i]).filter(|c| *c != NEVER).map(|c| u64::from(c) * 100)
    }

    fn reaches(&self, c: (i32, i32)) -> bool {
        let round: Vec<usize> = (-8..=8).flat_map(|z| (-8..=8).map(move |x| (c.0 + x, c.1 + z))).filter(|&q| self.inside(q)).map(|q| self.index(q)).collect();
        let mut s = self.spread.borrow_mut();
        loop {
            if round.iter().any(|&i| s.cost[i] != NEVER) {
                return true;
            }
            if s.waiting == 0 {
                return false;
            }
            for _ in 0..40 {
                s.on(self.n, &self.steps);
            }
        }
    }
}

/// Ground that hangs together carries one number; 0 is no ground.
struct Land {
    n: i32,
    part: Vec<u16>,
}

impl Land {
    fn at(&self, c: (i32, i32)) -> u16 {
        if c.0 < 0 || c.1 < 0 || c.0 >= self.n || c.1 >= self.n {
            return 0;
        }
        self.part[(c.1 * self.n + c.0) as usize]
    }

    /// The closest cell to `c` that `good` takes, up to `reach` cells off.
    fn near(&self, c: (i32, i32), reach: i32, good: impl Fn(u16) -> bool) -> Option<(i32, i32)> {
        let mut best: Option<(i32, i32, i32)> = None;
        for r in 0..=reach {
            if best.is_some_and(|b| r * r > b.0) {
                break;
            }
            let mut look = |x: i32, z: i32| {
                let k = (x * x + z * z, c.1 + z, c.0 + x);
                if best.is_none_or(|b| k < b) && good(self.at((k.2, k.1))) {
                    best = Some(k);
                }
            };
            for i in -r..=r {
                look(i, -r);
                look(i, r);
                look(-r, i);
                look(r, i);
            }
        }
        best.map(|b| (b.2, b.1))
    }
}

/// Where one kind of mover can stand, and what follows from it.
struct Ground {
    need: i64,
    foot: Foot,
    open: Vec<bool>,
    steps: Option<Rc<Vec<u16>>>,
    land: Option<Rc<Land>>,
    ways: Vec<((i32, i32), Rc<Way>)>,
}

#[derive(Default)]
struct Known {
    blockers: Vec<u8>,
    gap: Vec<u16>,
    /// The buildings it was measured with.
    serial: u64,
    grounds: Vec<Ground>,
}

impl Known {
    /// Up to date with the ground: a new building or a fallen tree changes a
    /// few cells, and only those are looked at again.
    fn refresh(&mut self, terrain: &TerrainMap, buildings: &BuildingGrid) {
        let blockers = terrain.blockers();
        if self.serial == buildings.serial && self.blockers == blockers {
            return;
        }
        if self.blockers.len() != blockers.len() || self.gap.len() != buildings.gap.len() || self.gap.len() != blockers.len() {
            self.grounds.clear();
        } else {
            let n = terrain.n;
            let mut changed: Vec<usize> = Vec::new();
            for from in (0..blockers.len()).step_by(n) {
                let row = from..from + n;
                if self.blockers[row.clone()] != blockers[row.clone()] || self.gap[row.clone()] != buildings.gap[row.clone()] {
                    changed.extend(row.filter(|&i| self.blockers[i] != blockers[i] || self.gap[i] != buildings.gap[i]));
                }
            }
            for g in &mut self.grounds {
                g.patch(terrain, buildings, &changed);
            }
        }
        self.serial = buildings.serial;
        self.blockers.clear();
        self.blockers.extend_from_slice(blockers);
        self.gap.clear();
        self.gap.extend_from_slice(&buildings.gap);
    }

    fn ground(&mut self, terrain: &TerrainMap, buildings: &BuildingGrid, need: i64, foot: Foot) -> &mut Ground {
        self.refresh(terrain, buildings);
        let i = self.grounds.iter().position(|g| g.need == need && g.foot == foot).unwrap_or_else(|| {
            let n = terrain.n as i32;
            let open = (0..n * n).map(|i| walkable_with_buildings(terrain, buildings, need, i % n, i / n, foot)).collect();
            self.grounds.push(Ground { need, foot, open, steps: None, land: None, ways: Vec::new() });
            self.grounds.len() - 1
        });
        &mut self.grounds[i]
    }
}

impl Ground {
    fn patch(&mut self, terrain: &TerrainMap, buildings: &BuildingGrid, changed: &[usize]) {
        let n = terrain.n;
        let mut turned = Vec::new();
        for &i in changed {
            let now = walkable_with_buildings(terrain, buildings, self.need, (i % n) as i32, (i / n) as i32, self.foot);
            if now != self.open[i] {
                self.open[i] = now;
                turned.push(i);
            }
        }
        if turned.is_empty() {
            return;
        }
        self.land = None;
        self.ways.clear();
        if let Some(steps) = &mut self.steps {
            let steps = Rc::make_mut(steps);
            for i in turned {
                let (x, z) = ((i % n) as i32, (i / n) as i32);
                for (a, b) in (-1..=1).flat_map(|a| (-1..=1).map(move |b| (x + a, z + b))) {
                    if a >= 0 && b >= 0 && a < n as i32 && b < n as i32 {
                        steps[(b as usize + 1) * (n + 2) + a as usize + 1] = step(n as i32, &self.open, a, b);
                    }
                }
            }
        }
    }

    fn way(&mut self, n: i32, at: (i32, i32)) -> Rc<Way> {
        if let Some(i) = self.ways.iter().position(|w| w.0 == at) {
            let w = self.ways.remove(i);
            self.ways.push(w);
        } else {
            if self.ways.len() >= KEEP {
                self.ways.remove(0);
            }
            let steps = self.steps.get_or_insert_with(|| Rc::new(steps(n, &self.open)));
            self.ways.push((at, Rc::new(measure(n, steps, at))));
        }
        self.ways.last().expect("just put there").1.clone()
    }
}

thread_local! {
    /// One for each slot of [`BuildingGrid`].
    static KNOWN: RefCell<BTreeMap<usize, Known>> = RefCell::default();
}

/// A measured way, as seen from one goal on it.
pub(super) struct Lead {
    way: Rc<Way>,
    past: u64,
}

impl Lead {
    /// What is left to go, a touch more than measured so that a search runs
    /// along the way instead of beside it. None where the way does not fit.
    pub(super) fn left(&self, c: (i32, i32)) -> Option<u64> {
        let k = self.way.at(c)?.saturating_sub(self.past);
        Some(k + k / 16)
    }
}

/// The way from about `from` to about `goal`: along streets with room for the
/// biggest if there is one.
pub(super) fn to(terrain: &TerrainMap, buildings: &BuildingGrid, from: (i32, i32), goal: (i32, i32), foot: Foot) -> Option<Lead> {
    let needs: &[i64] = match foot {
        Foot::Wheels => &[ROOMY, VEHICLE_CLEARANCE],
        Foot::Boots => &[500],
        Foot::Fins => &[500],
    };
    needs.iter().find_map(|&need| {
        let open = |c: (i32, i32)| walkable_with_buildings(terrain, buildings, need, c.0, c.1, foot);
        let near = |c: (i32, i32), reach: i32| {
            (0..=reach).find_map(|r| {
                (-r..=r)
                    .flat_map(|z| (-r..=r).map(move |x| (x, z)))
                    .filter(|q| q.0.abs().max(q.1.abs()) == r && open((c.0 + q.0, c.1 + q.1)))
                    .min_by_key(|q| (q.0 * q.0 + q.1 * q.1, q.1, q.0))
                    .map(|q| (c.0 + q.0, c.1 + q.1))
            })
        };
        let goal = near(goal, 14)?;
        let way = KNOWN.with(|k| {
            let k = &mut *k.borrow_mut();
            let ground = k.entry(buildings.slot).or_default().ground(terrain, buildings, need, foot);
            let n = terrain.n as i32;
            let middle = (goal.0 - goal.0 % BLOCK + BLOCK / 2, goal.1 - goal.1 % BLOCK + BLOCK / 2);
            let shared = near(middle, BLOCK).map(|q| ground.way(n, q)).filter(|w| w.at(goal).is_some());
            shared.unwrap_or_else(|| ground.way(n, goal))
        });
        let past = way.at(goal)?;
        way.reaches(from).then_some(Lead { way, past })
    })
}

/// Whether ground leads from one cell to another, about.
pub(super) fn joined(terrain: &TerrainMap, buildings: &BuildingGrid, from: (i32, i32), goal: (i32, i32), foot: Foot) -> bool {
    let land = land(terrain, buildings, foot);
    let part = |c, reach| land.near(c, reach, |p| p != 0).map(|q| land.at(q));
    part(from, 8).is_some_and(|p| part(goal, 14) == Some(p))
}

fn land(terrain: &TerrainMap, buildings: &BuildingGrid, foot: Foot) -> Rc<Land> {
    let need = if foot == Foot::Wheels { VEHICLE_CLEARANCE } else { 500 };
    KNOWN.with(|k| {
        let k = &mut *k.borrow_mut();
        let ground = k.entry(buildings.slot).or_default().ground(terrain, buildings, need, foot);
        ground.land.get_or_insert_with(|| Rc::new(parts(terrain.n as i32, &ground.open))).clone()
    })
}

/// Where to head from `from` for a goal no ground leads to: the closest that
/// can be got to it. None when there is a way.
pub(super) fn ashore(terrain: &TerrainMap, buildings: &BuildingGrid, from: (i32, i32), goal: (i32, i32), foot: Foot) -> Option<(i32, i32)> {
    let land = land(terrain, buildings, foot);
    let mine = land.at(land.near(from, 8, |p| p != 0)?);
    if land.near(goal, 14, |p| p != 0).is_some_and(|q| land.at(q) == mine) {
        return None;
    }
    land.near(goal, land.n, |p| p == mine)
}

/// Numbers the pieces of ground. Corners are not cut, so four ways do.
fn parts(n: i32, open: &[bool]) -> Land {
    let mut part: Vec<u16> = open.iter().map(|o| if *o { u16::MAX } else { 0 }).collect();
    let (mut next, mut edge) = (0u16, Vec::new());
    for i in 0..part.len() {
        if part[i] != u16::MAX {
            continue;
        }
        next = (next + 1).min(u16::MAX - 1);
        part[i] = next;
        edge.push(i as i32);
        while let Some(i) = edge.pop() {
            for (ok, j) in [(i % n > 0, i - 1), (i % n < n - 1, i + 1), (i >= n, i - n), (i < n * (n - 1), i + n)] {
                if ok && part[j as usize] == u16::MAX {
                    part[j as usize] = next;
                    edge.push(j);
                }
            }
        }
    }
    Land { n, part }
}

/// Which of the eight steps a cell allows, one bit each, and 256 where a
/// wall is close.
fn step(n: i32, open: &[bool], x: i32, z: i32) -> u16 {
    let free = |a: i32, b: i32| {
        let (x, z) = (x + a, z + b);
        x >= 0 && z >= 0 && x < n && z < n && open[(z * n + x) as usize]
    };
    if !free(0, 0) {
        return 0;
    }
    let (e, o, s, t) = (free(1, 0), free(-1, 0), free(0, 1), free(0, -1));
    let corners = [free(1, 1), free(-1, 1), free(1, -1), free(-1, -1)];
    let ways = [e, o, s, t, corners[0] && s && e, corners[1] && s && o, corners[2] && t && e, corners[3] && t && o];
    let tight = !(e && o && s && t && corners == [true; 4]);
    ways.iter().enumerate().fold(u16::from(tight) << 8, |m, (k, w)| m | u16::from(*w) << k)
}

/// [`step`] for every cell, with a closed rim, so neighbours need no bounds
/// checks.
fn steps(n: i32, open: &[bool]) -> Vec<u16> {
    let w = n as usize + 2;
    let mut out = vec![0; w * w];
    for z in 0..n {
        for x in 0..n {
            out[(z as usize + 1) * w + x as usize + 1] = step(n, open, x, z);
        }
    }
    out
}

/// Same step costs as the path search, spreading out from `goal`.
fn measure(n: i32, steps: &Rc<Vec<u16>>, goal: (i32, i32)) -> Way {
    let w = n as usize + 2;
    let mut s = Spread { cost: vec![NEVER; w * w], ring: Default::default(), now: 0, waiting: 1 };
    let first = (goal.1 as usize + 1) * w + goal.0 as usize + 1;
    s.cost[first] = 0;
    s.ring[0].push(first as u32);
    Way { n, steps: steps.clone(), spread: RefCell::new(s) }
}

impl Spread {
    /// Everything that costs just `now`.
    fn on(&mut self, n: i32, steps: &[u16]) {
        let w = n as isize + 2;
        let to = [1, -1, w, -w, w + 1, w - 1, 1 - w, -1 - w];
        let now = self.now;
        while let Some(i) = self.ring[(now % 32) as usize].pop() {
            self.waiting -= 1;
            let i = i as usize;
            if self.cost[i] != now {
                continue;
            }
            let hug = if steps[i] & 256 == 0 { 0 } else { 7 };
            for (k, by) in to.iter().enumerate() {
                if steps[i] >> k & 1 == 0 {
                    continue;
                }
                let j = i.wrapping_add_signed(*by);
                let c = now + if k < 4 { 10 } else { 14 } + hug;
                if c < self.cost[j] {
                    self.cost[j] = c;
                    self.ring[(c % 32) as usize].push(j as u32);
                    self.waiting += 1;
                }
            }
        }
        self.now += 1;
    }
}
