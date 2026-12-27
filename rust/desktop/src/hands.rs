//! The people a base employs: hands who go from building to building, carry
//! boxes in and out and put things right, and the forklifts and carts on its
//! service roads. Those with a post of their own are in `crew.rs`. They run indoors when shots fall. Decoration only, like `city.rs`:
//! nobody can select, shoot or meet them, and only bases in sight have any.
use crate::assets3d::Models;
use crate::bases::{Cover, Plan, Site};
use crate::city::{Piece, Scene};
use crate::crew::{Figure, Hold, House, Show};
use crate::fx::Fx;
use crate::gait::{Act, Doing, Gait};
use crate::motors::{self, Drive, Make, Rolling};
use crate::near::{Glow, Scene as Night};
use glam::{Mat4, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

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
    /// The door behind which they are, and what they do where they are going.
    door: Vec2,
    act: Act,
    hold: Hold,
    face: Option<f32>,
    /// Whose people they are.
    nation: usize,
    still: f32,
    n: u32,
    gait: Gait,
}

struct Cart {
    owner: usize,
    make: &'static Make,
    drive: Drive,
    /// Seconds it waits at this door in all.
    stay: f32,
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
    fn hire(&mut self, c: &Scene, plan: &Plan, nation: &dyn Fn(usize) -> usize) {
        if self.known == (plan.log.len(), c.built.len()) {
            return;
        }
        let first = self.known == (0, 0);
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
                // A base that stood before anybody looked is at work already.
                let there = self.yards.iter().find(|y| first && y.owner == s.owner).and_then(|y| (0..5).map(|j| s.beside(hash(key, k * 7 + j + 30), 0.62)).find(|q| y.clear(c, *q, *q)));
                let (act, hold) = if hash(key, k + 60) < 0.6 { (Act::Mend, Hold::None) } else { (Act::Tally, Hold::Board) };
                let (act, hold) = there.map_or((Act::Idle, Hold::None), |_| (act, hold));
                let p = there.unwrap_or(p);
                self.hands.push(Hand { home: *at, p, to: p, yaw: s.yaw, speed: 0.0, rest: 1.0 + 7.0 * hash(key, k + 5), fear: 0.0, inside: there.is_none(), door: s.beside(0.0, 0.7), act, hold, face: None, nation: nation(s.owner), still: 0.0, n: key.wrapping_mul(3) + k, gait: Gait::default() });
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
                let loose = matches!(y.cover, Cover::Earth | Cover::Cinder);
                let make = match (loose, k % 4) {
                    (false, 0) | (true, 1) => &motors::FORKLIFT,
                    (false, 1) => motors::of("kit:cart"),
                    (false, 2) => motors::of("kit:tug"),
                    (false, _) | (true, 3) => motors::of("kit:cart"),
                    _ => motors::of("kit:trike"),
                };
                self.carts.push(Cart { owner: y.owner, make, drive: Drive { fork: 0.16, load: k % 2 == 0, ..Drive::default() }, stay: 0.0, path: Vec::new(), run: 0.0, len: 0.0, speed: 0.0, wait: 2.0 + 3.0 * k as f32, p: Vec2::splat(f32::MAX), yaw: 0.0, at: k * 2 % y.ways.len(), trips: 0, n });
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

    /// `houses`: the buildings in sight, `nation`: whose people a player has.
    pub fn work(&mut self, c: &Scene, plan: &Plan, houses: &[House], nation: &dyn Fn(usize) -> usize) {
        self.hire(c, plan, nation);
        if c.dt <= 0.0 {
            return;
        }
        let dt = c.dt.min(0.1);
        let bangs: Vec<Vec2> = c.shots.iter().filter(|s| s.2 > self.heard).map(|s| Vec2::new(s.0, s.1)).collect();
        self.heard = c.time;
        // Who stands about with a moment to spare.
        let idle: Vec<(u32, Vec2)> = self.hands.iter().filter(|h| !h.inside && h.speed == 0.0 && h.rest > 3.0 && h.fear <= 0.0 && !matches!(h.act, Act::Talk | Act::Weld)).map(|h| (h.n, h.p)).collect();
        let mut spoken: Vec<(u32, Vec2, f32)> = Vec::new();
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
                (h.act, h.hold, h.face, h.door) = (Act::Idle, Hold::None, None, door);
            }
            h.fear = (h.fear - dt).max(0.0);
            if h.inside {
                if h.fear <= 0.0 && h.rest <= 0.0 {
                    // Out of whichever door they went in by.
                    let on = y.sites.iter().find(|s| s.beside(0.0, 0.7).distance(h.door) < 0.1).unwrap_or(s);
                    (h.inside, h.p, h.to, h.rest, h.yaw) = (false, h.door, on.beside(0.0, 2.4), 0.0, on.yaw);
                    (h.act, h.hold, h.face) = (Act::Idle, Hold::None, None);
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
                }
                h.rest = h.rest.min(r * 0.2);
            }
            let gone = h.to - h.p;
            if gone.length() > 0.15 {
                let pace = if h.fear > 0.0 { 4.6 } else if h.hold == Hold::Box { 1.12 } else { 1.22 + 0.26 * hash(h.n, 6) };
                h.speed += (pace - h.speed).clamp(-9.0 * dt, 6.0 * dt);
                h.p += gone.normalize() * (h.speed * dt).min(gone.length());
                h.yaw = turned(h.yaw, gone.x.atan2(gone.y), 8.0 * dt);
                h.still = 0.0;
                if h.to.distance(h.p) <= 0.15 {
                    h.rest = 5.0 + 13.0 * hash(h.n, (c.time * 5.0) as u32);
                    if h.hold == Hold::Box {
                        (h.inside, h.hold, h.rest) = (true, Hold::None, 3.0 + 0.4 * h.rest);
                        h.speed = 0.0;
                    }
                }
            } else {
                h.speed = 0.0;
                h.still += dt;
                if h.fear > 0.0 {
                    h.inside = h.p.distance(door) < 0.5;
                    h.rest = 0.0;
                    continue;
                }
                // At work on the nearest wall.
                let at = y.sites.iter().max_by(|a, b| a.inside(h.p.x, h.p.y, 0.0).total_cmp(&b.inside(h.p.x, h.p.y, 0.0))).map_or(h.home, |s| Vec2::new(s.x, s.z));
                let wall = y.sites.iter().max_by(|a, b| a.inside(h.p.x, h.p.y, 0.0).total_cmp(&b.inside(h.p.x, h.p.y, 0.0))).map_or(0.0, |s| {
                    // Square on to it.
                    let (sn, cs) = s.yaw.sin_cos();
                    let d = at - h.p;
                    let l = Vec2::new(d.x * cs - d.y * sn, d.x * sn + d.y * cs);
                    let l = if l.x.abs() - s.hx > l.y.abs() - s.hz { Vec2::new(l.x.signum(), 0.0) } else { Vec2::new(0.0, l.y.signum()) };
                    s.yaw + l.x.atan2(l.y)
                });
                h.yaw = turned(h.yaw, h.face.unwrap_or(wall), 4.0 * dt);
                if h.act == Act::Talk {
                    if let Some(o) = idle.iter().find(|o| o.0 != h.n && o.1.distance(h.p) < 1.4) {
                        spoken.push((o.0, h.p, h.rest));
                    }
                }
                if h.rest <= 0.0 {
                    let t = (c.time * 5.0) as u32;
                    h.face = None;
                    let hurt = houses.iter().any(|k| k.at.distance(h.home) < 0.6 && k.hurt < 0.7);
                    let pick = hash(h.n, t + 200);
                    let near = |q: &Site| h.home.distance(Vec2::new(q.x, q.z)) < 40.0;
                    if pick < 0.32 && !hurt {
                        // A box to somebody else's door.
                        let other = &y.sites[(hash(h.n, t + 201) * y.sites.len() as f32) as usize % y.sites.len()];
                        let to = other.beside(0.0, 0.7);
                        if other.done && other.hx >= 3.0 && near(other) && to.distance(h.p) > 5.0 && y.clear(c, h.p, to) {
                            (h.to, h.door, h.hold, h.act) = (to, to, Hold::Box, Act::Carry);
                            continue;
                        }
                    } else if pick < 0.55 && !hurt {
                        if let Some(o) = idle.iter().find(|o| o.0 != h.n && o.1.distance(h.p) < 16.0 && o.1.distance(h.p) > 1.5) {
                            let to = o.1 + (h.p - o.1).normalize() * 1.05;
                            if y.clear(c, h.p, to) {
                                (h.to, h.act, h.hold, h.face) = (to, Act::Talk, Hold::None, Some((o.1.x - to.x).atan2(o.1.y - to.y)));
                                continue;
                            }
                        }
                    }
                    let spot = |k: u32| {
                        let other = &y.sites[(hash(h.n, t + k) * y.sites.len() as f32) as usize % y.sites.len()];
                        let s = if !hurt && hash(h.n, t + k + 40) < 0.4 && near(other) { other } else { s };
                        s.beside(hash(h.n, t + k + 80), 0.62)
                    };
                    match (0..6).map(spot).find(|q| q.distance(h.p) > 2.0 && y.clear(c, h.p, *q)) {
                        Some(q) => {
                            let job = hash(h.n, t + 160);
                            h.to = q;
                            (h.act, h.hold) = if hurt || job < 0.14 { (Act::Weld, Hold::Torch) } else if job < 0.62 { (Act::Mend, Hold::None) } else if job < 0.82 { (Act::Tally, Hold::Board) } else { (Act::Idle, Hold::None) };
                        }
                        None => h.rest = 1.5,
                    }
                }
            }
        }
        // Whoever is spoken to turns round and answers.
        for (n, p, rest) in spoken {
            if let Some(h) = self.hands.iter_mut().find(|h| h.n == n && h.speed == 0.0) {
                (h.act, h.hold, h.face, h.rest) = (Act::Talk, Hold::None, Some((p.x - h.p.x).atan2(p.y - h.p.y)), rest.max(1.0));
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
                    q.speed = 0.0;
                    q.drive.dip *= 1.0 - (dt * 4.0).min(1.0);
                    // Down with the fork, off or on with the pallet, up again.
                    let t = q.stay - q.wait;
                    let to = if (0.6..4.2).contains(&t) { 0.0 } else { 0.16 };
                    q.drive.fork += (to - q.drive.fork).clamp(-0.12 * dt, 0.12 * dt);
                    if q.stay > 0.0 && t < 3.0 && t + dt >= 3.0 {
                        q.drive.load = !q.drive.load;
                    }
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
                    eprintln!("FL_COUNT cart {} {} from {:.0} to {:.0}", q.owner, q.make.id, path[0], path[path.len() - 1]);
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
            let was = q.speed;
            q.speed += (want - q.speed).clamp(-7.0 * dt, 2.4 * dt);
            q.run += q.speed * dt;
            let k = |s: f32| (dt * s).min(1.0);
            q.drive.run += q.speed * dt;
            q.drive.dip += (((was - q.speed) / dt * 0.014).clamp(-0.03, 0.04) + 0.006 * (q.drive.run * 2.1).sin() * (q.speed / 3.0).min(1.0) - q.drive.dip) * k(5.0);
            let (here, next) = (point(&q.path, q.run), point(&q.path, q.run + 1.2));
            if next.distance(here) > 0.1 {
                let d = next - here;
                let on = (point(&q.path, q.run + 2.4) - here).normalize_or(d);
                let off = (on.x.atan2(on.y) - q.yaw + TAU * 1.5).rem_euclid(TAU) - PI;
                q.drive.steer += (off.clamp(-0.6, 0.6) - q.drive.steer) * k(6.0);
                q.yaw = if q.run < 0.3 && q.speed < 0.3 { turned(q.yaw, d.x.atan2(d.y), 2.0 * dt) } else { turned(q.yaw, d.x.atan2(d.y), (1.0 + q.speed) * dt) };
            }
            // On the right of the street.
            let side = Vec2::new(-q.yaw.cos(), q.yaw.sin()) * 0.75;
            q.p = here + side;
            if q.run >= q.len - 0.4 {
                q.stay = 6.0 + 8.0 * hash(q.n, q.trips + 60);
                (q.path, q.wait) = (Vec::new(), q.stay);
            }
        }
    }

    /// `coat`: the paint of a player's vehicles.
    pub fn pieces(&self, c: &Scene, fx: &mut Fx, night: &mut Night, coat: &dyn Fn(usize) -> [[f32; 4]; 3], roll: &mut Vec<Rolling>) {
        for q in self.carts.iter().filter(|q| q.p.x < 1e6 && (c.sees)(q.p.x, q.p.y)) {
            let y = (c.ground)(q.p.x, q.p.y);
            let d = Vec3::new(q.yaw.sin(), 0.0, q.yaw.cos());
            let nose = (c.ground)(q.p.x + d.x, q.p.y + d.z) - y;
            let at = Vec3::new(q.p.x, y, q.p.y);
            let base = Mat4::from_translation(at) * Mat4::from_rotation_y(q.yaw) * Mat4::from_rotation_x(-nose.clamp(-0.5, 0.5).atan());
            fx.contact(at, q.yaw, [q.make.wide, -q.make.half, q.make.half], 0.0, 0.5);
            roll.push(Rolling { make: q.make, base, drive: q.drive, coat: coat(q.owner), moving: (q.speed / 4.0).min(1.0), owner: q.owner, rider: Some(q.n) });
            let lift = q.make.id == "kit:forklift";
            // A beacon going round over a forklift, headlamps after dark.
            if lift && (c.time * 1.5 + q.n as f32 * 0.37).fract() < 0.3 {
                fx.dot(at + Vec3::Y * 2.3 - d * 0.35, [0.95, 0.45, 0.06], 0.34);
            }
            if c.lit > 0.0 {
                let ([out, up], x) = (q.make.eyes, Vec3::new(d.z, 0.0, -d.x));
                for s in if out > 0.0 { &[-1.0f32, 1.0][..] } else { &[0.0] } {
                    fx.dot(at + d * (q.make.half * if lift { 0.3 } else { 1.0 }) + Vec3::Y * up + x * (s * out), [0.8, 0.74, 0.58], 0.26);
                }
                if q.speed > 0.2 {
                    night.glows.push(Glow { key: 1 << 46 | u64::from(q.n), p: Vec3::new(at.x, 0.9, at.z) + d * (q.make.half + 0.3), way: d, hue: 0.5, k: 1.6, r: 9.0 });
                }
            }
        }
    }

    /// Everyone out in the open near enough to make out, ready to draw.
    pub fn figures(&mut self, c: &Scene, models: &Models, eye: (Vec2, f32), scale: f32, fx: &mut Fx, night: &mut Night, held: &mut Vec<Piece>) -> Vec<Figure> {
        let mut out = Vec::new();
        for h in self.hands.iter_mut().filter(|h| !h.inside && h.p.distance(eye.0) < eye.1 && (c.sees)(h.p.x, h.p.y)) {
            let Some(mi) = crate::crew::model(models, h.nation, h.n / 3 + h.n) else { continue };
            let there = h.speed == 0.0 && h.fear <= 0.0;
            let act = if h.hold == Hold::Box { Act::Carry } else if there { h.act } else { Act::Idle };
            let hold = if there || h.hold == Hold::Box || h.hold == Hold::Board { h.hold } else { Hold::None };
            let doing = Doing { pinned: h.fear > 0.0 && h.speed == 0.0, ..Doing::stroll(h.n, h.yaw, scale) };
            out.extend(crate::crew::figure(models, c, &mut h.gait, h.p, &doing, &Show { model: mi, act, hold, go: (h.speed / 1.35).min(1.0) }, held));
            if act == Act::Weld && h.still > 1.0 {
                if let Some(f) = out.last() {
                    let tip = f.pose.as_ref().map_or(Vec3::ZERO, |p| p.hand[1].transform_point3(Vec3::new(0.0, -0.2, 0.05)));
                    crate::crew::weld(c, fx, night, f.base.transform_point3(tip), h.n);
                }
            }
        }
        out
    }
}
