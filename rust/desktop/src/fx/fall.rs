//! Effects of a building coming down (rubble.rs draws the building itself):
//! dust rolling out low as it drops, then fires and smoke in its rubble.
use super::{mix, Burn, Cue, Fx, Kind};
use crate::rubble::Ruin;
use glam::{Mat4, Vec3};

/// A push of dust from under it.
#[derive(Clone, Copy)]
pub(super) struct Roll {
    p: Vec3,
    /// Along its walls, half of each.
    x: Vec3,
    z: Vec3,
    /// 0-1, how much comes out.
    k: f32,
    /// The last of it: what hangs over the heap goes up too.
    last: bool,
}

impl Fx {
    pub fn razed(&mut self, b: &Ruin) {
        let turn = Mat4::from_rotation_y(b.yaw);
        let (hw, hd) = b.half;
        let (x, z) = (turn.transform_vector3(Vec3::X * hw), turn.transform_vector3(Vec3::Z * hd));
        // As wide as a square one of the same ground.
        let r = (hw * hd).sqrt().max(1.2);
        let s = if b.town { (r * 0.6).clamp(2.2, 4.2) } else { (r * 0.9).clamp(2.4, 6.5) };
        self.he(b.p + Vec3::Y * 0.3, s, if b.town { 0 } else { 3 });
        if r < 2.4 && b.top < 3.0 {
            return;
        }
        let tall = b.top > 15.0;
        let roll = |k: f32, last: bool| Cue::Roll(Roll { p: b.p, x, z, k, last });
        self.later.push((b.wait + b.secs * 0.25, roll(0.6, false)));
        self.later.push((b.wait + b.secs * 0.8, roll(1.0, true)));
        if tall {
            // Dust bursting out where it breaks, and carried down with it.
            for k in 0..4 {
                let side = [x, z, -x, -z][k];
                self.later.push((b.wait + 0.05 * k as f32, Cue::Crack(b.p + side + Vec3::Y * b.top * 0.42, side, b.top / b.secs)));
            }
        }
        if self.at_sea(b.p) {
            return;
        }
        self.charred(b.p, r * 2.5, 200.0);
        // What burns in the heap, and what smoulders there long after.
        let done = b.wait + b.secs;
        let fires = if b.town { [(0.24, 0.55), (0.0, 0.0)] } else { [(0.34, 1.0), (if r > 4.5 { 0.22 } else { 0.0 }, 0.8)] };
        for (k, (wide, fire)) in fires.into_iter().enumerate().filter(|(_, f)| f.0 > 0.0) {
            let p = self.within(b.p, x, z, 0.45);
            self.burns.push(Burn { p: p + Vec3::Y * 0.5, r: (r * wide).min(2.4), age: -done * 0.7 - k as f32 * 0.8, life: self.rnd(15.0, 21.0), fire, smoke: if k == 0 { 0.9 } else { 0.0 }, seed: self.rnd(0.0, 0.99), kept: None });
        }
        let p = self.within(b.p, x, z, 0.3);
        self.burns.push(Burn { p: p + Vec3::Y * 0.4, r: (r * 0.24).min(1.6), age: -12.0, life: self.rnd(60.0, 80.0), fire: 0.0, smoke: 0.42, seed: self.rnd(0.0, 0.99), kept: None });
    }

    /// Somewhere inside its walls, `k` of the way out at most.
    fn within(&self, p: Vec3, x: Vec3, z: Vec3, k: f32) -> Vec3 {
        p + x * self.rnd(-k, k) + z * self.rnd(-k, k)
    }

    /// The dust of masonry, with some of the ground's own in it.
    fn plaster(&self, p: Vec3) -> [f32; 3] {
        mix([0.64, 0.61, 0.56], self.land(p).1, 0.35)
    }

    pub(super) fn roll(&mut self, q: Roll) {
        let r = (q.x.length() * q.z.length()).sqrt();
        let dust = self.plaster(q.p);
        self.skirt(q.p, r * 0.9, r * (1.5 + 0.7 * q.k), 1.3 + 0.5 * q.k, 0.75 * q.k, dust);
        // Out from under its walls, low and soon thin: units stand round it.
        let n = self.few(q.p, 6.0).max(3);
        let from = self.rnd(0.0, 1.0);
        for i in 0..n {
            let a = (i as f32 + from) / n as f32 * std::f32::consts::TAU;
            let out = q.x * a.cos() + q.z * a.sin();
            let (l, s) = (self.rnd(1.1, 1.7), r * self.rnd(0.8, 1.15));
            self.smoke(q.p + out * 0.95 + Vec3::Y * s * 0.22, out * self.rnd(0.9, 1.4) * q.k + Vec3::Y * 0.25, l, s * 0.42, s * 0.85, dust, 0.5 * q.k, 0.0, 1.9);
        }
        self.chunks(q.p + Vec3::Y * r * 0.3, 4.0 * q.k, 6.0, 0.35, 0.3, [0.46, 0.44, 0.41], 0.0);
        if q.last {
            for k in 0..3 {
                let p = self.within(q.p, q.x, q.z, 0.4) + Vec3::Y * r * 0.3;
                let (l, s) = (self.rnd(2.6, 4.2), r * self.rnd(0.9, 1.2));
                self.put(Kind::Smoke, p, Vec3::Y * self.rnd(0.5, 1.1 + 0.4 * k as f32), l, s * 0.7, s * 1.2, mix(dust, [0.3, 0.28, 0.26], 0.35), 0.5, 0.05, 0.5, 0.0);
            }
        }
    }

    /// Dust bursting out of a tower at `p`, on the side `out`, while it drops
    /// `fall` metres a second.
    pub(super) fn crack(&mut self, p: Vec3, out: Vec3, fall: f32) {
        let dust = self.plaster(p);
        let s = out.length() * 0.75;
        self.smoke(p, out * 0.7 - Vec3::Y * fall * 0.55, 1.6, s * 0.6, s * 1.4, dust, 0.6, -2.0, 0.35);
        self.chunks(p, 2.0, 5.0, 0.0, 0.32, [0.46, 0.44, 0.41], 0.0);
    }
}
