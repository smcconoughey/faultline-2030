//! Rounds in flight, from shoot()/updProjs()/updPD() in sim.js.
//!
//! Tube and rocket artillery (`proj` arc, rocket at 26 m or more, scud)
//! no longer hit the moment they fire: the round flies to an aim point
//! scattered around the target (led by its movement), and lands a second
//! or more later. While it flies, enemy point defense can shoot it down;
//! Scud missiles take several hits. Every third Paladin shell is an
//! Excalibur: no scatter, and it steers onto a vehicle that moves. GPS
//! jamming around the target doubles the scatter; a target the shooter's
//! side marked halves it.

use serde::{Deserialize, Serialize};

use super::powers::{hypot, radius_of};
use super::*;

/// One artillery round or rocket in the air.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Round {
    pub id: u32,
    pub owner: usize,
    pub team: u8,
    pub by: EntityId,
    /// The entity it was fired at.
    pub target: EntityId,
    /// Guided onto the target as it moves (Excalibur).
    pub home: bool,
    pub from: (i32, i32),
    pub to: (i32, i32),
    pub launched: u64,
    pub lands: u64,
    /// Damage to the target, with every modifier applied at launch.
    pub damage: i32,
    /// Weapon damage, for splash on everything else.
    pub base: i32,
    pub kind: DamageKind,
    pub splash: i32,
    /// Point defense cannot engage it.
    pub nopd: bool,
    pub scud: bool,
    /// Point-defense hits taken (a Scud needs several).
    pub hits: u8,
    pub emp: u32,
    pub stun: u32,
    pub burn: (i32, u32),
    #[serde(default)]
    pub fire: (i32, i32, u32),
}

impl Round {
    /// Where the round is over the ground at `tick`.
    pub fn at(&self, tick: u64) -> (i32, i32) {
        let span = self.lands.saturating_sub(self.launched).max(1) as i64;
        let k = (tick.saturating_sub(self.launched) as i64).min(span);
        (
            self.from.0 + ((i64::from(self.to.0 - self.from.0) * k) / span) as i32,
            self.from.1 + ((i64::from(self.to.1 - self.from.1) * k) / span) as i32,
        )
    }
}

/// Projectile speed in m/s for the JS projectile kinds that fly.
fn speed(proj: &str) -> Option<i64> {
    match proj {
        "arc" => Some(32),
        "rocket" => Some(44),
        "scud" => Some(30),
        _ => None,
    }
}

/// The flight kind a shot from `e` at a target takes, if it flies as a
/// round (arc, rocket or scud).
pub(super) fn ballistic(e: &Entity, target_air: bool) -> Option<&'static str> {
    if e.kind != EntityKind::Unit && e.kind != EntityKind::Building {
        return None;
    }
    let w = &abilities::unit_def(e)?["w"];
    let proj = w["proj"].as_str()?;
    match proj {
        "arc" | "scud" => Some(proj),
        "rocket" if !target_air && w["range"].as_f64().unwrap_or(0.0) >= 26.0 => Some(proj),
        _ => None,
    }
}

/// Flight time in ticks from launch point to aim point.
pub(super) fn flight_ticks(proj: &str, from: (i32, i32), to: (i32, i32)) -> u64 {
    let spd = speed(proj).unwrap_or(32);
    let l = hypot(i64::from(to.0 - from.0), i64::from(to.1 - from.1));
    let t = l * i64::from(TICKS_PER_SECOND) / (spd * 1000);
    (t.max(i64::from(TICKS_PER_SECOND))) as u64
}

/// Aim point: scatter (metres) around the target, led by its motion unless
/// guided. `r1`, `r2` are two raw random numbers.
pub(super) fn aim(
    shooter: &Entity,
    t: &Entity,
    guided: bool,
    marked: bool,
    tick: u64,
    r1: u32,
    r2: u32,
) -> (i32, i32) {
    let w = abilities::unit_def(shooter).map(|d| &d["w"]);
    let proj = w.and_then(|w| w["proj"].as_str()).unwrap_or("");
    let igps = abilities::unit_def(shooter).is_some_and(|d| tactics::has(&d["igps"]));
    let mut sp = if guided {
        0.0
    } else {
        w.and_then(|w| w["spread"].as_f64())
            .unwrap_or(if proj == "scud" { 0.0 } else { 1.6 })
    };
    if shooter.perks.steer {
        sp *= 0.3;
    }
    // A target its side marked: the guns know exactly where it is.
    if marked {
        sp *= 0.5;
    }
    if t.tac.gps_until > tick && !igps {
        sp = sp * 2.0 + 3.0;
    }
    let (dx, dz) = ai::DIRS[(r1 % 32) as usize];
    let rr = ((f64::from(r2 % 1_000_000) / 1_000_000.0).sqrt() * sp * 1000.0) as i64;
    // A gun that has moved on since its shot (`shift.rs`).
    let gone = !guided && !marked && t.tac.stood.2 > tick;
    let (tx, tz) = if gone { (t.tac.stood.0, t.tac.stood.1) } else { (t.x, t.z) };
    let mut x = tx + (dx * rr as f64) as i32;
    let mut z = tz + (dz * rr as f64) as i32;
    if !guided && !gone && t.still_since + 1 >= tick && t.kind == EntityKind::Unit {
        // Led by 0.6 s of the target's current motion.
        let lead = i64::from(t.spec.speed_milli) * 6 / 10;
        x += (i64::from(t.tac.face.0) * lead / 1000) as i32;
        z += (i64::from(t.tac.face.1) * lead / 1000) as i32;
    }
    (x, z)
}

impl Game {
    /// Point defense against rounds in flight, then the rounds that land
    /// this tick. Damage goes into the step's tallies.
    pub(super) fn update_rounds(
        &mut self,
        damage: &mut BTreeMap<EntityId, i32>,
        hit_by: &mut BTreeMap<EntityId, (usize, EntityId)>,
        emp: &mut Vec<(EntityId, u32)>,
        burn: &mut Vec<(EntityId, i32, u32)>,
        pd_used: &mut Vec<(EntityId, (i32, i32))>,
    ) -> Vec<(EntityId, EntityId, (i32, i32), bool)> {
        let mut out = Vec::new();
        if self.rounds.is_empty() {
            return out;
        }
        let tick = self.tick;
        // Point defense: one round per ready site per tick.
        let sites = self.pd_sites();
        let mut down: Vec<(usize, (i32, i32))> = Vec::new();
        for site in sites {
            if pd_used.iter().any(|u| u.0 == site.0) {
                continue;
            }
            let pick = self.rounds.iter().enumerate().find(|(i, r)| {
                !r.nopd
                    && r.team != site.1
                    && r.lands > tick
                    && !down.iter().any(|d| d.0 == *i)
                    && {
                        let (x, z) = r.at(tick);
                        distance_sq(x, z, site.2, site.3) <= i64::from(site.4).pow(2)
                    }
            });
            let Some((i, r)) = pick else { continue };
            let at = r.at(tick);
            pd_used.push((site.0, at));
            let need = if r.scud {
                self.entities
                    .get(&site.0)
                    .and_then(|e| self.pd_of(e))
                    .and_then(|pd| pd["scud"].as_u64())
                    .unwrap_or(3) as u8
            } else {
                1
            };
            let r = &mut self.rounds[i];
            r.hits += 1;
            if r.hits >= need {
                down.push((i, at));
            }
        }
        down.sort_by_key(|d| std::cmp::Reverse(d.0));
        for (i, at) in down {
            let r = self.rounds.remove(i);
            self.events.push(GameEvent::RoundDown { round: r.id, at });
        }
        // Landings.
        let (landed, flying): (Vec<Round>, Vec<Round>) = std::mem::take(&mut self.rounds)
            .into_iter()
            .partition(|r| r.lands <= tick);
        self.rounds = flying;
        for mut r in landed {
            if r.home {
                if let Some(t) = self.entities.get(&r.target) {
                    if !airborne(t) && t.inside.is_none() {
                        r.to = (t.x, t.z);
                    }
                }
            }
            let mut struck = false;
            let gun = self.entities.get(&r.by);
            // Shells and rockets of guns, not grenades and missiles.
            let shell = r.by != 0
                && matches!(r.kind, DamageKind::Arty | DamageKind::Rocket | DamageKind::Thermo)
                && gun.is_none_or(super::edges::fires::is_arty);
            let hits: Vec<(EntityId, i32)> = self
                .entities
                .values()
                .filter(|t| {
                    t.hp > 0
                        && t.inside.is_none()
                        && !airborne(t)
                        && self.players[t.owner].team != r.team
                })
                .filter_map(|t| {
                    let dd = hypot(i64::from(t.x - r.to.0), i64::from(t.z - r.to.1));
                    let rad = i64::from(radius_of(t));
                    if r.splash > 0 {
                        if dd - rad * 6 / 10 > i64::from(r.splash) {
                            return None;
                        }
                    } else if dd > rad + 1000 {
                        return None;
                    }
                    let k = hillguns::corrected(self.terrain.as_ref(), gun, t, tick);
                    if t.id == r.target {
                        Some((t.id, (i64::from(r.damage) * k / 1000) as i32))
                    } else if r.splash > 0 {
                        let scale = if r.by == 0 { battery::bite(t.spec.class) } else { damage_multiplier_milli(r.kind, t.spec.class) };
                        Some((
                            t.id,
                            (i64::from(r.base) * i64::from(scale) / 1000 / 2
                                * t.perks.taken(r.kind, true)
                                / 1000
                                * hillguns::through_earth(t, r.kind)
                                / 1000
                                * k
                                / 1000) as i32,
                        ))
                    } else {
                        None
                    }
                })
                .collect();
            for (id, amount) in hits {
                if id == r.target {
                    struck = true;
                    if r.emp > 0 {
                        emp.push((id, r.emp));
                    }
                    if r.stun > 0 {
                        emp.push((id, r.stun));
                    }
                    if r.burn.1 > 0 {
                        burn.push((id, r.burn.0, r.burn.1));
                    }
                }
                *damage.entry(id).or_default() += amount;
                hit_by.insert(id, (r.owner, r.by));
            }
            out.push((r.by, r.target, r.to, struck));
            let burns = shell && self.scorch(r.owner, r.to, r.splash);
            if r.fire.0 > 0 && !burns {
                self.zones.push(FireZone {
                    x: r.to.0,
                    z: r.to.1,
                    r: r.fire.0,
                    dps: r.fire.1,
                    until: self.tick + u64::from(r.fire.2) * u64::from(TICKS_PER_SECOND),
                    team: r.team,
                    scorch: false,
                });
            }
            self.events.push(GameEvent::RoundLanded {
                round: r.id,
                at: r.to,
                kind: r.kind,
                splash_milli: r.splash,
                hit: struck,
                damage: r.damage,
            });
        }
        out
    }
}
