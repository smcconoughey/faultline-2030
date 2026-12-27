//! What special operations troops do that others don't:
//!
//! - storming (`storm`, seconds a room): sent at a building held by enemy
//!   soldiers, or finding one close by, they go in by the door. Once they are
//!   within eight metres nobody inside shoots any more; room by room the men are
//!   thrown out, hurt and dazed. An emptied town building is theirs;
//! - charges (`c4`): sent at a building, a ship or an aircraft on the ground,
//!   they walk up to it, set the charge, get clear, and it goes off;
//! - swimming (`swim`): water is a way for them like any other, only slower,
//!   and in it they are found only from close by;
//! - low flight (`mods.low` of a general, share of the reach): air defense on
//!   the ground reaches those aircraft only from nearer.
use super::*;
use crate::terrain::Foot;

/// How far off somebody looking for a fight still goes for the door.
const NEAR: i64 = 16_000;
/// From here on the men inside keep their heads down.
const FLASH: i64 = 8000;
/// Thrown out, a man needs this long to come round.
const DAZED: u64 = 75;
/// Where they wait for the charge to go off.
const CLEAR: i64 = 13_000;

pub(super) fn foot_of(e: &Entity) -> Foot {
    if e.spec.class != UnitClass::Infantry {
        waters::foot(e)
    } else if abilities::unit_def(e).is_some_and(|d| tactics::has(d.look("swim"))) {
        Foot::Fins
    } else {
        Foot::Boots
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Job {
    Storm,
    Charge,
}

/// The work `e`, sent at `t` (`told`) or having found it, does up close
/// instead of shooting. `held`: carriers with somebody inside.
pub(super) fn job(e: &Entity, t: &Entity, told: bool, held: &BTreeSet<EntityId>, tick: u64) -> Option<Job> {
    if e.spec.class != UnitClass::Infantry || e.inside.is_some() {
        return None;
    }
    let d = abilities::unit_def(e)?;
    let building = t.kind == EntityKind::Building;
    if building && tactics::has(&d["storm"]) && held.contains(&t.id) && (told || distance_sq(e.x, e.z, t.x, t.z) < NEAR * NEAR) {
        Some(Job::Storm)
    } else if told && d["c4"].is_object() && tick >= e.tac.c4_ready && (building || t.parked || naval::is_naval(t)) {
        Some(Job::Charge)
    } else {
        None
    }
}

/// Close enough to put a hand on it.
pub(super) fn at_hand(e: &Entity, t: &Entity) -> bool {
    if t.kind == EntityKind::Building {
        return footprint::beside(t, e.x, e.z, 4500);
    }
    let r = abilities::unit_def(t).and_then(|d| d["r"].as_f64()).unwrap_or(1.5);
    distance_sq(e.x, e.z, t.x, t.z) < ((r * 1000.0) as i64 + 2500).pow(2)
}

pub(super) fn flashed(e: &Entity, t: &Entity) -> bool {
    t.kind == EntityKind::Building && footprint::beside(t, e.x, e.z, FLASH)
}

impl Game {
    fn set_charge(&mut self, by: EntityId, target: EntityId, dmg: i32, team: u8, secs: f64) {
        let Some(t) = self.entities.get(&target) else { return };
        let d = abilities::unit_def(t);
        let r = d.and_then(|d| d["size"].as_f64().or(d["r"].as_f64())).unwrap_or(2.0).max(2.0);
        let kind = if t.kind == EntityKind::Building { DamageKind::Charge } else { DamageKind::Kamikaze };
        self.events.push(GameEvent::ChargeSet { by, target, at: (t.x, t.z), ticks: (secs * f64::from(TICKS_PER_SECOND)) as u32 });
        self.later(secs, powers::Effect::Homing { target, r: (r * 1000.0) as i32, dmg, kind, team, mk: 0 });
    }

    /// A person's SEALs hold their fire while no enemy sees them, unless they
    /// are told to attack or somebody has just hit them.
    pub(super) fn lies_low(&self, e: &Entity) -> bool {
        // Hale's patrols are there to look, not to shoot; a computer player's
        // while they are out on their own.
        let eyes = abilities::unit_def(e).is_some_and(|d| tactics::has(&d["infil"])) && self.edge_is(e.owner, "eyes").is_some();
        if !eyes && !abilities::unit_def(e).is_some_and(|d| tactics::has(&d["quiet"])) {
            return false;
        }
        // Aboard it is the helicopter they see, not the man on the bench.
        let e = e.inside.and_then(|c| self.entities.get(&c)).unwrap_or(e);
        (!self.bots.contains_key(&e.owner) || eyes && e.tac.raid)
            && self.tick > e.hit_at + 4 * u64::from(TICKS_PER_SECOND)
            && !self.players.iter().any(|p| p.team != self.players[e.owner].team && self.sees(p.team, e))
    }

    /// Share of its reach (thousandths) air defense on the ground has against
    /// each player's low-flying aircraft.
    pub(super) fn low_flight(&self) -> Vec<i64> {
        let catalog = crate::data::GameCatalog::embedded();
        self.players
            .iter()
            .map(|p| catalog.general(&p.general).and_then(|g| g["mods"]["low"]["heli"].as_f64()).map_or(1000, |k| (k * 1000.0) as i64))
            .collect()
    }

    /// Those with a hand on what they were sent at, and buildings being stormed.
    pub(super) fn step_jobs(&mut self, jobs: Vec<(EntityId, EntityId, Job)>, flashed: BTreeSet<EntityId>) {
        let tick = self.tick;
        for u in self.entities.values_mut() {
            if u.inside.is_some_and(|c| flashed.contains(&c)) {
                u.tac.pin_until = u.tac.pin_until.max(tick + 10);
                u.cooldown = u.cooldown.max(10);
            }
        }
        for (id, target, job) in jobs {
            let Some(e) = self.entities.get_mut(&id) else { continue };
            if e.tac.work_on != target {
                (e.tac.work_on, e.tac.work) = (target, 0);
            }
            e.tac.work += 1;
            e.path.clear();
            let (work, owner, at) = (e.tac.work, e.owner, (e.x, e.z));
            let Some(d) = abilities::unit_def(e) else { continue };
            let Some(t) = self.entities.get(&target).cloned() else { continue };
            let ticks = |v: &serde_json::Value| ((v.as_f64().unwrap_or(1.0) * f64::from(TICKS_PER_SECOND)) as u32).max(1);
            match job {
                Job::Storm if work % ticks(&d["storm"]) == 0 => {
                    let inside = self.occupants(&t);
                    if let Some(&out) = inside.first() {
                        self.bail_out(vec![out], at.0, at.1, -1500);
                        if let Some(u) = self.entities.get_mut(&out) {
                            u.hit_at = tick;
                            u.tac.pin_until = tick + DAZED;
                            u.cooldown = u.cooldown.max(DAZED as u32);
                        }
                        self.events.push(GameEvent::Exited { id: out, carrier: target });
                        self.events.push(GameEvent::Suppressed { id: out });
                    }
                    if inside.len() <= 1 {
                        if let Some(e) = self.entities.get_mut(&id).filter(|_| civ::is_civ(&t)) {
                            e.order = Order::Enter { target };
                            e.resume = None;
                            e.leash = None;
                        }
                    }
                }
                Job::Charge if work >= ticks(&d["c4"]["plant"]) => {
                    let c = &d["c4"];
                    let dmg = c["dmg"].as_f64().unwrap_or(0.0) as i32;
                    let ready = tick + u64::from(ticks(&c["cd"]));
                    self.set_charge(id, target, dmg, self.players[owner].team, c["fuse"].as_f64().unwrap_or(4.0));
                    let (dx, dz) = (i64::from(at.0 - t.x), i64::from(at.1 - t.z));
                    let len = (isqrt((dx * dx + dz * dz) as u64) as i64).max(1);
                    let h = self.half_extent_milli;
                    let e = self.entities.get_mut(&id).expect("listed");
                    e.tac.c4_ready = ready;
                    e.tac.work = 0;
                    e.order = Order::Move {
                        x: (e.x + (dx * CLEAR / len) as i32).clamp(-h, h),
                        z: (e.z + (dz * CLEAR / len) as i32).clamp(-h, h),
                    };
                }
                _ => {}
            }
        }
    }
}
