//! Ashfall scrap and battlefield leftovers from sim.js:
//!
//! - wrecks: a ground vehicle worth $300 or more that is destroyed in combat
//!   leaves a wreck worth a quarter of its price for two minutes;
//! - salvage (`salv`): the BREM, Technical, Flak truck, T-55, Grad, Scud
//!   launcher and quad bike pick a wreck's value up by driving over it; an
//!   armed Ashfall salvager also bolts the scrap on, 12% more damage and
//!   health on its first and third wreck;
//! - scavenging (`scav`): militia gets 10% deadlier with each infantry kill,
//!   up to three;
//! - the saboteur's dead man's switch (`dms`): its charge goes off where it
//!   falls.

use serde::{Deserialize, Serialize};

use super::*;

const TPS: u64 = TICKS_PER_SECOND as u64;
const WRECK_SECS: u64 = 120;
/// Pick-up reach past the salvager's own radius, milli-units.
const REACH: i64 = 2400;

/// A destroyed vehicle that can be stripped for cash.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Wreck {
    pub id: u32,
    pub x: i32,
    pub z: i32,
    pub amount: i32,
    pub until: u64,
}

impl Game {
    /// After a unit is killed by an enemy: its wreck, and the killer's
    /// scavenging.
    pub(super) fn leave_wreck(&mut self, e: &Entity, killer: Option<EntityId>) {
        let Some(d) = abilities::unit_def(e) else {
            return;
        };
        if killer.is_none() || e.kind != EntityKind::Unit || airborne(e) || has_fly(d) {
            return;
        }
        let cost = d["cost"].as_f64().unwrap_or(0.0);
        if cost < 300.0
            || !d["tags"]
                .as_array()
                .is_some_and(|t| t.iter().any(|v| v == "veh"))
        {
            return;
        }
        self.round_seq = self.round_seq.wrapping_add(1);
        self.wrecks.push(Wreck {
            id: self.round_seq,
            x: e.x,
            z: e.z,
            amount: ((cost * 0.25 / 10.0).round() * 10.0) as i32,
            until: self.tick + WRECK_SECS * TPS,
        });
    }

    /// Militia scavenging: 10% more damage for each infantry kill, max 3.
    pub(super) fn scavenge(&mut self, shooter: EntityId, victim: &Entity) {
        if victim.spec.class != UnitClass::Infantry {
            return;
        }
        let Some(s) = self.entities.get_mut(&shooter) else {
            return;
        };
        if s.kind != EntityKind::Unit
            || s.tac.scav >= 3
            || !abilities::unit_def(s).is_some_and(|d| tactics::has(&d["scav"]))
        {
            return;
        }
        s.tac.scav += 1;
        s.spec.damage = s.spec.damage * 11 / 10;
        s.spec.secondary_damage = s.spec.secondary_damage * 11 / 10;
        self.events.push(GameEvent::Boosted { id: shooter });
    }

    /// The saboteur's charge goes off where it fell, unless it was inside.
    pub(super) fn dead_mans_switch(&mut self, e: &Entity) {
        if e.inside.is_some() {
            return;
        }
        let Some(dms) = abilities::unit_def(e)
            .map(|d| &d["dms"])
            .filter(|v| v.is_object())
        else {
            return;
        };
        let dmg = dms["dmg"].as_f64().unwrap_or(0.0) as i32;
        let r = (dms["splash"].as_f64().unwrap_or(0.0) * 1000.0) as i32;
        let team = self.players[e.owner].team;
        self.blast(e.x, e.z, r, dmg, DamageKind::Arty, team, 600);
        self.events.push(GameEvent::Blast {
            at: (e.x, e.z),
            r,
            kind: DamageKind::Arty,
        });
    }

    /// Wrecks rust away; salvagers driving over one cash it in.
    pub(super) fn update_salvage(&mut self) {
        let tick = self.tick;
        self.wrecks.retain(|w| w.amount > 0 && w.until > tick);
        if self.wrecks.is_empty() || tick % 3 != 0 {
            return;
        }
        let mut takes: Vec<(EntityId, usize)> = Vec::new();
        for e in self.entities.values() {
            if e.kind != EntityKind::Unit || e.inside.is_some() || e.hp <= 0 {
                continue;
            }
            let Some(d) = abilities::unit_def(e) else {
                continue;
            };
            if !tactics::has(&d["salv"]) {
                continue;
            }
            let reach = (d["r"].as_f64().unwrap_or(1.0) * 1000.0) as i64 + REACH;
            if let Some(i) = self.wrecks.iter().position(|w| {
                w.amount > 0
                    && distance_sq(w.x, w.z, e.x, e.z) < reach * reach
                    && !takes.iter().any(|t| t.1 == w.id as usize)
            }) {
                takes.push((e.id, self.wrecks[i].id as usize));
            }
        }
        for (id, wid) in takes {
            let Some(w) = self.wrecks.iter_mut().find(|w| w.id as usize == wid) else {
                continue;
            };
            let amount = std::mem::take(&mut w.amount);
            let at = (w.x, w.z);
            let Some(e) = self.entities.get_mut(&id) else {
                continue;
            };
            let owner = e.owner;
            let d = abilities::unit_def(e).expect("salvager");
            let mut boosted = false;
            if d["f"].as_str().and_then(super::Faction::from_key).is_some_and(|f| f.has_trait("scrap")) && tactics::has(&d["w"]) {
                e.tac.scrap = e.tac.scrap.saturating_add(1);
                if e.tac.scrap == 1 || e.tac.scrap == 3 {
                    e.spec.damage = e.spec.damage * 112 / 100;
                    e.spec.secondary_damage = e.spec.secondary_damage * 112 / 100;
                    let max = e.spec.hp * 112 / 100;
                    e.hp = (i64::from(e.hp) * i64::from(max) / i64::from(e.spec.hp.max(1))) as i32;
                    e.spec.hp = max;
                    boosted = true;
                }
            }
            self.players[owner].credits = self.players[owner].credits.saturating_add(amount);
            self.events.push(GameEvent::Salvaged {
                owner,
                by: id,
                at,
                amount,
            });
            if boosted {
                self.events.push(GameEvent::Boosted { id });
            }
        }
    }
}

fn has_fly(d: &serde_json::Value) -> bool {
    tactics::has(&d["fly"])
}
