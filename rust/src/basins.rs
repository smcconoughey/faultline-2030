//! Where water stands after rain and snow drifts to. Once per match, from the
//! map's ground as it was drawn: hollows that fill, shores that go under when
//! lakes, rivers and the sea rise, and the lee where snow gathers. Comparisons
//! and plain sums only, so every machine finds the same.
use crate::terrain::TerrainMap;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::{Arc, OnceLock};

/// No water ever stands here (`Basins::bed`, `Basins::rim`).
pub const NONE: f32 = -1000.0;
/// How far open water rises in a long rain, metres.
pub const RISE: f32 = 0.9;
/// How deep any hollow gets, and one the map means to flood.
pub const PUDDLE: f32 = 0.45;
pub const DEEP: f32 = 1.7;
/// The same on rises, where most of it runs off.
const FILM: f32 = 0.08;
/// A pool this near a circle (furthest shore to the radius of as much round
/// water) shows a made shape: it drains. Smaller ones than so many vertices
/// pass, when full and while it fills.
const DISC: f64 = 1.25;
const DROP: usize = 10;
const PART: usize = 16;
/// Water one splashes through, and water that closes a way, metres.
pub const WET: f32 = 0.08;
pub const CLOSED: f32 = 0.9;
/// Ground round a start that always drains, metres.
const DRAINED: f32 = 34.0;
/// Snow on open ground after a whole blizzard, metres.
const COVER: f32 = 0.22;
/// Steps against the wind, in vertices (`WIND` in land.wgsl).
const UPWIND: [(i32, i32); 3] = [(2, 1), (4, 2), (5, 3)];

/// Low ground the map means to flood.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Hollow {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    /// Stays shallow after all, or it would cut the map in two.
    pub ford: bool,
}

/// What a terrain knows of standing water.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, Default)]
pub struct Lay {
    /// The map it came from.
    pub map: String,
    pub hollows: Vec<Hollow>,
    /// Starts in use, metres.
    pub plots: Vec<(f64, f64)>,
    /// What stands on each cell now ([`DRY`], [`SHALLOW`], [`SHUT`]); empty while all is dry.
    pub cells: crate::shared::Shared<Vec<u8>>,
    /// How much snow lies, 0 to 1000 (`Lying::snow`).
    pub snow: i64,
    #[serde(skip)]
    basins: OnceLock<Arc<Basins>>,
}

pub const DRY: u8 = 0;
pub const SHALLOW: u8 = 1;
/// Closed to boots and wheels.
pub const SHUT: u8 = 2;

impl Lay {
    /// What stands on cell `i`.
    pub fn at(&self, i: usize) -> u8 {
        self.cells.get(i).copied().unwrap_or(DRY)
    }

    /// Whether the map means this place, in metres, to flood.
    pub fn meant(&self, x: f64, z: f64) -> bool {
        self.hollows.iter().any(|h| !h.ford && (h.x - x) * (h.x - x) + (h.z - z) * (h.z - z) < h.r * h.r)
    }

    /// Look again: a hollow became a ford.
    pub fn forget(&mut self) {
        self.basins.take();
    }
}

/// Per terrain vertex, metres. Vertices a little up the bank carry the values
/// of the water beside them, so a shore line can be drawn between two of them.
#[derive(Clone, Debug)]
pub struct Basins {
    pub n: usize,
    /// Level of the water at `full` 0: the lowest point of the hollow, or the
    /// lake, river or sea at rest. [`NONE`] where no water comes.
    pub bed: Vec<f32>,
    /// The same at `full` 1000: where it spills over, or as deep as we allow.
    pub rim: Vec<f32>,
    /// How deep snow lies at `snow` 1000.
    pub drift: Vec<f32>,
    /// Cells of land where water can stand at all.
    pub low: Vec<u32>,
}

/// A float as a number that sorts the same way.
fn order(v: f32) -> u32 {
    let b = v.to_bits();
    if b >> 31 == 1 { !b } else { b | 1 << 31 }
}

impl Basins {
    /// The basins of the map this ground came from, kept with it: digging and
    /// levelling in a match change how deep water stands, not how high.
    pub fn of(t: &TerrainMap) -> Arc<Basins> {
        t.lay
            .basins
            .get_or_init(|| {
                let drawn = TerrainMap::embedded(&t.lay.map).ok();
                Arc::new(Self::find(drawn.as_ref().unwrap_or(t), &t.lay))
            })
            .clone()
    }

    fn find(t: &TerrainMap, lay: &Lay) -> Basins {
        let n = t.n;
        let w = n + 1;
        let h = t.heights();
        let count = w * w;
        // Open water, and the level of canals with locks, which keep theirs.
        let mut open = vec![false; count];
        let mut locked = vec![NONE; count];
        for cz in 0..n {
            for cx in 0..n {
                if !t.navigable_cell(cx as i32, cz as i32) {
                    continue;
                }
                let (x, z) = t.cell_center(cx as i32, cz as i32);
                let level = t.water_level(x, z) as f32;
                for i in [cz * w + cx, cz * w + cx + 1, (cz + 1) * w + cx, (cz + 1) * w + cx + 1] {
                    if t.in_pool(x, z) {
                        locked[i] = locked[i].max(level);
                    } else {
                        open[i] = true;
                    }
                }
            }
        }
        // It rises as one, over all low ground that hangs together with it.
        let mut sea: Vec<bool> = (0..count).map(|i| open[i] && locked[i] == NONE && h[i] < RISE).collect();
        let mut shore: Vec<usize> = (0..count).filter(|&i| sea[i]).collect();
        while let Some(i) = shore.pop() {
            for j in beside(i, w) {
                if !sea[j] && locked[j] == NONE && h[j] < RISE {
                    sea[j] = true;
                    shore.push(j);
                }
            }
        }
        // As high as water could stand at each place on its own, then no higher
        // than the lowest way out: outlets first, inward from there.
        let at = |i: usize| ((i % w) as f32 * 2.0 - n as f32, (i / w) as f32 * 2.0 - n as f32);
        let near = |i: usize, x: f64, z: f64, r: f32| {
            let (dx, dz) = (at(i).0 - x as f32, at(i).1 - z as f32);
            dx * dx + dz * dz < r * r
        };
        let deep: Vec<bool> = (0..count).map(|i| lay.hollows.iter().any(|k| near(i, k.x, k.z, k.r as f32))).collect();
        let drained = drained(&lay.map, n, &deep);
        let mut rim: Vec<f32> = (0..count)
            .map(|i| {
                let (x, z) = (i % w, i / w);
                if locked[i] > NONE {
                    h[i].max(locked[i])
                } else if sea[i] {
                    RISE
                } else if x < 3 || z < 3 || x + 3 > n || z + 3 > n || drained[i] || lay.plots.iter().any(|p| near(i, p.0, p.1, DRAINED)) {
                    h[i]
                } else if deep[i] && lay.hollows.iter().any(|k| !k.ford && near(i, k.x, k.z, k.r as f32)) {
                    h[i] + DEEP
                } else if rises(h, w, x, z) {
                    h[i] + FILM
                } else {
                    h[i] + PUDDLE
                }
            })
            .collect();
        let mut queue: BinaryHeap<Reverse<(u32, u32)>> = (0..count).map(|i| Reverse((order(rim[i]), i as u32))).collect();
        while let Some(Reverse((o, i))) = queue.pop() {
            let i = i as usize;
            if o != order(rim[i]) {
                continue;
            }
            for j in beside(i, w).filter(|&j| !sea[j]) {
                let v = rim[i].max(h[j]);
                if v < rim[j] {
                    rim[j] = v;
                    queue.push(Reverse((order(v), j as u32)));
                }
            }
        }
        // Water that hangs together has one level and one bed.
        let mut bed = vec![NONE; count];
        let mut seen = vec![false; count];
        let mut lake = Vec::new();
        let mut mark = vec![0u8; count];
        for s in 0..count {
            if seen[s] || rim[s] <= h[s] {
                continue;
            }
            seen[s] = true;
            lake.clear();
            lake.push(s);
            let (mut k, mut low) = (0, h[s]);
            while k < lake.len() {
                let i = lake[k];
                k += 1;
                low = low.min(h[i]);
                for j in beside(i, w) {
                    if !seen[j] && rim[j] == rim[s] && rim[j] > h[j] {
                        seen[j] = true;
                        lake.push(j);
                    }
                }
            }
            if !sea[s] && lake.len() >= DROP && rim[s] - low < CLOSED && shows_disc(&lake, h, (low, rim[s]), w, &mut mark) {
                lake.iter().for_each(|&i| rim[i] = h[i]);
                continue;
            }
            for &i in &lake {
                bed[i] = if sea[s] { 0.0 } else { low };
            }
        }
        for i in 0..count {
            if locked[i] > NONE {
                (bed[i], rim[i]) = (locked[i], locked[i]);
            } else if bed[i] == NONE {
                rim[i] = NONE;
            }
        }
        // Two steps up the bank.
        for _ in 0..2 {
            let (b, r) = (bed.clone(), rim.clone());
            for i in (0..count).filter(|&i| r[i] == NONE) {
                let (x, z) = ((i % w) as i32, (i / w) as i32);
                for (dx, dz) in crate::terrain::ROUND {
                    let (a, c) = (x + dx, z + dz);
                    if a < 0 || c < 0 || a >= w as i32 || c >= w as i32 {
                        continue;
                    }
                    let j = c as usize * w + a as usize;
                    if r[j] > rim[i] && r[j] <= h[i] {
                        (bed[i], rim[i]) = (b[j], r[j]);
                    }
                }
            }
        }
        let drift = (0..count)
            .map(|i| {
                let (x, z) = ((i % w) as i32, (i / w) as i32);
                let up = |k: (i32, i32), s: i32| {
                    let (a, c) = ((x + k.0 * s).clamp(0, n as i32), (z + k.1 * s).clamp(0, n as i32));
                    h[c as usize * w + a as usize] - h[i]
                };
                let shelter = UPWIND.iter().map(|&k| up(k, 1)).fold(0.0, f32::max);
                let bare = UPWIND.iter().chain(&[(-3, 2), (3, -2)]).map(|&k| up(k, 1)).fold(NONE, f32::max);
                let hollow = if rim[i] > h[i] && !sea[i] { rim[i] - h[i] } else { 0.0 };
                let d = COVER + ((shelter - 0.35) * 0.35).clamp(0.0, 0.6) + hollow * 0.6;
                if bare < -0.4 { d * 0.4 } else { d.min(1.0) }
            })
            .collect();
        let mut b = Basins { n, bed, rim, drift, low: Vec::new() };
        b.low = (0..n * n).filter(|&i| !t.navigable_cell((i % n) as i32, (i / n) as i32) && b.over(t, i % n, i / n, 1000) >= WET / 2.0).map(|i| i as u32).collect();
        b
    }

    /// Level of the water at a vertex, `full` 0 to 1000; [`NONE`] where there is none.
    pub fn surface(&self, i: usize, full: i64) -> f32 {
        let (bed, rim) = (self.bed[i], self.rim[i]);
        if rim == NONE { NONE } else { bed + (rim - bed) * (full.clamp(0, 1000) as f32 / 1000.0) }
    }

    /// How deep it stands over ground of height `h`, 0 where that is dry.
    pub fn depth(&self, i: usize, h: f32, full: i64) -> f32 {
        (self.surface(i, full) - h).max(0.0)
    }

    /// How deep the snow lies at a vertex, `snow` 0 to 1000.
    pub fn snow(&self, i: usize, snow: i64) -> f32 {
        self.drift[i] * (snow.clamp(0, 1000) as f32 / 1000.0)
    }

    /// Water over a cell of `t`, the mean of its corners.
    pub fn over(&self, t: &TerrainMap, cx: usize, cz: usize, full: i64) -> f32 {
        let w = self.n + 1;
        let h = t.heights();
        [cz * w + cx, cz * w + cx + 1, (cz + 1) * w + cx, (cz + 1) * w + cx + 1].iter().map(|&i| self.depth(i, h[i], full)).sum::<f32>() * 0.25
    }
}

/// Vertices of paved and levelled ground. Roads through low ground that is
/// meant to flood (`deep`) do not drain.
fn drained(map: &str, n: usize, deep: &[bool]) -> Vec<bool> {
    let w = n + 1;
    let mut out = vec![false; w * w];
    let (pads, roads) = crate::data::drained(map);
    // Vertices within `r` of the box from a to b, and where they are.
    let mut each = |a: [f64; 2], b: [f64; 2], r: f64, hit: &dyn Fn(usize, f64, f64) -> bool| {
        let to = |v: f64| ((v + n as f64) / 2.0).clamp(0.0, n as f64);
        for z in to(a[1].min(b[1]) - r) as usize..=to(a[1].max(b[1]) + r) as usize {
            for x in to(a[0].min(b[0]) - r) as usize..=to(a[0].max(b[0]) + r) as usize {
                let i = z * w + x;
                out[i] |= hit(i, x as f64 * 2.0 - n as f64, z as f64 * 2.0 - n as f64);
            }
        }
    };
    for [x, z, r] in pads {
        each([x, z], [x, z], r, &|_, a, b| (a - x) * (a - x) + (b - z) * (b - z) < r * r);
    }
    for [ax, az, bx, bz, half] in roads {
        let (dx, dz, r) = (bx - ax, bz - az, half + 1.0);
        let l = (dx * dx + dz * dz).max(1e-6);
        each([ax, az], [bx, bz], r, &|i, x, z| {
            let t = (((x - ax) * dx + (z - az) * dz) / l).clamp(0.0, 1.0);
            let (u, v) = (x - ax - dx * t, z - az - dz * t);
            !deep[i] && u * u + v * v < r * r
        });
    }
    out
}

/// Whether the ground falls away on several sides, 24 or 44 metres off.
fn rises(h: &[f32], w: usize, x: usize, z: usize) -> bool {
    let falls = |r: i32, d: i32| {
        [(r, 0), (-r, 0), (0, r), (0, -r), (d, d), (-d, d), (d, -d), (-d, -d)]
            .iter()
            .filter(|k| {
                let (a, b) = ((x as i32 + k.0).clamp(0, w as i32 - 1) as usize, (z as i32 + k.1).clamp(0, w as i32 - 1) as usize);
                h[z * w + x] - h[b * w + a] > 1.6
            })
            .count()
    };
    falls(12, 8) >= 3 || falls(22, 15) >= 4
}

/// Whether a pool between `low` and `top` shows as a circle at any time.
fn shows_disc(lake: &[usize], h: &[f32], (low, top): (f32, f32), w: usize, mark: &mut [u8]) -> bool {
    let mut part = Vec::new();
    for k in 1..=8u8 {
        let level = low + (top - low) * (f32::from(k) / 8.0) - 0.02;
        lake.iter().for_each(|&i| mark[i] = u8::from(h[i] < level));
        for &s in lake {
            if mark[s] == 0 {
                continue;
            }
            mark[s] = 0;
            part.clear();
            part.push(s);
            let mut at = 0;
            while at < part.len() {
                for j in beside(part[at], w) {
                    if mark[j] == 1 {
                        mark[j] = 0;
                        part.push(j);
                    }
                }
                at += 1;
            }
            if part.len() >= if k == 8 { DROP } else { PART } && disc(&part, w) {
                lake.iter().for_each(|&i| mark[i] = 0);
                return true;
            }
        }
    }
    false
}

/// Whether these vertices make a circle.
fn disc(lake: &[usize], w: usize) -> bool {
    let many = lake.len() as f64;
    let sum = lake.iter().fold((0.0, 0.0), |s, &i| (s.0 + (i % w) as f64, s.1 + (i / w) as f64));
    let (x, z) = (sum.0 / many, sum.1 / many);
    let far = lake.iter().map(|&i| ((i % w) as f64 - x).powi(2) + ((i / w) as f64 - z).powi(2)).fold(0.0, f64::max).sqrt() + 0.5;
    far * far * std::f64::consts::PI < DISC * DISC * many
}

/// The four neighbours of a vertex in a square `w` wide.
fn beside(i: usize, w: usize) -> impl Iterator<Item = usize> {
    let (x, z) = (i % w, i / w);
    [(x > 0, i.wrapping_sub(1)), (x + 1 < w, i + 1), (z > 0, i.wrapping_sub(w)), (z + 1 < w, i + w)].into_iter().filter(|n| n.0).map(|n| n.1)
}
