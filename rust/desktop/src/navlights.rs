//! Position lights on night maps: red to port, green to starboard, white on
//! the mast or blinking at the tail, and lit portholes on the bigger ships.
use crate::assets3d::Models;
use crate::fx::Fx;
use glam::{Mat4, Vec3};

const RED: [f32; 3] = [1.5, 0.07, 0.04];
const GREEN: [f32; 3] = [0.05, 1.1, 0.3];
const WHITE: [f32; 3] = [1.0, 0.95, 0.82];
const CABIN: [f32; 3] = [0.75, 0.46, 0.18];

/// Where one model carries them.
pub struct Nav {
    port: Vec3,
    starboard: Vec3,
    top: Vec3,
    tail: Vec3,
    cabins: Vec<Vec3>,
}

impl Nav {
    pub fn of(models: &Models, mi: usize, ship: bool, big: bool) -> Self {
        let mut tris: Vec<[Vec3; 3]> = Vec::new();
        for p in models.list[mi].parts.iter().filter(|p| !["rotor", "prop", "blade", "fan"].iter().any(|t| p.name.starts_with(t))) {
            let at = |i: u32| Vec3::from(models.vertices[(p.base + i as i32) as usize].pos) + p.pivot;
            tris.extend(models.indices[p.first as usize..(p.first + p.count) as usize].chunks_exact(3).map(|t| [at(t[0]), at(t[1]), at(t[2])]));
        }
        let most = |f: &dyn Fn(Vec3) -> f32| tris.iter().flatten().copied().max_by(|a, b| f(*a).total_cmp(&f(*b))).unwrap_or(Vec3::ZERO);
        let top = most(&|p| p.y);
        let (bow, tail) = (most(&|p| p.z), most(&|p| -p.z));
        let len = bow.z - tail.z;
        // Ships carry them beside the bridge, aircraft on the wing tips.
        let by_bridge = |p: Vec3| !ship || (p.z - top.z).abs() < len * 0.1 && p.y > top.y * 0.25 && p.y < top.y * 0.8;
        // Forward is +z, so starboard is -x.
        let port = most(&|p| if by_bridge(p) { p.x } else { -1.0 });
        let starboard = most(&|p| if by_bridge(p) { -p.x } else { -1.0 });
        let mut cabins = Vec::new();
        if big {
            for (y, n, from, to) in [(0.16, 7, -0.34, 0.24), (0.36, 4, -0.16, 0.1)] {
                for k in 0..n {
                    let z = (bow.z + tail.z) * 0.5 + len * (from + (to - from) * k as f32 / (n - 1) as f32);
                    let out = tris.iter().filter_map(|t| side_at(t, top.y * y, z)).fold(0.0, f32::max);
                    if out > 0.2 {
                        cabins.extend([Vec3::new(out + 0.05, top.y * y, z), Vec3::new(-out - 0.05, top.y * y, z)]);
                    }
                }
            }
        }
        Nav { port, starboard, top, tail, cabins }
    }

    pub fn ship(&self, fx: &mut Fx, base: &Mat4) {
        let at = |p: Vec3| base.transform_point3(p);
        fx.dot(at(self.port), RED, 0.5);
        fx.dot(at(self.starboard), GREEN, 0.5);
        fx.dot(at(self.top + Vec3::Y * 0.1), WHITE, 0.55);
        for c in &self.cabins {
            fx.dot(at(*c), CABIN, 0.24);
        }
    }

    /// `small` ones, drones, only blink.
    pub fn aircraft(&self, fx: &mut Fx, base: &Mat4, small: bool, id: u32, time: f32) {
        let at = |p: Vec3| base.transform_point3(p);
        if !small {
            fx.dot(at(self.port), RED, 0.42);
            fx.dot(at(self.starboard), GREEN, 0.42);
        }
        if (time * 0.8 + id as f32 * 0.37).fract() < 0.09 {
            fx.dot(at(self.tail), WHITE, 0.6);
        }
    }
}

/// How far out (+x) a line across the ship at this height and length meets it.
fn side_at(t: &[Vec3; 3], y: f32, z: f32) -> Option<f32> {
    let e = |a: Vec3, b: Vec3| (b.z - a.z) * (y - a.y) - (b.y - a.y) * (z - a.z);
    let (a, b, c) = (e(t[1], t[2]), e(t[2], t[0]), e(t[0], t[1]));
    let sum = a + b + c;
    if sum.abs() < 1e-6 || a / sum < 0.0 || b / sum < 0.0 || c / sum < 0.0 {
        return None;
    }
    Some((t[0].x * a + t[1].x * b + t[2].x * c) / sum)
}
