//! Sheep, cattle, goats, camels and reindeer out on the open ground. They
//! graze, wander and run from guns and hulls. Decoration only, like `city.rs`:
//! they go by what the viewer can see and change nothing in the match.
use crate::assets3d::{Models, World};
use crate::city::{Piece, Scene};
use crate::fx::Fx;
use crate::props::Mesh;
use glam::{Mat4, Vec2, Vec3};
use std::f32::consts::TAU;

/// Models with the head down and up, size, how many graze together, how far
/// apart, walking and running pace.
type Kind = ([&'static str; 2], f32, (u32, u32), f32, f32, f32);
const SHEEP: Kind = (["env:sheep_down", "env:sheep"], 1.0, (9, 16), 1.9, 0.5, 5.2);
const CATTLE: Kind = (["env:cow_down", "env:cow"], 1.0, (5, 9), 3.4, 0.5, 5.6);
const GOATS: Kind = (["env:goat_down", "env:goat"], 1.0, (6, 11), 2.0, 0.6, 6.0);
const CAMELS: Kind = (["env:camel_down", "env:camel"], 1.0, (4, 7), 4.0, 0.7, 6.6);
const DEER: Kind = (["env:deer_down", "env:deer"], 1.0, (6, 10), 2.8, 0.7, 8.0);

struct Beast {
    p: Vec2,
    /// Where it looks and where it is off to.
    yaw: f32,
    to: Vec2,
    /// Seconds until it thinks of something else, and of fright left.
    rest: f32,
    fear: f32,
    up: bool,
    speed: f32,
    step: f32,
    size: f32,
    hue: f32,
    n: u32,
}

struct Herd {
    kind: Kind,
    home: Vec2,
    all: Vec<Beast>,
}

#[derive(Default)]
pub struct Herds {
    map: String,
    heard: f32,
    list: Vec<Herd>,
}

fn hash(a: u32, b: u32) -> f32 {
    crate::dressing::hash(a as f32, b as f32, 2203)
}
fn way(a: f32) -> Vec2 {
    Vec2::new(a.sin(), a.cos())
}

/// Ground an animal would walk on.
fn firm(w: &World, p: Vec2) -> bool {
    let y = w.height(p.x, p.y);
    p.abs().max_element() < w.half - 6.0 && w.above(p.x, p.y) > 0.5 && (w.height(p.x + 1.2, p.y) - y).abs().max((w.height(p.x, p.y + 1.2) - y).abs()) < 0.5 && !w.civ.iter().any(|c| p.distance(Vec2::new(c.x, c.z)) < (c.w + c.d) * 0.36 + 1.5)
}

impl Herds {
    pub fn begin(&mut self, id: &str, w: &World) {
        if self.map == id {
            return;
        }
        *self = Herds { map: id.to_owned(), ..Herds::default() };
        let kinds: &[Kind] = match w.info["biome"].as_str().unwrap_or("temperate") {
            "desert" => &[CAMELS, GOATS],
            "steppe" => &[SHEEP, CATTLE, GOATS],
            "winter" | "arctic" => &[DEER],
            "tropical" => &[GOATS, CATTLE],
            _ => &[SHEEP, CATTLE],
        };
        if id == "sanfrancisco" {
            return;
        }
        let roads = crate::land::joined(id, w);
        let fields = crate::roadside::fields(w, &roads);
        let scars = crate::scars::of(id);
        let salt = id.bytes().fold(7u32, |a, b| a.wrapping_mul(33).wrapping_add(u32::from(b))) % 9973;
        let most = ((w.half * 2.0 / 62.0).powi(2) as usize).clamp(2, 16);
        for i in 0..900u32 {
            if self.list.len() >= most {
                break;
            }
            let home = Vec2::new(hash(i, salt) * 2.0 - 1.0, hash(i, salt + 1) * 2.0 - 1.0) * (w.half - 14.0);
            let open = (0..8).map(|k| home + way(k as f32 * TAU / 8.0) * 7.0).chain([home]).all(|p| firm(w, p) && !fields.iter().any(|f| f.at(p.x, p.y).2 > -1.0) && !roads.iter().any(|r| r.edge(p.x, p.y) > -1.0) && !crate::dressing::paved(w, p.x, p.y));
            if !open
                || crate::scars::clear(&scars, home.x, home.y) < 26.0
                || w.starts.iter().any(|s| home.distance((*s).into()) < 46.0)
                || w.keepouts.iter().any(|k| home.distance(Vec2::new(k.0, k.1)) < k.2 + 9.0)
                || w.trees.iter().filter(|t| home.distance(Vec2::new(t.1.x, t.1.z)) < 8.0).count() > 2
                || self.list.iter().any(|h| h.home.distance(home) < 42.0)
            {
                continue;
            }
            let kind = kinds[self.list.len() % kinds.len()];
            let n = kind.2 .0 + (hash(i, salt + 2) * (kind.2 .1 - kind.2 .0 + 1) as f32) as u32;
            let all = (0..n)
                .map(|k| {
                    // Loose, and never two on one spot.
                    let r = kind.3 * (0.6 + k as f32).sqrt();
                    let p = home + way(k as f32 * 2.4 + hash(i, k + 40)) * r;
                    Beast { p, yaw: hash(i, k + 60) * TAU, to: p, rest: hash(i, k + 80) * 9.0, fear: 0.0, up: k % 4 == 0, speed: 0.0, step: hash(k, i) * TAU, size: 0.88 + 0.24 * hash(i, k + 100), hue: hash(i, k + 120), n: i * 64 + k }
                })
                .filter(|b: &Beast| firm(w, b.p))
                .collect();
            if std::env::var_os("FL_COUNT").is_some() {
                eprintln!("FL_COUNT herd {} {:.0},{:.0}", kind.0[1], home.x, home.y);
            }
            self.list.push(Herd { kind, home, all });
        }
    }

    pub fn graze(&mut self, c: &Scene) {
        if c.dt <= 0.0 {
            return;
        }
        let dt = c.dt.min(0.1);
        let bangs: Vec<Vec2> = c.shots.iter().filter(|s| s.2 > self.heard).map(|s| Vec2::new(s.0, s.1)).collect();
        self.heard = c.time;
        for h in &mut self.list {
            let (_, _, _, gap, walk, run) = h.kind;
            let scare = bangs.iter().copied().filter(|b| b.distance(h.home) < 48.0).chain(c.army.iter().filter(|a| a.1 > 1.0).map(|a| a.0).filter(|a| a.distance(h.home) < 26.0)).min_by(|a, b| a.distance_squared(h.home).total_cmp(&b.distance_squared(h.home)));
            if let Some(s) = scare {
                // All of them the same way, off to somewhere quieter.
                let off = (h.home - s).normalize_or(Vec2::X);
                let to = [0.0f32, 0.6, -0.6, 1.2, -1.2].into_iter().map(|a| h.home + Vec2::from_angle(a).rotate(off) * 26.0).find(|p| firm(c.w, *p) && !c.built.iter().any(|b| b.distance(*p) < 16.0));
                if let Some(to) = to {
                    let by = to - h.home;
                    h.home = to;
                    for b in &mut h.all {
                        (b.to, b.fear, b.rest) = (b.p + by * (0.85 + 0.3 * hash(b.n, 3)), 6.0, 2.0 + 5.0 * hash(b.n, 5));
                    }
                }
            }
            let spots: Vec<Vec2> = h.all.iter().map(|b| b.p).collect();
            for (i, b) in h.all.iter_mut().enumerate() {
                b.fear = (b.fear - dt).max(0.0);
                b.rest -= dt;
                let gone = b.to - b.p;
                let want = if gone.length() < 0.4 { 0.0 } else if b.fear > 0.0 { run * (0.85 + 0.3 * hash(b.n, 7)) } else if gone.length() > 14.0 { walk * 3.0 } else { walk };
                b.speed += (want - b.speed).clamp(-9.0 * dt, 7.0 * dt);
                if b.speed > 0.05 && gone.length() > 0.05 {
                    let aim = gone.x.atan2(gone.y);
                    let turn = (aim - b.yaw + TAU * 1.5).rem_euclid(TAU) - TAU * 0.5;
                    b.yaw += turn.clamp(-3.4 * dt, 3.4 * dt);
                    let on = b.p + way(b.yaw) * b.speed * dt;
                    // Round whatever is in the way, or stop and think again.
                    if firm(c.w, on) && !c.built.iter().any(|q| q.distance(on) < 5.0) {
                        b.p = on;
                    } else {
                        b.to = b.p;
                    }
                    b.step += dt * b.speed * 2.4;
                }
                for (j, q) in spots.iter().enumerate() {
                    let d = b.p - *q;
                    if j != i && d.length_squared() < (gap * 0.55).powi(2) {
                        b.p += d.normalize_or(way(b.yaw)) * dt * 0.8;
                    }
                }
                if b.rest <= 0.0 {
                    let t = (c.time * 3.0) as u32;
                    b.rest = 4.0 + 9.0 * hash(b.n, t);
                    b.up = hash(b.n, t + 1) < 0.3;
                    if hash(b.n, t + 2) < 0.55 {
                        b.to = h.home + way(hash(b.n, t + 3) * TAU) * gap * 3.0 * hash(b.n, t + 4).sqrt();
                    }
                }
            }
        }
    }

    pub fn pieces(&self, c: &Scene, fx: &mut Fx) -> Vec<Piece> {
        let mut out = Vec::new();
        for h in &self.list {
            for b in h.all.iter().filter(|b| (c.sees)(b.p.x, b.p.y)) {
                let running = (b.speed / 4.0).min(1.0);
                let hop = (b.step.sin().abs() * 0.16 * running, b.step.cos() * 0.13 * running);
                let y = (c.ground)(b.p.x, b.p.y);
                let ahead = (c.ground)(b.p.x + b.yaw.sin(), b.p.y + b.yaw.cos()) - y;
                let up = b.up || b.speed > 0.8;
                let base = Mat4::from_translation(Vec3::new(b.p.x, y + hop.0, b.p.y)) * Mat4::from_rotation_y(b.yaw) * Mat4::from_rotation_x(-ahead.atan() + hop.1) * Mat4::from_scale(Vec3::splat(h.kind.1 * b.size));
                // White ones, black ones, and everything a farmer breeds between.
                let k = if b.hue > 0.88 { 0.32 } else { 0.8 + 0.28 * b.hue };
                out.push(Piece { model: h.kind.0[usize::from(up)], base, tint: [k, k * 0.985, k * 0.95], moving: 0.0 });
                fx.contact(Vec3::new(b.p.x, y, b.p.y), b.yaw, [0.3, -0.6, 0.6], 0.0, 0.4);
            }
        }
        out
    }
}

/// Trunk, neck, head and legs from a few numbers: length and height of the
/// trunk, its half width, leg length, neck length, head size.
struct Shape {
    len: f32,
    deep: f32,
    wide: f32,
    leg: f32,
    neck: f32,
    head: f32,
    coat: u32,
    face: u32,
    shank: u32,
}

/// A rounded body: rings of eight round the trunk, smaller at both ends.
fn trunk(m: &mut Mesh, s: &Shape, wool: f32, col: impl Fn(usize, usize) -> u32) {
    let y = s.leg + s.deep * 0.5;
    let rings = [(-0.5f32, 0.55f32), (-0.4, 0.9), (-0.12, 1.0), (0.18, 0.98), (0.4, 0.92), (0.5, 0.6)];
    let mut verts = Vec::new();
    for (r, (z, k)) in rings.iter().enumerate() {
        for i in 0..8 {
            let a = i as f32 / 8.0 * TAU;
            let k = k * (1.0 + wool * (((i * 3 + r * 5) % 4) as f32 - 1.5));
            let n = Vec3::new(a.cos(), a.sin(), z * 1.2);
            verts.push((Vec3::new(a.cos() * s.wide * k, y + a.sin() * s.deep * 0.5 * k, z * s.len), n.normalize(), col(r, i)));
        }
    }
    let mut tris = Vec::new();
    for r in 0..rings.len() - 1 {
        for i in 0..8 {
            let (a, b, j) = (r * 8, r * 8 + 8, (i + 1) % 8);
            tris.extend([[a + i, b + j, b + i], [a + i, a + j, b + j]]);
        }
    }
    let n = rings.len() * 8;
    verts.push((Vec3::new(0.0, y, -s.len * 0.53), -Vec3::Z, col(0, 0)));
    verts.push((Vec3::new(0.0, y, s.len * 0.53), Vec3::Z, col(5, 0)));
    for i in 0..8 {
        let j = (i + 1) % 8;
        tris.push([n, j, i]);
        tris.push([n + 1, n - 8 + i, n - 8 + j]);
    }
    m.shell(&verts, &tris, 240, 0);
}

fn beast(s: &Shape, wool: f32, up: bool, col: impl Fn(usize, usize) -> u32) -> Mesh {
    let mut m = Mesh::default();
    trunk(&mut m, s, wool, col);
    let y = s.leg + s.deep * 0.5;
    for (x, z) in [(-1.0f32, 0.36f32), (1.0, 0.33), (-1.0, -0.36), (1.0, -0.39)] {
        m.cube(Vec3::new(x * s.wide * 0.6, (y - 0.05) * 0.5, z * s.len), Vec3::new(s.wide * 0.34, y, s.wide * 0.36), 0.0, 0.0, s.shank, 235, 0, 0, 0);
    }
    let from = Vec3::new(0.0, y + s.deep * 0.18, s.len * 0.44);
    let to = if up { from + Vec3::new(0.0, s.neck * 0.8, s.neck * 0.62) } else { Vec3::new(0.0, s.head * 0.42, from.z + s.neck * 0.62) };
    crate::marks::beam(&mut m, from, to, s.wide * 0.8, s.coat);
    let tilt = if up { 0.25 } else { 0.95 };
    let nose = Vec3::new(0.0, -(tilt as f32).sin(), (tilt as f32).cos());
    m.cube(to + nose * s.head * 0.35, Vec3::new(s.head * 0.52, s.head * 0.56, s.head * 1.15), 0.0, tilt, s.face, 235, 0, 0, 0);
    for e in [-1.0f32, 1.0] {
        m.cube(to + Vec3::new(e * s.head * 0.42, s.head * 0.2, -0.02), Vec3::new(s.head * 0.42, s.head * 0.1, s.head * 0.22), 0.0, 0.0, s.face, 235, 0, 0, 0);
    }
    m.cube(Vec3::new(0.0, y + s.deep * 0.05, -s.len * 0.56), Vec3::new(0.06, s.deep * 0.75, 0.06), 0.0, 0.1, s.shank, 235, 0, 0, 0);
    m
}

pub fn add_models(out: &mut Models) {
    for up in [false, true] {
        let id = |n: &str| format!("env:{n}{}", if up { "" } else { "_down" });
        let s = Shape { len: 1.25, deep: 0.72, wide: 0.37, leg: 0.42, neck: 0.4, head: 0.34, coat: 0xd8d2c2, face: 0x3a342e, shank: 0x3a342e };
        beast(&s, 0.045, up, |r, i| [0xded8c8, 0xd2cbba, 0xe6e0d2][(r * 3 + i) % 3]).into_model(out, &id("sheep"));
        let s = Shape { len: 2.05, deep: 0.95, wide: 0.43, leg: 0.68, neck: 0.7, head: 0.46, coat: 0x6a4630, face: 0xe4ded2, shank: 0x5a3c2a };
        beast(&s, 0.0, up, |r, i| if (r * 5 + i * 3) % 7 < 3 { 0xe4ded2 } else { 0x6e4830 }).into_model(out, &id("cow"));
        let s = Shape { len: 1.1, deep: 0.5, wide: 0.24, leg: 0.5, neck: 0.45, head: 0.3, coat: 0xa88a66, face: 0x8a6c4c, shank: 0x6e563e };
        let mut m = beast(&s, 0.0, up, |r, _| if r < 3 { 0xd6ccb8 } else { 0xa88a66 });
        if up {
            for e in [-1.0f32, 1.0] {
                crate::marks::beam(&mut m, Vec3::new(e * 0.07, 1.3, 0.78), Vec3::new(e * 0.15, 1.52, 0.6), 0.05, 0x5a5044);
            }
        }
        m.into_model(out, &id("goat"));
        let s = Shape { len: 2.0, deep: 0.95, wide: 0.42, leg: 1.1, neck: 1.2, head: 0.4, coat: 0xb8935f, face: 0xb08a58, shank: 0xa07c50 };
        let mut m = beast(&s, 0.0, up, |r, _| if r % 2 == 0 { 0xbc9762 } else { 0xb28c58 });
        m.cyl(0.0, -0.1, 1.85, 2.5, 0.42, 0.12, 9, 0xa88350, 240, 0, 0);
        m.into_model(out, &id("camel"));
        let s = Shape { len: 1.55, deep: 0.65, wide: 0.29, leg: 0.72, neck: 0.62, head: 0.34, coat: 0xc8bda8, face: 0x6a5a4a, shank: 0x5c4e40 };
        let mut m = beast(&s, 0.0, up, |r, _| if r > 3 { 0xcfc6b4 } else { 0x7a6856 });
        let (y, z) = if up { (1.72, 1.12) } else { (0.5, 1.02) };
        for e in [-1.0f32, 1.0] {
            let (a, b) = (Vec3::new(e * 0.08, y, z), Vec3::new(e * 0.36, y + 0.48, z - 0.28));
            crate::marks::beam(&mut m, a, b, 0.05, 0x8a7a64);
            crate::marks::beam(&mut m, b, b + Vec3::new(e * 0.02, 0.3, 0.24), 0.045, 0x8a7a64);
            crate::marks::beam(&mut m, a.lerp(b, 0.5), a.lerp(b, 0.5) + Vec3::new(e * 0.05, 0.22, 0.24), 0.04, 0x8a7a64);
        }
        m.into_model(out, &id("deer"));
    }
}
