//! San Francisco by night, still awake: the light on Alcatraz turning out
//! over the bay, and a few cars still about in the streets. Decoration only,
//! like `life.rs`: nothing here reads into or changes the match, and it goes
//! by no more than the viewer can see.
use crate::assets3d::World;
use crate::fx::{Fx, Sprite};
use glam::{Mat4, Vec2, Vec3};
use std::collections::VecDeque;

/// One turn of the light, seconds, and how far its beam can be seen.
const TURN: f32 = 10.0;
const BEAM: f32 = 104.0;

/// Cars about at most, how fast they go, and how hard they brake.
const CARS: usize = 24;
const SPEED: f32 = 6.6;
const BRAKE: f32 = 4.5;
/// Steps along a car's way, metres.
const STEP: f32 = 0.5;
/// Nobody drives this near a player's building, and shots this near stop the traffic.
const BASE: f32 = 40.0;
const FRIGHT: f32 = 60.0;
/// Held up this long, seconds, a driver gives up and leaves the car.
const PATIENCE: f32 = 25.0;
/// How much of the room a unit keeps to itself its hull takes up across.
const WIDE: f32 = 0.85;
/// What drives about: plain, pale or dark, never in the colour of a side.
const PAINTS: [(&str, [f32; 3]); 6] = [("env:car_white", [0.95, 0.95, 0.93]), ("env:car_white", [0.42, 0.43, 0.44]), ("env:car_white", [0.16, 0.165, 0.175]), ("env:pickup", [0.8, 0.8, 0.8]), ("env:car_white", [0.62, 0.58, 0.5]), ("env:car_white", [0.26, 0.255, 0.24])];

/// What the viewer knows of the match this frame.
pub struct Scene<'a> {
    pub w: &'a World,
    pub dt: f32,
    pub time: f32,
    /// Shots seen lately: x, z and when.
    pub shots: &'a [(f32, f32, f32)],
    /// Everybody in sight on the ground: where, and how wide.
    pub army: &'a [(Vec2, f32)],
    /// The players' buildings, and trenches dug.
    pub built: &'a [Vec2],
    pub dug: &'a [Vec2],
    pub ground: &'a dyn Fn(f32, f32) -> f32,
}

/// Something of the city to draw: model, place, tint and whether it moves.
pub struct Piece {
    pub model: &'static str,
    pub base: Mat4,
    pub tint: [f32; 3],
    pub moving: f32,
}

/// A stretch of street from one crossing to the next.
struct Street {
    ends: [usize; 2],
    pts: Vec<Vec2>,
    half: f32,
    open: bool,
}

/// The streets traffic can use. Whatever leads nowhere is left out, so a car
/// always has somewhere to go on to.
#[derive(Default)]
struct Net {
    nodes: Vec<Vec2>,
    streets: Vec<Street>,
    /// What closed streets when they were last looked over.
    known: (usize, usize),
}

struct Car {
    paint: usize,
    /// Its way ahead in even steps, and how far along it is.
    way: VecDeque<Vec2>,
    at: f32,
    speed: f32,
    street: usize,
    /// Whether it follows its street from first end to last.
    along: bool,
    /// Crossings on the way: from where to where, which, and whether it has it to itself.
    gates: VecDeque<(f32, f32, usize, bool)>,
    /// Left where it is for good, and how far its lights are still up.
    left: bool,
    lamps: f32,
    /// Seconds it has stood waiting.
    held: f32,
    /// How far something heavy has shoved it, and how flat it is (0..1).
    off: Vec2,
    flat: f32,
    gone: bool,
    turns: u32,
}

#[derive(Default)]
pub struct City {
    map: String,
    /// The lantern on Alcatraz, and the building it stands on.
    lantern: Option<(Vec3, usize)>,
    net: Net,
    cars: Vec<Car>,
    /// Shots up to here have been heard.
    heard: f32,
}

fn right(d: Vec2) -> Vec2 {
    Vec2::new(-d.y, d.x)
}

fn hash(a: u32, b: u32) -> f32 {
    crate::dressing::hash(a as f32, b as f32, 1301)
}

/// A line in even steps.
fn even(pts: &[Vec2], step: f32) -> Vec<Vec2> {
    let mut out = Vec::new();
    let mut run = 0.0;
    for s in pts.windows(2) {
        let len = s[0].distance(s[1]);
        while run < len {
            out.push(s[0].lerp(s[1], run / len));
            run += step;
        }
        run -= len;
    }
    out
}

/// Whether a building of the city stands at `p`.
fn walled(w: &World, p: Vec2) -> bool {
    w.civ.iter().any(|b| {
        let (s, k) = b.rot.sin_cos();
        let d = p - Vec2::new(b.x, b.z);
        (d.x * k + d.y * s).abs() < b.w * 0.5 && (d.y * k - d.x * s).abs() < b.d * 0.5
    })
}

impl Net {
    fn new(id: &str, w: &World) -> Self {
        let roads: Vec<(Vec<Vec2>, f32)> = crate::land::joined(id, w).into_iter().filter(|r| (0.5..1.5).contains(&r.kind)).map(|r| (r.pts.iter().map(|p| Vec2::from(*p)).collect(), r.half)).collect();
        let mut net = Net::default();
        // Where streets meet: crossings, and ends that run into another one.
        let mut meets: Vec<Vec<(f32, usize)>> = vec![Vec::new(); roads.len()];
        let boxes: Vec<(Vec2, Vec2)> = roads.iter().map(|r| r.0.iter().fold((Vec2::MAX, Vec2::MIN), |b, p| (b.0.min(*p), b.1.max(*p)))).collect();
        for i in 0..roads.len() {
            for j in i + 1..roads.len() {
                let (mut si, reach) = (0.0, roads[i].1.max(roads[j].1) + 1.0);
                if (boxes[i].0 - reach).cmpgt(boxes[j].1).any() || (boxes[j].0 - reach).cmpgt(boxes[i].1).any() {
                    continue;
                }
                for a in roads[i].0.windows(2) {
                    let mut sj = 0.0;
                    for b in roads[j].0.windows(2) {
                        let (la, lb) = (a[0].distance(a[1]), b[0].distance(b[1]));
                        if let Some((p, u, v)) = cross(a, b, reach) {
                            let k = net.nodes.iter().position(|q| q.distance(p) < 10.0).unwrap_or_else(|| {
                                net.nodes.push(p);
                                net.nodes.len() - 1
                            });
                            meets[i].push((si + u * la, k));
                            meets[j].push((sj + v * lb, k));
                        }
                        sj += lb;
                    }
                    si += a[0].distance(a[1]);
                }
            }
        }
        for ((pts, half), mut on) in roads.into_iter().zip(meets) {
            on.sort_by(|a, b| a.0.total_cmp(&b.0));
            on.dedup_by_key(|m| m.1);
            let line = even(&pts, 1.0);
            for m in on.windows(2) {
                let (a, b) = (m[0].0.round() as usize, (m[1].0.round() as usize).min(line.len()));
                if b < a + 16 || m[0].1 == m[1].1 {
                    continue;
                }
                let part = line[a..b].to_vec();
                // On firm ground in the city, clear of the bridges, the sites and the bases.
                let fit = |p: &Vec2| {
                    let y = w.height(p.x, p.y);
                    y > 1.0
                        && p.abs().max_element() < w.half - 8.0
                        && !w.decks.iter().any(|d| d.at(p.x, p.y).is_some())
                        && w.starts.iter().all(|s| p.distance((*s).into()) > BASE + 8.0)
                        && w.keepouts.iter().all(|k| p.distance(Vec2::new(k.0, k.1)) > k.2 + half)
                        && (w.height(p.x + 1.0, p.y) - y).abs().max((w.height(p.x, p.y + 1.0) - y).abs()) < 0.4
                };
                if part.iter().all(fit) {
                    net.streets.push(Street { ends: [m[0].1, m[1].1], pts: part, half, open: true });
                }
            }
        }
        net.prune();
        net
    }

    /// Close what has been built on or dug across, and all that leads nowhere since.
    fn look_over(&mut self, c: &Scene) {
        if self.known == (c.built.len(), c.dug.len()) {
            return;
        }
        self.known = (c.built.len(), c.dug.len());
        for s in self.streets.iter_mut().filter(|s| s.open) {
            s.open = !s.pts.iter().step_by(2).any(|p| c.built.iter().any(|b| b.distance_squared(*p) < BASE * BASE) || c.dug.iter().any(|b| b.distance(*p) < s.half + 2.0));
        }
        self.prune();
    }

    fn prune(&mut self) {
        loop {
            let mut n = vec![0u32; self.nodes.len()];
            for e in self.streets.iter().filter(|s| s.open).flat_map(|s| s.ends) {
                n[e] += 1;
            }
            let Some(s) = self.streets.iter_mut().find(|s| s.open && s.ends.iter().any(|&e| n[e] < 2)) else { return };
            s.open = false;
        }
    }

    /// The right-hand lane of a street, clear of its crossings.
    fn lane(&self, k: usize, along: bool) -> Vec<Vec2> {
        let s = &self.streets[k];
        let mut pts: Vec<Vec2> = if along { s.pts.clone() } else { s.pts.iter().rev().copied().collect() };
        let (a, b) = if along { (s.ends[0], s.ends[1]) } else { (s.ends[1], s.ends[0]) };
        let room = |n: usize| self.streets.iter().enumerate().filter(|(j, o)| *j != k && o.ends.contains(&n)).map(|(_, o)| o.half).fold(3.0, f32::max) + 2.6;
        let (ra, rb) = (room(a), room(b));
        let (na, nb) = (self.nodes[a], self.nodes[b]);
        let all = pts.clone();
        pts.retain(|p| p.distance(na) > ra && p.distance(nb) > rb);
        if pts.len() < 3 {
            let m = all.len() / 2;
            pts = all[m - 1..(m + 2).min(all.len())].to_vec();
        }
        let n = pts.len();
        (0..n).map(|i| pts[i] + right((pts[(i + 1).min(n - 1)] - pts[i.saturating_sub(1)]).normalize_or_zero()) * s.half * 0.47).collect()
    }
}

/// Where two pieces of road meet, `reach` metres beyond their ends included.
fn cross(a: &[Vec2], b: &[Vec2], reach: f32) -> Option<(Vec2, f32, f32)> {
    let (r, s) = (a[1] - a[0], b[1] - b[0]);
    let d = r.perp_dot(s);
    if d.abs() < 0.17 * r.length() * s.length() {
        return None;
    }
    let (u, v) = ((b[0] - a[0]).perp_dot(s) / d, (b[0] - a[0]).perp_dot(r) / d);
    let (gu, gv) = (reach / r.length().max(0.1), reach / s.length().max(0.1));
    (u > -gu && u < 1.0 + gu && v > -gv && v < 1.0 + gv).then(|| (a[0] + r * u.clamp(0.0, 1.0), u.clamp(0.0, 1.0), v.clamp(0.0, 1.0)))
}

impl Car {
    fn point(&self, at: f32) -> Vec2 {
        let f = (at / STEP).max(0.0);
        let i = (f as usize).min(self.way.len().saturating_sub(2));
        self.way[i].lerp(self.way[(i + 1).min(self.way.len() - 1)], (f - i as f32).clamp(0.0, 1.0))
    }
    fn middle(&self) -> Vec2 {
        self.point(self.at) + self.off
    }
    /// Which way it points: from its back wheels to its front ones.
    fn way(&self) -> Vec2 {
        (self.point(self.at + 1.3) - self.point(self.at - 1.3)).normalize_or(Vec2::Y)
    }
    fn length(&self) -> f32 {
        self.way.len().saturating_sub(1) as f32 * STEP
    }

    /// Choose the next street and lay the way round the corner into it.
    fn onward(&mut self, net: &Net, seed: u32) -> bool {
        let s = &net.streets[self.street];
        let node = if self.along { s.ends[1] } else { s.ends[0] };
        let end = self.way[self.way.len() - 1];
        let d0 = (end - self.way[self.way.len() - 3]).normalize_or(Vec2::Y);
        self.turns += 1;
        let best = net
            .streets
            .iter()
            .enumerate()
            .filter(|(k, o)| o.open && *k != self.street && o.ends.contains(&node))
            .map(|(k, o)| {
                let along = o.ends[0] == node;
                let n = o.pts.len();
                let out = if along { o.pts[n.min(9) - 1] - o.pts[0] } else { o.pts[n - n.min(9)] - o.pts[n - 1] };
                let straight = out.normalize_or_zero().dot(d0);
                (straight * 0.7 + hash(seed * 977 + self.turns, k as u32) * 1.3 - if straight < -0.75 { 9.0 } else { 0.0 }, k, along)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, k, along)) = best else { return false };
        let lane = net.lane(k, along);
        let (p1, d1) = (lane[0], (lane[1] - lane[0]).normalize_or(d0));
        let h = end.distance(p1) * 0.42;
        let from = self.length();
        let bend: Vec<Vec2> = (0..=24)
            .map(|i| {
                let t = i as f32 / 24.0;
                let u = 1.0 - t;
                end * (u * u * u) + (end + d0 * h) * (3.0 * u * u * t) + (p1 - d1 * h) * (3.0 * u * t * t) + p1 * (t * t * t)
            })
            .collect();
        self.way.extend(even(&[&bend[..], &lane[1..]].concat(), STEP).into_iter().skip(1));
        self.gates.push_back((from, from + bend.windows(2).map(|s| s[0].distance(s[1])).sum::<f32>(), node, false));
        (self.street, self.along) = (k, along);
        true
    }
}

impl City {
    fn settle(&mut self, id: &str, w: &World) {
        *self = City { map: id.to_owned(), ..City::default() };
        if id != "sanfrancisco" {
            return;
        }
        // The tower stands at this corner of the cellhouse model.
        self.lantern = w.civ.iter().position(|c| c.model.contains(":cellhouse:")).map(|i| {
            let c = &w.civ[i];
            let (s, k) = c.rot.sin_cos();
            (Vec3::new(c.x + 10.2 * k - 0.6 * s, c.y + 12.6, c.z + 10.2 * s + 0.6 * k), i)
        });
        self.net = Net::new(id, w);
        // Spread over the whole city, each in its lane somewhere along a street.
        let salt = (w.civ.len() as u32) % 997;
        for i in 0..400u32 {
            if self.cars.len() >= CARS || self.net.streets.is_empty() {
                break;
            }
            let street = (hash(i, salt) * self.net.streets.len() as f32) as usize % self.net.streets.len();
            let along = hash(i, salt + 1) < 0.5;
            let way = even(&self.net.lane(street, along), STEP);
            if !self.net.streets[street].open || way.len() < 24 {
                continue;
            }
            let at = 3.0 + hash(i, salt + 2) * (way.len() as f32 * STEP - 8.0);
            let car = Car { paint: (hash(i, salt + 3) * PAINTS.len() as f32) as usize % PAINTS.len(), way: way.into(), at, speed: SPEED * 0.8, street, along, gates: VecDeque::new(), left: false, lamps: 1.0, held: 0.0, off: Vec2::ZERO, flat: 0.0, gone: false, turns: 0 };
            if self.cars.iter().all(|c| c.middle().distance(car.middle()) > 45.0) {
                self.cars.push(car);
            }
        }
    }

    /// Everybody drives on: in lane, one at a time over a crossing, and no
    /// nearer to whatever stands ahead than is wise.
    pub fn drive(&mut self, c: &Scene) {
        if self.cars.is_empty() || c.dt <= 0.0 {
            return;
        }
        let dt = c.dt.min(0.1);
        self.net.look_over(c);
        let bangs: Vec<Vec2> = c.shots.iter().filter(|s| s.2 > self.heard).map(|s| Vec2::new(s.0, s.1)).collect();
        self.heard = c.time;
        for i in 0..self.cars.len() {
            let (mid, dir) = (self.cars[i].middle(), self.cars[i].way());
            if bangs.iter().any(|b| b.distance(mid) < FRIGHT) {
                self.cars[i].left = true;
            }
            if !self.cars[i].left {
                self.look_ahead(i, c, dt);
            }
            let car = &mut self.cars[i];
            if car.left {
                car.speed = (car.speed - BRAKE * 1.2 * dt).max(0.0);
                car.lamps = (car.lamps - dt * 0.8).max(0.0);
            }
            car.at = (car.at + car.speed * dt).min(car.length());
            while car.at > 24.0 && car.gates.front().is_none_or(|g| g.0 > 12.0) {
                car.way.drain(..20);
                car.at -= 20.0 * STEP;
                car.gates.iter_mut().for_each(|g| (g.0, g.1) = (g.0 - 20.0 * STEP, g.1 - 20.0 * STEP));
            }
            // A hull coming through pushes it aside; against a wall it is driven flat.
            for (p, r) in c.army.iter().filter(|a| a.1 > 1.0) {
                let along = (*p - mid).dot(dir).clamp(-1.3, 1.3);
                let gap = mid + dir * along - *p;
                let over = r * WIDE + 0.85 - gap.length();
                if over > 0.0 {
                    let out = if gap.length() > 0.1 { gap.normalize() } else { right(dir) };
                    let push = out * over.min(6.0 * dt);
                    if walled(c.w, mid + push + out * 1.2) {
                        car.flat = (car.flat + dt * 2.5).min(1.0);
                    } else {
                        car.off += push;
                    }
                    car.left = true;
                }
            }
            let mid = car.middle();
            car.gone |= c.built.iter().any(|b| b.distance(mid) < 4.5);
        }
        self.cars.retain(|c| !c.gone);
    }

    /// How fast car `i` may go: its way is laid on, and what is ahead of it sets the pace.
    fn look_ahead(&mut self, i: usize, c: &Scene, dt: f32) {
        while self.cars[i].length() - self.cars[i].at < 26.0 {
            if !self.cars[i].onward(&self.net, i as u32 + 1) {
                break;
            }
        }
        let car = &self.cars[i];
        let mut room = car.length() - car.at - 2.2;
        if room < 0.5 {
            // The road is closed ahead.
            self.cars[i].left = true;
            return;
        }
        let mine = car.at;
        // Crossings behind it are free again; the next one it must have to itself.
        let mut take = None;
        for (k, g) in car.gates.iter().enumerate() {
            if g.3 || mine > g.1 + 2.5 {
                continue;
            }
            let ahead = g.0 - mine - 2.1;
            if ahead < 12.0 {
                let busy = self.cars.iter().enumerate().any(|(j, o)| j != i && (!o.left && o.gates.iter().any(|q| q.2 == g.2 && q.3) || o.left && o.middle().distance(self.net.nodes[g.2]) < 7.0));
                if busy { room = room.min(ahead) } else { take = Some(k) }
            }
            break;
        }
        // Whoever stands or drives in the lane ahead.
        let look = 2.1 + car.speed * car.speed / (2.0 * BRAKE) + 5.0;
        let mid = car.middle();
        let near: Vec<(Vec2, f32)> = c
            .army
            .iter()
            .map(|a| (a.0, a.1 * WIDE))
            .chain(self.cars.iter().enumerate().filter(|(j, _)| *j != i).flat_map(|(_, o)| [-1.2, 1.2].map(|k| (o.middle() + o.way() * k, 0.85))))
            .chain(c.dug.iter().map(|p| (*p, 1.4)))
            .chain(c.built.iter().map(|p| (*p, 5.0)))
            .filter(|(p, r)| p.distance(mid) < look + r + 2.0)
            .collect();
        let mut s = 2.1;
        while s < look && !near.is_empty() {
            let p = car.point(mine + s);
            if near.iter().any(|(q, r)| q.distance(p) < r + 0.95) {
                room = room.min(s - 2.1 - 1.6);
                break;
            }
            s += STEP;
        }
        // Slower into a bend.
        let bend = car.way().angle_to((car.point(mine + 7.0) - car.point(mine + 5.5)).normalize_or(car.way())).abs();
        let pace = (SPEED * (0.88 + 0.2 * hash(i as u32, 5)) / (1.0 + 1.1 * bend)).min((2.0 * BRAKE * 0.7 * room.max(0.0)).sqrt());
        let car = &mut self.cars[i];
        if let Some(k) = take {
            car.gates[k].3 = true;
        }
        while car.gates.front().is_some_and(|g| car.at > g.1 + 2.5) {
            car.gates.pop_front();
        }
        car.speed = if car.speed < pace { (car.speed + 2.4 * dt).min(pace) } else { (car.speed - BRAKE * 1.6 * dt).max(pace) };
        if room <= 0.05 {
            car.speed = 0.0;
        }
        car.held = if car.speed < 0.2 { car.held + dt } else { 0.0 };
        car.left |= car.held > PATIENCE;
    }

    /// The cars as they stand on the ground, and their lights.
    pub fn pieces(&self, c: &Scene, fx: &mut Fx) -> Vec<Piece> {
        let mut out = Vec::new();
        for car in &self.cars {
            let (mid, dir) = (car.middle(), car.way());
            let side = right(dir);
            let h = |p: Vec2| (c.ground)(p.x, p.y);
            let (front, back, r, l) = (h(mid + dir * 1.3), h(mid - dir * 1.3), h(mid + side * 0.8), h(mid - side * 0.8));
            let z = Vec3::new(dir.x * 2.6, front - back, dir.y * 2.6).normalize();
            let x = Vec3::new(-side.x * 1.6, l - r, -side.y * 1.6).normalize();
            let y = z.cross(x).normalize();
            let x = y.cross(z);
            let at = Vec3::new(mid.x, (front + back) * 0.5, mid.y);
            let (model, tint) = PAINTS[car.paint];
            out.push(Piece { model, base: Mat4::from_cols(x.extend(0.0), (y * (1.0 - 0.55 * car.flat)).extend(0.0), z.extend(0.0), at.extend(1.0)), tint, moving: (car.speed / 3.0).min(1.0) });
            if car.lamps > 0.0 {
                let k = car.lamps;
                for s in [-0.58, 0.58] {
                    fx.dot(at + z * 2.2 + y * 0.62 + x * s, [0.95 * k, 0.88 * k, 0.68 * k], 0.34);
                    fx.dot(at - z * 2.2 + y * 0.68 + x * s, [0.5 * k, 0.03 * k, 0.015 * k], 0.3);
                }
                let k = 0.6 * k;
                let q = at + z * 7.2;
                fx.now.push(Sprite { pos: [q.x, at.y, q.z, 4.0], col: [0.09 * k, 0.081 * k, 0.058 * k, 0.0], axis: [z.x * 5.4, 0.0, z.z * 5.4, 22.0], side: [0.0, 0.0, 0.0, 0.5] });
            }
        }
        out
    }

    /// The light on Alcatraz: a pale beam from the lamp down to the water, and
    /// a faint pool where it gets there. `stands` says whether a building of
    /// the map does.
    pub fn lighthouse(&self, w: &World, fx: &mut Fx, time: f32, eye: Vec3, stands: impl Fn(usize) -> bool) {
        let Some((p, _)) = self.lantern.filter(|l| stands(l.1)) else { return };
        let (s, c) = (time / TURN * std::f32::consts::TAU).sin_cos();
        let out = Vec3::new(s, 0.0, c);
        // Brighter for a moment as it swings past the viewer.
        let at = (eye - p).with_y(0.0).normalize_or_zero().dot(out).max(0.0).powi(24);
        fx.dot(p, [0.9, 0.78, 0.54].map(|v| v * (0.5 + 0.7 * at)), 0.8);
        let glow = |k: f32| [k, k * 0.92, k * 0.74, 0.0];
        fx.now.push(Sprite { pos: [p.x, p.y, p.z, 1.0], col: glow(0.034 + 0.02 * at), axis: [out.x * BEAM, -p.y, out.z * BEAM, 23.0], side: [24.0, 0.0, 0.0, 1.0] });
        // None on dry land, and it comes and goes softly along a shore.
        let q = p + out * BEAM * 0.84;
        let k = 0.026 * (-w.height(q.x, q.z) / 2.5).clamp(0.0, 1.0);
        if k > 0.0 {
            fx.now.push(Sprite { pos: [q.x, 0.3, q.z, 13.0], col: glow(k), axis: [out.x * 20.0, 0.0, out.z * 20.0, 22.0], side: [0.0, 0.0, 0.0, 1.5] });
        }
    }

    pub fn begin(&mut self, id: &str, w: &World) {
        if self.map != id {
            self.settle(id, w);
        }
    }

    /// Whether this map has a city with somebody in it.
    pub fn awake(&self) -> bool {
        !self.net.streets.is_empty()
    }
}

