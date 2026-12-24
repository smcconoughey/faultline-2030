//! San Francisco by night, still awake: the light on Alcatraz turning out
//! over the bay. Decoration only, like `life.rs`: nothing here reads into or
//! changes the match.
use crate::assets3d::World;
use crate::fx::{Fx, Sprite};
use glam::Vec3;

/// A dynamic light, as `view3d::Frame` takes them.
type Lamp = ([f32; 4], [f32; 4]);

/// One turn of the light, seconds, and how far its beam can be seen.
const TURN: f32 = 10.0;
const BEAM: f32 = 118.0;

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

    /// The light on Alcatraz: a pale beam, the lamp itself, and what it
    /// throws on the water. `stands` says whether a building of the map does.
    pub fn lighthouse(&self, fx: &mut Fx, time: f32, eye: Vec3, stands: impl Fn(usize) -> bool) -> Option<Lamp> {
        let (p, _) = self.lantern.filter(|l| stands(l.1))?;
        let (s, c) = (time / TURN * std::f32::consts::TAU).sin_cos();
        let way = Vec3::new(s, -0.05, c);
        // Brighter for a moment as it swings past the viewer.
        let at = (eye - p).with_y(0.0).normalize_or_zero().dot(way).max(0.0).powi(24);
        fx.dot(p, [0.9, 0.78, 0.54].map(|v| v * (0.5 + 0.7 * at)), 0.8);
        let k = 0.062 + 0.03 * at;
        fx.now.push(Sprite { pos: [p.x, p.y, p.z, 0.7], col: [k, k * 0.92, k * 0.74, 0.0], axis: [way.x * BEAM, way.y * BEAM, way.z * BEAM, 23.0], side: [15.0, 0.0, 0.0, 1.0] });
        let q = p + way * BEAM * 0.56;
        Some(([q.x, 6.5, q.z, 27.0], [1.5, 1.36, 1.05, 1.5]))
    }
}
