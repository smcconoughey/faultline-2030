//! Life beside the roads: tilled fields with their walls and hedges, bales,
//! parked cars and pickups, boats drawn up on the beach. Scenery only.
use crate::assets3d::World;
use crate::dressing::{hash, vnoise};
use crate::land::Road;
use crate::looks::Look;
use glam::Vec3;

#[derive(Clone, Copy, PartialEq)]
pub enum Crop {
    Grain,
    Greens,
    Stubble,
}

/// A tilled field beside a road: its middle, its long side's direction, half
/// its length along the road and half its depth away from it.
pub struct Field {
    pub x: f32,
    pub z: f32,
    pub dir: [f32; 2],
    pub l: f32,
    pub d: f32,
    pub crop: Crop,
}

impl Field {
    /// Along and across, and how far in from the edge.
    pub fn at(&self, x: f32, z: f32) -> (f32, f32, f32) {
        let (dx, dz) = (x - self.x, z - self.z);
        let u = dx * self.dir[0] + dz * self.dir[1];
        let v = dz * self.dir[0] - dx * self.dir[1];
        (u, v, (self.l - u.abs()).min(self.d - v.abs()))
    }
    fn point(&self, u: f32, v: f32) -> (f32, f32) {
        (self.x + self.dir[0] * u - self.dir[1] * v, self.z + self.dir[1] * u + self.dir[0] * v)
    }
}

fn splat(w: &World, x: f32, z: f32) -> [f32; 4] {
    let n = w.splat_size as usize;
    let k = |v: f32| (((v + w.half) / (w.half * 2.0) * n as f32) as usize).min(n - 1);
    let i = (k(z) * n + k(x)) * 4;
    [0, 1, 2, 3].map(|c| f32::from(w.splat[i + c]) / 255.0)
}

fn open_ground(w: &World, x: f32, z: f32) -> bool {
    let s = splat(w, x, z);
    let (hx, hz) = (w.height(x + 1.5, z) - w.height(x - 1.5, z), w.height(x, z + 1.5) - w.height(x, z - 1.5));
    s[1] < 0.12 && s[2] < 0.03 && s[3] < 0.12 && w.height(x, z) > 0.75 && hx.hypot(hz) < 0.75
}

/// Fields for the maps where something would be grown.
pub fn fields(w: &World, roads: &[Road]) -> Vec<Field> {
    let biome = w.info["biome"].as_str().unwrap_or("temperate");
    if !matches!(biome, "temperate" | "steppe" | "tropical") {
        return Vec::new();
    }
    let mut out: Vec<Field> = Vec::new();
    let most = (w.half / 15.0) as usize;
    for r in roads.iter().filter(|r| r.kind < 1.5) {
        let mut s = 9.0;
        for p in r.pts.windows(2) {
            let (dx, dz) = (p[1][0] - p[0][0], p[1][1] - p[0][1]);
            let len = dx.hypot(dz);
            let dir = [dx / len.max(0.01), dz / len.max(0.01)];
            while s < len {
                let (cx, cz) = (p[0][0] + dir[0] * s, p[0][1] + dir[1] * s);
                s += 7.0;
                for side in [-1.0f32, 1.0] {
                    let h = |k: u32| hash(cx.round() + side, cz.round(), 960 + k);
                    let (l, d) = (9.0 + h(0) * 8.0, 7.0 + h(1) * 6.0);
                    let off = side * (r.half + 4.5 + d);
                    let mut f = Field { x: cx - dir[1] * off, z: cz + dir[0] * off, dir, l, d, crop: Crop::Grain };
                    let k = h(2);
                    f.crop = match biome {
                        "tropical" => Crop::Greens,
                        _ if k < 0.42 => Crop::Grain,
                        _ if k < 0.72 => Crop::Greens,
                        _ => Crop::Stubble,
                    };
                    if out.len() >= most
                        || h(3) > 0.7
                        || f.x.abs().max(f.z.abs()) > w.half - l - 6.0
                        || w.starts.iter().any(|s| (f.x - s.0).hypot(f.z - s.1) < 62.0 + l)
                        || w.keepouts.iter().any(|k| f.at(k.0, k.1).2 > -k.2 - 1.0)
                        || w.civ.iter().any(|c| f.at(c.x, c.z).2 > -c.w.max(c.d) * 0.75 - 1.5)
                        || w.trees.iter().any(|t| f.at(t.1.x, t.1.z).2 > -1.0)
                        || w.rocks.iter().any(|t| f.at(t.x, t.z).2 > -t.s)
                        || out.iter().any(|o| (o.x - f.x).hypot(o.z - f.z) < o.l.hypot(o.d) + l.hypot(d) - 5.0)
                    {
                        continue;
                    }
                    let (nu, nv) = ((l / 1.6) as i32, (d / 1.6) as i32);
                    let clear = (-nu..=nu).all(|a| {
                        (-nv..=nv).all(|b| {
                            let (x, z) = f.point(a as f32 * l / nu as f32, b as f32 * d / nv as f32);
                            open_ground(w, x, z) && roads.iter().all(|o| o.edge(x, z) < -2.0)
                        })
                    });
                    if clear {
                        out.push(f);
                    }
                }
            }
            s -= len;
        }
    }
    out
}

/// Something to stand on the ground: model, place, scale, turn, tint, dust.
pub struct Prop {
    pub id: &'static str,
    pub at: Vec3,
    pub scale: Vec3,
    pub yaw: f32,
    pub tint: [f32; 4],
    pub dust: [f32; 4],
}

pub fn life(w: &World, look: &Look, roads: &[Road], fields: &[Field], free: &mut dyn FnMut(f32, f32, f32) -> bool) -> Vec<Prop> {
    let biome = w.info["biome"].as_str().unwrap_or("temperate");
    let low = crate::prefs::get().low_graphics;
    let mut out = Vec::new();
    let leafy = |x: f32, z: f32| crate::flora::grass(look, x, z);
    let solid = [1.0, 1.0, 1.0, 3.0];
    let mut put = |id: &'static str, x: f32, z: f32, scale: Vec3, yaw: f32, tint: [f32; 4], dust: [f32; 4]| {
        out.push(Prop { id, at: Vec3::new(x, w.height(x, z) - 0.05, z), scale, yaw, tint, dust });
    };
    for f in fields {
        let yaw = -f.dir[1].atan2(f.dir[0]);
        let (nu, nv) = (((f.l * 2.0 - 1.0) / 3.0) as i32, ((f.d * 2.0 - 1.0) / 3.0) as i32);
        for a in 0..nu {
            for b in 0..nv {
                let (u, v) = ((a as f32 - (nu - 1) as f32 / 2.0) * 3.0, (b as f32 - (nv - 1) as f32 / 2.0) * 3.0);
                let (x, z) = f.point(u, v);
                let r = hash(x, z, 971);
                match f.crop {
                    Crop::Grain if r < 0.93 => put("env:crop", x, z, Vec3::new(1.0, 0.8 + vnoise(x / 6.0, z / 6.0, 972) * 0.4, 1.0), yaw, [1.0; 4], [0.95 + r * 0.12, 0.95 + r * 0.1, 0.92, 2.0]),
                    Crop::Greens if r < 0.95 => put("env:greens", x, z, Vec3::new(1.0, 0.75 + r * 0.4, 1.0), yaw, [1.0; 4], leafy(x, z)),
                    Crop::Stubble if r < 0.16 => put("env:bale", x + r * 4.0, z, Vec3::ONE, yaw + r * 30.0, solid, [0.0; 4]),
                    _ => {}
                }
            }
        }
        // A wall, fence or hedge round it with a gate on the road side.
        let kind = hash(f.x, f.z, 973);
        let (id, step) = if kind < 0.36 { ("env:wall_stone", 3.02) } else if kind < 0.66 { ("env:fence_wood", 2.95) } else { ("env:bush", 1.5) };
        for (side, half, reach) in [(0, f.l, f.d), (1, f.l, -f.d), (2, f.d, f.l), (3, f.d, -f.l)] {
            let n = ((half * 2.0) / step) as i32;
            for k in 0..n {
                let t = (k as f32 - (n - 1) as f32 / 2.0) * step;
                let out_by = reach + reach.signum() * 0.9;
                let (x, z) = if side < 2 { f.point(t, out_by) } else { f.point(out_by, t) };
                let r = hash(x, z, 974);
                if (side < 2 && t.abs() < 2.4) || r < 0.1 || roads.iter().any(|o| o.edge(x, z) > -1.2) {
                    continue;
                }
                if id == "env:bush" {
                    put(id, x, z, Vec3::splat(0.72 + r * 0.45), r * 50.0, [1.0; 4], crate::flora::leaf(look, "bush", x, z));
                } else {
                    put(id, x, z, Vec3::ONE, yaw + if side < 2 { 0.0 } else { std::f32::consts::FRAC_PI_2 }, solid, [0.0; 4]);
                }
            }
        }
    }
    // Cars drawn up on the verge where people live.
    let cars: &[&'static str] = match biome {
        "desert" | "steppe" => &["env:pickup", "env:car_white", "env:pickup", "env:car_red"],
        _ => &["env:car_white", "env:car_red", "env:car_blue", "env:pickup"],
    };
    let mut lot: Vec<(f32, f32)> = Vec::new();
    for r in roads.iter().filter(|r| r.kind < 1.5 && !low) {
        let mut s = 6.0;
        for p in r.pts.windows(2) {
            let (dx, dz) = (p[1][0] - p[0][0], p[1][1] - p[0][1]);
            let len = dx.hypot(dz).max(0.01);
            let (tx, tz) = (dx / len, dz / len);
            while s < len {
                let (cx, cz) = (p[0][0] + tx * s, p[0][1] + tz * s);
                let k = hash(cx.round(), cz.round(), 981);
                let side = if k < 0.5 { -1.0 } else { 1.0 };
                let off = side * (r.half + 1.5 + hash(cx, cz, 982) * 0.5);
                let (x, z) = (cx - tz * off, cz + tx * off);
                s += 5.0;
                let lived = w.civ.iter().any(|c| (c.x - x).hypot(c.z - z) < 17.0 && !c.model.contains("ruin") && !c.model.contains("fort"));
                if !lived || hash(cx, cz, 983) > 0.4 || lot.iter().any(|q| (q.0 - x).hypot(q.1 - z) < 6.5) || roads.iter().any(|o| o.edge(x, z) > -0.9) || !free(x, z, 2.3) {
                    continue;
                }
                lot.push((x, z));
                let yaw = tx.atan2(tz) + if side > 0.0 { std::f32::consts::PI } else { 0.0 } + (hash(cx, cz, 984) - 0.5) * 0.16;
                put(cars[(hash(cx, cz, 985) * cars.len() as f32) as usize % cars.len()], x, z, Vec3::ONE, yaw, solid, [0.0; 4]);
            }
            s -= len;
        }
    }
    // Fishing boats above the tide line.
    if w.sea && biome != "winter" {
        let n = (w.half / 7.0) as i32;
        for iz in -n..n {
            for ix in -n..n {
                let (gx, gz) = (ix as f32 * 7.0, iz as f32 * 7.0);
                let (x, z) = (gx + hash(gx, gz, 991) * 7.0, gz + hash(gx, gz, 992) * 7.0);
                let h = w.height(x, z);
                let (sx, sz) = (w.height(x + 2.0, z) - w.height(x - 2.0, z), w.height(x, z + 2.0) - w.height(x, z - 2.0));
                let fall = sx.hypot(sz);
                if !(0.45..0.95).contains(&h) || !(0.12..1.6).contains(&fall) || hash(gx, gz, 993) > 0.13 || w.starts.iter().any(|s| (x - s.0).hypot(z - s.1) < 40.0) || !free(x, z, 2.2) {
                    continue;
                }
                put("env:boat", x, z, Vec3::ONE, sx.atan2(sz) + (hash(gx, gz, 994) - 0.5) * 0.9, solid, [0.0; 4]);
            }
        }
    }
    out
}
