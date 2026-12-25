//! Supply logistics and keeping building footprints clear.
//!
//! - A Logistics Hub (any `depot` building) comes with one free hauler when
//!   it finishes, which starts gathering at once. The hub also trains
//!   haulers and researches hauler upgrades (`data/logistics.json`): `cap`
//!   multiplies cargo per trip and `load` multiplies loading speed; health
//!   and speed go through the normal upgrade pipeline via the `hauler` tag.
//! - Trucks queue at piles and depots, Chinooks hover at spots of their own
//!   (`berth`); with nothing left to haul they park behind the depot.
//! - Buildings cannot be placed on supply piles (`blocks_resources`).
//! - Units left inside a finished building's footprint (builders that stood
//!   on the site, units caught under a new building) drive out to the
//!   nearest clear ground.

use super::*;

impl Game {
    /// Cargo and loading-speed multipliers (thousandths) for a player's
    /// haulers from the upgrades they own.
    pub(super) fn haul_mults(&self, owner: usize) -> (i64, i64) {
        let (mut cap, mut load) = (1000.0f64, 1000.0f64);
        let Some(p) = self.players.get(owner) else {
            return (1000, 1000);
        };
        let by_id = &crate::data::GameCatalog::embedded().raw()["upgradesById"];
        for id in &p.upgrades {
            let u = &by_id[id.as_str()];
            if let Some(k) = u["cap"].as_f64() {
                cap *= k;
            }
            if let Some(k) = u["load"].as_f64() {
                load *= k;
            }
        }
        (cap.round() as i64, load.round() as i64)
    }

    /// True when a building `half` milli-units wide either side, centred at
    /// (x, z), would sit on a supply pile or an oil site.
    pub(super) fn blocks_resources(&self, foot: &footprint::Footprint) -> bool {
        self.piles.iter().any(|p| p.amount > 0 && foot.contains(p.x, p.z, 4000))
            || self.objectives.iter().any(|o| foot.contains(o.x, o.z, o.kind.clear()))
    }

    /// A building just finished: depots hand out their free hauler.
    pub(super) fn building_finished(&mut self, id: EntityId) {
        let Some(b) = self.entities.get(&id) else {
            return;
        };
        let catalog = crate::data::GameCatalog::embedded();
        let Some(def) = b.catalog_id.as_deref().and_then(|c| catalog.building(c)) else {
            return;
        };
        self.events.push(GameEvent::Built {
            owner: b.owner,
            id,
            catalog_id: b.catalog_id.clone().unwrap_or_default(),
            at: (b.x, b.z),
        });
        if def["role"].as_str() != Some("depot") {
            return;
        }
        let (owner, bx, bz) = (b.owner, b.x, b.z);
        let half = (def["size"].as_f64().unwrap_or(5.0) * 1000.0) as i32;
        if owner >= self.players.len() {
            return;
        }
        let Some(hauler) = self.force(owner)["hauler"].as_str().map(str::to_owned)
        else {
            return;
        };
        let Some(spec) = UnitSpec::from_catalog(&hauler) else {
            return;
        };
        let mut spec = self.outfit(owner, &hauler, spec);
        self.doctrine_outfit(owner, &hauler, &mut spec);
        let h = self.half_extent_milli;
        let (x, z) = self.clear_spot(
            (bx + half + 2500).clamp(-h, h),
            (bz + half + 2500).clamp(-h, h),
            false,
        );
        let Ok(uid) = self.insert_entity(
            owner,
            EntityKind::Unit,
            x,
            z,
            spec,
            Some(hauler.clone()),
            None,
        ) else {
            return;
        };
        self.birth_rank(uid);
        if self.piles.iter().any(|p| p.amount > 0) {
            if let Some(u) = self.entities.get_mut(&uid) {
                u.order = Order::Haul {
                    pile: None,
                    phase: HaulPhase::ToPile,
                    ticks_left: 0,
                };
            }
        }
        self.events.push(GameEvent::UnitProduced {
            owner,
            building: id,
            unit_id: hauler,
        });
    }

    /// Nothing left to haul: line up behind the nearest depot.
    pub(super) fn park_haulers(&mut self, ids: &[EntityId]) {
        if ids.is_empty() {
            return;
        }
        let grid = BuildingGrid::new(self.terrain.as_ref(), &self.entities);
        for id in ids {
            let Some(e) = self.entities.get(id) else { continue };
            let role = |b: &Entity, r: &str| super::abilities::unit_def(b).is_some_and(|d| d["role"] == r);
            let Some(base) = self
                .entities
                .values()
                .filter(|b| b.owner == e.owner && b.kind == EntityKind::Building && b.construction.is_none() && (role(b, "depot") || role(b, "hq")))
                // A depot before the headquarters, unless that is another base.
                .min_by_key(|b| isqrt(distance_sq(e.x, e.z, b.x, b.z) as u64) + if role(b, "hq") { 60_000 } else { 0 })
            else {
                continue;
            };
            let air = e.spec.class == UnitClass::Aircraft;
            let (gap, row) = if air { (13_000, 13_000) } else { (3_900, 6_000) };
            let deep = super::abilities::unit_def(base).map_or(4000, |d| footprint::halves(d).1);
            let (s, c) = footprint::trig(base.facing);
            let bay = (0..32i64).find_map(|k| {
                let (lx, lz) = ((k % 4 * 2 - 3) * gap / 2, -(i64::from(deep) + 4000 + k / 4 * row));
                let (x, z) = (base.x + ((lx * c + lz * s) / 1000) as i32, base.z + ((lz * c - lx * s) / 1000) as i32);
                let ground = self.terrain.as_ref().is_none_or(|t| {
                    let (a, b) = t.world_cell(x, z);
                    air || t.walkable_cell(a, b, false) && !grid.blocked(a, b)
                });
                let taken = self.entities.values().any(|o| {
                    let at = match o.order {
                        Order::Move { x, z } => (x, z),
                        _ => (o.x, o.z),
                    };
                    o.id != *id && o.kind == EntityKind::Unit && (o.spec.class == UnitClass::Aircraft) == air && distance_sq(at.0, at.1, x, z) < (gap * 2 / 3).pow(2)
                });
                (ground && !taken).then_some((x, z))
            });
            if let (Some((x, z)), Some(e)) = (bay, self.entities.get_mut(id)) {
                e.order = Order::Move { x, z };
                e.path.clear();
                e.path_index = 0;
                e.path_target = None;
            }
        }
    }

    /// The nearest point to (x, z) on walkable ground outside every
    /// building footprint, or (x, z) without terrain.
    pub(super) fn clear_spot(&self, x: i32, z: i32, infantry: bool) -> (i32, i32) {
        let Some(t) = self.terrain.as_ref() else {
            return (x, z);
        };
        let grid = BuildingGrid::new(Some(t), &self.entities);
        let (cx, cz) = t.world_cell(x, z);
        let free = |a: i32, b: i32| t.walkable_cell(a, b, infantry) && !grid.blocked(a, b);
        if free(cx, cz) {
            return (x, z);
        }
        for r in 1..=12i32 {
            let mut best: Option<(i64, i32, i32)> = None;
            for dz in -r..=r {
                for dx in -r..=r {
                    if dx.abs().max(dz.abs()) != r || !free(cx + dx, cz + dz) {
                        continue;
                    }
                    let (wx, wz) = t.cell_center(cx + dx, cz + dz);
                    let d = distance_sq(x, z, wx, wz);
                    if best.is_none_or(|(bd, ..)| d < bd) {
                        best = Some((d, wx, wz));
                    }
                }
            }
            if let Some((_, wx, wz)) = best {
                return (wx, wz);
            }
        }
        (x, z)
    }

    /// Every half second: idle ground units standing inside a building's
    /// footprint (builders left under the site they finished, units caught
    /// under a new building) drive out to the nearest clear ground.
    pub(super) fn evict_footprints(&mut self, grid: &BuildingGrid) {
        if self.tick % 15 != 7 {
            return;
        }
        let Some(t) = self.terrain.as_ref() else {
            return;
        };
        let stuck: Vec<(EntityId, i32, i32, bool)> = self
            .entities
            .values()
            .filter(|e| {
                e.kind == EntityKind::Unit
                    && e.inside.is_none()
                    && !e.parked
                    && e.hp > 0
                    && e.spec.class != UnitClass::Aircraft
                    && !airborne(e)
                    && matches!(e.order, Order::Idle | Order::Guard { .. })
            })
            .filter(|e| {
                let (cx, cz) = t.world_cell(e.x, e.z);
                grid.blocked(cx, cz)
            })
            .map(|e| (e.id, e.x, e.z, e.spec.class == UnitClass::Infantry))
            .collect();
        for (id, x, z, inf) in stuck {
            let (tx, tz) = self.clear_spot(x, z, inf);
            if (tx, tz) == (x, z) {
                continue;
            }
            // A little past the edge so it does not stop on the wall.
            let (dx, dz) = (i64::from(tx - x), i64::from(tz - z));
            let l = isqrt((dx * dx + dz * dz) as u64).max(1) as i64;
            let (tx, tz) = (
                (i64::from(tx) + dx * 1200 / l) as i32,
                (i64::from(tz) + dz * 1200 / l) as i32,
            );
            let (tx, tz) = self.clear_spot(tx, tz, inf);
            if let Some(e) = self.entities.get_mut(&id) {
                e.order = Order::Move { x: tx, z: tz };
                e.path.clear();
                e.path_index = 0;
                e.path_target = None;
                e.stuck = 0;
                e.stuck_tries = 0;
            }
        }
    }
}

/// Where a hauler goes to load or unload at (x, z), and how close is close
/// enough. Helicopters each hover at a spot of their own on a ring; trucks
/// serve from further back while others stand in front.
pub(super) fn berth(e: &Entity, x: i32, z: i32, ring: i64, reach: i64, all: &BTreeMap<EntityId, Entity>) -> (i32, i32, i64) {
    if e.spec.class == UnitClass::Aircraft {
        let (s, c) = footprint::trig((e.id % 24 * 7 % 24) as u8);
        return (x + (s * ring / 1000) as i32, z + (c * ring / 1000) as i32, 2000);
    }
    if distance_sq(e.x, e.z, x, z) > (reach + 9000).pow(2) {
        return (x, z, reach);
    }
    let ahead = all
        .values()
        .filter(|o| o.id != e.id && matches!(o.order, Order::Haul { phase: HaulPhase::Loading | HaulPhase::Unloading, .. }) && distance_sq(o.x, o.z, x, z) < (reach + 9000).pow(2))
        .count() as i64;
    (x, z, reach + (ahead * 1500).min(7500))
}
