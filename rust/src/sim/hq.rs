//! Headquarters. A player starts with one and may put up two more (`max`,
//! `apart` and `extra` in data.js). Powers and abilities belong to the player,
//! so a second headquarters doesn't bring a second set of them.

use super::*;

pub(super) fn is_hq(e: &Entity) -> bool {
    e.kind == EntityKind::Building && abilities::unit_def(e).is_some_and(|d| d.look("role") == "hq")
}

impl Game {
    /// A player's headquarters, oldest first, sites under construction too.
    pub fn headquarters(&self, owner: usize) -> impl Iterator<Item = &Entity> {
        self.entities.values().filter(move |e| e.owner == owner && is_hq(e))
    }

    /// The headquarters nearest to (x, z). A site counts only while nothing
    /// finished stands.
    pub fn nearest_hq(&self, owner: usize, x: i32, z: i32) -> Option<&Entity> {
        self.headquarters(owner).min_by_key(|e| (e.construction.is_some(), distance_sq(e.x, e.z, x, z), e.id))
    }

    /// Whether one of the player's headquarters is too near (x, z) for
    /// another one.
    pub fn hq_too_near(&self, owner: usize, def: &serde_json::Value, x: i32, z: i32) -> bool {
        def["apart"].as_f64().is_some_and(|m| {
            let apart = (m * 1000.0) as i64;
            self.headquarters(owner).any(|e| distance_sq(e.x, e.z, x, z) < apart * apart)
        })
    }
}
