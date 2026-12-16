//! High ground. Height on the map matters to ground combat:
//!
//! - Direct fire from above hits harder and from below hits softer
//!   (plunging fire into exposed tops and open ground against firing up
//!   at a crest where only the shooter's head and gun show): +-2.5% damage
//!   per unit of height between shooter and target, capped at +-15%
//!   (6 units, a hill top over the plain). Guided missiles get half of it.
//! - Direct fire from above reaches further: +2% range per unit of height
//!   over the target, up to +12%. Firing uphill keeps its normal range.
//! - A crest between shooter and target blocks direct fire: the ground on
//!   the line between them may not rise above the sight line. Units then
//!   close in until they have a clear shot, so a reverse slope hides a
//!   force from guns on the far side.
//! - Climbing slows ground units (up to -30% on the steepest walkable
//!   slopes) and going downhill is slightly quicker (up to +10%).
//! - Sight grows with height (see `sight_mult`; used by `vision.rs`).
//!
//! Artillery, rockets, bombs, kamikaze drones, SAMs and anything shooting
//! at or from the air ignore all of this: they arc or fly over the ground.
use super::*;

/// Damage change per unit of height (milli).
pub const DAMAGE_PER_UNIT_MILLI: i64 = 25;
/// Height difference at which the damage and range edges stop growing.
pub const EDGE_CAP: f64 = 6.0;
/// Extra range per unit of height above the target (milli of range).
pub const RANGE_PER_UNIT_MILLI: f64 = 20.0;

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
        && shooter.spec.class != UnitClass::Aircraft
        && !airborne(target)
}

/// Ground level under a point: terrain height, never below the water line.
pub fn ground(terrain: &crate::terrain::TerrainMap, x: i32, z: i32) -> f64 {
    terrain.height_at(x, z).max(0.0)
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

/// Effective weapon range against this target, in milli-units.
pub fn range_vs(
    terrain: Option<&crate::terrain::TerrainMap>,
    shooter: &Entity,
    target: &Entity,
    base: f64,
) -> f64 {
    match terrain {
        Some(t) if applies(shooter, target) => base * range_mult(height_edge(t, shooter, target)),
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
    let len = ((x1 - x0).powi(2) + (z1 - z0).powi(2)).sqrt();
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
    let rise = terrain.height_at(ax as i32, az as i32).max(0.0) - terrain.height_at(x, z).max(0.0);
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
