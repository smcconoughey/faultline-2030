//! Boulders: what broke off a cliff, still in the beds it was laid down in,
//! split along a dozen planes, with a few smaller pieces about it. Drawn
//! instead of the plain stones wherever one is bigger than a pebble. Colour and
//! grain are those of the map's cliffs (`STONE` in shader.wgsl).
use crate::assets3d::Models;
use crate::dressing::{hash, vnoise};
use crate::props::Mesh;
use glam::{Quat, Vec3};

pub const KINDS: usize = 5;
pub const STONE: u8 = 24;

/// A plane: which way it faces, how far from the middle.
type Cut = (Vec3, f32);

pub fn id(x: f32, z: f32) -> &'static str {
    ["rock:big0", "rock:big1", "rock:big2", "rock:big3", "rock:big4"][(hash(x, z, 1401) * KINDS as f32) as usize % KINDS]
}

/// A sphere of 20 n^2 triangles: directions and corners.
pub fn ball(n: usize) -> (Vec<Vec3>, Vec<[usize; 3]>) {
    let t = 1.618_034;
    let v = [[-1.0, t, 0.0], [1.0, t, 0.0], [-1.0, -t, 0.0], [1.0, -t, 0.0], [0.0, -1.0, t], [0.0, 1.0, t], [0.0, -1.0, -t], [0.0, 1.0, -t], [t, 0.0, -1.0], [t, 0.0, 1.0], [-t, 0.0, -1.0], [-t, 0.0, 1.0]].map(Vec3::from_array);
    let f = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]];
    let (mut dirs, mut tris) = (Vec::<Vec3>::new(), Vec::new());
    for [a, b, c] in f {
        let mut at = |i: usize, j: usize| {
            let p = (v[a] * (n - i - j) as f32 + v[b] * i as f32 + v[c] * j as f32).normalize();
            dirs.iter().position(|q| q.distance_squared(p) < 1e-6).unwrap_or_else(|| {
                dirs.push(p);
                dirs.len() - 1
            })
        };
        for i in 0..n {
            for j in 0..n - i {
                tris.push([at(i, j), at(i + 1, j), at(i, j + 1)]);
                if i + j + 1 < n {
                    tris.push([at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]);
                }
            }
        }
    }
    (dirs, tris)
}

/// The solid between some planes, its edges worn: each face is flat and turns
/// into the next over the last `worn` metres. `tone`: its colour at a point,
/// facing that way, on an edge (1) or not.
pub fn block(m: &mut Mesh, cuts: &[Cut], worn: f32, rough: u8, turn: Quat, at: Vec3, tone: impl Fn(Vec3, Vec3, f32) -> u32) {
    for (k, &(n, h)) in cuts.iter().enumerate() {
        // A broad square, cut down by all the others; each side remembers by which.
        let (u, v) = n.any_orthonormal_pair();
        let mut poly: Vec<(Vec3, usize)> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| (n * h + (u * a + v * b) * 20.0, k)).to_vec();
        for (o, &(c, d)) in cuts.iter().enumerate().filter(|(o, _)| *o != k) {
            let mut out = Vec::new();
            for i in 0..poly.len() {
                let ((p, side), (q, _)) = (poly[i], poly[(i + 1) % poly.len()]);
                let (a, b) = (p.dot(c) - d, q.dot(c) - d);
                if a <= 0.0 {
                    out.push((p, side));
                }
                if (a <= 0.0) != (b <= 0.0) {
                    out.push((p + (q - p) * (a / (a - b)), if a <= 0.0 { o } else { side }));
                }
            }
            poly = out;
        }
        if poly.len() < 3 {
            continue;
        }
        let mid = poly.iter().map(|p| p.0).sum::<Vec3>() / poly.len() as f32;
        let len = poly.len();
        let (mut verts, mut tris) = (Vec::new(), Vec::new());
        for i in 0..len {
            let (p, side) = poly[i];
            let before = poly[(i + len - 1) % len].1;
            let edge = (n * 1.15 + cuts[side].0 + cuts[before].0).normalize_or(n);
            let far = p.distance(mid).max(1e-3);
            verts.push((p * (1.0 - 0.22 * worn / p.length().max(worn)), edge, 1.0));
            verts.push((p + (mid - p) * (worn / far).min(0.42), n, 0.0));
        }
        for i in 0..len {
            let (a, b) = (i * 2, (i + 1) % len * 2);
            tris.extend([[a, b, b + 1], [a, b + 1, a + 1]]);
            if i > 0 && i + 1 < len {
                tris.push([1, a + 1, b + 1]);
            }
        }
        let done: Vec<(Vec3, Vec3, u32)> = verts.iter().map(|&(p, q, e)| (turn * p + at, turn * q, tone(p, turn * n, e))).collect();
        m.shell(&done, &tris, rough, STONE);
    }
}

fn stone(m: &mut Mesh, seed: u32, beds: usize, at: Vec3, size: Vec3, turn: Quat) {
    let r = |k: u32| hash(seed as f32 * 1.7, k as f32 * 2.3, 1410);
    // The planes it broke along, spread evenly round it and then shaken.
    let sides = 9u32;
    let cuts: Vec<Cut> = (0..sides).map(|k| {
        let y = (r(k) - 0.45) * 0.62;
        let (s, c) = ((k as f32 + (r(k + 40) - 0.5) * 0.8) / sides as f32 * std::f32::consts::TAU).sin_cos();
        (Vec3::new(c, y, s) / size, 0.76 + 0.3 * r(k + 80))
    }).map(|(n, h)| (n.normalize(), h / n.length())).collect();
    // Where one bed ends and the next begins, each broken back by its own amount.
    let mut lines = vec![-size.y];
    for k in 1..beds {
        lines.push(size.y * (-1.0 + 2.0 * (k as f32 + (r(k as u32 + 120) - 0.5) * 0.5) / beds as f32));
    }
    lines.push(size.y);
    for b in 0..beds {
        let k = b as u32 * 13;
        let lean = |j: u32| Vec3::new((r(k + j) - 0.5) * 0.12, 1.0, (r(k + j + 1) - 0.5) * 0.12).normalize();
        let back = 1.0 - 0.14 * r(k + 130) - 0.05 * b as f32;
        let mut all: Vec<Cut> = cuts.iter().enumerate().map(|(i, &(n, h))| (n, h * (back - 0.14 * r(k + 140 + i as u32)))).collect();
        all.push((lean(150), lines[b + 1]));
        all.push((-lean(152), -lines[b] + 0.02));
        // A corner off the top.
        if b + 1 == beds {
            let (s, c) = (r(170) * 6.28).sin_cos();
            all.push((Vec3::new(c * 0.8, 0.75, s * 0.8).normalize(), size.y * 0.8));
        }
        let pale = 0.9 + 0.2 * r(k + 160);
        let top = lines[b + 1];
        block(m, &all, 0.09 * size.y, 235, turn, at, |p, n, edge| {
            // Dark under the bed above and in the ground, pale along its worn edges.
            let under = if b + 1 < beds { 1.0 - 0.45 * (1.0 - ((top - p.y) / (0.35 * size.y)).clamp(0.0, 1.0)) * (1.0 - n.y.max(0.0)) } else { 1.0 };
            let low = (((turn * p).y + at.y) / size.y).clamp(0.0, 1.0);
            let k = pale * under * (0.72 + 0.28 * low.sqrt()) * (1.0 + 0.16 * edge);
            let c = (k * 218.0).clamp(20.0, 250.0) as u32;
            c << 16 | (c * 98 / 100) << 8 | c * 95 / 100
        });
    }
}

fn heap(v: u32) -> Mesh {
    let mut m = Mesh::default();
    let r = |k: u32| hash(v as f32 * 3.1, k as f32, 1430);
    let (tall, beds) = [(0.86, 3), (0.62, 2), (1.05, 3), (0.74, 2), (0.55, 2)][v as usize % KINDS];
    let turn = |k: u32| Quat::from_rotation_y(r(k) * 6.28) * Quat::from_rotation_x((r(k + 1) - 0.5) * 0.7);
    stone(&mut m, v * 7 + 1, beds, Vec3::new(0.0, tall * 0.62, 0.0), Vec3::new(1.3 + r(0) * 0.25, tall, 1.0 + r(1) * 0.2), turn(2));
    for k in 0..[3, 4, 2, 3, 4][v as usize % KINDS] {
        let (s, c) = (r(10 + k) * 1.4 + k as f32 * 1.9).sin_cos();
        let (out, d) = (1.2 + r(20 + k) * 0.5, 0.14 + r(30 + k) * r(31 + k) * 0.36);
        stone(&mut m, v * 7 + 2 + k, 1, Vec3::new(c * out * 1.2, d * 0.5, s * out), Vec3::new(d * 1.3, d, d), turn(40 + k * 2));
    }
    m
}

pub fn add_models(out: &mut Models) {
    for v in 0..KINDS as u32 {
        heap(v).into_model(out, &format!("rock:big{v}"));
    }
}
