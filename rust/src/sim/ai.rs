//! Computer opponent: a port of `aiInit`/`aiStep` in `src/ai.js`.
//!
//! Everything `aiStep` does is here: build orders per faction, power
//! checks, the base layout search (`findSpot`), depot placement next to
//! supply, a second builder inside 90 s, haulers per depot, selling a spare
//! building when broke, weighted army production (`armyW`) with the
//! credit-scaled cap, bandwidth, airfield and drone-escort limits, rally
//! points, attack waves with per-bot first-wave clocks, logistics strain,
//! regrouping and retreat, base defence from the last attack (`pl.alert`)
//! with jets scrambling, calling a wave home when the base is overrun,
//! derrick capture, doctrine picks, firebase upgrades, Coalition kits,
//! support units following the army, autonomous drone zones, Ashfall
//! decoys, charges, rubble rebuilding and tunnels, Meridian pillboxes,
//! bunkers, towers and tank traps, engineer sweeps and field works,
//! garrisoning bunkers and civilian buildings, power marks, upgrades,
//! research, and power targeting including the HARM and Decoy Salvo
//! chains (`bot_generals`). Ships are Rust-only (`naval.rs`).
//!
//! Angles are never computed with `sin`/`cos`/`atan2`, whose results can
//! differ between platforms. Directions come from a fixed table of unit
//! vectors and from normalising with `sqrt`, which IEEE 754 rounds exactly.
use super::footprint::Footprint;
use super::threat::Phase;
use super::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Unit vectors at k * 360/32 degrees.
pub(crate) const DIRS: [(f64, f64); 32] = [
    (1.0, 0.0),
    (0.9807852804032304, 0.19509032201612825),
    (0.9238795325112867, 0.3826834323650898),
    (0.8314696123025452, 0.5555702330196022),
    (0.7071067811865476, 0.7071067811865475),
    (0.5555702330196023, 0.8314696123025452),
    (0.38268343236508984, 0.9238795325112867),
    (0.19509032201612833, 0.9807852804032304),
    (0.0, 1.0),
    (-0.1950903220161282, 0.9807852804032304),
    (-0.3826834323650897, 0.9238795325112867),
    (-0.555570233019602, 0.8314696123025455),
    (-0.7071067811865475, 0.7071067811865476),
    (-0.8314696123025453, 0.5555702330196022),
    (-0.9238795325112867, 0.3826834323650899),
    (-0.9807852804032304, 0.1950903220161286),
    (-1.0, 0.0),
    (-0.9807852804032304, -0.19509032201612836),
    (-0.9238795325112868, -0.38268343236508967),
    (-0.8314696123025455, -0.555570233019602),
    (-0.7071067811865477, -0.7071067811865475),
    (-0.5555702330196022, -0.8314696123025452),
    (-0.38268343236509034, -0.9238795325112865),
    (-0.19509032201612866, -0.9807852804032303),
    (0.0, -1.0),
    (0.1950903220161283, -0.9807852804032304),
    (0.38268343236509, -0.9238795325112866),
    (0.5555702330196018, -0.8314696123025455),
    (0.7071067811865474, -0.7071067811865477),
    (0.8314696123025452, -0.5555702330196022),
    (0.9238795325112865, -0.3826834323650904),
    (0.9807852804032303, -0.19509032201612872),
];

/// How long a bot plans for its share of the map's supply to last, minutes.
const HAUL_MINUTES: i64 = 16;

/// Roles that get a wide berth from each other, and defensive roles that may
/// sit closer. Mirrors `KEY` and `GUN` in `src/ai.js`.
const KEY: &[&str] = &[
    "hq", "power", "depot", "factory", "airfield", "tech", "super", "intel", "heavy", "cyber",
    "market", "wolfbay", "dropzone", "relay", "barracks", "gas", "pit", "uor",
];
fn building_def_by_id(id: &str) -> Option<&'static Value> {
    crate::data::GameCatalog::embedded().building(id)
}

const GUN: &[&str] = &[
    "turret", "aa", "pillbox", "fb_cram", "fb_tow", "fb_radar", "bunker", "tower", "traps", "hillgun",
];

/// What the bot has asked a unit to do, as `e.aiS` in `src/ai.js`.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stance {
    /// Part of an attack wave.
    Attack,
    /// Sent to capture a derrick.
    Capture,
    /// Pulled back to base to recover.
    Fall,
    /// Part of an amphibious landing: aboard a landing craft or put ashore by one.
    Landing,
    /// Out hunting haulers with a few others (`waves.rs`).
    Raid,
    /// At a cliff edge, on the own rim or an overlook (`waves.rs`).
    Hold,
    /// Out to take, hold or retake a site (`holdings.rs`).
    Ground,
}

/// A bot's landing in progress.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Landing {
    pub craft: EntityId,
    pub squad: Vec<EntityId>,
    /// Whether the craft has left for the enemy shore.
    pub sailed: bool,
    /// The site it goes to take, when it is not after a base.
    #[serde(default)]
    pub site: Option<u32>,
    /// Seconds: when this step began.
    pub since: f64,
}

/// A bot with more than this in the bank spends it on whatever helps.
const FLUSH: i32 = 15_000;

/// Per-player bot memory, as `pl.A` in `src/ai.js`. Kept in the game state
/// so that every peer that runs a bot makes the same decisions.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct BotMemory {
    pub build_order: Vec<String>,
    /// This seat's share of the map's supply when the match began.
    #[serde(default)]
    pub supply0: i64,
    /// Saving for a production building it has none of yet.
    #[serde(default)]
    pub save_core: bool,
    /// Buildings the base had no room for, and when to look again.
    #[serde(default)]
    pub no_room: BTreeMap<String, f64>,
    /// Whether each site can be reached on foot, and when to look again:
    /// bridges come down.
    #[serde(default)]
    pub on_foot: BTreeMap<u32, bool>,
    #[serde(default)]
    pub walks_at: f64,
    pub foe: Option<usize>,
    /// Map units (not milli-units), like the JS reference.
    pub gather: Option<(f64, f64)>,
    pub wave: u32,
    pub wave_value: f64,
    pub launch_value: f64,
    pub last_wave: f64,
    pub capture_at: f64,
    pub misc_at: f64,
    pub extra: u32,
    pub save: i32,
    pub stance: BTreeMap<EntityId, Stance>,
    /// Next research/upgrade check and next power check, in seconds.
    #[serde(default)]
    pub research_at: f64,
    /// Earliest time for the next per-unit upgrade, in seconds.
    #[serde(default)]
    pub unit_upgrade_at: f64,
    #[serde(default)]
    pub power_at: f64,
    /// Fleet value when the last naval sortie sailed.
    #[serde(default)]
    pub navy_launch: f64,
    /// Money laid aside for the next ship, on maps that are largely sea.
    #[serde(default)]
    pub keel: i32,
    /// How many trucks it works, and those that wait at the base for one of
    /// them to be lost (`bot_spare_trucks`).
    #[serde(default)]
    pub trucks: usize,
    #[serde(default)]
    pub benched: Vec<EntityId>,
    /// Landing craft being loaded or on its way.
    #[serde(default)]
    pub landing: Option<Landing>,
    /// The doctrine this bot commits to (JS `A.pick`).
    #[serde(default)]
    pub doctrine: Option<String>,
    /// This bot's own first-wave clock, seconds (JS `A.first`).
    #[serde(default)]
    pub first: f64,
    /// Next supply-crate check, seconds (JS `A.crT`).
    #[serde(default)]
    pub crate_at: f64,
    /// Money held back for power research (JS `A.rsave`).
    #[serde(default)]
    pub rsave: i32,
    /// Last time a wave was called home to defend (JS `A.recT`).
    #[serde(default = "never")]
    pub recall_at: f64,
    /// The attack wave's target building, map units (JS `A.tgt`).
    #[serde(default)]
    pub target: Option<(f64, f64)>,
    /// Decoy salvo just thrown here: follow it up with mortars or Scuds
    /// before this time (JS `A.chain`).
    #[serde(default)]
    pub chain: Option<(f64, f64, f64)>,
    /// When each autonomous unit gets its next zone (JS `e.msT`).
    #[serde(default)]
    pub mission_at: BTreeMap<EntityId, f64>,
    /// The building the current wave is after.
    #[serde(default)]
    pub goal: Option<EntityId>,
    /// Where the wave is closing up, and the second it goes in regardless.
    #[serde(default)]
    pub stage: Option<(f64, f64, f64)>,
    /// Raids: the next one's time, when this one turns back, and its target.
    #[serde(default)]
    pub raid_next: f64,
    #[serde(default)]
    pub raid_until: f64,
    /// Money is put aside since then for what the general does best; not
    /// before then when it lies ahead.
    #[serde(default)]
    pub save_since: f64,
    /// What it trained of late, by value, and the works it needs for more of
    /// what its general wants, since when (`playbook.rs`).
    #[serde(default)]
    pub bought: BTreeMap<String, f64>,
    #[serde(default)]
    pub lack: Option<(String, f64)>,
    /// What it keeps in the bank for the next of those units.
    #[serde(default)]
    pub saving: i32,
    /// Enemy army seen lately, by value: infantry, light, heavy, aircraft.
    #[serde(default)]
    pub seen_army: [f64; 4],
    /// When each pulled-back unit left the fight.
    #[serde(default)]
    pub fell_at: BTreeMap<EntityId, f64>,
    /// Next time it may march to an ally's defence.
    #[serde(default)]
    pub help_at: f64,
    #[serde(default)]
    pub raid_at: Option<(f64, f64)>,
    /// Cliff edges it holds, once looked for, and who stands where on which.
    #[serde(default)]
    pub perches: Option<Vec<super::levels::Perch>>,
    #[serde(default)]
    pub posts: BTreeMap<EntityId, (usize, f64, f64)>,
    #[serde(default)]
    pub perch_at: f64,
    /// Top of the ramp the wave goes up, the part of it that takes another one
    /// and where that closes up.
    #[serde(default)]
    pub crest: Option<(f64, f64)>,
    #[serde(default)]
    pub flank: Vec<EntityId>,
    #[serde(default)]
    pub flank_at: Option<(f64, f64)>,
    /// Helicopters out with men aboard, and the next one's time (`sorties.rs`).
    #[serde(default)]
    pub sorties: Vec<super::sorties::Sortie>,
    #[serde(default)]
    pub sortie_at: u64,
    /// When the rest follows the armour up, and when a wave that is strung out
    /// may close up again.
    #[serde(default)]
    pub surge: f64,
    #[serde(default)]
    pub regroup_at: f64,
    /// Ground kept free for the airfields of whoever fights from the air, and
    /// when it may look for more.
    #[serde(default)]
    pub runway: Vec<(i32, i32, u8)>,
    #[serde(default)]
    pub runway_at: f64,
    /// What it makes of each enemy (`threat.rs`), when it last looked, and
    /// since when it is after its present one.
    #[serde(default)]
    pub rivals: BTreeMap<usize, super::threat::Rival>,
    #[serde(default)]
    pub scan_at: f64,
    #[serde(default)]
    pub foe_at: f64,
    /// Next time it weighs whom to go for, and whether to go.
    #[serde(default)]
    pub judge_at: f64,
    /// When the wave set out, and how many buildings it has broken.
    #[serde(default)]
    pub sent_at: f64,
    /// What we had destroyed of theirs when the wave or the raid set out.
    #[serde(default)]
    pub sent_score: i64,
    #[serde(default)]
    pub raid_score: i64,
    /// The raid is a second front: what it set out with.
    #[serde(default)]
    pub front: Option<f64>,
    #[serde(default)]
    pub raid_foe: Option<usize>,
    /// Where they came from last.
    #[serde(default)]
    pub danger_from: Option<(f64, f64)>,
    #[serde(default)]
    pub broke: u32,
    /// How near the wave has come to its goal, what was left of that, and when
    /// either last got better; and the goals it gave up on, until when.
    #[serde(default)]
    pub headway: (f64, i32, f64),
    #[serde(default)]
    pub shunned: BTreeMap<EntityId, f64>,
    /// Off to a person's base because it is its turn, or to somebody who is as
    /// good as beaten to end it (`threat.rs`); and what the next wave takes.
    #[serde(default)]
    pub call: Option<usize>,
    #[serde(default)]
    pub prey: Option<usize>,
    #[serde(default)]
    pub next_size: f64,
    /// Who closes up for the second wave while the first one fights on.
    #[serde(default)]
    pub follow: std::collections::BTreeSet<EntityId>,
    /// Calling squads and guards in for one big attack since then.
    #[serde(default)]
    pub muster: f64,
    /// Due to set out for a person's base any moment.
    #[serde(default)]
    pub calling: bool,
    /// Army nobody needs for the next attack: there are only people to go for,
    /// and they get no more than so much at once.
    #[serde(default)]
    pub spare: f64,
    /// How many times over the army at home is enough: for the next attack, and
    /// against the strongest of the enemies. From two on there are better things
    /// to spend money on.
    #[serde(default)]
    pub plenty: f64,
    /// The enemy the wave was after is out.
    #[serde(default)]
    pub won: bool,
    /// Last time enemies were seen near its buildings.
    #[serde(default = "never")]
    pub danger_at: f64,
    /// The war for sites (`holdings.rs`): who is out, who stays at one until
    /// when, what it remembers of each, and whether it lacks men to take them.
    #[serde(default)]
    pub parties: Vec<super::holdings::Party>,
    #[serde(default)]
    pub sentries: BTreeMap<EntityId, f64>,
    #[serde(default)]
    pub claims: BTreeMap<u32, super::holdings::Claim>,
    #[serde(default)]
    pub men_short: bool,
    /// Dozers off to set up a mine, and at which crash site.
    #[serde(default)]
    pub digs: BTreeMap<EntityId, u32>,
    /// Places a night raid could go to, as they were when last in sight.
    #[serde(default)]
    pub looks: Vec<super::sorties::Look>,
}

/// A wave that has come no nearer to its goal for this long, seconds, nor hurt
/// it, looks for another, and how long before that one may be its goal again.
const NO_HEADWAY: f64 = 45.0;
const SHUNNED: f64 = 180.0;

/// From this much extra damage to buildings on, percent, everything goes that
/// can and stays longer in the fight (`finale.rs`).
const ALL_IN: i64 = 75;

fn never() -> f64 {
    -99.0
}

struct Difficulty {
    prod: f64,
    wave: u32,
    army_cap: usize,
    haul: usize,
    powers: bool,
    /// What its army may be worth: at the start, and more per minute.
    worth: (f64, f64),
    gap: f64,
    first: f64,
}

fn difficulty(level: u8) -> Difficulty {
    let key = ["easy", "medium", "hard", "brutal"][usize::from(level.min(3))];
    let d = &crate::data::GameCatalog::embedded().raw()["difficulties"][key];
    let n = |k: &str, default: f64| d[k].as_f64().unwrap_or(default);
    Difficulty {
        prod: n("prod", 1.0),
        wave: n("wave", 9.0) as u32,
        army_cap: n("armyCap", 24.0) as usize,
        haul: n("haul", 4.0) as usize,
        powers: d["pw"].as_bool().unwrap_or(false),
        worth: (d["worth"][0].as_f64().unwrap_or(1e9), d["worth"][1].as_f64().unwrap_or(0.0)),
        gap: n("gap", 95.0),
        first: n("first", 400.0),
    }
}

/// (production, hauled income) multipliers of a difficulty, thousandths
/// (`prod` and `inc` in `DIFF`, data.js).
pub(crate) fn handicap(level: u8) -> (i64, i64) {
    let key = ["easy", "medium", "hard", "brutal"][usize::from(level.min(3))];
    let d = &crate::data::GameCatalog::embedded().raw()["difficulties"][key];
    let n = |k: &str| (d[k].as_f64().unwrap_or(1.0) * 1000.0).round() as i64;
    (n("prod"), n("inc"))
}

/// A unit or building as the bot sees it, in map units.
#[derive(Clone)]
pub(super) struct Seen {
    pub(super) id: EntityId,
    pub(super) x: f64,
    pub(super) z: f64,
    pub(super) hp: i32,
    pub(super) max_hp: i32,
    pub(super) def: &'static Value,
    pub(super) role: &'static str,
    pub(super) order: Order,
    pub(super) done: bool,
    pub(super) queue: Vec<String>,
    /// Inside a vehicle, building or tunnel.
    inside: bool,
    /// Aircraft: the airfield it flies from, parked, and fully rearmed.
    base: Option<EntityId>,
    parked: bool,
    armed_full: bool,
    /// Autonomous unit with a zone; engineer sweeping; vehicle with a kit;
    /// vehicle towing something.
    mission: bool,
    sweeping: bool,
    kit: bool,
    towing: bool,
}

impl Seen {
    fn new(e: &Entity) -> Option<Self> {
        let catalog = crate::data::GameCatalog::embedded();
        let id = e.catalog_id.as_deref()?;
        let def = if e.kind == EntityKind::Building {
            catalog.building(id)?
        } else {
            catalog.unit(id)?
        };
        Some(Self {
            id: e.id,
            x: f64::from(e.x) / 1000.0,
            z: f64::from(e.z) / 1000.0,
            hp: e.hp,
            max_hp: e.spec.hp,
            def,
            role: def["role"].as_str().unwrap_or(""),
            order: e.order.clone(),
            done: e.construction.is_none(),
            queue: e.production.iter().map(|p| p.unit_id.clone()).collect(),
            inside: e.inside.is_some() || e.tac.raid,
            base: e.home.map(|h| h.0),
            parked: aircraft::at_home(e) || super::edges::air::on_station(e),
            armed_full: e.ammo >= e.max_ammo,
            mission: e.mission.is_some(),
            sweeping: e.sweep.is_some(),
            kit: e.kit.is_some(),
            towing: e.cargo_run.is_some(),
        })
    }
    pub(super) fn cost(&self) -> f64 {
        self.def["cost"].as_f64().unwrap_or(0.0)
    }
    fn armed(&self) -> bool {
        self.def["w"].is_object()
    }
    /// A fighter with nothing for targets on the ground.
    fn hunts(&self) -> bool {
        self.flag("jet") && ["w", "w2"].iter().all(|k| !self.def[*k].is_object() || self.def[*k]["ag"] == false)
    }
    pub(super) fn flag(&self, key: &str) -> bool {
        truthy(&self.def[key])
    }
    /// Goes up a ramp first: it can take fire, or see what is up there.
    pub(super) fn leads(&self) -> bool {
        self.flag("fly") || self.def["armor"] == "heavy"
    }
    pub(super) fn idle(&self) -> bool {
        self.order == Order::Idle
    }
    pub(super) fn targeting(&self) -> bool {
        matches!(self.order, Order::Attack { .. })
    }
}

/// JS truthiness for catalog fields, which may be flags, numbers, arrays or
/// objects (`json_truthy` only knows flags and numbers).
pub(super) fn truthy(v: &Value) -> bool {
    !(v.is_null()
        || v.as_bool() == Some(false)
        || v.as_f64() == Some(0.0)
        || v.as_str() == Some(""))
}

/// Whether a catalog definition carries `tag` in its tags.
pub(super) fn tagged(def: &Value, tag: &str) -> bool {
    def["tags"]
        .as_array()
        .is_some_and(|tags| tags.iter().any(|t| t == tag))
}

fn credits_now(g: &Game, owner: usize) -> i32 {
    g.players[owner].credits
}

fn dist(ax: f64, az: f64, bx: f64, bz: f64) -> f64 {
    let (dx, dz) = (ax - bx, az - bz);
    (dx * dx + dz * dz).sqrt()
}

/// How much sooner than others a unit is left at home: air defence, then the
/// slow and the cheap.
fn home_guard(e: &Seen) -> f64 {
    let w = &e.def["w"];
    let flak = w["aa"] == true && w["ag"] == false;
    f64::from(u8::from(flak)) * 100.0 - e.def["speed"].as_f64().unwrap_or(6.0) - e.cost() / 200.0
}

/// Beside the top of a ramp, left and right by turns.
fn ramp_flank(r: &super::levels::Ramp, k: usize) -> (f64, f64) {
    let (t, d) = (r.top(), r.down());
    let side = (r.half + 8.0) * if k % 2 == 0 { 1.0 } else { -1.0 };
    (t.0 - d.0 * 7.0 - d.1 * side, t.1 - d.1 * 7.0 + d.0 * side)
}

pub(super) fn milli(v: f64) -> i32 {
    (v * 1000.0).round() as i32
}

impl Game {
    /// Uniform number in [0, 1) from the simulation's seeded generator, like
    /// `G.rng()` in the JS reference.
    pub(super) fn bot_random(&mut self) -> f64 {
        f64::from(self.rng.next_u32()) / 4_294_967_296.0
    }

    /// Rotate the unit vector `dir` by up to `spread` radians either way,
    /// approximating the JS `fdir + (rng() - .5) * spread` without trig.
    fn bot_turn(&mut self, dir: (f64, f64), spread: f64) -> (f64, f64) {
        let side = (self.bot_random() - 0.5) * spread;
        let (x, z) = (dir.0 - dir.1 * side, dir.1 + dir.0 * side);
        let len = (x * x + z * z).sqrt().max(1e-9);
        (x / len, z / len)
    }

    /// Where a player started: their headquarters, else any building, else
    /// any unit. Map units.
    pub(super) fn bot_home(&self, owner: usize) -> Option<(f64, f64)> {
        let catalog = crate::data::GameCatalog::embedded();
        let mine = || self.entities.values().filter(move |e| e.owner == owner);
        let hq = mine().find(|e| {
            e.kind == EntityKind::Building
                && e.catalog_id
                    .as_deref()
                    .and_then(|id| catalog.building(id))
                    .is_some_and(|d| d["role"] == "hq")
        });
        let any = hq
            .or_else(|| mine().find(|e| e.kind == EntityKind::Building))
            .or_else(|| mine().next())?;
        Some((f64::from(any.x) / 1000.0, f64::from(any.z) / 1000.0))
    }

    /// Which way the bot turns a building it puts down at (x, z): its
    /// front toward the enemy. Defences turn straight at the threat when
    /// that still fits; everything else squares up to the nearest quarter
    /// turn, which keeps the footprint [`Self::bot_find_spot`] checked.
    pub(super) fn bot_facing(&self, owner: usize, def: &Value, x: i32, z: i32, fdir: (f64, f64)) -> u8 {
        let f = super::footprint::facing_toward(
            (fdir.0 * 1000.0).round() as i64,
            (fdir.1 * 1000.0).round() as i64,
        );
        let gun = GUN.contains(&def["role"].as_str().unwrap_or(""));
        if gun && self.placement_facing(def, x, z, f) == Some(f) {
            f
        } else {
            self.bot_axis(owner)
        }
    }

    /// The quarter turn a base is laid out along: its front to the middle
    /// of the map.
    pub(super) fn bot_axis(&self, owner: usize) -> u8 {
        let (x, z) = self.bot_home(owner).unwrap_or_default();
        let (fx, fz) = super::front_dir(milli(x), milli(z));
        let f = super::footprint::facing_toward((fx * 1000.0).round() as i64, (fz * 1000.0).round() as i64);
        ((f + 3) / 6 % 4) * 6
    }

    /// A lot for `def` in the base round (cx, cz). Buildings line up along
    /// streets: works and barracks in the front row, power and supply behind
    /// the headquarters, strategic sites at the back, the airfield out on a
    /// flank, and an avenue up the middle for the army.
    /// Clear of `strips`, and only where it has been if `known`.
    fn bot_lot(&self, owner: usize, def: &Value, cx: f64, cz: f64, strips: &[Footprint], known: bool) -> Option<(i32, i32)> {
        const ROW: f64 = 24.0;
        let catalog = crate::data::GameCatalog::embedded();
        let q = self.bot_axis(owner);
        let (s, c) = super::footprint::trig(q);
        let (s, c) = (s as f64 / 1000.0, c as f64 / 1000.0);
        let local = |x: f64, z: f64| ((x - cx) * c - (z - cz) * s, (x - cx) * s + (z - cz) * c);
        let (w, d) = super::footprint::halves(def);
        let (w, d) = (f64::from(w) / 1000.0, f64::from(d) / 1000.0);
        let role = def["role"].as_str().unwrap_or("");
        let own: Vec<(f64, f64, f64, f64, bool)> = self
            .entities
            .values()
            .filter(|e| e.owner == owner && e.kind == EntityKind::Building)
            .filter_map(|e| {
                let b = catalog.building(e.catalog_id.as_deref()?)?;
                let mut f = super::footprint::Footprint::at(b, e.x, e.z, e.facing);
                f.facing = (e.facing + 24 - q) % 24;
                let (hw, hd) = f.spans();
                let (r, a) = local(f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0);
                Some((r, a, hw as f64 / 1000.0, hd as f64 / 1000.0, KEY.contains(&b["role"].as_str().unwrap_or(""))))
            })
            .collect();
        let side = if owner % 2 == 0 { 1.0 } else { -1.0 };
        // How far along the row, and which row: 0 is the headquarters' own.
        let (at, row) = match role {
            "airfield" => (36.0 * side, 0),
            "barracks" => (-18.0 * side, 1),
            "factory" => (20.0 * side, 1),
            "heavy" => (-22.0 * side, 0),
            "power" => (-16.0 * side, -1),
            "tech" | "cyber" | "wolfbay" | "relay" => (4.0 * side, -1),
            "super" | "intel" => (-6.0 * side, -2),
            _ => (-34.0 * side, -1),
        };
        let mut lots: Vec<(i64, i32, i32)> = Vec::new();
        for k in -3..=2i32 {
            let a = 6.0 + ROW * f64::from(k) - d;
            for i in -36..=36i32 {
                let r = f64::from(i) * 2.0;
                if k > 0 && r.abs() < w + 6.0 {
                    continue;
                }
                let mut near = f64::MAX;
                let clear = own.iter().all(|&(br, ba, bw, bd, key)| {
                    let (gr, ga) = ((r - br).abs() - w - bw, (a - ba).abs() - d - bd);
                    if ga < 0.0 {
                        near = near.min(gr);
                    }
                    gr.max(ga) >= if key { 10.0 } else { 6.0 }
                });
                if clear {
                    let loose = if near < 200.0 { (near - 10.0).clamp(0.0, 14.0) * 0.5 } else { 0.0 };
                    let score = (r - at).abs() + f64::from((k - row).abs()) * 22.0 + loose;
                    let (x, z) = (cx + r * c + a * s, cz - r * s + a * c);
                    lots.push(((score * 100.0) as i64, snap_map_coord(milli(x)), snap_map_coord(milli(z))));
                }
            }
        }
        lots.sort_unstable();
        let ramps = !self.ramps().is_empty();
        let team = self.players[owner].team;
        lots.into_iter().map(|l| (l.1, l.2)).find(|&(x, z)| {
            let p = (f64::from(x) / 1000.0, f64::from(z) / 1000.0);
            self.placement_facing(def, x, z, q) == Some(q) && !strips.iter().any(|s| s.overlaps(&Footprint::at(def, x, z, q))) && (!known || self.explored(team, x, z)) && (!ramps || self.same_level(p, (cx, cz)) && self.off_ramps(p, w.max(d))) && !self.bot_shuns(def, x, z, q)
        })
    }

    /// Nothing dear goes where the rain gathers.
    fn bot_shuns(&self, def: &Value, x: i32, z: i32, rot: u8) -> bool {
        def["cost"].as_f64().is_some_and(|c| c >= 500.0) && self.floods(def, x, z, rot)
    }

    /// The nearest place for a long building that fits nowhere along the
    /// streets: turned the other way or slantwise, close to its neighbours.
    /// `known`: only where it has been.
    fn bot_squeeze(&self, owner: usize, def: &Value, base: (f64, f64), strips: &[Footprint], known: bool) -> Option<(i32, i32, u8)> {
        let q = self.bot_axis(owner);
        let team = self.players[owner].team;
        let ramps = !self.ramps().is_empty();
        let (w, d) = super::footprint::halves(def);
        let reach = f64::from(w.max(d)) / 1000.0;
        let mut spots: Vec<(i32, i32)> = (-23..=23).flat_map(|i| (-23..=23).map(move |k| (i * 4, k * 4))).filter(|(x, z)| x * x + z * z <= 92 * 92).collect();
        spots.sort_by_key(|&(x, z)| (x * x + z * z, x, z));
        spots.into_iter().find_map(|(x, z)| {
            let p = (base.0 + f64::from(x), base.1 + f64::from(z));
            let (x, z) = (snap_map_coord(milli(p.0)), snap_map_coord(milli(p.1)));
            if known && !self.explored(team, x, z) || ramps && !(self.same_level(p, base) && self.off_ramps(p, reach)) {
                return None;
            }
            let rot = [0, 6, 3, 9].map(|k| (q + k) % 24).into_iter().find(|&r| self.placement_facing(def, x, z, r) == Some(r) && !strips.iter().any(|s| s.overlaps(&Footprint::at(def, x, z, r))) && !self.bot_shuns(def, x, z, r))?;
            Some((x, z, rot))
        })
    }

    /// Search rings around (cx, cz) for a spot where `def` can be built and
    /// keeps a lane free around the player's other buildings. Port of
    /// `findSpot` in `src/ai.js`; distances in map units.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn bot_find_spot(
        &mut self,
        owner: usize,
        def: &Value,
        cx: f64,
        cz: f64,
        r0: f64,
        r1: f64,
        margin: u8,
        loose: f64,
        strips: &[Footprint],
    ) -> Option<(i32, i32)> {
        let catalog = crate::data::GameCatalog::embedded();
        let role = def["role"].as_str().unwrap_or("");
        let key = KEY.contains(&role);
        let gun = GUN.contains(&role);
        let radius = def["r"].as_f64().or(def["size"].as_f64()).unwrap_or(2.0);
        let own: Vec<(f64, f64, f64, &str)> = self
            .entities
            .values()
            .filter(|e| e.owner == owner && e.kind == EntityKind::Building)
            .filter_map(|e| {
                let b = catalog.building(e.catalog_id.as_deref()?)?;
                Some((
                    f64::from(e.x) / 1000.0,
                    f64::from(e.z) / 1000.0,
                    b["r"].as_f64().or(b["size"].as_f64()).unwrap_or(2.0),
                    b["role"].as_str().unwrap_or(""),
                ))
            })
            .collect();
        let gap = |other: &str| {
            if margin == 0 {
                1.0
            } else if key && KEY.contains(&other) {
                11.0 * loose
            } else if gun || GUN.contains(&other) {
                5.0 * loose
            } else {
                7.0 * loose
            }
        };
        let turn = if def["deep"].is_number() { self.bot_axis(owner) } else { 0 };
        let ramps = !self.ramps().is_empty() && !truthy(&def["mine"]);
        let mut r = r0;
        while r <= r1 {
            let step = if r < 14.0 { 2 } else { 1 };
            let start = (self.bot_random() * 32.0) as usize;
            for k in (0..32).step_by(step) {
                let (dx, dz) = DIRS[(start + k) % 32];
                let x = snap_map_coord(milli(cx + dx * r));
                let z = snap_map_coord(milli(cz + dz * r));
                if !self.explored(self.players[owner].team, x, z) {
                    continue;
                }
                let (wx, wz) = (f64::from(x) / 1000.0, f64::from(z) / 1000.0);
                let clear = own.iter().all(|&(bx, bz, br, brole)| {
                    // Keep the exit lane in front of each building clear.
                    let (fx, fz) = super::front_dir(milli(bx), milli(bz));
                    let (ox, oz) = (wx - bx, wz - bz);
                    let ahead = ox * fx + oz * fz;
                    let side = (ox * fz - oz * fx).abs();
                    let lane = side < br + radius + 1.0 && ahead > 0.0 && ahead < br + radius + 9.0;
                    !lane && dist(wx, wz, bx, bz) >= br + radius + gap(brole)
                });
                if !clear || strips.iter().any(|s| s.overlaps(&Footprint::at(def, x, z, turn))) {
                    continue;
                }
                // On the same level, unless there is no room left there.
                if ramps && !((loose < 1.0 || self.same_level((wx, wz), (cx, cz))) && self.off_ramps((wx, wz), radius)) {
                    continue;
                }
                if self.placement_facing(def, x, z, turn).is_some() && !self.bot_shuns(def, x, z, turn) {
                    return Some((x, z));
                }
            }
            r += 3.0;
        }
        None
    }

    /// Supply left on the map for each seat still playing.
    fn supply_share(&self) -> i64 {
        let left: i64 = self.piles.iter().map(|p| i64::from(p.amount.max(0))).sum();
        left / self.players.iter().filter(|p| !p.defeated).count().max(1) as i64
    }

    fn bot_init(&mut self, owner: usize, level: u8) {
        if self.bots.contains_key(&owner) {
            return;
        }
        self.players[owner].bot = Some(level);
        let catalog = crate::data::GameCatalog::embedded();
        let d = difficulty(level);
        let faction = self.players[owner].faction.key();
        let f = self.force(owner);
        // SPLIT in a build order is the heavy-or-cyber commitment, between
        // the ones the faction can build.
        let can = |r: &str| f["builds"].as_array().is_some_and(|b| b.iter().any(|v| v == r));
        let split = match (can("heavy"), can("cyber")) {
            // A gunner wants the EMP shells and the income, not cheaper tanks.
            (true, true) if level >= 2 && playbook::of(&self.players[owner].general).is_some_and(|b| b.shells()) => "cyber",
            (true, true) if self.bot_random() < 0.5 => "heavy",
            (true, true) => "cyber",
            (false, true) => "cyber",
            _ => "heavy",
        };
        let orders = f["bos"].as_array().cloned().unwrap_or_default();
        let pick = (self.bot_random() * orders.len() as f64) as usize;
        let mut build_order: Vec<String> = orders
            .get(pick)
            .and_then(Value::as_array)
            .map(|o| {
                o.iter()
                    .filter_map(Value::as_str)
                    .map(|r| if r == "SPLIT" { split } else { r }.to_owned())
                    .collect()
            })
            .unwrap_or_default();
        // What earns a general money comes before the tech building.
        if let Some(from) = catalog.general(&self.players[owner].general).and_then(|g| g["exports"]["from"].as_str()) {
            let depots: Vec<usize> = build_order.iter().enumerate().filter(|(_, r)| *r == "depot").map(|(i, _)| i).collect();
            if let (Some(at), Some(&depot)) = (build_order.iter().position(|r| r == from), depots.get(1)) {
                if at > depot {
                    let role = build_order.remove(at);
                    build_order.insert(depot + 1, role);
                }
            }
        }
        // A general's bot opens towards the machines only that general has:
        // whatever trains them comes right after the first factory, and what
        // the signature machine still needs right after the tech building.
        if let Some(sig) = catalog.general(&self.players[owner].general).and_then(|g| g["sig"].as_str()) {
            let home = ["airfield", "factory", "barracks"].into_iter().find(|r| {
                f["trains"][*r].as_array().is_some_and(|l| l.iter().any(|v| v == sig))
            });
            let need = catalog.unit(sig).and_then(|u| u["req"].as_str());
            for (role, after) in home.map(|r| (r, "factory")).into_iter().chain(need.map(|r| (r, "tech"))) {
                let place = |b: &[String], r: &str| b.iter().position(|x| x == r);
                let at = place(&build_order, after).map_or(1, |i| i + 1);
                match place(&build_order, role) {
                    Some(i) if i <= at => continue,
                    Some(i) => _ = build_order.remove(i),
                    None if !can(role) => continue,
                    None => {}
                }
                build_order.insert(at.min(build_order.len()), role.to_owned());
            }
        }
        // Whoever fights from the air has his airfield up fourth, whatever
        // else has to wait for it.
        if level >= 2 && playbook::of(&self.players[owner].general).is_some_and(|b| b.flies()) {
            let after_factory = catalog.force_building(f, "airfield").is_some_and(|b| b["req"] == "factory");
            let first = if after_factory { ["factory", "airfield", "barracks"] } else { ["barracks", "airfield", "factory"] };
            for role in first {
                if let Some(i) = build_order.iter().position(|r| r == role) {
                    build_order.remove(i);
                }
            }
            let at = build_order.iter().position(|r| r == "depot").map_or(0, |i| i + 1);
            build_order.splice(at..at, first.map(str::to_owned));
            // And the second before the base is full: four stands are soon taken.
            let at = build_order.iter().enumerate().filter(|(_, r)| *r == "depot").nth(1).map_or(build_order.len(), |(i, _)| i + 1);
            build_order.insert(at, "airfield".into());
        }
        // One doctrine for the match, never the safe one (JS `A.pick`),
        // weighted by each option's `bot` value so a nation's bot leans on
        // its real-world doctrine (missing weight = 1).
        let opts: Vec<(String, f64)> = catalog.raw()["choices"][faction]["opts"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|o| self.choice_open(owner, o))
            .filter_map(|o| Some((o["id"].as_str()?, o["bot"].as_f64().unwrap_or(1.0).max(0.0))))
            .filter(|(id, _)| *id != "safe")
            .map(|(id, w)| (id.to_owned(), w))
            .collect();
        let total: f64 = opts.iter().map(|(_, w)| w).sum();
        let mut roll = self.bot_random() * total;
        let doctrine = opts
            .iter()
            .find(|(_, w)| {
                roll -= w;
                roll < 0.0
            })
            .or(opts.last())
            .map(|(id, _)| id.clone());
        // Tempo: mass armies attack sooner with smaller waves, professional
        // ones later with bigger ones (`factions.<f>.ai`).
        let tempo = |k: &str| f["ai"][k].as_f64().unwrap_or(1.0);
        // Every bot keeps its own first-wave clock (JS `A.first`).
        let first = d.first * (0.5 + self.bot_random() * 0.5) * tempo("first");
        self.bots.insert(
            owner,
            BotMemory {
                build_order,
                supply0: self.supply_share(),
                wave: d.wave,
                wave_value: 2600.0 * f64::from(d.wave) / 12.0 * tempo("wave"),
                capture_at: 20.0 + owner as f64 * 3.0,
                misc_at: 30.0,
                recall_at: never(),
                danger_at: never(),
                doctrine,
                first,
                ..BotMemory::default()
            },
        );
    }

    /// Computer opponent. Call once per simulation tick for each computer
    /// seat; like the JS game, it thinks on every 15th tick, staggered by
    /// seat. `level` is 0 easy, 1 medium, 2 hard, 3 brutal.
    pub fn ai_step(&mut self, owner: usize, level: u8) -> Result<(), GameError> {
        if owner >= self.players.len() {
            return Err(GameError::InvalidPlayer);
        }
        if self.over || self.players[owner].defeated || self.players[owner].faction.surrenders() {
            return Ok(());
        }
        if (self.tick + owner as u64 * 4) % 15 != 0 {
            return Ok(());
        }
        ways::new_tick();
        let left = SEARCH_LEFT.get();
        self.bot_init(owner, level);
        let mut memory = self.bots.remove(&owner).unwrap_or_default();
        let result = self.bot_think(owner, level, &mut memory);
        self.bots.insert(owner, memory);
        self.bot_covert(owner);
        self.bot_commandos(owner);
        self.bot_irregular(owner, level);
        // Units that want a way too wait a tick.
        self.searched += left - SEARCH_LEFT.get();
        result
    }

    /// Where player `q` started (JS `pl.sx, pl.sz`), map units.
    pub(super) fn bot_start(&self, q: usize) -> Option<(f64, f64)> {
        self.starts
            .get(q)
            .map(|&(x, z)| (f64::from(x) / 1000.0, f64::from(z) / 1000.0))
            .or_else(|| self.bot_home(q))
    }

    /// The next free place in the rows an army forms up in behind `gather`.
    fn parade(&self, owner: usize, gather: (f64, f64), dir: (f64, f64)) -> (f64, f64) {
        let mine: Vec<(f64, f64)> = self
            .entities
            .values()
            .filter(|e| e.owner == owner && e.kind == EntityKind::Unit && e.spec.class != UnitClass::Aircraft && e.inside.is_none())
            .map(|e| match e.order {
                Order::Move { x, z } => (x, z),
                _ => (e.x, e.z),
            })
            .map(|(x, z)| (f64::from(x) / 1000.0, f64::from(z) / 1000.0))
            .filter(|p| dist(p.0, p.1, gather.0, gather.1) < 60.0)
            .collect();
        (0..36)
            .map(|k| {
                let (side, back) = (f64::from(k % 6) * 6.5 - 16.25, f64::from(k / 6) * 9.0);
                (gather.0 - dir.1 * side - dir.0 * back, gather.1 + dir.0 * side - dir.1 * back)
            })
            .find(|p| {
                let open = self.clear_spot(milli(p.0), milli(p.1), false) == (milli(p.0), milli(p.1));
                open && (self.ramps().is_empty() || self.same_level(*p, gather) && self.off_ramps(*p, 1.0)) && mine.iter().all(|m| dist(m.0, m.1, p.0, p.1) > 4.5)
            })
            .unwrap_or(gather)
    }

    fn bot_think(&mut self, owner: usize, level: u8, a: &mut BotMemory) -> Result<(), GameError> {
        let catalog = crate::data::GameCatalog::embedded();
        let d = difficulty(level);
        // Easy walks at the nearest building. From Hard on, bots also raid
        // haulers and train whatever beats the army they have seen.
        let smart = level > 0;
        let sharp = level >= 2;
        // Attack in stages, keep a reserve, come home when needed: Hard and
        // Brutal only. The others go when they feel ready, as they always have.
        let drilled = sharp;
        let t = self.tick as f64 / f64::from(TICKS_PER_SECOND);
        let team = self.players[owner].team;
        let f = self.force(owner);
        let enemies: Vec<usize> = (0..self.players.len())
            .filter(|&i| self.players[i].team != team && !self.players[i].defeated)
            .collect();
        if enemies.is_empty() {
            return Ok(());
        }
        let Some(start) = self.bot_start(owner) else {
            return Ok(());
        };
        let homes: BTreeMap<usize, (f64, f64)> = enemies
            .iter()
            .filter_map(|&q| Some((q, self.bot_start(q)?)))
            .collect();
        if a.foe
            .is_none_or(|q| self.players[q].defeated || !homes.contains_key(&q))
        {
            a.foe = self.bot_pick(owner, level, a, &homes, start, 0.0, t);
            a.foe_at = t;
            if a.foe.is_none() {
                return Ok(());
            }
            // Whoever knocked the last one out goes home before the next war.
            a.won = level > 0 && a.goal.is_some();
        }
        let foe = a.foe.expect("chosen above");
        let foe_home = homes[&foe];
        let fdir = {
            let (dx, dz) = (foe_home.0 - start.0, foe_home.1 - start.1);
            let len = (dx * dx + dz * dz).sqrt();
            if len > 0.0 {
                (dx / len, dz / len)
            } else {
                (1.0, 0.0)
            }
        };

        // Inventory.
        let mine: Vec<Seen> = self
            .entities
            .values()
            .filter(|e| e.owner == owner && !super::edges::fires::is_dummy(e))
            .filter_map(Seen::new)
            .collect();
        a.stance.retain(|id, _| self.entities.contains_key(id));
        a.mission_at.retain(|id, _| self.entities.contains_key(id));
        a.fell_at.retain(|id, _| self.entities.contains_key(id));
        let buildings: Vec<&Seen> = mine.iter().filter(|s| s.def.look("kind") == "bld").collect();
        let hq = buildings.iter().find(|b| b.role == "hq").copied();
        let base = hq.map_or(start, |h| (h.x, h.z));
        // On high ground the army stands behind the ramp, not over a cliff.
        let gate = self.bot_gate(base, foe_home);
        let gather = *a.gather.get_or_insert_with(|| match gate.filter(|g| dist(g.top().0, g.top().1, base.0, base.1) > 38.0) {
            Some(g) => (g.top().0 - g.down().0 * 20.0, g.top().1 - g.down().1 * 20.0),
            None => (base.0 + fdir.0 * 22.0, base.1 + fdir.1 * 22.0),
        });
        let front = gate.map_or(fdir, |g| g.down());
        let uphill = smart && self.bot_gate(foe_home, base).is_some();
        let mut have: BTreeMap<&str, usize> = BTreeMap::new();
        for b in &buildings {
            let role = if b.role.starts_with("fb_") {
                "turret"
            } else {
                b.role
            };
            *have.entry(role).or_default() += 1;
        }
        let has = |role: &str| have.get(role).copied().unwrap_or(0);
        let sites: Vec<&Seen> = buildings.iter().copied().filter(|b| !b.done).collect();
        let all_units: Vec<&Seen> = mine.iter().filter(|s| s.def.look("kind") == "unit").collect();
        // JS skips units that are inside something and drones that fly
        // themselves, then sorts the rest by job.
        let units: Vec<&Seen> = all_units
            .iter()
            .copied()
            .filter(|u| !u.inside && !u.flag("auto"))
            .collect();
        let builders: Vec<&Seen> = units
            .iter()
            .copied()
            .filter(|u| u.role == "builder")
            .collect();
        let haulers: Vec<&Seen> = units
            .iter()
            .copied()
            .filter(|u| u.role == "hauler")
            .collect();
        let mut support: Vec<&Seen> = Vec::new();
        let mut army: Vec<&Seen> = Vec::new();
        let mut jets: Vec<&Seen> = Vec::new();
        let mut autos: Vec<&Seen> = Vec::new();
        let mut earners: Vec<&Seen> = Vec::new();
        let mut subverters = 0;
        for u in units.iter().copied() {
            if matches!(u.role, "builder" | "hauler" | "agent") || u.flag("naval") {
                continue;
            }
            if u.def.look("auton").is_array() {
                autos.push(u);
            } else if u.flag("jet") {
                jets.push(u);
            } else if u.flag("income") {
                // Three earn at home; later subverters go out with the army.
                if u.flag("subv") {
                    subverters += 1;
                }
                if u.flag("subv") && subverters > 3 {
                    support.push(u);
                } else {
                    earners.push(u);
                }
            } else if u.flag("sup") || u.flag("carry") || (u.flag("heal") && !u.armed()) {
                support.push(u);
            } else if u.armed() {
                army.push(u);
            }
        }
        // Robots run themselves (`fleet.rs`), but they are this bot's army.
        let robots = self.smart(owner);
        let bulk = army.len() + if robots { autos.len() } else { 0 };
        let count = |id: &str| all_units.iter().filter(|u| u.def.look("id") == id).count();
        let credits = self.players[owner].credits;
        let building_def = |role: &str| catalog.force_building(f, role);
        let alert = self.players[owner].alert;
        let since =
            |tick: u64| (self.tick.saturating_sub(tick)) as f64 / f64::from(TICKS_PER_SECOND);
        // Under fire in the last 12 s (JS `hot`) and in the last 5 s (`al`).
        let hot = alert.is_some_and(|al| since(al.tick) < 12.0);
        let al = alert.filter(|al| since(al.tick) < 5.0);
        let al_at = al.map(|al| (f64::from(al.x) / 1000.0, f64::from(al.z) / 1000.0));
        let al_src = al.map(|al| (f64::from(al.sx) / 1000.0, f64::from(al.sz) / 1000.0));

        // Supply drops: send the nearest ground fighter to a crate that is
        // down (or about to be) near our forces.
        if !self.drops.crates.is_empty() && t >= a.crate_at {
            a.crate_at = t + 3.0;
            let reach = [30.0, 45.0, 60.0, 60.0][usize::from(level.min(3))];
            let crates: Vec<(f64, f64, u64)> = self
                .drops
                .crates
                .iter()
                .map(|c| (f64::from(c.x) / 1000.0, f64::from(c.z) / 1000.0, c.land))
                .collect();
            for (cx, cz, land) in crates {
                if land > self.tick + 4 * u64::from(TICKS_PER_SECOND) {
                    continue;
                }
                let best = army
                    .iter()
                    .filter(|u| !u.flag("fly") && !u.flag("auton") && a.stance.get(&u.id) != Some(&Stance::Hold))
                    .map(|u| (crate::sim::exact_hypot(u.x - cx, u.z - cz), *u))
                    .filter(|(d, _)| *d < reach)
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((_, u)) = best {
                    let (x, z) = (milli(cx), milli(cz));
                    let heading = matches!(u.order, Order::Move { x: ox, z: oz }
                        if dist(f64::from(ox) / 1000.0, f64::from(oz) / 1000.0, cx, cz) < 2.0);
                    if !heading {
                        let _ = self.command(
                            owner,
                            Command::Move {
                                ids: vec![u.id],
                                x,
                                z,
                            },
                        );
                    }
                }
            }
        }

        // Mending under fire can go on forever: a builder at it is free for better.
        let mending: Vec<EntityId> = builders
            .iter()
            .filter(|b| {
                matches!(b.order, Order::Build { target } if self.entities.get(&target).is_some_and(|s| {
                    s.construction.is_none() && abilities::under_fire(s, self.tick)
                }))
            })
            .map(|b| b.id)
            .collect();
        // Construction: put idle builders on unfinished sites first.
        let working = |s: &Seen| {
            builders
                .iter()
                .any(|b| matches!(b.order, Order::Build { target } if target == s.id))
        };
        let mut assigned = Vec::new();
        for site in &sites {
            if working(site) {
                continue;
            }
            if let Some(b) = builders.iter().find(|b| {
                !assigned.contains(&b.id)
                    && (matches!(b.order, Order::Idle | Order::Move { .. }) || mending.contains(&b.id))
            }) {
                assigned.push(b.id);
                let _ = self.command(
                    owner,
                    Command::Work {
                        builders: vec![b.id],
                        building: site.id,
                    },
                );
            }
        }
        let idle: Vec<&Seen> = builders
            .iter()
            .copied()
            .filter(|b| (b.idle() || mending.contains(&b.id)) && !assigned.contains(&b.id))
            .collect();
        a.save = 0;
        a.save_core = false;
        let enemy_air = self.entities.values().any(|e| {
            enemies.contains(&e.owner)
                && e.catalog_id
                    .as_deref()
                    .and_then(|id| catalog.unit(id))
                    .is_some_and(|u| json_truthy(&u["fly"]) && u["w"].is_object())
        });
        let uses_power = json_truthy(&f["usesPower"]);
        // A dozer for a crash site leaves the base building to the others.
        let settled = has("depot") > 0 && has("barracks") + has("factory") > 0;
        let gone = if settled { self.bot_mines(owner, level, a, &army, &idle, base, gather, t) } else { None };
        let idle: Vec<&Seen> = idle.into_iter().filter(|b| Some(b.id) != gone).collect();
        if !idle.is_empty() && sites.iter().filter(|s| s.role != "starmine").count() < if d.prod > 1.0 { 2 } else { 1 } {
            let p = &self.players[owner];
            let spare = p.power - p.power_use;
            a.no_room.retain(|_, until| *until > t);
            let mut shut: Vec<String> = a.no_room.keys().cloned().collect();
            // Nor a works where this general has nothing to train. The tech
            // building is wanted for what it unlocks.
            shut.extend(f["trains"].as_object().into_iter().flatten().map(|(r, _)| r).filter(|r| *r != "tech" && !self.bot_trains(owner, r)).cloned());
            // Nor what was refused time and again.
            shut.extend(self.refused.get(&owner).into_iter().flatten().filter(|(id, _)| self.left_alone(owner, id)).filter_map(|(id, _)| catalog.building(id)?["role"].as_str()).map(str::to_owned));
            let fits = |r: &str| can_build_role(f, r) && !shut.iter().any(|s| s == r);
            let on_foot = playbook::of(&self.players[owner].general).is_some_and(|b| b.on_foot());
            // Whoever fights from the air keeps ground for his airfields before
            // anything else stands on it.
            let fields = playbook::of(&self.players[owner].general).filter(|_| sharp).map_or(0, |b| if b.flies() { 2 } else { usize::from(b.wings() >= 20) });
            let missing = fields.saturating_sub(has("airfield"));
            let mut strips: Vec<Footprint> = Vec::new();
            if let Some(dd) = building_def("airfield") {
                a.runway.retain(|&(x, z, rot)| self.placement_facing(dd, x, z, rot) == Some(rot));
                a.runway.truncate(missing);
                strips = a.runway.iter().map(|&(x, z, rot)| Footprint::at(dd, x, z, rot)).collect();
                if strips.len() < missing && t >= a.runway_at {
                    a.runway_at = t + 30.0;
                    let axis = self.bot_axis(owner);
                    for known in [true, false] {
                        while strips.len() < missing {
                            let lot = self.bot_lot(owner, dd, base.0, base.1, &strips, known).map(|(x, z)| (x, z, axis));
                            let Some((x, z, rot)) = lot.or_else(|| self.bot_squeeze(owner, dd, base, &strips, known)) else { break };
                            a.runway.push((x, z, rot));
                            strips.push(Footprint::at(dd, x, z, rot));
                        }
                    }
                }
            }
            let mut want: Option<String> = None;
            let mut post: Option<(f64, f64)> = None;
            if has("hq") == 0 {
                want = Some("hq".into());
            } else if uses_power
                && p.power_use + if sharp && credits > 4000 { 6 } else { 1 } >= p.power
                && fits("power")
                && !sites.iter().any(|s| s.role == "power")
            {
                // Grow a reactor that is already up before breaking ground.
                let grow = buildings.iter().filter(|b| b.done && b.role == "power" && has("power") > 1).find_map(|b| Some((b.id, b.def["ups"].as_array()?.first()?.as_str()?))).filter(|g| robots && !self.left_alone(owner, g.1));
                match grow {
                    Some((building, to)) => {
                        let _ = self.command(owner, Command::Firebase { building, to: to.to_owned() });
                    }
                    None => want = Some("power".into()),
                }
            }
            // The next supplies get a depot before the trucks need it.
            let mut stock = None;
            let moves_on = playbook::of(&self.players[owner].general).is_some_and(|b| b.moves_on());
            if want.is_none() && moves_on && sharp && t > 150.0 && fits("depot") && !sites.iter().any(|s| s.role == "depot") {
                stock = self.next_pile(owner, base, &homes.values().copied().collect::<Vec<_>>());
                want = stock.map(|_| "depot".into());
            }
            // Another depot for an army that has outgrown those there are,
            // inside the base and not out at some pile.
            if want.is_none() && level > 0 && bulk >= 8 && t > 200.0 && fits("depot") && self.short_of_depots(owner, has("depot")) && !sites.iter().any(|s| s.role == "depot") {
                (want, post) = (Some("depot".into()), Some(base));
            }
            // Spare power and cash go into a bigger data center.
            if robots && credits > 4200 && spare >= 8 {
                let grow = buildings.iter().filter(|b| b.done && b.role == "datacenter").find_map(|b| Some((b.id, b.def["ups"].as_array()?.first()?.as_str()?.to_owned())));
                if let Some((building, to)) = grow {
                    let _ = self.command(owner, Command::Firebase { building, to });
                }
            }
            // On a sea map the yard jumps the queue once the factory is up.
            if want.is_none() && fits("navalyard") && self.bot_wants_yard(owner, level, t, base, foe_home) {
                want = Some("navalyard".into());
            }
            // More of the works his general's army comes from, once those there
            // are busy: stands for an air general, gun works for a gunner.
            if want.is_none() && sharp && t > 150.0 && has("factory") > 0 && bulk >= 6 {
                want = a.lack.as_ref().filter(|(role, since)| {
                    let most = match role.as_str() { "airfield" => 3, "factory" => 4, "barracks" => 3, _ => 1 };
                    let more = if credits > FLUSH { 2 } else { 0 };
                    t - since > 15.0 && has(role) < more + most.min(1 + (t / 240.0) as usize) && fits(role) && !sites.iter().any(|s| s.role == role)
                }).map(|l| l.0.clone());
            }
            // More guns as time goes by, and one more after an attack.
            let guns = if sharp { (1 + (t / if level > 2 { 150.0 } else { 190.0 }) as usize + usize::from(t - a.danger_at < 90.0) + if credits > FLUSH { 3 } else { 0 }).min(11) } else { 0 };
            if want.is_none() && has("factory") > 0 && has("turret") < guns && fits("turret") && t > 150.0 && !sites.iter().any(|s| s.role == "turret") {
                want = Some("turret".into());
            }
            // A gun at its mine: that is where somebody comes first.
            if want.is_none() && smart && credits > 1_400 && has("turret") < 16 && fits("turret") && !sites.iter().any(|s| s.role == "turret") {
                post = self.bare_mine(owner, credits);
                want = post.map(|_| "turret".into());
            }
            // Whoever has nothing on wheels against aircraft digs it in.
            if want.is_none() && enemy_air && !robots && can_build_role(f, "aa") && has("factory") > 0 && has("aa") < 3.min(1 + (t / 240.0) as usize) && fits("aa") && !sites.iter().any(|s| s.role == "aa") && !self.bot_flak(owner) {
                want = Some("aa".into());
            }
            // Robots at the limit of their bandwidth: more of that before more of
            // anything else, and the power for it first.
            if want.is_none() && robots && t > 200.0 && has("datacenter") < 5 && !sites.iter().any(|s| matches!(s.role, "power" | "datacenter")) {
                let (cap, used) = self.bandwidth(owner);
                let role = if spare < 6 { "power" } else { "datacenter" };
                if used + 2 >= cap && fits(role) {
                    want = Some(role.into());
                }
            }
            // Lasting income before the supply runs dry: a second income
            // building once 60% of it is left, a third at 30%.
            if want.is_none() && a.supply0 > 0 {
                let left = self.supply_share() * 100 / a.supply0;
                let wanted = 1 + usize::from(left < 60) + usize::from(left < 30);
                let role = ["market", "dropzone", "datacenter", "cyber", "gas", "pit", "uor"].into_iter().find(|r| {
                    has(r) > 0 && f["builds"].as_array().is_some_and(|b| b.iter().any(|x| x == r))
                });
                if let Some(role) = role.filter(|r| has(r) < wanted && fits(r)) {
                    want = Some(role.to_owned());
                }
            }
            if want.is_none() {
                let mut need: BTreeMap<&str, usize> = BTreeMap::new();
                for role in &a.build_order {
                    let n = need.entry(role.as_str()).or_default();
                    *n += 1;
                    if has(role) < *n && fits(role) {
                        want = Some(role.clone());
                        break;
                    }
                }
            }
            // Strategic buildings wait until the army can hold the line.
            let req_ok = |g: &Game, role: &str| {
                building_def(role).is_some_and(|b| g.requirements_met(owner, b.get("req")))
            };
            if want.is_none()
                && d.powers
                && has("intel") == 0
                && fits("intel")
                && t > 450.0
                && bulk >= 8
                && req_ok(self, "intel")
            {
                want = Some("intel".into());
            }
            if want.is_none()
                && d.powers
                && has("super") == 0
                && fits("super")
                && has("intel") > 0
                && t > 690.0
                && bulk >= 12
                && req_ok(self, "super")
            {
                want = Some("super".into());
            }
            // With a full purse, a gun at each site it holds away from home. Who
            // has no tanks needs them there sooner.
            if want.is_none() && sharp && credits > if on_foot { 1_100 } else { FLUSH } && t > 300.0 && has("turret") < 16 && fits("turret") {
                let held = self.objectives.iter().filter(|o| o.owner == Some(owner)).map(|o| (f64::from(o.x) / 1000.0, f64::from(o.z) / 1000.0));
                let safe = |p: (f64, f64)| !self.entities.values().any(|e| self.players[e.owner].team != team && e.spec.damage > 0 && dist(f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0, p.0, p.1) < 50.0 && self.sees(team, e));
                post = held
                    .filter(|&p| dist(p.0, p.1, base.0, base.1) > 45.0 && !buildings.iter().any(|b| b.role == "turret" && dist(b.x, b.z, p.0, p.1) < 28.0) && safe(p))
                    .min_by(|p, q| dist(p.0, p.1, base.0, base.1).total_cmp(&dist(q.0, q.1, base.0, base.1)));
                want = post.map(|_| "turret".into());
            }
            // A Hard bot with money to burn adds factories rather than sit on it.
            let rich = sharp && credits > 7000;
            if want.is_none() && credits > 2500 + a.saving && a.extra < if credits > FLUSH && sharp { 30 } else if rich { 18 } else { 10 } {
                let skip = [
                    "ied",
                    "decoy",
                    "turret",
                    "aa",
                    "super",
                    "intel",
                    "bunker",
                    "tower",
                    "traps",
                    "navalyard",
                    "hillgun",
                ];
                let late: Vec<String> = f["builds"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .filter(|r| has(r) == 0 && !skip.contains(r) && fits(r))
                    .filter(|r| {
                        building_def(r)
                            .and_then(|b| b["excl"].as_str())
                            .is_none_or(|x| has(x) == 0)
                    })
                    .map(str::to_owned)
                    .collect();
                let options: Vec<String> = if late.is_empty() {
                    let extra = if uses_power { "airfield" } else { "tech" };
                    ["factory", "turret", "aa", "barracks", extra]
                        .into_iter()
                        .filter(|r| has(r) < if matches!(*r, "turret" | "aa") { 6 } else if rich && matches!(*r, "factory" | "barracks") { 5 } else { 3 } && fits(r))
                        .filter(|r| !robots || can_build_role(f, r))
                        .map(str::to_owned)
                        .collect()
                } else {
                    late
                };
                if !options.is_empty() {
                    let i = (self.bot_random() * options.len() as f64) as usize;
                    want = Some(options[i.min(options.len() - 1)].clone());
                }
            }
            if want.is_none()
                && d.powers
                && has("super") == 0
                && fits("super")
                && t > 600.0
                && credits > 6500
                && bulk >= 10
                && req_ok(self, "super")
            {
                want = Some("super".into());
            }
            if let Some(role) = want.clone() {
                if building_def(&role)
                    .and_then(|b| b["excl"].as_str())
                    .is_some_and(|x| has(x) > 0)
                {
                    want = None;
                }
            }
            if let Some(mut role) = want {
                let wanted = role.clone();
                // Build a missing prerequisite first.
                for _ in 0..3 {
                    let Some(req) = building_def(&role).and_then(|b| b.get("req")) else {
                        break;
                    };
                    let reqs: Vec<&str> = match req {
                        Value::String(s) => vec![s.as_str()],
                        Value::Array(v) => v.iter().filter_map(Value::as_str).collect(),
                        _ => break,
                    };
                    if reqs.is_empty() || reqs.iter().any(|r| has(r) > 0) {
                        break;
                    }
                    role = reqs[0].to_owned();
                }
                if let Some(dd) = building_def(&role) {
                    let cost = self.cost_for(owner, dd);
                    let allowed = self.requirements_met(owner, dd.get("req"));
                    if allowed && credits < cost {
                        a.save = cost;
                        a.save_core = has(&role) == 0 && matches!(role.as_str(), "barracks" | "factory" | "depot") || a.lack.as_ref().is_some_and(|l| l.0 == role);
                    }
                    if allowed && credits >= cost {
                        let mut spot = None;
                        let kept = a.runway.iter().copied().find(|&(x, z, _)| role == "airfield" && self.explored(team, x, z));
                        let strips: &[Footprint] = if role == "airfield" { &[] } else { &strips };
                        if let Some((x, z)) = stock.filter(|_| role == "depot") {
                            spot = self.bot_find_spot(owner, dd, x, z, 10.0, 26.0, 1, 1.0, strips);
                        } else if role == "depot" && post.is_none() {
                            let depots: Vec<(f64, f64)> = buildings
                                .iter()
                                .filter(|b| b.role == "depot")
                                .map(|b| (b.x, b.z))
                                .collect();
                            // The way is only worked out to the nearest few.
                            let away = |p: &&super::ResourcePile| dist(f64::from(p.x) / 1000.0, f64::from(p.z) / 1000.0, base.0, base.1);
                            let mut piles: Vec<&super::ResourcePile> = self.piles.iter().filter(|p| p.amount > 1500).collect();
                            piles.sort_by(|p, q| away(p).total_cmp(&away(q)));
                            piles.truncate(6);
                            let best = piles
                                .into_iter()
                                .map(|p| {
                                    let (px, pz) =
                                        (f64::from(p.x) / 1000.0, f64::from(p.z) / 1000.0);
                                    let mut score = if gate.is_some() { self.bot_march(base, (px, pz)) } else { dist(px, pz, base.0, base.1) };
                                    if depots.iter().any(|&(x, z)| dist(x, z, px, pz) < 26.0) {
                                        score += 400.0;
                                    }
                                    for h in homes.values() {
                                        if dist(px, pz, h.0, h.1) < 60.0 {
                                            score += 300.0;
                                        }
                                    }
                                    (score, px, pz)
                                })
                                .min_by(|p, q| p.0.total_cmp(&q.0));
                            if let Some((_, px, pz)) = best {
                                spot = self.bot_find_spot(owner, dd, px, pz, 10.0, 26.0, 1, 1.0, strips);
                            }
                        } else if role == "turret" {
                            let dir = match a.danger_from.filter(|_| smart && t - a.danger_at < 240.0) {
                                Some(p) => {
                                    let len = dist(p.0, p.1, base.0, base.1).max(1.0);
                                    self.bot_turn(((p.0 - base.0) / len, (p.1 - base.1) / len), 0.7)
                                }
                                None => self.bot_turn(fdir, 1.6),
                            };
                            let at = gate.filter(|_| smart).map_or((base.0 + dir.0 * 26.0, base.1 + dir.1 * 26.0), |g| ramp_flank(g, has("turret")));
                            let (at, from) = post.map_or((at, 0.0), |p| (p, 9.0));
                            spot = self.bot_find_spot(
                                owner,
                                dd,
                                at.0,
                                at.1,
                                from,
                                from + 16.0,
                                1,
                                1.0,
                                strips,
                            );
                        } else if role == "aa" {
                            spot =
                                self.bot_find_spot(owner, dd, base.0, base.1, 12.0, 30.0, 1, 1.0, strips);
                        }
                        if spot.is_none() && kept.is_none() && KEY.contains(&role.as_str()) {
                            spot = self.bot_lot(owner, dd, base.0, base.1, strips, true);
                        }
                        if spot.is_none() && kept.is_none() {
                            spot =
                                self.bot_find_spot(owner, dd, base.0, base.1, 16.0, 92.0, 2, 1.0, strips);
                        }
                        if spot.is_none() && kept.is_none() {
                            spot =
                                self.bot_find_spot(owner, dd, base.0, base.1, 12.0, 70.0, 1, 0.45, strips);
                        }
                        // The first of a kind goes before the airfield.
                        if spot.is_none() && !strips.is_empty() && has(&role) == 0 {
                            spot = self.bot_find_spot(owner, dd, base.0, base.1, 12.0, 70.0, 1, 0.45, &[]);
                        }
                        let squeezed = kept.or_else(|| if spot.is_none() && sharp && role == "airfield" { self.bot_squeeze(owner, dd, base, &[], true) } else { None });
                        if let Some((x, z)) = spot.or(squeezed.map(|s| (s.0, s.1))) {
                            let id = dd["id"].as_str().unwrap_or_default().to_owned();
                            let rot = squeezed.map_or_else(|| self.bot_facing(owner, dd, x, z, if role == "turret" { front } else { fdir }), |s| s.2);
                            let ok = self
                                .command(
                                    owner,
                                    Command::Construct {
                                        builders: vec![idle[0].id],
                                        building_id: id,
                                        x,
                                        z,
                                        rot,
                                    },
                                )
                                .is_ok();
                            if ok && !a.build_order.contains(&role) {
                                a.extra += 1;
                            }
                            // Refused: don't ask for the same thing for ever.
                            if !ok {
                                a.no_room.insert(role, t + 20.0);
                                a.no_room.insert(wanted, t + 20.0);
                            }
                        } else {
                            // Get on with something else meanwhile.
                            a.no_room.insert(role, t + 60.0);
                            a.no_room.insert(wanted, t + 60.0);
                        }
                    }
                }
            }
        } else if let Some(builder) = idle.iter().find(|b| b.idle()) {
            if let Some(b) = buildings
                .iter()
                .find(|b| b.done && b.hp * 10 < b.max_hp * 6 && !working(b))
            {
                let _ = self.command(
                    owner,
                    Command::Work {
                        builders: vec![builder.id],
                        building: b.id,
                    },
                );
            }
        }

        // A gun over a site or a siege below. `bot_misc` has the builders when
        // its turn comes.
        if smart && t <= a.misc_at {
            let free = |b: &&&Seen| !assigned.contains(&b.id) && self.entities.get(&b.id).is_some_and(|e| matches!(e.order, Order::Idle));
            if let Some(b) = builders.iter().find(free).map(|b| b.id) {
                self.bot_hill_guns(owner, a, b, base, foe_home);
            }
        }

        // Economy units from the headquarters: a second builder early on
        // (inside 90 s on hard), haulers per depot.
        let builder_id = f["builder"].as_str().unwrap_or_default();
        let hauler_id = f["hauler"].as_str().unwrap_or_default();
        let piles_left = self.piles.iter().any(|p| p.amount > 0);
        // Enough haulers to make this seat's share of the supply last
        // about a quarter of an hour, not as many as the depots take:
        // each makes some six trips a minute. Depots put up for the army's
        // sake call for no more of them.
        let depots = has("depot");
        let planned = a.build_order.iter().filter(|r| *r == "depot").count().max(1);
        let per_minute = i64::from(super::catalog_unit_capacity(Some(hauler_id))).max(40) * 6;
        let paced = (self.supply_share() / (per_minute * HAUL_MINUTES)).max(3) as usize;
        let want_haulers = (d.haul * depots.clamp(1, planned)).min(14).min(paced);
        // Those who go on to other supplies have work for every truck.
        let moves_on = sharp && playbook::of(&self.players[owner].general).is_some_and(|b| b.moves_on());
        let extra = !moves_on && buildings.iter().filter(|b| b.done && b.role == "depot").count() > planned;
        self.bot_spare_trucks(owner, a, &haulers, extra, want_haulers, base);
        if let Some(hq) = hq.filter(|h| h.done && h.queue.len() < 2) {
            let queued = |id: &str| hq.queue.iter().filter(|q| *q == id).count();
            let second_at = if d.prod >= 1.0 {
                55.0 + owner as f64 * 6.0
            } else {
                170.0
            };
            let mines = self.material() == Some(materials::Material::Metal) && d.prod > 0.7;
            let builders_wanted = if d.prod > 0.7 && t > second_at { 2 } else { 1 } + usize::from(mines && t > second_at + 60.0);
            if builders.len() + queued(builder_id) < builders_wanted && !self.left_alone(owner, builder_id) {
                let _ = self.command(
                    owner,
                    Command::Train {
                        building: hq.id,
                        unit_id: builder_id.to_owned(),
                    },
                );
            } else if piles_left
                && haulers.len() + queued(hauler_id) < want_haulers
                && (depots > 0 || haulers.len() < 2)
            {
                let _ = self.command(
                    owner,
                    Command::Train {
                        building: hq.id,
                        unit_id: hauler_id.to_owned(),
                    },
                );
            }
        }
        // Broke with no builder (or no hauler while supply is left): sell a
        // spare building to buy one.
        if hq.is_some_and(|h| h.done && h.queue.is_empty()) {
            let builder_cost = catalog
                .unit(builder_id)
                .map_or(0, |u| self.cost_for(owner, u));
            let hauler_cost = catalog
                .unit(hauler_id)
                .and_then(|u| u["cost"].as_f64())
                .unwrap_or(0.0) as i32;
            let spare = |roles: &[&str]| {
                buildings
                    .iter()
                    .find(|b| b.done && roles.contains(&b.role))
                    .map(|b| b.id)
            };
            if builders.is_empty() && credits < builder_cost {
                if let Some(b) = spare(&["aa", "turret", "relay", "tech", "airfield", "power"]) {
                    let _ = self.command(owner, Command::Sell { building: b });
                }
            } else if haulers.is_empty() && credits < hauler_cost && piles_left {
                if let Some(b) = spare(&["relay", "tech", "airfield", "aa", "turret"]) {
                    let _ = self.command(owner, Command::Sell { building: b });
                }
            }
        }
        // Trucks get out of the way of an attack and wait behind the base.
        let look = !smart || self.tick % 30 < 15;
        let danger = if drilled && look { self.bot_danger(owner, base) } else { None };
        let mut shut = false;
        if let Some(d) = danger.as_ref().filter(|d| sharp && d.force > 900.0) {
            let near = |x: f64, z: f64, r: f64| dist(x, z, d.at.0, d.at.1) < r;
            let len = dist(base.0, base.1, d.at.0, d.at.1).max(1.0);
            let safe = (base.0 + (base.0 - d.at.0) / len * 16.0, base.1 + (base.1 - d.at.1) / len * 16.0);
            shut = haulers.iter().any(|h| h.idle()) && self.piles.iter().filter(|p| p.amount > 0).map(|p| (f64::from(p.x) / 1000.0, f64::from(p.z) / 1000.0)).min_by(|p, q| dist(p.0, p.1, base.0, base.1).total_cmp(&dist(q.0, q.1, base.0, base.1))).is_some_and(|p| near(p.0, p.1, 42.0));
            let ids: Vec<EntityId> = haulers.iter().filter(|h| !h.idle() && !matches!(h.order, Order::Move { .. }) && near(h.x, h.z, 34.0)).map(|h| h.id).collect();
            if !ids.is_empty() {
                let _ = self.command(owner, Command::Move { ids, x: milli(safe.0), z: milli(safe.1) });
            }
        }
        if moves_on && self.tick % 60 < 15 {
            self.bot_short_ways(owner, &haulers);
        }
        let idle_haulers: Vec<EntityId> =
            haulers.iter().filter(|h| h.idle() && !a.benched.contains(&h.id)).map(|h| h.id).collect();
        if piles_left && look && !shut && !idle_haulers.is_empty() {
            let _ = self.command(
                owner,
                Command::Haul {
                    ids: idle_haulers,
                    pile: None,
                },
            );
        }

        // Army production, weighted by the faction's armyW table. The cap
        // grows with time and with money in the bank.
        let credits = self.players[owner].credits;
        let usual = d.army_cap
            + (t / 150.0).floor() as usize * 2
            + (((credits - 4000).max(0) / 2500) as usize * 2).min(16);
        // Money nobody spends wins nothing: up to four tenths more.
        let flush = sharp && credits > FLUSH;
        let cap = if flush { usual * (110 + ((credits - FLUSH) / 1000).min(if sharp { 60 } else { 30 }) as usize) / 100 } else { usual };
        let enemy_drones = enemies.iter().any(|&q| {
            self.players[q].faction.has_trait("drones") || self.has_completed_role(q, "wolfbay")
        });
        // Factions of cheap masses (no grid, or a standing cost cut) keep a bigger floor.
        let masses = self.players[owner].faction.has_trait("rubble")
            || self.players[owner].faction.has_trait("mass")
            || super::powers::faction_mod(self.players[owner].faction, "cost", &serde_json::json!({ "tags": ["inf"] }), None) < 0.9;
        let army_floor = if masses {
            30.min(12 + (t / 40.0) as usize)
        } else {
            14.min(4 + (t / 100.0) as usize)
        };
        let want_cash = a.save.max(a.rsave);
        let calm = (!hot || bulk >= 14) && bulk >= army_floor;
        // A missing factory or barracks is saved for even with a thin army:
        // otherwise the money all goes into units that die and it never comes.
        let reserve = if want_cash > 0
            && (calm || a.save_core && bulk >= 4 || bulk >= 5 && self.raid_to_come(owner))
        {
            want_cash
        } else if sites.is_empty() {
            200
        } else {
            0
        } + if calm { a.keel } else { 0 };
        if sharp {
            self.bot_watch(team, a);
        }
        let (bw_cap, bw_used) = self.bandwidth(owner);
        let worth: f64 = self
            .entities
            .values()
            .filter(|e| e.owner == owner && e.kind == EntityKind::Unit && e.spec.damage > 0)
            .map(|e| f64::from(e.spec.cost))
            .sum();
        if t >= a.scan_at + 2.0 {
            self.bot_scan(owner, a, &enemies, worth, t);
        }
        if bulk + jets.len() < cap && worth < d.worth.0 + d.worth.1 * t / 60.0 {
            let per_building = if flush { 3 } else if d.prod > 1.0 { 2 } else { 1 };
            let general = self.players[owner].general.clone();
            let own = |def: &Value| !general.is_empty() && def["gen"] == general.as_str();
            // Not without a stand to put it on.
            let stands = |g: &Game, b: EntityId, def: &Value| !truthy(&def["jet"]) || g.free_pad(owner, Some(b)).is_some_and(|(at, _)| at == b);
            let weigh = |g: &Game, def: &Value| {
                let id = def["id"].as_str().unwrap_or("");
                // Armed newcomers without a weight of their own count as one.
                let weight = f["armyW"][id].as_f64().or_else(|| def["w"].is_object().then_some(1.0)).filter(|w| *w > 0.0)?;
                // Each nation's opening leans the mix its own way.
                let weight = weight * g.opening_army_w(owner, id);
                // And each general leans on the machines nobody else has.
                let weight = if own(def) { weight * 2.5 } else { weight };
                // What the mine or the chip plant pays for goes first, before the store is full.
                let weight = if def["mat"].is_string() { weight * if g.players[owner].stock * 2 >= super::materials::STORE { 9.0 } else { 4.0 } } else { weight };
                // The more so on what his own ability lives on.
                let weight = weight * g.edge(owner).and_then(|e| e["army"][id].as_f64()).unwrap_or(1.0);
                // Without tanks of his own he needs men who stop them.
                let weight = if tagged(def, "at") && playbook::of(&general).is_some_and(|b| b.on_foot()) { weight * 1.6 } else { weight };
                // and on the kinds of unit he does better than others.
                let better = general_edge(&general, def);
                Some(weight * (better * better).clamp(1.0, 2.2))
            };
            // With a few machines of star metal or chips out, enough for the next upgrade is put by.
            let put_by = {
                let made = self.entities.values().filter(|e| e.owner == owner && e.kind == EntityKind::Unit && abilities::unit_def(e).is_some_and(|d| d["mat"].is_string())).count();
                let ups = crate::data::GameCatalog::embedded().raw()["upgrades"][self.players[owner].faction.key()].as_array();
                let open = |u: &&Value| super::materials::ore(u) > 0 && !self.players[owner].upgrades.contains(u["id"].as_str().unwrap_or("")) && self.upgrade_open(owner, u);
                if made < 4 || self.material().is_none() { 0 } else { ups.into_iter().flatten().filter(open).map(super::materials::ore).min().unwrap_or(0) }
            };
            // Whether it wants another of these from that building at all.
            let open = |g: &Game, b: &Seen, def: &Value| {
                if !g.may_field(owner, def) || !g.requirements_met(owner, def.get("req")) || sharp && !stands(g, b.id, def) || def["mat"].is_string() && g.players[owner].stock < super::materials::ore(def) + put_by {
                    return false;
                }
                let n = count(def["id"].as_str().unwrap_or(""));
                let has_k = |k: &str| truthy(&def[k]);
                // Three specialists earn at home; later ones go out.
                if (has_k("sup") || has_k("income"))
                    && n >= if has_k("income") {
                        3 + if has_k("subv") && t > 420.0 { 2 } else { 0 }
                    } else {
                        1 + usize::from(t > 480.0)
                    }
                {
                    return false;
                }
                // Medics and snipers support an army; they are not one.
                if ((has_k("heal") && !def["w"].is_object()) || has_k("ghillie"))
                    && n >= 1 + army.len() / if has_k("ghillie") { 10 } else { 8 }
                {
                    return false;
                }
                // Three engineers or spotters do: a short roster must not
                // fill its queue with them.
                if (sharp || g.lean(owner)) && (has_k("eng") || has_k("paint") && !def["w"].is_object()) && n >= 3 {
                    return false;
                }
                // Robot tanks need crewed ones to lead them, tank escorts
                // something to escort.
                let crewed = || all_units.iter().filter(|u| tagged(u.def, "tank") && !u.def["leash"].is_number()).count();
                if def["leash"].is_number() && (n + 1) * 2 > crewed() || def["escort"].as_u64().is_some_and(|k| (n + 1) * k as usize > crewed()) {
                    return false;
                }
                if has_k("hpm") && (!enemy_drones || t < 300.0) {
                    return false;
                }
                if def["w"]["proj"] == "tunnel" && n >= 3 {
                    return false;
                }
                // Two spy balloons are enough to keep an enemy base offline.
                if def["spy"].is_object() && n >= 2 {
                    return false;
                }
                let bw = def["bw"].as_i64().unwrap_or(0) as i32;
                if bw > 0 && bw_used + bw > bw_cap {
                    return false;
                }
                // No more helicopters than there are men to fill them.
                if sorties::is_ride(def) && g.enough_rides(owner) {
                    return false;
                }
                let based = || jets.iter().chain(autos.iter()).filter(|j| j.base == Some(b.id)).count();
                !has_k("jet") || based() + b.queue.len() < 4
            };
            // A sharp bot spends its army's money the way its general would.
            let plan = playbook::of(&general).filter(|_| sharp).map(|book| {
                let mut offers = Vec::new();
                for b in buildings.iter().filter(|b| b.done && b.role != "hq") {
                    for def in f["trains"][b.role].as_array().into_iter().flatten().filter_map(Value::as_str).filter_map(|id| catalog.unit(id)) {
                        if let Some(weight) = weigh(self, def).filter(|_| open(self, b, def)) {
                            let liking = weight / (count(def["id"].as_str().unwrap_or("")) as f64 + 1.0);
                            offers.push(playbook::Offer { def, liking, cost: self.cost_for(owner, def), free: b.queue.len() < per_building });
                        }
                    }
                }
                (book, self.bot_plan(owner, a, book, &all_units, &buildings, &offers, enemy_air, flush, flush && (bulk + jets.len()) * 10 > cap * 7, t))
            });
            for b in &buildings {
                if !b.done || b.queue.len() >= per_building || b.role == "hq" {
                    continue;
                }
                let Some(list) = f["trains"][b.role].as_array() else {
                    continue;
                };
                let mut best: Option<(&Value, f64, i32)> = None;
                let mut top: Option<(&Value, f64)> = None;
                for id in list.iter().filter_map(Value::as_str) {
                    let Some(def) = catalog.unit(id) else {
                        continue;
                    };
                    let Some(weight) = weigh(self, def).filter(|_| open(self, b, def)) else {
                        continue;
                    };
                    let n = count(id);
                    let has_k = |k: &str| truthy(&def[k]);
                    let cost = self.cost_for(owner, def);
                    let aa = tagged(def, "aa");
                    let mut score = weight
                        * if has_k("hpm") { 3.0 } else { 1.0 }
                        * if aa && enemy_air && plan.is_none() { 2.2 } else { 1.0 }
                        / (n as f64 + 1.0)
                        * (0.7 + self.bot_random() * 0.6);
                    let list_cost = def["cost"].as_f64().unwrap_or(0.0);
                    score *= if def.get("req").is_some() {
                        1.0 + (t / 240.0).min(2.5)
                    } else {
                        1.0
                    } * if list_cost < 400.0 && !has_k("capt") && plan.is_none() {
                        (1.0 - t / 800.0).max(0.3)
                    } else {
                        1.0
                    };
                    if flush {
                        score *= (list_cost / 800.0).clamp(0.4, 2.0);
                    }
                    if sharp {
                        score *= super::waves::counters(def, &a.seen_army);
                    }
                    if a.men_short && has_k("capt") && list_cost < 400.0 {
                        score *= 4.0;
                    }
                    // A base on high ground is taken from the air and from afar.
                    if uphill {
                        let (air, far) = if sharp { (1.6, 1.35) } else { (1.25, 1.15) };
                        score *= if has_k("fly") && def["w"].is_object() {
                            air
                        } else if tagged(def, "arty") {
                            far
                        } else {
                            1.0
                        };
                    }
                    let mut leave = reserve;
                    if let Some((book, plan)) = &plan {
                        if plan.crowded(a, book, def, n + buildings.iter().flat_map(|b| &b.queue).filter(|q| *q == id).count()) {
                            continue;
                        }
                        let class = playbook::class_of(def);
                        score *= plan.pull(class);
                        if !(a.men_short && has_k("capt") && list_cost < 400.0 && plan.few_men()) {
                            leave += plan.leave(class, hot);
                        }
                    } else if list_cost < 250.0 && !has_k("capt") && n >= 4 || def["armor"] == "inf" && list_cost < 350.0 && n >= 6 + (t / 100.0) as usize {
                        continue;
                    }
                    if top.is_none_or(|(_, s)| score > s) {
                        top = Some((def, score));
                    }
                    if credits < cost + leave {
                        score *= 0.01;
                    }
                    if best.is_none_or(|(_, s, _)| score > s) {
                        best = Some((def, score, leave));
                    }
                }
                if let (Some((bd, ..)), Some((td, _))) = (best, top) {
                    if bd["id"] != td["id"]
                        && !(a.men_short && truthy(&bd["capt"]))
                        && self.cost_for(owner, bd) * 10 < self.cost_for(owner, td) * 6
                        && army.len() >= 6
                        && self.bot_random() < 0.75
                    {
                        best = None;
                    }
                }
                if let Some((def, _, leave)) = best {
                    if credits >= self.cost_for(owner, def) + leave {
                        let done = self.command(
                            owner,
                            Command::Train {
                                building: b.id,
                                unit_id: def["id"].as_str().unwrap_or_default().to_owned(),
                            },
                        );
                        if done.is_ok() {
                            let class = playbook::class_of(def);
                            *a.bought.entry(def["id"].as_str().unwrap_or_default().to_owned()).or_default() += def["cost"].as_f64().unwrap_or(0.0);
                            if plan.as_ref().is_some_and(|p| p.1.wished(class)) {
                                a.save_since = t;
                            }
                        }
                    }
                }
                // New units gather at the rally point, re-picked now and then.
                let rally = self.entities.get(&b.id).and_then(|e| e.rally);
                if rally.is_none() || self.tick % 90 < 15 {
                    let (x, z) = self.parade(owner, gather, front);
                    let _ = self.command(
                        owner,
                        Command::Rally {
                            building: b.id,
                            x: milli(x),
                            z: milli(z),
                        },
                    );
                }
            }
        }

        self.bot_jump(owner, a, base, t);

        // Commitments, kits, support units, drones, base works and garrisons.
        if t > a.misc_at {
            a.misc_at = t + 6.0;
            self.bot_hold(owner, level, a, &army, base, foe_home, t);
            self.bot_misc(
                owner,
                level,
                a,
                &Inventory {
                    buildings: &buildings,
                    army: &army,
                    support: &support,
                    autos: &autos,
                    earners: &earners,
                    idle: &idle,
                    sites: sites.len(),
                },
                base,
                gather,
                fdir,
                foe,
                foe_home,
                start,
                t,
            );
        }

        // Defence: what comes near is met with as much as it takes. Whoever
        // shells the base from out of sight draws half the home army, and parked
        // jets take off at the shooter.
        if let Some(d) = &danger {
            self.bot_guard(owner, a, &army, d, base);
            a.danger_at = t;
            a.danger_from = Some(d.at);
        }
        if let (Some(at), Some(src)) = (al_at, al_src) {
            if dist(at.0, at.1, base.0, base.1) < 80.0 {
                let mut ids: Vec<EntityId> = army
                    .iter()
                    .filter(|e| {
                        !matches!(a.stance.get(&e.id), Some(Stance::Attack | Stance::Landing | Stance::Raid | Stance::Hold | Stance::Ground))
                            && !e.targeting()
                            && (e.idle()
                                || (matches!(e.order, Order::Move { .. })
                                    && a.stance.get(&e.id) != Some(&Stance::Capture)))
                            && dist(e.x, e.z, at.0, at.1) > 10.0
                    })
                    .map(|e| e.id)
                    .collect();
                if drilled {
                    let far = dist(src.0, src.1, base.0, base.1) > 110.0;
                    ids.truncate(if t - a.danger_at < 5.0 || far { 0 } else { ids.len().div_ceil(2) });
                }
                if !ids.is_empty() {
                    let _ = self.command(
                        owner,
                        Command::AttackMove {
                            ids,
                            x: milli((at.0 + src.0) / 2.0),
                            z: milli((at.1 + src.1) / 2.0),
                        },
                    );
                }
                let ready: Vec<EntityId> = jets
                    .iter()
                    .filter(|j| j.parked && j.armed_full && !j.hunts())
                    .map(|j| j.id)
                    .collect();
                if !ready.is_empty() {
                    let _ = self.command(
                        owner,
                        Command::AttackMove {
                            ids: ready,
                            x: milli(src.0),
                            z: milli(src.1),
                        },
                    );
                }
            }
        }

        // A wave that is away while the base itself is being overrun comes
        // home, unless it is winning where it is.
        if let Some(d) = danger.as_ref().filter(|d| t - a.recall_at > 30.0 && d.force > 1200.0 && dist(d.from.0, d.from.1, base.0, base.1) < 95.0) {
            let away: Vec<&Seen> = army.iter().copied().filter(|e| matches!(a.stance.get(&e.id), Some(Stance::Attack | Stance::Raid)) && dist(e.x, e.z, d.at.0, d.at.1) > 40.0).collect();
            let home: f64 = army.iter().filter(|e| !a.stance.contains_key(&e.id)).map(|e| super::threat::strength(e)).sum();
            if !away.is_empty() && d.force > home * 0.8 {
                let (ours, theirs) = self.bot_odds(team, &away);
                if theirs < 500.0 || ours < theirs * 1.6 {
                    a.recall_at = t;
                    let ids: Vec<EntityId> = away.iter().map(|e| e.id).collect();
                    for id in &ids {
                        a.stance.remove(id);
                    }
                    let _ = self.command(owner, Command::AttackMove { ids, x: milli(d.at.0), z: milli(d.at.1) });
                }
            }
        }
        if let Some(at) = al_at.filter(|_| !drilled) {
            if t - a.recall_at > 60.0 && dist(at.0, at.1, base.0, base.1) < 45.0 {
                let away: Vec<EntityId> = army
                    .iter()
                    .filter(|e| {
                        a.stance.get(&e.id) == Some(&Stance::Attack)
                            && !e.flag("fly")
                            && dist(e.x, e.z, base.0, base.1) > 70.0
                    })
                    .map(|e| e.id)
                    .collect();
                let home_value: f64 = army
                    .iter()
                    .filter(|e| {
                        a.stance.get(&e.id) != Some(&Stance::Attack)
                            && dist(e.x, e.z, base.0, base.1) < 60.0
                    })
                    .map(|e| e.cost())
                    .sum();
                let foe_value: f64 = self
                    .entities
                    .values()
                    .filter(|e| {
                        e.kind == EntityKind::Unit
                            && self.players[e.owner].team != team
                            && self.sees(team, e)
                            && dist(f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0, at.0, at.1)
                                < 40.0
                    })
                    .filter_map(abilities::unit_def)
                    .filter(|d| d["w"].is_object())
                    .map(|d| d["cost"].as_f64().unwrap_or(0.0))
                    .sum();
                if away.len() >= 3 && foe_value > home_value * 1.5 && foe_value > 2500.0 {
                    a.recall_at = t;
                    a.last_wave = t;
                    for id in &away {
                        a.stance.remove(id);
                    }
                    let _ = self.command(
                        owner,
                        Command::AttackMove {
                            ids: away,
                            x: milli(at.0),
                            z: milli(at.1),
                        },
                    );
                }
            }
        }

        // Attack waves. Logistics strain sends smaller waves sooner.
        let defenders: Vec<&Seen> = army
            .iter()
            .copied()
            .filter(|e| !a.stance.contains_key(&e.id))
            .collect();
        let mut attackers: Vec<&Seen> = army
            .iter()
            .copied()
            .filter(|e| a.stance.get(&e.id) == Some(&Stance::Attack))
            .collect();
        // A truck stuck behind a wall is no wave: the rest does not wait for it.
        if drilled && t - a.sent_at > 60.0 && !attackers.is_empty() && attackers.iter().map(|e| e.cost()).sum::<f64>() < army.iter().map(|e| e.cost()).sum::<f64>() * 0.1 {
            for e in attackers.drain(..) {
                a.stance.remove(&e.id);
            }
        }
        let defence_value: f64 = defenders.iter().map(|e| e.cost()).sum();
        let tech_value: f64 = defenders
            .iter()
            .filter(|e| e.def.get("req").is_some())
            .map(|e| e.cost())
            .sum();
        let strained = self.players[owner].strain.band >= 1;
        let full = army.len() + jets.len() + 1 >= cap || strained;
        let ready = defence_value + tech_value * 0.6 >= a.wave_value || full;
        let wave_size = if strained {
            (a.wave as usize).min(10)
        } else {
            a.wave as usize
        };
        let press = sharp
            && t > 420.0
            && playbook::of(&self.players[owner].general).is_some_and(|b| b.presses())
            && a.foe.is_some_and(|q| self.players[q].bot.is_some() && a.rivals.get(&q).is_some_and(|r| worth > r.army * 1.7));
        let late = drilled && (press || t > super::threat::late(level));
        // Whoever has a full army and the money for the next one does not rest,
        // and nobody rests long once it is about finishing.
        // Once buildings give way whoever holds back only gives the other side time.
        let all_in = drilled && self.final_offensive() >= ALL_IN;
        let gap = d.gap * if all_in { 0.35 } else if strained || drilled && full && credits > 9000 { 0.5 } else if late { 0.65 } else { 1.0 };
        // How long it has been able to go again.
        let waited = t - a.first.max(a.last_wave + gap);
        let beaten = |a: &BotMemory, q: usize| a.rivals.get(&q).is_some_and(|r| r.army < 1800.0);
        let mut launched = false;
        if attackers.is_empty() && smart && enemies.len() > 1 && t >= a.judge_at && a.muster == 0.0 {
            // Nobody out: a good time to look round again.
            a.won = false;
            a.judge_at = t + 12.0;
            let q = self.bot_pick(owner, level, a, &homes, start, defence_value * 0.75, t);
            if q.is_some() && q != a.foe {
                a.foe = q;
                a.foe_at = t;
                a.goal = None;
            }
        }
        if attackers.is_empty() {
            a.call = None;
        }
        // Somebody to finish off comes before anything else.
        if drilled && self.tick % 60 < 15 {
            a.prey = self.bot_prey(owner, level, &homes, start, t);
            if a.prey.is_some() && a.prey != a.foe {
                a.foe = a.prey;
                a.foe_at = t;
                a.goal = None;
            }
        }
        // Squads on their way to sites come in and it all goes together: against
        // whoever is as good as beaten, and from minute twenty, after a while
        // without an attack, at the weakest bot. Never at a person who still plays.
        if a.muster == 0.0 && drilled && attackers.is_empty() && worth > if all_in { 4000.0 } else { 8000.0 } && self.tick % 60 < 15 {
            let who = a.prey.or_else(|| if t > 1200.0 && t - a.sent_at > if all_in { 60.0 } else { 150.0 } { self.bot_weakest(a, team, &homes) } else { None });
            if who.is_some() {
                a.muster = t;
                a.foe = who;
                a.foe_at = t;
                // The rim of the base keeps a tenth of the army, not a third.
                let mut held = 0.0;
                a.perch_at = t + 120.0;
                for e in &army {
                    if a.stance.get(&e.id) == Some(&Stance::Hold) {
                        held += e.cost();
                        if held > worth * 0.1 {
                            a.stance.remove(&e.id);
                            a.posts.remove(&e.id);
                        }
                    }
                }
            }
        } else if !attackers.is_empty() || t - a.muster > 60.0 || a.prey != a.foe && a.foe.is_none_or(|q| self.players[q].bot.is_none()) {
            a.muster = 0.0;
        }
        let able = defence_value * 0.85 + attackers.iter().map(|e| e.cost()).sum::<f64>() * 0.5;
        let call = self.bot_call(owner, level, a, &homes, start, able, t);
        // Nothing follows those who are out while a person is waiting.
        let waiting = !attackers.is_empty() && call.is_some_and(|c| c.2 >= if a.prey.is_some() { 60.0 } else { 0.0 });
        let call = call.filter(|_| attackers.is_empty());
        let foe = call.filter(|c| c.2 >= 0.0).map_or(a.foe.unwrap_or(foe), |c| c.0);
        let ending = a.prey == Some(foe);
        a.calling = call.is_some();
        a.next_size = call.map_or_else(|| self.bot_match(a, foe) * 0.4, |c| c.1);
        let next = match homes.get(&foe) {
            Some(&home) if drilled && self.players[foe].bot.is_some() => self.bot_need(team, foe, self.bot_match(a, foe), home),
            _ => self.visit_most(foe, level, t).unwrap_or(a.next_size),
        };
        a.spare = if !drilled || t < super::threat::OPENING || enemies.iter().any(|&q| self.players[q].bot.is_some()) { 0.0 } else { (army.iter().map(|e| e.cost()).sum::<f64>() * 0.75 - next.max(3000.0) * 1.3).max(0.0) };
        a.plenty = if drilled { defence_value / a.rivals.values().map(|r| r.army * 0.5).fold(next.max(4000.0), f64::max) } else { 0.0 };
        // Early attacks break something at the edge of a base and go home.
        let phase = if press { Phase::Finish } else { super::threat::phase(level, t) };
        let limited = drilled && (phase < Phase::Finish || a.call.is_some_and(|q| self.players[q].bot.is_none()));
        // Well ahead late in the match: go and end it.
        let ahead = press || sharp && t > 840.0 && a.rivals.get(&foe).is_some_and(|r| worth > (r.army + r.guns) * 1.5);
        let waited = if ahead { waited + gap * 0.5 } else { waited };
        // Those who go unseen in the dark, or see through it better than the
        // other side does, come by night and in thick weather.
        let night = if smart && self.theater.live() { self.night_edge(owner, foe) } else { 0 };
        let lurks = smart && self.theater.live() && matches!(self.players[owner].faction, Faction::Ashfall | Faction::Korea) || drilled && night >= 20;
        let waited = if lurks && self.theater.cover(self.tick) { waited + gap * 0.4 } else { waited };
        let edge = drilled && (phase < Phase::Real || call.is_some() || a.call.is_some());
        let mut strike: Vec<&Seen> = defenders.iter().copied().filter(|e| e.hp * 10 > e.max_hp * 6 || e.cost() < 400.0).collect();
        if drilled {
            // Somebody stays at home, more of them after a raid.
            let share: f64 = match (t - a.danger_at < 45.0, late) {
                _ if ending || all_in => 0.1,
                _ if a.muster > 0.0 => 0.15,
                (true, _) => 0.4,
                (false, true) => 0.2,
                (false, false) if call.is_some() => 0.12,
                (false, false) => 0.33,
            };
            // Without gun nests it takes more of them.
            let share = if can_build_role(f, "turret") { share } else { (share * 1.4).min(0.5) };
            strike.sort_by(|p, q| home_guard(q).total_cmp(&home_guard(p)).then(p.id.cmp(&q.id)));
            // Whoever holds a post at home is one of them.
            let posted: f64 = if late && (ending || self.players[foe].bot.is_some()) { army.iter().filter(|e| a.stance.get(&e.id) == Some(&Stance::Hold)).map(|e| e.cost()).sum() } else { 0.0 };
            let mut stay = posted;
            strike.retain(|e| {
                let keep = stay < (defence_value + posted) * share;
                if keep {
                    stay += e.cost();
                }
                !keep
            });
        }
        let spared = smart && (drilled || enemies.len() > 1) && a.rivals.get(&foe).is_some_and(|r| r.spared(level, worth, t)) || phase < Phase::Real && self.trucks_safe(foe);
        // As much of the strike as it takes; the best go first.
        let trim = |strike: &mut Vec<&Seen>, most: f64| {
            let mut sum = 0.0;
            let from = strike.iter().rposition(|e| {
                sum += super::threat::strength(e);
                sum > most
            });
            strike.drain(..from.unwrap_or(0));
        };
        let mut aim = None;
        // With all or nothing at stake it goes in one piece, or bit by bit it
        // is worn down on the way (the muster above).
        let whole = all_in && !ending && self.players[foe].bot.is_some();
        // Too weak for their base, or too busy at home for a wave: after two and
        // a half minutes whoever can go goes for something outside it.
        let idle = t - a.sent_at.max(300.0);
        let mut small = false;
        if drilled && call.is_none() && a.muster == 0.0 && !ending && !whole && attackers.is_empty() && self.tick % 60 < 15 && idle > 150.0 && (self.players[foe].bot.is_some() || t > super::threat::turns(level)) {
            let force: f64 = strike.iter().map(|e| super::threat::strength(e)).sum();
            let safe = danger.as_ref().is_none_or(|d| d.force < (defence_value - strike.iter().map(|e| e.cost()).sum::<f64>()) * 1.2);
            if strike.len() >= 2 && force > 1200.0 && safe && (idle > 210.0 || !self.bot_queue(owner, foe, t)) {
                aim = self.soft_spot(team, foe, gather, Some(force)).or_else(|| if idle > 210.0 { self.soft_spot(team, foe, gather, None) } else { None });
                small = aim.is_some();
            }
        }
        let go = if waiting {
            false
        } else if small {
            true
        } else if let Some((_, most, over, fair)) = call {
            // Decided here by what stands there: enough of us for the base, or
            // after a while of waiting something weaker further out.
            trim(&mut strike, most);
            let force: f64 = strike.iter().map(|e| super::threat::strength(e)).sum();
            let enough = force > fair * 0.8;
            if over >= 0.0 {
                aim = self.soft_spot(team, foe, gather, (!enough).then_some(force));
            }
            over >= 0.0 && t - a.danger_at > 3.0 && strike.len() >= 2 && aim.is_some() && (enough || over > 45.0 && force > 1000.0)
        } else if a.muster > 0.0 {
            let force: f64 = strike.iter().map(|e| super::threat::strength(e)).sum();
            let need = self.bot_need(team, foe, self.bot_match(a, foe), homes[&foe]);
            let since = t - a.muster;
            if force < need * 0.6 {
                aim = self.soft_spot(team, foe, gather, Some(force));
            }
            strike.len() >= 4 && self.tick % 60 < 15 && (force > need * 1.2 && since > 10.0 || force > need * 0.6 && since > 25.0 || since > 45.0)
        } else if ending {
            // Nobody walks after them one by one: the next lot goes once it is
            // a wave of its own.
            let force: f64 = strike.iter().map(|e| super::threat::strength(e)).sum();
            let out: f64 = attackers.iter().map(|e| super::threat::strength(e)).sum();
            strike.len() >= 4 && self.tick % 60 < 15 && (attackers.is_empty() || t - a.sent_at > 40.0 && force > (out * 0.5).max(0.6 * self.bot_need(team, foe, self.bot_match(a, foe), homes[&foe])))
        } else if whole {
            // While a wave is out only another that could do it alone follows, so
            // that whoever is far ahead doesn't finish them with a handful.
            let force: f64 = strike.iter().map(|e| super::threat::strength(e)).sum();
            let out: f64 = attackers.iter().map(|e| super::threat::strength(e)).sum();
            !attackers.is_empty() && self.tick % 60 < 15 && t - a.sent_at > 30.0 && strike.len() >= 6 && force > (self.bot_need(team, foe, self.bot_match(a, foe), homes[&foe]) * 1.2).max(out * 0.5)
        } else if drilled && t < super::threat::turns(level) && self.players[foe].bot.is_none() {
            // A person has his turns.
            false
        } else if spared || smart && enemies.len() > 1 && self.bot_queue(owner, foe, t) {
            false
        } else if !drilled {
            let go = t > a.first && (defenders.len() >= wave_size && ready && t - a.last_wave > gap || beaten(a, foe) && defenders.len() >= 5);
            if go && phase < Phase::Real {
                trim(&mut strike, (self.bot_match(a, foe) * 0.5).max(1500.0));
            }
            go
        } else if self.tick % 60 >= 15 || t - a.danger_at <= 3.0 {
            false
        } else if phase == Phase::Probe {
            false
        } else if phase == Phase::Small {
            // Half of what they have, a little more each time round.
            let most = (self.bot_match(a, foe) * (0.4 + (t - 360.0) / 1000.0)).max(1800.0 + t * 2.0);
            trim(&mut strike, most);
            let force: f64 = strike.iter().map(|e| super::threat::strength(e)).sum();
            attackers.is_empty() && t - a.last_wave > gap * 0.6 && strike.len() >= 3 && force > most * 0.6
        } else {
            // Somebody nobody has been at for a while gets a visit even when it
            // is not a full wave yet.
            let due = !late && self.quiet(foe, t) > super::threat::QUIET && strike.len() >= 5;
            // The second half comes a while after the first, and there is no
            // third: whoever stands through one gets to mend. Only some way
            // into the endgame does everything go that can.
            let paced = !ahead && t < super::threat::late(level) + 240.0;
            let out: f64 = attackers.iter().map(|e| super::threat::strength(e)).sum();
            // Far stronger than they are when it is about finishing: no waiting.
            let open = late && attackers.is_empty() && strike.len() >= 5 && strike.iter().map(|e| super::threat::strength(e)).sum::<f64>() > 1.6 * self.bot_need(team, foe, self.bot_match(a, foe), homes[&foe]);
            if open {
                true
            } else if paced && out > 0.0 && t - a.sent_at < 80.0 {
                false
            } else if waited > 0.0 && defenders.len() >= wave_size && ready || due || late && waited > -gap / 2.0 && beaten(a, foe) && strike.len() >= 4 {
                let force: f64 = strike.iter().map(|e| super::threat::strength(e)).sum();
                let at = self.bot_objective(team, &enemies, Some(foe), gather, edge.then(|| homes[&foe]), late, &a.shunned).map_or(homes[&foe], |o| (o.0, o.1));
                let need = self.bot_need(team, foe, a.rivals.get(&foe).map_or(0.0, |r| r.army), at);
                // The longer it has waited, the worse the odds it takes, and with
                // a full army there is no point in waiting for more.
                let calm = waited.max(0.0) * if full { 2.0 } else { 1.0 } / 300.0;
                let go = force > need * if due { 0.5 } else { (1.1 - calm).max(if late { 0.4 } else { 0.55 }) };
                let all = (self.bot_need(team, foe, self.bot_match(a, foe), at) * if late { 2.0 } else { 1.4 }).max(a.wave_value * 0.6);
                if go && paced {
                    trim(&mut strike, (all * 0.5).min(all - out));
                }
                go && (!paced || out < all * 0.6)
            } else {
                false
            }
        };
        // One wave follows another, not three at a time.
        let mut go = go && a.follow.is_empty() && (ahead || !lurks || !self.theater.cover_soon(self.tick));
        // Whoever sees worse in it sits out the end of a front or of the night.
        go &= ahead || !drilled || night > -20 || !self.theater.clears_soon(self.tick);
        // What has gone for a person already counts, whoever sent it.
        if let Some(most) = self.visit_most(foe, level, t).filter(|_| go && call.is_none()) {
            let mine: f64 = attackers.iter().map(|e| super::threat::strength(e)).sum();
            let theirs: f64 = self.bots.iter().filter(|b| *b.0 != owner && b.1.foe == Some(foe) && b.1.target.is_some()).map(|b| b.1.launch_value).sum();
            trim(&mut strike, most - mine - theirs);
            go = mine + theirs < most * 0.6 && strike.len() >= 2;
        }
        if go && late && sharp && call.is_none() && strike.len() >= 12 {
            // The quick ones go for the supply lines at the same time.
            let quick: Vec<EntityId> = strike.iter().filter(|e| super::waves::raider(e)).take(5).map(|e| e.id).collect();
            if quick.len() >= 2 {
                strike.retain(|e| !quick.contains(&e.id));
                a.raid_next = t;
            }
        }
        if go && call.is_some() {
            a.call = Some(foe);
            a.foe = Some(foe);
            a.foe_at = t;
            a.goal = aim;
            // Whoever joins in belongs to the same visit.
            if !self.bots.values().any(|b| b.call == Some(foe)) {
                self.players[foe].called_at = self.tick;
                self.players[foe].calls += 1;
            }
        }
        if small {
            a.call = Some(foe);
            a.goal = aim;
        }
        if go && a.muster > 0.0 {
            a.goal = aim;
            self.players[foe].called_at = self.tick;
        }
        // Nobody walks into the dark blind: the best sight or radar there is goes along.
        if go && smart && self.theater.live() && self.theater.cover(self.tick) {
            let eyes = |e: &Seen| e.def["id"].as_str().map_or(0, |id| super::theater::thermal(id).max(super::theater::radar(id).0));
            if !strike.iter().any(|e| eyes(e) > 0) {
                strike.extend(defenders.iter().copied().filter(|e| eyes(e) > 0 && !e.flag("fly")).max_by_key(|e| (eyes(e), e.id)));
            }
        }
        // Who is still closing up takes them in.
        let joined = go && late && !attackers.is_empty() && a.stage.is_none();
        if go && !strike.is_empty() {
            a.last_wave = t;
            a.sent_at = t;
            if attackers.is_empty() {
                a.broke = 0;
                a.goal = a.goal.filter(|_| call.is_some() || small || a.muster > 0.0);
                a.sent_score = self.players[foe].hurt_by.get(&owner).copied().unwrap_or(0);
            }
            if call.is_none() && !small {
                a.wave = (a.wave + 2).min(cap as u32).min(20);
                a.wave_value = (a.wave_value + 1500.0 * f64::from(d.wave) / 12.0).min(16000.0);
            }
            for e in &strike {
                a.stance.insert(e.id, Stance::Attack);
                attackers.push(e);
            }
            a.launch_value = attackers.iter().map(|e| e.cost()).sum();
            if let Some(r) = a.rivals.get_mut(&foe) {
                r.hit_at = t;
            }
            launched = true;
        }
        if !attackers.is_empty() && self.tick % 60 < 15 {
            // A beaten wave falls back to regroup (unless the base is under
            // fire), and badly hurt expensive units leave the fight.
            let value: f64 = attackers
                .iter()
                .map(|e| e.cost() * f64::from(e.hp) / f64::from(e.max_hp.max(1)))
                .sum();
            let home = (base.0 + fdir.0 * 10.0, base.1 + fdir.1 * 10.0);
            let lost = if edge { 0.55 } else if all_in { 0.2 } else { 0.35 };
            let mut beaten = value < a.launch_value * lost && (!hot || late) || std::mem::take(&mut a.won);
            if drilled && !launched && t - a.sent_at > 15.0 {
                // Losing, or about to walk into far too much: live to come back.
                let (ours, theirs) = self.bot_odds(team, &attackers);
                let bad = [9.0, 1.7, 1.45, 1.4][usize::from(level.min(3))] * if all_in { 2.2 } else if late || a.call.is_some() { 1.4 } else { 1.0 };
                beaten |= theirs > ours * bad && value < a.launch_value * 0.8 || theirs > ours * bad * 1.7;
                // A handful that is left, or was dropped in, keeps nobody waiting.
                beaten |= waiting && a.call.is_none() && value < 2500.0;
                // Done what it came for.
                beaten |= edge && a.call.is_none() && self.trucks_safe(foe);
                let score = (self.players[foe].hurt_by.get(&owner).copied().unwrap_or(0) - a.sent_score) as f64;
                // With nobody left to stop them at a person's, not before something is broken.
                let open = self.players[foe].bot.is_none() && a.broke == 0 && theirs < ours * 0.3;
                beaten |= limited && (a.broke >= if edge { 1 + u32::from(sharp) } else { 5 } || !open && score > (a.launch_value * if edge { 0.7 } else { 0.5 }).max(if edge { 1500.0 } else { 5000.0 }));
            }
            let back: Vec<EntityId> = attackers
                .iter()
                .filter(|e| beaten || (e.cost() >= 500.0 && e.hp * 10 < e.max_hp * 3 && !self.comes_back(e.id)))
                .map(|e| e.id)
                .collect();
            if !back.is_empty() {
                for id in &back {
                    a.stance.insert(*id, Stance::Fall);
                }
                let _ = self.command(
                    owner,
                    Command::Move {
                        ids: back.clone(),
                        x: milli(home.0),
                        z: milli(home.1),
                    },
                );
                if beaten {
                    a.last_wave = t;
                    a.stage = None;
                }
                attackers.retain(|e| !back.contains(&e.id));
            }
        }
        // Pulled-back units rejoin once mended. A base without power or a
        // headquarters mends nobody, so they don't wait forever.
        for e in &army {
            if a.stance.get(&e.id) == Some(&Stance::Fall) {
                let since = *a.fell_at.entry(e.id).or_insert(t);
                if e.hp * 100 > e.max_hp * 85 || smart && t - since > 120.0 {
                    a.stance.remove(&e.id);
                    a.fell_at.remove(&e.id);
                }
            }
        }
        // A second wave closes up by itself; whoever is ahead fights on.
        if go && !strike.is_empty() {
            a.follow = if joined { strike.iter().map(|e| e.id).collect() } else { Default::default() };
        }
        if attackers.iter().all(|e| a.follow.contains(&e.id)) {
            a.follow.clear();
        }
        let next: Vec<&Seen> = attackers.iter().copied().filter(|e| a.follow.contains(&e.id)).collect();
        attackers.retain(|e| !a.follow.contains(&e.id));
        if !next.is_empty() && !launched && self.tick % 60 < 15 && !self.bot_staging(owner, a, &next, t) {
            a.follow.clear();
        }
        if smart && !launched && !attackers.is_empty() && next.is_empty() && self.tick % 60 < 15 && self.bot_staging(owner, a, &attackers, t) {
            // Still closing up short of the target.
        } else if !attackers.is_empty() && (launched || self.tick % 60 < 15) {
            let n = attackers.len() as f64;
            let cx = attackers.iter().map(|e| e.x).sum::<f64>() / n;
            let cz = attackers.iter().map(|e| e.z).sum::<f64>() / n;
            let current = a.goal.and_then(|id| self.entities.get(&id)).filter(|e| enemies.contains(&e.owner));
            a.broke += u32::from(a.goal.is_some() && current.is_none());
            // Nobody waits on top of a tunnel he can't find, or before something
            // he can't get at: the wave goes for something else.
            let current = current.filter(|e| !self.hidden(team, e));
            a.shunned.retain(|_, until| *until > t);
            if let Some(e) = current {
                let way = dist(cx, cz, f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0);
                if launched || a.stage.is_some() || way < a.headway.0 - 3.0 || e.hp < a.headway.1 {
                    a.headway = (way.min(a.headway.0), e.hp, t);
                } else if smart && t - a.headway.2 > NO_HEADWAY {
                    a.shunned.insert(e.id, t + SHUNNED);
                }
            }
            let current = current.filter(|e| !a.shunned.contains_key(&e.id));
            let target = if let Some(e) = current {
                Some((f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0, e.id))
            } else if let Some(b) = self.last_hope(team, foe, (cx, cz)).filter(|_| drilled) {
                Some(b)
            } else if !smart {
                self.nearest_enemy_building(team, &enemies, Some(foe), cx, cz)
                    .or_else(|| self.nearest_enemy_building(team, &enemies, None, cx, cz))
            } else {
                let none = BTreeMap::new();
                self.bot_objective(team, &enemies, Some(foe), (cx, cz), edge.then(|| homes[&foe]), late, &a.shunned)
                    .or_else(|| self.bot_objective(team, &enemies, None, (cx, cz), None, late, &a.shunned))
                    .or_else(|| self.bot_objective(team, &enemies, None, (cx, cz), None, late, &none))
            };
            let before = a.goal;
            a.goal = target.map(|t| t.2).filter(|_| smart);
            if a.goal != before {
                a.headway = (f64::MAX, i32::MAX, t);
            }
            if let Some((tx, tz, _)) = target.filter(|_| launched && smart) {
                self.bot_muster(owner, a, if next.is_empty() { &attackers } else { &next }, (tx, tz), t);
            } else if let Some((tx, tz, _)) = target.filter(|_| a.crest.is_some() && a.stage.is_none() && t > a.regroup_at) {
                // Strung out below the ramp: close up again rather than trickle up.
                a.regroup_at = t + 40.0;
                let below: Vec<&Seen> = attackers.iter().copied().filter(|e| !e.flag("fly") && !self.same_level((e.x, e.z), (tx, tz))).collect();
                let up = attackers.iter().filter(|e| !e.flag("fly")).count() - below.len();
                if below.len() >= 4 && up * 3 < below.len() {
                    self.bot_muster(owner, a, &below, (tx, tz), t);
                }
            }
            if let Some((tx, tz, tid)) = target.filter(|_| a.stage.is_none() || !next.is_empty()) {
                a.target = Some((tx, tz));
                // Guns that can't shoot up close walk behind the rest: the
                // quick ones would get there first, and alone.
                let mut guns: Vec<&Seen> = attackers.iter().copied().filter(|e| e.def["w"]["minRange"].as_f64().is_some_and(|r| r > 0.0)).collect();
                let front: Vec<&&Seen> = attackers.iter().filter(|e| !e.flag("fly") && !guns.iter().any(|g| g.id == e.id)).collect();
                if !smart || front.len() < 3 {
                    guns.clear();
                } else {
                    let n = front.len() as f64;
                    let (mx, mz) = (front.iter().map(|e| e.x).sum::<f64>() / n, front.iter().map(|e| e.z).sum::<f64>() / n);
                    let d = dist(mx, mz, tx, tz).max(1.0);
                    let (px, pz) = (mx + (mx - tx) / d * 12.0, mz + (mz - tz) / d * 12.0);
                    // Not over the edge the front has just climbed.
                    let (px, pz) = if a.crest.is_none() || self.same_level((px, pz), (mx, mz)) { (px, pz) } else { (mx, mz) };
                    let ids: Vec<EntityId> = guns.iter().filter(|e| !e.targeting() && dist(e.x, e.z, px, pz) > 9.0).map(|e| e.id).collect();
                    if !ids.is_empty() {
                        let _ = self.command(owner, Command::AttackMove { ids, x: milli(px), z: milli(pz) });
                    }
                }
                let lagging: Vec<EntityId> = attackers
                    .iter()
                    .filter(|e| e.idle() && !guns.iter().any(|g| g.id == e.id) && (t >= a.surge || e.leads()))
                    .map(|e| e.id)
                    .collect();
                if !lagging.is_empty() {
                    let _ = self.command(
                        owner,
                        Command::AttackMove {
                            ids: lagging,
                            x: milli(tx),
                            z: milli(tz),
                        },
                    );
                }
                // Parked, rearmed jets strike the wave's target together.
                let ready: Vec<EntityId> = jets
                    .iter()
                    .filter(|j| j.parked && j.armed_full && !j.hunts())
                    .map(|j| j.id)
                    .collect();
                if !ready.is_empty() && ready.len() >= jets.iter().filter(|j| !j.hunts()).count().min(2) {
                    let _ = self.command(
                        owner,
                        Command::Attack {
                            ids: ready,
                            target: tid,
                        },
                    );
                }
            }
        } else if attackers.is_empty() {
            // The pause until the next one counts from the end of this one.
            if a.target.is_some() {
                a.last_wave = t;
                if let Some(r) = a.rivals.get_mut(&foe) {
                    r.hit_at = t;
                }
            }
            a.target = None;
            a.goal = None;
            a.stage = None;
            a.crest = None;
        }
        // Pure fighters go for aircraft near the base or the wave.
        let ready: Vec<EntityId> = jets.iter().filter(|j| j.parked && j.armed_full && j.hunts()).map(|j| j.id).collect();
        if !ready.is_empty() {
            let prey = self
                .entities
                .values()
                .filter(|e| enemies.contains(&e.owner) && e.hp > 0 && aircraft::airborne(e) && self.sees(team, e))
                .map(|e| {
                    let p = (f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0);
                    let near = |c: (f64, f64)| dist(p.0, p.1, c.0, c.1);
                    (near(base).min(a.target.map_or(f64::MAX, |w| near(w))), e.id)
                })
                .filter(|p| p.0 < 110.0)
                .min_by(|p, q| p.0.total_cmp(&q.0));
            if let Some((_, target)) = prey {
                let _ = self.command(owner, Command::Attack { ids: ready, target });
            }
        }
        // Between two waves the others help where a site is fought over.
        if drilled && a.target.is_none() {
            let ready: Vec<EntityId> = jets.iter().filter(|j| j.parked && j.armed_full && !j.hunts() && !j.flag("aloft")).map(|j| j.id).take(3).collect();
            if let Some(target) = (!ready.is_empty()).then(|| self.site_prey(owner, a, t)).flatten() {
                let _ = self.command(owner, Command::Attack { ids: ready, target });
            }
        }
        // Big bombers go out on their own as soon as they are loaded: power
        // and air defence first, the nearest of what is worth the trip.
        if let Some(j) = jets.iter().find(|j| j.flag("aloft") && j.parked && j.armed_full) {
            let target = self
                .entities
                .values()
                .filter(|e| e.kind == EntityKind::Building && e.hp > 0 && enemies.contains(&e.owner))
                .filter_map(|e| {
                    let v = self.strike_value(team, e);
                    let d = dist(f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0, base.0, base.1);
                    (v > 0.0).then_some((v / (1.0 + d / 150.0), e.id))
                })
                .max_by(|p, q| p.0.total_cmp(&q.0).then(q.1.cmp(&p.1)));
            if let Some((_, target)) = target {
                let _ = self.command(owner, Command::Attack { ids: vec![j.id], target });
            }
        }
        if drilled && self.tick % 30 < 15 {
            // A few at whoever has had it quiet, else at its own opponent.
            let idle = enemies.iter().copied().filter(|&q| homes.get(&q).is_some_and(|&h| self.lonely(q, base, h, t)) && !self.bots.values().any(|b| b.raid_foe == Some(q) && b.raid_until > t && b.stance.values().any(|s| *s == Stance::Raid)));
            let q = idle.max_by(|&p, &q| self.quiet(p, t).total_cmp(&self.quiet(q, t))).filter(|_| enemies.len() > 1).unwrap_or(foe);
            // With a full army there is a second front as well: at the other
            // opponent if there is one, else elsewhere at the same one.
            let two = sharp && t > 440.0 && army.len() >= 20 && (army.len() + jets.len() + 1 >= usual || flush);
            let other = enemies.iter().copied().filter(|q| two && *q != foe && homes.contains_key(q)).max_by(|&p, &q| self.quiet(p, t).total_cmp(&self.quiet(q, t)));
            if a.raid_next > 0.0 && !two && self.quiet(q, t) < 40.0 {
                a.raid_next = a.raid_next.max(t + 5.0);
            }
            self.bot_raid(owner, level, a, &army, other.unwrap_or(q), base, two, t);
        }
        if smart && !hot && self.tick % 30 < 15 {
            self.bot_help(owner, a, &army, base, t);
        }
        if self.tick % 90 < 15 {
            let far: Vec<EntityId> = defenders
                .iter()
                .filter(|e| e.idle() && dist(e.x, e.z, gather.0, gather.1) > 30.0)
                .map(|e| e.id)
                .collect();
            if !far.is_empty() {
                let _ = self.command(
                    owner,
                    Command::AttackMove {
                        ids: far,
                        x: milli(gather.0),
                        z: milli(gather.1),
                    },
                );
            }
        }

        if d.powers {
            self.bot_generals(
                owner, a, &army, if robots { autos.len() } else { 0 }, &attackers, al, base, gather, fdir, foe, &enemies, t,
            );
        }

        self.bot_tanks(owner);

        // Ships: naval yard, fleet and sorties (naval.rs).
        self.bot_navy(owner, level, a, base, foe_home, t);

        // Out of the reach of enemy guns.
        self.bot_battery(owner, a, &army, gather, t);

        // Sites: parties take them, hold them and win them back.
        self.bot_sites(owner, level, a, &army, base, gather, hot, t);
        Ok(())
    }
}

impl Command {
    /// What a bot is after with this, when the same request comes again as
    /// long as it isn't met: such as these can hold up a whole queue.
    pub(super) fn wish(&self) -> Option<String> {
        Some(match self {
            Command::Construct { building_id: id, .. } | Command::Train { unit_id: id, .. } | Command::Upgrade { upgrade_id: id, .. } | Command::Research { power_id: id, .. } | Command::Firebase { to: id, .. } | Command::Choose { id } => id.clone(),
            Command::MarkPower { power_id } => format!("{power_id} mark"),
            Command::BuyLogistics => "logi".into(),
            Command::SellMaterial { .. } => "sellmat".into(),
            Command::Capture { objective, .. } => format!("site {objective}"),
            Command::Bridge { bridge, .. } => format!("bridge {bridge}"),
            _ => return None,
        })
    }
}

impl Game {
    /// Refused three times running and not to be asked for again yet.
    pub(super) fn left_alone(&self, owner: usize, wish: &str) -> bool {
        self.refused.get(&owner).and_then(|r| r.get(wish)).is_some_and(|r| self.tick as f64 / f64::from(TICKS_PER_SECOND) < r.1)
    }

    /// The game's answer to a bot's request. Too little money is no refusal.
    pub(super) fn bot_answer(&mut self, owner: usize, wish: String, answer: Result<(), GameError>) {
        if answer.is_ok() {
            if let Some(r) = self.refused.get_mut(&owner) {
                r.remove(&wish);
            }
        } else if answer != Err(GameError::InsufficientCredits) {
            let t = self.tick as f64 / f64::from(TICKS_PER_SECOND);
            let r = self.refused.entry(owner).or_default().entry(wish).or_default();
            r.0 += 1;
            if r.0 >= 3 {
                r.1 = t + 30.0 * f64::from((r.0 - 2).min(4));
            }
        }
    }

    /// Whether there is any point in a building of this role for the general
    /// in command: one that trains units has to have some he may field.
    fn bot_trains(&self, owner: usize, role: &str) -> bool {
        let list = self.force(owner)["trains"][role].as_array();
        list.is_none_or(|l| l.iter().filter_map(Value::as_str).filter_map(|id| crate::data::GameCatalog::embedded().unit(id)).any(|d| self.commands(owner, d)))
    }

    /// Whether his roster has a unit made against aircraft.
    fn bot_flak(&self, owner: usize) -> bool {
        let trains = self.force(owner)["trains"].as_object();
        trains.into_iter().flat_map(|t| t.values()).filter_map(Value::as_array).flatten().filter_map(Value::as_str).filter_map(|id| crate::data::GameCatalog::embedded().unit(id)).any(|d| tagged(d, "aa") && self.commands(owner, d))
    }
}

/// What `bot_misc` needs from the inventory `bot_think` took.
struct Inventory<'a> {
    buildings: &'a [&'a Seen],
    army: &'a [&'a Seen],
    support: &'a [&'a Seen],
    autos: &'a [&'a Seen],
    earners: &'a [&'a Seen],
    idle: &'a [&'a Seen],
    sites: usize,
}

impl Game {
    /// The six-second chores of `aiStep` (the `G.t > A.misc` block):
    /// doctrine, firebases, kits, support units, drone missions, Ashfall
    /// decoys, charges, rubble and tunnels, Meridian pillboxes, static
    /// defenses, engineer field works, garrisons and stray earners.
    #[allow(clippy::too_many_arguments)]
    fn bot_misc(
        &mut self,
        owner: usize,
        level: u8,
        a: &mut BotMemory,
        inv: &Inventory,
        base: (f64, f64),
        gather: (f64, f64),
        fdir: (f64, f64),
        foe: usize,
        foe_home: (f64, f64),
        start: (f64, f64),
        t: f64,
    ) {
        let catalog = crate::data::GameCatalog::embedded();
        let d = difficulty(level);
        let team = self.players[owner].team;
        let faction = self.players[owner].faction.key();
        let f = self.force(owner);
        let building_def = |role: &str| catalog.force_building(f, role);
        // Not on the ground kept for airfields.
        let strips: Vec<Footprint> = building_def("airfield").into_iter().flat_map(|dd| a.runway.iter().map(move |&(x, z, rot)| Footprint::at(dd, x, z, rot))).collect();
        let army = inv.army;
        let stance = |a: &BotMemory, id: EntityId| a.stance.get(&id).copied();
        let gate = self.bot_gate(base, foe_home);

        // Doctrine: Meridian toggles Overcharge with spare power; the others
        // commit to their pick for the match.
        let ch = &catalog.raw()["choices"][faction];
        let req = ch["req"].as_str().unwrap_or("");
        if self.has_completed_role(owner, req) && self.players[owner].choice_until <= self.tick {
            let p = &self.players[owner];
            let want = if self.players[owner].faction.has_trait("grid") {
                let weak = inv
                    .buildings
                    .iter()
                    .any(|b| b.role == "power" && b.hp * 2 < b.max_hp);
                Some(
                    if p.power - p.power_use >= 3 && !weak {
                        "oc"
                    } else {
                        "safe"
                    }
                    .to_owned(),
                )
            } else if p.choice.is_none() {
                a.doctrine.clone()
            } else {
                None
            };
            if let Some(w) = want {
                if p.choice.as_deref().unwrap_or("safe") != w {
                    let _ = self.command(owner, Command::Choose { id: w });
                }
            }
        }

        // Firebases older than 20 s become TOW, radar or C-RAM firebases,
        // those with something to shell below them howitzers.
        let on_foot = level >= 2 && playbook::of(&self.players[owner].general).is_some_and(|b| b.on_foot());
        if self.players[owner].credits > 700 + if on_foot { 0 } else { a.saving } {
            let role_of = |e: &Entity| abilities::unit_def(e).and_then(|d| d["role"].as_str());
            let mine: Vec<&Entity> = self
                .entities
                .values()
                .filter(|e| {
                    e.owner == owner && e.kind == EntityKind::Building && e.construction.is_none()
                })
                .collect();
            let howitzer = |b: &Entity| level > 0 && self.bot_hill_gun_here(owner, a, b, base);
            let ready = mine.iter().filter(|b| {
                abilities::unit_def(b).is_some_and(|d| d["ups"].is_array() && d["role"] == "turret")
                    && self.tick.saturating_sub(b.still_since) > 20 * u64::from(TICKS_PER_SECOND)
            });
            let fb = ready
                .map(|b| (b, howitzer(b)))
                .find(|(b, gun)| *gun || abilities::unit_def(b).is_some_and(|d| d["ups"].as_array().is_some_and(|u| u.iter().any(|r| r == "fb_tow"))));
            if let Some((fb, gun)) = fb {
                let n = |k: &str| mine.iter().filter(|b| role_of(b) == Some(k)).count();
                let to = if gun {
                    "hillgun"
                } else if n("fb_tow") <= n("fb_cram") * if on_foot { 3 } else { 1 } {
                    "fb_tow"
                } else if n("fb_radar") < 1 {
                    "fb_radar"
                } else {
                    "fb_cram"
                };
                let id = fb.id;
                let _ = self.command(
                    owner,
                    Command::Firebase {
                        building: id,
                        to: to.into(),
                    },
                );
            }
        }

        // Coalition fits kits to tanks and spotters when flush.
        if self.players[owner].faction.has_trait("kits") && self.players[owner].credits > 900 + a.saving {
            let pick = army
                .iter()
                .find(|u| !u.kit && tagged(u.def, "tank"))
                .or_else(|| {
                    army.iter()
                        .find(|u| !u.kit && u.flag("paint") && tagged(u.def, "veh"))
                })
                .map(|u| (u.id, u.flag("paint")));
            if let Some((id, paint)) = pick {
                let kit = if paint {
                    "scout"
                } else if self.bot_random() < 0.7 {
                    "aps"
                } else {
                    "fix"
                };
                let _ = self.command(
                    owner,
                    Command::Kit {
                        ids: vec![id],
                        id: kit.into(),
                    },
                );
            }
        }

        // Support units follow the army's lead.
        let lead: Vec<&Seen> = army
            .iter()
            .copied()
            .filter(|e| stance(a, e.id) == Some(Stance::Attack) && !e.flag("fly"))
            .collect();
        let out = lead.len() >= 3;
        let group: Vec<&Seen> = if out {
            lead
        } else {
            army.iter().copied().filter(|e| !e.flag("fly")).collect()
        };
        // What its nation makes of the night.
        if level > 0 {
            let n = group.len().max(1) as f64;
            let mid = (milli(group.iter().map(|e| e.x).sum::<f64>() / n), milli(group.iter().map(|e| e.z).sum::<f64>() / n));
            self.bot_craft(owner, a.target.filter(|_| out).map(|(x, z)| (mid, (milli(x), milli(z)))));
        }
        if !inv.support.is_empty() && !group.is_empty() {
            let n = group.len() as f64;
            let cx = group.iter().map(|e| e.x).sum::<f64>() / n;
            let cz = group.iter().map(|e| e.z).sum::<f64>() / n;
            // Whoever blinds radar goes in front, under cover of the dark or the weather.
            let front = a.target.filter(|_| out && level > 0 && self.theater.live() && self.theater.cover(self.tick)).map(|(tx, tz)| {
                let d = dist(cx, cz, tx, tz).max(1.0);
                (cx + (tx - cx) / d * 5.0, cz + (tz - cz) / d * 5.0)
            });
            let jams = |e: &Seen| e.def["id"].as_str().is_some_and(|id| super::theater::jams(id) > 0);
            if let Some((x, z)) = front {
                let ids: Vec<EntityId> = inv.support.iter().filter(|e| jams(e) && !e.towing && dist(e.x, e.z, x, z) > 6.0).map(|e| e.id).collect();
                if !ids.is_empty() {
                    let _ = self.command(owner, Command::Move { ids, x: milli(x), z: milli(z) });
                }
            }
            let ids: Vec<EntityId> = inv
                .support
                .iter()
                .filter(|e| !e.towing && dist(e.x, e.z, cx, cz) > 9.0 && !(front.is_some() && jams(e)))
                .map(|e| e.id)
                .collect();
            if !ids.is_empty() {
                let _ = self.command(
                    owner,
                    Command::Move {
                        ids,
                        x: milli(cx - fdir.0 * 5.0),
                        z: milli(cz - fdir.1 * 5.0),
                    },
                );
            }
        }

        // Autonomous units: a fresh zone every minute or so. Strike drones go
        // for a power plant they have seen (or the headquarters) late on.
        let foe_building = |g: &Game, roles: &[&str], seen: bool| {
            g.entities
                .values()
                .filter(|b| b.owner == foe && b.kind == EntityKind::Building)
                .filter(|b| !seen || g.explored(team, b.x, b.z))
                .find(|b| {
                    abilities::unit_def(b)
                        .and_then(|d| d["role"].as_str())
                        .is_some_and(|r| roles.contains(&r))
                })
                .map(|b| (f64::from(b.x) / 1000.0, f64::from(b.z) / 1000.0))
        };
        let robots = self.smart(owner);
        if robots {
            // They came with orders; only the ones that lost theirs need one.
            for u in inv.autos.iter().filter(|u| !u.mission) {
                if let Some(doc) = u.def["id"].as_str().and_then(|id| self.first_doc(owner, id)) {
                    let _ = self.command(owner, Command::Mission { ids: vec![u.id], doc: doc.to_owned(), x: milli(gather.0), z: milli(gather.1) });
                }
            }
            let bare = inv.autos.iter().find(|u| u.def["id"] == "c_optimus" && !u.kit).map(|u| u.id);
            if let Some(id) = bare.filter(|_| self.players[owner].credits > 1600) {
                let kit = if self.bot_random() < 0.6 { "o_at" } else { "o_ew" };
                let _ = self.command(owner, Command::Kit { ids: vec![id], id: kit.into() });
            }
        }
        for u in inv.autos.iter().filter(|_| !robots && (level < 2 || t > super::threat::OPENING - 25.0)) {
            if u.mission && t <= a.mission_at.get(&u.id).copied().unwrap_or(0.0) {
                continue;
            }
            let wait = 50.0 + self.bot_random() * 30.0;
            a.mission_at.insert(u.id, t + wait);
            let docs: Vec<&str> = u.def["auton"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            let Some(&first) = docs.first() else { continue };
            let has = |k: &str| docs.contains(&k);
            let dep = foe_building(self, &["depot"], false)
                .or_else(|| foe_building(self, &["hq"], false))
                .unwrap_or(foe_home);
            let power = if has("strike") && t > 420.0 && self.bot_random() < 0.55 {
                foe_building(self, &["power"], true).or_else(|| foe_building(self, &["hq"], false))
            } else {
                None
            };
            let doc =
                if has("escort") && docs.len() > 1 && group.len() > 6 && self.bot_random() < 0.35 {
                    "escort"
                } else {
                    first
                };
            let (doc, x, z) = if let Some(p) = power {
                ("strike", p.0, p.1)
            } else if doc == "swarm" {
                (
                    "swarm",
                    foe_home.0 - fdir.0 * 34.0,
                    foe_home.1 - fdir.1 * 34.0,
                )
            } else if (doc == "escort" && first != "escort")
                || (first == "escort" && self.bot_random() < 0.5)
            {
                ("escort", gather.0, gather.1)
            } else {
                let doc = if has("raid") { "raid" } else { first };
                let jx = (self.bot_random() - 0.5) * 14.0;
                let jz = (self.bot_random() - 0.5) * 14.0;
                (doc, dep.0 + jx, dep.1 + jz)
            };
            // Alone into two or more air defences is a jet thrown away: then it
            // covers the attack, or the army at home.
            let flak = |g: &Game| {
                g.entities
                    .values()
                    .filter(|e| g.players[e.owner].team != team && e.hp > 0 && e.construction.is_none() && dist(f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0, x, z) < 36.0)
                    .filter(|e| abilities::unit_def(e).is_some_and(|d| d["w"]["aa"] == true) && (g.sees(team, e) || e.kind == EntityKind::Building && g.explored(team, e.x, e.z)))
                    .count()
            };
            let (doc, x, z) = if level >= 2 && truthy(&u.def["jet"]) && has("escort") && doc != "escort" && flak(self) >= 2 {
                let at = a.target.unwrap_or(gather);
                ("escort", at.0, at.1)
            } else {
                (doc, x, z)
            };
            let _ = self.command(
                owner,
                Command::Mission {
                    ids: vec![u.id],
                    doc: doc.to_owned(),
                    x: milli(x),
                    z: milli(z),
                },
            );
        }
        if self.players[owner].faction.has_trait("logi")
            && !self.players[owner].logi
            && self.players[owner].credits > 2600
        {
            let _ = self.command(owner, Command::BuyLogistics);
        }

        // Base works below need a free builder and no open site.
        let mut builder = inv.idle.first().map(|b| b.id);
        // A fallen (or badly hurt) bridge on our half of the map: send a
        // builder to put it back, one at a time. Once it is about finishing,
        // also the one our army waits at, or it waits there for good.
        let late = level >= 2 && t > super::threat::late(level);
        let waiting = |at: (i32, i32)| {
            late && {
                let (mut ours, mut theirs) = (0, 0);
                for e in self.entities.values().filter(|e| e.kind == EntityKind::Unit && e.spec.damage > 0 && e.inside.is_none()) {
                    if super::distance_sq(e.x, e.z, at.0, at.1) > 40_000_i64.pow(2) {
                        continue;
                    }
                    if self.players[e.owner].team == team {
                        ours += e.spec.cost;
                    } else if self.sees(team, e) {
                        theirs += e.spec.cost;
                    }
                }
                ours > 4_000 && ours > theirs * 2
            }
        };
        if let Some(by) = builder.filter(|_| (inv.sites == 0 || late) && credits_now(self, owner) > super::bridges::REBUILD_COST + 150) {
            let busy = self.entities.values().any(|e| e.owner == owner && matches!(e.order, Order::Bridge { repair: true, .. }));
            let reach = dist(base.0, base.1, foe_home.0, foe_home.1) * 0.6;
            let pick = self
                .bridges
                .iter()
                .enumerate()
                .filter(|(_, b)| b.down || b.hp * 5 < b.max_hp * 3)
                .map(|(i, b)| (i, dist(base.0, base.1, f64::from(b.at.0) / 1000.0, f64::from(b.at.1) / 1000.0), b))
                .filter(|&(_, d, b)| d <= reach || b.down && waiting(b.at))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let (false, Some((i, ..))) = (busy, pick) {
                if self.command(owner, Command::Bridge { ids: vec![by], bridge: i as u32, repair: true }).is_ok() {
                    builder = None;
                }
            }
        }
        let count_role = |g: &Game, role: &str| {
            g.entities
                .values()
                .filter(|e| e.owner == owner && e.kind == EntityKind::Building)
                .filter(|e| abilities::unit_def(e).is_some_and(|d| d["role"] == role))
                .count()
        };
        let credits = |g: &Game| g.players[owner].credits;
        let build = |g: &mut Game, b: &mut Option<EntityId>, id: &str, at: Option<(i32, i32)>| {
            let (Some(by), Some((x, z))) = (*b, at) else {
                return;
            };
            let rot = building_def_by_id(id).map_or(0, |d| g.bot_facing(owner, d, x, z, fdir));
            let ok = g
                .command(
                    owner,
                    Command::Construct {
                        builders: vec![by],
                        building_id: id.to_owned(),
                        x,
                        z,
                        rot,
                    },
                )
                .is_ok();
            if ok {
                *b = None;
            }
        };
        let near2 = |g: &mut Game, role: &str, k: f64| {
            let dd = building_def(role)?;
            let dir = g.bot_turn(fdir, 0.9);
            let at = gate.filter(|_| level > 0 && role != "tunnel").map_or((base.0 + dir.0 * k, base.1 + dir.1 * k), |r| ramp_flank(r, k as usize));
            g.bot_find_spot(
                owner,
                dd,
                at.0,
                at.1,
                0.0,
                12.0,
                0,
                1.0,
                &strips,
            )
        };
        let builds_role = |r: &str| f["builds"].as_array().is_some_and(|b| b.iter().any(|v| v == r));
        if builds_role("decoy") && builds_role("ied") && credits(self) > 700 && builder.is_some() && inv.sites == 0 {
            // Decoys at the rally point, roadside charges out in front.
            let r = if count_role(self, "decoy") < 2 {
                Some("decoy")
            } else if count_role(self, "ied") < 5 {
                Some("ied")
            } else {
                None
            };
            if let Some(r) = r {
                if let Some(dd) = building_def(r) {
                    let k = if r == "ied" {
                        16.0 + self.bot_random() * 18.0
                    } else {
                        4.0
                    };
                    let dir = self.bot_turn(fdir, 1.4);
                    let sp = self.bot_find_spot(
                        owner,
                        dd,
                        gather.0 + dir.0 * k,
                        gather.1 + dir.1 * k,
                        0.0,
                        12.0,
                        0,
                        1.0,
                        &strips,
                    );
                    build(self, &mut builder, &format!("{faction}_{r}"), sp);
                }
            }
        }
        if self.players[owner].faction.has_trait("rubble") && !self.rubble.is_empty() && builder.is_some() && inv.sites == 0 {
            // Rebuild on rubble near the base at half price.
            let builds: Vec<&str> = f["builds"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            let pick = self
                .rubble
                .iter()
                .find(|r| {
                    let Some(def) = catalog.building(&r.building_id) else {
                        return false;
                    };
                    r.owner == owner
                        && def["role"].as_str().is_some_and(|x| builds.contains(&x))
                        && f64::from(self.players[owner].credits)
                            >= f64::from(self.cost_for(owner, def)) * 0.5 + 200.0
                        && dist(
                            f64::from(r.x) / 1000.0,
                            f64::from(r.z) / 1000.0,
                            base.0,
                            base.1,
                        ) < 90.0
                })
                .map(|r| (r.building_id.clone(), r.x, r.z));
            if let Some((id, x, z)) = pick {
                build(self, &mut builder, &id, Some((x, z)));
            }
        }
        let can_build = t > 200.0 && credits(self) > 900 && inv.sites == 0;
        if builds_role("pillbox")
            && can_build
            && builder.is_some()
            && self.has_completed_role(owner, "tech")
            && count_role(self, "pillbox") < 2
        {
            let k = 26.0 + self.bot_random() * 8.0;
            let sp = near2(self, "pillbox", k);
            build(self, &mut builder, &format!("{faction}_pillbox"), sp);
        }
        if builds_role("tunnel") {
            // Two tunnels: one at home, one most of the way to the enemy;
            // the wave's infantry ride through.
            let mut ts: Vec<(EntityId, f64, f64, bool)> = self
                .entities
                .values()
                .filter(|e| e.owner == owner && e.kind == EntityKind::Building)
                .filter(|e| abilities::unit_def(e).is_some_and(|d| truthy(&d["net"])) && !self.edges.irregular.holes.contains(&e.id))
                .map(|e| {
                    (
                        e.id,
                        f64::from(e.x) / 1000.0,
                        f64::from(e.z) / 1000.0,
                        e.construction.is_none(),
                    )
                })
                .collect();
            ts.sort_by(|p, q| {
                dist(p.1, p.2, base.0, base.1).total_cmp(&dist(q.1, q.2, base.0, base.1))
            });
            // Who digs his own ways out needs only the one at home.
            let digs = self.edge_is(owner, "dig").is_some();
            if can_build && builder.is_some() && ts.len() < if digs { 1 } else { 2 } {
                let k = if ts.is_empty() {
                    12.0
                } else {
                    dist(foe_home.0, foe_home.1, start.0, start.1) * 0.42
                };
                let sp = near2(self, "tunnel", k);
                build(self, &mut builder, &format!("{faction}_tunnel"), sp);
            }
            if ts.len() > 1 && ts[0].3 && ts[1].3 && !digs {
                let (t0, t1) = (ts[0], ts[ts.len() - 1]);
                let used = self.entities.get(&t1.0).map_or(0, |c| self.seats_used(c));
                if used > 0 {
                    let _ = self.command(
                        owner,
                        Command::Unload {
                            carrier: t1.0,
                            one: None,
                        },
                    );
                }
                let ids: Vec<EntityId> = army
                    .iter()
                    .filter(|e| {
                        stance(a, e.id) == Some(Stance::Attack)
                            && e.def["armor"] == "inf"
                            && !matches!(e.order, Order::Enter { .. })
                            && dist(e.x, e.z, t0.1, t0.2) < 28.0
                            && dist(e.x, e.z, t1.1, t1.2) > 40.0
                    })
                    .map(|e| e.id)
                    .collect();
                if !ids.is_empty() {
                    let _ = self.command(owner, Command::Enter { ids, target: t0.0 });
                }
            }
        }
        // Static defenses on the approach: a bunker (Meridian has its
        // pillbox), a lookout tower, then tank traps across the road in.
        if can_build && builder.is_some() && (robots || self.has_completed_role(owner, "barracks")) {
            let builds_bunker = f["builds"]
                .as_array()
                .is_some_and(|b| b.iter().any(|r| r == "bunker"));
            let r = if builds_bunker && count_role(self, "bunker") < 2 {
                Some("bunker")
            } else if builds_role("tower") && count_role(self, "tower") < 1 {
                Some("tower")
            } else if t > 300.0 && count_role(self, "traps") < 3 {
                Some("traps")
            } else {
                None
            };
            if let Some(r) = r {
                let k = match r {
                    "traps" => 32.0 + self.bot_random() * 6.0,
                    "tower" => 18.0 + self.bot_random() * 6.0,
                    _ => 24.0 + self.bot_random() * 8.0,
                };
                let sp = near2(self, r, k);
                build(self, &mut builder, &format!("{faction}_{r}"), sp);
            }
        }

        // Engineers: clear enemy mines and obstacles found near them,
        // otherwise dig in at the rally point and mine the ground in front.
        if f["eng"].is_array() {
            let engs: Vec<&Seen> = army
                .iter()
                .copied()
                .filter(|e| {
                    e.flag("eng")
                        && !matches!(stance(a, e.id), Some(Stance::Capture | Stance::Ground))
                        && !e.sweeping
                        && !matches!(e.order, Order::Build { .. } | Order::Capture { .. })
                })
                .collect();
            for e in &engs {
                let target = self
                    .entities
                    .values()
                    .filter(|t| {
                        t.kind == EntityKind::Building
                            && self.players[t.owner].team != team
                            && abilities::unit_def(t)
                                .is_some_and(|d| truthy(&d["mine"]) || truthy(&d["obst"]))
                            && self.sees(team, t)
                    })
                    .map(|t| (f64::from(t.x) / 1000.0, f64::from(t.z) / 1000.0))
                    .filter(|p| dist(p.0, p.1, e.x, e.z) < 40.0)
                    .min_by(|p, q| dist(p.0, p.1, e.x, e.z).total_cmp(&dist(q.0, q.1, e.x, e.z)));
                if let Some((x, z)) = target {
                    let _ = self.command(
                        owner,
                        Command::Sweep {
                            ids: vec![e.id],
                            x: milli(x),
                            z: milli(z),
                        },
                    );
                }
            }
            let home = engs.iter().find(|e| {
                stance(a, e.id) != Some(Stance::Attack)
                    && e.idle()
                    && dist(e.x, e.z, gather.0, gather.1) < 30.0
            });
            if let Some(home) = home.filter(|_| t > 120.0 && army.len() >= 4 && credits(self) > 450)
            {
                let near = |g: &Game, role: &str| {
                    g.entities
                        .values()
                        .filter(|b| b.owner == owner && b.kind == EntityKind::Building)
                        .filter(|b| abilities::unit_def(b).is_some_and(|d| d["role"] == role))
                        .filter(|b| {
                            dist(
                                f64::from(b.x) / 1000.0,
                                f64::from(b.z) / 1000.0,
                                gather.0,
                                gather.1,
                            ) < 34.0
                        })
                        .count()
                };
                let ns = near(self, "sandbag");
                let nm = count_role(self, "mine");
                let r = if ns < 1 {
                    Some("sandbag")
                } else if near(self, "mgnest") < 1 {
                    Some("mgnest")
                } else if near(self, "wire") < 1 {
                    Some("wire")
                } else if nm < 4 {
                    Some("mine")
                } else if ns < 2 {
                    Some("sandbag")
                } else if near(self, "wire") < 2 {
                    Some("wire")
                } else if nm < 6 {
                    Some("mine")
                } else {
                    None
                };
                if let Some(dd) = r.and_then(building_def) {
                    let r = r.expect("checked");
                    let k = match r {
                        "mine" => 16.0 + self.bot_random() * 12.0,
                        "wire" => 11.0,
                        _ => 6.0,
                    };
                    let dir = self.bot_turn(fdir, if r == "mine" { 1.2 } else { 0.8 });
                    let sp = self.bot_find_spot(
                        owner,
                        dd,
                        gather.0 + dir.0 * k,
                        gather.1 + dir.1 * k,
                        0.0,
                        15.0,
                        0,
                        1.0,
                        &strips,
                    );
                    if sp.is_some() && credits(self) >= self.cost_for(owner, dd) + 350 {
                        let mut by = Some(home.id);
                        build(self, &mut by, dd["id"].as_str().unwrap_or_default(), sp);
                    }
                }
            }
        }

        // Garrisons: own pillboxes and bunkers first, then one civilian
        // building at a time around the base and the rally point, up to 40%
        // of the infantry.
        {
            // Whose houses launch drones wants many of them, a couple of men in each,
            // and as far out as halfway to the enemy.
            let hive = self.edge_is(owner, "hive").is_some();
            let cap_free = army.iter().filter(|e| e.flag("capt")).count();
            let inf: Vec<&Seen> = army
                .iter()
                .copied()
                .filter(|e| {
                    !matches!(stance(a, e.id), Some(Stance::Attack | Stance::Capture | Stance::Landing | Stance::Raid | Stance::Hold | Stance::Ground))
                        && e.def["armor"] == "inf"
                        && e.armed()
                        && !matches!(e.order, Order::Enter { .. } | Order::Capture { .. })
                        && !(e.flag("capt") && cap_free <= 2)
                })
                .collect();
            let civ_ids: Vec<EntityId> = self.civ.iter().map(|s| s.id).collect();
            let held = self
                .entities
                .values()
                .filter(|e| e.owner == owner && e.kind == EntityKind::Unit)
                .filter(|e| {
                    e.inside.is_some_and(|c| civ_ids.contains(&c))
                        || matches!(e.order, Order::Enter { target } if civ_ids.contains(&target))
                })
                .count();
            let mut sent: Vec<EntityId> = Vec::new();
            let send =
                |g: &mut Game, sent: &mut Vec<EntityId>, at: (f64, f64), id: EntityId, n: usize| {
                    let mut us: Vec<&&Seen> = inf
                        .iter()
                        .filter(|e| !sent.contains(&e.id) && dist(e.x, e.z, at.0, at.1) < if hive { 180.0 } else { 75.0 })
                        .collect();
                    us.sort_by(|p, q| {
                        dist(p.x, p.z, at.0, at.1).total_cmp(&dist(q.x, q.z, at.0, at.1))
                    });
                    let ids: Vec<EntityId> = us.into_iter().take(n).map(|e| e.id).collect();
                    if !ids.is_empty() {
                        sent.extend(&ids);
                        let _ = g.command(owner, Command::Enter { ids, target: id });
                    }
                };
            let own: Vec<(EntityId, f64, f64, usize)> = self
                .entities
                .values()
                .filter(|b| {
                    b.owner == owner
                        && b.kind == EntityKind::Building
                        && b.construction.is_none()
                        && !civ::is_civ(b)
                        && abilities::unit_def(b).is_some_and(|d| truthy(&d["gar"]))
                })
                .filter_map(|b| {
                    let free = (self.seats(b) - self.seats_used(b)).max(0) as usize;
                    (free > 0)
                        .then(|| (b.id, f64::from(b.x) / 1000.0, f64::from(b.z) / 1000.0, free))
                })
                .collect();
            for (id, x, z, free) in own {
                send(self, &mut sent, (x, z), id, free);
            }
            let quota = if hive { [6, 10, 16, 20][usize::from(level.min(3))].min((inf.len() + held) * 3 / 5) } else { (if d.powers { 10 } else { 4 }).min((inf.len() + held) * 2 / 5) } as i64 - held as i64;
            if quota > 0 && t > 90.0 {
                let mut best: Option<(f64, EntityId, f64, f64, usize)> = None;
                let civs: Vec<&Entity> = self
                    .civ
                    .iter()
                    .filter_map(|s| {
                        s.vacant
                            .as_deref()
                            .or_else(|| self.entities.get(&s.id).filter(|e| e.owner == owner))
                    })
                    .collect();
                for c in civs {
                    let free = self.seats(c) - self.seats_used(c);
                    if free <= 0 {
                        continue;
                    }
                    let (cx, cz) = (f64::from(c.x) / 1000.0, f64::from(c.z) / 1000.0);
                    let db = dist(cx, cz, base.0, base.1);
                    let dg = dist(cx, cz, gather.0, gather.1);
                    if if hive { db > dist(cx, cz, foe_home.0, foe_home.1) } else { db.min(dg) > 75.0 } {
                        continue;
                    }
                    let def = abilities::unit_def(c);
                    let kind = if c.catalog_id.as_deref() == Some("civ_fort") {
                        60.0
                    } else if def.is_some_and(|d| truthy(&d["tall"])) {
                        25.0
                    } else {
                        0.0
                    };
                    let ahead =
                        ((cx - base.0) * fdir.0 + (cz - base.1) * fdir.1) / (db + 1.0) * 30.0;
                    let held_bonus = if self.entities.contains_key(&c.id) {
                        if hive { -60.0 } else { 20.0 }
                    } else {
                        0.0
                    };
                    let ground = self
                        .terrain
                        .as_ref()
                        .map_or(0.0, |tm| elevation::ground(tm, c.x, c.z));
                    let s = kind + ahead - dg * if hive { 0.3 } else { 0.6 } + held_bonus + ground * 3.0;
                    if best.is_none_or(|b| s > b.0) {
                        best = Some((s, c.id, cx, cz, free as usize));
                    }
                }
                if let Some((_, id, x, z, free)) = best {
                    send(
                        self,
                        &mut sent,
                        (x, z),
                        id,
                        (quota as usize).min(free).min(if hive { 2 } else { 3 }),
                    );
                }
            }
        }

        // Earners that wandered off come home.
        let stray: Vec<EntityId> = inv
            .earners
            .iter()
            .filter(|e| dist(e.x, e.z, base.0, base.1) > 30.0 && e.idle())
            .map(|e| e.id)
            .collect();
        if !stray.is_empty() {
            let _ = self.command(
                owner,
                Command::Move {
                    ids: stray,
                    x: milli(base.0 - fdir.0 * 12.0),
                    z: milli(base.1 - fdir.1 * 12.0),
                },
            );
        }
    }
}

/// How much more this general gets out of a unit than others would.
pub(super) fn general_edge(general: &str, def: &Value) -> f64 {
    let of = |k: &'static str| super::powers::general_mod(general, k, def, None);
    // Price and time are for all he gets of it.
    let n = f64::from(super::edges::armor::batch(general, def));
    of("dmg") * of("hp") * of("range") * n * n / (of("cost") * of("time"))
}

fn can_build_role(force: &Value, role: &str) -> bool {
    force["builds"].as_array().is_some_and(|b| b.iter().any(|r| r == role))
}

/// Powers that hurt whatever is around the target (JS `DMGPOW`).
const DAMAGE_POWERS: &[&str] = &[
    "strike",
    "paveway",
    "carpet",
    "dronestrike",
    "barrage",
    "firestorm",
    "scudstrike",
    "rodong",
    "tomahawk",
    "barracuda",
    "dongfeng",
    "mortars",
    "heist",
    "mop",
    "hgv",
    "shahedwave",
    "stormshadow",
    "brimstone",
    "stormsalvo",
    "iskander",
    "kalibr",
    "oreshnik",
    "hwasong",
    "hwasongsalvo",
    "kn25salvo",
    "tot",
];

/// Powers that put troops down at the target.
const LANDINGS: &[&str] = &["airdrop", "paradrop", "vdvdrop", "an2drop"];

impl Game {
    /// Upgrades, power research and power use, after the matching parts of
    /// `aiStep` in `src/ai.js`.
    #[allow(clippy::too_many_arguments)]
    fn bot_generals(
        &mut self,
        owner: usize,
        a: &mut BotMemory,
        army: &[&Seen],
        robots: usize,
        attackers: &[&Seen],
        alert: Option<Alert>,
        base: (f64, f64),
        gather: (f64, f64),
        fdir: (f64, f64),
        foe: usize,
        enemies: &[usize],
        t: f64,
    ) {
        let catalog = crate::data::GameCatalog::embedded();
        let team = self.players[owner].team;
        let free_building = |g: &Game, role: &str| {
            g.entities
                .values()
                .find(|b| {
                    b.owner == owner
                        && b.kind == EntityKind::Building
                        && b.construction.is_none()
                        && b.research.is_none()
                        && abilities::unit_def(b).is_some_and(|d| d["role"] == role)
                })
                .map(|b| b.id)
        };
        if t > a.research_at {
            a.research_at = t + 6.0;
            // Buy power marks once rich enough.
            let mark = self.players[owner].powers.iter().find_map(|s| {
                let (_, cost) = self.mark_offer(owner, &s.id)?;
                (self.players[owner].credits > cost + 3000).then(|| s.id.clone())
            });
            if let Some(power_id) = mark {
                let _ = self.command(owner, Command::MarkPower { power_id });
            }
            if army.len() + robots >= 10 {
                let faction = self.players[owner].faction.key();
                let options: Vec<(String, EntityId)> = catalog.raw()["upgrades"][faction]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|u| {
                        let id = u["id"].as_str()?;
                        let cost = u["cost"].as_f64()? as i32;
                        if self.players[owner].upgrades.contains(id)
                            || self.researching(owner, id)
                            || self.players[owner].credits <= cost + 1800
                            || self.players[owner].stock < super::materials::ore(u)
                            || !self.upgrade_open(owner, u)
                            || self.upgrade_blocker(owner, u).is_some()
                        {
                            return None;
                        }
                        Some((id.to_owned(), free_building(self, u["bld"].as_str()?)?))
                    })
                    .collect();
                // Per-unit upgrades for the unit type the bot fields most of.
                let mut fielded: BTreeMap<&str, usize> = BTreeMap::new();
                // Armed units only: haulers, builders and medics wait.
                for e in self.entities.values() {
                    if e.owner == owner && e.kind == EntityKind::Unit && e.spec.damage > 0 {
                        if let Some(id) = e.catalog_id.as_deref() {
                            *fielded.entry(id).or_default() += 1;
                        }
                    }
                }
                let unit_turn = t > a.unit_upgrade_at;
                let unit_pick = catalog
                    .unit_upgrades(faction)
                    .iter()
                    .filter_map(|u| {
                        let id = u["id"].as_str()?;
                        let cost = u["cost"].as_f64()? as i32;
                        let unit = u["unit"].as_str()?;
                        // Worth it once enough money stands in that unit.
                        let n = fielded.get(unit).copied().unwrap_or(0);
                        let worth = n as f64 * catalog.unit(unit)?["cost"].as_f64()?;
                        if !unit_turn
                            || n < 2
                            || worth < 2.0 * f64::from(cost)
                            || self.players[owner].upgrades.contains(id)
                            || self.researching(owner, id)
                            || self.players[owner].credits <= cost + if self.smart(owner) { 2000 } else { 500 }
                            || !self.upgrade_open(owner, u)
                            || self.upgrade_blocker(owner, u).is_some()
                        {
                            return None;
                        }
                        Some((n, id.to_owned(), free_building(self, u["bld"].as_str()?)?))
                    })
                    .max_by_key(|o| o.0);
                if let Some((_, id, building)) =
                    unit_pick.filter(|_| options.is_empty() || self.bot_random() < 0.5)
                {
                    if self
                        .command(
                            owner,
                            Command::Upgrade {
                                building,
                                upgrade_id: id,
                            },
                        )
                        .is_ok()
                    {
                        // One unit upgrade every 75 s at most, more with a full purse.
                        a.unit_upgrade_at = t + if self.players[owner].credits > FLUSH { 25.0 } else { 75.0 };
                    }
                } else if !options.is_empty() {
                    // What the map's own material buys goes first, the nation's own last on that list.
                    let own = options.iter().rposition(|o| catalog.upgrade(&o.0).is_some_and(|u| super::materials::ore(u) > 0));
                    let i = own.unwrap_or((self.bot_random() * options.len() as f64) as usize);
                    let (id, building) = options[i.min(options.len() - 1)].clone();
                    let _ = self.command(
                        owner,
                        Command::Upgrade {
                            building,
                            upgrade_id: id,
                        },
                    );
                }
            }
            // Research the cheapest power the bot can; the army holds back
            // that much money for it (JS `A.rsave`).
            let mut best: Option<(String, EntityId, i32)> = None;
            for s in self.players[owner].powers.clone() {
                let Some(p) = catalog.power(&s.id) else {
                    continue;
                };
                let Some(res) = p["res"].as_f64().map(|v| v as i32) else {
                    continue;
                };
                if self.players[owner]
                    .researched_powers
                    .get(&s.id)
                    .copied()
                    .unwrap_or(false)
                    || s.tier > self.players[owner].rank
                    || self.researching(owner, &s.id)
                    || self.left_alone(owner, &s.id)
                    || best.as_ref().is_some_and(|b| b.0 == "nightraid" || s.id != "nightraid" && res >= b.2)
                {
                    continue;
                }
                if let Some(b) = p["bld"].as_str().and_then(|r| free_building(self, r)) {
                    best = Some((s.id.clone(), b, res));
                }
            }
            a.rsave = match &best {
                Some((id, _, res)) if army.len() >= if id == "nightraid" { 5 } else { 8 } => res + 300,
                _ => 0,
            };
            if let Some((power_id, building, res)) = best {
                let spare = if army.len() >= 8 { 300 } else { 900 };
                if self.players[owner].credits >= res + spare {
                    let _ = self.command(owner, Command::Research { building, power_id });
                    a.rsave = 0;
                }
            }
        }
        if t <= a.power_at {
            return;
        }
        let slow = if self.players[owner].bot.is_some_and(|l| l < 2) { 4.0 } else { 1.0 };
        a.power_at = t + (4.0 + self.bot_random() * 6.0) * slow;
        let foe_home = self.bot_start(foe).unwrap_or(base);
        // A robotic force picks its own targets: follow the strike group.
        let strike = self.fleets.get(&owner).and_then(|f| f.ops.iter().find(|o| !o.defend && o.phase == super::fleet::Phase::Go));
        let strike = strike.map(|o| (f64::from(o.at.0) / 1000.0, f64::from(o.at.1) / 1000.0));
        let target = strike.or(a.target);
        let pushing = attackers.len() > 3 || strike.is_some();
        let al_at = alert.map(|al| (f64::from(al.x) / 1000.0, f64::from(al.z) / 1000.0));
        let al_src = alert.map(|al| (f64::from(al.sx) / 1000.0, f64::from(al.sz) / 1000.0));

        let ready_soon = |g: &Game, id: &str| {
            g.players[owner]
                .powers
                .iter()
                .any(|q| q.id == id && q.left <= 6 * TICKS_PER_SECOND && !g.power_locked(owner, q))
        };
        let at_xz = |e: &Entity| (f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0);
        for s in self.players[owner].powers.clone() {
            // The Thunder Run has its own eye for the moment (`edges/armor.rs`).
            if s.left > 0 || s.id == "thunder" || self.power_locked(owner, &s) {
                continue;
            }
            let r = catalog
                .power(&s.id)
                .and_then(|p| p["r"].as_f64())
                .unwrap_or(8.0);
            let mut at: Option<(f64, f64)> = None;
            let id = s.id.as_str();
            // Bombs, landings and the scan come when the wave goes up the ramp.
            // Nobody loses a whole army to one bomb in the opening.
            let from = if id == "tot" { Phase::Small } else { Phase::Real };
            if DAMAGE_POWERS.contains(&id) && super::threat::phase(self.players[owner].bot.unwrap_or(0), t) < from {
                continue;
            }
            if a.crest.is_some() && a.stage.is_some() && alert.is_none() && (id == "recon" || DAMAGE_POWERS.contains(&id) || LANDINGS.contains(&id)) {
                continue;
            }
            if id == "harm" || id == "decoysalvo" {
                // HARM goes where the most air defense and C-RAM is; the
                // decoy salvo goes onto C-RAM just before something C-RAM
                // would stop.
                let harm = id == "harm";
                if !harm
                    && !ready_soon(self, "mortars")
                    && !ready_soon(self, "scudstrike")
                    && !attackers.iter().any(|e| tagged(e.def, "arty"))
                {
                    continue;
                }
                let worth = |d: &Value| {
                    if truthy(&d["pd"]) {
                        1.0
                    } else if harm
                        && d["w"]["aa"].as_bool().unwrap_or(false)
                        && d["w"]["ag"] == false
                    {
                        1.0
                    } else if harm && truthy(&d["cbr"]) {
                        0.5
                    } else {
                        0.0
                    }
                };
                let sites: Vec<(f64, f64)> = self
                    .entities
                    .values()
                    .filter(|b| {
                        b.kind == EntityKind::Building
                            && enemies.contains(&b.owner)
                            && b.construction.is_none()
                            && self.explored(team, b.x, b.z)
                            && abilities::unit_def(b).is_some_and(|d| worth(d) > 0.0)
                    })
                    .map(at_xz)
                    .collect();
                let mut best = if harm { 1.5 } else { 0.5 };
                for (bx, bz) in sites {
                    let v: f64 = self
                        .entities
                        .values()
                        .filter(|t| {
                            t.kind == EntityKind::Building
                                && self.players[t.owner].team != team
                                && t.construction.is_none()
                                && dist(f64::from(t.x) / 1000.0, f64::from(t.z) / 1000.0, bx, bz)
                                    < r
                        })
                        .filter_map(abilities::unit_def)
                        .map(worth)
                        .sum();
                    if v > best {
                        best = v;
                        at = Some((bx, bz));
                    }
                }
                if let (Some(p), false) = (at, harm) {
                    a.chain = Some((p.0, p.1, t + 10.0));
                    a.power_at = t + 2.5;
                }
            } else if id == "tot" {
                at = self.bot_tot(owner, enemies);
            } else if id == "heist" {
                at = self
                    .entities
                    .values()
                    .filter(|b| b.owner == foe && b.kind == EntityKind::Building)
                    .filter(|b| {
                        abilities::unit_def(b)
                            .is_some_and(|d| d["role"] == "depot" || d["role"] == "hq")
                    })
                    .find(|b| self.explored(team, b.x, b.z))
                    .map(at_xz);
            } else if id == "terror" {
                let mut best = 0.0;
                for b in self.entities.values().filter(|b| self.can_turn(b, team)) {
                    let d = abilities::unit_def(b).expect("can_turn checks");
                    let v = d["cost"].as_f64().unwrap_or(0.0)
                        * if d["w"].is_object() { 1.3 } else { 1.0 }
                        * f64::from(b.hp)
                        / f64::from(b.spec.hp.max(1));
                    if v > best {
                        best = v;
                        at = Some(at_xz(b));
                    }
                }
            } else if (id == "mortars" || id == "scudstrike") && a.chain.is_some_and(|c| c.2 > t) {
                // Follow up the decoy salvo while the C-RAM is busy.
                at = a.chain.take().map(|c| (c.0, c.1));
            } else if DAMAGE_POWERS.contains(&id) {
                // From here on it is not saved for a better moment.
                let mut best = if t > 720.0 && self.players[owner].bot.is_some_and(|l| l >= 2) { 400.0 } else { 800.0 };
                let candidates: Vec<(f64, f64)> = self
                    .entities
                    .values()
                    .filter(|b| enemies.contains(&b.owner) && b.kind == EntityKind::Building)
                    .filter(|b| abilities::unit_def(b).is_some_and(|d| d["role"] != "derrick"))
                    .filter(|b| self.explored(team, b.x, b.z))
                    .map(at_xz)
                    .collect();
                for (bx, bz) in candidates {
                    if self.bot_random() < 0.4 {
                        continue;
                    }
                    let v: f64 = self
                        .entities
                        .values()
                        .filter(|e| self.players[e.owner].team != team && e.inside.is_none())
                        .filter(|e| {
                            dist(f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0, bx, bz) < r
                                && if e.kind == EntityKind::Building { self.explored(team, e.x, e.z) } else { self.sees(team, e) }
                        })
                        .map(|e| {
                            let d = abilities::unit_def(e);
                            let cost = d.and_then(|d| d["cost"].as_f64()).unwrap_or(0.0);
                            let armed = d.is_some_and(|d| d["w"].is_object());
                            cost * if armed && e.kind == EntityKind::Building {
                                1.6
                            } else {
                                1.0
                            }
                        })
                        .sum();
                    if v > best {
                        best = v;
                        at = Some((bx, bz));
                    }
                }
            } else if id == "recon" {
                at = Some(a.crest.filter(|_| pushing).unwrap_or(foe_home));
            } else if id == "repair" {
                let hurt: Vec<(f64, f64)> = self
                    .entities
                    .values()
                    .filter(|u| {
                        u.owner == owner && u.kind == EntityKind::Unit && u.inside.is_none()
                    })
                    .filter(|u| u.hp * 100 < u.spec.hp * 65)
                    .map(at_xz)
                    .collect();
                for e in army {
                    if e.hp * 10 > e.max_hp * 6 {
                        continue;
                    }
                    let n = hurt.iter().filter(|u| dist(u.0, u.1, e.x, e.z) < r).count();
                    if n >= 3 {
                        at = Some((e.x, e.z));
                        break;
                    }
                }
            } else if id == "firmware" {
                at = strike.or(al_at.filter(|_| robots > 5));
            } else if id == "tanker" {
                at = self.tanker_spot(owner, target, base);
            } else if id == "airdrop" || id == "arsenal" {
                at = al_at.or(target.map(|_| gather));
            } else if id == "nightraid" {
                at = self.raid_spot(owner, &a.looks).filter(|_| t > a.first * 0.6);
            } else if id == "blackout" {
                at = target.filter(|_| pushing);
            } else if id == "ewjam" || id == "ukjam" {
                at = al_src.or(target.filter(|_| pushing));
            } else if id == "airlift" || id == "chinook" || id == "scraprun" {
                at = Some(base);
            } else if id == "decoys" {
                at = Some((gather.0 + fdir.0 * 14.0, gather.1 + fdir.1 * 14.0));
            } else if id == "ambush" {
                if t > a.first * 0.6 {
                    let depot = self
                        .entities
                        .values()
                        .filter(|b| b.owner == foe && b.kind == EntityKind::Building)
                        .find(|b| abilities::unit_def(b).is_some_and(|d| d["role"] == "depot"))
                        .map(at_xz)
                        .or_else(|| self.bot_home(foe));
                    if let Some(depot) = depot {
                        let jx = (self.bot_random() - 0.5) * 16.0;
                        let jz = 12.0 + self.bot_random() * 8.0;
                        at = Some((depot.0 + jx, depot.1 + jz));
                    }
                }
            } else if t > a.first * 0.6 {
                at = target.or_else(|| {
                    self.nearest_enemy_building(team, enemies, Some(foe), base.0, base.1)
                        .map(|(x, z, _)| (x, z))
                });
            }
            let Some((x, z)) = at else { continue };
            let before = self.entities.keys().max().copied().unwrap_or(0);
            let used = self
                .command(
                    owner,
                    Command::ActivatePower {
                        power_id: s.id.clone(),
                        x: milli(x),
                        z: milli(z),
                    },
                )
                .is_ok();
            if used {
                if id != "airdrop" && id != "nightraid" {
                    for e in self.entities.values().filter(|e| {
                        e.id > before
                            && e.owner == owner
                            && e.kind == EntityKind::Unit
                            && e.spec.damage > 0
                    }) {
                        a.stance.insert(e.id, Stance::Attack);
                    }
                }
                break;
            } else if id == "decoysalvo" {
                a.chain = None;
            }
        }
    }

    /// The enemy building nearest to (x, z), skipping derricks (JS
    /// `nearestEnemyBld`): map units and its id.
    fn nearest_enemy_building(
        &self,
        team: u8,
        enemies: &[usize],
        only: Option<usize>,
        x: f64,
        z: f64,
    ) -> Option<(f64, f64, EntityId)> {
        self.entities
            .values()
            .filter(|e| {
                e.kind == EntityKind::Building
                    && enemies.contains(&e.owner)
                    && only.is_none_or(|q| e.owner == q)
                    && !self.hidden(team, e)
                    && abilities::unit_def(e).is_some_and(|d| d["role"] != "derrick")
            })
            .map(|e| (f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0, e.id))
            .min_by(|p, q| dist(p.0, p.1, x, z).total_cmp(&dist(q.0, q.1, x, z)))
    }
}
