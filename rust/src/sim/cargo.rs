//! Coalition Supply Drop Zone: every 90 s (first after 45) a Globemaster
//! flies in from the map edge, drops a pallet of cash on the zone and turns
//! back. Shoot it down and the money is lost. (`dropzone` and the `drop` /
//! `leave` orders in sim.js.)

use crate::data::Look;
use super::abilities::unit_def;
use super::ai::DIRS;
use super::{EntityId, EntityKind, Game, GameEvent, Order, TICKS_PER_SECOND};

const TPS: u32 = TICKS_PER_SECOND;
const FIRST: u32 = 45 * TPS;
const EVERY: u32 = 90 * TPS;
const PLANE: &str = "c_cargo";

impl Game {
    pub(crate) fn update_cargo(&mut self) {
        let low: Vec<bool> = self.players.iter().map(|p| p.low_power).collect();
        // Drop zones count down and call in a flight.
        let mut flights = Vec::new();
        for b in self.entities.values_mut() {
            if b.kind != EntityKind::Building
                || b.construction.is_some()
                || unit_def(b).is_none_or(|d| d.look("role") != "dropzone")
            {
                continue;
            }
            if b.drop_timer == 0 {
                b.drop_timer = FIRST;
            }
            if b.emp_ticks > 0 || low[b.owner] {
                continue;
            }
            b.drop_timer -= 1;
            if b.drop_timer == 0 {
                b.drop_timer = EVERY;
                flights.push((b.id, b.owner, b.x, b.z));
            }
        }
        for (zone, owner, x, z) in flights {
            // Come in from the edge beyond the zone, a little off its bearing.
            let best = (0..32)
                .max_by_key(|&i| {
                    let (dx, dz) = DIRS[i];
                    ((dx * f64::from(x) + dz * f64::from(z)) * 1000.0) as i64
                })
                .unwrap_or(0);
            let jitter = (self.rng.next_u32() % 5) as usize;
            let (dx, dz) = DIRS[(best + 30 + jitter) % 32];
            let half = f64::from(self.half_extent_milli);
            let lim = self.half_extent_milli - 8000;
            let ex = ((dx * half * 1.6) as i32).clamp(-lim, lim);
            let ez = ((dz * half * 1.6) as i32).clamp(-lim, lim);
            let Some(spec) = super::UnitSpec::from_catalog(PLANE) else {
                continue;
            };
            if let Ok(id) = self.insert_entity(
                owner,
                EntityKind::Unit,
                ex,
                ez,
                spec,
                Some(PLANE.into()),
                None,
            ) {
                let e = self.entities.get_mut(&id).expect("just made");
                e.order = Order::Move { x, z };
                // Back out the way it came, not across the map over the enemy.
                e.cargo_run = Some((zone, ex, ez, false));
                self.events.push(GameEvent::CargoInbound { owner, zone });
            }
        }
        // Flights on their way in or out.
        let runs: Vec<(EntityId, EntityId, i32, i32, bool)> = self
            .entities
            .values()
            .filter_map(|e| {
                e.cargo_run
                    .map(|(zone, ox, oz, done)| (e.id, zone, ox, oz, done))
            })
            .collect();
        for (id, zone, ox, oz, done) in runs {
            let zone_at = self
                .entities
                .get(&zone)
                .filter(|b| b.hp > 0)
                .map(|b| (b.x, b.z));
            let e = self.entities.get_mut(&id).expect("listed");
            let near = |x: i32, z: i32, r: f64| {
                crate::sim::exact_hypot(f64::from(e.x - x) / 1000.0, f64::from(e.z - z) / 1000.0) < r
            };
            match (done, zone_at) {
                (false, Some((x, z))) => {
                    if near(x, z, 7.0) {
                        let amount = unit_def(e)
                            .and_then(|d| d.look("cost").as_f64())
                            .unwrap_or(1200.0) as i32;
                        let owner = e.owner;
                        e.cargo_run = Some((zone, ox, oz, true));
                        e.order = Order::Move { x: ox, z: oz };
                        self.players[owner].credits =
                            self.players[owner].credits.saturating_add(amount);
                        self.events.push(GameEvent::CargoDropped {
                            owner,
                            zone,
                            amount,
                            at: (x, z),
                        });
                    } else if !matches!(e.order, Order::Move { x: mx, z: mz } if mx == x && mz == z)
                    {
                        e.order = Order::Move { x, z };
                    }
                }
                _ => {
                    if !done {
                        e.cargo_run = Some((zone, ox, oz, true));
                    }
                    e.order = Order::Move { x: ox, z: oz };
                    let edge = self.half_extent_milli - 6000;
                    if e.x.abs() > edge || e.z.abs() > edge || near(ox, oz, 10.0) {
                        self.entities.remove(&id);
                        self.events.push(GameEvent::Departed { id });
                    }
                }
            }
        }
    }
}
