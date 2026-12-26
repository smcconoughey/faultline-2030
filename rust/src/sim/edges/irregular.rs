//! Rahl's houses full of drones, Kahn's bombs, Mirza's car thieves and Kang's
//! tunnels.

use super::*;
use serde_json::Value;

const TPS: u64 = TICKS_PER_SECOND as u64;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct State {
    /// What Kahn has lit.
    #[serde(default)]
    pub lit: BTreeMap<EntityId, Fuse>,
    /// Kang's teams at work, and what they have opened so far, oldest first.
    #[serde(default)]
    pub digs: Vec<Dig>,
    #[serde(default)]
    pub holes: Vec<EntityId>,
    /// Who went down at one tunnel to come up at this hole.
    #[serde(default)]
    pub through: BTreeMap<EntityId, EntityId>,
    /// Mirza's people on vehicles that aren't hers yet.
    #[serde(default)]
    pub jacks: Vec<Jack>,
    /// Units a bot has sent to use the ability: its army does without them.
    #[serde(default)]
    pub errand: BTreeSet<EntityId>,
    #[serde(default)]
    pub plans: BTreeMap<usize, Plan>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Fuse {
    /// Who lit it, whoever has it when it goes up.
    pub owner: usize,
    pub due: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Dig {
    pub owner: usize,
    pub men: Vec<EntityId>,
    pub at: (i32, i32),
    pub due: u64,
    pub paid: i32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Jack {
    pub target: EntityId,
    pub owner: usize,
    pub from: u64,
    pub until: u64,
    /// The soldier up there, and what kind.
    pub by: EntityId,
    pub who: String,
}

/// How far a bot is with its way into somebody's base.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// The team that digs; empty between two plans.
    pub men: Vec<EntityId>,
    /// Out on the flank first, then to where they dig.
    pub via: Option<(i32, i32)>,
    pub at: (i32, i32),
    pub foe: usize,
    pub hole: Option<EntityId>,
    /// Since when it has been at this step, or when the next plan is due.
    pub since: u64,
    /// Who has gone through.
    pub sent: BTreeSet<EntityId>,
}

/// So close together a team digs as one, and stays with it.
const TEAM: i64 = 10_000;
/// Ticks between two who come out of a hole.
const FLOW: u64 = 8;

fn num(v: &Value, k: &str) -> f64 {
    v[k].as_f64().unwrap_or(0.0)
}

fn cost(e: &Entity) -> f64 {
    abilities::unit_def(e).map_or(0.0, |d| num(d, "cost"))
}

/// What goes up with a car or building of Kahn's: damage and radius.
fn charge(def: &Value, e: &Entity) -> Option<(i32, i32)> {
    let d = abilities::unit_def(e)?;
    let has = |k: &str| tactics::has(&d[k]);
    let key = if e.kind == EntityKind::Building {
        if e.construction.is_some() || civ::is_civ(e) || d["role"] == "derrick" || ["soft", "field", "obst"].into_iter().any(has) {
            return None;
        }
        "bld"
    } else {
        let car = d["tags"].as_array().is_some_and(|t| t.iter().any(|t| t == "veh"));
        if !car || has("fly") || naval::is_naval(e) || e.inside.is_some() {
            return None;
        }
        "veh"
    };
    Some((def[key][0].as_f64()? as i32, (def[key][1].as_f64()? * 1000.0) as i32))
}

impl Game {
    pub(super) fn edges_irregular(&mut self) {
        let tick = self.tick;
        let s = &mut self.edges.irregular;
        if !s.lit.is_empty() || !s.errand.is_empty() {
            s.lit.retain(|id, _| self.entities.contains_key(id));
            s.errand.retain(|id| self.entities.contains_key(id));
            for id in s.lit.iter().filter(|(_, f)| tick >= f.due).map(|(id, _)| id) {
                self.entities.get_mut(id).expect("kept").hp = 0;
            }
        }
        self.update_digs();
        self.update_jacks();
        for owner in 0..self.players.len() {
            let id = if (tick + owner as u64) % 6 == 0 { self.edge(owner) } else { None };
            match id.and_then(|d| Some((d, d["id"].as_str()?))) {
                Some((d, "hive")) if (tick + owner as u64) % 12 == 0 => self.launch_hives(owner, d),
                Some((d, "carjack")) => self.climb_on(owner, d),
                _ => {}
            }
        }
    }

    /// Once a think of `owner`'s bot, whoever is its general.
    pub(in crate::sim) fn bot_irregular(&mut self, owner: usize, level: u8) {
        let Some(def) = self.edge(owner) else { return };
        match def["id"].as_str() {
            Some("bomb") => self.bot_bombs(owner, level, def),
            Some("dig") => self.bot_digs(owner, level, def),
            Some("carjack") => self.bot_jacks(owner, level, def),
            _ => {}
        }
        // Not its army's to order about for now.
        for id in &self.edges.irregular.errand {
            if let Some(e) = self.entities.get_mut(id).filter(|e| e.owner == owner) {
                e.tac.raid = true;
            }
        }
    }

    fn errand(&mut self, id: EntityId, on: bool) {
        let list = &mut self.edges.irregular.errand;
        if if on { list.insert(id) } else { list.remove(&id) } {
            if let Some(e) = self.entities.get_mut(&id) {
                e.tac.raid = on;
            }
        }
    }

    /* ---------- Kahn: everything is a bomb ---------- */

    /// A car or building of Kahn's is gone and takes along what stands near.
    pub(in crate::sim) fn go_off(&mut self, e: &Entity) {
        let fuse = self.edges.irregular.lit.remove(&e.id);
        let owner = fuse.as_ref().map_or(e.owner, |f| f.owner);
        let Some(def) = self.edge_is(owner, "bomb").filter(|_| !self.players[owner].defeated) else { return };
        // A car bomb that reached its target has gone off already.
        if e.spec.damage_kind == DamageKind::Kamikaze && e.fired_at == Some(self.tick) {
            return;
        }
        let Some((mut dmg, r)) = charge(def, e) else { return };
        if fuse.is_some_and(|f| self.tick >= f.due) {
            dmg = (f64::from(dmg) * num(def, "order")) as i32;
        }
        let team = self.players[owner].team;
        // His own get a quarter of it.
        self.blast(e.x, e.z, r, dmg - dmg / 4, DamageKind::Bomb, team, 500);
        self.blast(e.x, e.z, r, dmg / 4, DamageKind::Bomb, u8::MAX, 500);
        self.events.push(GameEvent::Blast { at: (e.x, e.z), r, kind: DamageKind::Bomb });
        self.events.push(GameEvent::Bombed { id: e.id, at: (e.x, e.z), r, building: e.kind == EntityKind::Building });
    }

    /// Which of `ids` he can blow up now: no builder, no superweapon, and not
    /// the last headquarters.
    fn bombs(&self, owner: usize, ids: &[EntityId]) -> Vec<EntityId> {
        let Some(def) = self.edge_is(owner, "bomb") else { return Vec::new() };
        let lit = &self.edges.irregular.lit;
        let role = |e: &Entity| abilities::unit_def(e).and_then(|d| d["role"].as_str()).unwrap_or("");
        let spare = || {
            let mut all = self.entities.values();
            all.any(|e| e.owner == owner && role(e) == "hq" && e.construction.is_none() && e.hp > 0 && !ids.contains(&e.id) && !lit.contains_key(&e.id))
        };
        ids.iter()
            .copied()
            .filter(|id| !lit.contains_key(id))
            .filter(|id| {
                let Some(e) = self.entities.get(id).filter(|e| e.owner == owner && e.hp > 0) else { return false };
                charge(def, e).is_some() && !matches!(role(e), "builder" | "super") && (role(e) != "hq" || spare())
            })
            .collect()
    }

    pub(super) fn blow_up(&mut self, owner: usize, ids: &[EntityId]) -> Result<(), GameError> {
        let ids = self.bombs(owner, ids);
        let def = self.edge_is(owner, "bomb").filter(|_| !ids.is_empty()).ok_or(GameError::InvalidCommand)?;
        let ticks = (num(def, "fuse") * TPS as f64) as u32;
        for id in ids {
            let due = self.tick + u64::from(ticks);
            let e = self.entities.get_mut(&id).expect("listed");
            share(e).until = due;
            self.events.push(GameEvent::ChargeSet { by: id, target: id, at: (e.x, e.z), ticks });
            self.edges.irregular.lit.insert(id, Fuse { owner, due });
        }
        Ok(())
    }

    pub(super) fn bomb_button(&self, owner: usize, ids: &[EntityId]) -> Option<Button> {
        let ready = self.bombs(owner, ids);
        let due = ids.iter().filter_map(|id| self.edges.irregular.lit.get(id)).map(|f| f.due).min();
        if ready.is_empty() && due.is_none() {
            return None;
        }
        let state = match due {
            Some(due) => format!("{} s", due.saturating_sub(self.tick).div_ceil(TPS)),
            None if ready.len() > 1 => ready.len().to_string(),
            None => String::new(),
        };
        let why = if ready.is_empty() { "The fuse is lit." } else { "" };
        Some(Button { ids: ready, state, on: due.is_some(), why, aim: false })
    }

    /// A bot's cars that are done for ram whoever is near, and buildings about
    /// to fall go up in the attackers' faces.
    fn bot_bombs(&mut self, owner: usize, level: u8, def: &'static Value) {
        let l = usize::from(level.min(3));
        let (low, worth) = ([15, 22, 32, 36][l], [500.0, 350.0, 200.0, 150.0][l]);
        let team = self.players[owner].team;
        let mine: Vec<(EntityId, i32, bool)> = self
            .entities
            .values()
            .filter(|e| e.owner == owner && e.hp > 0 && i64::from(e.hp) * 100 < i64::from(e.spec.hp) * low)
            .filter(|e| abilities::unit_def(e).is_some_and(|d| d["role"] != "hauler"))
            .filter_map(|e| Some((e.id, charge(def, e)?.1, e.kind == EntityKind::Unit)))
            .collect();
        for (id, r, car) in mine {
            if self.bombs(owner, &[id]).is_empty() {
                continue;
            }
            let e = &self.entities[&id];
            // It drives on for as long as the fuse burns.
            let reach = if car { r + (num(def, "fuse") * f64::from(e.spec.speed_milli) * 0.6) as i32 } else { r };
            let near = |a: &Entity, b: &Entity, r: i32| distance_sq(a.x, a.z, b.x, b.z) < i64::from(r).pow(2);
            let foes: Vec<&Entity> = self
                .entities
                .values()
                .filter(|t| t.hp > 0 && t.inside.is_none() && self.players[t.owner].team != team && !airborne(t) && near(e, t, reach + r) && self.sees(team, t))
                .collect();
            let prize = |at: &Entity| foes.iter().filter(|t| near(at, t, r)).map(|t| cost(t)).sum::<f64>();
            let best = if car {
                foes.iter().filter(|t| near(e, t, reach)).map(|t| (prize(t), t.id, t.x, t.z)).max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))
            } else {
                Some((prize(e), id, e.x, e.z))
            };
            let Some((_, _, x, z)) = best.filter(|b| b.0 >= worth) else { continue };
            if car {
                self.errand(id, true);
                self.command(owner, Command::Move { ids: vec![id], x, z }).ok();
            }
            self.command(owner, Command::Edge { ids: vec![id], at: None, target: None, on: true }).ok();
        }
    }

    /* ---------- Rahl: every house a hive ---------- */

    /// Houses and bunkers with her fighters in them send out drones.
    fn launch_hives(&mut self, owner: usize, def: &Value) {
        let (tick, team) = (self.tick, self.players[owner].team);
        let mut manned: BTreeSet<EntityId> = BTreeSet::new();
        let mut alive: BTreeMap<EntityId, u64> = BTreeMap::new();
        for e in self.entities.values().filter(|e| e.owner == owner && e.kind == EntityKind::Unit && e.hp > 0) {
            if e.catalog_id.as_deref() == def["unit"].as_str() {
                if let Some(house) = e.tac.edge.as_ref().and_then(|s| s.target) {
                    *alive.entry(house).or_default() += 1;
                }
            } else if let Some(house) = e.inside.filter(|_| e.spec.class == UnitClass::Infantry && e.spec.damage > 0) {
                manned.insert(house);
            }
        }
        let most = num(def, "most") as u64;
        let ready = |h: &&EntityId| alive.get(h).is_none_or(|n| *n < most) && self.entities.get(h).is_some_and(|e| e.kind == EntityKind::Building && e.construction.is_none() && e.tac.edge.as_ref().is_none_or(|s| s.ready <= tick));
        let houses: Vec<(EntityId, i32, i32)> = manned.iter().filter(ready).map(|h| (*h, self.entities[h].x, self.entities[h].z)).collect();
        if houses.is_empty() {
            return;
        }
        let r = (num(def, "r") * 1000.0) as i64;
        let foes: Vec<(bool, i32, i32, EntityId)> = self
            .entities
            .values()
            .filter(|t| t.hp > 0 && t.inside.is_none() && self.players[t.owner].team != team && houses.iter().any(|h| distance_sq(t.x, t.z, h.1, h.2) < r * r) && self.sees(team, t))
            .filter(|t| abilities::unit_def(t).is_none_or(|d| d["role"] != "derrick" && !tactics::has(&d["obst"]) && !tactics::has(&d["auto"])))
            .map(|t| (t.kind == EntityKind::Building, t.x, t.z, t.id))
            .collect();
        for (house, x, z) in houses {
            let away = |t: &(bool, i32, i32, EntityId)| distance_sq(t.1, t.2, x, z);
            let Some(&(_, _, _, target)) = foes.iter().filter(|t| away(t) < r * r).min_by_key(|t| (t.0, away(t), t.3)) else { continue };
            let Some(id) = def["unit"].as_str() else { continue };
            let Some(Ok(drone)) = UnitSpec::from_catalog(id).map(|spec| self.insert_entity(owner, EntityKind::Unit, x, z, spec, Some(id.into()), None)) else { continue };
            let e = self.entities.get_mut(&drone).expect("just made");
            e.order = Order::Attack { target };
            share(e).target = Some(house);
            share(self.entities.get_mut(&house).expect("listed")).ready = tick + (num(def, "every") * TPS as f64) as u64;
            self.events.push(GameEvent::HiveLaunch { house, at: (x, z) });
        }
    }

    /* ---------- Mirza: carjack ---------- */

    /// A vehicle of somebody else's, slowed by its wounds, with a cab to climb into.
    fn stealable(&self, team: u8, t: &Entity, def: &Value) -> bool {
        t.kind == EntityKind::Unit
            && t.hp > 0
            && t.inside.is_none()
            && f64::from(t.hp) < f64::from(t.spec.hp) * num(def, "under")
            && matches!(t.spec.class, UnitClass::LightVehicle | UnitClass::HeavyVehicle)
            && t.spec.damage_kind != DamageKind::Kamikaze
            && self.players[t.owner].team != team
            && !airborne(t)
            && !naval::is_naval(t)
            && !fires::is_dummy(t)
            && abilities::unit_def(t).is_some_and(|d| {
                let has = |k: &str| tactics::has(&d[k]);
                !has("fly") && !has("auton") && !has("auto") && (d["role"] != "builder" || self.tick > 10 * TPS)
            })
            && self.sees(team, t)
    }

    /// Whether `team` has somebody on this vehicle, and so holds its fire.
    pub(in crate::sim) fn climbing(&self, team: u8, id: EntityId) -> bool {
        self.edges.irregular.jacks.iter().any(|j| j.target == id && self.players[j.owner].team == team)
    }

    /// Her soldiers and riders who could take a vehicle now.
    fn thieves(&self, owner: usize) -> impl Iterator<Item = &Entity> {
        self.entities.values().filter(move |e| {
            e.owner == owner
                && e.kind == EntityKind::Unit
                && e.hp > 0
                && e.inside.is_none()
                && e.emp_ticks == 0
                && !e.tac.lock
                && e.spec.damage > 0
                && (e.spec.class == UnitClass::Infantry || matches!(e.catalog_id.as_deref(), Some("a_bike" | "a_quad")))
                && !self.edges.irregular.jacks.iter().any(|j| j.by == e.id)
        })
    }

    fn climb_on(&mut self, owner: usize, def: &Value) {
        let team = self.players[owner].team;
        let ripe: Vec<&Entity> = self.entities.values().filter(|t| self.stealable(team, t, def) && !self.climbing(team, t.id)).collect();
        if ripe.is_empty() {
            return;
        }
        let men: Vec<&Entity> = self.thieves(owner).collect();
        let mut on: Vec<Jack> = Vec::new();
        for t in ripe {
            let away = |e: &Entity| distance_sq(e.x, e.z, t.x, t.z);
            let reach = (num(def, "r") * 1000.0) as i64 + i64::from(powers::radius_of(t));
            let man = men.iter().filter(|m| away(m) < reach * reach && m.spec.cost <= t.spec.cost && !on.iter().any(|j| j.by == m.id)).min_by_key(|m| (away(m), m.id));
            let Some(man) = man else { continue };
            // Not past soldiers of its own.
            let guarded = self.entities.values().any(|g| g.spec.class == UnitClass::Infantry && g.hp > 0 && g.inside.is_none() && self.players[g.owner].team == self.players[t.owner].team && away(g) < away(man));
            if !guarded {
                let until = self.tick + (num(def, "secs") * TPS as f64) as u64;
                on.push(Jack { target: t.id, owner, from: self.tick, until, by: man.id, who: man.catalog_id.clone().unwrap_or_default() });
            }
        }
        self.edges.irregular.jacks.extend(on);
    }

    fn update_jacks(&mut self) {
        if self.edges.irregular.jacks.is_empty() {
            return;
        }
        for j in std::mem::take(&mut self.edges.irregular.jacks) {
            let there = |id: &EntityId| self.entities.get(id).filter(|e| e.hp > 0 && e.inside.is_none());
            let (Some(t), Some(_)) = (there(&j.target).filter(|t| t.owner != j.owner), there(&j.by)) else { continue };
            let (from, at) = (t.owner, (t.x, t.z));
            if self.tick < j.until {
                let e = self.entities.get_mut(&j.by).expect("there");
                (e.x, e.z) = at;
                if e.order != Order::Idle {
                    autoload::halt(e, Order::Idle, None);
                }
                e.cooldown = e.cooldown.max(5);
                // The others stop shooting at it.
                let team = self.players[j.owner].team;
                let sides: Vec<u8> = self.players.iter().map(|p| p.team).collect();
                for e in self.entities.values_mut().filter(|e| e.order == Order::Attack { target: j.target } && sides[e.owner] == team) {
                    let next = e.resume.take().unwrap_or(Order::Idle);
                    autoload::halt(e, next, None);
                }
                self.edges.irregular.jacks.push(j);
                continue;
            }
            // He stays in the driver's seat for good.
            self.entities.remove(&j.by);
            self.defect(j.target, j.owner);
            let keep = self.edge_is(j.owner, "carjack").map_or(0.4, |d| num(d, "hp"));
            let e = self.entities.get_mut(&j.target).expect("there");
            e.hp = e.hp.max((f64::from(e.spec.hp) * keep) as i32);
            (e.burn_ticks, e.cooldown) = (0, e.cooldown.max(TICKS_PER_SECOND));
            self.events.push(GameEvent::Boarded { by: j.by, id: j.target, from, to: j.owner, at });
            // A bot has it mended before it fights again.
            if let Some((x, z)) = self.bot_home(j.owner).filter(|_| self.bots.contains_key(&j.owner)) {
                self.bots.get_mut(&j.owner).expect("checked").stance.insert(j.target, ai::Stance::Fall);
                self.command(j.owner, Command::Move { ids: vec![j.target], x: (x * 1000.0) as i32, z: (z * 1000.0) as i32 }).ok();
            }
        }
    }

    /// A bot's soldiers run for crippled vehicles near them.
    fn bot_jacks(&mut self, owner: usize, level: u8, def: &'static Value) {
        let team = self.players[owner].team;
        let dash = [16_000, 16_000, 16_000, 18_000][usize::from(level.min(3))];
        let mut ripe: Vec<(i32, EntityId, i32, i32)> = self.entities.values().filter(|t| self.stealable(team, t, def) && !self.climbing(team, t.id)).map(|t| (-t.spec.cost, t.id, t.x, t.z)).collect();
        ripe.sort_unstable();
        let mut free: Vec<(EntityId, i32, i32, i32)> = self.thieves(owner).filter(|e| !e.tac.raid || self.edges.irregular.errand.contains(&e.id)).map(|e| (e.id, e.x, e.z, e.spec.cost)).collect();
        let mut going: BTreeSet<EntityId> = BTreeSet::new();
        for (cost, _, x, z) in ripe.into_iter().take(2) {
            let away = |m: &(EntityId, i32, i32, i32)| distance_sq(m.1, m.2, x, z);
            let Some(i) = (0..free.len()).filter(|&i| away(&free[i]) < i64::from(dash).pow(2) && free[i].3 <= -cost).min_by_key(|&i| (away(&free[i]), free[i].0)) else { continue };
            let id = free.remove(i).0;
            going.insert(id);
            self.errand(id, true);
            self.command(owner, Command::Move { ids: vec![id], x, z }).ok();
        }
        // The rest are the army's again.
        let back: Vec<EntityId> = self.edges.irregular.errand.iter().copied().filter(|id| !going.contains(id) && self.entities.get(id).is_some_and(|e| e.owner == owner)).collect();
        for id in back {
            self.errand(id, false);
        }
    }

    /* ---------- Kang: tunnel anywhere ---------- */

    /// Room for a way out beside (x, z): dry ground, six metres from any building.
    fn hole_spot(&self, x: i32, z: i32) -> Option<(i32, i32)> {
        let def = crate::data::GameCatalog::embedded().building(HOLE)?;
        let ring = |r: i32| garrison::RING.iter().map(move |&(dx, dz)| (snap_map_coord(x + dx * r / 1000), snap_map_coord(z + dz * r / 1000)));
        [3000, 5000, 7500].into_iter().flat_map(ring).find(|&(x, z)| {
            let far = |e: &Entity| powers::hypot(i64::from(e.x - x), i64::from(e.z - z)) >= 6000 + i64::from(powers::radius_of(e));
            self.entities.values().filter(|e| e.kind == EntityKind::Building).all(far) && self.can_place_building(def, x, z)
        })
    }

    /// Storm Corps teams of `owner` with nothing better to do than dig.
    fn diggers<'a>(&'a self, owner: usize, ids: &'a [EntityId]) -> impl Iterator<Item = &'a Entity> {
        let tick = self.tick;
        ids.iter()
            .filter_map(|id| self.entities.get(id))
            .filter(move |e| e.owner == owner && e.hp > 0 && e.inside.is_none() && e.catalog_id.as_deref() == Some("k_storm"))
            .filter(move |e| e.tac.edge.as_ref().is_none_or(|s| s.until <= tick))
    }

    pub(super) fn dig_out(&mut self, owner: usize, ids: &[EntityId]) -> Result<(), GameError> {
        let def = self.edge_is(owner, "dig").ok_or(GameError::InvalidCommand)?;
        let lead = self.diggers(owner, ids).next().ok_or(GameError::InvalidCommand)?;
        let (x, z) = (lead.x, lead.z);
        let at = self.hole_spot(x, z).ok_or(GameError::InvalidCommand)?;
        let paid = num(def, "cost") as i32;
        if self.players[owner].credits < paid {
            return Err(GameError::InsufficientCredits);
        }
        let men: Vec<EntityId> = self.diggers(owner, ids).filter(|e| distance_sq(e.x, e.z, x, z) < TEAM * TEAM).map(|e| e.id).collect();
        let due = self.tick + (num(def, "secs") * TPS as f64) as u64;
        self.players[owner].credits -= paid;
        for id in &men {
            let e = self.entities.get_mut(id).expect("listed");
            autoload::halt(e, Order::Idle, None);
            let s = share(e);
            (s.until, s.at) = (due, Some(at));
        }
        self.edges.irregular.digs.push(Dig { owner, men, at, due, paid });
        Ok(())
    }

    pub(super) fn dig_button(&self, owner: usize, ids: &[EntityId]) -> Option<Button> {
        let def = self.edge_is(owner, "dig")?;
        let ready: Vec<&Entity> = self.diggers(owner, ids).collect();
        let due = self.edges.irregular.digs.iter().filter(|d| d.owner == owner && d.men.iter().any(|m| ids.contains(m))).map(|d| d.due).min();
        if ready.is_empty() && due.is_none() {
            return None;
        }
        let why = match ready.first() {
            None => "They are digging.",
            Some(_) if self.players[owner].credits < num(def, "cost") as i32 => "Not enough money.",
            Some(e) if self.hole_spot(e.x, e.z).is_none() => "No room to dig here.",
            _ => "",
        };
        let state = due.map_or_else(|| format!("${}", num(def, "cost")), |d| format!("{} s", d.saturating_sub(self.tick).div_ceil(TPS)));
        Some(Button { ids: ready.iter().map(|e| e.id).collect(), state, on: due.is_some(), why, aim: false })
    }

    fn update_digs(&mut self) {
        let tick = self.tick;
        for mut d in std::mem::take(&mut self.edges.irregular.digs) {
            d.men.retain(|id| {
                let Some(e) = self.entities.get_mut(id).filter(|e| e.hp > 0 && e.owner == d.owner) else { return false };
                // Shovels in their hands: they don't shoot, and nobody hears them.
                if matches!(e.order, Order::Attack { .. }) && e.resume.is_some() {
                    autoload::halt(e, Order::Idle, None);
                }
                e.cooldown = e.cooldown.max(15);
                e.dodge_at = e.dodge_at.max(tick + TPS);
                let stays = e.order == Order::Idle && e.inside.is_none() && distance_sq(e.x, e.z, d.at.0, d.at.1) < TEAM * TEAM * 4;
                if !stays || tick >= d.due {
                    let s = share(e);
                    (s.until, s.at) = (0, None);
                }
                stays
            });
            if d.men.is_empty() {
                self.players[d.owner].credits += d.paid;
            } else if tick < d.due {
                self.edges.irregular.digs.push(d);
            } else {
                self.open_hole(d);
            }
        }
        if self.edges.irregular.holes.is_empty() {
            return;
        }
        let entities = &self.entities;
        self.edges.irregular.holes.retain(|h| entities.contains_key(h));
        if tick % 5 == 0 {
            // It is hidden like any tunnel only until it opens.
            let teams: BTreeSet<u8> = self.players.iter().map(|p| p.team).collect();
            for id in &self.edges.irregular.holes {
                let e = self.entities.get_mut(id).expect("kept");
                for &team in &teams {
                    match e.detected.iter_mut().find(|d| d.0 == team) {
                        Some(d) => d.1 = d.1.max(tick + TPS),
                        None => e.detected.push((team, tick + TPS)),
                    }
                }
            }
        }
        if tick % FLOW == 0 {
            self.come_up();
        }
    }

    fn open_hole(&mut self, d: Dig) {
        let def = self.edge_is(d.owner, "dig");
        let spot = crate::data::GameCatalog::embedded().building(HOLE).filter(|b| self.can_place_building(b, d.at.0, d.at.1)).map(|_| d.at);
        let made = def.zip(spot.or_else(|| self.hole_spot(d.at.0, d.at.1))).zip(UnitSpec::from_building_catalog(HOLE)).and_then(|((def, (x, z)), mut spec)| {
            spec.hp = num(def, "hp") as i32;
            let id = self.insert_entity(d.owner, EntityKind::Building, x, z, spec, Some(HOLE.into()), None).ok()?;
            Some((id, num(def, "most") as usize))
        });
        let Some((id, most)) = made else {
            self.players[d.owner].credits += d.paid;
            return;
        };
        self.edges.irregular.holes.push(id);
        // One too many: the oldest falls in.
        let mine: Vec<EntityId> = self.edges.irregular.holes.iter().copied().filter(|h| self.entities.get(h).is_some_and(|e| e.owner == d.owner)).collect();
        for h in &mine[..mine.len().saturating_sub(most)] {
            self.entities.get_mut(h).expect("listed").hp = 0;
        }
    }

    /// Where a unit goes that is sent into `target`: to a hole far off by way
    /// of the nearest tunnel.
    pub(in crate::sim) fn way_in(&mut self, id: EntityId, target: EntityId) -> EntityId {
        self.edges.irregular.through.remove(&id);
        let Some(hole) = self.entities.get(&target).filter(|_| self.edges.irregular.holes.contains(&target)) else { return target };
        let e = &self.entities[&id];
        let away = |b: &Entity| distance_sq(e.x, e.z, b.x, b.z);
        let near = self.entities.values().filter(|b| b.id != target && tunnel_of(e.owner, b)).min_by_key(|b| (away(b), b.id));
        match near.filter(|b| away(b) * 4 < away(hole)).map(|b| b.id) {
            Some(b) => {
                self.edges.irregular.through.insert(id, target);
                b
            }
            None => target,
        }
    }

    /// One of those on their way through comes up at each hole.
    fn come_up(&mut self) {
        let mut busy: BTreeSet<EntityId> = BTreeSet::new();
        for (id, hole) in std::mem::take(&mut self.edges.irregular.through) {
            let (Some(e), Some(h)) = (self.entities.get(&id).filter(|e| e.hp > 0), self.entities.get(&hole)) else { continue };
            if e.inside == Some(garrison::TUNNEL_NETWORK) {
                if busy.insert(hole) {
                    let (dx, dz) = garrison::RING[id as usize % 8];
                    let reach = powers::radius_of(h) + 2000;
                    let (x, z) = (h.x + dx * reach / 1000, h.z + dz * reach / 1000);
                    self.place_out(id, x, z, false);
                    self.events.push(GameEvent::Exited { id, carrier: hole });
                    continue;
                }
            } else if e.order == Order::Idle {
                // It was full down there when they came.
                let door = self.entities.values().filter(|b| b.id != hole && tunnel_of(e.owner, b) && distance_sq(e.x, e.z, b.x, b.z) < 12_000 * 12_000).map(|b| b.id).next();
                let Some(target) = door else { continue };
                self.entities.get_mut(&id).expect("there").order = Order::Enter { target };
            } else if !matches!(e.order, Order::Enter { .. }) {
                continue;
            }
            self.edges.irregular.through.insert(id, hole);
        }
    }

    /// A bot's team sneaks up to the enemy's base and digs, and its army
    /// comes out there.
    fn bot_digs(&mut self, owner: usize, level: u8, def: &'static Value) {
        let (tick, l) = (self.tick, usize::from(level.min(3)));
        let mut p = self.edges.irregular.plans.remove(&owner).unwrap_or_default();
        p.men.retain(|id| self.entities.contains_key(id));
        p.sent.retain(|id| self.entities.contains_key(id));
        let lost = self.players[p.foe].defeated || p.hole.is_some_and(|h| !self.entities.contains_key(&h)) && p.sent.is_empty();
        if (!p.men.is_empty() || p.hole.is_some()) && !lost || !p.sent.is_empty() && !self.players[p.foe].defeated {
            if self.step_dig(owner, l, &mut p) {
                self.edges.irregular.plans.insert(owner, p);
                return;
            }
        }
        if p.at != (0, 0) {
            // Over, one way or another. They are the army's again.
            for id in p.men.iter().chain(&p.sent) {
                self.errand(*id, false);
            }
            p = Plan { since: tick + [150, 110, 70, 50][l] * TPS, ..Plan::default() };
        }
        if tick >= p.since {
            p.since = tick + 5 * TPS;
            if let Some(new) = self.plan_dig(owner, l, def) {
                p = new;
            }
        }
        self.edges.irregular.plans.insert(owner, p);
    }

    fn plan_dig(&mut self, owner: usize, l: usize, def: &Value) -> Option<Plan> {
        let t = self.tick as f64 / TPS as f64;
        let foe = self.bots.get(&owner)?.foe?;
        // People are left alone for as long as by any other bot.
        let from = if self.players[foe].bot.is_none() { [780.0, 660.0, 480.0, 390.0][l] } else { [480.0, 390.0, 270.0, 210.0][l] };
        if t < from || self.players[owner].credits < num(def, "cost") as i32 + 200 || !self.entities.values().any(|b| tunnel_of(owner, b)) {
            return None;
        }
        let (ox, oz) = self.bot_home(owner).map(|h| ((h.0 * 1000.0) as i32, (h.1 * 1000.0) as i32))?;
        let stance = &self.bots[&owner].stance;
        let men: Vec<EntityId> = self.entities.values().filter(|e| !e.tac.raid && !stance.contains_key(&e.id) && e.hp * 2 > e.spec.hp && distance_sq(e.x, e.z, ox, oz) < 70_000 * 70_000).map(|e| e.id).collect();
        let men: Vec<EntityId> = self.diggers(owner, &men).map(|e| e.id).take([1, 1, 2, 2][l]).collect();
        let lead = self.entities.get(men.first()?)?;
        let from = (lead.x, lead.z);
        let at = self.dig_site(owner, foe)?;
        // Not down the middle, where the armies meet.
        let (dx, dz) = (at.0 - from.0, at.1 - from.1);
        let edge = self.half_extent_milli - 12_000;
        let sides = [1, -1].map(|s| ((from.0 + dx * 55 / 100 - s * dz * 45 / 100).clamp(-edge, edge), (from.1 + dz * 55 / 100 + s * dx * 45 / 100).clamp(-edge, edge)));
        let (hx, hz) = self.bot_home(foe).map(|h| ((h.0 * 1000.0) as i32, (h.1 * 1000.0) as i32))?;
        // The side of the base they dig on.
        let via = sides.into_iter().max_by_key(|v| i64::from(at.0 - hx) * i64::from(v.0 - hx) + i64::from(at.1 - hz) * i64::from(v.1 - hz)).filter(|_| dx.abs().max(dz.abs()) > 80_000);
        let to = via.unwrap_or(at);
        self.command(owner, Command::Move { ids: men.clone(), x: to.0, z: to.1 }).ok()?;
        for id in &men {
            self.errand(*id, true);
        }
        Some(Plan { men, via, at, foe, since: self.tick, ..Plan::default() })
    }

    /// A quiet corner by the base of `foe`: buildings near, guns not.
    fn dig_site(&mut self, owner: usize, foe: usize) -> Option<(i32, i32)> {
        let team = self.players[owner].team;
        let (hx, hz) = self.bot_home(foe)?;
        let (ox, oz) = self.bot_home(owner)?;
        let gap = exact_hypot(ox - hx, oz - hz).max(1.0);
        let mut best: Option<(f64, (i32, i32))> = None;
        for k in (0..32).step_by(2) {
            for r in [52.0, 62.0, 74.0] {
                let (dx, dz) = ai::DIRS[k];
                let (x, z) = (((hx + dx * r) * 1000.0) as i32, ((hz + dz * r) * 1000.0) as i32);
                let luck = self.bot_random() * 10.0;
                if !self.in_bounds(x, z) || self.hole_spot(x, z).is_none() {
                    continue;
                }
                let near = |r: i64, ok: &dyn Fn(&Entity) -> bool| {
                    let all = self.entities.values().filter(|e| self.players[e.owner].team != team && e.inside.is_none() && distance_sq(e.x, e.z, x, z) < r * r);
                    all.filter(|e| ok(e)).count() as f64
                };
                let guns = near(34_000, &|e| e.kind == EntityKind::Building && e.spec.damage > 0 && self.explored(team, e.x, e.z));
                let men = near(26_000, &|e| e.kind == EntityKind::Unit && e.spec.damage > 0 && self.sees(team, e));
                let prey = near(34_000, &|e| e.kind == EntityKind::Building && e.spec.damage <= 0 && e.spec.cost >= 300 && self.explored(team, e.x, e.z));
                // In front of it their army stands.
                let front = ((ox - hx) * dx + (oz - hz) * dz) / gap;
                let score = luck + prey.min(4.0) * 3.0 - guns * 12.0 - men * 4.0 - (r - 52.0) * 0.2 - (front + 0.2).max(0.0) * 25.0;
                if best.is_none_or(|b| score > b.0) {
                    best = Some((score, (x, z)));
                }
            }
        }
        best.map(|b| b.1)
    }

    /// Whether the plan goes on.
    fn step_dig(&mut self, owner: usize, l: usize, p: &mut Plan) -> bool {
        let tick = self.tick;
        let waited = tick - p.since;
        let near = |g: &Game, id: &EntityId, at: (i32, i32), r: i64| g.entities.get(id).is_some_and(|e| e.inside.is_none() && distance_sq(e.x, e.z, at.0, at.1) < r * r);
        let Some(hole) = p.hole else {
            if self.edges.irregular.digs.iter().any(|d| d.men.iter().any(|m| p.men.contains(m))) {
                return true;
            }
            let mine = self.edges.irregular.holes.iter().rev().find(|h| near(self, h, p.at, 25_000) && self.entities[h].owner == owner).copied();
            if mine.is_some() {
                (p.hole, p.since) = (mine, tick);
                return true;
            }
            if let Some((x, z)) = p.via {
                if waited > 60 * TPS || p.men.iter().any(|id| near(self, id, (x, z), 14_000)) {
                    (p.via, p.since) = (None, tick);
                    self.command(owner, Command::Move { ids: p.men.clone(), x: p.at.0, z: p.at.1 }).ok();
                }
                return true;
            }
            let idle: Vec<EntityId> = p.men.iter().copied().filter(|id| self.entities[id].order == Order::Idle).collect();
            let there = p.men.iter().filter(|id| near(self, id, p.at, 9_000)).count();
            // Wherever they are at its edge and alone will do.
            let team = self.players[owner].team;
            let alone = |id: &EntityId| {
                let e = &self.entities[id];
                let foes = || self.entities.values().filter(|t| t.hp > 0 && t.inside.is_none() && self.players[t.owner].team != team);
                foes().any(|b| b.owner == p.foe && b.kind == EntityKind::Building && b.spec.cost >= 300 && !civ::is_civ(b) && distance_sq(e.x, e.z, b.x, b.z) < 45_000 * 45_000)
                    && !foes().any(|t| t.kind == EntityKind::Unit && t.spec.damage > 0 && distance_sq(e.x, e.z, t.x, t.z) < 26_000 * 26_000 && self.sees(team, t))
            };
            if there == p.men.len() || p.men.iter().any(alone) {
                let ids = p.men.clone();
                if self.command(owner, Command::Edge { ids, at: None, target: None, on: true }).is_ok() {
                    p.at = self.edges.irregular.digs.last().map_or(p.at, |d| d.at);
                }
            } else if !idle.is_empty() {
                self.command(owner, Command::Move { ids: idle, x: p.at.0, z: p.at.1 }).ok();
            }
            return waited < 150 * TPS;
        };
        let open = self.entities.contains_key(&hole);
        let calm = self.bots.get(&owner).is_some_and(|b| tick as f64 / TPS as f64 - b.danger_at > 6.0);
        let most = [5, 8, 16, 22][l];
        if open && calm && p.sent.len() < most && tick % (3 * TPS) < 15 {
            // Two thirds of who is at home, those who fit down there.
            let stance = &self.bots[&owner].stance;
            let (h, home) = (&self.entities[&hole], self.entities.values().find(|b| b.id != hole && tunnel_of(owner, b)).map(|b| (b.x, b.z)));
            let free = |e: &&Entity| {
                e.owner == owner && !e.tac.raid && !stance.contains_key(&e.id) && e.spec.damage > 0 && e.hp * 2 > e.spec.hp && home.is_some_and(|at| near(self, &e.id, at, 80_000)) && self.can_enter(e, h)
            };
            let mut ids: Vec<EntityId> = self.entities.values().filter(free).map(|e| e.id).collect();
            ids.truncate((ids.len() * 2 / 3).min(most - p.sent.len()).min(12));
            if ids.len() >= 3 && self.command(owner, Command::Enter { ids: ids.clone(), target: hole }).is_ok() {
                for id in ids {
                    self.errand(id, true);
                    p.sent.insert(id);
                }
            }
        }
        // They gather at the hole and then go for the base together.
        let out: Vec<EntityId> = p.sent.iter().copied().filter(|id| self.entities[id].inside.is_none() && !self.edges.irregular.through.contains_key(id)).collect();
        let coming = p.sent.len() - out.len();
        let ready = coming == 0 || out.len() >= most / 2 || waited > 45 * TPS;
        if ready && out.len() > 1 || !open {
            let ids: Vec<EntityId> = out.iter().chain(&p.men).copied().filter(|id| self.entities[id].order == Order::Idle).collect();
            let from = out.first().map_or(p.at, |id| (self.entities[id].x, self.entities[id].z));
            let prey = self
                .entities
                .values()
                .filter(|b| b.owner == p.foe && b.kind == EntityKind::Building && b.construction.is_none() && b.spec.cost >= 300 && !civ::is_civ(b))
                .min_by_key(|b| (distance_sq(b.x, b.z, from.0, from.1) * if b.spec.damage > 0 { 3 } else { 1 }, b.id))
                .map(|b| (b.x, b.z));
            let Some((x, z)) = prey else { return false };
            if !ids.is_empty() {
                self.command(owner, Command::AttackMove { ids, x, z }).ok();
            }
        }
        // Nobody came, or nobody is left.
        if open { !p.sent.is_empty() || waited < 60 * TPS } else { !out.is_empty() }
    }
}

/// What a hole is built as.
const HOLE: &str = "korea_tunnel";

/// A finished way down into `owner`'s tunnels.
fn tunnel_of(owner: usize, b: &Entity) -> bool {
    b.owner == owner && b.kind == EntityKind::Building && b.construction.is_none() && b.hp > 0 && garrison::key(b) == garrison::TUNNEL_NETWORK
}
