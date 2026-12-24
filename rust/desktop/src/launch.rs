//! Launches from the Starship pad: the stack climbs away, the booster comes
//! back to the tower's arms, and in time a new ship is stood on it. For show
//! only; every bit of it follows from the match clock.

use crate::fx::Fx;
use crate::strikes::View;
use faultline_core::{EntityId, GameEvent};
use glam::{Mat4, Vec3};
use std::collections::HashMap;

const TPS: f32 = faultline_core::TICKS_PER_SECOND as f32;

/// Where the parts stand in the model (src/buildings/starship.js, .12 a metre).
const BOOSTER: Vec3 = Vec3::new(1.44, 1.54, 1.08);
const SHIP: Vec3 = Vec3::new(1.44, 10.216, 1.08);

/// Seconds from lift-off: the arms swing clear, water, engines, staging, the
/// booster back in sight, caught, and a new ship on top.
const OPEN: f32 = -6.0;
const WATER: f32 = -3.2;
const LIGHT: f32 = -1.7;
const STAGE: f32 = 13.5;
const BACK: f32 = 28.0;
const CATCH: f32 = 40.0;
const STACK: f32 = 58.0;
const DONE: f32 = 66.0;
/// From the order to lift-off when no countdown was running.
const COUNT: f32 = 7.0;
/// The arms take it a little above the mount, then set it down.
const HOLD: f32 = 0.3;

struct Pad {
    t0: f32,
    base: Mat4,
    own: bool,
    show: bool,
    /// Countdown last read from the building, and when.
    left: (u32, f32),
    now: f32,
}

#[derive(Default)]
pub struct Pads {
    pads: HashMap<EntityId, Pad>,
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The booster in the model's own space, `t` seconds from lift-off: how far
/// from its mount, and its lean about z. None while it is out of sight.
fn booster(t: f32) -> Option<(Vec3, f32)> {
    if t < 0.0 {
        return Some((Vec3::ZERO, 0.0));
    }
    let climb = |t: f32| {
        let over = (t - 4.0).max(0.0);
        Vec3::new(0.04 * over * over, 0.26 * t * t + 0.018 * t * t * t, 0.0)
    };
    if t < STAGE {
        return Some((climb(t), -0.02 * (t - 3.0).max(0.0)));
    }
    if t < STAGE + 3.5 {
        // Lets go of the ship and swings round for home.
        let k = t - STAGE;
        return Some((climb(STAGE) + Vec3::new(3.0 * k, 9.0 * k - 1.2 * k * k, 0.0), -0.21 - 1.9 * ease(0.2, 3.5, k)));
    }
    if t < BACK {
        return None;
    }
    let s = (CATCH - t).max(0.0);
    // Falls, brakes for seven seconds, then sidles in between the arms.
    let y = if s < 7.0 { 0.45 * s + 0.75 * s * s } else { 39.9 + 10.95 * (s - 7.0) };
    let x = 4.6 * ease(0.8, 6.0, s);
    let down = HOLD * (1.0 - ease(CATCH + 1.2, CATCH + 4.0, t));
    Some((Vec3::new(x, y + down, 0.0), 0.09 * ease(0.6, 2.2, s) * (1.0 - ease(4.0, 7.5, s)) - 0.05 * ease(5.0, 8.0, s)))
}

/// How far the arms are swung open, and how high they are held.
fn arms(t: f32) -> (f32, f32) {
    let open = ease(OPEN, OPEN + 3.4, t) * (1.0 - ease(CATCH - 1.9, CATCH, t));
    (open, HOLD * ease(16.0, 22.0, t) * (1.0 - ease(CATCH + 1.2, CATCH + 4.0, t)))
}

impl Pad {
    fn t(&self) -> f32 {
        self.now - self.t0
    }
    fn busy(&self) -> bool {
        (OPEN..DONE).contains(&self.t())
    }
}

impl Pads {
    /// Move everything on. Returns the loudest pad for the camera: where, and
    /// how hard it shakes the ground.
    pub fn frame(&mut self, fx: &mut Fx, v: &View, events: &[GameEvent], dt: f32) -> Option<(Vec3, f32)> {
        let up = |e: &&faultline_core::Entity| e.catalog_id.as_deref() == Some("coalition_intel") && e.construction.is_none() && e.hp > 0;
        self.pads.retain(|id, _| v.g.entities.get(id).as_ref().is_some_and(up));
        for e in v.g.entities.values().filter(up) {
            let (x, z) = (e.x as f32 / 1000.0, e.z as f32 / 1000.0);
            let base = Mat4::from_translation(Vec3::new(x, (v.ground)(x, z), z)) * Mat4::from_rotation_y(crate::world::facing_yaw(e.facing));
            let own = v.team == u8::MAX || v.g.players.get(e.owner).is_some_and(|p| p.team == v.team);
            let p = self.pads.entry(e.id).or_insert(Pad { t0: f32::MIN, base, own, show: false, left: (0, v.now), now: v.now });
            (p.base, p.own, p.show, p.now) = (base, own, own || (v.sees)(x, z), v.now);
            if e.tac.sat == 1 {
                // The simulation counts in steps, and holds without power.
                if e.tac.sat_left != p.left.0 {
                    p.left = (e.tac.sat_left, v.now);
                }
                let since = (v.now - p.left.1).min(10.0 / TPS);
                p.t0 = v.now + (p.left.0 as f32 / TPS - since).max(0.0);
            }
            for ev in events {
                match ev {
                    GameEvent::SatLaunch { owner, at } if *owner == e.owner && *at == (e.x, e.z) => p.t0 = v.now,
                    // A scan sends up another, if the pad is free.
                    GameEvent::PowerActivated { owner, id, .. } if *owner == e.owner && id == "recon" && e.tac.sat == 2 && !p.busy() => p.t0 = v.now + COUNT,
                    _ => {}
                }
            }
        }
        let mut loud: Option<(Vec3, f32)> = None;
        for p in self.pads.values().filter(|p| p.show && p.busy()) {
            fx.open = p.own;
            let k = p.burn(fx, v, dt);
            fx.open = false;
            if k > loud.map_or(0.0, |l| l.1) {
                loud = Some((p.base.transform_point3(BOOSTER), k));
            }
        }
        loud
    }

    /// A part's movement, for the pad `id`.
    pub fn part(&self, id: EntityId, name: &str) -> Option<Mat4> {
        let p = self.pads.get(&id).filter(|p| p.show && p.busy())?;
        let t = p.t();
        let gone = Mat4::from_scale(Vec3::ZERO);
        let (open, lift) = arms(t);
        let swing = |a: f32| Mat4::from_translation(Vec3::Y * lift) * Mat4::from_rotation_y(a.to_radians() * open);
        match name {
            "armL" => Some(swing(60.0)),
            "armR" => Some(swing(-60.0)),
            "booster" => Some(booster(t).map_or(gone, |(at, lean)| Mat4::from_translation(at) * Mat4::from_rotation_z(lean))),
            // Rides on the booster, then flies on alone until out of sight.
            "ship" if t < STAGE + 4.0 => {
                let (at, lean) = booster(t.min(STAGE))?;
                let on = Mat4::from_translation(BOOSTER + at) * Mat4::from_rotation_z(lean) * Mat4::from_translation(SHIP - BOOSTER);
                let k = (t - STAGE).max(0.0);
                Some(Mat4::from_translation(-SHIP) * on * Mat4::from_translation(Vec3::Y * (17.0 * k + 3.0 * k * k)))
            }
            "ship" if t < STACK => Some(gone),
            _ => None,
        }
    }

    /// How much of the new ship is there, bottom up, while it is stood on.
    pub fn stacked(&self, id: EntityId) -> Option<f32> {
        let t = self.pads.get(&id).filter(|p| p.show)?.t();
        (STACK..DONE).contains(&t).then(|| (t - STACK) / (DONE - STACK))
    }
}

impl Pad {
    /// Fire, steam and frost. Returns how hard the ground shakes.
    fn burn(&self, fx: &mut Fx, v: &View, dt: f32) -> f32 {
        let t = self.t();
        let at = |p: Vec3| self.base.transform_point3(p);
        let to = |d: Vec3| self.base.transform_vector3(d);
        let Some((off, lean)) = booster(t) else { return 0.0 };
        let hull = |y: f32| at(BOOSTER + off + Mat4::from_rotation_z(lean).transform_vector3(Vec3::Y * y));
        let tail = to(Mat4::from_rotation_z(lean).transform_vector3(Vec3::NEG_Y));
        let landing = t > BACK;
        let s = CATCH - t;
        // Thirty-three engines up, thirteen then three on the way down.
        let (power, wide, long) = if t < STAGE && t > LIGHT {
            let k = ease(LIGHT, LIGHT + 0.7, t);
            (k, 0.52, 3.5 + 5.5 * ease(0.0, 5.0, t))
        } else if landing && s > 0.0 && s < 7.0 {
            let few = ease(3.2, 2.6, s);
            (1.0, 0.4 - 0.22 * few, 5.4 - 2.4 * few)
        } else {
            (0.0, 0.0, 0.0)
        };
        let y = off.y;
        let near = if power > 0.0 { (1.0 - y / 20.0).clamp(0.0, 1.0) * if landing { 0.4 } else { 1.0 } } else { 0.0 };

        if power > 0.0 {
            // Flame: white hot at the bells, peach, then the violet of methane.
            let flick = 0.92 + 0.08 * (v.now * 61.0).sin();
            let (a, l) = (hull(0.05), long * flick);
            let hold = v.dt * 2.2;
            fx.beam(a, a + tail * l * 0.5, wide * 3.0, hold, [2.6, 2.0, 1.35], 0.95 * power);
            fx.beam(a + tail * l * 0.2, a + tail * l * 0.85, wide * 2.7, hold, [2.1, 1.05, 0.6], 0.7 * power);
            fx.beam(a + tail * l * 0.5, a + tail * l * 1.35, wide * 2.4, hold, [1.0, 0.5, 0.95], 0.5 * power);
            fx.glow(a + tail * 0.3, Vec3::ZERO, hold, wide * 3.0, wide * 2.6, [2.2, 1.5, 0.9], 0.8 * power);
            for _ in 0..fx.often(dt * 34.0 * power) {
                let j = to(Vec3::new(fx.rnd(-0.4, 0.4), 0.0, fx.rnd(-0.4, 0.4))) * wide;
                let life = fx.rnd(0.22, 0.4);
                fx.glow(a + j, tail * fx.rnd(11.0, 16.0), life, wide * 1.6, 2.4 * wide / 0.52, [1.8, 0.95, 0.55], 0.5);
            }
            // Hardly any smoke of its own: a pale thread that soon thins out.
            for _ in 0..fx.often(dt * 9.0 * power) {
                let life = fx.rnd(2.5, 4.5);
                let j = Vec3::new(fx.rnd(-0.5, 0.9), fx.rnd(-0.6, 0.2), fx.rnd(-0.5, 0.5));
                fx.smoke(a + tail * l, j, life, wide * 1.6, wide * 5.0, [0.86, 0.85, 0.86], 0.2, 0.05, 0.5);
            }
        }

        // The deluge first, then steam out of both ends of the trench.
        let wet = if t < LIGHT { 0.35 * ease(WATER, LIGHT, t) } else { near };
        if wet > 0.0 {
            let hot = near * power;
            for side in [-1.0, 1.0] {
                for _ in 0..fx.often(dt * 26.0 * wet) {
                    let mouth = at(Vec3::new(BOOSTER.x + fx.rnd(-0.6, 0.6), fx.rnd(0.3, 1.0), BOOSTER.z + side * fx.rnd(1.6, 2.4)));
                    let push = to(Vec3::new(fx.rnd(-2.6, 2.6), fx.rnd(0.3, 2.4), side * fx.rnd(5.0, 15.0))) * (0.35 + 0.65 * hot);
                    let life = fx.rnd(4.5, 8.5);
                    let warm = hot * fx.rnd(0.0, 0.8);
                    let c = [0.92, 0.885 - 0.11 * warm, 0.915 - 0.25 * warm];
                    fx.smoke(mouth, push, life, 1.0, fx.rnd(4.4, 7.6), c, 0.66, 0.5, 0.9);
                }
                for _ in 0..fx.often(dt * 13.0 * hot) {
                    let mouth = at(Vec3::new(BOOSTER.x, 0.5, BOOSTER.z + side * 1.4));
                    let push = to(Vec3::new(fx.rnd(-1.2, 1.2), fx.rnd(0.2, 1.4), side * fx.rnd(6.0, 12.0)));
                    fx.glow(mouth, push, fx.rnd(0.3, 0.6), 1.2, 3.2, [1.5, 0.75, 0.32], 0.4);
                }
            }
            // And up round the mount.
            for _ in 0..fx.often(dt * 12.0 * wet) {
                let a = fx.rnd(0.0, std::f32::consts::TAU);
                let r = Vec3::new(a.cos(), 0.0, a.sin());
                let life = fx.rnd(3.0, 5.5);
                fx.smoke(at(BOOSTER - Vec3::Y * 0.4) + r * 1.1, r * fx.rnd(1.5, 4.5) + Vec3::Y * fx.rnd(0.4, 2.0), life, 0.9, fx.rnd(3.6, 5.6), [0.92, 0.89, 0.905], 0.58, 0.4, 0.9);
            }
            if hot > 0.05 && fx.often(dt * 9.0) > 0 {
                fx.ground_glow(at(Vec3::new(BOOSTER.x, 0.0, BOOSTER.z)), 5.0 + 5.0 * hot, 0.3);
            }
        }

        // Frost shaken off the tanks.
        if (LIGHT..6.5).contains(&t) {
            for _ in 0..fx.often(dt * 26.0) {
                let a = fx.rnd(0.0, std::f32::consts::TAU);
                let r = Vec3::new(a.cos(), 0.0, a.sin());
                let p = hull(fx.rnd(1.5, 11.5)) + r * 0.56;
                let life = fx.rnd(0.7, 1.4);
                fx.smoke(p, r * 0.3 - Vec3::Y * fx.rnd(1.0, 3.0), life, 0.16, 0.6, [0.97, 0.98, 1.0], 0.5, -0.4, 0.3);
            }
        }
        // Hot staging: the ship lights its engines while still on top.
        if t >= STAGE && t - dt < STAGE {
            let p = hull(8.6);
            fx.star(p, 7.0, 0.35, [1.0, 0.82, 0.95]);
            for _ in 0..16 {
                let a = fx.rnd(0.0, std::f32::consts::TAU);
                let r = Vec3::new(a.cos(), fx.rnd(-0.3, 0.3), a.sin());
                fx.smoke(p, r * fx.rnd(6.0, 14.0), fx.rnd(1.5, 3.0), 1.0, 5.0, [0.9, 0.86, 0.92], 0.35, 0.0, 1.2);
            }
        }
        // Caught: the last of the gas burns off and it vents.
        if landing && (-4.5..0.0).contains(&s) {
            let k = 1.0 + s / 4.5;
            for _ in 0..fx.often(dt * 9.0 * k) {
                let life = fx.rnd(1.6, 3.0);
                fx.smoke(hull(0.1), to(Vec3::new(fx.rnd(-1.6, 1.6), fx.rnd(-1.2, 0.2), fx.rnd(-1.6, 1.6))), life, 0.4, 1.8, [0.86, 0.85, 0.84], 0.4, 0.35, 0.8);
            }
            if s > -1.6 {
                fx.fire(hull(0.0), tail * 0.8, 0.3, 0.5, 0.25, 0.7, 0.1, 0.5 * k);
            }
        }
        near * power
    }
}
