//! Aircraft the commander powers bring in: the line each one flies, how it
//! banks and climbs along it, what hangs under it until it lets go, and the
//! flame, vapour and soot it leaves behind. Drawn only; the simulation knows
//! nothing of them.
use crate::fx::Fx;
use crate::strikes::Body;
use glam::{Mat4, Vec3};
use std::f32::consts::TAU;

/// Something carried outside until `until`.
pub struct Load {
    pub model: &'static str,
    pub k: f32,
    /// In the aircraft's own model.
    pub at: Vec3,
    pub until: f32,
    /// Hidden in a bay until it goes.
    pub inside: bool,
}

pub struct Plane {
    pub id: u32,
    pub model: &'static str,
    pub k: f32,
    /// Height of the centreline in its model: it rolls about that.
    pub mid: f32,
    pub owner: usize,
    /// The viewer's own side sent it.
    pub own: bool,
    /// What it came for.
    pub home: Vec3,
    /// Where it is when, in match seconds.
    pub way: Vec<(f32, Vec3)>,
    /// Rolls flown for show: from, to, how far round.
    pub spins: Vec<(f32, f32, f32)>,
    /// Steepest bank, and how little it takes to get there.
    pub lean: f32,
    pub weight: f32,
    /// Facing for one that can hover (else it follows its nose).
    pub face: Option<Vec3>,
    pub burn: (f32, f32),
    /// When it throws out flares.
    pub flares: f32,
    /// Nozzles, wingtips and sooty engines in its model.
    pub jets: Vec<Vec3>,
    pub tips: Vec<Vec3>,
    pub soot: Vec<Vec3>,
    /// Bay doors or ramp: opens, closes.
    pub doors: (f32, f32),
    /// Where the fighters' add-on bay goes.
    pub bay: Option<Vec3>,
    pub load: Vec<Load>,
    /// A sling load, until then.
    pub sling: f32,
    last: Vec<Vec3>,
    run: f32,
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a).max(1e-3)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Along a smooth line through timed points.
pub fn along(way: &[(f32, Vec3)], t: f32) -> Vec3 {
    let n = way.len();
    if n < 2 {
        return way.first().map_or(Vec3::ZERO, |w| w.1);
    }
    let i = way.iter().rposition(|w| w.0 <= t).unwrap_or(0).min(n - 2);
    let slope = |i: usize| (way[i + 1].1 - way[i].1) / (way[i + 1].0 - way[i].0).max(1e-3);
    let tangent = |i: usize| {
        if i == 0 {
            slope(0)
        } else if i == n - 1 {
            slope(n - 2)
        } else {
            let (a, b) = (way[i].0 - way[i - 1].0, way[i + 1].0 - way[i].0);
            (slope(i - 1) * b + slope(i) * a) / (a + b).max(1e-3)
        }
    };
    let ((t0, p0), (t1, p1)) = (way[i], way[i + 1]);
    let h = (t1 - t0).max(1e-3);
    let u = (t - t0) / h;
    let (m0, m1) = (tangent(i) * h, tangent(i + 1) * h);
    if u < 0.0 {
        return p0 + m0 * u;
    }
    if u > 1.0 {
        return p1 + m1 * (u - 1.0);
    }
    let (u2, u3) = (u * u, u * u * u);
    p0 * (2.0 * u3 - 3.0 * u2 + 1.0) + m0 * (u3 - 2.0 * u2 + u) + p1 * (3.0 * u2 - 2.0 * u3) + m1 * (u3 - u2)
}

/// The frame a flight is laid out in: along the run, across it, and up.
#[derive(Clone, Copy)]
pub struct Run {
    pub t0: f32,
    pub here: Vec3,
    pub d: Vec3,
    /// Heights are drawn in for a camera close to the ground, and lifted
    /// over hills in the way.
    pub low: f32,
    pub lift: f32,
    /// Shifted this far towards the camera, which looks up at things in the
    /// air from the south: it keeps them over the place on screen.
    pub near: f32,
}

impl Run {
    pub fn side(&self) -> Vec3 {
        Vec3::new(-self.d.z, 0.0, self.d.x)
    }
    pub fn at(&self, a: f32, s: f32, h: f32) -> Vec3 {
        self.here + self.d * a + self.side() * s + Vec3::new(0.0, h * self.low + self.lift, self.near * self.low)
    }
    /// Points as (seconds after the call, along, across, up); `m` mirrors,
    /// `late` and `off` set a wingman back and aside.
    pub fn way(&self, pts: &[(f32, f32, f32, f32)], m: f32, late: f32, off: Vec3) -> Vec<(f32, Vec3)> {
        pts.iter().map(|&(t, a, s, h)| (self.t0 + t + late, self.at(a + off.x, s * m + off.y, h + off.z))).collect()
    }
    /// The same run from another bearing.
    pub fn turned(&self, a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self { d: self.d * c + self.side() * s, ..*self }
    }
    /// In from `far` metres out, `secs` circling at radius `r` and `v` m/s
    /// from `t_in` on, then away and up.
    pub fn orbit(&self, far: f32, t_in: f32, secs: f32, r: f32, v: f32, h: f32) -> Vec<(f32, Vec3)> {
        let mut out = vec![(self.t0, self.at(-far, -r - far * 0.12, h + far * 0.05)), (self.t0 + t_in * 0.55, self.at(-(far * 0.18 + v * t_in * 0.42), -r - 1.5, h + 1.0))];
        let n = (secs * v / r / 0.45).ceil().max(2.0) as usize;
        for i in 0..=n {
            let a = i as f32 * 0.45;
            out.push((self.t0 + t_in + a * r / v, self.at(a.sin() * r, -a.cos() * r, h)));
        }
        let (a, t) = (n as f32 * 0.45, self.t0 + t_in + n as f32 * 0.45 * r / v);
        let (e, f) = ((a.sin() * r, -a.cos() * r), (a.cos(), a.sin()));
        for (dt, go, up) in [(1.0, v * 1.15, 1.5), (2.2, v * 3.0, 6.0), (3.6, v * 5.8, 14.0), (5.0, v * 9.5, 24.0)] {
            out.push((t + dt, self.at(e.0 + f.0 * go, e.1 + f.1 * go, h + up)));
        }
        out
    }
}

impl Plane {
    /// An aircraft of a known type, with nowhere to go yet.
    pub fn new(model: &'static str, owner: usize, own: bool, home: Vec3) -> Self {
        let v = Vec3::new;
        let pair = |x: f32, y: f32, z: f32| vec![v(x, y, z), v(-x, y, z)];
        let mut p = Self {
            id: 0,
            model,
            k: 1.0,
            mid: 0.0,
            owner,
            own,
            home,
            way: Vec::new(),
            spins: Vec::new(),
            lean: 1.25,
            weight: 13.0,
            face: None,
            burn: (f32::MAX, f32::MAX),
            flares: f32::MAX,
            jets: Vec::new(),
            tips: Vec::new(),
            soot: Vec::new(),
            doors: (f32::MAX, f32::MAX),
            bay: None,
            load: Vec::new(),
            sling: f32::MIN,
            last: Vec::new(),
            run: 0.0,
        };
        match model {
            "u:c_raptor" => {
                (p.k, p.mid, p.jets, p.tips) = (1.25, 0.62, pair(0.54, 0.62, -4.1), pair(3.4, 0.55, -1.5));
                p.bay = Some(v(0.0, 0.3, 0.3));
            }
            "u:b_typhoon" => (p.k, p.mid, p.jets, p.tips) = (1.15, 0.9, pair(0.4, 0.75, -4.7), pair(4.6, 0.65, -3.6)),
            "pw:growler" => (p.jets, p.tips, p.lean) = (pair(0.42, 0.03, -5.3), pair(4.1, 0.25, -2.0), 0.85),
            "pw:b52" => {
                (p.lean, p.weight, p.tips) = (0.5, 26.0, pair(14.1, 1.4, -6.0));
                p.soot = [5.3, 9.3].iter().flat_map(|&x| pair(x, -0.1, 0.4 - (x - 5.3) * 0.75)).collect();
            }
            "pw:b21" => (p.lean, p.weight, p.tips) = (0.6, 24.0, pair(11.5, 0.1, -4.0)),
            "pw:c17" | "pw:a400m" | "pw:il76" => (p.lean, p.weight) = (0.5, 26.0),
            "u:c_reaper" => (p.k, p.mid, p.lean, p.weight) = (1.25, 0.6, 0.6, 18.0),
            "u:k_an2" => (p.k, p.mid, p.lean, p.weight) = (0.75, 1.6, 0.6, 18.0),
            "u:c_chinook" => (p.k, p.mid) = (1.15, 1.2),
            "pw:ewdrone" => (p.lean, p.weight) = (0.7, 14.0),
            _ => {}
        }
        p
    }

    pub fn spot(&self, t: f32) -> Vec3 {
        along(&self.way, t)
    }

    pub fn speed(&self, t: f32) -> Vec3 {
        (self.spot(t + 0.04) - self.spot(t - 0.04)) / 0.08
    }

    /// Pull on the aircraft, smoothed.
    fn pull(&self, t: f32) -> Vec3 {
        const H: f32 = 0.32;
        (self.spot(t + H) - self.spot(t) * 2.0 + self.spot(t - H)) / (H * H)
    }

    pub fn over(&self) -> f32 {
        self.way.last().map_or(f32::MIN, |w| w.0)
    }

    /// Where it is and how it lies in the air.
    pub fn base(&self, t: f32) -> Mat4 {
        let (at, a) = (self.spot(t), self.pull(t));
        let (f, up) = match self.face {
            Some(d) => {
                // Tilts the way it is pushed: nose up to stop, down to go.
                let up = (Vec3::Y * 22.0 + a).normalize_or(Vec3::Y);
                ((d - up * d.dot(up)).normalize_or(Vec3::Z), up)
            }
            None => {
                let v = self.speed(t);
                let f = v.normalize_or(Vec3::Z);
                let side = Vec3::Y.cross(f).normalize_or(Vec3::X);
                let up = f.cross(side);
                let g = (self.weight + a.dot(up)).max(self.weight * 0.35);
                let mut roll = a.dot(side).atan2(g).clamp(-self.lean, self.lean);
                for &(from, to, turn) in &self.spins {
                    roll += turn * ease(from, to, t);
                }
                let (s, c) = roll.sin_cos();
                let up = up * c + side * s;
                // Slow flight hangs a little on the wing.
                let aoa = 0.09 * (1.0 - v.length() / 70.0).clamp(0.0, 1.0);
                ((f + up * aoa).normalize(), up)
            }
        };
        let side = up.cross(f).normalize_or(Vec3::X);
        let up = f.cross(side);
        Mat4::from_cols(side.extend(0.0), up.extend(0.0), f.extend(0.0), at.extend(1.0)) * Mat4::from_scale(Vec3::splat(self.k)) * Mat4::from_translation(Vec3::NEG_Y * self.mid)
    }

    /// Let go of load `i` at `t`: where that is, and how fast it is going.
    pub fn release(&mut self, i: usize, t: f32) -> (Vec3, Vec3) {
        let at = match self.load.get_mut(i) {
            Some(l) => {
                l.until = t;
                l.at
            }
            None => Vec3::new(if i % 2 == 0 { 0.35 } else { -0.35 }, self.mid - 0.9, 0.0),
        };
        (self.base(t).transform_point3(at), self.speed(t))
    }

    /// The aircraft and all that hangs on it.
    pub fn draw(&self, now: f32, out: &mut Vec<Body>) {
        let base = self.base(now);
        let open = ease(self.doors.0, self.doors.0 + 0.45, now) * (1.0 - ease(self.doors.1, self.doors.1 + 0.5, now));
        out.push(Body { model: self.model.into(), base, owner: self.owner, pose: if now < self.sling { -1.0 } else { open } });
        if let (Some(at), true) = (self.bay, open > 0.01) {
            out.push(Body { model: "pw:bay".into(), base: base * Mat4::from_translation(at), owner: self.owner, pose: open });
        }
        for l in &self.load {
            if now < l.until && (!l.inside || open > 0.4) {
                out.push(Body { model: l.model.into(), base: base * Mat4::from_translation(l.at) * Mat4::from_scale(Vec3::splat(l.k / self.k)), owner: usize::MAX, pose: 0.0 });
            }
        }
    }

    /// Flame, vapour and soot for one frame; `tick` is how long that lasts on
    /// screen, `dt` in the match.
    pub fn dress(&mut self, fx: &mut Fx, now: f32, dt: f32, tick: f32) {
        let base = self.base(now);
        let f = base.z_axis.truncate().normalize_or(Vec3::Z);
        let hold = tick * 3.0;
        let lit = ease(self.burn.0, self.burn.0 + 0.25, now) * (1.0 - ease(self.burn.1, self.burn.1 + 0.4, now));
        for &j in &self.jets {
            let p = base.transform_point3(j);
            if lit > 0.02 {
                let len = self.k * fx.rnd(3.4, 4.6) * lit;
                fx.beam(p, p - f * len, 0.95 * self.k, hold, [2.0, 0.85, 0.28], 0.5 * lit);
                fx.beam(p, p - f * len * 0.62, 0.5 * self.k, hold, [1.7, 1.5, 1.7], 0.75 * lit);
                fx.glow(p - f * 0.3, Vec3::ZERO, hold, 1.5 * self.k, 1.3 * self.k, [1.9, 1.0, 0.5], 0.7 * lit);
                for i in 1..4 {
                    fx.glow(p - f * len * 0.17 * i as f32, Vec3::ZERO, hold, 0.42 * self.k, 0.4 * self.k, [1.6, 1.5, 1.9], 0.6 * lit);
                }
            } else {
                fx.glow(p, Vec3::ZERO, hold, 0.7 * self.k, 0.6 * self.k, [1.6, 0.7, 0.3], 0.45);
            }
        }
        if (self.flares..self.flares + 0.9).contains(&now) {
            for _ in 0..fx.often(dt * 13.0) {
                let v = self.speed(now) * 0.45 + Vec3::new(fx.rnd(-7.0, 7.0), fx.rnd(-13.0, -5.0), fx.rnd(-7.0, 7.0));
                let (p, l) = (base.transform_point3(Vec3::Y * self.mid) - f * self.k * 2.5, fx.rnd(0.9, 1.5));
                fx.emit(crate::fx::Kind::Glow, p, v, l, 1.1, 0.5, [2.4, 1.9, 1.3], 1.0, -5.0, 0.9);
                fx.smoke(p, v * 0.8, l * 1.3, 0.35, 1.6, [0.9, 0.9, 0.9], 0.4, -3.0, 1.1);
            }
        }
        // Wingtips draw lines in the air when it pulls.
        let pull = self.pull(now).length();
        let g = ease(14.0, 42.0, pull);
        let tips: Vec<Vec3> = self.tips.iter().map(|&t| base.transform_point3(t)).collect();
        if self.last.len() == tips.len() && dt > 0.0 {
            for (a, b) in self.last.iter().zip(&tips) {
                if g > 0.05 && a.distance(*b) < 40.0 {
                    fx.beam(*a, *b, 0.2, 0.75, [0.62, 0.66, 0.7], 0.3 * g);
                }
            }
            if g > 0.5 && self.jets.len() == 2 {
                // Cloud standing over the wing roots.
                for s in [0.3, 0.7] {
                    let q = tips[0].lerp(tips[1], s) + f * self.k * 0.8 + base.y_axis.truncate() * 0.35;
                    let l = fx.rnd(0.1, 0.2);
                    fx.smoke(q, f * 6.0, l, 1.0 * self.k, 1.9 * self.k, [0.95, 0.96, 0.98], 0.3 * g, 0.0, 0.0);
                }
            }
            let gone = self.last.first().map_or(0.0, |a| a.distance(tips[0]));
            self.run += gone;
            if self.run > 2.6 {
                self.run = 0.0;
                for &s in &self.soot {
                    let p = base.transform_point3(s) - f * 1.2;
                    let l = fx.rnd(1.0, 1.5);
                    fx.smoke(p, Vec3::ZERO, l, 0.7, 2.6, [0.24, 0.23, 0.22], 0.2, 0.0, 0.0);
                }
            }
        }
        self.last = tips;
    }
}

/// How the moving parts of these models lie: `pose` opens doors, ramps and
/// wings (0 to 1), shows a sling load (below 0) or folds a crate's canopy.
pub fn part(name: &str, pose: f32, time: f32) -> Option<Mat4> {
    let open = pose.clamp(0.0, 1.0);
    Some(match name {
        "rotor" => Mat4::from_rotation_y(time * 31.0),
        "rotor2" => Mat4::from_rotation_y(-time * 31.0),
        "prop" | "prop2" | "prop3" | "prop4" => Mat4::from_rotation_z(time * 42.0),
        "cargo" if pose >= 0.0 => Mat4::from_scale(Vec3::ZERO),
        "chute" if pose > 0.0 => Mat4::from_scale(Vec3::ZERO),
        "doorL" => Mat4::from_rotation_z(open * 1.65),
        "doorR" => Mat4::from_rotation_z(-open * 1.65),
        "ramp" => Mat4::from_rotation_x(-open * 0.62),
        // Folded back along the body until they swing out.
        "wingL" => Mat4::from_rotation_y((1.0 - open) * TAU * 0.24),
        "wingR" => Mat4::from_rotation_y((open - 1.0) * TAU * 0.24),
        n if n.starts_with("rot0") => Mat4::from_rotation_y(-time * 60.0),
        n if n.starts_with("rot1") => Mat4::from_rotation_y(time * 60.0),
        _ => return None,
    })
}
