//! What stands beside each start, so that no two sides of a map look alike and
//! a player knows at a glance where he is: a water tower, a grain elevator, a
//! dead blast furnace, a lighthouse, a harbour crane, a mud fort, a transport
//! that came down short of the strip. Maps name them under `homes`
//! (src/maps.js), next to the landmarks of marks.rs.
use crate::assets3d::{Models, World};
use crate::dressing::vnoise;
use crate::marks::{add, beam, truss, v};
use crate::props::Mesh;
use crate::roadside::Prop;
use glam::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

const PLAIN: u8 = 0;
const STEEL: u8 = 3;
const CONCRETE: u8 = 5;
const TIN: u8 = 6;
const WOOD: u8 = 8;
const ADOBE: u8 = 12;
const WORN: u8 = 25;
const RUST: u32 = 0x7a4a30;

/// A body of revolution: rings of (height, radius, colour), streaked down its sides.
fn turned(m: &mut Mesh, at: Vec3, rings: &[(f32, f32, u32)], segs: usize, rough: u8, kind: u8) {
    let (mut verts, mut tris) = (Vec::new(), Vec::new());
    for (i, w) in rings.windows(2).enumerate() {
        let ((y0, r0, c), (y1, r1, _)) = (w[0], w[1]);
        let n = v(y1 - y0, r0 - r1, 0.0).normalize_or(Vec3::Y);
        for (y, r) in [(y0, r0), (y1, r1)] {
            for k in 0..segs {
                let (s, co) = (k as f32 / segs as f32 * TAU).sin_cos();
                let dim = 0.9 + 0.1 * ((k * 7 % 11) as f32 / 10.0);
                let col = [16, 8, 0].iter().fold(0u32, |a, &b| a | (((c >> b & 255) as f32 * dim) as u32) << b);
                verts.push((at + v(co * r, y, s * r), v(co * n.x, n.y, s * n.x), col));
            }
        }
        for k in 0..segs {
            let (a, b) = (i * 2 * segs + k, i * 2 * segs + (k + 1) % segs);
            tris.extend([[a, b + segs, b], [a, a + segs, b + segs]]);
        }
    }
    m.shell(&verts, &tris, rough, kind);
}

/// A ring of bar round an upright axis.
fn hoop(m: &mut Mesh, c: Vec3, r: f32, t: f32, n: usize, col: u32) {
    let on = |k: usize| { let (s, co) = (k as f32 / n as f32 * TAU).sin_cos(); c + v(co, 0.0, s) * r };
    for k in 0..n {
        beam(m, on(k), on(k + 1), t, col);
    }
}

/// A walk round a tower: floor, posts and two rails.
fn walk(m: &mut Mesh, c: Vec3, r0: f32, r1: f32, n: usize, col: u32) {
    let on = |k: usize, r: f32| { let (s, co) = (k as f32 / n as f32 * TAU).sin_cos(); c + v(co, 0.0, s) * r };
    for k in 0..n {
        m.quad(on(k + 1, r0), on(k + 1, r1), on(k, r1), on(k, r0), col, 200, 40, 0, STEEL);
        m.quad(on(k, r0) - Vec3::Y * 0.14, on(k, r1) - Vec3::Y * 0.14, on(k + 1, r1) - Vec3::Y * 0.14, on(k + 1, r0) - Vec3::Y * 0.14, col, 200, 40, 0, STEEL);
        beam(m, on(k, r1), on(k, r1) + Vec3::Y * 1.1, 0.08, col);
    }
    hoop(m, c + Vec3::Y * 1.1, r1, 0.09, n, col);
    hoop(m, c + Vec3::Y * 0.55, r1, 0.06, n, col);
    hoop(m, c - Vec3::Y * 0.06, r1, 0.16, n, col);
}

/// A shed with a pitched roof along x, standing at `c`.
fn shed(m: &mut Mesh, c: Vec3, s: Vec3, wall: (u32, u8), roof: u32) {
    m.cube(c + v(0.0, s.y * 0.5 - 0.6, 0.0), v(s.x, s.y + 1.2, s.z), 0.0, 0.0, wall.0, 225, 10, 0, wall.1);
    let (w, h, l) = (s.z * 0.5, s.z * 0.24, s.x * 0.5);
    for x in [-l, l] {
        let (a, b, t) = (c + v(x, s.y, -w), c + v(x, s.y, w), c + v(x, s.y + h, 0.0));
        if x > 0.0 { m.tri(a, t, b, wall.0, 225, wall.1) } else { m.tri(a, b, t, wall.0, 225, wall.1) }
    }
    for g in [-1.0f32, 1.0] {
        m.cube(c + v(0.0, s.y + h * 0.5 + 0.02, g * w * 0.52), v(s.x + 0.6, 0.14, w * 1.24), 0.0, g * (h / w).atan(), roof, 230, 30, 0, TIN);
    }
}

/// A water tower: a riveted tank on four braced legs, its riser, a hut below.
fn watertower() -> Mesh {
    let mut m = Mesh::default();
    let (paint, band, leg) = (0xb9b8a6, 0x9c4a36, 0x7f8480);
    let (h, spread) = (13.0f32, 3.6f32);
    let at = |k: usize, t: f32| { let (s, c) = (k as f32 * FRAC_PI_2 + 0.785).sin_cos(); v(c, 0.0, s) * (spread + 0.9 - 1.3 * t) + Vec3::Y * h * t };
    for k in 0..4 {
        m.cube(at(k, 0.0) - Vec3::Y * 0.7, v(1.5, 2.0, 1.5), 0.785, 0.0, 0xa8a59c, 225, 0, 0, CONCRETE);
        beam(&mut m, at(k, 0.0), at(k, 1.06), 0.42, leg);
        for f in 0..3 {
            let (a, b) = (f as f32 / 3.0 + 0.03, (f + 1) as f32 / 3.0);
            beam(&mut m, at(k, b), at((k + 1) % 4, b), 0.24, leg);
            beam(&mut m, at(k, a), at((k + 1) % 4, b), 0.13, leg);
            beam(&mut m, at((k + 1) % 4, a), at(k, b), 0.13, leg);
        }
    }
    m.cyl(0.0, 0.0, -1.0, h, 0.5, 0.5, 12, 0x8d8f88, 170, 60, STEEL);
    turned(&mut m, v(0.0, h, 0.0), &[(-0.7, 0.6, 0x8f8d80), (0.0, 2.6, 0x9d9c8c), (0.8, 3.7, paint), (1.6, 3.75, paint), (2.6, 3.75, band), (3.5, 3.75, paint), (5.0, 3.75, paint), (5.2, 3.95, leg), (6.6, 0.7, 0x8f9088), (7.0, 0.35, leg)], 28, 190, WORN);
    hoop(&mut m, v(0.0, h + 3.5, 0.0), 3.78, 0.1, 28, 0x8c4433);
    m.cyl(0.0, 0.0, h + 7.0, h + 7.6, 0.3, 0.12, 8, leg, 170, 60, STEEL);
    walk(&mut m, v(0.0, h + 0.75, 0.0), 3.7, 4.65, 20, 0x757a78);
    // The ladder, up one leg and over the walk.
    let (a, b) = (at(0, 0.0) + v(0.5, 0.0, 0.5), at(0, 1.0) + v(0.95, 1.0, 0.95));
    for g in [-0.25f32, 0.25] {
        beam(&mut m, a + v(g, 0.0, -g), b + v(g, 0.0, -g), 0.07, 0x5f6462);
    }
    for k in 0..22 {
        let p = a.lerp(b, k as f32 / 22.0);
        beam(&mut m, p + v(-0.25, 0.0, 0.25), p + v(0.25, 0.0, -0.25), 0.05, 0x5f6462);
    }
    shed(&mut m, v(0.4, 0.0, -5.4), v(4.4, 2.5, 3.0), (0xa89c86, CONCRETE), 0x8d6f58);
    m.cube(v(0.9, 1.0, -3.88), v(1.0, 2.0, 0.08), 0.0, 0.0, 0x4d5f58, 190, 40, 0, WORN);
    beam(&mut m, v(0.0, 0.35, 0.0), v(0.4, 0.35, -4.0), 0.44, 0x8d8f88);
    m
}

/// A grain elevator: six silos of poured concrete, the gallery along their
/// tops, the leg tower, a shed where trucks tip their load.
fn elevator() -> Mesh {
    let mut m = Mesh::default();
    let (con, dim, tin) = (0xbdb7a7, 0x9d9789, 0x98a0a0);
    let h = 13.5f32;
    for i in 0..3 {
        for g in [-1.0f32, 1.0] {
            let c = v(i as f32 * 4.5 - 6.2, 0.0, g * 2.25);
            turned(&mut m, c, &[(-1.6, 2.32, dim), (1.2, 2.32, con), (5.0, 2.3, con), (9.0, 2.3, con), (h - 0.4, 2.3, dim), (h - 0.3, 2.42, dim), (h, 2.42, dim), (h + 0.02, 0.0, dim)], 20, 220, CONCRETE);
            if g > 0.0 { m.cube(c + v(0.0, 0.9, 2.3), v(1.1, 1.5, 0.12), 0.0, 0.0, 0x5c5548, 190, 40, 0, WORN); }
        }
    }
    // The gallery over them and the tower that lifts the grain up there.
    shed(&mut m, v(-1.7, h, 0.0), v(13.4, 2.4, 3.2), (tin, TIN), 0x7f6a5c);
    for k in 0..6 {
        for g in [-1.0f32, 1.0] {
            m.cube(v(k as f32 * 2.2 - 7.2, h + 1.4, g * 1.63), v(0.9, 0.8, 0.06), 0.0, 0.0, if (k * 3 + (g > 0.0) as usize) % 4 == 0 { 0x20262a } else { 0x4a5a60 }, 60, 60, 0, PLAIN);
        }
    }
    m.cube(v(6.9, 9.4, 0.0), v(4.4, 22.0, 4.8), 0.0, 0.0, con, 220, 0, 0, CONCRETE);
    for y in [4.0f32, 8.6, 13.2, 17.6] {
        m.cube(v(6.9, y, 0.0), v(4.5, 0.18, 4.9), 0.0, 0.0, dim, 225, 0, 0, CONCRETE);
        m.cube(v(6.6, y + 2.0, 2.42), v(1.0, 1.3, 0.08), 0.0, 0.0, 0x2a3135, 70, 60, 0, PLAIN);
        m.cube(v(9.12, y + 2.0, 0.6), v(0.08, 1.3, 1.0), 0.0, 0.0, 0x2a3135, 70, 60, 0, PLAIN);
    }
    shed(&mut m, v(6.9, 20.4, 0.0), v(4.9, 0.5, 5.2), (dim, CONCRETE), 0x7f6a5c);
    // Spouts, a ladder in its cage, and the shed for the trucks.
    beam(&mut m, v(6.0, 19.0, 2.2), v(2.8, h + 1.8, 1.0), 0.5, 0x8d8f88);
    for g in [-0.3f32, 0.3] { beam(&mut m, v(6.0 + g, -0.5, -2.62), v(6.0 + g, 20.6, -2.62), 0.07, 0x5f6462); }
    for k in 0..28 { beam(&mut m, v(5.7, k as f32 * 0.74, -2.62), v(6.3, k as f32 * 0.74, -2.62), 0.05, 0x5f6462); }
    for k in 0..7 { hoop(&mut m, v(6.0, 3.0 + k as f32 * 2.8, -2.95), 0.42, 0.05, 8, 0x5f6462); }
    shed(&mut m, v(6.6, 0.0, 6.0), v(6.6, 4.2, 4.6), (0x8f9b98, TIN), 0x8a5a44);
    m.cube(v(9.93, 1.7, 6.0), v(0.08, 3.4, 3.2), 0.0, 0.0, 0x1d1b18, 230, 0, 0, PLAIN);
    m.cube(v(3.27, 1.7, 6.0), v(0.08, 3.4, 3.2), 0.0, 0.0, 0x1d1b18, 230, 0, 0, PLAIN);
    // What was spilt.
    turned(&mut m, v(1.2, -0.3, 6.6), &[(0.0, 1.9, 0xc9a860), (0.7, 0.9, 0xd2b26a), (1.0, 0.0, 0xd8ba74)], 12, 240, CONCRETE);
    m
}

/// A blast furnace that has gone out: the stack in its frame, three stoves,
/// the great pipe down to the dust catcher, the skip hoist, a chimney.
fn furnace() -> Mesh {
    let mut m = Mesh::default();
    let (iron, dark, pale) = (0x6e4a38, 0x4a3a32, 0x8d6a52);
    m.cube(v(0.0, -0.7, 0.0), v(13.0, 2.6, 12.0), 0.0, 0.0, 0x8b857a, 225, 0, 0, CONCRETE);
    let s = v(1.0, 0.6, 0.6);
    turned(&mut m, s, &[(0.0, 2.6, dark), (3.0, 2.7, iron), (4.4, 3.3, iron), (5.4, 3.35, pale), (12.0, 2.2, iron), (13.0, 2.2, dark), (14.4, 1.2, iron), (15.6, 1.2, dark)], 24, 215, WORN);
    for y in [5.6f32, 7.6, 9.6] { hoop(&mut m, s + Vec3::Y * y, 3.45 - (y - 5.4) * 0.17, 0.2, 20, dark); }
    hoop(&mut m, s + Vec3::Y * 3.4, 4.0, 0.7, 20, pale);
    for k in 0..10 { let (a, c) = (k as f32 / 10.0 * TAU).sin_cos(); beam(&mut m, s + v(c * 3.9, 3.3, a * 3.9), s + v(c * 2.7, 2.3, a * 2.7), 0.26, dark); }
    // Its frame, with floors.
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        beam(&mut m, s + v(x * 4.1, 0.0, z * 4.1), s + v(x * 2.9, 16.0, z * 2.9), 0.42, pale);
    }
    for (y, r) in [(6.4f32, 3.62f32), (11.0, 3.28), (15.8, 2.92)] {
        let c = |x: f32, z: f32| s + v(x * r, y, z * r);
        for (a, b) in [(c(-1.0, -1.0), c(1.0, -1.0)), (c(1.0, -1.0), c(1.0, 1.0)), (c(1.0, 1.0), c(-1.0, 1.0)), (c(-1.0, 1.0), c(-1.0, -1.0))] {
            beam(&mut m, a, b, 0.32, pale);
            beam(&mut m, a + Vec3::Y * 1.0, b + Vec3::Y * 1.0, 0.09, pale);
        }
    }
    m.cube(s + v(0.0, 16.0, 0.0), v(6.0, 0.2, 6.0), 0.0, 0.0, dark, 220, 40, 0, STEEL);
    // Stoves in a row.
    for k in 0..3 {
        let c = v(-5.0, 0.6, k as f32 * 3.5 - 3.4);
        turned(&mut m, c, &[(0.0, 1.55, dark), (0.6, 1.5, iron), (6.0, 1.5, pale), (11.0, 1.5, iron), (12.1, 1.1, iron), (12.6, 0.4, dark), (12.7, 0.0, dark)], 18, 210, WORN);
        hoop(&mut m, c + Vec3::Y * 4.2, 1.54, 0.12, 14, dark);
        hoop(&mut m, c + Vec3::Y * 9.4, 1.54, 0.12, 14, dark);
        beam(&mut m, c + v(1.3, 2.2, 0.0), c + v(2.6, 2.2, 0.0), 0.6, dark);
    }
    beam(&mut m, v(-2.3, 2.8, -4.6), v(-2.3, 2.8, 4.6), 0.9, iron);
    // The pipe from the top, over and down to the dust catcher.
    let bend = [s + v(0.0, 15.4, 0.0), s + v(0.6, 19.0, -0.6), s + v(1.8, 20.2, -1.9), s + v(3.2, 18.8, -3.4), v(5.0, 9.0, -4.6)];
    for w in bend.windows(2) { tube(&mut m, w[0], w[1], 0.62, 10, iron); }
    turned(&mut m, v(5.0, 0.6, -4.6), &[(1.6, 0.4, dark), (3.2, 1.6, iron), (7.2, 1.6, pale), (8.6, 0.62, iron)], 16, 215, WORN);
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { beam(&mut m, v(5.0 + x * 1.3, 0.4, -4.6 + z * 1.3), v(5.0 + x * 1.3, 4.0, -4.6 + z * 1.3), 0.24, dark); }
    // The skip hoist up to the top, and what it was fed from.
    truss(&mut m, v(2.0, 1.0, 9.6), v(1.0, 17.6, 2.0), 1.7, 1.2, 12, pale);
    m.cube(v(1.72, 6.4, 7.4), v(1.4, 1.1, 1.5), 0.0, 1.02, dark, 210, 60, 0, WORN);
    shed(&mut m, v(3.8, 0.0, 9.0), v(4.6, 3.2, 3.2), (0x7f6650, TIN), RUST);
    // The cast house, half its roof gone, and the chimney.
    shed(&mut m, v(6.6, 0.0, 2.6), v(5.4, 4.0, 6.0), (0x86705c, TIN), 0x6f4a36);
    m.cube(v(9.34, 1.5, 2.6), v(0.1, 3.0, 2.8), 0.0, 0.0, 0x17120f, 230, 0, 0, PLAIN);
    turned(&mut m, v(-5.0, 0.0, 7.4), &[(-1.0, 1.5, 0x8d5c47), (1.0, 1.35, 0x96634c), (12.0, 1.02, 0x96634c), (18.0, 0.86, 0xb9b2a4), (19.6, 0.82, 0x9c4a36), (21.0, 0.78, 0xb9b2a4), (21.2, 0.95, 0x6b4a3c), (21.8, 0.95, 0x6b4a3c), (21.8, 0.6, 0x1d1b18), (19.0, 0.6, 0x120f0d)], 18, 225, CONCRETE);
    m
}

/// A round pipe between two points.
fn tube(m: &mut Mesh, a: Vec3, b: Vec3, r: f32, n: usize, col: u32) {
    let z = (b - a).normalize_or(Vec3::Z);
    let x = if z.y.abs() > 0.95 { Vec3::X } else { Vec3::Y.cross(z).normalize() };
    let y = z.cross(x);
    let mut verts = Vec::new();
    let mut tris = Vec::new();
    for k in 0..n {
        let (s, c) = (k as f32 / n as f32 * TAU).sin_cos();
        let d = x * c + y * s;
        verts.push((a - z * r * 0.3 + d * r, d, col));
        verts.push((b + z * r * 0.3 + d * r, d, col));
        let (p, q) = (k * 2, (k + 1) % n * 2);
        tris.extend([[p, q, q + 1], [p, q + 1, p + 1]]);
    }
    m.shell(&verts, &tris, 205, WORN);
}

/// A lighthouse in red and white, the keeper's house at its foot.
fn lighthouse() -> Mesh {
    let mut m = Mesh::default();
    let (white, red, stone) = (0xe2ded2, 0xa8402e, 0x8f8a7e);
    m.cyl(0.0, 0.0, -2.4, 0.5, 4.4, 4.1, 24, stone, 230, 0, CONCRETE);
    let r = |y: f32| 2.5 - 0.85 * (y / 17.0).powf(0.8);
    let mut rings = Vec::new();
    for k in 0..5 {
        let (y0, y1) = (0.5 + k as f32 * 3.4, 0.5 + (k + 1) as f32 * 3.4);
        let col = if k % 2 == 0 { white } else { red };
        rings.extend([(y0, r(y0), col), (y1 - 0.01, r(y1), col)]);
    }
    rings.extend([(17.6, 1.75, white), (18.1, 2.5, white), (18.4, 2.5, stone), (18.41, 1.3, stone)]);
    turned(&mut m, Vec3::ZERO, &rings, 26, 200, CONCRETE);
    for (k, y) in [4.6f32, 9.4, 14.0].into_iter().enumerate() {
        let (s, c) = (k as f32 * 1.4 + 0.5).sin_cos();
        m.cube(v(c * r(y), y, s * r(y)), v(0.3, 1.1, 0.65), -(k as f32 * 1.4 + 0.5), 0.0, 0x2c3336, 80, 40, 0, PLAIN);
    }
    m.cube(v(2.42, 1.7, 0.0), v(0.3, 2.3, 1.2), 0.0, 0.0, 0x3d5a5c, 190, 40, 0, WORN);
    walk(&mut m, v(0.0, 18.42, 0.0), 1.2, 2.5, 18, 0x4b5254);
    // The lantern: glass between bars, a lamp in it, a copper cap.
    m.cyl(0.0, 0.0, 18.4, 19.1, 1.35, 1.35, 16, red, 190, 20, STEEL);
    m.cyl(0.0, 0.0, 19.1, 21.0, 0.42, 0.42, 10, 0xffe2a0, 60, 0, PLAIN);
    m.cube(v(0.0, 20.0, 0.0), v(0.9, 1.0, 0.9), 0.4, 0.0, 0xffe6a8, 60, 0, 220, PLAIN);
    for k in 0..12 {
        let (s, c) = (k as f32 / 12.0 * TAU).sin_cos();
        beam(&mut m, v(c * 1.28, 19.1, s * 1.28), v(c * 1.28, 21.1, s * 1.28), 0.1, 0x3b4245);
    }
    for y in [19.1f32, 20.1, 21.1] { hoop(&mut m, v(0.0, y, 0.0), 1.28, 0.1, 16, 0x3b4245); }
    turned(&mut m, Vec3::ZERO, &[(21.05, 1.65, 0x4d7466), (21.3, 1.6, 0x5b8878), (22.3, 0.75, 0x5b8878), (22.7, 0.2, 0x4d7466), (23.6, 0.05, 0x4d7466)], 18, 150, STEEL);
    // House, wall, a boat on trestles.
    shed(&mut m, v(-0.4, 0.0, -6.0), v(6.6, 2.9, 4.4), (white, CONCRETE), 0xa65a3e);
    m.cube(v(-2.2, 4.4, -6.0), v(0.8, 1.6, 0.8), 0.0, 0.0, 0x9a6a54, 225, 0, 0, CONCRETE);
    for x in [-2.4f32, 1.6] { m.cube(v(x, 1.6, -3.78), v(0.9, 1.1, 0.08), 0.0, 0.0, 0x33474c, 80, 40, 0, PLAIN); }
    m.cube(v(-0.4, 1.1, -3.78), v(1.0, 2.1, 0.08), 0.0, 0.0, 0x3d6a6c, 190, 20, 0, WORN);
    for (a, b) in [(v(5.6, 0.0, -8.4), v(5.6, 0.0, 4.6)), (v(5.6, 0.0, 4.6), v(-5.2, 0.0, 5.4))] {
        let d = b - a;
        m.cube((a + b) * 0.5 + Vec3::Y * 0.1, v(0.45, 1.8, d.length()), d.x.atan2(d.z), 0.0, stone, 235, 0, 0, CONCRETE);
    }
let mut boat = Mesh::default();
    crate::props::hull(&mut boat, &[[-2.4, 0.7, 0.45, 0.8, 0.05], [-1.0, 0.92, 0.6, 0.74, 0.05], [0.6, 0.9, 0.55, 0.76, 0.05], [1.9, 0.55, 0.28, 0.92, 0.14], [2.8, 0.05, 0.03, 1.2, 0.4]], (0x3d6f86, PLAIN), (0x8a6d4c, WOOD), (0xd9d4c4, WOOD));
    m.put(boat, Quat::from_rotation_y(0.5) * Quat::from_rotation_z(0.12), v(3.9, 0.02, 2.0));
    m
}

/// A harbour crane on its portal, the jib raised over what it was unloading.
fn crane() -> Mesh {
    let mut m = Mesh::default();
    let (paint, dark, blue) = (0xc99a36, 0x3f464a, 0x4f7482);
    for g in [-1.0f32, 1.0] {
        beam(&mut m, v(-7.4, 0.05, g * 3.6), v(7.4, 0.05, g * 3.6), 0.3, 0x6b5446);
        for x in [-3.4f32, 3.4] {
            m.cube(v(x, 0.6, g * 3.6), v(2.3, 0.9, 0.8), 0.0, 0.0, dark, 200, 60, 0, WORN);
            beam(&mut m, v(x, 0.9, g * 3.6), v(x * 0.62, 8.4, g * 2.4), 0.72, paint);
        }
        beam(&mut m, v(-3.1, 3.0, g * 3.3), v(3.1, 3.0, g * 3.3), 0.42, paint);
    }
    for x in [-1.0f32, 1.0] { beam(&mut m, v(x * 2.5, 6.4, -2.7), v(x * 2.5, 6.4, 2.7), 0.42, paint); }
    m.cube(v(0.0, 8.6, 0.0), v(5.4, 0.5, 5.8), 0.0, 0.0, paint, 200, 40, 0, WORN);
    walk(&mut m, v(0.0, 8.9, 0.0), 1.9, 3.3, 16, 0x5a6164);
    m.cyl(0.0, 0.0, 8.8, 9.8, 1.9, 1.7, 20, dark, 170, 90, STEEL);
    // Built looking along +x, then turned on its ring.
    let mut top = Mesh::default();
    top.cube(v(-1.4, 11.6, 0.0), v(5.4, 3.4, 3.6), 0.0, 0.0, paint, 195, 40, 0, WORN);
    top.cube(v(-1.4, 13.4, 0.0), v(5.7, 0.2, 3.9), 0.0, 0.0, blue, 200, 40, 0, TIN);
    top.cube(v(-4.5, 11.0, 0.0), v(1.5, 2.8, 3.2), 0.0, 0.0, 0x77756c, 225, 0, 0, CONCRETE);
    for z in [-1.0f32, 1.0] { top.cube(v(-1.4, 12.0, z * 1.83), v(3.4, 0.9, 0.06), 0.0, 0.0, 0x2e3a3f, 70, 60, 0, PLAIN); }
    top.cube(v(2.2, 11.4, 1.3), v(1.9, 2.3, 1.5), 0.0, 0.0, blue, 190, 40, 0, WORN);
    top.cube(v(3.18, 11.8, 1.3), v(0.06, 1.3, 1.2), 0.0, 0.0, 0x26343a, 50, 80, 0, PLAIN);
    let (foot, tip, mast) = (v(1.2, 10.4, -0.2), v(12.6, 24.0, -0.2), v(-2.2, 18.2, -0.2));
    truss(&mut top, foot, tip, 1.3, 1.3, 13, paint);
    for z in [-1.0f32, 1.0] {
        beam(&mut top, v(-0.2, 13.2, z * 1.3), mast + v(0.0, 0.0, z * 0.5), 0.3, paint);
        beam(&mut top, v(-3.8, 13.2, z * 1.3), mast + v(0.0, 0.0, z * 0.5), 0.3, paint);
        beam(&mut top, mast + v(0.0, 0.0, z * 0.4), tip + v(-0.4, 0.4, z * 0.4), 0.08, 0x2c2b29);
    }
    top.cyl(tip.x, tip.z, tip.y - 0.4, tip.y + 0.4, 0.7, 0.7, 12, dark, 170, 80, STEEL);
    for z in [-0.18f32, 0.18] { beam(&mut top, tip + v(0.5, 0.0, z), v(tip.x + 0.5, 4.6, tip.z + z), 0.06, 0x2c2b29); }
    top.cube(v(tip.x + 0.5, 4.2, tip.z), v(0.6, 0.8, 0.5), 0.0, 0.0, 0xc8a030, 190, 60, 0, WORN);
    m.put(top, Quat::from_rotation_y(2.4), Vec3::ZERO);
    // Boxes under it.
    for (x, y, z, yaw, col) in [(-5.2f32, 0.9f32, 0.4f32, 1.5f32, 0x8a4634), (-5.1, 3.4, 0.2, 1.62, 0x3f6470), (5.6, 0.9, -1.0, 1.4, 0x6f7f4a)] {
        m.cube(v(x, y, z), v(6.0, 2.5, 2.4), yaw, 0.0, col, 205, 30, 0, TIN);
    }
    m
}

/// A fort of rammed earth, long given up: four towers, one of them down, a
/// gate to +x, a keep inside the walls.
fn ksar() -> Mesh {
    let mut m = Mesh::default();
    let (mud, dim, pale) = (0xcf955a, 0xba844e, 0xd8a267);
    let half = 6.4f32;
    // A wall that leans in, broken off along its top.
    let wall = |m: &mut Mesh, a: Vec3, b: Vec3, h: f32, seed: u32| {
        let n = ((b - a).length() / 0.9).ceil() as usize;
        let out = (b - a).normalize().cross(Vec3::Y);
        let top = |k: usize| {
            let t = k as f32 * 0.9;
            let gone = (vnoise(t * 0.33 + seed as f32 * 7.0, 1.5, 881) - 0.35).max(0.0) * 3.4;
            (h - gone - 0.35 * vnoise(t * 1.7, seed as f32, 882)).max(0.7)
        };
        for k in 0..n {
            let (p, q) = (a.lerp(b, k as f32 / n as f32), a.lerp(b, (k + 1) as f32 / n as f32));
            let (h0, h1) = (top(k), top(k + 1));
            let side = |p: Vec3, y: f32, g: f32| p + out * g * (0.62 - 0.055 * y.max(0.0)) + Vec3::Y * y;
            for g in [-1.0f32, 1.0] {
                let mut y = -1.4f32;
                for (i, f) in [0.12f32, 0.55, 1.0].into_iter().enumerate() {
                    let (y0, y1, low) = (h0 * f, h1 * f, y);
                    let base = |h: f32| if low < 0.0 { low } else { h * [0.0, 0.12, 0.55][i] };
                    let (c0, c1, c2, c3) = (side(p, base(h0), g), side(q, base(h1), g), side(q, y1, g), side(p, y0, g));
                    let col = if i == 0 { dim } else if (k + i) % 3 == 0 { pale } else { mud };
                    if g > 0.0 { m.quad(c0, c1, c2, c3, col, 240, 0, 0, ADOBE) } else { m.quad(c0, c3, c2, c1, col, 240, 0, 0, ADOBE) }
                    y = 0.0;
                }
            }
            m.quad(side(p, h0, 1.0), side(q, h1, 1.0), side(q, h1, -1.0), side(p, h0, -1.0), pale, 240, 0, 0, ADOBE);
        }
    };
    let c = |x: f32, z: f32| v(x * half, 0.0, z * half);
    wall(&mut m, c(-1.0, -1.0), c(1.0, -1.0), 4.2, 1);
    wall(&mut m, c(-1.0, 1.0), c(-1.0, -1.0), 4.4, 2);
    wall(&mut m, c(1.0, 1.0), c(-1.0, 1.0), 4.0, 3);
    wall(&mut m, c(1.0, -1.0), v(half, 0.0, -1.7), 4.3, 4);
    wall(&mut m, v(half, 0.0, 1.7), c(1.0, 1.0), 4.3, 5);
    // Towers: square, leaning in, a row of merlons; the last one has come down.
    let tower = |m: &mut Mesh, at: Vec3, w: f32, h: f32, whole: bool| {
        let r = |y: f32| w * 0.5 * (1.0 - 0.022 * y);
        let ys = [-1.4f32, 0.5, h * 0.4, h * 0.72, h];
        for (i, p) in ys.windows(2).enumerate() {
            for k in 0..4 {
                let q = Quat::from_rotation_y(k as f32 * FRAC_PI_2);
                let e = |s: f32, y: f32| at + q * v(r(y), y, s * r(y));
                m.quad(e(1.0, p[0]), e(-1.0, p[0]), e(-1.0, p[1]), e(1.0, p[1]), [dim, mud, pale, mud][(i + k) % 4], 240, 0, 0, ADOBE);
            }
        }
        m.cube(at + Vec3::Y * (h - 0.25), v(r(h) * 2.0 - 0.1, 0.3, r(h) * 2.0 - 0.1), 0.0, 0.0, dim, 240, 0, 0, ADOBE);
        if !whole { return; }
        for k in 0..4 {
            let q = Quat::from_rotation_y(k as f32 * FRAC_PI_2);
            for s in [-1.0f32, -0.33, 0.33, 1.0] {
                let l = r(h) - 0.26;
                m.cube(at + q * v(l, h + 0.42, s * l), v(0.5, 0.9, 0.62), 0.0, 0.0, mud, 240, 0, 0, ADOBE);
            }
            m.cube(at + q * v(r(h * 0.7) - 0.02, h * 0.66, 0.0), v(0.12, 0.9, 0.34), k as f32 * FRAC_PI_2, 0.0, 0x33261a, 240, 0, 0, PLAIN);
            // Ends of the floor beams.
            for s in [-0.5f32, 0.0, 0.5] { m.cube(at + q * v(r(h * 0.5) + 0.12, h * 0.5, s * r(h * 0.5)), v(0.5, 0.16, 0.16), k as f32 * FRAC_PI_2, 0.0, 0x5d4530, 230, 0, 0, WOOD); }
        }
    };
    tower(&mut m, c(-1.0, -1.0), 3.4, 7.4, true);
    tower(&mut m, c(1.0, -1.0), 3.2, 6.6, true);
    tower(&mut m, c(-1.0, 1.0), 3.2, 6.8, true);
    tower(&mut m, c(1.0, 1.0), 3.0, 1.7, false);
    for g in [-1.0f32, 1.0] { tower(&mut m, v(half, 0.0, g * 2.2), 1.5, 5.4, false); }
    m.cube(v(half, 4.6, 0.0), v(1.2, 1.5, 4.4), 0.0, 0.0, mud, 240, 0, 0, ADOBE);
    beam(&mut m, v(half, 3.8, -1.7), v(half, 3.8, 1.7), 0.4, 0x5d4530);
    tower(&mut m, v(-2.2, 0.0, -1.6), 5.4, 5.2, true);
    m.cube(v(1.9, 1.2, -4.1), v(3.4, 2.6, 2.9), 0.0, 0.0, mud, 240, 0, 0, ADOBE);
    m.cube(v(1.9, 2.55, -4.1), v(3.6, 0.2, 3.1), 0.0, 0.0, pale, 240, 0, 0, ADOBE);
    // Rubble of the tower that fell.
    for k in 0..22 {
        let (a, d) = (k as f32 * 2.4 + 0.3, 1.2 + (k * 5 % 9) as f32 * 0.4);
        let s = 0.3 + (k * 3 % 5) as f32 * 0.17;
        m.cube(c(1.0, 1.0) + v(a.cos() * d, 0.12 + s * 0.2, a.sin() * d), v(s * 1.3, s * 0.8, s), a * 1.7, 0.3, if k % 2 == 0 { mud } else { dim }, 240, 0, 0, ADOBE);
    }
    m
}

/// A transport that came down short of the strip and broke behind the wing.
fn plane() -> Mesh {
    let mut m = Mesh::default();
    let (skin, belly, dark, stripe) = (0xb9beb8, 0x8b918e, 0x1c1a18, 0x8f3b30);
    // Ribs of the body from nose to tail: along, height of the middle, half width, half height.
    let body = |m: &mut Mesh, ribs: &[[f32; 4]], open: [bool; 2]| {
        const N: usize = 18;
        let p = |r: &[f32; 4], k: usize| { let (s, c) = (k as f32 / N as f32 * TAU).sin_cos(); v(r[0], r[1] + s * r[3], c * r[2]) };
        let (mut verts, mut tris) = (Vec::new(), Vec::new());
        // Strips along her length, each of one colour, so the stripe keeps its edge.
        for (off, sign) in [(1.0f32, 1.0f32), (0.94, -1.0)] {
            for k in 0..N {
                let mid = ((k as f32 + 0.5) / N as f32 * TAU).sin();
                let col = if sign < 0.0 { 0x34322e } else if mid < -0.35 { belly } else if (0.1..0.45).contains(&mid) { stripe } else { skin };
                let first = verts.len();
                for (i, r) in ribs.iter().enumerate() {
                    let (a, b) = (ribs[i.saturating_sub(1)], ribs[(i + 1).min(ribs.len() - 1)]);
                    let lean = -((b[2] - a[2]) + (b[3] - a[3])) * 0.5 / (b[0] - a[0]);
                    let q = [r[0], r[1], r[2] * off, r[3] * off];
                    for e in [k, k + 1] {
                        let (s, c) = (e as f32 / N as f32 * TAU).sin_cos();
                        verts.push((p(&q, e), v(lean, s, c).normalize() * sign, col));
                    }
                    if i + 1 < ribs.len() {
                        let (a, b) = (first + i * 2, first + i * 2 + 1);
                        tris.extend(if sign > 0.0 { [[a, b, b + 2], [a, b + 2, a + 2]] } else { [[a, b + 2, b], [a, a + 2, b + 2]] });
                    }
                }
            }
        }
        m.shell(&verts, &tris, 150, WORN);
        // The torn end: ribs stand out of the skin.
        for (j, r) in [ribs[0], ribs[ribs.len() - 1]].iter().enumerate() {
            if !open[j] { continue; }
            let g = if j == 0 { -1.0 } else { 1.0 };
            for k in 0..N {
                let (a, b) = (p(r, k), p(r, k + 1));
                let far = v(g * (0.25 + 0.75 * ((k * 5 % 7) as f32 / 6.0)), 0.0, 0.0);
                m.tri(a, (a + b) * 0.5 + far, b, belly, 170, WORN);
                m.tri(a, b, (a + b) * 0.5 + far, 0x34322e, 200, PLAIN);
                if k % 3 == 0 { beam(m, a, a + far * 1.3, 0.09, 0x5a5c58); }
            }
        }
    };
    let mut front = Mesh::default();
    body(&mut front, &[[8.6, 1.35, 0.25, 0.25], [8.1, 1.45, 0.9, 0.85], [7.0, 1.6, 1.45, 1.4], [5.6, 1.75, 1.8, 1.8], [3.0, 1.8, 1.9, 1.9], [0.0, 1.8, 1.9, 1.9], [-2.4, 1.8, 1.9, 1.9]], [false, true]);
    for (z, t) in [(-0.62f32, 0.28f32), (0.62, -0.28)] { front.cube(v(7.35, 2.62, z), v(0.9, 0.55, 1.05), t, -0.5 * t.signum() * 0.4, 0x1e2a30, 50, 90, 0, PLAIN); }
    for k in 0..5 { for g in [-1.0f32, 1.0] { front.cube(v(4.6 - k as f32 * 1.35, 2.35, g * 1.82), v(0.42, 0.5, 0.1), 0.0, 0.0, 0x1e2a30, 60, 80, 0, PLAIN); } }
    // One wing still on her, high on the back, the engine torn half off.
    let wing = |m: &mut Mesh, root: Vec3, tip: Vec3, c0: f32, c1: f32, col: u32| {
        let e = |p: Vec3, c: f32, t: f32, up: f32| p + v(t * c, up, 0.0);
        for (a, b) in [(0.5f32, 0.12f32), (0.12, -0.5)] {
            let up = |t: f32, c: f32| if t.abs() > 0.4 { 0.0 } else { c * 0.075 };
            m.quad(e(root, c0, a, up(a, c0)), e(tip, c1, a, up(a, c1)), e(tip, c1, b, up(b, c1)), e(root, c0, b, up(b, c0)), col, 160, 60, 0, WORN);
            m.quad(e(root, c0, b, -up(b, c0)), e(tip, c1, b, -up(b, c1)), e(tip, c1, a, -up(a, c1)), e(root, c0, a, -up(a, c0)), belly, 170, 60, 0, WORN);
        }
        m.quad(e(tip, c1, 0.5, 0.0), e(tip, c1, 0.12, c1 * 0.075), e(tip, c1, -0.5, 0.0), e(tip, c1, 0.12, -c1 * 0.075), belly, 170, 60, 0, WORN);
    };
    let engine = |m: &mut Mesh, at: Vec3, tilt: f32| {
        let mut n = Mesh::default();
        n.cyl(0.0, 0.0, -1.7, 1.2, 0.5, 0.72, 14, skin, 160, 60, WORN);
        n.cyl(0.0, 0.0, 1.2, 1.5, 0.72, 0.6, 14, dark, 160, 60, STEEL);
        n.cyl(0.0, 0.0, 1.5, 2.1, 0.3, 0.05, 10, 0x9c4a36, 150, 60, STEEL);
        for k in 0..4 { let (s, c) = (k as f32 * FRAC_PI_2 + 0.3).sin_cos(); beam(&mut n, v(0.0, 1.75, 0.0), v(c * 1.7, 1.3 - 0.5 * (k % 2) as f32, s * 1.7), 0.2, 0x2a2c2c); }
        m.put(n, Quat::from_rotation_z(-FRAC_PI_2 + tilt), at);
    };
    wing(&mut front, v(1.6, 3.5, 1.2), v(0.9, 3.0, 9.4), 3.4, 1.9, skin);
    engine(&mut front, v(2.6, 2.9, 4.6), -0.25);
    m.put(front, Quat::from_rotation_y(0.12) * Quat::from_rotation_z(-0.07) * Quat::from_rotation_x(0.12), v(1.6, -0.55, 0.4));
    // The tail, slewed round and fallen on its side a little.
    let mut tail = Mesh::default();
    body(&mut tail, &[[2.6, 1.8, 1.9, 1.9], [0.0, 1.85, 1.85, 1.85], [-3.0, 2.25, 1.35, 1.4], [-5.6, 2.75, 0.65, 0.75], [-6.6, 2.95, 0.2, 0.3]], [true, false]);
    let fin = [v(-3.0, 3.4, 0.0), v(-6.7, 3.1, 0.0), v(-7.1, 7.2, 0.0), v(-5.5, 7.4, 0.0)];
    for g in [-1.0f32, 1.0] {
        let f = fin.map(|p| p + v(0.0, 0.0, 0.11 * g));
        if g > 0.0 { tail.quad(f[3], f[2], f[1], f[0], stripe, 170, 40, 0, WORN) } else { tail.quad(f[0], f[1], f[2], f[3], stripe, 170, 40, 0, WORN) }
        wing(&mut tail, v(-5.2, 3.0, g * 0.3), v(-5.9, 3.1, g * 3.9), 1.9, 1.1, skin);
    }
    for w in [(0, 3), (3, 2), (2, 1)] { beam(&mut tail, fin[w.0], fin[w.1], 0.24, skin); }
    m.put(tail, Quat::from_rotation_y(-0.62) * Quat::from_rotation_x(-0.2), v(-5.2, -0.45, -1.0));
    // The other wing on the ground, crates out of the hold.
    let mut lost = Mesh::default();
    wing(&mut lost, v(0.0, 0.0, 0.0), v(-0.7, 0.1, 7.6), 3.3, 1.9, skin);
    engine(&mut lost, v(1.0, 0.1, 3.0), 0.1);
    m.put(lost, Quat::from_rotation_y(2.5) * Quat::from_rotation_z(0.05), v(2.0, 0.42, -2.6));
    for (k, (x, z)) in [(-2.6f32, 1.6f32), (-3.4, 2.8), (-1.6, 3.4), (-3.1, 0.2), (-4.6, 3.9)].into_iter().enumerate() {
        m.cube(v(x, 0.35, z), v(1.1, 0.9, 0.9), k as f32 * 1.3, 0.1, if k % 2 == 0 { 0x8a6f48 } else { 0x5f6a4c }, 230, 0, 0, WOOD);
    }
    m
}

/// Three pipes on a trestle, a bay of six metres along z; `end`: where they come down to the ground.
fn rack(end: bool) -> Mesh {
    let mut m = Mesh::default();
    let (pale, rust, dark) = (0x9a9484, 0x7d5a40, 0x47423c);
    let y = 4.3;
    for (k, (r, c)) in [(0.3f32, pale), (0.2, rust), (0.24, 0x85806f)].into_iter().enumerate() {
        let x = k as f32 * 0.8 - 0.8;
        if end {
            tube(&mut m, v(x, y + r, -3.0), v(x, y + r, 0.4), r, 9, c);
            tube(&mut m, v(x, y + r, 0.4), v(x, y - 0.6, 1.3), r, 9, c);
            tube(&mut m, v(x, y - 0.6, 1.3), v(x, -0.4, 1.3), r, 9, c);
            m.cube(v(x, 0.8, 1.3), v(r * 2.0 + 0.24, 0.22, r * 2.0 + 0.24), 0.0, 0.0, dark, 210, 60, 0, WORN);
        } else {
            tube(&mut m, v(x, y + r, -3.0), v(x, y + r, 3.0), r, 9, c);
            m.cube(v(x, y + r, 1.4), v(r * 2.0 + 0.16, r * 2.0 + 0.16, 0.2), 0.0, 0.0, dark, 210, 60, 0, WORN);
        }
    }
    for x in [-1.25f32, 1.25] {
        m.cube(v(x, 0.1, -1.6), v(0.6, 0.5, 0.6), 0.0, 0.0, 0x8b857a, 225, 0, 0, CONCRETE);
        beam(&mut m, v(x, 0.2, -1.6), v(x * 0.92, y, -1.6), 0.22, dark);
    }
    beam(&mut m, v(-1.45, y - 0.1, -1.6), v(1.45, y - 0.1, -1.6), 0.24, dark);
    beam(&mut m, v(-1.2, 1.4, -1.6), v(1.16, y - 0.3, -1.6), 0.1, dark);
    m
}

/// Pipes from a refinery in a works (land.rs) to the tanks nearest to it, up
/// out of the way of whatever drives below. Drawn only.
pub fn pipes(w: &World, pit: &crate::land::Works) -> Vec<Prop> {
    let mut out = Vec::new();
    let sites = w.info["id"].as_str().and_then(crate::cat::map).and_then(|m| m["center"]["refineries"].as_array());
    for s in sites.into_iter().flatten() {
        let at = v(s[0].as_f64().unwrap_or(0.0) as f32, 0.0, s[1].as_f64().unwrap_or(0.0) as f32);
        if !pit.at(w, at.x, at.z) {
            continue;
        }
        let mut tanks: Vec<Vec3> = w.civ.iter().filter(|c| c.model.contains(":tank:")).map(|c| v(c.x, 0.0, c.z)).collect();
        tanks.sort_by(|a, b| a.distance(at).total_cmp(&b.distance(at)));
        let mut ways: Vec<Vec3> = Vec::new();
        for t in tanks {
            let d = (t - at).normalize_or(Vec3::X);
            if ways.len() == 3 || ways.iter().any(|o| o.dot(d) > 0.5) {
                continue;
            }
            let (a, b) = (at + d * 9.0, t - d * 5.6);
            // Not over a roof on the way.
            let clear = w.civ.iter().all(|c| {
                let k = (v(c.x, 0.0, c.z) - a).dot(d).clamp(0.0, (b - a).length());
                v(c.x, 0.0, c.z).distance(t) < 0.5 || (a + d * k).distance(v(c.x, 0.0, c.z)) > c.w.max(c.d) * 0.5 + 1.8
            });
            if !clear {
                continue;
            }
            ways.push(d);
            let n = ((b - a).length() / 6.0).round().max(2.0);
            let len = (b - a).length() / n;
            for i in 0..n as usize {
                let (first, last) = (i == 0, i + 1 == n as usize);
                let p = a + d * (i as f32 + 0.5) * len;
                let yaw = d.x.atan2(d.z) + if first { std::f32::consts::PI } else { 0.0 };
                out.push(Prop { id: if first || last { "env:rack_end" } else { "env:rack" }.into(), at: v(p.x, w.height(p.x, p.z), p.z), scale: v(1.0, 1.0, len / 6.0), yaw, tint: [0.9, 0.88, 0.85, 3.0], dust: [0.0; 4] });
            }
        }
    }
    out
}

pub fn add_models(out: &mut Models) {
    add(out, rack(false), "env:rack");
    add(out, rack(true), "env:rack_end");
    add(out, watertower(), "mark:watertower");
    add(out, elevator(), "mark:elevator");
    add(out, furnace(), "mark:furnace");
    add(out, lighthouse(), "mark:lighthouse");
    add(out, crane(), "mark:crane");
    add(out, ksar(), "mark:ksar");
    add(out, plane(), "mark:plane");
}
