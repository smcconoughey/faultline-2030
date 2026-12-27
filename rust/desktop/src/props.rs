//! Procedural 3D world-dressing models built in code and registered into
//! `assets3d::Models`: multi-layered 3D meadow grass clumps, wildflowers,
//! woodland ferns & shrubs, fallen logs & cut stumps, roadside streetlamps,
//! utility poles, highway guardrails, Jersey barriers, alpine snow-stakes,
//! weathered wood/stone/adobe yard enclosures, curved sandbag barricades,
//! firewood racks, village market stalls, and supply crates & fuel drums.
//! Purely client-side visual scenery.
use glam::{Mat4, Quat, Vec3};
use serde_json::Value;
use std::f32::consts::TAU;

use crate::assets3d::{Model, ModelVertex, Models, Part};

// Surface material kind codes matching `shader.wgsl` (3 + SURF index):
const KIND_PLAIN: u8 = 0;
const KIND_LEAF: u8 = 2;
const KIND_STEEL: u8 = 3;      // SURF::steel = 0
const KIND_CONCRETE: u8 = 5;   // SURF::concrete = 2
const KIND_WOOD: u8 = 8;       // SURF::wood = 5
const KIND_FABRIC: u8 = 11;    // SURF::fabric = 8
const KIND_ADOBE: u8 = 12;     // SURF::adobe = 9
const KIND_SANDBAG: u8 = 13;   // SURF::sandbag = 10

// Exact UV rects inside `leaf.rgba.gz` (matching `models.bin.gz` flipped-V convention):
const UV_GRASS: [f32; 4] = [0.505, 0.753, 0.745, 0.997];
const UV_WEED: [f32; 4] = [0.755, 0.753, 0.995, 0.997];
const UV_CROP: [f32; 4] = [0.505, 0.003, 0.745, 0.247];
const UV_SMALL: [f32; 4] = [0.755, 0.003, 0.995, 0.247];
const UV_BLOOM: [f32; 4] = [0.255, 0.503, 0.495, 0.747];
const UV_BIG: [f32; 4] = [0.255, 0.253, 0.495, 0.497];
const UV_FERN: [f32; 4] = [0.755, 0.503, 0.995, 0.747];

#[derive(Default)]
pub struct Mesh {
    v: Vec<ModelVertex>,
    i: Vec<u32>,
}

impl Mesh {
    #[allow(clippy::too_many_arguments)]
    fn vert(&mut self, p: Vec3, n: Vec3, col: u32, rough: u8, metal: u8, emis: u8, uv: [f32; 2], kind: u8) -> u32 {
        let n = n.normalize_or_zero();
        let q = |x: f32| (x * 127.0).round().clamp(-127.0, 127.0) as i8;
        let u16q = |x: f32| (x.clamp(0.0, 1.0) * 65535.0).round() as u16;
        self.v.push(ModelVertex {
            pos: p.to_array(),
            nrm: [q(n.x), q(n.y), q(n.z), 0],
            col: [(col >> 16) as u8, (col >> 8) as u8, col as u8, rough],
            mat: [0, 0, metal, emis],
            uv: [u16q(uv[0]), u16q(uv[1])],
            kind: [kind, 0, 0, 0],
        });
        (self.v.len() - 1) as u32
    }

    #[allow(clippy::too_many_arguments)]
    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: u32, rough: u8, metal: u8, emis: u8, kind: u8) {
        let n = (b - a).cross(d - a);
        let k = [a, b, c, d].map(|p| self.vert(p, n, col, rough, metal, emis, [0.0, 0.0], kind));
        self.i.extend([k[0], k[1], k[2], k[0], k[2], k[3]]);
    }

    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, col: u32, rough: u8, kind: u8) {
        let n = (b - a).cross(c - a);
        let k = [a, b, c].map(|p| self.vert(p, n, col, rough, 0, 0, [0.0, 0.0], kind));
        self.i.extend(k);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn cube(&mut self, c: Vec3, s: Vec3, yaw: f32, tilt: f32, col: u32, rough: u8, metal: u8, emis: u8, kind: u8) {
        let m = Mat4::from_translation(c) * Mat4::from_rotation_y(yaw) * Mat4::from_rotation_x(tilt);
        let h = s * 0.5;
        let p = |x: f32, y: f32, z: f32| m.transform_point3(Vec3::new(x * h.x, y * h.y, z * h.z));
        self.quad(p(-1., 1., -1.), p(-1., 1., 1.), p(1., 1., 1.), p(1., 1., -1.), col, rough, metal, emis, kind);
        self.quad(p(-1., -1., 1.), p(-1., -1., -1.), p(1., -1., -1.), p(1., -1., 1.), col, rough, metal, emis, kind);
        self.quad(p(-1., -1., 1.), p(1., -1., 1.), p(1., 1., 1.), p(-1., 1., 1.), col, rough, metal, emis, kind);
        self.quad(p(1., -1., -1.), p(-1., -1., -1.), p(-1., 1., -1.), p(1., 1., -1.), col, rough, metal, emis, kind);
        self.quad(p(1., -1., 1.), p(1., -1., -1.), p(1., 1., -1.), p(1., 1., 1.), col, rough, metal, emis, kind);
        self.quad(p(-1., -1., -1.), p(-1., -1., 1.), p(-1., 1., 1.), p(-1., 1., -1.), col, rough, metal, emis, kind);
    }

    /// Shared corners with their own normals and colours: a rounded solid.
    pub fn shell(&mut self, verts: &[(Vec3, Vec3, u32)], tris: &[[usize; 3]], rough: u8, kind: u8) {
        self.shell_of(verts, tris, rough, 0, 0, kind);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn shell_of(&mut self, verts: &[(Vec3, Vec3, u32)], tris: &[[usize; 3]], rough: u8, metal: u8, emis: u8, kind: u8) {
        let first = self.v.len() as u32;
        for &(p, n, col) in verts {
            self.vert(p, n, col, rough, metal, emis, [0.0, 0.0], kind);
        }
        self.i.extend(tris.iter().flatten().map(|&k| first + k as u32));
    }

    /// Burnt out: no light, no shine and no glass left, soot along its foot.
    pub fn gut(&mut self) {
        for v in &mut self.v {
            let k = 0.42 + 0.3 * v.pos[1].clamp(0.0, 1.4);
            let dark = v.col[..3].iter().all(|c| *c < 0x34);
            v.col = [0, 1, 2, 3].map(|i| if i == 3 { 235 } else if dark { 9 } else { (f32::from(v.col[i]) * k) as u8 });
            (v.mat[2], v.mat[3], v.kind[0]) = (0, 0, 25);
        }
    }

    /// Another mesh, turned and then moved.
    pub fn put(&mut self, m: Mesh, turn: Quat, by: Vec3) {
        let first = self.v.len() as u32;
        self.i.extend(m.i.iter().map(|i| first + i));
        self.v.extend(m.v.into_iter().map(|mut v| {
            v.pos = (turn * Vec3::from_array(v.pos) + by).to_array();
            let n = turn * Vec3::new(v.nrm[0] as f32, v.nrm[1] as f32, v.nrm[2] as f32);
            (v.nrm[0], v.nrm[1], v.nrm[2]) = (n.x as i8, n.y as i8, n.z as i8);
            v
        }));
    }

    /// Tapered prism cylinder along Y (from y0 to y1) with `segs` sides.
    #[allow(clippy::too_many_arguments)]
    pub fn cyl(&mut self, x: f32, z: f32, y0: f32, y1: f32, r0: f32, r1: f32, segs: usize, col: u32, rough: u8, metal: u8, kind: u8) {
        let ctr0 = Vec3::new(x, y0, z);
        let ctr1 = Vec3::new(x, y1, z);
        for k in 0..segs {
            let a0 = k as f32 / segs as f32 * TAU;
            let a1 = (k + 1) as f32 / segs as f32 * TAU;
            let (c0, s0) = (a0.cos(), a0.sin());
            let (c1, s1) = (a1.cos(), a1.sin());
            let b0 = Vec3::new(x + c0 * r0, y0, z + s0 * r0);
            let b1 = Vec3::new(x + c1 * r0, y0, z + s1 * r0);
            let t0 = Vec3::new(x + c0 * r1, y1, z + s0 * r1);
            let t1 = Vec3::new(x + c1 * r1, y1, z + s1 * r1);
            self.quad(b1, b0, t0, t1, col, rough, metal, 0, kind);
            if r1 > 0.01 {
                self.tri(ctr1, t1, t0, col, rough, kind);
            }
            if r0 > 0.01 {
                self.tri(ctr0, b0, b1, col, rough, kind);
            }
        }
    }

    /// Double-sided foliage card (`KIND_LEAF`) with bottom anchored at `base`,
    /// tilted outward by `pitch`, rotated around Y by `yaw`, swaying at top.
    #[allow(clippy::too_many_arguments)]
    fn leaf_card(&mut self, base: Vec3, w: f32, h: f32, yaw: f32, pitch: f32, roll: f32, uv: [f32; 4], col: u32, sway: u8) {
        let m = Mat4::from_translation(base)
            * Mat4::from_rotation_y(yaw)
            * Mat4::from_rotation_z(roll)
            * Mat4::from_rotation_x(pitch);
        let hw = w * 0.5;
        let a = m.transform_point3(Vec3::new(-hw, 0.0, 0.0));
        let b = m.transform_point3(Vec3::new(hw, 0.0, 0.0));
        let c = m.transform_point3(Vec3::new(hw, h, 0.0));
        let d = m.transform_point3(Vec3::new(-hw, h, 0.0));
        let n = (b - a).cross(d - a).normalize_or(Vec3::Y);
        let [u0, v0, u1, v1] = uv;
        // Dark at the root, light at the tip.
        let k = |f: f32| [16, 8, 0].iter().fold(0, |c, s| c | (((col >> s & 255) as f32 * f).min(255.0) as u32) << s);
        let (low, high) = (k(0.7), k(1.04));
        for side in [1.0, -1.0] {
            let nn = n * 0.4 * side + Vec3::Y * 0.8;
            let f = [(a, low, sway / 4, [u0, v0]), (b, low, sway / 4, [u1, v0]), (c, high, sway, [u1, v1]), (d, high, sway, [u0, v1])].map(|(p, c, w, t)| self.vert(p, nn, c, 225, 0, w, t, KIND_LEAF));
            if side > 0.0 {
                self.i.extend([f[0], f[1], f[2], f[0], f[2], f[3]]);
            } else {
                self.i.extend([f[0], f[3], f[2], f[0], f[2], f[1]]);
            }
        }
    }

    /// A leaf card lying on top of plants, seen from above only: middle, width,
    /// depth, turn, tilt, shade at its near and far edge.
    #[allow(clippy::too_many_arguments)]
    fn pad(&mut self, c: Vec3, w: f32, d: f32, yaw: f32, tilt: f32, uv: [f32; 4], col: u32, shade: (f32, f32), sway: u8) {
        let m = Mat4::from_translation(c) * Mat4::from_rotation_y(yaw) * Mat4::from_rotation_x(tilt);
        let n = m.transform_vector3(Vec3::Y) * 0.6 + Vec3::Y * 0.5;
        let k = |f: f32| [16, 8, 0].iter().fold(0, |c, s| c | (((col >> s & 255) as f32 * f).min(255.0) as u32) << s);
        let (near, far) = (k(shade.0), k(shade.1));
        let (h, q) = (w * 0.5, d * 0.5);
        let [u0, v0, u1, v1] = uv;
        let f = [(-h, q, near, [u0, v0]), (h, q, near, [u1, v0]), (h, -q, far, [u1, v1]), (-h, -q, far, [u0, v1])].map(|(x, z, c, t)| self.vert(m.transform_point3(Vec3::new(x, 0.0, z)), n, c, 225, 0, sway, t, KIND_LEAF));
        self.i.extend([f[0], f[1], f[2], f[0], f[2], f[3]]);
    }

    pub fn into_model(self, out: &mut Models, id: &str) {
        let base = out.vertices.len() as i32;
        let first = out.indices.len() as u32;
        let (mut top, mut radius) = (0.0f32, 0.0f32);
        for v in &self.v {
            top = top.max(v.pos[1]);
            radius = radius.max(v.pos[0].hypot(v.pos[2]));
        }
        out.vertices.extend(self.v);
        out.indices.extend(&self.i);
        let first_part = out.flat.len() as u32;
        out.flat.push((first, self.i.len() as u32, base));
        let part = Part { name: "body".into(), pivot: Vec3::ZERO, parent: None, first, count: self.i.len() as u32, base };
        out.by_id.insert(id.to_owned(), out.list.len());
        out.list.push(Model { parts: vec![part], first: first_part, meta: Value::Null, top, foot: [0.0; 3], slab: [0.0; 2], radius });
    }
}

/* ---------- 1. Multi-Layered 3D Vegetation ---------- */

/// A clump of meadow grass; `tall` ones stand in seed.
fn grass_patch(tall: bool) -> Mesh {
    let mut m = Mesh::default();
    let h = if tall { 0.98 } else { 0.56 };
    for k in 0..10 {
        let a = k as f32 * 2.4;
        let r = 0.7 * (k as f32 / 10.0).sqrt();
        let col = [0x7d8848, 0x747f42, 0x868e4d][k % 3];
        m.leaf_card(Vec3::new(a.cos() * r, -0.04, a.sin() * r), 1.05, h * (0.8 + (k % 4) as f32 * 0.12), 1.57 - a + (k % 3) as f32 * 0.5, 0.18 + r * 0.45, 0.0, UV_GRASS, col, 135);
    }
    if tall {
        for k in 0..3 {
            let a = k as f32 * 2.1 + 0.4;
            m.leaf_card(Vec3::new(a.cos() * 0.25, 0.05, a.sin() * 0.25), 0.8, 1.1, 1.57 - a, 0.3, 0.0, UV_WEED, 0x949460, 145);
        }
    }
    m
}

/// Specks of one colour to scatter through the grass.
fn flowers(col: u32) -> Mesh {
    let mut m = Mesh::default();
    for k in 0..15 {
        let a = k as f32 * 2.4 + 0.5;
        let r = 1.5 * ((k as f32 + 0.5) / 15.0).sqrt() + (k % 5) as f32 * 0.06;
        let (s, y) = (0.032 + (k % 3) as f32 * 0.011, 0.3 + (k % 4) as f32 * 0.07);
        let c = Vec3::new(a.cos() * r, y, a.sin() * r);
        let tip = Vec3::new((k % 3) as f32 - 1.0, 0.0, (k % 4) as f32 * 0.6 - 0.9) * 0.02;
        m.quad(c + Vec3::new(-s, 0.0, -s) - tip, c + Vec3::new(-s, 0.0, s), c + Vec3::new(s, 0.0, s) + tip, c + Vec3::new(s, 0.0, -s), col, 200, 0, 60, KIND_PLAIN);
    }
    m
}

/// 0..1, the same every time.
fn dice(a: usize, b: usize) -> f32 {
    (((a * 127 + b * 311) as f32).sin().abs() * 4375.85).fract()
}

/// Grain, a 3 m square: ears laid like shingles, each row over the foot of the
/// next, so it closes up from wherever it is seen. `h` is how tall it stands.
fn crop(h: f32, cols: [u32; 3]) -> Mesh {
    let mut m = Mesh::default();
    let [u0, _, u1, v1] = UV_CROP;
    for i in 0..14 {
        let (row, k) = ((i / 2) as f32, (i % 2) as f32);
        let c = Vec3::new(-0.75 + k * 1.5 + (row % 2.0) * 0.4 - 0.35 + dice(i, 1) * 0.3, h * (0.94 + dice(i, 5) * 0.13), -1.29 + row * 0.43 + dice(i, 2) * 0.1);
        let (l, r) = if dice(i, 7) < 0.5 { (u0, u1) } else { (u1, u0) };
        m.pad(c, 1.8, 0.86 + dice(i, 3) * 0.16, dice(i, 4) * 0.3 - 0.15, 0.24 + dice(i, 6) * 0.14, [l, v1 - 0.115, r, v1], cols[i % 3], (0.84, 1.04), 110);
    }
    m
}

/// The side of a field of it: three metres of standing straw, along x.
fn crop_side(h: f32, col: u32) -> Mesh {
    let mut m = Mesh::default();
    for k in 0..2 {
        m.leaf_card(Vec3::new(k as f32 * 1.5 - 0.75, -0.05, dice(k, 9) * 0.2 - 0.1), 1.68, h * 1.12, dice(k, 8) * 0.2 - 0.1, 0.1, 0.0, UV_CROP, col, 110);
    }
    m
}

/// A sheet of blossom over low leaves, seen from above.
fn blossom(cols: [u32; 3]) -> Mesh {
    let mut m = Mesh::default();
    for i in 0..9 {
        let c = Vec3::new(((i % 3) as f32 - 1.0) * 1.02 + dice(i, 1) * 0.3 - 0.15, 0.3 + dice(i, 2) * 0.08, ((i / 3) as f32 - 1.0) * 1.02 + dice(i, 3) * 0.3 - 0.15);
        m.pad(c, 1.5, 1.5, i as f32 * 2.4, 0.16, UV_SMALL, 0x5f7a34, (0.8, 0.8), 80);
    }
    for i in 0..16 {
        let c = Vec3::new(((i % 4) as f32 - 1.5) * 0.77 + dice(i, 4) * 0.36 - 0.18, 0.5 + dice(i, 5) * 0.16, ((i / 4) as f32 - 1.5) * 0.77 + dice(i, 6) * 0.36 - 0.18);
        m.pad(c, 1.3, 1.3, i as f32 * 2.4, 0.04 + dice(i, 7) * 0.1, UV_BLOOM, cols[i % 3], (0.96, 1.03), 110);
    }
    m
}

/// Four rows of maize along x, 3 m square, dark earth between them.
fn maize() -> Mesh {
    let mut m = Mesh::default();
    for row in 0..4 {
        let z = row as f32 * 0.75 - 1.125;
        for k in 0..5 {
            let i = row * 5 + k;
            let x = (k as f32 - 2.0) * 0.6 + dice(i, 1) * 0.16 - 0.08;
            m.pad(Vec3::new(x, 1.0 + dice(i, 2) * 0.1, z), 1.5, 0.72 + dice(i, 3) * 0.2, dice(i, 4) * 0.3 - 0.15, dice(i, 5) * 0.24 - 0.12, UV_BIG, [0x7e8850, 0x78824c, 0x848c54][i % 3], (0.9, 1.0), 110);
        }
        m.pad(Vec3::new(0.0, 0.6, z), 3.3, 0.6, 0.0, 0.0, UV_CROP, 0x5a6238, (0.7, 0.7), 40);
    }
    m
}

/// Stubble, a 3 m square: two rows of cut stalks along x.
fn stubble() -> Mesh {
    let mut m = Mesh::default();
    // Only the stalks of the picture, not the ears.
    let uv = [UV_CROP[0], UV_CROP[1], UV_CROP[2], UV_CROP[1] + 0.125];
    for i in 0..6 {
        let (x, z) = ((i / 2) as f32 - 1.0, (i % 2) as f32 * 1.5 - 0.75 + dice(i, 2) * 0.06 - 0.03);
        m.pad(Vec3::new(x + dice(i, 1) * 0.2 - 0.1, 0.16 + dice(i, 3) * 0.05, z), 1.3, 0.66 + dice(i, 5) * 0.1, dice(i, 4) * 0.06 - 0.03, 0.3, uv, [0xd2b87e, 0xc4a96e, 0xdcc48c][i % 3], (0.75, 1.05), 0);
    }
    m
}

/// Where a field runs out: tufts of it along x, low and few toward +z.
fn hem(h: f32, uv: [f32; 4], cols: [u32; 3]) -> Mesh {
    let mut m = Mesh::default();
    for i in 0..9 {
        let out = dice(i, 1).powf(1.8);
        let x = (i as f32 + dice(i, 2)) / 9.0 * 3.1 - 1.55;
        let k = 1.0 - out * 0.5;
        m.leaf_card(Vec3::new(x, -0.05, out * 1.7 - 0.25), 1.1 * k, h * k, dice(i, 3) - 0.5, 0.7 + out * 0.5, 0.0, uv, cols[i % 3], 100);
    }
    m
}

fn fern_cluster() -> Mesh {
    let mut m = Mesh::default();
    for k in 0..7 {
        let a = k as f32 / 7.0 * TAU + 0.15;
        let col = if k % 2 == 0 { 0x65793a } else { 0x768a46 };
        m.leaf_card(Vec3::new(a.cos() * 0.1, 0.0, a.sin() * 0.1), 1.2, 0.95, 1.57 - a, if k % 2 == 0 { 0.95 } else { 0.6 }, 0.0, UV_FERN, col, 115);
    }
    m
}

fn fallen_log() -> Mesh {
    let mut m = Mesh::default();
    let segs = 7usize;
    let (x0, x1) = (-1.55f32, 1.55f32);
    let (r0, r1) = (0.28f32, 0.19f32);
    let cy = 0.21f32;
    for k in 0..segs {
        let a0 = k as f32 / segs as f32 * TAU;
        let a1 = (k + 1) as f32 / segs as f32 * TAU;
        let p00 = Vec3::new(x0, cy + a0.sin() * r0, a0.cos() * r0);
        let p01 = Vec3::new(x0, cy + a1.sin() * r0, a1.cos() * r0);
        let p10 = Vec3::new(x1, cy + a0.sin() * r1, a0.cos() * r1);
        let p11 = Vec3::new(x1, cy + a1.sin() * r1, a1.cos() * r1);
        m.quad(p00, p10, p11, p01, 0x5c4a38, 240, 0, 0, KIND_WOOD);
        m.tri(Vec3::new(x0, cy, 0.0), p00, p01, 0x9c8260, 230, KIND_WOOD);
        m.tri(Vec3::new(x1, cy, 0.0), p11, p10, 0x8e7656, 230, KIND_WOOD);
    }
    m.cube(Vec3::new(0.35, 0.42, 0.16), Vec3::new(0.11, 0.56, 0.11), 0.4, 0.55, 0x524232, 240, 0, 0, KIND_WOOD);
    m
}

fn stump() -> Mesh {
    let mut m = Mesh::default();
    m.cyl(0.0, 0.0, -0.06, 0.46, 0.36, 0.25, 8, 0x584634, 240, 0, KIND_WOOD);
    m.cyl(0.0, 0.0, 0.45, 0.475, 0.23, 0.23, 8, 0xa88c66, 225, 0, KIND_WOOD);
    for k in 0..4 {
        let a = k as f32 / 4.0 * TAU + 0.3;
        m.cube(Vec3::new(a.cos() * 0.32, 0.08, a.sin() * 0.32), Vec3::new(0.16, 0.22, 0.32), a + 1.57, 0.45, 0x503e2e, 242, 0, 0, KIND_WOOD);
    }
    m
}

/* ---------- 2. Roadside Infrastructure ---------- */

/// The square of earth a street tree stands in, with a stone edge.
fn tree_pit() -> Mesh {
    let mut m = Mesh::default();
    let (a, y) = (0.62, 0.035);
    m.quad(Vec3::new(-a, y, a), Vec3::new(a, y, a), Vec3::new(a, y, -a), Vec3::new(-a, y, -a), 0x4a3c2c, 250, 0, 0, KIND_PLAIN);
    for k in 0..4 {
        let t = k as f32 * std::f32::consts::FRAC_PI_2;
        m.cube(Vec3::new(t.sin() * 0.7, 0.03, t.cos() * 0.7), Vec3::new(1.56, 0.12, 0.16), t, 0.0, 0x9a968c, 225, 0, 0, KIND_CONCRETE);
    }
    m
}

/// `lit`: the head is a glass bowl that glows upward too, so that from above a
/// street at night is a string of lights.
fn streetlamp(lit: bool) -> Mesh {
    let mut m = Mesh::default();
    m.cyl(0.0, 0.0, -0.05, 0.32, 0.22, 0.17, 6, 0x8a8c8e, 220, 0, KIND_CONCRETE);
    m.cyl(0.0, 0.0, 0.3, 5.4, 0.085, 0.052, 6, 0x565c62, 110, 175, KIND_STEEL);
    m.cube(Vec3::new(0.0, 5.52, 0.65), Vec3::new(0.07, 0.07, 1.38), 0.0, -0.14, 0x565c62, 110, 175, 0, KIND_STEEL);
    if lit {
        let rings = [(5.3, 0.1), (5.42, 0.25), (5.6, 0.3), (5.78, 0.22), (5.88, 0.07)];
        for r in rings.windows(2) {
            for k in 0..8 {
                let p = |k: usize, (y, r): (f32, f32)| Vec3::new((k as f32 / 8.0 * TAU).cos() * r, y, 1.32 + (k as f32 / 8.0 * TAU).sin() * r);
                m.quad(p(k + 1, r[0]), p(k, r[0]), p(k, r[1]), p(k + 1, r[1]), 0xffd9a0, 40, 0, 255, KIND_PLAIN);
            }
        }
        m.cyl(0.0, 1.32, 5.86, 5.98, 0.1, 0.04, 6, 0x464c52, 120, 160, KIND_STEEL);
        return m;
    }
    m.cube(Vec3::new(0.0, 5.62, 1.32), Vec3::new(0.28, 0.10, 0.48), 0.0, 0.0, 0x464c52, 120, 160, 0, KIND_STEEL);
    m.cube(Vec3::new(0.0, 5.55, 1.32), Vec3::new(0.22, 0.05, 0.36), 0.0, 0.0, 0xffd898, 40, 0, 220, KIND_PLAIN);
    m
}

fn utility_pole() -> Mesh {
    let mut m = Mesh::default();
    m.cyl(0.0, 0.0, -0.1, 6.2, 0.14, 0.095, 6, 0x544434, 230, 0, KIND_WOOD);
    m.cube(Vec3::new(0.0, 5.65, 0.0), Vec3::new(2.1, 0.11, 0.11), 0.0, 0.0, 0x5c4c3a, 230, 0, 0, KIND_WOOD);
    m.cube(Vec3::new(0.0, 4.95, 0.0), Vec3::new(1.5, 0.10, 0.10), 0.0, 0.0, 0x5c4c3a, 230, 0, 0, KIND_WOOD);
    for s in [-1.0f32, 1.0] {
        m.cube(Vec3::new(s * 0.42, 5.38, 0.0), Vec3::new(0.75, 0.035, 0.035), 0.0, 0.0, 0x585c60, 130, 180, 0, KIND_STEEL);
        m.cyl(s * 0.9, 0.0, 5.7, 5.88, 0.045, 0.035, 5, 0xc8d2d8, 60, 0, KIND_PLAIN);
        m.cyl(s * 0.5, 0.0, 5.7, 5.88, 0.045, 0.035, 5, 0xc8d2d8, 60, 0, KIND_PLAIN);
    }
    m.cyl(0.24, 0.0, 4.05, 4.65, 0.18, 0.18, 6, 0x6c7278, 120, 150, KIND_STEEL);
    m
}

/// A metre of suspension cable along z, a metre thick until it is scaled.
fn cable(col: u32) -> Mesh {
    let mut m = Mesh::default();
    m.cube(Vec3::new(0.0, 0.0, 0.5), Vec3::ONE, 0.0, 0.0, col, 150, 60, 0, KIND_PLAIN);
    m
}

fn bulb() -> Mesh {
    let mut m = Mesh::default();
    m.cube(Vec3::ZERO, Vec3::splat(0.34), 0.0, 0.0, 0xfff0d8, 40, 0, 255, KIND_PLAIN);
    m
}

fn guardrail() -> Mesh {
    let mut m = Mesh::default();
    m.cube(Vec3::new(0.0, 0.62, 0.0), Vec3::new(3.6, 0.28, 0.08), 0.0, 0.0, 0x9aa0a6, 95, 190, 0, KIND_STEEL);
    m.cube(Vec3::new(0.0, 0.62, 0.04), Vec3::new(3.6, 0.10, 0.05), 0.0, 0.0, 0x7e848a, 105, 190, 0, KIND_STEEL);
    for x in [-1.5f32, 0.0, 1.5] {
        m.cube(Vec3::new(x, 0.36, -0.06), Vec3::new(0.10, 0.78, 0.10), 0.0, 0.0, 0x686e74, 130, 175, 0, KIND_STEEL);
    }
    m.cube(Vec3::new(0.0, 0.79, 0.02), Vec3::new(0.10, 0.07, 0.03), 0.0, 0.0, 0xe86828, 70, 0, 40, KIND_PLAIN);
    m
}

fn jersey_barrier() -> Mesh {
    let mut m = Mesh::default();
    m.cube(Vec3::new(0.0, 0.16, 0.0), Vec3::new(2.4, 0.32, 0.62), 0.0, 0.0, 0x9ea0a2, 225, 0, 0, KIND_CONCRETE);
    m.cube(Vec3::new(0.0, 0.56, 0.0), Vec3::new(2.4, 0.52, 0.32), 0.0, 0.0, 0xa8aaac, 220, 0, 0, KIND_CONCRETE);
    m.cube(Vec3::new(0.0, 0.84, 0.0), Vec3::new(0.18, 0.05, 0.18), 0.0, 0.0, 0xd8a030, 80, 0, 20, KIND_PLAIN);
    m
}

/// A floodlight mast: four lamps on a crossbar over a concrete foot.
fn mast() -> Mesh {
    let mut m = Mesh::default();
    m.cube(Vec3::new(0.0, 0.2, 0.0), Vec3::new(0.7, 0.44, 0.7), 0.0, 0.0, 0x9a9b98, 225, 0, 0, KIND_CONCRETE);
    m.cyl(0.0, 0.0, 0.4, 7.6, 0.11, 0.06, 8, 0x6a7076, 110, 175, KIND_STEEL);
    m.cube(Vec3::new(0.0, 7.6, 0.0), Vec3::new(1.9, 0.08, 0.08), 0.0, 0.0, 0x5c6268, 110, 175, 0, KIND_STEEL);
    for x in [-0.8f32, -0.28, 0.28, 0.8] {
        m.cube(Vec3::new(x, 7.68, 0.14), Vec3::new(0.38, 0.3, 0.2), 0.0, 0.55, 0x3e4348, 120, 140, 0, KIND_STEEL);
        m.cube(Vec3::new(x, 7.62, 0.25), Vec3::new(0.3, 0.22, 0.04), 0.0, 0.55, 0xfff0cc, 40, 0, 150, KIND_PLAIN);
    }
    m.cube(Vec3::new(0.0, 1.25, 0.16), Vec3::new(0.3, 0.42, 0.18), 0.0, 0.0, 0x8c9094, 130, 120, 0, KIND_STEEL);
    m
}

/// The way out of a base, the road along z: a guard's hut to one side, the
/// boom up, blocks to slow what comes in.
fn gate(hut: u32, roof: u32, low: u32) -> Mesh {
    let mut m = Mesh::default();
    let x = 3.9;
    m.cube(Vec3::new(x, 0.06, 0.0), Vec3::new(2.3, 0.16, 2.7), 0.0, 0.0, 0xa2a29c, 225, 0, 0, KIND_CONCRETE);
    m.cube(Vec3::new(x, 0.55, 0.0), Vec3::new(1.7, 0.85, 2.0), 0.0, 0.0, low, 200, 0, 0, KIND_PLAIN);
    m.cube(Vec3::new(x, 1.38, 0.0), Vec3::new(1.62, 0.82, 1.92), 0.0, 0.0, 0x23303a, 40, 60, 0, KIND_PLAIN);
    for (dx, dz) in [(-0.8f32, -0.95f32), (0.8, -0.95), (-0.8, 0.95), (0.8, 0.95)] {
        m.cube(Vec3::new(x + dx, 1.35, dz), Vec3::new(0.14, 0.95, 0.14), 0.0, 0.0, hut, 200, 0, 0, KIND_PLAIN);
    }
    m.cube(Vec3::new(x, 1.92, 0.0), Vec3::new(2.3, 0.18, 2.6), 0.0, 0.0, roof, 190, 0, 0, KIND_PLAIN);
    m.cyl(2.75, 1.75, 0.0, 1.05, 0.17, 0.17, 6, 0xd8a030, 120, 60, KIND_STEEL);
    for k in 0..9 {
        let c = if k % 2 == 0 { 0xc23428 } else { 0xe8e6de };
        m.cube(Vec3::new(2.75 + k as f32 * 0.05, 1.1 + k as f32 * 0.5, 1.75), Vec3::new(0.1, 0.5, 0.1), 0.0, 0.0, c, 140, 0, 0, KIND_PLAIN);
    }
    m.cyl(-2.75, 1.75, 0.0, 0.95, 0.09, 0.09, 6, 0x8c9094, 120, 150, KIND_STEEL);
    for (bx, bz, yaw) in [(-3.6f32, 0.2f32, 1.57f32), (-3.6, 2.8, 1.57), (3.6, 3.4, 1.57), (3.6, -3.2, 1.57)] {
        m.cube(Vec3::new(bx, 0.16, bz), Vec3::new(2.3, 0.32, 0.6), yaw, 0.0, 0x9ea0a2, 225, 0, 0, KIND_CONCRETE);
        m.cube(Vec3::new(bx, 0.56, bz), Vec3::new(2.3, 0.52, 0.3), yaw, 0.0, 0xacaeac, 220, 0, 0, KIND_CONCRETE);
    }
    m
}

/// Stores under a tarpaulin on two pallets.
fn load(tarp: u32) -> Mesh {
    let mut m = Mesh::default();
    for x in [-0.72f32, 0.72] {
        m.cube(Vec3::new(x, 0.08, 0.0), Vec3::new(1.25, 0.14, 1.05), 0.0, 0.0, 0x725a40, 235, 0, 0, KIND_WOOD);
    }
    m.cube(Vec3::new(-0.72, 0.58, 0.0), Vec3::new(1.16, 0.86, 0.98), 0.0, 0.0, tarp, 235, 0, 0, KIND_FABRIC);
    m.cube(Vec3::new(0.72, 0.42, 0.0), Vec3::new(1.12, 0.54, 0.94), 0.05, 0.0, 0x8a7052, 228, 0, 0, KIND_WOOD);
    for x in [-1.0f32, -0.44] {
        m.cube(Vec3::new(x, 0.59, 0.0), Vec3::new(0.05, 0.9, 1.01), 0.0, 0.0, 0x2c2c28, 200, 0, 0, KIND_PLAIN);
    }
    m.cube(Vec3::new(0.72, 0.84, 0.05), Vec3::new(0.8, 0.3, 0.5), -0.1, 0.0, tarp, 220, 0, 0, KIND_PLAIN);
    m
}

/// Fuel drums stood on a pallet, one on its side.
fn drums(col: u32) -> Mesh {
    let mut m = Mesh::default();
    m.cube(Vec3::new(0.0, 0.07, 0.0), Vec3::new(1.9, 0.14, 1.25), 0.0, 0.0, 0x725a40, 235, 0, 0, KIND_WOOD);
    for (i, (x, z)) in [(-0.6f32, -0.3f32), (0.0, -0.32), (0.6, -0.3), (-0.6, 0.32), (0.02, 0.3)].into_iter().enumerate() {
        m.cyl(x, z, 0.14, 0.98, 0.28, 0.28, 10, if i == 3 { 0x7a4236 } else { col }, 130, 130, KIND_STEEL);
        m.cyl(x, z, 0.52, 0.58, 0.295, 0.295, 10, col, 130, 130, KIND_STEEL);
    }
    m
}

/// A trailer generator.
fn genset(col: u32) -> Mesh {
    let mut m = Mesh::default();
    m.cube(Vec3::new(0.0, 0.42, 0.0), Vec3::new(2.5, 0.14, 1.15), 0.0, 0.0, 0x2e3032, 160, 90, 0, KIND_STEEL);
    m.cube(Vec3::new(0.0, 1.0, 0.0), Vec3::new(2.3, 1.02, 1.1), 0.0, 0.0, col, 170, 30, 0, KIND_PLAIN);
    for z in [-0.56f32, 0.56] {
        m.cube(Vec3::new(-0.5, 1.02, z), Vec3::new(0.85, 0.6, 0.03), 0.0, 0.0, 0x1e2022, 190, 40, 0, KIND_PLAIN);
        m.cube(Vec3::new(0.6, 1.05, z), Vec3::new(0.6, 0.5, 0.03), 0.0, 0.0, 0x9aa0a4, 130, 90, 0, KIND_STEEL);
        m.cube(Vec3::new(-0.1, 0.28, z * 1.05), Vec3::new(0.56, 0.56, 0.18), 0.0, 0.0, 0x202022, 225, 0, 0, KIND_PLAIN);
    }
    m.cyl(-0.8, 0.0, 1.5, 1.9, 0.07, 0.07, 6, 0x4a4038, 140, 120, KIND_STEEL);
    m.cube(Vec3::new(1.65, 0.42, 0.0), Vec3::new(0.9, 0.08, 0.1), 0.0, 0.0, 0x2e3032, 150, 90, 0, KIND_STEEL);
    m
}

/// A twenty-foot container at the vehicles' scale, ribbed, doors at one end.
fn boxed(col: u32) -> Mesh {
    let mut m = Mesh::default();
    let dark = [16, 8, 0].iter().fold(0, |c, s| c | ((col >> s & 255) * 3 / 4) << s);
    m.cube(Vec3::new(0.0, 1.05, 0.0), Vec3::new(4.8, 2.0, 1.9), 0.0, 0.0, col, 190, 40, 0, KIND_PLAIN);
    for k in 0..12 {
        let x = -2.2 + k as f32 * 0.4;
        for z in [-0.965f32, 0.965] {
            m.cube(Vec3::new(x, 1.05, z), Vec3::new(0.16, 1.78, 0.05), 0.0, 0.0, dark, 190, 40, 0, KIND_PLAIN);
        }
    }
    for z in [-0.6f32, -0.2, 0.2, 0.6] {
        m.cube(Vec3::new(2.43, 1.05, z), Vec3::new(0.05, 1.85, 0.05), 0.0, 0.0, 0xa8aaa8, 130, 120, 0, KIND_STEEL);
    }
    m
}

/// A cable drum on its rims.
fn reel() -> Mesh {
    let mut m = Mesh::default();
    m.cyl(0.0, 0.0, 0.0, 0.1, 0.8, 0.8, 14, 0x8a7052, 230, 0, KIND_WOOD);
    m.cyl(0.0, 0.0, 0.1, 0.82, 0.55, 0.55, 14, 0x26282a, 200, 0, KIND_PLAIN);
    m.cyl(0.0, 0.0, 0.82, 0.92, 0.8, 0.8, 14, 0x947a5a, 230, 0, KIND_WOOD);
    m.cyl(0.0, 0.0, 0.92, 0.95, 0.14, 0.14, 8, 0x5c6268, 120, 150, KIND_STEEL);
    m
}

/// Spare road slabs, stacked.
fn slabs() -> Mesh {
    let mut m = Mesh::default();
    for k in 0..4 {
        m.cube(Vec3::new(0.03 * k as f32, 0.14 + k as f32 * 0.24, 0.0), Vec3::new(3.3, 0.18, 1.2), 0.02 * (k % 2) as f32, 0.0, 0xa09e96, 230, 0, 0, KIND_CONCRETE);
        for x in [-1.1f32, 1.1] {
            m.cube(Vec3::new(x, 0.03 + k as f32 * 0.24, 0.0), Vec3::new(0.14, 0.07, 1.2), 0.0, 0.0, 0x725a40, 235, 0, 0, KIND_WOOD);
        }
    }
    m
}

/// A roundabout's middle, 1 m in radius: black and white kerb round a paved top.
fn island() -> Mesh {
    let mut m = Mesh::default();
    let n = 32;
    for k in 0..n {
        let at = |k: usize, r: f32, y: f32| {
            let (s, c) = (k as f32 / n as f32 * TAU).sin_cos();
            Vec3::new(c * r, y, s * r)
        };
        let col = if k % 2 == 0 { 0xb8b4a8 } else { 0x2c2d30 };
        m.quad(at(k + 1, 1.0, -0.6), at(k, 1.0, -0.6), at(k, 0.99, 0.2), at(k + 1, 0.99, 0.2), col, 200, 0, 0, KIND_CONCRETE);
        m.quad(at(k + 1, 0.99, 0.2), at(k, 0.99, 0.2), at(k, 0.92, 0.2), at(k + 1, 0.92, 0.2), col, 200, 0, 0, KIND_CONCRETE);
        m.tri(Vec3::new(0.0, 0.16, 0.0), at(k + 1, 0.93, 0.16), at(k, 0.93, 0.16), 0x6e6a60, 225, KIND_CONCRETE);
    }
    m
}

fn snow_stake() -> Mesh {
    let mut m = Mesh::default();
    m.cyl(0.0, 0.0, -0.08, 1.35, 0.035, 0.028, 5, 0x62503e, 220, 0, KIND_WOOD);
    m.cyl(0.0, 0.0, 1.02, 1.36, 0.034, 0.032, 5, 0xdc5824, 90, 0, KIND_PLAIN);
    m.cyl(0.0, 0.0, 1.15, 1.24, 0.036, 0.036, 5, 0xe8ecf0, 70, 0, KIND_PLAIN);
    m
}

/// Unit-length (`z = 0..1`) twin sagging catenary power cables stretched between
/// adjacent roadside `env:pole` crossarms (`x = ±0.70 m`).
fn power_wire() -> Mesh {
    let mut m = Mesh::default();
    let segs = 8usize;
    let r = 0.022f32;
    let sag = 0.048f32; // scales nicely with span length via Mat4 Z-scale
    for &x in &[-0.70f32, 0.70] {
        for k in 0..segs {
            let t0 = k as f32 / segs as f32;
            let t1 = (k + 1) as f32 / segs as f32;
            let y0 = -sag * 4.0 * t0 * (1.0 - t0);
            let y1 = -sag * 4.0 * t1 * (1.0 - t1);
            let a = Vec3::new(x - r, y0, t0);
            let b = Vec3::new(x + r, y0, t0);
            let c = Vec3::new(x + r, y1, t1);
            let d = Vec3::new(x - r, y1, t1);
            // Top & bottom thin cable ribbon (visible from overhead RTS camera).
            m.quad(a, d, c, b, 0x1c1e22, 180, 120, 0, KIND_PLAIN);
            m.quad(a, b, c, d, 0x1c1e22, 180, 120, 0, KIND_PLAIN);
            let a2 = Vec3::new(x, y0 - r, t0);
            let b2 = Vec3::new(x, y0 + r, t0);
            let c2 = Vec3::new(x, y1 + r, t1);
            let d2 = Vec3::new(x, y1 - r, t1);
            m.quad(a2, d2, c2, b2, 0x1c1e22, 180, 120, 0, KIND_PLAIN);
            m.quad(a2, b2, c2, d2, 0x1c1e22, 180, 120, 0, KIND_PLAIN);
        }
    }
    m
}

/* ---------- 3. Lived-In Town, Village & Courtyard Props ---------- */

fn fence_wood() -> Mesh {
    let mut m = Mesh::default();
    for x in [-1.35f32, 0.0, 1.35] {
        m.cube(Vec3::new(x, 0.54, 0.0), Vec3::new(0.11, 1.14, 0.11), 0.0, 0.0, 0x6a5640, 232, 0, 0, KIND_WOOD);
    }
    for y in [0.34f32, 0.72, 1.0] {
        m.cube(Vec3::new(0.0, y, 0.05), Vec3::new(2.96, 0.10, 0.045), 0.0, 0.0, 0x7c6850, 230, 0, 0, KIND_WOOD);
    }
    m
}

fn wall_adobe() -> Mesh {
    let mut m = Mesh::default();
    m.cube(Vec3::new(0.0, 0.62, 0.0), Vec3::new(3.1, 1.3, 0.34), 0.0, 0.0, 0xcab494, 238, 0, 0, KIND_ADOBE);
    m.cube(Vec3::new(0.0, 1.29, 0.0), Vec3::new(3.16, 0.10, 0.40), 0.0, 0.0, 0xd4c0a0, 235, 0, 0, KIND_ADOBE);
    for x in [-1.52f32, 1.52] {
        m.cube(Vec3::new(x, 0.72, 0.0), Vec3::new(0.46, 1.48, 0.46), 0.0, 0.0, 0xc2ac8c, 238, 0, 0, KIND_ADOBE);
    }
    m
}

fn wall_stone() -> Mesh {
    let mut m = Mesh::default();
    m.cube(Vec3::new(0.0, 0.44, 0.0), Vec3::new(3.0, 0.94, 0.42), 0.0, 0.0, 0x8e8c84, 238, 0, 0, KIND_CONCRETE);
    for (k, x) in [-1.15f32, -0.38, 0.38, 1.15].into_iter().enumerate() {
        let h = 0.14 + (k % 2) as f32 * 0.04;
        let col = if k % 2 == 0 { 0x9a9890 } else { 0x84827a };
        m.cube(Vec3::new(x, 0.94 + h * 0.35, 0.0), Vec3::new(0.74, h, 0.48), (k as f32 - 1.5) * 0.03, 0.0, col, 234, 0, 0, KIND_CONCRETE);
    }
    for x in [-1.46f32, 1.46] {
        m.cube(Vec3::new(x, 0.56, 0.0), Vec3::new(0.52, 1.16, 0.52), 0.0, 0.0, 0x96948c, 236, 0, 0, KIND_CONCRETE);
    }
    m
}

fn sandbags() -> Mesh {
    let mut m = Mesh::default();
    for row in 0..3 {
        let y = 0.13 + row as f32 * 0.24;
        let count = 5 - row;
        for k in 0..count {
            let t = (k as f32 - (count - 1) as f32 * 0.5) / 2.2;
            let x = t * 1.38;
            let z = t * t * 0.38;
            let yaw = -t * 0.42;
            let col = if (k + row) % 2 == 0 { 0xbaaa88 } else { 0xad9d7c };
            m.cube(Vec3::new(x, y, z), Vec3::new(0.64, 0.24, 0.38), yaw, 0.0, col, 240, 0, 0, KIND_SANDBAG);
        }
    }
    m
}

fn woodpile() -> Mesh {
    let mut m = Mesh::default();
    for (x, z) in [(-1.05, -0.45), (1.05, -0.45), (-1.05, 0.45), (1.05, 0.45)] {
        m.cube(Vec3::new(x, 0.68, z), Vec3::new(0.09, 1.38, 0.09), 0.0, 0.0, 0x5c4834, 232, 0, 0, KIND_WOOD);
    }
    m.cube(Vec3::new(0.0, 1.42, 0.0), Vec3::new(2.38, 0.08, 1.24), 0.0, 0.16, 0x6a5640, 230, 0, 0, KIND_WOOD);
    for row in 0..4 {
        let y = 0.14 + row as f32 * 0.22;
        for col in 0..7 {
            let x = -0.84 + col as f32 * 0.28 + if row % 2 == 1 { 0.08 } else { 0.0 };
            let shade = if (row + col) % 2 == 0 { 0x8e7250 } else { 0x765c3e };
            m.cube(Vec3::new(x, y, 0.0), Vec3::new(0.22, 0.19, 0.82), 0.0, 0.0, shade, 235, 0, 0, KIND_WOOD);
        }
    }
    m
}

fn market_stall() -> Mesh {
    let mut m = Mesh::default();
    for (x, z, h) in [(-1.25, -0.85, 2.25), (1.25, -0.85, 2.25), (-1.25, 0.85, 1.9), (1.25, 0.85, 1.9)] {
        m.cube(Vec3::new(x, h * 0.5, z), Vec3::new(0.09, h, 0.09), 0.0, 0.0, 0x6c543c, 230, 0, 0, KIND_WOOD);
    }
    m.cube(Vec3::new(0.0, 2.12, 0.0), Vec3::new(2.76, 0.08, 2.02), 0.0, 0.18, 0xc49c68, 240, 0, 0, KIND_FABRIC);
    m.cube(Vec3::new(0.0, 2.16, 0.0), Vec3::new(0.85, 0.05, 2.0), 0.0, 0.18, 0x9c4836, 240, 0, 0, KIND_FABRIC);
    m.cube(Vec3::new(0.0, 0.74, -0.2), Vec3::new(2.25, 0.10, 0.92), 0.0, 0.0, 0x7c6246, 228, 0, 0, KIND_WOOD);
    m.cube(Vec3::new(-0.62, 0.36, -0.2), Vec3::new(0.75, 0.68, 0.68), 0.08, 0.0, 0x8e7250, 232, 0, 0, KIND_WOOD);
    m.cube(Vec3::new(0.45, 0.34, -0.15), Vec3::new(0.68, 0.64, 0.62), -0.12, 0.0, 0x806848, 232, 0, 0, KIND_WOOD);
    m.cyl(0.65, 0.45, 0.0, 0.56, 0.24, 0.20, 7, 0xb68c58, 238, 0, KIND_FABRIC);
    m
}

fn crates_and_barrels() -> Mesh {
    let mut m = Mesh::default();
    m.cube(Vec3::new(-0.35, 0.08, 0.0), Vec3::new(1.35, 0.14, 1.15), 0.0, 0.0, 0x725a40, 235, 0, 0, KIND_WOOD);
    m.cube(Vec3::new(-0.45, 0.50, -0.12), Vec3::new(0.82, 0.74, 0.74), 0.06, 0.0, 0x8a7052, 228, 0, 0, KIND_WOOD);
    m.cube(Vec3::new(-0.12, 0.42, 0.46), Vec3::new(0.56, 0.58, 0.52), -0.18, 0.0, 0x7a6246, 230, 0, 0, KIND_WOOD);
    m.cube(Vec3::new(-0.48, 1.08, -0.14), Vec3::new(0.56, 0.44, 0.54), 0.22, 0.0, 0x947a5a, 226, 0, 0, KIND_WOOD);
    m.cyl(0.58, -0.25, 0.0, 0.88, 0.27, 0.27, 8, 0x4a5e6c, 120, 150, KIND_STEEL);
    m.cyl(0.76, 0.30, 0.0, 0.88, 0.27, 0.27, 8, 0x7a4236, 130, 140, KIND_STEEL);
    m.cyl(0.28, 0.62, 0.0, 0.88, 0.27, 0.27, 8, 0x5c6252, 125, 145, KIND_STEEL);
    m
}

/// A car or pickup, nose to +z: the body as stations along its length (z, top
/// height, half width at the shoulder), glass over the cabin.
pub fn car(col: u32, bed: bool) -> Mesh {
    let mut m = Mesh::default();
    let k = |f: f32| [16, 8, 0].iter().fold(0, |c, s| c | (((col >> s & 255) as f32 * f).min(255.0) as u32) << s);
    let (glass, tyre) = (0x1c242a, 0x202022);
    let hull: &[(f32, f32, f32)] = if bed { &[(-2.35, 0.82, 0.86), (-2.3, 0.95, 0.88), (0.95, 0.98, 0.9), (2.1, 0.92, 0.86), (2.3, 0.7, 0.8)] } else { &[(-2.1, 0.66, 0.78), (-2.02, 0.86, 0.82), (-0.9, 0.93, 0.86), (0.95, 0.93, 0.86), (1.95, 0.82, 0.82), (2.1, 0.6, 0.76)] };
    let cabin: &[(f32, f32, f32)] = if bed { &[(-0.55, 0.96, 0.84), (-0.42, 1.66, 0.7), (0.55, 1.68, 0.7), (1.15, 0.97, 0.82)] } else { &[(-1.6, 0.9, 0.78), (-0.95, 1.4, 0.64), (0.3, 1.44, 0.64), (1.05, 0.92, 0.8)] };
    let low = 0.3;
    for s in hull.windows(2) {
        let ((z0, y0, w0), (z1, y1, w1)) = (s[0], s[1]);
        let p = Vec3::new;
        m.quad(p(-w0, y0, z0), p(-w1, y1, z1), p(w1, y1, z1), p(w0, y0, z0), k(1.05), 90, 40, 0, KIND_PLAIN);
        m.quad(p(w0, low, z0), p(w0, y0, z0), p(w1, y1, z1), p(w1, low, z1), k(0.85), 90, 40, 0, KIND_PLAIN);
        m.quad(p(-w1, low, z1), p(-w1, y1, z1), p(-w0, y0, z0), p(-w0, low, z0), k(0.85), 90, 40, 0, KIND_PLAIN);
    }
    let (a, b) = (hull[0], hull[hull.len() - 1]);
    m.quad(Vec3::new(-a.2, low, a.0), Vec3::new(-a.2, a.1, a.0), Vec3::new(a.2, a.1, a.0), Vec3::new(a.2, low, a.0), k(0.7), 110, 30, 0, KIND_PLAIN);
    m.quad(Vec3::new(b.2, low, b.0), Vec3::new(b.2, b.1, b.0), Vec3::new(-b.2, b.1, b.0), Vec3::new(-b.2, low, b.0), k(0.7), 110, 30, 0, KIND_PLAIN);
    for (i, s) in cabin.windows(2).enumerate() {
        let ((z0, y0, w0), (z1, y1, w1)) = (s[0], s[1]);
        let p = Vec3::new;
        let (c, r) = if i == 1 { (k(1.1), 90) } else { (glass, 35) };
        m.quad(p(-w0, y0, z0), p(-w1, y1, z1), p(w1, y1, z1), p(w0, y0, z0), c, r, 40, 0, KIND_PLAIN);
        m.quad(p(w0, 0.9, z0), p(w0, y0, z0), p(w1, y1, z1), p(w1, 0.9, z1), glass, 40, 40, 0, KIND_PLAIN);
        m.quad(p(-w1, 0.9, z1), p(-w1, y1, z1), p(-w0, y0, z0), p(-w0, 0.9, z0), glass, 40, 40, 0, KIND_PLAIN);
    }
    if bed {
        // The open load bed, with something in it.
        m.cube(Vec3::new(0.0, 0.985, -1.45), Vec3::new(1.5, 0.02, 1.6), 0.0, 0.0, 0x2c2a28, 220, 0, 0, KIND_PLAIN);
        m.cube(Vec3::new(-0.25, 1.14, -1.7), Vec3::new(0.8, 0.4, 0.7), 0.15, 0.0, 0x8a7052, 230, 0, 0, KIND_WOOD);
    }
    let nose = b.0 + 0.01;
    for s in [-1.0f32, 1.0] {
        m.cube(Vec3::new(s * 0.58, 0.62, nose), Vec3::new(0.28, 0.13, 0.05), 0.0, 0.0, 0xe8e4d4, 50, 60, 30, KIND_PLAIN);
        m.cube(Vec3::new(s * 0.62, 0.68, a.0 - 0.01), Vec3::new(0.22, 0.13, 0.05), 0.0, 0.0, 0xa02c20, 70, 20, 20, KIND_PLAIN);
        for z in if bed { [-1.5f32, 1.45] } else { [-1.28, 1.28] } {
            wheel(&mut m, s * 0.76, z, 0.34, tyre);
        }
    }
    m.cube(Vec3::new(0.0, 0.42, nose), Vec3::new(1.5, 0.16, 0.12), 0.0, 0.0, 0x3a3c3e, 170, 60, 0, KIND_PLAIN);
    m.cube(Vec3::new(0.0, 0.42, a.0), Vec3::new(1.5, 0.16, 0.12), 0.0, 0.0, 0x3a3c3e, 170, 60, 0, KIND_PLAIN);
    m
}

pub fn wheel(m: &mut Mesh, x: f32, z: f32, r: f32, col: u32) {
    let at = |a: f32, r: f32, x: f32| Vec3::new(x, 0.34 + a.sin() * r, z + a.cos() * r);
    let (i, o) = (x - x.signum() * 0.1, x + x.signum() * 0.12);
    for k in 0..9 {
        let (a, b) = (k as f32 / 9.0 * TAU, (k + 1) as f32 / 9.0 * TAU);
        let (q, hub) = ([at(a, r, i), at(b, r, i), at(b, r, o), at(a, r, o)], [Vec3::new(o, 0.34, z), at(a, r, o), at(b, r, o)]);
        let cap = [Vec3::new(o * 1.01, 0.34, z), at(a, r * 0.55, o * 1.01), at(b, r * 0.55, o * 1.01)];
        if x > 0.0 {
            m.quad(q[1], q[0], q[3], q[2], col, 230, 0, 0, KIND_PLAIN);
            m.tri(hub[0], hub[2], hub[1], col, 230, KIND_PLAIN);
            m.tri(cap[0], cap[2], cap[1], 0x8a8e92, 90, KIND_PLAIN);
        } else {
            m.quad(q[0], q[1], q[2], q[3], col, 230, 0, 0, KIND_PLAIN);
            m.tri(hub[0], hub[1], hub[2], col, 230, KIND_PLAIN);
            m.tri(cap[0], cap[1], cap[2], 0x8a8e92, 90, KIND_PLAIN);
        }
    }
}

/// A round bale of straw on its side: rolled up in the ends, held by a net.
fn bale() -> Mesh {
    let mut m = Mesh::default();
    const N: usize = 18;
    let at = |k: usize, r: f32, x: f32| {
        let a = k as f32 / N as f32 * TAU;
        // It has settled on the ground a little.
        Vec3::new(x, (0.7 + a.sin() * r).max(0.02), a.cos() * r)
    };
    let mut face = |p: [Vec3; 4], n: [Vec3; 4], c: [u32; 2], flip: bool| {
        let v = [0, 1, 2, 3].map(|i| m.vert(p[i], n[i], c[i / 2], 245, 0, 0, [0.0, 0.0], KIND_PLAIN));
        m.i.extend(if flip { [v[0], v[2], v[1], v[0], v[3], v[2]] } else { [v[0], v[1], v[2], v[0], v[2], v[3]] });
    };
    let side = [(-0.62, 0.67, 0xb89a60), (-0.54, 0.735, 0xcaac74), (-0.2, 0.75, 0xc2a46c), (0.2, 0.745, 0xceb07a), (0.54, 0.735, 0xc6a870), (0.62, 0.67, 0xb89a60)];
    for k in 0..N {
        let round = |k: usize| at(k, 1.0, 0.0) - Vec3::Y * 0.7;
        // Straw never lies even: some lengths are paler.
        let worn = |c: u32| if dice(k, 1) < 0.4 { c - 0x0c0c0a } else { c };
        for w in side.windows(2) {
            let ((x0, r0, c0), (x1, r1, c1)) = (w[0], w[1]);
            let (c0, c1) = (worn(c0), worn(c1));
            let (a, b) = (round(k), round(k + 1));
            face([at(k, r0, x0), at(k + 1, r0, x0), at(k + 1, r1, x1), at(k, r1, x1)], [a, b, b, a], [c0, c1], true);
        }
        for s in [-1.0f32, 1.0] {
            let rings = [(0.0, 0x8a6e3e), (0.17, 0xd0b27a), (0.2, 0x8c7040), (0.36, 0xd2b47c), (0.39, 0x90743f), (0.54, 0xd0b27a), (0.57, 0x947844), (0.68, 0xc8aa72)];
            for w in rings.windows(2) {
                let ((r0, c0), (r1, c1)) = (w[0], w[1]);
                let n = Vec3::X * s;
                // A spiral, not rings: each turn starts where the last one ended.
                let turn = |k: usize, r: f32| at(k, if (0.1..0.6).contains(&r) { r + 0.19 * (k as f32 / N as f32 - 0.5) } else { r }, 0.62 * s);
                face([turn(k, r0), turn(k + 1, r0), turn(k + 1, r1), turn(k, r1)], [n; 4], [c0, c1], s < 0.0);
            }
        }
    }
    // Loose straw round its foot.
    for k in 0..5 {
        let a = k as f32 * 1.26 + 0.4;
        m.pad(Vec3::new(a.cos() * 0.75, 0.03, a.sin() * 0.85), 0.9, 0.9, a * 2.0, 0.05, UV_WEED, 0xc0a468, (0.8, 1.0), 0);
    }
    m
}

/// A hull, bow to +z, through ribs of (z, half width at the rail, at the
/// keel, height of the rail, of the keel): outside, inside and rail colours.
pub fn hull(m: &mut Mesh, ribs: &[[f32; 5]], out: (u32, u8), inside: (u32, u8), rim: (u32, u8)) {
    for s in ribs.windows(2) {
        let ([z0, w0, b0, h0, y0], [z1, w1, b1, h1, y1]) = (s[0], s[1]);
        for s in [-1.0f32, 1.0] {
            let p = |w: f32, y: f32, z: f32| Vec3::new(w * s, y, z);
            let q = [p(b0, y0, z0), p(w0, h0, z0), p(w1, h1, z1), p(b1, y1, z1)];
            let i = [p(b0 * 0.9, y0 + 0.08, z0), p(w0 * 0.93, h0, z0), p(w1 * 0.93, h1, z1), p(b1 * 0.9, y1 + 0.08, z1)];
            let r = [p(w0 * 0.93, h0 + 0.01, z0), p(w0 * 1.03, h0 + 0.01, z0), p(w1 * 1.03, h1 + 0.01, z1), p(w1 * 0.93, h1 + 0.01, z1)];
            for (v, (c, kind), flip) in [(q, out, false), (i, inside, true), (r, rim, true)] {
                if (s > 0.0) != flip { m.quad(v[0], v[1], v[2], v[3], c, 190, 0, 0, kind) } else { m.quad(v[0], v[3], v[2], v[1], c, 190, 0, 0, kind) }
            }
        }
        m.quad(Vec3::new(-b0, y0 + 0.1, z0), Vec3::new(-b1, y1 + 0.1, z1), Vec3::new(b1, y1 + 0.1, z1), Vec3::new(b0, y0 + 0.1, z0), 0x7c6246, 230, 0, 0, KIND_WOOD);
    }
}

/// An open wooden fishing boat, bow to +z, resting on the sand.
fn boat() -> Mesh {
    let mut m = Mesh::default();
    let ribs = [[-2.3, 0.62, 0.42, 0.78, 0.05], [-1.2, 0.86, 0.56, 0.72, 0.05], [0.3, 0.9, 0.58, 0.74, 0.05], [1.6, 0.6, 0.3, 0.88, 0.12], [2.6, 0.05, 0.03, 1.15, 0.35]];
    let out_c = 0x3f7f8c;
    hull(&mut m, &ribs, (out_c, KIND_PLAIN), (0x9a7a54, KIND_WOOD), (0xd8cdb4, KIND_WOOD));
    m.cube(Vec3::new(0.0, 0.4, -2.29), Vec3::new(1.1, 0.72, 0.08), 0.0, 0.0, out_c, 190, 0, 0, KIND_PLAIN);
    for z in [-1.3f32, 0.1, 1.2] {
        m.cube(Vec3::new(0.0, 0.6, z), Vec3::new(1.45 - z.abs() * 0.12, 0.05, 0.3), 0.0, 0.0, 0xa88a62, 225, 0, 0, KIND_WOOD);
    }
    m.cube(Vec3::new(0.25, 0.68, -0.4), Vec3::new(0.09, 0.05, 2.9), 0.1, 0.03, 0xb49a70, 225, 0, 0, KIND_WOOD);
    m.cyl(-0.2, -1.75, 0.15, 0.5, 0.3, 0.2, 7, 0x5c7a6a, 240, 0, KIND_FABRIC);
    m
}

/// A sloop lying at her mooring with the sail stowed, afloat at y = 0.
fn yacht(paint: u32, cover: u32) -> Mesh {
    let mut m = Mesh::default();
    let ribs = [[-3.6, 0.78, 0.5, 0.78, -0.12], [-2.0, 1.08, 0.7, 0.76, -0.3], [0.2, 1.2, 0.72, 0.8, -0.35], [2.2, 0.8, 0.34, 0.9, -0.25], [3.9, 0.05, 0.03, 1.04, 0.0]];
    hull(&mut m, &ribs, (paint, KIND_PLAIN), (0xd8d4c8, KIND_PLAIN), (0xeceae2, KIND_PLAIN));
    m.quad(Vec3::new(-0.78, 0.78, -3.6), Vec3::new(0.78, 0.78, -3.6), Vec3::new(0.5, -0.12, -3.6), Vec3::new(-0.5, -0.12, -3.6), paint, 190, 0, 0, KIND_PLAIN);
    // Teak deck round a sunk cockpit, and a low coach roof with dark ports.
    for s in ribs.windows(2) {
        let ([z0, w0, _, h0, _], [z1, w1, _, h1, _]) = (s[0], s[1]);
        let y = |h: f32| if z1 < -1.9 { 0.42 } else { h - 0.04 };
        m.quad(Vec3::new(-w0 * 0.93, y(h0), z0), Vec3::new(-w1 * 0.93, y(h1), z1), Vec3::new(w1 * 0.93, y(h1), z1), Vec3::new(w0 * 0.93, y(h0), z0), 0xa98a62, 225, 0, 0, KIND_WOOD);
    }
    m.cube(Vec3::new(0.0, 0.94, 0.0), Vec3::new(1.3, 0.42, 3.5), 0.0, 0.0, 0xe6e4dc, 170, 0, 0, KIND_PLAIN);
    m.cube(Vec3::new(0.0, 0.97, 0.05), Vec3::new(1.34, 0.16, 2.7), 0.0, 0.0, 0x1c2430, 50, 0, 0, KIND_PLAIN);
    m.cyl(0.0, 0.75, 0.9, 9.4, 0.075, 0.045, 6, 0xc9ccce, 90, 150, KIND_STEEL);
    m.cube(Vec3::new(0.0, 1.95, -0.95), Vec3::new(0.26, 0.34, 3.3), 0.0, 0.0, cover, 235, 0, 0, KIND_FABRIC);
    m.cube(Vec3::new(0.0, 5.9, 0.75), Vec3::new(1.5, 0.05, 0.05), 0.0, 0.0, 0xc9ccce, 90, 150, 0, KIND_STEEL);
    m
}

/// A small cabin cruiser, afloat at y = 0.
fn cruiser() -> Mesh {
    let mut m = Mesh::default();
    let ribs = [[-2.7, 0.98, 0.75, 0.72, -0.1], [-1.0, 1.06, 0.8, 0.76, -0.2], [0.8, 0.98, 0.6, 0.86, -0.2], [2.2, 0.55, 0.25, 0.98, -0.05], [3.0, 0.06, 0.03, 1.08, 0.15]];
    hull(&mut m, &ribs, (0xe8e6de, KIND_PLAIN), (0xcfcabb, KIND_PLAIN), (0x2d4a66, KIND_PLAIN));
    m.quad(Vec3::new(-0.98, 0.72, -2.7), Vec3::new(0.98, 0.72, -2.7), Vec3::new(0.75, -0.1, -2.7), Vec3::new(-0.75, -0.1, -2.7), 0xe8e6de, 190, 0, 0, KIND_PLAIN);
    m.quad(Vec3::new(-0.9, 0.45, -2.7), Vec3::new(-0.98, 0.45, 0.0), Vec3::new(0.98, 0.45, 0.0), Vec3::new(0.9, 0.45, -2.7), 0xa98a62, 225, 0, 0, KIND_WOOD);
    m.quad(Vec3::new(-0.96, 0.8, 0.0), Vec3::new(-0.05, 1.04, 2.9), Vec3::new(0.05, 1.04, 2.9), Vec3::new(0.96, 0.8, 0.0), 0xe8e6de, 180, 0, 0, KIND_PLAIN);
    m.cube(Vec3::new(0.0, 1.2, 0.35), Vec3::new(1.45, 0.75, 1.5), 0.0, 0.0, 0x1c2430, 50, 0, 0, KIND_PLAIN);
    m.cube(Vec3::new(0.0, 1.62, 0.2), Vec3::new(1.6, 0.1, 2.0), 0.0, 0.0, 0xf0eee6, 170, 0, 0, KIND_PLAIN);
    m.cyl(0.0, -0.4, 1.6, 2.5, 0.04, 0.03, 5, 0xc9ccce, 90, 150, KIND_STEEL);
    m
}

/// A channel buoy: float, lattice reduced to a tapering cage, lantern.
fn buoy(col: u32) -> Mesh {
    let mut m = Mesh::default();
    m.cyl(0.0, 0.0, -0.3, 0.45, 0.72, 0.78, 10, col, 170, 0, KIND_STEEL);
    for k in 0..4 {
        let (s, c) = (k as f32 * TAU / 4.0 + 0.4).sin_cos();
        m.cyl(c * 0.4, s * 0.4, 0.4, 2.0, 0.05, 0.05, 4, col, 170, 0, KIND_STEEL);
    }
    m.cyl(0.0, 0.0, 1.35, 1.75, 0.46, 0.46, 8, col, 170, 0, KIND_STEEL);
    m.cyl(0.0, 0.0, 2.0, 2.1, 0.5, 0.42, 8, col, 170, 0, KIND_STEEL);
    m.cyl(0.0, 0.0, 2.1, 2.45, 0.14, 0.12, 6, 0xe6e8e4, 60, 0, KIND_PLAIN);
    m
}

/// Three rows of leafy plants, 3 m along x.
fn greens() -> Mesh {
    let mut m = Mesh::default();
    for i in 0..15 {
        let (x, z) = (((i % 5) as f32 - 2.0) * 0.6 + dice(i, 1) * 0.2 - 0.1, (i / 5) as f32 - 1.0 + dice(i, 2) * 0.14 - 0.07);
        let col = [0x6f863c, 0x7d9148, 0x66803a][i % 3];
        m.pad(Vec3::new(x, 0.16, z), 0.98, 0.98, i as f32 * 2.4, 0.12, UV_BIG, col, (0.6, 0.6), 40);
        m.pad(Vec3::new(x + 0.1, 0.36 + dice(i, 3) * 0.12, z), 0.8, 0.8, i as f32 * 1.7, 0.1 + dice(i, 4) * 0.3, UV_SMALL, col, (1.0, 1.1), 90);
    }
    m
}

/// Reeds standing in the shallows, some with brown heads.
fn reeds() -> Mesh {
    let mut m = Mesh::default();
    for k in 0..6 {
        let a = k as f32 * 2.4;
        let r = 0.1 + 0.42 * (k as f32 / 6.0).sqrt();
        m.leaf_card(Vec3::new(a.cos() * r, -0.3, a.sin() * r), 0.95, 1.75 + (k % 3) as f32 * 0.22, a * 1.7, 0.16, 0.0, UV_GRASS, [0x8a8a4c, 0x74803f, 0x9a925a][k % 3], 150);
    }
    for k in 0..5 {
        let a = k as f32 * 2.1 + 0.7;
        let (x, z, y) = (a.cos() * 0.34, a.sin() * 0.34, 1.25 + (k % 3) as f32 * 0.16);
        m.cyl(x, z, y, y + 0.24, 0.035, 0.03, 5, 0x5a3f28, 230, 0, KIND_PLAIN);
    }
    m
}

/// Lily pads flat on the water, a flower on one or two.
fn lily() -> Mesh {
    let mut m = Mesh::default();
    for k in 0..7 {
        let a = k as f32 * 2.4 + 0.4;
        let r = 0.62 * (k as f32).sqrt();
        let c = Vec3::new(a.cos() * r, (k % 3) as f32 * 0.004, a.sin() * r);
        let s = 0.24 + (k * 5 % 4) as f32 * 0.05;
        let col = [0x5c7038, 0x6c7c40, 0x4e6434, 0x7c8248][k % 4];
        // Round, with a slit to the stalk.
        let at = |j: usize| {
            let t = a * 3.0 + 0.2 + j as f32 / 7.0 * (TAU - 0.4);
            c + Vec3::new(t.cos() * s, 0.0, t.sin() * s)
        };
        for j in 0..7 {
            m.tri(c, at(j + 1), at(j), col, 90, KIND_PLAIN);
        }
        if k % 4 == 1 {
            for j in 0..5 {
                let t = j as f32 / 5.0 * TAU;
                let o = c + Vec3::new(0.05, 0.02, 0.04);
                let (p, q) = (Vec3::new(t.cos(), 0.0, t.sin()), Vec3::new((t + 1.0).cos(), 0.0, (t + 1.0).sin()));
                m.tri(o, o + q * 0.09 + Vec3::Y * 0.07, o + p * 0.09 + Vec3::Y * 0.07, 0xf0e6e2, 200, KIND_PLAIN);
            }
        }
    }
    m
}

/// Register procedural environment props into `assets3d::Models`.
pub fn add_models(out: &mut Models) {
    grass_patch(false).into_model(out, "env:grass_patch");
    grass_patch(true).into_model(out, "env:grass_tall");
    flowers(0xf4f0e2).into_model(out, "env:flowers_white");
    flowers(0xe8c850).into_model(out, "env:flowers_gold");
    flowers(0xa890d0).into_model(out, "env:flowers_violet");
    flowers(0xd8604a).into_model(out, "env:flowers_red");
    crop(0.78, [0xc2a860, 0xb49a55, 0xccb46c]).into_model(out, "env:crop");
    crop_side(0.78, 0xb49a55).into_model(out, "env:crop_side");
    maize().into_model(out, "env:corn");
    hem(0.75, UV_WEED, [0xa8a24c, 0x7a8646, 0x929648]).into_model(out, "env:rape_hem");
    hem(0.7, UV_WEED, [0x8690a0, 0x74824e, 0x7c8a78]).into_model(out, "env:flax_hem");
    hem(1.15, UV_FERN, [0x7e8850, 0x727c48, 0x747e4a]).into_model(out, "env:corn_hem");
    hem(0.7, UV_WEED, [0xb8a460, 0xa09a5c, 0x8c9054]).into_model(out, "env:crop_hem");
    greens().into_model(out, "env:greens");
    blossom([0xc4b450, 0xbab04e, 0xaca84c]).into_model(out, "env:rape");
    blossom([0x8c9cd0, 0x808fc0, 0x96a0c8]).into_model(out, "env:flax");
    reeds().into_model(out, "env:reeds");
    lily().into_model(out, "env:lily");
    car(0xd8d6cc, false).into_model(out, "env:car_white");
    car(0x8c3228, false).into_model(out, "env:car_red");
    car(0x3f5f7c, false).into_model(out, "env:car_blue");
    car(0xa89a80, true).into_model(out, "env:pickup");
    bale().into_model(out, "env:bale");
    stubble().into_model(out, "env:stubble");
    boat().into_model(out, "env:boat");
    yacht(0xeae8e0, 0x24405e).into_model(out, "env:yacht");
    yacht(0x22384e, 0x8c3228).into_model(out, "env:yacht_navy");
    cruiser().into_model(out, "env:cruiser");
    buoy(0xb0281e).into_model(out, "env:buoy_red");
    buoy(0x1f7a42).into_model(out, "env:buoy_green");
    fern_cluster().into_model(out, "env:fern_cluster");
    woodpile().into_model(out, "env:woodpile");
    fallen_log().into_model(out, "env:log");
    stump().into_model(out, "env:stump");
    streetlamp(false).into_model(out, "env:lamp");
    streetlamp(true).into_model(out, "env:lamp_lit");
    tree_pit().into_model(out, "env:tree_pit");
    utility_pole().into_model(out, "env:pole");
    guardrail().into_model(out, "env:guardrail");
    jersey_barrier().into_model(out, "env:barrier");
    mast().into_model(out, "env:mast");
    gate(0x9a948a, 0x6c7074, 0xb0ab9f).into_model(out, "env:gate");
    gate(0xb09a72, 0x9c8a68, 0xb8a47c).into_model(out, "env:gate_tan");
    gate(0xd4d2c8, 0x4c6a50, 0x5f7f64).into_model(out, "env:gate_east");
    load(0x4e5a40).into_model(out, "env:load");
    load(0xa8946c).into_model(out, "env:load_tan");
    drums(0x4c5842).into_model(out, "env:drums");
    drums(0x9c8860).into_model(out, "env:drums_tan");
    genset(0x4c5842).into_model(out, "env:genset");
    genset(0xac986e).into_model(out, "env:genset_tan");
    boxed(0x55624a).into_model(out, "env:box");
    boxed(0xb09c74).into_model(out, "env:box_tan");
    reel().into_model(out, "env:reel");
    slabs().into_model(out, "env:slabs");
    island().into_model(out, "env:island");
    snow_stake().into_model(out, "env:snow_stake");
    power_wire().into_model(out, "env:wire");
    cable(0xa8442c).into_model(out, "env:cable_gg");
    cable(0x9aa2a8).into_model(out, "env:cable_bay");
    cable(0x2c2f26).into_model(out, "env:rope");
    bulb().into_model(out, "env:bulb");
    fence_wood().into_model(out, "env:fence_wood");
    wall_adobe().into_model(out, "env:wall_adobe");
    wall_stone().into_model(out, "env:wall_stone");
    sandbags().into_model(out, "env:sandbags");
    market_stall().into_model(out, "env:market_stall");
    crates_and_barrels().into_model(out, "env:crates");
}
