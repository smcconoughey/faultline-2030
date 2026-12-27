//! Commander powers as events. The simulation keeps a list of blasts to
//! come (`Game::pending`); this ties each one to the power that called it,
//! flies the right weapon in so it arrives on the very tick, and plays the
//! hit at the blast's true radius. Also here: the aircraft overhead,
//! parachutes, jamming and blackout areas, burning ground, camera shake and
//! the exposure flash. Nothing in here touches the simulation.
use crate::cat;
use crate::flights::{Load, Plane, Run};
use crate::fx::{Fx, Kind};
use faultline_core::sim::Effect;
use faultline_core::{EntityId, EntityKind, Game, GameEvent, Order};
use glam::{Mat4, Vec2, Vec3};
use std::collections::{HashMap, HashSet};
use std::f32::consts::TAU;

const TPS: f32 = faultline_core::TICKS_PER_SECOND as f32;
/// Shortest time between two bright flashes, or two exposure jumps: under
/// three a second, the limit for photosensitive players.
const FLASH_GAP: f32 = 0.4;

/// What a power's round is, for its flight and its hit.
#[derive(Clone, Copy, PartialEq, Debug)]
enum W {
    /// Short-range ballistic missile (Iskander, Dongfeng).
    Ballistic,
    /// Scud: slower, dirtier, fuel left in the tank.
    Scud,
    Hwasong,
    /// Oreshnik: a cluster of kinetic rods per warhead.
    Rods,
    /// Hypersonic glide vehicle.
    Glide,
    Tomahawk,
    /// Storm Shadow: climbs, dives, two-stage warhead.
    Storm,
    Kalibr,
    Paveway,
    /// One bomb of a carpet.
    Stick,
    /// Massive penetrator.
    Bunker,
    Shell,
    Mortar,
    Rocket,
    Decoy,
    /// Hellfire or Brimstone.
    Atgm,
    Harm,
    /// From a jet nobody hears before it hits.
    Unseen,
    /// Canister spreading a fuel cloud (for show; the blast is `Fuel`).
    Canister,
    Fuel,
    /// One stretch of a line charge.
    Charge,
    /// The cloud burning on.
    Burn,
}

/// Weapon of a power and how many blasts to expect from it.
fn weapon(id: &str) -> Option<(W, usize)> {
    Some(match id {
        "iskander" | "dongfeng" => (W::Ballistic, 2),
        "scudstrike" | "rodong" => (W::Scud, 3),
        "hwasong" => (W::Hwasong, 3),
        "hwasongsalvo" => (W::Hwasong, 6),
        "oreshnik" => (W::Rods, 6),
        "hgv" => (W::Glide, 8),
        "tomahawk" => (W::Tomahawk, 4),
        "barracuda" => (W::Tomahawk, 6),
        "stormshadow" => (W::Storm, 3),
        "stormsalvo" => (W::Storm, 8),
        "kalibr" => (W::Kalibr, 4),
        "strike" | "paveway" => (W::Paveway, 4),
        "carpet" => (W::Stick, 14),
        "mop" => (W::Bunker, 3),
        "barrage" => (W::Shell, 16),
        "mortars" => (W::Mortar, 20),
        "kn25salvo" => (W::Rocket, 8),
        "decoysalvo" => (W::Decoy, 16),
        "dronestrike" => (W::Atgm, 3),
        "brimstone" => (W::Atgm, 6),
        "harm" => (W::Harm, 6),
        "eyes" => (W::Harm, 1),
        "nightraid" => (W::Unseen, 3),
        "firestorm" => (W::Fuel, 9),
        _ => return None,
    })
}

/// Seconds a round is on screen before it lands.
fn flight(w: W) -> f32 {
    match w {
        W::Ballistic | W::Glide => 1.5,
        W::Scud | W::Hwasong => 1.8,
        W::Rods => 0.55,
        W::Tomahawk | W::Storm => 3.4,
        W::Kalibr => 3.2,
        W::Paveway | W::Stick => 1.2,
        W::Bunker => 1.6,
        W::Shell => 0.5,
        W::Mortar => 1.0,
        W::Rocket => 1.3,
        W::Decoy => 1.2,
        W::Atgm => 0.75,
        W::Harm => 1.6,
        W::Unseen => 0.4,
        W::Canister => 1.1,
        W::Fuel | W::Burn | W::Charge => 0.0,
    }
}

/// The missile Hale's soldiers call.
const HALES: &str = "pw:brimstone";

/// The real thing a power sends: model, scale and half its length.
fn arms(id: &str) -> (&'static str, f32, f32) {
    match id {
        "strike" => ("pw:jdam", 1.15, 1.7),
        "paveway" => ("pw:paveway", 1.2, 1.9),
        "carpet" => ("pw:slick", 1.1, 1.3),
        "mop" => ("pw:mop", 0.8, 2.1),
        "dronestrike" => ("pw:hellfire", 1.0, 0.9),
        "brimstone" => ("pw:brimstone", 1.05, 1.1),
        "eyes" => (HALES, 1.5, 1.6),
        "harm" => ("pw:harm", 1.4, 2.7),
        "tomahawk" => ("pw:tomahawk", 1.4, 3.7),
        "stormshadow" | "stormsalvo" => ("pw:stormshadow", 1.45, 3.5),
        "kalibr" => ("pw:kalibr", 1.35, 3.7),
        "iskander" => ("pw:iskander", 1.25, 4.2),
        "dongfeng" => ("pw:dongfeng", 1.3, 4.2),
        "scudstrike" => ("pw:scud", 1.15, 4.9),
        // The same missile half as big again.
        "rodong" => ("pw:scud", 1.5, 6.4),
        "hwasong" | "hwasongsalvo" => ("pw:hwasong", 1.3, 4.4),
        "hgv" => ("pw:glider", 1.5, 3.4),
        "oreshnik" => ("pw:warhead", 1.2, 1.3),
        "kn25salvo" => ("pw:kn25", 1.2, 3.9),
        "firestorm" => ("pw:thermobaric", 1.9, 3.4),
        "decoysalvo" => ("pw:dummy", 1.2, 1.7),
        "mortars" => ("pw:mortar", 1.5, 0.9),
        "barrage" => ("pw:shell155", 1.5, 1.2),
        _ => ("", 1.0, 1.0),
    }
}

struct Call {
    w: W,
    /// Blasts bound so far, and how many to expect.
    n: usize,
    of: usize,
    team: u8,
    at: Vec2,
    r: f32,
    dir: Vec2,
    t0: f32,
    own: bool,
    arms: (&'static str, f32, f32),
    /// Which aircraft lets go of each round, its load, and how long before
    /// the round lands.
    from: Vec<(u32, usize, f32)>,
    /// A unit on the field that drops them, and how long each one falls.
    bomber: Option<(EntityId, f32)>,
}

/// A round on its way in.
#[derive(Clone, Copy)]
struct Round {
    w: W,
    /// The viewer's own side sent it.
    own: bool,
    arms: (&'static str, f32, f32),
    /// Where an aircraft let go of it, and how fast that was flying.
    start: Option<(Vec3, Vec3)>,
    /// The unit that will let go of it.
    bomber: Option<EntityId>,
    /// Flies beside a round of the simulation, for show.
    twin: bool,
    key: (i32, i32),
    target: Option<EntityId>,
    to: Vec3,
    dir: Vec2,
    r: f32,
    begins: f32,
    lands: f32,
    /// Which of its salvo it is.
    i: usize,
    last: Option<Vec3>,
    /// Height a cruise missile holds over the ground, eased.
    y: f32,
    /// A penetrator is in the ground, its blast to come.
    buried: bool,
}

/// Light a blast throws on streets, walls and water at night.
struct Shine {
    at: Vec3,
    reach: f32,
    k: f32,
    col: [f32; 3],
    t0: f32,
    secs: f32,
}

/// Something coming down under parachutes.
struct Drop {
    model: String,
    owner: usize,
    to: Vec3,
    t0: f32,
    t1: f32,
    canopies: usize,
    /// Canopy size.
    size: f32,
    drift: Vec2,
    own: bool,
    /// Where it left the aircraft, and how fast that was flying.
    from: Option<(Vec3, Vec3)>,
}

/// A rocket dragging a rope of charges out over the ground.
struct Rope {
    from: Vec3,
    dir: Vec2,
    reach: f32,
    t0: f32,
    /// First charge: how far out, and when it goes; then steps and gaps.
    first: f32,
    fall: f32,
    step: f32,
    gap: f32,
    own: bool,
    /// Metres flown since the last puff, once it is off.
    run: Option<f32>,
}

#[derive(Clone, Copy, PartialEq)]
enum Area {
    Jam,
    Blackout,
    Heist,
    Scan,
    Broadcast,
}

struct Spell {
    kind: Area,
    at: Vec3,
    r: f32,
    t0: f32,
    t1: f32,
    next: f32,
    own: bool,
    /// Aircraft it is sent from.
    from: Vec<u32>,
}

/// Steps of a hit that come a moment after the first.
#[derive(Clone, Copy)]
enum Act {
    Aerosol,
    Cloud,
    /// Fuel cloud lighting, this far out from the middle (0-1).
    Ignite(f32),
    /// Soot topping the fireball.
    Top,
    /// Air rushing back in after a fuel-air blast.
    Suck,
    /// The ground bursting open over a penetrator.
    Erupt,
    /// Storm Shadow's main charge behind the precursor.
    Main,
    /// Troops breaking out of the ground.
    Burrow,
    /// Something light dropped, or blown up, on the spot.
    Puff,
    /// One small sharp burst of a string.
    Pop,
    /// The ring all shells of a Time on Target raise between them.
    Salvo,
    /// A car full of explosives, and a building.
    CarBomb,
    HouseBomb,
    /// The ground opens from below.
    Hole,
}

/// A model to draw this frame.
pub struct Body {
    pub model: String,
    pub base: Mat4,
    pub owner: usize,
    /// Doors, ramp and wings (see `flights::part`).
    pub pose: f32,
}

/// What a frame needs to know of the match and the camera.
pub struct View<'a> {
    pub g: &'a Game,
    /// Simulated seconds, with the part of the next tick already due.
    pub now: f32,
    pub dt: f32,
    /// Camera target and distance, and which way round it stands.
    pub cam: (f32, f32, f32),
    pub yaw: f32,
    /// The viewer's team (`u8::MAX` sees all).
    pub team: u8,
    pub sees: &'a dyn Fn(f32, f32) -> bool,
    pub ground: &'a dyn Fn(f32, f32) -> f32,
    /// Where an aircraft is drawn.
    pub drawn: &'a dyn Fn(EntityId) -> Option<Vec3>,
    /// Which way a unit is drawn facing.
    pub facing: &'a dyn Fn(EntityId) -> Option<f32>,
}

#[derive(Default)]
pub struct Strikes {
    calls: Vec<Call>,
    rounds: Vec<Round>,
    planes: Vec<Plane>,
    drops: Vec<Drop>,
    ropes: Vec<Rope>,
    /// Bay doors of bombers on the field, 0 shut to 1 open.
    bays: HashMap<EntityId, f32>,
    spells: Vec<Spell>,
    /// Starship pads and what is going on at them.
    pub pads: crate::launch::Pads,
    /// Missiles on their way up out of a base.
    pub lifts: crate::liftoff::Lifts,
    pub raid: crate::raids::Staging,
    pub edges: crate::edges::Edges,
    acts: Vec<(f32, Act, Vec3, f32, Vec2, bool)>,
    /// Aircraft so far.
    flown: u32,
    /// Ground this side has set alight: place, radius, until when.
    ours: Vec<(Vec2, f32, f32)>,
    /// Pending effects already tied to a power.
    seen: HashSet<(u64, i64, i64)>,
    /// One-way drones in the air, and when each was first seen.
    drones: HashMap<EntityId, f32>,
    /// Burning ground, when it caught and for how long, and how many places
    /// near by were alight already.
    lit: Vec<((i32, i32), f32, f32, usize)>,
    /// Ground a fuel-air blast leaves burning.
    left: Vec<Left>,
    /// Where bunker bombs went in: these burn from inside the hole.
    holes: Vec<Vec2>,
    /// Colour of this map's earth when it flies (sRGB).
    pub soil: Option<[f32; 3]>,
    /// 1 on a map set at night.
    pub night: f32,
    shine: Vec<Shine>,
    now: f32,
    clock: f32,
    cam: (f32, f32, f32),
    shake: f32,
    flash: f32,
    /// When the screen and the scene last flashed.
    flashed: f32,
    glared: f32,
    pub bodies: Vec<Body>,
}

/// In place of a rank, for a burning place out on the water.
const AFLOAT: usize = 97;

/// Ground burning for show only.
struct Left {
    at: Vec2,
    r: f32,
    till: f32,
    own: bool,
}

/// Cheap repeatable noise, 0-1.
fn hash(a: usize, b: usize) -> f32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1) ^ (b as u32).wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 13;
    (h & 0xffff) as f32 / 65535.0
}

fn flat(d: Vec2) -> Vec3 {
    Vec3::new(d.x, 0.0, d.y)
}

/// Nose along `d`, belly down.
pub(crate) fn aim(p: Vec3, d: Vec3) -> Mat4 {
    let f = d.normalize_or(Vec3::Z);
    let side = Vec3::Y.cross(f).normalize_or(Vec3::X);
    let up = f.cross(side);
    Mat4::from_cols(side.extend(0.0), up.extend(0.0), f.extend(0.0), p.extend(1.0))
}

impl Round {
    /// Where the round is at `t`, for all but the ground-hugging ones.
    fn at(&self, t: f32) -> Vec3 {
        let end = if self.w == W::Bunker { self.lands - BURIED } else { self.lands };
        let span = (end - self.begins).max(0.05);
        let u = ((t - self.begins) / span).clamp(0.0, 1.0);
        if let Some((p0, v0)) = self.start {
            // Off an aircraft: bombs fall, missiles drop clear and then go.
            let way = self.to - p0;
            let motor = self.w == W::Atgm;
            let (m0, m1) = if motor { (v0 * span * 0.8 - Vec3::Y * 2.5, way * 2.0) } else { (v0 * span, way * 0.8) };
            let (u2, u3) = (u * u, u * u * u);
            let mut p = p0 * (2.0 * u3 - 3.0 * u2 + 1.0) + m0 * (u3 - 2.0 * u2 + u) + self.to * (3.0 * u2 - 2.0 * u3) + m1 * (u3 - u2);
            if !motor {
                p.y = p0.y + way.y * (0.2 * u + 0.8 * u2);
            }
            return p;
        }
        let d = 1.0 - u;
        let left = (end - t).clamp(0.0, span);
        let back = -flat(self.dir);
        let side = Vec3::new(-self.dir.y, 0.0, self.dir.x);
        // Down a slope, `v` m/s at the end and faster further up.
        let slant = |v: f32, more: f32, lean: f32| self.to + (back * lean + Vec3::Y) * (v * left + more * left * left);
        let odd = if self.i % 2 == 0 { 1.0 } else { -1.0 };
        match self.w {
            // An Iskander weaves to the last.
            W::Ballistic if self.arms.0 == "pw:iskander" => slant(100.0, 85.0, 0.45) + side * odd * ((left * 6.5).sin() * 8.0 * left.min(0.8)),
            W::Ballistic => slant(105.0, 95.0, 0.42),
            W::Scud => slant(78.0, 55.0, 0.5),
            W::Hwasong => slant(88.0, 65.0, 0.5),
            W::Rods => slant(330.0, 250.0, 0.1),
            W::Glide => self.to + back * (120.0 * left + 70.0 * left * left) + Vec3::Y * 46.0 * left.powf(0.85) + side * ((left * 3.4 + self.i as f32).sin() * 12.0 * left.min(1.0)),
            W::Paveway | W::Stick => self.to + back * 38.0 * d + Vec3::Y * 34.0 * (1.0 - u * u),
            W::Bunker => self.to + back * 18.0 * d + Vec3::Y * 48.0 * (1.0 - u * u),
            W::Shell => slant(110.0, 60.0, 0.55),
            W::Mortar => slant(42.0, 10.0, 0.22),
            W::Unseen => slant(150.0, 90.0, 0.35),
            W::Rocket => slant(85.0, 60.0, 0.7),
            W::Decoy => slant(62.0, 34.0, 0.9),
            W::Atgm => self.to + (back * 62.0 + side * ((self.i % 3) as f32 - 1.0) * 14.0) * d + Vec3::Y * 34.0 * d.powf(0.85),
            W::Harm => self.to + back * (62.0 * left + 22.0 * left * left) + Vec3::Y * (26.0 * left + 9.0 * left * left + 3.5) + side * odd * left * 5.0,
            W::Canister => slant(58.0, 30.0, 0.8) + Vec3::Y * 6.0,
            _ => self.to,
        }
    }

    /// A cruise missile: down in the folds of the ground until the last
    /// moment, then each in its own way onto the target.
    fn cruise(&mut self, t: f32, dt: f32, ground: &dyn Fn(f32, f32) -> f32) -> Vec3 {
        let (speed, low) = match self.w {
            W::Kalibr => (54.0, 4.5),
            W::Storm => (46.0, 7.0),
            _ => (44.0, 7.0),
        };
        let rem = (self.lands - t).max(0.0);
        let d = flat(self.dir);
        let side = Vec3::new(-self.dir.y, 0.0, self.dir.x);
        let lane = ((self.i % 4) as f32 - 1.5) * 7.0 + (t * 0.9 + self.i as f32 * 2.0).sin() * 1.5;
        let p = self.to - d * (speed + 6.0 * rem) * rem + side * lane * (rem * 0.7).min(1.0);
        let ahead = [0.0, 8.0, 18.0].iter().map(|k| ground(p.x + d.x * k, p.z + d.z * k)).fold(f32::MIN, f32::max);
        self.y = if self.last.is_none() { ahead } else { self.y + (ahead - self.y) * (dt * 5.0).min(1.0) };
        let (tail, hop) = match self.w {
            W::Storm => (1.25, 24.0),
            W::Kalibr => (0.45, 0.0),
            _ => (0.95, 13.0),
        };
        let q = (rem / tail).min(1.0);
        let up = low * q + 4.0 * hop * q * (1.0 - q);
        Vec3::new(p.x, self.to.y + (self.y - self.to.y) * q + up, p.z)
    }
}

/// How long a penetrator is in the ground before its charge goes.
const BURIED: f32 = 0.4;

impl Strikes {
    /// Once a frame, before the frame's `Blast` events are played.
    pub fn frame(&mut self, fx: &mut Fx, v: &View, events: &[GameEvent]) {
        let step = v.now - self.now;
        if !(-0.5..=8.0).contains(&step) {
            // Jumped into a replay, or a new match: nothing carries over.
            let (soil, night) = (self.soil, self.night);
            *self = Self { soil, night, clock: self.clock, flashed: self.flashed, glared: self.glared, ..Self::default() };
        }
        let sdt = if (0.0..=0.5).contains(&step) { step } else { 0.0 };
        self.now = v.now;
        self.clock += v.dt;
        self.cam = v.cam;
        self.shake = (self.shake - v.dt * 1.5).max(0.0);
        self.flash *= (-v.dt * 8.0).exp();
        self.bodies.clear();
        for e in events {
            match e {
                GameEvent::PowerActivated { owner, id, x, z } => self.call(fx, v, *owner, id, *x as f32 / 1000.0, *z as f32 / 1000.0, None),
                GameEvent::Dropping { owner, unit_id, at, secs } => self.call(fx, v, *owner, "vdvdrop", at.0 as f32 / 1000.0, at.1 as f32 / 1000.0, Some((unit_id, *secs as f32))),
                GameEvent::Airlanding { owner, at } => {
                    use faultline_core::Faction as F;
                    let plane = match v.g.players.get(*owner).map(|p| p.faction) {
                        Some(F::Uk) => "paradrop",
                        Some(F::Russia | F::Meridian | F::Korea | F::Ashfall) => "vdvdrop",
                        _ => "airdrop",
                    };
                    self.call(fx, v, *owner, plane, at.0 as f32 / 1000.0, at.1 as f32 / 1000.0, None);
                }
                GameEvent::Fired { by, from, to, .. } => self.row(v, *by, *from, *to),
                _ => {}
            }
        }
        self.doors(v, sdt);
        self.bind(v);
        self.calls.retain(|c| v.now - c.t0 < 16.0);
        self.fly(fx, v, sdt);
        self.overhead(fx, v, sdt);
        self.unroll(fx, v, sdt);
        let up = [self.pads.frame(fx, v, events, sdt), self.lifts.frame(fx, v, events, sdt, self.soil, &mut self.bodies)];
        for (p, k) in up.into_iter().flatten() {
            let near = 1.0 - (p.x - v.cam.0).hypot(p.z - v.cam.1) / (v.cam.2 * 1.6 + 30.0);
            self.shake = self.shake.max(0.5 * k * near.max(0.0));
            if self.night > 0.0 {
                fx.shine.push(([p.x, p.y + 6.0, p.z, 55.0], [1.0, 0.66, 0.36, 1.0].map(|c| c * k * 60.0 * self.night)));
            }
        }
        let mut bodies = std::mem::take(&mut self.bodies);
        self.edges.frame(fx, v, events, sdt, &mut bodies);
        self.bodies = bodies;
        for b in &self.edges.bangs {
            use crate::edges::Boom;
            let act = match b.kind {
                Boom::Salvo => Act::Salvo,
                Boom::Car => Act::CarBomb,
                Boom::House => Act::HouseBomb,
                Boom::Hole => Act::Hole,
            };
            self.acts.push((v.now, act, b.at, b.r, Vec2::X, b.own));
        }
        let mut due = Vec::new();
        self.acts.retain(|a| {
            let go = a.0 <= v.now;
            if go {
                due.push((a.1, a.2, a.3, a.4, a.5));
            }
            !go
        });
        for (act, p, r, dir, own) in due {
            if own || (v.sees)(p.x, p.z) {
                fx.open = own;
                self.act(fx, act, p, r, dir, own);
            }
        }
        self.spells(fx, v);
        self.fires(fx, v, sdt);
        self.edges.scorched(fx, v, self.night);
        self.shine.retain(|s| v.now < s.t0 + s.secs);
        for s in &self.shine {
            let k = s.k * (1.0 - (v.now - s.t0) / s.secs).clamp(0.0, 1.0).powi(2);
            fx.shine.push(([s.at.x, s.at.y, s.at.z, s.reach], [s.col[0] * k, s.col[1] * k, s.col[2] * k, k]));
        }
        fx.open = false;
        self.raid.frame(fx, v, events, sdt, self.night);
        self.swarm(fx, v, sdt);
    }

    /// How far a bomber on the field has its bay open.
    pub fn bay(&self, id: EntityId) -> f32 {
        self.bays.get(&id).copied().unwrap_or(0.0)
    }

    /// Bombers open up on the way in and close once the last one is gone.
    fn doors(&mut self, v: &View, dt: f32) {
        let was = std::mem::take(&mut self.bays);
        for e in v.g.entities.values().filter(|e| e.max_ammo > 0 && e.hp > 0) {
            if !cat::def_of(e).is_some_and(|d| d["bay"].as_f64().is_some_and(|b| b > 0.0)) {
                continue;
            }
            let near = match e.order {
                Order::Attack { target } if e.ammo > 0 => v.g.entities.get(&target).is_some_and(|t| (((t.x - e.x) as f32).hypot((t.z - e.z) as f32)) < 48_000.0),
                _ => false,
            };
            let shot = e.fired_at.is_some_and(|t| v.g.tick < t + 45);
            let k = was.get(&e.id).copied().unwrap_or(0.0) + dt * if shot { 6.0 } else if near { 1.5 } else { -1.2 };
            if k > 0.0 {
                self.bays.insert(e.id, k.min(1.0));
            }
        }
    }

    /// A unit's shot that goes off as a row of blasts: a stick of bombs, or
    /// a line charge.
    fn row(&mut self, v: &View, by: EntityId, from: (i32, i32), to: (i32, i32)) {
        let Some((e, d)) = v.g.entities.get(&by).and_then(|e| Some((e, cat::def_of(e)?))) else { return };
        let line = &d["w"]["line"];
        if !line.is_object() {
            return;
        }
        let num = |k: &str, o: f64| line[k].as_f64().unwrap_or(o) as f32;
        let (n, step, gap, fall) = (num("n", 8.0), num("step", 3.0), num("gap", 0.1), num("fall", 1.0));
        let (a, b) = (Vec2::new(from.0 as f32, from.1 as f32) / 1000.0, Vec2::new(to.0 as f32, to.1 as f32) / 1000.0);
        let dir = (b - a).normalize_or(Vec2::X);
        let long = step * (n - 1.0);
        let team = v.g.players.get(e.owner).map_or(u8::MAX, |p| p.team);
        let own = v.team == u8::MAX || v.team == team;
        let first = line["from"].as_f64().map_or((b - a).length() - long / 2.0, |f| f as f32);
        let rope = !line["from"].is_null();
        self.calls.push(Call {
            w: if rope { W::Charge } else { W::Stick },
            n: 0,
            of: n as usize,
            team,
            at: a + dir * (first + long / 2.0),
            r: long / 2.0,
            dir,
            t0: v.now,
            own,
            arms: if rope { ("", 1.0, 1.0) } else { ("pw:jdam", 0.62, 0.9) },
            from: Vec::new(),
            bomber: (!rope).then_some((by, fall)),
        });
        if rope {
            // From the launcher at the back of the hull.
            let p = (v.drawn)(by).unwrap_or(Vec3::new(a.x, (v.ground)(a.x, a.y), a.y));
            self.ropes.push(Rope { from: p - flat(dir) * 2.5 + Vec3::Y * 2.0, dir, reach: first + long + 4.1, t0: v.now, first: first + 2.5, fall, step, gap, own, run: None });
        }
    }

    /// Line charges: the rocket goes up steep, the rope snakes out behind
    /// it, falls, lies a moment, then goes end to end.
    fn unroll(&mut self, fx: &mut Fx, v: &View, dt: f32) {
        const UP: f32 = 0.9;
        const N: usize = 40;
        let now = v.now;
        let soil = self.soil.unwrap_or(SOIL);
        self.ropes.retain(|o| now < o.t0 + o.fall + o.reach / o.step * o.gap + 0.2);
        for o in &mut self.ropes {
            let d = flat(o.dir);
            let side = Vec3::new(-o.dir.y, 0.0, o.dir.x);
            let end = o.from + d * o.reach;
            if !(o.own || (v.sees)(o.from.x, o.from.z) || (v.sees)(end.x, end.z)) {
                continue;
            }
            fx.open = o.own;
            let t = now - o.t0;
            let base = (v.ground)(end.x, end.z);
            let path = |q: f32| {
                let mut p = o.from + d * o.reach * q;
                p.y = o.from.y + (base - o.from.y) * q + o.reach * 1.35 * q * (1.0 - q);
                p
            };
            let u = (t / UP).clamp(0.0, 1.0);
            if o.run.is_none() {
                // Off the rail in its own dust.
                o.run = Some(0.0);
                fx.glow(o.from, Vec3::ZERO, 0.2, 3.0, 2.0, [2.0, 1.2, 0.5], 0.9);
                for _ in 0..20 {
                    let a = fx.rnd(0.0, TAU);
                    let j = Vec3::new(a.cos(), 0.0, a.sin()) * fx.rnd(1.5, 5.0) - d * fx.rnd(0.0, 4.0) + Vec3::Y * fx.rnd(0.4, 2.0);
                    let l = fx.rnd(1.6, 3.0);
                    let c = if fx.rnd(0.0, 1.0) < 0.5 { soil } else { [0.82, 0.79, 0.73] };
                    fx.smoke(o.from - d * 1.2 - Vec3::Y * 0.8, j, l, 0.8, 3.6, c, 0.55, 0.1, 1.3);
                }
            }
            if u < 1.0 {
                let (p, q) = (path(u), path((u + 0.02).min(1.0)));
                let along = (q - p).normalize_or(d);
                self.bodies.push(Body { model: "pw:mk22".into(), base: aim(p, along), owner: usize::MAX, pose: 0.0 });
                fx.glow(p - along * 0.9, Vec3::ZERO, v.dt * 2.0, 1.5, 1.1, [1.9, 1.1, 0.45], 0.9);
                fx.beam(p - along * 2.6, p - along * 0.7, 0.24, v.dt * 3.0, [2.2, 1.25, 0.5], 1.2);
                let was = path(((t - dt) / UP).clamp(0.0, 1.0));
                let mut run = o.run.unwrap_or(0.0) + (p - was).length();
                while run >= 0.8 {
                    run -= 0.8;
                    let at = p - along * (run + 0.9) + side * fx.rnd(-0.12, 0.12);
                    let l = fx.rnd(1.6, 2.8);
                    let j = side * fx.rnd(-0.5, 0.5) + Vec3::Y * fx.rnd(-0.2, 0.4);
                    fx.smoke(at, j, l, 0.35, fx.rnd(1.1, 1.8), [0.84, 0.81, 0.75], 0.34, 0.1, 1.0);
                }
                o.run = Some(run);
            }
            // The rope follows slack, in curves that never pull straight.
            let down = ((t - UP * 0.85) / 0.4).clamp(0.0, 1.0);
            let spot = |j: usize| {
                let k = j as f32 / N as f32;
                let mut p = path(u * k) + side * ((k * 15.0 + o.from.x).sin() * 0.45 + (k * 31.0).sin() * 0.16) * (k * 6.0).min(1.0) * u;
                p.y -= (k * TAU * 0.5).sin() * 1.9 * u;
                let floor = (v.ground)(p.x, p.z) + 0.08;
                p.y = floor + (p.y - floor).max(0.0) * (1.0 - down * down);
                p
            };
            for j in 0..N {
                let out = o.reach * (j as f32 + 0.5) / N as f32;
                let gone = ((out - o.first) / o.step + 0.5).max(0.0).floor();
                if t >= o.fall + o.gap * gone {
                    continue;
                }
                let (a, b) = (spot(j), spot(j + 1));
                let l = (b - a).length();
                if l > 0.02 {
                    self.bodies.push(Body { model: "pw:charge".into(), base: aim((a + b) * 0.5, b - a) * Mat4::from_scale(Vec3::new(1.0, 1.0, l * 1.04)), owner: usize::MAX, pose: 0.0 });
                }
            }
            fx.open = false;
        }
    }

    /// A power called at (x, z), or a lone vehicle (`lone`: which, and in
    /// how many seconds) being flown in.
    fn call(&mut self, fx: &mut Fx, v: &View, owner: usize, id: &str, x: f32, z: f32, lone: Option<(&str, f32)>) {
        let Some(p) = v.g.players.get(owner) else { return };
        let team = p.team;
        let at = Vec2::new(x, z);
        let r = cat::power(id).map_or(10.0, |d| cat::n(d, "r")) as f32;
        let hq = v.g.nearest_hq(owner, (x * 1000.0) as i32, (z * 1000.0) as i32);
        let from = hq.map_or(at - Vec2::X, |e| Vec2::new(e.x as f32 / 1000.0, e.z as f32 / 1000.0));
        let dir = (at - from).normalize_or(Vec2::X);
        let t0 = v.now + lone.map_or(0.0, |l| l.1 - 4.4);
        let here = Vec3::new(x, (v.ground)(x, z), z);
        let own = v.team == u8::MAX || v.team == team;
        // Lower for a camera close to the ground; over any hill in the way.
        let hill = (-7..=7).flat_map(|i| [-14.0, 0.0, 14.0].map(|s| at + dir * i as f32 * 10.0 + dir.perp() * s)).map(|q| (v.ground)(q.x, q.y)).fold(f32::MIN, f32::max);
        let run = Run { t0, here, d: flat(dir), low: (v.cam.2 / 95.0).clamp(0.68, 1.12), lift: (hill - here.y - 2.0).clamp(0.0, 30.0), near: 6.0 };
        // The turn onto the run is flown on the side that keeps them on screen.
        let far = if dir.x * dir.y < 0.0 { -1.0 } else { 1.0 };
        let mut fly: Vec<Plane> = Vec::new();
        let mut from = Vec::new();
        let mut spell_from = 0..0;
        let first = self.flown;
        let go = |fly: &mut Vec<Plane>, model: &'static str, way: Vec<(f32, Vec3)>| {
            let mut p = Plane::new(model, owner, own, here);
            p.id = first + fly.len() as u32;
            p.way = way;
            fly.push(p);
            fly.len() - 1
        };
        let v3 = Vec3::new;
        match id {
            "strike" | "paveway" => {
                // In off the turn as a pair, steady over the release, then
                // burners, up, and break apart.
                let us = id == "strike";
                let come = [(0.0, -152.0, 98.0, 36.0), (0.9, -114.0, 58.0, 29.0), (1.7, -81.0, 28.0, 23.5), (2.3, -55.0, 11.0, 20.5), (2.9, -29.0, 2.5, 19.0), (3.4, -8.0, 0.0, 19.0), (3.8, 9.0, 0.0, 19.5)];
                let part = [(4.4, 36.0, 1.5, 21.5), (5.0, 66.0, 11.0, 27.5), (5.5, 93.0, 29.0, 34.0), (6.2, 130.0, 70.0, 43.0), (7.2, 180.0, 150.0, 54.0)];
                for (k, m) in [1.0, -1.0].into_iter().enumerate() {
                    let pts: Vec<_> = come.iter().map(|&(t, a, s, h)| (t, a, s * far, h)).chain(part.iter().map(|&(t, a, s, h)| (t, a, s * m, h))).collect();
                    let i = go(&mut fly, if us { "u:c_raptor" } else { "u:b_typhoon" }, run.way(&pts, 1.0, 0.0, v3(-8.0 * k as f32, 7.0 * m, 1.8 * k as f32)));
                    let p = &mut fly[i];
                    p.burn = (t0 + 3.75 + 0.12 * k as f32, f32::MAX);
                    p.flares = t0 + 4.3 + 0.15 * k as f32;
                    p.doors = (t0 + 1.7, t0 + 3.2);
                    let (mdl, s, _) = arms(id);
                    for x in [1.0, -1.0] {
                        p.load.push(Load { model: mdl, k: s, at: if us { v3(0.24 * x, 0.1, 0.05) } else { v3(1.8 * x, 0.3, -0.9) }, until: f32::MAX, inside: us });
                    }
                }
                from = (0..4).map(|i| (first + i as u32 % 2, i / 2, 1.2)).collect();
            }
            "stormshadow" | "stormsalvo" => {
                // The missiles go out under the wings of Typhoons, low over
                // the base with burners lit.
                let (role, n) = if id == "stormsalvo" { ("super", 4) } else { ("tech", 2) };
                if let Some(e) = crate::liftoff::site(v, owner, role) {
                    let (ex, ez) = (e.x as f32 / 1000.0, e.z as f32 / 1000.0);
                    let home = v3(ex, (v.ground)(ex, ez), ez);
                    self.lifts.sky.push((home, t0 + 12.0));
                    let out = Run { t0, here: home, d: flat(dir), low: 1.0, lift: 0.0, near: 0.0 };
                    for k in 0..n {
                        let (back, m) = (k as f32 * -11.0, [0.0, 9.0, -9.0, 18.0][k]);
                        let i = go(&mut fly, "u:b_typhoon", out.way(&[(0.0, -98.0, 5.0, 18.0), (0.6, -56.0, 1.5, 15.0), (1.1, -18.0, 0.0, 14.0), (1.6, 22.0, 0.0, 16.0), (2.2, 74.0, 0.0, 23.0), (3.0, 150.0, 0.0, 38.0), (3.8, 232.0, 0.0, 58.0)], far, 0.0, v3(back, m, 1.2 * k as f32)));
                        let p = &mut fly[i];
                        p.home = home;
                        p.burn = (t0 + 0.2, f32::MAX);
                        for x in [1.0, -1.0] {
                            p.load.push(Load { model: "pw:stormshadow", k: 0.95, at: v3(1.75 * x, 0.12, -0.6), until: f32::MAX, inside: false });
                        }
                    }
                }
            }
            "carpet" => {
                let i = go(&mut fly, "pw:b52", run.way(&[(0.0, -152.0, 52.0, 30.0), (1.5, -103.0, 17.0, 26.0), (2.6, -65.0, 2.0, 23.5), (3.3, -41.0, 0.0, 23.0), (4.3, -6.0, 0.0, 22.5), (6.0, 54.0, 0.0, 22.5), (7.0, 90.0, 3.0, 24.0), (8.4, 138.0, 18.0, 31.0), (10.0, 186.0, 55.0, 43.0), (12.0, 236.0, 118.0, 55.0)], far, 0.0, Vec3::ZERO));
                fly[i].doors = (t0 + 2.2, t0 + 6.2);
                for k in 0..14 {
                    let x = if k % 2 == 0 { 0.35 } else { -0.35 };
                    fly[i].load.push(Load { model: "pw:slick", k: 1.1, at: v3(x, -0.8, 4.8 - (k / 2) as f32 * 0.6), until: f32::MAX, inside: true });
                    from.push((first, k, 1.25));
                }
            }
            "mop" => {
                let i = go(&mut fly, "pw:b21", run.way(&[(0.0, -128.0, 62.0, 38.0), (1.4, -77.0, 24.0, 31.0), (2.4, -42.0, 3.0, 28.0), (2.9, -25.0, 0.0, 27.5), (3.5, -7.0, 0.0, 27.0), (4.4, 21.0, 0.0, 27.0), (5.4, 54.0, 3.0, 28.5), (6.6, 98.0, 16.0, 38.0), (8.0, 150.0, 48.0, 47.0), (9.8, 214.0, 112.0, 58.0)], far, 0.0, Vec3::ZERO));
                fly[i].doors = (t0 + 1.9, t0 + 4.0);
                for k in 0..3 {
                    fly[i].load.push(Load { model: "pw:mop", k: 0.8, at: v3([0.0, 0.42, -0.42][k], -0.6, 0.95), until: f32::MAX, inside: true });
                    from.push((first, k, 1.9));
                }
            }
            "dronestrike" => {
                // Three of them wheel over the place from three sides.
                for k in 0..3 {
                    let i = go(&mut fly, "u:c_reaper", run.turned(k as f32 * TAU / 3.0 + 0.5).orbit(66.0, 1.3, 7.5, 25.0, 20.0, 20.0 + 1.5 * k as f32));
                    fly[i].load.push(Load { model: "pw:hellfire", k: 1.0, at: v3(1.95, -0.3, 0.1), until: f32::MAX, inside: false });
                    from.push((first + k as u32, 0, 0.72));
                }
            }
            "brimstone" => {
                let i = go(&mut fly, "u:b_typhoon", run.way(&[(0.0, -136.0, 86.0, 36.0), (0.6, -100.0, 59.0, 28.0), (1.2, -68.0, 37.0, 23.0), (1.8, -40.0, 21.5, 20.5), (2.4, -13.0, 13.5, 20.0), (3.0, 14.0, 14.0, 21.0), (3.6, 43.0, 24.0, 26.0), (4.3, 84.0, 50.0, 37.0), (5.2, 140.0, 102.0, 49.0), (6.2, 200.0, 180.0, 62.0)], far, 0.0, Vec3::ZERO));
                fly[i].burn = (t0 + 3.05, f32::MAX);
                fly[i].flares = t0 + 3.3;
                for k in 0..6 {
                    let x = [1.23, -1.23, 1.63, -1.63, 1.43, -1.43][k];
                    fly[i].load.push(Load { model: "pw:brimstone", k: 1.05, at: v3(x, if k < 4 { 0.26 } else { 0.1 }, -0.4), until: f32::MAX, inside: false });
                    from.push((first, k, 0.72));
                }
            }
            "ewjam" => {
                go(&mut fly, "pw:growler", run.orbit(150.0, 2.0, 30.5, 25.0, 25.0, 20.0));
                spell_from = 0..1;
            }
            "ukjam" => {
                // The teams' own drones, up from their side of the field.
                for k in 0..3 {
                    go(&mut fly, "pw:ewdrone", run.turned(k as f32 * 0.5 - 0.5).orbit(105.0, 2.0 + 0.25 * k as f32, 30.0, 17.0 + 3.0 * k as f32, 13.0, 14.0 + 2.5 * k as f32));
                }
                spell_from = 0..3;
            }
            "airdrop" | "paradrop" | "vdvdrop" | "airlift" | "arsenal" => {
                let model = match id {
                    "paradrop" => "pw:a400m",
                    "vdvdrop" => "pw:il76",
                    _ => "pw:c17",
                };
                let i = go(&mut fly, model, run.way(&[(0.0, -70.0, 14.0, 24.5), (1.0, -26.0, 1.5, 22.5), (1.7, 2.0, 0.0, 22.0), (2.6, 37.0, 0.0, 22.5), (3.6, 78.0, 4.0, 25.0), (5.0, 136.0, 24.0, 36.0), (6.8, 204.0, 74.0, 48.0)], far, if id == "airlift" { 0.3 } else { 0.0 }, Vec3::ZERO));
                fly[i].doors = (t0 - 0.5, t0 + 2.6);
            }
            "an2drop" => {
                for (k, (a, s, h)) in [(0.0, 7.0, 0.0), (-11.0, -8.0, 1.5)].into_iter().enumerate() {
                    go(&mut fly, "u:k_an2", run.way(&[(0.0, -62.0, 3.0, 18.0), (1.0, -28.0, 0.5, 15.0), (2.0, 4.0, 0.0, 15.0), (3.2, 40.0, 0.0, 16.0), (4.6, 84.0, 8.0, 20.0), (6.6, 146.0, 36.0, 28.0)], far, 0.06 * k as f32, v3(a, s, h)));
                }
            }
            "chinook" => {
                // In low with the load slung, set it down, and away.
                let low = Run { low: 1.0, lift: 0.0, near: 0.0, ..run };
                let i = go(&mut fly, "u:c_chinook", low.way(&[(0.0, -92.0, 26.0, 24.0), (1.2, -48.0, 9.0, 16.0), (2.4, -15.0, 1.0, 9.0), (3.3, -1.5, 0.0, 5.4), (4.0, 0.0, 0.0, 4.25), (4.7, 0.5, 0.0, 5.2), (5.7, 7.0, 0.0, 9.0), (7.0, 34.0, 6.0, 15.0), (9.0, 100.0, 30.0, 26.0)], far, 0.0, Vec3::ZERO));
                fly[i].face = Some(run.d);
                fly[i].sling = t0 + 4.0;
            }
            "terror" => {
                let i = go(&mut fly, "pw:speaker", run.way(&[(0.0, -46.0, 12.0, 30.0), (0.9, -4.0, 1.0, 17.0), (1.6, 0.0, 0.0, 15.5), (8.0, 0.0, 0.0, 15.5), (9.4, 34.0, 9.0, 30.0), (10.6, 78.0, 22.0, 44.0)], far, 0.0, Vec3::ZERO));
                fly[i].face = Some(run.d);
                spell_from = 0..1;
            }
            _ => {}
        }
        if let Some((w, of)) = weapon(id) {
            self.calls.push(Call { w, n: 0, of, team, at, r, dir, t0, own, arms: arms(id), from, bomber: None });
            if own {
                self.ours.push((at, r + 12.0, t0 + 32.0));
            }
        }
        let ids = spell_from.map(|i| self.flown + i as u32).collect::<Vec<_>>();
        let spell = |kind, t0: f32, secs: f32| Spell { kind, at: here, r, t0, t1: t0 + secs, next: 0.0, own, from: ids.clone() };
        match id {
            "ewjam" | "ukjam" => self.spells.push(spell(Area::Jam, t0 + 2.0, 30.0)),
            "blackout" => self.spells.push(spell(Area::Blackout, t0, 25.0)),
            "heist" => self.spells.push(spell(Area::Heist, t0, 10.0)),
            "terror" => self.spells.push(spell(Area::Broadcast, t0 + 0.6, 7.4)),
            "recon" | "firmware" if own => self.spells.push(spell(Area::Scan, t0, 2.4)),
            "ambush" | "tunnelraid" => self.acts.push((t0, Act::Burrow, here, 7.0, dir, own)),
            "decoys" => {
                for e in v.g.entities.values().filter(|e| e.owner == owner && e.catalog_id.as_deref().is_some_and(|c| c.ends_with("_decoy"))) {
                    let (ex, ez) = (e.x as f32 / 1000.0, e.z as f32 / 1000.0);
                    if (Vec2::new(ex, ez) - at).length() < 18.0 {
                        self.acts.push((t0, Act::Puff, Vec3::new(ex, (v.ground)(ex, ez), ez), 4.0, dir, own));
                    }
                }
            }
            "repair" if own => {
                for e in v.g.entities.values().filter(|e| e.owner == owner && e.kind == EntityKind::Unit && e.inside.is_none()) {
                    let (ex, ez) = (e.x as f32 / 1000.0, e.z as f32 / 1000.0);
                    if (Vec2::new(ex, ez) - at).length() < r {
                        fx.heal(Vec3::new(ex, (v.ground)(ex, ez), ez));
                    }
                }
            }
            "airlift" | "chinook" | "scraprun" => {
                // Pallets under canopies, the slung crate, or a smugglers' stack.
                let n = if id == "airlift" { 3 } else { 1 };
                for i in 0..n {
                    let q = at + dir * (i as f32 - (n - 1) as f32 * 0.5) * 6.5;
                    let to = Vec3::new(q.x, (v.ground)(q.x, q.y), q.y);
                    let (t0, t1) = if n == 3 { (t0 + 1.55 + i as f32 * 0.16, t0 + 3.8 + i as f32 * 0.1) } else { (t0 + 4.0, t0 + 4.0) };
                    let from = fly.first().filter(|_| n == 3).map(|p| (p.base(t0).transform_point3(v3(0.0, -1.2, -7.0)), p.speed(t0)));
                    self.drops.push(Drop { model: "crate".into(), owner, to, t0, t1, canopies: n % 2 * (n / 3), size: 0.8, drift: dir, own, from });
                    if n == 1 {
                        self.acts.push((t1, Act::Puff, to, 4.0, dir, own));
                    }
                }
            }
            "firestorm" => {
                // The rocket that lays the cloud; the sim only knows the blast.
                let lands = t0 + 1.7;
                self.rounds.push(Round { w: W::Canister, own, arms: arms(id), start: None, bomber: None, twin: false, key: (i32::MIN, 1), target: None, to: here, dir, r, begins: lands - flight(W::Canister), lands, i: 0, last: None, y: 0.0, buried: false });
            }
            _ => {}
        }
        // Units under canopies: land where, and when, the sim will put them.
        let drop = lone.map(|(u, secs)| (v.now + secs, vec![u.to_owned()])).or_else(|| {
            v.g.pending.iter().rev().find_map(|p| match &p.effect {
                Effect::Reinforce { owner: o, units, at: Some(q), .. } if *o == owner && (Vec2::new(q.0 as f32, q.1 as f32) / 1000.0 - at).length() < 1.0 => Some((p.at as f32 / TPS, units.clone())),
                _ => None,
            })
        });
        if let Some((t1, units)) = drop {
            if lone.is_some() {
                self.acts.push((t1, Act::Puff, here + v3(3.5, 0.0, 0.0), 6.0, dir, own));
            }
            for (i, u) in units.iter().enumerate() {
                let a = (i * 32 / units.len() % 32) as f32 / 32.0 * TAU;
                let q = at + Vec2::new(a.cos(), a.sin()) * 3.5;
                let to = Vec3::new(q.x, (v.ground)(q.x, q.y), q.y);
                let heavy = cat::cat().unit(u).is_some_and(|d| cat::s(d, "mk") != "inf");
                let out = t1 - if lone.is_some() { 3.2 } else { 2.15 } + i as f32 * if heavy { 0.2 } else { 0.1 };
                let from = (!fly.is_empty()).then(|| {
                    let p = &fly[i % fly.len()];
                    let door = if p.model == "u:k_an2" { v3(-0.9, 0.9, -1.5) } else if heavy { v3(0.0, -1.2, -7.0) } else { v3(if i % 2 == 0 { 1.9 } else { -1.9 }, -0.6, -4.5) };
                    (p.base(out).transform_point3(door), p.speed(out))
                });
                self.drops.push(Drop { model: format!("u:{u}"), owner, to, t0: out, t1, canopies: if lone.is_some() { 11 } else if heavy { 3 } else { 1 }, size: if heavy { 1.0 } else { 0.55 }, drift: dir, own, from });
            }
        }
        self.flown += fly.len() as u32;
        self.planes.append(&mut fly);
    }

    /// Tie blasts newly on the simulation's list to the power they came from.
    fn bind(&mut self, v: &View) {
        let tick = v.g.tick;
        if self.seen.len() > 400 {
            self.seen.retain(|k| k.0 + 60 > tick);
        }
        for p in &v.g.pending {
            let (key, team, at, r, target) = match &p.effect {
                Effect::Blast { x, z, r, team, .. } => ((p.at, i64::from(*x), i64::from(*z)), *team, (*x, *z), *r, None),
                Effect::Homing { target, r, team, .. } => {
                    let Some(e) = v.g.entities.get(target) else { continue };
                    ((p.at, i64::from(*target), i64::MIN), *team, (e.x, e.z), *r, Some(*target))
                }
                _ => continue,
            };
            if !self.seen.insert(key) {
                continue;
            }
            let q = Vec2::new(at.0 as f32, at.1 as f32) / 1000.0;
            let mut best: Option<(usize, f32)> = None;
            for (i, c) in self.calls.iter().enumerate() {
                let d = (c.at - q).length();
                if c.team == team && c.n < c.of && matches!(c.w, W::Harm | W::Unseen) == target.is_some() && d <= c.r * 1.3 + 32.0 && best.is_none_or(|b| d < b.1) {
                    best = Some((i, d));
                }
            }
            let Some((i, _)) = best else { continue };
            let c = &mut self.calls[i];
            let n = c.n;
            c.n += 1;
            let w = if c.w == W::Fuel && n > 0 { W::Burn } else { c.w };
            let lands = p.at as f32 / TPS;
            let to = Vec3::new(q.x, (v.ground)(q.x, q.y), q.y);
            if w == W::Rods && n == 0 {
                // Low cloud drawing over the target, for the rods to come through.
                self.acts.push((lands - 1.8, Act::Cloud, to, c.r, c.dir, c.own));
            }
            let mut begins = (lands - flight(w)).max(c.t0);
            // Off the aircraft that brought it: one each, or shared out.
            let each = (c.from.len() / c.of.max(1)).max(1);
            if let Some((_, fall)) = c.bomber {
                begins = (lands - fall).max(c.t0);
            }
            let mut starts = Vec::new();
            for k in 0..each {
                if let Some(&(id, load, lead)) = c.from.get(n * each + k) {
                    begins = (lands - lead).max(v.now);
                    if let Some(q) = self.planes.iter_mut().find(|q| q.id == id) {
                        starts.push(q.release(load, begins));
                    }
                }
            }
            let one = Round {
                w,
                own: c.own,
                arms: c.arms,
                start: starts.first().copied(),
                bomber: c.bomber.map(|b| b.0),
                twin: false,
                key: at,
                target,
                to,
                dir: c.dir,
                r: r as f32 / 1000.0,
                begins,
                lands,
                i: n,
                last: None,
                y: 0.0,
                buried: false,
            };
            for (k, &start) in starts.iter().enumerate().skip(1) {
                let late = 0.13 * k as f32;
                let to = to + Vec3::new(1.6, 0.0, -1.2) * if n % 2 == 0 { 1.0 } else { -1.0 };
                self.rounds.push(Round { start: Some(start), twin: true, key: (i32::MIN, 0), to, lands: lands + late, begins: begins + late * 0.6, ..one });
            }
            self.rounds.push(one);
        }
    }
}

/* ---------- what flies ---------- */

/// What a round leaves behind it on its way in.
struct Trail {
    /// Light streak: width, how many seconds of flight it spans, colour.
    streak: (f32, f32, [f32; 3]),
    /// Smoke or vapour: width new and old, seconds, colour, opacity.
    smoke: (f32, f32, f32, [f32; 3], f32),
    glow: f32,
}

fn trail(w: W) -> Trail {
    const HOT: [f32; 3] = [2.2, 1.25, 0.5];
    const WHITE: [f32; 3] = [0.9, 0.89, 0.87];
    const AIR: [f32; 3] = [0.95, 0.96, 0.98];
    const NONE: (f32, f32, f32, [f32; 3], f32) = (0.0, 0.0, 0.0, WHITE, 0.0);
    match w {
        // Burnt out long before: only torn air behind them, no flame.
        W::Ballistic | W::Hwasong => Trail { streak: (0.0, 0.0, HOT), smoke: (0.5, 2.6, 1.8, AIR, 0.5), glow: 0.0 },
        W::Rocket => Trail { streak: (0.0, 0.0, HOT), smoke: (0.35, 1.9, 1.5, AIR, 0.45), glow: 0.0 },
        // The old one tumbles in leaking what fuel it has left.
        W::Scud => Trail { streak: (0.0, 0.0, HOT), smoke: (0.9, 4.2, 2.8, [0.72, 0.66, 0.58], 0.7), glow: 0.0 },
        W::Glide => Trail { streak: (0.0, 0.0, HOT), smoke: (0.28, 1.5, 1.5, AIR, 0.55), glow: 0.0 },
        W::Tomahawk | W::Storm | W::Kalibr => Trail { streak: (0.0, 0.0, HOT), smoke: NONE, glow: 0.7 },
        W::Shell => Trail { streak: (0.2, 0.05, [1.5, 1.1, 0.7]), smoke: NONE, glow: 0.0 },
        W::Mortar => Trail { streak: (0.1, 0.05, [0.8, 0.75, 0.7]), smoke: NONE, glow: 0.0 },
        W::Decoy => Trail { streak: (0.3, 0.05, HOT), smoke: (0.4, 1.8, 1.4, WHITE, 0.5), glow: 1.2 },
        // Low-smoke motors: a thin grey line.
        W::Atgm => Trail { streak: (0.2, 0.04, HOT), smoke: (0.22, 1.3, 1.5, [0.8, 0.8, 0.79], 0.55), glow: 1.1 },
        W::Harm => Trail { streak: (0.3, 0.05, HOT), smoke: (0.4, 2.2, 2.0, WHITE, 0.6), glow: 1.6 },
        W::Unseen => Trail { streak: (0.13, 0.05, [0.9, 0.86, 0.8]), smoke: NONE, glow: 0.0 },
        W::Canister => Trail { streak: (0.5, 0.05, HOT), smoke: (0.7, 3.2, 2.0, WHITE, 0.7), glow: 2.2 },
        _ => Trail { streak: (0.0, 0.0, HOT), smoke: NONE, glow: 0.0 },
    }
}

/// Rods in one Oreshnik cluster.
const RODS: usize = 6;

/// Where rod `j` of warhead `i` comes down, off the middle, as a fraction
/// of the blast radius, and how long before the last of them it lands.
fn rod(i: usize, j: usize) -> (Vec2, f32) {
    let a = (j as f32 + hash(i, j)) / RODS as f32 * TAU;
    let d = if j == 0 { 0.0 } else { 0.3 + 0.4 * hash(j, i + 7) };
    (Vec2::new(a.cos(), a.sin()) * d, (RODS - 1 - j) as f32 * 0.022)
}

impl Strikes {
    fn fly(&mut self, fx: &mut Fx, v: &View, dt: f32) {
        let now = v.now;
        let mut arrived = Vec::new();
        let mut entered = Vec::new();
        let mut paired = Vec::new();
        for s in &mut self.rounds {
            if now < s.begins {
                continue;
            }
            // A homing round follows its target.
            if let Some(e) = s.target.and_then(|t| v.g.entities.get(&t)).filter(|e| e.hp > 0) {
                let (x, z) = (e.x as f32 / 1000.0, e.z as f32 / 1000.0);
                s.to = Vec3::new(x, (v.ground)(x, z), z);
                s.key = (e.x, e.z);
                if s.w == W::Harm && s.arms.0 == HALES {
                    // Into it, not over it as against a radar.
                    s.to.y += crate::edges::model_of(e).map_or(1.0, |m| m.top * 0.7).min(8.0) - 3.5;
                }
            }
            if s.w == W::Rods {
                for j in 0..RODS {
                    let (off, early) = rod(s.i, j);
                    let shift = flat(off * s.r);
                    let at = s.at(now + early) + shift;
                    if now + early < s.lands + 0.03 && (s.own || (v.sees)(at.x, at.z)) {
                        fx.open = s.own;
                        let tail = s.at(now + early - 0.075) + shift;
                        fx.beam(tail, at, 0.55, dt.max(v.dt) * 3.0, [2.3, 1.9, 1.5], 1.3);
                        fx.glow(at, Vec3::ZERO, v.dt * 2.0, 2.2, 1.6, [2.0, 1.6, 1.2], 0.9);
                        self.bodies.push(Body { model: s.arms.0.into(), base: aim(at, at - tail) * Mat4::from_scale(Vec3::splat(s.arms.1)), owner: usize::MAX, pose: 0.0 });
                    }
                }
                continue;
            }
            if let Some(id) = s.bomber.take() {
                // Out of the bay of an aircraft that has flown on meanwhile.
                if let Some(at) = (v.drawn)(id) {
                    let speed = v.g.entities.get(&id).and_then(cat::def_of).map_or(20.0, |d| cat::n(d, "speed")) as f32;
                    let d = flat(s.dir);
                    let side = Vec3::new(-s.dir.y, 0.0, s.dir.x) * if s.i % 2 == 0 { 0.16 } else { -0.16 };
                    let p = at - d * speed * (now - s.begins) + side - Vec3::Y * 0.5;
                    // It falls short of the aircraft, never past its mark.
                    let along = ((s.to - p).dot(d) / (s.lands - s.begins).max(0.1)).clamp(0.0, speed);
                    s.start = Some((p, d * along));
                }
            }
            if s.buried || matches!(s.w, W::Fuel | W::Burn | W::Charge) {
                continue;
            }
            let p = match s.w {
                W::Tomahawk | W::Storm | W::Kalibr => s.cruise(now, dt, v.ground),
                _ => s.at(now),
            };
            let high = if matches!(s.w, W::Tomahawk | W::Storm | W::Kalibr) { self.lifts.above(p, now) * ((s.lands - now) / 1.6).clamp(0.0, 1.0) } else { 0.0 };
            let p = p + Vec3::Y * high;
            let was = s.last.unwrap_or(p);
            let d = p - was;
            let gone = d.length();
            s.last = Some(p);
            if s.w == W::Bunker && now >= s.lands - BURIED {
                s.buried = true;
                entered.push((s.to, s.r, s.own));
                continue;
            }
            if s.w == W::Canister && now >= s.lands {
                arrived.push((s.to, s.r, s.dir, s.own));
                s.lands = f32::NEG_INFINITY;
                continue;
            }
            if s.twin && now >= s.lands {
                paired.push(*s);
                s.lands = f32::NEG_INFINITY;
                continue;
            }
            // A side sees its own weapons all the way; the other side what
            // flies over ground it watches, or comes at it.
            let shown = s.own || (v.sees)(p.x, p.z) || (v.sees)(s.to.x, s.to.z);
            let along = if s.start.is_some() { (s.at(now + 0.02) - s.at(now - 0.02)).normalize_or(-Vec3::Y) } else { d.normalize_or(Vec3::ZERO) };
            if along == Vec3::ZERO || !shown || high > 60.0 {
                continue;
            }
            fx.open = true;
            let t = trail(s.w);
            let (model, k, half) = s.arms;
            if !model.is_empty() {
                self.bodies.push(Body { model: model.into(), base: aim(p, along) * Mat4::from_scale(Vec3::splat(k)), owner: usize::MAX, pose: 1.0 });
            }
            let tail = p - along * half;
            if t.streak.0 > 0.0 {
                let speed = if dt > 0.0 { gone / dt } else { 0.0 };
                fx.beam(tail - along * speed * t.streak.1, tail + along * 0.4, t.streak.0, v.dt * 3.0, t.streak.2, 1.2);
            }
            if t.glow > 0.0 {
                fx.glow(tail, Vec3::ZERO, v.dt * 2.0, t.glow, t.glow * 0.8, [1.9, 1.1, 0.45], 0.9);
            }
            if s.w == W::Glide {
                // Air burning on its nose, and a thread of it down each side.
                let nose = p + along * half * 1.3;
                fx.glow(nose, Vec3::ZERO, v.dt * 2.0, 2.1, 1.7, [2.2, 1.15, 0.5], 0.85);
                fx.beam(nose, nose - along * 4.2, 0.5, v.dt * 2.4, [2.0, 0.85, 0.35], 0.5);
            }
            let (w0, w1, life, col, a) = t.smoke;
            if a > 0.0 {
                // One unbroken ribbon for each round.
                let key = 1 << 61 | (s.begins.to_bits() as u64) << 24 ^ (s.i as u64) << 16 ^ (s.dir.x.to_bits() >> 16) as u64;
                fx.plume(key, tail, col, a, (w0, w1), life);
            }
        }
        // Rounds shot down or never heard of again.
        self.rounds.retain(|s| now < s.lands + 0.6);
        for s in paired {
            if s.own || (v.sees)(s.to.x, s.to.z) {
                fx.open = s.own;
                self.hit(fx, &s, s.to, s.r * 0.85);
            }
        }
        for (p, r, dir, own) in arrived {
            if own || (v.sees)(p.x, p.z) {
                fx.open = own;
                self.act(fx, Act::Aerosol, p, r, dir, own);
            }
        }
        for (p, r, own) in entered {
            if own || (v.sees)(p.x, p.z) {
                fx.open = own;
                // Straight in: a spout of dirt, then nothing for a moment.
                let mut k = self.kit(fx, p);
                k.column(p, r * 0.35, r * 0.6, 7);
                k.wall(p, r * 0.4, 8, 1.4, 0.4);
                self.jolt(p, r, 0.35);
            }
        }
    }

    /// Aircraft going over and whatever they drop.
    fn overhead(&mut self, fx: &mut Fx, v: &View, dt: f32) {
        let now = v.now;
        let sees = |p: Vec3| (v.sees)(p.x, p.z);
        self.planes.retain(|p| now < p.over());
        for p in &mut self.planes {
            if p.way.first().is_some_and(|w| now < w.0) {
                continue;
            }
            let at = p.spot(now);
            if !(p.own || sees(at) || sees(p.home)) {
                continue;
            }
            fx.open = true;
            p.draw(now, &mut self.bodies);
            p.dress(fx, now, dt, v.dt);
            let up = at.y - (v.ground)(at.x, at.z);
            if p.model == "u:c_chinook" && up < 13.0 {
                // Downwash.
                for _ in 0..fx.often(dt * 26.0) {
                    let a = fx.rnd(0.0, TAU);
                    let out = Vec3::new(a.cos(), 0.0, a.sin());
                    let soil = self.soil.unwrap_or(SOIL);
                    let l = fx.rnd(0.9, 1.6);
                    fx.smoke(Vec3::new(at.x, at.y - up + 0.3, at.z) + out * 3.0, out * fx.rnd(6.0, 11.0) + Vec3::Y * 0.8, l, 1.0, 3.6, soil, 0.4, 0.0, 1.8);
                }
            }
        }
        self.drops.retain(|d| now < d.t1 + if d.canopies > 3 { 7.5 } else { 2.6 });
        for d in &self.drops {
            if now < d.t0 || !(d.own || (v.sees)(d.to.x, d.to.z)) {
                continue;
            }
            let k = ((now - d.t0) / (d.t1 - d.t0).max(0.1)).clamp(0.0, 1.0);
            let left = 1.0 - k;
            let sway = (now * 2.1 + d.to.x).sin() * 0.09 * left;
            let at = match d.from {
                // Falls clear with the aircraft's speed, then hangs.
                Some((p, v0)) => {
                    let mut q = d.to.lerp(p, left * left) + v0 * (d.t1 - d.t0) * 0.55 * k * left * left;
                    q.y = d.to.y + (p.y - d.to.y) * (left * 0.8 + 0.2 * left * left * (1.0 - k * k));
                    q
                }
                None => d.to - flat(d.drift) * 9.0 * left + Vec3::Y * 27.0 * left.powf(1.1),
            };
            let down = (now - d.t1).max(0.0);
            let yaw = d.to.x * 1.7 + d.to.z + left * 0.6;
            let hang = Mat4::from_translation(at) * Mat4::from_rotation_y(yaw) * Mat4::from_rotation_z(sway);
            if down <= 0.0 || d.canopies == 0 {
                self.bodies.push(Body { model: d.model.clone(), base: hang, owner: d.owner, pose: if d.model == "crate" { 1.0 } else { 0.0 } });
            }
            if d.canopies == 0 {
                continue;
            }
            // Canopies open as it falls clear, then fold downwind.
            let many = d.canopies > 3;
            // A cluster fills only once it is well clear of the tail.
            let open = if many { ((k - 0.13) / 0.2).clamp(0.0, 1.0) } else { (k / 0.16).min(1.0) };
            let fold = (down / if many { 2.2 } else { 1.3 }).min(1.0);
            let shrink = if many { 1.0 } else { 1.0 - ((down - 1.8) / 0.8).clamp(0.0, 1.0) };
            let size = d.size;
            for c in 0..d.canopies {
                let a = c as f32 / d.canopies as f32 * TAU;
                // Eleven sit in two rings: three inside, eight round them.
                let (a, splay) = match c {
                    0..=2 if many => (c as f32 / 3.0 * TAU + 0.4, 0.32),
                    _ if many => ((c - 3) as f32 / 8.0 * TAU, 0.76),
                    _ => (a, if d.canopies > 1 { 0.34 } else { 0.0 }),
                };
                // One after another they sag to the ground, then lie there as cloth.
                let sunk = ((down - (c * 5 % 11) as f32 * 0.1) / 1.8).clamp(0.0, 1.0);
                let fold = if many { (sunk / 0.55).min(1.0) } else { fold };
                let heap = many && sunk > 0.55;
                let lean = Mat4::from_rotation_y(a) * Mat4::from_rotation_x(splay * (1.0 - fold));
                let mut slip = flat(d.drift) * fold * 3.0 + Vec3::Y * (1.2 * (1.0 - fold));
                if many {
                    // Let go of, they drag downwind.
                    let far = 4.5 + (c * 5 % 7) as f32 * 1.1;
                    slip += Vec3::new(a.sin(), 0.0, a.cos()) * splay.sin() * 8.4 * fold * (1.0 - 0.45 * fold) + flat(d.drift).normalize_or(Vec3::X) * (fold * 0.7 + sunk * 0.3) * far;
                    let hung = if heap { 0.0 } else { 8.1 * size * (1.0 - fold * 0.6) * fold };
                    slip.y += ((v.ground)(at.x + slip.x, at.z + slip.z) - at.y) * fold - hung - (down - 6.5).max(0.0) * 0.8;
                }
                let slip = Mat4::from_translation(slip);
                let q = |k: usize| (c * k % 11) as f32 / 10.0 - 0.5;
                if heap {
                    let t = (sunk - 0.55) / 0.45;
                    let yaw = d.drift.x.atan2(d.drift.y) + q(3) * 1.6;
                    let s = Vec3::new(0.95 + 0.4 * q(4), 1.3 - 0.45 * t, 0.85 + 0.2 * t + 0.4 * q(8)) * size;
                    self.bodies.push(Body { model: "pw:heap".into(), base: Mat4::from_translation(at) * slip * Mat4::from_rotation_y(yaw) * Mat4::from_scale(s), owner: d.owner, pose: 0.0 });
                    continue;
                }
                let wide = if many { open } else { 0.25 + 0.75 * open };
                let mut s = Vec3::new(size * wide * shrink, size * (1.0 - fold * 0.93), size * wide * shrink);
                if many {
                    s.y = size * (0.4 + 0.6 * open) * (1.0 - fold * 0.6);
                }
                self.bodies.push(Body { model: if many { "pw:dome" } else { "chute" }.into(), base: Mat4::from_translation(at) * slip * Mat4::from_rotation_z(sway) * lean * Mat4::from_scale(s.max(Vec3::splat(0.01))), owner: d.owner, pose: 0.0 });
            }
        }
    }

    /// Ground still burning after a strike, for as long as it does harm.
    fn fires(&mut self, fx: &mut Fx, v: &View, dt: f32) {
        self.left.retain(|l| l.till > v.now);
        let milli = |p: Vec2| ((p.x * 1000.0) as i32, (p.y * 1000.0) as i32);
        self.lit.retain(|l| v.g.zones.iter().any(|z| (z.x, z.z) == l.0) || self.left.iter().any(|f| milli(f.at) == l.0));
        self.ours.retain(|o| v.now < o.2);
        if self.lit.is_empty() && self.holes.len() > 12 {
            self.holes.clear();
        }
        // Where, how wide, seconds left, and whether it is this side's.
        let mut all: Vec<(Vec2, (i32, i32), f32, f32, bool)> = self.left.iter().map(|l| (l.at, milli(l.at), l.r, l.till - v.now, l.own)).collect();
        for z in v.g.zones.iter().filter(|z| !z.scorch) {
            let at = Vec2::new(z.x as f32, z.z as f32) / 1000.0;
            let own = self.ours.iter().any(|o| o.0.distance(at) < o.1);
            all.push((at, (z.x, z.z), z.r as f32 / 1000.0, z.until.saturating_sub(v.g.tick) as f32 / TPS, own));
        }
        all.retain(|a| a.4 || (v.sees)(a.0.x, a.0.y));
        let share = (10.0 / all.len().max(1) as f32).min(1.0) * (1.0 - fx.load()).max(0.2);
        for (c, key, r, left, own) in all {
            fx.open = own;
            let hole = self.holes.iter().any(|h| h.distance(c) < 1.0);
            let on = |o: Vec2| Vec3::new(c.x + o.x, (v.ground)(c.x + o.x, c.y + o.y) + 0.1, c.y + o.y);
            let chance = |i: usize| hash(i, key.0.unsigned_abs() as usize ^ (key.1.unsigned_abs() as usize) << 8).min(0.98);
            let (since, secs, rank, new) = match self.lit.iter().find(|l| l.0 == key) {
                Some(l) => (v.now - l.1, l.2, l.3, false),
                None => {
                    // Out on the water nothing burns, so it does not count.
                    let near = |l: &&((i32, i32), f32, f32, usize)| l.3 != AFLOAT && (l.0 .0 - key.0).abs().max((l.0 .1 - key.1).abs()) < 40_000;
                    let near = if on(Vec2::ZERO).y <= 0.1 { AFLOAT } else { self.lit.iter().filter(near).count() };
                    self.lit.push((key, v.now, left, near));
                    (0.0, left, near, true)
                }
            };
            if hole {
                let k = share * (left / 4.0).clamp(0.15, 1.0) * ((since - 0.8) / 2.0).clamp(0.0, 1.0) * dt;
                let at = on(Vec2::ZERO);
                for _ in 0..fx.often(k * 16.0) {
                    let p = at + Vec3::new(fx.rnd(-1.5, 1.5), 0.0, fx.rnd(-1.5, 1.5));
                    let (l, s) = (fx.rnd(0.6, 1.1), fx.rnd(1.6, 2.6));
                    let up = Vec3::new(fx.rnd(0.2, 0.8), fx.rnd(1.6, 3.0), fx.rnd(-0.2, 0.3));
                    fx.fire(p + Vec3::Y * s * 0.2, up, l, s, s * 0.4, 0.55, 0.3, 0.75);
                }
                for _ in 0..fx.often(k * 6.0) {
                    let (l, w) = (fx.rnd(4.5, 7.0), fx.rnd(6.0, 9.0));
                    let up = Vec3::new(fx.rnd(1.4, 2.4), fx.rnd(4.0, 5.6), fx.rnd(0.2, 0.9));
                    fx.smoke(at + Vec3::Y * 1.2, up, l, 1.5, w, [0.1, 0.095, 0.09], 0.75, 0.25, 0.3);
                }
                for _ in 0..fx.often(k * 1.6) {
                    fx.ground_glow(at, 3.2, 0.6);
                }
                continue;
            }
            // Few and unequal: a large fire or two for the whole strike, small
            // ones by them, and the rest only charred and smoking. How big
            // (0 no flame), and what part of the time it lasts. One burns for as
            // long as the ground does harm.
            let seats: &[(f32, f32)] = match rank % 8 {
                0 => &[(1.0, 1.2), (0.42, 0.7), (0.0, 0.95), (0.3, 0.45)],
                2 => &[(0.45, 0.8), (0.0, 0.9)],
                3 => &[(0.72, 0.88), (0.28, 0.55)],
                5 => &[(0.34, 0.5), (0.0, 0.8)],
                _ => &[(0.0, 0.85)],
            };
            let seats = &seats[..seats.len().min((r / 2.0) as usize).max(1)];
            let big = (0.7 + 0.24 * r).min(2.6);
            let main = Vec2::from_angle(chance(9) * TAU) * r * 0.3 * chance(8);
            let mut glow = None;
            for (i, &(size, part)) in seats.iter().enumerate() {
                // What only smokes does so out of the crater itself.
                let far = if size > 0.0 { big * 1.3 + r * 0.42 * chance(i + 4) } else { r * 0.3 };
                let o = if i == 0 { main } else { main + Vec2::from_angle(chance(i) * TAU) * far };
                let (at, seed) = (on(o), chance(i + 12));
                if at.y <= 0.1 + fx.level(at) {
                    continue; // open water
                }
                let wide = big * if size > 0.0 { size * (0.85 + 0.3 * seed) } else { 0.6 };
                if new && size > 0.0 {
                    fx.scorch_for(at, wide * 3.0 + 1.5, 240.0);
                }
                // Each catches and dies in its own time, sinking as it goes.
                let ends = secs * part * (0.9 + 0.1 * seed);
                let up = ((since - 0.7 - 0.5 * seed) / 1.2).clamp(0.0, 1.0);
                let flame = if size > 0.0 { up * ((ends - since) / (1.0 + 1.6 * size)).min(left / 1.2).clamp(0.0, 1.0) } else { 0.0 };
                let smoke = up * (left / 3.0).clamp(0.0, 1.0) * if flame > 0.0 { 0.75 } else { 0.42 };
                let tall = if size > 0.6 { 9.0 } else if size > 0.0 && flame > 0.0 { 0.0 } else { 5.0 + 3.0 * seed };
                fx.alight(at, wide, tall, flame, smoke, seed);
                if flame > 0.05 && glow.is_none() {
                    glow = Some((at, flame * (0.45 + 0.55 * size)));
                }
            }
            if let Some((p, up)) = glow.filter(|_| self.night > 0.0) {
                let k = 8.0 * up * self.night * (0.84 + 0.1 * (v.now * 11.0 + c.x).sin() + 0.06 * (v.now * 19.0 + c.y).sin());
                fx.shine.push(([p.x, p.y + 2.5, p.z, 28.0], [k, k * 0.36, k * 0.07, k]));
            }
        }
    }

    /// One-way drones: a kick off the launcher and a haze behind them.
    fn swarm(&mut self, fx: &mut Fx, v: &View, dt: f32) {
        let mut up = HashMap::new();
        for e in v.g.entities.values() {
            let (rocket, prop) = match e.catalog_id.as_deref() {
                Some("a_wave") => (true, true),
                Some("a_shahed" | "r_geran") => (false, true),
                Some("r_lancet" | "k_kamikaze" | "a_fpv") => (false, false),
                _ => continue,
            };
            if e.hp <= 0 || e.parked || e.inside.is_some() {
                continue;
            }
            let since = *self.drones.get(&e.id).unwrap_or(&v.now);
            up.insert(e.id, since);
            let Some(p) = (v.drawn)(e.id).filter(|p| (v.sees)(p.x, p.z)) else { continue };
            let age = v.now - since;
            if !self.drones.contains_key(&e.id) && !(prop && !rocket) {
                // Off the rail or out of the tube.
                for _ in 0..if rocket { 6 } else { 3 } {
                    let j = Vec3::new(fx.rnd(-2.0, 2.0), fx.rnd(0.2, 1.4), fx.rnd(-2.0, 2.0));
                    let l = fx.rnd(1.2, 2.2);
                    fx.smoke(p - Vec3::Y, j, l, 0.7, 3.0, [0.84, 0.82, 0.79], 0.5, 0.2, 1.2);
                }
                fx.glow(p, Vec3::ZERO, 0.18, 2.6, 1.6, [1.9, 1.1, 0.45], 0.9);
            }
            if rocket && age < 1.1 {
                // The booster burns, then falls away.
                fx.glow(p - Vec3::Y * 0.4, Vec3::ZERO, v.dt * 2.5, 1.5, 1.0, [2.0, 1.2, 0.5], 0.9);
                for _ in 0..fx.often(dt * 26.0) {
                    let j = Vec3::new(fx.rnd(-0.6, 0.6), fx.rnd(-0.6, 0.2), fx.rnd(-0.6, 0.6));
                    let l = fx.rnd(1.6, 2.6);
                    fx.smoke(p, j, l, 0.6, 2.6, [0.88, 0.87, 0.85], 0.6, 0.1, 1.0);
                }
            }
            if prop {
                for _ in 0..fx.often(dt * 9.0) {
                    let l = fx.rnd(0.8, 1.4);
                    fx.smoke(p, Vec3::Y * 0.2, l, 0.3, 1.3, [0.26, 0.25, 0.24], 0.3, 0.1, 1.0);
                }
            }
        }
        self.drones = up;
    }

    /* ---------- areas ---------- */

    fn spells(&mut self, fx: &mut Fx, v: &View) {
        let now = v.now;
        self.spells.retain(|s| now < s.t1);
        for s in &mut self.spells {
            if now < s.t0 {
                continue;
            }
            if !(s.own || (v.sees)(s.at.x, s.at.z)) {
                continue;
            }
            fx.open = true;
            let first = s.next == 0.0;
            let home = s.at + Vec3::Y * 1.5;
            for p in self.planes.iter().filter(|p| s.from.contains(&p.id)) {
                match s.kind {
                    Area::Jam => waves(fx, p.spot(now), home, 0.4, now, v.dt, [0.45, 0.55, 1.6], 0.5),
                    Area::Broadcast => {
                        for a in [0.4, 2.5, 4.6] {
                            let to = home + Vec3::new(f32::cos(a), 0.0, f32::sin(a)) * s.r * 1.4;
                            waves(fx, p.spot(now), to, 0.55, now, v.dt, [1.5, 0.75, 0.2], 0.4);
                        }
                    }
                    _ => {}
                }
            }
            // Four beats a second, or every frame for the sweep.
            if s.kind == Area::Scan {
                let k = (now - s.t0) / (s.t1 - s.t0) * 2.0 - 1.0;
                let half = (1.0 - k * k).max(0.0).sqrt() * s.r;
                let mut last: Option<Vec3> = None;
                for i in 0..=8 {
                    let (x, z) = (s.at.x + s.r * k, s.at.z + half * (i as f32 / 4.0 - 1.0));
                    let p = Vec3::new(x, (v.ground)(x, z) + 0.5, z);
                    if let Some(q) = last {
                        fx.beam(q, p, 0.7, 0.22, [0.25, 0.9, 1.3], 0.22);
                    }
                    last = Some(p);
                }
                if first {
                    s.next = 1.0;
                    fx.emit(Kind::Ring, s.at + Vec3::Y * 0.3, Vec3::ZERO, 2.2, s.r * 1.6, s.r * 2.1, [0.25, 0.75, 1.0], 0.35, 0.0, 0.0);
                }
                continue;
            }
            if now < s.next {
                continue;
            }
            s.next = now + 0.25;
            let beat = ((now - s.t0) * 4.0).round() as usize;
            let any = |fx: &Fx, lo: f32, hi: f32| {
                let (a, d) = (fx.rnd(0.0, TAU), fx.rnd(0.0, 1.0).sqrt() * s.r);
                let (x, z) = (s.at.x + a.cos() * d, s.at.z + a.sin() * d);
                Vec3::new(x, (v.ground)(x, z) + fx.rnd(lo, hi), z)
            };
            let ring = |fx: &mut Fx, c: [f32; 3], a: f32, life: f32| fx.emit(Kind::Ring, s.at + Vec3::Y * 0.4, Vec3::ZERO, life, s.r * 0.2, s.r * 2.1, c, a, 0.0, 0.0);
            // Buildings the power switched off, a few at a time.
            let dark = |fx: &Fx| -> Vec<(Vec3, f32)> {
                v.g.entities
                    .values()
                    .filter(|e| e.kind == EntityKind::Building && e.emp_ticks > 0)
                    .map(|e| (Vec3::new(e.x as f32 / 1000.0, 0.0, e.z as f32 / 1000.0), cat::def_of(e).map_or(2.0, |d| cat::n(d, "size")) as f32))
                    .filter(|(p, size)| (p.x - s.at.x).hypot(p.z - s.at.z) < s.r + size + 2.0 && fx.rnd(0.0, 1.0) < 0.3)
                    .take(6)
                    .map(|(p, size)| (Vec3::new(p.x, (v.ground)(p.x, p.z), p.z), size))
                    .collect()
            };
            match s.kind {
                Area::Jam => {
                    // The edge of the dead zone flickers, never all of it at once.
                    const N: usize = 44;
                    let edge = |i: usize| {
                        let (z, x) = (i as f32 / N as f32 * TAU).sin_cos();
                        let (x, z) = (s.at.x + x * s.r, s.at.z + z * s.r);
                        Vec3::new(x, (v.ground)(x, z) + 0.5, z)
                    };
                    for i in 0..N {
                        let on = hash(i, beat);
                        if on > 0.35 {
                            fx.beam(edge(i), edge(i + 1).lerp(edge(i), 0.25), 0.3, 0.5, [0.4, 0.5, 1.5], 0.55 * on);
                        }
                    }
                    if beat % 6 == 0 {
                        ring(fx, [0.3, 0.42, 0.95], 0.26, 1.9);
                    }
                    // Static: torn bars of it hanging in the air.
                    for _ in 0..7 {
                        let p = any(fx, 0.8, 5.0);
                        for k in 0..3 {
                            let (w, x) = (fx.rnd(0.3, 1.8), fx.rnd(-1.0, 1.0));
                            let q = p + Vec3::new(x, 0.42 * k as f32, 0.0);
                            fx.beam(q - Vec3::X * w, q + Vec3::X * w, 0.13, 0.32, [0.5, 0.66, 1.5], 0.6);
                        }
                    }
                    let hit: Vec<EntityId> = v.g.entities.values().filter(|e| e.jam_until > v.g.tick && fx.rnd(0.0, 1.0) < 0.12).map(|e| e.id).take(5).collect();
                    for p in hit.into_iter().filter_map(|id| (v.drawn)(id)) {
                        arc(fx, p + Vec3::Y * 1.2, 1.3, [0.5, 0.75, 1.8]);
                    }
                }
                Area::Blackout => {
                    if first {
                        ring(fx, [0.45, 0.7, 1.4], 0.75, 0.9);
                    }
                    for (p, size) in dark(fx) {
                        let q = p + Vec3::new(fx.rnd(-0.7, 0.7) * size, fx.rnd(1.0, 3.5), fx.rnd(-0.7, 0.7) * size);
                        arc(fx, q, 2.0, [0.7, 0.95, 1.9]);
                        for _ in 0..3 {
                            let j = Vec3::new(fx.rnd(-2.0, 2.0), fx.rnd(0.0, 2.5), fx.rnd(-2.0, 2.0));
                            fx.emit(Kind::Streak, q, j, 0.6, 0.06, 0.04, [1.5, 1.2, 0.7], 0.9, -9.0, 0.4);
                        }
                    }
                }
                Area::Heist => {
                    if first {
                        ring(fx, [0.25, 1.0, 0.5], 0.5, 1.2);
                    }
                    for (p, size) in dark(fx) {
                        for _ in 0..3 {
                            let q = p + Vec3::new(fx.rnd(-0.8, 0.8) * size, fx.rnd(1.0, 3.0), fx.rnd(-0.8, 0.8) * size);
                            let l = fx.rnd(2.0, 5.0);
                            fx.beam(q, q + Vec3::Y * l, 0.1, 0.8, [0.2, 1.5, 0.6], 0.45);
                            fx.emit(Kind::Glow, q, Vec3::Y * 7.0, 0.9, 0.35, 0.12, [0.3, 1.8, 0.7], 0.8, 0.0, 0.0);
                        }
                    }
                }
                Area::Broadcast => {
                    if beat % 4 == 0 {
                        ring(fx, [1.0, 0.55, 0.15], 0.32, 1.5);
                    }
                    // Leaflets come down over the place.
                    if beat < 22 {
                        for _ in 0..3 {
                            let p = any(fx, 9.0, 12.0);
                            let (l, q) = (fx.rnd(4.5, 6.5), Vec3::new(fx.rnd(-0.8, 0.8), -1.0, fx.rnd(-0.8, 0.8)));
                            fx.emit(Kind::Leaf, p, q, l, 0.7, 0.7, [0.95, 0.92, 0.84], 1.0, -0.5, 0.35);
                        }
                    }
                }
                Area::Scan => {}
            }
        }
    }
}

/// Radio waves: arcs opening out from `a` towards `b`, `wide` to each side.
#[allow(clippy::too_many_arguments)]
fn waves(fx: &mut Fx, a: Vec3, b: Vec3, wide: f32, now: f32, tick: f32, c: [f32; 3], alpha: f32) {
    let len = a.distance(b).max(1.0);
    let f = (b - a) / len;
    let side = f.cross(Vec3::Y).normalize_or(Vec3::X);
    for w in 0..4 {
        let k = (now * 0.6 + w as f32 / 4.0).fract();
        let bright = alpha * (k / 0.12).min(1.0) * (1.0 - k * k);
        let at = |i: i32| {
            let (s, c) = (i as f32 / 4.0 * wide).sin_cos();
            a + (f * c + side * s) * (2.5 + k * len)
        };
        for i in -4..4 {
            fx.beam(at(i), at(i + 1), 0.16 + 0.3 * k, tick * 3.0, c, bright);
        }
    }
}

/// A short electric arc round `p`.
fn arc(fx: &mut Fx, p: Vec3, r: f32, c: [f32; 3]) {
    let mut a = p + Vec3::new(fx.rnd(-r, r), fx.rnd(-0.4, 0.8), fx.rnd(-r, r)) * 0.6;
    for _ in 0..3 {
        let b = a + Vec3::new(fx.rnd(-r, r), fx.rnd(-r, r) * 0.6, fx.rnd(-r, r)) * 0.6;
        fx.beam(a, b, 0.12, 0.16, c, 0.9);
        a = b;
    }
}

/* ---------- hits ---------- */

/// Earth colour when the map gives none.
pub(crate) const SOIL: [f32; 3] = [0.52, 0.45, 0.35];

/// Pieces a hit is built from. `k` thins them out when the field is busy.
struct Kit<'a> {
    fx: &'a mut Fx,
    k: f32,
    soil: [f32; 3],
    /// Open water: spray instead of earth, no scorch.
    wet: bool,
    /// Whether this hit may flash at full brightness.
    glare: f32,
    /// Vapour and spray shine only by what light there is.
    dim: f32,
}

/// Earth in the air: smoke and shade take most of its colour.
fn dull(c: [f32; 3]) -> [f32; 3] {
    let y = c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11;
    [0, 1, 2].map(|i| (c[i] * 0.3 + y * [1.03, 1.0, 0.96][i] * 0.7) * 0.9)
}

impl Kit<'_> {
    fn n(&self, n: usize) -> usize {
        ((n as f32 * self.k).round() as usize).max(1)
    }
    fn rnd(&self, a: f32, b: f32) -> f32 {
        self.fx.rnd(a, b)
    }
    fn earth(&self, shade: f32) -> [f32; 3] {
        let shade = if self.wet { (0.85 + 0.15 * shade).min(1.0) } else { shade };
        self.soil.map(|c| (c * shade).min(1.0))
    }
    fn round(&self) -> Vec3 {
        let a = self.rnd(0.0, TAU);
        Vec3::new(a.cos(), 0.0, a.sin())
    }

    /// The first instant.
    fn flash(&mut self, p: Vec3, r: f32, c: [f32; 3]) {
        let g = self.glare;
        if self.wet {
            self.fx.singe(p, r * 0.7);
        }
        self.fx.star(p + Vec3::Y * r * 0.12, r * (0.5 + 0.6 * g), 0.1, c.map(|v| v * (0.4 + 0.6 * g)));
        if g > 0.0 {
            // One of a string lights the place well enough.
            self.fx.glow(p + Vec3::Y * r * 0.15, Vec3::ZERO, 0.18, r * 0.9, r * (1.1 + 0.9 * g), c, 0.25 + 0.5 * g);
            self.fx.ground_glow(p, r * 0.8, 0.14 + r * 0.006);
        }
    }

    /// The pressure front racing out over the ground: it stops at the
    /// blast's true edge.
    fn shock(&mut self, p: Vec3, r: f32, secs: f32, a: f32) {
        let c = self.soil.map(|c| (c * 0.45 + 0.52) * self.dim);
        self.fx.emit(Kind::Shock, p + Vec3::Y * 0.3, Vec3::ZERO, secs, r * 0.25, r * 2.12, c, a * self.dim, 0.0, 0.0);
    }

    /// The same front standing up in the air as a thin shell of vapour.
    fn dome(&mut self, p: Vec3, r: f32, secs: f32, a: f32) {
        self.fx.emit(Kind::Dome, p, Vec3::ZERO, secs, r * 0.4, r * 1.9, [0.95, 0.96, 1.0].map(|c: f32| c * self.dim), a * self.dim, 0.0, 0.0);
    }

    /// A low wall of dust rolling out behind the front.
    fn wall(&mut self, p: Vec3, r: f32, n: usize, life: f32, a: f32) {
        let n = self.n(if self.wet { n.div_ceil(2) } else { n });
        // Spray falls back where dust would hang.
        let (life, fall) = if self.wet { (life * 0.6, -5.0) } else { (life, 0.05) };
        for i in 0..n {
            let ang = (i as f32 + self.rnd(0.0, 1.0)) / n as f32 * TAU;
            let out = Vec3::new(ang.cos(), 0.0, ang.sin());
            let (from, drag) = (r * 0.2, 3.4);
            let v = out * (r * self.rnd(0.5, 0.78) - from) * drag + Vec3::Y * self.rnd(0.4, 1.8);
            let (l, s1, c) = (life * self.rnd(0.7, 1.25), r * self.rnd(0.62, 0.95), self.earth(self.rnd(1.05, 1.35)));
            self.fx.smoke(p + out * from + Vec3::Y * 0.4, v, l, r * 0.28, s1, c, a * 2.6, fall, drag);
        }
    }

    /// Earth thrown straight up, to height `h`, falling back.
    fn column(&mut self, p: Vec3, wide: f32, h: f32, n: usize) {
        if self.wet {
            // Water goes up in one piece.
            return self.fx.splash(p, (h * 0.42).powf(1.2));
        }
        for _ in 0..self.n(n) {
            let f = self.rnd(0.3, 1.0);
            let out = self.round() * self.rnd(0.0, wide);
            let v = Vec3::Y * h * 3.4 * f + out * (0.9 - 0.5 * f);
            let (l, c) = (self.rnd(1.1, 1.9), self.earth(self.rnd(0.36, 0.62)));
            let s = h * self.rnd(0.34, 0.58);
            self.fx.smoke(p + out * 0.4 + Vec3::Y * 0.4, v, l, s * 0.4, s, c, 2.4, -h * 4.4, 0.9);
        }
    }

    /// A tall stem of dark earth that stands a while before it falls.
    fn spout(&mut self, p: Vec3, wide: f32, h: f32, n: usize) {
        if self.wet {
            return self.fx.splash(p, (h * 0.42).powf(1.2));
        }
        let n = self.n(n);
        for i in 0..n {
            let f = (i as f32 + self.rnd(0.2, 1.0)) / n as f32;
            let out = self.round() * wide * self.rnd(0.0, 1.0);
            let v = Vec3::Y * h * 2.9 * f + out * (0.5 + 0.9 * f);
            let (l, c) = (self.rnd(2.0, 3.0) + 0.7 * f, self.earth(self.rnd(0.42, 0.66)));
            let s = h * self.rnd(0.2, 0.3) * (0.8 + 0.5 * f);
            self.fx.smoke(p + out * 0.4 + Vec3::Y * 0.4, v, l, s * 0.45, s, c, 2.0, -h * 1.5, 1.5);
        }
    }

    /// Dust lifted in a ring by the shock, low and thin, clear in the middle.
    fn ring(&mut self, p: Vec3, r: f32, n: usize, life: f32) {
        let c = self.earth(1.3);
        self.fx.emit(Kind::Skirt, p + Vec3::Y * 0.15, Vec3::ZERO, 0.9, r * 0.6, r * 2.5, c, 0.7, 0.0, 0.0);
        let n = self.n(if self.wet { n / 3 } else { n });
        for i in 0..n {
            let ang = (i as f32 + self.rnd(0.0, 0.8)) / n as f32 * TAU;
            let out = Vec3::new(ang.cos(), 0.0, ang.sin());
            let v = out * r * self.rnd(2.0, 2.7) + Vec3::Y * self.rnd(0.3, 1.1);
            let (l, s, c) = (life * self.rnd(0.7, 1.2), r * self.rnd(0.5, 0.78), self.earth(self.rnd(1.05, 1.25)));
            self.fx.smoke(p + out * r * self.rnd(0.3, 0.55) + Vec3::Y * 0.3, v * self.rnd(0.75, 1.05), l, s * 0.7, s, c, 0.5, 0.05, 3.4);
        }
    }

    /// The ball of smoke a shell leaves: nearly black, greying as it opens.
    fn puff(&mut self, p: Vec3, r: f32, n: usize) {
        if self.wet {
            return;
        }
        for _ in 0..self.n(n) {
            let out = self.round() * self.rnd(0.0, 1.0);
            let v = out * r * 1.5 + Vec3::Y * r * self.rnd(0.5, 2.4);
            let (l, g) = (self.rnd(2.2, 3.8), self.rnd(0.2, 0.4));
            self.fx.smoke(p + out * r * 0.15 + Vec3::Y * r * 0.2, v, l, r * 0.3, r * self.rnd(0.62, 0.9), [g, g * 0.98, g * 0.95], 1.7, 0.1, 2.0);
        }
    }

    /// Clods and rubble, thrown clear and tumbling back.
    fn clods(&mut self, p: Vec3, r: f32, n: usize) {
        for _ in 0..self.n(if self.wet { n / 3 } else { n }) {
            let v = self.round() * r * self.rnd(0.35, 1.3) + Vec3::Y * r * self.rnd(1.3, 2.6);
            let (l, s, c) = (self.rnd(0.9, 1.6), self.rnd(0.35, 0.85), self.earth(0.34));
            self.fx.smoke(p + Vec3::Y * 0.5, v, l, s, s * 0.8, c, 1.8, -21.0, 0.15);
        }
    }

    /// Burning gas boiling up and going to soot: a few big billows hot in the
    /// middle, small ones round them that cool first, and some black from the
    /// start. `r` is about half of how wide it gets.
    #[allow(clippy::too_many_arguments)]
    fn fire(&mut self, p: Vec3, r: f32, n: usize, life: f32, up: f32, heat: f32, lean: Vec3) {
        let n = self.n(n);
        for i in 0..n {
            let f = (i as f32 + 0.5) / n as f32;
            let size = 2.3 / (1.0 + 2.6 * f);
            let h = self.rnd(0.0, 1.0);
            let way = self.round() * (1.0 - 0.7 * h * h) + Vec3::Y * h * (0.5 + 0.5 * up);
            let d = f.sqrt() * self.rnd(0.7, 1.05);
            let v = way * r * d * 3.2 + Vec3::Y * r * up * (1.1 - 0.6 * f) + lean * self.rnd(0.3, 1.0);
            let (l, s1) = (life * (1.6 - 0.6 * f) * self.rnd(0.85, 1.15), r * size * self.rnd(0.85, 1.15));
            let (h, cool) = if i % 4 == 2 { (0.66, 0.55) } else { (heat * (1.0 - 0.2 * d), 0.22 + 0.4 * d) };
            self.fx.billow(p + way * r * d * 0.3 + Vec3::Y * r * 0.3, v, l, s1 * 0.5, s1, h, cool / life, r * 3.2);
        }
    }

    /// Dark smoke climbing off the hit.
    fn smoke(&mut self, p: Vec3, r: f32, n: usize, shade: f32, life: f32) {
        for _ in 0..self.n(if self.wet { n / 3 } else { n }) {
            let v = self.round() * r * self.rnd(0.05, 0.4) + Vec3::new(0.5, self.rnd(0.22, 0.62) * r + 1.0, 0.2);
            let (l, s1) = (life * self.rnd(0.7, 1.3), r * self.rnd(1.2, 1.9));
            let y = self.rnd(0.1, 0.5) * r;
            let c = 0.17 + shade * 0.95 + self.rnd(-0.03, 0.03);
            self.fx.smoke(p + Vec3::Y * y, v, l, r * 0.6, s1, [c, c * 0.95, c * 0.89], 1.0, 0.05, 0.75);
        }
    }

    /// Dust that hangs about long after.
    fn haze(&mut self, p: Vec3, r: f32, n: usize) {
        if self.wet {
            return;
        }
        for _ in 0..self.n(n) {
            let o = self.round() * r * self.rnd(0.1, 0.7);
            let v = Vec3::new(self.rnd(0.2, 0.9), self.rnd(0.1, 0.5), self.rnd(-0.1, 0.4));
            let l = self.rnd(7.0, 12.0);
            let c = self.earth(1.2);
            self.fx.smoke(p + o + Vec3::Y * r * 0.12, v, l, r * 0.9, r * self.rnd(1.4, 1.9), c, 0.45, 0.0, 0.1);
        }
    }

    fn sparks(&mut self, p: Vec3, r: f32, n: usize, c: [f32; 3]) {
        let n = self.n(n);
        self.fx.burst(p + Vec3::Y * 0.5, n, 9.0 + r * 2.4, 0.75, 0.09, c, 20.0, 0.75);
    }

    fn scorch(&mut self, p: Vec3, r: f32) {
        if !self.wet {
            self.fx.scorch_for(p, r * 2.0, 600.0);
        }
    }
}

/// One-way drones going in: a petrol fireball rather than a shell burst, and
/// for the small ones (Lancet, FPV) the burst of a missile that size.
impl Fx {
    pub(crate) fn drone_hit(&mut self, p: Vec3, r: f32) {
        if r < 4.0 {
            return self.he(p, r, 0);
        }
        if self.at_sea(p) {
            return self.sea_burst(p, r * 0.8, 0);
        }
        let k = (1.0 - self.load()).clamp(0.3, 1.0);
        let soil = dull(self.soil.unwrap_or(SOIL));
        let mut k = Kit { fx: self, k, soil, wet: false, glare: 0.4, dim: 0.8 };
        k.flash(p, r, [1.0, 0.72, 0.4]);
        k.shock(p, r, 0.35, 0.5);
        k.fire(p, r * 0.6, 9, 0.9, 1.2, 0.95, Vec3::ZERO);
        k.smoke(p, r * 0.7, 6, 0.13, 4.5);
        k.wall(p, r, 9, 1.6, 0.35);
        k.clods(p, r, 7);
        k.sparks(p, r, 14, [1.0, 0.75, 0.35]);
        k.scorch(p, r * 0.8);
    }
}

impl Strikes {
    fn kit<'a>(&self, fx: &'a mut Fx, p: Vec3) -> Kit<'a> {
        let wet = p.y <= fx.level(p) && !fx.iced();
        let low = if crate::prefs::get().low() { 0.6 } else { 1.0 };
        let k = low * (1.25 - fx.load() * 1.4).clamp(0.25, 1.0);
        let dim = 1.0 - 0.72 * self.night;
        let spray = [0.82, 0.88, 0.92].map(|c: f32| c * (1.0 - 0.25 * self.night));
        Kit { fx, k, soil: if wet { spray } else { dull(self.soil.unwrap_or(SOIL)) }, wet, glare: 0.0, dim }
    }

    /// A blast of radius `r` lights up the dark round it.
    fn light(&mut self, p: Vec3, r: f32, k: f32, secs: f32, col: [f32; 3]) {
        if self.night > 0.0 && k > 0.0 {
            self.shine.push(Shine { at: p + Vec3::Y * (2.0 + r * 0.5), reach: (30.0 + r * 3.0).min(80.0), k: k * self.night, col, t0: self.now, secs });
        }
    }

    /// Whether a bright flash is allowed now; the next has to wait.
    fn glare(&mut self) -> f32 {
        if self.clock - self.glared < FLASH_GAP {
            return 0.0;
        }
        self.glared = self.clock;
        1.0
    }

    /// Shake the camera and lift the exposure for a hit of radius `r`,
    /// less the further it is from what the player is looking at.
    fn jolt(&mut self, p: Vec3, r: f32, k: f32) {
        let d = (p.x - self.cam.0).hypot(p.z - self.cam.1);
        let near = (1.0 - d / (self.cam.2 * 1.3 + 20.0)).clamp(0.0, 1.0);
        let force = (r / 10.0).min(1.6) * k * near;
        self.shake = (self.shake + 0.6 * force).min(1.0);
        if force > 0.3 && self.clock - self.flashed >= FLASH_GAP {
            self.flashed = self.clock;
            self.flash = (0.4 * force).min(0.45);
        }
    }

    /// Other big bangs shake the ground too.
    pub fn felt(&mut self, x: f32, z: f32, r: f32) {
        let (flash, at) = (self.flash, self.flashed);
        self.jolt(Vec3::new(x, 0.0, z), r, 0.6);
        (self.flash, self.flashed) = (flash, at);
    }

    /// How far to move the camera this frame.
    pub fn sway(&self, dist: f32) -> Vec3 {
        if self.shake < 0.02 || !crate::prefs::get().shake {
            return Vec3::ZERO;
        }
        let (t, a) = (self.clock, self.shake * self.shake * dist * 0.0055);
        let w = |f: f32, ph: f32| ((t * f + ph).sin() + (t * f * 0.63 + ph * 2.0).sin()) * 0.5;
        Vec3::new(w(51.0, 0.3), w(43.0, 1.9) * 0.7, w(47.0, 4.1)) * a
    }

    /// Extra exposure this frame, as a fraction.
    pub fn exposure(&self) -> f32 {
        if crate::prefs::get().flashes { self.flash } else { 0.0 }
    }

    /// The simulation set off a blast. Returns false when it belongs to no
    /// power (a sapper's charge, a wreck cooking off).
    pub fn landed(&mut self, fx: &mut Fx, at: (i32, i32), r: f32, p: Vec3, seen: bool) -> bool {
        if self.edges.has(at) {
            return true;
        }
        let now = self.now;
        let found = self
            .rounds
            .iter()
            .enumerate()
            .filter(|(_, s)| (s.lands - now).abs() < 0.6)
            .filter(|(_, s)| s.key == at || (s.target.is_some() && (s.to - p).length() < 6.0))
            .min_by(|a, b| (a.1.lands - now).abs().total_cmp(&(b.1.lands - now).abs()))
            .map(|(i, _)| i);
        let Some(i) = found else { return false };
        let s = self.rounds.remove(i);
        if seen || s.own {
            fx.open = s.own;
            self.hit(fx, &s, p, r);
            fx.open = false;
        }
        true
    }

    /// Point defense stopped a power's round: it comes apart where it was.
    pub fn downed(&mut self, fx: &mut Fx, at: (i32, i32), seen: bool) {
        let Some(i) = self.rounds.iter().position(|s| s.key == at && s.lands > self.now) else { return };
        let s = self.rounds.remove(i);
        let p = s.last.unwrap_or(s.at(self.now));
        if !(seen || s.own) || p.y - s.to.y > 90.0 {
            return;
        }
        fx.open = s.own;
        fx.star(p, 2.6, 0.12, [1.0, 0.85, 0.5]);
        fx.burst(p, 26, 15.0, 0.9, 0.08, [1.0, 0.8, 0.4], 12.0, 0.2);
        for _ in 0..7 {
            let j = Vec3::new(fx.rnd(-3.0, 3.0), fx.rnd(-1.5, 2.0), fx.rnd(-3.0, 3.0));
            let l = fx.rnd(0.35, 0.6);
            fx.fire(p, j, l, 0.7, 2.2, 1.0, 0.6, 0.9);
            let l = fx.rnd(2.0, 3.4);
            fx.smoke(p, j * 0.6, l, 1.0, 3.6, [0.24, 0.23, 0.22], 0.5, -0.1, 0.9);
        }
        fx.open = false;
    }

    fn hit(&mut self, fx: &mut Fx, s: &Round, p: Vec3, r: f32) {
        const WARM: [f32; 3] = [1.0, 0.8, 0.52];
        const EMBER: [f32; 3] = [1.0, 0.72, 0.32];
        let now = self.now;
        let bright = !matches!(s.w, W::Burn | W::Decoy);
        let glare = if bright { self.glare() } else { 0.0 };
        self.jolt(p, r, match s.w {
            W::Burn | W::Decoy => 0.0,
            W::Shell | W::Mortar | W::Stick | W::Charge => 0.5,
            W::Atgm | W::Harm => 0.7,
            W::Bunker => 1.7,
            _ => 1.0,
        });
        let (lum, secs) = match s.w {
            W::Fuel => (110.0, 1.5),
            W::Unseen => (130.0, 0.7),
            W::Scud => (110.0, 0.8),
            W::Ballistic | W::Hwasong | W::Glide | W::Rods => (110.0, 0.45),
            W::Rocket | W::Storm | W::Bunker | W::Canister => (0.0, 0.0),
            W::Shell | W::Atgm | W::Harm => (60.0, 0.25),
            W::Mortar | W::Decoy => (30.0, 0.18),
            W::Burn => (16.0, 1.0),
            _ => (90.0, 0.4),
        };
        self.light(p, r, lum, secs, if s.w == W::Fuel { [1.0, 0.4, 0.09] } else { [1.0, 0.58, 0.26] });
        let fwd = flat(s.dir);
        let mut k = self.kit(fx, p);
        k.glare = glare;
        match s.w {
            W::Ballistic | W::Scud | W::Hwasong => {
                // One hard flash, a tall dark column of earth, and a ring of
                // dust running out from its foot. A Scud's fuel burns on.
                let old = s.w == W::Scud;
                k.flash(p, r * 1.35, [1.0, 0.92, 0.78]);
                k.shock(p, r, 0.4, 0.95);
                k.dome(p, r * 0.8, 0.26, 0.4);
                k.spout(p, r * 0.24, r * if old { 1.9 } else { 2.5 }, 26);
                k.ring(p, r, 30, 2.6);
                k.clods(p, r * 1.15, 18);
                if old {
                    k.fire(p, r * 0.62, 16, 1.1, 1.2, 0.9, Vec3::ZERO);
                    k.smoke(p, r * 0.7, 9, 0.0, 6.0);
                } else {
                    k.fire(p, r * 0.42, 8, 0.5, 1.0, 1.05, Vec3::ZERO);
                    k.smoke(p, r * 0.5, 4, 0.08, 5.0);
                }
                k.haze(p, r, 3);
                k.sparks(p, r, 24, EMBER);
                k.scorch(p, r * 0.92);
            }
            W::Rods => {
                // No warhead: speed alone. White-hot needles, tall thin
                // spouts of earth, hardly any flame.
                for j in 0..RODS {
                    let (off, _) = rod(s.i, j);
                    let q = p + flat(off * r);
                    let lean = s.at(s.lands - 0.2) - s.to;
                    k.fx.beam(q, q + lean, 0.8, 0.5, [1.9, 1.7, 1.6], 0.75);
                    k.fx.star(q + Vec3::Y * 0.6, 2.4 + 1.6 * glare, 0.12, [1.0, 0.93, 0.85]);
                    k.column(q, 0.5, r * 1.15, 4);
                    k.sparks(q, r * 0.8, 9, [1.3, 1.1, 0.85]);
                    k.scorch(q, r * 0.26);
                }
                k.fx.ground_glow(p, r * 1.1, 0.7);
                k.flash(p, r * 0.8, [1.0, 0.94, 0.86]);
                k.shock(p, r, 0.32, 1.0);
                k.dome(p, r * 0.9, 0.24, 0.5);
                k.wall(p, r, 22, 3.2, 0.55);
                k.clods(p, r * 1.2, 14);
                k.haze(p, r, 7);
                k.scorch(p, r * 0.9);
            }
            W::Glide => {
                // Comes in flat and fast: the hit is thrown on ahead of it.
                let top = s.at(s.lands - 0.2);
                k.fx.beam(p, top, 0.6, 0.35, [2.2, 1.3, 0.8], 0.5);
                k.flash(p, r, [1.0, 0.78, 0.6]);
                k.shock(p, r, 0.4, 0.95);
                k.dome(p, r * 0.8, 0.26, 0.4);
                k.fire(p, r * 0.44, 10, 0.8, 0.8, 1.05, fwd * r * 2.2);
                k.column(p + fwd * r * 0.2, r * 0.2, r, 9);
                k.wall(p + fwd * r * 0.12, r * 0.95, 20, 2.6, 0.5);
                k.clods(p + fwd * r * 0.3, r, 12);
                k.smoke(p, r * 0.5, 6, 0.2, 5.0);
                k.haze(p, r, 5);
                k.sparks(p + fwd * r * 0.2, r, 26, EMBER);
                k.scorch(p, r * 0.92);
            }
            W::Tomahawk | W::Kalibr => {
                k.flash(p, r, WARM);
                k.shock(p, r, 0.34, 0.85);
                k.fire(p, r * 0.5, 11, 0.85, 1.0, 1.0, fwd * r * 1.3);
                k.column(p, r * 0.2, r * 1.2, 8);
                k.clods(p, r * 1.15, 11);
                k.wall(p, r, 16, 2.2, 0.48);
                k.smoke(p, r * 0.6, 7, 0.17, 5.0);
                k.haze(p, r, 4);
                k.sparks(p, r, 22, EMBER);
                k.scorch(p, r * 0.9);
            }
            W::Storm => {
                // The precursor opens the way, the main charge follows it in.
                k.fx.star(p + Vec3::Y * 0.5, r * 0.55, 0.08, [0.9, 0.95, 1.0]);
                k.sparks(p, r * 0.6, 12, [1.1, 1.0, 0.8]);
                k.column(p, r * 0.12, r * 0.7, 4);
                self.acts.push((now + 0.12, Act::Main, p, r, s.dir, s.own));
            }
            W::Paveway | W::Stick => {
                let one = s.w == W::Paveway;
                k.flash(p, r * 0.9, WARM);
                k.shock(p, r, 0.38, if one { 0.8 } else { 0.6 });
                k.fire(p, r * 0.56, if one { 11 } else { 9 }, 0.9, 1.35, 0.98, Vec3::ZERO);
                k.column(p, r * 0.26, r * 1.55, if one { 11 } else { 9 });
                k.wall(p, r, if one { 16 } else { 11 }, 2.4, 0.5);
                k.clods(p, r, if one { 10 } else { 6 });
                k.smoke(p, r * 0.62, if one { 7 } else { 5 }, 0.16, if one { 5.0 } else { 6.5 });
                k.haze(p, r * 1.1, 3);
                k.sparks(p, r, if one { 18 } else { 8 }, EMBER);
                k.scorch(p, r * 0.9);
            }
            W::Charge => {
                // C-4 lying on the ground: a wall of black earth.
                k.flash(p, r * 1.2, WARM);
                k.shock(p, r, 0.3, 0.6);
                k.fire(p, r * 0.62, 8, 0.7, 1.7, 1.0, Vec3::ZERO);
                k.column(p, r * 0.36, r * 2.3, 11);
                k.wall(p, r * 1.1, 12, 2.4, 0.5);
                k.clods(p, r * 1.3, 8);
                k.smoke(p, r * 0.85, 5, 0.16, 5.0);
                k.haze(p, r * 1.3, 3);
                k.sparks(p, r, 7, EMBER);
                k.scorch(p, r);
            }
            W::Bunker => {
                // It went in some way back; now the ground lifts, and only
                // then opens.
                for _ in 0..k.n(22) {
                    let o = k.round() * r * k.rnd(0.0, 0.62).max(0.02);
                    let up = (1.0 - o.length() / (r * 0.7)).max(0.1);
                    let (l, c) = (k.rnd(0.7, 1.1), k.earth(k.rnd(0.6, 0.85)));
                    k.fx.smoke(p + o, Vec3::Y * r * 1.9 * up + o * 0.5, l, r * 0.4, r * 0.65, c, 2.2, -r * 2.6 * up, 0.4);
                }
                k.fx.ground_glow(p, r * 0.7, 0.5);
                k.shock(p, r, 0.65, 0.8);
                k.wall(p, r * 0.9, 14, 2.4, 0.42);
                self.acts.push((now + 0.24, Act::Erupt, p, r, s.dir, s.own));
                self.holes.push(Vec2::new(p.x, p.z));
            }
            W::Shell => {
                // High explosive in the ground: a wink of light, a black
                // ball of smoke, soil thrown out of it on all sides.
                k.fx.star(p + Vec3::Y * 0.6, 2.6 + 1.4 * glare, 0.09, WARM);
                k.fx.ground_glow(p, r * 0.6, 0.16);
                k.shock(p, r, 0.3, 0.3);
                k.puff(p, r, 10);
                k.column(p, r * 0.5, r * 1.15, 7);
                k.clods(p, r * 1.35, 16);
                k.sparks(p, r, 6, EMBER);
                k.scorch(p, r);
            }
            W::Mortar => {
                // Small, sharp and mostly dirt.
                k.fx.star(p + Vec3::Y * 0.4, 1.8, 0.07, WARM);
                k.fx.ground_glow(p, r * 0.6, 0.2);
                k.shock(p, r, 0.28, 0.45);
                k.column(p, r * 0.18, r * 1.3, 6);
                k.wall(p, r, 7, 1.4, 0.36);
                k.clods(p, r, 5);
                k.smoke(p, r * 0.5, 2, 0.34, 2.8);
                k.sparks(p, r, 8, EMBER);
                k.scorch(p, r * 0.7);
            }
            W::Rocket => {
                // Its bomblets go off in a quick run along its path.
                k.shock(p, r, 0.4, 0.5);
                k.haze(p, r * 0.8, 2);
                let side = Vec3::new(-s.dir.y, 0.0, s.dir.x);
                for j in 0..7 {
                    let a = (j as f32 / 6.0 - 0.5) * 1.5;
                    let q = p + (fwd * a + side * k.rnd(-0.45, 0.45)) * r;
                    self.acts.push((now + j as f32 * 0.055, Act::Pop, q, r * 0.42, s.dir, s.own));
                }
            }
            W::Decoy => {
                // A pop, a puff and a shower of foil.
                k.fx.star(p + Vec3::Y * 1.5, 1.4, 0.07, WARM);
                k.shock(p, r, 0.3, 0.35);
                k.smoke(p, r * 0.6, 3, 0.6, 2.4);
                for _ in 0..k.n(8) {
                    let j = k.round() * k.rnd(1.0, 4.0) + Vec3::Y * k.rnd(2.0, 5.0);
                    let l = k.rnd(1.0, 1.8);
                    k.fx.emit(Kind::Glow, p + Vec3::Y * 1.5, j, l, 0.16, 0.1, [1.1, 1.15, 1.25], 0.8, -4.0, 1.6);
                }
                k.scorch(p, r * 0.5);
            }
            W::Atgm => {
                // Shaped charge: a white point, a spray of metal, and a jet of
                // dust standing up out of it, twice as tall as wide.
                k.fx.star(p + Vec3::Y * 0.6, 2.0 + 0.8 * glare, 0.09, [1.0, 0.94, 0.82]);
                k.shock(p, r, 0.28, 0.7);
                k.fire(p, r * 0.36, 7, 0.5, 1.5, 1.1, fwd * r * 0.7);
                // Too fine to light the ground.
                let n = k.n(34);
                k.fx.burst(p + Vec3::Y * 0.5, n, 24.0, 0.7, 0.075, [1.3, 0.95, 0.55], 20.0, 0.75);
                k.column(p, r * 0.16, r * 1.7, 8);
                k.wall(p, r * 0.85, 10, 1.8, 0.42);
                k.clods(p, r, 7);
                k.smoke(p + Vec3::Y * r * 0.4, r * 0.5, 7, 0.2, 4.5);
                k.haze(p, r * 0.7, 2);
                k.scorch(p, r * 0.8);
            }
            W::Unseen => {
                // Out of a black sky onto a launcher with its missiles still
                // on: one hard flash, then they cook off and it burns on.
                let r = r.max(5.5);
                k.flash(p, r * 1.25, [1.0, 0.93, 0.8]);
                k.shock(p, r * 1.2, 0.36, 0.85);
                k.dome(p, r * 0.75, 0.24, 0.35);
                k.fire(p, r * 0.6, 13, 1.0, 1.5, 1.0, Vec3::ZERO);
                k.column(p, r * 0.24, r * 1.9, 9);
                k.wall(p, r, 14, 2.4, 0.5);
                k.clods(p, r * 1.2, 12);
                k.smoke(p, r * 0.7, 7, 0.1, 6.5);
                k.sparks(p, r * 1.3, 26, EMBER);
                k.scorch(p, r * 0.85);
                self.left.push(Left { at: Vec2::new(p.x, p.z), r: 4.2, till: now + 28.0, own: s.own });
                for (i, late) in [0.55, 0.95, 1.7].into_iter().enumerate() {
                    let o = flat(Vec2::from_angle(hash(s.i, i) * TAU)) * r * 0.3;
                    self.acts.push((now + late + 0.2 * hash(i, s.i), Act::Pop, p + o, 2.6, s.dir, s.own));
                }
            }
            W::Harm if s.arms.0 == HALES => {
                let (q, r) = (Vec3::new(p.x, s.to.y + 3.5, p.z), r * 2.0);
                k.flash(q, r, WARM);
                k.shock(p, r * 1.2, 0.34, 0.7);
                k.fire(q, r * 0.5, 9, 0.85, 1.4, 1.0, Vec3::ZERO);
                k.smoke(q, r * 0.7, 7, 0.08, 5.0);
                k.sparks(q, r * 1.3, 20, EMBER);
                k.clods(p, r, 6);
                k.scorch(p, r * 0.7);
            }
            W::Harm => {
                // Bursts over the radar and rakes it with fragments.
                let q = p + Vec3::Y * 3.5;
                k.fx.star(q, 3.0 + 1.5 * glare, 0.1, [1.0, 0.95, 0.85]);
                k.fx.glow(q, Vec3::ZERO, 0.2, 2.0, 5.0, WARM, 0.6);
                for _ in 0..k.n(34) {
                    let o = k.round();
                    let (l, y) = (k.rnd(0.18, 0.34), k.rnd(-10.0, 2.0));
                    k.fx.emit(Kind::Streak, q, o * k.rnd(14.0, 26.0) + Vec3::Y * y, l, 0.09, 0.05, [1.3, 1.0, 0.6], 1.0, -8.0, 0.4);
                }
                for _ in 0..k.n(12) {
                    let o = k.round() * r * k.rnd(0.3, 1.1);
                    let (l, c) = (k.rnd(0.8, 1.4), k.earth(1.0));
                    k.fx.smoke(p + o + Vec3::Y * 0.2, Vec3::Y * 1.6, l, 0.3, 1.4, c, 0.5, -1.0, 1.5);
                }
                k.fire(q, r * 0.4, 4, 0.45, 0.4, 1.0, Vec3::ZERO);
                k.smoke(q, r * 0.7, 6, 0.3, 3.6);
                k.shock(p, r, 0.3, 0.6);
                k.fx.ground_glow(p, r, 0.35);
                k.scorch(p, r * 0.8);
                arc(k.fx, p + Vec3::Y * 1.5, 2.4, [0.6, 0.85, 1.9]);
            }
            W::Fuel => {
                // The cloud lights from the middle and rolls outward.
                k.flash(p, r * 0.75, [1.0, 0.7, 0.4]);
                k.shock(p, r, 0.6, 0.6);
                k.dome(p, r, 0.42, 0.5);
                k.haze(p, r, 3);
                if !k.wet {
                    k.fx.charred(p, r * 2.1, 600.0);
                }
                k.sparks(p, r, 20, [1.0, 0.7, 0.3]);
                self.left.push(Left { at: Vec2::new(p.x, p.z), r: r * 0.75, till: now + 12.0, own: s.own });
                for (i, f) in [0.12, 0.42, 0.74].into_iter().enumerate() {
                    self.acts.push((now + i as f32 * 0.09, Act::Ignite(f), p, r, s.dir, s.own));
                }
                self.acts.push((now + 0.65, Act::Suck, p, r, s.dir, s.own));
            }
            W::Burn => {
                // The fuel burns on all over the ground it covered, then in patches.
                for i in 0..k.n(7) {
                    let o = k.round() * r * k.rnd(0.0, 1.0).sqrt() * 0.95;
                    let (z, l, up) = (r * k.rnd(0.24, 0.5), k.rnd(1.2, 2.0), k.rnd(1.5, 4.0));
                    k.fx.billow(p + o + Vec3::Y * z * 0.25, Vec3::Y * up, l, z * 0.5, z, 0.66, 0.26, r);
                    if i % 3 == 0 {
                        k.fx.ground_glow(p + o, z * 1.2, 0.7);
                    }
                }
                k.smoke(p + Vec3::Y * r * 0.2, r * 0.5, 2, 0.02, 5.0);
            }
            W::Canister => {}
        }
    }

    fn act(&mut self, fx: &mut Fx, act: Act, p: Vec3, r: f32, dir: Vec2, own: bool) {
        let glare = if matches!(act, Act::Erupt | Act::Main | Act::CarBomb | Act::HouseBomb) { self.glare() } else { 0.0 };
        let jolt = match act {
            Act::Erupt => 1.4,
            Act::Main => 0.8,
            Act::Salvo => 1.5,
            Act::CarBomb => 1.1,
            Act::HouseBomb => 1.6,
            _ => 0.0,
        };
        if jolt > 0.0 {
            self.jolt(p, r, jolt);
            self.light(p, r, 100.0, 0.45, [1.0, 0.56, 0.24]);
        }
        if matches!(act, Act::Pop) {
            self.light(p, r, 45.0, 0.16, [1.0, 0.7, 0.4]);
        }
        let now = self.now;
        let mut k = self.kit(fx, p);
        k.glare = glare;
        let fwd = flat(dir);
        match act {
            Act::Aerosol => {
                k.fx.star(p + Vec3::Y * 5.0, 1.6, 0.09, [1.0, 0.85, 0.6]);
                k.fx.burst(p + Vec3::Y * 5.0, 8, 9.0, 0.5, 0.06, [1.0, 0.8, 0.5], 14.0, 0.0);
                for _ in 0..k.n(15) {
                    let o = k.round();
                    let v = o * r * k.rnd(0.3, 0.95) - Vec3::Y * k.rnd(0.5, 2.0);
                    let (l, y, s1) = (k.rnd(1.3, 1.9), k.rnd(1.2, 4.2), r * k.rnd(0.75, 1.1));
                    k.fx.smoke(p + Vec3::Y * y, v, l, r * 0.25, s1, [0.9, 0.88, 0.82], 0.8, 0.4, 1.5);
                }
            }
            Act::Burrow => {
                k.shock(p, r, 0.5, 0.4);
                k.column(p, r * 0.3, r * 0.9, 12);
                k.clods(p, r * 0.8, 12);
                k.wall(p, r, 14, 2.4, 0.5);
                k.haze(p, r, 3);
                k.scorch(p, r * 0.5);
            }
            Act::Puff => k.wall(p, r, 8, 1.3, 0.35),
            Act::Salvo => {
                k.shock(p, r * 1.5, 0.5, 0.95);
                k.dome(p, r * 1.2, 0.34, 0.45);
                k.ring(p, r * 1.15, 26, 3.0);
                k.smoke(p, r * 0.7, 6, 0.16, 6.0);
                k.haze(p, r * 1.1, 5);
            }
            Act::Hole => {
                k.clods(p, r * 1.5, 22);
                k.wall(p, r, 12, 1.5, 0.45);
                k.smoke(p, r * 0.6, 6, 0.0, 2.6);
            }
            Act::CarBomb => {
                k.flash(p, r * 1.25, [1.0, 0.78, 0.46]);
                k.shock(p, r * 1.3, 0.36, 0.9);
                k.dome(p, r, 0.24, 0.35);
                k.fire(p, r * 0.62, 13, 1.0, 1.9, 1.0, Vec3::ZERO);
                k.column(p, r * 0.2, r * 1.3, 7);
                k.clods(p, r * 1.4, 12);
                k.wall(p, r * 1.15, 16, 2.4, 0.5);
                k.smoke(p, r * 0.75, 9, 0.02, 7.0);
                k.sparks(p, r * 1.5, 26, [1.0, 0.72, 0.32]);
                k.scorch(p, r * 0.95);
            }
            Act::HouseBomb => {
                // Out through every wall at once, then the dust of it.
                k.flash(p, r * 1.2, [1.0, 0.76, 0.44]);
                k.shock(p, r * 1.35, 0.44, 1.0);
                k.dome(p, r * 1.1, 0.3, 0.45);
                k.fire(p, r * 0.5, 15, 1.1, 1.7, 1.0, Vec3::ZERO);
                k.column(p, r * 0.3, r * 1.4, 12);
                k.clods(p, r * 1.5, 24);
                k.ring(p, r * 1.1, 26, 3.4);
                k.wall(p, r * 1.2, 18, 3.6, 0.55);
                k.smoke(p, r * 0.7, 10, 0.05, 8.0);
                k.haze(p, r, 5);
                k.sparks(p, r * 1.3, 30, [1.0, 0.72, 0.32]);
                k.scorch(p, r * 0.9);
                for i in 0..3 {
                    let a = i as f32 * 2.2 + p.x;
                    let q = p + Vec3::new(a.sin(), 0.05, a.cos()) * r * 0.42;
                    self.acts.push((now + 0.22 + 0.2 * i as f32, Act::Pop, q, r * 0.42, dir, own));
                }
            }
            Act::Pop => {
                k.fx.star(p + Vec3::Y * 0.5, 2.3, 0.08, [1.0, 0.86, 0.6]);
                k.fx.ground_glow(p, r * 0.45, 0.07);
                k.fire(p, r * 0.5, 2, 0.32, 1.0, 1.1, Vec3::ZERO);
                k.column(p, r * 0.2, r * 1.9, 3);
                k.puff(p, r * 0.9, 2);
                k.clods(p, r, 3);
                k.sparks(p, r * 1.6, 7, [1.0, 0.75, 0.38]);
                k.scorch(p, r * 0.8);
            }
            Act::Cloud => {
                for i in 0..k.n(16) {
                    let a = i as f32 / 16.0 * TAU;
                    let o = Vec3::new(a.cos(), 0.0, a.sin()) * r * k.rnd(0.2, 1.4);
                    let (l, s) = (k.rnd(3.6, 4.6), k.rnd(13.0, 20.0));
                    k.fx.smoke(p + o + Vec3::Y * k.rnd(40.0, 46.0), Vec3::new(1.2, 0.0, 0.5), l, s, s * 1.25, [0.93, 0.94, 0.96], 0.2, 0.0, 0.0);
                }
            }
            Act::Ignite(f) => {
                // Big billows in the middle, ragged small ones at the rim;
                // the rim burns out first and goes black over the rest.
                let n = k.n(6 + (f * 12.0) as usize);
                for i in 0..n {
                    let a = (i as f32 + k.rnd(0.0, 1.0)) / n as f32 * TAU;
                    let o = Vec3::new(a.cos(), 0.0, a.sin());
                    let small = k.rnd(0.0, 1.0);
                    let s1 = r * (1.4 - 0.55 * f) * (1.0 - 0.72 * small * f.sqrt());
                    let v = o * r * k.rnd(0.5, 1.05) * (1.0 - 0.35 * small) + Vec3::Y * r * k.rnd(0.45, 0.9) * (1.35 - f);
                    let l = k.rnd(1.45, 2.0) * (1.12 - 0.3 * f);
                    let (h, cool) = if i % 4 == 2 { (0.66, 0.55) } else { (1.0 - 0.26 * f - 0.1 * small, 0.2 + 0.5 * f * k.rnd(0.6, 1.2)) };
                    let q = p + o * r * f * k.rnd(0.45, 0.85) * (1.0 - 0.3 * small) + Vec3::Y * (s1 * 0.25 + 0.5);
                    k.fx.billow(q, v, l, s1 * 0.55, s1, h, cool, r * 1.9);
                }
                if f > 0.7 {
                    k.wall(p, r, 14, 2.2, 0.42);
                    self.acts.push((now + 0.34, Act::Top, p, r, dir, own));
                }
            }
            Act::Top => {
                // It lifts off as it goes out, and the wind takes the top.
                for i in 0..k.n(8) {
                    let f = i as f32 / 8.0;
                    let o = k.round() * r * k.rnd(0.1, 0.6) * (1.0 - 0.5 * f) + Vec3::Y * r * (0.42 + 0.65 * f);
                    let v = Vec3::Y * r * (0.5 + 0.35 * f) - Vec3::new(1.05, 0.0, 0.6) * r * 0.22 * f;
                    let (l, s1) = (k.rnd(1.9, 2.6) + 2.0 * f, r * k.rnd(0.7, 1.3));
                    let c = k.rnd(0.17, 0.25);
                    k.fx.soot(p + o, v, l, s1 * 0.5, s1, c, 1.1, 0.6 - 0.3 * f);
                }
            }
            Act::Suck => {
                for _ in 0..k.n(10) {
                    let o = k.round();
                    let (l, c) = (k.rnd(0.9, 1.5), k.earth(1.0));
                    k.fx.smoke(p + o * r * k.rnd(0.85, 1.1) + Vec3::Y * 0.5, -o * r * k.rnd(0.7, 1.2), l, r * 0.25, r * 0.6, c, 0.45, 0.5, 0.9);
                }
            }
            Act::Erupt => {
                k.flash(p, r, [1.0, 0.78, 0.46]);
                k.dome(p, r * 0.7, 0.26, 0.35);
                k.clods(p, r * 1.35, 20);
                k.fire(p, r * 0.5, 12, 1.1, 2.0, 1.0, Vec3::ZERO);
                k.column(p, r * 0.26, r * 2.1, 17);
                k.smoke(p, r * 0.75, 10, 0.17, 7.0);
                k.wall(p, r, 20, 3.2, 0.55);
                k.haze(p, r * 1.1, 8);
                k.sparks(p, r * 1.3, 26, [1.0, 0.72, 0.32]);
                k.scorch(p, r);
            }
            Act::Main => {
                k.flash(p, r, [1.0, 0.8, 0.52]);
                k.shock(p, r, 0.36, 0.9);
                k.fire(p, r * 0.44, 9, 0.8, 1.6, 1.0, fwd * r * 0.4);
                k.column(p, r * 0.16, r * 1.7, 11);
                k.clods(p, r * 1.2, 12);
                k.wall(p, r, 15, 2.3, 0.48);
                k.smoke(p, r * 0.6, 6, 0.17, 5.0);
                k.haze(p, r, 4);
                k.sparks(p, r, 18, [1.0, 0.72, 0.32]);
                k.scorch(p, r * 0.9);
            }
        }
    }
}

/// Developer hooks for filming a power on a slow machine.
pub mod dev {
    use crate::{Match, Source};
    use eframe::egui;
    use faultline_core::Command;
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    use std::sync::OnceLock;

    /// FL_STEP=<secs>: every frame moves the match on by exactly this much,
    /// however long it took to draw.
    pub fn dt(raw: f32) -> f32 {
        static STEP: OnceLock<Option<f32>> = OnceLock::new();
        let Some(step) = *STEP.get_or_init(|| std::env::var("FL_STEP").ok()?.parse().ok()) else { return raw };
        let n = N.load(Relaxed);
        if n > LEAD && n <= LEAD + SKIP.load(Relaxed) { COARSE } else { step }
    }

    /// Frames drawn before the powers are called, frames drawn so far, and
    /// how many after the call are hurried through.
    const LEAD: u64 = 12;
    const COARSE: f32 = 0.25;
    static N: AtomicU64 = AtomicU64::new(0);
    static SKIP: AtomicU64 = AtomicU64::new(0);

    /// FL_BLIND: whether this frame is one FL_FILM does not save, so the scene
    /// need not be drawn (the software renderer takes seconds over each).
    pub fn blind() -> bool {
        static EVERY: OnceLock<Option<u64>> = OnceLock::new();
        let every = *EVERY.get_or_init(|| {
            std::env::var_os("FL_BLIND")?;
            std::env::var("FL_FILM").ok()?.split(',').nth(1)?.parse().ok()
        });
        let (n, start) = (N.load(Relaxed), LEAD + SKIP.load(Relaxed));
        every.is_some_and(|e| n < start || (n - start) % e > 2)
    }

    /// The tilt (radians above the horizon), height of aim and distance (metres)
    /// of the place of FL_CAM's list looked from now, if it gives a tilt.
    pub fn portrait() -> Option<(f32, f32, f32)> {
        *LOW.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// Which place of the list that is.
    static AT: AtomicU64 = AtomicU64::new(0);
    /// Whether a unit or building sits for it.
    static STILL: AtomicU64 = AtomicU64::new(0);
    static LOW: std::sync::Mutex<Option<(f32, f32, f32)>> = std::sync::Mutex::new(None);

    /// The k-th place of FL_CAM's list.
    pub fn look_from(m: &mut Match, k: usize) {
        let Ok(v) = std::env::var("FL_CAM") else { return };
        let Some(at) = v.split(';').nth(k) else { return };
        AT.store(k as u64, Relaxed);
        let mut f: Vec<f32> = at.split(',').filter_map(|s| s.trim().parse().ok()).collect();
        // A unit or building by its id: round from the way it faces.
        let id = at.split(',').next().unwrap_or_default().trim();
        if let Some(e) = m.game().entities.values().filter(|e| e.catalog_id.as_deref() == Some(id)).max_by_key(|e| e.id) {
            let (x, z, alt, rot) = m.world.drawn_at(e);
            STILL.store(1, Relaxed);
            f.splice(0..0, [x, z]);
            if let Some(y) = f.get_mut(3) {
                *y += rot;
            }
            if let Some(l) = f.get_mut(5) {
                *l += alt;
            }
        }
        *LOW.lock().unwrap_or_else(|e| e.into_inner()) = f.get(4).map(|t| (*t, f.get(5).copied().unwrap_or(0.0), f[2]));
        if let &[x, z, ..] = &f[..] {
            (m.cam.x, m.cam.z) = (x, z);
        }
        if let Some(d) = f.get(2) {
            m.cam.dist = *d;
        }
        if let Some(y) = f.get(3) {
            m.cam.yaw = *y;
        }
    }

    /// FL_POWER=<id>@<x>,<z>[@<seat>[@<after secs>]][;...]: call those powers a
    /// few frames in (`drop:<unit>` shows that vehicle being parachuted in,
    /// `spawn:<unit>` puts one there, `take` gives the seat the site there with
    /// its next delivery due, `launch` a Starship going up seven seconds later,
    /// `battery` gives that seat the nearest heavy battery, shelling the spot,
    /// `go:<unit>` sends all of the seat's there, `out:<unit>` lets their
    /// passengers out, `open` takes the walls of the
    /// sites away).
    /// FL_FILM=<dir>[,<every>[,<count>[,<from>]]]: from `from` seconds after
    /// that, save every n-th frame there as a jpg, and quit after `count`.
    pub fn frame(ctx: &egui::Context, m: &mut Match) {
        static ON: OnceLock<(Option<String>, Option<(String, u64, u64)>)> = OnceLock::new();
        let (power, film) = ON.get_or_init(|| {
            let film = std::env::var("FL_FILM").ok().map(|v| {
                let mut f = v.split(',');
                let dir = f.next().unwrap_or(".").to_owned();
                let mut n = || f.next().and_then(|s| s.parse().ok());
                let out = (dir, n().unwrap_or(2), n().unwrap_or(u64::MAX));
                SKIP.store(n().unwrap_or(0) * (1.0 / COARSE) as u64, Relaxed);
                out
            });
            (std::env::var("FL_POWER").ok(), film)
        });
        if power.is_none() && film.is_none() {
            return;
        }
        let n = N.fetch_add(1, Relaxed);
        if n >= LEAD {
            let step = dt(0.05);
            let t = (n - LEAD) as f32 * step;
            for call in power.iter().flat_map(|p| p.split(';')) {
                let late = call.split('@').nth(3).and_then(|s| s.trim().parse().ok()).unwrap_or(0.0f32);
                if late < t - step * 0.5 || late >= t + step * 0.5 {
                    continue;
                }
                let mut f = call.split('@');
                let id = f.next().unwrap_or_default().trim();
                let at: Vec<i32> = f.next().unwrap_or("0,0").split(',').filter_map(|s| s.trim().parse::<f32>().ok()).map(|v| (v * 1000.0) as i32).collect();
                let seat = f.next().and_then(|s| s.trim().parse().ok()).unwrap_or(0usize);
                if let (Some(unit), &[x, z]) = (id.strip_prefix("drop:"), &at[..]) {
                    m.world.fx_events.push(faultline_core::GameEvent::Dropping { owner: seat, unit_id: unit.into(), at: (x, z), secs: 6 });
                    continue;
                }
                if let (Source::Local(g), &[x, z], "take") = (&mut m.src, &at[..], id) {
                    // A mine stands there at once.
                    if let Some(o) = g.plot_at(x, z).filter(|o| g.plot_free(o)).map(|o| (o.id, o.x, o.z)) {
                        let dozer = g.entities.values().find(|e| e.owner == seat && crate::cat::role_of(e) == "builder").and_then(|e| e.catalog_id.clone());
                        g.players[seat].credits += 1200;
                        g.command(seat, Command::SpawnCatalogUnit { unit_id: dozer.unwrap_or_default(), x: o.1, z: o.2 }).ok();
                        let id = g.entities.keys().max().copied().unwrap_or_default();
                        g.command(seat, Command::Capture { ids: vec![id], objective: o.0 }).ok();
                        (0..90).for_each(|_| g.step());
                        g.entities.values_mut().filter(|b| (b.x, b.z) == (o.1, o.2)).filter_map(|b| b.construction.as_mut()).for_each(|c| c.ticks_done = c.ticks_required - 1);
                        continue;
                    }
                    if let Some(o) = g.objectives.iter_mut().min_by_key(|o| (o.x - x).unsigned_abs() + (o.z - z).unsigned_abs()) {
                        // Whatever it delivers comes at once.
                        (o.owner, o.timer) = (Some(seat), o.timer.max(u32::MAX / 2));
                    }
                    continue;
                }
                if let (Source::Local(g), &[x, z], Some(unit)) = (&mut m.src, &at[..], id.strip_prefix("spawn:")) {
                    g.command(seat, Command::SpawnCatalogUnit { unit_id: unit.into(), x, z }).ok();
                    continue;
                }
                if let (Source::Local(g), &[x, z], Some(unit)) = (&mut m.src, &at[..], id.strip_prefix("go:")) {
                    let ids = g.entities.values().filter(|e| e.owner == seat && e.catalog_id.as_deref() == Some(unit)).map(|e| e.id).collect();
                    g.command(seat, Command::Move { ids, x, z }).ok();
                    continue;
                }
                if let (Source::Local(g), Some(unit)) = (&mut m.src, id.strip_prefix("out:")) {
                    let ids: Vec<_> = g.entities.values().filter(|e| e.owner == seat && e.catalog_id.as_deref() == Some(unit)).map(|e| e.id).collect();
                    for carrier in ids {
                        g.command(seat, Command::Unload { carrier, one: None }).ok();
                    }
                    continue;
                }
                if let (Source::Local(g), "open") = (&mut m.src, id) {
                    g.terrain.iter_mut().for_each(|t| t.walls.clear());
                    continue;
                }
                if let (Source::Local(g), &[x, z], "battery") = (&mut m.src, &at[..], id) {
                    let near = g.objectives.iter_mut().filter(|o| o.guns.is_some()).min_by_key(|o| i64::from(o.x - x).pow(2) + i64::from(o.z - z).pow(2));
                    if let Some(o) = near {
                        o.owner = Some(seat);
                        if let Some(gun) = &mut o.guns {
                            (gun.crew, gun.ready) = (Some(seat), 150);
                            gun.order = Some(faultline_core::battery::Fire { target: None, at: (x, z), salvos: 3 });
                        }
                    }
                    continue;
                }
                if let (Source::Local(g), &[x, z], "launch") = (&mut m.src, &at[..], id) {
                    if let Some(p) = g.players.get_mut(seat) {
                        p.credits += 50_000;
                    }
                    g.command(seat, Command::SpawnCatalogUnit { unit_id: "coalition_intel".into(), x, z }).ok();
                    let hq = g.entities.values().find(|e| e.owner == seat && e.catalog_id.as_deref() == Some("coalition_hq")).map_or((0, 0), |e| (e.x, e.z));
                    for (dx, dz) in [(14_000, 0), (-14_000, 0), (0, 14_000), (0, -14_000)] {
                        g.command(seat, Command::SpawnCatalogUnit { unit_id: "coalition_power".into(), x: hq.0 + dx, z: hq.1 + dz }).ok();
                    }
                    for e in g.entities.values_mut().filter(|e| e.catalog_id.as_deref() == Some("coalition_intel")) {
                        (e.tac.sat, e.tac.sat_left) = (1, 210);
                    }
                    continue;
                }
                if let (Source::Local(g), &[x, z]) = (&mut m.src, &at[..]) {
                    ready(g, seat, id);
                    if let Err(e) = g.command(seat, Command::ActivatePower { power_id: id.into(), x, z }) {
                        eprintln!("FL_POWER {id}: {e:?}");
                    }
                }
            }
        }
        let Some((dir, every, count)) = film else { return };
        let start = LEAD + SKIP.load(Relaxed);
        // For a portrait of something everything holds still.
        if portrait().is_some() {
            m.paused |= n >= start && STILL.load(Relaxed) > 0;
            look_from(m, AT.load(Relaxed) as usize);
        }
        // A saved frame is drawn after this one, so the next scene waits a little.
        if n >= start + 3 && (n - start - 3).is_multiple_of(*every) {
            crate::hudshots::show(m, ((n - start - 3) / every) as usize + 1);
        }
        if n > start && (n - start - 1).is_multiple_of(*every) {
            look_from(m, ((n - start - 1) / every) as usize + 1);
        }
        if n >= start && (n - start).is_multiple_of(*every) {
            let k = (n - start) / every;
            if k > *count {
                std::process::exit(0);
            }
            if k < *count {
                let file = format!("{dir}/{k:04}.jpg");
                let _ = std::fs::create_dir_all(dir);
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |shot| {
                    let rgb: Vec<u8> = shot.pixels().iter().flat_map(|p| [p.r(), p.g(), p.b()]).collect();
                    let (w, h) = (shot.width() as u32, shot.height() as u32);
                    if let Ok(mut f) = std::fs::File::create(&file) {
                        let _ = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut f, 92).encode(&rgb, w, h, image::ExtendedColorType::Rgb8);
                    }
                })));
            }
        }
    }

    /// Give `seat` the power, charged, with the buildings it hangs on.
    pub fn ready(g: &mut faultline_core::Game, seat: usize, id: &str) {
        let Some(p) = g.players.get_mut(seat) else { return };
        p.credits += 50_000;
        p.rank = 2;
        p.researched_powers.insert(id.into(), true);
        match p.powers.iter_mut().find(|s| s.id == id) {
            Some(s) => s.left = 0,
            None => p.powers.push(faultline_core::PowerSlot { id: id.into(), mk: 0, tier: 0, left: 0, max: 100 }),
        }
        let key = p.faction.key().to_owned();
        let hq = g.entities.values().find(|e| e.owner == seat && e.catalog_id.as_deref().is_some_and(|c| c.ends_with("_hq"))).map(|e| (e.x, e.z));
        if let Some((x, z)) = hq {
            let (sx, sz) = (-x.signum(), -z.signum());
            for (k, role) in ["super", "tech"].into_iter().enumerate() {
                let (dx, dz) = if k == 0 { (16_000 * sx, 0) } else { (0, 16_000 * sz) };
                g.command(seat, Command::SpawnCatalogUnit { unit_id: format!("{key}_{role}"), x: x + dx, z: z + dz }).ok();
            }
        }
    }
}
