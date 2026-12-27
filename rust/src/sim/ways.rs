//! How far it is to a place by land. A plain search on a big map gives up
//! before it has found the way round a bay; this measures the ground once per
//! destination and is shared by everyone going there. Nothing here is state:
//! it follows from the terrain and the buildings standing on it.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use super::{walkable_with_buildings, BuildingGrid, VEHICLE_CLEARANCE};
use crate::basins::SHUT;
use crate::terrain::{Foot, TerrainMap};

/// Beyond this (thousandths of a cell) a path is led from the start.
pub(super) const FAR: u64 = 120_000;
/// Neighbouring goals share one measurement.
const BLOCK: i32 = 8;
const KEEP: usize = 16;

thread_local! {
    /// Where ways were asked for this tick: on which grid, how, and to which block.
    static ASKED: RefCell<Vec<(usize, Foot, i32, i32)>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn new_tick() {
    ASKED.with(|a| a.borrow_mut().clear());
}

/// What it costs of a tick's searches to measure the way to `goal`: only the
/// first who asks this tick pays. Whether it is known from before must not
/// count, or machines would differ.
pub(super) fn price(buildings: &BuildingGrid, foot: Foot, from: (i32, i32), goal: (i32, i32), way: Option<&Lead>) -> i64 {
    let block = (buildings.slot, foot, goal.0.div_euclid(BLOCK), goal.1.div_euclid(BLOCK));
    let known = ASKED.with(|a| {
        let mut a = a.borrow_mut();
        let known = a.contains(&block);
        if !known {
            a.push(block);
        }
        known
    });
    if known {
        return 0;
    }
    // By its length in cells; the whole map for each kind of road that did
    // not lead there.
    const WHOLE: i64 = 14_000;
    let Some(way) = way else { return WHOLE };
    let far = way.left(from).map_or(i64::from((from.0 - goal.0).abs().max((from.1 - goal.1).abs())), |k| k as i64 / 1000);
    way.failed * WHOLE + (2 * far * far).min(WHOLE)
}
/// Clearance that lets every vehicle but the very biggest through.
const ROOMY: i64 = 2200;
const NEVER: u32 = u32::MAX;

/// Cost by land from every cell to one place, hundredths of the path costs.
/// Spreads out from there only as far as somebody has asked.
pub(super) struct Way {
    n: i32,
    near: [isize; 8],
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
            s.on(&self.near, &self.steps);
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
                s.on(&self.near, &self.steps);
            }
        }
    }
}

/// Ground that hangs together carries one number; 0 is no ground.
#[derive(Clone)]
struct Land {
    n: i32,
    part: Vec<u16>,
    /// The highest number given out.
    most: u16,
}

impl Land {
    fn at(&self, c: (i32, i32)) -> u16 {
        if c.0 < 0 || c.1 < 0 || c.0 >= self.n || c.1 >= self.n {
            return 0;
        }
        self.part[(c.1 * self.n + c.0) as usize]
    }

    /// Cell `i` opened or closed. False, and nothing done, where that may part
    /// a piece.
    fn turn(&mut self, i: usize, open: bool) -> bool {
        let (x, z) = (i as i32 % self.n, i as i32 / self.n);
        // Round it, corners at the odd places.
        let round = [(0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1)].map(|(a, b)| self.at((x + a, z + b)));
        if open {
            let mut sides = round.iter().step_by(2).copied().filter(|p| *p != 0);
            let Some(one) = sides.next() else {
                if self.most == u16::MAX {
                    return false;
                }
                self.most += 1;
                self.part[i] = self.most;
                return true;
            };
            // It joins what was apart.
            for other in sides.filter(|p| *p != one) {
                self.part.iter_mut().filter(|p| **p == other).for_each(|p| *p = one);
            }
            self.part[i] = one;
            return true;
        }
        // Its open sides have to hang together without it, round the corners.
        let runs = (0..8).filter(|&k| round[k] == 0 && {
            let run = (1..8).take_while(|d| round[(k + d) % 8] != 0).count();
            run > 1 || run == 1 && k % 2 == 1
        });
        let whole = runs.count() <= 1 || self.joined(x, z);
        if whole {
            self.part[i] = 0;
        }
        whole
    }

    /// Whether the open sides of a cell hang together without it, as far as
    /// one can tell from close by.
    fn joined(&self, x: i32, z: i32) -> bool {
        const R: i32 = 16;
        const W: usize = 2 * R as usize + 1;
        let mut seen = [false; W * W];
        let at = |a: i32, b: i32| (b + R) as usize * W + (a + R) as usize;
        seen[at(0, 0)] = true;
        let sides = [(0, -1), (1, 0), (0, 1), (-1, 0)].into_iter().filter(|&(a, b)| self.at((x + a, z + b)) != 0);
        let mut next: Vec<(i32, i32)> = sides.clone().take(1).collect();
        while let Some((a, b)) = next.pop() {
            if a.abs().max(b.abs()) <= R && !seen[at(a, b)] && self.at((x + a, z + b)) != 0 {
                seen[at(a, b)] = true;
                next.extend([(a + 1, b), (a - 1, b), (a, b + 1), (a, b - 1)]);
            }
        }
        sides.into_iter().all(|(a, b)| seen[at(a, b)])
    }

    /// The same for many: what may part a piece now may not after the others.
    fn turned(&mut self, mut cells: Vec<usize>, open: &[bool]) -> bool {
        loop {
            let before = cells.len();
            cells.retain(|&i| !self.turn(i, open[i]));
            if cells.is_empty() || cells.len() == before {
                return cells.is_empty();
            }
        }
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
    blockers: crate::shared::Shared<Vec<u8>>,
    gap: Vec<u16>,
    /// Rain water it was measured with, as in `Lay::cells`.
    wet: crate::shared::Shared<Vec<u8>>,
    /// The buildings it was measured with.
    serial: u64,
    grounds: Vec<Ground>,
}

impl Known {
    /// Up to date with the ground: a new building or a fallen tree changes a
    /// few cells, and only those are looked at again.
    fn refresh(&mut self, terrain: &TerrainMap, buildings: &BuildingGrid) {
        let (_, blockers) = terrain.ground();
        let wet = &terrain.lay.cells;
        let still = self.blockers.same(&blockers);
        if self.serial == buildings.serial && (still || self.blockers == blockers) && (self.wet.same(wet) || self.wet == *wet) {
            self.blockers = blockers;
            self.wet = wet.clone();
            return;
        }
        if self.blockers.len() != blockers.len() || self.gap.len() != buildings.gap.len() || self.gap.len() != blockers.len() {
            self.grounds.clear();
        } else {
            let n = terrain.n;
            let mut changed: Vec<usize> = Vec::new();
            for from in (0..blockers.len()).step_by(n) {
                let row = from..from + n;
                if !still && self.blockers[row.clone()] != blockers[row.clone()] || self.gap[row.clone()] != buildings.gap[row.clone()] {
                    changed.extend(row.filter(|&i| self.blockers[i] != blockers[i] || self.gap[i] != buildings.gap[i]));
                }
            }
            let shut = |cells: &[u8], i: usize| cells.get(i) == Some(&SHUT);
            changed.extend((0..self.wet.len().max(wet.len())).filter(|&i| shut(&self.wet, i) != shut(wet, i)));
            for g in &mut self.grounds {
                g.patch(terrain, buildings, &changed);
            }
        }
        self.wet = wet.clone();
        self.serial = buildings.serial;
        self.blockers = blockers;
        self.gap.clear();
        self.gap.extend_from_slice(&buildings.gap);
    }

    fn ground(&mut self, terrain: &TerrainMap, buildings: &BuildingGrid, need: i64, foot: Foot) -> &mut Ground {
        self.refresh(terrain, buildings);
        // Tracks go where wheels do while no way is under water.
        let flood = self.wet.contains(&SHUT);
        let foot = if foot == Foot::Tracks && !flood { Foot::Wheels } else { foot };
        let i = self.grounds.iter().position(|g| g.need == need && g.foot == foot).unwrap_or_else(|| {
            let open = terrain.blockers().iter().zip(&buildings.gap).map(|(b, gap)| crate::terrain::walks(*b, foot) && i64::from(*gap) >= need).collect();
            let mut g = Ground { need, foot, open, steps: None, land: None, ways: Vec::new() };
            if flood {
                let shut: Vec<usize> = (0..self.wet.len()).filter(|&i| self.wet[i] == SHUT).collect();
                g.patch(terrain, buildings, &shut);
            }
            self.grounds.push(g);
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
        if let Some(land) = &mut self.land {
            if !Rc::make_mut(land).turned(turned.clone(), &self.open) {
                self.land = None;
            }
        }
        let Some(steps) = &mut self.steps else { return };
        let round = turned.into_iter().flat_map(|i| {
            let (x, z) = ((i % n) as i32, (i / n) as i32);
            (-1..=1).flat_map(move |a| (-1..=1).map(move |b| (x + a, z + b)))
        });
        let round: Vec<(i32, i32)> = round.filter(|&(a, b)| a >= 0 && b >= 0 && a < n as i32 && b < n as i32).collect();
        // A way that has not spread this far yet still holds.
        self.ways.retain_mut(|(_, w)| {
            Rc::get_mut(w).is_some_and(|w| {
                w.steps = Rc::default();
                let s = w.spread.get_mut();
                round.iter().all(|&(a, b)| s.cost[(b as usize + 1) * (n + 2) + a as usize + 1] == NEVER)
            })
        });
        let table = Rc::make_mut(steps);
        for (a, b) in round {
            table[(b as usize + 1) * (n + 2) + a as usize + 1] = step(n as i32, &self.open, a, b);
        }
        for (_, w) in &mut self.ways {
            if let Some(w) = Rc::get_mut(w) {
                w.steps = steps.clone();
            }
        }
    }

    fn steps(&mut self, n: i32) -> Rc<Vec<u16>> {
        self.steps.get_or_insert_with(|| Rc::new(steps(n, &self.open))).clone()
    }

    fn way(&mut self, n: i32, at: (i32, i32)) -> Rc<Way> {
        if let Some(i) = self.ways.iter().position(|w| w.0 == at) {
            let w = self.ways.remove(i);
            self.ways.push(w);
        } else {
            if self.ways.len() >= KEEP {
                self.ways.remove(0);
            }
            let steps = self.steps(n);
            self.ways.push((at, Rc::new(measure(n, &steps, at))));
        }
        self.ways.last().expect("just put there").1.clone()
    }
}

thread_local! {
    /// One for each slot of [`BuildingGrid`].
    static KNOWN: RefCell<BTreeMap<usize, Known>> = RefCell::default();
}

/// The [`step`]s of whoever needs `need` clearance, with a closed rim.
pub(super) fn ground(terrain: &TerrainMap, buildings: &BuildingGrid, need: i64, foot: Foot) -> Rc<Vec<u16>> {
    KNOWN.with(|k| k.borrow_mut().entry(buildings.slot).or_default().ground(terrain, buildings, need, foot).steps(terrain.n as i32))
}

/// From a cell to its eight neighbours ([`crate::terrain::DIRS`]) in a table `w` wide.
pub(super) fn around(w: usize) -> [isize; 8] {
    crate::terrain::DIRS.map(|(x, z)| z as isize * w as isize + x as isize)
}

/// A measured way, as seen from one goal on it.
pub(super) struct Lead {
    way: Rc<Way>,
    past: u64,
    /// How many wider roads did not lead there.
    failed: i64,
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
        Foot::Wheels | Foot::Tracks => &[ROOMY, VEHICLE_CLEARANCE],
        Foot::Boots => &[500],
        Foot::Fins => &[500],
    };
    needs.iter().zip(0..).find_map(|(&need, failed)| {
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
        way.reaches(from).then_some(Lead { way, past, failed })
    })
}

/// Whether ground leads from one cell to another, about.
pub(super) fn joined(terrain: &TerrainMap, buildings: &BuildingGrid, from: (i32, i32), goal: (i32, i32), foot: Foot) -> bool {
    let land = land(terrain, buildings, foot);
    let part = |c, reach| land.near(c, reach, |p| p != 0).map(|q| land.at(q));
    part(from, 8).is_some_and(|p| part(goal, 14) == Some(p))
}

fn land(terrain: &TerrainMap, buildings: &BuildingGrid, foot: Foot) -> Rc<Land> {
    let need = if matches!(foot, Foot::Wheels | Foot::Tracks) { VEHICLE_CLEARANCE } else { 500 };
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

/// Numbers the pieces of ground. Corners are not cut, so four ways do: runs
/// of open cells, row by row, and which of them touch.
fn parts(n: i32, open: &[bool]) -> Land {
    let w = n as usize;
    let mut runs: Vec<(usize, usize)> = Vec::new();
    // The first run of each run's piece, or on the way there.
    let mut first: Vec<u32> = Vec::new();
    fn root(first: &mut [u32], mut i: u32) -> u32 {
        while first[i as usize] != i {
            first[i as usize] = first[first[i as usize] as usize];
            i = first[i as usize];
        }
        i
    }
    let mut above = 0..0;
    for (z, row) in open.chunks_exact(w).enumerate() {
        let from = runs.len();
        let mut x = 0;
        while let Some(start) = row[x..].iter().position(|o| *o).map(|k| x + k) {
            let end = row[start..].iter().position(|o| !*o).map_or(w, |k| start + k);
            let me = runs.len() as u32;
            runs.push((z * w + start, z * w + end));
            first.push(me);
            // Runs above that end before this one starts touch none of the next either.
            while above.start < above.end && runs[above.start].1 + w <= z * w + start {
                above.start += 1;
            }
            for k in above.clone() {
                if runs[k].0 + w >= z * w + end {
                    break;
                }
                let (a, b) = (root(&mut first, k as u32), root(&mut first, me));
                first[a.max(b) as usize] = a.min(b);
            }
            x = end;
        }
        above = from..runs.len();
    }
    let mut part = vec![0; open.len()];
    let mut number = vec![0u16; runs.len()];
    let mut next = 0u16;
    for (i, &(start, end)) in runs.iter().enumerate() {
        let r = root(&mut first, i as u32) as usize;
        if r == i {
            next = (next + 1).min(u16::MAX - 1);
            number[i] = next;
        }
        part[start..end].fill(number[r]);
    }
    Land { n, part, most: next }
}

/// Which of the eight steps a cell allows, one bit each, and 256 where a
/// wall is close: from the three rows round it, 1 for open.
#[inline(always)]
fn allowed(t: [u16; 3], m: [u16; 3], s: [u16; 3]) -> u16 {
    let (e, o, s1, t1) = (m[2], m[0], s[1], t[1]);
    let all = e & o & s1 & t1 & s[2] & s[0] & t[2] & t[0];
    let ways = e | o << 1 | s1 << 2 | t1 << 3 | (s[2] & s1 & e) << 4 | (s[0] & s1 & o) << 5 | (t[2] & t1 & e) << 6 | (t[0] & t1 & o) << 7 | (all ^ 1) << 8;
    ways & m[1].wrapping_neg()
}

fn step(n: i32, open: &[bool], x: i32, z: i32) -> u16 {
    let row = |z: i32| [x - 1, x, x + 1].map(|x| u16::from(x >= 0 && z >= 0 && x < n && z < n && open[(z * n + x) as usize]));
    allowed(row(z - 1), row(z), row(z + 1))
}

/// [`step`] for every cell, with a closed rim, so neighbours need no bounds
/// checks.
fn steps(n: i32, open: &[bool]) -> Vec<u16> {
    let n = n as usize;
    let w = n + 2;
    let mut o = vec![0u16; w * w];
    for (to, from) in o.chunks_exact_mut(w).skip(1).zip(open.chunks_exact(n)) {
        for (a, b) in to[1..].iter_mut().zip(from) {
            *a = u16::from(*b);
        }
    }
    let mut out = vec![0; w * w];
    for z in 1..=n {
        let row = |z: usize| [0, 1, 2].map(|x| &o[z * w + x..][..n]);
        let (t, m, s) = (row(z - 1), row(z), row(z + 1));
        for (x, to) in out[z * w + 1..][..n].iter_mut().enumerate() {
            *to = allowed([t[0][x], t[1][x], t[2][x]], [m[0][x], m[1][x], m[2][x]], [s[0][x], s[1][x], s[2][x]]);
        }
    }
    out
}

/// In a [`Spread`]'s list: the cell, and over it which of [`crate::terrain::DIRS`] led there.
const CELL: u32 = (1 << 28) - 1;
/// Where to go on from a cell with nothing in the way all round, by the
/// direction it was reached in. Any other neighbour is nearer another way.
const ONWARD: [[usize; 3]; 8] = [[0, 4, 6], [1, 5, 7], [2, 4, 5], [3, 6, 7], [4, 0, 2], [5, 1, 2], [6, 0, 3], [7, 1, 3]];

/// Same step costs as the path search, spreading out from `goal`.
fn measure(n: i32, steps: &Rc<Vec<u16>>, goal: (i32, i32)) -> Way {
    let w = n as usize + 2;
    let mut s = Spread { cost: vec![NEVER; w * w], ring: Default::default(), now: 0, waiting: 1 };
    let first = (goal.1 as usize + 1) * w + goal.0 as usize + 1;
    s.cost[first] = 0;
    s.ring[0].push(first as u32 | 8 << 28);
    Way { n, near: around(w), steps: steps.clone(), spread: RefCell::new(s) }
}

impl Spread {
    /// Everything that costs just `now`.
    fn on(&mut self, near: &[isize; 8], steps: &[u16]) {
        let now = self.now;
        let mut list = std::mem::take(&mut self.ring[(now % 32) as usize]);
        let before = list.len();
        let mut more = 0;
        for entry in list.drain(..) {
            let (i, from) = ((entry & CELL) as usize, (entry >> 28) as usize);
            if self.cost[i] != now {
                continue;
            }
            let may = steps[i];
            let mut go = |k: usize, c: u32| {
                let j = i.wrapping_add_signed(near[k & 7]);
                let old = &mut self.cost[j];
                if c < *old {
                    *old = c;
                    self.ring[(c % 32) as usize].push(j as u32 | (k as u32) << 28);
                    more += 1;
                }
            };
            match ONWARD.get(from) {
                Some(&[a, b, c]) if may == 255 => {
                    let (first, others) = if from < 4 { (10, 14) } else { (14, 10) };
                    go(a, now + first);
                    go(b, now + others);
                    go(c, now + others);
                }
                _ => {
                    let hug = if may & 256 == 0 { 0 } else { 7 };
                    for k in 0..8 {
                        if may >> k & 1 != 0 {
                            go(k, now + hug + if k < 4 { 10 } else { 14 });
                        }
                    }
                }
            }
        }
        self.waiting = self.waiting + more - before;
        self.ring[(now % 32) as usize] = list;
        self.now += 1;
    }
}
