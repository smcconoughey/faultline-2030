//! Missiles leaving the base for the powers that fire any: the flash, the
//! smoke, and the thing itself climbing out of sight. For show only; the
//! rounds that hit are flown by `strikes`.

use crate::cat;
use crate::fx::Fx;
use crate::strikes::{aim, Body, View, SOIL};
use faultline_core::{Entity, EntityId, EntityKind, GameEvent};
use glam::{Mat4, Quat, Vec3};
use std::f32::consts::TAU;

/// How it goes up.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    /// The missile standing on the launcher, then others behind the building.
    Rack,
    /// Thrown out of its canister by gas, lit once it is clear.
    Cold,
    /// Straight up from behind the building.
    Up,
    /// Off a tilted rail, towards the target.
    Rail,
}

struct Plan {
    role: &'static str,
    way: Way,
    model: &'static str,
    k: f32,
    n: usize,
    gap: f32,
    /// Size of its flame and smoke.
    big: f32,
}

fn plan(id: &str) -> Option<Plan> {
    let p = |role, way, model, k, n, gap, big| Some(Plan { role, way, model, k, n, gap, big });
    match id {
        "hgv" => p("super", Way::Rack, "pw:df17", 0.75, 3, 0.55, 1.2),
        "hwasongsalvo" => p("super", Way::Rack, "pw:hwasong", 0.9, 3, 0.6, 1.25),
        "oreshnik" => p("super", Way::Cold, "pw:oreshnik", 1.0, 1, 0.0, 1.45),
        "dongfeng" => p("tech", Way::Up, "pw:dongfeng", 0.9, 2, 0.7, 1.1),
        "iskander" => p("tech", Way::Up, "pw:iskander", 0.9, 2, 0.7, 1.0),
        "hwasong" => p("tech", Way::Up, "pw:hwasong", 0.9, 3, 0.55, 1.1),
        "scudstrike" => p("market", Way::Up, "pw:scud", 0.85, 3, 0.6, 1.15),
        "rodong" => p("tech", Way::Up, "pw:scud", 1.15, 3, 0.6, 1.35),
        "tomahawk" => p("tech", Way::Up, "pw:tomahawk", 1.0, 4, 0.38, 0.75),
        "kalibr" => p("tech", Way::Up, "pw:kalibr", 1.0, 4, 0.38, 0.75),
        "kn25salvo" => p("tech", Way::Rail, "pw:kn25", 0.9, 8, 0.24, 0.75),
        "decoysalvo" => p("market", Way::Rail, "pw:dummy", 1.0, 8, 0.2, 0.5),
        "firestorm" => p("tech", Way::Rail, "pw:thermobaric", 1.5, 3, 0.16, 0.6),
        _ => return None,
    }
}

/// The building of a kind that a power is called from.
pub fn site<'a>(v: &View<'a>, owner: usize, role: &str) -> Option<&'a Entity> {
    v.g.entities.values().find(|e| e.owner == owner && e.kind == EntityKind::Building && e.construction.is_none() && e.hp > 0 && cat::role_of(e) == role)
}

/// The missiles standing on launchers, in the building's own space: tail
/// and nose (src/buildings/china.js, korea.js), and the mouth and foot of
/// the canister in the Krona garage (russia.js).
fn rest(id: &str) -> Option<(Vec3, Vec3)> {
    match id {
        "meridian_super" => Some((Vec3::new(0.0, 0.88, -3.1), Vec3::new(0.0, 6.67, -3.0))),
        "korea_super" => Some((Vec3::new(-2.1, 1.33, -3.98), Vec3::new(-2.1, 7.65, 1.68))),
        "russia_super" => Some((Vec3::new(3.4, 1.4, -3.0), Vec3::new(3.4, 9.2, -2.9))),
        _ => None,
    }
}

/// A fresh one is stood on the launcher this long after the last has gone.
const AGAIN: f32 = 45.0;
const RISE: f32 = 6.0;
/// Seconds until it is well above any camera.
const GONE: f32 = 3.6;
/// The gas throws it this long before the motor lights.
const COLD: f32 = 0.85;

struct Lift {
    from: EntityId,
    way: Way,
    /// The part of the building that leaves, not a model of its own.
    part: bool,
    base: Mat4,
    tail: Vec3,
    /// Which way it points at rest, and the way to the target.
    axis: Vec3,
    dir: Vec3,
    model: &'static str,
    k: f32,
    big: f32,
    t0: f32,
    own: bool,
    key: u64,
    lit: bool,
}

#[derive(Default)]
pub struct Lifts {
    list: Vec<Lift>,
    /// Bases that have just launched, and until when that matters.
    pub sky: Vec<(Vec3, f32)>,
    n: u64,
    now: f32,
}

impl Lift {
    /// How far its tail has come after `t` seconds, and which way it points.
    fn at(&self, t: f32) -> (Vec3, Vec3) {
        let spot = |t: f32| {
            let t = t.max(0.0);
            match self.way {
                Way::Rail => self.axis * (24.0 * t + 26.0 * t * t) + Vec3::Y * 2.0 * t * t,
                Way::Cold => {
                    let (c, b) = (t.min(COLD), (t - COLD).max(0.0));
                    Vec3::Y * (17.0 * c - 5.5 * c * c + 7.6 * b + 5.0 * b * b + 3.4 * b * b * b) + self.dir * 1.2 * b * b * b
                }
                // Along its rail or table at first, then upright, then over.
                _ => {
                    let y = 3.6 * t * t + 3.2 * t * t * t;
                    let lean = Vec3::new(self.axis.x, 0.0, self.axis.z);
                    lean * y / (1.0 + 0.12 * y) + Vec3::Y * y + self.dir * 0.9 * t * t * t
                }
            }
        };
        let (a, b) = (spot(t), spot(t + 0.03));
        let on = if t < 0.02 { self.axis } else { (b - a).normalize_or(self.axis) };
        (a, on)
    }
}

impl Lifts {
    /// Move everything on. Returns the loudest one for the camera: where, and
    /// how hard it shakes the ground.
    pub fn frame(&mut self, fx: &mut Fx, v: &View, events: &[GameEvent], dt: f32, soil: Option<[f32; 3]>, bodies: &mut Vec<Body>) -> Option<(Vec3, f32)> {
        self.now = v.now;
        for ev in events {
            if let GameEvent::PowerActivated { owner, id, x, z } = ev {
                self.call(v, *owner, id, *x as f32 / 1000.0, *z as f32 / 1000.0);
            }
        }
        self.list.retain(|l| {
            let up = !l.part || v.g.entities.get(&l.from).is_some_and(|e| e.hp > 0);
            up && v.now - l.t0 < if l.part { AGAIN + RISE } else { GONE }
        });
        self.sky.retain(|s| v.now < s.1);
        let soil = soil.unwrap_or(SOIL);
        let mut loud: Option<(Vec3, f32)> = None;
        for l in &mut self.list {
            let t = v.now - l.t0;
            if !(0.0..GONE).contains(&t) || !(l.own || (v.sees)(l.tail.x, l.tail.z)) {
                continue;
            }
            fx.open = l.own;
            let k = l.burn(fx, v, t, dt, soil, bodies);
            fx.open = false;
            if k > loud.map_or(0.0, |l| l.1) {
                loud = Some((l.tail, k));
            }
        }
        loud
    }

    fn call(&mut self, v: &View, owner: usize, id: &str, x: f32, z: f32) {
        let Some(p) = plan(id) else { return };
        let Some(e) = site(v, owner, p.role) else { return };
        let (ex, ez) = (e.x as f32 / 1000.0, e.z as f32 / 1000.0);
        let mid = Vec3::new(ex, (v.ground)(ex, ez), ez);
        let base = Mat4::from_translation(mid) * Mat4::from_rotation_y(crate::world::facing_yaw(e.facing));
        let dir = Vec3::new(x - ex, 0.0, z - ez).normalize_or(Vec3::X);
        let own = v.team == u8::MAX || v.g.players.get(owner).is_some_and(|q| q.team == v.team);
        let half = cat::def_of(e).map_or(3.0, |d| cat::n(d, "size")) as f32 / 2.0;
        // On the far side from the camera, where nothing else stands.
        let away = Vec3::new(-v.yaw.sin(), 0.0, -v.yaw.cos());
        let free = |q: Vec3| {
            v.g.entities.values().filter(|o| o.kind == EntityKind::Building && o.hp > 0).all(|o| {
                let r = cat::def_of(o).map_or(2.0, |d| cat::n(d, "size")) as f32 / 2.0;
                (o.x as f32 / 1000.0 - q.x).hypot(o.z as f32 / 1000.0 - q.z) > r + 0.8
            })
        };
        let back = [0.0f32, 0.6, -0.6, 1.2, -1.2, 1.8, -1.8].iter().map(|a| Quat::from_rotation_y(*a) * away).find(|d| free(mid + *d * (half + 2.0))).unwrap_or(away);
        let stand = e.catalog_id.as_deref().and_then(rest).filter(|_| matches!(p.way, Way::Rack | Way::Cold));
        self.sky.push((mid, v.now + 12.0));
        for i in 0..p.n {
            let first = i == 0 && stand.is_some();
            let (tail, axis) = match stand {
                Some((a, b)) if first => (base.transform_point3(a), base.transform_vector3(b - a).normalize_or(Vec3::Y)),
                _ => {
                    let row = Vec3::new(back.z, 0.0, -back.x) * (i as f32 - (p.n - 1) as f32 / 2.0) * (2.4 * half / p.n as f32).min(1.8);
                    let q = mid + back * (half + 2.0) + row;
                    let axis = if p.way == Way::Rail { (dir + Vec3::Y * 1.5).normalize() } else { Vec3::Y };
                    (Vec3::new(q.x, (v.ground)(q.x, q.z) + 0.4, q.z), axis)
                }
            };
            self.n += 1;
            let way = if p.way == Way::Rack && !first { Way::Up } else { p.way };
            let t0 = v.now + 0.1 + i as f32 * p.gap;
            self.list.push(Lift { from: e.id, way, part: first && way == Way::Rack, base, tail, axis, dir, model: p.model, k: p.k, big: p.big, t0, own, key: 1 << 60 | self.n, lit: false });
        }
    }

    /// Cruise missiles left upwards: this much higher they still are at `p`,
    /// coming down to their low flight only well clear of the base.
    pub fn above(&self, p: Vec3, now: f32) -> f32 {
        self.sky.iter().filter(|s| now < s.1).map(|s| {
            let d = ((p.x - s.0.x).hypot(p.z - s.0.z) - 40.0) / 55.0;
            let k = 1.0 - d.clamp(0.0, 1.0);
            90.0 * k * k * (3.0 - 2.0 * k)
        }).fold(0.0, f32::max)
    }

    /// Where the raised missile of building `id` has got to.
    pub fn part(&self, id: EntityId) -> Option<Mat4> {
        let l = self.list.iter().find(|l| l.part && l.from == id)?;
        let t = self.now - l.t0;
        if t < 0.0 || t >= AGAIN {
            return None;
        }
        if t >= GONE {
            return Some(Mat4::from_scale(Vec3::ZERO));
        }
        let (gone, on) = l.at(t);
        let world = Mat4::from_translation(l.tail + gone) * Mat4::from_quat(Quat::from_rotation_arc(l.axis, on)) * Mat4::from_translation(-l.tail);
        Some(l.base.inverse() * world * l.base)
    }

    /// How much of the next one is there, as a height in the model.
    pub fn stood(&self, id: EntityId) -> Option<f32> {
        let l = self.list.iter().find(|l| l.part && l.from == id)?;
        let t = self.now - l.t0 - AGAIN;
        (0.0..RISE).contains(&t).then(|| 0.6 + 7.4 * t / RISE)
    }
}

impl Lift {
    /// Flame, smoke and the missile. Returns how hard the ground shakes.
    fn burn(&mut self, fx: &mut Fx, v: &View, t: f32, dt: f32, soil: [f32; 3], bodies: &mut Vec<Body>) -> f32 {
        let (gone, on) = self.at(t);
        let (tail, b) = (self.tail + gone, self.big);
        let floor = Vec3::new(self.tail.x, (v.ground)(self.tail.x, self.tail.z), self.tail.z);
        let round = |fx: &Fx| {
            let a = fx.rnd(0.0, TAU);
            Vec3::new(a.cos(), 0.0, a.sin())
        };
        let pale = |fx: &Fx, k: f32| {
            let s = fx.rnd(0.86, 1.0);
            [0, 1, 2].map(|i| (([0.9, 0.89, 0.87][i]) * (1.0 - k) + soil[i] * k) * s)
        };
        let cold = self.way == Way::Cold;
        if t - dt <= 0.0 {
            if cold {
                // A cough of grey gas out of the canister.
                let mouth = self.tail + self.axis * 7.8;
                for _ in 0..22 {
                    let o = round(fx);
                    let (l, up) = (fx.rnd(1.6, 3.2), fx.rnd(2.0, 9.0));
                    fx.smoke(mouth + o * 0.3, o * fx.rnd(2.0, 6.5) + Vec3::Y * up, l, 0.9, fx.rnd(3.4, 5.6), [0.78, 0.78, 0.77], 0.8, 0.1, 1.5);
                }
            } else {
                fx.star(self.tail, 5.5 * b, 0.16, [1.0, 0.86, 0.62]);
                fx.ground_glow(floor, 6.0 * b, 0.7);
                // Dust and smoke driven out flat over the ground, billowing up.
                let n = if self.way == Way::Rail { 9 } else { 24 };
                for i in 0..n {
                    let o = round(fx);
                    let (l, s) = (fx.rnd(2.2, 5.0), fx.rnd(3.0, 5.6) * b);
                    let c = pale(fx, if i % 3 == 0 { 0.55 } else { 0.12 });
                    fx.smoke(floor + o * 0.6 + Vec3::Y * 0.6, o * fx.rnd(4.0, 13.0) * b + Vec3::Y * fx.rnd(0.3, 2.6), l, 1.2 * b, s, c, 0.75, 0.25, 1.7);
                }
                fx.scorch_for(floor, 4.2 * b, 90.0);
            }
        }
        let motor = !cold || t > COLD;
        if motor && !self.lit {
            self.lit = true;
            if cold {
                fx.star(tail, 6.5 * b, 0.18, [1.0, 0.86, 0.62]);
                for _ in 0..14 {
                    let o = round(fx);
                    let l = fx.rnd(1.6, 3.4);
                    fx.smoke(tail, o * fx.rnd(3.0, 8.0) - Vec3::Y * fx.rnd(1.0, 7.0), l, 1.2, fx.rnd(3.5, 6.0), pale(fx, 0.0), 0.75, 0.1, 1.4);
                }
            }
        }
        if motor {
            let hold = v.dt * 2.2;
            let long = 5.6 * b * (0.9 + 0.1 * (v.now * 57.0).sin());
            fx.beam(tail, tail - on * long * 0.55, 1.25 * b, hold, [2.6, 2.0, 1.3], 1.0);
            fx.beam(tail - on * long * 0.2, tail - on * long, 1.0 * b, hold, [2.1, 1.0, 0.4], 0.8);
            fx.glow(tail - on * 0.4, Vec3::ZERO, hold, 3.2 * b, 2.7 * b, [2.1, 1.3, 0.6], 0.85);
            fx.plume(self.key, tail - on * long * 0.8, [0.9, 0.89, 0.875], 0.85, (0.9 * b, 4.6 * b), 6.5);
            // Billows inside the ribbon while it is still slow.
            for _ in 0..fx.often(dt * 30.0 * (1.0 - t / 2.4).max(0.0)) {
                let (o, l) = (round(fx), fx.rnd(2.2, 4.4));
                fx.smoke(tail - on * long * fx.rnd(0.5, 1.0), o * fx.rnd(0.4, 1.8) - on * 3.0, l, 0.9 * b, fx.rnd(2.6, 4.4) * b, pale(fx, 0.0), 0.6, 0.1, 0.9);
            }
            // The blast keeps the ground boiling until it is clear.
            let near = (1.0 - gone.y / 16.0).clamp(0.0, 1.0);
            for _ in 0..fx.often(dt * 34.0 * near) {
                let (o, l) = (round(fx), fx.rnd(2.4, 5.4));
                fx.smoke(floor + o * 1.2 + Vec3::Y * 0.5, o * fx.rnd(4.0, 10.0) * b + Vec3::Y * fx.rnd(0.4, 2.2), l, 1.1 * b, fx.rnd(3.2, 5.8) * b, pale(fx, 0.25), 0.66, 0.3, 1.5);
            }
        }
        if !self.part {
            let half = match self.model {
                "pw:df17" => 2.95,
                "pw:oreshnik" => 3.6,
                "pw:scud" => 4.25,
                "pw:thermobaric" => 1.7,
                "pw:dummy" => 1.4,
                "pw:tomahawk" | "pw:kalibr" => 2.65,
                _ => 3.4,
            } * self.k;
            bodies.push(Body { model: self.model.into(), base: aim(tail + on * half, on) * Mat4::from_scale(Vec3::splat(self.k)), owner: usize::MAX, pose: 1.0 });
        }
        b * 0.5 * (1.0 - t / 1.6).max(0.0)
    }
}
