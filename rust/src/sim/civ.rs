//! Civilian buildings, from sim.js ("civilian buildings belong to nobody;
//! whoever is inside holds them"):
//!
//! - every house, shop, flat block, warehouse, tower, station and fort the
//!   map builder placed is a garrison for armed infantry (and medics);
//! - an empty one belongs to nobody and can't be hurt; it is kept out of
//!   [`Game::entities`] in a [`CivSlot`] until someone moves in;
//! - while held it is an ordinary building of the holder: it can be shot,
//!   its garrison fires out with extra range, and it sees as far as its best
//!   spotter (half again from tall buildings);
//! - it reverts to nobody's once empty, and becomes a ruin when destroyed;
//! - forts count two strategic points for whoever holds them.

use serde::{Deserialize, Serialize};

use super::*;

/// One civilian building of the map.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CivSlot {
    pub id: EntityId,
    /// Index into the map's [`crate::terrain::CivSite`] list.
    pub site: u16,
    /// Reach for entering: half the longer side, milli-units.
    pub r: i32,
    /// The building while nobody holds it.
    pub vacant: Option<Box<Entity>>,
    pub ruined: bool,
}

pub(crate) fn is_civ(e: &Entity) -> bool {
    e.kind == EntityKind::Building
        && e.catalog_id
            .as_deref()
            .is_some_and(|id| id.starts_with("civ_"))
}

impl Game {
    /// Place the map's civilian buildings (types the catalog has a garrison
    /// for; silos, tanks, containers and ruins stay scenery).
    pub(super) fn init_civ(&mut self) {
        let Some(sites) = self.terrain.as_ref().map(|t| t.civ.clone()) else {
            return;
        };
        let catalog = crate::data::GameCatalog::embedded();
        for (i, c) in sites.iter().enumerate() {
            let bid = format!("civ_{}", c.kind);
            if catalog.building(&bid).is_none() {
                continue;
            }
            let Some(spec) = UnitSpec::from_building_catalog(&bid) else {
                continue;
            };
            if !self.in_bounds(c.x, c.z) {
                continue;
            }
            let Ok(id) =
                self.insert_entity(0, EntityKind::Building, c.x, c.z, spec, Some(bid), None)
            else {
                continue;
            };
            let e = self.entities.remove(&id).expect("just inserted");
            self.civ.push(CivSlot {
                id,
                site: i as u16,
                r: c.w.max(c.d) / 2,
                vacant: Some(Box::new(e)),
                ruined: false,
            });
        }
    }

    /// The empty civilian building with this id.
    pub fn civ_vacant(&self, id: EntityId) -> Option<&Entity> {
        self.civ
            .iter()
            .find(|s| s.id == id)
            .and_then(|s| s.vacant.as_deref())
    }

    /// Positions and reach of empty civilian buildings, for enter orders.
    pub(super) fn civ_spots(&self) -> BTreeMap<EntityId, (i32, i32, i32)> {
        self.civ
            .iter()
            .filter_map(|s| s.vacant.as_ref().map(|e| (s.id, (e.x, e.z, s.r))))
            .collect()
    }

    /// Move `owner` into an empty civilian building: it becomes theirs.
    pub(super) fn occupy_civ(&mut self, id: EntityId, owner: usize) -> bool {
        let Some(slot) = self.civ.iter_mut().find(|s| s.id == id) else {
            return false;
        };
        let Some(mut e) = slot.vacant.take() else {
            return false;
        };
        e.owner = owner;
        e.order = Order::Idle;
        self.entities.insert(id, *e);
        true
    }

    /// Held civilian buildings that emptied go back to nobody; held ones
    /// see as far as their best spotter.
    pub(super) fn update_civ(&mut self) {
        if self.civ.is_empty() {
            return;
        }
        let catalog = crate::data::GameCatalog::embedded();
        for i in 0..self.civ.len() {
            let id = self.civ[i].id;
            let Some(c) = self.entities.get(&id) else {
                continue;
            };
            let mut sight = 0.0f64;
            let mut n = 0;
            for u in self.entities.values() {
                if u.inside == Some(id) {
                    n += 1;
                    let s = u
                        .catalog_id
                        .as_deref()
                        .and_then(|d| catalog.unit(d))
                        .and_then(|d| d["sight"].as_f64())
                        .unwrap_or(0.0);
                    sight = sight.max(s);
                }
            }
            if n == 0 {
                let mut e = self.entities.remove(&id).expect("listed");
                e.owner = 0;
                e.order = Order::Idle;
                e.civ_sight = 0;
                self.civ[i].vacant = Some(Box::new(e));
                continue;
            }
            let tall = c
                .catalog_id
                .as_deref()
                .and_then(|d| catalog.building(d))
                .is_some_and(|d| d["tall"].as_f64().unwrap_or(0.0) > 0.0);
            let v = (sight * if tall { 1500.0 } else { 1100.0 }) as i32;
            if let Some(c) = self.entities.get_mut(&id) {
                c.civ_sight = v;
            }
        }
    }

    /// A held civilian building was destroyed: it is a ruin from now on.
    pub(super) fn ruin_civ(&mut self, id: EntityId) {
        if let Some(s) = self.civ.iter_mut().find(|s| s.id == id) {
            s.ruined = true;
            s.vacant = None;
        }
    }

    /// Strategic points from forts: (weight, holder) for each standing fort.
    pub(super) fn fort_points(&self) -> Vec<Option<usize>> {
        self.civ
            .iter()
            .filter(|s| !s.ruined)
            .filter(|s| {
                let e = s.vacant.as_deref().or_else(|| self.entities.get(&s.id));
                e.is_some_and(|e| e.catalog_id.as_deref() == Some("civ_fort"))
            })
            .map(|s| {
                if s.vacant.is_some() {
                    None
                } else {
                    self.entities.get(&s.id).map(|e| e.owner)
                }
            })
            .collect()
    }
}
