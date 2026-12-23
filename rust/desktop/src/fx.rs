//! Battle effects after fx.js: muzzle flashes, tracers and projectiles,
//! impacts, explosions, smoke, sparks, shock rings, scorch marks, burning
//! wrecks. The simulation resolves hits instantly; here every shot flies
//! from the muzzle and its impact plays when it arrives.
use faultline_core::DamageKind;
use glam::Vec3;

/// One particle as the GPU draws it (64 bytes).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Sprite {
    /// Centre, size.
    pub pos: [f32; 4],
    /// Premultiplied colour: rgb*a, a (0 alpha adds light). Weather the
    /// shader lights itself (see `weather.rs`) gives its own colour and alpha.
    pub col: [f32; 4],
    /// Stretch axis for streaks (zero for billboards), kind.
    pub axis: [f32; 4],
    /// Second axis of a flat card, noise seed.
    pub side: [f32; 4],
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    /// Soft cloudy puff, blended over (smoke, dust).
    Smoke,
    /// Soft radial light, added (fire, glow, flash).
    Glow,
    /// Line along the velocity, added (sparks, cones, tracers).
    Streak,
    /// Flat expanding ring on the ground.
    Ring,
    /// Flat soft disc on the ground (scorch: dark, blended; glow: added).
    Disc,
    /// Soft puff lit by the scene (snow, sand or soot thrown up from the ground).
    Lit,
    /// A leaf tumbling through the air.
    Leaf,
    /// Burning gas going from white heat to soot (colour: heat, soot shade).
    Fire,
    /// Pressure front over the ground, drawn past small rises.
    Shock,
    /// The same standing up in the air: a thin shell facing the camera.
    Dome,
    /// A fixed line of light along the velocity, which does not move it.
    Beam,
}

#[derive(Clone, Copy)]
struct P {
    p: Vec3,
    v: Vec3,
    age: f32,
    life: f32,
    s0: f32,
    s1: f32,
    c: [f32; 3],
    a: f32,
    kind: Kind,
    /// Upward acceleration (negative falls).
    lift: f32,
    drag: f32,
    add: bool,
}

/// A shot in flight.
struct Shot {
    from: Vec3,
    to: Vec3,
    t: f32,
    dur: f32,
    kind: DamageKind,
    heavy: bool,
    splash: f32,
    air: bool,
    trail: f32,
    /// Simulation round id (0 for direct fire) and arc height factor.
    round: u32,
    arc: f32,
}

/// A wreck left where a vehicle died: the burnt-out hull of what it was,
/// burning at first, then smouldering, then cold, and it stays on the
/// field (the oldest go once there are too many) so the ground shows where
/// the fighting was.
pub struct Wreck {
    pub p: Vec3,
    pub rot: f32,
    pub age: f32,
    /// Model of the vehicle that died (`u:<id>`), drawn burnt.
    pub model: Option<String>,
    /// Turret knocked askew, radians.
    pub skew: f32,
    /// A ship: it settles and goes under.
    pub ship: bool,
    /// A salvageable scrap wreck lay here (so it goes when that is stripped).
    pub scrap: bool,
}

/// Most wrecks kept on the field at once.
const MAX_WRECKS: usize = 90;

#[derive(Default)]
pub struct Fx {
    parts: Vec<P>,
    shots: Vec<Shot>,
    wrecks: Vec<Wreck>,
    seed: std::cell::Cell<u32>,
}

const MAX: usize = 9000;

impl Fx {
    pub(crate) fn rnd(&self, a: f32, b: f32) -> f32 {
        let s = self.seed.get().wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.seed.set(s);
        a + (b - a) * ((s >> 8) as f32 / (1u32 << 24) as f32)
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn emit(&mut self, kind: Kind, p: Vec3, v: Vec3, life: f32, s0: f32, s1: f32, c: [f32; 3], a: f32, lift: f32, drag: f32) {
        if self.parts.len() >= MAX {
            return;
        }
        let add = matches!(kind, Kind::Glow | Kind::Streak | Kind::Beam);
        self.parts.push(P { p, v, age: 0.0, life: life.max(0.02), s0, s1, c, a, kind, lift, drag, add });
    }
    pub(crate) fn smoke(&mut self, p: Vec3, v: Vec3, life: f32, s0: f32, s1: f32, c: [f32; 3], a: f32, lift: f32, drag: f32) {
        self.emit(Kind::Smoke, p, v, life, s0, s1, c, a, lift, drag);
    }
    pub(crate) fn glow(&mut self, p: Vec3, v: Vec3, life: f32, s0: f32, s1: f32, c: [f32; 3], a: f32) {
        self.emit(Kind::Glow, p, v, life, s0, s1, c, a, 0.0, 2.0);
    }
    pub(crate) fn star(&mut self, p: Vec3, s: f32, life: f32, c: [f32; 3]) {
        self.emit(Kind::Glow, p, Vec3::ZERO, life, s, s * 1.25, [c[0] * 2.0, c[1] * 2.0, c[2] * 2.0], 0.85, 0.0, 0.0);
    }
    fn fireball(&mut self, p: Vec3, v: Vec3, life: f32, s0: f32, s1: f32, heat: f32) {
        let h = heat * self.rnd(0.8, 1.2);
        let g = self.rnd(0.45, 0.6);
        self.emit(Kind::Glow, p, v, life, s0, s1, [1.7 * h, g * 1.5 * h, 0.2 * h], 0.85, -1.5, 2.5);
    }
    fn spark(&mut self, p: Vec3, n: usize, sp: f32) {
        for _ in 0..n {
            let v = Vec3::new(self.rnd(-1.0, 1.0) * sp, self.rnd(0.3, 1.2) * sp, self.rnd(-1.0, 1.0) * sp);
            let life = self.rnd(0.15, 0.45);
            let g = self.rnd(0.65, 0.9);
            self.emit(Kind::Streak, p, v, life, 0.07, 0.05, [1.0, g, 0.35], 1.0, -16.0, 0.6);
        }
    }
    pub(crate) fn burst(&mut self, p: Vec3, n: usize, sp: f32, life: f32, w: f32, c: [f32; 3], grav: f32, up: f32) {
        for _ in 0..n {
            let a = self.rnd(0.0, std::f32::consts::TAU);
            let h = self.rnd(-0.2, 1.0) * up + (1.0 - up) * self.rnd(-1.0, 1.0);
            let r = (1.0 - h * h).max(0.0).sqrt();
            let s = sp * self.rnd(0.4, 1.0);
            let v = Vec3::new(a.cos() * r * s, h * s, a.sin() * r * s);
            let l = life * self.rnd(0.5, 1.2);
            self.emit(Kind::Streak, p, v, l, w, w * 0.6, c, 1.0, -grav, 0.4);
        }
    }
    fn cone(&mut self, p: Vec3, d: Vec3, len: f32, w: f32, life: f32, c: [f32; 3]) {
        self.emit(Kind::Streak, p + d * len * 0.5, d * len * 6.0, life, w, w * 0.5, [c[0] * 1.6, c[1] * 1.6, c[2] * 1.6], 0.8, 0.0, 30.0);
    }
    fn ring(&mut self, p: Vec3, size: f32, dur: f32, a: f32) {
        self.emit(Kind::Ring, p + Vec3::Y * 0.25, Vec3::ZERO, dur, size * 0.3, size * 2.0, [0.72, 0.64, 0.52], a, 0.0, 0.0);
    }
    pub(crate) fn ground_glow(&mut self, p: Vec3, size: f32, dur: f32) {
        let mut q = P { p: p + Vec3::Y * 0.2, v: Vec3::ZERO, age: 0.0, life: dur, s0: size * 2.0, s1: size * 2.6, c: [1.0, 0.5, 0.16], a: 0.6, kind: Kind::Disc, lift: 0.0, drag: 0.0, add: true };
        if self.parts.len() < MAX {
            q.c = [q.c[0] * 1.4, q.c[1] * 1.4, q.c[2] * 1.4];
            self.parts.push(q);
        }
    }
    /// How full the particle pool is, 0-1.
    pub(crate) fn load(&self) -> f32 {
        self.parts.len() as f32 / MAX as f32
    }
    /// How many times something happens that should happen `n` times on average.
    pub(crate) fn often(&self, n: f32) -> usize {
        (n + self.rnd(0.0, 1.0)) as usize
    }
    /// A ball of burning gas: `heat` 1 starts white hot, `soot` how soon it darkens.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn fire(&mut self, p: Vec3, v: Vec3, life: f32, s0: f32, s1: f32, heat: f32, soot: f32, a: f32) {
        self.emit(Kind::Fire, p, v, life, s0, s1, [heat, soot, 0.0], a, 0.8, 2.6);
    }
    /// A straight line of light from `a` to `b`.
    pub(crate) fn beam(&mut self, a: Vec3, b: Vec3, w: f32, life: f32, c: [f32; 3], alpha: f32) {
        self.emit(Kind::Beam, (a + b) * 0.5, b - a, life, w, w * 0.5, c, alpha, 0.0, 0.0);
    }
    fn scorch(&mut self, p: Vec3, size: f32) {
        self.scorch_for(p, size, 180.0);
    }
    pub(crate) fn scorch_for(&mut self, p: Vec3, size: f32, life: f32) {
        if self.parts.len() >= MAX {
            return;
        }
        // Keep persistent battle scars capped so long matches stay fast.
        let scorches = self.parts.iter().filter(|q| q.kind == Kind::Disc && !q.add).count();
        if scorches >= 260 {
            if let Some(old) = self.parts.iter().position(|q| q.kind == Kind::Disc && !q.add) {
                self.parts.swap_remove(old);
            }
        }
        self.parts.push(P { p: p + Vec3::Y * 0.06, v: Vec3::ZERO, age: 0.0, life, s0: size, s1: size, c: [0.06, 0.05, 0.04], a: 0.78, kind: Kind::Disc, lift: 0.0, drag: 0.0, add: false });
    }
    fn dirt(&mut self, p: Vec3, s: f32) {
        for _ in 0..4 {
            let v = Vec3::new(self.rnd(-1.0, 1.0) * s, self.rnd(2.0, 5.0) * s, self.rnd(-1.0, 1.0) * s);
            let l = self.rnd(0.5, 0.9);
            self.smoke(p, v, l, 0.25 * s, 0.9 * s, [0.5, 0.43, 0.33], 0.55, -6.0, 1.5);
        }
    }

    /* ---------- weapons ---------- */

    /// A shot fired from `from` at `to` (ground points; heights added here).
    #[allow(clippy::too_many_arguments)]
    pub fn fired(&mut self, from: Vec3, to: Vec3, kind: DamageKind, splash: f32, shooter_inf: bool, shooter_h: f32, target_h: f32, target_air: bool, flight: f32, round: u32) {
        let mz = from + Vec3::Y * shooter_h;
        let hit = to + Vec3::Y * target_h;
        let d = (hit - mz).normalize_or(Vec3::Z);
        let dist = (hit - mz).length();
        use DamageKind as D;
        let (speed, heavy) = match kind {
            D::Bullet => (if shooter_inf { 260.0 } else { 300.0 }, false),
            D::Autocannon => (220.0, true),
            D::Cannon => (180.0, true),
            D::Arty => (70.0, true),
            D::Missile | D::Sam => (75.0, true),
            D::Rocket => (60.0, true),
            D::Bomb => (40.0, true),
            D::Laser | D::Emp => (1e4, false),
            _ => (120.0, false),
        };
        // Muzzle.
        match kind {
            D::Bullet | D::Autocannon | D::None => {
                let s = if kind == D::Autocannon { 1.1 } else if shooter_inf { 0.45 } else { 0.7 } * self.rnd(0.85, 1.15);
                self.star(mz + d * s * 0.3, s * 1.6, if shooter_inf { 0.055 } else { 0.045 }, [1.0, 0.78, 0.45]);
                if !shooter_inf {
                    self.cone(mz, d, 1.2 * s, s * 0.55, 0.05, [1.0, 0.7, 0.35]);
                }
                if kind == D::Autocannon || self.rnd(0.0, 1.0) < 0.3 {
                    let v = d * 1.5 + Vec3::Y * 0.4;
                    self.smoke(mz, v, 0.8, 0.15, 0.8, [0.85, 0.83, 0.8], 0.22, 0.2, 1.5);
                }
            }
            D::Cannon | D::Arty => {
                let big = if kind == D::Arty { 1.35 } else { 1.0 };
                let s = 1.9 * big;
                self.star(mz + d * s * 0.6, s * 1.8, 0.08, [1.0, 0.7, 0.35]);
                for _ in 0..4 {
                    let k = self.rnd(0.4, 1.4);
                    let v = d * self.rnd(4.0, 9.0) + Vec3::Y * self.rnd(0.0, 0.5);
                    let l = self.rnd(0.1, 0.18);
                    let s1 = s * self.rnd(0.9, 1.3);
                    self.fireball(mz + d * s * k, v, l, s * 0.5, s1, 1.2);
                }
                self.cone(mz, d, 4.5 * big, s * 0.6, 0.09, [1.0, 0.6, 0.25]);
                for _ in 0..(10.0 * big) as usize {
                    let a = self.rnd(0.0, std::f32::consts::TAU);
                    let side = Vec3::new(-d.z, 0.0, d.x).normalize_or(Vec3::X);
                    let v = d * self.rnd(3.0, 9.0) + side * a.cos() * 3.0 + Vec3::Y * (a.sin() * 2.0 + 0.6);
                    let l = self.rnd(1.6, 3.2);
                    let s1 = self.rnd(2.4, 3.6) * big;
                    self.smoke(mz + d * self.rnd(0.5, 2.5), v, l, 0.9, s1, [0.82, 0.8, 0.76], 0.42, 0.2, 2.6);
                }
                if shooter_h < 4.0 {
                    self.ring(from, 3.2 * big, 0.5, 0.45);
                    self.ground_glow(from + d * 2.0, 2.2 * big, 0.14);
                }
            }
            D::Missile | D::Rocket | D::Sam | D::Thermo => {
                let back = -d;
                let s = if kind == D::Rocket || kind == D::Thermo { 1.4 } else { 1.0 };
                self.star(mz, 1.8 * s, 0.07, [1.0, 0.7, 0.35]);
                for _ in 0..3 {
                    let v = back * self.rnd(2.0, 5.0) + Vec3::Y * self.rnd(0.2, 1.0);
                    let l = self.rnd(0.15, 0.28);
                    let s1 = self.rnd(1.8, 2.6) * s;
                    self.fireball(mz, v, l, 0.8 * s, s1, 1.0);
                }
                for _ in 0..6 {
                    let v = back * self.rnd(3.0, 9.0) + Vec3::new(self.rnd(-1.0, 1.0), self.rnd(0.2, 1.4), self.rnd(-1.0, 1.0));
                    let l = self.rnd(1.6, 3.0) * s;
                    let s1 = self.rnd(2.5, 4.0) * s;
                    self.smoke(mz + back * self.rnd(0.5, 2.0), v, l, 0.8, s1, [0.84, 0.82, 0.78], 0.5, 0.1, 1.4);
                }
            }
            D::Laser => {
                self.emit(Kind::Streak, (mz + hit) * 0.5, (hit - mz) * 6.0, 0.12, 0.25, 0.1, [0.6, 1.6, 2.4], 1.0, 0.0, 6.0);
            }
            _ => {}
        }
        if speed > 5000.0 {
            self.impact(hit, kind, splash, target_air);
            return;
        }
        // Artillery and rockets fly for as long as the simulation says.
        let (dur, arc, to) = if round > 0 {
            (flight.max(0.1), if kind == D::Arty { 0.3 } else { 0.16 }, to + Vec3::Y * 0.3)
        } else {
            ((dist / speed).max(0.04), if kind == D::Arty { 0.25 } else { 0.0 }, hit)
        };
        self.shots.push(Shot { from: mz, to, t: 0.0, dur, kind, heavy, splash, air: target_air, trail: 0.0, round, arc });
    }

    /// What a shot does when it lands.
    fn impact(&mut self, p: Vec3, kind: DamageKind, splash: f32, air: bool) {
        use DamageKind as D;
        if air && matches!(kind, D::Sam | D::Missile | D::Autocannon | D::Cannon) {
            self.flak(p, if kind == D::Sam { 1.6 } else { 1.2 });
            return;
        }
        match kind {
            D::Bullet | D::None => {
                if self.rnd(0.0, 1.0) < 0.5 {
                    self.dirt(p, 0.6);
                } else {
                    self.star(p, 0.55, 0.04, [1.0, 0.85, 0.6]);
                    self.spark(p, 3, 6.0);
                }
            }
            D::Autocannon => {
                self.star(p, 1.4, 0.06, [1.0, 0.7, 0.35]);
                self.glow(p, Vec3::Y * 0.6, 0.22, 0.8, 1.8, [1.0, 0.55, 0.2], 1.0);
                self.spark(p, 6, 7.0);
                self.smoke(p, Vec3::Y, 1.1, 0.6, 2.0, [0.3, 0.29, 0.28], 0.45, 0.2, 0.6);
            }
            D::Cannon => {
                self.star(p, 2.6, 0.07, [1.0, 0.9, 0.7]);
                for _ in 0..4 {
                    let v = Vec3::new(self.rnd(-1.0, 1.0), self.rnd(0.5, 1.5), self.rnd(-1.0, 1.0));
                    let l = self.rnd(0.25, 0.45);
                    let s1 = self.rnd(1.6, 2.4);
                    self.fireball(p, v, l, 0.8, s1, 1.2);
                }
                self.burst(p, 26, 16.0, 0.55, 0.06, [1.0, 0.82, 0.5], 22.0, 0.55);
                for _ in 0..6 {
                    let v = Vec3::new(self.rnd(-1.0, 1.0), self.rnd(0.6, 2.0), self.rnd(-1.0, 1.0));
                    let l = self.rnd(1.2, 2.4);
                    let s1 = self.rnd(2.4, 3.4);
                    self.smoke(p, v, l, 0.8, s1, [0.16, 0.15, 0.14], 0.55, 0.3, 0.8);
                }
                if splash > 1.8 {
                    self.he(p, splash, 0);
                } else if !air {
                    self.scorch(p, 2.1);
                }
            }
            D::Missile | D::Rocket | D::Charge => {
                if splash > 1.8 {
                    self.he(p, splash, 0);
                } else if !air {
                    self.scorch(p, 2.1);
                } else {
                    self.heat(p, if kind == D::Rocket { 0.85 } else { 1.0 });
                }
            }
            D::Thermo => self.he(p, splash.max(3.0) * 1.2, 0),
            D::Sam => self.flak(p, 1.4),
            D::Arty | D::Bomb => self.he(p, splash.max(2.4), 0),
            D::Kamikaze => self.drone_hit(p, splash.max(2.4)),
            D::Emp => {
                self.emit(Kind::Ring, p + Vec3::Y * 0.3, Vec3::ZERO, 0.6, 1.0, splash.max(4.0) * 2.0, [0.5, 0.8, 1.0], 0.8, 0.0, 0.0);
                self.glow(p, Vec3::ZERO, 0.3, 2.0, 5.0, [0.4, 0.8, 1.4], 1.0);
            }
            D::Laser => {
                self.spark(p, 5, 5.0);
                self.star(p, 1.2, 0.08, [0.6, 0.9, 1.0]);
            }
        }
    }

    fn heat(&mut self, p: Vec3, s: f32) {
        self.star(p, 2.6 * s, 0.08, [1.0, 0.78, 0.45]);
        for _ in 0..10 {
            let a = self.rnd(0.0, std::f32::consts::TAU);
            let sp = self.rnd(0.5, 2.5) * s;
            let v = Vec3::new(a.cos() * sp, self.rnd(0.6, 2.6), a.sin() * sp);
            let l = self.rnd(0.35, 0.65);
            let s1 = self.rnd(2.0, 3.0) * s;
            self.fireball(p, v, l, 1.2 * s, s1, 1.0);
        }
        self.burst(p, 22, 14.0, 0.6, 0.065, [1.0, 0.75, 0.4], 20.0, 0.6);
        for _ in 0..8 {
            let v = Vec3::new(self.rnd(-1.0, 1.0), self.rnd(1.0, 2.5), self.rnd(-1.0, 1.0));
            let l = self.rnd(1.6, 3.0);
            let s1 = self.rnd(2.6, 3.8) * s;
            self.smoke(p + Vec3::Y * 0.3, v, l, s, s1, [0.22, 0.21, 0.2], 0.5, 0.4, 0.8);
        }
        self.ground_glow(p, 2.5 * s, 0.3);
        self.ring(p, 2.8 * s, 0.45, 0.35);
        self.scorch(p, 2.5 * s);
    }

    fn flak(&mut self, p: Vec3, s: f32) {
        self.star(p, s * 2.4, 0.08, [1.0, 0.85, 0.6]);
        for _ in 0..5 {
            let v = Vec3::new(self.rnd(-2.0, 2.0), self.rnd(-1.0, 2.0), self.rnd(-2.0, 2.0));
            let l = self.rnd(0.2, 0.4);
            let s1 = s * self.rnd(1.6, 2.4);
            self.fireball(p, v, l, s * 0.8, s1, 1.1);
        }
        for _ in 0..8 {
            let o = Vec3::new(self.rnd(-0.4, 0.4), self.rnd(-0.4, 0.4), self.rnd(-0.4, 0.4)) * s;
            let v = Vec3::new(self.rnd(-1.0, 1.0), self.rnd(-0.2, 0.6), self.rnd(-1.0, 1.0));
            let l = self.rnd(2.0, 3.4);
            let s1 = s * self.rnd(1.8, 2.6);
            self.smoke(p + o, v, l, s * 0.7, s1, [0.14, 0.13, 0.13], 0.6, -0.2, 0.9);
        }
        self.burst(p, 18, 13.0, 0.9, 0.06, [1.0, 0.75, 0.35], 14.0, 0.1);
    }

    /// Ground high-explosive blast of size `s` (heBlast).
    pub fn he(&mut self, p: Vec3, s: f32, metal: usize) {
        self.star(p + Vec3::Y * 0.6, s * 1.8, 0.09, [1.0, 0.8, 0.5]);
        self.glow(p + Vec3::Y * 0.5, Vec3::ZERO, 0.18, s * 1.2, s * 2.6, [1.0, 0.7, 0.4], 0.8);
        let nf = (s * 2.6).clamp(6.0, 30.0) as usize;
        for _ in 0..nf {
            let a = self.rnd(0.0, std::f32::consts::TAU);
            let sp = self.rnd(0.3, 1.0) * s * 0.9;
            let v = Vec3::new(a.cos() * sp, self.rnd(0.6, 1.8) * s * 0.55, a.sin() * sp);
            let l = self.rnd(0.4, 0.85);
            let s1 = s * self.rnd(0.9, 1.5);
            self.fireball(p + Vec3::new(a.cos() * s * 0.15, 0.4, a.sin() * s * 0.15), v, l, s * 0.5, s1, 1.0);
        }
        let ns = (s * 1.8).clamp(5.0, 22.0) as usize;
        for _ in 0..ns {
            let a = self.rnd(0.0, std::f32::consts::TAU);
            let sp = self.rnd(0.2, 0.8) * s * 0.5;
            let v = Vec3::new(a.cos() * sp, self.rnd(1.0, 2.6) + s * 0.25, a.sin() * sp);
            let l = self.rnd(1.8, 3.4) + if s > 4.0 { 1.6 } else { 0.0 };
            let s1 = s * self.rnd(1.1, 1.8);
            let o = self.rnd(0.0, s * 0.3);
            self.smoke(p + Vec3::Y * (0.5 + o), v, l, s * 0.5, s1, [0.2, 0.19, 0.18], 0.6, -0.4, 0.8);
        }
        for _ in 0..(s * 2.0).clamp(4.0, 20.0) as usize {
            let o = Vec3::new(self.rnd(-0.3, 0.3) * s, 0.5, self.rnd(-0.3, 0.3) * s);
            let v = Vec3::new(self.rnd(-1.0, 1.0) * s * 0.3, self.rnd(5.0, 11.0) * (0.6 + s * 0.08), self.rnd(-1.0, 1.0) * s * 0.3);
            let l = self.rnd(1.1, 2.0);
            let s1 = s * self.rnd(0.9, 1.4);
            self.smoke(p + o, v, l, s * 0.35, s1, [0.36, 0.29, 0.21], 0.7, -7.0, 1.4);
        }
        for _ in 0..(s * 2.0).clamp(4.0, 18.0) as usize {
            let a = self.rnd(0.0, std::f32::consts::TAU);
            let sp = self.rnd(3.0, 6.0) + s * 0.9;
            let v = Vec3::new(a.cos() * sp, self.rnd(0.3, 1.2), a.sin() * sp);
            let l = self.rnd(1.0, 2.0);
            self.smoke(p + Vec3::Y * 0.3, v, l, s * 0.4, s * 1.4, [0.5, 0.43, 0.33], 0.5, 0.0, 2.2);
        }
        if metal > 0 {
            self.burst(p + Vec3::Y * 0.5, metal * 6, 10.0, 1.4, 0.12, [0.5, 0.45, 0.4], 18.0, 0.9);
        }
        self.ring(p, s * 1.6, 0.5 + s * 0.03, 0.55);
        self.scorch(p, s * 2.35);
        self.ground_glow(p, s * 1.4, 0.35 + s * 0.02);
        let n = (s * 3.0).clamp(8.0, 34.0) as usize;
        self.burst(p + Vec3::Y * 0.4, n, 12.0 + s * 1.5, 0.7, 0.07, [1.0, 0.75, 0.35], 20.0, 0.7);
    }

    /// Something died at `p`: vehicle, infantry or building of `size`.
    #[allow(clippy::too_many_arguments)]
    pub fn died(&mut self, p: Vec3, building: bool, infantry: bool, size: f32, rot: f32, model: Option<String>, ship: bool) {
        if infantry {
            // The body falls (gait.rs); its dust comes up when it lands.
            return;
        }
        if building {
            let s = (size * 1.6).max(3.0);
            self.he(p, s, 3);
            for _ in 0..12 {
                let o = Vec3::new(self.rnd(-1.0, 1.0) * size, self.rnd(0.5, 2.0), self.rnd(-1.0, 1.0) * size);
                let v = Vec3::new(self.rnd(-1.0, 1.0), self.rnd(1.0, 3.0), self.rnd(-1.0, 1.0));
                let l = self.rnd(3.0, 6.0);
                let s1 = self.rnd(4.0, 8.0);
                self.smoke(p + o, v, l, 2.0, s1, [0.62, 0.58, 0.52], 0.55, -0.2, 0.6);
            }
            return;
        }
        self.he(p, 3.0, 3);
        // A turret blown off its ring or askew, a hull slewed in its last
        // moment: no two wrecks lie the same.
        let skew = self.rnd(-0.9, 0.9);
        let rot = rot + self.rnd(-0.25, 0.25);
        if self.wrecks.len() >= MAX_WRECKS {
            self.wrecks.remove(0);
        }
        self.wrecks.push(Wreck { p, rot, age: 0.0, model, skew, ship, scrap: false });
    }

    /// A body hits the ground.
    pub fn thud(&mut self, p: Vec3, hard: bool) {
        for _ in 0..if hard { 5 } else { 2 } {
            let v = Vec3::new(self.rnd(-0.8, 0.8), self.rnd(0.1, 0.4), self.rnd(-0.8, 0.8));
            let l = self.rnd(0.5, 1.0);
            self.smoke(p + Vec3::Y * 0.1, v, l, 0.2, if hard { 1.1 } else { 0.7 }, [0.56, 0.5, 0.41], 0.26, 0.0, 2.0);
        }
    }

    /// Damage smoke: call per frame for a hurt vehicle or building. Its
    /// colour says how badly: thin pale wisps when scratched (under 2/3),
    /// grey smoke when hurt (under 2/5), a black column with flames when
    /// it is about to go (under 1/5), so health reads without a bar.
    pub fn hurt(&mut self, p: Vec3, hp: f32, building: bool, dt: f32) {
        let (crit, bad) = if building { (0.3, 0.55) } else { (0.2, 0.4) };
        let (rate, col, a, grow) = if hp < crit {
            (if building { 10.0 } else { 9.0 }, [0.1, 0.095, 0.09], 0.55, 3.2)
        } else if hp < bad {
            (if building { 5.0 } else { 6.0 }, [0.36, 0.35, 0.34], 0.4, 2.6)
        } else {
            (3.0, [0.72, 0.71, 0.69], 0.22, 1.8)
        };
        if self.rnd(0.0, 1.0) < dt * rate {
            let (s, l) = if building { (1.5, 2.6) } else { (1.0, 1.6) };
            let l = if hp < crit { l * 1.6 } else { l };
            let o = Vec3::new(self.rnd(-0.5, 0.5), 0.0, self.rnd(-0.5, 0.5)) * s;
            self.smoke(p + o, Vec3::new(self.rnd(-0.4, 0.4), 1.5, self.rnd(-0.4, 0.4)), l * self.rnd(0.8, 1.2), s * if hp < bad { 1.0 } else { 0.6 }, s * grow, col, a, 0.4, 0.8);
            if hp < crit {
                let v = Vec3::new(self.rnd(-0.3, 0.3), self.rnd(1.5, 3.5), self.rnd(-0.3, 0.3));
                let l = self.rnd(0.35, 0.65);
                self.fireball(p + o, v, l, s * 0.9, s * 0.35, 0.85);
            }
        }
    }

    /// A ship under way: foam rings off the stern and spray at the bow.
    /// `fwd` is the heading's unit vector, `len` the hull's half length.
    pub fn wake(&mut self, p: Vec3, fwd: Vec3, len: f32, speed: f32, dt: f32) {
        if speed <= 0.05 {
            return;
        }
        if self.rnd(0.0, 1.0) < dt * 16.0 * speed {
            let side = Vec3::new(fwd.z, 0.0, -fwd.x) * self.rnd(-0.3, 0.3) * len * 0.3;
            let at = p - fwd * len * 0.95 + side + Vec3::Y * 0.12;
            let l = self.rnd(1.8, 2.6);
            self.emit(Kind::Ring, at, -fwd * 0.6, l, len * 0.18, len * 0.75, [0.95, 0.98, 1.0], 0.55, 0.0, 0.5);
        }
        if self.rnd(0.0, 1.0) < dt * 10.0 * speed {
            let side = Vec3::new(fwd.z, 0.0, -fwd.x) * if self.rnd(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
            let at = p + fwd * len * 0.8 + Vec3::Y * 0.2;
            let v = side * self.rnd(1.0, 2.0) + Vec3::Y * self.rnd(0.5, 1.2);
            let l = self.rnd(0.5, 0.8);
            self.smoke(at, v, l, len * 0.1, len * 0.28, [0.95, 0.97, 1.0], 0.5, -1.0, 1.0);
        }
    }

    /// A ground unit crossing loose ground throws it up behind: powder
    /// snow, dry leaves, sand, soot or chaff. `r` is the unit's radius,
    /// `speed` 0-1, `cols` the loose stuff's colours.
    pub fn kick(&mut self, p: Vec3, fwd: Vec3, r: f32, speed: f32, cover: crate::weather::Cover, cols: &[[f32; 3]; 3], dt: f32) {
        use crate::weather::Cover;
        if speed <= 0.08 || cover == Cover::Bare {
            return;
        }
        let side = Vec3::new(fwd.z, 0.0, -fwd.x);
        let heavy = (r / 1.6).clamp(0.3, 1.6);
        let (rate, c, a, grow, life) = match cover {
            Cover::Snow => (18.0, cols[0], 0.7, 1.0, 1.0),
            Cover::Sand => (14.0, cols[0], 0.5, 1.7, 1.6),
            Cover::Ash => (10.0, cols[0], 0.4, 1.3, 1.3),
            Cover::Grass => (6.0, cols[0], 0.28, 1.2, 1.2),
            Cover::Leaves => (5.0, cols[2], 0.22, 1.0, 1.0),
            Cover::Bare => return,
        };
        if self.rnd(0.0, 1.0) < dt * rate * speed * heavy {
            let at = p - fwd * r * 0.8 + side * self.rnd(-0.6, 0.6) * r + Vec3::Y * 0.25;
            let v = -fwd * self.rnd(0.5, 2.0) * speed + side * self.rnd(-0.8, 0.8) + Vec3::Y * self.rnd(0.8, 2.2) * heavy;
            let l = self.rnd(0.7, 1.2) * life;
            self.emit(Kind::Lit, at, v, l, 0.5 * heavy, (1.6 + self.rnd(0.0, 0.8)) * heavy * grow, c, a, -1.2, 1.4);
        }
        if cover == Cover::Leaves && self.rnd(0.0, 1.0) < dt * 26.0 * speed * heavy {
            let at = p + fwd * self.rnd(-0.9, 0.6) * r + side * self.rnd(-0.8, 0.8) * r + Vec3::Y * 0.15;
            let out = side * if self.rnd(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
            let v = out * self.rnd(0.8, 3.2) - fwd * self.rnd(0.0, 1.5) + Vec3::Y * self.rnd(1.6, 4.2) * heavy.max(0.6);
            let c = cols[(self.rnd(0.0, 2.99)) as usize];
            let k = self.rnd(0.75, 1.2);
            let s = self.rnd(0.34, 0.5);
            let l = self.rnd(3.0, 6.0);
            self.emit(Kind::Leaf, at, v, l, s, s, [c[0] * k, c[1] * k, c[2] * k], 1.0, -6.5, 1.1);
        }
    }

    /// A shell or bullet hitting open water: a white plume.
    fn splash(&mut self, p: Vec3, size: f32) {
        let s = size.clamp(0.6, 4.0);
        for _ in 0..(3.0 + s * 2.0) as usize {
            let v = Vec3::new(self.rnd(-0.6, 0.6), self.rnd(3.0, 6.0) * s.sqrt(), self.rnd(-0.6, 0.6));
            let l = self.rnd(0.6, 1.0);
            self.smoke(p + Vec3::Y * 0.2, v, l, 0.3 * s, 0.9 * s, [0.92, 0.95, 0.98], 0.7, -6.0, 1.2);
        }
        self.emit(Kind::Ring, p + Vec3::Y * 0.12, Vec3::ZERO, 1.4, 0.4 * s, 2.4 * s, [0.95, 0.98, 1.0], 0.6, 0.0, 0.0);
    }

    /// A landed supply crate: flare smoke and a pulsing light column.
    pub fn crate_beam(&mut self, p: Vec3, dt: f32, time: f32) {
        if self.rnd(0.0, 1.0) < dt * 9.0 {
            let v = Vec3::new(self.rnd(-0.2, 0.2), self.rnd(1.6, 2.6), self.rnd(-0.2, 0.2));
            let s = self.rnd(2.0, 3.0);
            self.smoke(p + Vec3::new(0.9, 0.9, 0.9), v, s, 0.5, 3.0, [0.95, 0.74, 0.22], 0.55, -0.1, 0.4);
        }
        let a = 0.22 + 0.14 * (time * 4.0).sin();
        for k in 0..9 {
            let y = 1.0 + k as f32 * 1.8;
            let w = 0.6 - k as f32 * 0.03;
            self.emit(Kind::Glow, p + Vec3::Y * y, Vec3::ZERO, dt * 1.2, w * 1.6, w * 1.6, [1.0, 0.82, 0.25], a, 0.0, 0.0);
        }
    }
    /// Active protection shooting down a missile above a vehicle.
    pub fn intercept(&mut self, p: Vec3) {
        self.star(p, 0.9, 0.12, [1.0, 0.9, 0.6]);
        self.spark(p, 10, 8.0);
        self.smoke(p, Vec3::Y * 0.6, 1.2, 0.5, 1.6, [0.55, 0.53, 0.5], 0.45, 0.3, 0.8);
    }
    /// Point defense killed a round in flight: drop its shot, burst where it was.
    pub fn round_down(&mut self, round: u32) {
        let mut at = None;
        for s in self.shots.iter().filter(|s| s.round == round) {
            let k = (s.t / s.dur).min(1.0);
            let arc = (k * std::f32::consts::PI).sin() * (s.to - s.from).length() * s.arc;
            at = Some(s.from.lerp(s.to, k) + Vec3::Y * arc);
        }
        self.shots.retain(|s| s.round != round);
        if let Some(p) = at {
            self.star(p, 1.6, 0.14, [1.0, 0.85, 0.5]);
            self.spark(p, 16, 10.0);
            self.smoke(p, Vec3::Y * 0.4, 1.6, 0.8, 2.4, [0.5, 0.48, 0.45], 0.55, 0.2, 0.8);
        }
    }
    pub fn has_round(&self, round: u32) -> bool {
        self.shots.iter().any(|s| s.round == round)
    }
    /// A round landing that was not seen leaving.
    pub fn landed(&mut self, p: Vec3, kind: DamageKind, splash: f32) {
        self.impact(p, kind, splash, false);
    }
    /// A power's bomb or a saboteur's charge.
    pub fn blast(&mut self, p: Vec3, r: f32) {
        self.he(p, r.clamp(2.0, 9.0), 2);
    }
    /// Smoke screen around a vehicle.
    pub fn smoke_screen(&mut self, p: Vec3) {
        for _ in 0..26 {
            let o = Vec3::new(self.rnd(-4.0, 4.0), 0.0, self.rnd(-4.0, 4.0));
            let v = Vec3::new(self.rnd(-0.5, 0.5), self.rnd(0.2, 0.7), self.rnd(-0.5, 0.5));
            let l = self.rnd(5.0, 7.0);
            self.smoke(p + o + Vec3::Y * 0.8, v, l, 1.6, 4.5, [0.86, 0.86, 0.84], 0.75, 0.05, 0.6);
        }
    }
    /// Decoy flare from a jammer that spoofed a missile.
    pub fn flare(&mut self, p: Vec3) {
        self.star(p + Vec3::Y * 2.0, 1.2, 0.3, [1.6, 1.3, 0.8]);
        self.burst(p + Vec3::Y * 2.0, 8, 5.0, 0.9, 0.12, [1.6, 1.2, 0.6], 4.0, 1.5);
    }
    /// Yellow ring where a wreck was stripped.
    pub fn salvage(&mut self, p: Vec3) {
        self.emit(Kind::Ring, p + Vec3::Y * 0.25, Vec3::ZERO, 0.7, 0.8, 4.8, [1.0, 0.88, 0.4], 0.7, 0.0, 0.0);
    }
    /// A mine going off under a vehicle.
    pub fn mine(&mut self, p: Vec3, splash: f32) {
        self.he(p, splash.max(3.0), 1);
    }
    /// Dust where an engineer pulled up a field work.
    pub fn cleared(&mut self, p: Vec3) {
        for _ in 0..8 {
            let v = Vec3::new(self.rnd(-0.8, 0.8), self.rnd(0.6, 1.6), self.rnd(-0.8, 0.8));
            self.smoke(p + Vec3::Y * 0.4, v, self.rnd(1.0, 1.8), 0.6, 1.8, [0.62, 0.57, 0.48], 0.5, 0.2, 0.8);
        }
    }
    /// Dust kicked up by a dozer blade at work (call each frame).
    pub fn dozing(&mut self, p: Vec3, dt: f32) {
        if self.rnd(0.0, 1.0) < dt * 6.0 {
            let v = Vec3::new(self.rnd(-0.6, 0.6), self.rnd(0.4, 1.1), self.rnd(-0.6, 0.6));
            self.smoke(p + Vec3::Y * 0.3, v, self.rnd(0.7, 1.3), 0.5, 1.4, [0.6, 0.54, 0.44], 0.45, 0.2, 0.8);
        }
    }
    /// Rings when a crate is claimed.
    pub fn crate_open(&mut self, p: Vec3) {
        self.emit(Kind::Ring, p + Vec3::Y * 0.25, Vec3::ZERO, 0.9, 1.5, 5.0, [1.0, 0.82, 0.25], 0.9, 0.0, 0.0);
        self.emit(Kind::Ring, p + Vec3::Y * 0.25, Vec3::ZERO, 0.9, 2.7, 9.0, [1.0, 1.0, 1.0], 0.5, 0.0, 0.0);
        self.burst(p + Vec3::Y, 18, 7.0, 0.6, 0.08, [1.0, 0.85, 0.35], 6.0, 0.8);
    }
    /// Green plus sparks rising off a unit being healed or repaired.
    pub fn heal(&mut self, p: Vec3) {
        for _ in 0..4 {
            let o = Vec3::new(self.rnd(-0.6, 0.6), self.rnd(0.6, 1.4), self.rnd(-0.6, 0.6));
            let v = Vec3::new(0.0, self.rnd(1.2, 2.0), 0.0);
            self.emit(Kind::Glow, p + o, v, 0.7, 0.28, 0.08, [0.45, 1.7, 0.6], 0.9, 0.0, 0.6);
        }
        self.emit(Kind::Ring, p + Vec3::Y * 0.2, Vec3::ZERO, 0.6, 0.6, 2.2, [0.4, 1.0, 0.5], 0.5, 0.0, 0.0);
    }
    /// Blue crackle on a stunned, shocked or pinned unit.
    pub fn stun(&mut self, p: Vec3) {
        for _ in 0..6 {
            let v = Vec3::new(self.rnd(-1.5, 1.5), self.rnd(0.5, 2.0), self.rnd(-1.5, 1.5));
            self.emit(Kind::Glow, p + Vec3::Y * 1.0, v, 0.4, 0.22, 0.05, [0.6, 0.9, 1.8], 0.9, 0.0, 0.0);
        }
    }
    /// Gold sparkle on a promotion.
    pub fn promote(&mut self, p: Vec3) {
        self.emit(Kind::Ring, p + Vec3::Y * 0.25, Vec3::ZERO, 0.7, 0.8, 3.0, [1.0, 0.82, 0.25], 0.9, 0.0, 0.0);
        for _ in 0..10 {
            let v = Vec3::new(self.rnd(-0.6, 0.6), self.rnd(1.5, 3.0), self.rnd(-0.6, 0.6));
            self.emit(Kind::Glow, p + Vec3::Y * 1.0, v, 0.8, 0.35, 0.1, [1.8, 1.4, 0.4], 0.9, 0.0, 1.0);
        }
    }
    /// Dust and a cash flash when a building is sold.
    pub fn sold(&mut self, p: Vec3, size: f32) {
        for _ in 0..14 {
            let o = Vec3::new(self.rnd(-1.0, 1.0), 0.0, self.rnd(-1.0, 1.0)) * size;
            let v = Vec3::new(self.rnd(-0.6, 0.6), self.rnd(0.8, 1.8), self.rnd(-0.6, 0.6));
            self.smoke(p + o + Vec3::Y * 0.5, v, self.rnd(1.6, 2.6), size * 0.5, size * 1.3, [0.62, 0.58, 0.5], 0.5, 0.2, 0.8);
        }
        self.emit(Kind::Ring, p + Vec3::Y * 0.25, Vec3::ZERO, 0.8, size * 0.5, size * 2.2, [1.0, 0.82, 0.25], 0.7, 0.0, 0.0);
    }

    /// Advance everything by `dt`; `ground` gives the height of the surface under a point.
    pub fn update(&mut self, dt: f32, ground: impl Fn(Vec3) -> f32) {
        // Shots in flight: tracer streaks and trails, impacts on arrival.
        let mut landed = Vec::new();
        let mut trails = Vec::new();
        for s in &mut self.shots {
            s.t += dt;
            let k = (s.t / s.dur).min(1.0);
            let arc = (k * std::f32::consts::PI).sin() * (s.to - s.from).length() * s.arc;
            let at = s.from.lerp(s.to, k) + Vec3::Y * arc;
            trails.push((at, (s.to - s.from).normalize_or(Vec3::Z), s.kind, s.heavy, k, s.trail));
            s.trail += dt;
            if s.t >= s.dur {
                landed.push((s.to, s.kind, s.splash, s.air));
            }
        }
        self.shots.retain(|s| s.t < s.dur);
        for (at, d, kind, heavy, _k, trail) in trails {
            use DamageKind as D;
            match kind {
                D::Bullet | D::Autocannon | D::None => {
                    let (w, len, c) = if kind == D::Autocannon { (0.14, 3.0, [1.6, 1.0, 0.4]) } else if heavy { (0.1, 2.4, [1.4, 1.0, 0.5]) } else { (0.06, 1.6, [1.3, 1.05, 0.6]) };
                    self.emit(Kind::Streak, at, d * len * 30.0, 0.034, w, w, c, 1.0, 0.0, 0.0);
                }
                D::Cannon => self.emit(Kind::Streak, at, d * 3.0 * 30.0, 0.034, 0.16, 0.16, [1.6, 1.1, 0.6], 1.0, 0.0, 0.0),
                D::Missile | D::Rocket | D::Sam | D::Thermo | D::Arty | D::Bomb => {
                    self.glow(at, Vec3::ZERO, 0.06, 0.8, 0.5, [1.4, 0.9, 0.4], 1.0);
                    if trail > 0.0 {
                        let l = self.rnd(0.8, 1.6);
                        self.smoke(at - d * 0.5, Vec3::Y * 0.3, l, 0.4, 1.6, [0.8, 0.78, 0.74], 0.45, 0.1, 1.0);
                    }
                }
                _ => {}
            }
        }
        for (p, kind, splash, air) in landed {
            let gy = ground(p);
            let q = if air { p } else { Vec3::new(p.x, gy.max(p.y.min(gy + 2.0)), p.z) };
            // Open water (the renderer's ground never dips below the surface).
            if !air && gy <= 0.0 && q.y < 0.6 {
                self.splash(q, splash.max(if matches!(kind, DamageKind::Bullet | DamageKind::None) { 0.5 } else { 1.4 }));
                if matches!(kind, DamageKind::Bullet | DamageKind::None | DamageKind::Autocannon) {
                    continue;
                }
            }
            self.impact(q, kind, splash, air);
        }
        // Particles.
        for p in &mut self.parts {
            p.age += dt;
            if p.kind == Kind::Beam {
                continue;
            }
            p.v *= (1.0 - p.drag * dt).max(0.0);
            p.v.y += p.lift * dt;
            p.p += p.v * dt;
            if matches!(p.kind, Kind::Smoke | Kind::Glow | Kind::Lit | Kind::Leaf | Kind::Fire) {
                let gy = ground(p.p);
                let rest = if p.kind == Kind::Leaf { 0.05 } else { 0.1 };
                if p.p.y < gy + rest {
                    p.p.y = gy + rest;
                    p.v.y = p.v.y.abs() * 0.2;
                    if p.kind == Kind::Leaf {
                        // Leaves that come down stay down.
                        p.v = Vec3::ZERO;
                        p.lift = 0.0;
                    }
                }
            }
        }
        self.parts.retain(|p| p.age < p.life);
        // Wrecks smoulder, then fade out.
        let mut smoke = Vec::new();
        for w in &mut self.wrecks {
            w.age += dt;
            if w.ship {
                w.p.y -= dt * 0.12;
            }
            smoke.push((w.p, w.age));
        }
        for (p, age) in smoke {
            let rate = if age < 8.0 { 6.0 } else { 2.0 };
            if age < 25.0 && self.rnd(0.0, 1.0) < dt * rate {
                let l = self.rnd(2.0, 3.5);
                self.smoke(p + Vec3::Y * 0.8, Vec3::new(self.rnd(-0.3, 0.3), 1.6, self.rnd(-0.3, 0.3)), l, 0.8, 3.2, [0.16, 0.15, 0.14], 0.5, 0.3, 0.6);
                if age < 6.0 {
                    let v = Vec3::new(self.rnd(-0.3, 0.3), self.rnd(1.5, 3.5), self.rnd(-0.3, 0.3));
                    self.fireball(p + Vec3::Y * 0.6, v, 0.5, 0.9, 0.35, 0.85);
                }
            }
        }
        // Hulls stay; sunk ships go once under.
        self.wrecks.retain(|w| !w.ship || w.p.y > -4.0);
    }

    /// Wrecks on the field, for the renderer.
    pub fn wrecks(&self) -> &[Wreck] {
        &self.wrecks
    }

    /// Wrecks, to mark which lie on salvageable scrap or drop stripped ones.
    pub fn wrecks_mut(&mut self) -> &mut Vec<Wreck> {
        &mut self.wrecks
    }

    /// Active thermal shimmer plumes (burning wrecks and fresh blasts), as
    /// `(x, y, z, world_radius)` for screen-space heat distortion.
    pub fn heat_plumes(&self, vis: impl Fn(f32, f32) -> bool) -> Vec<[f32; 4]> {
        let mut out = Vec::with_capacity(16);
        for w in &self.wrecks {
            if out.len() >= 16 {
                break;
            }
            if w.age < 26.0 && vis(w.p.x, w.p.z) {
                let fade = (1.0 - ((w.age - 18.0) / 8.0).max(0.0)).clamp(0.0, 1.0);
                if fade > 0.05 {
                    out.push([w.p.x, w.p.y + 0.6, w.p.z, 2.6 * fade]);
                }
            }
        }
        for p in &self.parts {
            if out.len() >= 16 {
                break;
            }
            if p.kind == Kind::Disc && p.add && p.s1 >= 2.2 && vis(p.p.x, p.p.z) {
                let t = (p.age / p.life).clamp(0.0, 1.0);
                let s = (p.s0 + (p.s1 - p.s0) * t) * 0.65 * (1.0 - t * 0.5);
                if s > 0.8 {
                    out.push([p.p.x, p.p.y + 0.4, p.p.z, s.min(5.0)]);
                }
            }
        }
        out
    }

    /// Dynamic real-time PBR point lights from active explosions, muzzle flashes,
    /// burning wrecks, and bright tracers: `( [x, y, z, radius], [r, g, b, intensity] )`.
    pub fn lights(&self, vis: impl Fn(f32, f32) -> bool, time: f32) -> Vec<([f32; 4], [f32; 4])> {
        let mut out: Vec<([f32; 4], [f32; 4])> = Vec::with_capacity(32);
        let push_merge = |out: &mut Vec<([f32; 4], [f32; 4])>, pos: Vec3, rad: f32, col: [f32; 3], intensity: f32, max_n: usize| {
            if intensity < 0.08 {
                return;
            }
            // Merge nearby overlapping fireballs/flashes so one blast doesn't consume all light slots.
            for (lp, lc) in out.iter_mut() {
                let d2 = (lp[0] - pos.x).powi(2) + (lp[1] - pos.y).powi(2) + (lp[2] - pos.z).powi(2);
                if d2 < 9.0 {
                    lp[3] = lp[3].max(rad);
                    lc[0] = (lc[0] + col[0] * intensity * 0.35).min(20.0);
                    lc[1] = (lc[1] + col[1] * intensity * 0.35).min(11.0);
                    lc[2] = (lc[2] + col[2] * intensity * 0.35).min(5.0);
                    lc[3] = (lc[3] + intensity * 0.35).min(20.0);
                    return;
                }
            }
            if out.len() < max_n {
                out.push((
                    [pos.x, pos.y, pos.z, rad],
                    [col[0] * intensity, col[1] * intensity, col[2] * intensity, intensity],
                ));
            }
        };

        // 1. Burning vehicle wrecks: warm flickering amber firelight onto snow, roads & hulls.
        for (idx, w) in self.wrecks.iter().enumerate() {
            if w.age < 26.0 && vis(w.p.x, w.p.z) {
                let fade = (1.0 - ((w.age - 16.0) / 10.0).max(0.0)).clamp(0.0, 1.0);
                let flick = 0.82
                    + 0.18 * (time * 13.7 + idx as f32 * 2.3).sin()
                    + 0.10 * (time * 23.1 + idx as f32 * 5.1).cos();
                push_merge(
                    &mut out,
                    w.p + Vec3::Y * 1.4,
                    19.0 * (0.78 + 0.22 * fade),
                    [1.0, 0.34, 0.05],
                    10.5 * fade * flick,
                    32,
                );
            }
        }

        // 2. Active explosion cores, fireballs, muzzle flashes & bright tracers.
        for p in &self.parts {
            if !vis(p.p.x, p.p.z) {
                continue;
            }
            let t = (p.age / p.life).clamp(0.0, 1.0);
            let size = p.s0 + (p.s1 - p.s0) * t;
            match p.kind {
                Kind::Disc if p.add => {
                    let fade = (1.0 - t) * (1.0 - t);
                    push_merge(
                        &mut out,
                        p.p + Vec3::Y * 1.6,
                        (size * 4.2).clamp(16.0, 40.0),
                        [1.0, 0.38, 0.07],
                        16.5 * fade * p.a,
                        32,
                    );
                }
                Kind::Glow => {
                    let fade = (1.0 - t) * (1.0 - t);
                    if size >= 0.20 && fade * p.a > 0.05 {
                        let rad = (size * 5.8 + 10.5).clamp(13.0, 34.0);
                        let lum = p.c[0].max(p.c[1]).max(p.c[2]).max(0.1);
                        let col = [p.c[0] / lum, (p.c[1] / lum) * 0.68, (p.c[2] / lum) * 0.35];
                        let strength = (size * 4.6 + 4.2).min(14.5) * fade * p.a;
                        push_merge(&mut out, p.p + Vec3::Y * 1.0, rad, col, strength, 32);
                    }
                }
                Kind::Streak if p.add && size >= 0.08 => {
                    let fade = 1.0 - t;
                    if fade > 0.20 {
                        push_merge(
                            &mut out,
                            p.p + Vec3::Y * 0.5,
                            11.5,
                            [1.0, 0.48, 0.12],
                            5.2 * fade * p.a,
                            28,
                        );
                    }
                }
                _ => {}
            }
        }
        out
    }

    /// Sprites to draw; `vis` says whether a point is in sight.
    pub fn sprites(&self, vis: impl Fn(f32, f32) -> bool) -> Vec<Sprite> {
        let mut out = Vec::with_capacity(self.parts.len());
        for p in &self.parts {
            if !vis(p.p.x, p.p.z) {
                continue;
            }
            let t = (p.age / p.life).clamp(0.0, 1.0);
            let size = p.s0 + (p.s1 - p.s0) * t;
            // Scene-lit kinds are drawn like the weather.
            let seed = (p.life * 977.0).fract();
            if p.kind == Kind::Lit {
                let a = p.a * (t / 0.12).min(1.0) * (1.0 - t);
                out.push(crate::weather::puff(p.p, size, [p.c[0], p.c[1], p.c[2], a], seed * 9.0));
                continue;
            }
            if p.kind == Kind::Leaf {
                // It turns as it travels and lies still once it lands.
                let ph = seed * 20.0 + (p.p.x + p.p.z) * 1.7 + p.p.y * 4.0;
                let along = Vec3::new(ph.cos(), (ph * 1.7).sin() * if p.lift == 0.0 { 0.1 } else { 0.8 }, ph.sin());
                let a = p.a * (1.0 - ((t - 0.8) / 0.2).max(0.0));
                out.push(crate::weather::card(p.p, along, ph * 1.3, size, size * 0.6, [p.c[0], p.c[1], p.c[2], a]));
                continue;
            }
            if matches!(p.kind, Kind::Fire | Kind::Shock | Kind::Dome) {
                // The shader lights these; they burst out and then slow.
                let ease = 1.0 - (1.0 - t) * (1.0 - t);
                let size = p.s0 + (p.s1 - p.s0) * ease;
                let (a, kind) = match p.kind {
                    Kind::Fire => ((t / 0.05).min(1.0) * (1.0 - ((t - 0.5) / 0.5).max(0.0)), 10.0),
                    Kind::Shock => (1.0 - t * t, 11.0),
                    _ => (1.0 - t, 12.0),
                };
                let turn = seed * std::f32::consts::TAU + if p.kind == Kind::Fire { p.age * (seed - 0.5) * 1.6 } else { 0.0 };
                out.push(Sprite { pos: [p.p.x, p.p.y, p.p.z, size], col: [p.c[0], p.c[1], p.c[2], p.a * a], axis: [0.0, 0.0, 0.0, kind], side: [turn, t, 0.0, seed] });
                continue;
            }
            let (fade, kind) = match p.kind {
                Kind::Smoke => ((t / 0.12).min(1.0) * (1.0 - t), 0.0),
                Kind::Glow => ((1.0 - t) * (1.0 - t), 1.0),
                Kind::Streak => (1.0 - t, 2.0),
                Kind::Ring => ((1.0 - t) * (1.0 - t), 3.0),
                Kind::Beam => ((1.0 - t) * (1.0 - t), 2.0),
                Kind::Lit | Kind::Leaf | Kind::Fire | Kind::Shock | Kind::Dome => unreachable!(),
                Kind::Disc => (if p.add { 1.0 - t } else { (1.0 - ((t - 0.75) / 0.25).max(0.0)).min(1.0) }, if p.add { 4.0 } else { 5.0 }),
            };
            let a = p.a * fade;
            let col = if p.add { [p.c[0] * a, p.c[1] * a, p.c[2] * a, 0.0] } else { [p.c[0] * a, p.c[1] * a, p.c[2] * a, a] };
            let axis = if p.kind == Kind::Streak {
                let v = p.v * 0.03;
                let l = v.length().max(size * 2.0);
                let d = p.v.normalize_or(Vec3::Y) * l;
                [d.x, d.y, d.z, kind]
            } else if p.kind == Kind::Beam {
                [p.v.x, p.v.y, p.v.z, kind]
            } else {
                [0.0, 0.0, 0.0, kind]
            };
            // Per-particle rotation, normalised age and unique noise seed so
            // smoke plumes billow organically and blast scorch marks never repeat.
            let spin = if seed > 0.5 { 0.42 } else { -0.42 };
            let rot = seed * std::f32::consts::TAU + if p.kind == Kind::Smoke { p.age * spin } else { 0.0 };
            // Embers in a crater die down in the same time however long it lasts.
            let t = if p.kind == Kind::Disc && !p.add { (p.age / 180.0).min(1.0) } else { t };
            out.push(Sprite { pos: [p.p.x, p.p.y, p.p.z, size], col, axis, side: [rot, t, 0.0, seed] });
        }
        out
    }
}

/// Developer hooks: effects on their own, and what a fight's effects cost.
pub mod dev {
    use super::{Fx, Sprite};
    use crate::view3d::Camera;
    use faultline_core::DamageKind as D;
    use glam::Vec3;
    use std::sync::{Mutex, OnceLock};

    struct Cue {
        name: String,
        /// x, z, size, seconds in, heading in degrees.
        v: [f32; 5],
        done: bool,
    }

    /// FL_FX=<name>@<x>,<z>[,<size>[,<secs>[,<heading>]]];...: play those
    /// effects there, for filming with FL_STEP and FL_FILM.
    pub fn stage(fx: &mut Fx, dt: f32, ground: impl Fn(f32, f32) -> f32) {
        static ON: OnceLock<bool> = OnceLock::new();
        static CUES: Mutex<(Vec<Cue>, f32, u32)> = Mutex::new((Vec::new(), 0.0, 0));
        if !*ON.get_or_init(|| {
            let Ok(list) = std::env::var("FL_FX") else { return false };
            for s in list.split(';') {
                let (name, at) = s.split_once('@').unwrap_or((s, "0,0"));
                let mut v = [0.0, 0.0, 3.0, 0.0, 90.0];
                for (o, t) in v.iter_mut().zip(at.split(',')) {
                    *o = t.trim().parse().unwrap_or(*o);
                }
                CUES.lock().unwrap().0.push(Cue { name: name.trim().into(), v, done: false });
            }
            true
        }) {
            return;
        }
        let mut c = CUES.lock().unwrap();
        c.2 += 1;
        if c.2 <= 12 {
            return;
        }
        c.1 += dt;
        let now = c.1;
        for q in c.0.iter_mut().filter(|q| !q.done && q.v[3] <= now) {
            let [x, z, s, at, turn] = q.v;
            let p = Vec3::new(x, ground(x, z), z);
            let d = Vec3::new(turn.to_radians().sin(), 0.0, turn.to_radians().cos());
            let to = |k: f32| Vec3::new(x + d.x * k, ground(x + d.x * k, z + d.z * k), z + d.z * k);
            let mut shot = |k: f32, kind, splash, inf, h, th, air, fly, round| fx.fired(p, to(k), kind, splash, inf, h, th, air, fly, round);
            q.done = true;
            match q.name.as_str() {
                "gun" => shot(s.max(6.0), D::Cannon, 0.0, false, 1.9, 0.4, false, 0.0, 0),
                "arty" => shot(60.0, D::Arty, 5.0, false, 2.4, 0.0, false, 4.0, 90_001),
                "atgm" => shot(s.max(12.0), D::Missile, 0.0, false, 1.6, 0.8, false, 0.0, 0),
                "rocket" => shot(60.0, D::Rocket, 5.0, false, 2.6, 0.0, false, 3.2, 90_002),
                "sam" => shot(s.max(10.0), D::Sam, 0.0, false, 2.0, 9.0, true, 0.0, 0),
                "auto" => shot(s.max(10.0), D::Autocannon, 0.0, false, 1.7, 0.6, false, 0.0, 0),
                "mg" => shot(s.max(10.0), D::Bullet, 0.0, false, 1.7, 0.2, false, 0.0, 0),
                "rifle" => shot(s.max(8.0), D::Bullet, 0.0, true, 1.1, 0.2, false, 0.0, 0),
                "laser" => shot(s.max(10.0), D::Laser, 0.0, false, 2.2, 8.0, true, 0.0, 0),
                "hit" => fx.landed(p + Vec3::Y * 0.8, D::Cannon, 0.0),
                "he" => fx.landed(p, D::Arty, s),
                "emp" => fx.landed(p, D::Emp, s),
                "drone" => fx.landed(p, D::Kamikaze, s),
                "blast" => fx.blast(p, s),
                "tank" => fx.died(p, false, false, s, 0.6, None, false),
                "house" => fx.died(p, true, false, s, 0.0, None, false),
                "screen" => fx.smoke_screen(p),
                _ => {
                    // Things that go on: hurt vehicles and buildings.
                    q.done = now > at + 20.0;
                    match q.name.as_str() {
                        "hurt1" => fx.hurt(p + Vec3::Y * 1.6, 0.35, false, dt),
                        "hurt2" => fx.hurt(p + Vec3::Y * 1.6, 0.1, false, dt),
                        "burn" => fx.hurt(p + Vec3::Y * s, 0.15, true, dt),
                        _ => {}
                    }
                }
            }
        }
    }

    /// FL_FX_COST: every 20th frame, how many sprites are drawn and how many
    /// screens' worth of pixels they fill between them.
    pub fn cost(sprites: &[Sprite], cam: &Camera) {
        static ON: OnceLock<bool> = OnceLock::new();
        static N: Mutex<(u32, usize, f32, f32)> = Mutex::new((0, 0, 0.0, 0.0));
        if !*ON.get_or_init(|| std::env::var_os("FL_FX_COST").is_some()) {
            return;
        }
        let tall = (cam.view_proj.row(1).truncate()).length();
        let wide = (cam.view_proj.row(0).truncate()).length();
        let fill: f32 = sprites
            .iter()
            .map(|s| {
                let c = cam.view_proj * Vec3::new(s.pos[0], s.pos[1], s.pos[2]).extend(1.0);
                if c.w < 2.0 {
                    return 0.0;
                }
                let long = Vec3::new(s.axis[0], s.axis[1], s.axis[2]).length().max(s.pos[3]);
                let (w, h) = (s.pos[3] * 0.5 * wide / c.w, long * 0.5 * tall / c.w);
                let (x, y) = (c.x / c.w, c.y / c.w);
                let span = |a: f32, r: f32| ((a + r).min(1.0) - (a - r).max(-1.0)).max(0.0);
                span(x, w) * span(y, h) * 0.25
            })
            .sum();
        let mut n = N.lock().unwrap();
        n.0 += 1;
        n.1 += sprites.len();
        n.2 += fill;
        n.3 = n.3.max(fill);
        if n.0 == 20 {
            eprintln!("fx cost: {} sprites, {:.2} screens filled (worst {:.2})", n.1 / 20, n.2 / 20.0, n.3);
            *n = (0, 0, 0.0, 0.0);
        }
    }
}
