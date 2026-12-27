//! Weather that lives on the battlefield rather than in front of the lens:
//! snow driven along the ground in gusts, leaves coming off the trees and
//! blowing away, dust devils walking the desert, and the tracks that units
//! press into snow, leaf litter and sand as they cross it. Every particle has a place
//! in the world (panning and zooming never move it), keeps its real size,
//! stays within a few metres of the ground, is lit and shadowed with the
//! scene and is hidden by the fog of war. Purely decoration: the simulation
//! never sees it.
use crate::assets3d::World;
use crate::fx::Sprite;
use crate::looks::{lin, Look, Weather};
use crate::view3d::Camera;
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

/// Sprite kinds the effects shader lights and fogs (see `vs_fx`).
const MOTE: f32 = 6.0;
const CARD: f32 = 7.0;
const WISP: f32 = 8.0;
const GLINT: f32 = 9.0;

/// Where the wind blows, the same way the cloud shadows drift.
const WIND: Vec2 = Vec2::new(-0.872, -0.49);
/// Speed of the gust fronts, metres per second.
const GUST_SPEED: f32 = 6.5;

fn h(i: u32, k: u32) -> f32 {
    crate::dressing::hash(i as f32, k as f32, 91)
}

fn sstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How hard the wind is blowing at a point, 0-1: bands of gust that cross
/// the map with the wind, longer across it than along it.
fn gust(x: f32, z: f32, time: f32) -> f32 {
    let along = x * WIND.x + z * WIND.y - time * GUST_SPEED;
    let across = -x * WIND.y + z * WIND.x;
    let n = crate::dressing::vnoise(along / 34.0, across / 58.0, 5) * 0.7
        + crate::dressing::vnoise(along / 13.0, across / 21.0, 6) * 0.3;
    sstep(0.42, 0.7, n)
}

/// What the camera can see, for placing and culling particles.
struct View<'a> {
    cam: &'a Camera,
    w: &'a World,
    /// Ground rectangle in view: min x, min z, max x, max z.
    rect: [f32; 4],
    /// Square metres of ground in view.
    area: f32,
    /// Metres per screen point at the middle of the view.
    px: f32,
    time: f32,
    /// The front overhead (`Look::front`), and the share of the weather there is without it.
    front: [f32; 4],
    own: f32,
}

impl View<'_> {
    /// How much of the weather there is at (x, z): the rest comes and goes with the front.
    fn under(&self, x: f32, z: f32) -> f32 {
        let [kind, head, tail, soft] = self.front;
        if kind == 0.0 {
            return self.own;
        }
        let at = x * WIND.x + z * WIND.y;
        self.own + (1.0 - self.own) * sstep(0.0, soft, head - at) * sstep(0.0, soft * 1.6, at - tail)
    }
    fn sees(&self, p: Vec3) -> bool {
        let c = self.cam.view_proj * p.extend(1.0);
        c.w > 0.0 && c.x.abs() < c.w * 1.08 && c.y.abs() < c.w * 1.1
    }
    fn ground(&self, x: f32, z: f32) -> f32 {
        self.w.height(x, z)
    }
    /// Ground height eased over a few metres, so that what falls does not
    /// jump at a cliff.
    fn soft_ground(&self, x: f32, z: f32) -> f32 {
        (self.ground(x - 3.0, z - 3.0) + self.ground(x + 3.0, z - 3.0) + self.ground(x - 3.0, z + 3.0) + self.ground(x + 3.0, z + 3.0)) * 0.25
    }
    /// Too steep for anything to lie or slide on.
    fn steep(&self, x: f32, z: f32) -> bool {
        (self.ground(x + 1.5, z) - self.ground(x - 1.5, z)).abs() + (self.ground(x, z + 1.5) - self.ground(x, z - 1.5)).abs() > 2.4
    }
    /// A size no smaller than `points` on screen.
    fn at_least(&self, size: f32, points: f32) -> f32 {
        size.max(self.px * points)
    }
    /// A field of particles fixed in the world: `per` to the square metre,
    /// drawn from a pattern that repeats every `tile` metres and thinned to
    /// `budget` when the view is wide. Calls `f(index, tile x, tile z, fade)`.
    fn field(&self, tile: f32, per: f32, budget: f32, mut f: impl FnMut(u32, f32, f32, f32)) {
        let n = per * tile * tile;
        let keep = (budget / (per * self.area).max(1.0)).min(1.0) * n;
        let [x0, z0, x1, z1] = self.rect;
        for tz in (z0 / tile).floor() as i32..=(z1 / tile).floor() as i32 {
            for tx in (x0 / tile).floor() as i32..=(x1 / tile).floor() as i32 {
                for i in 0..keep.ceil() as u32 {
                    f(i, tx as f32 * tile, tz as f32 * tile, (keep - i as f32).min(1.0));
                }
            }
        }
    }
}

/// A point in a `tile`-sized square that drifts at `vel` and wraps round.
fn drift(i: u32, tile: f32, vel: Vec2, time: f32) -> (f32, f32) {
    (
        (h(i, 1) * tile + vel.x * time).rem_euclid(tile),
        (h(i, 2) * tile + vel.y * time).rem_euclid(tile),
    )
}

fn sprite(p: Vec3, size: f32, col: [f32; 4], axis: Vec3, side: Vec3, seed: f32, kind: f32) -> Sprite {
    Sprite { pos: [p.x, p.y, p.z, size], col, axis: [axis.x, axis.y, axis.z, kind], side: [side.x, side.y, side.z, seed] }
}

/// Weather sprites for this frame.
pub fn sprites(look: &Look, w: &World, cam: &Camera, time: f32, points_high: f32, low: bool) -> Vec<Sprite> {
    let k = look.weather_k * if low { 0.45 } else { 1.0 };
    if look.weather == Weather::Clear || k <= 0.0 {
        return Vec::new();
    }
    // The ground in view, with room for what hangs above its near edge.
    let quad = cam.footprint(cam.target.y);
    let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    let mut area = 0.0;
    for (i, c) in quad.iter().enumerate() {
        lo = lo.min(*c);
        hi = hi.max(*c);
        let d = quad[(i + 1) % 4];
        area += c.x * d.y - d.x * c.y;
    }
    let edge = w.half + 30.0;
    let v = View {
        cam,
        w,
        rect: [(lo.x - 14.0).max(-edge), (lo.y - 14.0).max(-edge), (hi.x + 14.0).min(edge), (hi.y + 14.0).min(edge)],
        area: area.abs() * 0.5 + 600.0,
        px: 2.0 * cam.distance * (17f32).to_radians().tan() / points_high.max(200.0),
        time,
        front: look.front,
        own: if look.weather_k > 0.0 && (look.front[0] > 0.0 || look.own_k < look.weather_k) { (look.own_k / look.weather_k).min(1.0) } else { 1.0 },
    };
    let budget = if low { 0.4 } else { 1.0 };
    let mut out = Vec::new();
    match look.weather {
        Weather::Snow => {
            // In a blizzard it hardly falls: it flies.
            let gale = if look.front[0] == 2.0 { sstep(look.own_k + 0.3, look.own_k + 1.0, look.weather_k) } else { 0.0 };
            snowfall(&v, &mut out, k, gale, budget);
            streamers(&v, &mut out, [1.5, 1.52, 1.6], 0.4 + 0.6 * k, 0.05 * (0.35 + 0.65 * k), 1500.0 * budget, 6.0 + 5.0 * k + 4.0 * gale);
        }
        Weather::Diamond => {
            streamers(&v, &mut out, [1.5, 1.52, 1.6], 0.55 * k, 0.03, 900.0 * budget, 8.0);
            glints(&v, &mut out, [1.0, 0.95, 0.85], 0.07 * k, 1400.0 * budget, false);
        }
        Weather::Dust => {
            let b = w.bio_rgb("base");
            // Paler the more of it flies.
            let pale = if look.front[0] == 1.0 { 0.55 } else { 0.0 };
            let sand = [(b[0] * 0.6 + 0.6, 0.92), (b[1] * 0.6 + 0.48, 0.80), (b[2] * 0.6 + 0.32, 0.62)].map(|(own, to)| own + (to - own) * pale);
            // Any thicker and it lies over a base like smeared paint.
            streamers(&v, &mut out, sand, 0.2 + 0.3 * k, 0.04, 1300.0 * budget, 8.0 + 5.0 * look.storm[3]);
            if look.front[0] == 1.0 {
                billows(&v, &mut out, low);
            }
            devils(&v, &mut out, b, look.sun_dir(), low);
        }
        Weather::Leaves => {
            let cols = leaf_colours(look);
            shed(&v, &mut out, &cols, k, 3600.0 * budget);
            flurries(&v, &mut out, &cols, k, 3200.0 * budget);
        }
        Weather::Ash => {
            ashfall(&v, &mut out, k, 3200.0 * budget);
            streamers(&v, &mut out, [0.2, 0.19, 0.19], 0.45 * k, 0.03, 700.0 * budget, 6.0);
            glints(&v, &mut out, [1.0, 0.45, 0.12], 0.02 * k, 500.0 * budget, true);
        }
        Weather::Seeds => {
            fluff(&v, &mut out, k, 3000.0 * budget);
        }
        Weather::Rain => rainfall(&v, &mut out, k, budget),
        Weather::Clear => {}
    }
    out
}

/// Snowflakes: small, falling through the last few metres above the ground
/// on a slant, streaked by their own speed, thicker where a gust passes.
fn snowfall(v: &View, out: &mut Vec<Sprite>, k: f32, gale: f32, budget: f32) {
    const TOP: f32 = 8.0;
    let wind = WIND * (2.2 + 5.0 * k + 5.0 * gale);
    v.field(72.0, 0.75 * k, 6500.0 * budget, |i, ox, oz, fade| {
        let (r3, r4) = (h(i, 3), h(i, 4));
        let fall = 1.3 + r4 * 0.9;
        let vel = wind * (0.75 + 0.5 * r3);
        let (lx, lz) = drift(i, 72.0, vel, v.time);
        let ph = r3 * 40.0 + v.time * (0.8 + r4);
        let (x, z) = (ox + lx + ph.sin() * 0.25, oz + lz + (ph * 1.3).cos() * 0.2);
        let up = (1.0 - (h(i, 5) + v.time * fall / TOP).rem_euclid(1.0)) * TOP;
        let p = Vec3::new(x, v.soft_ground(x, z) + up, z);
        if !v.sees(p) {
            return;
        }
        let g = gust(x, z, v.time);
        let a = fade * sstep(TOP, TOP - 1.5, up) * (0.5 + 0.5 * g) * (0.9 - 0.3 * gale) * v.under(x, z);
        if a < 0.02 {
            return;
        }
        let size = v.at_least(0.16 + r3 * 0.12, 2.2 - 0.7 * gale);
        let streak = Vec3::new(vel.x, -fall, vel.y) * (0.03 + 0.03 * g) * (1.0 + 1.3 * gale);
        out.push(sprite(p, size, [1.5, 1.52, 1.6, a], streak, Vec3::ZERO, 0.0, MOTE));
    });
}

/// Rain: long thin streaks coming down on the wind, and where they land a
/// splash too short to follow.
fn rainfall(v: &View, out: &mut Vec<Sprite>, k: f32, budget: f32) {
    const TOP: f32 = 14.0;
    v.field(64.0, 1.1 * k, 7000.0 * budget, |i, ox, oz, fade| {
        let (r3, r4) = (h(i, 3), h(i, 4));
        let fall = 17.0 + r4 * 5.0;
        let vel = WIND * (4.5 + 1.5 * r3);
        let (lx, lz) = drift(i, 64.0, vel, v.time);
        let (x, z) = (ox + lx, oz + lz);
        let up = (1.0 - (h(i, 5) + v.time * fall / TOP).rem_euclid(1.0)) * TOP;
        let gy = v.soft_ground(x, z);
        let p = Vec3::new(x, gy + up, z);
        if !v.sees(p) {
            return;
        }
        // It comes down in curtains.
        let fade = fade * v.under(x, z) * (0.45 + 0.55 * gust(x, z, v.time * 1.6));
        if fade < 0.04 {
            return;
        }
        if up < 1.1 {
            let a = fade * (1.0 - up / 1.1) * 0.5;
            out.push(sprite(Vec3::new(x, gy + 0.12, z), v.at_least(0.12 + 0.2 * up, 1.6), [1.2, 1.3, 1.45, a], Vec3::ZERO, Vec3::ZERO, 0.0, MOTE));
            return;
        }
        let a = fade * sstep(TOP, TOP - 2.0, up) * 0.5;
        out.push(sprite(p, v.at_least(0.05, 1.7), [1.3, 1.4, 1.55, a], Vec3::new(vel.x, -fall, vel.y) * (0.07 + 0.05 * r3), Vec3::ZERO, 0.0, MOTE));
    });
}

/// Ground streamers: snow, sand, soot or chaff swept along the ground in
/// long ragged ribbons wherever a gust is passing. Faint: they must not be
/// taken for tracks or tracer.
fn streamers(v: &View, out: &mut Vec<Sprite>, col: [f32; 3], strength: f32, per: f32, budget: f32, speed: f32) {
    if strength <= 0.02 {
        return;
    }
    v.field(96.0, per * 0.45, budget, |i, ox, oz, fade| {
        let (r3, r4) = (h(i, 3), h(i, 4));
        let vel = WIND * speed * (0.8 + 0.4 * r3);
        let (lx, lz) = drift(i, 96.0, vel, v.time);
        // Ribbons snake a little across the wind as they go.
        let sway = (v.time * 0.5 + r4 * 30.0).sin() * 1.6;
        let (x, z) = (ox + lx - WIND.y * sway, oz + lz + WIND.x * sway);
        let g = gust(x, z, v.time) * v.under(x, z);
        if g < 0.03 {
            return;
        }
        let gy = v.ground(x, z);
        let p = Vec3::new(x, gy + 0.3 + r4 * 0.45, z);
        if !v.sees(p) || v.steep(x, z) {
            return;
        }
        let len = 8.0 + r3 * 8.0;
        // Lie along the slope.
        let rise = v.ground(x + WIND.x * 2.0, z + WIND.y * 2.0) - gy;
        let axis = Vec3::new(WIND.x, (rise * 0.5).clamp(-0.5, 0.5), WIND.y).normalize() * len;
        // Each ribbon gathers, runs and thins out again.
        let life = (v.time * (0.11 + 0.08 * r4) + r3 * 9.0).rem_euclid(1.0);
        // Hardly a trace of it lasts over water.
        let over = if v.w.above(x, z) < 0.05 { 0.1 } else { 1.0 };
        let a = (over * fade * g * strength * 0.27 * (life * (1.0 - life) * 4.0).sqrt()).min(0.9);
        out.push(sprite(p, 2.2 + r4 * 2.4, [col[0], col[1], col[2], a], axis, Vec3::ZERO, r3 * 7.0 + r4, WISP));
    });
}

/// The face of a sandstorm: clouds of dust rolling over each other along its
/// head, while that is in view.
fn billows(v: &View, out: &mut Vec<Sprite>, low: bool) {
    let [_, head, ..] = v.front;
    let across = Vec2::new(-WIND.y, WIND.x);
    // Its own drift is part of the way, so they roll with it.
    let c = Vec2::new(v.cam.target.x, v.cam.target.z);
    let gap = if low { 26.0 } else { 15.0 };
    let mid = (c.dot(across) / gap).round() as i32;
    for row in 0..2 {
        for j in mid - 9..=mid + 9 {
            let i = (j + 4096) as u32 * 2 + row;
            let (r1, r2, r3) = (h(i, 61), h(i, 62), h(i, 63));
            let turn = v.time * (0.05 + 0.04 * r1) + r2 * TAU;
            let along = head - 6.0 - 15.0 * row as f32 - 9.0 * r3 + (v.time * 0.6 + r1 * 20.0).sin() * 2.5;
            let q = WIND * along + across * ((j as f32 + r2 - 0.5) * gap);
            let size = 13.0 + 9.0 * r1 + 5.0 * row as f32;
            if q.x.abs() > v.w.half + 20.0 || q.y.abs() > v.w.half + 20.0 {
                continue;
            }
            let p = Vec3::new(q.x, v.soft_ground(q.x, q.y).max(0.0) + size * (0.34 + 0.2 * r3) + 3.0 * row as f32, q.y);
            if !v.sees(p) {
                continue;
            }
            // The crest in the light, the foot in its own shade.
            let l = (0.66 + 0.2 * r3 + 0.14 * row as f32) * 0.62;
            out.push(Sprite { pos: [p.x, p.y, p.z, size], col: [0.82 * l, 0.70 * l, 0.53 * l, 0.62], axis: [0.0; 4], side: [turn, 0.3 + 0.25 * r2, 0.0, 0.98 * r1] });
        }
    }
}

/// Glints close over the ground: ice crystals catching the sun, or sparks
/// carried along by a gust.
fn glints(v: &View, out: &mut Vec<Sprite>, col: [f32; 3], per: f32, budget: f32, sparks: bool) {
    v.field(64.0, per, budget, |i, ox, oz, fade| {
        let (r3, r4) = (h(i, 3), h(i, 4));
        let vel = WIND * if sparks { 4.0 + r3 * 2.0 } else { 0.7 + r3 * 0.6 };
        let (lx, lz) = drift(i, 64.0, vel, v.time);
        let (x, z) = (ox + lx, oz + lz);
        let up = if sparks {
            // Lifted off the ground and dropped again.
            0.2 + 2.6 * (v.time * (0.25 + r4 * 0.2) + r3 * 9.0).sin().abs().powi(2) * r4
        } else {
            0.3 + r4 * 4.0 + (v.time * 0.4 + r3 * 20.0).sin() * 0.3
        };
        let p = Vec3::new(x, v.soft_ground(x, z) + up, z);
        if !v.sees(p) {
            return;
        }
        let tw = 0.5 + 0.5 * (v.time * (2.5 + r4 * 5.0) + r3 * 30.0).sin();
        let a = fade * if sparks { gust(x, z, v.time) * (0.4 + 0.6 * tw) } else { tw.powi(5) };
        if a < 0.02 {
            return;
        }
        let size = v.at_least(if sparks { 0.09 } else { 0.11 + r3 * 0.07 }, 1.6);
        let streak = if sparks { Vec3::new(vel.x, 0.6, vel.y) * 0.05 } else { Vec3::ZERO };
        out.push(sprite(p, size, [col[0] * a, col[1] * a, col[2] * a, 0.0], streak, Vec3::ZERO, 0.0, GLINT));
    });
}

/// Seed fluff: pale tufts riding the wind at grass height.
fn fluff(v: &View, out: &mut Vec<Sprite>, k: f32, budget: f32) {
    // From high up they would only be white noise on the ground.
    let k = k * sstep(120.0, 60.0, v.cam.distance);
    if k < 0.02 {
        return;
    }
    v.field(64.0, 0.13 * k, budget, |i, ox, oz, fade| {
        let (r3, r4) = (h(i, 3), h(i, 4));
        let vel = WIND * (2.4 + r3 * 1.8);
        let (lx, lz) = drift(i, 64.0, vel, v.time);
        let ph = v.time * (0.5 + r4 * 0.4) + r3 * 30.0;
        let (x, z) = (ox + lx - WIND.y * ph.sin() * 0.7, oz + lz + WIND.x * ph.sin() * 0.7);
        let p = Vec3::new(x, v.soft_ground(x, z) + 0.5 + r4 * 2.6 + (ph * 1.7).sin() * 0.35, z);
        if !v.sees(p) {
            return;
        }
        // Only where a gust is passing, drawn out along the wind.
        let g = gust(x, z, v.time);
        let a = fade * k.min(1.0) * 0.45 * g * g;
        if a < 0.03 {
            return;
        }
        let blow = Vec3::new(vel.x, (ph * 1.7).cos() * 0.5, vel.y) * (0.05 + 0.05 * r4);
        out.push(sprite(p, v.at_least(0.1 + r3 * 0.07, 2.0), [1.05, 0.97, 0.74, a], blow, Vec3::ZERO, 0.0, MOTE));
    });
}

/// A flat card at `p`: long axis `along`, turned `roll` about it.
pub fn card(p: Vec3, along: Vec3, roll: f32, len: f32, wide: f32, col: [f32; 4]) -> Sprite {
    let a = along.normalize_or(Vec3::X);
    let b = a.cross(Vec3::Y).normalize_or(Vec3::Z);
    let c = a.cross(b);
    let (s, co) = roll.sin_cos();
    sprite(p, len, col, a * len, (b * co + c * s) * wide, 0.0, CARD)
}

/// Ash: dark flakes turning over as they sink.
fn ashfall(v: &View, out: &mut Vec<Sprite>, k: f32, budget: f32) {
    const TOP: f32 = 7.0;
    v.field(64.0, 0.3 * k, budget, |i, ox, oz, fade| {
        let (r3, r4) = (h(i, 3), h(i, 4));
        let fall = 0.45 + r4 * 0.4;
        let vel = WIND * (1.2 + r3 * 1.2);
        let (lx, lz) = drift(i, 64.0, vel, v.time);
        let ph = v.time * (0.7 + r4 * 0.6) + r3 * 40.0;
        let (x, z) = (ox + lx + ph.sin() * 0.5, oz + lz + (ph * 0.8).cos() * 0.5);
        let up = (1.0 - (h(i, 5) + v.time * fall / TOP).rem_euclid(1.0)) * TOP;
        let p = Vec3::new(x, v.soft_ground(x, z) + up, z);
        if !v.sees(p) {
            return;
        }
        let len = v.at_least(0.18 + r3 * 0.12, 2.4);
        let tone = 0.12 + r4 * 0.16;
        let a = fade * sstep(TOP, TOP - 1.5, up) * 0.85;
        let along = Vec3::new((ph * 1.1).cos(), (ph * 0.6).sin() * 0.6, (ph * 1.1).sin());
        out.push(card(p, along, ph * 2.3, len, len * 0.75, [tone, tone * 0.97, tone * 0.95, a]));
    });
}

/// Leaf colours: the look's own two foliage colours and a dry brown between.
pub fn leaf_colours(look: &Look) -> [[f32; 3]; 3] {
    let pick = |h: u32, fallback: u32| lin(if h == 0xffffff { fallback } else { h });
    let (a, b) = (pick(look.leaf_a, 0xd06a1e), pick(look.leaf_b, 0xd8a020));
    [a, b, [(a[0] + b[0]) * 0.3 + 0.05, (a[1] + b[1]) * 0.26 + 0.02, (a[2] + b[2]) * 0.2]]
}

/// Leaves shed by the trees themselves: each drops from the crown, flutters
/// down on the wind, lies downwind of its tree for a while and is then
/// blown away.
fn shed(v: &View, out: &mut Vec<Sprite>, cols: &[[f32; 3]; 3], k: f32, budget: f32) {
    let models = crate::assets3d::models();
    let [x0, z0, x1, z1] = v.rect;
    let crowns: Vec<(f32, f32)> = v
        .w
        .tree_types
        .iter()
        .map(|ty| {
            let bare = matches!(ty.as_str(), "pine" | "snowpine" | "palm" | "dead" | "scrub");
            match models.get(&format!("tree:{ty}")) {
                Some(mi) if !bare => (models.list[mi].top, models.list[mi].radius),
                _ => (0.0, 0.0),
            }
        })
        .collect();
    let near: Vec<_> = v
        .w
        .trees
        .iter()
        .filter(|(t, p)| p.x > x0 - 8.0 && p.x < x1 + 8.0 && p.z > z0 - 8.0 && p.z < z1 + 8.0 && crowns.get(*t as usize).is_some_and(|c| c.0 > 0.0))
        .collect();
    let per = 90.0 * k;
    let keep = (budget / (near.len() as f32 * per).max(1.0)).min(1.0) * per;
    let len = v.at_least(0.46, 3.4);
    for (ti, (t, tree)) in near.iter().enumerate() {
        let (top, radius) = crowns[*t as usize];
        let (top, radius) = (top * tree.s * 0.95, radius * tree.s);
        let seed = (tree.x * 31.0 + tree.z * 17.0).abs() as u32 % 9973 + ti as u32 * 7;
        for j in 0..keep.ceil() as u32 {
            let i = seed.wrapping_mul(131).wrapping_add(j);
            let (r1, r2, r3, r4) = (h(i, 1), h(i, 2), h(i, 3), h(i, 4));
            let span = 22.0 + r4 * 16.0;
            let age = (v.time / span + r3).rem_euclid(1.0) * span;
            // Leaves let go in the crown.
            let ang = r1 * TAU;
            let from = Vec3::new(tree.x + ang.cos() * radius * 0.75 * r2.sqrt(), tree.y + top * (0.5 + 0.4 * r4), tree.z + ang.sin() * radius * 0.75 * r2.sqrt());
            let fall = 1.2 + r2 * 0.7;
            let t_fall = (from.y - tree.y) / fall;
            let carry = WIND * (1.6 + 1.6 * r1);
            // The wind takes hold as the leaf leaves the shelter of the crown.
            let blown = |t: f32| carry * (t - (1.0 - (-1.2 * t).exp()) / 1.2);
            let land = Vec2::new(from.x, from.z) + blown(t_fall);
            let rest = Vec3::new(land.x, v.ground(land.x, land.y) + 0.05, land.y);
            let t_lie = span - t_fall - 3.2;
            let spin = 3.0 + r3 * 4.0;
            let mut a = (keep - j as f32).min(1.0) * 0.96;
            let (p, along, roll);
            if age < t_fall {
                let s = age / t_fall;
                let d = blown(age);
                let sway = (age * (2.0 + r1 * 1.5) + r3 * 20.0).sin() * 0.4 * (1.0 - s * 0.6);
                p = Vec3::new(from.x + d.x - WIND.y * sway, from.y + (rest.y - from.y) * s, from.z + d.y + WIND.x * sway);
                along = Vec3::new((age * spin * 0.6 + ang).cos(), (age * spin).sin() * 0.7, (age * spin * 0.6 + ang).sin());
                roll = age * spin * 1.4;
                a *= sstep(0.0, 0.25, age);
            } else if age < t_fall + t_lie {
                // Lying flat, stirring when a gust comes over.
                let g = gust(rest.x, rest.z, v.time);
                let stir = (v.time * 9.0 + r1 * 40.0).sin() * 0.5 * g;
                p = rest;
                along = Vec3::new(ang.cos(), stir * 0.4, ang.sin());
                roll = stir;
            } else {
                // Picked up and carried off, skipping along the ground.
                let u = age - t_fall - t_lie;
                let run = WIND * (2.6 + 2.0 * r2) * u * u * 0.5;
                let (x, z) = (rest.x + run.x, rest.z + run.y);
                let hop = (u * (2.2 + r1)).sin().abs() * 0.5 * (u / 3.2);
                p = Vec3::new(x, v.ground(x, z) + 0.06 + hop, z);
                along = Vec3::new((u * spin + ang).cos(), (u * spin * 1.3).sin(), (u * spin + ang).sin());
                roll = u * spin * 2.0;
                a *= sstep(3.2, 2.2, u);
            }
            if a < 0.02 || !v.sees(p) {
                continue;
            }
            let c = cols[(i % 3) as usize];
            let shade = 0.8 + 0.4 * r4;
            out.push(card(p, along, roll, len * (0.8 + 0.4 * r2), len * 0.6, [c[0] * shade, c[1] * shade, c[2] * shade, a]));
        }
    }
}

/// Loose leaves caught by each gust and bowled along the ground with it.
fn flurries(v: &View, out: &mut Vec<Sprite>, cols: &[[f32; 3]; 3], k: f32, budget: f32) {
    let len = v.at_least(0.44, 3.2);
    v.field(80.0, 0.7 * k, budget, |i, ox, oz, fade| {
        let (r3, r4) = (h(i, 3), h(i, 4));
        let vel = WIND * GUST_SPEED * (0.85 + 0.3 * r3);
        let (lx, lz) = drift(i, 80.0, vel, v.time);
        let ph = v.time * (1.6 + r4 * 1.4) + r3 * 30.0;
        let (x, z) = (ox + lx - WIND.y * (ph * 0.4).sin() * 0.8, oz + lz + WIND.x * (ph * 0.4).sin() * 0.8);
        let g = gust(x, z, v.time);
        if g < 0.05 {
            return;
        }
        let p = Vec3::new(x, v.ground(x, z) + 0.08 + ph.sin().abs() * (0.25 + 0.9 * r4) * g, z);
        if !v.sees(p) || v.steep(x, z) {
            return;
        }
        let spin = 5.0 + r3 * 5.0;
        let along = Vec3::new((ph * spin * 0.3).cos(), (ph * spin * 0.5).sin(), (ph * spin * 0.3).sin());
        let c = cols[(i % 3) as usize];
        let shade = 0.8 + 0.4 * r4;
        out.push(card(p, along, ph * spin * 0.7, len * (0.8 + 0.4 * r3), len * 0.6, [c[0] * shade, c[1] * shade, c[2] * shade, fade * g * 0.96]));
    });
}

/// Dust devils: now and then a whirlwind forms, wanders downwind across the
/// map and falls apart. Two ropes of dust wind up it, bright towards the sun
/// and brown away from it, over a skirt of sand, and it throws a shadow.
fn devils(v: &View, out: &mut Vec<Sprite>, base: [f32; 3], sun: Vec3, low: bool) {
    let reach = v.w.half * 0.82;
    let away = Vec2::new(-sun.x, -sun.z) / sun.y.max(0.3);
    let lit = Vec2::new(sun.x, sun.z).normalize_or(Vec2::X);
    let dust = [base[0] + 0.1, base[1] + 0.075, base[2] + 0.045];
    let col = [dust[0] * 1.2, dust[1] * 1.2, dust[2] * 1.2];
    let shaded = |ang: f32, mid: f32, k: f32| {
        let k = mid + k * (ang.cos() * lit.x + ang.sin() * lit.y);
        dust.map(|c| c * k)
    };
    for d in 0..if low { 1 } else { 2 } {
        let span = 55.0 + h(d, 11) * 35.0;
        let turn = (v.time / span + h(d, 12)).floor();
        let age = (v.time / span + h(d, 12)).rem_euclid(1.0) * span;
        // Each new whirlwind starts somewhere else.
        let i = d * 977 + (turn as i64).rem_euclid(4096) as u32 * 31;
        let start = Vec2::new((h(i, 13) * 2.0 - 1.0) * reach, (h(i, 14) * 2.0 - 1.0) * reach);
        let bend = (h(i, 15) - 0.5) * 1.4;
        let dir = Vec2::new(WIND.x * bend.cos() - WIND.y * bend.sin(), WIND.x * bend.sin() + WIND.y * bend.cos());
        let side = Vec2::new(-dir.y, dir.x);
        let c = start + dir * (age - span * 0.5) * 3.2 + side * (age * 0.21 + h(i, 16) * 6.0).sin() * 7.0;
        let [x0, z0, x1, z1] = v.rect;
        if c.x < x0 - 12.0 || c.x > x1 + 12.0 || c.y < z0 - 12.0 || c.y > z1 + 12.0 {
            continue;
        }
        let gy = v.ground(c.x, c.y);
        let wet = v.w.sea && gy < v.w.still(c.x, c.y) + 0.3;
        let life = sstep(0.0, 6.0, age) * sstep(span, span - 8.0, age);
        if wet || v.steep(c.x, c.y) || life < 0.02 {
            continue;
        }
        let tall = 11.0 + h(i, 17) * 4.0;
        let girth = 0.7 + h(i, 18) * 0.3;
        // The column leans with the wind and writhes.
        let t = v.time;
        let spine = |f: f32| c + WIND * (3.2 * f * f) + side * ((t * 0.8 + f * 4.5 + h(i, 19) * 6.0).sin() * 0.9 + (t * 1.3 + f * 9.0).sin() * 0.28) * f;
        for j in 0..18 {
            let f = (j as f32 + 0.5) / 18.0;
            let q = spine(f) + away * f * tall;
            let p = Vec3::new(q.x, v.ground(q.x, q.y) + 0.12, q.y);
            out.push(sprite(p, 1.4 + 3.0 * f, [0.02, 0.015, 0.01, life * 0.24 * (1.0 - f).powf(0.7)], Vec3::new(away.x, 0.0, away.y) * 1.2, Vec3::ZERO, j as f32 * 1.7, WISP));
        }
        let n = if low { 90 } else { 190 };
        for j in 0..n {
            let (r1, r2, r3) = (h(i + j, 21), h(i + j, 22), h(i + j, 23));
            let f = (r1 + t * (0.13 + 0.05 * r2)).rem_euclid(1.0);
            let rad = girth * (0.42 + 2.1 * f.powf(1.3)) * (0.85 + 0.3 * r3) * (1.0 + 0.22 * (f * 15.0 - t * 2.2).sin());
            let ang = (j % 2) as f32 * TAU * 0.5 + (r2 - 0.5) * 1.7 + f * 8.0 - t * 4.2;
            let q = spine(f);
            let p = Vec3::new(q.x + ang.cos() * rad, gy + 0.25 + f * tall, q.y + ang.sin() * rad);
            if !v.sees(p) {
                continue;
            }
            let a = life * 0.6 * sstep(0.0, 0.04, f) * (1.0 - f).powf(0.7) * (0.55 + 0.45 * r3);
            let [r, g, b] = shaded(ang, 0.98, 0.44);
            let tangent = Vec3::new(ang.sin(), -0.3, -ang.cos()) * (0.8 + 1.7 * f);
            out.push(sprite(p, 0.6 + 1.3 * f + r3 * 0.35, [r, g, b, a], tangent, Vec3::ZERO, r1 * 9.0 + r2, WISP));
        }
        // The skirt: sand thrown outward along the ground.
        for j in 0..n / 3 {
            let (r1, r2) = (h(i + j, 31), h(i + j, 32));
            let f = (r1 + t * 0.3).rem_euclid(1.0);
            let rad = girth * (0.7 + 4.4 * f);
            let ang = r2 * TAU - t * 2.0 - f * 1.5;
            let (x, z) = (c.x + ang.cos() * rad, c.y + ang.sin() * rad);
            let p = Vec3::new(x, v.ground(x, z) + 0.25 + f * 0.5, z);
            let [r, g, b] = shaded(ang, 0.98, 0.3);
            let tangent = Vec3::new(-ang.sin(), 0.0, ang.cos()) * (1.5 + 2.0 * f);
            out.push(sprite(p, 0.9 + 1.7 * f, [r, g, b, life * 0.46 * (1.0 - f) * sstep(0.0, 0.1, f)], tangent, Vec3::ZERO, r1 * 5.0 + r2, WISP));
        }
        // Grit and scraps whirled round it.
        for j in 0..n / 5 {
            let (r1, r2, r3) = (h(i + j, 41), h(i + j, 42), h(i + j, 43));
            let f = (r1 + v.time * (0.1 + 0.1 * r3)).rem_euclid(1.0);
            let rad = girth * (1.0 + 3.0 * f) * (0.9 + 0.5 * r3);
            let ang = r2 * TAU + v.time * 4.0 / (0.6 + rad);
            let p = Vec3::new(c.x + ang.cos() * rad, gy + 0.2 + f * tall * 0.7, c.y + ang.sin() * rad);
            let len = v.at_least(0.14, 1.6);
            let tone = [col[0] * 0.5, col[1] * 0.46, col[2] * 0.42, life * 0.9 * (1.0 - f)];
            out.push(card(p, Vec3::new(ang.cos(), (v.time * 7.0 + r3 * 9.0).sin(), ang.sin()), v.time * 9.0 + r1 * 20.0, len, len * 0.7, tone));
        }
    }
}

/// What lies loose on a map's ground, for the terrain shader and for what
/// units throw up as they cross it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cover {
    Bare,
    Snow,
    Leaves,
    Sand,
    Ash,
    Grass,
}

impl Cover {
    pub fn of(look: &Look) -> Cover {
        match look.weather {
            Weather::Snow | Weather::Diamond => Cover::Snow,
            Weather::Leaves => Cover::Leaves,
            Weather::Dust => Cover::Sand,
            Weather::Ash => Cover::Ash,
            Weather::Seeds => Cover::Grass,
            Weather::Clear | Weather::Rain => Cover::Bare,
        }
    }
    /// The shader's number for it.
    pub fn code(self) -> f32 {
        self as u8 as f32
    }
}

static TRAIL_VER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Paint adds up, each time by less.
fn more(was: f32, k: f32) -> f32 {
    was + (255.0 - was) * k
}

/// What the match has done to the ground: a map-wide grid of four bytes a cell
/// that the shaders read. The first is not used: fresh tracks are too fine for
/// it (tracks.rs). The second is wear and dirt over metres: each pass adds a
/// little and it mends very slowly. The third is soot and oil. The fourth is
/// where vehicles went, which stays for a quarter of an hour and darkens where
/// many cross.
#[derive(Default)]
pub struct Trail {
    map: String,
    data: Vec<u8>,
    out: std::sync::Arc<Vec<u8>>,
    ver: u64,
    fade: f32,
    mend: f32,
    turn: u32,
    dice: u32,
    since: f32,
    dirty: bool,
}

impl Trail {
    pub const SIZE: usize = 1024;

    /// Start afresh on a new map.
    pub fn begin(&mut self, map: &str) {
        if self.map != map || self.data.len() != Self::SIZE * Self::SIZE * 4 {
            self.map = map.to_owned();
            self.data = vec![0; Self::SIZE * Self::SIZE * 4];
            self.mend = 0.0;
            self.dirty = true;
            self.since = 1.0;
        }
    }

    /// Nothing has happened here yet.
    pub fn clear(&mut self) {
        self.data.fill(0);
        self.dirty = true;
    }

    /// Wear the ground `r` metres round (x, z) on a map `half` metres from
    /// centre to edge; `depth` 0-1, `run` metres gone since the last.
    pub fn press(&mut self, half: f32, x: f32, z: f32, r: f32, depth: f32, run: f32) {
        if self.data.is_empty() {
            return;
        }
        let n = Self::SIZE as f32;
        let k = n / (half * 2.0);
        let (cx, cz, rr) = ((x + half) * k, (z + half) * k, (r * k).max(1.5));
        // A pass is many small steps: what each leaves is rounded up or down by chance.
        self.dice = self.dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let dice = (self.dice >> 16) as f32 / 65536.0;
        let add = |was: u8, k: f32| was.saturating_add((k + dice) as u8);
        for pz in (cz - rr - 1.0).floor().max(0.0) as usize..=((cz + rr + 1.0).ceil().min(n - 1.0).max(0.0) as usize) {
            for px in (cx - rr - 1.0).floor().max(0.0) as usize..=((cx + rr + 1.0).ceil().min(n - 1.0).max(0.0) as usize) {
                let d = ((px as f32 + 0.5 - cx).powi(2) + (pz as f32 + 0.5 - cz).powi(2)).sqrt();
                let at = (pz * Self::SIZE + px) * 4;
                let k = depth * (1.0 - sstep(rr * 0.3, rr + 0.7, d)) * run;
                if k <= 0.0 {
                    continue;
                }
                self.data[at + 1] = add(self.data[at + 1], k * 4.0);
                self.data[at + 3] = add(self.data[at + 3], k * 9.0).min(235).max(self.data[at + 3]);
                self.dirty = true;
            }
        }
    }

    /// Soot where something burnt at (x, z), `r` metres out. However much burns
    /// there, the ground stays lighter than the hulls and people on it.
    pub fn burn(&mut self, half: f32, x: f32, z: f32, r: f32) {
        self.blot(half, [x, z], r, 2, |was, k| was.max(255.0 * k.min(0.42)), |d| 0.62 * (1.0 - d * d));
    }

    /// Dirt trodden and driven round a building's walls, most of all where it
    /// is gone in and out of, with oil spilt there.
    pub fn lived_in(&mut self, half: f32, s: &crate::bases::Site) {
        let (sn, c) = s.yaw.sin_cos();
        let at = |x: f32, z: f32| [s.x + x * c + z * sn, s.z - x * sn + z * c];
        let front = if s.back { -s.hz } else { s.hz };
        let k = if s.done { 1.0 } else { 0.5 };
        let (cx, cz) = (s.x, s.z);
        // Bare along the walls, then patches that thin out over ten metres.
        self.paint(half, [cx, cz], s.hx.hypot(s.hz) + 11.0, 1, more, |wx, wz| {
            let (dx, dz) = (wx - cx, wz - cz);
            let out = ((dx * c - dz * sn).abs() - s.hx).max(0.0).hypot(((dx * sn + dz * c).abs() - s.hz).max(0.0));
            let n = crate::dressing::vnoise(wx * 0.17, wz * 0.17, 67) * 0.55 + crate::dressing::vnoise(wx * 0.45, wz * 0.45, 71) * 0.3 + crate::dressing::vnoise(wx * 1.3, wz * 1.3, 73) * 0.15;
            (1.0 - out / 11.0 + (n - 0.5) * 2.0).clamp(0.0, 1.0) * (1.0 - out / 11.0).max(0.0).sqrt() * 0.75 * k
        });
        if s.done && s.yard {
            self.blot(half, at(0.0, front), s.hx * 0.9 + 1.5, 1, more, |d| 0.4 * (1.0 - d));
            for (n, out) in [(1, 0.6), (2, 2.6), (3, -0.5)] {
                let h = |j: u32| crate::dressing::hash(s.x * 3.1 + n as f32, s.z * 1.7, j);
                let p = at((h(61) - 0.5) * s.hx * 1.3, front + out * front.signum());
                self.blot(half, p, 0.9 + 1.3 * h(62), 2, more, |d| 0.5 * (1.0 - d));
            }
        }
    }

    /// Lay a ragged patch on one of the grid's bytes; `k` by distance, 0 to 1.
    fn blot(&mut self, half: f32, [x, z]: [f32; 2], r: f32, byte: usize, on: impl Fn(f32, f32) -> f32, k: impl Fn(f32) -> f32) {
        self.paint(half, [x, z], r * 1.3, byte, on, |wx, wz| {
            let n = crate::dressing::vnoise(wx * 0.45, wz * 0.45, 71) * 0.6 + crate::dressing::vnoise(wx * 1.3, wz * 1.3, 73) * 0.4;
            let d = (wx - x).hypot(wz - z) / r + (n - 0.5) * 0.6;
            if d < 1.0 { k(d.max(0.0)) * (0.7 + 0.6 * n) } else { 0.0 }
        });
    }

    /// Paint one of the bytes within `r` metres; `k` by place, 0 to 1, `on`
    /// what comes of it on what is there.
    fn paint(&mut self, half: f32, [x, z]: [f32; 2], r: f32, byte: usize, on: impl Fn(f32, f32) -> f32, k: impl Fn(f32, f32) -> f32) {
        if self.data.is_empty() {
            return;
        }
        let per = Self::SIZE as f32 / (half * 2.0);
        let cell = |v: f32| ((v + half) * per).clamp(0.0, Self::SIZE as f32 - 1.0) as usize;
        for pz in cell(z - r)..=cell(z + r) {
            for px in cell(x - r)..=cell(x + r) {
                let (wx, wz) = ((px as f32 + 0.5) / per - half, (pz as f32 + 0.5) / per - half);
                let b = &mut self.data[(pz * Self::SIZE + px) * 4 + byte];
                *b = on(f32::from(*b), k(wx, wz).clamp(0.0, 1.0)) as u8;
                self.dirty = true;
            }
        }
    }

    /// Fade old marks; returns the grid for the renderer (version, data, size).
    pub fn frame(&mut self, dt: f32) -> (u64, std::sync::Arc<Vec<u8>>, u32) {
        self.fade += dt;
        self.since += dt;
        if self.fade > 0.6 {
            self.fade = 0.0;
            self.mend += 0.6;
            let mend = self.mend > 30.0;
            if mend {
                self.mend = 0.0;
            }
            self.turn = (self.turn + 1) % 6;
            let old = self.turn == 0;
            for c in self.data.chunks_exact_mut(4) {
                let was = u32::from_ne_bytes([c[0], c[1], c[2], c[3]]);
                if was == 0 {
                    continue;
                }
                if old {
                    c[3] = c[3].saturating_sub(1);
                }
                if mend {
                    c[1] = c[1].saturating_sub(1);
                    c[2] = c[2].saturating_sub(1);
                }
                self.dirty |= was != u32::from_ne_bytes([c[0], c[1], c[2], c[3]]);
            }
        }
        if self.dirty && self.since > 0.12 {
            self.out = std::sync::Arc::new(self.data.clone());
            self.ver = TRAIL_VER.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
            self.dirty = false;
            self.since = 0.0;
        }
        (self.ver, self.out.clone(), Self::SIZE as u32)
    }
}

/// Colours of what a unit throws up from this map's ground: for leaves the
/// three leaf colours, otherwise the loose stuff first.
pub fn kick_colours(look: &Look, w: &World) -> [[f32; 3]; 3] {
    match Cover::of(look) {
        Cover::Leaves => leaf_colours(look),
        Cover::Snow => [[0.95, 0.96, 1.0]; 3],
        Cover::Ash => [[0.2, 0.19, 0.19]; 3],
        _ => {
            let b = w.bio_rgb("base");
            [[b[0] * 0.6 + 0.3, b[1] * 0.6 + 0.25, b[2] * 0.6 + 0.18]; 3]
        }
    }
}

static DRIFT_VER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Something loose cover piles up against: a box at (x, z), half-sizes
/// (hx, hz), turned by `rot`.
#[derive(Clone, Copy)]
pub struct Block {
    pub x: f32,
    pub z: f32,
    pub hx: f32,
    pub hz: f32,
    pub rot: f32,
}

/// Where loose cover collects: blown against the windward side of
/// buildings, rocks and rises, caught in the eddy behind them, in gutters
/// along the roads and, for leaves, under the trees that dropped them. A
/// map-wide grid the terrain shader reads; rebuilt when buildings change.
#[derive(Default)]
pub struct Drifts {
    key: (String, u64),
    /// The part that never changes: terrain, scenery, civilian buildings.
    fixed: Vec<u8>,
    out: std::sync::Arc<Vec<u8>>,
    ver: u64,
}

impl Drifts {
    pub const SIZE: usize = 512;

    fn pile(grid: &mut [u8], half: f32, b: &Block, reach: f32, depth: f32) {
        let n = Self::SIZE as f32;
        let k = n / (half * 2.0);
        let r = b.hx.hypot(b.hz) + reach * 3.5;
        let (sn, cs) = b.rot.sin_cos();
        let cell = |v: f32| ((v + half) * k).clamp(0.0, n - 1.0) as usize;
        for pz in cell(b.z - r)..=cell(b.z + r) {
            for px in cell(b.x - r)..=cell(b.x + r) {
                let (wx, wz) = ((px as f32 + 0.5) / k - half - b.x, (pz as f32 + 0.5) / k - half - b.z);
                // Distance outside the box, in its own frame.
                let (lx, lz) = (wx * cs - wz * sn, wx * sn + wz * cs);
                let (ox, oz) = ((lx.abs() - b.hx).max(0.0), (lz.abs() - b.hz).max(0.0));
                let d = ox.hypot(oz);
                if d <= 0.0 {
                    continue;
                }
                // Deep against the face the wind blows on, a long thin tail
                // in the lee, little along the sides the wind scours.
                let len = wx.hypot(wz).max(0.01);
                let up = -(wx * WIND.x + wz * WIND.y) / len;
                let (weight, fall) = if up > 0.0 { (0.35 + 0.65 * up, reach) } else { (0.3 + 0.5 * up * up, reach * (1.0 + 2.2 * up * up)) };
                let val = (depth * weight * (-d / fall).exp() * 255.0) as u8;
                let c = &mut grid[pz * Self::SIZE + px];
                *c = (*c).max(val);
            }
        }
    }

    /// The grid for this frame (version, data, size). `blocks` are the
    /// buildings standing now, `stamp` changes when they do.
    pub fn frame(&mut self, map: &str, w: &World, look: &Look, stamp: u64, blocks: impl Fn() -> Vec<Block>) -> (u64, std::sync::Arc<Vec<u8>>, u32) {
        let n = Self::SIZE;
        if self.key.0 != map || self.fixed.len() != n * n {
            let mut g = vec![0u8; n * n];
            let half = w.half;
            let step = half * 2.0 / n as f32;
            // Rises the wind blows against, and the gutters beside roads.
            let sp = w.splat_size as usize;
            for pz in 0..n {
                for px in 0..n {
                    let (x, z) = ((px as f32 + 0.5) * step - half, (pz as f32 + 0.5) * step - half);
                    let here = w.height(x, z);
                    let rise = (w.height(x + WIND.x * 2.5, z + WIND.y * 2.5) - here).max((w.height(x - WIND.x * 2.0, z - WIND.y * 2.0) - here) * 0.6);
                    // Only at the foot: what climbs a slope slides back down it.
                    let level = 1.0 - sstep(0.25, 0.9, (here - w.height(x - WIND.x * 2.5, z - WIND.y * 2.5)).abs().min((here - w.height(x + WIND.x * 2.5, z + WIND.y * 2.5)).abs()));
                    let mut val = sstep(0.5, 2.2, rise) * 0.8 * level;
                    let road = |dx: f32, dz: f32| {
                        let (sx, sz) = ((((x + dx + half) / (half * 2.0)) * sp as f32).clamp(0.0, sp as f32 - 1.0) as usize, (((z + dz + half) / (half * 2.0)) * sp as f32).clamp(0.0, sp as f32 - 1.0) as usize);
                        w.splat[(sz * sp + sx) * 4 + 2] as f32 / 255.0
                    };
                    // A verge: road close by on the upwind side, none here.
                    let verge = (road(-WIND.x * 1.6, -WIND.y * 1.6).max(road(WIND.x * 1.2, WIND.y * 1.2)) - road(0.0, 0.0) * 1.5).clamp(0.0, 1.0);
                    val = val.max(verge * 0.5);
                    g[pz * n + px] = (val.clamp(0.0, 1.0) * 255.0) as u8;
                }
            }
            for p in &w.rocks {
                Self::pile(&mut g, half, &Block { x: p.x, z: p.z, hx: p.s * 0.55, hz: p.s * 0.55, rot: p.rot }, 0.9, 0.9);
            }
            for c in &w.civ {
                Self::pile(&mut g, half, &Block { x: c.x, z: c.z, hx: c.w * 0.5, hz: c.d * 0.5, rot: c.rot }, 1.5, 1.0);
            }
            // Leaves lie thickest under the trees that shed them, and
            // snow and sand bank up against every trunk.
            let leafy = Cover::of(look) == Cover::Leaves;
            let models = crate::assets3d::models();
            for (t, p) in &w.trees {
                let ty = w.tree_types.get(*t as usize).map_or("oak", String::as_str);
                let sheds = leafy && !matches!(ty, "pine" | "snowpine" | "palm" | "dead" | "scrub");
                if sheds {
                    let crown = models.get(&format!("tree:{ty}")).map_or(2.5, |mi| models.list[mi].radius) * p.s;
                    let k = n as f32 / (half * 2.0);
                    let (cx, cz) = (p.x + WIND.x * crown * 0.6, p.z + WIND.y * crown * 0.6);
                    let r = crown * 2.2;
                    let cell = |v: f32| ((v + half) * k).clamp(0.0, n as f32 - 1.0) as usize;
                    for pz in cell(cz - r)..=cell(cz + r) {
                        for px in cell(cx - r)..=cell(cx + r) {
                            let d = ((px as f32 + 0.5) / k - half - cx).hypot((pz as f32 + 0.5) / k - half - cz);
                            let val = (0.85 * (-(d / (crown * 1.05)).powi(2)).exp() * 255.0) as u8;
                            let c = &mut g[pz * n + px];
                            *c = (*c).max(val);
                        }
                    }
                } else {
                    Self::pile(&mut g, half, &Block { x: p.x, z: p.z, hx: 0.35, hz: 0.35, rot: 0.0 }, 0.8, 0.7);
                }
            }
            self.fixed = g;
            self.key = (map.to_owned(), u64::MAX);
        }
        if self.key.1 != stamp {
            let mut g = self.fixed.clone();
            for b in blocks() {
                Self::pile(&mut g, w.half, &b, 1.6, 1.0);
            }
            self.out = std::sync::Arc::new(g);
            self.ver = DRIFT_VER.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
            self.key.1 = stamp;
        }
        (self.ver, self.out.clone(), n as u32)
    }
}
