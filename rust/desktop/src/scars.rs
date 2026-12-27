//! Where the pieces of a broken-up body of iron came down at a slant (`crashes` and `scars`
//! in src/maps.js, the land itself in src/heights/crash.js): the ground they burnt, the iron
//! and what stood in its way. Everything lies the way it was thrown.

use crate::assets3d::{ModelVertex, Models, World};
use crate::dressing::{hash, vnoise};
use crate::marks::{add, beam, v};
use crate::props::Mesh;
use glam::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const PLAIN: u8 = 0;
const STEEL: u8 = 3;
const CONCRETE: u8 = 5;
const WOOD: u8 = 8;
const ADOBE: u8 = 12;
const WORN: u8 = 25;

fn sstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn shade(c: u32, k: f32) -> u32 {
    [16, 8, 0].iter().fold(0, |o, s| o | (((c >> s & 255) as f32 * k).clamp(0.0, 255.0) as u32) << s)
}

pub struct Scar {
    pub at: [f32; 2],
    r: f32,
    /// The way it was going.
    way: [f32; 2],
    pub plot: [f32; 2],
    len: f32,
    w: f32,
    /// It tore through a cliff, or into a house: which is all that broke there.
    cliff: bool,
    house: bool,
}

pub fn of(id: &str) -> Vec<Scar> {
    let Some(m) = crate::cat::map(id) else { return Vec::new() };
    let n = |v: &serde_json::Value| v.as_f64().unwrap_or(0.0) as f32;
    let (a, b) = (m["center"]["crashes"].as_array(), m["center"]["scars"].as_array());
    a.into_iter().flatten().zip(b.into_iter().flatten()).map(|(c, s)| {
        let (sin, cos) = (n(&c[3]) - 90.0).to_radians().sin_cos();
        Scar { at: [n(&c[0]), n(&c[1])], r: n(&c[2]), way: [-cos, -sin], plot: [n(&c[4]), n(&c[5])], len: n(&s["len"]), w: n(&s["w"]), cliff: n(&s["cut"]) > 0.0, house: n(&s["wide"]) > 0.0 }
    }).collect()
}

impl Scar {
    /// Metres on along its way from the middle of the crater, and to the right of it.
    fn along(&self, x: f32, z: f32) -> (f32, f32) {
        let (dx, dz) = (x - self.at[0], z - self.at[1]);
        (dx * self.way[0] + dz * self.way[1], dz * self.way[0] - dx * self.way[1])
    }

    fn spot(&self, u: f32, v: f32) -> [f32; 2] {
        [self.at[0] + u * self.way[0] - v * self.way[1], self.at[1] + u * self.way[1] + v * self.way[0]]
    }

    fn off_plot(&self, x: f32, z: f32) -> f32 {
        let (ox, oz) = (self.plot[0] - self.at[0], self.plot[1] - self.at[1]);
        let l = ox.hypot(oz).max(0.1);
        let (dx, dz) = (x - self.plot[0], z - self.plot[1]);
        let (a, b) = ((dx * ox + dz * oz).abs() / l - 5.5, (dz * ox - dx * oz).abs() / l - 6.5);
        a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0)
    }

    /// Metres outside of what it dug up, less than nothing in the pit and the furrow.
    pub fn torn(&self, x: f32, z: f32) -> f32 {
        let (u, v) = self.along(x, z);
        let pit = (u / 1.16).hypot(v) - self.r * 1.12;
        let k = 0.45 + 0.55 * sstep(-self.len, -self.len * 0.35, u);
        let cut = (v.abs() - self.w * k * 1.05).max(u).max(-u - self.len + 2.0);
        pit.min(cut).min(self.off_plot(x, z) - 1.0) + (vnoise(x * 0.9, z * 0.9, 1801) - 0.5) * 1.6
    }

    /// How far out the earth was thrown on that side, as a share: it went in tongues.
    fn ray(&self, a: f32) -> f32 {
        vnoise(a * 3.4 + self.at[0], 0.5, 1811) * 0.55 + vnoise(a * 10.0 + self.at[0], 1.5, 1812) * 0.45
    }

    /// The same for a street or a pavement, which broke further out than the ground did.
    pub fn broken(&self, x: f32, z: f32) -> f32 {
        let (u, v) = self.along(x, z);
        self.torn(x, z) - (self.r * 0.62).min(6.5) * sstep(0.42, 0.66, self.ray(v.atan2(u)))
    }

    /// Nothing living or left standing: metres outside of the hole.
    pub fn clear(&self, x: f32, z: f32) -> f32 {
        self.torn(x, z) - self.r * 0.35
    }

    /// The ground: how burnt it is, how much of it is turned-up earth, how
    /// much ash lies on it, and how much pale rock flour from deep below.
    pub fn ground(&self, x: f32, z: f32) -> [f32; 4] {
        let (u, v) = self.along(x, z);
        let d = u.hypot(v);
        if d > self.r * 6.0 && (u > 0.0 || u < -self.len - 6.0 || v.abs() > self.w * 4.0) {
            return [0.0; 4];
        }
        let a = v.atan2(u);
        let e = (u / 1.16).hypot(v) / self.r;
        let own = self.at[0];
        // Thrown out in tongues, ahead and to the sides; behind it nothing.
        let ray = self.ray(a);
        let side = 0.55 + 0.45 * sstep(-0.9, 0.1, a.cos());
        let far = (1.8 + 4.2 * sstep(0.36, 0.7, ray).powf(1.3)) * side * (9.0 / self.r).sqrt();
        let grain = vnoise(a * 26.0, d * 0.16 + own, 1813);
        let n = vnoise(x * 0.55, z * 0.55, 1814) * 0.6 + vnoise(x * 1.7, z * 1.7, 1815) * 0.4;
        let mut burnt = sstep(far, far * 0.4, e + (n - 0.5) * 0.5) * (0.62 + 0.45 * grain).min(1.0) * sstep(6.0, 3.8, e);
        burnt = burnt.max(sstep(1.05, 0.85, e) * (0.6 + 0.4 * n));
        // Between the black tongues pale ones, of rock ground to flour.
        let flour = sstep(0.5, 0.72, vnoise(a * 7.0 - own, 4.5, 1817)) * sstep(1.0, 1.5, e) * sstep(5.6 * side, 2.4 * side, e * (self.r / 9.0).sqrt()) * (0.6 + 0.4 * grain);
        burnt *= 1.0 - 0.75 * flour;
        let mut turned = sstep(0.86, 1.0, e + (n - 0.5) * 0.2) * sstep(1.4, 1.05, e + (n - 0.5) * 0.4) * 0.6;
        // Ash settles where the scorching ends, and in the lee of the rim.
        let mut ash = sstep(far * 0.55, far, e) * sstep(far * 1.6, far * 1.05, e) * (0.2 + 0.4 * grain) * sstep(6.0, 3.6, e) + flour + sstep(0.62, 0.3, e) * sstep(0.45, 0.62, n) * 0.6;
        if u < 0.0 && u > -self.len - 4.0 {
            let k = sstep(-self.len - 3.0, -self.len * 0.35, u);
            let q = v.abs() / (self.w * (0.45 + 0.55 * k)) + (n - 0.5) * 0.35;
            let on = sstep(-0.3 * self.r, -self.r, u) * sstep(-self.len - 4.0, -self.len + 7.0, u + (n - 0.5) * 8.0);
            let streak = vnoise(u * 0.09, v * 1.9 + own, 1816);
            burnt = burnt.max(on * sstep(1.05, 0.55, q) * (0.55 + 0.45 * k) * (0.65 + 0.45 * streak)).min(1.0);
            turned = turned.max(on * sstep(0.75, 1.0, q) * sstep(2.1, 1.35, q) * (0.35 + 0.5 * k));
            burnt = burnt.max(on * k * sstep(2.6, 1.0, q + 0.8 * (streak - 0.5)) * 0.7);
            ash = ash.max(on * k * sstep(1.6, 2.2, q) * sstep(3.8, 2.4, q) * 0.3 * streak);
        }
        let mut pale = 0.0;
        if self.r > 11.0 {
            // The great one: black to the lip, round it a pale rim of what came up from below, and
            // over the burnt halo beyond long tongues of the same pale earth.
            let q = e + (n - 0.5) * 0.24;
            let reach = (2.6 + 3.0 * sstep(0.5, 0.72, ray)) * side;
            let tongue = sstep(0.49, 0.6, ray + (grain - 0.5) * 0.14) * sstep(1.2, 1.5, q) * sstep(reach, reach * 0.5, q)
                * sstep(0.2, 0.55, vnoise(x * 0.21, z * 0.21, 1818) + 0.5 * n - 0.2 * (q - 1.6));
            let rim = sstep(0.97, 1.08, q) * sstep(1.3 + 0.7 * ray, 1.05 + 0.6 * ray, q);
            let halo = sstep(3.5 * side, 1.9 * side, q + (vnoise(a * 2.3, 9.5, 1819) - 0.5) * 1.6) * (0.7 + 0.35 * grain);
            let streak = sstep(0.47, 0.36, ray) * sstep(4.6 * side, 2.2 * side, q) * (0.35 + 0.65 * grain);
            let furrow = if u < 0.0 { burnt * sstep(0.8 * self.w, 0.5 * self.w, v.abs()) } else { 0.0 };
            let fresh = rim.max(tongue) * (1.0 - furrow);
            burnt = sstep(1.06, 0.94, q).max(halo.max(streak) * (1.0 - 0.95 * fresh)).max(furrow).min(1.0);
            (turned, ash) = (0.0, 0.0);
            pale = fresh;
        }
        let plot = sstep(3.2, -0.6, self.off_plot(x, z) + (n - 0.5) * 5.0);
        [(burnt * (1.0 - turned * 0.5)).max(plot * (0.62 + 0.3 * n)).min(1.0), turned * (1.0 - plot), (ash * (1.0 - plot * 0.7)).min(1.0), pale * (1.0 - plot)]
    }
}

pub fn clear(scars: &[Scar], x: f32, z: f32) -> f32 {
    scars.iter().map(|s| s.clear(x, z)).fold(99.0, f32::min)
}

/* ---------- the iron ---------- */

/// A sphere of 20 n^2 triangles, a grid to each of its 20 sides.
fn ball(n: usize) -> (Vec<Vec3>, Vec<[usize; 3]>) {
    let (v, f) = crate::boulders::ball(1);
    let (mut dirs, mut tris) = (Vec::new(), Vec::new());
    for [a, b, c] in f {
        let first = dirs.len();
        let at = |i: usize, j: usize| first + i * (n + 1) - i * i.saturating_sub(1) / 2 + j;
        for i in 0..=n {
            for j in 0..=n - i {
                dirs.push((v[a] * (n - i - j) as f32 + v[b] * i as f32 + v[c] * j as f32).normalize());
            }
        }
        for i in 0..n {
            for j in 0..n - i {
                tris.push([at(i, j), at(i + 1, j), at(i, j + 1)]);
                if i + j + 1 < n {
                    tris.push([at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]);
                }
            }
        }
    }
    (dirs, tris)
}

/// How many pieces crack `k` goes on for.
fn long(k: u32, seed: u32) -> u32 {
    8 + (hash(k as f32 * 3.7, 5.0, seed + 11) * 8.0) as u32
}

/// A lump of iron: a dull black crust with thumbprints all over where it melted on its way down,
/// bright only where it broke (`cuts`: which way the break faces, how far out), and split by
/// cracks that are still hot at the bottom, `lift` off it.
fn iron(n: usize, seed: u32, size: Vec3, cuts: &[(Vec3, f32)], cracks: u32, lift: f32) -> Mesh {
    let mut m = Mesh::default();
    let ball = ball(n);
    let around = |n: usize, s: u32| (0..n).map(move |k| {
        let y = 1.0 - 2.0 * (k as f32 + 0.5) / n as f32 + (hash(k as f32, 5.0, s) - 0.5) * 0.12;
        let (sin, cos) = (k as f32 * 2.4 + hash(k as f32, 3.0, s) * 0.9).sin_cos();
        let h = (1.0 - y * y).max(0.0).sqrt();
        (v(cos * h, y, sin * h).normalize(), hash(k as f32, 9.0, s))
    });
    let faces: Vec<(Vec3, f32)> = around(12, seed).map(|(d, r)| (d, 0.74 + 0.32 * r)).collect();
    let hollows: Vec<(Vec3, f32)> = around(66, seed + 1).map(|(d, r)| (d, 0.14 + 0.22 * r * r)).collect();
    let pits: Vec<(Vec3, f32)> = around(230, seed + 2).filter(|p| p.1 > 0.35).map(|(d, r)| (d, 0.035 + 0.055 * r)).collect();
    // Where it split: lines wandering over it.
    let lines: Vec<Vec<Vec3>> = (0..cracks).map(|k| {
        let r = |j: u32| hash(k as f32 * 3.7, j as f32, seed + 11);
        let y = 0.05 + 0.6 * r(0);
        let (s, c) = (r(1) * TAU).sin_cos();
        let mut d = v(c, y, s).normalize();
        let mut go = d.cross(v(r(2) - 0.5, r(3) - 0.2, r(4) - 0.5).normalize_or(Vec3::Y)).normalize_or(Vec3::X);
        (0..=long(k, seed)).map(|j| {
            let here = d;
            go = (go + d.cross(go) * (r(20 + j) - 0.5) * 2.1).normalize();
            d = (d + go * 0.1).normalize();
            go = (go - d * go.dot(d)).normalize_or(go);
            here
        }).collect()
    }).collect();
    // How wide one gapes along its length.
    let gape = |j: f32, n: usize| (1.0 - (j / (n - 1) as f32 * 2.0 - 1.0).powi(2)).max(0.0);
    let split = |d: Vec3| {
        let mut deep = 0.0f32;
        for l in lines.iter().filter(|l| l[l.len() / 2].dot(d) > 0.45) {
            for (j, s) in l.windows(2).enumerate() {
                let (a, b) = (s[1] - s[0], d - s[0]);
                let t = (b.dot(a) / a.length_squared()).clamp(0.0, 1.0);
                let w = 0.04 + 0.06 * gape(j as f32 + t, l.len());
                deep = deep.max((1.0 - (b - a * t).length() / w).max(0.0));
            }
        }
        deep
    };
    // How far out it reaches that way, how deep in a hollow that is, and whether on a break.
    let at = |d: Vec3| {
        let far = faces.iter().map(|(n, h)| (d.dot(*n) / h).max(0.0).powi(16)).sum::<f32>().powf(-1.0 / 16.0);
        let bowl = |l: &[(Vec3, f32)]| l.iter().map(|(c, r)| (1.0 - d.distance_squared(*c) / (r * r)).max(0.0) * r).fold(0.0f32, f32::max);
        let (dent, pit, deep) = (bowl(&hollows), bowl(&pits), split(d));
        let crust = (vnoise(d.x * 17.0 + d.y * 9.0, d.z * 17.0 - d.y * 11.0, seed + 5) - 0.5) * 0.035;
        let mut p = d * size * (far - dent * 0.6 - pit * 0.7 + crust - deep * 0.12);
        let mut cut = false;
        for (n, h) in cuts {
            let out = p.dot(*n) + ((vnoise(p.x * 0.7 + p.y * 0.5, p.z * 0.7 - p.y * 0.4, seed + 7) - 0.5) * 0.42 + (vnoise(p.x * 3.4 + p.y * 2.0, p.z * 3.4 - p.y * 2.0, seed + 8) - 0.5) * 0.09) * size.y;
            if out > *h {
                p *= h / out;
                cut = true;
            }
        }
        (p, (dent / 0.24 + pit / 0.12).min(1.0), cut, deep)
    };
    let all: Vec<_> = ball.0.iter().map(|&d| at(d)).collect();
    // Smooth over the seams between the 20 sides as well.
    let key = |d: Vec3| (d * 8192.0).round().as_ivec3();
    let mut lean: std::collections::HashMap<glam::IVec3, Vec3> = std::collections::HashMap::new();
    for t in &ball.1 {
        let [a, b, c] = t.map(|k| all[k].0);
        t.iter().for_each(|&k| *lean.entry(key(ball.0[k])).or_default() += (b - a).cross(c - a));
    }
    let verts: Vec<(Vec3, Vec3, u32)> = ball.0.iter().zip(&all).map(|(&d, &(q, dent, cut, deep))| {
        let n = lean[&key(d)].normalize_or(d);
        let grain = vnoise(q.x * 1.9 + q.y, q.z * 1.9 - q.y, seed + 3);
        let fine = vnoise(q.x * 6.3 + q.y * 4.0, q.z * 6.3 - q.y * 5.0, seed + 6);
        let low = 0.6 + 0.4 * ((q.y / size.y + 0.7) / 1.2).clamp(0.0, 1.0);
        let c = if cut {
            // Coarse crystals catch the light.
            shade(0x9fb0c2, (0.3 + 0.8 * fine * fine + 0.3 * grain) * low * (1.0 - 0.8 * deep))
        } else {
            // Burnt black, bare metal on a few sharp ridges, rust and a little dust deep in the hollows.
            let ridge = (1.0 - dent * 2.6).clamp(0.0, 1.0) * sstep(0.6, 0.85, grain * 0.5 + fine * 0.5);
            let rust = sstep(0.35, 0.95, dent) * sstep(0.45, 0.7, vnoise(d.x * 2.6 + 7.0, d.z * 2.6 + d.y * 2.0, seed + 4));
            let dust = sstep(0.55, 1.0, dent) * sstep(0.55, 0.9, n.y) * (0.4 + 0.6 * grain);
            let k = (0.7 + 0.5 * fine) * (1.0 - 0.4 * dent) * low * (1.0 - 0.9 * deep);
            let c = |a: f32, r: f32, b: f32, s: f32| ((a + (b - a) * ridge * 0.8 + (r - a) * rust * 0.5) * k * (1.0 - dust * 0.6) + s * dust * 0.6).clamp(0.0, 255.0) as u32;
            c(35.0, 78.0, 84.0, 112.0) << 16 | c(33.0, 53.0, 89.0, 90.0) << 8 | c(33.0, 38.0, 98.0, 66.0)
        };
        (q, n, c)
    }).collect();
    let (fresh, crust): (Vec<_>, Vec<_>) = ball.1.iter().copied().partition(|t| t.iter().all(|&k| all[k].2));
    m.shell(&verts, &crust, 152, crate::boulders::STONE);
    if !cuts.is_empty() {
        m.shell_of(&verts, &fresh, 105, 130, 0, STEEL);
    }
    // The heat down in the cracks, dying away towards both ends.
    for (k, l) in lines.iter().enumerate() {
        for (j, s) in l.windows(2).enumerate() {
            let w = |j: usize| (0.006 + 0.016 * gape(j as f32, l.len()) * (0.5 + hash(k as f32, j as f32, seed + 12))) * size.y;
            let p = [s[0], s[1]].map(|d| at(d).0 + d * lift);
            let across = s[0].cross(s[1]).normalize_or_zero();
            let q = [p[0] - across * w(j), p[1] - across * w(j + 1), p[1] + across * w(j + 1), p[0] + across * w(j)];
            let q = if (q[1] - q[0]).cross(q[3] - q[0]).dot(s[0]) < 0.0 { [q[3], q[2], q[1], q[0]] } else { q };
            let hot = 235.0 * gape(j as f32 + 0.5, l.len()) * (0.35 + 0.65 * hash(k as f32 + 0.5, j as f32, seed + 13));
            m.quad(q[0], q[1], q[2], q[3], 0x4c1408, 150, 0, hot as u8, crate::boulders::STONE);
        }
    }
    m
}

/// A splinter of rock: a box with its corners knocked about.
fn chip(m: &mut Mesh, c: Vec3, s: Vec3, turn: Quat, seed: f32, col: u32, rough: u8) {
    let p = |x: f32, y: f32, z: f32| {
        let k = |j: f32| hash(seed + x * 1.7 + y * 3.1, z * 2.3 + j, 1821);
        c + turn * (v(x * (0.55 + 0.5 * k(0.0)), y * (0.55 + 0.5 * k(1.0)), z * (0.55 + 0.5 * k(2.0))) * s * 0.5)
    };
    for q in [
        [p(-1., 1., 1.), p(1., 1., 1.), p(1., 1., -1.), p(-1., 1., -1.)],
        [p(-1., -1., 1.), p(1., -1., 1.), p(1., 1., 1.), p(-1., 1., 1.)],
        [p(1., -1., -1.), p(-1., -1., -1.), p(-1., 1., -1.), p(1., 1., -1.)],
        [p(1., -1., 1.), p(1., -1., -1.), p(1., 1., -1.), p(1., 1., 1.)],
        [p(-1., -1., -1.), p(-1., -1., 1.), p(-1., 1., 1.), p(-1., 1., -1.)],
    ] {
        m.tri(q[0], q[1], q[2], col, rough, crate::boulders::STONE);
        m.tri(q[0], q[2], q[3], shade(col, 0.9), rough, crate::boulders::STONE);
    }
}

/// Bedrock broken out and heaved up: three beds still lying on each other, crisp where they
/// split, each cracked across and snapped off somewhere else, corners chipped away.
fn slab(n: u32) -> Mesh {
    let mut m = Mesh::default();
    let r = |k: u32| hash(n as f32 * 1.9 + 4.0, k as f32, 1831);
    let (long, mut low) = (1.05 + 0.4 * r(1), -0.36);
    for b in 0..3u32 {
        let high = 0.15 + 0.2 * r(10 + b);
        // The upper ones have lost more, all on one side.
        let gone = r(20) * TAU + b as f32 * 0.3;
        let (split, off) = (r(30 + b) * PI, (r(40 + b) - 0.5) * 0.5);
        for half in 0..2u32 {
            let q = |k: u32| hash(k as f32 * 1.3 + half as f32 * 57.0, (n * 7 + b) as f32, 1832);
            let sides = 9;
            let reach = |a: f32| 1.0 - 0.07 * b as f32 * (1.0 + 3.6 * sstep(0.1, 0.9, (a - gone).cos()));
            let mut cuts: Vec<(Vec3, f32)> = Vec::new();
            for k in 0..sides {
                let a = (k as f32 + (q(k) - 0.5) * 0.9) / sides as f32 * TAU;
                let far = (0.72 + 0.36 * q(k + 20)) * reach(a);
                let out = v(a.cos() / long, 0.0, a.sin());
                cuts.push(((out + v(0.0, (q(k + 40) - 0.5) * 0.9, 0.0)).normalize(), far / out.length().max(0.1)));
                // Chipped along the upper edge here and there.
                if q(k + 60) > 0.35 {
                    let up = v(a.cos(), 0.55 + 0.7 * q(k + 80), a.sin()).normalize();
                    cuts.push((up, up.dot(v(a.cos() * far * long, low + high, a.sin() * far)) - 0.03 - 0.1 * q(k + 100)));
                }
            }
            let side = if half == 0 { 1.0 } else { -1.0 };
            let across = v(split.cos(), (q(120) - 0.5) * 0.3, split.sin()).normalize() * side;
            cuts.push((across, off * side - 0.012));
            let lean = v((q(121) - 0.5) * 0.09, 1.0, (q(122) - 0.5) * 0.09).normalize();
            cuts.push((lean, low + high * (0.82 + 0.3 * q(123))));
            cuts.push((v(0.0, -1.0, 0.0), 0.03 - low));
            let pale = 0.74 + 0.24 * q(124);
            crate::boulders::block(&mut m, &cuts, 0.045, 235, Quat::IDENTITY, Vec3::ZERO, |p, n, edge| {
                // Darker down in the joints, pale along the breaks.
                let joint = sstep(0.1, 0.0, p.y - low) * (1.0 - n.y.abs());
                let c = ((pale + 0.16 * edge + 0.1 * n.y - 0.3 * joint) * 214.0).clamp(20.0, 250.0) as u32;
                c << 16 | (c * 97 / 100) << 8 | c * 93 / 100
            });
        }
        low += high * 0.92;
    }
    m
}

/// Splinters and blocks strewn thick, thinning out all round.
fn scree(n: u32) -> Mesh {
    let mut m = Mesh::default();
    for k in 0..46u32 {
        let r = |j: u32| hash(k as f32 * 1.9 + n as f32 * 77.0, j as f32, 1836);
        let far = 2.5 * r(0).powf(0.8);
        let (s, c) = (r(1) * TAU).sin_cos();
        let big = (0.12 + 0.62 * r(2).powi(4)) * (1.25 - 0.3 * far);
        let grey = shade(0xc8c2b8, 0.62 + 0.4 * r(3));
        chip(&mut m, v(c * far, big * 0.16, s * far), v(big * (1.1 + r(4)), big * (0.5 + 0.4 * r(5)), big), Quat::from_rotation_y(r(6) * TAU) * Quat::from_rotation_x((r(7) - 0.5) * 1.3), k as f32 + n as f32 * 50.0, grey, 238);
    }
    m
}

/// A piece of street, set on edge or tipped by what went under it.
fn asphalt(n: u32) -> Mesh {
    let mut m = Mesh::default();
    let r = |k: u32| hash(n as f32 * 2.3 + 9.0, k as f32, 1841);
    let ring: Vec<Vec3> = (0..7).map(|k| {
        let (s, c) = ((k as f32 + (r(k) - 0.5) * 0.8) / 7.0 * TAU).sin_cos();
        v(c * (1.0 + 0.55 * r(k + 10)), 0.0, s * (0.8 + 0.5 * r(k + 20)))
    }).collect();
    let up = |y: f32, k: f32| ring.iter().map(|p| *p * k + v(0.0, y, 0.0)).collect::<Vec<_>>();
    let (top, seam, low) = (up(0.0, 1.0), up(-0.12, 0.98), up(-0.34, 0.86));
    for k in 0..7 {
        let j = (k + 1) % 7;
        m.tri(v(0.0, 0.0, 0.0), top[j], top[k], 0x4c4b49, 215, CONCRETE);
        m.tri(v(0.0, -0.34, 0.0), low[k], low[j], 0x5d5142, 240, CONCRETE);
        m.quad(top[k], top[j], seam[j], seam[k], 0x2c2b2a, 220, 0, 0, CONCRETE);
        m.quad(seam[k], seam[j], low[j], low[k], 0x7d6f5c, 240, 0, 0, CONCRETE);
    }
    m
}

/// What a palm leaves behind when it is snapped off.
fn stub() -> Mesh {
    let mut m = Mesh::default();
    m.cyl(0.0, 0.0, -0.3, 0.9, 0.24, 0.18, 7, 0x3a3029, 235, 0, WOOD);
    for k in 0..6 {
        let (s, c) = (k as f32 / 6.0 * TAU).sin_cos();
        let h = 0.35 + 0.65 * hash(k as f32, 1.0, 1851);
        m.cube(v(c * 0.1, 0.85 + h * 0.4, s * 0.1), v(0.07, h, 0.07), -k as f32, 0.12, if k % 2 == 0 { 0x8a7350 } else { 0x2c2520 }, 235, 0, 0, WOOD);
    }
    m
}

/* ---------- what it hit ---------- */

type Soot<'a> = &'a dyn Fn(Vec3) -> f32;

fn face(m: &mut Mesh, q: [Vec3; 4], col: u32, rough: u8, kind: u8, soot: Soot) {
    let n = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or(Vec3::Y);
    m.shell(&q.map(|p| (p, n, shade(col, soot(p)))), &[[0, 1, 2], [0, 2, 3]], rough, kind);
}

/// A box about `c`, `s` long each way, turned.
fn boxed(m: &mut Mesh, c: Vec3, s: Vec3, turn: Quat, col: u32, kind: u8, soot: Soot) {
    let p = |x: f32, y: f32, z: f32| c + turn * (v(x, y, z) * s * 0.5);
    for q in [
        [p(-1., 1., 1.), p(1., 1., 1.), p(1., 1., -1.), p(-1., 1., -1.)],
        [p(-1., -1., -1.), p(1., -1., -1.), p(1., -1., 1.), p(-1., -1., 1.)],
        [p(-1., -1., 1.), p(1., -1., 1.), p(1., 1., 1.), p(-1., 1., 1.)],
        [p(1., -1., -1.), p(-1., -1., -1.), p(-1., 1., -1.), p(1., 1., -1.)],
        [p(1., -1., 1.), p(1., -1., -1.), p(1., 1., -1.), p(1., 1., 1.)],
        [p(-1., -1., -1.), p(-1., -1., 1.), p(-1., 1., 1.), p(-1., 1., -1.)],
    ] {
        face(m, q, col, 230, kind, soot);
    }
}

/// A wall `w` by `h` from its lower left corner as seen from outside, with a hole in it for
/// each window (left, right, bottom, top); `pane` says which still have their glass.
#[allow(clippy::too_many_arguments)]
fn wall(m: &mut Mesh, o: Vec3, right: Vec3, w: f32, h: f32, holes: &[[f32; 4]], pane: bool, col: u32, soot: Soot) {
    let out = right.cross(Vec3::Y);
    let p = |x: f32, y: f32, d: f32| o + right * x + v(0.0, y, 0.0) - out * d;
    let mut x = 0.0;
    for &[a, b, y0, y1] in holes {
        face(m, [p(x, 0., 0.), p(a, 0., 0.), p(a, h, 0.), p(x, h, 0.)], col, 235, ADOBE, soot);
        face(m, [p(a, 0., 0.), p(b, 0., 0.), p(b, y0, 0.), p(a, y0, 0.)], col, 235, ADOBE, soot);
        face(m, [p(a, y1, 0.), p(b, y1, 0.), p(b, h, 0.), p(a, h, 0.)], col, 235, ADOBE, soot);
        let d = 0.3;
        let inner = shade(col, 0.8);
        face(m, [p(a, y0, 0.), p(b, y0, 0.), p(b, y0, d), p(a, y0, d)], inner, 235, ADOBE, soot);
        face(m, [p(a, y1, d), p(b, y1, d), p(b, y1, 0.), p(a, y1, 0.)], inner, 235, ADOBE, soot);
        face(m, [p(a, y0, 0.), p(a, y0, d), p(a, y1, d), p(a, y1, 0.)], inner, 235, ADOBE, soot);
        face(m, [p(b, y0, d), p(b, y0, 0.), p(b, y1, 0.), p(b, y1, d)], inner, 235, ADOBE, soot);
        let (c, r, g) = if pane { (0x1c242a, 40, 40) } else { (0x0c0b0a, 245, 0) };
        m.quad(p(a, y0, d), p(b, y0, d), p(b, y1, d), p(a, y1, d), c, r, g, 0, PLAIN);
        if !pane {
            // A frame hanging out of its hinges, or a shard left in the corner.
            let k = hash(o.x + a, o.y + o.z, 1861);
            if k < 0.6 {
                let c = p(a + (b - a) * (0.2 + k), y0 + (y1 - y0) * 0.45, 0.02);
                m.cube(c, v(0.06, (y1 - y0) * 0.8, 0.06), 0.0, k - 0.3, 0x6f675c, 220, 0, 0, WOOD);
            }
        }
        x = b;
    }
    face(m, [p(x, 0., 0.), p(w, 0., 0.), p(w, h, 0.), p(x, h, 0.)], col, 235, ADOBE, soot);
}

/// Bars sticking out of a broken edge, bent down by what hung on them.
fn rebar(m: &mut Mesh, a: Vec3, b: Vec3, out: Vec3, n: u32) {
    for k in 0..n {
        let r = |j: u32| hash(a.x + k as f32 * 1.7, a.y + b.z + j as f32, 1871);
        let p = a.lerp(b, (k as f32 + 0.3 + 0.4 * r(0)) / n as f32);
        let q = p + (out + v(r(1) - 0.5, -0.25 * r(2), r(3) - 0.5) * 0.5) * (0.35 + 0.5 * r(4));
        beam(m, p, q, 0.05, 0x5b3a28);
        beam(m, q, q + (out * 0.3 + v(r(5) - 0.5, -1.0, r(6) - 0.5) * 0.7) * (0.4 + 0.9 * r(7)), 0.045, 0x4a3024);
    }
}

/// Broken masonry, as deep as `up` says, in steps of `s` metres.
fn mound(m: &mut Mesh, x0: f32, z0: f32, nx: usize, nz: usize, s: f32, up: &dyn Fn(f32, f32) -> f32, soot: Soot) {
    let at = |i: usize, j: usize| {
        let (x, z) = (x0 + i as f32 * s, z0 + j as f32 * s);
        let y = up(x, z);
        v(x, if y <= 0.0 { -0.5 } else { y + (hash(x, z, 1881) - 0.4) * 0.5 * y.min(1.0) }, z)
    };
    for i in 0..nx {
        for j in 0..nz {
            let q = [at(i, j + 1), at(i + 1, j + 1), at(i + 1, j), at(i, j)];
            if q.iter().any(|p| p.y > -0.4) {
                face(m, q, [0x8f8474, 0x7d7264, 0x9b9080][(hash(i as f32, j as f32, 1882) * 2.99) as usize], 245, CONCRETE, soot);
            }
        }
    }
}

/// A block of flats, 22 by 11 metres and six floors, with a body of iron in its side: it came in low from the north-east
/// (local -z, going to -x and +z), took the corner away and stuck in the wall.
fn flats() -> Mesh {
    let mut m = Mesh::default();
    const H: f32 = 2.9;
    let one = |_: Vec3| 1.0;
    // Soot up the front from where it struck, broader and thinner the higher.
    let soot = |p: Vec3| {
        let (dx, dy) = (p.x + 4.6, p.y - 2.0);
        let wide = 5.4 + dy.max(0.0) * 0.4;
        let front = if p.z < -4.0 { 1.0 } else { 0.72 };
        let n = vnoise(p.x * 0.8 + p.z, p.y * 0.5, 1891);
        let k = (-(dx / wide).powi(2)).exp() * sstep(30.0, 9.0, dy) * front * (0.85 + 0.6 * n);
        (1.0 - 0.9 * k.min(1.0)) * (0.92 + 0.16 * vnoise(p.x * 0.3, p.y * 0.3 + p.z, 1892))
    };
    let (plaster, bare) = (0xc2ae8c, 0x9c958a);
    let rooms = [0x9db09a, 0xc09a86, 0x9aaab4, 0xc4b27c, 0xb9a6a0, 0xa9b48c];
    let x = |b: usize| -11.0 + 4.4 * b as f32;
    let flat = Quat::IDENTITY;
    for f in 0..6 {
        let y = f as f32 * H;
        // The half that still stands: front, back and end.
        for b in 3..5 {
            let near = b == 3 || f > 3 && hash(f as f32, b as f32, 1893) < 0.4;
            wall(&mut m, v(x(b + 1), y, -5.5), v(-1.0, 0.0, 0.0), 4.4, H, &[[0.7, 1.7, 0.1, 2.25], [2.4, 3.8, 0.95, 2.25]], !near, plaster, &soot);
            if f > 0 {
                // Balconies, two of them torn half off.
                let hung = b == 3 && (f == 2 || f == 3);
                let mut t = Mesh::default();
                let paint = [0x7f9a94, 0xb98d5c, 0xa7a296][(f * 2 + b) % 3];
                boxed(&mut t, v(0.0, 0.0, -0.65), v(3.5, 0.16, 1.3), flat, bare, CONCRETE, &one);
                boxed(&mut t, v(0.0, 0.5, -1.26), v(3.5, 0.95, 0.08), flat, paint, ADOBE, &one);
                for s in [-1.71, 1.71] {
                    boxed(&mut t, v(s, 0.5, -0.65), v(0.08, 0.95, 1.24), flat, paint, ADOBE, &one);
                }
                let turn = if hung { Quat::from_rotation_x(-0.5 - 0.3 * (f % 2) as f32) * Quat::from_rotation_z(0.22) } else { flat };
                m.put(t, turn, v(x(b) + 2.2, y + 0.06, -5.5));
            }
        }
        for b in 0..5 {
            // Out through the back it only got as far as this.
            if b < 2 && f < 2 || b == 0 && f == 2 {
                continue;
            }
            let low = b < 2 && f > 3;
            wall(&mut m, v(x(b), y, 5.5), v(1.0, 0.0, 0.0), 4.4, H, &[[0.6, 1.7, 0.95, 2.25], [2.6, 3.8, 0.95, 2.25]], b > 2 || b == 2 && f > 2, plaster, &soot);
            if b < 3 {
                // The same wall from inside, where its rooms are open to the street.
                wall(&mut m, v(x(b + 1), y, 5.18), v(-1.0, 0.0, 0.0), 4.4, H, &[[0.6, 1.8, 0.95, 2.25], [2.7, 3.8, 0.95, 2.25]], false, rooms[(f + b) % 6], &soot);
            }
            if low {
                rebar(&mut m, v(x(b), y + H, 5.3), v(x(b + 1), y + H, 5.3), v(0.0, 0.5, -0.4), 2);
            }
        }
        wall(&mut m, v(11.0, y, 5.5), v(0.0, 0.0, -1.0), 11.0, H, &[[2.2, 3.1, 1.1, 2.2], [7.6, 8.5, 1.1, 2.2]], f != 3, plaster, &soot);
        // Between the flats: the wall that now is the outside, and what is left of the next.
        wall(&mut m, v(2.2, y, -5.4), v(0.0, 0.0, 1.0), 10.8, H, &[[1.4, 2.3, 0.05, 2.1], [6.6, 7.5, 0.05, 2.1]], false, rooms[f], &soot);
        if f > 1 {
            boxed(&mut m, v(-2.2, y + H * 0.5, 3.4), v(0.18, H, 3.8 - 0.4 * f as f32), flat, rooms[(f + 3) % 6], ADOBE, &soot);
        }
        if f > 0 {
            wall(&mut m, v(2.1, y, 0.9), v(-1.0, 0.0, 0.0), 4.2, H, &[[1.5, 2.4, 0.05, 2.1]], false, rooms[(f + 1) % 6], &soot);
        }
        if f >= 3 {
            wall(&mut m, v(-11.0, y, 1.2 + 0.7 * (f % 2) as f32), v(0.0, 0.0, 1.0), 4.3 - 0.7 * (f % 2) as f32, H, &[[1.4, 2.4, 0.95, 2.25]], false, plaster, &soot);
        }
        // Floors. East they lie as they were built, by the hole they hang, west they have come down.
        let y = y + H - 0.12;
        boxed(&mut m, v(6.6, y, 0.0), v(8.8, 0.26, 10.9), flat, bare, CONCRETE, &soot);
        boxed(&mut m, v(0.0, y, 3.2), v(4.4, 0.26, 4.6), flat, bare, CONCRETE, &soot);
        let (down, long) = [(1.25, 4.6), (0.95, 5.4), (0.62, 5.2), (0.3, 4.6), (0.08, 3.6), (0.2, 5.8)][f];
        let turn = Quat::from_rotation_x(-down) * Quat::from_rotation_z((f as f32 * 1.7).sin() * 0.05);
        let mut t = Mesh::default();
        boxed(&mut t, v(0.0, 0.0, -long * 0.5), v(4.1, 0.24, long), flat, bare, CONCRETE, &one);
        for k in 0..3 {
            let r = |j: u32| hash(f as f32 + k as f32 * 9.0, j as f32, 1894);
            boxed(&mut t, v(r(0) * 3.0 - 1.5, 0.0, -long - 0.2), v(0.5 + r(1), 0.2, 0.7 * r(2) + 0.3), Quat::from_rotation_y(r(3) - 0.5), bare, CONCRETE, &one);
        }
        rebar(&mut t, v(-2.0, 0.0, -long), v(2.0, 0.0, -long), v(0.0, 0.0, -1.0), 7);
        // What stood in the room and has slid to the edge, or not yet.
        if down < 0.5 {
            boxed(&mut t, v(1.1, 0.42, -1.5), v(1.5, 0.45, 2.0), Quat::from_rotation_y(0.3), 0x8c5a4c, 11, &one);
            boxed(&mut t, v(-1.3, 1.05, -0.8), v(1.1, 1.9, 0.55), flat, 0x6b4a33, WOOD, &one);
        }
        m.put(t, turn, v(0.0, y, 0.95));
        if f > 1 {
            // Upstairs at the back the floors end in the air.
            let short = 1.8 + 0.5 * ((f * 3) % 4) as f32;
            boxed(&mut m, v(-6.6, y, 5.3 - short * 0.5), v(8.8, 0.26, short), Quat::from_rotation_x(-0.06 * (f % 3) as f32), bare, CONCRETE, &soot);
            rebar(&mut m, v(-10.8, y, 5.2 - short), v(-2.4, y, 5.2 - short), v(0.0, 0.0, -1.0), 11);
        }
    }
    let top = 6.0 * H;
    for (c, s) in [(v(6.6, top + 0.4, -5.4), v(8.8, 0.9, 0.22)), (v(10.9, top + 0.4, 0.0), v(0.22, 0.9, 11.0)), (v(1.0, top + 0.4, 5.4), v(20.0, 0.9, 0.22))] {
        boxed(&mut m, c, s, flat, plaster, ADOBE, &soot);
    }
    boxed(&mut m, v(6.2, top + 1.3, 2.2), v(3.0, 2.6, 3.2), flat, plaster, ADOBE, &one);
    for k in 0..3 {
        m.cyl(8.6 - k as f32 * 1.7, -3.2 + 0.4 * (k % 2) as f32, top + 0.5, top + 1.9, 0.62, 0.62, 10, [0xb9b5aa, 0x5f7f92, 0xb9b5aa][k], 170, 20, WORN);
    }
    beam(&mut m, v(3.2, top, -1.0), v(2.4, top + 3.6, -1.5), 0.07, 0x8b9296);
    // The corner that came down: floors one on another, the roof on top.
    for k in 0..6 {
        let r = |j: u32| hash(k as f32, j as f32, 1895);
        let turn = Quat::from_rotation_y((r(0) - 0.5) * 0.4) * Quat::from_rotation_x(-0.16 - 0.1 * r(1)) * Quat::from_rotation_z(0.1 + 0.12 * r(2));
        let c = v(-9.6 + r(3) * 0.8, 0.7 + 0.62 * k as f32, -2.6 - 0.9 * r(4));
        boxed(&mut m, c, v(4.4, 0.24, 6.6 - 0.5 * r(5)), turn, shade(bare, 0.85 + 0.2 * r(6)), CONCRETE, &soot);
        rebar(&mut m, c + turn * v(-2.1, 0.0, -3.1), c + turn * v(2.1, 0.0, -3.1), v(0.0, 0.0, -1.0), 5);
        boxed(&mut m, c + turn * v(r(7) * 2.0 - 1.0, 0.36, -1.5 + 3.0 * r(8)), v(1.6, 0.4, 0.3), turn * Quat::from_rotation_y(r(9) * 3.0), rooms[k], ADOBE, &soot);
    }
    // Slabs leaning on the iron.
    for (c, long, tilt, roll) in [(v(-5.2, 6.4, -0.6), 7.2, -0.86, 0.06), (v(-3.0, 4.4, -3.6), 5.0, -1.08, -0.34)] {
        let turn = Quat::from_rotation_x(tilt) * Quat::from_rotation_z(roll);
        boxed(&mut m, c, v(3.6, 0.26, long), turn, bare, CONCRETE, &soot);
        rebar(&mut m, c + turn * v(-1.7, 0.0, -long * 0.5), c + turn * v(1.7, 0.0, -long * 0.5), turn * v(0.0, 0.0, -1.0), 6);
    }
    let going = GOING;
    // Rubble round it, and thrown on through the back.
    mound(&mut m, -14.8, -11.2, 18, 15, 0.85, &|x, z| 2.9 * (1.0 - ((x + 7.4) / 7.0).powi(2) - ((z + 4.6) / 6.2).powi(2)), &soot);
    let fan = |x: f32, z: f32| {
        let (dx, dz) = (x + 7.4, z - 4.6);
        let (u, w) = (dx * going.x + dz * going.z, dz * going.x - dx * going.z);
        (2.5 * sstep(11.0, 0.0, u) * sstep(-1.0, 0.6, u) * (1.0 - (w / (3.0 + u.max(0.0) * 0.35)).powi(2))) - 0.12
    };
    mound(&mut m, -18.0, 4.0, 17, 12, 0.85, &fan, &one);
    for k in 0..190u32 {
        let r = |j: u32| hash(k as f32 * 1.3, j as f32, 1896);
        let big = 0.16 + 0.95 * r(0).powi(4);
        let (c, col) = if k % 5 < 3 {
            // Behind: further the lighter.
            let (u, w) = (0.5 + 13.0 * r(1).powf(1.5), (r(2) - 0.5) * (5.5 + 7.0 * r(1)));
            let (x, z) = (-7.4 + going.x * u - going.z * w * 0.9, 5.4 + going.z * u + going.x * w * 0.9);
            (v(x, fan(x, z).max(0.0) + big * 0.2, z.max(5.8)), [plaster, bare, 0x857868][(r(3) * 2.99) as usize])
        } else {
            let (x, z) = (-14.0 + 17.0 * r(1), -5.6 - 6.4 * r(2).powf(1.4));
            let up = 2.9 * (1.0 - ((x + 7.4) / 7.0).powi(2) - ((z + 4.6) / 6.2).powi(2));
            (v(x, up.max(0.0) + big * 0.25, z), shade([plaster, bare, 0x857868][(r(3) * 2.99) as usize], 0.55))
        };
        boxed(&mut m, c, v(big * 1.5, big * 0.6, big), Quat::from_rotation_y(r(4) * TAU) * Quat::from_rotation_x(r(5) * 1.2 - 0.6), col, CONCRETE, &one);
    }
    m
}

/// A house after the blast (from local -z): its front gone, the rest burnt out and pushed over backwards.
fn husk(two: bool) -> Mesh {
    let mut m = Mesh::default();
    let seed = if two { 1902 } else { 1901 };
    let r = |k: u32, j: u32| hash(k as f32, j as f32, seed);
    let high = if two { 5.6 } else { 3.3 };
    let col = if two { 0xb39d7c } else { 0xc0ab8a };
    // Black where the fire came through, paler at the back.
    let soot = |p: Vec3| (0.3 + 0.5 * sstep(-3.5, 4.5, p.z) + 0.35 * vnoise(p.x * 0.9 + p.z, p.y * 0.9, seed)) * (1.0 - 0.35 * sstep(1.0, 4.0, p.y));
    // Each wall in upright strips, broken off at their own heights and leaning the way of the blast.
    let mut row = |a: Vec3, b: Vec3, n: u32, key: u32, up: &dyn Fn(f32) -> f32, lean: f32| {
        let (d, long) = ((b - a).normalize(), a.distance(b) / n as f32);
        let yaw = Quat::from_rotation_y(-d.z.atan2(d.x));
        for k in 0..n {
            let t = (k as f32 + 0.5) / n as f32;
            let h = (high * up(t) * (0.8 + 0.4 * vnoise(t * 7.0, key as f32, seed))).clamp(0.3, high);
            let hole = high > 3.0 && k % 4 == 2;
            let turn = Quat::from_rotation_x(lean);
            let foot = a.lerp(b, t);
            for (y0, y1) in if hole && h > 2.4 { vec![(0.0, 1.0), (2.2, h)] } else { vec![(0.0, h)] } {
                boxed(&mut m, foot + turn * v(0.0, (y0 + y1) * 0.5, 0.0), v(long + 0.01, y1 - y0, 0.34), turn * yaw, col, ADOBE, &soot);
            }
        }
    };
    row(v(-4.0, 0.0, 3.2), v(4.0, 0.0, 3.2), 14, 1, &|t| 0.95 - 0.5 * (t - 0.4).abs(), 0.15);
    row(v(-3.9, 0.0, -3.2), v(-3.9, 0.0, 3.0), 11, 2, &|t| 0.12 + 0.95 * t, 0.12);
    row(v(3.9, 0.0, -3.2), v(3.9, 0.0, 3.0), 11, 3, &|t| 0.05 + 0.8 * t * t, 0.12);
    row(v(-4.0, 0.0, -3.3), v(4.0, 0.0, -3.3), 14, 4, &|t| 0.1 + 0.3 * (t - 0.6).abs(), 0.3);
    // Roof beams, charred, down from the back wall.
    for k in 0..7 {
        let x = -3.4 + 1.1 * k as f32;
        let y = high * (0.5 + 0.35 * r(k, 20));
        beam(&mut m, v(x, y, 3.0 + 0.5 * r(k, 21)), v(x + r(k, 22) * 1.6 - 0.8, 0.25, -2.6 + 3.0 * r(k, 23)), 0.17, 0x1d1917);
    }
    mound(&mut m, -4.4, -3.6, 9, 13, 1.0, &|x, z| 0.95 * (1.0 - (x / 4.6).powi(2)) * (1.0 - ((z - 1.6) / 5.6).powi(2)) - 0.1, &|p| 0.45 + 0.4 * sstep(0.0, 6.0, p.z));
    for k in 0..34 {
        // Thrown out behind it.
        let big = 0.14 + 0.5 * r(k, 30).powi(3);
        let c = v((r(k, 31) - 0.5) * 9.0, big * 0.25, 3.6 + 6.5 * r(k, 32).powf(1.6));
        boxed(&mut m, c, v(big * 1.5, big * 0.6, big), Quat::from_rotation_y(r(k, 33) * TAU) * Quat::from_rotation_x(r(k, 34) - 0.5), shade(col, 0.5 + 0.4 * r(k, 35)), ADOBE, &|_| 1.0);
    }
    m
}

/// An oil tank knocked off its saddles, stove in where the blast took it (from local -z) and burst at one end.
fn oiltank() -> Mesh {
    let mut m = Mesh::default();
    let (n, rows) = (22, 9);
    let at = |i: usize, k: usize, thin: f32| {
        let (s, c) = (k as f32 / n as f32 * TAU).sin_cos();
        let x = -4.2 + 8.4 * i as f32 / rows as f32;
        let dent = 1.05 * (-((x - 0.7) / 1.9).powi(2)).exp() * (-(c + 0.85).max(0.0) * 2.4).exp();
        let r = 2.35 - thin + 0.09 * ((i * 5 + k * 3) as f32).sin();
        let end = if i == rows { 0.5 * hash(k as f32, 2.0, 1911) } else { 0.0 };
        v(x + end, 2.2 + s * r * (1.0 - 0.06 * c), c * (r - dent) + 0.12 * x * x * 0.08)
    };
    let tone = |p: Vec3| shade(0xa79c86, 0.45 + 0.5 * sstep(-2.4, 1.6, p.z + 0.8 * (vnoise(p.x, p.y, 1912) - 0.5)));
    for i in 0..rows {
        for k in 0..n {
            let j = (k + 1) % n;
            let mid = (at(i, k, 0.0) + at(i + 1, j, 0.0)) * 0.5;
            m.quad(at(i, k, 0.0), at(i + 1, k, 0.0), at(i + 1, j, 0.0), at(i, j, 0.0), tone(mid), 185, 30, 0, WORN);
            m.quad(at(i, j, 0.06), at(i + 1, j, 0.06), at(i + 1, k, 0.06), at(i, k, 0.06), 0x17140f, 235, 0, 0, PLAIN);
        }
    }
    for k in 0..n {
        let (a, b, c) = (at(0, k, 0.0), at(0, (k + 1) % n, 0.0), v(-4.75, 2.2, 0.1));
        m.tri(a, b, c, 0x9b8f78, 190, WORN);
        // Its seam split open in teeth.
        if k % 2 == 0 {
            let (p, q) = (at(rows, k, 0.0), at(rows, (k + 1) % n, 0.0));
            let tip = (p + q) * 0.5 + v(0.8, 0.0, 0.0) + ((p + q) * 0.5 - v(4.2, 2.2, 0.0)) * 0.3;
            m.tri(p, q, tip, 0x57493a, 180, WORN);
            m.tri(q, p, tip, 0x2b241d, 200, WORN);
        }
    }
    for x in [-2.6, 2.2] {
        m.cube(v(x, 0.35, -2.9), v(0.7, 0.8, 2.6), 0.12, 0.3, 0x8d877b, 235, 0, 0, CONCRETE);
    }
    for (a, b) in [(v(-3.4, 0.3, -3.4), v(-0.4, 0.9, -3.7)), (v(-0.4, 0.9, -3.7), v(1.4, 0.2, -4.4)), (v(3.6, 4.6, 0.8), v(5.6, 0.3, 2.6))] {
        beam(&mut m, a, b, 0.2, 0x6d4630);
    }
    for k in 0..7 {
        beam(&mut m, v(-3.2 + 0.02 * k as f32, 0.7 + 0.5 * k as f32, 2.55), v(-2.6, 0.7 + 0.5 * k as f32, 2.55), 0.05, 0x7b5a40);
    }
    m
}

/// Which way the piece in the flats was going.
const GOING: Vec3 = Vec3::new(-0.5, 0.0, 0.866);

/// Grid, seed, half sizes, the break, cracks, and how it lies.
type Lump = (usize, u32, Vec3, Option<(Vec3, f32)>, u32, Quat, Vec3);

fn great() -> [(&'static str, Vec<Lump>); 4] {
    let cut = |x, y, z, h| Some((v(x, y, z).normalize(), h));
    [
        // It broke when it struck: the halves lie apart, their breaks facing each other.
        ("scar:iron0", vec![
            (30, 1921, v(6.6, 4.9, 6.2), cut(0.16, 0.3, -1.0, 2.4), 5, Quat::from_rotation_y(0.25) * Quat::from_rotation_x(-0.16), v(0.5, 1.6, 2.4)),
            (22, 1931, v(4.4, 3.4, 4.2), cut(-0.2, 0.2, 1.0, 0.9), 3, Quat::from_rotation_y(-0.35) * Quat::from_rotation_x(0.3), v(-1.6, 0.7, -4.4)),
            (14, 1941, v(2.3, 1.7, 2.0), cut(-1.0, 0.4, 0.1, 0.7), 2, Quat::from_rotation_z(-0.4), v(6.6, 0.8, -2.6)),
        ]),
        ("scar:iron1", vec![
            (24, 1961, v(3.9, 2.9, 4.4), cut(1.0, 0.35, -0.3, 1.6), 5, Quat::IDENTITY, Vec3::ZERO),
            (12, 1966, v(1.7, 1.3, 1.9), Some((v(-1.0, 0.1, 0.0), 0.4)), 1, Quat::from_rotation_y(0.7), v(3.9, -0.3, 0.7)),
        ]),
        ("scar:iron3", vec![
            (24, 1971, v(4.3, 2.4, 3.4), cut(0.1, 0.9, -0.55, 1.5), 6, Quat::IDENTITY, Vec3::ZERO),
            (12, 1976, v(1.4, 1.2, 1.5), None, 0, Quat::from_rotation_z(0.5), v(-4.0, -0.2, -1.6)),
        ]),
        // What lies in the flats.
        ("scar:iron4", vec![(22, 1951, v(3.5, 2.9, 3.9), cut(0.55, 0.45, -0.7, 2.7), 7, Quat::from_rotation_y(GOING.x.atan2(GOING.z)) * Quat::from_rotation_x(0.22), v(-5.6, 2.5, -4.3))]),
    ]
}

/// The great pieces near, at half and at a quarter of the grid, one after the other.
pub fn forge() -> (Vec<ModelVertex>, Vec<u32>) {
    let (mut verts, mut idx) = (Vec::new(), Vec::new());
    for (_, lumps) in great() {
        let mut m = Mesh::default();
        for far in 0..3 {
            for &(n, seed, size, cut, cracks, turn, by) in &lumps {
                m.put(iron(n >> far, seed, size, cut.as_slice(), cracks, [0.03, 0.1, 0.25][far]), turn, by);
            }
        }
        let (v, i) = m.open();
        verts.extend(v);
        idx.extend(i);
    }
    (verts, idx)
}

/// Where `forge` puts them, without making them: only a map with crashes wants the shapes.
pub fn great_ones(out: &mut Models) -> (usize, usize) {
    let (mut verts, mut idx) = (0, 0);
    for (id, lumps) in great() {
        let from = verts;
        let levels = [0, 1, 2].map(|far| {
            let first = idx;
            for &(n, seed, _, cut, cracks, ..) in &lumps {
                let (n, bits) = (n >> far, (0..cracks).map(|k| long(k, seed) as usize).sum::<usize>());
                verts += 10 * (n + 1) * (n + 2) * if cut.is_some() { 2 } else { 1 } + bits * 4;
                idx += 60 * n * n + bits * 6;
            }
            (first as u32, (idx - first) as u32)
        });
        let reach = lumps.iter().map(|l| l.6.length() + l.2.max_element() * 1.45).fold(0.0, f32::max);
        out.known(id, levels, from as i32, [0.25, 0.7], reach);
    }
    (verts, idx)
}

pub fn add_models(out: &mut Models) {
    for n in 0..3 {
        add(out, scree(n), &format!("scar:scree{n}"));
        add(out, asphalt(n), &format!("scar:asphalt{n}"));
        let cut = (v(0.6, 0.7, 0.4 - 0.5 * n as f32).normalize(), 0.42);
        add(out, iron(6, 1981 + n * 5, v(0.9, 0.62, 0.72), &[cut], 0, 0.0), &format!("scar:shard{n}"));
    }
    for n in 0..5 {
        add(out, slab(n), &format!("scar:slab{n}"));
    }
    for (n, col) in [0x5a3a2a, 0x47403a].into_iter().enumerate() {
        let mut car = crate::motors::parked(n == 1, col);
        car.gut();
        add(out, car, &format!("scar:wreck{n}"));
    }
    add(out, stub(), "scar:stub");
    add(out, flats(), "mark:flats");
    add(out, husk(false), "mark:husk");
    add(out, husk(true), "mark:husk2");
    add(out, oiltank(), "mark:oiltank");
}

/* ---------- where it all lies ---------- */

pub struct Thing {
    pub id: String,
    pub at: Vec3,
    pub scale: Vec3,
    pub turn: Quat,
    pub tint: [f32; 4],
}

/// `free`: nothing built within so many metres. `road`: metres in from the edge of a street.
pub fn things(scars: &[Scar], w: &World, free: &dyn Fn(f32, f32, f32) -> bool, road: &dyn Fn(f32, f32) -> f32) -> Vec<Thing> {
    let mut out = Vec::new();
    let mut put = |id: String, at: Vec3, scale: Vec3, turn: Quat, tint: [f32; 4]| out.push(Thing { id, at, scale, turn, tint });
    // Turned so that its +z looks along a heading on the ground.
    let facing = |d: [f32; 2]| Quat::from_rotation_y(d[0].atan2(d[1]));
    for (i, s) in scars.iter().enumerate() {
        let r = |k: u32, j: u32| hash(s.at[0] + k as f32 * 1.37, s.at[1] + j as f32 * 2.11, 2001);
        let on = |p: [f32; 2]| w.height(p[0], p[1]);
        if !s.house {
            let p = s.spot(s.r * if i == 0 { 0.12 } else { 0.18 }, 0.0);
            put(format!("scar:iron{i}"), v(p[0], on(p) - 0.2, p[1]), Vec3::ONE, facing(s.way), [1.0, 1.0, 1.0, 3.0]);
            // Beds of rock, bent up and laid over outwards all round but for the way it came: a few
            // great ones, the rest of middling and small size, rubble in the gaps.
            let n = (s.r * 6.4) as u32;
            for k in 0..n {
                let a = (k as f32 + r(k, 1) * 0.8 - n as f32 * 0.5) / n as f32 * TAU * 0.84;
                let ahead = 0.5 + 0.5 * a.cos();
                let kind = k % 7;
                let e = match kind {
                    0 => 1.0 + 0.12 * r(k, 3),
                    1 | 3 => 0.94 + 0.3 * r(k, 3),
                    _ => 0.9 + 0.55 * r(k, 3),
                };
                let p = s.spot(a.cos() * s.r * e * 1.16, a.sin() * s.r * e);
                let away = facing([p[0] - s.at[0], p[1] - s.at[1]]);
                let big = (0.62 + 0.38 * ahead) * (s.r / 14.0).sqrt();
                let size = big * match kind {
                    0 => 1.9 + 0.7 * r(k, 2),
                    1 | 3 => 1.05 + 0.4 * r(k, 2),
                    2 | 5 => 1.0 + 0.4 * r(k, 2),
                    _ => 0.42 + 0.3 * r(k, 2),
                };
                if s.off_plot(p[0], p[1]) < size || !free(p[0], p[1], 1.0) || road(p[0], p[1]) > -0.5 {
                    continue;
                }
                let turn = Quat::from_rotation_y((r(k, 5) - 0.5) * 2.8);
                if kind == 2 || kind == 5 {
                    put(format!("scar:scree{}", (r(k, 7) * 2.99) as u32), v(p[0], on(p), p[1]), Vec3::splat(size), turn, [0.8, 0.76, 0.7, 3.0]);
                    continue;
                }
                let tone = if r(k, 6) < 0.25 { 0.5 } else { 0.78 + 0.22 * r(k, 8) };
                let tilt = if kind == 0 { 0.4 + 0.5 * r(k, 4) } else { 0.2 + 1.0 * r(k, 4) };
                put(format!("scar:slab{}", (r(k, 7) * 4.99) as u32), v(p[0], on(p) + size * 0.12, p[1]), Vec3::splat(size), away * Quat::from_rotation_x(tilt) * turn, [tone, tone * 0.97, tone * 0.93, 3.0]);
            }
        }
        // Blocks flung out, the big ones near, all of them ahead and to the sides.
        for k in 100..100 + (s.r * 4.0) as u32 {
            let a = (r(k, 1) - 0.5) * TAU * 0.86;
            let e = 1.25 + 3.0 * r(k, 2).powf(1.6) * (0.5 + 0.5 * a.cos()).max(0.35);
            let p = s.spot(a.cos() * s.r * e, a.sin() * s.r * e);
            let size = (0.16 + 0.75 * r(k, 3).powi(3)) * (1.7 / e).min(1.1);
            if s.off_plot(p[0], p[1]) < 0.8 || !free(p[0], p[1], size + 0.4) || road(p[0], p[1]) > -size {
                continue;
            }
            put(crate::boulders::id(p[0], p[1]).to_owned(), v(p[0], on(p) - size * 0.12, p[1]), Vec3::splat(size), Quat::from_rotation_y(r(k, 4) * TAU) * Quat::from_rotation_x(r(k, 5) - 0.5), [0.72, 0.69, 0.66, 3.0]);
        }
        if s.cliff {
            // The furrow through the cliff is choked with what fell in behind it.
            for k in 200..226 {
                let u = -s.r * 1.9 - (s.len - s.r * 2.2) * r(k, 1);
                let p = s.spot(u, (r(k, 2) - 0.5) * s.w * 1.9);
                let size = 0.5 + 1.1 * r(k, 3).powi(2);
                put(crate::boulders::id(p[0], p[1]).to_owned(), v(p[0], on(p) - size * 0.1, p[1]), Vec3::splat(size), Quat::from_rotation_y(r(k, 4) * TAU) * Quat::from_rotation_x(r(k, 5) * 0.8 - 0.4), [0.8, 0.77, 0.73, 3.0]);
            }
        }
        // Palms snapped off and laid down away from it, burnt black near by.
        for k in 300..300 + if s.cliff { 34 } else if i == 0 { 26 } else { 9 } {
            let a = (r(k, 1) - 0.5) * if s.cliff { 2.3 } else { 5.0 };
            let e = 1.6 + if s.cliff { 2.4 } else { 1.8 } * r(k, 2);
            let p = s.spot(a.cos() * s.r * e, a.sin() * s.r * e);
            if s.off_plot(p[0], p[1]) < 2.5 || !free(p[0], p[1], 2.0) || road(p[0], p[1]) > -1.0 {
                continue;
            }
            let away = [p[0] - s.at[0] + s.way[0] * s.r, p[1] - s.at[1] + s.way[1] * s.r];
            let l = away[0].hypot(away[1]).max(0.1);
            let size = 0.75 + 0.35 * r(k, 3);
            put("scar:stub".to_owned(), v(p[0], on(p), p[1]), Vec3::splat(size), facing(away) * Quat::from_rotation_x(0.25), [1.0, 1.0, 1.0, 3.0]);
            let far = [p[0] + away[0] / l * 0.5, p[1] + away[1] / l * 0.5];
            let head = [p[0] + away[0] / l * 5.0, p[1] + away[1] / l * 5.0];
            // Lying on the ground from stump to crown.
            let fall = ((on(head) - on(far)) / 4.5).atan();
            let black = 0.1 + if s.cliff { 0.5 } else { 0.22 } * sstep(1.7, 3.8, e);
            put(["tree:palm", "tree:palm2", "tree:date"][(r(k, 4) * 2.99) as usize].to_owned(), v(far[0], on(far) + 0.35, far[1]), Vec3::splat(size), facing(away) * Quat::from_rotation_y((r(k, 5) - 0.5) * 0.35) * Quat::from_rotation_x(FRAC_PI_2 - 0.06 - fall), [black * 1.1, black * 0.8, black * 0.62, 1.0]);
        }
        // Streets it ploughed up: slabs of asphalt on both banks of the furrow and round the crater.
        for k in 400..520 {
            if k % 3 == 0 {
                // Where the hole itself broke the edge off a street.
                let a = r(k, 1) * TAU;
                let e = 1.1 + 1.1 * r(k, 2);
                let p = s.spot(a.cos() * s.r * e, a.sin() * s.r * e);
                if road(p[0], p[1]) > -0.8 && (-0.5..2.0).contains(&s.broken(p[0], p[1])) && s.off_plot(p[0], p[1]) > 1.5 && free(p[0], p[1], 0.8) {
                    let size = 0.5 + 0.6 * r(k, 3);
                    put(format!("scar:asphalt{}", k / 3 % 3), v(p[0], on(p) + 0.15 * size, p[1]), Vec3::splat(size), facing([p[0] - s.at[0], p[1] - s.at[1]]) * Quat::from_rotation_x(0.12 + 0.6 * r(k, 4)) * Quat::from_rotation_y(r(k, 5) * TAU), [0.8, 0.8, 0.8, 3.0]);
                }
                continue;
            }
            let (u, side) = (-s.len * r(k, 1) * 0.95 + s.r * 0.4, if k % 2 == 0 { 1.0 } else { -1.0 });
            let across = if u > -s.r * 0.6 { s.r * (1.05 + 0.3 * r(k, 2)) } else { s.w * (0.75 + 0.6 * r(k, 2)) * (0.45 + 0.55 * sstep(-s.len, -s.len * 0.35, u)) };
            let p = s.spot(u, side * across);
            if road(p[0], p[1]) < -0.6 || s.off_plot(p[0], p[1]) < 1.5 || !free(p[0], p[1], 0.8) {
                continue;
            }
            let out = s.spot(u, side * (across + 1.0));
            let size = 0.6 + 0.7 * r(k, 3);
            put(format!("scar:asphalt{}", k % 3), v(p[0], on(p) + 0.2 * size, p[1]), Vec3::splat(size), facing([out[0] - p[0], out[1] - p[1]]) * Quat::from_rotation_x(0.15 + 0.75 * r(k, 4)) * Quat::from_rotation_y(r(k, 5) * TAU), [1.0, 1.0, 1.0, 3.0]);
        }
        // Cars caught on the street.
        let mut cars = if s.cliff { 1 } else if i == 0 { 9 } else { 5 };
        let mut wrecks: Vec<[f32; 2]> = Vec::new();
        for k in 500..690 {
            let a = r(k, 1) * TAU;
            let e = 1.45 + 2.0 * r(k, 2);
            let p = s.spot(a.cos() * s.r * e, a.sin() * s.r * e);
            if cars == 0 || road(p[0], p[1]) < -2.6 || road(p[0], p[1]) > 1.2 || s.torn(p[0], p[1]) < 1.0 || wrecks.iter().any(|o| (o[0] - p[0]).hypot(o[1] - p[1]) < 4.5) || s.off_plot(p[0], p[1]) < 3.5 || !free(p[0], p[1], 2.6) {
                continue;
            }
            cars -= 1;
            wrecks.push(p);
            let away = facing([p[0] - s.at[0], p[1] - s.at[1]]) * Quat::from_rotation_y(FRAC_PI_2 + (r(k, 3) - 0.5) * 0.9);
            let (roll, up) = [(0.0, -0.14), (PI, 1.42), (FRAC_PI_2, 0.84)][k as usize % 3];
            put(format!("scar:wreck{}", cars % 2), v(p[0], on(p) + up, p[1]), v(1.0, 0.94, 1.0), away * Quat::from_rotation_z(roll), [1.0, 1.0, 1.0, 3.0]);
        }
        // The houses around lose the corner that faced it.
        for (k, c) in w.civ.iter().enumerate().filter(|(_, c)| !s.cliff && (c.x - s.at[0]).hypot(c.z - s.at[1]) < s.r * 1.6 + 22.0) {
            let (sin, cos) = c.rot.sin_cos();
            let corner = |a: f32, b: f32| [c.x + a * c.w * 0.5 * cos - b * c.d * 0.5 * sin, c.z + a * c.w * 0.5 * sin + b * c.d * 0.5 * cos];
            let p = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| corner(a, b)).into_iter().min_by(|a, b| (a[0] - s.at[0]).hypot(a[1] - s.at[1]).total_cmp(&(b[0] - s.at[0]).hypot(b[1] - s.at[1]))).unwrap_or(s.at);
            let size = 0.6 + 0.35 * r(k as u32, 60);
            put(format!("rubble:town:{}", k % 3), v(p[0], on(p) - 0.05, p[1]), v(size, size * 1.3, size), Quat::from_rotation_y(r(k as u32, 61) * TAU), [0.7, 0.67, 0.64, 3.05]);
        }
        // Splinters of the iron: thick round the plot, a few further out.
        for k in 700..700 + if i == 0 { 34 } else { 20 } {
            let near = k % 3 > 0;
            let p = if near {
                let (s1, c1) = (r(k, 1) * TAU).sin_cos();
                [s.plot[0] + c1 * (3.0 + 5.5 * r(k, 2)), s.plot[1] + s1 * (3.0 + 5.5 * r(k, 2))]
            } else {
                let (s1, c1) = ((r(k, 1) - 0.5) * 4.6).sin_cos();
                s.spot(c1 * s.r * (1.1 + 1.2 * r(k, 2)), s1 * s.r * (1.1 + 1.2 * r(k, 2)))
            };
            let size = 0.2 + 0.75 * r(k, 3).powi(3);
            // Small ones only where a machine may be put.
            let size = if s.off_plot(p[0], p[1]) < 0.6 { size.min(0.3) } else { size };
            if free(p[0], p[1], 0.5) {
                put(format!("scar:shard{}", k % 3), v(p[0], on(p) + size * 0.18, p[1]), Vec3::splat(size), Quat::from_rotation_y(r(k, 4) * TAU) * Quat::from_rotation_x(r(k, 5) - 0.5), [1.0, 1.0, 1.0, 3.0]);
            }
        }
    }
    out
}

/// Where a thread of smoke still rises: its foot, how broad, how high and how thick.
pub fn smokes(id: &str, w: &World) -> Vec<(Vec3, [f32; 3])> {
    of(id).iter().flat_map(|s| {
        let at = |u: f32, side: f32, up: f32| { let p = s.spot(u, side); v(p[0], w.height(p[0], p[1]) + up, p[1]) };
        if s.house {
            vec![(at(s.r * 1.5, 0.0, 7.0), [3.0, 15.0, 0.34])]
        } else if s.r > 11.0 {
            vec![(at(-s.r * 0.3, 2.0, 1.2), [3.4, 19.0, 0.2]), (at(s.r * 0.75, -3.0, 2.0), [2.4, 12.0, 0.16])]
        } else {
            vec![(at(s.r * 0.3, 1.0, 2.0), [2.4, 13.0, 0.16])]
        }
    }).collect()
}

/// What the cracks in the iron light up after dark: place, strength and reach.
pub fn embers(id: &str, w: &World) -> Vec<([f32; 3], f32, f32)> {
    of(id).iter().map(|s| {
        let p = s.spot(if s.house { s.r * 0.75 } else { -s.r * 0.1 }, 0.0);
        ([p[0], w.height(p[0], p[1]) + s.r * 0.3, p[1]], s.r * 2.6, s.r * 1.7)
    }).collect()
}
