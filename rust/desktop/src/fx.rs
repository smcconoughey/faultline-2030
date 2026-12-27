//! Battle effects: muzzle blasts, tracers and missiles in flight, hits,
//! explosions, burning wrecks and buildings, dust. The simulation resolves
//! hits instantly; here every shot flies from the muzzle and its impact plays
//! when it arrives. Fire, smoke and thrown earth are moving pictures (see
//! `books.rs`) lit by the shader, so a blast is a few good sprites and not a
//! cloud of small ones.
use crate::weather::Cover;
use faultline_core::DamageKind;
use glam::{Mat4, Vec2, Vec3};
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::sync::Arc;

pub mod battery;
mod fall;
mod sea;
mod slug;
mod walls;
pub use sea::Form;
pub use walls::{Faces, Scar};

/// One particle as the GPU draws it (64 bytes).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Sprite {
    /// Centre, size.
    pub pos: [f32; 4],
    /// Premultiplied colour: rgb*a, a (0 alpha adds light). What the shader
    /// lights or burns itself gives its own colour (or heat) and alpha.
    pub col: [f32; 4],
    /// Stretch axis for streaks (zero for billboards), kind.
    pub axis: [f32; 4],
    /// Turn, age 0-1, an extra by kind, seed 0-1 (1 more: clear of the fog of
    /// war). Weather: second axis of a flat card, noise seed.
    pub side: [f32; 4],
}

impl Sprite {
    /// Whether it is the burnt ground under a wreck.
    pub fn burnt_ground(&self) -> bool {
        (4.5..5.5).contains(&self.axis[3]) && self.side[2] == 1.0
    }
    /// Whether it lies on the ground: marks, rings and dust.
    pub fn grounded(&self) -> bool {
        let k = self.axis[3];
        (2.5..5.5).contains(&k) || (10.5..11.5).contains(&k) || (19.5..20.5).contains(&k) || (21.5..22.5).contains(&k)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    /// A billowing puff, blended over (smoke, dust).
    Smoke,
    /// Soft radial light, added (fire, glow, flash).
    Glow,
    /// Line along the velocity, added (sparks, tracers).
    Streak,
    /// Flat expanding ring on the ground.
    Ring,
    /// Flat soft disc on the ground (scorch: dark, blended; glow: added).
    Disc,
    /// A leaf tumbling through the air.
    Leaf,
    /// Burning gas going from white heat to soot (colour: heat, soot shade).
    Fire,
    /// Pressure front over the ground, drawn past small rises.
    Shock,
    /// The same standing up in the air: a thin shell facing the camera.
    Dome,
    /// A fixed line of light along the velocity, which does not move it.
    Beam,
    /// A burst off the ground, white hot to rolling soot (colour as `Fire`).
    Blast,
    /// Earth thrown up in a crown.
    Earth,
    /// A tongue of fire out of a muzzle, along the velocity; it stays put.
    Jet,
    /// A lump flying off, tumbling, coming to rest.
    Chunk,
    /// Dust racing out over the ground.
    Skirt,
    /// A column of water: its lean and height in the velocity; it stays put.
    Plume,
}

#[derive(Clone, Copy)]
struct P {
    p: Vec3,
    v: Vec3,
    age: f32,
    life: f32,
    s0: f32,
    s1: f32,
    c: [f32; 3],
    a: f32,
    kind: Kind,
    /// Upward acceleration (negative falls).
    lift: f32,
    drag: f32,
    add: bool,
    /// Shown over ground out of sight too.
    open: bool,
    seed: f32,
    /// By kind: heat left in smoke or a chunk, tongues of a flash, swirl of dust
    /// (below 0: a patch of foam, -1 a ring of it), a glow that is on water.
    x: f32,
}

/// What a shot runs into.
#[derive(Clone, Copy, PartialEq)]
pub enum Hit {
    Ground,
    Armour,
    Masonry,
    Air,
}

/// What lies underfoot.
#[derive(Clone, Copy, PartialEq)]
enum Land {
    Soil,
    Snow,
    Paved,
    Water,
}

/// A weapon going off.
#[derive(Clone, Copy)]
pub struct Volley {
    /// Muzzle, the ground under it, and where it is aimed.
    pub from: Vec3,
    pub feet: Vec3,
    pub to: Vec3,
    pub kind: DamageKind,
    pub splash: f32,
    /// Fired by someone on foot.
    pub inf: bool,
    pub hit: Hit,
    pub tracer: [f32; 3],
    /// Seconds in the air, for a round the simulation flies (0: direct fire).
    pub flight: f32,
    pub round: u32,
    /// Fired from where the player cannot see: nothing may lead back there.
    pub dark: bool,
    /// A ship it is aimed at, and the spot in her own axes.
    pub ship: Option<(u32, Vec3)>,
    /// The mark it will leave on a building.
    pub scar: Option<Scar>,
}

/// A shot in flight.
struct Shot {
    v: Volley,
    t: f32,
    dur: f32,
    /// Height of its arc as a share of the way, and how much it weaves.
    arc: f32,
    weave: f32,
    /// Its smoke trail.
    trail: u64,
    /// Rounds without tracer are not seen; a rocket without one was thrown out
    /// cold, and its motor lights a moment later.
    seen: bool,
    /// Width of its line, and its length.
    line: (f32, f32),
    /// Whether its hit shows: of a stream only some do.
    hits: bool,
}

impl Shot {
    fn at(&self, t: f32) -> Vec3 {
        let k = (t / self.dur).clamp(0.0, 1.0);
        let way = self.v.to - self.v.from;
        let side = Vec3::new(-way.z, 0.0, way.x).normalize_or(Vec3::X);
        let ph = t * 11.0 + self.trail as f32;
        let sway = (side * ph.sin() + Vec3::Y * (ph * 0.8).cos()) * self.weave * (k * (1.0 - k) * 4.0);
        self.v.from + way * k + Vec3::Y * ((k * std::f32::consts::PI).sin() * way.length() * self.arc) + sway
    }
    /// On its way from a gun the player cannot see: only the last of it shows.
    fn hidden(&self) -> bool {
        self.v.dark && (self.at(self.t) - self.v.to).length() > 15.0
    }
}

/// How a smoke trail looks: colour, strength, width new and old, seconds.
#[derive(Clone, Copy)]
struct Look {
    c: [f32; 3],
    a: f32,
    w: (f32, f32),
    life: f32,
}
const MISSILE: Look = Look { c: [0.86, 0.85, 0.83], a: 0.85, w: (0.5, 2.6), life: 4.6 };
const ROCKET: Look = Look { c: [0.80, 0.77, 0.72], a: 0.95, w: (1.0, 5.4), life: 6.5 };
const HYDRA: Look = Look { c: [0.88, 0.87, 0.85], a: 0.7, w: (0.16, 0.95), life: 1.3 };
const VAPOUR: Look = Look { c: [0.97, 0.98, 1.0], a: 0.4, w: (0.10, 0.5), life: 0.9 };
const SHELL: Look = Look { c: [0.80, 0.79, 0.78], a: 0.4, w: (0.16, 0.6), life: 1.3 };
const SOOT: Look = Look { c: [0.13, 0.12, 0.115], a: 0.85, w: (0.4, 2.0), life: 1.4 };

struct Trail {
    key: u64,
    look: Look,
    /// Where it was laid, how long ago, how far along.
    knots: Vec<(Vec3, f32, f32)>,
    seed: f32,
    open: bool,
}

/// Something that burns for a while, with smoke standing over it.
struct Burn {
    p: Vec3,
    r: f32,
    age: f32,
    life: f32,
    fire: f32,
    smoke: f32,
    seed: f32,
    /// A damaged building's: kept going by `hurt`, 0-1 how far it is up, how
    /// long since, and which fire of which building.
    kept: Option<(f32, f32, u64)>,
}

/// A damaged vehicle's smoke, which goes where it goes.
struct Limp {
    id: u32,
    p: Vec3,
    way: Vec3,
    /// 0-1, how far it is up, and how long since it was last seen hurt.
    up: f32,
    idle: f32,
    fire: f32,
    r: f32,
    air: bool,
    seed: f32,
}

impl Limp {
    /// In flight it draws a line behind it, else a column stands over it.
    fn trails(&self) -> bool {
        self.air && self.way.length_squared() > 16.0
    }
}

/// A step of something that plays out over a moment.
#[derive(Clone, Copy)]
enum Cue {
    Muzzle(Volley),
    Spark(Volley),
    Pod(Volley),
    /// The fireball rolling up into smoke.
    Soot(Vec3, f32),
    /// Ammunition going off inside a hull.
    Cook(Vec3, f32),
    /// Dust pushed out from under a building coming down, or out of the
    /// break in a tower.
    Roll(fall::Roll),
    Crack(Vec3, Vec3, f32),
    /// A pulse of microwaves passing.
    Pulse(Vec3, Vec3, f32),
}

/// A wreck left where a vehicle died: the burnt-out hull of what it was,
/// burning at first, then smouldering, then cold, and it stays on the
/// field (the oldest go once there are too many) so the ground shows where
/// the fighting was.
pub struct Wreck {
    /// Across the seat of its fire.
    pub r: f32,
    pub p: Vec3,
    pub rot: f32,
    pub age: f32,
    /// Model of the vehicle that died (`u:<id>`), drawn burnt.
    pub model: Option<String>,
    /// Turret knocked askew, radians.
    pub skew: f32,
    /// On water: how it goes under.
    sea: Option<sea::Sinking>,
    /// A salvageable scrap wreck lay here (so it goes when that is stripped).
    pub scrap: bool,
    /// Height it still has to fall (shot out of the air), and how fast.
    pub fall: f32,
    vy: f32,
    /// The way it was going then, and how fast it spins.
    way: Vec3,
    spin: f32,
    /// A turret thrown off: where it is from its ring, its flight, its tumble.
    toss: Option<(Vec3, Vec3, f32)>,
    seed: f32,
    /// The scrap it lay on is gone.
    pub spent: bool,
    /// How far it has sunk into the ground: the hull is gone at 1, the burnt
    /// patch under it at 2.
    pub sunk: f32,
}

impl Wreck {
    /// Where the turret lies from its ring, and turned how, in the hull's axes.
    pub fn turret(&self) -> Mat4 {
        match self.toss {
            Some((o, _, a)) => {
                let o = Mat4::from_rotation_y(-self.rot).transform_vector3(o);
                Mat4::from_translation(o) * Mat4::from_rotation_y(self.skew * 2.0) * Mat4::from_axis_angle(Vec3::new(0.8, 0.0, 0.6), a)
            }
            None => Mat4::from_rotation_y(self.skew) * Mat4::from_rotation_x(-0.08 * self.skew.signum()),
        }
    }
    /// How much it is still on the move, 0-1, for the upscaler.
    pub fn moving(&self) -> f32 {
        if self.fall > 0.0 || self.sea.is_some() || self.toss.is_some_and(|t| t.1 != Vec3::ZERO) || self.sunk > 0.0 && self.sunk < 1.0 { 0.8 } else { 0.0 }
    }
    /// Its own number, 0 to 1: no two break alike.
    pub fn seed(&self) -> f32 {
        self.seed
    }
    /// How high over the ground it burns: on top of a big hull, not inside it.
    fn seat(&self) -> f32 {
        0.7 + (self.r - 1.6).max(0.0) * 1.2
    }
    /// How far its nose is down and how far it leans while it falls out of the sky.
    pub fn tumble(&self) -> (f32, f32) {
        let k = (self.fall / 3.0).min(1.0);
        let dive = self.vy.atan2(self.way.length().max(5.0)).min(1.0);
        (k * dive, (self.seed - 0.5).signum() * k * (self.age * 1.3).min(1.0))
    }
}

/// Most wrecks kept on the field at once.
const MAX_WRECKS: usize = 90;
/// So many hulls stand within this distance of each other, no more.
const FEW: usize = 5;
const APART: f32 = 60.0;

/// Ground under a scorch mark or a wreck.
struct Burnt {
    p: Vec3,
    /// How far across.
    size: f32,
    /// When its mark starts to fade; under a wreck, once that has gone.
    due: f32,
    /// Whether this side saw it burn.
    seen: Option<bool>,
}

#[derive(Default)]
pub struct Fx {
    /// Where things blew up since the last frame, for the birds.
    pub bangs: Vec<Vec3>,
    parts: Vec<P>,
    shots: Vec<Shot>,
    wrecks: Vec<Wreck>,
    burns: Vec<Burn>,
    limps: Vec<Limp>,
    /// Marks on buildings, and which of those stand this frame, how sound.
    scars: Vec<Scar>,
    standing: Vec<(u32, f32)>,
    /// Where hits have thrown up dust, when and how much; and how much hung
    /// there already before the one being shown.
    stirred: Vec<(Vec3, f32, f32)>,
    murk: f32,
    /// The foot of the wall being struck: nothing lies flat up there.
    foot: Option<Vec3>,
    hulls: HashMap<u32, sea::Hull>,
    trails: Vec<Trail>,
    later: Vec<(f32, Cue)>,
    /// Drawn this frame only: what aircraft trail behind them.
    pub now: Vec<Sprite>,
    /// Light of the powers this frame, as `lights` gives it.
    pub shine: Vec<([f32; 4], [f32; 4])>,
    /// Shade under what stands on the ground this frame.
    shades: Vec<Sprite>,
    /// Burnt ground that will want its soot once the mark on it goes.
    burnt: Vec<Burnt>,
    /// The map is set after dark.
    pub night: f32,
    /// Whoever is watching strips wrecks: a hull stays while it is worth it.
    pub salvage: bool,
    seed: std::cell::Cell<u32>,
    count: u64,
    time: f32,
    eye: Vec3,
    view: Mat4,
    /// What is put out now shows over ground out of sight too (a power's own
    /// aircraft, weapons and hits).
    pub(crate) open: bool,
    /// The map, for what is underfoot, with its bare earth's colour in the air
    /// and that of whatever lies loose on it.
    pub world: Option<Arc<crate::assets3d::World>>,
    pub soil: Option<[f32; 3]>,
    pub cover: Option<(Cover, [f32; 3])>,
    /// Rotors that have stirred up the ground this frame.
    washes: u8,
}

const MAX: usize = 3600;
const WIND: Vec3 = Vec3::new(-1.05, 0.0, -0.6);

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z).normalize_or(Vec3::Z)
}
fn mul(c: [f32; 3], k: f32) -> [f32; 3] {
    c.map(|v| (v * k).min(1.0))
}
fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
}

impl Fx {
    pub(crate) fn rnd(&self, a: f32, b: f32) -> f32 {
        let s = self.seed.get().wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.seed.set(s);
        a + (b - a) * ((s >> 8) as f32 / (1u32 << 24) as f32)
    }
    fn any(&self) -> Vec3 {
        Vec3::new(self.rnd(-1.0, 1.0), self.rnd(-1.0, 1.0), self.rnd(-1.0, 1.0))
    }
    /// A random way out over the ground.
    fn out(&self) -> Vec3 {
        let a = self.rnd(0.0, TAU);
        Vec3::new(a.cos(), 0.0, a.sin())
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn emit(&mut self, kind: Kind, p: Vec3, v: Vec3, life: f32, s0: f32, s1: f32, c: [f32; 3], a: f32, lift: f32, drag: f32) {
        self.put(kind, p, v, life, s0, s1, c, a, lift, drag, 0.0);
    }
    #[allow(clippy::too_many_arguments)]
    fn put(&mut self, kind: Kind, p: Vec3, v: Vec3, life: f32, s0: f32, s1: f32, c: [f32; 3], a: f32, lift: f32, drag: f32, x: f32) {
        // The big pictures always get in.
        if self.parts.len() >= MAX + if matches!(kind, Kind::Blast | Kind::Earth | Kind::Plume) { 200 } else { 0 } {
            return;
        }
        let add = matches!(kind, Kind::Glow | Kind::Streak | Kind::Beam);
        // Many hits on one spot don't add up to a wall of smoke.
        let a = match kind {
            Kind::Smoke | Kind::Skirt => a / (1.0 + 0.5 * self.murk),
            Kind::Earth => a / (1.0 + 0.15 * self.murk),
            _ => a,
        };
        if kind == Kind::Smoke && self.murk > 0.0 && a < 0.05 {
            return;
        }
        let seed = self.rnd(0.0, 0.999);
        self.parts.push(P { p, v, age: 0.0, life: life.max(0.02), s0, s1, c, a, kind, lift, drag, add, open: self.open, seed, x });
    }
    pub(crate) fn smoke(&mut self, p: Vec3, v: Vec3, life: f32, s0: f32, s1: f32, c: [f32; 3], a: f32, lift: f32, drag: f32) {
        self.emit(Kind::Smoke, p, v, life, s0, s1, c, a, lift, drag);
    }
    pub(crate) fn glow(&mut self, p: Vec3, v: Vec3, life: f32, s0: f32, s1: f32, c: [f32; 3], a: f32) {
        self.emit(Kind::Glow, p, v, life, s0, s1, c, a, 0.0, 2.0);
    }
    pub(crate) fn star(&mut self, p: Vec3, s: f32, life: f32, c: [f32; 3]) {
        self.put(Kind::Glow, p, Vec3::ZERO, life, s, s * 1.25, [c[0] * 2.0, c[1] * 2.0, c[2] * 2.0], 0.85, 0.0, 0.0, 0.75);
    }
    pub(crate) fn burst(&mut self, p: Vec3, n: usize, sp: f32, life: f32, w: f32, c: [f32; 3], grav: f32, up: f32) {
        for _ in 0..self.few(p, n as f32) {
            let a = self.rnd(0.0, TAU);
            let h = self.rnd(-0.2, 1.0) * up + (1.0 - up) * self.rnd(-1.0, 1.0);
            let r = (1.0 - h * h).max(0.0).sqrt();
            let s = sp * self.rnd(0.4, 1.0);
            let v = Vec3::new(a.cos() * r * s, h * s, a.sin() * r * s);
            let l = life * self.rnd(0.5, 1.2);
            self.emit(Kind::Streak, p, v, l, w, w * 0.6, c, 1.0, -grav, 0.4);
        }
    }
    /// Sparks thrown mostly one way: `d` is the way, `wide` how far they stray.
    pub(crate) fn shower(&mut self, p: Vec3, d: Vec3, n: f32, sp: f32, wide: f32) {
        for _ in 0..self.few(p, n) {
            let k = self.rnd(0.25, 1.0);
            let v = (d + self.any() * wide).normalize_or(d) * sp * k;
            let (l, w) = (self.rnd(0.25, 0.7), self.rnd(0.05, 0.09));
            self.emit(Kind::Streak, p, v, l, w, w * 0.5, [1.7, 1.05, 0.42], 1.0, -19.0, 0.9);
        }
    }
    /// Lumps thrown out of a blast: `up` 0 low and wide, 1 steep. `heat` still glows.
    #[allow(clippy::too_many_arguments)]
    fn chunks(&mut self, p: Vec3, n: f32, sp: f32, up: f32, size: f32, c: [f32; 3], heat: f32) {
        for _ in 0..self.few(p, n) {
            let k = self.rnd(0.35, 1.0);
            let v = (self.out() * self.rnd(0.35, 1.1) + Vec3::Y * (self.rnd(0.4, 1.3) + up)) * sp * k;
            let (s, l) = (size * self.rnd(0.45, 1.25) * (1.2 - k * 0.4), self.rnd(1.6, 3.2));
            let c = mul(c, self.rnd(0.7, 1.15));
            self.put(Kind::Chunk, p, v, l, s, s, c, 1.0, -17.0, 0.12, heat * self.rnd(0.3, 1.0));
        }
    }
    /// Dust racing out over the ground from `r0` to `r1`, foam on water.
    fn skirt(&mut self, p: Vec3, r0: f32, r1: f32, life: f32, a: f32, c: [f32; 3]) {
        if self.at_sea(p) {
            return self.ring(p, r0, r1, life * 1.3, a);
        }
        if self.foot.is_some() {
            return;
        }
        self.emit(Kind::Skirt, p + Vec3::Y * 0.15, Vec3::ZERO, life, r0 * 2.0, r1 * 2.0, c, a, 0.0, 0.0);
    }
    /// A tongue of fire from `p` along `d`, `len` long.
    fn jet(&mut self, p: Vec3, d: Vec3, len: f32, wide: f32, life: f32, heat: f32) {
        self.emit(Kind::Jet, p, d * len, life, wide, wide, [heat, 0.0, 0.5], 1.0, 0.0, 0.0);
    }
    pub(crate) fn ground_glow(&mut self, p: Vec3, size: f32, dur: f32) {
        let p = self.foot.unwrap_or(p);
        let wet = f32::from(u8::from(self.at_sea(p)));
        self.put(Kind::Disc, p + Vec3::Y * 0.2, Vec3::ZERO, dur, size * 2.0, size * 2.6, [1.4, 0.7, 0.22], 0.6, 0.0, 0.0, wet);
        if let Some(q) = self.parts.last_mut().filter(|q| q.kind == Kind::Disc) {
            q.add = true;
        }
    }
    /// Dust still hanging round `p`: about 1 for a shell just now.
    fn murk(&self, p: Vec3) -> f32 {
        self.stirred.iter().filter(|s| (s.0 - p).length_squared() < 30.0).map(|s| s.2 * (-(self.time - s.1) / 2.4).exp()).sum()
    }
    fn stir(&mut self, p: Vec3, much: f32) {
        let time = self.time;
        self.stirred.retain(|s| time - s.1 < 8.0);
        if self.stirred.len() >= 64 {
            self.stirred.remove(0);
        }
        self.stirred.push((p, time, much));
    }
    /// How full the particle pool is, 0-1.
    pub(crate) fn load(&self) -> f32 {
        self.parts.len() as f32 / MAX as f32
    }
    /// How many times something happens that should happen `n` times on average.
    pub(crate) fn often(&self, n: f32) -> usize {
        (n + self.rnd(0.0, 1.0)) as usize
    }
    /// The same for small stuff, fewer the further off it is and the more
    /// there is going on.
    fn few(&self, p: Vec3, n: f32) -> usize {
        let d = if self.eye == Vec3::ZERO { 60.0 } else { (p - self.eye).length() };
        let far = (1.35 - d / 190.0).clamp(0.3, 1.0);
        let busy = (1.6 - self.load() * 1.5).clamp(0.2, 1.0);
        self.often(n * far * busy)
    }
    /// A ball of burning gas: `heat` 1 starts white hot, `soot` how soon it darkens.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn fire(&mut self, p: Vec3, v: Vec3, life: f32, s0: f32, s1: f32, heat: f32, soot: f32, a: f32) {
        self.emit(Kind::Fire, p, v, life, s0, s1, [heat, soot, 0.0], a, 0.8, 2.6);
    }
    /// One billow of a big fireball `across` wide: `cool` is the heat it loses
    /// in a second, on top of the first flash.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn billow(&mut self, p: Vec3, v: Vec3, life: f32, s0: f32, s1: f32, heat: f32, cool: f32, across: f32) {
        self.put(Kind::Fire, p, v, life, s0, s1, [heat, cool, -0.15], 1.0, 1.6, 2.8, 0.8 / across.max(3.0));
    }
    /// Smoke still hot inside: its folds glow for a moment.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn soot(&mut self, p: Vec3, v: Vec3, life: f32, s0: f32, s1: f32, shade: f32, a: f32, heat: f32) {
        self.put(Kind::Smoke, p, v, life, s0, s1, [shade, shade * 0.95, shade * 0.89], a, 0.5, 0.8, heat);
    }
    /// A straight line of light from `a` to `b`.
    pub(crate) fn beam(&mut self, a: Vec3, b: Vec3, w: f32, life: f32, c: [f32; 3], alpha: f32) {
        self.emit(Kind::Beam, (a + b) * 0.5, b - a, life, w, w * 0.5, c, alpha, 0.0, 0.0);
    }
    fn scorch(&mut self, p: Vec3, size: f32) {
        self.scorch_for(p, size, 600.0);
    }
    pub(crate) fn scorch_for(&mut self, p: Vec3, size: f32, life: f32) {
        if self.foot.is_some() {
            return;
        }
        // Keep persistent battle scars capped so long matches stay fast.
        let scorches = self.parts.iter().filter(|q| q.kind == Kind::Disc && !q.add).count();
        if scorches >= 260 {
            if let Some(old) = self.parts.iter().position(|q| q.kind == Kind::Disc && !q.add) {
                let at = self.parts.remove(old).p;
                if let Some(b) = self.burnt.iter_mut().find(|b| (b.p - at).length_squared() < 0.01) {
                    b.due = 0.0;
                }
            }
        }
        self.burnt.push(Burnt { p, size, due: self.time + life * 0.75, seen: None });
        self.emit(Kind::Disc, p + Vec3::Y * 0.06, Vec3::ZERO, life, size, size, [0.06, 0.05, 0.04], self.dark(0.85, 0.66), 0.0, 0.0);
    }
    /// Where soot is all that is left by now of what burnt, and how far across.
    pub fn cooled(&mut self, saw: impl Fn(Vec3) -> bool) -> Vec<(Vec3, f32)> {
        let (time, wrecks, mut out) = (self.time, &self.wrecks, Vec::new());
        self.burnt.retain_mut(|b| {
            let seen = *b.seen.get_or_insert_with(|| saw(b.p));
            let lies = b.due == f32::MAX && wrecks.iter().any(|w| (w.sunk < 1.0 || w.scrap) && (w.p - b.p).length_squared() < 1.0);
            let gone = time >= b.due || b.due == f32::MAX && !lies;
            if gone && seen {
                out.push((b.p, b.size));
            }
            !gone
        });
        out
    }
    /// A replay wound back: nothing of what burnt later is there yet.
    pub fn unburn(&mut self) {
        self.burnt.clear();
        self.wrecks.clear();
        self.parts.retain(|q| q.kind != Kind::Disc || q.add);
    }
    /// Ground a fire has gone over: black all over, no crater.
    pub(crate) fn charred(&mut self, p: Vec3, size: f32, life: f32) {
        self.scorch_for(p, size, life);
        if let Some(q) = self.parts.last_mut().filter(|q| q.kind == Kind::Disc && !q.add) {
            (q.x, q.a) = (-1.0, 0.92);
        }
    }

    /// What is underfoot at `p`, and the colour of the dust it makes.
    fn land(&self, p: Vec3) -> (Land, [f32; 3]) {
        let soil = self.soil.unwrap_or([0.55, 0.47, 0.36]);
        let Some(w) = &self.world else { return (Land::Soil, soil) };
        let h = w.height(p.x, p.z);
        let sea = w.level(p.x, p.z);
        if h <= sea && p.y < sea + 1.0 && !self.iced() {
            (Land::Water, self.spray())
        } else if p.y > h.max(sea) + 1.3 || crate::dressing::paved(w, p.x, p.z) {
            (Land::Paved, [0.68, 0.655, 0.615])
        } else {
            match self.cover {
                Some((Cover::Snow, c)) => (Land::Snow, c),
                Some((Cover::Sand, c)) => (Land::Soil, mix(soil, c, 0.6)),
                Some((Cover::Ash, c)) => (Land::Soil, mix(soil, c, 0.5)),
                _ => (Land::Soil, soil),
            }
        }
    }

    /// Height of the water about `p`.
    pub(crate) fn level(&self, p: Vec3) -> f32 {
        self.world.as_ref().map_or(0.0, |w| w.level(p.x, p.z))
    }

    /// Lakes on this map are frozen over.
    pub(crate) fn iced(&self) -> bool {
        self.world.as_ref().is_some_and(|w| w.info["bio"]["ice"].as_bool() == Some(true))
    }

    /* ---------- weapons ---------- */

    pub fn fired(&mut self, v: Volley) {
        use DamageKind as D;
        let way = v.to - v.from;
        let (d, dist) = (way.normalize_or(Vec3::Z), way.length());
        let near = if v.dark { v.to - way.clamp_length_max(8.0) } else { v.from };
        match v.kind {
            D::Laser => return self.laser(Volley { from: near, ..v }),
            D::Emp => {
                self.crackle(near, v.to, 0.10);
                return self.impact(v, d);
            }
            _ => {}
        }
        // Quick-firing guns loose a short burst for every hit the simulation counts.
        let (n, gap, stray) = match v.kind {
            D::Bullet | D::None if v.inf => (1 + self.few(v.from, 1.0).min(2), 0.09, 0.45),
            D::Bullet | D::None => (3, 0.065, 0.6),
            D::Autocannon => (3, 0.085, 0.55),
            _ => (1, 0.0, 0.0),
        };
        for i in 0..n {
            let wait = i as f32 * gap;
            let mut v = v;
            if i > 0 {
                let off = self.any() * stray;
                v.to += v.scar.take().map_or(off, |s| off.reject_from_normalized(s.out()));
                self.later.push((wait, Cue::Muzzle(v)));
            } else {
                self.muzzle(v);
            }
            let speed = match v.kind {
                D::Bullet | D::None => 280.0,
                D::Autocannon => 230.0,
                D::Cannon => 250.0,
                D::Arty => 70.0,
                D::Missile => 72.0,
                D::Sam => 95.0,
                D::Rocket | D::Thermo => 60.0,
                D::Bomb => 40.0,
                _ => 120.0,
            };
            // Artillery and rockets fly for as long as the simulation says.
            let (dur, arc) = if v.round > 0 {
                (v.flight.max(0.1), if battery::ours(&v) { battery::arc(dist) } else if v.flight > 2.2 { (v.flight * v.flight * 2.6 / dist).clamp(0.3, 0.75) } else if v.kind == D::Arty { 0.3 } else { 0.16 })
            } else {
                ((dist / speed).max(0.03), match v.kind {
                    D::Arty => 0.25,
                    D::Missile => 0.035,
                    D::Sam => 0.06,
                    _ => 0.0,
                })
            };
            self.count += 1;
            let weave = if matches!(v.kind, D::Missile | D::Rocket) { 0.22 } else { 0.0 };
            // Not every round is a tracer.
            let seen = !matches!(v.kind, D::Bullet | D::None) || if v.inf { self.rnd(0.0, 1.0) < 0.45 } else { i != 1 };
            let line = match v.kind {
                D::Cannon => (0.3, 8.5),
                D::Autocannon => (0.17, 4.6),
                _ if v.inf => (0.075, 2.6),
                _ => (0.095, 3.4),
            };
            self.shots.push(Shot { v, t: -wait, dur, arc, weave, trail: self.count, seen, line, hits: true });
        }
        // The line of a shell hangs in the air a moment, or it is over before
        // anyone sees who shot at whom. It covers what is behind it a little,
        // so it shows on snow too.
        if v.round == 0 {
            let (w, life, a) = match v.kind {
                D::Cannon => (0.17, 0.42, 0.62),
                D::Autocannon => (0.08, 0.2, 0.4),
                _ => return,
            };
            let far = if self.eye == Vec3::ZERO { 1.0 } else { ((v.from - self.eye).length() / 100.0).clamp(1.0, 2.0) };
            let way = if v.dark { way.clamp_length_max(8.0) } else { way };
            self.put(Kind::Beam, v.to - way * 0.5, way, life, w * far, w * far * 0.5, v.tracer.map(|c| c * 0.7), a, 0.0, 0.0, 0.8);
        }
    }

    /// A shot by a helicopter's own weapons or by someone with a suppressed
    /// rifle, else as `fired`. `craft`: its guns, its pods and its shots so far.
    pub fn arms(&mut self, v: Volley, who: &str, craft: Option<([Option<[Vec3; 2]>; 2], u32)>) {
        let Some(([guns, pods], shots)) = craft else {
            return match who {
                "c_delta" | "c_seal" => self.hushed(v),
                // 140 and 152 mm: more in front of the gun, more where it lands.
                "c_embt" | "b_embt" | "r_t152" => {
                    self.long_gun(v);
                    self.fired(Volley { splash: 3.2, ..v });
                }
                "m_coil" => self.thrown(v),
                _ => self.fired(v),
            };
        };
        match (v.kind, guns, pods) {
            // Bursts of a good half second, both guns at once.
            (DamageKind::Bullet, Some(guns), _) => {
                if shots % 11 < 7 {
                    for (i, from) in guns.into_iter().enumerate() {
                        self.stream(Volley { from, scar: v.scar.filter(|_| i == 0), ..v }, 0.1, Vec3::ZERO);
                    }
                }
            }
            // Left and right in turn, from under the inner pylons.
            (DamageKind::Autocannon, _, Some(pods)) => self.fired(Volley { from: pods[shots as usize % 2], ..v }),
            // Two at a time, one from each side.
            (DamageKind::Rocket, _, Some(pods)) if v.round == 0 => {
                for (i, from) in pods.into_iter().enumerate() {
                    let k = i as f32;
                    self.rocket(Volley { from, to: v.to + self.any().with_y(0.0) * k * 1.3, splash: v.splash * (1.0 - 0.4 * k), scar: v.scar.filter(|_| i == 0), ..v }, 0.11 * k);
                }
            }
            _ => self.fired(v),
        }
    }

    /// A minigun: a thin line of rounds, one close behind the other, walking
    /// a little over the target. `secs` is how long this piece of it lasts,
    /// `drift` how fast the gun itself moves.
    pub fn stream(&mut self, v: Volley, secs: f32, drift: Vec3) {
        let way = v.to - v.from;
        let (d, dist) = (way.normalize_or(Vec3::Z), way.length());
        let dur = (dist / 260.0).max(0.03);
        let near = if self.eye == Vec3::ZERO { 60.0 } else { (v.from - self.eye).length() };
        // Far off fewer, longer and wider ones make the same line.
        let gap = if near > 70.0 { 0.022 } else { 0.014 };
        let gap = f32::max(gap, secs / 14.0);
        let n = (secs / gap).ceil().clamp(1.0, 14.0) as usize;
        let walk = |t: f32| Vec3::new((t * 7.3).sin(), 0.0, (t * 5.9).cos()) * 0.55;
        for i in 0..n {
            let wait = i as f32 * gap;
            let mut v = Volley { from: v.from + drift * wait, tracer: v.tracer.map(|c| c * 1.35), ..v };
            v.to += walk(self.time + wait) + self.any() * 0.22;
            v.scar = v.scar.take().filter(|_| i == 0);
            if i % 4 == 0 {
                self.later.push((wait, Cue::Muzzle(v)));
            }
            self.count += 1;
            self.shots.push(Shot { v, t: -wait, dur, arc: 0.0, weave: 0.0, trail: self.count, seen: true, line: (0.048 * (gap / 0.014).sqrt(), gap * 260.0 * 0.85), hits: i % 3 == 0 });
        }
        if !v.dark && self.rnd(0.0, 1.0) < 0.35 {
            self.smoke(v.from + d * 0.3, d * 1.2 + Vec3::Y * 0.3, 0.9, 0.2, 0.8, [0.8, 0.79, 0.77], 0.22, 0.2, 1.5);
        }
    }

    /// Someone firing out of a helicopter's door: a short burst with every
    /// round showing, so that it reads from the height the game is played at.
    pub fn door(&mut self, v: Volley, drift: Vec3) {
        let dur = ((v.to - v.from).length() / 200.0).max(0.04);
        // A flash of 0.18 s that goes along with the helicopter.
        for i in 0..3 {
            let wait = 0.06 * i as f32;
            self.later.push((wait, Cue::Spark(Volley { from: v.from + drift * wait, ..v })));
        }
        for i in 0..3 {
            let mut v = v;
            if i > 0 {
                v.scar = None;
                v.to += self.any() * 0.45;
            }
            self.count += 1;
            self.shots.push(Shot { v, t: -0.035 * i as f32, dur, arc: 0.0, weave: 0.0, trail: self.count, seen: true, line: (0.18, 4.5), hits: true });
        }
    }
    fn spark(&mut self, v: &Volley) {
        if v.dark {
            return;
        }
        let (d, s) = ((v.to - v.from).normalize_or(Vec3::Z), self.rnd(0.9, 1.1));
        self.jet(v.from, d, 1.2 * s, 0.55 * s, 0.065, 1.3);
        // This one also throws a little light on the hull.
        self.star(v.from + d * 0.2, 1.2 * s, 0.05, [1.0, 0.66, 0.3]);
    }

    /// A suppressed rifle: a wisp of gas, and a tracer now and then.
    pub fn hushed(&mut self, v: Volley) {
        let way = v.to - v.from;
        let (d, dur) = (way.normalize_or(Vec3::Z), (way.length() / 240.0).max(0.03));
        for i in 0..1 + self.few(v.from, 0.9).min(1) {
            let wait = i as f32 * 0.1;
            let mut v = v;
            v.tracer = v.tracer.map(|c| c * 0.55);
            if i > 0 {
                v.scar = None;
                v.to += self.any() * 0.4;
            }
            self.count += 1;
            let seen = self.rnd(0.0, 1.0) < 0.3;
            self.shots.push(Shot { v, t: -wait, dur, arc: 0.0, weave: 0.0, trail: self.count, seen, line: (0.05, 2.0), hits: true });
        }
        if !v.dark {
            self.jet(v.from, d, 0.32, 0.14, 0.04, 0.8);
            self.smoke(v.from + d * 0.15, d * 1.1 + Vec3::Y * 0.2, 0.6, 0.1, 0.45, [0.82, 0.81, 0.79], 0.2, 0.2, 1.8);
        }
    }

    /// Small unguided rockets out of a pod: a quick flame and a short thread of smoke.
    pub fn rocket(&mut self, v: Volley, wait: f32) {
        let dur = ((v.to - v.from).length() / 68.0).max(0.05);
        self.count += 1;
        self.shots.push(Shot { v, t: -wait, dur, arc: 0.012, weave: 0.12, trail: self.count, seen: true, line: (0.0, 0.0), hits: true });
        self.later.push((wait, Cue::Pod(v)));
    }

    /// The pod as one leaves it: flame and gas out of the back.
    fn pod(&mut self, v: Volley) {
        if v.dark {
            return;
        }
        let (p, d) = (v.from, (v.to - v.from).normalize_or(Vec3::Z));
        self.jet(p - d * 0.9, -d, 1.9, 0.7, 0.12, 1.2);
        self.star(p + d * 0.1, 0.9, 0.06, [1.0, 0.72, 0.38]);
        for k in 0..2 {
            let (l, s) = (self.rnd(0.6, 1.1), self.rnd(1.3, 1.9));
            self.smoke(p - d * (1.0 + k as f32 * 0.7), -d * (3.0 + 3.0 * k as f32) + self.any() * 0.4, l, 0.4, s, [0.85, 0.84, 0.81], 0.4, 0.2, 2.2);
        }
    }

    fn muzzle(&mut self, v: Volley) {
        use DamageKind as D;
        if v.dark {
            return;
        }
        if battery::ours(&v) {
            return self.heavy_shot(&v);
        }
        let (p, d) = (v.from, (v.to - v.from).normalize_or(Vec3::Z));
        let near = p.y - v.feet.y < 4.5;
        let (land, dust) = self.land(v.feet);
        match v.kind {
            D::Bullet | D::None => {
                let s = if v.inf { 0.75 } else { 1.05 } * self.rnd(0.8, 1.2);
                self.jet(p, d, s * 1.5, s * 0.8, 0.055, 1.25);
                self.star(p + d * 0.12, s, 0.05, [1.0, 0.72, 0.36]);
                if !v.inf && self.rnd(0.0, 1.0) < 0.4 {
                    self.smoke(p + d * 0.4, d * 1.6, 0.8, 0.3, 1.0, [0.82, 0.8, 0.77], 0.3, 0.3, 1.5);
                }
            }
            D::Autocannon => {
                let s = self.rnd(0.85, 1.15);
                self.jet(p, d, 2.7 * s, 1.35 * s, 0.075, 1.25);
                self.star(p + d * 0.3, 1.7 * s, 0.06, [1.0, 0.66, 0.3]);
                // Up in the air little of it, or it hides the men below.
                if near || self.rnd(0.0, 1.0) < 0.25 {
                    self.smoke(p + d * 1.0, d * 3.0 + Vec3::Y * 0.4, 1.2, 1.1, 3.0, [0.8, 0.78, 0.74], 0.3, 0.3, 2.0);
                }
                if land == Land::Water {
                    self.ground_glow(Vec3::new(p.x + d.x * 2.0, 0.0, p.z + d.z * 2.0), 2.4, 0.08);
                }
            }
            D::Cannon | D::Arty => {
                let big = if v.kind == D::Arty { 1.5 } else { 1.0 };
                self.jet(p, d, 5.0 * big, 2.6 * big, 0.17, 1.3);
                // Gas out of the sides of the muzzle brake.
                let side = Vec3::new(-d.z, 0.0, d.x).normalize_or(Vec3::X);
                for k in [-1.0, 1.0] {
                    self.jet(p - d * 0.15, (side * k + d * 0.25).normalize(), 1.8 * big, 1.1 * big, 0.11, 1.1);
                }
                self.star(p + d * 0.7 * big, 4.2 * big, 0.09, [1.0, 0.68, 0.32]);
                let grey = [0.77, 0.74, 0.69];
                for k in 0..3 {
                    let far = k as f32;
                    let (v, l) = (d * (2.5 + far * 4.0) * big + Vec3::Y * self.rnd(0.2, 0.9) + self.any() * 0.6, self.rnd(0.8, 1.4) * big);
                    let s1 = self.rnd(4.2, 5.6) * big;
                    self.put(Kind::Smoke, p + d * (0.9 + far * 1.4) * big, v, l, (2.2 + far * 0.4) * big, s1, grey, 0.34, 0.35, 2.4, 0.35);
                }
                if near {
                    // The blast slaps the ground under the barrel.
                    let q = Vec3::new(p.x + d.x * 1.6, v.feet.y, p.z + d.z * 1.6);
                    let (a, k) = match land {
                        Land::Paved => (0.45, 0.8),
                        Land::Water => (0.6, 0.8),
                        _ => (0.85, 1.0),
                    };
                    self.skirt(q, 1.3 * big, 4.8 * big * k, 0.9 * big, a * 0.8, dust);
                    self.ground_glow(q, if land == Land::Water { 4.4 } else { 3.0 } * big, 0.12);
                    for k in [-1.0, 1.0] {
                        let v = (side * k + d * self.rnd(0.1, 0.9)) * self.rnd(3.0, 5.0) + Vec3::Y * 0.5;
                        let l = self.rnd(0.8, 1.3) * big;
                        self.smoke(q + side * k * 0.9 + Vec3::Y * 0.4, v, l, 1.9 * big, 4.4 * big, dust, a * 0.42, 0.0, 2.4);
                    }
                }
            }
            D::Missile | D::Rocket | D::Sam | D::Thermo => {
                let s = match v.kind {
                    D::Rocket | D::Thermo => 1.7,
                    D::Sam => 1.3,
                    _ => 1.0,
                };
                // Everything comes out of the back.
                self.jet(p, -d, 4.4 * s, 2.1 * s, 0.17, 1.2);
                self.jet(p, d, 1.6 * s, 1.0 * s, 0.09, 1.1);
                self.star(p - d * 0.3, 2.9 * s, 0.09, [1.0, 0.7, 0.36]);
                for k in 0..3 {
                    let v = -d * (1.0 + 2.6 * k as f32) * s + self.any() * 0.8 + Vec3::Y * 0.5;
                    let (l, s1) = (self.rnd(0.9, 1.7) * s, self.rnd(3.0, 4.2) * s);
                    self.put(Kind::Smoke, p - d * (0.1 + 0.9 * k as f32) * s, v, l, 1.5 * s, s1, [0.85, 0.83, 0.8], 0.42, 0.25, 1.9, 0.3);
                }
                if near {
                    let q = Vec3::new(p.x, v.feet.y, p.z) - flat(d) * 2.0 * s;
                    self.skirt(q, 0.8 * s, 3.0 * s, 1.1, 0.5, dust);
                    if land == Land::Water {
                        self.ground_glow(q, 3.6 * s, 0.24);
                    }
                }
            }
            _ => {}
        }
    }

    /// What a shot does where it lands, having come along `d`.
    fn impact(&mut self, v: Volley, d: Vec3) {
        use DamageKind as D;
        self.murk = self.murk(v.to);
        let much = match v.kind {
            D::Bullet | D::None => 0.12,
            D::Autocannon => 0.35,
            _ => 1.0,
        };
        self.stir(v.to, much);
        self.land_on(v, d);
        (self.murk, self.foot) = (0.0, None);
    }

    fn land_on(&mut self, mut v: Volley, d: Vec3) {
        use DamageKind as D;
        if v.ship.is_some() && self.ship_under(v.to).is_none() {
            // She has moved on: it goes into the water.
            v.to.y = 0.1;
        }
        let (p, kind) = (v.to, v.kind);
        let back = -d;
        if v.hit == Hit::Air && !matches!(kind, D::Bullet | D::None | D::Laser | D::Emp) {
            return self.flak(p, match kind {
                D::Sam => 1.7,
                D::Autocannon => 0.55,
                _ => 1.25,
            });
        }
        let aboard = self.ship_under(p);
        if let Some(id) = aboard.filter(|_| !matches!(kind, D::Bullet | D::None | D::Autocannon | D::Sam | D::Emp | D::Laser)) {
            return self.holed(id, &v, p, d);
        }
        let (land, dust) = if aboard.is_some() { (Land::Paved, [0.6, 0.59, 0.57]) } else { self.land(p) };
        let up = (back * 0.5 + Vec3::Y).normalize();
        if let Some(s) = v.scar {
            self.scar(s);
        }
        // Out of the wall it struck, and the ground at the foot of that.
        let out = v.scar.map_or(back, |s| (s.out() + back * 0.4).normalize_or(back));
        self.foot = self.world.as_ref().filter(|_| v.hit == Hit::Masonry).map(|w| {
            let q = p + flat(out) * 1.2;
            q.with_y(w.height(q.x, q.z).max(0.0).min(p.y))
        });
        match kind {
            D::Bullet | D::None | D::Autocannon => {
                let auto = kind == D::Autocannon;
                let s = if auto { 1.9 } else { 1.0 };
                match v.hit {
                    Hit::Armour => {
                        self.star(p, 0.75 * s, 0.05, [1.0, 0.85, 0.6]);
                        self.shower(p, (back + Vec3::Y * 0.6).normalize(), if auto { 7.0 } else { 3.0 }, 9.0 * s.sqrt(), 0.8);
                    }
                    Hit::Masonry => {
                        let l = self.rnd(0.6, 1.0);
                        self.smoke(p, out * 2.2 + Vec3::Y * 0.4, l, 0.3 * s, 1.15 * s, [0.66, 0.63, 0.58], 0.5, -0.4, 2.2);
                        self.chunks(p, s, 4.5, 0.2, 0.1 * s, [0.5, 0.47, 0.43], 0.0);
                    }
                    _ if land == Land::Water => self.splash(p, 0.45 * s),
                    _ => {
                        // A spurt of dirt.
                        let q = Vec3::new(p.x, p.y.min(v.to.y), p.z);
                        self.emit(Kind::Earth, q, Vec3::ZERO, 0.5 * s.sqrt(), 1.5 * s, 1.7 * s, mul(dust, 0.9), 0.85, 0.0, 0.0);
                    }
                }
                if auto && land != Land::Water {
                    // Small explosive shells.
                    self.fire(p + up * 0.2, up * 0.8, 0.26, 0.9, 1.9, 1.15, 0.6, 1.0);
                    self.star(p + up * 0.2, 1.5, 0.06, [1.0, 0.72, 0.4]);
                    let l = self.rnd(0.9, 1.5);
                    self.smoke(p + up * 0.3, up * 1.3, l, 0.7, 2.0, mix([0.3, 0.29, 0.28], dust, 0.4), 0.5, 0.2, 1.4);
                }
            }
            D::Cannon if v.splash <= if v.hit == Hit::Masonry { 2.5 } else { 1.8 } => match v.hit {
                Hit::Armour => {
                    // A hard white flash, a sheet of sparks and spall, little fire.
                    self.star(p, 4.4, 0.07, [1.0, 0.92, 0.75]);
                    self.fire(p + back * 0.3, back * 2.0 + Vec3::Y, 0.42, 1.5, 3.4, 1.25, 0.5, 1.0);
                    self.shower(p, (back + Vec3::Y * 0.7).normalize(), 16.0, 22.0, 0.75);
                    self.shower(p, Vec3::Y, 7.0, 13.0, 1.2);
                    self.chunks(p, 3.0, 10.0, 0.3, 0.17, [0.2, 0.19, 0.18], 0.7);
                    self.later.push((0.12, Cue::Soot(p + Vec3::Y * 0.4, 1.35)));
                    self.ground_glow(p, 2.6, 0.16);
                    self.skirt(p, 0.8, 3.4, 0.9, 0.45, dust);
                }
                Hit::Masonry => {
                    self.star(p, 3.2, 0.06, [1.0, 0.9, 0.7]);
                    self.fire(p + out * 0.4, out * 2.0, 0.34, 1.0, 2.4, 1.1, 0.6, 1.0);
                    // Dust in one short burst out of the hole, chips a long way.
                    for k in 0..2 {
                        let v = (out + self.any() * 0.45) * (3.0 + 3.5 * k as f32) + Vec3::Y * 0.5;
                        let (l, s1) = (self.rnd(1.1, 1.9), self.rnd(2.4, 3.4));
                        self.smoke(p + out * 0.3, v, l, 1.0, s1, [0.60, 0.575, 0.53], 0.62, -0.5, 2.6);
                    }
                    self.chunks(p + out * 0.4, 9.0, 8.0, 0.1, 0.26, [0.44, 0.415, 0.38], 0.0);
                    self.shower(p, out, 5.0, 14.0, 0.9);
                }
                _ => self.fountain(p, 1.9, 0.5, land, dust),
            },
            D::Missile | D::Charge if v.splash <= 1.8 => {
                if land == Land::Water {
                    return self.fountain(p, 2.2, 1.0, land, dust);
                }
                // A shaped charge: a ball of fire, and a jet straight through.
                self.star(p, 5.4, 0.1, [1.0, 0.8, 0.5]);
                self.emit(Kind::Blast, Vec3::new(p.x, p.y - 0.5, p.z), Vec3::Y * 0.6, 0.95, 5.2, 5.6, [1.08, 0.0, 0.0], 1.0, 0.0, 0.0);
                self.jet(p, d, 4.0, 1.6, 0.13, 1.35);
                self.shower(p, up, 12.0, 17.0, 0.95);
                self.chunks(p, 5.0, 10.0, 0.4, 0.2, if v.hit == Hit::Masonry { [0.5, 0.47, 0.43] } else { [0.17, 0.16, 0.155] }, 0.8);
                self.later.push((0.32, Cue::Soot(p + Vec3::Y * 0.8, 1.9)));
                self.ground_glow(p, 3.6, 0.3);
                if v.hit == Hit::Masonry {
                    self.smoke(p + out * 0.4, out * 5.0 + Vec3::Y * 0.5, 1.6, 1.1, 3.2, [0.60, 0.575, 0.53], 0.6, -0.4, 2.5);
                }
                self.skirt(p, 1.0, 4.6, 1.1, 0.6, dust);
                self.scorch(p, 4.2);
            }
            D::Arty if battery::ours(&v) => self.heavy_hit(p, land, dust),
            D::Arty if v.hit == Hit::Masonry => self.he(p, v.splash.max(2.4), 0),
            D::Arty => self.fountain(p, v.splash.max(2.4), 1.0, land, dust),
            D::Bomb => self.he(p, v.splash.max(3.0) * 1.35, 0),
            D::Cannon | D::Missile | D::Rocket | D::Charge => self.he(p, v.splash.max(2.2), 0),
            D::Thermo => self.he(p, v.splash.max(3.0) * 1.25, 0),
            D::Sam => self.flak(p, 1.4),
            D::Kamikaze => self.drone_hit(p, v.splash.max(2.4)),
            D::Emp => {
                let r = v.splash.max(4.0);
                self.emit(Kind::Shock, p + Vec3::Y * 0.3, Vec3::ZERO, 0.5, r * 0.4, r * 2.1, [0.55, 0.78, 1.0], 0.55, 0.0, 0.0);
                self.star(p + Vec3::Y * 0.8, r * 0.7, 0.14, [0.5, 0.8, 1.5]);
                for _ in 0..self.few(p, 5.0) {
                    let o = self.out() * r * self.rnd(0.5, 1.0);
                    self.crackle(p + Vec3::Y * 0.9, p + o + Vec3::Y * 0.3, 0.09);
                }
            }
            D::Laser => {}
        }
    }

    /// A shell in the ground: earth first and foremost. `boom` 0-1 how much
    /// of a charge it carries.
    fn fountain(&mut self, p: Vec3, s: f32, boom: f32, land: Land, dust: [f32; 3]) {
        if land == Land::Water {
            if boom > 0.7 {
                return self.sea_burst(p, s * 0.9, 0);
            }
            self.star(p + Vec3::Y * 0.3, s * 1.2, 0.08, [1.0, 0.8, 0.5]);
            self.ground_glow(p, s, 0.16);
            return self.splash(p, s);
        }
        let dirt = match land {
            // Dark ground under the snow comes up with it.
            Land::Snow => mix(dust, self.soil.unwrap_or([0.4, 0.34, 0.27]), 0.35),
            Land::Paved => mul(dust, 0.85),
            _ => mul(dust, 0.82),
        };
        self.star(p + Vec3::Y * 0.3, s * (0.9 + boom * 0.9), 0.08, [1.0, 0.8, 0.5]);
        if boom > 0.7 {
            self.emit(Kind::Blast, p, Vec3::ZERO, 0.62, s * 1.7, s * 1.8, [1.05, 0.0, 0.2], 1.0, 0.0, 0.0);
            self.ground_glow(p, s, 0.22);
        }
        self.emit(Kind::Earth, p, Vec3::ZERO, 0.95 + s * 0.1, s * 3.0, s * 3.4, dirt, 1.0, 0.0, 0.0);
        self.emit(Kind::Earth, p, Vec3::ZERO, 0.75 + s * 0.08, s * 1.9, s * 2.1, mul(dirt, 0.72), 1.0, 0.0, 0.0);
        self.skirt(p, s * 0.7, s * 2.3, 1.1 + s * 0.12, 0.8, dust);
        self.chunks(p + Vec3::Y * 0.3, s * 2.6, 6.0 + s * 1.7, 0.7, 0.09 + s * 0.035, mul(dirt, 0.62), 0.0);
        if boom > 0.7 {
            self.shower(p, Vec3::Y, s * 2.0, 13.0, 0.9);
            for _ in 0..2 {
                let v = self.out() * s * 0.25 + Vec3::Y * self.rnd(0.7, 1.5);
                let (l, s1) = (self.rnd(3.2, 5.2), s * self.rnd(1.7, 2.3));
                self.smoke(p + Vec3::Y * s * 0.4, v, l, s * 1.0, s1, mix(dust, [0.3, 0.28, 0.26], 0.45), 0.5, -0.05, 0.6);
            }
        }
        self.scorch(p, s * (1.9 + boom * 0.7));
    }

    /// Bursting in the air: a dirty round puff and splinters.
    fn flak(&mut self, p: Vec3, s: f32) {
        self.star(p, s * 3.0, 0.08, [1.0, 0.85, 0.6]);
        self.fire(p, Vec3::ZERO, 0.45, s * 1.4, s * 3.2, 1.2, 0.5, 1.0);
        for _ in 0..2 {
            let (l, s1) = (self.rnd(1.9, 3.2), s * self.rnd(2.8, 3.8));
            self.put(Kind::Smoke, p + self.any() * s * 0.4, self.any() * 0.8, l, s * 1.5, s1, [0.17, 0.16, 0.155], 0.7, -0.15, 0.9, 0.7);
        }
        self.burst(p, (9.0 * s) as usize + 2, 15.0, 0.6, 0.07, [1.6, 1.0, 0.42], 12.0, 0.1);
        self.chunks(p, 2.0 * s, 8.0, -0.3, 0.14, [0.2, 0.19, 0.18], 1.0);
    }

    /// Ground high-explosive blast of size `s`; `metal` throws wreckage.
    pub fn he(&mut self, p: Vec3, s: f32, metal: usize) {
        if self.detonate(p, s, metal) {
            self.scorch(p, s * 2.5);
        }
    }

    /// A vehicle going up: the burnt ground is drawn with its wreck.
    fn wrecked(&mut self, p: Vec3, s: f32) {
        if self.detonate(p, s, 3) {
            self.burnt.push(Burnt { p, size: s * 2.5, due: f32::MAX, seen: None });
        }
    }

    /// The blast without its mark; false on water.
    fn detonate(&mut self, p: Vec3, s: f32, metal: usize) -> bool {
        let (land, dust) = self.land(p);
        if land == Land::Water {
            self.sea_burst(p, s, metal);
            return false;
        }
        self.star(p + Vec3::Y * s * 0.3, s * 2.3, 0.1, [1.0, 0.82, 0.52]);
        self.ground_glow(p, s * 1.1, 0.4);
        let life = 0.85 + s * 0.1;
        self.emit(Kind::Blast, p, Vec3::ZERO, life, s * 2.5, s * 2.8, [1.08, 0.0, 0.0], 1.0, 0.0, 0.0);
        self.later.push((life * 0.42, Cue::Soot(p + Vec3::Y * s * 0.45, s * 1.05)));
        self.emit(Kind::Earth, p, Vec3::ZERO, 0.8 + s * 0.1, s * 2.7, s * 3.0, mul(dust, 0.78), 0.95, 0.0, 0.0);
        self.skirt(p, s * 0.8, s * 2.6, 1.2 + s * 0.14, if land == Land::Paved { 0.6 } else { 0.8 }, dust);
        if s > 3.5 {
            let dim = self.dim();
            self.emit(Kind::Shock, p + Vec3::Y * 0.3, Vec3::ZERO, 0.24 + s * 0.025, s * 0.6, s * 5.0, mix(dust, [1.0; 3], 0.5).map(|c| c * dim), 0.35 * dim, 0.0, 0.0);
        }
        self.shower(p + Vec3::Y * 0.4, Vec3::Y, s * 3.0, 11.0 + s, 1.1);
        if metal > 0 {
            self.chunks(p + Vec3::Y * 0.6, metal as f32 * 2.6, 11.0, 0.7, 0.26, [0.16, 0.15, 0.145], 0.9);
        } else {
            self.chunks(p + Vec3::Y * 0.3, s * 1.8, 8.0 + s, 0.6, 0.1 + s * 0.03, mul(dust, 0.55), 0.0);
        }
        true
    }

    /// Between what it is by day and what it is by night.
    fn dark(&self, day: f32, night: f32) -> f32 {
        day + (night - day) * self.night
    }
    /// Vapour and spray have no light of their own after dark.
    fn dim(&self) -> f32 {
        self.dark(1.0, 0.3)
    }
    fn spray(&self) -> [f32; 3] {
        mix([0.93, 0.96, 0.98], [0.60, 0.65, 0.70], self.night)
    }

    /// A beam weapon: a thin white core in a blue haze, and what it burns.
    fn laser(&mut self, v: Volley) {
        let (a, b) = (v.from, v.to);
        self.beam(a, b, 0.62, 0.2, [0.22, 0.6, 1.7], 0.55);
        self.beam(a, b, 0.17, 0.17, [1.3, 2.1, 2.8], 1.0);
        if !v.dark {
            self.star(a, 1.3, 0.12, [0.5, 0.85, 1.5]);
        }
        self.star(b, 2.0, 0.14, [0.8, 1.0, 1.4]);
        self.shower(b, Vec3::Y, 7.0, 9.0, 1.2);
        self.put(Kind::Smoke, b, Vec3::Y * 0.8, 1.0, 0.5, 1.5, [0.4, 0.39, 0.38], 0.45, 0.4, 1.0, 0.8);
    }

    /// A jagged spark between two points.
    fn crackle(&mut self, a: Vec3, b: Vec3, w: f32) {
        let n = ((b - a).length() / 1.4).clamp(3.0, 9.0) as usize;
        let (mut at, l) = (a, self.rnd(0.10, 0.2));
        for i in 1..=n {
            let k = i as f32 / n as f32;
            let q = a.lerp(b, k) + if i < n { self.any() * (b - a).length() * 0.09 } else { Vec3::ZERO };
            self.beam(at, q, w * 4.0, l, [0.18, 0.42, 1.3], 0.5);
            self.beam(at, q, w, l, [1.1, 1.7, 2.8], 1.0);
            at = q;
        }
    }

    /// A microwave pulse leaving `p` along `d`: fronts of haze running out,
    /// and circuits popping where they pass.
    pub fn microwave(&mut self, p: Vec3, d: Vec3, len: f32) {
        self.star(p, 2.0, 0.14, [0.5, 0.8, 1.6]);
        for k in 0..6 {
            self.later.push((k as f32 * 0.045, Cue::Pulse(p, flat(d), len * (0.18 + 0.16 * k as f32))));
        }
    }

    fn cue(&mut self, c: Cue) {
        match c {
            Cue::Muzzle(v) => self.muzzle(v),
            Cue::Spark(v) => self.spark(&v),
            Cue::Pod(v) => self.pod(v),
            Cue::Soot(p, s) => {
                // Less its own dust.
                self.murk = (self.murk(p) - 0.9).max(0.0);
                // A small shell leaves a grey puff, a big fire brown-black smoke
                // that hangs, drawn in and clear of the ground.
                let big = ((s - 1.6) / 1.8).clamp(0.0, 1.0);
                let c = mix([0.40, 0.375, 0.35], [0.20, 0.165, 0.135], big);
                let stay = 1.7 * big * (1.3 - self.load()).clamp(0.0, 1.0);
                for k in 0..2 {
                    let v = Vec3::Y * (self.rnd(1.6, 2.7) + big) + self.out() * 0.7;
                    let (l, s1) = (self.rnd(0.9, 1.6) + s * 0.45 + stay, s * self.rnd(1.7, 2.3) * (1.0 - 0.12 * big));
                    let o = self.any() * s * 0.35 + Vec3::Y * (k as f32 * 0.35 + 0.3 * big) * s;
                    self.put(Kind::Smoke, p + o, v, l, s * 1.5, s1 * 1.25, c, (0.26 + s * 0.08).min(0.6) + 0.22 * big, 0.2, 0.7, 0.8 + 0.3 * big);
                }
                self.murk = 0.0;
            }
            Cue::Cook(p, s) => {
                let d = (Vec3::Y + self.any() * 0.35).normalize();
                self.jet(p, d, 5.0 * s, 1.9 * s, 0.34, 1.25);
                self.star(p + Vec3::Y * 0.5, 2.6 * s, 0.1, [1.0, 0.72, 0.36]);
                self.shower(p, d, 9.0, 16.0, 0.35);
                self.put(Kind::Smoke, p + d * 1.5 * s, d * 5.0, 2.0, 1.2 * s, 3.4 * s, [0.27, 0.26, 0.25], 0.6, 0.6, 1.6, 1.0);
            }
            Cue::Roll(q) => self.roll(q),
            Cue::Crack(p, out, fall) => self.crack(p, out, fall),
            Cue::Pulse(p, d, r) => {
                // An arc across the beam, 50 degrees wide.
                let at = |a: f32| p + Vec3::new(d.x * a.cos() - d.z * a.sin(), 0.0, d.x * a.sin() + d.z * a.cos()) * r;
                for i in -3..3 {
                    let k = i as f32 * 0.145;
                    let a = 1.0 - (i as f32 + 0.5).abs() * 0.24;
                    self.beam(at(k), at(k + 0.145), 0.9, 0.22, [0.25, 0.55, 1.5], 0.42 * a);
                    self.beam(at(k), at(k + 0.145), 0.14, 0.18, [0.8, 1.3, 2.2], 0.6 * a);
                }
                let q = at(self.rnd(-0.4, 0.4));
                self.crackle(q, q + self.any() * 1.6, 0.06);
            }
        }
    }

    /// Something destroyed.
    #[allow(clippy::too_many_arguments)]
    pub fn died(&mut self, p: Vec3, building: bool, infantry: bool, size: f32, rot: f32, model: Option<String>) {
        if infantry {
            // The body falls (gait.rs); its dust comes up when it lands.
            return;
        }
        if building {
            // One never drawn standing: only the dust and the fires.
            self.razed(&crate::rubble::Ruin { p, half: (size * 0.9, size * 0.9), yaw: rot, town: false, top: size, wait: 0.1, secs: 1.0 });
            return;
        }
        self.wrecked(p, size);
        if size > 3.0 {
            // Its charges go up through the hatches.
            let d = (Vec3::Y + self.any() * 0.18).normalize();
            self.jet(p + Vec3::Y * 0.8, d, size * 2.3, size * 0.75, 0.55, 1.3);
        }
        // Wheels, doors and plates that burn as they fly.
        for _ in 0..self.few(p, 3.0) {
            let v = self.out() * self.rnd(4.0, 8.0) + Vec3::Y * self.rnd(8.0, 13.0);
            let s = self.rnd(0.24, 0.42);
            self.put(Kind::Chunk, p + Vec3::Y, v, 6.0, s, s, [0.15, 0.14, 0.135], 1.0, -15.0, 0.1, 2.0);
        }
        // Its ammunition cooks off.
        let mut at = 0.35;
        for _ in 0..self.often(if size > 3.0 { 2.2 } else if size > 2.0 { 1.0 } else { 0.0 }) {
            at += self.rnd(0.15, 0.75);
            self.later.push((at, Cue::Cook(p + Vec3::Y * 1.0, self.rnd(0.7, 1.2) * size / 3.2)));
        }
        // A turret blown off its ring or askew, a hull slewed in its last
        // moment: no two wrecks lie the same.
        let skew = self.rnd(-0.9, 0.9);
        let rot = rot + self.rnd(-0.25, 0.25);
        if self.wrecks.len() >= MAX_WRECKS {
            self.wrecks.remove(0);
        }
        let toss = (self.rnd(0.0, 1.0) < 0.55).then(|| (Vec3::ZERO, self.out() * self.rnd(1.6, 3.6) + Vec3::Y * self.rnd(7.0, 11.0), 0.0));
        self.wrecks.push(Wreck { r: size * 0.65, p, rot, age: 0.0, model, skew, sea: None, scrap: false, fall: 0.0, vy: 0.0, way: Vec3::ZERO, spin: 0.0, toss, seed: self.rnd(0.0, 0.99), spent: false, sunk: 0.0 });
    }

    /// An aircraft shot down at `p`, `alt` over the ground, going `way`: it
    /// burns and falls on along its path.
    pub fn downed(&mut self, p: Vec3, alt: f32, way: Vec3, size: f32, rot: f32, model: Option<String>) {
        let way = way.clamp_length_max(18.0);
        self.star(p, size * 2.0, 0.1, [1.0, 0.82, 0.52]);
        for _ in 0..3 {
            let v = way * 0.45 + self.any() * 1.6;
            let l = self.rnd(0.55, 0.85);
            self.fire(p + self.any() * size * 0.3, v, l, size * 0.75, size * 1.7, 1.25, 0.5, 1.0);
        }
        for _ in 0..2 {
            let v = way * 0.3 + self.any() * 0.6 + Vec3::Y;
            let l = self.rnd(2.6, 3.6);
            self.soot(p + self.any() * size * 0.3, v, l, size * 0.8, size * 1.9, 0.18, 0.75, 1.1);
        }
        self.shower(p, Vec3::Y, size * 4.0, 14.0, 1.4);
        for _ in 0..self.few(p, 5.0) {
            let v = way * 0.7 + self.any() * 5.0 + Vec3::Y * 2.0;
            let s = self.rnd(0.18, 0.36);
            self.put(Kind::Chunk, p, v, 5.0, s, s, [0.15, 0.14, 0.135], 1.0, -12.0, 0.1, self.rnd(0.4, 1.6));
        }
        if self.wrecks.len() >= MAX_WRECKS {
            self.wrecks.remove(0);
        }
        let seed = self.rnd(0.0, 0.99);
        // Without its tail rotor a hovering one spins; a fast one rolls over.
        let spin = (seed - 0.5).signum() * if way.length() > 7.0 { 0.4 } else { 3.2 };
        self.wrecks.push(Wreck { r: size * 0.65, p: Vec3::new(p.x, p.y - alt, p.z), rot, age: 0.0, model, skew: self.rnd(-0.9, 0.9), sea: None, scrap: false, fall: alt, vy: 0.0, way, spin, toss: None, seed, spent: false, sunk: 0.0 });
    }

    /// What hung under one, let go `alt` over the ground.
    pub fn dropped(&mut self, p: Vec3, alt: f32, way: Vec3, rot: f32, model: String) {
        if self.wrecks.len() >= MAX_WRECKS {
            self.wrecks.remove(0);
        }
        let (skew, seed) = (self.rnd(-0.5, 0.5), self.rnd(0.0, 0.99));
        self.wrecks.push(Wreck { r: 1.5, p: p - Vec3::Y * alt, rot, age: 0.0, model: Some(model), skew, sea: None, scrap: false, fall: alt, vy: 0.0, way, spin: 0.6 * (seed - 0.5).signum(), toss: None, seed, spent: false, sunk: 0.0 });
    }

    /// A body hits the ground.
    pub fn thud(&mut self, p: Vec3, hard: bool) {
        let (_, dust) = self.land(p);
        for _ in 0..if hard { 2 } else { 1 } {
            let v = self.any() * 0.6 + Vec3::Y * 0.25;
            let l = self.rnd(0.6, 1.1);
            self.smoke(p + Vec3::Y * 0.15, v, l, 0.5, if hard { 1.7 } else { 1.1 }, dust, 0.35, 0.0, 2.0);
        }
    }

    /// Damage smoke: call per frame for a hurt building. Grey under half its
    /// health, black with flames under a quarter, so it reads without a bar.
    /// It comes out of the first hole shot in building `id`, near the end out of
    /// the next as well, or out of its middle at `p` while there is none.
    pub fn hurt(&mut self, id: u32, p: Vec3, hp: f32, dt: f32) {
        let holes = self.holes(id);
        // It stands still, so its smoke can be one tall column.
        let (fire, smoke, r) = if hp < 0.25 { (1.0, 0.86, 1.8) } else { (0.0, 0.62, 1.4) };
        let whose = u64::from(id) * 2;
        self.keep_burning(whose, holes[0].unwrap_or(p), fire, smoke, r, dt);
        if let Some(q) = holes[1].filter(|_| hp < 0.14) {
            self.keep_burning(whose + 1, q, 1.0, 0.0, 1.3, dt);
        }
    }
    fn keep_burning(&mut self, whose: u64, p: Vec3, fire: f32, smoke: f32, r: f32, dt: f32) {
        // Where it once took hold it stays.
        if let Some(b) = self.burns.iter_mut().find(|b| b.kept.is_some_and(|k| k.2 == whose)) {
            let k = (dt * 1.5).min(1.0);
            (b.fire, b.smoke, b.r) = (b.fire + (fire - b.fire) * k, b.smoke + (smoke - b.smoke) * k, b.r + (r - b.r) * k);
            b.kept = b.kept.map(|k| (k.0, 0.0, whose));
        } else {
            self.burns.push(Burn { p, r, age: 0.0, life: 1e9, fire, smoke, seed: self.rnd(0.0, 0.99), kept: Some((0.0, 0.0, whose)) });
        }
    }

    /// The same for a vehicle or an aircraft (`air`) of radius `r`, wherever it is this frame.
    pub fn limp(&mut self, id: u32, p: Vec3, hp: f32, r: f32, air: bool, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        let i = self.limps.iter().position(|l| l.id == id).unwrap_or_else(|| {
            let seed = self.rnd(0.0, 0.99);
            self.limps.push(Limp { id, p, way: Vec3::ZERO, up: 0.0, idle: 0.0, fire: 0.0, r: r.clamp(1.0, 3.0), air, seed });
            self.limps.len() - 1
        });
        let l = &mut self.limps[i];
        let way = (p - l.p) / dt;
        let way = if way.length() > 60.0 { Vec3::ZERO } else { way };
        l.way += (way - l.way) * (dt * 3.0).min(1.0);
        l.fire += (f32::from(u8::from(hp < 0.25)) - l.fire) * (dt * 1.5).min(1.0);
        (l.p, l.idle, l.air) = (p, 0.0, air);
        let (fire, trails) = (l.fire, l.trails());
        if trails {
            self.lay(5 << 40 | u64::from(id), p, Look { c: [0.34 - 0.18 * fire; 3], a: 0.45 + 0.4 * fire, w: (0.5 + 0.3 * fire, 2.0 + fire), life: 1.6 + 1.2 * fire });
        }
    }

    /// Standing flames, a moment of them.
    fn flame(&self, p: Vec3, size: f32, k: f32, seed: f32) -> Sprite {
        Sprite { pos: [p.x, p.y, p.z, size], col: [0.9 + 0.12 * k, 0.0, 0.0, k.clamp(0.0, 1.0)], axis: [0.0, 0.0, 0.0, 15.0], side: [0.0, (self.time * 0.95 + seed * 7.0).fract(), 0.0, seed] }
    }

    /// Flames and the smoke over them for something burning at `p`, `r`
    /// across the seat of the fire, `h` the height the smoke stands to.
    #[allow(clippy::too_many_arguments)]
    fn blaze(&self, out: &mut Vec<Sprite>, p: Vec3, r: f32, h: f32, fire: f32, smoke: f32, seed: f32) {
        if fire > 0.03 {
            for k in 0..3 {
                let a = seed * 20.0 + k as f32 * 2.4;
                let o = Vec3::new(a.cos(), 0.0, a.sin()) * r * 0.36;
                let s = r * (2.7 - 0.55 * k as f32) * (0.55 + 0.45 * fire);
                out.push(self.flame(p + o, s, fire.min(1.0), (seed + 0.41 * k as f32).fract()));
            }
        }
        if smoke > 0.03 && h > 1.0 {
            let w = r * 1.5 + h * 0.26;
            // The wind takes it over, more or less from one minute to the next.
            let lean = 0.32 + 0.08 * (self.time * 0.23 + seed * 9.0).sin();
            out.push(self.stack(p + Vec3::Y * r * 0.2, w, h, WIND * lean, 0.27, 0.96 * smoke.min(1.0), 0.2, seed));
        }
    }

    /// Smoke standing `h` high and `w` wide over `p`, one picture that rolls
    /// upwards `rate` times a second and leans by `lean` metres to the metre.
    #[allow(clippy::too_many_arguments)]
    fn stack(&self, p: Vec3, w: f32, h: f32, lean: Vec3, shade: f32, a: f32, rate: f32, seed: f32) -> Sprite {
        let c = shade * a;
        Sprite { pos: [p.x, p.y, p.z, w], col: [c, c * 0.95, c * 0.9, a], axis: [lean.x, h, lean.z, 16.0], side: [0.0, (self.time * rate + seed * 5.0).fract(), 0.0, seed] }
    }

    /// Thin steady smoke out of a chimney, for this frame. `seed` (0-1) is its own.
    pub fn chimney(&mut self, p: Vec3, w: f32, h: f32, shade: f32, a: f32, seed: f32) {
        let lean = 0.42 + 0.1 * (self.time * 0.23 + seed * 9.0).sin();
        let s = self.stack(p, w, h, WIND * lean, shade, a, 0.16, seed);
        self.now.push(s);
    }

    /// Gas burning off at the top of a refinery's stack, for this frame.
    pub fn torch(&mut self, p: Vec3, seed: f32) {
        let mut out = std::mem::take(&mut self.now);
        let gust = 0.85 + 0.15 * (self.time * 1.7 + seed * 9.0).sin();
        for (k, size) in [2.9f32, 2.2, 1.5].into_iter().enumerate() {
            let k = k as f32;
            out.push(self.flame(p + WIND * k * 0.32 + Vec3::Y * k * 0.3, size * gust, 1.0 - 0.12 * k, (seed + 0.37 * k).fract()));
        }
        out.push(self.stack(p + WIND * 0.7 + Vec3::Y * 1.4, 2.6, 7.0, WIND * 0.6, 0.2, 0.34, 0.24, seed));
        self.now = out;
    }

    /// Ground on fire at `p`, for this frame: as `blaze`.
    pub fn alight(&mut self, p: Vec3, r: f32, h: f32, fire: f32, smoke: f32, seed: f32) {
        let mut out = std::mem::take(&mut self.now);
        let n = out.len();
        if fire > 0.03 || self.night > 0.0 {
            // What it stands on is lit by it; burnt ground glows a while in the dark.
            let k = (fire.min(1.0) * self.dark(0.22, 0.55)).max(0.09 * smoke * if fire > 0.03 { 1.0 } else { self.night }) * (0.85 + 0.15 * (self.time * (3.0 + 10.0 * fire) + seed * 40.0).sin());
            out.push(Sprite { pos: [p.x, p.y + 0.15, p.z, r * 5.5], col: [k, k * 0.36, k * 0.06, 0.0], axis: [0.0, 0.0, 0.0, 4.0], side: [0.0, 0.0, 0.0, seed] });
        }
        self.blaze(&mut out, p, r, h, fire, smoke, seed);
        for s in &mut out[n..] {
            s.side[3] += f32::from(u8::from(self.open));
        }
        self.now = out;
    }

    /// A ship under way: foam off the stern and spray at the bow.
    /// `fwd` is the heading's unit vector, `len` the hull's half length.
    pub fn wake(&mut self, p: Vec3, fwd: Vec3, len: f32, speed: f32, dt: f32) {
        if speed <= 0.05 {
            return;
        }
        let across = Vec3::new(fwd.z, 0.0, -fwd.x);
        if self.night > 0.0 {
            // The city catches the two arms of the wake.
            for side in [-1.0, 1.0] {
                let way = (across * side * 0.32 - fwd).normalize() * len * 1.7;
                let q = p + across * side * len * 0.12 - fwd * len * 0.5 + way * 0.5 + Vec3::Y * 0.1;
                let k = 0.009 * speed.min(1.0) * self.night;
                self.now.push(Sprite { pos: [q.x, q.y, q.z, len * 0.4], col: [0.9 * k, k, 1.15 * k, 0.0], axis: [-way.x, 0.0, -way.z, 2.0], side: [0.0, 0.0, 1.0, 0.0] });
            }
        }
        if self.rnd(0.0, 1.0) < dt * 9.0 * speed {
            let at = p - fwd * len * 1.1 + across * self.rnd(-0.1, 0.1) * len + Vec3::Y * 0.12;
            let l = self.rnd(1.8, 2.6);
            // Whole patches that run together, not rings.
            self.put(Kind::Skirt, at, Vec3::ZERO, l, len * 0.35, len * 0.9, self.spray(), 0.5, 0.0, 0.0, -0.5);
        }
        if self.rnd(0.0, 1.0) < dt * 8.0 * speed {
            let side = across * if self.rnd(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
            let at = p + fwd * len * 0.85 + side * len * 0.1 + Vec3::Y * 0.3;
            let v = side * self.rnd(1.5, 3.0) + Vec3::Y * self.rnd(0.8, 1.8);
            let l = self.rnd(0.6, 1.0);
            self.smoke(at, v, l, len * 0.16, len * 0.45, self.spray(), 0.55, -2.5, 1.0);
        }
    }

    /// A ground unit crossing loose ground throws it up behind: powder
    /// snow, dry leaves, sand, soot or dust. `r` is the unit's radius,
    /// `speed` 0-1, `cols` the loose stuff's colours.
    pub fn kick(&mut self, p: Vec3, fwd: Vec3, r: f32, speed: f32, cover: Cover, cols: &[[f32; 3]; 3], dt: f32) {
        if speed <= 0.08 {
            return;
        }
        let side = Vec3::new(fwd.z, 0.0, -fwd.x);
        let heavy = (r / 1.6).clamp(0.3, 1.6);
        let soil = self.soil.unwrap_or([0.55, 0.47, 0.36]);
        let (rate, c, a, grow, life) = match cover {
            Cover::Snow => (9.0, cols[0], 0.75, 1.0, 1.0),
            Cover::Sand => (8.0, mix(cols[0], soil, 0.4), 0.6, 1.6, 1.8),
            Cover::Ash => (6.0, cols[0], 0.5, 1.2, 1.4),
            Cover::Grass => (4.0, soil, 0.34, 1.0, 1.2),
            Cover::Leaves => (3.0, soil, 0.28, 0.9, 1.0),
            Cover::Bare => (6.0, soil, 0.5, 1.35, 1.6),
        };
        for _ in 0..self.few(p, dt * rate * speed * heavy * 1.5) {
            // Off the back of either track.
            let k = if self.rnd(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
            let at = p - fwd * r * 0.9 + side * (k * 0.55 + self.rnd(-0.15, 0.15)) * r + Vec3::Y * 0.3 * heavy;
            let v = -fwd * self.rnd(0.8, 2.4) * speed + side * k * self.rnd(0.0, 0.7) + Vec3::Y * self.rnd(0.5, 1.3) * heavy;
            let l = self.rnd(0.8, 1.35) * life;
            self.smoke(at, v, l, 0.8 * heavy, self.rnd(2.0, 2.9) * heavy * grow, c, a, if cover == Cover::Snow { -1.4 } else { -0.15 }, 1.5);
        }
        if cover == Cover::Leaves && self.rnd(0.0, 1.0) < dt * 26.0 * speed * heavy {
            let at = p + fwd * self.rnd(-0.9, 0.6) * r + side * self.rnd(-0.8, 0.8) * r + Vec3::Y * 0.15;
            let out = side * if self.rnd(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
            let v = out * self.rnd(0.8, 3.2) - fwd * self.rnd(0.0, 1.5) + Vec3::Y * self.rnd(1.6, 4.2) * heavy.max(0.6);
            let c = cols[(self.rnd(0.0, 2.99)) as usize];
            let k = self.rnd(0.75, 1.2);
            let s = self.rnd(0.34, 0.5);
            let l = self.rnd(3.0, 6.0);
            self.emit(Kind::Leaf, at, v, l, s, s, [c[0] * k, c[1] * k, c[2] * k], 1.0, -6.5, 1.1);
        }
    }

    /// Air beaten down by a rotor of radius `r` close over the ground at `p`:
    /// flat rings of dust, snow or foam running out from under it. `k` 0-1 how
    /// hard. Nothing stands up in it, so that it hides nobody.
    pub fn downwash(&mut self, p: Vec3, r: f32, k: f32, dt: f32) {
        // Three at once are enough.
        if k < 0.05 || self.washes >= 3 {
            return;
        }
        self.washes += 1;
        let (land, dust) = self.land(p);
        let water = land == Land::Water;
        let a = match land {
            Land::Water => 0.24,
            Land::Paved => 0.08,
            Land::Snow => 0.28,
            // Grass holds on to its soil.
            Land::Soil if !matches!(self.cover, Some((Cover::Sand | Cover::Ash, _))) => 0.26,
            Land::Soil => 0.28,
        };
        let c = if water { dust } else { mix(dust, [0.95, 0.89, 0.79], 0.45) };
        for _ in 0..self.few(p, dt * 4.0) {
            let (l, s) = (self.rnd(1.4, 1.9), r * self.rnd(2.9, 3.7));
            let x = if water { -1.0 } else { self.rnd(0.4, 1.0) };
            self.put(Kind::Skirt, p + Vec3::Y * 0.13, Vec3::ZERO, l, r, s, c, a * k, 0.0, 0.0, x);
        }
    }

    /// A jet pipe at `p` blowing along `d`: `k` 0-1 how hard it is burning.
    pub fn exhaust(&mut self, p: Vec3, d: Vec3, k: f32, dt: f32) {
        let _ = dt;
        let len = 1.2 + 3.0 * k;
        let flick = 0.9 + 0.1 * (self.time * 57.0 + p.x).sin();
        let mut line = |a: f32, b: f32, w: f32, c: [f32; 3]| {
            let (q, v) = (p + d * (a + b) * 0.5, d * (b - a));
            self.now.push(Sprite { pos: [q.x, q.y, q.z, w], col: [c[0], c[1], c[2], 0.0], axis: [-v.x, -v.y, -v.z, 2.0], side: [0.0, 0.0, 1.0, 0.0] });
        };
        line(-0.2, len * flick, 0.75, [0.75 * k + 0.12, 0.28 * k + 0.05, 0.10 * k + 0.02]);
        line(-0.2, len * 0.6, 0.36, [1.1 * k + 0.1, 0.75 * k + 0.05, 0.9 * k + 0.02]);
        self.now.push(Sprite { pos: [p.x, p.y, p.z, 1.1], col: [0.9 * k + 0.2, 0.4 * k + 0.08, 0.16 * k + 0.02, 0.0], axis: [0.0, 0.0, 0.0, 1.0], side: [0.0, 0.3, 0.0, 0.0] });
    }

    /// A helicopter's engine outlet: a dull glow deep in the pipe, no flame.
    pub fn turbine(&mut self, p: Vec3, d: Vec3) {
        let k = 0.9 + 0.1 * (self.time * 31.0 + p.x).sin();
        let q = p + d * 0.05;
        self.now.push(Sprite { pos: [q.x, q.y, q.z, 0.34], col: [0.34 * k, 0.1 * k, 0.03, 0.0], axis: [0.0, 0.0, 0.0, 1.0], side: [0.0, 0.3, 0.0, 0.0] });
    }

    /// Vapour off a wingtip in a hard turn; `key` tells tips apart.
    pub fn wingtip(&mut self, key: u64, p: Vec3, k: f32) {
        self.lay(key, p, Look { a: VAPOUR.a * k.min(1.0), ..VAPOUR });
    }

    /// The ribbon behind a power's round.
    pub(crate) fn plume(&mut self, key: u64, p: Vec3, c: [f32; 3], a: f32, w: (f32, f32), life: f32) {
        self.lay(key, p, Look { c, a, w, life });
    }

    /// Draw a trail on to `p`.
    fn lay(&mut self, key: u64, p: Vec3, look: Look) {
        let step = 1.4 + (p - self.eye).length() * 0.012;
        let t = match self.trails.iter_mut().position(|t| t.key == key) {
            Some(i) => &mut self.trails[i],
            None => {
                if self.trails.len() >= 140 {
                    return;
                }
                let seed = self.rnd(0.0, 0.99);
                self.trails.push(Trail { key, look, knots: vec![(p, 0.0, 0.0)], seed, open: self.open });
                self.trails.last_mut().expect("just added")
            }
        };
        t.look.a = look.a;
        let n = t.knots.len();
        // The newest knot rides along until it is a step on from the last.
        let base = t.knots[n.saturating_sub(2)];
        let gone = (p - base.0).length();
        if n < 2 || (t.knots[n - 1].0 - base.0).length() >= step {
            let last = t.knots[n - 1];
            t.knots.push((p, 0.0, last.2 + (p - last.0).length()));
        } else {
            t.knots[n - 1] = (p, 0.0, base.2 + gone);
        }
    }

    /// Light from the sky that a thing keeps off the ground below it. `foot` is
    /// its half width, back and front; `up` how high above the ground it is.
    /// After dark there is next to none, and lamps cast real shadows (near.rs).
    pub fn contact(&mut self, p: Vec3, rot: f32, foot: [f32; 3], up: f32, k: f32) {
        let (w, l) = (foot[0], (foot[2] - foot[1]) * 0.5);
        let k = k * (-up * 0.16).exp();
        let k = k * (1.0 - self.night);
        if k < 0.03 {
            return;
        }
        let fwd = Vec3::new(rot.sin(), 0.0, rot.cos());
        let soft = 0.25 + w.min(l) * 0.38 + up * 0.3;
        let mid = p + fwd * (foot[1] + foot[2]) * 0.5;
        let (w, l) = (w + soft, l + soft);
        self.shades.push(Sprite { pos: [mid.x, mid.y, mid.z, w], col: [0.0, 0.0, 0.0, k], axis: [fwd.x * l, 0.0, fwd.z * l, 22.0], side: [2.0 * soft / w, 2.0 * soft / l, 0.0, 0.5] });
    }
    /// A line of light from `a` to `b`, for this frame.
    pub fn ray(&mut self, a: Vec3, b: Vec3, w: f32, c: [f32; 3]) {
        // A streak fades to both ends: enough of them, each into the next.
        let n = ((b - a).length() / 3.0).ceil().clamp(3.0, 12.0);
        let step = (b - a) / n;
        let d = step / 0.584;
        for i in 0..n as usize {
            let q = a + step * (i as f32 + 0.5);
            self.now.push(Sprite { pos: [q.x, q.y, q.z, w], col: [c[0], c[1], c[2], 0.0], axis: [d.x, d.y, d.z, 2.0], side: [0.0, 0.0, 0.0, 0.0] });
        }
    }
    /// A small steady light, never less than a pixel or two across.
    pub fn dot(&mut self, p: Vec3, c: [f32; 3], s: f32) {
        let s = s * ((p - self.eye).length() / 105.0).max(1.0);
        self.now.push(Sprite { pos: [p.x, p.y, p.z, s], col: [c[0], c[1], c[2], 0.0], axis: [0.0, 0.0, 0.0, 1.0], side: [0.0, 0.0, 0.0, 0.0] });
    }

    /// A landed supply crate: flare smoke and a pulsing light column.
    pub fn crate_beam(&mut self, p: Vec3, dt: f32, time: f32) {
        if self.rnd(0.0, 1.0) < dt * 5.0 {
            let v = Vec3::new(self.rnd(-0.2, 0.2), self.rnd(1.6, 2.6), self.rnd(-0.2, 0.2));
            let l = self.rnd(2.0, 3.0);
            self.smoke(p + Vec3::new(0.9, 0.9, 0.9), v, l, 0.7, 3.2, [0.95, 0.74, 0.22], 0.7, -0.1, 0.4);
        }
        let a = 0.22 + 0.14 * (time * 4.0).sin();
        for k in 0..9 {
            let y = 1.0 + k as f32 * 1.8;
            let w = 0.6 - k as f32 * 0.03;
            self.emit(Kind::Glow, p + Vec3::Y * y, Vec3::ZERO, dt * 1.2, w * 1.6, w * 1.6, [1.0, 0.82, 0.25], a, 0.0, 0.0);
        }
    }
    /// Active protection shooting down a missile above a vehicle.
    pub fn intercept(&mut self, p: Vec3) {
        self.star(p, 2.0, 0.1, [1.0, 0.9, 0.6]);
        self.shower(p, Vec3::Y, 10.0, 11.0, 1.6);
        self.put(Kind::Smoke, p, Vec3::Y * 0.6, 1.5, 0.8, 2.4, [0.5, 0.48, 0.46], 0.6, 0.3, 0.8, 0.7);
    }
    /// A small drone shot out of the air: a pop and pieces, no burning hull.
    pub fn scraps(&mut self, p: Vec3, size: f32) {
        self.star(p, size * 1.8, 0.09, [1.0, 0.85, 0.6]);
        self.fire(p, Vec3::ZERO, 0.4, size * 0.7, size * 1.7, 1.1, 0.6, 1.0);
        self.chunks(p, 5.0, 6.0, 0.2, 0.16, [0.2, 0.19, 0.18], 0.8);
        self.put(Kind::Smoke, p, Vec3::Y * 0.4, 1.2, size * 0.6, size * 1.8, [0.3, 0.29, 0.28], 0.5, -0.3, 0.9, 0.6);
    }
    /// Point defense killed a round in flight: drop its shot, burst where it was.
    pub fn round_down(&mut self, round: u32) {
        let at = self.shots.iter().find(|s| s.v.round == round).map(|s| s.at(s.t));
        self.shots.retain(|s| s.v.round != round);
        if let Some(p) = at {
            self.flak(p, 0.9);
        }
    }
    pub fn has_round(&self, round: u32) -> bool {
        self.shots.iter().any(|s| s.v.round == round)
    }
    /// A round landing that was not seen leaving.
    pub fn landed(&mut self, p: Vec3, kind: DamageKind, splash: f32) {
        self.impact(Volley { from: p + Vec3::Y, feet: p, to: p, kind, splash, inf: false, hit: Hit::Ground, tracer: [1.0; 3], flight: 0.0, round: 0, dark: false, ship: None, scar: None }, -Vec3::Y);
    }
    /// A power's bomb or a saboteur's charge.
    pub fn blast(&mut self, p: Vec3, r: f32) {
        self.bangs.push(p);
        self.he(p, r.clamp(2.0, 9.0), 2);
    }
    /// Smoke screen around a vehicle: there for the six seconds it protects,
    /// thin enough to see who is in it.
    pub fn smoke_screen(&mut self, p: Vec3) {
        for k in 0..10 {
            let o = self.out() * self.rnd(0.5, 4.2);
            let l = self.rnd(5.6, 6.8);
            self.smoke(p + o + Vec3::Y * 0.9, o * 0.35 + Vec3::Y * self.rnd(0.1, 0.5), l, 2.2, self.rnd(4.4, 6.2), [0.87, 0.87, 0.86], 0.46, 0.03, 0.7);
            if k < 6 {
                let d = (flat(o) + Vec3::Y * 0.8).normalize();
                self.star(p + d * 2.4, 0.9, 0.12, [1.0, 0.85, 0.6]);
            }
        }
    }
    /// Decoy flare from a jammer that spoofed a missile.
    pub fn flare(&mut self, p: Vec3) {
        self.star(p + Vec3::Y * 2.0, 1.2, 0.3, [1.6, 1.3, 0.8]);
        self.burst(p + Vec3::Y * 2.0, 8, 5.0, 0.9, 0.12, [1.6, 1.2, 0.6], 4.0, 1.5);
    }
    /// Yellow ring where a wreck was stripped.
    pub fn salvage(&mut self, p: Vec3) {
        self.emit(Kind::Ring, p + Vec3::Y * 0.25, Vec3::ZERO, 0.7, 0.8, 4.8, [1.0, 0.88, 0.4], 0.7, 0.0, 0.0);
    }
    /// A mine going off under a vehicle.
    pub fn mine(&mut self, p: Vec3, splash: f32) {
        let (land, dust) = self.land(p);
        self.fountain(p, splash.max(2.6), 1.0, land, dust);
    }
    /// Dust where an engineer pulled up a field work.
    pub fn cleared(&mut self, p: Vec3) {
        let (_, dust) = self.land(p);
        for _ in 0..4 {
            let v = self.out() * 0.8 + Vec3::Y * self.rnd(0.6, 1.6);
            let l = self.rnd(1.2, 2.2);
            self.smoke(p + Vec3::Y * 0.5, v, l, 1.0, 2.6, dust, 0.6, 0.1, 0.8);
        }
    }
    /// Dust kicked up by a dozer blade at work (call each frame).
    pub fn dozing(&mut self, p: Vec3, dt: f32) {
        if self.rnd(0.0, 1.0) < dt * 4.0 {
            let (_, dust) = self.land(p);
            let v = Vec3::new(self.rnd(-0.6, 0.6), self.rnd(0.4, 1.1), self.rnd(-0.6, 0.6));
            let l = self.rnd(0.9, 1.6);
            self.smoke(p + Vec3::Y * 0.3, v, l, 0.8, 2.2, dust, 0.5, 0.1, 0.8);
        }
    }
    /// Rings when a crate is claimed.
    pub fn crate_open(&mut self, p: Vec3) {
        self.emit(Kind::Ring, p + Vec3::Y * 0.25, Vec3::ZERO, 0.9, 1.5, 5.0, [1.0, 0.82, 0.25], 0.9, 0.0, 0.0);
        self.emit(Kind::Ring, p + Vec3::Y * 0.25, Vec3::ZERO, 0.9, 2.7, 9.0, [1.0, 1.0, 1.0], 0.5, 0.0, 0.0);
        self.burst(p + Vec3::Y, 18, 7.0, 0.6, 0.08, [1.0, 0.85, 0.35], 6.0, 0.8);
    }
    /// Green plus sparks rising off a unit being healed or repaired.
    pub fn heal(&mut self, p: Vec3) {
        for _ in 0..4 {
            let o = Vec3::new(self.rnd(-0.6, 0.6), self.rnd(0.6, 1.4), self.rnd(-0.6, 0.6));
            let v = Vec3::new(0.0, self.rnd(1.2, 2.0), 0.0);
            self.emit(Kind::Glow, p + o, v, 0.7, 0.28, 0.08, [0.45, 1.7, 0.6], 0.9, 0.0, 0.6);
        }
        self.emit(Kind::Ring, p + Vec3::Y * 0.2, Vec3::ZERO, 0.6, 0.6, 2.2, [0.4, 1.0, 0.5], 0.5, 0.0, 0.0);
    }
    /// Blue crackle on a stunned, shocked or pinned unit.
    pub fn stun(&mut self, p: Vec3) {
        for _ in 0..2 {
            let a = p + self.any() * 0.9 + Vec3::Y * 1.2;
            let b = p + self.any() * 1.3 + Vec3::Y * 0.8;
            self.crackle(a, b, 0.05);
        }
        for _ in 0..3 {
            let v = Vec3::new(self.rnd(-1.5, 1.5), self.rnd(0.5, 2.0), self.rnd(-1.5, 1.5));
            self.emit(Kind::Glow, p + Vec3::Y * 1.0, v, 0.4, 0.22, 0.05, [0.6, 0.9, 1.8], 0.9, 0.0, 0.0);
        }
    }
    /// Gold sparkle on a promotion.
    pub fn promote(&mut self, p: Vec3) {
        self.emit(Kind::Ring, p + Vec3::Y * 0.25, Vec3::ZERO, 0.7, 0.8, 3.0, [1.0, 0.82, 0.25], 0.9, 0.0, 0.0);
        for _ in 0..10 {
            let v = Vec3::new(self.rnd(-0.6, 0.6), self.rnd(1.5, 3.0), self.rnd(-0.6, 0.6));
            self.emit(Kind::Glow, p + Vec3::Y * 1.0, v, 0.8, 0.35, 0.1, [1.8, 1.4, 0.4], 0.9, 0.0, 1.0);
        }
    }
    /// Dust and a cash flash when a building is sold.
    pub fn sold(&mut self, p: Vec3, size: f32) {
        for _ in 0..7 {
            let o = self.out() * size * self.rnd(0.3, 1.0);
            let v = o * 0.25 + Vec3::Y * self.rnd(0.6, 1.4);
            let l = self.rnd(1.8, 3.0);
            self.smoke(p + o + Vec3::Y * 0.5, v, l, size * 0.7, size * 1.7, [0.66, 0.62, 0.55], 0.65, 0.1, 0.8);
        }
        self.emit(Kind::Ring, p + Vec3::Y * 0.25, Vec3::ZERO, 0.8, size * 0.5, size * 2.2, [1.0, 0.82, 0.25], 0.7, 0.0, 0.0);
    }

    /* ---------- every frame ---------- */

    /// Before a frame's effects are called: where it is seen from.
    pub fn watch(&mut self, camera: &crate::view3d::Camera) {
        (self.eye, self.view) = (camera.eye(), camera.view_proj);
        self.now.clear();
        self.shine.clear();
        self.shades.clear();
    }

    /// Advance everything by `dt`; `ground` gives the height of the surface under a point.
    pub fn update(&mut self, dt: f32, ground: impl Fn(Vec3) -> f32) {
        self.time += dt;
        self.washes = 0;
        let mut due = Vec::new();
        self.later.retain_mut(|(t, c)| {
            *t -= dt;
            if *t <= 0.0 {
                due.push(*c);
            }
            *t > 0.0
        });
        for c in due {
            self.cue(c);
        }
        self.fly(dt, &ground);
        // Particles.
        let iced = self.iced();
        let sea = self.world.clone().filter(|_| !iced);
        let mut fell = Vec::new();
        for p in &mut self.parts {
            p.age += dt;
            if matches!(p.kind, Kind::Beam | Kind::Jet | Kind::Plume) {
                continue;
            }
            let hold = (1.0 - p.drag * dt).max(0.0);
            if p.kind == Kind::Smoke {
                p.v = WIND + (p.v - WIND) * hold;
            } else {
                p.v *= hold;
            }
            p.v.y += p.lift * dt;
            p.p += p.v * dt;
            let loose = matches!(p.kind, Kind::Smoke | Kind::Glow | Kind::Leaf | Kind::Fire | Kind::Chunk) || p.kind == Kind::Streak && p.lift < -8.0;
            if loose && p.v.y <= 0.5 {
                let rest = match p.kind {
                    Kind::Leaf => 0.05,
                    Kind::Chunk => p.s0 * 0.3,
                    // Billows roll along the ground, not half in it.
                    Kind::Smoke => (p.s0 + (p.s1 - p.s0) * p.age / p.life) * 0.18,
                    _ => 0.1,
                };
                let gy = ground(p.p);
                if p.p.y < gy + rest {
                    p.p.y = gy + rest;
                    p.v.y = p.v.y.abs() * 0.2;
                    match p.kind {
                        Kind::Leaf => {
                            // Leaves that come down stay down.
                            p.v = Vec3::ZERO;
                            p.lift = 0.0;
                        }
                        Kind::Chunk if sea.as_ref().is_some_and(|w| { let l = w.level(p.p.x, p.p.z); gy < l + 0.1 && w.height(p.p.x, p.p.z) < l }) => {
                            p.age = p.life;
                            fell.push((p.p, p.s0));
                        }
                        Kind::Chunk => {
                            p.v = Vec3::new(p.v.x * 0.45, p.v.y * 1.6, p.v.z * 0.45);
                            if p.v.length_squared() < 0.6 {
                                (p.v, p.lift) = (Vec3::ZERO, 0.0);
                            }
                        }
                        Kind::Streak => p.v.y *= 2.0,
                        _ => {}
                    }
                }
            }
        }
        self.parts.retain(|p| p.age < p.life);
        for (p, s) in fell {
            self.splash(p, (s * 1.6).min(0.5));
        }
        self.hulls.retain(|_, h| h.fresh(self.time));
        // Lumps still on fire draw a line of smoke behind them.
        for i in 0..self.parts.len() {
            let p = self.parts[i];
            if p.kind == Kind::Chunk && p.x > 1.0 && p.lift != 0.0 && p.age < 2.4 {
                self.lay(1 << 40 | (p.seed * 1e9) as u64, p.p, SOOT);
            }
        }
        for t in &mut self.trails {
            for n in t.knots.iter_mut() {
                n.1 += dt;
                // It loses its line as it hangs, in long slow bends: sharp ones show the joints.
                let ph = n.2 * 0.38 + t.seed * 40.0;
                n.0 += (WIND * 0.7 + Vec3::new(ph.sin(), 0.35 + 0.3 * (ph * 1.7).cos(), (ph * 0.7).cos()) * 0.55) * dt;
            }
            let life = t.look.life;
            let old = t.knots.iter().take_while(|n| n.1 > life).count();
            t.knots.drain(..old);
        }
        self.trails.retain(|t| !t.knots.is_empty());
        for b in &mut self.burns {
            b.age += dt;
            if let Some((up, idle, _)) = &mut b.kept {
                *idle += dt;
                *up = (*up + if *idle < 0.4 { dt * 0.7 } else { -dt * 0.5 }).clamp(0.0, 1.0);
            }
        }
        self.burns.retain(|b| b.age < b.life && b.kept.is_none_or(|k| k.0 > 0.0 || k.1 < 0.4));
        for l in &mut self.limps {
            l.idle += dt;
            l.up = (l.up + if l.idle < 0.4 { dt } else { -dt * 1.5 }).clamp(0.0, 1.0);
        }
        self.limps.retain(|l| l.idle < 0.4 || l.up > 0.0);
        self.weather_scars(dt);
        self.wreckage(dt, &ground);
    }

    /// Shots in flight: tracers, flames and trails, and impacts on arrival.
    fn fly(&mut self, dt: f32, ground: &impl Fn(Vec3) -> f32) {
        use DamageKind as D;
        let mut shots = std::mem::take(&mut self.shots);
        for s in &mut shots {
            if let Some(q) = s.v.ship.filter(|_| s.v.round == 0).and_then(|(id, q)| self.spot(id, q)) {
                // She sails on while it is on its way.
                s.v.to = q;
            }
            let was = s.at(s.t);
            s.t += dt;
            if s.t <= 0.0 {
                continue;
            }
            let at = s.at(s.t);
            let d = (s.at(s.t + 0.01) - s.at(s.t - 0.01)).normalize_or((s.v.to - s.v.from).normalize_or(Vec3::Z));
            let done = s.t >= s.dur;
            match s.v.kind {
                _ if s.hidden() => {}
                D::Rocket if !s.seen && s.t < slug::COLD.min(s.dur * 0.4) => {
                    let (l, q) = (d * 3.0, at - d * 1.5);
                    self.now.push(Sprite { pos: [q.x, q.y, q.z, 0.3], col: [0.35, 0.7, 1.5, 0.6], axis: [l.x, l.y, l.z, 2.0], side: [0.0, 0.0, 1.0, 0.0] });
                }
                D::Bullet | D::Autocannon | D::None | D::Cannon if s.seen && (!done || s.t - dt <= 0.0) => {
                    let (w, len) = s.line;
                    // There and gone within one slow frame: spread along the way, or
                    // a stream would be a bundle at its end.
                    let at = if done && s.line.0 < 0.05 { s.at(s.dur * (s.trail as f32 * 0.618).fract()) } else { at };
                    // The head is the round; the rest is where it just was.
                    let len = len.min((at - s.v.from).length() + 0.6);
                    let c = s.v.tracer.map(|c| c * if s.v.kind == D::Cannon { 1.5 } else { 1.1 });
                    let q = at - d * len * 0.5;
                    self.now.push(Sprite { pos: [q.x, q.y, q.z, w], col: [c[0], c[1], c[2], 0.5], axis: [d.x * len, d.y * len, d.z * len, 2.0], side: [0.0, 0.0, 1.0, 0.0] });
                }
                D::Missile | D::Rocket | D::Sam | D::Thermo => {
                    // Out of a helicopter's pod (`rocket`).
                    let small = s.line.0 == 0.0;
                    let big = !small && matches!(s.v.kind, D::Rocket | D::Thermo);
                    let k = if small { 0.5 } else if big { 1.7 } else { 1.0 };
                    let fl = d * 1.7 * k;
                    let q = at - fl * 0.5;
                    self.now.push(Sprite { pos: [q.x, q.y, q.z, 0.42 * k], col: [1.5, 0.95, 0.42, 0.0], axis: [fl.x, fl.y, fl.z, 2.0], side: [0.0, 0.0, 1.0, 0.0] });
                    self.now.push(Sprite { pos: [at.x, at.y, at.z, 1.5 * k], col: [1.0, 0.6, 0.25, 0.0], axis: [0.0, 0.0, 0.0, 1.0], side: [0.0, 0.2, 0.0, 0.0] });
                    // Several knots a frame when it covers a lot of ground.
                    let steps = ((at - was).length() / 3.0).clamp(1.0, 6.0) as usize;
                    for i in 1..=steps {
                        let q = s.at(s.t - dt * (1.0 - i as f32 / steps as f32));
                        self.lay(s.trail, q - d * 0.8 * k, if small { HYDRA } else if big { ROCKET } else { MISSILE });
                    }
                }
                D::Arty | D::Bomb => {
                    // A shell shows all the way over, with a thin thread of
                    // vapour behind it that leads back to the gun.
                    let big = battery::ours(&s.v);
                    let (w, len) = if big { (0.5, 4.0) } else { (0.26, 3.0) };
                    let (q, l) = (at - d * len * 0.5, d * len);
                    self.now.push(Sprite { pos: [q.x, q.y, q.z, w], col: [1.0, 0.62, 0.3, 0.6], axis: [l.x, l.y, l.z, 2.0], side: [0.0, 0.0, 1.0, 0.0] });
                    let steps = if s.v.kind == D::Arty { ((at - was).length() / 3.0).clamp(1.0, 6.0) as usize } else { 0 };
                    for i in 1..=steps {
                        self.lay(s.trail, s.at(s.t - dt * (1.0 - i as f32 / steps as f32)) - d, if big { battery::TRAIL } else { SHELL });
                    }
                }
                _ => {}
            }
            if done && s.hits {
                let mut v = s.v;
                if v.hit != Hit::Air && v.scar.is_none() {
                    let gy = ground(v.to);
                    v.to.y = if v.hit == Hit::Ground { gy + 0.05 } else { v.to.y.clamp(gy, gy + 6.0) };
                }
                self.impact(v, d);
            }
        }
        shots.retain(|s| s.t < s.dur);
        // Nothing fires while a shot lands, but keep any that did.
        shots.append(&mut self.shots);
        self.shots = shots;
    }

    fn wreckage(&mut self, dt: f32, ground: &impl Fn(Vec3) -> f32) {
        let mut wrecks = std::mem::take(&mut self.wrecks);
        for w in &mut wrecks {
            w.age += dt;
            if w.fall > 0.0 {
                // Shot out of the air: on along its path, steeper and steeper, burning.
                w.vy += 9.0 * dt;
                let high = w.p.y + w.fall - w.vy * dt;
                w.p += w.way * dt;
                w.way *= 1.0 - 0.4 * dt;
                w.rot += w.spin * dt;
                w.p.y = ground(w.p.with_y(high));
                w.fall = high - w.p.y;
                let q = w.p + Vec3::Y * w.fall.max(0.0);
                self.lay(2 << 40 | (w.seed * 1e9) as u64, q, Look { c: [0.15, 0.13, 0.115], w: (1.3, 4.0), life: 4.2, a: 0.9 });
                // Fire streaming off it.
                let back = (Vec3::Y * w.vy - w.way).normalize_or(Vec3::Y) * 5.0;
                self.now.push(Sprite { pos: [q.x, q.y, q.z, 2.3], col: [1.05, 0.0, 0.5, 1.0], axis: [back.x, back.y, back.z, 17.0], side: [0.0, 0.3 + 0.1 * (w.age * 17.0).sin(), 0.0, w.seed] });
                if w.fall <= 0.0 {
                    w.fall = 0.0;
                    if self.at_sea(w.p) {
                        self.ditch(w);
                    } else {
                        self.wrecked(w.p, (w.r * 1.7).clamp(1.8, 4.6));
                    }
                    w.age = 0.0;
                }
            }
            if let Some((o, v, a)) = &mut w.toss {
                if *v != Vec3::ZERO {
                    v.y -= 15.0 * dt;
                    *o += *v * dt;
                    *a += dt * 5.5;
                    let gy = ground(w.p + *o) - w.p.y;
                    let q = w.p + *o + Vec3::Y * 1.2;
                    self.lay(4 << 40 | (w.seed * 1e9) as u64, q, SOOT);
                    if v.y < 0.0 && o.y < gy - 0.9 {
                        // Lies on its roof or its side.
                        (*v, o.y, *a) = (Vec3::ZERO, gy - 0.9, if w.seed > 0.5 { 2.7 } else { 0.35 });
                        let q = w.p + Vec3::new(o.x, gy, o.z);
                        let (_, dust) = self.land(q);
                        self.skirt(q, 0.7, 2.6, 1.0, 0.7, dust);
                    }
                }
            }
            if w.age < 14.0 && w.fall <= 0.0 && w.sea.is_none() && self.rnd(0.0, 1.0) < dt * 5.0 && (w.p - self.eye).length() < 130.0 {
                // Embers going up.
                let v = Vec3::new(self.rnd(-0.8, 0.8), self.rnd(2.5, 5.0), self.rnd(-0.8, 0.8)) + WIND;
                let l = self.rnd(0.6, 1.4);
                self.emit(Kind::Streak, w.p + self.any() * 0.8 + Vec3::Y * 1.4, v, l, 0.05, 0.03, [1.5, 0.7, 0.2], 0.9, 1.0, 0.3);
            }
        }
        // The latest few stay; the older ones settle into the ground.
        let full: Vec<bool> = wrecks.iter().map(|w| w.age > 20.0 && !(self.salvage && w.scrap) && newer(&wrecks, w.p, w.age) >= FEW).collect();
        for (w, full) in wrecks.iter_mut().zip(full) {
            if w.sunk >= 1.0 {
                w.sunk += if w.scrap { 0.0 } else { dt / 14.0 };
            } else if full || w.spent || w.sunk > 0.0 {
                w.sunk += dt / 6.0;
            }
        }
        wrecks.retain_mut(|w| self.drown(w, dt) && w.sunk < 2.0);
        self.wrecks = wrecks;
    }

    /// Wrecks on the field, for the renderer.
    pub fn wrecks(&self) -> &[Wreck] {
        &self.wrecks
    }

    /// Whether there is room for a cold hull, for who strips them in place of
    /// the oldest that is worth nothing.
    pub fn room(&mut self) -> bool {
        if self.wrecks.len() >= MAX_WRECKS && self.salvage {
            if let Some(i) = self.wrecks.iter().position(|w| !w.scrap && w.age > 20.0) {
                self.wrecks.remove(i);
            }
        }
        self.wrecks.len() < MAX_WRECKS
    }

    /// A hull that burnt out some time ago, out of sight.
    pub fn cold_wreck(&mut self, id: u32, p: Vec3, age: f32, model: Option<String>) {
        let k = |n: f32| (id as f32 * n).fract();
        let toss = (k(0.377) < 0.3).then(|| (Vec3::new((k(0.71) - 0.5) * 5.0, -0.9, 2.2), Vec3::ZERO, 2.7));
        let sunk = if !self.salvage && newer(&self.wrecks, p, age) >= FEW { 1.0 } else { 0.0 };
        self.wrecks.push(Wreck { r: 1.6, p, rot: k(0.618) * TAU, age, model, skew: (k(0.531) - 0.5) * 1.8, sea: None, scrap: true, fall: 0.0, vy: 0.0, way: Vec3::ZERO, spin: 0.0, toss, seed: k(0.237), spent: false, sunk });
    }

    /// Wrecks, to mark which lie on salvageable scrap or drop stripped ones.
    pub fn wrecks_mut(&mut self) -> &mut Vec<Wreck> {
        &mut self.wrecks
    }

    /// What burns on land, for the light picture of a night map.
    pub fn fires(&self, vis: impl Fn(f32, f32) -> bool, scene: &mut crate::near::Scene) {
        for w in self.wrecks.iter().filter(|w| w.age < 26.0 && w.sea.is_none() && w.fall <= 0.0 && vis(w.p.x, w.p.z)) {
            scene.fire(crate::near::spot(w.p), w.p, w.r, (1.0 - (w.age - 16.0) / 10.0).clamp(0.0, 1.0) * self.night, self.time);
        }
        for b in self.burns.iter().filter(|b| vis(b.p.x, b.p.z) && !self.at_sea(b.p)) {
            let k = b.level() * b.fire;
            if k > 0.02 {
                scene.fire(crate::near::spot(b.p), b.p, b.r, k.min(1.0) * self.night, self.time);
            }
        }
    }

    /// Dynamic real-time PBR point lights from active explosions, muzzle flashes,
    /// burning wrecks, and bright tracers: `( [x, y, z, radius], [r, g, b, intensity] )`.
    pub fn lights(&self, vis: impl Fn(f32, f32) -> bool, time: f32) -> Vec<([f32; 4], [f32; 4])> {
        let mut out: Vec<([f32; 4], [f32; 4])> = Vec::with_capacity(32);
        let push_merge = |out: &mut Vec<([f32; 4], [f32; 4])>, pos: Vec3, rad: f32, col: [f32; 3], intensity: f32| {
            if intensity < 0.08 {
                return;
            }
            // Merge nearby overlapping fireballs/flashes so one blast doesn't consume all light slots.
            for (lp, lc) in out.iter_mut() {
                let d2 = (lp[0] - pos.x).powi(2) + (lp[1] - pos.y).powi(2) + (lp[2] - pos.z).powi(2);
                if d2 < self.dark(9.0, 20.0) {
                    lp[3] = lp[3].max(rad);
                    lc[0] = (lc[0] + col[0] * intensity * 0.35).min(20.0);
                    lc[1] = (lc[1] + col[1] * intensity * 0.35).min(11.0);
                    lc[2] = (lc[2] + col[2] * intensity * 0.35).min(5.0);
                    lc[3] = (lc[3] + intensity * 0.35).min(20.0);
                    return;
                }
            }
            if out.len() < 160 {
                out.push((
                    [pos.x, pos.y, pos.z, rad],
                    [col[0] * intensity, col[1] * intensity, col[2] * intensity, intensity],
                ));
            }
        };

        // Explosions first: they matter most and are soon over.
        for p in &self.parts {
            let t = (p.age / p.life).clamp(0.0, 1.0);
            if !matches!(p.kind, Kind::Blast | Kind::Jet) || !p.open && !vis(p.p.x, p.p.z) {
                continue;
            }
            let size = p.s1;
            let (up, k) = if p.kind == Kind::Blast { (0.35, 18.0) } else { (0.0, 13.0) };
            let fade = (1.0 - t * 1.15).max(0.0).powi(2);
            push_merge(&mut out, p.p + Vec3::Y * size * up + p.v * if p.kind == Kind::Jet { 0.5 } else { 0.0 }, (size * 3.4 + 7.0).clamp(9.0, 44.0), [1.0, 0.42, 0.1], k * fade * (size * 0.22).clamp(0.25, 1.0));
        }

        // Fires: warm flickering amber light onto snow, roads & hulls.
        let flick = |idx: usize| 0.82 + 0.18 * (time * 13.7 + idx as f32 * 2.3).sin() + 0.10 * (time * 23.1 + idx as f32 * 5.1).cos();
        for (idx, w) in self.wrecks.iter().enumerate() {
            if (self.night < 1.0 || w.fall > 0.0) && w.age < 26.0 && w.sea.is_none() && vis(w.p.x, w.p.z) {
                let fade = (1.0 - ((w.age - 16.0) / 10.0).max(0.0)).clamp(0.0, 1.0);
                push_merge(&mut out, w.p + Vec3::Y * (1.4 + w.fall), 19.0 * (0.78 + 0.22 * fade), [1.0, 0.34, 0.05], if w.fall > 0.0 { 10.5 } else { self.dark(10.5, 0.0) } * fade * flick(idx));
            }
        }
        for (idx, l) in self.limps.iter().enumerate().filter(|(_, l)| l.fire > 0.3 && vis(l.p.x, l.p.z)) {
            push_merge(&mut out, l.p + Vec3::Y * 1.2, 10.0, [1.0, 0.36, 0.06], 5.0 * l.fire * l.up * flick(idx + 5));
        }
        for (idx, (p, k)) in self.deck_lights().into_iter().enumerate() {
            if vis(p.x, p.z) {
                push_merge(&mut out, p + Vec3::Y * 1.2, 17.0, [1.0, 0.36, 0.06], 11.0 * k.min(1.2) * flick(idx + 3));
            }
        }
        for (idx, b) in self.burns.iter().enumerate() {
            let k = b.level() * b.fire;
            if k > 0.05 && vis(b.p.x, b.p.z) {
                // On land they are in the near light picture after dark (`fires`).
                let land = !self.at_sea(b.p);
                if land && self.night >= 1.0 {
                    continue;
                }
                let (up, wide, much) = (self.dark(b.r * 0.8, 1.2), self.dark(10.0 + b.r * 4.0, 15.0), self.dark(10.0, if land { 0.0 } else { 13.0 }));
                push_merge(&mut out, b.p + Vec3::Y * up, wide, [1.0, 0.34, 0.05], much * k * flick(idx + 7));
            }
        }

        // Flashes, glows and the brighter sparks.
        for p in &self.parts {
            if !p.open && !vis(p.p.x, p.p.z) {
                continue;
            }
            let t = (p.age / p.life).clamp(0.0, 1.0);
            let size = p.s0 + (p.s1 - p.s0) * t;
            match p.kind {
                Kind::Disc if p.add => {
                    let fade = (1.0 - t) * (1.0 - t);
                    push_merge(&mut out, p.p + Vec3::Y * 1.6, (size * 4.2).clamp(16.0, 40.0), [1.0, 0.38, 0.07], 16.5 * fade * p.a);
                }
                Kind::Glow => {
                    let fade = (1.0 - t) * (1.0 - t);
                    if size >= 0.20 && fade * p.a > 0.05 {
                        let rad = (size * 5.8 + 10.5).clamp(13.0, 34.0);
                        let lum = p.c[0].max(p.c[1]).max(p.c[2]).max(0.1);
                        let col = [p.c[0] / lum, (p.c[1] / lum) * 0.68, (p.c[2] / lum) * 0.35];
                        let strength = (size * 4.6 + 4.2).min(14.5) * fade * p.a;
                        push_merge(&mut out, p.p + Vec3::Y * 1.0, rad, col, strength);
                    }
                }
                Kind::Streak if size >= 0.08 => {
                    let fade = 1.0 - t;
                    if fade > 0.20 {
                        push_merge(&mut out, p.p + Vec3::Y * 0.5, 11.5, [1.0, 0.48, 0.12], 5.2 * fade * p.a);
                    }
                }
                _ => {}
            }
        }
        // Rocket motors, and after dark the glow of a shell on its way.
        for s in self.shots.iter().filter(|s| s.t > 0.0 && !s.hidden()) {
            use DamageKind as D;
            if self.night > 0.0 && matches!(s.v.kind, D::Cannon | D::Arty | D::Autocannon) && s.seen {
                push_merge(&mut out, s.at(s.t), 9.0, [1.0, 0.55, 0.2], self.night * if s.v.kind == D::Autocannon { 1.6 } else { 3.5 });
            }
            if matches!(s.v.kind, D::Missile | D::Rocket | D::Sam | D::Thermo) && (s.seen || s.t > slug::COLD) {
                // After dark a motor lights the road it flies over.
                let (wide, much) = (self.dark(12.0, 20.0), self.dark(6.5, 13.0));
                push_merge(&mut out, s.at(s.t), wide, [1.0, 0.5, 0.16], much);
            }
        }
        // The shader takes 32: the strongest, where there are more.
        if out.len() > 32 {
            let k = |l: &([f32; 4], [f32; 4])| l.1[3] * l.0[3];
            out.sort_by(|a, b| k(b).total_cmp(&k(a)));
            out.truncate(32);
        }
        // In the dark a fire is seen by what it lights, a street away.
        if self.night > 0.0 {
            for (lp, lc) in &mut out {
                lp[3] *= self.dark(1.0, 1.3);
                *lc = lc.map(|v| v * self.dark(1.0, 1.5));
            }
        }
        // The brightest of all go in whatever else there is, sized for the dark already.
        let n = self.shine.len().min(12);
        out.truncate(32 - n);
        out.extend_from_slice(&self.shine[self.shine.len() - n..]);
        out
    }

    /// Sprites to draw, the furthest first; `vis` says whether a point is in sight.
    pub fn sprites(&self, vis: impl Fn(f32, f32) -> bool) -> Vec<Sprite> {
        let mut out = Vec::with_capacity(self.parts.len() + 200);
        for p in &self.parts {
            let t = (p.age / p.life).clamp(0.0, 1.0);
            // On water the waves show the light themselves.
            if p.kind == Kind::Disc && p.x > 0.0 {
                continue;
            }
            if !self.shown(p.p, p.s0.max(p.s1) + p.v.length() * if matches!(p.kind, Kind::Beam | Kind::Jet | Kind::Plume) { 1.0 } else { 0.0 }) || !p.open && !vis(p.p.x, p.p.z) {
                continue;
            }
            out.push(p.sprite(t));
        }
        for t in self.trails.iter().filter(|t| t.knots.len() > 1) {
            let look = |k: &(Vec3, f32, f32)| {
                let q = (k.1 / t.look.life).min(1.0);
                // Thin where the motor lit, building up over the first metres.
                let lit = (k.2 / 4.5).min(1.0);
                (t.look.w.0 + (t.look.w.1 - t.look.w.0) * (1.0 - (-2.6 * q).exp()) * (0.35 + 0.65 * lit), t.look.a * lit * (1.0 - q).powf(1.2))
            };
            for (k, pair) in t.knots.windows(2).enumerate() {
                let (old, new) = (&pair[0], &pair[1]);
                let ((w0, a0), (w1, a1)) = (look(new), look(old));
                // It starts from nothing, not from a cut end.
                let a1 = if k == 0 { 0.0 } else { a1 };
                let mid = (old.0 + new.0) * 0.5;
                if a0 < 0.01 || !self.shown(mid, 6.0) || !t.open && !vis(mid.x, mid.z) {
                    continue;
                }
                let d = old.0 - new.0;
                let c = t.look.c;
                out.push(Sprite { pos: [mid.x, mid.y, mid.z, w0], col: [c[0], c[1], c[2], a0], axis: [d.x, d.y, d.z, 18.0], side: [w1, (a1 / a0).min(1.0), 1000.0 - new.2, t.seed + f32::from(u8::from(t.open))] });
            }
        }
        // The ground under a wreck stays burnt.
        for (k, w) in self.wrecks.iter().enumerate().filter(|(_, w)| w.sea.is_none() && w.fall <= 0.0 && self.shown(w.p, 8.0) && vis(w.p.x, w.p.z)) {
            // Where several died on one spot the last one's will do, or they add up to a black hole.
            if self.wrecks[k + 1..].iter().any(|o| o.sea.is_none() && o.fall <= 0.0 && (o.p - w.p).length_squared() < w.r * w.r * 5.0) {
                continue;
            }
            let a = (w.age * 0.7).min(1.0) * (2.0 - w.sunk).min(1.0) * self.dark(0.95, 0.75);
            out.push(Sprite { pos: [w.p.x, w.p.y + 0.05, w.p.z, w.r * 5.2], col: [0.0, 0.0, 0.0, a], axis: [0.0, 0.0, 0.0, 5.0], side: [w.seed * TAU, (w.age / 180.0).min(1.0), 1.0, w.seed] });
        }
        for w in &self.wrecks {
            if w.age < 34.0 && w.sea.is_none() && self.shown(w.p, 16.0) && vis(w.p.x, w.p.z) {
                let fire = (w.age * 2.0).min(1.0) * (1.0 - (w.age - 11.0) / 9.0).clamp(0.0, 1.0);
                let smoke = 0.62 * ((w.age - 0.6) * 0.6).clamp(0.0, 1.0) * (1.0 - (w.age - 14.0) / 12.0).clamp(0.0, 1.0);
                let p = w.p + Vec3::Y * (w.seat() + w.fall);
                let h = if w.fall > 0.0 { 0.0 } else { (5.0 + w.r * 2.6) * (1.0 - (-w.age * 0.35).exp()) };
                self.blaze(&mut out, p, w.r, h, fire, smoke, w.seed);
            }
        }
        for b in self.burns.iter().filter(|b| b.age > 0.0) {
            let k = b.level();
            if k > 0.02 && self.shown(b.p, b.r * 9.0) && vis(b.p.x, b.p.z) {
                let h = (8.0 + b.r * 6.0) * (1.0 - (-b.age * 0.35).exp());
                self.blaze(&mut out, b.p, b.r, h, b.fire * k, b.smoke * k, b.seed);
            }
        }
        for l in self.limps.iter().filter(|l| l.up > 0.02 && self.shown(l.p, 8.0)) {
            if !l.trails() {
                let (w, h) = (0.8 + l.r * 0.5 + 0.4 * l.fire, (3.6 + l.r * 1.1) * (1.0 + 0.5 * l.fire) * l.up);
                // Left behind as it drives off.
                let lean = ((WIND - l.way) * 0.32).with_y(0.0).clamp_length_max(1.5);
                out.push(self.stack(l.p, w, h, lean, 0.36 - 0.17 * l.fire, (0.62 + 0.3 * l.fire) * l.up, 0.3, l.seed));
            }
            if l.fire > 0.05 {
                out.push(self.flame(l.p - Vec3::Y * 0.4, 1.7 + l.r * 0.5, l.fire * l.up, l.seed));
            }
        }
        self.draw_scars(&mut out);
        out.extend(self.shades.iter().filter(|s| self.shown(Vec3::new(s.pos[0], s.pos[1], s.pos[2]), 10.0)));
        out.extend(self.now.iter().filter(|s| self.shown(Vec3::new(s.pos[0], s.pos[1], s.pos[2]), 10.0)));
        // Wide marks are laid in tiles, or the ground between their corners
        // swallows them wherever it isn't flat.
        for i in 0..out.len() {
            let s = out[i];
            if s.pos[3] > 5.0 && (2.5..5.5).contains(&s.axis[3]) {
                let n = (s.pos[3] / 3.2).ceil().min(12.0);
                let tile = |k: usize| Sprite { axis: [n, (k % n as usize) as f32, (k / n as usize) as f32, s.axis[3]], ..s };
                out[i] = tile(0);
                out.extend((1..(n * n) as usize).map(tile));
            }
        }
        // Marks and dust on the ground go under everything else.
        let row = self.view.row(3);
        let key = |s: &Sprite| {
            let k = s.axis[3];
            let over = if (21.5..22.5).contains(&k) {
                3e5
            } else if (4.5..5.5).contains(&k) {
                2e5
            } else if s.grounded() || k > 23.5 {
                1e5
            } else if (12.5..13.5).contains(&k) {
                // Fire bursts through the earth it lifts; sparks fly clear of both.
                -s.pos[3] * 0.4
            } else if (0.5..2.5).contains(&k) || (18.5..19.5).contains(&k) {
                -3.0
            } else {
                0.0
            };
            row.dot(Vec3::new(s.pos[0], s.pos[1], s.pos[2]).extend(1.0)) + over
        };
        let mut order: Vec<(f32, u32)> = out.iter().enumerate().map(|(i, s)| (key(s), i as u32)).collect();
        order.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
        order.into_iter().map(|(_, i)| out[i as usize]).collect()
    }

    /// Whether something `r` across at `p` is in the picture.
    fn shown(&self, p: Vec3, r: f32) -> bool {
        if self.view == Mat4::ZERO || self.view == Mat4::IDENTITY {
            return true;
        }
        let c = self.view * p.extend(1.0);
        let (x, y) = (self.view.row(0).truncate().length(), self.view.row(1).truncate().length());
        c.w > -r && c.x.abs() < c.w + r * x && c.y.abs() < c.w + r * y
    }
}

/// How many hulls near `p` are newer than one of this age.
fn newer(wrecks: &[Wreck], p: Vec3, age: f32) -> usize {
    wrecks.iter().filter(|w| w.age < age && w.sunk <= 0.0 && w.sea.is_none() && (w.p - p).length_squared() < APART * APART).count()
}

impl Burn {
    /// How far it is up, 0-1.
    fn level(&self) -> f32 {
        match self.kept {
            Some((k, ..)) => k,
            None => (self.age * 0.8).clamp(0.0, 1.0) * ((self.life - self.age) / (self.life * 0.4)).clamp(0.0, 1.0),
        }
    }
}

impl P {
    fn sprite(&self, t: f32) -> Sprite {
        let (p, seed) = (self, self.seed);
        let open = f32::from(u8::from(p.open));
        let size = p.s0 + (p.s1 - p.s0) * t;
        // They burst out and then slow.
        let ease = 1.0 - (1.0 - t) * (1.0 - t);
        let grown = p.s0 + (p.s1 - p.s0) * ease;
        let [r, g, b] = p.c;
        let end = |from: f32| 1.0 - ((t - from) / (1.0 - from)).clamp(0.0, 1.0);
        let at = |s: f32| [p.p.x, p.p.y, p.p.z, s];
        let kind = |k: f32| [0.0, 0.0, 0.0, k];
        let over = |a: f32| [r * a, g * a, b * a, a];
        let turn = seed * TAU;
        match p.kind {
            Kind::Leaf => {
                // It turns as it travels and lies still once it lands.
                let ph = seed * 20.0 + (p.p.x + p.p.z) * 1.7 + p.p.y * 4.0;
                let along = Vec3::new(ph.cos(), (ph * 1.7).sin() * if p.lift == 0.0 { 0.1 } else { 0.8 }, ph.sin());
                crate::weather::card(p.p, along, ph * 1.3, size, size * 0.6, [r, g, b, p.a * end(0.8)])
            }
            Kind::Smoke => {
                // Alpha over 1 is a cloud that stays thick for longer.
                let a = p.a * (t / 0.06).min(1.0) * (1.0 - t * t).powf(0.8);
                let spin = if seed > 0.5 { 0.16 } else { -0.16 };
                Sprite { pos: at(grown * 1.3), col: over(a), axis: kind(0.0), side: [turn + p.age * spin, t, p.x, seed + open] }
            }
            Kind::Fire if p.x > 0.0 => {
                let heat = r * (0.47 + 0.75 * (-p.age / 0.12).exp()) - g * p.age;
                let a = (0.5 + p.age * 10.0).min(1.0) * end(0.5);
                Sprite { pos: at(grown * 1.25), col: [heat.max(0.0), p.x, b, a], axis: kind(10.0), side: [turn + p.age * (seed - 0.5) * 1.6, 0.22 + 0.56 * t.powf(0.8), 0.0, seed + open] }
            }
            Kind::Fire => {
                let a = p.a * (t / 0.05).min(1.0) * end(0.55);
                Sprite { pos: at(grown * 1.25), col: [r, 0.0, b, a], axis: kind(10.0), side: [turn + p.age * (seed - 0.5), t.powf(0.75), g * t * 0.35, seed + open] }
            }
            Kind::Blast => Sprite { pos: at(size), col: [r, 0.0, b, p.a * end(0.7)], axis: kind(13.0), side: [0.0, t.powf(0.52), 0.0, seed + open] },
            Kind::Earth => Sprite { pos: at(size), col: over(p.a * end(0.6)), axis: kind(14.0), side: [0.0, t.powf(0.6), 0.0, seed + open] },
            Kind::Jet => Sprite { pos: at(size), col: [r, 0.0, b, p.a * end(0.6)], axis: [p.v.x, p.v.y, p.v.z, 17.0], side: [0.0, t.powf(0.7), t * 0.3, seed + open] },
            Kind::Chunk => {
                let a = end(0.8);
                let spin = if p.lift == 0.0 { 0.0 } else { p.age * (3.0 + seed * 9.0) };
                Sprite { pos: at(size), col: [r, g, b, a], axis: kind(19.0), side: [turn + spin, t, p.x.min(1.0), seed + open] }
            }
            Kind::Skirt => {
                let e = 1.0 - (1.0 - t).powi(3);
                let s = p.s0 + (p.s1 - p.s0) * e;
                Sprite { pos: at(s), col: [r, g, b, p.a * (t / 0.05).min(1.0) * (1.0 - t).powf(1.3)], axis: kind(20.0), side: [p.x.max(-0.5) * (0.4 + e), if p.x <= -1.0 { -1.0 - e } else if p.x < 0.0 { -0.6 } else { e }, e * 1.2 + if p.x > 0.0 { p.age } else { 0.0 }, seed + open] }
            }
            // Leaning over as it falls back.
            Kind::Plume => Sprite { pos: at(size), col: over(p.a), axis: [p.v.x * t, p.v.y, p.v.z * t, 16.0], side: [0.0, t, 1.0, seed + open] },
            Kind::Shock => Sprite { pos: at(grown), col: [r, g, b, p.a * (1.0 - t * t)], axis: kind(11.0), side: [turn, t, 0.0, seed + open] },
            Kind::Dome => Sprite { pos: at(grown), col: [r, g, b, p.a * (1.0 - t)], axis: kind(12.0), side: [0.0, t, 0.0, seed + open] },
            Kind::Glow | Kind::Ring => {
                let a = p.a * (1.0 - t) * (1.0 - t);
                let k = if p.kind == Kind::Glow { 1.0 } else { 3.0 };
                Sprite { pos: at(size), col: if p.add { [r * a, g * a, b * a, 0.0] } else { over(a) }, axis: kind(k), side: [turn, t, p.x, seed + open] }
            }
            Kind::Disc if p.add => {
                let a = p.a * (1.0 - t);
                Sprite { pos: at(size), col: [r * a, g * a, b * a, 0.0], axis: kind(4.0), side: [turn, t, 0.0, seed + open] }
            }
            // Embers in a crater die down in the same time however long it lasts.
            Kind::Disc => Sprite { pos: at(size), col: over(p.a * end(0.75)), axis: kind(5.0), side: [turn, (p.age / 180.0).min(1.0), (-p.x).max(0.0), seed + open] },
            Kind::Streak => {
                // Sparks redden as they cool.
                let a = p.a * (1.0 - t * t);
                let d = p.v.normalize_or(Vec3::Y) * (p.v.length() * 0.036).max(size * 2.0);
                Sprite { pos: at(size), col: [r * a, g * a * (1.0 - 0.5 * t), b * a * (1.0 - 0.8 * t), 0.0], axis: [d.x, d.y, d.z, 2.0], side: [0.0, t, 1.0, seed + open] }
            }
            Kind::Beam => {
                let a = p.a * (1.0 - t) * (1.0 - t);
                Sprite { pos: at(size), col: [r * a, g * a, b * a, a * p.x], axis: [p.v.x, p.v.y, p.v.z, 2.0], side: [0.0, t, 0.0, seed + open] }
            }
        }
    }
}

/// Developer hooks: effects on their own, and what a fight's effects cost.
pub mod dev {
    use super::{Fx, Hit, Sprite, Volley};
    use crate::view3d::Camera;
    use faultline_core::DamageKind as D;
    use glam::Vec3;
    use std::sync::{Mutex, OnceLock};

    struct Cue {
        name: String,
        /// x, z, size, seconds in, heading in degrees.
        v: [f32; 5],
        done: bool,
    }

    /// FL_FX=<name>@<x>,<z>[,<size>[,<secs>[,<heading>]]];...: play those
    /// effects there, for filming with FL_STEP and FL_FILM.
    pub fn stage(fx: &mut Fx, dt: f32, ground: impl Fn(f32, f32) -> f32) {
        static ON: OnceLock<bool> = OnceLock::new();
        static CUES: Mutex<(Vec<Cue>, f32, u32)> = Mutex::new((Vec::new(), 0.0, 0));
        if !*ON.get_or_init(|| {
            let Ok(list) = std::env::var("FL_FX") else { return false };
            for s in list.split(';') {
                let (name, at) = s.split_once('@').unwrap_or((s, "0,0"));
                let mut v: [f32; 5] = [0.0, 0.0, 3.0, 0.0, 90.0];
                for (o, t) in v.iter_mut().zip(at.split(',')) {
                    *o = t.trim().parse().unwrap_or(*o);
                }
                CUES.lock().unwrap().0.push(Cue { name: name.trim().into(), v, done: false });
            }
            true
        }) {
            return;
        }
        let mut c = CUES.lock().unwrap();
        c.2 += 1;
        if c.2 <= 12 {
            return;
        }
        c.1 += dt;
        let now = c.1;
        for q in c.0.iter_mut().filter(|q| !q.done && q.v[3] <= now) {
            let [x, z, s, at, turn] = q.v;
            let p = Vec3::new(x, ground(x, z), z);
            let d = Vec3::new(turn.to_radians().sin(), 0.0, turn.to_radians().cos());
            let to = |k: f32| Vec3::new(x + d.x * k, ground(x + d.x * k, z + d.z * k), z + d.z * k);
            let mut shot = |k: f32, kind, splash, inf, h, th, air: bool, flight, round| {
                let hit = if air { Hit::Air } else if th > 0.3 { Hit::Armour } else { Hit::Ground };
                fx.fired(Volley { from: p + Vec3::Y * h + d * if inf { 0.6 } else { 3.2 }, feet: p, to: to(k) + Vec3::Y * th, kind, splash, inf, hit, tracer: [1.6, 0.75, 0.28], flight, round, dark: false, ship: None, scar: None });
            };
            q.done = true;
            match q.name.as_str() {
                "gun" => shot(s.max(6.0), D::Cannon, 0.0, false, 1.9, 0.4, false, 0.0, 0),
                "dirt" => shot(s.max(6.0), D::Cannon, 0.0, false, 1.9, 0.0, false, 0.0, 0),
                "wave" => fx.microwave(p + Vec3::Y * 2.0, d, 24.0),
                "arty" => shot(60.0, D::Arty, 5.0, false, 2.4, 0.0, false, 4.0, 90_001),
                "atgm" => shot(s.max(12.0), D::Missile, 0.0, false, 1.6, 0.8, false, 0.0, 0),
                "rocket" => shot(60.0, D::Rocket, 5.0, false, 2.6, 0.0, false, 3.2, 90_002),
                "sam" => shot(s.max(10.0), D::Sam, 0.0, false, 2.0, 9.0, true, 0.0, 0),
                "auto" => shot(s.max(10.0), D::Autocannon, 0.0, false, 1.7, 0.6, false, 0.0, 0),
                "mg" => shot(s.max(10.0), D::Bullet, 0.0, false, 1.7, 0.2, false, 0.0, 0),
                "rifle" => shot(s.max(8.0), D::Bullet, 0.0, true, 1.1, 0.2, false, 0.0, 0),
                "laser" => shot(s.max(10.0), D::Laser, 0.0, false, 2.2, 8.0, true, 0.0, 0),
                "hit" => fx.landed(p + Vec3::Y * 0.8, D::Cannon, 0.0),
                "he" => fx.landed(p, D::Arty, s),
                "emp" => fx.landed(p, D::Emp, s),
                "drone" => fx.landed(p, D::Kamikaze, s),
                "blast" => fx.blast(p, s),
                "tank" => fx.died(p, false, false, s, 0.6, None),
                "house" => fx.died(p, true, false, s, 0.0, None),
                "screen" => fx.smoke_screen(p),
                _ => {
                    // Things that go on: hurt vehicles and buildings.
                    q.done = now > at + 20.0;
                    match q.name.as_str() {
                        "hurt1" => fx.limp(9001, p + Vec3::Y * 1.6, 0.4, 1.8, false, dt),
                        "hurt2" => fx.limp(9002, p + Vec3::Y * 1.6, 0.1, 1.8, false, dt),
                        "burn" => fx.hurt(0, p + Vec3::Y * s, 0.15, dt),
                        "wash" => fx.downwash(p, 3.0, 1.0, dt),
                        _ => {}
                    }
                }
            }
        }
    }

    /// FL_FX_COST: every 20th frame, how many sprites are drawn and how many
    /// screens' worth of pixels they fill between them.
    pub fn cost(sprites: &[Sprite], cam: &Camera) {
        static ON: OnceLock<bool> = OnceLock::new();
        static N: Mutex<(u32, usize, f32, f32)> = Mutex::new((0, 0, 0.0, 0.0));
        if !*ON.get_or_init(|| std::env::var_os("FL_FX_COST").is_some()) {
            return;
        }
        let tall = (cam.view_proj.row(1).truncate()).length();
        let wide = (cam.view_proj.row(0).truncate()).length();
        let fill: f32 = sprites
            .iter()
            .map(|s| {
                let c = cam.view_proj * Vec3::new(s.pos[0], s.pos[1], s.pos[2]).extend(1.0);
                if c.w < 2.0 {
                    return 0.0;
                }
                let long = Vec3::new(s.axis[0], s.axis[1], s.axis[2]).length().max(s.pos[3]);
                let (w, h) = (s.pos[3] * 0.5 * wide / c.w, long * 0.5 * tall / c.w);
                let (x, y) = (c.x / c.w, c.y / c.w);
                let span = |a: f32, r: f32| ((a + r).min(1.0) - (a - r).max(-1.0)).max(0.0);
                span(x, w) * span(y, h) * 0.25
            })
            .sum();
        let mut n = N.lock().unwrap();
        n.0 += 1;
        n.1 += sprites.len();
        n.2 += fill;
        n.3 = n.3.max(fill);
        if n.0 == 20 {
            eprintln!("fx cost: {} sprites, {:.2} screens filled (worst {:.2})", n.1 / 20, n.2 / 20.0, n.3);
            *n = (0, 0, 0.0, 0.0);
        }
    }
}
