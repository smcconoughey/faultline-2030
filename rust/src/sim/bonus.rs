//! Bonus buildings (rust/data/bonus.json), deployed by Outpost supply
//! crates for whoever opens them:
//!
//! - Supply Cache: pays its credits out a little each second, then is gone;
//! - Field Hospital: heals friendly units around it;
//! - Radar Mast: long sight and detection (catalog `sight`/`det`);
//! - Ammo Dump: friendly units around it reload a third faster;
//! - Comms Uplink: general's powers recharge half again as fast.
//!
//! Integer maths only, like the rest of the simulation.

use super::*;

/// The bonus parameters of a building, if it is one.
pub(crate) fn bonus_of(e: &Entity) -> Option<&'static serde_json::Value> {
    if e.kind != EntityKind::Building || e.construction.is_some() {
        return None;
    }
    let id = e.catalog_id.as_deref()?;
    if !id.starts_with("bonus_") {
        return None;
    }
    crate::data::GameCatalog::embedded()
        .building(id)
        .map(|d| &d["bonus"])
        .filter(|b| b.is_object())
}

impl Game {
    /// Stand a bonus building up at (x, z) or the nearest free spot close
    /// by. Returns its id, or `None` when there is no room.
    pub(crate) fn deploy_bonus(&mut self, owner: usize, id: &str, x: i32, z: i32) -> Option<EntityId> {
        let def = crate::data::GameCatalog::embedded().building(id)?;
        let spec = UnitSpec::from_building_catalog(id)?;
        // The crate's spot, then rings 6, 12 and 18 m out.
        let mut offsets = vec![(0, 0)];
        for r in [6000, 12_000, 18_000] {
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
                offsets.push((dx * r, dz * r));
            }
        }
        for (dx, dz) in offsets {
            let (bx, bz) = (snap_map_coord(x + dx), snap_map_coord(z + dz));
            if !self.in_bounds(bx, bz) || !self.can_place_building(def, bx, bz) {
                continue;
            }
            let bid = self
                .insert_entity(owner, EntityKind::Building, bx, bz, spec, Some(id.to_owned()), None)
                .ok()?;
            return Some(bid);
        }
        None
    }

    /// Players holding a finished Comms Uplink: extra power recharge steps.
    pub(crate) fn uplink_steps(&self) -> Vec<u32> {
        let mut out = vec![0u32; self.players.len()];
        for e in self.entities.values() {
            if let Some(b) = bonus_of(e) {
                let k = b["recharge"].as_u64().unwrap_or(0) as u32;
                if let Some(v) = out.get_mut(e.owner) {
                    *v = (*v).max(k);
                }
            }
        }
        // A captured command bunker does the same.
        for o in self.objectives.iter().filter(|o| o.kind == ObjectiveKind::Bunker) {
            if let Some(v) = o.owner.and_then(|p| out.get_mut(p)) {
                *v = (*v).max(2);
            }
        }
        out
    }

    /// Once a second: caches pay out, hospitals heal, ammo dumps rearm.
    pub(crate) fn update_bonus(&mut self) {
        let tps = u64::from(TICKS_PER_SECOND);
        if self.tick % tps != 11 {
            return;
        }
        let sites: Vec<(EntityId, usize, i32, i32, &'static serde_json::Value)> = self
            .entities
            .values()
            .filter_map(|e| bonus_of(e).map(|b| (e.id, e.owner, e.x, e.z, b)))
            .collect();
        if sites.is_empty() {
            return;
        }
        let teams: Vec<u8> = self.players.iter().map(|p| p.team).collect();
        let tick = self.tick;
        for (id, owner, x, z, b) in sites {
            if let Some(pay) = b["pay"].as_i64() {
                let pay = pay as i32;
                let e = self.entities.get_mut(&id).expect("listed");
                let take = e.cargo.min(pay).max(0);
                e.cargo -= take;
                if e.cargo <= 0 {
                    // Empty: the pallet is gone.
                    e.hp = 0;
                }
                self.players[owner].credits = self.players[owner].credits.saturating_add(take);
                if take > 0 {
                    self.events.push(GameEvent::Cash { owner, at: (x, z), amount: take });
                }
            }
            let r = (b["r"].as_f64().unwrap_or(0.0) * 1000.0) as i64;
            if r <= 0 {
                continue;
            }
            let heal = b["heal"].as_i64().unwrap_or(0);
            let rush = b["rush"].as_i64().unwrap_or(0) > 0;
            for u in self.entities.values_mut() {
                if u.kind != EntityKind::Unit
                    || u.inside.is_some()
                    || teams.get(u.owner) != teams.get(owner)
                    || distance_sq(u.x, u.z, x, z) > r * r
                {
                    continue;
                }
                if heal > 0 && u.hp > 0 && u.hp < u.spec.hp && !aircraft::airborne(u) {
                    let k = if u.spec.class == UnitClass::Infantry { heal } else { heal / 2 };
                    let add = (i64::from(u.spec.hp) * k / 1000).max(2) as i32;
                    u.hp = (u.hp + add).min(u.spec.hp);
                }
                if rush {
                    u.tac.rush_until = u.tac.rush_until.max(tick + 2 * tps);
                }
            }
        }
    }
}
