//! Everything on wheels that is nobody's weapon: cars, buses, lorries, tractors
//! and three-wheelers of each kind of country, and what a base keeps for its
//! own chores. Built here as skins drawn over ribs, with real openings for the
//! wheels, which are parts of their own and turn. Decoration only.
use crate::assets3d::Models;
use crate::props::{Mesh, COAT};
use glam::{Mat4, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Colour, roughness, metal, glow and surface.
#[derive(Clone, Copy)]
pub struct Look(pub u32, pub u8, pub u8, pub u8, pub u8);

const PLAIN: u8 = 0;
const STEEL: u8 = 3;
const WOOD: u8 = 8;
const CLOTH: u8 = 11;
const SATIN: u8 = 15;
const LACQUER: u8 = 17;
const LOUVRE: u8 = 20;
const RUBBER: u8 = 21;

const PAINT: Look = Look(COAT | 0xffffff, 84, 30, 0, SATIN);
const PAINT_LOW: Look = Look(COAT | 0xd6d6d6, 100, 20, 0, SATIN);
/// Paint that has seen a few summers.
const OLD: Look = Look(COAT | 0xffffff, 150, 0, 0, PLAIN);
const OLD_LOW: Look = Look(COAT | 0xc8c4bc, 170, 0, 0, PLAIN);
const PALE: Look = Look(0xdedcd4, 110, 10, 0, SATIN);
const GLASS: Look = Look(0x141a1f, 26, 0, 0, LACQUER);
const DARK: Look = Look(0x232527, 190, 0, 0, RUBBER);
const PIT: Look = Look(0x101112, 240, 0, 0, PLAIN);
const TRIM: Look = Look(0x34373a, 170, 20, 0, PLAIN);
const CHROME: Look = Look(0xc4c8ca, 72, 200, 0, PLAIN);
const IRON: Look = Look(0x55585b, 150, 110, 0, STEEL);
const GRILLE: Look = Look(0x3a3d40, 150, 60, 0, LOUVRE);
const EYE: Look = Look(0xeceade, 48, 60, 34, PLAIN);
const TAIL: Look = Look(0xa8281c, 66, 20, 22, PLAIN);
const WINK: Look = Look(0xd8841e, 70, 20, 14, PLAIN);
const PLATE: Look = Look(0xe4e2d6, 120, 0, 0, PLAIN);
const PLANK: Look = Look(0x86694a, 225, 0, 0, WOOD);
const CANVAS: Look = Look(0x948c70, 235, 0, 0, CLOTH);

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A flat face, turned so that it looks along `out`.
pub fn face(m: &mut Mesh, p: &[Vec3], out: Vec3, l: Look) {
    let n = (p[1] - p[0]).cross(p[2] - p[0]) + (p[p.len() - 1] - p[0]).cross(p[1] - p[0]) * -0.001;
    let ok = n.dot(out) >= 0.0;
    for k in (1..p.len() - 1).step_by(2) {
        let (a, b, c, d) = (p[0], p[k], p[k + 1], p[(k + 2).min(p.len() - 1)]);
        let (b, c, d) = if ok { (b, c, d) } else { (d, c, b) };
        if (d - c).length_squared() < 1e-10 || (b - c).length_squared() < 1e-10 {
            let (b, c) = if ok { (p[k], p[k + 1]) } else { (p[k + 1], p[k]) };
            m.quad(a, b, c, a.lerp(c, 0.5), l.0, l.1, l.2, l.3, l.4);
        } else {
            m.quad(a, b, c, d, l.0, l.1, l.2, l.3, l.4);
        }
    }
}

/// A box by its middle and size.
pub fn bx(m: &mut Mesh, c: [f32; 3], s: [f32; 3], l: Look) {
    m.cube(c.into(), s.into(), 0.0, 0.0, l.0, l.1, l.2, l.3, l.4);
}

/// A box with its edges taken off by `r`.
pub fn block(to: &mut Mesh, c: [f32; 3], s: [f32; 3], r: f32, l: Look) {
    let m = &mut Mesh::default();
    let (c, h) = (Vec3::from(c), Vec3::from(s) * 0.5);
    let r = r.min(h.min_element() * 0.9);
    let put = |a: usize, x: f32, b: usize, y: f32, d: usize, z: f32| {
        let mut p = [0.0; 3];
        (p[a], p[b], p[d]) = (x, y, z);
        c + Vec3::from(p)
    };
    for a in 0..3 {
        let (b, d) = ((a + 1) % 3, (a + 2) % 3);
        for s in [-1.0f32, 1.0] {
            let q = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(y, z): (f32, f32)| put(a, s * h[a], b, y * (h[b] - r), d, z * (h[d] - r)));
            face(m, &q, (q[0] + q[2]) * 0.5 - c, l);
            for t in [-1.0f32, 1.0] {
                let q = [put(a, s * h[a], b, t * (h[b] - r), d, r - h[d]), put(a, s * (h[a] - r), b, t * h[b], d, r - h[d]), put(a, s * (h[a] - r), b, t * h[b], d, h[d] - r), put(a, s * h[a], b, t * (h[b] - r), d, h[d] - r)];
                face(m, &q, (q[0] + q[2]) * 0.5 - c, l);
                if a == 0 {
                    for u in [-1.0f32, 1.0] {
                        let q = [put(0, s * h[0], 1, t * (h[1] - r), 2, u * (h[2] - r)), put(0, s * (h[0] - r), 1, t * h[1], 2, u * (h[2] - r)), put(0, s * (h[0] - r), 1, t * (h[1] - r), 2, u * h[2])];
                        face(m, &q, q[0] - c, l);
                    }
                }
            }
        }
    }
    m.soften(0.6);
    to.put(std::mem::take(m), Quat::IDENTITY, Vec3::ZERO);
}

/// A round bar from `a` to `b`.
pub fn rod(m: &mut Mesh, a: Vec3, b: Vec3, r0: f32, r1: f32, n: usize, l: Look) {
    let z = (b - a).normalize_or(Vec3::Y);
    let x = z.any_orthonormal_vector();
    let y = z.cross(x);
    let at = |k: usize| {
        let (s, c) = (k as f32 / n as f32 * TAU).sin_cos();
        x * c + y * s
    };
    for k in 0..n {
        let (p, q) = (at(k), at(k + 1));
        face(m, &[a + p * r0, a + q * r0, b + q * r1, b + p * r1], p + q, l);
        if n > 4 {
            face(m, &[a, a + p * r0, a + q * r0], -z, l);
            face(m, &[b, b + p * r1, b + q * r1], z, l);
        }
    }
}

/// Half an outline at one place along something: from the sill up and over to
/// the middle of its roof, (out, up).
type Rib = (f32, Vec<[f32; 2]>);

/// A skin stretched over ribs from the tail to the nose, the same on both sides.
struct Skin {
    ribs: Vec<Rib>,
    /// Middle, height and radius of the openings for the wheels.
    open: Vec<[f32; 3]>,
}

impl Skin {
    fn new(ribs: Vec<Rib>, open: Vec<[f32; 3]>) -> Self {
        let mut s = Skin { ribs, open };
        let mut z: Vec<f32> = s.ribs.iter().map(|r| r.0).collect();
        for [m, _, r] in &s.open {
            z.extend((0..=8).map(|k| m + r * (k as f32 / 8.0 * PI).cos()));
            z.extend([m - r - 0.012, m + r + 0.012]);
        }
        let (lo, hi) = (s.ribs[0].0, s.ribs[s.ribs.len() - 1].0);
        z.retain(|z| *z >= lo && *z <= hi);
        z.sort_by(f32::total_cmp);
        z.dedup_by(|a, b| (*a - *b).abs() < 0.004);
        s.ribs = z
            .into_iter()
            .map(|z| {
                let mut r = s.rib(z);
                for [m, y, q] in &s.open {
                    let d = (z - m).abs();
                    if d <= *q + 0.004 {
                        r[0][1] = r[0][1].max(y + (q * q - d * d).max(0.0).sqrt());
                        for j in 1..r.len() {
                            r[j][1] = r[j][1].max(r[j - 1][1] + if j < 4 { 0.012 } else { 0.0 });
                        }
                    }
                }
                (z, r)
            })
            .collect();
        s
    }
    fn rib(&self, z: f32) -> Vec<[f32; 2]> {
        let i = self.ribs.windows(2).position(|r| z <= r[1].0).unwrap_or(self.ribs.len() - 2);
        let (a, b) = (&self.ribs[i], &self.ribs[i + 1]);
        let t = ((z - a.0) / (b.0 - a.0).max(1e-5)).clamp(0.0, 1.0);
        a.1.iter().zip(&b.1).map(|(p, q)| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]).collect()
    }
    /// The skin `s` points up its rib, on the side of positive x.
    fn at(&self, z: f32, s: f32) -> Vec3 {
        let r = self.rib(z);
        let i = (s.max(0.0) as usize).min(r.len() - 2);
        let t = s - i as f32;
        v(r[i][0] + (r[i + 1][0] - r[i][0]) * t, r[i][1] + (r[i + 1][1] - r[i][1]) * t, z)
    }
    fn out(&self, z: f32, s: f32) -> Vec3 {
        let (lo, hi) = (self.ribs[0].0, self.ribs[self.ribs.len() - 1].0);
        let top = (self.ribs[0].1.len() - 1) as f32;
        let e = 0.01;
        let a = self.at(z, (s + e).min(top)) - self.at(z, (s - e).max(0.0));
        let b = self.at((z + e).min(hi), s) - self.at((z - e).max(lo), s);
        a.cross(b).normalize_or(Vec3::X)
    }
    fn lay(&self, m: &mut Mesh, look: impl Fn(f32, usize) -> Look) {
        for w in self.ribs.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            for j in 0..a.1.len() - 1 {
                let l = look((a.0 + b.0) * 0.5, j);
                for s in [1.0f32, -1.0] {
                    let p = |r: &Rib, j: usize| v(r.1[j][0] * s, r.1[j][1], r.0);
                    let q = [p(a, j), p(a, j + 1), p(b, j + 1), p(b, j)];
                    let n = (q[2] - q[0]).cross(q[3] - q[1]) * s;
                    face(m, &q, n, l);
                }
            }
            // The lip of an opening, and the dark inside it.
            let mid = (a.0 + b.0) * 0.5;
            if self.open.iter().any(|o| (mid - o[0]).abs() < o[2]) {
                for s in [1.0f32, -1.0] {
                    let p = |r: &Rib, by: f32| v((r.1[0][0] - by) * s, r.1[0][1], r.0);
                    face(m, &[p(a, 0.0), p(a, 0.3), p(b, 0.3), p(b, 0.0)], v(0.0, -1.0, 0.0), PIT);
                }
            }
        }
        for [z, y, r] in &self.open {
            let w = self.rib(*z)[0][0];
            bx(m, [0.0, y + r * 0.45, *z], [(w - 0.28) * 2.0, r * 1.4, r * 2.1], PIT);
        }
    }
    /// The flat end of it, at the tail or the nose.
    fn cap(&self, m: &mut Mesh, nose: bool, l: Look) {
        let (z, r) = if nose { &self.ribs[self.ribs.len() - 1] } else { &self.ribs[0] };
        for j in 0..r.len() - 1 {
            let p = |j: usize, s: f32| v(r[j][0] * s, r[j][1], *z);
            face(m, &[p(j, -1.0), p(j, 1.0), p(j + 1, 1.0), p(j + 1, -1.0)], if nose { Vec3::Z } else { -Vec3::Z }, l);
        }
    }
    /// Something lying on the skin: its corners as (along, up the rib), and how
    /// far it stands off. On one side (1, -1) or both (0).
    fn patch(&self, m: &mut Mesh, side: f32, q: [[f32; 2]; 4], off: f32, l: Look) {
        let cuts = |a: f32, b: f32, at: &mut dyn Iterator<Item = f32>| {
            let mut t = vec![0.0, 1.0];
            if (b - a).abs() > 1e-4 {
                t.extend(at.map(|x| (x - a) / (b - a)).filter(|t| *t > 0.02 && *t < 0.98));
            }
            t.sort_by(f32::total_cmp);
            t
        };
        let us = cuts(q[0][0], q[1][0], &mut self.ribs.iter().map(|r| r.0));
        let vs = cuts(q[0][1], q[3][1], &mut (0..self.ribs[0].1.len()).map(|j| j as f32));
        let p = |u: f32, w: f32| {
            let g = |k: usize| (q[0][k] * (1.0 - u) + q[1][k] * u) * (1.0 - w) + (q[3][k] * (1.0 - u) + q[2][k] * u) * w;
            let (z, s) = (g(0), g(1));
            let n = self.out(z, s);
            (self.at(z, s) + n * off, n)
        };
        for a in us.windows(2) {
            for b in vs.windows(2) {
                let c = [p(a[0], b[0]), p(a[1], b[0]), p(a[1], b[1]), p(a[0], b[1])];
                for s in [1.0f32, -1.0].into_iter().filter(|s| side == 0.0 || side == *s) {
                    let t = |p: Vec3| v(p.x * s, p.y, p.z);
                    face(m, &c.map(|c| t(c.0)), t(c[0].1 + c[2].1), l);
                }
            }
        }
    }
    /// A pane or panel between two places along and two up.
    fn pane(&self, m: &mut Mesh, z: [f32; 2], s: [f32; 2], l: Look) {
        self.patch(m, 0.0, [[z[0], s[0]], [z[1], s[0]], [z[1], s[1]], [z[0], s[1]]], 0.007, l);
    }
    fn seam(&self, m: &mut Mesh, z: f32, s: [f32; 2]) {
        self.patch(m, 0.0, [[z, s[0]], [z + 0.014, s[0]], [z + 0.014, s[1]], [z, s[1]]], 0.003, TRIM);
    }
}

/// A rib of something low, with bonnet and boot: half its width, sill, shoulder
/// and the middle of the lid.
fn low(z: f32, w: f32, sill: f32, sh: f32, lid: f32) -> Rib {
    let h = sh - sill;
    let up = lid - sh;
    (z, vec![[w * 0.955, sill], [w * 0.99, sill + h * 0.22], [w, sill + h * 0.62], [w * 0.965, sh], [w * 0.86, sh + up * 0.6 + 0.012], [w * 0.5, sh + up * 0.92 + 0.016], [0.0, lid + 0.018]])
}

/// A rib of something square: half its width, sill, waist where the windows
/// begin, roof, and how far the sides lean in above the waist.
fn tall(z: f32, w: f32, sill: f32, belt: f32, top: f32, lean: f32) -> Rib {
    let up = (top - belt).max(0.012);
    let q = w - lean * (up / 1.0).min(1.0);
    let r = (up * 0.25).min(0.1);
    (z, vec![[w * 0.97, sill], [w, sill + (belt - sill) * 0.2], [w, belt - 0.03], [w - 0.004, belt], [q, belt + (up - r) * 0.92], [q - r * 0.55, top - r * 0.3], [q - r * 1.6, top], [0.0, top + 0.03]])
}

/// The glasshouse of a car: foot and head of the back window, head and foot of
/// the windscreen, then waist and roof with half their widths.
fn house(z: [f32; 4], y: [f32; 2], w: [f32; 2]) -> Skin {
    let foot = |z: f32| (z, vec![[w[0], y[0]], [w[0] - 0.003, y[0] + 0.003], [w[0] * 0.93, y[0] + 0.006], [w[0] * 0.55, y[0] + 0.012], [0.0, y[0] + 0.016]]);
    let full = |z: f32, y1: f32| (z, vec![[w[0], y[0]], [w[1], y1 - 0.055], [w[1] * 0.93, y1 - 0.012], [w[1] * 0.55, y1 + 0.004], [0.0, y1 + 0.01]]);
    let mid = (z[1] + z[2]) * 0.5;
    Skin::new(vec![foot(z[0]), full(z[1], y[1] - 0.02), full(z[1] + (mid - z[1]) * 0.35, y[1]), full(mid, y[1] + 0.008), full(z[2] - (z[2] - mid) * 0.3, y[1] + 0.002), full(z[2], y[1] - 0.02), foot(z[3])], Vec::new())
}

/// Windscreen, back window and side windows of a glasshouse; `at` are the
/// posts between the side windows.
fn glaze(k: &Skin, m: &mut Mesh, z: [f32; 4], at: &[f32]) {
    k.patch(m, 0.0, [[z[3] - 0.05, 1.1], [z[2] + 0.025, 1.12], [z[2] + 0.025, 4.0], [z[3] - 0.05, 4.0]], 0.006, GLASS);
    k.patch(m, 0.0, [[z[0] + 0.05, 1.1], [z[1] - 0.025, 1.12], [z[1] - 0.025, 4.0], [z[0] + 0.05, 4.0]], 0.006, GLASS);
    let mut ends = vec![(z[0] + (z[1] - z[0]) * 0.45 + 0.05, z[1] + 0.05)];
    ends.extend(at.iter().map(|z| (*z, *z)));
    ends.push((z[3] - (z[3] - z[2]) * 0.3, z[2] - 0.03));
    for (i, e) in ends.windows(2).enumerate() {
        let (a, b) = (e[0], e[1]);
        let (l, r) = (if i == 0 { 0.0 } else { 0.03 }, if i + 2 == ends.len() { 0.0 } else { 0.03 });
        k.patch(m, 0.0, [[a.0 + l, 0.1], [b.0 - r, 0.1], [b.1 - r, 0.92], [a.1 + l, 0.92]], 0.006, GLASS);
    }
}

/// A wheel about its own middle, axle along x, the good side to +x.
fn wheel(r: f32, w: f32, hub: u8) -> Mesh {
    let mut m = Mesh::default();
    const N: usize = 18;
    let at = |k: usize, r: f32, x: f32| {
        let (s, c) = (k as f32 / N as f32 * TAU).sin_cos();
        v(x, c * r, s * r)
    };
    let h = w * 0.5;
    let rubber = Look(0x1d1e1f, 225, 0, 0, RUBBER);
    let rim = r * if hub == 2 { 0.55 } else { 0.66 };
    let ring = [(-h, rim * 0.6), (-h, r * 0.9), (-h * 0.7, r), (h * 0.7, r), (h, r * 0.93), (h * 1.02, rim)];
    for k in 0..N {
        let mid = at(k, 1.0, 0.0) + at(k + 1, 1.0, 0.0);
        for (i, s) in ring.windows(2).enumerate() {
            let out = if i == 0 { -Vec3::X } else if i == 4 { Vec3::X } else { mid };
            face(&mut m, &[at(k, s[0].1, s[0].0), at(k + 1, s[0].1, s[0].0), at(k + 1, s[1].1, s[1].0), at(k, s[1].1, s[1].0)], out, rubber);
        }
        // The rim falls in to a dished hub.
        let (rl, deep) = match hub {
            0 => (Look(0xb4b8ba, 90, 150, 0, PLAIN), 0.35),
            1 => (Look(0x9a9c9a, 130, 90, 0, STEEL), 0.45),
            2 => (Look(0xb8963c, 170, 10, 0, PLAIN), 0.5),
            _ => (Look(0xc9c6bc, 150, 10, 0, PLAIN), 0.5),
        };
        let x = h * (1.0 - deep);
        face(&mut m, &[at(k, rim, h * 1.02), at(k + 1, rim, h * 1.02), at(k + 1, rim * 0.86, x), at(k, rim * 0.86, x)], Vec3::X - mid * 0.4, rl);
        // Spokes and the dark between them, or holes in a plate.
        let gap = if hub == 0 { k % 4 >= 2 } else { k % 3 == 0 };
        let inner = if hub == 0 { 0.24 } else { 0.5 };
        let l = if gap { PIT } else { rl };
        face(&mut m, &[at(k, rim * 0.86, x), at(k + 1, rim * 0.86, x), at(k + 1, rim * inner, x + h * 0.12), at(k, rim * inner, x + h * 0.12)], Vec3::X, l);
        face(&mut m, &[v(x + h * 0.2, 0.0, 0.0), at(k, rim * inner, x + h * 0.12), at(k + 1, rim * inner, x + h * 0.12)], Vec3::X, rl);
        if hub == 2 {
            // The lugs of a tractor tyre.
            let s = if k % 2 == 0 { 1.0 } else { -1.0 };
            let (a, b) = (at(k, r * 1.045, 0.02 * s), at(k, r * 1.045, h * 0.98 * s));
            let t = (at(k + 1, 1.0, 0.0) - at(k, 1.0, 0.0)) * r * 0.42;
            face(&mut m, &[a, b, b + t * 1.3, a + t * 0.6], mid, rubber);
        }
    }
    m.soften(0.8);
    m
}

pub type Rig = Vec<(&'static str, Option<usize>, Vec3, Mesh)>;

/// Two wheels on one axle; `x` is the middle of the tyre.
fn axle(x: f32, r: f32, w: f32, hub: u8) -> Mesh {
    let mut m = Mesh::default();
    m.put(wheel(r, w, hub), Quat::IDENTITY, v(x, 0.0, 0.0));
    m.put(wheel(r, w, hub), Quat::from_rotation_y(PI), v(-x, 0.0, 0.0));
    m
}

/// A body on a front pair that steers and one or two axles behind.
fn on_wheels(body: Mesh, x: f32, front: f32, back: &[f32], r: [f32; 2], w: f32, hub: u8) -> Rig {
    let mut rig: Rig = vec![("body", None, Vec3::ZERO, body)];
    let mut left = Mesh::default();
    left.put(wheel(r[0], w, hub), Quat::from_rotation_y(PI), Vec3::ZERO);
    rig.push(("steerL", None, v(-x, r[0], front), left));
    rig.push(("steerR", None, v(x, r[0], front), wheel(r[0], w, hub)));
    for (k, z) in back.iter().enumerate() {
        rig.push((["roll", "roll2"][k], None, v(0.0, r[1], *z), axle(x, r[1], w, hub)));
    }
    rig
}

fn mirrors(m: &mut Mesh, x: f32, y: f32, z: f32, tall: f32, l: Look) {
    for s in [-1.0f32, 1.0] {
        block(m, [s * (x + 0.09), y, z], [0.14, tall, 0.1], 0.03, l);
        bx(m, [s * (x + 0.02), y - tall * 0.3, z + 0.02], [0.08, 0.03, 0.03], TRIM);
        bx(m, [s * (x + 0.09), y, z - 0.052], [0.11, tall * 0.8, 0.005], GLASS);
    }
}

/// Flat things on an end: x from, x to, y from, y to, at `z`, on both sides if
/// they are not in the middle.
fn badge(m: &mut Mesh, z: f32, nose: bool, r: [f32; 4], l: Look) {
    let n = if nose { 1.0 } else { -1.0 };
    let one = |m: &mut Mesh, a: f32, b: f32| face(m, &[v(a, r[2], z), v(b, r[2], z), v(b, r[3], z), v(a, r[3], z)], v(0.0, 0.0, n), l);
    one(m, r[0], r[1]);
    if r[0] + r[1] != 0.0 {
        one(m, -r[1], -r[0]);
    }
}

fn round_eyes(m: &mut Mesh, x: f32, y: f32, z: f32, r: f32) {
    for s in [-1.0f32, 1.0] {
        rod(m, v(s * x, y, z - 0.05), v(s * x, y, z + 0.02), r * 1.14, r * 1.14, 12, CHROME);
        rod(m, v(s * x, y, z), v(s * x, y, z + 0.035), r, r * 0.8, 12, EYE);
    }
}

/// A saloon, or with `hatch` a small car cut off behind the back seats.
fn saloon(hatch: bool) -> Rig {
    let mut m = Mesh::default();
    let (n, t, f, b) = if hatch { (1.86, -1.76, 1.17, -1.17) } else { (2.08, -2.1, 1.3, -1.28) };
    let g = if hatch { 0.05 } else { 0.0 };
    let ribs = vec![
        low(t, 0.66, 0.42, 0.74 + g, 0.79 + g),
        low(t + 0.05, 0.79, 0.3, 0.8 + g, 0.88 + g),
        low(t + 0.22, 0.85, 0.24, 0.84 + g, 0.92 + g),
        low(-0.9, 0.875, 0.21, 0.83 + g, 0.92 + g),
        low(0.2, 0.875, 0.21, 0.8 + g, 0.9 + g),
        low(n - 1.02, 0.865, 0.21, 0.78 + g, 0.87 + g),
        low(n - 0.45, 0.84, 0.22, 0.7 + g, 0.78 + g),
        low(n - 0.14, 0.775, 0.26, 0.61 + g, 0.68 + g),
        low(n - 0.03, 0.68, 0.32, 0.54 + g, 0.59 + g),
        low(n, 0.56, 0.37, 0.51 + g, 0.54 + g),
    ];
    let k = Skin::new(ribs, vec![[f, 0.31, 0.365], [b, 0.31, 0.365]]);
    k.lay(&mut m, |_, _| PAINT);
    k.cap(&mut m, true, PAINT);
    k.cap(&mut m, false, PAINT);
    let z = if hatch { [t + 0.06, t + 0.42, 0.22, 1.02] } else { [-1.5, -0.8, 0.28, 1.08] };
    let (y0, y1) = (0.82 + g, 1.41 + g);
    let h = house(z, [y0, y1], [0.8, 0.6]);
    h.lay(&mut m, |_, _| PAINT);
    m.soften(0.76);
    let mut g2 = Mesh::default();
    glaze(&h, &mut g2, z, &[if hatch { -0.3 } else { -0.26 }]);
    // Lamps wrapped round the corners, a dark mouth, sills.
    k.pane(&mut g2, [n - 0.33, n - 0.035], [2.35, 3.05], EYE);
    k.pane(&mut g2, [t + 0.012, t + 0.2], [2.05, 2.95], TAIL);
    k.pane(&mut g2, [t + 0.2, n - 0.2], [0.0, 0.55], DARK);
    g2.soften(0.7);
    badge(&mut g2, n + 0.004, true, [-0.5, 0.5, 0.375, 0.45], GRILLE);
    k.pane(&mut g2, [n - 0.1, n - 0.012], [3.35, 4.2], GRILLE);
    badge(&mut g2, n + 0.006, true, [-0.24, 0.24, 0.46, 0.53 + g], PLATE);
    badge(&mut g2, t - 0.004, false, [-0.26, 0.26, 0.52, 0.62], PLATE);
    badge(&mut g2, t - 0.003, false, [-0.6, 0.6, 0.42, 0.47], DARK);
    m.put(g2, Quat::IDENTITY, Vec3::ZERO);
    m.small();
    for z in [0.92f32, -0.28, -1.0] {
        k.seam(&mut m, z, [0.6, 3.0]);
    }
    for z in [-0.14f32, -0.86] {
        k.pane(&mut m, [z, z + 0.15], [2.5, 2.66], TRIM);
    }
    k.pane(&mut m, [n - 0.62, n - 0.52], [2.3, 2.5], WINK);
    // The lid's joints.
    k.patch(&mut m, 0.0, [[n - 0.98, 3.35], [n - 0.35, 3.35], [n - 0.35, 3.42], [n - 0.98, 3.42]], 0.003, TRIM);
    mirrors(&mut m, 0.82, y0 + 0.11, z[3] - 0.32, 0.13, PAINT);
    bx(&mut m, [0.42, 0.27, t + 0.02], [0.09, 0.06, 0.12], CHROME);
    on_wheels(m, 0.755, f, &[b], [0.31, 0.31], 0.2, 0)
}

/// The square saloon of forty years ago, still running.
fn boxy() -> Rig {
    let mut m = Mesh::default();
    let ribs = vec![
        low(-2.02, 0.74, 0.36, 0.8, 0.84),
        low(-1.98, 0.79, 0.3, 0.85, 0.89),
        low(-1.2, 0.81, 0.24, 0.86, 0.91),
        low(1.0, 0.81, 0.24, 0.84, 0.9),
        low(1.9, 0.79, 0.28, 0.79, 0.84),
        low(1.98, 0.76, 0.34, 0.75, 0.78),
    ];
    let k = Skin::new(ribs, vec![[1.26, 0.31, 0.36], [-1.22, 0.31, 0.36]]);
    k.lay(&mut m, |_, _| OLD);
    k.cap(&mut m, true, OLD);
    k.cap(&mut m, false, OLD);
    let z = [-1.36, -0.92, 0.46, 0.92];
    let h = house(z, [0.87, 1.44], [0.765, 0.64]);
    h.lay(&mut m, |_, _| OLD);
    m.soften(0.8);
    glaze(&h, &mut m, z, &[-0.22]);
    badge(&mut m, 1.985, true, [-0.7, 0.7, 0.5, 0.72], GRILLE);
    round_eyes(&mut m, 0.56, 0.61, 1.975, 0.095);
    badge(&mut m, -2.026, false, [0.36, 0.7, 0.62, 0.78], TAIL);
    badge(&mut m, -2.028, false, [0.36, 0.46, 0.62, 0.7], WINK);
    badge(&mut m, -2.026, false, [-0.24, 0.24, 0.5, 0.6], PLATE);
    for (z, s) in [(2.04, 1.0f32), (-2.08, -1.0)] {
        block(&mut m, [0.0, 0.42, z], [1.6, 0.13, 0.09], 0.025, CHROME);
        for x in [-0.45f32, 0.45] {
            block(&mut m, [x, 0.42, z + s * 0.04], [0.07, 0.19, 0.06], 0.02, DARK);
        }
    }
    m.small();
    for z in [0.86f32, -0.24, -0.98] {
        k.seam(&mut m, z, [0.5, 3.0]);
    }
    k.pane(&mut m, [-1.9, 1.88], [2.15, 2.28], CHROME);
    mirrors(&mut m, 0.76, 0.99, 0.62, 0.11, CHROME);
    on_wheels(m, 0.705, 1.26, &[-1.22], [0.31, 0.31], 0.17, 3)
}

/// A tall estate for bad roads, a rack on its roof and the spare on its back.
fn wagon() -> Rig {
    let mut m = Mesh::default();
    let ribs = vec![
        low(-2.12, 0.8, 0.5, 0.98, 1.0),
        low(-2.06, 0.88, 0.42, 1.03, 1.06),
        low(-1.0, 0.91, 0.38, 1.03, 1.06),
        low(1.05, 0.91, 0.38, 1.0, 1.07),
        low(1.95, 0.87, 0.42, 0.93, 1.0),
        low(2.1, 0.76, 0.48, 0.84, 0.88),
    ];
    let k = Skin::new(ribs, vec![[1.32, 0.4, 0.47], [-1.34, 0.4, 0.47]]);
    k.lay(&mut m, |_, j| if j == 0 { DARK } else { PAINT });
    k.cap(&mut m, true, PAINT);
    k.cap(&mut m, false, PAINT);
    let z = [-2.1, -1.94, 0.42, 0.98];
    let h = house(z, [1.03, 1.74], [0.85, 0.71]);
    h.lay(&mut m, |_, _| PAINT);
    m.soften(0.78);
    glaze(&h, &mut m, z, &[-1.02, -0.2]);
    k.pane(&mut m, [1.78, 2.09], [2.2, 2.95], EYE);
    k.pane(&mut m, [-2.11, -1.98], [1.9, 3.0], TAIL);
    badge(&mut m, 2.105, true, [-0.5, 0.5, 0.62, 0.84], GRILLE);
    badge(&mut m, 2.107, true, [-0.24, 0.24, 0.5, 0.6], PLATE);
    block(&mut m, [0.0, 0.52, 2.14], [1.62, 0.18, 0.12], 0.04, DARK);
    block(&mut m, [0.0, 0.52, -2.16], [1.66, 0.16, 0.12], 0.04, DARK);
    m.put(wheel(0.36, 0.2, 1), Quat::from_rotation_y(FRAC_PI_2), v(0.18, 0.98, -2.24));
    m.small();
    for s in [-1.0f32, 1.0] {
        rod(&mut m, v(s * 0.62, 1.82, -1.75), v(s * 0.62, 1.82, 0.3), 0.022, 0.022, 5, TRIM);
    }
    for z in [-1.7f32, -1.2, -0.7, -0.2, 0.25] {
        rod(&mut m, v(-0.62, 1.82, z), v(0.62, 1.82, z), 0.018, 0.018, 4, TRIM);
    }
    block(&mut m, [0.1, 1.94, -1.15], [0.8, 0.22, 0.9], 0.06, CANVAS);
    block(&mut m, [-0.42, 1.95, -0.3], [0.3, 0.24, 0.36], 0.03, Look(0x4c5638, 160, 20, 0, PLAIN));
    for z in [0.9f32, -0.22, -1.04] {
        k.seam(&mut m, z, [0.9, 3.0]);
    }
    mirrors(&mut m, 0.86, 1.18, 0.62, 0.17, DARK);
    rod(&mut m, v(0.84, 1.05, 0.98), v(0.86, 1.92, 0.94), 0.035, 0.035, 6, DARK);
    on_wheels(m, 0.79, 1.32, &[-1.34], [0.4, 0.4], 0.24, 1)
}

/// What a pickup may have in its bed.
fn bed(m: &mut Mesh, load: u32) {
    match load {
        // Crates and a drum for the village shop.
        1 => {
            block(m, [-0.3, 0.98, -1.75], [0.66, 0.5, 0.7], 0.02, PLANK);
            block(m, [0.36, 0.9, -1.6], [0.5, 0.36, 0.8], 0.02, Look(0x9c8a62, 225, 0, 0, WOOD));
            rod(m, v(-0.35, 0.72, -1.02), v(-0.35, 1.34, -1.02), 0.24, 0.24, 12, Look(0x3f6a7a, 150, 40, 0, STEEL));
        }
        // Greens in heaps.
        2 => {
            for (i, (x, z)) in [(-0.4f32, -1.95f32), (0.35, -1.9), (0.0, -1.5), (-0.42, -1.1), (0.4, -1.05)].into_iter().enumerate() {
                block(m, [x, 0.98 + 0.05 * (i % 2) as f32, z], [0.7, 0.44, 0.6], 0.18, Look([0x6f8a34, 0xa8a03c, 0x587a30][i % 3], 235, 0, 0, PLAIN));
            }
        }
        // Drums of water under a net.
        3 => {
            for (x, z) in [(-0.35f32, -1.9f32), (0.35, -1.9), (-0.35, -1.25), (0.35, -1.25)] {
                rod(m, v(x, 0.72, z), v(x, 1.36, z), 0.27, 0.27, 12, Look(0x35628a, 140, 0, 0, RUBBER));
            }
        }
        _ => {}
    }
}

/// A pickup: one cab for four, an open bed.
fn pickup(load: u32, old: bool) -> Rig {
    let mut m = Mesh::default();
    let (p, q) = if old { (OLD, OLD_LOW) } else { (PAINT, PAINT_LOW) };
    // The bed's floor lies low between its sides.
    let open = |z: f32, w: f32| (z, vec![[w * 0.955, 0.42], [w * 0.99, 0.54], [w, 0.78], [w * 0.985, 1.0], [w * 0.9, 1.0], [w * 0.89, 0.72], [0.0, 0.72]]);
    let ribs = vec![
        open(-2.42, 0.86),
        open(-2.38, 0.9),
        open(-0.72, 0.91),
        low(-0.7, 0.91, 0.4, 0.99, 1.02),
        low(1.05, 0.91, 0.4, 0.97, 1.03),
        low(2.05, 0.88, 0.44, 0.92, 0.98),
        low(2.26, 0.8, 0.5, 0.84, 0.88),
        low(2.3, 0.7, 0.54, 0.8, 0.83),
    ];
    let k = Skin::new(ribs, vec![[1.45, 0.39, 0.46], [-1.5, 0.39, 0.46]]);
    k.lay(&mut m, |z, j| if j >= 4 && z < -0.71 { DARK } else if j == 0 { q } else { p });
    k.cap(&mut m, true, p);
    k.cap(&mut m, false, DARK);
    // Tailgate and the cab's back.
    block(&mut m, [0.0, 0.86, -2.4], [1.72, 0.32, 0.06], 0.015, p);
    face(&mut m, &[v(-0.82, 0.72, -0.71), v(0.82, 0.72, -0.71), v(0.82, 1.02, -0.71), v(-0.82, 1.02, -0.71)], -Vec3::Z, q);
    let z = [-0.7, -0.62, 0.52, 1.08];
    let h = house(z, [1.0, 1.62], [0.85, 0.69]);
    h.lay(&mut m, |_, _| p);
    m.soften(0.78);
    glaze(&h, &mut m, z, &[-0.02]);
    if old {
        round_eyes(&mut m, 0.55, 0.7, 2.29, 0.1);
    } else {
        k.pane(&mut m, [1.92, 2.255], [2.15, 2.95], EYE);
    }
    badge(&mut m, 2.305, true, [-0.42, 0.42, 0.62, 0.8], GRILLE);
    badge(&mut m, 2.385 - 4.82, false, [0.72, 0.85, 0.6, 0.95], TAIL);
    block(&mut m, [0.0, 0.5, 2.32], [1.66, 0.17, 0.14], 0.04, if old { CHROME } else { DARK });
    block(&mut m, [0.0, 0.47, -2.5], [1.6, 0.13, 0.12], 0.03, if old { CHROME } else { DARK });
    badge(&mut m, 2.396, true, [-0.24, 0.24, 0.45, 0.55], PLATE);
    bed(&mut m, load);
    m.small();
    for z in [0.98f32, -0.02, -0.66] {
        k.seam(&mut m, z, [0.7, 3.0]);
    }
    for s in [-1.0f32, 1.0] {
        rod(&mut m, v(s * 0.74, 1.0, -0.8), v(s * 0.66, 1.56, -0.84), 0.03, 0.03, 5, TRIM);
    }
    rod(&mut m, v(-0.66, 1.56, -0.84), v(0.66, 1.56, -0.84), 0.03, 0.03, 5, TRIM);
    mirrors(&mut m, 0.86, 1.14, 0.74, 0.17, DARK);
    on_wheels(m, 0.785, 1.45, &[-1.5], [0.39, 0.39], 0.24, 1)
}

/// A panel van for the trade, ladder and pipes on its roof.
fn van() -> Rig {
    let mut m = Mesh::default();
    let ribs = vec![
        tall(-2.42, 0.86, 0.42, 1.05, 2.02, 0.06),
        tall(-2.36, 0.91, 0.34, 1.05, 2.1, 0.06),
        tall(0.72, 0.92, 0.3, 1.05, 2.12, 0.07),
        tall(1.0, 0.92, 0.3, 1.05, 2.04, 0.08),
        tall(1.86, 0.91, 0.3, 0.99, 1.12, 0.05),
        tall(2.3, 0.86, 0.34, 0.8, 0.94, 0.05),
        tall(2.44, 0.76, 0.4, 0.68, 0.76, 0.05),
    ];
    let k = Skin::new(ribs, vec![[1.58, 0.35, 0.42], [-1.5, 0.35, 0.42]]);
    k.lay(&mut m, |_, _| PAINT);
    k.cap(&mut m, true, PAINT);
    k.cap(&mut m, false, PAINT);
    m.soften(0.76);
    k.patch(&mut m, 0.0, [[1.82, 4.2], [1.05, 4.2], [1.05, 7.0], [1.82, 7.0]], 0.006, GLASS);
    k.patch(&mut m, 0.0, [[0.2, 3.25], [1.42, 3.25], [0.98, 3.9], [0.2, 3.9]], 0.007, GLASS);
    k.pane(&mut m, [2.14, 2.4], [2.3, 4.8], EYE);
    badge(&mut m, 2.445, true, [-0.5, 0.5, 0.46, 0.68], GRILLE);
    badge(&mut m, 2.447, true, [-0.24, 0.24, 0.4, 0.48], PLATE);
    badge(&mut m, -2.424, false, [0.1, 0.62, 1.2, 1.8], GLASS);
    badge(&mut m, -2.424, false, [0.7, 0.84, 0.6, 1.1], TAIL);
    block(&mut m, [0.0, 0.42, -2.46], [1.7, 0.16, 0.1], 0.03, DARK);
    k.pane(&mut m, [-2.3, 2.1], [0.0, 0.9], DARK);
    m.small();
    for z in [0.14f32, 1.28, -1.1] {
        k.seam(&mut m, z, [1.0, 3.9]);
    }
    k.pane(&mut m, [-2.3, 0.1], [2.55, 2.68], DARK);
    badge(&mut m, -2.427, false, [-0.008, 0.008, 0.45, 1.95], TRIM);
    for z in [-1.9f32, -0.9, 0.2] {
        bx(&mut m, [0.0, 2.2, z], [1.6, 0.05, 0.06], IRON);
    }
    for x in [0.2f32, 0.56] {
        bx(&mut m, [x, 2.26, -0.7], [0.05, 0.05, 2.9], CHROME);
    }
    for i in 0..9 {
        bx(&mut m, [0.38, 2.26, -2.0 + i as f32 * 0.33], [0.36, 0.03, 0.03], CHROME);
    }
    for x in [-0.55f32, -0.45, -0.35] {
        rod(&mut m, v(x, 2.27, -2.2), v(x, 2.27, 0.6), 0.04, 0.04, 6, Look(0xb0562c, 130, 120, 0, PLAIN));
    }
    mirrors(&mut m, 0.92, 1.24, 1.24, 0.26, DARK);
    on_wheels(m, 0.79, 1.58, &[-1.5], [0.35, 0.35], 0.21, 1)
}

/// Side windows in a row between `a` and `b`.
fn row(k: &Skin, m: &mut Mesh, a: f32, b: f32, n: usize, s: [f32; 2], l: Look) {
    let step = (b - a) / n as f32;
    for i in 0..n {
        k.pane(m, [a + step * i as f32 + 0.035, a + step * (i + 1) as f32 - 0.035], s, l);
    }
}

/// What travels on the roof of a bus: a rack with bags, baskets, a bicycle.
fn luggage(m: &mut Mesh, y: f32, a: f32, b: f32, w: f32) {
    for s in [-1.0f32, 1.0] {
        rod(m, v(s * w, y + 0.12, a), v(s * w, y + 0.12, b), 0.02, 0.02, 4, IRON);
    }
    let cols = [0x9a4a34, 0x3f6076, 0xb89a62, 0x6e7a48, 0xc4b490, 0x7a5a78, 0x4c5a3c];
    let n = ((b - a) / 0.55) as usize;
    for i in 0..n {
        let z = a + 0.3 + i as f32 * 0.55;
        rod(m, v(-w, y + 0.12, z), v(w, y + 0.12, z), 0.016, 0.016, 4, IRON);
        for j in 0..2 {
            let r = crate::dressing::hash(i as f32, j as f32, 71);
            if r > 0.84 {
                continue;
            }
            let h = 0.2 + 0.26 * r;
            block(m, [(j as f32 - 0.5) * w * 0.95, y + 0.14 + h * 0.5, z], [w * (0.6 + 0.3 * r), h, 0.36 + 0.14 * r], if r > 0.4 { 0.09 } else { 0.02 }, Look(cols[(i * 2 + j) % 7], 235, 0, 0, if r > 0.4 { CLOTH } else { PLAIN }));
        }
    }
}

/// The minibus that runs when it is full.
fn mini() -> Rig {
    let mut m = Mesh::default();
    let ribs = vec![
        tall(-2.2, 0.8, 0.44, 1.0, 1.84, 0.1),
        tall(-2.12, 0.85, 0.36, 1.0, 1.94, 0.1),
        tall(0.95, 0.86, 0.32, 1.0, 1.96, 0.1),
        tall(1.25, 0.86, 0.32, 1.0, 1.88, 0.1),
        tall(1.98, 0.84, 0.34, 0.98, 1.06, 0.05),
        tall(2.18, 0.8, 0.38, 0.86, 0.94, 0.05),
        tall(2.24, 0.72, 0.42, 0.78, 0.84, 0.05),
    ];
    let k = Skin::new(ribs, vec![[1.36, 0.33, 0.39], [-1.3, 0.33, 0.39]]);
    k.lay(&mut m, |_, j| if j < 2 { PAINT } else { PALE });
    k.cap(&mut m, true, PALE);
    k.cap(&mut m, false, PAINT);
    m.soften(0.76);
    k.patch(&mut m, 0.0, [[1.94, 4.2], [1.3, 4.2], [1.3, 7.0], [1.94, 7.0]], 0.006, GLASS);
    k.patch(&mut m, 0.0, [[0.62, 3.2], [1.6, 3.2], [1.22, 3.9], [0.62, 3.9]], 0.007, GLASS);
    row(&k, &mut m, -2.05, 0.6, 3, [3.2, 3.9], GLASS);
    round_eyes(&mut m, 0.52, 0.66, 2.23, 0.1);
    badge(&mut m, 2.245, true, [-0.36, 0.36, 0.56, 0.74], GRILLE);
    badge(&mut m, -2.204, false, [-0.6, 0.6, 1.1, 1.66], GLASS);
    badge(&mut m, -2.204, false, [0.62, 0.76, 0.6, 0.95], TAIL);
    block(&mut m, [0.0, 0.46, 2.27], [1.58, 0.15, 0.1], 0.03, CHROME);
    block(&mut m, [0.0, 0.46, -2.26], [1.58, 0.15, 0.1], 0.03, CHROME);
    luggage(&mut m, 1.98, -2.0, 0.5, 0.62);
    m.small();
    for z in [0.56f32, 1.5, -0.4] {
        k.seam(&mut m, z, [0.8, 3.9]);
    }
    mirrors(&mut m, 0.85, 1.2, 1.5, 0.2, DARK);
    on_wheels(m, 0.74, 1.36, &[-1.3], [0.33, 0.33], 0.19, 3)
}

/// The rounded forward-cab van of the steppe, high on its wheels.
fn loaf() -> Rig {
    let mut m = Mesh::default();
    let r = |z: f32, w: f32, sill: f32, belt: f32, top: f32| {
        let mut r = tall(z, w, sill, belt, top, 0.09);
        // Its roof is one round loaf.
        let up = top - belt;
        (r.1[4], r.1[5], r.1[6]) = ([w - 0.08, belt + up * 0.68], [w - 0.17, belt + up * 0.86], [w - 0.36, belt + up * 0.97]);
        r
    };
    let ribs = vec![r(-2.12, 0.72, 0.62, 1.2, 1.98), r(-2.04, 0.84, 0.54, 1.2, 2.08), r(-1.8, 0.88, 0.5, 1.2, 2.13), r(1.5, 0.88, 0.5, 1.2, 2.13), r(1.82, 0.86, 0.52, 1.18, 1.98), r(2.1, 0.78, 0.58, 1.06, 1.3), r(2.16, 0.66, 0.64, 0.98, 1.1)];
    let k = Skin::new(ribs, vec![[1.2, 0.4, 0.46], [-1.12, 0.4, 0.46]]);
    k.lay(&mut m, |_, _| OLD);
    k.cap(&mut m, true, OLD);
    k.cap(&mut m, false, OLD);
    m.soften(0.7);
    k.patch(&mut m, 0.0, [[2.08, 4.2], [1.8, 4.3], [1.8, 6.9], [2.08, 6.9]], 0.008, GLASS);
    row(&k, &mut m, -1.9, 1.0, 4, [3.25, 3.95], GLASS);
    k.patch(&mut m, 0.0, [[1.04, 3.25], [1.84, 3.25], [1.66, 3.95], [1.04, 3.95]], 0.007, GLASS);
    round_eyes(&mut m, 0.5, 0.86, 2.15, 0.11);
    badge(&mut m, 2.165, true, [-0.26, 0.26, 0.72, 0.96], GRILLE);
    badge(&mut m, -2.124, false, [0.08, 0.5, 1.3, 1.72], GLASS);
    badge(&mut m, -2.124, false, [0.54, 0.68, 0.8, 1.0], TAIL);
    block(&mut m, [0.0, 0.58, 2.22], [1.6, 0.14, 0.09], 0.02, PALE);
    block(&mut m, [0.0, 0.58, -2.18], [1.6, 0.14, 0.09], 0.02, PALE);
    m.small();
    k.pane(&mut m, [-2.0, 2.0], [2.8, 3.02], PALE);
    for z in [0.98f32, 1.66, -0.44] {
        k.seam(&mut m, z, [0.4, 4.0]);
    }
    mirrors(&mut m, 0.88, 1.42, 1.7, 0.18, DARK);
    on_wheels(m, 0.76, 1.2, &[-1.12], [0.4, 0.4], 0.2, 3)
}

/// A town bus, or the coach that crosses the country.
fn bus(coach: bool) -> Rig {
    let mut m = Mesh::default();
    let (top, belt, h) = if coach { (2.78, 1.42, 4.25) } else { (2.62, 1.12, 4.05) };
    let ribs = vec![
        tall(-h, 0.98, 0.4, belt, top - 0.12, 0.03),
        tall(-h + 0.08, 1.05, 0.34, belt, top, 0.03),
        tall(h - 0.5, 1.05, 0.3, belt, top, 0.03),
        tall(h - 0.14, 1.04, 0.32, belt, top - 0.08, 0.04),
        tall(h, 0.96, 0.36, belt - 0.06, top - 0.4, 0.06),
    ];
    let k = Skin::new(ribs, vec![[2.55, 0.44, 0.52], [-2.2, 0.44, 0.52]]);
    k.lay(&mut m, |_, j| if j < 3 { PAINT } else { PALE });
    k.cap(&mut m, true, PAINT);
    k.cap(&mut m, false, PAINT);
    m.soften(0.76);
    let g = h + 0.006;
    badge(&mut m, g, true, [-0.88, 0.88, belt - 0.16, top - 0.62], GLASS);
    badge(&mut m, g + 0.004, true, [-0.012, 0.012, belt - 0.16, top - 0.62], DARK);
    badge(&mut m, g, true, [-0.62, 0.62, top - 0.58, top - 0.42], Look(0xe0a040, 60, 0, 40, PLAIN));
    badge(&mut m, g, true, [0.5, 0.84, 0.62, 0.8], EYE);
    badge(&mut m, g, true, [0.36, 0.48, 0.64, 0.78], WINK);
    badge(&mut m, g + 0.002, true, [-0.24, 0.24, 0.42, 0.53], PLATE);
    badge(&mut m, -g, false, [-0.8, 0.8, belt + 0.2, top - 0.4], GLASS);
    badge(&mut m, -g, false, [-0.7, 0.7, 0.6, 1.0], GRILLE);
    badge(&mut m, -g, false, [0.8, 0.94, 0.62, 1.05], TAIL);
    // Panes of one long strip; the doors on the right.
    k.pane(&mut m, [-h + 0.25, h - 0.24], [3.12, 3.88], DARK);
    let step = (h * 2.0 - 0.7) / 7.0;
    for i in 0..7 {
        let a = -h + 0.3 + step * i as f32;
        k.patch(&mut m, 0.0, [[a, 3.16], [a + step - 0.05, 3.16], [a + step - 0.05, 3.84], [a, 3.84]], 0.012, GLASS);
    }
    if !coach {
        for a in [h - 1.0, -0.25] {
            k.patch(&mut m, -1.0, [[a, 0.6], [a + 0.82, 0.6], [a + 0.82, 3.84], [a, 3.84]], 0.02, GLASS);
            k.patch(&mut m, -1.0, [[a + 0.39, 0.6], [a + 0.43, 0.6], [a + 0.43, 3.84], [a + 0.39, 3.84]], 0.026, TRIM);
        }
        block(&mut m, [0.0, top + 0.12, -1.6], [1.4, 0.24, 1.9], 0.08, PALE);
        block(&mut m, [0.0, top + 0.08, 1.4], [0.9, 0.14, 0.9], 0.05, PALE);
    } else {
        k.pane(&mut m, [-h + 0.2, h - 0.3], [2.2, 2.6], Look(COAT | 0x707070, 90, 20, 0, SATIN));
        block(&mut m, [0.0, top + 0.1, -0.6], [1.5, 0.2, 2.2], 0.07, PALE);
    }
    m.small();
    k.pane(&mut m, [-h + 0.15, h - 0.2], [1.72, 1.9], if coach { PALE } else { DARK });
    for z in [-3.2f32, -1.2, 0.6, 1.6] {
        k.seam(&mut m, z, [0.2, 1.3]);
    }
    for s in [-1.0f32, 1.0] {
        rod(&mut m, v(s * 0.98, top - 0.3, h - 0.02), v(s * 1.14, top - 0.42, h + 0.22), 0.025, 0.025, 5, DARK);
        block(&mut m, [s * 1.14, top - 0.62, h + 0.22], [0.2, 0.36, 0.08], 0.03, DARK);
    }
    on_wheels(m, 0.9, 2.55, &[-2.2], [0.44, 0.44], 0.26, 1)
}

/// The bonneted bus of the hot countries, painted all over by its owner.
fn painted_bus() -> Rig {
    let mut m = Mesh::default();
    let cab = Skin::new(
        vec![
            tall(-3.6, 0.92, 0.5, 1.28, 2.36, 0.05),
            tall(-3.5, 1.0, 0.44, 1.28, 2.46, 0.05),
            tall(1.6, 1.0, 0.44, 1.28, 2.46, 0.05),
            tall(1.86, 0.97, 0.46, 1.28, 2.3, 0.05),
        ],
        vec![[-1.9, 0.45, 0.53]],
    );
    cab.lay(&mut m, |z, j| match j {
        0..=2 => OLD,
        3 => PALE,
        _ if (z * 1.1).rem_euclid(1.0) < 0.5 => PALE,
        _ => OLD,
    });
    cab.cap(&mut m, true, PALE);
    cab.cap(&mut m, false, OLD);
    let nose = Skin::new(vec![low(1.84, 0.86, 0.62, 1.2, 1.32), low(3.2, 0.62, 0.66, 1.06, 1.2), low(3.34, 0.54, 0.7, 0.98, 1.1)], Vec::new());
    nose.lay(&mut m, |_, _| OLD);
    nose.cap(&mut m, true, OLD);
    m.soften(0.76);
    let red = Look(0xb83a28, 150, 0, 0, PLAIN);
    // Wings over the front wheels.
    for s in [-1.0f32, 1.0] {
        for k in 0..6 {
            let p = |i: usize, x: f32| {
                let a = 0.12 + i as f32 / 6.0 * (PI - 0.2);
                v(s * x, 0.45 + 0.56 * a.sin(), 2.75 + 0.62 * a.cos())
            };
            let n = p(k, 0.0) + p(k + 1, 0.0) - v(0.0, 0.9, 5.5);
            face(&mut m, &[p(k, 0.6), p(k, 1.02), p(k + 1, 1.02), p(k + 1, 0.6)], n, red);
            face(&mut m, &[p(k, 1.02), p(k + 1, 1.02), p(k + 1, 1.02) - Vec3::Y * 0.08, p(k, 1.02) - Vec3::Y * 0.08], Vec3::X * s, red);
        }
    }
    row(&cab, &mut m, -3.3, 1.5, 6, [3.2, 3.85], GLASS);
    cab.pane(&mut m, [-3.45, 1.7], [2.25, 2.75], red);
    cab.pane(&mut m, [-3.45, 1.7], [1.62, 1.8], Look(0xe0b440, 150, 0, 0, PLAIN));
    cab.pane(&mut m, [-3.45, 1.7], [1.85, 1.98], Look(0x2f6f8c, 150, 0, 0, PLAIN));
    badge(&mut m, 1.866, true, [0.05, 0.84, 1.36, 2.1], GLASS);
    badge(&mut m, 1.866, true, [-0.7, 0.7, 2.14, 2.28], Look(0xe0b440, 150, 0, 20, PLAIN));
    badge(&mut m, 3.346, true, [-0.4, 0.4, 0.74, 1.04], GRILLE);
    round_eyes(&mut m, 0.72, 0.98, 3.22, 0.13);
    badge(&mut m, -3.606, false, [0.14, 0.74, 1.4, 2.0], GLASS);
    badge(&mut m, -3.606, false, [0.76, 0.88, 0.7, 0.95], TAIL);
    block(&mut m, [0.0, 0.56, 3.46], [1.86, 0.17, 0.1], 0.03, CHROME);
    block(&mut m, [0.0, 0.56, -3.68], [1.9, 0.17, 0.1], 0.03, CHROME);
    luggage(&mut m, 2.48, -3.3, 1.3, 0.76);
    m.small();
    for x in [-0.5f32, 0.0, 0.5] {
        rod(&mut m, v(x, 2.36, 1.88), v(x, 2.36, 1.93), 0.05, 0.05, 6, WINK);
    }
    // The ladder up to the rack.
    for x in [0.34f32, 0.72] {
        rod(&mut m, v(x, 0.7, -3.7), v(x, 2.6, -3.68), 0.02, 0.02, 4, CHROME);
    }
    for i in 0..6 {
        rod(&mut m, v(0.34, 0.8 + i as f32 * 0.32, -3.7), v(0.72, 0.8 + i as f32 * 0.32, -3.7), 0.016, 0.016, 4, CHROME);
    }
    mirrors(&mut m, 1.0, 1.7, 1.94, 0.28, CHROME);
    on_wheels(m, 0.86, 2.75, &[-1.9], [0.45, 0.45], 0.24, 3)
}

/// The cab of a lorry with a flat face, its back at `z`.
fn cab(m: &mut Mesh, z: f32, p: Look) {
    let ribs = vec![tall(z, 1.0, 0.58, 1.42, 2.34, 0.06), tall(z + 0.06, 1.03, 0.54, 1.42, 2.42, 0.06), tall(z + 1.0, 1.03, 0.52, 1.42, 2.4, 0.06), tall(z + 1.3, 1.02, 0.52, 1.38, 2.2, 0.08), tall(z + 1.46, 0.96, 0.56, 1.3, 1.5, 0.05)];
    let k = Skin::new(ribs, vec![[z + 0.72, 0.46, 0.55]]);
    k.lay(m, |_, _| p);
    k.cap(m, true, p);
    k.cap(m, false, p);
    let f = z + 1.465;
    k.patch(m, 0.0, [[f - 0.04, 4.3], [f - 0.17, 4.3], [f - 0.17, 7.0], [f - 0.04, 7.0]], 0.012, GLASS);
    k.patch(m, 0.0, [[z + 0.3, 3.2], [z + 1.28, 3.2], [z + 1.2, 3.86], [z + 0.3, 3.86]], 0.007, GLASS);
    badge(m, f, true, [-0.62, 0.62, 0.92, 1.24], GRILLE);
    badge(m, f, true, [0.66, 0.9, 0.74, 0.92], EYE);
    block(m, [0.0, 0.62, f + 0.02], [1.98, 0.22, 0.14], 0.04, DARK);
    badge(m, f + 0.095, true, [-0.24, 0.24, 0.57, 0.68], PLATE);
    k.seam(m, z + 0.24, [0.4, 3.9]);
    k.seam(m, z + 1.26, [0.4, 3.1]);
    for s in [-1.0f32, 1.0] {
        rod(m, v(s * 1.0, 2.1, f - 0.2), v(s * 1.18, 2.05, f - 0.06), 0.02, 0.02, 4, DARK);
        block(m, [s * 1.18, 1.82, f - 0.06], [0.16, 0.44, 0.08], 0.03, DARK);
        bx(m, [s * 0.98, 0.74, z + 1.1], [0.1, 0.05, 0.36], IRON);
    }
}

/// The frame of a lorry from `a` to `b` with its tanks and guards.
fn frame(m: &mut Mesh, a: f32, b: f32, axles: &[f32]) {
    for s in [-1.0f32, 1.0] {
        bx(m, [s * 0.38, 0.72, (a + b) * 0.5], [0.09, 0.2, b - a], IRON);
        for z in axles {
            // A guard over each wheel, and the flap behind it.
            bx(m, [s * 0.86, 0.96, *z], [0.34, 0.03, 0.9], DARK);
            bx(m, [s * 0.86, 0.62, z - 0.5], [0.34, 0.5, 0.02], DARK);
        }
    }
    let last = axles.iter().fold(9.0f32, |a, b| a.min(*b));
    let first = axles.iter().fold(-9.0f32, |a, b| a.max(*b));
    if b - first > 1.6 {
        rod(m, v(0.86, 0.66, first + 0.7), v(0.86, 0.66, first + 1.5), 0.23, 0.23, 12, CHROME);
        block(m, [-0.86, 0.66, first + 1.0], [0.4, 0.4, 0.5], 0.03, DARK);
    }
    bx(m, [0.0, 0.6, a.min(last - 0.7) + 0.05], [1.9, 0.12, 0.08], TRIM);
    for s in [-1.0f32, 1.0] {
        bx(m, [s * 0.78, 0.76, a - 0.01], [0.3, 0.13, 0.05], TAIL);
    }
}

/// A lorry for all goods: under canvas, a tank for milk or fuel, stakes, the
/// plough, or trunks of timber.
fn lorry(load: u32) -> Rig {
    let mut m = Mesh::default();
    cab(&mut m, 1.86, if load == 3 { Look(0xd8761c, 110, 10, 0, SATIN) } else { PAINT });
    m.soften(0.76);
    let axles = [-1.45, -2.4];
    frame(&mut m, -3.3, 1.86, &axles);
    match load {
        0 => {
            bx(&mut m, [0.0, 1.03, -0.78], [2.1, 0.12, 5.0], PLANK);
            for s in [-1.0f32, 1.0] {
                for k in 0..4 {
                    block(&mut m, [s * 1.05, 1.3, -2.66 + k as f32 * 1.25], [0.05, 0.44, 1.2], 0.01, PAINT_LOW);
                }
            }
            block(&mut m, [0.0, 1.3, -3.27], [2.1, 0.44, 0.05], 0.01, PAINT_LOW);
            // The tilt, drawn tight over its hoops.
            let ribs = (0..=16)
                .map(|k| {
                    let z = -3.24 + k as f32 * 0.306;
                    let d = if k % 4 == 0 { 0.0 } else { 0.035 };
                    (z, vec![[1.07 - d, 1.38], [1.05 - d * 1.4, 2.1], [0.98 - d, 2.42 - d], [0.72, 2.6 - d * 1.3], [0.0, 2.68 - d * 1.6]])
                })
                .collect();
            let k = Skin::new(ribs, Vec::new());
            let mut t = Mesh::default();
            k.lay(&mut t, |_, _| CANVAS);
            k.cap(&mut t, true, CANVAS);
            t.soften(0.6);
            m.put(t, Quat::IDENTITY, Vec3::ZERO);
            badge(&mut m, -3.245, false, [-1.02, 1.02, 1.42, 2.4], Look(0x5a553f, 240, 0, 0, CLOTH));
            m.small();
            for k in 0..14 {
                for s in [-1.0f32, 1.0] {
                    bx(&mut m, [s * 1.075, 1.42, -3.1 + k as f32 * 0.36], [0.02, 0.12, 0.015], TRIM);
                }
            }
        }
        1 => {
            let e = |z: f32, k: f32| {
                let p = |a: f32| [0.98 * k * a.sin(), 1.72 - 0.72 * k * a.cos()];
                (z, (0..=9).map(|i| p(i as f32 / 9.0 * PI)).collect())
            };
            let tank = Skin::new(vec![e(-3.34, 0.55), e(-3.28, 0.88), e(-3.16, 1.0), e(1.5, 1.0), e(1.62, 0.88), e(1.68, 0.55)], Vec::new());
            let steel = Look(0xc2c6c8, 84, 170, 0, PLAIN);
            let mut t = Mesh::default();
            tank.lay(&mut t, |_, _| steel);
            tank.cap(&mut t, true, steel);
            tank.cap(&mut t, false, steel);
            t.soften(0.7);
            m.put(t, Quat::IDENTITY, Vec3::ZERO);
            for z in [-2.3f32, -0.8, 0.7] {
                rod(&mut m, v(0.0, 2.4, z), v(0.0, 2.54, z), 0.24, 0.22, 12, CHROME);
            }
            tank.pane(&mut m, [-3.1, 1.46], [4.4, 4.9], PAINT);
            m.small();
            for z in [-3.1f32, -1.55, -0.02, 1.46] {
                tank.pane(&mut m, [z - 0.03, z + 0.03], [0.0, 9.0], TRIM);
            }
            bx(&mut m, [0.32, 2.47, -0.8], [0.3, 0.03, 4.2], GRILLE);
            for x in [0.3f32, 0.62] {
                rod(&mut m, v(x, 0.8, -3.42), v(x, 2.4, -3.36), 0.02, 0.02, 4, CHROME);
            }
            for i in 0..6 {
                rod(&mut m, v(0.3, 0.9 + i as f32 * 0.27, -3.42), v(0.62, 0.9 + i as f32 * 0.27, -3.42), 0.016, 0.016, 4, CHROME);
            }
            block(&mut m, [0.0, 0.88, -3.42], [0.7, 0.3, 0.2], 0.03, CHROME);
        }
        2 => {
            for s in [-1.0f32, 1.0] {
                for z in [-3.0f32, -1.6, -0.2, 1.2] {
                    bx(&mut m, [s * 0.98, 1.5, z], [0.08, 1.3, 0.1], IRON);
                }
            }
            let bark = [0x5d4a38, 0x6b5540, 0x54432f];
            let mut n = 0;
            for (y, xs) in [(1.06f32, &[-0.68f32, -0.23, 0.23, 0.68][..]), (1.45, &[-0.45, 0.02, 0.48]), (1.84, &[-0.24, 0.26])] {
                for x in xs {
                    let (a, b) = (-3.5 - 0.12 * (n % 3) as f32, 1.5 + 0.1 * (n % 2) as f32);
                    rod(&mut m, v(*x, y, a), v(*x, y, b), 0.23, 0.19, 9, Look(bark[n % 3], 240, 0, 0, WOOD));
                    rod(&mut m, v(*x, y, a - 0.006), v(*x, y, a), 0.2, 0.2, 9, Look(0xc8a878, 230, 0, 0, WOOD));
                    n += 1;
                }
            }
            m.small();
        }
        _ => {
            // A hopper of grit behind, the blade before, and a lamp that all can see.
            let orange = Look(0xd8761c, 130, 10, 0, SATIN);
            for s in [-1.0f32, 1.0] {
                face(&mut m, &[v(s * 0.5, 0.9, -3.0), v(s * 1.02, 2.0, -3.2), v(s * 1.02, 2.0, 1.4), v(s * 0.5, 0.9, 1.1)], v(s, 0.0, 0.0), orange);
                face(&mut m, &[v(s * 0.5, 0.92, -3.0), v(s * 1.0, 2.0, -3.2), v(s * 1.0, 2.0, 1.4), v(s * 0.5, 0.92, 1.1)], v(-s, 0.4, 0.0), orange);
                for z in [-2.6f32, -1.2, 0.2] {
                    bx(&mut m, [s * 0.86, 1.4, z], [0.06, 1.1, 0.08], orange);
                }
            }
            for (z, n) in [(-3.1f32, -1.0f32), (1.25, 1.0)] {
                face(&mut m, &[v(-0.5, 0.9, z - n * 0.1), v(0.5, 0.9, z - n * 0.1), v(1.02, 2.0, z + n * 0.12), v(-1.02, 2.0, z + n * 0.12)], v(0.0, 0.0, n), orange);
            }
            face(&mut m, &[v(-0.98, 1.86, -3.15), v(0.98, 1.86, -3.15), v(0.98, 1.86, 1.35), v(-0.98, 1.86, 1.35)], Vec3::Y, Look(0x9a8f80, 250, 0, 0, PLAIN));
            rod(&mut m, v(0.0, 0.72, -3.52), v(0.0, 0.78, -3.52), 0.4, 0.4, 14, IRON);
            for k in 0..5 {
                let p = |i: usize, x: f32| {
                    let t = i as f32 / 5.0;
                    v(x, 0.07 + 0.95 * t, 3.86 + x * 0.34 + 0.3 * (2.0 * t - 0.9).powi(2))
                };
                let q = [p(k, -1.35), p(k, 1.35), p(k + 1, 1.35), p(k + 1, -1.35)];
                face(&mut m, &q, v(0.0, 0.3, 1.0), Look(0xe0b020, 120, 40, 0, SATIN));
                face(&mut m, &q.map(|p| p - v(0.0, 0.0, 0.05)), v(0.0, -0.3, -1.0), TRIM);
            }
            for s in [-1.0f32, 1.0] {
                rod(&mut m, v(s * 0.5, 0.6, 3.3), v(s * 0.7, 0.4, 3.86 + s * 0.24), 0.05, 0.05, 6, IRON);
            }
            bx(&mut m, [0.0, 2.52, 2.5], [0.9, 0.12, 0.22], Look(0xf08a1c, 60, 0, 130, PLAIN));
            m.small();
            for k in 0..6 {
                face(&mut m, &[v(-1.0 + k as f32 * 0.36, 1.0, -3.24), v(-0.82 + k as f32 * 0.36, 1.0, -3.24), v(-0.72 + k as f32 * 0.36, 1.24, -3.24), v(-0.9 + k as f32 * 0.36, 1.24, -3.24)], -Vec3::Z, if k % 2 == 0 { PALE } else { TAIL });
            }
        }
    }
    on_wheels(m, 0.88, 2.58, &axles, [0.46, 0.46], 0.28, 1)
}

/// An old bonneted lorry with high painted sides, everything a family owns on it.
fn carrier() -> Rig {
    let mut m = Mesh::default();
    let nose = Skin::new(vec![low(1.7, 0.8, 0.66, 1.26, 1.36), low(2.95, 0.6, 0.7, 1.12, 1.24), low(3.05, 0.52, 0.76, 1.04, 1.14)], Vec::new());
    nose.lay(&mut m, |_, _| OLD);
    nose.cap(&mut m, true, OLD);
    let k = Skin::new(vec![tall(0.55, 0.92, 0.64, 1.36, 2.26, 0.1), tall(1.45, 0.92, 0.64, 1.36, 2.28, 0.1), tall(1.74, 0.88, 0.66, 1.34, 1.5, 0.05)], Vec::new());
    k.lay(&mut m, |_, _| OLD);
    k.cap(&mut m, true, OLD);
    k.cap(&mut m, false, OLD);
    m.soften(0.76);
    k.patch(&mut m, 0.0, [[1.71, 4.2], [1.48, 4.3], [1.48, 7.0], [1.71, 7.0]], 0.008, GLASS);
    k.patch(&mut m, 0.0, [[0.72, 3.2], [1.55, 3.2], [1.42, 3.85], [0.72, 3.85]], 0.007, GLASS);
    for s in [-1.0f32, 1.0] {
        for i in 0..6 {
            let p = |i: usize, x: f32| {
                let a = 0.1 + i as f32 / 6.0 * (PI - 0.1);
                v(s * x, 0.46 + 0.56 * a.sin(), 2.4 + 0.62 * a.cos())
            };
            let n = p(i, 0.0) + p(i + 1, 0.0) - v(0.0, 0.92, 4.8);
            face(&mut m, &[p(i, 0.55), p(i, 1.02), p(i + 1, 1.02), p(i + 1, 0.55)], n, OLD_LOW);
        }
        bx(&mut m, [s * 0.86, 0.62, 1.2], [0.3, 0.05, 1.0], IRON);
    }
    round_eyes(&mut m, 0.72, 1.08, 2.9, 0.12);
    badge(&mut m, 3.056, true, [-0.38, 0.38, 0.8, 1.08], GRILLE);
    block(&mut m, [0.0, 0.62, 3.14], [1.9, 0.18, 0.1], 0.03, CHROME);
    frame(&mut m, -3.1, 1.7, &[-1.7]);
    // Boards in bands of colour, and a painted prow over the cab.
    let bands = [0x2f6f6a, 0xc8a03c, 0x9a3626, 0xd8d0b8, 0x2c5a80];
    bx(&mut m, [0.0, 1.06, -1.3], [2.1, 0.12, 3.6], PLANK);
    for (i, c) in bands.into_iter().enumerate() {
        let y = 1.26 + i as f32 * 0.26;
        for s in [-1.0f32, 1.0] {
            bx(&mut m, [s * 1.04, y, -1.3], [0.06, 0.24, 3.6], Look(c, 200, 0, 0, WOOD));
        }
        bx(&mut m, [0.0, y, -3.1], [2.1, 0.24, 0.06], Look(c, 200, 0, 0, WOOD));
        bx(&mut m, [0.0, y, 0.48], [2.1, 0.24, 0.06], Look(c, 200, 0, 0, WOOD));
    }
    for z in [-2.9f32, -1.9, -0.8, 0.3] {
        for s in [-1.0f32, 1.0] {
            bx(&mut m, [s * 1.09, 1.76, z], [0.05, 1.4, 0.09], Look(0xe4d8b0, 200, 0, 0, WOOD));
        }
    }
    for (n, l) in [(1.0f32, Look(0xc8a03c, 180, 0, 0, PLAIN)), (-1.0, PLANK)] {
        let z = 0.56 + n * 0.02;
        face(&mut m, &[v(-1.06, 2.3, z), v(1.06, 2.3, z), v(0.8, 2.86, z + 0.2), v(-0.8, 2.86, z + 0.2)], v(0.0, -0.2 * n, n), l);
    }
    face(&mut m, &[v(-0.6, 2.46, 0.66), v(0.6, 2.46, 0.66), v(0.5, 2.72, 0.76), v(-0.5, 2.72, 0.76)], v(0.0, -0.2, 1.0), Look(0x9a3626, 180, 0, 0, PLAIN));
    for i in 0..7 {
        let r = crate::dressing::hash(i as f32, 3.0, 77);
        block(&mut m, [(i % 3) as f32 * 0.62 - 0.62, 2.5 + 0.16 * r, -2.7 + (i / 3) as f32 * 1.1 + 0.3 * r], [0.74, 0.5, 0.94], 0.17, Look([0xb8a47a, 0xa58d60, 0x8a5a42, 0x6a7a80][i % 4], 240, 0, 0, CLOTH));
    }
    bx(&mut m, [0.0, 2.24, -1.3], [2.0, 0.04, 3.5], CANVAS);
    m.small();
    mirrors(&mut m, 0.92, 1.66, 1.56, 0.26, CHROME);
    on_wheels(m, 0.84, 2.4, &[-1.7], [0.46, 0.46], 0.26, 3)
}

/// A motor rickshaw: one wheel before, a bench behind, a hood over all.
fn tuk() -> Rig {
    let mut m = Mesh::default();
    let hood = Look(0x24282a, 190, 0, 0, CLOTH);
    let k = Skin::new(
        vec![
            low(-1.32, 0.56, 0.34, 0.82, 0.86),
            low(-1.26, 0.62, 0.28, 0.9, 0.94),
            low(-0.35, 0.64, 0.24, 0.92, 0.96),
            low(-0.32, 0.64, 0.24, 0.4, 0.42),
            low(0.52, 0.6, 0.24, 0.4, 0.42),
            low(0.56, 0.6, 0.24, 0.92, 0.95),
            low(0.95, 0.44, 0.3, 0.88, 0.95),
            low(1.18, 0.24, 0.42, 0.82, 0.86),
            low(1.22, 0.16, 0.48, 0.76, 0.8),
        ],
        vec![[-0.82, 0.25, 0.3]],
    );
    k.lay(&mut m, |z, j| if j >= 3 && z > -0.33 && z < 0.54 { DARK } else { PAINT });
    k.cap(&mut m, true, PAINT);
    k.cap(&mut m, false, PAINT);
    // The hood over its hoops.
    let h = Skin::new(vec![(-1.28, vec![[0.6, 0.94], [0.6, 1.36], [0.46, 1.52], [0.0, 1.57]]), (-1.1, vec![[0.63, 0.94], [0.62, 1.44], [0.5, 1.62], [0.0, 1.68]]), (-0.42, vec![[0.63, 0.94], [0.62, 1.46], [0.5, 1.65], [0.0, 1.72]]), (-0.38, vec![[0.63, 1.44], [0.62, 1.48], [0.5, 1.65], [0.0, 1.72]]), (0.72, vec![[0.59, 1.44], [0.58, 1.48], [0.46, 1.62], [0.0, 1.68]]), (0.84, vec![[0.55, 1.42], [0.54, 1.45], [0.44, 1.54], [0.0, 1.58]])], Vec::new());
    h.lay(&mut m, |_, _| hood);
    h.cap(&mut m, false, hood);
    m.soften(0.72);
    face(&mut m, &[v(-0.5, 0.96, 0.74), v(0.5, 0.96, 0.74), v(0.5, 1.46, 0.62), v(-0.5, 1.46, 0.62)], v(0.0, 0.2, 1.0), GLASS);
    for s in [-1.0f32, 1.0] {
        rod(&mut m, v(s * 0.54, 0.94, 0.75), v(s * 0.55, 1.5, 0.62), 0.024, 0.024, 5, PAINT);
        rod(&mut m, v(s * 0.61, 0.4, -0.3), v(s * 0.6, 1.48, -0.38), 0.022, 0.022, 5, CHROME);
    }
    block(&mut m, [0.0, 0.62, -0.62], [1.08, 0.16, 0.44], 0.05, Look(0x6e2c24, 200, 0, 0, RUBBER));
    block(&mut m, [0.0, 0.92, -0.9], [1.08, 0.5, 0.12], 0.05, Look(0x6e2c24, 200, 0, 0, RUBBER));
    block(&mut m, [0.0, 0.58, 0.12], [0.46, 0.16, 0.36], 0.05, DARK);
    round_eyes(&mut m, 0.0, 0.72, 1.2, 0.085);
    badge(&mut m, -1.325, false, [0.36, 0.5, 0.5, 0.66], TAIL);
    m.small();
    k.pane(&mut m, [-1.2, -0.4], [2.2, 2.45], Look(0xe8c040, 150, 0, 0, PLAIN));
    badge(&mut m, -1.326, false, [-0.2, 0.2, 0.4, 0.5], PLATE);
    rod(&mut m, v(-0.3, 0.98, 0.52), v(0.3, 0.98, 0.52), 0.02, 0.02, 5, TRIM);
    rod(&mut m, v(0.0, 0.5, 0.66), v(0.0, 0.98, 0.52), 0.022, 0.022, 5, TRIM);
    mirrors(&mut m, 0.54, 1.02, 0.76, 0.1, DARK);
    let mut f = Mesh::default();
    f.put(wheel(0.25, 0.11, 3), Quat::IDENTITY, v(0.02, 0.0, 0.0));
    f.put(wheel(0.25, 0.11, 3), Quat::from_rotation_y(PI), v(-0.02, 0.0, 0.0));
    vec![("body", None, Vec3::ZERO, m), ("steer", None, v(0.0, 0.25, 1.02), f), ("roll", None, v(0.0, 0.25, -0.82), axle(0.54, 0.25, 0.13, 3))]
}

/// A small motorcycle; `crate_` for the one with a box behind.
fn moto() -> Rig {
    let mut m = Mesh::default();
    let tank = Skin::new(vec![(0.02, vec![[0.06, 0.66], [0.1, 0.74], [0.07, 0.82], [0.0, 0.84]]), (0.2, vec![[0.09, 0.66], [0.15, 0.78], [0.1, 0.9], [0.0, 0.92]]), (0.48, vec![[0.07, 0.7], [0.12, 0.82], [0.08, 0.92], [0.0, 0.94]]), (0.56, vec![[0.04, 0.76], [0.06, 0.82], [0.04, 0.88], [0.0, 0.89]])], Vec::new());
    tank.lay(&mut m, |_, _| PAINT);
    tank.cap(&mut m, true, PAINT);
    m.soften(0.6);
    block(&mut m, [0.0, 0.76, -0.24], [0.24, 0.1, 0.62], 0.04, DARK);
    block(&mut m, [0.0, 0.42, 0.18], [0.24, 0.32, 0.36], 0.05, IRON);
    rod(&mut m, v(0.0, 0.8, 0.5), v(0.0, 0.42, 0.1), 0.025, 0.025, 5, TRIM);
    for s in [-1.0f32, 1.0] {
        rod(&mut m, v(s * 0.08, 0.68, -0.5), v(s * 0.09, 0.28, -0.6), 0.02, 0.02, 5, CHROME);
        rod(&mut m, v(s * 0.09, 0.32, 0.0), v(s * 0.09, 0.28, -0.6), 0.02, 0.02, 5, TRIM);
        bx(&mut m, [s * 0.2, 0.3, 0.08], [0.18, 0.03, 0.05], TRIM);
    }
    rod(&mut m, v(0.13, 0.34, 0.24), v(0.14, 0.34, -0.72), 0.03, 0.045, 7, CHROME);
    bx(&mut m, [0.0, 0.6, -0.72], [0.14, 0.03, 0.36], PAINT);
    bx(&mut m, [0.0, 0.66, -0.88], [0.1, 0.06, 0.03], TAIL);
    let mut f = Mesh::default();
    f.put(wheel(0.3, 0.09, 0), Quat::IDENTITY, v(0.006, 0.0, 0.0));
    f.put(wheel(0.3, 0.09, 0), Quat::from_rotation_y(PI), v(-0.006, 0.0, 0.0));
    let mut b = Mesh::default();
    b.put(wheel(0.3, 0.1, 0), Quat::IDENTITY, v(0.006, 0.0, 0.0));
    b.put(wheel(0.3, 0.1, 0), Quat::from_rotation_y(PI), v(-0.006, 0.0, 0.0));
    let mut bars = Mesh::default();
    for s in [-1.0f32, 1.0] {
        rod(&mut bars, v(s * 0.08, 0.0, 0.0), v(s * 0.07, 0.56, -0.2), 0.022, 0.022, 5, CHROME);
        rod(&mut bars, v(0.0, 0.66, -0.2), v(s * 0.34, 0.72, -0.32), 0.016, 0.016, 5, TRIM);
        rod(&mut bars, v(s * 0.24, 0.72, -0.28), v(s * 0.28, 0.86, -0.28), 0.008, 0.008, 4, TRIM);
        bx(&mut bars, [s * 0.29, 0.88, -0.28], [0.1, 0.07, 0.02], DARK);
    }
    bx(&mut bars, [0.0, 0.32, 0.0], [0.12, 0.03, 0.4], PAINT);
    round_eyes(&mut bars, 0.0, 0.54, -0.1, 0.075);
    // Bars and fork turn with the wheel but do not roll.
    vec![("body", None, Vec3::ZERO, m), ("fork", None, v(0.0, 0.3, 0.72), bars), ("wheel", Some(1), v(0.0, 0.3, 0.72), f), ("roll", None, v(0.0, 0.3, -0.6), b)]
}

/// A tractor, and by `load` what its trailer carries: straw, cane, or crates.
fn tractor(load: u32) -> Rig {
    let mut m = Mesh::default();
    let k = Skin::new(vec![low(1.1, 0.4, 0.8, 1.22, 1.3), low(2.2, 0.36, 0.76, 1.16, 1.24), low(2.42, 0.32, 0.74, 1.08, 1.14), low(2.46, 0.27, 0.78, 1.02, 1.06)], Vec::new());
    k.lay(&mut m, |_, _| PAINT);
    k.cap(&mut m, true, DARK);
    m.soften(0.76);
    badge(&mut m, 2.466, true, [-0.2, 0.2, 0.8, 1.04], GRILLE);
    badge(&mut m, 2.468, true, [0.14, 0.24, 0.94, 1.04], EYE);
    block(&mut m, [0.0, 0.72, 1.3], [0.5, 0.36, 2.0], 0.06, IRON);
    // Cab: posts, glass, a roof with an overhang.
    block(&mut m, [0.0, 1.02, 0.55], [1.0, 0.4, 0.96], 0.05, PAINT_LOW);
    for (x, z) in [(0.5f32, 1.02f32), (0.52, 0.1)] {
        for s in [-1.0f32, 1.0] {
            rod(&mut m, v(s * x, 1.2, z), v(s * (x - 0.04), 2.06, z - 0.06), 0.03, 0.03, 4, DARK);
        }
    }
    for s in [-1.0f32, 1.0] {
        face(&mut m, &[v(s * 0.5, 1.22, 1.0), v(s * 0.51, 1.22, 0.1), v(s * 0.47, 2.06, 0.05), v(s * 0.46, 2.06, 0.94)], v(s, 0.0, 0.0), GLASS);
    }
    face(&mut m, &[v(-0.5, 1.28, 1.03), v(0.5, 1.28, 1.03), v(0.46, 2.06, 0.97), v(-0.46, 2.06, 0.97)], Vec3::Z, GLASS);
    face(&mut m, &[v(-0.5, 1.28, 0.08), v(0.5, 1.28, 0.08), v(0.46, 2.06, 0.02), v(-0.46, 2.06, 0.02)], -Vec3::Z, GLASS);
    block(&mut m, [0.0, 2.12, 0.5], [1.2, 0.13, 1.22], 0.05, PAINT);
    rod(&mut m, v(0.42, 1.2, 1.4), v(0.42, 2.0, 1.4), 0.04, 0.035, 7, TRIM);
    // Wings over the big wheels.
    for s in [-1.0f32, 1.0] {
        for i in 0..5 {
            let p = |i: usize, x: f32| {
                let a = 0.35 + i as f32 / 5.0 * 1.9;
                v(s * x, 0.72 + 0.82 * a.sin(), 0.42 + 0.82 * a.cos())
            };
            let n = p(i, 0.0) + p(i + 1, 0.0) - v(0.0, 1.44, 0.84);
            face(&mut m, &[p(i, 0.5), p(i, 1.02), p(i + 1, 1.02), p(i + 1, 0.5)], n, PAINT);
            face(&mut m, &[p(i, 0.5), p(i, 1.02), p(i + 1, 1.02), p(i + 1, 0.5)].map(|q| q - n.normalize() * 0.02), -n, DARK);
        }
        bx(&mut m, [s * 0.76, 1.42, -0.42], [0.14, 0.1, 0.04], TAIL);
    }
    bx(&mut m, [0.0, 0.6, -0.4], [0.12, 0.08, 0.7], IRON);
    bx(&mut m, [0.0, 2.24, 0.2], [0.12, 0.12, 0.12], Look(0xf08a1c, 60, 0, 110, PLAIN));
    // The trailer hangs on the hitch and follows.
    let mut t = Mesh::default();
    bx(&mut t, [0.0, 0.0, -0.55], [0.09, 0.09, 1.1], IRON);
    bx(&mut t, [0.0, 0.2, -2.35], [1.84, 0.1, 2.7], PLANK);
    bx(&mut t, [0.0, 0.08, -2.35], [0.8, 0.14, 2.7], IRON);
    match load {
        0 => {
            for (x, y, z) in [(-0.45f32, 0.6f32, -1.75f32), (0.45, 0.6, -1.75), (-0.45, 0.6, -2.9), (0.45, 0.6, -2.9), (0.0, 1.28, -2.3)] {
                let mut b = Mesh::default();
                rod(&mut b, v(-0.42, 0.0, 0.0), v(0.42, 0.0, 0.0), 0.42, 0.42, 14, Look(0xc6a868, 248, 0, 0, PLAIN));
                rod(&mut b, v(-0.425, 0.0, 0.0), v(0.425, 0.0, 0.0), 0.28, 0.28, 12, Look(0xa88a50, 248, 0, 0, PLAIN));
                b.soften(0.6);
                t.put(b, Quat::from_rotation_y(if x == 0.0 { FRAC_PI_2 } else { 0.0 }), v(x, y + 0.06, z));
            }
        }
        1 => {
            // Cane or bamboo, long and loose.
            for i in 0..34 {
                let h = |s: u32| crate::dressing::hash(i as f32, s as f32, 91) - 0.5;
                let (x, y) = (h(1) * 1.5, 0.34 + 0.62 * (h(2) + 0.5) * (1.0 - h(1).abs()));
                rod(&mut t, v(x + h(3) * 0.2, y, -1.1 + h(4) * 0.4), v(x, y + h(5) * 0.14, -3.9 + h(6) * 0.5), 0.07, 0.05, 4, Look([0x8a9444, 0xa09a4e, 0x747e3a][i % 3], 235, 0, 0, PLAIN));
            }
            for s in [-1.0f32, 1.0] {
                for z in [-1.2f32, -2.35, -3.5] {
                    bx(&mut t, [s * 0.9, 0.62, z], [0.07, 0.9, 0.07], PLANK);
                }
            }
        }
        _ => {
            for s in [-1.0f32, 1.0] {
                bx(&mut t, [s * 0.9, 0.44, -2.35], [0.05, 0.42, 2.7], PAINT_LOW);
            }
            for z in [-1.02f32, -3.68] {
                bx(&mut t, [0.0, 0.44, z], [1.84, 0.42, 0.05], PAINT_LOW);
            }
            for i in 0..12 {
                let (x, z) = ((i % 3) as f32 * 0.56 - 0.56, -1.35 - (i / 3) as f32 * 0.64);
                block(&mut t, [x, 0.5, z], [0.52, 0.5, 0.58], 0.02, Look(0xa88a5a, 230, 0, 0, WOOD));
                block(&mut t, [x, 0.77, z], [0.44, 0.1, 0.5], 0.04, Look([0xb0402c, 0xc8923a, 0x7a9440][(i * 5 / 3) % 3], 200, 0, 0, PLAIN));
            }
        }
    }
    t.small();
    bx(&mut t, [0.0, 0.1, -3.72], [1.5, 0.12, 0.03], TAIL);
    let mut l = Mesh::default();
    l.put(wheel(0.42, 0.2, 2), Quat::from_rotation_y(PI), Vec3::ZERO);
    vec![
        ("body", None, Vec3::ZERO, m),
        ("steerL", None, v(-0.56, 0.42, 2.0), l),
        ("steerR", None, v(0.56, 0.42, 2.0), wheel(0.42, 0.2, 2)),
        ("rollB", None, v(0.0, 0.72, 0.42), axle(0.76, 0.72, 0.38, 2)),
        ("trailer", None, v(0.0, 0.62, -0.72), t),
        ("rollT", Some(4), v(0.0, 0.38, -3.35), axle(0.78, 0.38, 0.22, 1)),
    ]
}

/* ---------- What a base keeps for itself, in its owner's paint ---------- */

const ARMY: Look = Look(COAT | 0xffffff, 175, 0, 0, PLAIN);

/// A fuel lorry of an air base, short, with a reel at its back.
fn bowser() -> Rig {
    let mut m = Mesh::default();
    cab(&mut m, 0.86, ARMY);
    m.soften(0.76);
    frame(&mut m, -2.5, 0.86, &[-1.5]);
    let e = |z: f32, k: f32| {
        let p = |a: f32| [0.96 * k * a.sin(), 1.6 - 0.62 * k * a.cos()];
        (z, (0..=9).map(|i| p(i as f32 / 9.0 * PI)).collect())
    };
    let tank = Skin::new(vec![e(-1.95, 0.7), e(-1.86, 1.0), e(0.62, 1.0), e(0.7, 0.75)], Vec::new());
    let mut t = Mesh::default();
    tank.lay(&mut t, |_, _| ARMY);
    tank.cap(&mut t, true, ARMY);
    tank.cap(&mut t, false, ARMY);
    t.soften(0.7);
    m.put(t, Quat::IDENTITY, Vec3::ZERO);
    // Pump cupboard, reel and hose, and what warns of fire.
    block(&mut m, [0.0, 1.22, -2.22], [1.8, 0.95, 0.46], 0.03, ARMY);
    badge(&mut m, -2.455, false, [-0.8, 0.8, 0.82, 1.6], PIT);
    rod(&mut m, v(-0.5, 1.22, -2.36), v(0.5, 1.22, -2.36), 0.3, 0.3, 14, Look(0x1b1c1d, 220, 0, 0, RUBBER));
    for s in [-1.0f32, 1.0] {
        rod(&mut m, v(s * 0.5, 1.22, -2.36), v(s * 0.54, 1.22, -2.36), 0.37, 0.37, 14, Look(0xa83020, 150, 30, 0, PLAIN));
    }
    tank.pane(&mut m, [-1.5, 0.3], [4.3, 4.75], Look(0xd8a81c, 150, 0, 0, PLAIN));
    m.small();
    for z in [-1.4f32, 0.0] {
        rod(&mut m, v(0.0, 2.2, z), v(0.0, 2.3, z), 0.2, 0.18, 10, IRON);
    }
    for (x, y) in [(0.99f32, 1.9f32), (-0.99, 1.9)] {
        rod(&mut m, v(x * 0.94, y - 0.42, 0.42), v(x * 0.94, y - 0.02, 0.42), 0.07, 0.07, 8, Look(0xb02818, 100, 30, 0, PLAIN));
    }
    bx(&mut m, [0.0, 2.5, 1.5], [0.12, 0.13, 0.12], Look(0xf08a1c, 60, 0, 130, PLAIN));
    on_wheels(m, 0.88, 1.58, &[-1.5], [0.46, 0.46], 0.28, 1)
}

/// The low tug that draws aircraft and trolleys, two trolleys of bombs or crates behind.
fn tug() -> Rig {
    let mut m = Mesh::default();
    let k = Skin::new(vec![low(-1.2, 0.72, 0.3, 0.72, 0.74), low(-1.12, 0.78, 0.24, 0.78, 0.8), low(-0.2, 0.78, 0.22, 0.78, 0.8), low(-0.17, 0.78, 0.22, 0.44, 0.45), low(0.38, 0.78, 0.22, 0.44, 0.45), low(0.42, 0.78, 0.22, 0.84, 0.88), low(1.1, 0.76, 0.24, 0.78, 0.82), low(1.22, 0.68, 0.3, 0.7, 0.73)], vec![[0.78, 0.3, 0.34], [-0.72, 0.3, 0.34]]);
    k.lay(&mut m, |z, j| if j >= 3 && z > -0.2 && z < 0.4 { DARK } else { ARMY });
    k.cap(&mut m, true, ARMY);
    k.cap(&mut m, false, ARMY);
    m.soften(0.76);
    for x in [-0.36f32, 0.36] {
        block(&mut m, [x, 0.62, -0.06], [0.44, 0.14, 0.42], 0.04, DARK);
        block(&mut m, [x, 0.88, -0.28], [0.44, 0.46, 0.1], 0.04, DARK);
    }
    badge(&mut m, 1.226, true, [0.42, 0.62, 0.5, 0.64], EYE);
    badge(&mut m, 1.226, true, [-0.34, 0.34, 0.4, 0.66], GRILLE);
    badge(&mut m, -1.206, false, [0.5, 0.66, 0.5, 0.6], TAIL);
    for z in [1.27f32, -1.25] {
        for i in 0..8 {
            bx(&mut m, [i as f32 * 0.18 - 0.63, 0.36, z], [0.18, 0.13, 0.07], if i % 2 == 0 { Look(0xd8a81c, 150, 0, 0, PLAIN) } else { TRIM });
        }
    }
    m.small();
    rod(&mut m, v(-0.36, 0.86, 0.44), v(-0.36, 1.0, 0.3), 0.02, 0.02, 5, TRIM);
    rod(&mut m, v(-0.36, 1.0, 0.31), v(-0.36, 1.01, 0.29), 0.17, 0.17, 12, DARK);
    rod(&mut m, v(0.66, 0.8, -0.9), v(0.66, 1.7, -0.9), 0.02, 0.02, 5, TRIM);
    bx(&mut m, [0.66, 1.74, -0.9], [0.11, 0.13, 0.11], Look(0xf08a1c, 60, 0, 130, PLAIN));
    on_wheels(m, 0.68, 0.78, &[-0.72], [0.3, 0.3], 0.2, 1)
}

/// The utility cart with a bed that every army has.
fn cart() -> Rig {
    let mut m = Mesh::default();
    let k = Skin::new(vec![low(-0.3, 0.6, 0.34, 0.5, 0.52), low(0.42, 0.62, 0.34, 0.5, 0.52), low(0.46, 0.62, 0.36, 0.86, 0.9), low(1.05, 0.58, 0.42, 0.78, 0.84), low(1.3, 0.48, 0.48, 0.68, 0.72), low(1.36, 0.4, 0.52, 0.62, 0.65)], Vec::new());
    k.lay(&mut m, |z, j| if j >= 3 && z < 0.44 { DARK } else { ARMY });
    k.cap(&mut m, true, ARMY);
    m.soften(0.76);
    // Guards over the wheels.
    for s in [-1.0f32, 1.0] {
        for (z, r) in [(0.98f32, 0.44f32), (-0.98, 0.44)] {
            for i in 0..5 {
                let p = |i: usize, x: f32| {
                    let a = 0.25 + i as f32 / 5.0 * (PI - 0.5);
                    v(s * x, 0.34 + r * a.sin(), z + r * a.cos())
                };
                let n = p(i, 0.0) + p(i + 1, 0.0) - v(0.0, 0.68, z * 2.0);
                face(&mut m, &[p(i, 0.46), p(i, 0.78), p(i + 1, 0.78), p(i + 1, 0.46)], n, if z > 0.0 { ARMY } else { DARK });
            }
        }
        rod(&mut m, v(s * 0.56, 0.86, 0.66), v(s * 0.54, 1.72, 0.34), 0.026, 0.026, 6, TRIM);
        rod(&mut m, v(s * 0.54, 1.72, 0.34), v(s * 0.54, 1.72, -0.34), 0.026, 0.026, 6, TRIM);
        rod(&mut m, v(s * 0.54, 1.72, -0.34), v(s * 0.58, 0.6, -0.38), 0.026, 0.026, 6, TRIM);
        block(&mut m, [s * 0.29, 0.66, -0.02], [0.44, 0.14, 0.44], 0.05, DARK);
        block(&mut m, [s * 0.29, 0.92, -0.27], [0.44, 0.44, 0.1], 0.04, DARK);
        bx(&mut m, [s * 0.66, 0.88, -1.02], [0.04, 0.28, 1.24], ARMY);
    }
    block(&mut m, [0.0, 1.76, 0.0], [1.2, 0.06, 0.8], 0.025, ARMY);
    bx(&mut m, [0.0, 0.72, -1.02], [1.34, 0.07, 1.28], TRIM);
    bx(&mut m, [0.0, 0.88, -1.64], [1.34, 0.28, 0.04], ARMY);
    badge(&mut m, 1.364, true, [0.22, 0.37, 0.54, 0.63], EYE);
    badge(&mut m, -1.664, false, [0.52, 0.64, 0.8, 0.92], TAIL);
    block(&mut m, [0.28, 0.96, -1.22], [0.56, 0.42, 0.5], 0.02, PLANK);
    for i in 0..2 {
        block(&mut m, [-0.48 + i as f32 * 0.24, 0.98, -1.4], [0.19, 0.44, 0.32], 0.04, Look(0x4e5a38, 150, 20, 0, PLAIN));
    }
    m.small();
    rod(&mut m, v(-0.29, 0.84, 0.44), v(-0.29, 1.02, 0.26), 0.02, 0.02, 5, TRIM);
    rod(&mut m, v(-0.29, 1.02, 0.27), v(-0.29, 1.03, 0.25), 0.16, 0.16, 12, DARK);
    for i in 0..3 {
        rod(&mut m, v(-0.35, 0.78 + i as f32 * 0.05, -0.72), v(-0.35, 0.82 + i as f32 * 0.05, -0.72), 0.24, 0.24, 12, Look(0xa04a26, 200, 0, 0, RUBBER));
    }
    on_wheels(m, 0.62, 0.98, &[-0.98], [0.34, 0.34], 0.24, 1)
}

/// A forklift; its fork is a part that goes up and down with its load.
fn forklift() -> Rig {
    let mut m = Mesh::default();
    let yellow = Look(0xdc9f1e, 100, 20, 0, SATIN);
    let k = Skin::new(vec![low(-1.18, 0.4, 0.36, 0.84, 0.9), low(-1.1, 0.5, 0.3, 0.92, 0.98), low(-0.4, 0.54, 0.28, 0.98, 1.04), low(-0.37, 0.54, 0.28, 0.46, 0.48), low(0.32, 0.54, 0.28, 0.46, 0.48), low(0.36, 0.54, 0.28, 0.8, 0.84), low(0.62, 0.5, 0.3, 0.72, 0.76)], vec![[0.42, 0.32, 0.36], [-0.78, 0.27, 0.3]]);
    k.lay(&mut m, |z, j| if j >= 3 && z > -0.4 && z < 0.34 || z < -0.85 { DARK } else { yellow });
    k.cap(&mut m, true, DARK);
    k.cap(&mut m, false, DARK);
    m.soften(0.72);
    block(&mut m, [0.0, 0.62, -0.14], [0.46, 0.18, 0.44], 0.06, DARK);
    block(&mut m, [0.0, 0.98, -0.4], [0.44, 0.44, 0.1], 0.04, DARK);
    for s in [-1.0f32, 1.0] {
        // The cage over the driver, and the mast.
        rod(&mut m, v(s * 0.46, 0.8, 0.46), v(s * 0.42, 2.02, 0.2), 0.03, 0.03, 5, TRIM);
        rod(&mut m, v(s * 0.46, 0.96, -0.86), v(s * 0.42, 2.02, -0.62), 0.03, 0.03, 5, TRIM);
        rod(&mut m, v(s * 0.42, 2.02, 0.2), v(s * 0.42, 2.02, -0.62), 0.03, 0.03, 5, TRIM);
        bx(&mut m, [s * 0.33, 1.2, 0.76], [0.09, 2.2, 0.11], IRON);
        rod(&mut m, v(s * 0.2, 0.5, 0.74), v(s * 0.2, 2.1, 0.74), 0.035, 0.035, 7, CHROME);
        bx(&mut m, [s * 0.34, 1.98, 0.27], [0.1, 0.08, 0.07], EYE);
        bx(&mut m, [s * 0.42, 0.86, -1.13], [0.1, 0.1, 0.05], TAIL);
    }
    for y in [0.3f32, 1.25, 2.26] {
        bx(&mut m, [0.0, y, 0.76], [0.74, 0.09, 0.07], IRON);
    }
    for i in 0..5 {
        bx(&mut m, [0.0, 2.04, -0.56 + i as f32 * 0.18], [0.84, 0.03, 0.05], TRIM);
    }
    bx(&mut m, [0.0, 2.13, -0.58], [0.11, 0.14, 0.11], Look(0xf08a1c, 60, 0, 130, PLAIN));
    // The gas bottle on its back.
    rod(&mut m, v(-0.3, 1.14, -0.86), v(0.3, 1.14, -0.86), 0.14, 0.14, 12, CHROME);
    m.small();
    rod(&mut m, v(0.0, 0.8, 0.42), v(0.0, 1.0, 0.24), 0.02, 0.02, 5, TRIM);
    rod(&mut m, v(0.0, 1.0, 0.25), v(0.0, 1.012, 0.235), 0.15, 0.15, 12, DARK);
    let mut f = Mesh::default();
    for s in [-1.0f32, 1.0] {
        bx(&mut f, [s * 0.24, 0.02, 0.56], [0.12, 0.045, 1.06], CHROME);
        bx(&mut f, [s * 0.24, 0.32, 0.06], [0.12, 0.62, 0.05], IRON);
    }
    for y in [0.16f32, 0.56] {
        bx(&mut f, [0.0, y, 0.03], [0.96, 0.08, 0.05], IRON);
    }
    for i in 0..5 {
        bx(&mut f, [i as f32 * 0.22 - 0.44, 0.82, 0.03], [0.03, 0.5, 0.03], IRON);
    }
    let mut load = Mesh::default();
    for x in [-0.44f32, 0.0, 0.44] {
        bx(&mut load, [x, 0.06, 0.0], [0.1, 0.08, 0.96], PLANK);
    }
    for i in 0..5 {
        bx(&mut load, [0.0, 0.12, i as f32 * 0.22 - 0.44], [1.08, 0.025, 0.16], PLANK);
    }
    block(&mut load, [-0.25, 0.4, 0.0], [0.52, 0.52, 0.9], 0.015, Look(0x687044, 220, 0, 0, WOOD));
    block(&mut load, [0.29, 0.32, 0.0], [0.48, 0.36, 0.84], 0.015, Look(0x7f6f4a, 220, 0, 0, WOOD));
    block(&mut load, [0.28, 0.6, -0.1], [0.44, 0.2, 0.5], 0.015, Look(0x687044, 220, 0, 0, WOOD));
    let mut l = Mesh::default();
    l.put(wheel(0.27, 0.18, 1), Quat::from_rotation_y(PI), Vec3::ZERO);
    // It steers with the wheels behind.
    vec![
        ("body", None, Vec3::ZERO, m),
        ("rollF", None, v(0.0, 0.32, 0.42), axle(0.44, 0.32, 0.2, 1)),
        ("backL", None, v(-0.43, 0.27, -0.78), l),
        ("backR", None, v(0.43, 0.27, -0.78), wheel(0.27, 0.18, 1)),
        ("fork", None, v(0.0, 0.1, 0.8), f),
        ("load", Some(4), v(0.0, 0.14, 1.36), load),
    ]
}

/// The three-wheeled cargo motorcycle that carries everything from Pyongyang
/// to the Gulf.
fn trike() -> Rig {
    let mut m = Mesh::default();
    let tank = Skin::new(vec![(0.24, vec![[0.08, 0.72], [0.12, 0.8], [0.08, 0.9], [0.0, 0.92]]), (0.42, vec![[0.11, 0.72], [0.18, 0.86], [0.12, 0.98], [0.0, 1.0]]), (0.8, vec![[0.09, 0.78], [0.14, 0.9], [0.09, 1.0], [0.0, 1.02]]), (0.9, vec![[0.05, 0.84], [0.07, 0.9], [0.05, 0.96], [0.0, 0.97]])], Vec::new());
    let red = Look(0x8e2f22, 100, 20, 0, SATIN);
    tank.lay(&mut m, |_, _| red);
    tank.cap(&mut m, true, red);
    m.soften(0.6);
    block(&mut m, [0.0, 0.84, 0.0], [0.34, 0.12, 0.5], 0.05, DARK);
    block(&mut m, [0.0, 0.48, 0.5], [0.3, 0.36, 0.46], 0.05, IRON);
    rod(&mut m, v(0.16, 0.38, 0.5), v(0.2, 0.36, -0.6), 0.035, 0.05, 7, CHROME);
    bx(&mut m, [0.0, 0.4, 0.05], [0.5, 0.06, 1.4], TRIM);
    // The tray, open at the top.
    bx(&mut m, [0.0, 0.7, -1.06], [1.34, 0.06, 1.72], PLANK);
    bx(&mut m, [0.0, 0.62, -1.06], [0.6, 0.1, 1.72], TRIM);
    for s in [-1.0f32, 1.0] {
        bx(&mut m, [s * 0.67, 0.9, -1.06], [0.04, 0.36, 1.74], ARMY);
        for z in [-1.88f32, -1.06, -0.22] {
            bx(&mut m, [s * 0.7, 0.88, z], [0.04, 0.42, 0.05], TRIM);
        }
        bx(&mut m, [s * 0.5, 0.62, -1.95], [0.14, 0.1, 0.04], TAIL);
    }
    for z in [-1.92f32, -0.2] {
        bx(&mut m, [0.0, 0.9, z], [1.34, 0.36, 0.04], ARMY);
    }
    for (x, y, z, a) in [(-0.3f32, 0.86f32, -0.62f32, 0.1f32), (-0.28, 0.86, -1.1, -0.15), (-0.3, 1.06, -0.86, 0.3), (0.16, 0.86, -1.58, 1.4)] {
        let mut b = Mesh::default();
        block(&mut b, [0.0; 3], [0.62, 0.24, 0.42], 0.1, Look(0xb8a880, 245, 0, 0, CLOTH));
        m.put(b, Quat::from_rotation_y(a), v(x, y, z));
    }
    rod(&mut m, v(0.36, 0.73, -0.76), v(0.36, 1.4, -0.76), 0.25, 0.25, 14, Look(0x46684a, 150, 50, 0, STEEL));
    m.small();
    let mut f = Mesh::default();
    f.put(wheel(0.33, 0.12, 3), Quat::IDENTITY, v(0.01, 0.0, 0.0));
    f.put(wheel(0.33, 0.12, 3), Quat::from_rotation_y(PI), v(-0.01, 0.0, 0.0));
    let mut bars = Mesh::default();
    for s in [-1.0f32, 1.0] {
        rod(&mut bars, v(s * 0.1, 0.0, 0.0), v(s * 0.08, 0.62, -0.22), 0.028, 0.028, 6, CHROME);
        rod(&mut bars, v(0.0, 0.74, -0.26), v(s * 0.36, 0.86, -0.72), 0.018, 0.018, 5, TRIM);
    }
    bx(&mut bars, [0.0, 0.38, 0.0], [0.17, 0.03, 0.48], red);
    round_eyes(&mut bars, 0.0, 0.62, -0.08, 0.09);
    vec![("body", None, Vec3::ZERO, m), ("fork", None, v(0.0, 0.33, 1.3), bars), ("wheel", Some(1), v(0.0, 0.33, 1.3), f), ("roll", None, v(0.0, 0.33, -1.06), axle(0.6, 0.33, 0.16, 3))]
}

/// Who sits in the open and is drawn as a person: where the hips are.
pub struct Make {
    pub id: &'static str,
    /// Half its length and width, and its height.
    pub half: f32,
    pub wide: f32,
    pub top: f32,
    /// How fast it goes, against a car.
    pub pace: f32,
    /// Radius of its wheels before and behind.
    pub wheels: [f32; 2],
    /// Its lamps: how far out, and how high.
    pub eyes: [f32; 2],
    pub seat: Option<[f32; 3]>,
    build: fn() -> Rig,
}

const fn make(id: &'static str, size: [f32; 3], pace: f32, wheels: [f32; 2], eyes: [f32; 2], seat: Option<[f32; 3]>, build: fn() -> Rig) -> Make {
    Make { id, half: size[0], wide: size[1], top: size[2], pace, wheels, eyes, seat, build }
}

pub static MAKES: [Make; 27] = [
    make("car:saloon", [2.1, 0.87, 1.42], 1.0, [0.31, 0.31], [0.62, 0.58], None, || saloon(false)),
    make("car:hatch", [1.87, 0.87, 1.46], 1.0, [0.31, 0.31], [0.62, 0.62], None, || saloon(true)),
    make("car:boxy", [2.08, 0.81, 1.45], 0.92, [0.31, 0.31], [0.56, 0.61], None, boxy),
    make("car:wagon", [2.25, 0.91, 1.8], 0.96, [0.4, 0.4], [0.66, 0.8], None, wagon),
    make("car:pickup", [2.42, 0.91, 1.65], 0.95, [0.39, 0.39], [0.62, 0.76], None, || pickup(1, false)),
    make("car:farm", [2.42, 0.91, 1.65], 0.85, [0.39, 0.39], [0.55, 0.7], None, || pickup(2, true)),
    make("car:water", [2.42, 0.91, 1.65], 0.85, [0.39, 0.39], [0.55, 0.7], None, || pickup(3, true)),
    make("car:van", [2.46, 0.92, 2.2], 0.92, [0.35, 0.35], [0.7, 0.72], None, van),
    make("car:mini", [2.28, 0.86, 2.3], 0.9, [0.33, 0.33], [0.52, 0.66], None, mini),
    make("car:loaf", [2.22, 0.88, 2.15], 0.8, [0.4, 0.4], [0.5, 0.86], None, loaf),
    make("car:bus", [4.06, 1.05, 2.8], 0.76, [0.44, 0.44], [0.67, 0.71], None, || bus(false)),
    make("car:coach", [4.26, 1.05, 2.9], 0.86, [0.44, 0.44], [0.67, 0.71], None, || bus(true)),
    make("car:painted", [3.6, 1.0, 2.9], 0.74, [0.45, 0.45], [0.72, 0.98], None, painted_bus),
    make("car:lorry", [3.35, 1.05, 2.7], 0.78, [0.46, 0.46], [0.78, 0.83], None, || lorry(0)),
    make("car:tanker", [3.4, 1.03, 2.5], 0.76, [0.46, 0.46], [0.78, 0.83], None, || lorry(1)),
    make("car:timber", [3.5, 1.03, 2.4], 0.7, [0.46, 0.46], [0.78, 0.83], None, || lorry(2)),
    make("car:plough", [3.6, 1.1, 2.6], 0.55, [0.46, 0.46], [0.78, 0.83], None, || lorry(3)),
    make("car:carrier", [3.15, 1.08, 2.9], 0.68, [0.46, 0.46], [0.72, 1.08], None, carrier),
    make("car:tuk", [1.3, 0.64, 1.72], 0.72, [0.25, 0.25], [0.0, 0.72], Some([0.0, 0.68, 0.1]), tuk),
    make("car:moto", [1.0, 0.36, 1.1], 1.0, [0.3, 0.3], [0.0, 0.84], Some([0.0, 0.82, -0.16]), moto),
    make("car:tractor", [2.46, 0.95, 2.2], 0.42, [0.42, 0.72], [0.2, 1.0], None, || tractor(0)),
    make("car:cane", [2.46, 0.95, 2.2], 0.42, [0.42, 0.72], [0.2, 1.0], None, || tractor(1)),
    make("car:crates", [2.46, 0.95, 2.2], 0.42, [0.42, 0.72], [0.2, 1.0], None, || tractor(2)),
    make("kit:bowser", [2.45, 1.03, 2.45], 0.8, [0.46, 0.46], [0.78, 0.83], None, bowser),
    make("kit:tug", [1.25, 0.78, 1.1], 0.6, [0.3, 0.3], [0.52, 0.57], Some([-0.36, 0.7, -0.08]), tug),
    make("kit:cart", [1.6, 0.68, 1.8], 0.8, [0.34, 0.34], [0.3, 0.58], Some([-0.29, 0.74, -0.04]), cart),
    make("kit:trike", [1.6, 0.68, 1.3], 0.7, [0.33, 0.33], [0.0, 0.95], Some([0.0, 0.9, 0.02]), trike),
];
/// Goes backwards about as often as forwards, so it is none of the rest.
pub static FORKLIFT: Make = make("kit:forklift", [1.3, 0.54, 2.2], 0.6, [0.32, 0.27], [0.34, 1.98], Some([0.0, 0.72, -0.14]), forklift);

pub fn of(id: &str) -> &'static Make {
    MAKES.iter().find(|m| m.id == id).unwrap_or(&FORKLIFT)
}

/// How something on wheels stands at the moment.
#[derive(Clone, Copy, Default)]
pub struct Drive {
    /// Metres rolled, wheels turned (to the left above zero), and how far the trailer is off line.
    pub run: f32,
    pub steer: f32,
    pub hitch: f32,
    /// Leaning back or forward on its springs, and to one side.
    pub dip: f32,
    pub lean: f32,
    /// How high the fork is, and whether it carries anything.
    pub fork: f32,
    pub load: bool,
}

impl Make {
    /// The place of one part, or None where it was built.
    pub fn part(&self, name: &str, d: &Drive) -> Option<Mat4> {
        let roll = |r: f32| Mat4::from_rotation_x((d.run / r) % TAU);
        let [f, b] = self.wheels;
        Some(match name {
            "steerL" | "steerR" | "steer" => Mat4::from_rotation_y(d.steer) * roll(f),
            "fork" if self.id == "kit:forklift" => Mat4::from_translation(Vec3::Y * d.fork),
            "fork" => Mat4::from_rotation_y(d.steer),
            "wheel" | "rollF" => roll(f),
            "backL" | "backR" => Mat4::from_rotation_y(-d.steer) * roll(b),
            "roll" | "roll2" | "rollB" => roll(b),
            "rollT" => roll(0.38),
            "trailer" => Mat4::from_rotation_y(d.hitch),
            "load" if !d.load => Mat4::from_scale(Vec3::ZERO),
            "body" if d.dip != 0.0 || d.lean != 0.0 => {
                let up = Vec3::Y * b;
                Mat4::from_translation(up) * Mat4::from_rotation_x(d.dip) * Mat4::from_rotation_z(d.lean) * Mat4::from_translation(-up)
            }
            _ => return None,
        })
    }
}

/// One of them to draw.
pub struct Rolling {
    pub make: &'static Make,
    pub base: Mat4,
    pub drive: Drive,
    /// Its paint, three colours and the pattern as in `Inst::pa` to `pc`.
    pub coat: [[f32; 4]; 3],
    pub moving: f32,
    pub owner: usize,
    /// The number of whoever sits on it.
    pub rider: Option<u32>,
}

impl Rolling {
    /// Who drives it, one of a nation's crews or a townsman, and how.
    pub fn seated(&self, models: &Models, id: u32, nation: Option<usize>, time: f32) -> Option<(usize, Mat4, crate::gait::Pose)> {
        let seat = Vec3::from(self.make.seat?);
        let (mi, rig) = match nation {
            Some(n) => crate::crew::model(models, n, id).and_then(|m| crate::gait::rig(m).map(|r| (m, r)))?,
            // Nobody rides in a long robe or with a bag in hand.
            None => (0..12).filter_map(|k| models.get(&crate::people::model_id(((id + k) % 12) as u8))).find_map(|m| crate::gait::rig(m).filter(|r| r.handy()).map(|r| (m, r)))?,
        };
        let (astride, grip) = match self.make.id {
            // The bar swings about the fork.
            "car:moto" => (true, v(0.0, -0.52, 0.88) + Quat::from_rotation_y(self.drive.steer) * v(0.0, 0.75, -0.39)),
            "kit:trike" => (true, v(0.0, -0.57, 1.28) + Quat::from_rotation_y(self.drive.steer) * v(0.0, 0.8, -0.75)),
            "car:tuk" => (false, v(0.0, 0.26, 0.44)),
            _ => (false, v(0.0, 0.3, 0.42)),
        };
        let body = self.make.part("body", &self.drive).unwrap_or(Mat4::IDENTITY);
        Some((mi, self.base * body * Mat4::from_translation(seat), crate::gait::drive(rig, id, astride, grip, self.drive.steer, time)))
    }
}

/// One colour all over.
pub fn coat(c: u32) -> [[f32; 4]; 3] {
    let l = |s: u32| crate::assets3d::srgb_to_linear((c >> s & 255) as f32 / 255.0);
    let (r, g, b) = (l(16), l(8), l(0));
    [[r, g, b, 0.55], [r, g, b, 0.3], [r, g, b, 0.0]]
}

/// Paints one sees standing about.
pub const COATS: [u32; 10] = [0xe4e2da, 0xb4b8ba, 0x3a3d40, 0x6e7276, 0x8a2c24, 0x34567a, 0x4c5c48, 0xb8a480, 0x7a5a40, 0xc89a34];

/// All of one motor in one piece, standing, its coat baked in.
fn still(rig: Rig, col: u32) -> Mesh {
    let mut m = Mesh::default();
    rig.into_iter().for_each(|(_, _, at, p)| m.join(p, at));
    m.painted(col)
}

/// Those that stand parked: model, make and paint.
pub const PARKED: [(&str, &str, usize); 16] = [
    ("env:car_white", "car:saloon", 0),
    ("env:car_red", "car:hatch", 4),
    ("env:car_blue", "car:saloon", 5),
    ("env:car_grey", "car:wagon", 2),
    ("env:car_silver", "car:hatch", 1),
    ("env:car_old", "car:boxy", 7),
    ("env:car_old2", "car:boxy", 5),
    ("env:car_old3", "car:boxy", 6),
    ("env:pickup", "car:pickup", 7),
    ("env:pickup_plain", "car:pickup", 0),
    ("env:pickup_farm", "car:farm", 5),
    ("env:van", "car:van", 0),
    ("env:car_loaf", "car:loaf", 6),
    ("env:car_mini", "car:mini", 9),
    ("env:car_tuk", "car:tuk", 9),
    ("env:car_moto", "car:moto", 4),
];

/// A car or a pickup standing for good, all in one piece.
pub fn parked(bed: bool, col: u32) -> Mesh {
    still(if bed { pickup(0, true) } else { boxy() }, col)
}

pub fn add_models(out: &mut Models) {
    for m in MAKES.iter().chain([&FORKLIFT]) {
        Mesh::into_parts((m.build)(), out, m.id);
    }
    for (id, make, col) in PARKED {
        still((of(make).build)(), COATS[col]).into_model(out, id);
    }
}
