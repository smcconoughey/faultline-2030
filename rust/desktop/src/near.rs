//! Light of all that moves on a night map: headlights, fires, ships' decks,
//! work lights, and the shadows vehicles throw in it. Painted anew every frame
//! round the camera into the lower part of the texture of `night.rs`, so any
//! number of them costs the shader one lookup.
//!
//! A texel holds how bright, that times the hue (0 fire, 0.5 lamp, 1 daylight),
//! and that times the way it comes from, x and z. Less than nothing is a shadow:
//! so much is taken off the street light there.
use crate::land::half_float;
use crate::night::{put, Fittings, Lights};
use eframe::egui_wgpu::wgpu;
use glam::{Mat4, Vec3};
use std::collections::HashMap;
use std::sync::Arc;

/// Texels to a side, and metres to a texel.
pub const N: usize = 288;
pub const T: f32 = 0.75;
/// Where the picture runs out, light fades over this many.
const RIM: f32 = 12.0;

/// What gives light this frame, and what stands in it.
#[derive(Default)]
pub struct Scene {
    pub glows: Vec<Glow>,
    pub hulls: Vec<Hull>,
    pub camps: Vec<Camp>,
    /// Where strikes have put the street lights out, all so far.
    pub dark: Vec<[f32; 2]>,
}

/// One light. It fades in when its key is new and out when that is gone.
#[derive(Clone, Copy)]
pub struct Glow {
    pub key: u64,
    /// Height over the ground, not the sea.
    pub p: Vec3,
    /// Way of a headlight, zero for a lamp or a fire.
    pub way: Vec3,
    pub hue: f32,
    /// Brightness right below a lamp, or in the middle of a beam.
    pub k: f32,
    pub r: f32,
}

/// A vehicle: middle, heading, half its width, back and front, height.
#[derive(Clone, Copy)]
pub struct Hull {
    pub x: f32,
    pub z: f32,
    pub fwd: Vec3,
    pub wide: f32,
    pub ends: [f32; 2],
    pub top: f32,
}

/// A finished base building.
pub struct Camp {
    pub id: u64,
    pub at: Mat4,
    pub fit: Arc<Fittings>,
}

pub const FIRE: f32 = 0.0;
pub const LAMP: f32 = 0.5;

impl Scene {
    /// A vehicle at `at` on the ground: its headlights, dipped to a glimmer
    /// while it stands, and the shadow of its hull.
    pub fn vehicle(&mut self, id: u32, at: Vec3, fwd: Vec3, foot: [f32; 3], top: f32, moving: f32) {
        self.hulls.push(Hull { x: at.x, z: at.z, fwd, wide: foot[0], ends: [foot[1], foot[2]], top });
        let nose = Vec3::new(at.x, 0.9, at.z) + fwd * (foot[2] + 0.3);
        let key = u64::from(id) << 2;
        self.glows.push(Glow { key, p: nose + fwd * 0.5, way: Vec3::ZERO, hue: 0.45, k: 0.5, r: 2.8 });
        if moving > 0.02 {
            self.glows.push(Glow { key: key | 1, p: nose, way: fwd, hue: 0.52, k: 2.8 * moving.min(1.0), r: 12.0 + foot[2] * 1.6 });
        }
    }

    /// Working lights along a ship's deck, half her length `len`.
    pub fn ship(&mut self, id: u32, at: Vec3, fwd: Vec3, len: f32) {
        let n = if len > 4.0 { 3 } else { 1 };
        for i in 0..n {
            let s = if n == 1 { 0.0 } else { (i as f32 - 1.0) * 0.55 * len };
            let p = Vec3::new(at.x, at.y + 3.2, at.z) + fwd * s;
            self.glows.push(Glow { key: u64::from(id) << 2 | 1 << 40 | i, p, way: Vec3::ZERO, hue: 0.45, k: 0.9, r: 6.0 + len * 0.45 });
        }
    }

    /// Something burning, `r` across; `key` as of [`spot`] if it stays where it is.
    pub fn fire(&mut self, key: u64, p: Vec3, r: f32, level: f32, time: f32) {
        let own = (key % 97) as f32;
        // It breathes rather than flickers: whole streets go with it.
        let beat = 0.9 + 0.07 * (time * 2.3 + own).sin() + 0.05 * (time * 5.1 + own * 1.7).sin();
        let p = Vec3::new(p.x, 3.2 + r * 0.4, p.z);
        self.glows.push(Glow { key, p, way: Vec3::ZERO, hue: FIRE, k: (2.5 + r * 0.5).min(4.2) * level * beat, r: ((13.0 + r * 4.0).min(30.0) * 4.0).round() * 0.25 });
    }
}

/// The key of a fire that has no other name than its place.
pub fn spot(p: Vec3) -> u64 {
    1 << 41 | u64::from((p.x * 2.0).round() as i32 as u16) << 16 | u64::from((p.z * 2.0).round() as i32 as u16)
}

/// What a light that stays put throws on the ground, walls and all.
struct Stamp {
    p: Vec3,
    r: f32,
    walls: u32,
    at: [i32; 2],
    w: usize,
    /// Strength, and that times the way.
    v: Vec<[f32; 3]>,
}

struct Fade {
    glow: Glow,
    level: f32,
    on: bool,
    stamp: Option<Stamp>,
}

pub struct Near {
    px: Vec<[f32; 4]>,
    /// How much of a texel a hull stands on.
    hull: Vec<f32>,
    fades: HashMap<u64, Fade>,
    /// What gets through along each ray of the beam at hand.
    rays: Vec<f32>,
    /// Texels touched last time.
    was: [usize; 4],
    out: Vec<[u16; 4]>,
}

impl Default for Near {
    fn default() -> Self {
        Self { px: vec![[0.0; 4]; N * N], hull: vec![0.0; N * N], fades: HashMap::new(), rays: Vec::new(), was: [0, 0, N, N], out: Vec::new() }
    }
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The part of the map the picture covers, in its own texels from the map's middle.
#[derive(Clone, Copy)]
struct Pane {
    x: i32,
    z: i32,
    /// What of it is seen: x and z from, x and z to.
    seen: [usize; 4],
}

impl Pane {
    /// Texels within `r` of a point that are seen.
    fn around(&self, x: f32, z: f32, r: f32) -> [usize; 4] {
        let lo = |v: f32, o: i32, a: usize| (((v - r) / T).floor() as i32 - o).clamp(a as i32, N as i32) as usize;
        let hi = |v: f32, o: i32, b: usize| (((v + r) / T).ceil() as i32 - o).clamp(0, b as i32) as usize;
        [lo(x, self.x, self.seen[0]), lo(z, self.z, self.seen[1]), hi(x, self.x, self.seen[2]), hi(z, self.z, self.seen[3])]
    }
    fn world(&self, i: usize, j: usize) -> (f32, f32) {
        (((self.x + i as i32) as f32 + 0.5) * T, ((self.z + j as i32) as f32 + 0.5) * T)
    }
    fn index(&self, x: f32, z: f32) -> Option<usize> {
        let (i, j) = ((x / T).floor() as i32 - self.x, (z / T).floor() as i32 - self.z);
        (i >= 0 && j >= 0 && i < N as i32 && j < N as i32).then(|| j as usize * N + i as usize)
    }
}

impl Stamp {
    fn of(l: &Lights, g: &Glow) -> Self {
        let lo = [((g.p.x - g.r) / T).floor() as i32, ((g.p.z - g.r) / T).floor() as i32];
        let w = (2.0 * g.r / T).ceil() as usize + 1;
        let mut v = vec![[0.0; 3]; w * w];
        let r2 = g.r * g.r;
        // A burning house does not stand in its own light.
        let indoors = l.walled(g.p.x, g.p.z);
        for (k, out) in v.iter_mut().enumerate() {
            let (dx, dz) = (((lo[0] + (k % w) as i32) as f32 + 0.5) * T - g.p.x, ((lo[1] + (k / w) as i32) as f32 + 0.5) * T - g.p.z);
            let flat = dx * dx + dz * dz;
            if flat >= r2 {
                continue;
            }
            let d2 = flat + g.p.y * g.p.y;
            let win = 1.0 - flat / r2;
            let mut e = win * win * (g.p.y * g.p.y + 4.0) / (d2 + 4.0);
            let steps = flat.sqrt() as i32;
            let mut own = indoors;
            for s in 1..steps {
                let t = s as f32 / steps as f32;
                let wall = l.walled(g.p.x + dx * t, g.p.z + dz * t);
                own &= wall;
                if wall && !own {
                    e *= 0.35;
                }
            }
            let q = e / d2.sqrt().max(0.1);
            *out = [e, -dx * q, -dz * q];
        }
        Self { p: g.p, r: g.r, walls: l.walls, at: lo, w, v }
    }
}

impl Near {
    /// Paint the frame round `target`, as much of it as `view` (x and z from, x
    /// and z to) shows. Gives back the corner in metres, texels a metre and texels across.
    pub fn frame(&mut self, queue: &wgpu::Queue, l: &Lights, scene: &Scene, target: Vec3, view: [f32; 4], dt: f32) -> [f32; 4] {
        let at = |v: f32| (v / T).round() as i32 - N as i32 / 2;
        let mut pane = Pane { x: at(target.x), z: at(target.z), seen: [0, 0, N, N] };
        // A few metres more than is seen, for what stands up into the picture.
        let edge = |v: f32, o: i32| ((v / T) as i32 - o).clamp(0, N as i32) as usize;
        pane.seen = [edge(view[0] - 8.0, pane.x), edge(view[1] - 8.0, pane.z), edge(view[2] + 8.0, pane.x), edge(view[3] + 8.0, pane.z)];
        self.fade(scene, dt);

        let mut b = [N, N, 0, 0];
        let mut fades = std::mem::take(&mut self.fades);
        for h in &scene.hulls {
            self.stand(&pane, h);
        }
        for f in fades.values_mut() {
            let a = pane.around(f.glow.p.x, f.glow.p.z, f.glow.r);
            if a[0] >= a[2] || a[1] >= a[3] {
                continue;
            }
            b = [b[0].min(a[0]), b[1].min(a[1]), b[2].max(a[2]), b[3].max(a[3])];
            if f.glow.way == Vec3::ZERO {
                self.lamp(&pane, l, f, a);
            } else {
                self.beam(&pane, l, &f.glow, f.level, a);
            }
        }
        self.fades = fades;
        // Where many meet it levels off instead of burning out.
        for j in b[1]..b[3] {
            for p in &mut self.px[j * N + b[0]..j * N + b[2].max(b[0])] {
                let k = 1.0 / (1.0 + 0.22 * p[0]);
                *p = p.map(|v| v * k);
            }
        }
        let shades: Vec<_> = scene.hulls.iter().filter_map(|h| self.shade(&pane, l, h).map(|s| (h, s))).collect();
        for (h, s) in shades {
            let a = self.cast(&pane, l, h, s);
            if a[0] < a[2] && a[1] < a[3] {
                b = [b[0].min(a[0]), b[1].min(a[1]), b[2].max(a[2]), b[3].max(a[3])];
            }
        }
        self.send(queue, l, b);
        // Wiped where something was painted.
        for j in b[1]..b[3] {
            self.px[j * N + b[0]..j * N + b[2].max(b[0])].fill([0.0; 4]);
        }
        for h in &scene.hulls {
            let a = pane.around(h.x, h.z, 1.0 + h.wide.hypot(h.ends[1].max(-h.ends[0])));
            for j in a[1]..a[3] {
                self.hull[j * N + a[0]..j * N + a[2].max(a[0])].fill(0.0);
            }
        }
        [pane.x as f32 * T, pane.z as f32 * T, 1.0 / T, N as f32]
    }

    fn fade(&mut self, scene: &Scene, dt: f32) {
        self.fades.values_mut().for_each(|f| f.on = false);
        for g in &scene.glows {
            let f = self.fades.entry(g.key).or_insert_with(|| Fade { glow: *g, level: 0.0, on: true, stamp: None });
            (f.glow, f.on) = (*g, true);
        }
        self.fades.retain(|_, f| {
            f.level = (f.level + if f.on { dt / 0.5 } else { -dt / 0.7 }).clamp(0.0, 1.0);
            f.on || f.level > 0.0
        });
    }

    /// Note where a hull stands: light goes round it, not through.
    fn stand(&mut self, pane: &Pane, h: &Hull) {
        let a = pane.around(h.x, h.z, h.wide.hypot(h.ends[1].max(-h.ends[0])));
        for j in a[1]..a[3] {
            for i in a[0]..a[2] {
                let (x, z) = pane.world(i, j);
                let (dx, dz) = (x - h.x, z - h.z);
                let (along, side) = (dx * h.fwd.x + dz * h.fwd.z, (dx * h.fwd.z - dz * h.fwd.x).abs());
                let on = ((h.wide - side) / T + 0.5).clamp(0.0, 1.0) * ((h.ends[1] - along).min(along - h.ends[0]) / T + 0.5).clamp(0.0, 1.0);
                let o = &mut self.hull[j * N + i];
                *o = o.max(on);
            }
        }
    }

    fn lamp(&mut self, pane: &Pane, l: &Lights, f: &mut Fade, a: [usize; 4]) {
        let g = &f.glow;
        // On the move it is worked out anew only every so often, too little to be seen.
        if f.stamp.as_ref().is_none_or(|s| s.walls != l.walls || s.r != g.r || s.p.distance(g.p) > g.r * 0.02) {
            f.stamp = Some(Stamp::of(l, g));
        }
        let Some(s) = &f.stamp else { return };
        let k = g.k * f.level;
        for j in a[1]..a[3] {
            let row = pane.z + j as i32 - s.at[1];
            for i in a[0]..a[2] {
                let col = pane.x + i as i32 - s.at[0];
                if row < 0 || col < 0 || row >= s.w as i32 || col >= s.w as i32 {
                    continue;
                }
                let v = s.v[row as usize * s.w + col as usize];
                let p = &mut self.px[j * N + i];
                let e = v[0] * k;
                *p = [p[0] + e, p[1] + e * g.hue, p[2] + v[1] * k, p[3] + v[2] * k];
            }
        }
    }

    /// A pair of headlights: one wide, soft pool that reaches ahead. What stands
    /// in it is looked for once along each ray, not anew for every texel.
    fn beam(&mut self, pane: &Pane, l: &Lights, g: &Glow, level: f32, a: [usize; 4]) {
        const RAYS: usize = 25;
        const STEP: f32 = 0.9;
        let k = g.k * level;
        let wide = |along: f32| 1.1 + along * 0.56;
        let n = (g.r / STEP) as usize + 1;
        self.rays.clear();
        for i in 0..RAYS {
            let s = i as f32 / (RAYS - 1) as f32 * 2.0 - 1.0;
            let mut e = 1.0;
            self.rays.push(e);
            for j in 1..=n {
                let along = j as f32 * STEP;
                let side = s * wide(along);
                let (qx, qz) = (g.p.x + g.way.x * along + g.way.z * side, g.p.z + g.way.z * along - g.way.x * side);
                if l.walled(qx, qz) {
                    e *= 0.35;
                }
                if let Some(q) = pane.index(qx, qz) {
                    e *= 1.0 - 0.6 * self.hull[q];
                }
                self.rays.push(e);
            }
        }
        for j in a[1]..a[3] {
            for i in a[0]..a[2] {
                let (x, z) = pane.world(i, j);
                let (dx, dz) = (x - g.p.x, z - g.p.z);
                let along = dx * g.way.x + dz * g.way.z;
                if along <= 0.0 || along >= g.r {
                    continue;
                }
                let side = (dx * g.way.z - dz * g.way.x) / wide(along);
                if side.abs() >= 1.0 {
                    continue;
                }
                let far = (dx * dx + dz * dz).sqrt();
                let win = (1.0 - far / g.r).max(0.0);
                let mid = 1.0 - side * side;
                // Up to a step short of it: a wall is lit where the light meets it.
                let (u, v) = ((side + 1.0) * 0.5 * (RAYS - 1) as f32, (along / STEP - 1.0).max(0.0));
                let (iu, iv) = ((u as usize).min(RAYS - 2), (v as usize).min(n - 1));
                let (fu, fv) = (u - iu as f32, v - iv as f32);
                let at = |i: usize| self.rays[i * (n + 1) + iv] * (1.0 - fv) + self.rays[i * (n + 1) + iv + 1] * fv;
                let e = k * mid * mid * win * ease(0.0, 2.2, along) * 1.6 * (at(iu) * (1.0 - fu) + at(iu + 1) * fu);
                // Dipped, so that the road is lit as well as what stands on it.
                let q = 0.72 * e / (far * far + 0.8).sqrt();
                let p = &mut self.px[j * N + i];
                *p = [p[0] + e, p[1] + e * g.hue, p[2] - dx * q, p[3] - dz * q];
            }
        }
    }

    /// The shadow a hull throws in all the light that reaches it: which way it
    /// falls, how long it is and how dark.
    fn shade(&self, pane: &Pane, l: &Lights, h: &Hull) -> Option<([f32; 2], f32, f32)> {
        let (town, d) = l.lit(h.x, h.z);
        let p = self.px[pane.index(h.x, h.z)?];
        let (x, z) = (d.x + p[2], d.z + p[3]);
        let up = d.y + (p[0] * p[0] - p[2] * p[2] - p[3] * p[3]).max(0.0).sqrt();
        let (all, flat) = (town + p[0], x.hypot(z));
        let dark = 0.72 * ease(0.12, 0.5, flat / all.max(1e-3)) * ease(0.04, 0.3, all);
        (dark > 0.02).then(|| ([-x / flat, -z / flat], (h.top * flat / up.max(1e-3)).min(5.5), dark))
    }

    fn cast(&mut self, pane: &Pane, l: &Lights, h: &Hull, (way, long, dark): ([f32; 2], f32, f32)) -> [usize; 4] {
        let mid = (h.ends[0] + h.ends[1]) * 0.5;
        let half = (h.ends[1] - h.ends[0]) * 0.5;
        let (cx, cz) = (h.x + h.fwd.x * mid, h.z + h.fwd.z * mid);
        // The hull as the light sees it: how deep, and how wide across the way it falls.
        let (c, s) = ((way[0] * h.fwd.x + way[1] * h.fwd.z).abs(), (way[0] * h.fwd.z - way[1] * h.fwd.x).abs());
        let (deep, wide) = (c * half + s * h.wide, s * half + c * h.wide);
        let a = pane.around(cx + way[0] * long * 0.5, cz + way[1] * long * 0.5, (deep + long * 0.5).hypot(wide) + 1.5);
        for j in a[1]..a[3] {
            for i in a[0]..a[2] {
                let (x, z) = pane.world(i, j);
                let (dx, dz) = (x - cx, z - cz);
                let (u, v) = (dx * way[0] + dz * way[1], (dx * way[1] - dz * way[0]).abs());
                if u <= 0.0 || u > deep + long + 1.0 {
                    continue;
                }
                // Softer the farther it falls.
                let out = (u - deep).max(0.0);
                let f = dark * ease(0.0, deep * 0.7, u) * (1.0 - ease(wide - 0.6 - out * 0.12, wide + 0.4 + out * 0.12, v)) * (1.0 - ease(deep + long * 0.25, deep + long + 0.9, u));
                if f > 0.004 {
                    let p = &mut self.px[j * N + i];
                    let less = f * (l.tone(x, z) + p[0]).max(0.0);
                    *p = [p[0] - less, p[1] * (1.0 - f), p[2] * (1.0 - f), p[3] * (1.0 - f)];
                }
            }
        }
        a
    }

    /// Hand over what was painted, and what has to be wiped of the last time.
    fn send(&mut self, queue: &wgpu::Queue, l: &Lights, b: [usize; 4]) {
        let empty = |b: [usize; 4]| b[0] >= b[2] || b[1] >= b[3];
        let u = if empty(b) { self.was } else if empty(self.was) { b } else { [b[0].min(self.was[0]), b[1].min(self.was[1]), b[2].max(self.was[2]), b[3].max(self.was[3])] };
        self.was = b;
        if empty(u) {
            return;
        }
        self.out.clear();
        for j in u[1]..u[3] {
            let dj = (j.min(N - 1 - j) as f32 / RIM).min(1.0);
            for i in u[0]..u[2] {
                let rim = (i.min(N - 1 - i) as f32 / RIM).min(1.0) * dj;
                self.out.push(self.px[j * N + i].map(|v| half_float(v * rim)));
            }
        }
        put(queue, &l.tex, [u[0], l.n + u[1]], u[2] - u[0], &self.out);
    }
}
