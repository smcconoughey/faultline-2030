//! Ground dug over: trench lines, and the smaller works that churn up what
//! they stand in. What has been seen of them is listed here as the match
//! goes; each change is painted once into the third layer of the land
//! texture and lifts the terrain where earth is thrown up. The ground shader
//! (`digs.wgsl`) cuts the slot and does the rest.
use crate::assets3d::World;
use crate::dressing::vnoise;
use crate::land::{half_float, MARGIN};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    Trench,
    /// A building's footprint, and how far round it and how high the earth
    /// is turned over.
    Works { hx: f32, hz: f32, yaw: f32, reach: f32, heap: f32 },
    /// A gun's pit: a bank round three sides of it, higher with each of four stages.
    Pit { hx: f32, hz: f32, yaw: f32 },
}

#[derive(Clone, PartialEq, Debug)]
pub struct Dig {
    pub id: u32,
    pub what: What,
    pub stage: u8,
    /// Firing positions of a trench in order; the middle of anything else.
    pub at: Vec<(f32, f32)>,
    pub front: (f32, f32),
}

#[derive(Default, Clone)]
pub struct Digs {
    pub list: Vec<Dig>,
    pub rev: u32,
}

/// Half the slot's width, how deep it is and how high the spoil stands, and
/// how far out the ground is worn, by stage. Wider than deep, or all one sees
/// from above is the dark far wall.
pub fn size(stage: u8) -> (f32, f32, f32, f32) {
    match stage {
        0 => (0.0, 0.0, 0.0, 0.0),
        1 => (0.6, 0.34, 0.2, 3.0),
        2 => (0.7, 0.5, 0.32, 3.8),
        3 => (0.74, 0.6, 0.42, 4.6),
        _ => (0.76, 0.64, 0.46, 5.2),
    }
}

type P2 = (f32, f32);

/// The line a trench is dug along, on past both end positions, and the run
/// back from it to its dugout.
pub struct Line {
    pub pts: Vec<P2>,
    pub run: Option<[P2; 2]>,
}

pub fn line(stage: u8, slots: &[P2], front: P2) -> Line {
    let (a, b) = (slots[0], slots[slots.len() - 1]);
    let l = (b.0 - a.0).hypot(b.1 - a.1).max(0.01);
    let (lx, lz) = ((b.0 - a.0) / l * 1.6, (b.1 - a.1) / l * 1.6);
    let mut pts = vec![(a.0 - lx, a.1 - lz)];
    pts.extend(slots);
    pts.push((b.0 + lx, b.1 + lz));
    let n = slots.len() as f32;
    let (cx, cz) = (slots.iter().map(|p| p.0).sum::<f32>() / n, slots.iter().map(|p| p.1).sum::<f32>() / n);
    let run = slots
        .iter()
        .filter(|p| stage >= 2 && (p.0 - cx) * front.0 + (p.1 - cz) * front.1 <= 0.0)
        .min_by(|p, q| (p.0 - cx).hypot(p.1 - cz).total_cmp(&(q.0 - cx).hypot(q.1 - cz)))
        .map(|p| [*p, (p.0 - front.0 * 3.6, p.1 - front.1 * 3.6)]);
    Line { pts, run }
}

fn sstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Nearest point of a-b to p: how far off it is, and which way.
pub fn off(p: P2, a: P2, b: P2) -> (f32, P2) {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dz) / (dx * dx + dz * dz).max(1e-6)).clamp(0.0, 1.0);
    let v = (p.0 - a.0 - dx * t, p.1 - a.1 - dz * t);
    (v.0.hypot(v.1), v)
}

/// How far a point is from the middle of a trench's slot.
pub fn out_of(slots: &[P2], front: P2, stage: u8, p: P2) -> f32 {
    let l = line(stage, slots, front);
    let runs = l.pts.windows(2).map(|w| off(p, w[0], w[1]).0).chain(l.run.map(|r| off(p, r[0], r[1]).0));
    runs.fold(f32::MAX, f32::min)
}

/// Off a texel of the road layer and one of the yards': metres in from the edge
/// of the nearest road or yard, and whether it is a yard.
pub fn road_edge(t: [u16; 4], y: [u16; 4]) -> (f32, bool) {
    let of = |h: u16| {
        let h = u32::from(h);
        if h & 0x7c00 == 0 { 0.0 } else { f32::from_bits((h & 0x8000) << 16 | ((h >> 10 & 31) + 112) << 23 | (h & 0x3ff) << 13) }
    };
    let (road, yard) = (of(t[2]), of(y[2]));
    (road.max(yard), yard > road)
}

/// Beyond this nothing of a slot shows.
const FAR: f32 = 8.0;

impl Digs {
    /// What the match shows now: put in place of what was listed before if
    /// anything differs.
    pub fn now(&self, list: Vec<Dig>) -> Option<Digs> {
        (list != self.list).then(|| Digs { list, rev: self.rev + 1 })
    }

    /// Whether a trench runs within so many metres of a point.
    pub fn trench_at(&self, p: P2, within: f32) -> bool {
        let near = |d: &&Dig| d.what == What::Trench && d.at.first().is_some_and(|a| (a.0 - p.0).hypot(a.1 - p.1) < 60.0);
        self.list.iter().filter(near).any(|d| out_of(&d.at, d.front, d.stage, p) < within)
    }
}

/// How far round a building of this role the ground is dug and trodden, and
/// how high earth is banked against it.
pub fn works(role: &str) -> Option<(f32, f32)> {
    Some(match role {
        "sandbag" => (1.5, 0.1),
        "wire" => (1.0, 0.0),
        "mgnest" => (1.9, 0.24),
        "bunker" | "pillbox" => (2.3, 0.3),
        "turret" | "aa" | "tunnel" => (2.1, 0.16),
        "hillgun" => (2.6, 0.2),
        "traps" => (1.4, 0.1),
        "tower" => (1.7, 0.08),
        "mine" | "ied" => (0.8, 0.05),
        _ => return None,
    })
}

impl Dig {
    /// Ground it can touch, without its path: x from, z from, x to, z to.
    fn area(&self) -> [f32; 4] {
        let r = match self.what {
            What::Trench => 11.5,
            What::Works { hx, hz, reach, .. } => hx.hypot(hz) + reach + 4.0,
            What::Pit { hx, hz, .. } => hx.hypot(hz) + 8.0,
        };
        let f = |k: fn(&P2) -> f32, m: fn(f32, f32) -> f32, from: f32| self.at.iter().map(k).fold(from, m);
        [f(|p| p.0, f32::min, f32::MAX) - r, f(|p| p.1, f32::min, f32::MAX) - r, f(|p| p.0, f32::max, f32::MIN) + r, f(|p| p.1, f32::max, f32::MIN) + r]
    }
}

/// The dug layer of the land texture. Per texel: metres to the middle of a
/// slot, height of the thrown earth, half the slot's width, and wear.
pub struct Paint {
    px: Vec<[f32; 4]>,
    size: usize,
    ld: f32,
    ts: f32,
    done: Vec<Dig>,
    /// Each trench's way back, and whether it leads to a yard.
    paths: HashMap<u32, (Vec<P2>, bool)>,
    /// Ground paved since the works on it were painted.
    paved: Vec<[f32; 4]>,
    pub rev: u32,
}

/// Texels to upload: x from, z from, width, height, and the land they cover.
pub struct Patch {
    pub at: [u32; 4],
    pub texels: Vec<[u16; 4]>,
    pub area: [f32; 4],
}

impl Paint {
    pub fn new(size: usize, half: f32) -> Self {
        let ld = half + MARGIN;
        Self { px: vec![[FAR, 0.0, 0.0, 0.0]; size * size], size, ld, ts: ld * 2.0 / size as f32, done: Vec::new(), paths: HashMap::new(), paved: Vec::new(), rev: 0 }
    }

    /// The layer with nothing dug, for making the texture.
    pub fn blank(size: usize) -> Vec<u16> {
        [half_float(FAR), 0, 0, 0].repeat(size * size)
    }

    fn sample(&self, x: f32, z: f32) -> [f32; 4] {
        let c = |v: f32| ((v + self.ld) / self.ts - 0.5).clamp(0.0, self.size as f32 - 1.001);
        let (fx, fz) = (c(x), c(z));
        let (ix, iz) = (fx as usize, fz as usize);
        let (tx, tz) = (fx - ix as f32, fz - iz as f32);
        let at = |a: usize, b: usize| self.px[(iz + b) * self.size + ix + a];
        std::array::from_fn(|k| {
            let row = |b: usize| at(0, b)[k] + (at(1, b)[k] - at(0, b)[k]) * tx;
            row(0) + (row(1) - row(0)) * tz
        })
    }

    /// How far thrown earth lifts the ground here.
    pub fn lift(&self, x: f32, z: f32) -> f32 {
        self.sample(x, z)[1]
    }

    /// Nothing grows here any more.
    pub fn bare(&self, x: f32, z: f32) -> bool {
        let t = self.sample(x, z);
        t[3] > 0.45 || t[1] > 0.05 || t[0] < t[2] + 0.4
    }

    /// One texel, as painted.
    pub fn texel(&self, i: usize) -> [f32; 4] {
        self.px[i]
    }

    pub fn untouched(&self) -> bool {
        self.done.is_empty()
    }

    /// A yard has been laid here: works standing on it get clean paving.
    pub fn pave(&mut self, area: [f32; 4]) {
        if self.done.iter().any(|d| d.what != What::Trench && d.at.iter().any(|p| p.0 > area[0] && p.0 < area[2] && p.1 > area[1] && p.1 < area[3])) {
            self.paved.push(area);
        }
    }

    pub fn behind(&self, digs: &Digs) -> bool {
        digs.rev != self.rev || !self.paved.is_empty()
    }

    /// Catch up with `digs`. `road` is `road_edge` of a texel.
    pub fn catch_up(&mut self, digs: &Digs, w: &World, road: impl Fn(usize) -> (f32, bool)) -> Vec<Patch> {
        self.rev = digs.rev;
        let mut areas = std::mem::take(&mut self.paved);
        let mut touch = |d: &Dig, paths: &HashMap<u32, (Vec<P2>, bool)>| {
            let mut a = d.area();
            for p in paths.get(&d.id).into_iter().flat_map(|p| &p.0) {
                a = [a[0].min(p.0 - 2.0), a[1].min(p.1 - 2.0), a[2].max(p.0 + 2.0), a[3].max(p.1 + 2.0)];
            }
            areas.push(a);
        };
        for d in self.done.iter().filter(|d| !digs.list.contains(d)) {
            touch(d, &self.paths);
        }
        for d in digs.list.iter().filter(|d| !self.done.contains(d)) {
            if d.what == What::Trench && self.paths.get(&d.id).is_none_or(|p| !p.1) {
                let p = self.path(d, w, &road);
                self.paths.insert(d.id, p);
            }
            touch(d, &self.paths);
        }
        self.done.clone_from(&digs.list);
        areas.into_iter().map(|a| self.redo(a, &road)).collect()
    }

    /// The way men go from a trench's back: to their yard if it is near, or
    /// else the nearest road.
    fn path(&self, d: &Dig, w: &World, road: &impl Fn(usize) -> (f32, bool)) -> (Vec<P2>, bool) {
        let l = line(2, &d.at, d.front);
        let Some([_, end]) = l.run else { return (Vec::new(), true) };
        let from = (end.0 + d.front.1 * 1.7, end.1 - d.front.0 * 1.7);
        let back = (-d.front.0).atan2(-d.front.1);
        let mut best: Option<(f32, f32, f32, bool)> = None;
        for k in -14..=14 {
            let turn = k as f32 * 0.14;
            let (s, c) = (back + turn).sin_cos();
            let mut was = w.height(from.0, from.1);
            'way: for step in 1..75 {
                let r = step as f32;
                let (x, z) = (from.0 + s * r, from.1 + c * r);
                let h = w.height(x, z);
                if h < 0.3 || (h - was).abs() > 0.7 || x.abs().max(z.abs()) > w.half - 4.0 {
                    break;
                }
                for c in &w.civ {
                    if (c.x - x).hypot(c.z - z) < c.w.max(c.d) * 0.5 + 1.0 {
                        break 'way;
                    }
                }
                was = h;
                let cell = |v: f32| ((v + self.ld) / self.ts) as usize;
                let (edge, yard) = road(cell(z) * self.size + cell(x));
                if edge > 0.0 {
                    let cost = r * (1.0 + 0.25 * turn.abs()) + if yard { 0.0 } else { 45.0 };
                    if best.is_none_or(|b| cost < b.0) {
                        best = Some((cost, turn, r, yard));
                    }
                    if yard {
                        break;
                    }
                }
            }
        }
        let (_, turn, len, yard) = best.unwrap_or((0.0, 0.0, 9.0, false));
        let (s, c) = (back + turn).sin_cos();
        // It wanders a little, as paths do.
        let n = (len / 2.0).ceil().max(2.0);
        let mut out = vec![end];
        out.extend((0..=n as usize).map(|k| {
            let t = k as f32 / n;
            let sway = (vnoise(from.0 * 0.7 + t * len * 0.16, from.1 * 0.7, 5) - 0.5) * 4.5 * (t * std::f32::consts::PI).sin().max(0.0) * (len / 16.0).min(1.0);
            (from.0 + s * len * t + c * sway, from.1 + c * len * t - s * sway)
        }));
        (out, yard)
    }

    fn redo(&mut self, area: [f32; 4], road: &impl Fn(usize) -> (f32, bool)) -> Patch {
        let cell = |v: f32| ((v + self.ld) / self.ts).clamp(0.0, self.size as f32 - 1.0) as usize;
        let (x0, z0, x1, z1) = (cell(area[0]), cell(area[1]), cell(area[2]) + 1, cell(area[3]) + 1);
        let hit = |a: [f32; 4]| a[0] < area[2] && a[2] > area[0] && a[1] < area[3] && a[3] > area[1];
        let near: Vec<(&Dig, Option<Line>)> = self.done.iter().filter(|d| hit(d.area())).map(|d| (d, (d.what == What::Trench).then(|| line(d.stage, &d.at, d.front)))).collect();
        let paths: Vec<&Vec<P2>> = self.done.iter().filter_map(|d| self.paths.get(&d.id)).map(|p| &p.0).filter(|p| p.len() > 1).collect();
        let mut texels = Vec::with_capacity((x1 - x0) * (z1 - z0));
        let mut fresh = Vec::with_capacity(texels.capacity());
        for iz in z0..z1 {
            for ix in x0..x1 {
                let (x, z) = ((ix as f32 + 0.5) * self.ts - self.ld, (iz as f32 + 0.5) * self.ts - self.ld);
                let (n1, n2) = lumps((x, z));
                // No earth turned over on anything paved.
                let soft = 1.0 - sstep(-0.9, 0.1, road(iz * self.size + ix).0);
                let mut t = [FAR, 0.0f32, 0.0, 0.0f32];
                for (d, l) in &near {
                    match (d.what, l) {
                        (What::Trench, Some(l)) => trench(l, &d.at, d.front, d.stage, (x, z), &mut t),
                        (What::Works { hx, hz, yaw, reach, heap }, _) => {
                            let (s, c) = yaw.sin_cos();
                            let (dx, dz) = (x - d.at[0].0, z - d.at[0].1);
                            // Well rounded: feet cut the corners.
                            let r = hx.min(hz) * 0.9;
                            let (qx, qz) = ((dx * c - dz * s).abs() - hx + r, (dx * s + dz * c).abs() - hz + r);
                            let e = qx.max(qz).min(0.0) + qx.max(0.0).hypot(qz.max(0.0)) - r;
                            t[1] = t[1].max(soft * heap * (1.0 - sstep(0.1, reach * 0.8, e + (n2 - 0.5) * 0.5)) * (0.55 + 0.6 * n1));
                            t[3] = t[3].max(soft * 0.8 * (1.0 - sstep(-0.4, reach + 2.0, e + (n1 - 0.5) * 1.4)).powf(1.5));
                        }
                        (What::Pit { hx, hz, yaw }, _) => {
                            let (s, c) = yaw.sin_cos();
                            let (dx, dz) = (x - d.at[0].0, z - d.at[0].1);
                            let (lx, lz) = (dx * c - dz * s, dx * s + dz * c);
                            let r = hx.min(hz) * 0.9;
                            let (qx, qz) = (lx.abs() - hx + r, lz.abs() - hz + r);
                            let e = qx.max(qz).min(0.0) + qx.max(0.0).hypot(qz.max(0.0)) - r;
                            let up = f32::from(d.stage) / 4.0;
                            // Open behind, where it drove in.
                            let shut = sstep(hx * 0.6, hx * 1.2, lx.abs()).max(sstep(-hz, -hz * 0.4, lz));
                            let bank = sstep(0.0, 0.85, e + (n2 - 0.5) * 0.3) * (1.0 - sstep(1.0, 2.9, e + (n1 - 0.5) * 0.9));
                            t[1] = t[1].max(soft * 0.98 * up * bank * shut * (0.62 + 0.55 * n1));
                            t[3] = t[3].max(soft * (0.35 + 0.6 * up) * (1.0 - sstep(-0.2, 5.4, e + (n1 - 0.5) * 1.8)).powf(1.35));
                        }
                        _ => {}
                    }
                }
                for p in &paths {
                    // Comes out of the grass and is lost in it again.
                    let whole: f32 = p.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum();
                    let mut gone = 0.0;
                    for w in p.windows(2) {
                        let (l, (e, _)) = ((w[1].0 - w[0].0).hypot(w[1].1 - w[0].1), off((x, z), w[0], w[1]));
                        if e < 2.4 {
                            let s = gone + (((x - w[0].0) * (w[1].0 - w[0].0) + (z - w[0].1) * (w[1].1 - w[0].1)) / l.max(0.01)).clamp(0.0, l);
                            let k = sstep(0.0, 4.0, s) * (1.0 - sstep(whole - whole.min(16.0) * 0.6, whole, s));
                            t[3] = t[3].max(0.62 * k * (1.0 - sstep(0.1, 2.0, e + (n2 - 0.5) * 0.5)));
                        }
                        gone += l;
                    }
                }
                // Another line's spoil never lies in an open slot.
                t[1] *= sstep(t[2] - 0.1, t[2] + 0.5, t[0]);
                fresh.push((iz * self.size + ix, t));
                texels.push(t.map(half_float));
            }
        }
        for (i, t) in fresh {
            self.px[i] = t;
        }
        Patch { at: [x0 as u32, z0 as u32, (x1 - x0) as u32, (z1 - z0) as u32], texels, area }
    }
}

fn lumps(p: P2) -> (f32, f32) {
    (vnoise(p.0 * 0.6, p.1 * 0.6, 21), vnoise(p.0 * 1.5, p.1 * 1.5, 22))
}

fn trench(l: &Line, slots: &[P2], front: P2, stage: u8, p: P2, t: &mut [f32; 4]) {
    let (hw, _, heap, worn) = size(stage);
    let (n1, n2) = lumps(p);
    let mut best = (99.0f32, 0.0f32);
    for w in l.pts.windows(2) {
        let (e, v) = off(p, w[0], w[1]);
        if e < best.0 {
            best = (e, ((v.0 * front.0 + v.1 * front.1) / e.max(0.3)).clamp(-1.0, 1.0));
        }
    }
    // The bays men fire from are dug wider.
    for b in slots {
        best.0 = best.0.min((p.0 - b.0).hypot(p.1 - b.1) - 0.16);
    }
    if let Some(r) = l.run {
        let (e, _) = off(p, r[0], r[1]);
        if e + 0.08 < best.0 {
            best = (e + 0.08, -0.5);
        }
        // Earth banked up round the dugout, clear of its roof.
        let e = off(p, (r[1].0 - front.0 * 0.4, r[1].1 - front.1 * 0.4), (r[1].0 - front.0 * 1.6, r[1].1 - front.1 * 1.6)).0;
        let (dx, dz) = (p.0 - r[1].0, p.1 - r[1].1);
        let roof = ((dx * front.1 - dz * front.0).abs() - 1.2).max((dx * front.0 + dz * front.1 + 0.93).abs() - 0.8);
        let top = 0.22 + 0.45 * sstep(0.35, 1.1, roof);
        t[1] = t[1].max(((0.4 + heap * 0.5) * (1.0 - sstep(0.9, 3.0, e + (n2 - 0.5) * 0.4)) * (0.8 + 0.4 * n1)).min(top));
        t[3] = t[3].max(0.95 * (1.0 - sstep(0.8, 5.6, e + (n1 - 0.5) * 1.6)).powf(1.4));
    }
    let (e, to) = best;
    let ahead = 0.5 + 0.5 * to;
    // Most of it goes up on the enemy's side.
    let lump = 0.6 + 0.5 * n1 + 0.25 * (n2 - 0.5);
    let bank = sstep(hw - 0.05, hw + 0.55, e) * (1.0 - sstep(1.0, 2.5 + 0.8 * ahead, e + (n2 - 0.5) * 0.7));
    t[1] = t[1].max(heap * (0.42 + 0.58 * ahead) * bank * lump);
    // Trampled hardest at the lip, and less and less out over several metres.
    t[3] = t[3].max(0.95 * (1.0 - sstep(0.6, worn + 3.2, e - 0.8 * (1.0 - ahead) + (n1 - 0.5) * 1.8)).powf(1.5));
    if e < t[0] {
        (t[0], t[2]) = (e, hw);
    }
}

/// How high the spoil of a trench lies at a point.
pub fn heaped(l: &Line, slots: &[P2], front: P2, stage: u8, p: P2) -> f32 {
    let mut t = [FAR, 0.0f32, 0.0, 0.0f32];
    trench(l, slots, front, stage, p, &mut t);
    t[1] * sstep(t[2] - 0.1, t[2] + 0.5, t[0])
}

/// Colour of the earth below the turf on a map, linear, as `digs.wgsl` has it.
pub fn soil(w: &World, look: &crate::looks::Look) -> [f32; 3] {
    let of = |k: usize| -> [f32; 3] { std::array::from_fn(|c| crate::assets3d::srgb_to_linear(w.info["layerColors"][k][c].as_f64().unwrap_or(110.0) as f32 / 255.0) * look.layers[k][c]) };
    let (turf, earth) = (of(0), of(1));
    let grey = earth[0] * 0.2126 + earth[1] * 0.7152 + earth[2] * 0.0722;
    match crate::weather::Cover::of(look) {
        crate::weather::Cover::Snow => std::array::from_fn(|c| (earth[c] + grey) * 0.5 * [0.7, 0.68, 0.68][c]),
        crate::weather::Cover::Sand => std::array::from_fn(|c| (turf[c] * 0.65 + earth[c] * 0.35) * [0.82, 0.76, 0.68][c]),
        _ => std::array::from_fn(|c| (earth[c] * 0.4 + grey * [1.16, 1.0, 0.83][c] * 0.6) * 0.72),
    }
}
