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
const KEEP: usize = 8;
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

#[derive(Default)]
struct Known {
    blockers: Vec<u8>,
    /// The buildings it was measured with.
    serial: u64,
    ways: Vec<((i32, i32), bool, Rc<Way>)>,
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
        if k.serial != buildings.serial || k.blockers != terrain.blockers() {
            k.blockers = terrain.blockers().to_vec();
            k.serial = buildings.serial;
            k.ways.clear();
        }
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
