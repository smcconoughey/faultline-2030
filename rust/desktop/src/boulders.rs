//! Boulders: a lump split along a dozen planes, its edges worn round, with a
//! few broken off pieces about it. Drawn instead of the plain stones wherever
//! one is bigger than a pebble.
use crate::assets3d::Models;
use crate::dressing::{hash, vnoise};
use crate::props::Mesh;
use glam::{Quat, Vec3};

pub const KINDS: usize = 5;
/// Drawn with the grain of the concrete photo.
const GRAIN: u8 = 5;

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

fn stone(m: &mut Mesh, seed: u32, n: usize, at: Vec3, size: Vec3, turn: Quat) {
    let r = |k: u32| hash(seed as f32 * 1.7, k as f32 * 2.3, 1410);
    // The planes it broke along, spread evenly and then shaken.
    let count = 11u32;
    let cuts: Vec<(Vec3, f32)> = (0..count).map(|k| {
        let y = 1.0 - 2.0 * (k as f32 + 0.5) / count as f32 + (r(k) - 0.5) * 0.3;
        let (s, c) = (k as f32 * 2.4 + r(k + 40) * 1.1).sin_cos();
        let h = (1.0 - y * y).max(0.0).sqrt();
        (Vec3::new(c * h, y, s * h).normalize(), 0.66 + 0.32 * r(k + 80))
    }).collect();
    let (dirs, tris) = ball(n);
    let wear = 26;
    let verts: Vec<(Vec3, Vec3, u32)> = dirs.iter().map(|&d| {
        let w: Vec<f32> = cuts.iter().map(|(c, h)| (d.dot(*c) / h).max(0.0).powi(wear)).collect();
        let sum: f32 = w.iter().sum::<f32>().max(1e-6);
        // Laid down in beds: some stand out a little.
        let bed = vnoise(d.y * 5.0 + seed as f32, d.x * 0.6, 1420) - 0.5;
        let rough = vnoise(d.x * 3.1 + d.y * 2.0 + seed as f32, d.z * 3.1 - d.y * 1.4, 1421) - 0.5;
        let p = d * sum.powf(-1.0 / wear as f32) * (1.0 + bed * 0.13 + rough * 0.1);
        let n: Vec3 = w.iter().zip(&cuts).map(|(w, (c, h))| *c * (*w / h)).sum::<Vec3>().normalize_or(d);
        let n = (n + d * 0.06 + Vec3::Y * bed * 0.5 + (Vec3::new(vnoise(d.z * 7.0, d.y * 7.0, seed), 0.5, vnoise(d.x * 7.0, d.y * 7.0, seed + 9)) - 0.5) * 0.35).normalize();
        let edge = 1.0 - w.iter().fold(0.0f32, |a, b| a.max(*b)) / sum;
        let q = turn * (p * size);
        // Dark where it sits in the ground, pale along its worn edges.
        let low = ((q.y + at.y) / (size.y * 1.3)).clamp(0.0, 1.0);
        let k = (0.45 + 0.4 * low.sqrt()) * (0.9 + 0.55 * edge) * (0.92 + 0.3 * (vnoise(d.x * 4.0 + 3.0, d.z * 4.0 + d.y * 3.0, 1422) - 0.3));
        let c = (k * 215.0).clamp(20.0, 250.0) as u32;
        (q + at, turn * (n / size).normalize(), c << 16 | (c * 98 / 100) << 8 | c * 94 / 100)
    }).collect();
    m.shell(&verts, &tris, 235, GRAIN);
}

fn heap(v: u32) -> Mesh {
    let mut m = Mesh::default();
    let r = |k: u32| hash(v as f32 * 3.1, k as f32, 1430);
    let tall = [0.86, 0.62, 1.05, 0.74, 0.55][v as usize % KINDS];
    let turn = |k: u32| Quat::from_rotation_y(r(k) * 6.28) * Quat::from_rotation_x((r(k + 1) - 0.5) * 0.7);
    stone(&mut m, v * 7 + 1, 6, Vec3::new(0.0, tall * 0.55, 0.0), Vec3::new(1.22 + r(0) * 0.25, tall, 0.95 + r(1) * 0.2), turn(2));
    for k in 0..[2, 3, 1, 2, 3][v as usize % KINDS] {
        let (s, c) = (r(10 + k) * 2.2 + k as f32 * 2.3).sin_cos();
        let (out, d) = (1.05 + r(20 + k) * 0.5, 0.26 + r(30 + k) * 0.26);
        stone(&mut m, v * 7 + 2 + k, 3, Vec3::new(c * out * 1.15, d * 0.5, s * out), Vec3::new(d * 1.2, d, d * 0.95), turn(40 + k * 2));
    }
    m
}

pub fn add_models(out: &mut Models) {
    for v in 0..KINDS as u32 {
        heap(v).into_model(out, &format!("rock:big{v}"));
    }
}
