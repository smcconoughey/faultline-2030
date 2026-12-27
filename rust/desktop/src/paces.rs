//! How animals move: which foot when, where it is set down and stays, and what
//! back, neck, ears and tail do meanwhile. A foot on the ground keeps its place
//! in the world until its turn comes; the legs are bent to reach it.
use crate::beasts::{rigs, Pose, Rig};
use glam::{EulerRot, Mat4, Quat, Vec2, Vec3};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

/// The build of a kind, as far as its movement goes.
pub struct Way {
    pub rig: &'static Rig,
    /// Metres a second at an easy walk and flat out.
    pub walk: f32,
    pub run: f32,
    two: bool,
    /// Camels move both legs of a side together.
    paces: bool,
    /// Dogs and foxes: they fold and stretch the back, and lie down like dogs.
    dog: bool,
    chews: bool,
    /// Horses get up with the front first, cattle with the rear.
    front_up: bool,
    /// The tail in flight, radians up.
    flag: f32,
    /// Neck bent so that the nose is at the ground, standing and lying.
    graze: [f32; 3],
    rest: [f32; 3],
    /// How far the breast goes down as well.
    stoop: f32,
    curl: [[f32; 3]; 2],
}

/// The neck, bent so that the nose comes to a height, and what is left when it
/// won't reach; `head`: how far the head has turned in the end.
fn bow(r: &Rig, high: f32, head: f32) -> ([f32; 3], f32) {
    let turn = |v: Vec2, a: f32| Vec2::new(a.cos() * v.x - a.sin() * v.y, a.sin() * v.x + a.cos() * v.y);
    let mut best = ([0.0; 3], f32::MAX);
    for k in 0..46 {
        let k = k as f32 * 0.04;
        let a = [k * 0.68, k * 0.32, (head - k).clamp(-0.95, 0.8)];
        let mut p = r.nose;
        for i in [2, 1, 0] {
            p = r.nape[i] + turn(p - r.nape[i], a[i]);
        }
        if p.x < best.1 {
            best = (a, p.x);
        }
        if p.x <= high {
            break;
        }
    }
    (best.0, (best.1 - high).max(0.0))
}

/// The neck laid round against the flank, asleep in the grass: three nods and
/// three turns, felt out until poll and nose come to their places.
fn curl(r: &Rig) -> [[f32; 3]; 2] {
    let t = r.tall;
    let nose = Vec3::new(0.40 * t, r.belly + 0.05 * t, r.nape[0].y - 0.30 * t);
    let poll = Vec3::new(0.44 * t, r.belly + 0.22 * t, r.nape[0].y + 0.12 * t);
    let miss = |a: &[f32; 6]| {
        let place = |p: Vec2| {
            let mut p = Vec3::new(0.0, p.x, p.y);
            for i in [2, 1, 0] {
                let (s, c) = a[3 + i].sin_cos();
                let d = p.z - r.nape[i].y;
                (p.x, p.z) = (c * p.x + s * d, r.nape[i].y - s * p.x + c * d);
                let (s, c) = a[i].sin_cos();
                let d = Vec2::new(p.y, p.z) - r.nape[i];
                (p.y, p.z) = (r.nape[i].x + c * d.x - s * d.y, r.nape[i].y + s * d.x + c * d.y);
            }
            p
        };
        (place(r.nose) - nose).length_squared() + (place(r.nape[2]) - poll).length_squared() + 0.002 * t * t * a.iter().map(|a| a * a).sum::<f32>()
    };
    let mut a = [0.6, 0.2, 0.0, 1.0, 1.0, 0.4];
    let (mut best, mut by) = (miss(&a), 0.3);
    while by > 0.01 {
        let was = best;
        for i in 0..6 {
            for d in [-by, by] {
                let mut b = a;
                b[i] = (b[i] + d).clamp(-1.25, 1.25);
                let m = miss(&b);
                if m < best {
                    (a, best) = (b, m);
                }
            }
        }
        if best == was {
            by *= 0.5;
        }
    }
    [[a[0], a[1], a[2]], [a[3], a[4], a[5]]]
}

pub fn way(id: &str) -> &'static Way {
    static W: OnceLock<HashMap<&'static str, Way>> = OnceLock::new();
    &W.get_or_init(|| {
        rigs()
            .iter()
            .map(|(&id, rig)| {
                let (walk, run, flag) = match id {
                    "cow" | "buffalo" => (0.85, 6.2, 0.9),
                    "calf" | "buffcalf" => (0.9, 6.0, 1.3),
                    "sheep" | "blackface" => (0.7, 5.6, 0.25),
                    "goat" => (0.8, 6.2, 0.2),
                    "lamb" | "kid" => (0.75, 5.4, 0.7),
                    "camel" | "camelcalf" => (1.15, 7.5, 0.6),
                    "deer" | "fawn" => (1.0, 9.0, 1.1),
                    "horse" | "foal" => (1.3, 11.0, 0.8),
                    "donkey" => (1.0, 6.5, 0.5),
                    "dog" => (1.0, 7.5, 0.7),
                    "fox" | "snowfox" => (0.8, 7.0, 0.75),
                    "hen" => (0.28, 2.6, 0.0),
                    _ => (0.35, 1.6, 0.0),
                };
                let dog = matches!(id, "dog" | "fox" | "snowfox");
                let horse = matches!(id, "horse" | "foal" | "donkey");
                let two = rig.legs.len() == 1;
                let head = if two { 0.75 } else if dog { 0.55 } else { 0.62 };
                let (graze, stoop) = bow(rig, rig.tall * 0.03, head);
                let w = Way {
                    rig,
                    walk,
                    run,
                    flag,
                    two,
                    dog,
                    paces: id.starts_with("camel"),
                    chews: !dog && !horse && !two,
                    front_up: horse,
                    graze,
                    stoop,
                    curl: curl(rig),
                    rest: if two { [0.35, -0.2, 0.1] } else { bow(rig, rig.belly * 0.95 + rig.tall * if dog { 0.06 } else { 0.08 }, if dog { 0.05 } else { 0.25 }).0 },
                };
                (id, w)
            })
            .collect()
    })[id]
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Stand,
    Graze,
    Lie,
    Sleep,
    Shake,
    /// A fox on what stirs under the snow.
    Pounce,
}

/// What an animal is after just now.
#[derive(Clone, Copy)]
pub struct Want {
    /// Heading, metres a second, and where it looks, from straight ahead.
    pub to: f32,
    pub v: f32,
    pub look: f32,
    pub act: Act,
    pub afraid: bool,
}

#[derive(Clone, Copy, Default)]
struct Foot {
    at: Vec2,
    from: Vec2,
    /// Through the air, 0..1; on the ground from 1 up.
    s: f32,
    /// How fast it goes through the air when it steps out of turn.
    quick: f32,
}

#[derive(Clone, Copy)]
pub struct Mover {
    pub p: Vec2,
    pub yaw: f32,
    pub v: f32,
    /// Its own size, 1 the usual.
    pub size: f32,
    own: f32,
    t: f32,
    phase: f32,
    off: [f32; 4],
    feet: [Foot; 4],
    gait: u8,
    turning: f32,
    lie: f32,
    rising: bool,
    down: f32,
    doze: f32,
    look: f32,
    shake: f32,
    leap: f32,
    fear: f32,
    /// Ground under fore and hind feet.
    ground: [f32; 2],
    fresh: bool,
}

pub fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}
fn ease(a: &mut f32, to: f32, rate: f32, dt: f32) {
    *a += (to - *a) * (1.0 - (-rate * dt).exp());
}
fn toward(a: f32, to: f32, by: f32) -> f32 {
    a + (to - a).clamp(-by, by)
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// A short jerk now and then: 0 mostly, up to 1; `every` seconds apart or so.
fn twitch(t: f32, own: f32, every: f32, long: f32) -> f32 {
    let k = t / every + own * 7.31;
    let n = k.floor();
    let r = ((n * 12.9898 + own * 78.233).sin() * 43758.547).rem_euclid(1.0);
    let at = (k - n - r * 0.7) * every / long;
    if (0.0..1.0).contains(&at) { (at * PI).sin() } else { 0.0 }
}
pub fn ahead(yaw: f32) -> Vec2 {
    Vec2::new(yaw.sin(), yaw.cos())
}

impl Mover {
    pub fn new(p: Vec2, yaw: f32, size: f32, own: f32) -> Self {
        Mover { p, yaw, v: 0.0, size, own, t: own * 97.0, phase: own, off: [0.25, 0.75, 0.0, 0.5], feet: [Foot { s: 1.0, ..Default::default() }; 4], gait: 0, turning: 0.0, lie: 0.0, rising: false, down: 0.0, doze: 0.0, look: 0.0, shake: 0.0, leap: 0.0, fear: 0.0, ground: [0.0; 2], fresh: true }
    }

    /// Down already, for those met asleep.
    pub fn laid(mut self, asleep: bool) -> Self {
        (self.lie, self.doze) = (1.0, if asleep { 1.0 } else { 0.0 });
        self
    }

    /// Nobody was looking: the feet are set down anew.
    pub fn lost(&mut self) {
        self.fresh = true;
    }

    /// Up on its feet and free to go.
    pub fn standing(&self) -> bool {
        self.lie < 0.02
    }
    pub fn leaping(&self) -> bool {
        self.leap > 0.0
    }

    pub fn step(&mut self, w: &Way, want: &Want, dt: f32, ground: &dyn Fn(Vec2) -> f32) {
        let r = w.rig;
        let s = r.scale * self.size;
        let h = r.tall * s;
        self.t += dt;
        let still = matches!(want.act, Act::Lie | Act::Sleep) && want.v < 0.01;
        let bed = if still && self.v < 0.06 { 1.0 } else { 0.0 };
        self.rising = bed < self.lie;
        self.lie = toward(self.lie, bed, dt / if want.afraid { 0.9 } else { 1.2 + 1.3 * h.min(1.4) });
        ease(&mut self.doze, (want.act == Act::Sleep && self.lie > 0.9) as u8 as f32, 0.7, dt);
        let v = if self.lie > 0.03 { 0.0 } else { want.v };
        self.v = toward(self.v, v, dt * if v > self.v { 1.0 + want.v * 0.7 } else { 1.2 + self.v * 1.1 });
        let turn = if self.lie > 0.03 { 0.0 } else { wrap(want.to - self.yaw) };
        let most = (1.0 + 0.6 / h).min(3.2) * if self.v > w.walk * 1.5 { 1.5 } else { 1.0 };
        let turn = if self.v < 0.05 && turn.abs() < 0.5 { 0.0 } else { (turn * 2.6).clamp(-most, most) };
        ease(&mut self.turning, turn, 5.0, dt);
        self.yaw = wrap(self.yaw + self.turning * dt);
        if want.act == Act::Pounce && self.leap <= 0.0 && self.v < 0.4 && self.down < 0.3 {
            self.leap = 1e-3;
        }
        if self.leap > 0.0 {
            self.leap += dt / 0.72;
            self.v = 2.4 * h.sqrt() * 1.4;
            if self.leap >= 1.0 {
                (self.leap, self.v) = (0.0, 0.0);
            }
        }
        let f = ahead(self.yaw);
        self.p += f * self.v * dt;
        ease(&mut self.down, (want.act == Act::Graze && self.v < w.walk * 1.3) as u8 as f32, if w.two { 9.0 } else { 1.8 }, dt);
        ease(&mut self.look, want.look.clamp(-1.9, 1.9), 3.5, dt);
        ease(&mut self.shake, (want.act == Act::Shake) as u8 as f32, 7.0, dt);
        ease(&mut self.fear, want.afraid as u8 as f32, 2.5, dt);

        // Which gait: by speed for its size, and slow to change back.
        let fr = self.v * self.v / (9.8 * h);
        let edge = |k: f32, now: bool| if now { k * 0.75 } else { k };
        self.gait = if w.two {
            0
        } else if fr > edge(2.0, self.gait == 2) {
            2
        } else if fr > edge(0.5, self.gait >= 1) {
            1
        } else {
            0
        };
        let long = (2.3 * fr.max(0.012).powf(0.3) * h).max(0.62 * h);
        let duty = match self.gait {
            _ if w.two => 0.62,
            0 => 0.70 - 0.16 * (fr / 0.5).min(1.0),
            1 => 0.46,
            _ => 0.32 - 0.06 * smooth(2.0, 9.0, fr),
        };
        let off = match self.gait {
            _ if w.two => [0.0, 0.5, 0.0, 0.5],
            0 | 1 if w.paces => [0.10, 0.60, 0.0, 0.5],
            0 => [0.25, 0.75, 0.0, 0.5],
            1 => [0.5, 0.0, 0.0, 0.5],
            _ if w.dog => [0.58, 0.46, 0.0, 0.12],
            _ => [0.38, 0.52, 0.0, 0.14],
        };
        for (o, to) in self.off.iter_mut().zip(off) {
            let d = (to - *o + 0.5).rem_euclid(1.0) - 0.5;
            *o = (*o + d * (dt * 4.0).min(1.0)).rem_euclid(1.0);
        }
        let step = self.v * dt / long;
        self.phase = (self.phase + step).rem_euclid(1.0);
        let period = if self.v > 0.02 { long / self.v } else { 1.0 };

        // The feet.
        let side = Vec2::new(f.y, -f.x);
        let first = if w.two { 2 } else { 0 };
        let mut lifted = self.feet[first..].iter().filter(|k| k.s < 1.0).count();
        for i in first..4 {
            let leg = &r.legs[if w.two { 0 } else { i / 2 }];
            let x = if i % 2 == 0 { leg.x } else { -leg.x };
            let home = self.p + side * x * s + f * leg.j[4].y * s;
            let k = &mut self.feet[i];
            let ph = (self.phase - self.off[i]).rem_euclid(1.0);
            let going = self.v > 0.05;
            if self.fresh {
                let back = if going { (0.5 - (ph / duty).min(1.0)) * duty * long } else { 0.0 };
                *k = Foot { at: home + f * back, from: home, s: 1.0, quick: 0.0 };
                continue;
            }
            if k.s >= 1.0 {
                let gone = (k.at - home).length();
                if going && ph >= duty && ph < duty + (1.0 - duty) * 0.5 || gone > 0.62 * h.max(duty * long * 0.7) {
                    (k.from, k.s, k.quick) = (k.at, 0.0, 0.0);
                } else if !going && gone > 0.10 * h && lifted == 0 {
                    // One foot after the other finds its place again.
                    (k.from, k.s, k.quick) = (k.at, 0.0, 1.0 / (0.34 * h.sqrt().max(0.4)));
                    lifted += 1;
                }
            }
            if k.s < 1.0 {
                let air = (1.0 - duty) * period;
                let rate = if going { 1.0 / air } else { k.quick.max(2.4 / h.sqrt().max(0.4)) };
                k.s += rate * dt;
                let left = (1.0 - k.s).max(0.0) / rate;
                let aim = home + f * self.v * (left + if going { duty * period * 0.5 } else { 0.0 }) + side * -self.turning * leg.j[4].y * s * left;
                let e = smooth(0.0, 1.0, k.s);
                k.at = k.from.lerp(aim, e);
                if k.s >= 1.0 {
                    k.at = aim;
                }
            }
        }
        let half = r.legs[0].j[4].y * s;
        let fore = ground(self.p + f * half);
        let hind = ground(self.p - f * if w.two { half } else { r.legs[1].j[4].y.abs() * s });
        let to = [fore, hind];
        for (g, to) in self.ground.iter_mut().zip(to) {
            *g = if self.fresh { to } else { *g + (to - *g) * (1.0 - (-14.0 * dt).exp()) };
        }
        self.fresh = false;
    }

    /// Where it stands and how it is bent. `ground` as in `step`.
    pub fn pose(&self, w: &Way, ground: &dyn Fn(Vec2) -> f32) -> (Mat4, Pose) {
        let r = w.rig;
        let s = r.scale * self.size;
        let h = r.tall * s;
        let (t, own) = (self.t, self.own);
        let ph = self.phase * TAU;
        let go = (self.v / w.walk).min(1.0);
        let run = if self.gait == 2 { 1.0 } else { 0.0 };
        let trot = if self.gait == 1 { 1.0 } else { 0.0 };
        let mut p = Pose::default();

        // Down on the knees first, or the front up first.
        let (a, b) = (smooth(0.0, 0.6, self.lie), smooth(0.4, 1.0, self.lie));
        let (fd, hd) = if w.dog || (w.front_up && self.rising) { (b, a) } else { (a, b) };
        let drop = r.belly * 0.93 * s;
        let base_len = if w.two { h } else { (r.legs[0].j[4].y - r.legs[1].j[4].y) * s };

        // Rise and fall, and the back that works with it.
        let hop = match self.gait {
            _ if w.two => 0.015 * (2.0 * ph).cos() * go,
            2 => 0.05 * (ph - 1.4).sin(),
            1 => 0.022 * (2.0 * ph + 0.6).cos(),
            _ => 0.010 * (2.0 * ph).cos() * go,
        };
        let mut rock = run * 0.075 * (ph + 0.5).sin();
        p.arch = run * if w.dog { 0.30 } else { 0.10 } * (ph - 0.35).cos() + self.lie * if w.dog { 0.0 } else { 0.03 };
        p.bend = 0.035 * ph.sin() * go * (1.0 - run) - (self.turning * 0.16).clamp(-0.3, 0.3);
        p.breath = (t * if self.fear > 0.3 || run > 0.0 { 5.5 } else { 1.5 } + own * 9.0).sin() * (0.25 + 0.4 * self.fear);
        let mut lift = hop * h - (fd + hd) * 0.5 * drop;
        rock += ((fd - hd) * drop / base_len).atan();
        if !w.two && w.stoop > 0.0 {
            let a = (w.stoop / (r.nape[0].y + r.tall * 0.9)).min(0.17) * smooth(0.0, 1.0, self.down);
            rock += a;
            lift -= a * base_len * 0.5;
        }
        if self.leap > 0.0 {
            lift += (self.leap * PI).sin() * h * 1.25;
            rock += (self.leap - 0.42) * 1.9 * (self.leap * PI).sin();
        }
        let (mid, slope) = if w.two { (self.ground[0], 0.0) } else { (self.ground[0] * 0.5 + self.ground[1] * 0.5, ((self.ground[0] - self.ground[1]) / base_len).atan() * 0.9) };
        let side = if (own * 10.0) as i32 % 2 == 0 { 1.0 } else { -1.0 };
        let shake = self.shake * (t * 31.0).sin();
        let mut roll = -(self.turning * self.v * 0.035).clamp(-0.22, 0.22) + shake * 0.10 + self.lie * 0.10 * side * if w.dog { 1.4 } else { 1.0 };
        if w.two {
            roll += 0.05 * ph.sin() * go;
        } else if w.paces {
            roll += 0.045 * ph.sin() * go;
        }
        let at = Vec3::new(self.p.x, mid + lift, self.p.y);
        let base = Mat4::from_scale_rotation_translation(Vec3::splat(s), Quat::from_euler(EulerRot::YXZ, self.yaw, rock - slope, roll), at);
        let back = base.inverse();

        // Legs to their feet.
        let first = if w.two { 2 } else { 0 };
        for i in first..4 {
            let hind = i >= 2;
            let leg = &r.legs[if w.two { 0 } else { i / 2 }];
            let k = &self.feet[i];
            let x = if i % 2 == 0 { leg.x } else { -leg.x };
            let (mut up, mut toe) = (0.0, 0.0);
            let mut y = ground(k.at);
            if k.s < 1.0 {
                up = (k.s.clamp(0.0, 1.0).powf(0.8) * PI).sin();
                y += up * h * (0.075 + 0.05 * trot + 0.10 * run * if w.dog { 0.8 } else { 1.0 }) * if hind { 0.85 } else { 1.0 };
                toe = 1.15 * (k.s.powf(0.7) * PI).sin().max(0.0) * (0.7 + 0.5 * run) + 0.35 * (1.0 - k.s) - 0.10 * smooth(0.7, 1.0, k.s);
            } else if self.v > 0.05 {
                // Rolling off over the tip.
                let gone = -(k.at - self.p - Vec2::new(ahead(self.yaw).y, -ahead(self.yaw).x) * x * s).dot(ahead(self.yaw)) / s + leg.j[4].y;
                toe = 0.35 * smooth(0.08, 0.42, gone / r.tall);
            }
            let q = back.transform_point3(Vec3::new(k.at.x, y, k.at.y));
            let mut to = Vec2::new(q.y, q.z);
            if self.leap > 0.0 {
                let k = (self.leap * PI).sin();
                to = to.lerp(leg.j[4] + Vec2::new(0.22, if hind { -0.10 } else { 0.16 }) * r.tall, smooth(0.0, 0.5, k));
            }
            let a = leg.reach(to, toe, up);
            // Folded under it.
            let fold = smooth(0.30, 1.0, if hind { hd } else { fd });
            let under = match (hind, w.dog) {
                (false, false) => [0.55, -1.72, 2.72, 0.20],
                (false, true) => [0.62, -1.95, 0.02, 0.15],
                (true, false) => [-0.92, 0.80, -1.42, 0.10],
                (true, true) => [-1.0, 0.86, -1.40, 0.05],
            };
            for n in 0..4 {
                p.legs[i][n] = a[n] + (under[n] - a[n]) * fold;
            }
            let wide = (q.x - x) / (leg.j[0].x - q.y).max(0.2 * r.tall);
            let lay = if hind { 0.16 * if i % 2 == 0 { 1.0 } else { -1.0 } + 0.12 * side } else { 0.0 };
            p.out[i] = (wide * (1.0 - fold) + lay * fold).clamp(-0.6, 0.6);
        }

        // Neck and head: down to the grass, up when something is afoot, and
        // against the rise and fall of the breast.
        let n = &mut p.neck;
        let nod = match self.gait {
            2 => -0.10 * (ph + 0.5).sin(),
            1 => 0.02 * (2.0 * ph).cos(),
            _ => 0.045 * (2.0 * ph + 0.9).cos() * go,
        };
        n[0] += nod + 0.22 * run * if w.dog { 1.0 } else { 0.6 } - 0.16 * self.fear * (1.0 - run);
        n[2] += -0.12 * run - 0.5 * rock + 0.10 * self.fear * (1.0 - run);
        let peck = if w.two { let k = twitch(t, own, 1.1, 0.55).max(twitch(t, own + 0.37, 1.7, 0.4)); 0.25 + 0.75 * k } else { 1.0 };
        let bite = if w.two { 0.0 } else { 0.035 * (t * 5.2 + own * 40.0).sin() };
        for i in 0..3 {
            n[i] += w.graze[i] * self.down * peck + self.down * if i == 2 { bite } else { 0.0 };
        }
        if w.two && self.down < 0.5 {
            // Hens hold the head still while the body goes on under it.
            let k = (self.phase * 2.0).rem_euclid(1.0);
            let k = if k < 0.75 { 1.0 - k / 0.75 } else { (k - 0.75) / 0.25 };
            n[0] += (k - 0.5) * 0.5 * go;
            n[1] -= (k - 0.5) * 0.4 * go;
        }
        // Awake in the grass it carries the head high; asleep it lays it down,
        // or round against the flank.
        let round = w.chews && !w.paces && (own * 37.0) as i32 % 3 != 0;
        let doze = smooth(0.0, 1.0, self.doze);
        for i in 0..3 {
            n[i] += doze * if round { w.curl[0][i] } else { w.rest[i] };
        }
        let mut turn = self.look * (1.0 - doze);
        if self.down > 0.5 && !w.two {
            turn += 0.35 * (t * 0.45 + own * 20.0).sin();
        }
        p.side = [turn * 0.36, turn * 0.34, turn * 0.30, shake * 0.35];
        if round {
            for (a, k) in p.side.iter_mut().zip(w.curl[1]) {
                *a += k * doze * side;
            }
        }
        // Chewing: most when nothing else is going on.
        let cud = w.chews && self.fear < 0.3 && doze < 0.5 && ((t * 0.07 + own * 5.0).sin() > -0.4 || self.down > 0.5);
        if cud {
            n[3] = 0.13 * (0.5 - 0.5 * (t * 7.4 + own * 30.0).cos());
        } else if run > 0.0 && !w.two {
            n[3] = 0.10;
        }

        let flick = |k: f32| twitch(t, own + k, 3.1, 0.28);
        p.ears = [0.55 * flick(0.0) + 0.5 * run + shake * 0.5, 0.55 * flick(0.41) + 0.5 * run - shake * 0.5];
        // The tail: at flies, round the quarters; up in flight.
        let lash = twitch(t, own + 0.2, 4.3, 1.5) * (1.0 - doze);
        let sway = lash * (t * 6.3).sin() + 0.08 * go * ph.sin();
        p.tail = [w.flag * 0.55 * run.max(0.6 * trot) + 0.05 * go, w.flag * 0.45 * run.max(0.5 * trot), sway * 0.45, sway * 0.75];
        if w.dog {
            let wag = if self.v < 0.1 && self.lie < 0.1 { 0.45 } else { 0.12 };
            p.tail[2] = wag * (t * 9.0).sin() * smooth(0.0, 0.5, (t * 0.23 + own * 11.0).sin());
        }
        if self.lie > 0.0 {
            for k in 0..2 {
                p.tail[k] = p.tail[k] * (1.0 - self.lie) + if w.dog { 0.1 } else { [-0.05, 0.42][k] } * self.lie;
            }
            p.tail[3] = p.tail[3] * (1.0 - 0.7 * self.lie) + 0.4 * self.lie * side;
        }
        (base, p)
    }
}

/* ---------- on the wing ---------- */

/// Wings and legs of a bird in the air. `beat`: turns of the wing so far;
/// `power` 0 gliding .. 1 beating hard; `broad`: soars on fingered wings;
/// `trail`: the legs stretched out behind.
pub fn wings(beat: f32, power: f32, broad: bool, trail: bool) -> Pose {
    let mut p = Pose::default();
    let a = beat * TAU;
    let (down, late) = (a.sin(), (a - 1.0).sin());
    // The wrist gives on the way up and is flung open on the way down.
    let up = a.cos().max(0.0);
    let glide = if broad { [0.13, 0.05, -0.03, 0.0] } else { [0.16, -0.24, 0.0, 0.14] };
    let flap = [0.68 * down + 0.10, 0.45 * late - 0.32 * up, 0.10 * a.cos(), 0.42 * up];
    for i in 0..4 {
        p.wing[i] = glide[i] + (flap[i] - glide[i]) * power;
    }
    let legs = if trail { [1.25, 0.25, 0.10, 0.2] } else { [0.85, -1.2, 1.6, 0.7] };
    (p.legs[2], p.legs[3]) = (legs, legs);
    p.neck[0] = -0.04 * down * power;
    if trail {
        // Herons fly with the neck drawn in.
        p.neck = [-0.95, 1.95, -0.85, 0.0];
    }
    p.tail[0] = 0.05 * down * power;
    p
}
