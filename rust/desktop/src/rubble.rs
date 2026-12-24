//! Buildings brought down: each breaks into a few pieces that fold in and
//! drop (`torn` in shader.wgsl), and leaves a heap of its own rubble.
use glam::{Mat4, Vec3};
use std::f32::consts::TAU;

use crate::assets3d::Models;
use crate::scaffold::Plan;
use crate::trenches::Mesh;
use crate::view3d::{Draw, Inst};

/// `Inst::tint[3]` of the first piece of a building coming down, and the step
/// to the next.
const DOWN: f32 = 3.42;
const NEXT: f32 = 0.005;
/// The number of all of it in one piece.
const WHOLE: u32 = 12;
/// `Inst::tint[3]` of a heap.
const HEAP: f32 = 3.05;
const LUMPS: u32 = 84;
/// How many shapes of heap there are, for a base and for a town.
const SHAPES: u32 = 3;
/// Most heaps of base buildings on the field, and how long one lies there.
const MOST: usize = 28;
const LIES: f32 = 240.0;

/// Above this a building comes down like a tower: on its own ground.
const TALL: f32 = 15.5;

/// The random number of a thing standing here, as `vs_model` works it out.
pub(crate) fn own(at: Vec3) -> f32 {
    let p = Vec3::new((at.x * 2.0).floor(), 5.0, (at.z * 2.0).floor()) * 0.318_309_9 + 0.1;
    let p = (p - p.floor()) * 17.0;
    let k = p.x * p.y * p.z * (p.x + p.y + p.z);
    k - k.floor()
}

fn hash(k: u32) -> f32 {
    let x = k.wrapping_mul(0x9e37_79b1) ^ 0x5bd1_e995;
    let x = (x ^ (x >> 15)).wrapping_mul(0x85eb_ca6b);
    (x ^ (x >> 13)) as f32 / u32::MAX as f32
}
fn ease(a: f32, b: f32, v: f32) -> f32 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What a heap is made of: its bulk, and the pieces lying in it.
struct Stuff {
    bulk: [u32; 3],
    slab: [u32; 2],
    /// Beams, and thin sheet; sheet off a base keeps its paint.
    beam: u32,
    sheet: u32,
    painted: bool,
}
const BASE: Stuff = Stuff { bulk: [0x78756e, 0x6c6963, 0x827e76], slab: [0x98958d, 0x827f78], beam: 0x4a4642, sheet: 0xc8c8c8, painted: true };
const TOWN: Stuff = Stuff { bulk: [0x80776b, 0x766759, 0x8a8275], slab: [0xa09a8f, 0x8d8579], beam: 0x54402e, sheet: 0x6b5148, painted: false };

/// Half across a heap as modelled.
const WIDE: f32 = 3.0;

/// How high the bulk of heap `n` lies at `p`.
fn bulk(n: u32, x: f32, z: f32) -> f32 {
    let a = z.atan2(x);
    let own = hash(n * 7 + 1) * TAU;
    let rim = WIDE * (0.86 + 0.1 * (a * 2.0 + own).sin() + 0.07 * (a * 5.0 - own).sin());
    let r = (x.hypot(z) / rim).min(1.2);
    let lump = 0.17 * (x * 2.1 + own).sin() * (z * 1.8 - own).cos() + 0.1 * (x * 4.3 - z * 3.1 + own).sin();
    (0.66 + lump) * (1.0 - r.powf(1.6)) - 0.14 * r
}

/// Heap `n`, and how many of its vertices are not lumps.
fn heap(n: u32, s: &Stuff) -> (Mesh, usize) {
    let mut m = Mesh::default();
    let h = |k: u32| hash(n * 977 + k);
    let at = |ring: usize, k: usize| {
        let r = [0.0f32, 0.7, 1.3, 1.9, 2.4, 2.85, 3.4][ring];
        let a = (k as f32 + 0.5 * (ring % 2) as f32) / 18.0 * TAU;
        let (x, z) = (a.cos() * r, a.sin() * r);
        Vec3::new(x, bulk(n, x, z), z)
    };
    for ring in 0..6 {
        for k in 0..18 {
            let c = s.bulk[(h((ring * 18 + k) as u32) * 2.99) as usize];
            m.quad(at(ring + 1, k), at(ring, k), at(ring, k + 1), at(ring + 1, k + 1), c, 245, 0);
        }
    }
    // Floor and wall slabs lying askew, half sunk in.
    for k in 0..6u32 {
        let q = |i: u32| h(700 + k * 8 + i);
        let (r, a) = (WIDE * 0.6 * q(0).sqrt(), (k as f32 + q(1)) / 6.0 * TAU);
        let (x, z) = (a.cos() * r, a.sin() * r);
        let c = Vec3::new(x, bulk(n, x, z) + 0.1, z);
        m.cube(c, Vec3::new(0.6 + 0.9 * q(2), 0.16, 0.5 + 0.6 * q(3)), q(4) * TAU, 0.2 + 0.65 * q(5), s.slab[(k % 2) as usize], 235, 0);
    }
    for k in 0..4u32 {
        let q = |i: u32| h(900 + k * 8 + i);
        let (r, a) = (WIDE * 0.6 * q(0), q(1) * TAU);
        let (x, z) = (a.cos() * r, a.sin() * r);
        let c = Vec3::new(x, bulk(n, x, z) + 0.12, z);
        m.cube(c, Vec3::new(0.1 + 0.08 * q(5), 0.12, 0.9 + 1.0 * q(2)), q(3) * TAU, q(4) * 1.1 - 0.55, s.beam, 230, 0);
    }
    // Sheet off the walls and the roof: what it was painted like.
    let from = m.v.len();
    for k in 0..5u32 {
        let q = |i: u32| h(1100 + k * 8 + i);
        let (r, a) = (WIDE * (0.15 + 0.55 * q(0)), (k as f32 + q(1)) / 5.0 * TAU);
        let (x, z) = (a.cos() * r, a.sin() * r);
        let c = Vec3::new(x, bulk(n, x, z).max(0.0) + 0.1, z);
        m.cube(c, Vec3::new(0.5 + 0.6 * q(2), 0.045, 0.4 + 0.45 * q(3)), q(4) * TAU, q(5) * 0.9 - 0.45, s.sheet, 205, 0);
    }
    if s.painted {
        for v in &mut m.v[from..] {
            v.mat[1] = 235;
        }
    }
    let near = m.v.len();
    // Lumps, thick in the middle and thin at the rim, some thrown clear: the
    // big ones first, as only those are drawn from far off.
    let mut lumps: Vec<(f32, u32)> = (0..LUMPS)
        .map(|k| {
            let q = |i: u32| h(200 + k * 8 + i);
            ((0.1 + 0.42 * q(2).powi(3)) * (1.2 - 0.6 * 1.12 * q(0).powf(0.7)), k)
        })
        .collect();
    lumps.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (size, k) in lumps {
        let q = |i: u32| h(200 + k * 8 + i);
        let (r, a) = (WIDE * 1.12 * q(0).powf(0.7), q(1) * TAU);
        let (x, z) = (a.cos() * r, a.sin() * r);
        let c = Vec3::new(x, bulk(n, x, z).max(0.0) + size * 0.08, z);
        let col = if q(3) < 0.35 { s.slab[(q(4) * 1.99) as usize] } else { s.bulk[(q(4) * 2.99) as usize] };
        m.cube(c, Vec3::new(size * (1.0 + q(5)), size * 0.7, size), q(6) * TAU, q(7) * 1.4 - 0.7, col, 240, 0);
    }
    (m, near)
}

/// To be called once everything before them has its levels of detail: these
/// bring their own.
pub fn add_models(out: &mut Models) {
    for n in 0..SHAPES {
        for (name, n, stuff) in [("base", n, &BASE), ("town", n + 40, &TOWN)] {
            let (m, near) = heap(n, stuff);
            m.into_model(out, &format!("rubble:{name}:{}", n % 40));
            let first = out.flat[out.flat.len() - 1].0;
            // 24 vertices and 36 indices to a lump.
            let upto = |lumps: usize| (first, ((near + lumps * 24) / 4 * 6) as u32);
            out.lods.push([upto(30), upto(6)]);
            out.errs.push([0.2, 0.4]);
        }
    }
}

/// The heaps that together cover `half` the ground of a building at `at`
/// which stood `top` high, each with its model.
fn strewn(m: &Models, at: Mat4, mid: Vec3, half: (f32, f32), top: f32, town: bool, seed: u32, ground: &impl Fn(f32, f32) -> f32) -> Vec<(usize, Mat4)> {
    let tiles = |h: f32| (h / 3.1).round().clamp(1.0, 4.0);
    let (nx, nz) = (tiles(half.0), tiles(half.1));
    let (w, d) = (half.0 / nx, half.1 / nz);
    let mut out = Vec::new();
    // One more in the middle ties four or more together.
    let n = (nx * nz) as u32;
    for k in 0..n + u32::from(n > 3) {
        let h = |i: u32| hash(seed.wrapping_mul(131).wrapping_add(k * 8 + i));
        let (i, j) = ((k % nx as u32) as f32, (k / nx as u32) as f32);
        let mut o = Vec3::new((h(0) - 0.5) * w * 0.35, 0.0, (h(1) - 0.5) * d * 0.35);
        if k < n {
            o += Vec3::new((2.0 * i + 1.0 - nx) * w, 0.0, (2.0 * j + 1.0 - nz) * d);
        }
        let p = at.transform_point3(mid + o);
        // Highest in the middle, or a big one is a field of equal humps.
        let far = (o.x / half.0).hypot(o.z / half.1).min(1.0);
        let up = (0.62 + 0.03 * top).min(1.35) * (1.15 - 0.45 * far) * (0.85 + 0.3 * h(2));
        let wide = w.max(d).max(0.62 * w.hypot(d)) * (if n == 1 { 1.3 } else { 1.5 } + 0.2 * h(3)) / WIDE;
        let id = format!("rubble:{}:{}", if town { "town" } else { "base" }, (h(4) * SHAPES as f32) as u32 % SHAPES);
        let y = ground(p.x, p.z);
        // The far end of a dock is in the water.
        let Some(mi) = m.get(&id).filter(|_| y > 0.01) else { continue };
        out.push((mi, Mat4::from_translation(Vec3::new(p.x, y - 0.02, p.z)) * Mat4::from_rotation_y(h(5) * TAU) * Mat4::from_scale(Vec3::new(wide, up, wide))));
    }
    out
}

/// Where the effects of one coming down go: its middle, half its walls, its
/// height, and when it gives way and for how long it falls.
pub struct Ruin {
    pub p: Vec3,
    pub half: (f32, f32),
    pub yaw: f32,
    /// A building of a town's: no fuel or ammunition in it.
    pub town: bool,
    pub top: f32,
    pub wait: f32,
    pub secs: f32,
}

/// A building on its way down, and then the heap where it stood.
pub struct Fall {
    model: usize,
    base: Mat4,
    inst: Inst,
    born: f32,
    seed: u32,
    /// Its walls: middle and half of them in its own axes.
    mid: Vec3,
    half: (f32, f32),
    /// What of it stood, from its own floor.
    top: f32,
    wait: f32,
    secs: f32,
    heaps: Vec<(usize, Mat4)>,
    /// When the heap started to go.
    gone: Option<f32>,
    /// A town's: its place on the map (a ruin stands there after it).
    pub site: Option<u16>,
}

impl Fall {
    #[allow(clippy::too_many_arguments)]
    pub fn new(m: &Models, model: usize, plan: &Plan, base: Mat4, inst: Inst, born: f32, site: Option<u16>, ground: impl Fn(f32, f32) -> f32) -> Self {
        // One still going up falls from as high as it had come.
        let top = if inst.tint[3] > 3.1 { (inst.team[3] - base.w_axis.y).clamp(0.3, plan.peak) } else { plan.peak };
        let foot = m.list[model].foot;
        let mut span = [f32::MAX, f32::MIN, f32::MAX, f32::MIN];
        let mut heaps = Vec::new();
        let seed = (base.w_axis.x * 8.0) as i32 as u32 ^ ((base.w_axis.z * 8.0) as i32 as u32).rotate_left(13);
        // Wire, mines and sandbags leave nothing to climb over, and a town's
        // rubble is there as long as its ruin (`Strewn`).
        for (k, (walls, roof)) in plan.masses().enumerate() {
            let [x0, x1, z0, z1] = walls;
            span = [span[0].min(x0), span[1].max(x1), span[2].min(z0), span[3].max(z1)];
            if site.is_none() && top > 1.2 {
                let mid = Vec3::new((x0 + x1) * 0.5, 0.0, (z0 + z1) * 0.5);
                heaps.extend(strewn(m, base, mid, ((x1 - x0) * 0.5, (z1 - z0) * 0.5), roof.min(top), false, seed.wrapping_add(k as u32), &ground));
            }
        }
        if span[0] > span[1] {
            span = [-foot[0], foot[0], foot[1], foot[2]];
        }
        let (mid, half) = (Vec3::new((span[0] + span[1]) * 0.5, 0.0, (span[2] + span[3]) * 0.5), ((span[1] - span[0]) * 0.5, (span[3] - span[2]) * 0.5));
        // The windows of a tower go dark before it gives way.
        let wait = if site.is_none() { 0.1 } else if top > TALL { 0.55 } else { 0.25 };
        Self { model, base, inst, born, seed, mid, half, top, wait, secs: (0.75 + 0.055 * top).min(2.6), heaps, gone: None, site }
    }

    pub fn ruin(&self) -> Ruin {
        let yaw = self.base.x_axis.z.atan2(self.base.x_axis.x);
        Ruin { p: self.base.transform_point3(self.mid), half: self.half, yaw: -yaw, town: self.site.is_some(), top: self.top, wait: self.wait, secs: self.secs }
    }

    /// How far its rubble is up, 0-1: from here on it stands in its own dust.
    pub fn risen(&self, time: f32) -> f32 {
        ease(self.wait + self.secs * 0.35, self.wait + self.secs, time - self.born)
    }

    /// Building over any of it, or wearing out its time, clears it. False once it is
    /// not there any more.
    pub fn keep(&mut self, time: f32, built: impl Fn(Vec3) -> bool) -> bool {
        let age = time - self.born;
        // A replay wound back.
        if age < -0.1 {
            return false;
        }
        if self.gone.is_none() && (age > LIES && self.site.is_none() || age > self.wait + self.secs && self.heaps.iter().any(|h| built(h.1.w_axis.truncate()))) {
            self.gone = Some(time);
        }
        (age < self.wait + self.secs * 1.25 || !self.heaps.is_empty()) && self.gone.is_none_or(|g| time - g < 3.0)
    }

    pub fn draw(&self, m: &Models, time: f32, out: &mut Vec<Draw>) {
        self.pieces(m, time - self.born, out);
        let up = self.risen(time) * self.gone.map_or(1.0, |g| 1.0 - ease(0.0, 3.0, time - g));
        heaps(m, &self.heaps, &self.inst, up, out);
    }

    fn pieces(&self, m: &Models, age: f32, out: &mut Vec<Draw>) {
        let model = &m.list[self.model];
        let tall = self.top > TALL;
        let h = |k: u32| hash(self.seed.wrapping_add(k * 31));
        let whole = age < self.wait;
        for k in if whole { WHOLE..WHOLE + 1 } else if tall { 4..10 } else { 0..4u32 } {
            // The two halves of a tower's upper floors part as they go.
            let late = if k == 8 { 0.0 } else if k == 9 { 0.16 } else if tall { 0.03 } else { 0.22 * h(k) } * self.secs;
            let u = ((age - self.wait - late) / self.secs).max(0.0);
            if u >= 1.0 {
                continue;
            }
            let side = |b: u32| if k & b == 0 { -1.0 } else { 1.0 };
            let (hw, hd) = self.half;
            let (from, to, turn) = if k >= 8 {
                // Over to one side, but on its own ground.
                let a = h(3) * TAU;
                let way = Vec3::new(a.cos(), 0.0, a.sin()) + Vec3::X * side(1) * 0.8;
                (Vec3::Y * self.top * 0.42, way, 0.17 * u * u.sqrt())
            } else if tall {
                (Vec3::new(side(1) * hw * 0.5, 0.0, side(2) * hd * 0.5), Vec3::new(side(1), 0.0, side(2)), 0.34 * u)
            } else {
                // Its outer walls stand longest: the roof goes down between them.
                let a = 0.15 + 0.7 * h(k + 9);
                (self.mid + Vec3::new(side(1) * hw, 0.0, side(2) * hd), Vec3::new(-side(1) * a, 0.0, -side(2) * (1.0 - a)), (3.0 / hw.max(hd)).min(0.55) * (0.7 + 0.3 * h(k + 5)) * u * u.sqrt())
            };
            let sunk = (self.top + 0.4) * u * (0.12 + 0.88 * u);
            let fold = Mat4::from_translation(from) * Mat4::from_axis_angle(Vec3::Y.cross(to).normalize_or(Vec3::X), turn) * Mat4::from_translation(-from);
            let base = Mat4::from_translation(Vec3::NEG_Y * sunk) * self.base * fold;
            let mut inst = self.inst;
            let dark = 1.0 - 0.38 * ease(0.0, 0.7, u);
            inst.tint = [self.inst.tint[0] * dark, self.inst.tint[1] * dark * 0.98, self.inst.tint[2] * dark * 0.95, DOWN + NEXT * k as f32];
            // Below nothing: still standing, its lights going out.
            inst.team[3] = if whole { (age / self.wait).max(0.0) - 1.0 } else { u };
            inst.pc[3] = self.top;
            for (i, p) in model.parts.iter().enumerate() {
                let mut inst = inst;
                // A dish or a mast goes down whole, with the piece it stands on.
                let own = p.pivot != Vec3::ZERO;
                if own && !whole {
                    let up = tall && p.pivot.y > self.top * 0.42;
                    let on = u32::from(p.pivot.x > 0.0) + if up { 8 } else { 2 * u32::from(p.pivot.z > 0.0) + if tall { 4 } else { 0 } };
                    if on != k {
                        continue;
                    }
                    inst.tint[3] = DOWN + NEXT * WHOLE as f32;
                }
                // Its stains and its number stay what they were.
                inst.tint[3] += NEXT * 0.4 * self::own(self.base.w_axis.truncate());
                inst.m = (base * Mat4::from_translation(p.pivot)).to_cols_array_2d();
                inst.m[0][3] = 1.0;
                out.push(Draw { part: model.first + i as u32, inst });
            }
        }
    }
}

/// Heaps `up` out of the ground, 0-1, in the paint of what they were.
fn heaps(m: &Models, list: &[(usize, Mat4)], of: &Inst, up: f32, out: &mut Vec<Draw>) {
    if up <= 0.0 {
        return;
    }
    for &(mi, at) in list {
        let mut inst = *of;
        inst.team[3] = 1e4;
        inst.tint = [0.8, 0.78, 0.75, HEAP];
        inst.pb[3] = 0.9;
        inst.pc[3] = 0.0;
        inst.m = (Mat4::from_translation(Vec3::NEG_Y * (1.0 - up) * at.y_axis.y * 1.1) * at).to_cols_array_2d();
        inst.m[0][3] = if up < 1.0 { 1.0 } else { 0.0 };
        out.push(Draw { part: m.list[mi].first, inst });
    }
}

/// What lies round the ruin of a building of a town's.
pub struct Strewn(Vec<(usize, Mat4)>);

impl Strewn {
    pub fn of(m: &Models, s: &crate::assets3d::Civ, top: f32, ground: impl Fn(f32, f32) -> f32) -> Self {
        let base = Mat4::from_translation(Vec3::new(s.x, s.y, s.z)) * Mat4::from_rotation_y(-s.rot);
        let seed = (s.x * 8.0) as i32 as u32 ^ ((s.z * 8.0) as i32 as u32).rotate_left(13);
        Strewn(strewn(m, base, Vec3::ZERO, (s.w * 0.46, s.d * 0.46), top, true, seed, &ground))
    }
    pub fn draw(&self, m: &Models, of: &Inst, up: f32, out: &mut Vec<Draw>) {
        heaps(m, &self.0, of, up, out);
    }
}

/// One more on the field; the oldest heap makes way where there are too many.
pub fn lay(list: &mut Vec<Fall>, f: Fall, time: f32) {
    let lies = |f: &Fall| f.gone.is_none() && !f.heaps.is_empty();
    if list.iter().filter(|f| lies(f)).count() >= MOST {
        if let Some(old) = list.iter_mut().find(|f| lies(f)) {
            old.gone = Some(time);
        }
    }
    list.push(f);
}
