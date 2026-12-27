//! The Bradley's TOW launcher, from `tow()` in sim.js: while halted, a
//! wire-guided missile at the nearest enemy ground vehicle in range every
//! `cd` seconds, on top of the chain gun. With `any` (a missile fired through
//! a tank's barrel) also at helicopters and at buildings that shoot. The missile flies as a guided
//! round, so point defense can still shoot it down.

use super::powers::hypot;
use super::rounds::Round;
use super::*;

/// Missile speed, m/s (`PSPD.missile`).
const MISSILE_SPEED: i64 = 46;

impl Game {
    pub(super) fn fire_tow(&mut self) {
        let tick = self.tick;
        let tps = u64::from(TICKS_PER_SECOND);
        let mut shots: Vec<(EntityId, EntityId, i32, u64)> = Vec::new();
        for e in self.entities.values() {
            if e.kind != EntityKind::Unit
                || e.hp <= 0
                || e.inside.is_some()
                || e.emp_ticks > 0
                || e.tac.tow_ready > tick
                || e.still_since + 1 >= tick
                || self.holds_fire(e) && !matches!(e.order, Order::Attack { .. })
            {
                continue;
            }
            let Some(tw) = abilities::unit_def(e)
                .map(|d| d.look("tow"))
                .filter(|t| t.is_object())
            else {
                continue;
            };
            let range = (tw.look("range").as_f64().unwrap_or(25.0) * 1000.0) as i64;
            let team = self.players[e.owner].team;
            let any = tactics::has(tw.look("any"));
            let mut best: Option<(i64, EntityId)> = None;
            for t in self.entities.values() {
                let fits = if t.kind == EntityKind::Unit {
                    t.spec.class != UnitClass::Infantry && (!airborne(t) || any && !aircraft::is_fixed_wing(t))
                } else {
                    any && t.spec.damage > 0
                };
                if !fits
                    || t.hp <= 0
                    || t.inside.is_some()
                    || self.players[t.owner].team == team
                    || (self.fog && !self.vision.visible(team, t.x, t.z))
                    || self.hidden(team, t)
                {
                    continue;
                }
                let d = hypot(i64::from(t.x - e.x), i64::from(t.z - e.z))
                    - i64::from(powers::radius_of(t)) * 7 / 10;
                if d > 4000 && d < range && best.is_none_or(|b| d < b.0) {
                    best = Some((d, t.id));
                }
            }
            let Some((_, target)) = best else { continue };
            // Same modifiers as the chain gun: general and upgrade damage
            // (spec over catalog weapon) and veterancy.
            let base = abilities::unit_def(e)
                .and_then(|d| d.look("w").look("dmg").as_f64())
                .unwrap_or(0.0);
            let mods = if base > 0.0 {
                f64::from(e.spec.damage) / base
            } else {
                1.0
            };
            let dmg =
                tw.look("dmg").as_f64().unwrap_or(70.0) * mods * field::rank_damage(e) as f64 / 1000.0;
            let cd = (tw.look("cd").as_f64().unwrap_or(15.0) * tps as f64) as u64;
            shots.push((e.id, target, dmg.round() as i32, cd));
        }
        for (by, target, dmg, cd) in shots {
            let (Some(e), Some(t)) = (self.entities.get(&by), self.entities.get(&target)) else {
                continue;
            };
            let (owner, from, to) = (e.owner, (e.x, e.z), (t.x, t.z));
            let team = self.players[owner].team;
            let mut amount = (i64::from(dmg)
                * i64::from(damage_multiplier_milli(DamageKind::Missile, t.spec.class))
                / 1000) as i32;
            if t.kind == EntityKind::Building {
                let more = abilities::unit_def(e).and_then(|d| d.look("tow").look("bld").as_f64()).unwrap_or(1.0);
                amount = (f64::from(amount) * more).round() as i32;
            }
            let l = hypot(i64::from(to.0 - from.0), i64::from(to.1 - from.1));
            let flight = (l * tps as i64 / (MISSILE_SPEED * 1000)).max(1) as u64;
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
                kind: DamageKind::Missile,
                splash: 0,
                nopd: false,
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
                kind: DamageKind::Missile,
                splash_milli: 0,
                from,
                to,
                flight: flight as u32,
                round: id,
            });
        }
    }
}
