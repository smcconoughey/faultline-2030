//! Which ground units stand out of sight behind a building or under a tree,
//! and how far the line round them has come up (fs_veil in shader.wgsl). A
//! sliver of a hull behind a corner gets none, nor does any building.
use crate::assets3d::{Models, World};
use glam::Vec3;
use std::collections::HashMap;

/// A building as a box: the middle of its foot, its turn (sine, cosine), half
/// its width and depth, and its height.
struct Wall {
    at: Vec3,
    turn: (f32, f32),
    half: (f32, f32),
    top: f32,
    /// From its middle to a corner.
    reach: f32,
}

/// A tree's crown as a ball, and the map cell the tree is on.
struct Crown {
    at: Vec3,
    r: f32,
    cell: u32,
}

#[derive(Default)]
pub struct Veil {
    /// Last frame's buildings, and this frame's so far.
    walls: Vec<Wall>,
    next: Vec<Wall>,
    /// The map's own that nobody can enter: silos, tanks, stacks.
    fixed: Vec<Wall>,
    map: String,
    /// How high the roofs of a building stand.
    roofs: HashMap<usize, f32>,
    crowns: HashMap<(i32, i32), Vec<Crown>>,
}

/// Side of a square of trees, metres.
const PATCH: f32 = 8.0;

impl Veil {
    pub fn begin(&mut self, id: &str, w: &World) {
        std::mem::swap(&mut self.walls, &mut self.next);
        self.next.clear();
        if self.map == id {
            return;
        }
        self.map = id.to_owned();
        self.crowns.clear();
        let models = crate::assets3d::models();
        self.fixed.clear();
        for c in w.civ.iter().filter(|c| !crate::assets3d::civ_enterable(&c.model)) {
            let top = models.get(&c.model).map_or(0.0, |i| self.roof(models, i));
            self.fixed.push(Wall::new(Vec3::new(c.x, c.y, c.z), -c.rot, (c.w * 0.5, c.d * 0.5), top));
        }
        for (t, p) in &w.trees {
            let ty = crate::flora::species(w, w.tree_types.get(*t as usize).map_or("oak", String::as_str), p.x, p.z);
            let Some(mi) = models.get(&format!("tree:{ty}")) else { continue };
            let (r, top) = (models.list[mi].radius * p.s, models.list[mi].top * p.s);
            let cell = |v: f32| ((v + w.half) / 2.0).floor().clamp(0.0, w.n as f32 - 1.0) as u32;
            let c = Crown { at: Vec3::new(p.x, p.y + top * 0.62, p.z), r: r.min(top * 0.5) * 0.85, cell: cell(p.z) * w.n as u32 + cell(p.x) };
            self.crowns.entry(((p.x / PATCH).floor() as i32, (p.z / PATCH).floor() as i32)).or_default().push(c);
        }
    }

    /// How high a model stands: the middle one of the highest points in each
    /// cell of a grid over it. So a mast hides nothing, but a roof does.
    pub fn roof(&mut self, models: &Models, i: usize) -> f32 {
        *self.roofs.entry(i).or_insert_with(|| {
            let m = &models.list[i];
            let [half, back, front] = m.foot;
            let mut cells = [f32::NEG_INFINITY; 64];
            for (k, part) in m.parts.iter().enumerate() {
                let (first, count, base) = models.flat[m.first as usize + k];
                for &t in &models.indices[first as usize..(first + count) as usize] {
                    let p = Vec3::from(models.vertices[(base + t as i32) as usize].pos) + part.pivot;
                    let cell = |v: f32, lo: f32, wide: f32| ((v - lo) / wide.max(0.1) * 8.0).clamp(0.0, 7.0) as usize;
                    let c = &mut cells[cell(p.x, -half, half * 2.0) * 8 + cell(p.z, back, front - back)];
                    *c = c.max(p.y);
                }
            }
            let mut up: Vec<f32> = cells.into_iter().filter(|h| h.is_finite()).collect();
            up.sort_by(f32::total_cmp);
            up.get(up.len() / 2).copied().unwrap_or(0.0)
        })
    }

    /// Note a building drawn this frame, turned by `yaw`.
    pub fn wall(&mut self, at: Vec3, yaw: f32, half: (f32, f32), top: f32) {
        self.next.push(Wall::new(at, yaw, half, top));
    }

    /// How much of a unit at `p`, heading `rot`, is out of sight from `eye`, 0 to 1.
    pub fn hidden(&self, ground: Option<&crate::ground::Ground>, eye: Vec3, p: Vec3, rot: f32, (half, long, tall): (f32, f32, f32)) -> f32 {
        let see = eye - p;
        // Ground covered on the way up, per metre of height.
        let slope = over(see) / see.y.max(1.0);
        let close = |w: &&Wall| {
            let (dx, dz, far) = (w.at.x - p.x, w.at.z - p.z, w.top * slope + w.reach + long);
            dx * dx + dz * dz < far * far
        };
        let near: Vec<&Wall> = self.walls.iter().chain(&self.fixed).filter(close).collect();
        let mut trees: Vec<&Crown> = Vec::new();
        if !self.crowns.is_empty() {
            let (ax, az) = (see.x / see.y.max(1.0), see.z / see.y.max(1.0));
            let mut seen = [(i32::MAX, 0); 3];
            for (k, up) in [1.0, 6.0, 11.0].into_iter().enumerate() {
                let at = (((p.x + ax * up) / PATCH).floor() as i32, ((p.z + az * up) / PATCH).floor() as i32);
                if !seen.contains(&at) {
                    seen[k] = at;
                    for q in (-1..=1).flat_map(|i| (-1..=1).map(move |j| (at.0 + i, at.1 + j))) {
                        trees.extend(self.crowns.get(&q).into_iter().flatten().filter(|c| ground.is_none_or(|g| crate::ground::pose(g, c.cell) == crate::ground::Pose::Standing)));
                    }
                }
            }
        }
        if near.is_empty() && trees.is_empty() {
            return 0.0;
        }
        let (s, c) = rot.sin_cos();
        let mut n = 0;
        for (a, b, h) in [(-0.8, -0.8, 0.3), (0.8, -0.8, 0.3), (-0.8, 0.8, 0.3), (0.8, 0.8, 0.3), (-0.6, -0.6, 0.9), (0.6, -0.6, 0.9), (-0.6, 0.6, 0.9), (0.6, 0.6, 0.9)] {
            let (x, z) = (a * half, b * long);
            let q = p + Vec3::new(x * c + z * s, h * tall, z * c - x * s);
            let way = eye - q;
            n += i32::from(near.iter().any(|w| w.hides(q, way)) || trees.iter().any(|t| {
                let k = (t.at - q).dot(way) / way.length_squared();
                k > 0.0 && (q + way * k - t.at).length_squared() < t.r * t.r
            }));
        }
        n as f32 / 8.0
    }
}

impl Wall {
    /// A little inside its outline.
    fn new(at: Vec3, yaw: f32, half: (f32, f32), top: f32) -> Self {
        Self { at, turn: yaw.sin_cos(), half: (half.0 * 0.95, half.1 * 0.95), top, reach: half.0.hypot(half.1) * 0.95 }
    }
    /// Whether the way from `q` along `way` runs through the box.
    fn hides(&self, q: Vec3, way: Vec3) -> bool {
        let (s, c) = self.turn;
        let own = |v: Vec3| [v.x * c - v.z * s, v.y, v.x * s + v.z * c];
        let (o, d) = (own(q - self.at), own(way));
        let (mut a, mut b) = (0.0f32, 1.0f32);
        for (k, (lo, hi)) in [(-self.half.0, self.half.0), (0.0, self.top), (-self.half.1, self.half.1)].into_iter().enumerate() {
            if d[k].abs() < 1e-6 {
                if o[k] < lo || o[k] > hi {
                    return false;
                }
                continue;
            }
            let (t, u) = ((lo - o[k]) / d[k], (hi - o[k]) / d[k]);
            (a, b) = (a.max(t.min(u)), b.min(t.max(u)));
        }
        a < b
    }
}

/// The line round a unit: whether it is wanted, and how far it has come up.
#[derive(Clone, Copy, Default)]
pub struct Shade {
    on: bool,
    pub k: f32,
}

impl Shade {
    /// Up once most of the unit is out of sight, down again at a third.
    pub fn ease(&mut self, hidden: f32, dt: f32) {
        self.on = hidden > if self.on { 0.3 } else { 0.6 };
        self.k = (self.k + dt * if self.on { 5.0 } else { -5.0 }).clamp(0.0, 1.0);
    }
}

/// The runs of squares of the screen, 40 across and 24 down, that hidden parts
/// touch: the middle of each in clip space and how far it reaches in metres.
pub fn squares(parts: impl Iterator<Item = (glam::Vec4, f32)>, lens: [f32; 2]) -> Vec<std::ops::Range<u32>> {
    let mut on = [false; 40 * 24];
    for (c, r) in parts.filter(|(c, _)| c.w > 0.5) {
        let span = |mid: f32, lens: f32, n: usize| {
            // A little wider: the line lies half outside.
            let (at, far) = (mid / c.w * 0.5 + 0.5, r / (c.w * lens) * 0.55 + 0.006);
            let cell = |v: f32| (v * n as f32).clamp(0.0, n as f32 - 1.0) as usize;
            cell(at - far)..=cell(at + far)
        };
        for y in span(-c.y, lens[1], 24) {
            on[y * 40..][span(c.x, lens[0], 40)].fill(true);
        }
    }
    let mut at = 0;
    let mut runs = Vec::new();
    for run in on.chunk_by(|a, b| a == b) {
        let end = at + run.len() as u32;
        if run[0] {
            runs.push(at..end);
        }
        at = end;
    }
    runs
}

/// Length over the ground.
fn over(v: Vec3) -> f32 {
    v.x.hypot(v.z)
}
