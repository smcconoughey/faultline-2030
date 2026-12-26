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
pub(super) struct Way {
    n: i32,
    cost: Vec<u32>,
}

impl Way {
    fn index(&self, c: (i32, i32)) -> usize {
        ((c.1 + 1) * (self.n + 2) + c.0 + 1) as usize
    }

    fn at(&self, c: (i32, i32)) -> Option<u64> {
        if c.0 < 0 || c.1 < 0 || c.0 >= self.n || c.1 >= self.n {
            return None;
        }
        Some(self.cost[self.index(c)]).filter(|c| *c != NEVER).map(|c| u64::from(c) * 100)
    }

    fn reaches(&self, c: (i32, i32)) -> bool {
        (-8..=8).any(|z| (-8..=8).any(|x| self.at((c.0 + x, c.1 + z)).is_some()))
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

#[derive(Default)]
struct Known {
    blockers: Vec<u8>,
    /// The buildings it was measured with.
    serial: u64,
    ways: Vec<((i32, i32), i64, Rc<Way>)>,
    /// For vehicles, for infantry, for swimmers.
    land: [Option<Rc<Land>>; 3],
    /// Per clearance.
    steps: Vec<(i64, Vec<u16>)>,
}

impl Known {
    fn refresh(&mut self, terrain: &TerrainMap, buildings: &BuildingGrid) {
        if self.serial != buildings.serial || self.blockers != terrain.blockers() {
            self.blockers = terrain.blockers().to_vec();
            self.serial = buildings.serial;
            self.ways.clear();
            self.land = [None, None, None];
            self.steps.clear();
        }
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
    // A number of their own keeps the swimmers' ways apart from the others'.
    let needs: &[i64] = match foot {
        Foot::Wheels => &[ROOMY, VEHICLE_CLEARANCE],
        Foot::Boots => &[500],
        Foot::Fins => &[501],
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
            let k = k.entry(buildings.slot).or_default();
            k.refresh(terrain, buildings);
            let mut find = |at: (i32, i32)| {
                if let Some(i) = k.ways.iter().position(|w| w.0 == at && w.1 == need) {
                    let w = k.ways.remove(i);
                    k.ways.push(w);
                } else {
                    if k.ways.len() >= KEEP {
                        k.ways.remove(0);
                    }
                    let n = terrain.n as i32;
                    if k.steps.iter().all(|s| s.0 != need) {
                        k.steps.push((need, steps(n, &open)));
                    }
                    let known = k.steps.iter().find(|s| s.0 == need).expect("just put there");
                    k.ways.push((at, need, Rc::new(measure(n, &known.1, at))));
                }
                k.ways.last().expect("just put there").2.clone()
            };
            let middle = (goal.0 - goal.0 % BLOCK + BLOCK / 2, goal.1 - goal.1 % BLOCK + BLOCK / 2);
            let shared = near(middle, BLOCK).map(&mut find).filter(|w| w.at(goal).is_some());
            shared.unwrap_or_else(|| find(goal))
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
        let k = k.entry(buildings.slot).or_default();
        k.refresh(terrain, buildings);
        let open = |c: (i32, i32)| walkable_with_buildings(terrain, buildings, need, c.0, c.1, foot);
        k.land[foot as usize].get_or_insert_with(|| Rc::new(parts(terrain.n as i32, &open))).clone()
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
fn parts(n: i32, open: &dyn Fn((i32, i32)) -> bool) -> Land {
    let mut part: Vec<u16> = (0..n * n).map(|i| if open((i % n, i / n)) { u16::MAX } else { 0 }).collect();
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

/// Which of the eight steps each cell allows, one bit each, and 256 where a
/// wall is close. With a closed rim, so neighbours need no bounds checks.
fn steps(n: i32, open: &dyn Fn((i32, i32)) -> bool) -> Vec<u16> {
    let w = n as usize + 2;
    let mut free = vec![false; w * w];
    for z in 0..n {
        for x in 0..n {
            free[(z as usize + 1) * w + x as usize + 1] = open((x, z));
        }
    }
    let mut out = vec![0; w * w];
    for i in (w + 1)..(w * w - w - 1) {
        if !free[i] {
            continue;
        }
        let (e, o, s, t) = (free[i + 1], free[i - 1], free[i + w], free[i - w]);
        let corners = [free[i + w + 1], free[i + w - 1], free[i - w + 1], free[i - w - 1]];
        let ways = [e, o, s, t, corners[0] && s && e, corners[1] && s && o, corners[2] && t && e, corners[3] && t && o];
        let tight = !(e && o && s && t && corners == [true; 4]);
        out[i] = ways.iter().enumerate().fold(u16::from(tight) << 8, |m, (k, w)| m | u16::from(*w) << k);
    }
    out
}

/// Same step costs as the path search, spreading out from `goal`.
fn measure(n: i32, steps: &[u16], goal: (i32, i32)) -> Way {
    let w = n as usize + 2;
    let to = [1, -1, w as isize, -(w as isize), w as isize + 1, w as isize - 1, 1 - w as isize, -1 - w as isize];
    let mut cost = vec![NEVER; w * w];
    // Steps cost at most 21, so a ring of 32 buckets does for a queue.
    let mut ring: [Vec<u32>; 32] = Default::default();
    let first = (goal.1 as usize + 1) * w + goal.0 as usize + 1;
    cost[first] = 0;
    ring[0].push(first as u32);
    let (mut now, mut waiting) = (0u32, 1usize);
    while waiting > 0 {
        while let Some(i) = ring[(now % 32) as usize].pop() {
            waiting -= 1;
            let i = i as usize;
            if cost[i] != now {
                continue;
            }
            let hug = if steps[i] & 256 == 0 { 0 } else { 7 };
            for (k, by) in to.iter().enumerate() {
                if steps[i] >> k & 1 == 0 {
                    continue;
                }
                let j = i.wrapping_add_signed(*by);
                let c = now + if k < 4 { 10 } else { 14 } + hug;
                if c < cost[j] {
                    cost[j] = c;
                    ring[(c % 32) as usize].push(j as u32);
                    waiting += 1;
                }
            }
        }
        now += 1;
    }
    Way { n, cost }
}
