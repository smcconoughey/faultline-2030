//! What years of use need to know about a model, worked out once as it is read.
//!
//! Every flat panel tells its corners where on it they lie and how big it is,
//! in bytes the vertices have to spare. With that `fs_model` can hang rain
//! streaks from a wall's top edge, keep the owner's paint to the rim of a
//! roof, find one panel among many to replace. The same pass finds free spots
//! for stencilled numbers, black fan housings for turning blades, and mouths
//! that have been smoked black. The stains themselves are painted by
//! `tools/grime.py`.
use crate::assets3d::ModelVertex;
use glam::Vec3;
use serde_json::Value;

/// Vertex kind of a painted mark; `kind[2]` says which.
const MARK: u8 = 23;
const NUMBER: u8 = 1;
const FAN: u8 = 2;
/// A patch in the owner's colour, twice as wide as high, a number left out of it.
const FIELD: u8 = 3;
// Stains, in the order of their cells in tools/grime.py.
const SOOT: u8 = 4;
const RUST: u8 = 5;
const TRACKS: u8 = 6;
const OIL: u8 = 7;

type Quad = [ModelVertex; 4];

struct Panel {
    n: Vec3,
    u: Vec3,
    v: Vec3,
    lo: [f32; 2],
    hi: [f32; 2],
    /// Distance of its plane from the origin along `n`.
    d: f32,
    area: f32,
    /// Any one of its corners, for its paint.
    at: usize,
}
impl Panel {
    fn w(&self) -> f32 {
        self.hi[0] - self.lo[0]
    }
    fn h(&self) -> f32 {
        self.hi[1] - self.lo[1]
    }
    fn fill(&self) -> f32 {
        self.area / (self.w() * self.h()).max(1e-6)
    }
}

fn root(up: &mut [u32], mut i: u32) -> u32 {
    while up[i as usize] != i {
        up[i as usize] = up[up[i as usize] as usize];
        i = up[i as usize];
    }
    i
}

/// A length as seven bits, a twentieth fine from 10 cm to 24 m; 0 is unknown.
fn length(m: f32) -> u8 {
    1 + (16.0 * (m / 0.1).max(1.0).log2()).round().min(126.0) as u8
}

fn box_of(us: impl Iterator<Item = Vec3>, u: Vec3, v: Vec3) -> ([f32; 2], [f32; 2]) {
    us.fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), p| {
        let q = [p.dot(u), p.dot(v)];
        ([lo[0].min(q[0]), lo[1].min(q[1])], [hi[0].max(q[0]), hi[1].max(q[1])])
    })
}

/// Fill in the spare bytes of one part's vertices; what comes back is laid
/// over it as further quads.
pub fn part(id: &str, name: &str, meta: &Value, vs: &mut [ModelVertex], ix: &[u32]) -> Vec<Quad> {
    let kind = id.split(':').next().unwrap_or("");
    if !matches!(kind, "b" | "u" | "civ" | "pw" | "prop" | "pile" | "crate") || id.starts_with("civ:person") || meta.get("rig").is_some() {
        return Vec::new();
    }
    let mut up: Vec<u32> = (0..vs.len() as u32).collect();
    let plain = |v: &ModelVertex| !matches!(v.kind[0], 1 | 2);
    for t in ix.chunks_exact(3) {
        let r = root(&mut up, t[0]);
        for &k in &t[1..] {
            let q = root(&mut up, k);
            up[q as usize] = r;
        }
    }
    let mut tris: Vec<(u32, u32)> = ix.chunks_exact(3).enumerate().map(|(k, t)| (root(&mut up, t[0]), k as u32)).collect();
    tris.sort_unstable();
    let mut panels = Vec::new();
    for (no, group) in tris.chunk_by(|a, b| a.0 == b.0).enumerate() {
        let corners = || group.iter().flat_map(|&(_, k)| &ix[k as usize * 3..k as usize * 3 + 3]).map(|&i| i as usize);
        let first = corners().next().unwrap_or(0);
        if !plain(&vs[first]) {
            continue;
        }
        let pos = |i: usize| Vec3::from(vs[i].pos);
        let nr = vs[first].nrm;
        let flat = corners().all(|i| vs[i].nrm[..3] == nr[..3]);
        let odd = ((no as u32).wrapping_mul(2_654_435_761) >> 26) as i8;
        // A vaulted roof is laid out flat, seen from above.
        let vault = !flat && corners().all(|i| vs[i].nrm[1] > 70);
        if !flat && !vault {
            // Round things know only how high up they are.
            let (lo, hi) = box_of(corners().map(pos), Vec3::X, Vec3::Y);
            let h = hi[1] - lo[1];
            if h > 0.25 {
                for i in corners() {
                    let v = &mut vs[i];
                    v.uv = [0, ((v.pos[1] - lo[1]) / h * 65535.0) as u16];
                    (v.kind[2], v.kind[3], v.nrm[3]) = (0, length(h), odd);
                }
            }
            continue;
        }
        let n = if vault { Vec3::Y } else { Vec3::new(nr[0] as f32, nr[1] as f32, nr[2] as f32).normalize_or(Vec3::Y) };
        let (u, v) = if n.y.abs() < 0.998 {
            let v = (Vec3::Y - n * n.y).normalize();
            (v.cross(n), v)
        } else {
            // Level: along the side that boxes it in tightest, up away from the usual camera.
            let mut best = (f32::MAX, Vec3::X);
            for t in group.iter().take(12).map(|&(_, k)| &ix[k as usize * 3..k as usize * 3 + 3]) {
                for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                    let mut e = pos(t[b] as usize) - pos(t[a] as usize);
                    e.y = 0.0;
                    let Some(e) = e.try_normalize() else { continue };
                    let (lo, hi) = box_of(corners().map(pos), e, n.cross(e));
                    let area = (hi[0] - lo[0]) * (hi[1] - lo[1]);
                    if area < best.0 * 0.999 {
                        best = (area, e);
                    }
                }
            }
            let mut u = best.1;
            if u.x.abs() < u.z.abs() {
                u = n.cross(u);
            }
            u *= u.x.signum();
            (u, n.cross(u))
        };
        let (lo, hi) = box_of(corners().map(pos), u, v);
        let area = group.iter().map(|&(_, k)| { let t = &ix[k as usize * 3..]; let a = pos(t[0] as usize); (pos(t[1] as usize) - a).cross(pos(t[2] as usize) - a).length() * 0.5 }).sum();
        let p = Panel { n, u, v, lo, hi, d: pos(first).dot(n), area, at: first };
        if p.w().max(p.h()) < 0.3 {
            continue;
        }
        let ragged = u8::from(p.fill() < 0.9) << 7;
        for i in corners() {
            let v = &mut vs[i];
            let q = Vec3::from(v.pos);
            let k = |a: f32, lo: f32, w: f32| ((a - lo) / w.max(1e-4) * 65535.0).clamp(0.0, 65535.0) as u16;
            v.uv = [k(q.dot(p.u), lo[0], p.w()), k(q.dot(p.v), lo[1], p.h())];
            (v.kind[2], v.kind[3], v.nrm[3]) = (length(p.w()), length(p.h()) | ragged, odd);
        }
        if flat {
            panels.push(p);
        }
    }
    smoked(name, meta, vs);
    match kind {
        "b" if name == "body" && !id.contains(":civ_") => {
            let mut out = stains(id, meta, vs, ix, &panels);
            out.extend(field(vs, ix, &panels));
            out.extend(numbers(vs, ix, &panels));
            out.extend(fans(vs, &panels));
            out
        }
        "u" => plates(id, name, vs, ix, &panels),
        _ => Vec::new(),
    }
}

/// Chimneys their models don't mention.
pub fn chimneys(id: &str, meta: &mut Value) {
    let at: &[[f32; 3]] = match id {
        "b:coalition_power" => &[[-2.65, 5.7, -2.0], [-0.45, 5.7, -2.0]],
        "b:ashfall_factory" => &[[-5.4, 6.1, -5.3]],
        _ => return,
    };
    meta["smoke"] = serde_json::json!(at);
}

/// Soot: round the mouth of a chimney, and at the end of a gun.
fn smoked(name: &str, meta: &Value, vs: &mut [ModelVertex]) {
    let mouths: Vec<Vec3> = meta["smoke"].as_array().into_iter().flatten().map(crate::world::point).collect();
    let tip = if name == "barrel" { vs.iter().map(|v| v.pos[2]).fold(0.0, f32::max) } else { 0.0 };
    for v in vs.iter_mut().filter(|v| v.mat[3] == 0 && v.kind[0] != 1) {
        let mut k = 0.0f32;
        for m in &mouths {
            let (dx, dz, dy) = (v.pos[0] - m.x, v.pos[2] - m.z, m.y - v.pos[1]);
            k = k.max((1.0 - dx.hypot(dz) / 1.3).min(1.0 - dy / 2.6).max(0.0).min(1.0) * 1.5);
        }
        if tip > 0.7 {
            k = k.max(1.0 - (tip - v.pos[2]) / (tip * 0.14).min(0.5));
        }
        let k = 1.0 - 0.62 * k.clamp(0.0, 1.0);
        if k < 1.0 {
            for c in &mut v.col[..3] {
                *c = (*c as f32 * k) as u8;
            }
        }
    }
}

fn lum(v: &ModelVertex) -> f32 {
    let c = |i: usize| crate::assets3d::srgb_to_linear(v.col[i] as f32 / 255.0);
    c(0) * 0.2126 + c(1) * 0.7152 + c(2) * 0.0722
}

fn quad(p: &Panel, at: [f32; 2], size: [f32; 2], col: [u8; 3], what: u8) -> Quad {
    let o = p.n * (p.d + 0.012);
    let n = p.n.to_array().map(|c| (c * 127.0).round() as i8);
    [[0, 0], [1, 0], [1, 1], [0, 1]].map(|[a, b]| ModelVertex {
        pos: (o + p.u * (at[0] + size[0] * a as f32) + p.v * (at[1] + size[1] * b as f32)).to_array(),
        nrm: [n[0], n[1], n[2], 0],
        col: [col[0], col[1], col[2], 190],
        mat: [0; 4],
        uv: [a * 65535, b * 65535],
        kind: [MARK, 0, what, 0],
    })
}

/// The free spot of this size on a panel that lies nearest one of its upper corners.
fn spot(vs: &[ModelVertex], ix: &[u32], p: &Panel, size: [f32; 2]) -> Option<[f32; 2]> {
    let room = [p.w() - size[0] - 0.2, p.h() - size[1] - 0.16];
    if room[0] < 0.0 || room[1] < 0.0 {
        return None;
    }
    // Everything standing out from it or let into it here.
    let near: Vec<([f32; 2], [f32; 2])> = ix
        .chunks_exact(3)
        .filter_map(|t| {
            let q = [0, 1, 2].map(|k| Vec3::from(vs[t[k] as usize].pos));
            let d = q.map(|q| q.dot(p.n) - p.d);
            let (a, b) = (d[0].min(d[1]).min(d[2]), d[0].max(d[1]).max(d[2]));
            (a < 0.5 && b > 0.006).then(|| box_of(q.into_iter(), p.u, p.v)).filter(|(lo, hi)| lo[0] < p.hi[0] && hi[0] > p.lo[0] && lo[1] < p.hi[1] && hi[1] > p.lo[1])
        })
        .collect();
    const N: i32 = 12;
    let at = |k: i32, i: usize| p.lo[i] + [0.1, 0.08][i] + room[i] * k as f32 / N as f32;
    (0..=N)
        .flat_map(|j| (0..=N).map(move |i| (i, j)))
        .filter(|&(i, j)| {
            let a = [at(i, 0), at(j, 1)];
            !near.iter().any(|(lo, hi)| lo[0] < a[0] + size[0] + 0.06 && hi[0] > a[0] - 0.06 && lo[1] < a[1] + size[1] + 0.06 && hi[1] > a[1] - 0.06)
        })
        .min_by_key(|&(i, j)| (N - j) * 2 + i.min(N - i))
        .map(|(i, j)| [at(i, 0), at(j, 1)])
}

/// Pale paint on dark, dark on pale.
fn paint(v: &ModelVertex) -> [u8; 3] {
    if lum(v) > 0.2 { [0x2b, 0x29, 0x26] } else { [0xc4, 0xbd, 0xaa] }
}

fn bare(v: &ModelVertex) -> bool {
    v.mat[0] < 20 && v.mat[2] < 120 && v.mat[3] == 0 && !matches!(v.kind[0], 1 | 2) && lum(v) > 0.02
}

/// Where on a panel things stand on it, triangle by triangle.
fn standing(vs: &[ModelVertex], ix: &[u32], p: &Panel) -> Vec<([f32; 2], [f32; 2])> {
    ix.chunks_exact(3)
        .map(|t| [0, 1, 2].map(|k| Vec3::from(vs[t[k] as usize].pos)))
        .filter(|q| {
            let d = q.map(|q| q.dot(p.n) - p.d);
            d.iter().any(|d| *d > 0.02) && d.iter().any(|d| *d < 1.5)
        })
        .map(|q| box_of(q.into_iter(), p.u, p.v))
        .filter(|(lo, hi)| lo[0] < p.hi[0] && hi[0] > p.lo[0] && lo[1] < p.hi[1] && hi[1] > p.lo[1])
        .collect()
}

/// How much of a patch there is hidden under them.
fn hidden(on: &[([f32; 2], [f32; 2])], at: [f32; 2], size: [f32; 2]) -> f32 {
    const N: usize = 9;
    let mut full = [false; N * N];
    for (lo, hi) in on {
        if lo[0] > at[0] + size[0] || hi[0] < at[0] || lo[1] > at[1] + size[1] || hi[1] < at[1] {
            continue;
        }
        for (k, f) in full.iter_mut().enumerate() {
            let c = [0, 1].map(|i| at[i] + size[i] * ([k % N, k / N][i] as f32 + 0.5) / N as f32);
            *f |= c[0] > lo[0] && c[0] < hi[0] && c[1] > lo[1] && c[1] < hi[1];
        }
    }
    full.iter().filter(|f| **f).count() as f32 / (N * N) as f32
}

/// Seen from high up a building has to show its owner: where trims alone come
/// to too little, its largest roof gets a patch in his colour, too.
fn field(vs: &[ModelVertex], ix: &[u32], panels: &[Panel]) -> Vec<Quad> {
    let (lo, hi) = box_of(vs.iter().map(|v| v.pos.into()), Vec3::X, Vec3::Z);
    let shown: f32 = panels
        .iter()
        .filter(|p| p.n.y > 0.5 && p.d > 0.4 && vs[p.at].mat[0] > 128)
        .map(|p| {
            // The rim fs_model leaves on it.
            let least = p.w().min(p.h());
            let w = if least > 0.9 { 2.0 * (least * 0.15).clamp(0.17, 0.45) } else { 9.0 };
            p.area - p.fill().min(1.0) * (p.w() - w).max(0.0) * (p.h() - w).max(0.0)
        })
        .sum();
    let lacks = 0.09 * (hi[0] - lo[0]).min(12.0) * (hi[1] - lo[1]).min(12.0) - shown;
    if lacks < 0.5 {
        return Vec::new();
    }
    let mut roofs: Vec<&Panel> = panels.iter().filter(|p| p.n.y > 0.8 && p.d > 1.0 && p.h() > 1.0 && p.w() > 1.6 && p.fill() > 0.6 && vs[p.at].mat[0] < 20 && vs[p.at].mat[3] == 0).collect();
    roofs.sort_by(|a, b| (b.area * (1.0 + 0.1 * b.d)).total_cmp(&(a.area * (1.0 + 0.1 * a.d))));
    let mut best: Option<(f32, Quad)> = None;
    for p in roofs.into_iter().take(4) {
        let h = (lacks / 2.0).sqrt().clamp(0.8, 2.3).min(p.h() - 0.3).min((p.w() - 0.3) / 2.0);
        let (size, on) = ([h * 2.0, h], standing(vs, ix, p));
        for k in 0..25 {
            let at = [0, 1].map(|i| p.lo[i] + 0.15 + ([p.w(), p.h()][i] - size[i] - 0.3) * [k % 5, k / 5][i] as f32 / 4.0);
            let seen = (1.0 - hidden(&on, at, size)) * h * h;
            if best.as_ref().is_none_or(|b| seen > b.0 * 1.05) {
                let mut q = quad(p, at, size, [255; 3], FIELD);
                q.iter_mut().for_each(|v| v.mat[0] = 255);
                best = Some((seen, q));
            }
        }
    }
    best.into_iter().map(|b| b.1).collect()
}

/// Dirt that shows where it comes from: soot over vents and round flues and
/// fans, rust under fittings, tyre tracks in at the gate, oil in the yard.
fn stains(id: &str, meta: &Value, vs: &[ModelVertex], ix: &[u32], panels: &[Panel]) -> Vec<Quad> {
    let mut out: Vec<Quad> = Vec::new();
    let mut n = id.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    let mut rnd = |a: f32, b: f32| {
        n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        a + (b - a) * (n >> 8) as f32 / (1u32 << 24) as f32
    };
    // The panel right behind a point, and where on it that is.
    let behind = |q: Vec3, n: Vec3, deep: f32, big: f32| {
        panels
            .iter()
            .filter(|p| p.n.dot(n) > 0.98 && p.area > big && (-0.03..deep).contains(&(q.dot(n) - p.d)))
            .map(|p| (p, [q.dot(p.u), q.dot(p.v)]))
            .filter(|(p, c)| c[0] > p.lo[0] && c[0] < p.hi[0] && c[1] > p.lo[1] && c[1] < p.hi[1])
            .min_by(|a, b| (q.dot(n) - a.0.d).total_cmp(&(q.dot(n) - b.0.d)))
    };
    // A patch cut off at the panel's edges would show: it is moved in, or made smaller.
    let lay = |p: &Panel, mid: [f32; 2], size: [f32; 2], col: [u8; 3], what: u8, odd: f32| {
        let size = [size[0].min(p.w()), size[1].min(p.h())];
        let at = [0, 1].map(|i| (mid[i] - size[i] * 0.5).clamp(p.lo[i], p.hi[i] - size[i]));
        let mut q = quad(p, at, size, col, what);
        q.iter_mut().for_each(|v| v.nrm[3] = (odd * 63.0) as i8);
        q
    };
    const BLACK: [u8; 3] = [0x1c, 0x19, 0x16];
    const BROWN: [u8; 3] = [0x5e, 0x38, 0x22];
    // Round flues, on whatever roof is below them.
    for m in meta["smoke"].as_array().into_iter().flatten().map(crate::world::point) {
        if let Some((p, c)) = behind(m, Vec3::Y, 9.0, 1.5) {
            let r = rnd(2.4, 3.4);
            out.push(lay(p, [c[0] - 0.4, c[1] + 0.3], [r, r], BLACK, OIL, rnd(0.6, 1.0)));
        }
    }
    let item = |p: &&Panel| (0.05..1.8).contains(&p.area) && p.fill() > 0.5 && vs[p.at].mat[3] == 0 && vs[p.at].mat[0] < 20;
    let mid = |p: &Panel| p.n * p.d + p.u * (p.lo[0] + p.w() * 0.5) + p.v * (p.lo[1] + p.h() * 0.5);
    // Under fans, on the roof they stand on.
    let mut done: Vec<Vec3> = Vec::new();
    for f in panels.iter().filter(item).filter(|p| p.n.y > 0.95 && p.d > 1.0 && (0.72..0.86).contains(&p.fill()) && p.w() > 0.36 && lum(&vs[p.at]) < 0.03) {
        let q = mid(f) - Vec3::Y * 0.06;
        if done.len() < 4 && done.iter().all(|d| d.distance(q) > 1.7) {
            if let Some((p, c)) = behind(q, Vec3::Y, 2.0, 2.0) {
                done.push(q);
                let r = f.w() * rnd(2.6, 3.4);
                out.push(lay(p, [c[0] - 0.15, c[1] - 0.25], [r, r], BLACK, OIL, rnd(0.5, 1.0)));
            }
        }
    }
    // Vents, dark openings in a wall, blacken it above; fittings of bare metal
    // weep rust down it.
    let mut walls: Vec<&Panel> = panels.iter().filter(item).filter(|p| p.n.y.abs() < 0.3 && p.w() > 0.2 && p.h() > 0.12).collect();
    walls.sort_by(|a, b| b.area.total_cmp(&a.area));
    let (mut vents, mut rusts) = (0, 0);
    let mut seen: Vec<Vec3> = Vec::new();
    for f in walls {
        let v = &vs[f.at];
        let (dark, metal, q) = (lum(v) < 0.03, v.mat[2] > 90 && v.col[3] > 50, mid(f));
        if v.col[3] < 40 || !(dark && vents < 4 || metal && rusts < 4) || seen.iter().any(|d| d.distance(q) < 1.6) {
            continue;
        }
        let Some((p, c)) = behind(q - f.n * 0.004, f.n, 0.5, f.area * 2.5) else { continue };
        if std::ptr::eq(p, f) {
            continue;
        }
        let (up, down) = (p.hi[1] - c[1], c[1] - f.h() * 0.5 - p.lo[1]);
        if dark && vents < 4 && up > 0.7 {
            let h = (f.w() * 1.8).clamp(0.9, 2.2).min(up);
            out.push(lay(p, [c[0], c[1] + h * 0.5], [(f.w() * 1.7).clamp(0.7, 2.4), h], BLACK, SOOT, rnd(0.4, 1.0)));
            vents += 1;
            seen.push(q);
        } else if metal && down > 0.6 {
            let h = rnd(0.9, 1.9).min(down);
            out.push(lay(p, [c[0], c[1] - f.h() * 0.5 - h * 0.5], [(f.w() * 0.9).clamp(0.3, 1.1), h], BROWN, RUST, rnd(0.4, 1.0)));
            rusts += 1;
            seen.push(q);
        }
    }
    // The yard: in at the front where the way is free, and oil where things park.
    let yard = panels.iter().filter(|p| p.n.y > 0.98 && (0.0..0.45).contains(&p.d) && p.area > 9.0).max_by(|a, b| a.area.total_cmp(&b.area));
    if let Some(p) = yard {
        let on = standing(vs, ix, p);
        let mut best = (0.45f32, 0.0f32);
        let size = [2.3f32.min(p.w() * 0.5), 4.2f32.min(p.h() * 0.6)];
        for k in 0..=14 {
            let x = p.lo[0] + (p.w() - size[0]) * k as f32 / 14.0;
            let h = hidden(&on, [x, p.lo[1]], size) + 0.1 * (k as f32 / 7.0 - 1.0).abs();
            if h < best.0 {
                best = (h, x);
            }
        }
        if best.0 < 0.45 {
            out.push(lay(p, [best.1 + size[0] * 0.5, p.lo[1] + size[1] * 0.5], size, BLACK, TRACKS, 1.0));
        }
        let mut put = 0;
        for _ in 0..24 {
            let r = rnd(1.1, 2.0);
            let at = [rnd(p.lo[0], p.hi[0] - r), rnd(p.lo[1], p.hi[1] - r)];
            if put < 2 && hidden(&on, at, [r, r]) < 0.12 {
                put += 1;
                out.push(lay(p, [at[0] + r * 0.5, at[1] + r * 0.5], [r, r], BLACK, OIL, rnd(0.3, 0.9)));
            }
        }
    }
    out
}

/// A building's number on up to three of its walls and on its roof.
fn numbers(vs: &[ModelVertex], ix: &[u32], panels: &[Panel]) -> Vec<Quad> {
    let mut out = Vec::new();
    let mut walls: Vec<&Panel> = panels.iter().filter(|p| p.n.y.abs() < 0.25 && p.w() > 1.3 && p.h() > 0.95 && p.fill() > 0.7 && bare(&vs[p.at])).collect();
    walls.sort_by(|a, b| b.area.total_cmp(&a.area));
    let mut seen: Vec<Vec3> = Vec::new();
    for p in walls {
        if out.len() > 2 || seen.iter().any(|n| n.dot(p.n) > 0.7) {
            continue;
        }
        let h = (p.h() * 0.4).clamp(0.6, 1.25);
        if let Some(a) = [1.0, 0.75].iter().find_map(|k| spot(vs, ix, p, [h * k * 1.36, h * k]).map(|a| quad(p, a, [h * k * 1.36, h * k], paint(&vs[p.at]), NUMBER))) {
            seen.push(p.n);
            out.push(a);
        }
    }
    let mut roofs: Vec<&Panel> = panels.iter().filter(|p| p.n.y > 0.95 && p.d > 1.4 && p.w() > 2.0 && p.h() > 1.6 && bare(&vs[p.at])).collect();
    roofs.sort_by(|a, b| b.area.total_cmp(&a.area));
    for p in roofs.into_iter().take(3) {
        let h = (p.h() * 0.36).clamp(0.8, 1.5);
        if let Some(a) = spot(vs, ix, p, [h * 1.36, h]) {
            out.push(quad(p, a, [h * 1.36, h], paint(&vs[p.at]), NUMBER));
            break;
        }
    }
    out
}

/// Blades for the black discs that stand for fans on roofs and cooling units.
fn fans(vs: &[ModelVertex], panels: &[Panel]) -> Vec<Quad> {
    let round = |p: &&Panel| p.n.y > 0.95 && (0.72..0.86).contains(&p.fill()) && (0.36..2.2).contains(&p.w()) && (p.w() / p.h() - 1.0).abs() < 0.1 && p.d > 0.5 && lum(&vs[p.at]) < 0.03 && vs[p.at].mat[3] == 0;
    panels.iter().filter(round).take(12).map(|p| quad(p, p.lo, [p.w(), p.h()], [0x6a, 0x6c, 0x6a], FAN)).collect()
}

/// A vehicle's number, on both sides of its turret or else its hull.
fn plates(id: &str, name: &str, vs: &[ModelVertex], ix: &[u32], panels: &[Panel]) -> Vec<Quad> {
    let def = crate::cat::cat().unit(&id[2..]);
    let mk = def.map_or("", |d| crate::cat::s(d, "mk"));
    if !matches!((mk, name), ("tank" | "ifv" | "spg", "turret") | ("truck" | "car" | "dozer", "body")) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for side in [1.0f32, -1.0] {
        let mut on: Vec<&Panel> = panels.iter().filter(|p| p.n.x * side > 0.72 && p.n.y > -0.2 && p.w() > 0.75 && p.h() > 0.3 && p.fill() > 0.6 && bare(&vs[p.at])).collect();
        on.sort_by(|a, b| b.area.total_cmp(&a.area));
        for p in on.into_iter().take(4) {
            let h = (p.h() * 0.62).clamp(0.24, 0.52);
            if let Some(a) = spot(vs, ix, p, [h * 1.36, h]) {
                out.push(quad(p, a, [h * 1.36, h], [0xcf, 0xc9, 0xb8], NUMBER));
                break;
            }
        }
    }
    out
}
