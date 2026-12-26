//! Keeping units apart, ported from sim.js ("movement" and "commands"):
//!
//! - `formation`: a group order spreads the group into an auto formation
//!   by role (scouts, armour, infantry, support, artillery) facing the way
//!   it travels, so units are not all sent to one point;
//! - `separate`: every tick units of the same layer (ground or helicopter)
//!   that overlap push each other apart, the one still moving giving way
//!   less; never into a blocked cell;
//! - steering: a moving unit that has another unit just ahead sidesteps
//!   around it (both keep right when they meet head on), and idle friendly
//!   units step aside for friends driving through them;
//! - arrival: a unit stops short only when a stopped friend already stands
//!   on its own slot and it is touching that friend, not whenever a friend
//!   is somewhere ahead;
//! - stuck: a unit that barely moves for over a second asks for a new path
//!   with a sidestep, tries harder before giving up, and counts as arrived
//!   when it is nearly there;
//! - pass-through: a unit on the move walks through idle friendly infantry
//!   (they step aside) and dug-in positions instead of steering round the
//!   whole group; friends heading the same way follow instead of
//!   overtaking, and nobody sidesteps in the last few metres of a move, so
//!   a clumped group settles instead of spinning;
//! - drift-back only to a home spot nobody else has taken;
//! - formation slots never fall inside buildings or on blocked ground.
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
        self.formation_aimed(ids, x, z, None, 0)
    }

    /// [`Self::formation`] with the facing given (a direction in any
    /// units, from the right-drag) instead of the way the group travels,
    /// and an optional frontage: `width` milli-units sets how many stand in
    /// each row (0 = the role's usual row length).
    pub(super) fn formation_aimed(
        &self,
        ids: &[EntityId],
        x: i32,
        z: i32,
        face: Option<(i64, i64)>,
        width: i64,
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
        let (dx, dz) = face.unwrap_or((i64::from(x) - cx, i64::from(z) - cz));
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
            // A dragged frontage: as many abreast as fit across it.
            let per_row = if width > 0 && role != Role::Air {
                (width / spacing + 1).clamp(2, 20)
            } else {
                per_row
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
                // Vehicles are longer than wide: rows further apart than files.
                let deep = if role == Role::Infantry { 8 } else { 13 };
                let mut fwd = base - row * spacing * deep / 10;
                if wedge {
                    // Flanks set back: a shallow V pointing at the goal.
                    fwd -= side.abs() * 4 / 10;
                }
                let (tx, tz) = place(side, fwd);
                let slot = if role == Role::Air {
                    (tx, tz)
                } else {
                    let (tx, tz) = self.same_side((x, z), (tx, tz));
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

    /// Where each unit of an aimed group would stand (the desktop's preview
    /// of a right-drag): the same slots [`Command::Aim`] hands out.
    pub fn aim_slots(
        &self,
        ids: &[EntityId],
        x: i32,
        z: i32,
        fx: i32,
        fz: i32,
        width: i32,
    ) -> Vec<(EntityId, (i32, i32))> {
        let face = (fx != 0 || fz != 0).then_some((i64::from(fx), i64::from(fz)));
        self.formation_aimed(ids, x, z, face, i64::from(width.max(0)))
            .into_iter()
            .collect()
    }

    /// The right-drag order: move into formation facing (fx, fz), and turn
    /// that way on arrival.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn order_aim(
        &mut self,
        owner: usize,
        ids: &[EntityId],
        x: i32,
        z: i32,
        (fx, fz): (i32, i32),
        width: i32,
        attack: bool,
    ) -> Result<(), GameError> {
        if !self.in_bounds(x, z)
            || ids.is_empty()
            || ids.len() > MAX_ORDER_IDS
            || !(-1000..=1000).contains(&fx)
            || !(-1000..=1000).contains(&fz)
            || (fx == 0 && fz == 0)
            || !(0..=120_000).contains(&width)
        {
            return Err(GameError::InvalidCommand);
        }
        for id in ids {
            match self.entities.get(id) {
                None => return Err(GameError::EntityNotFound),
                Some(e) if e.owner != owner => return Err(GameError::Unauthorized),
                Some(e) if e.kind != EntityKind::Unit => return Err(GameError::InvalidCommand),
                Some(_) => {}
            }
        }
        let free: Vec<EntityId> = ids
            .iter()
            .copied()
            .filter(|id| self.entities.get(id).is_some_and(|e| e.inside.is_none()))
            .collect();
        let slots = self.formation_aimed(&free, x, z, Some((i64::from(fx), i64::from(fz))), i64::from(width));
        let l = isqrt((i64::from(fx).pow(2) + i64::from(fz).pow(2)) as u64).max(1) as i64;
        let face = ((i64::from(fx) * 1000 / l) as i16, (i64::from(fz) * 1000 / l) as i16);
        for id in free {
            let Some(&(sx, sz)) = slots.get(&id) else {
                continue;
            };
            let e = self.entities.get_mut(&id).expect("checked");
            // The same order again (bots repeat theirs) keeps the stuck count.
            let same = match e.order {
                Order::Move { x, z } | Order::AttackMove { x, z } => (i64::from(x - sx)).pow(2) + (i64::from(z - sz)).pow(2) < 3000i64.pow(2),
                _ => false,
            };
            e.order = if attack {
                Order::AttackMove { x: sx, z: sz }
            } else {
                Order::Move { x: sx, z: sz }
            };
            e.tac.hold_face = face;
            e.tac.queue.clear();
            if !same {
                e.stuck = 0;
                e.stuck_tries = 0;
            }
            e.sweep = None;
            e.resume = None;
            e.leash = None;
            e.path.clear();
            e.path_index = 0;
            e.path_target = None;
            e.path_retry = 0;
        }
        Ok(())
    }

    /// A slot over a cliff's edge comes back toward the goal, so a group
    /// sent up a mountain does not leave half of itself at the foot.
    fn same_side(&self, goal: (i32, i32), slot: (i32, i32)) -> (i32, i32) {
        let Some(t) = self.terrain.as_ref() else {
            return slot;
        };
        let level = elevation::ground(t, goal.0, goal.1);
        (0..8)
            .map(|k| (slot.0 + (goal.0 - slot.0) / 8 * k, slot.1 + (goal.1 - slot.1) / 8 * k))
            .find(|p| (elevation::ground(t, p.0, p.1) - level).abs() <= elevation::EDGE_CAP)
            .unwrap_or(goal)
    }

    /// The nearest walkable cell centre to (x, z) for this unit, outside
    /// every building footprint, or (x, z).
    pub(super) fn free_slot(&self, e: &Entity, x: i32, z: i32) -> (i32, i32) {
        if e.spec.class == UnitClass::Aircraft || airborne(e) {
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
        self.clear_spot(x, z, e.spec.class == UnitClass::Infantry)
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
            /// A supply truck at work: longer than its circle, so it keeps more room.
            haul: bool,
            /// Standing there to load or unload.
            busy: bool,
            moving: bool,
            /// Not driving this tick: parked, or firing from where it stands.
            still: bool,
            /// How far it drives in a tick.
            step: i64,
            /// Heading while moving, thousandths (0, 0 when not known).
            hx: i64,
            hz: i64,
            owner: usize,
            /// Dug in with its group: stays put, friends walk through.
            anchored: bool,
            /// Close to the end of its move: no more sidestepping.
            near_goal: bool,
            /// One of Orlov's tanks at the wheel, and what it runs over.
            rolls: bool,
            soft: bool,
        }
        let heading = |e: &Entity| -> (i64, i64) {
            let (mut dx, mut dz) = before
                .get(&e.id)
                .map_or((0, 0), |b| (i64::from(e.x - b.x), i64::from(e.z - b.z)));
            if dx == 0 && dz == 0 {
                if let Some(&(wx, wz)) = e.path.get(e.path_index) {
                    (dx, dz) = (i64::from(wx - e.x), i64::from(wz - e.z));
                } else if let Some((gx, gz)) = goal(&e.order) {
                    (dx, dz) = (i64::from(gx - e.x), i64::from(gz - e.z));
                }
            }
            let l = isqrt((dx * dx + dz * dz) as u64) as i64;
            if l == 0 {
                (0, 0)
            } else {
                (dx * 1000 / l, dz * 1000 / l)
            }
        };
        let rollers = self.rollers();
        let some_roll = rollers.contains(&true);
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
                haul: matches!(e.order, Order::Haul { .. }),
                busy: matches!(e.order, Order::Haul { phase: HaulPhase::Loading | HaulPhase::Unloading, .. }),
                moving: travelling(&e.order) || !e.path.is_empty(),
                still: before.get(&e.id).is_some_and(|b| (b.x, b.z) == (e.x, e.z)) || !travelling(&e.order) && e.path.is_empty(),
                step: i64::from(e.spec.speed_milli) / TICKS_PER_SECOND as i64,
                hx: 0,
                hz: 0,
                owner: e.owner,
                anchored: e.dig.stage() > super::DigStage::None || edges::fires::planted(e),
                near_goal: goal(&e.order).is_some_and(|(gx, gz)| {
                    let r = radius(e) + 6000;
                    (i64::from(gx - e.x)).pow(2) + (i64::from(gz - e.z)).pow(2) < r * r
                }),
                rolls: rollers[e.owner] && super::edges::armor::steers(e),
                soft: some_roll && super::edges::armor::soft(e),
            })
            .collect();
        let us: Vec<U> = us
            .into_iter()
            .map(|mut u| {
                if u.moving {
                    if let Some(e) = self.entities.get(&u.id) {
                        (u.hx, u.hz) = heading(e);
                    }
                }
                u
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
        let mut pushes: Vec<(EntityId, i64, i64)> = Vec::new();
        let mut arrive: Vec<EntityId> = Vec::new();
        for u in &us {
            let reach = u.r + 3600;
            let (bx, bz) = (u.x.div_euclid(B), u.z.div_euclid(B));
            let span = reach / B + 1;
            let (mut px, mut pz) = (0i64, 0i64);
            let mut brake = 0i64;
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
                        if (u.rolls && !u.still && o.soft || o.rolls && !o.still && u.soft) && self.players[u.owner].team != self.players[o.owner].team {
                            continue;
                        }
                        let (dx, dz) = (u.x - o.x, u.z - o.z);
                        let d2 = dx * dx + dz * dz;
                        // Arrival: a stopped friend already stands on our own slot
                        // and we are touching it, with the slot right there.
                        if let Some((tx, tz)) = goal {
                            let lim = (u.r + o.r) * 1150 / 1000;
                            if !o.moving && !u.air && d2 < lim * lim && o.owner == u.owner {
                                let to_goal = isqrt(
                                    ((i64::from(tx) - u.x).pow(2) + (i64::from(tz) - u.z).pow(2))
                                        as u64,
                                ) as i64;
                                let o_goal = isqrt(
                                    ((i64::from(tx) - o.x).pow(2) + (i64::from(tz) - o.z).pow(2))
                                        as u64,
                                ) as i64;
                                if o_goal < u.r.max(o.r) && to_goal < u.r + o.r + 1500 {
                                    crowd = true;
                                }
                            }
                        }
                        // Pass through: a moving unit walks through idle friendly
                        // infantry (they make way below) instead of steering
                        // around or shoving the whole group.
                        if u.moving
                            && !o.moving
                            && o.owner == u.owner
                            && !u.air
                            && (o.inf || o.anchored)
                        {
                            continue;
                        }
                        // A vehicle under way is not held up by its own side's
                        // infantry walking into it either; they are shoved clear.
                        if u.moving && !u.inf && !u.air && o.inf && o.owner == u.owner {
                            continue;
                        }
                        // Dug-in infantry hold their ground.
                        if u.anchored {
                            continue;
                        }
                        // Same way, same speed: follow, don't overtake. Everyone
                        // steering right around the friend ahead is what spins a
                        // clumped group into a whirl.
                        let same_way = u.moving
                            && o.moving
                            && o.owner == u.owner
                            && (o.hx * u.hx + o.hz * u.hz) > 500_000;
                        // Column: vehicles are twice as long as they are wide, so
                        // whoever is behind eases off until there is a length between.
                        if same_way && !u.air && !u.sea && !u.inf && !o.inf && !u.near_goal {
                            let ahead = ((o.x - u.x) * u.hx + (o.z - u.z) * u.hz) / 1000;
                            let lat = ((o.x - u.x) * u.hz - (o.z - u.z) * u.hx) / 1000;
                            let want = (u.r + o.r) * 17 / 10;
                            if ahead > 0 && ahead < want && lat.abs() * 10 < (u.r + o.r) * 7 {
                                brake = brake.max((u.step * 9 / 10).min((want - ahead) / 3));
                            }
                        }
                        // Steering: someone just ahead of a moving unit. Sidestep
                        // around it instead of pushing straight into it.
                        if u.moving
                            && !u.air
                            && !u.near_goal
                            && !same_way
                            && (u.hx != 0 || u.hz != 0)
                        {
                            let (ox, oz) = (o.x - u.x, o.z - u.z);
                            let ahead = (ox * u.hx + oz * u.hz) / 1000;
                            let look = u.r + o.r + 1800;
                            if ahead > 0 && ahead < look {
                                let lat = (ox * u.hz - oz * u.hx) / 1000;
                                let clear = u.r + o.r + 300;
                                if lat.abs() < clear {
                                    let head_on = o.moving && (o.hx * u.hx + o.hz * u.hz) < -300_000;
                                    // Which way: away from the obstacle; keep right
                                    // when it comes straight at us or sits dead ahead.
                                    let right = if head_on || lat.abs() < 150 {
                                        o.moving || (u.id ^ o.id) & 1 == 0
                                    } else {
                                        lat > 0
                                    };
                                    let sgn = if right { 1 } else { -1 };
                                    // Right of heading (hx, hz) is (hz, -hx).
                                    let k = (clear - lat.abs()) * 180 / clear
                                        * (look - ahead) / look
                                        + 20;
                                    let k = if o.moving && !head_on { k / 3 } else { k };
                                    px += sgn * u.hz * k / 1000;
                                    pz -= sgn * u.hx * k / 1000;
                                }
                            }
                        }
                        // Make way: an idle unit a friend is driving into steps
                        // aside, off the friend's line.
                        if !u.moving && o.moving && o.owner == u.owner && !u.air
                            && !o.near_goal
                            && (o.hx != 0 || o.hz != 0)
                        {
                            let (ux, uz) = (u.x - o.x, u.z - o.z);
                            let ahead = (ux * o.hx + uz * o.hz) / 1000;
                            let lat = (ux * o.hz - uz * o.hx) / 1000;
                            let clear = u.r + o.r + 400;
                            if ahead > -u.r && ahead < u.r + o.r + 2500 && lat.abs() < clear {
                                let sgn = if lat > 0 || (lat == 0 && u.id & 1 == 0) { 1 } else { -1 };
                                let k = (clear - lat.abs()) * 160 / clear + 30;
                                px += sgn * o.hz * k / 1000;
                                pz -= sgn * o.hx * k / 1000;
                            }
                        }
                        let min = (u.r + o.r)
                            * if u.air {
                                1100
                            } else if u.inf {
                                920
                            } else if u.busy && o.busy {
                                2100
                            } else if u.haul && o.haul {
                                1600
                            } else if u.still && o.still && !o.inf && !u.sea {
                                // Standing: room for their length, whichever way they face.
                                1550
                            } else {
                                1150
                            }
                            / 1000;
                        if d2 >= min * min {
                            continue;
                        }
                        let l = isqrt(d2 as u64) as i64;
                        // Two friends walking the same way only ease apart; a hard
                        // shove each tick sets the pack swirling.
                        let f = if u.still && !u.anchored && !o.anchored {
                            500
                        } else if same_way {
                            200
                        } else if u.moving && !o.moving {
                            250
                        } else if o.anchored {
                            // Dug-in friends don't push back: the newcomer moves.
                            1000
                        } else {
                            500
                        };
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
            px -= u.hx * brake / 1000;
            pz -= u.hz * brake / 1000;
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
            let Some(e) = self.entities.get_mut(&id).filter(|e| !edges::fires::planted(e)) else {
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
        let mut stuck_steps: Vec<(EntityId, i64, i64)> = Vec::new();
        for e in self.entities.values_mut() {
            if e.kind != EntityKind::Unit
                || e.inside.is_some()
                || e.spec.class == UnitClass::Aircraft
            {
                continue;
            }
            // Plain and attack moves (a unit fighting has an attack order).
            // Haulers on the road count too; they repath but never give up.
            let hauling = matches!(e.order, Order::Haul { phase: HaulPhase::ToPile | HaulPhase::ToDropoff, .. });
            let (gx, gz) = match e.order {
                Order::Move { x, z } | Order::AttackMove { x, z } if !edges::fires::planted(e) => (x, z),
                Order::Haul { .. } if hauling && !e.path.is_empty() => *e.path.last().expect("path"),
                _ => {
                    e.stuck = 0;
                    e.stuck_tries = 0;
                    continue;
                }
            };
            // Progress is leaving a 1 m circle, not movement within a tick: a
            // step forward that a wall or a neighbour undoes is none.
            let (bx, bz) = e.stuck_from;
            let moved2 = (i64::from(e.x - bx)).pow(2) + (i64::from(e.z - bz)).pow(2);
            if moved2 >= 1000 * 1000 {
                // Covered at a fair pace: past whatever held it up before.
                let brisk = 1000 * tps * 2 / i64::from(e.spec.speed_milli).max(1) + 2;
                if i64::from(e.stuck) <= brisk {
                    e.stuck_tries = e.stuck_tries.saturating_sub(1);
                }
                e.stuck_from = (e.x, e.z);
                e.stuck = 0;
            } else {
                e.stuck += 1;
                if e.stuck > 40 {
                    e.stuck = 0;
                    let r = radius(e);
                    let near = (i64::from(gx - e.x)).pow(2) + (i64::from(gz - e.z)).pow(2)
                        < (3500 + 2 * r).pow(2);
                    e.stuck_tries = e.stuck_tries.saturating_add(1);
                    if hauling {
                        let (dx, dz) = (i64::from(gx - e.x), i64::from(gz - e.z));
                        let l = isqrt((dx * dx + dz * dz) as u64).max(1) as i64;
                        let sgn = if e.stuck_tries % 2 == 1 { 1 } else { -1 };
                        let step = ((r + 600) / 2).min(900);
                        stuck_steps.push((e.id, sgn * dz * step / l, -sgn * dx * step / l));
                    } else if near || e.stuck_tries > 10 {
                        // Close enough, or truly walled in: stop here.
                        e.stuck_tries = 0;
                        e.order = Order::Idle;
                    } else {
                        // Shake loose: a sidestep that alternates sides with
                        // each try, then a fresh path from wherever that lands.
                        let (dx, dz) = (i64::from(gx - e.x), i64::from(gz - e.z));
                        let l = isqrt((dx * dx + dz * dz) as u64).max(1) as i64;
                        let sgn = if e.stuck_tries % 2 == 1 { 1 } else { -1 };
                        let step = ((r + 600) / 2).min(900);
                        stuck_steps.push((e.id, sgn * dz * step / l, -sgn * dx * step / l));
                    }
                    e.path.clear();
                    e.path_index = 0;
                    e.path_target = None;
                    e.path_retry = 0;
                }
            }
        }
        // Home: where a unit came to rest after a move (its slot). Idle units
        // shoved off it while friends drove through drift back once clear.
        let tick = self.tick;
        let mut go_rest: Vec<(EntityId, i32, i32)> = Vec::new();
        for e in self.entities.values_mut() {
            if e.kind != EntityKind::Unit {
                continue;
            }
            if !matches!(e.order, Order::Idle) || e.inside.is_some() || edges::fires::planted(e) {
                e.rest = None;
                continue;
            }
            let was = before.get(&e.id).map(|b| b.order.clone());
            if let Some(Order::Move { x, z } | Order::AttackMove { x, z }) = was {
                let d2 = (i64::from(x - e.x)).pow(2) + (i64::from(z - e.z)).pow(2);
                e.rest = Some(if d2 < 5000_i64.pow(2) { (x, z) } else { (e.x, e.z) });
                continue;
            }
            if e.spec.class == UnitClass::Aircraft || (tick + u64::from(e.id)) % 30 != 0 {
                continue;
            }
            if let Some((hx, hz)) = e.rest {
                let d2 = (i64::from(hx - e.x)).pow(2) + (i64::from(hz - e.z)).pow(2);
                let r = radius(e);
                if d2 > (r + 1800).pow(2) {
                    go_rest.push((e.id, hx, hz));
                }
            }
        }
        for (id, hx, hz) in go_rest {
            // Someone else stands there now: settle where we are instead of
            // shoving back in (two units trading a spot go round and round).
            let taken = self.entities.get(&id).is_some_and(|e| {
                let r = radius(e);
                self.entities.values().any(|o| {
                    o.id != id
                        && o.kind == EntityKind::Unit
                        && o.inside.is_none()
                        && o.spec.class != UnitClass::Aircraft
                        && naval::is_naval(o) == naval::is_naval(e)
                        && {
                            let cars = e.spec.class != UnitClass::Infantry && o.spec.class != UnitClass::Infantry;
                            let lim = (r + radius(o)) * if cars { 15 } else { 9 } / 10;
                            (i64::from(o.x - hx)).pow(2) + (i64::from(o.z - hz)).pow(2) < lim * lim
                        }
                })
            });
            if taken {
                if let Some(e) = self.entities.get_mut(&id) {
                    e.rest = Some((e.x, e.z));
                }
                continue;
            }
            if let Some(e) = self.entities.get_mut(&id) {
                e.order = Order::Move { x: hx, z: hz };
                e.path.clear();
                e.path_index = 0;
                e.path_target = None;
            }
        }
        // Sidesteps go only onto open ground.
        for (id, dx, dz) in stuck_steps {
            let Some(e) = self.entities.get(&id) else { continue };
            let (nx, nz) = (
                (i64::from(e.x) + dx).clamp(-h, h) as i32,
                (i64::from(e.z) + dz).clamp(-h, h) as i32,
            );
            let ok = terrain.as_ref().is_none_or(|t| {
                let (cx, cz) = t.world_cell(nx, nz);
                t.walkable_cell(cx, cz, commandos::foot_of(e))
                    && !blocked.blocked(cx, cz)
            });
            if ok {
                if let Some(e) = self.entities.get_mut(&id) {
                    e.x = nx;
                    e.z = nz;
                }
            }
        }
    }
}
