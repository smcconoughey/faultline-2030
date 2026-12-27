//! A railgun's shot: gone before anyone hears it. What is left is the line it
//! burnt through the air, right through the target and out behind it.
use super::{flat, Fx, Volley};
use faultline_core::DamageKind;
use glam::{Quat, Vec3};

/// How far past its target it still goes through things, as in the rules.
const PAST: f32 = 9.0;

/// How long a rocket thrown by magnets flies before its motor lights.
pub(super) const COLD: f32 = 0.45;

impl Fx {
    /// Its capacitors filling, `k` from 0 to 1: light creeps up the barrel and
    /// gathers at the muzzle. A few sprites a frame while it lasts.
    pub fn charge(&mut self, muzzle: Vec3, along: Vec3, len: f32, k: f32, seed: u32) {
        let c = [0.45 + 0.9 * k * k, 0.85 + 1.2 * k * k, 1.9 + 1.6 * k * k];
        for i in 0..6 {
            let f = i as f32 / 5.0;
            if f <= k * 1.15 {
                let flick = 0.75 + 0.25 * ((seed + i) as f32 * 2.4 + k * 60.0).sin();
                self.dot(muzzle - along * len * (1.0 - f), c.map(|v| v * flick * (0.35 + 0.65 * k)), 0.2 + 0.24 * k);
            }
        }
        self.dot(muzzle, c.map(|v| v * k * k * 1.4), 0.35 + 1.25 * k * k);
        if k > 0.35 && self.rnd(0.0, 1.0) < 0.35 {
            let a = muzzle - along * len * self.rnd(0.1, 1.0);
            self.crackle(a, a + self.any() * 0.7, 0.05);
        }
    }

    /// The ground under the line it took, thrown up from the gun outwards.
    pub fn furrow(&mut self, on: &[Vec3], d: Vec3, soil: [f32; 3]) {
        let (d, n) = (flat(d), on.len().max(1) as f32);
        let side = Vec3::new(d.z, 0.0, -d.x);
        for (i, p) in on.iter().enumerate() {
            let k = 1.0 - 0.5 * i as f32 / n;
            for s in [-1.0, 1.0] {
                let up = self.rnd(1.0, 2.4);
                self.smoke(*p + side * s * 0.35, side * s * self.rnd(1.2, 2.6) + d * 2.0 + Vec3::Y * up, 0.8, 0.9 * k, 2.6, soil, 0.42 * k, 0.25, 1.9);
            }
        }
    }

    /// What the biggest tank guns do on top of an ordinary one: a flash twice
    /// as long, and a wide ring of dust beaten out of the ground.
    pub fn long_gun(&mut self, v: Volley) {
        if v.dark {
            return;
        }
        let d = (v.to - v.from).normalize_or(Vec3::Z);
        let side = Vec3::new(-d.z, 0.0, d.x).normalize_or(Vec3::X);
        self.jet(v.from, d, 9.0, 3.8, 0.2, 1.4);
        for k in [-1.0, 1.0] {
            self.jet(v.from - d * 0.4, (side * k - d * 0.15).normalize(), 4.6, 2.0, 0.14, 1.2);
        }
        self.star(v.from + d * 1.2, 7.0, 0.1, [1.0, 0.7, 0.35]);
        let (_, dust) = self.land(v.feet);
        let q = Vec3::new(v.from.x + d.x * 1.2, v.feet.y, v.from.z + d.z * 1.2);
        self.skirt(q, 1.6, 8.5, 0.9, 0.7, dust);
        self.ground_glow(q, 6.0, 0.16);
        for k in 0..10 {
            let out = Quat::from_rotation_y(k as f32 * 0.63).mul_vec3(flat(d));
            let sp = self.rnd(4.5, 7.5);
            self.smoke(q + out * 1.4 + Vec3::Y * 0.3, out * sp + Vec3::Y * 0.4, 1.3, 1.5, 4.0, dust, 0.36, 0.1, 2.6);
        }
    }

    /// A rocket thrown out by magnets: light runs up the coils and off the end,
    /// some dust, no flame and no smoke until its motor lights far out.
    pub fn thrown(&mut self, v: Volley) {
        let way = v.to - v.from;
        let (d, dist) = (way.normalize_or(Vec3::Z), way.length().max(1.0));
        let dur = v.flight.max(0.6);
        self.count += 1;
        let arc = if dur > 2.2 { (dur * dur * 2.6 / dist).clamp(0.3, 0.75) } else { 0.16 };
        self.shots.push(super::Shot { v, t: 0.0, dur, arc, weave: 0.1, trail: self.count, seen: false, line: (0.095, 3.4), hits: true });
        if v.dark {
            return;
        }
        let up = (d + Vec3::Y * 0.6).normalize();
        for k in 0..6 {
            let p = v.from - up * k as f32 * 0.95;
            self.star(p, 1.9 - 0.18 * k as f32, 0.12 + 0.05 * k as f32, [0.35, 0.75, 1.7]);
        }
        self.crackle(v.from - up * 5.0, v.from + up * 0.6, 0.09);
        self.crackle(v.from - up * 3.0, v.from + up * 1.2, 0.07);
        let (_, dust) = self.land(v.feet);
        self.skirt(v.feet, 1.2, 4.6, 0.9, 0.45, dust);
    }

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
