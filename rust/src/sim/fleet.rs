//! Robotic forces: a general who brings their own roster (`forces` in the
//! catalog, `autonomous.json`) and the network that runs it.
//!
//! - Strike plan (`fleet` order): once a second the network looks over what
//!   the side has seen, picks fights it should win, sends the few units each
//!   one needs, forms them up out of range, goes in together and pulls out
//!   when the fight turns. Raids on its own buildings come first.
//! - Units the player moved by hand still answer a raid close by, then go
//!   back to where they were left. Interceptor trucks spread over the base.
//! - Ships are planned the same way as a second group: they only go for what
//!   their weapons reach from the water, and wait at the dock.
//! - Loitering munitions dive only on targets worth more than they cost, in
//!   the number it takes to finish them.
//! - `nest`: humanoids take oil sites, then hole up in buildings.
//! - `scout`: drones tour the map and mark the strike group's target.
//! - Bandwidth is a soft cap: the cheapest units past it are unlinked. They
//!   sit out strikes but still defend the base.
//! - Too well defended to storm: launchers shell it from out of reach with
//!   the pack in front of them, and the assault goes in once the odds turn.
//! - Economies of scale: each unit built makes the next of its type cheaper.

use super::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

const TPS: u64 = TICKS_PER_SECOND as u64;
/// Odds (as a ratio of numbers, Lanchester's square law) to start a strike,
/// what to send for, and when to give it up.
const GO: f64 = 1.5;
const ENOUGH: f64 = 2.2;
const LOSING: f64 = 0.72;
const STRIKES: usize = 2;

type P = (i32, i32);

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Form,
    Go,
    Back,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Op {
    pub phase: Phase,
    pub defend: bool,
    #[serde(default)]
    pub sea: bool,
    /// Winning so far.
    #[serde(default)]
    pub ahead: bool,
    /// Shelling from range instead of going in.
    #[serde(default)]
    pub siege: bool,
    pub target: Option<EntityId>,
    pub at: P,
    pub stage: P,
    pub since: u64,
    pub units: Vec<EntityId>,
}

/// An enemy as the network last saw it.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contact {
    pub at: P,
    pub hp: i32,
    pub seen: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Fleet {
    pub ops: Vec<Op>,
    pub intel: BTreeMap<EntityId, Contact>,
    /// Places a strike was driven off from, left alone until a tick.
    pub shy: Vec<(P, u64)>,
    /// Enemies attacking our buildings right now.
    #[serde(default)]
    pub raid: BTreeSet<EntityId>,
    /// Units without a standing order that were called to a raid: where they
    /// were left, and whether they are on the way back.
    #[serde(default)]
    pub posts: BTreeMap<EntityId, (P, bool)>,
}

fn catalog() -> &'static crate::data::GameCatalog {
    crate::data::GameCatalog::embedded()
}
fn def(e: &Entity) -> &'static Value {
    abilities::unit_def(e).unwrap_or(&Value::Null)
}
fn gap(a: P, b: P) -> f64 {
    exact_hypot(f64::from(a.0 - b.0) / 1000.0, f64::from(a.1 - b.1) / 1000.0)
}
/// `from` moved `m` metres toward `to`.
fn toward(from: P, to: P, m: f64) -> P {
    let d = gap(from, to);
    if d < 0.001 {
        return from;
    }
    let k = m / d;
    (
        from.0 + (f64::from(to.0 - from.0) * k) as i32,
        from.1 + (f64::from(to.1 - from.1) * k) as i32,
    )
}
fn munition(e: &Entity) -> bool {
    e.spec.damage_kind == DamageKind::Kamikaze
}
fn hits(e: &Entity, t: &Entity) -> bool {
    e.spec.can_hit(t) && naval::may_hit(e, t)
}
/// Follows the group instead of leading it.
fn trails(e: &Entity) -> bool {
    e.spec.damage <= 0 || !e.spec.ag || e.spec.min_range_milli > 0
}
/// Air defense on wheels.
fn interceptor(e: &Entity) -> bool {
    e.spec.damage > 0 && e.spec.aa && !e.spec.ag && !airborne(e) && !naval::is_naval(e)
}
fn launcher(e: &Entity) -> bool {
    e.spec.damage > 0 && e.spec.min_range_milli > 0
}
/// Kits turn a unit into a variant; they count as one type.
pub(crate) fn family(unit_id: &str) -> &str {
    catalog().unit(unit_id).and_then(|d| d["variant"].as_str()).unwrap_or(unit_id)
}

/// Rough damage per second of `s` against `t`.
fn dps(s: &Entity, t: &Entity) -> f64 {
    if !hits(s, t) {
        return 0.0;
    }
    let w = s.spec.armed_for(t, 0);
    let hit = f64::from(w.damage) * f64::from(w.burst.max(1)) * f64::from(damage_multiplier_milli(w.damage_kind, t.spec.class)) / 1000.0;
    let every = if w.damage_kind == DamageKind::Kamikaze { 6.0 } else { f64::from(w.reload_ticks.max(1)) / TPS as f64 };
    hit / every * (1.0 + f64::from(w.splash_milli) / 12_000.0)
}

/// What taking out `t` is worth to a strike.
pub(super) fn prize(t: &Entity) -> f64 {
    let d = def(t);
    let cost = d["cost"].as_f64().unwrap_or(0.0);
    match d["role"].as_str().unwrap_or("") {
        "super" => 6.0,
        "power" => 4.5,
        "market" | "dropzone" | "cyber" | "gas" | "pit" | "uor" | "datacenter" | "depot" => 4.0,
        "relay" | "tech" | "wolfbay" => 3.5,
        "factory" | "airfield" | "heavy" | "intel" | "builder" => 3.0,
        "hq" | "barracks" | "aa" | "hauler" => 2.5,
        _ if t.kind == EntityKind::Building => 1.2,
        _ => (cost / 500.0).clamp(0.4, 4.0),
    }
}

impl Game {
    /// The roster and names `owner` plays with: the general's own if they
    /// bring one, else the faction's, less what the general goes without.
    /// Scripted missions leave everybody the whole of it.
    pub fn force(&self, owner: usize) -> &'static Value {
        let p = &self.players[owner];
        let (f, c) = (p.faction.key(), catalog());
        if self.no_openings { c.whole_force(f, &p.general) } else { c.force(f, &p.general) }.expect("every faction is in the catalog")
    }

    /// Whether `owner`'s general goes without some of the nation's units.
    pub fn lean(&self, owner: usize) -> bool {
        !self.no_openings && catalog().raw()["rosters"].get(&self.players[owner].general).is_some()
    }

    /// Whether `owner` runs a networked robotic force.
    pub fn smart(&self, owner: usize) -> bool {
        self.players.get(owner).is_some() && json_truthy(&self.force(owner)["smart"])
    }

    /// Economies of scale: the price factor from units of this type built.
    pub fn scale(&self, owner: usize, d: &Value) -> f64 {
        let s = &self.force(owner)["scale"];
        let (Some(step), Some(max)) = (s["step"].as_f64(), s["max"].as_f64()) else {
            return 1.0;
        };
        if !d["auton"].is_array() {
            return 1.0;
        }
        let n = d["id"].as_str().and_then(|id| self.players[owner].built.get(family(id))).copied().unwrap_or(0);
        1.0 - (step * f64::from(n)).min(max)
    }

    /// A standing order `owner`'s general can give.
    pub fn doc_open(&self, owner: usize, doc: &str) -> bool {
        let d = &catalog().raw()["autonomousOrders"][doc];
        d.is_object() && d["gen"].as_str().is_none_or(|g| g == self.players[owner].general)
    }

    /// The standing order a new unit starts with.
    pub(crate) fn first_doc(&self, owner: usize, unit_id: &str) -> Option<&'static str> {
        let docs = catalog().unit(unit_id)?["auton"].as_array()?;
        let mut open = docs.iter().filter_map(Value::as_str).filter(|d| self.doc_open(owner, d));
        if self.smart(owner) {
            if let Some(d) = open.clone().find(|d| *d == "fleet") {
                return Some(d);
            }
        }
        open.next()
    }

    /// Jamming and spoofing don't reach this unit's orders.
    pub(crate) fn shielded(&self, e: &Entity) -> bool {
        e.tac.proof_until > self.tick || self.choice(e.owner) == Some("auto")
    }

    /// In a state to take orders.
    fn able(&self, e: &Entity) -> bool {
        e.kind == EntityKind::Unit && e.hp > 0 && e.inside.is_none() && !e.fixing && e.emp_ticks == 0 && (e.tac.spoof_until <= self.tick || self.shielded(e))
    }

    /// Takes orders from the network right now.
    fn linked(&self, e: &Entity) -> bool {
        self.able(e) && (!e.stall || self.choice(e.owner) == Some("auto"))
    }

    /// Bombers on the strike plan that are ready to go or already on a run.
    pub(crate) fn wing(&self, owner: usize) -> usize {
        self.entities
            .values()
            .filter(|e| {
                e.owner == owner
                    && self.able(e)
                    && aircraft::is_jet(e)
                    && (e.spec.ag || e.spec.secondary_ag && e.spec.secondary_damage > 0)
                    && e.hp * 10 >= e.spec.hp * 7
                    && e.mission.as_ref().is_some_and(|m| m.doc == "fleet")
                    && (matches!(e.order, Order::Attack { .. }) && e.ammo > 0 || e.ammo >= e.max_ammo)
            })
            .count()
    }

    /// Our numbers over theirs once both sides' damage and health are
    /// weighed: above 1 we should win.
    fn odds(&self, ours: &[EntityId], foes: &[(EntityId, i32)]) -> f64 {
        let a: Vec<(&Entity, f64)> = ours.iter().filter_map(|id| self.entities.get(id)).map(|e| (e, f64::from(e.hp))).collect();
        let b: Vec<(&Entity, f64)> = foes
            .iter()
            .filter_map(|(id, hp)| Some((self.entities.get(id)?, f64::from(*hp))))
            .filter(|(f, _)| a.iter().any(|(e, _)| hits(f, e)))
            .collect();
        let hp = |s: &[(&Entity, f64)]| s.iter().map(|x| x.1).sum::<f64>().max(1.0);
        let fire = |s: &[(&Entity, f64)], t: &[(&Entity, f64)]| {
            let all = hp(t);
            s.iter().map(|(e, _)| t.iter().map(|(f, h)| dps(e, f) * h).sum::<f64>() / all).sum::<f64>()
        };
        if b.is_empty() {
            return 9.0;
        }
        let theirs = fire(&b, &a) * hp(&b);
        if theirs <= 0.0 {
            return 9.0;
        }
        (fire(&a, &b) * hp(&a) / theirs).sqrt().min(9.0)
    }

    /// Known enemies that can fight at `at`.
    fn guards(&self, intel: &BTreeMap<EntityId, Contact>, at: P, fresh: u64) -> Vec<(EntityId, i32)> {
        intel
            .iter()
            .filter(|(id, c)| {
                self.tick.saturating_sub(c.seen) <= fresh
                    && self.entities.get(id).is_some_and(|e| gap(c.at, at) < (f64::from(e.spec.range_milli) / 1000.0 + 3.0).max(24.0))
            })
            .map(|(id, c)| (*id, c.hp))
            .collect()
    }

    /// Guards, and whoever was seen near enough to come running. The second
    /// number discounts our odds for what we haven't seen: factories and
    /// barracks next door mean more of them.
    fn defenders(&self, intel: &BTreeMap<EntityId, Contact>, owner: usize, at: P) -> (Vec<(EntityId, i32)>, f64) {
        let mut all = self.guards(intel, at, 40 * TPS);
        for (id, c) in intel {
            let mobile = self.entities.get(id).is_some_and(|e| e.kind == EntityKind::Unit);
            if mobile && gap(c.at, at) < 55.0 && !all.iter().any(|(g, _)| g == id) {
                all.push((*id, c.hp));
            }
        }
        let team = self.players[owner].team;
        let shops = self
            .entities
            .values()
            .filter(|b| {
                b.kind == EntityKind::Building
                    && self.players[b.owner].team != team
                    && gap((b.x, b.z), at) < 60.0
                    && self.explored(team, b.x, b.z)
                    && matches!(def(b)["role"].as_str(), Some("hq" | "barracks" | "factory" | "heavy"))
            })
            .count();
        (all, 1.0 + 0.2 * shops.min(4) as f64)
    }

    /// Where the drones overhead belong: behind the strike group, else home.
    pub(crate) fn overwatch(&self, owner: usize, home: P) -> P {
        self.fleets.get(&owner).and_then(|f| f.ops.iter().find(|o| !o.sea && o.phase == Phase::Go).or_else(|| f.ops.iter().find(|o| !o.sea))).map_or(home, |o| toward(o.at, home, 36.0f64.min(gap(o.at, home))))
    }

    /// Whether `e` is in an operation that is going well.
    pub(crate) fn ahead(&self, e: &Entity) -> bool {
        self.fleets.get(&e.owner).is_some_and(|f| f.ops.iter().any(|o| o.ahead && o.units.contains(&e.id)))
    }

    /// The nearest enemy `e` can see and hit within `r` metres of `at`.
    pub(crate) fn nearest_foe(&self, e: &Entity, at: P, r: f64) -> Option<P> {
        let team = self.players[e.owner].team;
        self.entities
            .values()
            .filter(|t| t.kind == EntityKind::Unit && t.hp > 0 && t.inside.is_none() && self.players[t.owner].team != team && hits(e, t) && self.sees(team, t))
            .filter(|t| gap((t.x, t.z), at) < r)
            .min_by(|a, b| gap((a.x, a.z), (e.x, e.z)).total_cmp(&gap((b.x, b.z), (e.x, e.z))))
            .map(|t| (t.x, t.z))
    }

    /// Known air defenses over `to` or on the way there. Enemy fighters only
    /// count for aircraft that can't fight back.
    pub(crate) fn air_risk(&self, owner: usize, from: P, to: P, fights: bool) -> bool {
        self.air_threat(owner, from, to, fights) > 0.0
    }

    /// How many missile sites that is; guns count for a third.
    pub(crate) fn air_threat(&self, owner: usize, from: P, to: P, fights: bool) -> f64 {
        let Some(f) = self.fleets.get(&owner) else { return 0.0 };
        let long = gap(from, to);
        let legs = (long / 12.0).ceil().max(1.0);
        // Nowhere near the line, not to speak of the points on it.
        let far = |c: P, reach: f64| {
            let r = reach + 0.01;
            let past = |c: i32, a: i32, b: i32| f64::from((a.min(b) - c).max(c - a.max(b))) / 1000.0 > r;
            let off = |a: i32, b: i32| f64::from(a - b) / 1000.0;
            past(c.0, from.0, to.0) || past(c.1, from.1, to.1) || (off(c.0, from.0) * off(to.1, from.1) - off(c.1, from.1) * off(to.0, from.0)).abs() > r * long
        };
        f.intel
            .iter()
            .filter_map(|(id, c)| {
                let e = self.entities.get(id).filter(|e| e.spec.aa && !(fights && airborne(e)))?;
                let reach = f64::from(e.spec.range_milli) / 1000.0 + 5.0;
                let near = !far(c.at, reach) && (gap(c.at, to) < reach || (1..legs as i32).any(|i| gap(c.at, toward(from, to, f64::from(i) * 12.0)) < reach));
                near.then_some(if reach > 31.0 { 1.0 } else { 0.34 })
            })
            .sum()
    }

    /// Whether a strike is going in close to `at`.
    pub(crate) fn assault_at(&self, owner: usize, at: P) -> bool {
        self.fleets.get(&owner).is_some_and(|f| f.ops.iter().any(|o| !o.defend && o.phase == Phase::Go && gap(o.at, at) < 45.0))
    }

    /// Our buildings and the sites we hold.
    fn homes(&self, owner: usize) -> Vec<P> {
        self.entities
            .values()
            .filter(|b| b.owner == owner && b.kind == EntityKind::Building && !civ::is_civ(b))
            .map(|b| (b.x, b.z))
            .chain(self.objectives.iter().filter(|o| o.owner == Some(owner)).map(|o| (o.x, o.z)))
            .collect()
    }

    fn firing(&self, e: &Entity) -> bool {
        e.fired_at.is_some_and(|t| self.tick - t < 6 * TPS)
    }

    /// Enemies in sight that are at the door, or firing on it from range.
    fn raiders(&self, intel: &BTreeMap<EntityId, Contact>, homes: &[P]) -> BTreeSet<EntityId> {
        intel
            .iter()
            .filter(|(_, c)| c.seen == self.tick)
            .filter(|(id, c)| {
                let Some(e) = self.entities.get(id).filter(|e| e.kind == EntityKind::Unit) else { return false };
                let d = homes.iter().map(|h| gap(*h, c.at)).fold(9e9, f64::min);
                // Aircraft are on us in seconds: meet them early.
                d < if airborne(e) { 65.0 } else { 38.0 } || self.firing(e) && d < f64::from(e.spec.range_milli) / 1000.0 + 12.0
            })
            .map(|(id, _)| *id)
            .collect()
    }

    /// What aircraft `id` should go for among the raiders.
    pub(crate) fn raid_target(&self, id: EntityId) -> Option<EntityId> {
        let e = &self.entities[&id];
        let f = self.fleets.get(&e.owner)?;
        // Missiles that outrange our bombs: one is worth braving, two aren't.
        let sams = |at: P| {
            let reach = |g: &Entity| f64::from(g.spec.range_milli) / 1000.0;
            f.intel.iter().filter(|(g, c)| self.entities.get(g).is_some_and(|g| g.spec.aa && !airborne(g) && reach(g) > 26.0 && gap(c.at, at) < reach(g))).count()
        };
        f.raid
            .iter()
            .filter_map(|t| self.entities.get(t))
            .filter(|t| t.hp > 0 && hits(e, t) && !self.finished_off(id, t) && sams((t.x, t.z)) < 2)
            .map(|t| {
                let v = if airborne(t) { 3.0 } else { 1.0 + def(t)["cost"].as_f64().unwrap_or(0.0) / 1500.0 };
                let on_it = matches!(e.order, Order::Attack { target } if target == t.id);
                (v * if on_it { 1.5 } else { 1.0 } / (1.0 + gap((t.x, t.z), (e.x, e.z)) / 60.0), t.id)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))
            .map(|t| t.1)
    }

    /// Left idle by the player close to home, or off the network: still turns
    /// out for a raid.
    fn on_call(&self, e: &Entity, f: &Fleet, homes: &[P]) -> bool {
        let spare = e.mission.as_ref().is_none_or(|m| m.doc == "fleet" && !self.linked(e));
        spare
            && e.tac.queue.is_empty()
            && (matches!(e.order, Order::Idle) || f.posts.contains_key(&e.id))
            && def(e)["auton"].as_array().is_some_and(|a| a.iter().any(|d| d == "fleet"))
            && homes.iter().any(|h| gap(*h, (e.x, e.z)) < 60.0)
    }

    /// Interceptor trucks park by the buildings that matter most, apart.
    fn cover(&mut self, owner: usize, mut guns: Vec<EntityId>) {
        let mut worth: Vec<(f64, EntityId, P)> = self
            .entities
            .values()
            .filter(|b| b.owner == owner && b.kind == EntityKind::Building && !json_truthy(&def(b)["obst"]))
            .map(|b| (prize(b), b.id, (b.x, b.z)))
            .filter(|b| b.0 >= 2.5)
            .collect();
        worth.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let mut spots: Vec<P> = Vec::new();
        for (_, _, at) in worth {
            if spots.iter().all(|s| gap(*s, at) > 26.0) {
                spots.push(at);
            }
        }
        if spots.is_empty() {
            return;
        }
        guns.sort_unstable();
        for (i, id) in guns.into_iter().enumerate() {
            let e = &self.entities[&id];
            let at = spots[i % spots.len()];
            if matches!(e.order, Order::Idle) && gap((e.x, e.z), at) > 18.0 {
                let (dx, dz) = front_dir(at.0, at.1);
                let (x, z) = self.place(id, (at.0 + (dx * 9000.0) as i32, at.1 + (dz * 9000.0) as i32));
                self.tell(id, Order::Move { x, z });
            }
        }
    }

    /// Give `id` an order unless it is already carrying it out.
    fn tell(&mut self, id: EntityId, order: Order) {
        let Some(e) = self.entities.get_mut(&id) else { return };
        let near = |a: P, b: P| gap(a, b) < 5.0;
        let same = |o: &Order| match (o, &order) {
            (Order::Move { x, z }, Order::Move { x: a, z: b }) | (Order::AttackMove { x, z }, Order::AttackMove { x: a, z: b }) => near((*x, *z), (*a, *b)),
            (Order::Attack { target }, Order::Attack { target: t }) => target == t,
            _ => false,
        };
        if same(&e.order) || (matches!(e.order, Order::Attack { .. }) && e.resume.as_ref().is_some_and(same)) {
            return;
        }
        e.order = order;
        e.resume = None;
        e.leash = None;
        e.stuck = 0;
        e.stuck_tries = 0;
        e.path.clear();
        e.path_index = 0;
        e.path_target = None;
        e.path_retry = 0;
    }

    /// `at` spread out by unit so a group doesn't stack on one point.
    fn spread(&self, id: EntityId, at: P, r: f64) -> P {
        let (dx, dz) = ai::DIRS[(id as usize * 13) % 32];
        let k = r * (0.45 + f64::from(id % 5) * 0.14) * 1000.0;
        let edge = self.half_extent_milli - 4000;
        let to = ((at.0 + (dx * k) as i32).clamp(-edge, edge), (at.1 + (dz * k) as i32).clamp(-edge, edge));
        self.place(id, to)
    }

    /// The nearest spot to `at` where `id` can stand or float.
    fn place(&self, id: EntityId, at: P) -> P {
        let e = &self.entities[&id];
        if naval::is_naval(e) {
            self.shore(e, at, 24).unwrap_or((e.x, e.z))
        } else {
            self.clear_spot(at.0, at.1, e.spec.class == UnitClass::Infantry)
        }
    }

    /// The water nearest to `at` that ship `e` can sail to, within `cells`.
    fn shore(&self, e: &Entity, at: P, cells: i32) -> Option<P> {
        let t = self.terrain.as_ref()?;
        let (sx, sz) = t.world_cell(e.x, e.z);
        let (cx, cz) = t.world_cell(at.0, at.1);
        t.nearest_water(cx, cz, t.water_body(sx, sz), cells, 2).map(|c| t.cell_center(c.0, c.1))
    }

    /// How close ship `id` can get to `at`.
    fn offshore(&self, id: EntityId, at: P) -> f64 {
        self.shore(&self.entities[&id], at, 26).map_or(9e9, |p| gap(p, at))
    }
    /// Whether `id` can hit `t` with `off` metres between them.
    fn reaches(&self, id: EntityId, t: &Entity, off: f64) -> bool {
        let e = &self.entities[&id];
        hits(e, t) && off <= f64::from(e.spec.range_milli) / 1000.0 - 2.0
    }

    /// Where ships wait: off the yard's pier, or where they are.
    fn anchorage(&self, owner: usize, ships: &[EntityId]) -> Option<P> {
        let first = self.entities.get(ships.first()?)?;
        let dock = self
            .entities
            .values()
            .filter(|b| b.owner == owner && b.kind == EntityKind::Building && b.construction.is_none() && naval::is_yard(def(b)))
            .find_map(|b| self.dock_of(b.id));
        Some(dock.unwrap_or((first.x, first.z)))
    }

    fn hq_at(&self, owner: usize) -> P {
        self.entities
            .values()
            .find(|e| e.owner == owner && e.kind == EntityKind::Building && def(e)["role"] == "hq")
            .map(|e| (e.x, e.z))
            .or_else(|| self.starts.get(owner).copied())
            .unwrap_or((0, 0))
    }

    /// Where units wait for work: a factory's rally point, or in front of
    /// the headquarters.
    fn muster(&self, owner: usize) -> P {
        self.entities
            .values()
            .find_map(|e| (e.owner == owner && e.kind == EntityKind::Building && def(e)["role"] == "factory").then_some(e.rally?))
            .unwrap_or_else(|| {
                let (x, z) = self.hq_at(owner);
                let (dx, dz) = front_dir(x, z);
                self.clear_spot(x + (dx * 26_000.0) as i32, z + (dz * 26_000.0) as i32, false)
            })
    }

    pub(crate) fn update_fleets(&mut self) {
        for owner in 0..self.players.len() {
            if self.players[owner].defeated || !self.smart(owner) {
                continue;
            }
            if self.tick % 6 == 0 && self.choice(owner) == Some("auto") {
                self.sidestep(owner);
            }
            if (self.tick + owner as u64 * 7) % TPS == 0 {
                let mut f = self.fleets.remove(&owner).unwrap_or_default();
                self.plan(owner, &mut f);
                self.fleets.insert(owner, f);
            }
        }
    }

    fn plan(&mut self, owner: usize, f: &mut Fleet) {
        let team = self.players[owner].team;
        let tick = self.tick;
        // What the side can see now, and what it remembers.
        for e in self.entities.values() {
            if self.players[e.owner].team == team || e.hp <= 0 || e.inside.is_some() || e.spec.damage <= 0 {
                continue;
            }
            let fixed = e.kind == EntityKind::Building && e.construction.is_none() && self.explored(team, e.x, e.z) && !self.hidden(team, e);
            if fixed || self.sees(team, e) {
                f.intel.insert(e.id, Contact { at: (e.x, e.z), hp: e.hp, seen: tick });
            }
        }
        f.intel.retain(|id, c| self.entities.contains_key(id) && tick.saturating_sub(c.seen) < 90 * TPS);
        f.shy.retain(|(_, until)| *until > tick);
        let homes = self.homes(owner);
        f.raid = self.raiders(&f.intel, &homes);

        let muster = self.muster(owner);
        let mut ops = std::mem::take(&mut f.ops);
        ops.retain_mut(|op| {
            let home = if op.sea { self.anchorage(owner, &op.units).unwrap_or(op.stage) } else { muster };
            self.run(owner, op, f, home)
        });

        // The base is under attack: whoever is only forming up, or is losing
        // out there, comes home to fight.
        let hq = self.hq_at(owner);
        let core: Vec<P> = self.entities.values().filter(|b| b.owner == owner && b.kind == EntityKind::Building && prize(b) >= 3.0).map(|b| (b.x, b.z)).collect();
        if f.raid.iter().filter_map(|id| self.entities.get(id)).any(|e| !airborne(e) && (gap((e.x, e.z), hq) < 60.0 || core.iter().any(|c| gap((e.x, e.z), *c) < 40.0))) {
            ops.retain(|o| o.defend || o.sea || o.phase == Phase::Go && o.ahead);
        }
        let busy: BTreeSet<EntityId> = ops.iter().flat_map(|o| o.units.iter().copied()).collect();
        let free: Vec<EntityId> = self
            .entities
            .values()
            .filter(|e| {
                e.owner == owner && !busy.contains(&e.id)
                    && (self.linked(e) || self.able(e) && interceptor(e))
                    && e.mission.as_ref().is_some_and(|m| m.doc == "fleet")
                    && !aircraft::is_fixed_wing(e)
            })
            .map(|e| e.id)
            .collect();
        let guards: Vec<EntityId> = self
            .entities
            .values()
            .filter(|e| e.owner == owner && !f.raid.is_empty() && !busy.contains(&e.id) && self.able(e) && !aircraft::is_fixed_wing(e) && self.on_call(e, f, &homes))
            .map(|e| e.id)
            .collect();
        let (gdarts, guards): (Vec<_>, Vec<_>) = guards.into_iter().partition(|id| munition(&self.entities[id]));
        let (darts, rest): (Vec<_>, Vec<_>) = free.into_iter().partition(|id| munition(&self.entities[id]));
        let (ships, rest): (Vec<_>, Vec<_>) = rest.into_iter().partition(|id| naval::is_naval(&self.entities[id]));
        let (sea_guards, guards): (Vec<_>, Vec<_>) = guards.into_iter().partition(|id| naval::is_naval(&self.entities[id]));
        self.task(owner, f, &mut ops, rest, guards, muster);
        if let Some(dock) = self.anchorage(owner, &ships).or_else(|| self.anchorage(owner, &sea_guards)) {
            self.task(owner, f, &mut ops, ships, sea_guards, dock);
        }
        let post = ops.iter().find(|o| !o.defend && !o.sea && o.phase != Phase::Back).map_or(muster, |o| o.stage);
        self.dive(owner, darts, Some(post), None);
        self.dive(owner, gdarts, None, Some(&f.raid));
        // Whoever came from a post goes back to it.
        let busy: BTreeSet<EntityId> = ops.iter().flat_map(|o| o.units.iter().copied()).collect();
        let mut back = Vec::new();
        f.posts.retain(|id, (at, sent)| {
            let Some(e) = self.entities.get(id).filter(|e| e.mission.is_none()) else { return false };
            if busy.contains(id) || aircraft::is_fixed_wing(e) {
                *sent = false;
            } else if *sent {
                return !matches!(e.order, Order::Idle);
            } else {
                *sent = true;
                back.push((*id, *at));
            }
            true
        });
        for (id, (x, z)) in back {
            self.tell(id, Order::Move { x, z });
        }
        f.ops = ops;
    }

    /// Give free units (all on land, or all afloat) something to do.
    /// `guards` only help against raids.
    fn task(&mut self, owner: usize, f: &mut Fleet, ops: &mut Vec<Op>, free: Vec<EntityId>, guards: Vec<EntityId>, muster: P) {
        let Some(sea) = free.first().or(guards.first()).map(|id| naval::is_naval(&self.entities[id])) else { return };
        let mine: BTreeSet<EntityId> = free.iter().copied().collect();
        let (mut tail, mut lead): (Vec<_>, Vec<_>) = free.into_iter().chain(guards).partition(|id| trails(&self.entities[id]));
        if let Some(op) = self.answer(owner, f, ops, &mut lead, &mut tail) {
            for id in op.units.iter().filter(|id| !mine.contains(id)) {
                let e = &self.entities[id];
                f.posts.entry(*id).or_insert(((e.x, e.z), false));
            }
            ops.push(op);
        }
        lead.retain(|id| mine.contains(id));
        tail.retain(|id| mine.contains(id));
        if ops.iter().filter(|o| !o.defend && o.sea == sea).count() < STRIKES {
            if let Some(op) = self.strike(owner, f, ops, &mut lead, &mut tail, muster) {
                ops.push(op);
            }
        }
        let (guns, tail): (Vec<_>, Vec<_>) = tail.into_iter().partition(|id| interceptor(&self.entities[id]));
        self.cover(owner, guns);
        // Everyone else waits at the muster point.
        for id in lead.into_iter().chain(tail) {
            let e = &self.entities[&id];
            if matches!(e.order, Order::Idle) && gap((e.x, e.z), muster) > 16.0 {
                let (x, z) = self.spread(id, muster, 11.0);
                self.tell(id, Order::Move { x, z });
            }
        }
    }

    /// Add one of each kind of support, and up to `launchers`, to a group.
    fn escort_for(&self, at: P, tail: &mut Vec<EntityId>, launchers: usize) -> Vec<EntityId> {
        tail.sort_by(|a, b| {
            let d = |id: &EntityId| self.entities.get(id).map_or(9e9, |e| gap((e.x, e.z), at));
            d(a).total_cmp(&d(b))
        });
        let mut took: BTreeMap<&str, usize> = BTreeMap::new();
        let mut out = Vec::new();
        tail.retain(|id| {
            let Some(e) = self.entities.get(id) else { return false };
            let n = took.entry(def(e)["id"].as_str().unwrap_or("")).or_default();
            let want = if e.spec.min_range_milli > 0 { launchers } else { 1 };
            if *n < want {
                *n += 1;
                out.push(*id);
                return false;
            }
            true
        });
        out
    }

    /// Nearest of `pool` first until the odds are good (or they run out).
    fn pick(&self, pool: &mut Vec<EntityId>, at: P, foes: &[(EntityId, i32)], hp: i32, least: usize, enough: f64) -> Vec<EntityId> {
        pool.sort_by(|a, b| {
            let d = |id: &EntityId| self.entities.get(id).map_or(9e9, |e| gap((e.x, e.z), at));
            d(a).total_cmp(&d(b)).then(a.cmp(b))
        });
        let mut n = least.min(pool.len());
        while n < pool.len() {
            // Enough to win, and to finish the job within 40 seconds.
            let rate: f64 = pool[..n].iter().filter_map(|id| self.entities.get(id)).map(|e| f64::from(e.spec.damage) * f64::from(e.spec.burst.max(1)) * TPS as f64 / f64::from(e.spec.reload_ticks.max(1))).sum();
            if self.odds(&pool[..n], foes) >= enough && rate * 0.4 * 40.0 >= f64::from(hp) {
                break;
            }
            n += 1;
        }
        pool.drain(..n).collect()
    }

    /// Someone is at the door: the units it takes to throw them out.
    fn answer(&self, owner: usize, f: &Fleet, ops: &[Op], lead: &mut Vec<EntityId>, tail: &mut Vec<EntityId>) -> Option<Op> {
        let sea = naval::is_naval(&self.entities[lead.first()?]);
        let homes = self.homes(owner);
        let hq = self.hq_at(owner);
        let (_, at, core) = f
            .raid
            .iter()
            .filter_map(|id| {
                let (e, c) = (self.entities.get(id)?, f.intel.get(id)?);
                // Nothing on the ground catches a jet; that is for aircraft
                // and interceptors.
                if aircraft::is_jet(e) || !lead.iter().any(|l| hits(&self.entities[l], e)) {
                    return None;
                }
                let near = homes.iter().map(|h| gap(*h, c.at)).min_by(f64::total_cmp)?;
                if near > 38.0 && !self.firing(e) {
                    return None;
                }
                let d = near.min(gap(hq, c.at) - 20.0);
                let core = gap(hq, c.at) < 60.0;
                (!ops.iter().any(|o| o.defend && o.sea == sea && gap(o.at, c.at) < 34.0) && (!sea || {
                    let off = self.offshore(lead[0], c.at);
                    lead.iter().any(|l| self.reaches(*l, e, off))
                })).then_some((d, c.at, core))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        let foes = self.guards(&f.intel, at, 0);
        // Outmatched at an outpost: let it go. At the headquarters: fight.
        if !core && self.odds(lead, &foes) < 1.0 {
            return None;
        }
        let mut units = self.pick(lead, at, &foes, 0, 2, ENOUGH);
        units.extend(self.escort_for(at, tail, 2));
        Some(Op { phase: Phase::Go, defend: true, sea, ahead: false, siege: false, target: None, at, stage: at, since: self.tick, units })
    }

    /// The best target the free units can beat, and who goes.
    fn strike(&self, owner: usize, f: &Fleet, ops: &[Op], lead: &mut Vec<EntityId>, tail: &mut Vec<EntityId>, muster: P) -> Option<Op> {
        let guns: Vec<EntityId> = tail.iter().copied().filter(|id| launcher(&self.entities[id])).take(4).collect();
        let sea = naval::is_naval(&self.entities[lead.first().or(guns.first())?]);
        let least = if sea { 2 } else { 3 };
        if lead.len() < least && (sea || guns.len() < 2) {
            return None;
        }
        let team = self.players[owner].team;
        // What would go in: the pack, and the launchers behind it.
        let force: Vec<EntityId> = lead.iter().chain(guns.iter().filter(|_| !sea)).copied().collect();
        let n = force.len() as i64;
        let from = force.iter().fold((0i64, 0i64), |a, id| {
            let e = &self.entities[id];
            (a.0 + i64::from(e.x), a.1 + i64::from(e.z))
        });
        let from = ((from.0 / n) as i32, (from.1 / n) as i32);
        let mut best: Option<(f64, EntityId)> = None;
        let mut siege: Option<(f64, EntityId)> = None;
        for t in self.entities.values() {
            if self.players[t.owner].team == team || t.hp <= 0 || t.inside.is_some() {
                continue;
            }
            let at = (t.x, t.z);
            let known = if t.kind == EntityKind::Building {
                self.explored(team, t.x, t.z) && !self.hidden(team, t) && !json_truthy(&def(t)["obst"])
            } else {
                // Don't run down single units across the map.
                self.sees(team, t) && gap(at, muster).min(gap(at, from)) < 70.0
            };
            if !known
                || !force.iter().any(|id| hits(&self.entities[id], t))
                || f.shy.iter().any(|(p, _)| gap(*p, at) < 32.0)
                || ops.iter().any(|o| gap(o.at, at) < 30.0)
            {
                continue;
            }
            let near = prize(t) / (1.0 + gap(at, from) / 70.0);
            if !sea && !guns.is_empty() && force.len() >= 3 && t.kind == EntityKind::Building && siege.is_none_or(|(s, _)| near > s) {
                // Somewhere to shell it from that none of its guns reach.
                let stage = toward(at, from, 45.0f64.min(gap(at, from)));
                if self.odds(&force, &self.guards(&f.intel, stage, 40 * TPS)) >= GO {
                    siege = Some((near, t.id));
                }
            }
            if lead.len() < least {
                continue;
            }
            if best.is_some_and(|(s, _)| near * 1.75 <= s) {
                continue;
            }
            if sea {
                let off = self.offshore(lead[0], at);
                if lead.iter().filter(|id| self.reaches(**id, t, off)).count() < least {
                    continue;
                }
            }
            let (foes, unseen) = self.defenders(&f.intel, owner, at);
            let odds = self.odds(&force, &foes) / unseen;
            if odds < GO {
                continue;
            }
            let score = near * odds.min(3.0).sqrt();
            if best.is_none_or(|(s, _)| score > s) {
                best = Some((score, t.id));
            }
        }
        if let (None, Some((_, id))) = (best, siege) {
            let t = &self.entities[&id];
            let at = (t.x, t.z);
            let stage = self.place(force[0], toward(at, from, 45.0f64.min(gap(at, from))));
            let mut units: Vec<EntityId> = std::mem::take(lead);
            units.extend(self.escort_for(stage, tail, 4));
            return Some(Op { phase: Phase::Form, defend: false, sea, ahead: false, siege: true, target: Some(id), at, stage, since: self.tick, units });
        }
        let t = &self.entities[&best?.1];
        let at = (t.x, t.z);
        // Boats that can't get at it stay behind.
        let off = if sea { self.offshore(lead[0], at) } else { 0.0 };
        let (mut able, rest): (Vec<_>, Vec<_>) = lead.drain(..).partition(|id| !sea || self.reaches(*id, t, off));
        let (foes, unseen) = self.defenders(&f.intel, owner, at);
        let units = self.pick(&mut able, at, &foes, t.hp, least, ENOUGH * unseen);
        lead.extend(able.into_iter().chain(rest));
        // Form up short of the target, clear of its guns.
        let (sx, sz) = toward(at, from, 42.0f64.min(gap(at, from)));
        let stage = self.place(units[0], (sx, sz));
        let mut units = units;
        // Launchers do the demolition.
        units.extend(self.escort_for(stage, tail, if t.kind == EntityKind::Building { 4 } else { 2 }));
        Some(Op { phase: Phase::Form, defend: false, sea, ahead: false, siege: false, target: Some(t.id), at, stage, since: self.tick, units })
    }

    /// One second of an operation; false once it is over.
    fn run(&mut self, owner: usize, op: &mut Op, f: &mut Fleet, muster: P) -> bool {
        let tick = self.tick;
        let team = self.players[owner].team;
        op.units.retain(|id| self.entities.get(id).is_some_and(|e| (self.linked(e) || op.defend && self.able(e)) && match &e.mission {
            Some(m) => m.doc == "fleet",
            None => f.posts.contains_key(id) && matches!(e.order, Order::Idle | Order::Move { .. } | Order::AttackMove { .. } | Order::Attack { .. }),
        }));
        let (tail, lead): (Vec<_>, Vec<_>) = op.units.iter().copied().partition(|id| trails(&self.entities[id]));
        let guns = tail.iter().filter(|id| launcher(&self.entities[id])).count();
        if lead.is_empty() && !(op.siege && guns > 0) {
            return false;
        }
        let body = if lead.is_empty() { &tail } else { &lead };
        let n = body.len() as i64;
        let sum = body.iter().fold((0i64, 0i64), |a, id| {
            let e = &self.entities[id];
            (a.0 + i64::from(e.x), a.1 + i64::from(e.z))
        });
        let mid = ((sum.0 / n) as i32, (sum.1 / n) as i32);
        let foes = self.guards(&f.intel, mid, 5 * TPS);
        let spent = tick.saturating_sub(op.since);
        if op.phase == Phase::Back {
            for id in lead.iter().chain(&tail) {
                let (x, z) = self.spread(*id, muster, 11.0);
                self.tell(*id, Order::Move { x, z });
            }
            return spent < 25 * TPS && gap(mid, muster) > 18.0;
        }
        if op.defend {
            let left = f
                .intel
                .iter()
                .filter(|(id, c)| c.seen == tick && gap(c.at, op.at) < 40.0 && self.entities.get(id).is_some_and(|e| e.kind == EntityKind::Unit && !aircraft::is_jet(e)))
                .min_by(|a, b| gap(a.1.at, op.at).total_cmp(&gap(b.1.at, op.at)))
                .map(|(_, c)| c.at);
            match left {
                Some(p) => op.at = p,
                None => return false,
            }
        } else {
            let Some(t) = op.target.and_then(|t| self.entities.get(&t)).filter(|t| t.hp > 0 && self.players[t.owner].team != team) else {
                return false;
            };
            if t.kind == EntityKind::Unit {
                if !self.sees(team, t) || gap((t.x, t.z), muster) > 110.0 {
                    return false;
                }
                op.at = (t.x, t.z);
            }
        }
        if op.siege && op.phase == Phase::Go {
            return self.shell(owner, op, f, &lead, &tail, mid);
        }
        let odds = self.odds(&lead, &foes);
        op.ahead = op.phase == Phase::Go && !foes.is_empty() && odds >= 1.0;
        let pull = !op.defend && !foes.is_empty() && odds < LOSING;
        if pull || (op.phase == Phase::Go && spent > 150 * TPS) {
            f.shy.push((op.at, tick + 75 * TPS));
            op.phase = Phase::Back;
            op.since = tick;
            self.events.push(GameEvent::Withdrawing { owner, at: mid });
            return true;
        }
        if op.phase == Phase::Form {
            let there = body.iter().filter(|id| gap((self.entities[id].x, self.entities[id].z), op.stage) < 15.0).count();
            if there * 5 >= body.len() * 4 || !foes.is_empty() && there * 2 >= body.len() || spent > 40 * TPS {
                op.phase = Phase::Go;
                op.since = tick;
            } else {
                for id in lead.iter().chain(&tail) {
                    let (x, z) = self.spread(*id, op.stage, 9.0);
                    self.tell(*id, Order::AttackMove { x, z });
                }
                return true;
            }
        }
        let at = op.at;
        for id in &lead {
            let e = &self.entities[id];
            // Guards first; with nobody left to shoot back, the target.
            let clear = !foes.iter().any(|(t, _)| self.entities.get(t).is_some_and(|t| hits(e, t) && hits(t, e)));
            match op.target {
                Some(target) if clear && gap((e.x, e.z), at) < 45.0 => self.tell(*id, Order::Attack { target }),
                _ => self.tell(*id, Order::AttackMove { x: at.0, z: at.1 }),
            }
        }
        for id in &tail {
            let e = &self.entities[id];
            let here = (e.x, e.z);
            let post = if e.spec.min_range_milli > 0 {
                let r = f64::from(e.spec.range_milli) / 1000.0 * 0.85;
                if gap(here, at) <= r {
                    // Nobody left to cover against: help take it down.
                    if let Some(target) = op.target.filter(|_| foes.is_empty()) {
                        self.tell(*id, Order::Attack { target });
                    }
                    continue;
                }
                toward(at, op.stage, r.min(44.0))
            } else {
                toward(mid, op.stage, 9.0f64.min(gap(mid, op.stage)))
            };
            if gap(here, post) > 8.0 {
                let (x, z) = self.spread(*id, post, 5.0);
                self.tell(*id, Order::Move { x, z });
            }
        }
        true
    }

    /// One second of a siege: launchers fire on the target from beyond its
    /// guns and the pack holds the ground between.
    fn shell(&mut self, owner: usize, op: &mut Op, f: &mut Fleet, lead: &[EntityId], tail: &[EntityId], mid: P) -> bool {
        let tick = self.tick;
        let Some(target) = op.target else { return false };
        let guns: Vec<EntityId> = tail.iter().copied().filter(|id| launcher(&self.entities[id])).collect();
        let near = self.guards(&f.intel, mid, 5 * TPS);
        let force: Vec<EntityId> = lead.iter().chain(&guns).copied().collect();
        let odds = self.odds(&force, &near);
        op.ahead = !near.is_empty() && odds >= 1.0;
        if guns.is_empty() || !near.is_empty() && odds < LOSING || tick.saturating_sub(op.since) > 240 * TPS {
            f.shy.push((op.at, tick + 60 * TPS));
            op.phase = Phase::Back;
            op.since = tick;
            self.events.push(GameEvent::Withdrawing { owner, at: mid });
            return true;
        }
        let (foes, unseen) = self.defenders(&f.intel, owner, op.at);
        if lead.len() >= 3 && self.odds(&force, &foes) / unseen >= GO {
            op.siege = false;
            op.since = tick;
            return true;
        }
        for id in &guns {
            let e = &self.entities[id];
            if gap((e.x, e.z), op.at) <= f64::from(e.spec.range_milli) / 1000.0 - 3.0 {
                self.tell(*id, Order::Attack { target });
            } else if !matches!(e.order, Order::Move { .. }) {
                let (x, z) = self.spread(*id, toward(op.at, op.stage, 51.0), 4.0);
                self.tell(*id, Order::Move { x, z });
            }
        }
        for id in lead.iter().chain(tail.iter().filter(|id| !guns.contains(id))) {
            let (x, z) = self.spread(*id, op.stage, 9.0);
            self.tell(*id, Order::AttackMove { x, z });
        }
        true
    }

    /// Loitering munitions: each target gets what it takes and no more.
    fn dive(&mut self, owner: usize, darts: Vec<EntityId>, post: Option<P>, only: Option<&BTreeSet<EntityId>>) {
        let team = self.players[owner].team;
        let mut sent: BTreeMap<EntityId, i64> = BTreeMap::new();
        for e in self.entities.values().filter(|e| e.owner == owner && munition(e)) {
            if let Order::Attack { target } = e.order {
                *sent.entry(target).or_default() += 1;
            }
        }
        let mut idle: Vec<EntityId> = darts.into_iter().filter(|id| !matches!(self.entities[id].order, Order::Attack { .. })).collect();
        while let Some(&first) = idle.first() {
            let e = &self.entities[&first];
            let price = def(e)["cost"].as_f64().unwrap_or(250.0) * self.scale(owner, def(e));
            let best = self
                .entities
                .values()
                .filter(|t| t.hp > 0 && t.inside.is_none() && only.is_none_or(|o| o.contains(&t.id)) && self.players[t.owner].team != team && e.spec.can_hit(t) && self.sees(team, t) && gap((t.x, t.z), (e.x, e.z)) < 60.0)
                .filter_map(|t| {
                    let tank = t.spec.class == UnitClass::HeavyVehicle;
                    let top = i64::from(if tank { e.spec.top_milli } else { 1000 });
                    let hit = i64::from(e.spec.damage) * i64::from(damage_multiplier_milli(e.spec.damage_kind, t.spec.class)) / 1000 * top / 1000;
                    // One more if active protection will stop the first.
                    let aps = i64::from(super::doctrine::hit_mods(&[], e, t, e.spec.damage_kind, self.tick).aps);
                    let need = (i64::from(t.hp) + hit - 1) / hit.max(1) + aps - sent.get(&t.id).copied().unwrap_or(0);
                    let worth = def(t)["cost"].as_f64().unwrap_or(0.0);
                    // Some won't get through whatever can shoot them down.
                    let flak = self
                        .entities
                        .values()
                        .filter(|g| self.players[g.owner].team != team && g.hp > 0 && g.spec.aa && gap((g.x, g.z), (t.x, t.z)) < f64::from(g.spec.range_milli) / 1000.0 && self.sees(team, g))
                        .count();
                    let need = need + (need * flak.min(6) as i64 + 2) / 4;
                    if hit <= 0 || need <= 0 || need as usize > idle.len() || worth < price * need as f64 * if tank { 0.9 } else { 1.3 } {
                        return None;
                    }
                    Some((worth / (price * need as f64), t.id, need))
                })
                .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
            let Some((_, target, need)) = best else { break };
            for id in idle.drain(..need as usize) {
                self.tell(id, Order::Attack { target });
            }
            sent.insert(target, sent.get(&target).copied().unwrap_or(0) + need);
        }
        let Some(post) = post else { return };
        for id in idle {
            let e = &self.entities[&id];
            if gap((e.x, e.z), post) > 14.0 {
                let (x, z) = self.spread(id, post, 9.0);
                self.tell(id, Order::Move { x, z });
            }
        }
    }

    /// Full Autonomy: step out from under a shell that is on its way.
    fn sidestep(&mut self, owner: usize) {
        let tick = self.tick;
        let team = self.players[owner].team;
        let falling: Vec<(P, f64)> = self
            .rounds
            .iter()
            .filter(|r| r.team != team && !r.home && r.lands > tick + 6 && r.lands < tick + 3 * TPS / 2)
            .map(|r| (r.to, f64::from(r.splash) / 1000.0 + 1.0))
            .collect();
        if falling.is_empty() {
            return;
        }
        let moves: Vec<(EntityId, P)> = self
            .entities
            .values()
            .filter(|e| {
                e.owner == owner
                    && e.kind == EntityKind::Unit
                    && e.inside.is_none()
                    && e.emp_ticks == 0
                    && tick >= e.dodge_at
                    && !airborne(e)
                    && def(e)["auton"].is_array()
                    && (e.mission.is_some() || matches!(e.order, Order::Idle))
            })
            .filter_map(|e| {
                let (at, r) = falling.iter().find(|(p, r)| gap(*p, (e.x, e.z)) < *r)?;
                let away = if gap(*at, (e.x, e.z)) < 0.5 { (at.0 + 1000, at.1) } else { (e.x, e.z) };
                Some((e.id, toward(*at, away, r + 3.0)))
            })
            .collect();
        for (id, (x, z)) in moves {
            let (x, z) = self.place(id, (x, z));
            self.tell(id, Order::Move { x, z });
            if let Some(e) = self.entities.get_mut(&id) {
                e.dodge_at = tick + 8 * TPS;
            }
        }
    }

    /// Humanoid on its own: oil first, then a building to shoot from.
    pub(crate) fn nest(&mut self, id: EntityId) {
        let e = &self.entities[&id];
        let (owner, here) = (e.owner, (e.x, e.z));
        let team = self.players[owner].team;
        let seen: Vec<(f64, P)> = self
            .entities
            .values()
            .filter(|t| t.kind == EntityKind::Unit && t.hp > 0 && t.spec.damage > 0 && self.players[t.owner].team != team && t.inside.is_none() && self.sees(team, t))
            .map(|t| (gap((t.x, t.z), here), (t.x, t.z)))
            .collect();
        let close = seen.iter().map(|s| s.0).fold(9e9, f64::min);
        let intel = self.fleets.get(&owner).map(|f| &f.intel);
        let quiet = |p: P| intel.is_none_or(|i| self.guards(i, p, 40 * TPS).is_empty());
        let site = self
            .objectives
            .iter()
            .filter(|o| o.kind.flagged() && o.owner.is_none_or(|p| self.players[p].team != team) && quiet((o.x, o.z)))
            .filter(|o| !self.entities.values().any(|u| u.id != id && u.owner == owner && matches!(u.order, Order::Capture { objective } if objective == o.id)))
            // A refinery pays for a long walk.
            .map(|o| (gap((o.x, o.z), here) * if o.kind == ObjectiveKind::Refinery { 0.45 } else { 1.0 }, o.id))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some(inside) = e.inside {
            let Some(b) = self.entities.get(&inside).filter(|b| b.kind == EntityKind::Building) else { return };
            // Out before it comes down, or for oil close by, or to move up
            // when nothing has come past for a while.
            let failing = b.hp * 100 < b.spec.hp * 35;
            let bored = e.fired_at.is_none_or(|t| self.tick - t > 60 * TPS) && (self.tick / 15 + u64::from(id)) % 180 == 0;
            let oil = site.is_some_and(|s| s.0 < 60.0);
            if failing || (close > 45.0 && (oil || bored)) {
                self.unload(owner, inside, Some(id)).ok();
            }
            return;
        }
        // Too close for a rifle this long: back off.
        if close < 13.0 && self.tick >= e.dodge_at {
            let from = seen.iter().min_by(|a, b| a.0.total_cmp(&b.0)).map_or(here, |s| s.1);
            let (x, z) = toward(from, here, 28.0);
            let (x, z) = self.clear_spot(x, z, true);
            self.tell(id, Order::Move { x, z });
            if let Some(e) = self.entities.get_mut(&id) {
                e.dodge_at = self.tick + 7 * TPS;
            }
            return;
        }
        match e.order {
            Order::Attack { .. } | Order::Enter { .. } | Order::Capture { .. } | Order::Build { .. } => return,
            Order::Move { .. } if self.tick < e.dodge_at => return,
            _ if e.sweep.is_some() => return,
            _ => {}
        }
        if let Some((_, objective)) = site.filter(|s| s.0 < 160.0) {
            let e = self.entities.get_mut(&id).expect("live");
            e.order = Order::Capture { objective };
            e.path.clear();
            e.path_target = None;
            return;
        }
        // Look for a window facing the enemy, two to a building.
        let home = self.hq_at(owner);
        let foe = (0..self.players.len())
            .filter(|&p| self.players[p].team != team && !self.players[p].defeated)
            .filter_map(|p| self.starts.get(p).copied())
            .min_by(|a, b| gap(*a, home).total_cmp(&gap(*b, home)));
        let Some(foe) = foe else { return };
        let focus = toward(home, foe, gap(home, foe) * 0.42);
        let taken = |c: EntityId| self.entities.values().filter(|u| u.owner == owner && (u.inside == Some(c) || matches!(u.order, Order::Enter { target } if target == c))).count();
        let mut spots: Vec<(f64, EntityId)> = Vec::new();
        for c in self.civ.iter().filter_map(|s| s.vacant.as_deref()).chain(self.entities.values().filter(|b| b.owner == owner && b.kind == EntityKind::Building && b.construction.is_none())) {
            let d = def(c);
            if d["gar"].as_f64().unwrap_or(0.0) <= 0.0 || json_truthy(&d["work"]) || c.hp * 100 < c.spec.hp * 45 {
                continue;
            }
            let at = (c.x, c.z);
            let far = gap(at, here);
            if far > 110.0 || taken(c.id) >= 2 || !quiet(at) {
                continue;
            }
            spots.push((gap(at, focus) + far * 0.5 - if json_truthy(&d["tall"]) { 12.0 } else { 0.0 }, c.id));
        }
        spots.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for (_, c) in spots.into_iter().take(3) {
            if self.order_enter(owner, &[id], c).is_ok() {
                return;
            }
        }
        // Nothing to climb into: dig in where the building would have been.
        if matches!(self.entities[&id].order, Order::Idle) && self.entities[&id].dig.trench.is_none() && gap(here, focus) > 24.0 {
            let (x, z) = self.spread(id, focus, 14.0);
            self.tell(id, Order::AttackMove { x, z });
        }
    }

    /// Reconnaissance: hover by the strike group's target, or tour the map.
    pub(crate) fn scout(&mut self, id: EntityId) {
        let e = &self.entities[&id];
        let (owner, team) = (e.owner, self.players[e.owner].team);
        let first = self.entities.values().find(|u| u.owner == owner && u.mission.as_ref().is_some_and(|m| m.doc == "scout")).map(|u| u.id);
        let op = self.fleets.get(&owner).and_then(|f| f.ops.iter().find(|o| !o.defend && o.phase != Phase::Back));
        let safe = |p: P| self.cover_at(team, p.0, p.1, true) == 0;
        if let Some(o) = op.filter(|_| first == Some(id)) {
            let p = toward(o.at, o.stage, 16.0);
            let (x, z) = if safe(p) { p } else { o.stage };
            self.tell(id, Order::Move { x, z });
            return;
        }
        let posts: Vec<P> = self
            .objectives
            .iter()
            .map(|o| (o.x, o.z))
            .chain((0..self.players.len()).filter(|&p| self.players[p].team != team && !self.players[p].defeated).filter_map(|p| self.starts.get(p).copied()))
            .chain(self.piles.iter().filter(|p| p.amount > 0).map(|p| (p.x, p.z)))
            .collect();
        if posts.is_empty() {
            return;
        }
        let turn = (self.tick / (18 * TPS)) as usize + id as usize * 5;
        let home = self.hq_at(owner);
        // A base with air defenses is watched from outside their reach.
        let spot = (0..posts.len()).map(|k| posts[(turn + k) % posts.len()]).find_map(|p| [0.0, 26.0, 44.0].iter().map(|m| toward(p, home, *m)).find(|p| safe(*p)));
        if let Some((x, z)) = spot {
            self.tell(id, Order::Move { x, z });
        }
    }

    /// Damage already on its way to each target from `owner`'s robots.
    pub(crate) fn spoken_for(&self, snapshot: &Entities) -> BTreeMap<(usize, EntityId), i64> {
        let smart: Vec<bool> = (0..self.players.len()).map(|p| self.smart(p)).collect();
        let mut out = BTreeMap::new();
        if !smart.contains(&true) {
            return out;
        }
        for e in snapshot.values().filter(|e| smart[e.owner] && e.kind == EntityKind::Unit) {
            if let Order::Attack { target } = e.order {
                if let Some(t) = snapshot.get(&target) {
                    // Three seconds of its fire, at least one shot.
                    let w = e.spec.armed_for(t, 0);
                    let shot = f64::from(w.damage) * f64::from(damage_multiplier_milli(w.damage_kind, t.spec.class)) / 1000.0;
                    *out.entry((e.owner, target)).or_default() += (dps(e, t) * 3.0).max(shot) as i64;
                }
            }
        }
        out
    }
}
