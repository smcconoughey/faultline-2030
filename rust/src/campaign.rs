//! The campaign: six short missions that teach the kill chain, one system
//! each, and then demand it.
//!
//! 1. First Light: build a base and capture oil.
//! 2. The Crest: take a hill and hold it against a larger force.
//! 3. Spade and Wire: dig a trench line, hold it, then break the enemy's.
//! 4. Eyes Forward: mark targets for artillery, lose the scout, finish
//!    without it.
//! 5. Tidewater: build a fleet and sink theirs.
//! 6. Two Fronts: an army past what its supply chain carries, two enemies,
//!    one attack to choose.
//!
//! A mission is a normal [`Game`] plus a [`Run`] that the client calls after
//! every simulation step. The run spawns scripted forces, gives the enemy
//! orders, tracks the objectives and decides the outcome; it never touches
//! the simulation's rules, so everything taught here works the same way in
//! a skirmish. Missions are local only (no LAN).

use serde::{Deserialize, Serialize};
use crate::sim::{Command, Config, DigStage, EntityId, EntityKind, Faction, Game, GameError, ObjectiveKind, PlayerConfig, TICKS_PER_SECOND};

const TPS: u64 = TICKS_PER_SECOND as u64;
/// The script looks at the battlefield twice a second.
const BEAT: u64 = TPS / 2;

/// The sentence the campaign is built around.
pub const PITCH: &str = "Faultline 2030 is the RTS where you win by seeing first, striking at range, and holding the ground.";

/// A mission as the campaign screen lists it.
#[derive(Clone, Copy, Debug)]
pub struct MissionInfo {
    pub id: &'static str,
    pub title: &'static str,
    /// The one system it introduces.
    pub system: &'static str,
    pub map: &'static str,
    pub you: Faction,
    pub foes: &'static [Faction],
    /// Briefing paragraphs.
    pub brief: &'static [&'static str],
}

pub const MISSIONS: [MissionInfo; 6] = [
    MissionInfo {
        id: "first_light",
        title: "First Light",
        system: "Build and capture",
        map: "dustdevil",
        you: Faction::Coalition,
        foes: &[Faction::Russia],
        brief: &[
            "Faultline 2030 is the RTS where you win by seeing first, striking at range, and holding the ground. This campaign teaches all three.",
            "Spring 2030. The ceasefire along the Faultline has broken. Task Force Kestrel, the lead brigade of Joint Task Force Lancer, lands ahead of the main force with orders to hold the oil fields at Dust Devil until the corps arrives.",
            "There is no base yet. Your Dozer builds; Raiders capture. Oil derricks pay for everything that follows, so the side that holds the oil sets the pace of the war.",
            "Build a Barracks, train Raiders, take three derricks, and put up a Motor Pool. Expect the 9th Expeditionary Corps to test you once you hold the oil.",
        ],
    },
    MissionInfo {
        id: "the_crest",
        title: "The Crest",
        system: "High ground",
        map: "serpent",
        you: Faction::Coalition,
        foes: &[Faction::Russia],
        brief: &[
            "Serpent Pass. A battalion of the 9th Corps is moving up the valley road to cut the pass. You have a company and four and a half minutes before help arrives.",
            "You can race them down the road, or take the hill above it. From the crest your troops see further, fire further and hit harder; anything climbing toward you is slowed and shoots up into cover.",
            "Take the crest and hold it. If they push you off it, the pass is lost.",
        ],
    },
    MissionInfo {
        id: "spade_and_wire",
        title: "Spade and Wire",
        system: "Trenches",
        map: "frostline",
        you: Faction::Coalition,
        foes: &[Faction::Russia],
        brief: &[
            "Frostline, winter. Both sides have run out of open ground. Infantry that stops and stays together digs in: a trench, then wattle, sandbags, wire, and camouflage, each stage harder to kill.",
            "First dig your own line on the marked ground and hold it against an assault. Then break theirs: their wire slows infantry, their trench blunts direct fire. Engineers sweep wire; artillery does not care about trenches.",
        ],
    },
    MissionInfo {
        id: "eyes_forward",
        title: "Eyes Forward",
        system: "Marking for artillery",
        map: "crossroads",
        you: Faction::Coalition,
        foes: &[Faction::Russia],
        brief: &[
            "Crossroads. An enemy gun battery and an air-defense site stand between the corps and the bridge.",
            "Your Humvees are scouts: everything they see is marked. Your Paladins are datalinked: against a marked target they reach 60 m instead of 50 and hit 20% harder. Their guns see 28 m. Yours outrange their eyes, as long as someone is marking.",
            "Find the battery and destroy it with the guns. Then finish the air-defense site. Do not count on keeping the scouts.",
        ],
    },
    MissionInfo {
        id: "tidewater",
        title: "Tidewater",
        system: "The fleet",
        map: "tidewater",
        you: Faction::Coalition,
        foes: &[Faction::Russia],
        brief: &[
            "Tidewater Strait. The corps cannot cross while an enemy flotilla holds the water. Ships sail only on open water, and only ships, aircraft and long guns can reach them.",
            "Build a Naval Station on the shore, launch warships, sink the flotilla and destroy the naval base that keeps it at sea. Ships that limp back to their own dock are repaired.",
        ],
    },
    MissionInfo {
        id: "two_fronts",
        title: "Two Fronts",
        system: "Logistics strain",
        map: "tripoint",
        you: Faction::Coalition,
        foes: &[Faction::Russia, Faction::Korea],
        brief: &[
            "Tripoint. The corps has arrived and the war has two fronts: Russian forces on one flank, North Korean forces on the other.",
            "You have more army than your supply chain carries. Past the limit, upkeep drains your cash every minute, and from Strain II your factories slow down too; Logistics Hubs carry more, and losses carry less. You cannot be strong everywhere.",
            "Bring the strain down, then pick one front and knock it out, then the other. The front you are not attacking will not wait.",
        ],
    },
];

/// Whether an objective is still open, done or failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GoalState {
    Open,
    Done,
    Failed,
}

/// One line of the objectives panel.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Goal {
    pub text: String,
    pub state: GoalState,
    /// (have, need), shown after the text.
    pub progress: Option<(i64, i64)>,
}

/// A place on the map the panel points at: drawn as a ring with a label.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Marker {
    pub x: i32,
    pub z: i32,
    pub r: i32,
    pub label: String,
    pub hostile: bool,
}

/// How a message reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tone {
    Info,
    Good,
    Warn,
    /// A teaching hint: shown longer, with its own look.
    Tip,
}

/// How a mission ended.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
    pub win: bool,
    pub why: String,
}

/// A mission in progress.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(deserialize = "'de: 'static"))]
pub struct Run {
    pub mission: usize,
    /// The player's seat.
    pub me: usize,
    pub goals: Vec<Goal>,
    pub markers: Vec<Marker>,
    /// Messages since the client last took them.
    pub notes: Vec<(Tone, String)>,
    pub outcome: Option<Outcome>,
    /// Seats a computer plays, and at what level.
    pub bots: Vec<(usize, u8)>,
    /// Where the camera should look, once.
    pub focus: Option<(i32, i32)>,
    /// A countdown shown on the panel: label and the tick it runs out.
    pub clock: Option<(String, u64)>,
    phase: u8,
    since: u64,
    spots: Vec<(i32, i32)>,
    groups: Vec<Vec<EntityId>>,
    flags: u32,
}

/// Start mission `index`.
pub fn start(index: usize, seed: u32) -> Result<(Game, Run), GameError> {
    let info = MISSIONS.get(index).ok_or(GameError::InvalidConfig)?;
    let mut players = vec![PlayerConfig { faction: info.you, team: 0, starting_credits: 0 }];
    for f in info.foes {
        players.push(PlayerConfig { faction: *f, team: 1, starting_credits: 0 });
    }
    // Crossroads: the far corner, across the whole map.
    let spots: Vec<Option<usize>> = match info.id {
        "eyes_forward" => vec![Some(0), Some(2)],
        _ => Vec::new(),
    };
    let mut g = Game::new_on_map_at(Config { seed, half_extent_milli: 1, players }, info.map, &spots)?;
    // Each mission teaches one system on its own terms: no national openings.
    g.clear_openings();
    for p in 0..g.players.len() {
        let gens = Game::generals_of(g.players[p].faction);
        if let Some(first) = gens.first() {
            g.set_general(p, first).ok();
        }
    }
    let mut run = Run {
        mission: index,
        me: 0,
        goals: Vec::new(),
        markers: Vec::new(),
        notes: Vec::new(),
        outcome: None,
        bots: Vec::new(),
        focus: None,
        clock: None,
        phase: 0,
        since: 0,
        spots: Vec::new(),
        groups: Vec::new(),
        flags: 0,
    };
    match info.id {
        "first_light" => first_light::setup(&mut g, &mut run),
        "the_crest" => crest::setup(&mut g, &mut run),
        "spade_and_wire" => trenches::setup(&mut g, &mut run),
        "eyes_forward" => marking::setup(&mut g, &mut run),
        "tidewater" => fleet::setup(&mut g, &mut run),
        _ => strain::setup(&mut g, &mut run),
    }
    g.drain_events();
    Ok((g, run))
}

/// The mission script in a saved game.
impl Run {
    pub fn to_json(&self) -> Result<Vec<u8>, String> {
        serde_json::to_vec(self).map_err(|e| e.to_string())
    }
    /// The few kilobytes read are kept for good, so that the script may hold
    /// `&'static str`s.
    pub fn from_json(bytes: &[u8]) -> Result<Self, String> {
        let run: Self = serde_json::from_slice(Vec::leak(bytes.to_vec())).map_err(|e| e.to_string())?;
        if run.mission >= MISSIONS.len() {
            return Err("no such mission".into());
        }
        Ok(run)
    }
}

impl Run {
    pub fn info(&self) -> &'static MissionInfo {
        &MISSIONS[self.mission]
    }

    /// Call after every [`Game::step`].
    pub fn tick(&mut self, g: &mut Game) {
        if self.outcome.is_some() || g.tick % BEAT != 0 {
            return;
        }
        // A knockout decides any mission.
        if g.players[self.me].defeated {
            self.lose("Your base was destroyed.");
            return;
        }
        if g.over {
            if g.win_team == Some(g.players[self.me].team) {
                self.win("Every enemy force on the map was knocked out.");
            } else {
                self.lose("Your force was knocked out.");
            }
            return;
        }
        match self.info().id {
            "first_light" => first_light::tick(g, self),
            "the_crest" => crest::tick(g, self),
            "spade_and_wire" => trenches::tick(g, self),
            "eyes_forward" => marking::tick(g, self),
            "tidewater" => fleet::tick(g, self),
            _ => strain::tick(g, self),
        }
    }

    /// Take the messages queued since the last call.
    pub fn take_notes(&mut self) -> Vec<(Tone, String)> {
        std::mem::take(&mut self.notes)
    }

    fn say(&mut self, tone: Tone, text: impl Into<String>) {
        self.notes.push((tone, text.into()));
    }
    fn goal(&mut self, text: impl Into<String>) -> usize {
        self.goals.push(Goal { text: text.into(), state: GoalState::Open, progress: None });
        self.goals.len() - 1
    }
    fn done(&mut self, i: usize) -> bool {
        self.goals.get(i).is_some_and(|g| g.state == GoalState::Done)
    }
    /// Mark goal `i` done (once); true the first time.
    fn tick_off(&mut self, i: usize) -> bool {
        match self.goals.get_mut(i) {
            Some(g) if g.state == GoalState::Open => {
                g.state = GoalState::Done;
                true
            }
            _ => false,
        }
    }
    fn progress(&mut self, i: usize, have: i64, need: i64) {
        if let Some(g) = self.goals.get_mut(i) {
            g.progress = Some((have.min(need), need));
        }
    }
    fn win(&mut self, why: &str) {
        if self.outcome.is_none() {
            for g in &mut self.goals {
                if g.state == GoalState::Open {
                    g.state = GoalState::Done;
                }
            }
            self.outcome = Some(Outcome { win: true, why: why.to_owned() });
        }
    }
    fn lose(&mut self, why: &str) {
        if self.outcome.is_none() {
            for g in &mut self.goals {
                if g.state == GoalState::Open {
                    g.state = GoalState::Failed;
                }
            }
            self.outcome = Some(Outcome { win: false, why: why.to_owned() });
        }
    }
    fn phase_to(&mut self, g: &Game, phase: u8) {
        self.phase = phase;
        self.since = g.tick;
    }
    fn secs_in(&self, g: &Game) -> u64 {
        (g.tick - self.since) / TPS
    }
    fn flag(&mut self, bit: u32) -> bool {
        let first = self.flags & (1 << bit) == 0;
        self.flags |= 1 << bit;
        first
    }
}

/* ---------- helpers ---------- */

fn catalog() -> &'static crate::data::GameCatalog {
    crate::data::GameCatalog::embedded()
}

/// The faction's display name (the catalog's, so a rename reaches here).
pub fn faction_name(f: Faction) -> String {
    catalog().faction(f.key()).and_then(|d| d["name"].as_str()).unwrap_or(f.key()).to_owned()
}

/// A building's display name for a faction.
fn bld_name(f: Faction, role: &str) -> String {
    let c = catalog();
    c.faction(f.key())
        .and_then(|d| d["names"][role].as_str())
        .or_else(|| c.building(&format!("{}_{role}", f.key())).and_then(|d| d["name"].as_str()))
        .map(String::from)
        .unwrap_or_else(|| role.to_owned())
}

fn unit_name(id: &str) -> String {
    catalog().unit(id).and_then(|d| d["name"].as_str()).unwrap_or(id).to_owned()
}

fn role_of(e: &crate::sim::Entity) -> &'static str {
    let c = catalog();
    let d = e.catalog_id.as_deref().and_then(|id| if e.kind == EntityKind::Unit { c.unit(id) } else { c.building(id) });
    d.and_then(|d| d["role"].as_str()).unwrap_or("")
}

/// The point `frac` of the way from `a` to `b`.
fn toward(a: (i32, i32), b: (i32, i32), frac: f64) -> (i32, i32) {
    (a.0 + (f64::from(b.0 - a.0) * frac) as i32, a.1 + (f64::from(b.1 - a.1) * frac) as i32)
}

/// `d` milli-units from `a` in the direction of `b`, then `side` to the right.
fn offset(a: (i32, i32), b: (i32, i32), d: i32, side: i32) -> (i32, i32) {
    let (dx, dz) = (f64::from(b.0 - a.0), f64::from(b.1 - a.1));
    let l = (dx * dx + dz * dz).sqrt().max(1.0);
    let (ux, uz) = (dx / l, dz / l);
    (a.0 + (ux * f64::from(d) - uz * f64::from(side)) as i32, a.1 + (uz * f64::from(d) + ux * f64::from(side)) as i32)
}

fn m(x: f64, z: f64) -> (i32, i32) {
    ((x * 1000.0) as i32, (z * 1000.0) as i32)
}

fn dist2(a: (i32, i32), b: (i32, i32)) -> i64 {
    (i64::from(a.0) - i64::from(b.0)).pow(2) + (i64::from(a.1) - i64::from(b.1)).pow(2)
}

fn near(e: &crate::sim::Entity, p: (i32, i32), r: i32) -> bool {
    dist2((e.x, e.z), p) <= i64::from(r).pow(2)
}

/// The nearest ground a vehicle can stand on.
fn ground(g: &Game, p: (i32, i32)) -> (i32, i32) {
    let Some(t) = g.terrain.as_ref() else { return p };
    let (cx, cz) = t.world_cell(p.0, p.1);
    t.nearest_walkable(cx, cz, false, 40).map_or(p, |(a, b)| t.cell_center(a, b))
}

/// The highest ground a vehicle can reach within `r` of `p`: a hill's crest.
fn crest(g: &Game, p: (i32, i32), r: i32) -> (i32, i32) {
    let Some(t) = g.terrain.as_ref() else { return p };
    let cell = (t.half_extent_milli * 2 / t.n as i32).max(1);
    let (cx, cz) = t.world_cell(p.0, p.1);
    let k = r / cell;
    let mut best = (f64::MIN, ground(g, p));
    for a in -k..=k {
        for b in -k..=k {
            if a * a + b * b > k * k || !t.walkable_cell(cx + a, cz + b, false) {
                continue;
            }
            let (x, z) = t.cell_center(cx + a, cz + b);
            let h = t.height_at(x, z);
            if h > best.0 {
                best = (h, (x, z));
            }
        }
    }
    best.1
}

/// Put a unit (or finished building) down for `owner` near `p`, free.
fn spawn(g: &mut Game, owner: usize, id: &str, p: (i32, i32)) -> Option<EntityId> {
    let naval = catalog().unit(id).is_some_and(crate::sim::naval::def_is_naval);
    let at = if naval { p } else { ground(g, p) };
    let before = g.players[owner].credits;
    g.players[owner].credits = 1_000_000;
    let ok = g.command(owner, Command::SpawnCatalogUnit { unit_id: id.to_owned(), x: at.0, z: at.1 }).is_ok();
    g.players[owner].credits = before;
    if ok {
        g.entities.keys().next_back().copied()
    } else {
        None
    }
}

/// A block of units around `at`, rows across the line from `at` to `face`.
fn squad(g: &mut Game, owner: usize, list: &[(&str, usize)], at: (i32, i32), face: (i32, i32)) -> Vec<EntityId> {
    squad_spaced(g, owner, list, at, face, 3200)
}

/// [`squad`] with `gap` milli-units between neighbours (infantry more than
/// 10 m apart do not dig in as a group where they stand).
fn squad_spaced(g: &mut Game, owner: usize, list: &[(&str, usize)], at: (i32, i32), face: (i32, i32), gap: i32) -> Vec<EntityId> {
    let n: usize = list.iter().map(|(_, k)| k).sum();
    let per_row = 6usize.min(n.max(1));
    let mut out = Vec::new();
    let mut k = 0usize;
    for (id, count) in list {
        for _ in 0..*count {
            let col = (k % per_row) as i32 - (per_row as i32 - 1) / 2;
            let row = (k / per_row) as i32;
            let p = offset(at, face, -row * gap.max(3500), col * gap);
            if let Some(e) = spawn(g, owner, id, p) {
                out.push(e);
            }
            k += 1;
        }
    }
    out
}

fn alive(g: &Game, ids: &[EntityId]) -> Vec<EntityId> {
    ids.iter().copied().filter(|id| g.entities.contains_key(id)).collect()
}

fn attack_move(g: &mut Game, owner: usize, ids: &[EntityId], p: (i32, i32)) {
    let ids = alive(g, ids);
    if !ids.is_empty() {
        let p = ground(g, p);
        g.command(owner, Command::AttackMove { ids, x: p.0, z: p.1 }).ok();
    }
}

/// Combat units (not builders, haulers or aircraft carriers of supply).
fn fighters(g: &Game, owner: usize) -> Vec<EntityId> {
    g.entities
        .values()
        .filter(|e| e.owner == owner && e.kind == EntityKind::Unit && e.spec.damage > 0 && e.inside.is_none() && role_of(e).is_empty())
        .map(|e| e.id)
        .collect()
}

fn count_near(g: &Game, owner: usize, p: (i32, i32), r: i32) -> usize {
    g.entities
        .values()
        .filter(|e| e.owner == owner && e.kind == EntityKind::Unit && e.spec.damage > 0 && near(e, p, r))
        .count()
}

fn has_building(g: &Game, owner: usize, role: &str) -> bool {
    g.has_completed_role(owner, role)
}

fn count_units(g: &Game, owner: usize, pred: impl Fn(&crate::sim::Entity) -> bool) -> usize {
    g.entities.values().filter(|e| e.owner == owner && e.kind == EntityKind::Unit && pred(e)).count()
}

/// A spot near `from` where `building` can stand, searching outward.
fn site_for(g: &Game, building: &str, from: (i32, i32), max_r: i32) -> Option<(i32, i32)> {
    let def = catalog().building(building)?;
    (0..max_r).find_map(|r: i32| {
        (-r..=r)
            .flat_map(|i| [(i, -r), (i, r), (-r, i), (r, i)])
            .map(|(i, j)| ((from.0 / 2000 + i) * 2000, (from.1 / 2000 + j) * 2000))
            .find(|&(x, z)| g.can_place_building(def, x, z))
    })
}

/// Show the team of `owner` the ground around `p` for `secs` (scouting reports).
fn reveal(g: &mut Game, owner: usize, p: (i32, i32), r: i32, secs: u64) {
    let team = g.players[owner].team;
    g.reveals.push(crate::sim::Reveal { team, x: p.0, z: p.1, r, until: g.tick + secs * TPS });
}

/// A finished building for `owner` near `from`.
fn put_building(g: &mut Game, owner: usize, building: &str, from: (i32, i32)) -> Option<EntityId> {
    let at = site_for(g, building, from, 40)?;
    let before = g.players[owner].credits;
    g.players[owner].credits = 1_000_000;
    let ok = g.command(owner, Command::SpawnCatalogUnit { unit_id: building.to_owned(), x: at.0, z: at.1 }).is_ok();
    g.players[owner].credits = before;
    ok.then(|| g.entities.keys().next_back().copied()).flatten()
}

/// A small finished base for an enemy seat around its headquarters:
/// power, the listed production roles and gun emplacements toward `face`.
fn enemy_base(g: &mut Game, owner: usize, roles: &[&str], turrets: usize, face: (i32, i32)) {
    let key = g.players[owner].faction.key();
    let home = g.starts[owner];
    put_building(g, owner, &format!("{key}_power"), offset(home, face, -12_000, -12_000));
    for (k, role) in roles.iter().enumerate() {
        let side = if k % 2 == 0 { 15_000 } else { -15_000 };
        put_building(g, owner, &format!("{key}_{role}"), offset(home, face, 4_000, side));
    }
    for k in 0..turrets {
        let side = (k as i32 - (turrets as i32 - 1) / 2) * 14_000;
        put_building(g, owner, &format!("{key}_turret"), offset(home, face, 24_000, side));
    }
    // A supply truck, so a computer player is not broke from the start.
    if let Some(h) = catalog().faction(key).and_then(|f| f["hauler"].as_str()).map(String::from) {
        spawn(g, owner, &h, offset(home, face, -10_000, 6_000));
    }
}

/// Keep a group where it stands: it fights what comes into reach and
/// goes back to its post.
fn hold(g: &mut Game, owner: usize, ids: &[EntityId], r: i32) {
    for id in alive(g, ids) {
        let (x, z) = (g.entities[&id].x, g.entities[&id].z);
        g.command(owner, Command::Guard { ids: vec![id], x, z, radius: r }).ok();
    }
}

fn mmss(secs: u64) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

/* ---------- 1. First Light: build and capture ---------- */

mod first_light {
    use super::*;

    const BARRACKS: usize = 0;
    const RAIDERS: usize = 1;
    const OIL: usize = 2;
    const FACTORY: usize = 3;
    const RAID: usize = 4;

    pub fn setup(g: &mut Game, run: &mut Run) {
        g.players[0].credits = 6000;
        let f = g.players[0].faction;
        let foe_face = g.starts[0];
        enemy_base(g, 1, &["barracks"], 2, foe_face);
        run.goal(format!("Build a {}", bld_name(f, "barracks")));
        run.goal(format!("Train three {}s", unit_name("c_ranger")));
        run.goal("Capture three oil derricks");
        run.goal(format!("Build a {}", bld_name(f, "factory")));
        run.focus = g.starts.first().copied();
        run.say(Tone::Tip, "Select your Dozer (left click), pick the Barracks from the build menu and place it near your base.");
        mark_oil(g, run);
    }

    fn mark_oil(g: &Game, run: &mut Run) {
        let home = g.starts[0];
        let mut free: Vec<_> = g.objectives.iter().filter(|o| o.kind == ObjectiveKind::Derrick && o.owner != Some(0)).collect();
        free.sort_by_key(|o| dist2((o.x, o.z), home));
        run.markers = free.iter().take(3).map(|o| Marker { x: o.x, z: o.z, r: o.radius + 1500, label: "Oil".into(), hostile: false }).collect();
    }

    pub fn tick(g: &mut Game, run: &mut Run) {
        if has_building(g, 0, "barracks") && run.tick_off(BARRACKS) {
            run.say(Tone::Good, "Barracks up.");
            run.say(Tone::Tip, "Select the Barracks and train Raiders. Raiders can capture; vehicles cannot.");
        }
        let raiders = count_units(g, 0, |e| e.catalog_id.as_deref() == Some("c_ranger")) as i64;
        run.progress(RAIDERS, raiders, 3);
        if raiders >= 3 && run.tick_off(RAIDERS) {
            run.say(Tone::Tip, "Select Raiders and right click an oil derrick to capture it. A captured derrick pays every few seconds.");
        }
        let held = g.objectives.iter().filter(|o| o.kind == ObjectiveKind::Derrick && o.owner == Some(0)).count() as i64;
        run.progress(OIL, held, 3);
        if held >= 3 && run.tick_off(OIL) {
            run.say(Tone::Good, "Three derricks held. The oil is paying.");
        }
        if !run.done(OIL) {
            mark_oil(g, run);
        } else if run.groups.is_empty() {
            run.markers.clear();
        }
        if has_building(g, 0, "factory") && run.tick_off(FACTORY) {
            run.say(Tone::Good, "Motor Pool up. Vehicles can be trained there.");
        }
        // Once the oil is held (or after seven minutes), the enemy probes it.
        let raid_due = run.done(OIL) || g.tick > 7 * 60 * TPS;
        if raid_due && run.flag(0) {
            let foe = g.players[1].faction;
            let target = g
                .objectives
                .iter()
                .filter(|o| o.kind == ObjectiveKind::Derrick && o.owner == Some(0))
                .max_by_key(|o| dist2((o.x, o.z), g.starts[0]))
                .map(|o| (o.x, o.z))
                .unwrap_or_else(|| toward(g.starts[0], g.starts[1], 0.35));
            let from = offset(target, g.starts[1], 55_000, 0);
            let ids = squad(g, 1, &[("r_motor", 5), ("r_btr", 1)], from, target);
            attack_move(g, 1, &ids, target);
            run.groups.push(ids);
            run.spots.push(target);
            let i = run.goal("Beat off the raid on your oil");
            debug_assert_eq!(i, RAID);
            run.markers = vec![Marker { x: target.0, z: target.1, r: 9000, label: "Raid".into(), hostile: true }];
            run.say(Tone::Warn, format!("{} raiders are moving on your oil.", faction_name(foe)));
        }
        if let Some(raid) = run.groups.first() {
            let left = alive(g, raid).len() as i64;
            run.progress(RAID, run.groups[0].len() as i64 - left, run.groups[0].len() as i64);
            if left == 0 && run.tick_off(RAID) {
                run.markers.clear();
                run.say(Tone::Good, "Raid beaten off.");
            } else if left > 0 && g.tick % (TPS * 10) == 0 {
                // Keep them coming at whatever oil we hold.
                let target = run.spots[0];
                let raid = run.groups[0].clone();
                attack_move(g, 1, &raid, target);
            }
        }
        if (0..=FACTORY).all(|i| run.done(i)) && run.done(RAID) {
            run.win("Base built, oil held, raid beaten off. The corps can land.");
        }
    }
}

/* ---------- 2. The Crest: high ground ---------- */

mod crest {
    use super::*;

    const TAKE: usize = 0;
    const HOLD: usize = 1;
    /// Radius of the crest that counts as holding it.
    const ZONE: i32 = 13_000;
    const HOLD_SECS: u64 = 270;

    pub fn setup(g: &mut Game, run: &mut Run) {
        g.players[0].credits = 600;
        let top = crest(g, m(-30.0, 34.0), 16_000);
        let home = g.starts[0];
        let at = toward(home, top, 0.4);
        squad(g, 0, &[("c_ranger", 6), ("c_javelin", 5), ("c_bradley", 2), ("c_abrams", 1), ("c_medic", 1), ("c_humvee", 1)], at, top);
        run.spots = vec![top, g.starts[1]];
        reveal(g, 0, top, 22_000, 60);
        run.goal("Take the crest: get troops onto the high ground");
        run.markers = vec![Marker { x: top.0, z: top.1, r: ZONE, label: "High ground".into(), hostile: false }];
        run.focus = Some(toward(at, top, 0.5));
        run.say(Tone::Tip, "Box select your company (left drag) and right click the marked crest. A unit on the high ground shows the HIGH GROUND chip.");
    }

    /// Where the enemy comes from: down the valley, toward their base.
    fn approach(run: &Run, side: i32) -> (i32, i32) {
        offset(run.spots[0], run.spots[1], 75_000, side)
    }

    pub fn tick(g: &mut Game, run: &mut Run) {
        let top = run.spots[0];
        let mine = count_near(g, 0, top, ZONE);
        if run.phase == 0 {
            run.progress(TAKE, mine as i64, 4);
            if mine >= 4 {
                run.tick_off(TAKE);
                run.goal(format!("Hold the crest for {}", mmss(HOLD_SECS)));
                run.clock = Some(("Reinforcements".into(), g.tick + HOLD_SECS * TPS));
                run.phase_to(g, 1);
                run.say(Tone::Good, "Crest taken.");
                run.say(Tone::Tip, "Up here your units see further, reach 12% further and hit 15% harder. Anything climbing toward you is slowed. Hold together on the top; a reverse slope hides you from guns on the far side.");
            } else if fighters(g, 0).is_empty() {
                run.lose("The company was destroyed before it reached the crest.");
            } else if run.secs_in(g) >= 45 {
                // The enemy does not wait for you to make up your mind.
                run.goal(format!("Hold the crest for {}", mmss(HOLD_SECS)));
                run.clock = Some(("Reinforcements".into(), g.tick + HOLD_SECS * TPS));
                run.phase_to(g, 1);
                run.say(Tone::Warn, "The enemy battalion is in the valley. Get onto the crest!");
            }
            return;
        }
        let t = run.secs_in(g);
        // Three waves, each bigger than the last, from the valley floor.
        let waves: [(u64, &[(&str, usize)], i32); 3] = [
            (15, &[("r_motor", 6), ("r_btr", 2)], -20_000),
            (95, &[("r_motor", 6), ("r_kornet", 3), ("r_bmp3", 2)], 20_000),
            (175, &[("r_shturm", 8), ("r_kornet", 2), ("r_t72", 2), ("r_bmp3", 1)], 0),
        ];
        for (k, (at, list, side)) in waves.iter().enumerate() {
            if t >= *at && run.flag(k as u32) {
                let from = approach(run, *side);
                let ids = squad(g, 1, list, from, top);
                attack_move(g, 1, &ids, top);
                run.groups.push(ids);
                run.say(Tone::Warn, match k {
                    0 => "Enemy infantry and BTRs coming up the valley.".to_owned(),
                    1 => "Second wave, with anti-tank teams.".to_owned(),
                    _ => "Main assault: tanks and assault infantry.".to_owned(),
                });
            }
        }
        // Stragglers that stopped keep pushing up.
        if g.tick % (TPS * 8) == 0 {
            let all: Vec<EntityId> = run.groups.iter().flatten().copied().collect();
            let idle: Vec<EntityId> = alive(g, &all)
                .into_iter()
                .filter(|id| g.entities.get(id).is_some_and(|e| matches!(e.order, crate::sim::Order::Idle)))
                .collect();
            attack_move(g, 1, &idle, top);
        }
        if !run.done(TAKE) {
            run.progress(TAKE, mine as i64, 4);
            if mine >= 4 && run.tick_off(TAKE) {
                run.say(Tone::Good, "Crest taken.");
            }
        }
        let theirs = count_near(g, 1, top, ZONE);
        if mine == 0 && theirs > 0 {
            if run.flag(10) {
                run.since = g.tick;
                run.say(Tone::Warn, "The enemy is on the crest. Retake it!");
            }
            if g.tick - run.since > 20 * TPS {
                run.lose("The enemy took the crest and the pass with it.");
                return;
            }
        } else if mine > 0 {
            run.flags &= !(1 << 10);
        }
        if fighters(g, 0).is_empty() {
            run.lose("The company was wiped out.");
            return;
        }
        let left = HOLD_SECS.saturating_sub(t);
        run.progress(HOLD, (HOLD_SECS - left) as i64, HOLD_SECS as i64);
        if left == 0 {
            run.win("The crest held until the corps arrived.");
        }
    }
}

/* ---------- 3. Spade and Wire: trenches ---------- */

mod trenches {
    use super::*;

    const DIG: usize = 0;
    const SANDBAGS: usize = 1;

    pub fn setup(g: &mut Game, run: &mut Run) {
        g.players[0].credits = 1500;
        let (home, foe) = (g.starts[0], g.starts[1]);
        let line = ground(g, toward(home, foe, 0.27));
        let theirs = ground(g, toward(home, foe, 0.72));
        // Strung out on the march, so they do not dig in where they stand.
        let at = toward(home, line, 0.35);
        squad_spaced(g, 0, &[("c_ranger", 8), ("c_javelin", 2), ("c_medic", 1)], at, line, 11_000);
        reveal(g, 0, line, 18_000, 40);
        // Their line: these dig in while you dig yours.
        let enemy = squad(g, 1, &[("r_motor", 10), ("r_kornet", 4), ("r_sniper", 1)], theirs, home);
        run.groups = vec![enemy, Vec::new(), Vec::new()];
        run.spots = vec![line, theirs];
        run.goal("Dig in: stop six or more infantry together on the marked line");
        run.markers = vec![Marker { x: line.0, z: line.1, r: 10_000, label: "Dig here".into(), hostile: false }];
        run.focus = Some(toward(at, line, 0.5));
        run.say(Tone::Tip, "Move your Raiders onto the marked ground and leave them there. Six or more infantry standing still together start digging after a few seconds.");
    }

    fn my_trench(g: &Game, run: &Run) -> Option<usize> {
        g.trenches.iter().position(|t| t.owner == 0 && dist2(t.centre(), run.spots[0]) < 30_000i64.pow(2))
    }

    fn their_trench(g: &Game, run: &Run) -> Option<usize> {
        g.trenches.iter().position(|t| t.owner == 1 && dist2(t.centre(), run.spots[1]) < 30_000i64.pow(2))
    }

    pub fn tick(g: &mut Game, run: &mut Run) {
        let line = run.spots[0];
        let theirs = run.spots[1];
        match run.phase {
            0 => {
                if let Some(i) = my_trench(g, run) {
                    let st = g.trenches[i].stage();
                    if st >= DigStage::Trench && run.tick_off(DIG) {
                        run.goal("Stay put until the line has sandbags");
                        run.say(Tone::Good, "Trench dug.");
                        run.say(Tone::Tip, "The longer they stay, the better the line: wattle, then sandbags, then wire, then camouflage nets. Moving off the line starts over.");
                    }
                    let secs = i64::from(g.trenches[i].secs);
                    run.progress(SANDBAGS, secs, 45);
                    if st >= DigStage::Sandbags && run.tick_off(SANDBAGS) {
                        run.phase_to(g, 1);
                    }
                }
                if run.phase == 0 && g.tick >= 100 * TPS {
                    // Dug in or not, the assault comes.
                    run.phase_to(g, 1);
                }
                if count_units(g, 0, |e| e.catalog_id.as_deref().and_then(|id| catalog().unit(id)).is_some_and(|d| !d["dig"].is_null())) < 6 && !run.done(DIG) {
                    run.lose("Too few infantry left to dig a line.");
                }
            }
            1 => {
                // The assault on your line.
                if run.flag(0) {
                    let from = offset(line, g.starts[1], 60_000, 0);
                    let ids = squad(g, 1, &[("r_shturm", 10), ("r_btr", 2)], from, line);
                    attack_move(g, 1, &ids, line);
                    run.groups[1] = ids;
                    run.goal("Hold your trench line against the assault");
                    run.say(Tone::Warn, "Assault infantry coming at your line. Stay in the trench: it takes the edge off their fire.");
                }
                if g.tick % (TPS * 8) == 0 {
                    let wave = run.groups[1].clone();
                    attack_move(g, 1, &wave, line);
                }
                let left = alive(g, &run.groups[1]).len() as i64;
                let n = run.groups[1].len() as i64;
                run.progress(2, n - left, n);
                let lost = count_near(g, 0, line, 20_000) == 0 && count_near(g, 1, line, 15_000) > 0;
                if lost {
                    run.lose("The enemy overran your trench line.");
                    return;
                }
                if left == 0 && run.tick_off(2) {
                    run.say(Tone::Good, "Assault broken on your wire.");
                    run.phase_to(g, 2);
                }
            }
            _ => {
                if run.flag(1) {
                    // Reinforcements to break their line.
                    let at = toward(g.starts[0], line, 0.75);
                    let ids = squad(g, 0, &[("c_engineer", 3), ("c_ranger", 6), ("c_javelin", 2), ("c_bradley", 1), ("c_paladin", 2), ("c_humvee", 1)], at, theirs);
                    run.groups[2] = ids;
                    run.goal("Break the enemy trench line: kill or drive off every defender");
                    run.markers = vec![
                        Marker { x: line.0, z: line.1, r: 10_000, label: "Your line".into(), hostile: false },
                        Marker { x: theirs.0, z: theirs.1, r: 16_000, label: "Enemy trench".into(), hostile: true },
                    ];
                    run.focus = Some(at);
                    run.say(Tone::Good, "Engineers, more Raiders, a Bradley and two Paladins have reached your line.");
                    run.say(Tone::Tip, "Their wire belt slows infantry to a crawl and their trench cuts your direct fire. Send Engineers to sweep the wire (Sweep order), shell the trench with the Paladins while the Humvee marks it, then go in together.");
                }
                let defenders = count_near(g, 1, theirs, 25_000) as i64;
                let manned = their_trench(g, run).map_or(0, |i| g.trenches[i].manned.iter().filter(|m| m.is_some()).count());
                let total = run.groups[0].len() as i64;
                run.progress(3, total - defenders.min(total), total);
                if defenders == 0 && manned == 0 {
                    run.win("Both lines taught their lesson: yours held, theirs broke.");
                } else if fighters(g, 0).is_empty() {
                    run.lose("Your force was destroyed in front of their wire.");
                }
            }
        }
    }
}

/* ---------- 4. Eyes Forward: marking for artillery ---------- */

mod marking {
    use super::*;

    const SPOT: usize = 0;
    const BATTERY: usize = 1;

    pub fn setup(g: &mut Game, run: &mut Run) {
        g.players[0].credits = 0;
        let (home, foe) = (g.starts[0], g.starts[1]);
        let force = toward(home, foe, 0.12);
        let battery = ground(g, toward(home, foe, 0.5));
        let ad = ground(g, offset(toward(home, foe, 0.68), foe, 0, 24_000));
        let ids = squad(g, 0, &[("c_paladin", 3), ("c_humvee", 2), ("c_javelin", 4), ("c_bradley", 2)], force, battery);
        let scouts: Vec<EntityId> = ids.iter().copied().filter(|id| g.entities[id].catalog_id.as_deref() == Some("c_humvee")).collect();
        let guns: Vec<EntityId> = ids.iter().copied().filter(|id| g.entities[id].catalog_id.as_deref() == Some("c_paladin")).collect();
        let a = squad(g, 1, &[("r_msta", 3), ("r_motor", 3)], battery, home);
        let b = squad(g, 1, &[("r_pantsir", 2), ("r_krasukha", 1), ("r_t72", 2), ("r_kornet", 2)], ad, home);
        hold(g, 1, &a, 9_000);
        hold(g, 1, &b, 12_000);
        // The unarmed EW truck is not a target to hunt: its crew bolts once the guns are gone.
        let (b, ew): (Vec<EntityId>, Vec<EntityId>) = b.into_iter().partition(|id| g.entities[id].spec.damage > 0);
        run.groups = vec![a, b, scouts, guns, ew];
        run.spots = vec![battery, ad, force];
        run.goal("Find the gun battery with a Humvee scout");
        run.markers = vec![Marker { x: battery.0, z: battery.1, r: 22_000, label: "Battery (reported)".into(), hostile: true }];
        run.focus = Some(force);
        run.say(Tone::Tip, "Send one Humvee toward the reported battery. Keep the Paladins back: once the Humvee sees the guns, the Paladins can fire on them from 60 m, further than the enemy can see.");
    }

    fn battery_targets(g: &Game, run: &Run) -> Vec<EntityId> {
        alive(g, &run.groups[0]).into_iter().filter(|id| g.entities[id].catalog_id.as_deref() == Some("r_msta")).collect()
    }

    pub fn tick(g: &mut Game, run: &mut Run) {
        let team = g.players[0].team;
        if alive(g, &run.groups[3]).is_empty() {
            run.lose("All three Paladins were lost.");
            return;
        }
        match run.phase {
            0 => {
                let seen = run.groups[0].iter().any(|id| g.entities.get(id).is_some_and(|e| e.tac.painted_by(team, g.tick)));
                if seen && run.tick_off(SPOT) {
                    run.goal("Destroy the three guns with your Paladins");
                    run.say(Tone::Good, "Battery marked.");
                    run.say(Tone::Tip, "Marked targets take 20% more from datalinked guns, and the Paladins reach 60 m against them. Select the Paladins and right click a marked gun. Keep the Humvee watching.");
                }
                if run.done(SPOT) {
                    let n = battery_targets(g, run).len() as i64;
                    run.progress(BATTERY, 3 - n, 3);
                    if n == 0 && run.tick_off(BATTERY) {
                        run.phase_to(g, 1);
                    }
                }
            }
            1 => {
                if run.flag(0) {
                    // The scouts are found and killed.
                    for id in alive(g, &run.groups[2]) {
                        if let Some(e) = g.entities.get_mut(&id) {
                            e.hp = 0;
                        }
                    }
                    let ad = run.spots[1];
                    run.goal("Destroy the air-defense site without a scout");
                    run.markers = vec![Marker { x: ad.0, z: ad.1, r: 24_000, label: "Air defense (reported)".into(), hostile: true }];
                    run.say(Tone::Warn, "Lancet drones found your scouts. Both Humvees are lost.");
                    run.say(Tone::Tip, "Without a marker the Paladins reach only 50 m, hit softer, and fire only at what your own line can see. Something has to walk into their sight to spot for the guns.");
                }
                let n = alive(g, &run.groups[1]).len() as i64;
                let total = run.groups[1].len() as i64;
                run.progress(2, total - n, total);
                // A replacement scout after two minutes: feel the difference.
                if run.secs_in(g) >= 120 && run.flag(1) {
                    let at = run.spots[2];
                    if let Some(id) = spawn(g, 0, "c_humvee", at) {
                        run.groups[2] = vec![id];
                    }
                    run.focus = Some(at);
                    run.say(Tone::Good, "A replacement Humvee scout has arrived at the start line. Put it back in front of the guns.");
                }
                if n == 0 {
                    for id in alive(g, &run.groups[4]) {
                        if let Some(e) = g.entities.get_mut(&id) {
                            e.hp = 0;
                        }
                    }
                    run.win("Battery and air defense destroyed. You saw first and struck from range.");
                }
            }
            _ => {}
        }
    }
}

/* ---------- 5. Tidewater: the fleet ---------- */

mod fleet {
    use super::*;

    const YARD: usize = 0;
    const SHIPS: usize = 1;
    const FLOTILLA: usize = 2;
    const BASE: usize = 3;

    fn yard_id(f: Faction) -> String {
        format!("{}_navalyard", f.key())
    }

    pub fn setup(g: &mut Game, run: &mut Run) {
        g.players[0].credits = 7000;
        let (home, foe) = (g.starts[0], g.starts[1]);
        put_building(g, 0, "coalition_power", offset(home, foe, -14_000, 10_000));
        put_building(g, 0, "coalition_factory", offset(home, foe, 6_000, 16_000));
        // Their naval base on the shore nearest their headquarters, its
        // flotilla at the dock.
        let fy = yard_id(g.players[1].faction);
        let yard = put_building(g, 1, &fy, toward(foe, home, 0.15));
        let mut ships = Vec::new();
        if let Some(dock) = yard.and_then(|y| g.dock_of(y)) {
            let water = sea_near(g, dock);
            for (k, id) in ["r_raptor", "r_raptor", "r_buyan", "r_raptor"].iter().enumerate() {
                let p = water_at(g, water, k as i32);
                if let Some(s) = spawn(g, 1, id, p) {
                    ships.push(s);
                }
            }
        }
        run.groups = vec![ships, yard.into_iter().collect(), Vec::new()];
        let f = g.players[0].faction;
        run.goal(format!("Build a {} on the shore", bld_name(f, "navalyard")));
        run.goal("Launch three warships");
        run.goal("Sink the enemy flotilla");
        run.goal(format!("Destroy the enemy {}", bld_name(g.players[1].faction, "navalyard")));
        if let Some(y) = yard.and_then(|y| g.entities.get(&y)) {
            run.spots = vec![(y.x, y.z)];
        } else {
            run.spots = vec![foe];
        }
        run.focus = Some(home);
        run.say(Tone::Tip, "Select your Dozer and build a Naval Station: it has to stand on the shore, with its pier over open water.");
    }

    /// Open water near `p`.
    fn sea_near(g: &Game, p: (i32, i32)) -> (i32, i32) {
        let Some(t) = g.terrain.as_ref() else { return p };
        let (cx, cz) = t.world_cell(p.0, p.1);
        let body = t.water_body(cx, cz);
        t.nearest_water(cx, cz, body, 30, 3).map_or(p, |(a, b)| t.cell_center(a, b))
    }

    /// The k-th ship slot around `p` on the same water.
    fn water_at(g: &Game, p: (i32, i32), k: i32) -> (i32, i32) {
        let Some(t) = g.terrain.as_ref() else { return p };
        let (cx, cz) = t.world_cell(p.0, p.1);
        let body = t.water_body(cx, cz);
        let q = (p.0 + (k % 2 * 2 - 1) * 5000 * (k / 2 + 1), p.1 + (k % 3 - 1) * 4000);
        let (a, b) = t.world_cell(q.0, q.1);
        t.nearest_water(a, b, body, 30, 2).map_or(p, |(a, b)| t.cell_center(a, b))
    }

    fn naval(e: &crate::sim::Entity) -> bool {
        crate::sim::naval::is_naval(e)
    }

    pub fn tick(g: &mut Game, run: &mut Run) {
        let yard = yard_id(g.players[0].faction);
        let have_yard = g.entities.values().any(|e| e.owner == 0 && e.construction.is_none() && e.catalog_id.as_deref() == Some(yard.as_str()));
        if have_yard && run.tick_off(YARD) {
            run.say(Tone::Good, "Naval Station ready.");
            run.say(Tone::Tip, "Select the Naval Station and launch warships. Mark VI boats are quick; the Arleigh Burke and Zumwalt hit from far out.");
        }
        let ships = count_units(g, 0, |e| naval(e) && e.spec.damage > 0) as i64;
        if !run.done(SHIPS) {
            run.progress(SHIPS, ships, 3);
        }
        if ships >= 3 && run.tick_off(SHIPS) {
            let y = run.spots[0];
            run.markers = vec![Marker { x: y.0, z: y.1, r: 14_000, label: "Enemy naval base".into(), hostile: true }];
            run.say(Tone::Tip, "Fleet ready. Ships sail only on open water: right click the enemy naval base and they take the water route to its shore.");
        }
        // The flotilla comes for your yard once you have one (or after six minutes).
        if (run.done(YARD) || g.tick > 6 * 60 * TPS) && run.flag(0) {
            let target = g
                .entities
                .values()
                .find(|e| e.owner == 0 && e.catalog_id.as_deref() == Some(yard.as_str()))
                .map(|e| (e.x, e.z))
                .unwrap_or(g.starts[0]);
            let raid: Vec<EntityId> = alive(g, &run.groups[0]).into_iter().take(2).collect();
            if !raid.is_empty() {
                g.command(1, Command::AttackMove { ids: raid, x: target.0, z: target.1 }).ok();
                run.say(Tone::Warn, "Enemy fast attack craft are heading for your shore.");
            }
        }
        let left = alive(g, &run.groups[0]).len() as i64;
        let total = run.groups[0].len() as i64;
        run.progress(FLOTILLA, total - left, total);
        if left == 0 && run.tick_off(FLOTILLA) {
            run.say(Tone::Good, "Enemy flotilla sunk.");
        }
        let base_up = !alive(g, &run.groups[1]).is_empty();
        if !base_up && run.tick_off(BASE) {
            run.say(Tone::Good, "Enemy naval base destroyed.");
        }
        if run.done(FLOTILLA) && run.done(BASE) {
            run.win("The strait is open. The corps can cross.");
        }
    }
}

/* ---------- 6. Two Fronts: logistics strain ---------- */

mod strain {
    use super::*;

    const STRAIN: usize = 0;
    const FRONT: usize = 1;

    pub fn setup(g: &mut Game, run: &mut Run) {
        let home = g.starts[0];
        let centre = (0, 0);
        g.players[0].credits = 3500;
        put_building(g, 0, "coalition_power", offset(home, centre, -12_000, 12_000));
        put_building(g, 0, "coalition_barracks", offset(home, centre, 4_000, -16_000));
        put_building(g, 0, "coalition_factory", offset(home, centre, 4_000, 16_000));
        for side in [-14_000, 14_000] {
            put_building(g, 0, "coalition_turret", offset(home, centre, 26_000, side));
        }
        let at = toward(home, centre, 0.3);
        squad(
            g,
            0,
            &[("c_abrams", 4), ("c_bradley", 4), ("c_paladin", 1), ("c_himars", 1), ("c_ranger", 8), ("c_javelin", 4)],
            at,
            centre,
        );
        for p in 1..g.players.len() {
            g.players[p].credits = 4000;
            let s = g.starts[p];
            enemy_base(g, p, &["barracks", "factory"], 4, home);
            let list: &[(&str, usize)] = if g.players[p].faction == Faction::Korea {
                &[("k_rifle", 8), ("k_rpg", 3), ("k_chonma", 2), ("k_m2010", 1), ("k_koksan", 1)]
            } else {
                &[("r_motor", 8), ("r_kornet", 3), ("r_t72", 2), ("r_bmp3", 1), ("r_msta", 1)]
            };
            let guard = squad(g, p, list, toward(s, home, 0.2), home);
            hold(g, p, &guard, 25_000);
        }
        let hub = bld_name(g.players[0].faction, "depot");
        run.goal(format!("Bring logistics strain down to I or less (build a {hub}, or spend the army)"));
        run.goal("Knock out one front: destroy either enemy's base");
        run.goal("Then knock out the other front");
        run.markers = (1..g.players.len())
            .map(|p| Marker { x: g.starts[p].0, z: g.starts[p].1, r: 20_000, label: format!("{} front", faction_name(g.players[p].faction)), hostile: true })
            .collect();
        run.focus = Some(at);
        run.say(Tone::Warn, "Your army is past what the supply chain carries. Upkeep is draining your cash.");
        run.say(Tone::Tip, format!("The strain meter on the top bar shows upkeep per minute; from Strain II production slows too. Each {hub} carries ${},{:03} more army. Spending the army in a decisive attack works too.", crate::sim::STRAIN_DEPOT / 1000, crate::sim::STRAIN_DEPOT % 1000));
    }

    pub fn tick(g: &mut Game, run: &mut Run) {
        let band = g.players[0].strain.band;
        if band <= 1 && g.tick > 2 * TPS && run.tick_off(STRAIN) {
            run.say(Tone::Good, "Strain under control.");
        }
        // The front you are not attacking raids your base, every three minutes from 4:00.
        let t = g.tick / TPS;
        if t >= 240 && (t - 240) % 180 == 0 && g.tick % TPS == 0 {
            let army = fighters(g, 0);
            let (sx, sz, n) = army.iter().filter_map(|id| g.entities.get(id)).fold((0i64, 0i64, 0i64), |a, e| (a.0 + i64::from(e.x), a.1 + i64::from(e.z), a.2 + 1));
            let centroid = if n > 0 { ((sx / n) as i32, (sz / n) as i32) } else { g.starts[0] };
            let quiet = (1..g.players.len())
                .filter(|&p| !g.players[p].defeated)
                .max_by_key(|&p| dist2(g.starts[p], centroid));
            if let Some(p) = quiet {
                let home = g.starts[0];
                let from = toward(g.starts[p], home, 0.45);
                let list: &[(&str, usize)] = if g.players[p].faction == Faction::Korea {
                    &[("k_rifle", 5), ("k_rpg", 2), ("k_m2010", 1)]
                } else {
                    &[("r_motor", 5), ("r_kornet", 2), ("r_btr", 1)]
                };
                let ids = squad(g, p, list, from, home);
                attack_move(g, p, &ids, home);
                run.say(Tone::Warn, format!("{} forces are hitting your base from the quiet front.", faction_name(g.players[p].faction)));
            }
        }
        let beaten = (1..g.players.len()).filter(|&p| g.players[p].defeated).count();
        if beaten > 0 && run.tick_off(FRONT) {
            run.say(Tone::Good, "One front knocked out. Every unit you lost there is upkeep you no longer pay.");
        }
        if beaten + 1 >= g.players.len() {
            run.win("Both fronts knocked out, with the army the supply chain could carry.");
        }
    }
}

/* ---------- autopilot (tests and probes) ---------- */

impl Run {
    /// Play the player's side the way the mission asks to be played, for
    /// tests and `examples/campaignprobe`. `wrong` plays it the way the
    /// mission punishes (off the hill, never dig, no scout, ...).
    #[doc(hidden)]
    pub fn autopilot(&self, g: &mut Game, wrong: bool) {
        if g.tick % TPS != 0 {
            return;
        }
        let me = self.me;
        let army = fighters(g, me);
        let idle: Vec<EntityId> = army.iter().copied().filter(|id| matches!(g.entities[id].order, crate::sim::Order::Idle)).collect();
        match self.info().id {
            "first_light" => {
                g.ai_step(me, 2).ok();
            }
            "the_crest" => {
                let top = self.spots[0];
                let p = if wrong { offset(top, self.spots[1], 0, 45_000) } else { top };
                let far: Vec<EntityId> = army.iter().copied().filter(|id| !near(&g.entities[id], p, 8_000)).collect();
                if !far.is_empty() && g.tick % (TPS * 6) == 0 {
                    let p = ground(g, p);
                    g.command(me, Command::Move { ids: far, x: p.0, z: p.1 }).ok();
                }
            }
            "spade_and_wire" => {
                let (line, theirs) = (self.spots[0], self.spots[1]);
                if self.phase < 2 {
                    if wrong && g.tick % (TPS * 4) == 0 {
                        // Never stops: walks up and down in front of the line.
                        let k = if (g.tick / (TPS * 4)) % 2 == 0 { 9_000 } else { -9_000 };
                        let p = ground(g, (line.0 + k, line.1));
                        g.command(me, Command::Move { ids: army, x: p.0, z: p.1 }).ok();
                    } else if !wrong && g.tick < 3 * TPS {
                        let p = ground(g, line);
                        g.command(me, Command::Move { ids: army, x: p.0, z: p.1 }).ok();
                    }
                } else if !idle.is_empty() {
                    attack_move(g, me, &idle, theirs);
                }
            }
            "eyes_forward" => {
                let (battery, ad) = (self.spots[0], self.spots[1]);
                let target = if self.phase == 0 { battery } else { ad };
                let scouts = alive(g, &self.groups[2]);
                let guns = alive(g, &self.groups[3]);
                let rest: Vec<EntityId> = army.iter().copied().filter(|id| !scouts.contains(id) && !guns.contains(id)).collect();
                if !wrong {
                    if let Some(&s) = scouts.first() {
                        let grp = if self.phase == 0 { &self.groups[0] } else { &self.groups[1] };
                        let target = alive(g, grp).first().map_or(target, |id| (g.entities[id].x, g.entities[id].z));
                        let p = ground(g, offset(target, self.spots[2], 30_000, 0));
                        if !near(&g.entities[&s], p, 4_000) {
                            g.command(me, Command::Move { ids: vec![s], x: p.0, z: p.1 }).ok();
                        }
                    }
                }
                // Guns: shoot the nearest marked or seen target.
                let team = g.players[me].team;
                let foes: Vec<(EntityId, (i32, i32))> = g
                    .entities
                    .values()
                    .filter(|e| e.owner != me && g.players[e.owner].team != team && g.sees(team, e))
                    .map(|e| (e.id, (e.x, e.z)))
                    .collect();
                let gun_at = guns.first().map(|id| (g.entities[id].x, g.entities[id].z));
                if let (Some(at), false) = (gun_at, foes.is_empty()) {
                    let (t, _) = foes.iter().min_by_key(|(_, p)| dist2(*p, at)).copied().unwrap();
                    if guns.iter().any(|id| !matches!(g.entities[id].order, crate::sim::Order::Attack { .. })) {
                        g.command(me, Command::Attack { ids: guns.clone(), target: t }).ok();
                    }
                } else if self.phase == 1 || wrong {
                    // Nothing seen: walk the line forward to spot, guns behind.
                    if g.tick % (TPS * 5) == 0 {
                        attack_move(g, me, &rest, offset(target, self.spots[2], 22_000, 0));
                        let p = ground(g, offset(target, self.spots[2], 48_000, 0));
                        g.command(me, Command::Move { ids: guns, x: p.0, z: p.1 }).ok();
                    }
                }
            }
            "tidewater" => {
                let yard_id = format!("{}_navalyard", g.players[me].faction.key());
                if !g.entities.values().any(|e| e.owner == me && e.catalog_id.as_deref() == Some(yard_id.as_str())) {
                    // Skip the building: a yard and a fleet appear at once.
                    let home = g.starts[me];
                    let yard = format!("{}_navalyard", g.players[me].faction.key());
                    if let Some(y) = put_building(g, me, &yard, home) {
                        if let Some(dock) = g.dock_of(y) {
                            for k in 0..4 {
                                spawn(g, me, if k < 2 { "c_burke" } else { "c_mkvi" }, fleet_water(g, dock, k));
                            }
                        }
                    }
                }
                let ships: Vec<EntityId> = idle.iter().copied().filter(|id| crate::sim::naval::is_naval(&g.entities[id])).collect();
                attack_move(g, me, &ships, self.spots[0]);
            }
            _ => {
                if wrong {
                    // Split down the middle and attack both fronts.
                    let half = idle.len() / 2;
                    attack_move(g, me, &idle[..half], g.starts[1]);
                    attack_move(g, me, &idle[half..], g.starts[2]);
                } else {
                    // Everything at one front, then the other.
                    let p = if g.players[1].defeated { 2 } else { 1 };
                    attack_move(g, me, &idle, g.starts[p]);
                }
            }
        }
    }
}

fn fleet_water(g: &Game, p: (i32, i32), k: i32) -> (i32, i32) {
    let Some(t) = g.terrain.as_ref() else { return p };
    let (cx, cz) = t.world_cell(p.0, p.1);
    let body = t.water_body(cx, cz);
    let q = (p.0 + (k % 2 * 2 - 1) * 5000 * (k / 2 + 1), p.1 + (k % 3 - 1) * 4000);
    let (a, b) = t.world_cell(q.0, q.1);
    t.nearest_water(a, b, body, 30, 2).map_or(p, |(a, b)| t.cell_center(a, b))
}
