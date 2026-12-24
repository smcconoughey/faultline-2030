//! Street light on night maps, painted once into a texture. Hundreds of
//! lamps, lit shop fronts and floodlights then cost what one does: the
//! ground, walls and units look up what reaches them (`lamp_light` in
//! shader.wgsl). Moving and short-lived lights stay real point lights.
//!
//! A texel a metre, two pictures side by side: left the light (rgb) and how
//! far up it is thrown (w: 1 for a floodlit landmark), right
//! the way it comes from (xyz) and the height of the ground (w).
use crate::assets3d::World;
use eframe::egui_wgpu::wgpu;
use crate::land::half_float;

pub struct Lights {
    /// Metres across, and texels.
    n: usize,
    half: f32,
    rgb: Vec<[f32; 3]>,
    dir: Vec<[f32; 3]>,
    up: Vec<f32>,
    ground: Vec<f32>,
    /// Walls stop light.
    wall: Vec<bool>,
    pub tex: wgpu::Texture,
}

/// Colours, linear: sodium street lamps, newer white ones, floodlights.
const AMBER: [f32; 3] = [1.0, 0.5, 0.16];
const WHITE: [f32; 3] = [1.0, 0.82, 0.58];
const FLOOD: [f32; 3] = [0.8, 0.9, 1.0];
/// Shop fronts: all near a warm white, for a pool of pure green or blue on the
/// pavement reads as the ground of a player.
const NEON: [[f32; 3]; 5] = [[1.0, 0.56, 0.44], [0.86, 0.84, 0.78], [1.0, 0.66, 0.34], [1.0, 0.8, 0.5], [0.96, 0.66, 0.62]];

fn hash(x: f32, z: f32, k: f32) -> f32 {
    let v = (x * 12.989 + z * 78.233 + k * 37.719).sin() * 43758.547;
    v - v.floor()
}

impl Lights {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, w: &World, lamps: &[[f32; 4]]) -> Self {
        let n = (w.half * 2.0) as usize;
        let at = |i: usize| i as f32 + 0.5 - w.half;
        let ground = (0..n * n).map(|i| w.height(at(i % n), at(i / n)).max(0.0)).collect();
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("street light"),
            size: wgpu::Extent3d { width: n as u32 * 2, height: n as u32, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let mut l = Lights { n, half: w.half, rgb: vec![[0.0; 3]; n * n], dir: vec![[0.0, 1e-3, 0.0]; n * n], up: vec![0.0; n * n], ground, wall: vec![false; n * n], tex };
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
        for (kind, col) in [("ports", WHITE), ("landmarks", FLOOD), ("depots", [0.74, 0.88, 1.0]), ("refineries", AMBER), ("derricks", AMBER), ("piles", WHITE)] {
            for p in map["sector"][kind].as_array().into_iter().flatten() {
                let (Some(x), Some(z)) = (p[0].as_f64(), p[1].as_f64()) else { continue };
                l.flood(x as f32, w.height(x as f32, z as f32).max(0.0), z as f32, if kind == "piles" { 3.0 } else { 9.0 }, col, if kind == "piles" { 14.0 } else { 34.0 });
            }
        }
        for (x, z) in crate::view3d::bridge_towers(w) {
            l.flood(x, 0.0, z, 9.0, AMBER, 60.0);
        }
        for d in &w.decks {
            let bays = (d.len / 14.0) as i32;
            for i in 0..=bays {
                let s = i as f32 / bays.max(1) as f32 * d.len;
                let side = if i % 2 == 0 { d.half } else { -d.half };
                let deck = faultline_core::terrain::DECK_HEIGHT as f32;
                l.lamp([d.a.0 + d.dir.0 * s - d.dir.1 * side * 0.6, deck + 5.0, d.a.1 + d.dir.1 * s + d.dir.0 * side * 0.6], AMBER, 60.0, 22.0);
            }
        }
        l.spread();
        l.upload(queue, 0, 0, n, n);
        l
    }

    fn block(&mut self, x: f32, z: f32, rot: f32, hx: f32, hz: f32) {
        let (s, c) = rot.sin_cos();
        let r = hx.hypot(hz);
        self.each(x, z, r, |l, i, dx, dz| {
            if (dx * c + dz * s).abs() < hx && (dz * c - dx * s).abs() < hz {
                l.wall[i] = true;
            }
        });
    }

    /// Texels within `r` of a point, with their offset from it.
    fn each(&mut self, x: f32, z: f32, r: f32, mut f: impl FnMut(&mut Self, usize, f32, f32)) -> [usize; 4] {
        let px = |v: f32| (v + self.half).clamp(0.0, self.n as f32 - 1.0) as usize;
        let b = [px(x - r), px(z - r), px(x + r) + 1, px(z + r) + 1];
        for iz in b[1]..b[3] {
            for ix in b[0]..b[2] {
                let (dx, dz) = (ix as f32 + 0.5 - self.half - x, iz as f32 + 0.5 - self.half - z);
                if dx * dx + dz * dz < r * r {
                    f(self, iz * self.n + ix, dx, dz);
                }
            }
        }
        b
    }

    /// Add one light; the texels it may have touched.
    pub fn lamp(&mut self, p: [f32; 3], col: [f32; 3], power: f32, r: f32) -> [usize; 4] {
        let (n, half) = (self.n, self.half);
        self.each(p[0], p[2], r, |l, i, dx, dz| {
            let up = (p[1] - l.ground[i]).max(1.0);
            let d2 = dx * dx + dz * dz + up * up;
            let win = (1.0 - (dx * dx + dz * dz) / (r * r)).max(0.0);
            let mut k = power * win * win / (d2 + 3.0);
            // Whatever stands between: a wall lets a little through round it.
            let far = dx.hypot(dz);
            let steps = (far / 1.2) as i32;
            for s in 1..steps {
                let t = s as f32 / steps as f32;
                let (x, z) = (p[0] + dx * t + half, p[2] + dz * t + half);
                let j = z.clamp(0.0, n as f32 - 1.0) as usize * n + x.clamp(0.0, n as f32 - 1.0) as usize;
                if l.wall[j] {
                    k *= 0.35;
                    if k < 0.004 {
                        return;
                    }
                }
            }
            for c in 0..3 {
                l.rgb[i][c] += col[c] * k;
            }
            let q = k / d2.sqrt();
            l.dir[i][0] -= dx * q;
            l.dir[i][1] += up * q;
            l.dir[i][2] -= dz * q;
        })
    }

    /// Floodlights on the ground round something tall, turned up at it.
    fn flood(&mut self, x: f32, y: f32, z: f32, r: f32, col: [f32; 3], power: f32) {
        for (u, v) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            self.lamp([x + u * r, y + 2.5, z + v * r], col, power, r + 9.0);
        }
        self.each(x, z, r + 6.0, |l, i, dx, dz| l.up[i] = l.up[i].max(1.0 - ((dx.hypot(dz) - r) / 6.0).clamp(0.0, 1.0)));
    }

    /// Shadows of houses widen with the way from the lamp and never end in a
    /// ruled line: what reaches the ground is smoothed over a few metres, never
    /// across a wall.
    fn spread(&mut self) {
        let n = self.n;
        const R: usize = 4;
        for step in [1, n] {
            let was = std::mem::take(&mut self.rgb);
            self.rgb = (0..n * n)
                .map(|i| {
                    let at = if step == 1 { i % n } else { i / n };
                    let (mut sum, mut all) = ([0.0f32; 3], 0.0f32);
                    for way in [-1i32, 1] {
                        for d in usize::from(way > 0)..=R {
                            if way < 0 && d > at || way > 0 && at + d >= n {
                                break;
                            }
                            let j = if way < 0 { i - d * step } else { i + d * step };
                            if self.wall[j] != self.wall[i] {
                                break;
                            }
                            let k = (R + 1 - d) as f32;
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
        let here = self.wall[iz * self.n + ix];
        let (mut sum, mut all) = ([0.0f32; 3], 0.0f32);
        for z in iz.saturating_sub(2)..(iz + 3).min(self.n) {
            for x in ix.saturating_sub(2)..(ix + 3).min(self.n) {
                let j = z * self.n + x;
                if self.wall[j] == here {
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

    pub fn upload(&self, queue: &wgpu::Queue, x0: usize, z0: usize, x1: usize, z1: usize) {
        let w = x1.saturating_sub(x0);
        if w == 0 || z1 <= z0 {
            return;
        }
        for (page, off) in [(0, 0), (1, self.n)] {
            let mut px: Vec<[u16; 4]> = Vec::with_capacity(w * (z1 - z0));
            for iz in z0..z1 {
                for ix in x0..x1 {
                    let i = iz * self.n + ix;
                    let t = if page == 0 {
                        let c = self.soft(ix, iz);
                        [c[0], c[1], c[2], self.up[i]]
                    } else {
                        let d = self.dir[i];
                        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-6);
                        [d[0] / l, d[1] / l, d[2] / l, self.ground[i]]
                    };
                    px.push(t.map(half_float));
                }
            }
            queue.write_texture(
                wgpu::TexelCopyTextureInfo { texture: &self.tex, mip_level: 0, origin: wgpu::Origin3d { x: (x0 + off) as u32, y: z0 as u32, z: 0 }, aspect: wgpu::TextureAspect::All },
                bytemuck::cast_slice(&px),
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w as u32 * 8), rows_per_image: Some((z1 - z0) as u32) },
                wgpu::Extent3d { width: w as u32, height: (z1 - z0) as u32, depth_or_array_layers: 1 },
            );
        }
    }

    /// A base building comes with its own floodlights: one over each long side.
    pub fn site(&mut self, queue: &wgpu::Queue, s: &crate::bases::Site) {
        self.block(s.x, s.z, -s.yaw, s.hx - 0.5, s.hz - 0.5);
        let (sn, c) = s.yaw.sin_cos();
        let mut b = [usize::MAX, usize::MAX, 0, 0];
        for (u, v) in [(s.hx + 1.5, 0.0), (-s.hx - 1.5, 0.0), (0.0, s.hz + 1.5), (0.0, -s.hz - 1.5)] {
            let (x, z) = (s.x + u * c + v * sn, s.z - u * sn + v * c);
            let y = self.ground[z_x(self, x, z)] + 6.0;
            let a = self.lamp([x, y, z], FLOOD, 15.0, 22.0);
            b = [b[0].min(a[0]), b[1].min(a[1]), b[2].max(a[2]), b[3].max(a[3])];
        }
        self.upload(queue, b[0], b[1], b[2], b[3]);
    }
}

fn z_x(l: &Lights, x: f32, z: f32) -> usize {
    let p = |v: f32| (v + l.half).clamp(0.0, l.n as f32 - 1.0) as usize;
    p(z) * l.n + p(x)
}
