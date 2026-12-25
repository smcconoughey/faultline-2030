//! The F-47 and its wingmen (`lead` in data.js): the first `n` Furies on
//! Escort per lead take off with it and go for what it goes for, unless their
//! own zone needs them, and every uncrewed jet within `r` of it reaches
//! further and hits harder.

use super::abilities::unit_def;
use super::aircraft::is_jet;
use super::tactics::AURA_TICKS;
use super::*;

/// What a lead in the air is worth to an uncrewed jet, in thousandths.
pub(super) const LED_RANGE: i64 = 1250;
pub(super) const LED_DAMAGE: i64 = 1250;

fn uncrewed(e: &Entity) -> bool {
    is_jet(e) && unit_def(e).is_some_and(|d| d["auton"].is_array() && d["tags"].as_array().is_some_and(|t| t.iter().any(|v| v == "drone")))
}

impl Game {
    /// Runs right after the autonomous units have made their own choice.
    pub(super) fn update_wingmen(&mut self) {
        let tick = self.tick;
        let leads: Vec<(&Entity, usize, i64)> = self
            .entities
            .values()
            .filter(|e| e.hp > 0 && e.emp_ticks == 0 && e.inside.is_none() && airborne(e))
            .filter_map(|e| {
                let l = &unit_def(e)?["lead"];
                Some((e, l["n"].as_u64()? as usize, (l["r"].as_f64()? * 1000.0) as i64))
            })
            .collect();
        if leads.is_empty() {
            return;
        }
        let mut near = Vec::new();
        let mut follow: Vec<(EntityId, Order)> = Vec::new();
        let mut taken: BTreeMap<usize, usize> = BTreeMap::new();
        for e in self.entities.values().filter(|e| e.kind == EntityKind::Unit && e.hp > 0 && uncrewed(e)) {
            let mut own = leads.iter().filter(|l| l.0.owner == e.owner).peekable();
            if own.peek().is_none() {
                continue;
            }
            if tick % AURA_TICKS == 0 && own.clone().any(|(l, _, r)| distance_sq(l.x, l.z, e.x, e.z) < r * r) {
                near.push(e.id);
            }
            if e.stall || e.emp_ticks > 0 || !e.mission.as_ref().is_some_and(|m| m.doc == "escort") {
                continue;
            }
            // Pairs keep: the oldest Furies fly with the oldest lead.
            let k = taken.entry(e.owner).or_default();
            let seat = *k;
            *k += 1;
            let Some((lead, ..)) = own.peek().map(|l| l.1.max(1)).and_then(|n| own.nth(seat / n)) else { continue };
            if (tick + u64::from(e.id)) % 15 != 0 {
                continue;
            }
            let fit = if e.parked { e.ammo == e.max_ammo && e.hp * 10 >= e.spec.hp * 8 } else { e.ammo > 0 && e.hp * 10 >= e.spec.hp * 6 };
            if !fit || matches!(e.order, Order::Attack { .. }) {
                continue;
            }
            // Eight metres out to either side of the lead and six behind.
            let (fx, fz) = (i32::from(lead.tac.face.0), i32::from(lead.tac.face.1));
            let side = if seat % 2 == 0 { 8 } else { -8 };
            let (ox, oz) = (fz * side - fx * 6, -fx * side - fz * 6);
            let order = match lead.order {
                Order::Attack { target } if self.entities.get(&target).is_some_and(|t| e.spec.can_hit(t)) => Order::Attack { target },
                Order::Move { x, z } => Order::Move { x: x + ox, z: z + oz },
                Order::AttackMove { x, z } => Order::AttackMove { x: x + ox, z: z + oz },
                _ => continue,
            };
            if e.order != order {
                follow.push((e.id, order));
            }
        }
        for id in near {
            if let Some(e) = self.entities.get_mut(&id) {
                e.tac.lead_until = tick + AURA_TICKS + 4;
            }
        }
        for (id, order) in follow {
            if let Some(e) = self.entities.get_mut(&id) {
                e.order = order;
                e.loiter = 0;
            }
        }
    }
}
