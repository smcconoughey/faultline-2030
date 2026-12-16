//! Computer opponent: a port of `aiInit`/`aiStep` in `src/ai.js`.
//!
//! Ported: build orders per faction, power checks, the base layout search
//! (`findSpot`), depot placement next to supply, builders and haulers from
//! the headquarters, weighted army production (`armyW`), attack waves with
//! regrouping and retreat, base defence, derrick capture, upgrades, power
//! research and general power targeting (`bot_generals`).
//!
//! Not ported yet: doctrine choices, field kits, engineer field works, supply
//! crates, autonomous drones and selling buildings. Like the JS bot, it does
//! not garrison.
//!
//! Angles are never computed with `sin`/`cos`/`atan2`, whose results can
//! differ between platforms. Directions come from a fixed table of unit
//! vectors and from normalising with `sqrt`, which IEEE 754 rounds exactly.
use super::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Unit vectors at k * 360/32 degrees.
pub(crate) const DIRS: [(f64, f64); 32] = [
    (1.0, 0.0),
    (0.9807852804032304, 0.19509032201612825),
    (0.9238795325112867, 0.3826834323650898),
    (0.8314696123025452, 0.5555702330196022),
    (0.7071067811865476, 0.7071067811865475),
    (0.5555702330196023, 0.8314696123025452),
    (0.38268343236508984, 0.9238795325112867),
    (0.19509032201612833, 0.9807852804032304),
    (0.0, 1.0),
    (-0.1950903220161282, 0.9807852804032304),
    (-0.3826834323650897, 0.9238795325112867),
    (-0.555570233019602, 0.8314696123025455),
    (-0.7071067811865475, 0.7071067811865476),
    (-0.8314696123025453, 0.5555702330196022),
    (-0.9238795325112867, 0.3826834323650899),
    (-0.9807852804032304, 0.1950903220161286),
    (-1.0, 0.0),
    (-0.9807852804032304, -0.19509032201612836),
    (-0.9238795325112868, -0.38268343236508967),
    (-0.8314696123025455, -0.555570233019602),
    (-0.7071067811865477, -0.7071067811865475),
    (-0.5555702330196022, -0.8314696123025452),
    (-0.38268343236509034, -0.9238795325112865),
    (-0.19509032201612866, -0.9807852804032303),
    (0.0, -1.0),
    (0.1950903220161283, -0.9807852804032304),
    (0.38268343236509, -0.9238795325112866),
    (0.5555702330196018, -0.8314696123025455),
    (0.7071067811865474, -0.7071067811865477),
    (0.8314696123025452, -0.5555702330196022),
    (0.9238795325112865, -0.3826834323650904),
    (0.9807852804032303, -0.19509032201612872),
];

/// Roles that get a wide berth from each other, and defensive roles that may
/// sit closer. Mirrors `KEY` and `GUN` in `src/ai.js`.
const KEY: &[&str] = &[
    "hq", "power", "depot", "factory", "airfield", "tech", "super", "intel", "heavy", "cyber",
    "market", "wolfbay", "dropzone", "relay", "barracks",
];
const GUN: &[&str] = &[
    "turret", "aa", "pillbox", "fb_cram", "fb_tow", "fb_radar", "bunker", "tower", "traps",
];

/// What the bot has asked a unit to do, as `e.aiS` in `src/ai.js`.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stance {
    /// Part of an attack wave.
    Attack,
    /// Sent to capture a derrick.
    Capture,
    /// Pulled back to base to recover.
    Fall,
}

/// Per-player bot memory, as `pl.A` in `src/ai.js`. Kept in the game state
/// so that every peer that runs a bot makes the same decisions.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct BotMemory {
    pub build_order: Vec<String>,
    pub foe: Option<usize>,
    /// Map units (not milli-units), like the JS reference.
    pub gather: Option<(f64, f64)>,
    pub wave: u32,
    pub wave_value: f64,
    pub launch_value: f64,
    pub last_wave: f64,
    pub capture_at: f64,
    pub misc_at: f64,
    pub extra: u32,
    pub save: i32,
    pub stance: BTreeMap<EntityId, Stance>,
    /// Next research/upgrade check and next power check, in seconds.
    #[serde(default)]
    pub research_at: f64,
    /// Earliest time for the next per-unit upgrade, in seconds.
    #[serde(default)]
    pub unit_upgrade_at: f64,
    #[serde(default)]
    pub power_at: f64,
    /// Fleet value when the last naval sortie sailed.
    #[serde(default)]
    pub navy_launch: f64,
}

struct Difficulty {
    prod: f64,
    wave: u32,
    army_cap: usize,
    haul: usize,
    powers: bool,
    gap: f64,
    first: f64,
}

fn difficulty(level: u8) -> Difficulty {
    let key = ["easy", "medium", "hard", "brutal"][usize::from(level.min(3))];
    let d = &crate::data::GameCatalog::embedded().raw()["difficulties"][key];
    let n = |k: &str, default: f64| d[k].as_f64().unwrap_or(default);
    Difficulty {
        prod: n("prod", 1.0),
        wave: n("wave", 9.0) as u32,
        army_cap: n("armyCap", 24.0) as usize,
        haul: n("haul", 4.0) as usize,
        powers: d["pw"].as_bool().unwrap_or(false),
        gap: n("gap", 95.0),
        first: n("first", 400.0),
    }
}

/// A unit or building as the bot sees it, in map units.
#[derive(Clone)]
struct Seen {
    id: EntityId,
    x: f64,
    z: f64,
    hp: i32,
    max_hp: i32,
    def: &'static Value,
    role: &'static str,
    order: Order,
    done: bool,
    queue: Vec<String>,
}

impl Seen {
    fn new(e: &Entity) -> Option<Self> {
        let catalog = crate::data::GameCatalog::embedded();
        let id = e.catalog_id.as_deref()?;
        let def = if e.kind == EntityKind::Building {
            catalog.building(id)?
        } else {
            catalog.unit(id)?
        };
        Some(Self {
            id: e.id,
            x: f64::from(e.x) / 1000.0,
            z: f64::from(e.z) / 1000.0,
            hp: e.hp,
            max_hp: e.spec.hp,
            def,
            role: def["role"].as_str().unwrap_or(""),
            order: e.order.clone(),
            done: e.construction.is_none(),
            queue: e.production.iter().map(|p| p.unit_id.clone()).collect(),
        })
    }
    fn cost(&self) -> f64 {
        self.def["cost"].as_f64().unwrap_or(0.0)
    }
    fn armed(&self) -> bool {
        self.def["w"].is_object()
    }
    fn flag(&self, key: &str) -> bool {
        json_truthy(&self.def[key])
    }
    fn idle(&self) -> bool {
        self.order == Order::Idle
    }
    fn targeting(&self) -> bool {
        matches!(self.order, Order::Attack { .. })
    }
}

fn dist(ax: f64, az: f64, bx: f64, bz: f64) -> f64 {
    let (dx, dz) = (ax - bx, az - bz);
    (dx * dx + dz * dz).sqrt()
}

fn milli(v: f64) -> i32 {
    (v * 1000.0).round() as i32
}

impl Game {
    /// Uniform number in [0, 1) from the simulation's seeded generator, like
    /// `G.rng()` in the JS reference.
    pub(super) fn bot_random(&mut self) -> f64 {
        f64::from(self.rng.next_u32()) / 4_294_967_296.0
    }

    /// Rotate the unit vector `dir` by up to `spread` radians either way,
    /// approximating the JS `fdir + (rng() - .5) * spread` without trig.
    fn bot_turn(&mut self, dir: (f64, f64), spread: f64) -> (f64, f64) {
        let side = (self.bot_random() - 0.5) * spread;
        let (x, z) = (dir.0 - dir.1 * side, dir.1 + dir.0 * side);
        let len = (x * x + z * z).sqrt().max(1e-9);
        (x / len, z / len)
    }

    /// Where a player started: their headquarters, else any building, else
    /// any unit. Map units.
    fn bot_home(&self, owner: usize) -> Option<(f64, f64)> {
        let catalog = crate::data::GameCatalog::embedded();
        let mine = || self.entities.values().filter(move |e| e.owner == owner);
        let hq = mine().find(|e| {
            e.kind == EntityKind::Building
                && e.catalog_id
                    .as_deref()
                    .and_then(|id| catalog.building(id))
                    .is_some_and(|d| d["role"] == "hq")
        });
        let any = hq
            .or_else(|| mine().find(|e| e.kind == EntityKind::Building))
            .or_else(|| mine().next())?;
        Some((f64::from(any.x) / 1000.0, f64::from(any.z) / 1000.0))
    }

    /// Search rings around (cx, cz) for a spot where `def` can be built and
    /// keeps a lane free around the player's other buildings. Port of
    /// `findSpot` in `src/ai.js`; distances in map units.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn bot_find_spot(
        &mut self,
        owner: usize,
        def: &Value,
        cx: f64,
        cz: f64,
        r0: f64,
        r1: f64,
        margin: u8,
        loose: f64,
    ) -> Option<(i32, i32)> {
        let catalog = crate::data::GameCatalog::embedded();
        let role = def["role"].as_str().unwrap_or("");
        let key = KEY.contains(&role);
        let gun = GUN.contains(&role);
        let radius = def["r"].as_f64().or(def["size"].as_f64()).unwrap_or(2.0);
        let own: Vec<(f64, f64, f64, &str)> = self
            .entities
            .values()
            .filter(|e| e.owner == owner && e.kind == EntityKind::Building)
            .filter_map(|e| {
                let b = catalog.building(e.catalog_id.as_deref()?)?;
                Some((
                    f64::from(e.x) / 1000.0,
                    f64::from(e.z) / 1000.0,
                    b["r"].as_f64().or(b["size"].as_f64()).unwrap_or(2.0),
                    b["role"].as_str().unwrap_or(""),
                ))
            })
            .collect();
        let gap = |other: &str| {
            if margin == 0 {
                1.0
            } else if key && KEY.contains(&other) {
                11.0 * loose
            } else if gun || GUN.contains(&other) {
                5.0 * loose
            } else {
                7.0 * loose
            }
        };
        let mut r = r0;
        while r <= r1 {
            let step = if r < 14.0 { 2 } else { 1 };
            let start = (self.bot_random() * 32.0) as usize;
            for k in (0..32).step_by(step) {
                let (dx, dz) = DIRS[(start + k) % 32];
                let x = snap_map_coord(milli(cx + dx * r));
                let z = snap_map_coord(milli(cz + dz * r));
                if !self.can_place_building(def, x, z) {
                    continue;
                }
                let (wx, wz) = (f64::from(x) / 1000.0, f64::from(z) / 1000.0);
                let clear = own.iter().all(|&(bx, bz, br, brole)| {
                    let lane = (wx - bx).abs() < br + radius + 1.0
                        && wz > bz
                        && wz - bz < br + radius + 9.0;
                    !lane && dist(wx, wz, bx, bz) >= br + radius + gap(brole)
                });
                if clear {
                    return Some((x, z));
                }
            }
            r += 3.0;
        }
        None
    }

    fn bot_init(&mut self, owner: usize, level: u8) {
        if self.bots.contains_key(&owner) {
            return;
        }
        let catalog = crate::data::GameCatalog::embedded();
        let d = difficulty(level);
        let f = catalog
            .faction(self.players[owner].faction.key())
            .expect("known faction");
        let split = if self.bot_random() < 0.5 {
            "heavy"
        } else {
            "cyber"
        };
        let orders = f["bos"].as_array().cloned().unwrap_or_default();
        let pick = (self.bot_random() * orders.len() as f64) as usize;
        let build_order = orders
            .get(pick)
            .and_then(Value::as_array)
            .map(|o| {
                o.iter()
                    .filter_map(Value::as_str)
                    .map(|r| if r == "SPLIT" { split } else { r }.to_owned())
                    .collect()
            })
            .unwrap_or_default();
        self.bots.insert(
            owner,
            BotMemory {
                build_order,
                wave: d.wave,
                wave_value: 2600.0 * f64::from(d.wave) / 12.0,
                capture_at: 20.0 + owner as f64 * 3.0,
                misc_at: 30.0,
                ..BotMemory::default()
            },
        );
    }

    /// Computer opponent. Call once per simulation tick for each computer
    /// seat; like the JS game, it thinks on every 15th tick, staggered by
    /// seat. `level` is 0 easy, 1 medium, 2 hard, 3 brutal.
    pub fn ai_step(&mut self, owner: usize, level: u8) -> Result<(), GameError> {
        if owner >= self.players.len() {
            return Err(GameError::InvalidPlayer);
        }
        if self.over || self.players[owner].defeated {
            return Ok(());
        }
        if (self.tick + owner as u64 * 4) % 15 != 0 {
            return Ok(());
        }
        self.bot_init(owner, level);
        let mut memory = self.bots.remove(&owner).unwrap_or_default();
        let result = self.bot_think(owner, level, &mut memory);
        self.bots.insert(owner, memory);
        result
    }

    fn bot_think(&mut self, owner: usize, level: u8, a: &mut BotMemory) -> Result<(), GameError> {
        let catalog = crate::data::GameCatalog::embedded();
        let d = difficulty(level);
        let t = self.tick as f64 / f64::from(TICKS_PER_SECOND);
        let team = self.players[owner].team;
        let faction = self.players[owner].faction.key();
        let f = catalog.faction(faction).ok_or(GameError::InvalidConfig)?;
        let enemies: Vec<usize> = (0..self.players.len())
            .filter(|&i| self.players[i].team != team && !self.players[i].defeated)
            .collect();
        if enemies.is_empty() {
            return Ok(());
        }
        let Some(start) = self.bot_home(owner) else {
            return Ok(());
        };
        let homes: BTreeMap<usize, (f64, f64)> = enemies
            .iter()
            .filter_map(|&q| Some((q, self.bot_home(q)?)))
            .collect();
        if a.foe
            .is_none_or(|q| self.players[q].defeated || !homes.contains_key(&q))
        {
            let mut sorted: Vec<usize> = homes.keys().copied().collect();
            sorted.sort_by(|p, q| {
                let dp = dist(homes[p].0, homes[p].1, start.0, start.1);
                let dq = dist(homes[q].0, homes[q].1, start.0, start.1);
                dp.total_cmp(&dq)
            });
            if sorted.is_empty() {
                return Ok(());
            }
            let roll = self.bot_random();
            let pick = if roll < 0.7 {
                0
            } else {
                (self.bot_random() * sorted.len() as f64) as usize
            };
            a.foe = Some(sorted[pick.min(sorted.len() - 1)]);
        }
        let foe = a.foe.expect("chosen above");
        let foe_home = homes[&foe];
        let fdir = {
            let (dx, dz) = (foe_home.0 - start.0, foe_home.1 - start.1);
            let len = (dx * dx + dz * dz).sqrt();
            if len > 0.0 {
                (dx / len, dz / len)
            } else {
                (1.0, 0.0)
            }
        };

        // Inventory.
        let mine: Vec<Seen> = self
            .entities
            .values()
            .filter(|e| e.owner == owner)
            .filter_map(Seen::new)
            .collect();
        a.stance.retain(|id, _| self.entities.contains_key(id));
        let buildings: Vec<&Seen> = mine.iter().filter(|s| s.def["kind"] == "bld").collect();
        let hq = buildings.iter().find(|b| b.role == "hq").copied();
        let base = hq.map_or(start, |h| (h.x, h.z));
        let gather = *a
            .gather
            .get_or_insert((base.0 + fdir.0 * 22.0, base.1 + fdir.1 * 22.0));
        let mut have: BTreeMap<&str, usize> = BTreeMap::new();
        for b in &buildings {
            let role = if b.role.starts_with("fb_") {
                "turret"
            } else {
                b.role
            };
            *have.entry(role).or_default() += 1;
        }
        let has = |role: &str| have.get(role).copied().unwrap_or(0);
        let sites: Vec<&Seen> = buildings.iter().copied().filter(|b| !b.done).collect();
        let units: Vec<&Seen> = mine.iter().filter(|s| s.def["kind"] == "unit").collect();
        let builders: Vec<&Seen> = units
            .iter()
            .copied()
            .filter(|u| u.role == "builder")
            .collect();
        let haulers: Vec<&Seen> = units
            .iter()
            .copied()
            .filter(|u| u.role == "hauler")
            .collect();
        let support: Vec<&Seen> = units
            .iter()
            .copied()
            .filter(|u| {
                !matches!(u.role, "builder" | "hauler")
                    && (u.flag("sup") || u.flag("carry") || (u.flag("heal") && !u.armed()))
            })
            .collect();
        let army: Vec<&Seen> = units
            .iter()
            .copied()
            .filter(|u| {
                !matches!(u.role, "builder" | "hauler")
                    && u.armed()
                    && !u.flag("income")
                    && !u.flag("auto")
                    && !u.flag("naval")
                    && !support.iter().any(|s| s.id == u.id)
            })
            .collect();
        let count = |id: &str| units.iter().filter(|u| u.def["id"] == id).count();
        let credits = self.players[owner].credits;
        let cost_of = |def: &Value| def["cost"].as_f64().unwrap_or(0.0).round() as i32;
        let building_def = |role: &str| catalog.building(&format!("{faction}_{role}"));

        // Supply drops: send the nearest ground fighter to a crate that is
        // down (or about to be) near our forces.
        let reach = [30.0, 45.0, 60.0, 60.0][usize::from(level.min(3))];
        let crates: Vec<(f64, f64, u64)> = self
            .drops
            .crates
            .iter()
            .map(|c| (f64::from(c.x) / 1000.0, f64::from(c.z) / 1000.0, c.land))
            .collect();
        for (cx, cz, land) in crates {
            if land > self.tick + 4 * u64::from(TICKS_PER_SECOND) {
                continue;
            }
            let best = army
                .iter()
                .filter(|u| !u.flag("fly") && !u.flag("auton"))
                .map(|u| (((u.x - cx).powi(2) + (u.z - cz).powi(2)).sqrt(), *u))
                .filter(|(d, _)| *d < reach)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, u)) = best {
                let (x, z) = ((cx * 1000.0).round() as i32, (cz * 1000.0).round() as i32);
                if !matches!(u.order, Order::Move { x: ox, z: oz } if ox == x && oz == z) {
                    let _ = self.command(owner, Command::Move { ids: vec![u.id], x, z });
                }
            }
        }

        // Construction: put idle builders on unfinished sites first.
        let working = |s: &Seen| {
            builders
                .iter()
                .any(|b| matches!(b.order, Order::Build { target } if target == s.id))
        };
        let mut assigned = Vec::new();
        for site in &sites {
            if working(site) {
                continue;
            }
            if let Some(b) = builders.iter().find(|b| {
                !assigned.contains(&b.id) && matches!(b.order, Order::Idle | Order::Move { .. })
            }) {
                assigned.push(b.id);
                let _ = self.command(
                    owner,
                    Command::Work {
                        builders: vec![b.id],
                        building: site.id,
                    },
                );
            }
        }
        let idle: Vec<&Seen> = builders
            .iter()
            .copied()
            .filter(|b| b.idle() && !assigned.contains(&b.id))
            .collect();
        a.save = 0;
        let uses_power = json_truthy(&f["usesPower"]);
        if !idle.is_empty() && sites.len() < if d.prod > 1.0 { 2 } else { 1 } {
            let p = &self.players[owner];
            let mut want: Option<String> = None;
            if has("hq") == 0 {
                want = Some("hq".into());
            } else if uses_power
                && p.power_use + 1 >= p.power
                && !sites.iter().any(|s| s.role == "power")
            {
                want = Some("power".into());
            }
            // On a sea map the yard jumps the queue once the factory is up.
            if want.is_none() && self.bot_wants_yard(owner, level, t, base, foe_home) {
                want = Some("navalyard".into());
            }
            if want.is_none() {
                let mut need: BTreeMap<&str, usize> = BTreeMap::new();
                for role in &a.build_order {
                    let n = need.entry(role.as_str()).or_default();
                    *n += 1;
                    if has(role) < *n {
                        want = Some(role.clone());
                        break;
                    }
                }
            }
            let req_ok = |role: &str| {
                building_def(role).is_some_and(|b| self.requirements_met(owner, b.get("req")))
            };
            if want.is_none()
                && d.powers
                && has("intel") == 0
                && t > 450.0
                && army.len() >= 8
                && req_ok("intel")
            {
                want = Some("intel".into());
            }
            if want.is_none()
                && d.powers
                && has("super") == 0
                && has("intel") > 0
                && t > 690.0
                && army.len() >= 12
                && req_ok("super")
            {
                want = Some("super".into());
            }
            if want.is_none() && credits > 2500 && a.extra < 10 {
                let skip = [
                    "ied", "decoy", "turret", "aa", "super", "intel", "bunker", "tower", "traps",
                    "navalyard",
                ];
                let late: Vec<String> = f["builds"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .filter(|r| has(r) == 0 && !skip.contains(r))
                    .filter(|r| {
                        building_def(r)
                            .and_then(|b| b["excl"].as_str())
                            .is_none_or(|x| has(x) == 0)
                    })
                    .map(str::to_owned)
                    .collect();
                let options: Vec<String> = if late.is_empty() {
                    let extra = if uses_power { "airfield" } else { "tech" };
                    ["factory", "turret", "aa", "barracks", extra]
                        .into_iter()
                        .filter(|r| has(r) < if matches!(*r, "turret" | "aa") { 6 } else { 3 })
                        .map(str::to_owned)
                        .collect()
                } else {
                    late
                };
                if !options.is_empty() {
                    let i = (self.bot_random() * options.len() as f64) as usize;
                    want = Some(options[i.min(options.len() - 1)].clone());
                }
            }
            if let Some(role) = want.clone() {
                if building_def(&role)
                    .and_then(|b| b["excl"].as_str())
                    .is_some_and(|x| has(x) > 0)
                {
                    want = None;
                }
            }
            if let Some(mut role) = want {
                // Build a missing prerequisite first.
                for _ in 0..3 {
                    let Some(req) = building_def(&role).and_then(|b| b.get("req")) else {
                        break;
                    };
                    let reqs: Vec<&str> = match req {
                        Value::String(s) => vec![s.as_str()],
                        Value::Array(v) => v.iter().filter_map(Value::as_str).collect(),
                        _ => break,
                    };
                    if reqs.is_empty() || reqs.iter().any(|r| has(r) > 0) {
                        break;
                    }
                    role = reqs[0].to_owned();
                }
                if let Some(dd) = building_def(&role) {
                    let cost = cost_of(dd);
                    let allowed = self.requirements_met(owner, dd.get("req"));
                    if allowed && credits < cost {
                        a.save = cost;
                    }
                    if allowed && credits >= cost {
                        let mut spot = None;
                        if role == "depot" {
                            let depots: Vec<(f64, f64)> = buildings
                                .iter()
                                .filter(|b| b.role == "depot")
                                .map(|b| (b.x, b.z))
                                .collect();
                            let best = self
                                .piles
                                .iter()
                                .filter(|p| p.amount > 1500)
                                .map(|p| {
                                    let (px, pz) =
                                        (f64::from(p.x) / 1000.0, f64::from(p.z) / 1000.0);
                                    let mut score = dist(px, pz, base.0, base.1);
                                    if depots.iter().any(|&(x, z)| dist(x, z, px, pz) < 26.0) {
                                        score += 400.0;
                                    }
                                    for h in homes.values() {
                                        if dist(px, pz, h.0, h.1) < 60.0 {
                                            score += 300.0;
                                        }
                                    }
                                    (score, px, pz)
                                })
                                .min_by(|p, q| p.0.total_cmp(&q.0));
                            if let Some((_, px, pz)) = best {
                                spot = self.bot_find_spot(owner, dd, px, pz, 10.0, 26.0, 1, 1.0);
                            }
                        } else if role == "turret" {
                            let dir = self.bot_turn(fdir, 1.6);
                            spot = self.bot_find_spot(
                                owner,
                                dd,
                                base.0 + dir.0 * 26.0,
                                base.1 + dir.1 * 26.0,
                                0.0,
                                16.0,
                                1,
                                1.0,
                            );
                        } else if role == "aa" {
                            spot =
                                self.bot_find_spot(owner, dd, base.0, base.1, 12.0, 30.0, 1, 1.0);
                        }
                        if spot.is_none() {
                            spot =
                                self.bot_find_spot(owner, dd, base.0, base.1, 16.0, 92.0, 2, 1.0);
                        }
                        if spot.is_none() {
                            spot =
                                self.bot_find_spot(owner, dd, base.0, base.1, 12.0, 70.0, 1, 0.45);
                        }
                        if let Some((x, z)) = spot {
                            let id = dd["id"].as_str().unwrap_or_default().to_owned();
                            let ok = self
                                .command(
                                    owner,
                                    Command::Construct {
                                        builders: vec![idle[0].id],
                                        building_id: id,
                                        x,
                                        z,
                                    },
                                )
                                .is_ok();
                            if ok && !a.build_order.contains(&role) {
                                a.extra += 1;
                            }
                        }
                    }
                }
            }
        } else if let Some(builder) = idle.first() {
            if let Some(b) = buildings
                .iter()
                .find(|b| b.done && b.hp * 10 < b.max_hp * 6 && !working(b))
            {
                let _ = self.command(
                    owner,
                    Command::Work {
                        builders: vec![builder.id],
                        building: b.id,
                    },
                );
            }
        }

        // Economy units from the headquarters.
        let builder_id = f["builder"].as_str().unwrap_or_default();
        let hauler_id = f["hauler"].as_str().unwrap_or_default();
        let piles_left = self.piles.iter().any(|p| p.amount > 0);
        if let Some(hq) = hq.filter(|h| h.done && h.queue.len() < 2) {
            let queued = |id: &str| hq.queue.iter().filter(|q| *q == id).count();
            let depots = has("depot");
            let want_haulers = (d.haul * depots.max(1)).min(14);
            let builders_wanted = if t > 240.0 && d.prod >= 1.0 { 2 } else { 1 };
            if builders.len() + queued(builder_id) < builders_wanted {
                let _ = self.command(
                    owner,
                    Command::Train {
                        building: hq.id,
                        unit_id: builder_id.to_owned(),
                    },
                );
            } else if piles_left
                && haulers.len() + queued(hauler_id) < want_haulers
                && (depots > 0 || haulers.len() < 2)
            {
                let _ = self.command(
                    owner,
                    Command::Train {
                        building: hq.id,
                        unit_id: hauler_id.to_owned(),
                    },
                );
            }
        }
        let idle_haulers: Vec<EntityId> =
            haulers.iter().filter(|h| h.idle()).map(|h| h.id).collect();
        if piles_left && !idle_haulers.is_empty() {
            let _ = self.command(
                owner,
                Command::Haul {
                    ids: idle_haulers,
                    pile: None,
                },
            );
        }

        // Army production, weighted by the faction's armyW table.
        let cap = d.army_cap + (t / 150.0).floor() as usize * 2;
        let enemy_air = self.entities.values().any(|e| {
            enemies.contains(&e.owner)
                && e.catalog_id
                    .as_deref()
                    .and_then(|id| catalog.unit(id))
                    .is_some_and(|u| json_truthy(&u["fly"]) && u["w"].is_object())
        });
        let army_floor = if faction == "ashfall" {
            30.min(12 + (t / 40.0) as usize)
        } else {
            14.min(4 + (t / 100.0) as usize)
        };
        let reserve = if a.save > 0 && army.len() >= army_floor {
            a.save
        } else if sites.is_empty() {
            200
        } else {
            0
        };
        if army.len() < cap {
            let per_building = if d.prod > 1.0 { 2 } else { 1 };
            for b in &buildings {
                if !b.done || b.queue.len() >= per_building || b.role == "hq" {
                    continue;
                }
                let Some(list) = f["trains"][b.role].as_array() else {
                    continue;
                };
                let mut best: Option<(&Value, f64)> = None;
                let mut top: Option<(&Value, f64)> = None;
                for id in list.iter().filter_map(Value::as_str) {
                    let Some(def) = catalog.unit(id) else {
                        continue;
                    };
                    let Some(weight) = f["armyW"][id].as_f64().filter(|w| *w > 0.0) else {
                        continue;
                    };
                    if !self.requirements_met(owner, def.get("req")) {
                        continue;
                    }
                    let n = count(id);
                    let truthy = |k: &str| json_truthy(&def[k]);
                    if (truthy("sup") || truthy("income"))
                        && n >= if truthy("income") {
                            3
                        } else {
                            1 + usize::from(t > 480.0)
                        }
                    {
                        continue;
                    }
                    if ((truthy("heal") && !def["w"].is_object()) || truthy("ghillie"))
                        && n >= 1 + army.len() / if truthy("ghillie") { 10 } else { 8 }
                    {
                        continue;
                    }
                    let cost = def["cost"].as_f64().unwrap_or(0.0);
                    let aa = def["tags"]
                        .as_array()
                        .is_some_and(|tags| tags.iter().any(|t| t == "aa"));
                    let mut score = weight * if aa && enemy_air { 2.2 } else { 1.0 }
                        / (n as f64 + 1.0)
                        * (0.7 + self.bot_random() * 0.6);
                    score *= if def.get("req").is_some() {
                        1.0 + (t / 240.0).min(2.5)
                    } else {
                        1.0
                    } * if cost < 400.0 && !truthy("capt") {
                        (1.0 - t / 800.0).max(0.3)
                    } else {
                        1.0
                    };
                    if cost < 250.0 && !truthy("capt") && n >= 4 {
                        continue;
                    }
                    if def["armor"] == "inf" && cost < 350.0 && n >= 6 + (t / 100.0) as usize {
                        continue;
                    }
                    if top.is_none_or(|(_, s)| score > s) {
                        top = Some((def, score));
                    }
                    if f64::from(credits) < cost + f64::from(reserve) {
                        score *= 0.01;
                    }
                    if best.is_none_or(|(_, s)| score > s) {
                        best = Some((def, score));
                    }
                }
                if let (Some((bd, _)), Some((td, _))) = (best, top) {
                    if bd["id"] != td["id"]
                        && cost_of(bd) * 10 < cost_of(td) * 6
                        && army.len() >= 6
                        && self.bot_random() < 0.75
                    {
                        best = None;
                    }
                }
                if let Some((def, _)) = best {
                    if credits >= cost_of(def) + reserve {
                        let _ = self.command(
                            owner,
                            Command::Train {
                                building: b.id,
                                unit_id: def["id"].as_str().unwrap_or_default().to_owned(),
                            },
                        );
                    }
                }
            }
        }

        // Support units follow the army.
        if t > a.misc_at {
            a.misc_at = t + 6.0;
            // Doctrine: Meridian toggles Overcharge with spare power; the
            // others commit to one pick for the match.
            let ch = &catalog.raw()["choices"][faction];
            let req = ch["req"].as_str().unwrap_or("");
            if self.has_completed_role(owner, req) && self.players[owner].choice_until <= self.tick {
                let opts: Vec<&str> = ch["opts"].as_array().into_iter().flatten().filter_map(|o| o["id"].as_str()).collect();
                let p = &self.players[owner];
                let want = if faction == "meridian" {
                    let weak = buildings.iter().any(|b| b.role == "power" && b.hp * 2 < b.max_hp);
                    Some(if p.power - p.power_use >= 3 && !weak { "oc" } else { "safe" })
                } else if p.choice.is_none() && !opts.is_empty() {
                    Some(opts[(owner * 7 + self.players.len()) % opts.len()])
                } else {
                    None
                };
                if let Some(w) = want {
                    if p.choice.as_deref().unwrap_or("safe") != w {
                        let _ = self.command(owner, Command::Choose { id: w.to_owned() });
                    }
                }
            }
            // Autonomous units: a fresh zone every minute or so, like ai.js.
            let autos: Vec<(EntityId, Vec<String>)> = units
                .iter()
                .filter(|u| u.def["auton"].is_array())
                .filter(|u| (u.id as u64 + self.tick / (30 * 6)) % 10 == 0)
                .map(|u| (u.id, u.def["auton"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect()))
                .collect();
            for (id, docs) in autos {
                let depot = self
                    .entities
                    .values()
                    .filter(|b| b.owner == foe && b.kind == EntityKind::Building)
                    .find(|b| crate::sim::abilities::unit_def(b).is_some_and(|d| d["role"] == "depot" || d["role"] == "hq"))
                    .map(|b| (b.x, b.z))
                    .unwrap_or((milli(foe_home.0), milli(foe_home.1)));
                let has = |d: &str| docs.iter().any(|x| x == d);
                let power = (has("strike") && t > 420.0)
                    .then(|| {
                        self.entities
                            .values()
                            .filter(|b| b.owner == foe && b.kind == EntityKind::Building && self.explored(team, b.x, b.z))
                            .find(|b| crate::sim::abilities::unit_def(b).is_some_and(|d| d["role"] == "power"))
                            .map(|b| (b.x, b.z))
                    })
                    .flatten();
                let jitter = |k: u32| ((id.wrapping_mul(2_654_435_761).wrapping_add(k) >> 8) % 14_000) as i32 - 7000;
                let (doc, x, z) = if let Some((x, z)) = power {
                    ("strike".to_owned(), x, z)
                } else if has("swarm") {
                    ("swarm".to_owned(), milli(foe_home.0 - fdir.0 * 34.0), milli(foe_home.1 - fdir.1 * 34.0))
                } else if docs.first().is_some_and(|d| d == "escort") && id % 2 == 0 {
                    let g = a.gather.unwrap_or(foe_home);
                    ("escort".to_owned(), milli(g.0), milli(g.1))
                } else {
                    let d = if has("raid") { "raid".to_owned() } else { docs[0].clone() };
                    (d, depot.0 + jitter(1), depot.1 + jitter(2))
                };
                let _ = self.command(owner, Command::Mission { ids: vec![id], doc, x, z });
            }
            if faction == "coalition" && !self.players[owner].logi && self.players[owner].credits > 2600 {
                let _ = self.command(owner, Command::BuyLogistics);
            }
            // Coalition fits kits to tanks and spotters when flush.
            if faction == "coalition" && self.players[owner].credits > 900 {
                let bare = |u: &&&Seen| self.entities.get(&u.id).is_some_and(|e| e.kit.is_none());
                let pick = army
                    .iter()
                    .filter(bare)
                    .find(|u| u.def["tags"].as_array().is_some_and(|t| t.iter().any(|v| v == "tank")))
                    .or_else(|| army.iter().filter(bare).find(|u| u.flag("paint") && u.def["tags"].as_array().is_some_and(|t| t.iter().any(|v| v == "veh"))));
                if let Some(u) = pick {
                    let kit = if u.flag("paint") { "scout" } else if u.id % 10 < 7 { "aps" } else { "fix" };
                    let _ = self.command(owner, Command::Kit { ids: vec![u.id], id: kit.into() });
                }
            }
            // Firebases older than 20 s become TOW, radar or C-RAM firebases.
            if self.players[owner].credits > 700 {
                let catalog = crate::data::GameCatalog::embedded();
                let role_of = |e: &Entity| e.catalog_id.as_deref().and_then(|id| catalog.building(id)).and_then(|d| d["role"].as_str());
                let mine: Vec<&Entity> = self.entities.values().filter(|e| e.owner == owner && e.kind == EntityKind::Building && e.construction.is_none()).collect();
                let fb = mine.iter().find(|b| {
                    b.catalog_id.as_deref().and_then(|id| catalog.building(id)).is_some_and(|d| d["ups"].is_array())
                        && self.tick.saturating_sub(b.still_since) > 20 * u64::from(TICKS_PER_SECOND)
                });
                if let Some(fb) = fb {
                    let n = |k: &str| mine.iter().filter(|b| role_of(b) == Some(k)).count();
                    let to = if n("fb_tow") <= n("fb_cram") { "fb_tow" } else if n("fb_radar") < 1 { "fb_radar" } else { "fb_cram" };
                    let id = fb.id;
                    let _ = self.command(owner, Command::Firebase { building: id, to: to.into() });
                }
            }
            let lead: Vec<&Seen> = army
                .iter()
                .copied()
                .filter(|e| a.stance.get(&e.id) == Some(&Stance::Attack))
                .collect();
            let group = if lead.len() >= 3 { lead } else { army.clone() };
            if !support.is_empty() && !group.is_empty() {
                let n = group.len() as f64;
                let cx = group.iter().map(|e| e.x).sum::<f64>() / n;
                let cz = group.iter().map(|e| e.z).sum::<f64>() / n;
                let ids: Vec<EntityId> = support
                    .iter()
                    .filter(|e| dist(e.x, e.z, cx, cz) > 9.0)
                    .map(|e| e.id)
                    .collect();
                if !ids.is_empty() {
                    let _ = self.command(
                        owner,
                        Command::Move {
                            ids,
                            x: milli(cx - fdir.0 * 5.0),
                            z: milli(cz - fdir.1 * 5.0),
                        },
                    );
                }
            }
        }

        // Defence: the nearest enemy unit inside the base draws the home army.
        let intruder = self
            .entities
            .values()
            .filter(|e| enemies.contains(&e.owner) && e.kind == EntityKind::Unit)
            .map(|e| (f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0))
            .filter(|&(x, z)| dist(x, z, base.0, base.1) < 40.0)
            .min_by(|p, q| {
                dist(p.0, p.1, base.0, base.1).total_cmp(&dist(q.0, q.1, base.0, base.1))
            });
        if let Some((ix, iz)) = intruder {
            let ids: Vec<EntityId> = army
                .iter()
                .filter(|e| {
                    a.stance.get(&e.id) != Some(&Stance::Attack)
                        && !e.targeting()
                        && (e.idle()
                            || (matches!(e.order, Order::Move { .. })
                                && a.stance.get(&e.id) != Some(&Stance::Capture)))
                        && dist(e.x, e.z, ix, iz) > 10.0
                })
                .map(|e| e.id)
                .collect();
            if !ids.is_empty() {
                let _ = self.command(
                    owner,
                    Command::AttackMove {
                        ids,
                        x: milli(ix),
                        z: milli(iz),
                    },
                );
            }
        }

        // Attack waves.
        let defenders: Vec<&Seen> = army
            .iter()
            .copied()
            .filter(|e| !a.stance.contains_key(&e.id))
            .collect();
        let mut attackers: Vec<&Seen> = army
            .iter()
            .copied()
            .filter(|e| a.stance.get(&e.id) == Some(&Stance::Attack))
            .collect();
        let foe_army = self
            .entities
            .values()
            .filter(|e| e.owner == foe && e.kind == EntityKind::Unit && e.spec.damage > 0)
            .count();
        let defence_value: f64 = defenders.iter().map(|e| e.cost()).sum();
        let tech_value: f64 = defenders
            .iter()
            .filter(|e| e.def.get("req").is_some())
            .map(|e| e.cost())
            .sum();
        let ready = defence_value + tech_value * 0.6 >= a.wave_value || army.len() + 1 >= cap;
        if t > d.first
            && ((defenders.len() >= a.wave as usize && ready && t - a.last_wave > d.gap)
                || (foe_army < 4 && defenders.len() >= 5))
        {
            a.last_wave = t;
            a.wave = (a.wave + 2).min(cap as u32);
            a.wave_value = (a.wave_value + 1500.0 * f64::from(d.wave) / 12.0).min(16000.0);
            for e in &defenders {
                if e.hp * 10 > e.max_hp * 6 || e.cost() < 400.0 {
                    a.stance.insert(e.id, Stance::Attack);
                    attackers.push(e);
                }
            }
            a.launch_value = attackers.iter().map(|e| e.cost()).sum();
            if enemies.len() > 1 && self.bot_random() < 0.35 {
                let i = (self.bot_random() * enemies.len() as f64) as usize;
                a.foe = Some(enemies[i.min(enemies.len() - 1)]);
            }
        }
        if !attackers.is_empty() && self.tick % 60 < 15 {
            // A beaten wave falls back to regroup, and badly hurt expensive
            // units leave the fight.
            let value: f64 = attackers
                .iter()
                .map(|e| e.cost() * f64::from(e.hp) / f64::from(e.max_hp.max(1)))
                .sum();
            let home = (base.0 + fdir.0 * 10.0, base.1 + fdir.1 * 10.0);
            let beaten = value < a.launch_value * 0.35;
            let back: Vec<EntityId> = attackers
                .iter()
                .filter(|e| beaten || (e.cost() >= 500.0 && e.hp * 10 < e.max_hp * 3))
                .map(|e| e.id)
                .collect();
            if !back.is_empty() {
                for id in &back {
                    a.stance.insert(*id, Stance::Fall);
                }
                let _ = self.command(
                    owner,
                    Command::Move {
                        ids: back.clone(),
                        x: milli(home.0),
                        z: milli(home.1),
                    },
                );
                if beaten {
                    a.last_wave = t;
                }
                attackers.retain(|e| !back.contains(&e.id));
            }
            for e in &army {
                if a.stance.get(&e.id) == Some(&Stance::Fall) && e.hp * 100 > e.max_hp * 85 {
                    a.stance.remove(&e.id);
                }
            }
        }
        if !attackers.is_empty() && self.tick % 60 < 15 {
            let n = attackers.len() as f64;
            let cx = attackers.iter().map(|e| e.x).sum::<f64>() / n;
            let cz = attackers.iter().map(|e| e.z).sum::<f64>() / n;
            let nearest = |only: Option<usize>| {
                self.entities
                    .values()
                    .filter(|e| {
                        e.kind == EntityKind::Building
                            && enemies.contains(&e.owner)
                            && only.is_none_or(|q| e.owner == q)
                    })
                    .min_by(|p, q| {
                        let dp = dist(f64::from(p.x) / 1000.0, f64::from(p.z) / 1000.0, cx, cz);
                        let dq = dist(f64::from(q.x) / 1000.0, f64::from(q.z) / 1000.0, cx, cz);
                        dp.total_cmp(&dq)
                    })
                    .map(|e| (e.x, e.z))
            };
            if let Some((tx, tz)) = nearest(a.foe).or_else(|| nearest(None)) {
                let lagging: Vec<EntityId> = attackers
                    .iter()
                    .filter(|e| e.idle())
                    .map(|e| e.id)
                    .collect();
                if !lagging.is_empty() {
                    let _ = self.command(
                        owner,
                        Command::AttackMove {
                            ids: lagging,
                            x: tx,
                            z: tz,
                        },
                    );
                }
            }
        }
        if self.tick % 90 < 15 {
            let far: Vec<EntityId> = defenders
                .iter()
                .filter(|e| e.idle() && dist(e.x, e.z, gather.0, gather.1) > 30.0)
                .map(|e| e.id)
                .collect();
            if !far.is_empty() {
                let _ = self.command(
                    owner,
                    Command::AttackMove {
                        ids: far,
                        x: milli(gather.0),
                        z: milli(gather.1),
                    },
                );
            }
        }

        if d.powers {
            self.bot_generals(owner, a, &army, &attackers, intruder, base, gather, fdir, foe, &enemies, t, d.first);
        }

        // Ships: naval yard, fleet and sorties (naval.rs).
        self.bot_navy(owner, level, a, base, foe_home, t);

        // Derricks: send capture infantry to the nearest one not yet ours.
        if t > a.capture_at {
            a.capture_at = t + 15.0;
            let capturers: Vec<&Seen> = army.iter().copied().filter(|e| e.flag("capt")).collect();
            let busy: Vec<u32> = capturers
                .iter()
                .filter_map(|e| match e.order {
                    Order::Capture { objective } => Some(objective),
                    _ => None,
                })
                .collect();
            let best = self
                .objectives
                .iter()
                .filter(|o| o.kind == ObjectiveKind::Derrick)
                .filter(|o| o.owner.is_none_or(|p| self.players[p].team != team))
                .filter(|o| !busy.contains(&o.id))
                .min_by(|p, q| {
                    let dp = dist(
                        f64::from(p.x) / 1000.0,
                        f64::from(p.z) / 1000.0,
                        base.0,
                        base.1,
                    );
                    let dq = dist(
                        f64::from(q.x) / 1000.0,
                        f64::from(q.z) / 1000.0,
                        base.0,
                        base.1,
                    );
                    dp.total_cmp(&dq)
                })
                .map(|o| (o.id, f64::from(o.x) / 1000.0, f64::from(o.z) / 1000.0));
            if let Some((objective, ox, oz)) = best {
                let unit = capturers
                    .iter()
                    .filter(|e| a.stance.get(&e.id) != Some(&Stance::Capture) || e.idle())
                    .min_by(|p, q| dist(p.x, p.z, ox, oz).total_cmp(&dist(q.x, q.z, ox, oz)));
                if let Some(unit) = unit {
                    if busy.len() < 2 {
                        a.stance.insert(unit.id, Stance::Capture);
                        let _ = self.command(
                            owner,
                            Command::Capture {
                                ids: vec![unit.id],
                                objective,
                            },
                        );
                    }
                }
            }
        }
        Ok(())
    }
}

/// Powers that hurt whatever is around the target (JS `DMGPOW`).
const DAMAGE_POWERS: &[&str] = &[
    "strike", "carpet", "dronestrike", "barrage", "firestorm", "scudstrike", "tomahawk",
    "dongfeng", "mortars", "heist", "mop", "hgv", "shahedwave",
];

impl Game {
    /// Upgrades, power research and power use, after the matching parts of
    /// `aiStep` in `src/ai.js`.
    #[allow(clippy::too_many_arguments)]
    fn bot_generals(
        &mut self,
        owner: usize,
        a: &mut BotMemory,
        army: &[&Seen],
        attackers: &[&Seen],
        alert: Option<(f64, f64)>,
        base: (f64, f64),
        gather: (f64, f64),
        fdir: (f64, f64),
        foe: usize,
        enemies: &[usize],
        t: f64,
        first: f64,
    ) {
        let catalog = crate::data::GameCatalog::embedded();
        let team = self.players[owner].team;
        let free_building = |g: &Game, role: &str| {
            g.entities
                .values()
                .find(|b| {
                    b.owner == owner
                        && b.kind == EntityKind::Building
                        && b.construction.is_none()
                        && b.research.is_none()
                        && abilities::unit_def(b).is_some_and(|d| d["role"] == role)
                })
                .map(|b| b.id)
        };
        if t > a.research_at {
            a.research_at = t + 6.0;
            // Buy power marks once rich enough.
            let mark = self.players[owner].powers.iter().find_map(|s| {
                let (_, cost) = self.mark_offer(owner, &s.id)?;
                (self.players[owner].credits > cost + 3000).then(|| s.id.clone())
            });
            if let Some(power_id) = mark {
                let _ = self.command(owner, Command::MarkPower { power_id });
            }
            if army.len() >= 10 {
                let faction = self.players[owner].faction.key();
                let options: Vec<(String, EntityId)> = catalog.raw()["upgrades"][faction]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|u| {
                        let id = u["id"].as_str()?;
                        let cost = u["cost"].as_f64()? as i32;
                        if self.players[owner].upgrades.contains(id)
                            || self.researching(owner, id)
                            || self.players[owner].credits <= cost + 1800
                            || self.upgrade_blocker(owner, u).is_some()
                        {
                            return None;
                        }
                        Some((id.to_owned(), free_building(self, u["bld"].as_str()?)?))
                    })
                    .collect();
                // Per-unit upgrades for the unit type the bot fields most of.
                let mut fielded: BTreeMap<&str, usize> = BTreeMap::new();
                // Armed units only: haulers, builders and medics wait.
                for e in self.entities.values() {
                    if e.owner == owner && e.kind == EntityKind::Unit && e.spec.damage > 0 {
                        if let Some(id) = e.catalog_id.as_deref() {
                            *fielded.entry(id).or_default() += 1;
                        }
                    }
                }
                let unit_turn = t > a.unit_upgrade_at;
                let unit_pick = catalog
                    .unit_upgrades(faction)
                    .iter()
                    .filter_map(|u| {
                        let id = u["id"].as_str()?;
                        let cost = u["cost"].as_f64()? as i32;
                        let n = fielded.get(u["unit"].as_str()?).copied().unwrap_or(0);
                        let tier = u["tier"].as_u64().unwrap_or(1) as usize;
                        if !unit_turn
                            || n < 2 + 2 * tier
                            || self.players[owner].upgrades.contains(id)
                            || self.researching(owner, id)
                            || self.players[owner].credits <= cost + 2000
                            || self.upgrade_blocker(owner, u).is_some()
                        {
                            return None;
                        }
                        Some((n, id.to_owned(), free_building(self, u["bld"].as_str()?)?))
                    })
                    .max_by_key(|o| o.0);
                if let Some((_, id, building)) = unit_pick.filter(|_| options.is_empty() || self.bot_random() < 0.5) {
                    if self.command(owner, Command::Upgrade { building, upgrade_id: id }).is_ok() {
                        // One unit upgrade every 75 s at most.
                        a.unit_upgrade_at = t + 75.0;
                    }
                } else if !options.is_empty() {
                    let i = (self.bot_random() * options.len() as f64) as usize;
                    let (id, building) = options[i.min(options.len() - 1)].clone();
                    let _ = self.command(owner, Command::Upgrade { building, upgrade_id: id });
                }
            }
            let mut best: Option<(String, EntityId, i32)> = None;
            for s in self.players[owner].powers.clone() {
                let Some(p) = catalog.power(&s.id) else { continue };
                let Some(res) = p["res"].as_f64().map(|v| v as i32) else { continue };
                if self.players[owner].researched_powers.get(&s.id).copied().unwrap_or(false)
                    || s.tier > self.players[owner].rank
                    || self.researching(owner, &s.id)
                    || best.as_ref().is_some_and(|b| res >= b.2)
                {
                    continue;
                }
                if let Some(b) = p["bld"].as_str().and_then(|r| free_building(self, r)) {
                    best = Some((s.id.clone(), b, res));
                }
            }
            if let Some((power_id, building, res)) = best {
                let spare = if army.len() >= 8 { 300 } else { 900 };
                if self.players[owner].credits >= res + spare {
                    let _ = self.command(owner, Command::Research { building, power_id });
                }
            }
        }
        if t <= a.power_at {
            return;
        }
        a.power_at = t + 4.0 + self.bot_random() * 6.0;
        let foe_home = self.bot_home(foe).unwrap_or(base);
        let target = if attackers.is_empty() {
            None
        } else {
            let n = attackers.len() as f64;
            let cx = attackers.iter().map(|e| e.x).sum::<f64>() / n;
            let cz = attackers.iter().map(|e| e.z).sum::<f64>() / n;
            self.nearest_enemy_building(enemies, cx, cz)
        };
        for s in self.players[owner].powers.clone() {
            if s.left > 0 || self.power_locked(owner, &s) {
                continue;
            }
            let r = catalog.power(&s.id).and_then(|p| p["r"].as_f64()).unwrap_or(8.0);
            let mut at: Option<(f64, f64)> = None;
            let id = s.id.as_str();
            if id == "heist" {
                at = self
                    .entities
                    .values()
                    .filter(|b| b.owner == foe && b.kind == EntityKind::Building)
                    .filter(|b| abilities::unit_def(b).is_some_and(|d| d["role"] == "depot" || d["role"] == "hq"))
                    .find(|b| self.explored(team, b.x, b.z))
                    .map(|b| (f64::from(b.x) / 1000.0, f64::from(b.z) / 1000.0));
            } else if id == "terror" {
                let mut best = 0.0;
                for b in self.entities.values().filter(|b| self.can_turn(b, team)) {
                    let d = abilities::unit_def(b).expect("can_turn checks");
                    let v = d["cost"].as_f64().unwrap_or(0.0)
                        * if d["w"].is_object() { 1.3 } else { 1.0 }
                        * f64::from(b.hp)
                        / f64::from(b.spec.hp.max(1));
                    if v > best {
                        best = v;
                        at = Some((f64::from(b.x) / 1000.0, f64::from(b.z) / 1000.0));
                    }
                }
            } else if DAMAGE_POWERS.contains(&id) {
                let mut best = 800.0;
                let candidates: Vec<(f64, f64)> = self
                    .entities
                    .values()
                    .filter(|b| enemies.contains(&b.owner) && b.kind == EntityKind::Building)
                    .filter(|b| self.explored(team, b.x, b.z))
                    .map(|b| (f64::from(b.x) / 1000.0, f64::from(b.z) / 1000.0))
                    .collect();
                for (bx, bz) in candidates {
                    if self.bot_random() < 0.4 {
                        continue;
                    }
                    let v: f64 = self
                        .entities
                        .values()
                        .filter(|e| self.players[e.owner].team != team && e.inside.is_none())
                        .filter(|e| dist(f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0, bx, bz) < r)
                        .map(|e| {
                            let d = abilities::unit_def(e);
                            let cost = d.and_then(|d| d["cost"].as_f64()).unwrap_or(0.0);
                            let armed = d.is_some_and(|d| d["w"].is_object());
                            cost * if armed && e.kind == EntityKind::Building { 1.6 } else { 1.0 }
                        })
                        .sum();
                    if v > best {
                        best = v;
                        at = Some((bx, bz));
                    }
                }
            } else if id == "recon" {
                at = Some(foe_home);
            } else if id == "repair" {
                for e in army {
                    if e.hp * 10 > e.max_hp * 6 {
                        continue;
                    }
                    let n = army
                        .iter()
                        .filter(|u| dist(u.x, u.z, e.x, e.z) < r && u.hp * 100 < u.max_hp * 65)
                        .count();
                    if n >= 4 {
                        at = Some((e.x, e.z));
                        break;
                    }
                }
            } else if id == "airdrop" {
                at = alert.or(target.map(|_| gather));
            } else if id == "blackout" || id == "ewjam" {
                at = alert.filter(|_| id == "ewjam").or(target.filter(|_| attackers.len() > 3));
            } else if id == "airlift" || id == "scraprun" {
                at = Some(base);
            } else if id == "decoys" {
                at = Some((gather.0 + fdir.0 * 14.0, gather.1 + fdir.1 * 14.0));
            } else if id == "ambush" {
                if t > first {
                    let depot = self
                        .entities
                        .values()
                        .filter(|b| b.owner == foe && b.kind == EntityKind::Building)
                        .find(|b| abilities::unit_def(b).is_some_and(|d| d["role"] == "depot"))
                        .map(|b| (f64::from(b.x) / 1000.0, f64::from(b.z) / 1000.0))
                        .unwrap_or(foe_home);
                    let jx = (self.bot_random() - 0.5) * 16.0;
                    let jz = 12.0 + self.bot_random() * 8.0;
                    at = Some((depot.0 + jx, depot.1 + jz));
                }
            } else if t > first {
                at = target.or_else(|| self.nearest_enemy_building(&[foe], base.0, base.1));
            }
            let Some((x, z)) = at else { continue };
            let before = self.entities.keys().max().copied().unwrap_or(0);
            let used = self
                .command(
                    owner,
                    Command::ActivatePower {
                        power_id: s.id.clone(),
                        x: milli(x),
                        z: milli(z),
                    },
                )
                .is_ok();
            if used {
                if id != "airdrop" {
                    for e in self.entities.values().filter(|e| {
                        e.id > before && e.owner == owner && e.kind == EntityKind::Unit && e.spec.damage > 0
                    }) {
                        a.stance.insert(e.id, Stance::Attack);
                    }
                }
                break;
            }
        }
    }

    /// The enemy building nearest to (x, z), in map units.
    fn nearest_enemy_building(&self, enemies: &[usize], x: f64, z: f64) -> Option<(f64, f64)> {
        self.entities
            .values()
            .filter(|e| e.kind == EntityKind::Building && enemies.contains(&e.owner))
            .map(|e| (f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0))
            .min_by(|p, q| dist(p.0, p.1, x, z).total_cmp(&dist(q.0, q.1, x, z)))
    }
}
