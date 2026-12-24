//! What happens when something dies, ported from kill(), downed() and
//! updDowned() in sim.js:
//! - field revive: infantry that falls near a ready medic is only down; the
//!   medic gets them back up, wounded but keeping their rank,
//! - the Fallen event for Elite and Heroic units,
//! - Ashfall rubble: a lost building can be rebuilt on its rubble at half
//!   price and twice the speed for 150 s,
//! - Meridian's dark factories, which queue their own army once a tech
//!   building stands.

use serde::{Deserialize, Serialize};

use super::*;

/// Seconds between revives for one medic, and from falling to standing up.
const REVIVE_CD: u64 = 30;
const REVIVE_T: u64 = 4;
/// How long Ashfall rubble lasts.
const RUBBLE_SECS: u64 = 150;

/// An infantryman waiting for a medic.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Downed {
    pub unit_id: String,
    pub owner: usize,
    pub x: i32,
    pub z: i32,
    pub vet: u8,
    pub xp: u32,
    pub medic: EntityId,
    pub at: u64,
}

/// The rubble of an Ashfall building.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Rubble {
    pub owner: usize,
    pub building_id: String,
    pub x: i32,
    pub z: i32,
    pub until: u64,
}

/// JS truthiness for catalog fields that may be objects, numbers or flags.
fn has(v: &serde_json::Value) -> bool {
    !(v.is_null()
        || v.as_bool() == Some(false)
        || v.as_f64() == Some(0.0)
        || v.as_str() == Some(""))
}

fn unit_def(e: &Entity) -> Option<&'static serde_json::Value> {
    e.catalog_id
        .as_deref()
        .and_then(|id| crate::data::GameCatalog::embedded().unit(id))
}

impl Game {
    /// Called for each entity removed in combat, after EntityDestroyed.
    pub(super) fn on_death(&mut self, e: &Entity) {
        let tps = u64::from(TICKS_PER_SECOND);
        if super::civ::is_civ(e) {
            self.ruin_civ(e.id);
            return;
        }
        if e.kind == EntityKind::Building {
            let catalog = crate::data::GameCatalog::embedded();
            let Some(def) = e.catalog_id.as_deref().and_then(|id| catalog.building(id)) else {
                return;
            };
            if self.players[e.owner].faction.has_trait("rubble")
                && e.construction.is_none()
                && !has(&def["field"])
                && !has(&def["soft"])
                && def["cost"].as_f64().unwrap_or(0.0) >= 300.0
            {
                self.rubble.push(Rubble {
                    owner: e.owner,
                    building_id: e.catalog_id.clone().unwrap_or_default(),
                    x: e.x,
                    z: e.z,
                    until: self.tick + RUBBLE_SECS * tps,
                });
            }
            return;
        }
        let Some(def) = unit_def(e) else { return };
        if e.vet >= 2 {
            self.events.push(GameEvent::Fallen {
                owner: e.owner,
                id: e.id,
                vet: e.vet,
                name: def["name"].as_str().unwrap_or("").to_owned(),
                kills: e.kills,
            });
        }
        if def["armor"].as_str() != Some("inf")
            || e.inside.is_some()
            || def.get("role").is_some_and(|r| !r.is_null())
        {
            return;
        }
        // The nearest ready medic within its revive range.
        let mut best: Option<(i64, EntityId)> = None;
        for u in self.entities.values() {
            if u.owner != e.owner
                || u.kind != EntityKind::Unit
                || u.hp <= 0
                || u.inside.is_some()
                || u.revive_at > self.tick
                || u.emp_ticks > 0
            {
                continue;
            }
            let Some(r) = unit_def(u).and_then(|d| d["revive"].as_f64()) else {
                continue;
            };
            let (dx, dz) = (i64::from(u.x - e.x), i64::from(u.z - e.z));
            let d2 = dx * dx + dz * dz;
            let rr = (r * 1000.0) as i64;
            if d2 < rr * rr && best.is_none_or(|(b, _)| d2 < b) {
                best = Some((d2, u.id));
            }
        }
        let Some((_, mid)) = best else { return };
        self.downed.push(Downed {
            unit_id: e.catalog_id.clone().unwrap_or_default(),
            owner: e.owner,
            x: e.x,
            z: e.z,
            vet: e.vet,
            xp: e.xp,
            medic: mid,
            at: self.tick + REVIVE_T * tps,
        });
        let tick = self.tick;
        if let Some(m) = self.entities.get_mut(&mid) {
            m.revive_at = tick + REVIVE_CD * tps;
            if matches!(m.order, Order::Idle | Order::Guard { .. }) {
                m.order = Order::Move { x: e.x, z: e.z };
            }
        }
        self.events.push(GameEvent::Downed {
            owner: e.owner,
            medic: mid,
            at: (e.x, e.z),
        });
    }

    /// Medics standing up the downed; rubble crumbling away.
    pub(super) fn update_losses(&mut self) {
        if !self.rubble.is_empty() {
            let t = self.tick;
            self.rubble.retain(|r| r.until > t);
        }
        if self.downed.is_empty() {
            return;
        }
        let tick = self.tick;
        let (due, wait): (Vec<_>, Vec<_>) = std::mem::take(&mut self.downed)
            .into_iter()
            .partition(|r| r.at <= tick);
        self.downed = wait;
        for r in due {
            let Some(m) = self.entities.get(&r.medic) else {
                continue;
            };
            let reach = unit_def(m)
                .and_then(|d| d["revive"].as_f64())
                .unwrap_or(0.0)
                + 4.0;
            let (dx, dz) = (f64::from(m.x - r.x) / 1000.0, f64::from(m.z - r.z) / 1000.0);
            if m.inside.is_some() || dx * dx + dz * dz > reach * reach {
                continue;
            }
            let Some(spec) = UnitSpec::from_catalog(&r.unit_id) else {
                continue;
            };
            let Ok(id) = self.insert_entity(
                r.owner,
                EntityKind::Unit,
                r.x,
                r.z,
                spec,
                Some(r.unit_id.clone()),
                None,
            ) else {
                continue;
            };
            if r.vet > 0 {
                self.promote(id, r.vet);
            }
            if let Some(u) = self.entities.get_mut(&id) {
                u.xp = r.xp;
                u.hp = (u.spec.hp * 35 / 100).max(1);
            }
            self.events.push(GameEvent::Revived {
                owner: r.owner,
                id,
                at: (r.x, r.z),
            });
        }
    }

    /// Ashfall rubble of this building near (x, z), if any: its index.
    pub(super) fn rubble_at(
        &self,
        owner: usize,
        building_id: &str,
        x: i32,
        z: i32,
    ) -> Option<usize> {
        self.rubble.iter().position(|r| {
            let (dx, dz) = (i64::from(r.x - x), i64::from(r.z - z));
            r.owner == owner
                && r.building_id == building_id
                && r.until > self.tick
                && dx * dx + dz * dz < 2500 * 2500
        })
    }

    /// Meridian: switch a factory, barracks or airfield to dark running.
    pub(super) fn toggle_dark(
        &mut self,
        owner: usize,
        building: EntityId,
    ) -> Result<(), GameError> {
        let catalog = crate::data::GameCatalog::embedded();
        let role_ok = {
            let b = self
                .entities
                .get(&building)
                .ok_or(GameError::EntityNotFound)?;
            b.owner == owner
                && b.kind == EntityKind::Building
                && b.construction.is_none()
                && b.catalog_id
                    .as_deref()
                    .and_then(|id| catalog.building(id))
                    .and_then(|d| d["role"].as_str())
                    .is_some_and(|r| matches!(r, "factory" | "airfield" | "barracks"))
        };
        if !role_ok || !self.can_run_dark(owner) {
            return Err(GameError::InvalidCommand);
        }
        let b = self
            .entities
            .get_mut(&building)
            .ok_or(GameError::EntityNotFound)?;
        b.dark = !b.dark;
        let on = b.dark;
        self.events.push(GameEvent::DarkFactory {
            owner,
            building,
            on,
        });
        Ok(())
    }

    /// Factories can queue their own units: Meridian with a Tech Center, and
    /// any robotic force.
    pub fn can_run_dark(&self, owner: usize) -> bool {
        self.smart(owner) || (self.players[owner].faction.has_trait("dark") && self.has_completed_role(owner, "tech"))
    }

    /// Dark factories pick and queue a unit about once a second when idle.
    pub(super) fn update_dark(&mut self) {
        let catalog = crate::data::GameCatalog::embedded();
        let tick = self.tick;
        let due: Vec<(EntityId, usize, String)> = self
            .entities
            .values()
            .filter(|b| {
                b.dark
                    && b.production.is_empty()
                    && b.construction.is_none()
                    && b.emp_ticks == 0
                    && (tick + u64::from(b.id)) % 30 == 0
            })
            .filter_map(|b| {
                let role = b
                    .catalog_id
                    .as_deref()
                    .and_then(|id| catalog.building(id))
                    .and_then(|d| d["role"].as_str())?;
                Some((b.id, b.owner, role.to_owned()))
            })
            .collect();
        for (bid, owner, role) in due {
            if self.players[owner].low_power || !self.can_run_dark(owner) {
                continue;
            }
            let smart = self.smart(owner);
            let (cap, used) = self.bandwidth(owner);
            let team = self.players[owner].team;
            let air = self.entities.values().any(|u| {
                self.players[u.owner].team != team
                    && u.kind == EntityKind::Unit
                    && unit_def(u).is_some_and(|d| has(&d["fly"]) && has(&d["w"]))
                    && self.sees(team, u)
            });
            let f = self.force(owner);
            let credits = self.players[owner].credits;
            let mut best: Option<(f64, String)> = None;
            for id in f["trains"][role.as_str()]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str())
            {
                let (Some(ud), Some(w)) = (catalog.unit(id), f["armyW"][id].as_f64()) else {
                    continue;
                };
                let cost = if smart { self.cost_for(owner, ud) } else { ud["cost"].as_f64().unwrap_or(0.0) as i32 };
                if w <= 0.0
                    || (!smart && (!has(&ud["w"]) || has(&ud["auton"]) || has(&ud["sup"])))
                    || (smart && used + ud["bw"].as_i64().unwrap_or(0) as i32 > cap)
                    || !self.may_field(owner, ud)
                    || !self.requirements_met(owner, ud.get("req"))
                    || credits < cost + 400
                {
                    continue;
                }
                let count = self
                    .entities
                    .values()
                    .filter(|e| e.owner == owner && e.catalog_id.as_deref() == Some(id))
                    .count() as f64;
                let aa = air
                    && ud["tags"]
                        .as_array()
                        .is_some_and(|t| t.iter().any(|x| x == "aa"));
                let jitter = 0.8 + f64::from(self.rng.next_u32() % 1000) / 1000.0 * 0.4;
                let s = w * if aa { 3.0 } else { 1.0 } / (count + 1.0) * jitter;
                if best.as_ref().is_none_or(|(b, _)| s > *b) {
                    best = Some((s, id.to_owned()));
                }
            }
            if let Some((_, id)) = best {
                self.train(owner, bid, &id).ok();
            }
        }
    }
}
