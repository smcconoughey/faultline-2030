//! High ground. Height on the map matters to ground combat:
//!
//! - Direct fire from above hits harder and from below hits softer
//!   (plunging fire into exposed tops and open ground against firing up
//!   at a crest where only the shooter's head and gun show): +-2.5% damage
//!   per unit of height between shooter and target, capped at +-15%
//!   (6 units, a hill top over the plain). Guided missiles get half of it.
//! - Direct fire from above reaches further: +2% range per unit of height
//!   over the target, up to +12%. Firing uphill keeps its normal range.
//! - From a mountain, more than 6 units up, reach goes on growing with the
//!   weapon's own range: a rifle gains next to nothing, a tank gun a few
//!   metres, a sniper or a long missile a third and more (see `long_mult`).
//!   Artillery and rockets reach a little further down from there too.
//! - A crest between shooter and target blocks direct fire: the ground on
//!   the line between them may not rise above the sight line. Units then
//!   close in until they have a clear shot, so a reverse slope hides a
//!   force from guns on the far side.
//! - Climbing slows ground units (up to -30% on the steepest walkable
//!   slopes) and going downhill is slightly quicker (up to +10%).
//! - Sight grows with height (see `sight_mult`; used by `vision.rs`).
//!
//! Bombs, kamikaze drones, SAMs and anything shooting at or from the air
//! ignore all of this: they fly over the ground. Artillery and rockets arc
//! over it, and only gain the reach above.
use super::*;

/// Damage change per unit of height (milli).
pub const DAMAGE_PER_UNIT_MILLI: i64 = 25;
/// Height difference at which the damage and range edges stop growing.
pub const EDGE_CAP: f64 = 6.0;
/// Extra range per unit of height above the target (milli of range).
pub const RANGE_PER_UNIT_MILLI: f64 = 20.0;
/// Height over the target at which the reach from a mountain stops growing.
pub const CLIFF_CAP: f64 = 14.0;
/// Extra range of artillery and rockets per unit of height above `EDGE_CAP`.
pub const LOB_PER_UNIT_MILLI: f64 = 20.0;

/// Weapons whose shots travel in a straight line and care about the ground.
pub fn direct_fire(kind: DamageKind) -> bool {
    matches!(
        kind,
        DamageKind::Bullet
            | DamageKind::Autocannon
            | DamageKind::Cannon
            | DamageKind::Missile
            | DamageKind::Laser
            | DamageKind::Thermo
    )
}

/// Whether the elevation rules apply to this shooter firing at this target.
pub fn applies(shooter: &Entity, target: &Entity) -> bool {
    direct_fire(shooter.spec.damage_kind)
        && shooter.spec.min_range_milli == 0
        && !aloft(shooter)
        && !airborne(target)
}

/// An aircraft, or someone shooting out of its door.
fn aloft(e: &Entity) -> bool {
    e.spec.class == UnitClass::Aircraft || e.tac.door > 0
}

/// Ground level under a point: terrain height, never below the water line.
pub fn ground(terrain: &crate::terrain::TerrainMap, x: i32, z: i32) -> f64 {
    terrain.surface_at(x, z)
}

/// Height of the weapon or the aim point above the ground: infantry are
/// short, vehicles taller, buildings taller still, units in a building
/// fire from its upper floors.
fn body(e: &Entity) -> f64 {
    if e.inside.is_some() {
        return 4.0;
    }
    match e.spec.class {
        UnitClass::Infantry => 1.2,
        UnitClass::Building => 3.0,
        UnitClass::Aircraft => 0.0,
        _ => 2.0,
    }
}

/// Shooter height minus target height (ground levels, in map units).
pub fn height_edge(terrain: &crate::terrain::TerrainMap, shooter: &Entity, target: &Entity) -> f64 {
    ground(terrain, shooter.x, shooter.z) - ground(terrain, target.x, target.z)
}

/// Damage multiplier (milli) for firing across `dh` units of height.
pub fn damage_milli(kind: DamageKind, dh: f64) -> i64 {
    let edge = (dh.clamp(-EDGE_CAP, EDGE_CAP) * DAMAGE_PER_UNIT_MILLI as f64).round() as i64;
    let edge = if kind == DamageKind::Missile {
        edge / 2
    } else {
        edge
    };
    1000 + edge
}

/// Range multiplier for firing down across `dh` units of height.
pub fn range_mult(dh: f64) -> f64 {
    1.0 + dh.clamp(0.0, EDGE_CAP) * RANGE_PER_UNIT_MILLI / 1000.0
}

/// Extra range (as a share) from a mountain, past what `range_mult` gives:
/// nothing up to 14 m of base range, then more the longer the weapon, up to
/// 4.5% per unit of height for weapons of 32 m and over.
pub fn long_mult(base_milli: f64, dh: f64) -> f64 {
    let up = dh.min(CLIFF_CAP) - EDGE_CAP;
    if up <= 0.0 {
        return 0.0;
    }
    let per_unit = ((base_milli / 1000.0 - 14.0) * 2.5).clamp(0.0, 45.0);
    up * per_unit / 1000.0
}

/// Shells, rockets and top-attack missiles that arc over the ground.
fn lobbed(spec: &UnitSpec) -> bool {
    matches!(spec.damage_kind, DamageKind::Arty | DamageKind::Rocket)
        || (direct_fire(spec.damage_kind) && spec.min_range_milli > 0)
}

/// No height stretches a range more than this.
pub const MOST_REACH: f64 = 2.0;

/// Range multiplier of a ground weapon of `base_milli` range firing at a
/// ground target `dh` units below it (1 when level or uphill).
pub fn reach_mult(spec: &UnitSpec, base_milli: f64, dh: f64) -> f64 {
    if spec.class == UnitClass::Aircraft {
        1.0
    } else if spec.hill_milli > 0 {
        hillguns::reach_mult(dh)
    } else if lobbed(spec) {
        1.0 + (dh.min(CLIFF_CAP) - EDGE_CAP).max(0.0) * LOB_PER_UNIT_MILLI / 1000.0
    } else if direct_fire(spec.damage_kind) {
        range_mult(dh) + long_mult(base_milli, dh)
    } else {
        1.0
    }
}

/// Range from a mountain down to a spot of ground, for fire at a point.
/// Below `EDGE_CAP` of height it is the plain range.
pub fn range_down_to(
    terrain: Option<&crate::terrain::TerrainMap>,
    shooter: &Entity,
    x: i32,
    z: i32,
    base: f64,
) -> f64 {
    let dh = terrain.map_or(0.0, |t| ground(t, shooter.x, shooter.z) - ground(t, x, z));
    if dh > EDGE_CAP || shooter.spec.hill_milli > 0 {
        base * reach_mult(&shooter.spec, base, dh)
    } else {
        base
    }
}

/// Whether the shooter stands on a mountain above the target and has it in
/// its longer reach, with a clear shot.
pub fn commands(
    terrain: Option<&crate::terrain::TerrainMap>,
    shooter: &Entity,
    target: &Entity,
    base: f64,
) -> bool {
    let Some(t) = terrain else { return false };
    if airborne(target) || shooter.tac.door > 0 || height_edge(t, shooter, target) <= EDGE_CAP {
        return false;
    }
    has_shot(terrain, shooter, target, base)
}

/// Whether a cliff (more than `EDGE_CAP` of height between them) keeps the
/// shooter from hitting the target from where it stands.
pub fn barred(
    terrain: Option<&crate::terrain::TerrainMap>,
    shooter: &Entity,
    target: &Entity,
) -> bool {
    terrain.is_some_and(|t| height_edge(t, shooter, target).abs() > EDGE_CAP)
        && !clear_shot(terrain, shooter, target)
}

/// Whether a unit left to itself should let this target be: it stands more
/// than `EDGE_CAP` higher or lower and can't be hit from here. Going after
/// it would mean the long way round by the ramp.
pub fn across_cliff(
    terrain: Option<&crate::terrain::TerrainMap>,
    shooter: &Entity,
    target: &Entity,
    base: f64,
) -> bool {
    if airborne(target) || aloft(shooter) {
        return false;
    }
    terrain.is_some_and(|t| height_edge(t, shooter, target).abs() > EDGE_CAP)
        && !has_shot(terrain, shooter, target, base)
}

/// In range, height counted, and nothing of the ground in the way.
pub fn has_shot(
    terrain: Option<&crate::terrain::TerrainMap>,
    shooter: &Entity,
    target: &Entity,
    base: f64,
) -> bool {
    let d = distance_sq(shooter.x, shooter.z, target.x, target.z) as f64;
    d <= range_vs(terrain, shooter, target, base).powi(2) && clear_shot(terrain, shooter, target)
}

/// How far a unit left to itself steps forward for a shot over a cliff's
/// edge, and how far one that was told to attack does, map units.
pub const STEP_UP: i32 = 12;
pub const STEP_UP_ORDERED: i32 = 30;

/// Where to stand for a shot across a cliff: straight on toward the target
/// over `open` cells, `reach` units at most. `None` if no spot there has it
/// in range and in the clear.
pub fn vantage(
    terrain: Option<&crate::terrain::TerrainMap>,
    shooter: &Entity,
    target: &Entity,
    base: f64,
    reach: i32,
    open: impl Fn(i32, i32) -> bool,
) -> Option<(i32, i32)> {
    approach(terrain, shooter, target, base, reach, open).filter(|a| a.1).map(|a| a.0)
}

/// [`vantage`], or failing that the edge itself (or the wall) if it is
/// within `reach`: where to go, and whether there is a shot from there.
pub fn approach(
    terrain: Option<&crate::terrain::TerrainMap>,
    shooter: &Entity,
    target: &Entity,
    base: f64,
    reach: i32,
    open: impl Fn(i32, i32) -> bool,
) -> Option<((i32, i32), bool)> {
    let t = terrain?;
    let (dx, dz) = (i64::from(target.x - shooter.x), i64::from(target.z - shooter.z));
    let len = isqrt((dx * dx + dz * dz) as u64) as i64;
    let at = |d: i64| (shooter.x + (dx * d / len) as i32, shooter.z + (dz * d / len) as i32);
    let free = |d: i64| {
        let (x, z) = at(d);
        let (cx, cz) = t.world_cell(x, z);
        open(cx, cz)
    };
    let mut from = shooter.clone();
    let mut shot = |d: i64| {
        (from.x, from.z) = at(d);
        has_shot(terrain, &from, target, base * 0.97)
    };
    let stride = if reach > STEP_UP { 2 } else { 1 };
    for step in 1..=i64::from(reach).min(len / 1000 - 1) {
        if !free(step * 1000) {
            // The very edge, to a quarter of a unit.
            let edge = (1..4).map(|q| step * 1000 - q * 250).find(|&d| d >= 250 && free(d))?;
            return Some((at(edge), shot(edge)));
        }
        if step % stride == 0 && shot(step * 1000) {
            return Some((at(step * 1000), true));
        }
    }
    None
}

/// Effective weapon range against this target, in milli-units.
pub fn range_vs(
    terrain: Option<&crate::terrain::TerrainMap>,
    shooter: &Entity,
    target: &Entity,
    base: f64,
) -> f64 {
    match terrain {
        Some(t) if !airborne(target) && !aloft(shooter) => {
            base * reach_mult(&shooter.spec, base, height_edge(t, shooter, target))
        }
        _ => base,
    }
}

/// Whether the ground between shooter and target leaves a clear line of
/// fire. Samples every 1.5 units along the middle of the line (the ends sit
/// on the shooter's and target's own ground, which the bodies clear).
pub fn line_of_fire(
    terrain: &crate::terrain::TerrainMap,
    shooter: &Entity,
    target: &Entity,
) -> bool {
    let (x0, z0, x1, z1) = (
        f64::from(shooter.x),
        f64::from(shooter.z),
        f64::from(target.x),
        f64::from(target.z),
    );
    let len = crate::sim::exact_hypot(x1 - x0, z1 - z0);
    if len < 4000.0 {
        return true;
    }
    let h0 = ground(terrain, shooter.x, shooter.z) + body(shooter);
    let h1 = ground(terrain, target.x, target.z) + body(target) * 0.6;
    let steps = (len / 1500.0).ceil() as i32;
    for i in 1..steps {
        let t = f64::from(i) / f64::from(steps);
        if !(0.1..=0.92).contains(&t) {
            continue;
        }
        let (x, z) = (x0 + (x1 - x0) * t, z0 + (z1 - z0) * t);
        let line = h0 + (h1 - h0) * t;
        if ground(terrain, x as i32, z as i32) > line + 0.25 {
            return false;
        }
    }
    true
}

/// Whether `shooter` can put direct fire on `target` over the ground
/// between them (always true for indirect fire, air and maps without terrain).
pub fn clear_shot(
    terrain: Option<&crate::terrain::TerrainMap>,
    shooter: &Entity,
    target: &Entity,
) -> bool {
    match terrain {
        Some(t) if applies(shooter, target) => line_of_fire(t, shooter, target),
        _ => true,
    }
}

/// Rise over run (milli) from a point toward another, measured over the
/// next 2 units of travel.
pub fn grade_milli(terrain: &crate::terrain::TerrainMap, x: i32, z: i32, tx: i32, tz: i32) -> i32 {
    let (dx, dz) = (f64::from(tx - x), f64::from(tz - z));
    let len = (dx * dx + dz * dz).sqrt();
    if len < 1.0 {
        return 0;
    }
    let ahead = 2000.0;
    let (ax, az) = (x as f64 + dx / len * ahead, z as f64 + dz / len * ahead);
    let rise = terrain.surface_at(ax as i32, az as i32) - terrain.surface_at(x, z);
    (rise / (ahead / 1000.0) * 1000.0).round() as i32
}

/// Speed multiplier (milli) on a slope of `grade` (milli rise per run).
pub fn speed_milli(grade: i32) -> i64 {
    let g = i64::from(grade);
    if g > 0 {
        1000 - g.min(600) / 2
    } else {
        1000 + (-g).min(500) / 5
    }
}

/// Sight multiplier for a ground unit standing at height `h`: +5% per unit
/// above the usual plain (3), up to +30% on the tallest hills and mesas.
pub fn sight_mult(h: f64) -> f64 {
    1.0 + ((h - 3.0) * 0.05).clamp(0.0, 0.3)
}

/// `sight_mult` on a map whose plain is lifted by `table`: height counts
/// from the map's own level.
pub fn sight_over(h: f64, table: f64) -> f64 {
    sight_mult(h - table)
}

impl Game {
    /// How far the map's plain is lifted above the usual level (`table` in
    /// maps.js), 0 on most maps.
    pub fn table_level(&self) -> f64 {
        self.map
            .as_ref()
            .and_then(|m| crate::data::GameCatalog::embedded().map(&m.id))
            .and_then(|m| m["table"].as_f64())
            .unwrap_or(0.0)
    }
}
