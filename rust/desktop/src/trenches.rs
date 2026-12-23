//! Trench lines (`faultline_core::Trench`), drawn the way trenches are
//! dug on the Ukrainian front today: one continuous narrow trench that
//! zigzags across the front between firing bays, with the spoil thrown up
//! on the enemy side. The models are built here in code, not exported from
//! the browser game. Each stage adds to the one before:
//!
//! 1. the zigzag trench, its firing bays and front parapet;
//! 2. plank and wattle revetment along the trench walls, and a log-roofed
//!    dugout behind the line;
//! 3. sandbagged parapets at the firing bays;
//! 4. a belt of razor wire well out in front, wrapping the flanks;
//! 5. camouflage nets over the bays, the dugout and stretches of trench.
use glam::{Mat4, Vec3};
use serde_json::Value;

use crate::assets3d::{Model, ModelVertex, Models, Part};

pub const PIT: &str = "dig:pit";
pub const LINK: &str = "dig:link";
pub const WATTLE: &str = "dig:wattle";
pub const BAGS: &str = "dig:bags";
pub const WIRE: &str = "dig:wire";
pub const NET: &str = "dig:net";
pub const SPOIL: &str = "dig:spoil";
pub const REVET: &str = "dig:revet";
pub const BAGROW: &str = "dig:bagrow";
pub const DUGOUT: &str = "dig:dugout";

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
        out.list.push(Model { parts: vec![part], first: first_part, meta: Value::Null, top, foot: [0.0; 3], radius });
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

/// The spoil bank on the enemy side of a trench run, one unit long along z.
fn spoil() -> Mesh {
    let mut m = Mesh::default();
    m.berm(Vec3::new(0.0, 0.0, -0.55), Vec3::new(0.0, 0.0, 0.55), 1.0, 0.36, EARTH);
    m
}

/// Revetment lining both trench walls, one unit long along z: planks held
/// by posts on one side, woven wattle on the other.
fn revet() -> Mesh {
    let mut m = Mesh::default();
    for side in [-1.0f32, 1.0] {
        let x = side * 0.36;
        for row in 0..3 {
            let y = 0.05 + row as f32 * 0.1;
            let col = if side < 0.0 { if row % 2 == 0 { WEAVE } else { STAKE } } else { 0x4c3a24 };
            m.cube(Vec3::new(x, y, 0.0), Vec3::new(0.05, 0.08, 1.0), 0.0, 0.0, col, 235, 0);
        }
        for z in [-0.45f32, 0.0, 0.45] {
            m.cube(Vec3::new(x, 0.16, z), Vec3::new(0.07, 0.42, 0.07), 0.0, 0.0, STAKE, 230, 0);
        }
    }
    m
}

/// Two courses of sandbags, 1.8 m along x.
fn bagrow() -> Mesh {
    let mut m = Mesh::default();
    for course in 0..2 {
        let n = if course == 0 { 6 } else { 5 };
        for k in 0..n {
            let x = -0.75 + (k as f32 + if course == 0 { 0.0 } else { 0.5 }) * 0.3;
            let p = Vec3::new(x, 0.3 + course as f32 * 0.13, 0.0);
            let col = if (k + course) % 3 == 0 { BAG_DARK } else { BAG };
            m.cube(p, Vec3::new(0.29, 0.1, 0.2), 0.0, 0.0, col, 245, 0);
            m.cube(p + Vec3::Y * 0.05, Vec3::new(0.23, 0.05, 0.15), 0.0, 0.0, col, 245, 0);
        }
    }
    m
}

/// A dugout: a low earth mound roofed with logs, its entrance facing +z
/// (toward the trench).
fn dugout() -> Mesh {
    let mut m = Mesh::default();
    for k in 0..8 {
        let x = -1.05 + k as f32 * 0.3;
        m.cube(Vec3::new(x, 0.32, 0.0), Vec3::new(0.24, 0.2, 2.2), 0.0, 0.0, if k % 2 == 0 { STAKE } else { 0x3a2a1a }, 230, 0);
    }
    m.berm(Vec3::new(-1.3, 0.0, -1.0), Vec3::new(-1.3, 0.0, 1.0), 0.9, 0.42, EARTH);
    m.berm(Vec3::new(1.3, 0.0, -1.0), Vec3::new(1.3, 0.0, 1.0), 0.9, 0.42, EARTH);
    m.berm(Vec3::new(-1.3, 0.0, -1.1), Vec3::new(1.3, 0.0, -1.1), 0.8, 0.42, EARTH);
    // Earth over the logs, and the dark doorway.
    m.cube(Vec3::new(0.0, 0.46, -0.1), Vec3::new(2.3, 0.12, 1.8), 0.0, 0.0, EARTH, 250, 0);
    m.quad(Vec3::new(-0.35, 0.02, 1.12), Vec3::new(0.35, 0.02, 1.12), Vec3::new(0.35, 0.38, 1.12), Vec3::new(-0.35, 0.38, 1.12), EARTH_DARK, 250, 0);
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
    spoil().into_model(out, SPOIL);
    revet().into_model(out, REVET);
    bagrow().into_model(out, BAGROW);
    dugout().into_model(out, DUGOUT);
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
    // A straight piece from a to b (yaw along it, z scaled to its length).
    let piece = |a: Vec3, b: Vec3, extra: f32| {
        let d = b - a;
        let len = (d.x * d.x + d.z * d.z).sqrt();
        let mid = (a + b) * 0.5;
        (Mat4::from_translation(mid) * Mat4::from_rotation_y(d.x.atan2(d.z)) * Mat4::from_scale(Vec3::new(1.0, 1.0, len + extra)), mid)
    };
    let pts: Vec<Vec3> = slots.iter().map(|s| at(s.0, s.1)).collect();
    // The line runs on past both end positions.
    let lat = (pts[pts.len() - 1] - pts[0]).with_y(0.0).normalize_or(Vec3::X);
    let mut line = vec![at(pts[0].x - lat.x * 1.6, pts[0].z - lat.z * 1.6)];
    line.extend(pts.iter().copied());
    let last = pts[pts.len() - 1];
    line.push(at(last.x + lat.x * 1.6, last.z + lat.z * 1.6));
    for (k, w) in line.windows(2).enumerate() {
        let (m, mid) = piece(w[0], w[1], 0.5);
        out.push((LINK, m));
        let spoil = Mat4::from_translation(at(mid.x + f.x * 0.85, mid.z + f.z * 0.85))
            * Mat4::from_rotation_y((w[1] - w[0]).x.atan2((w[1] - w[0]).z))
            * Mat4::from_scale(Vec3::new(1.0, 1.0, (w[1] - w[0]).with_y(0.0).length() + 0.4));
        out.push((SPOIL, spoil));
        if stage >= 2 {
            out.push((REVET, m));
        }
        if stage >= 5 && k % 2 == 1 {
            out.push((NET, Mat4::from_translation(mid) * Mat4::from_rotation_y(face + 0.3 * (k as f32 % 3.0 - 1.0))));
        }
    }
    let (cx, cz) = (pts.iter().map(|p| p.x).sum::<f32>() / pts.len() as f32, pts.iter().map(|p| p.z).sum::<f32>() / pts.len() as f32);
    let ahead = |p: Vec3| (p.x - cx) * f.x + (p.z - cz) * f.z > 0.0;
    for p in &pts {
        let turn = Mat4::from_translation(*p) * Mat4::from_rotation_y(face);
        out.push((PIT, turn * Mat4::from_scale(Vec3::splat(0.72))));
        if ahead(*p) {
            if stage >= 3 {
                out.push((BAGROW, turn * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.95))));
            }
            if stage >= 5 {
                out.push((NET, turn * Mat4::from_scale(Vec3::new(0.8, 0.9, 0.8))));
            }
        }
    }
    // Dugout behind the middle of the line, joined to it by a short run.
    if stage >= 2 {
        let back = pts.iter().enumerate().filter(|(_, p)| !ahead(**p)).min_by(|a, b| {
            let da = (a.1.x - cx).powi(2) + (a.1.z - cz).powi(2);
            let db = (b.1.x - cx).powi(2) + (b.1.z - cz).powi(2);
            da.total_cmp(&db)
        });
        if let Some((_, p)) = back {
            let d = at(p.x - f.x * 3.6, p.z - f.z * 3.6);
            out.push((LINK, piece(*p, d, 0.0).0));
            out.push((DUGOUT, Mat4::from_translation(d - f * 0.9) * Mat4::from_rotation_y(face)));
            if stage >= 5 {
                out.push((NET, Mat4::from_translation(d - f * 0.9) * Mat4::from_rotation_y(face + 0.5)));
            }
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
