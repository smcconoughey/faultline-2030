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
/// Runs whose rear wall is open at the end or at the start, where the way
/// back to the dugout leaves them.
const RUN_END: &str = "dig:run-end";
const RUN_START: &str = "dig:run-start";
const REVET_END: &str = "dig:revet-end";
const REVET_START: &str = "dig:revet-start";
pub const CAP: &str = "dig:cap";
pub const CLODS: &str = "dig:clods";
pub const WIRE: &str = "dig:wire";
pub const WIRE_END: &str = "dig:wire_end";
pub const NET: &str = "dig:net";
pub const REVET: &str = "dig:revet";
pub const BAGROW: &str = "dig:bagrow";
pub const DUGOUT: &str = "dig:dugout";

// Shares of the map's own soil, which tints them.
const TOPSOIL: u32 = 0x8c8c8c;
const SUBSOIL: u32 = 0xb4b4b4;
/// Trodden dry, and pale: most of it lies in shadow, where it would look like
/// a bottomless crack.
const FLOOR: u32 = 0xb0b0b0;
const STAKE: u32 = 0x2e2014;
const WEAVE: u32 = 0x5a4226;
const BAG: u32 = 0x8a7c5b;
const BAG_DARK: u32 = 0x74684b;
const STEEL: u32 = 0xbfc3bf;
const PICKET: u32 = 0x6a5644;
const NET_A: u32 = 0x262d17;
const NET_B: u32 = 0x3a361e;
const NET_C: u32 = 0x1a2112;

/// One model's triangles while it is being built.
#[derive(Default)]
pub(crate) struct Mesh {
    pub(crate) v: Vec<ModelVertex>,
    i: Vec<u32>,
}

impl Mesh {
    pub(crate) fn vert(&mut self, p: Vec3, n: Vec3, col: u32, rough: u8, metal: u8) -> u32 {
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
    pub(crate) fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: u32, rough: u8, metal: u8) {
        let n = (b - a).cross(d - a);
        let k = [a, b, c, d].map(|p| self.vert(p, n, col, rough, metal));
        self.i.extend([k[0], k[1], k[2], k[0], k[2], k[3]]);
    }

    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, col: u32) {
        let n = (b - a).cross(c - a);
        let k = [a, b, c].map(|p| self.vert(p, n, col, 250, 0));
        self.i.extend(k);
    }

    pub(crate) fn face(&mut self, i: [u32; 6]) {
        self.i.extend(i);
    }

    pub(crate) fn quad2(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: u32, rough: u8) {
        self.quad(a, b, c, d, col, rough, 0);
        self.quad(d, c, b, a, col, rough, 0);
    }

    /// A box of size `s` centred at `c`, turned `yaw` about y then `tilt`
    /// about its own x axis.
    pub(crate) fn cube(&mut self, c: Vec3, s: Vec3, yaw: f32, tilt: f32, col: u32, rough: u8, metal: u8) {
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

    /// A length of wire, three-sided. Too fine to cast more than a trace of
    /// a shadow (`fs_shadow`).
    pub(crate) fn strand(&mut self, a: Vec3, b: Vec3, r: f32, col: u32) {
        let d = (b - a).normalize_or(Vec3::X);
        let x = d.cross(if d.y.abs() > 0.8 { Vec3::X } else { Vec3::Y }).normalize_or(Vec3::Z);
        let y = d.cross(x);
        let first = self.v.len() as u32;
        for p in [a, b] {
            for k in 0..3 {
                let (s, c) = (k as f32 * std::f32::consts::TAU / 3.0).sin_cos();
                let n = x * c + y * s;
                self.vert(p + n * r, n, col, 150, 60);
            }
        }
        for v in &mut self.v[first as usize..] {
            v.kind[1] = 1;
        }
        for k in 0..3 {
            let (p, q) = (first + k, first + (k + 1) % 3);
            self.i.extend([p, q, q + 3, p, q + 3, p + 3]);
        }
    }

    pub(crate) fn into_model(self, out: &mut Models, id: &str) {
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

/// Razor wire: two metres of loose coil along x with a picket knocked in by
/// hand. At `tail` it runs out toward +x, lower and wider spaced.
fn wire(tail: bool) -> Mesh {
    let mut m = Mesh::default();
    let turns = 4;
    let steps = turns * 9;
    let at = |k: usize| {
        let t = k as f32 / steps as f32;
        let a = t * turns as f32 * std::f32::consts::TAU;
        // Bunched here, stretched there, sagging between the pickets.
        let loose = (t * std::f32::consts::PI).sin();
        let r = if tail { 0.32 * (1.0 - 0.8 * t * t) } else { 0.32 + 0.045 * (t * 17.0).sin() * loose };
        let x = -1.0 + 2.0 * (t + 0.05 * (t * 12.6).sin() * loose);
        Vec3::new(x + 0.12 * a.sin(), (r * (0.92 + a.cos())).max(0.01), a.sin() * r * 1.15 + 0.07 * (t * 7.0).sin() * loose)
    };
    for k in 0..steps {
        m.strand(at(k), at(k + 1), 0.022, STEEL);
    }
    let (x, lean, tilt) = if tail { (-0.7, 0.2, -0.14) } else { (0.12, -0.13, 0.17) };
    let turn = Mat4::from_translation(Vec3::new(x, -0.1, 0.0)) * Mat4::from_rotation_z(lean) * Mat4::from_rotation_x(tilt);
    let first = m.v.len();
    m.cube(Vec3::new(0.0, 0.42, 0.0), Vec3::new(0.06, 0.88, 0.06), 0.0, 0.0, PICKET, 190, 30);
    for v in &mut m.v[first..] {
        v.pos = turn.transform_point3(Vec3::from(v.pos)).to_array();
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
/// The rear wall (-x) stands from `rear.0` to `rear.1`.
fn run(rear: (f32, f32)) -> Mesh {
    let mut m = Mesh::default();
    let n = 9;
    // Rough walls, true at both ends where the next run joins.
    let rough = |k: usize, row: u32, side: u32| if k == 0 || k == n { 0.0 } else { (hash(k as u32 * 31 + row * 7 + side) - 0.5) * 0.12 };
    for (side, s) in [(0u32, -1.0f32), (1, 1.0)] {
        let (from, to) = if s < 0.0 { rear } else { (-0.5, 0.5) };
        let z = |k: usize| from + (to - from) * k as f32 / n as f32;
        for r in 0..2 {
            for k in 0..n {
                let p = |k: usize, r: usize| Vec3::new(s * (WALL[r].0 + rough(k, r as u32, side)), WALL[r].1, z(k));
                let col = if r == 0 { TOPSOIL } else { SUBSOIL };
                let q = [p(k, r), p(k, r + 1), p(k + 1, r + 1), p(k + 1, r)];
                if s > 0.0 { m.quad(q[0], q[1], q[2], q[3], col, 250, 0) } else { m.quad(q[3], q[2], q[1], q[0], col, 250, 0) }
            }
        }
    }
    m.quad(Vec3::new(-1.1, -0.98, -0.5), Vec3::new(-1.1, -0.98, 0.5), Vec3::new(1.1, -0.98, 0.5), Vec3::new(1.1, -0.98, -0.5), FLOOR, 240, 0);
    m
}

/// Section of an earth wall: how far out and how deep. Its top runs well out
/// under the turf, or the sky would show below the lip.
const WALL: [(f32, f32); 3] = [(1.62, -0.14), (1.08, -0.36), (0.86, -1.0)];

/// The end of a line: the last of the floor and the wall round it.
fn cap() -> Mesh {
    let mut m = Mesh::default();
    let at = |k: usize, r: f32, y: f32| {
        let a = (k as f32 / 8.0 - 0.5) * std::f32::consts::PI;
        Vec3::new(a.sin() * r, y, a.cos() * r)
    };
    for (w, col) in WALL.windows(2).zip([TOPSOIL, SUBSOIL]) {
        let ((r0, y0), (r1, y1)) = (w[0], w[1]);
        for k in 0..8 {
            m.quad(at(k + 1, r0, y0), at(k + 1, r1, y1), at(k, r1, y1), at(k, r0, y0), col, 250, 0);
        }
        // Reaching back a little into the run it closes.
        for s in [-1.0f32, 1.0] {
            let q = |r: f32, y: f32, z: f32| Vec3::new(s * (r + 0.01), y, z);
            if s > 0.0 { m.quad(q(r0, y0, -0.5), q(r1, y1, -0.5), q(r1, y1, 0.0), q(r0, y0, 0.0), col, 250, 0) } else { m.quad(q(r0, y0, 0.0), q(r1, y1, 0.0), q(r1, y1, -0.5), q(r0, y0, -0.5), col, 250, 0) }
        }
    }
    for k in 0..8 {
        m.tri(Vec3::new(0.0, -0.97, 0.0), at(k, 1.0, -0.97), at(k + 1, 1.0, -0.97), FLOOR);
    }
    // Back under the run, which ends on a slant.
    m.quad(Vec3::new(-1.0, -0.97, -0.8), Vec3::new(-1.0, -0.97, 0.0), Vec3::new(1.0, -0.97, 0.0), Vec3::new(1.0, -0.97, -0.8), FLOOR, 240, 0);
    m
}

/// Lumps lying about on the spoil, over three metres along x.
fn clods() -> Mesh {
    let mut m = Mesh::default();
    for k in 0..13u32 {
        let h = |i: u32| hash(k * 8 + i);
        let size = 0.02 + 0.07 * h(0) * h(0);
        let c = Vec3::new((h(1) - 0.5) * 3.0, -size * 0.1, (h(2) + h(3) - 1.0) * 0.95);
        let turn = Mat4::from_translation(c) * Mat4::from_rotation_y(h(4) * 6.3) * Mat4::from_scale(Vec3::new(size * (1.0 + 0.9 * h(5)), size * 0.6, size));
        let col = if h(6) < 0.5 { 0x949494 } else { 0xa0a0a0 };
        let first = m.v.len() as u32;
        for (y, r) in [(-0.4f32, 1.0f32), (0.35, 0.95), (0.85, 0.5)] {
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0;
                let r = r * (0.6 + 0.7 * hash(k * 29 + i + (y * 20.0) as u32));
                let p = Vec3::new(a.sin() * r, y, a.cos() * r);
                m.vert(turn.transform_point3(p), turn.transform_vector3(p * 0.6) + Vec3::Y * size, col, 255, 0);
            }
        }
        for row in 0..2 {
            for i in 0..6 {
                let (a, b) = (first + row * 6 + i, first + row * 6 + (i + 1) % 6);
                m.i.extend([a, b, b + 6, a, b + 6, a + 6]);
            }
        }
        for i in 1..5 {
            m.i.extend([first + 12, first + 12 + i, first + 13 + i]);
        }
    }
    m
}

/// Revetment lining both walls, one unit long along z and one deep: planks
/// held by posts on the front, woven wattle on the rear (from `rear.0` to
/// `rear.1`), duckboards between.
fn revet(rear: (f32, f32)) -> Mesh {
    let mut m = Mesh::default();
    for side in [-1.0f32, 1.0] {
        let x = side * 0.7;
        let (from, to) = if side < 0.0 { rear } else { (-0.5, 0.5) };
        for row in 0..6 {
            let y = -0.06 - row as f32 * 0.15;
            let col = if side < 0.0 { if row % 2 == 0 { WEAVE } else { 0x453320 } } else { 0x6b5538 };
            m.cube(Vec3::new(x, y, (from + to) * 0.5), Vec3::new(0.05, 0.13, to - from), 0.0, 0.0, col, 235, 0);
        }
        for (k, z) in [-0.42f32, -0.14, 0.14, 0.42].into_iter().enumerate().filter(|(_, z)| *z > from && *z < to) {
            m.cube(Vec3::new(x - side * 0.05, -0.42, z), Vec3::new(0.08, 1.06 + 0.1 * hash(k as u32 + 3), 0.025), 0.0, 0.0, STAKE, 230, 0);
        }
    }
    for k in 0..12 {
        let z = (k as f32 + 0.5) / 12.0 - 0.5;
        m.cube(Vec3::new(0.0, -0.93, z), Vec3::new(0.62, 0.03, 0.055), (hash(k) - 0.5) * 0.05, 0.0, if k % 3 == 0 { 0x7c6a4e } else { 0x927d5c }, 240, 0);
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
    for (rear, a, b) in [((-0.5, 0.5), RUN, REVET), ((-0.5, 0.2), RUN_END, REVET_END), ((-0.2, 0.5), RUN_START, REVET_START)] {
        run(rear).into_model(out, a);
        revet(rear).into_model(out, b);
    }
    cap().into_model(out, CAP);
    clods().into_model(out, CLODS);
    wire(false).into_model(out, WIRE);
    wire(true).into_model(out, WIRE_END);
    net().into_model(out, NET);
    bagrow().into_model(out, BAGROW);
    dugout().into_model(out, DUGOUT);
}

/// Whether a model is bare earth, taking the colour of the map's soil.
pub fn earthen(id: &str) -> bool {
    matches!(id, RUN | RUN_END | RUN_START | CAP | CLODS)
}

/// Every model of one trench line: (model, transform). `stage` 1..5,
/// `slots` the firing positions in order (metres), `front` toward the
/// enemy, `belt` the wire belt (metres), `ground` the terrain height, and
/// `paved` where no wire is put up.
pub fn layout(stage: u8, slots: &[(f32, f32)], front: (f32, f32), belt: &[(f32, f32)], ground: impl Fn(f32, f32) -> f32, paved: impl Fn(f32, f32) -> bool) -> Vec<(&'static str, Mat4)> {
    let mut out = Vec::new();
    if stage == 0 || slots.len() < 2 {
        return out;
    }
    let f = Vec3::new(front.0, 0.0, front.1).normalize_or(Vec3::Z);
    let face = f.x.atan2(f.z);
    let at = |x: f32, z: f32| Vec3::new(x, ground(x, z), z);
    let (_, deep, _, _) = crate::digs::size(stage);
    let mut line = crate::digs::line(stage, slots, (f.x, f.z));
    // Along the line with the enemy on the left, which is +x of each run.
    let (p, q) = (line.pts[0], line.pts[line.pts.len() - 1]);
    if (q.1 - p.1) * f.x - (q.0 - p.0) * f.z < 0.0 {
        line.pts.reverse();
    }
    // A run from a to b. Its ends are cut along `cut`, so that runs meeting
    // at an angle share a mitre: all as wide along it, whatever the angle.
    let piece = |a: Vec3, b: Vec3, cut: Vec3| {
        let d = b - a;
        let n = Vec3::new(d.z, 0.0, -d.x).normalize_or(Vec3::X);
        let x = cut * 1.16 * cut.dot(n).signum();
        Mat4::from_cols(x.extend(0.0), Vec3::new(0.0, deep, 0.0).extend(0.0), d.extend(0.0), ((a + b) * 0.5).extend(1.0))
    };
    let pts: Vec<Vec3> = line.pts.iter().map(|p| at(p.0, p.1)).collect();
    let way_back = line.run.and_then(|r| line.pts.iter().position(|p| *p == r[0]));
    for (k, w) in pts.windows(2).enumerate() {
        let m = piece(w[0], w[1], f);
        // Open where the way back leaves it.
        let (a, b) = match way_back {
            Some(at) if at == k + 1 => (RUN_END, REVET_END),
            Some(at) if at == k => (RUN_START, REVET_START),
            _ => (RUN, REVET),
        };
        out.push((a, m));
        if stage >= 2 {
            out.push((b, m));
        }
        let (d, mid) = (w[1] - w[0], (w[0] + w[1]) * 0.5);
        for side in [1.0f32, -1.0] {
            let c = mid + f * (1.55 * side) + d * (0.1 * side);
            let turn = (-d.z).atan2(d.x) + if (k + usize::from(side < 0.0)) % 2 == 0 { 0.0 } else { std::f32::consts::PI };
            out.push((CLODS, Mat4::from_translation(at(c.x, c.z) + Vec3::Y * crate::digs::heaped(&line, slots, (f.x, f.z), stage, (c.x, c.z))) * Mat4::from_rotation_y(turn)));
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
            let c = *p + f * 1.16;
            let up = crate::digs::heaped(&line, slots, (f.x, f.z), stage, (c.x, c.z)).max(0.12);
            out.push((BAGROW, turn * Mat4::from_translation(Vec3::new(0.0, up + 0.02, 1.16))));
        }
        if stage >= 5 {
            out.push((NET, turn * Mat4::from_scale(Vec3::new(0.8, 0.9, 0.8))));
        }
    }
    // Dugout behind the middle of the line, joined to it by a short run.
    if let Some([a, b]) = line.run {
        let (a, d) = (at(a.0, a.1), at(b.0, b.1));
        let side = Vec3::new(f.z, 0.0, -f.x);
        out.push((RUN, piece(a - f * 0.6, d - f * 0.8, side)));
        out.push((REVET, piece(a - f * 0.9, d - f * 0.35, side)));
        let place = Mat4::from_translation(d - f * 1.35) * Mat4::from_rotation_y(face);
        out.push((DUGOUT, place));
        out.push((CAP, end(d - f * 0.45, -f)));
        if stage >= 5 {
            out.push((NET, place * Mat4::from_rotation_y(0.5)));
        }
    }
    if stage >= 4 {
        for run in stretches(belt, paved) {
            let last = run.len() - 2;
            for (k, w) in run.windows(2).enumerate() {
                let (mut a, mut b) = (at(w[0].0, w[0].1), at(w[1].0, w[1].1));
                if k == 0 {
                    (a, b) = (b, a);
                }
                let d = b - a;
                let h = hash((a.x * 13.0 + b.z * 7.0) as i32 as u32) - 0.5;
                let along = Mat4::from_cols((d * 0.5).extend(0.0), (Vec3::Y * (1.0 + h * 0.3)).extend(0.0), Vec3::new(-d.z, 0.0, d.x).normalize_or(Vec3::Z).extend(0.0), ((a + b) * 0.5).extend(1.0));
                out.push((if k == 0 || k == last { WIRE_END } else { WIRE }, along));
            }
        }
    }
    out
}

/// Furthest from the belt that wire is drawn: men are caught within 1.8 m.
const STRAY: f32 = 1.6;

/// Wire as a section would string it along the belt: stretches of a few
/// metres, each bowed and set a little before or behind the last, sweeping
/// round the corners. Each comes as points about two metres apart.
fn stretches(belt: &[(f32, f32)], paved: impl Fn(f32, f32) -> bool) -> Vec<Vec<(f32, f32)>> {
    let mut out = Vec::new();
    if belt.len() < 2 {
        return out;
    }
    let to = |a: (f32, f32), b: (f32, f32), t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    let far = |a: (f32, f32), b: (f32, f32)| (b.0 - a.0).hypot(b.1 - a.1);
    // The belt with its corners swept round, in half-metre steps.
    let mut way = vec![belt[0]];
    for k in 1..belt.len() {
        let (a, p) = (belt[k - 1], belt[k]);
        let l = far(a, p).max(0.01);
        let next = belt.get(k + 1).map(|&b| (b, far(p, b).max(0.01)));
        let cut = next.map_or(0.0, |(_, m)| 6.0f32.min(l * 0.45).min(m * 0.45));
        let from = *way.last().unwrap_or(&a);
        let end = to(p, a, cut / l);
        let n = (far(from, end) / 0.5).ceil().max(1.0) as usize;
        way.extend((1..=n).map(|i| to(from, end, i as f32 / n as f32)));
        if let Some((b, m)) = next {
            let out = to(p, b, cut / m);
            way.extend((1..=18).map(|i| {
                let t = i as f32 / 18.0;
                to(to(end, p, t), to(p, out, t), t)
            }));
        }
    }
    let mut gone = vec![0.0f32];
    for w in way.windows(2) {
        gone.push(gone[gone.len() - 1] + far(w[0], w[1]));
    }
    let whole = gone[gone.len() - 1];
    // Place and direction, so far along.
    let spot = |s: f32| {
        let k = gone.partition_point(|g| *g < s).clamp(1, way.len() - 1);
        let (a, b, l) = (way[k - 1], way[k], (gone[k] - gone[k - 1]).max(1e-3));
        (to(a, b, ((s - gone[k - 1]) / l).clamp(0.0, 1.0)), ((b.0 - a.0) / l, (b.1 - a.1) / l))
    };
    let seed = (belt[0].0 * 7.0 + belt[0].1 * 3.0) as i32 as u32;
    let mut s = 0.0;
    for k in 0..200u32 {
        let h = |i: u32| hash(seed ^ (k * 9 + i));
        let mut len = 6.5 + 5.0 * h(0);
        if whole - s - len < 5.0 {
            len = whole - s;
        }
        if len < 4.0 {
            break;
        }
        let n = (len / 2.0).round().max(2.0);
        let set = (0.15 + 0.3 * h(1)) * if k % 2 == 0 { 1.0 } else { -1.0 };
        let bow = (h(2) - 0.5) * 1.3;
        let mut run: Vec<(f32, f32)> = Vec::new();
        for i in 0..=n as usize {
            let t = i as f32 / n;
            let (p, d) = spot(s + len * t);
            let side = set + bow * (t * std::f32::consts::PI).sin();
            let mut q = (p.0 - d.1 * side, p.1 + d.0 * side);
            let (e, v) = belt.windows(2).map(|w| crate::digs::off(q, w[0], w[1])).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((0.0, (0.0, 0.0)));
            if e > STRAY {
                let k = 1.0 - STRAY / e;
                q = (q.0 - v.0 * k, q.1 - v.1 * k);
            }
            // Traffic gets through where a road does.
            if paved(q.0, q.1) {
                out.push(std::mem::take(&mut run));
            } else {
                run.push(q);
            }
        }
        out.push(run);
        s += len + 0.4 + 1.2 * h(3);
    }
    out.retain(|r| r.len() > 2);
    out
}
