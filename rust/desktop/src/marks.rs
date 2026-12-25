//! What a map is known by, seen from afar: wind turbines, the wheel excavator
//! in the mine, an iron meteorite, a freighter in the dock, a wreck on the
//! reef, tracking dishes, a headframe, a memorial. Maps name them
//! under `marks` (src/maps.js). Also what stands along the water where it is
//! built up: quay walls round the docks and the ways off the bridges.
use crate::assets3d::{Models, World, RAMP};
use crate::props::{hull, Mesh};
use crate::roadside::Prop;
use glam::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const PLAIN: u8 = 0;
const STEEL: u8 = 3;
const CONCRETE: u8 = 5;
const TIN: u8 = 6;
const WOOD: u8 = 8;
/// Old paint, rust breaking through it (`WORN` in shader.wgsl).
const WORN: u8 = 25;
/// Height of a turbine's hub, and of a quay over the water.
const HUB: f32 = 25.0;
const QUAY: f32 = 2.3;

pub fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A square bar from one point to another.
pub fn beam(m: &mut Mesh, a: Vec3, b: Vec3, t: f32, col: u32) {
    let z = (b - a).normalize_or(Vec3::Z);
    let x = if z.y.abs() > 0.95 { Vec3::X } else { Vec3::Y.cross(z).normalize() } * t * 0.5;
    let y = z.cross(x).normalize() * t * 0.5;
    let p = |e: Vec3, sx: f32, sy: f32| e + x * sx + y * sy;
    for [(ax, ay), (bx, by)] in [[(-1.0, 1.0), (1.0, 1.0)], [(1.0, 1.0), (1.0, -1.0)], [(1.0, -1.0), (-1.0, -1.0)], [(-1.0, -1.0), (-1.0, 1.0)]] {
        m.quad(p(a, ax, ay), p(b, ax, ay), p(b, bx, by), p(a, bx, by), col, 170, 40, 0, WORN);
    }
}

/// A lattice girder `w` wide and `h` high in `n` bays, its middle on the line.
pub fn truss(m: &mut Mesh, a: Vec3, b: Vec3, w: f32, h: f32, n: usize, col: u32) {
    let z = (b - a).normalize_or(Vec3::Z);
    let x = Vec3::Y.cross(z).normalize_or(Vec3::X) * w * 0.5;
    let y = z.cross(x).normalize() * h * 0.5;
    let at = |k: usize, sx: f32, sy: f32| a + (b - a) * (k as f32 / n as f32) + x * sx + y * sy;
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        beam(m, at(0, sx, sy), at(n, sx, sy), 0.3, col);
    }
    for k in 0..n {
        let up = if k % 2 == 0 { 1.0 } else { -1.0 };
        for sx in [-1.0, 1.0] {
            beam(m, at(k, sx, -up), at(k + 1, sx, up), 0.18, col);
        }
        beam(m, at(k, -up, 1.0), at(k + 1, up, 1.0), 0.16, col);
    }
}

fn turbine() -> Mesh {
    let mut m = Mesh::default();
    m.cyl(0.0, 0.0, -1.5, 0.35, 2.3, 2.1, 20, 0xa8a59c, 220, 0, CONCRETE);
    m.cyl(0.0, 0.0, 0.35, HUB - 0.8, 0.95, 0.55, 24, 0xe4e6e4, 130, 20, PLAIN);
    m.cube(v(0.0, 1.35, 0.93), v(0.7, 1.6, 0.12), 0.0, 0.0, 0x6d7478, 160, 40, 0, PLAIN);
    m.cube(v(0.0, HUB, -0.9), v(1.5, 1.5, 4.4), 0.0, 0.0, 0xe4e6e4, 130, 20, 0, PLAIN);
    m.cube(v(0.0, HUB + 0.82, -1.9), v(1.1, 0.16, 1.7), 0.0, 0.0, 0x9aa0a2, 150, 40, 0, PLAIN);
    m.cube(v(0.0, HUB + 1.05, -2.8), v(0.22, 0.32, 0.22), 0.0, 0.0, 0xd8301e, 90, 0, 170, PLAIN);
    m
}

/// Three blades on their hub, turning about z.
fn rotor() -> Mesh {
    let mut m = Mesh::default();
    let (n, col) = (12, 0xe4e6e4);
    for k in 0..n {
        let (a, b) = (k as f32 / n as f32 * TAU, (k + 1) as f32 / n as f32 * TAU);
        let ring = |t: f32, r: f32, z: f32| v(t.cos() * r, t.sin() * r, z);
        m.quad(ring(a, 0.72, -0.5), ring(b, 0.72, -0.5), ring(b, 0.62, 0.5), ring(a, 0.62, 0.5), col, 130, 20, 0, PLAIN);
        m.tri(ring(a, 0.62, 0.5), ring(b, 0.62, 0.5), v(0.0, 0.0, 1.15), col, 130, PLAIN);
    }
    for k in 0..3 {
        let turn = Quat::from_rotation_z(k as f32 * TAU / 3.0);
        // Along the blade: (metres out, chord, thickness, twist).
        let ribs = [(0.5, 0.55, 0.5, 0.35), (2.2, 1.35, 0.3, 0.3), (6.0, 0.95, 0.17, 0.12), (9.5, 0.6, 0.1, 0.04), (11.8, 0.18, 0.05, 0.0)];
        let sec = |(r, c, t, tw): (f32, f32, f32, f32)| {
            let (s, co) = f32::sin_cos(tw);
            [(-0.3 * c, 0.0), (0.1 * c, t * 0.5), (0.7 * c, 0.0), (0.1 * c, -t * 0.5)].map(|(x, z)| turn * v(x * co - z * s, r, x * s + z * co))
        };
        for w in ribs.windows(2) {
            let (a, b) = (sec(w[0]), sec(w[1]));
            for i in 0..4 {
                let j = (i + 1) % 4;
                m.quad(a[i], b[i], b[j], a[j], if w[1].0 > 11.0 { 0xc8402e } else { col }, 130, 20, 0, PLAIN);
            }
        }
    }
    m
}

/// A bucket-wheel excavator, wheel to +x, standing on its three crawlers.
fn excavator() -> Mesh {
    let mut m = Mesh::default();
    let (paint, dark, grey) = (0xc98a1e, 0x3a3936, 0x7c7e80);
    for (x, z) in [(4.6, -4.4), (4.6, 4.4), (-5.6, 0.0)] {
        for s in [-1.25f32, 1.25] {
            m.cube(v(x, 0.95, z + s), v(8.4, 1.3, 1.5), 0.0, 0.0, dark, 220, 60, 0, WORN);
            m.cube(v(x, 0.95, z + s), v(9.4, 0.8, 1.3), 0.0, 0.0, 0x4a4844, 220, 60, 0, WORN);
        }
        m.cube(v(x, 1.75, z), v(4.4, 0.9, 1.3), 0.0, 0.0, paint, 170, 40, 0, WORN);
        beam(&mut m, v(x, 2.1, z), v(0.0, 3.4, 0.0), 1.1, paint);
    }
    m.cyl(0.0, 0.0, 2.9, 4.3, 4.3, 4.3, 24, grey, 150, 90, STEEL);
    m.cube(v(-1.0, 5.2, 0.0), v(11.0, 1.7, 6.4), 0.0, 0.0, paint, 170, 40, 0, WORN);
    m.cube(v(-4.0, 7.4, 0.0), v(5.0, 2.8, 5.0), 0.0, 0.0, 0xd2ccba, 170, 20, 0, WORN);
    m.cube(v(-4.0, 7.7, 0.0), v(5.06, 0.8, 5.06), 0.0, 0.0, 0x1c2430, 60, 200, 0, PLAIN);
    // Mast, booms and the stays between them.
    let (tip, tail, top) = (v(23.0, 0.9, 0.0), v(-19.0, 9.6, 0.0), v(-1.0, 18.5, 0.0));
    for s in [-2.3f32, 2.3] {
        beam(&mut m, v(3.4, 6.0, s), top + v(0.0, 0.0, s * 0.45), 0.5, paint);
        beam(&mut m, v(-4.6, 6.0, s), top + v(0.0, 0.0, s * 0.45), 0.5, paint);
        beam(&mut m, v(1.4, 11.2, s * 0.8), v(-2.8, 11.2, s * 0.8), 0.3, paint);
        for t in [tip + v(-2.0, 1.2, s * 0.4), tip + v(-11.0, 1.0, s * 0.4), tail + v(1.5, 1.2, s * 0.4), tail + v(8.0, 0.8, s * 0.4)] {
            beam(&mut m, top + v(0.0, 0.0, s * 0.45), t, 0.14, 0x55575a);
        }
    }
    beam(&mut m, top + v(0.0, 0.0, -1.2), top + v(0.0, 0.0, 1.2), 0.5, paint);
    truss(&mut m, v(3.0, 6.0, 0.0), tip, 2.4, 2.2, 9, paint);
    truss(&mut m, v(-4.0, 6.6, 0.0), tail, 2.6, 2.0, 7, paint);
    m.cube(tail + v(-0.6, -0.2, 0.0), v(3.6, 3.0, 4.6), 0.0, 0.0, 0x8d8a82, 220, 0, 0, CONCRETE);
    // The belt along the boom, and the arm that lays the spoil down.
    beam(&mut m, v(3.0, 6.9, 0.0), tip + v(-3.0, 0.9, 0.0), 0.9, 0x2c2b29);
    truss(&mut m, v(-3.0, 4.6, 2.0), v(-13.0, 6.2, 13.5), 1.8, 1.5, 7, paint);
    beam(&mut m, v(-3.0, 5.4, 2.0), v(-13.0, 7.0, 13.5), 0.9, 0x2c2b29);
    m.cube(tip + v(-4.0, 0.2, 2.6), v(2.6, 2.2, 1.9), 0.0, 0.0, 0xd2ccba, 170, 20, 0, WORN);
    m.cube(tip + v(-3.6, 0.5, 2.62), v(2.0, 0.9, 1.94), 0.0, 0.0, 0x1c2430, 60, 200, 0, PLAIN);
    // The wheel: rims, spokes, buckets.
    let (n, r, c) = (24, 4.7, tip + v(1.6, -0.4, 0.0));
    let on = |k: usize, r: f32, z: f32| { let (s, co) = (k as f32 / n as f32 * TAU).sin_cos(); c + v(co * r, s * r, z) };
    for k in 0..n {
        for z in [-0.7f32, 0.7] {
            beam(&mut m, on(k, r, z), on(k + 1, r, z), 0.42, 0xb0741c);
            if k % 3 == 0 {
                beam(&mut m, on(k, r, z), c + v(0.0, 0.0, z * 0.6), 0.28, 0xb0741c);
            }
        }
        m.quad(on(k, r - 0.5, -0.7), on(k, r - 0.5, 0.7), on(k + 1, r - 0.5, 0.7), on(k + 1, r - 0.5, -0.7), 0x8a5c20, 200, 60, 0, WORN);
        m.quad(on(k, r - 0.5, -0.7), on(k + 1, r - 0.5, -0.7), on(k + 1, r - 0.5, 0.7), on(k, r - 0.5, 0.7), 0x8a5c20, 200, 60, 0, WORN);
        if k % 2 == 0 {
            let (a, d) = (on(k, r + 0.2, 0.0), (on(k + 1, r, 0.0) - on(k, r, 0.0)).normalize());
            let out = (a - c).normalize();
            beam(&mut m, a + out * 0.4 - d * 0.5, a + out * 0.4 + d * 0.5, 1.25, dark);
            beam(&mut m, a + out * 1.0 + d * 0.1, a + out * 1.0 + d * 0.8, 0.5, 0xb8b4aa);
        }
    }
    m.cube(c, v(1.3, 1.3, 2.2), 0.0, 0.0, grey, 150, 90, 0, STEEL);
    m
}

/// The iron that made the crater: a black block broken along flat faces, eaten
/// into hollows on its way down that meet in sharp ridges, rust where it is
/// rubbed. Pieces of it lie about, half in the ground.
fn meteor() -> Mesh {
    use crate::dressing::{hash, vnoise};
    let mut m = Mesh::default();
    let around = |n: usize, seed: u32| (0..n).map(move |k| {
        let y = 1.0 - 2.0 * (k as f32 + 0.5) / n as f32 + (hash(k as f32, 5.0, seed) - 0.5) * 0.12;
        let (s, c) = (k as f32 * 2.4 + hash(k as f32, 3.0, seed) * 0.9).sin_cos();
        let h = (1.0 - y * y).max(0.0).sqrt();
        (v(c * h, y, s * h).normalize(), hash(k as f32, 9.0, seed))
    });
    let faces: Vec<(Vec3, f32)> = around(13, 71).map(|(d, r)| (d, 0.78 + 0.26 * r)).collect();
    let hollows: Vec<(Vec3, f32)> = around(58, 75).map(|(d, r)| (d, 0.2 + 0.2 * r)).collect();
    let size = v(3.7, 2.8, 3.0);
    // How far out it reaches that way, and how deep in a hollow that is.
    let at = |d: Vec3| {
        let far = faces.iter().map(|(n, h)| (d.dot(*n) / h).max(0.0).powi(18)).sum::<f32>().powf(-1.0 / 18.0);
        let dent = hollows.iter().map(|(c, r)| (1.0 - d.distance_squared(*c) / (r * r)).max(0.0) * r).fold(0.0f32, f32::max);
        (d * size * (far - dent * 0.42), dent / 0.3)
    };
    let (dirs, tris) = crate::boulders::ball(16);
    let verts: Vec<(Vec3, Vec3, u32)> = dirs.iter().map(|&d| {
        let side = d.any_orthonormal_vector();
        let up = d.cross(side);
        let e = 0.02;
        let p = |q: Vec3| at(q.normalize()).0;
        let n = (p(d + side * e) - p(d - side * e)).cross(p(d + up * e) - p(d - up * e)).normalize();
        let n = n * n.dot(d).signum();
        let (q, dent) = at(d);
        let rust = ((vnoise(d.x * 2.6 + 7.0, d.z * 2.6 + d.y * 2.0, 74) - 0.42) * 3.0 + (1.0 - dent) * 0.35 - n.y * 0.2).clamp(0.0, 1.0);
        let k = (1.12 - 0.62 * dent.min(1.0)) * (0.62 + 0.38 * ((q.y + 1.2) / 3.0).clamp(0.0, 1.0));
        let c = |a: f32, b: f32| ((a + (b - a) * rust) * k).clamp(0.0, 255.0) as u32;
        (q + v(0.0, 0.55, 0.0), n, c(58.0, 128.0) << 16 | c(48.0, 70.0) << 8 | c(43.0, 42.0))
    }).collect();
    m.shell(&verts, &tris, 95, crate::boulders::STONE);
    for (k, (dir, r)) in around(11, 79).enumerate() {
        let (s, c) = (k as f32 * 2.4 + r).sin_cos();
        let (out, big) = (4.6 + 5.4 * hash(k as f32, 1.0, 80), 0.25 + 0.6 * r * r);
        // Up the side of its crater (`craters` in maps.js).
        let d = out / 7.5;
        let up = 0.9 * (-((d - 1.12) / 0.24).powi(2)).exp() + 1.5 * (1.0 - (1.0 - d * d).max(0.0).powi(2));
        let cuts: Vec<(Vec3, f32)> = around(9, 90 + k as u32).map(|(n, h)| (n, big * (0.55 + 0.5 * h))).collect();
        let tone = |_: Vec3, _: Vec3, edge: f32| if edge > 0.5 { 0x7a5238 } else if k % 3 == 0 { 0x6e4632 } else { 0x453c37 };
        crate::boulders::block(&mut m, &cuts, 0.08, 110, Quat::from_rotation_arc(Vec3::Y, dir), v(c * out, up + big * 0.2, s * out), tone);
    }
    m
}

/// A coaster at her berth, bow to +x, afloat at y = 0.
fn freighter() -> Mesh {
    let mut m = Mesh::default();
    let (red, blue) = (0x7c3426, 0x2f536e);
    let up = [[-24.0, 3.6, 3.4, 4.0, 0.7], [-20.0, 4.9, 4.7, 3.8, 0.7], [12.0, 5.0, 4.8, 3.8, 0.7], [18.0, 3.9, 3.2, 4.5, 0.7], [23.0, 1.7, 0.9, 5.3, 0.7], [25.5, 0.1, 0.05, 5.9, 1.0]];
    let low = up.map(|[z, _, b, _, y]| [z, b, b * 0.92, y, -1.6]);
    hull(&mut m, &up, (blue, WORN), (0x8f8d86, WORN), (0xd8d4c8, WORN));
    hull(&mut m, &low, (red, WORN), (red, WORN), (red, WORN));
    m.quad(v(-3.6, 4.0, -24.0), v(3.6, 4.0, -24.0), v(3.4, 0.7, -24.0), v(-3.4, 0.7, -24.0), blue, 170, 20, 0, WORN);
    m.quad(v(-3.4, 0.7, -24.0), v(3.4, 0.7, -24.0), v(3.0, -1.6, -24.0), v(-3.0, -1.6, -24.0), red, 170, 20, 0, WORN);
    for w in up.windows(2) {
        let ([z0, a, ..], [z1, b, ..]) = (w[0], w[1]);
        let y = |z: f32| if z > 17.0 { 4.0 } else { 3.1 };
        m.quad(v(-a * 0.95, y(z0), z0), v(-b * 0.95, y(z1), z1), v(b * 0.95, y(z1), z1), v(a * 0.95, y(z0), z0), 0x6a4038, 200, 10, 0, WORN);
    }
    // Bridge aft, funnel, masts, and what she carries.
    m.cube(v(0.0, 5.0, -19.6), v(8.2, 4.0, 5.0), 0.0, 0.0, 0xe6e3d8, 150, 0, 0, WORN);
    m.cube(v(0.0, 8.0, -19.2), v(9.6, 2.2, 3.8), 0.0, 0.0, 0xe6e3d8, 150, 0, 0, WORN);
    m.cube(v(0.0, 8.3, -19.0), v(9.7, 0.8, 3.86), 0.0, 0.0, 0x1c2430, 50, 200, 0, PLAIN);
    m.cube(v(0.0, 9.2, -19.2), v(9.0, 0.2, 3.4), 0.0, 0.0, 0x7b8488, 170, 0, 0, WORN);
    m.cube(v(0.0, 9.2, -22.6), v(2.2, 4.6, 1.8), 0.0, 0.0, 0x8f4032, 160, 0, 0, WORN);
    m.cube(v(0.0, 11.2, -22.6), v(2.24, 0.7, 1.84), 0.0, 0.0, 0x1f1f20, 200, 0, 0, WORN);
    m.cyl(0.0, -18.6, 9.2, 12.6, 0.14, 0.08, 6, 0xd8d4c8, 130, 60, STEEL);
    m.cyl(0.0, 20.5, 4.0, 9.0, 0.16, 0.08, 6, 0xd8d4c8, 130, 60, STEEL);
    // Hatches under the boxes, a deck crane amidships, a boat on the poop.
    for bay in 0..4 {
        m.cube(v(0.0, 3.15, -12.4 + bay as f32 * 7.4), v(8.5, 0.5, 7.0), 0.0, 0.0, 0x5a5f60, 190, 20, 0, STEEL);
    }
    m.cyl(3.9, 17.0, 3.8, 9.6, 0.5, 0.4, 10, 0xc2bda8, 150, 20, WORN);
    m.cube(v(3.9, 9.9, 17.0), v(1.5, 1.4, 1.7), 0.0, 0.0, 0xc2bda8, 150, 20, 0, WORN);
    beam(&mut m, v(3.4, 10.2, 16.4), v(-1.8, 12.2, 5.0), 0.34, 0xb08a3c);
    beam(&mut m, v(-1.8, 12.1, 5.0), v(-1.8, 9.4, 5.0), 0.07, 0x333333);
    m.cube(v(-3.2, 7.4, -23.0), v(1.0, 0.8, 2.6), 0.0, 0.0, 0xc8602c, 150, 0, 0, WORN);
    let paints = [0x3a566c, 0x7c4034, 0x4b6350, 0x9f9b8e, 0x8c7340, 0x64707a, 0x6e4a3a];
    for bay in 0..4usize {
        for row in 0..3usize {
            let h = [3, 2, 3, 2][(bay + row * 2) % 4] - usize::from(bay == 3);
            for t in 0..h {
                let col = paints[(bay * 4 + row * 3 + t * 5) % paints.len()];
                let at = v((row as f32 - 1.0) * 2.7, 4.3 + t as f32 * 2.45, -12.4 + bay as f32 * 7.4);
                m.cube(at, v(2.46, 2.36, 6.8), 0.0, 0.0, col, [170, 200, 185][(bay + t) % 3], 20, 0, WORN);
                for z in [-3.4f32, 3.4] {
                    m.cube(at + v(0.0, 0.0, z), v(2.54, 2.44, 0.16), 0.0, 0.0, col, 190, 40, 0, WORN);
                }
            }
        }
    }
    m
}

/// A tracking dish on its tower, looking up along +x.
fn dish() -> Mesh {
    let mut m = Mesh::default();
    let (white, grey, dark) = (0xd9dad3, 0x8e9294, 0x55595c);
    m.cyl(0.0, 0.0, -2.0, 0.5, 4.6, 4.4, 24, 0xa8a59c, 220, 0, CONCRETE);
    m.cyl(0.0, 0.0, 0.5, 6.4, 2.5, 1.9, 20, 0xc4c1b6, 215, 0, CONCRETE);
    m.cyl(0.0, 0.0, 6.4, 7.0, 2.7, 2.7, 24, grey, 150, 90, STEEL);
    m.cube(v(2.42, 1.6, 0.0), v(0.3, 2.2, 1.2), 0.0, 0.0, dark, 170, 60, 0, STEEL);
    for k in 0..7 {
        m.cube(v(-2.3 + k as f32 * 0.05, 1.0 + k as f32 * 0.85, 0.0), v(0.3, 0.08, 0.7), 0.0, 0.0, dark, 170, 60, 0, STEEL);
    }
    m.cube(v(-0.6, 8.2, 0.0), v(3.6, 2.4, 3.4), 0.0, 0.0, white, 160, 10, 0, STEEL);
    for z in [-2.0f32, 2.0] {
        m.cube(v(0.2, 9.3, z), v(2.4, 3.2, 0.6), 0.0, 0.0, white, 160, 10, 0, STEEL);
    }
    // The bowl, built looking straight up.
    let mut b = Mesh::default();
    let (r, deep, rings, segs) = (7.4f32, 2.1f32, 7usize, 36usize);
    for (off, sign) in [(0.0f32, 1.0f32), (-0.16, -1.0)] {
        let mut verts = Vec::new();
        let mut tris = Vec::new();
        for i in 0..=rings {
            for k in 0..segs {
                let (q, a) = (r * (0.05 + 0.95 * i as f32 / rings as f32), k as f32 / segs as f32 * TAU);
                let slope = 2.0 * deep * q / (r * r);
                let n = v(-slope * a.cos(), 1.0, -slope * a.sin()).normalize() * sign;
                // Panels: every other one a touch darker.
                let col = if sign < 0.0 { 0x9b9d99 } else if (i + k / 3) % 2 == 0 { white } else { 0xd0d1ca };
                verts.push((v(a.cos() * q, deep * q * q / (r * r) + off, a.sin() * q), n, col));
                if i < rings {
                    let (x, y, z, w) = (i * segs + k, i * segs + (k + 1) % segs, (i + 1) * segs + (k + 1) % segs, (i + 1) * segs + k);
                    tris.extend(if sign > 0.0 { [[x, y, z], [x, z, w]] } else { [[x, z, y], [x, w, z]] });
                }
            }
        }
        b.shell(&verts, &tris, 120, PLAIN);
    }
    for k in 0..segs {
        let at = |k: usize, q: f32, y: f32| { let (s, c) = (k as f32 / segs as f32 * TAU).sin_cos(); v(c * q, y, s * q) };
        b.quad(at(k + 1, r, deep), at(k, r, deep), at(k, r, deep - 0.16), at(k + 1, r, deep - 0.16), white, 140, 0, 0, PLAIN);
        if k % 3 == 0 {
            beam(&mut b, at(k, 1.4, -1.6), at(k, r * 0.93, deep * 0.86 - 0.3), 0.16, grey);
            beam(&mut b, at(k, 1.4, -1.6), at(k, r * 0.5, deep * 0.25 - 0.2), 0.14, grey);
        }
    }
    b.cyl(0.0, 0.0, -2.4, 0.2, 1.7, 1.5, 16, grey, 160, 50, STEEL);
    b.cyl(0.0, 0.0, 0.1, 1.9, 0.7, 0.4, 12, 0xe8e8e2, 130, 0, PLAIN);
    for k in 0..4 {
        let (s, c) = ((k as f32 + 0.5) * FRAC_PI_2).sin_cos();
        beam(&mut b, v(c * r * 0.62, deep * 0.4, s * r * 0.62), v(c * 0.5, 5.4, s * 0.5), 0.14, white);
    }
    b.cyl(0.0, 0.0, 5.2, 5.7, 0.9, 0.55, 12, white, 130, 0, PLAIN);
    b.cube(v(0.0, 6.0, 0.0), v(0.2, 0.6, 0.2), 0.0, 0.0, 0xd8301e, 90, 0, 150, PLAIN);
    // Counterweights behind the shaft.
    for z in [-1.4f32, 1.4] {
        b.cube(v(0.0, -3.4, z), v(1.8, 2.0, 0.9), 0.0, 0.0, 0x6e7274, 190, 30, 0, STEEL);
    }
    m.put(b, Quat::from_rotation_z(-0.82), v(1.9, 11.6, 0.0));
    m
}

/// The headframe of an old mine: a timber tower over the shaft, sheaves on
/// top, cables down to the hoist house behind (-x), a tip of pale spoil in front.
fn headframe() -> Mesh {
    let mut m = Mesh::default();
    let (wood, pale, rust, tin) = (0x6d5238, 0x85684a, 0x7a4a30, 0x8d6f58);
    let leg = |x: f32, z: f32, k: f32| v(x * (2.7 - 1.5 * k), 15.0 * k, z * (2.7 - 1.5 * k));
    let sides = [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    for (i, &(x, z)) in sides.iter().enumerate() {
        beam(&mut m, leg(x, z, -0.05), leg(x, z, 1.0), 0.46, wood);
        let (a, b) = sides[(i + 1) % 4];
        for f in 0..4 {
            let (k0, k1) = (f as f32 / 4.0, (f + 1) as f32 / 4.0);
            beam(&mut m, leg(x, z, k1), leg(a, b, k1), 0.3, pale);
            beam(&mut m, leg(x, z, k0), leg(a, b, k1), 0.2, wood);
            beam(&mut m, leg(a, b, k0), leg(x, z, k1), 0.2, wood);
        }
    }
    // Raking legs take the pull of the cables.
    for z in [-1.0f32, 1.0] {
        beam(&mut m, v(-10.5, -0.6, z * 2.8), v(-0.9, 14.6, z * 1.2), 0.46, wood);
        beam(&mut m, v(-5.6, 7.1, z * 2.0), v(-2.0, 7.2, z * 2.0), 0.26, pale);
    }
    beam(&mut m, v(-5.6, 7.1, -2.0), v(-5.6, 7.1, 2.0), 0.26, pale);
    beam(&mut m, v(-8.4, 2.8, -2.5), v(-5.6, 7.1, 2.0), 0.2, wood);
    beam(&mut m, v(-8.4, 2.8, 2.5), v(-5.6, 7.1, -2.0), 0.2, wood);
    m.cube(v(0.0, 15.1, 0.0), v(3.6, 0.22, 3.6), 0.0, 0.0, pale, 230, 0, 0, WOOD);
    for x in [-1.7f32, 1.7] {
        for z in [-1.7f32, 1.7] {
            beam(&mut m, v(x, 15.2, z), v(x, 18.0, z), 0.2, wood);
        }
    }
    m.cube(v(0.0, 18.35, -1.0), v(4.6, 0.1, 2.3), 0.0, -0.36, tin, 225, 40, 0, TIN);
    m.cube(v(0.0, 18.35, 1.0), v(4.6, 0.1, 2.3), 0.0, 0.36, tin, 225, 40, 0, TIN);
    for z in [-0.7f32, 0.7] {
        let c = v(0.0, 16.5, z);
        let on = |k: usize| { let (s, co) = (k as f32 / 14.0 * TAU).sin_cos(); c + v(co, s, 0.0) * 1.15 };
        for k in 0..14 {
            beam(&mut m, on(k), on(k + 1), 0.2, 0x3a3734);
            if k % 2 == 0 { beam(&mut m, c, on(k), 0.09, 0x4a4540); }
        }
        beam(&mut m, c + v(-0.3, 1.15, 0.0), v(-14.0, 3.4, z), 0.08, 0x2c2b29);
        beam(&mut m, c + v(1.15, 0.0, 0.0), v(1.15, 0.0, z), 0.07, 0x2c2b29);
    }
    beam(&mut m, v(0.0, 16.5, -1.4), v(0.0, 16.5, 1.4), 0.26, 0x3a3734);
    // The hoist house: patched tin, half the roof rusted through.
    let house = |m: &mut Mesh, c: Vec3, s: Vec3, col: u32| {
        m.cube(c + v(0.0, s.y * 0.5, 0.0), s, 0.0, 0.0, col, 225, 30, 0, TIN);
        let (w, h) = (s.z * 0.5, s.z * 0.26);
        let l = s.x * 0.5;
        for x in [-l, l] {
            let (a, b, t) = (c + v(x, s.y, -w), c + v(x, s.y, w), c + v(x, s.y + h, 0.0));
            if x > 0.0 { m.tri(a, t, b, col, 225, TIN) } else { m.tri(a, b, t, col, 225, TIN) }
        }
        for (g, col) in [(-1.0f32, rust), (1.0, tin)] {
            m.cube(c + v(0.0, s.y + h * 0.5 + 0.02, g * w * 0.52), v(s.x + 0.7, 0.12, w * 1.24), 0.0, g * (h / w).atan(), col, 230, 30, 0, TIN);
        }
    };
    house(&mut m, v(-17.4, -0.4, 0.0), v(7.0, 3.8, 5.4), 0x957a62);
    house(&mut m, v(-15.6, -0.4, 5.0), v(3.4, 2.6, 3.6), 0x7f6650);
    m.cube(v(-13.86, 1.3, 0.0), v(0.1, 2.6, 2.0), 0.0, 0.0, 0x201c18, 230, 0, 0, PLAIN);
    m.cyl(-19.6, -3.6, -0.4, 7.4, 0.42, 0.36, 10, 0x4a3a30, 210, 60, STEEL);
    // Ore bin on posts and the trestle that ran the carts out on to the tip.
    for x in [5.2f32, 8.6] {
        for z in [-1.7f32, 1.7] {
            beam(&mut m, v(x, -0.5, z), v(x, 5.6, z), 0.32, wood);
        }
    }
    m.cube(v(6.9, 4.7, 0.0), v(4.2, 2.2, 4.0), 0.0, 0.0, pale, 235, 0, 0, WOOD);
    m.cube(v(6.9, 5.7, 0.0), v(3.7, 0.24, 3.5), 0.0, 0.0, 0x2a2420, 235, 0, 0, WOOD);
    m.cube(v(6.9, 3.2, 0.0), v(1.8, 1.0, 1.8), 0.0, 0.0, wood, 235, 0, 0, WOOD);
    for z in [-0.55f32, 0.55] {
        beam(&mut m, v(1.8, 5.95, z), v(19.0, 4.1, z), 0.14, 0x4f4037);
    }
    for k in 0..8 {
        let x = 9.8 + k as f32 * 1.2;
        let y = 5.95 - (x - 1.8) * 0.1075;
        beam(&mut m, v(x, y - 0.12, -1.0), v(x, y - 0.12, 1.0), 0.18, wood);
        if k % 2 == 0 && x < 15.0 {
            for z in [-0.8f32, 0.8] { beam(&mut m, v(x, -0.5, z * 1.5), v(x, y - 0.1, z), 0.22, wood); }
        }
    }
    let (dirs, tris) = crate::boulders::ball(7);
    let verts: Vec<(Vec3, Vec3, u32)> = dirs.iter().map(|&d| {
        let lump = 0.86 + 0.28 * crate::dressing::vnoise(d.x * 2.4 + 5.0, d.z * 2.4 - d.y, 77);
        let flat = d.y.min(0.62);
        let k = 0.86 + 0.2 * crate::dressing::vnoise(d.x * 6.0, d.z * 6.0 + d.y * 4.0, 78);
        let c = |x: f32| (x * k).min(250.0) as u32;
        (v(17.6 + d.x * 7.6 * lump, flat * 5.6 - 0.2, d.z * 6.6 * lump), v(d.x, d.y.max(0.0) * 1.5 + 0.5, d.z).normalize(), c(196.0) << 16 | c(180.0) << 8 | c(148.0))
    }).collect();
    m.shell(&verts, &tris, 240, CONCRETE);
    m
}

/// A war memorial: two concrete wings leaning apart, a bell hung between
/// them, name walls either side. Its front is +x.
fn memorial() -> Mesh {
    let mut m = Mesh::default();
    let (con, dim, bronze) = (0xa9a59a, 0x8f8b80, 0x6f5a34);
    for (k, (d, w)) in [(11.0f32, 17.0f32), (9.6, 15.4), (8.2, 13.8)].into_iter().enumerate() {
        m.cube(v(0.0, k as f32 * 0.34 - 0.85, 0.0), v(d, 2.04, w), 0.0, 0.0, if k == 1 { dim } else { con }, 220, 0, 0, CONCRETE);
    }
    for g in [-1.0f32, 1.0] {
        // Ribs up the wing: height, how far out its middle is, thickness, depth.
        let ribs = [(0.8f32, 2.3f32, 2.0f32, 5.2f32), (5.0, 2.35, 1.7, 4.5), (10.0, 2.75, 1.35, 3.7), (15.0, 3.6, 1.0, 2.9), (19.0, 4.7, 0.7, 2.2)];
        let sec = |(y, z, t, d): (f32, f32, f32, f32), top: bool| {
            let rise = if top { 1.8 } else { 0.0 };
            [v(-d * 0.5, y, g * (z - t * 0.5)), v(d * 0.5, y + rise, g * (z - t * 0.5)), v(d * 0.5, y + rise, g * (z + t * 0.5)), v(-d * 0.5, y, g * (z + t * 0.5))]
        };
        for i in 0..4 {
            let (a, b) = (sec(ribs[i], false), sec(ribs[i + 1], i == 3));
            for k in 0..4 {
                let j = (k + 1) % 4;
                let col = if k % 2 == 0 { con } else { dim };
                if g > 0.0 { m.quad(a[k], b[k], b[j], a[j], col, 215, 0, 0, CONCRETE) } else { m.quad(a[k], a[j], b[j], b[k], col, 215, 0, 0, CONCRETE) }
            }
            // The day joints of the pour.
            let (y, z, t, d) = ribs[i];
            if i > 0 { m.cube(v(0.0, y, g * z), v(d + 0.12, 0.16, t + 0.12), 0.0, 0.0, dim, 225, 0, 0, CONCRETE); }
        }
        let t = sec(ribs[4], true);
        if g > 0.0 { m.quad(t[0], t[3], t[2], t[1], con, 215, 0, 0, CONCRETE) } else { m.quad(t[0], t[1], t[2], t[3], con, 215, 0, 0, CONCRETE) }
        m.cube(v(1.2, 0.95, g * 7.3), v(1.0, 2.9, 5.6), g * 0.38, 0.0, con, 220, 0, 0, CONCRETE);
        m.cube(v(1.76, 1.25, g * 7.1), v(0.1, 1.5, 4.4), g * 0.38, 0.0, 0x4c4636, 130, 110, 0, STEEL);
    }
    beam(&mut m, v(0.0, 13.2, -3.0), v(0.0, 13.2, 3.0), 0.5, 0x4a4740);
    m.cyl(0.0, 0.0, 12.0, 13.0, 0.3, 0.3, 10, 0x4a4740, 150, 90, STEEL);
    for (y0, y1, r0, r1) in [(9.0, 9.35, 1.42, 1.3), (9.35, 10.4, 1.3, 0.92), (10.4, 11.5, 0.92, 0.8), (11.5, 12.0, 0.8, 0.35)] {
        m.cyl(0.0, 0.0, y0, y1, r0, r1, 20, bronze, 110, 150, STEEL);
    }
    // A flame in a bowl on the top step.
    m.cyl(3.0, 0.0, 0.85, 1.35, 0.5, 0.85, 14, 0x3a3733, 170, 80, STEEL);
    m.cube(v(3.0, 1.75, 0.0), v(0.34, 0.8, 0.34), 0.4, 0.0, 0xff9a3c, 200, 0, 230, PLAIN);
    m
}

/// A cooling tower: a waisted shell of concrete on short legs over its basin,
/// dark inside, a band of faded paint round the rim.
fn cooler() -> Mesh {
    let mut m = Mesh::default();
    const N: usize = 32;
    m.cyl(0.0, 0.0, -2.2, 0.25, 6.2, 6.1, 28, 0x8f8c82, 225, 0, CONCRETE);
    m.cyl(0.0, 0.0, 0.25, 0.3, 5.5, 5.5, 28, 0x2c3a3c, 60, 0, PLAIN);
    for k in 0..16 {
        let (s, c) = (k as f32 / 16.0 * TAU).sin_cos();
        m.cube(v(c * 5.45, 0.8, s * 5.45), v(0.34, 1.8, 0.5), -(k as f32) / 16.0 * TAU, 0.0, 0x97948a, 225, 0, 0, CONCRETE);
    }
    let r = |y: f32| (3.5f32 * 3.5 + ((y - 8.6) / 1.78).powi(2)).sqrt();
    let ys = [1.3f32, 2.6, 4.2, 6.0, 7.8, 9.4, 10.6, 11.4, 12.2];
    for (off, sign) in [(0.0f32, 1.0f32), (-0.22, -1.0)] {
        let (mut verts, mut tris) = (Vec::new(), Vec::new());
        for (i, &y) in ys.iter().enumerate() {
            for k in 0..N {
                let (s, c) = (k as f32 / N as f32 * TAU).sin_cos();
                let lean = (y - 8.6) / (1.78 * 1.78 * r(y));
                // Rain has streaked the outside; inside it goes down into the dark.
                let streak = 0.93 + 0.07 * ((k * 7 % 11) as f32 / 10.0) - if y < 3.0 { 0.06 } else { 0.0 };
                let k0 = if sign > 0.0 { streak } else { 0.16 + 0.5 * (y / 12.2).powi(3) };
                let base = if sign > 0.0 && (10.6..11.5).contains(&y) { [0xa6, 0x58, 0x48] } else { [0xb8, 0xb4, 0xa8] };
                let col = base.iter().fold(0u32, |a, &b| a << 8 | (b as f32 * k0) as u32);
                verts.push((v(c * (r(y) + off), y, s * (r(y) + off)), v(c, -lean, s).normalize() * sign, col));
                if i + 1 < ys.len() {
                    let (a, b, d, e) = (i * N + k, i * N + (k + 1) % N, (i + 1) * N + (k + 1) % N, (i + 1) * N + k);
                    tris.extend(if sign > 0.0 { [[a, d, b], [a, e, d]] } else { [[a, b, d], [a, d, e]] });
                }
            }
        }
        m.shell(&verts, &tris, 225, CONCRETE);
    }
    let y = 12.2;
    for k in 0..N {
        let at = |k: usize, r: f32| { let (s, c) = (k as f32 / N as f32 * TAU).sin_cos(); v(c * r, y, s * r) };
        m.quad(at(k + 1, r(y)), at(k, r(y)), at(k, r(y) - 0.22), at(k + 1, r(y) - 0.22), 0xc4c0b4, 225, 0, 0, CONCRETE);
    }
    for k in 0..4 {
        let (s, c) = (k as f32 * FRAC_PI_2 + 0.4).sin_cos();
        m.cube(v(c * r(y), y + 0.12, s * r(y)), v(0.24, 0.3, 0.24), 0.0, 0.0, 0xd8301e, 90, 0, 170, PLAIN);
    }
    m
}

/// A radar station in the mountains: a white dome of panels on its drum, a
/// lattice mast in bands of orange, a hut under snow between them.
fn radome() -> Mesh {
    let mut m = Mesh::default();
    let (grey, seam) = (0x7f8688, 0xb9c0c2);
    m.cyl(0.0, 0.0, -2.5, 2.6, 3.5, 3.3, 24, 0x9aa0a0, 215, 0, CONCRETE);
    m.cyl(0.0, 0.0, 2.6, 3.0, 3.75, 3.75, 24, 0xb9502e, 170, 40, STEEL);
    let (rad, mid) = (4.1f32, 6.0f32);
    let (rows, segs) = (9usize, 20usize);
    let at = |i: usize, k: f32| {
        let e = -0.82 + (FRAC_PI_2 + 0.82) * i as f32 / rows as f32;
        let a = (k + (i % 2) as f32 * 0.5) / segs as f32 * TAU;
        v(e.cos() * a.cos(), e.sin(), e.cos() * a.sin())
    };
    // Flat triangles, each a shade of its own, as such domes are put together.
    for i in 0..rows {
        for k in 0..segs {
            let (k0, shift) = (k as f32, (i % 2) as f32);
            let (a, b) = (at(i, k0), at(i, k0 + 1.0));
            let (c, d) = (at(i + 1, k0 + shift), at(i + 1, k0 + shift - 1.0));
            // The last row closes in one point.
            for (n, t) in [[a, c, b], [a, d, c]].into_iter().enumerate().take(if i + 1 < rows { 2 } else { 1 }) {
                let col = if (i * 3 + k * 5 + n) % 7 == 0 { seam } else if (i + k + n) % 2 == 0 { 0xe6e8e6 } else { 0xdcdfde };
                m.tri(v(0.0, mid, 0.0) + t[0] * rad, v(0.0, mid, 0.0) + t[1] * rad, v(0.0, mid, 0.0) + t[2] * rad, col, 120, PLAIN);
            }
        }
    }
    m.cube(v(0.4, 0.9, 8.0), v(4.4, 3.4, 5.4), 0.0, 0.0, 0x8c4a34, 210, 10, 0, TIN);
    m.cube(v(0.4, 2.75, 8.0), v(4.8, 0.3, 5.8), 0.0, 0.0, 0xe9eef2, 235, 0, 0, PLAIN);
    m.cube(v(2.65, 1.3, 8.0), v(0.1, 0.8, 3.4), 0.0, 0.0, 0xffcf8a, 60, 0, 90, PLAIN);
    let foot = v(-0.4, -0.6, 14.0);
    let (h, n) = (15.0f32, 6usize);
    let leg = |k: usize, t: f32| { let (s, c) = (k as f32 * FRAC_PI_2 + 0.785).sin_cos(); foot + v(c, 0.0, s) * (1.7 - 1.35 * t) + Vec3::Y * h * t };
    for j in 0..n {
        let (a, b) = (j as f32 / n as f32, (j + 1) as f32 / n as f32);
        let col = if j % 2 == 0 { 0xc4532c } else { 0xe4e4de };
        for k in 0..4 {
            beam(&mut m, leg(k, a), leg(k, b), 0.17, col);
            beam(&mut m, leg(k, a), leg((k + 1) % 4, b), 0.1, col);
        }
    }
    m.cyl(foot.x + 0.45, foot.z, 8.2, 9.6, 0.62, 0.62, 12, 0xd9dad3, 150, 10, STEEL);
    m.cyl(foot.x - 0.3, foot.z + 0.4, 10.6, 11.6, 0.45, 0.45, 12, 0xd9dad3, 150, 10, STEEL);
    m.cube(foot + Vec3::Y * (h + 0.2), v(0.3, 0.4, 0.3), 0.0, 0.0, 0xd8301e, 90, 0, 200, PLAIN);
    for z in [4.6f32, 11.2] {
        m.cube(v(-1.4, -0.3, z), v(1.0, 1.0, 1.4), 0.2, 0.0, grey, 180, 60, 0, STEEL);
    }
    // Its middle between the dome and the mast.
    let mut all = Mesh::default();
    all.put(m, Quat::IDENTITY, v(0.0, 0.0, -6.0));
    all
}

/// A freighter that ran on to the reef long ago and broke her back: bow +z.
fn wreck() -> Mesh {
    let (rust, dark, deck) = (0x7a3f33, 0x4e3528, 0x6a4a3c);
    let part = |ribs: &[[f32; 5]]| {
        let mut m = Mesh::default();
        hull(&mut m, ribs, (rust, WORN), (dark, WORN), (0x8a5a3e, WORN));
        // Tide mark and boot-topping.
        let low: Vec<[f32; 5]> = ribs.iter().map(|&[z, w, b, h, y]| [z, b + (w - b) * 0.35 + 0.04, b + 0.03, y + (h - y) * 0.35, y - 0.05]).collect();
        hull(&mut m, &low, (0x4a352b, WORN), (dark, WORN), (0x4a352b, WORN));
        m
    };
    let mut fore = part(&[[1.5, 4.7, 4.3, 3.4, -2.4], [4.0, 5.0, 4.6, 3.9, -2.4], [12.0, 5.0, 4.6, 3.9, -2.4], [18.0, 3.9, 3.0, 4.8, -2.4], [23.0, 1.7, 0.8, 5.8, -2.4], [25.5, 0.12, 0.05, 6.5, -1.8]]);
    for (z0, z1, w0, w1) in [(8.0f32, 12.0f32, 4.7f32, 4.7f32), (12.0, 18.0, 4.7, 3.65), (18.0, 23.0, 3.65, 1.55)] {
        fore.quad(v(-w0, 3.3, z0), v(-w1, 3.5, z1), v(w1, 3.5, z1), v(w0, 3.3, z0), deck, 230, 20, 0, WORN);
    }
    fore.cube(v(0.0, 3.7, 11.0), v(5.4, 0.9, 4.6), 0.0, 0.0, dark, 230, 20, 0, WORN);
    fore.cube(v(0.0, 4.2, 11.4), v(4.9, 0.1, 3.4), 0.0, 0.05, 0x1b1512, 240, 0, 0, WORN);
    fore.cyl(0.0, 16.0, 3.3, 11.5, 0.26, 0.14, 8, rust, 200, 60, WORN);
    beam(&mut fore, v(0.0, 4.6, 15.6), v(2.6, 7.2, 8.0), 0.2, 0x6d4530);
    fore.cube(v(0.0, 4.2, 19.6), v(1.6, 0.9, 1.2), 0.0, 0.0, dark, 220, 40, 0, WORN);
    // Frames and plates left standing where she parted.
    for (k, z) in [1.4f32, 0.6, -0.3].into_iter().enumerate() {
        for g in [-1.0f32, 1.0] {
            let h = 3.2 - k as f32 * 1.1 + g * 0.5;
            beam(&mut fore, v(g * 4.2, -2.0, z), v(g * 4.6, h, z), 0.22, dark);
        }
    }
    let mut aft = part(&[[-24.0, 3.6, 3.0, 4.6, -2.0], [-20.0, 4.9, 4.3, 4.2, -2.4], [-6.0, 5.0, 4.6, 3.9, -2.4], [-3.0, 4.8, 4.4, 3.2, -2.4]]);
    aft.quad(v(-3.6, 4.6, -24.0), v(3.6, 4.6, -24.0), v(3.0, -2.0, -24.0), v(-3.0, -2.0, -24.0), rust, 220, 20, 0, WORN);
    aft.quad(v(-3.5, 3.9, -24.0), v(-4.6, 3.6, -20.0), v(4.6, 3.6, -20.0), v(3.5, 3.9, -24.0), deck, 230, 20, 0, WORN);
    aft.quad(v(-4.6, 3.6, -20.0), v(-4.7, 3.3, -11.0), v(4.7, 3.3, -11.0), v(4.6, 3.6, -20.0), deck, 230, 20, 0, WORN);
    let (cream, glass) = (0x9a8468, 0x17130f);
    aft.cube(v(0.0, 5.3, -18.0), v(7.6, 3.6, 5.6), 0.0, 0.0, cream, 225, 10, 0, WORN);
    aft.cube(v(0.0, 8.2, -17.4), v(6.2, 2.4, 3.8), 0.0, 0.0, 0x8c745a, 225, 10, 0, WORN);
    aft.cube(v(0.0, 8.5, -17.3), v(6.26, 0.8, 3.84), 0.0, 0.0, glass, 235, 0, 0, PLAIN);
    for k in 0..4 {
        aft.cube(v(-2.7 + k as f32 * 1.8, 5.7, -15.18), v(0.7, 0.8, 0.06), 0.0, 0.0, glass, 235, 0, 0, PLAIN);
    }
    aft.cube(v(0.3, 9.5, -17.4), v(6.4, 0.16, 4.2), 0.0, 0.06, rust, 225, 20, 0, WORN);
    aft.cyl(0.0, -21.6, 5.0, 10.4, 1.15, 1.05, 14, 0x6a3f2c, 215, 40, WORN);
    aft.cyl(0.0, -21.6, 10.4, 10.9, 1.15, 1.15, 14, 0x2a2220, 230, 20, WORN);
    beam(&mut aft, v(0.0, 9.6, -16.5), v(-1.2, 14.0, -16.9), 0.16, dark);
    aft.cube(v(0.0, 3.5, -8.4), v(5.4, 0.8, 3.6), 0.0, 0.0, dark, 230, 20, 0, WORN);
    let mut m = Mesh::default();
    m.put(fore, Quat::from_rotation_y(0.05) * Quat::from_rotation_z(0.13) * Quat::from_rotation_x(-0.05), v(0.4, 0.3, 1.2));
    m.put(aft, Quat::from_rotation_y(-0.13) * Quat::from_rotation_z(-0.24) * Quat::from_rotation_x(0.07), v(-0.6, 0.1, -1.4));
    m
}

/// Four metres of quay: a coping broad enough to hide the bank behind it, the
/// wall down into the water (+z), a fender. The bank's edge is at z = 0.
fn quay(bollard: bool) -> Mesh {
    let mut m = Mesh::default();
    let (face, cap) = (0x8f8b80, 0xa9a598);
    m.cube(v(0.0, -2.4, 0.55), v(4.02, 9.0, 1.3), 0.0, 0.0, face, 225, 0, 0, CONCRETE);
    m.cube(v(0.0, QUAY - 0.2, -0.35), v(4.02, 0.5, 3.3), 0.0, 0.0, cap, 220, 0, 0, CONCRETE);
    m.cube(v(0.0, QUAY + 0.13, 1.12), v(4.02, 0.2, 0.3), 0.0, 0.0, 0xc9a23a, 200, 0, 0, CONCRETE);
    m.cube(v(1.0, 0.9, 1.42), v(0.7, 1.7, 0.5), 0.0, 0.0, 0x222222, 235, 0, 0, PLAIN);
    if bollard {
        m.cyl(-0.9, 0.3, QUAY, QUAY + 0.45, 0.22, 0.2, 8, 0x3a3c3e, 150, 90, STEEL);
        m.cyl(-0.9, 0.3, QUAY + 0.45, QUAY + 0.62, 0.34, 0.3, 8, 0x3a3c3e, 150, 90, STEEL);
    }
    m
}

/// The way off a bridge, running along +x from the end of the span with the
/// road at y = 0, level here and sheared down to the ground where it is drawn:
/// the road between solid walls, parapets that die away into kerbs, and the
/// face of the abutment under the span.
fn ramp() -> Mesh {
    let mut m = Mesh::default();
    let (con, dim, tar, rut) = (0x9d998e, 0x8b877c, 0x55565a, 0x48494d);
    let flat = |m: &mut Mesh, x: [f32; 2], z: [f32; 2], y: f32, col: u32, kind: u8| {
        m.quad(v(x[0], y, z[0]), v(x[0], y, z[1]), v(x[1], y, z[1]), v(x[1], y, z[0]), col, 225, 0, 0, kind);
    };
    flat(&mut m, [0.0, RAMP], [-3.97, 3.97], 0.04, tar, 10);
    for z in [-2.65f32, -1.05, 1.05, 2.65] {
        flat(&mut m, [0.0, RAMP], [z - 0.31, z + 0.31], 0.048, rut, 10);
    }
    for g in [-1.0f32, 1.0] {
        flat(&mut m, [0.0, RAMP], [g * 3.62 - 0.065, g * 3.62 + 0.065], 0.052, 0xcfcabb, PLAIN);
        flat(&mut m, [0.0, RAMP], [g * 0.13 - 0.05, g * 0.13 + 0.05], 0.052, 0xc39a30, PLAIN);
        // Section of the parapet, from the road up and over to the outside.
        let sec = |x: f32, k: f32| [[3.94, 0.03], [3.94, 0.1], [4.1, 0.1 + 0.26 * k], [4.17, 0.1 + 0.76 * k], [4.36, 0.1 + 0.76 * k], [4.42, 0.1 + 0.22 * k], [4.5, 0.1 + 0.2 * k], [4.5, -4.0]].map(|[z, y]| v(x, y, g * z));
        let ribs = [(0.0, 1.0), (2.4, 1.0), (3.4, 0.8), (5.4, 0.16), (6.2, 0.04), (RAMP, 0.0)];
        for w in ribs.windows(2) {
            let (a, b) = (sec(w[0].0, w[0].1), sec(w[1].0, w[1].1));
            for i in 0..7 {
                let col = if i == 6 { dim } else { con };
                if g > 0.0 { m.quad(a[i], a[i + 1], b[i + 1], b[i], col, 220, 0, 0, CONCRETE) } else { m.quad(a[i], b[i], b[i + 1], a[i + 1], col, 220, 0, 0, CONCRETE) }
            }
        }
        // The pillar the parapet of the span ends in, and the rail let down behind it.
        m.cube(v(0.35, -1.2, g * 4.33), v(0.9, 5.0, 0.62), 0.0, 0.0, con, 220, 0, 0, CONCRETE);
        m.cube(v(0.35, 1.36, g * 4.33), v(1.06, 0.16, 0.78), 0.0, 0.0, 0xb0aca0, 215, 0, 0, CONCRETE);
        beam(&mut m, v(0.7, 1.12, g * 4.27), v(2.2, 1.12, g * 4.27), 0.1, 0x8b9296);
        beam(&mut m, v(2.2, 1.12, g * 4.27), v(3.0, 0.8, g * 4.27), 0.1, 0x8b9296);
        beam(&mut m, v(1.7, 1.12, g * 4.27), v(1.7, 0.8, g * 4.27), 0.1, 0x8b9296);
    }
    m.quad(v(-0.05, -5.0, -4.5), v(-0.05, -5.0, 4.5), v(-0.05, -0.25, 4.5), v(-0.05, -0.25, -4.5), dim, 220, 0, 0, CONCRETE);
    m
}

/// Into the list, with what years of weather need to know about each panel.
pub fn add(out: &mut Models, m: Mesh, id: &str) {
    m.into_model(out, id);
    let p = &mut out.list.last_mut().expect("just added").parts[0];
    crate::wear::part(id, "body", &serde_json::Value::Null, &mut out.vertices[p.base as usize..], &out.indices[p.first as usize..(p.first + p.count) as usize]);
}

pub fn add_models(out: &mut Models) {
    add(out, turbine(), "mark:turbine");
    add(out, rotor(), "mark:rotor");
    add(out, excavator(), "mark:excavator");
    add(out, meteor(), "mark:meteor");
    add(out, freighter(), "mark:ship");
    add(out, dish(), "mark:dish");
    add(out, headframe(), "mark:headframe");
    add(out, memorial(), "mark:memorial");
    add(out, wreck(), "mark:wreck");
    add(out, cooler(), "mark:cooler");
    add(out, radome(), "mark:radome");
    add(out, quay(true), "mark:quay");
    add(out, quay(false), "mark:quay2");
    add(out, ramp(), "mark:ramp");
}

/// The map's own entries of one kind, turned to every sector: numbers as they
/// stand in the list, the angle of the sector, and the first word if any.
fn entries(id: &str, key: &str) -> Vec<(Vec<f32>, f32, String)> {
    let Some(m) = crate::cat::map(id) else { return Vec::new() };
    let sym = m["sym"].as_u64().unwrap_or(1).max(1);
    let mut out = Vec::new();
    for (part, n) in [("sector", sym), ("center", 1)] {
        for p in m[part][key].as_array().into_iter().flatten().filter_map(|p| p.as_array()) {
            for k in 0..n {
                let a = k as f32 / sym as f32 * TAU;
                let mut f: Vec<f32> = p.iter().filter_map(|x| x.as_f64().map(|x| x as f32)).collect();
                if f.len() < 2 {
                    continue;
                }
                (f[0], f[1]) = (f[0] * a.cos() - f[1] * a.sin(), f[0] * a.sin() + f[1] * a.cos());
                out.push((f, a, p.iter().find_map(|x| x.as_str()).unwrap_or("").to_owned()));
            }
        }
    }
    out
}

/// The landmark beside each start (`homes` in src/maps.js), in the same shape.
fn homes(id: &str) -> Vec<(Vec<f32>, f32, String)> {
    let Some(m) = crate::cat::map(id) else { return Vec::new() };
    let sym = m["sym"].as_u64().unwrap_or(1).max(1) as usize;
    let mut kinds = m["homes"]["kinds"].as_array().into_iter().flatten().filter_map(|k| k.as_str());
    let mut out = Vec::new();
    for p in m["homes"]["at"].as_array().into_iter().flatten() {
        let n = |i: usize| p[i].as_f64().unwrap_or(0.0) as f32;
        for k in 0..sym {
            let Some(kind) = kinds.next() else { return out };
            let a = k as f32 / sym as f32 * TAU;
            out.push((vec![n(0) * a.cos() - n(1) * a.sin(), n(0) * a.sin() + n(1) * a.cos(), n(2)], a, kind.to_owned()));
        }
    }
    out
}

/// Hubs of the map's wind turbines, which way they look and where they are in their turn.
pub fn rotors(id: &str, w: &World) -> Vec<(Vec3, f32, f32)> {
    entries(id, "marks").into_iter().filter(|e| e.2 == "turbine").map(|(f, ..)| {
        let yaw = WIND + (f[0] * 0.7).sin() * 0.12;
        (v(f[0], w.height(f[0], f[1]) + HUB, f[1]) + v(yaw.sin(), 0.0, yaw.cos()) * 1.7, yaw, f[0] * 0.37 + f[1] * 0.21)
    }).collect()
}
/// Mouths of the map's cooling towers.
pub fn vents(id: &str, w: &World) -> Vec<Vec3> {
    entries(id, "marks").into_iter().chain(homes(id)).filter(|e| e.2 == "cooler").map(|(f, ..)| v(f[0], w.height(f[0], f[1]) + 11.6, f[1])).collect()
}

/// All of them face the same wind.
const WIND: f32 = 0.9;

pub fn all(id: &str, w: &World) -> Vec<Prop> {
    let mut out = Vec::new();
    let mut put = |id: &str, at: Vec3, yaw: f32| out.push(Prop { id: id.to_owned().into(), at, scale: Vec3::ONE, yaw, tint: [1.0, 1.0, 1.0, 3.0], dust: [0.0; 4] });
    for (f, turn, what) in entries(id, "marks").into_iter().chain(homes(id)) {
        let (y, yaw) = (w.height(f[0], f[1]), -(turn + f.get(2).copied().unwrap_or(0.0)));
        let (y, yaw) = match what.as_str() {
            "turbine" => (y, WIND + (f[0] * 0.7).sin() * 0.12),
            // Her bow is at +z in the model.
            "ship" | "wreck" => (0.0, yaw + FRAC_PI_2),
            // They all listen to the same patch of sky.
            "dish" => (y - 0.1, -0.7),
            _ => (y - 0.1, yaw),
        };
        put(&format!("mark:{what}"), v(f[0], y, f[1]), yaw);
    }
    for (f, turn, _) in entries(id, "docks") {
        let (s, c) = turn.sin_cos();
        // Each side of the basin: its middle, half its length, and the way to the water.
        for (mx, mz, l, face) in [(f[2], 0.0, f[3], PI), (-f[2], 0.0, f[3], 0.0), (0.0, f[3], f[2], -FRAC_PI_2), (0.0, -f[3], f[2], FRAC_PI_2)] {
            let (wx, wz) = (face.cos(), face.sin());
            let n = (l * 2.0 / 4.0).round() as i32;
            for k in 0..n {
                let t = (k as f32 + 0.5) * l * 2.0 / n as f32 - l;
                let turned = |x: f32, z: f32| (f[0] + x * c - z * s, f[1] + x * s + z * c);
                let (x, z) = turned(mx - wz * t, mz + wx * t);
                // Open to the sea on that side.
                let (bx, bz) = turned(mx - wz * t - wx * 5.0, mz + wx * t - wz * 5.0);
                if w.height(bx, bz) < 1.4 {
                    continue;
                }
                put(if k % 2 == 0 { "mark:quay" } else { "mark:quay2" }, v(x, 0.0, z), FRAC_PI_2 - (face + turn));
            }
        }
    }
    out
}
