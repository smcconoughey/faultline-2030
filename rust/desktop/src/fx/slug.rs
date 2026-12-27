//! A railgun's shot: gone before anyone hears it. What is left is the line it
//! burnt through the air, right through the target and out behind it.
use super::{flat, Fx, Volley};
use faultline_core::DamageKind;
use glam::Vec3;

/// How far past its target it still goes through things, as in the rules.
const PAST: f32 = 9.0;

impl Fx {
    pub fn slug(&mut self, v: Volley) {
        let d = (v.to - v.from).normalize_or(Vec3::Z);
        let a = if v.dark { v.to - d * 8.0 } else { v.from };
        let level = flat(d);
        let end = v.to + level * PAST;
        self.beam(a, v.to, 1.5, 0.16, [0.3, 0.62, 1.7], 0.5);
        self.beam(a, v.to, 0.3, 0.28, [2.2, 2.7, 3.4], 1.0);
        self.beam(v.to, end, 0.5, 0.2, [1.0, 1.3, 1.9], 0.8);
        // The air it tore open closes slowly.
        self.beam(a, end, 0.5, 1.3, [0.3, 0.38, 0.52], 0.32);
        if !v.dark {
            self.star(a, 4.2, 0.15, [1.0, 1.35, 2.2]);
            let side = Vec3::new(level.z, 0.0, -level.x);
            for s in [-1.0, 1.0] {
                self.crackle(a - d * 6.0 + side * s * 0.5, a + side * s * 0.2, 0.07);
                for k in 0..4 {
                    let out = side * s * (3.0 + k as f32 * 1.6) + level * (2.0 - k as f32);
                    self.smoke(v.feet + out * 0.3 + Vec3::Y * 0.3, out + Vec3::Y * 0.4, 1.5 + 0.2 * k as f32, 0.8, 3.0, [0.5, 0.46, 0.4], 0.34, 0.2, 2.2);
                }
            }
        }
        self.shower(v.to, level, 16.0, 15.0, 1.6);
        self.star(v.to, 3.2, 0.14, [1.3, 1.4, 1.7]);
        self.impact(Volley { kind: DamageKind::Cannon, splash: 0.0, ..v }, d);
    }
}
