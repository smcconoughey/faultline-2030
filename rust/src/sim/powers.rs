//! Generals, ranks, research, upgrades and general powers, after the JS
//! `usePower`, `research`/`upgrade` commands, `applyUp` and the rank and
//! cooldown upkeep in `step()` (`src/sim.js`).
//!
//! - Each player has a general (by seat, like the JS skirmish setup). The
//!   general's three powers unlock at ranks 0, 1 and 2; the faction's own
//!   powers at rank 0. Every power except the superweapon ones must first be
//!   researched at the building the catalog names; superweapon powers
//!   (`gate`) charge while their building stands.
//! - Rank comes from experience: 1.5 a second, half the cost of every enemy
//!   unit or building killed, 300 per derrick captured.
//! - Upgrades are researched at a building and change existing and future
//!   units with matching tags (health, damage, range, sight, speed, rate of
//!   fire). General modifiers change cost, build time, health, damage,
//!   range, speed, sight and power cooldowns.
//! - Strikes are delayed blasts with distance falloff (bombs, artillery,
//!   missiles), some leave fires; reinforcement powers bring catalog units.
//!
//! Directions that JS takes from `Math.cos/sin` of a random angle use the
//! 32-direction table, as the bot does, so results stay identical across
//! platforms (they are not bit-identical to the JS game).
use super::ai::DIRS;
use super::aircraft::airborne as aircraft_airborne;
use super::*;
use std::collections::BTreeSet;

const TPS: u64 = TICKS_PER_SECOND as u64;
/// Experience needed for ranks 1 and 2 (JS `RANK_XP`), in thousandths.
pub const RANK_XP: [i64; 2] = [2_000_000, 8_000_000];
/// Buildings the Ashfall intelligence power cannot turn (JS `NOTURN`).
const NO_TURN: &[&str] = &["hq", "super", "intel", "airfield", "derrick"];

/// One general power a player can call in.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct PowerSlot {
    pub id: String,
    /// Mark bought (0 or 1 = Mark I, then 2, 3).
    #[serde(default)]
    pub mk: u8,
    /// Rank needed (general powers 0, 1, 2; faction powers 0).
    pub tier: u8,
    /// Recharge left, in quarter ticks (a relay recharges 25% faster).
    pub left: u32,
    pub max: u32,
}

impl PowerSlot {
    /// Seconds until the power can be used again.
    pub fn seconds_left(&self) -> f64 {
        f64::from(self.left) / 4.0 / TPS as f64
    }
}

/// Research under way in a building: a power, or an upgrade.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Research {
    pub id: String,
    pub upgrade: bool,
    pub ticks_left: u32,
    pub ticks_total: u32,
}

/// Something a power does later: a blast when a bomb lands, reinforcements
/// arriving, a building changing sides.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Effect {
    Blast {
        x: i32,
        z: i32,
        r: i32,
        dmg: i32,
        kind: DamageKind,
        team: u8,
        /// Damage at the edge is (1000 - falloff) thousandths.
        falloff: i32,
        /// (radius, damage per second, seconds) of a fire left behind.
        burn: Option<(i32, i32, u32)>,
        /// Power mark (2 or 3 breach defenses); 0 or 1 for none.
        #[serde(default)]
        mk: u8,
        /// Point-defense hits it takes to shoot it down on the way in
        /// (0: cannot be intercepted).
        #[serde(default)]
        pd: u8,
    },
    /// A missile that follows its target and bursts on it if it still stands.
    Homing {
        target: EntityId,
        r: i32,
        dmg: i32,
        kind: DamageKind,
        team: u8,
        #[serde(default)]
        mk: u8,
    },
    /// A sapper's tunnel charge under `target`, lost if the sapper is.
    Dig {
        by: EntityId,
        target: EntityId,
        dmg: i32,
        team: u8,
    },
    Credits {
        owner: usize,
        amount: i32,
        #[serde(default)]
        at: (i32, i32),
    },
    Reinforce {
        owner: usize,
        units: Vec<String>,
        x: i32,
        z: i32,
        /// Arrive around this point instead of the headquarters.
        at: Option<(i32, i32)>,
        attack_move: bool,
    },
    /// A trained unit comes down at the rally point (`edges/air.rs`).
    Jump { owner: usize, unit: String, x: i32, z: i32 },
    DroneStrike {
        owner: usize,
        team: u8,
        x: i32,
        z: i32,
        r: i32,
        /// Six lighter Brimstones, vehicles first, instead of three Hellfires.
        #[serde(default)]
        six: bool,
    },
    /// One missile of a salvo that sorts its own targets: it takes the most
    /// valuable enemy still standing in the area when it arrives.
    Sorted {
        team: u8,
        x: i32,
        z: i32,
        r: i32,
        dmg: i32,
        mk: u8,
    },
    Jam {
        team: u8,
        x: i32,
        z: i32,
        r: i32,
    },
    Wave {
        owner: usize,
        building: EntityId,
        x: i32,
        z: i32,
        r: i32,
        index: usize,
        targets: Vec<EntityId>,
    },
    Turn {
        target: EntityId,
        from: usize,
        to: usize,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Pending {
    pub at: u64,
    pub effect: Effect,
}

/// A burning area: damages enemies every half second until `until`.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct FireZone {
    pub x: i32,
    pub z: i32,
    pub r: i32,
    pub dps: i32,
    pub until: u64,
    pub team: u8,
    /// Left by Volkova's guns: patches close together are one.
    #[serde(default)]
    pub scorch: bool,
}

/// An area a team sees for a while (recon).
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Reveal {
    pub team: u8,
    pub x: i32,
    pub z: i32,
    pub r: i32,
    pub until: u64,
}

fn catalog() -> &'static crate::data::GameCatalog {
    crate::data::GameCatalog::embedded()
}

fn tags(def: &serde_json::Value) -> impl Iterator<Item = &str> {
    def["tags"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str())
}

fn has_tag(def: &serde_json::Value, tag: &str) -> bool {
    tags(def).any(|t| t == tag)
}

/// General modifier `kind` for a unit or building (JS `mod`).
pub fn general_mod(general: &str, kind: &'static str, def: &serde_json::Value, extra: Option<&str>) -> f64 {
    mods_value(catalog().general(general).map(|g| g.look("mods").look(kind)), def, extra)
}

/// The faction's own standing modifier `kind` (`factions.<f>.mods`, the
/// same shape as a general's): the national specialty.
pub fn faction_mod(faction: Faction, kind: &'static str, def: &serde_json::Value, extra: Option<&str>) -> f64 {
    mods_value(catalog().faction(faction.key()).map(|f| f.look("mods").look(kind)), def, extra)
}

fn mods_value(m: Option<&serde_json::Value>, def: &serde_json::Value, extra: Option<&str>) -> f64 {
    let Some(m) = m.filter(|m| m.is_object()) else {
        return 1.0;
    };
    let mut v = m["all"].as_f64().unwrap_or(1.0);
    for t in tags(def) {
        if let Some(k) = m[t].as_f64() {
            v *= k;
        }
    }
    if let Some(k) = extra.and_then(|e| m[e].as_f64()) {
        v *= k;
    }
    v
}

fn seconds(s: f64) -> u64 {
    (s * TPS as f64).round() as u64
}

/// Entity radius in milli-units from the catalog.
pub(super) fn radius_of(e: &Entity) -> i32 {
    let r = abilities::unit_def(e)
        .and_then(|d| d.look("r").as_f64())
        .unwrap_or(if e.kind == EntityKind::Building {
            3.0
        } else {
            0.8
        });
    (r * 1000.0) as i32
}

pub(super) fn hypot(dx: i64, dz: i64) -> i64 {
    isqrt((dx * dx + dz * dz) as u64) as i64
}

/// A stick of bombs walked across the target, or a line charge thrown out in
/// front (`from`): blasts `step` apart along the line of flight, `gap` seconds
/// between them, the first after `fall`.
pub(super) fn line_of_blasts(
    e: &Entity,
    t: &Entity,
    line: &serde_json::Value,
    w: UnitSpec,
    team: u8,
    tick: u64,
) -> Vec<Pending> {
    let num = |k: &str, d: f64| line[k].as_f64().unwrap_or(d);
    let (n, step) = (line["n"].as_u64().unwrap_or(8) as i32, num("step", 3.0) * 1000.0);
    let (dx, dz) = (f64::from(t.x - e.x), f64::from(t.z - e.z));
    let l = (dx * dx + dz * dz).sqrt().max(1.0);
    let (ux, uz) = (dx / l, dz / l);
    // Centred on the target, unless it starts at the vehicle.
    let first = match line["from"].as_f64() {
        Some(f) => f * 1000.0,
        None => l - step * f64::from(n - 1) / 2.0,
    };
    let dmg = (i64::from(w.damage) * i64::from(field::rank_damage(e)) / 1000) as i32;
    (0..n)
        .map(|i| {
            let d = first + step * f64::from(i);
            Pending {
                at: tick + seconds(num("fall", 1.0) + f64::from(i) * num("gap", 0.1)).max(1),
                effect: Effect::Blast {
                    x: e.x + (ux * d) as i32,
                    z: e.z + (uz * d) as i32,
                    r: w.splash_milli,
                    dmg,
                    kind: w.damage_kind,
                    team,
                    falloff: 600,
                    burn: None,
                    mk: 0,
                    pd: 0,
                },
            }
        })
        .collect()
}

impl Game {
    /// Airborne vehicles skip the drive: an aircraft takes them to the rally
    /// point and they come down on parachutes, if their side can see it and
    /// there is ground to land on.
    pub(super) fn drop_in(&mut self, owner: usize, unit: &str, rally: Option<(i32, i32)>) -> bool {
        const FLIGHT: f64 = 6.0;
        let Some((x, z)) = rally else { return false };
        let Some(d) = catalog().unit(unit) else { return false };
        let jump = self.jumps(owner, d);
        if jump.is_none() && !json_truthy(&d["para"]) {
            return false;
        }
        let secs = jump.unwrap_or(FLIGHT);
        let team = self.players[owner].team;
        let seen = !self.fog || self.vision.size == 0 || self.vision.visible(team, x, z);
        let land = self.terrain.as_ref().is_none_or(|t| {
            let (cx, cz) = t.world_cell(x, z);
            t.walkable_cell(cx, cz, false) && !t.bridge_cell(cx, cz)
        });
        if !seen || !land {
            return false;
        }
        let unit = unit.to_owned();
        // The picture puts a lone canopy 3.5 m beside the point it is given.
        let to = if jump.is_some() { self.landing((x, z), d) } else { (x, z) };
        let at = if jump.is_some() { (to.0 - 3500, to.1) } else { to };
        self.events.push(GameEvent::Dropping { owner, unit_id: unit.clone(), at, secs: secs as u32 });
        self.later(
            secs,
            match jump {
                Some(_) => Effect::Jump { owner, unit, x: to.0, z: to.1 },
                None => Effect::Reinforce { owner, units: vec![unit], x, z, at: Some((x, z)), attack_move: false },
            },
        );
        true
    }
    /// Generals of a faction, in catalog order.
    pub fn generals_of(faction: Faction) -> Vec<String> {
        let g = catalog().raw()["generals"].as_object();
        g.into_iter()
            .flatten()
            .filter(|(_, v)| v["f"] == faction.key())
            .map(|(k, _)| k.clone())
            .collect()
    }

    /// Give every player a general by seat and set up their power slots.
    pub(crate) fn init_generals(&mut self) {
        for i in 0..self.players.len() {
            // A general with their own roster has to be picked.
            let mut gens = Self::generals_of(self.players[i].faction);
            gens.retain(|g| catalog().raw()["forces"].get(g).is_none());
            if let Some(g) = gens.get(i % gens.len().max(1)) {
                let g = g.clone();
                self.set_general_slots(i, &g);
            }
        }
    }

    fn set_general_slots(&mut self, owner: usize, general: &str) {
        let c = catalog();
        let Some(g) = c.general(general) else { return };
        let faction = self.players[owner].faction;
        let mut ids: Vec<(String, u8)> = g["powers"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
            .filter_map(|(i, v)| {
                let id = v.as_str()?;
                // What a general is picked for is there from the first rank.
                let tier = c.power(id).and_then(|p| p["tier"].as_u64()).map_or(i as u8, |t| t as u8);
                Some((id.to_owned(), tier))
            })
            .collect();
        ids.extend(
            if self.no_openings { c.whole_force(faction.key(), general) } else { c.force(faction.key(), general) }
                .and_then(|f| f["powers"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|v| Some((v.as_str()?.to_owned(), 0))),
        );
        let empty = serde_json::json!({ "tags": [] });
        self.players[owner].general = general.to_owned();
        self.players[owner].powers = ids
            .into_iter()
            .filter_map(|(id, tier)| {
                let p = c.power(&id)?;
                let cd = p["cd"].as_f64()?
                    * general_mod(general, "cd", &empty, Some(&id))
                    * faction_mod(faction, "cd", &empty, Some(&id));
                let max = (cd * TPS as f64 * 4.0).round() as u32;
                let gate = p.get("gate").is_some_and(|v| !v.is_null());
                Some(PowerSlot {
                    id,
                    mk: 0,
                    tier,
                    left: if gate { max } else { 0 },
                    max,
                })
            })
            .collect();
    }

    /// Choose a player's general. Only before the first tick.
    pub fn set_general(&mut self, owner: usize, general: &str) -> Result<(), GameError> {
        let g = catalog().general(general).ok_or(GameError::InvalidConfig)?;
        if self.tick > 0
            || owner >= self.players.len()
            || g["f"] != self.players[owner].faction.key()
        {
            return Err(GameError::InvalidConfig);
        }
        let before = &self.force(owner)["opening"]["units"];
        self.set_general_slots(owner, general);
        if *before != self.force(owner)["opening"]["units"] {
            self.swap_opening(owner);
        }
        Ok(())
    }

    /// The card of a power as `owner`'s general has it: whoever goes without
    /// the units it calls in has other ones there (`calls` in data.js).
    pub fn power_card(&self, owner: usize, id: &str) -> Option<&'static serde_json::Value> {
        if self.lean(owner) {
            let own = &catalog().raw()["calls"][&self.players[owner].general][id];
            if own.is_object() {
                return Some(own);
            }
        }
        catalog().power(id)
    }

    /// Whether a power cannot be used yet (JS `pl.locked`).
    pub fn power_locked(&self, owner: usize, slot: &PowerSlot) -> bool {
        // Nobody to give the order while the commander is a prisoner.
        if self.players[owner].captive_until > self.tick {
            return true;
        }
        // No base, no fire support.
        let based = self.entities.values().any(|e| {
            e.owner == owner && e.kind == EntityKind::Building && e.construction.is_none() && !civ::is_civ(e)
        });
        !based || self.slot_locked(owner, slot, |role| self.has_completed_role(owner, role))
    }

    /// The same with a base standing; `has` tells which roles are built.
    fn slot_locked(&self, owner: usize, slot: &PowerSlot, has: impl Fn(&str) -> bool) -> bool {
        let p = &self.players[owner];
        match catalog().power(&slot.id).and_then(|d| d["gate"].as_str()) {
            Some(gate) => !has(gate),
            None => {
                !p.researched_powers.get(&slot.id).copied().unwrap_or(false)
                    || slot.tier > p.rank
                    || (slot.tier >= 2 && !has("tech"))
            }
        }
    }

    /// Per player, whether a base stands and the roles of all finished buildings.
    fn standing(&self) -> Vec<(bool, BTreeSet<&'static str>)> {
        let mut out = vec![(false, BTreeSet::new()); self.players.len()];
        for e in self.entities.values() {
            if e.kind != EntityKind::Building || e.construction.is_some() {
                continue;
            }
            let Some(o) = out.get_mut(e.owner) else { continue };
            o.0 |= !civ::is_civ(e);
            if let Some(role) = e.catalog_id.as_deref().and_then(|id| catalog().building(id)?["role"].as_str()) {
                o.1.insert(role);
            }
        }
        out
    }

    /// Whether `owner` is researching `id` anywhere.
    pub fn researching(&self, owner: usize, id: &str) -> bool {
        self.entities
            .values()
            .any(|b| b.owner == owner && b.research.as_ref().is_some_and(|r| r.id == id))
    }

    /// Cost of a unit or building for a player (JS `costOf`).
    pub fn cost_for(&self, owner: usize, def: &serde_json::Value) -> i32 {
        let p = &self.players[owner];
        // Heavy industry discount: the faction's `heavyCost`, 0.85 by default.
        let k = catalog()
            .faction(p.faction.key())
            .and_then(|f| f["heavyCost"].as_f64())
            .unwrap_or(0.85);
        let heavy = self.heavy_discount(owner, def, k);
        let c = def["cost"].as_f64().unwrap_or(0.0)
            * f64::from(edges::armor::lot(def))
            * general_mod(&p.general, "cost", def, None)
            * faction_mod(p.faction, "cost", def, None)
            * self.opening_mod(owner, "cost", def)
            * self.scale(owner, def)
            * heavy;
        // The last headquarters a player may hold costs more.
        let last = |id| def["max"].as_u64().is_some_and(|max| self.owned_count(owner, id) + 1 >= max);
        let extra = def["extra"].as_f64().filter(|_| def["id"].as_str().is_some_and(last)).unwrap_or(0.0);
        (((c + extra) / 10.0).round() * 10.0) as i32
    }

    /// Build time in seconds for a player (JS `timeOf`).
    pub fn time_for(&self, owner: usize, def: &serde_json::Value) -> f64 {
        let p = &self.players[owner];
        let heavy = if json_truthy(&def["fly"]) {
            1.0
        } else {
            self.heavy_discount(owner, def, 0.8)
        };
        def["time"].as_f64().unwrap_or(0.0)
            * general_mod(&p.general, "time", def, None)
            * faction_mod(p.faction, "time", def, None)
            * self.opening_mod(owner, "time", def)
            * heavy
    }

    fn heavy_discount(&self, owner: usize, def: &serde_json::Value, k: f64) -> f64 {
        if def["kind"] == "unit"
            && (has_tag(def, "veh") || has_tag(def, "air"))
            && self.has_completed_role(owner, "heavy")
        {
            k
        } else {
            1.0
        }
    }

    /// Sight multiplier from the general and upgrades.
    pub(crate) fn sight_mult(&self, owner: usize, def: &'static serde_json::Value) -> f64 {
        let p = &self.players[owner];
        let mut m = general_mod(&p.general, "sight", def, None) * faction_mod(p.faction, "sight", def, None);
        for id in &p.upgrades {
            if let Some(u) = catalog().upgrade(id) {
                if let Some(k) = u.look("sight").as_f64().filter(|_| super::upgrades::applies(u, def)) {
                    m *= k;
                }
            }
        }
        m
    }

    /// A catalog unit's stats with the owner's general and upgrades.
    pub(crate) fn outfit(&self, owner: usize, unit_id: &str, mut spec: UnitSpec) -> UnitSpec {
        let Some(def) = catalog().unit(unit_id) else {
            return spec;
        };
        let g = self.players[owner].general.clone();
        let f = self.players[owner].faction;
        let scale = |v: i32, k: f64| (f64::from(v) * k).round() as i32;
        let m = |kind: &'static str| general_mod(&g, kind, def, None) * faction_mod(f, kind, def, None);
        let hp = m("hp");
        let dmg = m("dmg");
        let range = m("range");
        let speed = m("speed");
        let rof = m("rof");
        if rof != 1.0 {
            spec.reload_ticks = ((f64::from(spec.reload_ticks) / rof).round() as u32).max(1);
            spec.secondary_reload_ticks =
                ((f64::from(spec.secondary_reload_ticks) / rof).round() as u32).max(1);
        }
        spec.hp = scale(spec.hp, hp);
        spec.damage = scale(spec.damage, dmg);
        spec.secondary_damage = scale(spec.secondary_damage, dmg);
        spec.range_milli = scale(spec.range_milli, range);
        spec.secondary_range_milli = scale(spec.secondary_range_milli, range);
        spec.speed_milli = scale(spec.speed_milli, speed);
        for id in self.players[owner].upgrades.clone() {
            if let Some(u) = catalog().raw()["upgradesById"].get(&id) {
                apply_upgrade(&mut spec, None, def, u);
            }
        }
        for fx in self.choice_fx(owner) {
            apply_upgrade(&mut spec, None, def, fx);
        }
        spec
    }

    /// Stat effects of the doctrine a player committed to (`choices.<f>.opts[].fx`,
    /// each shaped like a tag upgrade).
    pub(crate) fn choice_fx(&self, owner: usize) -> Vec<&'static serde_json::Value> {
        let p = &self.players[owner];
        let Some(id) = p.choice.as_deref() else {
            return Vec::new();
        };
        catalog().raw()["choices"][p.faction.key()]["opts"]
            .as_array()
            .and_then(|o| o.iter().find(|o| o["id"] == id))
            .and_then(|o| o["fx"].as_array())
            .map(|fx| fx.iter().collect())
            .unwrap_or_default()
    }

    /// Apply doctrine stat effects to every unit `owner` already has.
    pub(crate) fn apply_choice_fx(&mut self, owner: usize) {
        let fx = self.choice_fx(owner);
        if fx.is_empty() {
            return;
        }
        for e in self.entities.values_mut().filter(|e| e.owner == owner && e.kind == EntityKind::Unit) {
            let Some(def) = abilities::unit_def(e) else { continue };
            for u in &fx {
                apply_upgrade(&mut e.spec, Some(&mut e.hp), def, u);
            }
        }
    }

    pub(crate) fn order_research(
        &mut self,
        owner: usize,
        building: EntityId,
        id: &str,
        upgrade: bool,
    ) -> Result<(), GameError> {
        let b = self
            .entities
            .get(&building)
            .ok_or(GameError::EntityNotFound)?;
        if b.owner != owner {
            return Err(GameError::Unauthorized);
        }
        if b.kind != EntityKind::Building || b.construction.is_some() || b.research.is_some() {
            return Err(GameError::InvalidCommand);
        }
        let role = abilities::unit_def(b)
            .and_then(|d| d["role"].as_str())
            .unwrap_or("");
        let p = &self.players[owner];
        let (cost, secs) = if upgrade {
            let u = &catalog().raw()["upgradesById"][id];
            if !u.is_object()
                || u["f"] != p.faction.key()
                || p.upgrades.contains(id)
                || u["bld"] != role
                || !self.upgrade_open(owner, u)
                || self.upgrade_blocker(owner, u).is_some()
            {
                return Err(GameError::InvalidCommand);
            }
            (
                u["cost"].as_f64().unwrap_or(0.0),
                u["time"].as_f64().unwrap_or(30.0),
            )
        } else {
            let slot = p
                .powers
                .iter()
                .find(|s| s.id == id)
                .ok_or(GameError::PowerUnavailable)?;
            let d = catalog().power(id).ok_or(GameError::PowerUnavailable)?;
            if p.researched_powers.get(id).copied().unwrap_or(false)
                || slot.tier > p.rank
                || (slot.tier >= 2 && !self.has_completed_role(owner, "tech"))
                || d["bld"] != role
                || d["res"].as_f64().is_none()
            {
                return Err(GameError::PowerUnavailable);
            }
            (
                d["res"].as_f64().unwrap_or(0.0),
                d["rt"].as_f64().unwrap_or(30.0),
            )
        };
        if self.researching(owner, id) {
            return Err(GameError::InvalidCommand);
        }
        let cost = cost.round() as i32;
        if self.players[owner].credits < cost {
            return Err(GameError::InsufficientCredits);
        }
        if upgrade {
            self.pay_material(owner, &catalog().raw()["upgradesById"][id])?;
        }
        self.players[owner].credits -= cost;
        let ticks = seconds(secs).max(1) as u32;
        self.entities.get_mut(&building).expect("checked").research = Some(Research {
            id: id.to_owned(),
            upgrade,
            ticks_left: ticks,
            ticks_total: ticks,
        });
        Ok(())
    }

    /// Experience, ranks, power recharge, research and delayed effects.
    pub(crate) fn update_generals(&mut self) {
        self.pd_vs_strikes();
        let standing = self.standing();
        let uplink = self.uplink_steps();
        for i in 0..self.players.len() {
            if self.players[i].defeated {
                continue;
            }
            // Half a point a second for time served; the rest is earned in combat.
            if self.tick % 3 == 0 {
                self.players[i].xp += 50;
            }
            while (self.players[i].rank as usize) < RANK_XP.len()
                && self.players[i].xp >= RANK_XP[self.players[i].rank as usize]
            {
                self.players[i].rank += 1;
                let rank = self.players[i].rank;
                self.events.push(GameEvent::RankUp { owner: i, rank });
            }
            let low = self.players[i].low_power;
            let (based, built) = &standing[i];
            let step = if built.contains("relay") && !low { 5 } else { 4 } + uplink[i];
            let slots = self.players[i].powers.clone();
            for (k, s) in slots.iter().enumerate() {
                let gated = catalog()
                    .power(&s.id)
                    .is_some_and(|d| d.get("gate").is_some_and(|v| !v.is_null()));
                let locked = !based || self.slot_locked(i, s, |role| built.contains(role));
                let slot = &mut self.players[i].powers[k];
                if gated {
                    if locked {
                        slot.left = slot.max;
                    } else if !low {
                        slot.left = slot.left.saturating_sub(4);
                    }
                } else if !locked {
                    slot.left = slot.left.saturating_sub(step);
                }
            }
        }
        // Research in buildings.
        let mut done = Vec::new();
        for b in self.entities.values_mut() {
            if b.construction.is_some() || b.emp_ticks > 0 {
                continue;
            }
            let p = &self.players[b.owner];
            let paused = p.low_power && p.faction != Faction::Ashfall;
            if let Some(r) = b.research.as_mut() {
                if !paused {
                    r.ticks_left = r.ticks_left.saturating_sub(1);
                }
                if r.ticks_left == 0 {
                    done.push((b.owner, r.id.clone(), r.upgrade));
                    b.research = None;
                }
            }
        }
        for (owner, id, upgrade) in done {
            if upgrade {
                self.players[owner].upgrades.insert(id.clone());
                if let Some(u) = catalog().raw()["upgradesById"].get(&id) {
                    for e in self
                        .entities
                        .values_mut()
                        .filter(|e| e.owner == owner && e.kind == EntityKind::Unit)
                    {
                        if let Some(def) = abilities::unit_def(e) {
                            let mut hp = e.hp;
                            apply_upgrade(&mut e.spec, Some(&mut hp), def, u);
                            e.hp = hp;
                            let extra = u["ammo"].as_f64().unwrap_or(0.0) as u8;
                            if extra > 0 && e.max_ammo > 0 && super::upgrades::applies(u, def) {
                                e.max_ammo += extra;
                                e.ammo += extra;
                            }
                        }
                    }
                }
                self.refresh_perks(owner);
            } else {
                self.players[owner]
                    .researched_powers
                    .insert(id.clone(), true);
            }
            self.events
                .push(GameEvent::Researched { owner, id, upgrade });
        }
        self.reveals.retain(|r| r.until > self.tick);
        if self.tick % 15 == 0 && !self.zones.is_empty() {
            let tick = self.tick;
            self.zones.retain(|z| z.until > tick);
            for z in self.zones.clone() {
                let left = (z.until - tick) as f64 / TPS as f64;
                let dmg = f64::from(z.dps) * 0.5 * (left / 4.0 + 0.35).min(1.0);
                self.blast(
                    z.x,
                    z.z,
                    z.r,
                    dmg.round() as i32,
                    DamageKind::Thermo,
                    z.team,
                    600,
                );
            }
        }
        self.run_pending();
    }

    fn run_pending(&mut self) {
        loop {
            let Some(i) = self.pending.iter().position(|p| p.at <= self.tick) else {
                break;
            };
            let p = self.pending.remove(i);
            self.apply_effect(p.effect);
        }
    }

    pub(super) fn later(&mut self, secs: f64, effect: Effect) {
        let at = self.tick + seconds(secs).max(1);
        self.pending.push(Pending { at, effect });
    }

    /// A sapper set a tunnel charge: it goes off after `secs` if the sapper lives.
    pub(super) fn dig_charge(&mut self, by: EntityId, target: EntityId, dmg: i32, team: u8, secs: f64) {
        self.later(secs, Effect::Dig { by, target, dmg, team });
    }

    /// How much a HARM wants this target: air defense and point defense
    /// first, then radars and jammers; a silenced building hardly shows.
    fn harm_value(&self, t: &Entity) -> i32 {
        let Some(d) = abilities::unit_def(t) else { return 0 };
        let has = |k: &str| d[k].is_object() || json_truthy(&d[k]);
        let w = &d["w"];
        let tags = |k: &str| d["tags"].as_array().is_some_and(|a| a.iter().any(|v| v == k));
        let ad = w.is_object() && json_truthy(&w["aa"]) && (w["ag"] == false || tags("aa"));
        let v = if ad || has("pd") {
            50
        } else if has("cbr") || has("radar") || has("spoof") || has("cloak") || has("jam") {
            40
        } else {
            0
        };
        if t.kind == EntityKind::Building {
            if t.construction.is_some() {
                return 0;
            }
            if t.emp_ticks > 0 {
                return v / 5;
            }
        }
        v
    }

    /// Whether a building `team` has marked stands within `r` of (x, z).
    fn marked_near(&self, team: u8, x: i32, z: i32, r: i32) -> bool {
        self.entities.values().any(|t| {
            t.kind == EntityKind::Building
                && t.hp > 0
                && self.players[t.owner].team != team
                && t.tac.painted_by(team, self.tick)
                && hypot(i64::from(t.x - x), i64::from(t.z - z)) < i64::from(r + radius_of(t))
        })
    }

    /// Point defense against bombardment from powers in its last moments of
    /// flight: each ready site takes one shot, a magazine at a time.
    pub(super) fn pd_vs_strikes(&mut self) {
        if !self.pending.iter().any(|p| matches!(p.effect, Effect::Blast { pd, .. } if pd > 0)) {
            return;
        }
        let tick = self.tick;
        let mut sites = self.pd_sites();
        let mut fired = Vec::new();
        let mut down = Vec::new();
        for (i, p) in self.pending.iter_mut().enumerate() {
            let Effect::Blast { x, z, team, pd, .. } = &mut p.effect else { continue };
            let window = if *pd > 1 { 75 } else { 36 };
            if *pd == 0 || p.at <= tick || p.at > tick + window {
                continue;
            }
            let Some(k) = sites.iter().position(|s| s.1 != *team && distance_sq(s.2, s.3, *x, *z) <= i64::from(s.4).pow(2)) else {
                continue;
            };
            let s = sites.swap_remove(k);
            fired.push((s.0, (*x, *z)));
            *pd -= 1;
            if *pd == 0 {
                down.push(i);
            }
        }
        for i in down.into_iter().rev() {
            if let Effect::Blast { x, z, .. } = self.pending.remove(i).effect {
                self.events.push(GameEvent::RoundDown { round: 0, at: (x, z) });
            }
        }
        for (id, at) in fired {
            self.pd_fired(id, at);
        }
    }

    pub(super) fn random(&mut self) -> f64 {
        f64::from(self.rng.next_u32()) / 4_294_967_296.0
    }

    /// A random direction from the 32-direction table (JS `rng() * TAU`).
    pub(super) fn random_dir(&mut self) -> (f64, f64) {
        DIRS[((self.random() * 32.0) as usize).min(31)]
    }

    /// Damage enemies of `team` around (x, z), less towards the edge (JS
    /// `blast`). Aircraft in flight are not hit.
    pub(crate) fn blast(
        &mut self,
        x: i32,
        z: i32,
        r: i32,
        dmg: i32,
        kind: DamageKind,
        team: u8,
        falloff: i32,
    ) {
        if r <= 0 {
            return;
        }
        let hits: Vec<(EntityId, i32)> = self
            .entities
            .values()
            .filter(|t| {
                t.hp > 0
                    && t.inside.is_none()
                    && !aircraft_airborne(t)
                    && self.players[t.owner].team != team
            })
            .filter_map(|t| {
                let dd = hypot(i64::from(t.x - x), i64::from(t.z - z))
                    - i64::from(radius_of(t)) * 6 / 10;
                if dd > i64::from(r) {
                    return None;
                }
                let edge = 1000 - i64::from(falloff) * dd.max(0) / i64::from(r);
                let armor = i64::from(damage_multiplier_milli(kind, t.spec.class));
                Some((t.id, self.finale_damage(t, (i64::from(dmg) * armor / 1000 * edge / 1000 * self.in_pit(t) / 1000) as i32)))
            })
            .collect();
        let tick = self.tick;
        for (id, amount) in hits {
            if let Some(t) = self.entities.get_mut(&id) {
                t.hp = t.hp.saturating_sub(edges::armor::shrug(t, amount));
                if amount > 0 {
                    t.hit_at = tick;
                }
            }
        }
    }

    fn apply_effect(&mut self, effect: Effect) {
        match effect {
            Effect::Blast {
                x,
                z,
                r,
                dmg,
                kind,
                team,
                falloff,
                burn,
                mk,
                pd: _,
            } => {
                self.blast(x, z, r, dmg, kind, team, falloff);
                self.breach(team, x, z, r, mk);
                self.events.push(GameEvent::Blast { at: (x, z), r, kind });
                if let Some((r, dps, secs)) = burn {
                    let scorch = self.is_scorch(team, dps);
                    self.ignite(FireZone {
                        x,
                        z,
                        r,
                        dps,
                        until: self.tick + secs as u64 * TPS,
                        team,
                        scorch,
                    });
                }
            }
            Effect::Homing { target, r, dmg, kind, team, mk } => {
                if let Some((x, z)) = self.entities.get(&target).filter(|t| t.hp > 0).map(|t| (t.x, t.z)) {
                    self.apply_effect(Effect::Blast { x, z, r, dmg, kind, team, falloff: 600, burn: None, mk, pd: 0 });
                }
            }
            Effect::Dig { by, target, dmg, team } => {
                let alive = |id: &EntityId| self.entities.get(id).is_some_and(|e| e.hp > 0);
                if alive(&by) && alive(&target) {
                    let t = &self.entities[&target];
                    let (x, z) = (t.x, t.z);
                    let plant = abilities::unit_def(t).is_some_and(|d| d["role"] == "power");
                    let dmg = if plant { dmg * 3 / 2 } else { dmg };
                    let r = radius_of(t).max(2000);
                    self.apply_effect(Effect::Blast { x, z, r, dmg, kind: DamageKind::Charge, team, falloff: 0, burn: None, mk: 0, pd: 0 });
                    if self.theater.live() {
                        let (owner, sx, sz) = { let e = &self.entities[&by]; (e.owner, e.x, e.z) };
                        let t = &self.entities[&target];
                        let (victim, building) = (t.owner, t.kind == EntityKind::Building);
                        let falls = if t.hp > 0 { 0 } else { i32::MAX };
                        if !self.hush(owner, by, target, falls) {
                            self.players[victim].alert = Some(Alert { x, z, tick: self.tick, building, sx, sz });
                        }
                    }
                }
            }
            Effect::Credits { owner, amount, at } => {
                self.players[owner].credits = self.players[owner].credits.saturating_add(amount);
                self.events.push(GameEvent::Cash { owner, at, amount });
            }
            Effect::Reinforce {
                owner,
                units,
                x,
                z,
                at,
                attack_move,
            } => {
                let ids = self.reinforce(owner, &units, at, (x, z));
                if attack_move && !ids.is_empty() {
                    let _ = self.command(owner, Command::AttackMove { ids, x, z });
                }
            }
            Effect::Jump { owner, unit, x, z } => self.touch_down(owner, &unit, (x, z)),
            Effect::Sorted { team, x, z, r, dmg, mk } => {
                let best = self
                    .entities
                    .values()
                    .filter(|t| t.hp > 0 && t.inside.is_none() && self.players[t.owner].team != team && !airborne(t))
                    .filter(|t| hypot(i64::from(t.x - x), i64::from(t.z - z)) <= i64::from(r + radius_of(t)))
                    .filter_map(|t| Some((abilities::unit_def(t)?["cost"].as_f64()? as i64, std::cmp::Reverse(t.id), t.x, t.z)))
                    .max();
                let (x, z) = best.map_or((x, z), |b| (b.2, b.3));
                self.apply_effect(Effect::Blast { x, z, r: 4500, dmg, kind: DamageKind::Missile, team, falloff: 600, burn: None, mk, pd: 1 });
            }
            Effect::DroneStrike {
                owner,
                team,
                x,
                z,
                r,
                six,
            } => {
                let mut ts: Vec<(i32, EntityId, i32, i32)> = self
                    .entities
                    .values()
                    .filter(|t| {
                        t.hp > 0
                            && t.inside.is_none()
                            && self.players[t.owner].team != team
                            && t.spec.class != UnitClass::Aircraft
                            && distance_sq(t.x, t.z, x, z) < i64::from(r).pow(2)
                    })
                    .map(|t| (t.spec.cost + if six && matches!(t.spec.class, UnitClass::LightVehicle | UnitClass::HeavyVehicle) { 100_000 } else { 0 }, t.id, t.x, t.z))
                    .collect();
                ts.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
                let _ = owner;
                let (n, gap, dmg) = if six { (6, 0.3, 300) } else { (3, 0.5, 480) };
                for i in 0..n {
                    let (tx, tz) = match ts.get(i % ts.len().max(1)) {
                        Some(&(_, _, tx, tz)) => (tx, tz),
                        None => (
                            x + ((self.random() - 0.5) * 8000.0) as i32,
                            z + ((self.random() - 0.5) * 8000.0) as i32,
                        ),
                    };
                    self.later(
                        i as f64 * gap + 0.75,
                        Effect::Blast {
                            x: tx,
                            z: tz,
                            r: 4000,
                            dmg,
                            kind: DamageKind::Missile,
                            team,
                            falloff: 600,
                            burn: None,
                            mk: 0,
                            pd: 0,
                        },
                    );
                }
            }
            Effect::Jam { team, x, z, r } => {
                self.hush_batteries(team, x, z, r, 15);
                let until = self.tick + 30 * TPS;
                let teams: Vec<u8> = self.players.iter().map(|p| p.team).collect();
                let smart: Vec<bool> = (0..teams.len()).map(|p| self.smart(p)).collect();
                for t in self.entities.values_mut() {
                    if teams[t.owner] == team || t.hp <= 0 {
                        continue;
                    }
                    let d = abilities::unit_def(t);
                    let has = |k: &str| d.is_some_and(|d| d[k].is_object() || json_truthy(&d[k]));
                    if t.kind == EntityKind::Unit {
                        if distance_sq(t.x, t.z, x, z) >= i64::from(r).pow(2) {
                            continue;
                        }
                        let drone = d.is_some_and(|d| {
                            d["w"]["type"] == "kamikaze"
                                && d["tags"].as_array().is_some_and(|a| a.iter().any(|v| v == "drone"))
                        });
                        if drone {
                            t.hp = 0;
                        } else {
                            if t.tac.proof_until <= self.tick {
                                t.jam_until = until;
                            }
                            // Networked robots lose their link.
                            if smart[t.owner] && d.is_some_and(|d| d["auton"].is_array()) {
                                t.tac.spoof_until = t.tac.spoof_until.max(until);
                            }
                        }
                    } else if t.construction.is_none()
                        && d.is_some_and(|d| d["neutral"].is_null())
                        && hypot(i64::from(t.x - x), i64::from(t.z - z)) < i64::from(r + radius_of(t))
                    {
                        if has("w") || has("pd") || has("cbr") || has("radar") {
                            t.emp_ticks = t.emp_ticks.max(15 * TICKS_PER_SECOND);
                        }
                        if d.is_some_and(|d| d["role"] == "tech") {
                            t.slow_until = until;
                        }
                    }
                }
            }
            Effect::Wave {
                owner,
                building,
                x,
                z,
                r,
                index,
                targets,
            } => {
                let Some(b) = self.entities.get(&building) else {
                    return;
                };
                let (bx, bz) = (b.x, b.z);
                let (dx, dz) = self.random_dir();
                let spec = UnitSpec::from_catalog("a_wave");
                let reach = self.random().sqrt() * f64::from(r) * 0.7;
                let Some(spec) = spec else { return };
                let spec = self.outfit(owner, "a_wave", spec);
                let Ok(id) = self.insert_entity(
                    owner,
                    EntityKind::Unit,
                    bx + (dx * 2000.0) as i32,
                    bz + (dz * 2000.0) as i32,
                    spec,
                    Some("a_wave".into()),
                    None,
                ) else {
                    return;
                };
                let target = (!targets.is_empty())
                    .then(|| targets[index % targets.len()])
                    .filter(|t| self.entities.contains_key(t));
                let e = self.entities.get_mut(&id).expect("inserted");
                e.order = match target {
                    Some(target) => Order::Attack { target },
                    None => Order::AttackMove {
                        x: x + (dx * reach) as i32,
                        z: z + (dz * reach) as i32,
                    },
                };
            }
            Effect::Turn { target, from, to } => {
                if self.entities.get(&target).is_some_and(|b| b.owner == from)
                    && !self.players[to].defeated
                {
                    self.turn(target, to);
                }
            }
        }
    }

    /// A building changes sides (JS `turn`): its queue is refunded and its
    /// garrison thrown out.
    pub(super) fn turn(&mut self, id: EntityId, to: usize) {
        let Some(b) = self.entities.get(&id) else {
            return;
        };
        let from = b.owner;
        let refund: i32 = b.production.iter().map(|p| p.cost_paid).sum();
        let queue = b.production.clone();
        let out = self.occupants(b);
        let (x, z, r) = (b.x, b.z, radius_of(b));
        self.players[from].credits = self.players[from].credits.saturating_add(refund);
        self.return_material(from, &queue);
        self.turn_out(out, x, z, r);
        let team = self.players[to].team;
        let _ = team;
        let b = self.entities.get_mut(&id).expect("checked");
        b.owner = to;
        b.production.clear();
        b.research = None;
        b.order = Order::Idle;
        b.emp_ticks = 0;
        self.players[to].xp += 300_000;
        self.events.push(GameEvent::BuildingTurned { id, from, to });
    }

    /// Bring catalog units in around `at`, else at the headquarters nearest
    /// to where they are wanted, like the JS `reinforce`.
    fn reinforce(
        &mut self,
        owner: usize,
        units: &[String],
        at: Option<(i32, i32)>,
        to: (i32, i32),
    ) -> Vec<EntityId> {
        let hq = self.nearest_hq(owner, to.0, to.1).map(|e| (e.x, e.z, radius_of(e)));
        let Some((cx, cz, ring)) = at.map(|(x, z)| (x, z, -1500)).or(hq) else {
            return Vec::new();
        };
        let mut ids = Vec::new();
        for (i, unit) in units.iter().enumerate() {
            let Some(spec) = UnitSpec::from_catalog(unit) else {
                continue;
            };
            let spec = self.outfit(owner, unit, spec);
            let (dx, dz) = DIRS[i * 32 / units.len().max(1) % 32];
            let reach = f64::from(ring + 5000);
            let (mut x, mut z) = (cx + (dx * reach) as i32, cz + (dz * reach) as i32);
            if spec.class != UnitClass::Aircraft {
                if let Some(t) = self.terrain.as_ref() {
                    let (gx, gz) = t.world_cell(x, z);
                    if let Some((gx, gz)) =
                        t.nearest_walkable(gx, gz, spec.class == UnitClass::Infantry, 12)
                    {
                        (x, z) = t.cell_center(gx, gz);
                    }
                }
            }
            let h = self.half_extent_milli;
            if let Ok(id) = self.insert_entity(
                owner,
                EntityKind::Unit,
                x.clamp(-h, h),
                z.clamp(-h, h),
                spec,
                Some(unit.clone()),
                None,
            ) {
                if let Some(ms) = self.first_doc(owner, unit).filter(|_| self.smart(owner)).and_then(|d| autonomy::mission(d, (x, z))) {
                    self.entities.get_mut(&id).expect("just made").mission = Some(ms);
                }
                ids.push(id);
            }
        }
        ids
    }

    /// Call in a general power at (x, z) (JS `usePower`).
    pub(crate) fn use_power(
        &mut self,
        owner: usize,
        id: &str,
        x: i32,
        z: i32,
    ) -> Result<(), GameError> {
        if !self.in_bounds(x, z) {
            return Err(GameError::InvalidCommand);
        }
        let k = self.players[owner]
            .powers
            .iter()
            .position(|s| s.id == id)
            .ok_or(GameError::PowerUnavailable)?;
        let slot = self.players[owner].powers[k].clone();
        if slot.left > 0 || self.power_locked(owner, &slot) {
            return Err(GameError::PowerUnavailable);
        }
        let def = catalog().power(id).ok_or(GameError::PowerUnavailable)?;
        let mut r = (def["r"].as_f64().unwrap_or(8.0) * 1000.0) as i32;
        // Marked powers reach further (strikes that home on emitters don't).
        if !json_truthy(&def["dmg"]) {
            r = r * (1000 + 200 * (i32::from(slot.mk.max(1)) - 1)) / 1000;
        }
        let edge = self.half_extent_milli - 8000;
        let (x, z) = (x.clamp(-edge, edge), z.clamp(-edge, edge));
        let team = self.players[owner].team;
        let hq = self.nearest_hq(owner, x, z).map_or((x - 1000, z), |e| (e.x, e.z));
        let (ca, sa) = {
            let (dx, dz) = (f64::from(x - hq.0), f64::from(z - hq.1));
            let len = (dx * dx + dz * dz).sqrt();
            if len > 0.0 {
                (dx / len, dz / len)
            } else {
                (1.0, 0.0)
            }
        };
        let mk = slot.mk.max(1);
        let bomb = |bx: f64, bz: f64, dmg: i32, r: f64, kind: DamageKind, burn| Effect::Blast {
            pd: 1,
            mk,
            x: (bx * 1000.0) as i32,
            z: (bz * 1000.0) as i32,
            r: (r * 1000.0) as i32,
            dmg,
            kind,
            team,
            falloff: 600,
            burn,
        };
        let (fx, fz) = (f64::from(x) / 1000.0, f64::from(z) / 1000.0);
        let own = self.power_card(owner, id).and_then(|p| p["units"].as_array());
        let units = |list: &[(&str, usize)]| -> Vec<String> {
            if let Some(own) = own {
                return own.iter().flat_map(|u| std::iter::repeat_n(u[0].as_str().unwrap_or("").to_owned(), u[1].as_u64().unwrap_or(0) as usize)).collect();
            }
            list.iter()
                .flat_map(|(u, n)| std::iter::repeat_n(u.to_string(), *n))
                .collect()
        };
        let reinforce = |list: Vec<String>, at, attack_move| Effect::Reinforce {
            owner,
            units: list,
            x,
            z,
            at,
            attack_move,
        };
        match id {
            "recon" => {
                self.reveals.push(Reveal {
                    team,
                    x,
                    z,
                    r,
                    until: self.tick + 25 * TPS,
                });
                self.mark_area(team, x, z, r, 30);
            }
            "strike" | "paveway" | "carpet" => {
                let (n, step, jitter, dmg, start) = if id != "carpet" {
                    (4, 4.0, 3.0, 300, 2.6)
                } else {
                    (14, 4.6, 6.0, 260, 3.2)
                };
                let gap = if id != "carpet" { 0.12 } else { 0.13 };
                for i in 0..n {
                    let off = (f64::from(i) - f64::from(n - 1) / 2.0) * step;
                    let jx = (self.random() - 0.5) * jitter;
                    let jz = (self.random() - 0.5) * jitter;
                    let e = bomb(
                        fx + ca * off + jx,
                        fz + sa * off + jz,
                        dmg,
                        7.0,
                        DamageKind::Bomb,
                        None,
                    );
                    self.later(start + f64::from(i) * gap + 1.1, e);
                }
            }
            "barrage" | "mortars" | "kn25salvo" => {
                let (n, dmg, br, start, gap) = match id {
                    "barrage" => (16, 260, 5.5, 2.0, 0.38),
                    // eight 600 mm rockets
                    "kn25salvo" => (8, 320, 6.5, 2.4, 0.6),
                    _ => (20, 110, 4.0, 1.5, 0.3),
                };
                let rr = f64::from(r) / 1000.0;
                let burn = self.scorches(owner, (br * 1000.0) as i32).filter(|_| id == "barrage");
                for i in 0..n {
                    let (dx, dz) = self.random_dir();
                    let d = self.random().sqrt() * rr;
                    let e = bomb(fx + dx * d, fz + dz * d, dmg, br, DamageKind::Bomb, burn);
                    self.later(start + f64::from(i) * gap + 1.1, e);
                }
            }
            "scudstrike" | "rodong" | "tomahawk" | "dongfeng" | "hgv" | "stormshadow" | "kalibr" | "iskander"
            | "hwasong" | "oreshnik" | "stormsalvo" | "hwasongsalvo" => {
                // (count, base offset, random offset, delay gap, flight, dmg, radius, burn)
                let (n, base, rnd, gap, flight, dmg, br, burn) = match id {
                    "scudstrike" | "rodong" => (3, 3.0, 5.0, 0.8, 5.0, 520, 9.0, None),
                    "tomahawk" => (4, 2.0, 6.0, 0.45, 3.2, 340, 6.0, None),
                    "dongfeng" => (2, 3.0, 4.0, 1.1, 5.0, 750, 10.0, None),
                    "stormshadow" => (3, 2.0, 5.0, 0.5, 3.4, 380, 6.0, None),
                    "kalibr" => (4, 2.0, 6.0, 0.45, 3.4, 320, 6.0, None),
                    "iskander" => (2, 3.0, 4.0, 1.0, 4.5, 700, 9.5, None),
                    "hwasong" => (3, 4.0, 6.0, 0.9, 5.0, 540, 9.0, None),
                    "stormsalvo" => (8, 0.0, 0.0, 0.3, 3.6, 900, 7.0, None),
                    "hwasongsalvo" => (6, 0.0, 0.0, 0.5, 5.0, 850, 9.0, Some((7000, 40, 14))),
                    // hgv, oreshnik
                    _ => (if id == "hgv" { 8 } else { 6 }, 0.0, 0.0, 0.35, 3.5, 950, 8.0, Some((8000, 50, 16))),
                };
                let rr = f64::from(r) / 1000.0;
                let wide = matches!(id, "hgv" | "oreshnik" | "stormsalvo" | "hwasongsalvo");
                // Cruise missiles aimed at a marked building fly a route point defense can't stop.
                let guided = matches!(id, "tomahawk" | "stormshadow") && self.marked_near(team, x, z, r);
                // Storm Shadow's BROACH warhead is a bunker-buster: bomb damage against buildings.
                let kind = if matches!(id, "stormshadow" | "stormsalvo") {
                    DamageKind::Bomb
                } else {
                    DamageKind::Arty
                };
                for i in 0..n {
                    let (dx, dz) = self.random_dir();
                    let d = if i == 0 {
                        0.0
                    } else if wide {
                        self.random().sqrt() * rr * 0.85
                    } else {
                        base + self.random() * rnd
                    };
                    let mut e = bomb(fx + dx * d, fz + dz * d, dmg, br, kind, burn);
                    if let Effect::Blast { pd, .. } = &mut e {
                        // pd: interceptor hits it takes to stop one; 0 = nothing can.
                        *pd = if matches!(id, "hgv" | "oreshnik" | "iskander") || guided { 0 } else { 3 };
                    }
                    self.later(f64::from(i) * gap + flight, e);
                }
            }
            "mop" => {
                for i in 0..3 {
                    let off = f64::from(i - 1) * 6.0;
                    let e = bomb(
                        fx + ca * off,
                        fz + sa * off,
                        2300,
                        8.0,
                        DamageKind::Bomb,
                        Some((10_000, 120, 20)),
                    );
                    self.later(3.6 + f64::from(i) * 0.3 + 1.2, e);
                }
            }
            "firestorm" => {
                self.later(
                    3.0,
                    Effect::Blast {
                        x,
                        z,
                        r,
                        dmg: 800,
                        kind: DamageKind::Bomb,
                        team,
                        falloff: 650,
                        burn: None,
                        mk,
                        pd: 0,
                    },
                );
                for i in 1..=8 {
                    self.later(
                        3.0 + f64::from(i) * 0.5,
                        Effect::Blast {
                            x,
                            z,
                            r: r * 8 / 10,
                            dmg: 40,
                            kind: DamageKind::Rocket,
                            team,
                            falloff: 600,
                            burn: None,
                            mk,
                            pd: 0,
                        },
                    );
                }
            }
            "dronestrike" | "brimstone" => self.later(
                1.2,
                Effect::DroneStrike {
                    owner,
                    team,
                    x,
                    z,
                    r,
                    six: id == "brimstone",
                },
            ),
            "repair" => {
                for e in self.entities.values_mut().filter(|e| {
                    e.owner == owner
                        && e.kind == EntityKind::Unit
                        && distance_sq(e.x, e.z, x, z) < i64::from(r).pow(2)
                }) {
                    e.hp = (e.hp + e.spec.hp / 2).min(e.spec.hp);
                }
            }
            "airdrop" => {
                let list = units(&[("c_abrams", 2), ("c_bradley", 1)]);
                self.later(3.4, reinforce(list, Some((x, z)), false));
            }
            "arsenal" => {
                let list = units(&[("c_ripsaw", 4), ("c_ultra", 1)]);
                self.later(3.4, reinforce(list, Some((x, z)), false));
            }
            "barracuda" => {
                for i in 0..6 {
                    self.later(3.0 + f64::from(i) * 0.5, Effect::Sorted { team, x, z, r, dmg: 420, mk });
                }
            }
            "firmware" => {
                let until = self.tick + 20 * TPS;
                for e in self.entities.values_mut().filter(|e| {
                    e.owner == owner
                        && e.kind == EntityKind::Unit
                        && distance_sq(e.x, e.z, x, z) < i64::from(r).pow(2)
                        && abilities::unit_def(e).is_some_and(|d| d["auton"].is_array())
                }) {
                    e.tac.proof_until = until;
                    e.tac.rush_until = e.tac.rush_until.max(until);
                    e.tac.spoof_until = 0;
                    e.jam_until = 0;
                    e.emp_ticks = 0;
                }
            }
            "reserve" => {
                self.apply_effect(reinforce(units(&[("m_t90", 3), ("m_btr", 2)]), None, true))
            }
            "gunships" => self.apply_effect(reinforce(units(&[("m_hind", 3)]), None, true)),
            "ukcolumn" => self.apply_effect(reinforce(
                units(&[("b_challenger", 2), ("b_warrior", 2)]),
                None,
                true,
            )),
            "rucolumn" => {
                self.apply_effect(reinforce(units(&[("r_t72", 3), ("r_bmp3", 2)]), None, true))
            }
            "shturmwave" => self.apply_effect(reinforce(
                units(&[("r_shturm", 10), ("r_kornet", 2)]),
                None,
                true,
            )),
            "masslevy" => self.apply_effect(reinforce(
                units(&[("k_rifle", 12), ("k_rpg", 3)]),
                None,
                true,
            )),
            "lancets" => self.apply_effect(reinforce(units(&[("r_lancet", 6)]), None, true)),
            "kamikazes" => self.apply_effect(reinforce(units(&[("k_kamikaze", 8)]), None, true)),
            "paradrop" => {
                let list = units(&[("b_rifle", 4), ("b_nlaw", 2)]);
                self.later(3.4, reinforce(list, Some((x, z)), false));
            }
            "vdvdrop" => {
                let list = units(&[("r_motor", 6), ("r_kornet", 2)]);
                self.later(3.4, reinforce(list, Some((x, z)), false));
            }
            "an2drop" => {
                let list = units(&[("k_storm", 6)]);
                self.later(3.4, reinforce(list, Some((x, z)), false));
            }
            "tunnelraid" => self.apply_effect(reinforce(
                units(&[("k_storm", 4), ("k_rifle", 4)]),
                Some((x, z)),
                false,
            )),
            "convoy" => self.apply_effect(reinforce(
                units(&[("a_technical", 5), ("a_flak", 1)]),
                None,
                true,
            )),
            "swarm" => self.apply_effect(reinforce(units(&[("a_fpv", 8)]), None, true)),
            "levy" => self.apply_effect(reinforce(
                units(&[("m_conscript", 8), ("m_kornet", 2)]),
                None,
                true,
            )),
            "ambush" => self.apply_effect(reinforce(
                units(&[("a_militia", 6), ("a_rpg", 3)]),
                Some((x, z)),
                false,
            )),
            "nightraid" => self.start_raid(owner, (x, z), r, mk)?,
            "thunder" => self.thunder_run(owner, x, z, r)?,
            "tanker" => self.call_tanker(owner, (x, z), r, def["secs"].as_u64().unwrap_or(75) as u32)?,
            "blackout" | "heist" => {
                let grid = id == "blackout";
                let robbed = self.lights_out(team, x, z, r, if grid { 25 } else { 10 }, grid);
                if id == "heist" {
                    let mut got = 0;
                    for q in robbed {
                        let v = self.players[q].credits.clamp(0, 600);
                        self.players[q].credits -= v;
                        got += v;
                    }
                    self.players[owner].credits += got;
                    if got > 0 {
                        self.events.push(GameEvent::Cash { owner, at: (x, z), amount: got });
                    }
                }
            }
            "ewjam" | "ukjam" => self.later(2.0, Effect::Jam { team, x, z, r }),
            "harm" => {
                let mut ts: Vec<(i32, EntityId)> = self
                    .entities
                    .values()
                    .filter(|t| {
                        t.hp > 0
                            && self.players[t.owner].team != team
                            && t.inside.is_none()
                            && !airborne(t)
                            && hypot(i64::from(t.x - x), i64::from(t.z - z)) <= i64::from(r + radius_of(t))
                    })
                    .filter_map(|t| {
                        let v = self.harm_value(t);
                        (v > 0).then_some((v, t.id))
                    })
                    .collect();
                if ts.is_empty() {
                    return Err(GameError::PowerUnavailable);
                }
                ts.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
                for i in 0..6 {
                    let target = ts[i % ts.len()].1;
                    self.later(
                        1.2 + i as f64 * 0.4 + 0.6,
                        Effect::Homing { target, r: 3000, dmg: 700, kind: DamageKind::Missile, team, mk },
                    );
                }
            }
            "decoysalvo" => {
                let rr = f64::from(r) / 1000.0;
                for i in 0..16 {
                    let (dx, dz) = self.random_dir();
                    let d = self.random().sqrt() * rr;
                    let e = bomb(fx + dx * d, fz + dz * d, 25, 2.5, DamageKind::Bomb, None);
                    self.later(1.0 + f64::from(i) * 0.4 + 1.1, e);
                }
            }
            "airlift" | "chinook" => self.later(
                4.0,
                Effect::Credits {
                    owner,
                    amount: 1500,
                    at: (x, z),
                },
            ),
            "scraprun" => self.later(
                4.0,
                Effect::Credits {
                    owner,
                    amount: 1200,
                    at: (x, z),
                },
            ),
            "tot" => self.time_on_target(owner, x, z, r)?,
            "decoys" => {
                let key = format!("{}_decoy", self.players[owner].faction.key());
                let (Some(d), Some(spec)) = (
                    catalog().building(&key),
                    UnitSpec::from_building_catalog(&key),
                ) else {
                    return Err(GameError::PowerUnavailable);
                };
                let mut n = 0;
                for i in 0..12 {
                    if n >= 4 {
                        break;
                    }
                    let (dx, dz) = DIRS[(i * 32 * 23 / 120) % 32];
                    let reach = f64::from(4 + i as i32) * 1000.0;
                    let (bx, bz) = (x + (dx * reach) as i32, z + (dz * reach) as i32);
                    if self.can_place_building(d, bx, bz)
                        && self
                            .insert_entity(
                                owner,
                                EntityKind::Building,
                                bx,
                                bz,
                                spec,
                                Some(key.clone()),
                                None,
                            )
                            .is_ok()
                    {
                        n += 1;
                    }
                }
                if n == 0 {
                    return Err(GameError::InvalidCommand);
                }
            }
            "terror" => {
                let target = self
                    .entities
                    .values()
                    .filter(|t| self.can_turn(t, team))
                    .map(|t| {
                        (
                            hypot(i64::from(t.x - x), i64::from(t.z - z)) - i64::from(radius_of(t)),
                            t.id,
                            t.owner,
                        )
                    })
                    .filter(|t| t.0 < i64::from(r) + 4000)
                    .min_by_key(|t| (t.0, t.1));
                let Some((_, target, from)) = target else {
                    return Err(GameError::InvalidCommand);
                };
                let e = self.entities.get_mut(&target).expect("listed");
                e.emp_ticks = e.emp_ticks.max(8 * TICKS_PER_SECOND);
                self.later(
                    8.0,
                    Effect::Turn {
                        target,
                        from,
                        to: owner,
                    },
                );
            }
            "shahedwave" => {
                let Some(b) = self
                    .entities
                    .values()
                    .find(|b| {
                        b.owner == owner
                            && b.construction.is_none()
                            && abilities::unit_def(b).is_some_and(|d| d["role"] == "super")
                    })
                    .map(|b| b.id)
                else {
                    return Err(GameError::PowerUnavailable);
                };
                let mut ts: Vec<(i32, EntityId)> = self
                    .entities
                    .values()
                    .filter(|t| {
                        self.players[t.owner].team != team
                            && t.inside.is_none()
                            && t.spec.class != UnitClass::Aircraft
                            && hypot(i64::from(t.x - x), i64::from(t.z - z))
                                < i64::from(r + radius_of(t))
                            && if t.kind == EntityKind::Building {
                                self.explored(team, t.x, t.z)
                            } else {
                                self.sees(team, t)
                            }
                    })
                    .map(|t| (t.spec.cost, t.id))
                    .collect();
                ts.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
                let targets: Vec<EntityId> = ts.into_iter().map(|t| t.1).collect();
                for i in 0..24 {
                    self.later(
                        f64::from(i as u32) * 0.22,
                        Effect::Wave {
                            owner,
                            building: b,
                            x,
                            z,
                            r,
                            index: i,
                            targets: targets.clone(),
                        },
                    );
                }
            }
            _ => return Err(GameError::PowerUnavailable),
        }
        let slot = &mut self.players[owner].powers[k];
        // Each mark recharges 15% faster.
        slot.left = match slot.mk.max(1) {
            1 => slot.max,
            2 => slot.max * 85 / 100,
            _ => slot.max * 7225 / 10000,
        };
        self.events.push(GameEvent::PowerActivated {
            owner,
            id: id.to_owned(),
            x,
            z,
        });
        Ok(())
    }

    /// Shut down the enemy buildings within `r` of (x, z), and the oil
    /// derricks too if asked; returns whose they were.
    pub(super) fn lights_out(&mut self, team: u8, x: i32, z: i32, r: i32, secs: u32, derricks: bool) -> BTreeSet<usize> {
        self.hush_batteries(team, x, z, r, secs);
        let hit: Vec<(EntityId, usize)> = self
            .entities
            .values()
            .filter(|t| {
                t.kind == EntityKind::Building
                    && self.players[t.owner].team != team
                    && (derricks || abilities::unit_def(t).is_none_or(|d| d["role"] != "derrick"))
                    && hypot(i64::from(t.x - x), i64::from(t.z - z)) < i64::from(r + radius_of(t))
            })
            .map(|t| (t.id, t.owner))
            .collect();
        let mut owners = BTreeSet::new();
        for (t, victim) in hit {
            let e = self.entities.get_mut(&t).expect("listed");
            e.emp_ticks = e.emp_ticks.max(secs * TICKS_PER_SECOND);
            owners.insert(victim);
        }
        owners
    }

    /// Whether `team` may turn building `t` with the terror power.
    pub fn can_turn(&self, t: &Entity, team: u8) -> bool {
        let Some(d) = abilities::unit_def(t) else {
            return false;
        };
        t.kind == EntityKind::Building
            && t.construction.is_none()
            && t.hp > 0
            && self.players[t.owner].team != team
            && !NO_TURN.contains(&d["role"].as_str().unwrap_or(""))
            && !["net", "mine", "bait", "field", "trap"]
                .iter()
                .any(|k| json_truthy(&d[*k]))
            && !self
                .pending
                .iter()
                .any(|p| matches!(p.effect, Effect::Turn { target, .. } if target == t.id))
            && self.explored(team, t.x, t.z)
    }
}

/// Apply an upgrade to a unit's stats if its tags match (JS `applyUp`).
/// `hp` is the unit's current health, scaled with its maximum.
fn apply_upgrade(
    spec: &mut UnitSpec,
    hp: Option<&mut i32>,
    def: &'static serde_json::Value,
    u: &'static serde_json::Value,
) {
    if !super::upgrades::applies(u, def) {
        return;
    }
    let scale = |v: i32, k: f64| (f64::from(v) * k).round() as i32;
    if let Some(k) = u["splash"].as_f64() {
        spec.splash_milli = scale(spec.splash_milli, k);
        spec.secondary_splash_milli = scale(spec.secondary_splash_milli, k);
    }
    if let Some(k) = u["vsInf"].as_f64() {
        spec.vs_inf_milli = scale(spec.vs_inf_milli, k);
    }
    if let Some(k) = u["vsHeavy"].as_f64() {
        spec.heavy_milli = scale(spec.heavy_milli, k);
    }
    if let Some(k) = u["vsBld"].as_f64() {
        spec.bld_bonus_milli = scale(spec.bld_bonus_milli, k);
    }
    if let Some(k) = u["hp"].as_f64() {
        spec.hp = scale(spec.hp, k);
        if let Some(hp) = hp {
            *hp = scale(*hp, k);
        }
    }
    if let Some(k) = u["dmg"].as_f64() {
        if !u["dmgNot"].as_str().is_some_and(|t| has_tag(def, t)) {
            spec.damage = scale(spec.damage, k);
            spec.secondary_damage = scale(spec.secondary_damage, k);
        }
    }
    if let Some(k) = u["range"].as_f64() {
        spec.range_milli = scale(spec.range_milli, k);
        spec.secondary_range_milli = scale(spec.secondary_range_milli, k);
    }
    if let Some(k) = u["speed"].as_f64() {
        spec.speed_milli = scale(spec.speed_milli, k);
    }
    if let Some(k) = u["rof"].as_f64() {
        spec.reload_ticks = ((f64::from(spec.reload_ticks) / k).round() as u32).max(1);
        spec.secondary_reload_ticks =
            ((f64::from(spec.secondary_reload_ticks) / k).round() as u32).max(1);
    }
}
