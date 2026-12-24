//! The first five minutes: each nation opens differently
//! (`factions.<f>.opening`, data.js `OPENING`; rust/DOCTRINE.md "Openings").
//!
//! * `units`: free units that start beside the first builder (`kit` fits a
//!   vehicle kit on it).
//! * `mods`: for the first `secs` seconds, cost/time multipliers by unit tag,
//!   building role or exact unit id, and `vet`, the rank everything trained
//!   arrives at (`all` counts).
//! * `armyW`: multipliers on the bot's army weights during the opening.
//! * `win`, `plan`: what the player is told.

use super::*;


impl Game {
    fn opening(&self, owner: usize) -> Option<&'static serde_json::Value> {
        Some(&self.force(owner)["opening"]).filter(|o| o.is_object())
    }

    /// Seconds left in `owner`'s opening, `None` once it is over (or the
    /// nation has none).
    pub fn opening_left(&self, owner: usize) -> Option<u64> {
        if self.no_openings {
            return None;
        }
        self.players.get(owner)?;
        let o = self.opening(owner)?;
        let secs = o["secs"].as_u64().unwrap_or(300);
        let end = secs * u64::from(TICKS_PER_SECOND);
        (self.tick < end).then(|| (end - self.tick).div_ceil(u64::from(TICKS_PER_SECOND)))
    }

    /// Opening multiplier `kind` (cost, time) for a unit or building: the
    /// product of every key that matches one of its tags, its building role
    /// or its id. 1 outside the opening.
    pub(crate) fn opening_mod(&self, owner: usize, kind: &str, def: &serde_json::Value) -> f64 {
        if self.opening_left(owner).is_none() {
            return 1.0;
        }
        let Some(m) = self.opening(owner).map(|o| &o["mods"][kind]).filter(|m| m.is_object()) else {
            return 1.0;
        };
        let mut v = m["all"].as_f64().unwrap_or(1.0);
        let tags = def["tags"].as_array().into_iter().flatten().filter_map(|t| t.as_str());
        let keys = tags.chain(def["role"].as_str()).chain(def["id"].as_str());
        let mut seen: Vec<&str> = Vec::new();
        for k in keys {
            if seen.contains(&k) {
                continue;
            }
            seen.push(k);
            if let Some(x) = m[k].as_f64() {
                v *= x;
            }
        }
        v
    }

    /// The rank a unit trained now arrives at from the opening (0 = none).
    /// A unit queued in the last seconds of the opening (and paid for at
    /// opening prices) still arrives at that rank: 30 s of grace.
    pub(crate) fn opening_vet(&self, owner: usize, def: &serde_json::Value) -> u8 {
        let Some(o) = self.opening(owner).filter(|_| !self.no_openings) else {
            return 0;
        };
        let grace = (o["secs"].as_u64().unwrap_or(300) + 30) * u64::from(TICKS_PER_SECOND);
        if self.tick >= grace {
            return 0;
        }
        let vet = &o["mods"]["vet"];
        if !vet.is_object() {
            return 0;
        }
        let tags = def["tags"].as_array().into_iter().flatten().filter_map(|t| t.as_str());
        std::iter::once("all")
            .chain(tags)
            .filter_map(|t| vet[t].as_u64())
            .max()
            .unwrap_or(0)
            .min(3) as u8
    }

    /// Bot army weight multiplier for `unit_id` during the opening.
    pub(crate) fn opening_army_w(&self, owner: usize, unit_id: &str) -> f64 {
        if self.opening_left(owner).is_none() {
            return 1.0;
        }
        self.opening(owner)
            .and_then(|o| o["armyW"][unit_id].as_f64())
            .unwrap_or(1.0)
    }

    /// Spawn the nation's opening units in a short line across `(bx, bz)`,
    /// the first builder's spot; `(dx, dz)` points from the HQ out to it.
    pub(crate) fn spawn_opening(&mut self, owner: usize, bx: i32, bz: i32, dx: f64, dz: f64) {
        let Some(o) = self.opening(owner) else {
            return;
        };
        let Some(terrain) = self.terrain.clone() else {
            return;
        };
        let list = o["units"].as_array().cloned().unwrap_or_default();
        // Sideways from the builder, alternating left and right, 3 m apart.
        let (sx, sz) = (-dz, dx);
        for (i, u) in list.iter().enumerate() {
            let Some(id) = u["id"].as_str().or_else(|| u.as_str()) else {
                continue;
            };
            let Some(spec) = UnitSpec::from_catalog(id) else {
                continue;
            };
            let spec = self.outfit(owner, id, spec);
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let step = 3.0 * (i / 2 + 1) as f64 * side;
            let x = bx + (sx * step * 1000.0).round() as i32;
            let z = bz + (sz * step * 1000.0).round() as i32;
            let (cx, cz) = terrain.world_cell(x, z);
            let Some((cx, cz)) = terrain.nearest_walkable(cx, cz, true, 8) else {
                continue;
            };
            let (x, z) = terrain.cell_center(cx, cz);
            let Ok(eid) = self.insert_entity(owner, EntityKind::Unit, x, z, spec, Some(id.to_owned()), None) else {
                continue;
            };
            self.birth_rank(eid);
            if let (Some(kit), Some(e)) = (u["kit"].as_str(), self.entities.get_mut(&eid)) {
                e.kit = Some(kit.to_owned());
            }
            let ms = self.first_doc(owner, id).filter(|_| self.smart(owner)).and_then(|d| autonomy::mission(d, (x, z)));
            if let (Some(ms), Some(e)) = (ms, self.entities.get_mut(&eid)) {
                e.mission = Some(ms);
            }
        }
    }

    /// The general was picked after the map was set up and brings a different
    /// roster: trade the opening units that are already out for theirs.
    pub(crate) fn swap_opening(&mut self, owner: usize) {
        if self.no_openings {
            return;
        }
        let builder = self.force(owner)["builder"].as_str();
        let role = |e: &Entity, r: &str| abilities::unit_def(e).is_some_and(|d| d["role"] == r);
        let find = |r: &str| self.entities.values().find(|e| e.owner == owner && role(e, r)).map(|e| (e.x, e.z));
        let (Some(b), Some(h)) = (find("builder"), find("hq")) else {
            return;
        };
        let out: Vec<EntityId> = self
            .entities
            .values()
            .filter(|e| e.owner == owner && e.kind == EntityKind::Unit && e.catalog_id.as_deref() != builder)
            .map(|e| e.id)
            .collect();
        for id in out {
            self.entities.remove(&id);
        }
        let (dx, dz) = (f64::from(b.0 - h.0), f64::from(b.1 - h.1));
        let len = (dx * dx + dz * dz).sqrt().max(1.0);
        self.spawn_opening(owner, b.0, b.1, dx / len, dz / len);
        self.update_detection();
        self.update_vision();
    }

    /// Turn the openings off for a scripted mission: no opening prices or
    /// ranks, and the opening forces are taken off the map (call right
    /// after the game is made, before the mission places its own units).
    pub fn clear_openings(&mut self) {
        self.no_openings = true;
        let force: Vec<EntityId> = self
            .entities
            .values()
            .filter(|e| e.kind == EntityKind::Unit)
            .filter(|e| {
                e.catalog_id.as_deref() != self.force(e.owner)["builder"].as_str()
            })
            .map(|e| e.id)
            .collect();
        for id in force {
            self.entities.remove(&id);
        }
        self.update_vision();
    }
}
