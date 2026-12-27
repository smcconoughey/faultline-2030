//! How a bot spends an attack: what it goes for, where the wave gathers
//! first, and the small raids that run beside it. Bots weigh only the
//! defences they have scouted; Easy keeps the plain "nearest building".

use super::ai::{BotMemory, Seen, Stance};
use super::levels::P;
use super::threat::strength;
use super::*;

/// Map units short of the target where a wave closes up.
pub(super) const STAGE_BACK: f64 = 48.0;

/// How long a wave waits for its slow half before going in anyway.
const STAGE_WAIT: f64 = 14.0;

/// What losing a building costs its owner, in map units a bot will walk for it.
fn worth(role: &str) -> f64 {
    match role {
        "super" => 60.0,
        "depot" | "market" | "dropzone" | "datacenter" | "cyber" | "gas" | "pit" | "uor" | "starmine" => 30.0,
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

/// Quick and cheap enough to go for supply trucks.
pub(super) fn raider(e: &Seen) -> bool {
    !e.flag("fly") && !e.flag("auton") && e.def["speed"].as_f64().is_some_and(|s| s >= 12.0) && e.cost() <= 700.0 && e.def["w"]["ag"] != false && e.hp * 10 > e.max_hp * 7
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
    /// lightly covered. An early attack goes for what stands at the edge of a
    /// base, not for its heart at `core`; one that is to `finish` somebody goes
    /// for what keeps them in the match.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn bot_objective(
        &self,
        team: u8,
        enemies: &[usize],
        only: Option<usize>,
        from: (f64, f64),
        core: Option<P>,
        finish: bool,
        shunned: &BTreeMap<EntityId, f64>,
    ) -> Option<(f64, f64, EntityId)> {
        let guns = self.scouted_guns(team, enemies);
        let lives = |e: &Entity, role: &str| self.force(e.owner)["trains"].get(role).is_some();
        self.entities
            .values()
            .filter(|e| {
                e.kind == EntityKind::Building
                    && enemies.contains(&e.owner)
                    && only.is_none_or(|q| e.owner == q)
                    && !shunned.contains_key(&e.id)
                    && !self.hidden(team, e)
            })
            .filter_map(|e| {
                let role = abilities::unit_def(e)?["role"].as_str()?;
                if role == "derrick" {
                    return None;
                }
                let p = at(e);
                if role == "hq" && core.is_some() {
                    return None;
                }
                let known = self.explored(team, e.x, e.z);
                let deep = core.map_or(0.0, |c| (45.0 - gap(p, c)).max(0.0));
                let cover = guns.iter().filter(|g| gap(**g, p) < 26.0).count().min(4) as f64;
                let value = if !finish { worth(role) } else if lives(e, role) { 60.0 } else { worth(role) * 0.4 };
                let score = gap(p, from) - if known { value } else { 0.0 } + cover * if finish { 7.0 } else { 11.0 } + deep;
                Some((score, p.0, p.1, e.id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, x, z, id)| (x, z, id))
    }

    /// The corners of the way over land from `from` toward `to`.
    pub(super) fn bot_way(&self, from: P, to: P) -> Vec<P> {
        let mut legs = vec![from];
        if let Some(terrain) = self.terrain.as_ref() {
            let grid = BuildingGrid::new(Some(terrain), &self.entities);
            let m = |p: P| ((p.0 * 1000.0) as i32, (p.1 * 1000.0) as i32);
            let path = find_path(terrain, &grid, VEHICLE_CLEARANCE, m(from), m(to), false.into());
            legs.extend(path.iter().map(|p| (f64::from(p.0) / 1000.0, f64::from(p.1) / 1000.0)));
        }
        legs
    }

    /// Where a wave walking `from` -> `to` closes up, how far it walks to get
    /// there, and the ramp top it then climbs to, if any. None when the walk is
    /// short or there is no way over land.
    pub(super) fn bot_stage(&self, from: P, to: P, back: f64) -> Option<(P, f64, Option<P>)> {
        let legs = self.bot_way(from, to);
        if gap(*legs.last()?, to) > 24.0 {
            return None;
        }
        // Up a ramp together, not one by one: the wave closes up below it.
        if let Some((at, walk, top)) = self.bot_foot(&legs) {
            return (walk > 20.0).then_some((at, walk, Some(top)));
        }
        let total: f64 = legs.windows(2).map(|w| gap(w[0], w[1])).sum();
        if total < back * 1.9 {
            return None;
        }
        let mut left = total - back;
        for w in legs.windows(2) {
            let len = gap(w[0], w[1]);
            if len >= left && len > 0.0 {
                let k = left / len;
                return Some(((w[0].0 + (w[1].0 - w[0].0) * k, w[0].1 + (w[1].1 - w[0].1) * k), total - back, None));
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
        legs.extend(find_path(terrain, &grid, VEHICLE_CLEARANCE, m(from), m(to), false.into()).iter().map(|p| (f64::from(p.0) / 1000.0, f64::from(p.1) / 1000.0)));
        if legs.last().is_none_or(|&l| gap(l, to) > 24.0) {
            return gap(from, to) * 1.3;
        }
        legs.windows(2).map(|w| gap(w[0], w[1])).sum()
    }

    /// Which sites soldiers can walk to from `home`.
    pub(super) fn bot_walks(&self, home: (i32, i32)) -> BTreeMap<u32, bool> {
        let grid = BuildingGrid::new(self.terrain.as_ref(), &self.entities);
        let walks = |o: &Objective| self.terrain.as_ref().is_none_or(|t| ways::joined(t, &grid, t.world_cell(home.0, home.1), t.world_cell(o.x, o.z), true.into()));
        self.objectives.iter().map(|o| (o.id, walks(o))).collect()
    }

    /// Whether the wave still closes up at its staging point. Sends idle
    /// stragglers there; false once most are in, or time is up.
    pub(super) fn bot_staging(&mut self, owner: usize, a: &mut BotMemory, attackers: &[&Seen], t: f64) -> bool {
        let Some((x, z, until)) = a.stage else {
            return false;
        };
        // Part of it may close up below another ramp.
        let aside = a.flank_at.unwrap_or((x, z));
        let goes = |e: &Seen| if a.flank.contains(&e.id) { aside } else { (x, z) };
        let near = |e: &Seen| gap((e.x, e.z), goes(e)) < 17.0;
        let here = attackers.iter().filter(|e| near(e)).count();
        if t > until || here * 5 >= attackers.len() * 4 {
            a.stage = None;
            if a.crest.is_some() {
                // Armour and aircraft lead the way up, the rest is right behind.
                let lead = attackers.iter().filter(|e| e.leads()).count();
                a.surge = if lead >= 2 { t + 1.5 } else { t };
                a.regroup_at = t + 40.0;
            } else if self.players[owner].bot.is_some_and(|l| l >= 2) && attackers.iter().filter(|e| e.leads()).count() >= 2 {
                // On open ground the armour draws the first shots as well.
                a.surge = t + 1.5;
            }
            return false;
        }
        for spot in [(x, z), aside] {
            let ids: Vec<EntityId> = attackers.iter().filter(|e| e.idle() && !near(e) && goes(e) == spot).map(|e| e.id).collect();
            if !ids.is_empty() {
                let _ = self.command(owner, Command::AttackMove { ids, x: (spot.0 * 1000.0) as i32, z: (spot.1 * 1000.0) as i32 });
            }
            if aside == (x, z) {
                break;
            }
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
        a.crest = None;
        a.flank.clear();
        a.flank_at = None;
        // Out of reach of whoever stands in front of the base.
        let back = if self.players[owner].bot.is_some_and(|l| l >= 2) { STAGE_BACK * 1.5 } else { STAGE_BACK };
        let Some(((x, z), mut walk, crest)) = self.bot_stage(from, to, back) else {
            return;
        };
        a.crest = crest;
        // Now and then a big wave goes up two ramps at once, the quick ones round
        // the far side.
        if let Some(top) = crest.filter(|_| ground.len() >= 10 && self.players[owner].bot.is_some_and(|l| l >= 2)) {
            if let Some(spot) = self.bot_other_way(from, to, top).filter(|_| self.bot_random() < 0.35) {
                let mut quick = ground.clone();
                let speed = |e: &Seen| e.def["speed"].as_f64().unwrap_or(6.0);
                quick.sort_by(|p, q| speed(q).total_cmp(&speed(p)).then(p.id.cmp(&q.id)));
                a.flank = quick.iter().take(ground.len() * 2 / 5).map(|e| e.id).collect();
                a.flank_at = Some(spot);
                walk = walk.max(self.bot_march(from, spot));
            }
        }
        let slowest = ground
            .iter()
            .map(|e| e.def["speed"].as_f64().unwrap_or(6.0))
            .fold(20.0, f64::min)
            .max(4.0);
        // Later on a big wave comes from two sides on open ground as well.
        if crest.is_none() && ground.len() >= 12 && self.players[owner].bot.is_some_and(|l| l >= 2 && t > super::threat::late(l)) {
            let turn = if self.bot_random() < 0.5 { 1.2_f64 } else { -1.2 };
            // cos and sin of 1.2, the turn's sign on the sine.
            let (c, s, (dx, dz)) = (0.362_36, 0.932_04_f64.copysign(turn), (x - to.0, z - to.1));
            let spot = self.clear_spot(((to.0 + dx * c - dz * s) * 1000.0) as i32, ((to.1 + dx * s + dz * c) * 1000.0) as i32, false);
            let spot = (f64::from(spot.0) / 1000.0, f64::from(spot.1) / 1000.0);
            let way = self.bot_way(from, spot);
            let long: f64 = way.windows(2).map(|w| gap(w[0], w[1])).sum();
            if gap(way[way.len() - 1], spot) < 8.0 && long < walk * 1.7 {
                let mut quick = ground.clone();
                let speed = |e: &Seen| e.def["speed"].as_f64().unwrap_or(6.0);
                quick.sort_by(|p, q| speed(q).total_cmp(&speed(p)).then(p.id.cmp(&q.id)));
                a.flank = quick.iter().take(ground.len() * 2 / 5).map(|e| e.id).collect();
                a.flank_at = Some(spot);
                walk = walk.max(long * 0.8);
            }
        }
        a.stage = Some((x, z, t + walk / slowest + STAGE_WAIT));
        let (aside, ids): (Vec<EntityId>, Vec<EntityId>) = attackers.iter().filter(|e| !e.targeting()).map(|e| e.id).partition(|id| a.flank.contains(id));
        for (ids, spot) in [(ids, (x, z)), (aside, a.flank_at.unwrap_or((x, z)))] {
            if !ids.is_empty() {
                let _ = self.command(owner, Command::AttackMove { ids, x: (spot.0 * 1000.0) as i32, z: (spot.1 * 1000.0) as i32 });
            }
        }
    }

    /// Long-range squads on the rim of the own base and on free overlooks. They
    /// stay out of the waves, and leave when it gets too hot out there.
    pub(super) fn bot_hold(&mut self, owner: usize, level: u8, a: &mut BotMemory, army: &[&Seen], base: P, foe_home: P, t: f64) {
        if level == 0 || self.ramps().is_empty() {
            return;
        }
        if a.perches.is_none() {
            a.perches = Some(self.bot_perches(base, foe_home));
        }
        let sharp = level >= 2;
        let mut perches = a.perches.clone().unwrap_or_default();
        if !sharp {
            perches.truncate(2);
        }
        let team = self.players[owner].team;
        // Whoever fell out there is not replaced at once.
        let stance = &a.stance;
        let held = a.posts.len();
        a.posts.retain(|id, _| stance.get(id) == Some(&Stance::Hold));
        if a.posts.len() < held {
            a.perch_at = a.perch_at.max(t + 60.0);
        }
        let foes: Vec<(P, f64)> = self
            .entities
            .values()
            .filter(|e| self.players[e.owner].team != team && e.spec.damage > 0 && self.sees(team, e))
            .map(|e| (at(e), f64::from(e.spec.cost)))
            .collect();
        let threat = |p: P| foes.iter().filter(|f| gap(f.0, p) < 36.0).map(|f| f.1).sum::<f64>();
        let milli = |p: P| ((p.0 * 1000.0) as i32, (p.1 * 1000.0) as i32);
        let back = a.gather.unwrap_or(base);
        for (i, perch) in perches.iter().enumerate() {
            let squad: Vec<(&Seen, P)> = army.iter().filter_map(|e| a.posts.get(&e.id).filter(|p| p.0 == i).map(|p| (*e, (p.1, p.2)))).collect();
            let worth: f64 = squad.iter().map(|(e, _)| e.cost() * f64::from(e.hp) / f64::from(e.max_hp.max(1))).sum();
            let lost = !perch.home && threat(perch.at) > worth * 2.5;
            for (e, post) in squad {
                let hurt = e.hp * 100 < e.max_hp * 35;
                if hurt || lost {
                    a.posts.remove(&e.id);
                    if hurt {
                        a.stance.insert(e.id, Stance::Fall);
                    } else {
                        a.stance.remove(&e.id);
                        a.perch_at = t + 120.0;
                    }
                    let (x, z) = milli(back);
                    let _ = self.command(owner, Command::Move { ids: vec![e.id], x, z });
                } else if e.idle() && gap((e.x, e.z), post) > 5.0 {
                    let (x, z) = milli(post);
                    let _ = self.command(owner, Command::AttackMove { ids: vec![e.id], x, z });
                }
            }
        }
        if t < a.perch_at.max(150.0) {
            return;
        }
        let long = |e: &Seen| {
            let w = &e.def["w"];
            let tag = |k: &str| e.def["tags"].as_array().is_some_and(|l| l.iter().any(|v| v == k));
            let reach = w["range"].as_f64().unwrap_or(0.0);
            (22.0..90.0).contains(&reach) && w["ag"] != false && (tag("arty") || tag("at") || e.flag("ghillie"))
        };
        let most = (army.len() / 3).min(if sharp { 7 } else { 4 });
        for (i, perch) in perches.iter().enumerate() {
            let have = a.posts.values().filter(|p| p.0 == i).count();
            let room = (if sharp { 3usize } else { 2 }).saturating_sub(have).min(most.saturating_sub(a.posts.len()));
            if room == 0 || !perch.home && threat(perch.at) > 0.0 {
                continue;
            }
            let mut squad: Vec<&Seen> = army
                .iter()
                .copied()
                .filter(|e| !a.stance.contains_key(&e.id) && !e.flag("fly") && !e.flag("auton") && !e.targeting() && e.hp * 10 > e.max_hp * 6 && long(e))
                .collect();
            squad.sort_by(|p, q| gap((p.x, p.z), perch.at).total_cmp(&gap((q.x, q.z), perch.at)).then(p.id.cmp(&q.id)));
            squad.truncate(room);
            // Nobody goes out there alone.
            if !perch.home && have + squad.len() < 2 {
                continue;
            }
            for (k, e) in squad.into_iter().enumerate() {
                let k = have + k;
                let side = 5.0 * k.div_ceil(2) as f64 * if k % 2 == 0 { 1.0 } else { -1.0 };
                let deep = if e.def["w"]["minRange"].as_f64().is_some_and(|r| r > 0.0) { 9.0 } else { 1.5 };
                let p = (perch.at.0 - perch.out.0 * deep - perch.out.1 * side, perch.at.1 - perch.out.1 * deep + perch.out.0 * side);
                let (x, z) = milli(p);
                let (x, z) = self.clear_spot(x, z, true);
                let p = (f64::from(x) / 1000.0, f64::from(z) / 1000.0);
                let p = if self.same_level(p, perch.at) && self.off_ramps(p, 1.0) { p } else { perch.at };
                a.stance.insert(e.id, Stance::Hold);
                a.posts.insert(e.id, (i, p.0, p.1));
                let (x, z) = milli(p);
                let _ = self.command(owner, Command::AttackMove { ids: vec![e.id], x, z });
            }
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
                (gap(p, home) < 85.0 && gap(p, base) < 420.0).then_some(p)
            })
            .min_by(|p, q| gap(*p, base).total_cmp(&gap(*q, base)));
        let Some(p) = call else { return };
        let foes: f64 = self
            .entities
            .values()
            .filter(|e| e.kind == EntityKind::Unit && e.spec.damage > 0 && self.players[e.owner].team != team && gap(at(e), p) < 45.0 && self.sees(team, e))
            .map(|e| f64::from(e.spec.cost))
            .sum();
        if foes < 600.0 {
            return;
        }
        // Enough to turn it, and somebody stays here.
        let mut home: Vec<&Seen> = army.iter().copied().filter(|e| !a.stance.contains_key(&e.id)).collect();
        home.sort_by(|p, q| q.def["speed"].as_f64().unwrap_or(6.0).total_cmp(&p.def["speed"].as_f64().unwrap_or(6.0)).then(p.id.cmp(&q.id)));
        home.truncate(home.len() * 7 / 10);
        let mut sum = 0.0;
        home.retain(|e| {
            let more = sum < foes * 1.6;
            sum += e.cost();
            more
        });
        let ids: Vec<EntityId> = home.iter().filter(|e| !e.targeting() && gap((e.x, e.z), p) > 15.0).map(|e| e.id).collect();
        if home.len() < 3 || ids.is_empty() {
            return;
        }
        a.help_at = t + 12.0;
        let _ = self.command(owner, Command::AttackMove { ids, x: (p.0 * 1000.0) as i32, z: (p.1 * 1000.0) as i32 });
    }

    /// A few fast vehicles go for the least guarded supply depot, shoot up
    /// the haulers there and run home when hurt.
    pub(super) fn bot_raid(&mut self, owner: usize, level: u8, a: &mut BotMemory, army: &[&Seen], foe: usize, base: (f64, f64), two: bool, t: f64) {
        let team = self.players[owner].team;
        let out: Vec<&Seen> = army.iter().copied().filter(|e| a.stance.get(&e.id) == Some(&Stance::Raid)).collect();
        let go = |g: &mut Game, ids: Vec<EntityId>, p: (f64, f64), fight: bool| {
            let (x, z) = ((p.0 * 1000.0) as i32, (p.1 * 1000.0) as i32);
            let _ = g.command(owner, if fight { Command::AttackMove { ids, x, z } } else { Command::Move { ids, x, z } });
        };
        // A truck or two is enough.
        let score = a.raid_foe.and_then(|q| self.players[q].hurt_by.get(&owner)).copied().unwrap_or(0) - a.raid_score;
        let mut enough = t < super::threat::late(level) && score as f64 > a.front.map_or(1100.0, |f| (f * 0.8).max(1100.0));
        enough |= a.raid_foe.is_some_and(|q| self.trucks_safe(q));
        if let Some(f) = a.front.filter(|_| !out.is_empty()) {
            let (ours, theirs) = self.bot_odds(team, &out);
            enough |= theirs > ours * 1.6 || out.iter().map(|e| e.cost()).sum::<f64>() < f * 0.5;
        }
        for e in &out {
            if e.hp * 100 < e.max_hp * 45 || t > a.raid_until || enough {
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
                        && self.players[v.owner].team != team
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
        // A side that has long been left in peace gets a visit from whoever is
        // free, and does not wait for this bot's next turn.
        let lonely = self.bot_home(foe).is_some_and(|h| self.lonely(foe, base, h, t));
        if lonely && a.raid_until > 0.0 {
            a.raid_next = a.raid_next.min(a.raid_until + 20.0);
        }
        // Those who go unseen in the dark don't let it pass.
        let sneaks = |e: &Seen| e.def["id"].as_str().is_some_and(|id| super::theater::sneaks(id) > 0);
        let dark = self.theater.live() && self.theater.cover(self.tick) && matches!(self.players[owner].faction, Faction::Ashfall | Faction::Korea);
        if dark && a.raid_until > 0.0 {
            a.raid_next = a.raid_next.min(a.raid_until + 35.0);
        }
        if !out.is_empty() || t < a.raid_next || t - a.danger_at < 8.0 || self.trucks_safe(foe) || !self.calm_at(owner, a, foe, level, t) {
            return;
        }
        let (every, first) = [(0.0, 0.0), (150.0, 270.0), (90.0, 225.0), (75.0, 205.0)][usize::from(level.min(3))];
        if a.raid_next == 0.0 {
            a.raid_next = first + self.bot_random() * 25.0;
            return;
        }
        // The quickest there are: two or three at first, more later on.
        let mut fast: Vec<&Seen> = army
            .iter()
            .copied()
            .filter(|e| !a.stance.contains_key(&e.id) && !e.targeting() && (raider(e) || dark && sneaks(e) && e.cost() <= 700.0 && e.def["w"]["ag"] != false && !e.def["w"]["minRange"].is_number() || (two || lonely || t < 600.0) && !e.flag("fly") && !e.flag("auton") && (two || lonely && t > 600.0 || e.cost() <= 1200.0) && e.def["w"].is_object() && !e.def["w"]["minRange"].is_number() && e.def["w"]["ag"] != false && e.hp * 10 > e.max_hp * 7))
            .collect();
        fast.sort_by(|p, q| q.def["speed"].as_f64().unwrap_or(6.0).total_cmp(&p.def["speed"].as_f64().unwrap_or(6.0)).then(p.id.cmp(&q.id)));
        let most = if t > super::threat::late(level) { 6 } else if level < 2 || t < 330.0 { 3 } else { 4 };
        if two {
            // As much as half of what they have, and most of the army stays.
            let free: f64 = army.iter().filter(|e| !a.stance.contains_key(&e.id)).map(|e| strength(e)).sum();
            let room = (self.bot_match(a, foe) * 0.5).max(2500.0).min(free * 0.4);
            let mut sum = 0.0;
            fast.retain(|e| {
                let more = sum < room;
                sum += strength(e);
                more
            });
        } else if lonely && t > 600.0 {
            // Enough to be taken seriously.
            let room = (self.bot_match(a, foe) * 0.3).clamp(1800.0, 5000.0);
            let mut sum = 0.0;
            fast.retain(|e| {
                let more = sum < room;
                sum += strength(e);
                more
            });
        } else {
            fast.truncate(most.min(army.len() / 2));
        }
        if fast.len() < 2 {
            return;
        }
        // The trucks, or what stands furthest out with the fewest guns by it.
        let mut guns = self.scouted_guns(team, &[foe]);
        if dark {
            // Nor where somebody keeps watch.
            guns.extend(
                self.entities
                    .values()
                    .filter(|e| e.kind == EntityKind::Building && e.owner == foe && e.spec.damage <= 0 && e.construction.is_none() && self.explored(team, e.x, e.z))
                    .filter(|e| abilities::unit_def(e).is_some_and(|d| d["det"].as_f64().is_some_and(|r| r > 0.0)))
                    .map(at),
            );
        }
        let home = self.bot_home(foe).unwrap_or(base);
        // The second front is not where the first one is.
        let taken = |p: P| a.target.filter(|_| two).is_some_and(|w| gap(w, p) < 55.0);
        // Until minute eight a raid hurts at the edges: a truck on its way, a
        // site, a building away from the base. It leaves the headquarters alone.
        let gentle = t < super::threat::GENTLE;
        let outlying = |p: P| gap(p, home) > 45.0;
        let trucks = self.entities.values().filter(|e| gentle && e.owner == foe && super::threat::truck(e)).map(at).filter(|&p| outlying(p)).map(|p| (gap(p, base) * 0.6 - 60.0, p));
        let sites = self.objectives.iter().filter(|o| (two || gentle) && o.owner == Some(foe)).map(|o| (f64::from(o.x) / 1000.0, f64::from(o.z) / 1000.0)).filter(|&p| !taken(p)).map(|p| {
            let cover = guns.iter().filter(|g| gap(**g, p) < 28.0).count() as f64;
            (cover * 25.0 + gap(p, base) * 0.6 - gap(p, home).min(80.0) * 0.5 - 15.0, p)
        });
        let prize = self
            .entities
            .values()
            .filter(|e| e.kind == EntityKind::Building && e.owner == foe && e.spec.damage <= 0 && e.spec.cost >= 300)
            .filter_map(|e| {
                let p = at(e);
                let role = abilities::unit_def(e)?["role"].as_str()?;
                if gentle && role == "hq" {
                    return None;
                }
                let cover = guns.iter().filter(|g| gap(**g, p) < 28.0).count() as f64;
                Some((if gentle && outlying(p) { -40.0 } else { 0.0 } + cover * 25.0 + gap(p, base) * 0.6 - gap(p, home).min(80.0) * 0.5 - if role == "depot" { 30.0 } else { 0.0 } + if taken(p) { 80.0 } else { 0.0 }, p))
            })
            .chain(sites)
            .chain(trucks)
            .min_by(|p, q| p.0.total_cmp(&q.0));
        let Some((_, p)) = prize else {
            a.raid_next = t + 20.0;
            return;
        };
        let way = self.bot_march(base, p) / fast.iter().map(|e| e.def["speed"].as_f64().unwrap_or(6.0)).fold(20.0, f64::min).max(4.0);
        // Nobody is raided during the opening.
        if t + way < super::threat::OPENING {
            a.raid_next = super::threat::OPENING + self.bot_random() * 35.0 - way;
            return;
        }
        a.raid_next = t + way + every * (0.8 + self.bot_random() * 0.4);
        a.raid_until = t + way + if two || t > super::threat::late(level) { 60.0 } else { 35.0 };
        a.raid_at = Some(p);
        self.players[foe].called_at = self.tick;
        a.raid_foe = Some(foe);
        a.front = two.then(|| fast.iter().map(|e| e.cost()).sum());
        a.raid_score = self.players[foe].hurt_by.get(&owner).copied().unwrap_or(0);
        let fast: Vec<EntityId> = fast.iter().map(|e| e.id).collect();
        for id in &fast {
            a.stance.insert(*id, Stance::Raid);
        }
        go(self, fast, p, true);
    }
}
