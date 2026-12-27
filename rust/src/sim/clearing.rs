//! Ground work: dozers clearing trees and rock, blasts knocking trees
//! down, and building pads graded flat so nothing sits half sunk into a
//! slope.
//!
//! Everything here changes the match's own [`TerrainMap`] (heights and
//! blocker codes), so it travels in snapshots and every peer does the
//! same work from the same ticks. Integer maths only, apart from heights,
//! which are plain f32 means (no transcendental functions).
use super::{
    footprint, Entity, EntityId, EntityKind, Game, GameError, GameEvent, Order, UnitClass,
    TICKS_PER_SECOND,
};
use crate::terrain::{Clearable, Fall, TerrainMap, FELLED, FOREST};
use crate::DamageKind;

/// A clear order works every clearable cell within this of its point.
pub const CLEAR_RADIUS: i32 = 9_000;
/// A builder works a cell whose centre is within this of it.
const REACH: i64 = 4_300;
/// Steeper than this (metres across one cell) and a cleared bank is cut
/// down to it.
const MAX_RELIEF: f32 = 1.2;

/// Seconds (x 10) a dozer takes per cell; infantry builders take 2.5x.
fn work_ticks(what: Clearable, relief: f32, infantry: bool) -> u32 {
    let tenths = match what {
        Clearable::Tree => 12,
        Clearable::Log => 7,
        Clearable::Rock if relief > 1.55 => 50,
        Clearable::Rock => 30,
    };
    let t = tenths * TICKS_PER_SECOND / 10;
    if infantry {
        t * 5 / 2
    } else {
        t
    }
}

/// Small deterministic hash of a cell and a tick, 0..1000.
fn chance(cell: u32, tick: u64, salt: u32) -> u32 {
    let mut h = u64::from(cell).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ tick.wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ u64::from(salt);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    (h % 1000) as u32
}

/// Whether an entity is a builder (dozer, engineer vehicle, work crew).
pub(crate) fn is_builder(e: &Entity) -> bool {
    e.kind == EntityKind::Unit
        && super::abilities::unit_def(e).and_then(|d| d["role"].as_str()) == Some("builder")
}

/// Vertices on the corner of a water or bridge cell keep their height, so
/// shores and decks stay where the map put them.
fn pinned(t: &TerrainMap, ix: i32, iz: i32) -> bool {
    let n = t.n as i32;
    for (cx, cz) in [(ix - 1, iz - 1), (ix, iz - 1), (ix - 1, iz), (ix, iz)] {
        if cx < 0 || cz < 0 || cx >= n || cz >= n {
            continue;
        }
        if matches!(
            t.blocker(cx as usize, cz as usize),
            Some(1 | crate::terrain::BRIDGE | crate::terrain::BROKEN)
        ) {
            return true;
        }
    }
    false
}

/// Flatten the vertices `verts` to their mean height (pinned ones stay).
/// Returns the pad height.
fn flatten(t: &mut TerrainMap, verts: &[(i32, i32)]) -> Option<f32> {
    let free: Vec<(i32, i32)> = verts
        .iter()
        .copied()
        .filter(|&(x, z)| !pinned(t, x, z))
        .collect();
    if free.is_empty() {
        return None;
    }
    let sum: f64 = free
        .iter()
        .map(|&(x, z)| f64::from(t.vertex(x as usize, z as usize)))
        .sum();
    let pad = (sum / free.len() as f64) as f32;
    for &(x, z) in &free {
        t.set_vertex(x as usize, z as usize, pad);
    }
    Some(pad)
}

/// The corner vertices of a set of cells, each once, in order.
fn corners(cells: &[(i32, i32)]) -> Vec<(i32, i32)> {
    let mut v: Vec<(i32, i32)> = cells
        .iter()
        .flat_map(|&(cx, cz)| [(cx, cz), (cx + 1, cz), (cx, cz + 1), (cx + 1, cz + 1)])
        .collect();
    v.sort_unstable_by_key(|&(x, z)| (z, x));
    v.dedup();
    v
}

/// Steeper sites than this (metres from lowest to highest corner) are not
/// levelled for a building.
const MAX_FALL: f32 = 7.0;

/// Whether `ok` holds for every cell a building needs open: those under its
/// footprint and a margin round it.
pub(crate) fn site_cells(t: &TerrainMap, foot: &footprint::Footprint, mut ok: impl FnMut(i32, i32) -> bool) -> bool {
    let (cx, cz) = t.world_cell(foot.x, foot.z);
    if foot.square() {
        let r = ((foot.half + 1999) / 2000).max(1);
        return (-r..=r).all(|dz| (-r..=r).all(|dx| ok(cx + dx, cz + dz)));
    }
    // Turned: every cell the footprint (and a metre round it) touches.
    let r = ((foot.extent().min(i64::from(i32::MAX)) as i32 + 1000) / 2000 + 1).max(1);
    (-r..=r).all(|dz| {
        (-r..=r).all(|dx| {
            let (wx, wz) = t.cell_center(cx + dx, cz + dz);
            !foot.contains(wx, wz, 1000) || ok(cx + dx, cz + dz)
        })
    })
}

impl Game {
    /// Ticks one dozer takes to clear a building's site, or `None` where it
    /// is too steep to be levelled.
    pub(crate) fn rough_ticks(&self, foot: &footprint::Footprint) -> Option<u32> {
        let t = self.terrain.as_ref()?;
        let (mut ticks, mut low, mut high) = (0, f32::MAX, f32::MIN);
        site_cells(t, foot, |cx, cz| {
            let (lo, hi) = t.cell_relief(cx, cz);
            (low, high) = (low.min(lo), high.max(hi));
            if let Some(what) = t.clearable(cx, cz) {
                ticks += work_ticks(what, hi - lo, false);
            }
            true
        });
        (high - low <= MAX_FALL).then_some(ticks)
    }

    /// A builder beside its site takes away what stands on it, cell by cell;
    /// the ground is levelled when the last one is gone.
    pub(crate) fn clear_site(&mut self, by: EntityId, site: EntityId) {
        let (Some(e), Some(s)) = (self.entities.get(&by), self.entities.get(&site)) else {
            return;
        };
        let def = s.catalog_id.as_deref().and_then(|id| crate::data::GameCatalog::embedded().building(id));
        let (Some(t), Some(def)) = (self.terrain.as_ref(), def) else {
            return;
        };
        let foot = footprint::Footprint::at(def, s.x, s.z, s.facing);
        // Two dozers on one site each take a tree of their own.
        let taken: Vec<(i32, i32)> = self
            .entities
            .values()
            .filter(|o| o.id != by && matches!(o.order, Order::Build { target } if target == site))
            .filter_map(|o| o.tac.clear_at)
            .collect();
        let mut best: Option<((bool, bool, i64), i32, i32)> = None;
        site_cells(t, &foot, |cx, cz| {
            if t.clearable(cx, cz).is_some() {
                let at = t.cell_center(cx, cz);
                let d = i64::from(at.0 - e.x).pow(2) + i64::from(at.1 - e.z).pow(2);
                let rank = (e.tac.clear_at != Some(at), taken.contains(&at), d);
                if best.is_none_or(|b| rank < b.0) {
                    best = Some((rank, cx, cz));
                }
            }
            true
        });
        match best {
            Some((_, cx, cz)) => self.work_cell(by, cx, cz),
            None => {
                if let Some(c) = self.entities.get_mut(&site).and_then(|s| s.construction.as_mut()) {
                    c.rough = false;
                }
                self.grade_pad(site);
                if let Some(e) = self.entities.get_mut(&by) {
                    e.tac.clear_at = None;
                    e.tac.clear_ticks = 0;
                }
            }
        }
    }

    /// One tick's work of a builder on a cell.
    fn work_cell(&mut self, by: EntityId, cx: i32, cz: i32) {
        let (Some(t), Some(e)) = (self.terrain.as_ref(), self.entities.get_mut(&by)) else {
            return;
        };
        let Some(what) = t.clearable(cx, cz) else {
            return;
        };
        let (lo, hi) = t.cell_relief(cx, cz);
        let at = t.cell_center(cx, cz);
        if e.tac.clear_at != Some(at) {
            e.tac.clear_at = Some(at);
            e.tac.clear_ticks = 0;
        }
        e.tac.clear_go = None;
        e.tac.clear_ticks += 1;
        let from = (e.x, e.z);
        if e.tac.clear_ticks >= work_ticks(what, hi - lo, e.spec.class == UnitClass::Infantry) {
            e.tac.clear_ticks = 0;
            self.clear_cell(cx, cz, from, by);
        }
    }

    /// Builders that get no nearer to a site in the woods cut their way to it.
    pub(crate) fn cut_ways(&mut self) {
        let jobs: Vec<(EntityId, EntityId)> = self
            .entities
            .values()
            .filter_map(|e| match e.order {
                Order::Build { target } => Some((e.id, target)),
                _ => None,
            })
            .collect();
        for (id, target) in jobs {
            let Some(s) = self.entities.get(&target).filter(|s| s.construction.as_ref().is_some_and(|c| c.rough)) else {
                continue;
            };
            let (gx, gz) = (i64::from(s.x), i64::from(s.z));
            let e = &self.entities[&id];
            if footprint::beside(s, e.x, e.z, 4500) {
                continue;
            }
            let (dx, dz) = (gx - i64::from(e.x), gz - i64::from(e.z));
            let long = super::isqrt((dx * dx + dz * dz) as u64).max(1) as i64;
            // Something to push over between here and there, close by.
            let mut next: Option<(i64, i32, i32)> = None;
            if let Some(t) = &self.terrain {
                let (cx, cz) = t.world_cell(e.x, e.z);
                for (a, b) in (-3..=3).flat_map(|b| (-3..=3).map(move |a| (cx + a, cz + b))) {
                    if t.clearable(a, b).is_none() {
                        continue;
                    }
                    let (wx, wz) = t.cell_center(a, b);
                    let (ux, uz) = (i64::from(wx - e.x), i64::from(wz - e.z));
                    let (ahead, off) = ((ux * dx + uz * dz) / long, (ux * dz - uz * dx).abs() / long);
                    if ahead > 0 && ahead <= 6_000 && off <= 2_600 && next.is_none_or(|n| ahead < n.0) {
                        next = Some((ahead, a, b));
                    }
                }
            }
            let still = self.tick.saturating_sub(e.still_since) >= u64::from(TICKS_PER_SECOND) / 2;
            if let Some((_, a, b)) = next.filter(|_| still) {
                self.work_cell(id, a, b);
            } else if e.tac.clear_at.is_some() {
                self.entities.get_mut(&id).expect("listed above").tac.clear_at = None;
            }
        }
    }

    /// Send builders to clear the ground round (x, z). Fails unless at
    /// least one of them is a builder of `owner`'s and there is something
    /// to clear there.
    pub(crate) fn order_clear(
        &mut self,
        owner: usize,
        ids: &[EntityId],
        x: i32,
        z: i32,
    ) -> Result<(), GameError> {
        if ids.is_empty() || ids.len() > super::MAX_ORDER_IDS || !self.in_bounds(x, z) {
            return Err(GameError::InvalidCommand);
        }
        if self.next_clear_cell(x, z, x, z).is_none() {
            return Err(GameError::InvalidCommand);
        }
        let mut any = false;
        for id in ids {
            let Some(e) = self.entities.get_mut(id) else {
                continue;
            };
            if e.owner != owner || e.inside.is_some() || !is_builder(e) {
                continue;
            }
            e.order = Order::Clear { x, z };
            e.tac.queue.clear();
            e.tac.clear_at = None;
            e.tac.clear_go = None;
            e.tac.clear_ticks = 0;
            e.tac.clear_stall = 0;
            e.resume = None;
            e.path.clear();
            e.path_index = 0;
            e.path_target = None;
            e.path_retry = 0;
            any = true;
        }
        if any {
            Ok(())
        } else {
            Err(GameError::InvalidCommand)
        }
    }

    /// Grade the ground under every civilian building flat (map start).
    pub(crate) fn grade_civ_sites(&mut self) {
        let Some(t) = self.terrain.as_mut() else {
            return;
        };
        let sites: Vec<(i32, i32, i32)> = t.civ.iter().map(|c| (c.x, c.z, c.w.max(c.d))).collect();
        for (x, z, size) in sites {
            let (cx, cz) = t.world_cell(x, z);
            let r = size / 2000 + 2;
            let mut cells = Vec::new();
            for dz in -r..=r {
                for dx in -r..=r {
                    let (a, b) = (cx + dx, cz + dz);
                    if a < 0 || b < 0 || a >= t.n as i32 || b >= t.n as i32 {
                        continue;
                    }
                    let (wx, wz) = t.cell_center(a, b);
                    let near = i64::from(wx - x).pow(2) + i64::from(wz - z).pow(2)
                        <= (i64::from(size) / 2 + 1500).pow(2);
                    if near && t.blocker(a as usize, b as usize) == Some(4) {
                        cells.push((a, b));
                    }
                }
            }
            if !cells.is_empty() {
                flatten(t, &corners(&cells));
            }
        }
    }

    /// Grade a building's pad: every grid cell its footprint touches is
    /// levelled to the mean height of the ground it covers, so the model
    /// sits flat and flush instead of half sunk into a slope. A naval yard
    /// levels its land side to a low quay; the water it stands in stays.
    /// Mines and civilian buildings are left.
    pub(crate) fn grade_pad(&mut self, id: EntityId) {
        let Some(e) = self.entities.get(&id) else {
            return;
        };
        if e.kind != EntityKind::Building {
            return;
        }
        let Some(cid) = e.catalog_id.as_deref() else {
            return;
        };
        if cid.starts_with("civ_") {
            return;
        }
        let Some(def) = crate::data::GameCatalog::embedded().building(cid) else {
            return;
        };
        let yard = super::naval::is_yard(def);
        let size = def["size"].as_f64().unwrap_or(1.0);
        if size <= 1.0 {
            return;
        }
        let foot = footprint::Footprint::at(def, e.x, e.z, e.facing);
        let half = foot.extent() as i32;
        // Other buildings' pads stay as they are.
        let catalog = crate::data::GameCatalog::embedded();
        let others: Vec<footprint::Footprint> = self
            .entities
            .values()
            .filter(|o| o.id != id && o.kind == EntityKind::Building)
            .filter_map(|o| {
                let d = catalog.building(o.catalog_id.as_deref()?)?;
                let f = footprint::Footprint::at(d, o.x, o.z, o.facing);
                (f.half > 1000).then_some(f)
            })
            .collect();
        let Some(t) = self.terrain.as_mut() else {
            return;
        };
        let (cx, cz) = t.world_cell(e.x, e.z);
        let r = half / 2000 + 3;
        let mut cells = Vec::new();
        for dz in -r..=r {
            for dx in -r..=r {
                let (a, b) = (cx + dx, cz + dz);
                if a < 0 || b < 0 || a >= t.n as i32 || b >= t.n as i32 {
                    continue;
                }
                let (wx, wz) = t.cell_center(a, b);
                // Cell centre within half a diagonal of the footprint.
                if foot.contains(wx, wz, 1_400) {
                    cells.push((a, b));
                }
            }
        }
        let verts: Vec<(i32, i32)> = corners(&cells)
            .into_iter()
            .filter(|&(ix, iz)| {
                let (vx, vz) = (
                    ix * 2000 - t.half_extent_milli,
                    iz * 2000 - t.half_extent_milli,
                );
                !others.iter().any(|o| o.contains(vx, vz, 600))
            })
            .collect();
        // Level to the footprint's own ground, not the skirt round it.
        let inner: Vec<(i32, i32)> = verts
            .iter()
            .copied()
            .filter(|&(ix, iz)| {
                foot.contains(
                    ix * 2000 - t.half_extent_milli,
                    iz * 2000 - t.half_extent_milli,
                    0,
                )
            })
            .filter(|&(ix, iz)| !pinned(t, ix, iz))
            .collect();
        let pad = if inner.is_empty() {
            t.height_at(e.x, e.z) as f32
        } else {
            (inner
                .iter()
                .map(|&(x, z)| f64::from(t.vertex(x as usize, z as usize)))
                .sum::<f64>()
                / inner.len() as f64) as f32
        };
        let sea = t.water_level(e.x, e.z) as f32;
        let pad = if yard { pad.clamp(sea + 0.15, sea + 0.5) } else { pad };
        for (ix, iz) in verts {
            if !pinned(t, ix, iz) {
                t.set_vertex(ix as usize, iz as usize, pad);
            }
        }
    }

    /// Clear a cell now: a tree is pushed over and dragged off, a log
    /// dragged off, rock broken up and a steep bank cut down to a ramp.
    /// `from` is where the dozer stands (the way the tree goes down).
    pub(crate) fn clear_cell(&mut self, cx: i32, cz: i32, from: (i32, i32), by: EntityId) -> bool {
        let tick = self.tick;
        let Some(t) = self.terrain.as_mut() else {
            return false;
        };
        let Some(what) = t.clearable(cx, cz) else {
            return false;
        };
        let idx = cz as u32 * t.n as u32 + cx as u32;
        let at = t.cell_center(cx, cz);
        match what {
            Clearable::Tree | Clearable::Log => {
                let (dx, dz) = match t.fallen.get(&idx) {
                    Some(f) => (f.dx, f.dz),
                    None => (at.0 - from.0, at.1 - from.1),
                };
                t.fallen.insert(
                    idx,
                    Fall {
                        dx,
                        dz,
                        tick,
                        gone: true,
                    },
                );
            }
            Clearable::Rock => {
                let (lo, hi) = t.cell_relief(cx, cz);
                if hi - lo > MAX_RELIEF {
                    // Cut the bank: pull every corner toward the middle.
                    let mid = (lo + hi) * 0.5;
                    for (ix, iz) in [(cx, cz), (cx + 1, cz), (cx, cz + 1), (cx + 1, cz + 1)] {
                        if pinned(t, ix, iz) {
                            continue;
                        }
                        let h = t.vertex(ix as usize, iz as usize);
                        let k = (h - mid).clamp(-MAX_RELIEF * 0.5, MAX_RELIEF * 0.5);
                        t.set_vertex(ix as usize, iz as usize, mid + k);
                    }
                }
            }
        }
        t.set_blocker(cx, cz, 0);
        self.events.push(GameEvent::GroundCleared {
            by,
            at,
            tree: what != Clearable::Rock,
        });
        true
    }

    /// The next cell a clear order at (ox, oz) should work for a builder at
    /// (x, z): the nearest clearable one in the area.
    fn next_clear_cell(&self, ox: i32, oz: i32, x: i32, z: i32) -> Option<(i32, i32)> {
        let t = self.terrain.as_ref()?;
        let (cx, cz) = t.world_cell(ox, oz);
        let r = CLEAR_RADIUS / 2000 + 1;
        let mut best: Option<(i64, i32, i32)> = None;
        for dz in -r..=r {
            for dx in -r..=r {
                let (a, b) = (cx + dx, cz + dz);
                if t.clearable(a, b).is_none() {
                    continue;
                }
                let (wx, wz) = t.cell_center(a, b);
                if i64::from(wx - ox).pow(2) + i64::from(wz - oz).pow(2)
                    > i64::from(CLEAR_RADIUS).pow(2)
                {
                    continue;
                }
                let d = i64::from(wx - x).pow(2) + i64::from(wz - z).pow(2);
                if best.is_none_or(|(bd, ..)| d < bd) {
                    best = Some((d, a, b));
                }
            }
        }
        best.map(|(_, a, b)| (a, b))
    }

    /// Builders on a clear order: walk up to the nearest clearable cell in
    /// the area and work it, one cell after another, until none is left.
    pub(crate) fn update_clearing(&mut self) {
        let ids: Vec<EntityId> = self
            .entities
            .values()
            .filter(|e| matches!(e.order, Order::Clear { .. }))
            .map(|e| e.id)
            .collect();
        for id in ids {
            let Some(e) = self.entities.get(&id) else {
                continue;
            };
            let Order::Clear { x: ox, z: oz } = e.order else {
                continue;
            };
            let (x, z) = (e.x, e.z);
            let infantry = e.spec.class == UnitClass::Infantry;
            let Some((cx, cz)) = self.next_clear_cell(ox, oz, x, z) else {
                let e = self.entities.get_mut(&id).expect("listed above");
                e.order = Order::Idle;
                e.tac.clear_at = None;
                e.tac.clear_go = None;
                e.tac.clear_ticks = 0;
                continue;
            };
            let t = self
                .terrain
                .as_ref()
                .expect("a clearable cell needs terrain");
            let at = t.cell_center(cx, cz);
            let what = t.clearable(cx, cz).expect("picked as clearable");
            let (lo, hi) = t.cell_relief(cx, cz);
            let d = i64::from(at.0 - x).pow(2) + i64::from(at.1 - z).pow(2);
            // A builder that cannot get closer (pressed against the trees
            // by its own size) works from where it stands.
            let e = &self.entities[&id];
            let stalled = e.tac.clear_stall >= TICKS_PER_SECOND * 2 && d <= (REACH * 2).pow(2);
            if d <= REACH.pow(2) || stalled {
                let need = work_ticks(what, hi - lo, infantry);
                let e = self.entities.get_mut(&id).expect("listed above");
                if e.tac.clear_at != Some(at) {
                    e.tac.clear_ticks = 0;
                }
                e.tac.clear_at = Some(at);
                e.tac.clear_go = None;
                e.tac.clear_ticks += 1;
                e.path.clear();
                e.path_index = 0;
                e.path_target = None;
                if e.tac.clear_ticks >= need {
                    e.tac.clear_ticks = 0;
                    e.tac.clear_stall = 0;
                    self.clear_cell(cx, cz, (x, z), id);
                }
                continue;
            }
            // Walk to the open cell beside it nearest the builder.
            let mut goal = at;
            let mut best = i64::MAX;
            for (dx, dz) in [
                (-1, 0),
                (1, 0),
                (0, -1),
                (0, 1),
                (-1, -1),
                (1, -1),
                (-1, 1),
                (1, 1),
            ] {
                if t.walkable_cell(cx + dx, cz + dz, infantry) {
                    let p = t.cell_center(cx + dx, cz + dz);
                    let dd = i64::from(p.0 - x).pow(2) + i64::from(p.1 - z).pow(2);
                    if dd < best {
                        best = dd;
                        goal = p;
                    }
                }
            }
            let e = self.entities.get_mut(&id).expect("listed above");
            if e.tac.clear_at == Some(at) && e.tac.clear_go.is_some() {
                // Closing in? Count the time it hasn't.
                if d >= e.tac.clear_best {
                    e.tac.clear_stall += 1;
                } else {
                    e.tac.clear_stall = 0;
                    e.tac.clear_best = d;
                }
            } else {
                e.tac.clear_stall = 0;
                e.tac.clear_best = d;
            }
            e.tac.clear_at = Some(at);
            e.tac.clear_go = Some(goal);
        }
    }

    /// Blasts this tick (events from `from` on) knock down the trees round
    /// them: every tree near the middle, fewer toward the edge, each away
    /// from the blast.
    pub fn fell_trees(&mut self, from: usize) {
        if self.terrain.is_none() || from >= self.events.len() {
            return;
        }
        let blasts: Vec<((i32, i32), i32)> = self.events[from..]
            .iter()
            .filter_map(|ev| match ev {
                GameEvent::Fired {
                    kind,
                    splash_milli,
                    flight: 0,
                    to,
                    ..
                } => fells(*kind).then_some((*to, *splash_milli)),
                GameEvent::RoundLanded {
                    kind,
                    splash_milli,
                    at,
                    ..
                } => fells(*kind).then_some((*at, *splash_milli)),
                GameEvent::Blast { at, r, kind } => {
                    (fells(*kind) || *kind == DamageKind::None).then_some((*at, *r))
                }
                GameEvent::MineBlast {
                    at, splash_milli, ..
                } => Some((*at, *splash_milli)),
                _ => None,
            })
            .filter(|(_, r)| *r >= 1_500)
            .collect();
        if blasts.is_empty() {
            return;
        }
        let tick = self.tick;
        let t = self.terrain.as_mut().expect("checked above");
        for ((bx, bz), splash) in blasts {
            let r = i64::from(splash) * 13 / 10 + 1_000;
            let (cx, cz) = t.world_cell(bx, bz);
            let span = (r / 2000 + 1) as i32;
            for dz in -span..=span {
                for dx in -span..=span {
                    let (a, b) = (cx + dx, cz + dz);
                    if a < 0
                        || b < 0
                        || a >= t.n as i32
                        || b >= t.n as i32
                        || t.blocker(a as usize, b as usize) != Some(FOREST)
                    {
                        continue;
                    }
                    let (wx, wz) = t.cell_center(a, b);
                    let (ex, ez) = (i64::from(wx - bx), i64::from(wz - bz));
                    let d2 = ex * ex + ez * ez;
                    if d2 > r * r {
                        continue;
                    }
                    let idx = b as u32 * t.n as u32 + a as u32;
                    // Inner half always; the outer half by a falling chance.
                    let k = (d2 * 1000 / (r * r)) as u32;
                    if k > 250 && chance(idx, tick, 1) > (1000 - k) * 9 / 10 {
                        continue;
                    }
                    let (mut fx, mut fz) = (ex as i32, ez as i32);
                    if fx == 0 && fz == 0 {
                        fx = chance(idx, tick, 2) as i32 - 500;
                        fz = chance(idx, tick, 3) as i32 - 500;
                    }
                    // A little scatter so a stand doesn't fall like combed hair.
                    let len = (ex.abs() + ez.abs()).max(1) as i32;
                    fx += (chance(idx, tick, 4) as i32 - 500) * len / 1400;
                    fz += (chance(idx, tick, 5) as i32 - 500) * len / 1400;
                    t.fallen.insert(
                        idx,
                        Fall {
                            dx: fx,
                            dz: fz,
                            tick,
                            gone: false,
                        },
                    );
                    t.set_blocker(a, b, FELLED);
                }
            }
        }
    }
}

/// Blast kinds that knock trees down.
fn fells(kind: DamageKind) -> bool {
    matches!(
        kind,
        DamageKind::Arty
            | DamageKind::Rocket
            | DamageKind::Bomb
            | DamageKind::Kamikaze
            | DamageKind::Thermo
            | DamageKind::Charge
            | DamageKind::Missile
            | DamageKind::Cannon
    )
}
