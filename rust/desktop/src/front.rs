//! The line that parts a map: as far from one start as from the next, by the way
//! one has to go, and how a map's intro draws it over the ground.
use crate::theme;
use crate::view3d::Camera;
use eframe::egui::{self, epaint, pos2, Color32, Pos2, Rect, Shape, Vec2};
use faultline_core::terrain::Foot;
use faultline_core::Game;
use glam::Vec3;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// Cells along the coarse grid the ways are measured on.
const GRID: usize = 128;
/// Points along the tint laid over the land.
const TINT: usize = 100;
/// Seconds the tint takes from the line to the far end of the land.
const FLOOD: f32 = 0.9;

pub type P2 = (f32, f32);

/// A side as the line sees it: where its bases are and its colour.
pub struct Side {
    pub starts: Vec<(f32, f32)>,
    pub col: Color32,
}

struct Point {
    at: Vec3,
    /// Across the line, level.
    side: Vec3,
    /// When the crack gets here: 0 at its first end, 1 at its last.
    when: f32,
    /// Runs out to nothing at the edge of the map.
    wide: f32,
}

struct Run {
    pts: Vec<Point>,
    /// The sides left and right of it.
    of: [usize; 2],
    seed: u32,
}

struct Spot {
    at: Vec3,
    side: usize,
    when: f32,
    /// How far from the line, 0 to 1.
    far: f32,
    /// Fades out towards the edge of the map.
    edge: f32,
}

pub struct Front {
    runs: Vec<Run>,
    tint: Vec<Spot>,
    cols: Vec<Color32>,
}

fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9e37_79b9) ^ 0x5bd1_e995;
    x = (x ^ x >> 15).wrapping_mul(0x85eb_ca6b);
    x = (x ^ x >> 13).wrapping_mul(0xc2b2_ae35);
    (x >> 8) as f32 / 16_777_216.0
}

pub fn sstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How long the way is to every cell from the nearest of `from`. Water and
/// cliffs can be crossed, but count for more, so islands get their share too.
fn ways(cost: &[f32], n: usize, from: &[usize]) -> Vec<f32> {
    let mut far = vec![f32::MAX; n * n];
    let mut heap = BinaryHeap::new();
    for &i in from {
        far[i] = 0.0;
        heap.push(Reverse((0u32, i)));
    }
    while let Some(Reverse((d, i))) = heap.pop() {
        if d > (far[i] * 64.0) as u32 {
            continue;
        }
        let (x, z) = ((i % n) as i32, (i / n) as i32);
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let (a, b) = (x + dx, z + dz);
            if a < 0 || b < 0 || a >= n as i32 || b >= n as i32 {
                continue;
            }
            let j = b as usize * n + a as usize;
            let step = if dx != 0 && dz != 0 { 1.414 } else { 1.0 };
            let to = far[i] + (cost[i] + cost[j]) * 0.5 * step;
            if to < far[j] - 0.01 {
                far[j] = to;
                heap.push(Reverse(((to * 64.0) as u32, j)));
            }
        }
    }
    far
}

/// The map as a coarse grid of how hard it is to cross.
pub struct Land {
    half: f32,
    /// Metres to a cell, and cells along the map.
    cs: f32,
    n: usize,
    pub cost: Vec<f32>,
}

impl Land {
    pub fn new(g: &Game, foot: Foot) -> Option<Self> {
        let half = g.half_extent_milli as f32 / 1000.0;
        let t = g.terrain.as_ref()?;
        let fine = half as usize;
        let step = fine.div_ceil(GRID);
        let n = fine.div_ceil(step);
        let cost = (0..n * n)
            .map(|i| {
                let (cx, cz) = (i % n * step, i / n * step);
                let open = (0..step * step).filter(|k| t.walkable_cell((cx + k % step) as i32, (cz + k / step) as i32, foot)).count();
                1.0 + 3.0 * (1.0 - open as f32 / (step * step) as f32)
            })
            .collect();
        Some(Self { half, cs: 2.0 * step as f32, n, cost })
    }
    pub fn cells(&self) -> usize {
        self.cost.len()
    }
    /// How hard it is within `r` of a place, 1 for open ground to 4.
    pub fn round(&self, p: P2, r: f32) -> f32 {
        let k = (r / self.cs).ceil() as i32;
        let (mut sum, mut n) = (0.0, 0.0);
        for i in 0..(2 * k + 1).pow(2) {
            let q = (p.0 + (i % (2 * k + 1) - k) as f32 * self.cs, p.1 + (i / (2 * k + 1) - k) as f32 * self.cs);
            if gap(p, q) <= r {
                sum += if q.0.abs().max(q.1.abs()) < self.half { self.cost[self.cell(q)] } else { 4.0 };
                n += 1.0;
            }
        }
        sum / f32::max(n, 1.0)
    }
    pub fn cell(&self, p: P2) -> usize {
        let c = |v: f32| (((v + self.half) / self.cs) as usize).min(self.n - 1);
        c(p.1) * self.n + c(p.0)
    }
    /// The middle of a cell.
    pub fn at(&self, i: usize) -> P2 {
        let c = |k: usize| (k as f32 + 0.5) * self.cs - self.half;
        (c(i % self.n), c(i / self.n))
    }
    /// The way to every cell from the nearest of `from`, about in metres.
    /// `more` makes some cells harder.
    pub fn ways(&self, from: &[P2], more: Option<&[f32]>) -> Vec<f32> {
        let from: Vec<usize> = from.iter().map(|&p| self.cell(p)).collect();
        let hard: Option<Vec<f32>> = more.map(|m| self.cost.iter().zip(m).map(|(a, b)| a + b).collect());
        let mut far = ways(hard.as_ref().unwrap_or(&self.cost), self.n, &from);
        far.iter_mut().for_each(|v| *v *= self.cs);
        far
    }
    /// The way from a place to where `far` was measured from.
    pub fn way(&self, far: &[f32], from: P2) -> Vec<P2> {
        let mut i = self.cell(from);
        let mut out = vec![from];
        while far[i] > 0.0 && out.len() < self.n * 6 {
            let (x, z) = ((i % self.n) as i32, (i / self.n) as i32);
            let next = (0..9)
                .map(|k| (x + k % 3 - 1, z + k / 3 - 1))
                .filter(|(a, b)| (0..self.n as i32).contains(a) && (0..self.n as i32).contains(b))
                .map(|(a, b)| b as usize * self.n + a as usize)
                .min_by(|a, b| far[*a].total_cmp(&far[*b]));
            match next.filter(|j| far[*j] < far[i]) {
                Some(j) => i = j,
                None => break,
            }
            out.push(self.at(i));
        }
        out
    }
}

fn blur(v: &mut [f32], n: usize, r: usize, times: usize) {
    let mut row = vec![0.0; n];
    for _ in 0..times {
        for (start, step) in (0..n).map(|k| (k * n, 1)).chain((0..n).map(|k| (k, n))) {
            for (k, out) in row.iter_mut().enumerate() {
                let (a, b) = (k.saturating_sub(r), (k + r).min(n - 1));
                *out = (a..=b).map(|q| v[start + q * step]).sum::<f32>() / (b - a + 1) as f32;
            }
            for (k, x) in row.iter().enumerate() {
                v[start + k * step] = *x;
            }
        }
    }
}

pub fn gap(a: P2, b: P2) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Joins the loose bits of one border into lines.
fn chains(bits: Vec<[P2; 2]>) -> Vec<Vec<P2>> {
    let key = |p: P2| ((p.0 * 256.0).round() as i32, (p.1 * 256.0).round() as i32);
    let mut at: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    for (i, b) in bits.iter().enumerate() {
        at.entry(key(b[0])).or_default().push(i);
        at.entry(key(b[1])).or_default().push(i);
    }
    let mut used = vec![false; bits.len()];
    let mut out = Vec::new();
    // From the loose ends first, what is left are rings.
    let mut order: Vec<usize> = (0..bits.len()).collect();
    order.sort_by_key(|&i| !bits[i].iter().any(|p| at[&key(*p)].len() == 1));
    for i in order {
        if used[i] {
            continue;
        }
        used[i] = true;
        let [a, b] = bits[i];
        let mut line = if at[&key(b)].len() == 1 { vec![b, a] } else { vec![a, b] };
        while let Some(&j) = at[&key(line[line.len() - 1])].iter().find(|&&j| !used[j]) {
            used[j] = true;
            let last = key(line[line.len() - 1]);
            line.push(if key(bits[j][0]) == last { bits[j][1] } else { bits[j][0] });
        }
        out.push(line);
    }
    out
}

fn long(l: &[P2]) -> f32 {
    l.windows(2).map(|w| gap(w[0], w[1])).sum()
}

/// Points `step` apart along a line, its ends kept, corners worn off.
pub fn smooth(l: &[P2], step: f32) -> Vec<P2> {
    let total = long(l);
    let n = (total / step).round().max(3.0) as usize;
    let mut out = vec![l[0]];
    let (mut i, mut gone) = (0, 0.0);
    for k in 1..n {
        let want = total * k as f32 / n as f32;
        while i + 2 < l.len() && gone + gap(l[i], l[i + 1]) < want {
            gone += gap(l[i], l[i + 1]);
            i += 1;
        }
        let t = ((want - gone) / gap(l[i], l[i + 1]).max(1e-4)).clamp(0.0, 1.0);
        out.push((l[i].0 + (l[i + 1].0 - l[i].0) * t, l[i].1 + (l[i + 1].1 - l[i].1) * t));
    }
    out.push(l[l.len() - 1]);
    for _ in 0..40 {
        let was = out.clone();
        for k in 1..out.len() - 1 {
            out[k] = ((was[k - 1].0 + was[k + 1].0) * 0.25 + was[k].0 * 0.5, (was[k - 1].1 + was[k + 1].1) * 0.25 + was[k].1 * 0.5);
        }
    }
    out
}

impl Front {
    /// `yaw`: how the camera will be turned; the crack starts at the left.
    pub fn new(g: &Game, land: &Land, sides: Vec<Side>, yaw: f32) -> Option<Self> {
        if sides.len() < 2 {
            return None;
        }
        let (half, cs, n) = (land.half, land.cs, land.n);
        let at = |k: f32| (k + 0.5) * cs - half;
        let cell = |v: f32| (((v + half) / cs) as usize).min(n - 1);
        let d: Vec<Vec<f32>> = sides
            .iter()
            .map(|s| {
                let from: Vec<usize> = s.starts.iter().map(|&(x, z)| cell(z) * n + cell(x)).collect();
                let mut v = ways(&land.cost, n, &from);
                blur(&mut v, n, 2, 3);
                v
            })
            .collect();

        // Every border of two sides, as far as no third is nearer.
        let mut lines: Vec<(Vec<P2>, [usize; 2])> = Vec::new();
        for a in 0..sides.len() {
            for b in a + 1..sides.len() {
                let mut bits: Vec<[P2; 2]> = Vec::new();
                let dif = |i: usize| d[a][i] - d[b][i];
                for i in (0..n * (n - 1)).filter(|i| i % n < n - 1) {
                    let c = [i, i + 1, i + n + 1, i + n];
                    let v = c.map(dif);
                    if v.iter().all(|v| *v > 0.0) || v.iter().all(|v| *v <= 0.0) {
                        continue;
                    }
                    // Where the sign changes on the cell's four edges; and how
                    // much farther any third side has it there.
                    let mut cuts: Vec<(P2, f32)> = Vec::new();
                    for k in 0..4 {
                        let (p, q) = (c[k].min(c[(k + 1) % 4]), c[k].max(c[(k + 1) % 4]));
                        let (u, w) = (dif(p), dif(q));
                        if (u > 0.0) == (w > 0.0) {
                            continue;
                        }
                        let s = u / (u - w);
                        let mix = |x: f32, y: f32| x + (y - x) * s;
                        let pos = (mix(at((p % n) as f32), at((q % n) as f32)), mix(at((p / n) as f32), at((q / n) as f32)));
                        let own = mix(d[a][p], d[a][q]);
                        let room = (0..sides.len()).filter(|o| *o != a && *o != b).map(|o| mix(d[o][p], d[o][q]) - own).fold(f32::MAX, f32::min);
                        cuts.push((pos, room));
                    }
                    for w in cuts.chunks_exact(2) {
                        let ((p, r), (q, s)) = (w[0], w[1]);
                        match (r >= 0.0, s >= 0.0) {
                            (true, true) => bits.push([p, q]),
                            (false, false) => {}
                            (keep, _) => {
                                let k = r / (r - s);
                                let mid = (p.0 + (q.0 - p.0) * k, p.1 + (q.1 - p.1) * k);
                                bits.push(if keep { [p, mid] } else { [mid, q] });
                            }
                        }
                    }
                }
                lines.extend(chains(bits).into_iter().map(|l| (l, [a, b])));
            }
        }
        // Rings round a single spot are only noise.
        lines.retain(|(l, _)| long(l) > cs * 2.0 && gap(l[0], l[l.len() - 1]) > cs * 0.5);

        // The ends that meet in one place become one place.
        let rim = |p: P2| p.0.abs().max(p.1.abs()) > half - cs * 1.6;
        let mut nodes: Vec<(P2, usize)> = Vec::new();
        let mut ends: Vec<[usize; 2]> = Vec::new();
        for (l, _) in &lines {
            ends.push([l[0], l[l.len() - 1]].map(|p| match nodes.iter().position(|(q, k)| gap(*q, p) < cs * if *k == 0 { 1.0 } else { 4.0 } && rim(p) == (*k == 0)) {
                Some(i) => {
                    let (q, k) = nodes[i];
                    let c = k.max(1) as f32;
                    nodes[i] = (((q.0 * c + p.0) / (c + 1.0), (q.1 * c + p.1) / (c + 1.0)), if k == 0 { 0 } else { k + 1 });
                    i
                }
                None => {
                    nodes.push((p, usize::from(!rim(p))));
                    nodes.len() - 1
                }
            }));
        }
        let mut kept: Vec<(Vec<P2>, [usize; 2], [usize; 2])> = Vec::new();
        for ((mut l, of), e) in lines.into_iter().zip(ends) {
            if e[0] == e[1] {
                continue;
            }
            let last = l.len() - 1;
            (l[0], l[last]) = (nodes[e[0]].0, nodes[e[1]].0);
            kept.push((smooth(&l, half / 90.0), of, e));
        }
        // Short bits that end nowhere.
        let count = |k: &[(Vec<P2>, [usize; 2], [usize; 2])], n: usize| k.iter().filter(|l| l.2.contains(&n)).count();
        let stray: Vec<bool> = kept.iter().map(|l| long(&l.0) < half * 0.16 && l.2.iter().any(|e| nodes[*e].1 > 0 && count(&kept, *e) == 1)).collect();
        let mut s = stray.iter();
        kept.retain(|_| !s.next().unwrap());
        if kept.is_empty() {
            return None;
        }

        // How far along the crack each end is, from the outer end most to the left.
        let left = |p: P2| p.0 * yaw.cos() - p.1 * yaw.sin();
        let mut when = vec![f32::MAX; nodes.len()];
        loop {
            let open = |e: &usize| when[*e] == f32::MAX;
            let lone = |e: &usize| count(&kept, *e) == 1;
            let Some(root) = kept.iter().flat_map(|l| l.2).filter(open).min_by(|a, b| (!lone(a), left(nodes[*a].0)).partial_cmp(&(!lone(b), left(nodes[*b].0))).unwrap()) else { break };
            when[root] = 0.0;
            for _ in 0..kept.len() {
                for (l, _, e) in &kept {
                    let far = long(l);
                    for (a, b) in [(e[0], e[1]), (e[1], e[0])] {
                        if when[a] != f32::MAX {
                            when[b] = when[b].min(when[a] + far);
                        }
                    }
                }
            }
        }
        let height = |p: P2| crate::world::ground(g, p.0, p.1);
        let mut runs = Vec::new();
        for (k, (l, of, e)) in kept.iter().enumerate() {
            let far = long(l);
            let mut gone = 0.0;
            let pts: Vec<Point> = (0..l.len())
                .map(|i| {
                    gone += if i > 0 { gap(l[i - 1], l[i]) } else { 0.0 };
                    let (a, b) = (l[i.saturating_sub(1)], l[(i + 1).min(l.len() - 1)]);
                    let len = gap(a, b).max(1e-4);
                    let p = l[i];
                    Point {
                        at: Vec3::new(p.0, height(p) + 0.6, p.1),
                        side: Vec3::new(-(b.1 - a.1) / len, 0.0, (b.0 - a.0) / len),
                        when: (when[e[0]] + gone).min(when[e[1]] + far - gone),
                        wide: 1.0 - 0.9 * sstep(0.86, 0.985, p.0.abs().max(p.1.abs()) / half),
                    }
                })
                .collect();
            // Which of the two lies to the right of its middle.
            let mid = &pts[pts.len() / 2];
            let q = mid.at + mid.side * cs * 3.0;
            let i = cell(q.z.clamp(-half, half - 0.1)) * n + cell(q.x.clamp(-half, half - 0.1));
            let of = if d[of[0]][i] < d[of[1]][i] { [of[1], of[0]] } else { *of };
            runs.push(Run { pts, of, seed: k as u32 * 977 + 13 });
        }
        let last = runs.iter().flat_map(|r| &r.pts).map(|p| p.when).fold(1.0, f32::max);
        runs.iter_mut().flat_map(|r| &mut r.pts).for_each(|p| p.when /= last);

        let all: Vec<(P2, f32)> = runs.iter().flat_map(|r| &r.pts).step_by(2).map(|p| ((p.at.x, p.at.z), p.when)).collect();
        let tint = (0..TINT * TINT)
            .map(|i| {
                let v = |k: usize| (k as f32 / (TINT - 1) as f32 * 2.0 - 1.0) * (half - 0.5);
                let p = (v(i % TINT), v(i / TINT));
                let c = cell(p.1) * n + cell(p.0);
                let side = (0..sides.len()).min_by(|a, b| d[*a][c].total_cmp(&d[*b][c])).unwrap_or(0);
                let (far, when) = all.iter().map(|(q, w)| (gap(*q, p), *w)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((0.0, 0.0));
                // A little level ground round it, or slopes would show the grid.
                let y = [(0.0, 0.0), (4.0, 0.0), (-4.0, 0.0), (0.0, 4.0), (0.0, -4.0)].iter().map(|o| height((p.0 + o.0, p.1 + o.1))).sum::<f32>() / 5.0;
                Spot { at: Vec3::new(p.0, y + 0.5, p.1), side, when, far: (far / (half * 0.9)).min(1.0), edge: 1.0 - sstep(0.84, 0.99, p.0.abs().max(p.1.abs()) / half) }
            })
            .collect();
        Some(Self { runs, tint, cols: sides.iter().map(|s| s.col).collect() })
    }

    /// The line's points on the ground.
    pub fn points(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.runs.iter().flat_map(|r| &r.pts).map(|p| p.at)
    }

    /// How far a place is from the line.
    pub fn near(&self, x: f32, z: f32) -> f32 {
        self.points().map(|p| (p.x - x).hypot(p.z - z)).fold(f32::MAX, f32::min)
    }

    /// `t` seconds into it, grown over `grow` seconds; `fade` for all of it.
    pub fn draw(&self, p: &egui::Painter, cam: &Camera, rect: Rect, t: f32, grow: f32, fade: f32) {
        if t <= 0.0 || fade <= 0.0 {
            return;
        }
        // It tears fast at first and slows down.
        let ease = |k: f32| 1.0 - (1.0 - k.clamp(0.0, 1.0)).powf(1.7);
        let tip = ease(t / grow) * 1.02;
        // When the tip was at a place, in seconds.
        let hit = |when: f32| (1.0 - (1.0 - (when / 1.02).min(1.0)).powf(1.0 / 1.7)) * grow;

        let mut land = egui::Mesh::default();
        land.vertices.reserve(TINT * TINT);
        for s in &self.tint {
            let age = t - hit(s.when) - s.far * FLOOD;
            // A bright rim runs ahead of the colour as it spreads.
            let rim = (1.0 - (age - 0.12).abs() / 0.2).max(0.0) * 0.16;
            let a = (sstep(0.0, 0.4, age) * (0.46 - 0.26 * s.far.sqrt()) + rim) * fade * s.edge;
            let c = theme::mix(self.cols[s.side], Color32::WHITE, rim * 1.6);
            land.colored_vertex(cam.project(s.at).unwrap_or(pos2(-4000.0, -4000.0)), theme::alpha(c, a));
        }
        for i in (0..TINT * (TINT - 1)).filter(|i| i % TINT < TINT - 1) {
            let i = i as u32;
            let w = TINT as u32;
            land.add_triangle(i, i + 1, i + w);
            land.add_triangle(i + 1, i + w + 1, i + w);
        }
        p.add(Shape::mesh(land));

        // Its widths are meant in points of a 900 point window, seen from here.
        let u = rect.height() / 900.0;
        let flick = |k: f32| 0.88 + 0.12 * (t * 7.0 + k * 9.0).sin() * (t * 4.3 + k * 5.0).cos();
        let mut glow = egui::Mesh::default();
        let mut mesh = egui::Mesh::default();
        let mut hot = egui::Mesh::default();
        let mut heads: Vec<Pos2> = Vec::new();
        for r in &self.runs {
            let n = r.pts.len();
            let mut spine: Vec<Option<(Pos2, Vec2, f32)>> = Vec::with_capacity(n);
            for (i, q) in r.pts.iter().enumerate() {
                // Torn, not drawn with a ruler: the ends stay where lines meet.
                let ends = (i.min(n - 1 - i) as f32 / 4.0).min(1.0);
                let k = r.seed + i as u32;
                let off = ((hash(k) - 0.5) * 1.5 + (hash(r.seed * 3 + i as u32 / 3) - 0.5) * 2.4) * ends;
                let near = (cam.eye() - q.at).length().max(1.0);
                let metre = rect.height() / (2.0 * cam.lens[1] * near);
                let shown = tip >= q.when;
                let at = q.at + q.side * off * 3.4 * u / metre;
                spine.push(shown.then(|| cam.project(at).zip(cam.project(at + q.side))).flatten().map(|(a, b)| {
                    // Thin at the tip, and full a moment later.
                    let ripe = sstep(-0.02, 0.4, t - hit(q.when)) * 0.85 + 0.15;
                    (a, (b - a).normalized(), ripe * q.wide * (0.72 + 0.56 * hash(k ^ 77)) * (cam.distance / near).clamp(0.7, 1.4))
                }));
            }
            let strip = |m: &mut egui::Mesh, col: &dyn Fn(usize, f32) -> Color32, cross: &[f32], ragged: f32| {
                let c = cross.len() as u32;
                let mut was = false;
                for (i, s) in spine.iter().enumerate() {
                    let Some((at, side, w)) = s else {
                        was = false;
                        continue;
                    };
                    let from = m.vertices.len() as u32;
                    for (k, x) in cross.iter().enumerate() {
                        let rough = 1.0 + ragged * (hash(r.seed * 5 + i as u32 * 8 + k as u32) - 0.5);
                        m.colored_vertex(*at + *side * *x * *w * rough * u, col(i, *x));
                    }
                    if was {
                        for k in 0..c - 1 {
                            let (a, b) = (from - c + k, from + k);
                            m.add_triangle(a, a + 1, b);
                            m.add_triangle(a + 1, b + 1, b);
                        }
                    }
                    was = true;
                }
            };
            let add = |c: Color32, k: f32| {
                let k = k * fade;
                Color32::from_rgba_premultiplied((f32::from(c.r()) * k) as u8, (f32::from(c.g()) * k) as u8, (f32::from(c.b()) * k) as u8, 0)
            };
            let fire = theme::hex(0xff7a1e);
            strip(&mut glow, &|i, x| add(fire, if x.abs() > 40.0 { 0.0 } else if x == 0.0 { 0.62 * flick(i as f32) } else { 0.2 }), &[-46.0, -18.0, 0.0, 18.0, 46.0], 0.0);
            // Each side's edge of it in the side's colour.
            for (s, sign) in [(r.of[0], -1.0f32), (r.of[1], 1.0)] {
                let c = theme::mix(self.cols[s], Color32::WHITE, 0.28);
                strip(&mut mesh, &|_, x| theme::alpha(c, if x.abs() > 14.5 { 0.0 } else { 0.95 } * fade), &[15.0 * sign, 14.0 * sign, 6.0 * sign], 0.0);
            }
            strip(&mut mesh, &|_, _| theme::alpha(theme::hex(0x1a0d08), 0.92 * fade), &[-8.4, 0.0, 8.4], 0.55);
            strip(&mut hot, &|i, x| theme::alpha(if x == 0.0 { theme::hex(0xfff3c4) } else { theme::hex(0xff8a24) }, fade * flick(i as f32 * 0.7).min(1.0)), &[-4.4, 0.0, 4.4], 0.9);
            // Small cracks running off it.
            for i in (3..n.saturating_sub(3)).filter(|i| hash(r.seed * 7 + *i as u32) < 0.24) {
                let Some((from, side, _)) = spine[i].filter(|_| r.pts[i].wide > 0.6) else { continue };
                let age = t - hit(r.pts[i].when);
                let k = r.seed * 11 + i as u32 * 16;
                let sign = if hash(k) < 0.5 { -1.0 } else { 1.0 };
                let along = Vec2::new(side.y, -side.x) * if hash(k + 1) < 0.5 { -1.0 } else { 1.0 };
                let mut at = from;
                let steps = 3 + (hash(k + 2) * 3.0) as u32;
                let mut line = vec![at];
                for s in 0..steps {
                    let grown = ((age * 9.0) - s as f32).clamp(0.0, 1.0);
                    if grown <= 0.0 {
                        break;
                    }
                    let lean = hash(k + 3 + s) * 1.1;
                    at += (side * sign * (1.0 - lean * 0.35) + along * lean).normalized() * (9.0 + 9.0 * hash(k + 9 + s)) * u * grown;
                    line.push(at);
                }
                let m = line.len() as f32;
                for (s, w) in line.windows(2).enumerate() {
                    let thin = 1.0 - s as f32 / m;
                    for (wide, c) in [(5.0, theme::alpha(theme::hex(0x1a0d08), 0.8 * fade)), (1.7, theme::alpha(theme::hex(0xffa040), 0.95 * fade))] {
                        p.line_segment([w[0], w[1]], egui::Stroke::new(wide * thin * u, c));
                    }
                }
            }
            for i in 1..n {
                let (a, b) = (r.pts[i - 1].when, r.pts[i].when);
                if t < grow && (tip >= a) != (tip >= b) {
                    if let Some(at) = cam.project(r.pts[i].at) {
                        heads.push(at);
                    }
                }
            }
        }
        p.add(Shape::mesh(glow));
        p.add(Shape::mesh(mesh));
        p.add(Shape::mesh(hot));
        // Where it is tearing right now: a flare and sparks.
        for (h, at) in heads.iter().enumerate() {
            let mut m = egui::Mesh::default();
            let r = (46.0 + 8.0 * (t * 31.0).sin()) * u;
            m.colored_vertex(*at, Color32::from_rgba_premultiplied((255.0 * fade) as u8, (214.0 * fade) as u8, (130.0 * fade) as u8, 0));
            for k in 0..24u32 {
                m.colored_vertex(*at + Vec2::angled(k as f32 / 24.0 * std::f32::consts::TAU) * r, Color32::TRANSPARENT);
                m.add_triangle(0, k + 1, (k + 1) % 24 + 1);
            }
            p.add(Shape::mesh(m));
            for k in 0..14u32 {
                let life = (t * 2.6 + k as f32 / 14.0).fract();
                let k = k * 31 + h as u32 * 7 + (t * 2.6 + k as f32 / 14.0) as u32 * 101;
                let dir = Vec2::new((hash(k) - 0.5) * 2.0, -0.5 - hash(k + 1) * 0.9);
                let fly = (60.0 + 60.0 * hash(k + 2)) * u;
                let q = *at + dir * fly * life + Vec2::new(0.0, 90.0 * u * life * life);
                let c = theme::alpha(theme::hex(0xffd070), (1.0 - life) * fade);
                p.add(epaint::CircleShape::filled(q, (2.6 - 1.8 * life) * u, c));
            }
        }
    }
}
