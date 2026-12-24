//! The ground a base makes for itself. Every finished building adds to one
//! shared yard, and gets a service road from its front to the rest of the
//! base and on to the map's own roads. Painted into the land texture's road
//! layer (land.rs) as the match goes; the simulation knows nothing of it.
use crate::assets3d::World;
use crate::land::{half_float, MARGIN};
use std::collections::{BinaryHeap, HashSet};

/// What a side builds on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cover {
    /// Poured concrete in big square bays.
    Concrete,
    /// Precast airfield slabs, two metres by six, weeds in the joints.
    Slabs,
    /// Rolled earth, and tracks instead of roads.
    Earth,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Site {
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub hx: f32,
    pub hz: f32,
    pub owner: usize,
    pub cover: Cover,
    /// Stands in the shared yard, not out on its own like a gun or a trap.
    pub yard: bool,
    /// Goes in and out over the back: a naval yard's front is its pier.
    pub back: bool,
    /// Up and running; until then the ground is only churned.
    pub done: bool,
}

impl Site {
    /// Signed distance to the walls grown by `pad`, positive inside.
    fn inside(&self, x: f32, z: f32, pad: f32) -> f32 {
        let (s, c) = self.yaw.sin_cos();
        let (dx, dz) = (x - self.x, z - self.z);
        let (qx, qz) = ((dx * c - dz * s).abs() - self.hx - pad, (dx * s + dz * c).abs() - self.hz - pad);
        -(qx.max(qz).min(0.0) + qx.max(0.0).hypot(qz.max(0.0)))
    }
    fn door(&self, out: f32) -> (f32, f32) {
        let (s, c) = self.yaw.sin_cos();
        let d = (self.hz + out) * if self.back { -1.0 } else { 1.0 };
        (self.x + s * d, self.z + c * d)
    }
}

/// Room a building keeps round its walls, and the widest gap between two
/// that the yard closes over.
const APRON: f32 = 3.0;
const CLOSE: i32 = 6;
/// Half-width of a service road.
const HALF: f32 = 2.3;
/// Beyond this from the edge nothing of a yard or a road is drawn.
const FADE: f32 = 4.2;

struct Base {
    owner: usize,
    cover: Cover,
    sites: Vec<Site>,
    roads: Vec<Vec<[f32; 2]>>,
    /// The yard in the frame of the first building: metres in from its edge,
    /// one cell a metre.
    at: (f32, f32),
    trig: (f32, f32),
    lo: (i32, i32),
    size: (usize, usize),
    field: Vec<f32>,
}

/// Which rows and columns of a texture changed.
#[derive(Clone, Copy)]
pub struct Rect {
    pub x0: usize,
    pub z0: usize,
    pub x1: usize,
    pub z1: usize,
}

pub struct Bases {
    /// The road layer as baked, and as painted.
    old: Vec<[u16; 4]>,
    pub px: Vec<[u16; 4]>,
    pub size: usize,
    ld: f32,
    ts: f32,
    roads: Vec<crate::land::Road>,
    bases: Vec<Base>,
}

fn unhalf(h: u16) -> f32 {
    let (s, e, m) = ((h as u32 & 0x8000) << 16, (h as u32 >> 10) & 31, h as u32 & 0x3ff);
    if e == 0 {
        return 0.0;
    }
    f32::from_bits(s | ((e + 112) << 23) | (m << 13))
}

fn sstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Bases {
    /// `texels`: the land texture, whose second layer is the roads.
    pub fn new(id: &str, texels: &[u16], size: usize, half: f32) -> Self {
        let old: Vec<[u16; 4]> = texels[size * size * 4..].chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
        let ld = half + MARGIN;
        Self { px: old.clone(), old, size, ld, ts: ld * 2.0 / size as f32, roads: crate::land::roads(id), bases: Vec::new() }
    }

    /// Take in a building, new or just finished. Gives back what to upload.
    pub fn add(&mut self, s: Site, w: &World, blockers: &[u8]) -> Option<Rect> {
        if !s.yard {
            return None;
        }
        let k = match self.bases.iter().position(|b| b.owner == s.owner) {
            Some(k) => k,
            None => {
                let (sn, c) = s.yaw.sin_cos();
                self.bases.push(Base { owner: s.owner, cover: s.cover, sites: Vec::new(), roads: Vec::new(), at: (s.x, s.z), trig: (sn, c), lo: (0, 0), size: (0, 0), field: Vec::new() });
                self.bases.len() - 1
            }
        };
        match self.bases[k].sites.iter_mut().find(|o| (o.x, o.z) == (s.x, s.z)) {
            Some(o) => *o = s,
            None => self.bases[k].sites.push(s),
        }
        if !s.done {
            return None;
        }
        let road = self.route(k, &s, w, blockers);
        self.bases[k].roads.extend(road);
        self.bases[k].lay_yard(w);
        Some(self.paint(k, w))
    }

    fn paint(&mut self, k: usize, w: &World) -> Rect {
        let b = &self.bases[k];
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        let mut grow = |x: f32, z: f32, r: f32| {
            (lo[0], lo[1]) = (lo[0].min(x - r), lo[1].min(z - r));
            (hi[0], hi[1]) = (hi[0].max(x + r), hi[1].max(z + r));
        };
        for s in b.sites.iter().filter(|s| s.done) {
            grow(s.x, s.z, s.hx.hypot(s.hz) + APRON + CLOSE as f32 + FADE);
        }
        for p in b.roads.iter().flatten() {
            grow(p[0], p[1], HALF + FADE);
        }
        let cell = |v: f32| ((v + self.ld) / self.ts).clamp(0.0, self.size as f32 - 1.0) as usize;
        let r = Rect { x0: cell(lo[0]), z0: cell(lo[1]), x1: cell(hi[0]) + 1, z1: cell(hi[1]) + 1 };
        for iz in r.z0..r.z1 {
            let row = iz * self.size;
            self.px[row + r.x0..row + r.x1].copy_from_slice(&self.old[row + r.x0..row + r.x1]);
        }
        for b in &self.bases {
            if b.cover != Cover::Earth {
                b.paint_yard(&mut self.px, self.size, self.ld, self.ts, r, w);
            }
            for road in &b.roads {
                paint_road(&mut self.px, self.size, self.ld, self.ts, r, road, b.cover);
            }
        }
        r
    }

    /// Worn earth over the whole yard of a side that paves nothing, for the
    /// ground splat's first channel.
    pub fn earth(&self, owner: usize, x: f32, z: f32) -> Option<f32> {
        let b = self.bases.iter().find(|b| b.owner == owner)?;
        Some(b.edge(x, z))
    }

    /// Whether (x, z) is built over: nothing small and green stays there.
    pub fn covers(&self, x: f32, z: f32) -> bool {
        self.bases.iter().any(|b| b.edge(x, z) > -0.4 || b.roads.iter().any(|r| r.windows(2).any(|s| crate::land::seg(x, z, s[0], s[1]) < HALF + 0.5)))
    }

    /// The way from a new building's front to the nearest road, the base's
    /// own or the map's: two-metre cells along the base's lines, as few
    /// turns as it can, round walls, trees, water and slopes.
    fn route(&self, k: usize, s: &Site, w: &World, blockers: &[u8]) -> Option<Vec<[f32; 2]>> {
        const C: f32 = 2.0;
        const R: i32 = 56;
        const N: usize = (R * 2 + 1) as usize;
        const DIRS: [(i32, i32); 8] = [(0, 1), (1, 1), (1, 0), (1, -1), (0, -1), (-1, -1), (-1, 0), (-1, 1)];
        let b = &self.bases[k];
        let (sn, c) = b.trig;
        let door = s.door(HALF + 1.0);
        let world = |i: i32, j: i32| {
            let (lx, lz) = (i as f32 * C, j as f32 * C);
            (door.0 + lx * c + lz * sn, door.1 - lx * sn + lz * c)
        };
        let all: Vec<&Site> = self.bases.iter().flat_map(|b| &b.sites).collect();
        let n = w.n as i32;
        let blocked = |x: f32, z: f32| {
            let (cx, cz) = (((x + w.half) * 0.5).floor() as i32, ((z + w.half) * 0.5).floor() as i32);
            if cx < 1 || cz < 1 || cx >= n - 1 || cz >= n - 1 || blockers.get((cz * n + cx) as usize).is_some_and(|&b| b != 0) {
                return true;
            }
            let h = |dx: i32, dz: i32| w.ht[((cz + dz) * w.v as i32 + cx + dx) as usize];
            let (a, b, c, d) = (h(0, 0), h(1, 0), h(0, 1), h(1, 1));
            let (lo, hi) = (a.min(b).min(c).min(d), a.max(b).max(c).max(d));
            lo < 0.35 || hi - lo > 1.3
        };
        // Cost of a cell; none where no road can go.
        let step = |x: f32, z: f32| -> Option<f32> {
            let near = all.iter().map(|o| o.inside(x, z, 0.0)).fold(f32::MIN, f32::max);
            if near > -HALF + 0.3 || blocked(x, z) {
                return None;
            }
            Some(if near > -HALF - 1.2 { 1.9 } else { 1.0 })
        };
        let own = |x: f32, z: f32| b.roads.iter().any(|r| r.windows(2).any(|s| crate::land::seg(x, z, s[0], s[1]) < 1.1));
        let map = |x: f32, z: f32| self.roads.iter().any(|r| r.kind < 1.5 && r.edge(x, z) > 0.6);
        let id = |i: i32, j: i32| ((j + R) as usize) * N + (i + R) as usize;
        let mut best = vec![f32::MAX; N * N];
        let mut from: Vec<(u32, u8)> = vec![(u32::MAX, 0); N * N];
        #[derive(PartialEq)]
        struct Node(f32, i32, i32, u8);
        impl Eq for Node {}
        impl PartialOrd for Node {
            fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
                Some(self.cmp(o))
            }
        }
        impl Ord for Node {
            fn cmp(&self, o: &Self) -> std::cmp::Ordering {
                o.0.total_cmp(&self.0).then(o.1.cmp(&self.1)).then(o.2.cmp(&self.2))
            }
        }
        let mut heap = BinaryHeap::new();
        // Straight out of the front to begin with.
        let (fs, fc) = s.yaw.sin_cos();
        let (fs, fc) = if s.back { (-fs, -fc) } else { (fs, fc) };
        let out = (0..8u8).max_by(|&p, &q| {
            let d = |k: u8| {
                let (i, j) = DIRS[k as usize];
                let (x, z) = (i as f32 * c + j as f32 * sn, -(i as f32) * sn + j as f32 * c);
                (x * fs + z * fc) / x.hypot(z)
            };
            d(p).total_cmp(&d(q))
        })?;
        best[id(0, 0)] = 0.0;
        heap.push(Node(0.0, 0, 0, out));
        let mut end = None;
        let mut done = HashSet::new();
        while let Some(Node(cost, i, j, dir)) = heap.pop() {
            if !done.insert((i, j)) {
                continue;
            }
            let (x, z) = world(i, j);
            if own(x, z) || map(x, z) {
                end = Some((i, j));
                break;
            }
            if cost > 95.0 {
                break;
            }
            for (k, &(di, dj)) in DIRS.iter().enumerate() {
                let (a, b) = (i + di, j + dj);
                if a.abs() > R || b.abs() > R || done.contains(&(a, b)) {
                    continue;
                }
                let (x, z) = world(a, b);
                let Some(c) = step(x, z) else { continue };
                let turn = (k as i32 - i32::from(dir)).rem_euclid(8);
                let bend = [0.0, 1.6, 3.0, 9.0, 30.0, 9.0, 3.0, 1.6][turn as usize];
                let long = if k % 2 == 1 { 1.5 } else { 1.0 };
                let v = cost + c * long + bend;
                if v < best[id(a, b)] {
                    best[id(a, b)] = v;
                    from[id(a, b)] = (id(i, j) as u32, k as u8);
                    heap.push(Node(v, a, b, k as u8));
                }
            }
        }
        // A base with no road in reach still gets its own main street.
        let front = s.door(-0.5);
        let Some((i, j)) = end else {
            return self.bases[k].roads.is_empty().then(|| {
                let (sx, sz) = (fc * 14.0, -fs * 14.0);
                let mid = s.door(HALF + 3.0);
                vec![[mid.0 - sx, mid.1 - sz], [mid.0 + sx, mid.1 + sz]]
            });
        };
        let mut pts = Vec::new();
        let mut at = id(i, j);
        loop {
            let (x, z) = world((at % N) as i32 - R, (at / N) as i32 - R);
            pts.push([x, z]);
            if from[at].0 == u32::MAX {
                break;
            }
            at = from[at].0 as usize;
        }
        // Meet the middle of the road it joins.
        if let Some(p) = pts.first().copied() {
            let near = b.roads.iter().flat_map(|r| r.windows(2)).chain(self.roads.iter().filter(|r| r.kind < 1.5).flat_map(|r| r.pts.windows(2))).map(|s| nearest(p, s[0], s[1])).min_by(|a, b| (a[0] - p[0]).hypot(a[1] - p[1]).total_cmp(&(b[0] - p[0]).hypot(b[1] - p[1])));
            if let Some(q) = near.filter(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < 9.0) {
                pts.insert(0, q);
            }
        }
        pts.push([front.0, front.1]);
        pts.reverse();
        Some(eased(&pts))
    }
}

fn nearest(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / (dx * dx + dz * dz).max(1e-6)).clamp(0.0, 1.0);
    [a[0] + dx * t, a[1] + dz * t]
}

/// Straight runs with the corners taken round.
fn eased(pts: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut run: Vec<[f32; 2]> = Vec::new();
    for &p in pts {
        if let [.., a, b] = run[..] {
            let (u, v) = ([b[0] - a[0], b[1] - a[1]], [p[0] - b[0], p[1] - b[1]]);
            if (u[0] * v[1] - u[1] * v[0]).abs() < 0.02 * u[0].hypot(u[1]) * v[0].hypot(v[1]) + 1e-4 && u[0] * v[0] + u[1] * v[1] > 0.0 {
                run.pop();
            }
        }
        run.push(p);
    }
    let mut out = vec![run[0]];
    for k in 1..run.len().saturating_sub(1) {
        let (a, b, c) = (run[k - 1], run[k], run[k + 1]);
        let (la, lc) = ((a[0] - b[0]).hypot(a[1] - b[1]), (c[0] - b[0]).hypot(c[1] - b[1]));
        let r = (la.min(lc) * 0.5).min(5.0);
        let p = [b[0] + (a[0] - b[0]) / la.max(1e-3) * r, b[1] + (a[1] - b[1]) / la.max(1e-3) * r];
        let q = [b[0] + (c[0] - b[0]) / lc.max(1e-3) * r, b[1] + (c[1] - b[1]) / lc.max(1e-3) * r];
        for i in 0..=6 {
            let t = i as f32 / 6.0;
            let k = |u: f32, v: f32, w: f32| u * (1.0 - t) * (1.0 - t) + 2.0 * v * t * (1.0 - t) + w * t * t;
            out.push([k(p[0], b[0], q[0]), k(p[1], b[1], q[1])]);
        }
    }
    if run.len() > 1 {
        out.push(run[run.len() - 1]);
    }
    out
}

impl Base {
    fn local(&self, x: f32, z: f32) -> (f32, f32) {
        let (dx, dz) = (x - self.at.0, z - self.at.1);
        (dx * self.trig.1 - dz * self.trig.0, dx * self.trig.0 + dz * self.trig.1)
    }

    /// Metres in from the edge of the yard, negative outside.
    fn edge(&self, x: f32, z: f32) -> f32 {
        let (lx, lz) = self.local(x, z);
        let (u, v) = (lx - self.lo.0 as f32 - 0.5, lz - self.lo.1 as f32 - 0.5);
        let (iu, iv) = (u.floor(), v.floor());
        if iu < 0.0 || iv < 0.0 || iu as usize + 1 >= self.size.0 || iv as usize + 1 >= self.size.1 {
            return -99.0;
        }
        let (fu, fv) = (u - iu, v - iv);
        let i = iv as usize * self.size.0 + iu as usize;
        let f = &self.field;
        let top = f[i] + (f[i + 1] - f[i]) * fu;
        let low = f[i + self.size.0] + (f[i + self.size.0 + 1] - f[i + self.size.0]) * fu;
        top + (low - top) * fv
    }

    /// Every finished building's apron, the gaps between neighbours closed
    /// over, trees and water left out.
    fn lay_yard(&mut self, w: &World) {
        let pad = CLOSE + FADE as i32 + 3;
        let (mut lo, mut hi) = ((i32::MAX, i32::MAX), (i32::MIN, i32::MIN));
        let sites: Vec<Site> = self.sites.iter().filter(|s| s.done).copied().collect();
        for s in &sites {
            let (x, z) = self.local(s.x, s.z);
            let r = s.hx.max(s.hz) * std::f32::consts::SQRT_2 + APRON;
            lo = (lo.0.min((x - r) as i32 - pad), lo.1.min((z - r) as i32 - pad));
            hi = (hi.0.max((x + r) as i32 + pad), hi.1.max((z + r) as i32 + pad));
        }
        let (nx, nz) = ((hi.0 - lo.0) as usize, (hi.1 - lo.1) as usize);
        self.lo = lo;
        self.size = (nx, nz);
        let (sn, c) = self.trig;
        let world = |i: usize, j: usize| {
            let (lx, lz) = (lo.0 as f32 + i as f32 + 0.5, lo.1 as f32 + j as f32 + 0.5);
            (self.at.0 + lx * c + lz * sn, self.at.1 - lx * sn + lz * c)
        };
        let mut m = vec![false; nx * nz];
        for j in 0..nz {
            for i in 0..nx {
                let (x, z) = world(i, j);
                m[j * nx + i] = sites.iter().any(|s| s.inside(x, z, APRON) > 0.0);
            }
        }
        // Grown and shrunk again by the same box, which keeps the corners square.
        let sweep = |m: &[bool], want: bool| -> Vec<bool> {
            let pass = |m: &[bool], along: bool| -> Vec<bool> {
                let mut out = vec![!want; m.len()];
                for j in 0..nz as i32 {
                    for i in 0..nx as i32 {
                        let hit = (-CLOSE..=CLOSE).any(|k| {
                            let (a, b) = if along { (i + k, j) } else { (i, j + k) };
                            a >= 0 && b >= 0 && a < nx as i32 && b < nz as i32 && m[b as usize * nx + a as usize] == want
                        });
                        if hit {
                            out[j as usize * nx + i as usize] = want;
                        }
                    }
                }
                out
            };
            pass(&pass(m, true), false)
        };
        let grown = sweep(&m, true);
        let mut m = sweep(&grown, false);
        for j in 0..nz {
            for i in 0..nx {
                let (x, z) = world(i, j);
                if w.height(x, z) < 0.45 {
                    m[j * nx + i] = false;
                }
            }
        }
        for (_, t) in &w.trees {
            let (lx, lz) = self.local(t.x, t.z);
            let (i, j) = ((lx.floor() as i32) - lo.0, (lz.floor() as i32) - lo.1);
            if i < 2 || j < 2 || i >= nx as i32 - 2 || j >= nz as i32 - 2 || sites.iter().any(|s| s.inside(t.x, t.z, 1.0) > 0.0) {
                continue;
            }
            for (a, b) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                m[(j + b) as usize * nx + (i + a) as usize] = false;
            }
        }
        // Distance to the other side of the edge, from both sides.
        let far = |want: bool| -> Vec<f32> {
            let mut d: Vec<f32> = m.iter().map(|&v| if v == want { 0.0 } else { 99.0 }).collect();
            for (rows, sign) in [(false, -1i32), (true, 1i32)] {
                for a in 0..nz as i32 {
                    let j = if rows { nz as i32 - 1 - a } else { a };
                    for e in 0..nx as i32 {
                        let i = if rows { nx as i32 - 1 - e } else { e };
                        let mut v = d[(j as usize) * nx + i as usize];
                        for (di, dj, k) in [(sign, 0, 1.0), (0, sign, 1.0), (sign, sign, 1.414), (-sign, sign, 1.414)] {
                            let (p, q) = (i + di, j + dj);
                            if p >= 0 && q >= 0 && p < nx as i32 && q < nz as i32 {
                                v = v.min(d[q as usize * nx + p as usize] + k);
                            }
                        }
                        d[(j as usize) * nx + i as usize] = v;
                    }
                }
            }
            d
        };
        let (out, inn) = (far(true), far(false));
        self.field = m.iter().zip(out.iter().zip(&inn)).map(|(&v, (o, i))| if v { i - 0.5 } else { 0.5 - o }).collect();
    }

    fn paint_yard(&self, px: &mut [[u16; 4]], size: usize, ld: f32, ts: f32, r: Rect, w: &World) {
        let kind = half_float(if self.cover == Cover::Slabs { 4.0 } else { 3.0 });
        // The shader lays the joints along these.
        let turn = [half_float(self.trig.1), half_float(self.trig.0)];
        for iz in r.z0..r.z1 {
            for ix in r.x0..r.x1 {
                let (x, z) = ((ix as f32 + 0.5) * ts - ld, (iz as f32 + 0.5) * ts - ld);
                let e = self.edge(x, z);
                if e < -FADE || x.abs() > w.half || z.abs() > w.half {
                    continue;
                }
                let t = &mut px[iz * size + ix];
                let was = unhalf(t[2]);
                if was > -0.1 && unhalf(t[3]) > -0.5 && unhalf(t[3]) < 2.5 || was > e {
                    continue;
                }
                *t = [turn[0], turn[1], half_float(e), kind];
            }
        }
    }
}

fn paint_road(px: &mut [[u16; 4]], size: usize, ld: f32, ts: f32, r: Rect, pts: &[[f32; 2]], cover: Cover) {
    let half = if cover == Cover::Earth { 1.9 } else { HALF };
    let cell = |v: f32| ((v + ld) / ts).clamp(0.0, size as f32 - 1.0) as usize;
    let total: f32 = pts.windows(2).map(|s| (s[1][0] - s[0][0]).hypot(s[1][1] - s[0][1])).sum();
    let mut run = 0.0;
    for s in pts.windows(2) {
        let ([ax, az], [bx, bz]) = (s[0], s[1]);
        let (dx, dz) = (bx - ax, bz - az);
        let len = dx.hypot(dz);
        if len < 1e-3 {
            continue;
        }
        let pad = half + FADE;
        for iz in cell(az.min(bz) - pad).max(r.z0)..=cell(az.max(bz) + pad).min(r.z1 - 1) {
            for ix in cell(ax.min(bx) - pad).max(r.x0)..=cell(ax.max(bx) + pad).min(r.x1 - 1) {
                let (x, z) = ((ix as f32 + 0.5) * ts - ld, (iz as f32 + 0.5) * ts - ld);
                let t = (((x - ax) * dx + (z - az) * dz) / (len * len)).clamp(0.0, 1.0);
                let (ox, oz) = (x - ax - dx * t, z - az - dz * t);
                let e = half - ox.hypot(oz);
                if e < -FADE {
                    continue;
                }
                let p = &mut px[iz * size + ix];
                let (was, kind) = (unhalf(p[2]), unhalf(p[3]));
                // Over any yard; under a wider road; its verge gives way to both.
                if e > 0.0 && kind > 2.5 || e > was {
                    let along = run + len * t;
                    let lat = ox.hypot(oz) * if dx * oz - dz * ox < 0.0 { -1.0 } else { 1.0 };
                    let k = if cover == Cover::Earth { -0.95 * sstep(0.0, 5.0, along.min(total - along) + 3.0).max(0.4) } else { 0.02 };
                    let fold = 64.0 - (along.rem_euclid(128.0) - 64.0).abs();
                    *p = [lat, fold, e, k].map(half_float);
                }
            }
        }
        run += len;
    }
}
