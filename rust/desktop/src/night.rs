//! Light on night maps, painted into one texture that everything drawn looks
//! up (`lamp_light` in shader.wgsl), so that hundreds of lamps cost what one does.
//!
//! On top the whole map, a texel a metre, as two pictures side by side: left the
//! light (rgb) and how far up it is thrown (w: 1 for a floodlit landmark), right
//! the way it comes from (x and z, shorter where it comes from all round), how
//! much of it is the bases' own (y) and the height of the ground (w). Street lamps, shop fronts and the bases' own lights
//! are in it, repainted only where something was built or lost.
//!
//! Below it a smaller, finer picture round the camera (`near.rs`), painted anew
//! every frame, for all that moves.
use crate::assets3d::{Models, World};
use crate::near::{Near, Scene, N};
use eframe::egui_wgpu::wgpu;
use crate::land::half_float;
use glam::{Mat4, Vec3};
use std::collections::BTreeMap;

pub struct Lights {
    /// Metres across, and texels.
    pub n: usize,
    pub half: f32,
    lamps: Vec<Lamp>,
    rgb: Vec<[f32; 3]>,
    /// All the ways light comes in, added up, and how much light that is.
    dir: Vec<[f32; 4]>,
    /// How much of it is the bases' own, which burns by day too.
    own: Vec<f32>,
    up: Vec<f32>,
    ground: Vec<f32>,
    /// How bright it ends up on the ground.
    tone: Vec<f32>,
    /// Walls stop light: how many stand here, and a count of the changes.
    wall: Vec<u8>,
    pub walls: u32,
    yards: BTreeMap<u64, Yard>,
    masts: (usize, Vec<(u64, Lamp)>),
    redo: Vec<[usize; 4]>,
    near: Option<Near>,
    time: f32,
    /// Strikes that have put lights out so far, and when the last did.
    cuts: (usize, f32),
    pub tex: wgpu::Texture,
}

/// How far round a strike the town goes dark.
const DARK: f32 = 25.0;
/// How bright the glow on each side of a building is right below it.
const GLOW: f32 = 0.34;

#[derive(Clone, Copy)]
struct Lamp {
    p: [f32; 3],
    col: [f32; 3],
    power: f32,
    r: f32,
    /// It hangs over the roofs: no wall stands in its way.
    over: bool,
}

/// A base building's lights, coming on or going out, and the ground it covers.
struct Yard {
    lamps: Vec<Lamp>,
    walls: Vec<usize>,
    level: f32,
    /// The level painted.
    shown: f32,
    lit: bool,
    area: [usize; 4],
}

/// Colours, linear: sodium street lamps, newer white ones, floodlights, rooms, plant.
const AMBER: [f32; 3] = [1.0, 0.5, 0.16];
const WHITE: [f32; 3] = [1.0, 0.82, 0.58];
const FLOOD: [f32; 3] = [0.8, 0.9, 1.0];
const ROOM: [f32; 3] = [1.0, 0.72, 0.42];
const PLANT: [f32; 3] = [0.92, 0.92, 0.86];
/// Shop fronts: all near a warm white, for a pool of pure green or blue on the
/// pavement reads as the ground of a player.
const NEON: [[f32; 3]; 5] = [[1.0, 0.56, 0.44], [0.86, 0.84, 0.78], [1.0, 0.66, 0.34], [1.0, 0.8, 0.5], [0.96, 0.66, 0.62]];

/// How far light is smoothed over the ground, texels.
const SPREAD: usize = 4;

fn hash(x: f32, z: f32, k: f32) -> f32 {
    let v = (x * 12.989 + z * 78.233 + k * 37.719).sin() * 43758.547;
    v - v.floor()
}

fn wider(b: [usize; 4], by: usize, n: usize) -> [usize; 4] {
    [b[0].saturating_sub(by), b[1].saturating_sub(by), (b[2] + by).min(n), (b[3] + by).min(n)]
}

impl Lights {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, w: &World, lamps: &[[f32; 4]]) -> Self {
        let n = (w.half * 2.0) as usize;
        let at = |i: usize| i as f32 + 0.5 - w.half;
        let ground = (0..n * n).map(|i| w.height(at(i % n), at(i / n)).max(w.still(at(i % n), at(i / n)))).collect();
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("street light"),
            size: wgpu::Extent3d { width: n as u32 * 2, height: (n + N) as u32, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let mut l = Lights {
            n,
            half: w.half,
            lamps: Vec::new(),
            rgb: vec![[0.0; 3]; n * n],
            dir: vec![[0.0; 4]; n * n],
            own: vec![0.0; n * n],
            up: vec![0.0; n * n],
            ground,
            tone: vec![0.0; n * n],
            wall: vec![0; n * n],
            walls: 0,
            yards: BTreeMap::new(),
            masts: (0, Vec::new()),
            redo: Vec::new(),
            near: None,
            time: f32::MAX,
            cuts: (0, f32::MIN),
            tex,
        };
        for c in &w.civ {
            l.block(c.x, c.z, c.rot, c.w * 0.5 - 0.4, c.d * 0.5 - 0.4);
        }
        for p in lamps {
            // Parts of town still burn sodium; old and new lamps mix where they meet.
            let (u, v) = (p[0] / 130.0 - 0.5, p[2] / 130.0 - 0.5);
            let ease = |t: f32| t * t * (3.0 - 2.0 * t);
            let (a, b) = (ease(u - u.floor()), ease(v - v.floor()));
            let q = |i: f32, k: f32| hash(u.floor() + i, v.floor() + k, 1.0);
            let part = (q(0.0, 0.0) * (1.0 - a) + q(1.0, 0.0) * a) * (1.0 - b) + (q(0.0, 1.0) * (1.0 - a) + q(1.0, 1.0) * a) * b;
            let new = part + (hash(p[0], p[2], 7.0) - 0.5) * 0.22 > 0.5;
            l.lamp([p[0], p[1], p[2]], if new { WHITE } else { AMBER }, 85.0 * p[3], 27.0);
        }
        for c in &w.civ {
            let kind = c.model.split(':').nth(2).unwrap_or("");
            let (s, co) = c.rot.sin_cos();
            // Out of the front door (+z of the model) and the back.
            let mut front = |u: f32, v: f32, y: f32, col: [f32; 3], k: f32, r: f32| {
                l.lamp([c.x + u * co - v * s, c.y + y, c.z + u * s + v * co], col, k, r);
            };
            let h = hash(c.x, c.z, 2.0);
            match kind {
                "shop" | "station" => front(0.0, c.d * 0.5 + 1.0, 2.6, NEON[(h * 4.99) as usize], 17.0, 15.0),
                "terrace" | "flats" | "house" | "house2" if h > 0.4 => front((h - 0.7) * c.w, c.d * 0.5 + 0.8, 2.4, AMBER, 8.0, 10.0),
                "warehouse" | "containers" | "tank" => front(0.0, c.d * 0.5 + 0.8, 4.5, FLOOD, 40.0, 22.0),
                "ruin" | "house" | "house2" | "terrace" | "flats" => {}
                _ => {
                    front(-c.w * 0.3, c.d * 0.5 + 1.0, 3.0, WHITE, 16.0, 13.0);
                    front(c.w * 0.3, -c.d * 0.5 - 1.0, 3.0, WHITE, 16.0, 13.0);
                }
            }
        }
        for c in &w.civ {
            let col = match c.model.split(':').nth(2).unwrap_or("") {
                "cityhall" | "palace" => WHITE,
                "ferry" | "coit" | "pyramid" => FLOOD,
                "cellhouse" | "sutro" => AMBER,
                _ => continue,
            };
            l.flood(c.x, c.y, c.z, c.w.max(c.d) * 0.5 + 2.0, col, 46.0);
        }
        let map = crate::cat::map(w.info["id"].as_str().unwrap_or("")).cloned().unwrap_or_default();
        // What can be held has its lights from whoever holds it (world.rs).
        for p in map["sector"]["piles"].as_array().into_iter().flatten() {
            let (Some(x), Some(z)) = (p[0].as_f64(), p[1].as_f64()) else { continue };
            l.flood(x as f32, w.height(x as f32, z as f32).max(w.still(x as f32, z as f32)), z as f32, 3.0, WHITE, 14.0);
        }
        for (p, power, r) in crate::scars::embers(w.info["id"].as_str().unwrap_or(""), w) {
            l.lamp(p, [1.0, 0.27, 0.07], power, r);
        }
        for (x, z) in crate::view3d::bridge_towers(w) {
            l.flood(x, 0.0, z, 9.0, AMBER, 60.0);
        }
        for d in &w.decks {
            let bays = (d.len / 14.0) as i32;
            for i in 0..=bays {
                let s = i as f32 / bays.max(1) as f32 * d.len;
                let side = if i % 2 == 0 { d.half } else { -d.half };
                l.lamp([d.a.0 + d.dir.0 * s - d.dir.1 * side * 0.6, d.top + 5.0, d.a.1 + d.dir.1 * s + d.dir.0 * side * 0.6], AMBER, 60.0, 22.0);
            }
        }
        l.paint(queue, [0, 0, n, n]);
        l
    }

    fn block(&mut self, x: f32, z: f32, rot: f32, hx: f32, hz: f32) {
        let (s, c) = rot.sin_cos();
        let (n, half) = (self.n, self.half);
        let b = self.around(x, z, hx.hypot(hz));
        for iz in b[1]..b[3] {
            for ix in b[0]..b[2] {
                let (dx, dz) = (ix as f32 + 0.5 - half - x, iz as f32 + 0.5 - half - z);
                if (dx * c + dz * s).abs() < hx && (dz * c - dx * s).abs() < hz {
                    self.wall[iz * n + ix] = 1;
                }
            }
        }
    }

    /// The texels within `r` of a point: x and z from, x and z to.
    fn around(&self, x: f32, z: f32, r: f32) -> [usize; 4] {
        let px = |v: f32| (v + self.half).clamp(0.0, self.n as f32 - 1.0) as usize;
        [px(x - r), px(z - r), px(x + r) + 1, px(z + r) + 1]
    }

    fn texel(&self, x: f32, z: f32) -> usize {
        let p = |v: f32| (v + self.half).clamp(0.0, self.n as f32 - 1.0) as usize;
        p(z) * self.n + p(x)
    }

    pub fn walled(&self, x: f32, z: f32) -> bool {
        self.wall[self.texel(x, z)] > 0
    }

    /// Brightness of the ground at a point, and the way that light comes in,
    /// as long as it is bright.
    pub fn lit(&self, x: f32, z: f32) -> (f32, Vec3) {
        let k = self.tone(x, z);
        let d = self.dir[self.texel(x, z)];
        (k, Vec3::new(d[0], d[1], d[2]) * (k / d[3].max(1e-6)))
    }

    pub fn tone(&self, x: f32, z: f32) -> f32 {
        let top = self.n as f32 - 1.001;
        let (u, v) = ((x + self.half - 0.5).clamp(0.0, top), (z + self.half - 0.5).clamp(0.0, top));
        let (i, a, b) = (v as usize * self.n + u as usize, u.fract(), v.fract());
        let t = &self.tone;
        (t[i] * (1.0 - a) + t[i + 1] * a) * (1.0 - b) + (t[i + self.n] * (1.0 - a) + t[i + self.n + 1] * a) * b
    }

    fn lamp(&mut self, p: [f32; 3], col: [f32; 3], power: f32, r: f32) {
        self.lamps.push(Lamp { p, col, power, r, over: false });
    }

    /// Paint a stretch of the map from all the lamps that reach it.
    fn paint(&mut self, queue: &wgpu::Queue, b: [usize; 4]) {
        let e = wider(b, SPREAD, self.n);
        let (w, h) = (e[2] - e[0], e[3] - e[1]);
        let (mut rgb, mut dir) = (vec![[0.0f32; 3]; w * h], vec![[0.0f32; 4]; w * h]);
        for l in &self.lamps {
            self.shine(l, 1.0, e, &mut rgb, &mut dir);
        }
        let mut own: Vec<[f32; 3]> = dir.iter().map(|d| [d[3], 0.0, 0.0]).collect();
        for y in self.yards.values().filter(|y| y.shown > 0.0) {
            for l in &y.lamps {
                self.shine(l, y.shown, e, &mut rgb, &mut dir);
            }
        }
        self.spread(&mut rgb, e);
        own.iter_mut().zip(&dir).for_each(|(o, d)| *o = [d[3] - o[0], d[3], 0.0]);
        self.spread(&mut own, e);
        for iz in b[1]..b[3] {
            let (to, from) = (iz * self.n, (iz - e[1]) * w);
            self.rgb[to + b[0]..to + b[2]].copy_from_slice(&rgb[from + b[0] - e[0]..from + b[2] - e[0]]);
            self.dir[to + b[0]..to + b[2]].copy_from_slice(&dir[from + b[0] - e[0]..from + b[2] - e[0]]);
            for ix in b[0]..b[2] {
                let o = own[from + ix - e[0]];
                self.own[to + ix] = (o[0] / o[1].max(1e-6)).clamp(0.0, 1.0);
            }
        }
        self.upload(queue, wider(b, 2, self.n));
    }

    /// Add one light, at strength `level`, to the texels of `e`.
    fn shine(&self, l: &Lamp, level: f32, e: [usize; 4], rgb: &mut [[f32; 3]], dir: &mut [[f32; 4]]) {
        let (n, half, p, r) = (self.n, self.half, l.p, l.r);
        let a = self.around(p[0], p[2], r);
        for iz in a[1].max(e[1])..a[3].min(e[3]) {
            'texel: for ix in a[0].max(e[0])..a[2].min(e[2]) {
                let (dx, dz) = (ix as f32 + 0.5 - half - p[0], iz as f32 + 0.5 - half - p[2]);
                let flat = dx * dx + dz * dz;
                if flat >= r * r {
                    continue;
                }
                let up = (p[1] - self.ground[iz * n + ix]).max(1.0);
                let d2 = flat + up * up;
                let win = 1.0 - flat / (r * r);
                let mut k = level * l.power * win * win / (d2 + 3.0);
                // Whatever stands between: a wall lets a little through round it.
                let steps = if l.over { 0 } else { (flat.sqrt() / 1.2) as i32 };
                for s in 1..steps {
                    let t = s as f32 / steps as f32;
                    if self.walled(p[0] + dx * t, p[2] + dz * t) {
                        k *= 0.35;
                        if k < 0.004 {
                            continue 'texel;
                        }
                    }
                }
                let i = (iz - e[1]) * (e[2] - e[0]) + ix - e[0];
                for c in 0..3 {
                    rgb[i][c] += l.col[c] * k;
                }
                let q = k / d2.sqrt();
                for (d, v) in dir[i].iter_mut().zip([-dx * q, up * q, -dz * q, k]) {
                    *d += v;
                }
            }
        }
    }

    /// Floodlights on the ground round something tall, turned up at it.
    fn flood(&mut self, x: f32, y: f32, z: f32, r: f32, col: [f32; 3], power: f32) {
        for (u, v) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            self.lamp([x + u * r, y + 2.5, z + v * r], col, power, r + 9.0);
        }
        let b = self.around(x, z, r + 6.0);
        for iz in b[1]..b[3] {
            for ix in b[0]..b[2] {
                let far = (ix as f32 + 0.5 - self.half - x).hypot(iz as f32 + 0.5 - self.half - z);
                let up = &mut self.up[iz * self.n + ix];
                *up = up.max(1.0 - ((far - r) / 6.0).clamp(0.0, 1.0));
            }
        }
    }

    /// Shadows of houses widen with the way from the lamp and never end in a
    /// ruled line: what reaches the ground is smoothed over a few metres, never
    /// across a wall.
    fn spread(&self, rgb: &mut Vec<[f32; 3]>, e: [usize; 4]) {
        let (w, h) = (e[2] - e[0], e[3] - e[1]);
        let wall = |i: usize| self.wall[(i / w + e[1]) * self.n + i % w + e[0]] > 0;
        for (step, long) in [(1, w), (w, h)] {
            let was = std::mem::take(rgb);
            *rgb = (0..w * h)
                .map(|i| {
                    let at = if step == 1 { i % w } else { i / w };
                    let (mut sum, mut all) = ([0.0f32; 3], 0.0f32);
                    for way in [-1i32, 1] {
                        for d in usize::from(way > 0)..=SPREAD {
                            if way < 0 && d > at || way > 0 && at + d >= long {
                                break;
                            }
                            let j = if way < 0 { i - d * step } else { i + d * step };
                            if wall(j) != wall(i) {
                                break;
                            }
                            let k = (SPREAD + 1 - d) as f32;
                            all += k;
                            for c in 0..3 {
                                sum[c] += was[j][c] * k;
                            }
                        }
                    }
                    sum.map(|s| s / all)
                })
                .collect();
        }
    }

    /// Light at a texel, evened out with its neighbours so no shadow has a hard edge.
    fn soft(&self, ix: usize, iz: usize) -> [f32; 3] {
        let here = self.wall[iz * self.n + ix] > 0;
        let (mut sum, mut all) = ([0.0f32; 3], 0.0f32);
        for z in iz.saturating_sub(2)..(iz + 3).min(self.n) {
            for x in ix.saturating_sub(2)..(ix + 3).min(self.n) {
                let j = z * self.n + x;
                if (self.wall[j] > 0) == here {
                    let k = ((3 - z.abs_diff(iz)) * (3 - x.abs_diff(ix))) as f32;
                    all += k;
                    for c in 0..3 {
                        sum[c] += self.rgb[j][c] * k;
                    }
                }
            }
        }
        // Right under a lamp, and where several meet, it levels off instead of
        // burning a white spot into the ground.
        let k = 1.2 / (1.0 + 0.45 * sum.iter().fold(0.0f32, |a, s| a.max(s / all)));
        sum.map(|s| s / all * k)
    }

    fn upload(&mut self, queue: &wgpu::Queue, [x0, z0, x1, z1]: [usize; 4]) {
        let w = x1 - x0;
        for (page, off) in [(0, 0), (1, self.n)] {
            let mut px: Vec<[u16; 4]> = Vec::with_capacity(w * (z1 - z0));
            for iz in z0..z1 {
                for ix in x0..x1 {
                    let i = iz * self.n + ix;
                    let t = if page == 0 {
                        let c = self.soft(ix, iz);
                        self.tone[i] = c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722;
                        [c[0], c[1], c[2], self.up[i]]
                    } else {
                        let d = self.dir[i];
                        let k = 1.0 / d[3].max(1e-6);
                        [d[0] * k, self.own[i], d[2] * k, self.ground[i]]
                    };
                    px.push(t.map(half_float));
                }
            }
            put(queue, &self.tex, [x0 + off, z0], w, &px);
        }
    }

    /// The town's lights round a strike go out for good.
    fn cut(&mut self, [x, z]: [f32; 2]) {
        let out = |l: &Lamp| (l.p[0] - x).hypot(l.p[2] - z) < DARK;
        let area = self.around(x, z, DARK + 6.0);
        let mut b = area;
        for l in self.lamps.iter().filter(|l| out(l)) {
            let a = self.around(l.p[0], l.p[2], l.r);
            b = [b[0].min(a[0]), b[1].min(a[1]), b[2].max(a[2]), b[3].max(a[3])];
        }
        self.lamps.retain(|l| !out(l));
        for iz in area[1]..area[3] {
            for ix in area[0]..area[2] {
                let far = (ix as f32 + 0.5 - self.half - x).hypot(iz as f32 + 0.5 - self.half - z);
                let k = 1.0 - ((far - DARK) / 6.0).clamp(0.0, 1.0);
                let up = &mut self.up[iz * self.n + ix];
                *up -= (*up + 1.0) * k;
            }
        }
        self.redo.push(b);
    }

    /// One frame's lights: the bases' as `scene` has them, then all that moves,
    /// round `target`. Gives back where the near picture lies, for the shader.
    pub fn frame(&mut self, queue: &wgpu::Queue, scene: &Scene, plan: &crate::bases::Plan, target: Vec3, view: [f32; 4], time: f32) -> [f32; 4] {
        // The map was just opened: what stands is lit already.
        let opened = self.time == f32::MAX;
        let dt = if opened { 0.0 } else { (time - self.time).clamp(0.0, 0.25) };
        self.time = time;
        self.yards(scene, plan, dt, opened);
        if self.cuts.0 < scene.dark.len() && time - self.cuts.1 > 1.0 {
            scene.dark[self.cuts.0..].iter().for_each(|p| self.cut(*p));
            self.cuts = (scene.dark.len(), time);
        }
        // One stretch a frame is plenty: they are seconds apart.
        if !self.redo.is_empty() {
            let mut b = self.redo.remove(0);
            // What overlaps it goes along, or an edge would show between them.
            while let Some(i) = self.redo.iter().position(|o| {
                let u = both(*o, b);
                u == b || o[0] < b[2] && b[0] < o[2] && o[1] < b[3] && b[1] < o[3] && u[2] - u[0] < 100 && u[3] - u[1] < 100
            }) {
                b = both(self.redo.remove(i), b);
            }
            self.paint(queue, b);
        }
        let mut near = self.near.take().unwrap_or_default();
        let at = near.frame(queue, self, scene, target, view, dt);
        self.near = Some(near);
        at
    }

    fn yards(&mut self, scene: &Scene, plan: &crate::bases::Plan, dt: f32, opened: bool) {
        if self.masts.0 != plan.log.len() || opened {
            // Its light gathers half way down, out over the street it points at.
            let lamp = |(id, at): (&str, Mat4)| {
                let (p, col, bright, r) = if id == "env:mast" {
                    (Vec3::new(0.0, 5.2, 2.6), WHITE, 3.0, 17.0)
                } else if id.starts_with("env:gate") {
                    (Vec3::new(1.4, 2.8, 0.0), ROOM, 2.8, 11.0)
                } else {
                    return None;
                };
                let (power, p) = (bright * (p.y * p.y + 3.0), at.transform_point3(p));
                let y = p.y + self.ground[self.texel(p.x, p.z)];
                let lamp = Lamp { p: [p.x, y, p.z], col, power, r, over: false };
                Some((1 << 63 | u64::from(at.w_axis.x.to_bits() >> 1) << 32 | u64::from(at.w_axis.z.to_bits()), lamp))
            };
            self.masts = (plan.log.len(), plan.kit(0.0, 0.0, self.half * 2.0).filter_map(lamp).collect());
        }
        self.yards.values_mut().for_each(|y| y.lit = false);
        let start = |lamps, walls| Yard { lamps, walls, level: 0.0, shown: 0.0, lit: true, area: [0; 4] };
        let mut fresh: Vec<(u64, Yard)> = Vec::new();
        for (id, lamp) in &self.masts.1 {
            match self.yards.get_mut(id) {
                Some(y) => y.lit = true,
                None => fresh.push((*id, start(vec![*lamp], Vec::new()))),
            }
        }
        for c in &scene.camps {
            if let Some(y) = self.yards.get_mut(&c.id) {
                y.lit = true;
                continue;
            }
            let lamps = c.fit.lamps.iter().map(|l| Lamp { p: c.at.transform_point3(l.p.into()).into(), ..*l }).collect();
            let mut over: BTreeMap<usize, u32> = BTreeMap::new();
            for p in &c.fit.cover {
                let p = c.at.transform_point3(Vec3::new(p[0], 0.0, p[1]));
                *over.entry(self.texel(p.x, p.z)).or_default() += 1;
            }
            fresh.push((c.id, start(lamps, over.into_iter().filter(|o| o.1 > 1).map(|o| o.0).collect())));
        }
        // Wire and the like neither shine nor throw a shadow.
        fresh.retain(|f| !f.1.lamps.is_empty() || !f.1.walls.is_empty());
        // Many at once is a map being opened or the fog lifting: they are on already.
        let all = opened || fresh.len() > 16;
        for (id, mut y) in fresh {
            y.level = f32::from(u8::from(all));
            let mut b = [usize::MAX, usize::MAX, 0, 0];
            let mut grow = |a: [usize; 4]| b = [b[0].min(a[0]), b[1].min(a[1]), b[2].max(a[2]), b[3].max(a[3])];
            y.lamps.iter().for_each(|l| grow(self.around(l.p[0], l.p[2], l.r)));
            for &i in &y.walls {
                // It throws its shadow in the light of others.
                grow(wider([i % self.n, i / self.n, i % self.n + 1, i / self.n + 1], 14, self.n));
                self.wall[i] += 1;
            }
            self.walls += u32::from(!y.walls.is_empty());
            if b[2] > 0 {
                y.area = b;
                self.redo.push(b);
                self.yards.insert(id, y);
            }
        }
        let mut gone = Vec::new();
        for (id, y) in &mut self.yards {
            y.level = (y.level + if y.lit { dt / 1.4 } else { -dt / 0.9 }).clamp(0.0, 1.0);
            // In a few steps: each of them paints the ground round it anew.
            let k = (y.level * 5.0).round() / 5.0;
            if k != y.shown {
                y.shown = k;
                self.redo.push(y.area);
            }
            if !y.lit && y.level == 0.0 {
                gone.push(*id);
            }
        }
        for id in gone {
            let walls = self.yards.remove(&id).map_or(Vec::new(), |y| y.walls);
            self.walls += u32::from(!walls.is_empty());
            for i in walls {
                self.wall[i] -= 1;
            }
        }
        if all && !self.redo.is_empty() {
            self.redo = vec![[0, 0, self.n, self.n]];
        }
    }
}

fn both(a: [usize; 4], b: [usize; 4]) -> [usize; 4] {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

pub fn put(queue: &wgpu::Queue, tex: &wgpu::Texture, at: [usize; 2], w: usize, px: &[[u16; 4]]) {
    let h = px.len() / w.max(1);
    if w == 0 || h == 0 {
        return;
    }
    queue.write_texture(
        wgpu::TexelCopyTextureInfo { texture: tex, mip_level: 0, origin: wgpu::Origin3d { x: at[0] as u32, y: at[1] as u32, z: 0 }, aspect: wgpu::TextureAspect::All },
        bytemuck::cast_slice(px),
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w as u32 * 8), rows_per_image: Some(h as u32) },
        wgpu::Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 },
    );
}

/// Where one building's light comes from, read off what glows in its model, and
/// the ground its walls and roof cover, every half metre.
pub struct Fittings {
    lamps: Vec<Lamp>,
    cover: Vec<[f32; 2]>,
    /// A lamp the model does not show, over its door.
    pub door: Option<Vec3>,
}

impl Fittings {
    /// `half`: half its width and depth, if it is one that stands in a glow.
    pub fn of(models: &Models, mi: usize, half: Option<(f32, f32)>) -> Self {
        const C: f32 = 0.5;
        let m = &models.list[mi];
        let side = ((m.radius + 1.0) / C).ceil() as i32;
        let wide = (side * 2) as usize;
        let mut roof = vec![false; wide * wide];
        let cell = |x: f32, z: f32| {
            let (i, j) = ((x / C).floor() as i32 + side, (z / C).floor() as i32 + side);
            (i >= 0 && j >= 0 && i < side * 2 && j < side * 2).then(|| j as usize * wide + i as usize)
        };
        // What glows: middle and colour, each times how much it glows, that, and how fiercely.
        let mut glows: Vec<(Vec3, Vec3, f32, f32)> = Vec::new();
        for p in &m.parts {
            for t in models.indices[p.first as usize..(p.first + p.count) as usize].chunks_exact(3) {
                let v = [t[0], t[1], t[2]].map(|i| &models.vertices[(p.base + i as i32) as usize]);
                let q = v.map(|v| Vec3::from(v.pos) + p.pivot);
                let e = v.iter().map(|v| f32::from(v.mat[3])).sum::<f32>() / 765.0;
                if e > 0.12 {
                    // Lamps are boxes and panes have a back: about half of it is seen.
                    let k = (q[1] - q[0]).cross(q[2] - q[0]).length() * 0.25 * e;
                    let c = v.iter().map(|v| Vec3::new(f32::from(v.col[0]), f32::from(v.col[1]), f32::from(v.col[2]))).sum::<Vec3>() / 765.0;
                    let at = (q[0] + q[1] + q[2]) / 3.0;
                    match glows.iter_mut().find(|g| (g.0 / g.2).distance_squared(at) < 2.2) {
                        Some(g) => *g = (g.0 + at * k, g.1 + c * k, g.2 + k, g.3.max(e)),
                        None if k > 0.0 => glows.push((at * k, c * k, k, e)),
                        None => {}
                    }
                }
                if q[0].y.max(q[1].y).max(q[2].y) < 1.9 {
                    continue;
                }
                let e = |a: Vec3, b: Vec3, x: f32, z: f32| (b.x - a.x) * (z - a.z) - (b.z - a.z) * (x - a.x);
                let area = e(q[0], q[1], q[2].x, q[2].z);
                if area.abs() < 1e-5 {
                    continue;
                }
                let span = |f: fn(&Vec3) -> f32| q.iter().map(f).fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v)));
                let (xs, zs) = (span(|p| p.x), span(|p| p.z));
                for j in (zs.0 / C - 0.5).ceil() as i32..=(zs.1 / C - 0.5).floor() as i32 {
                    for i in (xs.0 / C - 0.5).ceil() as i32..=(xs.1 / C - 0.5).floor() as i32 {
                        let (x, z) = ((i as f32 + 0.5) * C, (j as f32 + 0.5) * C);
                        let w = [e(q[1], q[2], x, z) / area, e(q[2], q[0], x, z) / area, e(q[0], q[1], x, z) / area];
                        if w.iter().all(|w| *w >= 0.0) && w[0] * q[0].y + w[1] * q[1].y + w[2] * q[2].y > 1.9 {
                            if let Some(c) = cell(x, z) {
                                roof[c] = true;
                            }
                        }
                    }
                }
            }
        }
        let covered = |x: f32, z: f32| cell(x, z).is_some_and(|c| roof[c]);
        // Out from under the roof the nearest way, by the front for choice.
        let out = |p: Vec3| {
            let mut best = (f32::MAX, p);
            for a in 0..24 {
                let (s, c) = (a as f32 / 24.0 * std::f32::consts::TAU).sin_cos();
                let far = (0..24).map(|i| i as f32 * 0.5).find(|r| !covered(p.x + s * r, p.z + c * r));
                if let Some(r) = far.filter(|r| r * (1.0 - 0.35 * c) < best.0) {
                    let r1 = if r > 0.0 { r + 0.5 } else { 0.0 };
                    best = (r * (1.0 - 0.35 * c), Vec3::new(p.x + s * r1, p.y, p.z + c * r1));
                }
            }
            best.1
        };
        // (where, colour, how bright right below it)
        let mut lamps: Vec<(Vec3, [f32; 3], f32)> = Vec::new();
        let mut row: Vec<Lamp> = Vec::new();
        for &(at, c, k, e) in &glows {
            let (at, c) = (at / k, c / k);
            let red = c.x > c.z * 1.6 && c.y < c.x * 0.45;
            // Beacons and tail lights are there to be seen, not to see by.
            if red && k < 0.4 || e < 0.6 && k < 0.02 {
                continue;
            }
            let col = if red { AMBER } else if c.z > c.x * 0.97 { PLANT } else if c.z < c.x * 0.6 { ROOM } else { WHITE };
            // The lights along a runway or round a pad: a small pool each.
            if at.y < 0.55 && e > 0.6 && k < 0.06 {
                if row.len() < 80 {
                    let top = c.max_element().max(1e-3);
                    row.push(Lamp { p: [at.x, 1.0, at.z], col: [0.5 + 0.5 * c.x / top, 0.5 + 0.5 * c.y / top, 0.45 + 0.5 * c.z / top], power: 3.0, r: 6.0, over: false });
                }
                continue;
            }
            let bright = if e > 0.6 { 2.0 + 1.4 * (k / 0.25).min(1.0) } else { 0.9 + 0.8 * (k / 0.25).min(1.0) };
            let at = out(at);
            match lamps.iter_mut().find(|l| l.0.distance_squared(at) < 14.0) {
                Some(l) if l.2 < bright => *l = (at, col, bright),
                Some(_) => {}
                None => lamps.push((at, col, bright)),
            }
        }
        lamps.sort_by(|a, b| b.2.total_cmp(&a.2));
        lamps.truncate(5);
        // Any real building has a light over its door.
        let ground = roof.iter().filter(|r| **r).count() as f32 * C * C;
        let mut over = None;
        if ground > 14.0 && lamps.iter().filter(|l| l.2 > 1.9).count() < 2 {
            let door = out(Vec3::new(0.0, 3.4, 0.0));
            if lamps.iter().all(|l| l.0.distance_squared(door) > 14.0 || l.2 < 1.9) {
                lamps.push((door, WHITE, 2.8));
                over = Some(door);
            }
        }
        // What walls and haze throw back of all that, from over each side: between
        // the pools and behind the houses it is never black.
        let glows = half.into_iter().flat_map(|(x, z)| [[x + 1.5, 0.0], [-x - 1.5, 0.0], [0.0, z + 1.5], [0.0, -z - 1.5]]);
        let lamps = lamps
            .into_iter()
            .map(|(p, col, bright)| {
                // Low enough for pools with dark between them.
                let y = (p.y * 0.7).clamp(1.8, 4.2);
                Lamp { p: [p.x, y, p.z], col, power: bright * (y * y + 3.0), r: if bright > 1.9 { 8.0 + y * 1.5 } else { 8.0 }, over: false }
            })
            .chain(glows.map(|[x, z]| Lamp { p: [x, 6.0, z], col: FLOOD, power: GLOW * 39.0, r: 22.0, over: true }))
            .chain(row)
            .collect();
        let at = |k: usize| (k as i32 - side) as f32 * C + C * 0.5;
        let cover = roof.iter().enumerate().filter(|r| *r.1).map(|(i, _)| [at(i % wide), at(i / wide)]).collect();
        Self { lamps, cover, door: over }
    }
}
