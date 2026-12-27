//! What a base's own people do all day: fuel the aircraft, carry shells to a
//! howitzer, weld and mend while the works is busy, bring its tanks out, drill,
//! run up the flag, sit round a fire at night, and keep house at headquarters,
//! where every nation has habits of its own (`court`). Each in its own
//! working clothes (`CREWS` in `src/units/people.js`). They stand where the
//! buildings leave room inside their own plots, and run indoors when shots
//! fall. Decoration only: nobody can select, shoot or meet them.
use crate::assets3d::Models;
use crate::bases::{Plan, Site};
use crate::city::{Piece, Scene};
use crate::fx::Fx;
use crate::gait::{Act, Doing, Gait, Pose};
use crate::motors::{self, Drive, Rolling};
use crate::near::{Glow, Scene as Night};
use crate::props::Mesh;
use glam::{Mat4, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The nations in the order of `flag_of` in world.rs.
pub const NATIONS: [&str; 6] = ["coalition", "uk", "meridian", "russia", "korea", "ashfall"];
const EARSHOT: f32 = 42.0;
const QUIET: f32 = 14.0;

/// A building of a side as the one who looks on knows it.
#[derive(Clone, Copy)]
pub struct House {
    pub id: u32,
    pub owner: usize,
    /// Whose design it is, and whose people work there now.
    pub built: usize,
    pub nation: usize,
    pub role: Role,
    pub at: Vec2,
    pub yaw: f32,
    pub half: Vec2,
    /// It is making something.
    pub busy: bool,
    pub hurt: f32,
    /// Where a gun points, and the seconds since it fired.
    pub aim: f32,
    pub fired: f32,
    /// Its big door (x, y, z, wide, high) and flagstaff (x, z, high).
    pub door: Option<[f32; 5]>,
    pub hoist: Option<[f32; 3]>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    Hq,
    Barracks,
    Factory,
    Airfield,
    Gun,
    Other,
}

impl House {
    pub fn spot(&self, x: f32, z: f32) -> Vec2 {
        let (s, c) = self.yaw.sin_cos();
        Vec2::new(self.at.x + x * c + z * s, self.at.y - x * s + z * c)
    }
    /// The middle of the ground a barracks drills on.
    pub fn drill(&self) -> Vec2 {
        DRILL[self.built].1.iter().fold(Vec2::ZERO, |a, p| a + self.spot(p[0], p[1]) * 0.25)
    }
    fn local(&self, p: Vec2) -> Vec2 {
        let ((s, c), d) = (self.yaw.sin_cos(), p - self.at);
        Vec2::new(d.x * c - d.y * s, d.x * s + d.y * c)
    }
}

/// An aircraft on its stand.
#[derive(Clone, Copy)]
pub struct Craft {
    pub id: u32,
    pub at: Vec2,
    pub yaw: f32,
    pub half: f32,
    pub top: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Hold {
    None,
    Box,
    Shell,
    Wands,
    Board,
    Torch,
    Nozzle,
    Mug,
    Rake,
}

/// Someone ready to draw.
pub struct Figure {
    pub model: usize,
    pub base: Mat4,
    pub pose: Option<Pose>,
    pub go: f32,
}

pub fn hash(a: u32, b: u32) -> f32 {
    crate::dressing::hash(a as f32, b as f32, 4177)
}
fn turned(yaw: f32, to: f32, most: f32) -> f32 {
    yaw + ((to - yaw + TAU * 1.5).rem_euclid(TAU) - PI).clamp(-most, most)
}
fn toward(a: Vec2, b: Vec2) -> f32 {
    (b.x - a.x).atan2(b.y - a.y)
}
fn ahead(yaw: f32) -> Vec2 {
    Vec2::new(yaw.sin(), yaw.cos())
}

/// The model of one of nation `n`'s people.
pub fn model(models: &Models, n: usize, k: u32) -> Option<usize> {
    models.get(&format!("crew:{}{}", NATIONS[n.min(5)], k % 2))
}

pub struct Man {
    pub p: Vec2,
    pub way: Vec<Vec2>,
    pub yaw: f32,
    pub face: f32,
    pub speed: f32,
    pub pace: f32,
    pub act: Act,
    pub hold: Hold,
    /// Seconds he has stood where he stands.
    pub still: f32,
    pub inside: bool,
    /// What he is at, and since when.
    pub step: u8,
    pub since: f32,
    pub n: u32,
    pub gait: Gait,
}

impl Man {
    pub fn new(p: Vec2, yaw: f32, n: u32) -> Man {
        Man { p, way: Vec::new(), yaw, face: yaw, speed: 0.0, pace: 1.3 + 0.2 * hash(n, 9), act: Act::Idle, hold: Hold::None, still: 0.0, inside: true, step: 0, since: 0.0, n, gait: Gait::default() }
    }
    /// On his way to `to`, to face `face` there.
    pub fn send(&mut self, to: Vec2, face: f32) {
        self.face = face;
        if self.way.last().map_or(self.p, |w| *w).distance(to) > 0.12 {
            self.way = vec![to];
        }
    }
    pub fn there(&self) -> bool {
        self.way.is_empty()
    }
    pub fn out(&mut self, at: Vec2, yaw: f32) {
        if self.inside {
            (self.inside, self.p, self.yaw, self.speed, self.still) = (false, at, yaw, 0.0, 0.0);
            self.way.clear();
            self.gait = Gait::default();
        }
    }
    pub fn turn(&mut self, step: u8, time: f32) {
        (self.step, self.since) = (step, time);
    }
    /// One moment on foot.
    pub fn walk(&mut self, dt: f32, pace: f32) {
        let Some(&to) = self.way.first() else {
            self.speed = 0.0;
            self.still += dt;
            self.yaw = turned(self.yaw, self.face, 4.5 * dt);
            return;
        };
        self.still = 0.0;
        let gone = to - self.p;
        let left = gone.length();
        let want = if self.way.len() == 1 { pace.min(0.5 + left * 2.2) } else { pace };
        self.speed += (want - self.speed).clamp(-7.0 * dt, 4.0 * dt);
        if left > 0.02 {
            self.p += gone / left * (self.speed * dt).min(left);
            self.yaw = turned(self.yaw, gone.x.atan2(gone.y), 7.0 * dt);
        }
        if left < 0.1 {
            self.way.remove(0);
        }
    }
    /// Out of the way of whatever drives there.
    pub fn dodge(&mut self, c: &Scene, dt: f32) {
        for (p, r) in c.army.iter().filter(|a| a.1 > 0.7) {
            let off = self.p - *p;
            if off.length() < r + 0.7 {
                self.p += off.normalize_or(Vec2::X) * dt * 2.6;
                self.gait.glide(self.p.x, self.p.y, c.time);
            }
        }
    }
}

/// The fuel lorry on its way along the stands.
struct Van {
    at: f32,
    speed: f32,
    drive: Drive,
    /// The aircraft it is for, and which it did last.
    goal: Option<Craft>,
    last: u32,
    /// Seconds it has stood there with the crew out.
    pump: f32,
    /// Where along its lane it is wanted.
    stop: f32,
}

struct Post {
    house: House,
    men: Vec<Man>,
    van: Option<Van>,
    /// Where they sit when there is nothing to do.
    fire: Option<Vec2>,
    fear: f32,
    /// How far the flag is down, metres.
    low: f32,
    /// Making something for so long, or not (below zero).
    busy: f32,
    seen: f32,
}

#[derive(Default)]
pub struct Crew {
    map: String,
    heard: f32,
    posts: Vec<Post>,
}

/// Where a nation's barracks has room inside its plot: the door they come
/// from, where four of them drill, and where the one stands who counts.
const DRILL: [([f32; 2], [[f32; 2]; 4], [f32; 2]); 6] = [
    ([2.3, 0.2], [[1.9, 0.7], [3.1, 0.7], [1.9, 1.9], [3.1, 1.9]], [3.7, 1.3]),
    ([0.0, 0.9], [[-1.7, 1.5], [-0.4, 1.5], [-1.7, 2.8], [-0.4, 2.8]], [0.8, 2.2]),
    ([0.0, 0.3], [[-0.9, 1.4], [0.5, 1.4], [-0.9, 2.7], [0.5, 2.7]], [1.9, 2.1]),
    ([1.0, 0.0], [[-0.6, 1.0], [0.7, 1.0], [-0.6, 2.3], [0.7, 2.3]], [2.1, 1.7]),
    ([0.0, -0.5], [[-2.3, 0.1], [-1.2, 0.1], [-0.1, 0.1], [1.0, 0.1]], [2.2, 0.2]),
    ([0.0, -1.2], [[-1.3, -0.3], [1.2, -0.3], [-1.3, 1.7], [1.1, 1.6]], [0.0, -0.5]),
];
/// In a works' yard: where the bench is, where a vehicle wants seeing to and
/// which way that is.
const YARD: [([f32; 2], [f32; 3]); 6] = [
    ([-0.25, 3.1], [-3.3, 3.4, -FRAC_PI_2]),
    ([-0.6, 3.3], [-3.4, 2.75, PI]),
    ([0.4, 4.6], [5.5, 3.6, -FRAC_PI_2]),
    ([1.15, 3.5], [4.85, 3.6, -FRAC_PI_2]),
    ([-0.8, 3.0], [2.75, 3.4, -FRAC_PI_2]),
    ([-0.4, 2.3], [-1.75, -1.3, -FRAC_PI_2]),
];
/// The fuel lorry's lane past the stands: from, to.
const LANE: [[[f32; 2]; 2]; 6] = [
    [[6.7, -11.0], [6.7, 14.5]],
    [[-8.6, 2.5], [8.4, 2.5]],
    [[-12.0, 2.85], [12.0, 2.85]],
    [[7.2, -12.0], [7.2, 16.0]],
    [[5.8, -8.5], [5.8, 13.6]],
    [[0.0, 0.0], [0.0, 1.0]],
];

/// The front door of each headquarters, inside its plot.
const PORCH: [[f32; 2]; 6] = [[0.0, 1.7], [-0.6, 1.0], [0.0, 3.8], [0.0, 3.1], [0.0, 3.5], [-0.8, -0.5]];
/// Where the brazier stands at those that have one.
const HEARTH: [Option<[f32; 2]>; 6] = [None, None, None, Some([-3.7, 3.4]), None, Some([-0.2, 1.9])];

/// Where someone is wanted (x, z in the plot), facing which way, at what, how fast he goes there.
type Duty = ([f32; 2], f32, Act, Hold, f32);

/// To and fro over `n` places, one to each `span` seconds.
fn shuttle(t: f32, span: f32, n: usize) -> usize {
    let k = (t / span).max(0.0) as usize % (n * 2 - 2);
    k.min(n * 2 - 2 - k)
}

/// What the five at a headquarters do. Americans check whoever comes in at the
/// gate and see to a truck, coffee in hand; the British keep a garden, a sentry
/// on his beat and tea; the Chinese exercise in a row; Russians sit at the
/// brazier while one sweeps; Koreans sweep in line past the guard; at Ashfall
/// they sit on the ground round a fire with one on the lookout.
#[rustfmt::skip]
fn court(n: usize, i: usize, t: f32) -> Duty {
    let now = |span: f32, share: f32| (t / span + 0.37 * i as f32).fract() < share;
    match (n, i) {
        (0, 0) => if now(38.0, 0.45) { ([0.15, 4.75], 0.0, Act::Tally, Hold::Board, 1.2) } else { ([0.15, 4.75], 0.0, Act::Idle, Hold::None, 1.2) },
        (0, 1) => ([2.6, 4.7], if now(21.0, 0.5) { 0.0 } else { -0.7 }, Act::Idle, Hold::None, 1.2),
        (0, 2) => ([-2.3, 4.5], PI, if now(17.0, 0.75) { Act::Mend } else { Act::Idle }, Hold::None, 1.2),
        (0, 3) => ([1.3, 3.0], FRAC_PI_2, Act::Talk, Hold::Mug, 1.2),
        (0, _) => ([2.35, 3.0], -FRAC_PI_2, Act::Talk, Hold::None, 1.2),
        (1, 0) => { let k = shuttle(t, 9.0, 2); ([if k == 0 { -1.1 } else { -5.0 }, 4.65], 0.0, Act::Wait, Hold::None, 0.95) }
        (1, 1) => { let k = shuttle(t, 14.0, 3); ([[-4.4, -3.5, -2.6][k], [3.9, 3.5, 3.1][k]], PI, Act::Rake, Hold::Rake, 0.8) }
        (1, 2) => ([-4.3, 1.6], FRAC_PI_2, Act::Talk, Hold::Mug, 1.2),
        (1, 3) => ([-3.25, 1.6], -FRAC_PI_2, if now(23.0, 0.5) { Act::Talk } else { Act::Idle }, Hold::Mug, 1.2),
        (1, _) => ([0.05, 2.9], 1.25, if now(19.0, 0.7) { Act::Mend } else { Act::Idle }, Hold::None, 1.2),
        (2, 4) => ([0.0, 5.55], PI, if now(24.0, 0.6) { Act::Talk } else { Act::Tally }, Hold::Board, 1.2),
        (2, _) => ([-2.25 + 1.5 * i as f32, 4.35], 0.0, match (t / 11.0) as u32 % 7 { 0..=3 => Act::Drill, 4 => Act::Idle, 5 => Act::Salute, _ => Act::Wait }, Hold::None, 1.4),
        (3, 0) | (3, 1) => ([if i == 0 { -1.0 } else { 1.0 }, 3.3], 0.0, Act::Wait, Hold::None, 1.2),
        (3, 4) => { let k = shuttle(t, 12.0, 4); ([2.6 + 0.85 * k as f32, 3.6], FRAC_PI_2, Act::Rake, Hold::Rake, 0.9) }
        (4, 3) | (4, 4) => ([2.95, if i == 3 { 3.7 } else { 5.1 }], 0.0, if (t / 13.0) as u32 % 5 == 4 { Act::Salute } else { Act::Wait }, Hold::None, 1.2),
        (4, _) => { let k = shuttle(t, 10.0, 4); ([-3.3 + 1.15 * k as f32, 3.95 + 0.62 * i as f32], FRAC_PI_2, Act::Rake, Hold::Rake, 0.9) }
        (5, 3) => ([0.9, 4.75], if now(27.0, 0.5) { 0.0 } else { 0.8 }, if now(31.0, 0.3) { Act::Point } else { Act::Idle }, Hold::None, 1.2),
        (5, 4) => ([0.95, 0.5], FRAC_PI_2, if now(18.0, 0.75) { Act::Mend } else { Act::Idle }, Hold::None, 1.2),
        // At the brazier.
        _ => {
            let seat = if n == 3 && i == 2 { 0.5 } else { i as f32 + 0.5 };
            let (a, [x, z]) = (seat * FRAC_PI_2, HEARTH[n].unwrap_or_default());
            let act = if now(47.0, 0.55) { Act::Warm(SEAT) } else { Act::Eat(SEAT) };
            ([x + 1.08 * a.sin(), z + 1.08 * a.cos()], a + PI, act, if matches!(act, Act::Eat(_)) { Hold::Mug } else { Hold::None }, 1.2)
        }
    }
}

/// What four of them do on an airfield without aircraft: metres along the
/// lane, metres in from it, which way they face from its line. The Americans
/// walk it abreast and pick up whatever lies there, the British have tea, the
/// Chinese exercise and run, the Russians see to the lorry, the Koreans sweep.
#[rustfmt::skip]
fn apron(n: usize, i: usize, t: f32, len: f32) -> Duty {
    let row = i as f32;
    let steps = ((len - 6.0) / 3.0).max(2.0) as usize;
    let (k, on) = (shuttle(t, 8.0, steps), (t / 8.0) as usize % (steps * 2 - 2) < steps - 1);
    let ahead = if on { 0.0 } else { PI };
    match (n, i) {
        (0, _) => ([4.8 + 3.0 * k as f32, 1.35 * row - 0.7], ahead, if (t / 8.0) as usize % 4 == i { Act::Tend } else { Act::Idle }, Hold::None, 0.95),
        (4, _) => ([4.8 + 3.0 * k as f32, 1.35 * row - 0.7], ahead, Act::Rake, Hold::Rake, 0.8),
        (2, _) => {
            let lap = t % 74.0;
            if lap < 30.0 { return ([len * 0.5 + 1.5 * (row - 1.5), 1.3], FRAC_PI_2, Act::Drill, Hold::None, 1.6); }
            let run = ((lap - 30.0) * 2.4 - 1.5 * row).max(0.0) % ((len - 6.0) * 2.0);
            ([4.8 + run.min((len - 6.0) * 2.0 - run), 0.4], FRAC_PI_2, Act::Idle, Hold::None, 2.8)
        }
        (_, 0) => ([5.2, 0.9], 0.0, Act::Talk, Hold::Mug, 1.2),
        (_, 1) => ([6.25, 0.9], PI, if (t / 21.0).fract() < 0.6 { Act::Idle } else { Act::Talk }, Hold::Mug, 1.2),
        (3, 2) => ([1.2, 1.35], -FRAC_PI_2, Act::Mend, Hold::None, 1.2),
        (_, 2) => ([[7.0f32, 11.0, 15.0][shuttle(t, 25.0, 3)].min(len), 2.3], FRAC_PI_2, Act::Tally, Hold::Board, 1.2),
        _ => ([(8.0 + 1.5 * shuttle(t, 11.0, 6) as f32).min(len), 0.0], ahead, Act::Rake, Hold::Rake, 0.8),
    }
}

impl Post {
    fn new(h: &House, c: &Scene, plan: &Plan, sites: &[Site]) -> Post {
        let n = h.id.wrapping_mul(8);
        let count = match h.role {
            Role::Hq | Role::Barracks => 5,
            Role::Factory | Role::Airfield => 4,
            Role::Gun => 3,
            Role::Other => 0,
        };
        let men = (0..count).map(|k| Man::new(h.at, h.yaw, n + k)).collect();
        let fire = match h.role {
            Role::Barracks => sitting(h, c, plan, sites),
            Role::Hq => HEARTH[h.built].map(|p| h.spot(p[0], p[1])),
            _ => None,
        };
        let van = (h.role == Role::Airfield && h.built < 5).then(|| Van { at: 0.0, speed: 0.0, drive: Drive { load: true, ..Drive::default() }, goal: None, last: 0, pump: 0.0, stop: 1.5 });
        Post { house: *h, men, van, fire, fear: 0.0, low: 0.0, busy: if h.busy { 99.0 } else { -99.0 }, seen: c.time }
    }

    /// Whoever looks this way for the first time finds them hard at it.
    fn settle(&mut self, c: &Scene, craft: &[Craft]) {
        for _ in 0..4 {
            self.work(c, &[], craft, 0.05);
            if let Some(v) = self.van.as_mut().filter(|v| v.pump == 0.0) {
                (v.at, v.speed) = (v.stop, 0.0);
                v.pump = if v.goal.is_some() { 3.0 + 18.0 * hash(self.house.id, 21) } else { 0.0 };
            }
            for m in self.men.iter_mut().filter(|m| !m.inside) {
                if let Some(to) = m.way.last().copied() {
                    (m.p, m.yaw, m.speed, m.still) = (to, m.face, 0.0, 2.0);
                    m.way.clear();
                }
            }
        }
    }

    /// The door they come out of and run back to.
    fn door(&self) -> (Vec2, f32) {
        let h = &self.house;
        match h.role {
            Role::Barracks => {
                let d = DRILL[h.built].0;
                (h.spot(d[0], d[1]), h.yaw)
            }
            Role::Factory => h.door.map_or((h.at, h.yaw), |d| (h.spot(d[0] - d[3] * 0.3, d[2]), h.yaw)),
            Role::Hq => (h.spot(PORCH[h.built][0], PORCH[h.built][1]), h.yaw),
            _ => (h.at, h.yaw),
        }
    }

    fn work(&mut self, c: &Scene, bangs: &[Vec2], craft: &[Craft], dt: f32) {
        let h = self.house;
        self.busy = if h.busy { self.busy.max(0.0) + dt } else { self.busy.min(0.0) - dt };
        self.fear = if bangs.iter().any(|b| b.distance(h.at) < EARSHOT) { QUIET } else { (self.fear - dt).max(0.0) };
        let (door, front) = self.door();
        if self.fear > 0.0 {
            let gun = h.role == Role::Gun;
            for m in self.men.iter_mut().filter(|m| !m.inside) {
                m.hold = Hold::None;
                m.act = Act::Idle;
                if gun || h.role == Role::Airfield {
                    m.way.clear();
                } else {
                    m.send(door, front);
                    m.inside = m.there();
                }
                m.walk(dt, 4.4);
            }
            if let Some(v) = &mut self.van {
                v.speed = 0.0;
            }
            self.low = (self.low - dt * 0.5).max(0.0);
            return;
        }
        match h.role {
            Role::Hq => self.court(c, door, front, dt),
            Role::Barracks => self.barracks(c, door, front, dt),
            Role::Factory => self.factory(c, door, front, dt),
            Role::Airfield => self.airfield(c, craft, dt),
            Role::Gun => self.gun(c, dt),
            Role::Other => {}
        }
    }

    fn court(&mut self, c: &Scene, door: Vec2, front: f32, dt: f32) {
        let h = self.house;
        let t = c.time + 41.0 * hash(h.id, 3);
        for (i, m) in self.men.iter_mut().enumerate() {
            m.out(door, front);
            // Nobody quite in step with the next.
            let ([x, z], face, act, hold, pace) = court(h.built, i, t + if act_together(h.built, i) { 0.35 * hash(m.n, 6) } else { 7.0 * hash(m.n, 6) });
            m.send(h.spot(x, z), h.yaw + face);
            (m.act, m.hold) = (if m.there() { act } else { Act::Idle }, if m.there() || hold == Hold::Rake { hold } else { Hold::None });
            m.walk(dt, pace);
        }
    }

    /// While it trains: four at their exercises, one who counts. Otherwise the
    /// flag every few minutes, and a seat by the fire.
    fn barracks(&mut self, c: &Scene, door: Vec2, front: f32, dt: f32) {
        let h = self.house;
        let (_, places, lead) = DRILL[h.built];
        let drill = self.busy > 1.0 || self.busy < 0.0 && self.busy > -6.0;
        let round = (c.time + h.id as f32 * 37.0).rem_euclid(230.0);
        let flag = !drill && h.hoist.is_some() && round < 58.0;
        let (mut drop, mut low) = (0.0f32, self.low);
        if let Some([_, _, high]) = h.hoist.filter(|_| flag || low > 0.0) {
            // Down with the one that flew all night, up with a clean one.
            let k = ((round - 10.0) / 12.0).clamp(0.0, 1.0) - ((round - 29.0) / 17.0).clamp(0.0, 1.0);
            drop = if flag { k * high * 0.62 } else { 0.0 };
            low += (drop - low).clamp(-dt * 0.6, dt * 0.6);
        }
        let hauls = (drop - self.low).abs() > 0.01;
        self.low = low;
        let mess = self.fire;
        for (i, m) in self.men.iter_mut().enumerate() {
            m.out(door, front);
            let mut hide = false;
            if drill {
                let [x, z] = if i < 4 { places[i] } else { lead };
                let to = h.spot(x, z);
                let mid = h.spot(lead[0], lead[1]);
                let four = places.iter().fold(Vec2::ZERO, |a, p| a + h.spot(p[0], p[1]) * 0.25);
                m.send(to, if i < 4 { toward(four, mid) } else { toward(mid, four) });
                m.act = if i == 4 { if (c.time * 0.11).fract() < 0.6 { Act::Tally } else { Act::Talk } } else if m.still > 0.4 { Act::Drill } else { Act::Idle };
                m.hold = if i == 4 { Hold::Board } else { Hold::None };
            } else if flag && i < 3 {
                let [x, z, _] = h.hoist.unwrap_or_default();
                let pole = h.spot(x, z);
                // Out on the side where the plot ends.
                let out = if x.abs() / h.half.x > z.abs() / h.half.y { Vec2::new(x.signum(), 0.0) } else { Vec2::new(0.0, z.signum()) };
                let side = Vec2::new(-out.y, out.x);
                let q = |a: f32, b: f32| { let l = Vec2::new(x, z) + side * a + out * b; h.spot(l.x, l.y) };
                let to = [q(-0.34, 0.0), q(-0.5, 1.7), q(0.6, 1.75)][i];
                m.hold = Hold::None;
                if round > 49.0 {
                    m.act = Act::Idle;
                    m.send(door, front);
                    hide = true;
                } else {
                    m.send(to, toward(to, pole));
                    m.act = if !m.there() || round < 8.5 { Act::Idle } else if i == 0 { Act::Haul(hauls) } else if hauls { Act::Salute } else { Act::Idle };
                }
            } else if let Some(fire) = mess.filter(|_| i < if c.lit > 0.0 { 4 } else { 2 }) {
                // Each comes and goes in his own time.
                let own = (c.time / (90.0 + 23.0 * i as f32) + hash(m.n, 4)).fract();
                if own < 0.72 {
                    let a = h.yaw + (i as f32 + 0.5) * FRAC_PI_2 + 0.25 * (hash(m.n, 5) - 0.5);
                    let seat = fire + ahead(a) * 1.08;
                    let gone = corner(&h, m.p, seat);
                    if m.there() && m.p.distance(seat) > 0.15 {
                        m.way = gone;
                    }
                    m.face = a + PI;
                    m.act = if !m.there() { Act::Idle } else if hash(m.n, (c.time / 31.0) as u32) < if c.lit > 0.0 { 0.65 } else { 0.2 } { Act::Warm(SEAT) } else { Act::Eat(SEAT) };
                    m.hold = if matches!(m.act, Act::Eat(_)) { Hold::Mug } else { Hold::None };
                } else {
                    if m.there() && m.p.distance(door) > 0.15 {
                        m.way = corner(&h, m.p, door);
                    }
                    (m.act, m.hold, hide) = (Act::Idle, Hold::None, true);
                }
            } else if i >= 3 {
                // One on guard, one at the chores.
                let [x, z] = if i == 4 { lead } else { places[(c.time / 33.0 + hash(m.n, 8) * 4.0) as usize % 4] };
                m.send(h.spot(x, z), h.yaw + if i == 4 { 0.0 } else { 2.4 });
                let chore = [(Act::Mend, Hold::None), (Act::Rake, Hold::Rake), (Act::Tally, Hold::Board), (Act::Rake, Hold::Rake), (Act::Rake, Hold::Rake), (Act::Tend, Hold::None)][h.nation.min(5)];
                (m.act, m.hold) = if !m.there() { (Act::Idle, Hold::None) } else if i == 4 { (Act::Wait, Hold::None) } else { chore };
            } else {
                m.send(door, front);
                (m.act, m.hold, hide) = (Act::Idle, Hold::None, true);
            }
            m.walk(dt, if drill { 2.0 } else { m.pace });
            m.inside = hide && m.there() && m.p.distance(door) < 0.2;
        }
    }

    /// While something is on the line: a welder, someone with a spanner, one
    /// who ticks things off at the door, and one with wands who sees them out.
    fn factory(&mut self, c: &Scene, door: Vec2, front: f32, dt: f32) {
        let h = self.house;
        let ([bx, bz], [mx, mz, my]) = YARD[h.built];
        let [dx, _, dz, wide, _] = h.door.unwrap_or([0.0, 0.0, 0.0, 2.0, 2.0]);
        let busy = self.busy > 0.5 || self.busy < 0.0 && self.busy > -9.0;
        let exit = h.spot(dx, h.half.y + 1.5);
        for (i, m) in self.men.iter_mut().enumerate() {
            if !busy && matches!(i, 1 | 2) {
                // At rest one tidies the yard and one sees to the vehicle there.
                let at = shuttle(c.time + 9.0 * hash(m.n, 7), 13.0, 3) as f32;
                m.out(door, front);
                m.send(if i == 1 { h.spot(mx, mz) } else { h.spot(bx - 0.75, bz).lerp(h.spot(dx, h.half.y + 0.6), at * 0.5) }, h.yaw + if i == 1 { my } else { 0.5 });
                (m.act, m.hold) = match (i, m.there()) {
                    (1, true) => (if (c.time / 21.0 + hash(m.n, 3)).fract() < 0.6 { Act::Mend } else { Act::Idle }, Hold::None),
                    (2, true) => (Act::Rake, Hold::Rake),
                    _ => (Act::Idle, if i == 2 { Hold::Rake } else { Hold::None }),
                };
                m.walk(dt, 1.0);
                continue;
            }
            if m.inside && (!busy || self.busy < 1.0 + i as f32 * 1.7 && self.busy > 0.0) {
                continue;
            }
            m.out(door, front);
            if !busy {
                m.send(door, front);
                (m.act, m.hold) = (Act::Idle, Hold::None);
                m.walk(dt, m.pace);
                m.inside = m.there();
                continue;
            }
            match i {
                0 => {
                    let to = h.spot(bx + 0.62, bz);
                    m.send(to, h.yaw - FRAC_PI_2);
                    // Stands back now and then to look at the seam.
                    let rest = (c.time / 26.0 + hash(m.n, 3)).fract() > 0.8;
                    m.act = if m.still > 0.3 && !rest { Act::Weld } else { Act::Idle };
                    m.hold = if m.act == Act::Weld { Hold::Torch } else { Hold::None };
                }
                1 => {
                    m.send(h.spot(mx, mz), h.yaw + my);
                    (m.act, m.hold) = (if m.there() { Act::Mend } else { Act::Idle }, Hold::None);
                }
                2 => {
                    // To the stores and back with a box.
                    let a = h.spot(dx - wide * 0.5 - 0.5, dz + 0.55);
                    let b = h.spot(bx - 0.75, bz + 0.5);
                    if m.there() && m.still > 0.2 {
                        let wait = 2.5 + 4.0 * hash(m.n, m.since as u32);
                        match m.step {
                            0 if c.time - m.since > wait => { m.hold = Hold::Box; m.turn(1, c.time); }
                            1 if m.p.distance(b) < 0.3 => { m.hold = Hold::None; m.turn(2, c.time); }
                            2 if c.time - m.since > wait => m.turn(3, c.time),
                            3 if m.p.distance(a) < 0.3 => m.turn(0, c.time),
                            _ => {}
                        }
                    }
                    let to = if matches!(m.step, 1 | 2) { b } else { a };
                    m.send(to, h.yaw + if matches!(m.step, 1 | 2) { PI * 0.8 } else { 2.6 });
                    m.act = if m.hold == Hold::Box { Act::Carry } else if m.there() { Act::Mend } else { Act::Idle };
                }
                _ => {
                    let to = h.spot(dx - wide * 0.5 - 1.1, h.half.y + 0.7);
                    let tank = c.army.iter().filter(|a| a.1 > 0.7).map(|a| (a.0, a.0.distance(exit))).filter(|a| a.1 < 6.5).min_by(|a, b| a.1.total_cmp(&b.1));
                    m.hold = Hold::Wands;
                    match tank {
                        Some((at, d)) => {
                            m.send(to, toward(to, at));
                            m.act = if m.there() { if d > 5.0 { Act::Halt } else { Act::Beckon } } else { Act::Idle };
                        }
                        None => {
                            m.send(to, toward(to, h.spot(dx, dz)));
                            m.act = Act::Wait;
                        }
                    }
                }
            }
            let pace = if m.hold == Hold::Box { 1.15 } else { m.pace };
            m.walk(dt, pace);
        }
    }

    /// One carries the rounds from the wall of the pit to the breech, one
    /// serves the gun, one watches the range.
    fn gun(&mut self, c: &Scene, dt: f32) {
        let h = self.house;
        let hot = h.fired < 25.0;
        let at = |a: f32, r: f32| h.at + ahead(h.aim + PI + a) * r;
        for (i, m) in self.men.iter_mut().enumerate() {
            let s = if i == 0 { 1.0 } else { -1.0 };
            if m.inside {
                m.out(at(0.8 * s, 2.3), h.aim);
            }
            if i < 2 {
                let (pile, breech) = (at(0.95 * s, 2.35), at(0.42 * s, 1.5));
                if m.there() && m.still > 0.15 {
                    let wait = if hot { 0.8 } else { 5.0 + 9.0 * hash(m.n, m.since as u32) };
                    match m.step {
                        0 if c.time - m.since > wait => { m.hold = Hold::Shell; m.turn(1, c.time); }
                        1 if m.p.distance(breech) < 0.3 => { m.hold = Hold::None; m.turn(2, c.time); }
                        2 if c.time - m.since > wait * 0.7 => m.turn(3, c.time),
                        3 if m.p.distance(pile) < 0.3 => m.turn(0, c.time),
                        _ => {}
                    }
                }
                let go = matches!(m.step, 1 | 2);
                let to = if go { breech } else { pile };
                if to.distance(m.p) > 0.3 || !m.there() {
                    m.way = vec![to];
                }
                m.face = if go { h.aim - 0.4 * s } else { h.aim + PI + 0.95 * s };
                m.act = if m.hold == Hold::Shell { Act::Carry } else if m.step == 2 || m.step == 0 && !hot { Act::Mend } else { Act::Idle };
                m.walk(dt, if hot { 2.3 } else { 1.1 });
            } else {
                let to = at(-1.75, 2.2);
                if to.distance(m.p) > 0.5 {
                    m.way = vec![to];
                }
                m.face = h.aim;
                m.act = if h.fired < 6.0 { Act::Point } else { Act::Tally };
                m.hold = if m.act == Act::Tally { Hold::Board } else { Hold::None };
                m.walk(dt, m.pace);
            }
        }
    }

    /// The lorry goes from stand to stand; two get out and fill what stands there.
    fn airfield(&mut self, c: &Scene, craft: &[Craft], dt: f32) {
        let h = self.house;
        let Some(v) = &mut self.van else { return };
        let [a, b] = LANE[h.built].map(|p| h.spot(p[0], p[1]));
        let len = a.distance(b);
        let dir = (b - a) / len;
        let mine: Vec<&Craft> = craft.iter().filter(|k| { let l = h.local(k.at); l.x.abs() < h.half.x && l.y.abs() < h.half.y }).collect();
        // Gone, or somewhere else: nothing to fill.
        if v.goal.is_some_and(|g| !mine.iter().any(|k| k.id == g.id && k.at.distance(g.at) < 0.3)) {
            v.goal = None;
        }
        let home = self.men.iter().take(2).all(|m| m.inside);
        if v.goal.is_none() && home {
            v.pump = 0.0;
            v.goal = mine.iter().filter(|k| k.id > v.last).min_by_key(|k| k.id).or_else(|| mine.iter().min_by_key(|k| k.id)).map(|k| **k);
            if let Some(g) = v.goal {
                v.last = g.id;
            }
        }
        let tail = v.goal.map(|g| {
            let fwd = ahead(g.yaw);
            let lane = a + dir * (g.at - a).dot(dir);
            let along = fwd.dot(dir).abs() > 0.7;
            // Where the lane runs behind the row he comes in along its side, else from the wing.
            let side = if along { (lane - g.at).normalize_or(Vec2::X) } else { -dir };
            (g.at - fwd * g.half * 0.42 + side * 0.62, side, g)
        });
        let stop = tail.map_or(1.5, |t| (t.0 + t.1 * 1.6 - a).dot(dir) + if t.1.dot(dir).abs() > 0.7 { 0.4 } else { 2.2 }).clamp(0.0, len);
        v.stop = stop;
        let gap = stop - v.at;
        let right = Vec2::new(-dir.y, dir.x);
        let inward = right * if (h.at - a).dot(right) < 0.0 { -1.0 } else { 1.0 };
        if mine.is_empty() && gap.abs() < 0.4 {
            (v.speed, v.pump) = (0.0, 0.0);
            let t = c.time + 53.0 * hash(h.id, 3);
            for (i, m) in self.men.iter_mut().enumerate() {
                let ([s, off], face, act, hold, pace) = apron(h.built, i, t, len);
                let to = a + dir * s + inward * off;
                m.out(a + dir * 3.4 + inward * 1.3, toward(a, b));
                // A quarter turn is towards the middle of the field.
                let line = dir * face.cos() + inward * face.sin();
                m.send(to, line.x.atan2(line.y));
                (m.act, m.hold) = (if m.there() { act } else { Act::Idle }, if m.there() || hold == Hold::Rake { hold } else { Hold::None });
                m.walk(dt, pace);
            }
            return;
        }
        let shut = { let q = a + dir * (v.at + gap.signum() * 3.6); c.army.iter().any(|k| k.0.distance(q) < k.1 + 1.2) };
        let want = if !home || shut { 0.0 } else { gap.signum() * (gap.abs() * 0.7).clamp(0.0, 3.2) * if gap < 0.0 { 0.55 } else { 1.0 } };
        let was = v.speed;
        v.speed += (want - v.speed).clamp(-2.6 * dt, 1.4 * dt);
        v.at += v.speed * dt;
        v.drive.run += v.speed * dt;
        v.drive.dip += (-(v.speed - was) / dt.max(1e-3) * 0.012 - v.drive.dip) * (dt * 4.0).min(1.0);
        let here = v.speed.abs() < 0.05 && gap.abs() < 0.35;
        let spot = a + dir * v.at;
        let to_craft = tail.map_or(right, |t| t.0 - spot);
        let side = right * if to_craft.dot(right) < 0.0 { -1.0 } else { 1.0 };
        let cab = spot + dir * 1.5 + side * 1.45;
        v.pump = if here && tail.is_some() { v.pump + dt } else { v.pump };
        let done = v.pump > 34.0 || tail.is_none();
        if done && v.pump > 34.0 && home {
            (v.goal, v.pump) = (None, 0.0);
            return;
        }
        for (i, m) in self.men.iter_mut().enumerate() {
            if i == 2 {
                // One with wands past the last stand, for whoever comes in.
                let to = b + dir * 1.0;
                m.out(to, toward(b, a));
                let near = c.army.iter().any(|k| k.1 > 1.5 && k.0.distance(to) < 7.0);
                m.send(to, toward(b, a));
                (m.act, m.hold) = (if near && m.there() { Act::Beckon } else { Act::Wait }, Hold::Wands);
                m.walk(dt, m.pace);
                continue;
            }
            if done || !here || i > 2 {
                if !m.inside {
                    m.send(cab, toward(cab, spot));
                    (m.act, m.hold) = (Act::Idle, Hold::None);
                    m.walk(dt, m.pace);
                    m.inside = m.there();
                }
                continue;
            }
            if v.pump < 0.8 + i as f32 * 1.4 {
                continue;
            }
            m.out(cab, toward(spot, cab));
            let Some((belly, out, g)) = tail else { continue };
            if i == 0 {
                let to = belly + out * 0.5;
                m.send(to, toward(to, belly));
                m.hold = Hold::Nozzle;
                m.act = if m.there() { Act::Fuel((g.top * 0.42).clamp(0.95, 1.6)) } else { Act::Idle };
            } else {
                let to = spot - dir * 1.0 + side * 1.5;
                m.send(to, toward(to, g.at));
                m.act = if (c.time * 0.07 + hash(m.n, 2)).fract() < 0.6 { Act::Tally } else { Act::Idle };
                m.hold = Hold::Board;
            }
            m.walk(dt, m.pace);
        }
    }
}

const SEAT: f32 = 0.4;

/// Those who move as one, a beat apart at most.
fn act_together(n: usize, i: usize) -> bool {
    matches!((n, i), (2, 0..=3) | (4, _))
}

/// Round the corner of a building where the straight way leads through it.
fn corner(h: &House, a: Vec2, b: Vec2) -> Vec<Vec2> {
    round(h.at, h.yaw, h.half, true, a, b)
}

/// The same for any walls; `open`: the front of the plot is free to cross.
pub fn round(at: Vec2, yaw: f32, half: Vec2, open: bool, a: Vec2, b: Vec2) -> Vec<Vec2> {
    let (s, c) = yaw.sin_cos();
    let local = |p: Vec2| { let d = p - at; Vec2::new(d.x * c - d.y * s, d.x * s + d.y * c) };
    let (p, q) = (local(a), local(b));
    let (x, z) = (half.x + 0.8, half.y + 0.8);
    let through = |u: Vec2, v: Vec2| (1..12).any(|i| { let m = u.lerp(v, i as f32 / 12.0); m.x.abs() < half.x + 0.3 && m.y.abs() < half.y + 0.3 && !(open && m.y > 0.0 && m.x.abs() < half.x * 0.9) });
    if !through(p, q) {
        return vec![b];
    }
    let turns = [Vec2::new(x, z), Vec2::new(-x, z), Vec2::new(-x, -z), Vec2::new(x, -z)];
    let far = |v: &[Vec2]| v.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>();
    let mut best: Option<Vec<Vec2>> = None;
    for i in 0..4 {
        for j in 0..4 {
            let mut v = vec![p, turns[i], q];
            if (i + 1) % 4 == j || (j + 1) % 4 == i {
                v.insert(2, turns[j]);
            } else if i != j {
                continue;
            }
            if v[1..].windows(2).all(|w| !through(w[0], w[1])) && best.as_ref().is_none_or(|b| far(&v) < far(b)) {
                best = Some(v);
            }
        }
    }
    best.map_or(vec![b], |v| v[1..].iter().map(|l| at + Vec2::new(l.x * c + l.y * s, l.y * c - l.x * s)).collect())
}

/// Room for a fire and four seats at the side or the back of a barracks.
fn sitting(h: &House, c: &Scene, plan: &Plan, sites: &[Site]) -> Option<Vec2> {
    let kit: Vec<Vec2> = plan.kit(h.at.x, h.at.y, 14.0).map(|(_, m)| Vec2::new(m.w_axis.x, m.w_axis.z)).collect();
    let ways: Vec<Vec2> = plan.staffed().filter(|b| b.0 == h.owner).flat_map(|b| b.2.flat_map(|w| w.iter().map(|p| Vec2::from(*p))).collect::<Vec<_>>()).collect();
    let (x, z) = (h.half.x + 1.75, h.half.y + 1.75);
    [(-1.0, -0.5), (1.0, -0.5), (-1.0, 0.1), (1.0, 0.1), (0.4, -1.0), (-0.4, -1.0)]
        .into_iter()
        .map(|(u, v): (f32, f32)| h.spot(if u.abs() == 1.0 { u * x } else { u * h.half.x }, if v == -1.0 { -z } else { v * h.half.y }))
        .find(|p| {
            let y = (c.ground)(p.x, p.y);
            let even = (0..8).all(|k| { let q = *p + ahead(k as f32 * 0.785) * 1.4; ((c.ground)(q.x, q.y) - y).abs() < 0.25 && c.w.above(q.x, q.y) > 0.4 && !sites.iter().any(|s| s.inside(q.x, q.y, 0.2) > 0.0) });
            even && kit.iter().all(|k| k.distance(*p) > 2.6) && ways.windows(2).all(|w| w[0].distance(w[1]) > 8.0 || { let d = w[1] - w[0]; let t = ((*p - w[0]).dot(d) / d.length_squared().max(1e-4)).clamp(0.0, 1.0); p.distance(w[0] + d * t) > 3.6 })
        })
}

impl Crew {
    pub fn begin(&mut self, id: &str) {
        if self.map != id {
            *self = Crew { map: id.to_owned(), ..Crew::default() };
        }
    }

    /// `houses`: all in sight and near enough to see anybody there.
    pub fn work(&mut self, c: &Scene, plan: &Plan, houses: &[House], craft: &[Craft]) {
        let bangs: Vec<Vec2> = c.shots.iter().filter(|s| s.2 > self.heard).map(|s| Vec2::new(s.0, s.1)).collect();
        self.heard = c.time;
        for h in houses.iter().filter(|h| h.role != Role::Other) {
            match self.posts.iter_mut().find(|p| p.house.id == h.id) {
                Some(p) => (p.house, p.seen) = (*h, c.time),
                None => {
                    let sites: Vec<Site> = plan.staffed().filter(|b| b.0 == h.owner).flat_map(|b| b.1.iter().copied()).collect();
                    let mut p = Post::new(h, c, plan, &sites);
                    p.settle(c, craft);
                    self.posts.push(p);
                }
            }
        }
        self.posts.retain(|p| c.time - p.seen < 40.0);
        // What was built since stands in the way.
        let built = c.built;
        for p in &mut self.posts {
            p.fire = p.fire.filter(|f| built.iter().all(|b| b.distance(p.house.at) < 0.6 || b.distance(*f) > 3.4));
        }
        if c.dt <= 0.0 {
            return;
        }
        let dt = c.dt.min(0.1);
        for p in self.posts.iter_mut().filter(|p| p.seen >= c.time) {
            p.work(c, &bangs, craft, dt);
            p.men.iter_mut().filter(|m| !m.inside).for_each(|m| m.dodge(c, dt));
        }
    }

    /// How far down the flag of a barracks is.
    pub fn flag(&self, id: u32) -> f32 {
        self.posts.iter().find(|p| p.house.id == id).map_or(0.0, |p| p.low)
    }

    /// Everything of theirs that stands or drives about.
    pub fn pieces(&self, c: &Scene, fx: &mut Fx, night: &mut Night, coat: &dyn Fn(usize) -> [[f32; 4]; 3], out: &mut Vec<Piece>, roll: &mut Vec<Rolling>) {
        for p in self.posts.iter().filter(|p| p.seen >= c.time) {
            let h = &p.house;
            let mut put = |model: &'static str, at: Vec2, yaw: f32, r: f32| {
                let q = Vec3::new(at.x, (c.ground)(at.x, at.y) + 0.02, at.y);
                fx.contact(q, yaw, [r, -r, r], 0.0, 0.4);
                out.push(Piece { model, base: Mat4::from_translation(q) * Mat4::from_rotation_y(yaw), tint: [1.0; 3], moving: 0.0 });
            };
            match h.role {
                Role::Factory => {
                    let [x, z] = YARD[h.built].0;
                    put("kit:bench", h.spot(x, z), h.yaw, 0.5);
                }
                Role::Gun => {
                    for s in [-1.0f32, 1.0] {
                        // Piles stay where they are, on the side away from most targets.
                        let a = h.yaw + PI + 0.95 * s;
                        put("kit:shells", h.at + ahead(a) * 2.75, a, 0.4);
                    }
                }
                _ => {}
            }
            if let Some(f) = p.fire {
                put("kit:brazier", f, h.yaw, 0.35);
                for i in 0..4 {
                    let a = h.yaw + (i as f32 + 0.5) * FRAC_PI_2;
                    put("kit:stool", f + ahead(a) * 1.12, a + 0.3 * i as f32, 0.25);
                }
                if c.lit > 0.0 && p.fear <= 0.0 {
                    let q = Vec3::new(f.x, (c.ground)(f.x, f.y), f.y);
                    fx.alight(q + Vec3::Y * 0.62, 0.17, 0.75, 0.8, 0.12, hash(h.id, 7));
                    night.fire(1 << 44 | u64::from(h.id), q, 0.2, 0.55, c.time);
                }
            }
            if let Some(v) = &p.van {
                let make = motors::of("kit:bowser");
                let [a, b] = LANE[h.built].map(|q| h.spot(q[0], q[1]));
                let dir = (b - a).normalize_or(Vec2::Y);
                let at = a + dir * v.at;
                let q = Vec3::new(at.x, (c.ground)(at.x, at.y) + 0.06, at.y);
                let yaw = dir.x.atan2(dir.y);
                roll.push(Rolling { make, base: Mat4::from_translation(q) * Mat4::from_rotation_y(yaw), drive: v.drive, coat: coat(h.owner), moving: (v.speed.abs() / 3.0).min(1.0), owner: h.owner, rider: None });
                fx.contact(q, yaw, [make.wide * 0.96, -make.half, make.half], 0.0, 0.5);
                // An amber light on the cab as long as anything runs.
                if (c.time * 1.3 + h.id as f32 * 0.31).fract() < 0.32 && (v.goal.is_some() || v.speed != 0.0) {
                    fx.dot(q + Vec3::new(dir.x, 0.0, dir.y) * 1.5 + Vec3::Y * 2.5, [0.9, 0.42, 0.06], 0.42);
                }
                if let (true, Some(m)) = (v.pump > 0.0, p.men.first().filter(|m| !m.inside)) {
                    // The hose: from the reel over the ground to his hand.
                    let s = Vec2::new(-dir.y, dir.x);
                    let s = s * if (m.p - at).dot(s) < 0.0 { -1.0 } else { 1.0 };
                    let from = at - dir * 1.75 + s * 0.8;
                    let hand = m.p + ahead(m.yaw) * 0.34;
                    let mid = from.lerp(hand, 0.5) + (hand - from).perp() * 0.16;
                    let curve = |t: f32| {
                        let g = from * (1.0 - t) * (1.0 - t) + mid * 2.0 * t * (1.0 - t) + hand * t * t;
                        let up = 0.04 + 0.85 * (1.0 - t * 5.0).max(0.0).powi(2) + if m.there() { 1.0 } else { 0.8 } * ((t - 0.78) / 0.22).max(0.0).powi(2);
                        Vec3::new(g.x, (c.ground)(g.x, g.y) + 0.06 + up, g.y)
                    };
                    for i in 0..12 {
                        let (u, w) = (curve(i as f32 / 12.0), curve((i + 1) as f32 / 12.0));
                        let d = w - u;
                        let turn = glam::Quat::from_rotation_arc(Vec3::Z, d.normalize_or(Vec3::Z));
                        out.push(Piece { model: "kit:hose", base: Mat4::from_scale_rotation_translation(Vec3::new(1.0, 1.0, d.length() * 1.06), turn, u), tint: [1.0; 3], moving: 0.3 });
                    }
                }
            }
        }
    }

    /// Everyone out in the open near enough to make out, with what they hold.
    pub fn figures(&mut self, c: &Scene, models: &Models, eye: (Vec2, f32), scale: f32, fx: &mut Fx, night: &mut Night, held: &mut Vec<Piece>) -> Vec<Figure> {
        let mut out = Vec::new();
        for p in self.posts.iter_mut().filter(|p| p.seen >= c.time) {
            let nation = p.house.nation;
            for (i, m) in p.men.iter_mut().enumerate().filter(|(_, m)| !m.inside && m.p.distance(eye.0) < eye.1) {
                let Some(mi) = model(models, nation, i as u32) else { continue };
                let doing = Doing { pinned: p.fear > 0.0 && m.speed == 0.0, ..Doing::stroll(m.n, m.yaw, scale) };
                let show = Show { model: mi, act: m.act, hold: m.hold, go: (m.speed / 1.35).min(1.0) };
                out.extend(figure(models, c, &mut m.gait, m.p, &doing, &show, held));
                if m.act == Act::Weld && m.still > 1.0 {
                    let tip = out.last().and_then(|f| f.pose.as_ref().map(|p| f.base.transform_point3(p.hand[1].transform_point3(Vec3::new(0.0, -0.2, 0.05)))));
                    if let Some(tip) = tip {
                        weld(c, fx, night, tip, m.n);
                    }
                }
            }
        }
        out
    }
}

/// An arc at `p`, on for a bead and off for a breath.
pub fn weld(c: &Scene, fx: &mut Fx, night: &mut Night, p: Vec3, n: u32) {
    let k = crate::scaffold::arc(p, c.time + n as f32 * 1.37, &mut fx.now);
    if k > 0.0 && c.lit > 0.0 {
        night.glows.push(Glow { key: 1 << 45 | u64::from(n), p: Vec3::new(p.x, 1.2, p.z), way: Vec3::ZERO, hue: 1.0, k: 1.5 * k, r: 5.0 });
    }
}

pub struct Show {
    pub model: usize,
    pub act: Act,
    pub hold: Hold,
    pub go: f32,
}

/// One of them, standing or walking, and what is in his hands.
pub fn figure(models: &Models, c: &Scene, gait: &mut Gait, at: Vec2, doing: &Doing, s: &Show, held: &mut Vec<Piece>) -> Option<Figure> {
    let (x, z) = gait.glide(at.x, at.y, c.time);
    let rig = crate::gait::rig(s.model)?;
    debug_assert!(models.list.len() > s.model);
    let pose = gait.work(rig, doing, s.act, c.time, c.dt);
    let base = crate::people::place(x, (c.ground)(x, z), z, doing.rot, doing.scale);
    let hand = pose.hand;
    let mut put = |model: &'static str, m: Mat4| held.push(Piece { model, base: base * m, tint: [1.0; 3], moving: 0.35 });
    let palm = Mat4::from_translation(Vec3::new(0.0, -0.09, 0.0));
    match s.hold {
        Hold::None => {}
        Hold::Box | Hold::Shell => {
            let (a, b) = (hand[0].w_axis.truncate(), hand[1].w_axis.truncate());
            let mid = (a + b) * 0.5;
            put(if s.hold == Hold::Box { "kit:box" } else { "kit:shell" }, Mat4::from_translation(mid + Vec3::new(0.0, if s.hold == Hold::Box { 0.05 } else { 0.07 }, 0.09)));
        }
        Hold::Wands => {
            for k in 0..2 {
                put("kit:wand", hand[k] * palm);
            }
        }
        Hold::Rake => {
            let (a, b) = (hand[0].transform_point3(Vec3::Y * -0.09), hand[1].transform_point3(Vec3::Y * -0.09));
            put("kit:rake", Mat4::from_rotation_translation(glam::Quat::from_rotation_arc(Vec3::NEG_Y, (b - a).normalize_or(Vec3::NEG_Y)), b));
        }
        Hold::Board => put("kit:board", hand[0] * palm),
        Hold::Torch => {
            put("kit:torch", hand[1] * palm);
            put("kit:mask", hand[0] * palm);
        }
        Hold::Nozzle => put("kit:nozzle", hand[1] * palm),
        Hold::Mug => put("kit:mug", Mat4::from_translation(hand[1].transform_point3(Vec3::new(0.0, -0.09, 0.03)))),
    }
    Some(Figure { model: s.model, base, pose: Some(pose), go: s.go })
}

/* ---------- their things ---------- */

const PLAIN: u8 = 0;
const STEEL: u8 = 3;
const WOOD: u8 = 8;

pub fn add_models(out: &mut Models) {
    let p = Vec3::new;
    let mut m = Mesh::default();
    m.cube(p(0.0, 0.0, 0.0), p(0.44, 0.3, 0.32), 0.0, 0.0, 0x6d7048, 215, 0, 0, WOOD);
    for s in [-1.0f32, 1.0] {
        m.cube(p(0.0, s * 0.1, 0.0), p(0.46, 0.045, 0.34), 0.0, 0.0, 0x585b3a, 215, 0, 0, WOOD);
        m.cube(p(s * 0.225, 0.02, 0.0), p(0.02, 0.05, 0.14), 0.0, 0.0, 0x2a2b2c, 200, 0, 0, PLAIN);
    }
    m.cube(p(0.0, 0.0, 0.162), p(0.2, 0.09, 0.004), 0.0, 0.0, 0xd8d4c0, 200, 0, 0, PLAIN);
    m.into_model(out, "kit:box");

    // A round across both arms: driving band, ogive, fuse.
    let round = |m: &mut Mesh, at: Vec3, turn: glam::Quat, k: f32| {
        let mut r = Mesh::default();
        r.cyl(0.0, 0.0, -0.3, -0.22, 0.062, 0.068, 12, 0xb07a34, 90, 160, STEEL);
        r.cyl(0.0, 0.0, -0.22, 0.08, 0.068, 0.068, 12, 0x5c6440, 130, 60, PLAIN);
        r.cyl(0.0, 0.0, 0.08, 0.2, 0.068, 0.05, 12, 0x5c6440, 130, 60, PLAIN);
        r.cyl(0.0, 0.0, 0.2, 0.3, 0.05, 0.026, 12, 0xd8b030, 120, 40, PLAIN);
        r.cyl(0.0, 0.0, 0.3, 0.35, 0.026, 0.008, 10, 0xc8b070, 80, 190, STEEL);
        r.v.iter_mut().for_each(|v| v.pos = (Vec3::from(v.pos) * k).to_array());
        m.put(r, turn, at);
    };
    let lying = glam::Quat::from_rotation_z(FRAC_PI_2);
    let mut m = Mesh::default();
    round(&mut m, Vec3::ZERO, lying, 1.0);
    m.into_model(out, "kit:shell");
    let mut m = Mesh::default();
    for x in [-0.34f32, 0.34] {
        m.cube(p(x, 0.05, 0.0), p(0.08, 0.1, 0.62), 0.0, 0.0, 0x7d6748, 225, 0, 0, WOOD);
    }
    for (row, y) in [(4, 0.17f32), (3, 0.3), (2, 0.43)] {
        for k in 0..row {
            round(&mut m, p(0.03 * (k % 2) as f32, y, (k as f32 - (row - 1) as f32 * 0.5) * 0.15), lying, 1.0);
        }
    }
    m.into_model(out, "kit:shells");

    // Hung from the fist, pointing the way the forearm does.
    let mut m = Mesh::default();
    m.cyl(0.0, 0.0, -0.1, 0.06, 0.02, 0.02, 7, 0x222426, 190, 0, PLAIN);
    let first = m.v.len();
    m.cyl(0.0, 0.0, -0.44, -0.1, 0.026, 0.028, 8, 0xff7a1e, 90, 0, PLAIN);
    m.v[first..].iter_mut().for_each(|v| v.mat[3] = 120);
    m.into_model(out, "kit:wand");

    let mut m = Mesh::default();
    m.cube(p(-0.06, -0.03, 0.03), p(0.24, 0.33, 0.012), 0.0, 0.35, 0x6b4d30, 200, 0, 0, WOOD);
    m.cube(p(-0.06, -0.035, 0.041), p(0.2, 0.27, 0.006), 0.0, 0.35, 0xe8e6dc, 220, 0, 0, PLAIN);
    m.cube(p(-0.06, 0.12, 0.09), p(0.09, 0.03, 0.02), 0.0, 0.35, 0xb0b4b6, 80, 200, 0, STEEL);
    m.into_model(out, "kit:board");

    let mut m = Mesh::default();
    m.cube(p(0.0, 0.0, 0.0), p(0.035, 0.13, 0.05), 0.0, 0.0, 0x26282a, 180, 0, 0, PLAIN);
    m.cyl(0.0, 0.03, -0.16, -0.05, 0.008, 0.012, 6, 0xb48a48, 90, 180, STEEL);
    m.into_model(out, "kit:torch");
    let mut m = Mesh::default();
    m.cube(p(0.0, -0.03, 0.0), p(0.24, 0.02, 0.3), 0.0, 0.0, 0x1f2123, 150, 10, 0, PLAIN);
    m.cube(p(0.0, -0.042, 0.03), p(0.11, 0.008, 0.06), 0.0, 0.0, 0x22402c, 30, 0, 0, 17);
    m.into_model(out, "kit:mask");

    let mut m = Mesh::default();
    m.cyl(0.0, 0.0, -0.14, 0.05, 0.03, 0.04, 9, 0xb8bcbe, 90, 190, STEEL);
    m.cube(p(0.0, 0.0, -0.06), p(0.03, 0.14, 0.03), 0.0, 0.2, 0xb0382a, 130, 20, 0, PLAIN);
    m.into_model(out, "kit:nozzle");

    let mut m = Mesh::default();
    m.cyl(0.0, 0.0, -0.05, 0.05, 0.036, 0.04, 9, 0x6f7a80, 110, 160, STEEL);
    m.cyl(0.0, 0.0, 0.03, 0.036, 0.034, 0.034, 9, 0x3a2416, 90, 0, PLAIN);
    m.into_model(out, "kit:mug");

    let mut m = Mesh::default();
    let mut r = Mesh::default();
    r.cyl(0.0, 0.0, 0.0, 1.0, 0.034, 0.034, 6, 0x1b1c1d, 200, 0, 21);
    m.put(r, glam::Quat::from_rotation_x(FRAC_PI_2), Vec3::ZERO);
    m.into_model(out, "kit:hose");

    // An oil drum cut down, holes round it, embers on top.
    let mut m = Mesh::default();
    for a in 0..3 {
        let (s, c) = (a as f32 * TAU / 3.0).sin_cos();
        m.cube(p(s * 0.2, 0.05, c * 0.2), p(0.12, 0.1, 0.12), a as f32, 0.0, 0x8a8578, 235, 0, 0, 5);
    }
    m.cyl(0.0, 0.0, 0.1, 0.58, 0.28, 0.28, 18, 0x4a2f22, 200, 70, 6);
    for y in [0.12f32, 0.33, 0.57] {
        m.cyl(0.0, 0.0, y - 0.02, y + 0.02, 0.293, 0.293, 18, 0x5c3a28, 200, 70, 6);
    }
    for k in 0..9 {
        let (s, c) = (k as f32 * TAU / 9.0).sin_cos();
        m.cube(p(s * 0.279, 0.23, c * 0.279), p(0.06, 0.06, 0.02), s.atan2(c), 0.0, 0xd8662a, 200, 0, 60, PLAIN);
    }
    for k in 0..5 {
        m.cube(p(0.05 * (k as f32 * 2.4).sin(), 0.6, 0.05 * (k as f32 * 2.4).cos()), p(0.07, 0.07, 0.42), k as f32 * 1.26, 0.12, if k % 2 == 0 { 0x3a2a1e } else { 0x5e4630 }, 240, 0, 0, WOOD);
    }
    m.into_model(out, "kit:brazier");

    let mut m = Mesh::default();
    m.cube(p(0.0, 0.35, 0.0), p(0.46, 0.05, 0.36), 0.0, 0.0, 0x9c7d55, 225, 0, 0, WOOD);
    for s in [-1.0f32, 1.0] {
        m.cube(p(s * 0.19, 0.17, 0.0), p(0.05, 0.34, 0.32), 0.0, 0.0, 0x84683f, 225, 0, 0, WOOD);
        m.cube(p(0.0, 0.2, s * 0.15), p(0.42, 0.16, 0.025), 0.0, 0.0, 0x917249, 225, 0, 0, WOOD);
    }
    m.into_model(out, "kit:stool");

    // Plate on two trestles, a road wheel leaning there, gas bottles.
    let mut m = Mesh::default();
    for z in [-0.38f32, 0.38] {
        for s in [-1.0f32, 1.0] {
            m.cube(p(s * 0.17, 0.24, z), p(0.05, 0.5, 0.05), 0.0, 0.0, 0x8a6a42, 225, 0, 0, WOOD);
        }
        m.cube(p(0.0, 0.47, z), p(0.5, 0.06, 0.07), 0.0, 0.0, 0x9a7a4e, 225, 0, 0, WOOD);
    }
    m.cube(p(0.0, 0.53, 0.0), p(0.56, 0.05, 1.15), 0.0, 0.0, 0x74787a, 130, 150, 0, STEEL);
    m.cube(p(0.06, 0.62, 0.0), p(0.05, 0.16, 0.7), 0.0, 0.0, 0x6a4a34, 180, 90, 0, STEEL);
    m.cube(p(-0.12, 0.6, 0.28), p(0.18, 0.1, 0.05), 0.4, 0.0, 0x5c6063, 130, 150, 0, STEEL);
    for (z, col) in [(-0.78f32, 0x7a2e24), (-0.96, 0x36506a)] {
        m.cyl(-0.12, z, 0.0, 0.92, 0.08, 0.08, 12, col, 120, 60, STEEL);
        m.cyl(-0.12, z, 0.92, 1.0, 0.08, 0.035, 12, col, 120, 60, STEEL);
        m.cyl(-0.12, z, 1.0, 1.08, 0.03, 0.03, 8, 0xb8a060, 90, 190, STEEL);
    }
    m.cube(p(-0.12, 0.5, -0.87), p(0.2, 0.03, 0.4), 0.0, 0.0, 0x2d2f31, 170, 60, 0, STEEL);
    m.into_model(out, "kit:bench");
}
