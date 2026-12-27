//! Fog of war: a port of the vision grid in `src/sim.js` (`G.vis`,
//! `updVision`, `stamp`, `G.sees`, `G.seenAt`).
//!
//! Each team keeps two bit grids over the map in 4-unit cells: what it can
//! see right now and what it has ever seen. Every unit, every finished
//! building and every building site with progress reveals a disc of its
//! catalog sight radius. Ground units on high ground see further
//! (`elevation::sight_over`: +5% per unit above the map's plain, up to +30%). Vision is refreshed every 8 ticks, like the JS game.
//!
//! From below nobody sees what stands on top of a mountain: a ground viewer
//! takes in cells up to [`BLIND_UP`] above its own feet. Aircraft and scans
//! see everything, aircraft over the mountain are seen, and whoever fires
//! from up there shows itself for [`FLASH_SECS`].
//!
//! Not ported yet: jamming (sight x0.6), stealth/infiltration/ghillie hiding,
//! timed reveals from powers and exposed players.
use super::*;
use crate::shared::Shared;
use serde::{Deserialize, Serialize};

/// Map units per vision cell.
pub const VISION_CELL: i32 = 4;
/// Ticks between vision refreshes.
pub const VISION_TICKS: u64 = 8;
/// How far above itself a viewer on the ground can see onto level ground.
pub const BLIND_UP: f64 = 6.0;
/// Ground lower than this is always seen: the hills of the gentler maps.
const PEAK: f32 = 9.1;
/// How long a shot from a mountain gives the shooter away.
pub const FLASH_SECS: u64 = 5;

/// Height of the ground units stand on in each vision cell, worked out
/// again whenever the terrain changes. Bare rock counts as low.
#[derive(Clone, Debug, Default)]
struct Relief {
    revision: Option<u32>,
    cells: Vec<f32>,
    /// Highest cell of each row, and of all.
    tops: Vec<f32>,
    top: f32,
    /// The ground it was worked out from.
    heights: Shared<Vec<f32>>,
    blockers: Shared<Vec<u8>>,
}

// Follows from the terrain, so it never tells two games apart.
impl PartialEq for Relief {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for Relief {}

impl Relief {
    fn current(&self, t: &crate::terrain::TerrainMap, size: usize) -> bool {
        self.revision == Some(t.revision) && self.cells.len() == size * size
    }

    fn refresh(&mut self, t: &crate::terrain::TerrainMap, size: usize) {
        self.revision = Some(t.revision);
        let (heights, blockers) = t.ground();
        let level = self.heights.same(&heights);
        let known = self.cells.len() == size * size && self.heights.len() == heights.len() && self.blockers.len() == blockers.len();
        if !known {
            self.cells = vec![0.0; size * size];
            self.tops = vec![0.0; size];
        }
        for z in 0..size {
            // Mostly it is a few trees that fell: only their rows.
            let (h, b) = (row(&heights, t.n + 1, z, 3), row(&blockers, t.n, z, 2));
            if known && (level || alike(&self.heights[h.clone()], &heights[h])) && self.blockers[b.clone()] == blockers[b] {
                continue;
            }
            for x in 0..size {
                let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| (x * 2 + a, z * 2 + b));
                let flat = || {
                    level || (0..3).all(|k| {
                        let row = (z * 2 + k) * (t.n + 1) + x * 2;
                        self.heights.get(row..row + 3) == heights.get(row..row + 3)
                    })
                };
                if known && four.iter().all(|&(cx, cz)| self.blockers.get(cz * t.n + cx) == blockers.get(cz * t.n + cx)) && flat() {
                    continue;
                }
                self.cells[z * size + x] = 0.0;
                let mut low = f32::MAX;
                for (cx, cz) in four {
                    if matches!(t.blocker(cx, cz), Some(0 | 3 | 4 | 6)) {
                        let (a, b) = t.cell_relief(cx as i32, cz as i32);
                        low = low.min((a + b) / 2.0);
                    }
                }
                if low > PEAK && low < f32::MAX {
                    self.cells[z * size + x] = low;
                }
            }
            self.tops[z] = self.cells[z * size..][..size].iter().fold(0.0, |a, b| a.max(*b));
        }
        self.top = self.tops.iter().fold(0.0, |a, b| a.max(*b));
        (self.heights, self.blockers) = (heights, blockers);
    }
}

/// Bit for bit, many at a time.
fn alike(a: &[f32], b: &[f32]) -> bool {
    a.iter().zip(b).fold(0, |d, (a, b)| d | (a.to_bits() ^ b.to_bits())) == 0
}

/// Where the ground under row `z` of the vision cells lies in a grid of `wide`.
fn row<T>(of: &[T], wide: usize, z: usize, rows: usize) -> std::ops::Range<usize> {
    let end = ((z * 2 + rows) * wide).min(of.len());
    (z * 2 * wide).min(end)..end
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct TeamVision {
    /// Cells visible now, one bit per cell.
    pub now: Vec<u64>,
    /// Cells ever seen, one bit per cell.
    pub seen: Vec<u64>,
    /// Cells in sight but too high above every viewer: only what flies
    /// there is seen. Empty until a mountain gets in the way.
    #[serde(default)]
    pub veiled: Vec<u64>,
}

impl TeamVision {
    /// [`Vision::shows`] for an entity in vision cell `i`.
    #[inline]
    pub(super) fn shows(&self, i: usize, e: &Entity) -> bool {
        bit(&self.now, i) || (bit(&self.veiled, i) && airborne(e))
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Vision {
    /// Cells per side; 0 when the game has no map.
    pub size: usize,
    pub half_extent_milli: i32,
    pub teams: BTreeMap<u8, TeamVision>,
    #[serde(skip)]
    pub(super) rims: hillguns::Rims,
    #[serde(skip)]
    relief: Shared<Relief>,
}

fn bit(words: &[u64], i: usize) -> bool {
    words.get(i / 64).is_some_and(|w| w >> (i % 64) & 1 == 1)
}

impl Vision {
    pub fn new(half_extent_milli: i32, teams: impl IntoIterator<Item = u8>) -> Self {
        let size = (half_extent_milli * 2 / 1000 / VISION_CELL).max(1) as usize;
        let words = (size * size).div_ceil(64);
        Self {
            size,
            half_extent_milli,
            rims: hillguns::Rims::default(),
            relief: Default::default(),
            teams: teams
                .into_iter()
                .map(|t| {
                    (
                        t,
                        TeamVision {
                            now: vec![0; words],
                            seen: vec![0; words],
                            veiled: Vec::new(),
                        },
                    )
                })
                .collect(),
        }
    }

    /// Vision cell of a point, clamped to the map like `vcell` in sim.js.
    pub fn cell(&self, x: i32, z: i32) -> usize {
        let c = |v: i32| {
            ((i64::from(v) + i64::from(self.half_extent_milli))
                .div_euclid(i64::from(VISION_CELL) * 1000))
            .clamp(0, self.size as i64 - 1) as usize
        };
        c(z) * self.size + c(x)
    }

    pub fn visible(&self, team: u8, x: i32, z: i32) -> bool {
        let i = self.cell(x, z);
        self.teams.get(&team).is_some_and(|v| bit(&v.now, i))
    }

    /// Whether `team` sees where the entity is: from below, what flies over
    /// a mountain but not what stands on it.
    pub fn shows(&self, team: u8, e: &Entity) -> bool {
        self.teams.get(&team).is_some_and(|v| v.shows(self.cell(e.x, e.z), e))
    }

    /// Light up the one cell at (x, z) for `team`.
    fn flash(&mut self, team: u8, x: i32, z: i32) {
        let i = self.cell(x, z);
        if let Some(v) = self.teams.get_mut(&team) {
            v.now[i / 64] |= 1 << (i % 64);
            v.seen[i / 64] |= 1 << (i % 64);
        }
    }

    pub fn explored(&self, team: u8, x: i32, z: i32) -> bool {
        let i = self.cell(x, z);
        self.teams.get(&team).is_some_and(|v| bit(&v.seen, i))
    }

    /// Visibility of one cell by row and column, for drawing the fog.
    /// Returns (visible now, ever seen).
    pub fn cell_state(&self, team: u8, cx: usize, cz: usize) -> (bool, bool) {
        let i = cz * self.size + cx;
        self.teams
            .get(&team)
            .map_or((false, false), |v| (bit(&v.now, i), bit(&v.seen, i)))
    }

    /// Reveal a disc of radius `r_milli` around (x, z) for `team`, but not
    /// ground units stand on higher than `cap`.
    fn stamp(&mut self, team: u8, x: i32, z: i32, r_milli: f64, cap: f32) {
        let size = self.size as i64;
        let half = i64::from(self.half_extent_milli);
        let rc = ((r_milli / 1000.0 / f64::from(VISION_CELL)).round() as i64).max(1);
        let cx = (i64::from(x) + half).div_euclid(i64::from(VISION_CELL) * 1000);
        let cz = (i64::from(z) + half).div_euclid(i64::from(VISION_CELL) * 1000);
        let blind = self.relief.top > cap;
        let Some(v) = self.teams.get_mut(&team) else {
            return;
        };
        if blind && v.veiled.is_empty() {
            v.veiled = vec![0; v.now.len()];
        }
        let mut wide = rc;
        for dz in (0..=rc).flat_map(|d| [d, -d]).skip(1) {
            while wide * wide + dz * dz > rc * rc + rc {
                wide -= 1;
            }
            let az = cz + dz;
            let (from, to) = ((cx - wide).max(0), (cx + wide).min(size - 1));
            if az < 0 || az >= size || from > to {
                continue;
            }
            let (from, to) = ((az * size + from) as usize, (az * size + to) as usize);
            if !blind || self.relief.tops[az as usize] <= cap {
                for w in from / 64..=to / 64 {
                    let mut bits = u64::MAX;
                    if w == from / 64 {
                        bits &= u64::MAX << (from % 64);
                    }
                    if w == to / 64 {
                        bits &= u64::MAX >> (63 - to % 64);
                    }
                    v.now[w] |= bits;
                    v.seen[w] |= bits;
                }
                continue;
            }
            for k in from..=to {
                if self.relief.cells[k] > cap {
                    v.veiled[k / 64] |= 1 << (k % 64);
                    continue;
                }
                v.now[k / 64] |= 1 << (k % 64);
                v.seen[k / 64] |= 1 << (k % 64);
            }
        }
    }
}

impl Vision {
    /// Every cell from here to `reach` for which `lit` holds, given how far
    /// off it is.
    fn cells(&self, (x, z): (i32, i32), reach: i64, lit: impl Fn(i64, i64) -> bool) -> Vec<usize> {
        let (size, half, wide) = (self.size as i64, i64::from(self.half_extent_milli), i64::from(VISION_CELL) * 1000);
        let at = |v: i32, d: i64| (i64::from(v) + d + half).div_euclid(wide).clamp(0, size - 1);
        let mid = |k: i64, v: i32| k * wide + wide / 2 - half - i64::from(v);
        let mut out = Vec::new();
        for cz in at(z, -reach)..=at(z, reach) {
            for cx in at(x, -reach)..=at(x, reach) {
                if lit(mid(cx, x), mid(cz, z)) {
                    out.push((cz * size + cx) as usize);
                }
            }
        }
        out
    }

    /// The cone of a thermal sight.
    fn cone(&mut self, team: u8, at: (i32, i32), look: (i32, i32), reach: i64, cap: f32) {
        let cells = self.cells(at, reach, |dx, dz| super::theater::within(look, reach, dx, dz));
        let Some(v) = self.teams.get_mut(&team) else { return };
        for k in cells.into_iter().filter(|&k| self.relief.cells.get(k).is_none_or(|h| *h <= cap)) {
            v.now[k / 64] |= 1 << (k % 64);
            v.seen[k / 64] |= 1 << (k % 64);
        }
    }

    /// The reach of a radar that follows what flies, but for what jammers cover.
    fn dish(&mut self, team: u8, x: i32, z: i32, r_milli: f64, jammers: &[(u8, i32, i32, i64)]) {
        let r = r_milli as i64;
        let near: Vec<(i64, i64, i64)> = jammers
            .iter()
            .filter(|j| j.0 != team && distance_sq(j.1, j.2, x, z) < (r + j.3).pow(2))
            .map(|j| (i64::from(j.1 - x), i64::from(j.2 - z), j.3 * j.3))
            .collect();
        let cells = self.cells((x, z), r, |dx, dz| dx * dx + dz * dz <= r * r && !near.iter().any(|j| (dx - j.0).pow(2) + (dz - j.1).pow(2) < j.2));
        let Some(v) = self.teams.get_mut(&team) else { return };
        if v.veiled.is_empty() {
            v.veiled = vec![0; v.now.len()];
        }
        for k in cells {
            v.veiled[k / 64] |= 1 << (k % 64);
        }
    }
}

impl Game {
    /// Recompute what every team sees now. Called every [`VISION_TICKS`].
    pub(crate) fn update_vision(&mut self) {
        if self.vision.size == 0 {
            return;
        }
        for v in self.vision.teams.values_mut() {
            v.now.iter_mut().for_each(|w| *w = 0);
            v.veiled.iter_mut().for_each(|w| *w = 0);
        }
        if let Some(t) = &self.terrain {
            if !self.vision.relief.current(t, self.vision.size) {
                self.vision.relief.refresh(t, self.vision.size);
            }
        }
        let table = self.table_level();
        let mut stamps = Vec::new();
        let mut cones = Vec::new();
        let mut dishes = Vec::new();
        let left = self.theater.on.then(|| self.theater.left(self.tick));
        let mut mults: BTreeMap<(usize, &str), f64> = BTreeMap::new();
        for e in self.entities.values() {
            let active = e.kind == EntityKind::Unit
                || e.construction.as_ref().is_none_or(|c| c.ticks_done > 0);
            if !active {
                continue;
            }
            if e.inside.is_some() {
                // The window of a house.
                if let Some(g) = self.theater.gaze.get(&e.id) {
                    let cap = (self.terrain.as_ref().map_or(0.0, |t| super::elevation::ground(t, e.x, e.z)) + BLIND_UP) as f32;
                    cones.push((self.players[e.owner].team, e.x, e.z, g.look, i64::from(g.reach), cap));
                }
                continue;
            }
            let def = super::abilities::unit_def(e);
            let sight = def
                .and_then(|d| d.look("sight").as_f64())
                .map_or(f64::from(e.spec.range_milli), |s| s * 1000.0)
                .max(f64::from(e.civ_sight));
            let height = if e.kind == EntityKind::Unit && e.spec.class != UnitClass::Aircraft {
                self.terrain_height_at(e.x, e.z)
            } else {
                None
            };
            let team = self.players[e.owner].team;
            let mut sight = height.map_or(sight, |h| sight * super::elevation::sight_over(h, table));
            if let (Some(d), Some(id)) = (def, e.catalog_id.as_deref()) {
                sight *= *mults.entry((e.owner, id)).or_insert_with(|| self.sight_mult(e.owner, d));
            }
            if Game::scout_kit(e) {
                sight *= 1.35;
            }
            if e.jam_until > self.tick {
                sight *= 0.6;
            }
            if let Some(s) = self.covert_sight(e) {
                sight = sight.max(s);
            }
            if let Some(left) = &left {
                // Whoever follows what flies does so as far as eyes do on a clear day.
                if self.follows(e) {
                    dishes.push((team, e.x, e.z, sight * left[3] as f64 / 100.0));
                }
                sight *= self.sight_left(left, e) as f64 / 100.0;
            }
            // A scout quadcopter goes up while its vehicle stands (`quad`).
            let quad = def
                .and_then(|d| d.look("quad").as_f64())
                .filter(|_| super::abilities::quad_up(e, self.tick) >= 1.0 && e.jam_until <= self.tick);
            if let Some(s) = quad {
                sight = sight.max(s * 10.0 * left.map_or(100.0, |l| l[1] as f64));
            }
            let cap = if airborne(e) || quad.is_some() {
                f32::MAX
            } else {
                (self.terrain.as_ref().map_or(0.0, |t| super::elevation::ground(t, e.x, e.z)) + BLIND_UP) as f32
            };
            stamps.push((team, e.x, e.z, sight, cap));
            if let Some(g) = self.theater.gaze.get(&e.id) {
                cones.push((team, e.x, e.z, g.look, i64::from(g.reach), cap));
            }
        }
        // Lookouts at sites and on the rim have their eyes only.
        let posts = left.map_or(100, |l| (100 + l[0]) / 2);
        stamps.extend(self.site_sight().into_iter().map(|s| (s.0, s.1, s.2, s.3 * posts as f64 / 100.0, s.4)));
        stamps.extend(self.radars().map(|(p, x, z)| (self.players[p].team, x, z, super::strongholds::RADAR_SIGHT, f32::MAX)));
        for r in &self.reveals {
            stamps.push((r.team, r.x, r.z, f64::from(r.r), f32::MAX));
        }
        for (team, x, z, r, cap) in stamps {
            self.vision.stamp(team, x, z, r, cap);
        }
        for (team, x, z, look, reach, cap) in cones {
            self.vision.cone(team, (x, z), look, reach, cap);
        }
        let jammers = if dishes.is_empty() { Vec::new() } else { self.jammers() };
        for (team, x, z, r) in dishes {
            self.vision.dish(team, x, z, r, &jammers);
        }
        self.watch_from_rims(posts);
        if self.vision.relief.top <= 0.0 {
            return;
        }
        // Shots from a mountain: seen by those who look that way, and by
        // whoever is being shot at.
        let quiet = FLASH_SECS * u64::from(TICKS_PER_SECOND);
        let mut flashes = Vec::new();
        for e in self.entities.values() {
            let k = self.vision.cell(e.x, e.z);
            if e.fired_at.is_none_or(|f| self.tick.saturating_sub(f) > quiet)
                || airborne(e)
                || self.vision.relief.cells[k] <= 0.0
            {
                continue;
            }
            let own = self.players[e.owner].team;
            let shot = match e.order {
                Order::Attack { target } => self.entities.get(&target).map(|t| self.players[t.owner].team),
                _ => None,
            };
            for (&team, v) in &self.vision.teams {
                if team != own && (bit(&v.veiled, k) || shot == Some(team)) {
                    flashes.push((team, e.x, e.z));
                }
            }
        }
        for (team, x, z) in flashes {
            self.vision.flash(team, x, z);
        }
    }

    /// Whether `team` can see the entity now. With fog off only concealed
    /// units (stealth, snipers, infiltrators) can be unseen.
    pub fn sees(&self, team: u8, e: &Entity) -> bool {
        self.players.get(e.owner).is_some_and(|p| p.team == team)
            || (e.inside.is_none()
                && (!self.fog || self.vision.size == 0 || self.vision.shows(team, e)) && !self.hidden(team, e))
    }

    /// Whether `team` sees the point now. Always true with fog off.
    pub fn sees_point(&self, team: u8, x: i32, z: i32) -> bool {
        !self.fog || self.vision.size == 0 || self.vision.visible(team, x, z)
    }

    /// Whether `team` has ever seen the point. Always true with fog off.
    pub fn explored(&self, team: u8, x: i32, z: i32) -> bool {
        !self.fog || self.vision.size == 0 || self.vision.explored(team, x, z)
    }

    /// Turn fog of war on or off (it is on by default).
    pub fn set_fog(&mut self, on: bool) {
        self.fog = on;
    }
}
