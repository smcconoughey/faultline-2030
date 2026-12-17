//! Supply logistics and keeping building footprints clear.
//!
//! - A Logistics Hub (any `depot` building) comes with one free hauler when
//!   it finishes, which starts gathering at once. The hub also trains
//!   haulers and researches hauler upgrades (`data/logistics.json`): `cap`
//!   multiplies cargo per trip and `load` multiplies loading speed; health
//!   and speed go through the normal upgrade pipeline via the `hauler` tag.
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
    pub(super) fn blocks_resources(&self, half: i32, x: i32, z: i32) -> bool {
        let reach = i64::from(half) + 4000;
        let on = |px: i32, pz: i32| {
            (i64::from(px) - i64::from(x)).abs() < reach
                && (i64::from(pz) - i64::from(z)).abs() < reach
        };
        self.piles.iter().any(|p| p.amount > 0 && on(p.x, p.z))
            || self.objectives.iter().any(|o| on(o.x, o.z))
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
        let Some(hauler) = self
            .players
            .get(owner)
            .and_then(|p| catalog.faction(p.faction.key()))
            .and_then(|f| f["hauler"].as_str())
            .map(str::to_owned)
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
