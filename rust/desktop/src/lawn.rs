//! The tufts of the grass carpet worth drawing: those in view, on ground
//! where grass may grow. `vs_grass` has the last word on each.
use crate::bases::{Paint, unhalf};
use crate::cull::{Bounds, Views};
use eframe::egui_wgpu::wgpu;
use glam::Vec3;

/// Cells along the carpet, a metre each, one tuft to a cell (as in `vs_grass`).
pub const SIDE: u32 = 116;

pub struct Lawn {
    /// Square metres along the map, and where the first one starts.
    n: usize,
    lo: f32,
    half: f32,
    /// How thick grass can get on each square metre, 0..=255, painted
    /// ground aside, and the ground's height there.
    rich: Vec<(u8, f32)>,
}

/// The tufts drawn this frame.
pub struct Tufts {
    pub buf: wgpu::Buffer,
    pub ids: Vec<u32>,
    /// `Lawn::thick` where it has been asked for, until the ground is repainted.
    pub thick: Vec<Option<u8>>,
}

fn ss(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Texels a linear sample can touch, for uv from `a` to `b`.
fn span(a: f32, b: f32, size: usize) -> std::ops::RangeInclusive<usize> {
    let at = |v: f32| (v * size as f32 - 0.5).floor().max(0.0) as usize;
    at(a).min(size - 1)..=(at(b) + 1).min(size - 1)
}

impl Lawn {
    /// `texels`: the height texture, `sv` a side.
    pub fn new(half: f32, texels: &[u16], sv: usize, paint: &Paint) -> Self {
        let (n, lo) = (half.ceil() as usize * 2, -half.ceil());
        let mut lawn = Self { n, lo, half, rich: vec![(0, 0.0); n * n] };
        lawn.redo([lo, lo, -lo, -lo], texels, sv, paint);
        lawn
    }

    /// Look again at the ground from (x, z) to (x, z).
    pub fn redo(&mut self, area: [f32; 4], texels: &[u16], sv: usize, paint: &Paint) {
        let (size, wide) = (paint.size, paint.ld * 2.0);
        let uv = |k: usize, w: f32| ((k as f32 + self.lo) / w + 0.5, (k as f32 + 1.0 + self.lo) / w + 0.5);
        let cell = |v: f32| (v - self.lo).clamp(0.0, self.n as f32) as usize;
        for z in cell(area[1])..cell(area[3].ceil()) {
            for x in cell(area[0])..cell(area[2].ceil()) {
                let (mut hi, mut open, mut road) = (0.0f32, 0.0f32, f32::MAX);
                let ((a, b), (c, d)) = (uv(x, self.half * 2.0), uv(z, self.half * 2.0));
                for j in span(c, d, sv) {
                    for i in span(a, b, sv) {
                        let t = (j * sv + i) * 4;
                        (hi, open) = (hi.max(unhalf(texels[t + 1]) * 40.0 - 6.0), open.max(unhalf(texels[t + 2])));
                    }
                }
                let ((a, b), (c, d)) = (uv(x, wide), uv(z, wide));
                for j in span(c, d, size) {
                    for i in span(a, b, size) {
                        road = road.min(unhalf(paint.old[j * size + i][2]));
                    }
                }
                let k = ss(0.25, 0.65, hi) * ss(0.36, 0.52, open) * (1.0 - ss(-0.8, 0.0, road + 1.3));
                self.rich[z * self.n + x] = ((k * 255.0).ceil() as u8, hi);
            }
        }
    }

    /// How thick, 0..=255, with the painted ground `splat` counted in.
    fn thick(&self, i: usize, j: usize, splat: &[u8], size: usize) -> u8 {
        let rich = self.rich[j * self.n + i].0;
        if rich == 0 {
            return 0;
        }
        let uv = |k: usize| ((k as f32 + self.lo) / (self.half * 2.0) + 0.5, (k as f32 + 1.0 + self.lo) / (self.half * 2.0) + 0.5);
        let ((a, b), (c, d)) = (uv(i), uv(j));
        let cols = span(a, b, size);
        let mut low = [255u8; 4];
        for j in span(c, d, size) {
            for t in splat[(j * size + cols.start()) * 4..=(j * size + cols.end()) * 4 + 3].chunks_exact(4) {
                for (l, &t) in low.iter_mut().zip(t) {
                    *l = (*l).min(t);
                }
            }
        }
        let [r, g, b, a] = low.map(|v| f32::from(v) / 255.0);
        let k = (1.0 - ss(0.06, 0.20, b)) * (1.0 - ss(0.18, 0.36, g)) * (1.0 - ss(0.16, 0.42, r)) * (1.0 - ss(0.3, 0.6, a));
        (f32::from(rich) * k).ceil() as u8
    }

    /// The tufts to draw round (x, z), in order, on ground painted `splat`.
    /// `trod`: x, z and reach of what lies or stands in the grass; how far it
    /// presses a tuft down, 0..=255, goes in the upper half of the number.
    pub fn list(&self, x: f32, z: f32, trod: &[[f32; 3]], splat: &[u8], size: usize, v: &Views, out: &mut Tufts) {
        out.ids.clear();
        out.thick.resize(self.rich.len(), None);
        let mid = (SIDE / 2) as f32;
        let (x0, z0) = (x.floor() - mid, z.floor() - mid);
        let mut flat = vec![0u8; if trod.is_empty() { 0 } else { (SIDE * SIDE) as usize }];
        for t in trod {
            let far = t[2] + 0.9;
            let side = |c: f32| (c - far).floor().max(0.0) as u32..((c + far).ceil().max(0.0) as u32).min(SIDE);
            for j in side(t[1] - z0) {
                for i in side(t[0] - x0) {
                    let d = (i as f32 + 0.5 + x0 - t[0]).hypot(j as f32 + 0.5 + z0 - t[1]);
                    let f = &mut flat[(j * SIDE + i) as usize];
                    *f = (*f).max((255.0 * (1.0 - ss(t[2] * 0.7, far, d))) as u8);
                }
            }
        }
        for id in 0..SIDE * SIDE {
            let (cx, cz) = (x0 + (id % SIDE) as f32, z0 + (id / SIDE) as f32);
            // None grows within five metres of the border.
            if (cx + 0.5).abs().max((cz + 0.5).abs()) - 0.5 > self.half - 5.0 {
                continue;
            }
            let (i, j) = ((cx - self.lo) as usize, (cz - self.lo) as usize);
            let at = j * self.n + i;
            let thick = *out.thick[at].get_or_insert_with(|| self.thick(i, j, splat, size));
            if thick == 0 {
                continue;
            }
            // Nearest the tuft can be to the middle.
            let (dx, dz) = (((cx + 0.5 - x).abs() - 0.5).max(0.0), ((cz + 0.5 - z).abs() - 0.5).max(0.0));
            let ring = 1.0 - ss(42.0, 56.0, (dx * dx + dz * dz).sqrt());
            // The tallest is 1.54 times this, and none under 0.08 is drawn.
            if ring * f32::from(thick) / 255.0 > 0.05 && v.seen(&Bounds { c: Vec3::new(cx + 0.5, self.rich[at].1, cz + 0.5), h: Vec3::ZERO, r: 3.0 }) {
                out.ids.push(id | flat.get(id as usize).map_or(0, |f| u32::from(*f) << 16));
            }
        }
    }
}
