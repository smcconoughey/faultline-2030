//! Per-unit upgrades and the perks upgrades grant.
//!
//! Faction-wide upgrades (`tags`) and per-unit upgrades (`unit`) share one
//! pipeline: the stat multipliers go into the unit's [`UnitSpec`] (see
//! `powers::apply_upgrade`), and effects that are not plain stats live in
//! [`Perks`] on the entity, refreshed when it spawns and whenever its owner
//! finishes an upgrade.
//!
//! Perk keys in an upgrade definition:
//!
//! - `armor`, `bullet`, `blast`: damage taken from every hit, from small-arms
//!   fire (bullets, autocannon), and from splash weapons, as a multiplier;
//! - `heal`: healing rate multiplier for medics and repair vehicles;
//! - `det`: finds hidden units within this radius;
//! - `era`: reactive armour (as the T-90), `aps`: active protection (as the
//!   Armata), `regen`: repairs itself out of combat.
//! - `cap`: hauler capacity multiplier.
//! - `spy`: spy balloon payload level (see `airships.rs`).
//!
//! An upgrade can name a `needs` upgrade and a `req` building role.
use super::*;

/// Effects from upgrades that are not a [`UnitSpec`] stat. Multipliers are
/// thousandths; 0 means none (1000).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Perks {
    #[serde(default)]
    pub armor: u16,
    #[serde(default)]
    pub bullet: u16,
    #[serde(default)]
    pub blast: u16,
    #[serde(default)]
    pub heal: u16,
    #[serde(default)]
    pub det: u16,
    #[serde(default)]
    pub cap: u16,
    #[serde(default)]
    pub era: bool,
    #[serde(default)]
    pub aps: bool,
    #[serde(default)]
    pub regen: bool,
    #[serde(default)]
    pub spy: u8,
    /// Lives through one killing hit, fights better in a pack, picks targets
    /// of its own, steers past air defences (`national.rs`).
    #[serde(default)]
    pub spare: bool,
    #[serde(default)]
    pub pack: bool,
    #[serde(default)]
    pub hunt: bool,
    #[serde(default)]
    pub steer: bool,
}

impl Perks {
    fn mul(slot: &mut u16, k: f64) {
        let cur = if *slot == 0 { 1000.0 } else { f64::from(*slot) };
        *slot = (cur * k).round().clamp(1.0, 60000.0) as u16;
    }

    fn milli(v: u16) -> i64 {
        if v == 0 {
            1000
        } else {
            i64::from(v)
        }
    }

    /// Damage taken (thousandths) from a hit of `kind`, `splash` when the
    /// weapon has a blast radius.
    pub fn taken(&self, kind: DamageKind, splash: bool) -> i64 {
        let mut m = Self::milli(self.armor);
        if matches!(kind, DamageKind::Bullet | DamageKind::Autocannon) {
            m = m * Self::milli(self.bullet) / 1000;
        }
        if splash {
            m = m * Self::milli(self.blast) / 1000;
        }
        m
    }

    /// Healing rate multiplier.
    pub fn heal_mult(&self) -> f64 {
        Self::milli(self.heal) as f64 / 1000.0
    }

    fn add(&mut self, u: &serde_json::Value) {
        for (key, slot) in [
            ("armor", &mut self.armor),
            ("bullet", &mut self.bullet),
            ("blast", &mut self.blast),
            ("heal", &mut self.heal),
            ("cap", &mut self.cap),
        ] {
            if let Some(k) = u[key].as_f64() {
                Self::mul(slot, k);
            }
        }
        if let Some(d) = u["det"].as_f64() {
            self.det = self.det.max(d.round() as u16);
        }
        self.era |= json_truthy(&u["era"]);
        self.aps |= json_truthy(&u["aps"]);
        self.regen |= json_truthy(&u["regen"]);
        self.spare |= json_truthy(&u["spare"]);
        self.pack |= json_truthy(&u["pack"]);
        self.hunt |= json_truthy(&u["hunt"]);
        self.steer |= json_truthy(&u["steer"]);
        if let Some(l) = u["spy"].as_u64() {
            self.spy = self.spy.max(l.min(9) as u8);
        }
    }
}

/// Whether upgrade `u` covers the unit or building `def`: a per-unit upgrade
/// names its unit, a faction-wide one lists tags.
pub(crate) fn applies(u: &'static serde_json::Value, def: &'static serde_json::Value) -> bool {
    match u.look("unit").as_str() {
        Some(unit) => def.look("id") == unit || def.look("variant") == unit,
        None => u.look("tags")
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str())
            .any(|t| {
                def.look("tags")
                    .as_array()
                    .is_some_and(|a| a.iter().any(|x| x == t))
            }),
    }
}

fn catalog() -> &'static crate::data::GameCatalog {
    crate::data::GameCatalog::embedded()
}

impl Game {
    /// Perks a unit of `unit_id` gets from `owner`'s finished upgrades.
    pub fn unit_perks(&self, owner: usize, unit_id: &str) -> Perks {
        let mut p = Perks::default();
        let (Some(pl), Some(def)) = (self.players.get(owner), catalog().unit(unit_id)) else {
            return p;
        };
        for id in &pl.upgrades {
            if let Some(u) = catalog().upgrade(id) {
                if applies(u, def) {
                    p.add(u);
                }
            }
        }
        p
    }

    /// Whether `owner`'s force has a use for upgrade `u` at all.
    pub fn upgrade_open(&self, owner: usize, u: &serde_json::Value) -> bool {
        if !self.found_here(u) || u["id"].as_str().is_some_and(|id| self.left_alone(owner, id)) {
            return false;
        }
        let f = self.force(owner);
        let shelved = f["noUp"].as_array().is_some_and(|a| a.contains(&u["id"]));
        let trains = |unit: &str| {
            f["trains"]
                .as_object()
                .into_iter()
                .flat_map(|t| t.values())
                .any(|ids| ids.as_array().is_some_and(|a| a.iter().any(|v| v == unit)))
        };
        let fields = u["unit"].as_str().is_none_or(|unit| !json_truthy(&f["smart"]) && !self.lean(owner) || trains(unit));
        !shelved && fields && self.only_under(owner, u).is_none() && self.has_use(owner, u, trains)
    }

    /// Whether a general who goes without some units still has one that
    /// upgrade `u` does something for: those it is `of`, else its tags.
    fn has_use(&self, owner: usize, u: &serde_json::Value, trains: impl Fn(&str) -> bool) -> bool {
        if !self.lean(owner) {
            return true;
        }
        if let Some(of) = u["of"].as_array() {
            return of.iter().filter_map(|v| v.as_str()).any(trains);
        }
        u["unit"].is_string() || u["tags"].as_array().is_none_or(|t| t.is_empty() || self.fields_any(owner, t, u, u["bld"] == "navalyard"))
    }

    /// Whether `owner`'s roster has a unit with one of these tags that `fx`
    /// helps (more damage or range is nothing to an unarmed one), ashore or,
    /// for `ships`, from the naval yard.
    pub(crate) fn fields_any(&self, owner: usize, tags: &[serde_json::Value], fx: &serde_json::Value, ships: bool) -> bool {
        let guns = ["dmg", "range", "rof", "ammo"].iter().any(|k| !fx[k].is_null()) && ["hp", "speed", "sight"].iter().all(|k| fx[k].is_null());
        self.force(owner)["trains"]
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(role, _)| (*role == "navalyard") == ships)
            .filter_map(|(_, ids)| ids.as_array())
            .flatten()
            .filter_map(|id| catalog().unit(id.as_str()?))
            .filter(|d| !guns || d["w"].is_object())
            .any(|d| d["tags"].as_array().is_some_and(|have| have.iter().any(|t| tags.contains(t))))
    }

    /// Why `owner` cannot start upgrade `u` yet, if a prerequisite is
    /// missing: the upgrade it `needs`, or a `req` building.
    pub fn upgrade_blocker(&self, owner: usize, u: &serde_json::Value) -> Option<String> {
        let pl = self.players.get(owner)?;
        if let Some(gen) = self.only_under(owner, u) {
            return Some(format!("Only under {gen}"));
        }
        if self.lean(owner) && !self.upgrade_open(owner, u) {
            return Some("Your general has no use for it".into());
        }
        if let Some(need) = u["needs"].as_str() {
            if !pl.upgrades.contains(need) {
                let name = catalog()
                    .upgrade(need)
                    .and_then(|n| n["name"].as_str())
                    .unwrap_or(need);
                return Some(format!("Needs {name}"));
            }
        }
        if u.get("req").is_some_and(|r| !r.is_null()) && !self.requirements_met(owner, u.get("req"))
        {
            let role = u["req"].as_str().unwrap_or("");
            let name = catalog()
                .force_building(self.force(owner), role)
                .and_then(|b| b["name"].as_str())
                .unwrap_or(role);
            return Some(format!("Needs a {name}"));
        }
        None
    }

    /// The general whose signature unit this upgrade is for, if not `owner`'s own.
    pub fn only_under(&self, owner: usize, u: &serde_json::Value) -> Option<&'static str> {
        let def = catalog().unit(u["unit"].as_str()?)?;
        if self.commands(owner, def) {
            return None;
        }
        catalog().general(def["gen"].as_str()?)?["name"].as_str()
    }

    /// Refresh perks and hauler capacity on every unit `owner` has, after a
    /// new upgrade.
    pub(crate) fn refresh_perks(&mut self, owner: usize) {
        let ids: Vec<(EntityId, String)> = self
            .entities
            .values()
            .filter(|e| e.owner == owner && e.kind == EntityKind::Unit)
            .filter_map(|e| Some((e.id, e.catalog_id.clone()?)))
            .collect();
        for (id, unit) in ids {
            let perks = self.unit_perks(owner, &unit);
            if let Some(e) = self.entities.get_mut(&id) {
                if e.perks.cap != perks.cap {
                    let base = catalog_unit_capacity(Some(&unit));
                    e.cargo_capacity = (i64::from(base) * Perks::milli(perks.cap) / 1000) as i32;
                }
                e.perks = perks;
            }
        }
    }
}
