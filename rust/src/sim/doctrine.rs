//! Faction doctrines (`CHOICE` / the `choose` command) and Coalition vehicle
//! kits (`KIT` / the `kit` command), ported from `src/sim.js`.
//!
//! Doctrines: Coalition Combined Arms (`arms`), Precision Strike (`prec`),
//! Expeditionary (`log`); Meridian Overcharge (`oc`) / Normal Load (`safe`);
//! Ashfall AP Rockets (`ap`), Camo Netting (`camo`), EMP Warheads (`emp`).
//! Kits: Trophy APS (`aps`), Recon Drone (`scout`), Repair Drone (`fix`).

use crate::data::Look;
use super::abilities::unit_def;
use super::{
    DamageKind, Entity, EntityId, EntityKind, Game, GameError, GameEvent, TICKS_PER_SECOND,
};

const TPS: u64 = TICKS_PER_SECOND as u64;

fn catalog() -> &'static crate::data::GameCatalog {
    crate::data::GameCatalog::embedded()
}

fn has_tag(def: Option<&serde_json::Value>, tag: &str) -> bool {
    def.and_then(|d| d["tags"].as_array())
        .is_some_and(|t| t.iter().any(|v| v == tag))
}

/// Ground units move 10% faster under Combined Arms.
fn arms_speed(spec: &mut super::UnitSpec, on: bool) {
    spec.speed_milli = if on {
        spec.speed_milli * 11 / 10
    } else {
        spec.speed_milli * 10 / 11
    };
}
/// Weapons reach 12% farther under Precision Strike.
fn prec_range(spec: &mut super::UnitSpec, on: bool) {
    let f = |v: i32| if on { v * 112 / 100 } else { v * 100 / 112 };
    spec.range_milli = f(spec.range_milli);
    spec.secondary_range_milli = f(spec.secondary_range_milli);
}

impl Game {
    /// The doctrine a player runs, if any.
    pub fn choice(&self, owner: usize) -> Option<&str> {
        self.players.get(owner).and_then(|p| p.choice.as_deref())
    }

    /// Whether doctrine `o` is one for `owner`'s general, and does anything
    /// for the units they have.
    pub fn choice_open(&self, owner: usize, o: &serde_json::Value) -> bool {
        o["gen"].as_str().is_none_or(|g| g == self.players[owner].general)
            && (!self.lean(owner)
                || o["fx"].as_array().is_none_or(|fx| {
                    fx.iter().any(|x| x["tags"].as_array().is_none_or(|t| self.fields_any(owner, t, x, false)))
                }))
    }

    /// Pick (or swap) a doctrine.
    pub(crate) fn choose(&mut self, owner: usize, id: &str) -> Result<(), GameError> {
        let faction = self.players[owner].faction.key();
        let c = &catalog().raw()["choices"][faction];
        let opt = c["opts"]
            .as_array()
            .and_then(|o| o.iter().find(|o| o["id"] == id))
            .filter(|o| self.choice_open(owner, o))
            .ok_or(GameError::InvalidCommand)?;
        let req = c["req"].as_str().unwrap_or("");
        let swap = c["swap"].as_f64().unwrap_or(0.0);
        let p = &self.players[owner];
        if !self.has_completed_role(owner, req)
            || p.choice.as_deref() == Some(id)
            || p.choice_until > self.tick
            || (swap == 0.0 && p.choice.is_some())
        {
            return Err(GameError::InvalidCommand);
        }
        let was = p.choice.clone();
        let (arms0, arms1) = (was.as_deref() == Some("arms"), id == "arms");
        let (prec0, prec1) = (was.as_deref() == Some("prec"), id == "prec");
        for e in self
            .entities
            .values_mut()
            .filter(|e| e.owner == owner && e.kind == EntityKind::Unit)
        {
            let fly = unit_def(e).is_some_and(|d| d["fly"] == true);
            if arms0 != arms1 && !fly {
                arms_speed(&mut e.spec, arms1);
            }
            if prec0 != prec1 {
                prec_range(&mut e.spec, prec1);
            }
        }
        let p = &mut self.players[owner];
        p.choice = Some(id.to_owned());
        p.choice_until = self.tick + (swap * TPS as f64) as u64;
        // Data-driven doctrines (`fx`) are permanent picks: apply once.
        self.apply_choice_fx(owner);
        self.events.push(GameEvent::DoctrineChosen {
            owner,
            id: id.to_owned(),
            name: opt["name"].as_str().unwrap_or(id).to_owned(),
        });
        Ok(())
    }

    /// Doctrine effects on a freshly built unit's stats.
    pub(crate) fn doctrine_outfit(&self, owner: usize, unit_id: &str, spec: &mut super::UnitSpec) {
        let fly = catalog().unit(unit_id).is_some_and(|d| d["fly"] == true);
        match self.choice(owner) {
            Some("arms") if !fly => arms_speed(spec, true),
            Some("prec") => prec_range(spec, true),
            _ => {}
        }
    }

    /// Fit a Coalition vehicle kit to every selected vehicle that has none.
    pub(crate) fn give_kit(
        &mut self,
        owner: usize,
        ids: &[EntityId],
        id: &str,
    ) -> Result<(), GameError> {
        let kit = &catalog().raw()["kits"][id];
        if !kit.is_object() || !self.players[owner].faction.has_trait("kits") {
            return Err(GameError::InvalidCommand);
        }
        let cost = kit["cost"].as_f64().unwrap_or(0.0) as i32;
        let mut any = false;
        // A kit made for one unit turns it into a variant of itself.
        if let (Some(from), Some(to)) = (kit["for"].as_str(), kit["to"].as_str()) {
            for uid in ids {
                if self.players[owner].credits < cost {
                    break;
                }
                if !self.entities.get(uid).is_some_and(|e| e.owner == owner && e.kit.is_none() && e.catalog_id.as_deref() == Some(from)) {
                    continue;
                }
                let spec = super::UnitSpec::from_catalog(to).ok_or(GameError::InvalidUnit)?;
                let mut spec = self.outfit(owner, to, spec);
                self.doctrine_outfit(owner, to, &mut spec);
                let perks = self.unit_perks(owner, to);
                let e = self.entities.get_mut(uid).expect("checked");
                e.hp = (i64::from(e.hp) * i64::from(spec.hp) / i64::from(e.spec.hp.max(1))).max(1) as i32;
                e.spec = spec;
                e.perks = perks;
                e.catalog_id = Some(to.to_owned());
                e.kit = Some(id.to_owned());
                self.players[owner].credits -= cost;
                self.events.push(GameEvent::KitFitted { id: *uid, owner, kit: id.to_owned() });
                any = true;
            }
            return if any { Ok(()) } else { Err(GameError::InvalidCommand) };
        }
        for uid in ids {
            if self.players[owner].credits < cost {
                break;
            }
            let Some(e) = self.entities.get_mut(uid) else {
                continue;
            };
            let def = unit_def(e);
            if e.owner != owner
                || e.kit.is_some()
                || e.kind != EntityKind::Unit
                || def.is_some_and(|d| d["fly"] == true || !d["role"].is_null())
                || !has_tag(def, "veh")
            {
                continue;
            }
            e.kit = Some(id.to_owned());
            self.players[owner].credits -= cost;
            self.events.push(GameEvent::KitFitted {
                id: *uid,
                owner,
                kit: id.to_owned(),
            });
            any = true;
        }
        if any {
            Ok(())
        } else {
            Err(GameError::InvalidCommand)
        }
    }

    /// Whether `e` carries the scout kit (sight +35%, detects hidden units).
    pub(crate) fn scout_kit(e: &Entity) -> bool {
        e.kit.as_deref() == Some("scout")
    }

    /// Once a second: repair drones and Expeditionary self-repair, and
    /// Overcharge slowly burning down Power Blocks.
    pub(crate) fn update_doctrines(&mut self) {
        let tick = self.tick;
        let choices: Vec<Option<String>> = self.players.iter().map(|p| p.choice.clone()).collect();
        let logi: Vec<bool> = self.players.iter().map(|p| p.logi).collect();
        for e in self.entities.values_mut() {
            if (tick + u64::from(e.id)) % TPS != 0 || e.hp <= 0 {
                continue;
            }
            let ch = choices.get(e.owner).and_then(|c| c.as_deref());
            if e.kind == EntityKind::Unit
                && (e.kit.as_deref() == Some("fix") || ch == Some("log") || e.perks.regen || unit_def(e).is_some_and(|d| d["mend"].is_i64()))
                && e.hp < e.spec.hp
                && tick.saturating_sub(e.hit_at) > 6 * TPS
                && e.fired_at.is_none_or(|f| tick.saturating_sub(f) > 4 * TPS)
            {
                // Operators dress their own wounds, three times as fast.
                let k = unit_def(e).and_then(|d| d["mend"].as_i64()).unwrap_or(12) as i32;
                e.hp = (e.hp + (e.spec.hp * k / 1000).max(1)).min(e.spec.hp);
            }
            // Logistics AI: builders and haulers patch themselves up.
            if e.kind == EntityKind::Unit
                && logi.get(e.owner).copied().unwrap_or(false)
                && unit_def(e).is_some_and(|d| !d["role"].is_null())
                && e.hp < e.spec.hp
                && tick.saturating_sub(e.hit_at) > 4 * TPS
            {
                e.hp = (e.hp + (e.spec.hp * 15 / 1000).max(1)).min(e.spec.hp);
            }
            if e.kind == EntityKind::Building
                && ch == Some("oc")
                && e.construction.is_none()
                && unit_def(e).is_some_and(|d| d["role"] == "power")
                && e.hp * 10 > e.spec.hp * 3
            {
                e.hp -= (e.spec.hp * 4 / 1000).max(1);
            }
        }
    }
}

/// Doctrine and kit changes to one hit's damage, in thousandths, plus a stun
/// in ticks (EMP Warheads). `aps` is true when the target's active
/// protection swallows the hit (the caller zeroes it and restarts the APS).
pub(crate) struct HitMods {
    pub milli: i64,
    pub stun: u32,
    pub aps: bool,
    /// Something active protection could stop at all.
    pub guided: bool,
}

/// An escort whose active protection also covers the vehicles beside it
/// (`guard` in data.js, metres).
pub(crate) struct Guard {
    id: EntityId,
    owner: usize,
    at: (i32, i32),
    r: i64,
}

/// The guard that stops a guided hit on `t`: the first one near with its
/// protection ready.
pub(crate) fn guard_for(guards: &[Guard], t: &Entity, spent: &[EntityId]) -> Option<EntityId> {
    if t.kind != EntityKind::Unit || t.spec.class == super::UnitClass::Infantry || super::airborne(t) {
        return None;
    }
    guards
        .iter()
        .find(|g| g.owner == t.owner && g.id != t.id && !spent.contains(&g.id) && super::distance_sq(g.at.0, g.at.1, t.x, t.z) < g.r * g.r)
        .map(|g| g.id)
}

impl Game {
    pub(crate) fn aps_guards(&self) -> Vec<Guard> {
        self.entities
            .values()
            .filter(|e| e.kind == EntityKind::Unit && e.aps_ready <= self.tick && e.emp_ticks == 0 && e.inside.is_none())
            .filter_map(|e| {
                let r = unit_def(e)?.look("guard").as_f64()?;
                Some(Guard { id: e.id, owner: e.owner, at: (e.x, e.z), r: (r * 1000.0) as i64 })
            })
            .collect()
    }
}

pub(crate) fn hit_mods(
    choices: &[Option<String>],
    src: &Entity,
    t: &Entity,
    kind: DamageKind,
    tick: u64,
) -> HitMods {
    let mut m = 1000;
    let mut stun = 0;
    let sc = choices.get(src.owner).and_then(|c| c.as_deref());
    let tc = choices.get(t.owner).and_then(|c| c.as_deref());
    let td = unit_def(t);
    if t.kind == EntityKind::Unit && tc == Some("arms") {
        m = m * 870 / 1000;
    }
    if t.bagged && src.spec.splash_milli == 0 {
        m = m * 750 / 1000;
    }
    let sid = src.catalog_id.as_deref().unwrap_or("");
    if sc == Some("ap")
        && td.is_some_and(|d| d["armor"] == "heavy")
        && matches!(sid, "a_rpg" | "a_t55" | "a_technical")
    {
        m = m * 1250 / 1000;
    }
    if sc == Some("emp") && matches!(sid, "a_grad" | "a_scud" | "a_shahed") && !super::airborne(t) {
        stun = if t.kind == EntityKind::Building {
            6 * TPS as u32
        } else {
            3 * TPS as u32
        };
        if tc == Some("oc") && t.kind == EntityKind::Building {
            stun *= 2;
        }
    }
    let has_aps = t.kit.as_deref() == Some("aps")
        || t.perks.aps
        || td.is_some_and(|d| d["aps"].as_f64().is_some());
    let guided = matches!(kind, DamageKind::Missile | DamageKind::Kamikaze);
    let tandem = unit_def(src).is_some_and(|d| d["w"]["tandem"] == true || d["w"]["tandem"] == 1);
    let aps = has_aps && guided && !tandem && tick >= t.aps_ready;
    HitMods {
        milli: m,
        stun,
        aps,
        guided: guided && !tandem,
    }
}

/// Seconds until the APS on `e` is ready again after an interception.
pub(crate) fn aps_cooldown(e: &Entity) -> u64 {
    if e.kit.as_deref() == Some("aps") {
        12 * TPS
    } else {
        (unit_def(e).and_then(|d| d["aps"].as_f64()).unwrap_or(10.0) * TPS as f64) as u64
    }
}
