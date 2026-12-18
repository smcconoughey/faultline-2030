//! Civilian figures (`faultline_core::Person`), built here in code. Six
//! looks: everyday clothes, a robe, a headscarf. Converted agents and
//! soldiers in disguise use the same figures, so an enemy can't tell them
//! from the crowd. Each figure has `legL` / `legR` parts that swing like
//! the soldiers' legs.
use glam::{Mat4, Vec3};
use serde_json::Value;

use crate::assets3d::{Model, ModelVertex, Models, Part};

/// Model id of look `k` (0..[`LOOKS`]).
pub fn model_id(k: u8) -> String {
    format!("civ:person{}", k % LOOKS)
}

pub const LOOKS: u8 = 6;

/// (shirt, trousers, skin, hair or headwear, robe to the knee, scarf)
const PALETTE: [(u32, u32, u32, u32, bool, bool); 6] = [
    (0xd8d4c8, 0x2c2c30, 0xc8946c, 0x2a1e16, false, false),
    (0x3a5f8a, 0x34425a, 0x8d5a3a, 0x18120e, false, false),
    (0xc9b994, 0xc9b994, 0xa06e48, 0xe8e4da, true, false),
    (0x9a3a30, 0x55575a, 0xe0b08a, 0x5a3a22, false, false),
    (0x4f5a3a, 0x8a7a58, 0x7a4c30, 0x2a2a2a, false, false),
    (0x2a2a34, 0x2a2a34, 0xb07850, 0x3a2f4a, true, true),
];

#[derive(Default)]
struct Mesh {
    v: Vec<ModelVertex>,
    i: Vec<u32>,
}

impl Mesh {
    fn vert(&mut self, p: Vec3, n: Vec3, col: u32) -> u32 {
        let n = n.normalize_or_zero();
        let q = |x: f32| (x * 127.0).round().clamp(-127.0, 127.0) as i8;
        self.v.push(ModelVertex {
            pos: p.to_array(),
            nrm: [q(n.x), q(n.y), q(n.z), 0],
            col: [(col >> 16) as u8, (col >> 8) as u8, col as u8, 235],
            mat: [0, 0, 0, 0],
            uv: [0, 0],
            kind: [0, 0, 0, 0],
        });
        (self.v.len() - 1) as u32
    }

    fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: u32) {
        let n = (b - a).cross(d - a);
        let k = [a, b, c, d].map(|p| self.vert(p, n, col));
        self.i.extend([k[0], k[1], k[2], k[0], k[2], k[3]]);
    }

    /// A box from `lo` to `hi`, narrowed to `taper` of its width at the top.
    fn block(&mut self, lo: Vec3, hi: Vec3, taper: f32, col: u32) {
        let c = (lo + hi) * 0.5;
        let h = (hi - lo) * 0.5;
        let p = |x: f32, y: f32, z: f32| {
            let k = if y > 0.0 { taper } else { 1.0 };
            Vec3::new(c.x + x * h.x * k, c.y + y * h.y, c.z + z * h.z * k)
        };
        self.quad(
            p(-1., 1., -1.),
            p(-1., 1., 1.),
            p(1., 1., 1.),
            p(1., 1., -1.),
            col,
        );
        self.quad(
            p(-1., -1., 1.),
            p(-1., -1., -1.),
            p(1., -1., -1.),
            p(1., -1., 1.),
            col,
        );
        self.quad(
            p(-1., -1., 1.),
            p(1., -1., 1.),
            p(1., 1., 1.),
            p(-1., 1., 1.),
            col,
        );
        self.quad(
            p(1., -1., -1.),
            p(-1., -1., -1.),
            p(-1., 1., -1.),
            p(1., 1., -1.),
            col,
        );
        self.quad(
            p(1., -1., 1.),
            p(1., -1., -1.),
            p(1., 1., -1.),
            p(1., 1., 1.),
            col,
        );
        self.quad(
            p(-1., -1., -1.),
            p(-1., -1., 1.),
            p(-1., 1., 1.),
            p(-1., 1., -1.),
            col,
        );
    }
}

const HIP: f32 = 0.86;

fn figure(k: usize) -> [Mesh; 3] {
    let (shirt, legs, skin, hair, robe, scarf) = PALETTE[k];
    let mut body = Mesh::default();
    // Torso, a little wider at the shoulders.
    body.block(
        Vec3::new(-0.2, HIP, -0.11),
        Vec3::new(0.2, 1.42, 0.11),
        1.08,
        shirt,
    );
    if robe {
        // Robe skirt over the upper legs.
        body.block(
            Vec3::new(-0.21, 0.38, -0.13),
            Vec3::new(0.21, HIP + 0.02, 0.13),
            0.92,
            shirt,
        );
    }
    // Arms hang at the sides, hands showing.
    for s in [-1.0f32, 1.0] {
        body.block(
            Vec3::new(s * 0.27 - 0.06, 0.96, -0.06),
            Vec3::new(s * 0.27 + 0.06, 1.4, 0.06),
            1.0,
            shirt,
        );
        body.block(
            Vec3::new(s * 0.27 - 0.05, 0.86, -0.05),
            Vec3::new(s * 0.27 + 0.05, 0.96, 0.05),
            1.0,
            skin,
        );
    }
    body.block(
        Vec3::new(-0.05, 1.42, -0.05),
        Vec3::new(0.05, 1.48, 0.05),
        1.0,
        skin,
    );
    body.block(
        Vec3::new(-0.1, 1.48, -0.1),
        Vec3::new(0.1, 1.7, 0.11),
        1.0,
        skin,
    );
    if scarf {
        body.block(
            Vec3::new(-0.12, 1.5, -0.13),
            Vec3::new(0.12, 1.74, 0.09),
            0.9,
            hair,
        );
    } else {
        body.block(
            Vec3::new(-0.105, 1.64, -0.11),
            Vec3::new(0.105, 1.73, 0.1),
            1.0,
            hair,
        );
    }
    let leg = |x: f32| {
        let mut m = Mesh::default();
        let col = if robe { legs } else { legs };
        m.block(
            Vec3::new(x - 0.075, 0.06 - HIP, -0.08),
            Vec3::new(x + 0.075, 0.0, 0.08),
            1.0,
            col,
        );
        m.block(
            Vec3::new(x - 0.07, -HIP, -0.07),
            Vec3::new(x + 0.07, 0.06 - HIP, 0.12),
            1.0,
            0x1e1a16,
        );
        m
    };
    [body, leg(-0.1), leg(0.1)]
}

pub fn add_models(out: &mut Models) {
    for k in 0..LOOKS as usize {
        let [body, l, r] = figure(k);
        let first_part = out.flat.len() as u32;
        let mut parts = Vec::new();
        let (mut top, mut radius) = (0.0f32, 0.0f32);
        for (name, mesh, pivot) in [
            ("body", body, Vec3::ZERO),
            ("legL", l, Vec3::new(0.0, HIP, 0.0)),
            ("legR", r, Vec3::new(0.0, HIP, 0.0)),
        ] {
            let base = out.vertices.len() as i32;
            let first = out.indices.len() as u32;
            for v in &mesh.v {
                top = top.max(v.pos[1] + pivot.y);
                radius = radius.max(v.pos[0].hypot(v.pos[2]));
            }
            let count = mesh.i.len() as u32;
            out.vertices.extend(mesh.v);
            out.indices.extend(&mesh.i);
            out.flat.push((first, count, base));
            parts.push(Part {
                name: name.into(),
                pivot,
                parent: Some(0).filter(|_| name != "body"),
                first,
                count,
                base,
            });
        }
        out.by_id.insert(model_id(k as u8), out.list.len());
        out.list.push(Model {
            parts,
            first: first_part,
            meta: Value::Null,
            top,
            radius,
        });
    }
}

/// Where a figure stands and faces: (translation, yaw).
pub fn place(x: f32, y: f32, z: f32, yaw: f32, scale: f32) -> Mat4 {
    Mat4::from_translation(Vec3::new(x, y, z))
        * Mat4::from_rotation_y(yaw)
        * Mat4::from_scale(Vec3::splat(scale))
}
