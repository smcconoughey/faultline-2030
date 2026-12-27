//! Buildings that show what they are at. A works with something on the line
//! runs up its door on a lit floor, throws sparks and steams from the roof; an
//! airfield does the same in its hangar, and a barracks lights the ground it
//! drills on. At rest they are shut and dark. Nothing here answers to a
//! building being shot at.
use crate::crew::{House, Role};
use crate::fx::Fx;
use crate::near::{Glow, Scene as Night, LAMP};
use glam::{Mat4, Vec3};
use std::collections::HashMap;

#[derive(Default)]
pub struct Works {
    /// How far each is under way, 0..1.
    open: HashMap<u32, f32>,
}

/// The mouths of the hangars of each nation's airfield, in the order of `NATIONS`.
const HANGAR: [[f32; 2]; 6] = [[5.0, -13.0], [-8.5, -5.4], [-8.9, -5.5], [1.2, -14.0], [0.5, -11.0], [0.0, 0.0]];

fn ease(k: f32) -> f32 {
    k * k * (3.0 - 2.0 * k)
}

impl Works {
    /// The door goes up in two seconds and down in three.
    pub fn tend(&mut self, id: u32, busy: bool, dt: f32) -> f32 {
        let v = self.open.entry(id).or_insert(f32::from(u8::from(busy)));
        *v = (*v + if busy { dt / 2.2 } else { -dt / 3.0 }).clamp(0.0, 1.0);
        *v
    }

    /// Where a part of a works is with its door this far open.
    pub fn part(name: &str, open: f32) -> Option<Mat4> {
        let k = ease(open);
        Some(match name {
            // What is to be seen through it is there only while it is open.
            "lit" => if open > 0.0 { return None } else { Mat4::from_scale(Vec3::ZERO) },
            "gate" => Mat4::from_scale(Vec3::new(1.0, 1.0 - 0.88 * k, 1.0)),
            "foldL" | "foldR" => Mat4::from_scale(Vec3::new(1.0 - 0.8 * k, 1.0, 1.0 + 1.2 * k)),
            "slideL" => Mat4::from_translation(Vec3::X * -0.86 * k),
            "slideR" => Mat4::from_translation(Vec3::X * 0.86 * k),
            _ => return None,
        })
    }

    /// Light, sparks and steam of one that is at work.
    pub fn glow(h: &House, vents: &serde_json::Value, base: &Mat4, open: f32, dark: bool, time: f32, fx: &mut Fx, night: &mut Night) {
        if open <= 0.02 {
            return;
        }
        let at = |x: f32, y: f32, z: f32| base.transform_point3(Vec3::new(x, y, z));
        let id = u64::from(h.id);
        match h.role {
            Role::Factory => {
                let Some([x, y, z, wide, high]) = h.door else { return };
                for (k, q) in vents.as_array().into_iter().flatten().enumerate() {
                    let f = |i: usize| q[i].as_f64().unwrap_or(0.0) as f32;
                    fx.chimney(at(f(0), f(1), f(2)), 0.75, 3.4, 0.66, 0.34 * open, (h.id as f32 * 0.37 + k as f32 * 0.43).fract());
                }
                let t = time + h.id as f32 * 1.9;
                // Now at one end of the hull, now at the other.
                let side = if (t / 7.8).floor() as i32 % 2 == 0 { -0.3 } else { 0.32 };
                let arc = crate::scaffold::arc(at(x + side * wide, y + 0.95, z), t, &mut fx.now) * open;
                if (time * 1.15 + h.id as f32 * 0.23).fract() < 0.34 {
                    fx.dot(at(x, y + high + 0.42, z + 0.12), [0.95 * open, 0.44 * open, 0.06 * open], 0.5);
                }
                if dark {
                    let p = at(x, 1.7, z + 1.3);
                    night.glows.push(Glow { key: 1 << 47 | id, p: Vec3::new(p.x, 1.9, p.z), way: Vec3::ZERO, hue: 0.3, k: 1.9 * ease(open), r: 8.5 });
                    if arc > 0.0 {
                        let p = at(x + side * wide, 1.0, z + 0.5);
                        night.glows.push(Glow { key: 1 << 48 | id, p: Vec3::new(p.x, 1.0, p.z), way: Vec3::ZERO, hue: 1.0, k: 1.3 * arc, r: 6.0 });
                    }
                }
            }
            Role::Airfield => {
                let [x, z] = HANGAR[h.built];
                let t = time + h.id as f32 * 1.9;
                let side = if (t / 7.8).floor() as i32 % 2 == 0 { -1.3 } else { 1.1 };
                let arc = crate::scaffold::arc(at(x + side, 1.15, z), t, &mut fx.now) * open;
                if (time * 1.15 + h.id as f32 * 0.23).fract() < 0.34 {
                    fx.dot(at(x, 4.3, z + 0.1), [0.95 * open, 0.44 * open, 0.06 * open], 0.55);
                }
                if dark {
                    let p = at(x, 0.0, z + 1.6);
                    night.glows.push(Glow { key: 1 << 47 | id, p: Vec3::new(p.x, 2.2, p.z), way: Vec3::ZERO, hue: 0.35, k: 1.7 * ease(open) + 0.5 * arc, r: 10.0 });
                }
            }
            Role::Barracks if dark => {
                let p = h.drill();
                night.glows.push(Glow { key: 1 << 47 | id, p: Vec3::new(p.x, 3.4, p.y), way: Vec3::ZERO, hue: LAMP, k: 1.3 * ease(open), r: 7.5 });
            }
            _ => {}
        }
    }
}
