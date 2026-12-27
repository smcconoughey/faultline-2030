//! Veterancy, rally points, selling buildings and supply drops.
//!
//! Ported from `src/sim.js`: `RANKS`/`promote`, the kill credit in `kill()`,
//! the `rally` and `sell` commands, and `dropCrate`/`openCrate`/`updCrates`.

use super::abilities::unit_def;
use super::ai::DIRS;
use super::{
    Entity, EntityId, EntityKind, Game, GameError, GameEvent, Reveal, Rng, TICKS_PER_SECOND,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Ranks: name, experience needed (thousandths of a kill-equivalent), damage
/// and health multipliers in thousandths. `RANKS` in `src/data.js`.
pub const RANKS: [(&str, u32, i64, i64); 4] = [
    ("", 0, 1000, 1000),
    ("Veteran", 1000, 1150, 1100),
    ("Elite", 3000, 1300, 1200),
    ("Heroic", 6000, 1500, 1350),
];

/// Damage multiplier (thousandths) for a unit's rank.
pub fn rank_damage(e: &Entity) -> i64 {
    RANKS[usize::from(e.vet.min(3))].2
}

const CRATE_FIRST: u64 = 75;
const CRATE_EVERY: u64 = 55;
const CRATE_MAX: usize = 2;
const CRATE_FALL: u64 = 4;
const CRATE_LIFE: u64 = 150;
const CRATE_CASH: i32 = 800;
/// Extra reach (milli-units) past a unit's own radius for claiming a crate:
/// driving over it or stopping beside it both count.
const CRATE_REACH: f64 = 4.5;
/// Idle ground units this close (metres) to a landed crate go and get it.
const CRATE_SEEK: i64 = 28_000;
/// Overdrive crate: seconds of faster reloads.
const OVERDRIVE_SECS: u64 = 45;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrateKind {
    Cash,
    Vet,
    Repair,
    Intel,
    /// A fire team of the opener's basic infantry jumps out.
    Reinforce,
    /// Units around it reload a third faster for 45 s.
    Overdrive,
    /// Deploys a bonus building (see rust/data/bonus.json) for the opener.
    Cache,
    Hospital,
    Radar,
    Armory,
    Uplink,
}

impl CrateKind {
    /// The bonus building an Outpost crate deploys.
    pub fn building(self) -> Option<&'static str> {
        Some(match self {
            CrateKind::Cache => "bonus_cache",
            CrateKind::Hospital => "bonus_hospital",
            CrateKind::Radar => "bonus_radar",
            CrateKind::Armory => "bonus_armory",
            CrateKind::Uplink => "bonus_uplink",
            _ => return None,
        })
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Crate {
    pub id: u32,
    pub x: i32,
    pub z: i32,
    pub kind: CrateKind,
    /// Tick it touches down (it can't be opened before).
    pub land: u64,
    /// Tick it disappears if nobody opens it.
    pub until: u64,
}

/// Supply drop state. Crates use their own random stream and ids so they
/// never shift the rest of the match.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Drops {
    pub on: bool,
    pub crates: Vec<Crate>,
    pub next_at: u64,
    pub next_id: u32,
    rng: Rng,
}
impl Default for Drops {
    fn default() -> Self {
        Self {
            on: false,
            crates: Vec::new(),
            next_at: CRATE_FIRST * u64::from(TICKS_PER_SECOND),
            next_id: 1,
            rng: Rng::new(29),
        }
    }
}

impl Game {
    /// Turn supply drops on or off (before the first tick).
    pub fn set_drops(&mut self, on: bool, seed: u32) {
        self.drops = Drops {
            on,
            rng: Rng::new(seed.max(1).wrapping_mul(613).wrapping_add(29)),
            ..Drops::default()
        };
    }

    /// Raise a unit to `to`, scaling its health. `promote()` in sim.js.
    pub(crate) fn promote(&mut self, id: EntityId, to: u8) {
        let Some(e) = self.entities.get_mut(&id) else {
            return;
        };
        let (o, n) = (
            RANKS[usize::from(e.vet.min(3))].3,
            RANKS[usize::from(to.min(3))].3,
        );
        e.vet = to.min(3);
        let max = (i64::from(e.spec.hp) * n + o / 2) / o;
        e.spec.hp = max as i32;
        e.hp = (i64::from(e.hp) + max * 3 / 10).min(max) as i32;
        self.events.push(GameEvent::Promoted {
            id,
            owner: e.owner,
            vet: e.vet,
            catalog_id: e.catalog_id.clone(),
            kills: e.kills,
            at: (e.x, e.z),
        });
    }

    /// Credit a kill to the unit that fired the last shot.
    pub(crate) fn credit_kill(&mut self, shooter: EntityId, victim: &Entity) {
        // Faction `mods.xp`: how fast combat experience turns into rank.
        let xp_mult = self
            .entities
            .get(&shooter)
            .and_then(|e| Some((self.players.get(e.owner)?.faction, unit_def(e)?)))
            .map_or(1.0, |(f, d)| super::powers::faction_mod(f, "xp", d, None));
        let Some(src) = self.entities.get_mut(&shooter) else {
            return;
        };
        if src.kind != EntityKind::Unit {
            return;
        }
        let cost = |e: &Entity| unit_def(e).and_then(|d| d["cost"].as_f64()).unwrap_or(0.0);
        let gain = (cost(victim) / cost(src).max(300.0)).max(0.25) * xp_mult;
        src.kills += 1;
        src.xp = src.xp.saturating_add((gain * 1000.0).round() as u32);
        let mut to = src.vet;
        while to < 3 && src.xp >= RANKS[usize::from(to) + 1].1 {
            to += 1;
        }
        let from = src.vet;
        for r in from + 1..=to {
            self.promote(shooter, r);
        }
    }

    /// Set where a building's new units gather.
    pub(crate) fn set_rally(
        &mut self,
        owner: usize,
        building: EntityId,
        x: i32,
        z: i32,
    ) -> Result<(), GameError> {
        if !self.in_bounds(x, z) {
            return Err(GameError::InvalidCommand);
        }
        let b = self
            .entities
            .get_mut(&building)
            .ok_or(GameError::EntityNotFound)?;
        if b.owner != owner || b.kind != EntityKind::Building {
            return Err(GameError::Unauthorized);
        }
        b.rally = Some((x, z));
        Ok(())
    }

    /// Sell a building for half its price, scaled by its health. Derricks
    /// can't be sold.
    pub(crate) fn sell(&mut self, owner: usize, building: EntityId) -> Result<(), GameError> {
        let b = self
            .entities
            .get(&building)
            .ok_or(GameError::EntityNotFound)?;
        if b.owner != owner || b.kind != EntityKind::Building {
            return Err(GameError::Unauthorized);
        }
        let def = unit_def(b);
        if def.is_some_and(|d| matches!(d["role"].as_str(), Some("derrick" | "civ"))) {
            return Err(GameError::InvalidCommand);
        }
        let cost = def
            .and_then(|d| d["cost"].as_f64())
            .unwrap_or(f64::from(b.spec.cost));
        let back =
            (cost * 0.5 * f64::from(b.hp.max(0)) / f64::from(b.spec.hp.max(1))).round() as i32;
        let refund: i32 = b.production.iter().map(|p| p.cost_paid).sum();
        let b = self.entities.remove(&building).expect("checked");
        self.players[owner].credits = self.players[owner].credits.saturating_add(back + refund);
        self.return_material(owner, &b.production);
        self.events.push(GameEvent::Sold {
            id: building,
            owner,
            credits: back,
            catalog_id: b.catalog_id.clone(),
            at: (b.x, b.z),
        });
        self.events.push(GameEvent::EntityDestroyed {
            id: building,
            owner,
            building: true,
            catalog_id: b.catalog_id.clone(),
            by: None,
            at: (b.x, b.z),
        });
        // Anyone inside walks out, and the tunnel network empties with its last tunnel.
        let last_tunnel = super::garrison::key(&b) == super::garrison::TUNNEL_NETWORK
            && !self.entities.values().any(|t| {
                t.owner == owner && t.construction.is_none() && super::garrison::key(t) == super::garrison::TUNNEL_NETWORK
            });
        let out: Vec<EntityId> = self
            .entities
            .values()
            .filter(|e| {
                e.inside == Some(building)
                    || (last_tunnel && e.owner == owner && e.inside == Some(super::garrison::TUNNEL_NETWORK))
            })
            .map(|e| e.id)
            .collect();
        let r = def.and_then(|d| d["size"].as_f64()).unwrap_or(3.0) as i32 * 1000;
        self.turn_out(out, b.x, b.z, r);
        Ok(())
    }

    fn crate_rnd(&mut self) -> f64 {
        f64::from(self.drops.rng.next_u32()) / 4_294_967_296.0
    }

    fn drop_crate(&mut self) {
        let live: Vec<usize> = (0..self.players.len())
            .filter(|&p| !self.players[p].defeated)
            .collect();
        if live.is_empty() {
            return;
        }
        let half = self.half_extent_milli as f64 / 1000.0;
        let start = |g: &Game, p: usize| {
            g.starts
                .get(p)
                .copied()
                .map(|(x, z)| (f64::from(x) / 1000.0, f64::from(z) / 1000.0))
        };
        for _ in 0..16 {
            let a = live[(self.crate_rnd() * live.len() as f64) as usize];
            let b = if live.len() > 1 {
                Some(live[(self.crate_rnd() * live.len() as f64) as usize])
            } else {
                None
            };
            let (x, z);
            match (b, start(self, a), b.and_then(|b| start(self, b))) {
                (Some(b), Some((ax, az)), Some((bx, bz)))
                    if b != a && self.players[b].team != self.players[a].team =>
                {
                    let u = 0.3 + self.crate_rnd() * 0.4;
                    let (dx, dz) = DIRS[(self.crate_rnd() * 32.0) as usize % 32];
                    let s =
                        crate::sim::exact_hypot(bx - ax, bz - az) * 0.18 * self.crate_rnd();
                    x = ax + (bx - ax) * u + dx * s;
                    z = az + (bz - az) * u + dz * s;
                }
                _ => {
                    let (dx, dz) = DIRS[(self.crate_rnd() * 32.0) as usize % 32];
                    let r = half * (0.15 + self.crate_rnd() * 0.55);
                    x = dx * r;
                    z = dz * r;
                }
            }
            if x.abs() > half - 12.0 || z.abs() > half - 12.0 {
                continue;
            }
            let (xm, zm) = ((x * 1000.0).round() as i32, (z * 1000.0).round() as i32);
            if let Some(t) = &self.terrain {
                let (cx, cz) = t.world_cell(xm, zm);
                if !t.buildable_cell(cx, cz) || t.walls.iter().any(|w| w.contains(xm, zm, 1000)) {
                    continue;
                }
            }
            let near = |ox: i32, oz: i32, r: f64| {
                let (dx, dz) = (f64::from(ox - xm) / 1000.0, f64::from(oz - zm) / 1000.0);
                dx * dx + dz * dz < r * r
            };
            if self
                .entities
                .values()
                .any(|e| e.kind == EntityKind::Building && near(e.x, e.z, 28.0))
                || self.drops.crates.iter().any(|c| near(c.x, c.z, 30.0))
            {
                continue;
            }
            let r = self.crate_rnd();
            let kind = if r < 0.22 {
                CrateKind::Cash
            } else if r < 0.36 {
                CrateKind::Vet
            } else if r < 0.48 {
                CrateKind::Repair
            } else if r < 0.56 {
                CrateKind::Intel
            } else if r < 0.68 {
                CrateKind::Reinforce
            } else if r < 0.78 {
                CrateKind::Overdrive
            } else {
                // Outpost: one of the bonus buildings.
                [
                    CrateKind::Cache,
                    CrateKind::Hospital,
                    CrateKind::Radar,
                    CrateKind::Armory,
                    CrateKind::Uplink,
                ][((r - 0.78) / 0.22 * 5.0) as usize % 5]
            };
            let t = self.tick;
            let s = u64::from(TICKS_PER_SECOND);
            let c = Crate {
                id: self.drops.next_id,
                x: xm,
                z: zm,
                kind,
                land: t + CRATE_FALL * s,
                until: t + (CRATE_FALL + CRATE_LIFE) * s,
            };
            self.drops.next_id += 1;
            self.events.push(GameEvent::CrateDropped {
                id: c.id,
                x: xm,
                z: zm,
            });
            self.drops.crates.push(c);
            return;
        }
    }

    fn open_crate(&mut self, c: Crate, by: EntityId) {
        let Some(e) = self.entities.get(&by) else {
            return;
        };
        let (owner, team) = (e.owner, self.players[e.owner].team);
        let mut amount = 0;
        let mut n = 0u32;
        let within = |e: &Entity, r: i64| {
            let (dx, dz) = (i64::from(e.x - c.x), i64::from(e.z - c.z));
            dx * dx + dz * dz < r * r
        };
        match c.kind {
            CrateKind::Cash => {
                amount = CRATE_CASH;
                self.players[owner].credits = self.players[owner].credits.saturating_add(amount);
                self.events.push(GameEvent::Cash { owner, at: (c.x, c.z), amount });
            }
            CrateKind::Vet => {
                let ids: Vec<EntityId> = self
                    .entities
                    .values()
                    .filter(|u| {
                        u.kind == EntityKind::Unit
                            && u.owner == owner
                            && u.inside.is_none()
                            && u.vet < 3
                            && unit_def(u).is_none_or(|d| d["role"].is_null())
                            && within(u, 12_000)
                    })
                    .map(|u| u.id)
                    .collect();
                for id in ids {
                    let v = self.entities[&id].vet + 1;
                    self.promote(id, v);
                    let u = self.entities.get_mut(&id).expect("live");
                    u.xp = u.xp.max(RANKS[usize::from(v)].1);
                    n += 1;
                }
            }
            CrateKind::Repair => {
                for u in self.entities.values_mut() {
                    if u.kind == EntityKind::Unit
                        && u.owner == owner
                        && u.inside.is_none()
                        && u.hp < u.spec.hp
                        && within(u, 16_000)
                    {
                        u.hp = u.spec.hp;
                        n += 1;
                    }
                }
            }
            CrateKind::Intel => {
                let until = self.tick + 10 * u64::from(TICKS_PER_SECOND);
                let hqs: Vec<(i32, i32)> = self
                    .entities
                    .values()
                    .filter(|b| {
                        b.kind == EntityKind::Building
                            && self.players[b.owner].team != team
                            && !self.players[b.owner].defeated
                            && unit_def(b).is_some_and(|d| d["role"].as_str() == Some("hq"))
                    })
                    .map(|b| (b.x, b.z))
                    .collect();
                for (x, z) in hqs {
                    self.reveals.push(Reveal {
                        team,
                        x,
                        z,
                        r: 34_000,
                        until,
                    });
                    n += 1;
                }
            }
            CrateKind::Reinforce => {
                n = self.crate_reinforce(owner, c.x, c.z);
                if n == 0 {
                    amount = CRATE_CASH;
                    self.players[owner].credits =
                        self.players[owner].credits.saturating_add(amount);
                }
            }
            CrateKind::Overdrive => {
                let until = self.tick + OVERDRIVE_SECS * u64::from(TICKS_PER_SECOND);
                for u in self.entities.values_mut() {
                    if u.kind == EntityKind::Unit
                        && u.owner == owner
                        && u.inside.is_none()
                        && within(u, 16_000)
                    {
                        u.tac.rush_until = u.tac.rush_until.max(until);
                        n += 1;
                    }
                }
            }
            CrateKind::Cache
            | CrateKind::Hospital
            | CrateKind::Radar
            | CrateKind::Armory
            | CrateKind::Uplink => {
                let bid = c.kind.building().expect("outpost kind");
                match self.deploy_bonus(owner, bid, c.x, c.z) {
                    Some(_) => n = 1,
                    None => {
                        // Nowhere to stand it up: the cash instead.
                        amount = CRATE_CASH;
                        self.players[owner].credits =
                            self.players[owner].credits.saturating_add(amount);
                    }
                }
            }
        }
        self.players[owner].xp += 150_000;
        self.events.push(GameEvent::CrateOpened {
            id: c.id,
            owner,
            kind: c.kind,
            x: c.x,
            z: c.z,
            amount,
            n,
        });
    }

    /// Every 5 ticks: drop new crates and let units claim landed ones.
    pub(crate) fn update_crates(&mut self) {
        if !self.drops.on || self.tick % 5 != 0 {
            return;
        }
        let s = u64::from(TICKS_PER_SECOND);
        if self.tick >= self.drops.next_at {
            self.drops.next_at = self.tick + CRATE_EVERY * s;
            if self.drops.crates.len() < CRATE_MAX {
                self.drop_crate();
            }
        }
        let crates = std::mem::take(&mut self.drops.crates);
        let mut keep = Vec::new();
        for c in crates {
            if self.tick < c.land {
                keep.push(c);
                continue;
            }
            let best = self
                .entities
                .values()
                .filter(|u| {
                    u.kind == EntityKind::Unit
                        && u.inside.is_none()
                        && !fixed_wing(u)
                        && !super::naval::is_naval(u)
                        && unit_def(u).is_none_or(|d| d["auto"].is_null() || d["auto"] == false)
                        && {
                            let r = unit_def(u).and_then(|d| d["r"].as_f64()).unwrap_or(1.0)
                                + CRATE_REACH;
                            let (dx, dz) =
                                (f64::from(u.x - c.x) / 1000.0, f64::from(u.z - c.z) / 1000.0);
                            dx * dx + dz * dz < r * r
                        }
                })
                .map(|u| u.id)
                .min();
            match best {
                Some(id) => self.open_crate(c, id),
                None if c.until > self.tick => keep.push(c),
                None => {}
            }
        }
        self.drops.crates = keep;
        if self.tick % 15 == 0 {
            self.seek_crates();
        }
    }
}

fn fixed_wing(u: &Entity) -> bool {
    unit_def(u).is_some_and(|d| d["fw"] == true || d["fw"].as_f64().is_some_and(|v| v > 0.0))
}

impl Game {
    /// Landed crates pull in idle ground units: for each crate, every
    /// player's nearest idle unit within [`CRATE_SEEK`] walks over to it.
    fn seek_crates(&mut self) {
        let crates: Vec<(i32, i32)> = self
            .drops
            .crates
            .iter()
            .filter(|c| self.tick >= c.land)
            .map(|c| (c.x, c.z))
            .collect();
        for (cx, cz) in crates {
            let mut best: BTreeMap<usize, (i64, EntityId)> = BTreeMap::new();
            for u in self.entities.values() {
                if u.kind != EntityKind::Unit
                    || u.order != super::Order::Idle
                    || u.tac.lock
                    || u.inside.is_some()
                    || super::airborne(u)
                    || super::naval::is_naval(u)
                    || u.mission.is_some()
                    || unit_def(u).is_some_and(|d| {
                        !(d["auto"].is_null() || d["auto"] == false) || d["role"] == "hauler"
                    })
                {
                    continue;
                }
                let d = super::distance_sq(u.x, u.z, cx, cz);
                if d > CRATE_SEEK * CRATE_SEEK {
                    continue;
                }
                let e = best.entry(u.owner).or_insert((d, u.id));
                if (d, u.id) < *e {
                    *e = (d, u.id);
                }
            }
            for (_, (_, id)) in best {
                if let Some(u) = self.entities.get_mut(&id) {
                    u.order = super::Order::Move { x: cx, z: cz };
                    u.path.clear();
                    u.path_index = 0;
                    u.path_target = None;
                    u.path_retry = 0;
                }
            }
        }
    }

    /// Reinforcement crate: three of the faction's first barracks unit.
    fn crate_reinforce(&mut self, owner: usize, x: i32, z: i32) -> u32 {
        let trains = &self.force(owner)["trains"];
        let Some(uid) = trains["barracks"][0].as_str().or_else(|| trains["factory"][0].as_str()).map(str::to_owned) else {
            return 0;
        };
        let mut n = 0;
        for (dx, dz) in [(-2500, 0), (2500, 0), (0, 2500)] {
            let Some(spec) = super::UnitSpec::from_catalog(&uid) else {
                return n;
            };
            let (ux, uz) = (x + dx, z + dz);
            if let Ok(id) =
                self.insert_entity(owner, EntityKind::Unit, ux, uz, spec, Some(uid.clone()), None)
            {
                self.birth_rank(id);
                n += 1;
            }
        }
        n
    }

    /// Generals who train units as veterans (`mods.vet` by tag) raise them at birth.
    pub(crate) fn birth_rank(&mut self, id: EntityId) {
        let Some(e) = self.entities.get(&id) else {
            return;
        };
        let Some(def) = unit_def(e) else {
            return;
        };
        let catalog = crate::data::GameCatalog::embedded();
        let p = &self.players[e.owner];
        // The general's `mods.vet` and the faction's own (UK: everyone).
        let vets = [
            catalog.general(&p.general).map(|g| &g["mods"]["vet"]),
            catalog.faction(p.faction.key()).map(|f| &f["mods"]["vet"]),
        ];
        let to = vets
            .into_iter()
            .flatten()
            .flat_map(|vet| {
                def["tags"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|t| t.as_str().and_then(|t| vet[t].as_u64()))
            })
            .max()
            .unwrap_or(0) as u8;
        // The opening (UK: everything Elite for five minutes).
        let to = to.max(self.opening_vet(e.owner, def));
        if to > 0 {
            let e = self.entities.get_mut(&id).expect("checked");
            let (o, n) = (RANKS[usize::from(e.vet)].3, RANKS[usize::from(to.min(3))].3);
            e.vet = to.min(3);
            e.spec.hp = ((i64::from(e.spec.hp) * n + o / 2) / o) as i32;
            e.hp = e.spec.hp;
        }
    }
}
