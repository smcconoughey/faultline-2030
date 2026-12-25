//! Crewless tanks on a control link (`leash` in data.js, a reach): with no
//! crewed tank of their owner within it, or while jammed, they stop, hold
//! fire and keep their orders, and carry on when the link is back.

use super::abilities::unit_def;
use super::*;

fn steers(e: &Entity) -> bool {
    e.kind == EntityKind::Unit
        && e.hp > 0
        && e.emp_ticks == 0
        && e.inside.is_none()
        && unit_def(e).is_some_and(|d| d["leash"].is_null() && d["tags"].as_array().is_some_and(|t| t.iter().any(|v| v == "tank")))
}

/// Standing still for want of a link.
pub(super) fn cut(e: &Entity) -> bool {
    e.stall && unit_def(e).is_some_and(|d| d["leash"].is_number())
}

impl Game {
    pub(super) fn update_leash(&mut self) {
        let mut links: Vec<(EntityId, bool)> = Vec::new();
        for e in self.entities.values().filter(|e| e.kind == EntityKind::Unit && (self.tick + u64::from(e.id)) % 10 == 0) {
            let Some(r) = unit_def(e).and_then(|d| d["leash"].as_f64()) else { continue };
            // A little slack on the way out, so it doesn't stutter at the edge.
            let r = (r * if e.stall { 1000.0 } else { 1100.0 }) as i64;
            let held = e.jam_until <= self.tick && self.entities.values().any(|t| t.owner == e.owner && distance_sq(e.x, e.z, t.x, t.z) < r * r && steers(t));
            if held == e.stall {
                links.push((e.id, !held));
            }
        }
        for (id, off) in links {
            if let Some(e) = self.entities.get_mut(&id) {
                e.stall = off;
                e.path_target = None;
            }
        }
    }
}
