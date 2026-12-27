//! Hale's Eyes On: soldiers nobody has noticed point a laser at something, and
//! a missile comes for it. Whoever stands still picks a target by himself; the
//! button sends them after one of the player's choice.
//!
//! In [`Edge`]: `target` is what the laser is on or what they are walking to,
//! `until` when the missile is called (0 on the way there), `ready` when they
//! can call the next, `at` where they walk, `n` how many they have called.

use super::powers::{hypot, radius_of};
use super::*;

const TPS: u64 = TICKS_PER_SECOND as u64;
/// From the call to the hit, seconds.
const FLIGHT: f64 = 1.8;
/// Found while pointing: so long until the next try.
const FOUND: u64 = 5 * TPS;
/// Patrols a computer player sends out at most, and how far they stay away.
const OUT: usize = 5;
const STAND_OFF: f64 = 28.0;
const CLEAR: i64 = 15_000;

fn num(v: &serde_json::Value, k: &str) -> f64 {
    v[k].as_f64().unwrap_or(0.0)
}

/// Those who work unseen: the patrols, the snipers and their truck.
fn spotter(e: &Entity) -> bool {
    e.kind == EntityKind::Unit
        && e.hp > 0
        && e.inside.is_none()
        && abilities::unit_def(e).is_some_and(|d| d["infil"].is_number() || d["ghillie"].is_number())
}

fn within(a: &Entity, b: &Entity, r: f64) -> bool {
    let r = (r * 1000.0) as i64 + i64::from(radius_of(b));
    distance_sq(a.x, a.z, b.x, b.z) < r * r
}

impl Game {
    /// Something a missile is worth: vehicles and buildings, on the ground.
    fn worth_a_missile(&self, team: u8, t: &Entity) -> Option<f64> {
        if t.hp <= 0 || self.players[t.owner].team == team || airborne(t) || t.inside.is_some() {
            return None;
        }
        let d = abilities::unit_def(t)?;
        let cost = num(d, "cost");
        if t.kind == EntityKind::Building {
            let guns = matches!(d["role"].as_str(), Some("turret" | "aa" | "bunker" | "tower"));
            return Some(cost * if guns { 1.6 } else { 0.5 });
        }
        let tag = |k: &str| d["tags"].as_array().is_some_and(|a| a.iter().any(|v| v == k));
        if tag("inf") || cost < 400.0 {
            return None;
        }
        Some(cost * if tag("arty") { 1.6 } else if tag("aa") { 1.4 } else { 1.0 })
    }

    pub(super) fn edges_eyes(&mut self) {
        let tick = self.tick;
        for owner in 0..self.players.len() {
            let Some(cfg) = self.edge_is(owner, "eyes") else { continue };
            let team = self.players[owner].team;
            let r = num(cfg, "r");
            let ids: Vec<EntityId> = self.entities.values().filter(|e| e.owner == owner && spotter(e)).map(|e| e.id).collect();
            for &id in &ids {
                let e = &self.entities[&id];
                let share = e.tac.edge.as_deref().cloned().unwrap_or_default();
                let target = share.target.and_then(|t| self.entities.get(&t)).filter(|t| self.worth_a_missile(team, t).is_some());
                if let Some(t) = target {
                    let seen = self.sees(team, t);
                    if share.until > 0 {
                        // Pointing. Being found, or losing sight of it, ends that.
                        let found = !self.hidden(self.players[t.owner].team, e);
                        if found || !seen || !within(e, t, r * 1.15) || !matches!(e.order, Order::Idle | Order::Guard { .. }) {
                            let ready = tick + if found { FOUND } else { TPS };
                            let s = share_of(self, id);
                            (s.target, s.until, s.ready, s.at) = (None, 0, ready, None);
                        } else if tick >= share.until {
                            let t = t.id;
                            self.call_missile(owner, id, t, cfg);
                        }
                    } else if seen && within(e, t, r) && tick >= share.ready {
                        let until = tick + (num(cfg, "secs") * TPS as f64) as u64;
                        autoload::halt(self.entities.get_mut(&id).expect("listed"), Order::Idle, None);
                        share_of(self, id).until = until;
                    } else if share.at.is_some_and(|(x, z)| e.order != Order::Move { x, z } && e.order != Order::Idle) {
                        // Told to do something else.
                        let s = share_of(self, id);
                        (s.target, s.at) = (None, None);
                    }
                    continue;
                }
                if share.target.is_some() {
                    let s = share_of(self, id);
                    (s.target, s.until, s.at) = (None, 0, None);
                }
                let e = &self.entities[&id];
                // A computer player's patrol stops for what it meets on its way.
                let free = e.tac.raid || matches!(e.order, Order::Idle | Order::Guard { .. }) && !self.under_way(e);
                if (tick + u64::from(id)) % 10 == 0 && tick >= share.ready && free {
                    if let Some(t) = self.pick_for_eyes(team, &ids, id, r, cfg) {
                        if self.under_way(&self.entities[&id]) {
                            autoload::halt(self.entities.get_mut(&id).expect("listed"), Order::Idle, None);
                        }
                        let until = tick + (num(cfg, "secs") * TPS as f64) as u64;
                        let s = share_of(self, id);
                        (s.target, s.until, s.at) = (Some(t), until, None);
                    }
                }
            }
            if self.bots.contains_key(&owner) && (tick + owner as u64 * 7) % 30 == 0 {
                self.bot_eyes(owner, team, &ids, r);
            }
        }
    }

    fn under_way(&self, e: &Entity) -> bool {
        e.still_since + 1 >= self.tick
    }

    /// The dearest thing in reach that isn't already spoken for.
    fn pick_for_eyes(&self, team: u8, ids: &[EntityId], id: EntityId, r: f64, cfg: &serde_json::Value) -> Option<EntityId> {
        let e = &self.entities[&id];
        let on = |t: &Entity| ids.iter().filter(|i| self.entities[i].tac.edge.as_ref().is_some_and(|s| s.target == Some(t.id))).count() as i32;
        let hit = |t: &Entity| num(cfg, if t.kind == EntityKind::Building { "bld" } else { "dmg" }) as i32;
        let (_, t) = self
            .entities
            .values()
            .filter(|t| within(e, t, r))
            .filter_map(|t| Some((self.worth_a_missile(team, t)?, t)))
            .filter(|(_, t)| self.sees(team, t) && on(t) * hit(t) < t.hp)
            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.id.cmp(&a.1.id)))?;
        (!self.noticed(team, e)).then_some(t.id)
    }

    /// Some enemy of `team` knows that `e` is there.
    fn noticed(&self, team: u8, e: &Entity) -> bool {
        self.players.iter().any(|p| p.team != team && !self.hidden(p.team, e))
    }

    fn call_missile(&mut self, owner: usize, id: EntityId, target: EntityId, cfg: &serde_json::Value) {
        let Some(t) = self.entities.get(&target) else { return };
        let (x, z, building) = (t.x, t.z, t.kind == EntityKind::Building);
        let dmg = num(cfg, if building { "bld" } else { "dmg" }) as i32;
        let team = self.players[owner].team;
        let ready = self.tick + (num(cfg, "cd") * TPS as f64) as u64;
        let s = share_of(self, id);
        (s.target, s.until, s.ready, s.at) = (None, 0, ready, None);
        s.n += 1;
        self.events.push(GameEvent::PowerActivated { owner, id: "eyes".into(), x, z });
        self.later(FLIGHT, powers::Effect::Homing { target, r: 2500, dmg, kind: DamageKind::Missile, team, mk: 0 });
    }

    pub(super) fn eyes_on(&mut self, owner: usize, ids: &[EntityId], target: Option<EntityId>) -> Result<(), GameError> {
        let team = self.players[owner].team;
        let cfg = self.edge_is(owner, "eyes").ok_or(GameError::InvalidCommand)?;
        let r = num(cfg, "r");
        let t = target
            .and_then(|t| self.entities.get(&t))
            .filter(|t| self.sees(team, t) && self.players[t.owner].team != team && !airborne(t))
            .ok_or(GameError::InvalidCommand)?;
        // One missile a click, from whoever is ready and nearest.
        let (tid, tx, tz) = (t.id, t.x, t.z);
        if self.worth_a_missile(team, t).is_none() {
            return Err(GameError::InvalidCommand);
        }
        let id = ids
            .iter()
            .filter_map(|i| self.entities.get(i))
            .filter(|e| spotter(e) && self.eyes_free(e))
            .min_by_key(|e| (distance_sq(e.x, e.z, tx, tz), e.id))
            .map(|e| e.id)
            .ok_or(GameError::InvalidCommand)?;
        let e = &self.entities[&id];
        let near = within(e, &self.entities[&tid], r);
        let (dx, dz) = (i64::from(e.x - tx), i64::from(e.z - tz));
        let far = hypot(dx, dz).max(1) as f64;
        let k = (r - 4.0) * 1000.0 / far;
        let at = self.clear_spot(tx + (dx as f64 * k) as i32, tz + (dz as f64 * k) as i32, true);
        if !near {
            self.command(owner, Command::Move { ids: vec![id], x: at.0, z: at.1 })?;
        }
        let s = share_of(self, id);
        (s.target, s.until, s.at) = (Some(tid), 0, (!near).then_some(at));
        Ok(())
    }

    fn eyes_free(&self, e: &Entity) -> bool {
        e.tac.edge.as_ref().is_none_or(|s| s.ready <= self.tick && s.target.is_none())
    }

    pub(super) fn eyes_button(&self, owner: usize, ids: &[EntityId]) -> Option<Button> {
        let men: Vec<&Entity> = ids.iter().filter_map(|i| self.entities.get(i)).filter(|e| e.owner == owner && spotter(e)).collect();
        if men.is_empty() {
            return None;
        }
        let ready = men.iter().filter(|e| self.eyes_free(e)).count();
        let wait = men.iter().filter_map(|e| e.tac.edge.as_ref()).map(|s| s.ready.max(s.until).saturating_sub(self.tick).div_ceil(TPS)).min().unwrap_or(0);
        Some(Button {
            ids: men.iter().map(|e| e.id).collect(),
            state: if ready > 0 { format!("{ready} ready") } else { format!("{wait} s") },
            on: false,
            why: if ready > 0 { "" } else { "The next missile is not ready." },
            aim: true,
        })
    }

    /// A computer player keeps a few patrols out by themselves, each in sight
    /// of something of an enemy's, and moves them on when nothing comes of it.
    fn bot_eyes(&mut self, owner: usize, team: u8, ids: &[EntityId], r: f64) {
        let Some((hx, hz)) = self.bot_home(owner) else { return };
        let men: Vec<EntityId> = ids.iter().copied().filter(|i| self.entities[i].spec.class == UnitClass::Infantry).collect();
        let most = men.len().div_ceil(2).min(OUT);
        let mut out = men.iter().filter(|i| self.entities[i].tac.raid).count();
        // What lies nearest to home: they come from there, and not through his base.
        let home = ((hx * 1000.0) as i32, (hz * 1000.0) as i32);
        let mut targets: Vec<(i64, EntityId, i32, i32)> = self
            .entities
            .values()
            .filter(|t| t.kind == EntityKind::Building && self.worth_a_missile(team, t).is_some())
            .map(|t| (distance_sq(home.0, home.1, t.x, t.z), t.id, t.x, t.z))
            .collect();
        targets.sort_unstable();
        targets.truncate(6);
        for (k, id) in men.into_iter().enumerate() {
            let e = &self.entities[&id];
            let (away, share) = (e.tac.raid, e.tac.edge.as_deref().cloned().unwrap_or_default());
            let found = away && self.noticed(team, e);
            if away && (targets.is_empty() || e.hp * 2 < e.spec.hp) {
                // Home, and back into the army.
                self.entities.get_mut(&id).expect("listed").tac.raid = false;
                let _ = self.command(owner, Command::Move { ids: vec![id], x: home.0, z: home.1 });
                continue;
            }
            if found {
                // Off the way they came, until nobody sees them any more.
                let (dx, dz) = (i64::from(home.0 - e.x), i64::from(home.1 - e.z));
                let far = hypot(dx, dz).max(1);
                let step = far.min(35_000);
                let (x, z) = self.clear_spot(e.x + (dx * step / far) as i32, e.z + (dz * step / far) as i32, true);
                let _ = self.command(owner, Command::Move { ids: vec![id], x, z });
                continue;
            }
            if !away && (out >= most || e.order != Order::Idle || targets.is_empty()) || share.target.is_some() || self.under_way(e) {
                continue;
            }
            // In place: the missile is still to come, or somebody will drive by.
            let close = targets.iter().any(|t| distance_sq(e.x, e.z, t.2, t.3) < ((r * 1000.0) as i64).pow(2));
            if away && close {
                continue;
            }
            // Each at a different one, another after a while.
            let turn = k + (self.tick / (60 * TPS)) as usize;
            let spot = (0..targets.len()).find_map(|j| {
                let (_, _, tx, tz) = targets[(turn + j) % targets.len()];
                self.lookout(team, (tx, tz), home)
            });
            if let Some((x, z)) = spot {
                if self.command(owner, Command::Move { ids: vec![id], x, z }).is_ok() {
                    self.entities.get_mut(&id).expect("listed").tac.raid = true;
                    out += usize::from(!away);
                }
            }
        }
    }

    /// Open ground near (tx, tz) with no enemy soldier close by, the side of
    /// `from` first.
    fn lookout(&self, team: u8, (tx, tz): (i32, i32), from: (i32, i32)) -> Option<(i32, i32)> {
        let (dx, dz) = (i64::from(from.0 - tx), i64::from(from.1 - tz));
        let far = hypot(dx, dz).max(1) as f64;
        let (ux, uz) = (dx as f64 / far, dz as f64 / far);
        // Straight there, then further and further round to either side.
        [(1.0, 0.0), (0.83, 0.56), (0.83, -0.56), (0.36, 0.93), (0.36, -0.93), (-0.32, 0.95), (-0.32, -0.95)].into_iter().find_map(|(c, s): (f64, f64)| {
            let (x, z) = (tx + ((ux * c - uz * s) * STAND_OFF * 1000.0) as i32, tz + ((uz * c + ux * s) * STAND_OFF * 1000.0) as i32);
            if !self.in_bounds(x, z) {
                return None;
            }
            let (x, z) = self.clear_spot(x, z, true);
            let free = !self.entities.values().any(|t| {
                t.kind == EntityKind::Unit && t.hp > 0 && self.players[t.owner].team != team && distance_sq(t.x, t.z, x, z) < CLEAR * CLEAR
            });
            free.then_some((x, z))
        })
    }
}

fn share_of(g: &mut Game, id: EntityId) -> &mut Edge {
    share(g.entities.get_mut(&id).expect("listed above"))
}
