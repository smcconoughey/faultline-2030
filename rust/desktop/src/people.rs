//! Civilian figures (`faultline_core::Person`). The twelve looks are modelled
//! in `src/units/people.js` and exported with the rest as `civ:person0`
//! onwards. Converted agents and soldiers in disguise use the same figures,
//! so an enemy can't tell them from the crowd. Each has `legL` / `legR`
//! parts that swing like the soldiers' legs.
use glam::{Mat4, Vec3};

use crate::assets3d::Models;

pub const LOOKS: u8 = 12;

/// Model id of look `k` (0..[`LOOKS`]).
pub fn model_id(k: u8) -> String {
    format!("civ:person{}", k % LOOKS)
}

/// Every look has to be in the exported pack.
pub fn add_models(out: &mut Models) {
    for k in 0..LOOKS {
        debug_assert!(out.by_id.contains_key(&model_id(k)), "no model for civilian look {k}");
    }
}

/// Where a figure stands and faces: (translation, yaw).
pub fn place(x: f32, y: f32, z: f32, yaw: f32, scale: f32) -> Mat4 {
    Mat4::from_translation(Vec3::new(x, y, z))
        * Mat4::from_rotation_y(yaw)
        * Mat4::from_scale(Vec3::splat(scale))
}
