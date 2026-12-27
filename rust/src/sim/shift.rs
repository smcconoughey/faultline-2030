//! Guns that change position after every shot (`shift` in data.js, metres):
//! they roll that far across the line of fire while they reload, first to one
//! side and then to the other, and take up the same target again. Shells in
//! reply go to where the gun fired from, unless they are guided or somebody
//! marks the gun.

use super::abilities::unit_def;
use super::*;

/// How long after its shot the enemy's guns still aim at where it stood.
const REPLY: u64 = TICKS_PER_SECOND as u64 / 2;

impl Game {
    pub(super) fn update_shift(&mut self) {
        let tick = self.tick;
        let edge = self.half_extent_milli - 4000;
        let mut todo: Vec<(EntityId, i64)> = Vec::new();
        for e in self.entities.values().filter(|e| e.kind == EntityKind::Unit && e.hp > 0 && e.fired_at.is_some() && !e.tac.lock && !edges::fires::planted(e)) {
            if let Some(r) = unit_def(e).and_then(|d| d.look("shift").as_f64()) {
                todo.push((e.id, (r * 1000.0) as i64));
            }
        }
        for (id, r) in todo {
            let e = &self.entities[&id];
            if let Some((target, x, z)) = e.tac.shift {
                let rolling = e.order == Order::Move { x, z };
                // Back on the target a step before the roll ends: an ended
                // order would start the next waypoint.
                if rolling && e.cooldown > 0 && distance_sq(e.x, e.z, x, z) > 1000 * 1000 {
                    continue;
                }
                let e = self.entities.get_mut(&id).expect("live");
                e.tac.shift = None;
                // Any other order, a halt too, came from its owner and stands.
                if rolling {
                    e.order = Order::Attack { target };
                    e.path.clear();
                    e.path_target = None;
                }
                continue;
            }
            let Order::Attack { target } = e.order else { continue };
            if e.fired_at.is_none_or(|t| t + 1 < tick) || e.inside.is_some() || e.emp_ticks > 0 || e.cooldown == 0 {
                continue;
            }
            let Some(t) = self.entities.get(&target) else { continue };
            let (dx, dz) = (i64::from(t.x - e.x), i64::from(t.z - e.z));
            let len = ((dx * dx + dz * dz) as u64).isqrt().max(1) as i64;
            let side = if e.tac.shifts % 2 == 0 { r } else { -r };
            let x = (i64::from(e.x) - dz * side / len).clamp(i64::from(-edge), i64::from(edge)) as i32;
            let z = (i64::from(e.z) + dx * side / len).clamp(i64::from(-edge), i64::from(edge)) as i32;
            let (x, z) = self.clear_spot(x, z, false);
            // Boxed in: fire on from here.
            if distance_sq(e.x, e.z, x, z) > (2 * r).pow(2) {
                continue;
            }
            let e = self.entities.get_mut(&id).expect("live");
            e.tac.shifts = e.tac.shifts.wrapping_add(1);
            e.tac.shift = Some((target, x, z));
            e.tac.stood = (e.x, e.z, tick + REPLY);
            e.order = Order::Move { x, z };
            e.path.clear();
            e.path_target = None;
        }
    }
}
