//! The animals as models: each kind from the measurements of a real one
//! (`breeds.rs`), a skin drawn tight over trunk, neck, head, limbs and the
//! muscles between them, joints and all in one mesh. `beasts.wgsl` bends it,
//! so an animal is a single instance; how it moves is in `paces.rs`.
use crate::assets3d::{Model, ModelVertex, Models, Part};
use crate::view3d::Inst;
use glam::{Mat4, Vec2, Vec3};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

/// `Inst::tint[3]` of an animal (`living` in beasts.wgsl).
const MODE: f32 = 4.0;
/// Joints lie on this grid, metres.
const JOINT: f32 = 0.0125;

pub const HAIR: u8 = 0;
pub const WOOL: u8 = 1;
pub const HORN: u8 = 2;
pub const EYE: u8 = 3;
pub const FEATHER: u8 = 4;

/* ---------- what a kind is made of ---------- */

/// A place along a stretch of body: middle, half depth, half width, and how
/// much narrower it is on its upper (front) side.
#[derive(Clone, Copy)]
pub struct At {
    pub c: Vec3,
    pub deep: f32,
    pub wide: f32,
    pub egg: f32,
}

/// A muscle or bone under the skin, on both sides alike; `dig` is a hollow.
#[derive(Clone, Copy)]
pub struct Lump {
    pub c: Vec3,
    pub r: Vec3,
    pub tilt: f32,
    pub k: f32,
    pub dig: bool,
}

/// Something of its own shape on it: horns, ears, a tail.
#[derive(Clone)]
pub struct Rope {
    /// Places, half width and half thickness there.
    pub at: Vec<(Vec3, f32, f32)>,
    /// Which way its flat side faces.
    pub face: Vec3,
    pub part: Bit,
    pub kind: u8,
    /// On both sides, and which animals have it (0: all).
    pub pair: bool,
    pub only: u8,
    pub segs: usize,
}

/// A strip laid on the skin: a mane, a collar, a saddle blanket.
#[derive(Clone)]
pub struct Drape {
    /// 0 trunk, 1 neck, 2 head.
    pub on: usize,
    pub along: [f32; 2],
    /// From where to where round it, radians, 0 its left side and a quarter turn up its top.
    pub round: [f32; 2],
    pub off: [f32; 2],
    pub cells: [usize; 2],
    pub part: Bit,
    pub kind: u8,
    pub only: u8,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bit {
    Trunk,
    Neck,
    Head,
    Fore,
    Hind,
    Tail,
    Ear,
    Horn,
    Eye,
    Udder,
    Mane,
    Cloth,
    Strap,
    Beard,
    Wing,
    Folded,
    Bill,
    Comb,
}

/// Where a corner lies, for its colour.
pub struct Spot {
    pub p: Vec3,
    pub n: Vec3,
    pub part: Bit,
    /// How far along its part, 0..1.
    pub u: f32,
}

/// A wing: joints at shoulder and wrist (out, up, along), and its outline as
/// distance out, front and back edge.
#[derive(Clone)]
pub struct Wing {
    pub joint: [Vec3; 2],
    pub edge: Vec<[f32; 3]>,
    pub thick: f32,
    /// Fingers at the tip.
    pub slots: usize,
}

#[derive(Clone)]
pub struct Plan {
    pub trunk: Vec<At>,
    pub neck: Vec<At>,
    pub head: Vec<At>,
    /// Fore and hind leg, left ones; birds have hind ones only.
    pub limbs: Vec<Vec<At>>,
    pub lumps: Vec<Lump>,
    pub ropes: Vec<Rope>,
    pub drapes: Vec<Drape>,
    pub wing: Option<Wing>,
    /// Joints of the legs from the top, and the ground under the foot: height, along.
    pub legs: Vec<[Vec2; 5]>,
    /// Base and middle of the neck, poll, hinge of the jaw.
    pub nape: [Vec2; 4],
    pub tail: [Vec2; 3],
    /// Height of the backbone.
    pub spine: f32,
    /// How smoothly the parts run into each other, metres.
    pub melt: f32,
    /// Lumps of wool on trunk and neck, metres.
    pub fleece: f32,
    /// Rings and sides at full detail, trunk, neck, head, limb.
    pub fine: [[usize; 2]; 4],
    pub kind: u8,
    pub paint: fn(&Spot) -> [f32; 4],
    /// Metres to a unit of all the numbers above.
    pub scale: f32,
}

/* ---------- the field under the skin ---------- */

struct Tube {
    at: Vec<At>,
    /// Which way it runs: up, along.
    way: Vec<Vec2>,
    run: Vec<f32>,
    cap: f32,
    mid: Vec3,
    far: f32,
}

fn yz(p: Vec3) -> Vec2 {
    Vec2::new(p.y, p.z)
}

impl Tube {
    fn new(s: &[At], cap: f32) -> Tube {
        const CUT: usize = 4;
        let mut at = Vec::new();
        let n = s.len();
        for i in 0..n - 1 {
            let (a, b, c, d) = (s[i.saturating_sub(1)], s[i], s[i + 1], s[(i + 2).min(n - 1)]);
            for k in 0..CUT + usize::from(i == n - 2) {
                let t = k as f32 / CUT as f32;
                let f = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
                at.push(At { c: Vec3::new(f(a.c.x, b.c.x, c.c.x, d.c.x), f(a.c.y, b.c.y, c.c.y, d.c.y), f(a.c.z, b.c.z, c.c.z, d.c.z)), deep: f(a.deep, b.deep, c.deep, d.deep).max(0.002), wide: f(a.wide, b.wide, c.wide, d.wide).max(0.002), egg: f(a.egg, b.egg, c.egg, d.egg) });
            }
        }
        let way: Vec<Vec2> = (0..at.len()).map(|i| yz(at[(i + 1).min(at.len() - 1)].c - at[i.saturating_sub(1)].c).normalize_or(Vec2::Y)).collect();
        let mut run = vec![0.0];
        for w in at.windows(2) {
            run.push(run[run.len() - 1] + (w[1].c - w[0].c).length());
        }
        let mid = at.iter().map(|a| a.c).sum::<Vec3>() / at.len() as f32;
        let far = at.iter().map(|a| (a.c - mid).length() + a.deep.max(a.wide)).fold(0.0, f32::max) + cap;
        Tube { at, way, run, cap, mid, far }
    }
    fn len(&self) -> f32 {
        self.run[self.run.len() - 1]
    }
    /// Station and direction a share `s` of its length along.
    fn point(&self, s: f32) -> (At, Vec2) {
        let l = s.clamp(0.0, 1.0) * self.len();
        let i = self.run.partition_point(|r| *r <= l).clamp(1, self.at.len() - 1) - 1;
        let t = ((l - self.run[i]) / (self.run[i + 1] - self.run[i]).max(1e-6)).clamp(0.0, 1.0);
        (self.mix(i, t), self.way[i].lerp(self.way[i + 1], t).normalize_or(Vec2::Y))
    }
    fn mix(&self, i: usize, t: f32) -> At {
        let (a, b) = (self.at[i], self.at[i + 1]);
        At { c: a.c.lerp(b.c, t), deep: a.deep + (b.deep - a.deep) * t, wide: a.wide + (b.wide - a.wide) * t, egg: a.egg + (b.egg - a.egg) * t }
    }
    /// About how far outside it a point is, below 0 inside.
    fn off(&self, p: Vec3) -> f32 {
        let q = yz(p);
        let mut best = (f32::MAX, 0, 0.0);
        for i in 0..self.at.len() - 1 {
            let (a, ab) = (yz(self.at[i].c), yz(self.at[i + 1].c - self.at[i].c));
            let t = ((q - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
            let d = (q - a - ab * t).length_squared();
            if d < best.0 {
                best = (d, i, t);
            }
        }
        let (_, i, t) = best;
        let (s, w) = (self.mix(i, t), self.way[i].lerp(self.way[i + 1], t).normalize_or(Vec2::Y));
        let (x, q) = (p.x - s.c.x, q - yz(s.c));
        let d = q.x * w.y - q.y * w.x;
        let e = q.dot(w);
        let over = if i == 0 && t <= 0.0 { (-e).max(0.0) } else if i == self.at.len() - 2 && t >= 1.0 { e.max(0.0) } else { 0.0 };
        let wide = s.wide * (1.0 - s.egg * (d / s.deep).clamp(-1.0, 1.0));
        let k = ((x / wide).powi(2) + (d / s.deep).powi(2) + (over / self.cap).powi(2)).sqrt();
        if k < 1e-3 {
            return -s.deep.min(s.wide);
        }
        (x * x + d * d + over * over).sqrt() * (1.0 - 1.0 / k)
    }
}

fn join(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

/// Smooth lumps, -1..1, about one to a unit.
fn lumpy(p: Vec3) -> f32 {
    let (i, f) = (p.floor(), p - p.floor());
    let f = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let at = |x: f32, y: f32, z: f32| {
        let q = i + Vec3::new(x, y, z);
        ((q.x * 12.9898 + q.y * 78.233 + q.z * 37.719).sin() * 43758.547).rem_euclid(1.0) * 2.0 - 1.0
    };
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let face = |z: f32| l(l(at(0.0, 0.0, z), at(1.0, 0.0, z), f.x), l(at(0.0, 1.0, z), at(1.0, 1.0, z), f.x), f.y);
    l(face(0.0), face(1.0), f.z)
}

struct Body {
    core: Vec<Tube>,
    limbs: Vec<Tube>,
    lumps: Vec<Lump>,
    melt: f32,
    fleece: f32,
}

impl Body {
    fn new(p: &Plan) -> Body {
        let cap = |s: &[At]| s[s.len() - 1].deep.min(s[0].deep);
        // The neck runs on into the head.
        let mut neck = p.neck.clone();
        neck.extend([0.35f32, 1.0].iter().map(|k| {
            let (a, b) = (p.head[0], p.head[1]);
            At { c: a.c.lerp(b.c, *k), deep: a.deep.min(b.deep) * (1.0 - 0.35 * k), wide: a.wide.min(b.wide) * (1.0 - 0.35 * k), egg: 0.0 }
        }));
        Body {
            core: [&p.trunk, &neck, &p.head].iter().map(|s| Tube::new(s, cap(s) * 0.6)).collect(),
            limbs: p.limbs.iter().map(|s| Tube::new(s, 0.008)).collect(),
            lumps: p.lumps.clone(),
            melt: p.melt,
            fleece: p.fleece,
        }
    }
    /// The skin: 0 on it. `limb`: with that leg, or both, or neither.
    fn at(&self, p: Vec3, limb: Option<usize>, all: bool) -> f32 {
        let p = Vec3::new(p.x.abs(), p.y, p.z);
        let mut f = 9.0f32;
        let add = |f: f32, t: &Tube, k: f32| if (p - t.mid).length() - t.far > f + k { f } else { join(f, t.off(p), k) };
        for (i, t) in self.core.iter().enumerate() {
            f = add(f, t, self.melt * if i == 2 { 0.5 } else { 1.0 });
        }
        for l in &self.lumps {
            let (s, c) = l.tilt.sin_cos();
            let q = p - l.c;
            if q.length() - l.r.max_element() > f.max(0.0) + l.k {
                continue;
            }
            let q = Vec3::new(q.x, q.y * c + q.z * s, q.z * c - q.y * s);
            let k = (q / l.r).length().max(1e-3);
            let d = q.length() * (1.0 - 1.0 / k);
            f = if l.dig { -join(-f, d, l.k) } else { join(f, d, l.k) };
        }
        if self.fleece > 0.0 && f.abs() < 0.2 {
            // Staples of wool, none on head and legs.
            let bare = -self.core[2].off(p);
            let k = (1.0 - (bare + 0.06) / 0.05).clamp(0.0, 1.0);
            f -= self.fleece * (lumpy(p * 8.5) * 1.3 + lumpy(p * 17.0) * 0.7) * k;
        }
        for (i, t) in self.limbs.iter().enumerate() {
            if all || limb == Some(i) {
                f = add(f, t, self.melt);
            }
        }
        f
    }
    fn normal(&self, p: Vec3, limb: Option<usize>) -> Vec3 {
        const E: f32 = 0.006;
        [Vec3::new(1.0, -1.0, -1.0), Vec3::new(-1.0, -1.0, 1.0), Vec3::new(-1.0, 1.0, -1.0), Vec3::ONE].iter().map(|k| *k * self.at(p + *k * E, limb, false)).sum::<Vec3>().normalize_or(Vec3::Y)
    }
}

/* ---------- the mesh ---------- */

#[derive(Clone, Copy)]
struct Corner {
    p: Vec3,
    n: Vec3,
    col: [f32; 4],
    kind: u8,
    chain: u8,
    t: f32,
    only: u8,
}

struct Skin<'a> {
    plan: &'a Plan,
    body: Body,
    v: Vec<Corner>,
    i: Vec<u32>,
    /// Share of the full detail.
    k: f32,
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Skin<'_> {
    fn n(&self, full: usize, least: usize) -> usize {
        ((full as f32 * self.k).round() as usize).max(least)
    }

    /// Which chain of joints a place on the body follows, and how far down it.
    /// `leg`: it is on that leg and may bend at its lower joints.
    fn bind(&self, p: Vec3, leg: Option<usize>, part: Bit) -> (u8, f32) {
        let pl = self.plan;
        let q = yz(p);
        let j = &pl.nape;
        let size = self.body.core[1].at.iter().map(|a| a.deep).fold(0.0, f32::max) * if pl.legs.len() == 1 { 0.5 } else { 1.0 };
        // The neck: over its base, its middle and the poll.
        let past = |a: Vec2, at: Vec2, b: Vec2, r: f32| ease(-r, r, (q - at).dot(((at - a).normalize_or_zero() + (b - at).normalize_or_zero()).normalize_or(Vec2::Y)));
        let fwd = j[0] - (j[1] - j[0]);
        let mut neck = past(fwd, j[0], j[1], size * 0.95);
        if neck > 0.99 {
            neck = 1.0 + past(j[0], j[1], j[2], size * 0.8);
            if neck > 1.99 || part == Bit::Head {
                let nose = yz(self.body.core[2].at[self.body.core[2].at.len() - 1].c);
                neck = if part == Bit::Head { 3.0f32.min(2.0 + past(j[1], j[2], nose, size * 0.4)) } else { 2.0 + past(j[1], j[2], nose, size * 0.4) };
            }
        }
        if part == Bit::Head {
            neck = neck.max(2.0);
            // The lower jaw drops from its hinge.
            let (a, b) = (yz(self.body.core[2].at[0].c), yz(self.body.core[2].at[self.body.core[2].at.len() - 1].c));
            let w = (b - a).normalize_or(Vec2::Y);
            let d = (q - a).x * w.y - (q - a).y * w.x;
            let deep = self.body.core[2].point(0.6).0.deep;
            let fore = ease(-0.02, 0.05, (q - j[3]).dot(w));
            neck = neck.max(2.0) + if neck > 2.95 { ease(0.25 * deep, 0.6 * deep, -d) * fore } else { 0.0 };
            return (5, neck);
        }
        let mut best = (0u8, 0.0f32);
        for (i, l) in pl.legs.iter().enumerate() {
            if leg.is_some_and(|k| k != i) {
                continue;
            }
            let chain = if pl.legs.len() == 1 { 3 } else { 1 + 2 * i as u8 } + u8::from(p.x < 0.0);
            let at = self.body.limbs[i].point(0.0).0;
            let ab = l[1] - l[0];
            let s = ((q - l[0]).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
            let r = at.deep.max(self.body.limbs[i].point(0.2).0.deep);
            let mut t = 1.0 - ease(r * 0.75, r * 1.7, (q - l[0] - ab * s).length());
            t *= ease(0.0, at.wide * 1.2, p.x.abs());
            if leg.is_some() {
                let below = past(l[0], l[1], l[2], r * 0.5);
                t = t.max(ease(-r * 0.7, 0.0, (l[0] - q).dot(Vec2::X) - (l[0].x - l[1].x) * 0.8));
                let thin = self.body.limbs[i].point(0.75).0.deep;
                if below > 0.0 {
                    t = 1.0 + below + past(l[1], l[2], l[3], thin * 1.5) + past(l[2], l[3], l[4], thin * 1.0);
                }
            }
            if t > best.1 {
                best = (chain, t);
            }
        }
        if best.1 > 1.0 {
            return best;
        }
        // Where neck and shoulder pull both ways neither has it.
        if neck >= 1.0 || neck > best.1 {
            (5, if neck >= 1.0 { neck } else { neck - best.1 })
        } else {
            (best.0, best.1 - neck)
        }
    }

    fn shade(&self, p: Vec3, n: Vec3, limb: Option<usize>) -> f32 {
        let far = 0.09 * self.body.core[0].point(0.5).0.deep / 0.35;
        let k = |h: f32| (self.body.at(p + n * h, limb, true) / h).clamp(0.0, 1.0);
        0.5 + 0.5 * (0.5 * k(far) + 0.5 * k(far * 2.6))
    }

    fn corner(&self, p: Vec3, n: Vec3, part: Bit, u: f32, kind: u8, limb: Option<usize>, only: u8) -> Corner {
        let (chain, t) = self.bind(p, limb, part);
        let ao = self.shade(p, n, limb);
        let c = (self.plan.paint)(&Spot { p, n, part, u });
        Corner { p, n, col: [c[0] * ao, c[1] * ao, c[2] * ao, c[3]], kind, chain, t, only }
    }

    fn face(&mut self, a: u32, b: u32, c: u32) {
        let [p, q, r] = [a, b, c].map(|i| self.v[i as usize]);
        let n = (q.p - p.p).cross(r.p - p.p);
        if n.length_squared() < 1e-14 {
            return;
        }
        self.i.extend(if n.dot(p.n + q.n + r.n) < 0.0 { [a, c, b] } else { [a, b, c] });
    }

    fn grid(&mut self, first: u32, rows: usize, cols: usize, round: bool) {
        for r in 0..rows - 1 {
            for c in 0..if round { cols } else { cols - 1 } {
                let at = |r: usize, c: usize| first + (r * cols + c % cols) as u32;
                self.face(at(r, c), at(r + 1, c), at(r + 1, c + 1));
                self.face(at(r, c), at(r + 1, c + 1), at(r, c + 1));
            }
        }
    }

    /// Skin round a stretch of body: from its line outwards until it is through.
    fn sweep(&mut self, which: usize, limb: Option<usize>, part: Bit, rings: &[(f32, f32)], segs: usize, reach: f32) {
        let first = self.v.len() as u32;
        let mut out = Vec::new();
        {
            let t = limb.map_or(&self.body.core[which.min(2)], |l| &self.body.limbs[l]);
            for &(s, tilt) in rings {
                let (a, w) = t.point(s);
                let (sf, cf) = tilt.sin_cos();
                let (along, up) = (Vec3::new(0.0, w.x, w.y), Vec3::new(0.0, w.y, -w.x));
                for k in 0..segs {
                    let th = k as f32 / segs as f32 * TAU + 0.5 * TAU / segs as f32;
                    let d = Vec3::X * th.cos() * cf + up * th.sin() * cf + along * sf;
                    let own = 1.0 / ((d.x / a.wide).powi(2) + (th.sin() * cf / a.deep).powi(2) + (sf / t.cap).powi(2)).sqrt().max(1e-3);
                    let mut r = own;
                    for _ in 0..9 {
                        r = (r - self.body.at(a.c + d * r, limb, false) * 0.95).clamp(0.0, own * if tilt == 0.0 { reach } else { 1.3 });
                    }
                    // Where it comes out of another part its end is hidden.
                    let r = if part == Bit::Neck && (s == 0.0 || s == 1.0) || limb.is_some() && s == 0.0 { r * 0.7 } else { r };
                    let p = a.c + d * r;
                    out.push((p, self.body.normal(p, limb), s));
                }
            }
        }
        let kind = if matches!(part, Bit::Trunk | Bit::Neck) { self.plan.kind } else { HAIR };
        for (p, n, s) in out {
            let c = self.corner(p, n, part, s, kind, limb, 0);
            self.v.push(c);
        }
        self.grid(first, rings.len(), segs, true);
        for (row, tilt) in [(0, rings[0].1), (rings.len() - 1, rings[rings.len() - 1].1)] {
            if tilt.abs() < 0.9 {
                continue;
            }
            // Close the end.
            let ring: Vec<Corner> = (0..segs).map(|c| self.v[first as usize + row * segs + c]).collect();
            let mut m = ring[0];
            m.p = ring.iter().map(|c| c.p).sum::<Vec3>() / segs as f32;
            m.n = ring.iter().map(|c| c.n).sum::<Vec3>().normalize_or(m.n);
            m.t = ring.iter().map(|c| c.t).fold(0.0, f32::max);
            let k = self.v.len() as u32;
            self.v.push(m);
            for c in 0..segs {
                self.face(k, first + (row * segs + c) as u32, first + (row * segs + (c + 1) % segs) as u32);
            }
        }
    }

    fn mirror(&mut self, v0: usize, i0: usize) {
        let (n, off) = (self.v.len(), (self.v.len() - v0) as u32);
        for k in v0..n {
            let mut c = self.v[k];
            c.p.x = -c.p.x;
            c.n.x = -c.n.x;
            c.chain = match c.chain {
                1 | 3 | 6 | 9 => c.chain + 1,
                k => k,
            };
            self.v.push(c);
        }
        for k in (i0..self.i.len()).step_by(3) {
            let [a, b, c] = [self.i[k], self.i[k + 1], self.i[k + 2]];
            self.i.extend([a + off, c + off, b + off]);
        }
    }

    fn rope(&mut self, r: &Rope) {
        let (v0, i0) = (self.v.len(), self.i.len());
        let segs = self.n(r.segs, 3);
        let n = r.at.len();
        let whole = |k: usize| r.at[..=k].windows(2).map(|w| w[0].0.distance(w[1].0)).sum::<f32>();
        let all = whole(n - 1).max(1e-3);
        let root = r.at[0].0;
        for k in 0..n {
            let (c, wide, thick) = r.at[k];
            let way = (r.at[(k + 1).min(n - 1)].0 - r.at[k.saturating_sub(1)].0).normalize_or(Vec3::Y);
            let side = r.face.cross(way).normalize_or(Vec3::X);
            let up = way.cross(side);
            for s in 0..segs {
                let (sn, cs) = (s as f32 / segs as f32 * TAU).sin_cos();
                let p = c + side * cs * wide + up * sn * thick;
                let nn = (side * cs / wide.max(1e-3) + up * sn / thick.max(1e-3)).normalize_or(up);
                let u = whole(k) / all;
                let (chain, t) = match r.part {
                    Bit::Tail => (8, self.tail_at(yz(c), u)),
                    Bit::Ear => (6, 3.0 + ease(0.0, 0.3, u)),
                    Bit::Horn | Bit::Eye | Bit::Beard | Bit::Bill | Bit::Comb => (5, 3.0),
                    Bit::Mane => self.bind(c, None, Bit::Neck),
                    Bit::Folded => (0, 0.0),
                    _ => self.bind(root, None, r.part),
                };
                let c = (self.plan.paint)(&Spot { p, n: nn, part: r.part, u });
                self.v.push(Corner { p, n: nn, col: c, kind: r.kind, chain, t, only: r.only });
            }
        }
        self.grid(v0 as u32, n, segs, true);
        for row in [0, n - 1] {
            if r.at[row].1.max(r.at[row].2) < 0.004 {
                continue;
            }
            let mut m = self.v[v0 + row * segs];
            m.p = r.at[row].0;
            m.n = (r.at[row].0 - r.at[if row == 0 { 1 } else { row - 1 }].0).normalize_or(Vec3::Y);
            let k = self.v.len() as u32;
            self.v.push(m);
            for c in 0..segs {
                self.face(k, (v0 + row * segs + c) as u32, (v0 + row * segs + (c + 1) % segs) as u32);
            }
        }
        if r.pair {
            self.mirror(v0, i0);
        }
    }

    fn tail_at(&self, q: Vec2, _u: f32) -> f32 {
        let j = &self.plan.tail;
        let (a, b) = ((j[1] - j[0]).length(), (j[2] - j[1]).length());
        let d = (q - j[0]).length();
        ease(0.0, a * 0.5, d) + ease(a * 0.5, a * 1.4, d) + ease(a + b * 0.5, a + b * 1.4, d)
    }

    fn drape(&mut self, d: &Drape) {
        let first = self.v.len() as u32;
        // The stripes of a cloth stay the same from far off.
        let rows = if d.part == Bit::Cloth { d.cells[0] } else { self.n(d.cells[0], 2) };
        let cols = self.n(d.cells[1], 3);
        let whole = (d.round[1] - d.round[0]).abs() > TAU - 0.01;
        for r in 0..rows {
            let s = d.along[0] + (d.along[1] - d.along[0]) * r as f32 / (rows - 1) as f32;
            let (a, w) = self.body.core[d.on].point(s);
            let up = Vec3::new(0.0, w.y, -w.x);
            for c in 0..cols {
                let u = c as f32 / (cols - 1) as f32;
                // A mane thins out at both ends and hangs in locks.
                let lock = if d.part == Bit::Mane { (0.3 + 5.0 * (r.min(rows - 1 - r)) as f32 / rows as f32).min(1.0) * (0.78 + 0.22 * ((r * 5) % 7) as f32 / 6.0) } else { 1.0 };
                let th = d.round[0] + (d.round[1] - d.round[0]) * u * lock;
                let way = Vec3::X * th.cos() + up * th.sin();
                let mut l = 1.0 / ((way.x / a.wide).powi(2) + (th.sin() / a.deep).powi(2)).sqrt();
                for _ in 0..8 {
                    l = (l - self.body.at(a.c + way * l, None, false)).max(0.0);
                }
                let p = a.c + way * (l + d.off[0] + (d.off[1] - d.off[0]) * u);
                let n = self.body.normal(p, None);
                let q = self.corner(p, n, d.part, if d.part == Bit::Mane { u } else { s }, d.kind, None, d.only);
                self.v.push(q);
            }
        }
        self.grid(first, rows, cols, false);
        if whole || d.part != Bit::Mane {
            return;
        }
        // Seen from behind as well.
        let n = self.v.len() as u32 - first;
        for k in 0..n {
            let mut c = self.v[(first + k) as usize];
            c.n = -c.n;
            c.p += c.n * 0.004;
            self.v.push(c);
        }
        self.grid(first + n, rows, cols, false);
    }

    fn wing(&mut self, w: &Wing, open: u8) {
        let (v0, i0) = (self.v.len(), self.i.len());
        let (root, tip) = (w.edge[0][0], w.edge[w.edge.len() - 1][0]);
        let rows = self.n(w.edge.len() * 2 - 1, 5);
        let edge = |x: f32| {
            let i = w.edge.partition_point(|e| e[0] <= x).clamp(1, w.edge.len() - 1) - 1;
            let (a, b) = (w.edge[i], w.edge[i + 1]);
            let t = ((x - a[0]) / (b[0] - a[0]).max(1e-4)).clamp(0.0, 1.0);
            (a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t)
        };
        // Front edge thick, back edge a feather's breadth; the vane curves down.
        const ACROSS: [f32; 5] = [0.0, 0.12, 0.4, 0.75, 1.0];
        for side in [1.0f32, -1.0] {
            let first = self.v.len() as u32;
            for r in 0..rows {
                let u = r as f32 / (rows - 1) as f32;
                let x = root + (tip - root) * u;
                let (f, b) = edge(x);
                let y = w.joint[0].y + (w.joint[1].y - w.joint[0].y) * u.min(1.0);
                for a in ACROSS {
                    let z = f + (b - f) * a;
                    let thick = w.thick * (1.0 - u * 0.8) * (a * 14.0).min(1.0) * (1.0 - a).powf(0.8);
                    let camber = 0.09 * (f - b).abs() * (1.0 - (2.0 * a - 0.6).powi(2));
                    let p = Vec3::new(x, y + camber + side * thick * 0.5, z);
                    let n = Vec3::new(0.0, side, if a < 0.1 { 0.8 } else { -0.35 * (a - 0.3) * side }).normalize();
                    let (j0, j1) = (w.joint[0].x, w.joint[1].x);
                    let t = ease(j0 - 0.02, j0 + (j1 - j0) * 0.5, x) + ease(j0 + (j1 - j0) * 0.75, j1 + (tip - j1) * 0.35, x);
                    let c = (self.plan.paint)(&Spot { p, n, part: Bit::Wing, u });
                    self.v.push(Corner { p, n, col: c, kind: FEATHER, chain: 9, t, only: open });
                }
            }
            self.grid(first, rows, ACROSS.len(), false);
        }
        // Spread fingers.
        let (f, b) = edge(tip);
        for k in 0..w.slots {
            let a = (k as f32 + 0.5) / w.slots as f32;
            let z = f + (b - f) * a;
            let out = Vec3::new(1.0, 0.12 - 0.05 * a, 0.25 - 0.95 * a).normalize();
            let l = (tip - root) * (0.26 - 0.1 * (a - 0.35).abs());
            let half = (f - b).abs() / w.slots as f32 * 0.42;
            let y = w.joint[1].y;
            let side = Vec3::Y.cross(out).normalize();
            for s in [1.0f32, -1.0] {
                let first = self.v.len() as u32;
                for (d, h) in [(-0.1, half), (0.6, half), (1.0, half * 0.25)] {
                    for e in [-1.0f32, 1.0] {
                        let p = Vec3::new(tip, y, z) + out * l * d + side * h * e + Vec3::Y * (0.03 * d * d * l / 0.3 + s * 0.002);
                        let c = (self.plan.paint)(&Spot { p, n: Vec3::Y * s, part: Bit::Wing, u: 1.0 });
                        self.v.push(Corner { p, n: Vec3::Y * s, col: c, kind: FEATHER, chain: 9, t: 2.0, only: open });
                    }
                }
                self.grid(first, 3, 2, false);
            }
        }
        self.mirror(v0, i0);
    }

    fn build(&mut self) {
        let p = self.plan;
        let f = p.fine;
        let caps = |n: usize, from: bool, to: bool| {
            let mut r = Vec::new();
            if from {
                r.extend([(0.0, -1.25), (0.0, -0.75)]);
            }
            r.extend((0..n).map(|k| (k as f32 / (n - 1) as f32, 0.0)));
            if to {
                r.extend([(1.0, 0.75), (1.0, 1.25)]);
            }
            r
        };
        let r = caps(self.n(f[0][0], 5), true, true);
        self.sweep(0, None, Bit::Trunk, &r, self.n(f[0][1], 7), 2.4);
        let r = caps(self.n(f[1][0], 3), false, false);
        self.sweep(1, None, Bit::Neck, &r, self.n(f[1][1], 6), 1.5);
        let r = caps(self.n(f[2][0], 4), true, true);
        self.sweep(2, None, Bit::Head, &r, self.n(f[2][1], 6), 1.5);
        for l in 0..p.limbs.len() {
            let (v0, i0) = (self.v.len(), self.i.len());
            let r = caps(self.n(f[3][0], 6), false, true);
            let part = if l == 0 && p.limbs.len() > 1 { Bit::Fore } else { Bit::Hind };
            self.sweep(3, Some(l), part, &r, self.n(f[3][1], 4), 1.6);
            self.mirror(v0, i0);
        }
        for r in &p.ropes {
            if self.k < 0.4 && matches!(r.part, Bit::Eye | Bit::Strap) || self.k < 0.25 && r.part == Bit::Beard {
                continue;
            }
            self.rope(r);
        }
        for d in &p.drapes {
            if self.k > 0.4 || matches!(d.part, Bit::Mane | Bit::Cloth) {
                self.drape(d);
            }
        }
        if let Some(w) = &p.wing {
            self.wing(w, crate::breeds::FLYING);
        }
    }

    fn pack(&self) -> Vec<ModelVertex> {
        let p = self.plan;
        let bits = |v: Vec2| [(v.x / JOINT).round().clamp(0.0, 255.0) as u8, ((v.y / JOINT).round() + 100.0).clamp(0.0, 255.0) as u8];
        let chain = |c: u8| -> [Vec2; 4] {
            match c {
                0 => [Vec2::ZERO; 4],
                1..=4 => {
                    let l = &p.legs[if p.legs.len() == 1 { 0 } else { (c as usize - 1) / 2 }];
                    [l[0], l[1], l[2], l[3]]
                }
                6 | 7 => {
                    let ear = p.ropes.iter().find(|r| r.part == Bit::Ear).map_or(p.nape[2], |r| yz(r.at[0].0));
                    [p.nape[0], p.nape[1], p.nape[2], ear]
                }
                5 => p.nape,
                8 => [p.tail[0], p.tail[1], p.tail[2], p.tail[2]],
                _ => {
                    let w = p.wing.as_ref().map_or([Vec3::ZERO; 2], |w| w.joint);
                    [Vec2::new(w[0].y, w[0].x), Vec2::new(w[1].y, w[1].x), Vec2::new(w[0].y, w[0].z), Vec2::ZERO]
                }
            }
        };
        self.v
            .iter()
            .map(|c| {
                let j = chain(c.chain).map(bits);
                let n = c.n.normalize_or(Vec3::Y);
                let q = |x: f32| (x * 127.0).round().clamp(-127.0, 127.0) as i8;
                let b = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
                ModelVertex {
                    pos: c.p.to_array(),
                    // Below zero: these are joints (`Packed`).
                    nrm: [q(n.x), q(n.y), q(n.z), -1],
                    col: c.col.map(b),
                    mat: [j[2][0], j[2][1], j[3][0], j[3][1]],
                    uv: [u16::from_le_bytes(j[0]), u16::from_le_bytes(j[1])],
                    kind: [c.kind, c.chain, (c.t * 31.0).round().clamp(0.0, 127.0) as u8, c.only],
                }
            })
            .collect()
    }
}

/// Corners and triangles of a kind at a share `k` of the full detail.
pub fn mesh(plan: &Plan, k: f32) -> (Vec<ModelVertex>, Vec<u32>) {
    let mut s = Skin { plan, body: Body::new(plan), v: Vec::new(), i: Vec::new(), k };
    s.build();
    (s.pack(), s.i)
}

/// Models of all kinds, `life:<name>`, with their plain levels for `plain`.
pub fn add_models(out: &mut Models) {
    const LEVELS: [f32; 3] = [1.0, 0.56, 0.3];
    let all = crate::breeds::all();
    let done: Vec<[(Vec<ModelVertex>, Vec<u32>); 3]> = std::thread::scope(|s| {
        let jobs: Vec<_> = all.iter().map(|(_, p)| s.spawn(|| LEVELS.map(|k| mesh(p, k)))).collect();
        jobs.into_iter().map(|j| j.join().unwrap_or_default()).collect()
    });
    for ((id, plan), levels) in all.iter().zip(done) {
        let base = out.vertices.len() as i32;
        let part = out.flat.len() as u32;
        let (mut top, mut radius) = (0.0f32, 0.0f32);
        let mut runs = [(0, 0); 3];
        for (k, (v, i)) in levels.into_iter().enumerate() {
            let off = (out.vertices.len() as i32 - base) as u32;
            for v in &v {
                top = top.max(v.pos[1]);
                radius = radius.max(v.pos[0].hypot(v.pos[2]));
            }
            runs[k] = (out.indices.len() as u32, i.len() as u32);
            out.vertices.extend(v);
            out.indices.extend(i.iter().map(|i| i + off));
        }
        out.flat.push((runs[0].0, runs[0].1, base));
        out.by_id.insert(format!("life:{id}"), out.list.len());
        let meta = serde_json::json!({ "plain": [runs[1], runs[2]], "scale": plan.scale });
        out.list.push(Model { parts: vec![Part { name: "body".into(), pivot: Vec3::ZERO, parent: None, first: runs[0].0, count: runs[0].1, base }], first: part, meta, top, foot: [0.0; 3], slab: [0.0; 2], radius });
    }
}

/// Once every part has its entry: the plain levels of the animals, and room
/// round them to move in.
pub fn plain(out: &mut Models) {
    for m in &out.list {
        let Some(l) = m.meta.get("plain") else { continue };
        let k = m.first as usize;
        let n = |a: usize, b: usize| l[a][b].as_u64().unwrap_or(0) as u32;
        out.lods[k] = [(n(0, 0), n(0, 1)), (n(1, 0), n(1, 1))];
        let size = m.radius.max(m.top);
        out.errs[k] = [0.011 * size, 0.027 * size];
        out.balls[k].1 *= 1.25;
    }
}

/* ---------- how one stands ---------- */

/// One leg as built: joints from the top (height, along) and the foot, how far
/// out it is, and which way its lower joints fold.
pub struct Leg {
    pub j: [Vec2; 5],
    pub x: f32,
    hind: bool,
}

/// Joints of a kind, for whoever moves it.
pub struct Rig {
    pub legs: Vec<Leg>,
    pub nape: [Vec2; 4],
    pub nose: Vec2,
    pub spine: f32,
    pub scale: f32,
    /// Length of a hind leg, and how high the belly hangs, metres as built.
    pub tall: f32,
    pub belly: f32,
}

fn grid(v: Vec2) -> Vec2 {
    (v / JOINT).round() * JOINT
}

pub fn rigs() -> &'static HashMap<&'static str, Rig> {
    static R: OnceLock<HashMap<&'static str, Rig>> = OnceLock::new();
    R.get_or_init(|| {
        crate::breeds::all()
            .into_iter()
            .map(|(id, p)| {
                let two = p.legs.len() == 1;
                let legs: Vec<Leg> = p.legs.iter().enumerate().map(|(i, l)| Leg { j: [grid(l[0]), grid(l[1]), grid(l[2]), grid(l[3]), l[4]], x: p.limbs[i][p.limbs[i].len() - 1].c.x, hind: i == 1 || two }).collect();
                let nose = yz(p.head[p.head.len() - 1].c);
                (id, Rig { tall: legs[legs.len() - 1].j[0].x, legs, nape: p.nape.map(grid), nose, spine: p.spine, scale: p.scale, belly: p.trunk.iter().map(|a| a.c.y - a.deep).fold(9.0, f32::min) })
            })
            .collect()
    })
}

fn turn(v: Vec2, a: f32) -> Vec2 {
    let (s, c) = a.sin_cos();
    Vec2::new(c * v.x - s * v.y, s * v.x + c * v.y)
}

impl Leg {
    /// Turns of its four joints that put the foot at `to` (height, along) with
    /// its sole tipped by `toe`; `up`: how far it is through the air, 0..1.
    pub fn reach(&self, to: Vec2, toe: f32, up: f32) -> [f32; 4] {
        let j = &self.j;
        let want = to + turn(j[3] - j[4], toe) - j[0];
        let (b1, b2, b3) = (j[1] - j[0], j[2] - j[1], j[3] - j[2]);
        let (c2, c3) = if self.hind { (1.0, -1.05 - 0.15 * up) } else { (-1.0 + 0.2 * up, 0.2 + 1.45 * up) };
        let end = |f: f32| b1 + turn(b2 + turn(b3, c3 * f), c2 * f);
        let far = want.length();
        let (mut lo, mut hi) = (-0.32f32, 2.1f32);
        for _ in 0..11 {
            let f = (lo + hi) * 0.5;
            if end(f).length() > far {
                lo = f;
            } else {
                hi = f;
            }
        }
        let f = (lo + hi) * 0.5;
        let e = end(f);
        let a = want.y.atan2(want.x) - e.y.atan2(e.x);
        let a = (a + PI).rem_euclid(TAU) - PI;
        [a, c2 * f, c3 * f, toe - a - (c2 + c3) * f]
    }
}

/// The turns of every joint, radians.
#[derive(Clone, Copy, Default)]
pub struct Pose {
    /// Fore left, fore right, hind left, hind right: joints from the top.
    pub legs: [[f32; 4]; 4],
    /// How far each is put out sideways, metres to a metre of height.
    pub out: [f32; 4],
    /// Base, middle, poll and jaw; then the same to the side, and the head tipped.
    pub neck: [f32; 4],
    pub side: [f32; 4],
    pub ears: [f32; 2],
    /// Down and across, at its root and further on.
    pub tail: [f32; 4],
    pub arch: f32,
    pub bend: f32,
    pub breath: f32,
    /// Wings: beat at the shoulder and the wrist, swept back at both.
    pub wing: [f32; 4],
}

/// Two numbers from -1 to 1 in one float (`halves` in beasts.wgsl).
fn two(a: f32, b: f32) -> f32 {
    let q = |v: f32| ((v + 1.0) * 2048.0).round().clamp(0.0, 4095.0);
    q(a) + 4096.0 * q(b)
}
fn angles(a: f32, b: f32) -> f32 {
    let w = |a: f32| ((a / PI + 1.0).rem_euclid(2.0)) - 1.0;
    two(w(a), w(b))
}

/// The coat of one animal.
#[derive(Clone, Copy)]
pub struct Coat {
    /// Colours, 0xrrggbb, and the pattern they make (`coat` in beasts.wgsl).
    pub a: u32,
    pub b: u32,
    pub what: u32,
    /// Its own number.
    pub own: u32,
    /// What it has on: see the flags in breeds.rs.
    pub worn: u32,
}

impl Pose {
    pub fn inst(&self, rig: &Rig, base: Mat4, coat: &Coat, moving: f32) -> Inst {
        let mut i = Inst::new(base);
        let l = &self.legs;
        let leg = |k: usize| [angles(l[k][0], l[k][1]), angles(l[k][2], l[k][3])];
        let ([a, b], [c, d]) = (leg(0), leg(1));
        i.pa = [a, b, c, d];
        if self.wing != [0.0; 4] {
            i.pa = [angles(self.wing[0], self.wing[1]), angles(self.wing[2], self.wing[3]), 0.0, 0.0];
        }
        let ([a, b], [c, d]) = (leg(2), leg(3));
        i.pb = [a, b, c, d];
        i.pc = [two(self.out[0], self.out[1]), two(self.out[2], self.out[3]), angles(self.ears[0], self.ears[1]), angles(self.tail[0], self.tail[1])];
        i.team = [angles(self.tail[2], self.tail[3]), angles(self.arch, self.bend), two(rig.spine / 1.6 - 1.0, self.breath), 1e4];
        i.dust = [angles(self.neck[0], self.neck[1]), angles(self.neck[2], self.neck[3]), angles(self.side[0], self.side[1]), angles(self.side[2], self.side[3])];
        i.tint = [coat.a as f32, coat.b as f32, ((coat.worn & 255) * 4096 + (coat.what & 15) * 256 + (coat.own & 255)) as f32, MODE];
        i.m[0][3] = moving;
        i
    }
}
