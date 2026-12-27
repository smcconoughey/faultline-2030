//! Life beside the roads: tilled fields with their walls and hedges, bales,
//! parked cars and pickups, boats drawn up on the beach. Scenery only.
use crate::assets3d::World;
use crate::dressing::{hash, vnoise};
use crate::land::Road;
use crate::looks::Look;
use glam::Vec3;
use std::borrow::Cow;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq)]
pub enum Crop {
    Grain,
    Greens,
    Stubble,
    Plough,
    Rape,
    Corn,
    Flax,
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
    /// Walled or hedged round, as those by the road are.
    pub closed: bool,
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
    s[1] < 0.12 && s[2] < 0.03 && s[3] < 0.12 && w.above(x, z) > 0.75 && hx.hypot(hz) < 0.75
}

/// The plots a map lays out itself: `farms` in src/maps.js.
fn farms(w: &World) -> Vec<Field> {
    const ALL: [Crop; 7] = [Crop::Grain, Crop::Greens, Crop::Stubble, Crop::Plough, Crop::Rape, Crop::Corn, Crop::Flax];
    let list = w.info["id"].as_str().and_then(crate::cat::map).and_then(|m| m["sector"]["farms"].as_array());
    list.into_iter()
        .flatten()
        .map(|p| {
            let v = |i: usize| p[i].as_f64().unwrap_or(0.0) as f32;
            Field { x: v(0), z: v(1), dir: [v(4).cos(), v(4).sin()], l: v(2), d: v(3), crop: ALL[v(5) as usize % ALL.len()], closed: false }
        })
        .collect()
}

/// Fields for the maps where something would be grown.
pub fn fields(w: &World, roads: &[Road]) -> Vec<Field> {
    let biome = w.info["biome"].as_str().unwrap_or("temperate");
    if !matches!(biome, "temperate" | "steppe" | "tropical") {
        return Vec::new();
    }
    let mut out = farms(w);
    let most = (w.half / 15.0) as usize + out.len();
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
                    let mut f = Field { x: cx - dir[1] * off, z: cz + dir[0] * off, dir, l, d, crop: Crop::Grain, closed: true };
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

/// What a parcel of open country is under.
#[derive(Clone, Copy, PartialEq)]
pub enum Under {
    Rough,
    Mown,
    Corn,
    Clover,
}

/// The old patchwork of the countryside: rows of parcels, staggered like
/// bricks and bent a little, with hedges, fences and tracks between them.
pub struct Country {
    turn: [f32; 2],
    plots: HashMap<(i32, i32), Under>,
    /// Boundaries as (points, what runs along them).
    pub lines: Vec<(Vec<[f32; 2]>, Line)>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Line {
    Hedge,
    Fence,
    Track,
}

pub struct Plot {
    pub under: Under,
    /// Metres in from its boundary, and across its rows.
    pub edge: f32,
    pub across: f32,
}

const ROW: f32 = 37.0;
const PLOT: f32 = 54.0;

impl Country {
    fn bend(x: f32, z: f32) -> [f32; 2] {
        [(vnoise(x / 41.0, z / 41.0, 941) - 0.5) * 13.0, (vnoise(x / 41.0, z / 41.0, 942) - 0.5) * 13.0]
    }
    fn uv(&self, x: f32, z: f32) -> [f32; 2] {
        let b = Self::bend(x, z);
        let [c, s] = self.turn;
        [x * c + z * s + b[0], z * c - x * s + b[1]]
    }
    /// The point on the map with these coordinates.
    fn point(&self, u: f32, v: f32) -> [f32; 2] {
        let [c, s] = self.turn;
        let mut p = [u * c - v * s, u * s + v * c];
        for _ in 0..3 {
            let b = Self::bend(p[0], p[1]);
            let (a, d) = (u - b[0], v - b[1]);
            p = [a * c - d * s, a * s + d * c];
        }
        p
    }
    fn shift(row: i32) -> f32 {
        hash(row as f32, 3.0, 943) * PLOT
    }
    pub fn at(&self, x: f32, z: f32) -> Option<Plot> {
        if self.plots.is_empty() {
            return None;
        }
        let [u, v] = self.uv(x, z);
        let row = (v / ROW).floor();
        let u = (u + Self::shift(row as i32)) / PLOT;
        let key = (u.floor() as i32, row as i32);
        let under = *self.plots.get(&key)?;
        let (a, b) = (u - u.floor(), v / ROW - row);
        Some(Plot { under, edge: (a.min(1.0 - a) * PLOT).min(b.min(1.0 - b) * ROW), across: b * ROW })
    }

    pub fn new(w: &World, roads: &[Road], fields: &[Field]) -> Self {
        let biome = w.info["biome"].as_str().unwrap_or("temperate");
        let a = hash(w.half, 7.0, 944) * 0.9 + 0.2;
        let mut me = Self { turn: [a.cos(), a.sin()], plots: HashMap::new(), lines: Vec::new() };
        if !matches!(biome, "temperate" | "steppe") || w.sea {
            return me;
        }
        let near = |x: f32, z: f32, r: f32| w.starts.iter().any(|s| (x - s.0).hypot(z - s.1) < r);
        let farmed = |x: f32, z: f32| fields.iter().any(|f| !f.closed && f.at(x, z).2 > -1.5);
        let pit = crate::land::works(w.info["id"].as_str().unwrap_or(""));
        let fit = |x: f32, z: f32| !farmed(x, z) && !pit.at(w, x, z) && x.abs().max(z.abs()) < w.half - 7.0 && !near(x, z, 56.0) && open_ground(w, x, z);
        let m = (w.half * 1.5 / ROW) as i32 + 1;
        for row in -m..m {
            for i in -m..m {
                let c = |a: f32, b: f32| me.point((i as f32 + a) * PLOT - Self::shift(row), (row as f32 + b) * ROW);
                let good = (0..25).filter(|k| { let p = c((k % 5) as f32 * 0.2 + 0.1, (k / 5) as f32 * 0.2 + 0.1); fit(p[0], p[1]) }).count();
                let mid = c(0.5, 0.5);
                let woods = w.trees.iter().filter(|t| (t.1.x - mid[0]).hypot(t.1.z - mid[1]) < 20.0).count();
                let houses = w.civ.iter().any(|k| (k.x - mid[0]).hypot(k.z - mid[1]) < 17.0);
                if good < 11 || woods > 9 || houses {
                    continue;
                }
                let k = hash(i as f32, row as f32, 945);
                let under = if woods > 5 || k < 0.16 { Under::Rough } else if k < 0.42 { Under::Mown } else if k < 0.62 { Under::Corn } else { Under::Clover };
                me.plots.insert((i, row), under);
            }
        }
        // Along the rows a track, a hedge or a fence; between neighbours less.
        let clear = |p: [f32; 2]| fit(p[0], p[1]) && roads.iter().all(|r| r.edge(p[0], p[1]) < -3.0);
        let mut lines = Vec::new();
        for (&(i, row), _) in &me.plots {
            for side in 0..2 {
                let k = hash(i as f32 + side as f32 * 0.5, row as f32, 946);
                // The long side goes by the whole row, so that it runs on.
                let whole = hash(row as f32, 5.0, 947);
                let what = if side == 0 && whole < 0.34 { Line::Track } else if k < 0.62 { Line::Hedge } else if k < 0.78 { Line::Fence } else { continue };
                let len = if side == 0 { PLOT } else { ROW };
                let n = (len / 1.5) as i32;
                let mut run: Vec<[f32; 2]> = Vec::new();
                for j in 0..=n {
                    let t = j as f32 / n as f32;
                    let p = if side == 0 { me.point((i as f32 + t) * PLOT - Self::shift(row), row as f32 * ROW) } else { me.point(i as f32 * PLOT - Self::shift(row), (row as f32 + t) * ROW) };
                    // A track may come right up to the road it leads to.
                    let ok = if what == Line::Track { fit(p[0], p[1]) } else { clear(p) };
                    if ok {
                        run.push(p);
                    }
                    if !ok || j == n {
                        if run.len() > 5 {
                            lines.push((std::mem::take(&mut run), what));
                        }
                        run.clear();
                    }
                }
            }
        }
        lines.sort_by(|a, b| a.0[0][0].total_cmp(&b.0[0][0]).then(a.0[0][1].total_cmp(&b.0[0][1])));
        me.lines = lines;
        me
    }

    /// Hedges with a few young trees in them, and field fences.
    pub fn hedges(&self, w: &World, look: &Look, tree: &dyn Fn(f32, f32) -> Option<&'static str>, free: &mut dyn FnMut(f32, f32, f32) -> bool) -> Vec<Prop> {
        let low = crate::prefs::get().low();
        let mut out = Vec::new();
        let mut put = |id: String, p: [f32; 2], scale: Vec3, yaw: f32, tint: [f32; 4], dust: [f32; 4]| {
            out.push(Prop { id: id.into(), at: Vec3::new(p[0], w.height(p[0], p[1]) - 0.06, p[1]), scale, yaw, tint, dust });
        };
        for (pts, what) in &self.lines {
            match what {
                Line::Track => {}
                Line::Hedge => {
                    for (j, p) in pts.iter().enumerate() {
                        let r = hash(p[0], p[1], 948);
                        // Gaps, where the hedge has died back.
                        if vnoise(p[0] / 9.0, p[1] / 9.0, 949) > 0.72 || r < 0.04 || (low && j % 2 == 1) || !free(p[0], p[1], 0.4) {
                            continue;
                        }
                        if r > 0.9 {
                            if let Some(t) = tree(p[0], p[1]) {
                                let s = 0.6 + hash(p[0], p[1], 950) * 0.28;
                                put(format!("tree:{t}"), *p, Vec3::splat(s), r * 90.0, [1.0; 4], crate::flora::leaf(look, t, p[0], p[1]));
                                continue;
                            }
                        }
                        let s = 1.12 + r * 0.42;
                        put("env:bush".into(), *p, Vec3::new(s, s * 0.92, s), r * 50.0, [1.0; 4], crate::flora::leaf(look, "bush", p[0], p[1]));
                    }
                }
                Line::Fence => {
                    // Whole lengths of it: a few panels on their own look lost.
                    let all: Vec<_> = pts.windows(3).step_by(2).map(|p| (p, free(p[1][0], p[1][1], 0.5))).collect();
                    for run in all.split(|p| !p.1).filter(|r| r.len() > 4) {
                        for (p, _) in run {
                            let (dx, dz) = (p[2][0] - p[0][0], p[2][1] - p[0][1]);
                            put("env:fence_wood".into(), p[1], Vec3::new(dx.hypot(dz) / 2.95, 1.0, 1.0), -dz.atan2(dx), [1.0, 1.0, 1.0, 3.0], [0.0; 4]);
                        }
                    }
                }
            }
        }
        out
    }
}

/// Reeds, lily pads and stones round the inland waters.
pub fn shore(w: &World, look: &Look, rock: [f32; 3], free: &mut dyn FnMut(f32, f32, f32) -> bool) -> Vec<Prop> {
    let biome = w.info["biome"].as_str().unwrap_or("temperate");
    let mut out: Vec<Prop> = Vec::new();
    if w.sea || biome == "winter" {
        return out;
    }
    let low = crate::prefs::get().low();
    let step = if low { 2.2 } else { 1.35f32 };
    let pit = crate::land::works(w.info["id"].as_str().unwrap_or(""));
    let n = (w.half / step) as i32;
    for iz in -n..n {
        for ix in -n..n {
            let (gx, gz) = (ix as f32 * step, iz as f32 * step);
            let h = w.height(gx, gz);
            if !(-1.7..0.75).contains(&h) {
                continue;
            }
            let r = |k: u32| hash(gx, gz, 952 + k);
            let (x, z) = (gx + (r(0) - 0.5) * step, gz + (r(1) - 0.5) * step);
            // Nothing pokes up through a bridge.
            if w.decks.iter().any(|d| d.at(x, z).is_some()) {
                continue;
            }
            let h = w.height(x, z);
            // One stretch of the shore has reeds, another lilies, another stones.
            let part = vnoise(x / 13.0, z / 13.0, 961);
            let mut put = |id: &str, y: f32, scale: Vec3, tint: [f32; 4], dust: [f32; 4]| out.push(Prop { id: id.to_owned().into(), at: Vec3::new(x, y, z), scale, yaw: r(5) * 40.0, tint, dust });
            // Nothing lives in the cooling ponds of a works.
            let dead = pit.at(w, x, z);
            if !dead && part > 0.5 && (-0.75..0.3).contains(&h) && r(2) < 0.8 {
                let s = 0.75 + r(3) * 0.5;
                put("env:reeds", h - 0.05, Vec3::new(s, s * (0.8 + r(4) * 0.4), s), [1.0; 4], crate::flora::grass(look, x, z));
            } else if !dead && part < 0.46 && biome != "desert" && (-1.7..-0.45).contains(&h) && r(2) < 0.36 * vnoise(x / 5.0, z / 5.0, 962) * 2.0 {
                put("env:lily", 0.055, Vec3::splat(0.8 + r(3) * 0.6), [1.0, 1.0, 1.0, 3.0], [0.0; 4]);
            } else if (-0.35..0.7).contains(&h) && r(2) < 0.07 && free(x, z, 0.4) {
                let s = 0.25 + r(3) * r(4) * 0.75;
                let v = 0.7 + r(4) * 0.35;
                put(if s > 0.55 { crate::boulders::id(x, z) } else { ["rock:0", "rock:1", "rock:2"][(r(3) * 3.0) as usize % 3] }, h - s * 0.3, Vec3::new(s, s * 0.7, s), [rock[0] * v, rock[1] * v, rock[2] * v, 3.0], [0.0; 4]);
            }
        }
    }
    out
}

/// Something to stand on the ground: model, place, scale, turn, tint, dust.
pub struct Prop {
    pub id: Cow<'static, str>,
    pub at: Vec3,
    pub scale: Vec3,
    pub yaw: f32,
    pub tint: [f32; 4],
    pub dust: [f32; 4],
}

pub fn life(w: &World, look: &Look, roads: &[Road], fields: &[Field], free: &mut dyn FnMut(f32, f32, f32) -> bool) -> Vec<Prop> {
    let biome = w.info["biome"].as_str().unwrap_or("temperate");
    let low = crate::prefs::get().low();
    let mut out = Vec::new();
    let leafy = |x: f32, z: f32| crate::flora::grass(look, x, z);
    let solid = [1.0, 1.0, 1.0, 3.0];
    let mut put = |id: &'static str, x: f32, z: f32, scale: Vec3, yaw: f32, tint: [f32; 4], dust: [f32; 4]| {
        out.push(Prop { id: id.into(), at: Vec3::new(x, w.height(x, z) - 0.05, z), scale, yaw, tint, dust });
    };
    for f in fields {
        let yaw = -f.dir[1].atan2(f.dir[0]);
        let (nu, nv) = (((f.l * 2.0 - 1.0) / 3.0) as i32, ((f.d * 2.0 - 1.0) / 3.0) as i32);
        // Tramlines either side of the middle in the wider ones.
        let track = if nv > 3 && matches!(f.crop, Crop::Grain | Crop::Rape | Crop::Corn | Crop::Flax) { 0.34 } else { 0.0 };
        for a in 0..nu {
            for b in 0..nv {
                let r = hash(f.x + a as f32 * 3.1, f.z + b as f32 * 2.9, 971);
                let aside = (b - nv / 2).signum() as f32 * track;
                let (u, v) = ((a as f32 - (nu - 1) as f32 / 2.0) * 3.0 + (r - 0.5) * 0.3, (b as f32 - (nv - 1) as f32 / 2.0) * 3.0 + aside);
                // Rounded corners and a hem that wanders a little.
                let round = if f.crop != Crop::Stubble && (a == 0 || a == nu - 1) && (b == 0 || b == nv - 1) { 0.5 } else { 0.0 };
                let at = |u: f32, v: f32| {
                    let (x, z) = f.point(u - u.signum() * round, v - v.signum() * round);
                    (x + (vnoise(x / 13.0, z / 13.0, 976) - 0.5) * 1.8, z + (vnoise(x / 13.0, z / 13.0, 977) - 0.5) * 1.8)
                };
                let (x, z) = at(u, v);
                // Its rows run on into the next patch where the field bends.
                let yaw = { let (a, b) = (at(u - 1.5, v), at(u + 1.5, v)); -(b.1 - a.1).atan2(b.0 - a.0) };
                // Taller here, thinner there, in broad soft patches.
                let lush = vnoise(x / 6.0, z / 6.0, 972);
                let tone = 0.8 + 0.3 * vnoise(x / 11.0, z / 11.0, 975) + r * 0.05;
                let turn = yaw + (r * 4.0).floor() * std::f32::consts::FRAC_PI_2;
                let mut side = |stand: Option<&'static str>, hem: &'static str, dust: [f32; 4]| {
                    for (on, du, dv) in [(b == 0, 0.0, -1.5), (b == nv - 1, 0.0, 1.5), (a == 0, -1.5, 0.0), (a == nu - 1, 1.5, 0.0)] {
                        if on {
                            let (x, z) = at(u + du, v + dv);
                            // Turned to look out of the field.
                            let (from, to) = (f.point(0.0, 0.0), f.point(du, dv));
                            let turn = (to.0 - from.0).atan2(to.1 - from.1);
                            for id in stand.into_iter().chain((!f.closed).then_some(hem)) {
                                put(id, x, z, Vec3::new(1.0, 0.85 + lush * 0.3, 1.0), turn, [1.0; 4], dust);
                            }
                        }
                    }
                };
                match f.crop {
                    Crop::Grain if !f.closed || r < 0.93 => {
                        let dust = [1.02 * tone, 0.99 * tone, 0.92 * tone, 2.0];
                        side(Some("env:crop_side"), "env:crop_hem", dust);
                        put("env:crop", x, z, Vec3::new(1.0, 0.9 + lush * 0.25, 1.0), yaw, [1.0; 4], dust);
                    }
                    Crop::Greens if !f.closed || r < 0.95 => put("env:greens", x, z, Vec3::new(1.0, 0.85 + r * 0.4, 1.0), yaw + if r < 0.5 { 0.0 } else { std::f32::consts::PI }, [1.0; 4], leafy(x, z)),
                    Crop::Rape => {
                        let dust = [(0.86 + 0.2 * lush) * tone, tone, 0.9 * tone, 2.0];
                        side(None, "env:rape_hem", dust);
                        put("env:rape", x, z, Vec3::new(1.0, 0.9 + lush * 0.3, 1.0), turn, [1.0; 4], dust);
                    }
                    Crop::Corn => {
                        let dust = [0.96 * tone, tone, 0.94 * tone, 2.0];
                        side(None, "env:corn_hem", dust);
                        put("env:corn", x, z, Vec3::new(1.0, 0.95 + lush * 0.2, 1.0), yaw, [1.0; 4], dust);
                    }
                    Crop::Flax => {
                        let dust = [tone, tone, 1.1, 2.0];
                        side(None, "env:flax_hem", dust);
                        put("env:flax", x, z, Vec3::new(1.0, 0.75 + lush * 0.25, 1.0), turn, [1.0; 4], dust);
                    }
                    Crop::Stubble => {
                        put("env:stubble", x, z, Vec3::new(1.0, 0.8 + lush * 0.4, 1.0), yaw, [1.0; 4], [1.06 * tone, tone, 0.86 * tone, 2.0]);
                        if r < if f.closed { 0.16 } else { 0.09 } {
                            put("env:bale", x + r * 4.0, z, Vec3::ONE, yaw + r * 30.0, [1.0; 4], [0.0; 4]);
                        }
                    }
                    _ => {}
                }
            }
        }
        if !f.closed {
            continue;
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
                if (side < 2 && t.abs() < 2.4) || (id == "env:bush" && r < 0.1) || roads.iter().any(|o| o.edge(x, z) > -1.2) {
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
        "desert" => &["env:pickup", "env:car_old", "env:pickup_plain", "env:car_grey", "env:car_mini", "env:car_moto"],
        "steppe" => &["env:car_old", "env:car_loaf", "env:pickup_farm", "env:car_old2", "env:car_old3", "env:car_moto"],
        "winter" => &["env:car_old2", "env:car_grey", "env:car_loaf", "env:car_silver", "env:car_old3", "env:van"],
        "tropical" => &["env:car_tuk", "env:car_moto", "env:pickup_farm", "env:car_mini", "env:car_white", "env:car_red"],
        _ => &["env:car_white", "env:car_red", "env:car_blue", "env:car_silver", "env:car_grey", "env:van", "env:pickup_plain"],
    };
    let mut lot: Vec<(f32, f32)> = Vec::new();
    let pit = crate::land::works(w.info["id"].as_str().unwrap_or(""));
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
                // In a works only pickups, few, and none along the haul tracks.
                let works = pit.at(w, x, z);
                if works && (r.kind < 0.0 || hash(cx, cz, 988) > 0.5) || !lived || hash(cx, cz, 983) > 0.4 || lot.iter().any(|q| (q.0 - x).hypot(q.1 - z) < 6.5) || roads.iter().any(|o| o.edge(x, z) > -0.9) || w.decks.iter().any(|d| (0..5).any(|i| (d.a.0 + d.dir.0 * d.len * i as f32 / 4.0 - x).hypot(d.a.1 + d.dir.1 * d.len * i as f32 / 4.0 - z) < d.half + 13.0)) || !free(x, z, 2.3) {
                    continue;
                }
                lot.push((x, z));
                let yaw = tx.atan2(tz) + if side > 0.0 { std::f32::consts::PI } else { 0.0 } + (hash(cx, cz, 984) - 0.5) * 0.16;
                let car = if works { "env:pickup" } else { cars[(hash(cx, cz, 985) * cars.len() as f32) as usize % cars.len()] };
                put(car, x, z, Vec3::ONE, yaw, solid, [0.0; 4]);
            }
            s -= len;
        }
    }
    // Car parks and storage yards of a town: cars in their bays, goods in heaps.
    for l in w.info["lots"].as_array().into_iter().flatten() {
        let v = |i: usize| l[i].as_f64().unwrap_or(0.0) as f32;
        let (x0, z0, rot, hw, hd) = (v(1), v(2), v(3), v(4) / 2.0, v(5) / 2.0);
        let at = |a: f32, b: f32| (x0 + a * rot.cos() - b * rot.sin(), z0 + a * rot.sin() + b * rot.cos());
        if l[0] == "park" {
            // One row of bays, the rest is room to turn.
            let (n, side) = (((hd * 2.0 - 0.4) / 2.6) as i32, if hash(x0, z0, 987) < 0.5 { -1.0 } else { 1.0 });
            for k in 0..n {
                let (x, z) = at(side * (hw - 2.4), (k as f32 - (n - 1) as f32 / 2.0) * 2.6);
                if hash(x, z, 986) < 0.3 {
                    continue;
                }
                let yaw = -rot + side * std::f32::consts::FRAC_PI_2 + (hash(x, z, 987) - 0.5) * 0.1;
                put(cars[(hash(x, z, 985) * cars.len() as f32) as usize % cars.len()], x, z, Vec3::ONE, yaw, solid, [0.0; 4]);
            }
        } else {
            let goods: &[&'static str] = &["env:crates", "env:drums", "env:load", "env:reel", "env:woodpile", "env:crates"];
            let (nu, nv) = ((hw * 2.0 / 2.7) as i32, (hd * 2.0 / 2.7) as i32);
            for k in 0..nu * nv {
                let (x, z) = at(((k % nu) as f32 - (nu - 1) as f32 / 2.0) * 2.7, ((k / nu) as f32 - (nv - 1) as f32 / 2.0) * 2.7);
                // Like stands by like, with a way through.
                if hash(x, z, 988) < 0.34 {
                    continue;
                }
                let kind = hash((x / 5.0).floor(), (z / 5.0).floor(), 989);
                put(goods[(kind * goods.len() as f32) as usize % goods.len()], x, z, Vec3::ONE, -rot + (hash(x, z, 990) * 4.0).floor() * std::f32::consts::FRAC_PI_2, solid, [0.0; 4]);
            }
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
