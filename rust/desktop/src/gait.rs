//! How people move: the walk and the run, kneeling, lying down, aiming,
//! recoil, and falling when they are hit. Soldiers and civilians are modelled
//! in one standing pose and split at the joints (`rig` in
//! `src/units/figure.js`): body, thighs `legL`/`legR`, shins with the boots
//! `shinL`/`shinR`, then `arms` (both, with the weapon) and `head`, or `armL`
//! and `armR` with the head left on the body. Crew weapons add `gear`, set up
//! on the ground, and `slung`, the same thing on someone's back (or a
//! swimmer's fins, until they are needed).
//!
//! A pose says where the hips and ankles are and which way the pieces face;
//! the knees follow. Only for show: this reads the simulation and never
//! writes it. A base's own people have elbows too (`foreL`, `foreR`): their
//! hands go where the job is (`Act`).
use crate::assets3d::{models, Model};
use faultline_core::DamageKind;
use glam::{EulerRot, Mat3, Mat4, Quat, Vec3};
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

/* ---------- the figure as modelled ---------- */

struct Leg {
    hip: Vec3,
    knee: Vec3,
    ankle: Vec3,
    /// Way the foot and the knee point, radians, and the pitch of the foot.
    foot: f32,
    out: f32,
    pitch: f32,
    /// Forward lean of the shin.
    lean: f32,
    thigh: f32,
    shin: f32,
}

/// An arm with an elbow, and which way that points as modelled.
struct Arm {
    shoulder: Vec3,
    elbow: Vec3,
    wrist: Vec3,
    out: Vec3,
}

#[derive(Clone, Copy, PartialEq)]
enum Hold {
    /// Rifle at the chest, rifle at the eye, launcher on the shoulder, a tool.
    Gun,
    Scope,
    Tube,
    Tool,
    /// An arm each side.
    Pair,
}

pub struct Rig {
    hip: Vec3,
    lean: f32,
    legs: [Leg; 2],
    hold: Hold,
    arms: Vec3,
    neck: Vec3,
    /// How far each arm swings (loads and pockets hold them still).
    swing: [f32; 2],
    muzzle: Vec3,
    /// Modelled kneeling at a weapon that stands on the ground.
    crew: bool,
    robe: bool,
    /// Something bulky on the back.
    pack: f32,
    /// How far the head turns while standing about, 1 = freely.
    look: f32,
    limb: Option<[Arm; 2]>,
}

fn heading(a: f32) -> Vec3 {
    Vec3::new(a.sin(), 0.0, a.cos())
}

impl Rig {
    /// Someone at a weapon that stands on the ground.
    pub fn crew(&self) -> bool {
        self.crew
    }

    /// Has elbows, and both hands free.
    pub fn handy(&self) -> bool {
        self.limb.is_some()
    }

    fn of(m: &Model) -> Option<Rig> {
        let r = m.meta.get("rig")?;
        let f = |v: &serde_json::Value| v.as_f64().unwrap_or(0.0) as f32;
        let v3 = |v: &serde_json::Value| Vec3::new(f(&v[0]), f(&v[1]), f(&v[2]));
        let pivot = |n: &str| m.part(n).map(|i| m.parts[i].pivot);
        let leg = |k: usize, hip: &str, knee: &str| {
            let (hip, knee, ankle) = (pivot(hip)?, pivot(knee)?, v3(&r["ankle"][k]));
            let foot = f(&r["foot"][k][0]);
            let up = knee - ankle;
            Some(Leg {
                hip,
                knee,
                ankle,
                foot,
                out: f(&r["knee"][k]),
                pitch: f(&r["foot"][k][1]),
                lean: up.dot(heading(foot)).atan2(up.y),
                thigh: (knee - hip).length(),
                shin: up.length(),
            })
        };
        let limb = |k: usize, arm: &str, fore: &str| {
            let (shoulder, elbow, wrist) = (pivot(arm)?, pivot(fore)?, v3(&r["fore"][k]));
            let u = (wrist - shoulder).normalize_or(Vec3::NEG_Y);
            let off = elbow - shoulder;
            Some(Arm { shoulder, elbow, wrist, out: (off - u * off.dot(u) + Vec3::NEG_Z * 0.01).normalize_or(Vec3::NEG_Z) })
        };
        Some(Rig {
            limb: limb(0, "armL", "foreL").zip(limb(1, "armR", "foreR")).map(|(a, b)| [a, b]),
            hip: v3(&r["hip"]),
            lean: f(&r["lean"]),
            legs: [leg(0, "legL", "shinL")?, leg(1, "legR", "shinR")?],
            hold: match r["hold"].as_str() {
                _ if pivot("arms").is_none() => Hold::Pair,
                Some("gun") => Hold::Gun,
                Some("scope") => Hold::Scope,
                Some("tube") => Hold::Tube,
                _ => Hold::Tool,
            },
            arms: pivot("arms").unwrap_or(Vec3::ZERO),
            neck: pivot("head").unwrap_or(Vec3::ZERO),
            swing: r["swing"].as_array().map_or([1.0; 2], |a| [f(&a[0]), f(&a[1])]),
            muzzle: v3(&m.meta["muzzle"]),
            crew: r["kneel"].as_u64() == Some(1),
            robe: r["robe"].as_u64() == Some(1),
            pack: f(&r["pack"]),
            look: r["look"].as_f64().map_or(1.0, |v| v as f32),
        })
    }
}

/// The rig of a model in `assets3d::models`, if it is a figure that moves.
pub fn rig(model: usize) -> Option<&'static Rig> {
    static R: OnceLock<Vec<Option<Rig>>> = OnceLock::new();
    R.get_or_init(|| models().list.iter().map(Rig::of).collect()).get(model)?.as_ref()
}

/* ---------- a pose ---------- */

#[derive(Clone, Copy)]
struct Foot {
    /// Ankle. With `plant` it is where the ankle of a flat foot would be, and
    /// the foot rolls over its heel and toes on the ground there.
    at: Vec3,
    plant: f32,
    /// Which way the foot lies, and where the knee goes.
    turn: Quat,
    knee: Vec3,
}

#[derive(Clone, Copy)]
struct Stance {
    hip: Vec3,
    /// Turns from the pose as modelled, in the figure's own space.
    body: Quat,
    head: Quat,
    arms: Quat,
    /// Weapon arms lifted off the shoulders by this much.
    lift: Vec3,
    /// Loose arms, relative to the body.
    arm: [Quat; 2],
    /// And their elbows.
    fore: [Quat; 2],
    foot: [Foot; 2],
}

fn ypr(yaw: f32, pitch: f32, roll: f32) -> Quat {
    Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll)
}

impl Stance {
    fn mix(self, b: Stance, k: f32) -> Stance {
        if k <= 0.0 {
            return self;
        }
        if k >= 1.0 {
            return b;
        }
        let foot = |i: usize| {
            let (a, b) = (self.foot[i], b.foot[i]);
            Foot { at: a.at.lerp(b.at, k), plant: a.plant + (b.plant - a.plant) * k, turn: a.turn.slerp(b.turn, k), knee: a.knee.lerp(b.knee, k) }
        };
        Stance {
            hip: self.hip.lerp(b.hip, k),
            body: self.body.slerp(b.body, k),
            head: self.head.slerp(b.head, k),
            arms: self.arms.slerp(b.arms, k),
            lift: self.lift.lerp(b.lift, k),
            arm: [self.arm[0].slerp(b.arm[0], k), self.arm[1].slerp(b.arm[1], k)],
            fore: [self.fore[0].slerp(b.fore[0], k), self.fore[1].slerp(b.fore[1], k)],
            foot: [foot(0), foot(1)],
        }
    }

    /// As modelled.
    fn rest(r: &Rig) -> Stance {
        let foot = |l: &Leg| Foot { at: l.ankle, plant: if l.pitch.abs() < 0.2 { 1.0 } else { 0.0 }, turn: Quat::from_rotation_y(l.foot), knee: heading(l.out) };
        let mut s = Stance { hip: r.hip, body: Quat::IDENTITY, head: Quat::IDENTITY, arms: Quat::IDENTITY, lift: Vec3::ZERO, arm: [Quat::IDENTITY; 2], fore: [ypr(0.0, -0.12, 0.0); 2], foot: [foot(&r.legs[0]), foot(&r.legs[1])] };
        if r.crew {
            s.foot[1].knee.y = -0.6;
        }
        s
    }

    /// Down on the right knee.
    fn kneel(r: &Rig) -> Stance {
        let mut s = Stance::rest(r);
        s.hip = Vec3::new(0.0, 0.53, -0.05);
        s.body = Quat::from_rotation_x(0.2 - r.lean);
        s.foot[0] = Foot { at: Vec3::new(0.15, 0.088, 0.27), plant: 1.0, turn: Quat::from_rotation_y(0.15), knee: heading(0.25) };
        s.foot[1] = Foot { at: Vec3::new(-0.15, 0.155, -0.42), plant: 0.0, turn: Quat::from_rotation_y(-0.1), knee: Vec3::new(-0.1, -0.6, 1.0) };
        s
    }

    /// Lying along the ground: `spine` turns someone upright into place, the
    /// legs are given from there (ankles below the hips, knees forward).
    fn lying(r: &Rig, hip: Vec3, spine: Quat, legs: [(Vec3, f32); 2]) -> Stance {
        let mut s = Stance::rest(r);
        s.hip = hip;
        s.body = spine * Quat::from_rotation_x(-r.lean);
        s.head = s.body;
        s.arms = s.body;
        for (k, (at, splay)) in legs.into_iter().enumerate() {
            let mut a = hip + spine * at;
            a.y = a.y.max(0.075);
            s.foot[k] = Foot { at: a, plant: 0.0, turn: spine * Quat::from_rotation_y(splay), knee: spine * Vec3::new(splay * 0.5, 0.0, 1.0) };
        }
        s
    }

    /// Prone behind a weapon, up on the elbows.
    fn prone(r: &Rig) -> Stance {
        let spine = Quat::from_rotation_x(1.27) * Quat::from_rotation_y(0.3);
        let flat = Quat::from_rotation_x(1.5);
        let mut s = Stance::lying(r, Vec3::new(0.0, 0.15, -0.12), spine, [(Vec3::ZERO, 0.0); 2]);
        for (k, x) in [(0, 1.0f32), (1, -1.0)] {
            s.foot[k] = Foot { at: Vec3::new(0.24 * x, 0.075, -0.88 - 0.03 * x), plant: 0.0, turn: flat * Quat::from_rotation_y(1.25 * x), knee: Vec3::new(0.7 * x, -0.7, 0.0) };
        }
        s.arms = Quat::from_rotation_x(if r.hold == Hold::Gun { -0.1 } else { 0.0 });
        s.lift = Vec3::new(0.0, if r.hold == Hold::Gun { 0.09 } else { 0.02 }, 0.02);
        s.head = Quat::from_rotation_x(-0.04);
        s
    }
}

impl Stance {
    /// In deep water, its surface at 0: head and weapon above it. Upright
    /// treading water, flat with the fins going when under way (`go`).
    fn afloat(r: &Rig, go: f32, time: f32, seed: f32) -> Stance {
        let beat = (time * (2.4 + 3.2 * go) + seed).sin();
        let spine = Quat::from_rotation_x(0.12 + 1.05 * go);
        let mut s = Stance::rest(r);
        s.body = spine * Quat::from_rotation_x(-r.lean);
        // The neck stays where it is, whatever the body does under it.
        let neck = s.body * (r.neck - r.hip);
        s.hip = Vec3::new(0.0, -0.05 + 0.03 * (time * 1.7 + seed).sin(), 0.0) - neck;
        s.lift = Vec3::new(0.0, 0.2, 0.04);
        for (k, x) in [(0, 1.0f32), (1, -1.0)] {
            let at = Vec3::new(0.11 * x, -0.8, 0.2 * beat * x + 0.05);
            s.foot[k] = Foot { at: s.hip + spine * at, plant: 0.0, turn: spine * Quat::from_rotation_x(0.9), knee: spine * Vec3::new(0.15 * x, 0.0, 1.0) };
        }
        s
    }
}

/// Two bones from the hip to `to`, the knee toward `hint`: knee and ankle.
fn bend(hip: Vec3, to: Vec3, l: &Leg, hint: Vec3) -> (Vec3, Vec3) {
    fold(hip, to, l.thigh, l.shin, hint)
}
fn fold(hip: Vec3, to: Vec3, upper: f32, lower: f32, hint: Vec3) -> (Vec3, Vec3) {
    let d = to - hip;
    let n = d.length().clamp(0.12, (upper + lower) * 0.998);
    let u = d.normalize_or(Vec3::NEG_Y);
    let x = (upper * upper - lower * lower + n * n) / (2.0 * n);
    let y = (upper * upper - x * x).max(0.0).sqrt();
    let h = (hint - u * hint.dot(u)).normalize_or(Vec3::Z);
    (hip + u * x + h * y, hip + u * n)
}

/// Turn that takes a bone lying along `u0`, its side toward `s0`, to `u`, `s`.
fn swing(u0: Vec3, s0: Vec3, u: Vec3, s: Vec3) -> Quat {
    let basis = |u: Vec3, s: Vec3| {
        let u = u.normalize_or(Vec3::NEG_Y);
        let s = (s - u * s.dot(u)).normalize_or(Vec3::X);
        Mat3::from_cols(u, s, u.cross(s))
    };
    Quat::from_mat3(&(basis(u, s) * basis(u0, s0).transpose()))
}

impl Rig {
    /// Hand `k` to `to`, in the figure's own space, the elbow toward `out`.
    fn reach(&self, s: &mut Stance, k: usize, to: Vec3, out: Vec3) {
        let Some(a) = self.limb.as_ref().map(|l| &l[k]) else { return };
        let inv = s.body.inverse();
        let (to, out) = (inv * (to - s.hip) + self.hip, inv * out);
        let (elbow, wrist) = fold(a.shoulder, to, a.elbow.distance(a.shoulder), a.wrist.distance(a.elbow), out);
        let (n0, n) = ((a.wrist - a.shoulder).cross(a.out), (wrist - a.shoulder).cross(out));
        let up = swing(a.elbow - a.shoulder, n0, elbow - a.shoulder, n);
        s.arm[k] = up;
        s.fore[k] = up.inverse() * swing(a.wrist - a.elbow, n0, wrist - elbow, n);
    }
}

/// Foot sizes: ankle over the sole, ball ahead of the ankle, heel behind it.
const SOLE: f32 = 0.088;
const BALL: f32 = 0.115;
const HEEL: f32 = 0.06;

/// Ready to draw: a transform for each named part.
pub struct Pose {
    body: Mat4,
    leg: [Mat4; 2],
    shin: [Mat4; 2],
    arms: Mat4,
    head: Mat4,
    arm: [Mat4; 2],
    fore: [Mat4; 2],
    /// Hands of someone with elbows, in the figure's space.
    pub hand: [Mat4; 2],
    /// The crew weapon is set up (else on someone's back).
    set: bool,
    /// Where the shot leaves the weapon, in the figure's space.
    pub muzzle: Vec3,
}

impl Pose {
    fn solve(r: &Rig, s: &Stance, set: bool) -> Pose {
        let body = Mat4::from_rotation_translation(s.body, s.hip) * Mat4::from_translation(-r.hip);
        let inv = s.body.inverse();
        let (mut leg, mut shin) = ([Mat4::IDENTITY; 2], [Mat4::IDENTITY; 2]);
        for (k, l) in r.legs.iter().enumerate() {
            let f = &s.foot[k];
            let hip = body.transform_point3(l.hip);
            let ahead = f.turn * Vec3::Z;
            let ahead = Vec3::new(ahead.x, 0.0, ahead.z).normalize_or(Vec3::Z);
            // Where the ankle sits depends on how the foot tips over its
            // heel or toes, which depends on the shin: settles in a few turns.
            let mut tip = 0.0f32;
            let (mut knee, mut ankle) = (l.knee, l.ankle);
            for _ in 0..4 {
                let (sn, cs) = tip.sin_cos();
                let b = if tip > 0.0 { BALL } else { -HEEL };
                let rolled = f.at + ahead * (b - b * cs + SOLE * sn) + Vec3::Y * (SOLE * cs + b * sn - SOLE);
                (knee, ankle) = bend(hip, f.at.lerp(rolled, f.plant), l, f.knee);
                let up = knee - ankle;
                let lean = up.dot(ahead).atan2(up.y);
                tip += ((l.pitch + lean - l.lean).clamp(-0.7, 1.3) - tip) * 0.75;
            }
            let side = |u: Vec3, h: Vec3| (-u).cross(h);
            let (u0, u) = (l.knee - l.hip, knee - hip);
            let a = swing(u0, side(u0, heading(l.out)), u, side(u, f.knee));
            let b = swing(l.ankle - l.knee, Quat::from_rotation_y(l.foot) * Vec3::X, ankle - knee, f.turn * Vec3::X);
            leg[k] = Mat4::from_rotation_translation(a, hip - l.hip);
            shin[k] = Mat4::from_quat(a.inverse() * b);
        }
        // `leg` hangs off the root: its part already sits at the hip pivot.
        let arms = Mat4::from_rotation_translation(inv * s.arms, inv * s.lift);
        let muzzle = match r.hold {
            Hold::Pair if r.crew => r.muzzle,
            Hold::Pair => body.transform_point3(r.muzzle),
            _ => (body * Mat4::from_translation(r.arms) * arms).transform_point3(r.muzzle - r.arms),
        };
        let hand = std::array::from_fn(|k| {
            let Some(a) = r.limb.as_ref().map(|l| &l[k]) else { return body };
            body * Mat4::from_rotation_translation(s.arm[k], a.shoulder) * Mat4::from_rotation_translation(s.fore[k], a.elbow - a.shoulder) * Mat4::from_translation(a.wrist - a.elbow)
        });
        Pose { body, leg, shin, arms, head: Mat4::from_quat(inv * s.head), arm: s.arm.map(Mat4::from_quat), fore: s.fore.map(Mat4::from_quat), hand, set, muzzle }
    }

    /// Transform of a part about its pivot, for `push_model`.
    pub fn part(&self, name: &str) -> Option<Mat4> {
        Some(match name {
            "body" => self.body,
            "legL" => self.leg[0],
            "legR" => self.leg[1],
            "shinL" => self.shin[0],
            "shinR" => self.shin[1],
            "arms" => self.arms,
            "head" => self.head,
            "armL" => self.arm[0],
            "armR" => self.arm[1],
            "foreL" => self.fore[0],
            "foreR" => self.fore[1],
            "gear" | "finL" | "finR" if !self.set => Mat4::from_scale(Vec3::ZERO),
            "slung" if self.set => Mat4::from_scale(Vec3::ZERO),
            _ => return None,
        })
    }
}

/* ---------- at work ---------- */

/// What the hands of a base's own people are at.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    /// Nothing: arms loose, folded or on the hips for a while.
    Idle,
    /// A box before the belly, or a shell across both arms.
    Carry,
    /// A nozzle held to a tank at this height, the other hand on the hose.
    Fuel(f32),
    /// Bringing someone on with two wands, or both held up: stop.
    Beckon,
    Halt,
    /// Down on one knee over an arc, a mask before the face.
    Weld,
    /// Wands down, waiting for the next.
    Wait,
    /// An arm out to show where.
    Point,
    /// On one knee with both hands to the ground.
    Tend,
    /// Drawing a rake to and fro.
    Rake,
    /// Jumping with arms and legs out and back, to a count.
    Drill,
    /// Hand over hand on a rope, `true` while it runs.
    Haul(bool),
    Salute,
    /// Both hands in some machine at chest height.
    Mend,
    /// A board in one hand, ticking things off.
    Tally,
    Talk,
    /// Sitting by a fire on something this high.
    Warm(f32),
    Eat(f32),
}

impl Act {
    fn seat(self) -> Option<f32> {
        match self {
            Act::Warm(h) | Act::Eat(h) => Some(h),
            _ => None,
        }
    }
}

/* ---------- alive ---------- */

/// What someone is up to this frame.
#[derive(Clone, Copy)]
pub struct Doing {
    pub id: u32,
    /// Heading of the figure and of what it is aiming at.
    pub rot: f32,
    pub aim: Option<f32>,
    /// Seconds since it last fired and since it was last hit.
    pub fired: f32,
    pub hit: f32,
    /// Pinned down by fire (the simulation's own state).
    pub pinned: bool,
    /// In a trench: on its feet, whatever happens.
    pub dug: bool,
    pub sniper: bool,
    /// In deep water.
    pub swim: bool,
    /// Digging, building or mending something.
    pub busy: bool,
    pub scale: f32,
}

impl Doing {
    /// Someone unarmed, going about their day.
    pub fn stroll(id: u32, rot: f32, scale: f32) -> Doing {
        Doing { id, rot, aim: None, fired: 1e3, hit: 1e3, pinned: false, dug: false, sniper: false, swim: false, busy: false, scale }
    }
}

/// Movement state of one figure between frames.
#[derive(Clone, Copy)]
pub struct Gait {
    /// Last two places the simulation had it, when the newer one came in and
    /// how long after the one before.
    from: (f32, f32),
    to: (f32, f32),
    at: f32,
    gap: f32,
    /// Where it was last drawn.
    shown: Option<(f32, f32)>,
    /// Ground covered since the last pose, and speed, metres per second.
    gone: f32,
    speed: f32,
    /// Where in the stride it is, 0..1 (left heel down at 0).
    phase: f32,
    /// How much of each it is doing, 0..1.
    go: f32,
    step: f32,
    kneel: f32,
    prone: f32,
    swim: f32,
    raise: f32,
    low: f32,
    /// Turn of the shoulders toward the target.
    twist: f32,
    rot: f32,
    stance: Option<Stance>,
    /// How far down at the job it is, and where it last held its arms.
    down: f32,
    held: Option<[Quat; 4]>,
    /// Model it was last drawn with, and where its muzzle was in the world.
    pub model: usize,
    pub muzzle: Vec3,
}

impl Default for Gait {
    fn default() -> Self {
        Gait { from: (0.0, 0.0), to: (0.0, 0.0), at: -9.0, gap: 0.0, shown: None, gone: 0.0, speed: 0.0, phase: 0.0, go: 0.0, step: 0.0, kneel: 0.0, prone: 0.0, swim: 0.0, raise: 0.0, low: 0.0, twist: 0.0, rot: 0.0, stance: None, down: 0.0, held: None, model: usize::MAX, muzzle: Vec3::ZERO }
    }
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn ease(v: &mut f32, to: f32, k: f32) {
    *v += (to - *v) * k.min(1.0);
}
fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}
/// Slow aimless drift, -1..1.
fn drift(t: f32, seed: f32) -> f32 {
    (t * 0.61 + seed * 1.7).sin() * 0.5 + (t * 0.37 + seed * 4.1).sin() * 0.35 + (t * 1.13 + seed * 2.3).sin() * 0.15
}

impl Gait {
    /// Draw position between simulation ticks: a tick behind, so it moves
    /// evenly at any frame rate.
    pub fn glide(&mut self, x: f32, z: f32, time: f32) -> (f32, f32) {
        let moved = (x - self.to.0).hypot(z - self.to.1);
        if self.shown.is_none() || moved > 3.0 {
            (self.from, self.to, self.shown) = ((x, z), (x, z), Some((x, z)));
        } else if moved > 1e-4 {
            self.gap = time - self.at;
            (self.from, self.to, self.at) = (self.to, (x, z), time);
        }
        let k = if self.gap > 0.06 { 1.0 } else { ((time - self.at) / self.gap.max(0.02)).clamp(0.0, 1.0) };
        let p = (self.from.0 + (self.to.0 - self.from.0) * k, self.from.1 + (self.to.1 - self.from.1) * k);
        let was = self.shown.replace(p).unwrap_or(p);
        self.gone += (p.0 - was.0).hypot(p.1 - was.1);
        p
    }

    /// Where it was last drawn.
    pub fn shown(&self) -> Option<(f32, f32)> {
        self.shown
    }

    /// Someone standing turns to face what they shoot at once it is further
    /// round than the shoulders go.
    pub fn face(&self, rot: f32, aim: Option<f32>, crew: bool, dt: f32) -> f32 {
        let Some(aim) = aim.filter(|_| self.go < 0.5) else { return rot };
        let off = wrap(aim - rot);
        let play = if crew { 0.02 } else if self.prone > 0.3 { 0.12 } else { 0.3 };
        let over = off.abs() - play;
        if over <= 0.0 {
            return rot;
        }
        rot + off.signum() * over.min((over * 7.0 + 0.6) * dt)
    }

    /// The pose for this frame.
    pub fn pose(&mut self, r: &Rig, d: &Doing, time: f32, dt: f32) -> Pose {
        let s = self.live(r, d, time, dt);
        Pose::solve(r, &s, r.crew && self.kneel > 0.45 || self.swim > 0.5)
    }

    /// The pose of someone with elbows, at some job.
    pub fn work(&mut self, r: &Rig, d: &Doing, act: Act, time: f32, dt: f32) -> Pose {
        let mut s = self.live(r, d, time, dt);
        let seed = (d.id % 977) as f32 * 0.713;
        let k = |s: f32| (dt.max(1e-3) * s).min(1.0);
        // Each goes at it at a pace of his own.
        let own = 0.88 + 0.24 * (seed * 7.7).fract();
        let t = time * own + seed * 3.1;
        let on = act == Act::Carry || self.go < 0.4;
        let low = matches!(act, Act::Weld | Act::Tend) || act.seat().is_some();
        ease(&mut self.down, f32::from(u8::from(low && self.go < 0.4)), k(3.2));
        if self.down > 0.002 {
            let mut q = Stance::kneel(r);
            q.body = Quat::from_rotation_x(0.34 - r.lean);
            if let Some(h) = act.seat() {
                q = Stance::rest(r);
                q.hip = Vec3::new(0.0, h + 0.1, -0.04);
                q.body = ypr(0.05 * drift(t * 0.7, seed), 0.2 + 0.03 * (t * 1.4).sin() - r.lean, 0.0);
                for (k, x) in [(0, 1.0f32), (1, -1.0)] {
                    let far = 0.4 + 0.07 * (seed * 3.3 + x).sin();
                    q.foot[k] = Foot { at: Vec3::new(0.15 * x, SOLE, far), plant: 1.0, turn: Quat::from_rotation_y(0.25 * x), knee: Vec3::new(0.25 * x, 0.8, 0.8) };
                }
            }
            q.head = s.head;
            q.arm = s.arm;
            s = s.mix(q, smooth(0.0, 1.0, self.down));
        }
        let (l, rt) = (Vec3::new(0.5, -0.8, -0.5), Vec3::new(-0.5, -0.8, -0.5));
        let p = Vec3::new;
        let mut look = None;
        if on {
            match act {
                Act::Idle => match ((t / 9.0 + seed).floor() * 0.618).fract() {
                    // Arms folded.
                    h if h < 0.3 => {
                        r.reach(&mut s, 0, p(-0.11, 1.17, 0.21), p(1.0, -0.6, 0.1));
                        r.reach(&mut s, 1, p(0.1, 1.13, 0.25), p(-1.0, -0.6, 0.1));
                    }
                    h if h < 0.55 => {
                        r.reach(&mut s, 0, p(0.2, 0.97, 0.05), p(1.0, 0.0, -0.35));
                        if h < 0.45 {
                            r.reach(&mut s, 1, p(-0.2, 0.97, 0.05), p(-1.0, 0.0, -0.35));
                        }
                    }
                    // Shading the eyes.
                    h if h < 0.63 => {
                        r.reach(&mut s, 1, p(-0.07, 1.64, 0.15), p(-1.0, -0.35, 0.2));
                        look = Some(ypr(0.6 * (t * 0.6).sin(), -0.1, 0.0));
                    }
                    _ => {}
                },
                Act::Carry => {
                    let give = 0.012 * (self.phase * TAU * 2.0).sin() * self.go;
                    s.body = Quat::from_rotation_x(-0.07) * s.body;
                    r.reach(&mut s, 0, p(0.22, 1.0 + give, 0.31), p(0.6, -0.8, -0.6));
                    r.reach(&mut s, 1, p(-0.22, 1.0 + give, 0.31), p(-0.6, -0.8, -0.6));
                }
                Act::Fuel(h) => {
                    let sway = 0.012 * (t * 1.1).sin();
                    s.body = ypr(-0.12, 0.05, 0.0) * s.body;
                    r.reach(&mut s, 1, p(-0.06 + sway, h.clamp(0.95, 1.7), 0.46), rt);
                    r.reach(&mut s, 0, p(0.12, h.clamp(0.95, 1.7) - 0.3, 0.32), l);
                    look = Some(ypr(0.12 * drift(t, seed), (1.5 - h) * 0.9, 0.0));
                }
                Act::Beckon => {
                    // Forearms from out in front up to the ears and out again.
                    let a = 0.5 - 0.5 * (t * 4.1).cos();
                    let (y, z) = (1.36 + 0.42 * a, 0.42 - 0.34 * a);
                    r.reach(&mut s, 0, p(0.4, y, z), p(0.8, -0.7, -0.1));
                    r.reach(&mut s, 1, p(-0.4, y, z), p(-0.8, -0.7, -0.1));
                    look = Some(ypr(0.0, 0.0, 0.0));
                }
                Act::Halt => {
                    r.reach(&mut s, 0, p(-0.05, 1.86, 0.14), p(1.0, -0.1, 0.2));
                    r.reach(&mut s, 1, p(0.05, 1.86, 0.18), p(-1.0, -0.1, 0.2));
                    look = Some(Quat::IDENTITY);
                }
                Act::Wait => {
                    r.reach(&mut s, 0, p(0.27, 0.9, 0.16 + 0.03 * (t * 1.3).sin()), p(0.5, -0.4, -0.8));
                    r.reach(&mut s, 1, p(-0.27, 0.9, 0.16 + 0.03 * (t * 1.1).cos()), p(-0.5, -0.4, -0.8));
                }
                Act::Point => {
                    r.reach(&mut s, 1, p(-0.34, 1.46, 0.46), p(-0.6, -0.8, 0.0));
                    r.reach(&mut s, 0, p(0.2, 0.97, 0.05), p(1.0, 0.0, -0.35));
                }
                Act::Drill => {
                    // To one count, nobody quite on it.
                    let u = 0.5 - 0.5 * ((time * 1.15 + 0.07 * (seed * 5.3).sin()) * TAU).cos();
                    let hop = (u * PI).sin();
                    s.hip = Vec3::new(0.0, r.hip.y - 0.03 - 0.05 * u + 0.05 * hop, 0.0);
                    s.body = Quat::from_rotation_x(0.03);
                    for (k, x) in [(0, 1.0f32), (1, -1.0)] {
                        s.foot[k] = Foot { at: p(x * (0.09 + 0.2 * u), SOLE + 0.06 * hop, 0.0), plant: 1.0, turn: Quat::from_rotation_y(0.2 * x), knee: heading(0.15 * x) };
                        let a = 0.25 + 2.55 * u;
                        r.reach(&mut s, k, p(x * (0.2 + 0.46 * a.sin()), 1.42 - 0.5 * a.cos(), 0.06), p(x * a.cos(), a.sin() * 0.4, -0.3));
                    }
                    look = Some(Quat::IDENTITY);
                }
                Act::Weld => {
                    let w = 0.05 * (t * 0.8).sin();
                    r.reach(&mut s, 1, p(-0.02 + w, 0.62, 0.52), rt);
                    r.reach(&mut s, 0, p(0.06, 1.06, 0.36), p(0.8, -0.8, 0.1));
                    look = Some(ypr(-0.05 + w, 0.5, 0.0));
                }
                Act::Tend => {
                    let (w, u) = ((t * 1.7).sin(), (t * 2.3 + 1.0).sin());
                    s.body = ypr(0.1 * (t * 0.4).sin(), 0.28, 0.0) * s.body;
                    r.reach(&mut s, 1, p(-0.1 + 0.07 * w, 0.2 + 0.05 * u.max(0.0), 0.56 + 0.04 * u), rt);
                    r.reach(&mut s, 0, p(0.16 + 0.05 * u, 0.22 + 0.05 * w.max(0.0), 0.5), l);
                    look = Some(ypr(0.12 * w, 0.45, 0.0));
                }
                Act::Rake => {
                    // Out quickly, back slowly.
                    let q = (t * 0.55).fract();
                    let z = if q < 0.35 { smooth(0.0, 0.35, q) } else { 1.0 - smooth(0.35, 1.0, q) } * 0.24;
                    s.body = ypr(-0.16, 0.12 + 0.35 * z, 0.0) * s.body;
                    r.reach(&mut s, 0, p(0.13, 1.18, 0.16 + z), l);
                    r.reach(&mut s, 1, p(0.01, 0.9, 0.42 + z), rt);
                    look = Some(ypr(-0.1, 0.42, 0.0));
                }
                Act::Haul(runs) => {
                    for (k, x, off) in [(0, 0.05f32, 0.0f32), (1, -0.05, 0.5)] {
                        let u = if runs { (t * 0.75 + off).fract() } else { 0.25 + off * 0.5 };
                        // Down with the rope, then up free of it.
                        let (y, z) = if u < 0.58 { (1.78 - 0.72 * smooth(0.0, 0.58, u), 0.27) } else { (1.06 + 0.72 * smooth(0.58, 1.0, u), 0.27 + 0.12 * ((u - 0.58) / 0.42 * PI).sin()) };
                        r.reach(&mut s, k, p(x, y, z), p(x * 14.0, -0.8, -0.2));
                    }
                    s.hip.y -= if runs { 0.03 + 0.02 * (t * 0.75 * TAU * 2.0).sin() } else { 0.0 };
                    look = Some(ypr(0.0, -0.5, 0.0));
                }
                Act::Salute => {
                    r.reach(&mut s, 1, p(-0.1, 1.66, 0.13), p(-1.0, -0.25, 0.1));
                    look = Some(ypr(0.0, -0.18, 0.0));
                }
                Act::Mend => {
                    let turn = t * 2.6;
                    let rest = smooth(0.55, 0.7, (t * 0.13).fract()) * (1.0 - smooth(0.93, 1.0, (t * 0.13).fract()));
                    s.body = ypr(0.08 * (t * 0.7).sin(), 0.2 - 0.1 * rest, 0.0) * s.body;
                    r.reach(&mut s, 0, p(0.13, 1.12 + 0.03 * (t * 0.9).sin(), 0.46), l);
                    r.reach(&mut s, 1, p(-0.06 + 0.07 * turn.sin() * (1.0 - rest), 1.18 + 0.08 * turn.cos() * (1.0 - rest) - 0.2 * rest, 0.47 - 0.16 * rest), rt);
                    look = Some(ypr(0.1 * (t * 0.5).sin(), 0.32, 0.0));
                }
                Act::Tally => {
                    let write = (t * 0.21).fract() < 0.55;
                    r.reach(&mut s, 0, p(0.1, 1.12, 0.3), l);
                    if write {
                        r.reach(&mut s, 1, p(-0.02 + 0.03 * (t * 5.0).sin(), 1.17 + 0.012 * (t * 11.0).sin(), 0.3), rt);
                    } else {
                        r.reach(&mut s, 1, p(-0.3, 1.32, 0.46), rt);
                    }
                    look = Some(if write { ypr(0.08, 0.55, 0.0) } else { ypr(-0.35, 0.0, 0.0) });
                }
                Act::Talk => {
                    let say = smooth(0.1, 0.5, (t * 0.35).sin());
                    r.reach(&mut s, 1, p(-0.25 + 0.06 * (t * 2.3).sin() * say, 1.0 + 0.24 * say + 0.05 * (t * 3.7).sin() * say, 0.24 + 0.12 * say), rt);
                    if (seed * 5.1).fract() < 0.5 {
                        r.reach(&mut s, 0, p(0.2, 0.97, 0.05), p(1.0, 0.0, -0.35));
                    } else {
                        r.reach(&mut s, 0, p(0.24, 1.0 + 0.16 * say * (t * 1.9).cos(), 0.22 + 0.1 * say), l);
                    }
                }
                Act::Warm(h) => {
                    let rub = 0.03 * (t * 6.0).sin() * smooth(0.2, 0.5, (t * 0.27).sin());
                    r.reach(&mut s, 0, p(0.09 - rub.abs(), h + 0.42, 0.44 + rub), l);
                    r.reach(&mut s, 1, p(-0.09 + rub.abs(), h + 0.42, 0.44 - rub), rt);
                    look = Some(ypr(0.35 * drift(t * 0.7, seed), 0.24, 0.0));
                }
                Act::Eat(h) => {
                    let up = smooth(0.62, 0.76, (t * 0.14).fract()) * (1.0 - smooth(0.9, 1.0, (t * 0.14).fract()));
                    r.reach(&mut s, 0, p(0.16, h + 0.24, 0.3), l);
                    r.reach(&mut s, 1, p(-0.13 + 0.1 * up, h + 0.3 + 0.4 * up, 0.34 - 0.1 * up), rt);
                    look = Some(ypr(0.4 * drift(t * 0.6, seed) * (1.0 - up), 0.12 - 0.22 * up, 0.0));
                }
            }
        }
        if let Some(q) = look {
            s.head = s.head.slerp(q, 0.85 * (1.0 - self.go));
        }
        // From one job to the next without a jerk.
        let now = [s.arm[0], s.arm[1], s.fore[0], s.fore[1]];
        let was = self.held.unwrap_or(now);
        let quick = k(if self.go > 0.4 && !on { 14.0 } else { 9.0 });
        let held: [Quat; 4] = std::array::from_fn(|i| was[i].slerp(now[i], quick));
        self.held = Some(held);
        (s.arm, s.fore) = ([held[0], held[1]], [held[2], held[3]]);
        Pose::solve(r, &s, false)
    }

    fn live(&mut self, r: &Rig, d: &Doing, time: f32, dt: f32) -> Stance {
        let seed = (d.id % 977) as f32 * 0.713;
        let dt = dt.max(1e-3);
        if self.stance.is_none() {
            self.phase = (seed * 0.37).fract();
        }
        // Speeds and strides in the figure's own metres: a bigger figure
        // takes longer steps.
        let gone = std::mem::take(&mut self.gone) / d.scale.max(0.1);
        ease(&mut self.speed, (gone / dt).min(9.0), dt * 9.0);
        let moving = self.speed > 0.3;
        let v = self.speed;
        let run = smooth(2.1, 3.3, v);
        // Ground covered by a planted foot, share of the stride it is down,
        // and so the length of a whole stride: the feet never slide.
        let reach = (0.42 + 0.3 * v).min(0.8 - 0.02 * run) * if r.robe { 0.62 } else { 1.0 };
        let down = 0.62 - 0.27 * smooth(1.2, 3.6, v);
        let stride = reach / down;
        self.phase += gone / stride;

        let aim = d.aim.map(|a| wrap(a - d.rot));
        let shooting = d.fired < 2.4;
        let ready = aim.is_some_and(|a| a.abs() < 1.5) && (shooting || !moving);
        let armed = !matches!(r.hold, Hold::Tool | Hold::Pair);
        let prone = !moving && !d.dug && !d.swim && armed && (d.pinned || d.sniper && (ready || d.fired < 7.0));
        let duck = d.hit < 3.0 || d.pinned;
        let kneel = !moving && !d.dug && !d.swim && !prone && !d.busy && (d.pinned || duck || armed && ready && (d.id % 5) < 3);
        let k = |s: f32| (dt * s).min(1.0);
        ease(&mut self.go, if moving { smooth(0.2, 1.0, v) } else { 0.0 }, k(9.0));
        ease(&mut self.kneel, f32::from(u8::from(if r.crew { !moving } else { kneel })), k(if r.crew { 5.0 } else { 7.0 }));
        ease(&mut self.prone, f32::from(u8::from(prone)), k(if moving { 7.0 } else { 4.5 }));
        ease(&mut self.swim, f32::from(u8::from(d.swim)), k(3.5));
        ease(&mut self.raise, f32::from(u8::from(ready)), k(9.0));
        ease(&mut self.low, if d.busy || r.crew { 0.0 } else if duck { 1.0 } else if ready { 0.4 } else { 0.0 }, k(5.0));
        let limit = if self.prone > 0.3 { 0.14 } else if moving { 0.75 } else { 0.95 };
        ease(&mut self.twist, if ready && !r.crew { aim.unwrap_or(0.0).clamp(-limit, limit) } else { 0.0 }, k(8.0));
        // Shuffling round on the spot.
        let turning = wrap(d.rot - self.rot).abs() / dt > 0.5 && self.stance.is_some();
        self.rot = d.rot;
        ease(&mut self.step, f32::from(u8::from(turning && !moving)), k(6.0));
        if self.step > 0.05 && !moving {
            self.phase += dt * 1.7;
        }
        self.phase = self.phase.rem_euclid(1.0);
        let ph = self.phase;

        // Standing about: breath, weight from foot to foot, a look around.
        let calm = 1.0 - self.raise;
        let breath = (time * 1.7 + seed).sin();
        let shift = drift(time * 0.9, seed);
        let look = (drift(time * 0.8, seed + 9.0) * 1.5).clamp(-1.0, 1.0) * r.look;
        let mut s = Stance::rest(r);
        let deep = (r.hip.y / 0.92).min(1.0);
        s.hip += Vec3::new(shift * 0.028 * calm, breath * 0.0035 - shift.abs() * 0.008, 0.0);
        s.body = ypr(shift * 0.06 * calm, breath * 0.011, -shift * 0.03 * calm);
        s.head = ypr(look * 0.55 * calm, 0.02 + breath * 0.006, 0.0);
        let slack = match r.hold {
            Hold::Gun => 0.3,
            Hold::Scope => 0.62,
            Hold::Tube => 0.05,
            _ => 0.0,
        };
        let sag = if r.hold == Hold::Scope { -0.05 } else { 0.0 };
        s.arms = ypr(shift * 0.08 * calm, slack + breath * 0.016, 0.0);
        s.lift = Vec3::Y * (sag + breath * 0.003);
        s.arm = [ypr(0.0, shift * 0.05 + breath * 0.012, 0.0), ypr(0.0, shift * -0.04 + breath * 0.012, 0.0)];
        // Knees bent, back rounded: under fire, or braced to shoot.
        let mut crouch = s;
        crouch.hip.y -= 0.2 * deep;
        crouch.hip.z -= 0.05;
        crouch.body = ypr(0.0, 0.24, 0.0) * crouch.body;
        crouch.head = ypr(look * 0.3 * calm, 0.02, 0.0);
        for (k, z) in [(0, 0.05), (1, -0.07)] {
            crouch.foot[k].at.z += z;
        }
        s = s.mix(crouch, self.low * if d.dug { 0.4 } else { 1.0 });

        if self.go > 0.002 {
            s = s.mix(self.striding(r, ph, reach, down, run, shift), self.go);
        }
        let step = self.step * (1.0 - self.go);
        if step > 0.01 {
            s = s.mix(self.striding(r, ph, 0.08, 0.6, 0.0, 0.0), step * 0.8);
        }
        if d.busy && !moving {
            let beat = (time * 4.6 + seed).sin();
            s.hip.y -= 0.07;
            s.body = ypr(0.12 * beat, 0.34 + 0.1 * beat, 0.0);
            s.head = ypr(0.0, 0.42, 0.0);
            s.arms = ypr(0.12 * beat, 0.42 + 0.25 * beat, 0.0);
            s.arm = [ypr(0.0, -0.22 + 0.06 * beat, 0.0), ypr(0.0, -0.3 + 0.36 * beat, 0.0)];
            s.fore = [ypr(0.0, -0.7, 0.0), ypr(0.0, -0.8 - 0.2 * beat, 0.0)];
        }
        if self.kneel > 0.002 {
            let mut kn = if r.crew { Stance::rest(r) } else { Stance::kneel(r) };
            if !r.crew {
                kn.hip.y += breath * 0.003;
                kn.arms = s.arms;
                kn.lift = s.lift;
                kn.arm = s.arm;
                kn.head = ypr(look * 0.4 * calm, 0.04, 0.0);
            } else {
                kn.body = Quat::from_rotation_x(breath * 0.012);
                kn.arm = [ypr(0.0, breath * -0.01, 0.0), ypr(0.0, breath * -0.012, 0.0)];
                // A mortar crew drops the round in and ducks away from it.
                let t = d.fired;
                if t < 1.2 && r.swing[1] < 1.0 {
                    let away = smooth(0.0, 0.12, t) * (1.0 - smooth(0.6, 1.2, t));
                    kn.body = ypr(0.0, 0.2 * away, 0.0);
                    kn.arm[1] = ypr(0.0, 0.55 * away, 0.0);
                }
            }
            s = s.mix(kn, self.kneel);
        }

        // Weapon up, shoulders and head round to the target.
        let up = self.raise;
        if armed {
            let (p, y) = match r.hold {
                Hold::Gun => (-0.15, 0.075),
                Hold::Scope => (0.0, 0.0),
                _ => (0.02, 0.0),
            };
            s.arms = s.arms.slerp(ypr(0.0, p, 0.0), up);
            s.lift = s.lift.lerp(Vec3::new(0.0, y, 0.0), up);
            s.head = s.head.slerp(ypr(0.0, 0.06, if r.hold == Hold::Gun { -0.14 } else { 0.0 }), up);
        }
        let hips = self.twist.clamp(-0.65, 0.65) * 0.72;
        s.body = Quat::from_rotation_y(hips) * s.body;
        s.arms = Quat::from_rotation_y(self.twist) * s.arms;
        s.head = Quat::from_rotation_y(self.twist) * s.head;
        if self.prone > 0.002 {
            let mut p = Stance::prone(r);
            p.arms = Quat::from_rotation_y(self.twist) * ypr(0.0, breath * 0.004, 0.0) * p.arms;
            p.head = Quat::from_rotation_y(self.twist) * p.head;
            if !ready {
                // Head down while the shells come in.
                p.head = ypr(0.0, 0.3, 0.0);
            }
            s = s.mix(p, smooth(0.0, 1.0, self.prone));
        }
        if self.swim > 0.002 {
            let mut w = Stance::afloat(r, self.go, time, seed);
            w.head = ypr(self.twist + look * 0.5 * calm, 0.02, 0.0);
            w.arms = ypr(self.twist, -0.1, 0.0);
            s = s.mix(w, smooth(0.0, 1.0, self.swim));
        }

        // Recoil.
        if d.fired < 0.7 && !r.crew {
            let (kick, len) = match r.hold {
                Hold::Tube => (2.6, 0.5),
                Hold::Scope => (2.0, 0.35),
                _ => (1.0, 0.16),
            };
            let q = (1.0 - d.fired / len).max(0.0);
            let q = q * q * kick;
            let back = Quat::from_rotation_y(self.twist) * Vec3::NEG_Z;
            s.lift += back * 0.028 * q + Vec3::Y * 0.004 * q;
            s.arms = Quat::from_rotation_y(self.twist) * Quat::from_rotation_x(-0.035 * q) * Quat::from_rotation_y(-self.twist) * s.arms;
            s.hip += back * 0.01 * q * (1.0 - self.prone);
            s.body = Quat::from_rotation_x(-0.022 * q * (1.0 - self.prone)) * s.body;
        }
        self.stance = Some(s);
        s
    }

    /// One moment of the walk or the run.
    fn striding(&self, r: &Rig, ph: f32, reach: f32, down: f32, run: f32, shift: f32) -> Stance {
        let mut s = Stance::rest(r);
        let wave = |k: f32, off: f32| ((ph * k + off) * TAU).cos();
        // Highest over a straight leg when walking, in the air when running.
        let bob = wave(2.0, -0.5) * 0.017 * (1.0 - run) - wave(2.0, -0.3) * 0.034 * run;
        let sway = (ph * TAU).sin();
        s.hip = Vec3::new(sway * (0.024 - 0.012 * run), r.hip.y.clamp(0.9, 0.93) - 0.04 - 0.028 * run - 0.09 * self.low * (1.0 - 0.3 * run) + bob, 0.02 + 0.03 * run);
        let lean = r.lean.min(0.18) + 0.03 + 0.15 * run + 0.16 * self.low - r.lean;
        let yaw = -0.09 * wave(1.0, 0.0) * (1.0 + 0.5 * run);
        s.body = ypr(yaw, lean + 0.02 * wave(2.0, 0.1) * run, 0.025 * sway);
        s.head = ypr(yaw * -0.2 + shift * 0.15 * (1.0 - run), 0.03 + 0.03 * run, 0.0);
        for k in 0..2 {
            let x = if k == 0 { 1.0 } else { -1.0 };
            let p = (ph + k as f32 * 0.5).fract();
            let (front, back) = (reach * 0.4, reach * -0.6);
            let (z, lift) = if p < down {
                (front - reach * p / down, 0.0)
            } else {
                // Forward through the air, leaving and landing with the ground.
                let q = (p - down) / (1.0 - down);
                let m = -reach / down * (1.0 - down) * 0.7;
                let (q2, q3) = (q * q, q * q * q);
                let z = (2.0 * q3 - 3.0 * q2 + 1.0) * back + (q3 - 2.0 * q2 + q) * m + (3.0 * q2 - 2.0 * q3) * front + (q3 - q2) * m;
                (z, (PI * q.powf(0.85)).sin() * (0.05 + 0.2 * run) * if r.robe { 0.6 } else { 1.0 })
            };
            let wide = if r.robe { 0.1 } else { 0.095 - 0.025 * run };
            s.foot[k] = Foot { at: Vec3::new(x * wide, SOLE + lift, z), plant: 1.0, turn: Quat::from_rotation_y(x * 0.08), knee: heading(x * 0.12) };
            // Arms against the legs.
            let a = wave(1.0, k as f32 * 0.5);
            let still = if r.crew && k == 1 && r.swing[1] < 1.0 { 0.75 } else { 0.0 };
            s.arm[k] = ypr(0.0, a * (0.42 + 0.3 * run) * r.swing[k] - 0.18 * run * r.swing[k] + still, 0.0);
            s.fore[k] = ypr(0.0, -0.2 - 0.16 * (1.0 - a) - 1.15 * run, 0.0);
        }
        let beat = wave(2.0, -0.1);
        match r.hold {
            Hold::Gun | Hold::Scope => {
                let low = if r.hold == Hold::Scope { 0.5 } else { 0.16 };
                s.arms = ypr(yaw * 1.3 + 0.1 * run, low + 0.05 * beat * (0.4 + run), sway * 0.05 * run);
                s.lift = Vec3::new(0.0, -0.012 * beat * (0.3 + run) + if r.hold == Hold::Scope { -0.05 } else { 0.0 }, 0.0);
            }
            _ => {
                s.arms = ypr(yaw * 0.7, 0.03 * beat * (0.3 + run), sway * 0.02);
                s.lift = Vec3::Y * -0.006 * beat;
            }
        }
        s
    }
}

/* ---------- aboard ---------- */

/// Someone sitting on an edge, legs over it and nothing under the feet.
pub struct Seated {
    pub id: u32,
    /// Shoulders round to the target, the weapon down to it, and how far it
    /// is raised, 0..1.
    pub twist: f32,
    pub dip: f32,
    pub raise: f32,
    pub fired: f32,
    /// The legs trail by this much, to the left.
    pub wind: f32,
}

/// The pose, the hips at the origin.
pub fn sit(r: &Rig, d: &Seated, time: f32) -> Pose {
    let seed = (d.id % 977) as f32 * 0.713;
    let breath = (time * 1.7 + seed).sin();
    let look = (drift(time * 0.8, seed) * 1.5).clamp(-1.0, 1.0) * (1.0 - d.raise);
    let mut s = Stance::rest(r);
    s.hip = Vec3::ZERO;
    s.body = Quat::from_rotation_y(d.twist * 0.45) * Quat::from_rotation_x(0.08 + 0.1 * d.raise + breath * 0.01 - r.lean);
    s.head = ypr(look * 0.6 + d.twist, 0.12 * (1.0 - d.raise) + d.dip * 0.8, 0.0);
    let armed = !matches!(r.hold, Hold::Tool | Hold::Pair);
    let up = if armed { d.raise } else { 0.0 };
    // The weapon lies across the lap until it is needed.
    let low = ypr(0.3, 0.55 + breath * 0.012, 0.0);
    let kick = (1.0 - d.fired / 0.16).max(0.0).powi(2) * up;
    s.arms = low.slerp(ypr(d.twist, d.dip - if r.hold == Hold::Gun { 0.15 } else { 0.0 } - 0.03 * kick, 0.0), up);
    s.lift = Vec3::new(0.0, 0.07 * up, 0.0) + Quat::from_rotation_y(d.twist) * Vec3::NEG_Z * 0.028 * kick;
    s.arm = [ypr(0.0, -0.35, 0.0), ypr(0.0, -0.35, 0.0)];
    for (k, x) in [(0, 1.0f32), (1, -1.0)] {
        let sway = (time * 2.3 + seed + x).sin() * 0.02 + d.wind;
        s.foot[k] = Foot {
            at: Vec3::new(0.13 * x + sway, -0.46 + 0.03 * x, 0.37 + 0.04 * x),
            plant: 0.0,
            turn: Quat::from_rotation_y(0.15 * x) * Quat::from_rotation_x(0.3),
            knee: Vec3::new(0.18 * x, 1.0, 0.5),
        };
    }
    Pose::solve(r, &s, false)
}

/// Someone at the wheel or, `astride`, on a saddle; the hips at the origin,
/// the hands on the wheel or bar at `grip` turned by `steer`.
pub fn drive(r: &Rig, id: u32, astride: bool, grip: Vec3, steer: f32, time: f32) -> Pose {
    let seed = (id % 977) as f32 * 0.713;
    let look = (drift(time * 0.7, seed) * 1.4).clamp(-1.0, 1.0);
    let mut s = Stance::rest(r);
    s.hip = Vec3::ZERO;
    s.body = Quat::from_rotation_x(if astride { 0.16 } else { -0.06 } + 0.008 * (time * 1.7 + seed).sin() - r.lean);
    s.head = ypr(look * 0.35 + steer * 0.5, 0.04, 0.0);
    let wide = if astride { 0.3 } else { 0.16 };
    // Without elbows: straight out to the bar.
    s.arm = [ypr(0.0, -1.05, 0.0); 2];
    for (k, x) in [(0, 1.0f32), (1, -1.0)] {
        let turn = if astride { Quat::from_rotation_y(steer * 0.8) } else { Quat::from_rotation_z(-steer * 1.6) };
        r.reach(&mut s, k, grip + turn * Vec3::new(wide * x, 0.0, 0.0), Vec3::new(x * if astride { 0.7 } else { 0.4 }, -0.8, -0.3));
        let at = if astride { Vec3::new(0.19 * x, -0.42, 0.14) } else { Vec3::new(0.13 * x, -0.34, 0.5 + 0.05 * x) };
        s.foot[k] = Foot { at, plant: 0.0, turn: Quat::from_rotation_y(0.12 * x) * Quat::from_rotation_x(if astride { 0.1 } else { -0.35 }), knee: Vec3::new(0.3 * x, 1.0, 0.6) };
    }
    Pose::solve(r, &s, false)
}

/// Going down a rope: it runs past the chest, held between hands and boots.
pub fn slide(r: &Rig, id: u32, time: f32) -> Pose {
    let seed = (id % 977) as f32 * 0.713;
    let swing = (time * 3.1 + seed).sin() * 0.05;
    let mut s = Stance::rest(r);
    s.hip = Vec3::new(0.0, 0.92, -0.2);
    s.body = Quat::from_rotation_x(-0.06 - r.lean) * Quat::from_rotation_y(swing);
    s.head = ypr(swing, 0.35, 0.0);
    s.arms = ypr(0.12, -1.15, 0.0);
    s.lift = Vec3::new(0.0, 0.05, 0.02);
    s.arm = [ypr(0.0, -2.3, -0.15), ypr(0.0, -2.1, 0.15)];
    for (k, x) in [(0, 1.0f32), (1, -1.0)] {
        s.foot[k] = Foot { at: Vec3::new(0.05 * x, 0.24 + 0.05 * x, 0.02 + 0.06 * x), plant: 0.0, turn: Quat::from_rotation_y(0.4 * x) * Quat::from_rotation_x(0.35), knee: Vec3::new(0.35 * x, 0.2, 1.0) };
    }
    Pose::solve(r, &s, false)
}

/* ---------- falling ---------- */

/// How long the dead lie before they sink away, how long that takes, and
/// how many there may be.
const LIE: f32 = 26.0;
const SINK: f32 = 5.0;
const MOST: usize = 64;

/// Someone who has been killed.
pub struct Fallen {
    pub model: usize,
    pub owner: usize,
    pub faction: Option<String>,
    at: Vec3,
    pub rot: f32,
    /// Slope of the ground it lies on.
    tilt: Quat,
    scale: f32,
    age: f32,
    /// Poses on the way down and when each is reached.
    keys: Vec<(f32, Stance)>,
    /// Ground speed and climb of someone thrown, and the spin.
    throw: Option<(Vec3, Vec3, f32)>,
    slung: bool,
    thud: bool,
}

/// What killed someone: the ground direction it pushed them and how hard.
#[derive(Clone, Copy)]
pub struct Blow {
    pub dir: Option<(f32, f32)>,
    pub blast: bool,
    /// Seconds before the shot gets there on screen.
    pub wait: f32,
}

/// Whether a kind of damage throws people about.
pub fn throws(k: DamageKind) -> bool {
    use DamageKind as D;
    matches!(k, D::Cannon | D::Missile | D::Arty | D::Rocket | D::Bomb | D::Kamikaze | D::Thermo | D::Charge)
}

impl Fallen {
    /// Someone at `at` (feet), facing `rot`, last seen in `g`'s pose, dies.
    #[allow(clippy::too_many_arguments)]
    pub fn new(g: &Gait, id: u32, at: Vec3, rot: f32, scale: f32, owner: usize, faction: Option<String>, blow: Blow, ground: impl Fn(f32, f32) -> f32) -> Option<Fallen> {
        let r = rig(g.model)?;
        let from = g.stance?;
        let h = |k: u32| {
            let mut v = id.wrapping_mul(0x9E37_79B1) ^ k.wrapping_mul(0x85EB_CA6B);
            v = (v ^ (v >> 15)).wrapping_mul(0x2C1B_3C6D);
            ((v ^ (v >> 13)) >> 8) as f32 / (1u32 << 24) as f32
        };
        let push = blow.dir.map_or(h(1) * TAU, |(x, z)| x.atan2(z));
        let rel = wrap(push - rot);
        let mirror = if h(2) < 0.5 { 1.0 } else { -1.0 };
        // Bulk on the back keeps the chest off the ground.
        let back = |arms: f32| {
            let spine = Quat::from_rotation_x(-1.5 + 0.9 * r.pack);
            let up = 0.3 + 0.35 * h(3);
            let mut s = Stance::lying(r, Vec3::new(0.0, 0.13, -0.42), spine, [(Vec3::new(0.17, -0.78, 0.0), 0.7), (Vec3::new(-0.13, -0.78 + up, 0.04), -0.35)]);
            s.arms = s.body * Quat::from_rotation_x(arms);
            s.head = s.body * ypr(0.6 * mirror, 0.05, 0.0);
            s.arm = [ypr(0.0, 0.35, 0.9), ypr(0.0, 0.45, -0.7)];
            s
        };
        let front = || {
            let spine = Quat::from_rotation_x(1.5) * Quat::from_rotation_y(r_turn(r));
            let mut s = Stance::lying(r, Vec3::new(0.0, 0.135, 0.34), spine, [(Vec3::new(0.2, -0.78, 0.0), 1.1), (Vec3::new(-0.17, -0.62 - 0.12 * h(4), -0.02), -1.2)]);
            // Legs flat, a knee out to the side.
            s.foot[0].knee = spine * Vec3::new(1.0, 0.0, 0.1);
            s.foot[1].knee = spine * Vec3::new(-1.0, 0.0, 0.1);
            s.arms = s.body * Quat::from_rotation_x(-1.62);
            s.lift = Vec3::Y * 0.05;
            s.head = s.body * ypr(1.0 * mirror, 0.05, 0.0);
            s.arm = [ypr(0.0, -1.9 - h(5) * 0.6, 0.5), ypr(0.0, -0.3 - h(6), -0.4)];
            s
        };
        // Onto the side it is pushed to, legs drawn up.
        let side = |to: f32| {
            let spine = Quat::from_rotation_z(-1.45 * to) * Quat::from_rotation_y(-0.35 * to) * Quat::from_rotation_x(0.25);
            let (a, b) = (0.12 + 0.2 * h(7), 0.05 + 0.15 * h(8));
            let mut s = Stance::lying(r, Vec3::new(0.32 * to, 0.17, 0.0), spine, [(Vec3::new(0.08, -0.66, a - 0.1), 0.15), (Vec3::new(-0.08, -0.6, b - 0.22), -0.15)]);
            s.arms = s.body * Quat::from_rotation_x(0.55);
            s.head = s.body * ypr(0.0, 0.25, 0.1 * to);
            s.arm = [ypr(0.0, -0.7, 0.1), ypr(0.0, -0.4, -0.1)];
            s
        };
        let mut keys = vec![(blow.wait, from)];
        let mut throw = None;
        let t0 = blow.wait;
        if blow.blast {
            // Off the feet, over, and down hard.
            let far = 1.6 + 2.2 * h(9);
            let air = 0.55 + 0.2 * h(10);
            let dir = Vec3::new(rel.sin(), 0.0, rel.cos());
            let mut fly = from;
            fly.hip.y = 0.95;
            fly.arm = [ypr(0.0, -1.5, 1.1), ypr(0.0, -0.8, -1.2)];
            fly.arms = fly.body * Quat::from_rotation_x(-0.9);
            for (k, f) in fly.foot.iter_mut().enumerate() {
                let x = if k == 0 { 1.0 } else { -1.0 };
                *f = Foot { at: fly.hip + Vec3::new(0.3 * x, -0.62, 0.16 * x), plant: 0.0, turn: Quat::from_rotation_y(0.4 * x), knee: Vec3::new(0.4 * x, 0.0, 1.0) };
            }
            let ahead = rel.cos() > -0.15;
            keys.push((t0 + air * 0.35, fly));
            keys.push((t0 + air, if ahead { front() } else { back(-1.5) }));
            // Turns over in the air, sometimes the whole way round.
            let spin = if h(11) < 0.35 { TAU * if ahead { 1.0 } else { -1.0 } } else { 0.0 };
            throw = Some((dir * far / air, Vec3::Y * (0.8 + 0.7 * h(12)), spin));
            keys.push((t0 + air + 0.22, keys[keys.len() - 1].1));
        } else {
            let c = rel.cos();
            let pick = h(13);
            if c < -0.45 {
                // Shot from the front.
                if pick < 0.6 {
                    let mut stagger = from;
                    stagger.hip += Vec3::new(0.04 * mirror, -0.07, -0.16);
                    stagger.body = ypr(0.35 * mirror, -0.28, 0.0) * from.body;
                    stagger.arms = ypr(0.4 * mirror, -0.5, 0.0) * from.arms;
                    stagger.head = ypr(0.0, -0.3, 0.0) * from.head;
                    stagger.foot[1].at += Vec3::new(-0.05, 0.02, -0.2);
                    keys.push((t0 + 0.2, stagger));
                    keys.push((t0 + 0.85, back(if h(14) < 0.6 { 1.35 } else { -1.45 })));
                } else {
                    keys.push((t0 + 0.42, buckle(r, 0.15 * mirror)));
                    keys.push((t0 + 1.05, if pick < 0.8 { front() } else { side(mirror) }));
                }
            } else if c > 0.55 {
                if pick < 0.5 {
                    keys.push((t0 + 0.38, buckle(r, 0.0)));
                    keys.push((t0 + 0.9, front()));
                } else {
                    keys.push((t0 + 0.8, front()));
                }
            } else {
                let to = rel.sin().signum();
                if pick < 0.45 {
                    keys.push((t0 + 0.36, buckle(r, 0.25 * to)));
                }
                keys.push((t0 + 0.95, side(to)));
            }
        }
        // The body lies along the ground, not through a slope.
        let end = throw.map_or(Vec3::ZERO, |(v, _, _)| v * (keys[2].0 - t0));
        let mut fell = Fallen { model: g.model, owner, faction, at, rot, tilt: Quat::IDENTITY, scale, age: 0.0, keys, throw, slung: r.crew && g.kneel < 0.45, thud: false };
        let p = fell.at + Quat::from_rotation_y(rot) * end * scale;
        let e = 0.8;
        let n = Vec3::new(ground(p.x - e, p.z) - ground(p.x + e, p.z), 2.0 * e, ground(p.x, p.z - e) - ground(p.x, p.z + e)).normalize_or(Vec3::Y);
        if n.y > 0.6 {
            fell.tilt = Quat::from_rotation_arc(Vec3::Y, n);
        }
        Some(fell)
    }

    fn down(&self) -> f32 {
        self.keys.last().map_or(0.0, |k| k.0)
    }

    /// Where to draw it and how, on ground of this height.
    pub fn frame(&self, ground: impl Fn(f32, f32) -> f32) -> Option<(Mat4, Pose)> {
        let r = rig(self.model)?;
        let t = self.age;
        let i = self.keys.iter().rposition(|k| k.0 <= t).unwrap_or(0);
        let (t0, a) = self.keys[i];
        let mut s = a;
        if let Some(&(t1, b)) = self.keys.get(i + 1) {
            let k = ((t - t0) / (t1 - t0).max(0.01)).clamp(0.0, 1.0);
            // Slow to go, fast to land, the way things topple.
            let last = i + 2 >= self.keys.len();
            s = a.mix(b, if self.throw.is_some() { smooth(0.0, 1.0, k) } else if last { k.powf(1.9) } else { k * (2.0 - k) });
        }
        let since = t - self.down();
        if (0.0..0.24).contains(&since) && self.throw.is_none() {
            // A small bounce as it lands.
            s.hip.y += (since / 0.24 * PI).sin() * 0.035;
        }
        let mut p = self.at;
        let mut turn = Quat::IDENTITY;
        if let Some((v, up, spin)) = self.throw {
            let t0 = self.keys[0].0;
            let air = self.keys[2].0 - t0;
            let q = ((t - t0) / air).max(0.0);
            // Skids a little where it comes down.
            let slide = 1.0 - (-(q - 1.0).max(0.0) * air * 9.0).exp();
            p += Quat::from_rotation_y(self.rot) * (v * air * (q.min(1.0) + 0.09 * slide)) * self.scale;
            if q < 1.0 {
                p.y = p.y.max(ground(p.x, p.z)) + (q * PI).sin() * up.y * self.scale;
                turn = Quat::from_axis_angle(Vec3::X, smooth(0.0, 1.0, q) * spin);
            } else {
                p.y = ground(p.x, p.z);
            }
        }
        let lying = smooth(self.down() - 0.3, self.down(), t);
        p.y -= smooth(0.0, 1.0, (t - self.down() - LIE) / SINK) * 0.75 * self.scale;
        let mid = Vec3::Y * 0.7 * (1.0 - lying);
        let base = Mat4::from_translation(p)
            * Mat4::from_quat(Quat::IDENTITY.slerp(self.tilt, lying) * Quat::from_rotation_y(self.rot))
            * Mat4::from_scale(Vec3::splat(self.scale))
            * Mat4::from_translation(mid)
            * Mat4::from_quat(turn)
            * Mat4::from_translation(-mid);
        Some((base, Pose::solve(r, &s, r.crew && !self.slung)))
    }

    /// Where it is now, for the fog of war.
    pub fn place(&self) -> Vec3 {
        self.at
    }
}

/// Knees giving way: sinking on to them with the weapon dropping.
fn buckle(r: &Rig, lean: f32) -> Stance {
    let mut s = Stance::kneel(r);
    s.hip = Vec3::new(lean * 0.4, 0.5, 0.05);
    s.body = ypr(0.0, 0.3 - r.lean, -lean);
    s.arms = ypr(0.2, 0.75, 0.0);
    s.lift = Vec3::Y * -0.02;
    s.head = ypr(0.0, 0.55, -lean);
    s.arm = [ypr(0.0, -0.25, 0.1), ypr(0.0, -0.15, -0.1)];
    s.foot[0] = Foot { at: Vec3::new(0.14, 0.155, -0.36), plant: 0.0, turn: Quat::from_rotation_y(0.2), knee: Vec3::new(0.25, -0.6, 1.0) };
    s.foot[1].at.z = -0.4;
    s
}

fn r_turn(r: &Rig) -> f32 {
    if r.hold == Hold::Pair { 0.0 } else { 0.3 }
}

/// Everyone lying on the field.
#[derive(Default)]
pub struct Bodies(Vec<Fallen>);

impl Bodies {
    pub fn add(&mut self, f: Fallen) {
        // Too many: the oldest still lying starts to go.
        let lying = self.0.iter().filter(|b| b.age < b.down() + LIE).count();
        if lying >= MOST {
            if let Some(b) = self.0.iter_mut().find(|b| b.age < b.down() + LIE) {
                b.age = b.down() + LIE;
            }
        }
        self.0.push(f);
    }

    /// Time passes. Calls `thud` where someone has just hit the ground.
    pub fn update(&mut self, dt: f32, mut thud: impl FnMut(Vec3, bool)) {
        for b in &mut self.0 {
            b.age += dt;
            let hit = b.keys.get(if b.throw.is_some() { 2 } else { b.keys.len() - 1 }).map_or(0.0, |k| k.0);
            if !b.thud && b.age >= hit {
                b.thud = true;
                let far = b.throw.map_or(Vec3::ZERO, |(v, _, _)| Quat::from_rotation_y(b.rot) * v * (hit - b.keys[0].0) * b.scale);
                thud(b.at + far, b.throw.is_some());
            }
        }
        self.0.retain(|b| b.age < b.down() + LIE + SINK);
    }

    pub fn iter(&self) -> impl Iterator<Item = &Fallen> {
        self.0.iter()
    }
    pub fn clear(&mut self) {
        self.0.clear();
    }
}
