//! Ground cover and authentic world dressing planted by the client: real
//! multi-age saplings & village yard trees, lush meadow grass & wildflowers,
//! woodland ferns, fallen logs & stumps, weathered stone/adobe/wood yard
//! enclosures, sandbag barricades, crates & fuel drums, firewood racks,
//! village market stalls, warm town streetlamps, rural utility poles,
//! highway guardrails, and alpine snow-stakes. Purely visual scenery — the
//! deterministic simulation never sees it.
use crate::assets3d::{self, World};
use crate::looks::Look;
use crate::view3d::{Draw, Inst};
use glam::{Mat4, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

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
pub fn splat(w: &World, x: f32, z: f32) -> [f32; 4] {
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

/// Exact rotated-box test against every civilian building footprint.
fn hits_civ(w: &World, x: f32, z: f32, margin: f32) -> bool {
    for c in &w.civ {
        let dx = x - c.x;
        let dz = z - c.z;
        let max_r = c.w.max(c.d) * 0.72 + margin;
        if dx * dx + dz * dz > max_r * max_r {
            continue;
        }
        let q = Quat::from_rotation_y(-c.rot);
        let ux = q * Vec3::X;
        let uz = q * Vec3::Z;
        let d = Vec3::new(dx, 0.0, dz);
        if d.dot(ux).abs() < c.w * 0.5 + margin && d.dot(uz).abs() < c.d * 0.5 + margin {
            return true;
        }
    }
    false
}

/// Checks whether `(x, z)` or a ring of radius `r` touches a road.
fn near_road(w: &World, x: f32, z: f32, r: f32, thresh: f32) -> bool {
    if splat(w, x, z)[2] > thresh {
        return true;
    }
    if r > 0.0 {
        for (ox, oz) in [(r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)] {
            if splat(w, x + ox, z + oz)[2] > thresh {
                return true;
            }
        }
    }
    false
}

/// Ground cover + static world light bulbs returned by `ground_cover`.
pub struct Cover {
    pub draws: Vec<Draw>,
    /// Warm streetlamp luminaire bulbs `(x, y, z, brightness)` for dynamic PBR lighting.
    pub lamps: Vec<[f32; 4]>,
}

/// What stands about on the map laid out last: x, z, how wide; for the herds.
pub static TAKEN: std::sync::Mutex<(String, Vec<(f32, f32, f32)>)> = std::sync::Mutex::new((String::new(), Vec::new()));

/// Ground cover and authentic 3D world dressing for a map, as scenery draws.
pub fn ground_cover(id: &str, w: &World, look: &Look, land: &crate::land::Land) -> Cover {
    let roads = crate::land::joined(id, w);
    let fields = crate::roadside::fields(w, &roads);
    let pit = crate::land::works(id);
    let crags = crate::land::zones(id, "crags");
    let tilled = |x: f32, z: f32| fields.iter().any(|f| f.at(x, z).2 > -1.0);
    let models = assets3d::models();
    let low = crate::prefs::get().low();
    let biome = w.info["biome"].as_str().unwrap_or("temperate");
    let grass_hue = |x: f32, z: f32| crate::flora::tuft(look, land.ground(w, x, z), x, z);
    let rock = w.bio_rgb("rock");
    let mut out = Vec::with_capacity(8192);
    let mut lamps: Vec<[f32; 4]> = Vec::with_capacity(128);
    // Street lamps show only where the sun is low or weak.
    // In the far north it is low at noon too.
    let noon = if id == "frozenisles" { 1.35 } else { look.sun_i * look.sun_el.to_radians().sin() };
    let lit = sstep(1.35, 0.7, noon).max(look.night);
    let mut poles: Vec<(Vec3, Vec3)> = Vec::with_capacity(128);

    // Spatial keepout list `(x, z, radius)` for placed solid props so walls,
    // stalls, crates, woodpiles, yard trees, lamps & poles never overlap.
    let mut placed: Vec<(f32, f32, f32)> = Vec::with_capacity(1024);

    let snows = biome != "winter" && crate::view3d::snowline(w) > 0.0;
    let put_xform = |out: &mut Vec<Draw>,
                     id: &str,
                     pos: Vec3,
                     scale: Vec3,
                     rot: Quat,
                     tint: [f32; 4],
                     dust: [f32; 4]| {
        // Above the snow line stand young spruces and bare twigs, no summer green.
        let (mut id, mut scale) = (id, scale);
        if snows && matches!(id, "env:fern_cluster" | "env:fence_wood" | "env:bush" | "env:log" | "env:grass" | "env:grass_patch" | "env:grass_tall") && land.snow(w, pos.x, pos.z) > 0.3 {
            if id != "env:bush" {
                return;
            }
            id = if hash(pos.x, pos.z, 457) < 0.4 { "tree:snowpine" } else { "tree:dead" };
            scale *= 0.34;
        }
        let Some(mi) = models.get(crate::flora::shrub(id, pos.x, pos.z)) else { return };
        let model = &models.list[mi];
        let m = Mat4::from_scale_rotation_translation(scale, rot, pos);
        for k in 0..model.parts.len() {
            let mut inst = Inst::new(m);
            inst.tint = tint;
            // Without a colour of its own a thing weathers as the houses do;
            // small stones stay dark, or they would show as specks.
            if dust != [0.0; 4] || tint[3] < 2.5 || id.starts_with("rock:") {
                inst.dust = dust;
            }
            out.push(Draw {
                part: model.first + k as u32,
                inst,
            });
        }
    };

    let put = |out: &mut Vec<Draw>,
               id: &str,
               x: f32,
               y: f32,
               z: f32,
               s: f32,
               sy: f32,
               yaw: f32,
               tint: [f32; 4],
               dust: [f32; 4]| {
        put_xform(
            out,
            id,
            Vec3::new(x, y, z),
            Vec3::new(s, s * sy, s),
            Quat::from_rotation_y(yaw),
            tint,
            dust,
        );
    };

    let in_bounds = |x: f32, z: f32, margin: f32| -> bool {
        x.abs() < w.half - margin && z.abs() < w.half - margin
    };
    let in_start = |x: f32, z: f32, rad: f32| -> bool {
        w.starts.iter().any(|&(sx, sz)| (x - sx).hypot(z - sz) < rad)
    };
    let scars = crate::scars::of(id);
    let in_keepout = |x: f32, z: f32, pad: f32| -> bool {
        w.keepouts
            .iter()
            .any(|&(kx, kz, kr)| (x - kx).hypot(z - kz) < kr + pad)
            || tilled(x, z)
            || crate::scars::clear(&scars, x, z) < pad
    };
    let on_deck = |x: f32, z: f32| -> bool {
        w.decks.iter().any(|d| d.at(x, z).is_some())
    };
    let near_tree = |x: f32, z: f32, pad: f32| -> bool {
        let r2 = pad * pad;
        w.trees
            .iter()
            .any(|(_, p)| (x - p.x).powi(2) + (z - p.z).powi(2) < r2)
    };
    let slope = |x: f32, z: f32| -> f32 {
        (w.height(x + 1.0, z) - w.height(x - 1.0, z)).abs()
            + (w.height(x, z + 1.0) - w.height(x, z - 1.0)).abs()
    };

    let living_trees: Vec<&str> = w
        .tree_types
        .iter()
        .map(String::as_str)
        .filter(|t| *t != "dead")
        .collect();
    let pick_tree = |k: f32, x: f32, z: f32| -> Option<&'static str> {
        if living_trees.is_empty() {
            return None;
        }
        let ty = living_trees[(k * living_trees.len() as f32) as usize % living_trees.len()];
        Some(crate::flora::species(w, ty, x, z))
    };
    let bush_hue = |k: f32| -> [f32; 4] {
        if biome == "desert" { [0.0; 4] } else { crate::flora::leaf(look, "bush", k * 900.0, k * 370.0) }
    };

    // =========================================================================
    // 1. MULTI-AGE FOREST UNDERSTORY AROUND EXISTING TREES
    //    Young saplings of the map's real tree models + woodland bushes, ferns,
    //    fallen logs & stumps (on winter maps: clean alpine saplings & timber,
    //    zero noisy grey paper scraps on clean snow!).
    // =========================================================================
    {
        let max_per_tree = if low { 1usize } else { 2usize };
        for (ti, (_, tp)) in w.trees.iter().enumerate() {
            if !in_bounds(tp.x, tp.z, 6.0)
                || in_start(tp.x, tp.z, 50.0)
                || on_deck(tp.x, tp.z)
            {
                continue;
            }
            // Young sapling beside ~45% of adult trees for multi-age forest canopies.
            if !low && hash(tp.x, tp.z, 197) < 0.45 {
                if let Some(tid) = pick_tree(hash(tp.x, tp.z, 198), tp.x, tp.z) {
                    let ang = hash(tp.x, tp.z, 199) * TAU;
                    let dist = 2.4 + hash(tp.x, tp.z, 200) * 2.5;
                    let sx = tp.x + ang.cos() * dist;
                    let sz = tp.z + ang.sin() * dist;
                    let sy = w.height(sx, sz);
                    if in_bounds(sx, sz, 7.0)
                        && !in_start(sx, sz, 52.0)
                        && !in_keepout(sx, sz, 3.0)
                        && !on_deck(sx, sz)
                        && !hits_civ(w, sx, sz, 2.4)
                        && !near_road(w, sx, sz, 2.8, 0.12)
                        && sy > 0.75
                        && slope(sx, sz) < 1.15
                    {
                        let sc = 0.42 + hash(sx, sz, 202) * 0.28;
                        let v = 0.86 + hash(sx, sz, 203) * 0.26;
                        let lean_x = (hash(sx, sz, 204) - 0.5) * 0.16;
                        let lean_z = (hash(sx, sz, 205) - 0.5) * 0.16;
                        let rot = Quat::from_rotation_y(hash(sx, sz, 206) * TAU)
                            * Quat::from_rotation_x(lean_x)
                            * Quat::from_rotation_z(lean_z);
                        put_xform(
                            &mut out,
                            &format!("tree:{tid}"),
                            Vec3::new(sx, sy - 0.12, sz),
                            Vec3::new(sc, sc * (0.9 + hash(sx, sz, 207) * 0.25), sc),
                            rot,
                            [v, v, v, 1.0],
                            crate::flora::leaf(look, tid, sx, sz),
                        );
                    }
                }
            }

            let count = 1 + (hash(tp.x, tp.z, 201) * max_per_tree as f32) as usize;
            for k in 0..count {
                let seed = 210 + (k as u32) * 19 + (ti as u32 % 7);
                let ang = hash(tp.x, tp.z, seed) * TAU;
                let dist = 1.3 + hash(tp.x, tp.z, seed + 1) * 2.5;
                let x = tp.x + ang.cos() * dist;
                let z = tp.z + ang.sin() * dist;
                if !in_bounds(x, z, 6.0)
                    || in_start(x, z, 48.0)
                    || in_keepout(x, z, 1.5)
                    || on_deck(x, z)
                    || hits_civ(w, x, z, 1.4)
                    || near_road(w, x, z, 1.8, 0.16)
                {
                    continue;
                }
                let y = w.height(x, z);
                if y < 0.65 || slope(x, z) > 1.35 {
                    continue;
                }
                let r = hash(tp.x, tp.z, seed + 2);
                let yaw = hash(tp.x, tp.z, seed + 3) * TAU;
                let v = 0.86 + hash(tp.x, tp.z, seed + 4) * 0.28;
                match biome {
                    "winter" => {
                        // Cut stumps only: a log under snow looks like a stray slab.
                        if r < 0.14 {
                            let s = 0.68 + hash(tp.x, tp.z, seed + 5) * 0.42;
                            put(&mut out, "env:stump", x, y - 0.06, z, s, 0.9, yaw, [0.95, 0.95, 0.95, 3.0], [0.0; 4]);
                        }
                    }
                    "desert" => {
                        if r < 0.72 {
                            let s = 0.80 + hash(tp.x, tp.z, seed + 5) * 0.62;
                            put(&mut out, "env:desert_bush", x, y - 0.04, z, s, 0.88 + hash(tp.x, tp.z, seed + 6) * 0.35, yaw, [v, v, v, 1.0], [0.0; 4]);
                        }
                    }
                    "tropical" => {
                        if r < 0.55 {
                            let s = 0.95 + hash(tp.x, tp.z, seed + 5) * 0.65;
                            put(&mut out, "env:fern_cluster", x, y - 0.04, z, s, 0.92 + hash(tp.x, tp.z, seed + 6) * 0.35, yaw, [v, v, v, 1.0], grass_hue(x, z));
                        } else if r < 0.88 {
                            let s = 0.88 + hash(tp.x, tp.z, seed + 5) * 0.65;
                            put(&mut out, "env:bush", x, y - 0.05, z, s, 0.88 + hash(tp.x, tp.z, seed + 6) * 0.4, yaw, [v, v, v, 1.0], bush_hue(r));
                        } else {
                            let s = 0.72 + hash(tp.x, tp.z, seed + 5) * 0.45;
                            put(&mut out, "env:log", x, y - 0.06, z, s, 0.9, yaw, [0.9, 0.92, 0.86, 0.0], [0.0; 4]);
                        }
                    }
                    _ => {
                        if r < 0.36 {
                            let s = 0.82 + hash(tp.x, tp.z, seed + 5) * 0.64;
                            put(&mut out, "env:bush", x, y - 0.05, z, s, 0.88 + hash(tp.x, tp.z, seed + 6) * 0.38, yaw, [v, v, v, 1.0], bush_hue(r));
                        } else if r < 0.64 {
                            let s = 0.82 + hash(tp.x, tp.z, seed + 5) * 0.54;
                            put(&mut out, "env:fern_cluster", x, y - 0.04, z, s, 0.88 + hash(tp.x, tp.z, seed + 6) * 0.3, yaw, [v, v, v, 1.0], grass_hue(x, z));
                        } else if r < 0.86 {
                            let s = 0.92 + hash(tp.x, tp.z, seed + 5) * 0.58;
                            put(&mut out, "env:grass_patch", x, y - 0.05, z, s, 0.88 + hash(tp.x, tp.z, seed + 6) * 0.4, yaw, [v, v, v, 1.0], grass_hue(x, z));
                        } else {
                            let s = 0.70 + hash(tp.x, tp.z, seed + 5) * 0.42;
                            let id = if r < 0.93 { "env:stump" } else { "env:log" };
                            put(&mut out, id, x, y - 0.06, z, s, 0.92, yaw, [0.95, 0.95, 0.92, 3.0], [0.0; 4]);
                        }
                    }
                }
            }
        }
    }

    // =========================================================================
    // 2. LIVED-IN TOWNS, VILLAGES & COURTYARDS (anchored to every `w.civ`)
    //    Ornamental yard trees, weathered dry-stone/adobe/wood fences, village
    //    market stalls, crates & drums, woodpiles, sandbags, Jersey barriers,
    //    and garden shrubs (zero clipping cars or blocky hedges!).
    // =========================================================================
    {
        let try_place = |placed: &mut Vec<(f32, f32, f32)>, x: f32, z: f32, rad: f32, civ_margin: f32, road_rad: f32| -> Option<f32> {
            if !in_bounds(x, z, 7.0)
                || in_start(x, z, 54.0)
                || in_keepout(x, z, rad + 1.0)
                || on_deck(x, z)
                || hits_civ(w, x, z, civ_margin)
                || near_road(w, x, z, road_rad, 0.16)
                || near_tree(x, z, rad + 0.85)
            {
                return None;
            }
            let y = w.height(x, z);
            if y < 0.55 || slope(x, z) > 0.78 {
                return None;
            }
            for &(px, pz, pr) in placed.iter() {
                let min_d = pr + rad;
                if (x - px).powi(2) + (z - pz).powi(2) < min_d * min_d {
                    return None;
                }
            }
            placed.push((x, z, rad));
            Some(y)
        };

        for (ci, c) in w.civ.iter().enumerate() {
            if in_start(c.x, c.z, 50.0) || on_deck(c.x, c.z) {
                continue;
            }
            let kind = if c.model == "b:civ_fort" {
                "fort"
            } else {
                c.model.split(':').nth(2).unwrap_or("house")
            };
            let residential = matches!(kind, "house" | "house2" | "apt" | "shop" | "station");

            let yaw_b = -c.rot;
            let q = Quat::from_rotation_y(yaw_b);
            let ux = q * Vec3::X;
            let uz = q * Vec3::Z;
            let hw = c.w * 0.5;
            let hd = c.d * 0.5;
            let h0 = hash(c.x, c.z, 301 + ci as u32);
            let h1 = hash(c.x, c.z, 311 + ci as u32);
            let h2 = hash(c.x, c.z, 323 + ci as u32);

            // (a) Ornamental town yard trees (real map tree models at 0.55..0.85 scale!)
            if residential && !low && hash(c.x, c.z, 359) < 0.85 {
                if let Some(tid) = pick_tree(hash(c.x, c.z, 360), c.x, c.z) {
                    for corner in 0..4 {
                        let k_c = ((ci + corner) % 4) as i32;
                        let sx = if k_c % 2 == 0 { 1.0 } else { -1.0 };
                        let sz = if k_c / 2 == 0 { 1.0 } else { -1.0 };
                        let pos = Vec3::new(c.x, 0.0, c.z)
                            + ux * sx * (hw + 3.4 + hash(c.x, c.z, 362 + corner as u32) * 3.0)
                            + uz * sz * (hd + 3.0 + hash(c.x, c.z, 366 + corner as u32) * 3.0);
                        if let Some(y) = try_place(&mut placed, pos.x, pos.z, 2.2, 2.2, 2.4) {
                            let sc = 0.58 + hash(pos.x, pos.z, 370) * 0.30;
                            let v = 0.88 + hash(pos.x, pos.z, 371) * 0.24;
                            let lean_x = (hash(pos.x, pos.z, 372) - 0.5) * 0.12;
                            let lean_z = (hash(pos.x, pos.z, 374) - 0.5) * 0.12;
                            let rot = Quat::from_rotation_y(hash(pos.x, pos.z, 375) * TAU)
                                * Quat::from_rotation_x(lean_x)
                                * Quat::from_rotation_z(lean_z);
                            put_xform(
                                &mut out,
                                &format!("tree:{tid}"),
                                Vec3::new(pos.x, y - 0.12, pos.z),
                                Vec3::new(sc, sc * (0.92 + hash(pos.x, pos.z, 376) * 0.22), sc),
                                rot,
                                [v, v, v, 1.0],
                                crate::flora::leaf(look, tid, pos.x, pos.z),
                            );
                            break;
                        }
                    }
                }
            }

            // (b) Yard fences, dry-stone walls, or adobe courtyard walls
            if residential && (!low || ci % 2 == 0) {
                let (wall_id, seg_step) = match biome {
                    "desert" => ("env:wall_adobe", 3.15f32),
                    "winter" => {
                        if h1 < 0.55 {
                            ("env:fence_wood", 2.95)
                        } else {
                            ("env:wall_stone", 3.02)
                        }
                    }
                    _ => {
                        if h1 < 0.52 {
                            ("env:fence_wood", 2.95)
                        } else {
                            ("env:wall_stone", 3.02)
                        }
                    }
                };
                // A yard closed on three sides or not at all; the side towards
                // the street stays open.
                let yard_pad = 2.9 + hash(c.x, c.z, 361) * 1.3;
                let reach = |d: Vec3, half: f32| (1..14).find(|k| near_road(w, c.x + d.x * (half + *k as f32 * 2.0), c.z + d.z * (half + *k as f32 * 2.0), 1.0, 0.16)).unwrap_or(14);
                let sides = [(ux, uz, hw, hd, yaw_b + FRAC_PI_2), (-ux, uz, hw, hd, yaw_b + FRAC_PI_2), (uz, ux, hd, hw, yaw_b), (-uz, ux, hd, hw, yaw_b)];
                let front = (0..4).min_by_key(|&k| reach(sides[k].0, sides[k].2)).unwrap_or(0);
                let mut runs = Vec::new();
                for (nrm_dir, tan_dir, half_n, half_t, seg_yaw) in (0..4).filter(|&k| k != front && h2 < 0.62).map(|k| sides[k]) {
                    let len = (half_t + yard_pad) * 2.0;
                    let segs = (len / seg_step).round().max(2.0);
                    let mut run = Vec::new();
                    for si in 0..segs as i32 {
                        let pos = Vec3::new(c.x, 0.0, c.z) + nrm_dir * (half_n + yard_pad) + tan_dir * ((si as f32 + 0.5) / segs - 0.5) * len;
                        let clear = in_bounds(pos.x, pos.z, 7.0)
                            && !in_start(pos.x, pos.z, 54.0)
                            && !in_keepout(pos.x, pos.z, 2.0)
                            && !on_deck(pos.x, pos.z)
                            && !hits_civ(w, pos.x, pos.z, 1.3)
                            && !near_road(w, pos.x, pos.z, 1.6, 0.16)
                            && !near_tree(pos.x, pos.z, 1.9)
                            && !placed.iter().any(|q| (pos.x - q.0).hypot(pos.z - q.1) < q.2 + 1.1)
                            && w.above(pos.x, pos.z) > 0.55
                            && slope(pos.x, pos.z) < 0.6;
                        if clear {
                            run.push((pos, seg_yaw, len / segs / seg_step));
                        }
                    }
                    runs.push((run.len() == segs as usize, run));
                }
                // Something in the way of it: then there is no wall here.
                if runs.iter().all(|r| r.0) {
                    for (pos, seg_yaw, k) in runs.into_iter().flat_map(|r| r.1) {
                        let y = w.height(pos.x, pos.z) - 0.06;
                        put_xform(&mut out, wall_id, Vec3::new(pos.x, y, pos.z), Vec3::new(k, 1.0, 1.0), Quat::from_rotation_y(seg_yaw), [1.0, 1.0, 1.0, 3.0], [0.0; 4]);
                        placed.push((pos.x, pos.z, 1.15));
                    }
                }
            }

            // (c) Market stalls next to shops & desert/tropical houses
            if matches!(kind, "shop" | "house2")
                && matches!(biome, "desert" | "tropical" | "steppe")
                && h2 < if biome == "desert" { 0.65 } else { 0.35 }
            {
                let side = (hash(c.x, c.z, 383) * 4.0) as usize;
                let (pos, yaw) = match side {
                    0 => (Vec3::new(c.x, 0.0, c.z) + ux * (hw + 2.3), yaw_b + FRAC_PI_2),
                    1 => (Vec3::new(c.x, 0.0, c.z) - ux * (hw + 2.3), yaw_b - FRAC_PI_2),
                    2 => (Vec3::new(c.x, 0.0, c.z) + uz * (hd + 2.3), yaw_b),
                    _ => (Vec3::new(c.x, 0.0, c.z) - uz * (hd + 2.3), yaw_b + PI),
                };
                if let Some(y) = try_place(&mut placed, pos.x, pos.z, 1.65, 0.6, 1.5) {
                    put(&mut out, "env:market_stall", pos.x, y - 0.04, pos.z, 1.0, 1.0, yaw, [1.0, 1.0, 1.0, 3.0], [0.0; 4]);
                }
            }

            // (d) Stacked firewood racks beside winter & rural temperate houses
            if matches!(kind, "house" | "house2")
                && matches!(biome, "winter" | "temperate" | "steppe")
                && hash(c.x, c.z, 386) < 0.65
            {
                let side = (hash(c.x, c.z, 387) * 4.0) as usize;
                let (pos, yaw) = match side {
                    0 => (Vec3::new(c.x, 0.0, c.z) + ux * (hw + 1.4), yaw_b + FRAC_PI_2),
                    1 => (Vec3::new(c.x, 0.0, c.z) - ux * (hw + 1.4), yaw_b - FRAC_PI_2),
                    2 => (Vec3::new(c.x, 0.0, c.z) + uz * (hd + 1.4), yaw_b),
                    _ => (Vec3::new(c.x, 0.0, c.z) - uz * (hd + 1.4), yaw_b + PI),
                };
                if let Some(y) = try_place(&mut placed, pos.x, pos.z, 1.15, 0.35, 1.1) {
                    put(&mut out, "env:woodpile", pos.x, y - 0.04, pos.z, 1.0, 1.0, yaw, [1.0, 1.0, 1.0, 3.0], [0.0; 4]);
                }
            }

            // (e) Stacked crates & fuel drums next to shops, warehouses, stations, silos, containers
            if matches!(kind, "shop" | "warehouse" | "station" | "silo" | "tank" | "containers" | "house2" | "apt")
                && hash(c.x, c.z, 389) < 0.72
            {
                let side = (hash(c.x, c.z, 397) * 4.0) as usize;
                let slide = (hash(c.x, c.z, 401) - 0.5) * 2.2;
                let (pos, yaw) = match side {
                    0 => (Vec3::new(c.x, 0.0, c.z) + ux * (hw + 1.55) + uz * slide, yaw_b + FRAC_PI_2),
                    1 => (Vec3::new(c.x, 0.0, c.z) - ux * (hw + 1.55) + uz * slide, yaw_b - FRAC_PI_2),
                    2 => (Vec3::new(c.x, 0.0, c.z) + uz * (hd + 1.55) + ux * slide, yaw_b),
                    _ => (Vec3::new(c.x, 0.0, c.z) - uz * (hd + 1.55) + ux * slide, yaw_b + PI),
                };
                if let Some(y) = try_place(&mut placed, pos.x, pos.z, 1.15, 0.4, 1.1) {
                    let s = 0.88 + hash(c.x, c.z, 409) * 0.28;
                    put(&mut out, "env:crates", pos.x, y - 0.04, pos.z, s, s, yaw + (h0 - 0.5) * 0.3, [1.0, 1.0, 1.0, 3.0], [0.0; 4]);
                }
            }

            // (f) Sandbags where somebody has held out
            if matches!(kind, "ruin" | "fort" | "tower") && hash(c.x, c.z, 419) < 0.62 {
                let side = (hash(c.x, c.z, 421) * 4.0) as usize;
                let (pos, yaw) = match side {
                    0 => (Vec3::new(c.x, 0.0, c.z) + ux * (hw + 2.4), yaw_b + FRAC_PI_2),
                    1 => (Vec3::new(c.x, 0.0, c.z) - ux * (hw + 2.4), yaw_b - FRAC_PI_2),
                    2 => (Vec3::new(c.x, 0.0, c.z) + uz * (hd + 2.4), yaw_b),
                    _ => (Vec3::new(c.x, 0.0, c.z) - uz * (hd + 2.4), yaw_b + PI),
                };
                if let Some(y) = try_place(&mut placed, pos.x, pos.z, 1.4, 0.6, 1.3) {
                    put(&mut out, "env:sandbags", pos.x, y - 0.05, pos.z, 1.05, 1.05, yaw, [1.0, 1.0, 1.0, 3.0], [0.0; 4]);
                }
            }

            // (g) Garden bushes tucked snugly against house corners (non-winter biomes)
            if residential && biome != "winter" {
                let bid = if biome == "desert" { "env:desert_bush" } else { "env:bush" };
                let corners = if low { 1 } else { 3 };
                for k in 0..corners {
                    let sx = if (ci + k) % 2 == 0 { 1.0 } else { -1.0 };
                    let sz = if ((ci + k) / 2) % 2 == 0 { 1.0 } else { -1.0 };
                    let pos = Vec3::new(c.x, 0.0, c.z) + ux * sx * (hw + 1.1) + uz * sz * (hd + 0.9);
                    if let Some(y) = try_place(&mut placed, pos.x, pos.z, 0.85, 0.25, 0.9) {
                        let s = 0.85 + hash(pos.x, pos.z, 431 + k as u32) * 0.45;
                        let v = 0.88 + hash(pos.x, pos.z, 433 + k as u32) * 0.24;
                        put(
                            &mut out,
                            bid,
                            pos.x,
                            y - 0.04,
                            pos.z,
                            s,
                            0.9 + hash(pos.x, pos.z, 439) * 0.3,
                            hash(pos.x, pos.z, 443) * TAU,
                            [v, v, v, 1.0],
                            bush_hue(hash(pos.x, pos.z, 449)),
                        );
                    }
                }
            }
        }

        // A few bales side by side at the edge of a farmyard, where they fit.
        if matches!(biome, "temperate" | "steppe") {
            for [cx, cz] in crate::cat::map(id).map_or(Vec::new(), |m| crate::land::spots(m, "yards")) {
                let a0 = hash(cx, cz, 451) * TAU;
                let mut left = 3;
                for k in 0..24 {
                    let a = a0 + k as f32 * 0.21;
                    let (x, z) = (cx + a.cos() * 11.0, cz + a.sin() * 11.0);
                    if left > 0 {
                        if let Some(y) = try_place(&mut placed, x, z, 1.0, 0.9, 2.0) {
                            put(&mut out, "env:bale", x, y, z, 1.0, 1.0, -a + (hash(x, z, 453) - 0.5) * 0.4, [1.0; 4], [0.0; 4]);
                            left -= 1;
                        }
                    }
                }
            }
        }
    }

    // Fields, parked cars, boats on the beach.
    {
        let mut free = |x: f32, z: f32, rad: f32| {
            let ok = in_bounds(x, z, 7.0)
                && !in_start(x, z, 50.0)
                && !in_keepout(x, z, rad + 0.5)
                && !on_deck(x, z)
                && !hits_civ(w, x, z, rad * 0.75)
                && !near_tree(x, z, rad + 0.3)
                && slope(x, z) < 0.6
                && placed.iter().all(|&(px, pz, pr)| (x - px).hypot(z - pz) > pr + rad * 0.8);
            if ok {
                placed.push((x, z, rad));
            }
            ok
        };
        for [x, z, r] in crate::land::roundabouts(id) {
            // In a works the slab it stands on (bases.rs) runs out to the road.
            if pit.at(w, x, z) {
                continue;
            }
            let up = w.height(x, z);
            put_xform(&mut out, "env:island", Vec3::new(x, up, z), Vec3::new(r, 1.0, r), Quat::IDENTITY, [1.0, 1.0, 1.0, 3.0], [0.0; 4]);
        }
        for p in crate::marks::all(id, w) {
            put_xform(&mut out, &p.id, p.at, p.scale, Quat::from_rotation_y(p.yaw), p.tint, p.dust);
        }
        let open = |x: f32, z: f32, r: f32| in_bounds(x, z, 6.0) && !in_start(x, z, 40.0) && !w.keepouts.iter().any(|k| (x - k.0).hypot(z - k.1) < k.2 * 0.7 + r && !scars.iter().any(|s| (s.plot[0] - k.0).hypot(s.plot[1] - k.1) < 2.0)) && !hits_civ(w, x, z, r) && w.above(x, z) > 0.5;
        let street = |x: f32, z: f32| roads.iter().filter(|r| r.kind > -0.5).map(|r| r.edge(x, z)).fold(-99.0, f32::max);
        for p in crate::scars::things(&scars, w, &open, &street) {
            put_xform(&mut out, &p.id, p.at, p.scale, p.turn, p.tint, [0.0; 4]);
        }
        let scenes = crate::scenes::places(w, &roads, &|x, z| pit.at(w, x, z), &mut |x, z, r| !fields.iter().any(|f| f.at(x, z).2 > -r) && free(x, z, r));
        // No undergrowth where they stand.
        let cleared: Vec<(f32, f32, f32)> = scenes.iter().filter_map(|p| Some((p.x, p.z, crate::sights::room(p.id)?))).collect();
        out.retain(|d| cleared.iter().all(|c| (d.inst.m[3][0] - c.0).hypot(d.inst.m[3][2] - c.1) > c.2));
        for p in crate::scenes::props(w, &scenes) {
            put_xform(&mut out, &p.id, p.at, p.scale, Quat::from_rotation_y(p.yaw), p.tint, p.dust);
        }
        for p in crate::roadside::life(w, look, &roads, &fields, &mut free) {
            put_xform(&mut out, &p.id, p.at, p.scale, Quat::from_rotation_y(p.yaw), p.tint, p.dust);
        }
        let tree = |x: f32, z: f32| pick_tree(hash(x, z, 611), x, z);
        let hedges = land.country.hedges(w, look, &tree, &mut free);
        // No hedgerow runs through deep snow.
        let hedges = hedges.into_iter().filter(|p| !snows || land.snow(w, p.at.x, p.at.z) < 0.3);
        for p in hedges.chain(crate::roadside::shore(w, look, rock, &mut free)) {
            put_xform(&mut out, &p.id, p.at, p.scale, Quat::from_rotation_y(p.yaw), p.tint, p.dust);
        }
        if look.night > 0.0 && w.sea {
            let bay = crate::moorings::of(w);
            for p in crate::moorings::props(&bay) {
                put_xform(&mut out, &p.id, p.at, p.scale, Quat::from_rotation_y(p.yaw), p.tint, p.dust);
            }
            lamps.extend(crate::moorings::glow(&bay));
        }
    }

    // =========================================================================
    // 3. ROADSIDE INFRASTRUCTURE (snapped cleanly to `t_splat.b` road edges!)
    //    Warm-lit town streetlamps, rural wooden utility poles, straight-run
    //    highway guardrails along drop-offs, and alpine winter snow-stakes.
    // =========================================================================
    {
        let mut road_fixtures: Vec<(f32, f32, u8)> = Vec::with_capacity(512);
        let near_fixture = |list: &[(f32, f32, u8)], x: f32, z: f32, kind: u8, min_d: f32| -> bool {
            let r2 = min_d * min_d;
            list.iter()
                .any(|&(fx, fz, fk)| fk == kind && (x - fx).powi(2) + (z - fz).powi(2) < r2)
        };
        // A city lights its streets end to end, a lamp to each side in turn.
        if look.night > 0.0 {
            for r in roads.iter().filter(|r| r.kind > 0.0) {
                let (mut run, mut side) = (9.0f32, 1.0f32);
                for s in r.pts.windows(2) {
                    let (dx, dz) = (s[1][0] - s[0][0], s[1][1] - s[0][1]);
                    let len = dx.hypot(dz).max(1e-3);
                    let (ux, uz) = (dx / len, dz / len);
                    while run < len {
                        for turn in [side, -side] {
                            let off = turn * (r.half + 0.9);
                            let (x, z) = (s[0][0] + ux * run - uz * off, s[0][1] + uz * run + ux * off);
                            if !in_bounds(x, z, 4.0)
                                || in_start(x, z, 40.0)
                                || in_keepout(x, z, 0.5)
                                || on_deck(x, z)
                                || hits_civ(w, x, z, 0.7)
                                || w.above(x, z) < 0.5
                                || roads.iter().any(|q| q.edge(x, z) > -0.4)
                                || near_fixture(&road_fixtures, x, z, 0, 13.0)
                                || placed.iter().any(|&(qx, qz, qr)| (x - qx).hypot(z - qz) < qr + 0.5)
                            {
                                continue;
                            }
                            let (tx, tz) = (uz * turn, -ux * turn);
                            let y = w.height(x, z);
                            put(&mut out, "env:lamp_lit", x, y - 0.06, z, 1.0, 1.0, tx.atan2(tz), [1.0, 1.0, 1.0, 3.0], [0.0; 4]);
                            lamps.push([x + tx * 1.32, y + 5.25, z + tz * 1.32, look.night]);
                            road_fixtures.push((x, z, 0));
                            placed.push((x, z, 0.8));
                            break;
                        }
                        // A young street tree across from it, further back on the busy roads.
                        let busy = r.half >= 4.2;
                        let off = r.half + if busy { 2.3 } else { 1.5 };
                        let (tx, tz) = (s[0][0] + ux * run + uz * side * off, s[0][1] + uz * run - ux * side * off);
                        let pit = splat(w, tx, tz)[3] > 0.6;
                        if !low && (!busy || pit) && hash(tx, tz, 541) < 0.7 && in_bounds(tx, tz, 6.0) && !in_start(tx, tz, 48.0) && !hits_civ(w, tx, tz, 1.5) && !roads.iter().any(|q| q.edge(tx, tz) > -1.0)
                            && !in_keepout(tx, tz, 2.0) && !on_deck(tx, tz) && !near_tree(tx, tz, 2.0) && w.above(tx, tz) > 0.8 && !placed.iter().any(|&(qx, qz, qr)| (tx - qx).hypot(tz - qz) < qr + 1.2) {
                            if let Some(tid) = pick_tree(hash(tx, tz, 542), tx, tz) {
                                let y = w.height(tx, tz);
                                placed.push((tx, tz, 1.2));
                                let sc = 0.4 + hash(tx, tz, 543) * 0.16;
                                if pit {
                                    put(&mut out, "env:tree_pit", tx, y, tz, 1.0, 1.0, ux.atan2(uz), [1.0, 1.0, 1.0, 3.0], [0.0; 4]);
                                }
                                put(&mut out, &format!("tree:{tid}"), tx, y - 0.08, tz, sc, 1.0, hash(tx, tz, 544) * TAU, [1.0; 4], crate::flora::leaf(look, tid, tx, tz));
                            }
                        }
                        side = -side;
                        run += 18.0;
                    }
                    run -= len;
                }
            }
        }
        let step = if low { 5.5f32 } else { 3.8f32 };
        let n = (w.half * 2.0 / step) as i32;
        for iz in 0..n {
            for ix in 0..n {
                let x = ix as f32 * step - w.half + (hash(ix as f32, iz as f32, 501) - 0.5) * 1.1;
                let z = iz as f32 * step - w.half + (hash(ix as f32, iz as f32, 502) - 0.5) * 1.1;
                if !in_bounds(x, z, 8.0)
                    || in_start(x, z, 54.0)
                    || in_keepout(x, z, 2.5)
                    || on_deck(x, z)
                    || hits_civ(w, x, z, 1.6)
                {
                    continue;
                }
                let rb = splat(w, x, z)[2];
                if !(0.008..=0.22).contains(&rb) {
                    continue;
                }
                let gx = splat(w, x + 2.6, z)[2] - splat(w, x - 2.6, z)[2];
                let gz = splat(w, x, z + 2.6)[2] - splat(w, x, z - 2.6)[2];
                let glen = gx.hypot(gz);
                if glen < 0.36 {
                    continue;
                }
                let (tx, tz) = (gx / glen, gz / glen);
                if splat(w, x + tx * 3.4, z + tz * 3.4)[2] < 0.64
                    || splat(w, x - tx * 2.2, z - tz * 2.2)[2] > 0.08
                {
                    continue;
                }
                let (px, pz) = (-tz, tx);
                if splat(w, x + px * 3.5, z + pz * 3.5)[2] > 0.38
                    || splat(w, x - px * 3.5, z - pz * 3.5)[2] > 0.38
                {
                    continue;
                }
                let fx = x - tx * 0.75;
                let fz = z - tz * 0.75;
                if splat(w, fx, fz)[2] > 0.14 || hits_civ(w, fx, fz, 1.3) || near_tree(fx, fz, 1.6) {
                    continue;
                }
                let y = w.height(fx, fz);
                if y < 0.55 || slope(fx, fz) > 1.05 {
                    continue;
                }
                if placed.iter().any(|&(qx, qz, qr)| (fx - qx).hypot(fz - qz) < qr + 1.1) {
                    continue;
                }

                let yaw_to_road = tx.atan2(tz);
                let near_town = w.civ.iter().any(|c| (fx - c.x).hypot(fz - c.z) < 42.0);
                let drop_behind = slope(fx - tx * 2.4, fz - tz * 2.4) > 0.58
                    || (w.sea && w.above(fx - tx * 3.5, fz - tz * 3.5) < 0.65);

                if look.night > 0.0 {
                    continue;
                }
                // Lamps stand in a town or at works, by a house or a crossing. Tracks and
                // country roads have none: alone out there one reads as a stray line.
                let paved = roads.iter().filter(|r| (0.0..1.5).contains(&r.kind)).map(|r| r.edge(fx, fz)).filter(|e| *e > -13.0).collect::<Vec<_>>();
                let street = paved.iter().any(|e| *e > -2.6);
                let by = |c: &crate::assets3d::Civ, r: f32| (fx - c.x).hypot(fz - c.z) < c.w.max(c.d) * 0.5 + r;
                let lamp = street && w.civ.iter().filter(|c| by(c, 26.0)).count() > 2 && (paved.len() > 1 || w.civ.iter().any(|c| by(c, 9.0)));
                if lamp && !near_fixture(&road_fixtures, fx, fz, 0, 21.0) {
                    put(&mut out, "env:lamp", fx, y - 0.06, fz, 1.0, 1.0, yaw_to_road, [1.0, 1.0, 1.0, 3.0], [0.0; 4]);
                    // Register warm luminaire bulb position directly over road edge for dynamic lighting.
                    if lit > 0.02 {
                        lamps.push([fx + tx * 1.32, y + 5.25, fz + tz * 1.32, lit]);
                    }
                    road_fixtures.push((fx, fz, 0));
                    placed.push((fx, fz, 1.1));
                } else if drop_behind && !near_fixture(&road_fixtures, fx, fz, 1, 13.0) {
                    // Only lay a clean 3-bay guardrail along straight road stretches.
                    let straight = splat(w, fx + px * 4.5 + tx * 3.4, fz + pz * 4.5 + tz * 3.4)[2] > 0.6
                        && splat(w, fx - px * 4.5 + tx * 3.4, fz - pz * 4.5 + tz * 3.4)[2] > 0.6;
                    if straight {
                        let bays = [-3.55f32, 0.0, 3.55].map(|k| (fx + px * k, fz + pz * k));
                        // All of it on level ground beside the road, or none.
                        let level = |x: f32, z: f32| (w.height(x + px * 1.8, z + pz * 1.8) - w.height(x - px * 1.8, z - pz * 1.8)).abs() < 0.35;
                        let fits = bays.iter().all(|&(x, z)| {
                            in_bounds(x, z, 7.0) && !on_deck(x, z) && !hits_civ(w, x, z, 1.2) && splat(w, x, z)[2] < 0.16 && w.above(x, z) > 0.45 && level(x, z)
                        });
                        for (bx, bz) in bays.into_iter().filter(|_| fits) {
                            put(&mut out, "env:guardrail", bx, w.height(bx, bz) - 0.05, bz, 1.0, 1.0, yaw_to_road, [1.0, 1.0, 1.0, 3.0], [0.0; 4]);
                            road_fixtures.push((bx, bz, 1));
                            placed.push((bx, bz, 0.9));
                        }
                    }
                } else if street && !near_town && !near_fixture(&road_fixtures, fx, fz, 0, 28.0) {
                    poles.push((Vec3::new(fx, y + 5.72, fz), Vec3::new(tx, 0.0, tz)));
                    road_fixtures.push((fx, fz, 0));
                    placed.push((fx, fz, 1.1));
                } else if biome == "winter" && !near_fixture(&road_fixtures, fx, fz, 2, 16.0) {
                    put(&mut out, "env:snow_stake", fx, y - 0.05, fz, 1.0, 1.0, yaw_to_road, [1.0, 1.0, 1.0, 0.0], [0.0; 4]);
                    road_fixtures.push((fx, fz, 2));
                }
            }
        }
        // Connect adjacent roadside utility poles with sagging catenary power lines!
        let mut wired = vec![false; poles.len()];
        if poles.len() >= 2 {
            for i in 0..poles.len() {
                let (pa, na) = poles[i];
                let mut best: Option<(usize, f32)> = None;
                for j in (i + 1)..poles.len() {
                    let (pb, nb) = poles[j];
                    // Same side of road (normals agree) and reasonable highway span (16..46 m).
                    if na.dot(nb) < 0.65 {
                        continue;
                    }
                    let d = pb - pa;
                    let horiz = d.x.hypot(d.z);
                    if !(16.0..=46.0).contains(&horiz) {
                        continue;
                    }
                    // Wire should run roughly along the road tangent (perpendicular to road normal).
                    let dir = Vec3::new(d.x / horiz, 0.0, d.z / horiz);
                    if dir.dot(na).abs() > 0.35 {
                        continue;
                    }
                    // Don't string cables across buildings.
                    let mid = (pa + pb) * 0.5;
                    if hits_civ(w, mid.x, mid.z, 1.0) {
                        continue;
                    }
                    if best.is_none_or(|(_, bd)| horiz < bd) {
                        best = Some((j, horiz));
                    }
                }
                if let Some((j, horiz)) = best {
                    (wired[i], wired[j]) = (true, true);
                    let pb = poles[j].0;
                    let d = pb - pa;
                    let yaw = d.x.atan2(d.z);
                    let pitch = -d.y.atan2(horiz);
                    let span = d.length();
                    let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch);
                    put_xform(
                        &mut out,
                        "env:wire",
                        pa,
                        Vec3::new(1.0, (span * 0.14).clamp(1.2, 3.8), span),
                        rot,
                        [1.0, 1.0, 1.0, 0.0],
                        [0.0; 4],
                    );
                }
            }
        }
        // None stands alone without a wire.
        for ((p, n), _) in poles.iter().zip(&wired).filter(|(_, k)| **k) {
            put(&mut out, "env:pole", p.x, p.y - 5.8, p.z, 1.0, 1.0, n.x.atan2(n.z) + FRAC_PI_2, [1.0, 1.0, 1.0, 3.0], [0.0; 4]);
        }
    }

    // =========================================================================
    // 4. WILD SHRUBS, NATURAL GROVE SAPLINGS & COASTAL PALMS
    // =========================================================================
    {
        let bid = match biome {
            "desert" => "env:desert_bush",
            "winter" => "tree:dead",
            _ => "env:bush",
        };
        let step = if low { 7.4f32 } else { 4.8f32 };
        let n = (w.half * 2.0 / step) as i32;
        for iz in 0..n {
            for ix in 0..n {
                let (gx, gz) = (ix as f32 * step - w.half, iz as f32 * step - w.half);
                let thicket = vnoise(gx / 18.0, gz / 18.0, 601) * 0.65
                    + vnoise(gx / 7.0, gz / 7.0, 602) * 0.35;
                // Copses with open ground between them, not an even scatter.
                let p = match biome {
                    "desert" => 0.012 + 0.52 * sstep(0.55, 0.70, thicket),
                    "winter" => 0.02 + 0.62 * sstep(0.55, 0.68, thicket),
                    "tropical" => 0.05 + 0.72 * sstep(0.48, 0.66, thicket),
                    _ => 0.02 + 0.74 * sstep(0.54, 0.68, thicket),
                };
                if hash(gx, gz, 603) > p {
                    continue;
                }
                let copse = thicket > 0.6;
                let x = gx + (hash(gx, gz, 604) - 0.5) * step * 0.85;
                let z = gz + (hash(gx, gz, 605) - 0.5) * step * 0.85;
                if !in_bounds(x, z, 6.0)
                    || in_start(x, z, 54.0)
                    || in_keepout(x, z, 2.5)
                    || on_deck(x, z)
                    || hits_civ(w, x, z, 1.6)
                    || near_road(w, x, z, 1.6, 0.14)
                    || pit.at(w, x, z)
                    || { let (up, bare, _) = crate::land::crag(&crags, w, x, z); up > 0.5 && hash(gx, gz, 616) > 0.35 * (1.0 - bare) }
                {
                    continue;
                }
                let s4 = splat(w, x, z);
                if s4[1] > 0.52 || s4[3] > if look.night > 0.0 { 0.3 } else { 0.6 } {
                    continue;
                }
                let y = w.height(x, z);
                if w.above(x, z) < (if w.sea { 0.85 } else { 0.65 }) || slope(x, z) > 1.25 {
                    continue;
                }
                if placed.iter().any(|&(qx, qz, qr)| (x - qx).hypot(z - qz) < qr + 0.9) {
                    continue;
                }
                let r = hash(gx, gz, 608);
                // Natural scattered park/countryside saplings & coastal palms!
                let tree_thresh = match biome {
                    "desert" => 1.1,
                    "winter" if copse => 0.24,
                    _ if copse => 0.52,
                    "tropical" => 0.9,
                    _ => 0.95,
                };
                if !low
                    && r > tree_thresh
                    && !near_road(w, x, z, 3.2, 0.12)
                    && !hits_civ(w, x, z, 2.8)
                    && !in_keepout(x, z, 4.5)
                    && !placed.iter().any(|&(qx, qz, _)| (x - qx).hypot(z - qz) < if copse { 3.6 } else { 8.5 })
                {
                    if let Some(tid) = pick_tree(hash(gx, gz, 611), gx, gz) {
                        let sc = 0.56 + hash(gx, gz, 612) * 0.34;
                        let v = 0.88 + hash(gx, gz, 613) * 0.24;
                        let rot = Quat::from_rotation_y(hash(gx, gz, 610) * TAU)
                            * Quat::from_rotation_x((hash(gx, gz, 614) - 0.5) * 0.18)
                            * Quat::from_rotation_z((hash(gx, gz, 615) - 0.5) * 0.18);
                        put_xform(&mut out, &format!("tree:{tid}"), Vec3::new(x, y - 0.12, z), Vec3::splat(sc), rot, [v, v, v, 1.0], crate::flora::leaf(look, tid, x, z));
                        placed.push((x, z, 2.2));
                        continue;
                    }
                }
                // Young spruce stand on the snow; the rest is bare brushwood.
                let s = match biome {
                    "winter" => 0.22 + hash(gx, gz, 606) * 0.2,
                    // Biggest in the middle of its clump.
                    "desert" => 0.5 + hash(gx, gz, 606) * (0.45 + 0.9 * sstep(0.56, 0.76, thicket)),
                    _ => 0.78 + hash(gx, gz, 606) * 0.80,
                };
                let v = 0.86 + hash(gx, gz, 607) * 0.28;
                let id = if matches!(biome, "tropical" | "temperate") && r > 0.66 {
                    "env:fern_cluster"
                } else {
                    bid
                };
                let hue = if id == "env:fern_cluster" {
                    grass_hue(x, z)
                } else {
                    bush_hue(r)
                };
                put(
                    &mut out,
                    id,
                    x,
                    y - 0.05,
                    z,
                    s,
                    0.85 + hash(gx, gz, 609) * 0.42,
                    hash(gx, gz, 610) * TAU,
                    [v, v, v, 1.0],
                    hue,
                );
            }
        }
    }

    // =========================================================================
    // 5. DENSE 3D MEADOW GRASS PATCHES, WILDFLOWERS & VERGE TURF
    // =========================================================================
    {
        let (lush, dry): (&[&str], &[&str]) = match biome {
            "desert" => (
                &["env:grass_patch", "env:desert_bush"],
                &["env:grass_patch"],
            ),
            "tropical" => (
                &["env:grass_patch", "env:fern_cluster", "env:grass_patch"],
                &["env:grass_patch"],
            ),
            "steppe" => (
                &["env:grass_patch"],
                &["env:grass_patch"],
            ),
            _ => (
                &["env:grass_patch"],
                &["env:grass_patch"],
            ),
        };
        let step = if low { 3.0f32 } else { 2.05f32 };
        let boost = match biome {
            "winter" => 0.0,
            "desert" => 1.4,
            _ => 1.75,
        };
        // Pale seed heads in drifts look like litter on green meadows.
        let short = matches!(biome, "temperate" | "steppe") && look.night == 0.0;
        let per_cell = (look.tufts / 100.0 * step * step * boost * if low { 0.45 } else { 1.0 }).min(0.96);
        if per_cell > 0.0 {
            let n = (w.half * 2.0 / step) as i32;
            for iz in 0..n {
                for ix in 0..n {
                    let (gx, gz) = (ix as f32 * step - w.half, iz as f32 * step - w.half);
                    let r0 = hash(gx, gz, 11);
                    let drift = vnoise(gx / 22.0, gz / 22.0, 3) * 0.60
                        + vnoise(gx / 7.5, gz / 7.5, 5) * 0.40;
                    let x = gx + (hash(gx, gz, 12) - 0.5) * step;
                    let z = gz + (hash(gx, gz, 13) - 0.5) * step;
                    let s4 = splat(w, x, z);
                    if s4[1] > 0.36 || s4[2] > 0.22 {
                        continue;
                    }
                    if land.slab(w, x, z) || land.trodden(w, x, z, s4[3]) || pit.at(w, x, z) || crate::land::crag(&crags, w, x, z).1 > 0.35 {
                        continue;
                    }
                    let verge_boost = if s4[2] > 0.008 { 1.65 } else { 1.0 };
                    // A swept city: nothing grows on its pavements.
                    if look.night > 0.0 && s4[3] > 0.3 {
                        continue;
                    }
                    let pad_fade = 1.0 - sstep(0.55, 0.98, s4[3]) * 0.35;
                    // Desert tufts keep together and leave the sand between them bare.
                    let grown = if biome == "desert" { sstep(0.48, 0.68, drift) * 1.25 } else { sstep(0.18, 0.62, drift) * 1.85 };
                    let dens = grown * verge_boost * pad_fade;
                    if r0 > per_cell * dens {
                        continue;
                    }
                    let y = w.height(x, z);
                    if w.above(x, z) < (if w.sea { 0.72 } else { 0.60 })
                        || slope(x, z) > 1.3
                        || !in_bounds(x, z, 6.0)
                        || in_start(x, z, 46.0 + hash(gx, gz, 14) * 12.0)
                        || in_keepout(x, z, 0.8)
                        || on_deck(x, z)
                        || hits_civ(w, x, z, 0.85)
                    {
                        continue;
                    }
                    // Above the snow line it grows where the snow has thawed.
                    if land.snow(w, x, z) > 0.12 {
                        continue;
                    }
                    let bare = s4[0] > 0.62;
                    let list = if bare { dry } else { lush };
                    let id = list[(hash(gx, gz, 15) * list.len() as f32) as usize % list.len()];
                    // Low dry tufts on sand; tall ones there look like loose fronds.
                    let sand = bare && matches!(biome, "desert" | "tropical");
                    if sand && biome == "tropical" && hash(gx, gz, 21) < 0.55 {
                        continue;
                    }
                    let id = if id == "env:grass_patch" && !sand { crate::flora::meadow(bare || short, x, z) } else { id };
                    // Lamps and the moon pick the seed heads out like white teeth.
                    let id = if look.night > 0.0 && id == "env:grass_tall" { "env:grass_patch" } else { id };
                    let s = if id.starts_with("env:grass") {
                        (0.78 + hash(gx, gz, 16) * 0.68) * if sand || biome == "desert" { 0.62 } else { 1.0 }
                    } else if id == "env:desert_bush" {
                        0.55 + hash(gx, gz, 16) * 0.45
                    } else {
                        0.60 + hash(gx, gz, 16) * 0.62
                    };
                    let v = 0.88 + hash(gx, gz, 17) * 0.32;
                    if let Some(f) = crate::flora::bloom(biome, x, z).filter(|_| !bare && id.starts_with("env:grass")) {
                        put(&mut out, f, x, y - 0.03, z, 1.0, 0.9 + r0, r0 * 40.0, [1.0; 4], [0.0; 4]);
                    }
                    let hue = if id == "env:desert_bush" {
                        [0.0; 4]
                    } else {
                        grass_hue(x, z)
                    };
                    put(
                        &mut out,
                        id,
                        x,
                        y - 0.05,
                        z,
                        s,
                        0.80 + hash(gx, gz, 18) * 0.48,
                        hash(gx, gz, 19) * TAU,
                        [v, v, v, 1.0],
                        hue,
                    );
                }
            }
        }
    }

    // Fallen rock at the foot of cliffs.
    {
        let step = if low { 4.6f32 } else { 2.9f32 };
        let n = (w.half * 2.0 / step) as i32;
        for iz in 0..n {
            for ix in 0..n {
                let (gx, gz) = (ix as f32 * step - w.half, iz as f32 * step - w.half);
                let x = gx + (hash(gx, gz, 641) - 0.5) * step;
                let z = gz + (hash(gx, gz, 642) - 0.5) * step;
                let y = w.height(x, z);
                let rise = (0..8).map(|k| { let (s, c) = (k as f32 * TAU / 8.0).sin_cos(); w.height(x + c * 4.0, z + s * 4.0) - y }).fold(0.0, f32::max);
                // Where a wall runs out beside a ramp there is always some.
                let low = 0.5 * (1.0 - sstep(4.0, 7.0, rise));
                let p = sstep(1.8, 3.6, rise) * sstep(0.3, 0.62, vnoise(gx / 11.0, gz / 11.0, 643)).max(low) * 0.62;
                // And strewn over a bare hilltop.
                let up = crate::land::crag(&crags, w, x, z).1;
                let p = p.max(up * 0.34 * sstep(0.4, 0.7, vnoise(gx / 8.0, gz / 8.0, 649)));
                if hash(gx, gz, 644) > p || y < 0.5 || slope(x, z) > 1.9 || !in_bounds(x, z, 5.0) || in_start(x, z, 40.0) || in_keepout(x, z, 1.5) || on_deck(x, z) || hits_civ(w, x, z, 1.4) || near_road(w, x, z, 1.8, 0.12) {
                    continue;
                }
                let s = 0.28 + hash(gx, gz, 645).powi(3) * (1.15 + 0.7 * up);
                let v = 0.84 + hash(gx, gz, 646) * 0.3;
                let id = if s > 0.55 { crate::boulders::id(x, z) } else { ["rock:0", "rock:1", "rock:2"][(hash(gx, gz, 647) * 3.0) as usize % 3] };
                put(&mut out, id, x, y - s * 0.32, z, s, 0.78, hash(gx, gz, 648) * TAU, [rock[0] * v, rock[1] * v, rock[2] * v, 3.0], [0.0; 4]);
            }
        }
    }

    // =========================================================================
    // 6. SUBTLE PEBBLES & FIELD STONES (small stones round outcrops & bare earth)
    // =========================================================================
    {
        let step = if low { 3.8f32 } else { 2.8f32 };
        let per_cell = look.pebbles / 100.0 * step * step * 1.25 * if low { 0.5 } else { 1.0 };
        if per_cell > 0.0 {
            let n = (w.half * 2.0 / step) as i32;
            for iz in 0..n {
                for ix in 0..n {
                    let (gx, gz) = (ix as f32 * step - w.half, iz as f32 * step - w.half);
                    let x = gx + (hash(gx, gz, 21) - 0.5) * step;
                    let z = gz + (hash(gx, gz, 22) - 0.5) * step;
                    let s4 = splat(w, x, z);
                    let near_rock = sstep(0.05, 0.4, s4[1]) * (1.0 - sstep(0.75, 0.95, s4[1]));
                    let p = per_cell * (0.4 + near_rock * 3.2 + s4[0] * 0.7);
                    if hash(gx, gz, 23) > p || s4[2] > 0.25 || s4[3] > 0.5 {
                        continue;
                    }
                    let y = w.height(x, z);
                    if y < 0.5
                        || !in_bounds(x, z, 6.0)
                        || in_start(x, z, 32.0)
                        || in_keepout(x, z, 1.0)
                        || on_deck(x, z)
                        || hits_civ(w, x, z, 1.0)
                    {
                        continue;
                    }
                    let s = 0.12 + hash(gx, gz, 24).powi(2) * 0.34;
                    let v = 0.84 + hash(gx, gz, 25) * 0.32;
                    let id = ["rock:0", "rock:1", "rock:2"][(hash(gx, gz, 26) * 3.0) as usize % 3];
                    put(
                        &mut out,
                        id,
                        x,
                        y - s * 0.25,
                        z,
                        s,
                        0.7,
                        hash(gx, gz, 27) * TAU,
                        [rock[0] * v, rock[1] * v, rock[2] * v, 3.0],
                        [0.0; 4],
                    );
                }
            }
        }
    }

    *TAKEN.lock().unwrap_or_else(|e| e.into_inner()) = (id.to_owned(), placed);
    Cover { draws: out, lamps }
}
