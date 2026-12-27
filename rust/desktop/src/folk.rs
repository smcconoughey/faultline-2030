//! Who lives at the scenes and sights of a map: a beekeeper at the hives, two
//! brushing at old bones, children at football, somebody by the campfire at
//! night. Townspeople going about their own work, a few to a place, awake only
//! near the camera. In town and on the farms somebody sweeps before the door,
//! two talk, goods are carried in, and they call on each other; they run indoors
//! from a fight and most stay in after dark. The sails of the mill turn at any distance. Decoration
//! only.
use crate::assets3d::{Models, World};
use crate::city::{Piece, Scene};
use crate::crew::{hash, Figure, Hold, Man, Show};
use crate::fx::Fx;
use crate::gait::{Act, Doing};
use crate::near::{Glow, Scene as Night, LAMP};
use crate::props::Mesh;
use crate::scenes::Place;
use glam::{Mat4, Vec2, Vec3};

const EARSHOT: f32 = 45.0;

#[derive(Clone, Copy, PartialEq)]
enum Job {
    Mend,
    Rake,
    Look,
    Talk,
    Kneel,
    Haul,
    Point,
    Write,
    Sit,
    /// Brings a box along and puts it down there.
    Load,
}
use Job::*;

/// How many are there, whether they are children, and where each may be at
/// work: x, z, which way he faces, at what.
type Life = (usize, bool, &'static [(f32, f32, f32, Job)]);

#[rustfmt::skip]
fn life(id: &str) -> Life {
    match id {
        "sc:hives" => (1, false, &[(-1.3, 0.2, 3.14, Mend), (0.6, 0.2, 3.14, Mend), (0.0, 2.3, 3.14, Look), (1.8, 2.2, 3.14, Mend)]),
        "sc:garden" => (2, false, &[(-0.9, -0.6, 1.57, Rake), (0.28, 0.8, 1.57, Kneel), (1.42, -1.4, 1.57, Rake), (2.6, 2.3, 3.6, Kneel), (-1.6, -0.5, 0.5, Look)]),
        "sc:laundry" => (1, false, &[(-1.4, 1.1, 3.14, Mend), (0.3, 1.1, 3.14, Mend), (1.5, 1.95, 3.14, Look)]),
        "sc:hay" => (1, false, &[(-2.0, 0.4, 1.57, Rake), (-2.2, -2.9, 0.8, Rake), (1.9, 1.5, -1.57, Look)]),
        "sc:tractor" => (1, false, &[(-1.3, 0.9, 1.57, Mend), (1.3, 0.6, -1.57, Mend), (-1.6, -2.2, 1.57, Look)]),
        "sc:camp" | "sc:snowcamp" => (3, false, &[(0.54, 1.4, -2.77, Sit), (-1.5, -0.09, 1.51, Sit), (0.7, -1.33, -0.48, Sit), (2.2, -1.2, 2.6, Mend), (-1.7, 1.9, 2.4, Look)]),
        "sc:sawmill" => (2, false, &[(0.9, 0.6, 1.57, Mend), (3.1, -0.4, -1.57, Mend), (2.6, 3.2, -1.57, Mend), (-1.0, 1.6, -2.4, Write)]),
        "sc:greenhouse" => (1, false, &[(0.0, 5.3, 3.14, Mend), (0.0, 1.4, 1.57, Look), (2.0, 5.6, 3.3, Rake)]),
        "sc:graves" => (1, false, &[(-1.3, 1.2, 3.14, Look), (1.4, -0.4, 3.14, Kneel), (0.0, 3.0, 3.14, Look)]),
        "sc:chapel" => (1, false, &[(0.0, 2.6, 3.14, Look), (3.4, 1.0, -1.57, Write), (-0.6, -2.2, 3.14, Look)]),
        "sc:well" | "sc:drywell" => (1, false, &[(0.0, 1.35, 3.14, Haul), (2.7, 0.4, -1.57, Look), (0.0, -1.35, 0.0, Haul)]),
        "sc:stones" | "sg:cairn" | "sg:colossus" => (2, false, &[(1.4, 5.6, 3.3, Point), (2.3, 5.8, 3.5, Look), (-3.2, 5.0, 2.5, Write), (5.8, 1.0, -1.6, Look)]),
        "sc:columns" | "sc:shrine" => (2, false, &[(-1.2, 5.4, 3.2, Look), (0.2, 5.6, 3.1, Point), (3.4, 4.0, 3.9, Write)]),
        "sc:nomads" => (3, false, &[(-1.0, 3.2, 2.2, Sit), (0.9, 3.4, -2.5, Sit), (0.1, 1.2, 0.0, Look), (2.6, 1.7, 3.0, Mend)]),
        "sc:trapper" => (1, false, &[(3.9, 1.5, -1.57, Mend), (-1.9, 2.4, -2.3, Mend), (1.7, 2.9, 0.4, Look)]),
        "sc:racks" => (1, false, &[(-1.0, -0.75, 0.0, Mend), (1.0, 0.75, 0.0, Mend), (2.9, 1.3, 3.0, Mend)]),
        "sc:hut" => (2, false, &[(-2.3, 1.2, -1.4, Mend), (2.2, 2.6, 0.8, Look), (0.0, 3.2, 0.3, Talk), (0.3, 4.2, 3.2, Talk)]),
        "sc:solar" | "sc:pipeline" | "sc:substation" | "sg:weather" => (1, false, &[(5.0, -2.9, 0.8, Write), (3.1, 3.6, 3.4, Mend), (-3.4, 2.4, 2.0, Look)]),
        "sc:pitch" => (6, true, &[(-2.2, -4.6, 0.0, Look), (2.2, -3.0, 0.0, Look), (0.3, -0.8, 0.0, Look), (-1.8, 2.2, 3.14, Look), (2.4, 4.4, 3.14, Look), (0.0, 6.6, 3.14, Look)]),
        "sg:rink" => (5, true, &[(-1.8, -4.4, 0.0, Look), (1.8, -2.0, 0.0, Look), (-1.0, 0.9, 0.0, Look), (1.6, 3.2, 3.14, Look), (0.0, 5.3, 3.14, Look)]),
        "sg:mill" => (1, false, &[(0.9, 2.9, 0.9, Mend), (-1.5, 3.1, 3.0, Mend), (0.0, 3.6, 0.3, Look)]),
        "sg:vineyard" => (3, false, &[(-3.2, -4.2, 3.14, Mend), (1.4, -2.7, 0.0, Mend), (3.4, 0.4, 3.14, Mend), (-1.0, 2.0, 0.0, Mend), (4.6, -1.8, 1.6, Look), (-4.0, 3.5, 3.14, Mend)]),
        "sg:balloon" => (3, false, &[(-1.7, -4.2, 1.0, Haul), (1.8, -4.0, -0.6, Mend), (4.6, 1.4, -1.57, Point), (-4.6, 2.2, 1.57, Haul), (1.4, -6.2, 0.0, Look)]),
        "sg:carousel" => (1, false, &[(3.9, 2.4, 2.2, Mend), (0.4, 4.4, 3.14, Look), (-3.6, 2.0, 2.0, Look)]),
        "sg:keep" | "sg:observatory" | "sg:pyramid" => (2, false, &[(-1.2, 5.4, 3.0, Point), (-0.1, 5.7, 3.1, Look), (3.0, 5.0, 3.6, Write), (-4.8, 3.6, 2.3, Look)]),
        "sg:pumpkins" => (2, false, &[(-1.6, -2.25, 0.0, Kneel), (2.0, -0.75, 0.0, Rake), (4.3, 0.4, 0.4, Look), (-2.6, 2.25, 3.14, Rake)]),
        "sg:rocket" => (2, false, &[(-2.6, 0.6, 1.57, Write), (2.0, -1.0, -1.57, Point), (2.9, 4.8, 2.6, Kneel), (-2.8, -3.0, 1.2, Look)]),
        "sg:windpump" => (1, false, &[(1.4, 1.1, 0.6, Mend), (0.6, 4.0, 3.14, Look), (2.8, 2.2, 3.14, Mend)]),
        "sg:salt" => (3, false, &[(-5.9, 0.9, 1.57, Rake), (5.9, -1.4, 1.57, Rake), (5.9, 2.4, 1.4, Rake), (-1.4, 4.6, 3.14, Rake), (2.8, -4.6, 0.0, Look)]),
        "sg:spiral" | "sg:maze" => (1, false, &[(0.9, 0.2, -1.4, Look), (0.0, 6.0, 3.14, Look), (-3.0, 1.0, 1.8, Look)]),
        "sg:dig" => (4, false, &[(-1.2, 1.4, 3.3, Kneel), (1.9, -1.9, 0.4, Kneel), (3.4, 0.9, 2.6, Kneel), (-1.6, 4.1, 0.0, Write), (-0.3, 4.1, 0.1, Look), (2.6, 3.7, 0.9, Rake), (-3.6, -2.4, 0.6, Kneel)]),
        "sg:oasis" => (2, false, &[(-0.4, 4.7, 1.2, Talk), (0.9, 4.2, -1.9, Talk), (0.9, 3.0, 3.14, Kneel), (3.2, 3.6, -2.5, Look)]),
        "sg:spring" => (2, false, &[(-4.2, 4.5, 2.6, Look), (-2.2, 4.4, 2.9, Point), (-3.0, 4.6, 2.7, Look)]),
        "sg:kennels" => (1, false, &[(0.2, 1.3, 3.4, Mend), (-1.4, -3.6, 2.4, Rake), (2.4, 1.6, 0.9, Kneel), (-2.4, 1.2, -1.0, Kneel)]),
        "sg:snowmen" => (3, true, &[(-1.3, 1.1, 3.14, Mend), (1.1, -1.7, 0.2, Point), (0.4, 2.9, 3.0, Point), (2.4, 1.9, 1.57, Look)]),
        "sg:paddies" => (4, false, &[(4.5, 1.2, -1.57, Rake), (4.3, 2.8, -1.4, Kneel), (3.6, 0.4, -2.0, Rake), (0.0, 0.6, 0.6, Look), (-0.1, -4.6, 1.57, Look), (0.05, 3.8, 2.2, Rake)]),
        "sg:pineapples" => (2, false, &[(-2.0, -2.1, 0.0, Kneel), (1.6, 0.4, 0.0, Rake), (4.8, -2.0, 1.57, Mend), (-3.2, 2.9, 3.14, Kneel)]),
        "sg:coffee" => (2, false, &[(0.0, -0.2, 3.14, Rake), (2.6, 0.0, 0.0, Rake), (5.2, -1.6, 1.57, Mend), (-2.5, 0.0, 3.14, Rake), (-4.9, 4.0, 3.14, Rake)]),
        "sg:lotus" => (1, false, &[(0.4, 1.3, 3.14, Look), (0.4, 1.0, 3.14, Kneel), (0.6, 4.7, 3.14, Look)]),
        "sg:bonfire" => (4, false, &[(3.35, 1.0, -1.86, Sit), (1.0, 3.35, -2.85, Sit), (-2.4, 2.55, 2.4, Sit), (-3.4, -1.0, 1.28, Sit), (-1.0, -3.4, 0.29, Sit), (4.3, -2.0, 0.9, Mend)]),
        // At buildings: shares of the way to the walls, and past 1 metres beyond them.
        "cv:house" => (2, false, &[(0.15, 2.3, 1.57, Talk), (0.55, 2.3, -1.57, Talk), (-0.5, 1.9, 3.14, Rake), (2.0, 0.2, -1.57, Mend), (-2.0, 0.3, 1.57, Kneel), (-0.2, 2.4, 0.0, Look), (0.7, 1.9, 3.14, Mend)]),
        "cv:shop" => (3, false, &[(-0.5, 2.5, 1.57, Talk), (-0.15, 2.5, -1.57, Talk), (0.5, 1.9, 3.14, Load), (0.8, 2.2, 2.6, Write), (-0.75, 1.9, 3.14, Rake), (0.1, 2.8, 0.0, Look)]),
        "cv:works" => (3, false, &[(0.3, 1.9, 3.14, Load), (2.0, 0.4, -1.57, Load), (-0.45, 2.4, 0.4, Write), (-2.0, 0.2, 1.57, Mend), (2.1, -0.5, -1.57, Mend), (-0.1, 2.6, 0.0, Point)]),
        "cv:farm" => (2, false, &[(0.4, 2.6, 2.6, Rake), (-0.6, 2.2, 3.14, Mend), (2.4, 0.3, -1.57, Rake), (-2.4, -0.2, 1.57, Load), (0.2, 3.0, 0.0, Look)]),
        _ => (0, false, &[]),
    }
}

struct Home {
    place: Place,
    /// Half the building they live in, and its number on the map.
    walls: Option<(Vec2, usize)>,
    /// Where they may be, facing which way, at what.
    spots: Vec<(Vec2, f32, Job)>,
    men: Vec<(Man, usize, f32)>,
    /// Where the ball came from, whom it is going to, and how far it has got.
    ball: (Vec2, usize, f32),
    fear: f32,
    /// Something was built or dug here: they have left.
    gone: bool,
}

impl Home {
    fn spot(&self, x: f32, z: f32) -> Vec2 {
        let (s, c) = self.place.yaw.sin_cos();
        Vec2::new(self.place.x + x * c + z * s, self.place.z - x * s + z * c)
    }
    fn at(&self) -> Vec2 {
        Vec2::new(self.place.x, self.place.z)
    }
    /// Everywhere they work, as far as there is room.
    fn plan(&mut self, w: &World) {
        let yaw = self.place.yaw;
        let half = self.walls.map(|h| h.0);
        let out = |v: f32, h: f32| v.clamp(-1.0, 1.0) * h + v - v.clamp(-1.0, 1.0);
        self.spots = life(self.place.id).2.iter().map(|p| match half {
            Some(h) => (self.spot(if p.0.abs() > 1.0 { out(p.0, h.x) } else { p.0 * h.x }, if p.1.abs() > 1.0 { out(p.1, h.y) } else { p.1 * h.y }), yaw + p.2, p.3),
            None => (self.spot(p.0, p.1), yaw + p.2, p.3),
        }).collect();
        if half.is_some() {
            let y = w.above(self.place.x, self.place.z);
            self.spots.retain(|s| !crate::city::walled(w, s.0, 0.35) && w.above(s.0.x, s.0.y) > 0.4 && (w.above(s.0.x, s.0.y) - y).abs() < 1.6);
        }
    }
    fn door(&self) -> Vec2 {
        self.spot(0.0, self.walls.map_or(0.0, |h| h.0.y - 0.1))
    }
    /// How they get from one place to another: round the house, and out by the
    /// front to a neighbour's.
    fn way(&self, a: Vec2, b: Vec2) -> Vec<Vec2> {
        let Some((half, _)) = self.walls else { return vec![b] };
        let (at, r) = (self.at(), half.length() + 3.6);
        let front = self.spot(0.0, half.y + 2.6);
        let past = |p: Vec2, q: Vec2| crate::crew::round(at, self.place.yaw, half, false, p, q);
        match (a.distance(at) > r, b.distance(at) > r) {
            (false, true) => { let mut v = past(a, front); v.push(b); v }
            (true, false) => { let mut v = vec![front]; v.extend(past(front, b)); v }
            _ => past(a, b),
        }
    }
    fn plays(&self) -> bool {
        matches!(self.place.id, "sc:pitch" | "sg:rink")
    }
}

#[derive(Default)]
pub struct Folk {
    map: String,
    homes: Vec<Home>,
    heard: f32,
    near: Vec<usize>,
}

impl Folk {
    pub fn begin(&mut self, id: &str, w: &World) {
        if self.map == id {
            return;
        }
        *self = Folk::default();
        let found = crate::scenes::FOUND.lock().unwrap_or_else(|e| e.into_inner());
        if found.0 != id {
            return;
        }
        self.map = id.to_owned();
        let home = |place: Place, walls| Home { place, walls, spots: Vec::new(), men: Vec::new(), ball: (Vec2::new(place.x, place.z), 0, 0.0), fear: 0.0, gone: false };
        self.homes = found.1.iter().map(|p| home(*p, None)).collect();
        // In a big town not at every door.
        let apart = if w.civ.len() > 100 { 26.0 } else { 15.0 };
        for (k, c) in w.civ.iter().enumerate() {
            let is = |list: &[&str]| list.iter().any(|n| c.model.contains(n));
            let id = if is(&["fort", "ruin", "tank", "container", "cellhouse", "pyramid", "bridge"]) || !c.model.starts_with("civ:") {
                continue;
            } else if is(&["silo", "barn", "farm"]) {
                "cv:farm"
            } else if is(&["warehouse", "factory", "works", "depot"]) {
                "cv:works"
            } else if is(&["shop", "arcade", "corner", "market"]) {
                "cv:shop"
            } else {
                "cv:house"
            };
            let at = Vec2::new(c.x, c.z);
            if c.w.max(c.d) > 34.0 || self.homes.iter().any(|h| h.at().distance(at) < apart * if h.walls.is_some() { 1.0 } else { 0.6 }) {
                continue;
            }
            self.homes.push(home(Place { id, x: c.x, z: c.z, yaw: -c.rot }, Some((Vec2::new(c.w, c.d) * 0.5, k))));
        }
        self.homes.iter_mut().for_each(|h| h.plan(w));
        // Whoever has a neighbour in plain sight calls on him.
        let fronts: Vec<Option<(Vec2, f32)>> = self.homes.iter().map(|h| h.walls.map(|k| (h.spot(0.4, k.0.y + 2.6), h.place.yaw))).collect();
        for (n, h) in self.homes.iter_mut().enumerate() {
            let Some((from, _)) = fronts[n] else { continue };
            let open = |b: Vec2| { let n = (from.distance(b) / 1.2).ceil(); (0..=n as i32).all(|i| { let p = from.lerp(b, i as f32 / n); !crate::city::walled(w, p, 0.5) && w.above(p.x, p.y) > 0.4 }) };
            let calls = fronts.iter().flatten().filter(|f| (9.0..46.0).contains(&f.0.distance(from)) && open(f.0)).min_by(|a, b| a.0.distance(from).total_cmp(&b.0.distance(from)));
            h.spots.extend(calls.map(|f| (f.0, f.1 + std::f32::consts::PI, Talk)));
        }
    }

    /// `eye`: where the camera looks, and how far off people are drawn; `down`: buildings in ruins; `paved`: where a base has laid its ways.
    pub fn work(&mut self, c: &Scene, eye: (Vec2, f32), down: &[usize], paved: &dyn Fn(f32, f32) -> bool) {
        let bangs: Vec<Vec2> = c.shots.iter().filter(|s| s.2 > self.heard).map(|s| Vec2::new(s.0, s.1)).collect();
        self.heard = c.time;
        self.near.clear();
        for (n, h) in self.homes.iter_mut().enumerate() {
            let at = h.at();
            if at.distance(eye.0) > if h.walls.is_some() { eye.1 * 0.8 } else { eye.1 + 10.0 } {
                continue;
            }
            h.gone |= c.built.iter().chain(c.dug).any(|b| b.distance(at) < 9.0) || h.walls.map_or_else(|| paved(at.x, at.y), |k| down.contains(&k.1));
            if h.gone || h.spots.is_empty() || !(c.sees)(at.x, at.y) {
                continue;
            }
            self.near.push(n);
            let (count, kids, posts) = life(h.place.id);
            let (seed, town) = (n as u32 * 16 + 40_000, h.walls.is_some());
            let count = if town { 1 + (hash(seed, 11) * count as f32) as usize } else { count }.min(h.spots.len());
            // After dark only those with a fire stay up, and children go home.
            let late = c.lit > 0.0 && !posts.iter().any(|p| p.3 == Sit) && h.place.id != "sg:rink" && !(town && hash(seed, 12) < 0.3);
            if h.men.is_empty() {
                h.men = (0..count).map(|k| {
                    let k = k as u32;
                    let post = (hash(seed + if town { 0 } else { k }, 1) * h.spots.len() as f32) as usize;
                    let post = if h.plays() { k as usize } else { (post + k as usize) % h.spots.len() };
                    let p = h.spots[post];
                    let mut m = Man::new(p.0, p.1, seed + k);
                    m.inside = false;
                    m.pace = if kids { 2.6 } else { 0.95 + 0.25 * hash(seed, k) };
                    (m, post, 6.0 + 20.0 * hash(seed + k, 2))
                }).collect();
            }
            h.fear = if bangs.iter().any(|b| b.distance(at) < EARSHOT) { 12.0 + 8.0 * hash(n as u32, 8) } else { (h.fear - c.dt).max(0.0) };
            let dt = c.dt.min(0.1);
            if h.fear > 0.0 && town {
                // Indoors, and out again when it has been quiet for a while.
                let door = h.door();
                let mut men = std::mem::take(&mut h.men);
                for (m, _, _) in men.iter_mut().filter(|m| !m.0.inside) {
                    if m.way.last().is_none_or(|w| w.distance(door) > 0.2) {
                        m.way = h.way(m.p, door);
                    }
                    m.walk(dt, 3.6);
                    m.inside = m.there();
                }
                h.men = men;
                continue;
            }
            if h.fear > 0.0 || dt <= 0.0 {
                h.men.iter_mut().for_each(|m| m.0.speed = 0.0);
                continue;
            }
            if h.plays() {
                h.play(c, dt, posts);
                continue;
            }
            let taken: Vec<usize> = h.men.iter().map(|m| m.1).collect();
            let mut men = std::mem::take(&mut h.men);
            for (m, post, left) in &mut men {
                *left -= dt;
                if *left <= 0.0 && m.there() {
                    // Somewhere nobody else is or was going.
                    let r = hash(m.n, (c.time * 3.0) as u32);
                    let n = h.spots.len();
                    let to = (0..n).map(|i| (i + (r * n as f32) as usize) % n).find(|i| !taken.contains(i));
                    *post = to.unwrap_or(*post);
                    *left = if h.spots[*post].2 == Sit { 40.0 + 60.0 * r } else { 12.0 + 24.0 * r };
                }
                let p = h.spots[*post];
                m.face = p.1;
                if m.way.last().map_or(m.p, |w| *w).distance(p.0) > 0.12 {
                    m.way = h.way(m.p, p.0);
                }
                m.walk(dt, m.pace);
                m.dodge(c, dt);
                m.inside = late;
            }
            h.men = men;
        }
    }

    pub fn pieces(&self, c: &Scene, fx: &mut Fx, night: &mut Night, eye: (Vec2, f32), out: &mut Vec<Piece>) {
        for (n, h) in self.homes.iter().enumerate().filter(|(_, h)| !h.gone) {
            let p = h.place;
            let base = Mat4::from_translation(Vec3::new(p.x, (c.w.height(p.x, p.z)) - 0.04, p.z)) * Mat4::from_rotation_y(p.yaw);
            let turning = |model: &'static str, at: Vec3, a: f32| Piece { model, base: base * Mat4::from_translation(at) * Mat4::from_rotation_z(a), tint: [1.0; 3], moving: 0.4 };
            match p.id {
                "sg:mill" => out.push(turning("sg:sails", Vec3::new(0.0, 6.1, 2.4), c.time * 0.62 + n as f32)),
                "sg:windpump" => out.push(turning("sg:fan", Vec3::new(0.0, 6.12, 0.5), c.time * 1.9 + n as f32)),
                _ => {}
            }
            if h.at().distance(eye.0) > eye.1 + 25.0 {
                continue;
            }
            let at = |x: f32, y: f32, z: f32| base.transform_point3(Vec3::new(x, y, z));
            let seed = hash(n as u32, 77);
            let fire = match p.id {
                "sc:camp" | "sc:snowcamp" => Some((at(0.0, 0.12, 0.0), 0.3, 0.9)),
                "sc:nomads" => Some((at(0.0, 0.12, 2.4), 0.3, 0.9)),
                "sg:bonfire" => Some((at(0.0, 0.7, 0.0), 0.75, 3.2)),
                _ => None,
            };
            if let Some((q, r, high)) = fire {
                if c.lit > 0.0 && h.fear <= 0.0 {
                    fx.alight(q, r, high, 0.9, 0.2, seed);
                    night.fire(1 << 49 | n as u64, q, r, if r > 0.5 { 1.0 } else { 0.7 }, c.time);
                } else if p.id != "sg:bonfire" {
                    fx.chimney(q, 0.3, 2.6, 0.72, 0.22, seed);
                }
            }
            match p.id {
                "sc:trapper" => fx.chimney(at(-1.0, 3.8, -0.9), 0.45, 3.0, 0.78, 0.3, seed),
                "sg:spring" => {
                    fx.chimney(at(0.5, 0.15, 0.3), 2.6, 3.4, 0.97, 0.26, seed);
                    fx.chimney(at(-0.9, 0.15, -0.8), 1.7, 2.6, 0.97, 0.22, seed + 0.4);
                }
                "sg:rink" if c.lit > 0.0 => {
                    let q = at(0.0, 0.0, 0.0);
                    night.glows.push(Glow { key: 1 << 50 | n as u64, p: Vec3::new(q.x, 3.5, q.z), way: Vec3::ZERO, hue: LAMP, k: 1.8, r: 10.5 });
                }
                _ => {}
            }
            if h.plays() && !h.men.is_empty() && h.at().distance(eye.0) < eye.1 {
                let to = h.men[h.ball.1.min(h.men.len() - 1)].0.p;
                let q = h.ball.0.lerp(to, h.ball.2.min(1.0));
                let puck = p.id == "sg:rink";
                let up = if puck { 0.1 } else { 0.16 + 1.1 * (h.ball.2 * std::f32::consts::PI).sin().max(0.0) * hash(h.ball.1 as u32, n as u32) };
                out.push(Piece { model: if puck { "kit:puck" } else { "kit:ball" }, base: Mat4::from_translation(Vec3::new(q.x, c.w.height(q.x, q.y) + up, q.y)) * Mat4::from_rotation_x(c.time * 7.0), tint: [1.0; 3], moving: 1.0 });
            }
        }
    }

    pub fn figures(&mut self, c: &Scene, models: &Models, eye: (Vec2, f32), scale: f32, held: &mut Vec<Piece>) -> Vec<Figure> {
        // Those with both hands free, as in `HANDY` (src/units/people.js):
        // hard hats at works only, a headcloth in the desert.
        let biome = c.w.info["biome"].as_str().unwrap_or("temperate");
        let mut out = Vec::new();
        for n in &self.near {
            let h = &mut self.homes[*n];
            let (_, kids, _) = life(h.place.id);
            let (plays, fear) = (h.plays(), h.fear > 0.0);
            let all: Vec<Vec2> = h.men.iter().map(|m| m.0.p).collect();
            let looks: [u8; 5] = match (h.place.id, biome) {
                ("sc:solar" | "sc:pipeline" | "sc:substation" | "sc:sawmill" | "sg:weather" | "sg:rocket", _) => [8, 8, 4, 0, 3],
                (_, "desert") => [2, 9, 2, 3, 2],
                (_, "winter" | "arctic") => [4, 0, 3, 4, 0],
                _ => [9, 0, 3, 4, 9],
            };
            for (m, post, _) in h.men.iter_mut().filter(|m| !m.0.inside && m.0.p.distance(eye.0) < eye.1) {
                let look = |k: u8| models.get(&crate::people::model_id(k)).filter(|&i| models.list[i].part("foreL").is_some());
                let Some(mi) = look(looks[(hash(m.n, 5) * 4.99) as usize]).or_else(|| look(9)) else { continue };
                let job = h.spots[*post].2;
                let (act, hold) = match job {
                    Load if !m.there() && !fear => (Act::Carry, Hold::Box),
                    _ if plays || !m.there() || fear => (Act::Idle, Hold::None),
                    Mend | Load => (Act::Mend, Hold::None),
                    Rake => (Act::Rake, Hold::Rake),
                    Look => (Act::Idle, Hold::None),
                    // Not to himself.
                    Talk if h.walls.is_some() && all.iter().filter(|p| p.distance(m.p) < 2.6).count() < 2 => (Act::Idle, Hold::None),
                    Talk => (Act::Talk, Hold::None),
                    Kneel => (Act::Tend, Hold::None),
                    Haul => (Act::Haul(true), Hold::None),
                    Point => (if hash(m.n, (c.time / 9.0) as u32) < 0.5 { Act::Point } else { Act::Idle }, Hold::None),
                    Write => (Act::Tally, Hold::Board),
                    Sit => (if hash(m.n, (c.time / 27.0) as u32) < 0.6 { Act::Warm(0.34) } else { Act::Eat(0.34) }, Hold::None),
                };
                let k = scale * if kids { 0.8 } else { 1.0 };
                let doing = Doing { pinned: fear, ..Doing::stroll(m.n, m.yaw, k) };
                out.extend(crate::crew::figure(models, c, &mut m.gait, m.p, &doing, &Show { model: mi, act, hold, go: (m.speed / 1.35).min(1.0) }, held));
            }
        }
        out
    }
}

impl Home {
    /// They run about their places, whoever the ball comes to passes it on.
    fn play(&mut self, c: &Scene, dt: f32, posts: &[(f32, f32, f32, Job)]) {
        let n = self.men.len();
        let to = self.men[self.ball.1 % n].0.p;
        let ball = self.ball.0.lerp(to, self.ball.2.min(1.0));
        self.ball.2 += dt * 7.0 / self.ball.0.distance(to).max(4.0);
        if self.ball.2 > 1.25 {
            let next = (self.ball.1 + 1 + (hash((c.time * 7.0) as u32, 3) * (n - 1) as f32) as usize) % n;
            self.ball = (to, next, 0.0);
        }
        let turn = self.place;
        let (s, k) = turn.yaw.sin_cos();
        for (i, (m, post, left)) in self.men.iter_mut().enumerate() {
            *left -= dt;
            if *left <= 0.0 || m.there() && m.still > 1.2 {
                *left = 2.0 + 2.5 * hash(m.n, (c.time * 3.0) as u32);
                let p = posts[*post];
                let r = |q: u32| hash(m.n, (c.time * 3.0) as u32 + q) - 0.5;
                let (x, z) = ((p.0 + 3.2 * r(1)).clamp(-3.3, 3.3), (p.1 + 4.0 * r(2)).clamp(-6.4, 6.4));
                m.way = vec![Vec2::new(turn.x + x * k + z * s, turn.z - x * s + z * k)];
            }
            m.face = (ball.x - m.p.x).atan2(ball.y - m.p.y);
            m.walk(dt, if i == self.ball.1 { 1.6 } else { m.pace });
            m.dodge(c, dt);
        }
    }
}

pub fn add_models(out: &mut Models) {
    let mut m = Mesh::default();
    for (y0, y1, r0, r1) in [(-0.13f32, -0.08f32, 0.05f32, 0.1f32), (-0.08, 0.0, 0.1, 0.13), (0.0, 0.08, 0.13, 0.1), (0.08, 0.13, 0.1, 0.05)] {
        m.cyl(0.0, 0.0, y0, y1, r0, r1, 10, if y0 == 0.0 { 0xf0eee8 } else { 0xe4e2da }, 150, 0, 0);
    }
    for k in 0..5 {
        let a = k as f32 * 1.257;
        m.cube(Vec3::new(a.sin() * 0.105, 0.02, a.cos() * 0.105), Vec3::new(0.07, 0.07, 0.03), a, 0.0, 0x1e2022, 150, 0, 0, 0);
    }
    m.into_model(out, "kit:ball");
    let mut m = Mesh::default();
    m.cyl(0.0, 0.0, -0.025, 0.025, 0.09, 0.09, 12, 0x141416, 120, 0, 0);
    m.into_model(out, "kit:puck");
    // Its head on the ground ahead of whoever holds it, by the lower hand.
    let mut m = Mesh::default();
    m.cyl(0.0, 0.0, -1.18, 0.55, 0.018, 0.018, 6, 0xa98a5c, 220, 0, 8);
    m.cube(Vec3::new(0.0, -1.18, 0.0), Vec3::new(0.5, 0.05, 0.06), 0.0, 0.0, 0x8a6e48, 220, 0, 0, 8);
    for k in 0..7 {
        m.cube(Vec3::new(k as f32 * 0.075 - 0.225, -1.22, 0.0), Vec3::new(0.018, 0.09, 0.02), 0.0, 0.0, 0x6d706e, 140, 120, 0, 3);
    }
    m.into_model(out, "kit:rake");
}
