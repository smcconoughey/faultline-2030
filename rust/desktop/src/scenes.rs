//! Something to find on every stretch of open ground: a camp, a chapel in
//! ruins, a sawmill, bones in the sand. Each climate has its own, and no two
//! neighbours are alike. Scenery only: units drive through, and whatever is
//! built there clears it.
use crate::assets3d::{Models, World};
use crate::dressing::hash;
use crate::land::Road;
use crate::props::Mesh;
use crate::roadside::Prop;
use glam::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const PLAIN: u8 = 0;
pub const STEEL: u8 = 3;
pub const CONCRETE: u8 = 5;
pub const TIN: u8 = 6;
pub const WOOD: u8 = 8;
pub const CLOTH: u8 = 11;
pub const ADOBE: u8 = 12;
/// Old paint with rust breaking through.
pub const WORN: u8 = 25;

pub const OAK: u32 = 0x7a6246;
pub const GREY: u32 = 0x8b8172;
pub const STONE: u32 = 0x9a9486;
pub const STRAW: u32 = 0xc2a46c;

pub fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
pub fn dice(a: usize, b: usize) -> f32 {
    hash(a as f32, b as f32, 1777)
}

/// Shorthand over `Mesh`: a box by its middle and size, turned by `yaw`.
#[derive(Default)]
pub struct Set(pub Mesh);

impl Set {
    pub fn cube(&mut self, c: [f32; 3], s: [f32; 3], col: u32, kind: u8) -> &mut Self {
        self.turned(c, s, 0.0, 0.0, col, kind)
    }
    pub fn turned(&mut self, c: [f32; 3], s: [f32; 3], yaw: f32, tilt: f32, col: u32, kind: u8) -> &mut Self {
        let metal = if matches!(kind, STEEL | TIN) { 110 } else { 0 };
        self.0.cube(c.into(), s.into(), yaw, tilt, col, if metal > 0 { 150 } else { 225 }, metal, 0, kind);
        self
    }
    pub fn post(&mut self, x: f32, z: f32, y: f32, h: f32, r: f32, col: u32, kind: u8) -> &mut Self {
        self.0.cyl(x, z, y, y + h, r, r * 0.92, 7, col, 215, if kind == STEEL { 120 } else { 0 }, kind);
        self
    }
    /// A bar between two points.
    pub fn bar(&mut self, a: Vec3, b: Vec3, t: f32, col: u32) -> &mut Self {
        crate::marks::beam(&mut self.0, a, b, t, col);
        self
    }
    pub fn put(&mut self, m: Mesh, yaw: f32, at: [f32; 3]) -> &mut Self {
        self.0.put(m, Quat::from_rotation_y(yaw), at.into());
        self
    }
    /// Two slopes meeting in a ridge along z, and the ends closed.
    pub fn gable(&mut self, c: [f32; 3], w: f32, l: f32, h: f32, col: u32, ends: u32, kind: u8) -> &mut Self {
        let p = |x: f32, y: f32, z: f32| v(c[0] + x * w * 0.5, c[1] + y * h, c[2] + z * l * 0.5);
        self.0.quad(p(1.0, 0.0, 1.0), p(1.0, 0.0, -1.0), p(0.0, 1.0, -1.0), p(0.0, 1.0, 1.0), col, 230, 0, 0, kind);
        self.0.quad(p(-1.0, 0.0, -1.0), p(-1.0, 0.0, 1.0), p(0.0, 1.0, 1.0), p(0.0, 1.0, -1.0), col, 230, 0, 0, kind);
        self.0.tri(p(-1.0, 0.0, 0.97), p(1.0, 0.0, 0.97), p(0.0, 1.0, 0.97), ends, 235, kind);
        self.0.tri(p(1.0, 0.0, -0.97), p(-1.0, 0.0, -0.97), p(0.0, 1.0, -0.97), ends, 235, kind);
        self
    }
    /// A loose heap of something.
    pub fn heap(&mut self, x: f32, z: f32, r: f32, h: f32, col: u32) -> &mut Self {
        let n = 11;
        let k = |f: f32| [16, 8, 0].iter().fold(0, |c, s| c | (((col >> s & 255) as f32 * f).min(255.0) as u32) << s);
        let mut verts = vec![(v(x, h, z), Vec3::Y, k(1.06))];
        for (ring, y) in [(0.45, 0.68), (1.0, -0.1)] {
            for i in 0..n {
                let a = i as f32 / n as f32 * TAU;
                let q = ring * r * (0.86 + 0.28 * dice(i + (x * 7.0) as usize, (z * 5.0 + r * 9.0) as usize));
                verts.push((v(x + a.cos() * q, y * h, z + a.sin() * q), v(a.cos() * h, r, a.sin() * h).normalize(), k(0.86 + 0.2 * dice(i, 3))));
            }
        }
        let mut tris = Vec::new();
        for i in 0..n {
            let j = (i + 1) % n;
            tris.extend([[0, 1 + j, 1 + i], [1 + i, 1 + j, 1 + n + j], [1 + i, 1 + n + j, 1 + n + i]]);
        }
        self.0.shell(&verts, &tris, 245, PLAIN);
        self
    }
    /// A ring of stones round ashes and half-burnt logs.
    pub fn fire(&mut self, x: f32, z: f32) -> &mut Self {
        for i in 0..9 {
            let a = i as f32 / 9.0 * TAU;
            self.turned([x + a.cos() * 0.62, 0.1, z + a.sin() * 0.62], [0.3, 0.24, 0.26], a * 2.3, 0.2, 0x77726a, CONCRETE);
        }
        self.0.cyl(x, z, 0.0, 0.06, 0.55, 0.5, 9, 0x24211e, 245, 0, PLAIN);
        for i in 0..3 {
            self.turned([x, 0.16, z], [0.12, 0.12, 0.95], i as f32 * 1.05, 0.12, 0x2f2721, WOOD);
        }
        self
    }
    pub fn take(&mut self) -> Mesh {
        std::mem::take(&mut self.0)
    }
}

/* ---------- farm and wood ---------- */

fn hives() -> Mesh {
    let mut s = Set::default();
    for i in 0..8 {
        let (x, z) = ((i % 4) as f32 * 1.25 - 1.9, (i / 4) as f32 * 2.0 - 1.0);
        let col = [0xc9b98a, 0x7f9aa6, 0xb9a26a, 0xd2cbb6, 0x8ea27c][(dice(i, 1) * 5.0) as usize % 5];
        s.cube([x, 0.14, z], [0.8, 0.1, 0.8], OAK, WOOD).cube([x, 0.46, z], [0.62, 0.55, 0.62], col, WOOD);
        if dice(i, 2) < 0.6 {
            s.cube([x, 0.94, z], [0.62, 0.4, 0.62], col, WOOD).cube([x, 1.18, z], [0.74, 0.08, 0.74], 0x9aa0a2, TIN);
        } else {
            s.cube([x, 0.77, z], [0.74, 0.08, 0.74], 0x9aa0a2, TIN);
        }
        s.cube([x, 0.24, z + 0.4], [0.5, 0.04, 0.2], OAK, WOOD);
    }
    s.take()
}

fn hay_wagon() -> Mesh {
    let mut s = Set::default();
    s.cube([0.0, 0.85, 0.0], [1.9, 0.14, 4.2], OAK, WOOD);
    for x in [-1.0, 1.0] {
        s.turned([x * 1.04, 1.25, 0.0], [0.07, 0.75, 4.2], 0.0, 0.0, GREY, WOOD);
        for z in [-1.35, 1.35] {
            s.0.put({ let mut w = Mesh::default(); w.cyl(0.0, 0.0, -0.06, 0.06, 0.55, 0.55, 12, 0x5d4a36, 230, 0, WOOD); w.cyl(0.0, 0.0, -0.1, 0.1, 0.14, 0.14, 8, 0x3e342a, 200, 0, WOOD); w }, Quat::from_rotation_z(FRAC_PI_2), v(x * 1.18, 0.55, z));
        }
    }
    s.bar(v(0.0, 0.8, 2.1), v(0.0, 0.25, 4.0), 0.12, OAK);
    s.heap(0.0, -0.7, 1.35, 2.35, STRAW).heap(0.05, 0.75, 1.25, 2.1, 0xb99a60).heap(-1.9, -1.6, 1.0, 0.5, STRAW);
    s.take()
}

fn tractor() -> Mesh {
    let mut s = Set::default();
    let red = 0x8e3a2a;
    s.cube([0.0, 0.95, 0.75], [0.8, 0.62, 1.7], red, WORN).cube([0.0, 0.9, 1.63], [0.72, 0.5, 0.08], 0x2a2c2c, PLAIN).cube([0.0, 0.75, -0.55], [0.9, 0.4, 1.1], 0x33363a, STEEL);
    s.cube([0.0, 2.08, -0.6], [1.35, 0.1, 1.45], red, WORN).cube([0.0, 1.62, -0.6], [1.12, 0.82, 1.2], 0x26323a, PLAIN);
    s.post(0.28, 1.1, 1.2, 0.95, 0.05, 0x2c2a28, STEEL);
    let wheel = |r: f32, w: f32| { let mut m = Mesh::default(); m.cyl(0.0, 0.0, -w, w, r, r, 14, 0x232323, 235, 0, PLAIN); m.cyl(0.0, 0.0, -w - 0.03, w + 0.03, r * 0.5, r * 0.5, 10, 0xc7a640, 170, 30, WORN); m };
    for x in [-1.0, 1.0] {
        s.0.put(wheel(0.78, 0.2), Quat::from_rotation_z(FRAC_PI_2), v(x * 0.82, 0.78, -0.75));
        s.0.put(wheel(0.42, 0.13), Quat::from_rotation_z(FRAC_PI_2), v(x * 0.62, 0.42, 1.25));
    }
    // The plough it was pulling, and what it turned over.
    s.cube([0.0, 0.62, -2.3], [0.14, 0.14, 2.0], 0x3f5a78, WORN);
    for i in 0..4 {
        s.turned([i as f32 * 0.32 - 0.5, 0.34, -1.9 - i as f32 * 0.42], [0.08, 0.5, 0.42], 0.6, 0.3, 0x9aa0a2, STEEL);
    }
    s.take()
}

fn hide() -> Mesh {
    let mut s = Set::default();
    for (x, z) in [(-0.75, -0.75), (0.75, -0.75), (-0.75, 0.75), (0.75, 0.75)] {
        s.bar(v(x * 1.35, -0.1, z * 1.35), v(x, 2.6, z), 0.14, 0x6d573f);
    }
    s.cube([0.0, 2.62, 0.0], [1.8, 0.12, 1.8], OAK, WOOD).cube([0.0, 3.0, 0.82], [1.7, 0.7, 0.07], OAK, WOOD).cube([0.82, 3.0, 0.0], [0.07, 0.7, 1.7], GREY, WOOD).cube([-0.82, 3.0, 0.0], [0.07, 0.7, 1.7], GREY, WOOD);
    s.turned([0.0, 4.1, 0.0], [2.1, 0.08, 2.1], 0.0, 0.16, 0x4d5a45, WOOD);
    for (x, z) in [(-0.8, -0.8), (0.8, -0.8), (-0.8, 0.8), (0.8, 0.8)] {
        s.cube([x, 3.35, z], [0.09, 1.4, 0.09], OAK, WOOD);
    }
    for x in [-0.25, 0.25] {
        s.bar(v(x, 0.0, -2.1), v(x, 2.65, -0.95), 0.07, OAK);
    }
    for i in 0..7 {
        let k = i as f32 / 7.0;
        s.cube([0.0, 0.2 + k * 2.45, -2.0 + k * 1.1], [0.56, 0.05, 0.08], GREY, WOOD);
    }
    s.take()
}

fn camp(cloth: [u32; 3]) -> Mesh {
    let mut s = Set::default();
    for (i, a) in [0.3f32, 2.2, 4.0].into_iter().enumerate() {
        let mut t = Set::default();
        t.gable([0.0, 0.0, 0.0], 2.0, 2.8, 1.45, cloth[i], 0x3a372f, CLOTH).cube([0.0, 0.02, 1.7], [1.3, 0.05, 0.9], 0x7f7358, CLOTH);
        s.put(t.take(), -a - FRAC_PI_2, [a.cos() * 3.3, 0.0, a.sin() * 3.3]);
    }
    s.fire(0.0, 0.0);
    for i in 0..3 {
        let a = 1.2 + i as f32 * 2.0;
        s.turned([a.cos() * 1.5, 0.18, a.sin() * 1.5], [0.32, 0.32, 1.2], -a, 0.0, 0x6b553d, WOOD);
    }
    s.cube([2.4, 0.3, -2.1], [0.8, 0.55, 0.55], 0x5d6a50, PLAIN).cube([2.9, 0.22, -1.4], [0.45, 0.45, 0.45], 0x8a7052, WOOD);
    s.take()
}

fn sawmill() -> Mesh {
    let mut s = Set::default();
    let log = |r: f32, l: f32| { let mut m = Mesh::default(); m.cyl(0.0, 0.0, -l, l, r, r * 0.9, 9, 0x6e5840, 235, 0, WOOD); m.cyl(0.0, 0.0, -l - 0.01, l + 0.01, r * 0.8, r * 0.72, 9, 0xb99a6c, 235, 0, WOOD); m };
    for (row, n) in [(0, 6), (1, 5), (2, 3)] {
        for i in 0..n {
            let r = 0.27 + dice(i, row) * 0.06;
            s.0.put(log(r, 2.4), Quat::from_rotation_x(FRAC_PI_2), v(-4.4 + (i as f32 + row as f32 * 0.5) * 0.62, 0.28 + row as f32 * 0.5, -0.6));
        }
    }
    // The saw bench under its roof, sawdust beside it.
    for (x, z) in [(0.4, -2.0), (3.6, -2.0), (0.4, 1.4), (3.6, 1.4)] {
        s.post(x, z, 0.0, 2.5, 0.1, OAK, WOOD);
    }
    s.gable([2.0, 2.45, -0.3], 4.4, 4.6, 0.95, 0x76503c, OAK, TIN);
    s.cube([2.0, 0.75, -0.3], [1.0, 0.12, 3.6], GREY, WOOD).cube([2.0, 0.36, -1.4], [0.8, 0.7, 0.12], OAK, WOOD).cube([2.0, 0.36, 0.8], [0.8, 0.7, 0.12], OAK, WOOD);
    s.0.put({ let mut d = Mesh::default(); d.cyl(0.0, 0.0, -0.02, 0.02, 0.55, 0.55, 18, 0xb4b9bb, 70, 220, STEEL); d }, Quat::from_rotation_z(FRAC_PI_2), v(2.0, 0.95, -0.3));
    s.heap(3.9, -0.1, 0.9, 0.7, 0xc9a874);
    for (k, h) in [(0.0f32, 5), (1.5, 3)] {
        for i in 0..h {
            s.turned([0.9 + k, 0.12 + i as f32 * 0.2, 3.0], [1.2, 0.14, 2.6 - k * 0.2], (dice(i, 9) - 0.5) * 0.05, 0.0, if i % 2 == 0 { 0xc4a677 } else { 0xb39464 }, WOOD);
        }
    }
    s.take()
}

fn garden() -> Mesh {
    let mut s = Set::default();
    s.cube([-2.7, 1.0, -2.0], [2.0, 2.0, 1.7], 0x6f7f6c, WOOD).gable([-2.7, 2.0, -2.0], 2.4, 2.1, 0.7, 0x5a4a40, 0x6f7f6c, WOOD).cube([-2.7, 0.85, -1.13], [0.75, 1.6, 0.05], 0x4c4338, WOOD);
    s.post(-1.3, -1.5, 0.0, 1.0, 0.33, 0x3f5a4a, PLAIN);
    for i in 0..4 {
        let x = -0.3 + i as f32 * 1.15;
        s.cube([x, 0.13, -0.2], [0.85, 0.26, 4.0], 0x5d4a36, WOOD).cube([x, 0.25, -0.2], [0.7, 0.06, 3.86], 0x3b2d22, PLAIN);
        for k in 0..9 {
            let z = -2.0 + k as f32 * 0.45;
            let (c, h) = [(0x5f8042, 0.24), (0x3f6a34, 0.34), (0x88923e, 0.2), (0x6f3040, 0.22)][i];
            s.turned([x + (dice(k, i) - 0.5) * 0.12, 0.27 + h * 0.5, z], [0.34, h, 0.32], dice(i, k) * 3.0, 0.0, c, PLAIN);
        }
    }
    for i in 0..6 {
        s.bar(v(-3.3 + i as f32 * 0.5, 0.0, 1.7), v(-3.05 + i as f32 * 0.42, 1.8, 1.4), 0.04, 0x9b8458).heap(-3.2 + i as f32 * 0.46, 1.6, 0.28, 1.1, 0x4c7038);
    }
    s.take()
}

fn laundry() -> Mesh {
    let mut s = Set::default();
    for x in [-2.6, 2.6] {
        s.post(x, 0.0, 0.0, 2.1, 0.07, 0x8f8b82, STEEL).cube([x, 2.05, 0.0], [0.07, 0.07, 1.3], 0x8f8b82, STEEL);
    }
    for (row, z) in [-0.5f32, 0.5].into_iter().enumerate() {
        s.cube([0.0, 2.04, z], [5.2, 0.02, 0.02], 0xd8d6cc, PLAIN);
        let mut x = -2.2;
        for i in 0..6 {
            let w = 0.45 + dice(i, row) * 0.75;
            let h = 0.6 + dice(row, i) * 0.65;
            let c = [0xe2e0d8, 0xb7c3cc, 0xa9695a, 0xe6dcc4, 0x55708a, 0xc8b070][(dice(i * 3, row + 5) * 6.0) as usize % 6];
            if x + w < 2.4 {
                s.turned([x + w / 2.0, 2.02 - h / 2.0, z], [w, h, 0.02], 0.0, (dice(i, 8) - 0.5) * 0.5, c, CLOTH);
            }
            x += w + 0.15;
        }
    }
    s.cube([1.6, 0.16, 1.4], [0.7, 0.32, 0.5], 0xb68c58, CLOTH);
    s.take()
}

fn greenhouse() -> Mesh {
    let mut s = Set::default();
    for k in 0..2 {
        let x = k as f32 * 3.6 - 1.8;
        s.cube([x, 0.2, 0.0], [3.0, 0.4, 7.0], 0xa5a196, CONCRETE);
        s.0.cube(v(x, 0.95, 0.0), v(2.86, 1.2, 6.86), 0.0, 0.0, 0x4f6f56, 45, 40, 0, PLAIN);
        s.gable([x, 1.55, 0.0], 3.0, 7.0, 0.9, 0x9fb8ae, 0x8aa79a, STEEL);
        for i in 0..8 {
            let z = -3.5 + i as f32;
            for e in [-1.0, 1.0] {
                s.cube([x + e * 1.47, 0.95, z], [0.07, 1.2, 0.07], 0xdcdcd6, STEEL).bar(v(x + e * 1.5, 1.56, z), v(x, 2.47, z), 0.06, 0xdcdcd6);
            }
        }
    }
    s.cube([0.0, 0.3, 4.4], [1.3, 0.5, 0.7], OAK, WOOD).heap(1.9, 4.6, 0.7, 0.5, 0x4a3828);
    s.take()
}

/* ---------- old stones ---------- */

fn chapel() -> Mesh {
    let mut s = Set::default();
    s.cube([0.0, 0.06, 0.0], [5.0, 0.14, 8.2], 0x857f72, CONCRETE);
    // Walls broken off at every height.
    for i in 0..9 {
        let z = -3.8 + i as f32 * 0.95;
        for (e, x) in [-2.4f32, 2.4].into_iter().enumerate() {
            let h = 0.5 + 2.7 * (1.0 - i as f32 / 11.0) * (0.45 + 0.75 * dice(i, e));
            s.cube([x, h / 2.0, z], [0.55, h, 0.97], if dice(i, e + 4) < 0.5 { STONE } else { 0x8c8678 }, CONCRETE);
        }
    }
    // The east wall still has its pointed window.
    for x in [-1.75, 1.75] {
        s.cube([x, 2.0, -4.0], [1.4, 4.0, 0.6], STONE, CONCRETE);
    }
    s.cube([0.0, 0.7, -4.0], [2.2, 1.4, 0.6], STONE, CONCRETE);
    for e in [-1.0, 1.0] {
        s.0.put({ let mut m = Mesh::default(); m.cube(v(0.0, 0.0, 0.0), v(0.5, 2.1, 0.6), 0.0, 0.0, 0xa39c8d, 230, 0, 0, CONCRETE); m }, Quat::from_rotation_z(e * 0.55), v(e * 0.62, 4.1, -4.0));
        s.turned([e * 1.9, 4.3, -4.0], [1.0, 0.8, 0.6], 0.0, 0.0, STONE, CONCRETE);
    }
    for i in 0..14 {
        let q = 0.25 + dice(i, 31) * 0.4;
        s.turned([dice(i, 32) * 7.0 - 3.5, q * 0.35, dice(i, 33) * 9.0 - 3.6], [q, q * 0.8, q * 1.2], dice(i, 34) * 3.0, 0.3, 0x948d7e, CONCRETE);
    }
    s.take()
}

fn graves() -> Mesh {
    let mut s = Set::default();
    for i in 0..20 {
        let (x, z) = ((i % 5) as f32 * 1.35 - 2.7, (i / 5) as f32 * 1.7 - 2.4);
        let c = [0x9c988e, 0x7f7d78, 0xb0aa9c][(dice(i, 40) * 3.0) as usize % 3];
        if dice(i, 41) < 0.12 {
            continue;
        }
        let lean = (dice(i, 42) - 0.5) * 0.3;
        if dice(i, 43) < 0.3 {
            s.turned([x, 0.6, z], [0.14, 1.2, 0.14], 0.0, lean, c, CONCRETE).turned([x, 0.85, z], [0.62, 0.14, 0.14], 0.0, lean, c, CONCRETE);
        } else {
            s.turned([x, 0.4, z], [0.55, 0.85, 0.15], 0.0, lean, c, CONCRETE);
        }
        s.cube([x, 0.05, z + 0.62], [0.6, 0.1, 0.95], 0x5c6a44, PLAIN);
    }
    for x in [-3.7, 3.7] {
        s.cube([x, 0.35, 0.1], [0.35, 0.7, 7.4], 0x89837a, CONCRETE);
    }
    s.cube([0.0, 0.35, -3.6], [7.7, 0.7, 0.35], 0x89837a, CONCRETE).cube([-2.4, 0.35, 3.8], [2.9, 0.7, 0.35], 0x89837a, CONCRETE).cube([2.4, 0.35, 3.8], [2.9, 0.7, 0.35], 0x89837a, CONCRETE);
    for x in [-0.95, 0.95] {
        s.cube([x, 0.75, 3.8], [0.4, 1.5, 0.45], STONE, CONCRETE);
    }
    s.take()
}

fn well(stone: u32, roof: u32) -> Mesh {
    let mut s = Set::default();
    for i in 0..12 {
        let a = i as f32 / 12.0 * TAU;
        for y in 0..3 {
            let b = a + y as f32 * 0.26;
            s.turned([b.cos() * 0.9, 0.15 + y as f32 * 0.28, b.sin() * 0.9], [0.3, 0.27, 0.5], -b, 0.0, if (i + y) % 3 == 0 { stone - 0x101010 } else { stone }, CONCRETE);
        }
    }
    s.0.cyl(0.0, 0.0, 0.0, 0.3, 0.8, 0.8, 12, 0x14181a, 60, 0, PLAIN);
    for x in [-1.0, 1.0] {
        s.cube([x, 1.2, 0.0], [0.13, 2.4, 0.13], OAK, WOOD);
    }
    s.0.put({ let mut m = Mesh::default(); m.cyl(0.0, 0.0, -1.0, 1.0, 0.1, 0.1, 8, GREY, 230, 0, WOOD); m }, Quat::from_rotation_z(FRAC_PI_2), v(0.0, 1.75, 0.0));
    s.put({ let mut g = Set::default(); g.gable([0.0, 2.3, 0.0], 1.9, 2.7, 0.75, roof, OAK, WOOD); g.take() }, FRAC_PI_2, [0.0; 3]);
    s.cube([0.0, 1.35, 0.0], [0.02, 0.7, 0.02], 0xb0a080, PLAIN).post(0.0, 0.0, 0.85, 0.3, 0.17, 0x6d573f, WOOD);
    s.cube([1.9, 0.25, 0.3], [0.7, 0.5, 1.9], stone, CONCRETE).cube([1.9, 0.46, 0.3], [0.5, 0.06, 1.7], 0x37525c, PLAIN);
    s.take()
}

fn stones() -> Mesh {
    let mut s = Set::default();
    for i in 0..9 {
        let a = i as f32 / 9.0 * TAU;
        let (h, down) = (1.7 + dice(i, 51) * 1.3, dice(i, 52) < 0.2);
        let (x, z) = (a.cos() * 4.2, a.sin() * 4.2);
        if down {
            s.turned([x, 0.3, z], [0.9, 0.55, h], a + 0.5, 0.05, 0x85827a, CONCRETE);
        } else {
            s.turned([x, h * 0.48, z], [0.95, h, 0.55], FRAC_PI_2 - a, (dice(i, 53) - 0.5) * 0.24, if i % 2 == 0 { 0x8d8a81 } else { 0x7d7b74 }, CONCRETE);
        }
    }
    s.turned([0.3, 0.25, 0.2], [2.0, 0.5, 1.2], 0.4, 0.0, 0x8d8a81, CONCRETE);
    s.take()
}

fn columns() -> Mesh {
    let mut s = Set::default();
    let sand = 0xc4b08a;
    s.cube([0.0, 0.12, 0.0], [6.4, 0.3, 8.6], 0xb09c78, CONCRETE).cube([0.0, 0.32, 0.0], [5.6, 0.2, 7.8], sand, CONCRETE);
    for i in 0..10 {
        let (x, z) = (if i % 2 == 0 { -2.3 } else { 2.3 }, (i / 2) as f32 * 1.75 - 3.5);
        let h = if dice(i, 61) < 0.35 { 0.5 + dice(i, 62) } else { 3.4 };
        s.cube([x, 0.5, z], [0.85, 0.2, 0.85], sand, CONCRETE);
        s.0.cyl(x, z, 0.6, 0.6 + h, 0.33, 0.29, 10, if i % 3 == 0 { 0xb8a27c } else { sand }, 230, 0, ADOBE);
        if h > 3.0 {
            s.cube([x, 4.1, z], [0.8, 0.24, 0.8], sand, CONCRETE);
        }
    }
    s.cube([-2.3, 4.4, -2.6], [0.75, 0.42, 2.6], sand, CONCRETE);
    // Drums of a fallen one, as they rolled.
    for i in 0..4 {
        s.0.put({ let mut m = Mesh::default(); m.cyl(0.0, 0.0, -0.4, 0.4, 0.32, 0.32, 10, sand, 230, 0, ADOBE); m }, Quat::from_rotation_y(0.7 + i as f32 * 0.2) * Quat::from_rotation_x(FRAC_PI_2), v(3.9 + (i % 2) as f32 * 0.5, 0.3, i as f32 * 1.05 - 0.6));
    }
    s.take()
}

/* ---------- desert ---------- */

fn nomads() -> Mesh {
    let mut s = Set::default();
    for (i, (x, z, yaw)) in [(-2.6f32, -1.4f32, 0.3f32), (2.6, -1.0, -0.4)].into_iter().enumerate() {
        let mut t = Set::default();
        let c = if i == 0 { 0x40352b } else { 0x57422f };
        // Low and wide, held up in the middle and pulled down at the edges.
        let ridge = [(-2.4f32, 0.5f32), (-0.9, 1.75), (0.9, 1.75), (2.4, 0.5)];
        for w in ridge.windows(2) {
            let ((a, ya), (b, yb)) = (w[0], w[1]);
            t.0.quad(v(a, ya * 0.62, 1.5), v(b, yb * 0.62, 1.5), v(b, yb, 0.0), v(a, ya, 0.0), c, 240, 0, 0, CLOTH);
            t.0.quad(v(a, ya, 0.0), v(b, yb, 0.0), v(b, yb * 0.35, -1.6), v(a, ya * 0.35, -1.6), c, 240, 0, 0, CLOTH);
        }
        for (px, _) in ridge {
            t.cube([px, 0.55, 1.5], [0.07, 1.1, 0.07], OAK, WOOD).bar(v(px, 0.7, 1.5), v(px * 1.15, 0.0, 2.7), 0.03, 0xb0a080);
        }
        t.cube([0.0, 0.03, 0.4], [3.6, 0.05, 1.9], 0x8a3b2c, CLOTH).cube([0.0, 0.035, 0.4], [2.9, 0.055, 1.3], 0xb58a4a, CLOTH).cube([-1.2, 0.2, -0.3], [0.7, 0.3, 0.5], 0x9c4836, CLOTH);
        s.put(t.take(), yaw, [x, 0.0, z]);
    }
    s.fire(0.0, 2.4).cube([1.3, 0.2, 2.9], [0.5, 0.4, 0.4], 0x8a7052, WOOD).post(-1.2, 3.1, 0.0, 0.5, 0.2, 0xa8643c, ADOBE).post(-1.6, 2.7, 0.0, 0.42, 0.17, 0xb87a4c, ADOBE);
    s.take()
}

fn bones() -> Mesh {
    let mut s = Set::default();
    let c = 0xddd3bc;
    for i in 0..9 {
        let z = 1.5 - i as f32 * 0.42;
        let r = 0.95 - (i as f32 - 3.0).abs() * 0.1;
        s.cube([0.0, 0.16, z], [0.24, 0.24, 0.32], c, PLAIN);
        for e in [-1.0f32, 1.0] {
            if dice(i, 71 + e as usize) < 0.16 {
                continue;
            }
            let at = |a: f32| v(e * a.sin() * r, 0.12 + (1.0 - a.cos()) * r * 0.95, z - a * 0.12);
            for k in 0..4 {
                s.bar(at(k as f32 * 0.5), at(k as f32 * 0.5 + 0.5), 0.09, c);
            }
        }
    }
    for i in 0..5 {
        s.cube([(i as f32 * 0.5).sin() * 0.2, 0.09, -2.4 - i as f32 * 0.36], [0.17, 0.16, 0.24], c, PLAIN);
    }
    s.turned([0.25, 0.3, 2.6], [0.55, 0.5, 1.0], 0.4, 0.15, c, PLAIN).turned([0.45, 0.2, 3.15], [0.36, 0.3, 0.5], 0.4, 0.2, 0xcabfa6, PLAIN);
    s.take()
}

fn solar() -> Mesh {
    let mut s = Set::default();
    for row in 0..4 {
        let z = row as f32 * 2.6 - 3.9;
        for i in 0..5 {
            let x = i as f32 * 2.05 - 4.1;
            s.0.cube(v(x, 0.95, z), v(1.96, 0.06, 1.7), 0.0, 0.5, 0x1c2c48, 40, 90, 0, STEEL);
            s.turned([x, 0.92, z], [2.02, 0.05, 1.76], 0.0, 0.5, 0xb8bcbe, STEEL).cube([x, 0.45, z], [0.09, 0.9, 0.09], 0x8f9496, STEEL);
        }
    }
    s.cube([5.8, 0.6, -3.6], [0.8, 1.2, 0.6], 0xcfd2d0, PLAIN).cube([5.8, 0.05, -3.6], [1.2, 0.12, 1.0], 0xa5a196, CONCRETE);
    s.take()
}

fn pipeline() -> Mesh {
    let mut s = Set::default();
    let pipe = |l: f32| { let mut m = Mesh::default(); m.cyl(0.0, 0.0, -l, l, 0.36, 0.36, 12, 0xa9a390, 150, 60, WORN); m.cyl(0.0, 0.0, -l, -l + 0.12, 0.46, 0.46, 12, 0x6a6a64, 150, 110, STEEL); m };
    for i in 0..5 {
        let z = i as f32 * 2.6 - 5.2;
        s.0.put(pipe(1.3), Quat::from_rotation_x(FRAC_PI_2), v(0.0, 0.95, z));
        s.cube([0.0, 0.3, z], [1.0, 0.6, 0.35], 0xa5a196, CONCRETE);
    }
    s.0.put({ let mut m = Mesh::default(); m.cyl(0.0, 0.0, -0.04, 0.04, 0.42, 0.42, 12, 0xa8362a, 150, 60, WORN); m }, Quat::IDENTITY, v(0.0, 1.95, 1.2));
    s.post(0.0, 1.2, 1.2, 0.72, 0.08, 0x8c9094, STEEL).cube([0.0, 1.28, 1.2], [0.7, 0.3, 0.6], 0x6a6a64, STEEL);
    s.take()
}

/* ---------- snow ---------- */

fn trapper() -> Mesh {
    let mut s = Set::default();
    for y in 0..7 {
        for e in [-1.0, 1.0] {
            s.cube([e * 1.55, 0.16 + y as f32 * 0.29, 0.0], [0.27, 0.27, 3.9], if y % 2 == 0 { 0x6d553d } else { 0x7a6148 }, WOOD);
            s.cube([0.0, 0.16 + y as f32 * 0.29, e * 1.75], [3.5, 0.27, 0.27], if y % 2 == 0 { 0x7a6148 } else { 0x6d553d }, WOOD);
        }
    }
    s.gable([0.0, 2.05, 0.0], 4.3, 4.7, 1.35, 0xe4e9ee, 0x7a6148, PLAIN).cube([0.0, 0.9, 1.92], [0.85, 1.75, 0.06], 0x4a3b2c, WOOD);
    s.0.cube(v(1.0, 1.2, 1.92), v(0.6, 0.55, 0.06), 0.0, 0.0, 0xffc070, 60, 0, 40, STEEL);
    s.cube([-1.0, 3.0, -0.9], [0.5, 1.5, 0.5], STONE, CONCRETE);
    // A sled, furs drying, wood for the winter.
    for x in [-0.35, 0.35] {
        s.cube([3.0 + x, 0.12, 1.6], [0.07, 0.1, 2.3], OAK, WOOD);
    }
    s.cube([3.0, 0.32, 1.5], [0.8, 0.08, 1.8], GREY, WOOD).cube([3.0, 0.5, 1.2], [0.7, 0.3, 0.8], 0x6a5a48, CLOTH);
    for k in 0..12 {
        s.0.put({ let mut m = Mesh::default(); m.cyl(0.0, 0.0, -0.45, 0.45, 0.13, 0.13, 6, 0x7d6448, 235, 0, WOOD); m }, Quat::from_rotation_z(FRAC_PI_2), v(-2.4, 0.14 + (k / 4) as f32 * 0.24, -1.3 + (k % 4) as f32 * 0.27));
    }
    s.take()
}

fn snow_fence() -> Mesh {
    let mut s = Set::default();
    for row in 0..2 {
        for i in 0..5 {
            let (x, z) = (i as f32 * 2.3 - 4.6, row as f32 * 4.2 - 2.1);
            for y in 0..4 {
                s.turned([x, 0.35 + y as f32 * 0.32, z - y as f32 * 0.09], [2.2, 0.17, 0.06], 0.0, -0.25, 0x8d7a60, WOOD);
            }
            s.bar(v(x, 0.0, z + 0.15), v(x, 1.6, z - 0.35), 0.1, OAK).bar(v(x, 0.0, z - 0.95), v(x, 1.4, z - 0.3), 0.08, OAK);
        }
        s.heap(-2.0, row as f32 * 4.2 - 0.6, 2.4, 0.55, 0xe6ebf0).heap(2.1, row as f32 * 4.2 - 0.7, 2.2, 0.45, 0xe6ebf0);
    }
    s.take()
}

/* ---------- the tropics ---------- */

fn racks() -> Mesh {
    let mut s = Set::default();
    for row in 0..3 {
        let z = row as f32 * 1.5 - 1.5;
        for x in [-2.1, 0.0, 2.1] {
            s.bar(v(x, 0.0, z - 0.45), v(x, 1.7, z), 0.08, 0x8a7350).bar(v(x, 0.0, z + 0.45), v(x, 1.7, z), 0.08, 0x8a7350);
        }
        s.cube([0.0, 1.62, z], [4.5, 0.06, 0.06], 0x8a7350, WOOD).cube([0.0, 1.05, z - 0.2], [4.5, 0.05, 0.05], 0x8a7350, WOOD);
        for i in 0..14 {
            s.cube([-2.0 + i as f32 * 0.31, 1.36, z], [0.13, 0.46, 0.05], if i % 3 == 0 { 0x9d8a70 } else { 0xb9ab92 }, PLAIN);
        }
    }
    s.post(2.9, 0.4, 0.0, 0.55, 0.32, 0xb68c58, CLOTH).post(2.9, -0.5, 0.0, 0.5, 0.3, 0xa87f4e, CLOTH);
    s.take()
}

fn hut() -> Mesh {
    let mut s = Set::default();
    let (thatch, dark) = (0xa58d5e, 0x8b744a);
    for (x, z) in [(-1.6, -1.6), (1.6, -1.6), (-1.6, 1.6), (1.6, 1.6)] {
        s.post(x, z, 0.0, 2.6, 0.1, 0x6e5a40, WOOD);
    }
    s.cube([0.0, 0.7, 0.0], [3.5, 0.12, 3.5], 0x8a7350, WOOD).cube([0.0, 1.45, -1.6], [3.3, 1.4, 0.07], 0x9b865c, CLOTH).cube([-1.6, 1.45, 0.0], [0.07, 1.4, 3.3], 0x9b865c, CLOTH).cube([1.6, 1.45, -0.7], [0.07, 1.4, 1.8], 0x93805a, CLOTH);
    s.0.cyl(0.0, 0.0, 2.2, 3.0, 3.0, 2.1, 12, thatch, 245, 0, CLOTH);
    s.0.cyl(0.0, 0.0, 2.95, 4.5, 2.15, 0.15, 12, dark, 245, 0, CLOTH);
    for i in 0..4 {
        s.cube([0.9, 0.14 + i as f32 * 0.17, 2.4 - i as f32 * 0.2], [0.9, 0.07, 0.16], 0x8a7350, WOOD);
    }
    s.turned([-3.4, 0.28, 1.0], [0.75, 0.35, 3.2], 0.25, 0.0, 0x6d573f, WOOD).turned([-3.4, 0.42, 1.0], [0.5, 0.1, 2.7], 0.25, 0.0, 0x3c3024, WOOD);
    s.take()
}

fn shrine() -> Mesh {
    let mut s = Set::default();
    for (i, w) in [3.4f32, 2.7, 2.0].into_iter().enumerate() {
        s.cube([0.0, 0.2 + i as f32 * 0.38, 0.0], [w, 0.4, w], if i == 1 { 0x857f70 } else { 0x958f7e }, CONCRETE);
    }
    for i in 0..5 {
        let k = 1.0 - i as f32 * 0.17;
        s.cube([0.0, 1.35 + i as f32 * 0.42, 0.0], [1.35 * k, 0.3, 1.35 * k], 0x8b8574, CONCRETE).cube([0.0, 1.54 + i as f32 * 0.42, 0.0], [1.6 * k, 0.1, 1.6 * k], 0x6d7258, CONCRETE);
    }
    s.cube([0.0, 1.45, 0.7], [0.45, 0.6, 0.1], 0x26231f, PLAIN);
    for x in [-1.9, 1.9] {
        s.cube([x, 0.45, 2.1], [0.5, 0.9, 0.5], 0x958f7e, CONCRETE).turned([x, 1.05, 2.1], [0.36, 0.4, 0.36], 0.8, 0.0, 0x7e7a6a, CONCRETE);
    }
    s.take()
}

/* ---------- works ---------- */

fn scrap() -> Mesh {
    let mut s = Set::default();
    for i in 0..16 {
        let c = [0x7a4236, 0x4a5e6c, 0x8f8a7c, 0x6b6a62, 0x9a6a3c, 0x3f5a4a][(dice(i, 81) * 6.0) as usize % 6];
        let (col, up) = (i % 6, i / 6);
        s.turned([(col % 3) as f32 * 2.0 - 2.0, 0.42 + up as f32 * 0.78, (col / 3) as f32 * 3.0 - 1.4], [1.65, 0.7, 2.6], (dice(i, 82) - 0.5) * 0.3, (dice(i, 83) - 0.5) * 0.08, c, WORN);
    }
    s.heap(4.0, 0.6, 1.5, 1.1, 0x6a5040);
    for i in 0..9 {
        let a = i as f32 * 0.7;
        s.bar(v(4.0, 0.7, 0.6), v(4.0 + a.cos() * 1.5, 0.3 + dice(i, 84) * 1.4, 0.6 + a.sin() * 1.5), 0.12, 0x7a5240);
    }
    s.take()
}

fn wagons() -> Mesh {
    let mut s = Set::default();
    s.0.cube(v(0.0, 0.05, 0.0), v(3.2, 0.14, 15.0), 0.0, 0.0, 0x6e675c, 245, 0, 0, PLAIN);
    for i in 0..22 {
        s.cube([0.0, 0.15, -7.2 + i as f32 * 0.68], [2.3, 0.12, 0.26], 0x4e4336, WOOD);
    }
    for x in [-0.72, 0.72] {
        s.cube([x, 0.27, 0.0], [0.09, 0.14, 15.0], 0x7d5a44, STEEL);
    }
    for (k, z) in [-3.7f32, 3.3].into_iter().enumerate() {
        let c = [0x74452f, 0x4d5f58][k];
        s.cube([0.0, 0.82, z], [2.0, 0.2, 6.0], 0x33302c, STEEL).cube([0.0, 1.95, z], [2.2, 2.1, 5.8], c, WORN);
        for i in 0..9 {
            for e in [-1.0, 1.0] {
                s.cube([e * 1.12, 1.95, z - 2.7 + i as f32 * 0.68], [0.06, 2.0, 0.1], c - 0x101010, WORN);
            }
        }
        // One door stands open.
        s.cube([1.14, 1.9, z + 0.2], [0.05, 1.7, 1.5], 0x1c1a18, PLAIN).cube([1.2, 1.9, z + 1.7], [0.08, 1.8, 1.5], c, WORN).cube([0.0, 3.05, z], [2.0, 0.14, 5.9], 0x5a5a54, TIN);
        for w in [-2.2, 2.2] {
            for e in [-0.72, 0.72] {
                s.0.put({ let mut m = Mesh::default(); m.cyl(0.0, 0.0, -0.06, 0.06, 0.4, 0.4, 12, 0x3a3632, 160, 120, STEEL); m }, Quat::from_rotation_z(FRAC_PI_2), v(e, 0.68, z + w));
            }
        }
    }
    s.take()
}

fn pipes() -> Mesh {
    let mut s = Set::default();
    for (row, n) in [(0, 5), (1, 4), (2, 3)] {
        for i in 0..n {
            let x = (i as f32 - (n - 1) as f32 / 2.0) * 0.98;
            let y = 0.5 + row as f32 * 0.85;
            for k in 0..12 {
                let at = |k: usize, r: f32, z: f32| { let a = k as f32 / 12.0 * TAU; v(x + a.cos() * r, y + a.sin() * r, z) };
                let c = if (i + row) % 3 == 0 { 0x9b9486 } else { 0xa9a294 };
                s.0.quad(at(k + 1, 0.48, -2.6), at(k, 0.48, -2.6), at(k, 0.48, 2.6), at(k + 1, 0.48, 2.6), c, 225, 0, 0, CONCRETE);
                s.0.quad(at(k, 0.36, -2.6), at(k + 1, 0.36, -2.6), at(k + 1, 0.36, 2.6), at(k, 0.36, 2.6), 0x3a3834, 240, 0, 0, PLAIN);
                s.0.quad(at(k, 0.36, 2.6), at(k + 1, 0.36, 2.6), at(k + 1, 0.48, 2.6), at(k, 0.48, 2.6), 0xb4ad9f, 225, 0, 0, CONCRETE);
                s.0.quad(at(k + 1, 0.36, -2.6), at(k, 0.36, -2.6), at(k, 0.48, -2.6), at(k + 1, 0.48, -2.6), 0xb4ad9f, 225, 0, 0, CONCRETE);
            }
        }
    }
    s.cube([-2.75, 0.15, 0.0], [0.3, 0.3, 4.0], OAK, WOOD).cube([2.75, 0.15, 0.0], [0.3, 0.3, 4.0], OAK, WOOD);
    s.take()
}

fn gravel() -> Mesh {
    let mut s = Set::default();
    s.heap(-2.6, -1.0, 2.2, 2.0, 0x8b8579).heap(0.2, 2.6, 1.7, 1.35, 0xa08a66).heap(2.9, 2.0, 1.3, 1.0, 0x6d6a66);
    // The belt that built the big one.
    s.bar(v(4.6, 0.6, -2.4), v(-1.9, 3.1, -1.2), 0.5, 0xb08a30).bar(v(1.2, 0.0, -2.6), v(1.0, 1.9, -1.75), 0.14, 0x55585a).bar(v(1.6, 0.0, -0.9), v(1.0, 1.9, -1.75), 0.14, 0x55585a);
    s.cube([4.9, 0.75, -2.45], [1.5, 0.9, 1.4], 0xb08a30, WORN).cube([4.9, 1.24, -2.45], [1.2, 0.1, 1.1], 0x5a564e, PLAIN);
    s.take()
}

fn substation() -> Mesh {
    let mut s = Set::default();
    s.cube([0.0, 0.05, 0.0], [7.0, 0.12, 6.0], 0x98948a, CONCRETE);
    for x in [-1.7, 1.7] {
        s.cube([x, 1.0, -0.8], [1.7, 1.7, 1.3], 0x6f7a78, WORN);
        for i in 0..7 {
            s.cube([x - 0.72 + i as f32 * 0.24, 0.95, 0.05], [0.07, 1.3, 0.4], 0x59625f, STEEL);
        }
        for i in 0..3 {
            for k in 0..3 {
                s.post(x - 0.5 + i as f32 * 0.5, -0.8, 1.85 + k as f32 * 0.2, 0.12, 0.13, 0x7c4a36, PLAIN);
            }
            s.post(x - 0.5 + i as f32 * 0.5, -0.8, 1.85, 0.75, 0.05, 0x7c4a36, PLAIN);
        }
    }
    for x in [-3.0, 3.0] {
        s.bar(v(x, 0.0, -2.4), v(x, 4.4, -2.4), 0.2, 0x8f9496);
    }
    s.bar(v(-3.2, 4.2, -2.4), v(3.2, 4.2, -2.4), 0.24, 0x8f9496);
    for i in 0..6 {
        let x = -2.5 + i as f32;
        s.cube([x, 3.8, -2.4], [0.1, 0.6, 0.1], 0x7c4a36, PLAIN).bar(v(x, 3.5, -2.4), v(if x < 0.0 { -1.7 } else { 1.7 } + (x % 1.7) * 0.3, 2.6, -0.8), 0.03, 0x2c2c2c);
    }
    for i in 0..15 {
        let t = i as f32 / 14.0 * 7.0 - 3.5;
        s.cube([t, 0.8, 3.0], [0.05, 1.5, 0.05], 0x9aa0a2, STEEL);
    }
    for y in [0.4, 1.5] {
        s.cube([0.0, y, 3.0], [7.0, 0.04, 0.04], 0x9aa0a2, STEEL).cube([-3.5, y, 0.0], [0.04, 0.04, 6.0], 0x9aa0a2, STEEL).cube([3.5, y, 0.0], [0.04, 0.04, 6.0], 0x9aa0a2, STEEL);
    }
    s.take()
}

fn plane() -> Mesh {
    let mut s = Set::default();
    // An old mail plane that came down here, one wing off.
    let skin = 0x9b9d98;
    let body = [(-4.2f32, 0.22f32, 0.75f32), (-2.6, 0.5, 0.75), (0.0, 0.78, 0.8), (1.9, 0.76, 0.75), (2.9, 0.5, 0.62), (3.3, 0.1, 0.55)];
    for w in body.windows(2) {
        let ((z0, r0, y0), (z1, r1, y1)) = (w[0], w[1]);
        for k in 0..12 {
            let at = |k: usize, r: f32, y: f32, z: f32| { let a = k as f32 / 12.0 * TAU; v(a.cos() * r, y + a.sin() * r, z) };
            s.0.quad(at(k + 1, r0, y0, z0), at(k, r0, y0, z0), at(k, r1, y1, z1), at(k + 1, r1, y1, z1), if (1..6).contains(&k) { skin } else { 0x7e817c }, 140, 90, 0, WORN);
        }
    }
    s.turned([3.0, 0.85, 0.6], [4.8, 0.16, 1.5], 0.08, 0.0, skin, WORN).turned([-3.4, 0.15, 2.4], [4.2, 0.14, 1.4], 0.9, 0.06, skin, WORN);
    s.cube([0.0, 1.0, -3.9], [3.0, 0.1, 0.8], skin, WORN).cube([0.0, 1.6, -4.0], [0.1, 1.5, 1.0], 0x8a3b30, WORN).cube([0.0, 1.45, 2.0], [0.8, 0.4, 0.7], 0x1e2a30, PLAIN);
    s.turned([1.9, 0.8, 1.6], [0.6, 0.55, 1.4], 0.08, 0.0, 0x6d706c, WORN).turned([-1.6, 0.3, 4.2], [0.6, 0.55, 1.3], 1.4, 0.2, 0x4c4a46, WORN);
    s.turned([1.9, 0.8, 2.4], [1.7, 0.12, 0.06], 0.0, 0.0, 0x33353a, STEEL);
    s.take()
}

fn pitch() -> Mesh {
    let mut s = Set::default();
    for e in [-1.0f32, 1.0] {
        let z = e * 7.4;
        for x in [-1.5, 1.5] {
            s.cube([x, 0.85, z], [0.09, 1.7, 0.09], 0xe8e6de, PLAIN).bar(v(x, 1.65, z), v(x, 0.0, z + e * 1.0), 0.05, 0xc8c6be);
        }
        s.cube([0.0, 1.7, z], [3.1, 0.09, 0.09], 0xe8e6de, PLAIN);
        for i in 0..7 {
            s.bar(v(-1.5 + i as f32 * 0.5, 1.65, z), v(-1.5 + i as f32 * 0.5, 0.0, z + e), 0.02, 0xc8c8c0);
        }
        // Worn patches before the goals show through the chalk.
        s.cube([0.0, 0.05, e * 7.4], [9.6, 0.03, 0.12], 0xdedcd0, PLAIN);
        s.cube([e * 4.8, 0.05, 0.0], [0.12, 0.03, 14.8], 0xdedcd0, PLAIN);
        s.cube([0.0, 0.05, e * 5.0], [5.2, 0.03, 0.1], 0xdedcd0, PLAIN);
        for x in [-2.6, 2.6] {
            s.cube([x, 0.05, e * 6.2], [0.1, 0.03, 2.4], 0xdedcd0, PLAIN);
        }
    }
    s.cube([0.0, 0.05, 0.0], [9.6, 0.03, 0.1], 0xdedcd0, PLAIN);
    for k in 0..18 {
        let a = k as f32 / 18.0 * TAU;
        s.turned([a.cos() * 1.6, 0.05, a.sin() * 1.6], [0.1, 0.03, 0.56], -a, 0.0, 0xdedcd0, PLAIN);
    }
    for i in 0..3 {
        s.cube([-6.0, 0.3 + i as f32 * 0.3, 0.0], [0.5 + (2 - i) as f32 * 0.4, 0.08, 4.4], GREY, WOOD);
    }
    s.take()
}

/// Everything there is: model, room it needs (radius), how much the ground may
/// rise and fall under it, and the climates it belongs to (temperate, steppe,
/// desert, winter, tropical, works).
const ALL: [(&str, fn() -> Mesh, f32, f32, &str); 28] = [
    ("sc:hives", hives, 3.0, 0.5, "ts"),
    ("sc:hay", hay_wagon, 3.2, 0.5, "ts"),
    ("sc:tractor", tractor, 3.4, 0.5, "ts"),
    ("sc:hide", hide, 2.0, 0.9, "tsw"),
    ("sc:camp", || camp([0x9a5a34, 0x4f6a72, 0x6b7048]), 5.2, 0.6, "tsp"),
    ("sc:snowcamp", || camp([0xb4532e, 0xc28a2c, 0x5a7086]), 5.2, 0.6, "w"),
    ("sc:sawmill", sawmill, 6.0, 0.6, "tw"),
    ("sc:garden", garden, 4.6, 0.5, "t"),
    ("sc:laundry", laundry, 3.2, 0.5, "tsdp"),
    ("sc:greenhouse", greenhouse, 6.0, 0.5, "ts"),
    ("sc:chapel", chapel, 6.0, 0.8, "tw"),
    ("sc:graves", graves, 5.4, 0.7, "tsw"),
    ("sc:well", || well(0x9a9486, 0x6e4a3a), 2.6, 0.5, "tsw"),
    ("sc:drywell", || well(0xb8a27c, 0x8a744f), 2.6, 0.5, "dp"),
    ("sc:stones", stones, 5.2, 1.0, "tsw"),
    ("sc:columns", columns, 5.8, 0.6, "d"),
    ("sc:nomads", nomads, 5.6, 0.6, "ds"),
    ("sc:bones", bones, 4.0, 0.8, "d"),
    ("sc:solar", solar, 7.0, 0.6, "dsx"),
    ("sc:pipeline", pipeline, 6.4, 0.6, "dwx"),
    ("sc:trapper", trapper, 4.6, 0.6, "w"),
    ("sc:snowfence", snow_fence, 6.0, 1.0, "w"),
    ("sc:racks", racks, 3.8, 0.6, "p"),
    ("sc:hut", hut, 4.6, 0.7, "p"),
    ("sc:shrine", shrine, 3.2, 0.6, "p"),
    ("sc:pitch", pitch, 9.0, 0.5, "tsp"),
    ("sc:plane", plane, 6.0, 0.9, "tsdwp"),
    ("sc:wagons", wagons, 8.2, 0.5, "tswx"),
];
/// Only in a works, or by a big town.
const WORKS: [(&str, fn() -> Mesh, f32, f32); 4] = [("sc:scrap", scrap, 5.0, 0.6), ("sc:pipes", pipes, 3.8, 0.5), ("sc:gravel", gravel, 5.6, 0.7), ("sc:substation", substation, 5.0, 0.4)];

/// How far apart they are, metres.
const GAP: f32 = 21.0;

#[derive(Clone, Copy)]
pub struct Place {
    pub id: &'static str,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
}

/// Where they stand on this map. `free` says whether there is room, and takes it.
pub fn places(w: &World, roads: &[Road], works: &dyn Fn(f32, f32) -> bool, free: &mut dyn FnMut(f32, f32, f32) -> bool) -> Vec<Place> {
    let biome = w.info["biome"].as_str().unwrap_or("temperate");
    let home = match biome {
        "desert" => 'd',
        "steppe" => 's',
        "winter" | "arctic" => 'w',
        "tropical" => 'p',
        _ => 't',
    };
    let salt = w.info["id"].as_str().unwrap_or("").bytes().fold(3u32, |a, b| a.wrapping_mul(31).wrapping_add(u32::from(b))) % 7919;
    // Level, dry, off the road, and nothing else there.
    let mut fits = |x: f32, z: f32, room: f32, rough: f32| {
        let level = (0..8).map(|k| k as f32 * PI / 4.0).map(|a| w.height(x + a.cos() * room * 0.8, z + a.sin() * room * 0.8) - w.height(x, z));
        let (lo, hi) = level.fold((0.0f32, 0.0f32), |b, d| (b.0.min(d), b.1.max(d)));
        hi - lo <= rough && w.above(x, z) >= 0.8 && !roads.iter().any(|q| q.edge(x, z) > -room - 1.0) && !crate::dressing::paved(w, x, z) && free(x, z, room)
    };
    let mut out = crate::sights::places(w, home, salt, &mut |x, z, room, rough| !works(x, z) && fits(x, z, room, rough));
    let mut used = std::collections::HashMap::<&str, u32>::new();
    let n = (w.half / GAP * 2.0) as i32;
    for iz in 0..n {
        for ix in 0..n {
            let r = |k: u32| hash((ix + 57 * iz) as f32, k as f32, salt + 1701);
            // Five tries in each square before it stays empty.
            for t in 0..5 {
                let (x, z) = ((ix as f32 + 0.15 + 0.7 * r(t * 9)) * GAP - w.half, (iz as f32 + 0.15 + 0.7 * r(t * 9 + 1)) * GAP - w.half);
                let pit = works(x, z);
                let list: Vec<(&'static str, f32, f32)> = ALL
                    .iter()
                    .filter(|s| s.4.contains(if pit { 'x' } else { home }))
                    .map(|s| (s.0, s.2, s.3))
                    .chain(WORKS.iter().filter(|_| pit).map(|s| (s.0, s.2, s.3)))
                    .collect();
                // The one seen least so far, and none twice within sight.
                let pick = list
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| out.iter().all(|o| o.id != s.0 || (o.x - x).hypot(o.z - z) > GAP * 3.4))
                    .min_by(|a, b| (used.get(a.1 .0).copied().unwrap_or(0) as f32 + 1.6 * r(20 + a.0 as u32 + t * 31)).total_cmp(&(used.get(b.1 .0).copied().unwrap_or(0) as f32 + 1.6 * r(20 + b.0 as u32 + t * 31))));
                let Some((_, &(id, room, rough))) = pick else { continue };
                // The big ones keep a little room about them.
                if out.iter().any(|o| o.id.starts_with("sg:") && (o.x - x).hypot(o.z - z) < 12.0 + room) || !fits(x, z, room, rough) {
                    continue;
                }
                *used.entry(id).or_default() += 1;
                out.push(Place { id, x, z, yaw: r(t * 9 + 2) * TAU });
                break;
            }
        }
    }
    if std::env::var_os("FL_COUNT").is_some() {
        for p in &out {
            eprintln!("FL_COUNT scene {} {:.0},{:.0}", p.id, p.x, p.z);
        }
    }
    *FOUND.lock().unwrap_or_else(|e| e.into_inner()) = (w.info["id"].as_str().unwrap_or("").to_owned(), out.clone());
    out
}

/// Where they stand on the map laid out last, for those who live there (`folk.rs`).
pub static FOUND: std::sync::Mutex<(String, Vec<Place>)> = std::sync::Mutex::new((String::new(), Vec::new()));

pub fn props(w: &World, list: &[Place]) -> Vec<Prop> {
    list.iter().map(|p| Prop { id: p.id.into(), at: v(p.x, w.height(p.x, p.z) - 0.04, p.z), scale: Vec3::ONE, yaw: p.yaw, tint: [1.0, 1.0, 1.0, 3.0], dust: [0.0; 4] }).collect()
}

pub fn add_models(out: &mut Models) {
    for (id, make, ..) in ALL {
        make().into_model(out, id);
    }
    for (id, make, ..) in WORKS {
        make().into_model(out, id);
    }
}
