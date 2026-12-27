//! What the generals' own abilities (`sim/edges` in the core) look like on
//! the field: lasers, charging tanks, guns in their pits, burning ground, the
//! tanker's boom and hoses. Nearly all of it is read off the match itself, so
//! it is right after a jump in a replay too.
use crate::assets3d::{models, Model, Models};
use crate::audio::{play_at, Sfx};
use crate::cat;
use crate::digs::{Dig, What};
use crate::fx::{Fx, Kind};
use crate::strikes::{aim, Body, View};
use crate::trenches::{Mesh, BAGROW};
use crate::weather::Cover;
use faultline_core::sim::edges::fires::Pit;
use faultline_core::{Entity, EntityId, EntityKind, GameEvent};
use glam::{Mat4, Vec2, Vec3};
use std::collections::{HashMap, HashSet};
use std::f32::consts::TAU;

const TPS: f32 = faultline_core::TICKS_PER_SECOND as f32;
/// Pits their guns have left: they stay in the ground, the oldest filled in first.
const OLD: usize = 18;

const HOSE: &str = "edge:hose";
const DROGUE: &str = "edge:drogue";
/// What can dig in, by tag.
const DIGS_IN: &str = "arty";
const BERM: &str = "edge:berm:";
/// `Inst::tint[3]` of loose earth (`earth` in shader.wgsl).
pub const EARTH: f32 = 3.09;
const NET: &str = "edge:net:";

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Repeatable noise, 0-1.
fn hash(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 13;
    (h & 0xffff) as f32 / 65535.0
}

/// A gun's pit: whose it is, which way it faces, how far it is dug and the net
/// over it.
struct Hole {
    unit: String,
    at: (f32, f32),
    yaw: f32,
    foot: [f32; 3],
    dug: f32,
    net: f32,
    /// In and under its net.
    set: bool,
}

impl Hole {
    fn dig(&self, id: EntityId) -> Dig {
        let what = What::Pit { hx: self.foot[0] + 0.75, hz: (self.foot[2] - self.foot[1]) * 0.5 + 0.5, yaw: self.yaw };
        let mid = (self.foot[1] + self.foot[2]) * 0.5;
        let at = (self.at.0 + mid * self.yaw.sin(), self.at.1 + mid * self.yaw.cos());
        Dig { id: id | 1 << 30, what, stage: (self.dug * 4.0).ceil().clamp(1.0, 4.0) as u8, at: vec![at], front: (0.0, 1.0) }
    }

    /// Where it lies, leaning with the ground.
    fn base(&self, v: &View) -> Mat4 {
        let (sin, cos) = self.yaw.sin_cos();
        let h = |x: f32, z: f32| (v.ground)(self.at.0 + x * cos + z * sin, self.at.1 - x * sin + z * cos);
        let (w, l) = (self.foot[0] + 1.0, self.foot[2]);
        let mut m = Mat4::from_translation(Vec3::new(self.at.0, h(0.0, 0.0), self.at.1)) * Mat4::from_rotation_y(self.yaw);
        m.x_axis.y = (h(w, 0.0) - h(-w, 0.0)) / (2.0 * w);
        m.z_axis.y = (h(0.0, l) - h(0.0, -l)) / (2.0 * l);
        m
    }
}

/// Whether it stands under its net: its own side needs no other sign of that.
pub fn dug(e: &Entity) -> bool {
    e.tac.edge.as_ref().is_some_and(|s| s.pit == Pit::Dug)
}

/// Whether a model is made of the ground it lies on.
pub fn earthen(id: &str) -> bool {
    id.starts_with(BERM)
}

/// Whether a model stands on the ground, in the fog of war like everything there.
pub fn grounded(id: &str) -> bool {
    id.starts_with(BERM) || id.starts_with(NET) || id == BAGROW
}

/// A tanker in the air: how far its boom is down, out and round, and how much
/// of either hose is out.
#[derive(Default)]
struct Rig {
    down: f32,
    out: f32,
    round: f32,
    hoses: [f32; 2],
    /// Who is behind it, from its own middle: the boom's, and either hose's.
    line: [Option<(EntityId, Vec3)>; 3],
    turn: f32,
}

/// How far below the tanker one behind it flies, on the boom, on a hose and waiting.
const BELOW: [f32; 3] = [2.5, 1.5, 3.6];

/// A blast of an ability for `strikes` to play: what, where, how wide, and
/// whether its own side sent it.
pub struct Bang {
    pub kind: Boom,
    pub at: Vec3,
    pub r: f32,
    pub own: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Boom {
    /// All of a Time on Target coming down as one.
    Salvo,
    Car,
    House,
    /// A way up out of the ground.
    Hole,
}

#[derive(Default)]
pub struct Edges {
    pits: HashMap<EntityId, Hole>,
    old: Vec<(EntityId, Hole)>,
    /// When each patch of burning ground caught.
    lit: Vec<((i32, i32), f32)>,
    /// Tanks charging: where they were a frame ago, and since when.
    runs: HashMap<EntityId, (Vec3, f32)>,
    /// Salvos that have come down already.
    salvos: Vec<((i32, i32), u64)>,
    /// Launchers that aren't any, and where they stand.
    dummies: HashMap<EntityId, Vec3>,
    rigs: HashMap<EntityId, Rig>,
    /// Heights of the aircraft behind a tanker, and of men on other people's tanks.
    levels: HashMap<EntityId, f32>,
    /// Where bombs of Kahn's went off this frame.
    bombed: Vec<(i32, i32)>,
    /// Kang's holes on their way up: where, and how far.
    shafts: Vec<(Dig, u64)>,
    /// Attack drones that have left their helicopter already.
    away: HashSet<EntityId>,
    pub bangs: Vec<Bang>,
}

/// Whether the viewer is on the side of `owner`.
fn ours(v: &View, owner: usize) -> bool {
    v.team == u8::MAX || v.g.players.get(owner).is_some_and(|p| p.team == v.team)
}

fn at(e: &Entity) -> (f32, f32) {
    (e.x as f32 / 1000.0, e.z as f32 / 1000.0)
}

fn shown(v: &View, e: &Entity) -> bool {
    let (x, z) = at(e);
    ours(v, e.owner) || (v.sees)(x, z) && !v.g.hidden(v.team, e)
}

pub fn model_of(e: &Entity) -> Option<&'static Model> {
    let m = models();
    let id = e.catalog_id.as_ref()?;
    m.get(&format!("{}:{id}", if e.kind == EntityKind::Building { "b" } else { "u" })).map(|i| &m.list[i])
}

impl Edges {
    pub fn frame(&mut self, fx: &mut Fx, v: &View, events: &[GameEvent], dt: f32, bodies: &mut Vec<Body>) {
        self.bangs.clear();
        self.bombed.clear();
        for e in events {
            match *e {
                GameEvent::Bombed { at, r, building, .. } => {
                    let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                    self.bombed.push(at);
                    let kind = if building { Boom::House } else { Boom::Car };
                    self.bangs.push(Bang { kind, at: Vec3::new(x, (v.ground)(x, z), z), r: r as f32 / 1000.0, own: false });
                }
                GameEvent::Crushed { by, at, what } => flat(fx, v, by, at, what),
                GameEvent::HiveLaunch { house, at } => self.hatch(fx, v, house, at),
                GameEvent::Departed { id } | GameEvent::EntityDestroyed { id, .. } => {
                    if let Some(p) = self.dummies.remove(&id).filter(|p| (v.sees)(p.x, p.z)) {
                        folds(fx, p);
                    }
                }
                _ => {}
            }
        }
        self.eyes(fx, v);
        self.runs(fx, v, dt);
        self.salvo(v);
        rams(fx, v, dt);
        self.guns(fx, v, dt, bodies);
        self.tankers(v, dt);
        self.climbs(v);
        self.burrows(fx, v, dt);
        self.drops(fx, v);
        self.dummies = v.g.entities.values().filter(|e| faultline_core::sim::edges::fires::is_dummy(e)).filter_map(|e| Some((e.id, (v.drawn)(e.id)?))).collect();
    }

    /// Whether the blast at this spot is one `bangs` has already.
    pub fn has(&self, at: (i32, i32)) -> bool {
        self.bombed.contains(&at)
    }

    /// Hale's soldiers: the beam only their own side can make out.
    fn eyes(&self, fx: &mut Fx, v: &View) {
        for e in v.g.entities.values() {
            let Some(s) = e.tac.edge.as_ref().filter(|s| s.until > v.g.tick) else { continue };
            let Some(t) = s.target.and_then(|t| v.g.entities.get(&t)) else { continue };
            if !ours(v, e.owner) || v.g.edge_is(e.owner, "eyes").is_none() {
                continue;
            }
            let (Some(a), Some(b)) = ((v.drawn)(e.id), (v.drawn)(t.id)) else { continue };
            let way = Vec3::new(b.x - a.x, 0.0, b.z - a.z).normalize_or(Vec3::Z);
            let top = model_of(t).map_or(2.0, |m| m.top);
            // On the side of it he can see.
            let deep = cat::def_of(t).map_or(1.2, |d| cat::n(d, "size").max(cat::n(d, "r") * 0.9)) as f32;
            let from = a + way * 0.45 + Vec3::Y * 1.15;
            let to = b - way * deep * 0.8 + Vec3::Y * (top * 0.5).min(3.0);
            // A hand is never quite still.
            let shake = |k: f32| (v.now * k + e.id as f32).sin() * 0.07;
            let to = to + Vec3::new(shake(5.1), shake(3.7), shake(4.3));
            fx.ray(from, to, 0.34, [0.34, 0.025, 0.012]);
            fx.ray(from, to, 0.09, [1.7, 0.16, 0.07]);
            let k = 0.85 + 0.15 * (v.now * 23.0).sin();
            fx.dot(to, [2.6 * k, 0.24 * k, 0.1 * k], 0.62);
            fx.dot(from, [1.0, 0.1, 0.04], 0.26);
        }
    }

    /// Thunder Run: engines wide open, black smoke and dust behind them.
    fn runs(&mut self, fx: &mut Fx, v: &View, dt: f32) {
        let was = std::mem::take(&mut self.runs);
        let busy = (1.3 - fx.load()).clamp(0.3, 1.0);
        for e in v.g.entities.values().filter(|e| e.tac.edge.as_ref().is_some_and(|s| s.rush)) {
            if e.inside.is_some() || !shown(v, e) {
                continue;
            }
            let (Some(p), Some(rot)) = ((v.drawn)(e.id), (v.facing)(e.id)) else { continue };
            let (last, since) = was.get(&e.id).copied().unwrap_or((p, v.now));
            self.runs.insert(e.id, (p, since));
            let Some(m) = model_of(e) else { continue };
            let fwd = Vec3::new(rot.sin(), 0.0, rot.cos());
            let side = Vec3::new(fwd.z, 0.0, -fwd.x);
            let pace = if dt > 0.0 { ((p - last).length() / dt / 9.0).min(1.0) } else { 0.0 };
            // They rev up as the order comes.
            let rev = 1.0 - smooth(0.2, 1.4, v.now - since);
            let deck = p + fwd * m.foot[1] * 0.92 + Vec3::Y * (m.top * 0.42).min(1.5);
            for _ in 0..fx.often(dt * (4.0 + 7.0 * pace + 16.0 * rev) * busy) {
                // Along the way it came since the last one, so that they run together.
                let o = side * fx.rnd(-0.6, 0.6) * m.foot[0] + (last - p) * fx.rnd(0.0, 1.0);
                let up = Vec3::Y * fx.rnd(0.9, 2.0) * (1.0 + 0.8 * rev) + fwd * fx.rnd(0.5, 3.5) * pace;
                let (l, w, s, c) = (fx.rnd(1.2, 2.2), fx.rnd(0.7, 1.1), fx.rnd(2.6, 4.2), fx.rnd(0.13, 0.22));
                fx.smoke(deck + o, up, l, w, s, [c, c * 0.95, c * 0.88], 0.4 + 0.15 * rev, 0.2, 1.4);
            }
            if pace > 0.15 && p.y > 0.3 {
                let (cover, c) = fx.cover.unwrap_or((Cover::Bare, fx.soil.unwrap_or([0.55, 0.47, 0.36])));
                fx.kick(p, fwd, m.foot[2].max(1.4) * 0.95, pace, cover, &[c; 3], dt * 1.5);
            }
        }
    }

    /// The last shells of a Time on Target are down: one ring for all of them.
    fn salvo(&mut self, v: &View) {
        self.salvos.retain(|s| v.g.tick < s.1 + 90 && v.g.tick + 200 > s.1);
        for s in &v.g.edges.fires.tot {
            let key = (s.at, s.lands);
            if v.g.tick < s.lands + 7 || self.salvos.contains(&key) {
                continue;
            }
            self.salvos.push(key);
            let (x, z) = (s.at.0 as f32 / 1000.0, s.at.1 as f32 / 1000.0);
            self.bangs.push(Bang { kind: Boom::Salvo, at: Vec3::new(x, (v.ground)(x, z), z), r: s.r as f32 / 1000.0, own: ours(v, s.owner) });
        }
    }

    /// Ri's guns: a bank of earth round each, sandbags in front and a net on poles.
    fn guns(&mut self, fx: &mut Fx, v: &View, dt: f32, bodies: &mut Vec<Body>) {
        let mut there = Vec::new();
        for e in v.g.entities.values() {
            let Some(s) = e.tac.edge.as_ref().filter(|s| s.pit != Pit::None) else { continue };
            // Whoever has seen it dig still knows the place.
            there.push(e.id);
            if !shown(v, e) {
                continue;
            }
            let (Some(m), Some(yaw), Some(edge), Some(unit)) = (model_of(e), (v.facing)(e.id), v.g.edge_is(e.owner, "dugin"), &e.catalog_id) else { continue };
            let left = s.until.saturating_sub(v.g.tick) as f32 / TPS;
            let h = self.pits.entry(e.id).or_insert_with(|| Hole { unit: unit.clone(), at: at(e), yaw, foot: m.foot, dug: 0.0, net: 0.0, set: false });
            let (dug, net) = match s.pit {
                Pit::Digging => (1.0 - left / (cat::n(edge, "secs") as f32).max(0.1), 0.0),
                Pit::Dug => (1.0, 1.0),
                _ => (1.0, 0.0),
            };
            // A track dropped and the breech closed: it is in, or on its way out.
            if (net > 0.5) != h.set {
                h.set = net > 0.5;
                if h.dug > 0.3 {
                    play_at(Sfx::Reload, h.at.0, h.at.1);
                }
            }
            h.dug = dug.clamp(0.05, 1.0);
            h.net += (net - h.net).clamp(-dt * 1.6, dt * 1.1);
            if s.pit != Pit::Dug {
                let base = h.base(v);
                let (w, l) = (h.foot[0] + 1.6, h.foot[2] + 1.4);
                for (x, z) in [(w, 0.4), (-w, -0.4), (0.3, l)] {
                    spade(fx, base.transform_point3(Vec3::new(x, 0.3, z)), dt);
                }
            }
        }
        // The pit stays when the gun has gone, a little lower.
        let old = &mut self.old;
        self.pits.retain(|id, h| {
            let stays = there.contains(id);
            if !stays && h.dug > 0.4 {
                old.retain(|o| o.0 != *id);
                old.push((*id, Hole { unit: std::mem::take(&mut h.unit), dug: h.dug * 0.62, net: 0.0, ..*h }));
            }
            stays
        });
        if self.old.len() > OLD {
            self.old.remove(0);
        }
        let ground = match fx.cover {
            Some((Cover::Snow, _)) => 2,
            Some((Cover::Sand | Cover::Ash, _)) => 1,
            _ => 0,
        };
        for h in self.pits.values().chain(self.old.iter().map(|o| &o.1)) {
            let base = h.base(v);
            let body = |model: String, base: Mat4| Body { model, base, owner: usize::MAX, pose: 0.0 };
            let up = smooth(0.0, 1.0, h.dug);
            bodies.push(body(format!("{BERM}{}", h.unit), base * Mat4::from_translation(Vec3::Y * (up - 1.0) * 0.12) * Mat4::from_scale(Vec3::new(1.0, up * 0.98, 1.0))));
            // Bags along the crest in front, for as long as somebody is there.
            let bags = smooth(0.62, 1.0, h.dug);
            if bags > 0.05 {
                let round = (h.foot[0] + 0.75) * 0.95;
                let mid = h.foot[2] + 0.7 - round;
                for a in [-0.62f32, 0.0, 0.62] {
                    let o = Vec3::new(a.sin() * (h.foot[0] + 1.35), 0.82, mid + a.cos() * (round + 0.6));
                    bodies.push(body(BAGROW.to_owned(), base * Mat4::from_translation(o) * Mat4::from_rotation_y(a) * Mat4::from_scale(Vec3::new(1.0, bags, 1.1))));
                }
            }
            if h.net > 0.02 {
                let k = 0.15 + 0.85 * smooth(0.0, 1.0, h.net);
                bodies.push(body(format!("{NET}{ground}:{}", h.unit), base * Mat4::from_scale(Vec3::new(1.0, k, 1.0))));
            }
        }
    }

    /// Earth thrown up round the guns, for the ground to be painted with.
    pub fn digs(&self) -> impl Iterator<Item = Dig> + '_ {
        let mut now: Vec<Dig> = self.old.iter().filter(|o| !self.pits.contains_key(&o.0)).map(|(id, h)| h.dig(*id)).collect();
        now.extend(self.pits.iter().map(|(id, h)| h.dig(*id)));
        now.extend(self.shafts.iter().map(|s| s.0.clone()));
        now.sort_by_key(|d| d.id);
        now.into_iter()
    }

    /// Ground Volkova's guns have set alight: `dt` seconds of it.
    pub fn scorched(&mut self, fx: &mut Fx, v: &View, night: f32) {
        let zones: Vec<_> = v.g.zones.iter().filter(|z| z.scorch).collect();
        self.lit.retain(|l| zones.iter().any(|z| (z.x, z.z) == l.0));
        let mut seen = Vec::new();
        for z in &zones {
            let c = Vec2::new(z.x as f32, z.z as f32) / 1000.0;
            let own = v.team == u8::MAX || z.team == v.team;
            if own || (v.sees)(c.x, c.y) {
                seen.push((c, (z.x, z.z), z.r as f32 / 1000.0, z.until.saturating_sub(v.g.tick) as f32 / TPS, own));
            }
        }
        // Many patches at once burn with fewer flames each.
        let share = (8.0 / seen.len().max(1) as f32).clamp(0.35, 1.0);
        for (c, key, r, left, own) in seen {
            fx.open = own;
            let id = key.0.unsigned_abs().wrapping_mul(31) ^ key.1.unsigned_abs();
            let on = |o: Vec2| Vec3::new(c.x + o.x, (v.ground)(c.x + o.x, c.y + o.y) + 0.08, c.y + o.y);
            let since = match self.lit.iter().find(|l| l.0 == key) {
                Some(l) => v.now - l.1,
                None => {
                    self.lit.push((key, v.now));
                    // Black in unequal blots, so that it has no round edge.
                    fx.charred(on(Vec2::ZERO), r * 2.3, left + 90.0);
                    for k in 0..3 {
                        let o = Vec2::from_angle((k as f32 + hash(id, k)) * TAU / 3.0) * r * (0.55 + 0.3 * hash(id, k + 9));
                        fx.charred(on(o), r * (1.0 + 0.6 * hash(id, k + 17)), left + 90.0);
                    }
                    0.0
                }
            };
            let n = ((r * 3.1 * share).round() as u32).clamp(4, 15);
            for k in 0..n {
                let h = |i: u32| hash(id ^ (k * 97 + 5), i);
                // Spread evenly, each a little off its place.
                let a = (k as f32 * 0.618_034 + h(1) * 0.12) * TAU;
                let far = ((k as f32 + 0.5) / n as f32).sqrt() * r * 0.92;
                let p = on(Vec2::from_angle(a) * far);
                if p.y < 0.12 {
                    continue;
                }
                let seed = h(2);
                let size = 0.5 + 0.85 * h(3) * h(4);
                // It runs outwards, licks up here and there, and dies from the rim in.
                let up = smooth(0.0, 0.9, since - 0.7 * far / r - 0.25 * seed);
                let out = smooth(0.0, 1.6, left - 1.1 * far / r);
                let lick = 0.62 + 0.38 * (v.now * (0.9 + 0.8 * seed) + seed * 40.0).sin();
                let smoky = k % 4 == 1;
                fx.alight(p, size, if smoky { 5.5 + 2.5 * seed } else { 0.0 }, up * out * lick, if smoky { 0.55 * up * out.max(0.35) } else { 0.0 }, seed);
            }
            if night > 0.0 {
                let k = 7.0 * smooth(0.0, 1.0, since) * smooth(0.0, 2.0, left) * night * (0.85 + 0.15 * (v.now * 11.0 + c.x).sin());
                let p = on(Vec2::ZERO);
                fx.shine.push(([p.x, p.y + 2.0, p.z, r * 4.5], [k, k * 0.36, k * 0.07, k]));
            }
        }
        fx.open = false;
    }

    /// Who is behind each tanker, and where from it.
    fn tankers(&mut self, v: &View, dt: f32) {
        self.levels.clear();
        let air = &v.g.edges.air;
        self.rigs.retain(|id, _| air.tankers.iter().any(|t| t.id == *id));
        for t in &air.tankers {
            let rig = self.rigs.entry(t.id).or_default();
            let (Some(p), Some(rot)) = ((v.drawn)(t.id), (v.facing)(t.id)) else { continue };
            let level = p.y - (v.ground)(p.x, p.z);
            let back = Mat4::from_rotation_y(-rot);
            rig.line = [None; 3];
            for (i, id) in t.line.iter().enumerate() {
                let Some((id, e)) = id.and_then(|id| Some((id, v.g.entities.get(&id)?))) else { continue };
                let (x, z) = at(e);
                // It comes down to its place once it is close.
                let near = 1.0 - smooth(14.0, 40.0, (x - p.x).hypot(z - p.z));
                if near <= 0.0 {
                    continue;
                }
                self.levels.insert(id, level - BELOW[i.div_ceil(2).min(2)] * near);
                if let Some(q) = (v.drawn)(id).filter(|_| i < 3 && air.serving.contains(&(t.id, id))) {
                    rig.line[i] = Some((id, back.transform_vector3(q - p)));
                }
            }
            // The boom comes down with somebody behind it, and stays down between two of them.
            let ease = |v: &mut f32, to: f32, k: f32| *v += (to - *v) * (dt * k).min(1.0);
            let any = t.line.iter().take(3).any(Option::is_some);
            ease(&mut rig.turn, f32::from(u8::from(any && t.until > 0)), 1.2);
            // The hoses trail for as long as it is on station.
            let out = t.until > v.g.tick;
            for k in 0..2 {
                let to = if rig.line[k + 1].is_some() { 1.0 } else if out { 0.7 } else { 0.0 };
                rig.hoses[k] += (to - rig.hoses[k]).clamp(-dt * 0.5, dt * 0.7);
            }
        }
    }

    /// Mirza's people climb up the side of what they take, and in through the hatch.
    fn climbs(&mut self, v: &View) {
        for j in &v.g.edges.irregular.jacks {
            let Some(m) = v.g.entities.get(&j.target).and_then(model_of) else { continue };
            let k = (v.g.tick.saturating_sub(j.from)) as f32 / (j.until.saturating_sub(j.from)).max(1) as f32;
            let top = (m.top * 0.72).min(2.3);
            self.levels.insert(j.by, top * smooth(0.0, 0.4, k) - 1.5 * smooth(0.8, 1.0, k));
        }
    }

    /// Storm Corps digging: a heap that grows, and the earth that flies when they are through.
    fn burrows(&mut self, fx: &mut Fx, v: &View, dt: f32) {
        let was = std::mem::take(&mut self.shafts);
        let state = &v.g.edges.irregular;
        for d in &state.digs {
            let men: Vec<&Entity> = d.men.iter().filter_map(|m| v.g.entities.get(m)).collect();
            if !men.iter().any(|e| shown(v, e)) {
                continue;
            }
            let secs = v.g.edge_is(d.owner, "dig").map_or(12.0, |e| cat::n(e, "secs")) as f32;
            let done = (1.0 - d.due.saturating_sub(v.g.tick) as f32 / TPS / secs.max(1.0)).clamp(0.0, 1.0);
            let step = (done * 5.0).ceil().max(1.0) / 5.0;
            let (x, z) = (d.at.0 as f32 / 1000.0, d.at.1 as f32 / 1000.0);
            let what = What::Works { hx: 0.5 + 0.7 * step, hz: 0.5 + 0.7 * step, yaw: 0.4, reach: 1.0 + 1.6 * step, heap: 0.3 + 0.55 * step };
            let id = d.men.first().copied().unwrap_or(0) | 1 << 29;
            self.shafts.push((Dig { id, what, stage: (step * 5.0) as u8, at: vec![(x, z)], front: (0.0, 1.0) }, d.due));
            let p = Vec3::new(x, (v.ground)(x, z), z);
            for _ in 0..men.len().min(3) {
                let a = fx.rnd(0.0, TAU);
                let r = fx.rnd(0.6, 1.6);
                spade(fx, p + Vec3::new(a.cos(), 0.4, a.sin()) * r, dt * 0.7);
            }
        }
        for (d, due) in was {
            let at = d.at[0];
            let near = |id: &EntityId| v.g.entities.get(id).map(self::at).is_some_and(|q| (q.0 - at.0).hypot(q.1 - at.1) < 8.0);
            if v.g.tick >= due && v.g.tick < due + 60 && !self.shafts.iter().any(|s| s.0.id == d.id) && state.holes.iter().any(near) {
                play_at(Sfx::Collapse, at.0, at.1);
                self.bangs.push(Bang { kind: Boom::Hole, at: Vec3::new(at.0, (v.ground)(at.0, at.1), at.1), r: 3.2, own: false });
            }
        }
    }

    /// The height an aircraft behind a tanker holds, or a man on a tank.
    pub fn level(&self, id: EntityId) -> Option<f32> {
        self.levels.get(&id).copied()
    }

    /// The boom and hoses of a tanker drawn at `base`: where they are now, and
    /// the hoses to draw.
    pub fn refuel(&mut self, id: EntityId, model: &Model, base: Mat4, time: f32, dt: f32) -> Vec<(&'static str, Mat4)> {
        let Some(rig) = self.rigs.get_mut(&id) else { return Vec::new() };
        let num = |v: &serde_json::Value| v.as_f64().unwrap_or(0.0) as f32;
        let point = |v: &serde_json::Value| Vec3::new(num(&v[0]), num(&v[1]), num(&v[2]));
        let boom = &model.meta["boom"];
        let (hinge, tilt, long) = (point(&boom["at"]), num(&boom["tilt"]), num(&boom["long"]));
        let k = base.x_axis.truncate().length().max(0.01);
        // A place behind the tanker, in its own model's measure.
        let level = |rel: Vec3| {
            let turn = Mat4::from_rotation_y(base.z_axis.x.atan2(base.z_axis.z));
            base.inverse().transform_point3(base.w_axis.truncate() + turn.transform_vector3(rel))
        };
        let sway = Vec3::new((time * 0.9).sin() * 0.05, (time * 1.3).sin() * 0.05, 0.0);
        let mut want = (0.42 * rig.turn - tilt * (1.0 - rig.turn), 0.12 * long * rig.turn, 0.0);
        if let Some((_, rel)) = rig.line[0] {
            // Behind the cockpit, on its back.
            let d = level(rel + Vec3::Y * 0.55) - hinge + sway * 0.4;
            let down = (-d.y).atan2(d.x.hypot(d.z));
            let far = d.length();
            if (0.05..1.1).contains(&down) && far < long * 1.6 {
                want = (down, (far - long).max(-0.05), (-d.x).atan2(-d.z).clamp(-0.4, 0.4));
            }
        }
        let e = (dt * 3.5).min(1.0);
        rig.down += (want.0 - rig.down) * e;
        rig.out += (want.1 - rig.out) * e;
        rig.round += (want.2 - rig.round) * e;
        let mut out = Vec::new();
        for (i, pod) in model.meta["pods"].as_array().into_iter().flatten().enumerate().take(2) {
            let from = point(pod);
            let much = rig.hoses[i];
            if much < 0.03 {
                continue;
            }
            // line[1] flies on the side its model calls +x.
            let trail = from + Vec3::new(0.0, -1.5, -6.6) / k * much + sway * 2.0;
            let to = rig.line[i + 1].map_or(trail, |(_, rel)| {
                let nose = level(rel + Vec3::new(0.0, 0.25, 2.2));
                // Not across the sky to one that is still on its way in.
                trail.lerp(nose, 1.0 - smooth(1.5, 4.5, (nose - trail).length() * k))
            });
            // It hangs: straight out of the pod, then down, then with the wind.
            const N: usize = 9;
            let long = (to - from).length();
            let at = |t: f32| {
                let (a, b) = (from + Vec3::NEG_Z * long * 0.42, to + Vec3::new(0.0, -0.08, 0.36) * long);
                let u = 1.0 - t;
                let p = from * u * u * u + a * 3.0 * u * u * t + b * 3.0 * u * t * t + to * t * t * t;
                p + Vec3::Y * (t * 9.0 - time * 5.0).sin() * 0.035 * t * u * 4.0
            };
            for s in 0..N {
                let (a, b) = (at(s as f32 / N as f32), at((s + 1) as f32 / N as f32));
                out.push((HOSE, base * aim((a + b) * 0.5, b - a) * Mat4::from_scale(Vec3::new(1.0, 1.0, (b - a).length() * 1.03))));
            }
            out.push((DROGUE, base * aim(to, to - at(0.93))));
        }
        out
    }

    /// Where a tanker's `boom` or `boomtube` is.
    pub fn part(&self, id: EntityId, name: &str, tilt: f32) -> Option<Mat4> {
        let rig = self.rigs.get(&id)?;
        Some(if name == "boom" {
            Mat4::from_rotation_y(rig.round) * Mat4::from_rotation_x(-(rig.down + tilt))
        } else {
            Mat4::from_translation(Vec3::new(0.0, tilt.sin(), -tilt.cos()) * rig.out)
        })
    }

    /// Drones let go from the stub wings of a Z-10.
    fn drops(&mut self, fx: &mut Fx, v: &View) {
        let swarm = &v.g.edges.air.swarm;
        self.away.retain(|id| swarm.contains_key(id));
        let mut heard = None;
        for (&id, &mother) in swarm {
            if !self.away.insert(id) {
                continue;
            }
            let Some(p) = v.g.entities.get(&mother).filter(|e| shown(v, e)).and_then(|_| (v.drawn)(mother)) else { continue };
            let side = (v.facing)(mother).map_or(Vec3::X, |r| Vec3::new(r.cos(), 0.0, -r.sin())) * if id % 2 == 0 { 1.6 } else { -1.6 };
            for _ in 0..5 {
                let (l, s) = (fx.rnd(0.5, 0.9), fx.rnd(0.7, 1.2));
                let up = side.normalize() * fx.rnd(0.8, 2.4) + Vec3::Y * fx.rnd(-1.0, 0.2);
                fx.smoke(p + side, up, l, 0.35, s, [0.8, 0.8, 0.8], 0.45, 0.1, 1.5);
            }
            if heard != Some(mother) {
                heard = Some(mother);
                play_at(Sfx::RocketPod, p.x, p.z);
            }
        }
    }

    /// Drones coming up out of a house: a breath of dust off its roof.
    fn hatch(&mut self, fx: &mut Fx, v: &View, house: EntityId, p: (i32, i32)) {
        let (x, z) = (p.0 as f32 / 1000.0, p.1 as f32 / 1000.0);
        let Some(e) = v.g.entities.get(&house).filter(|e| shown(v, e)) else { return };
        let roof = Vec3::new(x, (v.ground)(x, z) + model_of(e).map_or(4.0, |m| m.top * 0.8), z);
        let wide = cat::def_of(e).map_or(2.0, |d| cat::n(d, "size")) as f32 * 0.5;
        for _ in 0..9 {
            let a = fx.rnd(0.0, TAU);
            let o = Vec3::new(a.cos(), 0.0, a.sin());
            let (l, s) = (fx.rnd(0.9, 1.6), fx.rnd(1.2, 2.1));
            let up = o * fx.rnd(1.2, 2.8) + Vec3::Y * fx.rnd(0.2, 1.0);
            fx.smoke(roof + o * wide * fx.rnd(0.1, 0.8), up, l, 0.6, s, [0.62, 0.58, 0.52], 0.4, 0.1, 1.6);
        }
        play_at(Sfx::Mortar, x, z);
    }
}

/// Earth off a shovel, and the dust of it.
fn spade(fx: &mut Fx, p: Vec3, dt: f32) {
    let soil = fx.soil.unwrap_or([0.55, 0.47, 0.36]);
    for _ in 0..fx.often(dt * 2.2) {
        let (l, s, k) = (fx.rnd(1.0, 1.9), fx.rnd(1.1, 1.9), fx.rnd(0.75, 1.0));
        let u = Vec3::new(fx.rnd(-0.7, 0.7), fx.rnd(0.4, 1.1), fx.rnd(-0.7, 0.7));
        fx.smoke(p, u, l, 0.4, s, soil.map(|c| c * k), 0.38, 0.1, 1.5);
    }
    for _ in 0..fx.often(dt * 5.0) {
        let (l, s, k) = (fx.rnd(1.2, 2.4), fx.rnd(0.08, 0.2), fx.rnd(0.4, 0.62));
        let u = Vec3::new(fx.rnd(-1.6, 1.6), fx.rnd(1.8, 3.6), fx.rnd(-1.6, 1.6));
        fx.emit(Kind::Chunk, p, u, l, s, s, soil.map(|c| c * k), 1.0, -12.0, 0.2);
    }
}

/// Something has gone under the tracks of `by`: 0 a soldier, 1 a vehicle, 2 a
/// wall or gun nest. Dust, and what it was made of.
fn flat(fx: &mut Fx, v: &View, by: EntityId, at: (i32, i32), what: u8) {
    let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
    if !(v.sees)(x, z) && !v.g.entities.get(&by).is_some_and(|e| ours(v, e.owner)) {
        return;
    }
    let p = Vec3::new(x, (v.ground)(x, z), z);
    let rot = (v.facing)(by).unwrap_or(0.0);
    let fwd = Vec3::new(rot.sin(), 0.0, rot.cos());
    let soil = fx.soil.unwrap_or([0.55, 0.47, 0.36]);
    let (puffs, bits, reach) = [(4, 0, 0.8), (9, 16, 1.6), (12, 20, 1.8)][usize::from(what.min(2))];
    for _ in 0..puffs {
        let a = fx.rnd(0.0, TAU);
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let (l, s, k) = (fx.rnd(1.0, 2.0), fx.rnd(1.6, 3.0) * reach / 1.6, fx.rnd(0.8, 1.05));
        let u = out * fx.rnd(1.0, 2.6) * reach + fwd * 1.5 + Vec3::Y * fx.rnd(0.3, 1.2);
        fx.smoke(p + out * reach * 0.5 + Vec3::Y * 0.3, u, l, 0.5 * reach, s, soil.map(|c| c * k), 0.5, 0.05, 1.5);
    }
    for _ in 0..bits {
        let a = fx.rnd(0.0, TAU);
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let (l, s, c) = (fx.rnd(3.0, 6.0), fx.rnd(0.1, 0.32), fx.rnd(0.12, 0.3));
        let c = if what == 1 { [c, c, c * 1.04] } else { [c * 1.5, c * 1.35, c * 1.1] };
        let u = out * fx.rnd(1.2, 5.0) + fwd * fx.rnd(0.0, 3.5) + Vec3::Y * fx.rnd(1.5, 5.5);
        fx.emit(Kind::Chunk, p + out * reach * 0.4 + Vec3::Y * fx.rnd(0.3, 1.3), u, l, s, s, c, 1.0, -14.0, 0.15);
    }
    if what == 1 {
        fx.shower(p + Vec3::Y * 0.8, (fwd + Vec3::Y * 0.6).normalize(), 14.0, 8.0, 1.0);
    }
}

/// Orlov's tanks leaning on a gun position: concrete breaking off where bow
/// and wall meet, dust, and the tracks digging in.
fn rams(fx: &mut Fx, v: &View, dt: f32) {
    for e in v.g.entities.values() {
        let Some(t) = e.tac.edge.as_ref().and_then(|s| s.target).filter(|_| v.g.edge_is(e.owner, "roller").is_some()) else { continue };
        let (Some(_), Some(p), Some(rot)) = (v.g.entities.get(&t).filter(|_| shown(v, e)), (v.drawn)(e.id), (v.facing)(e.id)) else { continue };
        let Some(m) = model_of(e) else { continue };
        let fwd = Vec3::new(rot.sin(), 0.0, rot.cos());
        let side = Vec3::new(fwd.z, 0.0, -fwd.x);
        let bow = p + fwd * m.foot[2] * 0.95;
        for _ in 0..fx.often(dt * 13.0) {
            let q = bow + side * fx.rnd(-1.0, 1.0) * m.foot[0] + Vec3::Y * fx.rnd(0.4, 1.6);
            let (l, s, k) = (fx.rnd(1.0, 2.2), fx.rnd(1.6, 3.2), fx.rnd(0.5, 0.68));
            let u = side * fx.rnd(-1.8, 1.8) - fwd * fx.rnd(0.0, 1.2) + Vec3::Y * fx.rnd(0.4, 1.8);
            fx.smoke(q, u, l, 0.5, s, [k, k * 0.97, k * 0.91], 0.42, 0.1, 1.4);
        }
        for _ in 0..fx.often(dt * 9.0) {
            let q = bow + side * fx.rnd(-1.0, 1.0) * m.foot[0] + Vec3::Y * fx.rnd(0.8, 2.0);
            let (l, s, c) = (fx.rnd(2.5, 5.0), fx.rnd(0.1, 0.34), fx.rnd(0.35, 0.55));
            let u = side * fx.rnd(-3.0, 3.0) - fwd * fx.rnd(0.5, 3.0) + Vec3::Y * fx.rnd(1.0, 4.0);
            fx.emit(Kind::Chunk, q, u, l, s, s, [c, c * 0.97, c * 0.92], 1.0, -14.0, 0.15);
        }
        fx.dozing(p - fwd * m.foot[2] * 0.4 + side * m.foot[0] * 0.8, dt * 0.6);
        fx.dozing(p - fwd * m.foot[2] * 0.4 - side * m.foot[0] * 0.8, dt * 0.6);
    }
}

/// A launcher of canvas and slats comes down in a heap.
fn folds(fx: &mut Fx, p: Vec3) {
    fx.cleared(p);
    for _ in 0..12 {
        let a = fx.rnd(0.0, TAU);
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let (l, s, c) = (fx.rnd(0.9, 1.7), fx.rnd(0.12, 0.3), fx.rnd(0.22, 0.42));
        let v = out * fx.rnd(0.8, 3.4) + Vec3::Y * fx.rnd(1.5, 4.5);
        fx.emit(Kind::Chunk, p + out * fx.rnd(0.2, 1.4) + Vec3::Y * fx.rnd(0.5, 1.8), v, l, s, s, [c, c * 0.9, c * 0.7], 1.0, -13.0, 0.5);
    }
}

/* ---------- models ---------- */

/// The three nets: over grass, sand and snow.
const TONES: [[u32; 3]; 3] = [[0x2a331a, 0x40401f, 0x1b2212], [0x77654a, 0x93805d, 0x584b34], [0xa9aeb2, 0xc9cdcf, 0x70777a]];

/// A net on poles over the back of a gun `foot` big and `top` high: strips of
/// cloth tied into it by the hundred, hanging lower between the poles, with a
/// gap for the barrel.
fn net(foot: [f32; 3], top: f32, tones: [u32; 3]) -> Mesh {
    let mut m = Mesh::default();
    let (hx, back, front) = (foot[0] + 0.75, foot[1] - 0.7, foot[1] + (foot[2] - foot[1]) * 0.68);
    let high = top.min(3.2) + 0.35;
    let mid = (back + front) * 0.5;
    let poles = [(-hx, back + 0.25), (hx, back + 0.25), (-hx, mid), (hx, mid), (-hx, front), (hx, front), (0.0, back + 0.25)];
    let y_at = |x: f32, z: f32| {
        let near = poles.iter().map(|p| (p.0 - x).hypot(p.1 - z)).fold(f32::MAX, f32::min);
        // Out over the last poles it comes down, but not to the ground.
        let over = (x.abs() - hx).max(back + 0.25 - z).max(z - front).max(0.0);
        high - 0.42 * (1.0 - (-(near * 0.75).powi(2)).exp()) - over * 1.5 - 0.05 * (x * 3.1 + z * 2.3).sin()
    };
    // Off the poles it hangs in rags, and there is a gap for the barrel.
    let torn = |x: f32, z: f32, h: f32| {
        let out = ((x.abs() - hx) / 0.75).max((back - z) / 0.75).max((z - front) / 0.75);
        out > 1.0 || h < 0.7 * out.clamp(0.0, 1.0).powi(2) || z > mid && x.abs() < 0.45
    };
    // The colours come in patches a metre or two wide.
    let blot = |x: f32, z: f32, h: f32| {
        let k = (x * 1.7 + 0.6 * z).sin() + (z * 1.45 - 0.5 * x).cos() + (h - 0.5) * 1.3;
        tones[if k > 0.8 { 1 } else if k > -0.5 { 0 } else { 2 }]
    };
    let dark = |c: u32| (c >> 16) * 5 / 9 << 16 | (c >> 8 & 255) * 5 / 9 << 8 | (c & 255) * 5 / 9;
    // The net itself, dark, with holes in it.
    const CELL: f32 = 0.27;
    let (nx, nz) = (((hx + 0.75) * 2.0 / CELL) as i32, ((front - back + 1.5) / CELL) as i32);
    let knot = |i: i32, j: i32| {
        let h = |k: u32| hash((i * 131 + j * 7) as u32, k) - 0.5;
        let (x, z) = (-hx - 0.75 + (i as f32 + 0.6 * h(1)) * CELL, back - 0.75 + (j as f32 + 0.6 * h(2)) * CELL);
        Vec3::new(x, y_at(x, z) + 0.07 * h(3), z)
    };
    for i in 0..nx {
        for j in 0..nz {
            let h = |k: u32| hash((i * 57 + j * 113) as u32, k + 20);
            let c = knot(i, j);
            if h(1) < 0.2 || torn(c.x, c.z, h(2)) {
                continue;
            }
            m.quad2(c, knot(i, j + 1), knot(i + 1, j + 1), knot(i + 1, j), dark(blot(c.x, c.z, h(3))), 250);
        }
    }
    // Strips of cloth tied into it, every way round.
    for k in 0..(nx * nz) as u32 * 2 {
        let h = |i: u32| hash(k * 5 + 3, i + 40);
        let (x, z) = ((h(1) * 2.0 - 1.0) * (hx + 0.75), back - 0.75 + h(2) * (front - back + 1.5));
        if torn(x, z, h(3)) {
            continue;
        }
        let at = Vec3::new(x, y_at(x, z) + 0.03 + 0.05 * h(4), z);
        let (sin, cos) = (h(5) * TAU).sin_cos();
        let u = Vec3::new(cos, 0.7 * (h(6) - 0.5), sin) * (0.1 + 0.13 * h(7));
        let w = Vec3::new(-sin, 0.7 * (h(8) - 0.5), cos) * (0.03 + 0.05 * h(9));
        m.quad2(at - u, at - u * 0.2 + w, at + u, at + u * 0.1 - w * 1.2, blot(x, z, h(10)), 250);
    }
    for (x, z) in poles {
        m.cube(Vec3::new(x, high * 0.5 - 0.1, z), Vec3::new(0.09, high, 0.09), 0.0, 0.0, 0x33261a, 230, 0);
    }
    m
}

/// The bank round a gun `foot` big: loose earth, steep inside and gentle
/// outside, lower at its two ends behind the gun. Tinted like the ground.
fn berm(foot: [f32; 3]) -> Mesh {
    let mut m = Mesh::default();
    let (hx, back, front) = (foot[0] + 0.75, foot[1], foot[2] + 0.7);
    // Up one side, round the front in a bow, down the other.
    let round = hx * 0.95;
    let (side, bow) = (front - round - back, std::f32::consts::PI * round);
    let whole = side * 2.0 + bow;
    let path = |s: f32| -> (Vec2, Vec2) {
        if s < side {
            (Vec2::new(-hx, back + s), Vec2::NEG_X)
        } else if s < side + bow {
            let a = (s - side) / bow * std::f32::consts::PI;
            let o = Vec2::new(-a.cos(), a.sin());
            (Vec2::new(0.0, front - round) + o * Vec2::new(hx, round), o)
        } else {
            (Vec2::new(hx, front - round - (s - side - bow)), Vec2::X)
        }
    };
    const ROWS: [(f32, f32); 8] = [(-0.35, -0.16), (0.02, 0.4), (0.3, 0.86), (0.62, 1.0), (1.02, 0.86), (1.55, 0.5), (2.15, 0.18), (2.9, -0.16)];
    let n = (whole / 0.42).ceil() as usize;
    let grid: Vec<Vec<Vec3>> = (0..=n)
        .map(|i| {
            let s = whole * i as f32 / n as f32;
            let (c, o) = path(s);
            let end = smooth(-0.1, 1.9, s.min(whole - s));
            ROWS.iter()
                .enumerate()
                .map(|(j, (d, h))| {
                    let lump = |k: u32| hash((i * 17 + j) as u32, k) - 0.5;
                    let wave = 0.13 * (s * 1.3).sin() + 0.09 * (s * 3.1 + j as f32).sin();
                    let q = c + o * (d + 0.16 * lump(1) + if j > 4 { 0.35 * (s * 0.9 + 1.0).sin() } else { 0.0 });
                    let y = if *h < 0.0 { *h } else { (h * (0.95 + wave) + 0.1 * lump(2)) * end - 0.12 * (1.0 - end) };
                    Vec3::new(q.x, y, q.y)
                })
                .collect()
        })
        .collect();
    let first = m.v.len() as u32;
    for i in 0..=n {
        for j in 0..ROWS.len() {
            let along = grid[(i + 1).min(n)][j] - grid[i.saturating_sub(1)][j];
            let across = grid[i][(j + 1).min(ROWS.len() - 1)] - grid[i][j.saturating_sub(1)];
            let up = along.cross(across);
            let up = if up.y < 0.0 { -up } else { up };
            let c = 0x86 + (hash((i * 31 + j) as u32, 5) * 34.0) as u32;
            m.vert(grid[i][j], up, c << 16 | c << 8 | c, 255, 0);
        }
    }
    let row = ROWS.len() as u32;
    for i in 0..n as u32 {
        for j in 0..row - 1 {
            let a = first + i * row + j;
            m.face([a, a + row + 1, a + row, a, a + 1, a + row + 1]);
        }
    }
    m
}

/// A length of hose, one unit along z, and the basket at its end.
fn hose() -> Mesh {
    let mut m = Mesh::default();
    m.strand(Vec3::Z * -0.5, Vec3::Z * 0.5, 0.045, 0x17181a);
    m
}

fn drogue() -> Mesh {
    let mut m = Mesh::default();
    let at = |k: usize, r: f32, z: f32| {
        let (s, c) = (k as f32 / 10.0 * TAU).sin_cos();
        Vec3::new(c * r, s * r, z)
    };
    for k in 0..10 {
        m.quad2(at(k, 0.06, -0.1), at(k + 1, 0.06, -0.1), at(k + 1, 0.2, 0.26), at(k, 0.2, 0.26), if k % 2 == 0 { 0x3a3d40 } else { 0x25272a }, 200);
        m.quad2(at(k, 0.2, 0.26), at(k + 1, 0.2, 0.26), at(k + 1, 0.23, 0.36), at(k, 0.23, 0.36), 0xc9c4b2, 230);
    }
    m
}

pub fn add_models(out: &mut Models) {
    hose().into_model(out, HOSE);
    drogue().into_model(out, DROGUE);
    // For every gun that can dig in, its own.
    let guns: Vec<_> = out.by_id.iter().filter(|(id, _)| id.strip_prefix("u:k_").is_some()).map(|(id, i)| (id[2..].to_owned(), out.list[*i].foot, out.list[*i].top)).collect();
    for (id, foot, top) in guns {
        if !cat::cat().unit(&id).is_some_and(|d| d["tags"].as_array().is_some_and(|t| t.iter().any(|t| t == DIGS_IN))) {
            continue;
        }
        berm(foot).into_model(out, &format!("{BERM}{id}"));
        for (k, tones) in TONES.into_iter().enumerate() {
            net(foot, top, tones).into_model(out, &format!("{NET}{k}:{id}"));
        }
    }
}
