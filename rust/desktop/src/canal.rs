//! Water above the sea: the lakes and lock chambers of a canal (the Panama
//! map). Lakes stand still; a chamber fills and empties with the ship in it.
use crate::assets3d::World;
use glam::{Mat4, Quat, Vec3};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// The water's surface over its level.
const FILM: f32 = crate::view3d::WATER_Y;
/// Each lane of the locks: its middle, and half of it with a bit under the walls.
pub const LANE: f32 = 9.5;
const WIDE: f32 = 7.4;

pub struct Pool {
    pub from: f32,
    pub to: f32,
    pub reach: f32,
    pub start: f32,
    pub end: f32,
    /// Level in each lane of a chamber just now, as bits.
    now: [AtomicU32; 2],
}

/// Metres along the canal and to its side.
pub fn along(x: f32, z: f32) -> (f32, f32) {
    let k = std::f32::consts::FRAC_1_SQRT_2;
    ((x + z) * k, (x - z) * k)
}
/// And back.
pub fn place(a: f32, c: f32) -> (f32, f32) {
    let k = std::f32::consts::FRAC_1_SQRT_2;
    ((a + c) * k, (a - c) * k)
}

pub fn pools(id: &str) -> Vec<Pool> {
    let Some(m) = crate::cat::map(id) else { return Vec::new() };
    let list = m["pools"].as_array().cloned().unwrap_or_default();
    list.iter()
        .map(|p| {
            let [from, to, reach, start, end] = [0, 1, 2, 3, 4].map(|i| p[i].as_f64().unwrap_or(0.0) as f32);
            Pool { from, to, reach, start, end, now: [start.min(end), start.max(end)].map(|v| AtomicU32::new(v.to_bits())) }
        })
        .collect()
}

impl Pool {
    pub fn chamber(&self) -> bool {
        self.start != self.end
    }
    fn at(&self, a: f32) -> f32 {
        self.start + (self.end - self.start) * ((a - self.from) / (self.to - self.from)).clamp(0.0, 1.0)
    }
    pub fn now(&self, lane: usize) -> f32 {
        if self.chamber() { f32::from_bits(self.now[lane].load(Relaxed)) } else { self.start }
    }
}

impl World {
    fn pool(&self, x: f32, z: f32) -> Option<(&Pool, f32, f32)> {
        let (a, c) = along(x, z);
        self.pools.iter().find(|p| a >= p.from && a < p.to && c.abs() <= p.reach).map(|p| (p, a, c))
    }
    /// Level of the water about here, or that it would have: 0 but in a canal.
    pub fn still(&self, x: f32, z: f32) -> f32 {
        if self.pools.is_empty() { 0.0 } else { self.pool(x, z).map_or(0.0, |(p, a, _)| p.at(a)) }
    }
    /// The same at this moment: a chamber may be full or empty.
    pub fn level(&self, x: f32, z: f32) -> f32 {
        if self.pools.is_empty() { 0.0 } else { self.pool(x, z).map_or(0.0, |(p, _, c)| p.now(usize::from(c < 0.0))) }
    }
    /// Height of the ground over the water about it.
    pub fn above(&self, x: f32, z: f32) -> f32 {
        self.height(x, z) - self.still(x, z)
    }
    /// The water a camera at (x, z) mostly looks at.
    pub fn mirror(&self, x: f32, z: f32) -> f32 {
        if self.pools.is_empty() {
            return FILM;
        }
        let (a, c) = along(x, z);
        let p = self.pools.iter().find(|p| a >= p.from && a < p.to);
        FILM + p.map_or(0.0, |p| p.now(usize::from(c < 0.0)))
    }
    /// Triangles of all its water but the open sea's, a corner each. Where a
    /// pair of gates parts two levels the water ends along their leaves, which
    /// point at the higher side.
    pub fn raised(&self) -> Vec<[f32; 4]> {
        let mean = |i: usize| self.pools.get(i).map_or(0.0, |p| (p.start + p.end) / 2.0);
        // How far the leaves reach upstream at the near and the far end of pool `i`.
        let lean = |i: usize| if mean(i) > mean(i.wrapping_sub(1)) { LEAF } else { -LEAF };
        let mut out = Vec::new();
        for (i, p) in self.pools.iter().enumerate() {
            let (near, far) = (lean(i), lean(i + 1));
            let mut sheet = |at: &[f32], y: f32| {
                let by = |c: f32, v: f32| if c.abs() == LANE { v } else { 0.0 };
                for c in at.windows(2) {
                    let [c0, c1] = [c[0], c[1]];
                    let q = [(p.from + by(c0, near), c0), (p.from + by(c1, near), c1), (p.to + by(c0, far), c0), (p.to + by(c0, far), c0), (p.from + by(c1, near), c1), (p.to + by(c1, far), c1)];
                    out.extend(q.map(|(a, c)| { let (x, z) = place(a, c); [x, y + FILM, z, 1.0] }));
                }
            };
            if p.chamber() {
                sheet(&[LANE - WIDE, PIER, LANE, FACE, LANE + WIDE], p.now(0));
                sheet(&[-LANE - WIDE, -FACE, -LANE, -PIER, -LANE + WIDE], p.now(1));
            } else {
                sheet(&[-p.reach, -FACE, -LANE, -PIER, PIER, LANE, FACE, p.reach], p.start);
            }
        }
        // The sea up to the outermost gates.
        for (a, v) in [self.pools.first().map(|p| (p.from, LEAF)), self.pools.last().map(|p| (p.to, -LEAF))].into_iter().flatten() {
            for mid in [LANE, -LANE] {
                out.extend([(a, mid - LANE + PIER), (a + v, mid), (a, mid + LANE - PIER)].map(|(a, c)| { let (x, z) = place(a, c); [x, FILM, z, 0.0] }));
            }
        }
        out
    }
    /// The sea, kept out from under the canal.
    pub fn sea_sheet(&self, far: f32) -> Vec<[f32; 4]> {
        let quad = |q: [(f32, f32); 4]| [q[0], q[1], q[2], q[2], q[1], q[3]].map(|(x, z)| [x, FILM, z, 0.0]);
        let (Some(first), Some(last)) = (self.pools.first(), self.pools.last()) else {
            return quad([(-far, -far), (-far, far), (far, -far), (far, far)]).to_vec();
        };
        let part = |a0: f32, a1: f32, c0: f32, c1: f32| quad([(a0, c0), (a0, c1), (a1, c0), (a1, c1)].map(|(a, c)| place(a, c)));
        let (lo, hi) = (first.from, last.to);
        [
            part(-2.0 * far, lo, -2.0 * far, 2.0 * far),
            part(hi, 2.0 * far, -2.0 * far, 2.0 * far),
            part(lo, hi, first.reach, 2.0 * far),
            part(lo, hi, -2.0 * far, -first.reach),
        ]
        .concat()
    }
    /// Every chamber goes to the level its next ship needs. `ships`: where each is.
    pub fn work_locks(&self, ships: &[(f32, f32)], dt: f32) {
        for p in self.pools.iter().filter(|p| p.chamber()) {
            for (lane, cell) in p.now.iter().enumerate() {
                let mut want: Option<(f32, f32)> = None;
                for (a, _) in ships.iter().map(|s| along(s.0, s.1)).filter(|(_, c)| c.abs() < 19.0 && usize::from(*c < 0.0) == lane) {
                    let k = (a - p.from) / (p.to - p.from);
                    let far = (0.5 - k).abs() * (p.to - p.from);
                    if far < 52.0 && want.is_none_or(|w| far < w.0) {
                        let s = ((k - 0.22) / 0.56).clamp(0.0, 1.0);
                        want = Some((far, p.start + (p.end - p.start) * s * s * (3.0 - 2.0 * s)));
                    }
                }
                if let Some((_, to)) = want {
                    let at = p.now(lane);
                    cell.store((at + (to - at).clamp(-1.6 * dt, 1.6 * dt)).to_bits(), Relaxed);
                }
            }
        }
    }
}

/// Concrete along the lock walls, on both banks and between the lanes.
pub fn pave(pools: &[Pool], splat: &mut [u8], size: usize, half: f32) {
    let px = half * 2.0 / size as f32;
    let locks: Vec<(f32, f32)> = pools.iter().filter(|p| p.chamber()).map(|p| (p.from - 24.0, p.to + 24.0)).collect();
    if locks.is_empty() {
        return;
    }
    for (i, s) in splat.chunks_exact_mut(4).enumerate() {
        let (a, c) = along(((i % size) as f32 + 0.5) * px - half, ((i / size) as f32 + 0.5) * px - half);
        let k = ((31.0 - c.abs()) / 3.0).clamp(0.0, 1.0);
        if k > 0.0 && locks.iter().any(|l| a > l.0 && a < l.1) {
            let was = s[3];
            s[3] = was.max((k * 255.0) as u8);
            (s[0], s[1]) = ((f32::from(s[0]) * (1.0 - k)) as u8, (f32::from(s[1]) * (1.0 - k)) as u8);
        }
    }
}

/// Where the banks are walls: from, to along the canal.
const WALLS: [(f32, f32); 3] = [(-396.0, -246.0), (232.0, 290.0), (318.0, 412.0)];
/// The pier between the lanes, which guides ships in from outside the gates.
const PIERS: [(f32, f32); 3] = [(-410.0, -250.0), (246.0, 292.0), (318.0, 428.0)];
/// The water's side of the walls and of the pier.
const FACE: f32 = 16.5;
const PIER: f32 = 2.5;
const BAY: f32 = 6.0;
/// How far the tip of a closed pair of gates stands upstream of its hinges.
const LEAF: f32 = 3.2;

/// Lanes of the locks are cut square and deep, sea level or not.
pub fn deepen(w: &mut World) {
    if w.pools.is_empty() {
        return;
    }
    for i in 0..w.ht.len() {
        let (x, z) = ((i % w.v) as f32 * 2.0 - w.half, (i / w.v) as f32 * 2.0 - w.half);
        let (a, c) = along(x, z);
        if (PIER + 0.4..FACE).contains(&c.abs()) && WALLS.iter().any(|r| a > r.0 - 22.0 && a < r.1 + 22.0) && w.ht[i] < w.still(x, z) + 0.3 {
            w.ht[i] = w.ht[i].min(w.still(x, z) - 5.5);
        }
    }
    // Nothing grows on the walls and the pier.
    let clear = |x: f32, z: f32| { let (a, c) = along(x, z); c.abs() > 27.0 || !WALLS.iter().any(|r| a > r.0 && a < r.1) };
    w.trees.retain(|t| clear(t.1.x, t.1.z));
    w.rocks.retain(|t| clear(t.x, t.z));
    w.clutter.iter_mut().for_each(|c| c.1.retain(|t| clear(t.x, t.z)));
}

/// The bed behind the walls' faces, so that no bank of earth stands in the lanes.
pub fn dredge(w: &World, hts: &mut [f32], sv: usize, step: f32) {
    if w.pools.is_empty() {
        return;
    }
    for (i, h) in hts.iter_mut().enumerate() {
        let (x, z) = ((i % sv) as f32 * step - w.half, (i / sv) as f32 * step - w.half);
        let (a, c) = along(x, z);
        let c = c.abs();
        let walled = c < FACE + 0.9 && WALLS.iter().any(|r| a > r.0 && a < r.1);
        let pier = c < PIER + 6.0 && PIERS.iter().any(|r| a > r.0 && a < r.1);
        // Level up to the back of the wall, and out of sight under the pier.
        let bank = |c: f32| { let (x, z) = place(a, if along(x, z).1 < 0.0 { -c } else { c }); w.height(x, z) };
        if walled && c > PIER + 3.0 || pier && c > PIER - 1.1 {
            let (lo, hi) = (w.still(x, z), w.pools.iter().find(|p| a >= p.from && a < p.to).map_or(0.0, |p| p.start.min(p.end)));
            *h = h.min(lo.min(hi) - 3.6);
        } else if pier && c < PIER {
            *h = bank(23.0) - 1.5;
        } else if c > FACE && c < 24.0 && WALLS.iter().any(|r| a > r.0 && a < r.1) {
            let k = ((c - 21.5) / 2.5).clamp(0.0, 1.0);
            *h = bank(23.0) * (1.0 - k) + *h * k;
        }
    }
}

/// Map metres of a spot by the canal, `y` high.
fn spot(a: f32, c: f32, y: f32) -> Vec3 {
    let (x, z) = place(a, c);
    Vec3::new(x, y, z)
}

/// Turn that points a model's +x along (da, dc).
fn heading(da: f32, dc: f32) -> Quat {
    let (x, z) = place(da, dc);
    Quat::from_rotation_y(-z.atan2(x))
}

/// What carries a canal's widest bridges: model, where, and which metre of
/// the deck it falls with.
pub fn great_bridge(w: &World, b: &crate::assets3d::Deck) -> Option<Vec<(&'static str, Mat4, f32)>> {
    if w.pools.is_empty() || b.half < 5.4 {
        return None;
    }
    let turn = Quat::from_rotation_y(-b.dir.1.atan2(b.dir.0));
    let at = |s: f32| Vec3::new(b.a.0 + b.dir.0 * s, b.top, b.a.1 + b.dir.1 * s);
    let wide = b.half / 4.5;
    let (a, _) = along(at(b.len * 0.5).x, at(b.len * 0.5).z);
    // The Bridge of the Americas is an arch, the other two hang from pylons.
    Some(if a > 300.0 {
        vec![("prop:bridge_arch", Mat4::from_scale_rotation_translation(Vec3::new(b.len / 67.0, 1.15, wide), turn, at(b.len * 0.5)), b.len * 0.5)]
    } else {
        [0.25, 0.75].map(|k| ("prop:bridge_pylon", Mat4::from_scale_rotation_translation(Vec3::new(b.len / 146.0, 0.86, wide), turn, at(b.len * k)), b.len * k)).to_vec()
    })
}

/// Everything about the locks that stands still.
pub fn dressing(w: &World) -> Vec<(&'static str, Mat4)> {
    let mut out = Vec::new();
    if w.pools.is_empty() {
        return out;
    }
    // Walls go down with the ground behind them, in one line.
    let bank = |a: f32, side: f32| w.height(place(a, side * 23.0).0, place(a, side * 23.0).1) + 0.12;
    let bays = |r: (f32, f32)| {
        let n = ((r.1 - r.0) / BAY).round();
        let l = (r.1 - r.0) / n;
        (0..n as i32).map(move |i| (r.0 + (i as f32 + 0.5) * l, l))
    };
    let mut lay = |what, a: f32, c: f32, l: f32, turn: f32, y: [f32; 2]| {
        let mut m = Mat4::from_rotation_translation(heading(turn, 0.0), spot(a, c, (y[0] + y[1]) * 0.5)) * Mat4::from_scale(Vec3::new(l / BAY, 1.0, 1.0));
        m.x_axis.y = (y[1] - y[0]) * turn / BAY;
        out.push((what, m));
    };
    for r in WALLS {
        for (a, l) in bays(r) {
            for side in [1.0f32, -1.0] {
                // A model's +z looks over the water.
                lay("prop:lock_wall", a, side * FACE, l, side, [bank(a - l * 0.5, side), bank(a + l * 0.5, side)]);
            }
        }
    }
    for r in PIERS {
        let mid = |a: f32| (bank(a, 1.0) + bank(a, -1.0)) * 0.5;
        for (a, l) in bays(r) {
            lay("prop:lock_pier", a, 0.0, l, 1.0, [mid(a - l * 0.5), mid(a + l * 0.5)]);
        }
    }
    for (a, turn) in [(PIERS[0].0 + 4.0, 1.0), (PIERS[2].1 - 4.0, -1.0)] {
        out.push(("prop:lock_arrow", Mat4::from_rotation_translation(heading(0.0, turn), spot(a, 0.0, (bank(a, 1.0) + bank(a, -1.0)) * 0.5))));
    }
    for p in w.pools.iter().filter(|p| p.chamber()) {
        for side in [1.0f32, -1.0] {
            for k in [0.25, 0.75] {
                let a = p.from + (p.to - p.from) * k;
                out.push(("prop:lock_lamp", Mat4::from_rotation_translation(heading(side, 0.0), spot(a, side * 20.6, bank(a, side)))));
            }
            out.push(("prop:lock_booth", Mat4::from_rotation_translation(heading(side, 0.0), spot(p.from + 4.0, side * 23.4, bank(p.from + 4.0, side)))));
            for k in 0..5 {
                let a = p.from + 5.0 + k as f32 * 7.2;
                out.push(("prop:lock_bollard", Mat4::from_translation(spot(a, side * 19.6, bank(a, side)))));
            }
        }
    }
    out
}

struct Gate {
    a: f32,
    /// Which way is up the canal, and how high the gate stands.
    up: f32,
    top: f32,
    open: [f32; 2],
}

/// The moving parts: gates, and the engines that keep a ship off the walls.
#[derive(Default)]
pub struct Locks {
    gates: Vec<Gate>,
    /// Where each stands along the canal, its home, its lane and its side of it.
    mules: Vec<(f32, f32, usize, f32)>,
}

impl Locks {
    pub fn new(w: &World) -> Self {
        let mut l = Self::default();
        for p in w.pools.iter().filter(|p| p.chamber()) {
            let up = (p.end - p.start).signum();
            for a in [p.from, p.to] {
                let top = w.still(place(a - 2.0, 0.0).0, place(a - 2.0, 0.0).1).max(w.still(place(a + 2.0, 0.0).0, place(a + 2.0, 0.0).1)).max(if (a == p.from) == (up > 0.0) { p.start.max(p.end) } else { 0.0 });
                match l.gates.iter_mut().find(|g| (g.a - a).abs() < 0.5) {
                    Some(g) => g.top = g.top.max(top + 0.9),
                    None => l.gates.push(Gate { a, up, top: top + 0.9, open: [0.0; 2] }),
                }
            }
            for lane in 0..2 {
                for side in [1.0, -1.0] {
                    let home = if up > 0.0 { p.from } else { p.to } + up * (10.0 + side * 3.0);
                    l.mules.push((home, home, lane, side));
                }
            }
        }
        l
    }

    /// Where all of them are now.
    pub fn work(&mut self, w: &World, ships: &[(f32, f32)], dt: f32) -> Vec<(&'static str, Mat4)> {
        let mut out = Vec::new();
        let ships: Vec<(f32, f32)> = ships.iter().map(|s| along(s.0, s.1)).filter(|s| s.1.abs() < 19.0).collect();
        let lane_of = |c: f32| usize::from(c < 0.0);
        for g in &mut self.gates {
            for lane in 0..2 {
                let level = |a: f32| { let (x, z) = place(a, if lane == 0 { LANE } else { -LANE }); w.level(x, z) };
                let near = ships.iter().filter(|s| lane_of(s.1) == lane).map(|s| (s.0 - g.a).abs()).fold(99.0, f32::min);
                let even = (level(g.a - 1.0) - level(g.a + 1.0)).abs() < 0.35;
                let to = f32::from(near < 9.0 || near < 16.0 && even);
                g.open[lane] += (to - g.open[lane]).clamp(-dt * 0.55, dt * 0.55);
                let k = g.open[lane];
                let turn = 0.43 + (std::f32::consts::FRAC_PI_2 - 0.43) * k * k * (3.0 - 2.0 * k);
                let mid = if lane == 0 { LANE } else { -LANE };
                for side in [1.0f32, -1.0] {
                    let q = heading(g.up * turn.sin(), -side * turn.cos());
                    out.push(("prop:lock_gate", Mat4::from_rotation_translation(q, spot(g.a, mid + side * (FACE - PIER) * 0.5, g.top))));
                }
            }
        }
        for m in &mut self.mules {
            let ship = ships.iter().filter(|s| lane_of(s.1) == m.2 && (s.0 - m.1).abs() < 40.0).min_by(|a, b| (a.0 - m.1).abs().total_cmp(&(b.0 - m.1).abs()));
            let to = ship.map_or(m.1, |s| s.0 + m.3 * 5.0);
            m.0 += (to - m.0).clamp(-7.0 * dt, 7.0 * dt);
            // One on the bank, the other on the pier.
            let out_by = if m.3 > 0.0 { FACE + 0.75 } else { PIER - 0.75 };
            let c = if m.2 == 0 { out_by } else { -out_by };
            let y = |a: f32| { let side = if m.2 == 0 { 23.0 } else { -23.0 }; w.height(place(a, side).0, place(a, side).1) + 0.12 };
            let rise = ((y(m.0 + 2.0) - y(m.0 - 2.0)) / 4.0).atan();
            out.push(("prop:lock_mule", Mat4::from_rotation_translation(heading(1.0, 0.0) * Quat::from_rotation_z(rise), spot(m.0, c, y(m.0)))));
        }
        out
    }
}
