//! Films the bot battle behind the menu: a few long, low shots, cut with a fade.

use crate::world::WorldCache;
use crate::Cam;
use faultline_core::{Entity, EntityId, EntityKind, Game, UnitClass};

pub const LOW: f32 = 0.5;
const FADE: f32 = 0.7;

#[derive(Default)]
pub struct Shot {
    n: usize,
    t: f32,
    long: f32,
    /// What it follows, or the spot it circles.
    on: Option<EntityId>,
    at: (f32, f32),
    yaw: f32,
    spin: f32,
    from: f32,
    to: f32,
    pub pitch: f32,
}

impl Shot {
    /// How black the picture is.
    pub fn dark(&self) -> f32 {
        (1.0 - self.t / FADE).max(1.0 - (self.long - self.t) / FADE).clamp(0.0, 1.0)
    }
}

fn spot(w: &WorldCache, e: &Entity) -> (f32, f32) {
    w.views.get(&e.id).map_or((e.x as f32 / 1000.0, e.z as f32 / 1000.0), |v| v.at())
}

pub fn film(g: &Game, w: &mut WorldCache, cam: &mut Cam, dt: f32) {
    let now = w.time;
    w.shots.retain(|s| now - s.2 < 4.0);
    // The first frames after a load are slow; don't let them eat the shot.
    w.shot.t += dt.min(0.1);
    if w.shot.t >= w.shot.long {
        let n = w.shot.n;
        let next = (0..5).find_map(|k| pick(g, w, n + k).map(|s| Shot { n: n + k + 1, ..s }));
        w.shot = next.unwrap_or(Shot { n: n + 1, long: 10.0, from: 90.0, to: 80.0, pitch: 0.7, ..Shot::default() });
        let (x, z) = w.shot.at;
        (cam.x, cam.z) = (x, z);
        cam.y = crate::world::ground(g, x, z);
    }
    if let Some(e) = w.shot.on.and_then(|id| g.entities.get(&id)).filter(|e| e.inside.is_none()) {
        w.shot.at = spot(w, e);
    }
    let s = &w.shot;
    let k = (s.t / s.long).clamp(0.0, 1.0);
    cam.dist = s.from + (s.to - s.from) * k;
    cam.yaw = s.yaw + s.spin * s.t;
    // The buttons take the left of the screen: keep the subject right of the middle.
    let side = cam.dist * 0.17;
    let ease = if s.t < 0.2 { 1.0 } else { (dt * 3.0).min(1.0) };
    cam.x += (s.at.0 - cam.yaw.cos() * side - cam.x) * ease;
    cam.z += (s.at.1 + cam.yaw.sin() * side - cam.z) * ease;
}

/// Headquarters, armour on the move, a fight, an aircraft, a yard; then round again.
fn pick(g: &Game, w: &WorldCache, n: usize) -> Option<Shot> {
    let turn = n as f32 * 2.4;
    let up = |e: &&Entity| e.inside.is_none() && e.hp > 0;
    let built = |e: &&Entity| e.kind == EntityKind::Building && e.construction.is_none() && e.catalog_id.is_some();
    match n % 5 {
        0 => {
            let homes: Vec<&Entity> = g.entities.values().filter(up).filter(built).filter(|e| e.catalog_id.as_deref().is_some_and(|c| c.ends_with("_hq"))).collect();
            let e = *homes.get(n / 5 % homes.len().max(1))?;
            Some(Shot { long: 16.0, at: spot(w, e), yaw: 0.55 + turn, spin: 0.028, from: 70.0, to: 60.0, pitch: LOW, ..Shot::default() })
        }
        1 | 3 => {
            let air = n % 5 == 3;
            let want = |e: &&Entity| if air { e.spec.class == UnitClass::Aircraft } else { matches!(e.spec.class, UnitClass::HeavyVehicle) };
            let all: Vec<&Entity> = g.entities.values().filter(|e| e.kind == EntityKind::Unit).filter(up).collect();
            let near = |e: &Entity| all.iter().filter(|o| o.owner == e.owner && (o.x - e.x).abs() < 25_000 && (o.z - e.z).abs() < 25_000).count();
            let e = all.iter().filter(|e| want(e)).max_by_key(|e| (w.views.get(&e.id).is_some_and(|v| v.going(air)), near(e), e.id))?;
            let ahead = w.views.get(&e.id).map_or(0.0, |v| v.heading());
            Some(Shot { long: 13.0, on: Some(e.id), at: spot(w, e), yaw: ahead + if n % 2 == 0 { 0.6 } else { -0.6 }, spin: 0.02, from: if air { 58.0 } else { 44.0 }, to: if air { 50.0 } else { 38.0 }, pitch: LOW, ..Shot::default() })
        }
        2 => {
            // The middle of the busiest patch of recent firing.
            let hot = w.shots.iter().max_by_key(|a| w.shots.iter().filter(|b| (a.0 - b.0).hypot(a.1 - b.1) < 30.0).count())?;
            Some(Shot { long: 15.0, at: (hot.0, hot.1), yaw: turn, spin: -0.025, from: 72.0, to: 60.0, pitch: LOW + 0.08, ..Shot::default() })
        }
        _ => {
            let yards: Vec<&Entity> = g.entities.values().filter(up).filter(built).filter(|e| e.catalog_id.as_deref().is_some_and(|c| ["_airfield", "_factory", "_super", "_port"].iter().any(|k| c.ends_with(k)))).collect();
            let e = *yards.get(n * 7 % yards.len().max(1))?;
            Some(Shot { long: 14.0, at: spot(w, e), yaw: 0.4 + turn, spin: 0.026, from: 66.0, to: 58.0, pitch: LOW, ..Shot::default() })
        }
    }
}
