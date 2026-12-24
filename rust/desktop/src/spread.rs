//! Vehicles are drawn larger than the footprint the simulation keeps clear
//! for them, so a halted column would stand hull inside hull. Here each one
//! that is too close to its neighbours gets a small step aside, for
//! drawing only.
use std::collections::HashMap;

/// A hull seen from above: a bar with round ends, `half` long to each side
/// of its middle along (`ux`, `uz`), `r` wide. Round things have no `half`.
pub struct Hull {
    pub x: f32,
    pub z: f32,
    pub r: f32,
    pub half: f32,
    pub ux: f32,
    pub uz: f32,
}

impl Hull {
    fn reach(&self) -> f32 {
        self.r + self.half
    }
    /// Closest point of the middle line, standing at `at`, to `p`.
    fn near(&self, at: (f32, f32), p: (f32, f32)) -> (f32, f32) {
        let t = ((p.0 - at.0) * self.ux + (p.1 - at.1) * self.uz).clamp(-self.half, self.half);
        (at.0 + self.ux * t, at.1 + self.uz * t)
    }
}

/// How far to shift each hull so that none overlap by much. A hull moves at
/// most its own length, so it never strays from where it can be hit.
pub fn apart(hulls: &[Hull]) -> Vec<(f32, f32)> {
    let mut at: Vec<(f32, f32)> = hulls.iter().map(|h| (h.x, h.z)).collect();
    let cell = hulls.iter().fold(1.0f32, |m, h| m.max(h.reach())) * 3.0;
    let key = |x: f32, z: f32| ((x / cell).floor() as i32, (z / cell).floor() as i32);
    let mut grid: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
    for (k, h) in hulls.iter().enumerate() {
        grid.entry(key(h.x, h.z)).or_default().push(k as u32);
    }
    let mut pairs = Vec::new();
    for (k, h) in hulls.iter().enumerate() {
        let (cx, cz) = key(h.x, h.z);
        for dx in -1..=1 {
            for dz in -1..=1 {
                for &o in grid.get(&(cx + dx, cz + dz)).into_iter().flatten().filter(|&&o| o as usize > k) {
                    let t = &hulls[o as usize];
                    let reach = (h.reach() + t.reach()) * 1.5;
                    if (h.x - t.x).powi(2) + (h.z - t.z).powi(2) < reach * reach {
                        pairs.push((k, o as usize));
                    }
                }
            }
        }
    }
    for _ in 0..8 {
        for &(a, b) in &pairs {
            let (ha, hb) = (&hulls[a], &hulls[b]);
            // Closest points of the two middle lines, found by turns.
            let mut p = ha.near(at[a], at[b]);
            let mut q = hb.near(at[b], p);
            for _ in 0..3 {
                p = ha.near(at[a], q);
                q = hb.near(at[b], p);
            }
            let (mut dx, mut dz) = (p.0 - q.0, p.1 - q.1);
            let mut d = dx.hypot(dz);
            let gap = ha.r + hb.r - d;
            if gap <= 0.0 {
                continue;
            }
            if d < 0.3 {
                // Crossed: part middle from middle, or along a direction of
                // their own when both stand on the very same spot.
                (dx, dz) = (at[a].0 - at[b].0, at[a].1 - at[b].1);
                d = dx.hypot(dz);
            }
            let (ux, uz) = if d > 0.05 { (dx / d, dz / d) } else { ((a as f32 * 2.4).cos(), (a as f32 * 2.4).sin()) };
            // The bigger one gives way less.
            let share = hb.reach() / (ha.reach() + hb.reach());
            let push = gap * 0.6;
            at[a].0 += ux * push * share;
            at[a].1 += uz * push * share;
            at[b].0 -= ux * push * (1.0 - share);
            at[b].1 -= uz * push * (1.0 - share);
        }
        for (p, h) in at.iter_mut().zip(hulls) {
            let (dx, dz) = (p.0 - h.x, p.1 - h.z);
            let (d, most) = (dx.hypot(dz), (h.reach() * 1.1).min(4.5));
            if d > most {
                *p = (h.x + dx / d * most, h.z + dz / d * most);
            }
        }
    }
    at.iter().zip(hulls).map(|(p, h)| (p.0 - h.x, p.1 - h.z)).collect()
}
