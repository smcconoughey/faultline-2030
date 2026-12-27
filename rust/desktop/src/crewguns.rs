//! The crew's miniguns in the side windows of a helicopter: each turns to
//! whoever it fires at, and its rounds leave from where it points. The model
//! says how they stand at rest (`meta.crew`), parts `gunL` and `gunR`.
use crate::assets3d::Model;
use faultline_core::{DamageKind, EntityId, Game};
use glam::{Mat4, Vec3};
use std::collections::HashMap;
use std::f32::consts::PI;

struct Gun {
    /// Where it last fired, and when.
    aim: Option<(Vec3, f32)>,
    /// From the nose round to its own side, and down.
    yaw: f32,
    dip: f32,
    /// Where its barrels ended when it was last drawn.
    muzzle: Vec3,
}

/// A helicopter as it was last drawn and when, and its two guns if it has them.
struct Crew {
    guns: [Gun; 2],
    base: Mat4,
    speed: Vec3,
    seen: f32,
}

#[derive(Default)]
pub struct CrewGuns(HashMap<EntityId, Crew>);

impl CrewGuns {
    /// How fast this helicopter goes.
    pub fn speed(&self, id: EntityId) -> Vec3 {
        self.0.get(&id).map_or(Vec3::ZERO, |c| c.speed)
    }

    /// If the crew of `by` fired this shot: the barrels it came from.
    pub fn fired(&mut self, g: &Game, by: EntityId, kind: DamageKind, from: Vec3, at: Vec3, time: f32) -> Option<Vec3> {
        let d = g.entities.get(&by).and_then(crate::cat::def_of).filter(|d| kind == DamageKind::Bullet && d["crew"].is_object())?;
        if self.0.len() > 64 {
            self.0.retain(|id, _| g.entities.contains_key(id));
        }
        // Out of sight: roughly from where it flies.
        let Some(c) = self.0.get_mut(&by).filter(|c| time - c.seen < 0.5) else {
            return Some(from + Vec3::Y * crate::cat::n(d, "alt") as f32);
        };
        let gun = &mut c.guns[usize::from(c.base.inverse().transform_point3(at).x < 0.0)];
        gun.aim = Some((at, time));
        Some(gun.muzzle)
    }

    /// How the left and the right one are turned in this picture.
    pub fn turn(&mut self, id: EntityId, model: &Model, base: Mat4, time: f32, dt: f32) -> Option<[Mat4; 2]> {
        let num = |k: &str| model.meta["crew"][k].as_f64().map(|v| v as f32);
        let new = || Gun { aim: None, yaw: num("yaw").unwrap_or(0.0), dip: 0.0, muzzle: Vec3::ZERO };
        let c = self.0.entry(id).or_insert_with(|| Crew { guns: [new(), new()], base, speed: Vec3::ZERO, seen: time });
        if time > c.seen {
            c.speed = ((base.w_axis - c.base.w_axis).truncate() / (time - c.seen)).clamp_length_max(40.0);
        }
        (c.base, c.seen) = (base, time);
        // For a model without such guns.
        c.guns.iter_mut().for_each(|g| g.muzzle = base.w_axis.truncate());
        let (rest, out) = (num("yaw")?, num("out")?);
        let at = [model.part("gunL")?, model.part("gunR")?].map(|i| model.parts[i].pivot);
        let inv = base.inverse();
        Some([0, 1].map(|i| {
            let (gun, side) = (&mut c.guns[i], if i == 0 { 1.0 } else { -1.0 });
            let (yaw, dip) = gun.aim.filter(|a| time - a.1 < 1.0).map_or((rest, 0.0), |a| {
                let d = inv.transform_point3(a.0) - at[i];
                ((d.x * side).max(0.0).atan2(d.z).clamp(0.12, PI - 0.5), (-d.y).atan2(d.x.hypot(d.z)).clamp(-0.1, 1.2))
            });
            let k = 1.0 - (-dt * 14.0).exp();
            gun.yaw += (yaw - gun.yaw) * k;
            gun.dip += (dip - gun.dip) * k;
            let way = Mat4::from_rotation_y(side * gun.yaw) * Mat4::from_rotation_x(gun.dip);
            gun.muzzle = base.transform_point3(at[i] + way.transform_vector3(Vec3::Z * out));
            way * Mat4::from_rotation_y(-side * rest)
        }))
    }
}
