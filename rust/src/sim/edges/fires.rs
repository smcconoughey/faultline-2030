//! Lin's Time on Target, Volkova's Scorched Earth, Ri's guns in the mountain
//! and Han's Shell Game.

use super::abilities::unit_def;
use super::ai::DIRS;
use super::orders::Waypoint;
use super::*;

const TPS: u64 = TICKS_PER_SECOND as u64;
/// From the click to the first shell of a Time on Target, and how long the
/// others take after it.
const FLIGHT: u64 = 3 * TPS;
const TOGETHER: u32 = 14;
/// The guns are empty after this many ticks.
const SALVO: u64 = 34;
/// A gun dug in that has just fired can be made out for so long.
const FLASH: u64 = 4 * TPS;
/// A launcher that hasn't got to its new place by then stays where it is.
const DRIVE: u64 = 9 * TPS;

/// The pit of a gun that digs in.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pit {
    #[default]
    None,
    Digging,
    Dug,
    Leaving,
}

/// A Time on Target under way.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Strike {
    pub owner: usize,
    pub at: (i32, i32),
    pub r: i32,
    /// The first hit; the last comes `TOGETHER` ticks later.
    pub lands: u64,
    /// Gun, shells left, ticks between them, tick of the next.
    guns: Vec<(EntityId, u32, u64, u64)>,
}

/// A launcher on its way to a new place, and what it does there.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
struct Drive {
    to: (i32, i32),
    order: Order,
    until: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct State {
    #[serde(default)]
    pub tot: Vec<Strike>,
    /// Guns dug in that a team has found, and until when.
    #[serde(default)]
    spotted: Vec<(EntityId, u8, u64)>,
    #[serde(default)]
    drives: BTreeMap<EntityId, Drive>,
}

pub(in crate::sim) fn is_arty(e: &Entity) -> bool {
    unit_def(e).is_some_and(|d| d["tags"].as_array().is_some_and(|t| t.iter().any(|v| v == "arty")))
}

/// Stands in for a launcher that has driven off.
pub fn is_dummy(e: &Entity) -> bool {
    e.tac.edge.as_ref().is_some_and(|s| s.dummy)
}

/// In its pit, or on the way in or out: it doesn't drive.
pub(in crate::sim) fn planted(e: &Entity) -> bool {
    e.tac.edge.as_ref().is_some_and(|s| s.pit != Pit::None)
}

/// The same, asked when it is about to drive: next step it decides whether to dig itself out.
pub(in crate::sim) fn stays(e: &mut Entity) -> bool {
    let stays = planted(e);
    if stays {
        share(e).ready = 1;
    }
    stays
}

fn num(v: &serde_json::Value, k: &str) -> f64 {
    v[k].as_f64().unwrap_or(0.0)
}

fn ticks(v: &serde_json::Value, k: &str) -> u64 {
    (num(v, k) * TPS as f64) as u64
}

fn halt(e: &mut Entity, order: Order) {
    e.order = order;
    e.path.clear();
    e.path_target = None;
}

impl Game {
    pub(super) fn edges_fires(&mut self) {
        self.time_on_target_guns();
        if self.tick % (15 * TPS) == 7 {
            self.easy_bots_tot();
        }
        self.dug_guns();
        self.shell_game();
        if self.tick % 15 == 4 {
            self.bots_leave_fire();
        }
    }

    fn general_has(&self, id: &str) -> bool {
        (0..self.players.len()).any(|p| !self.players[p].defeated && self.edge_is(p, id).is_some())
    }

    /* ---------- Time on Target ---------- */

    /// The guns and launchers of `owner` that reach (x, z).
    pub fn tot_guns(&self, owner: usize, x: i32, z: i32) -> Vec<EntityId> {
        self.entities.values().filter(|e| e.owner == owner && self.gun_reaches(e, x, z)).map(|e| e.id).collect()
    }

    fn gun_reaches(&self, e: &Entity, x: i32, z: i32) -> bool {
        if !is_arty(e) || e.hp <= 0 || e.spec.damage <= 0 || e.inside.is_some() || e.emp_ticks > 0 || e.construction.is_some() {
            return false;
        }
        let reach = elevation::range_down_to(self.terrain.as_ref(), e, x, z, f64::from(e.spec.range_milli)) as i64;
        let d = distance_sq(e.x, e.z, x, z);
        d <= reach.pow(2) && d >= i64::from(e.spec.min_range_milli).pow(2)
    }

    pub(in crate::sim) fn time_on_target(&mut self, owner: usize, x: i32, z: i32, r: i32) -> Result<(), GameError> {
        let ids = self.tot_guns(owner, x, z);
        if ids.is_empty() {
            return Err(GameError::OutOfReach);
        }
        let each = crate::data::GameCatalog::embedded().power("tot").and_then(|p| p["shells"].as_u64()).unwrap_or(4) as u32;
        let guns = ids
            .into_iter()
            .map(|id| {
                let n = match u32::from(self.entities[&id].spec.burst) {
                    0 | 1 => each,
                    n => n,
                };
                (id, n, (SALVO / u64::from(n)).max(1), self.tick + 1 + u64::from(id % 6))
            })
            .collect();
        self.edges.fires.tot.push(Strike { owner, at: (x, z), r, lands: self.tick + FLIGHT, guns });
        Ok(())
    }

    fn time_on_target_guns(&mut self) {
        let tick = self.tick;
        let mut strikes = std::mem::take(&mut self.edges.fires.tot);
        for s in &mut strikes {
            let mut fired = Vec::new();
            for (id, left, gap, next) in &mut s.guns {
                if *left == 0 || tick < *next {
                    continue;
                }
                *next = tick + *gap;
                *left -= 1;
                if self.tot_shell(*id, s.owner, s.at, s.r, s.lands) {
                    fired.push(*id);
                } else {
                    *left = 0;
                }
            }
            self.counter_battery(&fired);
        }
        strikes.retain(|s| tick <= s.lands + u64::from(TOGETHER));
        self.edges.fires.tot = strikes;
    }

    fn tot_shell(&mut self, id: EntityId, owner: usize, at: (i32, i32), r: i32, lands: u64) -> bool {
        let tick = self.tick;
        let (r1, r2, r3) = (self.rng.next_u32(), self.rng.next_u32(), self.rng.next_u32());
        let Some(e) = self.entities.get_mut(&id).filter(|e| e.owner == owner && e.hp > 0 && e.inside.is_none() && e.emp_ticks == 0) else { return false };
        e.fired_at = Some(tick);
        let (from, spec) = ((e.x, e.z), e.spec);
        // Everything in the blast takes what the one aimed at would.
        let base = (i64::from(spec.damage) * field::rank_damage(e) * 2 / 1000) as i32;
        let nopd = unit_def(e).is_some_and(|d| json_truthy(&d["w"]["nopd"]));
        let (dx, dz) = DIRS[(r1 % 32) as usize];
        let off = (f64::from(r2 % 1_000_000) / 1_000_000.0).sqrt() * f64::from(r) * 0.85;
        let to = (at.0 + (dx * off) as i32, at.1 + (dz * off) as i32);
        let lands = lands + u64::from(r3 % (TOGETHER + 1));
        self.round_seq = self.round_seq.wrapping_add(1);
        let round = self.round_seq;
        let splash = spec.splash_milli.max(3000);
        self.rounds.push(rounds::Round {
            id: round,
            owner,
            team: self.players[owner].team,
            by: id,
            target: fireat::GROUND_TARGET,
            home: false,
            from,
            to,
            launched: tick,
            lands,
            damage: base,
            base,
            kind: spec.damage_kind,
            splash,
            nopd,
            scud: false,
            hits: 0,
            emp: 0,
            stun: 0,
            burn: (0, 0),
            fire: spec.fire,
        });
        self.events.push(GameEvent::Fired {
            by: id,
            target: fireat::GROUND_TARGET,
            kind: spec.damage_kind,
            splash_milli: splash,
            from,
            to,
            flight: (lands - tick) as u32,
            round,
        });
        true
    }

    /// An easy bot uses no powers, only this one, and seldom.
    fn easy_bots_tot(&mut self) {
        let t = self.tick as f64 / TPS as f64;
        for owner in 0..self.players.len() {
            let p = &self.players[owner];
            if p.bot != Some(0) || p.defeated || self.edge_is(owner, "tot").is_none() || threat::phase(0, t) < threat::Phase::Small {
                continue;
            }
            let power_id = "tot".to_owned();
            if p.researched_powers.get(&power_id) == Some(&true) {
                let foes: Vec<usize> = (0..self.players.len()).filter(|&o| self.players[o].team != p.team && !self.players[o].defeated).collect();
                if let Some((x, z)) = self.bot_tot(owner, &foes) {
                    let _ = self.command(owner, Command::ActivatePower { power_id, x: (x * 1000.0) as i32, z: (z * 1000.0) as i32 });
                }
            } else if p.credits >= 1500 {
                let factory = self.entities.values().find(|b| {
                    b.owner == owner && b.kind == EntityKind::Building && b.construction.is_none() && b.research.is_none() && unit_def(b).is_some_and(|d| d["role"] == "factory")
                });
                if let Some(building) = factory.map(|b| b.id) {
                    let _ = self.command(owner, Command::Research { building, power_id });
                }
            }
        }
    }

    /// Where a bot's guns do the most together: a crowd, or the defenses of a base.
    pub(in crate::sim) fn bot_tot(&self, owner: usize, enemies: &[usize]) -> Option<(f64, f64)> {
        let team = self.players[owner].team;
        let guns: Vec<&Entity> = self.entities.values().filter(|e| e.owner == owner && is_arty(e)).collect();
        if guns.len() < 2 {
            return None;
        }
        let r = crate::data::GameCatalog::embedded().power("tot").map_or(9.0, |p| num(p, "r")) * 1000.0;
        let foes: Vec<(i32, i32, f64)> = self
            .entities
            .values()
            .filter(|t| enemies.contains(&t.owner) && t.hp > 0 && t.inside.is_none() && !airborne(t) && !is_dummy(t))
            .filter(|t| if t.kind == EntityKind::Building { self.explored(team, t.x, t.z) && !self.hidden(team, t) } else { self.sees(team, t) })
            .filter_map(|t| {
                let k = match (t.kind == EntityKind::Building, t.spec.damage > 0) {
                    (true, true) => 1.6,
                    // What drives is gone when they land.
                    (false, _) if t.still_since + 1 >= self.tick => 0.4,
                    _ => 1.0,
                };
                Some((t.x, t.z, num(unit_def(t)?, "cost") * k))
            })
            .collect();
        let mut best: Option<(f64, i32, i32)> = None;
        for &(x, z, _) in &foes {
            let worth: f64 = foes.iter().filter(|f| (distance_sq(f.0, f.1, x, z) as f64) < r * r).map(|f| f.2).sum();
            if worth < 700.0 || best.is_some_and(|b| b.0 >= worth) {
                continue;
            }
            let shells: u32 = guns.iter().filter(|g| self.gun_reaches(g, x, z)).map(|g| u32::from(g.spec.burst).max(4)).sum();
            let v = worth * f64::from(shells.min(16)) / 16.0;
            if shells >= 8 && best.is_none_or(|b| v > b.0) {
                best = Some((v, x, z));
            }
        }
        best.map(|(_, x, z)| (f64::from(x) / 1000.0, f64::from(z) / 1000.0))
    }

    /* ---------- Scorched Earth ---------- */

    /// The patch a shell or rocket of `owner`'s guns leaves at `at`, if they do.
    pub(in crate::sim) fn scorch(&mut self, owner: usize, at: (i32, i32), splash: i32) -> bool {
        let Some((r, dps, secs)) = self.scorches(owner, splash) else { return false };
        let team = self.players[owner].team;
        self.ignite(powers::FireZone { x: at.0, z: at.1, r, dps, until: self.tick + u64::from(secs) * TPS, team, scorch: true });
        true
    }

    /// (radius, damage per second, seconds) of such a patch, if he leaves any.
    pub(in crate::sim) fn scorches(&self, owner: usize, splash: i32) -> Option<(i32, i32, u32)> {
        let e = self.edge_is(owner, "scorch")?;
        Some(((splash * 4 / 5).clamp(3000, 6000), num(e, "dps") as i32, num(e, "secs") as u32))
    }

    /// Whether a fire a power leaves is one of hers.
    pub(in crate::sim) fn is_scorch(&self, team: u8, dps: i32) -> bool {
        (0..self.players.len()).any(|p| self.players[p].team == team && self.edge_is(p, "scorch").is_some_and(|e| num(e, "dps") as i32 == dps))
    }

    /// Set the ground on fire. Where it burns already, it burns longer.
    pub(in crate::sim) fn ignite(&mut self, new: powers::FireZone) {
        let near = |z: &&mut powers::FireZone| z.scorch && z.team == new.team && distance_sq(z.x, z.z, new.x, new.z) < i64::from(z.r.max(new.r)).pow(2);
        if new.scorch {
            if self.terrain.as_ref().is_some_and(|t| {
                let (cx, cz) = t.world_cell(new.x, new.z);
                t.water_cell(cx, cz)
            }) {
                return;
            }
            if let Some(z) = self.zones.iter_mut().find(near) {
                (z.until, z.r) = (z.until.max(new.until), z.r.max(new.r));
                return;
            }
        }
        self.zones.push(new);
    }

    /// Bots don't stand about in the flames. Tanks can take it.
    fn bots_leave_fire(&mut self) {
        let mut go = Vec::new();
        for z in &self.zones {
            for e in self.entities.values() {
                let r = i64::from(z.r) + 1000;
                if e.kind != EntityKind::Unit
                    || self.players[e.owner].team == z.team
                    || !self.bots.contains_key(&e.owner)
                    || distance_sq(e.x, e.z, z.x, z.z) > r * r
                    || !matches!(e.spec.class, UnitClass::Infantry | UnitClass::LightVehicle)
                    || !matches!(e.order, Order::Idle | Order::Guard { .. } | Order::Attack { .. })
                    || e.inside.is_some()
                    || airborne(e)
                    || planted(e)
                    || go.iter().any(|g: &(EntityId, i32, i32)| g.0 == e.id)
                {
                    continue;
                }
                let (dx, dz) = (i64::from(e.x - z.x), i64::from(e.z - z.z));
                let len = isqrt((dx * dx + dz * dz) as u64) as i64;
                let (dx, dz) = if len > 0 { (dx * 1000 / len, dz * 1000 / len) } else { (1000, 0) };
                go.push((e.id, (i64::from(z.x) + dx * (r + 2500) / 1000) as i32, (i64::from(z.z) + dz * (r + 2500) / 1000) as i32));
            }
        }
        let h = self.half_extent_milli - 2000;
        for (id, x, z) in go {
            let infantry = self.entities[&id].spec.class == UnitClass::Infantry;
            let (x, z) = self.clear_spot(x.clamp(-h, h), z.clamp(-h, h), infantry);
            let e = self.entities.get_mut(&id).expect("listed");
            if let (Order::Attack { target }, true) = (e.order.clone(), e.tac.orders.is_empty()) {
                e.tac.orders.push(Waypoint::Attack { target });
            }
            (e.resume, e.leash) = (None, None);
            halt(e, Order::Move { x, z });
        }
    }

    /* ---------- Into the Mountain ---------- */

    fn can_burrow(&self, owner: usize, id: EntityId) -> bool {
        self.entities.get(&id).is_some_and(|e| e.owner == owner && e.kind == EntityKind::Unit && e.hp > 0 && e.inside.is_none() && !naval::is_naval(e) && is_arty(e))
    }

    pub(super) fn burrow(&mut self, owner: usize, ids: &[EntityId], on: bool) -> Result<(), GameError> {
        let ids: Vec<EntityId> = ids.iter().copied().filter(|&id| self.can_burrow(owner, id)).collect();
        if ids.is_empty() {
            return Err(GameError::InvalidCommand);
        }
        for id in ids {
            if on { self.gun_digs_in(id) } else { self.leave_pit(id) }
        }
        Ok(())
    }

    fn gun_digs_in(&mut self, id: EntityId) {
        let tick = self.tick;
        let Some(e) = self.entities.get(&id).filter(|e| !planted(e)) else { return };
        let Some(secs) = self.edge_is(e.owner, "dugin").map(|d| ticks(d, "secs")) else { return };
        let e = self.entities.get_mut(&id).expect("live");
        // It gives up a place it was driving to, not a target.
        if matches!(e.order, Order::Move { .. } | Order::AttackMove { .. }) {
            halt(e, Order::Idle);
            e.tac.orders.clear();
        }
        e.tac.shift = None;
        let s = share(e);
        (s.on, s.pit, s.until, s.ready) = (true, Pit::Digging, tick + secs, 0);
    }

    fn leave_pit(&mut self, id: EntityId) {
        let tick = self.tick;
        let Some(e) = self.entities.get(&id) else { return };
        let out = self.edge_is(e.owner, "dugin").map_or(0, |d| ticks(d, "out"));
        let e = self.entities.get_mut(&id).expect("live");
        let s = share(e);
        let more = s.n as i32;
        match s.pit {
            Pit::Digging => (s.pit, s.until) = (Pit::None, tick),
            Pit::Dug => (s.pit, s.until, s.n) = (Pit::Leaving, tick + out, 0),
            _ => return,
        }
        (s.on, s.ready) = (false, 0);
        if s.pit == Pit::Leaving {
            e.spec.range_milli -= more;
        }
    }

    fn dug_guns(&mut self) {
        let tick = self.tick;
        if self.tick % TPS == 11 {
            self.bot_digs_in();
        }
        let ids: Vec<EntityId> = self.entities.values().filter(|e| planted(e)).map(|e| e.id).collect();
        if ids.is_empty() {
            return;
        }
        for &id in &ids {
            let owner = self.entities[&id].owner;
            let Some(edge) = self.edge_is(owner, "dugin") else {
                self.leave_pit(id);
                share(self.entities.get_mut(&id).expect("live")).pit = Pit::None;
                continue;
            };
            let e = self.entities.get_mut(&id).expect("live");
            if share(e).ready > 0 {
                share(e).ready = 0;
                let here = |x: i32, z: i32, e: &Entity| distance_sq(x, z, e.x, e.z) < 3500 * 3500;
                match e.order.clone() {
                    // Out of reach, and nobody told it to go after that one.
                    Order::Attack { .. } if e.resume.is_some() => {
                        let back = e.resume.take().unwrap_or(Order::Idle);
                        e.leash = None;
                        halt(e, back);
                    }
                    Order::Move { x, z } | Order::AttackMove { x, z } if here(x, z, e) => halt(e, Order::Idle),
                    Order::Idle => {}
                    _ => self.leave_pit(id),
                }
            }
            let e = self.entities.get_mut(&id).expect("live");
            let range = e.spec.range_milli;
            let s = share(e);
            if tick < s.until {
                continue;
            }
            match s.pit {
                Pit::Digging => {
                    let more = (f64::from(range) * (num(edge, "range") - 1.0)) as i32;
                    (s.pit, s.n) = (Pit::Dug, more.max(0) as u32);
                    e.spec.range_milli += more.max(0);
                }
                Pit::Leaving => s.pit = Pit::None,
                _ => {}
            }
        }
        if tick % vision::VISION_TICKS == 0 {
            self.spot_dug_guns(&ids);
        }
    }

    /// Who has found a gun in its pit: whoever walks up to it, and those on the
    /// ground who see it fire.
    fn spot_dug_guns(&mut self, ids: &[EntityId]) {
        let tick = self.tick;
        let guns: Vec<(EntityId, u8, i32, i32, bool, i64)> = ids
            .iter()
            .filter_map(|id| self.entities.get(id))
            .filter(|e| e.tac.edge.as_ref().is_some_and(|s| s.pit == Pit::Dug))
            .map(|e| {
                let near = self.edge_is(e.owner, "dugin").map_or(0.0, |d| num(d, "near") * 1000.0) as i64;
                (e.id, self.players[e.owner].team, e.x, e.z, e.fired_at.is_some_and(|f| tick < f + FLASH), near)
            })
            .collect();
        let mut found = Vec::new();
        for e in self.entities.values() {
            if e.hp <= 0 || e.inside.is_some() || e.construction.is_some() || airborne(e) || is_dummy(e) {
                continue;
            }
            let team = self.players[e.owner].team;
            let mut sight = None;
            for &(id, own, x, z, loud, near) in &guns {
                if own == team {
                    continue;
                }
                let r = if loud { *sight.get_or_insert_with(|| (unit_def(e).map_or(0.0, |d| num(d, "sight")) * 1000.0) as i64) } else { 0 }.max(near);
                if distance_sq(e.x, e.z, x, z) < r * r && !found.contains(&(id, team)) {
                    found.push((id, team));
                }
            }
        }
        self.edges.fires.spotted = found.into_iter().map(|(id, team)| (id, team, tick + vision::VISION_TICKS)).collect();
    }

    /// A bot's guns dig in once they stand and shoot, or have nothing to do.
    fn bot_digs_in(&mut self) {
        let tick = self.tick;
        let ids: Vec<EntityId> = self
            .entities
            .values()
            .filter(|e| self.bots.contains_key(&e.owner) && !planted(e) && self.edge_is(e.owner, "dugin").is_some() && self.can_burrow(e.owner, e.id))
            .filter(|e| {
                let stood = tick.saturating_sub(e.still_since);
                match e.order {
                    Order::Attack { .. } | Order::FireAt { .. } => stood > TPS,
                    Order::Idle | Order::Guard { .. } => stood > 3 * TPS && e.tac.orders.is_empty(),
                    _ => false,
                }
            })
            .map(|e| e.id)
            .collect();
        for id in ids {
            self.gun_digs_in(id);
        }
    }

    pub(super) fn dugin_button(&self, owner: usize, ids: &[EntityId]) -> Option<Button> {
        let ids: Vec<EntityId> = ids.iter().copied().filter(|&id| self.can_burrow(owner, id)).collect();
        ids.first()?;
        let of = |id: &EntityId| self.entities[id].tac.edge.as_ref();
        let on = ids.iter().all(|id| of(id).is_some_and(|s| s.on));
        let wait = ids.iter().filter_map(of).filter(|s| matches!(s.pit, Pit::Digging | Pit::Leaving)).map(|s| s.until.saturating_sub(self.tick)).max();
        let state = match wait {
            Some(t) if t > 0 => format!("{} s", t.div_ceil(TPS)),
            _ => if on { "On" } else { "Off" }.to_owned(),
        };
        Some(Button { ids, state, on, why: "", aim: false })
    }

    /* ---------- Shell Game ---------- */

    fn is_launcher(&self, e: &Entity) -> bool {
        e.kind == EntityKind::Unit && is_arty(e) && !is_dummy(e) && !naval::is_naval(e) && self.edge_is(e.owner, "shells").is_some()
    }

    fn shell_game(&mut self) {
        let tick = self.tick;
        let gone: Vec<EntityId> = self.entities.values().filter(|e| e.tac.edge.as_ref().is_some_and(|s| s.dummy && s.until <= tick)).map(|e| e.id).collect();
        for id in gone {
            self.entities.remove(&id);
            self.events.push(GameEvent::Departed { id });
        }
        if !self.general_has("shells") {
            return;
        }
        for e in self.entities.values_mut().filter(|e| is_dummy(e) && e.order != Order::Idle) {
            halt(e, Order::Idle);
            e.resume = None;
            e.tac.orders.clear();
        }
        let launchers: Vec<EntityId> = self.entities.values().filter(|e| e.hp > 0 && self.is_launcher(e)).map(|e| e.id).collect();
        self.edges.fires.drives.retain(|id, _| launchers.binary_search(id).is_ok());
        for &id in &launchers {
            let e = self.entities.get_mut(&id).expect("live");
            share(e).on = true;
            if let Some(d) = self.edges.fires.drives.get(&id) {
                self.drive_on(id, d.clone());
                continue;
            }
            let emptied = e.fired_at.is_some_and(|f| f + 1 >= tick) && e.tac.salvo == 0 && e.cooldown > 0;
            // Told to stop or to guard a place, it stays there.
            let held = e.tac.stay || matches!(e.resume, Some(Order::Guard { .. })) || !matches!(e.order, Order::Attack { .. } | Order::FireAt { .. });
            if emptied && !held && e.inside.is_none() && e.emp_ticks == 0 {
                self.shell_away(id);
            }
        }
        if tick % 9 == 0 {
            self.lose_launchers(&launchers);
        }
    }

    /// On its way to the new place; there it takes up what it was doing.
    fn drive_on(&mut self, id: EntityId, d: Drive) {
        let e = self.entities.get_mut(&id).expect("live");
        let driving = e.order == (Order::Move { x: d.to.0, z: d.to.1 });
        if driving && self.tick < d.until {
            return;
        }
        self.edges.fires.drives.remove(&id);
        // Any other order came from its owner.
        if !driving && e.order != Order::Idle {
            return;
        }
        let lost = matches!(d.order, Order::Attack { target } if !self.entities.contains_key(&target));
        let e = self.entities.get_mut(&id).expect("live");
        let next = if lost { e.resume.take().unwrap_or(Order::Idle) } else { d.order };
        halt(e, next);
    }

    /// Off to a new place after a salvo, with a dummy left in the old one.
    fn shell_away(&mut self, id: EntityId) {
        let e = &self.entities[&id];
        let Some(edge) = self.edge_is(e.owner, "shells") else { return };
        let (show, stands) = (ticks(edge, "show"), ticks(edge, "dummy"));
        let (x, z, owner) = (e.x, e.z, e.owner);
        let aim = match e.order {
            Order::Attack { target } => self.entities.get(&target).map(|t| (t.x, t.z)),
            Order::FireAt { x, z } => Some((x, z)),
            _ => None,
        };
        let turn = self.rng.next_u32();
        let Some(to) = (0..64).find_map(|k| self.new_place(&self.entities[&id], aim, turn, k)) else { return };
        let e = self.entities.get_mut(&id).expect("live");
        let order = std::mem::replace(&mut e.order, Order::Move { x: to.0, z: to.1 });
        e.path.clear();
        e.path_target = None;
        // Afterwards it stays there and doesn't come back to the dummy.
        if matches!(e.resume, Some(Order::Move { x: mx, z: mz }) if distance_sq(mx, mz, x, z) < 4000 * 4000) {
            e.resume = Some(Order::Move { x: to.0, z: to.1 });
            if let Some(l) = &mut e.leash {
                (l.0, l.1) = to;
            }
        }
        e.tac.stood = (x, z, self.tick + show);
        let (mut spec, id_of, face, hp, vet) = (e.spec, e.catalog_id.clone(), e.tac.face, e.hp.max(e.spec.hp / 2), e.vet);
        self.edges.fires.drives.insert(id, Drive { to, order, until: self.tick + DRIVE });
        (spec.damage, spec.secondary_damage, spec.speed_milli) = (0, 0, 0);
        if let Ok(d) = self.insert_entity(owner, EntityKind::Unit, x, z, spec, id_of, None) {
            let until = self.tick + stands;
            let d = self.entities.get_mut(&d).expect("new");
            (d.hp, d.tac.face, d.vet) = (hp, face, vet);
            let s = share(d);
            (s.dummy, s.until) = (true, until);
        }
    }

    /// The `k`th try at a place 15 to 30 m off, then nearer: open ground all the way, no
    /// nearer to the target, and still in reach of it.
    fn new_place(&self, e: &Entity, aim: Option<(i32, i32)>, turn: u32, k: u32) -> Option<(i32, i32)> {
        let (dx, dz) = DIRS[((turn.wrapping_add(k * 11)) % 32) as usize];
        let (near, more) = if k < 32 { (15_000, 15_000) } else { (8_000, 7_000) };
        let far = f64::from(near + (turn / 32 + k * 4_100) % more);
        let h = self.half_extent_milli - 4000;
        let to = (e.x + (dx * far) as i32, e.z + (dz * far) as i32);
        if to.0.abs() > h || to.1.abs() > h {
            return None;
        }
        if let Some((x, z)) = aim {
            let d = distance_sq(to.0, to.1, x, z);
            if d < distance_sq(e.x, e.z, x, z) * 9 / 10 || d > i64::from(e.spec.range_milli).pow(2) {
                return None;
            }
        }
        let t = self.terrain.as_ref()?;
        let grid = BuildingGrid::new(Some(t), &self.entities);
        for i in 1..=8 {
            let (cx, cz) = t.world_cell(e.x + (to.0 - e.x) / 8 * i, e.z + (to.1 - e.z) / 8 * i);
            if !t.walkable_cell(cx, cz, false) || grid.blocked(cx, cz) {
                return None;
            }
        }
        let crowded = self.entities.values().any(|o| o.id != e.id && o.kind == EntityKind::Unit && o.inside.is_none() && !airborne(o) && distance_sq(o.x, o.z, to.0, to.1) < 4000 * 4000);
        (!crowded).then_some(to)
    }

    /// Whoever was after a launcher that is out of sight again goes for its
    /// dummy, if there is one.
    fn lose_launchers(&mut self, launchers: &[EntityId]) {
        let mut turn = Vec::new();
        for e in self.entities.values() {
            let Order::Attack { target } = e.order else { continue };
            if launchers.binary_search(&target).is_err() {
                continue;
            }
            let (Some(t), team) = (self.entities.get(&target), self.players[e.owner].team) else { continue };
            if self.players[t.owner].team == team || !self.hidden(team, t) {
                continue;
            }
            let dummy = self
                .entities
                .values()
                .filter(|d| is_dummy(d) && d.owner == t.owner && distance_sq(d.x, d.z, t.x, t.z) < 45_000 * 45_000 && self.sees(team, d))
                .min_by_key(|d| (distance_sq(d.x, d.z, t.x, t.z), d.id));
            turn.push((e.id, dummy.map(|d| d.id)));
        }
        for (id, dummy) in turn {
            let e = self.entities.get_mut(&id).expect("live");
            let next = match dummy {
                Some(target) => Order::Attack { target },
                None => {
                    e.leash = None;
                    e.resume.take().unwrap_or(Order::Idle)
                }
            };
            halt(e, next);
        }
    }

    /// Radar has the place a launcher fired from, not the launcher: seconds it stays on it.
    pub(in crate::sim) fn radar_fix(&self, id: EntityId) -> u64 {
        let e = self.entities.get(&id).filter(|e| self.is_launcher(e));
        e.and_then(|e| self.edge_is(e.owner, "shells")).map_or(15, |d| num(d, "show") as u64)
    }

    /// How close an enemy has to come to find a hidden launcher, milli-units.
    pub(in crate::sim) fn found_within(&self, e: &Entity) -> i64 {
        if e.tac.edge.as_ref().is_none_or(|s| !s.on) || !self.is_launcher(e) {
            return 0;
        }
        self.edge_is(e.owner, "shells").map_or(0, |d| (num(d, "near") * 1000.0) as i64)
    }

    /// Whether `team` can't see it because of what its general does.
    pub(in crate::sim) fn fires_hide(&self, team: u8, e: &Entity) -> Option<bool> {
        let s = e.tac.edge.as_ref()?;
        if s.dummy {
            return Some(false);
        }
        if s.pit == Pit::Dug {
            let found = self.edges.fires.spotted.iter().any(|f| f.0 == e.id && f.1 == team && f.2 >= self.tick);
            return Some(!found && !e.tac.painted_by(team, self.tick));
        }
        if !s.on || !is_arty(e) {
            return None;
        }
        let show = ticks(self.edge_is(e.owner, "shells")?, "show");
        let shown = e.fired_at.is_some_and(|f| self.tick < f + show);
        Some(!shown && !e.detected.iter().any(|&(t, until)| t == team && until > self.tick))
    }

    /// Share (thousandths) of any damage that gets to a gun in its pit.
    pub(in crate::sim) fn in_pit(&self, e: &Entity) -> i64 {
        if e.tac.edge.as_ref().is_none_or(|s| s.pit != Pit::Dug) {
            return 1000;
        }
        self.edge_is(e.owner, "dugin").map_or(1000, |d| (num(d, "take") * 1000.0) as i64)
    }
}
