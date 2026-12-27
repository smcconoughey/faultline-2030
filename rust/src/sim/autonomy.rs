//! Autonomous units (`auton` in data.js: Fury, Altius, Lightning, Wolf,
//! Hive): the player paints a zone and picks a doctrine, and the unit flies
//! or drives its own sorties. Bandwidth from relays and command buildings
//! limits how many can run; past the cap they hold at home. `autoThink`,
//! `homeOf`, `coverAt`, `strikeVal` and the `mission` command in sim.js.

use crate::data::Look;
use super::abilities::unit_def;
use super::aircraft::{is_fixed_wing, is_jet};
use super::{Entity, EntityId, EntityKind, Game, GameError, GameEvent, Order, TICKS_PER_SECOND};
use serde::{Deserialize, Serialize};

const TPS: u64 = TICKS_PER_SECOND as u64;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Mission {
    pub x: i32,
    pub z: i32,
    /// Doctrine id from `autonomousOrders` (escort, raid, hunt, swarm, strike, dead, sead).
    pub doc: String,
    /// Zone radius in milli-units (0 for map-wide).
    pub r: i32,
}

fn catalog() -> &'static crate::data::GameCatalog {
    crate::data::GameCatalog::embedded()
}
fn tagged(d: &serde_json::Value, tag: &str) -> bool {
    d["tags"]
        .as_array()
        .is_some_and(|t| t.iter().any(|v| v == tag))
}
/// A tech building that is also the faction's drone works (Ashfall Front
/// Drone Workshop): autonomous strikes go for it like a relay.
fn droneshop(d: &serde_json::Value) -> bool {
    d["f"]
        .as_str()
        .and_then(super::Faction::from_key)
        .is_some_and(|f| f.has_trait("droneshop"))
}

fn truthy(v: &serde_json::Value) -> bool {
    match v {
        serde_json::Value::Bool(b) => *b,
        serde_json::Value::Number(n) => n.as_f64() != Some(0.0),
        serde_json::Value::Null => false,
        _ => true,
    }
}
fn dist(ax: i32, az: i32, bx: i32, bz: i32) -> f64 {
    crate::sim::exact_hypot(f64::from(ax - bx) / 1000.0, f64::from(az - bz) / 1000.0)
}
/// Air defense: SAM sites and anything whose weapon only shoots aircraft.
fn is_ad(d: &serde_json::Value) -> bool {
    d["role"] == "aa" || (d["w"]["aa"] == true && d["w"]["ag"] == false)
}

/// A drone carrier on wheels (the Hive Truck). It has to drive to its zone,
/// where the Jiu Tian circles over it.
pub fn is_hive_truck(e: &Entity) -> bool {
    e.kind == EntityKind::Unit && unit_def(e).is_some_and(|d| d["hive"].is_object() && d["fly"] != true)
}

/// Standing order `doc` around a point.
pub(crate) fn mission(doc: &str, at: (i32, i32)) -> Option<Mission> {
    let r = catalog().raw()["autonomousOrders"][doc]["r"]
        .as_f64()
        .unwrap_or(20.0);
    Some(Mission {
        x: at.0,
        z: at.1,
        doc: doc.into(),
        r: (r * 1000.0) as i32,
    })
}

impl Entity {
    /// Set off for the zone; `Game::hive` stops the truck once it has
    /// something to launch at.
    fn drive_hive(&mut self, x: i32, z: i32) {
        self.order = Order::AttackMove { x, z };
        self.resume = None;
        self.leash = None;
        self.stuck = 0;
        self.stuck_tries = 0;
        self.path.clear();
        self.path_index = 0;
        self.path_target = None;
        self.path_retry = 0;
    }

    /// A direct order to a Hive Truck: its zone comes along to where it was
    /// sent (or stopped), so it neither turns back nor stops launching.
    /// `foe` is where the target of an attack order stands: with no gun of its
    /// own, the truck drives that way until its drones reach.
    pub(super) fn rezone_hive(&mut self, foe: Option<(i32, i32)>) {
        if let Some((x, z)) = foe {
            self.order = Order::AttackMove { x, z };
        }
        let at = match self.order {
            Order::Move { x, z } | Order::AttackMove { x, z } | Order::Guard { x, z, .. } => (x, z),
            _ => (self.x, self.z),
        };
        let doc = self.mission.take().map_or_else(|| "swarm".into(), |m| m.doc);
        self.mission = mission(&doc, at);
    }
}

impl Game {
    /// Bandwidth a player has for autonomous units, and what they use.
    pub fn bandwidth(&self, owner: usize) -> (i32, i32) {
        let mut cap = if self.players[owner].upgrades.contains("u_c_replicator") {
            4
        } else {
            0
        } + self.force(owner)["bw"].as_i64().unwrap_or(0) as i32;
        let mut used = 0;
        for e in self.entities.values().filter(|e| e.owner == owner) {
            let Some(d) = unit_def(e) else { continue };
            let bw = d.look("bw").as_f64().unwrap_or(0.0) as i32;
            if e.kind == EntityKind::Building {
                if e.construction.is_none() && e.emp_ticks == 0 {
                    cap += bw;
                }
                for it in &e.production {
                    used += catalog()
                        .unit(&it.unit_id)
                        .and_then(|u| u.look("bw").as_f64())
                        .unwrap_or(0.0) as i32;
                }
            } else {
                used += bw;
            }
        }
        // A network needs electricity.
        if self.players[owner].low_power && self.smart(owner) {
            cap /= 2;
        }
        (cap, used)
    }

    /// Paint a zone for autonomous units.
    pub(crate) fn order_mission(
        &mut self,
        owner: usize,
        ids: &[EntityId],
        doc: &str,
        x: i32,
        z: i32,
    ) -> Result<(), GameError> {
        let d = &catalog().raw()["autonomousOrders"][doc];
        if !self.doc_open(owner, doc) {
            return Err(GameError::InvalidCommand);
        }
        let lim = self.half_extent_milli - 8000;
        let (x, z) = (x.clamp(-lim, lim), z.clamp(-lim, lim));
        let r = (d["r"].as_f64().unwrap_or(0.0) * 1000.0) as i32;
        let mut any = false;
        for id in ids {
            let Some(e) = self.entities.get_mut(id) else {
                continue;
            };
            let ok = unit_def(e).is_some_and(|u| {
                u["auton"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|v| v == doc))
            });
            if e.owner == owner && ok {
                e.mission = Some(Mission {
                    x,
                    z,
                    doc: doc.into(),
                    r,
                });
                e.fixing = false;
                if is_hive_truck(e) {
                    e.drive_hive(x, z);
                }
                any = true;
            }
        }
        if any {
            self.events.push(GameEvent::MissionSet {
                owner,
                doc: doc.into(),
                x,
                z,
            });
            Ok(())
        } else {
            Err(GameError::InvalidCommand)
        }
    }

    /// Enemy guns that cover a point (`coverAt`): air defense for flyers,
    /// ground-firing buildings otherwise.
    pub(super) fn cover_at(&self, team: u8, x: i32, z: i32, air: bool) -> usize {
        self.entities
            .values()
            .filter(|t| {
                if self.players[t.owner].team == team
                    || dist(t.x, t.z, x, z) > 44.0
                    || !self.sees(team, t)
                {
                    return false;
                }
                let Some(d) = unit_def(t) else { return false };
                let w = &d["w"];
                if w.is_null() {
                    return false;
                }
                let reach = w["range"].as_f64().unwrap_or(0.0) + 3.0;
                let fires = if air {
                    truthy(&w["aa"])
                } else {
                    w["ag"] != false && t.kind == EntityKind::Building
                };
                fires && dist(t.x, t.z, x, z) < reach
            })
            .count()
    }

    /// What keeps a base standing (`strikeVal`).
    pub(super) fn strike_value(&self, team: u8, t: &Entity) -> f64 {
        let Some(d) = unit_def(t) else { return 0.0 };
        if truthy(&d["bait"]) {
            return 5.0;
        }
        if t.kind == EntityKind::Unit {
            return if tagged(d, "arty") {
                2.5
            } else if is_ad(d) || truthy(&d["radar"]) {
                3.0
            } else {
                0.0
            };
        }
        let _ = team;
        let role = d["role"].as_str().unwrap_or("");
        if role == "power" {
            5.0
        } else if is_ad(d) || truthy(&d["pd"]) {
            4.0
        } else if truthy(&d["cbr"]) || role == "relay" || (role == "tech" && droneshop(d)) {
            4.0
        } else if role == "depot" {
            2.0
        } else if !d["w"].is_null() {
            2.0
        } else {
            0.0
        }
    }

    fn home_of(&self, e: &Entity) -> (i32, i32) {
        if super::naval::is_naval(e) {
            let yard = self.entities.values().find(|b| {
                b.owner == e.owner && b.kind == EntityKind::Building && b.construction.is_none() && unit_def(b).is_some_and(super::naval::is_yard)
            });
            return yard.and_then(|b| self.dock_of(b.id)).unwrap_or((e.x, e.z));
        }
        let fly = unit_def(e).is_some_and(|d| d["fly"] == true);
        let role = if fly {
            "airfield"
        } else if self.smart(e.owner) {
            "factory"
        } else {
            "wolfbay"
        };
        self.entities
            .values()
            .filter(|b| {
                b.owner == e.owner && b.kind == EntityKind::Building && b.construction.is_none()
            })
            .filter_map(|b| {
                let r = unit_def(b)?["role"].as_str()?;
                (r == role || r == "hq").then(|| {
                    (
                        dist(b.x, b.z, e.x, e.z) + if r == role { 0.0 } else { 60.0 },
                        b,
                    )
                })
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, b)| {
                let r = unit_def(b).and_then(|d| d["deep"].as_f64().or(d["size"].as_f64())).unwrap_or(3.0);
                (b.x, b.z + ((r + 6.0) * 1000.0) as i32)
            })
            .or_else(|| self.starts.get(e.owner).copied())
            .unwrap_or((e.x, e.z))
    }

    /// Every half second for each autonomous unit.
    pub(crate) fn update_autonomy(&mut self) {
        let tick = self.tick;
        let ids: Vec<EntityId> = self
            .entities
            .values()
            .filter(|e| {
                e.kind == EntityKind::Unit
                    && (tick + u64::from(e.id)) % 15 == 0
                    && unit_def(e).is_some_and(|d| d["auton"].is_array())
            })
            .map(|e| e.id)
            .collect();
        if ids.is_empty() {
            return;
        }
        let mut caps = std::collections::BTreeMap::new();
        let mut spare: std::collections::BTreeMap<usize, Vec<EntityId>> = Default::default();
        for id in ids {
            let Some(e) = self.entities.get(&id) else {
                continue;
            };
            if e.inside.is_some() {
                if e.mission.as_ref().is_some_and(|m| m.doc == "nest") {
                    self.nest(id);
                }
                continue;
            }
            let owner = e.owner;
            let cap = *caps.entry(owner).or_insert_with(|| self.bandwidth(owner).0);
            // A networked force links its most valuable units first.
            if self.smart(owner) {
                let stall = spare.entry(owner).or_insert_with(|| self.unlinked(owner, cap)).contains(&id);
                self.think(id, stall);
                continue;
            }
            // Bandwidth goes to the oldest units first.
            let use_: i32 = self
                .entities
                .values()
                .filter(|u| u.owner == owner && u.kind == EntityKind::Unit && u.id <= id)
                .map(|u| unit_def(u).and_then(|d| d["bw"].as_f64()).unwrap_or(0.0) as i32)
                .sum();
            let stall = use_ > cap;
            self.think(id, stall);
        }
    }

    /// The cheapest units past the bandwidth cap.
    fn unlinked(&self, owner: usize, cap: i32) -> Vec<EntityId> {
        let n = |d: &serde_json::Value, k: &str| d[k].as_f64().unwrap_or(0.0) as i32;
        let mut all: Vec<(i32, i32, EntityId)> = self
            .entities
            .values()
            .filter(|u| u.owner == owner && u.kind == EntityKind::Unit)
            .filter_map(|u| unit_def(u).map(|d| (-n(d, "cost"), n(d, "bw"), u.id)))
            .filter(|u| u.1 > 0)
            .collect();
        all.sort_unstable_by_key(|u| (u.0, u.2));
        let mut used = 0;
        all.into_iter()
            .filter(|u| {
                used += u.1;
                used > cap
            })
            .map(|u| u.2)
            .collect()
    }

    fn think(&mut self, id: EntityId, stall: bool) {
        let e = self.entities.get(&id).expect("live");
        let d = unit_def(e).expect("auton def");
        let team = self.players[e.owner].team;
        let jet = is_jet(e);
        let fw = is_fixed_wing(e);
        let fly = d["fly"] == true;
        let (hx, hz) = self.home_of(e);
        // A ship with no yard has nowhere to put in.
        let adrift = super::naval::is_naval(e) && (hx, hz) == (e.x, e.z);
        let ms = e.mission.clone();
        let smart = self.smart(e.owner);
        // Jammed or spoofed, a networked force's aircraft fly home and its
        // robots carry on with their last order.
        let cut = smart && e.tac.spoof_until > self.tick && !self.shielded(e);
        // Robots don't quit a fight they are winning over a few holes, or
        // sit in the workshop while it is being overrun.
        let quit = if smart && fw { 7 } else if smart && self.ahead(e) { 2 } else { 4 };
        let pressed = (smart && !fly && e.fixing && dist(e.x, e.z, hx, hz) < 45.0)
            .then(|| self.nearest_foe(e, (hx, hz), 45.0))
            .flatten();
        let hold = |e: &mut Entity| {
            if jet {
                if !e.parked {
                    e.order = Order::Idle;
                }
            } else if fw {
                e.order = Order::Idle;
                e.orbit = Some((hx, hz + 8000));
            } else if dist(e.x, e.z, hx, hz) > 9.0 && !matches!(e.order, Order::Move { .. }) {
                e.order = Order::Move { x: hx, z: hz };
                e.path.clear();
                e.path_target = None;
            }
        };
        let e = self.entities.get_mut(&id).expect("live");
        e.stall = stall;
        if cut || (stall && !smart) {
            if fly || !smart {
                hold(e);
            }
            return;
        }
        let Some(ms) = ms else {
            if !smart {
                if fly {
                    hold(e);
                }
            } else if jet && e.parked && e.ammo < e.max_ammo {
                // Flown by hand; back on its pad it rejoins the strike plan.
                e.mission = mission("fleet", (e.x, e.z));
            } else if fw {
                self.scramble(id, jet);
            }
            return;
        };
        // Repairs: jets rearm at their pad, the rest pull back home.
        if jet {
            if e.parked {
                if e.ammo < e.max_ammo || e.hp * 10 < e.spec.hp * 8 {
                    return;
                }
            } else if e.hp * 10 < e.spec.hp * 6 {
                e.order = Order::Idle;
                return;
            }
        } else if e.fixing {
            if adrift || e.hp * 100 >= e.spec.hp * 95 {
                e.fixing = false;
            } else {
                match pressed {
                    None => hold(e),
                    Some((x, z)) if !matches!(e.order, Order::Attack { .. } | Order::AttackMove { .. }) => {
                        e.order = Order::AttackMove { x, z };
                        e.path.clear();
                        e.path_target = None;
                    }
                    _ => {}
                }
                if dist(e.x, e.z, hx, hz) < 22.0 {
                    e.hp = (e.hp + e.spec.hp * if smart { 2 } else { 3 } / 100).min(e.spec.hp);
                }
                return;
            }
        } else if e.hp * 10 < e.spec.hp * quit && !adrift {
            e.fixing = true;
            hold(e);
            return;
        }
        let (ex, ez, owner) = (e.x, e.z, e.owner);
        // The network moves these (see `fleet.rs`).
        match ms.doc.as_str() {
            "nest" => return self.nest(id),
            "scout" => return self.scout(id),
            "fleet" if !fw => return,
            _ => {}
        }
        // Hive: launches micro-drones at whatever is in sight.
        if d["hive"].is_object() {
            self.hive(id, team, &ms, d);
            return;
        }
        let strike = matches!(ms.doc.as_str(), "strike" | "sead" | "dead");
        let esc = ms.doc == "escort";
        let hold_zone = ms.doc == "hold";
        let fleet = ms.doc == "fleet";
        let mut cx = ms.x;
        let mut cz = ms.z;
        let mut r = f64::from(ms.r) / 1000.0 * if esc && fly { 2.0 } else { 1.0 };
        if ms.doc == "dead" || fleet {
            r = 1e6;
        }
        let fights = e.spec.aa;
        let watch = self.overwatch(owner, (hx, hz));
        if fleet {
            if let Some(target) = self.raid_target(id) {
                let e = self.entities.get_mut(&id).expect("live");
                if !matches!(e.order, Order::Attack { target: t } if t == target) {
                    e.order = Order::Attack { target };
                    e.resume = None;
                    e.leash = None;
                }
                return;
            }
            if !jet {
                (cx, cz) = if self.air_risk(owner, (ex, ez), watch, fights) { (hx, hz) } else { watch };
                r = 60.0;
            }
        }
        if esc {
            let near = self
                .entities
                .values()
                .filter(|u| {
                    u.owner == owner
                        && u.kind == EntityKind::Unit
                        && u.inside.is_none()
                        && unit_def(u).is_some_and(|ud| {
                            !ud["w"].is_null()
                                && ud["auton"].is_null()
                                && ud["auto"].is_null()
                                && ud["role"].is_null()
                                && ud["jet"].is_null()
                        })
                })
                .map(|u| (dist(u.x, u.z, ms.x, ms.z), u.x, u.z))
                .filter(|(dd, _, _)| *dd < 60.0)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, x, z)) = near {
                cx = x;
                cz = z;
            }
        }
        // Bombs go in under air defenses only as a flight, two to a site.
        let bold = if fleet && jet { self.wing(owner) as f64 / 2.0 } else { 0.0 };
        let e = &self.entities[&id];
        let mut best: Option<(f64, EntityId)> = None;
        for t in self.entities.values() {
            if t.hp <= 0 || t.inside.is_some() || self.players[t.owner].team == team {
                continue;
            }
            let Some(td) = unit_def(t) else { continue };
            // Strikes plan from buildings ever seen; everything else needs eyes on.
            let known = if (strike || fleet) && t.kind == EntityKind::Building {
                self.explored(team, t.x, t.z) && !self.hidden(team, t)
            } else {
                self.sees(team, t)
            };
            if !known
                || dist(t.x, t.z, cx, cz)
                    > r + if strike {
                        td["r"].as_f64().unwrap_or(1.0)
                    } else {
                        0.0
                    }
            {
                continue;
            }
            let hittable = e.spec.can_hit(t);
            if !hittable {
                continue;
            }
            let role = td["role"].as_str().unwrap_or("");
            let cost = td["cost"].as_f64().unwrap_or(0.0);
            let armed = !td["w"].is_null();
            let mut v = if truthy(&td["bait"]) {
                5.0
            } else if esc || hold_zone {
                if armed {
                    2.0 + cost / 1000.0
                } else {
                    0.5
                }
            } else if fleet {
                // Enemy aircraft over us or the strike group first, then what
                // a base runs on, then the rest of it.
                let v = if super::airborne(t) && armed {
                    if dist(t.x, t.z, hx, hz) < 90.0 || dist(t.x, t.z, watch.0, watch.1) < 60.0 { 7.0 } else { 0.0 }
                } else if t.kind == EntityKind::Building && !truthy(&td["obst"]) && !truthy(&td["soft"]) {
                    self.strike_value(team, t).max(super::fleet::prize(t) * 0.8)
                } else if role == "hauler" || role == "builder" {
                    4.0
                } else {
                    self.strike_value(team, t)
                };
                if v == 0.0 || self.finished_off(id, t) {
                    continue;
                }
                v
            } else if ms.doc == "hunt" {
                if td["armor"] == "inf" {
                    continue;
                }
                if role == "hauler" {
                    6.0
                } else {
                    cost / 400.0
                }
            } else if matches!(ms.doc.as_str(), "sead" | "dead") {
                // Air defenses first, then guns and garrisons.
                if is_ad(td) || truthy(&td["pd"]) {
                    6.0
                } else if t.kind == EntityKind::Building && armed {
                    3.0
                } else {
                    continue;
                }
            } else if strike {
                let v = self.strike_value(team, t);
                if v == 0.0 {
                    continue;
                }
                v
            } else if role == "hauler" || role == "builder" {
                6.0
            } else if role == "power" || role == "depot" || tagged(td, "arty") {
                3.0
            } else if t.kind == EntityKind::Building && !armed {
                1.5
            } else if armed {
                0.4
            } else {
                1.0
            };
            if strike {
                v /= 1.0 + 0.25 * self.cover_at(team, t.x, t.z, fly) as f64;
            } else if fleet {
                let risk = self.air_threat(owner, (ex, ez), (t.x, t.z), fights);
                if risk > bold {
                    continue;
                }
                // The sites themselves first, so the rest can follow.
                if risk > 0.0 {
                    v = if is_ad(td) { 6.0 } else { v * 0.6 };
                }
                if self.assault_at(owner, (t.x, t.z)) {
                    v *= 1.6;
                }
            } else if !esc && !hold_zone {
                let n = self.cover_at(team, t.x, t.z, fly);
                if n > 1 {
                    continue;
                }
                if n == 1 {
                    v *= 0.15;
                }
            }
            v /= 1.0 + dist(t.x, t.z, ex, ez) / 60.0;
            if v > best.map_or(0.05, |b| b.0) {
                best = Some((v, t.id));
            }
        }
        let e = self.entities.get_mut(&id).expect("live");
        if let Some((_, target)) = best {
            if !matches!(e.order, Order::Attack { target: t } if t == target) {
                e.order = Order::Attack { target };
                e.resume = None;
                e.leash = None;
            }
            return;
        }
        if jet {
            if e.parked {
                if e.sortie_at <= self.tick {
                    e.sortie_at = self.tick + 40 * TPS;
                    e.order = Order::Move { x: cx, z: cz };
                }
            } else if !matches!(e.order, Order::Move { .. }) {
                e.order = Order::Move { x: cx, z: cz };
            }
        } else if fw {
            e.order = Order::Idle;
            e.orbit = Some((cx, cz));
        } else if matches!(e.order, Order::Attack { .. })
            || dist(e.x, e.z, cx, cz) > if esc { 8.0 } else { r * 0.5 }
        {
            let (dx, dz) = super::ai::DIRS[(id as usize % 8) * 4];
            let (tx, tz) = (cx + (dx * 4500.0) as i32, cz + (dz * 4500.0) as i32);
            if !matches!(e.order, Order::AttackMove { x, z } if dist(x, z, tx, tz) < 6.0) {
                e.order = Order::AttackMove { x: tx, z: tz };
                e.path.clear();
                e.path_target = None;
            }
        }
    }

    /// An aircraft with no standing order turns out while the base is being
    /// raided, and goes back to where it was once the raid is over.
    fn scramble(&mut self, id: EntityId, jet: bool) {
        let e = &self.entities[&id];
        let owner = e.owner;
        let post = self.fleets.get(&owner).and_then(|f| f.posts.get(&id)).map(|p| p.0);
        if post.is_none() && !matches!(e.order, Order::Idle) {
            return;
        }
        let fit = !jet || e.ammo > 0 && e.hp * 10 > e.spec.hp * 5;
        let target = if fit { self.raid_target(id) } else { None };
        let (Some(f), Some(e)) = (self.fleets.get_mut(&owner), self.entities.get_mut(&id)) else { return };
        if let Some(target) = target {
            f.posts.entry(id).or_insert((e.orbit.unwrap_or((e.x, e.z)), false));
            if !matches!(e.order, Order::Attack { target: t } if t == target) {
                e.order = Order::Attack { target };
                e.resume = None;
                e.leash = None;
            }
        } else if let Some(post) = post {
            f.posts.remove(&id);
            e.order = Order::Idle;
            e.orbit = Some(post).filter(|_| !jet);
        }
    }

    /// Others of ours already have enough on the way to kill `t`.
    pub(super) fn finished_off(&self, id: EntityId, t: &Entity) -> bool {
        let owner = self.entities[&id].owner;
        let coming: i64 = self
            .entities
            .values()
            .filter(|u| u.id != id && u.owner == owner && matches!(u.order, Order::Attack { target } if target == t.id))
            .map(|u| {
                let w = u.spec.armed_for(t, 0);
                i64::from(w.damage) * i64::from(super::damage_multiplier_milli(w.damage_kind, t.spec.class)) / 1000 * i64::from(u.ammo.max(1))
            })
            .sum();
        // Flares and jinking waste missiles, so aircraft get a second plane.
        coming >= i64::from(t.hp) * if super::airborne(t) { 2 } else { 1 }
    }

    /// The Hive: every few seconds it launches a micro-drone at a target in sight.
    fn hive(&mut self, id: EntityId, team: u8, ms: &Mission, d: &'static serde_json::Value) {
        let e = &self.entities[&id];
        let (ex, ez, owner) = (e.x, e.z, e.owner);
        let targets: Vec<(f64, EntityId)> = self
            .entities
            .values()
            .filter(|t| {
                t.hp > 0
                    && t.inside.is_none()
                    && self.players[t.owner].team != team
                    && self.sees(team, t)
                    && dist(t.x, t.z, ex, ez) < 62.0
            })
            .filter(|t| unit_def(t).is_none_or(|td| td["role"] != "derrick"))
            .map(|t| {
                (
                    if ms.doc == "strike" {
                        self.strike_value(team, t)
                    } else {
                        1.0
                    },
                    t.id,
                )
            })
            .collect();
        let h = &d["hive"];
        let kid = h["id"].as_str().unwrap_or("m_micro").to_owned();
        let every = (h["every"].as_f64().unwrap_or(3.5) * 2.0) as u32; // in half seconds
        let max = h["max"].as_u64().unwrap_or(8) as usize;
        let alive = self
            .entities
            .values()
            .filter(|u| u.owner == owner && u.catalog_id.as_deref() == Some(kid.as_str()) && !self.edges.air.swarm.contains_key(&u.id))
            .count();
        let e = self.entities.get_mut(&id).expect("live");
        e.hive_t += 1;
        if is_hive_truck(e) {
            // A plain move is driven to the end, launching on the way. Headed
            // for a zone, the truck parks as soon as something is in reach and
            // goes on after 12 s (24 half seconds) with nothing to launch at.
            match e.order {
                Order::AttackMove { .. } if !targets.is_empty() => {
                    e.order = Order::Idle;
                    e.path.clear();
                    e.path_target = None;
                }
                Order::Idle if targets.is_empty() && e.hive_t >= 24 && dist(ex, ez, ms.x, ms.z) > f64::from(ms.r) / 2000.0 => {
                    e.hive_t = 0;
                    e.drive_hive(ms.x, ms.z);
                }
                _ => {}
            }
        } else {
            e.orbit = Some((ms.x, ms.z));
            e.order = Order::Idle;
        }
        if e.hive_t < every || alive >= max || targets.is_empty() {
            return;
        }
        e.hive_t = 0;
        let pick = targets
            .iter()
            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))
            .map(|t| t.1)
            .expect("non-empty");
        let target = if ms.doc == "strike" {
            pick
        } else {
            targets[(self.tick as usize / 15) % targets.len()].1
        };
        if let Some(spec) = super::UnitSpec::from_catalog(&kid) {
            if let Ok(m) =
                self.insert_entity(owner, EntityKind::Unit, ex, ez, spec, Some(kid), None)
            {
                if let Some(m) = self.entities.get_mut(&m) {
                    m.order = Order::Attack { target };
                }
            }
        }
    }
}
