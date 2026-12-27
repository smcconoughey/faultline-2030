//! What the ground looks like from a little way off: its colour and height, in
//! a layer of the land texture of its own, for whatever stands on it (`fs_model`
//! in shader.wgsl). The sums are those of `fs_terrain` in land.wgsl with photos
//! and noise left at their means.
use crate::assets3d::World;
use crate::bases::unhalf;
use crate::land::{half_float, MARGIN};
use glam::Vec3;

/// Which layer of the land texture this is.
pub const LAYER: u32 = 4;

pub struct Soil {
    /// Mean colours of the six ground materials.
    tones: [Vec3; 6],
    snow: bool,
    sand: bool,
    wet: bool,
    /// The land's own colours and turf.
    land: Vec<u16>,
    size: usize,
    half: f32,
    /// How open to the sky and how worn each point of the height texture is.
    shade: Vec<[u8; 2]>,
}

/// The ground as painted so far.
pub struct Ground<'a> {
    pub splat: &'a [u8],
    pub splat_size: usize,
    pub roads: &'a [[u16; 4]],
    pub yards: &'a [[u16; 4]],
    pub dug: &'a crate::digs::Paint,
    pub fine: &'a [f32],
}

/// Texels to upload: x, z, width, height.
pub struct Patch {
    pub at: [u32; 4],
    pub texels: Vec<[u16; 4]>,
}

/// What to repaint, as boxes from (x, z) to (x, z): those lying close are
/// joined, far ones are not, so the ground between two bases is left alone.
pub fn areas(boxes: impl IntoIterator<Item = [f32; 4]>) -> Vec<[f32; 4]> {
    let size = |b: [f32; 4]| (b[2] - b[0]) * (b[3] - b[1]);
    let both = |a: [f32; 4], b: [f32; 4]| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])];
    let mut out: Vec<[f32; 4]> = Vec::new();
    for mut b in boxes {
        while let Some(i) = out.iter().position(|&o| size(both(o, b)) < 1.3 * (size(o) + size(b))) {
            b = both(out.swap_remove(i), b);
        }
        out.push(b);
    }
    // All over the map, as when a save is loaded: once is quicker.
    if out.len() > 16 { out.into_iter().reduce(both).into_iter().collect() } else { out }
}

/// The same round many points, `margin` metres out from each.
pub fn areas_round(points: impl IntoIterator<Item = (f32, f32)>, margin: f32) -> Vec<[f32; 4]> {
    let mut tiles = std::collections::BTreeMap::new();
    for (x, z) in points {
        let b = tiles.entry(((x / 32.0).floor() as i32, (z / 32.0).floor() as i32)).or_insert([x, z, x, z]);
        *b = [b[0].min(x), b[1].min(z), b[2].max(x), b[3].max(z)];
    }
    areas(tiles.into_values().map(|b| [b[0] - margin, b[1] - margin, b[2] + margin, b[3] + margin]))
}

fn ss(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn lum(c: Vec3) -> f32 {
    c.dot(Vec3::new(0.2126, 0.7152, 0.0722))
}
const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Where between which cells of an `n` x `n` grid a point lies.
fn cell(n: usize, fx: f32, fz: f32) -> (usize, f32, f32) {
    let m = n as f32 - 1.001;
    let (fx, fz) = (fx.clamp(0.0, m), fz.clamp(0.0, m));
    (fz as usize * n + fx as usize, fx.fract(), fz.fract())
}
fn blend(n: usize, (i, tx, tz): (usize, f32, f32), at: impl Fn(usize) -> f32) -> f32 {
    mix(mix(at(i), at(i + 1), tx), mix(at(i + n), at(i + n + 1), tx), tz)
}

impl Soil {
    pub fn new(w: &World, look: &crate::looks::Look, land: &[u16], size: usize, heights: &[u16]) -> Self {
        let tones = std::array::from_fn(|k| Vec3::from_array(std::array::from_fn(|i| crate::assets3d::srgb_to_linear(w.info["layerColors"][k][i].as_f64().unwrap_or(128.0) as f32 / 255.0) * look.layers[k][i])));
        let cover = crate::weather::Cover::of(look);
        let mut soil = Self { tones, snow: cover == crate::weather::Cover::Snow, sand: cover == crate::weather::Cover::Sand, wet: !w.ice, land: land[..size * size * 4].to_vec(), size, half: w.half, shade: Vec::new() };
        soil.shaded(Self::shade_of(heights));
        soil
    }

    /// Take the shade and wear from a new height texture.
    pub fn shaded(&mut self, shade: Vec<[u8; 2]>) {
        self.shade = shade;
    }
    pub fn shade_of(heights: &[u16]) -> Vec<[u8; 2]> {
        heights.chunks_exact(4).map(|t| [(unhalf(t[2]) * 255.0) as u8, (unhalf(t[3]) * 255.0) as u8]).collect()
    }

    /// Colour and height over (x, z)..(x, z).
    pub fn paint(&self, g: &Ground, area: [f32; 4]) -> Patch {
        let ld = self.half + MARGIN;
        let to = |v: f32| ((v + ld) / (2.0 * ld) * self.size as f32).clamp(0.0, self.size as f32 - 1.0) as usize;
        let (x0, z0, x1, z1) = (to(area[0]), to(area[1]), to(area[2]) + 1, to(area[3]) + 1);
        let row = |iz: usize| (x0..x1).map(move |ix| self.texel(g, ix, iz).map(half_float));
        let jobs = if (x1 - x0) * (z1 - z0) < 6000 { 1 } else { std::thread::available_parallelism().map_or(4, |n| n.get()).min(8) };
        let n = z1 - z0;
        let texels = std::thread::scope(|s| {
            let hs: Vec<_> = (0..jobs).map(|j| s.spawn(move || (z0 + n * j / jobs..z0 + n * (j + 1) / jobs).flat_map(row).collect::<Vec<_>>())).collect();
            hs.into_iter().flat_map(|h| h.join().expect("soil")).collect()
        });
        Patch { at: [x0 as u32, z0 as u32, (x1 - x0) as u32, n as u32], texels }
    }

    fn texel(&self, g: &Ground, ix: usize, iz: usize) -> [f32; 4] {
        let (half, ld) = (self.half, self.half + MARGIN);
        let i = iz * self.size + ix;
        let at = |k: usize| (k as f32 + 0.5) / self.size as f32 * 2.0 * ld - ld;
        let (x, z) = (at(ix), at(iz));
        let inside = x.abs().max(z.abs()) < half;
        let (u, t) = (x.clamp(-half, half), z.clamp(-half, half));
        let sn = g.splat_size;
        let sc = cell(sn, (u / (2.0 * half) + 0.5) * sn as f32 - 0.5, (t / (2.0 * half) + 0.5) * sn as f32 - 0.5);
        let sp: [f32; 4] = std::array::from_fn(|c| blend(sn, sc, |k| f32::from(g.splat[k * 4 + c]) / 255.0));
        let sv = g.fine.len().isqrt();
        let per = (sv - 1) as f32 / (2.0 * half);
        let hc = cell(sv, (u + half) * per, (t + half) * per);
        let h = blend(sv, hc, |k| g.fine[k]) + if g.dug.untouched() { 0.0 } else { g.dug.lift(u, t) };
        let (open, worn) = (blend(sv, hc, |k| f32::from(self.shade[k][0])) / 255.0, blend(sv, hc, |k| f32::from(self.shade[k][1])) / 255.0);
        let (dx, dz) = ((g.fine[hc.0 + 1] - g.fine[hc.0]) * per, (g.fine[hc.0 + sv] - g.fine[hc.0]) * per);
        let up = 1.0 / (1.0 + dx * dx + dz * dz).sqrt();

        let four = |t: &[u16]| [unhalf(t[0]), unhalf(t[1]), unhalf(t[2]), unhalf(t[3])];
        let [lr, lg, lb, turf] = four(&self.land[i * 4..i * 4 + 4]);
        let (land, rd, yd) = (v(lr, lg, lb), four(&g.roads[i]), four(&g.yards[i]));
        let (snow, sand) = (self.snow, self.sand);
        let green = !snow && !sand;
        let [t0, t1, t2, t3, t4, t5] = self.tones;

        // Soil, turf, earth.
        let mut c = t0.lerp(t3, ss(0.05, 0.95, turf * (1.0 - sp[0])) * 0.9);
        let bed = if inside && !snow { worn * 0.8 } else { 0.0 };
        let earth = ss(0.06, 0.94, sp[0].max(bed));
        if snow {
            c = c.lerp((t0 * v(0.84, 0.89, 0.97)).lerp(t1 * v(0.72, 0.78, 0.9), 0.5), earth * 0.75);
        } else {
            let brown = if green { t1.lerp(lum(t1) * v(1.06, 1.0, 0.64), 0.6) } else { t1 };
            if green {
                c = c.lerp(lum(c) * v(1.3, 1.15, 0.62), ss(0.02, 0.4, sp[0]) * 0.3);
            }
            c = c.lerp(brown * mix(1.0, 0.82, bed), earth);
        }
        c *= land;
        // Rock.
        let steep = ss(0.86, 0.72, up) * (1.0 - sp[2].max(sp[3])) * if green && self.wet { ss(2.1, 3.3, h) } else { 1.0 };
        let rocky = sp[1].max(steep);
        if rocky > 0.01 {
            let mut rc = t2 * Vec3::ONE.lerp(land, 0.45);
            let mut cap = ss(0.8, 0.93, up) * 0.3;
            if snow {
                rc = rc.lerp(lum(rc) * v(0.86, 0.92, 1.04), 0.42) * 1.2;
                cap = ss(0.84, 0.95, up);
            } else if sand {
                cap = ss(0.8, 0.98, up) * 0.62;
            }
            c = c.lerp(rc.lerp(c, cap), ss(0.25, 0.75, rocky) * (1.0 - cap * ss(1.4, 0.6, rocky + steep)));
        }
        // Squares and lots.
        if sp[3] > 0.01 {
            let mut p = t5;
            if snow {
                p = p.lerp(t0 * 0.94, 0.4);
            } else if sand {
                p = (p.lerp(t0 * (lum(p) / lum(t0).max(0.01)), 0.85) * 1.12).lerp(t0 * 0.96, 0.4);
            }
            c = c.lerp(p, ss(0.08, 0.85, sp[3]));
        }
        // Dirt tracks.
        let (lat, e0) = (rd[0].abs(), rd[2]);
        let built = h > -0.15;
        let lost = rd[3] < 0.0 && rd[1] < 0.0;
        if built && e0 > -4.2 && rd[3] < 0.0 {
            let grey = Vec3::splat(lum(land));
            let clay = if green { t1.lerp(lum(t1) * v(1.13, 1.0, 0.85), 0.6) * land.lerp(grey, 0.5) } else { t1 * land };
            let q = if snow { (t0 * v(0.84, 0.88, 0.95)).lerp((t1 * 0.75).lerp(t0 * v(0.66, 0.73, 0.83), 0.65), 0.4) } else { clay * 0.96 };
            c = c.lerp(q, ss(-0.9, 0.9, if lost { 1.9 - lat } else { e0 }) * (-rd[3]).min(1.0));
        }
        // Yards and their streets.
        let near = yd[0].max(yd[2]);
        let mut yard = 0.0;
        let mut firm = sp[3];
        if built && near > -4.2 {
            let old = yd[3] > 3.5 && yd[3] < 4.5;
            let loose = if yd[3] > 4.5 { 1.0 } else { 0.0 };
            let pad = ss(0.2, 0.9, yd[2] - yd[0]);
            let way = ss(mix(-0.7, -0.16, pad), mix(0.35, 0.16, pad), yd[0]);
            yard = ss(-0.8, 0.5, yd[2]).max(way);
            if !snow {
                c = c.lerp(c.lerp(Vec3::splat(lum(c)), 0.45) * v(0.94, 0.9, 0.82), ss(-3.6, 0.2, near) * 0.6);
            }
            let gravel = (lum(t5) * v(0.98, 0.9, 0.78)).lerp(t0 * 0.8, if sand { 0.7 } else { 0.2 });
            // Mixed from what lies there: grey on cinder, not the yellow of the fields.
            let cast = land / lum(land).max(0.01);
            let cast = Vec3::ONE.lerp(cast * 0.88, if snow { 0.0 } else { ss(1.15, 1.4, cast.z / cast.x.max(0.01)) });
            let mut p = (t5 * cast * if old { v(0.94, 0.94, 0.91) } else { v(1.04, 1.03, 1.0) }).lerp(gravel, loose);
            if way > 0.0 {
                p = p.lerp(t4 * if snow { v(1.2, 1.15, 1.08) } else { v(1.42, 1.3, 1.13) } + 0.016, (way / yard.max(0.001)).min(1.0));
            }
            if snow {
                p = p.lerp(t0 * 0.94, 0.1 + 0.4 * ss(2.2, 0.0, near));
            } else if sand {
                p = p.lerp(t0 * (lum(p) / lum(t0).max(0.01)), 0.18).lerp(t0 * land * 0.95, 0.04 + 0.42 * ss(2.6, 0.0, near));
            }
            c = c.lerp(p, yard);
            firm = firm.max(yard * (1.0 - loose));
        }
        // Roads.
        if built && e0 > -4.2 && rd[3] >= 0.0 {
            let town = ss(0.35, 0.6, sp[3]);
            let there = 1.0 - (-rd[1]).clamp(0.0, 1.0);
            if green {
                c = c.lerp(lum(c) * v(1.13, 1.0, 0.8), ss(-2.4, 0.0, e0) * (1.0 - town) * (1.0 - yard) * there * 0.5);
            }
            c = c.lerp(v(0.235, 0.226, 0.208), ss(-2.9, -2.3, e0) * town);
            let mut p = t4 * if snow { v(1.1, 1.04, 0.96) } else { v(1.36, 1.12, 0.86) } * if rd[3] > 1.7 { 1.32 } else { 1.0 };
            if snow {
                p = p.lerp(t0 * v(0.78, 0.83, 0.9), 0.25).lerp(t0 * 0.95, ss(1.3, -0.1, e0) * 0.8);
            } else if sand {
                p = (p.lerp(t0 * (lum(p) / lum(t0).max(0.01)), 0.6) * 1.25).lerp(t0 * land * 0.95, ss(1.7, -0.1, e0) * 0.75 + 0.1);
            }
            let top = ss(-0.3, 0.25, e0) * there;
            c = c.lerp(p, top);
            firm = firm.max(top);
        }
        // Ground dug over.
        let dg = if g.dug.untouched() { [9.0, 0.0, 0.0, 0.0] } else { g.dug.texel(i) };
        if dg[1] + dg[3] > 0.02 {
            let grey = Vec3::splat(lum(t1));
            let (heap, path) = if snow {
                let e = (t1.lerp(grey, 0.5) * v(0.5, 0.48, 0.48)).lerp(t0 * 0.8, 0.46);
                (e, (t0 * v(0.7, 0.73, 0.79)).lerp(e, 0.3))
            } else if sand {
                let e = t0.lerp(t1, 0.35) * land * v(0.8, 0.74, 0.66);
                (e, (t0 * land).lerp(e, 0.7) * 0.86)
            } else {
                let clay = t1.lerp(lum(t1) * v(1.16, 1.0, 0.83), 0.6) * land.lerp(Vec3::splat(lum(land)), 0.6);
                (clay * 0.72, clay * 0.98)
            };
            c = c.lerp(path, dg[3] * (1.0 - firm * 0.75)).lerp(heap, ss(0.0, 0.15, dg[1]));
        }
        if inside {
            let ao = mix(0.44, 1.0, open);
            c *= v(0.88, 0.93, 1.04).lerp(Vec3::ONE, ao) * ao;
        }
        if self.wet {
            c *= mix(1.0, 0.6, ss(0.5, 0.12, h));
        }
        [c.x, c.y, c.z, h]
    }
}
