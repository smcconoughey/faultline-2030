//! Birds over the battlefield: gulls wheeling along the shore, crows sitting in
//! the woods until something passes beneath, geese going over in a V, vultures
//! turning on the desert heat and egrets over tropical water. Decoration only:
//! nothing here changes the match.
use crate::assets3d::World;
use crate::beasts::{rigs, Coat, Pose};
use crate::breeds::{FLYING, PERCHED};
use crate::paces::{ahead, wings, wrap};
use crate::view3d::Inst;
use glam::{EulerRot, Mat4, Quat, Vec2, Vec3};
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Gull,
    Crow,
    Vulture,
    Goose,
    Egret,
}

impl Kind {
    pub fn id(self) -> &'static str {
        match self {
            Kind::Gull => "gull",
            Kind::Crow => "crow",
            Kind::Vulture => "vulture",
            Kind::Goose => "goose",
            Kind::Egret => "egret",
        }
    }
    pub fn model(self) -> &'static str {
        match self {
            Kind::Gull => "life:gull",
            Kind::Crow => "life:crow",
            Kind::Vulture => "life:vulture",
            Kind::Goose => "life:goose",
            Kind::Egret => "life:egret",
        }
    }
    /// Speed (m/s), wing beats a second, share of the time gliding.
    fn flight(self) -> (f32, f32, f32) {
        match self {
            Kind::Gull => (7.5, 2.4, 0.6),
            Kind::Crow => (8.0, 3.4, 0.2),
            Kind::Vulture => (7.0, 1.3, 0.94),
            Kind::Goose => (12.0, 3.1, 0.0),
            Kind::Egret => (6.5, 2.2, 0.1),
        }
    }
    pub fn inst(self, base: Mat4, pose: &Pose, size: f32, flying: bool) -> Inst {
        let r = &rigs()[self.id()];
        let coat = Coat { a: 0xeceae2, b: 0xeceae2, what: 0, own: 0, worn: u32::from(if flying { FLYING } else { PERCHED }) };
        pose.inst(r, base * Mat4::from_scale(Vec3::splat(r.scale * size)), &coat, 0.8)
    }
}

/// One bird that goes where it likes: from its perch, through the air, and down
/// again somewhere.
#[derive(Clone, Copy)]
pub struct Flier {
    pub p: Vec3,
    pub yaw: f32,
    v: f32,
    climb: f32,
    bank: f32,
    beat: f32,
    power: f32,
    /// Feet down and wings held up against the fall.
    brake: f32,
}

impl Flier {
    pub fn new(p: Vec3, yaw: f32) -> Self {
        Flier { p, yaw, v: 1.0, climb: 1.5, bank: 0.0, beat: 0.0, power: 1.0, brake: 0.0 }
    }

    /// Towards `goal`; with `land` it comes down there, and says when it has.
    pub fn go(&mut self, kind: Kind, goal: Vec3, land: bool, dt: f32) -> bool {
        let (speed, hz, glide) = kind.flight();
        let to = goal - self.p;
        let far = to.x.hypot(to.z);
        if land && to.length() < 0.45 {
            self.p = goal;
            return true;
        }
        let rate = 1.5 + 9.0 / (far + 1.0);
        let turn = (wrap(to.x.atan2(to.z) - self.yaw) * 2.2).clamp(-rate, rate);
        self.yaw = wrap(self.yaw + turn * dt);
        let near = if land { 1.0 - (far / 7.0).min(1.0) } else { 0.0 };
        let v = speed * (1.0 - 0.78 * near);
        self.v += (v - self.v).clamp(-9.0 * dt, 6.0 * dt);
        let up = (to.y / (far / self.v.max(1.0)).max(0.35)).clamp(-3.4, 3.6);
        self.climb += (up - self.climb).clamp(-7.0 * dt, 7.0 * dt);
        let f = ahead(self.yaw);
        self.p += Vec3::new(f.x * self.v, self.climb, f.y * self.v) * dt;
        let blend = |a: &mut f32, to: f32, k: f32| *a += (to - *a) * (1.0 - (-k * dt).exp());
        blend(&mut self.bank, turn * self.v * 0.07, 5.0);
        blend(&mut self.brake, near * f32::from(u8::from(far < 3.0)), 6.0);
        let work = self.climb > 0.4 || self.v < speed * 0.7 || (self.beat * 0.11).sin() * 0.5 + 0.5 > glide;
        blend(&mut self.power, f32::from(u8::from(work)), 4.0);
        self.beat += dt * hz * (1.0 + 0.35 * (self.climb * 0.3).clamp(0.0, 1.0));
        false
    }

    pub fn inst(&self, kind: Kind, size: f32) -> Inst {
        let mut p = wings(self.beat, self.power, kind == Kind::Vulture, kind == Kind::Egret && self.brake < 0.3);
        p.wing[0] += 0.35 * self.brake;
        let pitch = -(self.climb * 0.11).clamp(-0.3, 0.4) - 0.7 * self.brake;
        let bob = -0.05 * (self.beat * TAU).sin() * self.power;
        let base = Mat4::from_rotation_translation(Quat::from_euler(EulerRot::YXZ, self.yaw, pitch, -self.bank), self.p + Vec3::Y * bob);
        kind.inst(base, &p, size, true)
    }
}

struct Sitter {
    fly: Flier,
    at: usize,
    /// Seconds until it takes off, and until it means to come down.
    wait: f32,
    air: f32,
    up: bool,
    n: u32,
}

enum Path {
    /// Circling a point, which drifts and comes back.
    Ring(Vec2, f32),
    /// Straight over the map every so often, each time on a new heading.
    Cross,
    /// Sitting about on these places, up when something comes.
    Roost(Vec<Vec3>, Vec<Sitter>),
}

struct Flock {
    kind: Kind,
    path: Path,
    home: Vec2,
    height: f32,
    n: usize,
    seed: u32,
    /// The flock's own clock, which runs faster when it is frightened.
    t: f32,
    fright: f32,
}

#[derive(Default)]
pub struct Life {
    map: String,
    flocks: Vec<Flock>,
}

/// What birds go by.
pub struct Sky<'a> {
    pub w: &'a World,
    pub dt: f32,
    /// Explosions going off now, and who is about on the ground, with their size.
    pub bangs: &'a [Vec3],
    pub army: &'a [(Vec2, f32)],
    pub dark: bool,
    /// Whether any of a ball may be on the screen.
    pub shown: &'a dyn Fn(Vec3, f32) -> bool,
    pub few: bool,
}

fn h(a: u32, b: u32) -> f32 {
    crate::dressing::hash(a as f32, b as f32, 233)
}

impl Life {
    fn settle(&mut self, id: &str, w: &World, ash: bool) {
        self.map = id.to_owned();
        self.flocks.clear();
        if ash {
            return;
        }
        let biome = w.info["biome"].as_str().unwrap_or("temperate").to_owned();
        let salt = id.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32)) % 9973;
        let size = (w.half / 100.0).clamp(1.0, 3.0);
        let mut add = |kind, path, home, height, n, seed: u32| self.flocks.push(Flock { kind, path, home, height, n, seed: salt + seed * 41, t: 40.0 * h(salt, seed), fright: 0.0 });
        let sit = |spots: Vec<Vec3>, n: usize, seed: u32| {
            let all = (0..n.min(spots.len())).map(|k| Sitter { fly: Flier::new(spots[k], h(seed, k as u32) * TAU), at: k, wait: 0.0, air: 0.0, up: false, n: seed * 16 + k as u32 }).collect();
            Path::Roost(spots, all)
        };
        // Shore points: water with dry land near it.
        let spot = |i: u32, k: u32| Vec2::new(h(salt + i, k) - 0.5, h(salt + i, k + 1) - 0.5) * w.half * 1.8;
        let mut shores: Vec<(Vec2, Vec2)> = Vec::new();
        for i in 0..400 {
            let p = spot(i, 1);
            if w.above(p.x, p.y) < -0.2 && shores.iter().all(|s| s.0.distance(p) > 60.0) {
                let dry = (0..6).map(|k| p + ahead(k as f32 * TAU / 6.0) * 14.0).find(|q| w.above(q.x, q.y) > 0.6);
                shores.extend(dry.map(|q| (p, q)));
            }
        }
        let wader = if biome == "tropical" { Kind::Egret } else { Kind::Gull };
        for (i, (p, dry)) in shores.iter().take((3.0 * size) as usize).enumerate() {
            let i = i as u32;
            let kind = if i % 2 == 1 { wader } else { Kind::Gull };
            add(kind, Path::Ring(*p, 13.0 + 8.0 * h(salt, 50 + i)), *p, 13.0, 4 + (h(salt, 60 + i) * 4.0) as usize, 10 + i);
            // And some standing on the edge of the water.
            let edge: Vec<Vec3> = (0..60)
                .filter_map(|k| {
                    let q = p.lerp(*dry, 0.3 + 0.7 * h(salt + i, 200 + k)) + ahead(h(salt + i, 300 + k) * TAU) * 7.0 * h(salt + i, 400 + k);
                    let y = w.above(q.x, q.y);
                    (0.05..0.8).contains(&y).then(|| Vec3::new(q.x, w.height(q.x, q.y), q.y))
                })
                .take(16)
                .collect();
            if edge.len() > 5 {
                add(kind, sit(edge, 4 + (h(salt, 65 + i) * 4.0) as usize, salt + 80 + i), *dry, 9.0, 8, 80 + i);
            }
        }
        if biome == "desert" {
            for i in 0..(1.5 * size) as u32 + 1 {
                let p = spot(900 + i, 3) * 0.8;
                add(Kind::Vulture, Path::Ring(p, 15.0 + 6.0 * h(salt, 70 + i)), p, 17.0, 3 + (i % 3) as usize, 30 + i);
            }
        }
        if w.trees.len() > 60 && biome != "desert" {
            let models = crate::assets3d::models();
            for i in 0..(3.0 * size) as u32 {
                let t = &w.trees[((h(salt + i * 7, 80) * w.trees.len() as f32) as usize).min(w.trees.len() - 1)].1;
                let c = Vec2::new(t.x, t.z);
                // Up in the crowns, near the top.
                let mut spots: Vec<Vec3> = w
                    .trees
                    .iter()
                    .filter(|t| c.distance(Vec2::new(t.1.x, t.1.z)) < 24.0)
                    .filter_map(|(t, p)| {
                        let ty = crate::flora::species(w, w.tree_types.get(*t as usize).map_or("oak", String::as_str), p.x, p.z);
                        let m = &models.list[models.get(&format!("tree:{ty}"))?];
                        let off = ahead(h((p.x * 9.0) as u32, 5) * TAU) * m.radius * p.s * 0.22;
                        Some(Vec3::new(p.x + off.x, p.y + m.top * p.s * 0.90, p.z + off.y))
                    })
                    .collect();
                spots.sort_by(|a, b| b.y.total_cmp(&a.y));
                spots.truncate(26);
                if spots.len() > 6 {
                    let kind = if biome == "tropical" { Kind::Egret } else { Kind::Crow };
                    add(kind, sit(spots, 5 + (h(salt, 90 + i) * 6.0) as usize, salt + 500 + i), c, 9.0, 11, 50 + i);
                }
            }
        }
        if matches!(biome.as_str(), "temperate" | "winter" | "steppe") {
            add(Kind::Goose, Path::Cross, Vec2::ZERO, 25.0, 9, 70);
        }
    }

    /// Every bird on the screen.
    pub fn birds(&mut self, id: &str, ash: bool, c: &Sky) -> Vec<(&'static str, Inst)> {
        let w = c.w;
        if self.map != id {
            self.settle(id, w, ash);
        }
        let dt = c.dt.min(0.1);
        let land = |p: Vec2| [(0.0, 0.0), (9.0, 0.0), (-9.0, 0.0), (0.0, 9.0), (0.0, -9.0)].iter().map(|o| w.height(p.x + o.0, p.y + o.1).max(w.still(p.x, p.y))).sum::<f32>() / 5.0;
        let mut out = Vec::new();
        for f in &mut self.flocks {
            f.fright = (f.fright - dt * 0.07).max(0.0);
            f.t += dt * (1.0 + 0.9 * f.fright);
            let kind = f.kind;
            let (speed, beat, glide) = kind.flight();
            let n = if c.few { f.n.div_ceil(2) } else { f.n };
            let s = f.seed;
            let bang = |at: Vec2, r: f32| c.bangs.iter().map(|b| Vec2::new(b.x, b.z)).find(|b| b.distance(at) < r);
            let (mid, dir) = match &mut f.path {
                Path::Ring(at, _) => {
                    // Vultures are drawn to a fight; the rest shy from it.
                    if kind == Kind::Vulture {
                        if let Some(b) = bang(*at, 110.0) {
                            *at += (b - *at).clamp_length_max(6.0);
                        }
                    } else if bang(*at, 38.0).is_some() {
                        f.fright = 1.0;
                    }
                    *at += (f.home - *at) * dt * 0.006;
                    (*at, Vec2::Y)
                }
                Path::Cross => {
                    let run = w.half * 3.2 + speed * 45.0;
                    let k = (f.t * speed / run) as u32;
                    let d = ahead(h(s + k, 1) * TAU);
                    let mid = d * (f.t * speed - run * k as f32 - w.half * 1.6) + Vec2::new(d.y, -d.x) * (h(s + k, 2) - 0.5) * w.half;
                    if mid.length() > w.half * 1.6 {
                        continue;
                    }
                    (mid, d)
                }
                Path::Roost(spots, all) => {
                    let mid = f.home;
                    let y = land(mid);
                    if !(c.shown)(Vec3::new(mid.x, y + 7.0, mid.y), 34.0) {
                        for b in all.iter_mut().filter(|b| b.up || b.wait > 0.0) {
                            b.air -= dt;
                            if b.air < -8.0 {
                                (b.up, b.wait) = (false, 0.0);
                                b.fly = Flier::new(spots[b.at], b.fly.yaw);
                            }
                        }
                        continue;
                    }
                    let shy = |p: Vec3, k: f32| {
                        let q = Vec2::new(p.x, p.z);
                        bang(q, 40.0 * k).is_some() || c.army.iter().any(|a| a.0.distance(q) < k * if a.1 > 1.0 { 13.0 } else { 5.0 })
                    };
                    let one = all.iter().any(|b| !b.up && shy(b.fly.p, 1.0));
                    let taken: Vec<usize> = all.iter().filter(|b| !b.up).map(|b| b.at).collect();
                    let turn = if s % 2 == 0 { 1.0 } else { -1.0 };
                    for (i, b) in all.iter_mut().take(n).enumerate() {
                        let (r1, r2) = (h(b.n, 11), h(b.n, 12));
                        if !b.up {
                            if one && b.wait <= 0.0 {
                                // One goes and all go, not quite together.
                                b.wait = 0.02 + 0.7 * r1 * r1;
                            } else if b.wait > 0.0 {
                                b.wait -= dt;
                                if b.wait <= 0.0 {
                                    let from = b.fly.p;
                                    let near = c.army.iter().map(|a| a.0).min_by(|a, q| a.distance(mid).total_cmp(&q.distance(mid))).unwrap_or(mid - Vec2::Y);
                                    let off = Vec2::new(from.x, from.z) - near;
                                    b.fly = Flier::new(from, off.x.atan2(off.y) + (r2 - 0.5) * 1.6);
                                    (b.up, b.air) = (true, 9.0 + 7.0 * h(b.n, 13));
                                }
                            }
                        }
                        let size = 0.92 + 0.16 * r2;
                        if b.up {
                            b.air -= dt;
                            let goal = if b.air > 0.0 {
                                let r = 9.0 + 8.0 * r1;
                                let q = mid + ahead(f.t * turn * speed / r * 0.9 + r2 * 2.0) * r;
                                Vec3::new(q.x, y + f.height + 3.0 + 4.0 * h(b.n, 14), q.y)
                            } else {
                                if b.air + dt > 0.0 || shy(spots[b.at], 1.6) {
                                    let k = (h(b.n, (f.t * 7.0) as u32) * spots.len() as f32) as usize % spots.len();
                                    let to = (0..spots.len()).map(|j| (k + j) % spots.len()).find(|j| !taken.contains(j) && !shy(spots[*j], 2.0));
                                    b.at = to.unwrap_or(b.at);
                                    if to.is_none() {
                                        b.air = 4.0;
                                    }
                                }
                                spots[b.at]
                            };
                            if b.fly.go(kind, goal, b.air <= 0.0, dt) {
                                (b.up, b.wait) = (false, 0.0);
                            }
                            out.push((kind.model(), b.fly.inst(kind, size)));
                        } else {
                            // Looking about, and now and then a peck or a preen.
                            let mut p = Pose::default();
                            let k = (f.t * 0.6 + r1 * 40.0).floor();
                            p.side = [0.0, 0.6 * (h(b.n, k as u32) - 0.5), 1.8 * (h(b.n, k as u32) - 0.5), 0.0];
                            if h(b.n, k as u32 + 7) > 0.8 && !c.dark {
                                p.neck = [0.4, 0.5, 0.5, 0.0];
                            }
                            p.tail[0] = 0.12 * (f.t * 3.0 + i as f32).sin();
                            let base = Mat4::from_rotation_translation(Quat::from_rotation_y(b.fly.yaw) * Quat::from_rotation_x(if kind == Kind::Egret { 0.0 } else { -0.22 }), b.fly.p);
                            out.push((kind.model(), kind.inst(base, &p, size, false)));
                        }
                    }
                    continue;
                }
            };
            let ground = land(mid);
            if !(c.shown)(Vec3::new(mid.x, ground + f.height + 5.0, mid.y), 40.0) || c.dark && kind == Kind::Vulture {
                continue;
            }
            for i in 0..n as u32 {
                let (r1, r2, r3) = (h(s + i, 11), h(s + i, 12), h(s + i, 13));
                let (at, way, bank) = match &f.path {
                    Path::Ring(c, r) => {
                        let r = r * (0.55 + 0.6 * r1) * (1.0 + 0.5 * f.fright);
                        let turn = if s % 2 == 0 { 1.0 } else { -1.0 };
                        let a = r2 * TAU + turn * f.t * speed / r;
                        let c = *c + ahead(f.t * 0.11 + r3 * TAU) * r * 0.35;
                        // Leaning in as hard as the turn is tight.
                        (c + ahead(a) * r, ahead(a + turn * TAU / 4.0), -turn * (speed * speed / r / 9.8).atan() * 1.15)
                    }
                    _ => {
                        let (row, side) = (i.div_ceil(2) as f32, if i % 2 == 0 { 1.0 } else { -1.0 });
                        let off = Vec2::new(dir.y, -dir.x) * side * row * 2.1 - dir * row * 2.0;
                        (mid + off + ahead(f.t * 0.7 + r1 * TAU) * 0.25, dir, 0.0)
                    }
                };
                let y = ground + f.height + r2 * if kind == Kind::Vulture { 9.0 } else { 3.0 } + (f.t * 0.45 + r3 * TAU).sin() * 1.1 + 9.0 * f.fright;
                // Beat for a while, then hold the wings out.
                let rest = ((f.t * 0.33 + r1 * TAU).sin() * 0.5 + 0.5 - (1.0 - glide)) * 6.0;
                let power = 1.0 - rest.clamp(0.0, 1.0) * (1.0 - f.fright);
                let p = f.t * beat * (0.92 + 0.16 * r2) + r3;
                let mut pose = wings(p, power, kind == Kind::Vulture, kind == Kind::Egret);
                pose.wing[0] += 0.04 * (f.t * 2.0 + r1 * 9.0).sin();
                pose.side[2] = 0.35 * (f.t * 0.6 + r2 * 20.0).sin();
                let size = 0.92 + 0.16 * r1;
                let q = Quat::from_euler(EulerRot::YXZ, way.x.atan2(way.y), -0.03, bank);
                let base = Mat4::from_rotation_translation(q, Vec3::new(at.x, y - 0.06 * (p * TAU).sin() * power, at.y));
                out.push((kind.model(), kind.inst(base, &pose, size, true)));
            }
        }
        out
    }
}
