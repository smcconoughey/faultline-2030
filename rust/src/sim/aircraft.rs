//! Aircraft behaviour from `src/sim.js` (`updJet`, `updFw`, `freeSlot`):
//!
//! - jets (`jet`) live on an airfield pad (four per airfield). Parked, they
//!   rearm one missile every 1.4 s, mend 4% a second and scramble against
//!   anything they can hit within 75 of the airfield. In the air every shot
//!   costs ammunition; they make a firing pass, break away for 2.4 s and
//!   come round again, and go home when out of ammunition, badly hurt, idle,
//!   or after loitering at a move point. A jet with no airfield circles the
//!   headquarters for 40 s and is lost. Parked jets can be hit by ground
//!   weapons;
//! - other fixed-wing aircraft (`fw`: gunships, Reapers, drones) circle
//!   their target or their idle point instead of hovering;
//! - kamikaze weapons (FPV drones, Shaheds) are spent with the drone.
//!
//! Fixed-wing aircraft fly like aircraft: they always move forward along
//! their heading (`Entity::wing`) and can only turn so fast, so they bank
//! round in wide circles instead of pivoting on the spot. The turn radius
//! grows with speed (`turn_radius`), every orbit is at least a little wider
//! than that, and a plane on its final approach to a pad or a kamikaze
//! drone in its terminal dive may turn harder. Turns are steered by nudging
//! a direction vector and normalising it (only `sqrt`, no trigonometry), so
//! every platform agrees.
use super::*;

const TPS: u64 = TICKS_PER_SECOND as u64;

fn def(e: &Entity) -> Option<&'static serde_json::Value> {
    abilities::unit_def(e)
}

pub(crate) fn is_jet(e: &Entity) -> bool {
    def(e).is_some_and(|d| json_truthy(&d["jet"]))
}

pub(crate) fn is_fixed_wing(e: &Entity) -> bool {
    def(e).is_some_and(|d| json_truthy(&d["fw"]))
}

/// In the air, so only anti-air weapons can reach it.
pub fn airborne(e: &Entity) -> bool {
    e.spec.class == UnitClass::Aircraft && !e.parked
}

fn stands(b: &Entity) -> Option<&'static Vec<serde_json::Value>> {
    def(b)?["stands"].as_array()
}

/// Where stand `i` of an airfield is and the facing a jet parks at (JS
/// `SLOT`); both turn with the building.
pub fn stand(b: &Entity, i: u8) -> (i32, i32, u8) {
    let Some(s) = stands(b).and_then(|s| s.get(usize::from(i))) else {
        return (b.x, b.z, b.facing);
    };
    let at = |k: usize| (s[k].as_f64().unwrap_or(0.0) * 1000.0).round() as i64;
    let (x, z) = footprint::Footprint::new(b.x, b.z, 0, b.facing).world(at(0), at(1));
    (x, z, (s[2].as_u64().unwrap_or(0) as u8 + b.facing) % footprint::FACINGS)
}

fn hypot(dx: i32, dz: i32) -> i64 {
    isqrt((i64::from(dx).pow(2) + i64::from(dz).pow(2)) as u64) as i64
}

/// Turning radius of a fixed-wing aircraft at full speed, milli-units:
/// about 0.8 s of flight, 14 m to 34 m. A 38 m/s jet needs some 5 s for a
/// full circle, a 15 m/s drone about 6 s.
pub(crate) fn turn_radius(e: &Entity) -> i32 {
    (e.spec.speed_milli * 4 / 5).clamp(14_000, 34_000)
}

/// Radius of an idle loiter: some 60% of the turn rate, so the aircraft
/// circles in a gentle bank instead of chasing its own tail.
/// Neighbours circling the same spot fly rings a little apart.
pub(crate) fn loiter_r(e: &Entity) -> i32 {
    (turn_radius(e) * 8 / 5).max(12_000) * (100 + stagger(e)) / 100
}

/// Per-aircraft ring spacing, percent: 0, 15 or 30.
fn stagger(e: &Entity) -> i32 {
    (e.id % 3) as i32 * 15
}

/// Orbit radius `r`, widened so the aircraft can actually fly it.
fn orbit_r(e: &Entity, r: i32) -> i32 {
    r.max(turn_radius(e) * 13 / 10)
}

/// One tick of fixed-wing flight toward (x, z): turn the heading toward it
/// by at most the aircraft's turn rate and fly on along the heading. With
/// `agile` (final approach) the turn rate is four times higher. Returns
/// whether the aircraft has reached the point.
pub(crate) fn wing_step(e: &mut Entity, x: i32, z: i32, agile: bool) -> bool {
    let (dx, dz) = (f64::from(x - e.x), f64::from(z - e.z));
    let l = (dx * dx + dz * dz).sqrt();
    let speed = f64::from(e.spec.speed_milli.max(0)) * pace(e);
    let step = speed / f64::from(TICKS_PER_SECOND);
    let (mut hx, mut hz) = (f64::from(e.wing.0) / 1000.0, f64::from(e.wing.1) / 1000.0);
    let fresh = hx * hx + hz * hz < 0.25;
    if fresh {
        let f = (f64::from(e.tac.face.0), f64::from(e.tac.face.1));
        let n = (f.0 * f.0 + f.1 * f.1).sqrt();
        (hx, hz) = if n > 1.0 {
            (f.0 / n, f.1 / n)
        } else if l > 0.0 {
            (dx / l, dz / l)
        } else {
            (0.0, 1.0)
        };
    }
    if l <= step.max(1.0) {
        // Over the point: a plane can't stop on it, so it flies on through
        // along its heading (never snapping onto the point, which would
        // make it hover or flick round on the spot).
        fly_on(e, hx, hz, speed);
        return true;
    }
    let (wx, wz) = (dx / l, dz / l);
    let r = f64::from(turn_radius(e));
    let kamikaze = e.spec.damage_kind == DamageKind::Kamikaze;
    // Final approach to a pad, or a kamikaze's terminal dive (which also
    // pitches down onto the target, so it can pull a harder turn).
    let k = if agile {
        // Beside the pad already: tighter still, or it would circle it for ever.
        if l < 10_000.0 { 10.0 } else { 4.0 }
    } else if kamikaze && l < 2.0 * r && matches!(e.order, Order::Attack { .. }) {
        2.5
    } else {
        1.0
    };
    // Radians per tick, as the small step along the turn circle.
    let rate = step / r * k;
    let dot = hx * wx + hz * wz;
    (hx, hz) = turned((hx, hz), (wx, wz), rate);
    // A point inside the turn circle can't be reached by turning: count it
    // reached once it is close and off to the side, rather than circling it.
    let beside = dot < 0.5 && l < r * 0.9;
    fly_on(e, hx, hz, speed);
    beside && !agile && !kamikaze
}

/// The heading `h` turned toward `w` by at most `rate` radians.
fn turned((hx, hz): (f64, f64), (wx, wz): (f64, f64), rate: f64) -> (f64, f64) {
    if hx * wx + hz * wz >= 1.0 - rate * rate / 2.0 {
        // Within one tick's turn: line up.
        return (wx, wz);
    }
    // Toward the side the point is on (left when dead behind).
    let side = if hx * wz - hz * wx >= 0.0 { 1.0 } else { -1.0 };
    let (nx, nz) = (hx - hz * side * rate, hz + hx * side * rate);
    let n = (nx * nx + nz * nz).sqrt();
    (nx / n, nz / n)
}

/// Turn the nose toward `w` by at most `rate` radians.
pub(super) fn point(e: &mut Entity, w: (f64, f64), rate: f64) {
    let h = (f64::from(e.wing.0) / 1000.0, f64::from(e.wing.1) / 1000.0);
    let (hx, hz) = if e.wing == (0, 0) { w } else { turned(h, w, rate) };
    e.wing = ((hx * 1000.0).round() as i16, (hz * 1000.0).round() as i16);
    e.tac.face = e.wing;
}

/// How much of its speed it flies: a lead waits for its wingmen.
pub(super) fn pace(e: &Entity) -> f64 {
    if e.tac.pace == 0 { 1.0 } else { f64::from(e.tac.pace) / 100.0 }
}

/// One tick toward (x, z) at `speed`, turning `k` times as hard as usual.
pub(super) fn steer(e: &mut Entity, x: f64, z: f64, speed: f64, k: f64) {
    let (dx, dz) = (x - f64::from(e.x), z - f64::from(e.z));
    let l = (dx * dx + dz * dz).sqrt().max(1.0);
    let w = (dx / l, dz / l);
    let h = (f64::from(e.wing.0) / 1000.0, f64::from(e.wing.1) / 1000.0);
    let rate = speed / f64::from(TICKS_PER_SECOND) / f64::from(turn_radius(e)) * k;
    // Fresh from the works it has no heading yet.
    let (hx, hz) = if e.wing == (0, 0) { w } else { turned(h, w, rate) };
    fly_on(e, hx, hz, speed);
}

/// Set the heading to (hx, hz) and fly one tick along it at `speed`.
fn fly_on(e: &mut Entity, hx: f64, hz: f64, speed: f64) {
    e.wing = ((hx * 1000.0).round() as i16, (hz * 1000.0).round() as i16);
    e.tac.face = e.wing;
    let num = speed + f64::from(e.movement_remainder);
    let moved = (num / f64::from(TICKS_PER_SECOND)).floor();
    e.movement_remainder = (num - moved * f64::from(TICKS_PER_SECOND)) as u32;
    e.x += (hx * moved).round() as i32;
    e.z += (hz * moved).round() as i32;
}

/// Fly straight on along the heading for a tick (a plane can't hover).
fn cruise(e: &mut Entity) {
    let (hx, hz) = (i32::from(e.wing.0), i32::from(e.wing.1));
    if hx == 0 && hz == 0 {
        return;
    }
    let ahead = (e.x + hx * 60, e.z + hz * 60);
    wing_step(e, ahead.0, ahead.1, false);
}

/// Point to steer for to circle (cx, cz) at radius `r` (JS `loiter`).
fn orbit_point(e: &Entity, cx: i32, cz: i32, r: i32) -> (i32, i32) {
    let r = orbit_r(e, r);
    let (mut dx, mut dz) = (f64::from(e.x - cx), f64::from(e.z - cz));
    if dx.abs() + dz.abs() < 1.0 {
        // On the centre: start the circle to the east.
        dx = 1.0;
        dz = 0.0;
    }
    let l = (dx * dx + dz * dz).sqrt();
    let r = f64::from(r.max(1000));
    if l > r * 1.6 {
        return (cx, cz);
    }
    // Rotate the radial direction by about 0.9 * r / l radians.
    let a = 0.9 * r / l.max(r * 0.6);
    let (ux, uz) = (dx / l, dz / l);
    let (vx, vz) = (ux - uz * a, uz + ux * a);
    let n = (vx * vx + vz * vz).sqrt();
    (cx + (vx / n * r) as i32, cz + (vz / n * r) as i32)
}

impl Game {
    /// A free airfield pad for a new jet, preferring `prefer` (JS
    /// `freeSlot`). Queued jets hold a pad at their airfield.
    pub(crate) fn free_pad(
        &self,
        owner: usize,
        prefer: Option<EntityId>,
    ) -> Option<(EntityId, u8)> {
        let mut fields: Vec<&Entity> = self
            .entities
            .values()
            .filter(|b| {
                b.owner == owner
                    && b.kind == EntityKind::Building
                    && b.construction.is_none()
                    && def(b).is_some_and(|d| d["role"] == "airfield")
            })
            .collect();
        if let Some(p) = prefer {
            fields.sort_by_key(|b| b.id != p);
        }
        let catalog = crate::data::GameCatalog::embedded();
        for b in fields {
            let used: Vec<u8> = self
                .entities
                .values()
                .filter_map(|u| u.home.filter(|h| h.0 == b.id).map(|h| h.1))
                .collect();
            let queued = b
                .production
                .iter()
                .filter(|p| {
                    catalog
                        .unit(&p.unit_id)
                        .is_some_and(|d| json_truthy(&d["jet"]))
                })
                .count();
            let free: Vec<u8> = (0..stands(b).map_or(0, |s| s.len() as u8)).filter(|i| !used.contains(i)).collect();
            if free.len() > queued {
                return Some((b.id, free[0]));
            }
        }
        None
    }

    /// Fill in ammunition and a pad for a jet that has just been built.
    /// A jet whose airfield is gone takes a free pad at another one.
    pub(crate) fn rehome_jets(&mut self) {
        if self.tick % 30 != 0 {
            return;
        }
        let lost: Vec<(EntityId, usize)> = self
            .entities
            .values()
            .filter(|e| e.hp > 0 && is_jet(e) && !e.parked)
            .filter(|e| {
                e.home.is_none_or(|(b, _)| {
                    self.entities.get(&b).is_none_or(|b| b.hp <= 0 || b.construction.is_some())
                })
            })
            .map(|e| (e.id, e.owner))
            .collect();
        for (id, owner) in lost {
            if let Some(home) = self.free_pad(owner, None) {
                if let Some(e) = self.entities.get_mut(&id) {
                    e.home = Some(home);
                    e.loiter = 0;
                }
            }
        }
    }

    pub(crate) fn base_jet(&mut self, id: EntityId, producer: Option<EntityId>) {
        let Some(e) = self.entities.get(&id) else {
            return;
        };
        if !is_jet(e) {
            return;
        }
        let owner = e.owner;
        let pad_for = self.free_pad(owner, producer);
        let at = pad_for.and_then(|(b, i)| self.entities.get(&b).map(|b| stand(b, i)));
        let e = self.entities.get_mut(&id).expect("checked");
        if let (Some(home), Some((x, z, _))) = (pad_for, at) {
            e.home = Some(home);
            e.parked = !never_parks(e);
            e.x = x;
            e.z = z;
        }
    }

    /// Base ammunition with the general's and upgrades' extra rounds.
    pub(crate) fn max_ammo(&self, owner: usize, unit_id: &str) -> u8 {
        let catalog = crate::data::GameCatalog::embedded();
        let Some(d) = catalog.unit(unit_id) else {
            return 0;
        };
        let base = d["ammo"].as_f64().unwrap_or(0.0);
        if base <= 0.0 {
            return 0;
        }
        // Internal bays hold what they hold.
        if d["bay"].as_f64().is_some_and(|v| v > 0.0) || d["bay"] == true {
            return base as u8;
        }
        let p = &self.players[owner];
        let mut n = base;
        if let Some(m) = catalog.general(&p.general).map(|g| &g["mods"]["ammo"]) {
            for t in d["tags"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str())
            {
                n += m[t].as_f64().unwrap_or(0.0);
            }
        }
        for id in &p.upgrades {
            let u = &catalog.raw()["upgradesById"][id];
            if u.is_object() && super::upgrades::applies(u, d) {
                n += u["ammo"].as_f64().unwrap_or(0.0);
            }
        }
        n as u8
    }
}

/// What the aircraft step decided.
pub(crate) enum Flight {
    /// Handled here; skip the usual order handling.
    Done,
    /// Run the usual order handling (firing, moving).
    Orders,
}

/// What guns still do to an aircraft that throws out flares, percent; `None`
/// for one without any.
pub(super) fn dodges(e: &Entity) -> Option<i64> {
    if !airborne(e) {
        return None;
    }
    if is_jet(e) {
        return Some(55);
    }
    let d = def(e).filter(|d| tactics::has(&d["flares"]))?;
    Some(d["nimble"].as_f64().map_or(100, |k| (k * 100.0).round() as i64))
}

/// Ticks between two bursts of flares, and how long a burst draws off every
/// missile. A jet is too fast for more than one at a time.
pub(super) fn flare_ticks(e: &Entity) -> (u64, u64) {
    match def(e).and_then(|d| d["flares"].as_f64()) {
        Some(s) if !is_jet(e) => ((s * TPS as f64) as u64, TPS * 7 / 5),
        _ => (96, 0),
    }
}

/// Helicopters that circle what they shoot at (`strafe`, metres), nose on it
/// all the time, at half their speed. Too far out or too close they hurry.
fn strafe(e: &mut Entity, t: &Entity) {
    let Some(r) = def(e).and_then(|d| d["strafe"].as_f64()) else { return };
    let big = if t.kind == EntityKind::Building && !e.tac.laden { 3000.0 } else { 0.0 };
    let r = r * 1000.0 + big;
    let (dx, dz) = (f64::from(e.x - t.x), f64::from(e.z - t.z));
    let l = (dx * dx + dz * dz).sqrt();
    if l > r * 2.0 || l < 1.0 {
        return;
    }
    let (ux, uz) = (dx / l, dz / l);
    let round = if e.id % 2 == 0 { 1.0 } else { -1.0 };
    let out = ((r - l) / 1500.0).clamp(-3.0, 3.0);
    let (vx, vz) = (ux * out - uz * round, uz * out + ux * round);
    let pace = if out.abs() > 2.0 { 1.0 } else { 0.5 };
    let step = f64::from(e.spec.speed_milli) * pace / TPS as f64 / (vx * vx + vz * vz).sqrt();
    e.pending_move = Some((e.x + (vx * step).round() as i32, e.z + (vz * step).round() as i32));
    e.tac.face = ((-ux * 1000.0) as i16, (-uz * 1000.0) as i16);
}

/// Per-tick jet and fixed-wing behaviour before the order handling.
/// `teams` maps owners to teams.
#[allow(clippy::too_many_arguments)]
pub(crate) fn fly(
    e: &mut Entity,
    snapshot: &BTreeMap<EntityId, Entity>,
    teams: &[u8],
    vision: &Vision,
    fog: bool,
    tick: u64,
    hqs: &[(i32, i32)],
) -> Flight {
    if e.kind != EntityKind::Unit || e.spec.class != UnitClass::Aircraft {
        return Flight::Orders;
    }
    if edges::air::behind(e) {
        return Flight::Done;
    }
    if is_jet(e) {
        return jet(e, snapshot, teams, vision, fog, tick, hqs);
    }
    if is_fixed_wing(e) {
        let kamikaze = e.spec.damage_kind == DamageKind::Kamikaze;
        match e.order {
            Order::Idle => {
                // Loiter in a lazy circle about where it was left, wide
                // enough to fly in a gentle bank rather than at full rudder.
                let (ax, az) = *e.orbit.get_or_insert((e.x, e.z));
                let (x, z) = orbit_point(e, ax, az, loiter_r(e));
                move_toward(e, x, z);
                return Flight::Orders;
            }
            Order::Attack { target } if !kamikaze => {
                if let Some(t) = snapshot.get(&target) {
                    let r = e.spec.range_milli;
                    if hypot(e.x - t.x, e.z - t.z) <= i64::from(r) {
                        let ring = ((r * 62 / 100).max(turn_radius(e) * 6 / 5) * (100 + stagger(e) * 2 / 3) / 100).min(r * 9 / 10);
                        let (x, z) = orbit_point(e, t.x, t.z, ring);
                        e.orbit = None;
                        // Fire from where we are, then keep circling.
                        let (ox, oz) = (e.x, e.z);
                        move_toward(e, x, z);
                        let moved = (e.x, e.z);
                        e.x = ox;
                        e.z = oz;
                        e.pending_move = Some(moved);
                    }
                }
            }
            _ => e.orbit = None,
        }
    } else if let Order::Attack { target } = e.order {
        if let Some(t) = snapshot.get(&target) {
            strafe(e, t);
        }
    }
    Flight::Orders
}

/// Big aircraft use an airfield without ever landing on it (`aloft`).
fn never_parks(e: &Entity) -> bool {
    def(e).is_some_and(|d| json_truthy(&d["aloft"]))
}

/// On its pad, or circling over it with nothing to do.
pub(crate) fn at_home(e: &Entity) -> bool {
    e.parked || (never_parks(e) && matches!(e.order, Order::Idle))
}

/// One tick of rearming and mending at the airfield.
fn service(e: &mut Entity, tick: u64) {
    if e.ammo < e.max_ammo {
        e.rearm += 1;
        let need = def(e).and_then(|d| d["rearm"].as_f64()).map_or(42, |s| (s * TPS as f64) as u16);
        if e.rearm >= need {
            e.rearm = 0;
            e.ammo += 1;
        }
    }
    if e.hp < e.spec.hp && tick % TPS == 0 {
        e.hp = (e.hp + (e.spec.hp * 4 / 100).max(1)).min(e.spec.hp);
    }
}

#[allow(clippy::too_many_arguments)]
fn jet(
    e: &mut Entity,
    snapshot: &BTreeMap<EntityId, Entity>,
    teams: &[u8],
    vision: &Vision,
    fog: bool,
    tick: u64,
    hqs: &[(i32, i32)],
) -> Flight {
    let home = e.home.and_then(|(b, i)| {
        snapshot
            .get(&b)
            .filter(|b| b.construction.is_none())
            .map(|b| (b, i))
    });
    if e.parked {
        let Some((b, i)) = home else {
            e.parked = false;
            e.home = None;
            return Flight::Done;
        };
        let (x, z, f) = stand(b, i);
        (e.x, e.z) = (x, z);
        // Noses out toward the runway, ready to go.
        let (s, c) = footprint::trig(f);
        e.wing = (s as i16, c as i16);
        e.path.clear();
        service(e, tick);
        let busy = !matches!(e.order, Order::Idle);
        if busy && e.ammo > 0 {
            e.parked = false;
            e.loiter = 0;
            return Flight::Orders;
        }
        if busy {
            e.order = Order::Idle;
        } else if e.ammo >= e.max_ammo.min(2)
            && e.hp * 10 > e.spec.hp * 6
            && (tick + u64::from(e.id)) % 30 == 0
        {
            // Scramble against anything it can hit near the airfield,
            // aircraft first.
            let team = teams[e.owner];
            let reach = 75_000_i64;
            let target = snapshot
                .values()
                .filter(|t| {
                    t.hp > 0
                        && t.inside.is_none()
                        && teams[t.owner] != team
                        && (!fog || vision.shows(team, t))
                        && e.spec.can_hit(t)
                })
                .filter_map(|t| {
                    let d = hypot(t.x - b.x, t.z - b.z);
                    if d > reach {
                        return None;
                    }
                    let k = if airborne(t) {
                        400
                    } else if t.spec.damage > 0 {
                        1000
                    } else {
                        2500
                    };
                    Some((d * k, t.id))
                })
                .min();
            if let Some((_, target)) = target {
                e.order = Order::Attack { target };
                e.parked = false;
                e.loiter = 0;
                return Flight::Orders;
            }
        }
        return Flight::Done;
    }
    let returning = e.ammo == 0 || e.hp * 100 < e.spec.hp * 35 || matches!(e.order, Order::Idle);
    if returning {
        e.order = Order::Idle;
        e.resume = None;
        let Some((b, i)) = home else {
            // No pad to go to: circle the nearest headquarters until fuel runs out.
            let (cx, cz) = hqs.iter().copied().min_by_key(|&(x, z)| distance_sq(e.x, e.z, x, z)).unwrap_or((e.x, e.z));
            let (x, z) = orbit_point(e, cx, cz, 22_000);
            move_toward(e, x, z);
            e.loiter += 1;
            if e.loiter > 40 * TPS as u32 {
                e.hp = 0;
            }
            return Flight::Done;
        };
        // Too big for a pad: it reloads and mends circling over its airfield.
        if never_parks(e) {
            let (x, z) = orbit_point(e, b.x, b.z, 30_000);
            move_toward(e, x, z);
            if hypot(b.x - e.x, b.z - e.z) < 42_000 {
                service(e, tick);
            }
            return Flight::Done;
        }
        let (px, pz, _) = stand(b, i);
        let near = hypot(px - e.x, pz - e.z) < i64::from(turn_radius(e)) * 2;
        wing_step(e, px, pz, near);
        if hypot(px - e.x, pz - e.z) < 3500 {
            e.parked = true;
            e.loiter = 0;
            e.egress = None;
        }
        return Flight::Done;
    }
    if let Some((x, z, until)) = e.egress {
        if tick < until {
            move_toward(e, x, z);
            return Flight::Done;
        }
        e.egress = None;
    }
    match e.order {
        Order::Move { x, z } | Order::AttackMove { x, z } => {
            if hypot(x - e.x, z - e.z) < 16_000 || e.loiter > 0 {
                e.loiter += 1;
                let (ox, oz) = orbit_point(e, x, z, 14_000);
                move_toward(e, ox, oz);
                let limit = if matches!(e.order, Order::AttackMove { .. }) {
                    18
                } else {
                    25
                };
                if e.loiter > limit * TPS as u32 {
                    e.order = Order::Idle;
                }
                return Flight::Done;
            }
            Flight::Orders
        }
        _ => Flight::Orders,
    }
}

/// After the order handling: spend ammunition, break away after a firing
/// pass, carry out a fixed-wing orbit step, and spend kamikaze drones.
pub(crate) fn after_orders(e: &mut Entity, snapshot: &BTreeMap<EntityId, Entity>, tick: u64) {
    if let Some((x, z)) = e.pending_move.take() {
        e.x = x;
        e.z = z;
    }
    // A plane that held still this tick (firing from range, say) flies on.
    if e.kind == EntityKind::Unit
        && airborne(e)
        && e.hp > 0
        && is_fixed_wing(e)
        && snapshot
            .get(&e.id)
            .is_some_and(|b| b.x == e.x && b.z == e.z && !b.parked)
    {
        cruise(e);
    }
    if e.fired_at != Some(tick) {
        return;
    }
    if e.spec.damage_kind == DamageKind::Kamikaze {
        e.hp = 0;
        return;
    }
    if e.max_ammo > 0 && is_jet(e) {
        e.ammo = e.ammo.saturating_sub(1);
        if let Order::Attack { target } = e.order {
            if let Some(t) = snapshot.get(&target) {
                // Fly through and past the target, then turn back.
                let (dx, dz) = (f64::from(t.x - e.x), f64::from(t.z - e.z));
                let l = (dx * dx + dz * dz).sqrt().max(1.0);
                let ex = t.x + (dx / l * 20_000.0) as i32;
                let ez = t.z + (dz / l * 20_000.0) as i32;
                e.egress = Some((ex, ez, tick + TPS * 12 / 5));
            }
        }
    }
}
