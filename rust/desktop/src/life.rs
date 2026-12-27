//! Birds over the battlefield: gulls wheeling along the shore, crows working
//! from wood to wood, geese passing over in a V, kites circling on the desert
//! heat and egrets over tropical water. Explosions put them up. Decoration
//! only: nothing here reads or changes the match.
use crate::assets3d::World;
use glam::{Mat4, Vec2, Vec3};
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Gull,
    Crow,
    Kite,
    Goose,
    Egret,
}

impl Kind {
    fn model(self) -> &'static str {
        match self {
            Kind::Gull => "life:gull",
            Kind::Crow => "life:crow",
            Kind::Kite => "life:kite",
            Kind::Goose => "life:goose",
            Kind::Egret => "life:egret",
        }
    }
    /// Speed (m/s), wing beats a second, how far the wings swing, share of the time gliding.
    fn flight(self) -> (f32, f32, f32, f32) {
        match self {
            Kind::Gull => (7.5, 2.3, 0.55, 0.55),
            Kind::Crow => (8.0, 3.3, 0.7, 0.15),
            Kind::Kite => (6.0, 1.6, 0.45, 0.88),
            Kind::Goose => (12.0, 3.0, 0.6, 0.0),
            Kind::Egret => (6.5, 1.9, 0.7, 0.1),
        }
    }
}

enum Path {
    /// Circling a point.
    Ring(Vec2, f32),
    /// Round and round a closed curve through these points.
    Loop(Vec<Vec2>, f32),
    /// Straight over the map every so often, each time on a new heading.
    Cross,
}

struct Flock {
    kind: Kind,
    path: Path,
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

/// One bird this frame: its model, where it is and how its wings are held.
pub struct Bird {
    pub model: &'static str,
    pub base: Mat4,
    /// Inner and outer wing angles, up positive.
    pub wing: [f32; 2],
}

impl Bird {
    pub fn part(&self, name: &str) -> Option<Mat4> {
        let [a, b] = self.wing;
        Some(match name {
            "wl" => Mat4::from_rotation_z(a),
            "wr" => Mat4::from_rotation_z(-a),
            "tl" => Mat4::from_rotation_z(b),
            "tr" => Mat4::from_rotation_z(-b),
            _ => return None,
        })
    }
}

fn h(a: u32, b: u32) -> f32 {
    crate::dressing::hash(a as f32, b as f32, 233)
}

fn heading(a: f32) -> Vec2 {
    Vec2::new(a.sin(), a.cos())
}

/// Point and direction along a closed curve through `p`, `u` in 0-1.
fn curve(p: &[Vec2], u: f32) -> (Vec2, Vec2) {
    let n = p.len();
    let f = u.rem_euclid(1.0) * n as f32;
    let (i, t) = (f as usize % n, f.fract());
    let [a, b, c, d] = [p[(i + n - 1) % n], p[i], p[(i + 1) % n], p[(i + 2) % n]];
    let (k1, k2, k3) = (c - a, a * 2.0 - b * 5.0 + c * 4.0 - d, (b - c) * 3.0 + d - a);
    ((b * 2.0 + k1 * t + k2 * t * t + k3 * t * t * t) * 0.5, (k1 + k2 * 2.0 * t + k3 * 3.0 * t * t) * 0.5)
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
        let mut add = |kind, path, height, n, seed: u32| self.flocks.push(Flock { kind, path, height, n, seed: salt + seed * 41, t: 40.0 * h(salt, seed), fright: 0.0 });
        // Shore points: water with dry land near it.
        let spot = |i: u32, k: u32| Vec2::new(h(salt + i, k) - 0.5, h(salt + i, k + 1) - 0.5) * w.half * 1.8;
        let mut shores: Vec<Vec2> = Vec::new();
        for i in 0..400 {
            let p = spot(i, 1);
            if w.above(p.x, p.y) < -0.2 && (0..6).any(|k| { let q = p + heading(k as f32 * TAU / 6.0) * 14.0; w.above(q.x, q.y) > 0.6 }) && shores.iter().all(|s| s.distance(p) > 60.0) {
                shores.push(p);
            }
        }
        let wader = if biome == "tropical" { Kind::Egret } else { Kind::Gull };
        for (i, p) in shores.iter().take((3.0 * size) as usize).enumerate() {
            let kind = if i % 2 == 1 { wader } else { Kind::Gull };
            add(kind, Path::Ring(*p, 13.0 + 8.0 * h(salt, 50 + i as u32)), 13.0, 4 + (h(salt, 60 + i as u32) * 4.0) as usize, 10 + i as u32);
        }
        if biome == "desert" {
            for i in 0..(1.5 * size) as u32 + 1 {
                add(Kind::Kite, Path::Ring(spot(900 + i, 3) * 0.8, 17.0 + 7.0 * h(salt, 70 + i)), 20.0, 2 + (i % 2) as usize, 30 + i);
            }
        }
        if w.trees.len() > 60 && biome != "desert" {
            for i in 0..(1.6 * size) as u32 {
                let tree = |k: u32| { let t = &w.trees[((h(salt + i * 7, 80 + k) * w.trees.len() as f32) as usize).min(w.trees.len() - 1)].1; Vec2::new(t.x, t.z) };
                let pts: Vec<Vec2> = (0..5).map(tree).collect();
                let len = pts.iter().enumerate().map(|(k, p)| p.distance(pts[(k + 1) % pts.len()])).sum::<f32>().max(60.0);
                add(Kind::Crow, Path::Loop(pts, len), 11.0, 5 + (h(salt, 90 + i) * 5.0) as usize, 50 + i);
            }
        }
        if matches!(biome.as_str(), "temperate" | "winter" | "steppe") {
            add(Kind::Goose, Path::Cross, 25.0, 9, 70);
        }
    }

    /// Where every bird is. `bangs` are explosions going off now.
    pub fn birds(&mut self, id: &str, w: &World, ash: bool, dt: f32, bangs: &[Vec3], few: bool) -> Vec<Bird> {
        if self.map != id {
            self.settle(id, w, ash);
        }
        let land = |p: Vec2| [(0.0, 0.0), (9.0, 0.0), (-9.0, 0.0), (0.0, 9.0), (0.0, -9.0)].iter().map(|o| w.height(p.x + o.0, p.y + o.1).max(w.still(p.x, p.y))).sum::<f32>() / 5.0;
        let mut out = Vec::new();
        for f in &mut self.flocks {
            f.fright = (f.fright - dt * 0.07).max(0.0);
            f.t += dt * (1.0 + 0.9 * f.fright);
            let (speed, beat, swing, glide) = f.kind.flight();
            let n = if few { f.n.div_ceil(2) } else { f.n };
            let s = f.seed;
            // The middle of the flock, its way and its speed along it.
            let (mid, dir) = match &f.path {
                Path::Ring(c, _) => (*c, Vec2::Y),
                Path::Loop(p, len) => {
                    let (at, d) = curve(p, f.t * speed / len);
                    (at, d.normalize_or(Vec2::Y))
                }
                Path::Cross => {
                    let run = w.half * 3.2 + speed * 45.0;
                    let k = (f.t * speed / run) as u32;
                    let a = h(s + k, 1) * TAU;
                    let d = heading(a);
                    (d * (f.t * speed - run * k as f32 - w.half * 1.6) + Vec2::new(d.y, -d.x) * (h(s + k, 2) - 0.5) * w.half, d)
                }
            };
            if matches!(f.path, Path::Cross) && mid.length() > w.half * 1.6 {
                continue;
            }
            if bangs.iter().any(|b| Vec2::new(b.x, b.z).distance(mid) < 38.0) {
                f.fright = 1.0;
            }
            for i in 0..n as u32 {
                let (r1, r2, r3) = (h(s + i, 11), h(s + i, 12), h(s + i, 13));
                let (at, way, bank) = match &f.path {
                    Path::Ring(c, r) => {
                        let r = r * (0.55 + 0.6 * r1) * (1.0 + 0.5 * f.fright);
                        let turn = if s % 2 == 0 { 1.0 } else { -1.0 };
                        let a = r2 * TAU + turn * f.t * speed / r;
                        let c = *c + heading(f.t * 0.11 + r3 * TAU) * r * 0.35;
                        (c + heading(a) * r, heading(a + turn * TAU / 4.0), turn * 0.42)
                    }
                    Path::Loop(p, len) => {
                        let (at, d) = curve(p, (f.t * speed - i as f32 * 1.1) / len);
                        let d = d.normalize_or(Vec2::Y);
                        let sway = Vec2::new((f.t * (0.5 + r1 * 0.4) + r2 * TAU).sin(), (f.t * (0.4 + r3 * 0.4) + r1 * TAU).cos()) * (2.4 + 3.0 * f.fright);
                        (at + sway, d, 0.25 * (f.t * 0.5 + r2 * TAU).sin())
                    }
                    Path::Cross => {
                        let (row, side) = (i.div_ceil(2) as f32, if i % 2 == 0 { 1.0 } else { -1.0 });
                        let off = Vec2::new(dir.y, -dir.x) * side * row * 1.9 - dir * row * 1.7;
                        (mid + off + heading(f.t * 0.7 + r1 * TAU) * 0.25, dir, 0.0)
                    }
                };
                let y = land(mid) + f.height + r2 * 3.0 + (f.t * 0.45 + r3 * TAU).sin() * 1.1 + 9.0 * f.fright;
                // Beat for a while, then hold the wings out.
                let rest = ((f.t * 0.33 + r1 * TAU).sin() * 0.5 + 0.5 - (1.0 - glide)) * 6.0;
                let flap = 1.0 - rest.clamp(0.0, 1.0) * (1.0 - f.fright);
                let p = f.t * beat * TAU * (0.92 + 0.16 * r2) + r3 * TAU;
                let wing = [0.1 + 0.04 * (f.t * 2.0 + r1 * 9.0).sin() + swing * p.sin() * flap, -0.06 + swing * 0.75 * (p - 1.0).sin() * flap];
                let scale = 0.6 + 0.14 * r1;
                let base = Mat4::from_translation(Vec3::new(at.x, y + 0.09 * -p.sin() * flap, at.y)) * Mat4::from_rotation_y(way.x.atan2(way.y)) * Mat4::from_rotation_z(bank * (0.5 + 0.5 * (1.0 - flap))) * Mat4::from_scale(Vec3::splat(scale));
                out.push(Bird { model: f.kind.model(), base, wing });
            }
        }
        out
    }
}
