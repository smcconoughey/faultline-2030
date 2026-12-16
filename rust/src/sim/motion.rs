//! Keeping units apart, ported from sim.js ("movement" and "commands"):
//!
//! - `formation`: a group order spreads the group into an auto formation
//!   by role (scouts, armour, infantry, support, artillery) facing the way
//!   it travels, so units are not all sent to one point;
//! - `separate`: every tick units of the same layer (ground or helicopter)
//!   that overlap push each other apart, the one still moving giving way
//!   less; never into a blocked cell;
//! - arrival: a unit close to its goal stops once a friendly unit that has
//!   already stopped stands in the way, instead of shoving into it;
//! - stuck: a unit that barely moves for over a second asks for a new path,
//!   and gives up after a few tries or when it is nearly there.
//!
//! Everything is integer maths on milli-units so lockstep peers agree.

use std::collections::HashMap;

use super::*;

/// Footprint radius of a unit, milli-units (`def.r` in data.js).
pub(super) fn radius(e: &Entity) -> i64 {
    e.catalog_id
        .as_deref()
        .and_then(|id| crate::data::GameCatalog::embedded().unit(id))
        .and_then(|d| d["r"].as_f64())
        .map_or(1000, |r| (r * 1000.0) as i64)
}

fn fixed_wing(e: &Entity) -> bool {
    e.catalog_id
        .as_deref()
        .and_then(|id| crate::data::GameCatalog::embedded().unit(id))
        .is_some_and(|d| {
            d["fw"].as_bool() == Some(true) || d["fw"].as_f64().is_some_and(|v| v > 0.0)
        })
}

/// Where a unit goes in an auto formation.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Role {
    Recon = 0,
    Armor = 1,
    Infantry = 2,
    Support = 3,
    Artillery = 4,
    Air = 5,
}

pub(super) fn role_of(e: &Entity) -> Role {
    if e.spec.class == UnitClass::Aircraft || airborne(e) {
        return Role::Air;
    }
    let d = e
        .catalog_id
        .as_deref()
        .and_then(|id| crate::data::GameCatalog::embedded().unit(id));
    let flag = |k: &str| d.is_some_and(|d| tactics::has(&d[k]));
    let tag = |t: &str| {
        d.is_some_and(|d| {
            d["tags"]
                .as_array()
                .is_some_and(|a| a.iter().any(|v| v == t))
        })
    };
    if tag("arty") || e.spec.min_range_milli > 0 {
        return Role::Artillery;
    }
    if e.spec.damage <= 0
        || flag("sup")
        || flag("heal")
        || flag("revive")
        || tag("aa")
        || d.is_some_and(|d| !d["role"].is_null())
    {
        return Role::Support;
    }
    if flag("paint") || e.kit.as_deref() == Some("scout") {
        return Role::Recon;
    }
    if e.spec.class == UnitClass::Infantry {
        Role::Infantry
    } else {
        Role::Armor
    }
}

fn travelling(o: &Order) -> bool {
    matches!(
        o,
        Order::Move { .. }
            | Order::AttackMove { .. }
            | Order::Enter { .. }
            | Order::Capture { .. }
            | Order::Build { .. }
            | Order::Haul { .. }
            | Order::Attack { .. }
    )
}

fn goal(o: &Order) -> Option<(i32, i32)> {
    match o {
        Order::Move { x, z } | Order::AttackMove { x, z } => Some((*x, *z)),
        _ => None,
    }
}

impl Game {
    /// Slots for a group order to (x, z): one per unit.
    ///
    /// Ground groups take an auto formation facing the way they travel:
    /// scouts screen ahead, armour leads in a shallow wedge, infantry
    /// follows the armour in staggered, well spaced rows (or leads when
    /// there is no armour), support and air defense keep to the middle
    /// behind the fighting ranks, and artillery stands off at the rear,
    /// spread wide against counter-battery fire. Aircraft keep a loose box.
    pub(super) fn formation(
        &self,
        ids: &[EntityId],
        x: i32,
        z: i32,
    ) -> BTreeMap<EntityId, (i32, i32)> {
        let mut out = BTreeMap::new();
        let units: Vec<&Entity> = ids
            .iter()
            .filter_map(|id| self.entities.get(id))
            .filter(|e| e.kind == EntityKind::Unit)
            .collect();
        if units.is_empty() {
            return out;
        }
        let n = units.len() as i64;
        let (cx, cz) = (
            units.iter().map(|e| i64::from(e.x)).sum::<i64>() / n,
            units.iter().map(|e| i64::from(e.z)).sum::<i64>() / n,
        );
        // Facing: unit vector from the group's centre to the goal (thousandths).
        let (dx, dz) = (i64::from(x) - cx, i64::from(z) - cz);
        let l = isqrt((dx * dx + dz * dz) as u64) as i64;
        let (sa, ca) = if l == 0 {
            (0, 1000)
        } else {
            (dx * 1000 / l, dz * 1000 / l)
        };
        // Local (side, forward) -> world.
        let place = |side: i64, fwd: i64| -> (i32, i32) {
            let tx = i64::from(x) + (side * ca + fwd * sa) / 1000;
            let tz = i64::from(z) + (-side * sa + fwd * ca) / 1000;
            let h = i64::from(self.half_extent_milli) - 6000;
            (tx.clamp(-h, h) as i32, tz.clamp(-h, h) as i32)
        };
        let lateral =
            |e: &Entity| (i64::from(e.x) - cx) * ca / 1000 - (i64::from(e.z) - cz) * sa / 1000;
        let mut ranks: [Vec<&Entity>; 6] = Default::default();
        for e in &units {
            ranks[role_of(e) as usize].push(e);
        }
        let ground = |r: &[&Entity]| -> bool { !r.is_empty() };
        if units.len() == 1 && !ranks[Role::Air as usize].is_empty() {
            out.insert(units[0].id, (x, z));
            return out;
        }
        if units.len() == 1 {
            out.insert(units[0].id, self.free_slot(units[0], x, z));
            return out;
        }
        let main_ranks = [Role::Armor, Role::Infantry, Role::Support, Role::Artillery];
        let any_main = main_ranks.iter().any(|r| ground(&ranks[*r as usize]));
        let mut front = 0i64;
        let mut first = true;
        for role in [
            Role::Recon,
            Role::Armor,
            Role::Infantry,
            Role::Support,
            Role::Artillery,
            Role::Air,
        ] {
            let mut us = ranks[role as usize].clone();
            if us.is_empty() {
                continue;
            }
            // Left to right by where they stand now, so paths don't cross.
            us.sort_by_key(|e| (lateral(e), e.id));
            let mr = us.iter().map(|e| radius(e)).max().unwrap_or(1000);
            let (spacing, per_row, wedge, stagger, gap) = match role {
                Role::Recon => ((mr * 4).max(8000), 6, false, false, 0),
                Role::Armor => ((mr * 33 / 10).max(5500), 7, true, false, 6000),
                Role::Infantry => ((mr * 4).max(3000), 8, false, true, 7000),
                Role::Support => ((mr * 33 / 10).max(4000), 6, false, false, 7000),
                Role::Artillery => ((mr * 4).max(8000), 6, false, true, 18_000),
                Role::Air => ((mr * 33 / 10).max(4000), 5, false, false, 0),
            };
            let base = match role {
                // Scouts screen 12 m ahead of the main body.
                Role::Recon => {
                    if any_main {
                        12_000
                    } else {
                        0
                    }
                }
                Role::Air => 0,
                _ => {
                    let b = if first { 0 } else { front - gap };
                    first = false;
                    b
                }
            };
            let k = us.len() as i64;
            let rows = (k + per_row - 1) / per_row;
            for (i, e) in us.iter().enumerate() {
                let i = i as i64;
                let row = i / per_row;
                let in_row = if row == rows - 1 {
                    k - row * per_row
                } else {
                    per_row
                };
                let col = i % per_row;
                let mut side = (2 * col - (in_row - 1)) * spacing / 2;
                if stagger && row % 2 == 1 {
                    side += spacing / 2;
                }
                let mut fwd = base - row * spacing * 8 / 10;
                if wedge {
                    // Flanks set back: a shallow V pointing at the goal.
                    fwd -= side.abs() * 4 / 10;
                }
                let (tx, tz) = place(side, fwd);
                let slot = if role == Role::Air {
                    (tx, tz)
                } else {
                    self.free_slot(e, tx, tz)
                };
                out.insert(e.id, slot);
                if role != Role::Recon && role != Role::Air {
                    front = front.min(fwd);
                }
            }
        }
        out
    }

    /// The nearest walkable cell centre to (x, z) for this unit, or (x, z).
    fn free_slot(&self, e: &Entity, x: i32, z: i32) -> (i32, i32) {
        if e.spec.class == UnitClass::Aircraft {
            return (x, z);
        }
        let Some(t) = self.terrain.as_ref() else {
            return (x, z);
        };
        if naval::is_naval(e) {
            // Ships keep to the water they float in.
            let (sx, sz) = t.world_cell(e.x, e.z);
            let (cx, cz) = t.world_cell(x, z);
            let body = t.water_body(sx, sz);
            return t
                .nearest_water(cx, cz, body, 40, 2)
                .map_or((x, z), |(a, b)| if (a, b) == (cx, cz) { (x, z) } else { t.cell_center(a, b) });
        }
        let inf = e.spec.class == UnitClass::Infantry;
        let (cx, cz) = t.world_cell(x, z);
        if t.walkable_cell(cx, cz, inf) {
            return (x, z);
        }
        t.nearest_walkable(cx, cz, inf, 8)
            .map_or((x, z), |(a, b)| t.cell_center(a, b))
    }

    /// Push overlapping units apart, stop arrivals at a crowd, and repath
    /// units that are stuck. `before` holds positions from the start of the tick.
    pub(super) fn separate(&mut self, before: &BTreeMap<EntityId, Entity>, blocked: &BuildingGrid) {
        struct U {
            id: EntityId,
            x: i64,
            z: i64,
            r: i64,
            air: bool,
            sea: bool,
            inf: bool,
            moving: bool,
        }
        let us: Vec<U> = self
            .entities
            .values()
            .filter(|e| e.kind == EntityKind::Unit && e.inside.is_none() && !e.parked && e.hp > 0)
            .filter(|e| !(e.spec.class == UnitClass::Aircraft && fixed_wing(e)))
            .map(|e| U {
                id: e.id,
                x: i64::from(e.x),
                z: i64::from(e.z),
                r: radius(e),
                air: e.spec.class == UnitClass::Aircraft,
                sea: naval::is_naval(e),
                inf: e.spec.class == UnitClass::Infantry,
                moving: travelling(&e.order) || !e.path.is_empty(),
            })
            .collect();
        // 4 m buckets.
        const B: i64 = 4000;
        let mut buckets: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        for (i, u) in us.iter().enumerate() {
            buckets
                .entry((u.x.div_euclid(B), u.z.div_euclid(B)))
                .or_default()
                .push(i);
        }
        let owner_of = |id: EntityId| self.entities.get(&id).map_or(usize::MAX, |e| e.owner);
        let mut pushes: Vec<(EntityId, i64, i64)> = Vec::new();
        let mut arrive: Vec<EntityId> = Vec::new();
        for u in &us {
            let reach = u.r + 2400;
            let (bx, bz) = (u.x.div_euclid(B), u.z.div_euclid(B));
            let span = reach / B + 1;
            let (mut px, mut pz) = (0i64, 0i64);
            let mut crowd = false;
            let goal = self
                .entities
                .get(&u.id)
                .and_then(|e| goal(&e.order).filter(|_| e.path_index + 1 >= e.path.len()));
            for gx in bx - span..=bx + span {
                for gz in bz - span..=bz + span {
                    let Some(list) = buckets.get(&(gx, gz)) else {
                        continue;
                    };
                    for &j in list {
                        let o = &us[j];
                        if o.id == u.id || o.air != u.air || o.sea != u.sea {
                            continue;
                        }
                        let (dx, dz) = (u.x - o.x, u.z - o.z);
                        let d2 = dx * dx + dz * dz;
                        // Arrival: a stopped friend stands between us and a goal close by.
                        if let Some((tx, tz)) = goal {
                            let lim = (u.r + o.r) * 1120 / 1000;
                            if !o.moving
                                && !u.air
                                && d2 < lim * lim
                                && owner_of(o.id) == owner_of(u.id)
                            {
                                let to_goal = isqrt(
                                    ((i64::from(tx) - u.x).pow(2) + (i64::from(tz) - u.z).pow(2))
                                        as u64,
                                ) as i64;
                                let o_goal = isqrt(
                                    ((i64::from(tx) - o.x).pow(2) + (i64::from(tz) - o.z).pow(2))
                                        as u64,
                                ) as i64;
                                if to_goal < 16_000 && o_goal < to_goal + 1000 {
                                    crowd = true;
                                }
                            }
                        }
                        let min = (u.r + o.r)
                            * if u.air {
                                1100
                            } else if u.inf {
                                920
                            } else {
                                1150
                            }
                            / 1000;
                        if d2 >= min * min {
                            continue;
                        }
                        let l = isqrt(d2 as u64) as i64;
                        let f = if u.moving && !o.moving { 250 } else { 500 };
                        let k = (min - l) * f / min.max(1);
                        if l < 10 {
                            // Exactly on top of each other: split along a bearing picked
                            // from the pair, opposite ways for the two units.
                            let (lo, hi) = (u.id.min(o.id), u.id.max(o.id));
                            let (bx, bz) =
                                super::ai::DIRS[((lo as usize) * 7 + (hi as usize) * 13) % 32];
                            let sgn = if u.id == lo { 1.0 } else { -1.0 };
                            px += (bx * sgn * k as f64) as i64 + 1;
                            pz += (bz * sgn * k as f64) as i64;
                        } else {
                            px += dx * k / l;
                            pz += dz * k / l;
                        }
                    }
                }
            }
            if crowd && (self.tick + u64::from(u.id)) % 3 == 0 {
                arrive.push(u.id);
            }
            if px != 0 || pz != 0 {
                pushes.push((u.id, px.clamp(-350, 350), pz.clamp(-350, 350)));
            }
        }
        let terrain = self.terrain.clone();
        let h = i64::from(self.half_extent_milli) - 4000;
        for (id, px, pz) in pushes {
            let Some(e) = self.entities.get_mut(&id) else {
                continue;
            };
            let (nx, nz) = (
                (i64::from(e.x) + px).clamp(-h, h) as i32,
                (i64::from(e.z) + pz).clamp(-h, h) as i32,
            );
            let ok = match terrain.as_ref() {
                None => true,
                Some(_) if e.spec.class == UnitClass::Aircraft => true,
                Some(t) => {
                    let sea = naval::is_naval(e);
                    let free = |x: i32, z: i32| {
                        let (cx, cz) = t.world_cell(x, z);
                        naval::passable(t, e, cx, cz) && (sea || !blocked.blocked(cx, cz))
                    };
                    free(nx, nz) || !free(e.x, e.z)
                }
            };
            if ok {
                e.x = nx;
                e.z = nz;
            }
        }
        for id in arrive {
            if let Some(e) = self.entities.get_mut(&id) {
                e.order = Order::Idle;
                e.path.clear();
                e.path_index = 0;
                e.path_target = None;
            }
        }
        // Stuck: barely moved for 40 ticks while trying to go somewhere.
        let tps = TICKS_PER_SECOND as i64;
        for e in self.entities.values_mut() {
            if e.kind != EntityKind::Unit
                || e.inside.is_some()
                || e.spec.class == UnitClass::Aircraft
            {
                continue;
            }
            // Only plain moves: attack-moving units stand still to fight.
            let Order::Move { x: gx, z: gz } = e.order else {
                e.stuck = 0;
                continue;
            };
            let Some(b) = before.get(&e.id) else { continue };
            let moved2 = (i64::from(e.x - b.x)).pow(2) + (i64::from(e.z - b.z)).pow(2);
            let step = i64::from(e.spec.speed_milli) / tps / 4;
            if moved2 < step * step {
                e.stuck += 1;
                if e.stuck > 40 {
                    e.stuck = 0;
                    let r = radius(e);
                    let near = (i64::from(gx - e.x)).pow(2) + (i64::from(gz - e.z)).pow(2)
                        < (5000 + 2 * r).pow(2);
                    e.stuck_tries += 1;
                    if near || e.stuck_tries > 4 {
                        e.stuck_tries = 0;
                        e.order = Order::Idle;
                    }
                    e.path.clear();
                    e.path_index = 0;
                    e.path_target = None;
                    e.path_retry = 0;
                }
            } else if e.stuck > 0 {
                e.stuck -= 1;
            }
        }
    }
}
