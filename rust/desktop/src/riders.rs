//! Soldiers seen from outside while they ride: on a Little Bird's benches,
//! in the open doors of a Black Hawk. The model says where the seats are
//! (`meta.seats`: right front, left front, right back, left back), the
//! simulation who is aboard and who of them shoots.
use crate::assets3d::{Model, Models};
use crate::gait::{rig, sit, Pose, Seated};
use faultline_core::{Entity, EntityId, Game, Order};
use glam::{Mat4, Vec3};
use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

#[derive(Default)]
struct Rider {
    /// Last thing it fired at, and when.
    aim: Option<(EntityId, f32)>,
    twist: f32,
    dip: f32,
    raise: f32,
    /// Where its weapon ended when it was last drawn, and when that was.
    muzzle: Vec3,
    seen: f32,
}

#[derive(Default)]
pub struct Riders(HashMap<EntityId, Rider>);

/// One of them, ready to draw.
pub struct Seat {
    pub id: EntityId,
    pub model: usize,
    pub base: Mat4,
    pub pose: Pose,
}

/// Who sits where: those who shoot on the side they shoot from, the others,
/// where there is a bench for them, wherever it is free.
fn seated(g: &Game, craft: &Entity, seats: usize, bench: bool) -> Vec<(usize, EntityId)> {
    let mut free: Vec<usize> = (0..seats).collect();
    let mut out = Vec::new();
    let mut take = |id: EntityId, side: Option<usize>| {
        if let Some(i) = free.iter().position(|s| side.is_none_or(|k| s % 2 == k)) {
            out.push((free.remove(i), id));
        }
    };
    let aboard: Vec<&Entity> = g.occupants(craft).iter().filter_map(|id| g.entities.get(id)).collect();
    for u in aboard.iter().filter(|u| u.tac.door > 0) {
        take(u.id, Some(usize::from(u.tac.door == 1)));
    }
    for u in aboard.iter().filter(|u| bench && u.tac.door == 0) {
        take(u.id, None);
    }
    out
}

impl Riders {
    /// Someone aboard something has fired.
    pub fn fired(&mut self, by: EntityId, target: EntityId, time: f32) {
        if let Some(r) = self.0.get_mut(&by) {
            r.aim = Some((target, time));
        }
    }

    /// Where the shots of a rider come from, if it was drawn just now.
    pub fn muzzle(&self, id: EntityId, time: f32) -> Option<Vec3> {
        self.0.get(&id).filter(|r| time - r.seen < 0.5).map(|r| r.muzzle)
    }

    pub fn forget(&mut self, time: f32) {
        self.0.retain(|_, r| time - r.seen < 3.0);
    }

    /// Everyone to be seen on `craft`, drawn at `base` and moving at `speed`
    /// (0..1). `spot` says where a target is.
    #[allow(clippy::too_many_arguments)]
    pub fn aboard(&mut self, g: &Game, models: &Models, craft: &Entity, model: &Model, base: Mat4, speed: f32, time: f32, dt: f32, spot: impl Fn(EntityId) -> Option<Vec3>) -> Vec<Seat> {
        let Some(seats) = model.meta["seats"].as_array() else { return Vec::new() };
        let size = model.meta["man"].as_f64().unwrap_or(1.0) as f32;
        let mut out = Vec::new();
        for (k, id) in seated(g, craft, seats.len(), model.part("bench").is_some()) {
            let Some(mi) = g.entities.get(&id).and_then(|u| u.catalog_id.as_deref()).and_then(|c| models.get(&format!("u:{c}"))) else { continue };
            let Some(r) = rig(mi) else { continue };
            // The right-hand side looks along -x.
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let at = base * Mat4::from_translation(crate::world::point(&seats[k])) * Mat4::from_rotation_y(side * FRAC_PI_2) * Mat4::from_scale(Vec3::splat(size));
            let me = self.0.entry(id).or_default();
            // The weapon comes up as soon as he has picked someone, not with the first shot.
            let at_whom = match g.entities.get(&id).map(|u| &u.order) {
                Some(Order::Attack { target }) => Some(*target),
                _ => me.aim.filter(|a| time - a.1 < 2.4).map(|a| a.0),
            };
            let target = at_whom.and_then(&spot);
            if let Some(t) = target {
                let d = at.inverse().transform_point3(t) - Vec3::Y * 0.5;
                let k = (dt * 8.0).min(1.0);
                me.twist += (d.x.atan2(d.z).clamp(-1.35, 1.35) - me.twist) * k;
                me.dip += ((-d.y).atan2(d.x.hypot(d.z)).clamp(-0.5, 0.95) - me.dip) * k;
            } else {
                me.twist *= 1.0 - (dt * 3.0).min(1.0);
            }
            me.raise += (f32::from(u8::from(target.is_some())) - me.raise) * (dt * 9.0).min(1.0);
            let posed = |raise| sit(r, &Seated { id, twist: me.twist, dip: me.dip, raise, fired: me.aim.map_or(1e3, |a| time - a.1), wind: side * 0.12 * speed }, time);
            let pose = posed(me.raise);
            // A quick first shot still leaves from the shoulder, not from the lap.
            me.muzzle = at.transform_point3(if me.raise > 0.9 { pose.muzzle } else { posed(1.0).muzzle });
            me.seen = time;
            out.push(Seat { id, model: mi, base: at, pose });
        }
        out
    }
}
