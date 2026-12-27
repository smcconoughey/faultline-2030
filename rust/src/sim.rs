use serde::{Deserialize, Serialize};

mod abilities;
mod aircraft;
pub use abilities::quad_up;
pub use aircraft::airborne;
mod ai;
mod levels;
mod threat;
mod holdings;
mod waves;
mod ways;
mod garrison;
mod powers;
pub use powers::{Effect, FireZone, Pending, PowerSlot, Research, Reveal, RANK_XP};
mod vision;
mod field;
mod bonus;
mod doctrine;
mod playbook;
mod fieldworks;
pub use fieldworks::{Dig, DigStage, Trench};
mod economy;
mod finale;
mod autonomy;
pub mod fleet;
mod cargo;
pub mod landpad;
pub mod limp;
mod losses;
mod civ;
mod commandos;
mod crew;
pub mod raid;
pub mod sorties;
mod defense;
mod motion;
pub mod naval;
mod logistics;
mod hq;
pub mod elevation;
pub mod hillguns;
mod tactics;
pub mod orders;
mod rounds;
pub mod battery;
mod strongholds;
pub mod materials;
pub mod theater;
mod walls;
pub mod waters;
mod scrap;
mod tow;
mod weapons;
mod leash;
mod national;
mod lock;
pub mod patrol;
mod shift;
pub mod autoload;
pub mod craft;
pub mod edges;
mod wingmen;
pub mod covert;
mod airships;
pub mod bridges;
mod canal;
mod digest;
mod entities;
pub use entities::Entities;
pub mod fireat;
pub mod clearing;
pub use covert::{Covert, Person, Role};
mod upgrades;
mod opening;
pub mod footprint;
pub use upgrades::Perks;
pub use rounds::Round;
pub use battery::{BatteryState, Gun};
pub use materials::Material;
pub use scrap::Wreck;
pub use tactics::{Tactics, MARKED_TAKEN, MARK_AFTER_SECS, MARK_COST};
pub use civ::CivSlot;
pub use losses::{Downed, Rubble};
pub use autonomy::{is_hive_truck, Mission};
pub use economy::{Strain, StrategicPoints, STRAIN_DEPOT};
pub use finale::FINALE_START;
pub use field::{Crate, CrateKind, Drops, RANKS};
pub use ai::{BotMemory, Stance};
pub use vision::{TeamVision, Vision, VISION_CELL, VISION_TICKS};

fn fog_default() -> bool {
    true
}
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
use crate::data::Look;
use crate::terrain::Foot;

/// Most units one order may move: a whole late-game army fits.
pub const MAX_ORDER_IDS: usize = 400;
pub const TICKS_PER_SECOND: u32 = 30;
pub type EntityId = u32;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Eq, PartialEq)]
pub enum Faction {
    /// United States.
    Coalition,
    /// China.
    Meridian,
    /// The Ashfall Front (Jabhat al-Ramad), the Sabkha Rift militia network.
    Ashfall,
    /// United Kingdom.
    Uk,
    /// Russia.
    Russia,
    /// North Korea.
    Korea,
    /// The easter egg: a France player surrenders before the first shot and
    /// counts as beaten (see [`Faction::surrenders`]).
    France,
}

impl Faction {
    /// Every faction a player can pick, France included.
    pub const ALL: [Faction; 7] = [
        Self::Coalition,
        Self::Meridian,
        Self::Ashfall,
        Self::Uk,
        Self::Russia,
        Self::Korea,
        Self::France,
    ];
    /// The six factions that actually fight (bots, random picks).
    pub const PLAYABLE: [Faction; 6] = [
        Self::Coalition,
        Self::Meridian,
        Self::Ashfall,
        Self::Uk,
        Self::Russia,
        Self::Korea,
    ];

    /// Catalog key (`factions.<key>`, building ids `<key>_<role>`).
    pub fn key(self) -> &'static str {
        match self {
            Self::Coalition => "coalition",
            Self::Meridian => "meridian",
            Self::Ashfall => "ashfall",
            Self::Uk => "uk",
            Self::Russia => "russia",
            Self::Korea => "korea",
            Self::France => "france",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.key() == key)
    }

    /// France gives up before the match starts: no base, no army, and the
    /// player is beaten on the first defeat check.
    pub fn surrenders(self) -> bool {
        self == Self::France
    }

    /// Whether this faction's catalog entry lists `trait_` under `traits`
    /// (faction-only mechanics: `kits`, `logi`, `rubble`, `dark`, `scrap`).
    pub fn has_trait(self, trait_: &str) -> bool {
        crate::data::GameCatalog::embedded()
            .faction(self.key())
            .and_then(|f| f["traits"].as_array())
            .is_some_and(|t| t.iter().any(|v| v == trait_))
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnitClass {
    Infantry,
    LightVehicle,
    HeavyVehicle,
    Aircraft,
    Building,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Eq, PartialEq)]
pub enum EntityKind {
    Unit,
    Building,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Eq, PartialEq)]
pub enum DamageKind {
    None,
    Bullet,
    Autocannon,
    Cannon,
    Missile,
    Sam,
    Arty,
    Rocket,
    Bomb,
    Kamikaze,
    Laser,
    Thermo,
    Emp,
    Charge,
}

impl DamageKind {
    fn from_catalog(value: &str) -> Option<Self> {
        Some(match value {
            "bullet" => Self::Bullet,
            "autocannon" => Self::Autocannon,
            "cannon" => Self::Cannon,
            "missile" => Self::Missile,
            "sam" => Self::Sam,
            "arty" => Self::Arty,
            "rocket" => Self::Rocket,
            "bomb" => Self::Bomb,
            "kamikaze" => Self::Kamikaze,
            "laser" => Self::Laser,
            "thermo" => Self::Thermo,
            "emp" => Self::Emp,
            "charge" => Self::Charge,
            _ => return None,
        })
    }

    fn catalog_key(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Bullet => Some("bullet"),
            Self::Autocannon => Some("autocannon"),
            Self::Cannon => Some("cannon"),
            Self::Missile => Some("missile"),
            Self::Sam => Some("sam"),
            Self::Arty => Some("arty"),
            Self::Rocket => Some("rocket"),
            Self::Bomb => Some("bomb"),
            Self::Kamikaze => Some("kamikaze"),
            Self::Laser => Some("laser"),
            Self::Thermo => Some("thermo"),
            Self::Emp => Some("emp"),
            Self::Charge => Some("charge"),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct UnitSpec {
    pub hp: i32,
    /// Units per second, converted to a fixed-point delta at each tick.
    pub speed_milli: i32,
    pub damage: i32,
    pub range_milli: i32,
    pub reload_ticks: u32,
    pub cost: i32,
    pub class: UnitClass,
    pub damage_kind: DamageKind,
    pub secondary_damage: i32,
    pub secondary_range_milli: i32,
    pub secondary_reload_ticks: u32,
    pub secondary_damage_kind: DamageKind,
    pub secondary_splash_milli: i32,
    #[serde(default)]
    pub secondary_aa: bool,
    #[serde(default)]
    pub secondary_ag: bool,
    /// The second mount is the one for tanks and buildings.
    #[serde(default)]
    pub secondary_hard: bool,
    /// What the second mount is for although the main one could do it too: a
    /// helicopter's gun for soldiers.
    #[serde(default)]
    pub secondary_soft: Option<UnitClass>,
    pub splash_milli: i32,
    pub min_range_milli: i32,
    /// Dug in to fire downhill (see `hillguns.rs`): how far the dead ground
    /// grows for each unit of height. 0 for everything else.
    #[serde(default)]
    pub hill_milli: i32,
    pub burst: u16,
    pub burst_gap_ticks: u32,
    pub aa: bool,
    pub ag: bool,
    pub vs_inf_milli: i32,
    pub heavy_milli: i32,
    pub top_milli: i32,
    pub bld_bonus_milli: i32,
    pub emp_ticks: u32,
    pub burn_damage: i32,
    pub burn_ticks: u32,
    pub can_target_ground: bool,
    /// Fire left where it lands: (radius milli, dps, seconds).
    #[serde(default)]
    pub fire: (i32, i32, u32),
}

impl UnitSpec {
    pub const fn infantry() -> Self {
        Self {
            hp: 100,
            speed_milli: 5500,
            damage: 10,
            range_milli: 16000,
            reload_ticks: 12,
            cost: 150,
            class: UnitClass::Infantry,
            damage_kind: DamageKind::Bullet,
            secondary_damage: 0,
            secondary_range_milli: 0,
            secondary_reload_ticks: 1,
            secondary_damage_kind: DamageKind::None,
            secondary_splash_milli: 0,
            secondary_aa: false,
            secondary_ag: false,
            secondary_hard: false,
            secondary_soft: None,
            splash_milli: 0,
            min_range_milli: 0,
            hill_milli: 0,
            burst: 1,
            burst_gap_ticks: 0,
            aa: true,
            ag: true,
            vs_inf_milli: 1000,
            heavy_milli: 1000,
            top_milli: 1000,
            bld_bonus_milli: 1000,
            emp_ticks: 0,
            burn_damage: 0,
            burn_ticks: 0,
            can_target_ground: true,
            fire: (0, 0, 0),
        }
    }
    pub const fn tank() -> Self {
        Self {
            hp: 800,
            speed_milli: 9000,
            damage: 80,
            range_milli: 24000,
            reload_ticks: 60,
            cost: 1200,
            class: UnitClass::HeavyVehicle,
            damage_kind: DamageKind::Cannon,
            secondary_damage: 0,
            secondary_range_milli: 0,
            secondary_reload_ticks: 1,
            secondary_damage_kind: DamageKind::None,
            secondary_splash_milli: 0,
            secondary_aa: false,
            secondary_ag: false,
            secondary_hard: false,
            secondary_soft: None,
            splash_milli: 0,
            min_range_milli: 0,
            hill_milli: 0,
            burst: 1,
            burst_gap_ticks: 0,
            aa: false,
            ag: true,
            vs_inf_milli: 1000,
            heavy_milli: 1000,
            top_milli: 1000,
            bld_bonus_milli: 1000,
            emp_ticks: 0,
            burn_damage: 0,
            burn_ticks: 0,
            can_target_ground: true,
            fire: (0, 0, 0),
        }
    }
    pub fn valid(&self) -> bool {
        self.hp > 0
            && self.speed_milli >= 0
            && self.damage >= 0
            && self.range_milli >= 0
            && self.reload_ticks > 0
            && self.cost >= 0
    }

    fn mount_hits(aa: bool, ag: bool, kind: DamageKind, t: &Entity) -> bool {
        kind != DamageKind::None
            && if airborne(t) { aa } else { ag }
            && damage_multiplier_milli(kind, t.spec.class) > 0
    }

    pub(crate) fn main_hits(&self, t: &Entity) -> bool {
        self.damage > 0 && Self::mount_hits(self.aa, self.can_target_ground, self.damage_kind, t)
    }

    pub(crate) fn second_hits(&self, t: &Entity) -> bool {
        self.secondary_damage > 0
            && Self::mount_hits(self.secondary_aa, self.secondary_ag, self.secondary_damage_kind, t)
    }

    pub fn can_hit(&self, t: &Entity) -> bool {
        self.main_hits(t) || self.second_hits(t)
    }

    /// A gun beside a mortar covers what is too close for the mortar.
    fn guards_close(&self) -> bool {
        self.min_range_milli > 0 && self.secondary_damage > 0 && !self.secondary_hard
    }

    /// The mount to use on `t`: the main weapon, unless only the second one
    /// can hurt it or reach it from here.
    pub(crate) fn armed_for(&self, t: &Entity, dist_sq: i64) -> Self {
        let main = self.main_hits(t);
        // Out of the main weapon's reach, or too close for it.
        let beyond = dist_sq > i64::from(self.range_milli).pow(2)
            && self.secondary_range_milli > self.range_milli
            || self.guards_close() && dist_sq < i64::from(self.min_range_milli).pow(2);
        let hard = self.secondary_hard && matches!(t.spec.class, UnitClass::HeavyVehicle | UnitClass::Building);
        // Also against soldiers with missiles of their own: closing in and being
        // done with them costs less than a long exchange.
        let soft = self.secondary_soft == Some(t.spec.class);
        if !self.second_hits(t) || (main && !beyond && !hard && !soft) {
            return *self;
        }
        Self {
            damage: self.secondary_damage,
            range_milli: self.secondary_range_milli,
            reload_ticks: self.secondary_reload_ticks,
            damage_kind: self.secondary_damage_kind,
            splash_milli: self.secondary_splash_milli,
            min_range_milli: if hard { self.min_range_milli } else { 0 },
            burst: 1,
            burst_gap_ticks: 0,
            aa: self.secondary_aa,
            ag: self.secondary_ag,
            can_target_ground: self.secondary_ag,
            vs_inf_milli: 1000,
            heavy_milli: 1000,
            top_milli: 1000,
            bld_bonus_milli: 1000,
            emp_ticks: 0,
            burn_damage: 0,
            burn_ticks: 0,
            fire: (0, 0, 0),
            ..*self
        }
    }

    /// Build the simulation's basic combat/movement stats from an authored
    /// unit in the imported game catalog. This maps the primary weapon; richer
    /// multi-weapon and special-ability behavior remains part of the porting
    /// work.
    pub fn from_catalog(id: &str) -> Option<Self> {
        let def = crate::data::GameCatalog::embedded().unit(id)?;
        Self::from_catalog_value(def)
    }

    pub fn from_building_catalog(id: &str) -> Option<Self> {
        let def = crate::data::GameCatalog::embedded().building(id)?;
        Self::from_catalog_value(def)
    }

    fn from_catalog_value(def: &serde_json::Value) -> Option<Self> {
        let number = |key: &str| def.get(key).and_then(serde_json::Value::as_f64);
        let armor = def.get("armor").and_then(serde_json::Value::as_str)?;
        let class = match armor {
            "inf" => UnitClass::Infantry,
            "light" => UnitClass::LightVehicle,
            "heavy" => UnitClass::HeavyVehicle,
            "air" => UnitClass::Aircraft,
            "bld" => UnitClass::Building,
            _ => return None,
        };
        let weapon = def.get("w");
        let alt_weapon = def.get("w2");
        let damage_kind = weapon
            .and_then(|w| w.get("type"))
            .and_then(serde_json::Value::as_str)
            .and_then(DamageKind::from_catalog)
            .unwrap_or(DamageKind::None);
        let damage = weapon
            .and_then(|w| w.get("dmg"))
            .and_then(serde_json::Value::as_f64)
            .unwrap_or(0.0)
            .round() as i32;
        let range_milli = weapon
            .and_then(|w| w.get("range"))
            .and_then(serde_json::Value::as_f64)
            .unwrap_or(0.0)
            .mul_add(1000.0, 0.0)
            .round() as i32;
        let reload_ticks = weapon
            .and_then(|w| w.get("reload"))
            .and_then(serde_json::Value::as_f64)
            .unwrap_or(1.0)
            .mul_add(f64::from(TICKS_PER_SECOND), 0.0)
            .round()
            .max(1.0) as u32;
        let weapon = weapon.cloned().unwrap_or_default();
        let alt = alt_weapon.cloned().unwrap_or_default();
        let weapon_bool = |field: &str, default: bool| {
            weapon
                .get(field)
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(default)
        };
        let splash_milli = (weapon["splash"].as_f64().unwrap_or(0.0) * 1000.0).round() as i32;
        let burn = weapon.get("burn");
        let spec = Self {
            hp: number("hp")?.round() as i32,
            speed_milli: (number("speed").unwrap_or(0.0) * 1000.0).round() as i32,
            damage,
            range_milli,
            reload_ticks,
            cost: number("cost").unwrap_or(0.0).round() as i32,
            class,
            damage_kind,
            splash_milli,
            min_range_milli: (weapon["minRange"].as_f64().unwrap_or(0.0) * 1000.0).round() as i32,
            hill_milli: (weapon["hill"].as_f64().unwrap_or(0.0) * 1000.0).round() as i32,
            burst: weapon["burst"].as_u64().unwrap_or(1).clamp(1, 255) as u16,
            burst_gap_ticks: (weapon["burstGap"].as_f64().unwrap_or(0.0)
                * f64::from(TICKS_PER_SECOND))
            .round() as u32,
            aa: weapon_bool("aa", false),
            ag: weapon_bool("ag", true),
            vs_inf_milli: (weapon["vsInf"].as_f64().unwrap_or(1.0) * 1000.0).round() as i32,
            heavy_milli: (weapon["heavy"].as_f64().unwrap_or(1.0) * 1000.0).round() as i32,
            top_milli: (weapon["top"].as_f64().unwrap_or(1.0) * 1000.0).round() as i32,
            bld_bonus_milli: (weapon["bldBonus"].as_f64().unwrap_or(1.0) * 1000.0).round() as i32,
            emp_ticks: (weapon["stun"].as_f64().unwrap_or(0.0) * f64::from(TICKS_PER_SECOND))
                .round() as u32,
            // A number is how long a hit vehicle burns, at 3% of its hp a second.
            burn_damage: if burn.is_some_and(|b| b.is_number()) { -3 } else { 0 },
            burn_ticks: (burn.and_then(serde_json::Value::as_f64).unwrap_or(0.0)
                * f64::from(TICKS_PER_SECOND))
            .round() as u32,
            can_target_ground: weapon_bool("ag", true),
            fire: burn.and_then(|b| b.as_array()).map_or((0, 0, 0), |b| {
                let n = |i: usize| b.get(i).and_then(serde_json::Value::as_f64).unwrap_or(0.0);
                ((n(0) * 1000.0).round() as i32, n(1).round() as i32, n(2).round() as u32)
            }),
            secondary_damage: alt["dmg"].as_f64().unwrap_or(0.0).round() as i32,
            secondary_range_milli: (alt["range"].as_f64().unwrap_or(0.0) * 1000.0).round() as i32,
            secondary_reload_ticks: (alt["reload"].as_f64().unwrap_or(1.0)
                * f64::from(TICKS_PER_SECOND))
            .round()
            .max(1.0) as u32,
            secondary_damage_kind: alt["type"]
                .as_str()
                .and_then(DamageKind::from_catalog)
                .unwrap_or(DamageKind::None),
            secondary_splash_milli: (alt["splash"].as_f64().unwrap_or(0.0) * 1000.0).round() as i32,
            secondary_aa: alt["aa"].as_bool().unwrap_or(false),
            secondary_ag: alt["ag"].as_bool().unwrap_or(true),
            secondary_hard: tactics::has(&alt["hard"]),
            secondary_soft: match alt["soft"].as_str() {
                Some("inf") => Some(UnitClass::Infantry),
                Some("light") => Some(UnitClass::LightVehicle),
                _ => None,
            },
        };
        spec.valid().then_some(spec)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum Order {
    Idle,
    Move {
        x: i32,
        z: i32,
    },
    Attack {
        target: EntityId,
    },
    AttackMove {
        x: i32,
        z: i32,
    },
    Guard {
        x: i32,
        z: i32,
        radius: i32,
    },
    Capture {
        objective: u32,
    },
    Build {
        target: EntityId,
    },
    Haul {
        pile: Option<u32>,
        phase: HaulPhase,
        ticks_left: u32,
    },
    /// Walk or drive to a building or vehicle and get in.
    Enter {
        target: EntityId,
    },
    /// Builders: clear the trees, fallen trees and rock round (x, z)
    /// (see `clearing.rs`).
    Clear {
        x: i32,
        z: i32,
    },
    /// Builders: rebuild or patch up bridge `bridge` (`repair`); units with
    /// heavy weapons: fire on it until it falls (see `bridges.rs`).
    Bridge {
        bridge: u32,
        repair: bool,
    },
    /// Force attack: walk into range of (x, z) and fire on the ground
    /// there until told otherwise (see `fireat.rs`).
    FireAt {
        x: i32,
        z: i32,
    },
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Eq, PartialEq)]
pub enum HaulPhase {
    ToPile,
    Loading,
    ToDropoff,
    Unloading,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Construction {
    pub ticks_done: u32,
    pub ticks_required: u32,
    pub cost_paid: i32,
    /// Trees or rock still stand on the site: they go first.
    #[serde(default)]
    pub rough: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ProductionItem {
    pub unit_id: String,
    pub spec: UnitSpec,
    pub ticks_remaining: u32,
    pub ticks_total: u32,
    pub cost_paid: i32,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Eq, PartialEq)]
pub enum ObjectiveKind {
    Derrick,
    Refinery,
    /// Container terminal: money, and repairs for ships nearby.
    Port,
    /// A place everybody knows: strategic points only.
    Landmark,
    /// Data centre: the city's derrick.
    Depot,
    /// Heavy guns that shell enemies round them for their holder.
    HeavyGun,
    /// Landing pad: a heavy vehicle of the holder's nation every so often.
    Pad,
    // What these do for their holder is in strongholds.rs.
    Airhead,
    Battery,
    Radar,
    Hospital,
    Armsworks,
    Bunker,
    Bank,
    Lockhouse,
    /// Star metal and chips (`materials.rs`). A mine is the plot for one beside
    /// a crash site: it belongs to whoever has built there.
    Mine,
    Fab,
}

impl ObjectiveKind {
    /// Catalogue id of the site.
    pub fn id(self) -> &'static str {
        match self {
            Self::Derrick => "derrick",
            Self::Refinery => "refinery",
            Self::Port => "port",
            Self::Landmark => "landmark",
            Self::Depot => "depot",
            Self::HeavyGun => "heavygun",
            Self::Pad => "landpad",
            Self::Airhead => "airhead",
            Self::Battery => "battery",
            Self::Radar => "radar",
            Self::Hospital => "hospital",
            Self::Armsworks => "armsworks",
            Self::Bunker => "bunker",
            Self::Bank => "bank",
            Self::Lockhouse => "lockhouse",
            Self::Mine => "mine",
            Self::Fab => "fab",
        }
    }
    /// Kept clear of buildings round the middle, in milli-units.
    pub(crate) fn clear(self) -> i64 {
        match self {
            Self::Refinery | Self::Port | Self::HeavyGun | Self::Pad | Self::Fab => 7000,
            Self::Mine => 8500,
            Self::Airhead => 11_000,
            Self::Armsworks => 9000,
            Self::Battery | Self::Radar | Self::Hospital | Self::Bunker | Self::Bank | Self::Lockhouse => 6000,
            _ => 4000,
        }
    }
    /// Radius (milli), seconds to capture, credits every two seconds.
    fn terms(self) -> (i32, u32, i32) {
        match self {
            Self::Derrick => (2200, 5, 25),
            Self::Refinery => (6600, 10, 90),
            Self::Port => (5000, 8, 60),
            Self::Landmark => (3500, 6, 0),
            Self::Depot => (3500, 5, 25),
            Self::HeavyGun => (6000, 12, 0),
            Self::Pad => (6000, 8, 0),
            Self::Airhead => (7000, 10, 0),
            Self::Armsworks => (6000, 10, 0),
            Self::Battery | Self::Bunker => (4500, 8, 0),
            Self::Radar | Self::Hospital => (4500, 6, 0),
            Self::Bank => (4500, 10, 150),
            Self::Lockhouse => (5200, 8, 75),
            Self::Mine | Self::Fab => (6200, 10, 0),
        }
    }
    /// One soldier takes a free one, but it takes [`SQUAD`] to get it off
    /// whoever holds it.
    pub fn takes_squad(self) -> bool {
        matches!(self, Self::HeavyGun | Self::Pad)
    }
}

/// Soldiers it takes to capture a held battery or pad, and the seconds they
/// need. More are faster.
pub const SQUAD: u32 = 3;
const SQUAD_SECS: u32 = 20;
/// How far past its own range a unit left standing goes for a target, and for
/// one that shoots at somebody this near to it, milli-units.
const EAGER: f64 = 10_000.0;
const HELP: f64 = 24_000.0;
const NEIGHBOUR: i64 = 22_000;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Objective {
    pub id: u32,
    pub kind: ObjectiveKind,
    pub x: i32,
    pub z: i32,
    pub radius: i32,
    pub capture_ticks: u32,
    pub capture_ticks_required: u32,
    /// Whose capture `capture_ticks` counts.
    #[serde(default)]
    pub capture_by: Option<usize>,
    pub income: i32,
    pub income_ticks: u32,
    pub owner: Option<usize>,
    /// A battery's guns (see `battery.rs`).
    #[serde(default)]
    pub guns: Option<Gun>,
    /// Ticks towards the next delivery, and how many there were
    /// (strongholds.rs).
    #[serde(default)]
    pub timer: u32,
    #[serde(default)]
    pub flights: u32,
    /// The gun on a battery while somebody holds it, or the mine on a plot.
    #[serde(default)]
    pub gun: Option<EntityId>,
    /// How many times as much as the others of its kind it yields; 0 counts
    /// as 1.
    #[serde(default)]
    pub rich: i32,
    /// Which way a mine on this plot looks: its back to the crater.
    #[serde(default)]
    pub facing: u8,
}

impl Objective {
    /// It takes a squad to capture this one now.
    pub fn held_by_squad(&self) -> bool {
        self.owner.is_some() && self.kind.takes_squad()
    }
    fn change_hands(&mut self, owner: Option<usize>) {
        self.owner = owner;
        self.capture_ticks = 0;
        self.capture_ticks_required = TICKS_PER_SECOND * if self.held_by_squad() { SQUAD * SQUAD_SECS } else { self.kind.terms().1 };
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ResourcePile {
    pub id: u32,
    pub x: i32,
    pub z: i32,
    pub amount: i32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Entity {
    pub id: EntityId,
    pub owner: usize,
    pub kind: EntityKind,
    pub x: i32,
    pub z: i32,
    pub hp: i32,
    pub spec: UnitSpec,
    pub catalog_id: Option<String>,
    #[serde(skip)]
    pub(crate) def_at: crate::data::Place,
    pub construction: Option<Construction>,
    pub production: Vec<ProductionItem>,
    pub path: Vec<(i32, i32)>,
    pub path_index: usize,
    pub path_target: Option<(i32, i32)>,
    pub path_retry: u16,
    pub cargo: i32,
    pub cargo_capacity: i32,
    pub order: Order,
    pub cooldown: u32,
    pub emp_ticks: u32,
    pub burn_ticks: u32,
    pub burn_damage: i32,
    /// Numerator carried between ticks when converting milli-units/second to
    /// integer milli-units/tick. Always in `0..TICKS_PER_SECOND`.
    pub movement_remainder: u32,
    /// Order to go back to once a target picked up on the way is gone:
    /// the attack-move or guard order, or a move back to where an idle unit
    /// stood.
    #[serde(default)]
    pub resume: Option<Order>,
    /// Anchor (x, z) and distance a unit may chase from it before it gives
    /// up and resumes; set for idle and guarding units.
    #[serde(default)]
    pub leash: Option<(i32, i32, i32)>,
    /// Tick of the last step in which the entity moved (its spawn tick
    /// until then). Drives entrenching, hull down, evasion and ghillies.
    #[serde(default)]
    pub still_since: u64,
    /// Tick of the last shot, for concealment.
    #[serde(default)]
    pub fired_at: Option<u64>,
    /// Tick from which reactive armour works again.
    #[serde(default)]
    pub era_ready: u64,
    /// (team, until tick) for teams that have detected this entity.
    #[serde(default)]
    pub detected: Vec<(u8, u64)>,
    /// Carrier this unit rides in or garrisons: a vehicle, a building, or
    /// [`TUNNEL_NETWORK`] for a faction's shared tunnel network.
    #[serde(default)]
    pub inside: Option<EntityId>,
    /// Range multiplier (thousandths) while firing from inside a carrier;
    /// 0 when the unit cannot fire from where it sits.
    #[serde(default)]
    pub fire_from: u16,
    /// Research under way (buildings only).
    #[serde(default)]
    pub research: Option<Research>,
    /// Jammed by electronic warfare until this tick.
    #[serde(default)]
    pub jam_until: u64,
    /// Jammed workshop: research and production at half speed until this tick.
    #[serde(default)]
    pub slow_until: u64,
    /// Where the stuck check last saw this unit (see `motion.rs`).
    #[serde(default)]
    pub stuck_from: (i32, i32),
    /// Earliest tick an unarmed unit under fire steps aside again.
    #[serde(default)]
    pub dodge_at: u64,
    /// Jets: sitting on pad `home.1` of airfield `home.0`.
    #[serde(default)]
    pub parked: bool,
    #[serde(default)]
    pub home: Option<(EntityId, u8)>,
    #[serde(default)]
    pub ammo: u8,
    #[serde(default)]
    pub max_ammo: u8,
    /// Ticks towards the next rearmed missile on the pad.
    #[serde(default)]
    pub rearm: u16,
    /// Ticks spent circling a move point (or without an airfield).
    #[serde(default)]
    pub loiter: u32,
    /// Jets breaking away after a firing pass: (x, z, until tick).
    #[serde(default)]
    pub egress: Option<(i32, i32, u64)>,
    /// Fixed-wing aircraft: the point they circle while idle.
    #[serde(default)]
    pub orbit: Option<(i32, i32)>,
    /// Orbit step to take once this tick's shot is resolved.
    #[serde(default)]
    pub pending_move: Option<(i32, i32)>,
    /// Rank: 0 recruit, 1 veteran, 2 elite, 3 heroic.
    #[serde(default)]
    pub vet: u8,
    /// Experience in thousandths of a kill-equivalent.
    #[serde(default)]
    pub xp: u32,
    #[serde(default)]
    pub kills: u32,
    /// Buildings: where new units gather.
    #[serde(default)]
    pub rally: Option<(i32, i32)>,
    /// Coalition vehicle kit: aps, scout or fix.
    #[serde(default)]
    pub kit: Option<String>,
    /// Tick the active protection system is ready again.
    #[serde(default)]
    pub aps_ready: u64,
    /// Tick it last took damage.
    #[serde(default)]
    pub hit_at: u64,
    /// Infantry inside enemy wire this tick (moves at 40%).
    #[serde(default)]
    pub wired: bool,
    /// Slope ahead of a moving ground unit (milli rise per run), set each
    /// step; climbing slows it, going downhill speeds it up a little.
    #[serde(default)]
    pub grade_milli: i32,
    /// Infantry behind friendly sandbags this tick (direct fire does 75%).
    #[serde(default)]
    pub bagged: bool,
    /// Engineers: area being swept (x, z, radius) and work ticks so far.
    #[serde(default)]
    pub sweep: Option<(i32, i32, i32)>,
    #[serde(default)]
    pub sweep_work: u32,
    /// Autonomous units: painted zone and doctrine.
    #[serde(default)]
    pub mission: Option<Mission>,
    /// Over the bandwidth cap (holds at home).
    #[serde(default)]
    pub stall: bool,
    /// Pulling back home to repair.
    #[serde(default)]
    pub fixing: bool,
    /// Hive launch timer (half seconds) and next jet sortie tick.
    #[serde(default)]
    pub hive_t: u32,
    #[serde(default)]
    pub sortie_at: u64,
    /// Supply Drop Zone countdown in ticks.
    #[serde(default)]
    pub drop_timer: u32,
    /// Cargo flight: (zone, exit x, exit z, dropped).
    #[serde(default)]
    pub cargo_run: Option<(EntityId, i32, i32, bool)>,
    /// Medics: tick when field revive is ready again.
    #[serde(default)]
    pub revive_at: u64,
    /// Meridian dark factory: queues its own units.
    #[serde(default)]
    pub dark: bool,
    /// Held civilian building: sight from its best spotter, milli-units.
    #[serde(default)]
    pub civ_sight: i32,
    /// Point defense: next shot, and rounds left in the magazine (0 = full).
    #[serde(default)]
    pub pd_ready: u64,
    #[serde(default)]
    pub pd_mag: u8,
    /// Leonidas: next microwave pulse.
    #[serde(default)]
    pub hpm_ready: u64,
    /// Counter-battery: not reported again before this tick.
    #[serde(default)]
    pub cb_until: u64,
    /// Ticks spent barely moving on a move order, and repaths tried.
    #[serde(default)]
    pub stuck: u16,
    #[serde(default)]
    pub stuck_tries: u8,
    /// Where an idle unit last arrived: it drifts back after stepping
    /// aside for friends (see `motion.rs`).
    #[serde(default)]
    pub rest: Option<(i32, i32)>,
    /// Group entrenchment of idle infantry (see `fieldworks.rs`).
    #[serde(default)]
    pub dig: fieldworks::Dig,
    /// Fixed-wing flight direction, thousandths (0, 0 until it first flies;
    /// see `aircraft.rs`).
    #[serde(default)]
    pub wing: (i16, i16),
    /// Spotting, scrap and per-unit tactical timers (see `tactics.rs`).
    #[serde(default)]
    pub tac: Tactics,
    /// Ships: move goal, boarding and swarm state (see `naval.rs`).
    #[serde(default)]
    pub sea: naval::Sea,
    /// Effects from finished upgrades that are not stats (see `upgrades.rs`).
    #[serde(default)]
    pub perks: Perks,
    /// Buildings: turned `facing * 15` degrees (see [`footprint`]).
    #[serde(default)]
    pub facing: u8,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PlayerConfig {
    pub faction: Faction,
    pub team: u8,
    pub starting_credits: i32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Player {
    pub faction: Faction,
    pub team: u8,
    pub credits: i32,
    pub defeated: bool,
    pub power: i32,
    pub power_use: i32,
    pub low_power: bool,
    pub researched_powers: BTreeMap<String, bool>,
    /// General (catalog id) and their power slots.
    #[serde(default)]
    pub general: String,
    #[serde(default)]
    pub powers: Vec<PowerSlot>,
    /// Experience in thousandths, and the rank it has earned (0-2).
    #[serde(default)]
    pub xp: i64,
    #[serde(default)]
    pub rank: u8,
    /// Finished upgrades.
    #[serde(default)]
    pub upgrades: std::collections::BTreeSet<String>,
    /// Can no longer rebuild (no builder, no headquarters) but still has
    /// production. Mirrors `pl.exposed` in `src/sim.js`.
    #[serde(default)]
    pub exposed: bool,
    /// Doctrine (`CHOICE` in data.js) and the tick it may be swapped again.
    #[serde(default)]
    pub choice: Option<String>,
    #[serde(default)]
    pub choice_until: u64,
    /// Logistics strain and total upkeep paid.
    #[serde(default)]
    pub strain: Strain,
    #[serde(default)]
    pub upkeep: i64,
    /// Coalition Logistics AI bought.
    #[serde(default)]
    pub logi: bool,
    /// The map's material in store, and what is on its way (`materials.rs`).
    #[serde(default)]
    pub stock: i32,
    #[serde(default)]
    pub dug: i32,
    /// Last time something of this player's was hit by an enemy it can
    /// name (JS `pl.alert`): where, when, and where the shot came from.
    #[serde(default)]
    pub alert: Option<Alert>,
    /// Difficulty level of the computer playing this seat, once it has
    /// moved: its production and income handicaps come from it.
    #[serde(default)]
    pub bot: Option<u8>,
    /// `AutoTroops` as last set for each type of carrier; new ones go by it.
    #[serde(default)]
    pub auto_troops: BTreeMap<String, bool>,
    /// Units produced so far by type (economies of scale, see `fleet.rs`).
    #[serde(default)]
    pub built: BTreeMap<String, u32>,
    /// For the after-action report only, so not in the fingerprint: clicks
    /// and hotkeys of the person in this seat, as their own machine counted
    /// them, and the orders carried out for a person and for a computer.
    #[serde(default)]
    pub inputs: u32,
    #[serde(default)]
    pub orders: [u32; 2],
    /// Tick this player was knocked out.
    #[serde(default)]
    pub out_at: Option<u64>,
    /// Value lost to each other player's weapons so far.
    #[serde(default)]
    pub hurt_by: BTreeMap<usize, i64>,
    /// When enemies last stood at their buildings or sites, and for how many
    /// bots they have been the target so far (`threat.rs`).
    #[serde(default)]
    pub pressed_at: u64,
    #[serde(default)]
    pub hunted: u32,
    /// When enemies last stood in their base itself, when a bot last set out
    /// for it, and how often one has: people get their attacks by turns.
    #[serde(default)]
    pub door_at: u64,
    #[serde(default)]
    pub called_at: u64,
    /// A night raid took the commander: no powers until then.
    #[serde(default)]
    pub captive_until: u64,
    #[serde(default)]
    pub calls: u32,
    /// Supply trucks bots have shot lately, the tick of the last one, and
    /// until when bots leave the rest alone.
    #[serde(default)]
    pub trucks_shot: (u32, u64),
    #[serde(default)]
    pub trucks_safe: u64,
}

impl Player {
    /// Actions so far: a person's clicks and hotkeys (or orders, when nobody
    /// told us the clicks), a computer's orders.
    pub fn actions(&self) -> u32 {
        self.inputs.max(self.orders[0]).saturating_add(self.orders[1])
    }
}

/// Where a player was last attacked (JS `pl.alert`), milli-units.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Alert {
    pub x: i32,
    pub z: i32,
    pub tick: u64,
    pub building: bool,
    /// Where the attacker stood.
    pub sx: i32,
    pub sz: i32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Config {
    pub seed: u32,
    pub players: Vec<PlayerConfig>,
    /// Playable coordinates in [-half_extent_milli, half_extent_milli].
    pub half_extent_milli: i32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum Command {
    Move {
        ids: Vec<EntityId>,
        x: i32,
        z: i32,
    },
    Attack {
        ids: Vec<EntityId>,
        target: EntityId,
    },
    AttackMove {
        ids: Vec<EntityId>,
        x: i32,
        z: i32,
    },
    Stop {
        ids: Vec<EntityId>,
    },
    Guard {
        ids: Vec<EntityId>,
        x: i32,
        z: i32,
        radius: i32,
    },
    Capture {
        ids: Vec<EntityId>,
        objective: u32,
    },
    Haul {
        ids: Vec<EntityId>,
        pile: Option<u32>,
    },
    ActivatePower {
        power_id: String,
        x: i32,
        z: i32,
    },
    Construct {
        builders: Vec<EntityId>,
        building_id: String,
        x: i32,
        z: i32,
        /// Facing step, 0..[`footprint::FACINGS`] (15 degrees each).
        #[serde(default)]
        rot: u8,
    },
    Work {
        builders: Vec<EntityId>,
        building: EntityId,
    },
    Train {
        building: EntityId,
        unit_id: String,
    },
    CancelProduction {
        building: EntityId,
        index: usize,
    },
    SpawnCatalogUnit {
        unit_id: String,
        x: i32,
        z: i32,
    },
    Spawn {
        x: i32,
        z: i32,
        spec: UnitSpec,
    },
    /// Research a general power at the building the catalog names.
    Research {
        building: EntityId,
        power_id: String,
    },
    /// Research an upgrade at a building.
    Upgrade {
        building: EntityId,
        upgrade_id: String,
    },
    /// Board a vehicle, garrison a bunker or tower, or go down a tunnel.
    Enter {
        ids: Vec<EntityId>,
        target: EntityId,
    },
    /// Let everyone out of a carrier, or only unit `one`.
    Unload {
        carrier: EntityId,
        one: Option<EntityId>,
    },
    /// Fly there and let everyone down by rope.
    UnloadAt { ids: Vec<EntityId>, x: i32, z: i32 },
    /// Carriers that load idle soldiers and set them down under fire by themselves.
    AutoTroops { ids: Vec<EntityId>, on: bool },
    /// Hold these units where they are, or let them go again (`lock.rs`).
    Lock { ids: Vec<EntityId>, on: bool },
    /// Roam the map, keeping out of fights they would lose (`patrol.rs`).
    Patrol { ids: Vec<EntityId>, on: bool },
    /// What only these units' general can do (`edges.rs`): at a place, against
    /// a target, or switched on and off, whichever the ability wants.
    Edge {
        ids: Vec<EntityId>,
        #[serde(default)]
        at: Option<(i32, i32)>,
        #[serde(default)]
        target: Option<EntityId>,
        #[serde(default)]
        on: bool,
    },
    /// What a nation makes of the night (`craft.rs`): switched on and off, or
    /// at a place.
    Craft {
        ids: Vec<EntityId>,
        #[serde(default)]
        at: Option<(i32, i32)>,
        #[serde(default)]
        on: bool,
    },
    /// Where a building's new units gather.
    Rally {
        building: EntityId,
        x: i32,
        z: i32,
    },
    /// Where the vehicles landed at a reinforcement pad drive to.
    RallyPad {
        pad: u32,
        x: i32,
        z: i32,
    },
    /// Sell a building for half its price.
    Sell {
        building: EntityId,
    },
    /// Pick the faction doctrine.
    Choose {
        id: String,
    },
    /// Fit a Coalition vehicle kit.
    Kit {
        ids: Vec<EntityId>,
        id: String,
    },
    /// Paint a zone for autonomous units with one of their doctrines.
    Mission {
        ids: Vec<EntityId>,
        doc: String,
        x: i32,
        z: i32,
    },
    /// Coalition: buy the Logistics AI.
    BuyLogistics,
    /// Star metal or chips for money (`sim/materials.rs`).
    SellMaterial {
        n: i32,
    },
    /// Engineers clear enemy mines, wire, traps and sandbags around a point.
    Sweep {
        ids: Vec<EntityId>,
        x: i32,
        z: i32,
    },
    /// Meridian: toggle a factory, barracks or airfield running dark.
    Dark {
        building: EntityId,
    },
    /// Win a civilian over with one of the recruiters among `ids` (the
    /// nearest ready one goes); see `covert.rs`.
    Convert {
        ids: Vec<EntityId>,
        person: u32,
    },
    /// Put on or take off a civilian disguise.
    Disguise {
        ids: Vec<EntityId>,
        on: bool,
    },
    /// Lookout agents start spotting.
    Spot {
        ids: Vec<EntityId>,
    },
    /// Saboteur agents go for an enemy building or ground vehicle.
    Sabotage {
        ids: Vec<EntityId>,
        target: EntityId,
    },
    /// Rebuild a Firebase as a C-RAM, TOW or radar firebase.
    Firebase {
        building: EntityId,
        to: String,
    },
    /// Buy the next mark (II, III) of a general's power.
    MarkPower {
        power_id: String,
    },
    /// Move a group into formation at (x, z) facing (fx, fz) (a direction,
    /// any length up to 1000 per axis), `width` milli-units wide (0 = auto).
    /// Builders clear the trees, fallen trees and rock round (x, z).
    Clear {
        ids: Vec<EntityId>,
        x: i32,
        z: i32,
    },
    /// The right-drag "aim the force" order.
    Aim {
        ids: Vec<EntityId>,
        x: i32,
        z: i32,
        fx: i32,
        fz: i32,
        width: i32,
        attack: bool,
    },
    /// Place a construction site and queue it behind the builder's current
    /// job (shift-place). Up to [`BUILD_QUEUE`] sites wait per builder.
    QueueBuild {
        builders: Vec<EntityId>,
        building_id: String,
        x: i32,
        z: i32,
        #[serde(default)]
        rot: u8,
    },
    /// Shift + right click: put a unit order (move, attack-move, aim,
    /// attack, guard, capture, enter, work, haul) behind each unit's current
    /// one instead of replacing it; see `orders.rs`.
    Queue {
        cmd: Box<Command>,
    },
    /// Builders rebuild or patch up bridge `bridge` (`repair`), or units
    /// with heavy weapons fire on it until it falls.
    Bridge {
        ids: Vec<EntityId>,
        bridge: u32,
        repair: bool,
    },
    /// Force attack: fire on the ground at (x, z), to bring down a bridge
    /// or an empty building there, or shell a spot.
    FireAt {
        ids: Vec<EntityId>,
        x: i32,
        z: i32,
    },
    /// Give a heavy battery you hold its target: an enemy, a spot of ground,
    /// or neither to let the crew choose again.
    Shell {
        site: u32,
        target: Option<EntityId>,
        at: Option<(i32, i32)>,
    },
}

/// Construction sites a builder can hold queued behind its current job.
pub const BUILD_QUEUE: usize = 4;

impl Command {
    /// Debug and test commands that create units without production. They are
    /// accepted by [`Game::command`] for local tools and tests, but must never
    /// be sent over the network: a peer could otherwise spawn free units with
    /// arbitrary stats, or drop real units anywhere on the map.
    pub fn is_debug(&self) -> bool {
        matches!(
            self,
            Command::Spawn { .. } | Command::SpawnCatalogUnit { .. }
        )
    }
}


/// What stops a building going down where the player asked
/// ([`Game::placement_blocker`]).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlaceBlock {
    /// Supply still lies within a few metres.
    Supply,
    /// A capture site is within a few metres.
    Site,
    /// Another building, field work or mine stands in the footprint.
    Building(EntityId),
    /// Too close to the edge of the map.
    Edge,
    /// Water, cliffs or other ground nothing can be built on.
    Ground,
    /// The team has never seen that ground.
    Unexplored,
    /// Another headquarters of the player's is too near.
    Headquarters,
    /// A mine goes beside a crash site only, and there is one there already.
    NoPlot,
    PlotTaken,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameError {
    InvalidPlayer,
    InvalidConfig,
    InvalidCommand,
    Unauthorized,
    InsufficientCredits,
    InsufficientMaterial,
    EntityNotFound,
    IdExhausted,
    UnknownMap,
    TooManyPlayersForMap,
    InvalidObjective,
    InvalidBuilding,
    InvalidUnit,
    InvalidMapTerrain,
    PowerUnavailable,
    /// None of the player's guns reaches the spot.
    OutOfReach,
}

/// Mulberry32, with exactly specified wrapping semantics.
/// The original JavaScript implementation is in src/util.js.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Rng {
    state: u32,
}
impl Rng {
    pub fn new(seed: u32) -> Self {
        Self { state: seed }
    }
    pub fn next_u32(&mut self) -> u32 {
        self.state = self.state.wrapping_add(0x6D2B79F5);
        let mut t = self.state;
        t = (t ^ (t >> 15)).wrapping_mul(1 | t);
        t = (t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t))) ^ t;
        t ^ (t >> 14)
    }

    pub fn state(&self) -> u32 {
        self.state
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Game {
    pub tick: u64,
    pub players: Vec<Player>,
    pub entities: Entities,
    pub half_extent_milli: i32,
    pub rng: Rng,
    pub map: Option<crate::data::MapLayout>,
    pub terrain: Option<crate::terrain::TerrainMap>,
    pub objectives: Vec<Objective>,
    pub piles: Vec<ResourcePile>,
    pub events: Vec<GameEvent>,
    /// What the bots spent of the coming tick's searches. Always nought
    /// between ticks, so it is not kept.
    #[serde(skip)]
    searched: i64,
    /// Set once at most one team is left; the simulation stops advancing.
    #[serde(default)]
    pub over: bool,
    /// The last team standing, or `None` for a draw or a match in progress.
    #[serde(default)]
    pub win_team: Option<u8>,
    /// Memory of the computer opponents, by seat.
    #[serde(default)]
    pub bots: BTreeMap<usize, BotMemory>,
    /// What a bot asked for and was refused, by seat: how often in a row and
    /// until which second it leaves that alone.
    #[serde(default)]
    pub refused: BTreeMap<usize, BTreeMap<String, (u32, f64)>>,
    /// Fog of war per team. Empty for games without a map.
    #[serde(default)]
    pub vision: Vision,
    /// Fog of war on (the default) or off.
    #[serde(default = "fog_default")]
    pub fog: bool,
    /// Power effects still to happen (bombs in flight, reinforcements).
    #[serde(default)]
    pub pending: Vec<Pending>,
    /// Fires left by incendiary strikes.
    #[serde(default)]
    pub zones: Vec<FireZone>,
    /// Areas revealed by recon.
    #[serde(default)]
    pub reveals: Vec<Reveal>,
    /// Supply drops (off unless [`Game::set_drops`] turns them on).
    #[serde(default)]
    pub drops: Drops,
    /// Strategic points (off unless [`Game::set_strategic_points`]).
    #[serde(default)]
    pub vp: StrategicPoints,
    /// Buildings give way late in the match ([`Game::set_final_offensive`]).
    #[serde(default)]
    pub finale: bool,
    /// Player start positions, by seat.
    #[serde(default)]
    pub starts: Vec<(i32, i32)>,
    /// Infantry waiting for a medic (field revive).
    #[serde(default)]
    pub downed: Vec<Downed>,
    /// Ashfall rubble that can be rebuilt cheaply.
    #[serde(default)]
    pub rubble: Vec<Rubble>,
    /// The map's civilian buildings.
    #[serde(default)]
    pub civ: crate::shared::Shared<Vec<CivSlot>>,
    /// Vehicle wrecks worth scrap to salvagers.
    #[serde(default)]
    pub wrecks: Vec<Wreck>,
    /// Trench lines dug by infantry (see `fieldworks.rs`).
    #[serde(default)]
    pub trenches: Vec<Trench>,
    /// Artillery and rocket rounds in the air.
    #[serde(default)]
    pub rounds: Vec<Round>,
    #[serde(default)]
    pub round_seq: u32,
    /// Civilians walking the map (see `covert.rs`).
    #[serde(default)]
    pub people: Vec<Person>,
    #[serde(default)]
    pub people_seq: u32,
    /// The map's bridges (see `bridges.rs`).
    #[serde(default)]
    pub bridges: Vec<bridges::Bridge>,
    /// Units that went down with a bridge, to die next tick.
    #[serde(default)]
    pub bridge_falls: Vec<EntityId>,
    /// Scripted missions turn the nations' openings off (`clear_openings`).
    #[serde(default)]
    pub no_openings: bool,
    /// Strike plans of robotic forces, by seat (see `fleet.rs`).
    #[serde(default)]
    pub fleets: BTreeMap<usize, fleet::Fleet>,
    /// Clocks of the reinforcement pads by site, and the helicopters out for
    /// them (see `landpad.rs`).
    #[serde(default)]
    pub pads: BTreeMap<u32, landpad::Pad>,
    #[serde(default)]
    pub lifts: Vec<landpad::Lift>,
    /// Night raids under way (see `raid.rs`).
    #[serde(default)]
    pub raids: Vec<raid::Raid>,
    /// Units roaming by themselves (see `patrol.rs`).
    #[serde(default)]
    pub patrols: Vec<patrol::Patrol>,
    /// What the generals' own abilities keep track of (see `edges.rs`).
    #[serde(default)]
    pub edges: edges::Edges,
    /// Day, night, weather and sensors (see `theater.rs`).
    #[serde(default)]
    pub theater: theater::Theater,
    /// Rain water and who is in its way (see `waters.rs`).
    #[serde(default)]
    pub waters: waters::Waters,
    /// What the nations make of it (see `craft.rs`).
    #[serde(default)]
    pub craft: craft::State,
    next_id: EntityId,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum GameEvent {
    /// A shot was fired; for effects and sound only. Direct fire hits at
    /// once; artillery and rockets fly as a [`Round`] for `flight` ticks.
    Fired {
        by: EntityId,
        target: EntityId,
        kind: DamageKind,
        splash_milli: i32,
        /// Shooter position, and the target (or a round's aim point).
        from: (i32, i32),
        to: (i32, i32),
        #[serde(default)]
        flight: u32,
        #[serde(default)]
        round: u32,
    },
    /// A heavy battery fired one shell; it flies as a [`Round`].
    BatteryFired { site: u32, owner: usize, barrel: u8, from: (i32, i32), to: (i32, i32), flight: u32, round: u32 },
    /// Point defense shot a round down.
    RoundDown { round: u32, at: (i32, i32) },
    /// A round came down; `hit` when it struck what it was aimed at.
    RoundLanded {
        round: u32,
        at: (i32, i32),
        kind: DamageKind,
        splash_milli: i32,
        hit: bool,
        /// The round's full damage (what a bridge it lands on takes a share of).
        #[serde(default)]
        damage: i32,
    },
    /// Water stands in a building (see `waters.rs`).
    Flooding { id: EntityId, owner: usize, at: (i32, i32) },
    /// A bridge fell (see `bridges.rs`).
    BridgeDown { bridge: u32, at: (i32, i32) },
    /// A bridge was rebuilt, by builders of `owner`'s.
    BridgeRebuilt { bridge: u32, at: (i32, i32), owner: Option<usize> },
    /// An empty civilian building was shelled into a ruin (see `fireat.rs`).
    CivRuined { id: EntityId, at: (i32, i32), catalog_id: Option<String> },
    /// `by` put a charge on `target`; it goes off in so many ticks.
    ChargeSet { by: EntityId, target: EntityId, at: (i32, i32), ticks: u32 },
    /// A power's bomb or charge went off.
    Blast { at: (i32, i32), r: i32, kind: DamageKind },
    /// One of Kahn's cars or buildings went up; a `Blast` comes with it.
    Bombed { id: EntityId, at: (i32, i32), r: i32, building: bool },
    /// A drone left one of the houses Rahl's infantry holds.
    HiveLaunch { house: EntityId, at: (i32, i32) },
    /// A civilian was won over and became `agent`.
    Converted { by: EntityId, agent: EntityId, at: (i32, i32), role: Role },
    /// A saboteur's charge went off on `target`.
    Sabotaged { by: EntityId, target: EntityId, at: (i32, i32) },
    /// A spy balloon `by` hacked enemy building `target`: shut it down
    /// for `stun` ticks and/or drained `stolen` credits from `victim`.
    Uplinked {
        by: EntityId,
        owner: usize,
        victim: usize,
        target: EntityId,
        at: (i32, i32),
        stun: u32,
        stolen: i32,
    },
    /// A lookout started spotting.
    Spotting { id: EntityId, at: (i32, i32) },
    /// A Humvee popped smoke.
    Smoke { id: EntityId, at: (i32, i32) },
    /// A missile was spoofed by a jammer and missed.
    Spoofed { id: EntityId, at: (i32, i32) },
    /// A unit or building changed sides (subversion or a cyber takeover).
    Defected { id: EntityId, from: usize, to: usize, at: (i32, i32), building: bool },
    /// A pirate skiff boarded an enemy vessel `id` and took it for `to`;
    /// the skiff `by` is gone, its crew aboard the prize.
    Boarded { by: EntityId, id: EntityId, from: usize, to: usize, at: (i32, i32) },
    /// A cyber specialist drained credits from a building it shut down.
    Siphoned { owner: usize, victim: usize, amount: i32 },
    /// A cyber specialist started turning `id`; it changes sides in `secs`.
    Hacking { by: usize, victim: usize, id: EntityId, at: (i32, i32), secs: u32 },
    /// A building finished going up.
    Built { owner: usize, id: EntityId, catalog_id: String, at: (i32, i32) },
    /// A medic, repair vehicle or base patched a unit up.
    Healed { id: EntityId },
    /// A sniper or barrage pinned infantry, or an ATGM shocked a crew.
    Suppressed { id: EntityId },
    /// Money came in at a spot: a hauler's load, an income building or
    /// specialist, a captured derrick.
    Cash { owner: usize, at: (i32, i32), amount: i32 },
    /// A salvager stripped a wreck.
    Salvaged { owner: usize, by: EntityId, at: (i32, i32), amount: i32 },
    /// Scrap or scavenging made a unit tougher.
    Boosted { id: EntityId },
    /// A satellite went up, and passed over enemy headquarters.
    SatLaunch { owner: usize, at: (i32, i32) },
    SatPass { owner: usize, hqs: Vec<(i32, i32)> },
    /// A power was bought up to Mark II or III.
    PowerMarked { owner: usize, power: String, mark: u8 },
    /// A unit gained a rank.
    Promoted {
        id: EntityId,
        owner: usize,
        vet: u8,
        catalog_id: Option<String>,
        kills: u32,
        at: (i32, i32),
    },
    /// A building was sold.
    Sold {
        id: EntityId,
        owner: usize,
        credits: i32,
        catalog_id: Option<String>,
        at: (i32, i32),
    },
    /// A player picked a doctrine.
    DoctrineChosen {
        owner: usize,
        id: String,
        name: String,
    },
    /// A kit was fitted to a vehicle.
    KitFitted {
        id: EntityId,
        owner: usize,
        kit: String,
    },
    /// Active protection shot down an incoming missile or drone.
    Intercepted {
        id: EntityId,
        at: (i32, i32),
    },
    /// An infantry group's position reached a new stage of digging in
    /// (`DigStage` as a number: 1 trench .. 5 concealed).
    DugIn {
        id: EntityId,
        owner: usize,
        stage: u8,
        at: (i32, i32),
    },
    /// An engineer cleared (or a vehicle flattened) a field work.
    Cleared {
        id: EntityId,
        at: (i32, i32),
    },
    /// A dozer cleared a cell: a tree (or fallen tree) dragged off, or
    /// rock broken up and the bank cut down.
    GroundCleared {
        by: EntityId,
        at: (i32, i32),
        tree: bool,
    },
    /// A mine or roadside charge went off.
    MineBlast {
        id: EntityId,
        at: (i32, i32),
        splash_milli: i32,
    },
    /// A supply flight is on its way to a drop zone.
    /// A strike group broke off a fight it was losing.
    Withdrawing { owner: usize, at: (i32, i32) },
    CargoInbound {
        owner: usize,
        zone: EntityId,
    },
    /// A supply flight dropped its pallet.
    CargoDropped {
        owner: usize,
        zone: EntityId,
        amount: i32,
        at: (i32, i32),
    },
    /// A helicopter set out for a reinforcement pad.
    LiftInbound { owner: usize, pad: u32 },
    /// It set its vehicle down.
    LiftLanded { owner: usize, pad: u32, id: EntityId, unit_id: String, at: (i32, i32) },
    /// It was shot down with the vehicle still on the sling.
    LiftLost { owner: usize, pad: u32, unit_id: String, at: (i32, i32) },
    /// The pad was lost before it got there: it turned back.
    LiftTurned { owner: usize, pad: u32 },
    /// Something `owner`'s night raid does, and where (see `raid.rs`).
    Raid { owner: usize, at: (i32, i32), beat: raid::Beat },
    /// A unit left the map (supply flights).
    Departed {
        id: EntityId,
    },
    /// An Elite or Heroic unit was killed.
    Fallen {
        owner: usize,
        id: EntityId,
        vet: u8,
        name: String,
        kills: u32,
    },
    /// Infantry fell near a medic and is only down.
    Downed {
        owner: usize,
        medic: EntityId,
        at: (i32, i32),
    },
    /// A medic got a downed soldier back up.
    Revived {
        owner: usize,
        id: EntityId,
        at: (i32, i32),
    },
    /// Point defense shot down a round aimed at `at`.
    PointDefense {
        by: EntityId,
        at: (i32, i32),
    },
    /// A radar firebase heard a launcher fire.
    CounterBattery {
        team: u8,
        id: EntityId,
        at: (i32, i32),
    },
    /// A Leonidas microwave pulse along `dir` from `at`.
    Microwave {
        by: EntityId,
        at: (i32, i32),
        dir: (i32, i32),
        burnt: u32,
    },
    /// A Firebase was rebuilt as one of its upgrades.
    Upgraded {
        owner: usize,
        old: EntityId,
        new: EntityId,
        catalog_id: String,
    },
    /// A Meridian building switched dark running on or off.
    DarkFactory {
        owner: usize,
        building: EntityId,
        on: bool,
    },
    /// Autonomous units were given a zone.
    MissionSet {
        owner: usize,
        doc: String,
        x: i32,
        z: i32,
    },
    /// Training refused: not enough bandwidth for another autonomous unit.
    NoBandwidth {
        owner: usize,
    },
    /// A player's army went past a new logistics strain band (1 to 3).
    Strain {
        owner: usize,
        band: u8,
    },
    /// The final offensive: buildings take `pct` percent more damage from now
    /// on. Zero is the notice a minute before it begins.
    FinalOffensive {
        pct: u16,
    },
    /// A team's strategic points meter passed `pct` percent.
    StrategicPoints {
        team: u8,
        pct: u8,
    },
    /// An airborne vehicle is on its way to its rally point by air; it lands
    /// in `secs` seconds.
    Dropping {
        owner: usize,
        unit_id: String,
        at: (i32, i32),
        secs: u32,
    },
    /// A transport is on its way to a held airfield with a squad
    /// (strongholds.rs).
    Airlanding {
        owner: usize,
        at: (i32, i32),
    },
    /// A held tank works finished a tank.
    RolledOut {
        owner: usize,
        unit_id: String,
        at: (i32, i32),
    },
    /// A supply crate is parachuting in.
    CrateDropped {
        id: u32,
        x: i32,
        z: i32,
    },
    /// A unit claimed a supply crate. `n` counts units promoted or repaired.
    CrateOpened {
        id: u32,
        owner: usize,
        kind: CrateKind,
        x: i32,
        z: i32,
        amount: i32,
        n: u32,
    },
    EntityDestroyed {
        id: EntityId,
        owner: usize,
        building: bool,
        /// Catalog id of what died, for messages and the match report.
        #[serde(default)]
        catalog_id: Option<String>,
        /// Player and entity whose fire killed it, when a weapon did.
        #[serde(default)]
        by: Option<(usize, EntityId)>,
        /// Where it died.
        #[serde(default)]
        at: (i32, i32),
    },
    ObjectiveCaptured {
        id: u32,
        owner: usize,
    },
    PowerActivated {
        owner: usize,
        id: String,
        x: i32,
        z: i32,
    },
    LowPower {
        owner: usize,
        active: bool,
    },
    /// A tank drove over something: 0 a soldier, 1 a vehicle, 2 a wall or field work.
    Crushed {
        by: EntityId,
        at: (i32, i32),
        what: u8,
    },
    /// Back from the regiment (`edges/armor.rs`): `id` is what `was` before.
    Returned {
        owner: usize,
        id: EntityId,
        was: EntityId,
        unit_id: String,
        at: (i32, i32),
    },
    UnitProduced {
        owner: usize,
        building: EntityId,
        unit_id: String,
    },
    /// The player can no longer rebuild; their buildings are shown to enemies.
    Exposed {
        owner: usize,
    },
    /// A France player gave up before the first shot (the easter egg).
    Surrendered {
        owner: usize,
    },
    Defeated {
        owner: usize,
    },
    /// `team` is the winning team, or `None` when nobody is left.
    MatchOver {
        team: Option<u8>,
    },
    /// The player reached a new general rank.
    RankUp {
        owner: usize,
        rank: u8,
    },
    /// A power or upgrade finished researching.
    Researched {
        owner: usize,
        id: String,
        upgrade: bool,
    },
    /// A building changed sides (Ashfall terror power).
    BuildingTurned {
        id: EntityId,
        from: usize,
        to: usize,
    },
    /// Unit `id` got into `carrier`.
    Entered {
        id: EntityId,
        carrier: EntityId,
    },
    /// Unit `id` got out of `carrier`, or was thrown out when it fell.
    Exited {
        id: EntityId,
        carrier: EntityId,
    },
}

impl Game {
    pub fn new(cfg: Config) -> Result<Self, GameError> {
        if cfg.players.is_empty()
            || cfg.players.len() > 16
            || cfg.half_extent_milli <= 0
            || cfg.half_extent_milli > 1_000_000
            || cfg.players.iter().any(|p| p.starting_credits < 0)
        {
            return Err(GameError::InvalidConfig);
        }
        Ok(Self {
            tick: 0,
            players: cfg
                .players
                .into_iter()
                .map(|p| Player {
                    faction: p.faction,
                    team: p.team,
                    credits: p.starting_credits,
                    defeated: false,
                    power: 0,
                    power_use: 0,
                    low_power: false,
                    researched_powers: BTreeMap::new(),
                    general: String::new(),
                    powers: Vec::new(),
                    xp: 0,
                    rank: 0,
                    upgrades: Default::default(),
                    exposed: false,
                    choice: None,
                    choice_until: 0,
                    strain: Strain::default(),
                    upkeep: 0,
                    logi: false,
                    stock: 0,
                    dug: 0,
                    alert: None,
                    bot: None,
                    auto_troops: BTreeMap::new(),
                    built: BTreeMap::new(),
                    inputs: 0,
                    orders: [0; 2],
                    out_at: None,
                    hurt_by: BTreeMap::new(),
                    pressed_at: 0,
                    hunted: 0,
                    door_at: 0,
                    called_at: 0,
                    captive_until: 0,
                    calls: 0,
                    trucks_shot: (0, 0),
                    trucks_safe: 0,
                })
                .collect(),
            entities: Entities::default(),
            half_extent_milli: cfg.half_extent_milli,
            rng: Rng::new(cfg.seed.wrapping_mul(977).wrapping_add(5)),
            map: None,
            terrain: None,
            objectives: Vec::new(),
            piles: Vec::new(),
            events: Vec::new(),
            searched: 0,
            over: false,
            win_team: None,
            bots: BTreeMap::new(),
            refused: BTreeMap::new(),
            vision: Vision::default(),
            fog: true,
            pending: Vec::new(),
            zones: Vec::new(),
            reveals: Vec::new(),
            drops: Drops::default(),
            starts: Vec::new(),
            vp: StrategicPoints::default(),
            finale: false,
            downed: Vec::new(),
            rubble: Vec::new(),
            civ: Default::default(),
            wrecks: Vec::new(),
            trenches: Vec::new(),
            rounds: Vec::new(),
            round_seq: 0,
            people: Vec::new(),
            people_seq: 0,
            bridges: Vec::new(),
            bridge_falls: Vec::new(),
            no_openings: false,
            fleets: BTreeMap::new(),
            pads: BTreeMap::new(),
            lifts: Vec::new(),
            raids: Vec::new(),
            patrols: Vec::new(),
            edges: edges::Edges::default(),
            theater: theater::Theater::default(),
            waters: waters::Waters::default(),
            craft: craft::State::default(),
            next_id: 1,
        })
        .map(|mut g: Game| {
            g.init_generals();
            g
        })
    }

    /// Create a game using an authored map layout. `half_extent_milli` is
    /// derived from the map's grid dimensions, and player start/objective
    /// coordinates are expanded from its symmetry definition.
    pub fn new_on_map(cfg: Config, map_id: &str) -> Result<Self, GameError> {
        Self::new_on_map_at(cfg, map_id, &[])
    }

    /// Works out now what ships will ask of the map in the middle of a tick:
    /// for a new match and one just loaded.
    pub fn chart(&self) {
        if let Some(t) = self.terrain.as_ref().filter(|t| t.water().size.iter().any(|s| *s >= naval::MIN_SEA)) {
            t.lanes();
        }
    }

    /// [`Self::new_on_map`] with chosen start positions: `spots[i]` is the
    /// map start (0-based, in the map's authored order) player `i` begins
    /// at. Players without one (or past the end of `spots`) take the
    /// lowest start nobody asked for, in player order.
    pub fn new_on_map_at(
        mut cfg: Config,
        map_id: &str,
        spots: &[Option<usize>],
    ) -> Result<Self, GameError> {
        let map = crate::data::GameCatalog::embedded()
            .map_layout(map_id)
            .ok_or(GameError::UnknownMap)?;
        let terrain = crate::terrain::TerrainMap::embedded(map_id)
            .map_err(|_| GameError::InvalidMapTerrain)?;
        if cfg.players.len() > 16 {
            return Err(GameError::TooManyPlayersForMap);
        }
        let order = assign_starts(cfg.players.len(), spots)?;
        let needed = order.iter().map(|i| i + 1).max().unwrap_or(0);
        let expanded = expanded_starts(&map.starts, needed.max(cfg.players.len()), &terrain)?;
        let starts: Vec<crate::data::MapPoint> = order.iter().map(|&i| expanded[i]).collect();
        cfg.half_extent_milli = terrain.half_extent_milli;
        let mut game = Self::new(cfg)?;
        for (kind, points) in [
            (ObjectiveKind::Derrick, map.derricks.iter()),
            (ObjectiveKind::Refinery, map.refineries.iter()),
            (ObjectiveKind::Port, map.ports.iter()),
            (ObjectiveKind::Landmark, map.landmarks.iter()),
            (ObjectiveKind::Depot, map.depots.iter()),
            (ObjectiveKind::HeavyGun, map.heavyguns.iter()),
            (ObjectiveKind::Pad, map.pads.iter()),
            (ObjectiveKind::Airhead, map.airheads.iter()),
            (ObjectiveKind::Battery, map.batteries.iter()),
            (ObjectiveKind::Radar, map.radars.iter()),
            (ObjectiveKind::Hospital, map.hospitals.iter()),
            (ObjectiveKind::Armsworks, map.armsworks.iter()),
            (ObjectiveKind::Bunker, map.bunkers.iter()),
            (ObjectiveKind::Bank, map.banks.iter()),
            (ObjectiveKind::Lockhouse, map.lockhouses.iter()),
            (ObjectiveKind::Mine, map.mines.iter()),
            (ObjectiveKind::Fab, map.fabs.iter()),
        ] {
            for (i, point) in points.enumerate() {
                let (radius, secs, income) = kind.terms();
                let crash = map.crashes.get(i).filter(|_| kind == ObjectiveKind::Mine);
                let rich = match kind {
                    ObjectiveKind::Mine => crash.map_or(1, |c| c.rich),
                    ObjectiveKind::Fab => map.fab_rich.get(i).copied().unwrap_or(1),
                    _ => 1,
                };
                let facing = crash.map_or(0, |c| footprint::facing_toward(((c.plot.x - c.x) * 1000.0).round() as i64, ((c.plot.z - c.z) * 1000.0).round() as i64));
                let income = map.pays.get(kind.id()).copied().unwrap_or(income);
                let id = game.objectives.len() as u32;
                game.objectives.push(Objective {
                    id,
                    kind,
                    x: (point.x * 1000.0).round() as i32,
                    z: (point.z * 1000.0).round() as i32,
                    radius,
                    capture_ticks: 0,
                    capture_ticks_required: TICKS_PER_SECOND * secs,
                    capture_by: None,
                    income,
                    income_ticks: 0,
                    owner: None,
                    guns: None,
                    timer: 0,
                    flights: 0,
                    gun: None,
                    rich,
                    facing,
                });
            }
        }
        for point in &map.supply_piles {
            let id = game.piles.len() as u32;
            game.piles.push(ResourcePile {
                id,
                x: (point.x * 1000.0).round() as i32,
                z: (point.z * 1000.0).round() as i32,
                amount: 16_000,
            });
        }
        game.map = Some(map);
        game.terrain = Some(terrain.clone());
        for i in 0..game.objectives.len() {
            let o = &game.objectives[i];
            if o.kind == ObjectiveKind::HeavyGun {
                let gun = game.new_gun(o.x, o.z);
                game.objectives[i].guns = Some(gun);
            }
        }
        game.raise_walls(map_id);
        game.grade_civ_sites();
        game.init_bridges();
        game.vision = Vision::new(
            terrain.half_extent_milli,
            game.players
                .iter()
                .map(|p| p.team)
                .collect::<std::collections::BTreeSet<_>>(),
        );
        for (player, start) in starts.iter().take(game.players.len()).enumerate() {
            if game.players[player].faction.surrenders() {
                // France: the seat stays empty and gives up on the first check.
                let hx = snap_map_coord((start.x * 1000.0).round() as i32);
                let hz = snap_map_coord((start.z * 1000.0).round() as i32);
                game.starts.push((hx, hz));
                continue;
            }
            let faction = game.players[player].faction.key();
            let hq_id = format!("{faction}_hq");
            let hq_spec =
                UnitSpec::from_building_catalog(&hq_id).ok_or(GameError::InvalidBuilding)?;
            let hx = snap_map_coord((start.x * 1000.0).round() as i32);
            let hz = snap_map_coord((start.z * 1000.0).round() as i32);
            game.starts.push((hx, hz));
            let hq_def = crate::data::GameCatalog::embedded()
                .building(&hq_id)
                .ok_or(GameError::InvalidBuilding)?;
            if !game.fits_ground(&hq_def, hx, hz) {
                return Err(GameError::InvalidMapTerrain);
            }
            game.insert_entity(
                player,
                EntityKind::Building,
                hx,
                hz,
                hq_spec,
                Some(hq_id),
                None,
            )?;

            let faction_def = game.force(player);
            let builder_id = faction_def["builder"]
                .as_str()
                .ok_or(GameError::InvalidConfig)?
                .to_owned();
            let builder_spec = UnitSpec::from_catalog(&builder_id).ok_or(GameError::InvalidUnit)?;
            let length = (start.x * start.x + start.z * start.z).sqrt().max(1.0);
            let bx0 = snap_map_coord(((start.x - start.x / length * 13.0) * 1000.0).round() as i32);
            let bz0 = snap_map_coord(((start.z - start.z / length * 13.0) * 1000.0).round() as i32);
            let (bcx, bcz) = terrain.world_cell(bx0, bz0);
            let (bcx, bcz) = terrain
                .nearest_walkable(bcx, bcz, true, 8)
                .ok_or(GameError::InvalidMapTerrain)?;
            let (bx, bz) = terrain.cell_center(bcx, bcz);
            let hq_size = (hq_def["size"].as_f64().unwrap_or(2.0) * 1000.0).round() as i64;
            let min_builder_gap = hq_size + 1500;
            if (i64::from(bx) - i64::from(hx)).abs() < min_builder_gap
                && (i64::from(bz) - i64::from(hz)).abs() < min_builder_gap
            {
                return Err(GameError::InvalidMapTerrain);
            }
            game.insert_entity(
                player,
                EntityKind::Unit,
                bx,
                bz,
                builder_spec,
                Some(builder_id),
                None,
            )?;
            // The nation's opening force falls in beside the builder.
            let (ox, oz) = (f64::from(bx - hx), f64::from(bz - hz));
            let ol = (ox * ox + oz * oz).sqrt().max(1.0);
            game.spawn_opening(player, bx, bz, ox / ol, oz / ol);
        }
        game.init_civ();
        game.init_people();
        game.update_detection();
        game.update_vision();
        game.chart();
        Ok(game)
    }

    fn insert_entity(
        &mut self,
        owner: usize,
        kind: EntityKind,
        x: i32,
        z: i32,
        spec: UnitSpec,
        catalog_id: Option<String>,
        construction: Option<Construction>,
    ) -> Result<EntityId, GameError> {
        if !self.in_bounds(x, z) {
            return Err(GameError::InvalidCommand);
        }
        let id = self.next_id;
        self.next_id = id.checked_add(1).ok_or(GameError::IdExhausted)?;
        let hp = if construction.is_some() {
            (spec.hp / 10).max(1)
        } else {
            spec.hp
        };
        let auto = (kind == EntityKind::Unit)
            .then(|| catalog_id.as_deref().and_then(abilities::unit_def_id))
            .flatten();
        let perks = match (&catalog_id, kind) {
            (Some(id), EntityKind::Unit) => self.unit_perks(owner, id),
            _ => Perks::default(),
        };
        // Bonus Supply Cache: the credits it holds.
        let cargo = match (&catalog_id, kind) {
            (Some(id), EntityKind::Building) if id.starts_with("bonus_") => crate::data::GameCatalog::embedded()
                .building(id)
                .and_then(|d| d["bonus"]["cash"].as_i64())
                .unwrap_or(0) as i32,
            _ => 0,
        };
        let cargo_capacity = catalog_unit_capacity(catalog_id.as_deref());
        let cargo_capacity = if perks.cap > 0 { cargo_capacity * i32::from(perks.cap) / 1000 } else { cargo_capacity };
        // Naval yards turn their pier out to the water.
        let facing = match (&catalog_id, kind, &self.terrain) {
            (Some(id), EntityKind::Building, Some(t)) => crate::data::GameCatalog::embedded()
                .building(id)
                .filter(|d| naval::is_yard(d))
                .and_then(|d| naval::yard_facing(t, d, x, z, 0))
                .unwrap_or(0),
            _ => 0,
        };
        let ammo = match (&catalog_id, kind) {
            (Some(id), EntityKind::Unit) => self.max_ammo(owner, id),
            _ => 0,
        };
        self.entities.insert(
            id,
            Entity {
                id,
                owner,
                kind,
                x,
                z,
                hp,
                spec,
                catalog_id,
                def_at: Default::default(),
                construction,
                production: Vec::new(),
                path: Vec::new(),
                path_index: 0,
                path_target: None,
                path_retry: 0,
                cargo,
                cargo_capacity,
                order: Order::Idle,
                cooldown: 0,
                emp_ticks: 0,
                burn_ticks: 0,
                burn_damage: 0,
                movement_remainder: 0,
                resume: None,
                leash: None,
                still_since: self.tick,
                fired_at: None,
                era_ready: 0,
                detected: Vec::new(),
                inside: None,
                fire_from: 0,
                research: None,
                jam_until: 0,
                slow_until: 0,
                stuck_from: (0, 0),
                dodge_at: 0,
                parked: false,
                home: None,
                ammo: ammo,
                max_ammo: ammo,
                rearm: 0,
                loiter: 0,
                egress: None,
                orbit: None,
                pending_move: None,
                vet: 0,
                xp: 0,
                kills: 0,
                rally: None,
                kit: None,
                aps_ready: 0,
                hit_at: 0,
                wired: false,
                grade_milli: 0,
                bagged: false,
                sweep: None,
                sweep_work: 0,
                mission: None,
                stall: false,
                fixing: false,
                hive_t: 0,
                sortie_at: 0,
                drop_timer: 0,
                cargo_run: None,
                revive_at: 0,
                dark: false,
                civ_sight: 0,
                pd_ready: 0,
                pd_mag: 0,
                hpm_ready: 0,
                cb_until: 0,
                stuck: 0,
                stuck_tries: 0,
                rest: None,
                dig: Default::default(),
                wing: (0, 0),
                tac: Tactics::default(),
                sea: naval::Sea::default(),
                perks,
                facing,
            },
        );
        {
            if let Some(d) = auto.filter(|d| json_truthy(&d["auto"]) && d["w"].is_object()) {
                let life = d["life"].as_f64().unwrap_or(70.0);
                if let Some(u) = self.entities.get_mut(&id) {
                    u.tac.expires = self.tick + (life * f64::from(TICKS_PER_SECOND)) as u64;
                }
            }
        }
        if kind == EntityKind::Building {
            self.grade_pad(id);
        }
        Ok(id)
    }

    fn in_bounds(&self, x: i32, z: i32) -> bool {
        i64::from(x).abs() <= i64::from(self.half_extent_milli)
            && i64::from(z).abs() <= i64::from(self.half_extent_milli)
    }

    pub fn terrain_height_at(&self, x: i32, z: i32) -> Option<f64> {
        self.terrain.as_ref().map(|terrain| terrain.height_at(x, z))
    }

    pub fn command(&mut self, owner: usize, cmd: Command) -> Result<(), GameError> {
        if owner >= self.players.len() {
            return Err(GameError::InvalidPlayer);
        }
        // Units a mission script puts down are nobody's orders.
        let counts = !cmd.is_debug();
        let wish = if self.players[owner].bot.is_some() { cmd.wish() } else { None };
        if wish.as_ref().is_some_and(|w| self.left_alone(owner, w)) {
            return Err(GameError::InvalidCommand);
        }
        let meant = if counts && self.players[owner].bot.is_none() { self.meant_by(&cmd) } else { Vec::new() };
        let done = self.take_order(owner, cmd);
        if done.is_ok() {
            self.note_orders(owner, meant);
        }
        if let Some(w) = wish {
            self.bot_answer(owner, w, done);
        }
        if done.is_ok() && counts {
            let p = &mut self.players[owner];
            p.orders[usize::from(p.bot.is_some())] += 1;
        }
        done
    }

    fn take_order(&mut self, owner: usize, cmd: Command) -> Result<(), GameError> {
        if let Command::Queue { cmd } = cmd {
            self.end_patrol(owner, cmd.replaces_queue_of());
            return self.queue_order(owner, *cmd);
        }
        self.end_patrol(owner, cmd.replaces_queue_of());
        // A plain order replaces the units' queued waypoints.
        let tick = self.tick;
        for id in cmd.replaces_queue_of() {
            if let Some(e) = self.entities.get_mut(id).filter(|e| e.owner == owner) {
                e.tac.orders.clear();
                edges::air::told(e, tick);
            }
        }
        self.command_inner(owner, cmd)
    }

    /// [`Self::command`] without touching the order queue (the queue uses
    /// it to start the next waypoint).
    pub(super) fn command_inner(&mut self, owner: usize, cmd: Command) -> Result<(), GameError> {
        match cmd {
            Command::Queue { .. } => Err(GameError::InvalidCommand),
            Command::Spawn { x, z, spec } => {
                if !self.in_bounds(x, z) || !spec.valid() {
                    return Err(GameError::InvalidCommand);
                }
                if self.players[owner].credits < spec.cost {
                    return Err(GameError::InsufficientCredits);
                }
                self.players[owner].credits -= spec.cost;
                let kind = if spec.class == UnitClass::Building {
                    EntityKind::Building
                } else {
                    EntityKind::Unit
                };
                self.insert_entity(owner, kind, x, z, spec, None, None)?;
                Ok(())
            }
            Command::SpawnCatalogUnit { unit_id, x, z } => {
                self.spawn_catalog_unit(owner, &unit_id, x, z)
            }
            Command::Construct {
                builders,
                building_id,
                x,
                z,
                rot,
            } => self.construct(owner, &builders, &building_id, x, z, rot),
            Command::Work { builders, building } => self.assign_work(owner, &builders, building),
            Command::Train { building, unit_id } => self.train(owner, building, &unit_id),
            Command::CancelProduction { building, index } => {
                self.cancel_production(owner, building, index)
            }
            Command::Haul { ids, pile } => {
                if pile.is_some_and(|id| !self.piles.iter().any(|p| p.id == id && p.amount > 0)) {
                    return Err(GameError::InvalidCommand);
                }
                if ids.is_empty() || ids.len() > MAX_ORDER_IDS {
                    return Err(GameError::InvalidCommand);
                }
                for id in &ids {
                    let e = self.entities.get(id).ok_or(GameError::EntityNotFound)?;
                    if e.owner != owner {
                        return Err(GameError::Unauthorized);
                    }
                    if e.cargo_capacity <= 0 {
                        return Err(GameError::InvalidCommand);
                    }
                }
                for id in ids {
                    let e = self.entities.get_mut(&id).expect("validated hauler");
                    if e.inside.is_some() {
                        continue;
                    }
                    e.order = Order::Haul {
                        pile,
                        phase: if e.cargo > 0 {
                            HaulPhase::ToDropoff
                        } else {
                            HaulPhase::ToPile
                        },
                        ticks_left: 0,
                    };
                    e.path.clear();
                    e.path_target = None;
                    e.path_index = 0;
                    e.path_retry = 0;
                }
                Ok(())
            }
            Command::ActivatePower { power_id, x, z } => self.use_power(owner, &power_id, x, z),
            Command::Research { building, power_id } => {
                self.order_research(owner, building, &power_id, false)
            }
            Command::Upgrade {
                building,
                upgrade_id,
            } => self.order_research(owner, building, &upgrade_id, true),
            Command::Enter { ids, target } => self.order_enter(owner, &ids, target),
            // The helicopters of a night raid know when to let their men out.
            Command::Unload { carrier, .. } if self.raids.iter().any(|r| r.chinook == Some(carrier)) => Err(GameError::InvalidCommand),
            Command::Unload { carrier, one } => self.unload(owner, carrier, one),
            Command::UnloadAt { ids, x, z } => self.unload_at(owner, &ids, x, z),
            Command::AutoTroops { ids, on } => self.auto_troops(owner, &ids, on),
            Command::Lock { ids, on } => self.order_lock(owner, &ids, on),
            Command::Patrol { ids, on } => self.order_patrol(owner, &ids, on),
            Command::Edge { ids, at, target, on } => self.order_edge(owner, &ids, at, target, on),
            Command::Craft { ids, at, on } => self.order_craft(owner, &ids, at, on),
            Command::Rally { building, x, z } => self.set_rally(owner, building, x, z),
            Command::RallyPad { pad, x, z } => self.rally_pad(owner, pad, x, z),
            Command::Sell { building } => self.sell(owner, building),
            Command::Choose { id } => self.choose(owner, &id),
            Command::Kit { ids, id } => self.give_kit(owner, &ids, &id),
            Command::Sweep { ids, x, z } => self.order_sweep(owner, &ids, x, z),
            Command::BuyLogistics => self.buy_logistics(owner),
            Command::SellMaterial { n } => self.sell_material(owner, n),
            Command::Dark { building } => self.toggle_dark(owner, building),
            Command::Firebase { building, to } => self.upgrade_firebase(owner, building, &to),
            Command::Convert { ids, person } => self.order_convert(owner, &ids, person),
            Command::Disguise { ids, on } => self.order_disguise(owner, &ids, on),
            Command::Spot { ids } => self.order_spot(owner, &ids),
            Command::Sabotage { ids, target } => self.order_sabotage(owner, &ids, target),
            Command::MarkPower { power_id } => self.mark_power(owner, &power_id),
            Command::Mission { ids, doc, x, z } => self.order_mission(owner, &ids, &doc, x, z),
            Command::Aim { ids, x, z, fx, fz, width, attack } => {
                self.cancel_covert_jobs(&ids);
                self.order_aim(owner, &ids, x, z, (fx, fz), width, attack)
            }
            Command::QueueBuild { builders, building_id, x, z, rot } => {
                self.queue_build(owner, &builders, &building_id, x, z, rot)
            }
            Command::Clear { ids, x, z } => self.order_clear(owner, &ids, x, z),
            Command::Bridge { ids, bridge, repair } => self.order_bridge(owner, &ids, bridge, repair),
            Command::Shell { site, target, at } => self.order_battery(owner, site, target, at),
            Command::FireAt { ids, x, z } => {
                self.cancel_covert_jobs(&ids);
                self.order_fire_at(owner, &ids, x, z)
            }
            cmd => {
                let (ids, order) = match cmd {
                    Command::Move { ids, x, z } => {
                        if !self.in_bounds(x, z) {
                            return Err(GameError::InvalidCommand);
                        }
                        (ids, Order::Move { x, z })
                    }
                    Command::AttackMove { ids, x, z } => {
                        if !self.in_bounds(x, z) {
                            return Err(GameError::InvalidCommand);
                        }
                        (ids, Order::AttackMove { x, z })
                    }
                    Command::Guard { ids, x, z, radius } => {
                        if !self.in_bounds(x, z) || radius < 0 || radius > self.half_extent_milli {
                            return Err(GameError::InvalidCommand);
                        }
                        (ids, Order::Guard { x, z, radius })
                    }
                    Command::Capture { ids, objective } => {
                        let o = self.objectives.get(objective as usize).ok_or(GameError::InvalidObjective)?;
                        if o.kind == ObjectiveKind::Mine {
                            self.may_mine(owner, o)?;
                        }
                        (ids, Order::Capture { objective })
                    }
                    Command::Construct { .. }
                    | Command::Work { .. }
                    | Command::Train { .. }
                    | Command::CancelProduction { .. }
                    | Command::SpawnCatalogUnit { .. } => unreachable!(),
                    Command::Haul { .. } => unreachable!(),
                    Command::ActivatePower { .. } => unreachable!(),
                    Command::Enter { .. }
                    | Command::Unload { .. }
                    | Command::UnloadAt { .. }
                    | Command::AutoTroops { .. }
                    | Command::Lock { .. }
                    | Command::Patrol { .. }
                    | Command::Edge { .. }
                    | Command::Craft { .. }
                    | Command::Research { .. }
                    | Command::Upgrade { .. }
                    | Command::Rally { .. }
                    | Command::RallyPad { .. }
                    | Command::Sell { .. }
                    | Command::Choose { .. }
                    | Command::Kit { .. }
                    | Command::Sweep { .. }
                    | Command::SellMaterial { .. }
                    | Command::BuyLogistics
                    | Command::Dark { .. }
                    | Command::Firebase { .. }
                    | Command::Convert { .. }
                    | Command::Disguise { .. }
                    | Command::Spot { .. }
                    | Command::Sabotage { .. }
                    | Command::MarkPower { .. }
                    | Command::Aim { .. }
                    | Command::QueueBuild { .. }
                    | Command::Clear { .. }
                    | Command::Bridge { .. }
                    | Command::FireAt { .. }
                    | Command::Shell { .. }
                    | Command::Queue { .. }
                    | Command::Mission { .. } => unreachable!(),
                    Command::Attack { ids, target } => {
                        if !self.entities.contains_key(&target) {
                            return Err(GameError::EntityNotFound);
                        }
                        if self.entities[&target].owner == owner
                            || self.players[self.entities[&target].owner].team
                                == self.players[owner].team
                        {
                            return Err(GameError::InvalidCommand);
                        }
                        (ids, Order::Attack { target })
                    }
                    Command::Stop { ids } => (ids, Order::Idle),
                    Command::Spawn { .. } => unreachable!(),
                };
                if ids.is_empty() || ids.len() > MAX_ORDER_IDS {
                    return Err(GameError::InvalidCommand);
                }
                // Validate the entire batch before mutating any entity.
                for id in &ids {
                    match self.entities.get(id) {
                        None => return Err(GameError::EntityNotFound),
                        Some(e) if e.owner != owner => return Err(GameError::Unauthorized),
                        Some(entity)
                            if matches!(&order, Order::Capture { objective } if !self.can_take(entity, *objective)) =>
                        {
                            return Err(GameError::InvalidCommand)
                        }
                        Some(_) => {}
                    }
                }
                self.cancel_covert_jobs(&ids);
                // A loaded landing craft sent to a point ashore lands there.
                let ashore = match order {
                    Order::Move { x, z } => self.terrain.as_ref().is_some_and(|t| {
                        let (cx, cz) = t.world_cell(x, z);
                        !t.navigable_cell(cx, cz) || t.shore_distance(cx, cz) <= 3
                    }),
                    _ => false,
                };
                for id in &ids {
                    let loaded = ashore
                        && self.entities.get(id).is_some_and(|e| naval::is_naval(e) && garrison::is_carrier(e) && !self.occupants(e).is_empty());
                    if let Some(e) = self.entities.get_mut(id) {
                        e.sea.land = loaded;
                    }
                }
                // Sent somewhere on purpose: stay there, don't drift into a
                // nearby trench for a while (unless sent right onto one).
                if let Order::Move { x, z } | Order::AttackMove { x, z } = order {
                    let onto = self.trenches.iter().flat_map(|t| t.slots.iter()).any(|s| {
                        (i64::from(s.0 - x)).pow(2) + (i64::from(s.1 - z)).pow(2) < 6000_i64.pow(2)
                    });
                    let until = if onto { 0 } else { self.tick + 45 * u64::from(TICKS_PER_SECOND) };
                    for id in &ids {
                        if let Some(e) = self.entities.get_mut(id).filter(|e| e.owner == owner) {
                            e.dig.out_until = until;
                        }
                    }
                }
                // Group moves spread over a formation instead of one point.
                let slots = match &order {
                    Order::Move { x, z } | Order::AttackMove { x, z } | Order::Guard { x, z, .. } if ids.len() > 1 => {
                        let free: Vec<EntityId> = ids.iter().copied().filter(|id| self.entities.get(id).is_some_and(|e| e.inside.is_none())).collect();
                        self.formation(&free, *x, *z)
                    }
                    _ => BTreeMap::new(),
                };
                let smart = self.smart(owner);
                let own: BTreeMap<EntityId, EntityId> = match order {
                    Order::Attack { target } => self.own_targets(owner, &ids, target).into_iter().collect(),
                    _ => BTreeMap::new(),
                };
                let foe = match order {
                    Order::Attack { target } => self.entities.get(&target).map(|t| (t.x, t.z)),
                    _ => None,
                };
                for id in ids {
                    // Units inside a carrier take orders only through it.
                    if let Some(entity) = self
                        .entities
                        .get_mut(&id)
                        .filter(|e| e.inside.is_none())
                    {
                        let was = entity.order.clone();
                        entity.order = match (&order, slots.get(&id)) {
                            (Order::Move { .. }, Some(&(x, z))) => Order::Move { x, z },
                            (Order::AttackMove { .. }, Some(&(x, z))) => Order::AttackMove { x, z },
                            (Order::Guard { radius, .. }, Some(&(x, z))) => Order::Guard { x, z, radius: *radius },
                            (Order::Attack { target }, _) => Order::Attack { target: *own.get(&id).unwrap_or(target) },
                            _ => order.clone(),
                        };
                        // The same order again (bots repeat theirs) keeps the stuck count.
                        let same = match (&was, &entity.order) {
                            (Order::Move { x: a, z: b }, Order::Move { x, z })
                            | (Order::AttackMove { x: a, z: b }, Order::AttackMove { x, z }) => {
                                i64::from(x - a).pow(2) + i64::from(z - b).pow(2) < 3000i64.pow(2)
                            }
                            _ => false,
                        };
                        if !same {
                            entity.stuck = 0;
                            entity.stuck_tries = 0;
                        }
                        entity.sweep = None;
                        entity.tac.hold_face = (0, 0);
                        entity.tac.queue.clear();
                        // Robots of a robotic force drop their standing order
                        // for a direct one; others go back to it.
                        if order == Order::Idle || smart {
                            entity.mission = None;
                        }
                        if autonomy::is_hive_truck(entity) {
                            entity.rezone_hive(foe);
                        }
                        if let Some(f) = self.fleets.get_mut(&owner) {
                            f.posts.remove(&id);
                        }
                        entity.resume = None;
                        entity.leash = None;
                        entity.path.clear();
                        entity.path_index = 0;
                        entity.path_target = None;
                        entity.path_retry = 0;
                    }
                }
                Ok(())
            }
        }
    }

    fn spawn_catalog_unit(
        &mut self,
        owner: usize,
        unit_id: &str,
        x: i32,
        z: i32,
    ) -> Result<(), GameError> {
        // Debug only: also places finished buildings, for tests and tools.
        let (spec, kind) = match UnitSpec::from_catalog(unit_id) {
            Some(spec) => (spec, EntityKind::Unit),
            None => (
                UnitSpec::from_building_catalog(unit_id).ok_or(GameError::InvalidUnit)?,
                EntityKind::Building,
            ),
        };
        if !self.in_bounds(x, z) {
            return Err(GameError::InvalidCommand);
        }
        self.next_id.checked_add(1).ok_or(GameError::IdExhausted)?;
        if self.players[owner].credits < spec.cost {
            return Err(GameError::InsufficientCredits);
        }
        self.players[owner].credits -= spec.cost;
        self.insert_entity(
            owner,
            kind,
            x,
            z,
            spec,
            Some(unit_id.to_owned()),
            None,
        )?;
        Ok(())
    }

    fn construct(
        &mut self,
        owner: usize,
        builders: &[EntityId],
        building_id: &str,
        x: i32,
        z: i32,
        rot: u8,
    ) -> Result<(), GameError> {
        if building_id == materials::MINE {
            return self.send_to_plot(owner, builders, x, z, false);
        }
        self.construct_here(owner, builders, building_id, x, z, rot)
    }

    pub(crate) fn construct_here(&mut self, owner: usize, builders: &[EntityId], building_id: &str, x: i32, z: i32, rot: u8) -> Result<(), GameError> {
        let (target, eligible) = self.place_site(owner, builders, building_id, x, z, rot)?;
        let (x, z) = (self.entities[&target].x, self.entities[&target].z);
        let builder = eligible
            .into_iter()
            .min_by_key(|id| {
                let e = &self.entities[id];
                let dx = i64::from(e.x) - i64::from(x);
                let dz = i64::from(e.z) - i64::from(z);
                dx * dx + dz * dz
            })
            .expect("eligible builder checked above");
        let builder = self
            .entities
            .get_mut(&builder)
            .expect("builder still exists");
        builder.order = Order::Build { target };
        builder.tac.queue.clear();
        builder.path.clear();
        builder.path_index = 0;
        builder.path_target = None;
        builder.path_retry = 0;
        Ok(())
    }

    /// Shift-place: put the site down now (paid like any other) and queue
    /// it behind the current job of the selected builder with the shortest
    /// queue. An idle builder starts on it at once.
    fn queue_build(
        &mut self,
        owner: usize,
        builders: &[EntityId],
        building_id: &str,
        x: i32,
        z: i32,
        rot: u8,
    ) -> Result<(), GameError> {
        if building_id == materials::MINE {
            return self.send_to_plot(owner, builders, x, z, true);
        }
        let open: Vec<EntityId> = builders
            .iter()
            .copied()
            .filter(|id| {
                self.entities
                    .get(id)
                    .is_some_and(|e| e.owner == owner && e.tac.queue.len() < BUILD_QUEUE)
            })
            .collect();
        if open.is_empty() {
            return Err(GameError::InvalidCommand);
        }
        let (target, eligible) = self.place_site(owner, &open, building_id, x, z, rot)?;
        let (x, z) = (self.entities[&target].x, self.entities[&target].z);
        let busy = |e: &Entity| matches!(e.order, Order::Build { .. });
        let builder = eligible
            .into_iter()
            .min_by_key(|id| {
                let e = &self.entities[id];
                let load = e.tac.queue.len() + usize::from(busy(e));
                let dx = i64::from(e.x) - i64::from(x);
                let dz = i64::from(e.z) - i64::from(z);
                (load, dx * dx + dz * dz, *id)
            })
            .expect("eligible builder checked above");
        let b = self.entities.get_mut(&builder).expect("builder still exists");
        if busy(b) {
            b.tac.queue.push(target);
        } else {
            b.order = Order::Build { target };
            b.path.clear();
            b.path_index = 0;
            b.path_target = None;
            b.path_retry = 0;
        }
        Ok(())
    }

    /// Validate, pay for and lay down a construction site. Returns the site
    /// and the builders that may work on it.
    fn place_site(
        &mut self,
        owner: usize,
        builders: &[EntityId],
        building_id: &str,
        x: i32,
        z: i32,
        rot: u8,
    ) -> Result<(EntityId, Vec<EntityId>), GameError> {
        let catalog = crate::data::GameCatalog::embedded();
        let def = catalog
            .building(building_id)
            .ok_or(GameError::InvalidBuilding)?;
        let faction = self.players[owner].faction.key();
        // Every nation puts the same mine on a crash site's plot.
        let plot = json_truthy(&def["plot"]);
        if def["f"].as_str() != Some(faction) && !plot || !self.found_here(def) {
            return Err(GameError::InvalidBuilding);
        }
        let role = def["role"].as_str().ok_or(GameError::InvalidBuilding)?;
        let faction_def = self.force(owner);
        // The role's own building for this force (a general may swap some).
        let buildable = faction_def["builds"]
            .as_array()
            .is_some_and(|items| items.iter().any(|v| v.as_str() == Some(role)))
            && faction_def["bld"][role].as_str().is_none_or(|id| id == building_id)
            && def["gen"].as_str().is_none_or(|g| g == self.players[owner].general)
            && !json_truthy(&def["up"]);
        // Engineers' field works (F[f].eng in data.js).
        let field_work = json_truthy(&def["field"])
            && faction_def["eng"]
                .as_array()
                .is_some_and(|items| items.iter().any(|v| v.as_str() == Some(role)));
        let buildable = buildable && !field_work;
        if let Some(max) = def["max"].as_u64() {
            if self.owned_count(owner, building_id) >= max {
                return Err(GameError::InvalidBuilding);
            }
        }
        if !(buildable || field_work || plot || role == "hq") {
            return Err(GameError::InvalidBuilding);
        }
        if let Some(up) = def.get("needUp") {
            if !up.as_str().is_some_and(|u| self.players[owner].upgrades.contains(u)) {
                return Err(GameError::InvalidBuilding);
            }
        }
        if json_truthy(&def["uniq"])
            && self.entities.values().any(|e| {
                e.owner == owner
                    && e.catalog_id
                        .as_deref()
                        .and_then(|id| catalog.building(id))
                        .and_then(|b| b["role"].as_str())
                        == Some(role)
            })
        {
            return Err(GameError::InvalidBuilding);
        }
        if !self.requirements_met(owner, def.get("req")) {
            return Err(GameError::InvalidBuilding);
        }
        if let Some(excluded) = def["excl"].as_str() {
            if self.has_completed_role(owner, excluded) {
                return Err(GameError::InvalidBuilding);
            }
        }
        let eligible: Vec<EntityId> = builders
            .iter()
            .copied()
            .filter(|id| {
                self.entities.get(id).is_some_and(|e| {
                    let u = e.catalog_id.as_deref().and_then(|unit| catalog.unit(unit));
                    e.owner == owner
                        && e.kind == EntityKind::Unit
                        && if field_work {
                            u.is_some_and(|u| json_truthy(&u["eng"]))
                        } else {
                            u.and_then(|u| u["role"].as_str()) == Some("builder")
                        }
                })
            })
            .collect();
        if eligible.is_empty() {
            return Err(GameError::InvalidCommand);
        }
        if !self.in_bounds(x, z) {
            return Err(GameError::InvalidCommand);
        }
        let place = if plot { self.plot_at(x, z).map(|o| o.id as usize) } else { None };
        let (x, z) = place.map_or((snap_map_coord(x), snap_map_coord(z)), |i| (self.objectives[i].x, self.objectives[i].z));
        if rot >= footprint::FACINGS {
            return Err(GameError::InvalidCommand);
        }
        let flat = self.placement_facing(def, x, z, rot);
        let Some(facing) = flat.or_else(|| Some(self.placement_rough(def, x, z, rot)?.0)) else {
            return Err(GameError::InvalidCommand);
        };
        // Like canPlace(def, x, z, team) in sim.js: only on explored ground.
        if !plot && !self.explored(self.players[owner].team, x, z) {
            return Err(GameError::InvalidCommand);
        }
        if self.hq_too_near(owner, def, x, z) {
            return Err(GameError::InvalidCommand);
        }
        // Ashfall rubble: half price, twice as fast.
        let rubble = self.rubble_at(owner, building_id, x, z);
        let half = if rubble.is_some() { 2.0 } else { 1.0 };
        def["cost"].as_f64().ok_or(GameError::InvalidBuilding)?;
        def["time"].as_f64().ok_or(GameError::InvalidBuilding)?;
        let cost = (f64::from(self.cost_for(owner, def)) / half).round() as i32;
        let ticks_required = (self.time_for(owner, def) * f64::from(TICKS_PER_SECOND) / half)
            .round()
            .max(1.0) as u32;
        if self.players[owner].credits < cost {
            return Err(GameError::InsufficientCredits);
        }
        let mut spec =
            UnitSpec::from_building_catalog(building_id).ok_or(GameError::InvalidBuilding)?;
        {
            let p = &self.players[owner];
            let k = powers::general_mod(&p.general, "hp", def, None)
                * powers::faction_mod(p.faction, "hp", def, None);
            spec.hp = (f64::from(spec.hp) * k).round() as i32;
        }
        let target = self.next_id;
        let next = target.checked_add(1).ok_or(GameError::IdExhausted)?;
        self.players[owner].credits -= cost;
        if let Some(i) = rubble {
            self.rubble.remove(i);
        }
        self.next_id = next;
        self.entities.insert(
            target,
            Entity {
                id: target,
                owner,
                kind: EntityKind::Building,
                x,
                z,
                hp: (spec.hp / 10).max(1),
                spec,
                catalog_id: Some(building_id.to_owned()),
                def_at: Default::default(),
                construction: Some(Construction {
                    ticks_done: 0,
                    ticks_required,
                    cost_paid: cost,
                    rough: flat.is_none(),
                }),
                production: Vec::new(),
                path: Vec::new(),
                path_index: 0,
                path_target: None,
                path_retry: 0,
                cargo: 0,
                cargo_capacity: 0,
                order: Order::Idle,
                cooldown: 0,
                emp_ticks: 0,
                burn_ticks: 0,
                burn_damage: 0,
                movement_remainder: 0,
                resume: None,
                leash: None,
                still_since: self.tick,
                fired_at: None,
                era_ready: 0,
                detected: Vec::new(),
                inside: None,
                fire_from: 0,
                research: None,
                jam_until: 0,
                slow_until: 0,
                stuck_from: (0, 0),
                dodge_at: 0,
                parked: false,
                home: None,
                ammo: 0,
                max_ammo: 0,
                rearm: 0,
                loiter: 0,
                egress: None,
                orbit: None,
                pending_move: None,
                vet: 0,
                xp: 0,
                kills: 0,
                rally: None,
                kit: None,
                aps_ready: 0,
                hit_at: 0,
                wired: false,
                grade_milli: 0,
                bagged: false,
                sweep: None,
                sweep_work: 0,
                mission: None,
                stall: false,
                fixing: false,
                hive_t: 0,
                sortie_at: 0,
                drop_timer: 0,
                cargo_run: None,
                revive_at: 0,
                dark: false,
                civ_sight: 0,
                pd_ready: 0,
                pd_mag: 0,
                hpm_ready: 0,
                cb_until: 0,
                stuck: 0,
                stuck_tries: 0,
                rest: None,
                dig: Default::default(),
                wing: (0, 0),
                tac: Tactics::default(),
                sea: naval::Sea::default(),
                perks: Perks::default(),
                facing,
            },
        );
        if flat.is_some() {
            self.grade_pad(target);
        }
        if let Some(i) = place {
            self.objectives[i].gun = Some(target);
        }
        Ok((target, eligible))
    }

    fn assign_work(
        &mut self,
        owner: usize,
        builders: &[EntityId],
        building: EntityId,
    ) -> Result<(), GameError> {
        let target = self
            .entities
            .get(&building)
            .ok_or(GameError::EntityNotFound)?;
        // A finished building can be worked on too when it is damaged:
        // builders repair it.
        if target.owner != owner
            || target.kind != EntityKind::Building
            || (target.construction.is_none() && target.hp >= target.spec.hp)
        {
            return Err(GameError::InvalidCommand);
        }
        let catalog = crate::data::GameCatalog::embedded();
        let eligible: Vec<EntityId> = builders
            .iter()
            .copied()
            .filter(|id| {
                self.entities.get(id).is_some_and(|e| {
                    e.owner == owner
                        && e.catalog_id
                            .as_deref()
                            .and_then(|unit| catalog.unit(unit))
                            .and_then(|u| u["role"].as_str())
                            == Some("builder")
                })
            })
            .collect();
        if eligible.is_empty() {
            return Err(GameError::InvalidCommand);
        }
        for id in eligible {
            let builder = self.entities.get_mut(&id).expect("builder validated");
            builder.order = Order::Build { target: building };
            builder.tac.queue.clear();
            builder.path.clear();
            builder.path_index = 0;
            builder.path_target = None;
            builder.path_retry = 0;
        }
        Ok(())
    }

    fn train(&mut self, owner: usize, building: EntityId, unit_id: &str) -> Result<(), GameError> {
        let catalog = crate::data::GameCatalog::embedded();
        let producer = self
            .entities
            .get(&building)
            .ok_or(GameError::EntityNotFound)?;
        if producer.owner != owner
            || producer.kind != EntityKind::Building
            || producer.construction.is_some()
        {
            return Err(GameError::InvalidCommand);
        }
        let building_def = catalog
            .building(
                producer
                    .catalog_id
                    .as_deref()
                    .ok_or(GameError::InvalidBuilding)?,
            )
            .ok_or(GameError::InvalidBuilding)?;
        let role = building_def["role"]
            .as_str()
            .ok_or(GameError::InvalidBuilding)?;
        let trainable = self.force(owner)["trains"]
            .get(role)
            .and_then(serde_json::Value::as_array)
            .is_some_and(|items| items.iter().any(|v| v.as_str() == Some(unit_id)));
        let unit_def = catalog.unit(unit_id).ok_or(GameError::InvalidUnit)?;
        if !trainable || !self.may_field(owner, unit_def) || !self.requirements_met(owner, unit_def.get("req")) {
            return Err(GameError::InvalidUnit);
        }
        if producer.production.len() >= 9 {
            return Err(GameError::InvalidCommand);
        }
        if let Some(bw) = unit_def["bw"].as_f64() {
            let (cap, used) = self.bandwidth(owner);
            // A robotic force may outgrow its network: the extra units only
            // defend (see `fleet.rs`).
            if used + bw as i32 > cap {
                if self.choice(owner) != Some("auto") {
                    self.events.push(GameEvent::NoBandwidth { owner });
                }
                if !self.smart(owner) {
                    return Err(GameError::InvalidCommand);
                }
            }
        }
        if json_truthy(&unit_def["jet"])
            && self.free_pad(owner, Some(building)).is_none_or(|(b, _)| b != building)
        {
            return Err(GameError::InvalidCommand);
        }
        unit_def["cost"].as_f64().ok_or(GameError::InvalidUnit)?;
        unit_def["time"].as_f64().ok_or(GameError::InvalidUnit)?;
        let cost = self.cost_for(owner, unit_def);
        let time = self.time_for(owner, unit_def);
        let spec = UnitSpec::from_catalog(unit_id).ok_or(GameError::InvalidUnit)?;
        if self.players[owner].credits < cost {
            return Err(GameError::InsufficientCredits);
        }
        self.pay_material(owner, unit_def)?;
        self.players[owner].credits -= cost;
        self.entities
            .get_mut(&building)
            .expect("producer validated")
            .production
            .push(ProductionItem {
                unit_id: unit_id.to_owned(),
                spec,
                ticks_remaining: (time * f64::from(TICKS_PER_SECOND)).round().max(1.0) as u32,
                ticks_total: (time * f64::from(TICKS_PER_SECOND)).round().max(1.0) as u32,
                cost_paid: cost,
            });
        Ok(())
    }

    fn cancel_production(
        &mut self,
        owner: usize,
        building: EntityId,
        index: usize,
    ) -> Result<(), GameError> {
        let producer = self
            .entities
            .get_mut(&building)
            .ok_or(GameError::EntityNotFound)?;
        if producer.owner != owner || producer.kind != EntityKind::Building {
            return Err(GameError::Unauthorized);
        }
        if index >= producer.production.len() {
            return Err(GameError::InvalidCommand);
        }
        let item = producer.production.remove(index);
        self.players[owner].credits = self.players[owner].credits.saturating_add(item.cost_paid);
        self.return_material(owner, &[item]);
        Ok(())
    }

    /// Port of the once-a-second defeat check at the end of `G.step` in
    /// `src/sim.js`. A commander is out when nothing is left that can rebuild
    /// or fight on: no builder, no headquarters and no production building.
    /// Their remaining units and buildings are destroyed and their derricks go
    /// neutral. The match ends when at most one team has a player left.
    fn check_victory(&mut self) {
        let catalog = crate::data::GameCatalog::embedded();
        let mut out = Vec::new();
        for owner in 0..self.players.len() {
            if self.players[owner].defeated {
                continue;
            }
            let trains = self.force(owner).get("trains");
            let (mut hq, mut builder, mut produce) = (false, false, false);
            let mut marks = Vec::new();
            for e in self.entities.values().filter(|e| e.owner == owner) {
                let Some(id) = e.catalog_id.as_deref() else {
                    continue;
                };
                if e.kind == EntityKind::Unit {
                    if catalog.unit(id).and_then(|d| d["role"].as_str()) == Some("builder") {
                        builder = true;
                        marks.push((e.x, e.z, 8000));
                    }
                } else if !civ::is_civ(e) {
                    if let Some(role) = catalog.building(id).and_then(|d| d["role"].as_str()) {
                        hq |= role == "hq";
                        produce |= trains.is_some_and(|t| t.get(role).is_some());
                    }
                    marks.push((e.x, e.z, powers::radius_of(e) + 8000));
                }
            }
            let rebuild = hq || builder;
            // Lost the means to carry on: what is left shows up for everyone.
            let exposed = !hq && (builder || produce) && !(builder && produce);
            if exposed {
                let team = self.players[owner].team;
                let foes: std::collections::BTreeSet<u8> =
                    self.players.iter().map(|p| p.team).filter(|t| *t != team).collect();
                for t in foes {
                    for &(x, z, r) in &marks {
                        self.reveals.push(powers::Reveal { team: t, x, z, r, until: self.tick + 48 });
                    }
                }
            }
            if exposed && !self.players[owner].exposed {
                self.events.push(GameEvent::Exposed { owner });
            }
            self.players[owner].exposed = exposed;
            if !rebuild && !produce {
                out.push(owner);
            }
        }
        for owner in out {
            self.players[owner].defeated = true;
            self.players[owner].out_at = Some(self.tick);
            self.players[owner].exposed = false;
            if self.players[owner].faction.surrenders() {
                self.events.push(GameEvent::Surrendered { owner });
            }
            self.events.push(GameEvent::Defeated { owner });
            let doomed: Vec<EntityId> = self
                .entities
                .values()
                .filter(|e| e.owner == owner && !civ::is_civ(e))
                .map(|e| e.id)
                .collect();
            for id in doomed {
                if let Some(entity) = self.entities.remove(&id) {
                    self.events.push(GameEvent::EntityDestroyed {
                        id,
                        owner,
                        building: entity.kind == EntityKind::Building,
                        catalog_id: entity.catalog_id.clone(),
                        by: None,
                        at: (entity.x, entity.z),
                    });
                }
            }
            for objective in &mut self.objectives {
                if objective.owner == Some(owner) {
                    objective.change_hands(None);
                }
            }
        }
        let teams: std::collections::BTreeSet<u8> = self
            .players
            .iter()
            .filter(|p| !p.defeated)
            .map(|p| p.team)
            .collect();
        if teams.len() <= 1 {
            self.over = true;
            self.win_team = teams.into_iter().next();
            self.events.push(GameEvent::MatchOver {
                team: self.win_team,
            });
        }
    }

    /// Idle, attack-moving and guarding units pick up enemies on their own,
    /// a simplified port of `acquire` and the `amove`/idle/guard cases of
    /// `updCombat` in `src/sim.js`. Each unit looks every 9 ticks, staggered
    /// by id. Fog of war is not ported yet, so every enemy counts as seen.
    fn acquire_targets(
        &self,
        snapshot: &Entities,
        spot: &tactics::Spot,
        blocked: &BuildingGrid,
    ) -> Vec<(EntityId, EntityId, Order, Option<(i32, i32, i32)>)> {
        let catalog = crate::data::GameCatalog::embedded();
        let spoken = self.spoken_for(snapshot);
        let spared = self.last_builders();
        let mut found = Vec::new();
        // What each team could shoot at, looked up once for all its units.
        let mut marks: BTreeMap<u8, Vec<&Entity>> = BTreeMap::new();
        let fog = self.fog && self.vision.size != 0;
        // Who is out there, and in which cell of the fog.
        let mut out: Vec<(&Entity, u8, usize)> = Vec::new();
        for e in snapshot.values() {
            if e.kind != EntityKind::Unit
                || e.spec.damage <= 0
                || e.emp_ticks > 0
                || (self.tick + u64::from(e.id)) % 9 != 0
                || e.parked
                || e.sweep.is_some()
                || e.tac.covert.disguised
                || (matches!(e.order, Order::Idle) && (aircraft::is_jet(e) || self.lies_low(e) || limp::away(e)))
                || self.holds_fire(e)
                // The strike plan picks these drones' targets.
                || (aircraft::is_fixed_wing(e) && e.mission.as_ref().is_some_and(|m| m.doc == "fleet"))
            {
                continue;
            }
            let mut range = f64::from(e.spec.range_milli.max(if e.spec.secondary_damage > 0 {
                e.spec.secondary_range_milli
            } else {
                0
            }));
            if let Some(c) = e.inside {
                if let Some(target) = self.called(e, snapshot) {
                    if !matches!(e.order, Order::Attack { target: t } if t == target) {
                        found.push((e.id, target, Order::Idle, None));
                    }
                    continue;
                }
                let firing = e.fire_from > 0
                    && matches!(e.order, Order::Idle)
                    && snapshot.get(&c).is_some_and(|c| c.inside.is_none());
                if !firing {
                    continue;
                }
                range = range * f64::from(e.fire_from) / 1000.0;
            }
            let sight = e
                .catalog_id
                .as_deref()
                .and_then(|id| catalog.unit(id))
                .and_then(|d| d["sight"].as_f64())
                .map_or(range, |s| s * 1000.0);
            let arty = e.spec.min_range_milli > 0;
            // (search centre, search radius, leash, order to resume)
            let (cx, cz, reach, leash, resume) = match e.order {
                Order::Idle if e.inside.is_some() => (e.x, e.z, range, None, Order::Idle),
                // Manning a trench: fire from it, don't leave it to chase.
                Order::Idle if e.dig.trench.is_some() || e.tac.lock => (e.x, e.z, range, None, Order::Idle),
                Order::AttackMove { x, z } => (
                    e.x,
                    e.z,
                    range.max(sight.min(range + 8000.0)),
                    None,
                    Order::AttackMove { x, z },
                ),
                Order::Idle => {
                    let limit = (range + 14_000.0) as i32;
                    // In ambush it lets them come: driving up would give it away.
                    let waits = arty || abilities::unit_def(e).is_some_and(|d| tactics::has(d.look("ambush")));
                    (
                        e.x,
                        e.z,
                        if waits { range } else { range.max(sight * 0.9) },
                        Some((e.x, e.z, limit)),
                        Order::Move { x: e.x, z: e.z },
                    )
                }
                Order::Guard { x, z, radius } => (
                    x,
                    z,
                    f64::from(radius),
                    Some((x, z, radius)),
                    Order::Guard { x, z, radius },
                ),
                // Big guns stop to fire, all but those built to shoot rolling.
                Order::Move { x, z } if e.inside.is_none() && !airborne(e) && turreted(e) && (!arty || abilities::unit_def(e).is_some_and(|d| tactics::has(d.look("rolls")))) => {
                    (e.x, e.z, f64::from(e.spec.range_milli), None, Order::Move { x, z })
                }
                _ => continue,
            };
            let team = self.players[e.owner].team;
            let bot = self.bots.contains_key(&e.owner);
            let cabin = e.inside.filter(|_| e.tac.door > 0).and_then(|c| snapshot.get(&c));
            let mut best: Option<(f64, EntityId)> = None;
            // Left standing it drives up to vehicles and soldiers just out of
            // its reach, and farther to whoever shoots at a neighbour.
            let eager = matches!(e.order, Order::Idle) && leash.is_some() && !arty && !airborne(e) && !abilities::unit_def(e).is_some_and(|d| tactics::has(d.look("ambush")));
            let helps = |t: &Entity| {
                let at = match t.order {
                    Order::Attack { target } => snapshot.get(&target),
                    _ => None,
                };
                at.is_some_and(|v| self.players.get(v.owner).is_some_and(|p| p.team == team) && distance_sq(v.x, v.z, e.x, e.z) < NEIGHBOUR.pow(2))
            };
            let more = |t: &Entity, d: f64| {
                eager
                    && !airborne(t)
                    && ((t.kind == EntityKind::Unit && d < range + EAGER) || (d < range + HELP && helps(t)))
            };
            let marks = marks.entry(team).or_insert_with(|| {
                if out.is_empty() {
                    let there = snapshot.values().filter(|t| t.hp > 0 && t.inside.is_none());
                    out.extend(there.map(|t| (t, self.players[t.owner].team, if fog { self.vision.cell(t.x, t.z) } else { 0 })));
                }
                let lit = self.vision.teams.get(&team);
                let open = |&&(t, theirs, cell): &&(&Entity, u8, usize)| {
                    theirs != team
                        && (!fog || lit.is_some_and(|v| v.shows(cell, t)))
                        && !self.climbing(team, t.id)
                        && !self.hidden(team, t)
                        && !self.blacked_out(team, t)
                        // Wire and sandbags are cleared by engineers, not shot at.
                        && !(t.kind == EntityKind::Building && abilities::unit_def(t).is_some_and(|d| json_truthy(d.look("obst"))))
                };
                out.iter().filter(open).map(|o| o.0).collect()
            });
            for &t in marks.iter() {
                let from_centre = (distance_sq(cx, cz, t.x, t.z) as f64).sqrt();
                // Farther than any link or mountain could make it reach.
                if from_centre > reach * tactics::MOST_LINK
                    && distance_sq(e.x, e.z, t.x, t.z) as f64 > (range * tactics::MOST_LINK * elevation::MOST_REACH).powi(2)
                {
                    continue;
                }
                if (bot && self.tick < self.players[t.owner].trucks_safe && threat::truck(t)) || (bot && spared.contains(&t.id)) {
                    continue;
                }
                let hittable = e.spec.can_hit(t);
                if !hittable || !naval::may_hit(e, t) || cabin.is_some_and(|c| !garrison::door_bears(e, c, t)) {
                    continue;
                }
                let terrain = self.terrain.as_ref();
                let link = spot.link_range(e, t) as f64 / 1000.0;
                // From a mountain a unit reaches further than it looks for targets.
                if (from_centre > reach * link
                    && !elevation::commands(terrain, e, t, range * link)
                    && !more(t, from_centre))
                    || self.disguised(team, e.x, e.z, t)
                {
                    continue;
                }
                let dd = (distance_sq(e.x, e.z, t.x, t.z) as f64).sqrt();
                if dd < f64::from(e.spec.min_range_milli) && !(e.spec.guards_close() && e.spec.second_hits(t)) {
                    continue;
                }
                // High ground: a garrison can only take shots it has, in
                // its (height-stretched) range and over the crest; units
                // that can move prefer targets they can already hit.
                let clear = elevation::clear_shot(terrain, e, t);
                if (e.inside.is_some() || lock::fixed(e))
                    && (!clear || dd > elevation::range_vs(terrain, e, t, if spot.called(t.id, team) { range * link } else { range }))
                {
                    continue;
                }
                if let Some((ax, az, limit)) = leash {
                    if (distance_sq(ax, az, t.x, t.z) as f64).sqrt() > f64::from(limit) && !more(t, from_centre) {
                        continue;
                    }
                }
                let mult =
                    f64::from(damage_multiplier_milli(e.spec.damage_kind, t.spec.class)) / 1000.0;
                let mut score = (dd / 1000.0 + 6.0) / (0.2 + mult.min(1.2));
                if spot.called(t.id, team) {
                    score *= 0.4;
                }
                // Threats first: whatever can hurt us, and above all whatever
                // is already shooting at us (`thr` in sim.js acquire).
                let threat = t.spec.damage > 0
                    && t.spec.can_hit(e);
                if abilities::unit_def(t).is_some_and(|d| json_truthy(d.look("bait"))) || edges::fires::is_dummy(t) {
                    score *= 0.5;
                } else if t.kind == EntityKind::Building {
                    score *= if t.spec.damage <= 0 { 2.2 } else if threat { 1.0 } else { 1.5 };
                } else if t.spec.damage <= 0 {
                    score *= 1.4;
                } else if threat {
                    score *= 0.7;
                }
                if matches!(t.order, Order::Attack { target } if target == e.id) {
                    score *= 0.75;
                }
                // Door gunners help with what the helicopter was sent at.
                if cabin.is_some_and(|c| matches!(c.order, Order::Attack { target } if target == t.id)) {
                    score *= 0.3;
                }
                if t.hp * 100 < t.spec.hp * 35 {
                    score *= 0.85;
                }
                if !clear {
                    score *= 1.6;
                }
                // Networked robots spread their fire instead of overkilling.
                if !spoken.is_empty() && spoken.get(&(e.owner, t.id)).is_some_and(|d| *d >= i64::from(t.hp)) {
                    score *= 2.0;
                }
                // Over a cliff only what it can hit from here or from the edge.
                if best.is_none_or(|(s, _)| score < s)
                    && (!elevation::across_cliff(terrain, e, t, range * link)
                        || (!matches!(e.order, Order::Move { .. })
                            && e.dig.trench.is_none()
                            && !lock::fixed(e)
                            && over_the_edge(terrain, blocked, e, t, range * link, elevation::STEP_UP).is_some_and(|v| v.1)))
                {
                    best = Some((score, t.id));
                }
            }
            if let Some((_, target)) = best {
                let leash = leash.map(|(x, z, limit)| (x, z, if eager { limit.max((range + HELP) as i32 + 6000) } else { limit }));
                found.push((e.id, target, resume, leash));
            }
        }
        found
    }

    /// A unit under fire turns on its attacker if it can hit it and see it,
    /// chasing up to 40 m past its range from where it stood, or switches to
    /// it from a target that cannot hurt it. One that cannot shoot back steps
    /// out of the line of fire. Builders, haulers and other support units,
    /// autonomous drones and jets keep to their orders (`react` in sim.js).
    fn react_to_fire(&mut self, hits: &[(EntityId, EntityId)]) {
        let tick = self.tick;
        for &(id, by) in hits {
            let (Some(t), Some(src)) = (self.entities.get(&id), self.entities.get(&by)) else { continue };
            let team = self.players[t.owner].team;
            if t.kind != EntityKind::Unit
                || t.hp <= 0
                || src.hp <= 0
                || t.inside.is_some()
                || t.owner == src.owner
                || self.players[src.owner].team == team
                || aircraft::is_fixed_wing(t)
                || limp::away(t)
                || self.holds_fire(t)
                || lock::fixed(t)
                || abilities::unit_def(t).is_some_and(|d| {
                    d["role"].as_str().is_some_and(|r| !r.is_empty()) || json_truthy(&d["auton"])
                })
            {
                continue;
            }
            let can_hit = t.spec.damage > 0
                && t.emp_ticks == 0
                && t.spec.can_hit(src)
                && naval::may_hit(t, src)
                && (!elevation::across_cliff(self.terrain.as_ref(), t, src, f64::from(t.spec.range_milli))
                    || self.terrain.as_ref().is_some_and(|m| {
                        let inf = t.spec.class == UnitClass::Infantry;
                        elevation::vantage(Some(m), t, src, f64::from(t.spec.range_milli), elevation::STEP_UP, |cx, cz| m.walkable_cell(cx, cz, inf)).is_some()
                    }));
            let seen = self.sees(team, src);
            let (sx, sz, range) = (src.x, src.z, t.spec.range_milli);
            let order = t.order.clone();
            let cur_harmless = match t.order {
                // Only targets it picked itself; an attack you ordered stands.
                Order::Attack { target } if target != by && t.resume.is_some() => {
                    self.entities.get(&target).is_none_or(|c| c.hp <= 0 || c.spec.damage <= 0)
                }
                _ => false,
            };
            let Some(t) = self.entities.get_mut(&id) else { continue };
            if can_hit && seen {
                match order {
                    Order::Idle => {
                        t.order = Order::Attack { target: by };
                        t.resume = Some(Order::Move { x: t.x, z: t.z });
                        t.leash = Some((t.x, t.z, range + 40_000));
                    }
                    Order::Guard { x, z, radius } => {
                        t.order = Order::Attack { target: by };
                        t.resume = Some(Order::Guard { x, z, radius });
                        t.leash = Some((x, z, radius));
                    }
                    Order::AttackMove { x, z } => {
                        t.order = Order::Attack { target: by };
                        t.resume = Some(Order::AttackMove { x, z });
                        t.leash = None;
                    }
                    Order::Attack { .. } if cur_harmless => {
                        t.order = Order::Attack { target: by };
                        if let Some((ax, az, limit)) = t.leash {
                            t.leash = Some((ax, az, limit.max(range + 40_000)));
                        }
                    }
                    _ => continue,
                }
                t.path.clear();
                t.path_target = None;
            } else if matches!(order, Order::Idle) && !airborne(t) && tick >= t.dodge_at {
                // Out of the line of fire: 13 m away from the shooter, a
                // little to one side, at most every 6 s.
                t.dodge_at = tick + 6 * u64::from(TICKS_PER_SECOND);
                // Away from the shooter, turned by up to 0.6 rad. Rotated
                // with exact arithmetic only (no atan2/sin/cos, whose last
                // bits differ between operating systems and would desync).
                let (dx, dz) = (f64::from(t.x - sx), f64::from(t.z - sz));
                let len = (dx * dx + dz * dz).sqrt();
                let (ux, uz) = if len > 0.0 { (dx / len, dz / len) } else { (1.0, 0.0) };
                let turn = ((id as f64 * 0.618 + tick as f64 * 0.37).fract() - 0.5) * 1.2;
                let (c, s) = small_cos_sin(turn);
                let (rx, rz) = (ux * c - uz * s, ux * s + uz * c);
                let h = self.half_extent_milli - 6000;
                let x = (f64::from(t.x) + rx * 13_000.0).clamp(f64::from(-h), f64::from(h)) as i32;
                let z = (f64::from(t.z) + rz * 13_000.0).clamp(f64::from(-h), f64::from(h)) as i32;
                let inf = t.spec.class == UnitClass::Infantry;
                let (x, z) = self.clear_spot(x, z, inf);
                if let Some(t) = self.entities.get_mut(&id) {
                    t.order = Order::Move { x, z };
                    t.path.clear();
                    t.path_target = None;
                }
            }
        }
    }

    pub fn has_completed_role(&self, owner: usize, role: &str) -> bool {
        let catalog = crate::data::GameCatalog::embedded();
        self.entities.values().any(|e| {
            e.owner == owner
                && e.kind == EntityKind::Building
                && e.construction.is_none()
                && e.catalog_id
                    .as_deref()
                    .and_then(|id| catalog.building(id))
                    .and_then(|b| b.look("role").as_str())
                    == Some(role)
        })
    }

    /// Whether `owner`'s general has this unit at all (`gen` in the catalog).
    /// Scripted missions and armies without a general have the whole roster,
    /// signature units aside.
    pub fn commands(&self, owner: usize, def: &serde_json::Value) -> bool {
        if !self.found_here(def) {
            return false;
        }
        if self.lean(owner) {
            let general = crate::data::GameCatalog::embedded().general(&self.players[owner].general);
            if general.and_then(|g| g["without"].as_array()).is_some_and(|w| w.contains(&def["id"])) {
                return false;
            }
        }
        let Some(g) = def["gen"].as_str() else { return true };
        // A general with a force of his own fields whatever it lists.
        if self.smart(owner) {
            let trains = self.force(owner)["trains"].as_object();
            return g == self.players[owner].general || trains.is_some_and(|t| t.values().any(|l| l.as_array().is_some_and(|l| l.contains(&def["id"]))));
        }
        let mine = self.players[owner].general.as_str();
        let signature = || crate::data::GameCatalog::embedded().general(g).is_some_and(|g| g["sig"] == def["id"]);
        mine == g || ((mine.is_empty() || self.no_openings) && !signature())
    }

    /// Whether `owner` may start another one: the right general, and under
    /// the limit for units an army has only so many of (`one`).
    pub fn may_field(&self, owner: usize, def: &serde_json::Value) -> bool {
        if !self.commands(owner, def) || def["id"].as_str().is_some_and(|id| self.left_alone(owner, id)) {
            return false;
        }
        let (Some(max), Some(id)) = (def["one"].as_u64(), def["id"].as_str()) else {
            return true;
        };
        let have: usize = self
            .entities
            .values()
            .filter(|e| e.owner == owner && !edges::fires::is_dummy(e))
            .map(|e| {
                usize::from(e.kind == EntityKind::Unit && e.catalog_id.as_deref() == Some(id))
                    + e.production.iter().filter(|p| p.unit_id == id).count()
            })
            .sum();
        (have as u64) < max
    }

    pub fn requirements_met(&self, owner: usize, requirement: Option<&serde_json::Value>) -> bool {
        let Some(requirement) = requirement else {
            return true;
        };
        // A solar farm is a power plant too, and a force without a barracks
        // meets that requirement with its factory.
        let no_barracks = self.force(owner)["trains"].get("barracks").is_none();
        let has = |role: &str| {
            self.has_completed_role(owner, role)
                || (role == "power" && self.has_completed_role(owner, "solar"))
                || (role == "barracks" && no_barracks && self.has_completed_role(owner, "factory"))
        };
        if let Some(role) = requirement.as_str() {
            return has(role);
        }
        requirement
            .as_array()
            .is_some_and(|roles| roles.iter().filter_map(serde_json::Value::as_str).any(has))
    }

    /// Whether a building fits at (x, z) unturned: on the map, on walkable
    /// ground, clear of other buildings and not on supply piles or oil sites.
    pub fn can_place_building(&self, def: &serde_json::Value, x: i32, z: i32) -> bool {
        self.placement_facing(def, x, z, 0).is_some()
    }

    /// The facing a building put down at (x, z) asking for facing `rot`
    /// ends up with, or `None` where it cannot stand. Naval yards turn so
    /// their pier runs out over the water: `rot`'s side when it can.
    pub fn placement_facing(&self, def: &serde_json::Value, x: i32, z: i32, rot: u8) -> Option<u8> {
        self.facing_on(def, x, z, rot, false)
    }

    /// The same for ground with trees or rock on it that the builder clears
    /// before it builds, and the ticks one dozer takes over that.
    pub fn placement_rough(&self, def: &serde_json::Value, x: i32, z: i32, rot: u8) -> Option<(u8, u32)> {
        if naval::is_yard(def) {
            return None;
        }
        let facing = self.facing_on(def, x, z, rot, true)?;
        let ticks = self.rough_ticks(&footprint::Footprint::at(def, x, z, facing))?;
        Some((facing, ticks))
    }

    fn facing_on(&self, def: &serde_json::Value, x: i32, z: i32, rot: u8, rough: bool) -> Option<u8> {
        if json_truthy(&def["plot"]) {
            return self.plot_at(x, z).filter(|o| self.plot_free(o)).map(|o| o.facing);
        }
        let rot = rot % footprint::FACINGS;
        let facing = if naval::is_yard(def) {
            naval::yard_facing(self.terrain.as_ref()?, def, x, z, rot)?
        } else {
            rot
        };
        (!self.blocks_resources(&footprint::Footprint::at(def, x, z, facing)) && self.fits_ground_facing(def, x, z, facing, rough))
            .then_some(facing)
    }

    /// [`Self::can_place_building`] without the resource check (start bases).
    fn fits_ground(&self, def: &serde_json::Value, x: i32, z: i32) -> bool {
        self.fits_ground_facing(def, x, z, 0, false)
    }

    fn fits_ground_facing(&self, def: &serde_json::Value, x: i32, z: i32, facing: u8, rough: bool) -> bool {
        let foot = footprint::Footprint::at(def, x, z, facing);
        let (ex, ez) = foot.spans();
        if x.unsigned_abs().saturating_add(ex as u32) > self.half_extent_milli as u32
            || z.unsigned_abs().saturating_add(ez as u32) > self.half_extent_milli as u32
        {
            return false;
        }
        if let Some(terrain) = &self.terrain {
            let ok = if naval::is_yard(def) {
                naval::yard_ground_ok(terrain, &foot)
            } else {
                clearing::site_cells(terrain, &foot, |cx, cz| terrain.buildable_cell(cx, cz) || rough && terrain.clearable(cx, cz).is_some())
            };
            if !ok {
                return false;
            }
        }
        self.overlapping_building(&foot).is_none()
    }

    fn overlapping_building(&self, foot: &footprint::Footprint) -> Option<EntityId> {
        footprint::overlapped(foot, self.entities.values()).map(|e| e.id)
    }

    /// Why `owner` cannot put a building down at (x, z) facing `rot`, or
    /// `None` where it can: the same checks a build order makes, named.
    pub fn placement_blocker(&self, owner: usize, def: &serde_json::Value, x: i32, z: i32, rot: u8) -> Option<PlaceBlock> {
        if self.hq_too_near(owner, def, x, z) {
            return Some(PlaceBlock::Headquarters);
        }
        if json_truthy(&def["plot"]) {
            return match self.plot_at(x, z) {
                None => Some(PlaceBlock::NoPlot),
                Some(o) if !self.plot_free(o) => Some(PlaceBlock::PlotTaken),
                Some(_) => None,
            };
        }
        if self.placement_facing(def, x, z, rot).is_some() || self.placement_rough(def, x, z, rot).is_some() {
            return (!self.explored(self.players[owner].team, x, z)).then_some(PlaceBlock::Unexplored);
        }
        let facing = rot % footprint::FACINGS;
        let foot = footprint::Footprint::at(def, x, z, facing);
        if self.piles.iter().any(|p| p.amount > 0 && foot.contains(p.x, p.z, 4000)) {
            return Some(PlaceBlock::Supply);
        }
        if self.objectives.iter().any(|o| foot.contains(o.x, o.z, o.kind.clear())) {
            return Some(PlaceBlock::Site);
        }
        if let Some(id) = self.overlapping_building(&foot) {
            return Some(PlaceBlock::Building(id));
        }
        let (ex, ez) = foot.spans();
        if x.unsigned_abs().saturating_add(ex as u32) > self.half_extent_milli as u32
            || z.unsigned_abs().saturating_add(ez as u32) > self.half_extent_milli as u32
        {
            return Some(PlaceBlock::Edge);
        }
        Some(PlaceBlock::Ground)
    }

    /// Integer-only integration prevents platform-specific floating point drift.
    /// Coordinates and speed are in thousandths of a map unit.
    pub fn step(&mut self) {
        if self.over {
            return;
        }
        let mut damage: BTreeMap<EntityId, i32> = BTreeMap::new();
        SEARCH_LEFT.set(SEARCH_BUDGET - std::mem::take(&mut self.searched));
        ways::new_tick();
        // Last player to hit each entity this tick, for kill experience.
        let mut hit_by: BTreeMap<EntityId, (usize, EntityId)> = BTreeMap::new();
        let mut captures = Vec::new();
        let mut builders_working = Vec::new();
        let mut diggers = Vec::new();
        // Blasts from this tick on knock trees down (see the end).
        let events_from = self.events.len();
        self.take_bridge_falls(&mut damage);
        if self.map.is_some() {
            self.update_clearing();
            self.cut_ways();
            self.update_bridges();
            self.update_canal();
            self.update_waters();
            self.update_fire_at(&mut damage, &mut hit_by);
            self.update_fieldworks();
            self.update_autonomy();
            self.update_wingmen();
            self.update_leash();
            self.update_shift();
            self.update_autoload();
            self.update_limp();
            self.update_patrols();
            self.update_edges();
            self.steamroller(&mut damage, &mut hit_by);
            self.update_fleets();
            self.watch_pressure();
        }
        let mut produced = Vec::new();
        let mut haul_events = Vec::new();
        let mut laid_off = Vec::new();
        if self.tick % VISION_TICKS == 0 {
            self.update_theater();
            self.update_craft();
            self.update_detection();
            self.update_vision();
            self.lose_sight();
        }
        let shadows = self.shadows();
        let snapshot = self.entities.clone();
        let civ_spots = self.civ_spots();
        let blocked = BuildingGrid::new(self.terrain.as_ref(), &snapshot);
        let rolled = self.rolled_ground(&snapshot);
        let spot = self.spot();
        for (id, target, resume, leash) in self.acquire_targets(&snapshot, &spot, &blocked) {
            if let Some(e) = self.entities.get_mut(&id) {
                e.tac.on_move = matches!(e.order, Order::Move { .. });
                e.order = Order::Attack { target };
                e.resume = Some(resume);
                e.leash = leash;
            }
        }
        for (id, target) in self.hill_targets(&snapshot, &spot) {
            if let Some(e) = self.entities.get_mut(&id) {
                e.order = target.map_or(Order::Idle, |target| Order::Attack { target });
                e.resume = target.map(|_| Order::Idle);
            }
        }
        self.refresh_power();
        let terrain = self.terrain.as_ref();
        let power_snapshot: Vec<_> = self
            .players
            .iter()
            .map(|p| (p.low_power, p.faction))
            .collect();
        let mut emp_events = Vec::new();
        let mut digs: Vec<(EntityId, EntityId, i32, u8, f64)> = Vec::new();
        let mut shot_events: Vec<GameEvent> = Vec::new();
        let pd_sites = self.pd_sites();
        let mut pd_used: Vec<(EntityId, (i32, i32))> = Vec::new();
        let mut era_events: Vec<EntityId> = Vec::new();
        let mut aps_events: Vec<EntityId> = Vec::new();
        let guards = self.aps_guards();
        let mut flares: Vec<(EntityId, EntityId)> = Vec::new();
        let mut new_zones: Vec<FireZone> = Vec::new();
        let choices: Vec<Option<String>> = self.players.iter().map(|p| p.choice.clone()).collect();
        // Logistics strain II and III slow every production line.
        let strain_bands: Vec<u8> = self.players.iter().map(|p| p.strain.band).collect();
        let tick = self.tick;
        let handicap: Vec<(i64, i64)> = self.players.iter().map(|p| p.bot.map_or((1000, 1000), ai::handicap)).collect();
        let mut burn_events = Vec::new();
        let mut arrivals: Vec<(EntityId, EntityId)> = Vec::new();
        let held: BTreeSet<EntityId> = snapshot.values().filter_map(|e| e.inside).collect();
        let (mut jobs, mut flashed) = (Vec::new(), BTreeSet::new());
        // Switchblades to launch, sniper marks and pins, from this tick's fire.
        let mut swb_spawns: Vec<(usize, i32, i32, EntityId, String, u32)> = Vec::new();
        let mut paint_events: Vec<(EntityId, u8, u64)> = Vec::new();
        let mut pin_events: Vec<EntityId> = Vec::new();
        let teams: Vec<u8> = self.players.iter().map(|p| p.team).collect();
        let mut hqs: Vec<Vec<(i32, i32)>> = vec![Vec::new(); self.players.len()];
        for b in snapshot.values().filter(|b| hq::is_hq(b)) {
            hqs[b.owner].push((b.x, b.z));
        }
        let haul: Vec<(i64, i64)> = (0..self.players.len()).map(|p| self.haul_mults(p)).collect();
        // Where each player's haulers can unload.
        let mut drops: Vec<Vec<&Entity>> = vec![Vec::new(); self.players.len()];
        for b in snapshot.values().filter(|b| b.kind == EntityKind::Building && b.construction.is_none()) {
            let role = abilities::unit_def(b).and_then(|d| d.look("role").as_str());
            if role.is_some_and(|r| r == "hq" || r == "depot") {
                drops[b.owner].push(b);
            }
        }
        let spots = entities::Spots::new(self.half_extent_milli, snapshot.values().filter(|e| e.inside.is_none()));
        let finale_rests = self.finale_rests();
        for entity in self.entities.values_mut() {
            entity.emp_ticks = entity.emp_ticks.saturating_sub(1);
            entity.tac.scooting = entity.tac.scoot_until > tick;
            edges::armor::charge(entity, tick);
            let blocked = edges::armor::ground(entity, &rolled).unwrap_or(&blocked);
            if entity.burn_ticks > 0 {
                entity.burn_ticks -= 1;
                if entity.burn_ticks % TICKS_PER_SECOND == 0 {
                    let dmg = if entity.burn_damage < 0 {
                        (entity.spec.hp * -entity.burn_damage / 100).max(1)
                    } else {
                        entity.burn_damage
                    };
                    entity.hp = entity.hp.saturating_sub(dmg);
                }
            }
            let jammed = entity.jam_until > tick;
            let tired = entity.kind == EntityKind::Building && finale_rests;
            if entity.cooldown > 0 && !(jammed && tick % 5 == 0) && !tired {
                entity.cooldown -= 1;
            }
            if entity.cooldown > 0 && entity.tac.cmd_until > tick && tick % 7 == 0 {
                entity.cooldown -= 1;
            }
            // Last stand: 40% faster below 35% health.
            if entity.cooldown > 0
                && tick % 5 < 2
                && entity.hp * 100 < entity.spec.hp * 35
                && abilities::unit_def(entity).is_some_and(|d| json_truthy(d.look("last")))
            {
                entity.cooldown -= 1;
            }
            // Overdrive: a third faster.
            if entity.cooldown > 0 && entity.tac.rush_until > tick && tick % 3 == 0 {
                entity.cooldown -= 1;
            }
            // Overcharge: base defenses reload 20% faster.
            if entity.cooldown > 0
                && entity.kind == EntityKind::Building
                && tick % 5 == 0
                && choices.get(entity.owner).and_then(|c| c.as_deref()) == Some("oc")
            {
                entity.cooldown -= 1;
            }
            if jammed && entity.kind == EntityKind::Unit {
                // Jammed drones: kamikazes burn out, the rest cannot fire.
                let drone = abilities::unit_def(entity).is_some_and(|d| {
                    d["tags"].as_array().is_some_and(|t| t.iter().any(|v| v == "drone"))
                });
                if drone {
                    if entity.spec.damage_kind == DamageKind::Kamikaze {
                        if tick % TICKS_PER_SECOND as u64 == 0 {
                            entity.hp -= 45;
                        }
                    } else {
                        entity.cooldown = entity.cooldown.max(15);
                    }
                }
            }
            if entity.kind == EntityKind::Building
                && power_snapshot
                    .get(entity.owner)
                    .is_some_and(|(low, faction)| *low && *faction != Faction::Ashfall)
                && !abilities::unit_def(entity).is_some_and(|d| json_truthy(d.look("field")))
            {
                entity.cooldown = entity.cooldown.max(1);
            }
            // Stunned, EMP'd or hacked: guns and tracks stop mid-fight.
            if (entity.emp_ticks > 0 || leash::cut(entity)) && !airborne(entity) {
                entity.cooldown = entity.cooldown.max(1);
                if entity.kind == EntityKind::Unit {
                    entity.path.clear();
                    continue;
                }
            }
            if let Some(carrier) = entity.inside {
                // Riders and garrisons fire from where they sit, unless
                // their vehicle is itself being carried.
                let can_fire = entity.fire_from > 0
                    && snapshot
                        .get(&carrier)
                        .is_some_and(|c| c.inside.is_none());
                if !can_fire {
                    entity.order = Order::Idle;
                }
                let bears = |t: &EntityId| {
                    entity.tac.door == 0 || snapshot.get(&carrier).zip(snapshot.get(t)).is_none_or(|(c, t)| garrison::door_bears(entity, c, t))
                };
                if !matches!(&entity.order, Order::Attack { target } if bears(target)) {
                    entity.order = Order::Idle;
                    continue;
                }
            }
            // People on the ropes: it hangs still.
            if entity.tac.hover_until > tick {
                continue;
            }
            if !matches!(entity.order, Order::Attack { .. }) {
                entity.tac.on_move = false;
            }
            if let aircraft::Flight::Done = aircraft::fly(
                entity,
                &snapshot,
                &teams,
                &self.vision,
                self.fog,
                tick,
                &hqs[entity.owner],
            ) {
                continue;
            }
            match entity.order.clone() {
                Order::Clear { .. } | Order::Bridge { .. } | Order::FireAt { .. } => {
                    // update_clearing / update_bridges pick the spot; here it only walks.
                    if let Some((gx, gz)) = entity.tac.clear_go {
                        move_unit(entity, gx, gz, terrain, &blocked);
                    }
                }
                Order::Enter { target } => match snapshot.get(&target) {
                    Some(c) if c.owner == entity.owner => {
                        let catalog = crate::data::GameCatalog::embedded();
                        let mut afloat = false;
                        let close = if c.kind == EntityKind::Building {
                            footprint::beside(c, entity.x, entity.z, 4500)
                        } else {
                            let cd = c.catalog_id.as_deref().and_then(|id| catalog.unit(id));
                            let r = cd.and_then(|d| d["r"].as_f64()).unwrap_or(1.5);
                            // A landing craft takes troops over its ramp from the beach.
                            afloat = cd.is_some_and(naval::def_is_naval);
                            let reach = if afloat { f64::from(naval::RAMP_CELLS) * 2000.0 + 1500.0 } else { 3500.0 };
                            distance_sq(entity.x, entity.z, c.x, c.z) < ((r * 1000.0 + reach) as i64).pow(2)
                        };
                        if close {
                            arrivals.push((entity.id, target));
                        } else {
                            if c.kind == EntityKind::Unit
                                && (tick + u64::from(entity.id)) % 20 == 0
                            {
                                entity.path.clear();
                                entity.path_target = None;
                            }
                            let (tx, tz) = if afloat {
                                terrain
                                    .and_then(|t| {
                                        let (cx, cz) = t.world_cell(c.x, c.z);
                                        t.nearest_walkable(cx, cz, false, naval::RAMP_CELLS + 4).map(|(a, b)| t.cell_center(a, b))
                                    })
                                    .unwrap_or((c.x, c.z))
                            } else {
                                (c.x, c.z)
                            };
                            move_unit(entity, tx, tz, terrain, &blocked);
                        }
                    }
                    None if civ_spots.contains_key(&target) => {
                        // An empty civilian building: walk up to it.
                        let (cx, cz, r) = civ_spots[&target];
                        let reach = i64::from(r) + 4500;
                        if (i64::from(cx) - i64::from(entity.x)).abs() <= reach && (i64::from(cz) - i64::from(entity.z)).abs() <= reach {
                            arrivals.push((entity.id, target));
                        } else {
                            move_unit(entity, cx, cz, terrain, &blocked);
                        }
                    }
                    _ => entity.order = Order::Idle,
                },
                Order::Move { x, z } | Order::AttackMove { x, z } => {
                    move_unit(entity, x, z, terrain, &blocked);
                }
                Order::Guard { x, z, radius } => {
                    let dx = i64::from(x) - i64::from(entity.x);
                    let dz = i64::from(z) - i64::from(entity.z);
                    if dx * dx + dz * dz > i64::from(radius) * i64::from(radius) {
                        move_unit(entity, x, z, terrain, &blocked);
                    }
                }
                Order::Capture { objective } => {
                    if let Some(site) = self.objectives.get(objective as usize) {
                        if site.kind == ObjectiveKind::Mine {
                            // A dozer on its way to set up a mine.
                            match site.gun.and_then(|id| snapshot.get(&id)) {
                                Some(b) => entity.order = if b.owner == entity.owner { Order::Build { target: b.id } } else { Order::Idle },
                                None if distance_sq(entity.x, entity.z, site.x, site.z) <= i64::from(site.radius + 4500).pow(2) => diggers.push((entity.id, objective)),
                                None => move_unit(entity, site.x, site.z, terrain, &blocked),
                            }
                            continue;
                        }
                        if site.owner == Some(entity.owner) {
                            entity.order = Order::Idle;
                            continue;
                        }
                        let dx = i64::from(site.x) - i64::from(entity.x);
                        let dz = i64::from(site.z) - i64::from(entity.z);
                        let reach = i64::from(site.radius + 4500);
                        if dx * dx + dz * dz <= reach * reach {
                            let raid = abilities::unit_def(entity).is_some_and(|d| json_truthy(d.look("raid")));
                            captures.push((objective, entity.owner, if raid { 2 } else { 1 }));
                        } else {
                            move_unit(entity, site.x, site.z, terrain, &blocked);
                        }
                    } else {
                        entity.order = Order::Idle;
                    }
                }
                Order::Build { target } => {
                    let needs_work = |t: &EntityId, e: &Entity| {
                        snapshot.get(t).is_some_and(|s| {
                            s.owner == e.owner && (s.construction.is_some() || s.hp < s.spec.hp)
                        })
                    };
                    if !needs_work(&target, entity) {
                        // Done or gone: on to the next queued site, if any.
                        entity.order = Order::Idle;
                        while !entity.tac.queue.is_empty() {
                            let next = entity.tac.queue.remove(0);
                            if needs_work(&next, entity) {
                                entity.order = Order::Build { target: next };
                                entity.path.clear();
                                entity.path_index = 0;
                                entity.path_target = None;
                                entity.path_retry = 0;
                                break;
                            }
                        }
                        continue;
                    }
                    if let Some(site) = snapshot.get(&target) {
                        if site.owner != entity.owner
                            || (site.construction.is_none() && site.hp >= site.spec.hp)
                        {
                            entity.order = Order::Idle;
                        } else {
                            if footprint::beside(site, entity.x, entity.z, 4500) {
                                builders_working.push((entity.id, target));
                            } else {
                                move_unit(entity, site.x, site.z, terrain, &blocked);
                            }
                        }
                    } else {
                        entity.order = Order::Idle;
                    }
                }
                Order::Haul {
                    mut pile,
                    mut phase,
                    mut ticks_left,
                } => {
                    let (cap_k, load_k) = haul.get(entity.owner).copied().unwrap_or((1000, 1000));
                    let capacity = (i64::from(entity.cargo_capacity) * cap_k / 1000) as i32;
                    let load_ticks = |secs_x10: i64| {
                        ((i64::from(TICKS_PER_SECOND) * secs_x10 * 100 / load_k.max(1)) as u32).max(1)
                    };
                    match phase {
                        HaulPhase::ToPile => {
                            let selected = pile
                                .and_then(|id| {
                                    self.piles.iter().find(|p| p.id == id && p.amount > 0)
                                })
                                .or_else(|| {
                                    self.piles
                                        .iter()
                                        .filter(|p| p.amount > 0)
                                        .min_by_key(|p| distance_sq(entity.x, entity.z, p.x, p.z))
                                });
                            if entity.cargo >= capacity {
                                phase = HaulPhase::ToDropoff;
                            } else if let Some(site) = selected {
                                pile = Some(site.id);
                                let (x, z, reach) = logistics::berth(entity, site.x, site.z, 4500, 5000, &snapshot);
                                if distance_sq(entity.x, entity.z, x, z) <= reach.pow(2) {
                                    phase = HaulPhase::Loading;
                                    ticks_left = load_ticks(40);
                                } else {
                                    move_unit(entity, x, z, terrain, &blocked);
                                }
                            } else {
                                entity.order = Order::Idle;
                                laid_off.push(entity.id);
                                continue;
                            }
                        }
                        HaulPhase::Loading => {
                            ticks_left = ticks_left.saturating_sub(1);
                            if ticks_left == 0 {
                                if let Some(site) =
                                    pile.and_then(|id| self.piles.iter().find(|p| p.id == id))
                                {
                                    let amount = site
                                        .amount
                                        .min(capacity - entity.cargo)
                                        .max(0);
                                    haul_events.push(HaulEvent::Load {
                                        pile: site.id,
                                        amount,
                                    });
                                    entity.cargo += amount;
                                }
                                phase = if entity.cargo > 0 {
                                    HaulPhase::ToDropoff
                                } else {
                                    HaulPhase::ToPile
                                };
                                pile = None;
                            }
                        }
                        HaulPhase::ToDropoff => {
                            let catalog = crate::data::GameCatalog::embedded();
                            let base = drops[entity.owner]
                                .iter()
                                .copied()
                                .min_by_key(|e| distance_sq(entity.x, entity.z, e.x, e.z));
                            if let Some(base) = base {
                                let radius = base
                                    .catalog_id
                                    .as_deref()
                                    .and_then(|id| catalog.building(id))
                                    .and_then(|b| b["r"].as_f64())
                                    .unwrap_or(4.0);
                                let r = (radius * 1000.0) as i64;
                                let (x, z, reach) = logistics::berth(entity, base.x, base.z, r + 3500, r + 4500, &snapshot);
                                if distance_sq(entity.x, entity.z, x, z) <= reach.pow(2) {
                                    phase = HaulPhase::Unloading;
                                    ticks_left = load_ticks(25);
                                } else {
                                    move_unit(entity, x, z, terrain, &blocked);
                                }
                            }
                        }
                        HaulPhase::Unloading => {
                            ticks_left = ticks_left.saturating_sub(1);
                            if ticks_left == 0 {
                                if entity.cargo > 0 {
                                    haul_events.push(HaulEvent::Pay {
                                        owner: entity.owner,
                                        amount: entity.cargo,
                                        at: (entity.x, entity.z),
                                    });
                                    entity.cargo = 0;
                                }
                                phase = HaulPhase::ToPile;
                                pile = None;
                            }
                        }
                    }
                    entity.order = Order::Haul {
                        pile,
                        phase,
                        ticks_left,
                    };
                }
                Order::Attack { target } => {
                    let leashed = entity.leash.is_some_and(|(ax, az, limit)| {
                        snapshot.get(&target).is_some_and(|t| {
                            distance_sq(ax, az, t.x, t.z) > (i64::from(limit) + 4000).pow(2)
                        })
                    });
                    let team = self.players[entity.owner].team;
                    let unseen = entity.resume.is_some()
                        && self.fog
                        && snapshot.get(&target).is_some_and(|t| !self.vision.shows(team, t));
                    if leashed || unseen || !snapshot.contains_key(&target) {
                        entity.order = entity.resume.take().unwrap_or(Order::Idle);
                        entity.leash = None;
                        entity.path.clear();
                        entity.path_target = None;
                        continue;
                    }
                    if let Some(job) = snapshot.get(&target).and_then(|t| commandos::job(entity, t, entity.resume.is_none(), &held, tick)) {
                        let other = &snapshot[&target];
                        if job == commandos::Job::Storm && commandos::flashed(entity, other) {
                            flashed.insert(target);
                        }
                        if commandos::at_hand(entity, other) {
                            jobs.push((entity.id, target, job));
                        } else {
                            move_unit(entity, other.x, other.z, terrain, &blocked);
                        }
                        continue;
                    }
                    if let Some(other) = snapshot.get(&target) {
                        let dx = i64::from(entity.x) - i64::from(other.x);
                        let dz = i64::from(entity.z) - i64::from(other.z);
                        if other.kind != EntityKind::Building
                            && entity.spec.damage > 0
                            && !entity.spec.can_hit(other)
                        {
                            entity.order = entity.resume.take().unwrap_or(Order::Idle);
                            entity.leash = None;
                            entity.path.clear();
                            entity.path_target = None;
                            continue;
                        }
                        let arm = entity.spec.armed_for(other, dx * dx + dz * dz);
                        let mut range = i64::from(arm.range_milli);
                        if entity.inside.is_some() {
                            range = range * i64::from(entity.fire_from) / 1000;
                        }
                        range = range * spot.link_range(entity, other) / 1000;
                        if entity.tac.laden {
                            // Close enough for the men on the benches, who do the shooting.
                            entity.cooldown = entity.cooldown.max(5);
                            range = range.min(14_000);
                        }
                        let range = elevation::range_vs(terrain, entity, other, range as f64) as i64;
                        let range = range.max(i64::from(arm.min_range_milli));
                        let close = hillguns::too_close(terrain, entity, other);
                        if hillguns::is_hill_gun(entity) && !(close * close..=range * range).contains(&(dx * dx + dz * dz)) {
                            entity.order = Order::Idle;
                            entity.resume = None;
                            continue;
                        }
                        if (entity.dig.trench.is_some()
                            || (entity.spec.min_range_milli > 0
                                && matches!(entity.resume, Some(Order::Move { .. }))))
                            && entity.resume.is_some()
                            && dx * dx + dz * dz > range * range
                        {
                            // Out of reach from the trench: stay in it.
                            entity.order = entity.resume.take().unwrap_or(Order::Idle);
                            entity.leash = None;
                            entity.path.clear();
                            entity.path_target = None;
                            continue;
                        }
                        if entity.tac.lock
                            && entity.resume == Some(Order::Idle)
                            && (dx * dx + dz * dz > range * range || !elevation::clear_shot(terrain, entity, other))
                        {
                            autoload::halt(entity, Order::Idle, None);
                            continue;
                        }
                        if let Some(Order::Move { x: mx, z: mz }) =
                            entity.resume.clone().filter(|_| entity.tac.on_move)
                        {
                            let lost = dx * dx + dz * dz > range * range
                                || !elevation::clear_shot(terrain, entity, other);
                            if lost || distance_sq(entity.x, entity.z, mx, mz) < 2000_i64.pow(2) {
                                entity.order = entity.resume.take().unwrap_or(Order::Idle);
                                entity.tac.on_move = false;
                                entity.leash = None;
                                continue;
                            }
                            move_unit(entity, mx, mz, terrain, &blocked);
                        } else if rolled[entity.owner].is_some()
                            && !entity.tac.lock
                            && edges::armor::rolls_on(entity, other)
                            && terrain.is_some_and(|t| ground_line_clear(t, blocked, path_clearance(entity), entity.x, entity.z, other.x, other.z, commandos::foot_of(entity)))
                        {
                            move_unit(entity, other.x, other.z, terrain, blocked);
                        }
                        if dx * dx + dz * dz <= range * range
                            && elevation::clear_shot(terrain, entity, other)
                        {
                            if entity.cooldown == 0 && !national::charging(entity, target, tick) {
                                let target_class = snapshot[&target].spec.class;
                                let weapon = arm;
                                let valid_class = if airborne(&snapshot[&target]) {
                                    weapon.aa
                                } else {
                                    target_class != UnitClass::Building || weapon.can_target_ground
                                };
                                let valid_class =
                                    valid_class && naval::may_hit(entity, &snapshot[&target]);
                                let scale =
                                    damage_multiplier_milli(weapon.damage_kind, target_class);
                                if valid_class
                                    && scale > 0
                                    && dx * dx + dz * dz >= i64::from(weapon.min_range_milli).max(close).pow(2)
                                {
                                    let mut amount =
                                        i64::from(weapon.damage) * i64::from(scale) / 1000;
                                    amount = amount
                                        * i64::from(if target_class == UnitClass::Infantry {
                                            weapon.vs_inf_milli
                                        } else if target_class == UnitClass::HeavyVehicle {
                                            weapon.heavy_milli * weapon.top_milli / 1000
                                        } else {
                                            1000
                                        })
                                        / 1000;
                                    if target_class == UnitClass::Building {
                                        amount = amount * i64::from(weapon.bld_bonus_milli) / 1000;
                                        if weapon.damage_kind != entity.spec.damage_kind {
                                            let more = abilities::unit_def(entity).and_then(|d| d["w2"]["bldBonus"].as_f64()).unwrap_or(1.0);
                                            amount = amount * (more * 1000.0) as i64 / 1000;
                                        }
                                    }
                                    amount = amount * naval::ship_bonus(entity, &snapshot[&target]) / 1000;
                                    let (ability, era) = abilities::damage_multiplier(
                                        entity,
                                        &snapshot[&target],
                                        weapon.damage_kind,
                                        tick,
                                    );
                                    amount = amount * ability / 1000
                                        * field::rank_damage(entity)
                                        / 1000;
                                    amount = amount * weapons::ramp(entity, target) / 1000 * national::pack(entity) / 1000;
                                    let mods = doctrine::hit_mods(&choices, entity, &snapshot[&target], weapon.damage_kind, tick);
                                    amount = amount * mods.milli / 1000;
                                    // Ambush: the first shot from hiding hits twice as hard, a tank's three times.
                                    if abilities::in_ambush(entity, tick) {
                                        amount *= 3;
                                    } else if craft::opening(entity, tick) {
                                        amount *= 2;
                                    } else if abilities::unit_def(entity).is_some_and(|d| tactics::has(&d["ghillie"]))
                                        && tick.saturating_sub(entity.still_since) >= 8 * u64::from(TICKS_PER_SECOND)
                                        && entity.fired_at.is_none_or(|f| tick.saturating_sub(f) >= 8 * u64::from(TICKS_PER_SECOND))
                                    {
                                        amount *= 2;
                                    }
                                    if let Some(t) = terrain.filter(|_| elevation::applies(entity, &snapshot[&target])) {
                                        let dh = elevation::height_edge(t, entity, &snapshot[&target]);
                                        amount = amount * elevation::damage_milli(weapon.damage_kind, dh) / 1000;
                                    }
                                    if mods.stun > 0 {
                                        emp_events.push((target, mods.stun));
                                    }
                                    // Smoke, frontal armour, painting, cyber stun.
                                    let (tm, tstun) =
                                        spot.hit(entity, &snapshot[&target], weapon.damage_kind);
                                    amount = amount * tm / 1000;
                                    let tj = &snapshot[&target];
                                    if let Some(guns) = aircraft::dodges(tj) {
                                        if matches!(weapon.damage_kind, DamageKind::Bullet | DamageKind::Autocannon) {
                                            amount = amount * guns / 100;
                                        }
                                        if matches!(weapon.damage_kind, DamageKind::Missile | DamageKind::Sam)
                                            && !abilities::unit_def(entity).is_some_and(|d| tactics::has(&d["w"]["noflare"]))
                                        {
                                            // They draw off what one launcher fires; a second one gets through.
                                            // One that breaks off has none left.
                                            if tick >= tj.tac.flare_ready && !limp::away(tj) && !flares.iter().any(|f| f.0 == target) {
                                                flares.push((target, entity.id));
                                                amount = 0;
                                            } else if tick < tj.tac.flare_until && tj.tac.flare_for == entity.id {
                                                amount = 0;
                                            }
                                        }
                                    }
                                    if mods.stun == 0 && tstun > 0 {
                                        emp_events.push((target, tstun));
                                    }
                                    if mods.aps && !aps_events.contains(&target) {
                                        aps_events.push(target);
                                        amount = 0;
                                    } else if mods.guided && amount > 0 {
                                        let t = &snapshot[&target];
                                        if let Some(by) = doctrine::guard_for(&guards, t, &aps_events) {
                                            aps_events.push(by);
                                            amount = 0;
                                        }
                                    }
                                    if era {
                                        era_events.push(target);
                                    }
                                    let tgt = &snapshot[&target];
                                    let tgt_air = airborne(tgt);
                                    let sdef = abilities::unit_def(entity);
                                    let wdef = sdef.map(|d| &d["w"]);
                                    let proj = rounds::ballistic(entity, tgt_air);
                                    // A jammer spoofs 30% of missiles aimed at the units it covers.
                                    let wproj = wdef.and_then(|w| w["proj"].as_str()).unwrap_or("");
                                    let tandem = wdef.is_some_and(|w| tactics::has(&w["tandem"]));
                                    if proj.is_none()
                                        && matches!(wproj, "missile" | "rocket")
                                        && tgt.tac.ecm_until > tick
                                        && !tandem
                                        && self.rng.next_u32() % 1000 < if tgt_air { 450 } else { 300 }
                                    {
                                        amount = 0;
                                        shot_events.push(GameEvent::Spoofed { id: target, at: (tgt.x, tgt.z) });
                                    }
                                    // Bomb sticks and line charges go off along a line, a beat later.
                                    if let Some(line) = wdef.map(|w| &w["line"]).filter(|l| l.is_object()) {
                                        let team = self.players[entity.owner].team;
                                        self.pending.extend(powers::line_of_blasts(entity, tgt, line, weapon, team, tick));
                                        amount = 0;
                                    }
                                    // A sapper digs its charge in: it goes off under the
                                    // building later, if the sapper is still alive.
                                    if wproj == "tunnel" && amount > 0 {
                                        let secs = wdef.and_then(|w| w["dig"].as_f64()).unwrap_or(6.0);
                                        digs.push((entity.id, target, amount as i32, self.players[entity.owner].team, secs));
                                        amount = 0;
                                    }
                                    // Point defense near the target swats kamikaze drones.
                                    let mut intercepted = amount == 0;
                                    if proj.is_none() && defense::interceptable(weapon.damage_kind) && !pd_sites.is_empty() {
                                        let my_team = self.players[entity.owner].team;
                                        let (tx, tz) = (snapshot[&target].x, snapshot[&target].z);
                                        let saturation = entity
                                            .catalog_id
                                            .as_deref()
                                            .and_then(|id| crate::data::GameCatalog::embedded().unit(id))
                                            .is_some_and(|d| d["w"]["nopd"].as_bool() == Some(true) || d["w"]["nopd"].as_f64().is_some_and(|v| v > 0.0));
                                        if !saturation {
                                            if let Some(site) = pd_sites.iter().find(|p| {
                                                p.1 != my_team
                                                    && !pd_used.iter().any(|u| u.0 == p.0)
                                                    && distance_sq(p.2, p.3, tx, tz) <= i64::from(p.4).pow(2)
                                            }) {
                                                pd_used.push((site.0, (tx, tz)));
                                                intercepted = true;
                                                amount = 0;
                                            }
                                        }
                                    }
                                    // Guided salvo: each rocket takes the next enemy near the target.
                                    let target = if proj.is_some()
                                        && !tgt_air
                                        && arm.burst > 1
                                        && sdef.is_some_and(|d| tactics::has(&d["split"]))
                                    {
                                        let team = self.players[entity.owner].team;
                                        let mut near: Vec<&Entity> = snapshot
                                            .values()
                                            .filter(|e| {
                                                e.id != target
                                                    && e.kind == EntityKind::Unit
                                                    && e.inside.is_none()
                                                    && !airborne(e)
                                                    && self.players[e.owner].team != team
                                                    && distance_sq(e.x, e.z, tgt.x, tgt.z) <= 9000_i64.pow(2)
                                                    && (!self.fog || self.vision.size == 0 || self.vision.visible(team, e.x, e.z))
                                                    && !shadows.contains(&(team, e.id))
                                            })
                                            .collect();
                                        near.sort_by_key(|e| e.id);
                                        let pick = entity.tac.salvo as usize % (near.len() + 1);
                                        if pick == 0 {
                                            target
                                        } else {
                                            let n = near[pick - 1];
                                            let k = damage_multiplier_milli(weapon.damage_kind, n.spec.class);
                                            amount = amount * i64::from(k) / i64::from(scale.max(1));
                                            n.id
                                        }
                                    } else {
                                        target
                                    };
                                    let tgt = &snapshot[&target];
                                    let mut flight = 0u32;
                                    let mut round_id = 0u32;
                                    let mut aim_at = (tgt.x, tgt.z);
                                    if let Some(proj) = proj {
                                        // Every `excal`-th shell is guided.
                                        let excal = sdef.and_then(|d| d["excal"].as_u64()).unwrap_or(0) as u16;
                                        let guided = excal > 0 && {
                                            entity.tac.shells = entity.tac.shells.wrapping_add(1);
                                            entity.tac.shells % excal == 0
                                        } || weapon.secondary_hard && weapon.burst == 1;
                                        let (r1, r2) = (self.rng.next_u32(), self.rng.next_u32());
                                        let marked = spot.marked(tgt.id, self.players[entity.owner].team);
                                        aim_at = rounds::aim(entity, tgt, guided, marked, tick, r1, r2);
                                        let lands = tick + rounds::flight_ticks(proj, (entity.x, entity.z), aim_at) + hillguns::hang(entity, tick);
                                        if !guided {
                                            aim_at = hillguns::ahead(entity, tgt, &snapshot, aim_at, tick, lands);
                                        }
                                        let my_team = self.players[entity.owner].team;
                                        let link_arty = sdef.is_some_and(|d| {
                                            tactics::has(&d["link"])
                                                && d["tags"].as_array().is_some_and(|t| t.iter().any(|v| v == "arty"))
                                        });
                                        self.round_seq = self.round_seq.wrapping_add(1);
                                        round_id = self.round_seq;
                                        flight = (lands - tick) as u32;
                                        let stun = emp_events
                                            .iter()
                                            .rev()
                                            .find(|e| e.0 == target)
                                            .map_or(0, |e| e.1);
                                        emp_events.retain(|e| e.0 != target || e.1 != stun);
                                        self.rounds.push(rounds::Round {
                                            id: round_id,
                                            owner: entity.owner,
                                            team: my_team,
                                            by: entity.id,
                                            target,
                                            home: guided && tgt.kind == EntityKind::Unit,
                                            from: (entity.x, entity.z),
                                            to: aim_at,
                                            launched: tick,
                                            lands,
                                            damage: amount as i32,
                                            base: weapon.damage,
                                            kind: weapon.damage_kind,
                                            splash: weapon.splash_milli,
                                            nopd: wdef.is_some_and(|w| tactics::has(&w["nopd"]))
                                                || entity.perks.steer
                                                || (link_arty
                                                    && tgt.kind == EntityKind::Building
                                                    && spot.marked(target, my_team)),
                                            scud: proj == "scud",
                                            hits: 0,
                                            emp: weapon.emp_ticks,
                                            stun,
                                            burn: (weapon.burn_damage, weapon.burn_ticks),
                                            fire: weapon.fire,
                                        });
                                        intercepted = true;
                                    } else {
                                        *damage.entry(target).or_default() += amount as i32;
                                        hit_by.insert(target, (entity.owner, entity.id));
                                        if weapon.emp_ticks > 0
                                            && (amount > 0 || weapon.damage == 0)
                                            && !tgt_air
                                            && target_class != UnitClass::Infantry
                                        {
                                            let k = if target_class == UnitClass::Building { 10 } else { 6 };
                                            emp_events.push((target, weapon.emp_ticks * k / 10));
                                        }
                                        if weapon.fire.0 > 0 && !tgt_air {
                                            new_zones.push(FireZone {
                                                x: tgt.x,
                                                z: tgt.z,
                                                r: weapon.fire.0,
                                                dps: weapon.fire.1,
                                                until: tick + u64::from(weapon.fire.2) * u64::from(TICKS_PER_SECOND),
                                                team: self.players[entity.owner].team,
                                                scorch: false,
                                            });
                                        }
                                        if weapon.burn_ticks > 0
                                            && amount > 0
                                            && (weapon.burn_damage < 0
                                                || matches!(target_class, UnitClass::LightVehicle | UnitClass::HeavyVehicle))
                                        {
                                            burn_events.push((
                                                target,
                                                weapon.burn_damage,
                                                weapon.burn_ticks,
                                            ));
                                        }
                                    }
                                    // A railgun's slug doesn't stop at the first one.
                                    if amount > 0 && wdef.is_some_and(|w| tactics::has(&w["pierce"])) {
                                        for id in materials::run_through(&self.players, entity, tgt, &snapshot) {
                                            let k = damage_multiplier_milli(weapon.damage_kind, snapshot[&id].spec.class);
                                            *damage.entry(id).or_default() += (i64::from(weapon.damage) * i64::from(k) / 1000) as i32;
                                            hit_by.insert(id, (entity.owner, entity.id));
                                        }
                                    }
                                    // Proximity fuze: shells burst near other aircraft too.
                                    if let Some(prox) = wdef.and_then(|w| w["prox"].as_f64()).filter(|_| tgt_air && amount > 0) {
                                        let pr = (prox * 1000.0) as i64;
                                        let my_team = self.players[entity.owner].team;
                                        for o in snapshot.values() {
                                            if o.id != target
                                                && airborne(o)
                                                && o.inside.is_none()
                                                && self.players[o.owner].team != my_team
                                                && distance_sq(o.x, o.z, tgt.x, tgt.z) < pr * pr
                                            {
                                                let sc = damage_multiplier_milli(weapon.damage_kind, o.spec.class);
                                                *damage.entry(o.id).or_default() +=
                                                    (i64::from(weapon.damage) * i64::from(sc) / 1000 / 2) as i32;
                                                hit_by.insert(o.id, (entity.owner, entity.id));
                                            }
                                        }
                                    }
                                    if let Some(d) = sdef {
                                        // Shoot and scoot.
                                        if let Some(sc) = d["scoot"].as_f64().filter(|_| arm.burst <= 1 || entity.tac.salvo + 1 >= arm.burst) {
                                            entity.tac.scoot_until = tick + (sc * f64::from(TICKS_PER_SECOND)) as u64;
                                        }
                                        // HIMARS with Replicator launches Switchblades at the target.
                                        let swb = &d["swb"];
                                        if swb.is_object()
                                            && entity.tac.salvo == 0
                                            && !tgt_air
                                            && swb["up"].as_str().is_some_and(|u| self.players[entity.owner].upgrades.contains(u))
                                        {
                                            swb_spawns.push((
                                                entity.owner,
                                                entity.x,
                                                entity.z,
                                                target,
                                                swb["id"].as_str().unwrap_or("c_switch").to_owned(),
                                                swb["n"].as_u64().unwrap_or(2) as u32,
                                            ));
                                        }
                                        // A sniper's hit marks the target and pins infantry.
                                        if tactics::has(&d["ghillie"]) && amount > 0 {
                                            paint_events.push((target, self.players[entity.owner].team, tick + 10 * u64::from(TICKS_PER_SECOND)));
                                            if tgt.spec.class == UnitClass::Infantry {
                                                pin_events.push(target);
                                            }
                                        }
                                    }
                                    if weapon.splash_milli > 0 && !intercepted {
                                        for other in snapshot.values().filter(|e| {
                                            e.inside.is_none()
                                                && e.owner != entity.owner
                                                && self.players[e.owner].team
                                                    != self.players[entity.owner].team
                                                && distance_sq(
                                                    e.x,
                                                    e.z,
                                                    snapshot[&target].x,
                                                    snapshot[&target].z,
                                                ) <= i64::from(weapon.splash_milli).pow(2)
                                        }) {
                                            if other.id != target {
                                                if weapon.emp_ticks > 0 && other.spec.class != UnitClass::Infantry && !airborne(other) {
                                                    let k = if other.spec.class == UnitClass::Building { 10 } else { 6 };
                                                    emp_events.push((other.id, weapon.emp_ticks * k / 10));
                                                }
                                                let splash_scale = damage_multiplier_milli(
                                                    weapon.damage_kind,
                                                    other.spec.class,
                                                );
                                                *damage.entry(other.id).or_default() +=
                                                    (i64::from(weapon.damage)
                                                        * i64::from(splash_scale)
                                                        / 1000
                                                        / 2
                                                        * other.perks.taken(weapon.damage_kind, true)
                                                        / 1000)
                                                        as i32;
                                            }
                                        }
                                    }
                                    let (burst, gap) = hillguns::opening(entity, tick).unwrap_or((arm.burst, arm.burst_gap_ticks));
                                    entity.cooldown = if burst > 1 && entity.tac.salvo + 1 < burst {
                                        entity.tac.salvo += 1;
                                        gap.max(1)
                                    } else {
                                        entity.tac.salvo = 0;
                                        hillguns::reload(entity, &snapshot, arm.reload_ticks)
                                    };
                                    entity.fired_at = Some(tick);
                                    shot_events.push(GameEvent::Fired {
                                        by: entity.id,
                                        target,
                                        kind: weapon.damage_kind,
                                        splash_milli: weapon.splash_milli,
                                        from: (entity.x, entity.z),
                                        to: aim_at,
                                        flight,
                                        round: round_id,
                                    });
                                }
                            }
                        } else if entity.inside.is_some()
                            || (entity.kind == EntityKind::Building
                                && elevation::across_cliff(terrain, entity, other, f64::from(arm.range_milli)))
                        {
                            entity.order = Order::Idle;
                        } else if elevation::across_cliff(terrain, entity, other, f64::from(arm.range_milli)) {
                            // Up to the edge for the shot. Failing that, a unit
                            // told to attack takes the ramp, others leave it.
                            // From below it is the ramp at once.
                            let own = entity.resume.is_some();
                            let above = terrain.is_some_and(|t| elevation::height_edge(t, entity, other) > 0.0);
                            let steps = if own { elevation::STEP_UP } else { elevation::STEP_UP_ORDERED };
                            match over_the_edge(terrain, &blocked, entity, other, f64::from(arm.range_milli), steps) {
                                // Already on its way: up to the edge, no dithering.
                                Some(((x, z), shot)) if (own || shot && above) && entity.dig.trench.is_none() => move_unit(entity, x, z, terrain, &blocked),
                                _ if own => {
                                    entity.order = entity.resume.take().unwrap_or(Order::Idle);
                                    entity.leash = None;
                                    entity.path.clear();
                                    entity.path_target = None;
                                }
                                _ => move_unit(entity, other.x, other.z, terrain, &blocked),
                            }
                        } else {
                            move_unit(entity, other.x, other.z, terrain, &blocked);
                        }
                    } else {
                        entity.order = Order::Idle;
                    }
                }
                Order::Idle => {
                    if entity.spec.damage > 0 && entity.kind == EntityKind::Building && !hillguns::is_hill_gun(entity) {
                        let powered_off = power_snapshot
                            .get(entity.owner)
                            .is_some_and(|(low, faction)| *low && *faction != Faction::Ashfall);
                        if !powered_off && entity.emp_ticks == 0 {
                            let range = i64::from(entity.spec.range_milli);
                            let arm = f64::from(entity.spec.range_milli);
                            // Not even a cliff stretches it further than this.
                            let most = range * 3 / 2;
                            if let Some(target) = spots
                                .within(entity.x, entity.z, most)
                                .filter_map(|s| snapshot.get(&s.0))
                                .filter(|e| {
                                    let team = self.players[entity.owner].team;
                                    e.owner != entity.owner
                                        && e.inside.is_none()
                                        && self.players[e.owner].team != team
                                        && (!self.fog || self.vision.shows(team, e))
                                        && !shadows.contains(&(team, e.id))
                                })
                                .filter(|e| {
                                    let range = range * spot.low_reach(entity, e) / 1000;
                                    distance_sq(entity.x, entity.z, e.x, e.z) <= range * range
                                        || elevation::commands(terrain, entity, e, arm)
                                })
                                .filter(|e| {
                                    entity.spec.can_hit(e) && !elevation::barred(terrain, entity, e)
                                })
                                .min_by_key(|e| (distance_sq(entity.x, entity.z, e.x, e.z), e.id))
                            {
                                entity.order = Order::Attack { target: target.id };
                            }
                        }
                    }
                }
            }
            aircraft::after_orders(entity, &snapshot, tick);
            if entity.kind == EntityKind::Building && entity.construction.is_none() {
                if let Some(item) = entity.production.first_mut() {
                    let low_power = power_snapshot
                        .get(entity.owner)
                        .is_some_and(|(low, faction)| *low && *faction != Faction::Ashfall);
                    let strained = economy::strain_skips(
                        strain_bands.get(entity.owner).copied().unwrap_or(0),
                        tick,
                    );
                    if entity.emp_ticks == 0
                        && !(low_power && tick % 2 == 1)
                        && !(entity.slow_until > tick && tick % 2 == 0)
                        && !(tick % 4 == 3 && self.craft.unlit.contains(&entity.owner))
                        && !strained
                    {
                        // A computer player builds at its difficulty's pace.
                        let k = handicap.get(entity.owner).map_or(1000, |h| h.0) as u64;
                        let steps = ((tick + 1) * k / 1000 - tick * k / 1000) as u32;
                        item.ticks_remaining = item.ticks_remaining.saturating_sub(steps);
                        // Overcharge: production runs 20% faster.
                        if tick % 5 == 0
                            && item.ticks_remaining > 1
                            && choices.get(entity.owner).and_then(|c| c.as_deref()) == Some("oc")
                        {
                            item.ticks_remaining -= 1;
                        }
                    }
                    if item.ticks_remaining == 0 {
                        let completed = entity.production.remove(0);
                        produced.push((entity.id, completed));
                    }
                }
            }
        }
        self.step_jobs(jobs, flashed);
        self.board(arrivals);
        self.land_ashore();
        self.update_occupants();
        self.separate(&snapshot, &blocked);
        self.keep_off_buildings();
        self.evict_footprints(&blocked);
        for (dozer, plot) in diggers {
            self.break_ground(dozer, plot);
        }
        let mut finished = Vec::new();
        for (builder, target) in builders_working {
            if self.held_up(target) {
                continue;
            }
            if self.entities.get(&target).is_some_and(|s| s.construction.as_ref().is_some_and(|c| c.rough)) {
                self.clear_site(builder, target);
                continue;
            }
            let slow = self
                .players
                .get(self.entities.get(&target).map_or(0, |e| e.owner))
                .is_some_and(|p| p.low_power && p.faction != Faction::Ashfall);
            if slow && self.tick % 2 == 1 {
                continue;
            }
            if let Some(site) = self.entities.get_mut(&target) {
                if site.construction.is_none() {
                    // Repair: 5% of full health a second, a fifth of that under fire.
                    if abilities::under_fire(site, self.tick) && self.tick % abilities::UNDER_FIRE_REPAIR != 0 {
                        continue;
                    }
                    let step = (site.spec.hp / 600).max(1);
                    site.hp = (site.hp + step).min(site.spec.hp);
                    continue;
                }
                if let Some(progress) = site.construction.as_mut() {
                    progress.ticks_done = progress
                        .ticks_done
                        .saturating_add(1)
                        .min(progress.ticks_required);
                    site.hp = (site.spec.hp / 10).max(1)
                        + ((site.spec.hp * 9 / 10) as i64 * i64::from(progress.ticks_done)
                            / i64::from(progress.ticks_required.max(1)))
                            as i32;
                    if progress.ticks_done >= progress.ticks_required {
                        site.hp = site.spec.hp;
                        site.construction = None;
                        finished.push(target);
                    }
                }
            }
        }
        for id in finished {
            self.building_finished(id);
        }
        for (building, item) in produced {
            let Some(source) = self.entities.get(&building) else {
                continue;
            };
            let (owner, x, z) = (source.owner, source.x, source.z);
            let catalog = crate::data::GameCatalog::embedded();
            let radius = source
                .catalog_id
                .as_deref()
                .and_then(|id| catalog.building(id))
                .map_or(2000, |def| footprint::Footprint::at(def, x, z, source.facing).extent() as i32);
            // Out the front, toward the middle of the map, into the lane the
            // bot's base layout keeps free (the same for every start spot).
            let (fx, fz) = front_dir(x, z);
            let out = f64::from(radius + 2500);
            let x = (x + (fx * out) as i32).clamp(-self.half_extent_milli, self.half_extent_milli);
            let z = (z + (fz * out) as i32).clamp(-self.half_extent_milli, self.half_extent_milli);
            let (x, z) = self.naval_spawn(building, &item.unit_id).unwrap_or((x, z));
            let rally = source.rally;
            let dark = source.dark;
            let unit_id = item.unit_id.clone();
            if self.drop_in(owner, &unit_id, rally) {
                self.events.push(GameEvent::UnitProduced { owner, building, unit_id });
                continue;
            }
            let mut spec = self.outfit(owner, &unit_id, item.spec);
            self.doctrine_outfit(owner, &unit_id, &mut spec);
            if let Ok(id) = self.insert_entity(
                owner,
                EntityKind::Unit,
                x,
                z,
                spec,
                Some(unit_id.clone()),
                None,
            ) {
                self.base_jet(id, Some(building));
                self.birth_rank(id);
                let at = rally.unwrap_or((x, z));
                if self.force(owner)["scale"].is_object() {
                    *self.players[owner].built.entry(fleet::family(&unit_id).to_owned()).or_default() += 1;
                }
                let doc = self.first_doc(owner, &unit_id);
                if let (Some(ms), Some(u)) = (doc.and_then(|d| autonomy::mission(d, at)), self.entities.get_mut(&id)) {
                    u.mission = Some(ms);
                }
                let hauls = catalog.unit(&unit_id).is_some_and(|d| d.look("role") == "hauler")
                    && self.piles.iter().any(|p| p.amount > 0);
                if let (true, Some(u)) = (hauls, self.entities.get_mut(&id)) {
                    u.order = Order::Haul { pile: None, phase: HaulPhase::ToPile, ticks_left: 0 };
                } else if let (Some((rx, rz)), Some(u)) = (rally, self.entities.get_mut(&id)) {
                    if !u.parked {
                        // Dark factories send armed units on attack-move.
                        u.order = if dark && u.spec.damage > 0 { Order::AttackMove { x: rx, z: rz } } else { Order::Move { x: rx, z: rz } };
                    }
                } else if !catalog.unit(&unit_id).is_some_and(naval::def_is_naval) {
                    // No rally point: step clear of the door.
                    let out = 8000 + (self.bot_random() * 4000.0) as i32;
                    let side = ((self.bot_random() - 0.5) * 6000.0) as i32;
                    if let Some(u) = self.entities.get_mut(&id).filter(|u| !u.parked && !airborne(u)) {
                        u.order = Order::Move { x: x + out, z: z + side };
                    }
                }
                self.twin_line(id, building);
            }
            self.events.push(GameEvent::UnitProduced {
                owner,
                building,
                unit_id,
            });
        }
        self.park_haulers(&laid_off);
        for event in haul_events {
            match event {
                HaulEvent::Load { pile, amount } => {
                    if let Some(p) = self.piles.iter_mut().find(|p| p.id == pile) {
                        p.amount = p.amount.saturating_sub(amount);
                    }
                }
                HaulEvent::Pay { owner, amount, at } => {
                    let k = handicap.get(owner).map_or(1000, |h| h.1);
                    let amount = (i64::from(amount) * k / 1000) as i32;
                    self.players[owner].credits = self.players[owner].credits.saturating_add(amount);
                    self.events.push(GameEvent::Cash { owner, at, amount });
                }
            }
        }
        // Each site: the best rate per team, and all of them together. Two
        // teams on it hold it contested.
        let mut rate: BTreeMap<u32, BTreeMap<u8, (u32, usize, u32)>> = BTreeMap::new();
        for (objective, owner, k) in captures {
            let team = self.players[owner].team;
            let r = rate.entry(objective).or_default().entry(team).or_insert((0, owner, 0));
            if k > r.0 || (k == r.0 && owner < r.1) {
                (r.0, r.1) = (k, owner);
            }
            r.2 += k;
        }
        // A squad that gives up starts over: attempts don't add up.
        for site in self.objectives.iter_mut().filter(|o| o.held_by_squad()) {
            if rate.get(&site.id).is_none_or(|t| t.len() != 1 || t.values().any(|r| r.2 < SQUAD)) {
                site.capture_ticks = site.capture_ticks.saturating_sub(SQUAD);
            }
        }
        for (objective, teams) in rate {
            if teams.len() != 1 {
                continue;
            }
            let (&team, &(mut k, owner, all)) = teams.iter().next().expect("one");
            let held = self.objectives[objective as usize]
                .owner
                .is_some_and(|o| self.players[o].team == team);
            if held {
                continue;
            }
            let by_team = self.objectives[objective as usize]
                .capture_by
                .is_some_and(|o| self.players[o].team == team);
            let site = &mut self.objectives[objective as usize];
            if site.held_by_squad() {
                if all < SQUAD {
                    continue;
                }
                // Never faster than taking a free one.
                k = all.min(SQUAD * SQUAD_SECS / site.kind.terms().1);
            }
            if !by_team {
                site.capture_by = Some(owner);
                site.capture_ticks = 0;
            }
            site.capture_ticks = site.capture_ticks.saturating_add(k);
            if site.capture_ticks >= site.capture_ticks_required {
                let owner = site.capture_by.unwrap_or(owner);
                site.change_hands(Some(owner));
                self.players[owner].xp += 300_000;
                self.events.push(GameEvent::ObjectiveCaptured {
                    id: objective,
                    owner,
                });
                self.stronghold_taken(objective as usize);
            }
        }
        for site in &mut self.objectives {
            if let Some(owner) = site.owner {
                site.income_ticks += 1;
                if site.income_ticks >= 2 * TICKS_PER_SECOND {
                    let p = &self.players[owner];
                    let up = format!("u_{}_extract", &p.faction.key()[..1]);
                    let pay = if p.upgrades.contains(&up) { site.income * 7 / 5 } else { site.income };
                    if pay > 0 {
                        self.players[owner].credits =
                            self.players[owner].credits.saturating_add(pay);
                        self.events.push(GameEvent::Cash { owner, at: (site.x, site.z), amount: pay });
                    }
                    site.income_ticks = 0;
                }
            }
        }
        if self.tick % (2 * u64::from(TICKS_PER_SECOND)) == 0 {
            // A held port patches up its owner's ships lying off it.
            for o in self.objectives.iter().filter(|o| o.kind == ObjectiveKind::Port) {
                let Some(owner) = o.owner else { continue };
                for e in self.entities.values_mut().filter(|e| e.owner == owner && e.hp > 0 && e.hp < e.spec.hp && naval::is_naval(e)) {
                    if distance_sq(e.x, e.z, o.x, o.z) < 45_000i64.pow(2) {
                        e.hp = (e.hp + e.spec.hp / 60).min(e.spec.hp);
                    }
                }
            }
            let catalog = crate::data::GameCatalog::embedded();
            // Income buildings while not shut down (bots at their difficulty's
            // rate), and income specialists standing idle.
            let payouts: Vec<_> = self
                .entities
                .values()
                .filter(|e| e.hp > 0 && e.inside.is_none())
                .filter_map(|e| {
                    let id = e.catalog_id.as_deref()?;
                    let income = if e.kind == EntityKind::Building {
                        if e.construction.is_some() || e.emp_ticks > 0 {
                            return None;
                        }
                        let d = catalog.building(id)?;
                        let n = |k: &str| d[k].as_f64().unwrap_or(0.0);
                        // Data centers throttle down with the grid.
                        let p = &self.players[e.owner];
                        let grid = if n("grid") > 0.0 && p.low_power { f64::from(p.power) / f64::from(p.power_use.max(1)) } else { 1.0 };
                        // Mines pay for each worker underground.
                        // Gas stations share one bonus for every oil site
                        // held, however many stations there are.
                        let sites = if n("site") > 0.0 {
                            let held = self.objectives.iter().filter(|o| o.owner == Some(e.owner)).count();
                            let stations = self
                                .entities
                                .values()
                                .filter(|b| b.owner == e.owner && b.catalog_id == e.catalog_id && b.construction.is_none() && b.hp > 0)
                                .count()
                                .max(1);
                            held as f64 / stations as f64
                        } else {
                            0.0
                        };
                        let workers = if n("worker") > 0.0 {
                            self.entities.values().filter(|u| u.inside == Some(e.id) && u.owner == e.owner).count()
                        } else {
                            0
                        };
                        let pay = n("income") + n("site") * sites + n("worker") * workers as f64 + self.exports(e);
                        if pay <= 0.0 {
                            return None;
                        }
                        let k = handicap.get(e.owner).map_or(1000, |h| h.1);
                        pay * grid * k as f64 / 1000.0
                    } else {
                        if !matches!(e.order, Order::Idle) || !e.path.is_empty() || e.emp_ticks > 0 {
                            return None;
                        }
                        catalog.unit(id)?["income"].as_f64()?
                    };
                    Some((e.owner, (e.x, e.z), income.round() as i32))
                })
                .collect();
            for (owner, at, amount) in payouts {
                self.players[owner].credits = self.players[owner].credits.saturating_add(amount);
                self.events.push(GameEvent::Cash { owner, at, amount });
            }
        }
        self.fire_tow();
        self.update_naval();
        self.fire_nades();
        self.fire_crew(&spot, &choices, &mut damage, &mut hit_by);
        self.update_batteries();
        let landed = self.update_rounds(
            &mut damage,
            &mut hit_by,
            &mut emp_events,
            &mut burn_events,
            &mut pd_used,
        );
        for (id, team, until) in paint_events {
            if let Some(e) = self.entities.get_mut(&id) {
                e.tac.paint(team, until);
            }
        }
        for id in pin_events {
            if let Some(e) = self.entities.get_mut(&id) {
                let pin = TICKS_PER_SECOND * 5 / 2;
                e.tac.pin_until = tick + u64::from(pin);
                e.cooldown = e.cooldown.max(pin);
            }
        }
        for (owner, x, z, target, unit_id, n) in swb_spawns {
            for i in 0..n {
                let Some(spec) = UnitSpec::from_catalog(&unit_id) else { break };
                let life = abilities::unit_def_id(&unit_id)
                    .and_then(|d| d["life"].as_f64())
                    .unwrap_or(45.0);
                let off = (i as i32 * 2 - 1) * 1200;
                if let Ok(id) = self.insert_entity(
                    owner,
                    EntityKind::Unit,
                    x + off,
                    z,
                    spec,
                    Some(unit_id.clone()),
                    None,
                ) {
                    if let Some(u) = self.entities.get_mut(&id) {
                        u.order = Order::Attack { target };
                        u.tac.expires = tick + (life * f64::from(TICKS_PER_SECOND)) as u64;
                    }
                }
            }
        }
        self.weapon_effects(&shot_events, &landed, &mut damage);
        for (by, target, dmg, team, secs) in digs {
            self.dig_charge(by, target, dmg, team, secs);
        }
        let fired_on: Vec<(EntityId, EntityId)> = hit_by.iter().map(|(&id, &(_, by))| (id, by)).collect();
        for (id, amount) in damage {
            let amount = self.entities.get(&id).map_or(amount, |t| (i64::from(amount) * self.in_pit(t) / 1000) as i32);
            // At a base with its lights out they aim by guess.
            let blind = hit_by.get(&id).zip(self.entities.get(&id)).is_some_and(|(&(by, _), t)| self.players.get(by).is_some_and(|p| self.blacked_out(p.team, t)));
            let amount = if blind { amount / 2 } else { amount };
            let amount = match (self.entities.get(&id), hit_by.get(&id)) {
                (Some(t), Some(&(by, _))) if self.players[by].team != self.players[t.owner].team => self.finale_damage(t, amount),
                _ => amount,
            };
            let src = hit_by
                .get(&id)
                .and_then(|&(_, by)| self.entities.get(&by))
                .filter(|s| {
                    self.entities.get(&id).is_some_and(|t| {
                        self.players[s.owner].team != self.players[t.owner].team
                    })
                })
                .map(|s| (s.x, s.z));
            // Wrecking structures earns rank too.
            if let (Some(&(by, _)), Some(t)) = (hit_by.get(&id), self.entities.get(&id)) {
                if amount > 0
                    && t.kind == EntityKind::Building
                    && self.players[by].team != self.players[t.owner].team
                    && t.catalog_id.as_deref().is_some_and(|c| crate::data::GameCatalog::embedded().building(c).is_some_and(|d| d["neutral"].is_null()))
                {
                    let cost = abilities::unit_def(t).and_then(|d| d["cost"].as_f64()).unwrap_or(0.0);
                    let part = f64::from(amount.min(t.hp.max(0))) / f64::from(t.spec.hp.max(1));
                    self.players[by].xp += (part * cost * 300.0) as i64;
                }
            }
            let hushed = amount > 0 && src.is_some() && hit_by.get(&id).is_some_and(|&(by, gun)| self.hush(by, gun, id, amount));
            if let Some(e) = self.entities.get_mut(&id) {
                let amount = edges::armor::shrug(e, amount);
                e.hp = e.hp.saturating_sub(amount);
                if amount > 0 {
                    e.hit_at = tick;
                    if let Some((sx, sz)) = src {
                        let alert = Alert {
                            x: e.x,
                            z: e.z,
                            tick,
                            building: e.kind == EntityKind::Building,
                            sx,
                            sz,
                        };
                        if hushed {
                        } else if let Some(p) = self.players.get_mut(e.owner) {
                            p.alert = Some(alert);
                        }
                    }
                }
            }
        }
        self.react_to_fire(&fired_on);
        self.note_shooters(&fired_on);
        self.zones.extend(new_zones);
        for (id, from) in flares {
            let jet = self.entities.get(&from).is_some_and(aircraft::is_jet);
            let owner = self.entities.get(&id).map_or(0, |e| e.owner);
            let quick = self.players[owner].upgrades.iter().any(|u| {
                json_truthy(&crate::data::GameCatalog::embedded().raw()["upgradesById"][u.as_str()]["flare"])
            });
            if let Some(e) = self.entities.get_mut(&id) {
                let (mut ready, burn) = aircraft::flare_ticks(e);
                if jet && burn > 0 {
                    // A fighter is back before a helicopter has the next ones ready.
                    ready = ready.max(6 * u64::from(TICKS_PER_SECOND));
                }
                e.tac.flare_ready = tick + if quick { ready / 2 } else { ready };
                (e.tac.flare_until, e.tac.flare_for) = (tick + burn, from);
                self.events.push(GameEvent::Intercepted { id, at: (e.x, e.z) });
            }
        }
        for id in aps_events {
            if let Some(e) = self.entities.get_mut(&id) {
                e.aps_ready = tick + doctrine::aps_cooldown(e);
                self.events.push(GameEvent::Intercepted { id, at: (e.x, e.z) });
            }
        }
        let shooters: Vec<EntityId> = shot_events
            .iter()
            .filter_map(|e| match e {
                GameEvent::Fired { by, .. } => Some(*by),
                _ => None,
            })
            .collect();
        self.events.extend(shot_events);
        for (id, at) in pd_used {
            self.pd_fired(id, at);
        }
        self.counter_battery(&shooters);
        for (id, duration) in emp_events {
            if let Some(e) = self.entities.get_mut(&id) {
                e.emp_ticks = e.emp_ticks.max(duration);
            }
        }
        for id in era_events {
            if let Some(e) = self.entities.get_mut(&id) {
                let secs = abilities::unit_def(e)
                    .and_then(|d| d["era"].as_f64())
                    .unwrap_or(12.0);
                e.era_ready = tick + (secs * f64::from(TICKS_PER_SECOND)) as u64;
            }
        }
        self.keep_station(&snapshot);
        for e in self.entities.values_mut() {
            if snapshot.get(&e.id).is_some_and(|s| s.x != e.x || s.z != e.z) {
                e.still_since = tick;
            }
        }
        self.apply_healing();
        self.seek_patients();
        self.update_repairs();
        self.update_generals();
        self.update_national();
        self.update_crates();
        self.update_bonus();
        self.update_strongholds();
        if self.map.is_some() {
            self.update_cargo();
            self.update_pads();
        }
        self.update_raids();
        self.update_doctrines();
        self.update_economy();
        self.update_finale();
        self.update_losses();
        self.update_dark();
        self.update_civ();
        for (target, owner, agent) in self.update_covert() {
            // Charges count like any other hit: kill credit, and the victim's
            // bot hears about it.
            hit_by.insert(target, (owner, agent));
            let src = self.entities.get(&agent).map(|a| (a.x, a.z));
            if let (Some(t), Some((sx, sz))) = (self.entities.get(&target), src) {
                let alert = Alert {
                    x: t.x,
                    z: t.z,
                    tick,
                    building: t.kind == EntityKind::Building,
                    sx,
                    sz,
                };
                let victim = t.owner;
                let falls = if t.hp > 0 { 0 } else { i32::MAX };
                if self.hush(owner, agent, target, falls) {
                } else if let Some(p) = self.players.get_mut(victim) {
                    p.alert = Some(alert);
                }
            }
        }
        self.update_spy_balloons();
        self.update_hpm();
        self.update_tactics();
        self.update_auras();
        self.update_salvage();
        self.rehome_jets();
        for (id, amount, duration) in burn_events {
            if let Some(e) = self.entities.get_mut(&id).filter(|e| e.kind == EntityKind::Unit) {
                e.burn_damage = amount;
                e.burn_ticks = e.burn_ticks.max(duration);
            }
        }
        let mut dead: Vec<EntityId> = self
            .entities
            .values()
            .filter(|e| e.hp <= 0)
            .map(|e| e.id)
            .collect();
        let mut i = 0;
        while i < dead.len() {
            let id = dead[i];
            i += 1;
            let fallout = self.entities.get(&id).map(|e| self.fallout(e));
            if let Some(entity) = self.entities.remove(&id) {
                let dummy = edges::fires::is_dummy(&entity);
                if let Some(&(killer, shooter)) = hit_by.get(&id).filter(|_| !dummy) {
                    if self.players[killer].team != self.players[entity.owner].team {
                        self.refund_loss(&entity);
                        self.credit_kill(shooter, &entity);
                        self.scavenge(shooter, &entity);
                        let cost = abilities::unit_def(&entity)
                            .and_then(|d| d["cost"].as_f64())
                            .unwrap_or(0.0);
                        self.players[killer].xp += (cost * 500.0) as i64;
                        *self.players[entity.owner].hurt_by.entry(killer).or_default() += cost as i64;
                        self.count_truck(killer, &entity);
                    }
                }
                if let Some((out, die)) = fallout {
                    let r = (abilities::unit_def(&entity)
                        .and_then(|d| d["r"].as_f64())
                        .unwrap_or(2.0)
                        * 1000.0) as i32;
                    for u in &out {
                        self.events.push(GameEvent::Exited { id: *u, carrier: id });
                    }
                    self.bail_out(out, entity.x, entity.z, r);
                    for u in die {
                        if !dead.contains(&u) {
                            dead.push(u);
                        }
                    }
                }
                self.events.push(GameEvent::EntityDestroyed {
                    id,
                    owner: entity.owner,
                    building: entity.kind == EntityKind::Building,
                    catalog_id: entity.catalog_id.clone().filter(|_| !dummy),
                    by: hit_by.get(&id).copied(),
                    at: (entity.x, entity.z),
                });
                if dummy {
                    continue;
                }
                self.on_death(&entity);
                self.to_the_regiment(&entity);
                self.airship_down(&entity);
                self.leave_wreck(&entity, hit_by.get(&id).map(|h| h.1));
                self.dead_mans_switch(&entity);
                self.go_off(&entity);
                if entity.kind == EntityKind::Building {
                    let refund: i32 = entity.production.iter().map(|item| item.cost_paid).sum();
                    self.players[entity.owner].credits =
                        self.players[entity.owner].credits.saturating_add(refund);
                    self.return_material(entity.owner, &entity.production);
                }
            }
        }
        self.fell_trees(events_from);
        self.bridge_blasts(events_from);
        self.advance_orders();
        self.tick += 1;
        if self.map.is_some() && self.tick % u64::from(TICKS_PER_SECOND) == 0 {
            self.check_victory();
        }
    }

    /// Urgent operational requirements: while an Equipment Support Park
    /// stands, the Treasury pays back a share (`refund`, thousandths) of
    /// whatever the enemy destroys.
    /// What `building` earns its general by selling abroad: a little by itself,
    /// and something for every tank buyers can see at work. That part is
    /// shared between all of these buildings.
    fn exports(&self, building: &Entity) -> f64 {
        let catalog = crate::data::GameCatalog::embedded();
        let role = |b: &Entity| b.catalog_id.as_deref().and_then(|id| catalog.building(id)).and_then(|d| d["role"].as_str());
        let Some(x) = catalog
            .general(&self.players[building.owner].general)
            .map(|g| &g["exports"])
            .filter(|x| x.is_object() && x["from"].as_str() == role(building) && self.lean(building.owner))
        else {
            return 0.0;
        };
        let n = |k: &str| x[k].as_f64().unwrap_or(0.0);
        let tag = x["tag"].as_str().unwrap_or("tank");
        let mine = || self.entities.values().filter(|e| e.owner == building.owner && e.hp > 0);
        let shown = mine().filter(|e| e.kind == EntityKind::Unit && abilities::unit_def(e).is_some_and(|d| ai::tagged(d, tag))).count();
        let sellers = mine().filter(|e| e.kind == EntityKind::Building && e.construction.is_none() && role(e) == role(building)).count();
        n("income") + n("each") * (shown as f64).min(n("most")) / sellers.max(1) as f64
    }

    fn refund_loss(&mut self, dead: &Entity) {
        if landpad::free_of_supply(abilities::unit_def(dead)) {
            return;
        }
        let catalog = crate::data::GameCatalog::embedded();
        let share = self
            .entities
            .values()
            .filter(|b| b.owner == dead.owner && b.kind == EntityKind::Building && b.construction.is_none() && b.hp > 0)
            .filter_map(|b| catalog.building(b.catalog_id.as_deref()?)?["refund"].as_i64())
            .max()
            .unwrap_or(0);
        let cost = abilities::unit_def(dead).and_then(|d| d["cost"].as_i64()).unwrap_or(0);
        let amount = (cost * share / 1000) as i32;
        if amount > 0 {
            let owner = dead.owner;
            self.players[owner].credits = self.players[owner].credits.saturating_add(amount);
            self.events.push(GameEvent::Cash { owner, at: (dead.x, dead.z), amount });
        }
    }

    fn refresh_power(&mut self) {
        let previous: Vec<_> = self.players.iter().map(|p| p.low_power).collect();
        for player in &mut self.players {
            player.power = 0;
            player.power_use = 0;
        }
        let catalog = crate::data::GameCatalog::embedded();
        for entity in self.entities.values() {
            if entity.kind != EntityKind::Building || entity.construction.is_some() {
                continue;
            }
            let Some(def) = entity
                .catalog_id
                .as_deref()
                .and_then(|id| catalog.building(id))
            else {
                continue;
            };
            if let Some(power) = def.look("power").as_i64() {
                if power >= 0 {
                    self.players[entity.owner].power += power as i32;
                } else {
                    self.players[entity.owner].power_use += (-power) as i32;
                }
            }
        }
        for player in &mut self.players {
            player.low_power =
                player.faction != Faction::Ashfall && player.power_use > player.power;
        }
        for (owner, player) in self.players.iter().enumerate() {
            if previous.get(owner).copied().unwrap_or(false) != player.low_power {
                self.events.push(GameEvent::LowPower {
                    owner,
                    active: player.low_power,
                });
            }
        }
    }

    pub fn drain_events(&mut self) -> Vec<GameEvent> {
        std::mem::take(&mut self.events)
    }

    /// Stable state fingerprint for deterministic replay comparisons. The
    /// edition is part of it: raise it when rules or bots change, so copies
    /// that would drift apart refuse each other in the lobby.
    pub fn fingerprint(&self) -> u64 {
        const EDITION: u64 = 26;
        let mut h = 0xcbf29ce484222325u64 ^ EDITION;
        fn mix(h: &mut u64, v: u64) {
            *h = (*h ^ v).wrapping_mul(0x100000001b3);
        }
        fn mix_text(h: &mut u64, value: &str) {
            mix(h, value.len() as u64);
            for byte in value.bytes() {
                mix(h, u64::from(byte));
            }
        }
        fn mix_spec(h: &mut u64, spec: &UnitSpec) {
            for value in [
                spec.hp as u64,
                spec.speed_milli as u64,
                spec.damage as u64,
                spec.range_milli as u64,
                u64::from(spec.reload_ticks),
                spec.cost as u64,
                spec.class as u64,
                spec.damage_kind as u64,
                spec.secondary_damage as u64,
                spec.secondary_range_milli as u64,
                u64::from(spec.secondary_reload_ticks),
                spec.secondary_damage_kind as u64,
                spec.secondary_splash_milli as u64,
                u64::from(spec.secondary_aa),
                u64::from(spec.secondary_ag),
                spec.splash_milli as u64,
                spec.min_range_milli as u64,
                spec.hill_milli as u64,
                u64::from(spec.burst),
                u64::from(spec.burst_gap_ticks),
                u64::from(spec.aa),
                u64::from(spec.ag),
                spec.vs_inf_milli as u64,
                spec.heavy_milli as u64,
                spec.top_milli as u64,
                spec.bld_bonus_milli as u64,
                u64::from(spec.emp_ticks),
                spec.burn_damage as u64,
                u64::from(spec.burn_ticks),
                u64::from(spec.can_target_ground),
            ] {
                mix(h, value);
            }
        }
        mix(&mut h, self.tick);
        mix(&mut h, self.downed.len() as u64);
        mix(&mut h, self.rubble.len() as u64);
        for w in &self.wrecks {
            mix(&mut h, u64::from(w.id) ^ (w.amount as u64) << 32);
        }
        for t in &self.trenches {
            mix(&mut h, u64::from(t.id) ^ (t.owner as u64) << 16 ^ u64::from(t.secs) << 32 ^ (t.slots.len() as u64) << 48);
        }
        for r in &self.rounds {
            mix(&mut h, u64::from(r.id) ^ (r.to.0 as u32 as u64) << 20 ^ (r.to.1 as u32 as u64) << 40);
        }
        for c in &self.civ {
            mix(&mut h, u64::from(c.id) * 4 + u64::from(c.ruined) * 2 + u64::from(c.vacant.is_some()));
        }
        mix(&mut h, u64::from(self.over));
        mix(&mut h, self.win_team.map_or(u64::MAX, u64::from));
        mix(&mut h, u64::from(self.fog));
        for (team, v) in &self.vision.teams {
            mix(&mut h, u64::from(*team));
            for w in v.now.iter().chain(&v.seen) {
                mix(&mut h, *w);
            }
        }
        for (seat, bot) in &self.bots {
            mix(&mut h, *seat as u64);
            mix(&mut h, u64::from(bot.wave));
            mix(&mut h, bot.foe.map_or(u64::MAX, |f| f as u64));
            for (id, stance) in &bot.stance {
                mix(&mut h, u64::from(*id));
                mix(&mut h, *stance as u64);
            }
        }
        mix(&mut h, u64::from(self.rng.state()));
        digest::add(&mut h, &(&self.pending, &self.zones, &self.reveals));
        // Everything else that steers later ticks, so a divergence there is
        // caught on the tick it happens instead of when it reaches positions.
        digest::add(&mut h, &(&self.drops, &self.vp, &self.finale, &self.downed, &self.rubble, &self.civ, &self.wrecks, &self.trenches, &self.rounds, &self.round_seq));
        for bot in self.bots.values() {
            digest::add(&mut h, bot);
        }
        for p in &self.people {
            for v in [u64::from(p.id), p.x as u64, p.z as u64, u64::from(p.wait), p.run_until, p.held_until] {
                mix(&mut h, v);
            }
        }
        mix(&mut h, self.half_extent_milli as u64);
        mix(&mut h, self.players.len() as u64);
        mix(&mut h, self.next_id as u64);
        if let Some(map) = &self.map {
            mix_text(&mut h, &map.id);
            mix(&mut h, u64::from(map.seed));
            mix(&mut h, map.symmetry as u64);
            mix(&mut h, map.starts.len() as u64);
            for point in &map.starts {
                mix(&mut h, point.x.to_bits());
                mix(&mut h, point.z.to_bits());
            }
        }
        for p in &self.players {
            mix(&mut h, p.credits as u64);
            mix(&mut h, u64::from(p.team));
            mix(&mut h, p.faction as u64);
            mix(&mut h, u64::from(p.defeated));
            mix(&mut h, u64::from(p.exposed));
            mix(&mut h, p.power as u64);
            mix(&mut h, p.power_use as u64);
            mix(&mut h, u64::from(p.low_power));
            mix_text(&mut h, &p.general);
            mix(&mut h, p.captive_until);
            mix(&mut h, p.xp as u64);
            mix(&mut h, u64::from(p.rank));
            for s in &p.powers {
                mix_text(&mut h, &s.id);
                mix(&mut h, u64::from(s.left));
            }
            for id in &p.upgrades {
                mix_text(&mut h, id);
            }
            digest::add(&mut h, &(&p.choice, &p.choice_until, &p.strain, &p.upkeep, &p.logi, &p.alert, &p.bot));
            if p.stock > 0 || p.dug > 0 {
                digest::add(&mut h, &(p.stock, p.dug));
            }
            if !p.auto_troops.is_empty() {
                digest::add(&mut h, &p.auto_troops);
            }
            for (id, n) in &p.built {
                mix_text(&mut h, id);
                mix(&mut h, u64::from(*n));
            }
            for (id, complete) in &p.researched_powers {
                mix_text(&mut h, id);
                mix(&mut h, u64::from(*complete));
            }
        }
        if let Some(t) = &self.terrain {
            mix(&mut h, u64::from(t.revision));
            mix(&mut h, t.fallen.len() as u64);
            if !t.lay.hollows.is_empty() {
                digest::add(&mut h, &t.lay.hollows);
            }
        }
        if !self.fleets.is_empty() {
            digest::add(&mut h, &self.fleets);
        }
        for r in &self.raids {
            digest::add(&mut h, r);
        }
        for p in &self.patrols {
            digest::add(&mut h, p);
        }
        if self.edges != edges::Edges::default() {
            digest::add(&mut h, &self.edges);
        }
        if self.theater.on {
            digest::add(&mut h, &self.theater);
        }
        if self.waters != waters::Waters::default() {
            digest::add(&mut h, &self.waters);
        }
        for b in &self.bridges {
            mix(&mut h, b.hp as u64);
            mix(&mut h, b.paid as u64);
            mix(&mut h, u64::from(b.down));
        }
        mix(&mut h, self.entities.len() as u64);
        for e in self.entities.values() {
            for v in [
                e.id as u64,
                e.owner as u64,
                e.x as u64,
                e.z as u64,
                e.hp as u64,
                e.cooldown as u64,
                u64::from(e.emp_ticks),
                u64::from(e.burn_ticks),
                e.burn_damage as u64,
                e.movement_remainder as u64,
                e.path_index as u64,
                u64::from(e.path_retry),
            ] {
                mix(&mut h, v);
            }
            if let Some((x, z, limit)) = e.leash {
                mix(&mut h, x as u64);
                mix(&mut h, z as u64);
                mix(&mut h, limit as u64);
            }
            digest::add(&mut h, &e.resume);
            mix(&mut h, e.still_since);
            mix(&mut h, e.fired_at.map_or(u64::MAX, |t| t));
            mix(&mut h, e.era_ready);
            mix(&mut h, e.inside.map_or(u64::MAX, u64::from));
            mix(&mut h, u64::from(e.fire_from));
            mix(&mut h, e.jam_until);
            mix(&mut h, u64::from(e.vet) << 32 | u64::from(e.xp));
            mix(&mut h, u64::from(e.parked));
            mix(&mut h, e.home.map_or(u64::MAX, |(b, i)| u64::from(b) << 8 | u64::from(i)));
            mix(&mut h, u64::from(e.ammo) << 8 | u64::from(e.max_ammo));
            mix(&mut h, u64::from(e.rearm));
            mix(&mut h, u64::from(e.loiter));
            mix(&mut h, u64::from(e.dig.secs) << 32 | u64::from(e.wing.0 as u16) << 16 | u64::from(e.wing.1 as u16));
            digest::add(&mut h, &(&e.egress, &e.orbit));
            // Covert state and spy-balloon timers steer later ticks too.
            if e.tac.covert != covert::Covert::default() {
                digest::add(&mut h, &e.tac.covert);
            }
            mix(&mut h, e.tac.spy_ready);
            mix(&mut h, u64::from(e.tac.lock) | u64::from(e.tac.patrol) << 1 ^ (e.tac.march as u64) << 33);
            for v in [
                u64::from(e.kills),
                e.slow_until,
                e.dodge_at,
                e.aps_ready,
                e.hit_at,
                e.grade_milli as u64,
                u64::from(e.sweep_work),
                u64::from(e.hive_t),
                e.sortie_at,
                u64::from(e.drop_timer),
                e.revive_at,
                e.civ_sight as u64,
                e.pd_ready,
                u64::from(e.pd_mag),
                e.hpm_ready,
                e.cb_until,
                u64::from(e.stuck),
                u64::from(e.stuck_tries),
                u64::from(e.wired) | u64::from(e.bagged) << 1 | u64::from(e.stall) << 2 | u64::from(e.fixing) << 3 | u64::from(e.dark) << 4,
            ] {
                mix(&mut h, v);
            }
            digest::add(&mut h, &(&e.stuck_from, &e.pending_move, &e.rally, &e.kit, &e.sweep, &e.mission, &e.cargo_run, &e.rest, &e.dig, &e.tac, &e.sea, &e.perks, &e.home));
            if let Some(r) = &e.research {
                mix_text(&mut h, &r.id);
                mix(&mut h, u64::from(r.ticks_left));
            }
            for (team, until) in &e.detected {
                mix(&mut h, u64::from(*team));
                mix(&mut h, *until);
            }
            mix_spec(&mut h, &e.spec);
            // Orders affect all future transitions, so they are part of the
            // replay fingerprint even when two entities share a position.
            match &e.order {
                Order::Idle => mix(&mut h, 0),
                Order::Move { x, z } => {
                    mix(&mut h, 1);
                    mix(&mut h, *x as u64);
                    mix(&mut h, *z as u64);
                }
                Order::Attack { target } => {
                    mix(&mut h, 2);
                    mix(&mut h, *target as u64);
                }
                Order::AttackMove { x, z } => {
                    mix(&mut h, 3);
                    mix(&mut h, *x as u64);
                    mix(&mut h, *z as u64);
                }
                Order::Guard { x, z, radius } => {
                    mix(&mut h, 4);
                    mix(&mut h, *x as u64);
                    mix(&mut h, *z as u64);
                    mix(&mut h, *radius as u64);
                }
                Order::Capture { objective } => {
                    mix(&mut h, 5);
                    mix(&mut h, u64::from(*objective));
                }
                Order::Build { target } => {
                    mix(&mut h, 6);
                    mix(&mut h, u64::from(*target));
                }
                Order::Haul {
                    pile,
                    phase,
                    ticks_left,
                } => {
                    mix(&mut h, 7);
                    mix(&mut h, pile.map_or(u64::MAX, u64::from));
                    mix(&mut h, *phase as u64);
                    mix(&mut h, u64::from(*ticks_left));
                }
                Order::Enter { target } => {
                    mix(&mut h, 8);
                    mix(&mut h, u64::from(*target));
                }
                Order::Clear { x, z } => {
                    mix(&mut h, 9);
                    mix(&mut h, *x as u64);
                    mix(&mut h, *z as u64);
                }
                Order::Bridge { bridge, repair } => {
                    mix(&mut h, 10);
                    mix(&mut h, u64::from(*bridge));
                    mix(&mut h, u64::from(*repair));
                }
                Order::FireAt { x, z } => {
                    mix(&mut h, 11);
                    mix(&mut h, *x as u64);
                    mix(&mut h, *z as u64);
                }
            }
            mix(&mut h, e.kind as u64);
            mix(&mut h, u64::from(e.facing));
            mix(&mut h, e.cargo as u64);
            mix(&mut h, e.cargo_capacity as u64);
            if let Some(id) = &e.catalog_id {
                mix(&mut h, 1);
                mix_text(&mut h, id);
            } else {
                mix(&mut h, 0);
            }
            if let Some(target) = e.path_target {
                mix(&mut h, 1);
                mix(&mut h, target.0 as u64);
                mix(&mut h, target.1 as u64);
            } else {
                mix(&mut h, 0);
            }
            mix(&mut h, e.path.len() as u64);
            for (x, z) in &e.path {
                mix(&mut h, *x as u64);
                mix(&mut h, *z as u64);
            }
            if let Some(c) = &e.construction {
                mix(&mut h, 1);
                mix(&mut h, u64::from(c.ticks_done));
                mix(&mut h, u64::from(c.ticks_required));
                mix(&mut h, c.cost_paid as u64);
                mix(&mut h, u64::from(c.rough));
            } else {
                mix(&mut h, 0);
            }
            mix(&mut h, e.production.len() as u64);
            for item in &e.production {
                mix_text(&mut h, &item.unit_id);
                mix_spec(&mut h, &item.spec);
                mix(&mut h, u64::from(item.ticks_remaining));
                mix(&mut h, u64::from(item.ticks_total));
                mix(&mut h, item.cost_paid as u64);
            }
        }
        mix(&mut h, self.objectives.len() as u64);
        for site in &self.objectives {
            mix(&mut h, u64::from(site.id));
            mix(&mut h, site.kind as u64);
            mix(&mut h, site.x as u64);
            mix(&mut h, site.z as u64);
            mix(&mut h, site.radius as u64);
            mix(&mut h, u64::from(site.capture_ticks));
            mix(&mut h, u64::from(site.capture_ticks_required));
            mix(&mut h, site.income as u64);
            mix(&mut h, site.owner.map_or(u64::MAX, |p| p as u64));
            mix(&mut h, u64::from(site.income_ticks));
            mix(&mut h, u64::from(site.timer) << 32 | u64::from(site.flights));
            mix(&mut h, site.gun.map_or(u64::MAX, u64::from));
            mix(&mut h, (site.rich as u64) << 8 | u64::from(site.facing));
            if let Some(gun) = &site.guns {
                digest::add(&mut h, gun);
            }
        }
        if !self.pads.is_empty() {
            digest::add(&mut h, &(&self.pads, &self.lifts));
        }
        mix(&mut h, self.piles.len() as u64);
        for pile in &self.piles {
            mix(&mut h, u64::from(pile.id));
            mix(&mut h, pile.x as u64);
            mix(&mut h, pile.z as u64);
            mix(&mut h, pile.amount as u64);
        }
        h
    }
}

/// Which map start each player takes: the asked-for ones first, then the
/// lowest free start for everyone else. Two players on one start, or a
/// start past the 16-player limit, is an error.
/// Unit vector from a building at (x, z) toward the middle of the map: the
/// side its units come out of. +z for one at the centre.
pub(crate) fn front_dir(x: i32, z: i32) -> (f64, f64) {
    let (dx, dz) = (-f64::from(x), -f64::from(z));
    let len = exact_hypot(dx, dz);
    if len < 1.0 {
        (0.0, 1.0)
    } else {
        (dx / len, dz / len)
    }
}

pub(crate) fn assign_starts(players: usize, spots: &[Option<usize>]) -> Result<Vec<usize>, GameError> {
    let asked: Vec<Option<usize>> = (0..players).map(|i| spots.get(i).copied().flatten()).collect();
    let mut taken = std::collections::BTreeSet::new();
    for &s in asked.iter().flatten() {
        if s >= 16 || !taken.insert(s) {
            return Err(GameError::TooManyPlayersForMap);
        }
    }
    let mut next = 0usize;
    Ok(asked
        .iter()
        .map(|a| {
            a.unwrap_or_else(|| {
                while taken.contains(&next) {
                    next += 1;
                }
                taken.insert(next);
                next
            })
        })
        .collect())
}

fn expanded_starts(
    authored: &[crate::data::MapPoint],
    count: usize,
    terrain: &crate::terrain::TerrainMap,
) -> Result<Vec<crate::data::MapPoint>, GameError> {
    let mut starts = authored.to_vec();
    if count <= starts.len() {
        return Ok(starts);
    }
    let mut candidate_index = 0usize;
    while starts.len() < count {
        let mut best: Option<(i64, crate::data::MapPoint)> = None;
        for i in candidate_index..candidate_index + 4096 {
            // Integer-only candidate scrambling keeps added player starts
            // identical across x86 and ARM without relying on libm trig.
            let i = i as u64;
            let n = terrain.n as u64;
            let cells = n * n;
            let cell = ((i * 2_654_435_761 + 2_246_822_519) % cells) as usize;
            let z_cell =
                ((i * i * 3_266_489_917 + i * 668_265_263 + 3_747_610_393) % cells) as usize;
            let (cx, cz) = ((cell % terrain.n) as i32, (z_cell % terrain.n) as i32);
            let (candidate_x, candidate_z) = terrain.cell_center(cx, cz);
            let (x, z) = (snap_map_coord(candidate_x), snap_map_coord(candidate_z));
            let (hq_cx, hq_cz) = terrain.world_cell(x, z);
            let footprint_walkable = (-4..=4)
                .all(|dz| (-4..=4).all(|dx| terrain.walkable_cell(hq_cx + dx, hq_cz + dz, false)));
            let point = crate::data::MapPoint {
                x: f64::from(x) / 1000.0,
                z: f64::from(z) / 1000.0,
            };
            let clearance = starts
                .iter()
                .map(|s| {
                    let dx = i64::from(x) - (s.x * 1000.0).round() as i64;
                    let dz = i64::from(z) - (s.z * 1000.0).round() as i64;
                    dx * dx + dz * dz
                })
                .fold(i64::MAX, i64::min);
            if footprint_walkable
                && clearance >= 24_000_i64 * 24_000_i64
                && best.as_ref().is_none_or(|(score, _)| clearance > *score)
            {
                best = Some((clearance, point));
            }
        }
        let Some((_, point)) = best else {
            return Err(GameError::InvalidMapTerrain);
        };
        starts.push(point);
        candidate_index += 4096;
    }
    starts.truncate(count);
    Ok(starts)
}

#[derive(Clone, Copy)]
enum HaulEvent {
    Load { pile: u32, amount: i32 },
    Pay { owner: usize, amount: i32, at: (i32, i32) },
}

fn distance_sq(x1: i32, z1: i32, x2: i32, z2: i32) -> i64 {
    let dx = i64::from(x1) - i64::from(x2);
    let dz = i64::from(z1) - i64::from(z2);
    dx * dx + dz * dz
}

pub(crate) fn catalog_unit_capacity(id: Option<&str>) -> i32 {
    let Some(def) = id.and_then(|id| crate::data::GameCatalog::embedded().unit(id)) else {
        return 0;
    };
    if def["role"].as_str() != Some("hauler") {
        return 0;
    }
    def["cap"].as_f64().map_or(0, |v| v.round() as i32)
}

fn damage_multiplier_milli(kind: DamageKind, target: UnitClass) -> i32 {
    static TABLE: std::sync::OnceLock<[[i32; 5]; 14]> = std::sync::OnceLock::new();
    use {DamageKind as K, UnitClass as C};
    let table = TABLE.get_or_init(|| {
        let mut t = [[0; 5]; 14];
        for k in [K::None, K::Bullet, K::Autocannon, K::Cannon, K::Missile, K::Sam, K::Arty, K::Rocket, K::Bomb, K::Kamikaze, K::Laser, K::Thermo, K::Emp, K::Charge] {
            for c in [C::Infantry, C::LightVehicle, C::HeavyVehicle, C::Aircraft, C::Building] {
                t[k as usize][c as usize] = catalog_multiplier(k, c);
            }
        }
        t
    });
    table[kind as usize][target as usize]
}

fn catalog_multiplier(kind: DamageKind, target: UnitClass) -> i32 {
    let Some(weapon) = kind.catalog_key() else {
        return 0;
    };
    let armor = match target {
        UnitClass::Infantry => "inf",
        UnitClass::LightVehicle => "light",
        UnitClass::HeavyVehicle => "heavy",
        UnitClass::Aircraft => "air",
        UnitClass::Building => "bld",
    };
    crate::data::GameCatalog::embedded()
        .raw()
        .get("constants")
        .and_then(|v| v.get("DMG"))
        .and_then(|v| v.get(weapon))
        .and_then(|v| v.get(armor))
        .and_then(serde_json::Value::as_f64)
        .map_or(0, |factor| (factor * 1000.0).round() as i32)
}

fn move_toward(e: &mut Entity, x: i32, z: i32) {
    let arrived = advance_step(e, x, z);
    if arrived && matches!(e.order, Order::Move { .. } | Order::AttackMove { .. }) {
        if e.tac.hold_face != (0, 0) {
            e.tac.face = e.tac.hold_face;
        }
        e.order = Order::Idle;
        e.path.clear();
        e.path_index = 0;
        e.path_target = None;
    }
}

/// Advance toward one waypoint without changing the active order.
fn advance_step(e: &mut Entity, x: i32, z: i32) -> bool {
    if e.spec.class == UnitClass::Aircraft && !e.parked && aircraft::is_fixed_wing(e) {
        return aircraft::wing_step(e, x, z, false);
    }
    let dx = i64::from(x) - i64::from(e.x);
    let dz = i64::from(z) - i64::from(e.z);
    let length = isqrt((dx * dx + dz * dz) as u64) as i64;
    let mut speed = if e.wired { e.spec.speed_milli * 2 / 5 } else { e.spec.speed_milli };
    if e.tac.patrol != 0 && e.tac.march > 0 && matches!(e.order, Order::AttackMove { .. }) {
        speed = speed.min(e.tac.march);
    }
    if e.tac.scooting {
        speed = speed * 7 / 5;
    }
    if e.tac.swimming {
        speed = speed * 13 / 20;
    } else if e.tac.mire > 0 {
        speed = speed * i32::from(e.tac.mire) / 100;
    }
    if e.tac.covert.disguised {
        speed = speed.min(covert::disguise_speed());
    }
    let speed = craft::pace(e, edges::armor::pace(e, speed));
    let speed = (i64::from(speed) * elevation::speed_milli(e.grade_milli) / 1000) as i32;
    if length > 0 {
        e.tac.face = ((dx * 1000 / length) as i16, (dz * 1000 / length) as i16);
    }
    let speed_numerator = u64::from(speed.max(0) as u32) + u64::from(e.movement_remainder);
    let max_step = (speed_numerator / u64::from(TICKS_PER_SECOND)) as i64;
    e.movement_remainder = (speed_numerator % u64::from(TICKS_PER_SECOND)) as u32;
    if length == 0 {
        return true;
    }
    if max_step == 0 {
        return false;
    }
    if length <= max_step {
        e.x = x;
        e.z = z;
        true
    } else {
        e.x = (i64::from(e.x) + dx * max_step / length) as i32;
        e.z = (i64::from(e.z) + dz * max_step / length) as i32;
        false
    }
}

/// Tanks, IFVs, self-propelled guns and armed cars and trucks can shoot on the move.
fn turreted(e: &Entity) -> bool {
    abilities::unit_def(e).is_some_and(|d| match d["mk"].as_str() {
        Some("tank" | "ifv" | "spg") => true,
        Some("car" | "truck") => d["w"].is_object(),
        _ => false,
    })
}

fn move_unit(
    entity: &mut Entity,
    x: i32,
    z: i32,
    terrain: Option<&crate::terrain::TerrainMap>,
    snapshot: &BuildingGrid,
) {
    if edges::fires::stays(entity) {
        return;
    }
    let Some(terrain) = terrain else {
        entity.path_retry = 0;
        entity.grade_milli = 0;
        move_toward(entity, x, z);
        return;
    };
    if matches!(entity.spec.class, UnitClass::Aircraft) {
        entity.grade_milli = 0;
        entity.path.clear();
        entity.path_target = None;
        entity.path_retry = 0;
        move_toward(entity, x, z);
        return;
    }
    if naval::is_naval(entity) {
        naval::move_ship(entity, x, z, terrain);
        return;
    }
    let foot = commandos::foot_of(entity);
    if foot == Foot::Fins {
        let (cx, cz) = terrain.world_cell(entity.x, entity.z);
        entity.tac.swimming = terrain.water_cell(cx, cz);
    }
    entity.tac.mire = waters::mire(entity, terrain, foot);
    let need = path_clearance(entity);
    if ground_line_clear(
        terrain, snapshot, need, entity.x, entity.z, x, z, foot,
    ) {
        entity.path.clear();
        entity.path_index = 0;
        entity.path_target = None;
        entity.path_retry = 0;
        entity.grade_milli = elevation::grade_milli(terrain, entity.x, entity.z, x, z);
        move_toward(entity, x, z);
        return;
    }

    let goal_cell = terrain.world_cell(x, z);
    let next_blocked = entity.path.get(entity.path_index).is_some_and(|(wx, wz)| {
        let (cx, cz) = terrain.world_cell(*wx, *wz);
        !walkable_with_buildings(terrain, snapshot, need, cx, cz, foot)
    });
    let spent = SEARCH_LEFT.get() <= 0;
    if spent && (next_blocked || entity.path.is_empty()) {
        return;
    }
    let here = terrain.world_cell(entity.x, entity.z);
    if (!still_leads(entity.path_target, goal_cell, here) && !spent) || next_blocked {
        entity.path = find_path(
            terrain,
            snapshot,
            need,
            (entity.x, entity.z),
            (x, z),
            foot,
        );
        entity.path_index = 0;
        entity.path_target = Some(goal_cell);
        entity.path_retry = if entity.path.is_empty() { 30 } else { 0 };
    } else if entity.path.is_empty() {
        if entity.path_retry > 0 {
            entity.path_retry -= 1;
            return;
        }
        entity.path = find_path(
            terrain,
            snapshot,
            need,
            (entity.x, entity.z),
            (x, z),
            foot,
        );
        entity.path_index = 0;
        entity.path_target = Some(goal_cell);
        entity.path_retry = if entity.path.is_empty() { 30 } else { 0 };
    }
    if let Some(&(wx, wz)) = entity.path.get(entity.path_index) {
        let last = entity.path_index + 1 >= entity.path.len();
        entity.grade_milli = elevation::grade_milli(terrain, entity.x, entity.z, wx, wz);
        if advance_step(entity, wx, wz) {
            entity.path_index += 1;
        } else if !last && distance_sq(entity.x, entity.z, wx, wz) < 1600_i64.pow(2) {
            // Corners need not be hit exactly: pushed aside by a neighbour,
            // a unit carries on to the next one instead of circling back.
            entity.path_index += 1;
        }
    } else if !entity.path.is_empty() {
        // Ran off the end of a partial path short of the goal: look again
        // in a second.
        entity.path.clear();
        entity.path_index = 0;
        entity.path_retry = 30;
    }
}

/// Whether a way found to `aim` still does although the goal is elsewhere now:
/// it moved by little for how far there is to go. Whoever chases something
/// that moves would look for a new way every other tick otherwise.
fn still_leads(aim: Option<(i32, i32)>, goal: (i32, i32), here: (i32, i32)) -> bool {
    aim.is_some_and(|a| a == goal || path_heuristic(a, goal) * 10 < path_heuristic(here, goal))
}

/// [`elevation::approach`] over ground this unit can walk.
fn over_the_edge(
    terrain: Option<&crate::terrain::TerrainMap>,
    blocked: &BuildingGrid,
    e: &Entity,
    target: &Entity,
    base: f64,
    reach: i32,
) -> Option<((i32, i32), bool)> {
    let t = terrain?;
    let (need, foot) = (path_clearance(e), commandos::foot_of(e));
    elevation::approach(terrain, e, target, base, reach, |cx, cz| {
        walkable_with_buildings(t, blocked, need, cx, cz, foot)
    })
}

fn ground_line_clear(
    terrain: &crate::terrain::TerrainMap,
    entities: &BuildingGrid,
    need: i64,
    x0: i32,
    z0: i32,
    x1: i32,
    z1: i32,
    foot: Foot,
) -> bool {
    let dx = i64::from(x1) - i64::from(x0);
    let dz = i64::from(z1) - i64::from(z0);
    let length = isqrt((dx * dx + dz * dz) as u64) as i64;
    let samples = (length / 900).max(1);
    // Every eighth first: what is in the way is soon found.
    for i in [1, 5, 3, 7, 2, 6, 4, 8].into_iter().flat_map(|from| (from..=samples).step_by(8)) {
        let x = (i64::from(x0) + dx * i / samples) as i32;
        let z = (i64::from(z0) + dz * i / samples) as i32;
        let (cx, cz) = terrain.world_cell(x, z);
        if !walkable_with_buildings(terrain, entities, need, cx, cz, foot) {
            return false;
        }
    }
    terrain.line_clear(x0, z0, x1, z1, foot)
}

fn walkable_with_buildings(
    terrain: &crate::terrain::TerrainMap,
    buildings: &BuildingGrid,
    need: i64,
    cx: i32,
    cz: i32,
    foot: Foot,
) -> bool {
    terrain.walkable_cell(cx, cz, foot) && !buildings.blocked_for(cx, cz, need)
}

/// Cells whose centre lies inside a building footprint or the walls of a
/// site, so path searches do not rescan every building for every cell they
/// visit. Kept until a building comes, goes or moves.
pub(crate) struct BuildingGrid {
    /// Which grid this is: another number, another set of buildings.
    serial: u64,
    /// 0 for everybody's, more for those who see some buildings as ground.
    slot: usize,
    n: usize,
    cells: Vec<bool>,
    /// Distance from each cell's centre to the nearest wall, milli-units
    /// (capped), so a path only uses gaps the mover's body fits through.
    gap: Vec<u16>,
}

/// Least clearance vehicles keep from walls when they plan a path, and the
/// farthest from a wall the grid measures, milli-units.
const VEHICLE_CLEARANCE: i64 = 1600;
const GAP_REACH: i64 = 4500;

/// Clearance from walls a unit's paths keep: its body, as buildings push
/// it out (`keep_off_buildings`), and a little room to steer.
fn path_clearance(e: &Entity) -> i64 {
    if e.spec.class == UnitClass::Infantry {
        500
    } else {
        (motion::radius(e) * 85 / 100 + 300).clamp(VEHICLE_CLEARANCE, GAP_REACH - 100)
    }
}

impl BuildingGrid {
    fn new(
        terrain: Option<&crate::terrain::TerrainMap>,
        entities: &Entities,
    ) -> std::rc::Rc<Self> {
        Self::kept(0, terrain, entities.values())
    }

    /// The last grid of each slot stays.
    fn kept<'a>(slot: usize, terrain: Option<&crate::terrain::TerrainMap>, entities: impl Iterator<Item = &'a Entity>) -> std::rc::Rc<Self> {
        let size = terrain.map_or((0, 0), |t| (t.n, t.half_extent_milli));
        let walls = terrain.map_or(&[][..], |t| &t.walls);
        let prints: Vec<_> = entities.filter_map(footprint::of).chain(walls.iter().copied()).collect();
        LAST_GRID.with(|last| {
            let mut last = last.borrow_mut();
            if let Some((of, stood, grid)) = last.get(&slot) {
                if *of == size && *stood == prints {
                    return grid.clone();
                }
            }
            let serial = last.get(&slot).map_or(1, |l| l.2.serial + 1);
            let known = last.get(&slot).filter(|l| l.0 == size);
            let grid = std::rc::Rc::new(terrain.map_or(
                Self { serial, slot, n: 0, cells: Vec::new(), gap: Vec::new() },
                |t| match known.and_then(|(_, stood, grid)| grid.after(t, stood, &prints)) {
                    Some(grid) => Self { serial, ..grid },
                    None => Self { slot, ..Self::measure(serial, t, &prints) },
                },
            ));
            last.insert(slot, (size, prints, grid.clone()));
            grid
        })
    }

    fn measure(serial: u64, terrain: &crate::terrain::TerrainMap, prints: &[footprint::Footprint]) -> Self {
        let n = terrain.n;
        let mut grid = Self { serial, slot: 0, n, cells: vec![false; n * n], gap: vec![u16::MAX; n * n] };
        for f in prints {
            grid.draw(terrain, f, Self::around(terrain, f));
        }
        grid
    }

    /// The same grid once some buildings came or went, unless it is quicker
    /// to start over: only the ground round those is measured again.
    fn after(&self, terrain: &crate::terrain::TerrainMap, stood: &[footprint::Footprint], prints: &[footprint::Footprint]) -> Option<Self> {
        let key = |f: &footprint::Footprint| (f.x, f.z, f.half, f.deep, f.facing);
        let sorted = |of: &[footprint::Footprint]| {
            let mut of: Vec<_> = of.iter().map(key).collect();
            of.sort_unstable();
            of
        };
        let (old, new) = (sorted(stood), sorted(prints));
        let differs = |f: &footprint::Footprint| old.binary_search(&key(f)).is_ok() != new.binary_search(&key(f)).is_ok();
        let changed: Vec<_> = stood.iter().chain(prints).filter(|f| differs(f)).map(|f| Self::around(terrain, f)).collect();
        if changed.len() * 4 > prints.len() {
            return None;
        }
        let mut grid = Self { serial: self.serial, slot: self.slot, n: self.n, cells: self.cells.clone(), gap: self.gap.clone() };
        for &(x0, z0, x1, z1) in &changed {
            for cz in z0..z1 {
                let row = cz as usize * self.n;
                grid.cells[row + x0 as usize..row + x1 as usize].fill(false);
                grid.gap[row + x0 as usize..row + x1 as usize].fill(u16::MAX);
            }
            for f in prints {
                let at = Self::around(terrain, f);
                grid.draw(terrain, f, (at.0.max(x0), at.1.max(z0), at.2.min(x1), at.3.min(z1)));
            }
        }
        Some(grid)
    }

    /// The cells a footprint has a say in, from the first to before the last.
    fn around(terrain: &crate::terrain::TerrainMap, f: &footprint::Footprint) -> (i32, i32, i32, i32) {
        let n = terrain.n as i32;
        let reach = (f.extent() + GAP_REACH) as i32;
        let (x0, z0) = terrain.world_cell(f.x - reach, f.z - reach);
        let (x1, z1) = terrain.world_cell(f.x + reach, f.z + reach);
        let (x0, z0) = (x0.clamp(0, n), z0.clamp(0, n));
        (x0, z0, (x1 + 1).clamp(x0, n), (z1 + 1).clamp(z0, n))
    }

    fn draw(&mut self, terrain: &crate::terrain::TerrainMap, f: &footprint::Footprint, (x0, z0, x1, z1): (i32, i32, i32, i32)) {
        for cz in z0..z1 {
            for cx in x0..x1 {
                let (wx, wz) = terrain.cell_center(cx, cz);
                let d = f.gap(wx, wz);
                if d < GAP_REACH {
                    let at = cz as usize * self.n + cx as usize;
                    self.gap[at] = self.gap[at].min(d as u16);
                    // Half a metre of clearance round the walls, so paths keep a
                    // vehicle's body off them, not just its centre.
                    if d < 500 {
                        self.cells[at] = true;
                    }
                }
            }
        }
    }

    fn blocked_for(&self, cx: i32, cz: i32, need: i64) -> bool {
        cx >= 0
            && cz >= 0
            && (cx as usize) < self.n
            && (cz as usize) < self.n
            && i64::from(self.gap[cz as usize * self.n + cx as usize]) < need
    }

    fn blocked(&self, cx: i32, cz: i32) -> bool {
        cx >= 0
            && cz >= 0
            && (cx as usize) < self.n
            && (cz as usize) < self.n
            && self.cells[cz as usize * self.n + cx as usize]
    }
}

/// Reusable A* buffers: generation stamps mean nothing is cleared between
/// searches, and nothing is allocated once the map size is known.
#[derive(Default)]
struct PathScratch {
    /// By cell, with a closed rim one cell wide round the map.
    cells: Vec<Visit>,
    open: BinaryHeap<Reverse<(u64, u32)>>,
    /// The same for ships.
    sea: BinaryHeap<Reverse<u64>>,
    generation: u32,
}

#[derive(Clone, Copy, Default)]
struct Visit {
    stamp: u32,
    cost: u32,
    parent: u32,
}

impl PathScratch {
    /// Room for `count` cells, and the stamp of the new search.
    fn begin(&mut self, count: usize) -> u32 {
        self.open.clear();
        self.sea.clear();
        self.generation = self.generation.wrapping_add(1);
        if self.cells.len() != count || self.generation == 0 {
            self.cells = vec![Visit::default(); count];
            self.generation = 1;
        }
        self.generation
    }
}

thread_local! {
    #[allow(clippy::type_complexity)]
    static LAST_GRID: std::cell::RefCell<BTreeMap<usize, ((usize, i32), Vec<footprint::Footprint>, std::rc::Rc<BuildingGrid>)>> = const { std::cell::RefCell::new(BTreeMap::new()) };
    static PATH_SCRATCH: std::cell::RefCell<PathScratch> = std::cell::RefCell::new(PathScratch::default());
    /// What this tick may still spend on looking for ways. Set anew at the
    /// start of every step, so it is the same on every machine.
    static SEARCH_LEFT: std::cell::Cell<i64> = const { std::cell::Cell::new(SEARCH_BUDGET) };
}

/// Cells looked at for ways in one tick. A big army sent off at once finds
/// its ways over a few ticks instead of holding up one of them.
const SEARCH_BUDGET: i64 = 25_000;

fn find_path(
    terrain: &crate::terrain::TerrainMap,
    entities: &BuildingGrid,
    need: i64,
    start: (i32, i32),
    target: (i32, i32),
    foot: Foot,
) -> Vec<(i32, i32)> {
    let (a, b) = (terrain.world_cell(start.0, start.1), terrain.world_cell(target.0, target.1));
    // Across water or behind walls: as near as the ground allows.
    let (b, target) = match ways::ashore(terrain, entities, a, b, foot) {
        Some(q) => (q, terrain.cell_center(q.0, q.1)),
        None => (b, target),
    };
    if path_heuristic(a, b) <= ways::FAR {
        let (path, whole) = search_path(terrain, entities, need, start, target, foot, None);
        if whole {
            return path;
        }
    }
    // A long way round water or through a city: let the lie of the land lead.
    let way = ways::to(terrain, entities, a, b, foot);
    SEARCH_LEFT.set(SEARCH_LEFT.get() - ways::price(entities, foot, a, b, way.as_ref()));
    search_path(terrain, entities, need, start, target, foot, way.as_ref()).0
}

/// The search itself, and whether it came to an end: reached the goal, or
/// looked everywhere it could go.
fn search_path(
    terrain: &crate::terrain::TerrainMap,
    entities: &BuildingGrid,
    need: i64,
    start: (i32, i32),
    target: (i32, i32),
    foot: Foot,
    way: Option<&ways::Lead>,
) -> (Vec<(i32, i32)>, bool) {
    let (scx, scz) = terrain.world_cell(start.0, start.1);
    let (tcx, tcz) = terrain.world_cell(target.0, target.1);
    let nearest = |cx: i32, cz: i32, radius: i32| -> Option<(i32, i32)> {
        if walkable_with_buildings(terrain, entities, need, cx, cz, foot) {
            return Some((cx, cz));
        }
        for r in 1..=radius {
            let mut best: Option<(i64, (i32, i32))> = None;
            for dz in -r..=r {
                for dx in -r..=r {
                    if dx.abs().max(dz.abs()) != r {
                        continue;
                    }
                    let q = (cx + dx, cz + dz);
                    if walkable_with_buildings(terrain, entities, need, q.0, q.1, foot) {
                        // Closest by straight-line distance, not scan order.
                        let d = i64::from(dx * dx + dz * dz);
                        if best.is_none_or(|(bd, _)| d < bd) {
                            best = Some((d, q));
                        }
                    }
                }
            }
            if let Some((_, q)) = best {
                return Some(q);
            }
        }
        None
    };
    let Some(start) = nearest(scx, scz, 8) else {
        return (Vec::new(), true);
    };
    let Some(goal) = nearest(tcx, tcz, 14) else {
        return (Vec::new(), true);
    };
    // What is still to go. A cell too tight for the lead counts on from the
    // one before it.
    let guess = |c: (i32, i32), before: u64| path_heuristic(c, goal).max(way.map_or(0, |w| w.left(c).unwrap_or(before)));
    let most = if way.is_some() { 16_000 } else { 4_000 };
    let w = terrain.n + 2;
    let index = |x: i32, z: i32| (z as usize + 1) * w + x as usize + 1;
    let coords = |i: usize| ((i % w) as i32 - 1, (i / w) as i32 - 1);
    let si = index(start.0, start.1);
    let gi = index(goal.0, goal.1);
    if si == gi {
        return (vec![terrain.cell_center(goal.0, goal.1)], true);
    }
    let steps = ways::ground(terrain, entities, need, foot);
    let near = ways::around(w);
    let (cells, found, whole) = PATH_SCRATCH.with(|scratch| {
        let sc = &mut *scratch.borrow_mut();
        let now = sc.begin(w * w);
        let PathScratch { cells, open, .. } = sc;
        // How far it could be in all, then the cell: ties go to the lower one.
        let key = |f: u64, i: usize, cost: u32| Reverse((f << 32 | i as u64, cost));
        cells[si] = Visit { stamp: now, cost: 0, parent: u32::MAX };
        let mut best = si;
        let mut best_h = guess(start, 0);
        open.push(key(best_h, si, 0));
        let mut found = false;
        let mut whole = true;
        let mut expanded = 0usize;
        while let Some(Reverse((top, current_cost))) = open.pop() {
            let current = (top & 0xffff_ffff) as usize;
            if current == gi {
                found = true;
                break;
            }
            // Stale heap entry: a cheaper route here was already expanded.
            if current_cost > cells[current].cost {
                continue;
            }
            let (cx, cz) = coords(current);
            let to_go = (top >> 32) - u64::from(current_cost);
            expanded += 1;
            if expanded > most {
                whole = false;
                break;
            }
            let step = steps[current];
            for (k, &(dx, dz)) in crate::terrain::DIRS.iter().enumerate() {
                if step >> k & 1 == 0 {
                    continue;
                }
                let ni = current.wrapping_add_signed(near[k]);
                // Hugging walls costs extra, so routes keep room to pass.
                let step_cost = if k < 4 { 1000 } else { 1414 } + if steps[ni] & 256 == 0 { 0 } else { 700 };
                let next_cost = current_cost + step_cost;
                let seen = &mut cells[ni];
                if seen.stamp == now && next_cost >= seen.cost {
                    continue;
                }
                *seen = Visit { stamp: now, cost: next_cost, parent: current as u32 };
                let h = guess((cx + dx, cz + dz), to_go + u64::from(step_cost));
                if h < best_h {
                    best = ni;
                    best_h = h;
                }
                open.push(key(u64::from(next_cost) + h, ni, next_cost));
            }
        }
        SEARCH_LEFT.set(SEARCH_LEFT.get() - expanded as i64 - 300);
        let mut cursor = if found { gi } else { best };
        let mut out = vec![cursor];
        while cursor != si {
            let prev = cells[cursor].parent;
            if prev == u32::MAX {
                break;
            }
            cursor = prev as usize;
            out.push(cursor);
        }
        out.reverse();
        (out, found, whole)
    });
    let mut points: Vec<(i32, i32)> = cells
        .into_iter()
        .skip(1)
        .map(|i| {
            let (cx, cz) = coords(i);
            terrain.cell_center(cx, cz)
        })
        .collect();
    if found {
        if let Some(&(lx, lz)) = points.last() {
            if ground_line_clear(
                terrain, entities, need, lx, lz, target.0, target.1, foot,
            ) {
                points.push(target);
            }
        }
    }
    (smooth_path(terrain, entities, need, start_point(terrain, start), points, foot), whole)
}

fn start_point(terrain: &crate::terrain::TerrainMap, cell: (i32, i32)) -> (i32, i32) {
    terrain.cell_center(cell.0, cell.1)
}

/// String-pull a cell path: keep only the corners, dropping every waypoint
/// that can be skipped in a straight, clear line. Units then drive smooth
/// lines instead of zig-zagging through cell centres, and a group does not
/// funnel onto the same row of centres.
fn smooth_path(
    terrain: &crate::terrain::TerrainMap,
    entities: &BuildingGrid,
    need: i64,
    from: (i32, i32),
    points: Vec<(i32, i32)>,
    foot: Foot,
) -> Vec<(i32, i32)> {
    if points.len() < 3 {
        return points;
    }
    let mut out = Vec::with_capacity(points.len() / 3 + 2);
    let mut anchor = from;
    let mut i = 0;
    while i < points.len() {
        // Farthest point within the next 24 still in a clear line.
        let mut j = i;
        let last = (i + 24).min(points.len() - 1);
        for k in (i + 1..=last).rev() {
            if ground_line_clear(
                terrain,
                entities,
                need,
                anchor.0,
                anchor.1,
                points[k].0,
                points[k].1,
                foot,
            ) {
                j = k;
                break;
            }
        }
        out.push(points[j]);
        anchor = points[j];
        i = j + 1;
    }
    out
}

fn path_heuristic(a: (i32, i32), b: (i32, i32)) -> u64 {
    let dx = (a.0 - b.0).unsigned_abs() as u64;
    let dz = (a.1 - b.1).unsigned_abs() as u64;
    let diagonal = dx.min(dz);
    let straight = dx.max(dz) - diagonal;
    straight * 1000 + diagonal * 1414
}

/// cos and sin of a small angle (|a| <= 1 rad) by Taylor series: only
/// + - * /, so every platform gets the same bits.
fn small_cos_sin(a: f64) -> (f64, f64) {
    let a2 = a * a;
    let c = 1.0 - a2 / 2.0 * (1.0 - a2 / 12.0 * (1.0 - a2 / 30.0 * (1.0 - a2 / 56.0)));
    let s = a * (1.0 - a2 / 6.0 * (1.0 - a2 / 20.0 * (1.0 - a2 / 42.0 * (1.0 - a2 / 72.0))));
    (c, s)
}

fn snap_map_coord(value: i32) -> i32 {
    ((f64::from(value) / 2000.0).round() * 2000.0) as i32
}

fn json_truthy(value: &serde_json::Value) -> bool {
    value
        .as_bool()
        .unwrap_or_else(|| value.as_f64().is_some_and(|n| n != 0.0))
}

fn isqrt(n: u64) -> u64 {
    // IEEE square roots are the same everywhere; the steps after it settle the last unit.
    let mut x = ((n as f64).sqrt() as u64).min(u64::from(u32::MAX));
    while x * x > n {
        x -= 1;
    }
    while x < u64::from(u32::MAX) && (x + 1) * (x + 1) <= n {
        x += 1;
    }
    x
}

/// Distance from components using only correctly rounded IEEE operations.
/// `f64::hypot` comes from the platform's C library and may round differently
/// on Windows, macOS and Linux, which would desync mixed LAN games.
#[inline]
pub(crate) fn exact_hypot(a: f64, b: f64) -> f64 {
    (a * a + b * b).sqrt()
}
