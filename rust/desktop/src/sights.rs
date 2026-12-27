//! One of a kind: a mill, a grounded balloon, a giant stone head, a hockey
//! rink on a frozen pond. Each stands once on a map, in its emptiest places,
//! where there is nothing else to look at for a screen around.
use crate::assets3d::{Models, World};
use crate::dressing::hash;
use crate::props::Mesh;
use crate::scenes::{dice, v, Set, ADOBE, CLOTH, CONCRETE, GREY, OAK, PLAIN, STEEL, STONE, STRAW, TIN, WOOD, WORN};
use glam::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const WATER: u32 = 0x2f5f68;

/// A flat patch with an uneven edge, `r` across its middle.
fn patch(s: &mut Set, x: f32, z: f32, r: [f32; 2], y: f32, col: u32, rough: u8, seed: usize) {
    let n = 26;
    let mut verts = vec![(v(x, y, z), Vec3::Y, col)];
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU;
        let k = 1.0 + 0.07 * (a * 3.0 + seed as f32).sin() + 0.05 * (a * 5.0 + seed as f32 * 2.0).cos();
        verts.push((v(x + a.cos() * r[0] * k, y, z + a.sin() * r[1] * k), Vec3::Y, col));
    }
    let tris: Vec<[usize; 3]> = (0..n).map(|i| [0, 1 + (i + 1) % n, 1 + i]).collect();
    // No snow lies on water: a trace of light keeps it off.
    s.0.shell_of(&verts, &tris, rough, 0, if rough < 200 { 3 } else { 0 }, PLAIN);
}
/// Boulders and rubble strewn in a ring.
fn strew(s: &mut Set, n: usize, r: [f32; 2], size: f32, col: u32, seed: usize) {
    for i in 0..n {
        let (a, d, q) = (dice(i, seed) * TAU, r[0] + (r[1] - r[0]) * dice(i, seed + 1), size * (0.5 + 0.8 * dice(i, seed + 2)));
        s.turned([a.cos() * d, q * 0.3, a.sin() * d], [q, q * 0.75, q * 1.2], a * 3.0, 0.25, if i % 3 == 0 { col - 0x0c0c0c } else { col }, CONCRETE);
    }
}
fn wheel(r: f32, w: f32, col: u32) -> Mesh {
    let mut m = Mesh::default();
    m.cyl(0.0, 0.0, -w, w, r, r, 16, col, 230, 0, WOOD);
    m.cyl(0.0, 0.0, -w - 0.03, w + 0.03, r * 0.22, r * 0.22, 8, 0x2e2822, 200, 0, WOOD);
    m
}
fn barrow(s: &mut Set, x: f32, z: f32, yaw: f32, load: u32) {
    let mut t = Set::default();
    t.cube([0.0, 0.48, 0.0], [0.6, 0.3, 0.85], 0x4f6f58, WORN).heap(0.0, 0.0, 0.32, 0.78, load);
    t.0.put(wheel(0.2, 0.05, 0x26272a), Quat::from_rotation_z(FRAC_PI_2), v(0.0, 0.2, 0.62));
    for e in [-0.24f32, 0.24] {
        t.bar(v(e, 0.42, 0.5), v(e * 1.2, 0.62, -1.05), 0.05, OAK).bar(v(e, 0.4, -0.3), v(e, 0.0, -0.4), 0.05, OAK);
    }
    s.put(t.take(), yaw, [x, 0.0, z]);
}

fn mill() -> Mesh {
    let mut s = Set::default();
    let lime = 0xd9d2c0;
    s.0.cyl(0.0, 0.0, 0.0, 1.1, 2.15, 2.0, 18, 0x8f887a, 230, 0, CONCRETE);
    s.0.cyl(0.0, 0.0, 1.1, 5.4, 1.96, 1.42, 18, lime, 225, 0, ADOBE);
    s.0.cyl(0.0, 0.0, 5.4, 5.62, 1.6, 1.6, 18, OAK, 225, 0, WOOD);
    s.0.cyl(0.0, 0.0, 5.62, 6.5, 1.55, 0.85, 14, 0x5e4636, 235, 0, WOOD);
    s.0.cyl(0.0, 0.0, 6.5, 7.0, 0.85, 0.08, 14, 0x543e30, 235, 0, WOOD);
    s.cube([0.0, 0.95, 2.02], [0.95, 1.9, 0.2], 0x4b3a2a, WOOD).cube([0.0, 1.98, 2.0], [1.25, 0.16, 0.3], STONE, CONCRETE);
    for (a, y) in [(0.0f32, 3.4), (1.9, 2.7), (-1.8, 3.9), (3.1, 3.2)] {
        let r = 1.98 - (y - 1.1) * 0.126;
        s.turned([a.sin() * r, y, a.cos() * r], [0.42, 0.62, 0.12], a, 0.0, 0x20262a, PLAIN).turned([a.sin() * r, y - 0.36, a.cos() * r], [0.56, 0.1, 0.2], a, 0.0, STONE, CONCRETE);
    }
    // The shaft, and the pole that turns the cap to the wind.
    s.bar(v(0.0, 6.0, 0.8), v(0.0, 6.12, 2.35), 0.24, 0x4b3a2a).bar(v(0.0, 6.0, -1.2), v(0.0, 0.5, -4.2), 0.14, OAK).bar(v(-0.9, 5.7, -1.1), v(0.0, 1.5, -3.7), 0.08, OAK).bar(v(0.9, 5.7, -1.1), v(0.0, 1.5, -3.7), 0.08, OAK);
    s.0.put({ let mut m = wheel(0.62, 0.12, 0x8f887a); m.cyl(0.0, 0.0, 0.1, 0.16, 0.16, 0.16, 8, 0x2a2622, 200, 0, WOOD); m }, Quat::from_rotation_x(1.25), v(-1.5, 0.62, 2.35));
    for i in 0..5 {
        s.heap(1.55 + (i % 3) as f32 * 0.5, 2.3 + (i / 3) as f32 * 0.45, 0.3, 0.5, 0xc2b08a);
    }
    s.take()
}
/// Its four sails, about the shaft.
fn sails() -> Mesh {
    let mut s = Set::default();
    for k in 0..4 {
        let mut a = Set::default();
        a.bar(v(0.0, 0.0, 0.0), v(0.0, 4.5, 0.0), 0.16, OAK);
        for i in 0..11 {
            a.cube([0.42, 0.95 + i as f32 * 0.34, 0.03], [0.95, 0.05, 0.05], GREY, WOOD);
        }
        a.cube([0.88, 2.65, 0.03], [0.05, 3.5, 0.05], GREY, WOOD).cube([0.45, 2.65, -0.01], [0.05, 3.5, 0.05], GREY, WOOD);
        a.turned([0.5, 2.9 - (k % 2) as f32 * 0.3, 0.07], [0.78, 2.9 - (k % 2) as f32 * 0.6, 0.03], 0.1, 0.0, 0xddd3bb, CLOTH);
        s.0.put(a.take(), Quat::from_rotation_z(k as f32 * FRAC_PI_2), Vec3::ZERO);
    }
    s.0.put({ let mut m = Mesh::default(); m.cyl(0.0, 0.0, -0.15, 0.2, 0.26, 0.2, 10, 0x3e3024, 200, 0, WOOD); m }, Quat::from_rotation_x(FRAC_PI_2), Vec3::ZERO);
    s.take()
}

fn vineyard() -> Mesh {
    let mut s = Set::default();
    for row in 0..7 {
        let z = row as f32 * 1.55 - 5.0;
        for i in 0..5 {
            s.post(i as f32 * 2.3 - 4.6, z, 0.0, 1.35, 0.05, OAK, WOOD);
        }
        s.cube([0.0, 0.8, z], [9.2, 0.02, 0.02], 0x8c8f90, STEEL).cube([0.0, 1.25, z], [9.2, 0.02, 0.02], 0x8c8f90, STEEL).cube([0.0, 0.03, z], [9.6, 0.08, 0.5], 0x6e563c, PLAIN);
        for i in 0..50 {
            let (k, x) = (i + row * 61, i as f32 * 0.182 - 4.45);
            let c = [0x5b7a34, 0x6c8a3a, 0x4c6b30, 0x80903e][(dice(k, 301) * 4.0) as usize % 4];
            let h = 0.22 + 0.22 * dice(k, 302);
            s.turned([x, 0.72 + 0.6 * dice(k, 307), z + (dice(k, 303) - 0.5) * 0.3], [0.3, h, 0.26], dice(k, 304) * 3.0, dice(k, 305) * 1.4 - 0.7, c, PLAIN);
            if dice(k, 306) < 0.25 {
                s.turned([x + 0.1, 0.66, z + 0.2 * if i % 2 == 0 { 1.0 } else { -1.0 }], [0.12, 0.2, 0.12], 0.6, 0.0, 0x4c2a4e, PLAIN);
            }
        }
    }
    // Baskets of what has been picked, at the ends of the rows.
    for (x, z) in [(5.35f32, -3.4), (5.4, -0.3), (5.3, 2.7)] {
        s.post(x, z, 0.0, 0.42, 0.3, 0xa9875a, CLOTH);
        s.heap(x, z, 0.27, 0.56, 0x54305a);
    }
    s.take()
}

fn balloon() -> Mesh {
    let mut s = Set::default();
    // The bag, half its air gone, lies downwind of the basket.
    let (n, m) = (18usize, 12usize);
    let hues = [0xb8402c, 0xe3b23c, 0xe9e3d3, 0x2f6a86];
    let at = |i: usize, j: usize| {
        let (t, a) = (i as f32 / m as f32, j as f32 / n as f32 * PI);
        let r = (t * PI).sin().max(0.0).powf(0.62) * (1.0 - 0.32 * t);
        let sag = 1.0 + 0.13 * (t * 11.0 + a * 2.0).sin() * (a * 3.0).cos();
        v(a.cos() * r * 3.1 * sag, a.sin() * r * 2.15 * sag * (0.86 + 0.14 * (t * 9.0).sin()), t * 9.6 - 3.9)
    };
    for i in 0..m {
        for j in 0..n {
            s.0.quad(at(i, j + 1), at(i + 1, j + 1), at(i + 1, j), at(i, j), hues[j / 2 % 4], 215, 0, 0, CLOTH);
        }
    }
    s.turned([0.2, 0.55, -5.4], [1.3, 1.15, 1.25], 0.2, 1.35, 0xa9814e, CLOTH).turned([0.2, 0.55, -5.95], [1.42, 1.25, 0.14], 0.2, 0.0, 0x6b4a2c, CLOTH);
    for e in [-0.5f32, 0.5] {
        s.bar(v(e, 1.0, -4.85), v(e * 0.6, 0.75, -3.8), 0.05, 0xb0b4b6).bar(v(e, 0.15, -4.85), v(e * 0.6, 0.35, -3.8), 0.05, 0xb0b4b6);
    }
    for (x, z) in [(-3.9f32, -1.0f32), (3.9, -0.4), (-3.4, 3.2), (3.3, 3.6)] {
        s.bar(v(x * 0.72, 0.9, z), v(x * 1.12, 0.0, z - 0.3), 0.04, 0xcabf9e).post(x * 1.12, z - 0.3, 0.0, 0.3, 0.05, OAK, WOOD);
    }
    s.cube([1.9, 0.25, -5.2], [0.7, 0.5, 0.5], 0x5a4030, WOOD).cube([-1.6, 0.03, -5.6], [1.7, 0.05, 1.3], 0x9a3c30, CLOTH);
    s.take()
}

fn carousel() -> Mesh {
    let mut s = Set::default();
    s.0.cyl(0.0, 0.0, 0.0, 0.3, 3.1, 3.0, 24, 0x6f5a44, 225, 0, WOOD);
    s.0.cyl(0.0, 0.0, 0.3, 3.1, 0.75, 0.75, 14, 0xc9b27c, 170, 0, PLAIN);
    for k in 0..14 {
        let a = k as f32 / 14.0 * TAU;
        s.turned([a.sin() * 0.77, 1.7, a.cos() * 0.77], [0.2, 1.9, 0.03], a, 0.0, if k % 2 == 0 { 0x8e3a32 } else { 0x46707a }, PLAIN);
    }
    // The roof in gores, faded by the sun, with a scalloped edge.
    let n = 20;
    for k in 0..n {
        let (a, b) = (k as f32 / n as f32 * TAU, (k + 1) as f32 / n as f32 * TAU);
        let c = if k % 2 == 0 { 0xb04a3a } else { 0xe2d8bc };
        let p = |a: f32, r: f32, y: f32| v(a.sin() * r, y, a.cos() * r);
        s.0.quad(p(a, 3.25, 3.15), p(b, 3.25, 3.15), p(b, 1.5, 3.95), p(a, 1.5, 3.95), c, 215, 0, 0, CLOTH);
        s.0.quad(p(a, 1.5, 3.95), p(b, 1.5, 3.95), p(b, 0.05, 4.9), p(a, 0.05, 4.9), c, 215, 0, 0, CLOTH);
        s.0.tri(p(a, 3.25, 3.16), p((a + b) * 0.5, 3.25, 2.75), p(b, 3.25, 3.16), 0xd0a040, 210, CLOTH);
    }
    s.post(0.0, 0.0, 4.85, 0.6, 0.05, 0xd0a040, STEEL);
    let coats = [0xe8e2d4, 0x5a3e2c, 0x2c2a2a, 0xb98a58, 0x8f8d88];
    for k in 0..10 {
        let a = k as f32 / 10.0 * TAU;
        let (r, up) = (if k % 2 == 0 { 2.45 } else { 1.7 }, 0.25 * (k as f32 * 2.1).sin());
        let mut h = Set::default();
        let c = coats[k % 5];
        h.post(0.0, 0.0, 0.0, 2.85, 0.03, 0xc8a850, STEEL).cube([0.0, 0.85 + up, 0.0], [0.22, 0.3, 0.72], c, PLAIN).turned([0.0, 1.15 + up, 0.42], [0.14, 0.5, 0.2], 0.0, 0.5, c, PLAIN).turned([0.0, 1.36 + up, 0.62], [0.12, 0.16, 0.32], 0.0, 0.35, c, PLAIN).cube([0.0, 1.02 + up, -0.02], [0.24, 0.07, 0.3], 0x9c2f34, PLAIN).turned([0.0, 1.25 + up, 0.3], [0.05, 0.5, 0.08], 0.0, 0.5, 0x33261c, PLAIN);
        for (x, z, t) in [(0.07f32, 0.28f32, -0.6f32), (-0.07, 0.3, -0.9), (0.07, -0.28, 0.5), (-0.07, -0.3, 0.8)] {
            h.turned([x, 0.55 + up, z + t * 0.12], [0.06, 0.48, 0.07], 0.0, -t, c, PLAIN);
        }
        s.put(h.take(), a + FRAC_PI_2, [a.sin() * r, 0.3, a.cos() * r]);
    }
    // The ticket box, shut for good.
    s.cube([4.4, 1.0, 1.2], [1.1, 2.0, 1.1], 0x46707a, WOOD).cube([4.4, 2.08, 1.2], [1.4, 0.16, 1.4], 0xb04a3a, WOOD).cube([3.83, 1.35, 1.2], [0.06, 0.6, 0.7], 0x8b7a5c, WOOD);
    s.take()
}

fn keep() -> Mesh {
    let mut s = Set::default();
    let n = 20;
    for k in 0..n {
        let a = k as f32 / n as f32 * TAU;
        // Whole on one side, down to the footings on the other.
        let high = 1.0 + 5.4 * (0.5 + 0.5 * (a + 0.4).cos()).powf(1.4) + 0.6 * dice(k, 321);
        for i in 0..(high / 0.55) as usize {
            let b = a + if i % 2 == 0 { 0.0 } else { PI / n as f32 };
            if i == 4 && (k == 1 || k == 18) || i == 7 && k == 0 {
                continue;
            }
            let c = [0x8f897b, 0x9c9586, 0x837d70, 0x79786a][(dice(k * 13 + i, 322) * 4.0) as usize % 4];
            s.turned([b.sin() * 2.5, 0.27 + i as f32 * 0.55, b.cos() * 2.5], [0.8, 0.53, 0.72], b, 0.0, c, CONCRETE);
        }
    }
    // What is left of the wall that ran from it, and ivy.
    for i in 0..7 {
        let h = 2.4 - i as f32 * 0.28 + dice(i, 323) * 0.5;
        s.cube([3.1 + i as f32 * 0.8, h * 0.5, 0.2], [0.82, h, 0.8], if i % 2 == 0 { 0x8f897b } else { 0x837d70 }, CONCRETE);
    }
    for i in 0..26 {
        let (a, y) = (0.9 + dice(i, 324) * 1.1, 0.3 + dice(i, 325) * 3.6);
        s.turned([a.sin() * 2.92, y, a.cos() * 2.92], [0.5, 0.5, 0.16], a, 0.3, if i % 2 == 0 { 0x3f5a2c } else { 0x4d6a34 }, PLAIN);
    }
    strew(&mut s, 18, [3.2, 5.4], 0.6, 0x8f897b, 326);
    s.take()
}

fn observatory() -> Mesh {
    let mut s = Set::default();
    s.0.cyl(0.0, 0.0, 0.0, 0.25, 3.1, 3.0, 20, 0x8b857a, 230, 0, CONCRETE);
    s.0.cyl(0.0, 0.0, 0.25, 2.3, 2.2, 2.2, 20, 0x8c5a48, 230, 0, CONCRETE);
    s.0.cyl(0.0, 0.0, 2.3, 2.5, 2.35, 2.35, 20, 0xcfc8b8, 225, 0, CONCRETE);
    let (n, m) = (24usize, 7usize);
    let p = |i: usize, j: usize, r: f32| { let (e, a) = (i as f32 / m as f32 * FRAC_PI_2, j as f32 / n as f32 * TAU); v(a.sin() * e.cos() * r, 2.5 + e.sin() * r, a.cos() * e.cos() * r) };
    for i in 0..m {
        for j in 0..n {
            // The shutter stands open to the sky.
            if j < 2 || j == n - 1 {
                continue;
            }
            let c = if (j / 2) % 2 == 0 { 0x7f9a8c } else { 0x6f8b7e };
            s.0.quad(p(i, j, 2.15), p(i, j + 1, 2.15), p(i + 1, j + 1, 2.15), p(i + 1, j, 2.15), c, 150, 90, 0, WORN);
        }
    }
    s.0.put({ let mut t = Mesh::default(); t.cyl(0.0, 0.0, -0.9, 1.5, 0.3, 0.34, 14, 0xd8d2c0, 110, 60, STEEL); t.cyl(0.0, 0.0, 1.5, 1.56, 0.38, 0.38, 14, 0xb48a48, 80, 200, STEEL); t }, Quat::from_rotation_x(0.75), v(0.0, 3.2, 0.7));
    s.cube([0.0, 1.05, -2.2], [0.9, 1.7, 0.16], 0x3c4c44, WOOD).cube([0.0, 0.1, -3.5], [1.2, 0.2, 1.0], 0x9a9486, CONCRETE);
    for a in [1.2f32, 2.3, 4.0, 5.0] {
        s.turned([a.sin() * 2.2, 1.45, a.cos() * 2.2], [0.5, 0.8, 0.1], a, 0.0, 0x20262a, PLAIN);
    }
    s.cube([-3.4, 0.4, 2.2], [1.6, 0.08, 0.45], OAK, WOOD).cube([-3.9, 0.2, 2.2], [0.1, 0.4, 0.4], 0x55585a, STEEL).cube([-2.9, 0.2, 2.2], [0.1, 0.4, 0.4], 0x55585a, STEEL);
    s.take()
}

fn pumpkins() -> Mesh {
    let mut s = Set::default();
    for row in 0..5 {
        let z = row as f32 * 1.5 - 3.0;
        s.cube([0.0, 0.03, z], [7.6, 0.09, 0.8], 0x5f4a34, PLAIN);
        for i in 0..12 {
            let k = row * 17 + i;
            let x = i as f32 * 0.62 - 3.4 + (dice(k, 331) - 0.5) * 0.3;
            s.turned([x, 0.14, z + (dice(k, 332) - 0.5) * 0.5], [0.44, 0.1, 0.4], dice(k, 333) * 3.0, 0.2, if k % 2 == 0 { 0x55702f } else { 0x6a7f38 }, PLAIN);
            if dice(k, 334) < 0.6 {
                let (r, zz) = (0.17 + 0.13 * dice(k, 335), z + (dice(k, 336) - 0.5) * 0.6);
                let c = [0xd9701e, 0xc75c18, 0xe08a30][k % 3];
                s.0.cyl(x + 0.2, zz, 0.06, 0.06 + r * 0.75, r * 0.75, r, 10, c, 170, 0, PLAIN);
                s.0.cyl(x + 0.2, zz, 0.06 + r * 0.75, 0.06 + r * 1.5, r, r * 0.6, 10, c, 170, 0, PLAIN);
                s.cube([x + 0.2, 0.1 + r * 1.55, zz], [0.05, 0.1, 0.05], 0x5a5a30, PLAIN);
            }
        }
    }
    // Somebody to keep the birds off.
    s.post(0.4, 0.75, 0.0, 2.0, 0.05, OAK, WOOD).cube([0.4, 1.45, 0.75], [1.7, 0.07, 0.07], OAK, WOOD);
    s.cube([0.4, 1.2, 0.75], [0.52, 0.8, 0.26], 0x4e5f74, CLOTH).turned([-0.15, 1.4, 0.75], [0.62, 0.22, 0.2], 0.0, 0.0, 0x4e5f74, CLOTH).turned([0.95, 1.4, 0.75], [0.62, 0.22, 0.2], 0.0, 0.0, 0x4e5f74, CLOTH);
    s.0.cyl(0.4, 0.75, 1.62, 1.95, 0.16, 0.14, 9, 0xcdb58a, 235, 0, CLOTH);
    s.0.cyl(0.4, 0.75, 1.9, 1.94, 0.36, 0.34, 12, STRAW, 235, 0, CLOTH);
    s.0.cyl(0.4, 0.75, 1.94, 2.14, 0.17, 0.13, 10, STRAW, 235, 0, CLOTH);
    barrow(&mut s, 4.6, 1.2, 0.5, 0xd9701e);
    s.take()
}

fn cairn() -> Mesh {
    let mut s = Set::default();
    s.heap(0.0, 0.0, 3.5, 1.7, 0x7f7a6e);
    for i in 0..70 {
        let (a, k) = (dice(i, 341) * TAU, dice(i, 342).sqrt());
        let q = 0.35 + 0.4 * dice(i, 343);
        s.turned([a.cos() * k * 3.4, (1.0 - k * k) * 1.55 + 0.1, a.sin() * k * 3.4], [q, q * 0.7, q * 1.2], a * 5.0, 0.4, [0x8d877a, 0x7a7468, 0x9a9485][i % 3], CONCRETE);
    }
    // Carved figures look out from it, older than anybody's memory.
    for i in 0..6 {
        let a = i as f32 / 6.0 * TAU + 0.3;
        let mut f = Set::default();
        let (h, c) = (1.3 + 0.5 * dice(i, 344), [0x9b9486, 0x8a8375][i % 2]);
        f.cube([0.0, h * 0.42, 0.0], [0.62, h * 0.85, 0.42], c, CONCRETE).cube([0.0, h * 0.95, 0.03], [0.44, 0.5, 0.42], c, CONCRETE).cube([0.0, h * 0.98, 0.25], [0.09, 0.22, 0.07], c + 0x080808, CONCRETE).cube([0.0, h * 1.07, 0.24], [0.36, 0.06, 0.07], c + 0x080808, CONCRETE);
        f.cube([0.0, h * 0.5, 0.23], [0.5, 0.1, 0.08], c + 0x080808, CONCRETE);
        s.put({ let mut l = Set::default(); l.0.put(f.take(), Quat::from_rotation_x((dice(i, 345) - 0.4) * 0.3), Vec3::ZERO); l.take() }, a, [a.sin() * 4.6, 0.0, a.cos() * 4.6]);
    }
    s.take()
}

fn rocket() -> Mesh {
    let mut s = Set::default();
    // A spent stage from the launch site far away, and its parachute.
    patch(&mut s, 0.0, 0.3, [2.9, 5.2], 0.02, 0x3a332b, 245, 3);
    let k = 18;
    let ring = |j: usize, r: f32, z: f32| { let a = j as f32 / k as f32 * TAU; v(a.cos() * r, 0.95 + a.sin() * r * if a.sin() < -0.55 { 0.8 } else { 1.0 }, z) };
    let hull = [(-3.6f32, 1.08f32, 0x6b655c), (-2.5, 1.12, 0xd6d3c8), (-0.4, 1.12, 0xb9b5a8), (0.2, 1.12, 0x34383c), (0.6, 1.12, 0xd6d3c8), (2.4, 1.08, 0xc2bdb0), (3.3, 0.96, 0xa85a2c)];
    for w in hull.windows(2) {
        for j in 0..k {
            s.0.quad(ring(j + 1, w[0].1, w[0].0), ring(j, w[0].1, w[0].0), ring(j, w[1].1, w[1].0), ring(j + 1, w[1].1, w[1].0), w[0].2, 150, 70, 0, WORN);
        }
    }
    // Torn open at the front, two nozzles behind.
    for j in 0..k {
        s.0.tri(ring(j, 0.95, 3.3), ring(j + 1, 0.95, 3.3), ring(j, 0.8 + 0.5 * dice(j, 351), 3.6 + 1.2 * dice(j, 352)), 0x8c8a84, 160, WORN);
        s.0.quad(ring(j, 1.05, -3.55), ring(j + 1, 1.05, -3.55), ring(j + 1, 0.0, -3.4), ring(j, 0.0, -3.4), 0x2c2a28, 220, 0, 0, PLAIN);
    }
    for x in [-0.45f32, 0.45] {
        s.0.put({ let mut m = Mesh::default(); m.cyl(0.0, 0.0, 0.0, 0.95, 0.42, 0.18, 12, 0x4a4440, 120, 160, STEEL); m }, Quat::from_rotation_x(FRAC_PI_2), v(x, 0.95, -4.4));
    }
    for i in 0..12 {
        let (a, b) = (i as f32 / 12.0 * TAU, (i + 1) as f32 / 12.0 * TAU);
        let p = |a: f32, r: f32| { let r = r * (0.8 + 0.3 * (a * 4.0 + 1.0).sin().abs()); v(4.1 + a.cos() * r, 0.06 + 0.22 * (a * 5.0 + r).sin().abs() * f32::from(u8::from(r < 2.1)), 3.0 + a.sin() * r) };
        s.0.quad(p(a, 0.3), p(b, 0.3), p(b, 2.4), p(a, 2.4), if i % 2 == 0 { 0xc9602a } else { 0xe4ded0 }, 220, 0, 0, CLOTH);
    }
    for i in 0..5 {
        s.bar(v(0.6, 0.8, 3.6), v(2.6 + i as f32 * 0.25, 0.1, 2.0 + i as f32 * 0.5), 0.025, 0xb9b09a);
    }
    for i in 0..9 {
        let a = dice(i, 353) * TAU;
        s.turned([a.cos() * 3.4, 0.08, a.sin() * 4.6], [0.5, 0.06, 0.7 * dice(i, 354) + 0.2], a, 0.2, 0x9a968c, WORN);
    }
    s.take()
}

fn windpump() -> Mesh {
    let mut s = Set::default();
    let c = 0x8a8c88;
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        s.bar(v(x, 0.0, z), v(x * 0.14, 6.0, z * 0.14), 0.1, c);
    }
    for i in 0..5 {
        let (y, r) = (0.9 + i as f32 * 1.05, 1.0 - (0.9 + i as f32 * 1.05) / 6.0 * 0.86);
        let (y2, r2) = (y + 1.05, 1.0 - (y + 1.05) / 6.0 * 0.86);
        for k in 0..4 {
            let p = |k: usize, r: f32, y: f32| { let q = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][k % 4]; v(q.0 * r, y, q.1 * r) };
            s.bar(p(k, r, y), p(k + 1, r, y), 0.05, c);
            if i < 4 {
                s.bar(p(k, r, y), p(k + 1, r2, y2), 0.035, c);
            }
        }
    }
    s.cube([0.0, 6.1, 0.05], [0.3, 0.35, 0.7], 0x6c4a38, WORN).bar(v(0.0, 6.15, -0.3), v(0.0, 6.2, -1.9), 0.06, c).cube([0.0, 6.25, -2.1], [0.04, 0.75, 0.95], 0xa8432e, WORN).post(0.0, 0.0, 0.0, 6.0, 0.04, 0x55585a, STEEL);
    // The stock tank it fills, and a trough.
    s.0.cyl(2.9, 0.4, 0.0, 0.85, 1.35, 1.35, 20, 0x8f908a, 170, 80, TIN);
    s.0.cyl(2.9, 0.4, 0.8, 0.86, 1.25, 1.25, 20, WATER, 30, 0, PLAIN);
    s.bar(v(0.3, 0.75, 0.0), v(1.7, 1.0, 0.2), 0.08, 0x55585a);
    s.cube([0.6, 0.3, 3.0], [3.0, 0.5, 0.75], 0x9a9486, CONCRETE).cube([0.6, 0.53, 3.0], [2.75, 0.06, 0.52], WATER, PLAIN);
    patch(&mut s, 0.7, 3.9, [2.2, 0.8], 0.02, 0x4d3d2b, 120, 5);
    s.take()
}
/// Its wheel, about the shaft.
fn fan() -> Mesh {
    let mut s = Set::default();
    for k in 0..16 {
        let mut b = Set::default();
        b.0.cube(v(0.0, 0.78, 0.0), v(0.2, 0.72, 0.02), 0.55, 0.0, if k % 8 == 0 { 0xa8432e } else { 0xb4b6b2 }, 150, 110, 0, TIN);
        s.0.put(b.take(), Quat::from_rotation_z(k as f32 / 16.0 * TAU), Vec3::ZERO);
    }
    for k in 0..16 {
        let (a, b) = (k as f32 / 16.0 * TAU, (k + 1) as f32 / 16.0 * TAU);
        s.bar(v(a.sin() * 0.92, a.cos() * 0.92, 0.03), v(b.sin() * 0.92, b.cos() * 0.92, 0.03), 0.03, 0x8a8c88);
    }
    s.take()
}

fn salt() -> Mesh {
    let mut s = Set::default();
    let hues = [0x6f9aa0, 0x9db4b0, 0xd9a49a, 0xcf8f8c, 0xe8d9cc, 0xeeebe2];
    s.cube([0.0, 0.05, 0.0], [11.4, 0.14, 8.6], 0xa58d6a, PLAIN);
    for i in 0..4 {
        for j in 0..3 {
            let k = i + j * 4;
            let c = hues[(k * 5 + j) % 6];
            let (x, z) = (i as f32 * 2.8 - 4.2, j as f32 * 2.8 - 2.8);
            s.0.cube(v(x, 0.12, z), v(2.45, 0.05, 2.45), 0.0, 0.0, c, if (k * 5 + j) % 6 < 4 { 35 } else { 210 }, 0, 0, PLAIN);
            if (k * 5 + j) % 6 >= 4 {
                s.heap(x - 0.5, z - 0.4, 0.55, 0.62, 0xf3f1ec).heap(x + 0.6, z + 0.5, 0.42, 0.45, 0xf0eee6);
            }
        }
    }
    for i in 0..6 {
        s.heap(6.6, i as f32 * 1.25 - 3.1, 0.62, 0.85 - 0.1 * dice(i, 361), 0xf3f1ec);
    }
    barrow(&mut s, 6.4, 4.7, 1.0, 0xf3f1ec);
    s.bar(v(-5.9, 0.15, 3.0), v(-5.5, 0.12, 0.8), 0.05, OAK).cube([-5.48, 0.16, 0.7], [0.8, 0.08, 0.12], OAK, WOOD);
    s.take()
}

/// Laid out in pale stones for somebody in the sky to read.
fn spiral() -> Mesh {
    let mut s = Set::default();
    let mut stone = |x: f32, z: f32, k: usize| {
        let q = 0.2 + 0.13 * dice(k, 371);
        s.turned([x, 0.06, z], [q, 0.17, q * 1.3], dice(k, 372) * 3.0, 0.15, [0xd8ccb0, 0xc6b896, 0xe2d8c2][k % 3], CONCRETE);
    };
    let mut k = 0;
    let mut a = 0.0f32;
    while a < TAU * 3.0 {
        let r = 0.6 + a / TAU * 1.15;
        stone(a.cos() * r, a.sin() * r, k);
        a += 0.33 / r;
        k += 1;
    }
    // Rays, long and short, round the whole of it.
    for i in 0..16 {
        let b = i as f32 / 16.0 * TAU + 0.1;
        for j in 0..if i % 2 == 0 { 7 } else { 4 } {
            let r = 4.7 + j as f32 * 0.36;
            stone(b.cos() * r, b.sin() * r, 400 + i * 9 + j);
        }
    }
    s.turned([0.0, 0.5, 0.0], [0.5, 1.1, 0.4], 0.5, 0.08, 0xb8a888, CONCRETE);
    s.take()
}

fn maze() -> Mesh {
    let mut s = Set::default();
    let mut k = 0;
    for ring in 0..5 {
        let r = 1.1 + ring as f32 * 0.95;
        let gap = ring as f32 * 2.3 + 0.4;
        let n = (r * TAU / 0.4) as usize;
        for i in 0..n {
            let a = i as f32 / n as f32 * TAU;
            let off = (a - gap + TAU * 3.0).rem_euclid(TAU);
            k += 1;
            if off * r < 0.95 {
                continue;
            }
            let q = 0.27 + 0.12 * dice(k, 381);
            s.turned([a.cos() * r, 0.08, a.sin() * r], [q, 0.24, q * 1.25], -a, 0.1, [0x9d978a, 0x8a8478, 0xaaa497][k % 3], CONCRETE);
        }
        if ring < 4 {
            for j in 0..3 {
                let b = gap - 0.5 / r;
                s.turned([b.cos() * (r + j as f32 * 0.32), 0.08, b.sin() * (r + j as f32 * 0.32)], [0.3, 0.22, 0.32], j as f32, 0.1, 0x9d978a, CONCRETE);
            }
        }
    }
    s.turned([0.0, 0.8, 0.0], [0.55, 1.7, 0.4], 0.3, 0.06, 0x8a8478, CONCRETE);
    s.take()
}

fn dig() -> Mesh {
    let mut s = Set::default();
    let bone = 0xe0d4b8;
    // Squares taken down one after the other, and the strings that part them.
    s.cube([0.0, 0.03, 0.0], [9.0, 0.08, 6.0], 0x9a7a54, PLAIN);
    for i in 0..6 {
        for j in 0..4 {
            let k = i + j * 6;
            s.cube([i as f32 * 1.5 - 3.75, 0.075 - 0.02 * dice(k, 391), j as f32 * 1.5 - 2.25], [1.4, 0.05, 1.4], [0x86683f, 0x775a38, 0x91734c][(dice(k, 392) * 3.0) as usize % 3], PLAIN);
        }
    }
    for i in 0..7 {
        s.cube([i as f32 * 1.5 - 4.5, 0.26, 0.0], [0.02, 0.02, 6.0], 0xece6d6, PLAIN);
        for z in [-3.0, 3.0] {
            s.post(i as f32 * 1.5 - 4.5, z, 0.0, 0.42, 0.03, OAK, WOOD);
        }
    }
    for j in 0..5 {
        s.cube([0.0, 0.26, j as f32 * 1.5 - 3.0], [9.0, 0.02, 0.02], 0xece6d6, PLAIN);
    }
    // A beast on its side, neck thrown back, tail curling away.
    let spine = |t: f32| v(4.1 - 8.0 * t, 0.17, 1.6 * (t * PI * 1.15).sin() - 0.7 - 1.3 * (t - 0.85).max(0.0) * 6.0);
    for i in 0..34 {
        let t = i as f32 / 33.0;
        let (p, q) = (spine(t), spine((t + 0.03).min(1.0)));
        let w = 0.1 + 0.19 * (t * PI).sin();
        s.turned([p.x, 0.16, p.z], [w, 0.14, 0.15], (q - p).x.atan2((q - p).z), 0.0, bone, PLAIN);
        if (0.32..0.62).contains(&t) {
            for e in [-1.0f32, 1.0] {
                let n = (q - p).cross(Vec3::Y).normalize_or(Vec3::Z) * e;
                let l = 0.85 * ((t - 0.27) / 0.4 * PI).sin().max(0.3);
                s.bar(p + n * 0.1, p + n * l * 0.6 + v(0.08, 0.06, 0.0), 0.07, bone).bar(p + n * l * 0.6 + v(0.08, 0.06, 0.0), p + n * l + v(0.25, -0.05, 0.0), 0.06, bone);
            }
        }
    }
    for (t, e) in [(0.33f32, 1.0f32), (0.36, -1.0), (0.62, 1.0), (0.66, -1.0)] {
        let p = spine(t);
        s.bar(p, p + v(0.35, 0.0, e * 0.95), 0.13, bone).bar(p + v(0.35, 0.0, e * 0.95), p + v(-0.15, 0.0, e * 1.65), 0.1, bone);
    }
    let h = spine(0.0);
    s.turned([h.x + 0.25, 0.22, h.z - 0.1], [0.36, 0.24, 0.62], 1.2, 0.0, bone, PLAIN).turned([h.x + 0.6, 0.18, h.z - 0.02], [0.24, 0.16, 0.4], 1.3, 0.0, bone - 0x0a0a0a, PLAIN);
    // Shade for the finds, a table, spoil.
    for (x, z) in [(-2.6f32, 3.9f32), (0.6, 3.9), (-2.6, 6.0), (0.6, 6.0)] {
        s.post(x, z, 0.0, 2.1, 0.05, 0x9aa0a2, STEEL);
    }
    s.gable([-1.0, 2.05, 4.95], 3.5, 2.5, 0.6, 0xe6dfcc, 0xd8cfb8, CLOTH).cube([-1.0, 0.75, 4.95], [2.2, 0.07, 0.9], OAK, WOOD).cube([-1.5, 0.85, 4.95], [0.4, 0.12, 0.3], bone, PLAIN).cube([-0.5, 0.88, 5.0], [0.5, 0.18, 0.4], 0x4f6f58, PLAIN);
    for x in [-1.9, -0.1] {
        s.cube([x, 0.36, 4.95], [0.08, 0.72, 0.8], OAK, WOOD);
    }
    s.heap(3.6, 4.6, 1.5, 0.95, 0x9a7a54);
    barrow(&mut s, 1.9, 4.3, 1.9, 0x86683f);
    s.take()
}

fn palm(s: &mut Set, x: f32, z: f32, h: f32, lean: f32, seed: usize) {
    let (mut p, d) = (v(x, 0.0, z), v(dice(seed, 401) - 0.5, 0.0, dice(seed, 402) - 0.5).normalize_or(Vec3::X));
    for i in 0..6 {
        let q = p + v(0.0, h / 6.0, 0.0) + d * lean * i as f32 * 0.07;
        s.bar(p, q, 0.27 - i as f32 * 0.02, if i % 2 == 0 { 0x7d6448 } else { 0x6c553c });
        p = q;
    }
    for i in 0..13 {
        let a = i as f32 / 13.0 * TAU + dice(i, seed) * 0.3;
        let (o, side) = (v(a.cos(), 0.0, a.sin()), v(-a.sin(), 0.0, a.cos()));
        let l = 1.7 + 0.5 * dice(i, seed + 3);
        let at = |t: f32| p + o * l * t + Vec3::Y * (0.75 * t - 1.75 * t * t) * if i % 3 == 0 { 0.4 } else { 1.0 };
        for k in 0..4 {
            let (t, u) = (k as f32 / 4.0, (k + 1) as f32 / 4.0);
            let w = |t: f32| 0.3 * (t * 3.0).min(1.0) * (1.12 - t);
            let (m, n) = (at(t) + Vec3::Y * 0.1, at(u) + Vec3::Y * 0.1 * (1.0 - u));
            for e in [-1.0f32, 1.0] {
                s.0.quad(at(t) + side * w(t) * e, at(u) + side * w(u) * e, n, m, [0x5f7a34, 0x4e6a2e, 0x71853c][i % 3], 200, 0, 0, PLAIN);
            }
        }
    }
    for i in 0..5 {
        let a = i as f32 * 1.26;
        s.cube([p.x + a.cos() * 0.25, p.y - 0.25, p.z + a.sin() * 0.25], [0.16, 0.4, 0.16], 0xa5662c, PLAIN);
    }
}

fn oasis() -> Mesh {
    let mut s = Set::default();
    patch(&mut s, 0.0, 0.0, [4.3, 3.4], 0.02, 0x71803c, 240, 2);
    patch(&mut s, 0.0, 0.0, [3.2, 2.35], 0.05, 0x7c6a48, 200, 2);
    patch(&mut s, 0.0, 0.0, [2.75, 1.95], 0.07, 0x2f6d70, 22, 2);
    patch(&mut s, 0.1, 0.0, [1.7, 1.15], 0.075, 0x1f5560, 18, 4);
    for i in 0..44 {
        let a = dice(i, 411) * TAU;
        let (r, h) = (0.96 + 0.3 * dice(i, 412), 0.5 + 0.6 * dice(i, 413));
        let (x, z) = (a.cos() * 3.0 * r, a.sin() * 2.2 * r);
        s.turned([x, h * 0.5, z], [0.05, h, 0.09], a * 7.0, dice(i, 414) * 0.5 - 0.25, if i % 2 == 0 { 0x6f8438 } else { 0x8c9548 }, PLAIN);
    }
    for (i, (x, z, h)) in [(-3.4f32, -1.4f32, 4.4f32), (-2.7, 2.2, 3.7), (3.3, -1.9, 4.9), (2.4, 2.7, 3.3), (3.9, 0.6, 4.1)].into_iter().enumerate() {
        palm(&mut s, x, z, h, 1.0 + dice(i, 415), 420 + i);
    }
    strew(&mut s, 12, [3.5, 4.6], 0.45, 0xb8a27c, 416);
    s.cube([0.2, 0.03, 4.2], [2.6, 0.05, 1.5], 0x9a3c30, CLOTH).cube([0.2, 0.035, 4.2], [2.1, 0.055, 1.05], 0xc08a48, CLOTH).post(1.9, 4.4, 0.0, 0.5, 0.2, 0xa8643c, ADOBE).post(2.3, 4.0, 0.0, 0.4, 0.17, 0xb87a4c, ADOBE);
    s.take()
}

fn spring() -> Mesh {
    let mut s = Set::default();
    // Scalding in the middle; each colour is what can live in that heat.
    for (i, (r, c, y)) in [(4.7f32, 0xb8a78c, 0.02f32), (4.1, 0xa8653a, 0.04), (3.5, 0xc98f3c, 0.055), (3.0, 0xb9ad5a, 0.07), (2.55, 0x5fa88f, 0.085), (2.0, 0x2f8fa0, 0.095), (1.2, 0x17566f, 0.1)].into_iter().enumerate() {
        patch(&mut s, 0.12 * i as f32, 0.05 * i as f32, [r, r * 0.86], y, c, if i < 3 { 170 } else { 24 }, 7);
    }
    // Runnels down the side, and a boardwalk to stand on.
    for (a, l) in [(0.6f32, 3.4f32), (2.6, 2.6), (4.2, 3.0)] {
        for i in 0..6 {
            let r = 3.6 + l * i as f32 / 6.0;
            let b = a + 0.05 * (i as f32 * 1.7).sin();
            s.turned([b.cos() * r, 0.03, b.sin() * r], [0.62 - 0.07 * i as f32, 0.05, l / 5.2], FRAC_PI_2 - b, 0.0, [0xb06c36, 0xb8803e, 0xa87a4c][i % 3], PLAIN);
        }
    }
    for i in 0..13 {
        s.cube([-5.2 + i as f32 * 0.42, 0.32, 4.5], [0.36, 0.07, 1.25], if i % 3 == 0 { 0x8b7a62 } else { 0x9a896f }, WOOD);
    }
    for i in 0..5 {
        s.post(-5.2 + i as f32 * 1.26, 5.05, 0.0, 1.25, 0.05, OAK, WOOD);
    }
    s.cube([-2.68, 1.2, 5.05], [5.2, 0.07, 0.08], OAK, WOOD);
    strew(&mut s, 14, [4.8, 6.0], 0.5, 0x8f897e, 431);
    s.take()
}

fn kennels() -> Mesh {
    let mut s = Set::default();
    for i in 0..8 {
        let a = 0.5 + i as f32 * 0.62;
        let mut k = Set::default();
        let c = [0x9a5a3c, 0x5f7480, 0x7d6b4c, 0x6d7a58][i % 4];
        k.cube([0.0, 0.42, 0.0], [0.95, 0.72, 1.15], c, WOOD).gable([0.0, 0.78, 0.0], 1.25, 1.35, 0.4, 0xe4e9ee, c, PLAIN).cube([0.0, 0.36, 0.58], [0.42, 0.5, 0.04], 0x1c1a18, PLAIN).cube([0.0, 0.05, 1.0], [0.8, 0.08, 0.6], STRAW, CLOTH);
        k.post(0.75, 1.5, 0.0, 0.45, 0.04, OAK, WOOD).cube([-0.5, 0.08, 1.2], [0.26, 0.12, 0.26], 0x8f9496, STEEL);
        s.put(k.take(), a + PI, [a.sin() * 4.3, 0.0, a.cos() * 4.3]);
    }
    for (x, yaw) in [(-0.6f32, 0.2f32), (0.9, -0.15)] {
        let mut t = Set::default();
        for e in [-0.3f32, 0.3] {
            t.cube([e, 0.12, 0.0], [0.06, 0.08, 2.6], 0xb98a58, WOOD).bar(v(e, 0.14, 1.3), v(e * 0.8, 0.55, 1.65), 0.05, 0xb98a58).bar(v(e, 0.14, -0.9), v(e, 1.0, -1.3), 0.05, 0xb98a58);
            for z in [-0.7f32, 0.0, 0.7] {
                t.cube([e, 0.26, z], [0.05, 0.26, 0.05], 0xb98a58, WOOD);
            }
        }
        for i in 0..7 {
            t.cube([0.0, 0.4, -0.9 + i as f32 * 0.32], [0.62, 0.03, 0.16], 0xc99a64, WOOD);
        }
        t.cube([0.0, 0.62, 0.1], [0.55, 0.38, 1.2], if x < 0.0 { 0x9c3f30 } else { 0x37586e }, CLOTH).cube([0.0, 1.0, -1.3], [0.62, 0.05, 0.05], 0xb98a58, WOOD);
        s.put(t.take(), yaw, [x, 0.0, -0.3]);
    }
    s.heap(-2.0, -4.2, 0.9, 0.7, STRAW);
    s.take()
}

fn weather() -> Mesh {
    let mut s = Set::default();
    let white = 0xe6e8e6;
    // The louvred box with its thermometers, on legs.
    for (x, z) in [(-0.35f32, -0.3f32), (0.35, -0.3), (-0.35, 0.3), (0.35, 0.3)] {
        s.cube([x - 2.2, 0.6, z + 1.0], [0.07, 1.2, 0.07], white, WOOD);
    }
    s.cube([-2.2, 1.55, 1.0], [0.8, 0.8, 0.66], 0xb9bcba, WOOD).cube([-2.2, 2.02, 1.0], [1.0, 0.1, 0.9], white, WOOD);
    for i in 0..6 {
        s.cube([-2.2, 1.22 + i as f32 * 0.13, 1.0], [0.88, 0.06, 0.74], white, WOOD);
    }
    s.cube([-2.2, 0.4, 1.75], [0.7, 0.06, 0.3], OAK, WOOD);
    // The mast, its guys and arms.
    s.bar(v(1.0, 0.0, -1.0), v(1.0, 6.4, -1.0), 0.12, 0xc7432f).bar(v(1.0, 2.0, -1.0), v(1.0, 3.2, -1.0), 0.13, white).bar(v(1.0, 4.4, -1.0), v(1.0, 5.4, -1.0), 0.13, white);
    for k in 0..3 {
        let a = k as f32 * TAU / 3.0;
        s.bar(v(1.0, 5.2, -1.0), v(1.0 + a.cos() * 3.4, 0.0, -1.0 + a.sin() * 3.4), 0.025, 0x3c4042).post(1.0 + a.cos() * 3.4, -1.0 + a.sin() * 3.4, 0.0, 0.3, 0.06, 0x55585a, STEEL);
        s.cube([1.0 + a.cos() * 0.3, 6.5, -1.0 + a.sin() * 0.3], [0.13, 0.13, 0.13], 0x2a2c2e, STEEL);
    }
    s.cube([1.0, 5.9, -1.0], [1.5, 0.05, 0.05], 0x9aa0a2, STEEL).cube([1.75, 6.1, -1.0], [0.05, 0.3, 0.42], 0x2a2c2e, STEEL);
    // A gauge in its ring of slats, a sunshine ball, a buried hut's roof with an aerial.
    for k in 0..14 {
        let a = k as f32 / 14.0 * TAU;
        s.turned([-1.6 + a.cos() * 0.85, 0.75, -2.0 + a.sin() * 0.85], [0.16, 0.7, 0.03], FRAC_PI_2 - a, 0.35, 0xb7bbbb, TIN);
    }
    s.post(-1.6, -2.0, 0.0, 1.0, 0.13, 0xc8ccce, STEEL).post(3.0, 1.9, 0.0, 1.1, 0.06, white, STEEL);
    s.0.cyl(3.0, 1.9, 1.1, 1.36, 0.1, 0.13, 12, 0x9fd0d8, 20, 0, STEEL);
    s.0.cyl(3.0, 1.9, 1.36, 1.46, 0.13, 0.05, 12, 0x9fd0d8, 20, 0, STEEL);
    s.0.cube(v(3.4, 0.75, -0.9), v(0.95, 0.05, 0.7), 0.3, 0.6, 0x1c2c48, 40, 90, 0, STEEL);
    s.post(3.4, -0.9, 0.0, 0.75, 0.04, 0x9aa0a2, STEEL).cube([3.4, 0.25, -1.4], [0.6, 0.5, 0.45], 0x8a8c84, PLAIN);
    s.take()
}

fn rink() -> Mesh {
    let mut s = Set::default();
    let (l, w) = (7.0f32, 3.8f32);
    s.0.cube(v(0.0, 0.04, 0.0), v(w * 2.0, 0.06, l * 2.0), 0.0, 0.0, 0xc3dbe4, 26, 0, 0, PLAIN);
    for (z, c, h) in [(0.0f32, 0xb8433a, 0.16f32), (-2.3, 0x36598c, 0.2), (2.3, 0x36598c, 0.2), (-5.9, 0xb8433a, 0.08), (5.9, 0xb8433a, 0.08)] {
        s.0.cube(v(0.0, 0.072, z), v(w * 2.0, 0.01, h), 0.0, 0.0, c, 60, 0, 0, PLAIN);
    }
    for k in 0..22 {
        let a = k as f32 / 22.0 * TAU;
        s.0.cube(v(a.cos() * 1.1, 0.074, a.sin() * 1.1), v(0.07, 0.01, 0.33), -a, 0.0, 0x36598c, 60, 0, 0, PLAIN);
    }
    for i in 0..60 {
        let (x, z) = ((dice(i, 451) - 0.5) * w * 1.8, (dice(i, 452) - 0.5) * l * 1.9);
        s.0.cube(v(x, 0.072, z), v(0.02, 0.006, 0.5 + dice(i, 453)), dice(i, 454) * 3.0, 0.0, 0xe8f2f5, 120, 0, 0, PLAIN);
    }
    // Boards of odd planks, snow shovelled over them.
    for (x, z, bw, bl) in [(-w, 0.0f32, 0.09f32, l * 2.0), (w, 0.0, 0.09, l * 2.0), (0.0, -l, w * 2.0, 0.09), (0.0, l, w * 2.0, 0.09)] {
        s.cube([x, 0.38, z], [bw, 0.72, bl], 0xd9d2bf, WOOD).cube([x, 0.76, z], [bw + 0.05, 0.05, bl + 0.05], 0xb8433a, WOOD).cube([x, 0.14, z], [bw + 0.03, 0.2, bl + 0.03], 0xc9a23c, WOOD);
    }
    for i in 0..7 {
        let z = i as f32 * 2.2 - 6.6;
        s.heap(-w - 0.9, z, 1.1, 0.5 + 0.3 * dice(i, 455), 0xe6ebf0).heap(w + 0.9, z + 0.6, 1.0, 0.45 + 0.3 * dice(i, 456), 0xe6ebf0);
    }
    for e in [-1.0f32, 1.0] {
        let z = e * 5.8;
        for x in [-0.65f32, 0.65] {
            s.bar(v(x, 0.0, z), v(x, 0.95, z), 0.07, 0xb8433a).bar(v(x, 0.95, z), v(x * 0.8, 0.05, z + e * 0.6), 0.04, 0xd8d8d4);
        }
        s.bar(v(-0.65, 0.95, z), v(0.65, 0.95, z), 0.07, 0xb8433a);
        for i in 0..7 {
            s.bar(v(-0.6 + i as f32 * 0.2, 0.92, z), v(-0.5 + i as f32 * 0.165, 0.05, z + e * 0.6), 0.015, 0xe8e8e4);
        }
    }
    for x in [-1.0f32, 1.0] {
        s.post(x * (w + 0.35), 0.0, 0.0, 4.2, 0.07, OAK, WOOD);
    }
    s.bar(v(-w - 0.35, 4.1, 0.0), v(0.0, 3.6, 0.0), 0.025, 0x2c2c2c).bar(v(0.0, 3.6, 0.0), v(w + 0.35, 4.1, 0.0), 0.025, 0x2c2c2c);
    for i in 0..9 {
        let x = i as f32 * 0.95 - 3.8;
        s.0.cube(v(x, 3.54 + 0.5 * (x / 4.1).powi(2), 0.0), v(0.1, 0.13, 0.1), 0.0, 0.0, 0xffc870, 60, 0, 90, STEEL);
    }
    s.cube([w + 2.2, 0.42, 2.0], [0.5, 0.08, 2.4], OAK, WOOD).cube([w + 2.2, 0.2, 1.1], [0.4, 0.4, 0.1], OAK, WOOD).cube([w + 2.2, 0.2, 2.9], [0.4, 0.4, 0.1], OAK, WOOD);
    s.take()
}

fn snowmen() -> Mesh {
    let mut s = Set::default();
    let snow = 0xe9eef2;
    let ball = |s: &mut Set, x: f32, y: f32, z: f32, r: f32| {
        s.0.cyl(x, z, y - r * 0.8, y - r * 0.3, r * 0.6, r * 0.95, 14, snow, 235, 0, PLAIN);
        s.0.cyl(x, z, y - r * 0.3, y + r * 0.3, r * 0.95, r * 0.95, 14, snow, 235, 0, PLAIN);
        s.0.cyl(x, z, y + r * 0.3, y + r * 0.95, r * 0.95, r * 0.4, 14, snow, 235, 0, PLAIN);
    };
    for (i, (x, z, k, c)) in [(-1.3f32, 0.0f32, 1.0f32, 0xb8402c), (0.2, 0.4, 0.82, 0x2f6a86), (1.4, 0.1, 0.6, 0xd9a030)].into_iter().enumerate() {
        ball(&mut s, x, 0.5 * k, z, 0.62 * k);
        ball(&mut s, x, 1.3 * k, z, 0.44 * k);
        ball(&mut s, x, 1.9 * k, z, 0.3 * k);
        s.0.cyl(x, z, 1.56 * k, 1.7 * k, 0.33 * k, 0.33 * k, 12, c, 230, 0, CLOTH);
        s.cube([x + 0.18 * k, 1.35 * k, z + 0.36 * k], [0.12 * k, 0.5 * k, 0.07], c, CLOTH);
        s.turned([x, 1.9 * k, z + 0.36 * k], [0.06 * k, 0.06 * k, 0.24 * k], 0.0, 0.0, 0xd9701e, PLAIN);
        for e in [-1.0f32, 1.0] {
            s.cube([x + e * 0.1 * k, 1.99 * k, z + 0.26 * k], [0.05 * k, 0.05 * k, 0.05], 0x1c1c1c, PLAIN).bar(v(x + e * 0.4 * k, 1.35 * k, z), v(x + e * 0.95 * k, (1.7 + 0.1 * i as f32) * k, z + 0.15), 0.04, 0x4e3c2c);
        }
        s.0.cyl(x, z, 2.14 * k, 2.18 * k, 0.32 * k, 0.32 * k, 12, 0x2a2622, 220, 0, CLOTH);
        s.0.cyl(x, z, 2.18 * k, 2.5 * k, 0.2 * k, 0.19 * k, 12, 0x2a2622, 220, 0, CLOTH);
    }
    // Two forts within throwing distance, a sledge, a heap of ammunition.
    for (cz, e) in [(-3.4f32, 1.0f32), (4.2, -1.0)] {
        for i in 0..9 {
            let a = (i as f32 - 4.0) * 0.26;
            for y in 0..if i % 4 == 0 { 3 } else { 2 } {
                s.turned([a.sin() * 2.4, 0.2 + y as f32 * 0.38, cz + e * (a.cos() * 2.4 - 1.6)], [0.58, 0.36, 0.4], a * e, 0.0, if (i + y) % 2 == 0 { snow } else { 0xd8e2ea }, PLAIN);
            }
        }
        for i in 0..5 {
            s.heap(0.7 + (i % 3) as f32 * 0.17, cz - e * 0.4 + (i / 3) as f32 * 0.15, 0.1, 0.17, snow);
        }
    }
    for x in [-0.22f32, 0.22] {
        s.cube([3.0 + x, 0.1, 1.8], [0.05, 0.07, 1.2], 0xb8402c, WOOD);
    }
    s.cube([3.0, 0.26, 1.8], [0.55, 0.05, 1.0], 0xc99a64, WOOD);
    s.take()
}

fn paddies() -> Mesh {
    let mut s = Set::default();
    let mud = 0x6f5a3c;
    for (k, (x, z, w, d, y, yaw)) in [(-3.2f32, -2.7f32, 5.6f32, 4.4f32, 0.42f32, 0.06f32), (2.9, -2.9, 5.6, 4.0, 0.3, -0.05), (-3.0, 2.2, 5.9, 4.6, 0.2, -0.04), (3.2, 1.9, 5.3, 4.6, 0.08, 0.07)].into_iter().enumerate() {
        let mut p = Set::default();
        p.cube([0.0, y * 0.5 - 0.1, 0.0], [w, y + 0.2, d], mud, PLAIN);
        p.0.cube(v(0.0, y + 0.03, 0.0), v(w - 0.5, 0.06, d - 0.5), 0.0, 0.0, [0x53706a, 0x5f7a72, 0x48665f, 0x587a68][k], 18, 0, 0, PLAIN);
        for (bx, bz, bw, bd) in [(-w * 0.5, 0.0f32, 0.34f32, d), (w * 0.5, 0.0, 0.34, d), (0.0, -d * 0.5, w, 0.34), (0.0, d * 0.5, w, 0.34)] {
            p.cube([bx, y + 0.06, bz], [bw, 0.22, bd], if k % 2 == 0 { 0x6d7a3c } else { 0x5f6d38 }, PLAIN);
        }
        // Green to the edge in some, half planted in others.
        for i in 0..19 {
            for j in 0..13 {
                let q = i * 13 + j + k * 300;
                if k == 3 && i > 9 {
                    continue;
                }
                let (px, pz) = ((i as f32 - 9.0) * (w - 0.9) / 18.6, (j as f32 - 6.0) * (d - 0.9) / 12.4);
                let h = [0.42f32, 0.26, 0.34, 0.2][k] * (0.8 + 0.4 * dice(q, 461));
                let c = [0x7fa03a, 0x8cb044, 0x6f9436][(dice(q, 462) * 3.0) as usize % 3];
                for t in 0..2 {
                    let a = t as f32 * 2.6 + dice(q, 463) * 3.0;
                    let (o, n) = (v(a.cos(), 0.0, a.sin()), v(-a.sin(), 0.0, a.cos()) * 0.07);
                    let b = v(px, y + 0.04, pz);
                    s_tri(&mut p, b - n, b + n, b + o * h * 0.55 + Vec3::Y * h, c);
                }
            }
        }
        s.put(p.take(), yaw, [x, 0.0, z]);
    }
    s.post(0.0, -0.2, 0.0, 0.5, 0.3, 0xb68c58, CLOTH);
    s.take()
}
fn s_tri(s: &mut Set, a: Vec3, b: Vec3, c: Vec3, col: u32) {
    s.0.tri(a, b, c, col, 215, PLAIN);
    s.0.tri(b, a, c, col - 0x0a0a06, 215, PLAIN);
}

fn colossus() -> Mesh {
    let mut s = Set::default();
    let (n, m) = (44usize, 26usize);
    // A head as tall as a house, sunk to the chin and leaning back.
    let mut verts = Vec::new();
    let at = |i: usize, j: usize| {
        let (e, a) = (i as f32 / m as f32 * PI - FRAC_PI_2, j as f32 / n as f32 * TAU);
        let (d, y) = (v(a.sin() * e.cos(), 0.0, a.cos() * e.cos()), e.sin());
        let front = a.cos().max(0.0).powi(2);
        let bump = |ax: f32, ay: f32, w: f32, h: f32| (-((a.sin() * e.cos() - ax) / w).powi(2) - ((y - ay) / h).powi(2)).exp() * f32::from(u8::from(a.cos() > 0.0));
        let face = 0.34 * bump(0.0, -0.02, 0.13, 0.24) + 0.14 * bump(0.0, 0.3, 0.55, 0.09) - 0.2 * (bump(0.32, 0.13, 0.16, 0.08) + bump(-0.32, 0.13, 0.16, 0.08)) + 0.17 * bump(0.0, -0.42, 0.3, 0.06) + 0.13 * bump(0.0, -0.56, 0.27, 0.05) + 0.1 * (bump(0.55, -0.15, 0.2, 0.25) + bump(-0.55, -0.15, 0.2, 0.25));
        let helm = if y > 0.4 { 0.1 } else { 0.0 };
        v(d.x * (1.35 + helm), y * 1.75, d.z * (1.45 + helm)) * (1.0 + 0.05 * front) + v(d.x * 0.3, 0.0, 1.0).normalize() * face * 1.75
    };
    for i in 0..=m {
        for j in 0..n {
            let (p, a, b) = (at(i, j), at(i, j + 1) - at(i, (j + n - 1) % n), at((i + 1).min(m), j) - at(i.saturating_sub(1), j));
            let y = i as f32 / m as f32;
            let c = if y > 0.62 && dice(i * n + j, 471) < 0.4 { 0x757a60 } else if dice(i * n + j, 475) < 0.3 { 0x827c6e } else { 0x8a8475 };
            verts.push((p, a.cross(b).normalize_or(Vec3::Y), c));
        }
    }
    let mut tris = Vec::new();
    for i in 0..m {
        for j in 0..n {
            let (a, b, c, d) = (i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j);
            tris.extend([[a, b, c], [a, c, d]]);
        }
    }
    let mut h = Mesh::default();
    h.shell(&verts, &tris, 232, CONCRETE);
    s.0.put(h, Quat::from_rotation_x(-0.28) * Quat::from_rotation_z(0.12), v(0.0, 1.15, 0.0));
    s.heap(0.0, -1.6, 2.0, 0.7, 0x5c6a38).heap(1.7, 0.4, 1.0, 0.45, 0x5c6a38);
    // Creepers over the crown, slabs that once stood about it.
    for i in 0..22 {
        let (a, r) = (dice(i, 472) * PI + FRAC_PI_2, 0.7 + 0.7 * dice(i, 473));
        s.turned([a.cos() * r, 2.75 - r * 0.75, a.sin() * r - 0.7], [0.5, 0.16, 0.5], a, 0.4, if i % 2 == 0 { 0x47632c } else { 0x5a7834 }, PLAIN);
    }
    for i in 0..5 {
        let a = 0.6 + i as f32 * 0.5;
        s.turned([a.cos() * 3.6, if i % 2 == 0 { 0.7 } else { 0.2 }, a.sin() * 3.6], if i % 2 == 0 { [0.8, 1.5, 0.3] } else { [0.9, 0.35, 1.5] }, FRAC_PI_2 - a, 0.12, 0x857f70, CONCRETE);
    }
    strew(&mut s, 12, [2.6, 4.4], 0.5, 0x857f70, 474);
    s.take()
}

fn pyramid() -> Mesh {
    let mut s = Set::default();
    for i in 0..6 {
        let (w, y) = (7.6 - i as f32 * 1.12, i as f32 * 0.72);
        let n = (w / 0.95) as usize;
        s.cube([0.0, y + 0.3, 0.0], [w - 0.6, 0.72, w - 0.6], 0x77715f, CONCRETE);
        for side in 0..4 {
            for k in 0..n {
                let q = k + side * 11 + i * 50;
                // Blocks have fallen out along the edges.
                if dice(q, 481) < 0.1 + 0.02 * i as f32 {
                    continue;
                }
                let t = (k as f32 + 0.5) / n as f32 * w - w * 0.5;
                let (sn, cs) = (side as f32 * FRAC_PI_2).sin_cos();
                let (x, z) = (t * cs + (w * 0.5 - 0.25) * sn, -t * sn + (w * 0.5 - 0.25) * cs);
                s.turned([x, y + 0.34 + 0.04 * dice(q, 482), z], [w / n as f32 - 0.05, 0.7, 0.55], side as f32 * FRAC_PI_2 + (dice(q, 483) - 0.5) * 0.08, 0.0, [0x948d79, 0x857f6c, 0x9d9682, 0x6f7558][(dice(q, 484) * 4.0) as usize % 4], CONCRETE);
            }
        }
    }
    for i in 0..15 {
        s.cube([0.0, 0.14 + i as f32 * 0.285, 4.35 - i as f32 * 0.235], [1.7, 0.29, 0.5], if i % 2 == 0 { 0xa09984 } else { 0x928b77 }, CONCRETE);
    }
    for x in [-1.05f32, 1.05] {
        s.bar(v(x, 0.2, 4.5), v(x, 4.3, 1.1), 0.38, 0x857f6c);
    }
    s.cube([-0.75, 5.0, -0.2], [0.5, 1.4, 1.4], 0x948d79, CONCRETE).cube([0.75, 4.75, -0.2], [0.5, 0.9, 1.4], 0x857f6c, CONCRETE).cube([0.0, 5.0, -0.8], [1.6, 1.3, 0.4], 0x857f6c, CONCRETE).turned([-0.2, 5.75, -0.3], [1.5, 0.25, 1.4], 0.1, 0.1, 0x9d9682, CONCRETE);
    // The forest is taking it back.
    for i in 0..60 {
        let l = i % 6;
        let w = 3.8 - l as f32 * 0.56;
        let (side, t) = ((i * 7) % 4, (dice(i, 485) * 2.0 - 1.0) * w);
        let (sn, cs) = (side as f32 * FRAC_PI_2).sin_cos();
        s.turned([t * cs + w * sn, l as f32 * 0.72 + 0.72, -t * sn + w * cs], [0.55 + 0.5 * dice(i, 486), 0.2 + 0.3 * dice(i, 487), 0.45], i as f32, 0.2, [0x47632c, 0x5a7834, 0x3b5526][i % 3], PLAIN);
    }
    strew(&mut s, 14, [4.9, 6.2], 0.7, 0x857f6c, 488);
    s.take()
}

fn pineapples() -> Mesh {
    let mut s = Set::default();
    for row in 0..7 {
        let z = row as f32 * 1.25 - 3.9;
        s.cube([0.0, 0.05, z], [9.0, 0.14, 0.75], 0x7a4a30, PLAIN);
        for i in 0..13 {
            let q = row * 13 + i;
            let b = v(i as f32 * 0.68 - 4.1 + (dice(q, 491) - 0.5) * 0.12, 0.1, z);
            for k in 0..8 {
                let a = k as f32 / 8.0 * TAU + dice(q, 492) * 2.0;
                let (o, n) = (v(a.cos(), 0.0, a.sin()), v(-a.sin(), 0.0, a.cos()) * 0.06);
                s_tri(&mut s, b - n, b + n, b + o * 0.36 + Vec3::Y * (0.3 + 0.16 * (k % 2) as f32), if k % 2 == 0 { 0x6f8f58 } else { 0x5c7c4a });
            }
            if dice(q, 493) < 0.55 {
                s.0.cyl(b.x, b.z, 0.28, 0.56, 0.1, 0.085, 8, 0xc9882c, 190, 0, PLAIN);
                s.0.cyl(b.x, b.z, 0.56, 0.74, 0.05, 0.1, 5, 0x6a8a3c, 210, 0, PLAIN);
            }
        }
    }
    for (i, (x, z, y)) in [(5.5f32, -2.6f32, 0.0f32), (5.5, -1.7, 0.0), (5.5, -2.15, 0.45), (5.6, 1.4, 0.0)].into_iter().enumerate() {
        s.cube([x, y + 0.22, z], [0.75, 0.42, 0.8], 0xb28a58, WOOD).heap(x, z, 0.33, y + 0.6, if i % 2 == 0 { 0xc9882c } else { 0xb97826 });
    }
    s.take()
}

fn coffee() -> Mesh {
    let mut s = Set::default();
    s.cube([0.0, 0.06, 0.0], [10.6, 0.16, 7.6], 0xb3aa98, CONCRETE);
    let hues = [0x8c3a28, 0xa8602e, 0x6b4a30, 0xc09a5c, 0x543a28];
    for i in 0..4 {
        for j in 0..2 {
            let (x, z) = (i as f32 * 2.55 - 3.8, j as f32 * 3.6 - 1.8);
            let c = hues[(i * 2 + j * 3) % 5];
            s.cube([x, 0.16, z], [2.25, 0.05, 3.2], c, PLAIN);
            for k in 0..9 {
                s.turned([x, 0.19, z - 1.4 + k as f32 * 0.35], [2.2, 0.05, 0.16], 0.0, 0.0, if k % 2 == 0 { c + 0x0c0a08 } else { c - 0x080606 }, PLAIN);
            }
        }
    }
    s.heap(-5.0, 3.0, 0.7, 0.75, 0x6b4a30);
    for i in 0..7 {
        s.turned([5.9, 0.24 + (i / 4) as f32 * 0.38, -2.4 + (i % 4) as f32 * 0.62 + (i / 4) as f32 * 0.3], [0.9, 0.38, 0.56], (dice(i, 501) - 0.5) * 0.3, 0.0, 0xb79b6c, CLOTH);
    }
    s.bar(v(1.3, 0.2, 0.2), v(1.0, 0.24, -1.7), 0.05, OAK).cube([1.0, 0.24, -1.75], [0.75, 0.12, 0.08], OAK, WOOD);
    barrow(&mut s, 5.9, 1.9, 0.3, 0x8c3a28);
    // The sheet that goes over it when it rains.
    s.0.put({ let mut m = Mesh::default(); m.cyl(0.0, 0.0, -2.6, 2.6, 0.2, 0.2, 10, 0x2f6a86, 210, 0, CLOTH); m }, Quat::from_rotation_z(FRAC_PI_2), v(-1.0, 0.3, 4.3));
    s.take()
}

fn lotus() -> Mesh {
    let mut s = Set::default();
    patch(&mut s, 0.0, 0.0, [4.9, 4.1], 0.02, 0x5c6638, 235, 4);
    patch(&mut s, 0.0, 0.0, [4.4, 3.6], 0.05, 0x24474a, 16, 4);
    for i in 0..46 {
        let (a, k) = (dice(i, 511) * TAU, dice(i, 512).sqrt() * 0.9);
        let (x, z, r) = (a.cos() * k * 4.2, a.sin() * k * 3.4, 0.2 + 0.24 * dice(i, 513));
        if (x - 0.4).abs() < 0.8 && z > 0.6 {
            continue;
        }
        let y = 0.07 + 0.012 * (i % 5) as f32;
        s.0.cyl(x, z, y, y + 0.015, r, r, 11, [0x5f8a3e, 0x4e7836, 0x7a9a48][i % 3], 120, 0, PLAIN);
        if dice(i, 514) < 0.36 {
            let c = if i % 4 == 0 { 0xf0e8e6 } else { 0xd987a4 };
            for p in 0..8 {
                let b = p as f32 / 8.0 * TAU;
                let (o, n) = (v(b.cos(), 0.0, b.sin()), v(-b.sin(), 0.0, b.cos()) * 0.06);
                let q = v(x + 0.1, 0.2, z + 0.1);
                s_tri(&mut s, q - n, q + n, q + o * if p % 2 == 0 { 0.2 } else { 0.12 } + Vec3::Y * 0.17, c);
            }
        }
    }
    for i in 0..9 {
        s.cube([0.4, 0.42, 1.0 + i as f32 * 0.4], [1.1, 0.06, 0.34], if i % 3 == 0 { 0x8b7a62 } else { 0x9a896f }, WOOD);
    }
    for (x, z) in [(-0.1f32, 1.0f32), (0.9, 1.0), (-0.1, 2.7), (0.9, 2.7)] {
        s.post(x, z, 0.0, 0.75, 0.06, OAK, WOOD);
    }
    s.turned([-2.4, 0.2, 2.0], [0.75, 0.3, 2.7], 0.9, 0.0, 0x6d573f, WOOD).turned([-2.4, 0.33, 2.0], [0.5, 0.08, 2.3], 0.9, 0.0, 0x3c3024, WOOD);
    for i in 0..26 {
        let a = 3.4 + dice(i, 515) * 2.0;
        let h = 0.9 + 0.7 * dice(i, 516);
        s.turned([a.cos() * 4.5, h * 0.5, a.sin() * 3.7], [0.05, h, 0.08], a * 9.0, dice(i, 517) * 0.3 - 0.15, 0x7c8a44, PLAIN);
    }
    s.take()
}

fn bonfire() -> Mesh {
    let mut s = Set::default();
    // Stacked for midsummer night, and logs round it to sit on.
    patch(&mut s, 0.0, 0.0, [2.1, 2.1], 0.02, 0x3d342a, 245, 6);
    for y in 0..6 {
        let w = 1.9 - y as f32 * 0.2;
        for e in [-1.0f32, 1.0] {
            let (x, z, sx, sz) = if y % 2 == 0 { (0.0, e * w * 0.42, w, 0.2) } else { (e * w * 0.42, 0.0, 0.2, w) };
            s.cube([x, 0.14 + y as f32 * 0.21, z], [sx, 0.2, sz], if y % 2 == 0 { 0x7a6246 } else { 0x6a543c }, WOOD);
        }
    }
    for i in 0..16 {
        let a = i as f32 / 16.0 * TAU;
        s.bar(v(a.cos() * 1.35, 0.0, a.sin() * 1.35), v(a.cos() * 0.12, 2.9 + 0.4 * dice(i, 521), a.sin() * 0.12), 0.1, [0x7d684c, 0x5f4c38, 0x8d7a5c][i % 3]);
    }
    for i in 0..6 {
        let a = i as f32 / 6.0 * TAU + 0.3;
        s.0.put({ let mut m = Mesh::default(); m.cyl(0.0, 0.0, -0.85, 0.85, 0.2, 0.2, 9, 0x6b553d, 235, 0, WOOD); m.cyl(0.0, 0.0, -0.86, 0.86, 0.16, 0.16, 9, 0xb99a6c, 235, 0, WOOD); m }, Quat::from_rotation_y(-a) * Quat::from_rotation_x(FRAC_PI_2), v(a.cos() * 3.6, 0.2, a.sin() * 3.6));
    }
    for i in 0..10 {
        s.cube([4.9 + (i % 3) as f32 * 0.05, 0.16 + (i / 4) as f32 * 0.24, -1.2 + (i % 4) as f32 * 0.27], [1.0, 0.22, 0.22], if i % 2 == 0 { 0x7d6448 } else { 0x9a7f5c }, WOOD);
    }
    s.take()
}

/// Model, room (radius), how uneven the ground may be, climates as in `scenes`.
const ALL: [(&str, fn() -> Mesh, f32, f32, &str); 27] = [
    ("sg:mill", mill, 5.0, 0.6, "ts"),
    ("sg:vineyard", vineyard, 6.6, 0.6, "t"),
    ("sg:balloon", balloon, 6.4, 0.6, "tsdp"),
    ("sg:carousel", carousel, 5.2, 0.4, "t"),
    ("sg:keep", keep, 6.0, 1.0, "tw"),
    ("sg:observatory", observatory, 4.4, 0.5, "tw"),
    ("sg:pumpkins", pumpkins, 5.2, 0.5, "t"),
    ("sg:cairn", cairn, 5.4, 0.9, "tsw"),
    ("sg:rocket", rocket, 6.2, 0.6, "sdw"),
    ("sg:windpump", windpump, 4.6, 0.5, "tsd"),
    ("sg:salt", salt, 7.4, 0.35, "dp"),
    ("sg:spiral", spiral, 6.8, 0.6, "sd"),
    ("sg:maze", maze, 5.4, 0.5, "tsw"),
    ("sg:dig", dig, 6.8, 0.5, "sd"),
    ("sg:oasis", oasis, 5.2, 0.4, "d"),
    ("sg:spring", spring, 6.4, 0.45, "sw"),
    ("sg:kennels", kennels, 5.6, 0.5, "w"),
    ("sg:weather", weather, 4.8, 0.6, "swd"),
    ("sg:rink", rink, 8.0, 0.3, "w"),
    ("sg:snowmen", snowmen, 5.0, 0.5, "w"),
    ("sg:paddies", paddies, 7.6, 0.5, "p"),
    ("sg:colossus", colossus, 4.8, 0.7, "p"),
    ("sg:pyramid", pyramid, 6.4, 0.7, "p"),
    ("sg:pineapples", pineapples, 6.6, 0.5, "p"),
    ("sg:coffee", coffee, 7.0, 0.45, "p"),
    ("sg:lotus", lotus, 5.4, 0.35, "tp"),
    ("sg:bonfire", bonfire, 5.4, 0.5, "tw"),
];

/// How much room a thing needs.
pub fn room(id: &str) -> Option<f32> {
    ALL.iter().find(|s| s.0 == id).map(|s| s.2)
}

/// How far apart they are at least, metres.
const APART: f32 = 48.0;

/// Where they stand on this map, the emptiest place first.
pub fn places(w: &World, home: char, salt: u32, ok: &mut dyn FnMut(f32, f32, f32, f32) -> bool) -> Vec<crate::scenes::Place> {
    let mut list: Vec<usize> = (0..ALL.len()).filter(|k| ALL[*k].4.contains(home)).collect();
    list.sort_by(|a, b| hash(*a as f32, 3.0, salt).total_cmp(&hash(*b as f32, 3.0, salt)));
    // A big map has room to see each twice.
    if w.half > 300.0 {
        list.extend(list.clone());
    }
    // How much there is to look at in every eight metres.
    const C: f32 = 8.0;
    let n = (w.half * 2.0 / C) as i32;
    let mut full = vec![0.0f32; (n * n) as usize];
    let mut add = |x: f32, z: f32, k: f32| {
        let (i, j) = (((x + w.half) / C) as i32, ((z + w.half) / C) as i32);
        if (0..n).contains(&i) && (0..n).contains(&j) {
            full[(j * n + i) as usize] += k;
        }
    };
    w.trees.iter().for_each(|t| add(t.1.x, t.1.z, 1.0));
    w.rocks.iter().for_each(|t| add(t.x, t.z, 0.5));
    w.civ.iter().for_each(|t| add(t.x, t.z, 8.0));
    let mut spots: Vec<(f32, f32, f32)> = Vec::new();
    for j in 2..n - 2 {
        for i in 2..n - 2 {
            let mut k = 0.0;
            for b in (j - 3).max(0)..(j + 4).min(n) {
                for a in (i - 4).max(0)..(i + 5).min(n) {
                    k += full[(b * n + a) as usize];
                }
            }
            let r = |s: u32| hash(i as f32, j as f32, salt + s);
            // Few look at the rim of the map.
            let rim = (4 - i.min(j).min(n - 1 - i).min(n - 1 - j).min(4)) as f32;
            spots.push((k + 5.0 * r(1) + 5.0 * rim, (i as f32 + r(2)) * C - w.half, (j as f32 + r(3)) * C - w.half));
        }
    }
    spots.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<crate::scenes::Place> = Vec::new();
    for (_, x, z) in spots {
        if out.iter().any(|o| (o.x - x).hypot(o.z - z) < APART) {
            continue;
        }
        // The next on the list that fits here; twins far from each other.
        let fits = (0..list.len()).find(|k| {
            let (id, _, room, rough, _) = ALL[list[*k]];
            out.iter().all(|o| o.id != id || (o.x - x).hypot(o.z - z) > 220.0) && ok(x, z, room, rough)
        });
        if let Some(k) = fits {
            out.push(crate::scenes::Place { id: ALL[list.remove(k)].0, x, z, yaw: hash(x, z, salt + 4) * TAU });
        }
        if list.is_empty() {
            break;
        }
    }
    out
}

pub fn add_models(out: &mut Models) {
    for (id, make, ..) in ALL {
        make().into_model(out, id);
    }
    sails().into_model(out, "sg:sails");
    fan().into_model(out, "sg:fan");
}
