//! Ground cover planted by the client: grass, weeds, ferns and dry tufts in
//! drifts over the open ground, and pebbles strewn round rock and bare
//! earth. Purely decoration (the simulation never sees it), laid out from the
//! map's own terrain splat so it keeps off roads, pads, cliffs, water,
//! bridges, buildings and the ground around every start where bases grow.
use crate::assets3d::{self, World};
use crate::looks::Look;
use crate::view3d::{Draw, Inst};
use glam::{Mat4, Quat, Vec3};

/// A stable pseudo-random number in [0, 1) for a point and a seed.
pub fn hash(x: f32, z: f32, seed: u32) -> f32 {
    let mut h = (x.to_bits() ^ 0x9e37_79b9).wrapping_mul(0x85eb_ca6b)
        ^ z.to_bits().wrapping_mul(0xc2b2_ae35)
        ^ seed.wrapping_mul(0x27d4_eb2f);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    (h >> 8) as f32 / (1u32 << 24) as f32
}

fn lattice(ix: i32, iz: i32, seed: u32) -> f32 {
    hash(ix as f32, iz as f32, seed)
}

/// Smooth value noise in [0, 1).
pub fn vnoise(x: f32, z: f32, seed: u32) -> f32 {
    let (fx, fz) = (x.floor(), z.floor());
    let (ix, iz) = (fx as i32, fz as i32);
    let (u, v) = (x - fx, z - fz);
    let (u, v) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
    let a = lattice(ix, iz, seed) + (lattice(ix + 1, iz, seed) - lattice(ix, iz, seed)) * u;
    let b =
        lattice(ix, iz + 1, seed) + (lattice(ix + 1, iz + 1, seed) - lattice(ix, iz + 1, seed)) * u;
    a + (b - a) * v
}

fn sstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The terrain splat at a point: (alt ground, rock, road, pad), 0-1.
fn splat(w: &World, x: f32, z: f32) -> [f32; 4] {
    let sp = w.splat_size as f32;
    let px = (((x + w.half) / (w.half * 2.0)) * sp).clamp(0.0, sp - 1.0) as usize;
    let pz = (((z + w.half) / (w.half * 2.0)) * sp).clamp(0.0, sp - 1.0) as usize;
    let i = (pz * w.splat_size as usize + px) * 4;
    let s = &w.splat[i..i + 4];
    [
        s[0] as f32 / 255.0,
        s[1] as f32 / 255.0,
        s[2] as f32 / 255.0,
        s[3] as f32 / 255.0,
    ]
}

/// Road or concrete pad underfoot.
pub fn paved(w: &World, x: f32, z: f32) -> bool {
    let s = splat(w, x, z);
    s[2] + s[3] > 0.5
}

/// Ground cover for a map, as scenery draws.
pub fn ground_cover(w: &World, look: &Look) -> Vec<Draw> {
    let models = assets3d::models();
    let low = crate::prefs::get().low_graphics;
    let biome = w.info["biome"].as_str().unwrap_or("temperate");
    // Tuft models for lush ground and for bare, dry ground.
    let (lush, dry): (&[&str], &[&str]) = match biome {
        "desert" => (
            &["clutter:dry:a89a68", "clutter:weed:86b050"],
            &["clutter:dry:a89a68"],
        ),
        "winter" => (&["clutter:dry:9a9a8a"], &["clutter:dry:9a9a8a"]),
        "tropical" => (
            &[
                "clutter:grass:5aa844",
                "clutter:fern:4a9a40",
                "clutter:grass:5aa844",
            ],
            &["clutter:grass:5aa844"],
        ),
        "steppe" => (
            &[
                "clutter:grass:b4aa60",
                "clutter:grass:b4aa60",
                "clutter:dry:a09060",
            ],
            &["clutter:dry:a09060"],
        ),
        _ => (
            &[
                "clutter:grass:7aa84a",
                "clutter:grass:7aa84a",
                "clutter:weed:86b050",
            ],
            &["clutter:weed:86b050", "clutter:dry:a89a68"],
        ),
    };
    let grass_hue = crate::looks::hue(look.grass);
    let rock = w.bio_rgb("rock");
    let mut out = Vec::new();
    let mut put = |id: &str,
                   x: f32,
                   y: f32,
                   z: f32,
                   s: f32,
                   sy: f32,
                   rot: f32,
                   tint: [f32; 4],
                   hue: [f32; 4]| {
        let Some(mi) = models.get(id) else { return };
        let model = &models.list[mi];
        let m = Mat4::from_scale_rotation_translation(
            Vec3::new(s, s * sy, s),
            Quat::from_rotation_y(rot),
            Vec3::new(x, y, z),
        );
        for k in 0..model.parts.len() {
            let mut inst = Inst::new(m);
            inst.tint = tint;
            inst.dust = hue;
            out.push(Draw {
                part: model.first + k as u32,
                inst,
            });
        }
    };
    let blocked = |x: f32, z: f32, pad: f32| -> bool {
        if x.abs() > w.half - 6.0 || z.abs() > w.half - 6.0 {
            return true;
        }
        if w.starts
            .iter()
            .any(|&(sx, sz)| (x - sx).hypot(z - sz) < 58.0 + pad)
        {
            return true;
        }
        if w.decks.iter().any(|d| d.at(x, z).is_some()) {
            return true;
        }
        w.civ
            .iter()
            .any(|c| (x - c.x).hypot(z - c.z) < c.w.max(c.d) * 0.62 + 1.0)
    };
    let slope = |x: f32, z: f32| {
        (w.height(x + 1.0, z) - w.height(x - 1.0, z)).abs()
            + (w.height(x, z + 1.0) - w.height(x, z - 1.0)).abs()
    };

    // Tufts, in drifts: a coarse noise field decides where the ground is
    // thick with growth and where it thins out to nothing.
    let step = 1.9f32;
    let per_cell = (look.tufts / 100.0 * step * step * if low { 0.45 } else { 1.0 }).min(0.95);
    if per_cell > 0.0 {
        let n = (w.half * 2.0 / step) as i32;
        for iz in 0..n {
            for ix in 0..n {
                let (gx, gz) = (ix as f32 * step - w.half, iz as f32 * step - w.half);
                let r0 = hash(gx, gz, 11);
                let drift =
                    vnoise(gx / 26.0, gz / 26.0, 3) * 0.65 + vnoise(gx / 9.0, gz / 9.0, 5) * 0.35;
                let dens = sstep(0.3, 0.62, drift) * 1.6;
                if r0 > per_cell * dens {
                    continue;
                }
                let x = gx + (hash(gx, gz, 12) - 0.5) * step;
                let z = gz + (hash(gx, gz, 13) - 0.5) * step;
                let s4 = splat(w, x, z);
                if s4[1] > 0.3 || s4[2] > 0.3 || s4[3] > 0.2 {
                    continue;
                }
                let y = w.height(x, z);
                if y < (if w.sea { 1.0 } else { 0.7 })
                    || slope(x, z) > 1.3
                    || blocked(x, z, hash(gx, gz, 14) * 16.0)
                {
                    continue;
                }
                let bare = s4[0] > 0.55;
                let list = if bare { dry } else { lush };
                let id = list[(hash(gx, gz, 15) * list.len() as f32) as usize % list.len()];
                let s = 0.5 + hash(gx, gz, 16) * 0.55;
                // Each tuft a shade lighter or darker, so drifts don't read as tiles.
                let v = 0.95 + hash(gx, gz, 17) * 0.35;
                put(
                    id,
                    x,
                    y - 0.05,
                    z,
                    s,
                    0.8 + hash(gx, gz, 18) * 0.5,
                    hash(gx, gz, 19) * 6.283,
                    [v, v, v, 1.0],
                    grass_hue,
                );
            }
        }
    }

    // Pebbles: small stones scattered round outcrops and over bare earth.
    let step = 3.0f32;
    let per_cell = look.pebbles / 100.0 * step * step * if low { 0.5 } else { 1.0 };
    if per_cell > 0.0 {
        let n = (w.half * 2.0 / step) as i32;
        for iz in 0..n {
            for ix in 0..n {
                let (gx, gz) = (ix as f32 * step - w.half, iz as f32 * step - w.half);
                let x = gx + (hash(gx, gz, 21) - 0.5) * step;
                let z = gz + (hash(gx, gz, 22) - 0.5) * step;
                let s4 = splat(w, x, z);
                let near_rock = sstep(0.05, 0.4, s4[1]) * (1.0 - sstep(0.75, 0.95, s4[1]));
                let p = per_cell * (0.35 + near_rock * 3.0 + s4[0] * 0.6);
                if hash(gx, gz, 23) > p || s4[2] > 0.3 || s4[3] > 0.3 {
                    continue;
                }
                let y = w.height(x, z);
                if y < 0.5 || blocked(x, z, -30.0) {
                    continue;
                }
                let s = 0.1 + hash(gx, gz, 24).powi(2) * 0.32;
                let v = 0.85 + hash(gx, gz, 25) * 0.3;
                let id = ["rock:0", "rock:1", "rock:2"][(hash(gx, gz, 26) * 3.0) as usize % 3];
                put(
                    id,
                    x,
                    y - s * 0.25,
                    z,
                    s,
                    0.7,
                    hash(gx, gz, 27) * 6.283,
                    [rock[0] * v, rock[1] * v, rock[2] * v, 0.0],
                    [0.5, 0.45, 0.38, 0.0],
                );
            }
        }
    }
    out
}
