//! Where water can show a thing's reflection. A mirrored point is seen on
//! the water between its foot and the eye, further out the higher it is, so
//! what stands well back from the shore need not be drawn a second time.
use crate::assets3d::World;
use crate::cull::Bounds;
use crate::view3d::WATER_Y;
use glam::{Vec2, Vec3};

/// Side of a grid cell, and of the blocks looked for in view, in cells.
const CELL: f32 = 2.0;
const BLOCK: usize = 4;
/// Ground up to here may have water over it (`fs_water` stops at 0.12).
pub const DAMP: f32 = 0.16;
/// Distances are not told apart beyond this many cells.
const FAR: isize = 40;

pub struct Shore {
    n: usize,
    half: f32,
    sea: bool,
    /// Metres from anywhere in a cell to the nearest water, or less.
    gap: Vec<f32>,
    blocks: Vec<Bounds>,
    /// The water that is a mirror just now.
    pub plane: f32,
}

fn flat(v: Vec3) -> Vec2 {
    Vec2::new(v.x, v.z)
}

impl Shore {
    /// From the drawn heights, `sub` steps to a cell.
    pub fn new(hts: &[f32], w: &World, sub: usize) -> Self {
        let (n, half, sea) = (w.n, w.half, w.sea);
        let water = |c: usize| w.still((c % n) as f32 * CELL + CELL * 0.5 - half, (c / n) as f32 * CELL + CELL * 0.5 - half);
        let sv = n * sub + 1;
        let wet: Vec<bool> = (0..n * n)
            .map(|c| {
                let top = water(c) + DAMP;
                (0..=sub).any(|j| (0..=sub).any(|i| hts[((c / n) * sub + j) * sv + (c % n) * sub + i] < top))
            })
            .collect();
        // Nearest wet cell up or down the column, then the nearest of those along the row.
        let mut col = vec![FAR; n * n];
        for x in 0..n {
            for back in [false, true] {
                let mut d = FAR;
                for k in 0..n {
                    let c = if back { n - 1 - k } else { k } * n + x;
                    d = if wet[c] { 0 } else { (d + 1).min(FAR) };
                    col[c] = col[c].min(d);
                }
            }
        }
        let gap = (0..n * n)
            .map(|c| {
                let (x, row) = ((c % n) as isize, c / n * n);
                let near = (-FAR..=FAR).filter(|dx| (0..n as isize).contains(&(x + dx))).map(|dx| dx * dx + col[row + (x + dx) as usize].pow(2)).min();
                let d = near.unwrap_or(0).min(FAR * FAR) as f32;
                ((d.sqrt() - std::f32::consts::SQRT_2) * CELL).max(0.0)
            })
            .collect();
        let mut blocks = Vec::new();
        for z in (0..n).step_by(BLOCK) {
            for x in (0..n).step_by(BLOCK) {
                if (z..(z + BLOCK).min(n)).any(|j| (x..(x + BLOCK).min(n)).any(|i| wet[j * n + i])) {
                    let (at, r) = (|k: usize| (k as f32 + BLOCK as f32 * 0.5) * CELL - half, BLOCK as f32 * 0.5 * CELL + 1.0);
                    blocks.push(Bounds { c: Vec3::new(at(x), w.still(at(x), at(z)) + WATER_Y, at(z)), h: Vec3::new(r, 0.2, r), r: 0.0 });
                }
            }
        }
        Self { n, half, sea, gap, blocks, plane: WATER_Y }
    }

    /// Whether any water shows, given a test for what is in view.
    pub fn seen(&self, view: impl Fn(&Bounds) -> bool) -> bool {
        let (h, out) = (self.half, self.half * 8.0);
        let (m, w) = ((h + out) * 0.5, (out - h) * 0.5);
        // On a sea map also anything past its edge.
        let rim = [(m, 0.0, w, out), (-m, 0.0, w, out), (0.0, m, h, w), (0.0, -m, h, w)];
        self.blocks.iter().any(&view) || self.sea && rim.iter().any(|&(x, z, hx, hz)| view(&Bounds { c: Vec3::new(x, 0.0, z), h: Vec3::new(hx, 0.5, hz), r: 0.0 }))
    }

    /// Two triangles (x, z) for each place `seen` looks at.
    pub fn sheet(&self) -> Vec<[f32; 2]> {
        let (h, out) = (self.half, self.half * 8.0);
        let rim = [[-out, -out, -h, out], [h, -out, out, out], [-h, -out, h, -h], [-h, h, h, out]];
        let blocks = self.blocks.iter().map(|b| [b.c.x - b.h.x, b.c.z - b.h.z, b.c.x + b.h.x, b.c.z + b.h.z]);
        blocks.chain(rim.into_iter().filter(|_| self.sea)).flat_map(|[x, z, x2, z2]| [[x, z], [x, z2], [x2, z], [x2, z], [x, z2], [x2, z2]]).collect()
    }

    /// Metres from `p` to the nearest water, or less.
    fn gap(&self, p: Vec2) -> f32 {
        let q = p.clamp(Vec2::splat(-self.half), Vec2::splat(self.half));
        let c = ((q + self.half) / CELL).min(Vec2::splat(self.n as f32 - 1.0));
        let d = self.gap[c.y as usize * self.n + c.x as usize];
        if self.sea {
            d.min(self.half - p.abs().max_element()).max(0.0)
        } else {
            d.max(p.distance(q))
        }
    }

    /// Whether water comes within `r` of the triangle.
    fn near(&self, [a, b, c]: [Vec2; 3], r: f32, depth: u32) -> bool {
        let m = (a + b + c) / 3.0;
        let d = self.gap(m);
        if d <= r {
            return true;
        }
        if d > r + m.distance(a).max(m.distance(b)).max(m.distance(c)) {
            return false;
        }
        let (x, y, z) = ((a + b) * 0.5, (b + c) * 0.5, (c + a) * 0.5);
        depth == 0 || [[a, x, z], [x, b, y], [z, y, c], [x, y, z]].into_iter().any(|t| self.near(t, r, depth - 1))
    }

    /// Whether `b`, or the shadow it throws from `sun`, may be mirrored in
    /// water as seen from `eye`.
    pub fn mirrors(&self, b: &Bounds, eye: Vec3, sun: Option<Vec3>) -> bool {
        let (up, top) = (eye.y - self.plane, b.c.y + b.h.y + b.r - self.plane);
        if up < 1.0 {
            return true;
        }
        if top <= 0.0 {
            return false;
        }
        let foot = flat(b.c);
        let tip = foot + (flat(eye) - foot) * (top / (up + top));
        let end = sun.map_or(foot, |s| foot - flat(s) * (top / s.y.max(0.1)));
        // Waves bend the picture by up to 0.06 of the screen.
        let r = b.r + 3.0 + 0.06 * eye.distance(b.c);
        if b.h.x.max(b.h.z) < 5.0 {
            return self.near([foot, tip, end], r + b.h.x.hypot(b.h.z), 4);
        }
        let q = Vec2::new(b.h.x, b.h.z) * 0.5;
        [Vec2::new(-q.x, -q.y), Vec2::new(q.x, -q.y), Vec2::new(-q.x, q.y), q].into_iter().any(|o| self.near([foot + o, tip + o, end + o], r + q.length(), 4))
    }
}
