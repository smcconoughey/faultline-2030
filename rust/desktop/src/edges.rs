//! What the generals' own abilities (`sim/edges` in the core) look like on
//! the field: lasers, charging tanks, guns in their pits, burning ground, the
//! tanker's boom and hoses. Nearly all of it is read off the match itself, so
//! it is right after a jump in a replay too.
use crate::assets3d::{models, Model, Models};
use crate::cat;
use crate::digs::{Dig, What};
use crate::fx::{Fx, Kind};
use crate::strikes::{aim, Body, View};
use crate::trenches::{Mesh, BAGROW};
use crate::weather::Cover;
use faultline_core::sim::edges::fires::Pit;
use faultline_core::{Entity, EntityId, EntityKind, GameEvent};
use glam::{Mat4, Vec2, Vec3};
use std::collections::HashMap;
use std::f32::consts::TAU;

const TPS: f32 = faultline_core::TICKS_PER_SECOND as f32;
/// Pits their guns have left: they stay in the ground, the oldest filled in first.
const OLD: usize = 18;

const HOSE: &str = "edge:hose";
const DROGUE: &str = "edge:drogue";
const NETS: [&str; 3] = ["edge:net", "edge:net-sand", "edge:net-snow"];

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

/// A gun's pit: which way it faces, how far it is dug and the net over it.
struct Hole {
    at: (f32, f32),
    yaw: f32,
    half: (f32, f32),
    top: f32,
    dug: f32,
    net: f32,
}

impl Hole {
    fn dig(&self, id: EntityId, stage: u8) -> Dig {
        Dig { id: id | 1 << 30, what: What::Pit { hx: self.half.0, hz: self.half.1, yaw: self.yaw }, stage, at: vec![self.at], front: (0.0, 1.0) }
    }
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
    old: Vec<Dig>,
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

fn model_of(e: &Entity) -> Option<&'static Model> {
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
        self.guns(fx, v, dt, bodies);
        self.tankers(v, dt);
        self.climbs(v);
        self.burrows(fx, v, dt);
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
            for _ in 0..fx.often(dt * (5.0 + 9.0 * pace + 26.0 * rev) * busy) {
                let o = side * fx.rnd(-0.45, 0.45) * m.foot[0];
                let up = Vec3::Y * fx.rnd(1.2, 2.6) * (1.0 + 0.8 * rev) - fwd * fx.rnd(0.8, 2.4);
                let (l, s, c) = (fx.rnd(0.9, 1.7), fx.rnd(1.5, 2.6), fx.rnd(0.1, 0.17));
                fx.smoke(deck + o, up, l, 0.42, s, [c, c * 0.97, c * 0.93], 0.5 + 0.25 * rev, 0.25, 1.1);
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
            if !shown(v, e) {
                // Whoever has seen it dig still knows the place.
                there.push(e.id);
                continue;
            }
            let (Some(m), Some(yaw), Some(edge)) = (model_of(e), (v.facing)(e.id), v.g.edge_is(e.owner, "dugin")) else { continue };
            there.push(e.id);
            let left = s.until.saturating_sub(v.g.tick) as f32 / TPS;
            let h = self.pits.entry(e.id).or_insert_with(|| Hole {
                at: at(e),
                yaw,
                half: (m.foot[0].max(0.9) + 0.35, ((m.foot[2] - m.foot[1]) * 0.5).max(1.2) + 0.3),
                top: m.top.min(3.3),
                dug: 0.0,
                net: 0.0,
            });
            let (dug, net) = match s.pit {
                Pit::Digging => (1.0 - left / (cat::n(edge, "secs") as f32).max(0.1), 0.0),
                Pit::Dug => (1.0, 1.0),
                _ => (1.0, 0.0),
            };
            h.dug = dug.clamp(0.05, 1.0);
            h.net += (net - h.net).clamp(-dt * 1.6, dt * 1.1);
            let (sin, cos) = h.yaw.sin_cos();
            let spot = |x: f32, z: f32| {
                let q = Vec2::new(h.at.0 + x * cos + z * sin, h.at.1 - x * sin + z * cos);
                Vec3::new(q.x, (v.ground)(q.x, q.y), q.y)
            };
            if s.pit != Pit::Dug {
                for (x, z) in [(h.half.0 + 0.9, 0.2), (-h.half.0 - 0.9, -0.3), (0.3, h.half.1 + 0.9)] {
                    fx.dozing(spot(x, z), dt * 0.8);
                }
            }
            let base = |p: Vec3, turn: f32| Mat4::from_translation(p) * Mat4::from_rotation_y(h.yaw + turn);
            let body = |model: &str, base: Mat4| Body { model: model.to_owned(), base, owner: usize::MAX, pose: 0.0 };
            let bags = smooth(0.55, 1.0, h.dug);
            if bags > 0.05 {
                let hard = fx.world.as_ref().is_some_and(|w| crate::dressing::paved(w, h.at.0, h.at.1));
                let y = Vec3::Y * if hard { 0.0 } else { 0.5 };
                for (x, z, turn) in [(0.0, h.half.1 + 1.25, 0.0), (h.half.0 + 0.35, h.half.1 + 0.75, 0.62), (-h.half.0 - 0.35, h.half.1 + 0.75, -0.62)] {
                    bodies.push(body(BAGROW, base(spot(x, z) + y, turn) * Mat4::from_scale(Vec3::new(1.0, bags, 1.15))));
                }
            }
            if h.net > 0.02 {
                let id = match fx.cover {
                    Some((Cover::Snow, _)) => NETS[2],
                    Some((Cover::Sand | Cover::Ash, _)) => NETS[1],
                    _ => NETS[0],
                };
                let size = Vec3::new(h.half.0 + 0.55, (h.top + 0.45) * (0.12 + 0.88 * smooth(0.0, 1.0, h.net)), h.half.1 * 0.92 + 0.3);
                bodies.push(body(id, base(spot(0.0, 0.0), 0.0) * Mat4::from_scale(size)));
            }
        }
        // The pit stays when the gun has gone.
        let old = &mut self.old;
        self.pits.retain(|id, h| {
            let stays = there.contains(id);
            if !stays && h.dug > 0.4 {
                old.retain(|d| d.id != (id | 1 << 30));
                old.push(h.dig(*id, 2));
            }
            stays
        });
        if self.old.len() > OLD {
            self.old.remove(0);
        }
    }

    /// Earth thrown up round the guns, for the ground to be painted with.
    pub fn digs(&self) -> impl Iterator<Item = Dig> + '_ {
        let mut now: Vec<Dig> = self.pits.iter().map(|(id, h)| h.dig(*id, (h.dug * 4.0).ceil().clamp(1.0, 4.0) as u8)).collect();
        now.sort_by_key(|d| d.id);
        now.extend(self.shafts.iter().map(|s| s.0.clone()));
        self.old.iter().filter(|o| !self.pits.contains_key(&(o.id & !(1 << 30)))).cloned().collect::<Vec<_>>().into_iter().chain(now)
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
            for k in 0..2 {
                let to = if rig.line[k + 1].is_some() { 1.0 } else { 0.55 * rig.turn };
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
                fx.dozing(p + Vec3::new(a.cos(), 0.0, a.sin()) * r, dt * 0.45);
            }
        }
        for (d, due) in was {
            let at = d.at[0];
            let near = |id: &EntityId| v.g.entities.get(id).map(self::at).is_some_and(|q| (q.0 - at.0).hypot(q.1 - at.1) < 8.0);
            if v.g.tick >= due && v.g.tick < due + 60 && !self.shafts.iter().any(|s| s.0.id == d.id) && state.holes.iter().any(near) {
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

/// A net on four poles, two units long and wide and one high, over the back
/// of a gun: open in front, frayed all round.
fn net(tones: [u32; 3]) -> Mesh {
    let mut m = Mesh::default();
    const NX: usize = 18;
    const NZ: usize = 14;
    let poles = [(-0.86f32, -0.95f32), (0.86, -0.95), (-0.9, 0.22), (0.9, 0.22), (0.0, -0.32)];
    let at = |i: usize, j: usize| {
        let (u, w) = (i as f32 / NX as f32 * 2.0 - 1.0, j as f32 / NZ as f32 * 2.0 - 1.0);
        // Its edge wanders.
        let (x, z) = (u * (1.2 + 0.07 * (w * 5.3).sin()), -0.38 + w * (0.86 + 0.06 * (u * 4.1 + 1.0).sin()));
        let near = poles.iter().map(|p| (p.0 - x).hypot(p.1 - z)).fold(f32::MAX, f32::min);
        let hang = 0.2 * (1.0 - (-(near * 2.3).powi(2)).exp());
        // Down to the ground at the sides and behind, propped up in front.
        let side = ((x.abs() - 0.86) / 0.36).max((-0.95 - z) / 0.3).clamp(0.0, 1.0);
        let y = (0.98 - hang) * (1.0 - side * side * 0.9) + 0.02 * (x * 9.0 + z * 7.0).sin();
        Vec3::new(x, y.max(0.03), z)
    };
    for i in 0..NX {
        for j in 0..NZ {
            let h = |k: u32| hash((i * 31 + j * 7) as u32, k);
            let rim = i == 0 || j == 0 || i == NX - 1 || j == NZ - 1;
            if h(1) < if rim { 0.45 } else { 0.1 } {
                continue;
            }
            // Patches of a colour several meshes wide.
            let blot = (i as f32 * 0.62).sin() + (j as f32 * 0.71 + i as f32 * 0.23).cos() + h(2) * 0.9;
            let col = tones[if blot > 1.1 { 0 } else if blot > 0.1 { 1 } else { 2 }];
            m.quad2(at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j), col, 250);
        }
    }
    for (x, z) in &poles[..4] {
        m.cube(Vec3::new(*x, 0.5, *z), Vec3::new(0.045, 1.0, 0.045), 0.0, 0.0, 0x2e2014, 230, 0);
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
    net([0x262d17, 0x3a361e, 0x1a2112]).into_model(out, NETS[0]);
    net([0x7d6a48, 0x9a8560, 0x5f5136]).into_model(out, NETS[1]);
    net([0xb9bec2, 0xd4d8da, 0x7e8488]).into_model(out, NETS[2]);
}
