//! Turning rotors and propellers. An eye or a film camera sees no blades on
//! one at speed, only a soft disc: so the blades of a part that is turning
//! fast are left off, its hub and mast stay, and the disc is drawn with the
//! effects. Standing or slow, it is the model as made.
use crate::assets3d::Models;
use crate::fx::Sprite;
use crate::view3d::Draw;
use glam::{Mat4, Vec3};
use std::f32::consts::TAU;

/// How fast the streaks behind the blades go round, radians a second. As in a
/// film they lag far behind the blades; any faster and they smear away.
const FANS: f32 = 5.0;

/// What a rotor or propeller part looks like when it turns.
pub struct Rotor {
    /// Entry in `Models::flat` with only what sits close round the shaft.
    hub: u32,
    /// The entry after it: a single blade, pointing `along`.
    blade: u32,
    along: Vec3,
    axis: Vec3,
    /// 1 or -1: which way round it goes.
    way: f32,
    /// How far along the shaft the blades are.
    at: f32,
    radius: f32,
    /// 0 when they cannot be told apart.
    blades: u32,
    /// Width of a blade as a share of the radius.
    chord: f32,
    col: [u8; 3],
    tip: [u8; 3],
    painted: bool,
    /// Of a heavy transport: the sweep itself is seen, not only a shimmer.
    wide: bool,
}

impl Rotor {
    /// The same with its parts further along in the list.
    pub fn after(self, p: u32) -> Self {
        Self { hub: self.hub + p, blade: self.blade + p, ..self }
    }
}

/// Axis and speed (a whole number of radians a second, so that angles can
/// wrap) of a part with this name.
pub fn speed(name: &str) -> Option<(Vec3, f32)> {
    Some(match name {
        "rotor" => (Vec3::Y, 31.0),
        "rotor2" => (Vec3::Y, -31.0),
        "tailrotor" => (Vec3::X, 40.0),
        "prop" | "prop2" | "prop3" | "prop4" => (Vec3::Z, -42.0),
        "revprop" | "revprop2" => (Vec3::Z, 42.0),
        // Small drones: neighbours turn against each other.
        _ => match name.strip_prefix("rot")?.bytes().next()? {
            n @ b'0'..=b'9' => (Vec3::Y, if n % 2 == 0 { -60.0 } else { 60.0 }),
            _ => return None,
        },
    })
}

/// How such a part lies after turning for `turned` seconds at full speed.
pub fn turn(name: &str, turned: f32) -> Option<Mat4> {
    speed(name).map(|(axis, w)| Mat4::from_axis_angle(axis, (turned * w) % TAU))
}

/// How a rotor runs up or down: 0 standing, 1 at speed.
#[derive(Clone, Copy)]
pub struct Spin {
    pub k: f32,
    /// Seconds turned, wrapped where every speed comes round.
    pub turned: f32,
}

impl Spin {
    /// `from`: where it starts, so that no two stand alike.
    pub fn new(on: bool, from: f32) -> Self {
        Self { k: f32::from(u8::from(on)), turned: from.rem_euclid(TAU) }
    }
    pub fn run(&mut self, on: bool, dt: f32) {
        self.k = (self.k + if on { dt * 0.7 } else { -dt * 0.4 }).clamp(0.0, 1.0);
        self.turned = (self.turned + dt * self.k * self.k.sqrt()) % TAU;
    }
}

/// Take the measure of every rotor in the models and split off its hub.
pub fn split(m: &mut Models) {
    let parts: Vec<(u32, (Vec3, f32), bool)> = m
        .list
        .iter()
        .flat_map(|q| {
            let wide = !q.meta["hook"].is_null();
            q.parts.iter().enumerate().filter_map(move |(i, p)| Some((q.first + i as u32, speed(&p.name)?, wide)))
        })
        .collect();
    for (part, (axis, w), wide) in parts {
        let (first, count, base) = m.mesh(part, 0);
        let at = |i: u32| Vec3::from(m.vertices[(base + i as i32) as usize].pos);
        let out = |p: Vec3| (p - axis * p.dot(axis)).length();
        let tris = |(first, count): (u32, u32)| m.indices[first as usize..(first + count) as usize].chunks_exact(3);
        let radius = tris((first, count)).flatten().map(|&i| out(at(i))).fold(0.0, f32::max);
        let cut = radius * 0.14;
        let near = |t: &&[u32]| t.iter().all(|&i| out(at(i)) <= cut);
        // Blade area by angle: the lowest harmonic that stands out counts them.
        let (ex, ey) = (axis.any_orthonormal_vector(), axis.cross(axis.any_orthonormal_vector()));
        let (mut area, mut inner, mut level, mut wave) = (0.0f32, 0.0f32, 0.0f32, [(0.0f32, 0.0f32); 13]);
        let (mut mid, mut tip) = ([0.0f32; 4], [0.0f32; 4]);
        for t in tris((first, count)).filter(|t| !near(t)) {
            let [a, b, c] = [at(t[0]), at(t[1]), at(t[2])];
            let flat = (b - a).cross(c - a).dot(axis).abs() * 0.25;
            for (u, v) in [(0.1, 0.1), (0.8, 0.1), (0.1, 0.8), (0.33, 0.33), (0.45, 0.1), (0.1, 0.45), (0.45, 0.45)] {
                let p = a + (b - a) * u + (c - a) * v;
                let (r, w) = (out(p) / radius, flat / 7.0);
                area += w;
                if (0.3..0.95).contains(&r) {
                    inner += w;
                    level += p.dot(axis) * w;
                    let ang = p.dot(ey).atan2(p.dot(ex));
                    for (n, h) in wave.iter_mut().enumerate() {
                        let (s, c) = (ang * n as f32).sin_cos();
                        *h = (h.0 + c * w, h.1 + s * w);
                    }
                }
            }
            for &i in t {
                let (r, c) = (out(at(i)) / radius, m.vertices[(base + i as i32) as usize].col);
                let sum = if r > 0.95 { &mut tip } else if r > 0.35 && r < 0.85 { &mut mid } else { continue };
                for k in 0..3 {
                    sum[k] += f32::from(c[k]);
                }
                sum[3] += 1.0;
            }
        }
        if area <= 0.0 || inner <= 0.0 {
            continue;
        }
        let blades = (2..13).find(|&n| wave[n].0.hypot(wave[n].1) > inner * 0.5).unwrap_or(0) as u32;
        let mean = |s: [f32; 4]| [0, 1, 2].map(|k| (s[k] / s[3].max(1.0)) as u8);
        let (tip, mid) = (mean(tip), if mid[3] > 0.0 { mean(mid) } else { mean(tip) });
        let painted = (0..3).any(|k| tip[k].abs_diff(mid[k]) > 24);
        let levels = [(first, count), m.lods[part as usize][0], m.lods[part as usize][1]];
        let kept: Vec<Vec<u32>> = levels.iter().map(|&l| tris(l).filter(near).flatten().copied().collect()).collect();
        let first_at = wave[blades as usize].1.atan2(wave[blades as usize].0) / blades.max(1) as f32;
        let along = ex * first_at.cos() + ey * first_at.sin();
        let one = |t: &&[u32]| {
            let p = t.iter().map(|&i| at(i)).sum::<Vec3>();
            blades > 0 && !near(t) && (p - axis * p.dot(axis)).angle_between(along) <= std::f32::consts::PI / blades as f32
        };
        let single: Vec<Vec<u32>> = levels.iter().map(|&l| tris(l).filter(one).flatten().copied().collect()).collect();
        let rotor = Rotor { hub: m.flat.len() as u32, blade: m.flat.len() as u32 + 1, along, axis, way: w.signum(), at: level / inner, radius, blades, chord: inner / (0.65 * radius * radius * blades.max(1) as f32), col: mid, tip, painted, wide: wide && axis == Vec3::Y };
        for kept in [kept, single] {
            let mut runs = [(0, 0); 3];
            for (run, k) in runs.iter_mut().zip(kept) {
                *run = (m.indices.len() as u32, k.len() as u32);
                m.indices.extend(k);
            }
            m.flat.push((runs[0].0, runs[0].1, base));
            m.lods.push([runs[1], runs[2]]);
            m.errs.push(m.errs[part as usize]);
        }
        m.rotors.insert(part, rotor);
    }
}

/// Swap the blades of the rotors among `draws` for discs, as far as they are
/// up to speed. `open` is for what shows over ground out of sight too.
pub fn blur(m: &Models, draws: &mut [Draw], spin: Spin, open: bool, out: &mut Vec<Sprite>) {
    let k = ((spin.k - 0.3) / 0.35).clamp(0.0, 1.0);
    if k <= 0.0 {
        return;
    }
    for (i, d) in draws.iter_mut().enumerate() {
        let Some(r) = m.rotors.get(&d.part) else { continue };
        let q = d.inst.m;
        let col = |c: usize| Vec3::new(q[c][0], q[c][1], q[c][2]);
        // A part turned about its own axis leaves that axis where it was.
        let axis = col(0) * r.axis.x + col(1) * r.axis.y + col(2) * r.axis.z;
        let scale = axis.length();
        if scale < 1e-4 {
            continue;
        }
        let (p, n) = (col(3) + axis * r.at, axis / scale);
        let radius = r.radius * scale;
        if spin.k > 0.55 {
            d.part = r.hub;
        }
        let five = |c: [u8; 3]| c.iter().fold(0u32, |s, v| s << 5 | u32::from(v >> 3));
        // The main rotor of a manned helicopter.
        let main = r.axis == Vec3::Y && r.radius > 1.8 && r.blades > 0;
        let code = u32::from(main) << 21 | u32::from(r.wide) << 20 | (if r.painted { five(r.tip) + 1 } else { 0 }) << 4 | r.blades;
        let c = r.col.map(|v| f32::from(v) / 255.0);
        let seed = (i as f32 * 0.37).fract() * 0.99 + f32::from(u8::from(open));
        out.push(Sprite { pos: [p.x, p.y, p.z, radius], col: [c[0], c[1], c[2], k], axis: [n.x, n.y, n.z, 21.0], side: [(spin.turned * FANS) % TAU, code as f32, r.chord * r.way, seed] });
    }
}

/// Break the rotors among a wreck's `draws` (those after `from`): stumps of all
/// lengths, some of them bent down, and three pieces thrown clear. `age` is
/// counted from the crash; no pieces are left on water (`ground` is `None`).
pub fn shatter(m: &Models, draws: &mut Vec<Draw>, from: usize, seed: f32, age: f32, sunk: f32, ground: Option<impl Fn(f32, f32) -> f32>) {
    for i in from..draws.len() {
        let Some(r) = m.rotors.get(&draws[i].part) else { continue };
        // Too thin to glow for long.
        draws[i].inst.dust[3] = draws[i].inst.dust[3].max(1.08);
        if r.axis != Vec3::Y || r.blades == 0 || r.radius < 1.2 {
            continue;
        }
        draws[i].part = r.hub;
        let inst = draws[i].inst;
        let mut lies = Mat4::from_cols_array_2d(&inst.m);
        lies.x_axis.w = 0.0;
        let mut put = |at: Mat4, moving: f32| {
            let mut d = Draw { part: r.blade, inst };
            d.inst.m = at.to_cols_array_2d();
            d.inst.m[0][3] = moving;
            draws.push(d);
        };
        let any = |k: u32, n: f32| (seed * 31.7 + i as f32 * 0.37 + (k + 1) as f32 * n).fract();
        let side = Vec3::Y.cross(r.along);
        // As long as this share of the whole blade, and as wide as ever.
        let cut = |l: f32| {
            let b = Mat4::from_cols(r.along.extend(0.0), Vec3::Y.extend(0.0), side.extend(0.0), glam::Vec4::W);
            b * Mat4::from_scale(Vec3::new(l, 1.0, 1.0)) * b.transpose()
        };
        let mast = Vec3::Y * r.at;
        for k in 0..r.blades {
            let (long, droop) = if k % 3 == 1 { (0.42 + 0.22 * any(k, 0.618), 0.2 + 0.25 * any(k, 0.414)) } else { (0.14 + 0.2 * any(k, 0.618), 0.02 + 0.2 * any(k, 0.414)) };
            let turned = Mat4::from_rotation_y((k as f32 + 0.3 * (any(k, 0.732) - 0.5)) * TAU / r.blades as f32);
            put(lies * turned * Mat4::from_translation(mast) * Mat4::from_axis_angle(side, droop) * cut(long) * Mat4::from_translation(-mast), inst.m[0][3]);
        }
        let Some(ground) = &ground else { continue };
        let (hub, scale) = (lies.transform_point3(mast), lies.y_axis.truncate().length());
        for k in 0..r.blades.min(3) {
            let way = (seed + k as f32 * 0.37 + 0.1 * any(k, 0.291)) * TAU;
            let far = r.radius * scale * (0.75 + 0.55 * any(k, 0.553));
            let (x, z) = (hub.x + way.sin() * far, hub.z + way.cos() * far);
            let floor = ground(x, z) + 0.08;
            // Thrown up, turning over, and flat on the ground when it is down.
            let (up, g) = (5.0 + 4.0 * any(k, 0.877), 15.0);
            let secs = (up + (up * up + 2.0 * g * (hub.y - floor).max(0.0)).sqrt()) / g;
            let t = (age / secs).clamp(0.0, 1.0);
            let y = if t < 1.0 { hub.y + up * age - 0.5 * g * age * age } else { floor };
            let p = Vec3::new(hub.x + (x - hub.x) * t, y.max(floor) - sunk * 0.5, hub.z + (z - hub.z) * t);
            let long = 0.3 + 0.2 * any(k, 0.169);
            let turned = Mat4::from_rotation_y(way * 2.3 + (1.0 - t) * 9.0) * Mat4::from_axis_angle(side, (1.0 - t) * 7.0);
            put(Mat4::from_translation(p) * turned * Mat4::from_scale(Vec3::splat(scale)) * cut(long) * Mat4::from_translation(-mast - r.along * r.radius * 0.55), if t < 1.0 { 0.8 } else { inst.m[0][3] });
        }
    }
}
