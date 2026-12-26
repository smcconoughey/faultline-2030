//! The four tank generals: Brandt's Thunder Run, Zhao's Twin Line, Crane's
//! Back to the Regiment and Orlov's Steamroller.

use super::*;
use serde_json::Value;

const TPS: u64 = TICKS_PER_SECOND as u64;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct State {}

fn tagged(e: &Entity, tags: &[&str]) -> bool {
    e.kind == EntityKind::Unit && abilities::unit_def(e).is_some_and(|d| tags.iter().any(|t| ai::tagged(d, t)))
}

impl Game {
    pub(super) fn edges_armor(&mut self) {}
}

/* ---- Thunder Run ---- */

/// `POW.thunder`, thousandths.
struct Run {
    speed: i64,
    rof: u64,
    take: i64,
    ticks: u64,
}

fn run() -> &'static Run {
    static RUN: std::sync::OnceLock<Run> = std::sync::OnceLock::new();
    RUN.get_or_init(|| {
        let p = crate::data::GameCatalog::embedded().power("thunder").unwrap_or(&Value::Null);
        let milli = |k: &str| (p[k].as_f64().unwrap_or(1.0) * 1000.0).round() as i64;
        Run { speed: milli("speed"), rof: milli("rof") as u64, take: milli("take"), ticks: milli("secs") as u64 * TPS / 1000 }
    })
}

fn charging(e: &Entity) -> bool {
    e.tac.edge.as_ref().is_some_and(|s| s.rush)
}

/// Each tick, before it moves and fires: loads faster, until the run is over.
pub(crate) fn charge(e: &mut Entity, tick: u64) {
    let Some(s) = e.tac.edge.as_mut().filter(|s| s.rush) else { return };
    if s.until <= tick {
        s.rush = false;
        return;
    }
    let more = run().rof.saturating_sub(1000);
    if e.cooldown > 0 && (tick + 1) * more / 1000 != tick * more / 1000 {
        e.cooldown -= 1;
    }
}

pub(crate) fn pace(e: &Entity, speed: i32) -> i32 {
    if charging(e) { (i64::from(speed) * run().speed / 1000) as i32 } else { speed }
}

pub(crate) fn shrug(e: &Entity, damage: i32) -> i32 {
    if charging(e) { (i64::from(damage) * run().take / 1000) as i32 } else { damage }
}

/// Fewer than this are no charge worth the wait for the next one.
const CHARGE: usize = 3;

impl Game {
    pub(crate) fn thunder_run(&mut self, owner: usize, x: i32, z: i32, r: i32) -> Result<(), GameError> {
        let until = self.tick + run().ticks;
        let mut any = false;
        for e in self.entities.values_mut().filter(|e| e.owner == owner && e.inside.is_none() && e.hp > 0) {
            if tagged(e, &["tank", "ifv"]) && distance_sq(e.x, e.z, x, z) <= i64::from(r).pow(2) {
                let s = share(e);
                (s.rush, s.until) = (true, until);
                any = true;
            }
        }
        if any { Ok(()) } else { Err(GameError::PowerUnavailable) }
    }

    /// Computer players: Brandt's researches it as soon as there are tanks to
    /// send, and calls it when enough of them stand before something worth it.
    pub(in crate::sim) fn bot_tanks(&mut self, owner: usize) {
        if self.edge_is(owner, "thunder").is_none() {
            return;
        }
        let Some(slot) = self.players[owner].powers.iter().find(|s| s.id == "thunder").cloned() else { return };
        let Some(p) = crate::data::GameCatalog::embedded().power("thunder") else { return };
        let tanks: Vec<(i32, i32)> = self
            .entities
            .values()
            .filter(|e| e.owner == owner && e.inside.is_none() && tagged(e, &["tank", "ifv"]))
            .map(|e| (e.x, e.z))
            .collect();
        if !self.players[owner].researched_powers.get("thunder").copied().unwrap_or(false) {
            let price = p["res"].as_f64().unwrap_or(0.0) as i32;
            if tanks.len() < 2 || self.researching(owner, "thunder") || self.players[owner].credits < price + 200 {
                return;
            }
            let works = self.entities.values().find(|b| {
                b.owner == owner
                    && b.kind == EntityKind::Building
                    && b.construction.is_none()
                    && b.research.is_none()
                    && abilities::unit_def(b).is_some_and(|d| d["role"] == p["bld"])
            });
            if let Some(building) = works.map(|b| b.id) {
                let _ = self.command(owner, Command::Research { building, power_id: "thunder".into() });
            }
            return;
        }
        if slot.left > 0 || tanks.len() < CHARGE {
            return;
        }
        let r = (p["r"].as_f64().unwrap_or(0.0) * 1000.0) as i64;
        let around = |at: (i32, i32), d: i64| tanks.iter().filter(|t| distance_sq(t.0, t.1, at.0, at.1) <= d * d).count();
        let Some((n, _, at)) = tanks.iter().enumerate().map(|(i, &at)| (around(at, r * 3 / 4), std::cmp::Reverse(i), at)).max() else { return };
        // Most of what he has, unless it is a lot already.
        if n < CHARGE || n < 8 && n * 2 < tanks.len() {
            return;
        }
        let team = self.players[owner].team;
        let foes: i32 = self
            .entities
            .values()
            .filter(|e| e.hp > 0 && e.inside.is_none() && self.players[e.owner].team != team && distance_sq(e.x, e.z, at.0, at.1) <= 45_000 * 45_000)
            .filter(|e| e.spec.damage > 0 || e.kind == EntityKind::Building)
            .filter(|e| if e.kind == EntityKind::Building { self.explored(team, e.x, e.z) } else { self.sees(team, e) })
            .map(|e| e.spec.cost)
            .sum();
        if foes >= 1200 {
            let _ = self.command(owner, Command::ActivatePower { power_id: "thunder".into(), x: at.0, z: at.1 });
        }
    }
}
