//! Lighter-than-air craft (Rust only; units in `data/airships.json`):
//!
//! - **Spy balloon** (`spy`): drifts over the enemy and hacks the nearest
//!   finished enemy building within `spy.r` every `spy.cd` seconds. With no
//!   upgrade it shuts the building down for `spy.stun` seconds (no
//!   production, no fire); with perk `spy` 1 it drains up to `spy.steal`
//!   credits from the owner instead; with perk `spy` 2 it does both, every
//!   `spy.cd2` seconds.
//! - **Armored airships** (`plate`): bullets and autocannon do `plate` of
//!   their damage (applied in `abilities::damage_multiplier`).
//! - **Shot down** (`boom`): the burning wreck falls where it was hit,
//!   hurting ground units of either side below (never buildings, so
//!   shooting one down over your own base doesn't wreck it).
use super::abilities::unit_def;
use super::*;

const TPS: u64 = TICKS_PER_SECOND as u64;

/// Damage multiplier (thousandths) armour plate gives `target` against
/// `kind`, 1000 when it has none.
pub(super) fn plate(target: &Entity, kind: DamageKind) -> i64 {
    if !matches!(kind, DamageKind::Bullet | DamageKind::Autocannon) {
        return 1000;
    }
    // `plate` is one multiplier, or {"bullet": k, "autocannon": k}.
    unit_def(target)
        .and_then(|d| {
            let p = &d["plate"];
            p.as_f64().or_else(|| {
                p[if kind == DamageKind::Bullet { "bullet" } else { "autocannon" }].as_f64()
            })
        })
        .map_or(1000, |k| (k * 1000.0).round() as i64)
}

impl Game {
    pub(super) fn update_spy_balloons(&mut self) {
        self.steer_bot_balloons();
        let tick = self.tick;
        let mut hacks: Vec<(EntityId, EntityId, u32, i32, u64)> = Vec::new();
        for e in self.entities.values() {
            if e.kind != EntityKind::Unit
                || e.hp <= 0
                || e.inside.is_some()
                || e.emp_ticks > 0
                || e.tac.spy_ready > tick
            {
                continue;
            }
            let Some(spy) = unit_def(e).map(|d| d.look("spy")).filter(|s| s.is_object()) else {
                continue;
            };
            let level = e.perks.spy;
            let stun = if level == 1 {
                0
            } else {
                (spy.look("stun").as_f64().unwrap_or(8.0) * TPS as f64).round() as u32
            };
            let steal = if level >= 1 {
                spy.look("steal").as_f64().unwrap_or(0.0).round() as i32
            } else {
                0
            };
            let cd = spy[if level >= 2 { "cd2" } else { "cd" }]
                .as_f64()
                .or_else(|| spy.look("cd").as_f64())
                .unwrap_or(12.0);
            let r = i64::from((spy.look("r").as_f64().unwrap_or(14.0) * 1000.0).round() as i32);
            let team = self.players[e.owner].team;
            // Nearest finished enemy building in reach; one already shut
            // down only when the payload also steals.
            let target = self
                .entities
                .values()
                .filter(|t| {
                    t.kind == EntityKind::Building
                        && t.hp > 0
                        && t.construction.is_none()
                        && self.players[t.owner].team != team
                        && (steal > 0 || t.emp_ticks == 0)
                })
                .map(|t| {
                    let reach = r + i64::from(super::powers::radius_of(t));
                    (distance_sq(e.x, e.z, t.x, t.z), reach, t.id)
                })
                .filter(|(d, reach, _)| *d <= reach * reach)
                .min_by_key(|(d, _, id)| (*d, *id))
                .map(|(_, _, id)| id);
            if let Some(t) = target {
                hacks.push((e.id, t, stun, steal, (cd * TPS as f64).round() as u64));
            }
        }
        for (by, target, stun, steal, cd) in hacks {
            let Some(owner) = self.entities.get(&by).map(|e| e.owner) else {
                continue;
            };
            let Some((victim, at)) = self.entities.get(&target).map(|t| (t.owner, (t.x, t.z)))
            else {
                continue;
            };
            let stolen = ((self.players[victim].credits / 10) * 10).clamp(0, steal);
            self.players[victim].credits -= stolen;
            self.players[owner].credits += stolen;
            if let Some(t) = self.entities.get_mut(&target) {
                t.emp_ticks = t.emp_ticks.max(stun);
            }
            if let Some(e) = self.entities.get_mut(&by) {
                e.tac.spy_ready = tick + cd.max(1);
            }
            self.events.push(GameEvent::Uplinked {
                by,
                owner,
                victim,
                target,
                at,
                stun,
                stolen,
            });
        }
    }

    /// Computer players fly their idle spy balloons to the nearest enemy
    /// building they know of (any, when they have scouted none), staying
    /// over one once in reach.
    pub(super) fn steer_bot_balloons(&mut self) {
        if self.tick % (3 * TPS) != 7 {
            return;
        }
        let mut orders = Vec::new();
        for e in self.entities.values() {
            if e.kind != EntityKind::Unit
                || e.hp <= 0
                || !matches!(e.order, Order::Idle | Order::Guard { .. })
                || self.players[e.owner].bot.is_none()
                || !unit_def(e).is_some_and(|d| d["spy"].is_object())
            {
                continue;
            }
            let team = self.players[e.owner].team;
            let r = unit_def(e)
                .and_then(|d| d["spy"]["r"].as_f64())
                .unwrap_or(14.0);
            let r = (r * 1000.0) as i64;
            let enemy = |t: &&Entity| {
                t.kind == EntityKind::Building
                    && t.hp > 0
                    && t.construction.is_none()
                    && self.players[t.owner].team != team
                    && !super::civ::is_civ(t)
            };
            let near = |t: &Entity| distance_sq(e.x, e.z, t.x, t.z);
            if self
                .entities
                .values()
                .filter(enemy)
                .any(|t| near(t) <= r * r)
            {
                continue;
            }
            // Only what the bot has scouted; otherwise the nearest enemy
            // start (start positions are public), never a fogged building.
            let known = self
                .entities
                .values()
                .filter(enemy)
                .filter(|t| !self.fog || self.explored(team, t.x, t.z))
                .min_by_key(|t| (near(t), t.id))
                .map(|t| (t.x, t.z))
                .or_else(|| {
                    (0..self.players.len())
                        .filter(|&q| self.players[q].team != team && !self.players[q].defeated)
                        .filter_map(|q| self.starts.get(q).copied())
                        .min_by_key(|&(x, z)| distance_sq(e.x, e.z, x, z))
                });
            if let Some((x, z)) = known {
                orders.push((e.owner, e.id, x, z));
            }
        }
        for (owner, id, x, z) in orders {
            let _ = self.command(
                owner,
                Command::Move {
                    ids: vec![id],
                    x,
                    z,
                },
            );
        }
    }

    /// A craft with `boom` explodes where it is shot down.
    pub(super) fn airship_down(&mut self, e: &Entity) {
        let Some(boom) = unit_def(e).map(|d| &d["boom"]).filter(|b| b.is_object()) else {
            return;
        };
        if e.kind != EntityKind::Unit || e.inside.is_some() {
            return;
        }
        let dmg = boom["dmg"].as_f64().unwrap_or(0.0).round() as i32;
        let r = (boom["r"].as_f64().unwrap_or(0.0) * 1000.0).round() as i32;
        if dmg <= 0 || r <= 0 {
            return;
        }
        // A burning wreck falls on whoever is underneath, either side, but
        // only on troops and vehicles: shooting one down over your own base
        // must not wreck the base.
        let hits: Vec<(EntityId, i32)> = self
            .entities
            .values()
            .filter(|t| {
                t.kind == EntityKind::Unit && t.hp > 0 && t.inside.is_none() && !airborne(t)
            })
            .filter_map(|t| {
                let d = super::powers::hypot(i64::from(t.x - e.x), i64::from(t.z - e.z));
                if d > i64::from(r) {
                    return None;
                }
                let edge = 1000 - 500 * d / i64::from(r);
                let armor = i64::from(damage_multiplier_milli(DamageKind::Bomb, t.spec.class));
                Some((t.id, (i64::from(dmg) * armor / 1000 * edge / 1000) as i32))
            })
            .collect();
        for (id, amount) in hits {
            if let Some(t) = self.entities.get_mut(&id) {
                t.hp = t.hp.saturating_sub(amount);
                t.hit_at = self.tick;
            }
        }
        self.events.push(GameEvent::Blast {
            at: (e.x, e.z),
            r,
            kind: DamageKind::Bomb,
        });
    }
}
