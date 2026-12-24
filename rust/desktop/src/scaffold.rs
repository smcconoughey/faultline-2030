//! A building on its way up, whatever it is: the part done stands closed
//! under a boarded deck (`going_up` in shader.wgsl), scaffolding as tall as
//! it will be stands round it, a netted platform climbs with the work, and
//! after dark a floodlight hangs over the deck.
use glam::{Mat4, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

use crate::assets3d::Models;
use crate::fx::{Fx, Sprite};
use crate::trenches::Mesh;
use crate::view3d::{Draw, Inst};

const FRAME: &str = "site:frame";
const WALK: &str = "site:walk";
/// A bay of scaffolding as modelled: along the wall, up, out from it.
const BAY: Vec3 = Vec3::new(2.3, 1.5, 0.7);
/// Air between the wall and the scaffold.
const GAP: f32 = 0.35;
/// `Inst::tint[3]` of a building going up, and of its scaffold.
const RISING: f32 = 3.25;
const PROP: f32 = 2.0;

pub fn add_models(out: &mut Models) {
    // One bay, one lift: two standards and a ledger. Braces only make it busy.
    let mut m = Mesh::default();
    const TUBE: u32 = 0xa9aca8;
    let mut bar = |a: Vec3, b: Vec3, r: f32| {
        let d = (b - a).normalize_or(Vec3::Y);
        let x = d.cross(if d.y.abs() > 0.8 { Vec3::X } else { Vec3::Y }).normalize_or(Vec3::Z) * r;
        let y = d.cross(x);
        let ring = [x + y, y - x, -x - y, x - y];
        for k in 0..4 {
            let (p, q) = (ring[k], ring[(k + 1) % 4]);
            m.quad(a + p, a + q, b + q, b + p, TUBE, 150, 90);
        }
    };
    let at = |x: f32, y: f32, z: f32| Vec3::new(x * BAY.x, y * BAY.y, z * BAY.z);
    bar(at(0.0, 0.0, 1.0), at(0.0, 1.0, 1.0), 0.055);
    bar(at(0.0, 0.0, 0.1), at(0.0, 1.0, 0.1), 0.045);
    bar(at(0.0, 1.0, 1.0), at(1.0, 1.0, 1.0), 0.045);
    m.into_model(out, FRAME);

    // The platform the crew stands on: boards, and netting hung outside it.
    let mut m = Mesh::default();
    m.cube(Vec3::new(BAY.x * 0.5, -0.05, BAY.z * 0.52), Vec3::new(BAY.x, 0.1, BAY.z * 0.96), 0.0, 0.0, 0xb08d5c, 220, 0);
    let from = m.v.len();
    let n = 4;
    for k in 0..n {
        let p = |k: usize, y: f32| {
            let t = k as f32 / n as f32;
            Vec3::new(t * BAY.x, y, BAY.z + 0.07 + 0.09 * (t * TAU).sin().powi(2) * (1.0 - (y - 0.4).abs()))
        };
        let (a, b, c, d) = (p(k, -0.55), p(k + 1, -0.55), p(k + 1, 1.05), p(k, 1.05));
        m.quad(a, b, c, d, 0xd6d8d0, 235, 0);
        m.quad(d, c, b, a, 0xb9bcb4, 235, 0);
    }
    // Dyed in the owner's colour, so a bare shell still says whose it is.
    for v in &mut m.v[from..] {
        v.uv[0] = u16::MAX;
        v.mat[0] = 150;
    }
    m.into_model(out, WALK);
}

/// One mass of a building with scaffolding of its own, in its own axes.
struct Block {
    x: (f32, f32),
    z: (f32, f32),
    top: f32,
}

/// How a building goes up.
pub struct Plan {
    blocks: Vec<Block>,
    /// Height of its walls and roofs, and of the last mast on them.
    mass: f32,
    top: f32,
}

fn ease(a: f32, b: f32, v: f32) -> f32 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Plan {
    /// Read off the model: where on a one-metre grid it stands tall.
    pub fn of(m: &Models, model: usize) -> Plan {
        let model = &m.list[model];
        let n = (model.radius.ceil() as usize + 2) * 2;
        let half = n as f32 * 0.5;
        // Per cell: its top, and what of it is really taken.
        let mut top = vec![0.0f32; n * n];
        let mut pts: Vec<Vec3> = Vec::new();
        for p in &model.parts {
            let at = |i: u32| Vec3::from(m.vertices[(p.base + i as i32) as usize].pos) + p.pivot;
            for t in m.indices[p.first as usize..][..p.count as usize].chunks_exact(3) {
                let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
                let steps = (((b - a).length().max((c - a).length()).max((c - b).length()) / 0.7).ceil() as usize).clamp(1, 60);
                for i in 0..=steps {
                    for j in 0..=steps - i {
                        pts.push(a + (b - a) * (i as f32 / steps as f32) + (c - a) * (j as f32 / steps as f32));
                    }
                }
            }
        }
        let cell = |p: &Vec3| {
            let k = |v: f32| ((v + half) as usize).min(n - 1);
            k(p.z) * n + k(p.x)
        };
        for p in &pts {
            let c = cell(p);
            top[c] = top[c].max(p.y);
        }
        let share = |mut v: Vec<f32>, k: f32| {
            v.sort_by(f32::total_cmp);
            v.get(((v.len() as f32 * k) as usize).min(v.len().max(1) - 1)).copied().unwrap_or(0.0)
        };
        let tall = share(top.iter().copied().filter(|&h| h > 0.5).collect(), 0.9);
        let low = (tall * 0.4).max(1.0);
        let mut seen: Vec<bool> = top.iter().map(|&h| h <= low).collect();
        let mut blocks: Vec<Block> = Vec::new();
        for first in 0..n * n {
            if seen[first] {
                continue;
            }
            seen[first] = true;
            let (mut open, mut own) = (vec![first], vec![false; n * n]);
            let mut tops = Vec::new();
            while let Some(c) = open.pop() {
                own[c] = true;
                tops.push(top[c]);
                let (cx, cz) = (c % n, c / n);
                for z in cz.saturating_sub(1)..(cz + 2).min(n) {
                    for x in cx.saturating_sub(1)..(cx + 2).min(n) {
                        if !std::mem::replace(&mut seen[z * n + x], true) {
                            open.push(z * n + x);
                        }
                    }
                }
            }
            // A lone mast needs none, nor does what a man can reach.
            if tops.len() < 5 {
                continue;
            }
            let mut b = Block { x: (f32::MAX, f32::MIN), z: (f32::MAX, f32::MIN), top: share(tops, 0.75) };
            if b.top < 1.9 {
                continue;
            }
            for p in pts.iter().filter(|p| p.y > low && own[cell(p)]) {
                b.x = (b.x.0.min(p.x), b.x.1.max(p.x));
                b.z = (b.z.0.min(p.z), b.z.1.max(p.z));
            }
            blocks.push(b);
        }
        // Small things beside the main mass go up without.
        let floor = |b: &Block| (b.x.1 - b.x.0) * (b.z.1 - b.z.0);
        let most = blocks.iter().map(floor).fold(0.0, f32::max);
        blocks.retain(|b| floor(b) > most * 0.2);
        // Scaffolds that would stand in each other are one.
        let reach = 2.0 * (GAP + BAY.z);
        while let Some((i, j)) = (0..blocks.len()).flat_map(|i| (0..i).map(move |j| (i, j))).find(|&(i, j)| {
            let (a, b) = (&blocks[i], &blocks[j]);
            a.x.0 < b.x.1 + reach && b.x.0 < a.x.1 + reach && a.z.0 < b.z.1 + reach && b.z.0 < a.z.1 + reach
        }) {
            let a = blocks.swap_remove(i);
            let b = &mut blocks[j];
            *b = Block { x: (a.x.0.min(b.x.0), a.x.1.max(b.x.1)), z: (a.z.0.min(b.z.0), a.z.1.max(b.z.1)), top: a.top.max(b.top) };
        }
        let mass = blocks.iter().map(|b| b.top).fold(0.0, f32::max);
        Plan { mass: if mass > 0.0 { mass } else { model.top }, top: model.top, blocks }
    }

    /// Height finished with a share `k` of the work done: a storey at a time
    /// up to the roof, then the masts.
    pub fn reached(&self, k: f32) -> f32 {
        let floors = (self.mass / 1.4).round().max(1.0);
        let s = (k / 0.88).min(1.0) * floors;
        let walls = (s.floor() + ease(0.08, 0.86, s.fract())) / floors * (self.mass - 0.2);
        // Past the top at the end, so the last of the bare concrete is painted.
        0.2 + walls + ((k - 0.88) / 0.12).max(0.0) * (self.top - self.mass + 2.0)
    }

    /// Draw the scaffold of a site at `base` with a share `k` of the work done.
    pub fn draw(&self, m: &Models, base: &Mat4, inst: Inst, k: f32, out: &mut Vec<Draw>) {
        let (Some(frame), Some(walk)) = (m.get(FRAME), m.get(WALK)) else { return };
        let (frame, walk) = (m.list[frame].first, m.list[walk].first);
        let up = self.reached(k);
        let mut put = |part: u32, w: Mat4| {
            let mut i = inst;
            i.team[3] = 1e4;
            i.tint = [1.0, 1.0, 1.0, PROP];
            // The owner's colour on the rim of the poles, as on units.
            i.dust[3] = -3.0;
            i.m = (*base * w).to_cols_array_2d();
            out.push(Draw { part, inst: i });
        };
        for b in &self.blocks {
            // It stands before the walls do, and comes down as the work ends,
            // sooner round what is lower than the rest.
            let tall = b.top + 0.7;
            let grown = ease(0.0, 0.05, k).min(1.0 - ease(0.9, 0.99, k)).min(if b.top < self.mass - 0.5 { 1.0 - ease(b.top + 0.6, b.top + 2.0, up) } else { 1.0 });
            if grown < 0.02 {
                continue;
            }
            let lifts = (tall / BAY.y).round().max(1.0);
            let lift = tall / lifts * grown;
            let deck = (up - 0.35).min(b.top - 0.1).min(tall * grown - 0.2).max(0.1);
            let (x0, x1, z0, z1) = (b.x.0 - GAP, b.x.1 + GAP, b.z.0 - GAP, b.z.1 + GAP);
            // Round the corners like the sails of a mill: each side runs on
            // over the end of the next.
            for (p, yaw, len) in [(Vec3::new(x0, 0.0, z1), 0.0, x1 - x0), (Vec3::new(x1, 0.0, z1), FRAC_PI_2, z1 - z0), (Vec3::new(x1, 0.0, z0), 2.0 * FRAC_PI_2, x1 - x0), (Vec3::new(x0, 0.0, z0), 3.0 * FRAC_PI_2, z1 - z0)] {
                let len = len + BAY.z;
                let bays = (len / BAY.x).round().max(1.0);
                let wide = len / bays / BAY.x;
                for n in 0..bays as usize {
                    let at = Mat4::from_translation(p) * Mat4::from_rotation_y(yaw) * Mat4::from_translation(Vec3::X * n as f32 * wide * BAY.x);
                    for l in 0..lifts as usize {
                        put(frame, at * Mat4::from_translation(Vec3::Y * l as f32 * lift) * Mat4::from_scale(Vec3::new(wide, lift / BAY.y, 1.0)));
                    }
                    put(walk, at * Mat4::from_translation(Vec3::Y * deck) * Mat4::from_scale(Vec3::new(wide, grown.max(0.2), 1.0)));
                }
            }
        }
    }

    fn tallest(&self) -> Option<&Block> {
        self.blocks.iter().max_by(|a, b| (a.top * (a.x.1 - a.x.0) * (a.z.1 - a.z.0)).total_cmp(&(b.top * (b.x.1 - b.x.0) * (b.z.1 - b.z.0))))
    }

    /// The lamps over the deck after dark, and the light they shed.
    pub fn flood(&self, base: &Mat4, k: f32, id: u32, fx: &mut Fx) -> Option<crate::near::Glow> {
        let b = self.tallest()?;
        let on = ease(0.02, 0.08, k) * (1.0 - ease(0.9, 0.98, k));
        let up = self.reached(k).min(b.top);
        let post = b.top + 1.2;
        for (x, z) in [(b.x.0, b.z.1), (b.x.1, b.z.0)] {
            let p = base.transform_point3(Vec3::new(x, post, z));
            fx.dot(p, [0.9 * on, 0.8 * on, 0.6 * on], 0.4);
            fx.dot(p, [0.11 * on, 0.1 * on, 0.075 * on], 2.6);
        }
        let mid = base.transform_point3(Vec3::new((b.x.0 + b.x.1) * 0.5, up + 3.2, (b.z.0 + b.z.1) * 0.5));
        let r = 8.0 + (b.x.1 - b.x.0).max(b.z.1 - b.z.0) * 0.6;
        let high = 3.0 + b.top * 0.5;
        (on > 0.0).then_some(crate::near::Glow { key: u64::from(id) << 2 | 1 << 42, p: Vec3::new(mid.x, high, mid.z), way: Vec3::ZERO, hue: crate::near::LAMP, k: 1.6 * on, r })
    }

    /// Where along the edge of the work the builder at `by` stands to it.
    fn edge(&self, base: &Mat4, by: Vec3, k: f32) -> Option<Vec3> {
        let p = base.inverse().transform_point3(by);
        let up = self.reached(k);
        self.blocks
            .iter()
            .filter(|b| b.top + 0.5 > up)
            .map(|b| Vec3::new(p.x.clamp(b.x.0, b.x.1), up, p.z.clamp(b.z.0, b.z.1)))
            .min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
    }

    /// A welder on the edge nearest the builder: an arc that swells and dies
    /// down, and a few sparks falling from it.
    pub fn weld(&self, base: &Mat4, by: Vec3, k: f32, time: f32, id: u32, now: &mut Vec<Sprite>) {
        let Some(at) = self.edge(base, by, k) else { return };
        let t = time + id as f32 * 1.37;
        // Somewhere else on the wall for every bead.
        let turn = (t / 2.6).floor();
        let own = |n: f32| ((turn * 12.99 + n * 78.23 + id as f32).sin() * 43758.547).fract().abs();
        let beat = (t / 2.6).fract();
        let arc = ease(0.0, 0.08, beat) * (1.0 - ease(0.5, 0.62, beat));
        let p = base.transform_point3(at + Vec3::new(own(1.0) - 0.5, 0.0, own(2.0) - 0.5) * 1.6) + Vec3::Y * 0.1;
        if arc > 0.0 {
            let a = arc * (0.8 + 0.2 * (t * 19.0).sin() * (t * 7.3).sin());
            now.push(Sprite { pos: [p.x, p.y, p.z, 1.5], col: [0.28 * a, 0.42 * a, 0.75 * a, 0.0], axis: [0.0, 0.0, 0.0, 1.0], side: [0.0; 4] });
            now.push(Sprite { pos: [p.x, p.y, p.z, 0.42], col: [1.7 * a, 2.0 * a, 2.6 * a, 0.0], axis: [0.0, 0.0, 0.0, 1.0], side: [0.0; 4] });
        }
        for n in 0..9 {
            let life = 0.62;
            let s = t / life + n as f32 / 9.0;
            let (fly, age) = (s.floor(), s.fract() * life);
            // Only off a burning arc.
            let lit = (t - age) / 2.6;
            if lit.floor() != turn || !(0.04..0.56).contains(&lit.fract()) {
                continue;
            }
            let h = |q: f32| ((fly * 7.13 + n as f32 * 3.71 + q * 17.7).sin() * 43758.547).fract().abs();
            let (a, v) = (h(1.0) * TAU, 1.0 + 1.6 * h(2.0));
            let v = Vec3::new(a.cos() * v, 1.4 + 1.6 * h(3.0) - 9.0 * age, a.sin() * v);
            let q = p + Vec3::new(v.x * age, (1.4 + 1.6 * h(3.0)) * age - 4.5 * age * age, v.z * age);
            let a = 1.0 - age / life;
            let d = v * 0.05;
            now.push(Sprite { pos: [q.x, q.y, q.z, 0.07], col: [2.4 * a, 1.3 * a * a, 0.45 * a * a, 0.0], axis: [d.x, d.y, d.z, 2.0], side: [0.0, age / life, 1.0, 0.0] });
        }
    }
}

/// Make `inst` a building with `up` metres above `floor` done.
pub fn rising(inst: &mut Inst, floor: f32, up: f32) {
    inst.team[3] = floor + up;
    inst.tint[3] = RISING;
}

/// A building on its way out: sold and taken down, or brought down.
pub struct Going {
    pub model: usize,
    pub base: Mat4,
    pub inst: Inst,
    pub sold: bool,
    pub born: f32,
}

impl Going {
    /// Its place and look `time` seconds into the match, or nothing left.
    pub fn at(&self, m: &Models, time: f32) -> Option<(Mat4, Inst)> {
        let age = (time - self.born).max(0.0);
        let top = m.list[self.model].top + 0.3;
        let floor = self.base.w_axis.y;
        let mut inst = self.inst;
        inst.m[0][3] = 1.0;
        if self.sold {
            // Down the way it came up, only faster.
            let t = age / 1.5;
            rising(&mut inst, floor, (top + 0.8) * (1.0 - t * t * (1.6 - 0.6 * t)) - 0.1);
            return (t < 1.0).then_some((self.base, inst));
        }
        // It hangs a moment, then goes down into its own dust, a little
        // to one side.
        let t = (age - 0.1).max(0.0);
        let sunk = 1.2 * t + 4.5 * t * t;
        let side = self.inst.m[3][0].sin().signum();
        let lean = Mat4::from_rotation_z(side * 0.05 * t) * Mat4::from_rotation_x(0.035 * t);
        let dark = 1.0 - 0.45 * (age * 2.0).min(1.0);
        inst.tint = [dark, dark * 0.97, dark * 0.93, inst.tint[3]];
        if inst.tint[3] > 3.1 {
            inst.team[3] -= sunk;
        }
        (sunk < top).then(|| (Mat4::from_translation(Vec3::NEG_Y * sunk) * self.base * lean, inst))
    }
}
