//! What lies on the water of a bay by night: yachts and cruisers at their
//! moorings, all swung the same way, and lit buoys farther out. Scenery only.
use crate::assets3d::World;
use crate::dressing::{hash, vnoise};
use crate::fx::Fx;
use crate::roadside::Prop;
use glam::Vec3;

/// The water's surface, and how high each kind carries its light.
const Y: f32 = 0.04;
const MODELS: [(&str, f32); 5] = [("env:yacht", 9.5), ("env:yacht_navy", 9.5), ("env:cruiser", 2.6), ("env:buoy_red", 2.6), ("env:buoy_green", 2.6)];

pub struct Mooring {
    at: Vec3,
    yaw: f32,
    kind: usize,
}

/// How much of the way round, in twelfths, there is land at `r` metres.
fn round(w: &World, x: f32, z: f32, r: f32) -> usize {
    (0..12).filter(|k| { let (s, c) = (*k as f32 * 0.5236).sin_cos(); w.above(x + c * r, z + s * r) > 0.3 }).count()
}

pub fn of(w: &World) -> Vec<Mooring> {
    let mut out: Vec<Mooring> = Vec::new();
    let half = w.half - 14.0;
    let clear = |x: f32, z: f32, r: f32, base: f32| {
        x.abs() < half && z.abs() < half
            && w.starts.iter().all(|s| (x - s.0).hypot(z - s.1) > base)
            && w.keepouts.iter().all(|k| (x - k.0).hypot(z - k.1) > k.2 + r)
            && w.decks.iter().all(|d| { let t = ((x - d.a.0) * d.dir.0 + (z - d.a.1) * d.dir.1).clamp(0.0, d.len); (x - d.a.0 - d.dir.0 * t).hypot(z - d.a.1 - d.dir.1 * t) > d.half + r })
    };
    let n = (w.half / 6.0) as i32;
    for iz in -n..n {
        for ix in -n..n {
            let (gx, gz) = (ix as f32 * 6.0, iz as f32 * 6.0);
            let r = |k: u32| hash(gx, gz, 1200 + k);
            let (x, z) = (gx + r(0) * 2.4, gz + r(1) * 2.4);
            // Off a shore where people live, in some coves and not in others.
            if w.above(x, z) > -0.4 || r(2) > 0.64 || vnoise(x / 38.0, z / 38.0, 1210) < 0.42 || crate::city::in_lane(x, z) || !clear(x, z, 13.0, 64.0) || round(w, x, z, 4.6) > 0 || round(w, x, z, 14.0) < 2 {
                continue;
            }
            if w.civ.iter().filter(|c| (c.x - x).hypot(c.z - z) < 60.0).count() < 3 || out.iter().any(|m| (m.at.x - x).hypot(m.at.z - z) < 6.6) {
                continue;
            }
            let kind = if r(3) < 0.45 { 0 } else if r(3) < 0.62 { 1 } else { 2 };
            out.push(Mooring { at: Vec3::new(x, Y + w.still(x, z), z), yaw: 2.2 + (r(4) - 0.5) * 0.5, kind });
        }
    }
    let n = (w.half / 16.0) as i32;
    for iz in -n..n {
        for ix in -n..n {
            let (gx, gz) = (ix as f32 * 16.0, iz as f32 * 16.0);
            let r = |k: u32| hash(gx, gz, 1220 + k);
            let (x, z) = (gx + r(0) * 8.0, gz + r(1) * 8.0);
            if w.above(x, z) > -0.8 || crate::city::in_lane(x, z) || !clear(x, z, 14.0, 56.0) || round(w, x, z, 18.0) > 0 || round(w, x, z, 30.0) < 2 || out.iter().any(|m| (m.at.x - x).hypot(m.at.z - z) < if m.kind > 2 { 62.0 } else { 10.0 }) {
                continue;
            }
            // Red to starboard coming in from the ocean, which lies west.
            out.push(Mooring { at: Vec3::new(x, Y + w.still(x, z), z), yaw: r(2) * 6.0, kind: if round(w, x, z - 14.0, 17.0) > round(w, x, z + 14.0, 17.0) { 4 } else { 3 } });
        }
    }
    out
}

pub fn props(list: &[Mooring]) -> Vec<Prop> {
    list.iter().map(|m| Prop { id: MODELS[m.kind].0.into(), at: m.at, scale: Vec3::ONE, yaw: m.yaw, tint: [1.0, 1.0, 1.0, 3.0], dust: [0.0; 4] }).collect()
}

/// What the yachts throw on the water round them, as lamps for `night.rs`.
pub fn glow(list: &[Mooring]) -> impl Iterator<Item = [f32; 4]> + '_ {
    list.iter().filter(|m| m.kind < 3).map(|m| [m.at.x, m.at.y + 3.16, m.at.z, 0.13])
}

/// Riding lights, a few lit cabins, and the buoys flashing in their own time.
pub fn lights(list: &[Mooring], fx: &mut Fx, time: f32) {
    for m in list {
        let p = m.at + Vec3::Y * MODELS[m.kind].1;
        let own = hash(m.at.x, m.at.z, 1230);
        match m.kind {
            3 | 4 => {
                let t = (time * 0.32 + own).fract();
                let on = (1.0 - (t - 0.07).abs() / 0.07).max(0.0);
                if on > 0.0 {
                    let c = if m.kind == 3 { [1.7, 0.1, 0.05] } else { [0.06, 1.3, 0.34] };
                    fx.dot(p, c.map(|v| v * on), 0.7);
                    fx.dot(p, c.map(|v| v * on * 0.12), 3.4);
                }
            }
            _ => {
                fx.dot(p, [1.0, 0.92, 0.74], 0.42);
                if own < 0.4 {
                    let (s, c) = m.yaw.sin_cos();
                    for side in [-0.72, 0.72] {
                        fx.dot(m.at + Vec3::new(c * side, 1.0, -s * side), [0.8, 0.48, 0.18], 0.34);
                    }
                }
            }
        }
    }
}
