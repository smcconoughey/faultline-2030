//! Trench lines (`faultline_core::Trench`), drawn the way trenches are
//! dug on the Ukrainian front today: one continuous narrow trench that
//! zigzags across the front between firing bays. The slot is cut out of the
//! ground and the spoil belongs to it (digs.rs); what stands in and on them
//! is built here in code, not exported from the browser game. Each stage
//! adds to the one before:
//!
//! 1. the zigzag trench, its firing bays and front parapet;
//! 2. plank and wattle revetment along the trench walls, duckboards, and a
//!    log-roofed dugout behind the line;
//! 3. sandbagged parapets at the firing bays;
//! 4. a belt of razor wire well out in front, wrapping the flanks;
//! 5. camouflage nets over the bays, the dugout and stretches of trench.
use glam::{Mat4, Vec3};
use serde_json::Value;

use crate::assets3d::{Model, ModelVertex, Models, Part};

pub const RUN: &str = "dig:run";
pub const CAP: &str = "dig:cap";
pub const CLODS: &str = "dig:clods";
pub const WIRE: &str = "dig:wire";
pub const NET: &str = "dig:net";
pub const REVET: &str = "dig:revet";
pub const BAGROW: &str = "dig:bagrow";
pub const DUGOUT: &str = "dig:dugout";

// Shares of the map's own soil, which tints them.
const TOPSOIL: u32 = 0x8c8c8c;
const SUBSOIL: u32 = 0xb4b4b4;
const FLOOR: u32 = 0x707070;
const STAKE: u32 = 0x2e2014;
const WEAVE: u32 = 0x5a4226;
const BAG: u32 = 0x5e5a38;
const BAG_DARK: u32 = 0x4a462a;
const STEEL: u32 = 0x5a5d60;
const NET_A: u32 = 0x262d17;
const NET_B: u32 = 0x3a361e;
const NET_C: u32 = 0x1a2112;

/// One model's triangles while it is being built.
#[derive(Default)]
struct Mesh {
    v: Vec<ModelVertex>,
    i: Vec<u32>,
}

impl Mesh {
    fn vert(&mut self, p: Vec3, n: Vec3, col: u32, rough: u8, metal: u8) -> u32 {
        let n = n.normalize_or_zero();
        let q = |x: f32| (x * 127.0).round().clamp(-127.0, 127.0) as i8;
        self.v.push(ModelVertex {
            pos: p.to_array(),
            nrm: [q(n.x), q(n.y), q(n.z), 0],
            col: [(col >> 16) as u8, (col >> 8) as u8, col as u8, rough],
            mat: [0, 0, metal, 0],
            uv: [0, 0],
            kind: [0, 0, 0, 0],
        });
        (self.v.len() - 1) as u32
    }

    /// A flat-shaded quad a-b-c-d (counter-clockwise seen from outside).
    fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: u32, rough: u8, metal: u8) {
        let n = (b - a).cross(d - a);
        let k = [a, b, c, d].map(|p| self.vert(p, n, col, rough, metal));
        self.i.extend([k[0], k[1], k[2], k[0], k[2], k[3]]);
    }

    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, col: u32) {
        let n = (b - a).cross(c - a);
        let k = [a, b, c].map(|p| self.vert(p, n, col, 250, 0));
        self.i.extend(k);
    }

    fn quad2(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: u32, rough: u8) {
        self.quad(a, b, c, d, col, rough, 0);
        self.quad(d, c, b, a, col, rough, 0);
    }

    /// A box of size `s` centred at `c`, turned `yaw` about y then `tilt`
    /// about its own x axis.
    fn cube(&mut self, c: Vec3, s: Vec3, yaw: f32, tilt: f32, col: u32, rough: u8, metal: u8) {
        let m = Mat4::from_translation(c) * Mat4::from_rotation_y(yaw) * Mat4::from_rotation_x(tilt);
        let h = s * 0.5;
        let p = |x: f32, y: f32, z: f32| m.transform_point3(Vec3::new(x * h.x, y * h.y, z * h.z));
        let f = |me: &mut Mesh, a, b, c, d| me.quad(a, b, c, d, col, rough, metal);
        f(self, p(-1., 1., -1.), p(-1., 1., 1.), p(1., 1., 1.), p(1., 1., -1.)); // top
        f(self, p(-1., -1., 1.), p(-1., -1., -1.), p(1., -1., -1.), p(1., -1., 1.)); // bottom
        f(self, p(-1., -1., 1.), p(1., -1., 1.), p(1., 1., 1.), p(-1., 1., 1.)); // +z
        f(self, p(1., -1., -1.), p(-1., -1., -1.), p(-1., 1., -1.), p(1., 1., -1.)); // -z
        f(self, p(1., -1., 1.), p(1., -1., -1.), p(1., 1., -1.), p(1., 1., 1.)); // +x
        f(self, p(-1., -1., -1.), p(-1., -1., 1.), p(-1., 1., 1.), p(-1., 1., -1.)); // -x
    }

    fn into_model(self, out: &mut Models, id: &str) {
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
        out.list.push(Model { parts: vec![part], first: first_part, meta: Value::Null, top, foot: [0.0; 3], radius });
    }
}

/// Razor wire: a concertina coil on two pickets, 3 m wide, along x.
fn wire() -> Mesh {
    let mut m = Mesh::default();
    let coil_r = 0.36;
    let rings = 22;
    for k in 0..rings {
        let x = -1.5 + k as f32 * 3.0 / (rings - 1) as f32;
        let lean = if k % 2 == 0 { 0.35 } else { -0.35 };
        let rot = Mat4::from_translation(Vec3::new(x, coil_r + 0.02, 0.0)) * Mat4::from_rotation_z(lean);
        let seg = 8;
        for s in 0..seg {
            let a0 = s as f32 / seg as f32 * std::f32::consts::TAU;
            let a1 = (s + 1) as f32 / seg as f32 * std::f32::consts::TAU;
            let p0 = rot.transform_point3(Vec3::new(0.0, a0.cos() * coil_r, a0.sin() * coil_r));
            let p1 = rot.transform_point3(Vec3::new(0.0, a1.cos() * coil_r, a1.sin() * coil_r));
            let mid = (p0 + p1) * 0.5;
            let d = p1 - p0;
            let len = d.length();
            let yaw = d.x.atan2(d.z);
            let tilt = -(d.y / len.max(1e-4)).asin();
            m.cube(mid, Vec3::new(0.022, 0.022, len + 0.01), yaw, tilt, STEEL, 90, 200);
        }
    }
    for x in [-1.45f32, 0.0, 1.45] {
        m.cube(Vec3::new(x, 0.45, -0.02), Vec3::new(0.05, 0.9, 0.05), 0.0, 0.08, STEEL, 120, 180);
    }
    m
}

/// Camouflage net sagging over four poles, 3 m across.
fn net() -> Mesh {
    let mut m = Mesh::default();
    let n = 6;
    let w = 2.3;
    let hgt = |x: f32, z: f32| 0.85 - 0.1 * (x * x + z * z) - 0.06 * ((x * 3.1).sin() * (z * 2.7).cos());
    let at = |i: usize, j: usize| {
        let x = -w / 2.0 + i as f32 * w / n as f32;
        let z = -w / 2.0 + j as f32 * w / n as f32;
        // Edges droop toward the ground.
        let edge = (x.abs().max(z.abs()) - 0.7).max(0.0) * 1.5;
        Vec3::new(x, hgt(x, z) - edge, z)
    };
    for i in 0..n {
        for j in 0..n {
            let col = [NET_A, NET_B, NET_C][(i * 7 + j * 5 + i * j) % 3];
            m.quad2(at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j), col, 250);
        }
    }
    for (x, z) in [(-0.65f32, -0.65f32), (0.65, -0.65), (-0.65, 0.65), (0.65, 0.65)] {
        m.cube(Vec3::new(x, 0.4, z), Vec3::new(0.04, 0.8, 0.04), 0.0, 0.0, STAKE, 230, 0);
    }
    // Brush tucked into the net.
    for k in 0..9 {
        let a = k as f32 * 2.4;
        let r = 0.2 + (k % 3) as f32 * 0.3;
        let (x, z) = (a.sin() * r, a.cos() * r);
        m.cube(Vec3::new(x, hgt(x, z) + 0.05, z), Vec3::new(0.3, 0.1, 0.22), a, 0.25, if k % 2 == 0 { NET_C } else { 0x4d5a2a }, 250, 0);
    }
    m
}

fn hash(k: u32) -> f32 {
    let x = k.wrapping_mul(0x9e37_79b1) ^ 0x5bd1_e995;
    let x = (x ^ (x >> 15)).wrapping_mul(0x85eb_ca6b);
    (x ^ (x >> 13)) as f32 / u32::MAX as f32
}

/// Earth walls and floor of a run, one unit long along z and one deep, wider
/// than the slot in the turf above so that its ragged edge always overhangs.
fn run() -> Mesh {
    let mut m = Mesh::default();
    let n = 7;
    let z = |k: usize| k as f32 / n as f32 - 0.5;
    // Rough walls, true at both ends where the next run joins.
    let rough = |k: usize, row: u32, side: u32| if k == 0 || k == n { 0.0 } else { (hash(k as u32 * 31 + row * 7 + side) - 0.5) * 0.12 };
    for (side, s) in [(0u32, -1.0f32), (1, 1.0)] {
        let rows = [(1.16, -0.02), (1.02, -0.3), (0.86, -1.0)];
        for r in 0..2 {
            for k in 0..n {
                let p = |k: usize, r: usize| Vec3::new(s * (rows[r].0 + rough(k, r as u32, side)), rows[r].1, z(k));
                let col = if r == 0 { TOPSOIL } else { SUBSOIL };
                let q = [p(k, r), p(k, r + 1), p(k + 1, r + 1), p(k + 1, r)];
                if s < 0.0 { m.quad(q[0], q[1], q[2], q[3], col, 250, 0) } else { m.quad(q[3], q[2], q[1], q[0], col, 250, 0) }
            }
        }
    }
    m.quad(Vec3::new(-1.0, -0.98, -0.5), Vec3::new(-1.0, -0.98, 0.5), Vec3::new(1.0, -0.98, 0.5), Vec3::new(1.0, -0.98, -0.5), FLOOR, 240, 0);
    m
}

/// The end of a line: the last of the floor and the wall round it.
fn cap() -> Mesh {
    let mut m = Mesh::default();
    let at = |k: usize, r: f32, y: f32| {
        let a = (k as f32 / 8.0 - 0.5) * std::f32::consts::PI;
        Vec3::new(a.sin() * r, y, a.cos() * r)
    };
    for k in 0..8 {
        for (r0, y0, r1, y1, col) in [(1.16, -0.02, 1.02, -0.3, TOPSOIL), (1.02, -0.3, 0.86, -1.0, SUBSOIL)] {
            m.quad(at(k + 1, r0, y0), at(k + 1, r1, y1), at(k, r1, y1), at(k, r0, y0), col, 250, 0);
        }
        m.tri(Vec3::new(0.0, -0.97, 0.0), at(k, 1.0, -0.97), at(k + 1, 1.0, -0.97), FLOOR);
    }
    // Reaching back a little into the run it closes.
    for s in [-1.0f32, 1.0] {
        for (r0, y0, r1, y1, col) in [(1.16, -0.02, 1.02, -0.3, TOPSOIL), (1.02, -0.3, 0.86, -1.0, SUBSOIL)] {
            let q = |r: f32, y: f32, z: f32| Vec3::new(s * (r + 0.01), y, z);
            if s < 0.0 { m.quad(q(r0, y0, -0.5), q(r1, y1, -0.5), q(r1, y1, 0.0), q(r0, y0, 0.0), col, 250, 0) } else { m.quad(q(r0, y0, 0.0), q(r1, y1, 0.0), q(r1, y1, -0.5), q(r0, y0, -0.5), col, 250, 0) }
        }
    }
    m
}

/// Lumps lying about on the spoil, over three metres along x.
fn clods() -> Mesh {
    let mut m = Mesh::default();
    for k in 0..34u32 {
        let h = |i: u32| hash(k * 8 + i);
        let size = 0.05 + 0.13 * h(0) * h(0);
        let c = Vec3::new((h(1) - 0.5) * 3.0, size * 0.25, (h(2) + h(3) - 1.0) * 0.95);
        let turn = Mat4::from_translation(c) * Mat4::from_euler(glam::EulerRot::YXZ, h(4) * 6.3, h(5) * 0.7, 0.3) * Mat4::from_scale(Vec3::new(size * 1.25, size * 0.8, size));
        // A rough five-sided lump.
        let ring: Vec<Vec3> = (0..5).map(|i| { let a = i as f32 * 1.2566; let r = 0.8 + 0.4 * hash(k * 13 + i); turn.transform_point3(Vec3::new(a.sin() * r, -0.1, a.cos() * r)) }).collect();
        let top = turn.transform_point3(Vec3::new(0.15, 0.9, 0.0));
        let col = if h(6) < 0.5 { TOPSOIL } else { SUBSOIL };
        for i in 0..5 {
            m.tri(ring[i], ring[(i + 1) % 5], top, col);
        }
    }
    m
}

/// Revetment lining both walls, one unit long along z and one deep: planks
/// held by posts on one side, woven wattle on the other, duckboards between.
fn revet() -> Mesh {
    let mut m = Mesh::default();
    for side in [-1.0f32, 1.0] {
        let x = side * 0.7;
        for row in 0..6 {
            let y = -0.06 - row as f32 * 0.15;
            let col = if side < 0.0 { if row % 2 == 0 { WEAVE } else { STAKE } } else { 0x4c3a24 };
            m.cube(Vec3::new(x, y, 0.0), Vec3::new(0.05, 0.13, 1.0), 0.0, 0.0, col, 235, 0);
        }
        for (k, z) in [-0.42f32, -0.14, 0.14, 0.42].into_iter().enumerate() {
            m.cube(Vec3::new(x - side * 0.05, -0.42, z), Vec3::new(0.08, 1.06 + 0.1 * hash(k as u32 + 3), 0.025), 0.0, 0.0, STAKE, 230, 0);
        }
    }
    for k in 0..12 {
        let z = (k as f32 + 0.5) / 12.0 - 0.5;
        m.cube(Vec3::new(0.0, -0.93, z), Vec3::new(0.62, 0.03, 0.055), (hash(k) - 0.5) * 0.05, 0.0, if k % 3 == 0 { 0x51432f } else { 0x5e4d36 }, 240, 0);
    }
    m
}

impl Mesh {
    /// A plump, sagging sandbag lying along x.
    fn bag(&mut self, c: Vec3, yaw: f32, long: f32, col: u32) {
        let at = Mat4::from_translation(c) * Mat4::from_rotation_y(yaw);
        // Rings along the bag, tied off at the ends.
        let rings = [(-0.5f32, 0.35f32), (-0.36, 0.92), (0.0, 1.0), (0.36, 0.92), (0.5, 0.35)];
        let sides = 7;
        let first = self.v.len() as u32;
        for (x, r) in rings {
            for k in 0..sides {
                let a = k as f32 / sides as f32 * std::f32::consts::TAU;
                let n = Vec3::new(x * 0.9, a.cos(), a.sin());
                let p = Vec3::new(x * long, a.cos() * 0.075 * r - 0.01 * (1.0 - r), a.sin() * 0.125 * r);
                self.vert(at.transform_point3(p), at.transform_vector3(n), col, 245, 0);
            }
        }
        for i in 0..4 {
            for k in 0..sides {
                let (a, b) = (first + i * sides + k, first + i * sides + (k + 1) % sides);
                self.i.extend([a, b, b + sides, a, b + sides, a + sides]);
            }
        }
    }
}

/// Three courses of sandbags along x on the crest of the parapet, bent round
/// a firing bay.
fn bagrow() -> Mesh {
    let mut m = Mesh::default();
    for course in 0..3u32 {
        let n = [7, 6, 4][course as usize];
        for k in 0..n {
            let u = (k as f32 - (n - 1) as f32 * 0.5) * 0.34;
            let j = |i: u32| hash(course * 40 + k * 3 + i) - 0.5;
            let p = Vec3::new(u, 0.06 + course as f32 * 0.12, 0.05 - u * u * 0.22 + j(0) * 0.05);
            m.bag(p, u * 0.42 + j(1) * 0.16, 0.36, if j(2) > 0.12 { BAG_DARK } else { BAG });
        }
    }
    m
}

/// A dugout: logs laid over a pit, their ends showing from under the earth
/// heaped on them, and the doorway facing +z (toward the trench).
fn dugout() -> Mesh {
    let mut m = Mesh::default();
    for k in 0..8u32 {
        let x = -1.05 + k as f32 * 0.3;
        m.cube(Vec3::new(x, 0.4, 0.42 + 0.16 * (hash(k) - 0.5)), Vec3::new(0.24, 0.2, 1.5), 0.0, 0.0, if k % 2 == 0 { STAKE } else { 0x3a2a1a }, 230, 0);
    }
    m.cube(Vec3::new(0.0, 0.24, 1.02), Vec3::new(2.3, 0.16, 0.16), 0.0, 0.0, 0x3a2a1a, 230, 0);
    for x in [-0.52f32, 0.52] {
        m.cube(Vec3::new(x, -0.3, 1.02), Vec3::new(0.14, 1.2, 0.14), 0.0, 0.0, STAKE, 230, 0);
    }
    m.quad(Vec3::new(-0.5, -1.0, 0.95), Vec3::new(0.5, -1.0, 0.95), Vec3::new(0.5, 0.2, 0.95), Vec3::new(-0.5, 0.2, 0.95), 0x120e0a, 250, 0);
    m
}

/// Append the dig models to the exported ones.
pub fn add_models(out: &mut Models) {
    run().into_model(out, RUN);
    cap().into_model(out, CAP);
    clods().into_model(out, CLODS);
    wire().into_model(out, WIRE);
    net().into_model(out, NET);
    revet().into_model(out, REVET);
    bagrow().into_model(out, BAGROW);
    dugout().into_model(out, DUGOUT);
}

/// Whether a model is bare earth, taking the colour of the map's soil.
pub fn earthen(id: &str) -> bool {
    matches!(id, RUN | CAP | CLODS)
}

/// Every model of one trench line: (model, transform). `stage` 1..5,
/// `slots` the firing positions in order (metres), `front` toward the
/// enemy, `belt` the wire belt (metres), `ground` the terrain height.
pub fn layout(stage: u8, slots: &[(f32, f32)], front: (f32, f32), belt: &[(f32, f32)], ground: impl Fn(f32, f32) -> f32) -> Vec<(&'static str, Mat4)> {
    let mut out = Vec::new();
    if stage == 0 || slots.len() < 2 {
        return out;
    }
    let f = Vec3::new(front.0, 0.0, front.1).normalize_or(Vec3::Z);
    let face = f.x.atan2(f.z);
    let at = |x: f32, z: f32| Vec3::new(x, ground(x, z), z);
    let (_, deep, heap, _) = crate::digs::size(stage);
    let line = crate::digs::line(stage, slots, (f.x, f.z));
    // A run from a to b. Its ends are cut along `cut`, so that runs meeting
    // at an angle share a mitre.
    let piece = |a: Vec3, b: Vec3, cut: Vec3| {
        let d = b - a;
        let n = Vec3::new(d.z, 0.0, -d.x).normalize_or(Vec3::X);
        let x = cut * (1.0 / cut.dot(n).abs().max(0.3)) * cut.dot(n).signum();
        Mat4::from_cols(x.extend(0.0), Vec3::new(0.0, deep, 0.0).extend(0.0), d.extend(0.0), ((a + b) * 0.5).extend(1.0))
    };
    let pts: Vec<Vec3> = line.pts.iter().map(|p| at(p.0, p.1)).collect();
    for (k, w) in pts.windows(2).enumerate() {
        let m = piece(w[0], w[1], f);
        out.push((RUN, m));
        if stage >= 2 {
            out.push((REVET, m));
        }
        let (d, mid) = (w[1] - w[0], (w[0] + w[1]) * 0.5);
        for (side, high) in [(1.0f32, 0.62), (-1.0, 0.34)] {
            let c = mid + f * (1.55 * side) + d * (0.1 * side);
            let turn = (-d.z).atan2(d.x) + if (k + usize::from(side < 0.0)) % 2 == 0 { 0.0 } else { std::f32::consts::PI };
            out.push((CLODS, Mat4::from_translation(at(c.x, c.z) + Vec3::Y * heap * high) * Mat4::from_rotation_y(turn)));
        }
        if stage >= 5 && k % 2 == 1 {
            out.push((NET, Mat4::from_translation(mid) * Mat4::from_rotation_y(face + 0.3 * (k as f32 % 3.0 - 1.0))));
        }
    }
    let end = |p: Vec3, away: Vec3| Mat4::from_translation(p) * Mat4::from_rotation_y(away.x.atan2(away.z)) * Mat4::from_scale(Vec3::new(1.0, deep, 1.0));
    let n = pts.len();
    out.push((CAP, end(pts[0], pts[0] - pts[1])));
    out.push((CAP, end(pts[n - 1], pts[n - 1] - pts[n - 2])));
    let mid = pts[1..n - 1].iter().sum::<Vec3>() / (n - 2) as f32;
    for p in &pts[1..n - 1] {
        if (*p - mid).dot(f) <= 0.0 {
            continue;
        }
        let turn = Mat4::from_translation(*p) * Mat4::from_rotation_y(face);
        if stage >= 3 {
            out.push((BAGROW, turn * Mat4::from_translation(Vec3::new(0.0, heap * 0.45, 1.12))));
        }
        if stage >= 5 {
            out.push((NET, turn * Mat4::from_scale(Vec3::new(0.8, 0.9, 0.8))));
        }
    }
    // Dugout behind the middle of the line, joined to it by a short run.
    if let Some([a, b]) = line.run {
        let (a, d) = (at(a.0, a.1), at(b.0, b.1));
        let side = Vec3::new(f.z, 0.0, -f.x);
        out.push((RUN, piece(a - f * 0.7, d - f * 0.8, side)));
        out.push((REVET, piece(a - f * 0.9, d - f * 0.35, side)));
        let place = Mat4::from_translation(d - f * 1.35) * Mat4::from_rotation_y(face);
        out.push((DUGOUT, place));
        if stage >= 5 {
            out.push((NET, place * Mat4::from_rotation_y(0.5)));
        }
    }
    // Wire belt: coils on pickets all along it.
    if stage >= 4 {
        for w in belt.windows(2) {
            let (a, b) = (Vec3::new(w[0].0, 0.0, w[0].1), Vec3::new(w[1].0, 0.0, w[1].1));
            let d = b - a;
            let len = d.length();
            let n = (len / 3.0).ceil().max(1.0) as usize;
            let yaw = (-d.z).atan2(d.x);
            for k in 0..n {
                let c = a + d * ((k as f32 + 0.5) / n as f32);
                out.push((WIRE, Mat4::from_translation(at(c.x, c.z)) * Mat4::from_rotation_y(yaw) * Mat4::from_scale(Vec3::new(len / n as f32 / 3.0, 1.0, 1.0))));
            }
        }
    }
    out
}
