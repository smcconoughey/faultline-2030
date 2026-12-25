//! How a bot spends an attack: what it goes for, where the wave gathers
//! first, and the small raids that run beside it. Bots weigh only the
//! defences they have scouted; Easy keeps the plain "nearest building".

use super::ai::{BotMemory, Seen, Stance};
use super::*;

/// Map units short of the target where a wave closes up.
const STAGE_BACK: f64 = 48.0;

/// How long a wave waits for its slow half before going in anyway.
const STAGE_WAIT: f64 = 14.0;

/// What losing a building costs its owner, in map units a bot will walk for it.
fn worth(role: &str) -> f64 {
    match role {
        "super" => 60.0,
        "depot" | "market" | "dropzone" | "datacenter" | "cyber" | "gas" | "pit" | "uor" => 30.0,
        "power" | "factory" | "heavy" => 26.0,
        "airfield" | "tech" | "intel" => 20.0,
        "barracks" | "hq" => 12.0,
        _ => 0.0,
    }
}

fn at(e: &Entity) -> (f64, f64) {
    (f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0)
}

fn gap(a: (f64, f64), b: (f64, f64)) -> f64 {
    exact_hypot(a.0 - b.0, a.1 - b.1)
}

/// How well a unit's weapons suit the enemy army seen so far (1 = average).
pub(super) fn counters(def: &serde_json::Value, seen: &[f64; 4]) -> f64 {
    let total: f64 = seen.iter().sum();
    if total < 1500.0 {
        return 1.0;
    }
    let classes = [UnitClass::Infantry, UnitClass::LightVehicle, UnitClass::HeavyVehicle, UnitClass::Aircraft];
    let fit: f64 = classes
        .iter()
        .zip(seen)
        .map(|(class, worth)| {
            let best = ["w", "w2"]
                .iter()
                .filter_map(|k| {
                    let w = &def[*k];
                    let hits = if *class == UnitClass::Aircraft { w["aa"] == true } else { w["ag"] != false };
                    let kind = DamageKind::from_catalog(w["type"].as_str()?)?;
                    Some(if hits { f64::from(damage_multiplier_milli(kind, *class)) / 1000.0 } else { 0.0 })
                })
                .fold(0.0, f64::max);
            best * worth / total
        })
        .sum();
    (0.5 + fit * 0.7).clamp(0.55, 1.6)
}

impl Game {
    /// Keep a fading picture of the enemy army from what is in sight.
    pub(super) fn bot_watch(&self, team: u8, a: &mut BotMemory) {
        let mut now = [0.0; 4];
        for e in self.entities.values() {
            if e.kind != EntityKind::Unit || e.spec.damage <= 0 || self.players[e.owner].team == team || !self.sees(team, e) {
                continue;
            }
            let i = match e.spec.class {
                UnitClass::Infantry => 0,
                UnitClass::LightVehicle => 1,
                UnitClass::HeavyVehicle => 2,
                UnitClass::Aircraft => 3,
                UnitClass::Building => continue,
            };
            now[i] += abilities::unit_def(e).and_then(|d| d["cost"].as_f64()).unwrap_or(0.0);
        }
        for (old, new) in a.seen_army.iter_mut().zip(now) {
            *old = (*old * 0.996).max(new);
        }
    }

    /// Armed enemy buildings `team` has scouted.
    fn scouted_guns(&self, team: u8, enemies: &[usize]) -> Vec<(f64, f64)> {
        self.entities
            .values()
            .filter(|e| {
                e.kind == EntityKind::Building
                    && enemies.contains(&e.owner)
                    && e.spec.damage > 0
                    && e.construction.is_none()
                    && self.explored(team, e.x, e.z)
            })
            .map(at)
            .collect()
    }

    /// The building a wave at `from` should break next: near, valuable and
    /// lightly covered.
    pub(super) fn bot_objective(
        &self,
        team: u8,
        enemies: &[usize],
        only: Option<usize>,
        from: (f64, f64),
    ) -> Option<(f64, f64, EntityId)> {
        let guns = self.scouted_guns(team, enemies);
        self.entities
            .values()
            .filter(|e| {
                e.kind == EntityKind::Building
                    && enemies.contains(&e.owner)
                    && only.is_none_or(|q| e.owner == q)
            })
            .filter_map(|e| {
                let role = abilities::unit_def(e)?["role"].as_str()?;
                if role == "derrick" {
                    return None;
                }
                let p = at(e);
                let known = self.explored(team, e.x, e.z);
                let cover = guns.iter().filter(|g| gap(**g, p) < 26.0).count().min(4) as f64;
                let score = gap(p, from) - if known { worth(role) } else { 0.0 } + cover * 11.0;
                Some((score, p.0, p.1, e.id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, x, z, id)| (x, z, id))
    }

    /// Where a wave walking `from` -> `to` closes up, and how far it walks to
    /// get there. None when the walk is short or there is no way over land.
    pub(super) fn bot_stage(&self, from: (f64, f64), to: (f64, f64)) -> Option<(f64, f64, f64)> {
        let terrain = self.terrain.as_ref()?;
        let grid = BuildingGrid::new(Some(terrain), &self.entities);
        let m = |p: (f64, f64)| ((p.0 * 1000.0) as i32, (p.1 * 1000.0) as i32);
        let path = find_path(terrain, &grid, VEHICLE_CLEARANCE, m(from), m(to), false);
        let mut legs = vec![from];
        legs.extend(path.iter().map(|p| (f64::from(p.0) / 1000.0, f64::from(p.1) / 1000.0)));
        if gap(*legs.last()?, to) > 24.0 {
            return None;
        }
        // Up a ramp together, not one by one: the wave closes up below it.
        if let Some(foot) = self.bot_foot(&legs) {
            return (foot.2 > 20.0).then_some(foot);
        }
        let total: f64 = legs.windows(2).map(|w| gap(w[0], w[1])).sum();
        if total < STAGE_BACK * 1.9 {
            return None;
        }
        let mut left = total - STAGE_BACK;
        for w in legs.windows(2) {
            let len = gap(w[0], w[1]);
            if len >= left && len > 0.0 {
                let k = left / len;
                return Some((w[0].0 + (w[1].0 - w[0].0) * k, w[0].1 + (w[1].1 - w[0].1) * k, total - STAGE_BACK));
            }
            left -= len;
        }
        None
    }

    /// How far an army has to go from `from` to `to`: by road where there is a
    /// way over land, a little more than the crow flies where there is not.
    pub(super) fn bot_march(&self, from: (f64, f64), to: (f64, f64)) -> f64 {
        let Some(terrain) = self.terrain.as_ref() else { return gap(from, to) };
        let grid = BuildingGrid::new(Some(terrain), &self.entities);
        let m = |p: (f64, f64)| ((p.0 * 1000.0) as i32, (p.1 * 1000.0) as i32);
        let mut legs = vec![from];
        legs.extend(find_path(terrain, &grid, VEHICLE_CLEARANCE, m(from), m(to), false).iter().map(|p| (f64::from(p.0) / 1000.0, f64::from(p.1) / 1000.0)));
        if legs.last().is_none_or(|&l| gap(l, to) > 24.0) {
            return gap(from, to) * 1.3;
        }
        legs.windows(2).map(|w| gap(w[0], w[1])).sum()
    }

    /// Which sites soldiers can walk to from `home`.
    pub(super) fn bot_walks(&self, home: (i32, i32)) -> BTreeMap<u32, bool> {
        let grid = BuildingGrid::new(self.terrain.as_ref(), &self.entities);
        let walks = |o: &Objective| self.terrain.as_ref().is_none_or(|t| ways::joined(t, &grid, t.world_cell(home.0, home.1), t.world_cell(o.x, o.z), true));
        self.objectives.iter().map(|o| (o.id, walks(o))).collect()
    }

    /// Whether the wave still closes up at its staging point. Sends idle
    /// stragglers there; false once most are in, or time is up.
    pub(super) fn bot_staging(&mut self, owner: usize, a: &mut BotMemory, attackers: &[&Seen], t: f64) -> bool {
        let Some((x, z, until)) = a.stage else {
            return false;
        };
        let near = |e: &Seen| gap((e.x, e.z), (x, z)) < 17.0;
        let here = attackers.iter().filter(|e| near(e)).count();
        if t > until || here * 5 >= attackers.len() * 4 {
            a.stage = None;
            return false;
        }
        let ids: Vec<EntityId> = attackers.iter().filter(|e| e.idle() && !near(e)).map(|e| e.id).collect();
        if !ids.is_empty() {
            let _ = self.command(owner, Command::AttackMove { ids, x: (x * 1000.0) as i32, z: (z * 1000.0) as i32 });
        }
        true
    }

    /// Start closing up a wave that has far to go.
    pub(super) fn bot_muster(&mut self, owner: usize, a: &mut BotMemory, attackers: &[&Seen], to: (f64, f64), t: f64) {
        let ground: Vec<&&Seen> = attackers.iter().filter(|e| !e.flag("fly")).collect();
        if ground.len() < 4 {
            return;
        }
        let n = ground.len() as f64;
        let from = (ground.iter().map(|e| e.x).sum::<f64>() / n, ground.iter().map(|e| e.z).sum::<f64>() / n);
        let Some((x, z, walk)) = self.bot_stage(from, to) else {
            return;
        };
        let slowest = ground
            .iter()
            .map(|e| e.def["speed"].as_f64().unwrap_or(6.0))
            .fold(20.0, f64::min)
            .max(4.0);
        a.stage = Some((x, z, t + walk / slowest + STAGE_WAIT));
        let ids: Vec<EntityId> = attackers.iter().filter(|e| !e.targeting()).map(|e| e.id).collect();
        if !ids.is_empty() {
            let _ = self.command(owner, Command::AttackMove { ids, x: (x * 1000.0) as i32, z: (z * 1000.0) as i32 });
        }
    }

    /// An ally's base is under attack and ours is quiet: the home army goes.
    pub(super) fn bot_help(&mut self, owner: usize, a: &mut BotMemory, army: &[&Seen], base: (f64, f64), t: f64) {
        if t < a.help_at {
            return;
        }
        let team = self.players[owner].team;
        let call = (0..self.players.len())
            .filter(|&q| q != owner && self.players[q].team == team && !self.players[q].defeated)
            .filter_map(|q| {
                let al = self.players[q].alert.filter(|al| self.tick.saturating_sub(al.tick) < 5 * u64::from(TICKS_PER_SECOND))?;
                let p = (f64::from(al.x) / 1000.0, f64::from(al.z) / 1000.0);
                let home = self.bot_home(q)?;
                (gap(p, home) < 55.0 && gap(p, base) < 220.0).then_some(p)
            })
            .min_by(|p, q| gap(*p, base).total_cmp(&gap(*q, base)));
        let Some(p) = call else { return };
        let ids: Vec<EntityId> = army
            .iter()
            .filter(|e| !a.stance.contains_key(&e.id) && !e.targeting() && gap((e.x, e.z), p) > 15.0)
            .map(|e| e.id)
            .collect();
        if ids.len() < 4 {
            return;
        }
        a.help_at = t + 12.0;
        let _ = self.command(owner, Command::AttackMove { ids, x: (p.0 * 1000.0) as i32, z: (p.1 * 1000.0) as i32 });
    }

    /// A few fast vehicles go for the least guarded supply depot, shoot up
    /// the haulers there and run home when hurt.
    pub(super) fn bot_raid(&mut self, owner: usize, level: u8, a: &mut BotMemory, army: &[&Seen], enemies: &[usize], base: (f64, f64), t: f64) {
        let team = self.players[owner].team;
        let out: Vec<&Seen> = army.iter().copied().filter(|e| a.stance.get(&e.id) == Some(&Stance::Raid)).collect();
        let go = |g: &mut Game, ids: Vec<EntityId>, p: (f64, f64), fight: bool| {
            let (x, z) = ((p.0 * 1000.0) as i32, (p.1 * 1000.0) as i32);
            let _ = g.command(owner, if fight { Command::AttackMove { ids, x, z } } else { Command::Move { ids, x, z } });
        };
        for e in &out {
            if e.hp * 100 < e.max_hp * 45 || t > a.raid_until {
                a.stance.insert(e.id, Stance::Fall);
                go(self, vec![e.id], base, false);
                continue;
            }
            // Haulers first, whatever else is shooting.
            let prey = self
                .entities
                .values()
                .filter(|v| {
                    v.kind == EntityKind::Unit
                        && enemies.contains(&v.owner)
                        && abilities::unit_def(v).is_some_and(|d| d["role"] == "hauler")
                        && gap(at(v), (e.x, e.z)) < 30.0
                        && self.sees(team, v)
                })
                .min_by(|p, q| gap(at(p), (e.x, e.z)).total_cmp(&gap(at(q), (e.x, e.z))))
                .map(|v| v.id);
            match prey {
                Some(target) if e.order != (Order::Attack { target }) && !e.targeting() => {
                    let _ = self.command(owner, Command::Attack { ids: vec![e.id], target });
                }
                None if e.idle() => {
                    if let Some(p) = a.raid_at {
                        if gap(p, (e.x, e.z)) > 14.0 {
                            go(self, vec![e.id], p, true);
                        }
                    }
                }
                _ => {}
            }
        }
        if !out.is_empty() || t < a.raid_next {
            return;
        }
        let every = if level >= 2 { 110.0 } else { 170.0 };
        if a.raid_next == 0.0 {
            a.raid_next = every * (1.3 + self.bot_random());
            return;
        }
        let fast: Vec<EntityId> = army
            .iter()
            .filter(|e| {
                !a.stance.contains_key(&e.id)
                    && !e.flag("fly")
                    && !e.flag("auton")
                    && e.def["speed"].as_f64().is_some_and(|s| s >= 12.0)
                    && e.cost() <= 700.0
                    && e.def["w"]["ag"] != false
                    && e.hp * 10 > e.max_hp * 7
                    && !e.targeting()
            })
            .map(|e| e.id)
            .take(if level >= 2 { 4 } else { 3 })
            .collect();
        if fast.len() < 2 {
            return;
        }
        let guns = self.scouted_guns(team, enemies);
        let prize = self
            .entities
            .values()
            .filter(|e| {
                e.kind == EntityKind::Building
                    && enemies.contains(&e.owner)
                    && self.explored(team, e.x, e.z)
                    && abilities::unit_def(e).is_some_and(|d| d["role"] == "depot")
            })
            .map(|e| {
                let p = at(e);
                (guns.iter().filter(|g| gap(**g, p) < 28.0).count(), gap(p, base), p)
            })
            .min_by(|p, q| p.0.cmp(&q.0).then(p.1.total_cmp(&q.1)));
        let Some((_, _, p)) = prize.filter(|p| p.0 < 3) else {
            a.raid_next = t + 20.0;
            return;
        };
        a.raid_next = t + every * (0.8 + self.bot_random() * 0.5);
        a.raid_until = t + 75.0;
        a.raid_at = Some(p);
        for id in &fast {
            a.stance.insert(*id, Stance::Raid);
        }
        go(self, fast, p, true);
    }
}
