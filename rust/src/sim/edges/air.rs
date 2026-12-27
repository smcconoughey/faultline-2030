//! Voss's Tanker, Chen's Wing Swarm, Sandhu's Cab Rank and Bekov, whose
//! whole army jumps.

use super::*;
use crate::sim::ai::{BotMemory, Stance};
use crate::sim::abilities::unit_def;
use crate::sim::aircraft::is_jet;
use crate::sim::powers::{general_mod, hypot};

const TPS: u64 = TICKS_PER_SECOND as u64;

/// How often the jets on call look round.
const LOOK: u64 = 15;
/// Side of the squares her troops are counted in; a group is three by three.
const SQUARE: i32 = 24_000;
/// So long the jets stay over troops that have stopped.
const PATIENCE: u64 = 12 * TPS;

/// What `Edge::n` says about an aircraft: its player took it off the rank, it
/// flies behind a tanker, it stays with one until it is needed.
const OFF: u32 = 1;
const BEHIND: u32 = 2;
const STATION: u32 = 3;
/// Places at a tanker: on the boom, on the hoses. How far behind it, and to
/// the side.
const BOOM: f64 = 9_500.0;
const HOSE: (f64, f64) = (10_000.0, 5_200.0);
/// A full load of ammunition takes so many ticks, and so much of its health
/// (percent) comes back every half second.
const LOAD: u32 = 100;
const MEND: i32 = 6;
/// How often the attack drones look for a target, how long they fly and how
/// many pairs of a helicopter's are in the air at once.
const SWARM: u64 = 6;
const BATTERY: u64 = 20 * TPS;
const PAIRS: u64 = 2;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct State {
    /// Per player of the Cab Rank: the troops that move or fight.
    #[serde(default)]
    pub calls: BTreeMap<usize, Vec<Call>>,
    #[serde(default)]
    pub tankers: Vec<Tanker>,
    /// Tanker and aircraft, wherever fuel and ammunition flow right now.
    #[serde(default)]
    pub serving: Vec<(EntityId, EntityId)>,
    /// Who has just come down, for the bot that sent for them.
    #[serde(default)]
    pub landed: BTreeMap<usize, Vec<EntityId>>,
    /// Chen's attack drones and the helicopter each came from.
    #[serde(default)]
    pub swarm: BTreeMap<EntityId, EntityId>,
}

/// A KC-46 of Voss's.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Tanker {
    pub id: EntityId,
    pub owner: usize,
    /// Where it comes in and leaves again.
    pub edge: (i32, i32),
    pub r: i32,
    pub secs: u32,
    /// It leaves at this tick; 0 while it is on its way in.
    pub until: u64,
    /// Aircraft behind it: on the boom, on the left and the right hose, and
    /// the ones that wait.
    pub line: Vec<Option<EntityId>>,
}

/// Ground troops on the move or in a fight, for the jets to circle over.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Call {
    pub at: (i32, i32),
    /// The farthest of them.
    pub r: i32,
    /// What they are worth, more in a fight.
    pub weight: i64,
}

/// Health left, percent.
fn health(e: &Entity) -> i64 {
    i64::from(e.hp) * 100 / i64::from(e.spec.hp.max(1))
}

/// Told by its player to do something: the jet leaves the rank until it is
/// back on its pad.
pub(in crate::sim) fn told(e: &mut Entity, tick: u64) {
    if e.spec.class != UnitClass::Aircraft {
        return;
    }
    if let Some(s) = e.tac.edge.as_mut() {
        s.on = false;
        s.target = None;
        if s.n != OFF {
            s.n = 0;
            s.ready = tick + 10 * TPS;
        }
    }
}

/// Behind a tanker, which sees to its flying.
pub(in crate::sim) fn behind(e: &Entity) -> bool {
    e.tac.edge.as_ref().is_some_and(|s| s.on && s.n == BEHIND)
}

/// Loaded and circling with a tanker, ready to go: as good as on its pad.
pub(in crate::sim) fn on_station(e: &Entity) -> bool {
    airborne(e) && matches!(e.order, Order::AttackMove { .. }) && e.tac.edge.as_ref().is_some_and(|s| !s.on && s.n == STATION)
}

impl Game {
    pub(super) fn edges_air(&mut self) {
        self.quick_turnaround();
        self.fly_tankers();
        for owner in 0..self.players.len() {
            if (self.tick + owner as u64 * 4) % LOOK != 0 || self.players[owner].defeated {
                continue;
            }
            if let Some(e) = self.edge_is(owner, "cabrank") {
                self.fly_cab_rank(owner, (e["r"].as_f64().unwrap_or(40.0) * 1000.0) as i32);
            }
        }
        if self.tick % SWARM == 0 {
            self.fly_swarm();
        }
    }

    /// `mods.rearm`: ground crews faster than others (`aircraft::service`
    /// does the usual step).
    fn quick_turnaround(&mut self) {
        let tick = self.tick;
        let quick: Vec<Option<&str>> = self
            .players
            .iter()
            .map(|p| Some(p.general.as_str()).filter(|g| crate::data::GameCatalog::embedded().general(g).is_some_and(|g| g["mods"]["rearm"].is_object())))
            .collect();
        if quick.iter().all(Option::is_none) {
            return;
        }
        for e in self.entities.values_mut().filter(|e| e.parked && e.ammo < e.max_ammo) {
            let (Some(g), Some(d)) = (quick[e.owner], unit_def(e)) else { continue };
            let more = (100.0 / general_mod(g, "rearm", d, None).max(0.1)) as u64 - 100;
            e.rearm += ((tick + 1) * more / 100 - tick * more / 100) as u16;
        }
    }

    fn fly_cab_rank(&mut self, owner: usize, r: i32) {
        let tick = self.tick;
        let team = self.players[owner].team;
        let jets: Vec<EntityId> = self.entities.values().filter(|e| e.owner == owner && e.hp > 0 && is_jet(e)).map(|e| e.id).collect();
        if jets.is_empty() {
            self.edges.air.calls.remove(&owner);
            return;
        }
        let mut fought = BTreeSet::new();
        let calls = self.troops_out(owner, &mut fought);
        // What is worth a missile around each of them.
        let prey: Vec<Vec<(i64, EntityId)>> = calls
            .iter()
            .map(|c| {
                let near = i64::from(r + c.r / 2);
                self.entities
                    .values()
                    .filter(|t| t.hp > 0 && t.inside.is_none() && self.players[t.owner].team != team)
                    .filter_map(|t| {
                        let theirs = fought.contains(&t.id);
                        let d = hypot(i64::from(t.x - c.at.0), i64::from(t.z - c.at.1));
                        if d > near + if theirs { 20_000 } else { 0 } || !theirs && t.spec.damage <= 0 || !self.sees(team, t) || unit_def(t).is_some_and(|d| json_truthy(&d["obst"])) {
                            return None;
                        }
                        let worth = i64::from(t.spec.cost.clamp(50, 2500));
                        Some((worth * if theirs { 3 } else { 2 } * if t.spec.aa { 3 } else { 2 }, t.id))
                    })
                    .collect()
            })
            .collect();
        let mut over = vec![0_i64; calls.len()];
        let mut aimed: BTreeMap<EntityId, i64> = BTreeMap::new();
        for e in jets.iter().map(|id| &self.entities[id]) {
            if let Order::Attack { target } = e.order {
                *aimed.entry(target).or_default() += 1;
            }
        }
        let best = |over: &[i64]| (0..calls.len()).max_by_key(|&i| (calls[i].weight / (1 + over[i]), std::cmp::Reverse(i)));
        // One at a time off each field, so that they come in a row.
        let mut rolling = BTreeSet::new();
        for id in jets {
            let e = &self.entities[&id];
            let s = e.tac.edge.as_deref().cloned().unwrap_or_default();
            let off = s.n == OFF || e.tac.lock;
            if e.parked {
                let fit = e.order == Order::Idle && e.ammo > 0 && e.ammo >= e.max_ammo && health(e) >= 80 && e.emp_ticks == 0;
                let go = best(&over).filter(|_| fit && !off && e.home.is_some_and(|h| rolling.insert(h.0)));
                let e = self.entities.get_mut(&id).expect("listed");
                if let Some(i) = go {
                    over[i] += 1;
                    let (x, z) = calls[i].at;
                    e.order = Order::Move { x, z };
                    e.resume = None;
                    *share(e) = Edge { on: true, until: tick + PATIENCE, at: Some((x, z)), ..s };
                } else if s.on {
                    share(e).on = false;
                }
                continue;
            }
            if !s.on {
                continue;
            }
            // Off the rank: switched off, locked, empty or hurt.
            if off || e.ammo == 0 || health(e) < 45 {
                let e = self.entities.get_mut(&id).expect("listed");
                (e.order, e.resume, e.leash) = (Order::Idle, None, None);
                (share(e).on, share(e).target) = (false, None);
                continue;
            }
            // The troops it was with, or else whoever needs one most.
            let was = s.at.unwrap_or((e.x, e.z));
            let off_by = |i: usize| hypot(i64::from(calls[i].at.0 - was.0), i64::from(calls[i].at.1 - was.1));
            let same = (0..calls.len()).filter(|&i| off_by(i) < 45_000).min_by_key(|&i| (off_by(i), i));
            let i = same.filter(|_| s.until > tick).or_else(|| best(&over));
            if i.is_none() && s.until <= tick {
                let e = self.entities.get_mut(&id).expect("listed");
                (e.order, e.resume, e.leash) = (Order::Idle, None, None);
                (share(e).on, share(e).target) = (false, None);
                continue;
            }
            if let Some(i) = i {
                over[i] += 1;
            }
            let at = i.map_or(was, |i| calls[i].at);
            let busy = matches!(e.order, Order::Attack { target } if self.entities.get(&target).is_some_and(|t| t.hp > 0));
            let target = i.filter(|_| !busy).and_then(|i| {
                prey[i]
                    .iter()
                    .filter(|p| self.entities.get(&p.1).is_some_and(|t| e.spec.can_hit(t)))
                    .max_by_key(|p| (p.0 / (1 + aimed.get(&p.1).copied().unwrap_or(0)), std::cmp::Reverse(p.1)))
                    .map(|p| p.1)
            });
            let circle = Order::Move { x: at.0, z: at.1 };
            let e = self.entities.get_mut(&id).expect("listed");
            if let Some(target) = target {
                *aimed.entry(target).or_default() += 1;
                e.order = Order::Attack { target };
                e.tac.on_move = false;
                share(e).target = Some(target);
            } else if !busy {
                e.order = circle.clone();
                e.resume = None;
                e.leash = None;
                share(e).target = None;
            }
            if matches!(e.order, Order::Attack { .. }) {
                // Not after somebody who runs.
                e.resume = Some(circle);
                e.leash = Some((at.0, at.1, r + 50_000));
            }
            // Never done circling (`aircraft::jet` counts it).
            e.loiter = 1;
            let s = share(e);
            s.at = Some(at);
            if i.is_some() {
                s.until = tick + PATIENCE;
            }
        }
        self.edges.air.calls.insert(owner, calls);
    }

    /// Her troops that move or fight, by group, the ones that matter most
    /// first; `fought` gets whatever they shoot at.
    fn troops_out(&self, owner: usize, fought: &mut BTreeSet<EntityId>) -> Vec<Call> {
        let tick = self.tick;
        // Square: worth, heads, fighting.
        let mut squares: BTreeMap<(i32, i32), (i64, u32, bool)> = BTreeMap::new();
        let mut out: Vec<(i32, i32, i64)> = Vec::new();
        let square = |x: i32, z: i32| (x.div_euclid(SQUARE), z.div_euclid(SQUARE));
        for e in self.entities.values() {
            if e.owner != owner || e.kind != EntityKind::Unit || e.hp <= 0 || e.spec.damage <= 0 || e.spec.class == UnitClass::Aircraft || e.inside.is_some() || e.tac.raid {
                continue;
            }
            let fights = matches!(e.order, Order::Attack { .. }) || e.fired_at.is_some_and(|t| tick < t + 3 * TPS) || abilities::under_fire(e, tick);
            if let Order::Attack { target } = e.order {
                fought.insert(target);
            }
            if !fights && matches!(e.order, Order::Idle) {
                continue;
            }
            let worth = i64::from(e.spec.cost.max(50)) * if fights { 3 } else { 1 };
            let s = squares.entry(square(e.x, e.z)).or_default();
            *s = (s.0 + worth, s.1 + 1, s.2 || fights);
            out.push((e.x, e.z, worth));
        }
        let mut calls = Vec::new();
        while calls.len() < 4 {
            let sum = |&(cx, cz): &(i32, i32)| {
                (-1..=1).flat_map(|i| (-1..=1).map(move |j| (cx + i, cz + j))).filter_map(|c| squares.get(&c)).fold((0, 0, false), |a, s| (a.0 + s.0, a.1 + s.1, a.2 || s.2))
            };
            // One man on an errand is no reason to scramble.
            let Some((weight, c)) = squares.keys().map(|c| (sum(c), *c)).filter(|(s, _)| s.2 || s.1 >= 3).map(|(s, c)| (s.0, c)).max() else { break };
            let near = |p: (i32, i32)| (p.0 - c.0).abs() <= 1 && (p.1 - c.1).abs() <= 1;
            let (theirs, rest): (Vec<_>, Vec<_>) = out.into_iter().partition(|p| near(square(p.0, p.1)));
            out = rest;
            squares.retain(|k, _| !near(*k));
            let all: i64 = theirs.iter().map(|p| p.2).sum::<i64>().max(1);
            let mid = |f: fn(&(i32, i32, i64)) -> i32| (theirs.iter().map(|p| i64::from(f(p)) * p.2).sum::<i64>() / all) as i32;
            let at = (mid(|p| p.0), mid(|p| p.1));
            let r = theirs.iter().map(|p| hypot(i64::from(p.0 - at.0), i64::from(p.1 - at.1)) as i32).max().unwrap_or(0);
            calls.push(Call { at, r, weight });
        }
        calls
    }

    /// Jets on call or not.
    pub(super) fn cab_rank(&mut self, _owner: usize, ids: &[EntityId], on: bool) -> Result<(), GameError> {
        let mut any = false;
        for id in ids {
            if let Some(e) = self.entities.get_mut(id).filter(|e| is_jet(e)) {
                share(e).n = if on { 0 } else { OFF };
                any = true;
            }
        }
        if any { Ok(()) } else { Err(GameError::InvalidCommand) }
    }

    pub(super) fn cab_button(&self, owner: usize, ids: &[EntityId]) -> Option<Button> {
        let jets: Vec<&Entity> = ids.iter().filter_map(|id| self.entities.get(id)).filter(|e| e.owner == owner && is_jet(e)).collect();
        let on = jets.iter().all(|e| e.tac.edge.as_ref().is_none_or(|s| s.n != OFF));
        (!jets.is_empty()).then(|| Button { ids: jets.iter().map(|e| e.id).collect(), state: if on { "On" } else { "Off" }.into(), on, why: "", aim: false })
    }

    /// Voss's power: a tanker comes in from the edge of the map and circles at
    /// (x, z) for `secs`.
    pub(in crate::sim) fn call_tanker(&mut self, owner: usize, at: (i32, i32), r: i32, secs: u32) -> Result<(), GameError> {
        let edge = self.raid_edge(owner, at, &[]);
        let id = self.raider(owner, "c_tanker", edge).ok_or(GameError::PowerUnavailable)?;
        self.entities.get_mut(&id).expect("just made").order = Order::Move { x: at.0, z: at.1 };
        self.edges.air.tankers.push(Tanker { id, owner, edge, r, secs, until: 0, line: vec![None; 3] });
        Ok(())
    }

    /// Where a bot wants it: short of what its planes attack, out of reach of
    /// the air defense it knows of.
    pub(in crate::sim) fn tanker_spot(&self, owner: usize, target: Option<(f64, f64)>, base: (f64, f64)) -> Option<(f64, f64)> {
        let m = |v: i32| f64::from(v) / 1000.0;
        let mut out: Vec<(f64, f64)> = Vec::new();
        for e in self.entities.values().filter(|e| e.owner == owner && e.hp > 0 && airborne(e) && e.spec.damage > 0) {
            if let Order::Attack { target } = e.order {
                out.extend(self.entities.get(&target).map(|t| (m(t.x), m(t.z))));
            }
        }
        if out.len() < 2 {
            return None;
        }
        let n = out.len() as f64;
        let at = target.unwrap_or((out.iter().map(|p| p.0).sum::<f64>() / n, out.iter().map(|p| p.1).sum::<f64>() / n));
        let (dx, dz) = (base.0 - at.0, base.1 - at.1);
        let far = (dx * dx + dz * dz).sqrt();
        if far < 70.0 {
            return None;
        }
        let flak = self.known_flak(self.players[owner].team);
        [32.0, 45.0, 60.0, 75.0].into_iter().filter(|k| *k < far).map(|k| (at.0 + dx / far * k, at.1 + dz / far * k)).find(|p| {
            // It circles some 30 m wide.
            flak.iter().all(|(f, r, _)| hypot(i64::from(f.0) - (p.0 * 1000.0) as i64, i64::from(f.1) - (p.1 * 1000.0) as i64) as f64 / 1000.0 > r + 30.0)
        })
    }

    fn fly_tankers(&mut self) {
        self.edges.air.serving.clear();
        if self.edges.air.tankers.is_empty() {
            return;
        }
        let mut tankers = std::mem::take(&mut self.edges.air.tankers);
        tankers.retain_mut(|t| self.fly_tanker(t));
        self.edges.air.tankers = tankers;
    }

    /// One tick; false when it is shot down or gone.
    fn fly_tanker(&mut self, t: &mut Tanker) -> bool {
        let tick = self.tick;
        let Some(e) = self.entities.get(&t.id).filter(|e| e.hp > 0) else {
            self.cast_off(t, None);
            return false;
        };
        let here = (e.x, e.z);
        let gap = |a: (i32, i32), b: (i32, i32)| hypot(i64::from(a.0 - b.0), i64::from(a.1 - b.1));
        if t.until == 0 {
            let there = match e.order {
                Order::Move { x, z } => gap(here, (x, z)) < 25_000,
                _ => true,
            };
            if there {
                t.until = tick + u64::from(t.secs) * TPS;
                let e = self.entities.get_mut(&t.id).expect("here");
                if let Order::Move { x, z } = e.order {
                    (e.order, e.orbit) = (Order::Idle, Some((x, z)));
                }
            }
        } else if tick >= t.until {
            self.cast_off(t, None);
            let home = Order::Move { x: t.edge.0, z: t.edge.1 };
            if gap(here, t.edge) < 6000 {
                self.off_map(t.id);
                return false;
            }
            let e = self.entities.get_mut(&t.id).expect("here");
            if e.order != home {
                (e.order, e.resume) = (home, None);
            }
            return true;
        }
        let centre = self.entities[&t.id].orbit.unwrap_or(here);
        self.line_up(t, centre);
        self.fill_up(t, centre);
        true
    }

    /// Who comes to the tanker: whoever is out of ammunition or badly hurt and
    /// has a shorter way here than home, and whoever has nothing to do and
    /// could use it. The rest stays with it instead of flying home.
    fn line_up(&mut self, t: &mut Tanker, centre: (i32, i32)) {
        let tick = self.tick;
        let reach = i64::from(t.r);
        let mut come = Vec::new();
        let mut stay = Vec::new();
        let mut home = Vec::new();
        for e in self.entities.values() {
            if e.owner != t.owner || e.id == t.id || e.hp <= 0 || !airborne(e) || e.tac.raid || behind(e) || e.spec.damage_kind == DamageKind::Kamikaze {
                continue;
            }
            if e.tac.lock {
                if on_station(e) {
                    home.push(e.id);
                }
                continue;
            }
            let s = e.tac.edge.as_deref();
            if s.is_some_and(|s| s.ready > tick) || unit_def(e).is_none_or(|d| json_truthy(&d["auto"])) {
                continue;
            }
            let jet = is_jet(e);
            let empty = jet && e.ammo == 0;
            let could = jet && e.ammo < e.max_ammo || health(e) < 90;
            let d = hypot(i64::from(e.x - centre.0), i64::from(e.z - centre.1));
            let field = e.home.and_then(|h| self.entities.get(&h.0)).map(|b| hypot(i64::from(e.x - b.x), i64::from(e.z - b.z)));
            let nearer = d < reach || jet && d < field.unwrap_or(i64::MAX);
            let free = matches!(e.order, Order::Idle) || on_station(e);
            if nearer && (empty || health(e) < 45 || free && could) {
                come.push((!empty, d, e.id));
            } else if nearer && jet && free && e.mission.is_none() {
                stay.push(e.id);
            }
        }
        come.sort_unstable();
        for (_, _, id) in come {
            let jet = is_jet(&self.entities[&id]);
            let seat = (0..t.line.len()).find(|&i| t.line[i].is_none() && (jet || i > 0));
            match seat {
                Some(i) => t.line[i] = Some(id),
                None if t.line.len() < 12 => t.line.push(Some(id)),
                None => continue,
            }
            let aim = match self.entities[&id].order {
                Order::Attack { target } => self.entities.get(&target).map(|t| (t.x, t.z)),
                _ => None,
            };
            let e = self.entities.get_mut(&id).expect("listed");
            let at = aim.or(Some((e.x, e.z)));
            (e.egress, e.tac.seat) = (None, None);
            *share(e) = Edge { on: true, n: BEHIND, target: Some(t.id), at, ..Edge::default() };
        }
        for id in stay {
            let e = self.entities.get_mut(&id).expect("listed");
            e.order = Order::AttackMove { x: centre.0, z: centre.1 };
            e.loiter = 1;
            share(e).n = STATION;
        }
        for id in home {
            let e = self.entities.get_mut(&id).expect("listed");
            (e.order, e.resume, share(e).n) = (Order::Idle, None, 0);
        }
    }

    /// Everybody behind it keeps his place; the first three are filled up.
    fn fill_up(&mut self, t: &mut Tanker, centre: (i32, i32)) {
        let tick = self.tick;
        let tanker = &self.entities[&t.id];
        let (tx, tz, speed) = (f64::from(tanker.x), f64::from(tanker.z), f64::from(tanker.spec.speed_milli));
        let h = (f64::from(tanker.wing.0) / 1000.0, f64::from(tanker.wing.1) / 1000.0);
        let step = speed / TPS as f64;
        for i in 0..t.line.len() {
            let Some(id) = t.line[i] else { continue };
            if self.entities.get(&id).is_some_and(|e| e.tac.lock && behind(e)) {
                self.back_to_work(id, None);
            }
            let Some(e) = self.entities.get_mut(&id).filter(|e| e.hp > 0 && behind(e) && !e.parked) else {
                t.line[i] = None;
                continue;
            };
            let (back, side) = match i {
                0 => (BOOM, 0.0),
                1 => (HOSE.0, HOSE.1),
                2 => (HOSE.0, -HOSE.1),
                _ => (20_000.0 + 5_000.0 * ((i - 3) / 2) as f64, if i % 2 == 0 { -9_000.0 } else { 9_000.0 }),
            };
            // Where the place will be at the end of this tick.
            let (x, z) = (tx + h.0 * (step - back) + h.1 * side, tz + h.1 * (step - back) - h.0 * side);
            let (dx, dz) = (x - f64::from(e.x), z - f64::from(e.z));
            // What is missing when it flies along with the tanker.
            let (mx, mz) = (h.0 * step, h.1 * step);
            let (ex, ez) = (dx - mx, dz - mz);
            let off = (ex * ex + ez * ez).sqrt();
            if off > 30_000.0 {
                aircraft::steer(e, x, z, f64::from(e.spec.speed_milli).max(speed) * 1.3, 2.0);
            } else {
                let k = (off * 0.5).min(900.0) / off.max(1.0);
                let (vx, vz) = (mx + ex * k, mz + ez * k);
                e.x += vx.round() as i32;
                e.z += vz.round() as i32;
                let v = (vx * vx + vz * vz).sqrt().max(1.0);
                let nose = if off < 4_000.0 { h } else { (vx / v, vz / v) };
                aircraft::point(e, nose, 0.12);
            }
            if i > 2 || off > 2_000.0 {
                continue;
            }
            self.edges.air.serving.push((t.id, id));
            if e.ammo < e.max_ammo {
                e.rearm += 1;
                if u32::from(e.rearm) >= LOAD / u32::from(e.max_ammo).max(1) {
                    e.rearm = 0;
                    e.ammo += 1;
                }
            }
            if e.hp < e.spec.hp && tick % 15 == 0 {
                e.hp = (e.hp + (e.spec.hp * MEND / 100).max(1)).min(e.spec.hp);
            }
            if (e.max_ammo == 0 || e.ammo >= e.max_ammo) && e.hp >= e.spec.hp * 97 / 100 {
                self.back_to_work(id, Some(centre));
                t.line[i] = None;
            }
        }
        // The next in line move up.
        for i in 3..t.line.len() {
            let Some(id) = t.line[i] else { continue };
            let jet = self.entities.get(&id).is_some_and(is_jet);
            if let Some(k) = (0..3).find(|&k| t.line[k].is_none() && (jet || k > 0)) {
                t.line[k] = t.line[i].take();
            }
        }
        while t.line.len() > 3 && t.line.last() == Some(&None) {
            t.line.pop();
        }
    }

    fn cast_off(&mut self, t: &mut Tanker, station: Option<(i32, i32)>) {
        for id in std::mem::take(&mut t.line).into_iter().flatten() {
            if self.entities.get(&id).is_some_and(behind) {
                self.back_to_work(id, station);
            }
        }
        t.line = vec![None; 3];
    }

    /// On with what it was at before it was filled up; with nothing left to do
    /// a jet stays with the tanker.
    fn back_to_work(&mut self, id: EntityId, station: Option<(i32, i32)>) {
        let e = &self.entities[&id];
        let jet = is_jet(e);
        let at = e.tac.edge.as_ref().and_then(|s| s.at).unwrap_or((e.x, e.z));
        let gone = matches!(e.order, Order::Attack { target } if self.entities.get(&target).is_none_or(|t| t.hp <= 0));
        let drone = e.mission.is_some();
        let e = self.entities.get_mut(&id).expect("listed");
        let mut n = 0;
        if gone {
            e.order = e.resume.take().unwrap_or(Order::AttackMove { x: at.0, z: at.1 });
        } else if matches!(e.order, Order::Idle) {
            match station {
                Some((x, z)) if jet && !drone => (e.order, n) = (Order::AttackMove { x, z }, STATION),
                None if jet => {}
                _ if !jet => e.order = Order::Move { x: at.0, z: at.1 },
                _ => {}
            }
        }
        e.loiter = 0;
        e.path.clear();
        e.path_target = None;
        if !aircraft::is_fixed_wing(e) {
            e.wing = (0, 0);
        }
        *share(e) = Edge { n, ..Edge::default() };
    }

    /// Seconds in the air for `unit`, if it is one that jumps.
    pub(in crate::sim) fn jumps(&self, owner: usize, unit: &'static serde_json::Value) -> Option<f64> {
        let e = self.edge_is(owner, "jump")?;
        let stays = json_truthy(&unit["fly"]) || unit["armor"] == "heavy" || naval::def_is_naval(unit) || matches!(unit["role"].as_str(), Some("builder" | "hauler"));
        (!stays).then(|| e["secs"].as_f64().unwrap_or(6.0))
    }

    /// Where the next one comes down: a few metres from the rally point.
    pub(in crate::sim) fn landing(&mut self, (x, z): (i32, i32), d: &serde_json::Value) -> (i32, i32) {
        let (dx, dz) = self.random_dir();
        let off = 1500.0 + self.random() * 5500.0;
        self.clear_spot(x + (dx * off) as i32, z + (dz * off) as i32, d["armor"] == "inf")
    }

    pub(in crate::sim) fn touch_down(&mut self, owner: usize, unit: &str, (x, z): (i32, i32)) {
        let Some(spec) = UnitSpec::from_catalog(unit).filter(|_| !self.players[owner].defeated) else { return };
        let mut spec = self.outfit(owner, unit, spec);
        self.doctrine_outfit(owner, unit, &mut spec);
        let (x, z) = self.clear_spot(x, z, spec.class == UnitClass::Infantry);
        let Ok(id) = self.insert_entity(owner, EntityKind::Unit, x, z, spec, Some(unit.to_owned()), None) else { return };
        self.birth_rank(id);
        if self.players[owner].bot.is_some() {
            self.edges.air.landed.entry(owner).or_default().push(id);
        }
    }

    /// Bekov's bot sends everybody new to whoever is out: behind the wave,
    /// behind a raid on a flank, to a site of its own that is under attack. At
    /// home only while nobody is.
    pub(in crate::sim) fn bot_jump(&mut self, owner: usize, a: &mut BotMemory, base: (f64, f64), t: f64) {
        if self.edge_is(owner, "jump").is_none() {
            return;
        }
        let m = |v: i32| f64::from(v) / 1000.0;
        let team = self.players[owner].team;
        let out = |g: &Game, a: &BotMemory, stance: Stance| {
            let men: Vec<(f64, f64, f64)> = a
                .stance
                .iter()
                .filter(|s| *s.1 == stance && !a.follow.contains(s.0))
                .filter_map(|s| g.entities.get(s.0))
                .filter(|e| e.hp > 0 && e.inside.is_none() && !airborne(e))
                .map(|e| (m(e.x), m(e.z), f64::from(e.spec.cost) * f64::from(e.hp) / f64::from(e.spec.hp.max(1))))
                .collect();
            let n = men.len() as f64;
            (men.len() >= 2).then(|| (men.iter().map(|p| p.0).sum::<f64>() / n, men.iter().map(|p| p.1).sum::<f64>() / n, men.iter().map(|p| p.2).sum::<f64>()))
        };
        let gap = |a: (f64, f64), b: (f64, f64)| ((a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1)).sqrt();
        let wave = a.target.and_then(|to| out(self, a, Stance::Attack).map(|w| (w, to, Stance::Attack)));
        let raid = a.raid_at.filter(|_| t < a.raid_until).and_then(|to| out(self, a, Stance::Raid).map(|w| (w, to, Stance::Raid)));
        let groups: Vec<_> = wave.into_iter().chain(raid).collect();
        // Whoever is down goes with the group he was sent to.
        for id in self.edges.air.landed.remove(&owner).unwrap_or_default() {
            let Some(p) = self.entities.get(&id).map(|e| (m(e.x), m(e.z))) else { continue };
            if let Some((_, to, stance)) = groups.iter().find(|g| gap(p, (g.0 .0, g.0 .1)) < 55.0) {
                a.stance.insert(id, *stance);
                if *stance == Stance::Attack {
                    // Or a beaten wave would never notice.
                    a.launch_value += f64::from(self.entities[&id].spec.cost);
                }
                let _ = self.command(owner, Command::AttackMove { ids: vec![id], x: (to.0 * 1000.0) as i32, z: (to.1 * 1000.0) as i32 });
            }
        }
        let calm = t - a.danger_at > 6.0;
        let against = |p: (f64, f64)| {
            self.entities
                .values()
                .filter(|e| self.players[e.owner].team != team && e.hp > 0 && e.spec.damage > 0 && e.inside.is_none() && !civ::is_civ(e) && gap((m(e.x), m(e.z)), p) < 45.0 && self.sees(team, e))
                .map(|e| f64::from(e.spec.cost) * f64::from(e.hp) / f64::from(e.spec.hp.max(1)))
                .sum::<f64>()
        };
        // Against a person only for those who fell.
        let person = |q: Option<usize>| q.is_some_and(|q| self.players[q].bot.is_none());
        let place = groups
            .iter()
            .filter(|_| calm)
            .filter(|(w, _, s)| *s != Stance::Attack || !person(a.foe) || w.2 < a.launch_value * 0.9)
            // Not one by one into a fight that is being lost.
            .filter(|(w, _, _)| against((w.0, w.1)) < w.2 * 1.1)
            .map(|(w, to, _)| {
                let d = gap(*to, (w.0, w.1)).max(1.0);
                (w.0 - (to.0 - w.0) / d * 10.0, w.1 - (to.1 - w.1) / d * 10.0)
            })
            .find(|p| gap(*p, base) > 45.0);
        let place = place.or_else(|| {
            let hot = |o: &&Objective| o.owner == Some(owner) && self.entities.values().any(|e| self.players[e.owner].team != team && e.kind == EntityKind::Unit && e.spec.damage > 0 && distance_sq(e.x, e.z, o.x, o.z) < 34_000i64.pow(2) && self.sees(team, e));
            let site = self.objectives.iter().filter(|_| calm).find(hot)?;
            // On the near side of it.
            let (x, z) = (m(site.x), m(site.z));
            let d = gap((x, z), base).max(1.0);
            (d > 45.0).then(|| (x + (base.0 - x) / d * 12.0, z + (base.1 - z) / d * 12.0))
        });
        let Some((x, z)) = place else {
            // Nobody out there: back to the usual place, which the bot sets itself.
            for e in self.entities.values_mut().filter(|e| e.owner == owner && e.kind == EntityKind::Building) {
                if e.rally.is_some_and(|r| gap((m(r.0), m(r.1)), base) > 60.0) {
                    e.rally = None;
                }
            }
            return;
        };
        let at = self.clear_spot((x * 1000.0) as i32, (z * 1000.0) as i32, false);
        let catalog = crate::data::GameCatalog::embedded();
        let works: Vec<EntityId> = self
            .entities
            .values()
            .filter(|b| b.owner == owner && b.kind == EntityKind::Building)
            .filter(|b| b.production.first().and_then(|p| catalog.unit(&p.unit_id)).is_some_and(|d| self.jumps(owner, d).is_some()))
            .map(|b| b.id)
            .collect();
        for id in works {
            self.entities.get_mut(&id).expect("listed").rally = Some(at);
        }
    }

    /// Chen's helicopters let go of a pair of drones as soon as they fight,
    /// and every few seconds after that.
    fn fly_swarm(&mut self) {
        let tick = self.tick;
        let mut swarm = std::mem::take(&mut self.edges.air.swarm);
        swarm.retain(|id, _| self.entities.get(id).is_some_and(|e| e.hp > 0));
        let mut drops: Vec<(EntityId, EntityId, u64, u64)> = Vec::new();
        for owner in 0..self.players.len() {
            let Some(cfg) = self.edge_is(owner, "wing") else { continue };
            let (n, every) = (cfg["n"].as_u64().unwrap_or(2), (cfg["every"].as_f64().unwrap_or(15.0) * TPS as f64) as u64);
            for e in self.entities.values() {
                if e.owner != owner || e.hp <= 0 || e.catalog_id.as_deref() != cfg["from"].as_str() || !e.fired_at.is_some_and(|t| tick < t + 2 * TPS) {
                    continue;
                }
                let up = swarm.values().filter(|m| **m == e.id).count() as u64;
                if e.tac.edge.as_ref().is_some_and(|s| s.ready > tick) || up + n > n * PAIRS {
                    continue;
                }
                let target = match e.order {
                    Order::Attack { target } if self.entities.get(&target).is_some_and(|t| t.hp > 0) => Some(target),
                    _ => self.drone_prey(owner, (e.x, e.z)),
                };
                drops.extend(target.map(|t| (e.id, t, n, tick + every)));
            }
        }
        for (mother, target, n, ready) in drops {
            let e = self.entities.get_mut(&mother).expect("listed");
            share(e).ready = ready;
            let (owner, x, z, (fx, fz)) = (e.owner, e.x, e.z, (i32::from(e.tac.face.0), i32::from(e.tac.face.1)));
            let Some(unit) = self.edge(owner).and_then(|c| c["unit"].as_str()) else { continue };
            let Some(spec) = UnitSpec::from_catalog(unit) else { continue };
            let spec = self.outfit(owner, unit, spec);
            for i in 0..n as i32 {
                // Off the stub wings, one on either side.
                let side = if i % 2 == 0 { 2 } else { -2 };
                if let Ok(id) = self.insert_entity(owner, EntityKind::Unit, x - fz * side, z + fx * side, spec, Some(unit.to_owned()), None) {
                    let e = self.entities.get_mut(&id).expect("just made");
                    e.order = Order::Attack { target };
                    e.tac.expires = tick + BATTERY;
                    swarm.insert(id, mother);
                }
            }
        }
        for (&id, &mother) in &swarm {
            let e = &self.entities[&id];
            if e.tac.lock || matches!(e.order, Order::Attack { target } if self.entities.get(&target).is_some_and(|t| t.hp > 0)) {
                continue;
            }
            // That one is done for: the next, or back to the helicopter.
            let next = self.drone_prey(e.owner, (e.x, e.z)).map(|target| Order::Attack { target });
            let home = self.entities.get(&mother).map(|m| Order::Move { x: m.x, z: m.z });
            if let Some(order) = next.or(home) {
                self.entities.get_mut(&id).expect("listed").order = order;
            }
        }
        self.edges.air.swarm = swarm;
    }

    /// The nearest enemy a drone at `at` can go for, armed ones first.
    fn drone_prey(&self, owner: usize, at: (i32, i32)) -> Option<EntityId> {
        let team = self.players[owner].team;
        self.entities
            .values()
            .filter(|t| t.hp > 0 && t.inside.is_none() && self.players[t.owner].team != team)
            .map(|t| (hypot(i64::from(t.x - at.0), i64::from(t.z - at.1)) + if t.spec.damage > 0 { 0 } else { 20_000 }, t))
            .filter(|(d, t)| *d < 45_000 && self.sees(team, t) && !civ::is_civ(t) && !unit_def(t).is_some_and(|d| json_truthy(&d["obst"]) || json_truthy(&d["auto"])))
            .min_by_key(|(d, t)| (*d, t.id))
            .map(|(_, t)| t.id)
    }
}
