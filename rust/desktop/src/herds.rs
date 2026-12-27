//! Animals on the open ground: herds with their young and a dog that minds
//! them, hens about the houses, egrets with the buffalo, a fox on its own. They
//! graze, chew, lie down at night, run from guns and hulls and come back when it
//! is quiet. Decoration only, like `city.rs`: they go by what the viewer can see
//! and change nothing in the match.
use crate::assets3d::{Models, World};
use crate::beasts::Coat;
use crate::breeds::{coats, PERCHED};
use crate::city::Scene;
use crate::fx::Fx;
use crate::life::{Flier, Kind as Bird};
use crate::paces::{ahead, way, wrap, Act, Mover, Want, Way};
use crate::view3d::Inst;
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

/// Who goes with a herd besides its own.
#[derive(Clone, Copy, PartialEq)]
enum With {
    None,
    Dog,
    Egrets,
}

/// What lives together: kind, breed (`coats`), young, how many, how far apart.
struct Kind {
    id: &'static str,
    breed: usize,
    young: &'static str,
    n: (u32, u32),
    gap: f32,
    with: With,
}
const fn kind(id: &'static str, breed: usize, young: &'static str, n: (u32, u32), gap: f32, with: With) -> Kind {
    Kind { id, breed, young, n, gap, with }
}
const SHEEP: Kind = kind("sheep", 0, "lamb", (12, 20), 1.35, With::Dog);
const BLACKFACE: Kind = kind("blackface", 0, "lamb", (11, 17), 1.4, With::Dog);
const DAIRY: Kind = kind("cow", 0, "calf", (6, 10), 2.9, With::None);
const BROWN: Kind = kind("cow", 1, "calf", (6, 9), 2.9, With::None);
const PLAINS: Kind = kind("cow", 2, "calf", (7, 10), 3.0, With::Dog);
const GOATS: Kind = kind("goat", 0, "kid", (8, 13), 1.6, With::None);
const DARK_GOATS: Kind = kind("goat", 1, "kid", (9, 14), 1.6, With::Dog);
const CAMELS: Kind = kind("camel", 0, "camelcalf", (4, 7), 3.8, With::None);
const CARAVAN: Kind = kind("camel", 1, "", (4, 6), 3.4, With::None);
const DONKEYS: Kind = kind("donkey", 1, "", (2, 4), 2.4, With::None);
const HORSES: Kind = kind("horse", 0, "foal", (5, 9), 3.2, With::None);
const DEER: Kind = kind("deer", 0, "fawn", (8, 13), 2.4, With::None);
const BUFFALO: Kind = kind("buffalo", 0, "buffcalf", (5, 8), 3.0, With::Egrets);
const HENS: Kind = kind("hen", 0, "", (5, 9), 0.9, With::None);
const FOX: Kind = kind("fox", 0, "", (1, 1), 1.0, With::None);
const SNOWFOX: Kind = kind("snowfox", 0, "", (1, 2), 5.0, With::None);

#[derive(Clone, Copy, PartialEq)]
enum Role {
    Grazer,
    /// Keeps to its mother, that one of the herd.
    Young(usize),
    Dog,
    Hen,
    Egret,
    Fox,
}

struct Beast {
    id: &'static str,
    way: &'static Way,
    coat: Coat,
    role: Role,
    m: Mover,
    to: Vec2,
    pace: f32,
    act: Act,
    look: f32,
    /// Seconds until it thinks of something else, until it takes fright, and
    /// of fright left.
    rest: f32,
    wait: f32,
    fear: f32,
    /// Of an egret in the air.
    wing: Option<Flier>,
    /// Which way round the dog goes.
    round: f32,
    n: u32,
}

struct Herd {
    kind: &'static Kind,
    /// Where it belongs and where it is.
    origin: Vec2,
    home: Vec2,
    threat: Vec2,
    /// Seconds since the last fright, and out of sight.
    calm: f32,
    idle: f32,
    /// What stands about here: where and how wide.
    solid: Vec<(Vec2, f32)>,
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

/// Ground an animal would walk on.
fn firm(w: &World, p: Vec2) -> bool {
    let y = w.height(p.x, p.y);
    p.abs().max_element() < w.half - 6.0 && w.above(p.x, p.y) > 0.5 && (w.height(p.x + 1.2, p.y) - y).abs().max((w.height(p.x, p.y + 1.2) - y).abs()) < 0.5 && !w.civ.iter().any(|c| p.distance(Vec2::new(c.x, c.z)) < (c.w + c.d) * 0.36 + 1.5)
}

/// Ground, and nothing on it, for one `half` as long as it is.
fn open(w: &World, solid: &[(Vec2, f32)], p: Vec2, half: f32) -> bool {
    firm(w, p) && !solid.iter().any(|s| s.0.distance_squared(p) < (s.1 + half).powi(2))
}

/// The small ones a little over life size, or the grass swallows them.
fn large(id: &str) -> f32 {
    match id {
        "sheep" | "blackface" | "goat" | "dog" | "fox" | "snowfox" => 1.14,
        "lamb" | "kid" => 1.25,
        "hen" => 1.35,
        _ => 1.0,
    }
}

impl Beast {
    /// Half its length, metres.
    fn half(&self) -> f32 {
        self.way.rig.tall * self.way.rig.scale * self.m.size * 0.55
    }

    fn new(id: &'static str, breed: usize, role: Role, p: Vec2, n: u32) -> Self {
        let list = coats(id)[breed % coats(id).len()];
        let mut coat = list[(hash(n, 120) * list.len() as f32) as usize % list.len()];
        coat.own = (hash(n, 121) * 255.0) as u32;
        // Not every one of them carries horns or a bell.
        if hash(n, 122) < 0.3 && id == "goat" {
            coat.worn &= !u32::from(crate::breeds::HORNS);
        }
        if matches!(role, Role::Hen | Role::Egret) {
            coat.worn = u32::from(PERCHED);
        }
        let m = Mover::new(p, hash(n, 60) * TAU, (0.92 + 0.16 * hash(n, 100)) * large(id), hash(n, 61));
        Beast { id, way: way(id), coat, role, m, to: p, pace: 0.0, act: Act::Stand, look: 0.0, rest: hash(n, 80) * 6.0, wait: 0.0, fear: 0.0, wing: None, round: 1.0, n }
    }

    /// Off to `to` at `pace`, with `act` when it gets there or on the way.
    fn go(&mut self, to: Vec2, pace: f32, act: Act) {
        (self.to, self.pace, self.act) = (to, pace, act);
    }
    fn facing(&self, at: Vec2) -> f32 {
        let d = at - self.m.p;
        wrap(d.x.atan2(d.y) - self.m.yaw)
    }
}

impl Herds {
    pub fn begin(&mut self, id: &str, w: &World) {
        if self.map == id {
            return;
        }
        // Not before everything else has its place.
        let taken = crate::dressing::TAKEN.lock().unwrap_or_else(|e| e.into_inner());
        if taken.0 != id {
            return;
        }
        *self = Herds { map: id.to_owned(), ..Herds::default() };
        if id == "sanfrancisco" {
            return;
        }
        let trees = w.trees.iter().map(|t| (Vec2::new(t.1.x, t.1.z), 0.35));
        let rocks = w.rocks.iter().map(|r| (Vec2::new(r.x, r.z), r.s * 1.1));
        let solid: Vec<(Vec2, f32)> = taken.1.iter().map(|t| (Vec2::new(t.0, t.1), t.2)).chain(trees).chain(rocks).collect();
        drop(taken);
        let biome = w.info["biome"].as_str().unwrap_or("temperate");
        let kinds: &[&Kind] = match biome {
            "desert" => &[&CAMELS, &DARK_GOATS, &DONKEYS, &CARAVAN, &GOATS],
            "steppe" => &[&HORSES, &SHEEP, &PLAINS, &GOATS],
            "winter" | "arctic" => &[&DEER],
            "tropical" => &[&BUFFALO, &GOATS],
            _ => &[&SHEEP, &DAIRY, &HORSES, &BLACKFACE, &BROWN],
        };
        let roads = crate::land::joined(id, w);
        let fields = crate::roadside::fields(w, &roads);
        let scars = crate::scars::of(id);
        let salt = id.bytes().fold(7u32, |a, b| a.wrapping_mul(33).wrapping_add(u32::from(b))) % 9973;
        let most = ((w.half * 2.0 / 62.0).powi(2) as usize).clamp(2, 16);
        let free = |p: Vec2| firm(w, p) && !fields.iter().any(|f| f.at(p.x, p.y).2 > -1.0) && !roads.iter().any(|r| r.edge(p.x, p.y) > -1.0) && !crate::dressing::paved(w, p.x, p.y);
        for i in 0..900u32 {
            if self.list.len() >= most {
                break;
            }
            let home = Vec2::new(hash(i, salt) * 2.0 - 1.0, hash(i, salt + 1) * 2.0 - 1.0) * (w.half - 14.0);
            let level = (0..8).map(|k| home + ahead(k as f32 * TAU / 8.0) * 7.0).chain([home]).all(free);
            if !level
                || solid.iter().any(|s| s.1 > 1.5 && s.0.distance(home) < s.1 + 6.0)
                || crate::scars::clear(&scars, home.x, home.y) < 26.0
                || w.starts.iter().any(|s| home.distance((*s).into()) < 46.0)
                || w.keepouts.iter().any(|k| home.distance(Vec2::new(k.0, k.1)) < k.2 + 9.0)
                || w.trees.iter().filter(|t| home.distance(Vec2::new(t.1.x, t.1.z)) < 8.0).count() > 2
                || self.list.iter().any(|h| h.home.distance(home) < 42.0)
            {
                continue;
            }
            self.settle(w, &solid, kinds[self.list.len() % kinds.len()], home, i, salt);
        }
        // A fox or two, each on its own ground.
        if matches!(biome, "winter" | "arctic") {
            let fox: &'static Kind = if biome == "arctic" || w.ice { &SNOWFOX } else { &FOX };
            let mut left = 2 + (w.half / 160.0) as usize;
            for i in 1000..1400u32 {
                let home = Vec2::new(hash(i, salt) * 2.0 - 1.0, hash(i, salt + 1) * 2.0 - 1.0) * (w.half - 20.0);
                if left > 0 && free(home) && w.starts.iter().all(|s| home.distance((*s).into()) > 50.0) && self.list.iter().all(|h| h.home.distance(home) > 30.0) {
                    self.settle(w, &solid, fox, home, i, salt);
                    left -= 1;
                }
            }
        }
        // Hens in the yards of village houses.
        if !matches!(biome, "winter" | "arctic") {
            let mut yards: Vec<Vec2> = Vec::new();
            for (i, c) in w.civ.iter().enumerate() {
                let house = matches!(c.model.split(':').nth(2), Some("house" | "house2" | "chalet" | "gable" | "timber"));
                let mid = Vec2::new(c.x, c.z);
                if !house || yards.len() >= 6 || yards.iter().any(|y| y.distance(mid) < 34.0) || w.starts.iter().any(|s| mid.distance((*s).into()) < 40.0) {
                    continue;
                }
                let spot = (0..10).map(|k| mid + ahead(hash(i as u32, 7) * TAU + k as f32 * 0.63) * ((c.w + c.d) * 0.36 + 4.0)).find(|p| free(*p) && (0..4).all(|k| free(*p + ahead(k as f32 * 1.57) * 1.6)) && open(w, &solid, *p, 0.8));
                if let Some(p) = spot {
                    yards.push(p);
                    self.settle(w, &solid, &HENS, p, 2000 + i as u32, salt);
                }
            }
        }
    }

    fn settle(&mut self, w: &World, solid: &[(Vec2, f32)], kind: &'static Kind, home: Vec2, i: u32, salt: u32) {
        let solid: Vec<(Vec2, f32)> = solid.iter().copied().filter(|t| t.0.distance(home) < 75.0).collect();
        // The spot, or one near it that is free.
        let near = |p: Vec2, half: f32| (0..12).map(|k| p + ahead(k as f32 * 2.4) * k as f32 * 0.5).find(|q| open(w, &solid, *q, half));
        let n = kind.n.0 + (hash(i, salt + 2) * (kind.n.1 - kind.n.0 + 1) as f32) as u32;
        let mut all: Vec<Beast> = Vec::new();
        for k in 0..n {
            // Loose, and never two on one spot.
            let r = kind.gap * (0.6 + k as f32).sqrt();
            let p = home + ahead(k as f32 * 2.4 + hash(i, k + 40)) * r;
            let own = (i % 4000) * 64 + k;
            // Every fourth or so is a young one, near a grown one.
            let mother = (!kind.young.is_empty() && k > 1 && k % 4 == 3).then(|| all.iter().rposition(|b| b.role == Role::Grazer)).flatten();
            let role = match (kind.id, mother) {
                ("hen", _) => Role::Hen,
                ("fox" | "snowfox", _) => Role::Fox,
                (_, Some(m)) => Role::Young(m),
                _ => Role::Grazer,
            };
            let p = mother.map_or(p, |m| all[m].m.p + ahead(hash(i, k + 70) * TAU) * kind.gap * 0.5);
            let mut b = Beast::new(if mother.is_some() { kind.young } else { kind.id }, kind.breed, role, p, own);
            if let Some(q) = near(p, b.half()) {
                (b.m.p, b.to) = (q, q);
                all.push(b);
            }
        }
        let extra: (Role, &'static str, u32) = match kind.with {
            With::Dog => (Role::Dog, "dog", 1),
            With::Egrets => (Role::Egret, "egret", 4),
            With::None if kind.id == "hen" && hash(i, salt + 9) < 0.5 => (Role::Dog, "dog", 1),
            With::None => (Role::Dog, "dog", 0),
        };
        for k in 0..extra.2 {
            let p = home + ahead(hash(i, k + 90) * TAU) * (kind.gap * (n as f32).sqrt() + 1.5);
            all.push(Beast::new(extra.1, 0, extra.0, near(p, 0.5).unwrap_or(home), (i % 4000) * 64 + 50 + k));
        }
        if all.is_empty() {
            return;
        }
        if std::env::var_os("FL_COUNT").is_some() {
            eprintln!("FL_COUNT herd life:{} {:.0},{:.0}", kind.id, home.x, home.y);
        }
        self.list.push(Herd { kind, origin: home, home, threat: home, calm: 99.0, idle: 99.0, solid, all });
    }

    /// `shown`: whether any of a ball may be on the screen. A herd nobody looks
    /// at stands still and costs nothing.
    pub fn graze(&mut self, c: &Scene, shown: &dyn Fn(Vec3, f32) -> bool) {
        if c.dt <= 0.0 {
            return;
        }
        let dt = c.dt.min(0.1);
        let bangs: Vec<Vec2> = c.shots.iter().filter(|s| s.2 > self.heard).map(|s| Vec2::new(s.0, s.1)).collect();
        self.heard = c.time;
        for h in &mut self.list {
            h.calm += dt;
            h.fright(c, &bangs);
            let y = c.w.height(h.home.x, h.home.y);
            if shown(Vec3::new(h.home.x, y, h.home.y), 30.0) {
                if h.idle > 12.0 {
                    h.meet(c);
                }
                h.idle = 0.0;
                h.live(c, dt);
            } else {
                h.idle += dt;
                if h.idle > 12.0 && h.calm > 40.0 {
                    h.home = h.origin;
                }
            }
        }
    }

    pub fn pieces(&self, c: &Scene, fx: &mut Fx, models: &Models) -> Vec<(u32, Inst)> {
        let mut out = Vec::new();
        let ground = |p: Vec2| (c.ground)(p.x, p.y);
        for h in self.list.iter().filter(|h| h.idle == 0.0) {
            let at = |id: &str| models.by_id.get(&format!("life:{id}")).map(|&k| models.list[k].first);
            for b in h.all.iter().filter(|b| (c.sees)(b.m.p.x, b.m.p.y)) {
                let Some(part) = at(b.id) else { continue };
                if let Some(f) = &b.wing {
                    out.push((part, f.inst(Bird::Egret, b.m.size)));
                    continue;
                }
                let (base, pose) = b.m.pose(b.way, &ground);
                let r = b.way.rig;
                out.push((part, pose.inst(r, base, &b.coat, 0.35 + 0.65 * b.m.v.min(1.0))));
                let s = r.scale * b.m.size;
                let (wide, long) = (r.legs[0].x * s * 1.5, r.legs[0].j[4].y.max(r.tall * 0.2) * s * 1.35);
                let down = if b.m.standing() { 0.42 } else { 0.62 };
                fx.contact(Vec3::new(b.m.p.x, ground(b.m.p), b.m.p.y), b.m.yaw, [wide, -long, long], 0.0, down);
            }
        }
        out
    }

    /// Who stands or lies in the grass, and how far round it is pressed down.
    pub fn trod(&self) -> Vec<[f32; 3]> {
        self.list.iter().filter(|h| h.idle == 0.0).flat_map(|h| &h.all).filter(|b| b.wing.is_none()).map(|b| [b.m.p.x, b.m.p.y, b.half() + 0.25]).collect()
    }

    /// Who is running, for the dust: where, which way, how big, how hard.
    pub fn runners(&self) -> impl Iterator<Item = (Vec2, Vec2, f32, f32)> + '_ {
        let all = self.list.iter().filter(|h| h.idle == 0.0).flat_map(|h| &h.all);
        all.filter(|b| b.wing.is_none() && b.m.v > 2.6 && b.role != Role::Hen).map(|b| (b.m.p, ahead(b.m.yaw), b.way.rig.tall * b.way.rig.scale * 0.42, (b.m.v / 9.0).min(0.8)))
    }
}

impl Herd {
    /// Guns or a hull near by: off they go, all the same way, somewhere quieter.
    fn fright(&mut self, c: &Scene, bangs: &[Vec2]) {
        let hen = self.kind.id == "hen";
        let (ear, eye) = if hen { (26.0, 9.0) } else { (48.0, 24.0) };
        let home = self.home;
        let near = |p: &Vec2| p.distance(home);
        let scare = bangs.iter().copied().filter(|b| near(b) < ear).chain(c.army.iter().filter(|a| a.1 > 1.0).map(|a| a.0).filter(|a| near(a) < eye)).min_by(|a, b| near(a).total_cmp(&near(b)));
        let Some(s) = scare else { return };
        if self.calm < 2.5 {
            self.calm = self.calm.min(1.0);
            return;
        }
        self.calm = 0.0;
        self.threat = s;
        if std::env::var_os("FL_COUNT").is_some() {
            eprintln!("FL_COUNT fright {} {:.0},{:.0} {:.1} s", self.kind.id, home.x, home.y, c.time);
        }
        let off = (home - s).normalize_or(Vec2::X);
        let far = if hen { 7.0 } else { 28.0 };
        let to = [0.0f32, 0.6, -0.6, 1.2, -1.2, 1.9, -1.9].into_iter().map(|a| home + Vec2::from_angle(a).rotate(off) * far).find(|p| open(c.w, &self.solid, *p, 2.5) && !c.built.iter().any(|b| b.distance(*p) < 14.0));
        self.home = to.unwrap_or(home);
        for b in &mut self.all {
            // Those next to it first.
            b.wait = 0.05 + (b.m.p.distance(s) * 0.022).min(1.1) + 0.35 * hash(b.n, (c.time * 3.0) as u32);
            b.fear = b.wait + 6.0 + 4.0 * hash(b.n, 5);
        }
    }

    /// Seen again after a while: everybody somewhere new and at something.
    fn meet(&mut self, c: &Scene) {
        let night = c.lit > 0.5;
        let t = (c.time * 0.5) as u32;
        for i in 0..self.all.len() {
            let mother = if let Role::Young(m) = self.all[i].role { Some(self.all[m].m.p) } else { None };
            let b = &mut self.all[i];
            let spread = self.kind.gap * (0.6 + i as f32).sqrt() * if b.role == Role::Dog { 1.4 } else { 1.0 };
            let p = mother.map_or(self.home + ahead(i as f32 * 2.4 + hash(b.n, t)) * spread, |m| m + ahead(hash(b.n, t) * TAU) * self.kind.gap * 0.55);
            let p = if open(c.w, &self.solid, p, b.half()) { p } else { b.m.p };
            let mut m = Mover::new(p, hash(b.n, t + 1) * TAU, b.m.size, hash(b.n, 61));
            let lying = match b.role {
                Role::Egret | Role::Fox => 0.0,
                Role::Hen => f32::from(u8::from(night)),
                _ if night => 0.9,
                _ if self.kind.id == "camel" && self.kind.breed == 1 => 0.6,
                _ => 0.22,
            };
            b.act = if hash(b.n, t + 2) < 0.7 { Act::Graze } else { Act::Stand };
            if hash(b.n, t + 3) < lying {
                let asleep = night && hash(b.n, t + 4) < 0.75;
                b.act = if asleep { Act::Sleep } else { Act::Lie };
                m = m.laid(asleep);
            }
            (b.m, b.to, b.wing, b.fear, b.wait) = (m, p, None, 0.0, 0.0);
            b.rest = 2.0 + 10.0 * hash(b.n, t + 5);
        }
    }

    fn live(&mut self, c: &Scene, dt: f32) {
        let ground = |p: Vec2| (c.ground)(p.x, p.y);
        let night = c.lit > 0.5;
        let t = (c.time * 3.0) as u32;
        // Quiet for a while: back towards where they belong, a bit at a time.
        if self.calm > 24.0 && self.home.distance(self.origin) > 1.0 && (self.calm * 0.1).fract() < dt * 0.1 {
            let to = self.home + (self.origin - self.home).clamp_length_max(9.0);
            self.home = if open(c.w, &self.solid, to, 1.5) { to } else { self.origin };
        }
        let spots: Vec<Vec2> = self.all.iter().map(|b| b.m.p).collect();
        let flock: Vec<Vec2> = self.all.iter().filter(|b| !matches!(b.role, Role::Dog | Role::Egret)).map(|b| b.m.p).collect();
        let mid = flock.iter().sum::<Vec2>() / flock.len().max(1) as f32;
        let wide = flock.iter().map(|p| p.distance(mid)).fold(0.0, f32::max);
        let dog = self.all.iter().find(|b| b.role == Role::Dog && b.m.v > 1.0).map(|b| b.m.p);
        let men: Vec<(Vec2, f32)> = c.army.iter().copied().filter(|a| a.0.distance(mid) < wide + 14.0).collect();
        let homes = self.home;
        let (gap, calm, threat) = (self.kind.gap, self.calm, self.threat);
        let host = self.all.iter().position(|b| b.role == Role::Grazer);
        for i in 0..self.all.len() {
            let mother = if let Role::Young(m) = self.all[i].role { Some((self.all[m].m.p, self.all[m].m.yaw, self.all[m].m.v, self.all[m].fear)) } else { None };
            let ride = host.filter(|_| self.all[i].role == Role::Egret && self.all[i].n % 4 == 2).map(|h| self.all[h].m.p);
            let b = &mut self.all[i];
            let p = b.m.p;
            b.rest -= dt;
            let was = b.fear;
            b.fear = (b.fear - dt).max(0.0);
            let spread = gap * (1.2 + (spots.len() as f32).sqrt());

            if b.role == Role::Egret {
                let y = ground(p);
                if let Some(f) = &mut b.wing {
                    let high = b.fear > 3.0;
                    let goal = if high {
                        let q = homes + ahead(c.time * 0.5 + b.n as f32 * 0.9) * 9.0;
                        Vec3::new(q.x, ground(homes) + 6.5 + (b.n % 4) as f32, q.y)
                    } else {
                        Vec3::new(b.to.x, ground(b.to), b.to.y)
                    };
                    let done = f.go(Bird::Egret, goal, !high, dt);
                    b.m.p = Vec2::new(f.p.x, f.p.z);
                    b.m.yaw = f.yaw;
                    if done {
                        b.wing = None;
                        b.m.lost();
                    }
                    continue;
                }
                if was > 0.0 && b.wait > 0.0 {
                    b.wait -= dt;
                    if b.wait <= 0.0 {
                        b.wing = Some(Flier::new(Vec3::new(p.x, y + 0.1, p.y), b.m.yaw));
                        let near = homes + ahead(hash(b.n, t) * TAU) * spread * 0.7;
                        b.to = if firm(c.w, near) { near } else { homes };
                    }
                }
            }

            // Taking fright: the head goes up, then they are off.
            if b.fear > 0.0 {
                if b.wait > 0.0 {
                    b.wait -= dt;
                    b.act = Act::Stand;
                    b.look = b.facing(threat);
                    if b.wait <= 0.0 {
                        let off = (homes - threat).normalize_or(Vec2::Y);
                        // Bunched as they run, the dog behind them.
                        let to = if b.role == Role::Dog { homes - off * (spread * 0.6 + 2.0) } else { homes + (p - mid) * 0.6 + ahead(hash(b.n, t) * TAU) * gap * 0.5 };
                        b.go(to, b.way.run * (0.78 + 0.22 * hash(b.n, 7)), Act::Stand);
                        b.look = 0.0;
                    }
                } else if p.distance(b.to) < 0.8 {
                    // Safe for now: a look back at it.
                    b.look = b.facing(threat);
                    b.act = Act::Stand;
                }
            } else {
                if was > 0.0 {
                    b.rest = 1.0 + 5.0 * hash(b.n, t);
                }
                // Out of the way of whoever comes on foot.
                if let Some(a) = men.iter().find(|a| a.0.distance(p) < if b.role == Role::Hen { 2.6 } else { 2.2 } + a.1) {
                    let off = (p - a.0).normalize_or(Vec2::X);
                    b.go(p + off * 3.5, b.way.walk * 2.2, Act::Stand);
                    b.look = b.facing(a.0);
                    b.rest = 2.5;
                }
                match b.role {
                    Role::Dog => {
                        if b.rest <= 0.0 {
                            let lying = b.act == Act::Lie;
                            if night && calm > 20.0 && hash(b.n, t) < 0.85 {
                                b.go(p, 0.0, Act::Sleep);
                                b.rest = 25.0;
                            } else if lying || hash(b.n, t + 1) < 0.35 {
                                // Round the flock for a stretch.
                                b.round = if hash(b.n, t + 2) < 0.5 { 1.0 } else { -1.0 };
                                b.go(p, 1.0, Act::Stand);
                                b.rest = 3.5 + 5.0 * hash(b.n, t + 3);
                            } else {
                                b.go(p, 0.0, Act::Lie);
                                b.rest = 5.0 + 9.0 * hash(b.n, t + 4);
                            }
                        }
                        if b.pace > 0.0 {
                            let r = p - mid;
                            let a = r.x.atan2(r.y) + b.round * 0.55;
                            b.to = mid + ahead(a) * (wide + 2.4);
                            b.pace = if calm < 90.0 { 5.2 } else { 3.2 };
                            b.look = b.facing(mid) * 0.5;
                        } else {
                            b.look = b.facing(mid).clamp(-1.2, 1.2);
                        }
                    }
                    Role::Hen => {
                        if let Some(d) = dog.filter(|d| d.distance(p) < 2.2) {
                            b.go(p + (p - d).normalize_or(Vec2::X) * 2.5, b.way.run, Act::Stand);
                            b.rest = 1.0;
                        } else if b.rest <= 0.0 {
                            b.rest = 0.8 + 2.6 * hash(b.n, t);
                            if night {
                                b.go(p, 0.0, Act::Sleep);
                                b.rest = 20.0;
                            } else {
                                let far = p.distance(homes) > spread;
                                let to = if far { homes } else { p + ahead(b.m.yaw + (hash(b.n, t + 1) - 0.5) * 2.4) * 1.1 * hash(b.n, t + 2) };
                                b.go(to, b.way.walk, if hash(b.n, t + 3) < 0.72 { Act::Graze } else { Act::Stand });
                                b.look = 1.4 * (hash(b.n, t + 4) - 0.5);
                            }
                        }
                    }
                    Role::Fox => {
                        if b.rest <= 0.0 && !b.m.leaping() {
                            let r = hash(b.n, t);
                            b.look = 0.0;
                            if b.act == Act::Pounce {
                                b.go(p, 0.0, Act::Graze);
                                b.rest = 2.5;
                            } else if p.distance(homes) > 26.0 || r < 0.45 {
                                let to = homes + ahead(hash(b.n, t + 1) * TAU) * 24.0 * hash(b.n, t + 2).sqrt();
                                b.go(to, b.way.walk * 2.6, Act::Stand);
                                b.rest = 3.0 + 6.0 * hash(b.n, t + 3);
                            } else if r < 0.68 {
                                b.go(p, 0.0, Act::Stand);
                                b.look = 2.2 * (hash(b.n, t + 4) - 0.5);
                                b.rest = 2.0;
                            } else if r < 0.86 {
                                b.go(p, 0.0, Act::Pounce);
                                b.rest = 0.9;
                            } else {
                                b.go(p + ahead(b.m.yaw) * 1.5, 0.35, Act::Graze);
                                b.rest = 3.0;
                            }
                        }
                    }
                    Role::Egret => {
                        if let Some(back) = ride {
                            b.to = back + ahead(b.m.yaw + 1.3) * 1.5;
                            b.pace = b.way.walk * 1.4;
                        }
                        if b.rest <= 0.0 {
                            b.rest = 1.5 + 4.0 * hash(b.n, t);
                            let by = spots[(hash(b.n, t + 1) * flock.len() as f32) as usize % spots.len()];
                            let to = by + ahead(hash(b.n, t + 2) * TAU) * 1.6;
                            b.go(if p.distance(by) > 3.0 { to } else { p + ahead(b.m.yaw) * 0.8 }, b.way.walk, if hash(b.n, t + 3) < 0.4 && !night { Act::Graze } else { Act::Stand });
                        }
                    }
                    Role::Young(_) => {
                        let (at, yaw, v, _) = mother.unwrap_or((homes, 0.0, 0.0, 0.0));
                        let far = p.distance(at);
                        let side = at + ahead(yaw + if b.n % 2 == 0 { 1.5 } else { -1.5 }) * gap * 0.42;
                        if far > gap * 1.3 || (v > 0.6 && far > gap * 0.8) {
                            b.go(side, if far > gap * 2.4 { 2.6 } else { b.way.walk * 1.3 }, Act::Stand);
                            b.rest = b.rest.max(1.0);
                        } else if b.rest <= 0.0 {
                            let r = hash(b.n, t);
                            b.look = 0.0;
                            b.rest = 4.0 + 8.0 * hash(b.n, t + 1);
                            if night {
                                b.go(p, 0.0, Act::Sleep);
                                b.rest = 25.0;
                            } else if r < 0.22 {
                                // A dash for the joy of it.
                                b.go(at + ahead(hash(b.n, t + 2) * TAU) * gap * 1.2, b.way.run * 0.6, Act::Stand);
                                b.rest = 1.6;
                            } else if r < 0.55 {
                                b.go(side, 0.3, Act::Graze);
                            } else if r < 0.75 {
                                b.go(p, 0.0, Act::Stand);
                                b.look = 2.0 * (hash(b.n, t + 3) - 0.5);
                            } else {
                                b.go(p, 0.0, if r < 0.85 { Act::Sleep } else { Act::Lie });
                                b.rest = 14.0;
                            }
                        }
                    }
                    Role::Grazer => {
                        if let Some(d) = dog.filter(|d| d.distance(p) < 3.4 && b.m.standing()) {
                            // The dog is at their heels: in with the others.
                            b.go(p + (mid - p).normalize_or(mid - d) * 2.2, b.way.walk * 2.4, Act::Stand);
                            b.rest = 2.0;
                        } else if b.rest <= 0.0 {
                            let r = hash(b.n, t);
                            let lying = matches!(b.act, Act::Lie | Act::Sleep);
                            b.look = 0.0;
                            b.rest = 5.0 + 10.0 * hash(b.n, t + 1);
                            // They lie down together, more or less.
                            let siesta = (c.time * 0.017 + homes.x).sin() > if self.kind.breed == 1 && self.kind.id == "camel" { -0.6 } else { 0.62 };
                            if night && calm > 20.0 {
                                b.go(p, 0.0, if r < 0.75 { Act::Sleep } else { Act::Lie });
                                b.rest = 20.0 + 20.0 * r;
                            } else if p.distance(homes) > spread {
                                b.go(homes + ahead(hash(b.n, t + 2) * TAU) * spread * 0.6 * hash(b.n, t + 3), b.way.walk, Act::Stand);
                            } else if (lying && r < 0.6) || (siesta && r < 0.7) || r < 0.06 {
                                b.go(p, 0.0, Act::Lie);
                                b.rest = 18.0 + 16.0 * hash(b.n, t + 4);
                            } else if r < 0.72 || siesta {
                                b.go(p + ahead(b.m.yaw + (hash(b.n, t + 5) - 0.5) * 1.6) * (1.0 + 2.5 * hash(b.n, t + 6)), 0.24 * b.way.walk / 0.8, Act::Graze);
                            } else if r < 0.82 {
                                b.go(homes + ahead(hash(b.n, t + 2) * TAU) * spread * hash(b.n, t + 3).sqrt(), b.way.walk * 0.9, Act::Stand);
                            } else if r < 0.95 {
                                b.go(p, 0.0, Act::Stand);
                                b.look = 2.4 * (hash(b.n, t + 7) - 0.5);
                                b.rest = 3.0;
                            } else {
                                b.go(p, 0.0, Act::Shake);
                                b.rest = 0.9;
                            }
                        }
                    }
                }
            }

            // Which way, round whatever stands there and one another.
            let gone = b.to - p;
            let far = gone.length();
            let mut want = Want { to: b.m.yaw, v: 0.0, look: b.look, act: b.act, afraid: b.fear > 0.0 };
            if b.pace > 0.0 && far > 0.35 {
                want.v = b.pace * (far / (0.25 + b.pace * 0.45)).min(1.0);
                if want.v < 0.12 {
                    want.v = 0.12;
                }
                if matches!(want.act, Act::Lie | Act::Sleep) {
                    want.act = Act::Stand;
                }
                let mut aim = gone / far;
                for (j, q) in spots.iter().enumerate() {
                    let d = p - *q;
                    let near = gap * if b.fear > 0.0 { 0.75 } else { 0.55 };
                    if j != i && d.length_squared() < near * near {
                        aim += d.normalize_or(Vec2::X) * (1.0 - d.length() / near) * 1.3;
                    }
                }
                let aim = aim.normalize_or(gone / far);
                let yaw = aim.x.atan2(aim.y);
                let half = b.half();
                let reach = half * 0.5 + 0.35 + b.m.v * 0.35;
                let clear = |a: f32| {
                    let q = p + ahead(a) * reach;
                    // Out of a thing it may always go, never further in.
                    let hit = |at: Vec2, r: f32| at.distance_squared(q) < r * r && at.distance_squared(q) < at.distance_squared(p);
                    firm(c.w, q) && !c.built.iter().any(|k| hit(*k, 6.5 + half)) && !self.solid.iter().any(|s| hit(s.0, s.1 + half))
                };
                match [0.0f32, 0.5, -0.5, 1.1, -1.1, 1.8, -1.8].into_iter().map(|a| yaw + a).find(|a| clear(*a)) {
                    Some(a) => want.to = a,
                    None if firm(c.w, p) => {
                        want.v = 0.0;
                        b.to = p;
                    }
                    None => want.to = yaw,
                }
            }
            if b.wait > 0.0 {
                want.v = 0.0;
            }
            b.m.step(b.way, &want, dt, &ground);
        }
    }
}
