//! Weapon side effects and unit auras that were still missing from the
//! port, from `hurt()`, `shoot()`, `nade()`, `siphon()`, `subvert()`,
//! `updHack()` and `updAuras()` in sim.js:
//!
//! - HJ-12 crew shock (`w.shock`): a hit vehicle can't fire for a moment.
//! - Msta suppression (`w.pin`): shelled infantry are pinned down.
//! - TOS thermobaric (`w.flush`) and Raider grenades: hits on a garrison or
//!   a carrier also hurt the units inside.
//! - Ashfall mortar flares (`w.flare`): where a shell lands is revealed.
//! - Cyber specialist: siphon (`w.steal`) credits from a building it shuts
//!   down, take the building over by holding the link (`hack` seconds),
//!   and now and then subvert (`subv`) an enemy unit nearby.
//! - Guardian laser heat (`ramp`): +15% per shot in a row on one target.
//! - Raider grenade (`nade`): every 14 s, a lobbed grenade at infantry or a
//!   held building within 10 m.
//! - Auras: engineer cover (`fort`), command vehicle (`aura`), TLS jammer
//!   (`jam`), jammer van concealment (`cloak`) and link spoofing (`spoof`).

use super::abilities::unit_def;
use super::powers::hypot;
use super::rounds::Round;
use super::*;

const NADE_CD: u64 = 14;
const NADE_DMG: i32 = 45;
const NADE_SPLASH: i32 = 3500;

fn num(d: &serde_json::Value, key: &str) -> f64 {
    d[key].as_f64().unwrap_or(0.0)
}

/// Guardian laser: damage multiplier (thousandths) for this shot, and the
/// heat it builds on the target.
pub(super) fn ramp(e: &mut Entity, target: EntityId) -> i64 {
    let Some(max) = unit_def(e).and_then(|d| d["ramp"].as_u64()) else {
        return 1000;
    };
    e.tac.ramp_n = if e.tac.ramp_id == target {
        (u64::from(e.tac.ramp_n) + 1).min(max) as u8
    } else {
        0
    };
    e.tac.ramp_id = target;
    1000 + 150 * i64::from(e.tac.ramp_n)
}

impl Game {
    fn sees_unit(&self, team: u8, t: &Entity) -> bool {
        (!self.fog || self.vision.shows(team, t)) && !self.hidden(team, t)
    }

    /// Raider grenades: launched as a short lobbed round.
    pub(super) fn fire_nades(&mut self) {
        let tick = self.tick;
        let tps = u64::from(TICKS_PER_SECOND);
        let mut shots = Vec::new();
        for e in self.entities.values() {
            if e.kind != EntityKind::Unit
                || e.hp <= 0
                || e.inside.is_some()
                || e.emp_ticks > 0
                || e.tac.nade_ready > tick
                || !unit_def(e).is_some_and(|d| json_truthy(d.look("nade")))
            {
                continue;
            }
            let team = self.players[e.owner].team;
            let mut best: Option<(i64, EntityId)> = None;
            for t in self.entities.values() {
                if (t.x - e.x).abs().max((t.z - e.z).abs()) >= 10_000
                    || t.hp <= 0
                    || t.inside.is_some()
                    || self.players[t.owner].team == team
                {
                    continue;
                }
                let d = hypot(i64::from(t.x - e.x), i64::from(t.z - e.z));
                if d <= 3000 || d >= 10_000 || best.is_some_and(|b| d >= b.0) {
                    continue;
                }
                let ok = match t.kind {
                    EntityKind::Unit => t.spec.class == UnitClass::Infantry && !airborne(t),
                    EntityKind::Building => !self.occupants(t).is_empty(),
                };
                if !ok || !self.sees_unit(team, t) {
                    continue;
                }
                best = Some((d, t.id));
            }
            if let Some((d, t)) = best.filter(|_| !self.lies_low(e) && !self.holds_fire(e)) {
                shots.push((e.id, e.owner, team, (e.x, e.z), t, d));
            }
        }
        for (by, owner, team, from, target, d) in shots {
            let Some(t) = self.entities.get(&target) else {
                continue;
            };
            let to = (t.x, t.z);
            let rank = self.entities.get(&by).map_or(1000, field::rank_damage);
            let dmg = (i64::from(NADE_DMG) * rank / 1000) as i32;
            let scale = damage_multiplier_milli(DamageKind::Arty, t.spec.class);
            let flight = (d * tps as i64 / 14_000).max(tps as i64 / 2) as u64;
            self.round_seq = self.round_seq.wrapping_add(1);
            let id = self.round_seq;
            self.rounds.push(Round {
                id,
                owner,
                team,
                by,
                target,
                home: false,
                from,
                to,
                launched: tick,
                lands: tick + flight,
                damage: (i64::from(dmg) * i64::from(scale) / 1000) as i32,
                base: dmg,
                kind: DamageKind::Arty,
                splash: NADE_SPLASH,
                nopd: true,
                scud: false,
                hits: 0,
                emp: 0,
                stun: 0,
                burn: (0, 0),
                fire: (0, 0, 0),
            });
            if let Some(e) = self.entities.get_mut(&by) {
                e.tac.nade_ready = tick + NADE_CD * tps;
                e.fired_at = Some(tick);
            }
            self.events.push(GameEvent::Fired {
                by,
                target,
                kind: DamageKind::Arty,
                splash_milli: NADE_SPLASH,
                from,
                to,
                flight: flight as u32,
                round: id,
            });
        }
    }

    /// Side effects of this tick's hits: direct shots from `shots` and
    /// rounds that `landed` (shooter, target, where, struck the target).
    pub(super) fn weapon_effects(
        &mut self,
        shots: &[GameEvent],
        landed: &[(EntityId, EntityId, (i32, i32), bool)],
        damage: &mut BTreeMap<EntityId, i32>,
    ) {
        let tick = self.tick;
        let tps = f64::from(TICKS_PER_SECOND);
        let mut hits: Vec<(EntityId, EntityId, (i32, i32), bool)> = shots
            .iter()
            .filter_map(|e| match e {
                GameEvent::Fired {
                    by,
                    target,
                    to,
                    round: 0,
                    ..
                } => {
                    // Damage-free weapons (the cyber pulse) always connect.
                    let zero = self.entities.get(by).is_some_and(|e| e.spec.damage == 0);
                    Some((
                        *by,
                        *target,
                        *to,
                        zero || damage.get(target).is_some_and(|d| *d > 0),
                    ))
                }
                _ => None,
            })
            .collect();
        hits.extend_from_slice(landed);
        for (by, target, at, struck) in hits {
            let Some(src) = self.entities.get(&by) else {
                continue;
            };
            let Some(sd) = unit_def(src) else { continue };
            let (owner, team) = (src.owner, self.players[src.owner].team);
            let w = &sd["w"];
            let nade = json_truthy(&sd["nade"]) && w["type"].as_str() != Some("arty");
            // Flare: the landing point is lit for 8 s.
            let star = src.catalog_id.as_deref().map_or(0, theater::lights);
            let star = if star > 0 && self.theater.dark(tick) >= 50 { Some(star as f64 / 1000.0) } else { None };
            if let Some(r) = w["flare"].as_f64().or(star) {
                self.reveals.push(powers::Reveal {
                    team,
                    x: at.0,
                    z: at.1,
                    r: (r * 1000.0) as i32,
                    until: tick + 8 * u64::from(TICKS_PER_SECOND),
                });
            }
            if !struck {
                continue;
            }
            let Some(t) = self.entities.get(&target) else {
                continue;
            };
            let t_unit = t.kind == EntityKind::Unit;
            let t_owner = t.owner;
            // Blast effects reach everything in the radius, not just the aimed target.
            let (rank, src_kind) = (field::rank_damage(src), src.spec.damage_kind);
            let mut victims = vec![target];
            if let Some(r) = w["splash"].as_f64().filter(|r| *r > 0.0) {
                let r = (r * 1000.0) as i64;
                let mut near: Vec<EntityId> = self
                    .entities
                    .values()
                    .filter(|e| {
                        e.id != target
                            && e.inside.is_none()
                            && !airborne(e)
                            && self.players[e.owner].team != team
                            && distance_sq(e.x, e.z, at.0, at.1) <= r * r
                    })
                    .map(|e| e.id)
                    .collect();
                near.sort();
                victims.extend(near);
            }
            for &target in &victims {
            let Some(t) = self.entities.get(&target) else {
                continue;
            };
            let t_unit = t.kind == EntityKind::Unit;
            let t_inf = t.spec.class == UnitClass::Infantry;
            // Flush: thermobarics and grenades reach the units inside.
            if json_truthy(&w["flush"]) || nade {
                let base = if nade {
                    f64::from(NADE_DMG)
                } else {
                    num(w, "dmg")
                };
                let dmg = base * rank as f64 / 1000.0 * 0.6;
                for id in self.occupants(t) {
                    if let Some(u) = self.entities.get(&id) {
                        let k = f64::from(damage_multiplier_milli(
                            if nade {
                                DamageKind::Arty
                            } else {
                                src_kind
                            },
                            u.spec.class,
                        )) / 1000.0;
                        *damage.entry(id).or_default() += (dmg * k).round() as i32;
                    }
                }
            }
            // Crew shock: an ATGM hit leaves the crew unable to fire.
            if let Some(s) = w["shock"].as_f64().filter(|_| t_unit && !t_inf) {
                let ticks = (s * tps) as u32;
                if let Some(t) = self.entities.get_mut(&target) {
                    t.cooldown = t.cooldown.max(ticks);
                }
                self.events.push(GameEvent::Suppressed { id: target });
            }
            // Suppression: shelled infantry go to ground.
            if let Some(p) = w["pin"].as_f64().filter(|_| t_unit && t_inf) {
                let ticks = (p * tps) as u32;
                if let Some(t) = self.entities.get_mut(&target) {
                    if tick >= t.tac.pin_until + 2 * u64::from(TICKS_PER_SECOND)
                        || t.tac.pin_until == 0
                    {
                        t.tac.pin_until = tick + u64::from(ticks);
                        t.cooldown = t.cooldown.max(ticks);
                        self.events.push(GameEvent::Suppressed { id: target });
                    }
                }
            }
            }
            // Cyber specialist on a building: siphon credits, open the link.
            if !t_unit && self.players[t_owner].team != team {
                if let Some(max) = w["steal"].as_f64() {
                    let victim = t_owner;
                    let amount = ((self.players[victim].credits / 10) * 10).min(max as i32);
                    if amount > 0 {
                        self.players[victim].credits -= amount;
                        self.players[owner].credits += amount;
                        self.events.push(GameEvent::Siphoned {
                            owner,
                            victim,
                            amount,
                        });
                    }
                }
                if let Some(secs) = sd["hack"].as_f64().filter(|_| {
                    self.entities.get(&target).is_some_and(|t| self.can_turn(t, team))
                }) {
                    let t = &self.entities[&target];
                    if self.tick.saturating_sub(t.tac.hk_at) > u64::from(TICKS_PER_SECOND) * 3 / 2 {
                        self.events.push(GameEvent::Hacking {
                            by: owner,
                            victim: t.owner,
                            id: target,
                            at: (t.x, t.z),
                            secs: secs.round() as u32,
                        });
                    }
                    if let Some(s) = self.entities.get_mut(&by) {
                        s.tac.hk = target;
                    }
                }
            }
        }
    }

    /// Hand a unit or building to another player.
    pub(super) fn defect(&mut self, id: EntityId, to: usize) {
        let carried: Vec<EntityId> = self
            .entities
            .get(&id)
            .map(|e| self.occupants(e))
            .unwrap_or_default();
        let Some(e) = self.entities.get_mut(&id) else {
            return;
        };
        let from = e.owner;
        if from == to {
            return;
        }
        let building = e.kind == EntityKind::Building;
        if building {
            self.turn(id, to);
            return;
        }
        e.owner = to;
        e.order = Order::Idle;
        e.resume = None;
        e.leash = None;
        e.path.clear();
        e.path_target = None;
        e.pending_move = None;
        e.mission = None;
        e.rally = None;
        e.research = None;
        e.detected.clear();
        e.tac.painted.clear();
        e.tac.hk = 0;
        e.tac.hk_prog = 0;
        let at = (e.x, e.z);
        if !carried.is_empty() {
            self.unload_all(id, carried);
        }
        self.events.push(GameEvent::Defected {
            id,
            from,
            to,
            at,
            building: false,
        });
    }

    /// Put everyone inside `carrier` back on the ground next to it.
    fn unload_all(&mut self, carrier: EntityId, ids: Vec<EntityId>) {
        let Some(c) = self.entities.get(&carrier) else {
            return;
        };
        let (x, z, r) = (c.x, c.z, powers::radius_of(c));
        self.turn_out(ids, x, z, r);
    }

    /// Auras (every 10 ticks) and cyber takeovers (every tick).
    pub(super) fn update_auras(&mut self) {
        let tick = self.tick;
        self.update_hacks();
        if tick % 10 != 0 {
            return;
        }
        let tps = u64::from(TICKS_PER_SECOND);
        // Ashfall buildings left alone for 8 s patch up 0.8% a second.
        let ashfall: Vec<bool> = self.players.iter().map(|p| p.faction == Faction::Ashfall).collect();
        for e in self.entities.values_mut() {
            if e.kind == EntityKind::Building
                && ashfall.get(e.owner).copied().unwrap_or(false)
                && e.construction.is_none()
                && e.hp > 0
                && e.hp < e.spec.hp
                && tick.saturating_sub(e.hit_at) > 8 * tps
            {
                e.hp = (e.hp + (e.spec.hp * 8 / 3000).max(1)).min(e.spec.hp);
            }
        }
        let till = tick + 12;
        let tps = u64::from(TICKS_PER_SECOND);
        let mut cover = Vec::new();
        let mut cmd = Vec::new();
        let mut jam = Vec::new();
        let mut cloak = Vec::new();
        let mut spoof = Vec::new();
        let mut subvert: Vec<(EntityId, usize, f64)> = Vec::new();
        for e in self.entities.values() {
            if e.kind != EntityKind::Unit || e.hp <= 0 || e.inside.is_some() || e.emp_ticks > 0 {
                continue;
            }
            let Some(d) = unit_def(e) else { continue };
            let team = self.players[e.owner].team;
            let moving = e.still_since + 1 >= tick;
            let near = |r: f64, t: &Entity| {
                t.kind == EntityKind::Unit
                    && t.inside.is_none()
                    && t.hp > 0
                    && hypot(i64::from(t.x - e.x), i64::from(t.z - e.z)) < (r * 1000.0) as i64
            };
            for (key, list, mine) in [
                ("fort", &mut cover, true),
                ("aura", &mut cmd, true),
                ("jam", &mut jam, false),
                ("cloak", &mut cloak, true),
                ("spoof", &mut spoof, false),
            ] {
                let r = num(d, key);
                if r <= 0.0 || (key == "fort" && moving) {
                    continue;
                }
                for t in self.entities.values() {
                    let same = self.players[t.owner].team == team;
                    let fits = match key {
                        "fort" => t.spec.class == UnitClass::Infantry,
                        "aura" => t.owner == e.owner && (d["auraAir"].is_null() || airborne(t)),
                        "cloak" => !airborne(t),
                        "spoof" => unit_def(t)
                            .is_some_and(|td| td["auton"].is_array() || json_truthy(&td["auto"])),
                        _ => true,
                    };
                    let shrugs = matches!(key, "jam" | "spoof")
                        && (t.tac.proof_until > tick || (key == "spoof" && self.shielded(t)));
                    if same == mine && fits && !shrugs && t.id != e.id && near(r, t) {
                        list.push(t.id);
                    }
                }
            }
            if d["subv"].is_object() {
                let r = num(&d["subv"], "r");
                let p = num(&d["subv"], "p");
                let picks: Vec<&Entity> = self
                    .entities
                    .values()
                    .filter(|t| {
                        near(r, t)
                            && self.players[t.owner].team != team
                            && !airborne(t)
                            && unit_def(t).is_some_and(|td| {
                                !json_truthy(&td["auto"]) && !json_truthy(&td["jet"])
                            })
                            && self.sees_unit(team, t)
                    })
                    .collect();
                if !picks.is_empty() {
                    let pick = picks[(self.rng_peek(e.id) % picks.len() as u64) as usize];
                    let cost = unit_def(pick).map_or(400.0, |td| num(td, "cost").max(1.0));
                    let chance = p * (400.0 / cost).clamp(0.2, 1.5);
                    subvert.push((pick.id, e.owner, chance));
                }
            }
        }
        for id in cover {
            if let Some(t) = self.entities.get_mut(&id) {
                t.tac.cover_until = till;
            }
        }
        for id in cmd {
            if let Some(t) = self.entities.get_mut(&id) {
                t.tac.cmd_until = till;
            }
        }
        for id in jam {
            if let Some(t) = self.entities.get_mut(&id) {
                t.jam_until = t.jam_until.max(till);
            }
        }
        for id in cloak {
            if let Some(t) = self.entities.get_mut(&id) {
                t.tac.cloak_until = till;
            }
        }
        for id in spoof {
            // Robots of a networked force only lose the network.
            let smart = self.entities.get(&id).is_some_and(|t| self.smart(t.owner));
            if let Some(t) = self.entities.get_mut(&id) {
                t.tac.spoof_until = till;
                if !airborne(t) && !smart {
                    t.order = Order::Idle;
                    t.path.clear();
                    t.path_target = None;
                    t.cooldown = t.cooldown.max((tps * 6 / 5) as u32);
                }
            }
        }
        for (id, to, chance) in subvert {
            let roll = f64::from(self.rng.next_u32() % 1_000_000) / 1_000_000.0;
            if roll < chance {
                self.defect(id, to);
            }
        }
    }

    /// A cheap deterministic pick that doesn't advance the main rng.
    fn rng_peek(&self, salt: EntityId) -> u64 {
        let mut h = self.tick ^ (u64::from(salt) << 17);
        h ^= h >> 33;
        h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
        h ^ (h >> 29)
    }

    /// Cyber takeover: a specialist holding its link on a building it shut
    /// down turns it after `hack` seconds; several add up.
    fn update_hacks(&mut self) {
        let tick = self.tick;
        let tps = u64::from(TICKS_PER_SECOND);
        let mut work: Vec<(EntityId, EntityId, u32)> = Vec::new();
        let mut drop: Vec<EntityId> = Vec::new();
        for e in self.entities.values() {
            if e.tac.hk == 0 {
                continue;
            }
            let Some(need) = unit_def(e).and_then(|d| d["hack"].as_f64()) else {
                drop.push(e.id);
                continue;
            };
            let team = self.players[e.owner].team;
            let keep = self.entities.get(&e.tac.hk).is_some_and(|t| {
                let reach = i64::from(e.spec.range_milli) * 11 / 10;
                let d = hypot(i64::from(t.x - e.x), i64::from(t.z - e.z))
                    - i64::from(powers::radius_of(t)) * 7 / 10;
                self.can_turn(t, team)
                    && e.hp > 0
                    && e.inside.is_none()
                    && e.emp_ticks == 0
                    && matches!(e.order, Order::Attack { target } if target == t.id)
                    && d <= reach
            });
            if keep {
                work.push((e.id, e.tac.hk, (need * tps as f64) as u32));
            } else {
                drop.push(e.id);
            }
        }
        for id in drop {
            if let Some(e) = self.entities.get_mut(&id) {
                e.tac.hk = 0;
            }
        }
        let mut turned: Vec<(EntityId, usize, Vec<EntityId>)> = Vec::new();
        for (by, target, need) in work {
            let owner = self.entities[&by].owner;
            let Some(t) = self.entities.get_mut(&target) else {
                continue;
            };
            if tick.saturating_sub(t.tac.hk_at) > tps * 3 / 2 && t.tac.hk_at != tick {
                t.tac.hk_prog = 0;
            }
            t.tac.hk_at = tick;
            t.tac.hk_prog += 1;
            t.emp_ticks = t.emp_ticks.max(TICKS_PER_SECOND);
            if t.tac.hk_prog >= need {
                t.tac.hk_prog = 0;
                match turned.iter_mut().find(|x| x.0 == target) {
                    Some(x) => x.2.push(by),
                    None => turned.push((target, owner, vec![by])),
                }
            }
        }
        for (target, to, by) in turned {
            if self.entities.get(&target).is_some_and(|t| t.owner != to) {
                self.defect(target, to);
                for b in by {
                    if let Some(e) = self.entities.get_mut(&b) {
                        e.tac.hk = 0;
                        e.order = Order::Idle;
                    }
                }
            }
        }
    }
}
