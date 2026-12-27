//! The people a base employs: hands in yellow vests who go from building to
//! building and put things right, and the forklifts and carts on its service
//! roads. They run indoors when shots fall. Decoration only, like `city.rs`:
//! nobody can select, shoot or meet them, and only bases in sight have any.
use crate::assets3d::Models;
use crate::bases::{Cover, Plan, Site};
use crate::city::{Piece, Scene};
use crate::fx::Fx;
use crate::gait::{Doing, Gait, Pose};
use crate::props::{wheel, Mesh};
use glam::{Mat4, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// The townsman in vest and hard hat (`src/units/people.js`).
const LOOK: u8 = 8;
/// Shots this near send everybody indoors, for so many seconds of quiet.
const EARSHOT: f32 = 42.0;
const QUIET: f32 = 14.0;

struct Hand {
    /// The building they belong to.
    home: Vec2,
    p: Vec2,
    to: Vec2,
    yaw: f32,
    speed: f32,
    rest: f32,
    /// Seconds of fright left, and whether they made it inside.
    fear: f32,
    inside: bool,
    busy: bool,
    n: u32,
    gait: Gait,
}

struct Cart {
    owner: usize,
    model: &'static str,
    path: Vec<Vec2>,
    run: f32,
    len: f32,
    speed: f32,
    wait: f32,
    p: Vec2,
    yaw: f32,
    /// Which way's door it stands at.
    at: usize,
    trips: u32,
    n: u32,
}

/// A base as it stands: its buildings, and its ways from the doors outward.
struct Yard {
    owner: usize,
    cover: Cover,
    tan: bool,
    sites: Vec<Site>,
    ways: Vec<Vec<Vec2>>,
}

#[derive(Default)]
pub struct Hands {
    map: String,
    heard: f32,
    /// Buildings planned and standing when the yards were last gone over.
    known: (usize, usize),
    yards: Vec<Yard>,
    hands: Vec<Hand>,
    carts: Vec<Cart>,
}

fn hash(a: u32, b: u32) -> f32 {
    crate::dressing::hash(a as f32, b as f32, 3109)
}
fn turned(yaw: f32, to: f32, most: f32) -> f32 {
    yaw + ((to - yaw + TAU * 1.5).rem_euclid(TAU) - PI).clamp(-most, most)
}
fn near(p: Vec2, way: &[Vec2]) -> (f32, f32) {
    let (mut best, mut run) = ((f32::MAX, 0.0), 0.0);
    for s in way.windows(2) {
        let (d, l) = (s[1] - s[0], s[1].distance(s[0]));
        let t = ((p - s[0]).dot(d) / d.length_squared().max(1e-4)).clamp(0.0, 1.0);
        let gap = p.distance(s[0] + d * t);
        if gap < best.0 {
            best = (gap, run + l * t);
        }
        run += l;
    }
    best
}
fn length(way: &[Vec2]) -> f32 {
    way.windows(2).map(|s| s[0].distance(s[1])).sum()
}
fn point(way: &[Vec2], run: f32) -> Vec2 {
    let mut left = run.max(0.0);
    for s in way.windows(2) {
        let l = s[0].distance(s[1]);
        if left <= l && l > 0.0 {
            return s[0].lerp(s[1], left / l);
        }
        left -= l;
    }
    way.last().copied().unwrap_or_default()
}
/// The part of a way between two places on it, in either direction.
fn stretch(way: &[Vec2], from: f32, to: f32) -> Vec<Vec2> {
    let n = ((to - from).abs() / 1.5).ceil().max(1.0);
    (0..=n as i32).map(|i| point(way, from + (to - from) * i as f32 / n)).collect()
}

impl Site {
    /// Somewhere along its walls, `out` metres off; the front door at `k` = 0.
    fn beside(&self, k: f32, out: f32) -> Vec2 {
        let (hx, hz) = (self.hx + out, self.hz + out);
        let mut d = (k * (hx + hz) * 4.0 + hx).rem_euclid((hx + hz) * 4.0);
        let (mut x, mut z) = (hx - d, hz);
        for (l, nx, nz, dx, dz) in [(hx * 2.0, hx, hz, -1.0, 0.0), (hz * 2.0, -hx, hz, 0.0, -1.0), (hx * 2.0, -hx, -hz, 1.0, 0.0), (hz * 2.0, hx, -hz, 0.0, 1.0)] {
            if d <= l {
                (x, z) = (nx + dx * d, nz + dz * d);
                break;
            }
            d -= l;
        }
        let z = if self.back { -z } else { z };
        let (s, c) = self.yaw.sin_cos();
        Vec2::new(self.x + x * c + z * s, self.z - x * s + z * c)
    }
}

impl Yard {
    fn clear(&self, c: &Scene, a: Vec2, b: Vec2) -> bool {
        let n = (a.distance(b) / 0.7).ceil().max(1.0) as i32;
        let mut y = (c.ground)(a.x, a.y);
        (0..=n).all(|i| {
            let p = a.lerp(b, i as f32 / n as f32);
            let was = std::mem::replace(&mut y, (c.ground)(p.x, p.y));
            c.w.above(p.x, p.y) > 0.4 && (y - was).abs() < 0.6 && !self.sites.iter().any(|s| s.inside(p.x, p.y, 0.45) > 0.0)
        })
    }

    /// From the door of way `i` out to where it meets another, and along that
    /// to some other door.
    fn trip(&self, i: usize, seed: u32) -> Option<(usize, Vec<Vec2>)> {
        let out = &self.ways[i];
        let end = *out.last()?;
        let meets = |j: usize| (j != i).then(|| near(end, &self.ways[j])).filter(|m| m.0 < 3.0).map(|m| (j, m.1));
        let (j, on) = (0..self.ways.len()).find_map(meets)?;
        let mut goals = vec![(j, 0.0, None)];
        for (k, w) in self.ways.iter().enumerate().filter(|(k, _)| *k != i && *k != j) {
            let m = near(*w.last()?, &self.ways[j]);
            if m.0 < 3.0 {
                goals.push((k, m.1, Some(w)));
            }
        }
        let (k, off, last) = goals.swap_remove((hash(seed, 11) * goals.len() as f32) as usize % goals.len());
        let mut path = stretch(out, 0.0, length(out));
        path.extend(stretch(&self.ways[j], on, off));
        if let Some(w) = last {
            path.extend(stretch(w, length(w), 0.0));
        }
        path.dedup_by(|a, b| a.distance(*b) < 0.2);
        (length(&path) > 14.0).then_some((k, path))
    }
}

impl Hands {
    pub fn begin(&mut self, id: &str) {
        if self.map != id {
            *self = Hands { map: id.to_owned(), ..Hands::default() };
        }
    }

    /// Who is employed where, whenever something was built or lost.
    fn hire(&mut self, c: &Scene, plan: &Plan) {
        if self.known == (plan.log.len(), c.built.len()) {
            return;
        }
        self.known = (plan.log.len(), c.built.len());
        self.yards = plan
            .staffed()
            .map(|(owner, sites, ways)| {
                let sites: Vec<Site> = sites.iter().filter(|s| c.built.iter().any(|b| b.distance(Vec2::new(s.x, s.z)) < 0.6)).copied().collect();
                // They begin behind the door; the carts stop in front of it.
                let walls = |p: &Vec2| sites.iter().any(|s| s.inside(p.x, p.y, 0.4) > 0.0);
                let ways = ways
                    .map(|w| w.iter().map(|p| Vec2::from(*p)).skip_while(walls).collect::<Vec<_>>())
                    .filter(|w| w.len() > 1 && !w.iter().any(walls))
                    .collect();
                Yard { owner, cover: sites.first().map_or(Cover::Concrete, |s| s.cover), tan: sites.first().is_some_and(|s| s.tan), sites, ways }
            })
            .collect();
        let homes = |y: &Yard| y.sites.iter().filter(|s| s.done && s.hx >= 3.0).map(|s| (Vec2::new(s.x, s.z), *s)).collect::<Vec<_>>();
        let all: Vec<(Vec2, Site)> = self.yards.iter().flat_map(homes).collect();
        self.hands.retain(|h| all.iter().any(|a| a.0.distance(h.home) < 0.1));
        for (at, s) in &all {
            if self.hands.iter().any(|h| h.home.distance(*at) < 0.1) {
                continue;
            }
            let key = (at.x * 7.0 + 4096.0) as u32 * 53 + (at.y * 7.0 + 4096.0) as u32;
            for k in 0..1 + u32::from(hash(key, 1) < 0.6) + u32::from(s.hx > 6.0) {
                let p = s.beside(0.0, 1.2);
                self.hands.push(Hand { home: *at, p, to: p, yaw: s.yaw, speed: 0.0, rest: 1.0 + 7.0 * hash(key, k + 5), fear: 0.0, inside: true, busy: false, n: key.wrapping_mul(3) + k, gait: Gait::default() });
            }
        }
        // One cart to every four buildings with streets between them.
        for y in &self.yards {
            if std::env::var_os("FL_COUNT").is_some() {
                eprintln!("FL_COUNT yard {} buildings {} ways {} trips {}", y.owner, y.sites.len(), y.ways.len(), (0..y.ways.len()).filter(|&i| y.trip(i, 1).is_some()).count());
            }
            let want = if y.ways.len() < 2 { 0 } else { (1 + y.sites.len() / 4).min(4) };
            let have = self.carts.iter().filter(|q| q.owner == y.owner).count();
            for k in have..want {
                let n = y.owner as u32 * 16 + k as u32;
                let model = match y.cover {
                    Cover::Earth | Cover::Cinder => "env:trike",
                    _ if k % 2 == 0 => "env:forklift",
                    _ if y.tan => "env:gator_tan",
                    _ => "env:gator",
                };
                self.carts.push(Cart { owner: y.owner, model, path: Vec::new(), run: 0.0, len: 0.0, speed: 0.0, wait: 2.0 + 3.0 * k as f32, p: Vec2::splat(f32::MAX), yaw: 0.0, at: k * 2 % y.ways.len(), trips: 0, n });
            }
        }
        // A trip through what stands in the way now is off.
        let yards = &self.yards;
        self.carts.retain_mut(|q| {
            let Some(y) = yards.iter().find(|y| y.owner == q.owner && y.ways.len() > 1) else { return false };
            q.at %= y.ways.len();
            if q.path.iter().any(|p| y.sites.iter().any(|s| s.inside(p.x, p.y, 0.6) > 0.0)) {
                (q.path, q.p) = (Vec::new(), Vec2::splat(f32::MAX));
            }
            true
        });
    }

    pub fn work(&mut self, c: &Scene, plan: &Plan) {
        self.hire(c, plan);
        if c.dt <= 0.0 {
            return;
        }
        let dt = c.dt.min(0.1);
        let bangs: Vec<Vec2> = c.shots.iter().filter(|s| s.2 > self.heard).map(|s| Vec2::new(s.0, s.1)).collect();
        self.heard = c.time;
        for h in &mut self.hands {
            let Some((y, s)) = self.yards.iter().find_map(|y| y.sites.iter().find(|s| h.home.distance(Vec2::new(s.x, s.z)) < 0.1).map(|s| (y, s))) else { continue };
            h.rest -= dt;
            let door = s.beside(0.0, 0.7);
            if bangs.iter().any(|b| b.distance(h.home) < EARSHOT) {
                if h.fear <= 0.0 && !h.inside {
                    // To the door, or along the wall where the way there is shut.
                    h.to = if y.clear(c, h.p, door) { door } else { (0..8).map(|k| s.beside(k as f32 / 8.0, 0.8)).filter(|q| y.clear(c, h.p, *q)).min_by(|a, b| a.distance(door).total_cmp(&b.distance(door))).unwrap_or(h.p) };
                }
                h.fear = QUIET + 6.0 * hash(h.n, 2);
                h.busy = false;
            }
            h.fear = (h.fear - dt).max(0.0);
            if h.inside {
                if h.fear <= 0.0 && h.rest <= 0.0 {
                    (h.inside, h.p, h.to, h.rest, h.yaw) = (false, door, s.beside(0.0, 2.4), 0.0, s.yaw);
                    h.gait = Gait::default();
                }
                continue;
            }
            // Out of the way of whatever drives there.
            for (p, r) in c.army.iter().filter(|a| a.1 > 0.7) {
                if p.distance(h.p) > r + 0.9 {
                    continue;
                }
                let off = h.p + (h.p - *p).normalize_or(Vec2::X) * dt * 3.0;
                if y.clear(c, h.p, off) {
                    h.p = off;
                    h.busy = false;
                }
                h.rest = h.rest.min(r * 0.2);
            }
            let gone = h.to - h.p;
            if gone.length() > 0.15 {
                let pace = if h.fear > 0.0 { 4.6 } else { 1.35 };
                h.speed += (pace - h.speed).clamp(-9.0 * dt, 6.0 * dt);
                h.p += gone.normalize() * (h.speed * dt).min(gone.length());
                h.yaw = turned(h.yaw, gone.x.atan2(gone.y), 8.0 * dt);
                h.busy = false;
                if h.to.distance(h.p) <= 0.15 {
                    let t = (c.time * 5.0) as u32;
                    h.rest = 3.0 + 9.0 * hash(h.n, t);
                    h.busy = hash(h.n, t + 1) < 0.45;
                }
            } else {
                h.speed = 0.0;
                if h.fear > 0.0 {
                    h.inside = h.p.distance(door) < 0.5;
                    h.rest = 0.0;
                    continue;
                }
                // At work on the nearest wall.
                let at = y.sites.iter().max_by(|a, b| a.inside(h.p.x, h.p.y, 0.0).total_cmp(&b.inside(h.p.x, h.p.y, 0.0))).map_or(h.home, |s| Vec2::new(s.x, s.z));
                h.yaw = turned(h.yaw, (at.x - h.p.x).atan2(at.y - h.p.y), 4.0 * dt);
                if h.rest <= 0.0 {
                    let t = (c.time * 5.0) as u32;
                    let spot = |k: u32| {
                        let other = &y.sites[(hash(h.n, t + k) * y.sites.len() as f32) as usize % y.sites.len()];
                        let s = if hash(h.n, t + k + 40) < 0.4 && h.home.distance(Vec2::new(other.x, other.z)) < 40.0 { other } else { s };
                        s.beside(hash(h.n, t + k + 80), 0.9 + 0.8 * hash(h.n, t + k + 120))
                    };
                    match (0..6).map(spot).find(|q| q.distance(h.p) > 2.0 && y.clear(c, h.p, *q)) {
                        Some(q) => h.to = q,
                        None => h.rest = 1.5,
                    }
                }
            }
        }
        self.drive(c, &bangs, dt);
    }

    fn drive(&mut self, c: &Scene, bangs: &[Vec2], dt: f32) {
        let spots: Vec<Vec2> = self.carts.iter().map(|q| q.p).collect();
        for (i, q) in self.carts.iter_mut().enumerate() {
            let Some(y) = self.yards.iter().find(|y| y.owner == q.owner) else { continue };
            q.wait -= dt;
            if bangs.iter().any(|b| b.distance(q.p) < EARSHOT) {
                q.wait = q.wait.max(6.0 + 5.0 * hash(q.n, 3));
            }
            if q.wait > 0.0 {
                q.speed = (q.speed - 7.0 * dt).max(0.0);
            }
            if q.path.is_empty() {
                if q.wait > 0.0 {
                    continue;
                }
                q.trips += 1;
                let from = if q.p.x > 1e6 { (0..y.ways.len()).map(|k| (q.at + k) % y.ways.len()).find(|&k| y.trip(k, q.n).is_some()) } else { Some(q.at) };
                let Some((to, path)) = from.and_then(|k| y.trip(k, q.n * 31 + q.trips)) else {
                    (q.wait, q.at, q.p) = (5.0, (q.at + 1) % y.ways.len(), Vec2::splat(f32::MAX));
                    continue;
                };
                (q.at, q.len, q.run) = (to, length(&path), 0.0);
                if std::env::var_os("FL_COUNT").is_some() {
                    eprintln!("FL_COUNT cart {} {} from {:.0} to {:.0}", q.owner, q.model, path[0], path[path.len() - 1]);
                }
                q.path = path;
                q.p = q.path[0];
            }
            let ahead = point(&q.path, q.run + 2.5);
            let shut = c.army.iter().any(|a| a.0.distance(ahead) < a.1 + 1.3) || spots.iter().enumerate().any(|(j, o)| j < i && o.distance(ahead) < 2.6);
            let bend = {
                let (a, b) = (ahead - point(&q.path, q.run), point(&q.path, q.run + 5.0) - ahead);
                a.angle_to(b).abs()
            };
            let want = if shut || q.wait > 0.0 { 0.0 } else { (4.2 - bend * 2.4).max(1.4).min(0.8 + (q.len - q.run).max(0.0)) };
            q.speed += (want - q.speed).clamp(-7.0 * dt, 2.4 * dt);
            q.run += q.speed * dt;
            let (here, next) = (point(&q.path, q.run), point(&q.path, q.run + 1.2));
            if next.distance(here) > 0.1 {
                let d = next - here;
                q.yaw = if q.run < 0.3 && q.speed < 0.3 { turned(q.yaw, d.x.atan2(d.y), 2.0 * dt) } else { turned(q.yaw, d.x.atan2(d.y), (1.0 + q.speed) * dt) };
            }
            // On the right of the street.
            let side = Vec2::new(-q.yaw.cos(), q.yaw.sin()) * 0.75;
            q.p = here + side;
            if q.run >= q.len - 0.4 {
                (q.path, q.wait) = (Vec::new(), 5.0 + 8.0 * hash(q.n, q.trips + 60));
            }
        }
    }

    pub fn pieces(&self, c: &Scene, fx: &mut Fx, out: &mut Vec<Piece>) {
        for q in self.carts.iter().filter(|q| q.p.x < 1e6 && (c.sees)(q.p.x, q.p.y)) {
            let y = (c.ground)(q.p.x, q.p.y);
            let nose = (c.ground)(q.p.x + q.yaw.sin(), q.p.y + q.yaw.cos()) - y;
            let base = Mat4::from_translation(Vec3::new(q.p.x, y, q.p.y)) * Mat4::from_rotation_y(q.yaw) * Mat4::from_rotation_x(-nose.clamp(-0.5, 0.5).atan());
            out.push(Piece { model: q.model, base, tint: [1.0; 3], moving: (q.speed / 4.0).min(1.0) });
            fx.contact(Vec3::new(q.p.x, y, q.p.y), q.yaw, [0.75, -1.3, 1.3], 0.0, 0.5);
        }
    }

    /// Everyone out in the open near enough to make out, ready to draw.
    pub fn figures(&mut self, c: &Scene, models: &Models, eye: (Vec2, f32), scale: f32) -> Vec<(usize, Mat4, Option<Pose>, f32)> {
        let Some(mi) = models.get(&crate::people::model_id(LOOK)) else { return Vec::new() };
        let rig = crate::gait::rig(mi);
        self.hands
            .iter_mut()
            .filter(|h| !h.inside && h.p.distance(eye.0) < eye.1 && (c.sees)(h.p.x, h.p.y))
            .map(|h| {
                let (x, z) = h.gait.glide(h.p.x, h.p.y, c.time);
                let doing = Doing { busy: h.busy && h.speed == 0.0, pinned: h.fear > 0.0 && h.speed == 0.0, ..Doing::stroll(h.n, h.yaw, scale) };
                let pose = rig.map(|r| h.gait.pose(r, &doing, c.time, c.dt));
                (mi, crate::people::place(x, (c.ground)(x, z), z, h.yaw, scale), pose, (h.speed / 1.35).min(1.0))
            })
            .collect()
    }
}

const PLAIN: u8 = 0;
const STEEL: u8 = 3;
const WOOD: u8 = 8;

/// A driver from the hips up: boiler suit, vest, hard hat.
fn driver(m: &mut Mesh, at: Vec3, suit: u32) {
    let p = |x: f32, y: f32, z: f32| at + Vec3::new(x, y, z);
    m.cube(p(0.0, 0.3, 0.0), Vec3::new(0.42, 0.6, 0.26), 0.0, 0.0, 0xd8e030, 220, 0, 0, PLAIN);
    m.cube(p(0.0, 0.08, 0.28), Vec3::new(0.4, 0.18, 0.5), 0.0, 0.0, suit, 230, 0, 0, PLAIN);
    for s in [-1.0f32, 1.0] {
        m.cube(p(s * 0.25, 0.36, 0.18), Vec3::new(0.12, 0.13, 0.46), 0.0, 0.35, suit, 230, 0, 0, PLAIN);
    }
    m.cyl(at.x, at.z, at.y + 0.6, at.y + 0.84, 0.1, 0.1, 8, 0xa8744c, 210, 0, PLAIN);
    m.cyl(at.x, at.z, at.y + 0.79, at.y + 0.95, 0.15, 0.08, 10, 0xeae8e0, 120, 0, PLAIN);
}

fn forklift() -> Mesh {
    let mut m = Mesh::default();
    let p = Vec3::new;
    let (yellow, dark) = (0xd8a022, 0x2a2b2d);
    m.cube(p(0.0, 0.62, -0.72), p(1.12, 0.72, 0.62), 0.0, 0.0, yellow, 120, 30, 0, PLAIN);
    m.cube(p(0.0, 0.55, -1.08), p(1.04, 0.56, 0.16), 0.0, 0.0, dark, 180, 30, 0, PLAIN);
    m.cube(p(0.0, 0.42, 0.1), p(1.0, 0.24, 1.2), 0.0, 0.0, yellow, 130, 30, 0, PLAIN);
    m.cube(p(0.0, 0.78, 0.52), p(0.9, 0.5, 0.14), 0.0, -0.2, yellow, 130, 30, 0, PLAIN);
    m.cube(p(0.0, 0.98, -0.42), p(0.5, 0.34, 0.1), 0.0, 0.0, dark, 220, 0, 0, PLAIN);
    for s in [-1.0f32, 1.0] {
        // Cage, mast, chains.
        m.cube(p(s * 0.48, 1.4, 0.5), p(0.06, 1.3, 0.06), 0.0, 0.12, dark, 150, 60, 0, STEEL);
        m.cube(p(s * 0.48, 1.5, -0.62), p(0.06, 1.1, 0.06), 0.0, -0.08, dark, 150, 60, 0, STEEL);
        m.cube(p(s * 0.3, 1.12, 0.86), p(0.09, 2.05, 0.12), 0.0, 0.0, 0x3a3c3f, 140, 110, 0, STEEL);
        m.cube(p(s * 0.24, 0.17, 1.42), p(0.11, 0.05, 1.05), 0.0, 0.0, 0x8c9094, 110, 160, 0, STEEL);
        wheel(&mut m, s * 0.5, 0.56, 0.32, 0x202022);
        wheel(&mut m, s * 0.46, -0.66, 0.27, 0x202022);
    }
    for z in [-0.6f32, -0.3, 0.0, 0.3] {
        m.cube(p(0.0, 2.04, z), p(1.02, 0.05, 0.08), 0.0, 0.0, dark, 150, 60, 0, STEEL);
    }
    m.cube(p(0.0, 2.12, -0.55), p(0.12, 0.12, 0.12), 0.0, 0.0, 0xf08a1c, 60, 0, 120, PLAIN);
    for y in [0.5f32, 1.3, 2.1] {
        m.cube(p(0.0, y, 0.9), p(0.72, 0.09, 0.08), 0.0, 0.0, 0x3a3c3f, 140, 110, 0, STEEL);
    }
    // A pallet of crates.
    m.cube(p(0.0, 0.26, 1.48), p(1.1, 0.12, 0.95), 0.0, 0.0, 0x9a7b52, 230, 0, 0, WOOD);
    m.cube(p(-0.25, 0.6, 1.48), p(0.54, 0.56, 0.86), 0.0, 0.0, 0x6d7048, 220, 0, 0, WOOD);
    m.cube(p(0.29, 0.52, 1.46), p(0.5, 0.4, 0.8), 0.06, 0.0, 0x7f6f4a, 220, 0, 0, WOOD);
    driver(&mut m, p(0.0, 0.88, -0.22), 0x3c4c66);
    m
}

fn gator(paint: u32) -> Mesh {
    let mut m = Mesh::default();
    let p = Vec3::new;
    let dark = 0x26272a;
    m.cube(p(0.0, 0.56, 0.98), p(1.2, 0.4, 0.8), 0.0, 0.0, paint, 150, 20, 0, PLAIN);
    m.cube(p(0.0, 0.44, 0.1), p(1.24, 0.16, 1.1), 0.0, 0.0, dark, 200, 20, 0, PLAIN);
    m.cube(p(0.0, 0.74, -0.32), p(1.1, 0.5, 0.14), 0.0, -0.12, dark, 225, 0, 0, PLAIN);
    m.cube(p(0.0, 0.66, -0.98), p(1.36, 0.08, 1.3), 0.0, 0.0, dark, 200, 30, 0, PLAIN);
    for s in [-1.0f32, 1.0] {
        m.cube(p(s * 0.68, 0.84, -0.98), p(0.05, 0.3, 1.3), 0.0, 0.0, paint, 150, 20, 0, PLAIN);
        m.cube(p(s * 0.58, 1.24, 0.52), p(0.05, 1.05, 0.05), 0.0, -0.28, dark, 150, 60, 0, STEEL);
        m.cube(p(s * 0.58, 1.3, -0.36), p(0.05, 1.0, 0.05), 0.0, 0.0, dark, 150, 60, 0, STEEL);
        m.cube(p(s * 0.42, 0.62, 1.39), p(0.2, 0.13, 0.04), 0.0, 0.0, 0xe8e4d4, 50, 60, 30, PLAIN);
        for z in [-1.05f32, 0.95] {
            wheel(&mut m, s * 0.62, z, 0.34, 0x202022);
        }
    }
    m.cube(p(0.0, 1.79, -0.02), p(1.26, 0.05, 0.95), 0.0, 0.0, paint, 170, 10, 0, PLAIN);
    m.cube(p(0.0, 0.84, -1.62), p(1.36, 0.3, 0.05), 0.0, 0.0, paint, 150, 20, 0, PLAIN);
    // Jerrycans, a crate and a coil of hose.
    for (k, x) in [-0.46f32, -0.22].into_iter().enumerate() {
        m.cube(p(x, 0.94, -1.3 + 0.03 * k as f32), p(0.18, 0.46, 0.34), 0.0, 0.0, 0x5a6040, 160, 30, 0, PLAIN);
    }
    m.cube(p(0.26, 0.92, -1.2), p(0.62, 0.42, 0.5), 0.1, 0.0, 0x8a7052, 230, 0, 0, WOOD);
    m.cyl(-0.3, -0.68, 0.7, 0.86, 0.26, 0.26, 12, 0xb0502a, 200, 0, PLAIN);
    driver(&mut m, p(0.28, 0.66, -0.06), 0x4a5038);
    m
}

/// The three-wheeled cargo motorcycle that carries everything from Pyongyang
/// to the Gulf.
fn trike() -> Mesh {
    let mut m = Mesh::default();
    let p = Vec3::new;
    let (red, dark) = (0x8c3226, 0x26272a);
    m.cube(p(0.0, 0.7, 0.62), p(0.3, 0.32, 0.72), 0.0, 0.0, red, 130, 30, 0, PLAIN);
    m.cube(p(0.0, 0.42, 0.6), p(0.26, 0.3, 0.5), 0.0, 0.0, 0x55585a, 150, 120, 0, STEEL);
    m.cube(p(0.0, 0.88, 0.12), p(0.36, 0.12, 0.56), 0.0, 0.0, dark, 230, 0, 0, PLAIN);
    m.cube(p(0.0, 0.72, 1.24), p(0.08, 0.8, 0.08), 0.0, -0.35, 0x8a8e92, 110, 140, 0, STEEL);
    m.cube(p(0.0, 1.1, 1.06), p(0.8, 0.05, 0.05), 0.0, 0.0, dark, 150, 60, 0, STEEL);
    m.cube(p(0.0, 0.94, 1.2), p(0.2, 0.2, 0.12), 0.0, 0.0, 0xe8e4d4, 50, 60, 30, PLAIN);
    wheel(&mut m, 0.03, 1.42, 0.33, 0x202022);
    wheel(&mut m, -0.03, 1.42, 0.33, 0x202022);
    m.cube(p(0.0, 0.66, -0.98), p(1.3, 0.08, 1.7), 0.0, 0.0, dark, 200, 30, 0, PLAIN);
    for s in [-1.0f32, 1.0] {
        m.cube(p(s * 0.64, 0.86, -0.98), p(0.05, 0.34, 1.7), 0.0, 0.0, 0x3f6a86, 170, 20, 0, PLAIN);
        wheel(&mut m, s * 0.52, -1.0, 0.33, 0x202022);
    }
    for z in [-1.82f32, -0.14] {
        m.cube(p(0.0, 0.86, z), p(1.3, 0.34, 0.05), 0.0, 0.0, 0x3f6a86, 170, 20, 0, PLAIN);
    }
    // Sacks, and a drum.
    for (x, y, z, a) in [(-0.3f32, 0.82f32, -0.55f32, 0.1f32), (-0.28, 0.82, -1.0, -0.15), (-0.3, 1.02, -0.78, 0.3), (0.1, 0.8, -1.45, 1.4)] {
        m.cube(p(x, y, z), p(0.56, 0.22, 0.38), a, 0.0, 0xb8a880, 245, 0, 0, PLAIN);
    }
    m.cyl(0.34, -0.7, 0.7, 1.4, 0.24, 0.24, 12, 0x4a6a4a, 150, 60, STEEL);
    driver(&mut m, p(0.0, 0.94, 0.14), 0x4c4a42);
    m
}

pub fn add_models(out: &mut Models) {
    forklift().into_model(out, "env:forklift");
    gator(0x4c5638).into_model(out, "env:gator");
    gator(0xb09a70).into_model(out, "env:gator_tan");
    trike().into_model(out, "env:trike");
}
