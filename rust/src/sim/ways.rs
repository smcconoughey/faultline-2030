//! How far it is to a place by land. A plain search on a big map gives up
//! before it has found the way round a bay; this measures the ground once per
//! destination and is shared by everyone going there. Nothing here is state:
//! it follows from the terrain and the buildings standing on it.

use std::cell::RefCell;
use std::rc::Rc;

use super::{walkable_with_buildings, BuildingGrid, VEHICLE_CLEARANCE};
use crate::terrain::TerrainMap;

/// Beyond this (thousandths of a cell) a path is led from the start.
pub(super) const FAR: u64 = 120_000;
/// Neighbouring goals share one measurement.
const BLOCK: i32 = 8;
const KEEP: usize = 16;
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

    pub(super) fn at(&self, c: (i32, i32)) -> u64 {
        if c.0 < 0 || c.1 < 0 || c.0 >= self.n || c.1 >= self.n {
            return u64::from(NEVER);
        }
        u64::from(self.cost[self.index(c)]) * 100
    }

    /// Whether there is a way from about this cell.
    pub(super) fn reaches(&self, c: (i32, i32)) -> bool {
        (-8..=8).any(|z| (-8..=8).any(|x| {
            let q = (c.0 + x, c.1 + z);
            q.0 >= 0 && q.1 >= 0 && q.0 < self.n && q.1 < self.n && self.cost[self.index(q)] != NEVER
        }))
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
    ways: Vec<((i32, i32), bool, Rc<Way>)>,
    /// For vehicles, for infantry.
    land: [Option<Rc<Land>>; 2],
}

impl Known {
    fn refresh(&mut self, terrain: &TerrainMap, buildings: &BuildingGrid) {
        if self.serial != buildings.serial || self.blockers != terrain.blockers() {
            self.blockers = terrain.blockers().to_vec();
            self.serial = buildings.serial;
            self.ways.clear();
            self.land = [None, None];
        }
    }
}

thread_local! {
    static KNOWN: RefCell<Known> = RefCell::default();
}

/// The way to about `goal`, if anyone can stand there.
pub(super) fn to(terrain: &TerrainMap, buildings: &BuildingGrid, goal: (i32, i32), infantry: bool) -> Option<Rc<Way>> {
    let need = if infantry { 500 } else { VEHICLE_CLEARANCE };
    let open = |c: (i32, i32)| walkable_with_buildings(terrain, buildings, need, c.0, c.1, infantry);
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
    KNOWN.with(|k| {
        let k = &mut *k.borrow_mut();
        k.refresh(terrain, buildings);
        let mut find = |at: (i32, i32)| {
            if let Some(i) = k.ways.iter().position(|w| w.0 == at && w.1 == infantry) {
                let w = k.ways.remove(i);
                k.ways.push(w);
            } else {
                if k.ways.len() >= KEEP {
                    k.ways.remove(0);
                }
                k.ways.push((at, infantry, Rc::new(measure(terrain.n as i32, &open, at))));
            }
            k.ways.last().expect("just put there").2.clone()
        };
        let middle = (goal.0 - goal.0 % BLOCK + BLOCK / 2, goal.1 - goal.1 % BLOCK + BLOCK / 2);
        let shared = near(middle, BLOCK).map(&mut find).filter(|w| w.cost[w.index(goal)] != NEVER);
        Some(shared.unwrap_or_else(|| find(goal)))
    })
}

/// Where to head from `from` for a goal no ground leads to: the closest that
/// can be got to it. None when there is a way.
pub(super) fn ashore(terrain: &TerrainMap, buildings: &BuildingGrid, from: (i32, i32), goal: (i32, i32), infantry: bool) -> Option<(i32, i32)> {
    let need = if infantry { 500 } else { VEHICLE_CLEARANCE };
    let land = KNOWN.with(|k| {
        let k = &mut *k.borrow_mut();
        k.refresh(terrain, buildings);
        let open = |c: (i32, i32)| walkable_with_buildings(terrain, buildings, need, c.0, c.1, infantry);
        k.land[usize::from(infantry)].get_or_insert_with(|| Rc::new(parts(terrain.n as i32, &open))).clone()
    });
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

/// Same step costs as the path search, spreading out from `goal`. The grid
/// has a closed rim one cell wide, so neighbours need no bounds checks.
fn measure(n: i32, open: &dyn Fn((i32, i32)) -> bool, goal: (i32, i32)) -> Way {
    let w = n as usize + 2;
    let mut free = vec![false; w * w];
    for z in 0..n {
        for x in 0..n {
            free[(z as usize + 1) * w + x as usize + 1] = open((x, z));
        }
    }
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
            let (e, o, s, t) = (free[i + 1], free[i - 1], free[i + w], free[i - w]);
            let corner = [free[i + w + 1], free[i + w - 1], free[i - w + 1], free[i - w - 1]];
            let hug = if e && o && s && t && corner == [true; 4] { 0 } else { 7 };
            let steps = [
                (e, i + 1, 10),
                (o, i - 1, 10),
                (s, i + w, 10),
                (t, i - w, 10),
                (corner[0] && s && e, i + w + 1, 14),
                (corner[1] && s && o, i + w - 1, 14),
                (corner[2] && t && e, i - w + 1, 14),
                (corner[3] && t && o, i - w - 1, 14),
            ];
            for (ok, j, step) in steps {
                let c = now + step + hug;
                if ok && c < cost[j] {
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
