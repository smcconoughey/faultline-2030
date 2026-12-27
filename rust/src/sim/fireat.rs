//! Force attack: fire on a spot of ground rather than on a unit.
//!
//! Units told to fire at a point walk until it is in range of their main
//! gun and then shell it every reload until given another order. Each shot
//! bursts on the spot: it hurts whatever of the other side (or nobody's)
//! stands there, wears down a bridge deck under it, and knocks down an
//! empty civilian building, which nothing else can touch. Fire on a bridge
//! or an empty building stops once it is down; fire on open ground goes on
//! until the player says otherwise.
//!
//! Allies and the shooter's own side are spared the blast. Rifles and other
//! light weapons hurt people but leave bridges and buildings standing (the
//! same rule as a bridge strike, see [`bridges`](super::bridges)).
//! Integer maths only, in tick order, so every peer agrees.
use super::bridges::BRIDGE_TARGET;
use super::{
    aircraft, damage_multiplier_milli, distance_sq, elevation, naval, Entity, EntityId, EntityKind, Game,
    GameError, GameEvent, Order, UnitClass, TICKS_PER_SECOND,
};
use std::collections::BTreeMap;

/// `Fired::target` of a shot at the ground (shared with bridge strikes:
/// there is no entity to name).
pub const GROUND_TARGET: EntityId = BRIDGE_TARGET;
/// Blast radius of a shot without splash of its own, milli-units.
const POINT_BLAST: i32 = 1_500;
/// Weapons that do less than this (thousandths) of their damage to
/// structures leave bridges and empty buildings alone.
const MIN_VS_STRUCTURE: i32 = 300;

/// Whether a unit can be told to fire at the ground: armed against ground
/// targets, and on the ground itself (aircraft and ships keep to their own
/// fire).
pub fn can_fire_at(e: &Entity) -> bool {
    e.kind == EntityKind::Unit
        && e.spec.damage > 0
        && e.spec.ag
        && e.spec.class != UnitClass::Aircraft
        && !naval::is_naval(e)
        && !aircraft::airborne(e)
}

/// Share (thousandths) of a unit's damage that a structure takes from it:
/// 0 for weapons too light to hurt one.
fn vs_structure(e: &Entity) -> i32 {
    let m = damage_multiplier_milli(e.spec.damage_kind, UnitClass::Building);
    if m < MIN_VS_STRUCTURE {
        0
    } else {
        m * e.spec.bld_bonus_milli.max(0) / 1000
    }
}

impl Game {
    /// Order units to fire at the ground at (x, z).
    pub(crate) fn order_fire_at(
        &mut self,
        owner: usize,
        ids: &[EntityId],
        x: i32,
        z: i32,
    ) -> Result<(), GameError> {
        if ids.is_empty() || ids.len() > super::MAX_ORDER_IDS || !self.in_bounds(x, z) {
            return Err(GameError::InvalidCommand);
        }
        let mut any = false;
        for id in ids {
            let Some(e) = self.entities.get_mut(id) else {
                continue;
            };
            if e.owner != owner || e.inside.is_some() || !can_fire_at(e) {
                continue;
            }
            e.order = Order::FireAt { x, z };
            e.tac.queue.clear();
            e.tac.clear_at = None;
            e.tac.clear_go = None;
            e.tac.clear_ticks = 0;
            e.tac.clear_stall = 0;
            e.resume = None;
            e.leash = None;
            e.path.clear();
            e.path_index = 0;
            e.path_target = None;
            e.path_retry = 0;
            any = true;
        }
        if any {
            Ok(())
        } else {
            Err(GameError::InvalidCommand)
        }
    }

    /// The civilian building (index into [`Game::civ`]) whose walls stand
    /// on (x, z), standing or ruined.
    pub fn civ_slot_at(&self, x: i32, z: i32) -> Option<usize> {
        let t = self.terrain.as_ref()?;
        self.civ
            .iter()
            .enumerate()
            .filter_map(|(i, s)| {
                let site = t.civ.get(s.site as usize)?;
                let d = distance_sq(site.x, site.z, x, z);
                (d <= i64::from(s.r + 1_000).pow(2)).then_some((i, d))
            })
            .min_by_key(|&(_, d)| d)
            .map(|(i, _)| i)
    }

    /// Whether fire at (x, z) has nothing left to do: it was on a bridge
    /// that has fallen, or on a civilian building that is now a ruin.
    fn fire_at_done(&self, x: i32, z: i32) -> bool {
        if let Some(b) = self.bridge_at(x, z) {
            return self.bridges[b].down;
        }
        self.civ_slot_at(x, z).is_some_and(|i| self.civ[i].ruined)
    }

    /// Units firing at the ground: walk into range, then shell the spot.
    /// Hits on units and held buildings go into this tick's `damage`.
    pub(crate) fn update_fire_at(
        &mut self,
        damage: &mut BTreeMap<EntityId, i32>,
        hit_by: &mut BTreeMap<EntityId, (usize, EntityId)>,
    ) {
        let ids: Vec<EntityId> = self
            .entities
            .values()
            .filter(|e| matches!(e.order, Order::FireAt { .. }))
            .map(|e| e.id)
            .collect();
        let tick = self.tick;
        for id in ids {
            let Some(e) = self.entities.get(&id) else {
                continue;
            };
            let Order::FireAt { x, z } = e.order else {
                continue;
            };
            if e.inside.is_some() || self.fire_at_done(x, z) {
                let e = self.entities.get_mut(&id).expect("listed above");
                e.order = Order::Idle;
                e.tac.clear_go = None;
                e.tac.clear_at = None;
                continue;
            }
            let d = distance_sq(e.x, e.z, x, z);
            let reach = elevation::range_down_to(self.terrain.as_ref(), e, x, z, f64::from(e.spec.range_milli)) as i64;
            let stalled = e.tac.clear_stall >= TICKS_PER_SECOND * 2 && d <= (reach * 3 / 2).pow(2);
            let e = self.entities.get_mut(&id).expect("listed above");
            if d > reach.pow(2) && !stalled {
                // Close in on the spot; the main loop does the walking.
                if e.tac.clear_at == Some((x, z)) && e.tac.clear_go.is_some() {
                    if d >= e.tac.clear_best {
                        e.tac.clear_stall += 1;
                    } else {
                        e.tac.clear_stall = 0;
                        e.tac.clear_best = d;
                    }
                } else {
                    e.tac.clear_stall = 0;
                    e.tac.clear_best = d;
                }
                e.tac.clear_at = Some((x, z));
                e.tac.clear_go = Some((x, z));
                continue;
            }
            e.tac.clear_at = Some((x, z));
            e.tac.clear_go = None;
            e.path.clear();
            e.path_index = 0;
            e.path_target = None;
            if e.cooldown > 0 || e.emp_ticks > 0 {
                continue;
            }
            e.cooldown = e.spec.reload_ticks.max(1);
            e.fired_at = Some(tick);
            let shooter = e.clone();
            self.events.push(GameEvent::Fired {
                by: id,
                target: GROUND_TARGET,
                kind: shooter.spec.damage_kind,
                splash_milli: shooter.spec.splash_milli,
                from: (shooter.x, shooter.z),
                to: (x, z),
                flight: 0,
                round: 0,
            });
            self.ground_burst(&shooter, (x, z), damage, hit_by);
            if super::edges::fires::is_arty(&shooter) {
                self.scorch(shooter.owner, (x, z), shooter.spec.splash_milli);
            }
        }
    }

    /// One shot from `by` bursting on the ground at `at`.
    fn ground_burst(
        &mut self,
        by: &Entity,
        at: (i32, i32),
        damage: &mut BTreeMap<EntityId, i32>,
        hit_by: &mut BTreeMap<EntityId, (usize, EntityId)>,
    ) {
        let r = by.spec.splash_milli.max(POINT_BLAST);
        let team = self.players[by.owner].team;
        let kind = by.spec.damage_kind;
        let base = i64::from(by.spec.damage);
        // Units and held buildings of the other side (buildings by their
        // walls, roughly: a few metres more reach).
        for o in self.entities.values() {
            if o.inside.is_some()
                || aircraft::airborne(o)
                || o.id == by.id
                || self.players[o.owner].team == team
            {
                continue;
            }
            let reach = if o.kind == EntityKind::Building {
                r + 3_000
            } else {
                r
            };
            if distance_sq(o.x, o.z, at.0, at.1) > i64::from(reach).pow(2) {
                continue;
            }
            let m = i64::from(damage_multiplier_milli(kind, o.spec.class));
            let amount = base * m / 1000 * o.perks.taken(kind, false) / 1000;
            if amount > 0 {
                *damage.entry(o.id).or_default() += amount as i32;
                hit_by.insert(o.id, (by.owner, by.id));
            }
        }
        let heavy = i64::from(vs_structure(by));
        if heavy == 0 {
            return;
        }
        let amount = (base * heavy / 1000) as i32;
        // A bridge deck under the burst.
        if let Some(b) = self.bridge_at(at.0, at.1) {
            self.hurt_bridge(b, amount);
        }
        // An empty civilian building there comes down.
        if let Some(i) = self.civ_slot_at(at.0, at.1) {
            let slot = &mut self.civ[i];
            if let Some(v) = slot.vacant.as_mut() {
                v.hp -= amount;
                if v.hp <= 0 {
                    let (id, at) = (slot.id, (v.x, v.z));
                    let catalog_id = v.catalog_id.clone();
                    self.ruin_civ(id);
                    self.events
                        .push(GameEvent::CivRuined { id, at, catalog_id });
                }
            }
        }
    }
}
