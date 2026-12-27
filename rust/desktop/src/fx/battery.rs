//! The heavy battery: how its turret and guns stand, a shell leaving, on
//! its way and coming down. The rules are the simulation's `battery.rs`.
use super::{flat, mix, Fx, Kind, Land, Look, Volley};
use crate::assets3d::Model;
use faultline_core::battery::{Gun, SPLASH};
use faultline_core::{BatteryState, DamageKind};
use glam::{Mat4, Vec3};
use std::f32::consts::PI;

/// How steep the guns stand: for the nearest and the furthest target, to
/// load, waiting for one, and left hanging (no two of those alike).
const NEAR: f32 = 0.42;
const FAR: f32 = 0.70;
const LOAD: f32 = 0.12;
const WAIT: f32 = 0.27;
const SLACK: [f32; 3] = [0.03, 0.085, 0.05];
/// How far a barrel runs back, metres.
const SLIDE: f32 = 1.4;
/// The guns come up again this many ticks before they are loaded: the
/// warning of the next salvo.
const RISE: u16 = 150;

/// The line its shell leaves in the air: twice a howitzer's.
pub(super) const TRAIL: Look = Look { c: [0.70, 0.68, 0.65], a: 0.62, w: (0.45, 2.3), life: 2.6 };

/// One of its shells, which burst wider than any other gun's.
pub(super) fn ours(v: &Volley) -> bool {
    v.kind == DamageKind::Arty && (v.splash * 1000.0 - SPLASH as f32).abs() < 1.0
}

/// How steep the guns stand for a target this far off, and the height of the
/// shell's arc that goes with it, as a share of the way.
fn steep(dist: f32) -> f32 {
    NEAR + (FAR - NEAR) * ((dist - 30.0) / 70.0).clamp(0.0, 1.0)
}
pub(super) fn arc(dist: f32) -> f32 {
    steep(dist).tan() / PI
}

/// A battery as it is drawn, for each barrel left to right: how steep it
/// stands, how fast that changes, and the seconds since it fired.
pub struct Turret {
    yaw: f32,
    turning: f32,
    steep: [f32; 3],
    speed: [f32; 3],
    shot: [f32; 3],
}

impl Turret {
    pub fn new(gun: &Gun) -> Self {
        Self { yaw: bearing(gun), turning: 0.0, steep: SLACK, speed: [0.0; 3], shot: [99.0; 3] }
    }

    /// A frame on. Out of sight (no `gun`) it stays as it was last seen.
    pub fn step(&mut self, gun: Option<&Gun>, state: BatteryState, at: (f32, f32), dt: f32) {
        for t in &mut self.shot {
            *t += dt;
        }
        let Some(gun) = gun else {
            self.turning = 0.0;
            return;
        };
        let left = (bearing(gun) - self.yaw + PI).rem_euclid(2.0 * PI) - PI;
        self.turning = left * (1.0 - (-9.0 * dt).exp());
        self.yaw += self.turning;
        let aim = gun.aim.map(|(x, z)| steep((x as f32 / 1000.0 - at.0).hypot(z as f32 / 1000.0 - at.1)));
        for i in 0..3 {
            let empty = if gun.salvo > 0 { i < usize::from(gun.salvo) } else { gun.ready > RISE };
            let want = match aim {
                _ if self.shot[i] < 1.5 => self.steep[i],
                _ if matches!(state, BatteryState::Neutral | BatteryState::Hushed) => SLACK[i],
                _ if empty => LOAD,
                Some(a) => a,
                None => WAIT,
            };
            let speed = ((want - self.steep[i]) * 3.0).clamp(-0.19, 0.19);
            self.speed[i] += (speed - self.speed[i]) * (1.0 - (-5.0 * dt).exp());
            self.steep[i] += self.speed[i] * dt;
        }
    }

    /// Where a part of the model is now.
    pub fn pose(&self, part: &str) -> Option<Mat4> {
        let i = part.bytes().last().map_or(0, |c| usize::from(c.wrapping_sub(b'0'))).min(2);
        match part.trim_end_matches(char::is_numeric) {
            "turret" => Some(Mat4::from_rotation_y(self.yaw)),
            // One wind for the flag, whichever way the guns point: across the
            // picture, and larger than life so it can be read.
            "flag" => Some(Mat4::from_rotation_y(-1.05 - self.yaw) * Mat4::from_scale(Vec3::splat(1.4))),
            "gun" => Some(Mat4::from_rotation_x(-self.steep[i])),
            "tube" => Some(Mat4::from_translation(-Vec3::Z * SLIDE * slid(self.shot[i]))),
            _ => None,
        }
    }

    /// Whether anything of it moves, for the anti-aliasing.
    pub fn moves(&self) -> bool {
        self.turning.abs() > 1e-4 || self.speed.iter().any(|s| s.abs() > 0.01) || self.shot.iter().any(|t| *t < 1.6)
    }

    /// Where a barrel ends now.
    fn end(&self, model: &Model, base: Mat4, i: usize) -> Option<Vec3> {
        let pivot = |name: &str| model.part(name).map(|k| model.parts[k].pivot);
        let (turret, gun) = (pivot("turret")?, pivot(["gun0", "gun1", "gun2"].get(i)?)?);
        let reach = model.meta["gun"]["reach"].as_f64()? as f32;
        let on = Mat4::from_rotation_x(-self.steep[i]).transform_vector3(Vec3::Z * reach);
        Some(base.transform_point3(turret + Mat4::from_rotation_y(self.yaw).transform_vector3(gun - turret + on)))
    }

    /// Barrel `i` goes off: where its muzzle is.
    pub fn fires(&mut self, model: &Model, base: Mat4, i: usize) -> Option<Vec3> {
        let p = self.end(model, base, i)?;
        self.shot[i] = 0.0;
        Some(p)
    }

    /// Smoke creeps out of the muzzles for a few seconds after a shot.
    pub fn breathe(&self, fx: &mut Fx, model: &Model, base: Mat4, dt: f32) {
        for i in (0..3).filter(|i| (0.35..3.6).contains(&self.shot[*i])) {
            let k = 1.0 - self.shot[i] / 3.6;
            if fx.rnd(0.0, 1.0) < dt * 11.0 * k {
                if let Some(p) = self.end(model, base, i) {
                    let (v, l, s) = (Vec3::Y * fx.rnd(0.5, 1.1), fx.rnd(1.4, 2.4), fx.rnd(1.3, 2.0));
                    fx.smoke(p, v, l, 0.5, s, [0.66, 0.63, 0.59], 0.34 * k + 0.08, 0.35, 1.0);
                }
            }
        }
    }
}

fn bearing(gun: &Gun) -> f32 {
    f32::from(gun.face.0).atan2(f32::from(gun.face.1))
}

/// How far back a barrel is so long after its shot, 0-1: back at a blow, and
/// run out again on its springs.
fn slid(t: f32) -> f32 {
    if t < 0.05 {
        return t / 0.05;
    }
    let k = ((t - 0.13) / 1.35).clamp(0.0, 1.0);
    1.0 - k * k * (3.0 - 2.0 * k)
}

impl Fx {
    /// A shell leaving: a tongue of fire, a bank of brown smoke rolling on
    /// after it, and the blast driving dust out low over the ground.
    pub(super) fn heavy_shot(&mut self, v: &Volley) {
        let way = v.to - v.from;
        let far = way.length();
        let d = (way + Vec3::Y * far * arc(far) * PI).normalize_or(Vec3::Z);
        let (p, ahead) = (v.from, flat(d));
        let (land, dust) = self.land(v.feet);
        // From as far back as the barrel has run by then.
        self.jet(p - d * SLIDE, d, 15.0, 8.0, 0.15, 1.35);
        self.star(p - d * 0.4, 4.6, 0.17, [1.0, 0.72, 0.38]);
        self.star(p + d * 2.8, 13.0, 0.13, [1.0, 0.7, 0.35]);
        self.glow(p + d * 4.0, d * 4.0, 0.3, 6.0, 9.0, [1.5, 0.72, 0.24], 0.7);
        // One ball of burning gas, not a string of them. It goes out into pale
        // smoke: powder leaves no soot to speak of.
        for (at, on, l, s0, s1) in [(2.0, 4.0, 0.27, 4.0, 7.6), (4.6, 6.5, 0.34, 5.2, 10.0), (6.9, 9.0, 0.29, 4.2, 7.8)] {
            self.emit(Kind::Fire, p + d * at, d * on, l, s0, s1, [1.3, 0.25, 0.8], 1.0, 0.8, 2.6);
        }
        let side = ahead.cross(Vec3::Y);
        for k in 0..8 {
            let far = k as f32 / 7.0;
            let on = d * (3.0 + far * 15.0) + side * self.rnd(-2.6, 2.6) + self.any() * 0.9 + Vec3::Y * self.rnd(0.0, 0.6);
            let (l, s) = (self.rnd(4.2, 6.4), self.rnd(8.6, 12.0));
            self.put(Kind::Smoke, p + d * (1.2 + far * 6.0), on, l, 4.6 + far * 1.8, s, mix([0.57, 0.50, 0.42], [0.75, 0.71, 0.65], far), 0.86 - far * 0.3, 0.1, 1.75, 0.35);
        }
        let q = Vec3::new(p.x, v.feet.y, p.z) + ahead * 1.5;
        let a = match land {
            Land::Paved => 0.65,
            Land::Water => 0.8,
            _ => 1.0,
        };
        self.skirt(q, 2.4, 13.0, 1.3, a * 0.8, dust);
        self.skirt(q, 1.2, 7.5, 0.95, a, dust);
        self.ring_out(q, 4.0, 30.0, 0.3, dust);
        self.ground_glow(q, 9.0, 0.2);
        let pale = mix(dust, [0.8, 0.77, 0.72], 0.35);
        let n = self.few(p, 13.0);
        for i in 0..n {
            // Most of it goes ahead, some to the sides.
            let turn = ((i as f32 + self.rnd(0.2, 0.8)) / n as f32 - 0.5) * 4.6;
            let o = Mat4::from_rotation_y(turn).transform_vector3(ahead);
            let on = o * self.rnd(6.5, 11.0) * (1.0 - 0.22 * turn.abs()) + Vec3::Y * self.rnd(0.2, 0.8);
            let (l, s) = (self.rnd(1.9, 3.4), self.rnd(5.6, 8.4));
            self.smoke(q + o * self.rnd(1.8, 3.4) + Vec3::Y * 0.5, on, l, 2.8, s, pale, a * 0.56, 0.0, 1.9);
        }
    }

    /// The front of the blast running out over the ground.
    fn ring_out(&mut self, p: Vec3, r0: f32, r1: f32, life: f32, dust: [f32; 3]) {
        let dim = self.dim();
        self.emit(Kind::Shock, p + Vec3::Y * 0.3, Vec3::ZERO, life, r0, r1, mix(dust, [1.0; 3], 0.5).map(|c| c * dim), 0.34 * dim, 0.0, 0.0);
    }

    /// One coming down: a howitzer shell's fountain, far bigger, a front over
    /// the ground and a column of its earth that stands a while.
    pub(super) fn heavy_hit(&mut self, p: Vec3, land: Land, dust: [f32; 3]) {
        self.bangs.push(p);
        let black = |q: &super::P| q.kind == Kind::Disc && !q.add;
        let again = self.parts.iter().any(|q| black(q) && (q.p - p).length_squared() < 40.0);
        self.fountain(p, 6.2, 1.0, land, dust);
        self.ring_out(p, 5.0, 38.0, 0.4, dust);
        if land == Land::Water {
            return;
        }
        // Three on one spot leave a burnt patch, not a hole of pure black.
        if let Some(q) = self.parts.last_mut().filter(|q| black(q)) {
            q.a *= if again { 0.35 } else { 0.8 };
        }
        self.emit(Kind::Earth, p, Vec3::ZERO, 1.75, 22.0, 25.0, mix(dust, [0.2, 0.18, 0.16], 0.4), 0.9, 0.0, 0.0);
        self.skirt(p, 3.0, 18.0, 2.1, 0.7, dust);
        for k in 0..self.few(p, 5.0) {
            let k = k as f32;
            let on = Vec3::Y * (2.6 + k * 1.5) + self.any() * 0.5;
            let (l, s) = (self.rnd(2.8, 4.4), self.rnd(4.8, 6.6));
            self.smoke(p + self.out() * 1.4 + Vec3::Y * (1.5 + k * 1.4), on, l, 2.6, s, mix(dust, [0.24, 0.22, 0.2], 0.6), 0.5, 0.2, 0.7);
        }
    }
}
