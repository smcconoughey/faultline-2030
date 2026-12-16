//! Dug-in infantry positions (`faultline_core::Dig`): the models are built
//! here in code, not exported from the browser game, and drawn around every
//! dug-in soldier. Each stage adds to the one before:
//!
//! 1. a foxhole with an earth parapet, linked to its neighbours by trench
//!    runs, so a group shows as one zig-zag trench line;
//! 2. woven wattle walls revetting the front;
//! 3. two courses of sandbags on the parapet;
//! 4. a coil of razor wire on pickets a few metres out;
//! 5. a camouflage net on poles over the position.
//!
//! Model frame: origin on the ground at the soldier, +z toward the front.
use glam::{Mat4, Vec3};
use serde_json::Value;

use crate::assets3d::{Model, ModelVertex, Models, Part};

pub const PIT: &str = "dig:pit";
pub const LINK: &str = "dig:link";
pub const WATTLE: &str = "dig:wattle";
pub const BAGS: &str = "dig:bags";
pub const WIRE: &str = "dig:wire";
pub const NET: &str = "dig:net";

const EARTH_DARK: u32 = 0x1c1610;
const EARTH: u32 = 0x4a3a28;
const EARTH_LIGHT: u32 = 0x56452f;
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

    /// An earth bank: trapezoid cross-section `w` wide at the foot, `h`
    /// high, from `a` to `b` on the ground.
    fn berm(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, col: u32) {
        let along = (b - a).normalize_or_zero();
        let side = Vec3::new(along.z, 0.0, -along.x);
        let (fo, to) = (side * (w * 0.5), side * (w * 0.18));
        let up = Vec3::Y * h;
        let (a0, a1, a2, a3) = (a - fo, a - to + up, a + to + up, a + fo);
        let (b0, b1, b2, b3) = (b - fo, b - to + up, b + to + up, b + fo);
        self.quad(a0, b0, b1, a1, col, 245, 0);
        self.quad(a1, b1, b2, a2, EARTH_LIGHT, 245, 0);
        self.quad(a2, b2, b3, a3, col, 245, 0);
        // End caps.
        self.quad(a0, a1, a2, a3, col, 245, 0);
        self.quad(b3, b2, b1, b0, col, 245, 0);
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
        out.list.push(Model { parts: vec![part], first: first_part, meta: Value::Null, top, radius });
    }
}

/// Foxhole: a dark scrape with a parapet round the front and sides.
fn pit() -> Mesh {
    let mut m = Mesh::default();
    let n = 14;
    let r = 1.0;
    for k in 0..n {
        let a0 = k as f32 / n as f32 * std::f32::consts::TAU;
        let a1 = (k + 1) as f32 / n as f32 * std::f32::consts::TAU;
        let p = |a: f32, r: f32| Vec3::new(a.sin() * r, 0.035, a.cos() * r);
        m.tri(Vec3::new(0.0, 0.035, 0.0), p(a0, r * 0.82), p(a1, r * 0.82), EARTH_DARK);
        // Parapet on the front two thirds, thrown-up spoil behind lower.
        let front = a0.cos() > -0.35;
        let p0 = Vec3::new(a0.sin() * r, 0.0, a0.cos() * r);
        let p1 = Vec3::new(a1.sin() * r, 0.0, a1.cos() * r);
        // Run each bank a little past its ends so the ring has no gaps.
        let (q0, q1) = (p0 + (p0 - p1) * 0.12, p1 + (p1 - p0) * 0.12);
        m.berm(q0, q1, 0.8, if front { 0.3 } else { 0.16 }, EARTH);
    }
    m
}

/// Trench run between two foxholes, one unit long along +z (scaled to fit).
fn link() -> Mesh {
    let mut m = Mesh::default();
    let (a, b) = (Vec3::new(0.0, 0.0, -0.5), Vec3::new(0.0, 0.0, 0.5));
    m.quad(Vec3::new(-0.38, 0.03, -0.5), Vec3::new(-0.38, 0.03, 0.5), Vec3::new(0.38, 0.03, 0.5), Vec3::new(0.38, 0.03, -0.5), EARTH_DARK, 250, 0);
    let s = Vec3::new(0.72, 0.0, 0.0);
    m.berm(a + s, b + s, 0.66, 0.24, EARTH);
    m.berm(a - s, b - s, 0.66, 0.2, EARTH);
    m
}

/// Woven wattle revetment along the front of the parapet.
fn wattle() -> Mesh {
    let mut m = Mesh::default();
    let z = 0.72;
    for k in 0..9 {
        let x = -1.0 + k as f32 * 0.25;
        let zz = z + 0.08 * (1.0 - x * x);
        m.cube(Vec3::new(x, 0.26, zz), Vec3::new(0.06, 0.6, 0.06), 0.0, 0.0, STAKE, 230, 0);
    }
    for row in 0..4 {
        let y = 0.08 + row as f32 * 0.12;
        let off = if row % 2 == 0 { 0.03 } else { -0.03 };
        for seg in 0..4 {
            let x = -0.75 + seg as f32 * 0.5;
            let zz = z + 0.08 * (1.0 - x * x) + off;
            m.cube(Vec3::new(x, y, zz), Vec3::new(0.52, 0.07, 0.05), -x * 0.16, 0.0, WEAVE, 235, 0);
        }
    }
    m
}

/// Two courses of sandbags on the parapet, wrapping round the sides.
fn bags() -> Mesh {
    let mut m = Mesh::default();
    let r = 1.12;
    for course in 0..2 {
        let y = 0.33 + course as f32 * 0.13;
        let n = if course == 0 { 8 } else { 7 };
        let span = 2.2;
        let step = span / 8.0;
        for k in 0..n {
            let a = -span / 2.0 + step * (k as f32 + if course == 0 { 0.5 } else { 1.0 });
            let p = Vec3::new(a.sin() * r, y, a.cos() * r);
            let col = if (k + course) % 3 == 0 { BAG_DARK } else { BAG };
            // A plump bag: a body and a rounded top.
            m.cube(p, Vec3::new(0.3, 0.1, 0.2), a, 0.0, col, 245, 0);
            m.cube(p + Vec3::Y * 0.05, Vec3::new(0.24, 0.05, 0.15), a, 0.0, col, 245, 0);
        }
    }
    m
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

/// Append the dig models to the exported ones.
pub fn add_models(out: &mut Models) {
    pit().into_model(out, PIT);
    link().into_model(out, LINK);
    wattle().into_model(out, WATTLE);
    bags().into_model(out, BAGS);
    wire().into_model(out, WIRE);
    net().into_model(out, NET);
}

/// Trench runs for a group of dug-in soldiers (x, z): a minimum spanning
/// tree over neighbours less than 6 m apart, so the foxholes join up into
/// one trench line without a lattice of crossing runs. Returns index pairs.
pub fn trench_runs(at: &[(f32, f32)]) -> Vec<(usize, usize)> {
    let n = at.len();
    let mut done = vec![false; n];
    let mut best: Vec<(f32, usize)> = vec![(f32::INFINITY, usize::MAX); n];
    let mut out = Vec::new();
    for start in 0..n {
        if done[start] {
            continue;
        }
        best[start] = (0.0, usize::MAX);
        loop {
            let Some(i) = (0..n).filter(|&i| !done[i] && best[i].0.is_finite()).min_by(|&a, &b| best[a].0.total_cmp(&best[b].0)) else {
                break;
            };
            done[i] = true;
            if best[i].1 != usize::MAX {
                out.push((best[i].1, i));
            }
            for j in 0..n {
                if !done[j] {
                    let d = (at[i].0 - at[j].0).hypot(at[i].1 - at[j].1);
                    if d < 6.0 && d < best[j].0 {
                        best[j] = (d, i);
                    }
                }
            }
        }
    }
    out
}

/// Where to draw the works of one dug-in soldier: (model, transform).
/// `me` is the soldier's ground position and stage; `friends` the other
/// dug-in soldiers of the same owner (x, z, ground y); `runs` the friends
/// to dig a trench run to.
pub fn layout(me: (f32, f32, f32, u8), heading: f32, friends: &[(f32, f32, f32)], runs: &[(f32, f32, f32)]) -> Vec<(&'static str, Mat4)> {
    let (x, z, y, stage) = me;
    let mut out = Vec::new();
    if stage == 0 {
        return out;
    }
    // Front: away from the middle of the group, or the way it faces.
    let near: Vec<&(f32, f32, f32)> = friends.iter().filter(|f| (f.0 - x).hypot(f.1 - z) < 11.0).collect();
    let (mut cx, mut cz) = (x, z);
    if !near.is_empty() {
        cx = (x + near.iter().map(|f| f.0).sum::<f32>()) / (near.len() + 1) as f32;
        cz = (z + near.iter().map(|f| f.1).sum::<f32>()) / (near.len() + 1) as f32;
    }
    let (ox, oz) = (x - cx, z - cz);
    let out_len = ox.hypot(oz);
    let yaw = if out_len > 1.2 { ox.atan2(oz) } else { heading };
    let at = Mat4::from_translation(Vec3::new(x, y, z)) * Mat4::from_rotation_y(yaw);
    out.push((PIT, at));
    for f in runs {
        let d = (f.0 - x).hypot(f.1 - z);
        if d > 1.6 {
            let mid = Vec3::new((x + f.0) * 0.5, (y + f.2) * 0.5, (z + f.1) * 0.5);
            let a = (f.0 - x).atan2(f.1 - z);
            out.push((LINK, Mat4::from_translation(mid) * Mat4::from_rotation_y(a) * Mat4::from_scale(Vec3::new(1.0, 1.0, (d - 1.4).max(0.2)))));
        }
    }
    if stage >= 2 {
        out.push((WATTLE, at));
    }
    if stage >= 3 {
        out.push((BAGS, at));
    }
    // Wire a few metres out in front of every soldier on the outside of
    // the group, so it forms a belt round the position.
    if stage >= 4 && (out_len > 1.2 || near.len() < 6) {
        out.push((WIRE, at * Mat4::from_translation(Vec3::new(0.0, 0.0, 4.2))));
    }
    if stage >= 5 {
        out.push((NET, at * Mat4::from_rotation_y((x * 1.7 + z) % 0.6 - 0.3)));
    }
    out
}
