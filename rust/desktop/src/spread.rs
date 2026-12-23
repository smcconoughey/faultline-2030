//! Vehicles are drawn larger than the footprint the simulation keeps clear
//! for them, so a halted column would stand hull inside hull. Here each one
//! that is too close to its neighbours gets a small sideways step, for
//! drawing only.
use std::collections::HashMap;

pub struct Hull {
    pub x: f32,
    pub z: f32,
    pub r: f32,
}

/// How far to shift each hull so that none overlap by much. A hull moves at
/// most a length and a half, so it never strays from where it can be hit.
pub fn apart(hulls: &[Hull]) -> Vec<(f32, f32)> {
    let mut at: Vec<(f32, f32)> = hulls.iter().map(|h| (h.x, h.z)).collect();
    let cell = hulls.iter().fold(1.0f32, |m, h| m.max(h.r)) * 3.0;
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
                    let reach = (h.r + t.r) * 1.5;
                    if (h.x - t.x).powi(2) + (h.z - t.z).powi(2) < reach * reach {
                        pairs.push((k, o as usize));
                    }
                }
            }
        }
    }
    for _ in 0..6 {
        for &(a, b) in &pairs {
            let (dx, dz) = (at[a].0 - at[b].0, at[a].1 - at[b].1);
            let d = dx.hypot(dz);
            let gap = hulls[a].r + hulls[b].r - d;
            if gap <= 0.0 {
                continue;
            }
            // Two on the very same spot part along a direction of their own.
            let (ux, uz) = if d > 0.05 { (dx / d, dz / d) } else { ((a as f32 * 2.4).cos(), (a as f32 * 2.4).sin()) };
            // The bigger one gives way less.
            let share = hulls[b].r / (hulls[a].r + hulls[b].r);
            let push = gap * 0.6;
            at[a].0 += ux * push * share;
            at[a].1 += uz * push * share;
            at[b].0 -= ux * push * (1.0 - share);
            at[b].1 -= uz * push * (1.0 - share);
        }
        for (p, h) in at.iter_mut().zip(hulls) {
            let (dx, dz) = (p.0 - h.x, p.1 - h.z);
            let (d, most) = (dx.hypot(dz), h.r * 1.5);
            if d > most {
                *p = (h.x + dx / d * most, h.z + dz / d * most);
            }
        }
    }
    at.iter().zip(hulls).map(|(p, h)| (p.0 - h.x, p.1 - h.z)).collect()
}
