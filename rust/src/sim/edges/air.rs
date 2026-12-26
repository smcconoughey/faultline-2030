//! Voss's Tanker, Chen's Wing Swarm, Sandhu's Cab Rank and Bekov, whose
//! whole army jumps.

use super::*;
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

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct State {
    /// Per player of the Cab Rank: the troops that move or fight.
    #[serde(default)]
    pub calls: BTreeMap<usize, Vec<Call>>,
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
pub(in crate::sim) fn told(e: &mut Entity) {
    if is_jet(e) {
        if let Some(s) = e.tac.edge.as_mut() {
            s.on = false;
            s.target = None;
        }
    }
}

impl Game {
    pub(super) fn edges_air(&mut self) {
        self.quick_turnaround();
        for owner in 0..self.players.len() {
            if (self.tick + owner as u64 * 4) % LOOK != 0 || self.players[owner].defeated {
                continue;
            }
            if let Some(e) = self.edge_is(owner, "cabrank") {
                self.fly_cab_rank(owner, (e["r"].as_f64().unwrap_or(40.0) * 1000.0) as i32);
            }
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
            let off = s.n == 1;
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
            // Off the rank: switched off, empty or hurt.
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
                share(e).n = u32::from(!on);
                any = true;
            }
        }
        if any { Ok(()) } else { Err(GameError::InvalidCommand) }
    }

    pub(super) fn cab_button(&self, owner: usize, ids: &[EntityId]) -> Option<Button> {
        let jets: Vec<&Entity> = ids.iter().filter_map(|id| self.entities.get(id)).filter(|e| e.owner == owner && is_jet(e)).collect();
        let on = jets.iter().all(|e| e.tac.edge.as_ref().is_none_or(|s| s.n == 0));
        (!jets.is_empty()).then(|| Button { ids: jets.iter().map(|e| e.id).collect(), state: if on { "On" } else { "Off" }.into(), on, why: "", aim: false })
    }
}
