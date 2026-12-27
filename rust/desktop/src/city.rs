//! People still about: cars, vans and tractors on every map's roads, and San
//! Francisco by night, with the light on Alcatraz turning out over the bay, a
//! cable car and a ferry. Decoration only, like `life.rs`: nothing here reads
//! into or changes the match, and it goes by no more than the viewer can see.
use crate::assets3d::{Models, World};
use crate::fx::{Fx, Sprite};
use crate::near::{Glow, Hull, Scene as Night, LAMP};
use crate::motors::{self, Drive, Make, Rolling, MAKES};
use crate::props::{hull, Mesh};
use glam::{Mat4, Vec2, Vec3};
use std::collections::VecDeque;

/// One turn of the light, seconds, and how far its beam can be seen.
const TURN: f32 = 10.0;
const BEAM: f32 = 104.0;

/// Cars about at most, how fast they go, and how hard they brake. Few: by
/// night a pair of moving lights is how the army is seen from afar.
const CARS: usize = 12;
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
/// The cable car's street, from the waterfront into town, and its pace.
const RAILS: [Vec2; 4] = [Vec2::new(55.1, -120.0), Vec2::new(60.4, -84.5), Vec2::new(65.0, -48.0), Vec2::new(74.2, 11.0)];
const TRAM: f32 = 4.2;
/// The ferry's lane from the Ferry Building to Treasure Island, its pace, and
/// where the stage it ties up to over there begins and which way it runs ashore.
const LANE: [Vec2; 7] = [Vec2::new(200.5, -67.2), Vec2::new(212.0, -75.2), Vec2::new(225.0, -98.0), Vec2::new(234.0, -135.0), Vec2::new(243.0, -170.0), Vec2::new(250.0, -184.0), Vec2::new(259.0, -188.0)];
const FERRY: f32 = 5.2;
const STAGE: (Vec2, Vec2) = (Vec2::new(268.6, -189.6), Vec2::new(0.985, -0.17));
/// A warship this near, and the ferry goes no farther.
const WARY: f32 = 50.0;
/// What drives about in each kind of country: how often one comes by in town
/// and on the land. Never in the colour of a side.
#[rustfmt::skip]
const LOT: [(&str, &[(&str, f32, f32)]); 6] = [
    ("night", &[("saloon", 4.0, 4.0), ("hatch", 3.0, 3.0), ("wagon", 1.0, 1.0), ("van", 1.5, 1.5)]),
    ("temperate", &[("saloon", 4.0, 1.6), ("hatch", 4.0, 1.6), ("wagon", 1.0, 1.0), ("van", 2.5, 1.4), ("pickup", 0.5, 1.4), ("bus", 1.6, 0.0), ("coach", 0.3, 0.9), ("lorry", 1.0, 1.5), ("tanker", 0.4, 1.0), ("timber", 0.0, 1.0), ("tractor", 0.0, 2.0), ("moto", 0.6, 0.6)]),
    ("winter", &[("boxy", 1.8, 1.0), ("saloon", 1.0, 0.4), ("wagon", 3.0, 2.0), ("loaf", 1.6, 1.4), ("van", 1.0, 0.6), ("bus", 1.2, 0.0), ("lorry", 0.8, 1.4), ("timber", 0.2, 2.0), ("plough", 1.0, 1.8), ("tanker", 0.4, 0.9)]),
    ("steppe", &[("boxy", 3.0, 1.6), ("loaf", 2.0, 2.0), ("lorry", 1.0, 1.8), ("tractor", 0.2, 2.0), ("farm", 1.0, 1.8), ("mini", 1.4, 0.7), ("bus", 0.9, 0.0), ("moto", 0.8, 0.8), ("tanker", 0.4, 0.9), ("carrier", 0.3, 0.8)]),
    ("desert", &[("pickup", 2.0, 2.4), ("water", 1.0, 1.5), ("wagon", 2.5, 2.0), ("boxy", 2.0, 1.0), ("mini", 2.0, 1.0), ("carrier", 1.4, 2.4), ("tanker", 0.4, 1.3), ("moto", 1.2, 0.7), ("tuk", 1.0, 0.0), ("coach", 0.3, 0.9)]),
    ("tropical", &[("painted", 2.0, 2.0), ("tuk", 3.0, 0.4), ("moto", 3.0, 1.4), ("mini", 1.6, 1.0), ("farm", 1.0, 2.0), ("cane", 0.0, 2.0), ("crates", 0.0, 1.5), ("lorry", 0.8, 1.0), ("hatch", 1.6, 0.5), ("saloon", 1.0, 0.4)]),
];
/// Shots nearer than this stop a car outside the city; farther off its driver
/// puts his foot down.
const NEAR_MISS: f32 = 20.0;
const PAINTS: [u32; 9] = [0xe6e4dc, 0xe0ddd2, 0xaeb2b4, 0x6c7074, 0x2f3235, 0xc2b392, 0x6b5744, 0x5d2f2a, 0x46555a];

/// What the viewer knows of the match this frame.
pub struct Scene<'a> {
    pub w: &'a World,
    pub dt: f32,
    pub time: f32,
    /// How far people have their lights on.
    pub lit: f32,
    /// Shots seen lately: x, z and when.
    pub shots: &'a [(f32, f32, f32)],
    /// Everybody in sight on the ground, and every ship: where, and how wide.
    pub army: &'a [(Vec2, f32)],
    pub ships: &'a [(Vec2, f32)],
    /// The players' buildings, and trenches dug.
    pub built: &'a [Vec2],
    pub dug: &'a [Vec2],
    pub ground: &'a dyn Fn(f32, f32) -> f32,
    /// Whether water closes a place to wheels.
    pub wet: &'a dyn Fn(f32, f32) -> bool,
    /// Where the camera looks, and how far from there anything can be on the screen.
    pub view: (Vec2, f32),
    /// Whether the viewer has eyes on a place.
    pub sees: &'a dyn Fn(f32, f32) -> bool,
}

/// Keys of the city's own lights, clear of everybody else's.
const KEY: u64 = 1 << 43;

/// A lamp of something that goes about, `y` over the ground.
fn lamp(key: u64, x: f32, y: f32, z: f32, k: f32, r: f32) -> Glow {
    Glow { key: KEY | key, p: Vec3::new(x, y, z), way: Vec3::ZERO, hue: LAMP, k, r }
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
    /// Part of a roundabout: driven one way only, against its points.
    round: bool,
}

/// The streets traffic can use. Whatever leads nowhere is left out, so a car
/// always has somewhere to go on to.
#[derive(Default)]
struct Net {
    nodes: Vec<Vec2>,
    streets: Vec<Street>,
    /// Country roads end somewhere: there they turn round and go back.
    turns: bool,
    /// What closed streets when they were last looked over.
    known: (usize, usize, usize),
    /// Where they cross bridges: which street, a place on the deck and its height.
    decks: Vec<(usize, Vec2, f32)>,
}

struct Car {
    id: u64,
    paint: usize,
    make: &'static Make,
    /// Seconds a fright still lasts, and until a driver who ran comes back.
    fear: f32,
    back: f32,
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
    /// Its speed a moment ago, how it leans and steers, and its heading.
    was: f32,
    pose: Drive,
    yaw: f32,
}

/// Something that goes to and fro on one line for as long as it is let.
#[derive(Default)]
struct Shuttle {
    way: Vec<Vec2>,
    at: f32,
    speed: f32,
    back: bool,
    /// Seconds left at this end, and how long it has been kept waiting.
    stay: f32,
    held: f32,
    left: bool,
    lamps: f32,
    off: Vec2,
}

impl Shuttle {
    fn new(pts: &[Vec2], at: f32) -> Self {
        let way = even(&bent(pts), STEP);
        Shuttle { at: way.len() as f32 * STEP * at, way, lamps: 1.0, ..Shuttle::default() }
    }
    fn point(&self, at: f32) -> Vec2 {
        let f = (at / STEP).clamp(0.0, (self.way.len() - 1) as f32);
        let i = (f as usize).min(self.way.len() - 2);
        self.way[i].lerp(self.way[i + 1], f - i as f32)
    }
    fn middle(&self) -> Vec2 {
        self.point(self.at) + self.off
    }
    /// Which way it lies, `half` its length; the same going out and coming back.
    fn lies(&self, half: f32) -> Vec2 {
        let end = (self.way.len() - 1) as f32 * STEP;
        let at = self.at.clamp(half, end - half);
        (self.point(at + half) - self.point(at - half)).normalize_or(Vec2::Y)
    }
    fn go(&mut self, dt: f32, pace: f32, haste: f32, room: f32, stay: f32) {
        if self.left {
            self.speed = (self.speed - haste * dt).max(0.0);
            self.lamps = (self.lamps - dt * 0.6).max(0.0);
        } else if self.stay > 0.0 {
            self.stay -= dt;
            self.speed = 0.0;
            return;
        }
        let end = (self.way.len() - 1) as f32 * STEP;
        let rest = if self.back { self.at } else { end - self.at };
        if !self.left {
            let top = pace.min((2.0 * haste * 0.7 * rest.min(room).max(0.0)).sqrt() + if room > 0.2 { 0.08 } else { 0.0 });
            self.speed = if self.speed < top { (self.speed + haste * dt).min(top) } else { (self.speed - haste * 1.6 * dt).max(top) };
            self.held = if room < 0.5 { self.held + dt } else { 0.0 };
            self.left = self.held > PATIENCE;
            if rest < 0.05 {
                (self.back, self.stay) = (!self.back, stay);
            }
        }
        self.at = (self.at + if self.back { -self.speed } else { self.speed } * dt).clamp(0.0, end);
    }
}

/// A smooth line through all of `pts`.
fn bent(pts: &[Vec2]) -> Vec<Vec2> {
    let mut out = Vec::new();
    for k in 0..pts.len() - 1 {
        let (a, b, c, d) = (pts[k.saturating_sub(1)], pts[k], pts[k + 1], pts[(k + 2).min(pts.len() - 1)]);
        out.extend((0..16).map(|i| {
            let t = i as f32 / 16.0;
            (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t + (b * 3.0 - a - c * 3.0 + d) * t * t * t) * 0.5
        }));
    }
    out.push(pts[pts.len() - 1]);
    out
}

/// How far `p` is from a line of points.
fn beside(p: Vec2, line: &[Vec2]) -> f32 {
    line.windows(2).map(|s| crate::land::seg(p.x, p.y, s[0].into(), s[1].into())).fold(f32::MAX, f32::min)
}

/// Whether something moored at (x, z) would lie in the ferry's way.
pub fn in_lane(x: f32, z: f32) -> bool {
    beside(Vec2::new(x, z), &LANE) < 15.0
}

#[derive(Default)]
pub struct City {
    map: String,
    /// San Francisco itself, not some road on the land.
    town: bool,
    /// The lantern on Alcatraz, and the building it stands on.
    lantern: Option<(Vec3, usize)>,
    net: Net,
    cars: Vec<Car>,
    tram: Option<Shuttle>,
    ferry: Option<Shuttle>,
    /// How many cars belong here, and seconds until another may turn up.
    most: usize,
    due: f32,
    /// Shots up to here have been heard.
    heard: f32,
    /// Where big strikes have come down; the streets there stay dark.
    pub dark: Vec<[f32; 2]>,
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

/// Whether a building of the city stands within `by` metres of `p`.
pub fn walled(w: &World, p: Vec2, by: f32) -> bool {
    w.civ.iter().any(|b| {
        let d = p - Vec2::new(b.x, b.z);
        if d.x.abs().max(d.y.abs()) > (b.w + b.d) * 0.5 + by {
            return false;
        }
        let (s, k) = b.rot.sin_cos();
        (d.x * k + d.y * s).abs() < b.w * 0.5 + by && (d.y * k - d.x * s).abs() < b.d * 0.5 + by
    })
}

impl Net {
    fn new(id: &str, w: &World) -> Self {
        let town = id == "sanfrancisco";
        let roads: Vec<(Vec<Vec2>, f32, bool)> = crate::land::joined(id, w).into_iter().filter(|r| if town { (0.5..1.5).contains(&r.kind) } else { r.kind < 1.5 && r.half > 1.9 }).map(|r| (r.pts.iter().map(|p| Vec2::from(*p)).collect(), r.half, r.kind == 0.45)).collect();
        let isles = if town { Vec::new() } else { crate::land::roundabouts(id) };
        let mut net = Net { turns: !town, ..Net::default() };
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
        for ((pts, half, round), mut on) in roads.into_iter().zip(meets) {
            on.sort_by(|a, b| a.0.total_cmp(&b.0));
            on.dedup_by_key(|m| m.1);
            let mut line = even(&pts, 1.0);
            if round {
                // Cut open where the first road comes in, so that it closes there.
                let Some(&(s, k)) = on.first() else { continue };
                let at = s.round() as usize % line.len();
                line.rotate_left(at);
                on.iter_mut().for_each(|m| m.0 -= s);
                on.push((line.len() as f32, k));
            } else if !town && line.len() > 24 {
                let n = line.len() - 1;
                let mut node = |p: Vec2| {
                    net.nodes.push(p);
                    net.nodes.len() - 1
                };
                let ring = line[0].distance(line[n]) < 3.0;
                if on.first().is_none_or(|m| m.0 > 12.0) {
                    let k = node(line[0]);
                    on.insert(0, (0.0, k));
                    if ring {
                        on.push((n as f32 * 0.5, node(line[n / 2])));
                        on.push((n as f32, k));
                        on.sort_by(|a, b| a.0.total_cmp(&b.0));
                    }
                }
                if !ring && on.last().is_none_or(|m| m.0 < n as f32 - 12.0) {
                    on.push((n as f32, node(line[n])));
                }
            }
            for m in on.windows(2) {
                let (a, b) = (m[0].0.round() as usize, (m[1].0.round() as usize).min(line.len()));
                if b < a + if round { 6 } else { 16 } || m[0].1 == m[1].1 {
                    continue;
                }
                let part = line[a..b].to_vec();
                // On firm ground in the city, clear of the bridges, the sites and the bases.
                let fit = |p: &Vec2| {
                    if !town && w.decks.iter().any(|d| d.at(p.x, p.y).is_some()) {
                        return true;
                    }
                    let y = w.height(p.x, p.y);
                    y > 1.0
                        && p.abs().max_element() < w.half - 8.0
                        && !w.decks.iter().any(|d| d.at(p.x, p.y).is_some())
                        && w.starts.iter().all(|s| p.distance((*s).into()) > BASE + 8.0)
                        && w.keepouts.iter().all(|k| {
                            let isle = isles.iter().find(|q| (q[0] - k.0).hypot(q[1] - k.1) < 2.0);
                            p.distance(Vec2::new(k.0, k.1)) > isle.map_or(k.2 + half, |q| q[2] + 1.5)
                        })
                        && (w.height(p.x + 1.0, p.y) - y).abs().max((w.height(p.x, p.y + 1.0) - y).abs()) < 0.4
                };
                // The cable car has its street to itself.
                let rails = beside(part[part.len() / 2], &RAILS) < 2.0;
                // One landmark stands in the middle of a street.
                let clear = |i: usize| {
                    let side = right((part[(i + 1).min(part.len() - 1)] - part[i.saturating_sub(1)]).normalize_or_zero()) * half * 0.47;
                    !walled(w, part[i] + side, 1.2) && !walled(w, part[i] - side, 1.2)
                };
                if town {
                    if !rails && part.iter().all(fit) && (0..part.len()).step_by(2).all(clear) {
                        net.streets.push(Street { ends: [m[0].1, m[1].1], pts: part, half, open: true, round });
                    }
                    continue;
                }
                if round {
                    if part.iter().all(fit) {
                        net.streets.push(Street { ends: [m[0].1, m[1].1], pts: part, half, open: true, round });
                    }
                    continue;
                }
                // As far as it goes: up to a bridge, a site or a base, and on from there.
                let good: Vec<bool> = (0..part.len()).map(|i| fit(&part[i]) && (i % 2 == 1 || clear(i))).collect();
                let mut i = 0;
                while i < good.len() {
                    let n = good[i..].iter().take_while(|g| **g).count();
                    if n >= 28 {
                        let mut end = |at: usize, whole: bool, k: usize| if whole { k } else { net.nodes.push(part[at]); net.nodes.len() - 1 };
                        let ends = [end(i, i == 0, m[0].1), end(i + n - 1, i + n == good.len(), m[1].1)];
                        net.streets.push(Street { ends, pts: part[i..i + n].to_vec(), half, open: true, round });
                    }
                    i += n + 1;
                }
            }
        }
        for (k, s) in net.streets.iter().enumerate().filter(|_| !town) {
            net.decks.extend(s.pts.iter().step_by(4).filter_map(|p| w.decks.iter().find_map(|d| d.at(p.x, p.y)).map(|y| (k, *p, y))));
        }
        net.prune();
        net
    }

    /// Close what has been built on or dug across, and all that leads nowhere since.
    fn look_over(&mut self, c: &Scene) {
        let down = |d: &&(usize, Vec2, f32)| (c.ground)(d.1.x, d.1.y) < d.2 - 0.8;
        let fallen = self.decks.iter().filter(down).count();
        if self.known == (c.built.len(), c.dug.len(), fallen) {
            return;
        }
        self.known = (c.built.len(), c.dug.len(), fallen);
        let shut: Vec<usize> = self.decks.iter().filter(down).map(|d| d.0).collect();
        // Out in the country a mended bridge opens the road again.
        let again = self.turns;
        for (k, s) in self.streets.iter_mut().enumerate().filter(|(_, s)| s.open || again) {
            s.open = !shut.contains(&k) && !s.pts.iter().step_by(2).any(|p| c.built.iter().any(|b| b.distance_squared(*p) < BASE * BASE) || c.dug.iter().any(|b| b.distance(*p) < s.half + 2.0));
        }
        self.prune();
    }

    /// Which way a street leads away from its first end, or from its last.
    fn leads(&self, k: usize, along: bool) -> Vec2 {
        let p = &self.streets[k].pts;
        let n = p.len();
        if along { p[n.min(9) - 1] - p[0] } else { p[n - n.min(9)] - p[n - 1] }.normalize_or_zero()
    }

    /// Where a car can go on to at the end of street `k`, driven `along` it or
    /// back: which street, which way, and how straight on. No hairpins.
    fn exits(&self, k: usize, along: bool) -> impl Iterator<Item = (usize, bool, f32)> + '_ {
        let node = self.streets[k].ends[usize::from(along)];
        let d = -self.leads(k, !along);
        self.streets.iter().enumerate().filter(move |(j, o)| o.open && *j != k && o.ends.contains(&node)).filter_map(move |(j, o)| {
            let on = o.ends[0] == node;
            let straight = self.leads(j, on).dot(d);
            (straight > -0.3 && !(o.round && on)).then_some((j, on, straight))
        })
    }

    fn prune(&mut self) {
        if self.turns {
            return;
        }
        while let Some(k) = (0..self.streets.len()).find(|&k| self.streets[k].open && [false, true].iter().any(|&a| self.exits(k, a).next().is_none())) {
            self.streets[k].open = false;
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
        let l = self.make.half * 0.62;
        (self.point(self.at + l) - self.point(self.at - l)).normalize_or(Vec2::Y)
    }
    /// Wheels roll, front ones turn into the bend, and the body sits back on
    /// its springs, dips when it brakes and leans out of a turn.
    fn ride(&mut self, was: f32, dt: f32) {
        let d = self.way();
        let yaw = d.x.atan2(d.y);
        let turn = |a: f32| (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let round = turn(yaw - std::mem::replace(&mut self.yaw, yaw));
        let l = self.make.half;
        let on = (self.point(self.at + l * 1.9) - self.point(self.at + l * 0.4)).normalize_or(d);
        let k = |s: f32| (dt * s).min(1.0);
        let p = &mut self.pose;
        p.run += self.speed * dt;
        p.steer += (turn(on.x.atan2(on.y) - yaw).clamp(-0.6, 0.6) - p.steer) * k(5.0);
        let push = (self.speed - was) / dt;
        p.dip += ((-push * 0.011).clamp(-0.03, 0.035) + 0.004 * (p.run * 1.7).sin() * (self.speed / 4.0).min(1.0) - p.dip) * k(4.0);
        p.lean += ((round / dt * self.speed * 0.006).clamp(-0.035, 0.035) - p.lean) * k(3.0);
        // The trailer comes after.
        p.hitch = (p.hitch - round - self.speed / 2.9 * p.hitch.sin() * dt).clamp(-1.1, 1.1);
    }
    fn length(&self) -> f32 {
        self.way.len().saturating_sub(1) as f32 * STEP
    }

    /// Choose the next street and lay the way round the corner into it.
    fn onward(&mut self, net: &Net, seed: u32) -> bool {
        let node = net.streets[self.street].ends[usize::from(self.along)];
        let end = self.way[self.way.len() - 1];
        let d0 = (end - self.way[self.way.len() - 3]).normalize_or(Vec2::Y);
        self.turns += 1;
        let best = net.exits(self.street, self.along).map(|(k, along, straight)| (straight * 0.7 + hash(seed * 977 + self.turns, k as u32) * 1.3, k, along)).max_by(|a, b| a.0.total_cmp(&b.0));
        let round = best.is_none();
        let Some((_, k, along)) = best.or((net.turns && net.streets[self.street].open).then_some((0.0, self.street, !self.along))) else { return false };
        let lane = net.lane(k, along);
        let (p1, d1) = (lane[0], (lane[1] - lane[0]).normalize_or(d0));
        let h = if round { 5.0 } else { end.distance(p1) * 0.42 };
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
        self.town = id == "sanfrancisco";
        self.net = Net::new(id, w);
        if self.town {
            // The tower stands at this corner of the cellhouse model.
            self.lantern = w.civ.iter().position(|c| c.model.contains(":cellhouse:")).map(|i| {
                let c = &w.civ[i];
                let (s, k) = c.rot.sin_cos();
                (Vec3::new(c.x + 10.2 * k - 0.6 * s, c.y + 12.6, c.z + 10.2 * s + 0.6 * k), i)
            });
            self.tram = Some(Shuttle::new(&RAILS, 0.3));
            self.ferry = Some(Shuttle::new(&LANE, 0.0));
        }
        // Spread over the whole map, each in its lane somewhere along a street.
        let len: f32 = self.net.streets.iter().map(|s| s.pts.len() as f32).sum();
        self.most = if self.town { CARS } else { ((len / 35.0) as usize).min(28) };
        let gap = if self.town { 70.0 } else { 20.0 };
        for i in 0..400u32 {
            if self.cars.len() >= self.most {
                break;
            }
            if let Some(car) = self.another(w, i).filter(|n| self.cars.iter().all(|c| c.middle().distance(n.middle()) > gap)) {
                self.cars.push(car);
            }
        }
    }

    /// Car `i` somewhere on an open street, already on its way.
    fn another(&self, w: &World, i: u32) -> Option<Car> {
        let salt = (w.civ.len() as u32) % 997;
        let land = if self.town { "night" } else { w.info["biome"].as_str().unwrap_or("temperate") };
        let lot = LOT.iter().find(|l| l.0 == land).unwrap_or(&LOT[1]).1;
        let street = (hash(i, salt) * self.net.streets.len() as f32) as usize % self.net.streets.len().max(1);
        let on = self.net.streets.get(street).filter(|s| s.open)?;
        let along = hash(i, salt + 1) < 0.5 && !on.round;
        let way = even(&self.net.lane(street, along), STEP);
        if way.len() < 24 {
            return None;
        }
        let at = 3.0 + hash(i, salt + 2) * (way.len() as f32 * STEP - 8.0);
        let mid = way[(at / STEP) as usize % way.len()];
        // Tractors stay out of town, buses in it.
        let houses = w.civ.iter().filter(|c| mid.distance(Vec2::new(c.x, c.z)) < 45.0).count();
        let much = |k: &(&str, f32, f32)| if houses > 5 { k.1 } else { k.2 };
        let mut left = hash(i, salt + 4) * lot.iter().map(much).sum::<f32>();
        let name = lot.iter().find(|k| { left -= much(k); left < 0.0 }).map_or(lot[0].0, |k| k.0);
        let make = MAKES.iter().find(|m| m.id.strip_prefix("car:") == Some(name)).unwrap_or(&MAKES[0]);
        Some(Car { id: u64::from(i), paint: (hash(i, salt + 3) * PAINTS.len() as f32) as usize % PAINTS.len(), make, fear: 0.0, back: 0.0, way: way.into(), at, speed: SPEED * 0.8 * make.pace, street, along, gates: VecDeque::new(), left: false, lamps: 1.0, held: 0.0, off: Vec2::ZERO, flat: 0.0, gone: false, turns: 0, was: 0.0, pose: Drive::default(), yaw: 0.0 })
    }

    /// Life goes on after a fight: out of everybody's sight what was run over is
    /// towed off, and somebody else comes along the road.
    fn refill(&mut self, c: &Scene, dt: f32) {
        let hid = |p: Vec2| p.distance(c.view.0) > c.view.1;
        self.due -= dt;
        if self.due > 0.0 || self.net.streets.is_empty() {
            return;
        }
        self.due = 2.5;
        if let Some(k) = self.cars.iter().position(|a| a.left && a.speed <= 0.0 && (a.flat > 0.0 || a.off.length() > 0.3 || a.held > PATIENCE) && hid(a.middle())) {
            self.cars.swap_remove(k);
        }
        if self.cars.iter().filter(|a| !a.left).count() >= self.most || self.cars.len() >= self.most + 10 {
            return;
        }
        let quiet = |p: Vec2| !(c.wet)(p.x, p.y) && c.shots.iter().all(|s| Vec2::new(s.0, s.1).distance(p) > FRIGHT) && c.army.iter().all(|a| a.0.distance(p) > 12.0 + a.1) && self.cars.iter().all(|a| a.middle().distance(p) > 20.0);
        let salt = 1000 + (c.time * 7.0) as u32 * 8;
        let new = (0..8).filter_map(|k| self.another(c.w, salt + k)).find(|n| hid(n.middle()) && quiet(n.middle()));
        self.cars.extend(new);
    }

    /// Everybody drives on: in lane, one at a time over a crossing, and no
    /// nearer to whatever stands ahead than is wise.
    pub fn drive(&mut self, c: &Scene) {
        if c.dt <= 0.0 {
            return;
        }
        let dt = c.dt.min(0.1);
        self.net.look_over(c);
        let bangs: Vec<Vec2> = c.shots.iter().filter(|s| s.2 > self.heard).map(|s| Vec2::new(s.0, s.1)).collect();
        self.heard = c.time;
        self.shuttles(c, dt, &bangs);
        for i in 0..self.cars.len() {
            let (mid, dir) = (self.cars[i].middle(), self.cars[i].way());
            let near = bangs.iter().map(|b| b.distance(mid)).fold(f32::MAX, f32::min);
            if near < if self.town { FRIGHT } else { NEAR_MISS } {
                self.cars[i].left = true;
            }
            if !self.town {
                let car = &mut self.cars[i];
                car.fear = if near < FRIGHT { 7.0 } else { (car.fear - dt).max(0.0) };
                // Whoever ran comes back once it has been quiet for a while, if
                // there is a car left to come back to.
                car.back = if !car.left || car.fear > 0.0 { 25.0 + 40.0 * hash(i as u32, 6) } else { car.back - dt };
                if car.left && car.back <= 0.0 && car.flat == 0.0 && car.off.length() < 0.3 {
                    (car.left, car.held, car.lamps) = (false, 0.0, 1.0);
                }
            }
            if !self.cars[i].left {
                self.look_ahead(i, c, dt);
            }
            let car = &mut self.cars[i];
            let was = std::mem::replace(&mut car.was, car.speed);
            if car.left {
                car.speed = (car.speed - BRAKE * 1.2 * dt).max(0.0);
                car.lamps = (car.lamps - dt * 0.8).max(0.0);
            }
            car.at = (car.at + car.speed * dt).min(car.length());
            car.ride(was, dt);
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
                    if walled(c.w, mid + push + out * 1.2, 0.0) {
                        car.flat = (car.flat + dt * 2.5).min(1.0);
                    } else {
                        car.off += push;
                    }
                    car.left = true;
                }
            }
            let mid = car.middle();
            car.gone |= c.built.iter().any(|b| b.distance(mid) < 4.5) || !self.town && (c.ground)(mid.x, mid.y) < 0.1;
        }
        self.cars.retain(|c| !c.gone);
        if !self.town {
            self.refill(c, dt);
        }
    }

    fn shuttles(&mut self, c: &Scene, dt: f32, bangs: &[Vec2]) {
        if let Some(t) = &mut self.tram {
            let (mid, way) = (t.middle(), t.lies(2.6));
            let ahead = if t.back { -way } else { way };
            t.left |= bangs.iter().any(|b| b.distance(mid) < FRIGHT) || c.built.iter().any(|b| b.distance(mid) < BASE) || c.dug.iter().any(|b| b.distance(mid) < 6.0);
            let room = c.army.iter().map(|a| (a.0, a.1 * WIDE)).chain(self.cars.iter().map(|o| (o.middle(), 1.5))).filter_map(|(p, r)| {
                let d = p - mid;
                let far = d.dot(ahead);
                (far > 0.0 && far < 16.0 && d.perp_dot(ahead).abs() < r + 1.35).then_some(far - r - 5.6)
            });
            let room = room.fold(f32::MAX, f32::min);
            t.go(dt, TRAM, 1.1, room, 9.0);
        }
        if let Some(t) = &mut self.ferry {
            let mid = t.middle();
            t.left |= bangs.iter().any(|b| b.distance(mid) < FRIGHT) || c.ships.iter().any(|s| s.0.distance(mid) < WARY);
            // Tied up for good once somebody builds by either landing.
            let shut = LANE.iter().step_by(LANE.len() - 1).any(|e| c.built.iter().any(|b| b.distance(*e) < BASE));
            if shut && t.stay > 0.0 {
                t.stay = 9.0;
            }
            t.go(dt, FERRY, 0.42, f32::MAX, 14.0);
            // It drifts out of the way of a hull that comes right up to it.
            if t.left {
                for (p, r) in c.ships {
                    let gap = mid - *p;
                    if gap.length() < r + 9.0 {
                        let to = t.off + gap.normalize_or(Vec2::X) * 2.4 * dt;
                        let at = t.point(t.at) + to;
                        if c.w.height(at.x, at.y) < -1.0 {
                            t.off = to;
                        }
                    }
                }
            }
        }
    }

    /// How fast car `i` may go: its way is laid on, and what is ahead of it sets the pace.
    fn look_ahead(&mut self, i: usize, c: &Scene, dt: f32) {
        while self.cars[i].length() - self.cars[i].at < 26.0 {
            if !self.cars[i].onward(&self.net, i as u32 + 1) {
                break;
            }
        }
        let car = &self.cars[i];
        let nose = car.make.half;
        let mut room = car.length() - car.at - nose - 0.1;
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
            let ahead = g.0 - mine - nose;
            if ahead < 12.0 {
                let rails = self.tram.as_ref().is_some_and(|t| t.middle().distance(self.net.nodes[g.2]) < if t.left { 6.5 } else { 13.0 });
                let busy = rails || self.cars.iter().enumerate().any(|(j, o)| j != i && (!o.left && o.gates.iter().any(|q| q.2 == g.2 && q.3) || o.left && o.middle().distance(self.net.nodes[g.2]) < 7.0));
                if busy { room = room.min(ahead) } else { take = Some(k) }
            }
            break;
        }
        // Whoever stands or drives in the lane ahead.
        let look = nose + car.speed * car.speed / (2.0 * BRAKE) + 5.0;
        let mid = car.middle();
        let near: Vec<(Vec2, f32)> = c
            .army
            .iter()
            .map(|a| (a.0, a.1 * WIDE))
            .chain(self.cars.iter().enumerate().filter(|(j, _)| *j != i).flat_map(|(_, o)| [-1.0, 0.0, 1.0].map(|k| (o.middle() + o.way() * k * (o.make.half - 0.9), 0.85))))
            .chain(self.tram.iter().flat_map(|t| [-3.2, -1.1, 1.1, 3.2].map(|k| (t.middle() + t.lies(2.6) * k, 1.2))))
            .chain(c.dug.iter().map(|p| (*p, 1.4)))
            .chain(c.built.iter().map(|p| (*p, 5.0)))
            .filter(|(p, r)| p.distance(mid) < look + r + 2.0)
            .collect();
        let mut s = nose;
        // Nobody drives into a flood; whom it has caught drives on out of it.
        let (dry, mut flood) = (!(c.wet)(mid.x, mid.y), false);
        while s < look {
            let p = car.point(mine + s);
            if dry && (c.wet)(p.x, p.y) {
                (room, flood) = (room.min(s - nose - 2.5), true);
                break;
            }
            if near.iter().any(|(q, r)| q.distance(p) < r + 0.95) {
                room = room.min(s - nose - 1.6);
                break;
            }
            s += STEP;
        }
        // Slower into a bend.
        let bend = car.way().angle_to((car.point(mine + 7.0) - car.point(mine + 5.5)).normalize_or(car.way())).abs();
        let pace = (SPEED * car.make.pace * (0.88 + 0.2 * hash(i as u32, 5)) * (1.0 + 0.09 * car.fear.min(5.0)) / (1.0 + 1.1 * bend)).min((2.0 * BRAKE * 0.7 * room.max(0.0)).sqrt());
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
        car.held = if car.speed < 0.2 && !flood { car.held + dt } else { 0.0 };
        car.left |= car.held > PATIENCE;
    }

    /// The cars as they stand on the ground, and their lights.
    pub fn pieces(&self, c: &Scene, fx: &mut Fx, night: &mut Night, roll: &mut Vec<Rolling>) -> Vec<Piece> {
        let mut out = Vec::new();
        self.lines(c, fx, night, &mut out);
        // What moves is seen as units are, or it would look like an enemy in
        // the fog of war; what stands for good is scenery.
        for car in self.cars.iter().filter(|a| a.left && a.speed <= 0.0 || (c.sees)(a.middle().x, a.middle().y)) {
            let (mid, dir) = (car.middle(), car.way());
            let side = right(dir);
            let h = |p: Vec2| (c.ground)(p.x, p.y);
            let (front, back, r, l) = (h(mid + dir * 1.3), h(mid - dir * 1.3), h(mid + side * 0.8), h(mid - side * 0.8));
            let z = Vec3::new(dir.x * 2.6, front - back, dir.y * 2.6).normalize();
            let x = Vec3::new(-side.x * 1.6, l - r, -side.y * 1.6).normalize();
            let y = z.cross(x).normalize();
            let x = y.cross(z);
            let at = Vec3::new(mid.x, (front + back) * 0.5, mid.y);
            let (make, half) = (car.make, car.make.half);
            let base = Mat4::from_cols(x.extend(0.0), (y * (1.0 - 0.55 * car.flat)).extend(0.0), z.extend(0.0), at.extend(1.0));
            // Nobody stays in a car left standing.
            let rider = (make.seat.is_some() && !(car.left && car.speed <= 0.0)).then_some(car.id as u32 * 7 + 3);
            roll.push(Rolling { make, base, drive: car.pose, coat: motors::coat(if make.id == "car:tuk" { [0xb8902c, 0x3f6a4c, 0x2f5f68][car.paint % 3] } else { PAINTS[car.paint] }), moving: (car.speed / 3.0).min(1.0), owner: usize::MAX, rider });
            fx.contact(at, dir.x.atan2(dir.y), [make.wide * 0.96, -half, half], 0.0, 0.5);
            night.hulls.push(Hull { x: mid.x, z: mid.y, fwd: Vec3::new(dir.x, 0.0, dir.y), wide: make.wide, ends: [-half, half], top: make.top });
            let k = car.lamps * c.lit;
            if k > 0.0 {
                let [out, up] = make.eyes;
                // Brake lights burn brighter.
                let stop = if car.pose.dip > 0.008 || car.speed < 0.3 { 1.7 } else { 0.8 };
                for s in if out > 0.0 { &[-1.0f32, 1.0][..] } else { &[0.0] } {
                    fx.dot(at + z * (half + 0.06) + y * up + x * (s * out), [0.95 * k, 0.88 * k, 0.68 * k], 0.34);
                    fx.dot(at - z * (half + 0.06) + y * (up + 0.06) + x * (s * make.wide * 0.76), [0.5 * k * stop, 0.03 * k, 0.015 * k], 0.24 + 0.05 * stop);
                }
                // Dipped, and well short of an army lorry's.
                let nose = at + z * (half + 0.3);
                night.glows.push(Glow { key: KEY | 1 << 32 | car.id, p: Vec3::new(nose.x, 0.8, nose.z), way: Vec3::new(dir.x, 0.0, dir.y), hue: LAMP, k: 1.1 * k, r: 10.0 });
            }
        }
        out
    }

    /// The cable car, the ferry and the stage it ties up to.
    fn lines(&self, c: &Scene, fx: &mut Fx, night: &mut Night, out: &mut Vec<Piece>) {
        let mut put = |lit: bool, models: [&'static str; 2], at: Vec3, z: Vec3, moving: f32| {
            let x = Vec3::Y.cross(z).normalize();
            out.push(Piece { model: models[usize::from(!lit)], base: Mat4::from_cols(x.extend(0.0), z.cross(x).extend(0.0), z.extend(0.0), at.extend(1.0)), tint: [1.0; 3], moving });
        };
        let shown = |t: &&Shuttle| t.left && t.speed <= 0.0 || (c.sees)(t.middle().x, t.middle().y);
        if let Some(t) = self.tram.as_ref().filter(shown) {
            let (p, d) = (t.middle(), t.lies(2.6));
            let h = |k: f32| (c.ground)(p.x + d.x * k, p.y + d.y * k);
            let (a, b) = (h(-2.6), h(2.6));
            let z = Vec3::new(d.x * 5.2, b - a, d.y * 5.2).normalize();
            let at = Vec3::new(p.x, (a + b) * 0.5, p.y);
            put(t.lamps > 0.4, ["env:cablecar", "env:cablecar_dark"], at, z, (t.speed / 3.0).min(1.0));
            night.hulls.push(Hull { x: p.x, z: p.y, fwd: Vec3::new(d.x, 0.0, d.y), wide: 1.1, ends: [-4.1, 4.1], top: 2.9 });
            let front = if t.back { -z } else { z };
            let k = t.lamps * 0.6;
            if k > 0.0 {
                fx.dot(at + front * 4.3 + Vec3::Y * 1.2, [0.95 * k, 0.86 * k, 0.62 * k], 0.45);
                fx.dot(at - front * 4.3 + Vec3::Y * 1.2, [0.5 * k, 0.03 * k, 0.015 * k], 0.34);
                let (nose, f) = (at + front * 4.4, Vec3::new(front.x, 0.0, front.z).normalize());
                night.glows.push(Glow { key: KEY | 1, p: Vec3::new(nose.x, 1.2, nose.z), way: f, hue: LAMP, k: 0.8 * t.lamps, r: 9.0 });
                // What falls out of its windows.
                night.glows.push(lamp(2, at.x, 2.2, at.z, 0.5 * t.lamps, 6.5));
            }
        }
        if self.ferry.is_some() {
            let (s, along) = STAGE;
            put(true, ["env:stage"; 2], Vec3::new(s.x, 0.0, s.y), Vec3::new(along.x, 0.0, along.y), 0.0);
        }
        if let Some(t) = self.ferry.as_ref().filter(shown) {
            let (p, d) = (t.middle(), t.lies(4.0));
            let z = Vec3::new(d.x, (c.time * 0.7).sin() * 0.006, d.y).normalize();
            let at = Vec3::new(p.x, 0.02 + (c.time * 0.9).sin() * 0.03, p.y);
            put(t.lamps > 0.4, ["env:ferry", "env:ferry_dark"], at, z, (t.speed / 4.0).min(1.0));
            fx.dot(at + Vec3::Y * 8.6, [1.0, 0.92, 0.74], 0.42);
            for (i, s) in [(3, -4.5), (4, 4.5)] {
                night.glows.push(lamp(i, at.x + z.x * s, 4.0, at.z + z.z * s, 0.26 * t.lamps, 11.0));
            }
            let front = if t.back { -z } else { z };
            fx.wake(at, front, 15.0, t.speed / FERRY * 0.6, c.dt);
        }
    }

    /// The light on Alcatraz: a pale beam from the lamp down to the water, and
    /// a faint pool where it gets there. `stands` says whether a building of
    /// the map does.
    pub fn lighthouse(&self, w: &World, fx: &mut Fx, night: &mut Night, time: f32, eye: Vec3, stands: impl Fn(usize) -> bool) {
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
        let k = 0.5 * (-w.height(q.x, q.z) / 2.5).clamp(0.0, 1.0);
        if k > 0.0 {
            night.glows.push(lamp(0, q.x, 7.0, q.z, k, 19.0));
        }
    }

    pub fn begin(&mut self, id: &str, w: &World) {
        if self.map != id {
            self.settle(id, w);
        }
    }

    /// Something big has come down: the streets round it go dark.
    pub fn struck(&mut self, x: f32, z: f32) {
        if self.town && self.dark.iter().all(|d| (d[0] - x).hypot(d[1] - z) > 6.0) {
            self.dark.push([x, z]);
        }
    }

    /// Whether there is a road here with somebody on it.
    pub fn awake(&self) -> bool {
        !self.net.streets.is_empty()
    }
}


const PLAIN: u8 = 0;
const STEEL: u8 = 3;
const WOOD: u8 = 8;
/// Lamplight behind glass, and how strongly it burns. Of steel: panes of
/// plain stuff the shader takes for a house's windows, with rooms behind.
const PANE: u32 = 0xffc070;
const BURN: u8 = 58;

/// A row of windows down both sides of a cabin: `n` panes from `a` to `b`.
fn panes(m: &mut Mesh, half: f32, y: f32, tall: f32, a: f32, b: f32, n: usize, lit: bool) {
    let step = (b - a) / n as f32;
    let (c, e) = if lit { (PANE, BURN) } else { (0x1c242a, 0) };
    for k in 0..n {
        let z = a + step * (k as f32 + 0.5);
        for s in [-1.0, 1.0] {
            m.cube(Vec3::new(s * half, y, z), Vec3::new(0.05, tall, step * 0.74), 0.0, 0.0, c, 60, 0, e, STEEL);
        }
    }
}

/// A cable car, the same at both ends: closed in the middle, open to the street before and behind.
fn cablecar(lit: bool) -> Mesh {
    let mut m = Mesh::default();
    let (body, trim, roof) = (0x4c2a24, 0xb0a488, 0x3c3a32);
    let mut cube = |c: [f32; 3], s: [f32; 3], col: u32, kind: u8| m.cube(Vec3::from(c), Vec3::from(s), 0.0, 0.0, col, 170, 0, 0, kind);
    cube([0.0, 0.42, 0.0], [1.9, 0.4, 7.6], 0x28241f, STEEL);
    cube([0.0, 0.68, 0.0], [2.3, 0.14, 8.3], 0x5b4a38, WOOD);
    cube([0.0, 1.16, 0.0], [2.2, 0.86, 4.1], body, PLAIN);
    cube([0.0, 1.62, 0.0], [2.26, 0.08, 4.16], trim, PLAIN);
    cube([0.0, 2.06, 0.0], [2.16, 0.86, 4.1], trim, PLAIN);
    cube([0.0, 2.6, 0.0], [2.5, 0.14, 8.4], roof, PLAIN);
    // The raised middle of the roof, with a row of small lights along it.
    cube([0.0, 2.82, 0.0], [1.0, 0.34, 6.0], trim, PLAIN);
    cube([0.0, 3.03, 0.0], [1.14, 0.08, 6.3], body, PLAIN);
    for e in [-1.0f32, 1.0] {
        cube([0.0, 1.04, e * 4.08], [2.1, 0.62, 0.1], body, PLAIN);
        cube([0.0, 1.0, e * 2.9], [0.9, 0.5, 1.5], 0x6d553c, WOOD);
        for s in [-1.0f32, 1.0] {
            for z in [2.95, 4.05] {
                cube([s * 1.05, 1.64, e * z], [0.08, 1.8, 0.08], trim, PLAIN);
            }
        }
    }
    panes(&mut m, 1.09, 2.08, 0.62, -1.95, 1.95, 5, lit);
    panes(&mut m, 0.51, 2.82, 0.2, -2.8, 2.8, 8, lit);
    let (c, k) = if lit { (PANE, BURN) } else { (0x1c242a, 0) };
    for e in [-1.0f32, 1.0] {
        m.cube(Vec3::new(0.0, 2.08, e * 2.06), Vec3::new(1.5, 0.62, 0.05), 0.0, 0.0, c, 60, 0, k, STEEL);
        // The lamp under each open end's roof.
        m.cube(Vec3::new(0.0, 2.5, e * 3.2), Vec3::new(0.9, 0.05, 0.4), 0.0, 0.0, c, 60, 0, k, STEEL);
        m.cyl(0.0, e * 3.0, 0.1, 0.62, 0.5, 0.5, 8, 0x201d1a, 220, 0, STEEL);
    }
    m
}

/// A harbour ferry, white and the same at both ends, afloat at y = 0.
fn ferry(lit: bool) -> Mesh {
    let mut m = Mesh::default();
    let (white, deck, band) = (0xdcdad2, 0x7d8285, 0x44586a);
    let ribs = [[-8.4, 0.9, 0.3, 1.75, 0.2], [-6.6, 2.2, 1.2, 1.55, -0.3], [-3.4, 2.8, 1.9, 1.45, -0.4], [3.4, 2.8, 1.9, 1.45, -0.4], [6.6, 2.2, 1.2, 1.55, -0.3], [8.4, 0.9, 0.3, 1.75, 0.2]];
    hull(&mut m, &ribs, (white, PLAIN), (white, PLAIN), (band, PLAIN));
    for e in [-1.0f32, 1.0] {
        let p = |x: f32, y: f32| Vec3::new(x * e, y, 8.4 * e);
        m.quad(p(0.3, 0.2), p(0.9, 1.75), p(-0.9, 1.75), p(-0.3, 0.2), white, 170, 0, 0, PLAIN);
    }
    for s in ribs.windows(2) {
        let ([z0, w0, ..], [z1, w1, ..]) = (s[0], s[1]);
        m.quad(Vec3::new(-w0 * 0.94, 1.3, z0), Vec3::new(-w1 * 0.94, 1.3, z1), Vec3::new(w1 * 0.94, 1.3, z1), Vec3::new(w0 * 0.94, 1.3, z0), deck, 220, 0, 0, PLAIN);
    }
    let mut cube = |c: [f32; 3], s: [f32; 3], col: u32, kind: u8| m.cube(Vec3::from(c), Vec3::from(s), 0.0, 0.0, col, 165, 0, 0, kind);
    cube([0.0, 2.3, 0.0], [4.5, 2.0, 11.6], white, PLAIN);
    cube([0.0, 3.36, 0.0], [5.2, 0.14, 13.0], deck, PLAIN);
    cube([0.0, 4.2, 0.0], [3.5, 1.6, 7.6], white, PLAIN);
    cube([0.0, 5.05, 0.0], [4.1, 0.12, 9.0], band, PLAIN);
    for e in [-1.0f32, 1.0] {
        cube([0.0, 5.65, e * 3.1], [1.9, 1.1, 1.5], white, PLAIN);
        cube([0.0, 6.26, e * 3.1], [2.2, 0.1, 1.8], deck, PLAIN);
        for s in [-1.0f32, 1.0] {
            cube([s * 2.5, 3.85, 0.0], [0.05, 0.07, 12.8], white, STEEL);
            cube([s * 2.5, 3.6, e * 6.3], [0.05, 0.55, 0.05], white, STEEL);
            cube([s * 2.5, 3.6, e * 3.1], [0.05, 0.55, 0.05], white, STEEL);
        }
    }
    m.cyl(0.0, 0.0, 5.0, 6.9, 0.62, 0.55, 12, band, 170, 0, PLAIN);
    m.cyl(0.0, 1.5, 5.0, 8.5, 0.06, 0.04, 5, 0xc9ccce, 90, 150, STEEL);
    panes(&mut m, 2.26, 2.5, 0.72, -5.4, 5.4, 10, lit);
    panes(&mut m, 1.76, 4.3, 0.64, -3.4, 3.4, 7, lit);
    let (c, k) = if lit { (PANE, BURN) } else { (0x1c242a, 0) };
    for e in [-1.0f32, 1.0] {
        m.cube(Vec3::new(0.0, 2.5, e * 5.81), Vec3::new(3.2, 0.72, 0.05), 0.0, 0.0, c, 60, 0, k, STEEL);
        m.cube(Vec3::new(0.0, 5.8, e * 3.86), Vec3::new(1.6, 0.5, 0.05), 0.0, 0.0, 0x1c242a, 50, 0, 0, PLAIN);
    }
    m
}

/// A landing stage: a float, and a gangway up onto the shore at +z.
fn stage() -> Mesh {
    let mut m = Mesh::default();
    m.cube(Vec3::new(0.0, 0.32, 2.4), Vec3::new(5.0, 0.7, 4.8), 0.0, 0.0, 0x6d6a62, 225, 0, 0, 5);
    m.cube(Vec3::new(0.0, 0.7, 2.4), Vec3::new(4.8, 0.08, 4.6), 0.0, 0.0, 0x7c6a50, 230, 0, 0, WOOD);
    m.cube(Vec3::new(0.0, 1.0, 9.6), Vec3::new(1.7, 0.1, 10.4), 0.0, -0.06, 0x7c6a50, 230, 0, 0, WOOD);
    for s in [-0.85, 0.85] {
        m.cube(Vec3::new(s, 1.6, 9.6), Vec3::new(0.06, 0.07, 10.4), 0.0, -0.06, 0x9aa0a4, 150, 60, 0, STEEL);
        m.cyl(s * 2.7, 0.5, -3.0, 1.9, 0.16, 0.16, 7, 0x4e4438, 235, 0, WOOD);
        m.cyl(s * 2.7, 4.3, -3.0, 1.9, 0.16, 0.16, 7, 0x4e4438, 235, 0, WOOD);
    }
    m
}

pub fn add_models(out: &mut Models) {
    cablecar(true).into_model(out, "env:cablecar");
    cablecar(false).into_model(out, "env:cablecar_dark");
    ferry(true).into_model(out, "env:ferry");
    ferry(false).into_model(out, "env:ferry_dark");
    stage().into_model(out, "env:stage");
}
