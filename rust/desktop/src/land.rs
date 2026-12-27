//! The land as drawn: where earth, rock and turf lie, the large forms and
//! colours of each biome, and coordinates along and across the roads. Worked
//! out once when a map is opened, so that the ground shader (`land.wgsl`)
//! only has to look them up. Nothing here touches the simulation.
use crate::assets3d::World;
use crate::looks::{lin, Look};
use crate::roadside::Under;
use serde_json::Value;

/// How far the drawn land goes on past the edge of the map, metres.
pub const MARGIN: f32 = 48.0;

pub struct Land {
    pub size: u32,
    /// Two RGBA half-float layers. First the colour the ground takes at large
    /// and how much of the second turf grows (below zero: how much snow lies
    /// above the map's snow line); then the roads: metres across
    /// (signed), metres along (folded at 64), metres in from the edge, and
    /// kind (-1 dirt, 0-1 asphalt by how much is painted on it, 2 runway).
    /// Over water the second layer holds the depth to colour by, and weed.
    pub texels: Vec<u16>,
    /// One more such layer: the slope along x and z of what is shaded into the
    /// colour (dunes, ripples, lumps), to turn that light with the sun.
    pub slopes: Vec<u16>,
    /// The map's splat with ragged borders, cut banks and scree.
    pub splat: Vec<u8>,
    /// Bare colour of the ground, half its size each way, for what grows on it.
    ground: Vec<[f32; 3]>,
    /// Metres in from the nearest road's edge, the same size.
    edge: Vec<f32>,
    /// How much snow lies above the snow line, the same size; empty without one.
    snow: Vec<f32>,
    pub country: crate::roadside::Country,
    /// Land past the edge of the map: triangles of (position, normal).
    pub rim: Vec<([f32; 4], [f32; 4])>,
}

impl Land {
    /// Colour of the ground at a point.
    pub fn ground(&self, w: &World, x: f32, z: f32) -> [f32; 3] {
        let n = (self.size / 2) as usize;
        let c = |v: f32| ((v / (2.0 * (w.half + MARGIN)) + 0.5) * n as f32).clamp(0.0, n as f32 - 1.0) as usize;
        self.ground[c(z) * n + c(x)]
    }
    /// How far the ground lies under snow above the map's snow line.
    pub fn snow(&self, w: &World, x: f32, z: f32) -> f32 {
        let n = (self.size / 2) as usize;
        let c = |v: f32| ((v / (2.0 * (w.half + MARGIN)) + 0.5) * n as f32).clamp(0.0, n as f32 - 1.0) as usize;
        self.snow.get(c(z) * n + c(x)).copied().unwrap_or(0.0)
    }
    /// Solid ground round houses and works, as laid by `bake`.
    pub fn slab(&self, w: &World, x: f32, z: f32) -> bool {
        let n = w.splat_size as usize;
        let c = |v: f32| ((v / (w.half * 2.0) + 0.5) * n as f32).clamp(0.0, n as f32 - 1.0) as usize;
        self.splat[(c(z) * n + c(x)) * 4 + 3] > 120
    }
    /// Gravel, pavement or road surface: nothing grows here.
    pub fn trodden(&self, w: &World, x: f32, z: f32, paved: f32) -> bool {
        let n = (self.size / 2) as usize;
        let c = |v: f32| ((v / (2.0 * (w.half + MARGIN)) + 0.5) * n as f32).clamp(0.0, n as f32 - 1.0) as usize;
        self.edge[c(z) * n + c(x)] > if paved > 0.3 { -2.9 } else { -1.3 }
    }
}

fn sstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| mix(a[i], b[i], t))
}
fn mul3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] * b[i])
}

/// Value noise off a fixed table: many looks per texel, so it has to be quick.
struct Noise(Vec<f32>);
impl Noise {
    fn new() -> Self {
        Self((0..65536u32).map(|i| crate::dressing::hash((i % 256) as f32, (i / 256) as f32, 907)).collect())
    }
    fn at(&self, x: f32, z: f32, seed: usize) -> f32 {
        let (fx, fz) = (x.floor(), z.floor());
        let (ix, iz) = (fx as i32 as usize, fz as i32 as usize);
        let (u, v) = (x - fx, z - fz);
        let (u, v) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
        let k = |a: usize, b: usize| self.0[(b.wrapping_add(seed * 53) & 255) << 8 | (a.wrapping_add(seed * 97) & 255)];
        let (ix1, iz1) = (ix.wrapping_add(1), iz.wrapping_add(1));
        mix(mix(k(ix, iz), k(ix1, iz), u), mix(k(ix, iz1), k(ix1, iz1), u), v)
    }
    fn fbm(&self, x: f32, z: f32, seed: usize) -> f32 {
        self.at(x, z, seed) * 0.55 + self.at(x * 2.07 + 5.3, z * 2.07 + 1.7, seed + 1) * 0.29 + self.at(x * 4.3 + 9.1, z * 4.3 + 3.9, seed + 2) * 0.16
    }
}

/// A square grid of values over the map.
struct Grid {
    n: usize,
    half: f32,
    v: Vec<f32>,
}
impl Grid {
    fn at(&self, x: f32, z: f32) -> f32 {
        let m = self.n as f32 - 1.001;
        let k = self.n as f32 / (self.half * 2.0);
        let (fx, fz) = (((x + self.half) * k - 0.5).clamp(0.0, m), ((z + self.half) * k - 0.5).clamp(0.0, m));
        let (ix, iz) = (fx as usize, fz as usize);
        let (u, w) = (fx - ix as f32, fz - iz as f32);
        let i = iz * self.n + ix;
        mix(mix(self.v[i], self.v[i + 1], u), mix(self.v[i + self.n], self.v[i + self.n + 1], u), w)
    }
    /// Averaged over a square of `r` cells each way, twice.
    fn blurred(&self, r: usize) -> Grid {
        let n = self.n;
        let mut v = self.v.clone();
        for _ in 0..2 {
            for pass in 0..2 {
                let src = v.clone();
                let at = |line: usize, k: isize| {
                    let k = k.clamp(0, n as isize - 1) as usize;
                    if pass == 0 { src[line * n + k] } else { src[k * n + line] }
                };
                for line in 0..n {
                    let mut s: f32 = (-(r as isize)..=r as isize).map(|k| at(line, k)).sum();
                    for k in 0..n {
                        let o = if pass == 0 { line * n + k } else { k * n + line };
                        v[o] = s / (2 * r + 1) as f32;
                        s += at(line, k as isize + r as isize + 1) - at(line, k as isize - r as isize);
                    }
                }
            }
        }
        Grid { n, half: self.half, v }
    }
}

/// How much water would run over each 2 m cell in a downpour (log scale):
/// the pattern of gullies and washes.
fn runoff(w: &World, no: &Noise) -> Grid {
    let n = w.n;
    let at = |i: usize| ((i % n) as f32 * 2.0 + 1.0 - w.half, (i / n) as f32 * 2.0 + 1.0 - w.half);
    let h: Vec<f32> = (0..n * n)
        .map(|i| {
            let (x, z) = at(i);
            w.height(x, z) + no.fbm(x / 19.0, z / 19.0, 3) * 1.1 + no.at(x / 3.1, z / 3.1, 6) * 0.12
        })
        .collect();
    let mut order: Vec<u32> = (0..(n * n) as u32).collect();
    order.sort_unstable_by(|&a, &b| h[b as usize].total_cmp(&h[a as usize]));
    let mut acc = vec![1.0f32; n * n];
    for i in order {
        let i = i as usize;
        let (x, z) = ((i % n) as isize, (i / n) as isize);
        let mut low = (0.0, i);
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let (a, b) = (x + dx, z + dz);
            if a >= 0 && b >= 0 && a < n as isize && b < n as isize {
                let j = b as usize * n + a as usize;
                let d = (h[j] - h[i]) / ((dx * dx + dz * dz) as f32).sqrt();
                if d < low.0 {
                    low = (d, j);
                }
            }
        }
        if low.1 != i {
            acc[low.1] += acc[i];
        }
    }
    Grid { n, half: w.half, v: acc.into_iter().map(f32::ln).collect() }.blurred(1)
}

/* ---------- roads ---------- */

#[derive(Clone)]
pub struct Road {
    pub pts: Vec<[f32; 2]>,
    pub half: f32,
    /// -1 dirt track, 0.5 narrow asphalt, 1 two marked lanes, 2 runway.
    pub kind: f32,
}

impl Road {
    /// Metres in from the nearest edge of the road, negative outside.
    pub fn edge(&self, x: f32, z: f32) -> f32 {
        self.half - self.pts.windows(2).map(|s| seg(x, z, s[0], s[1])).fold(1e3, f32::min)
    }
}

/// A map's roads, from the same catalog the simulation reads: one sector's,
/// turned to the others, plus the ones in the middle. Bends are eased.
pub fn roads(id: &str) -> Vec<Road> {
    let Some(m) = crate::cat::maps().into_iter().find(|m| m["id"].as_str() == Some(id)) else { return Vec::new() };
    let sym = m["sym"].as_u64().unwrap_or(1).max(1);
    let list = |s: &Value| -> Vec<(Vec<[f32; 2]>, f32)> {
        let of = |r: &Value| {
            let pts = r["pts"].as_array()?.iter().filter_map(|p| Some([p[0].as_f64()? as f32, p[1].as_f64()? as f32])).collect::<Vec<_>>();
            Some((pts, r["w"].as_f64()? as f32))
        };
        s["roads"].as_array().map(|a| a.iter().filter_map(of).collect()).unwrap_or_default()
    };
    let mut lines = Vec::new();
    for k in 0..sym {
        let (s, c) = (k as f32 / sym as f32 * std::f32::consts::TAU).sin_cos();
        for (pts, w) in list(&m["sector"]) {
            lines.push((pts.iter().map(|p| [p[0] * c - p[1] * s, p[0] * s + p[1] * c]).collect::<Vec<_>>(), w));
        }
    }
    lines.extend(list(&m["center"]));
    let mut out: Vec<Road> = through(lines).into_iter().map(|(pts, w)| {
        let kind = if w < 5.6 { -1.0 } else if w < 6.6 { 0.5 } else if w < 10.0 { 1.0 } else { 2.0 };
        Road { pts: eased(&pts), half: w / 2.0, kind }
    }).collect();
    out.extend(approaches(&m, &out));
    out.extend(farm_tracks(&m, &out));
    // A road that reaches the border goes on beyond it.
    let half = m["N"].as_f64().unwrap_or(1e6) as f32;
    for r in &mut out {
        for front in [true, false] {
            let n = r.pts.len();
            let (a, b) = if front { (r.pts[1], r.pts[0]) } else { (r.pts[n - 2], r.pts[n - 1]) };
            let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(0.01);
            let on = [b[0] + (b[0] - a[0]) / l * 90.0, b[1] + (b[1] - a[1]) / l * 90.0];
            let far = |p: [f32; 2]| p[0].abs().max(p[1].abs());
            if far(b) > half - 12.0 && far(on) > half + 30.0 {
                if front { r.pts.insert(0, on) } else { r.pts.push(on) }
            }
        }
    }
    // Traffic goes round an oil site that stands in the road.
    for [x, z, r] in islands(&m, &out) {
        let pts = (0..=40).map(|k| (k as f32 / 40.0 * std::f32::consts::TAU).sin_cos()).map(|(s, c)| [x + c * (r + 2.4), z + s * (r + 2.4)]).collect();
        // A touch under 0.5: nobody crosses to the island.
        out.push(Road { pts, half: 2.6, kind: 0.45 });
    }
    // Ways that stop on either side of a battery go on round it, each to the next.
    let mid = m["center"]["heavyguns"].as_array().into_iter().flatten().filter_map(|p| Some([p[0].as_f64()? as f32, p[1].as_f64()? as f32]));
    for [x, z] in spots(&m, "heavyguns").into_iter().chain(mid) {
        let mut ends = Vec::new();
        for (k, r) in out.iter().enumerate().filter(|(_, r)| r.kind < 1.5) {
            for front in [true, false] {
                let p = r.pts[if front { 0 } else { r.pts.len() - 1 }];
                let d = (p[0] - x).hypot(p[1] - z);
                if d < 14.0 {
                    ends.push((k, front, (p[1] - z).atan2(p[0] - x), d));
                }
            }
        }
        if ends.len() < 2 {
            continue;
        }
        ends.sort_by(|a, b| a.2.total_cmp(&b.2));
        for i in 0..ends.len() {
            let ((k, front, a, r), (_, _, b, q)) = (ends[i], ends[(i + 1) % ends.len()]);
            let turn = (b - a).rem_euclid(std::f32::consts::TAU);
            let pts = &mut out[k].pts;
            if front {
                pts.reverse();
            }
            pts.extend((1..=8).map(|t| t as f32 / 8.0).map(|t| [x + (a + turn * t).cos() * mix(r, q, t), z + (a + turn * t).sin() * mix(r, q, t)]));
            *pts = eased(pts);
            if front {
                pts.reverse();
            }
        }
    }
    out
}

/// Wheel tracks that meet end to end are one track, streets too if they go
/// straight on, and a short jog in a track is driven straight; or the seam shows.
fn through(mut lines: Vec<(Vec<[f32; 2]>, f32)>) -> Vec<(Vec<[f32; 2]>, f32)> {
    let far = |a: [f32; 2], b: [f32; 2]| (b[0] - a[0]).hypot(b[1] - a[1]);
    let dirt = |w: f32| w < 5.6;
    let turn = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| {
        let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
        (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1])
    };
    let mut i = 0;
    while i < lines.len() {
        let mut met = None;
        for front in [false, true] {
            // The end and the point before it.
            let tip = |l: &[[f32; 2]], front: bool| if front { (l[0], l[1]) } else { (l[l.len() - 1], l[l.len() - 2]) };
            let (l, w) = &lines[i];
            let (p, q) = tip(l, front);
            let ends = |l: &[[f32; 2]]| [l[0], l[l.len() - 1]].into_iter().filter(|e| far(*e, p) < 2.0).count();
            let here: Vec<usize> = (0..lines.len()).filter(|&j| j != i && ends(&lines[j].0) > 0).collect();
            if let [j] = here[..] {
                let (o, v) = &lines[j];
                let on = turn(q, p, tip(o, far(o[0], p) < 2.0).1);
                if ends(o) + ends(l) == 2 && (dirt(*w) && dirt(*v) || w == v && on.abs() < 0.6) {
                    met = met.or(Some((front, j, p)));
                }
            }
        }
        let Some((front, j, p)) = met else {
            i += 1;
            continue;
        };
        let (mut on, w) = lines[j].clone();
        if far(on[0], p) >= 2.0 {
            on.reverse();
        }
        let line = &mut lines[i];
        if front {
            line.0.reverse();
        }
        line.0.extend(&on[1..]);
        line.1 = line.1.max(w);
        lines.remove(j);
        i -= usize::from(j < i);
    }
    for (l, _) in lines.iter_mut().filter(|l| dirt(l.1)) {
        let mut k = 1;
        while k + 2 < l.len() {
            let (s, e) = (turn(l[k - 1], l[k], l[k + 1]), turn(l[k], l[k + 1], l[k + 2]));
            if far(l[k], l[k + 1]) < 10.0 && s * e < 0.0 && s.abs().min(e.abs()) > 0.35 {
                l[k] = [0, 1].map(|c| (l[k][c] + l[k + 1][c]) * 0.5);
                l.remove(k + 1);
            }
            k += 1;
        }
    }
    lines
}

/// The same with loose street ends tidied up: one that stops a few metres short
/// of the street straight ahead runs on into it, over open ground only, and one
/// that sticks out a little past a crossing stops there.
pub fn joined(id: &str, w: &World) -> Vec<Road> {
    let mut roads = roads(id);
    let street = |r: &Road| (0.5..1.5).contains(&r.kind);
    for k in 0..roads.len() {
        for front in [true, false] {
            let r = &roads[k];
            let n = r.pts.len();
            if !street(r) || n < 2 || r.pts[0] == r.pts[n - 1] {
                continue;
            }
            let (a, b) = if front { (r.pts[1], r.pts[0]) } else { (r.pts[n - 2], r.pts[n - 1]) };
            let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(0.01);
            let d = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
            let on = |t: f32| [b[0] + d[0] * t, b[1] + d[1] * t];
            let others = || roads.iter().enumerate().filter(|o| o.0 != k && street(o.1)).map(|o| o.1);
            let deep = |t: f32, k: f32| others().any(|o| o.edge(on(t)[0], on(t)[1]) > k * o.half - 0.8);
            if roads.iter().enumerate().any(|(i, o)| i != k && o.kind > 0.0 && o.edge(b[0], b[1]) > -1.0) {
                continue;
            }
            let steps = || (1..=18).map(|t| t as f32);
            let half = r.half;
            let open = |t: f32| {
                [-half, 0.0, half].into_iter().all(|s| {
                    let (x, z) = (on(t)[0] - d[1] * s, on(t)[1] + d[0] * s);
                    let y = w.height(x, z);
                    y > 0.6
                        && (w.height(x + d[0], z + d[1]) - y).abs() < 0.6
                        && !w.decks.iter().any(|d| d.at(x, z).is_some())
                        && !w.civ.iter().any(|c| {
                            let (dx, dz) = (x - c.x, z - c.z);
                            let (sn, co) = (-c.rot).sin_cos();
                            ((dx * co - dz * sn).abs() - c.w * 0.5).max((dx * sn + dz * co).abs() - c.d * 0.5) < 1.0
                        })
                }) && !w.trees.iter().any(|(_, p)| (p.x - on(t)[0]).hypot(p.z - on(t)[1]) < half + 1.5)
                    && !w.keepouts.iter().any(|k| (k.0 - on(t)[0]).hypot(k.1 - on(t)[1]) < k.2 + half)
            };
            // Where it would reach the kerb, and the middle, of the next one.
            let kerb = steps().take(12).find(|&t| deep(t, 0.0)).filter(|&k| steps().take_while(|t| *t <= k).all(open));
            let on_to = kerb.and_then(|k| steps().find(|&t| t >= k && deep(t, 1.0)));
            // Or the middle of the one it has just crossed, unless a bridge follows.
            let back = || {
                let bridge = steps().any(|t| w.decks.iter().any(|d| d.at(on(t)[0], on(t)[1]).is_some()));
                let past = !bridge && steps().take(10).any(|t| deep(-t, 0.0));
                steps().find(|&t| past && deep(-t, 1.0) && r.edge(on(-t)[0], on(-t)[1]) > half - 0.5).map(|t| -t)
            };
            let Some(t) = on_to.or_else(back) else { continue };
            let p = on(t);
            let pts = &mut roads[k].pts;
            if front {
                pts.reverse();
            }
            while t < 0.0 && pts.len() > 1 && pts.last().is_some_and(|q| (q[0] - b[0]).hypot(q[1] - b[1]) < -t) {
                pts.pop();
            }
            pts.push(p);
            if front {
                pts.reverse();
            }
        }
    }
    roads
}

/// Every bridge lands on a stretch of road its own width: onto the road that
/// meets it, on to an oil site straight ahead, or just clear of the ramp.
fn approaches(m: &Value, roads: &[Road]) -> Vec<Road> {
    let sym = m["sym"].as_u64().unwrap_or(1).max(1);
    let xz = |p: &Value| Some([p[0].as_f64()? as f32, p[1].as_f64()? as f32]);
    let mut out = Vec::new();
    for (part, turns) in [(&m["sector"], sym), (&m["center"], 1)] {
        for k in 0..turns {
            let (s, c) = (k as f32 / turns as f32 * std::f32::consts::TAU).sin_cos();
            let turn = |p: [f32; 2]| [p[0] * c - p[1] * s, p[0] * s + p[1] * c];
            for b in part["bridges"].as_array().into_iter().flatten() {
                let (Some(a), Some(z), Some(w)) = (xz(&b["pts"][0]), xz(&b["pts"][1]), b["w"].as_f64()) else { continue };
                for (from, at) in [(z, a), (a, z)] {
                    let (from, at) = (turn(from), turn(at));
                    let l = (at[0] - from[0]).hypot(at[1] - from[1]).max(0.01);
                    let d = [(at[0] - from[0]) / l, (at[1] - from[1]) / l];
                    let gap = |p: [f32; 2]| (p[0] - at[0]).hypot(p[1] - at[1]);
                    let back = [at[0] - d[0] * 2.0, at[1] - d[1] * 2.0];
                    let met = roads.iter().find_map(|r| {
                        let n = r.pts.len();
                        if gap(r.pts[0]) < 4.0 {
                            r.pts.iter().copied().find(|p| gap(*p) > 8.0)
                        } else if gap(r.pts[n - 1]) < 4.0 {
                            r.pts.iter().rev().copied().find(|p| gap(*p) > 8.0)
                        } else {
                            None
                        }
                    });
                    let oil = ["refineries", "derricks"].iter().flat_map(|k| part[*k].as_array().into_iter().chain(m["center"][*k].as_array()).flatten()).filter_map(xz).map(turn).filter(|p| gap(*p) < 45.0 && (p[0] - at[0]) * d[0] + (p[1] - at[1]) * d[1] > gap(*p) * 0.85).min_by(|p, q| gap(*p).total_cmp(&gap(*q)));
                    let on = [at[0] + d[0] * 13.0, at[1] + d[1] * 13.0];
                    out.push(Road { pts: eased(&[back, met.or(oil).unwrap_or(on)]), half: w as f32 / 2.0 - 0.3, kind: 1.0 });
                }
            }
        }
    }
    out
}

/// Paving wears out this far from a starting HQ: that ground gets built on.
pub const YARD: f32 = 41.0;

fn yards(m: &Value) -> Vec<[f32; 2]> {
    spots(m, "starts")
}

/// The colour a map's roads come out in, on ground of the colour `earth`; as in land.wgsl.
pub fn asphalt(w: &World, look: &crate::looks::Look, earth: [f32; 3]) -> [f32; 3] {
    let tar: [f32; 3] = std::array::from_fn(|i| crate::assets3d::srgb_to_linear(w.info["layerColors"][4][i].as_f64().unwrap_or(128.0) as f32 / 255.0) * look.layers[4][i]);
    let lum = |c: [f32; 3]| c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722;
    let warm = |k: [f32; 3]| std::array::from_fn(|i| tar[i] * k[i] * 0.95);
    match crate::weather::Cover::of(look) {
        crate::weather::Cover::Sand => {
            let c = warm([1.36, 1.12, 0.86]);
            let l = lum(c);
            std::array::from_fn(|i| mix(mix(l, earth[i] * l / lum(earth).max(0.01), 0.55) * 2.1, earth[i], 0.16))
        }
        crate::weather::Cover::Snow => {
            let c: [f32; 3] = warm([1.1, 1.04, 0.96]);
            std::array::from_fn(|i| mix(c[i], earth[i] * [0.78, 0.83, 0.9][i], 0.2))
        }
        _ => warm([1.18, 1.08, 0.94]),
    }
}

/// Asphalt from the end of a bridge a little way along the track that leads to it.
fn bridge_heads(roads: &[Road], w: &World) -> Vec<Road> {
    let mut out = Vec::new();
    for d in &w.decks {
        for (at, o) in [(d.a, -1.0), ((d.a.0 + d.dir.0 * d.len, d.a.1 + d.dir.1 * d.len), 1.0)] {
            let on = |s: f32| [at.0 + d.dir.0 * o * s, at.1 + d.dir.1 * o * s];
            let p = on(crate::assets3d::RAMP + 4.0);
            if roads.iter().any(|r| r.kind >= 0.0 && r.edge(p[0], p[1]) > -1.0) {
                continue;
            }
            let Some(r) = roads.iter().filter(|r| r.edge(p[0], p[1]) > -3.0).max_by(|a, b| a.edge(p[0], p[1]).total_cmp(&b.edge(p[0], p[1]))) else { continue };
            // Along the track, whichever way it bends.
            let mut line: Vec<[f32; 2]> = Vec::new();
            for q in r.pts.windows(2) {
                let n = (q[1][0] - q[0][0]).hypot(q[1][1] - q[0][1]).ceil().max(1.0) as usize;
                line.extend((0..n).map(|k| k as f32 / n as f32).map(|t| [mix(q[0][0], q[1][0], t), mix(q[0][1], q[1][1], t)]));
            }
            line.extend(r.pts.last());
            let far = |q: &[f32; 2]| (q[0] - p[0]).hypot(q[1] - p[1]);
            let Some(at) = (0..line.len()).min_by(|&a, &b| far(&line[a]).total_cmp(&far(&line[b]))) else { continue };
            let ahead = |q: &[f32; 2]| ((q[0] - p[0]) * d.dir.0 + (q[1] - p[1]) * d.dir.1) * o;
            if line.get(at + 3).map_or(-1.0, ahead) < at.checked_sub(3).map_or(-1.0, |k| ahead(&line[k])) {
                line.truncate(at + 1);
                line.reverse();
            } else {
                line.drain(..at);
            }
            let mut pts = vec![on(2.0), on(crate::assets3d::RAMP + 2.0)];
            // Right through where the track soon comes to another bridge.
            let through = (12..70).contains(&line.len()) && line.last().is_some_and(|q| w.decks.iter().any(|b| [0.0, b.len].iter().any(|s| (b.a.0 + b.dir.0 * s - q[0]).hypot(b.a.1 + b.dir.1 * s - q[1]) < 18.0)));
            pts.extend(line.iter().take(if through { line.len() - 3 } else { 25 }).skip(6).step_by(6));
            pts.extend(line.last().filter(|_| through));
            out.push(Road { pts: eased(&pts), half: (d.half - 0.9).min(3.6), kind: 0.5 });
        }
    }
    out
}

/// A track from every farmyard of a map to the nearest road.
fn farm_tracks(m: &Value, roads: &[Road]) -> Vec<Road> {
    let foot = |p: [f32; 2], s: &[[f32; 2]]| {
        let (dx, dz) = (s[1][0] - s[0][0], s[1][1] - s[0][1]);
        let t = (((p[0] - s[0][0]) * dx + (p[1] - s[0][1]) * dz) / (dx * dx + dz * dz).max(1e-4)).clamp(0.0, 1.0);
        [s[0][0] + dx * t, s[0][1] + dz * t]
    };
    let track = |p: [f32; 2]| {
        let far = |q: &[f32; 2]| (q[0] - p[0]).hypot(q[1] - p[1]);
        let to = roads.iter().flat_map(|r| r.pts.windows(2)).map(|s| foot(p, s)).min_by(|a, b| far(a).total_cmp(&far(b)))?;
        let d = [(to[0] - p[0]) / far(&to).max(0.01), (to[1] - p[1]) / far(&to).max(0.01)];
        // A little bent: nobody drives a farm track with a ruler.
        let mid = [(p[0] + to[0]) * 0.5 - d[1] * 2.6, (p[1] + to[1]) * 0.5 + d[0] * 2.6];
        (far(&to) > 12.0 && far(&to) < 60.0).then(|| Road { pts: eased(&[[p[0] + d[0] * 3.0, p[1] + d[1] * 3.0], mid, to]), half: 1.9, kind: -1.0 })
    };
    spots(m, "yards").into_iter().filter_map(track).collect()
}

/// Where a map has something of this kind, in every sector.
pub fn spots(m: &Value, kind: &str) -> Vec<[f32; 2]> {
    let sym = m["sym"].as_u64().unwrap_or(1).max(1);
    let own: Vec<[f32; 2]> = m["sector"][kind].as_array().into_iter().flatten().filter_map(|p| Some([p[0].as_f64()? as f32, p[1].as_f64()? as f32])).collect();
    (0..sym)
        .map(|k| (k as f32 / sym as f32 * std::f32::consts::TAU).sin_cos())
        .flat_map(|(s, c)| own.iter().map(move |p| [p[0] * c - p[1] * s, p[0] * s + p[1] * c]))
        .collect()
}

/// Takes the paving out of the painted ground in the starting bases too, so
/// lamps and guardrails don't line a road that isn't there.
pub fn bare_yards(id: &str, splat: &mut [u8], size: usize, half: f32) {
    let Some(m) = crate::cat::maps().into_iter().find(|m| m["id"].as_str() == Some(id)) else { return };
    let runways: Vec<Road> = roads(id).into_iter().filter(|r| r.kind > 1.5).collect();
    let px = half * 2.0 / size as f32;
    let cell = |v: f32| ((v + half) / px).clamp(0.0, size as f32 - 1.0) as usize;
    for y in yards(&m) {
        for iz in cell(y[1] - YARD)..=cell(y[1] + YARD) {
            for ix in cell(y[0] - YARD)..=cell(y[0] + YARD) {
                let (x, z) = ((ix as f32 + 0.5) * px - half, (iz as f32 + 0.5) * px - half);
                if runways.iter().any(|r| r.edge(x, z) > -3.0) {
                    continue;
                }
                let road = &mut splat[(iz * size + ix) * 4 + 2];
                *road = (f32::from(*road) * sstep(YARD - 3.0, YARD, (x - y[0]).hypot(z - y[1]))) as u8;
            }
        }
    }
}

/// Kerbed islands of the roundabouts: where an oil site stands on a paved road, with their radius.
fn islands(m: &Value, roads: &[Road]) -> Vec<[f32; 3]> {
    let sym = m["sym"].as_u64().unwrap_or(1).max(1);
    let mut out = Vec::new();
    for (part, turns) in [("sector", sym), ("center", 1)] {
        for (key, r) in [("derricks", 3.9), ("refineries", 8.8)] {
            for p in m[part][key].as_array().into_iter().flatten() {
                let (Some(x), Some(z)) = (p[0].as_f64(), p[1].as_f64()) else { continue };
                for k in 0..turns {
                    let (s, c) = (k as f32 / turns as f32 * std::f32::consts::TAU).sin_cos();
                    let (x, z) = (x as f32 * c - z as f32 * s, x as f32 * s + z as f32 * c);
                    if roads.iter().any(|q| q.kind > 0.0 && q.kind < 2.0 && q.edge(x, z) > 1.0) {
                        out.push([x, z, r]);
                    }
                }
            }
        }
    }
    out
}

pub fn roundabouts(id: &str) -> Vec<[f32; 3]> {
    let Some(m) = crate::cat::maps().into_iter().find(|m| m["id"].as_str() == Some(id)) else { return Vec::new() };
    islands(&m, &roads(id))
}

/// Corners cut to short curves, never far from the line the simulation knows.
fn eased(p: &[[f32; 2]]) -> Vec<[f32; 2]> {
    if p.len() < 3 {
        return p.to_vec();
    }
    let len = |a: [f32; 2], b: [f32; 2]| (b[0] - a[0]).hypot(b[1] - a[1]);
    let to = |a: [f32; 2], b: [f32; 2], d: f32| {
        let t = d / len(a, b).max(0.01);
        [mix(a[0], b[0], t), mix(a[1], b[1], t)]
    };
    let mut out = vec![p[0]];
    for i in 1..p.len() - 1 {
        let (a, b, c) = (p[i - 1], p[i], p[i + 1]);
        let turn = {
            let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
            (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]).abs()
        };
        // The curve's middle strays d * tan(turn / 4) / 2 or so: under 1.2 m.
        let d = (2.4 / (turn / 4.0).tan().max(0.05)).min(len(a, b) * 0.45).min(len(b, c) * 0.45).min(22.0);
        let (s, e) = (to(b, a, d), to(b, c, d));
        let n = (d / 2.0).ceil().clamp(2.0, 9.0) as usize;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            out.push([0, 1].map(|j| (1.0 - t) * (1.0 - t) * s[j] + 2.0 * t * (1.0 - t) * b[j] + t * t * e[j]));
        }
    }
    out.push(p[p.len() - 1]);
    out
}

const FAR: f32 = -40.0;
/// Metres of ground beside a street that still belong to it.
const SHOULDER: f32 = 2.2;

#[derive(Clone, Copy)]
struct OnRoad {
    e: f32,
    rank: f32,
    lat: f32,
    along: f32,
    kind: f32,
    road: u16,
    /// Edge distance of the next best other road, and whether it is dirt.
    other: f32,
    other_dirt: bool,
    /// Which way each of the two runs.
    way: [f32; 2],
    other_way: [f32; 2],
    /// Edge distances if both ran on past their ends.
    line: f32,
    other_line: f32,
    /// Edge distance of the nearest asphalt.
    hard: f32,
    /// People cross here.
    cross: bool,
    /// How far the asphalt has worn away, 0 to 1.
    gone: f32,
    /// The nearest track: edge distance, and which way across it.
    rut: [f32; 2],
}

/// Where two roads of different width meet end to end, the narrow one takes the
/// width of the other over this many metres.
const TAPER: f32 = 18.0;

/// A road leaves a bridge as wide as the deck and is its own width again this far on.
const FLARE: f32 = 13.0;

/// Where a road ends, and which way it points there.
fn end(r: &Road, front: bool) -> ([f32; 2], [f32; 2]) {
    let n = r.pts.len();
    let (a, b) = if front { (r.pts[1], r.pts[0]) } else { (r.pts[n - 2], r.pts[n - 1]) };
    let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(0.01);
    (b, [(b[0] - a[0]) / l, (b[1] - a[1]) / l])
}

/// What each end of each road widens by, and the road it runs on into.
fn tapers(list: &[Road]) -> Vec<[Option<(usize, f32)>; 2]> {
    let paved = |r: &Road| (0.0..1.5).contains(&r.kind) && r.pts.len() > 1;
    list.iter()
        .enumerate()
        .map(|(k, r)| {
            [true, false].map(|front| {
                if !paved(r) {
                    return None;
                }
                let (p, d) = end(r, front);
                let near = |o: &&(usize, &Road)| o.0 != k && paved(o.1) && o.1.edge(p[0], p[1]) > 0.5;
                let met: Vec<_> = list.iter().enumerate().collect::<Vec<_>>().iter().filter(near).copied().collect();
                let [(j, o)] = met[..] else { return None };
                let on = [true, false].map(|f| end(o, f)).into_iter().any(|(q, e)| (q[0] - p[0]).hypot(q[1] - p[1]) < 2.5 && e[0] * d[0] + e[1] * d[1] < -0.8);
                on.then_some((j, (o.half - r.half).max(0.0)))
            })
        })
        .collect()
}

fn rank_of(r: &Road, e: f32) -> f32 {
    e + r.kind.min(1.0) * 0.7 + if r.kind > 0.0 && e > -SHOULDER { 50.0 } else { 0.0 }
}

fn road_field(list: &[Road], size: usize, half: f32) -> Vec<OnRoad> {
    let mut f = vec![OnRoad { e: FAR, rank: FAR, lat: 20.0, along: 0.0, kind: 0.0, road: u16::MAX, other: FAR, other_dirt: false, way: [0.0; 2], other_way: [0.0; 2], line: FAR, other_line: FAR, hard: FAR, cross: false, gone: 0.0, rut: [FAR, 0.0] }; size * size];
    let ts = half * 2.0 / size as f32;
    let tapers = tapers(list);
    let runs_on = |a: u16, b: usize| tapers.get(a as usize).is_some_and(|t| t.iter().flatten().any(|t| t.0 == b));
    for (ri, r) in list.iter().enumerate() {
        let mut run = 0.0;
        let last = r.pts.len().saturating_sub(2);
        let long: f32 = r.pts.windows(2).map(|s| (s[1][0] - s[0][0]).hypot(s[1][1] - s[0][1])).sum();
        let more = |at: f32| {
            let [a, b] = tapers[ri].map(|t| t.map_or(0.0, |t| t.1));
            (a * sstep(TAPER, 0.0, at)).max(b * sstep(TAPER, 0.0, long - at))
        };
        let most = more(0.0).max(more(long));
        for (si, s) in r.pts.windows(2).enumerate() {
            let ([ax, az], [bx, bz]) = (s[0], s[1]);
            let l = (bx - ax).hypot(bz - az);
            if l < 0.001 {
                continue;
            }
            let (dx, dz) = ((bx - ax) / l, (bz - az) / l);
            let reach = r.half + most + 9.0;
            let cell = |v: f32| ((v + half) / ts).clamp(0.0, size as f32 - 1.0) as usize;
            for iz in cell(az.min(bz) - reach)..=cell(az.max(bz) + reach) {
                for ix in cell(ax.min(bx) - reach)..=cell(ax.max(bx) + reach) {
                    let (px, pz) = ((ix as f32 + 0.5) * ts - half - ax, (iz as f32 + 0.5) * ts - half - az);
                    let t = (px * dx + pz * dz).clamp(0.0, l);
                    let d = (px - dx * t).hypot(pz - dz * t);
                    let half = r.half + if most > 0.0 { more(run + t) } else { 0.0 };
                    let e = half - d;
                    if e < -9.0 {
                        continue;
                    }
                    let past_end = (si == 0 && t <= 0.0) || (si == last && t >= l);
                    let line = if past_end { half - (px * dz - pz * dx).abs() } else { e };
                    let c = &mut f[iz * size + ix];
                    if r.kind < 0.0 && e > c.rut[0] {
                        c.rut = [e, d.copysign(px * dz - pz * dx)];
                    }
                    // One road running on in another is no crossing.
                    if c.road != u16::MAX && runs_on(c.road, ri) {
                        if rank_of(r, e) > c.rank {
                            (c.e, c.rank, c.lat, c.along, c.kind, c.road, c.way, c.line) = (e, rank_of(r, e), d.copysign(px * dz - pz * dx), run + t, r.kind, ri as u16, [dx, dz], line);
                        }
                        if r.kind > 0.0 {
                            c.hard = c.hard.max(e);
                        }
                        continue;
                    }
                    // Asphalt lies over dirt where they meet, out to its shoulder.
                    let rank = rank_of(r, e);
                    if r.kind > 0.0 {
                        c.hard = c.hard.max(e);
                    }
                    if c.road == ri as u16 {
                        if e > c.e {
                            if rank > 40.0 && c.other_dirt {
                                (c.other, c.other_line) = (FAR, FAR);
                            }
                            (c.e, c.rank) = (e, rank);
                            c.lat = d.copysign(px * dz - pz * dx);
                            c.along = run + t;
                            (c.way, c.line) = ([dx, dz], line);
                        }
                    } else if rank > c.rank {
                        // Dirt never widens the asphalt it runs up to.
                        let counts = |dirt: bool| rank < 40.0 || !dirt;
                        let (other, other_way, other_line, other_dirt) = if counts(c.kind < 0.0) && (c.e > c.other || !counts(c.other_dirt)) {
                            (c.e, c.way, c.line, c.kind < 0.0)
                        } else if counts(c.other_dirt) {
                            (c.other, c.other_way, c.other_line, c.other_dirt)
                        } else {
                            (FAR, [0.0; 2], FAR, false)
                        };
                        *c = OnRoad { e, rank, lat: d.copysign(px * dz - pz * dx), along: run + t, kind: r.kind, road: ri as u16, other, other_dirt, way: [dx, dz], other_way, line, other_line, hard: c.hard, cross: false, gone: 0.0, rut: c.rut };
                    } else if e > c.other && (c.rank < 40.0 || r.kind > 0.0) {
                        (c.other, c.other_way, c.other_line, c.other_dirt) = (e, [dx, dz], line, r.kind < 0.0);
                    }
                }
            }
            run += l;
        }
    }
    f
}

/* ---------- the bake ---------- */

pub fn half_float(x: f32) -> u16 {
    let b = x.to_bits();
    let s = (b >> 16 & 0x8000) as u16;
    let e = (b >> 23 & 255) as i32 - 112;
    if e <= 0 {
        return s;
    }
    s | (((e.min(30) as u32) << 10) as u16 | (b >> 13 & 0x3ff) as u16)
}

const WIND: [f32; 2] = [-0.872, -0.49];

/// Yards of heavy industry (`works` in src/maps.js: [x, z, radius]), and the
/// height their ground ends at: the rim of the pit they lie in.
pub struct Works {
    spots: Vec<[f32; 3]>,
    top: f32,
}

pub fn works(id: &str) -> Works {
    let m = crate::cat::map(id);
    Works {
        spots: zones(id, "works"),
        top: m.and_then(|m| m["table"].as_f64()).unwrap_or(0.0) as f32 + 1.4,
    }
}

/// High ground that is half bare rock (`crags` in src/maps.js: [x, z, radius]):
/// how much a place belongs to its top, how far the rock is through there, and
/// how much it is part of it at all, walls and foot included.
pub fn crag(spots: &[[f32; 3]], w: &World, x: f32, z: f32) -> (f32, f32, f32) {
    let d = spots.iter().map(|k| (x - k[0]).hypot(z - k[1]) - k[2]).fold(99.0, f32::min);
    let all = sstep(6.0, -4.0, d);
    if all <= 0.0 {
        return (0.0, 0.0, 0.0);
    }
    let k = all * sstep(7.5, 9.5, w.height(x, z));
    let n = crate::dressing::vnoise(x / 15.0, z / 15.0, 701) * 0.62 + crate::dressing::vnoise(x / 5.5, z / 5.5, 702) * 0.38;
    (k, k * sstep(0.46, 0.58, n), all)
}

pub fn zones(id: &str, key: &str) -> Vec<[f32; 3]> {
    crate::cat::map(id).and_then(|m| m[key].as_array()).into_iter().flatten().map(|v| [0, 1, 2].map(|i| v[i].as_f64().unwrap_or(0.0) as f32)).collect()
}

impl Works {
    pub fn at(&self, w: &World, x: f32, z: f32) -> bool {
        self.spots.iter().any(|k| (x - k[0]).hypot(z - k[1]) < k[2] + 12.0) && w.height(x, z) < self.top - 0.8
    }
}

/// What a house stands on.
#[derive(Clone, Copy, PartialEq)]
enum Foot {
    Slab,
    Curb,
    Earth,
}

pub fn bake(id: &str, w: &World, look: &Look) -> Land {
    let t0 = std::time::Instant::now();
    let biome = w.info["biome"].as_str().unwrap_or("temperate");
    let (desert, winter, tropical) = (biome == "desert", biome == "winter", biome == "tropical");
    // Meadows; a city at night keeps its worn parks.
    let green = !desert && !winter && !tropical && look.night == 0.0;
    let temperate = green && biome == "temperate";
    let no = Noise::new();
    let inland = !w.sea && !winter;
    let half = w.half;
    let sp = w.splat_size as usize;
    let chan = |c: usize| Grid { n: sp, half, v: w.splat.iter().skip(c).step_by(4).map(|&b| f32::from(b) / 255.0).collect() };
    let (alt, rock, pad) = (chan(0), chan(1), chan(3));
    // The export leaves none under a road: there lies what lies beside it.
    let alt = {
        let road = chan(2);
        let (mut by, mut open) = (alt.v.clone(), road.v.clone());
        for (b, o) in by.iter_mut().zip(&mut open) {
            *o = 1.0 - *o;
            *b *= *o;
        }
        let r = (6.0 * sp as f32 / (half * 2.0)).round().max(1.0) as usize;
        let (by, open) = (Grid { n: sp, half, v: by }.blurred(r), Grid { n: sp, half, v: open }.blurred(r));
        let v = (0..alt.v.len()).map(|i| mix(alt.v[i], by.v[i] / open.v[i].max(0.05), road.v[i])).collect();
        Grid { n: sp, half, v }
    };
    // Without the small patches: calm ground reads better from above.
    let cells = |m: f32| (m * sp as f32 / (half * 2.0)).round().max(1.0) as usize;
    let (alt_soft, pad_soft) = (alt.blurred(cells(2.5)), pad.blurred(cells(1.0)));
    let near_rock = rock.blurred((5.0 * sp as f32 / (half * 2.0)) as usize);
    let hg = Grid { n: w.n, half, v: (0..w.n * w.n).map(|i| w.height((i % w.n) as f32 * 2.0 + 1.0 - half, (i / w.n) as f32 * 2.0 + 1.0 - half)).collect() };
    let (h4, h11) = (hg.blurred(2), hg.blurred(6));
    // The same over the water of a canal, where there is one.
    let over = Grid { n: w.n, half, v: (0..w.n * w.n).map(|i| { let (x, z) = ((i % w.n) as f32 * 2.0 + 1.0 - half, (i / w.n) as f32 * 2.0 + 1.0 - half); hg.v[i] - w.still(x, z) }).collect() };
    // Close to inland water.
    let pond = Grid { n: w.n, half, v: over.v.iter().enumerate().map(|(i, &h)| f32::from(h < 0.1 && (inland || hg.v[i] > h + 0.5))).collect() };
    // The grass is greener some way out from the water, and among trees.
    let moist = pond.blurred(8);
    let mut wood = Grid { n: w.n, half, v: vec![0.0; w.n * w.n] };
    for t in &w.trees {
        let c = |v: f32| (((v + half) * 0.5) as usize).min(w.n - 1);
        wood.v[c(t.1.z) * w.n + c(t.1.x)] += 1.0;
    }
    let wood = wood.blurred(5);
    let pond = pond.blurred(3);
    let pond = Grid { v: pond.v.iter().map(|&v| sstep(0.01, 0.09, v)).collect(), ..pond };
    let flow = runoff(w, &no);
    let mut list = joined(id, w);
    list.extend(bridge_heads(&list, w));
    let list = list;
    let fields = crate::roadside::fields(w, &list);
    let paths = paths(w, &list);
    let country = crate::roadside::Country::new(w, &list, &fields);
    // Past the border the land goes on as its own mirror image.
    let inn = |x: f32, z: f32| {
        let m = |v: f32| if v.abs() > half { v.signum() * 2.0 * half - v } else { v };
        if w.sea { past(half, x, z) } else { (m(x), m(z)) }
    };
    let trodden = |x: f32, z: f32| {
        let near = |p: &&([f32; 2], [f32; 2])| (x - p.0[0].min(p.1[0]) > -3.0) && (x - p.0[0].max(p.1[0]) < 3.0) && (z - p.0[1].min(p.1[1]) > -3.0) && (z - p.0[1].max(p.1[1]) < 3.0);
        let d = paths.iter().filter(near).map(|p| seg(x, z, p.0, p.1)).fold(9.0, f32::min);
        sstep(1.7, 0.2, d + (no.at(x / 2.6, z / 2.6, 28) - 0.5) * 0.4)
    };
    // On maps of two levels the low ground and the high have a colour each, so
    // that a slope shows from any height: how far up a place is, 0 to 1.
    let (floor, upper) = {
        let mut dry: Vec<f32> = hg.v.iter().copied().filter(|h| *h > 0.6).collect();
        dry.sort_unstable_by(f32::total_cmp);
        let q = |k: f32| dry.get((dry.len() as f32 * k) as usize).copied().unwrap_or(0.0);
        (q(0.1), q(0.78))
    };
    let tiers = sstep(3.5, 6.5, upper - floor);
    let tier = |h: f32, wob: f32| sstep(mix(floor, upper, 0.25), mix(floor, upper, 0.75), h + wob);
    // A dried-up lake on the floor of a desert: salt, thinner towards its rim.
    let salty = crate::cat::map(id).is_some_and(|m| m["salt"].as_bool() == Some(true));
    let salt = |x: f32, z: f32| {
        if !salty {
            return 0.0;
        }
        let h = w.height(x, z);
        let rim = (no.fbm(x / 34.0, z / 34.0, 171) - 0.5) * 4.2 + (no.fbm(x / 8.0, z / 8.0, 175) - 0.5) * 1.6;
        sstep(4.4, 2.6, h + rim) * sstep(0.8, 1.7, h + rim * 0.2)
    };
    // The floor of a works: cinder and trodden slag up to the rim of its pit,
    // and no street on it as a town would have one.
    let pit = works(id);
    let pumps = crate::cat::map(id).filter(|_| !pit.spots.is_empty()).map_or(Vec::new(), |m| spots(&m, "derricks"));
    let crags = zones(id, "crags");
    // How much cinder, and how black with soot and oil.
    let cinder = |x: f32, z: f32| -> (f32, f32) {
        pit.spots.iter().fold((0.0f32, 0.0f32), |a, k| {
            let d = (x - k[0]).hypot(z - k[1]);
            if d > k[2] + 22.0 {
                return a;
            }
            let wob = (no.fbm(x / 19.0, z / 19.0, 181) - 0.5) * 2.0;
            let low = sstep(pit.top, pit.top - 2.2, w.height(x, z) + wob * 1.2);
            (a.0.max(low * sstep(k[2] + 20.0, k[2] + 8.0, d + wob * 9.0)), a.1.max(sstep(25.0, 11.0, d + wob * 7.0)))
        })
    };
    // Tilled ground: how much, and which way along and across its rows.
    let tilled = |x: f32, z: f32| {
        fields.iter().map(|f| (sstep(-0.2, 2.4, f.at(x, z).2), f)).find(|k| k.0 > 0.0)
    };

    let ld = half + MARGIN;
    let ts = if half > 300.0 { 1.0 } else { 0.5 };
    let size = (ld * 2.0 / ts) as usize;
    // Farm tracks are only drawn; they lie under every real road.
    let mut drawn = list;
    drawn.extend(country.lines.iter().filter(|l| l.1 == crate::roadside::Line::Track).map(|l| Road { pts: l.0.iter().step_by(3).chain(l.0.last()).copied().collect(), half: 1.35, kind: -0.9 }));
    let list = drawn;
    let mut field = road_field(&list, size, ld);
    // Streets end where something ploughed them up.
    let scars = crate::scars::of(id);
    for (i, c) in field.iter_mut().enumerate().filter(|(_, c)| !scars.is_empty() && c.road != u16::MAX) {
        let (x, z) = ((i % size) as f32 * ts - ld, (i / size) as f32 * ts - ld);
        let d = scars.iter().map(|s| s.broken(x, z)).fold(99.0, f32::min);
        // What was thrown out lies over the streets as well.
        if c.kind > 0.0 {
            c.gone = scars.iter().map(|s| s.ground(x, z)[3] * 0.7).fold(c.gone, f32::max);
        }
        if d < 5.0 {
            // No line is painted along the break.
            if c.kind > 0.0 {
                c.kind *= sstep(1.6, 4.0, d);
                c.gone = c.gone.max(0.55 * sstep(3.0, 0.0, d));
            }
            (c.e, c.other, c.hard, c.rut[0], c.line, c.other_line) = (c.e.min(d), c.other.min(d), c.hard.min(d), c.rut[0].min(d), c.line.min(d), c.other_line.min(d));
        }
    }
    for (i, c) in field.iter_mut().enumerate().filter(|(_, c)| c.kind >= 0.5 && c.kind < 1.5 && c.other_line > -5.0) {
        let (x, z) = ((i % size) as f32 * ts - ld, (i / size) as f32 * ts - ld);
        // Bars at a slant would come out ragged.
        let square = (c.way[0] * c.other_way[1] - c.way[1] * c.other_way[0]).abs() > 0.88;
        c.cross = square && !pit.at(w, x, z);
    }
    // Each is there or not as a whole, only where people live on both sides of the
    // street, and the arms of one junction are treated alike.
    let mut bars: Vec<(f32, f32, bool, Vec<usize>)> = Vec::new();
    let mut seen = vec![false; field.len()];
    for i in 0..field.len() {
        if !field[i].cross || seen[i] {
            continue;
        }
        let (mut all, mut n) = (vec![i], 0);
        seen[i] = true;
        while n < all.len() {
            let k = all[n];
            n += 1;
            for q in [k.wrapping_sub(1), k + 1, k.wrapping_sub(size), k + size] {
                if q < field.len() && !seen[q] && field[q].cross && field[q].road == field[k].road {
                    seen[q] = true;
                    all.push(q);
                }
            }
        }
        let mean = |f: fn(usize, usize) -> usize| all.iter().map(|&k| f(k, size) as f32).sum::<f32>() / all.len() as f32 * ts - ld;
        let (x, z, way) = (mean(|k, n| k % n), mean(|k, n| k / n), field[all[all.len() / 2]].way);
        let near = || w.civ.iter().filter(|k| (k.x - x).hypot(k.z - z) < 28.0 && !["fort", "ruin", "silo", "tank", "containers"].iter().any(|n| k.model.contains(n))).map(|k| (k.x - x) * way[1] - (k.z - z) * way[0]);
        bars.push((x, z, near().any(|s| s > 4.0) && near().any(|s| s < -4.0), all));
    }
    for (x, z, _, all) in &bars {
        let arms = || bars.iter().filter(|b| (b.0 - x).hypot(b.1 - z) < 38.0);
        if arms().filter(|b| b.2).count() * 2 < arms().count() {
            all.iter().for_each(|&k| field[k].cross = false);
        }
    }
    // A road that leads nowhere loses its paint, then fades into the ground.
    let far = |p: [f32; 2]| p[0].abs().max(p[1].abs());
    let stops: Vec<[bool; 2]> = list
        .iter()
        .enumerate()
        .map(|(ri, r)| {
            [true, false].map(|front| {
                let (p, d) = end(r, front);
                // Where a track goes on, one that stops at the same place leads no further either.
                let track = list.iter().any(|o| o.kind < 0.0 && o.edge(p[0], p[1]) > -1.5);
                let too = |o: &Road| [true, false].map(|f| end(o, f)).into_iter().any(|(q, e)| (q[0] - p[0]).hypot(q[1] - p[1]) < 2.5 && e[0] * d[0] + e[1] * d[1] > 0.8);
                (0.0..1.5).contains(&r.kind)
                    && r.pts[0] != r.pts[r.pts.len() - 1]
                    && far(p) < half - 2.0
                    && !list.iter().enumerate().any(|(k, o)| k != ri && o.kind > 0.0 && o.edge(p[0], p[1]) > -1.5 && !(track && too(o)))
                    && !w.decks.iter().any(|d| d.at(p[0], p[1]).is_some())
                    && (track || !w.keepouts.iter().any(|k| (k.0 - p[0]).hypot(k.1 - p[1]) < k.2 + 4.0))
            })
        })
        .collect();
    let lengths: Vec<f32> = list.iter().map(|r| r.pts.windows(2).map(|s| (s[1][0] - s[0][0]).hypot(s[1][1] - s[0][1])).sum()).collect();
    // `left`: metres of road to go.
    let fade = |c: &mut OnRoad, left: f32| {
        // It narrows a little, and thins evenly over its whole width.
        c.gone = sstep(10.0, 0.0, left);
        c.e -= c.gone * 1.2;
        c.kind *= sstep(10.0, 15.0, left);
        c.cross &= left > 15.0;
    };
    for c in field.iter_mut().filter(|c| c.road != u16::MAX && c.kind > 0.0) {
        let (stop, l) = (stops[c.road as usize], lengths[c.road as usize]);
        let left = (if stop[0] { c.along } else { 99.0 }).min(if stop[1] { l - c.along } else { 99.0 });
        if left < 15.0 {
            fade(c, left);
        }
    }
    // Where a bridge comes down the road is as wide as its deck, and narrows from there.
    for d in &w.decks {
        for (o, s0) in [(-1.0, 0.0), (1.0, d.len)] {
            let on = |s: f32| [d.a.0 + d.dir.0 * (s0 + o * s), d.a.1 + d.dir.1 * (s0 + o * s)];
            let (foot, p) = (on(crate::assets3d::RAMP), on(crate::assets3d::RAMP + 3.0));
            let Some(ri) = (0..list.len()).filter(|&k| (0.0..1.5).contains(&list[k].kind) && list[k].edge(p[0], p[1]) > -1.0).max_by(|&a, &b| list[a].edge(p[0], p[1]).total_cmp(&list[b].edge(p[0], p[1]))) else { continue };
            // What the road lacks of the deck's width, either side.
            let deck = d.half - 0.5;
            let [l, r] = [-deck, deck].map(|k| -list[ri].edge(foot[0] + d.dir.1 * k, foot[1] - d.dir.0 * k).min(0.0));
            let cell = |v: f32| ((v + ld) / ts).clamp(0.0, size as f32 - 1.0) as usize;
            for iz in cell(foot[1] - 24.0)..=cell(foot[1] + 24.0) {
                for ix in cell(foot[0] - 24.0)..=cell(foot[0] + 24.0) {
                    let (x, z) = ((ix as f32 + 0.5) * ts - ld - foot[0], (iz as f32 + 0.5) * ts - ld - foot[1]);
                    let (s, off) = ((x * d.dir.0 + z * d.dir.1) * o, x * d.dir.1 - z * d.dir.0);
                    let c = &mut field[iz * size + ix];
                    if !(-6.0..FLARE).contains(&s) || c.hard < -9.0 {
                        continue;
                    }
                    let e = c.hard + mix(l, r, sstep(-deck, deck, off)) * sstep(FLARE, 0.0, s);
                    let e = if s < 0.0 { e.min(deck - off.abs()) } else { e };
                    // A track comes up to the new edge on its own ruts.
                    if c.kind < 0.0 && e < 0.0 {
                        c.hard = c.hard.max(e);
                        continue;
                    }
                    if e < c.e && c.kind >= 0.0 {
                        continue;
                    }
                    if c.kind < 0.0 || c.road == u16::MAX {
                        (c.lat, c.road, c.kind, c.along, c.way, c.other) = (off, ri as u16, list[ri].kind, s, [d.dir.0, d.dir.1], FAR);
                    }
                    (c.e, c.hard) = (e, c.hard.max(e));
                }
            }
        }
    }
    // Roads into a base fade to a track.
    if let Some(m) = crate::cat::maps().into_iter().find(|m| m["id"].as_str() == Some(id)) {
        let cell = |v: f32| ((v + ld) / ts).clamp(0.0, size as f32 - 1.0) as usize;
        let far = YARD + 19.0;
        let heads: Vec<_> = w.decks.iter().flat_map(|d| [d.a, (d.a.0 + d.dir.0 * d.len, d.a.1 + d.dir.1 * d.len)]).collect();
        for y in yards(&m) {
            for iz in cell(y[1] - far)..=cell(y[1] + far) {
                for ix in cell(y[0] - far)..=cell(y[0] + far) {
                    let (x, z) = (ix as f32 * ts - ld, iz as f32 * ts - ld);
                    let c = &mut field[iz * size + ix];
                    // Metres out from where the last asphalt gives way.
                    let d = (x - y[0]).hypot(z - y[1]) - YARD + (no.at(x / 6.0, z / 6.0, 61) - 0.5) * 1.2;
                    // Still paved where it comes off a bridge.
                    let d = heads.iter().fold(d, |d, h| d.max(28.0 - (x - h.0).hypot(z - h.1)));
                    if d >= 18.0 || c.kind > 1.5 || c.e < -8.9 {
                        continue;
                    }
                    if d <= 3.0 {
                        c.hard = FAR;
                    }
                    if c.kind < 0.0 {
                        c.kind = mix(-0.75, c.kind, sstep(-6.0, 4.0, d));
                    } else if d > 3.0 {
                        // The ruts of the way in begin on the last of the asphalt.
                        if 1.4 - c.lat.abs() > c.rut[0] {
                            c.rut = [1.4 - c.lat.abs(), c.lat];
                        }
                        fade(c, d - 3.0);
                    } else {
                        c.e = 2.1 - c.lat.abs() - 0.7 * sstep(-4.0, 3.0, d);
                        (c.other, c.gone) = (FAR, 0.0);
                        (c.kind, c.cross) = (-0.75, false);
                    }
                }
            }
        }
    }
    let field = field;
    let at_road = |x: f32, z: f32| {
        let c = |v: f32| ((v + ld) / ts).clamp(0.0, size as f32 - 1.0) as usize;
        let r = &field[c(z) * size + c(x)];
        r.e.max(r.other)
    };
    let at_street = |x: f32, z: f32| {
        let c = |v: f32| ((v + ld) / ts).clamp(0.0, size as f32 - 1.0) as usize;
        let r = &field[c(z) * size + c(x)];
        if r.kind > 0.0 { r.e.max(r.other) } else { FAR }
    };
    // Metres to the nearest house wall, and what it stands on: works ground
    // (docks, depots, tank farms) is poured solid, a house has a footing, and
    // one off by itself where the towns stand in rows only trodden earth.
    let in_rows = crate::cat::map(id).is_some_and(|m| m["rows"].is_number());
    let farms = crate::cat::map(id).map_or(Vec::new(), |m| spots(&m, "yards"));
    let walls: Vec<_> = w.civ.iter().map(|c| {
        let kind = c.model.split(':').nth(2).unwrap_or("");
        // A silo in a green village stands on a farm, not on works.
        let lone = in_rows && pad.at(c.x, c.z) < 0.55 || green && kind == "silo";
        let works = !lone && !farms.iter().any(|p| (p[0] - c.x).hypot(p[1] - c.z) < 12.0) && ["warehouse", "silo", "tank", "containers", "factory", "hangar", "quonset", "freezone", "fuelfarm"].contains(&kind);
        (c.x, c.z, (-c.rot).sin_cos(), c.w * 0.5, c.d * 0.5, if works { Foot::Slab } else if lone { Foot::Earth } else { Foot::Curb })
    }).collect();
    let by_wall = |x: f32, z: f32| {
        walls.iter().filter(|c| (c.0 - x).abs().max((c.1 - z).abs()) < 26.0).map(|&(cx, cz, (s, c), hw, hd, foot)| {
            let (dx, dz) = (x - cx, z - cz);
            let (u, v) = ((dx * c - dz * s).abs() - hw, (dx * s + dz * c).abs() - hd);
            (u.max(0.0).hypot(v.max(0.0)) + u.max(v).min(0.0), foot)
        }).fold((99.0f32, Foot::Curb, 99.0f32), |a, b| {
            let lived = if b.1 == Foot::Earth { a.2 } else { a.2.min(b.0) };
            if b.0 < a.0 { (b.0, b.1, lived) } else { (a.0, a.1, lived) }
        })
    };
    let slope = |x: f32, z: f32| ((w.height(x + 1.0, z) - w.height(x - 1.0, z)) / 2.0).hypot((w.height(x, z + 1.0) - w.height(x, z - 1.0)) / 2.0);
    let wash = |x: f32, z: f32| {
        let (ox, oz) = ((no.at(x / 6.0, z / 6.0, 11) - 0.5) * 4.0, (no.at(x / 6.0, z / 6.0, 12) - 0.5) * 4.0);
        let (x, z) = inn(x, z);
        flow.at(x + ox, z + oz)
    };

    let rows = |n: usize, f: &(dyn Fn(usize) -> Vec<[f32; 4]> + Sync)| -> Vec<[f32; 4]> {
        let jobs = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8);
        std::thread::scope(|s| {
            let hs: Vec<_> = (0..jobs).map(|j| s.spawn(move || (n * j / jobs..n * (j + 1) / jobs).flat_map(f).collect::<Vec<_>>())).collect();
            hs.into_iter().flat_map(|h| h.join().expect("land bake")).collect()
        })
    };

    // A base pours its own ground, and supply piles get used up: a slab
    // painted under either would only stick out, or lie there empty.
    let slabs: Vec<([f32; 2], f32)> = crate::cat::maps().into_iter().find(|m| m["id"].as_str() == Some(id)).map_or(Vec::new(), |m| {
        [("starts", YARD - 11.0), ("piles", 9.0)].iter().flat_map(|&(k, r)| spots(&m, k).into_iter().map(move |p| (p, r))).collect()
    });
    let slab = |x: f32, z: f32| slabs.iter().map(|(p, r)| (x - p[0]).hypot(z - p[1]) - r).fold(99.0, f32::min);

    // What lies where, at the splat's own resolution.
    let px = half * 2.0 / sp as f32;
    let mats = rows(sp, &|iz| {
        (0..sp)
            .map(|ix| {
                let (x, z) = ((ix as f32 + 0.5) * px - half, (iz as f32 + 0.5) * px - half);
                let i = (iz * sp + ix) * 4;
                let (road, pad) = (f32::from(w.splat[i + 2]) / 255.0, pad_soft.at(x, z));
                // Where a street's loose end was taken away its pavement closes up;
                // the roads that fade out before a base are left alone.
                let shut = if road > 0.05 && w.starts.iter().all(|s| (s.0 - x).hypot(s.1 - z) > YARD + 20.0) { sstep(0.05, 0.4, road) * sstep(0.0, -0.8, at_road(x, z)) } else { 0.0 };
                let round = || [(8.0, 0.0), (-8.0, 0.0), (0.0, 8.0), (0.0, -8.0)].into_iter().map(|(u, v)| pad_soft.at(x + u, z + v)).fold(0.0, f32::max);
                let (road, pad) = if shut > 0.0 { (road * (1.0 - shut * round()), pad.max(shut * round())) } else { (road, pad) };
                let n0 = no.fbm(x / 21.0, z / 21.0, 23);
                let n1 = no.fbm(x / 7.0, z / 7.0, 21);
                // Towns: a footing round each house and pavement by the street,
                // trodden yards between, not one worn slab over all of it.
                let (wall, stands, lived) = by_wall(x, z);
                let pad = if wall > 9.0 { pad * sstep(-1.5, 2.5, slab(x, z)) } else { pad };
                let town = sstep(0.25, 0.5, pad);
                let kept = match stands {
                    Foot::Slab => sstep(8.0, 5.0, wall) * 0.95,
                    Foot::Curb => sstep(2.6, 0.7, wall) * if desert { 0.5 } else { 0.85 },
                    Foot::Earth => 0.0,
                };
                // Pavement goes with houses; a big city has it along its parks too.
                let lived = if look.night > 0.0 { 1.0 } else { sstep(24.0, 18.0, lived) };
                let yard = sstep(9.0, 2.5, wall + (n0 - 0.5) * 5.0) * town * (1.0 - kept);
                let (slag, _) = cinder(x, z);
                let whole = sstep(0.5, 3.5, scars.iter().map(|s| s.broken(x, z)).fold(99.0, f32::min));
                let pave = whole * (1.0 - slag) * sstep(0.66, 0.97, pad).max(town * kept.max(sstep(-4.4, -2.8, at_street(x, z)) * 0.85 * lived));
                let open = (1.0 - sstep(0.3, 0.55, road)) * (1.0 - pave);
                let (wx, wz) = (x + (no.at(x / 4.3, z / 4.3, 26) - 0.5) * 5.0, z + (no.at(x / 4.3, z / 4.3, 27) - 0.5) * 5.0);
                let h = w.above(x, z);
                // Rock breaks through on real cliffs, not on every little bank.
                let steep = sstep(0.52, 0.86, slope(x, z) + (n1 - 0.5) * 0.28);
                let cliff = sstep(0.07, 0.2, near_rock.at(x, z));
                // The banks of ponds are earth and turf, muddy at the water.
                let pond = pond.at(x, z);
                let r = rock.at(wx * 0.5 + x * 0.5, wz * 0.5 + z * 0.5).max(steep * open) * (1.0 - pond) * cliff;
                let (up, bare, _) = crag(&crags, w, x, z);
                let r = r.max(bare * open * 0.9);
                let mud = pond * sstep(1.1, 0.3, h + (n1 - 0.5) * 0.7);
                // Scree lies at the foot of the rock, not on top of it.
                let foot = sstep(0.25, -0.9, w.height(x, z) - h4.at(x, z)) * sstep(0.04, 0.3, near_rock.at(wx, wz));
                let run = sstep(4.2, 6.8, wash(x, z)) * sstep(0.6, 1.3, h);
                let earth = if winter { 0.5 } else { 1.0 };
                // Bent at large only, so that one ground gives way to another in
                // a wide, quiet line.
                let (bx, bz) = (x + (no.at(x / 17.0, z / 17.0, 26) - 0.5) * 9.0, z + (no.at(x / 17.0, z / 17.0, 27) - 0.5) * 9.0);
                let patchy = sstep(0.16, 0.84, alt_soft.at(bx, bz) + (n0 - 0.5) * if tropical { 0.5 } else { 0.35 });
                // Sand is only swept clean round a house; turf is worn to earth.
                // In green country nothing is bare without a reason.
                let patchy = if green { patchy * 0.08 } else if desert || winter || tropical { patchy } else { patchy * 0.62 };
                let patchy = if desert { patchy * (1.0 - yard) } else { patchy.max(yard * if winter { 0.35 } else { 0.7 }) };
                let till = tilled(x, z).map_or(0.0, |k| k.0 * 0.95);
                // Whole parcels are one thing or the other, whatever lay there.
                let mut patchy = patchy;
                if let Some(p) = country.at(x, z).filter(|p| p.under != Under::Rough) {
                    let k = sstep(0.2, 5.0, p.edge + (n0 - 0.5) * 2.0);
                    patchy *= 1.0 - k * 0.9;
                }
                let patchy = patchy.max(salt(x, z) * 0.9).max(slag);
                let a = patchy.max(till).max(trodden(x, z) * if winter { 0.4 } else { 0.7 }).max(foot * 0.95 * earth).max(sstep(0.0, 0.3, bare) * 0.8).max(up * (0.42 + 0.5 * n1)).max(mud).max(run * earth * if desert { 0.35 } else { 0.8 });
                // Under a track too, though not under asphalt.
                let a = a * open.max((1.0 - pave) * sstep(-0.2, -0.8, at_street(x, z)));
                [a * (1.0 - r), r, road, pave]
            })
            .collect()
    });
    let splat: Vec<u8> = mats.iter().flat_map(|p| p.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8)).collect();

    // Forms too small for the terrain mesh, as heights in metres.
    let clear_at = |x: f32, z: f32| {
        let inside = sstep(half + 6.0, half - 2.0, x.abs().max(z.abs())).max(0.6);
        let (x, z) = inn(x, z);
        inside * (1.0 - sstep(0.1, 0.5, pad.at(x, z))) * (1.0 - sstep(0.25, 0.6, rock.at(x, z))) * sstep(0.45, 1.1, w.above(x, z))
    };
    let open_at = |x: f32, z: f32| clear_at(x, z) * sstep(-0.2, -2.2, at_road(x, z));
    let form = |x: f32, z: f32| -> f32 {
        let open = open_at(x, z);
        if open < 0.01 {
            return 0.0;
        }
        let (a, c) = (x * WIND[0] + z * WIND[1], z * WIND[0] - x * WIND[1]);
        let run = sstep(3.6, 6.0, wash(x, z));
        let lumps = (no.fbm(x / 5.5, z / 5.5, 31) - 0.5) * 0.5;
        let ridge = |len: f32, wob: f32, seed: usize| {
            let p = (a + (no.fbm(c / (len * 2.6), a / (len * 4.2), seed) - 0.5) * wob + (no.at(x / len, z / len, seed + 3) - 0.5) * len * 0.35) / len;
            let t = p - p.floor();
            if t < 0.72 { sstep(0.0, 0.72, t) } else { 1.0 - sstep(0.72, 1.0, t) }
        };
        let f = if desert {
            let (u, t) = inn(x, z);
            let sand = 1.0 - alt.at(u, t);
            let dunes = sstep(0.4, 0.66, no.fbm(x / 62.0, z / 62.0, 41)) * sand;
            let small = sstep(0.35, 0.6, no.fbm(x / 27.0, z / 27.0, 44)) * (0.35 + 0.65 * sand);
            ridge(15.0, 26.0, 46) * 1.05 * dunes + ridge(2.3, 5.0, 52) * 0.13 * small + lumps * (1.0 - dunes * 0.7) * 0.7 - run * 0.75
        } else if winter {
            let blown = sstep(0.3, 0.6, no.fbm(x / 48.0, z / 48.0, 41));
            ridge(11.0, 24.0, 46) * 0.42 * blown + ridge(3.1, 6.0, 52) * 0.085 * (0.4 + 0.6 * blown) + lumps * 0.45 - run * 0.35
        } else {
            lumps + (no.at(x / 2.1, z / 2.1, 35) - 0.5) * 0.1 - run * 0.5
        };
        f * open
    };
    let forms: Vec<f32> = rows(size, &|iz| (0..size).map(|ix| [form((ix as f32 + 0.5) * ts - ld, (iz as f32 + 0.5) * ts - ld), 0.0, 0.0, 0.0]).collect()).into_iter().map(|v| v[0]).collect();

    // The colour of the land at large.
    let col = |k: usize| {
        let c = &w.info["layerColors"][k];
        [0, 1, 2].map(|i| crate::assets3d::srgb_to_linear(c[i].as_f64().unwrap_or(128.0) as f32 / 255.0) * look.layers[k][i])
    };
    let lum = |c: [f32; 3]| c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722;
    let patch = {
        let (p, b) = (lin(look.patch), col(0));
        let k = lum(b) / lum(p).max(0.01);
        [0, 1, 2].map(|i| (p[i] * k / b[i].max(0.01)).clamp(0.4, 2.2))
    };
    let sun = look.sun_dir();
    // Above the snow line the snow is closed, but for a few broad places where
    // it has thawed: beside roads and under trees.
    let line = crate::view3d::snowline(w);
    let white = |x: f32, z: f32, h: f32| -> f32 {
        if line <= 0.0 {
            return 0.0;
        }
        let up = sstep(line - 2.4, line + 0.2, h + (no.fbm(x / 36.0, z / 36.0, 161) - 0.5) * 2.0);
        let road = sstep(-13.0, -2.0, at_road(x, z)) * 0.9;
        let timber = sstep(0.035, 0.09, wood.at(x, z)) * 0.8;
        let warm = sstep(0.46, 0.6, no.fbm(x / 33.0, z / 33.0, 165));
        up * (1.0 - sstep(0.2, 0.75, road.max(timber) * warm))
    };
    // Which kind of country this is: broad regions, each running softly into the next.
    let region = |x: f32, z: f32| -> [f32; 3] {
        let (bx, bz) = (x + (no.fbm(x / 26.0, z / 26.0, 205) - 0.5) * 34.0, z + (no.fbm(x / 26.0, z / 26.0, 208) - 0.5) * 34.0);
        let k = |s: usize| no.at(bx / 78.0, bz / 78.0, s) * 0.7 + no.at(bx / 34.0, bz / 34.0, s + 1) * 0.3;
        let (a, b, d) = (sstep(0.52, 0.64, k(211)), sstep(0.5, 0.62, k(221)), sstep(0.48, 0.6, k(231)));
        let w = [a, b * (1.0 - a), d * (1.0 - a) * (1.0 - b)];
        [0, 1, 2].map(|i| mix(1.0, w.iter().zip(&look.lands).map(|(w, l)| w * l[i]).sum::<f32>() + 1.0 - w.iter().sum::<f32>(), look.lands_k))
    };
    let tint = |ix: usize, iz: usize| -> [f32; 4] {
        let (x, z) = ((ix as f32 + 0.5) * ts - ld, (iz as f32 + 0.5) * ts - ld);
        let f = |a: usize, b: usize| forms[b.min(size - 1) * size + a.min(size - 1)];
        let (dx, dz) = ((f(ix + 1, iz) - f(ix.saturating_sub(1), iz)) / (2.0 * ts), (f(ix, iz + 1) - f(ix, iz.saturating_sub(1))) / (2.0 * ts));
        let lit = ((sun.y - dx * sun.x - dz * sun.z) / (1.0 + dx * dx + dz * dz).sqrt() / sun.y).clamp(0.4, 1.75);
        // The mesh shades the dunes too: at full strength they read as stains.
        let lit = if desert { 1.0 + (lit - 1.0) * 0.55 } else { lit };
        let (u, t) = inn(x, z);
        let h = w.height(u, t);
        let dry = h - w.still(u, t);
        let pr = (h - h4.at(u, t)) * 0.65 + (h - h11.at(u, t)) * 0.35;
        let open = open_at(x, z);
        let (m1, m2, m3) = (no.fbm(x / 74.0, z / 74.0, 61), no.fbm(x / 23.0, z / 23.0, 65), no.fbm(x / 6.5, z / 6.5, 69));
        let water = wash(x, z);
        let run = sstep(3.8, 6.2, water) * open;
        let bank = sstep(2.6, 3.9, water) * open * (1.0 - run);
        // Damp ground: hollows, along the washes, and by the water.
        let damp = (sstep(0.3, -1.1, pr) * 0.5 + sstep(3.0, 5.4, water) * 0.45 + sstep(2.3, 0.9, dry) * 0.8 + (m2 - 0.5) * 0.9).clamp(0.0, 1.0);
        let mut c = [1.0f32; 3];
        let mut turf_k = 1.0;
        let turf;
        if desert {
            c = mul3(c, mix3([1.07, 1.03, 0.98], [0.8, 0.72, 0.64], sstep(0.38, 0.7, m1 * 0.6 + m2 * 0.4)));
            let crust = sstep(0.5, 0.76, m2) * sstep(0.35, 0.0, pr.abs()) * open * (1.0 - run);
            c = mul3(c, mix3([1.0; 3], [1.12, 1.14, 1.16], crust * 0.75));
            c = mul3(c, mix3([1.0; 3], [1.13, 1.12, 1.09], run * 0.9));
            c = mul3(c, mix3([1.0; 3], [0.8, 0.77, 0.75], bank * 0.6));
            let up = tier(h, (m2 - 0.5) * 1.5 + (m3 - 0.5) * 0.8);
            c = mul3(c, mix3([1.0; 3], mix3([1.02, 1.05, 1.09], [0.94, 0.83, 0.72], up), tiers));
            // Under a track too, or weeds grow along it.
            let track = field[iz * size + ix].kind < 0.0 && field[iz * size + ix].hard < -2.5;
            let white = salt(u, t) * if track { clear_at(x, z) } else { open } * (1.0 - run * 0.6);
            let l = lum(c);
            c = mix3(c, [l * 1.42, l * 1.5, l * 1.66], white);
            turf = (1.0 - white) * sstep(2.6, 1.2, h + (m3 - 0.5) * 1.6) * (1.0 - sstep(0.9, 0.5, h)) + sstep(0.62, 0.78, m3 * 0.6 + m2 * 0.4) * 0.4 * (run + bank * 0.7);
        } else if winter {
            c = mul3(c, mix3([1.03, 1.03, 1.02], [0.87, 0.92, 1.0], (sstep(0.4, -1.0, pr) * 0.6 + sstep(0.42, 0.72, m1) * 0.6).min(1.0)));
            c = mul3(c, mix3([1.0; 3], [0.86, 0.92, 1.0], run * 0.6));
            turf = 0.0;
        } else if green {
            // One slow drift of tone: greener by water, among trees and in the
            // hollows, paler up on the rises.
            let wet = sstep(0.0, 0.16, moist.at(u, t)).max(sstep(3.0, 5.4, water) * 0.5);
            let shade = sstep(0.004, 0.05, wood.at(u, t));
            let dry = 0.52 + (m1 - 0.5) * 0.95 + (m2 - 0.5) * 0.3 + sstep(0.1, 2.0, pr) * 0.32 - sstep(-0.1, -1.4, pr) * 0.25 - wet * 0.45 - shade * 0.3;
            c = mix3([0.78, 0.9, 0.82], [1.2, 1.06, 0.9], sstep(-0.1, 1.1, dry + (tier(h, (m2 - 0.5) * 1.5) - 0.5) * 0.55 * tiers));
            if temperate {
                c = mix3(c, [1.0, 0.98, 0.9], 0.45);
                // Gone to straw on the dry ground, and needles and bare earth
                // instead of grass where trees stand close.
                let straw = sstep(0.46, 0.7, no.fbm(x / 27.0, z / 27.0, 101) * 0.75 + m3 * 0.25) * (1.0 - wet) * (1.0 - shade);
                c = mul3(c, mix3([1.0; 3], [1.24, 1.02, 0.98], straw * 0.6));
                let litter = sstep(0.018, 0.075, wood.at(u, t) + (m3 - 0.5) * 0.03);
                c = mix3(c, [1.12, 0.6, 1.02], litter * 0.62);
            }
            c = mul3(c, mix3([1.0; 3], [0.92, 0.91, 0.86], run * 0.5));
            turf = sstep(0.3, 0.7, m2 * 0.75 + m3 * 0.25 + wet * 0.2);
            let k = |v: f32| ((v + half) / px).clamp(0.0, sp as f32 - 1.0) as usize;
            let bare = f32::from(splat[(k(t) * sp + k(u)) * 4]) / 255.0;
            let l = lum(c);
            c = mix3(c, [l * 0.95, l * 0.94, l * 0.88], bare * 0.75);
        } else {
            let (lush, sere) = ([0.76, 0.86, 0.76], [1.16, 1.06, 0.9]);
            let dry = (1.0 - damp) * 0.75 + (m1 - 0.5) * 1.3 + (m3 - 0.5) * 0.35;
            c = mul3(c, mix3(lush, sere, dry.clamp(0.0, 1.0)));
            c = mul3(c, mix3([1.0; 3], [0.86, 0.84, 0.8], run * 0.5));
            turf = sstep(0.34, 0.74, m2 * 0.75 + m3 * 0.25 + (damp - 0.4) * 0.25);
            // What the grass is like here: cropped, long, gone to straw, or
            // full of clover, in soft patches tens of metres across.
            let (p1, p2) = (no.fbm(x / 38.0, z / 38.0, 101), no.fbm(x / 31.0, z / 31.0, 105));
            c = mul3(c, mix3([1.0; 3], [1.16, 1.12, 0.98], sstep(0.48, 0.72, p1)));
            c = mul3(c, mix3([1.0; 3], [0.78, 0.8, 0.74], sstep(0.5, 0.3, p1)));
            c = mul3(c, mix3([1.0; 3], [1.22, 1.08, 0.92], sstep(0.5, 0.76, p2) * (1.0 - damp * 0.6)));
            c = mul3(c, mix3([1.0; 3], [0.8, 0.92, 0.94], sstep(0.46, 0.26, p2) * 0.8));
            // All of it as a slow drift of tone, not as patches.
            c = mix3(c, [0.98, 0.97, 0.94], 0.45);
            // Bare earth keeps to its own brown.
            let k = |v: f32| ((v + half) / px).clamp(0.0, sp as f32 - 1.0) as usize;
            let bare = f32::from(splat[(k(t) * sp + k(u)) * 4]) / 255.0;
            let l = lum(c);
            c = mix3(c, [l * 0.95, l * 0.94, l * 0.88], bare * 0.75);
        }
        let land = region(u, t);
        c = mul3(c, mix3([1.0; 3], land, sstep(0.0, 0.6, dry)));
        if !desert && !winter {
            // Parcels of mown grass, corn and clover, longer and
            // darker along their edges.
            if let Some(p) = country.at(u, t) {
                let k = sstep(0.2, 5.0, p.edge + (m2 - 0.5) * 2.0) * open;
                let row = |len: f32| (p.across * std::f32::consts::TAU / len).sin();
                let t = match p.under {
                    Under::Rough => [1.0; 3],
                    Under::Mown => mix3([0.86, 1.08, 0.78], [1.06, 1.24, 0.9], sstep(-0.5, 0.5, row(6.4))),
                    Under::Corn => mix3([1.26, 1.06, 0.76], [1.52, 1.25, 0.9], row(1.9) * 0.5 + 0.5),
                    Under::Clover => [0.6, 0.88, 0.62],
                };
                let own = if p.under == Under::Rough { c } else { let v = 0.9 + m3 * 0.2; [t[0] * v, t[1] * v, t[2] * v] };
                c = mix3(c, own, k * mix(0.42, 0.75, look.lands_k));
                c = mul3(c, mix3([0.82, 0.87, 0.8], [1.0; 3], sstep(0.0, 3.0, p.edge)));
                if p.under != Under::Rough {
                    turf_k = 1.0 - k;
                }
            }
            // Kept short round the houses.
            let yard = w.civ.iter().map(|k| (k.x - x).hypot(k.z - z) - k.w.max(k.d) * 0.5).fold(99.0, f32::min);
            c = mul3(c, mix3([1.0; 3], [1.05, 1.03, 0.96], sstep(9.0, 4.0, yard + (m3 - 0.5) * 1.9)));
        }
        if (tropical || w.sea) && dry == h {
            // Bleached sand above the tide line.
            c = mul3(c, mix3([1.0; 3], [1.05, 1.03, 1.0], sstep(1.6, 0.9, h)));
        }
        let k = look.patch_k * sstep(0.44, 0.68, m1 * 0.4 + no.fbm(x / 41.0 + 7.0, z / 41.0 + 3.0, 81) * 0.6) * open;
        c = mul3(c, mix3([1.0; 3], patch, k * 0.8));
        // Never one even tone: blotches of five to twenty metres, lighter and
        // darker, warm and cool, one running softly into the next.
        let (b1, b2) = (no.fbm(x / 19.0, z / 19.0, 111), no.fbm(x / 9.0, z / 9.0, 115));
        let (light, warm) = (sstep(0.3, 0.7, b1 * 0.6 + b2 * 0.4), sstep(0.3, 0.7, no.fbm(x / 15.0, z / 15.0, 119)));
        c = mul3(c, if winter { mix3([0.8, 0.8, 0.83], [1.02; 3], light) } else { mix3([0.76, 0.75, 0.74], [1.2, 1.19, 1.16], light) });
        c = mul3(c, if winter { mix3([0.96, 1.0, 1.05], [1.02, 0.99, 0.94], warm) } else { mix3([0.94, 1.0, 1.0], [1.09, 1.0, 0.86], warm) });
        if let Some((k, f)) = tilled(x, z) {
            use crate::roadside::Crop;
            // Furrows, and the colour of what stands in them.
            let v = f.at(x, z).1;
            // (too fine for the coarser ground of the largest maps).
            let row = if ts > 0.6 { 0.6 } else { (v * std::f32::consts::TAU / 1.5).sin() * 0.5 + 0.5 };
            let t = match f.crop {
                Crop::Grain => mix3([0.95, 0.82, 0.58], [1.25, 1.1, 0.78], row),
                Crop::Greens => mix3([0.66, 0.58, 0.5], [0.95, 0.86, 0.72], row),
                Crop::Stubble => mix3([1.0, 0.92, 0.7], [1.95, 1.75, 1.2], row),
                Crop::Plough => mix3([0.42, 0.36, 0.31], [0.78, 0.68, 0.58], row),
                Crop::Rape => mix3([0.8, 0.74, 0.36], [1.3, 1.15, 0.45], row),
                Crop::Corn => mix3([0.6, 0.6, 0.4], [0.86, 0.88, 0.56], row),
                Crop::Flax => mix3([0.6, 0.64, 0.7], [0.86, 0.92, 1.05], row),
            };
            c = mix3(c, t, k * 0.9);
        }
        // High ground bleaches; crests catch light and hollows lie in shade.
        let hi = sstep(3.6, 9.0, h);
        c = mul3(c, if winter { [1.0 + 0.02 * hi, 1.0 + 0.02 * hi, 1.0 + 0.03 * hi] } else { [1.0 + 0.08 * hi, 1.0 + 0.05 * hi, 1.0 - 0.02 * hi] });
        c = mul3(c, mix3([0.88, 0.93, 1.04], [1.02, 1.01, 0.99], sstep(-1.5, 1.5, pr)));
        let k = (1.0 + pr * 0.072).clamp(0.74, 1.13) * lit;
        let turf = turf.clamp(0.0, 1.0) * turf_k * (1.0 - tilled(x, z).map_or(0.0, |k| k.0));
        let snow = white(u, t, h);
        let (up, bare, crag) = crag(&crags, w, u, t);
        let (c, turf) = if crag > 0.0 {
            // Bent dry by the wind, whatever green the country is, and dark rock under it.
            let l = lum(c) * mix(0.86, 0.6, sstep(0.5, 2.4, h - h11.at(u, t)));
            let g = |i: usize| l * mix(1.0, lum(col(0)) / col(0)[i].max(0.01), 0.12 * (1.0 - bare)) * mix([1.1, 0.98, 0.84][i], [1.02, 0.98, 0.9][i], sstep(0.4, 0.7, m2));
            let v = 1.0 - 0.34 * crag * sstep(0.45, 0.95, slope(u, t));
            let d = mix3([g(0), g(1), g(2)], [l * 1.18, l * 0.98, l * 0.62], bare);
            (mul3(mix3(c, d, up), [v; 3]), turf * (1.0 - bare * 0.8))
        } else {
            (c, turf)
        };
        let hit = scars.iter().map(|s| s.ground(u, t)).fold([0.0f32; 4], |a, b| [0, 1, 2, 3].map(|i| a[i].max(b[i])));
        let (c, turf) = if hit.iter().any(|k| *k > 0.0) {
            // Earth thrown up from below, ash, and soil burnt black and in places to glass.
            let l = lum(c);
            let grey = |v: f32, by: f32| [0, 1, 2].map(|i| v * mix(1.0, lum(col(0)) / col(0)[i].max(0.01), by));
            let c = mix3(c, mul3(c, [1.12, 0.98, 0.84]), hit[1]);
            let c = mix3(c, grey(l * 1.02, 0.6), hit[2] * 0.75);
            let glass = sstep(0.55, 0.72, m3) * sstep(0.6, 0.9, hit[0]);
            let c = mix3(c, mix3(grey(l * 0.22, 0.7), grey(l * 0.12, 1.1), glass), hit[0] * 0.96);
            let c = mix3(c, [l * 1.42, l * 1.3, l * 1.12], hit[3]);
            (c, turf * (1.0 - hit.into_iter().fold(0.0, f32::max)))
        } else {
            (c, turf)
        };
        let (slag, soot) = cinder(u, t);
        let (c, turf) = if slag > 0.0 {
            // Drifts of ash and rust in it, stained round the wells and where the works stand.
            let pump = pumps.iter().map(|p| (u - p[0]).hypot(t - p[1])).fold(99.0, f32::min);
            let soot = soot.max(sstep(4.6, 0.4, by_wall(u, t).0 + (m3 - 0.5) * 3.0) * 0.8).max(sstep(8.0, 4.0, pump + (m3 - 0.5) * 5.0) * 0.8);
            // Tracks: wet in the ruts, dry between them.
            let r = &field[iz * size + ix];
            let near = if r.kind < 0.0 { slag * sstep(-0.6, 0.2, r.e) } else { 0.0 };
            let rut = near * sstep(0.75, 0.2, (r.lat.abs() - 0.92).abs());
            let v = mix(1.0, 1.12, near * (1.0 - rut)) * mix(1.0, 0.62, rut);
            let l = lum(c) * mix(1.3, 0.62, soot) * (0.85 + 0.3 * m3) * v;
            let rust = sstep(0.52, 0.74, m2) * (1.0 - soot * 0.6);
            // Grey, whatever the colour of the earth under it.
            let g = |i: usize| l * [1.07, 0.98, 0.82][i] * mix(1.0, lum(col(1)) / col(1)[i].max(0.01), 0.6);
            (mix3(c, mul3(mix3([g(0), g(1), g(2)], [l * 1.25, l * 0.95, l * 0.74], rust * 0.7), mix3(land, [1.0; 3], soot * 0.7)), slag), turf * (1.0 - slag))
        } else {
            (c, turf)
        };
        [c[0] * k, c[1] * k, c[2] * k, if snow > 0.0 { turf * sstep(0.3, 0.0, snow) - snow } else { turf }]
    };
    let tints = rows(size, &|iz| (0..size).map(|ix| tint(ix, iz)).collect());
    let ground: Vec<[f32; 3]> = (0..(size / 2) * (size / 2))
        .map(|i| {
            let (ix, iz) = (i % (size / 2) * 2, i / (size / 2) * 2);
            let t = tints[iz * size + ix];
            let k = |v: usize| (((v as f32 + 1.0) * ts - ld + half) / px).clamp(0.0, sp as f32 - 1.0) as usize;
            let bare = f32::from(splat[(k(iz) * sp + k(ix)) * 4]) / 255.0;
            let c = mix3(mix3(col(0), col(3), t[3].max(0.0) * 0.8), col(1), bare);
            mul3(c, [t[0], t[1], t[2]])
        })
        .collect();
    let edge = (0..(size / 2) * (size / 2)).map(|i| { let r = &field[i / (size / 2) * 2 * size + i % (size / 2) * 2]; r.e.max(r.other) }).collect();
    let snow = if line > 0.0 { (0..(size / 2) * (size / 2)).map(|i| (-tints[i / (size / 2) * 2 * size + i % (size / 2) * 2][3]).max(0.0)).collect() } else { Vec::new() };
    let mut texels = Vec::with_capacity(size * size * 8);
    texels.extend(tints.iter().flat_map(|t| t.map(half_float)));
    // Under water: a softer, bent version of the sea bed with sandbars and
    // beds of weed, which the water takes its colour from.
    let h9 = over.blurred(4);
    let bed = rows(size, &|iz| {
        (0..size)
            .map(|ix| {
                let (x, z) = ((ix as f32 + 0.5) * ts - ld, (iz as f32 + 0.5) * ts - ld);
                let (x, z) = inn(x, z);
                if over.at(x, z) > -0.3 {
                    return [0.0; 4];
                }
                let bend = |s: usize| (no.fbm(x / 46.0, z / 46.0, s) - 0.5) * 44.0 + (no.at(x / 9.0, z / 9.0, s + 4) - 0.5) * 5.0;
                let (bx, bz) = (x + bend(111), z + bend(121));
                let deep = -h9.at(bx, bz);
                // Bars lie along the depth lines, broken here and there.
                let ridge = 1.0 - (no.fbm(bx / 34.0, bz / 34.0, 131) * 2.0 - 1.0).abs() * 1.9;
                let bar = sstep(0.4, 1.0, ridge) * sstep(0.35, 0.7, no.fbm(x / 33.0, z / 33.0, 135)) * sstep(0.8, 1.8, deep);
                let weed = sstep(0.53, 0.66, no.fbm(x / 21.0, z / 21.0, 141) * 0.75 + no.at(x / 4.2, z / 4.2, 145) * 0.25) * (1.0 - bar);
                [(deep + (no.fbm(x / 60.0, z / 60.0, 151) - 0.5) * 2.6 - bar * 0.9).max(0.2), weed, FAR, 1.0]
            })
            .collect()
    });
    texels.extend(field.iter().zip(&bed).enumerate().flat_map(|(i, (r, b))| {
        if b[3] > 0.0 {
            return b.map(half_float);
        }
        // Nothing near: as the shallows have it, so that no bank is edged with deep water.
        // Nor does a track passing by leave its own numbers in a pond.
        if r.road == u16::MAX || r.e.max(r.other) < -6.0 {
            return [0.4, 0.0, FAR, 0.0].map(half_float);
        }
        // A track runs on over the last of a road that ends on it.
        if r.rut[0] > -0.6 && r.gone > 0.75 {
            return [r.rut[1], -1.0, r.rut[0], -0.9].map(half_float);
        }
        // In the country its ruts run out on the gravel beside the asphalt, and both are drawn.
        if r.rut[0] > -0.6 && r.gone <= 0.0 && r.kind >= 0.0 && r.hard > -2.4 && r.hard < -0.05 {
            let (x, z) = ((i % size) as f32 * ts - ld, (i / size) as f32 * ts - ld);
            if pad_soft.at(x, z) < 0.2 {
                let k = 0.9 * sstep(-0.2, -1.1, r.hard) * sstep(-0.6, 0.3, r.rut[0]);
                return [r.rut[1], -0.002, r.e, -k.max(0.02)].map(half_float);
            }
        }
        // It crosses the shoulder on its own two ruts, up to the asphalt.
        if r.rut[0] > -0.6 && r.gone <= 0.0 && r.hard > -4.0 && r.hard < -0.9 {
            return [r.rut[1], -1.0, mix(r.hard, r.rut[0], sstep(-2.4, -3.9, r.hard)), -0.9].map(half_float);
        }
        // Edges flow together where roads meet; paint stops short of it.
        let (a, b) = (r.e, r.other);
        let k = (2.6 - (a - b).abs()).max(0.0) / 2.6;
        let e = a.max(b) + k * k * 0.65;
        // 1.3 asks for a crossing: a stripe's length before a junction in town.
        let marks = sstep(-0.4, -3.2, b);
        let kind = if r.kind < 0.0 {
            // A track peters out where it leads nowhere.
            let end = lengths.get(r.road as usize).map_or(0.0, |l| r.along.min(l - r.along));
            // Halfway between two tracks the side changes, and no rut runs there.
            let turn = if r.other_dirt { sstep(1.3, 1.8, r.lat.abs()) * sstep(2.6, 1.5, (a - b).abs()) } else { 0.0 };
            (r.kind * sstep(0.0, 11.0, end).max(sstep(-7.0, -2.0, b.max(r.hard))) * (1.0 - turn)).min(-0.02)
        } else if r.kind > 1.5 {
            // Slabs and lines are gone before a side road comes in.
            1.6 + (r.kind - 1.6) * marks
        } else if r.cross && b < -1.6 && r.other_line < -1.6 && r.other_line > -4.8 {
            1.3
        } else if r.cross && r.other_line >= -1.6 {
            0.0
        } else {
            r.kind * marks
        };
        let fold = 64.0 - (r.along.rem_euclid(128.0) - 64.0).abs();
        // Under zero: no paint left to measure out, but asphalt going.
        [r.lat, if r.gone > 0.0 { -r.gone } else { fold }, e, kind].map(half_float)
    }));
    if crate::meter::on() || crate::tour::on() {
        eprintln!("land {id}: {size}x{size}, {} roads, {} field lines, {:.0} ms", list.len(), country.lines.len(), t0.elapsed().as_secs_f32() * 1000.0);
    }
    let slopes = rows(size, &|iz| {
        (0..size)
            .map(|ix| {
                let f = |a: usize, b: usize| forms[b.min(size - 1) * size + a.min(size - 1)];
                [(f(ix + 1, iz) - f(ix.saturating_sub(1), iz)) / (2.0 * ts), (f(ix, iz + 1) - f(ix, iz.saturating_sub(1))) / (2.0 * ts), 0.0, 0.0]
            })
            .collect()
    });
    let slopes = slopes.iter().flat_map(|t| t.map(half_float)).collect();
    Land { size: size as u32, texels, slopes, splat, ground, edge, snow, rim: rim(w, &no, &list), country }
}

/// Paths worn from doors, pumps and supply piles to the nearest road.
fn paths(w: &World, roads: &[Road]) -> Vec<([f32; 2], [f32; 2])> {
    let from = w.civ.iter().filter(|c| !c.model.contains("ruin")).map(|c| (c.x, c.z, 34.0)).chain(w.keepouts.iter().map(|k| (k.0, k.1, 46.0)));
    let mut out = Vec::new();
    for (x, z, reach) in from {
        let near = |s: &[[f32; 2]]| {
            let (dx, dz) = (s[1][0] - s[0][0], s[1][1] - s[0][1]);
            let t = (((x - s[0][0]) * dx + (z - s[0][1]) * dz) / (dx * dx + dz * dz).max(1e-4)).clamp(0.0, 1.0);
            [s[0][0] + dx * t, s[0][1] + dz * t]
        };
        let to = roads.iter().flat_map(|r| r.pts.windows(2).map(near)).min_by(|a, b| (a[0] - x).hypot(a[1] - z).total_cmp(&(b[0] - x).hypot(b[1] - z)));
        let Some(b) = to.filter(|b| (b[0] - x).hypot(b[1] - z) < reach) else { continue };
        // Nobody walks straight: a bend a third of the way along.
        let bend = (crate::dressing::hash(x, z, 961) - 0.5) * 0.4;
        let (dx, dz) = (b[0] - x, b[1] - z);
        let m = [x + dx * 0.4 - dz * bend, z + dz * 0.4 + dx * bend];
        out.extend([([x, z], m), (m, b)]);
    }
    // And between neighbours.
    let homes: Vec<_> = w.civ.iter().filter(|c| !c.model.contains("ruin")).map(|c| [c.x, c.z]).collect();
    for (i, a) in homes.iter().enumerate() {
        let gap = |b: &[f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        let next = homes.iter().enumerate().filter(|(k, b)| *k != i && gap(b) < 30.0).min_by(|p, q| gap(p.1).total_cmp(&gap(q.1)));
        if let Some((_, b)) = next {
            out.push((*a, *b));
        }
    }
    out
}

/* ---------- past the edge ---------- */

const RIM: f32 = 96.0;

/// Where the ground past the border of a map by the sea takes its shape from:
/// the nearest bit of border, swaying, so that no shore runs out ruler-straight.
/// The same sum is in land.wgsl.
fn past(half: f32, x: f32, z: f32) -> (f32, f32) {
    let out = (x.abs().max(z.abs()) - half).max(0.0);
    let a = (out * out / (out + 16.0) * 0.7).min(26.0);
    ((x + a * (z * 0.052 + x * 0.013 + 1.3).sin()).clamp(-half, half), (z + a * (x * 0.047 + z * 0.011 + 4.1).sin()).clamp(-half, half))
}

/// Low hills rising past the border, open where a road runs out.
fn hill(w: &World, no: &Noise, list: &[Road], x: f32, z: f32) -> f32 {
    let out = x.abs().max(z.abs()) - w.half;
    // By the sea the shore runs on out, and so does the sea bed.
    let (u, t) = past(w.half, x, z);
    let edge = if w.sea {
        w.height(u, t)
    } else {
        // Inland the ground runs on at the border's own height for a while.
        let near = crate::view3d::edge_height(w, u, t);
        near + (crate::view3d::far_height(w) - near) * sstep(4.0, 72.0, out)
    };
    if out <= 0.0 || w.sea && edge < 0.9 {
        return edge - out.max(0.0) * if edge < 0.0 { 0.05 } else { 0.0 };
    }
    let d = list.iter().map(|r| -r.edge(x, z)).fold(1e3, f32::min);
    let h = (no.fbm(x / 44.0, z / 44.0, 91) - 0.3).max(0.0) * 26.0 + no.at(x / 13.0, z / 13.0, 95) * 1.6;
    edge + h * sstep(1.0, 40.0, out) * (0.12 + 0.88 * sstep(3.0, 22.0, d)) * if w.sea { sstep(0.9, 2.4, edge) } else { 1.0 }
}

pub fn seg(x: f32, z: f32, a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let t = (((x - a[0]) * dx + (z - a[1]) * dz) / (dx * dx + dz * dz).max(1e-4)).clamp(0.0, 1.0);
    (x - a[0] - dx * t).hypot(z - a[1] - dz * t)
}

fn rim(w: &World, no: &Noise, list: &[Road]) -> Vec<([f32; 4], [f32; 4])> {
    // Finer where a shore meets the border.
    let (half, step) = (w.half, if w.sea { 4.0 } else { 8.0 });
    let n = ((half + RIM) * 2.0 / step) as i32;
    let at = |i: i32| i as f32 * step - half - RIM;
    let h = |x: f32, z: f32| hill(w, no, list, x, z);
    let grid: Vec<([f32; 4], [f32; 4])> = (0..=n)
        .flat_map(|j| (0..=n).map(move |i| (at(i), at(j))))
        .map(|(x, z)| {
            if x.abs().max(z.abs()) < half {
                return ([0.0; 4], [0.0; 4]);
            }
            let (dx, dz) = (h(x + 2.0, z) - h(x - 2.0, z), h(x, z + 2.0) - h(x, z - 2.0));
            let l = (dx * dx + dz * dz + 16.0).sqrt();
            ([x, h(x, z) - 0.03, z, 1.0], [-dx / l, 4.0 / l, -dz / l, 0.0])
        })
        .collect();
    let mut out = Vec::new();
    let k = |i: i32, j: i32| grid[(j * (n + 1) + i) as usize];
    let quad = |i: i32, j: i32, s: i32| [k(i, j), k(i, j + s), k(i + s, j), k(i + s, j), k(i, j + s), k(i + s, j + s)];
    let outer = |i: i32, s: i32| (at(i) + step * s as f32 / 2.0).abs();
    if w.sea {
        // Open water needs no more than the big ones.
        for j in (0..n - 1).step_by(2) {
            for i in (0..n - 1).step_by(2).filter(|&i| outer(i, 2).max(outer(j, 2)) > half) {
                let big = quad(i, j, 2);
                if big.iter().all(|v| v.0[1] < -3.0) {
                    out.extend(big);
                } else {
                    out.extend([(0, 0), (1, 0), (0, 1), (1, 1)].iter().flat_map(|&(a, b)| quad(i + a, j + b, 1)));
                }
            }
        }
    } else {
        for j in 0..n {
            for i in (0..n).filter(|&i| outer(i, 1).max(outer(j, 1)) > half) {
                out.extend(quad(i, j, 1));
            }
        }
    }
    // Flat ground from there on, lost in the haze.
    let (o, i, y) = (half * 4.0, half + RIM, crate::view3d::far_height(w));
    for [x0, z0, x1, z1] in [[-o, -o, o, -i], [-o, i, o, o], [-o, -i, -i, i], [i, -i, o, i]] {
        out.extend([(x0, z0), (x0, z1), (x1, z0), (x1, z0), (x0, z1), (x1, z1)].map(|(x, z)| ([x, y - 0.03, z, 1.0], [0.0, 1.0, 0.0, 0.0])));
    }
    out
}

/// Trees and rocks past the border: (is a tree, x, y, z, scale, turn).
pub fn beyond(id: &str, w: &World) -> Vec<(bool, f32, f32, f32, f32, f32)> {
    use crate::dressing::hash;
    let (no, list) = (Noise::new(), roads(id));
    let bare = w.info["biome"].as_str() == Some("desert");
    let (reach, step) = (w.half + 62.0, 5.5);
    let n = (reach * 2.0 / step) as i32;
    let mut out = Vec::new();
    for j in 0..n {
        for i in 0..n {
            let (x, z) = (i as f32 * step - reach, j as f32 * step - reach);
            let (x, z) = (x + hash(x, z, 951) * step, z + hash(x, z, 952) * step);
            if x.abs().max(z.abs()) < w.half + 2.5 {
                continue;
            }
            let grove = no.fbm(x / 30.0, z / 30.0, 97);
            let r = hash(x, z, 953);
            let tree = r < sstep(0.36, 0.62, grove) * if bare { 0.12 } else { 0.62 };
            let rock = !tree && hash(x, z, 954) < if bare { 0.05 } else { 0.025 };
            if (tree || rock) && list.iter().all(|r| r.edge(x, z) < -3.0) {
                let y = hill(w, &no, &list, x, z);
                if w.sea && y < 1.2 {
                    continue;
                }
                out.push((tree, x, y, z, 0.8 + hash(x, z, 955) * 0.6, hash(x, z, 956) * 6.283));
            }
        }
    }
    out
}
