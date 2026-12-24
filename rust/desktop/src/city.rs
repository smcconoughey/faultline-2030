//! San Francisco by night, still awake: the light on Alcatraz turning out
//! over the bay. Decoration only, like `life.rs`: nothing here reads into or
//! changes the match.
use crate::assets3d::World;
use crate::fx::{Fx, Sprite};
use glam::Vec3;

/// One turn of the light, seconds, and how far its beam can be seen.
const TURN: f32 = 10.0;
const BEAM: f32 = 104.0;

#[derive(Default)]
pub struct City {
    map: String,
    /// The lantern on Alcatraz, and the building it stands on.
    lantern: Option<(Vec3, usize)>,
}

impl City {
    pub fn begin(&mut self, id: &str, w: &World) {
        if self.map == id {
            return;
        }
        *self = City { map: id.to_owned(), lantern: None };
        if id != "sanfrancisco" {
            return;
        }
        // The tower stands at this corner of the cellhouse model.
        self.lantern = w.civ.iter().position(|c| c.model.contains(":cellhouse:")).map(|i| {
            let c = &w.civ[i];
            let (s, k) = c.rot.sin_cos();
            (Vec3::new(c.x + 10.2 * k - 0.6 * s, c.y + 12.6, c.z + 10.2 * s + 0.6 * k), i)
        });
    }

    /// The light on Alcatraz: a pale beam from the lamp down to the water, and
    /// a faint pool where it gets there. `stands` says whether a building of
    /// the map does.
    pub fn lighthouse(&self, w: &World, fx: &mut Fx, time: f32, eye: Vec3, stands: impl Fn(usize) -> bool) {
        let Some((p, _)) = self.lantern.filter(|l| stands(l.1)) else { return };
        let (s, c) = (time / TURN * std::f32::consts::TAU).sin_cos();
        let out = Vec3::new(s, 0.0, c);
        // Brighter for a moment as it swings past the viewer.
        let at = (eye - p).with_y(0.0).normalize_or_zero().dot(out).max(0.0).powi(24);
        fx.dot(p, [0.9, 0.78, 0.54].map(|v| v * (0.5 + 0.7 * at)), 0.8);
        let glow = |k: f32| [k, k * 0.92, k * 0.74, 0.0];
        fx.now.push(Sprite { pos: [p.x, p.y, p.z, 1.0], col: glow(0.034 + 0.02 * at), axis: [out.x * BEAM, -p.y, out.z * BEAM, 23.0], side: [24.0, 0.0, 0.0, 1.0] });
        // None on dry land, and it comes and goes softly along a shore.
        let q = p + out * BEAM * 0.84;
        let k = 0.026 * (-w.height(q.x, q.z) / 2.5).clamp(0.0, 1.0);
        if k > 0.0 {
            fx.now.push(Sprite { pos: [q.x, 0.3, q.z, 13.0], col: glow(k), axis: [out.x * 20.0, 0.0, out.z * 20.0, 22.0], side: [0.0, 0.0, 0.0, 1.5] });
        }
    }
}
