//! Naval warfare (Rust only; the data lives in `data/naval.json` and is
//! merged into the catalog by `data::merge_naval`).
//!
//! - Ships (`naval` units) sail on open water only: their own A* over
//!   water cells, kept off the shoreline, inside the body of water they
//!   float in. A goal on land becomes the nearest water of that body, so
//!   an attack-move on a base ends at its shore.
//! - A naval yard must stand on the shore of a body of water big enough to
//!   sail (`MIN_SEA` cells); its ships are launched at its dock and are
//!   repaired while they lie within `dock.r` of it.
//! - Weapons with `sea` (torpedoes, drone boats) only hit ships; `ship`
//!   multiplies damage against ships; a `w2` mount (a destroyer's deck gun)
//!   fires on its own reload at the nearest thing it can hit.
//! - Pirate skiffs (`board`) capture enemy vessels: alongside a damaged
//!   boat or ship for a few seconds, the crew goes over the side and the
//!   vessel changes hands. Submarines (`sub`) cannot be boarded.
//! - Maritime militia (`swarm`) fire 10% faster for each other trawler
//!   close by, up to 30%.
//! - Bots build a yard when the enemy base can be reached by sea, keep a
//!   fleet weighted by `navyW`, and send it at the shore nearest the enemy
//!   headquarters, pulling it back to the dock to repair when it is beaten.

use serde_json::Value;

use super::ai::{BotMemory, Landing, Stance};
use super::powers::{hypot, radius_of};
use super::rounds::Round;
use super::*;
use crate::terrain::TerrainMap;

/// Smallest body of water (cells) a naval yard may launch into.
pub const MIN_SEA: u32 = 300;
/// Most land between a yard's footprint and the water its pier runs into,
/// milli-units.
const PIER_GAP: i32 = 4000;
/// How far past the waterline a yard looks for its dock, milli-units.
const DOCK_RUN: i32 = 12_000;
/// Ships keep this much water either side on a straight run, milli-units.
const HULL: i32 = 900;

/// How far a landing craft's ramp reaches to dry ground, in cells.
pub const RAMP_CELLS: i32 = 8;

/// Per-unit naval state.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Sea {
    /// Resolved goal (on water) of the current move request.
    pub goal: (i32, i32),
    /// Pirate skiff: vessel being boarded and ticks alongside it.
    pub board: EntityId,
    pub board_ticks: u16,
    /// Militia trawlers: other trawlers close by.
    pub swarm: u8,
    /// Landing craft: sent to a point ashore, it unloads when it beaches.
    #[serde(default)]
    pub land: bool,
}

pub fn def_is_naval(d: &'static Value) -> bool {
    tactics::has(d.look("naval"))
}

/// A ship or boat.
pub fn is_naval(e: &Entity) -> bool {
    e.kind == EntityKind::Unit && abilities::unit_def(e).is_some_and(def_is_naval)
}

/// Whether `e`'s weapons may be turned on `t`: torpedoes and drone boats
/// (`w.sea`) only hit ships, and a ship's guns can't depress far enough to
/// hit a boarding boat already alongside it (its escorts can).
pub(super) fn may_hit(e: &Entity, t: &Entity) -> bool {
    if t.sea.board == e.id && t.sea.board_ticks > 0 {
        return false;
    }
    !abilities::unit_def(e).is_some_and(|d| tactics::has(d.look("w").look("sea"))) || is_naval(t)
}

/// Damage multiplier (thousandths) of `e`'s main weapon against `t`.
pub(super) fn ship_bonus(e: &Entity, t: &Entity) -> i64 {
    match abilities::unit_def(e).and_then(|d| d["w"]["ship"].as_f64()) {
        Some(k) if is_naval(t) => (k * 1000.0).round() as i64,
        _ => 1000,
    }
}

/// Is the building a naval yard?
pub fn is_yard(def: &Value) -> bool {
    def["role"] == "navalyard"
}

/// A pier running out of a yard at (x, z) towards quarter `q` (0 +z,
/// 1 +x, 2 -z, 3 -x, the way facing `6q` points): how far from the centre
/// the water starts, and the dock cell ships come out at. The water may
/// lap up under the seaward half of the yard and must start within
/// `PIER_GAP` of its edge, across the whole width of the pier.
fn pier(terrain: &TerrainMap, def: &Value, x: i32, z: i32, q: u8) -> Option<(i32, (i32, i32))> {
    let half = (def["size"].as_f64().unwrap_or(5.0) * 1000.0).round() as i32;
    let (s, c) = super::footprint::trig(q * 6);
    let (ax, az) = ((s / 1000) as i32, (c / 1000) as i32);
    let sea = |(cx, cz): (i32, i32)| {
        let b = terrain.water_body(cx, cz);
        b != 0 && terrain.water_body_size(b) >= MIN_SEA
    };
    let mut wet = None;
    let mut d = half / 2;
    while d <= half + PIER_GAP {
        if [-1000, 0, 1000]
            .iter()
            .all(|&o| sea(terrain.world_cell(x + ax * d + az * o, z + az * d + ax * o)))
        {
            wet = Some(d);
            break;
        }
        d += 1000;
    }
    let d0 = wet?;
    // Ships come out a little off the beach, past the pier head.
    let mut dock = None;
    let mut d = d0;
    while d <= d0 + DOCK_RUN {
        let c = terrain.world_cell(x + ax * d, z + az * d);
        if !sea(c) {
            break;
        }
        dock = Some(c);
        if terrain.shore_distance(c.0, c.1) >= 2 && d >= half + 6000 {
            break;
        }
        d += 1000;
    }
    dock.map(|c| (d0, c))
}

/// The facing (a quarter turn, 0/6/12/18) a yard at (x, z) takes so its
/// pier reaches the water, or `None` off the coast. The quarter nearest
/// `rot` wins when it works; otherwise the side with the nearest water.
pub fn yard_facing(terrain: &TerrainMap, def: &Value, x: i32, z: i32, rot: u8) -> Option<u8> {
    let want = ((rot % super::footprint::FACINGS + 3) / 6) % 4;
    (0..4u8)
        .filter_map(|q| pier(terrain, def, x, z, q).map(|(d0, _)| ((q != want, d0, q), q)))
        .min_by_key(|k| k.0)
        .map(|(_, q)| q * 6)
}

/// Where a yard at (x, z) turned to `facing` launches its ships.
pub fn dock_cell(terrain: &TerrainMap, def: &Value, x: i32, z: i32, facing: u8) -> Option<(i32, i32)> {
    let q = ((facing % super::footprint::FACINGS + 3) / 6) % 4;
    pier(terrain, def, x, z, q)
        .or_else(|| (0..4).find_map(|q| pier(terrain, def, x, z, q)))
        .map(|p| p.1)
}

/// Ground under a yard: firm land on its landward half (and a metre
/// round it), land or open water on the seaward half where the pier is.
pub(super) fn yard_ground_ok(terrain: &TerrainMap, foot: &super::footprint::Footprint) -> bool {
    let (cx, cz) = terrain.world_cell(foot.x, foot.z);
    if !terrain.walkable_cell(cx, cz, false) {
        return false;
    }
    let r = (foot.half + 1000) / 2000 + 1;
    for dz in -r..=r {
        for dx in -r..=r {
            let (wx, wz) = terrain.cell_center(cx + dx, cz + dz);
            if !foot.contains(wx, wz, 1000) {
                continue;
            }
            let (_, lz) = foot.local(wx, wz);
            let ok = terrain.walkable_cell(cx + dx, cz + dz, false)
                || (lz > 0 && terrain.navigable_cell(cx + dx, cz + dz));
            if !ok {
                return false;
            }
        }
    }
    true
}

/// Steer a ship toward (x, z) over water. Called from `move_unit`.
pub(super) fn move_ship(e: &mut Entity, x: i32, z: i32, t: &TerrainMap) {
    let (scx, scz) = t.world_cell(e.x, e.z);
    let body = t.water_body(scx, scz);
    if body == 0 {
        // Pushed onto the beach: back into the nearest water.
        if let Some((wx, wz)) = (1..=6).find_map(|r| {
            (-r..=r)
                .flat_map(|dz| (-r..=r).map(move |dx| (dx, dz)))
                .find(|&(dx, dz)| t.navigable_cell(scx + dx, scz + dz))
                .map(|(dx, dz)| t.cell_center(scx + dx, scz + dz))
        }) {
            advance_step(e, wx, wz);
        }
        return;
    }
    let req = t.world_cell(x, z);
    if !still_leads(e.path_target, req, (scx, scz)) {
        // A fleet sent off at once finds its ways over a few ticks.
        if SEARCH_LEFT.get() <= 0 {
            return;
        }
        e.path_target = Some(req);
        e.path.clear();
        e.path_index = 0;
        e.path_retry = 0;
        let goal = if t.water_body(req.0, req.1) == body {
            Some((x, z))
        } else {
            t.nearest_water(req.0, req.1, body, 56, 2)
                .map(|(gx, gz)| t.cell_center(gx, gz))
        };
        let Some(goal) = goal else {
            // Nowhere on this water is near the goal: stay put.
            e.sea.goal = (e.x, e.z);
            return;
        };
        e.sea.goal = goal;
        if !t.water_line_clear(e.x, e.z, goal.0, goal.1, HULL) {
            e.path = water_path(t, (e.x, e.z), goal, body);
            if e.path.is_empty() {
                e.sea.goal = (e.x, e.z);
            }
        }
    }
    let (gx, gz) = e.sea.goal;
    let was = (e.x, e.z);
    if let Some(&(wx, wz)) = e.path.get(e.path_index) {
        if advance_step(e, wx, wz) {
            e.path_index += 1;
        }
        // Locks an enemy keeps shut: wait at the gate.
        if t.gate_shut(e.owner, was, (e.x, e.z)) {
            (e.x, e.z) = was;
            e.path_index = e.path_index.saturating_sub(1);
        }
        return;
    }
    move_toward(e, gx, gz);
    if t.gate_shut(e.owner, was, (e.x, e.z)) {
        (e.x, e.z) = was;
    }
}

/// A* over the cells of one body of water from `from` to `to`, keeping off
/// the shoreline, then pulled tight with straight runs over open water.
fn water_path(t: &TerrainMap, from: (i32, i32), to: (i32, i32), body: u16) -> Vec<(i32, i32)> {
    let n = t.n;
    let (scx, scz) = t.world_cell(from.0, from.1);
    let Some(goal) = ({
        let (gx, gz) = t.world_cell(to.0, to.1);
        t.nearest_water(gx, gz, body, 8, 1)
    }) else {
        return Vec::new();
    };
    let w = n + 2;
    let idx = |x: i32, z: i32| (z as usize + 1) * w + x as usize + 1;
    let coords = |i: usize| ((i % w) as i32 - 1, (i / w) as i32 - 1);
    let (si, gi) = (idx(scx, scz), idx(goal.0, goal.1));
    let lanes = t.lanes();
    let near = ways::around(w);
    // A touch more than it is, or a long way looks at half the sea.
    let to_go = |c: (i32, i32)| {
        let h = path_heuristic(c, goal);
        h + h / 8
    };
    let cells = PATH_SCRATCH.with(|scratch| {
        let sc = &mut *scratch.borrow_mut();
        let now = sc.begin(w * w);
        let PathScratch { cells, sea: open, .. } = sc;
        cells[si] = Visit { stamp: now, cost: 0, parent: u32::MAX };
        // How far it could be in all, then the cell: ties go to the lower one.
        let key = |f: u64, i: usize| Reverse(f << 32 | i as u64);
        open.push(key(to_go((scx, scz)), si));
        let mut found = si == gi;
        let mut expanded = 0;
        while let Some(Reverse(top)) = open.pop() {
            let cur = (top & 0xffff_ffff) as usize;
            if cur == gi {
                found = true;
                break;
            }
            expanded += 1;
            if expanded > 60_000 {
                break;
            }
            let (cx, cz) = coords(cur);
            let cost = cells[cur].cost;
            // Has been here before, and cheaper.
            if u64::from(cost) + to_go((cx, cz)) < top >> 32 {
                continue;
            }
            let lane = lanes[cur];
            for (k, &(dx, dz)) in crate::terrain::DIRS.iter().enumerate() {
                if lane >> k & 1 == 0 {
                    continue;
                }
                let ni = cur.wrapping_add_signed(near[k]);
                let c = cost + if k < 4 { 1000 } else { 1414 } + [1200, 350, 0][usize::from(lanes[ni] >> 8).min(2)];
                let seen = &mut cells[ni];
                if seen.stamp != now || c < seen.cost {
                    *seen = Visit { stamp: now, cost: c, parent: cur as u32 };
                    open.push(key(u64::from(c) + to_go((cx + dx, cz + dz)), ni));
                }
            }
        }
        SEARCH_LEFT.set(SEARCH_LEFT.get() - expanded as i64 - 300);
        let mut way = Vec::new();
        if found {
            let mut c = gi;
            while c != si {
                way.push(c);
                c = cells[c].parent as usize;
            }
            way.push(si);
            way.reverse();
        }
        way
    });
    if cells.is_empty() {
        return Vec::new();
    }
    let pts: Vec<(i32, i32)> = cells
        .into_iter()
        .skip(1)
        .map(|i| {
            let (x, z) = coords(i);
            t.cell_center(x, z)
        })
        .chain(std::iter::once(to))
        .collect();
    // String pulling: from each point jump to the farthest point in sight.
    let mut out = Vec::new();
    let mut at = from;
    let mut i = 0;
    while i < pts.len() {
        let mut j = (i + 16).min(pts.len() - 1);
        while j > i && !t.water_line_clear(at.0, at.1, pts[j].0, pts[j].1, HULL) {
            j -= 1;
        }
        out.push(pts[j]);
        at = pts[j];
        i = j + 1;
    }
    out
}

/// Where a ship or boat may stand: open water for naval units, the ground
/// rules otherwise.
pub(super) fn passable(t: &TerrainMap, e: &Entity, cx: i32, cz: i32) -> bool {
    if is_naval(e) {
        t.navigable_cell(cx, cz)
    } else {
        t.walkable_cell(cx, cz, commandos::foot_of(e))
    }
}

/// Boarding thresholds for a skiff's owner: (seconds, light hull, heavy hull).
fn board_rule(game: &Game, owner: usize, b: &Value) -> (u64, f64, f64) {
    let ladders = game.players[owner]
        .upgrades
        .iter()
        .any(|u| catalog_upgrade(u).is_some_and(|d| tactics::has(&d["board"])));
    let t = b["t"].as_f64().unwrap_or(4.0);
    let (l, h) = (
        b["light"].as_f64().unwrap_or(0.75),
        b["heavy"].as_f64().unwrap_or(0.5),
    );
    if ladders {
        (
            ((t - 1.5).max(1.0) * f64::from(TICKS_PER_SECOND)) as u64,
            (l + 0.15).min(1.0),
            (h + 0.15).min(1.0),
        )
    } else {
        ((t * f64::from(TICKS_PER_SECOND)) as u64, l, h)
    }
}

fn catalog_upgrade(id: &str) -> Option<&'static Value> {
    crate::data::GameCatalog::embedded().upgrade(id)
}

/// Can a skiff of `team` board `t` right now?
fn boardable(game: &Game, team: u8, t: &Entity, light: f64, heavy: f64) -> bool {
    if !is_naval(t) || t.hp <= 0 || game.players[t.owner].team == team {
        return false;
    }
    let Some(d) = abilities::unit_def(t) else {
        return false;
    };
    if tactics::has(&d["sub"]) {
        return false;
    }
    let k = if t.spec.class == UnitClass::HeavyVehicle {
        heavy
    } else {
        light
    };
    f64::from(t.hp) <= f64::from(t.spec.hp) * k
}

impl Game {
    /// Whether the map has water big enough for a naval yard to launch into.
    pub fn has_sea(&self) -> bool {
        self.terrain
            .as_ref()
            .is_some_and(|t| (1..t.water().size.len() as u16).any(|b| t.water_body_size(b) >= MIN_SEA))
    }

    /// Whether a quarter of the map or more is one stretch of water.
    fn seaside(&self) -> bool {
        self.terrain.as_ref().is_some_and(|t| {
            let w = t.water();
            (1..w.size.len() as u16).map(|b| t.water_body_size(b) as usize).max().unwrap_or(0) * 4 >= w.body.len()
        })
    }

    /// Ship launch point for a unit finished at `building`, if it is a ship.
    pub(super) fn naval_spawn(&self, building: EntityId, unit_id: &str) -> Option<(i32, i32)> {
        let def = crate::data::GameCatalog::embedded().unit(unit_id)?;
        if !def_is_naval(def) {
            return None;
        }
        self.dock_of(building)
    }

    /// Up to `n` berths in open water round a dock, nearest first.
    fn berths(&self, dock: (i32, i32), n: usize) -> Vec<(i32, i32)> {
        const ROUND: [(i32, i32); 12] =
            [(1000, 0), (866, 500), (500, 866), (0, 1000), (-500, 866), (-866, 500), (-1000, 0), (-866, -500), (-500, -866), (0, -1000), (500, -866), (866, -500)];
        let Some(t) = self.terrain.as_ref() else { return Vec::new() };
        let home = t.world_cell(dock.0, dock.1);
        let sea = t.water_body(home.0, home.1);
        let mut out: Vec<(i32, i32)> = Vec::new();
        for r in [26, 44, 62, 80] {
            for (dx, dz) in ROUND {
                if out.len() == n {
                    return out;
                }
                let (x, z) = (dock.0 + dx * r, dock.1 + dz * r);
                let c = t.world_cell(x, z);
                if t.water_body(c.0, c.1) == sea && t.shore_distance(c.0, c.1) >= 5 && out.iter().all(|b| distance_sq(b.0, b.1, x, z) > 17_000i64.pow(2)) {
                    out.push((x, z));
                }
            }
        }
        out
    }

    /// The dock (open water) of a naval yard, milli-units.
    pub fn dock_of(&self, building: EntityId) -> Option<(i32, i32)> {
        let b = self.entities.get(&building)?;
        let def = abilities::unit_def(b)?;
        let t = self.terrain.as_ref()?;
        let (cx, cz) = dock_cell(t, def, b.x, b.z, b.facing)?;
        Some(t.cell_center(cx, cz))
    }

    /// Per-tick naval rules: deck guns, boarding, trawler swarms and dock
    /// repairs.
    pub(super) fn update_naval(&mut self) {
        if self.terrain.is_none() {
            return;
        }
        self.fire_deck_guns();
        if self.tick % 3 == 0 {
            self.update_boarding();
        }
        if self.tick % 15 == 0 {
            self.update_swarm();
        }
        // Swarming trawlers reload faster: one extra tick off in ten per neighbour.
        let k = self.tick % 10;
        for e in self.entities.values_mut() {
            if e.sea.swarm > 0 && e.cooldown > 1 && k < u64::from(e.sea.swarm) {
                e.cooldown -= 1;
            }
        }
        if self.tick % 30 == 0 {
            self.dock_repairs();
        }
        if self.tick % 10 == 0 {
            self.beach_landings();
        }
    }

    /// Landing craft sent ashore unload once they stop at the beach.
    fn beach_landings(&mut self) {
        let ready: Vec<(EntityId, usize)> = self
            .entities
            .values()
            .filter(|e| {
                e.sea.land
                    && e.path_index >= e.path.len()
                    && distance_sq(e.x, e.z, e.sea.goal.0, e.sea.goal.1) < 3000_i64.pow(2)
            })
            .map(|e| (e.id, e.owner))
            .collect();
        for (id, owner) in ready {
            let _ = self.unload(owner, id, None);
            if let Some(e) = self.entities.get_mut(&id) {
                e.sea.land = false;
                e.order = Order::Idle;
            }
        }
    }

    fn update_swarm(&mut self) {
        let trawlers: Vec<(EntityId, usize, i32, i32)> = self
            .entities
            .values()
            .filter(|e| {
                e.hp > 0 && abilities::unit_def(e).is_some_and(|d| tactics::has(&d["swarm"]))
            })
            .map(|e| (e.id, e.owner, e.x, e.z))
            .collect();
        for &(id, owner, x, z) in &trawlers {
            let n = trawlers
                .iter()
                .filter(|o| {
                    o.0 != id && o.1 == owner && distance_sq(x, z, o.2, o.3) < 12_000i64.pow(2)
                })
                .count()
                .min(3) as u8;
            if let Some(e) = self.entities.get_mut(&id) {
                e.sea.swarm = n;
            }
        }
    }

    fn dock_repairs(&mut self) {
        let yards: Vec<(usize, i32, i32, i64, f64)> = self
            .entities
            .values()
            .filter(|b| {
                b.kind == EntityKind::Building && b.construction.is_none() && b.emp_ticks == 0
            })
            .filter_map(|b| {
                let d = abilities::unit_def(b)?;
                let dock = d["dock"].as_object()?;
                // Around the dock water off the pier head.
                let t = self.terrain.as_ref()?;
                let (cx, cz) = dock_cell(t, d, b.x, b.z, b.facing)?;
                let (x, z) = t.cell_center(cx, cz);
                let r = (dock.get("r")?.as_f64()? * 1000.0) as i64;
                Some((b.owner, x, z, r, dock.get("rate")?.as_f64()?))
            })
            .collect();
        if yards.is_empty() {
            return;
        }
        let tick = self.tick;
        let mut healed = Vec::new();
        for e in self.entities.values_mut() {
            if e.hp <= 0
                || e.hp >= e.spec.hp
                || tick.saturating_sub(e.hit_at) < 5 * u64::from(TICKS_PER_SECOND)
                || !is_naval(e)
            {
                continue;
            }
            if let Some(y) = yards
                .iter()
                .find(|y| y.0 == e.owner && distance_sq(y.1, y.2, e.x, e.z) < y.3 * y.3)
            {
                e.hp = (e.hp + (f64::from(e.spec.hp) * y.4).ceil() as i32).min(e.spec.hp);
                healed.push(e.id);
            }
        }
        for id in healed {
            if (u64::from(id) + tick / 30) % 4 == 0 {
                self.events.push(GameEvent::Healed { id });
            }
        }
    }

    /// Secondary mounts (`w2`) on ships: fire at the nearest thing in reach.
    fn fire_deck_guns(&mut self) {
        let tick = self.tick;
        let tps = u64::from(TICKS_PER_SECOND);
        let mut shots: Vec<(EntityId, EntityId, i32, DamageKind, u64)> = Vec::new();
        for e in self.entities.values() {
            if e.kind != EntityKind::Unit || e.hp <= 0 || e.emp_ticks > 0 || e.tac.tow_ready > tick
            {
                continue;
            }
            let Some(d) = abilities::unit_def(e).filter(|d| def_is_naval(d)) else {
                continue;
            };
            let w = d.look("w2");
            let Some(kind) = w.look("type").as_str().and_then(DamageKind::from_catalog) else {
                continue;
            };
            let range =
                (w.look("range").as_f64().unwrap_or(0.0) * 1000.0 * f64::from(e.spec.range_milli)
                    / (d.look("w").look("range").as_f64().unwrap_or(1.0) * 1000.0).max(1.0))
                    as i64;
            let aa = tactics::has(w.look("aa"));
            let ag = w.look("ag").as_bool().unwrap_or(true);
            let team = self.players[e.owner].team;
            let mut best: Option<(i64, EntityId)> = None;
            for t in self.entities.values() {
                if t.hp <= 0
                    || t.inside.is_some()
                    || self.players[t.owner].team == team
                    || distance_sq(e.x, e.z, t.x, t.z) > (range + i64::from(radius_of(t))).pow(2)
                    || !self.sees(team, t)
                    || (t.kind == EntityKind::Building
                        && abilities::unit_def(t)
                            .is_some_and(|d| json_truthy(d.look("obst")) || json_truthy(d.look("civ"))))
                    || damage_multiplier_milli(kind, t.spec.class) == 0
                    || !may_hit(e, t)
                {
                    continue;
                }
                if if airborne(t) { !aa } else { !ag } {
                    continue;
                }
                let dd =
                    hypot(i64::from(t.x - e.x), i64::from(t.z - e.z)) - i64::from(radius_of(t)) / 2;
                if dd > range {
                    continue;
                }
                // Ships first, then whatever is closest.
                let score = dd + if is_naval(t) { 0 } else { 15_000 };
                if best.is_none_or(|b| score < b.0) {
                    best = Some((score, t.id));
                }
            }
            let Some((_, target)) = best else { continue };
            let base = d.look("w").look("dmg").as_f64().unwrap_or(0.0);
            let mods = if base > 0.0 {
                f64::from(e.spec.damage) / base
            } else {
                1.0
            };
            let dmg =
                w.look("dmg").as_f64().unwrap_or(0.0) * mods * field::rank_damage(e) as f64 / 1000.0;
            let cd = (w.look("reload").as_f64().unwrap_or(2.0) * tps as f64) as u64;
            shots.push((e.id, target, dmg.round() as i32, kind, cd));
        }
        for (by, target, dmg, kind, cd) in shots {
            let (Some(e), Some(t)) = (self.entities.get(&by), self.entities.get(&target)) else {
                continue;
            };
            let ship = abilities::unit_def(e)
                .and_then(|d| d.look("w2").look("ship").as_f64())
                .filter(|_| is_naval(t))
                .unwrap_or(1.0);
            let (owner, from, to) = (e.owner, (e.x, e.z), (t.x, t.z));
            let team = self.players[owner].team;
            let amount = (f64::from(dmg) * f64::from(damage_multiplier_milli(kind, t.spec.class))
                / 1000.0
                * ship) as i32;
            let l = hypot(i64::from(to.0 - from.0), i64::from(to.1 - from.1));
            let flight = (l * tps as i64 / 60_000).max(1) as u64;
            self.round_seq = self.round_seq.wrapping_add(1);
            let id = self.round_seq;
            self.rounds.push(Round {
                id,
                owner,
                team,
                by,
                target,
                home: true,
                from,
                to,
                launched: tick,
                lands: tick + flight,
                damage: amount,
                base: dmg,
                kind,
                splash: 0,
                nopd: true,
                scud: false,
                hits: 0,
                emp: 0,
                stun: 0,
                burn: (0, 0),
                fire: (0, 0, 0),
            });
            if let Some(e) = self.entities.get_mut(&by) {
                e.tac.tow_ready = tick + cd;
                e.fired_at = Some(tick);
            }
            self.events.push(GameEvent::Fired {
                by,
                target,
                kind,
                splash_milli: 0,
                from,
                to,
                flight: flight as u32,
                round: id,
            });
        }
    }

    /// Pirate skiffs close on a damaged enemy vessel and take it.
    fn update_boarding(&mut self) {
        let tps = u64::from(TICKS_PER_SECOND);
        let skiffs: Vec<(EntityId, usize, Value)> = self
            .entities
            .values()
            .filter(|e| e.hp > 0 && e.inside.is_none() && e.emp_ticks == 0)
            .filter_map(|e| {
                let b = abilities::unit_def(e)?.get("board")?.clone();
                b.is_object().then_some((e.id, e.owner, b))
            })
            .collect();
        let mut taken: Vec<EntityId> = Vec::new();
        let mut captures: Vec<(EntityId, EntityId, usize)> = Vec::new();
        for (id, owner, b) in skiffs {
            let team = self.players[owner].team;
            let (ticks, light, heavy) = board_rule(self, owner, &b);
            let reach = (b["r"].as_f64().unwrap_or(3.5) * 1000.0) as i64;
            let Some(s) = self.entities.get(&id) else {
                continue;
            };
            // The vessel it is ordered onto, else the nearest one in sight.
            let ordered = match s.order {
                Order::Attack { target } => Some(target),
                _ => None,
            };
            let free = matches!(
                s.order,
                Order::Idle | Order::AttackMove { .. } | Order::Guard { .. } | Order::Attack { .. }
            );
            let pick = ordered
                .filter(|t| !taken.contains(t))
                .and_then(|t| self.entities.get(&t))
                .filter(|t| boardable(self, team, t, light, heavy))
                .map(|t| t.id)
                .or_else(|| {
                    free.then(|| {
                        self.entities
                            .values()
                            .filter(|t| {
                                !taken.contains(&t.id)
                                    && boardable(self, team, t, light, heavy)
                                    && self.sees(team, t)
                            })
                            .map(|t| (distance_sq(s.x, s.z, t.x, t.z), t.id))
                            .filter(|(d, _)| *d < 22_000i64.pow(2))
                            .min()
                            .map(|(_, t)| t)
                    })
                    .flatten()
                });
            let Some(target) = pick else {
                if let Some(s) = self.entities.get_mut(&id) {
                    s.sea.board = 0;
                    s.sea.board_ticks = 0;
                }
                continue;
            };
            let (tx, tz, tr) = {
                let t = &self.entities[&target];
                (t.x, t.z, i64::from(radius_of(t)))
            };
            let terrain = self.terrain.as_ref();
            let s = self.entities.get_mut(&id).expect("skiff listed above");
            if s.sea.board != target {
                s.sea.board = target;
                s.sea.board_ticks = 0;
            }
            if !matches!(s.order, Order::Attack { target: t } if t == target) {
                s.resume = Some(s.order.clone()).filter(|o| !matches!(o, Order::Attack { .. }));
                s.order = Order::Attack { target };
            }
            let d = hypot(i64::from(tx - s.x), i64::from(tz - s.z));
            if d > reach + tr {
                s.sea.board_ticks = 0;
                // Close in past gun range: the main attack loop stops at 15.
                if let Some(t) = terrain {
                    for _ in 0..3 {
                        move_ship(s, tx, tz, t);
                    }
                }
                continue;
            }
            s.sea.board_ticks = s.sea.board_ticks.saturating_add(3);
            if u64::from(s.sea.board_ticks) >= ticks {
                taken.push(target);
                captures.push((id, target, owner));
            }
        }
        let _ = tps;
        for (skiff, target, owner) in captures {
            let at = self.entities.get(&target).map_or((0, 0), |t| (t.x, t.z));
            let from = self.entities.get(&target).map_or(owner, |t| t.owner);
            self.entities.remove(&skiff);
            self.defect(target, owner);
            if let Some(t) = self.entities.get_mut(&target) {
                // The prize crew sails home with what is left.
                t.cooldown = t.cooldown.max(2 * TICKS_PER_SECOND);
            }
            self.events.push(GameEvent::Boarded {
                by: skiff,
                id: target,
                from,
                to: owner,
                at,
            });
        }
    }

    /// The bot's sea lane: open water off its own coast (its yard's dock once
    /// built) and the water of the same sea closest to the enemy base. With
    /// that one too far inland, the nearest enemy who lives by the sea.
    /// `None` when no sea connects any two.
    pub(super) fn navy_lane(
        &self,
        owner: usize,
        base: (f64, f64),
        foe_home: (f64, f64),
    ) -> Option<((i32, i32), (i32, i32))> {
        let terrain = self.terrain.as_ref()?;
        let ms = |v: f64| (v * 1000.0).round() as i32;
        let home_sea = self
            .entities
            .values()
            .filter(|e| {
                e.owner == owner
                    && e.kind == EntityKind::Building
                    && abilities::unit_def(e).is_some_and(is_yard)
            })
            .find_map(|y| self.dock_of(y.id))
            .or_else(|| {
                let (cx, cz) = terrain.world_cell(ms(base.0), ms(base.1));
                (1..terrain.water().size.len() as u16)
                    .filter(|&b| terrain.water_body_size(b) >= MIN_SEA)
                    .filter_map(|b| terrain.nearest_water(cx, cz, b, 45, 2))
                    .min_by_key(|&(x, z)| (x - cx).pow(2) + (z - cz).pow(2))
                    .map(|(x, z)| terrain.cell_center(x, z))
            })?;
        let body = {
            let (cx, cz) = terrain.world_cell(home_sea.0, home_sea.1);
            terrain.water_body(cx, cz)
        };
        let shore = |x: i32, z: i32| {
            let (cx, cz) = terrain.world_cell(x, z);
            terrain.nearest_water(cx, cz, body, 40, 3)
        };
        let target = shore(ms(foe_home.0), ms(foe_home.1)).or_else(|| {
            let mut others: Vec<(i64, i32, i32)> = (0..self.players.len())
                .filter(|&q| self.players[q].team != self.players[owner].team && !self.players[q].defeated)
                .filter_map(|q| self.starts.get(q))
                .map(|&(x, z)| ((i64::from(x) - i64::from(home_sea.0)).pow(2) + (i64::from(z) - i64::from(home_sea.1)).pow(2), x, z))
                .collect();
            others.sort_unstable();
            others.into_iter().find_map(|(_, x, z)| shore(x, z))
        })?;
        Some((home_sea, terrain.cell_center(target.0, target.1)))
    }

    /// Should the bot put up a naval yard now?
    pub(super) fn bot_wants_yard(
        &self,
        owner: usize,
        level: u8,
        t: f64,
        base: (f64, f64),
        foe_home: (f64, f64),
    ) -> bool {
        let sea = self.seaside();
        let start_at = [420.0, 330.0, 260.0, 220.0][usize::from(level.min(3))] - if sea { 80.0 } else { 0.0 };
        let yards = self
            .entities
            .values()
            .filter(|e| e.owner == owner && e.kind == EntityKind::Building && abilities::unit_def(e).is_some_and(is_yard))
            .count();
        t > start_at
            && self.has_completed_role(owner, "factory")
            && yards < if level >= 2 && t > 540.0 && sea { 2 } else { 1 }
            && self.navy_lane(owner, base, foe_home).is_some()
    }

    /// Bot fleet: keep a fleet at the yard and send it at the enemy shore.
    /// Called from `bot_think` (the yard itself goes up through the normal
    /// build logic, see `bot_wants_yard`).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn bot_navy(
        &mut self,
        owner: usize,
        level: u8,
        a: &mut BotMemory,
        base: (f64, f64),
        foe_home: (f64, f64),
        t: f64,
    ) {
        let catalog = crate::data::GameCatalog::embedded();
        let f = self.force(owner);
        a.keel = 0;
        let Some((home_sea, target_sea)) = self.navy_lane(owner, base, foe_home) else {
            return;
        };
        // Ships a mission script commands itself are not the bot's to sail.
        let mine: Vec<Entity> = self
            .entities
            .values()
            .filter(|e| e.owner == owner && !a.scripted.contains(&e.id))
            .cloned()
            .collect();
        let yards: Vec<&Entity> = mine
            .iter()
            .filter(|e| {
                e.kind == EntityKind::Building && abilities::unit_def(e).is_some_and(is_yard)
            })
            .collect();
        let craft: Vec<&Entity> = mine.iter().filter(|e| is_naval(e) && garrison::is_carrier(e)).collect();
        let ships: Vec<&Entity> = mine.iter().filter(|e| is_naval(e) && !garrison::is_carrier(e)).collect();
        let fleet_value: f64 = ships
            .iter()
            .map(|e| f64::from(e.spec.cost) * f64::from(e.hp) / f64::from(e.spec.hp.max(1)))
            .sum();
        let credits = self.players[owner].credits;
        // Fleet production.
        let cap = [3usize, 5, 7, 9][usize::from(level.min(3))] + (t / 240.0) as usize;
        let smart = self.smart(owner);
        let spare = smart.then(|| {
            let (cap, used) = self.bandwidth(owner);
            cap - used
        });
        // By the sea a fleet is part of the plan, not what is left over.
        let fleet = if self.seaside() { [0, 2, 3, 4][usize::from(level.min(3))] + (t / if level >= 2 { 150.0 } else { 300.0 }) as usize } else { 0 };
        let saves = ships.len() < fleet;
        if ships.len() < cap {
            for y in yards
                .iter()
                .filter(|y| y.construction.is_none() && y.production.is_empty())
            {
                let list = f["trains"]["navalyard"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default();
                let mut best: Option<(f64, String, i32)> = None;
                let mut top: Option<(f64, i32)> = None;
                for id in list.iter().filter_map(Value::as_str) {
                    let Some(def) = catalog.unit(id) else {
                        continue;
                    };
                    let Some(w) = f["navyW"][id].as_f64() else {
                        continue;
                    };
                    if !self.requirements_met(owner, def.get("req")) || spare.is_some_and(|s| def["bw"].as_i64().unwrap_or(0) > i64::from(s)) {
                        continue;
                    }
                    let n = ships
                        .iter()
                        .filter(|s| s.catalog_id.as_deref() == Some(id))
                        .count();
                    let cost = self.cost_for(owner, def);
                    let mut score = w / (n as f64 + 1.0) * (0.7 + self.bot_random() * 0.6);
                    // Hunters and boarders only pay off once the enemy is afloat.
                    let foe_ships = self
                        .entities
                        .values()
                        .filter(|e| e.owner != owner && is_naval(e))
                        .count();
                    if (tactics::has(&def["w"]["sea"]) || def["board"].is_object())
                        && foe_ships == 0
                    {
                        score *= 0.3;
                    }
                    if top.is_none_or(|b| score > b.0) {
                        top = Some((score, cost));
                    }
                    if credits < cost + 300 {
                        score *= 0.01;
                    }
                    if best.as_ref().is_none_or(|b| score > b.0) {
                        best = Some((score, id.to_owned(), cost));
                    }
                }
                // With a few boats out it waits for the big one it wants.
                let dear = top.map_or(0, |b| b.1);
                let hold = saves && ships.len() >= 2 && best.as_ref().is_some_and(|b| b.2 * 10 < dear * 6) && self.bot_random() < 0.75;
                if saves && credits < dear + 300 {
                    a.keel = dear + 300;
                }
                if let Some((_, id, cost)) = best.filter(|_| !hold) {
                    if credits >= cost + 300 {
                        let _ = self.command(
                            owner,
                            Command::Train {
                                building: y.id,
                                unit_id: id,
                            },
                        );
                    }
                }
            }
        }
        if self.tick % 60 >= 15 {
            return;
        }
        self.bot_landing(owner, level, a, &mine, &craft, &yards, ships.len(), home_sea, target_sea, t);
        // A robotic fleet has its own strike plan (`fleet.rs`).
        if smart {
            return;
        }
        // Fleet orders.
        let attackers: Vec<&Entity> = ships
            .iter()
            .copied()
            .filter(|e| a.stance.get(&e.id) == Some(&Stance::Attack))
            .collect();
        let idle: Vec<&Entity> = ships
            .iter()
            .copied()
            .filter(|e| !a.stance.contains_key(&e.id))
            .collect();
        let launch = idle.len() >= [3, 3, 4, 4][usize::from(level.min(3))] && attackers.is_empty();
        if launch {
            let ids: Vec<EntityId> = idle
                .iter()
                .filter(|e| e.hp * 10 > e.spec.hp * 7)
                .map(|e| e.id)
                .collect();
            for id in &ids {
                a.stance.insert(*id, Stance::Attack);
            }
            a.navy_launch = fleet_value;
            if !ids.is_empty() {
                let _ = self.command(
                    owner,
                    Command::AttackMove {
                        ids,
                        x: target_sea.0,
                        z: target_sea.1,
                    },
                );
            }
            return;
        }
        if !attackers.is_empty() {
            let value: f64 = attackers
                .iter()
                .map(|e| f64::from(e.spec.cost) * f64::from(e.hp) / f64::from(e.spec.hp.max(1)))
                .sum();
            let beaten = value < a.navy_launch * 0.35;
            let back: Vec<EntityId> = attackers
                .iter()
                .filter(|e| beaten || e.hp * 10 < e.spec.hp * 3)
                .map(|e| e.id)
                .collect();
            if !back.is_empty() {
                for id in &back {
                    a.stance.insert(*id, Stance::Fall);
                }
                let _ = self.command(
                    owner,
                    Command::Move {
                        ids: back,
                        x: home_sea.0,
                        z: home_sea.1,
                    },
                );
            }
            let lagging: Vec<EntityId> = attackers
                .iter()
                .filter(|e| {
                    matches!(e.order, Order::Idle) && !(beaten || e.hp * 10 < e.spec.hp * 3)
                })
                .map(|e| e.id)
                .collect();
            if !lagging.is_empty() {
                // At the enemy shore: go for the nearest building in reach of the guns.
                let (cx, cz) = (target_sea.0, target_sea.1);
                let goal = self
                    .entities
                    .values()
                    .filter(|b| {
                        b.kind == EntityKind::Building
                            && self.players[b.owner].team != self.players[owner].team
                            && b.owner < self.players.len()
                    })
                    .filter(|b| !abilities::unit_def(b).is_some_and(|d| json_truthy(&d["civ"])))
                    .map(|b| (distance_sq(b.x, b.z, cx, cz), (b.x, b.z)))
                    .min()
                    .map_or(target_sea, |b| b.1);
                let _ = self.command(
                    owner,
                    Command::AttackMove {
                        ids: lagging,
                        x: goal.0,
                        z: goal.1,
                    },
                );
            }
        }
        // Repaired ships rejoin the reserve; the reserve waits at the dock.
        for e in &ships {
            if a.stance.get(&e.id) == Some(&Stance::Fall) && e.hp * 100 > e.spec.hp * 85 {
                a.stance.remove(&e.id);
            }
        }
        // Each lies at a berth of its own off the pier, so the dock stays free.
        let mut berths = self.berths(home_sea, idle.len());
        let near = |e: &Entity, b: &(i32, i32)| distance_sq(e.x, e.z, b.0, b.1) < 9_000i64.pow(2);
        let mut adrift: Vec<&Entity> = Vec::new();
        for e in &idle {
            match berths.iter().position(|b| near(e, b)) {
                Some(k) => drop(berths.remove(k)),
                None => adrift.push(e),
            }
        }
        for e in adrift.into_iter().filter(|e| matches!(e.order, Order::Idle) && e.hp * 10 > e.spec.hp * 7) {
            if berths.is_empty() {
                break;
            }
            let (x, z) = berths.remove(0);
            let _ = self.command(owner, Command::AttackMove { ids: vec![e.id], x, z });
        }
        // Skiffs go for whatever enemy vessel is limping nearby (update_boarding
        // does the rest); drone boats ride with the fleet.
    }

    /// Bot landings: build a landing craft, load a squad from the home army,
    /// put it ashore beside the enemy base and keep it attacking.
    #[allow(clippy::too_many_arguments)]
    fn bot_landing(
        &mut self,
        owner: usize,
        level: u8,
        a: &mut BotMemory,
        mine: &[Entity],
        craft: &[&Entity],
        yards: &[&Entity],
        warships: usize,
        home_sea: (i32, i32),
        target_sea: (i32, i32),
        t: f64,
    ) {
        let catalog = crate::data::GameCatalog::embedded();
        let team = self.players[owner].team;
        // The enemy building nearest the fleet's objective is where troops go.
        let goal = self
            .entities
            .values()
            .filter(|b| b.kind == EntityKind::Building && b.owner < self.players.len() && self.players[b.owner].team != team)
            .filter(|b| !abilities::unit_def(b).is_some_and(|d| json_truthy(&d["civ"])))
            .map(|b| (distance_sq(b.x, b.z, target_sea.0, target_sea.1), (b.x, b.z)))
            .min()
            .map(|b| b.1);
        // An island site someone else holds, or nobody.
        let isle = self
            .objectives
            .iter()
            .filter(|o| o.kind.flagged() && a.on_foot.get(&o.id).is_some_and(|k| !k))
            .filter(|o| o.owner.is_none_or(|p| self.players[p].team != team))
            .map(|o| (distance_sq(o.x, o.z, home_sea.0, home_sea.1), o.id))
            .min()
            .map(|o| o.1);
        let site = |g: &Game, id: u32| g.objectives.iter().find(|o| o.id == id).map(|o| (o.x, o.z));
        // Whoever landed for a site takes it and then holds it.
        let isles: Vec<(u32, i32, i32, bool)> = self
            .objectives
            .iter()
            .filter(|o| o.kind.flagged() && a.on_foot.get(&o.id).is_some_and(|k| !k))
            .map(|o| (o.id, o.x, o.z, o.owner.is_none_or(|p| self.players[p].team != team)))
            .collect();
        let on_isle = |e: &Entity| isles.iter().find(|o| distance_sq(o.1, o.2, e.x, e.z) < 60_000i64.pow(2)).copied();
        for e in mine.iter().filter(|e| a.stance.get(&e.id) == Some(&Stance::Landing) && e.inside.is_none() && matches!(e.order, Order::Idle)) {
            if let Some((objective, _, _, true)) = on_isle(e) {
                let _ = self.command(owner, Command::Capture { ids: vec![e.id], objective });
            }
        }
        // Troops already ashore keep pushing.
        if let Some(goal) = goal {
            let ashore: Vec<EntityId> = mine
                .iter()
                .filter(|e| {
                    a.stance.get(&e.id) == Some(&Stance::Landing)
                        && e.inside.is_none()
                        && matches!(e.order, Order::Idle)
                        && a.landing.as_ref().is_none_or(|l| !l.squad.contains(&e.id))
                        && on_isle(e).is_none()
                })
                .map(|e| e.id)
                .collect();
            if !ashore.is_empty() {
                let _ = self.command(owner, Command::AttackMove { ids: ashore, x: goal.0, z: goal.1 });
            }
        }
        if let Some(l) = a.landing.clone() {
            let Some(c) = craft.iter().find(|c| c.id == l.craft) else {
                // Sunk: whoever was not aboard goes back to the home army.
                for id in &l.squad {
                    a.stance.remove(id);
                }
                a.landing = None;
                return;
            };
            let aboard = self.occupants(c).len();
            let waiting = l.squad.iter().filter(|id| mine.iter().any(|e| e.id == **id && e.inside.is_none())).count();
            if !l.sailed {
                let late = t - l.since > 45.0;
                if aboard > 0 && (waiting == 0 || late) {
                    let Some(goal) = l.site.and_then(|id| site(self, id)).or(goal) else { return };
                    for id in &l.squad {
                        if mine.iter().any(|e| e.id == *id && e.inside.is_none()) {
                            a.stance.remove(id);
                            let _ = self.command(owner, Command::Stop { ids: vec![*id] });
                        }
                    }
                    let _ = self.command(owner, Command::Move { ids: vec![c.id], x: goal.0, z: goal.1 });
                    a.landing = Some(Landing { sailed: true, since: t, ..l });
                } else if late {
                    for id in &l.squad {
                        a.stance.remove(id);
                    }
                    let _ = self.command(owner, Command::Stop { ids: l.squad.clone() });
                    a.landing = None;
                }
            } else if aboard == 0 {
                let _ = self.command(owner, Command::Move { ids: vec![c.id], x: home_sea.0, z: home_sea.1 });
                a.landing = None;
            } else if matches!(c.order, Order::Idle) || t - l.since > 150.0 {
                // Stopped short of a beach: land wherever it can, or come home.
                if self.command(owner, Command::Unload { carrier: c.id, one: None }).is_err() && t - l.since > 150.0 {
                    let _ = self.command(owner, Command::Move { ids: vec![c.id], x: home_sea.0, z: home_sea.1 });
                    a.landing = Some(Landing { since: t, ..l });
                }
            }
            return;
        }
        let Some(c) = craft.iter().find(|c| c.hp * 2 > c.spec.hp && self.occupants(c).is_empty()) else {
            // No craft: build one once a few warships are out.
            let wanted = (warships >= 2 && goal.is_some() || warships >= 1 && isle.is_some()) && craft.is_empty() && level >= 1;
            let id = self.force(owner)["trains"]["navalyard"].as_array().and_then(|ships| {
                ships.iter().filter_map(Value::as_str).find(|id| {
                    catalog.unit(id).is_some_and(|d| json_truthy(&d["deck"]))
                })
            });
            if let (true, Some(id)) = (wanted, id) {
                let cost = catalog.unit(id).map_or(0, |d| self.cost_for(owner, d));
                if self.players[owner].credits >= cost + 300 {
                    if let Some(y) = yards.iter().find(|y| y.construction.is_none() && y.production.is_empty()) {
                        let _ = self.command(owner, Command::Train { building: y.id, unit_id: id.to_owned() });
                    }
                }
            }
            return;
        };
        // Load at the home dock: the craft must be back and the beach in reach.
        if distance_sq(c.x, c.z, home_sea.0, home_sea.1) > 26_000i64.pow(2) {
            if matches!(c.order, Order::Idle) {
                let _ = self.command(owner, Command::Move { ids: vec![c.id], x: home_sea.0, z: home_sea.1 });
            }
            return;
        }
        if goal.is_none() && isle.is_none() || !matches!(c.order, Order::Idle) || self.beach_near(c.x, c.z).is_none() {
            return;
        }
        let mut pool: Vec<&Entity> = mine
            .iter()
            .filter(|e| {
                e.kind == EntityKind::Unit
                    && !a.stance.contains_key(&e.id)
                    && e.inside.is_none()
                    && matches!(e.order, Order::Idle)
                    && abilities::unit_def(e).is_some_and(|d| d["w"].is_object() && !json_truthy(&d["role"]))
                    && distance_sq(e.x, e.z, c.x, c.z) < 90_000i64.pow(2)
                    && self.can_enter(e, c)
            })
            .collect();
        pool.sort_by_key(|e| (std::cmp::Reverse(e.spec.cost), e.id));
        if isle.is_some() {
            // A site needs a few pairs of boots, not the tanks.
            pool.retain(|e| e.spec.class == UnitClass::Infantry);
            pool.sort_by_key(|e| (std::cmp::Reverse(abilities::unit_def(e).is_some_and(|d| json_truthy(&d["capt"]))), e.id));
            pool.truncate(5);
        }
        let seats = self.seats(c);
        let mut used = 0;
        let mut squad = Vec::new();
        for e in pool {
            let need = abilities::unit_def(e).map_or(0, |d| if d["armor"] == "inf" { 1 } else if d["armor"] != "heavy" && d["r"].as_f64().unwrap_or(9.0) <= 1.5 { 3 } else { 6 });
            if used + need <= seats {
                used += need;
                squad.push(e.id);
            }
        }
        if if isle.is_some() { squad.len() < 2 } else { used * 2 < seats } {
            return;
        }
        if self.command(owner, Command::Enter { ids: squad.clone(), target: c.id }).is_ok() {
            for id in &squad {
                a.stance.insert(*id, Stance::Landing);
            }
            a.landing = Some(Landing { craft: c.id, squad, sailed: false, site: isle, since: t });
        }
    }
}
