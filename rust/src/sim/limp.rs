//! Helicopters that know when they have had enough (`limp` in data.js, the
//! part of their health): in a fight they break off by themselves, fly to the
//! nearest airfield, are repaired there and come back to where they were. Any
//! order of the player's calls it off, and they stay until they are well again
//! or shot down. Computer players see to that themselves (`sorties.rs`).
use super::abilities::unit_def;
use super::orders::Waypoint;
use super::*;

const TPS: u64 = TICKS_PER_SECOND as u64;
/// So long until the pilot turns away.
const NOTICE: u64 = TPS * 6 / 5;
/// Repairs start when nobody has hit it for so long.
const QUIET: u64 = 3 * TPS;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum Limp {
    /// Hit too hard, about to turn away from what it was told to do.
    Noticed { since: u64, order: Order, resume: Option<Order> },
    /// On the way to `at` beside `field` or there; `back` is where it was, and
    /// `then` what it was doing.
    Away { field: EntityId, at: (i32, i32), back: (i32, i32), then: Order },
    /// Told to do something else.
    Told,
}

/// On the way to repairs or being repaired: it starts no fights.
pub fn away(e: &Entity) -> bool {
    matches!(e.tac.limp, Some(Limp::Away { .. }))
}

fn limit(e: &Entity) -> Option<f64> {
    unit_def(e)?["limp"].as_f64()
}

fn role(e: &Entity) -> &str {
    unit_def(e).and_then(|d| d["role"].as_str()).unwrap_or("")
}

impl Game {
    pub(super) fn update_limp(&mut self) {
        let tick = self.tick;
        let ids: Vec<EntityId> = self
            .entities
            .values()
            .filter(|e| e.kind == EntityKind::Unit && e.hp > 0 && (e.tac.limp.is_some() || e.hp < e.spec.hp) && limit(e).is_some())
            .filter(|e| !e.tac.raid && !e.tac.lock && !self.bots.contains_key(&e.owner))
            .map(|e| e.id)
            .collect();
        for id in ids {
            let e = &self.entities[&id];
            // Its men get out first (`autoload.rs`).
            if autoload::busy(e) {
                continue;
            }
            let low = f64::from(e.hp) < f64::from(e.spec.hp) * limit(e).unwrap_or(0.0);
            let next = match e.tac.limp.clone() {
                None if low && matches!(e.order, Order::Attack { .. } | Order::AttackMove { .. } | Order::Guard { .. } | Order::Idle) => {
                    Some(Limp::Noticed { since: tick, order: e.order.clone(), resume: e.resume.clone() })
                }
                // Its player is flying it out himself.
                None if low => Some(Limp::Told),
                None => None,
                Some(Limp::Told) => (e.hp * 5 < e.spec.hp * 3).then_some(Limp::Told),
                Some(Limp::Noticed { since, order, resume }) => {
                    // What it picks for itself on the way isn't an order.
                    let own = |o: &Order, r: &Option<Order>| if r.is_some() { r.clone() } else { Some(o.clone()) };
                    let ended = e.order == Order::Idle || matches!(own(&order, &resume), Some(Order::Idle | Order::Move { .. }));
                    if own(&e.order, &e.resume) != own(&order, &resume) && !ended {
                        Some(Limp::Told)
                    } else if tick < since + NOTICE {
                        Some(Limp::Noticed { since, order, resume })
                    } else if let Some((field, at)) = self.nearest_repairs(e) {
                        let then = own(&order, &resume).unwrap_or(Order::Idle);
                        let back = (e.x, e.z);
                        self.turn_away(id, at);
                        Some(Limp::Away { field, at, back, then })
                    } else {
                        Some(Limp::Told)
                    }
                }
                Some(Limp::Away { field, at, back, then }) => {
                    let there = distance_sq(e.x, e.z, at.0, at.1) < 6000 * 6000;
                    if e.order != (Order::Move { x: at.0, z: at.1 }) && !(there && e.order == Order::Idle) {
                        Some(Limp::Told)
                    } else if e.hp * 100 >= e.spec.hp * 95 {
                        self.come_back(id, back, then);
                        None
                    } else if self.entities.get(&field).is_none_or(|b| b.owner != e.owner) {
                        match self.nearest_repairs(e) {
                            Some((field, at)) => {
                                self.send_off(id, Order::Move { x: at.0, z: at.1 });
                                Some(Limp::Away { field, at, back, then })
                            }
                            None => Some(Limp::Told),
                        }
                    } else {
                        Some(Limp::Away { field, at, back, then })
                    }
                }
            };
            if let Some(e) = self.entities.get_mut(&id) {
                e.tac.limp = next;
            }
        }
    }

    /// The moment it breaks off, still over the fight. What it has to do before
    /// it leaves, such as letting its men out, belongs here.
    fn turn_away(&mut self, id: EntityId, at: (i32, i32)) {
        self.send_off(id, Order::Move { x: at.0, z: at.1 });
    }

    fn send_off(&mut self, id: EntityId, order: Order) {
        let Some(e) = self.entities.get_mut(&id) else { return };
        e.order = order;
        e.resume = None;
        e.leash = None;
        e.path.clear();
        e.path_target = None;
    }

    /// Back to where it left, and on with what it was told to do.
    fn come_back(&mut self, id: EntityId, back: (i32, i32), then: Order) {
        let on = match then {
            Order::Guard { .. } => return self.send_off(id, then),
            Order::AttackMove { x, z } if distance_sq(x, z, back.0, back.1) > 8000 * 8000 => Some(Waypoint::AttackMove { x, z }),
            Order::Attack { target } if self.entities.contains_key(&target) => Some(Waypoint::Attack { target }),
            _ => None,
        };
        self.send_off(id, Order::AttackMove { x: back.0, z: back.1 });
        if let (Some(w), Some(e)) = (on, self.entities.get_mut(&id)) {
            e.tac.orders.insert(0, w);
        }
    }

    /// The nearest airfield of its own, or else whatever repairs vehicles, and
    /// a place in the air beside it.
    fn nearest_repairs(&self, e: &Entity) -> Option<(EntityId, (i32, i32))> {
        let b = self
            .entities
            .values()
            .filter(|b| b.owner == e.owner && b.kind == EntityKind::Building && b.hp > 0 && b.construction.is_none())
            .filter(|b| matches!(role(b), "airfield" | "hq" | "factory" | "depot"))
            .min_by_key(|b| (role(b) != "airfield", distance_sq(b.x, b.z, e.x, e.z), b.id))?;
        let (dx, dz) = [(9000, 0), (-9000, 0), (0, 9000), (0, -9000), (6500, 6500), (-6500, -6500)][e.id as usize % 6];
        let h = self.half_extent_milli;
        Some((b.id, ((b.x + dx).clamp(-h, h), (b.z + dz).clamp(-h, h))))
    }

    /// Every third of a second: 2.5% of their health a second over an airfield.
    pub(super) fn mend_at_airfields(&mut self) {
        let tick = self.tick;
        let fields: Vec<(usize, i32, i32, i64)> = self
            .entities
            .values()
            .filter(|b| b.kind == EntityKind::Building && b.construction.is_none() && b.emp_ticks == 0 && role(b) == "airfield")
            .map(|b| (b.owner, b.x, b.z, i64::from(powers::radius_of(b)) + 16_000))
            .collect();
        let mut mended = Vec::new();
        for e in self.entities.values_mut() {
            if e.kind == EntityKind::Unit
                && e.hp > 0
                && e.hp < e.spec.hp
                && !e.tac.raid
                && tick.saturating_sub(e.hit_at) > QUIET
                && limit(e).is_some()
                && fields.iter().any(|f| f.0 == e.owner && distance_sq(f.1, f.2, e.x, e.z) < f.3 * f.3)
            {
                e.hp = (e.hp + ((e.spec.hp * 25 + 1500) / 3000).max(1)).min(e.spec.hp);
                if tick % 30 == 0 {
                    mended.push(GameEvent::Healed { id: e.id });
                }
            }
        }
        self.events.extend(mended);
    }
}
