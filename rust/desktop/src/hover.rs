//! How a helicopter carries its weight on the screen. The simulation starts,
//! turns and stops it from one tick to the next; here it gathers way, leans
//! into it, and flares before it stops. Never more than a few metres from
//! where the simulation has it, and the simulation knows nothing of it.
use glam::Vec2;

#[derive(Default, Clone, Copy)]
pub struct Hover {
    at: Vec2,
    vel: Vec2,
    /// Smoothed acceleration over the ground.
    push: Vec2,
    /// Roll and pitch (nose down), and how fast they change.
    tilt: Vec2,
    rate: Vec2,
    /// Coming to a stop there.
    stop: Option<Vec2>,
    on: bool,
}

/// Furthest it may lag behind, metres.
const LAG: f32 = 5.5;

/// 0 for the smallest helicopter, 1 for a big transport, by its radius.
pub fn heft(r: f32) -> f32 {
    ((r - 1.6) / 1.5).clamp(0.0, 1.0)
}

fn mix(light: f32, heavy: f32, k: f32) -> f32 {
    light + (heavy - light) * k
}

impl Hover {
    pub fn land(&mut self) {
        *self = Self::default();
    }

    /// Where to draw it: `to` is where the simulation has it, moving at `vel`;
    /// `goal` where it is going to stop, if that is known.
    pub fn follow(&mut self, to: Vec2, vel: Vec2, goal: Option<Vec2>, heft: f32, dt: f32) -> Vec2 {
        if !self.on || (to - self.at).length() > 3.0 * LAG {
            *self = Self { at: to, vel, on: true, ..Self::default() };
        }
        let dt = dt.min(0.25);
        let (quick, most, brake) = (mix(3.8, 2.1, heft), mix(48.0, 17.0, heft), mix(20.0, 9.0, heft));
        // It takes the way off before it arrives, not on the spot.
        let slow = |d: f32| (2.0 * brake * d).sqrt();
        let still = vel.length() < 0.3;
        self.stop = match goal {
            _ if still => Some(to),
            Some(q) if self.stop.is_some_and(|s| (s - q).length() < 1.0) => Some(q),
            Some(q) => {
                let d = q - self.at;
                (self.vel.dot(d.normalize_or_zero()) >= slow(d.length())).then_some(q)
            }
            // Arrived: the order is gone a moment before the speed is.
            None => self.stop.filter(|s| (*s - to).length() < 3.0),
        };
        let n = (dt / 0.02).ceil().max(1.0);
        let h = dt / n;
        for i in 1..=n as u32 {
            let a = match self.stop {
                Some(q) => {
                    let (d, way) = (q - self.at, (q - self.at).normalize_or_zero());
                    let on = self.vel.dot(way);
                    // Run past the mark it drifts back gently.
                    (way * slow(d.length()).min(on.max(0.9 * d.length())) - self.vel) * if on < 0.0 { 2.0 * quick } else { 14.0 }
                }
                None => (vel - self.vel) * 2.0 * quick + (to - vel * (dt - h * i as f32) - self.at) * quick * quick,
            }
            .clamp_length_max(most);
            self.vel += a * h;
            self.at += self.vel * h;
            self.push += (a - self.push) * (h * 9.0).min(1.0);
        }
        self.at = to + (self.at - to).clamp_length_max(LAG);
        self.at
    }

    /// Bank and pitch, radians: the disc is tilted the way it is pushed. A
    /// small one is never quite still. `rise` is the climb in metres a second.
    pub fn lean(&mut self, rot: f32, rise: f32, top: f32, heft: f32, seed: f32, time: f32, dt: f32) -> (f32, f32) {
        let (nose, left) = (Vec2::new(rot.sin(), rot.cos()), Vec2::new(rot.cos(), -rot.sin()));
        let most = mix(48.0, 17.0, heft);
        let (ahead, aside) = (self.push.dot(nose) / most, self.push.dot(left) / most);
        // The flare shows more than the start.
        let ahead = if ahead < 0.0 { ahead * 1.7 } else { ahead };
        let way = (self.vel.dot(nose) / top.max(1.0)).clamp(-0.6, 1.1);
        let down = mix(0.15, 0.05, heft) * way + ahead * mix(0.5, 0.17, heft) - (rise * 0.03).clamp(-0.12, 0.12);
        let roll = -aside * mix(0.85, 0.3, heft) - self.vel.dot(left) / top.max(1.0) * 0.06;
        let nerves = mix(0.032, 0.004, heft.sqrt()) * (1.0 - 0.5 * way.abs());
        let wave = |a: f32, b: f32| (time * a + seed).sin() + 0.6 * (time * b + seed * 2.7).sin();
        let want = Vec2::new(
            (roll + wave(2.3, 5.1) * nerves).clamp(-mix(0.75, 0.3, heft), mix(0.75, 0.3, heft)),
            (down + wave(1.9, 4.3) * nerves * 0.7).clamp(-mix(0.42, 0.16, heft), mix(0.45, 0.2, heft)),
        );
        let (stiff, damp) = (mix(9.0, 3.4, heft), mix(0.62, 1.0, heft));
        let dt = dt.min(0.25);
        let n = (dt / 0.02).ceil().max(1.0);
        for _ in 0..n as u32 {
            let h = dt / n;
            self.rate += ((want - self.tilt) * stiff * stiff - self.rate * 2.0 * damp * stiff) * h;
            self.tilt += self.rate * h;
        }
        (self.tilt.x, self.tilt.y)
    }
}
