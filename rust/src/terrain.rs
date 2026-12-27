//! Embedded deterministic terrain grids generated from the original map
//! builder. Heights are IEEE-754 f32 values and blockers use the original
//! map codes: 0 clear, 1 water, 2 cliff/border, 3 forest, 4 civilian building.

use crate::shared::Shared;

mod generated {
    include!("generated_terrain.rs");
}

/// How somebody gets about: on wheels, on tracks or a hull that floats (the
/// same, but deep rain water does not stop it), on foot (through woods too),
/// or on foot and swimming.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Foot {
    Wheels,
    Tracks,
    Boots,
    Fins,
}

impl From<bool> for Foot {
    fn from(infantry: bool) -> Self {
        if infantry { Foot::Boots } else { Foot::Wheels }
    }
}

/// Blocker code of open water.
const WATER: u8 = 1;
/// Blocker code of a bridge deck cell.
pub const BRIDGE: u8 = 5;
/// Height of a bridge deck above the water, metres, where the map gives none
/// (`TerrainMap::spans`).
pub const DECK_HEIGHT: f64 = 1.8;
/// Blocker code of a fallen bridge's deck cell: open water (ground units
/// can't cross, boats still pass) until builders put the bridge back.
pub const BROKEN: u8 = 7;
/// Blocker code of a cell of forest: one standing tree. Infantry walks
/// through; vehicles and buildings need it cleared.
pub const FOREST: u8 = 3;
/// Blocker code of a cell whose tree a blast knocked down: passable to
/// everything, but nothing is built on it until a dozer clears it.
pub const FELLED: u8 = 6;

/// A tree that came down (knocked over by a blast, or pushed over by a
/// dozer). `gone` once a dozer has cleared it away.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fall {
    /// Direction it fell, thousandths (not normalised).
    pub dx: i32,
    pub dz: i32,
    /// Tick it fell (or was cleared away, once `gone`).
    pub tick: u64,
    pub gone: bool,
}

/// Water that stands above the sea: a stretch of a canal, which runs corner
/// to corner across the map. Metres along and to either side of it, and the
/// level of the water at both ends.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Pool {
    pub from: f64,
    pub to: f64,
    pub reach: f64,
    pub start: f64,
    pub end: f64,
}

/// A bridge with a height of its own: both ends, half its width, its deck.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub a: (f64, f64),
    pub b: (f64, f64),
    pub half: f64,
    pub top: f64,
}

/// A set of locks, metres along the canal, and the players (bits) who may
/// not pass (`sim/canal.rs`).
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    pub from: f64,
    pub to: f64,
    pub shut: u32,
}

/// Metres along the canal and to its side.
pub(crate) fn along(x: i32, z: i32) -> (f64, f64) {
    let k = std::f64::consts::FRAC_1_SQRT_2 / 1000.0;
    ((f64::from(x) + f64::from(z)) * k, (f64::from(x) - f64::from(z)) * k)
}

/// What a dozer can clear from a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clearable {
    /// A standing tree.
    Tree,
    /// A knocked-down tree.
    Log,
    /// Rock or a steep bank (not the map border).
    Rock,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct TerrainMap {
    pub n: usize,
    pub half_extent_milli: i32,
    heights: Shared<Vec<f32>>,
    blockers: Shared<Vec<u8>>,
    /// Civilian buildings, in the browser's buildMap order.
    #[serde(default)]
    pub civ: Shared<Vec<CivSite>>,
    /// The solid parts of the map's sites (`sim/walls.rs`).
    #[serde(default)]
    pub walls: Vec<crate::sim::footprint::Footprint>,
    /// Connected bodies of water and distance to shore, built on first use
    /// (see [`TerrainMap::water`]).
    #[serde(skip)]
    water: std::sync::OnceLock<Shared<Water>>,
    #[serde(skip)]
    lanes: std::sync::OnceLock<Shared<Vec<u16>>>,
    /// Bumped on every change to heights or blockers (graded pads,
    /// cleared or felled trees), so a renderer knows to look again.
    #[serde(default)]
    pub revision: u32,
    /// Bumped when a surface ([`TerrainMap::surface_at`]) changes height.
    #[serde(skip)]
    pub(crate) shape: u32,
    /// Trees that came down, by cell index (`cz * n + cx`).
    #[serde(default)]
    pub fallen: std::collections::BTreeMap<u32, Fall>,
    #[serde(default)]
    pub pools: Vec<Pool>,
    #[serde(default)]
    pub spans: Vec<Span>,
    #[serde(default)]
    pub flights: Vec<Flight>,
    /// Water standing after rain (`basins.rs`).
    #[serde(default)]
    pub lay: crate::basins::Lay,
}

/// The eight neighbours of a cell, in the order the path searches ask them.
pub(crate) const DIRS: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)];

/// Blocker codes one can walk or drive over.
#[inline]
pub(crate) fn walks(blocker: u8, foot: Foot) -> bool {
    blocker == 0
        || blocker == BRIDGE
        || blocker == FELLED
        || (matches!(foot, Foot::Boots | Foot::Fins) && blocker == FOREST)
        || (foot == Foot::Fins && (blocker == WATER || blocker == BROKEN))
}

/// Blocker codes a ship can sail through.
fn sails(code: u8) -> bool {
    matches!(code, WATER | BRIDGE | BROKEN)
}
/// The same, for hollows and shores.
pub(crate) const ROUND: [(i32, i32); 8] = DIRS;

/// Water cells grouped into connected bodies (8-way), for ship pathing.
#[derive(Clone, Debug, Default)]
pub struct Water {
    /// Body id + 1 per cell; 0 on land.
    pub body: Vec<u16>,
    /// Cells in each body, indexed by id + 1 (entry 0 unused).
    pub size: Vec<u32>,
    /// Steps (8-way) to the nearest non-water cell, capped at 8; 0 on land.
    pub shore: Vec<u8>,
}

/// A civilian building placed by the map builder (positions in milli-units,
/// rotation in milliradians).
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CivSite {
    pub kind: String,
    pub x: i32,
    pub z: i32,
    pub rot_milli: i32,
    pub w: i32,
    pub d: i32,
}

fn parse_civ(b: &[u8]) -> Option<Vec<CivSite>> {
    if b.is_empty() {
        return Some(Vec::new());
    }
    let count = u32::from_le_bytes(b.get(..4)?.try_into().ok()?) as usize;
    let mut at = 4;
    let mut out = Vec::with_capacity(count.min(4096));
    for _ in 0..count {
        let len = usize::from(*b.get(at)?);
        let kind = std::str::from_utf8(b.get(at + 1..at + 1 + len)?).ok()?.to_owned();
        at += 1 + len;
        let mut f = [0i32; 5];
        for v in &mut f {
            let x = f32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?);
            *v = (f64::from(x) * 1000.0).round() as i32;
            at += 4;
        }
        out.push(CivSite { kind, x: f[0], z: f[1], rot_milli: f[2], w: f[3], d: f[4] });
    }
    Some(out)
}

impl TerrainMap {
    pub fn embedded(map_id: &str) -> Result<Self, String> {
        let bytes =
            generated::bytes(map_id).ok_or_else(|| format!("unknown map terrain: {map_id}"))?;
        let mut t = Self::from_bytes(bytes)?;
        if let Some(m) = crate::data::GameCatalog::embedded().map(map_id) {
            t.read_canal(m);
        }
        t.lay.map = map_id.into();
        t.lay.hollows = crate::data::hollows(map_id);
        Ok(t)
    }

    /// `pools`, `flights` and the bridges with a `top`, from the map's data.
    fn read_canal(&mut self, m: &serde_json::Value) {
        let list = |v: &serde_json::Value| v.as_array().cloned().unwrap_or_default();
        let f = |v: &serde_json::Value| v.as_f64().unwrap_or(0.0);
        self.pools = list(&m["pools"]).iter().map(|p| Pool { from: f(&p[0]), to: f(&p[1]), reach: f(&p[2]), start: f(&p[3]), end: f(&p[4]) }).collect();
        self.flights = list(&m["flights"]).iter().map(|p| Flight { from: f(&p[0]), to: f(&p[1]), shut: 0 }).collect();
        for b in list(&m["sector"]["bridges"]) {
            if let Some(top) = b["top"].as_f64() {
                let at = |i: usize| (f(&b["pts"][i][0]), f(&b["pts"][i][1]));
                self.spans.push(Span { a: at(0), b: at(1), half: f(&b["w"]) / 2.0, top });
            }
        }
    }

    /// Level of the water at a point, metres, if there is any: 0 but in a canal.
    pub fn water_level(&self, x: i32, z: i32) -> f64 {
        if self.pools.is_empty() {
            return 0.0;
        }
        let (a, c) = along(x, z);
        self.pools.iter().find(|p| a >= p.from && a < p.to && c.abs() <= p.reach).map_or(0.0, |p| lerp(p.start, p.end, (a - p.from) / (p.to - p.from)))
    }

    /// Whether a point lies in a canal with locks.
    pub fn in_pool(&self, x: i32, z: i32) -> bool {
        let (a, c) = along(x, z);
        self.pools.iter().any(|p| a >= p.from && a < p.to && c.abs() <= p.reach)
    }

    /// Height of the bridge over a point.
    pub fn deck_level(&self, x: i32, z: i32) -> f64 {
        let (x, z) = (f64::from(x) / 1000.0, f64::from(z) / 1000.0);
        let near = |s: &&Span| {
            let (dx, dz) = (s.b.0 - s.a.0, s.b.1 - s.a.1);
            let len = (dx * dx + dz * dz).sqrt();
            let (px, pz) = (x - s.a.0, z - s.a.1);
            let (on, off) = ((px * dx + pz * dz) / len, (pz * dx - px * dz) / len);
            on > -4.0 && on < len + 4.0 && off.abs() < s.half + 3.0
        };
        self.spans.iter().find(near).map_or(DECK_HEIGHT, |s| s.top)
    }

    /// Ground, bridge or water, whichever is on top.
    pub fn surface_at(&self, x: i32, z: i32) -> f64 {
        self.height_at(x, z).max(self.water_level(x, z))
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < 12 || &bytes[..8] != b"FLTNTRN1" {
            return Err("invalid terrain header".into());
        }
        let n = u32::from_le_bytes(bytes[8..12].try_into().expect("fixed header length")) as usize;
        if n < 8 || n > 512 {
            return Err("terrain grid size is out of range".into());
        }
        let height_count = (n + 1) * (n + 1);
        let blocker_count = n * n;
        let expected = 12 + height_count * 4 + blocker_count;
        if bytes.len() < expected {
            return Err("terrain file length does not match its grid dimensions".into());
        }
        let height_bytes = &bytes[12..12 + height_count * 4];
        let heights = height_bytes
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes(b.try_into().expect("four-byte chunk")))
            .collect::<Vec<_>>()
            .into();
        let blockers = bytes[12 + height_count * 4..expected].to_vec().into();
        let civ = parse_civ(&bytes[expected..]).ok_or("bad civilian building list")?;
        Ok(Self {
            n,
            half_extent_milli: n as i32 * 1000,
            heights,
            blockers,
            civ: civ.into(),
            walls: Vec::new(),
            water: std::sync::OnceLock::new(),
            lanes: std::sync::OnceLock::new(),
            revision: 0,
            shape: 0,
            fallen: std::collections::BTreeMap::new(),
            pools: Vec::new(),
            spans: Vec::new(),
            flights: Vec::new(),
            lay: Default::default(),
        })
    }

    pub fn blocker(&self, cx: usize, cz: usize) -> Option<u8> {
        if cx >= self.n || cz >= self.n {
            return None;
        }
        Some(self.blockers[cz * self.n + cx])
    }

    pub fn walkable_cell(&self, cx: i32, cz: i32, foot: impl Into<Foot>) -> bool {
        let foot = foot.into();
        if cx < 0 || cz < 0 || cx >= self.n as i32 || cz >= self.n as i32 {
            return false;
        }
        let i = cz as usize * self.n + cx as usize;
        walks(self.blockers[i], foot) && (matches!(foot, Foot::Tracks | Foot::Fins) || self.lay.at(i) != crate::basins::SHUT)
    }

    /// What stands on a cell after rain ([`crate::basins::DRY`], `SHALLOW`, `SHUT`).
    pub fn standing(&self, cx: i32, cz: i32) -> u8 {
        if cx < 0 || cz < 0 || cx >= self.n as i32 || cz >= self.n as i32 { 0 } else { self.lay.at(cz as usize * self.n + cx as usize) }
    }

    /// Open water, nothing to stand on.
    pub fn water_cell(&self, cx: i32, cz: i32) -> bool {
        self.navigable_cell(cx, cz) && !self.bridge_cell(cx, cz)
    }

    /// A bridge deck: ground units cross on top, boats pass underneath.
    pub fn bridge_cell(&self, cx: i32, cz: i32) -> bool {
        cx >= 0
            && cz >= 0
            && cx < self.n as i32
            && cz < self.n as i32
            && self.blockers[cz as usize * self.n + cx as usize] == BRIDGE
    }

    /// Open ground a building may stand on (not a bridge deck).
    pub fn buildable_cell(&self, cx: i32, cz: i32) -> bool {
        self.walkable_cell(cx, cz, false)
            && !self.bridge_cell(cx, cz)
            && self.blockers[cz as usize * self.n + cx as usize] != FELLED
    }

    /// All blocker codes, row by row (`cz * n + cx`).
    pub fn blockers(&self) -> &[u8] {
        &self.blockers
    }

    /// All vertex heights, row by row (`iz * (n + 1) + ix`).
    pub fn heights(&self) -> &[f32] {
        &self.heights
    }

    /// Both of these, to keep.
    pub(crate) fn ground(&self) -> (Shared<Vec<f32>>, Shared<Vec<u8>>) {
        (self.heights.clone(), self.blockers.clone())
    }

    /// Height of grid vertex (ix, iz), 0..=n each way.
    pub fn vertex(&self, ix: usize, iz: usize) -> f32 {
        self.heights[iz.min(self.n) * (self.n + 1) + ix.min(self.n)]
    }

    /// Set a vertex height (grading). Bumps the revision.
    pub fn set_vertex(&mut self, ix: usize, iz: usize, h: f32) {
        if ix > self.n || iz > self.n {
            return;
        }
        let i = iz * (self.n + 1) + ix;
        if self.heights[i] != h {
            self.heights[i] = h;
            self.revision = self.revision.wrapping_add(1);
            self.shape = self.shape.wrapping_add(1);
        }
    }

    /// Set a cell's blocker code. Water is never changed (the cached
    /// water bodies depend on it). Bumps the revision.
    pub fn set_blocker(&mut self, cx: i32, cz: i32, code: u8) {
        if cx < 0 || cz < 0 || cx >= self.n as i32 || cz >= self.n as i32 {
            return;
        }
        let i = cz as usize * self.n + cx as usize;
        if self.blockers[i] != code && self.blockers[i] != 1 && code != 1 {
            let was = self.blockers[i];
            self.blockers[i] = code;
            // A bridge came down or stands again.
            if was == BRIDGE || code == BRIDGE {
                self.shape = self.shape.wrapping_add(1);
            }
            // The lanes of the cell and of those round it.
            if let Some(mut lanes) = (sails(was) != sails(code)).then(|| self.lanes.take()).flatten() {
                for (x, z) in (-1..=1).flat_map(|a| (-1..=1).map(move |b| (cx + a, cz + b))) {
                    lanes[(z + 1) as usize * (self.n + 2) + (x + 1) as usize] = self.lane(x, z);
                }
                self.lanes = lanes.into();
            }
            self.revision = self.revision.wrapping_add(1);
        }
    }

    /// Within the three-cell band round the map that is always walled off.
    pub fn border_cell(&self, cx: i32, cz: i32) -> bool {
        let n = self.n as i32;
        cx < 3 || cz < 3 || cx > n - 4 || cz > n - 4
    }

    /// Lowest and highest corner of a cell, metres.
    pub fn cell_relief(&self, cx: i32, cz: i32) -> (f32, f32) {
        let (x, z) = (cx.max(0) as usize, cz.max(0) as usize);
        let c = [self.vertex(x, z), self.vertex(x + 1, z), self.vertex(x, z + 1), self.vertex(x + 1, z + 1)];
        (c.iter().copied().fold(f32::MAX, f32::min), c.iter().copied().fold(f32::MIN, f32::max))
    }

    /// What a dozer could clear from a cell, if anything: trees, fallen
    /// trees, and rock or steep banks inside the map border.
    pub fn clearable(&self, cx: i32, cz: i32) -> Option<Clearable> {
        if cx < 0 || cz < 0 || cx >= self.n as i32 || cz >= self.n as i32 {
            return None;
        }
        match self.blockers[cz as usize * self.n + cx as usize] {
            FOREST => Some(Clearable::Tree),
            FELLED => Some(Clearable::Log),
            2 if !self.border_cell(cx, cz) => Some(Clearable::Rock),
            _ => None,
        }
    }

    /// Water a ship can sail through: open water (blocker code 1) or the
    /// channel under a bridge.
    pub fn navigable_cell(&self, cx: i32, cz: i32) -> bool {
        cx >= 0
            && cz >= 0
            && cx < self.n as i32
            && cz < self.n as i32
            && sails(self.blockers[cz as usize * self.n + cx as usize])
    }

    /// Per cell, with a closed rim one cell wide: which of the eight ways
    /// ([`DIRS`]) a ship can take, a bit each, and from bit 8 how close the
    /// shore is (0 a cell at most, 1 two, 2 more).
    pub(crate) fn lanes(&self) -> &[u16] {
        self.lanes.get_or_init(|| {
            let (n, water) = (self.n, self.water());
            let mut out = vec![0u16; (n + 2) * (n + 2)];
            for i in (0..n * n).filter(|&i| water.body[i] != 0) {
                out[(i / n + 1) * (n + 2) + i % n + 1] = self.lane((i % n) as i32, (i / n) as i32);
            }
            out.into()
        })
    }

    fn lane(&self, x: i32, z: i32) -> u16 {
        let water = self.water();
        let at = |x: i32, z: i32| z as usize * self.n + x as usize;
        let wet = |x: i32, z: i32| self.navigable_cell(x, z) && water.body[at(x, z)] != 0;
        if !wet(x, z) {
            return 0;
        }
        let ways = DIRS.iter().enumerate().fold(0, |m, (k, &(dx, dz))| {
            let open = wet(x + dx, z + dz) && (dx == 0 || dz == 0 || self.navigable_cell(x + dx, z) && self.navigable_cell(x, z + dz));
            m | u16::from(open) << k
        });
        ways | u16::from(water.shore[at(x, z)].clamp(1, 3) - 1) << 8
    }

    /// Connected bodies of water and distance to shore.
    pub fn water(&self) -> &Water {
        self.water.get_or_init(|| {
            let n = self.n;
            let mut body = vec![0u16; n * n];
            let mut size = vec![0u32];
            let mut stack = Vec::new();
            for start in 0..n * n {
                if body[start] != 0 || self.blockers[start] != 1 || size.len() >= u16::MAX as usize {
                    continue;
                }
                let id = size.len() as u16;
                let mut count = 0u32;
                body[start] = id;
                stack.push(start);
                while let Some(i) = stack.pop() {
                    count += 1;
                    let (cx, cz) = ((i % n) as i32, (i / n) as i32);
                    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
                        let (x, z) = (cx + dx, cz + dz);
                        if !self.navigable_cell(x, z) {
                            continue;
                        }
                        let j = z as usize * n + x as usize;
                        if body[j] == 0 {
                            body[j] = id;
                            stack.push(j);
                        }
                    }
                }
                size.push(count);
            }
            // Multi-source breadth-first search from every land cell.
            let mut shore = vec![u8::MAX; n * n];
            let mut queue = std::collections::VecDeque::new();
            for i in 0..n * n {
                if self.blockers[i] != 1 {
                    shore[i] = 0;
                    queue.push_back(i);
                }
            }
            while let Some(i) = queue.pop_front() {
                let d = shore[i];
                if d >= 8 {
                    continue;
                }
                let (cx, cz) = ((i % n) as i32, (i / n) as i32);
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
                    let (x, z) = (cx + dx, cz + dz);
                    if x < 0 || z < 0 || x >= n as i32 || z >= n as i32 {
                        continue;
                    }
                    let j = z as usize * n + x as usize;
                    if shore[j] == u8::MAX {
                        shore[j] = d + 1;
                        queue.push_back(j);
                    }
                }
            }
            for v in &mut shore {
                *v = (*v).min(8);
            }
            Water { body, size, shore }.into()
        })
    }

    /// Body of water a cell belongs to (0 for land or out of bounds).
    pub fn water_body(&self, cx: i32, cz: i32) -> u16 {
        if !self.navigable_cell(cx, cz) {
            return 0;
        }
        self.water().body[cz as usize * self.n + cx as usize]
    }

    /// Cells in a body of water.
    pub fn water_body_size(&self, body: u16) -> u32 {
        self.water().size.get(usize::from(body)).copied().unwrap_or(0)
    }

    /// Cells from a water cell to the nearest shore (0 on land).
    pub fn shore_distance(&self, cx: i32, cz: i32) -> u8 {
        if !self.navigable_cell(cx, cz) {
            return 0;
        }
        self.water().shore[cz as usize * self.n + cx as usize]
    }

    /// The nearest cell of water body `body` to (cx, cz), searching square
    /// rings out to `max_radius`, preferring cells at least `clear` from shore.
    pub fn nearest_water(&self, cx: i32, cz: i32, body: u16, max_radius: i32, clear: u8) -> Option<(i32, i32)> {
        let ok = |x: i32, z: i32, c: u8| self.water_body(x, z) == body && self.shore_distance(x, z) >= c;
        // The ring of the closest hit, read off row by row: most searches find nothing.
        let (water, n) = (self.water(), self.n as i32);
        let (x0, x1) = ((cx - max_radius).max(0), (cx + max_radius).min(n - 1));
        let first = |c: u8| {
            let mut best: Option<i32> = None;
            for z in (cz - max_radius).max(0)..=(cz + max_radius).min(n - 1) {
                for x in x0..=x1 {
                    let i = (z * n + x) as usize;
                    if water.body[i] == body && water.shore[i] >= c {
                        let r = (x - cx).abs().max((z - cz).abs());
                        best = Some(best.map_or(r, |b| b.min(r)));
                    }
                }
            }
            best
        };
        for c in [clear, 1] {
            if let Some(radius) = first(c) {
                let mut best: Option<(i64, (i32, i32))> = None;
                for dz in -radius..=radius {
                    for dx in -radius..=radius {
                        if dx.abs().max(dz.abs()) != radius || !ok(cx + dx, cz + dz, c) {
                            continue;
                        }
                        let d = i64::from(dx * dx + dz * dz);
                        if best.is_none_or(|b| d < b.0) {
                            best = Some((d, (cx + dx, cz + dz)));
                        }
                    }
                }
                return best.map(|b| b.1);
            }
            if clear <= 1 {
                break;
            }
        }
        None
    }

    /// A straight run over open water only, with `half_width` milli-units of
    /// clearance either side (like [`TerrainMap::line_clear`] for ground units).
    pub fn water_line_clear(&self, x0: i32, z0: i32, x1: i32, z1: i32, half_width: i32) -> bool {
        let dx = f64::from(x1 - x0);
        let dz = f64::from(z1 - z0);
        let length = hypot(dx, dz);
        if length < 10.0 {
            let (cx, cz) = self.world_cell(x1, z1);
            return self.navigable_cell(cx, cz);
        }
        let samples = (length / 900.0).ceil() as usize;
        let ox = -dz / length * f64::from(half_width);
        let oz = dx / length * f64::from(half_width);
        for i in 1..=samples {
            let t = i as f64 / samples as f64;
            let x = f64::from(x0) + dx * t;
            let z = f64::from(z0) + dz * t;
            for (px, pz) in [(x, z), (x + ox, z + oz), (x - ox, z - oz)] {
                let (cx, cz) = self.world_cell(px.round() as i32, pz.round() as i32);
                if !self.navigable_cell(cx, cz) {
                    return false;
                }
            }
        }
        true
    }

    pub fn world_cell(&self, x: i32, z: i32) -> (i32, i32) {
        let cx = (i64::from(x) + i64::from(self.half_extent_milli)).div_euclid(2000);
        let cz = (i64::from(z) + i64::from(self.half_extent_milli)).div_euclid(2000);
        (
            cx.clamp(0, self.n as i64 - 1) as i32,
            cz.clamp(0, self.n as i64 - 1) as i32,
        )
    }

    pub fn cell_center(&self, cx: i32, cz: i32) -> (i32, i32) {
        (
            (cx * 2 + 1) * 1000 - self.half_extent_milli,
            (cz * 2 + 1) * 1000 - self.half_extent_milli,
        )
    }

    /// Bilinear sample matching the source map's `getH` interpolation.
    pub fn height_at(&self, x: i32, z: i32) -> f64 {
        let half = f64::from(self.half_extent_milli);
        let n = self.n as f64;
        let fx = ((f64::from(x) + half) / 2000.0).clamp(0.0, n - 0.001);
        let fz = ((f64::from(z) + half) / 2000.0).clamp(0.0, n - 0.001);
        let ix = fx.floor() as usize;
        let iz = fz.floor() as usize;
        let u = fx - ix as f64;
        let v = fz - iz as f64;
        if self.blockers[iz * self.n + ix] == BRIDGE {
            return self.deck_level(x, z);
        }
        let stride = self.n + 1;
        let i = iz * stride + ix;
        let a = f64::from(self.heights[i]);
        let b = f64::from(self.heights[i + 1]);
        let c = f64::from(self.heights[i + stride]);
        let d = f64::from(self.heights[i + stride + 1]);
        lerp(lerp(a, b, u), lerp(c, d, u), v)
    }

    pub fn line_clear(&self, x0: i32, z0: i32, x1: i32, z1: i32, foot: impl Into<Foot>) -> bool {
        let foot = foot.into();
        let dx = f64::from(x1 - x0);
        let dz = f64::from(z1 - z0);
        let length = hypot(dx, dz);
        if length < 10.0 {
            let (cx, cz) = self.world_cell(x1, z1);
            return self.walkable_cell(cx, cz, foot);
        }
        let samples = (length / 900.0).ceil() as usize;
        let ox = -dz / length * 800.0;
        let oz = dx / length * 800.0;
        // Same as f64::round, without the call.
        let round = |v: f64| (v + 0.499_999_999_999_999_94_f64.copysign(v)) as i32;
        // Every eighth first: what is in the way is soon found.
        for i in [1, 5, 3, 7, 2, 6, 4, 8].into_iter().flat_map(|from| (from..=samples).step_by(8)) {
            let t = i as f64 / samples as f64;
            let x = round(f64::from(x0) + dx * t);
            let z = round(f64::from(z0) + dz * t);
            for (px, pz) in [
                (x, z),
                (round(f64::from(x) + ox), round(f64::from(z) + oz)),
                (round(f64::from(x) - ox), round(f64::from(z) - oz)),
            ] {
                let (cx, cz) = self.world_cell(px, pz);
                if !self.walkable_cell(cx, cz, foot) {
                    return false;
                }
            }
        }
        true
    }

    pub fn nearest_walkable(
        &self,
        cx: i32,
        cz: i32,
        foot: impl Into<Foot>,
        max_radius: i32,
    ) -> Option<(i32, i32)> {
        let foot = foot.into();
        if self.walkable_cell(cx, cz, foot) {
            return Some((cx, cz));
        }
        for radius in 1..=max_radius {
            for dz in -radius..=radius {
                for dx in -radius..=radius {
                    if dx.abs().max(dz.abs()) != radius {
                        continue;
                    }
                    let x = cx + dx;
                    let z = cz + dz;
                    if self.walkable_cell(x, z, foot) {
                        return Some((x, z));
                    }
                }
            }
        }
        None
    }
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn hypot(x: f64, z: f64) -> f64 {
    let x = x.abs();
    let z = z.abs();
    let m = x.max(z);
    if m == 0.0 {
        return 0.0;
    }
    let a = x / m;
    let b = z / m;
    (a * a + b * b).sqrt() * m
}
