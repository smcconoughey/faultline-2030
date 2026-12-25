//! The F-47 and its wingmen (`lead` in data.js): the first `n` Furies on
//! Escort per lead take off with it, close up beside it and go for what it
//! goes for, unless their own zone needs them, and every uncrewed jet within
//! `r` of it reaches further and hits harder.

use super::abilities::unit_def;
use super::aircraft::is_jet;
use super::tactics::AURA_TICKS;
use super::*;

/// What a lead in the air is worth to an uncrewed jet, in thousandths.
pub(super) const LED_RANGE: i64 = 1250;
pub(super) const LED_DAMAGE: i64 = 1250;

/// A wingman's place: so far out to its side of the lead, and so far behind.
const OUT: f64 = 8000.0;
const BACK: f64 = 6000.0;
/// Further off than this it burns to catch up, so much over its own speed.
const CLOSE: f64 = 30_000.0;
const BURN: f64 = 1.35;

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
        let mut follow: Vec<(EntityId, Order, (EntityId, i8))> = Vec::new();
        let mut taken: BTreeMap<usize, usize> = BTreeMap::new();
        for e in self.entities.values().filter(|e| e.kind == EntityKind::Unit && e.hp > 0 && e.spec.class == UnitClass::Aircraft && uncrewed(e)) {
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
            let fit = if e.parked { e.ammo == e.max_ammo && e.hp * 10 >= e.spec.hp * 8 } else { e.ammo > 0 && e.hp * 10 >= e.spec.hp * 6 };
            let busy = matches!(e.order, Order::Attack { .. }) && e.order != lead.order;
            if !fit || busy {
                continue;
            }
            match lead.order {
                Order::Attack { target } if self.entities.get(&target).is_some_and(|t| e.spec.can_hit(t)) => {}
                Order::Move { .. } | Order::AttackMove { .. } => {}
                _ => continue,
            }
            let place = (lead.id, if seat % 2 == 0 { 1 } else { -1 });
            if e.order != lead.order || e.tac.seat != Some(place) {
                follow.push((e.id, lead.order.clone(), place));
            }
        }
        for id in near {
            if let Some(e) = self.entities.get_mut(&id) {
                e.tac.lead_until = tick + AURA_TICKS + 4;
            }
        }
        for (id, order, place) in follow {
            if let Some(e) = self.entities.get_mut(&id) {
                e.order = order;
                e.loiter = 0;
                e.tac.seat = Some(place);
            }
        }
    }

    /// Runs after everybody has moved: wingmen fly to their place beside the
    /// lead instead of where their own order took them. The lead cruises at
    /// their speed, slower while they are still on their way, and dashes the
    /// last stretch to its target.
    pub(super) fn keep_station(&mut self, before: &BTreeMap<EntityId, Entity>) {
        let seated: Vec<(EntityId, EntityId, i8)> = self.entities.values().filter_map(|e| e.tac.seat.map(|(l, side)| (e.id, l, side))).collect();
        let mut pace: BTreeMap<EntityId, u8> = BTreeMap::new();
        for (id, lead, side) in seated {
            let l = self.entities.get(&lead).filter(|l| l.hp > 0 && airborne(l) && !l.parked && !matches!(l.order, Order::Idle));
            let place = l.map(|l| {
                let h = (f64::from(l.wing.0) / 1000.0, f64::from(l.wing.1) / 1000.0);
                let out = OUT * f64::from(side);
                (l, h, f64::from(l.x) + h.1 * out - h.0 * BACK, f64::from(l.z) - h.0 * out - h.1 * BACK)
            });
            let e = &self.entities[&id];
            let Some((l, h, x, z)) = place.filter(|p| p.0.order == e.order && e.hp > 0) else {
                self.entities.get_mut(&id).expect("live").tac.seat = None;
                continue;
            };
            // On its pad or stunned until now: it comes on by itself.
            let Some(b) = before.get(&id).filter(|b| !b.parked && !e.parked && e.emp_ticks == 0) else { continue };
            let (dx, dz) = (x - f64::from(b.x), z - f64::from(b.z));
            let off = (dx * dx + dz * dz).sqrt();
            let own = f64::from(e.spec.speed_milli);
            let (ahead, speed, turn) = if off > CLOSE {
                ((off * 0.5).min(40_000.0), own * BURN, 1.5)
            } else {
                // In place: the lead's pace, a little more or less to settle.
                let v = f64::from(l.spec.speed_milli) * aircraft::pace(l);
                (16_000.0, (v + (dx * h.0 + dz * h.1) * 1.2).clamp(own * 0.6, own * BURN), 2.0)
            };
            let far = match l.order {
                Order::Attack { target } => self.entities.get(&target).is_some_and(|t| distance_sq(l.x, l.z, t.x, t.z) > (i64::from(l.spec.range_milli) * 3 / 2).pow(2)),
                _ => true,
            };
            if far && off < 140_000.0 {
                let own = i64::from(e.spec.speed_milli) * 100 / i64::from(l.spec.speed_milli.max(1));
                let k = if off > 14_000.0 { 75 } else { own.clamp(75, 100) as u8 };
                let p = pace.entry(lead).or_insert(k);
                *p = (*p).min(k);
            }
            let e = self.entities.get_mut(&id).expect("live");
            (e.x, e.z, e.wing, e.movement_remainder) = (b.x, b.z, b.wing, b.movement_remainder);
            aircraft::steer(e, x + h.0 * ahead, z + h.1 * ahead, speed, turn);
        }
        for e in self.entities.values_mut().filter(|e| e.tac.pace != 0 || pace.contains_key(&e.id)) {
            e.tac.pace = pace.get(&e.id).copied().unwrap_or(0);
        }
    }
}
