//! The campaign: six missions, one system each, every one of them a real
//! fight against a computer opponent that builds, captures and attacks on
//! its own while the mission script adds the pressure of the story.
//!
//! 1. First Light: an oil race against a live enemy base.
//! 2. The Crest: take a hill and hold it against waves, an artillery
//!    battery and the drone that spots for it.
//! 3. Spade and Wire: dig in before the assault, then break a dug line
//!    and the command post behind it before the offensive stalls.
//! 4. Eyes Forward: mark for the guns while the enemy hunts your guns.
//! 5. Tidewater: win the strait against a navy that rebuilds.
//! 6. Two Fronts: an army past what its supply chain carries, two live
//!    enemies, one attack at a time.
//!
//! Every mission has a deadline or a way to lose besides the knockout, and
//! three bonus objectives for players who want more than a pass.
//!
//! A mission is a normal [`Game`] plus a [`Run`] that the client calls after
//! every simulation step. The run spawns scripted forces, gives them orders
//! (the computer player of their seat leaves them alone, see
//! [`Game::bot_reserve`]), tracks the objectives and decides the outcome; it
//! never touches the simulation's rules, so everything taught here works
//! the same way in a skirmish. Missions are local only (no LAN).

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
    /// The bonus objectives, in the order the panel lists them.
    pub bonus: &'static [Bonus],
}

/// A bonus objective: not needed to win, there for players who want more.
#[derive(Clone, Copy, Debug)]
pub struct Bonus {
    pub text: &'static str,
    /// Kept unless something breaks it (done on a win if still open);
    /// otherwise it has to be done before the win.
    pub keep: bool,
}

const fn task(text: &'static str) -> Bonus {
    Bonus { text, keep: false }
}

const fn keep(text: &'static str) -> Bonus {
    Bonus { text, keep: true }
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
            "Spring 2030. The ceasefire along the Faultline has broken. Task Force Kestrel lands at Dust Devil with a Dozer, a headquarters and orders to hand the corps an oil field. The 9th Expeditionary Corps landed the same morning on the far side, and they want the same oil.",
            "Your Dozer builds; Raiders capture; vehicles cannot. The Russians already hold the centre derrick behind two gun emplacements, and their base will build, capture and attack on its own.",
            "Hold four of the five derricks at once, then keep four for three minutes in all. If the corps arrives at 20:00 and the oil is not yours, the landing is called off. Knocking their base out works too.",
        ],
        bonus: &[task("Take the centre derrick before 6:00"), keep("Never lose a derrick once you hold it"), keep("Win before 14:00")],
    },
    MissionInfo {
        id: "the_crest",
        title: "The Crest",
        system: "High ground",
        map: "serpent",
        you: Faction::Coalition,
        foes: &[Faction::Russia],
        brief: &[
            "Serpent Pass. A battalion of the 9th Corps is moving up the valley to cut the pass. You have a company, a Barracks, $1,500 and six minutes before help arrives.",
            "From the crest your troops see further, fire further and hit harder; anything climbing toward you is slowed and shoots up into cover. The enemy knows it too: Orlan drones will spot the hill for a Msta self-propelled gun waiting beyond your sight.",
            "Take the crest and hold it through four waves. If they own the top for twenty seconds, the pass is lost. Keep the gun blind, or go and kill it, or it will grind the company down.",
        ],
        bonus: &[keep("Shoot down every Orlan within 45 seconds"), task("Destroy the Msta gun"), keep("Never let them hold the crest")],
    },
    MissionInfo {
        id: "spade_and_wire",
        title: "Spade and Wire",
        system: "Trenches",
        map: "frostline",
        you: Faction::Coalition,
        foes: &[Faction::Russia],
        brief: &[
            "Frostline, winter. Both sides have run out of open ground. Infantry that stops and stays together digs in: a trench, then wattle, sandbags, wire and camouflage, each stage harder to kill.",
            "You have ninety seconds and $1,200 before two assault waves hit the marked ground. Dig there and hold.",
            "Then break their line: dug-in riflemen and Kornet teams behind wire, a command post behind them that keeps sending counter-attacks. Wire slows infantry, trenches blunt direct fire; Engineers sweep wire and artillery ignores trenches. The offensive stalls if the post still stands nine minutes after the order.",
            "Taking their trench is not the end. Their counter-offensive will come for it in three waves, and you hold it until relief arrives.",
        ],
        bonus: &[task("Have sandbags on your line when the assault hits"), keep("Lose no more than six infantry"), keep("Break their line within 5:00 of the order")],
    },
    MissionInfo {
        id: "eyes_forward",
        title: "Eyes Forward",
        system: "Marking for artillery",
        map: "crossroads",
        you: Faction::Coalition,
        foes: &[Faction::Russia],
        brief: &[
            "Crossroads. An enemy gun battery and an air-defense site, covered by two more guns and an armoured reserve, stand between the corps and the bridge. The bridge assault goes at 12:00.",
            "Your Humvees are scouts: everything they see is marked. Against a marked target your Paladins reach 60 m instead of 50 and hit 20% harder. Their Msta guns reach 48 m, and an Orlan drone looks for your guns on their behalf.",
            "The battery fires on anything it can see. When your guns give themselves away, an armoured hunter group comes for them. Lancets go for anything that spots. Keep the scouts alive, screen the guns, and finish both sites. Then their armoured column will try to reach the crossing before the assault does.",
        ],
        bonus: &[keep("Lose no Paladin"), task("Shoot down both Orlans"), keep("Finish before 8:00")],
    },
    MissionInfo {
        id: "tidewater",
        title: "Tidewater",
        system: "The fleet",
        map: "tidewater",
        you: Faction::Coalition,
        foes: &[Faction::Russia],
        brief: &[
            "Tidewater Strait. The corps cannot cross while an enemy navy holds the water. Ships sail only on open water, and only ships, aircraft and long guns can reach them.",
            "The Russian base across the strait runs a naval yard that replaces every boat you sink, and its patrol boats will raid your shore while you build. A Buyan-M corvette guards the yard: its Kalibr missiles reach 72 m. Their army will try landings too.",
            "Build a Naval Station, launch a fleet, destroy every enemy naval yard and leave no enemy warship afloat. The crossing is scheduled for 22:00.",
        ],
        bonus: &[keep("Lose no more than two warships"), task("Sink the starting flotilla before 8:00"), keep("Finish before 15:00")],
    },
    MissionInfo {
        id: "two_fronts",
        title: "Two Fronts",
        system: "Logistics strain",
        map: "tripoint",
        you: Faction::Coalition,
        foes: &[Faction::Russia, Faction::Korea],
        brief: &[
            "Tripoint. The corps has arrived and the war has two fronts: a Russian base on one flank, a North Korean base on the other, both building and both coming for you.",
            "You have more army than your supply chain carries. Past the limit, upkeep drains your cash every minute, and from Strain II your factories slow down too; Logistics Hubs carry more, and losses carry less.",
            "You cannot be strong everywhere. Bring the strain down, pick one front and knock it out, then the other. The front you are not attacking will hit your base.",
        ],
        bonus: &[task("Knock out the first front before 12:00"), keep("Stay at Strain II or less after 3:00"), keep("Keep your headquarters above half strength")],
    },
];

/// Whether an objective is still open, done or failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoalState {
    Open,
    Done,
    Failed,
}

/// One line of the objectives panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Goal {
    pub text: String,
    pub state: GoalState,
    /// (have, need), shown after the text.
    pub progress: Option<(i64, i64)>,
    /// The progress counts seconds: shown as time left.
    pub clock: bool,
    /// A bonus objective: not needed to win.
    pub bonus: bool,
    /// A bonus that is kept unless something breaks it (done on a win if
    /// still open); other bonuses must be done before the win.
    pub keep: bool,
}

/// A place on the map the panel points at: drawn as a ring with a label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Marker {
    pub x: i32,
    pub z: i32,
    pub r: i32,
    pub label: String,
    pub hostile: bool,
}

/// How a message reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Info,
    Good,
    Warn,
    /// A teaching hint: shown longer, with its own look.
    Tip,
}

/// How a mission ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub win: bool,
    pub why: String,
    /// Bonus objectives done, of how many.
    pub bonus: (usize, usize),
}

/// A mission in progress.
#[derive(Clone, Debug)]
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
    /// The mission is lost when this tick passes, for this reason.
    deadline: Option<(u64, &'static str)>,
    phase: u8,
    since: u64,
    spots: Vec<(i32, i32)>,
    groups: Vec<Vec<EntityId>>,
    flags: u32,
    /// Numbers a mission keeps between beats.
    memo: Vec<i64>,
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
        deadline: None,
        phase: 0,
        since: 0,
        spots: Vec::new(),
        groups: Vec::new(),
        flags: 0,
        memo: Vec::new(),
    };
    match info.id {
        "first_light" => first_light::setup(&mut g, &mut run),
        "the_crest" => crest::setup(&mut g, &mut run),
        "spade_and_wire" => trenches::setup(&mut g, &mut run),
        "eyes_forward" => marking::setup(&mut g, &mut run),
        "tidewater" => fleet::setup(&mut g, &mut run),
        _ => strain::setup(&mut g, &mut run),
    }
    for b in info.bonus {
        run.goals.push(Goal { text: b.text.to_owned(), state: GoalState::Open, progress: None, clock: false, bonus: true, keep: b.keep });
    }
    g.drain_events();
    Ok((g, run))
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
        if let Some((at, why)) = self.deadline {
            if g.tick >= at {
                self.lose(why);
                return;
            }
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

    /// Bonus objectives done so far, of how many.
    pub fn bonus_count(&self) -> (usize, usize) {
        let b = self.goals.iter().filter(|g| g.bonus);
        (b.clone().filter(|g| g.state == GoalState::Done).count(), b.count())
    }

    fn say(&mut self, tone: Tone, text: impl Into<String>) {
        self.notes.push((tone, text.into()));
    }
    /// Add a main objective, before the bonus objectives.
    fn goal(&mut self, text: impl Into<String>) -> usize {
        let at = self.goals.iter().position(|g| g.bonus).unwrap_or(self.goals.len());
        self.goals.insert(at, Goal { text: text.into(), state: GoalState::Open, progress: None, clock: false, bonus: false, keep: false });
        at
    }
    /// The index of bonus objective `k`.
    fn bonus_at(&self, k: usize) -> usize {
        self.goals.iter().position(|g| g.bonus).unwrap_or(self.goals.len()) + k
    }
    fn done(&self, i: usize) -> bool {
        self.goals.get(i).is_some_and(|g| g.state == GoalState::Done)
    }
    fn open(&self, i: usize) -> bool {
        self.goals.get(i).is_some_and(|g| g.state == GoalState::Open)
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
    /// Bonus `k` done, with a message the first time.
    fn bonus_done(&mut self, k: usize) {
        let i = self.bonus_at(k);
        if self.tick_off(i) {
            let text = self.goals[i].text.clone();
            self.say(Tone::Good, format!("Bonus: {text}."));
        }
    }
    /// Bonus `k` failed (once), with a message.
    fn bonus_fail(&mut self, k: usize) {
        let i = self.bonus_at(k);
        if let Some(g) = self.goals.get_mut(i) {
            if g.state == GoalState::Open {
                g.state = GoalState::Failed;
                let text = g.text.clone();
                self.say(Tone::Info, format!("Bonus missed: {text}."));
            }
        }
    }
    fn progress(&mut self, i: usize, have: i64, need: i64) {
        if let Some(g) = self.goals.get_mut(i) {
            g.progress = Some((have.clamp(0, need), need));
        }
    }
    fn win(&mut self, why: &str) {
        if self.outcome.is_none() {
            for g in &mut self.goals {
                if g.state == GoalState::Open {
                    g.state = if !g.bonus || g.keep { GoalState::Done } else { GoalState::Failed };
                }
            }
            self.outcome = Some(Outcome { win: true, why: why.to_owned(), bonus: self.bonus_count() });
        }
    }
    fn lose(&mut self, why: &str) {
        if self.outcome.is_none() {
            for g in &mut self.goals {
                if g.state == GoalState::Open {
                    g.state = GoalState::Failed;
                }
            }
            self.outcome = Some(Outcome { win: false, why: why.to_owned(), bonus: self.bonus_count() });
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
    /// A deadline: shown as the clock, lost when it runs out.
    fn set_deadline(&mut self, label: &str, at: u64, why: &'static str) {
        self.deadline = Some((at, why));
        self.clock = Some((label.to_owned(), at));
    }
    /// Seat `seat` is played by the computer at `level`, with `credits`.
    fn enemy_bot(&mut self, g: &mut Game, seat: usize, level: u8, credits: i32) {
        g.players[seat].credits = credits;
        g.bot_reserve(seat, level, &[]);
        self.bots.push((seat, level));
    }
    /// A scripted enemy squad: its seat's computer player leaves it alone.
    fn foe_squad(&self, g: &mut Game, seat: usize, list: &[(&str, usize)], at: (i32, i32), face: (i32, i32)) -> Vec<EntityId> {
        let ids = squad(g, seat, list, at, face);
        self.script_owns(g, seat, &ids);
        ids
    }
    fn script_owns(&self, g: &mut Game, seat: usize, ids: &[EntityId]) {
        if let Some(&(_, level)) = self.bots.iter().find(|(s, _)| *s == seat) {
            g.bot_reserve(seat, level, ids);
        }
    }
    fn memo_at(&mut self, i: usize) -> &mut i64 {
        if self.memo.len() <= i {
            self.memo.resize(i + 1, 0);
        }
        &mut self.memo[i]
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


fn is_idle(g: &Game, id: EntityId) -> bool {
    g.entities.get(&id).is_some_and(|e| matches!(e.order, crate::sim::Order::Idle))
}

/// Send the members of a group that have stopped back at `p`.
fn push_on(g: &mut Game, owner: usize, ids: &[EntityId], p: (i32, i32)) {
    let idle: Vec<EntityId> = alive(g, ids).into_iter().filter(|&id| is_idle(g, id)).collect();
    attack_move(g, owner, &idle, p);
}

/// The ids of the derricks `owner` holds.
fn derricks_of(g: &Game, owner: usize) -> Vec<u32> {
    g.objectives.iter().filter(|o| o.kind == ObjectiveKind::Derrick && o.owner == Some(owner)).map(|o| o.id).collect()
}

fn has_tag(e: &crate::sim::Entity, tag: &str) -> bool {
    let c = catalog();
    e.catalog_id.as_deref().and_then(|id| c.unit(id)).is_some_and(|d| d["tags"].as_array().is_some_and(|t| t.iter().any(|v| v == tag)))
}

/// Guns of a scripted battery fire on the nearest enemy within `reach`
/// that one of `spotters` (or the guns themselves) can see: they need eyes,
/// like the player's guns. Guns already on a live target keep it.
fn battery_fire(g: &mut Game, owner: usize, guns: &[EntityId], spotters: &[EntityId], reach: i32) {
    let eyes: Vec<((i32, i32), i32)> = alive(g, spotters)
        .iter()
        .chain(alive(g, guns).iter())
        .map(|id| {
            let e = &g.entities[id];
            let sight = e.catalog_id.as_deref().and_then(|id| catalog().unit(id)).and_then(|d| d["sight"].as_f64()).unwrap_or(28.0);
            ((e.x, e.z), (sight * 1000.0) as i32)
        })
        .collect();
    let team = g.players[owner].team;
    for id in alive(g, guns) {
        let (x, z, busy) = {
            let e = &g.entities[&id];
            let busy = matches!(e.order, crate::sim::Order::Attack { target } if g.entities.get(&target).is_some_and(|t| near(t, (e.x, e.z), reach) && g.sees(team, t)));
            (e.x, e.z, busy)
        };
        if busy {
            continue;
        }
        let pick = g
            .entities
            .values()
            .filter(|t| g.players[t.owner].team != team && t.kind == EntityKind::Unit && t.inside.is_none() && !has_tag(t, "air") && near(t, (x, z), reach) && g.sees(team, t) && eyes.iter().any(|(p, r)| near(t, *p, *r)))
            .min_by_key(|t| dist2((t.x, t.z), (x, z)))
            .map(|t| t.id);
        if let Some(target) = pick {
            g.command(owner, Command::Attack { ids: vec![id], target }).ok();
        }
    }
}

/// Units of `owner` matching `pred` that were in `seen` last time and are
/// gone now; `seen` is refreshed to the current set.
fn count_lost(g: &Game, owner: usize, seen: &mut Vec<EntityId>, pred: impl Fn(&crate::sim::Entity) -> bool) -> i64 {
    let lost = seen.iter().filter(|id| !g.entities.contains_key(id)).count() as i64;
    *seen = g.entities.values().filter(|e| e.owner == owner && e.kind == EntityKind::Unit && pred(e)).map(|e| e.id).collect();
    lost
}

/* ---------- 1. First Light: build and capture ---------- */

mod first_light {
    use super::*;

    const FOUR: usize = 0;
    const KEEP: usize = 1;
    const KEEP_SECS: i64 = 180;
    /// memo: beats held with four or more, derricks held last beat (bits),
    /// next counter-raid tick, raids sent.
    const HELD_BEATS: usize = 0;
    const MASK: usize = 1;
    const NEXT_RAID: usize = 2;
    const RAIDS: usize = 3;
    /// A raid's target once it has taken it.
    const DONE: (i32, i32) = (i32::MIN, i32::MIN);

    pub fn setup(g: &mut Game, run: &mut Run) {
        g.players[0].credits = 4000;
        // The first mission's opponent plays easy; the forward post and
        // the raids are what make it a fight.
        run.enemy_bot(g, 1, 0, 1500);
        let (home, foe) = (g.starts[0], g.starts[1]);
        // The centre derrick, already theirs, behind a forward post.
        let centre = g
            .objectives
            .iter()
            .filter(|o| o.kind == ObjectiveKind::Derrick)
            .min_by_key(|o| dist2((o.x, o.z), toward(home, foe, 0.5)))
            .map(|o| (o.id, (o.x, o.z)));
        let (cid, cpos) = centre.unwrap_or((0, toward(home, foe, 0.5)));
        if let Some(o) = g.objectives.iter_mut().find(|o| o.id == cid) {
            o.owner = Some(1);
        }
        let turret = format!("{}_turret", g.players[1].faction.key());
        for side in [-8_000, 8_000] {
            if let Some(t) = put_building(g, 1, &turret, offset(cpos, home, 9_000, side)) {
                run.script_owns(g, 1, &[t]);
            }
        }
        let post = run.foe_squad(g, 1, &[("r_motor", 4), ("r_kornet", 1), ("r_btr", 1)], offset(cpos, foe, 5_000, 0), home);
        hold(g, 1, &post, 14_000);
        run.groups = vec![post];
        run.spots = vec![cpos];
        // memo[4]: the centre derrick.
        run.memo = vec![0, 0, 0, 0, i64::from(cid)];
        run.goal("Hold four of the five oil derricks at once");
        run.set_deadline("Corps lands", 20 * 60 * TPS, "The corps arrived at 20:00 to find the oil in Russian hands. The landing was called off.");
        run.focus = Some(home);
        run.say(Tone::Tip, "Select your Dozer, build a Barracks, then train Raiders: only infantry capture. Derricks pay for everything, and the Russian base is already building.");
        mark_oil(g, run);
    }

    fn centre_id(run: &Run) -> u32 {
        run.memo[4] as u32
    }

    fn mark_oil(g: &Game, run: &mut Run) {
        let cid = centre_id(run);
        run.markers = g
            .objectives
            .iter()
            .filter(|o| o.kind == ObjectiveKind::Derrick && o.owner != Some(0))
            .map(|o| Marker {
                x: o.x,
                z: o.z,
                r: o.radius + 1500,
                label: if o.id == cid && o.owner == Some(1) { "Forward post".into() } else if o.owner.is_some() { "Enemy oil".into() } else { "Oil".into() },
                hostile: o.owner.is_some(),
            })
            .collect();
    }

    pub fn tick(g: &mut Game, run: &mut Run) {
        let secs = g.tick / TPS;
        let mine = derricks_of(g, 0);
        let held = mine.len() as i64;
        let mask: i64 = mine.iter().fold(0, |m, id| m | (1 << id));
        // A derrick we held last beat and do not now: lost.
        let gone = *run.memo_at(MASK) & !mask;
        if gone != 0 {
            run.bonus_fail(1);
            run.say(Tone::Warn, "A derrick has been lost.");
        }
        *run.memo_at(MASK) = mask;
        if g.tick % (TPS * 2) == 0 {
            mark_oil(g, run);
        }
        // Bonus: the centre, early.
        if mine.contains(&centre_id(run)) && secs < 360 {
            run.bonus_done(0);
        } else if secs >= 360 {
            run.bonus_fail(0);
        }
        if secs >= 14 * 60 {
            run.bonus_fail(2);
        }
        if run.open(FOUR) {
            run.progress(FOUR, held, 4);
            if held >= 4 && run.tick_off(FOUR) {
                let i = run.goal(format!("Keep four derricks for {} in all", mmss(KEEP_SECS as u64)));
                debug_assert_eq!(i, KEEP);
                run.goals[KEEP].clock = true;
                run.say(Tone::Good, "Four derricks held. Now keep them until the corps lands.");
                run.say(Tone::Tip, "The clock runs only while you hold four. The Russians will throw everything at your outermost derrick: guard it, and keep an eye on the others.");
            }
        }
        if run.done(FOUR) {
            if held >= 4 {
                *run.memo_at(HELD_BEATS) += 1;
                run.flags &= !(1 << 9);
            } else if run.flag(9) {
                run.say(Tone::Warn, "Below four derricks: the clock has stopped.");
            }
            let s = run.memo[HELD_BEATS] / 2;
            run.progress(KEEP, s, KEEP_SECS);
            if s >= KEEP_SECS {
                run.win("Four derricks held until the corps landed.");
                return;
            }
        }
        // Three counter-raids at our most exposed derrick once we hold
        // three, 180 s apart, each heavier than the last.
        if held >= 3 && run.memo[RAIDS] < 3 && *run.memo_at(NEXT_RAID) <= g.tick as i64 {
            *run.memo_at(NEXT_RAID) = (g.tick + 180 * TPS) as i64;
            let foe = g.starts[1];
            let target = g
                .objectives
                .iter()
                .filter(|o| o.kind == ObjectiveKind::Derrick && o.owner == Some(0))
                .min_by_key(|o| dist2((o.x, o.z), foe))
                .map(|o| (o.x, o.z));
            if let Some(target) = target {
                let k = run.memo[RAIDS];
                run.memo[RAIDS] += 1;
                let mut list: Vec<(&str, usize)> = vec![("r_motor", 4 + (k as usize).min(1)), ("r_btr", 1)];
                if k >= 1 {
                    list.push(("r_kornet", 1));
                }
                if k >= 2 {
                    list.push(("r_t72", 1));
                }
                let from = offset(target, foe, 50_000, 0);
                let ids = run.foe_squad(g, 1, &list, from, target);
                attack_move(g, 1, &ids, target);
                run.groups.push(ids);
                run.spots.push(target);
                run.markers.push(Marker { x: target.0, z: target.1, r: 9_000, label: "Raid".into(), hostile: true });
                run.say(Tone::Warn, format!("{} raiders are moving on your oil.", faction_name(g.players[1].faction)));
            }
        }
        // Raiders that reach their derrick take it; the rest keep pushing.
        if g.tick % (TPS * 4) == 0 {
            for k in 1..run.groups.len() {
                let target = run.spots[k];
                let ids = alive(g, &run.groups[k]);
                let obj = g.objectives.iter().find(|o| (o.x, o.z) == target).map(|o| (o.id, o.owner));
                let idle: Vec<EntityId> = ids.iter().copied().filter(|&id| is_idle(g, id)).collect();
                match obj {
                    Some((id, owner)) if owner != Some(1) => {
                        let close: Vec<EntityId> = idle.iter().copied().filter(|i| near(&g.entities[i], target, 12_000)).collect();
                        if !close.is_empty() {
                            g.command(1, Command::Capture { ids: close, objective: id }).ok();
                        }
                        attack_move(g, 1, &idle.into_iter().filter(|i| !near(&g.entities[i], target, 12_000)).collect::<Vec<_>>(), target);
                    }
                    _ => {
                        // Taken: they dig in on it and hold it.
                        if run.spots[k] != DONE {
                            hold(g, 1, &ids, 12_000);
                            run.spots[k] = DONE;
                        }
                    }
                }
            }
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
    const HOLD_SECS: u64 = 360;
    /// groups: battery guns, battery guard, spotter drone, then waves.
    const GUNS: usize = 0;
    const GUARD: usize = 1;
    const DRONE: usize = 2;

    pub fn setup(g: &mut Game, run: &mut Run) {
        g.players[0].credits = 1500;
        let top = crest(g, m(-30.0, 34.0), 16_000);
        let (home, foe) = (g.starts[0], g.starts[1]);
        put_building(g, 0, "coalition_barracks", offset(home, top, 6_000, 14_000));
        let at = toward(home, top, 0.4);
        squad(g, 0, &[("c_ranger", 6), ("c_javelin", 4), ("c_bradley", 2), ("c_abrams", 1), ("c_avenger", 1), ("c_medic", 1), ("c_humvee", 1)], at, top);
        // The battery: just inside its own reach of the crest, just outside
        // what the crest can see.
        let bat = ground(g, offset(top, foe, 62_000, 10_000));
        let guns = run.foe_squad(g, 1, &[("r_msta", 1)], bat, top);
        let guard = run.foe_squad(g, 1, &[("r_motor", 3), ("r_tigr", 1)], offset(bat, top, 7_000, 0), top);
        hold(g, 1, &guns, 4_000);
        hold(g, 1, &guard, 12_000);
        run.groups = vec![guns, guard, Vec::new()];
        // Where the guns move up to once their drone is over the crest.
        let firing = ground(g, offset(top, foe, 45_000, 10_000));
        run.spots = vec![top, foe, firing, bat];
        run.memo = vec![0, 0, 0];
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

    fn start_hold(g: &Game, run: &mut Run) {
        run.goal(format!("Hold the crest for {}", mmss(HOLD_SECS)));
        run.goals[HOLD].clock = true;
        run.clock = Some(("Reinforcements".into(), g.tick + HOLD_SECS * TPS));
        run.phase_to(g, 1);
    }

    pub fn tick(g: &mut Game, run: &mut Run) {
        let top = run.spots[0];
        let mine = count_near(g, 0, top, ZONE);
        if run.phase == 0 {
            run.progress(TAKE, mine as i64, 4);
            if mine >= 4 {
                run.tick_off(TAKE);
                start_hold(g, run);
                run.say(Tone::Good, "Crest taken.");
                run.say(Tone::Tip, "Up here your units see further, reach 12% further and hit 15% harder. Anything climbing toward you is slowed. Hold together on the top; a reverse slope hides you from guns on the far side.");
            } else if fighters(g, 0).is_empty() {
                run.lose("The company was destroyed before it reached the crest.");
            } else if run.secs_in(g) >= 45 {
                // The enemy does not wait for you to make up your mind.
                start_hold(g, run);
                run.say(Tone::Warn, "The enemy battalion is in the valley. Get onto the crest!");
            }
            return;
        }
        let t = run.secs_in(g);
        // Four waves from the valley floor, each heavier than the last.
        let waves: [(u64, &[(&str, usize)], i32); 4] = [
            (15, &[("r_motor", 7), ("r_btr", 2)], -20_000),
            (95, &[("r_motor", 6), ("r_kornet", 3), ("r_bmp3", 2)], 20_000),
            (180, &[("r_shturm", 9), ("r_kornet", 2), ("r_t72", 2), ("r_bmp3", 1)], 0),
            (270, &[("r_shturm", 8), ("r_motor", 4), ("r_kornet", 2), ("r_t90m", 2)], -12_000),
        ];
        for (k, (at, list, side)) in waves.iter().enumerate() {
            if t >= *at && run.flag(k as u32) {
                let from = approach(run, *side);
                let ids = run.foe_squad(g, 1, list, from, top);
                attack_move(g, 1, &ids, top);
                run.groups.push(ids);
                run.say(Tone::Warn, match k {
                    0 => "Enemy infantry and BTRs coming up the valley.",
                    1 => "Second wave, with anti-tank teams.",
                    2 => "Third wave: tanks and assault infantry.",
                    _ => "Main assault: T-90Ms with assault infantry. Hold the top.",
                });
            }
        }
        // The spotter cycle: an Orlan goes up at 0:40, and again a minute
        // after each one is shot down. While one is up the battery moves up
        // to its firing position; blinded, it pulls back out of reach.
        // memo: 1 = tick the next drone launches, 2 = tick the current one went up.
        let drone_up = !alive(g, &run.groups[DRONE]).is_empty();
        if t >= 40 && !drone_up && g.tick as i64 >= run.memo[1] {
            let from = offset(top, run.spots[1], 70_000, -8_000);
            if let Some(d) = spawn(g, 1, "r_orlan", from) {
                run.script_owns(g, 1, &[d]);
                g.command(1, Command::Move { ids: vec![d], x: top.0, z: top.1 }).ok();
                run.groups[DRONE] = vec![d];
                run.memo[2] = g.tick as i64;
                run.flags |= 1 << 6;
            }
            let bat = run.spots[2];
            let guns = alive(g, &run.groups[GUNS]);
            g.command(1, Command::Move { ids: guns, x: bat.0, z: bat.1 }).ok();
            let guard = alive(g, &run.groups[GUARD]);
            let gp = offset(bat, top, 7_000, 0);
            g.command(1, Command::Move { ids: guard, x: gp.0, z: gp.1 }).ok();
            if run.flag(5) {
                run.markers.push(Marker { x: bat.0, z: bat.1, r: 14_000, label: "Battery (reported)".into(), hostile: true });
                run.say(Tone::Warn, "An Orlan drone is over the crest. It spots for a Msta gun moving up to a firing position to the east.");
                run.say(Tone::Tip, "The Avenger shoots down drones. Blind the gun and it pulls back out of reach until the next drone is up; kill it at the marked position and it is gone for good.");
            } else {
                run.say(Tone::Warn, "Another Orlan is up. The Msta is moving back into range.");
            }
        } else if drone_up && g.tick as i64 - run.memo[2] > (45 * TPS) as i64 {
            run.bonus_fail(0);
        }
        if drone_up {
            run.flags |= 1 << 6;
            // Circle the crest; the gun digs in 30 s after it set off.
            if g.tick % (TPS * 6) == 0 {
                let d = alive(g, &run.groups[DRONE]);
                let k = (g.tick / (TPS * 6)) % 4;
                let p = (top.0 + [9_000, 0, -9_000, 0][k as usize], top.1 + [0, 9_000, 0, -9_000][k as usize]);
                g.command(1, Command::Move { ids: d, x: p.0, z: p.1 }).ok();
            }
            if g.tick as i64 - run.memo[2] == (30 * TPS) as i64 {
                let (guns, guard) = (run.groups[GUNS].clone(), run.groups[GUARD].clone());
                hold(g, 1, &guns, 4_000);
                hold(g, 1, &guard, 12_000);
            }
        } else if run.flags & (1 << 6) != 0 {
            // The drone was just shot down: the gun is blind and pulls back.
            run.flags &= !(1 << 6);
            run.memo[1] = (g.tick + 60 * TPS) as i64;
            let back = run.spots[3];
            let guns = alive(g, &run.groups[GUNS]);
            let guard = alive(g, &run.groups[GUARD]);
            if !guns.is_empty() {
                g.command(1, Command::Move { ids: guns, x: back.0, z: back.1 }).ok();
                let gp = offset(back, top, 7_000, 0);
                g.command(1, Command::Move { ids: guard, x: gp.0, z: gp.1 }).ok();
                run.say(Tone::Good, "Orlan down. Blind, the Msta is pulling back. The next drone is a minute out.");
            }
        }
        let guns = run.groups[GUNS].clone();
        let eyes: Vec<EntityId> = run.groups[DRONE].iter().chain(run.groups[GUARD].iter()).copied().collect();
        battery_fire(g, 1, &guns, &eyes, 48_000);
        if alive(g, &guns).is_empty() {
            if run.flag(7) {
                run.markers.retain(|mk| !mk.label.starts_with("Battery"));
            }
            run.bonus_done(1);
        }
        // Stragglers that stopped keep pushing up.
        if g.tick % (TPS * 8) == 0 {
            let all: Vec<EntityId> = run.groups.iter().skip(3).flatten().copied().collect();
            push_on(g, 1, &all, top);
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
                *run.memo_at(0) = g.tick as i64;
                run.bonus_fail(2);
                run.say(Tone::Warn, "The enemy is on the crest. Retake it within 20 seconds!");
            }
            if g.tick as i64 - run.memo[0] > (20 * TPS) as i64 {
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
    const ASSAULT: usize = 1;
    const CLEAR: usize = 2;
    const POST: usize = 3;
    const HOLD: usize = 4;
    const HOLD_SECS: u64 = 180;
    /// groups: their line, assault waves (two), reinforcements, command
    /// post, counter-attacks, our infantry (for losses).
    const LINE: usize = 0;
    const WAVE_A: usize = 1;
    const WAVE_B: usize = 2;
    const REINF: usize = 3;
    const CP: usize = 4;
    const COUNTER: usize = 5;
    const INF: usize = 6;
    /// memo: infantry lost.
    const LOST: usize = 0;
    const DIG_SECS: u64 = 90;
    const BREAK_SECS: u64 = 9 * 60;

    pub fn setup(g: &mut Game, run: &mut Run) {
        g.players[0].credits = 1200;
        let (home, foe) = (g.starts[0], g.starts[1]);
        put_building(g, 0, "coalition_barracks", offset(home, foe, 8_000, 14_000));
        let line = ground(g, toward(home, foe, 0.27));
        let theirs = ground(g, toward(home, foe, 0.72));
        // Strung out on the march, so they do not dig in where they stand.
        let at = toward(home, line, 0.35);
        squad_spaced(g, 0, &[("c_ranger", 8), ("c_javelin", 2), ("c_medic", 1)], at, line, 11_000);
        reveal(g, 0, line, 18_000, 40);
        // Their line: these dig in while you dig yours.
        let enemy = run.foe_squad(g, 1, &[("r_motor", 10), ("r_kornet", 4), ("r_sniper", 1)], theirs, home);
        let post_bld = format!("{}_barracks", g.players[1].faction.key());
        let post: Vec<EntityId> = put_building(g, 1, &post_bld, offset(theirs, foe, 22_000, 0)).into_iter().collect();
        run.script_owns(g, 1, &post);
        run.groups = vec![enemy, Vec::new(), Vec::new(), Vec::new(), post, Vec::new(), Vec::new()];
        run.spots = vec![line, theirs];
        run.memo = vec![0];
        run.goal("Dig in on the marked line before the assault");
        run.markers = vec![Marker { x: line.0, z: line.1, r: 10_000, label: "Dig here".into(), hostile: false }];
        run.clock = Some(("Assault".into(), DIG_SECS * TPS));
        run.focus = Some(toward(at, line, 0.5));
        run.say(Tone::Tip, "Move your Raiders onto the marked ground and leave them there. Six or more infantry standing still together start digging after a few seconds. Your Barracks can send more before the assault.");
    }

    fn my_trench(g: &Game, run: &Run) -> Option<usize> {
        g.trenches.iter().position(|t| t.owner == 0 && dist2(t.centre(), run.spots[0]) < 30_000i64.pow(2))
    }

    fn their_trench(g: &Game, run: &Run) -> Option<usize> {
        g.trenches.iter().position(|t| t.owner == 1 && dist2(t.centre(), run.spots[1]) < 30_000i64.pow(2))
    }

    fn infantry(e: &crate::sim::Entity) -> bool {
        has_tag(e, "inf")
    }

    pub fn tick(g: &mut Game, run: &mut Run) {
        let line = run.spots[0];
        let theirs = run.spots[1];
        // Infantry losses, for the bonus.
        let mut seen = std::mem::take(&mut run.groups[INF]);
        let lost = count_lost(g, 0, &mut seen, infantry);
        run.groups[INF] = seen;
        if lost > 0 {
            run.memo[LOST] += lost;
            if run.memo[LOST] > 6 {
                run.bonus_fail(1);
            }
        }
        match run.phase {
            0 => {
                if let Some(i) = my_trench(g, run) {
                    if g.trenches[i].stage() >= DigStage::Trench && run.tick_off(DIG) {
                        run.say(Tone::Good, "Trench dug.");
                        run.say(Tone::Tip, "The longer they stay, the better the line: wattle, then sandbags, then wire, then camouflage nets. Moving off the line starts over.");
                    }
                }
                if g.tick >= DIG_SECS * TPS {
                    run.phase_to(g, 1);
                }
                if count_units(g, 0, infantry) < 6 && !run.done(DIG) {
                    run.lose("Too few infantry left to dig a line.");
                }
            }
            1 => {
                if run.flag(0) {
                    let sandbags = my_trench(g, run).is_some_and(|i| g.trenches[i].stage() >= DigStage::Sandbags);
                    if sandbags {
                        run.bonus_done(0);
                    } else {
                        run.bonus_fail(0);
                    }
                    if !run.done(DIG) {
                        if let Some(gl) = run.goals.get_mut(DIG) {
                            gl.state = GoalState::Failed;
                        }
                    }
                    let from = offset(line, g.starts[1], 60_000, 0);
                    let ids = run.foe_squad(g, 1, &[("r_shturm", 9), ("r_btr", 2)], from, line);
                    attack_move(g, 1, &ids, line);
                    run.groups[WAVE_A] = ids;
                    let i = run.goal("Hold your line against two assault waves");
                    debug_assert_eq!(i, ASSAULT);
                    run.clock = None;
                    run.say(Tone::Warn, "Assault infantry coming at your line. Stay in the trench: it takes the edge off their fire.");
                }
                if run.secs_in(g) >= 50 && run.flag(1) {
                    let from = offset(line, g.starts[1], 60_000, 18_000);
                    let ids = run.foe_squad(g, 1, &[("r_motor", 5), ("r_kornet", 1), ("r_btr", 1)], from, line);
                    attack_move(g, 1, &ids, line);
                    run.groups[WAVE_B] = ids;
                    run.say(Tone::Warn, "Second wave, with armour, from the flank.");
                }
                if g.tick % (TPS * 8) == 0 {
                    let wave: Vec<EntityId> = run.groups[WAVE_A].iter().chain(run.groups[WAVE_B].iter()).copied().collect();
                    push_on(g, 1, &wave, line);
                }
                let n = (run.groups[WAVE_A].len() + run.groups[WAVE_B].len()) as i64;
                let left = (alive(g, &run.groups[WAVE_A]).len() + alive(g, &run.groups[WAVE_B]).len()) as i64;
                run.progress(ASSAULT, n - left, n.max(1));
                if count_near(g, 0, line, 20_000) == 0 && count_near(g, 1, line, 15_000) > 0 {
                    run.lose("The enemy overran your trench line.");
                    return;
                }
                if left == 0 && run.flags & 2 != 0 && run.tick_off(ASSAULT) {
                    run.say(Tone::Good, "Assault broken on your wire.");
                    run.phase_to(g, 2);
                }
            }
            2 => {
                if run.flag(2) {
                    // Reinforcements and money to break their line.
                    let at = toward(g.starts[0], line, 0.75);
                    let ids = squad(g, 0, &[("c_engineer", 3), ("c_ranger", 6), ("c_javelin", 2), ("c_bradley", 1), ("c_paladin", 1), ("c_humvee", 1)], at, theirs);
                    run.groups[REINF] = ids;
                    g.players[0].credits += 3000;
                    run.goal("Clear the enemy trench line");
                    let post = bld_name(g.players[1].faction, "barracks");
                    run.goal(format!("Destroy the command post ({post}) behind it"));
                    let cp = alive(g, &run.groups[CP]).first().map_or(theirs, |id| (g.entities[id].x, g.entities[id].z));
                    run.markers = vec![
                        Marker { x: line.0, z: line.1, r: 10_000, label: "Your line".into(), hostile: false },
                        Marker { x: theirs.0, z: theirs.1, r: 16_000, label: "Enemy trench".into(), hostile: true },
                        Marker { x: cp.0, z: cp.1, r: 9_000, label: "Command post".into(), hostile: true },
                    ];
                    run.set_deadline("Offensive", g.tick + BREAK_SECS * TPS, "The offensive stalled in front of their wire.");
                    run.focus = Some(at);
                    run.say(Tone::Good, "Engineers, Raiders, a Bradley, a Paladin and $3,000 have reached your line.");
                    run.say(Tone::Tip, "Their wire slows infantry to a crawl and their trench cuts your direct fire. Engineers sweep wire (Sweep order); the Paladin shells the trench while the Humvee marks it. The command post sends counter-attacks every 100 s: keep a guard on your own line. Their engineer vehicle patches the post: kill it first, and bring the Paladin to bear on the post itself.");
                }
                let t = run.secs_in(g);
                if t >= 300 {
                    run.bonus_fail(2);
                }
                // Counter-attacks from their command post, every 100 s.
                if t > 0 && t % 100 == 0 && g.tick % TPS == 0 && !alive(g, &run.groups[CP]).is_empty() {
                    let from = offset(theirs, g.starts[1], 20_000, 15_000);
                    let ids = run.foe_squad(g, 1, &[("r_motor", 5), ("r_kornet", 1), ("r_btr", 1)], from, line);
                    attack_move(g, 1, &ids, line);
                    run.groups[COUNTER].extend(ids);
                    run.say(Tone::Warn, "Counter-attack heading for your line.");
                }
                if g.tick % (TPS * 8) == 0 {
                    let c = run.groups[COUNTER].clone();
                    push_on(g, 1, &c, line);
                }
                let defenders = alive(g, &run.groups[LINE]).into_iter().filter(|id| near(&g.entities[id], theirs, 30_000)).count() as i64;
                let manned = their_trench(g, run).map_or(0, |i| g.trenches[i].manned.iter().filter(|m| m.is_some()).count());
                let total = run.groups[LINE].len() as i64;
                run.progress(CLEAR, total - defenders, total);
                if defenders == 0 && manned == 0 && run.tick_off(CLEAR) {
                    run.say(Tone::Good, "Their trench line is broken.");
                    // The post's reserve comes up to hold it.
                    if let Some(cp) = alive(g, &run.groups[CP]).first().map(|id| (g.entities[id].x, g.entities[id].z)) {
                        let back = offset(cp, g.starts[1], 18_000, 0);
                        let r = run.foe_squad(g, 1, &[("r_t72", 1), ("r_bmp3", 2), ("r_shturm", 6), ("r_kornet", 2)], back, line);
                        let p = ground(g, offset(cp, line, 8_000, 0));
                        g.command(1, Command::Guard { ids: r.clone(), x: p.0, z: p.1, radius: 16_000 }).ok();
                        run.groups.push(r);
                        run.say(Tone::Warn, "Their reserve is moving up to hold the command post: armour and assault infantry.");
                    }
                }
                let post_up = !alive(g, &run.groups[CP]).is_empty();
                if !post_up && run.tick_off(POST) {
                    run.say(Tone::Good, "Command post destroyed.");
                }
                if run.done(CLEAR) && run.done(POST) {
                    // Their counter-offensive: hold what you took.
                    run.bonus_done(2);
                    run.phase_to(g, 3);
                    run.deadline = None;
                    let i = run.goal(format!("Hold their trench until relief arrives ({})", mmss(HOLD_SECS)));
                    debug_assert_eq!(i, HOLD);
                    run.clock = Some(("Relief".into(), g.tick + HOLD_SECS * TPS));
                    run.markers = vec![Marker { x: theirs.0, z: theirs.1, r: 16_000, label: "Hold here".into(), hostile: false }];
                    run.focus = Some(theirs);
                    let at = ground(g, offset(theirs, line, 45_000, 0));
                    squad(g, 0, &[("c_bradley", 2), ("c_ranger", 6), ("c_javelin", 3)], at, theirs);
                    run.say(Tone::Warn, "Their counter-offensive is forming behind the post. Two Bradleys and a rifle section are coming up behind you: turn their trench around and hold it until relief arrives.");
                    run.say(Tone::Tip, "Get infantry into the captured trench: they dig it to your side while they stand. Javelins and the Bradley for the armour, and keep the Paladin firing where the Humvee can see.");
                } else if count_units(g, 0, |e| e.spec.damage > 0) == 0 && g.players[0].credits < 200 {
                    run.lose("Your force was destroyed in front of their wire.");
                }
            }
            _ => {
                let t = run.secs_in(g);
                let foe = g.starts[1];
                // Three waves, each heavier than the last.
                let waves: [(u64, &[(&str, usize)], i32); 3] = [
                    (25, &[("r_motor", 6), ("r_btr", 2)], 0),
                    (60, &[("r_shturm", 6), ("r_bmp3", 2), ("r_kornet", 2)], 24_000),
                    (120, &[("r_t72", 1), ("r_shturm", 6), ("r_motor", 3), ("r_kornet", 1)], -24_000),
                ];
                for (k, (at, list, side)) in waves.iter().enumerate() {
                    if t >= *at && run.flag(10 + k as u32) {
                        let from = ground(g, offset(theirs, foe, 70_000, *side));
                        let ids = run.foe_squad(g, 1, list, from, theirs);
                        attack_move(g, 1, &ids, theirs);
                        run.groups[COUNTER].extend(ids);
                        run.say(Tone::Warn, ["First counter-attack wave: motor rifles and BTRs.", "Second wave: assault infantry with BMP-3s, from the right.", "Third wave: a T-72 leading assault infantry, from the left."][k]);
                    }
                }
                if g.tick % (TPS * 8) == 0 {
                    let c = run.groups[COUNTER].clone();
                    push_on(g, 1, &c, theirs);
                }
                run.progress(HOLD, t.min(HOLD_SECS) as i64, HOLD_SECS as i64);
                // Lost once they have stood in it unopposed for 15 seconds.
                let theirs_now = count_near(g, 0, theirs, 24_000) == 0 && count_near(g, 1, theirs, 16_000) > 0;
                let since = *run.memo_at(1);
                if !theirs_now {
                    *run.memo_at(1) = 0;
                } else if since == 0 {
                    *run.memo_at(1) = g.tick as i64;
                    run.say(Tone::Warn, "They are in the trench. Retake it within 15 seconds.");
                }
                if theirs_now && since != 0 && g.tick as i64 - since >= (15 * TPS) as i64 {
                    run.lose("Their counter-attack retook the trench line.");
                } else if t >= HOLD_SECS {
                    run.tick_off(HOLD);
                    run.win("You broke their line and held it until relief arrived.");
                } else if count_units(g, 0, |e| e.spec.damage > 0) == 0 {
                    run.lose("Your force was destroyed holding their trench.");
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
    const SITE: usize = 2;
    /// groups: battery, air-defense site (armed), scouts, guns, EW truck,
    /// hunter group, Orlan, Lancets.
    const BAT: usize = 0;
    const AD: usize = 1;
    const SCOUTS: usize = 2;
    const GUNS: usize = 3;
    const EW: usize = 4;
    const HUNTERS: usize = 5;
    const DRONE: usize = 6;
    const LANCETS: usize = 7;
    const BAT2: usize = 8;
    const RESERVE: usize = 9;
    const COLUMN: usize = 10;
    const COL: usize = 3;
    /// How long the column stays in its assembly area, and how close to
    /// the crossing three of its vehicles must get to win the race.
    const COLUMN_WAIT: u64 = 110;
    const CROSSING: i32 = 30_000;

    pub fn setup(g: &mut Game, run: &mut Run) {
        g.players[0].credits = 0;
        let (home, foe) = (g.starts[0], g.starts[1]);
        let force = toward(home, foe, 0.12);
        let battery = ground(g, toward(home, foe, 0.5));
        let ad = ground(g, offset(toward(home, foe, 0.76), foe, 0, 20_000));
        let ids = squad(g, 0, &[("c_paladin", 3), ("c_humvee", 2), ("c_avenger", 1), ("c_javelin", 6), ("c_bradley", 3), ("c_abrams", 1)], force, battery);
        let scouts: Vec<EntityId> = ids.iter().copied().filter(|id| g.entities[id].catalog_id.as_deref() == Some("c_humvee")).collect();
        let guns: Vec<EntityId> = ids.iter().copied().filter(|id| g.entities[id].catalog_id.as_deref() == Some("c_paladin")).collect();
        // The guns are dispersed over three firing positions: each one has
        // to be found on its own.
        let mut a = run.foe_squad(g, 1, &[("r_msta", 1), ("r_motor", 2)], battery, home);
        a.extend(run.foe_squad(g, 1, &[("r_msta", 1), ("r_motor", 1)], ground(g, offset(battery, foe, 26_000, 38_000)), home));
        a.extend(run.foe_squad(g, 1, &[("r_msta", 1), ("r_motor", 1)], ground(g, offset(battery, foe, 30_000, -36_000)), home));
        // So is the air-defense site: two Pantsir positions that cover
        // each other, the EW truck and armour at the centre.
        let mut b = run.foe_squad(g, 1, &[("r_krasukha", 1), ("r_t90m", 2), ("r_bmp3", 2), ("r_kornet", 3)], ad, home);
        b.extend(run.foe_squad(g, 1, &[("r_pantsir", 1), ("r_kornet", 1)], ground(g, offset(ad, foe, 10_000, 34_000)), home));
        b.extend(run.foe_squad(g, 1, &[("r_pantsir", 1), ("r_kornet", 1), ("r_bmp3", 1)], ground(g, offset(ad, foe, 14_000, -34_000)), home));
        // A second pair of guns covers the site from behind it.
        let bat2 = run.foe_squad(g, 1, &[("r_msta", 2)], offset(ad, foe, 16_000, -10_000), home);
        hold(g, 1, &bat2, 4_000);
        let hunters = run.foe_squad(g, 1, &[("r_t72", 1), ("r_bmp3", 2), ("r_motor", 3)], offset(battery, foe, 14_000, -10_000), home);
        hold(g, 1, &a, 9_000);
        hold(g, 1, &b, 12_000);
        hold(g, 1, &hunters, 10_000);
        let drone: Vec<EntityId> = spawn(g, 1, "r_orlan", toward(battery, home, 0.4)).into_iter().collect();
        run.script_owns(g, 1, &drone);
        // The unarmed EW truck is not a target to hunt: its crew bolts once the guns are gone.
        let (mut b, ew): (Vec<EntityId>, Vec<EntityId>) = b.into_iter().partition(|id| g.entities[id].spec.damage > 0);
        b.extend(bat2.iter().copied());
        run.groups = vec![a, b, scouts, guns, ew, hunters, drone, Vec::new(), bat2, Vec::new()];
        run.spots = vec![battery, ad, force];
        run.goal("Find the gun battery with a Humvee scout");
        run.markers = vec![Marker { x: battery.0, z: battery.1, r: 22_000, label: "Battery (reported)".into(), hostile: true }];
        run.set_deadline("Bridge assault", 12 * 60 * TPS, "The bridge assault went in at 12:00 under their guns and air defense. It failed.");
        run.focus = Some(force);
        run.say(Tone::Tip, "Send one Humvee toward the reported battery. Keep the Paladins back: once the Humvee sees the guns, the Paladins can fire on them from 60 m, further than the enemy can see. Their Orlan drone is looking for you too: the Avenger shoots it down.");
    }

    /// Their counter-battery radar: guns that fire are located, and
    /// `CB_DELAY` later whatever enemy guns are in reach shell the spot
    /// they fired from. Guns that move after firing are not there.
    const CB_DELAY: u64 = 14 * TPS;
    const CB_REACH: i32 = 95_000;
    fn counter_battery(g: &mut Game, run: &mut Run, guns: &[EntityId], msta: &[EntityId], moving: bool) {
        let fix = *run.memo_at(4);
        if fix == 0 {
            let fired: Vec<(i32, i32)> = guns.iter().map(|id| &g.entities[id]).filter(|e| e.fired_at.is_some_and(|t| g.tick.saturating_sub(t) < TPS)).map(|e| (e.x, e.z)).collect();
            if let Some(&(x, z)) = fired.first() {
                *run.memo_at(4) = (g.tick + CB_DELAY) as i64;
                *run.memo_at(5) = i64::from(x);
                *run.memo_at(6) = i64::from(z);
                if run.flag(9) {
                    run.say(Tone::Warn, "Their counter-battery radar tracked your shells. Move the Paladins after each fire mission, or their guns will answer.");
                }
            }
        } else if g.tick as i64 >= fix {
            *run.memo_at(4) = 0;
            let at = (*run.memo_at(5) as i32, *run.memo_at(6) as i32);
            let shooters: Vec<EntityId> = msta.iter().filter(|_| !moving).chain(alive(g, &run.groups[BAT2]).iter()).copied().filter(|id| near(&g.entities[id], at, CB_REACH)).collect();
            if !shooters.is_empty() {
                g.command(1, Command::FireAt { ids: shooters.clone(), x: at.0, z: at.1 }).ok();
                *run.memo_at(7) = (g.tick + 6 * TPS) as i64;
            }
        }
        let stop = *run.memo_at(7);
        if stop != 0 && g.tick as i64 >= stop {
            *run.memo_at(7) = 0;
            hold(g, 1, msta, 9_000);
            let b2 = run.groups[BAT2].clone();
            hold(g, 1, &b2, 4_000);
        }
    }

    /// Seconds into the column phase, counting it as due to move once hit.
    fn t_hit(run: &Run, g: &Game) -> u64 {
        run.secs_in(g).max(COLUMN_WAIT)
    }

    fn battery_targets(g: &Game, run: &Run) -> Vec<EntityId> {
        alive(g, &run.groups[BAT]).into_iter().filter(|id| g.entities[id].catalog_id.as_deref() == Some("r_msta")).collect()
    }

    fn centroid(g: &Game, ids: &[EntityId]) -> Option<(i32, i32)> {
        let v: Vec<(i32, i32)> = alive(g, ids).iter().map(|id| (g.entities[id].x, g.entities[id].z)).collect();
        let n = v.len() as i64;
        (n > 0).then(|| ((v.iter().map(|p| i64::from(p.0)).sum::<i64>() / n) as i32, (v.iter().map(|p| i64::from(p.1)).sum::<i64>() / n) as i32))
    }

    pub fn tick(g: &mut Game, run: &mut Run) {
        let team = g.players[0].team;
        let foe_team = g.players[1].team;
        let guns = alive(g, &run.groups[GUNS]);
        if guns.is_empty() {
            run.lose("All three Paladins were lost.");
            return;
        }
        if guns.len() < run.groups[GUNS].len() {
            run.bonus_fail(0);
        }
        if g.tick >= 8 * 60 * TPS {
            run.bonus_fail(2);
        }
        // Their guns fire on whatever their side can see.
        let msta = battery_targets(g, run);
        // Shoot and scoot: each time the battery loses a gun, the rest
        // limber up and move to a new position (twice), and the scouts
        // have to find them again.
        let had = match *run.memo_at(3) { 0 => 3, n => n };
        if (msta.len() as i64) < had && !msta.is_empty() && *run.memo_at(1) < 2 {
            let k = *run.memo_at(1);
            *run.memo_at(1) = k + 1;
            let from = run.spots[0];
            let to = ground(g, offset(from, g.starts[1], 18_000 + 12_000 * k as i32, if k == 0 { 48_000 } else { -48_000 }));
            for (j, id) in msta.iter().enumerate() {
                let p = ground(g, offset(to, from, 0, (j as i32 - 1) * 6_000));
                g.command(1, Command::Move { ids: vec![*id], x: p.0, z: p.1 }).ok();
            }
            *run.memo_at(2) = (g.tick + 25 * TPS) as i64;
            run.say(Tone::Warn, "The battery is displacing. Find the guns again before they set up.");
        }
        *run.memo_at(3) = msta.len() as i64;
        let moving = (g.tick as i64) < *run.memo_at(2);
        if !moving && *run.memo_at(2) != 0 {
            *run.memo_at(2) = 0;
            hold(g, 1, &msta, 9_000);
        }
        let eyes: Vec<EntityId> = run.groups[DRONE].iter().chain(run.groups[BAT].iter()).copied().collect();
        if !moving {
            battery_fire(g, 1, &msta, &eyes, 48_000);
        }
        counter_battery(g, run, &guns, &msta, moving);
        let (bat2, eyes2): (Vec<EntityId>, Vec<EntityId>) = (run.groups[BAT2].clone(), run.groups[DRONE].iter().chain(run.groups[AD].iter()).copied().collect());
        battery_fire(g, 1, &bat2, &eyes2, 48_000);
        // The Orlan sweeps the ground between the battery and your start.
        let drone = alive(g, &run.groups[DRONE]);
        if drone.is_empty() {
            // Both are down once the second (launched as the battery
            // falls) is gone too.
            if run.phase >= 1 && run.flags & 1 != 0 {
                run.bonus_done(1);
            }
        } else if g.tick % (TPS * 10) == 0 {
            let k = (g.tick / (TPS * 10)) % 3;
            let from = if run.phase == 0 { run.spots[0] } else { run.spots[1] };
            let p = toward(from, run.spots[2], [0.2, 0.4, 0.55][k as usize]);
            let p = offset(p, from, 0, [-15_000, 15_000, 0][k as usize]);
            g.command(1, Command::Move { ids: drone, x: p.0, z: p.1 }).ok();
        }
        // The hunter group goes for the guns once it knows where they are:
        // their side has seen a Paladin, or the battery has been hit.
        let spotted = guns.iter().any(|id| g.sees(foe_team, &g.entities[id]));
        let hit = msta.len() < 3 || msta.iter().any(|id| g.entities[id].hp < g.entities[id].spec.hp);
        if (spotted || hit) && run.flag(3) {
            run.say(Tone::Warn, "Their hunter group is moving on your guns: a T-72, two BMP-3s and infantry. Screen the Paladins.");
        }
        if run.flags & (1 << 3) != 0 && g.tick % (TPS * 5) == 0 {
            if let Some(p) = centroid(g, &guns) {
                let h: Vec<EntityId> = alive(g, &run.groups[HUNTERS]).into_iter().chain(alive(g, &run.groups[RESERVE])).collect();
                let busy: Vec<EntityId> = h.iter().copied().filter(|id| !matches!(g.entities[id].order, crate::sim::Order::Attack { .. })).collect();
                attack_move(g, 1, &busy, p);
            }
        }
        // A replacement scout two minutes after the last one is lost.
        if alive(g, &run.groups[SCOUTS]).is_empty() {
            let lost_at = *run.memo_at(0);
            if lost_at == 0 {
                *run.memo_at(0) = g.tick as i64;
                run.say(Tone::Warn, "Your scouts are gone. A replacement Humvee is two minutes out.");
            } else if g.tick as i64 - lost_at >= (120 * TPS) as i64 {
                let at = run.spots[2];
                if let Some(id) = spawn(g, 0, "c_humvee", at) {
                    run.groups[SCOUTS] = vec![id];
                }
                *run.memo_at(0) = 0;
                run.focus = Some(at);
                run.say(Tone::Good, "A replacement Humvee scout has arrived at the start line.");
            }
        }
        match run.phase {
            0 => {
                let seen = run.groups[BAT].iter().any(|id| g.entities.get(id).is_some_and(|e| e.tac.painted_by(team, g.tick)));
                if seen && run.tick_off(SPOT) {
                    let i = run.goal("Destroy the three guns with your Paladins");
                    debug_assert_eq!(i, BATTERY);
                    run.say(Tone::Good, "Battery marked.");
                    run.say(Tone::Tip, "Marked targets take 20% more from datalinked guns, and the Paladins reach 60 m against them. Select the Paladins and right click a marked gun. Keep the Humvee watching, and out of their guns' sight.");
                }
                if run.done(SPOT) {
                    let n = msta.len() as i64;
                    run.progress(BATTERY, 3 - n, 3);
                    if n == 0 && run.tick_off(BATTERY) {
                        run.phase_to(g, 1);
                    }
                }
            }
            1 => {
                if run.flag(0) {
                    // Lancets come for the eyes.
                    let ad = run.spots[1];
                    let mut lancets = Vec::new();
                    for (k, s) in alive(g, &run.groups[SCOUTS]).into_iter().enumerate() {
                        if let Some(l) = spawn(g, 1, "r_lancet", offset(ad, run.spots[2], -20_000, k as i32 * 6_000)) {
                            g.command(1, Command::Attack { ids: vec![l], target: s }).ok();
                            lancets.push(l);
                        }
                    }
                    run.script_owns(g, 1, &lancets);
                    run.groups[LANCETS] = lancets;
                    // A fresh Orlan over the site, and the reserve goes for the guns.
                    if let Some(d) = spawn(g, 1, "r_orlan", offset(ad, run.spots[2], -10_000, 0)) {
                        run.script_owns(g, 1, &[d]);
                        run.groups[DRONE].push(d);
                    }
                    let reserve = run.foe_squad(g, 1, &[("r_t72", 1), ("r_bmp3", 2), ("r_motor", 3)], offset(ad, run.spots[2], 15_000, 15_000), run.spots[2]);
                    run.groups[RESERVE] = reserve;
                    let i = run.goal("Destroy the air-defense site");
                    debug_assert_eq!(i, SITE);
                    run.markers = vec![Marker { x: ad.0, z: ad.1, r: 24_000, label: "Air defense (reported)".into(), hostile: true }];
                    run.say(Tone::Good, "Battery destroyed.");
                    run.say(Tone::Warn, "Lancet loitering munitions launched at your Humvees, and their armoured reserve is coming for your guns.");
                    run.say(Tone::Tip, "Without a marker the Paladins reach only 50 m, hit softer, and fire only at what your own line can see. Something has to see the air-defense site for the guns.");
                }
                let n = alive(g, &run.groups[AD]).len() as i64;
                let total = run.groups[AD].len() as i64;
                run.progress(SITE, total - n, total);
                if n == 0 {
                    for id in alive(g, &run.groups[EW]) {
                        if let Some(e) = g.entities.get_mut(&id) {
                            e.hp = 0;
                        }
                    }
                    run.tick_off(SITE);
                    run.phase_to(g, 2);
                    // Their armour forms up in an assembly area off the
                    // road, then drives for the crossing.
                    let (home, foe) = (g.starts[0], g.starts[1]);
                    let corner = (foe.0, home.1);
                    let assembly = ground(g, toward(corner, (0, 0), 0.35));
                    // Dispersed over three laagers, so one salvo cannot catch it all.
                    let mut column = run.foe_squad(g, 1, &[("r_t90m", 2), ("r_bmp3", 2), ("r_motor", 3)], assembly, run.spots[2]);
                    column.extend(run.foe_squad(g, 1, &[("r_t72", 2), ("r_bmp3", 1), ("r_kornet", 2)], ground(g, offset(assembly, run.spots[2], -12_000, 32_000)), run.spots[2]));
                    column.extend(run.foe_squad(g, 1, &[("r_t72", 1), ("r_bmp3", 2), ("r_pantsir", 1), ("r_motor", 2)], ground(g, offset(assembly, run.spots[2], -18_000, -32_000)), run.spots[2]));
                    hold(g, 1, &column, 10_000);
                    run.groups.resize(COLUMN + 1, Vec::new());
                    run.groups[COLUMN] = column;
                    run.spots.push(assembly);
                    let i = run.goal("Find and destroy the armoured column before it reaches the crossing");
                    debug_assert_eq!(i, COL);
                    // The report puts it in the wrong place.
                    let told = offset(assembly, (0, 0), -30_000, 22_000);
                    run.markers = vec![
                        Marker { x: told.0, z: told.1, r: 30_000, label: "Column (reported, unconfirmed)".into(), hostile: true },
                        Marker { x: run.spots[2].0, z: run.spots[2].1, r: CROSSING, label: "Crossing".into(), hostile: false },
                    ];
                    // The corps sends its lead elements up to the crossing.
                    let ids = squad(g, 0, &[("c_abrams", 2), ("c_bradley", 2), ("c_javelin", 4), ("c_humvee", 1)], run.spots[2], assembly);
                    run.groups[SCOUTS].extend(ids.iter().copied().filter(|id| g.entities[id].catalog_id.as_deref() == Some("c_humvee")));
                    run.say(Tone::Good, "Air-defense site destroyed. Two Abrams, two Bradleys, Javelins and a Humvee are at the crossing.");
                    run.say(Tone::Warn, "Signals intelligence reports an armoured column forming up to the east. It will move on the crossing in about two minutes. The location is unconfirmed.");
                    run.say(Tone::Tip, "Get a scout out first: guns fire on what someone sees, not on a report. Move the Paladins toward the column's road and keep the screen between it and them.");
                }
            }
            _ => {
                let column = alive(g, &run.groups[COLUMN]);
                // The goal counts its vehicles; the infantry riding with it is not the column.
                let armour: Vec<EntityId> = column.iter().copied().filter(|id| !has_tag(&g.entities[id], "inf")).collect();
                let total = *run.memo_at(8).max(&mut (armour.len() as i64));
                *run.memo_at(8) = total;
                // Once it is shelled it stops waiting.
                let hit = armour.len() < total as usize || armour.iter().any(|id| g.entities[id].hp < g.entities[id].spec.hp);
                let t = if hit { t_hit(run, g) } else { run.secs_in(g) };
                run.progress(COL, total - armour.len() as i64, total);
                if t >= COLUMN_WAIT && run.flag(10) {
                    attack_move(g, 1, &column, run.spots[2]);
                    run.say(Tone::Warn, "The column is moving on the crossing.");
                }
                if t >= COLUMN_WAIT && g.tick % (TPS * 8) == 0 {
                    push_on(g, 1, &column, run.spots[2]);
                }
                let at_crossing = armour.iter().filter(|id| near(&g.entities[id], run.spots[2], CROSSING)).count();
                if armour.is_empty() {
                    run.tick_off(COL);
                    run.win("Battery, air defense and column destroyed. You saw first and struck from range.");
                } else if at_crossing >= 3 {
                    run.lose("Their column reached the crossing ahead of the assault.");
                }
            }
        }
    }
}

/* ---------- 5. Tidewater: the fleet ---------- */

mod fleet {
    use super::*;

    const YARD: usize = 0;
    const YARDS: usize = 1;
    const SHIPS: usize = 2;
    /// groups: starting flotilla, our warships (for losses), raiders sent.
    const FLOTILLA: usize = 0;
    const OURS: usize = 1;
    /// memo: warships lost, next raid tick.
    const LOST: usize = 0;
    const NEXT_RAID: usize = 1;

    fn yard_id(f: Faction) -> String {
        format!("{}_navalyard", f.key())
    }

    pub fn setup(g: &mut Game, run: &mut Run) {
        g.players[0].credits = 6000;
        let (home, foe) = (g.starts[0], g.starts[1]);
        spawn(g, 0, "c_chinook", offset(home, foe, -8_000, -6_000));
        run.enemy_bot(g, 1, 1, 1800);
        enemy_base(g, 1, &[], 1, home);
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
        run.script_owns(g, 1, &ships);
        run.groups = vec![ships, Vec::new()];
        run.memo = vec![0, (210 * TPS) as i64];
        let f = g.players[0].faction;
        run.goal(format!("Build a {} on the shore", bld_name(f, "navalyard")));
        run.goal(format!("Destroy every enemy {}", bld_name(g.players[1].faction, "navalyard")));
        run.goal("Leave no enemy warship afloat");
        run.spots = vec![yard.and_then(|y| g.entities.get(&y)).map_or(foe, |y| (y.x, y.z))];
        run.set_deadline("Crossing", 22 * 60 * TPS, "The crossing was due at 22:00 and the strait was still theirs.");
        run.focus = Some(home);
        run.say(Tone::Tip, "Select your Dozer and build a Naval Station: it has to stand on the shore, with its pier over open water. Their patrol boats will raid your shore from 3:30.");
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

    fn warship(e: &crate::sim::Entity) -> bool {
        crate::sim::naval::is_naval(e) && e.spec.damage > 0
    }

    pub fn tick(g: &mut Game, run: &mut Run) {
        let secs = g.tick / TPS;
        let yard = yard_id(g.players[0].faction);
        let have_yard = g.entities.values().any(|e| e.owner == 0 && e.construction.is_none() && e.catalog_id.as_deref() == Some(yard.as_str()));
        if have_yard && run.tick_off(YARD) {
            run.say(Tone::Good, "Naval Station ready.");
            run.say(Tone::Tip, "Launch warships. Mark VI boats are quick; the Arleigh Burke and Zumwalt hit from far out. Ships that limp back to their own dock are repaired: so are theirs.");
        }
        // Our warship losses, for the bonus.
        let mut seen = std::mem::take(&mut run.groups[OURS]);
        let lost = count_lost(g, 0, &mut seen, warship);
        run.groups[OURS] = seen;
        if lost > 0 {
            run.memo[LOST] += lost;
            if run.memo[LOST] > 2 {
                run.bonus_fail(0);
            }
        }
        // Raids: whatever is left of the starting flotilla hits our shore
        // every 150 s from 2:30.
        if g.tick as i64 >= run.memo[NEXT_RAID] {
            run.memo[NEXT_RAID] = (g.tick + 150 * TPS) as i64;
            let target = g
                .entities
                .values()
                .filter(|e| e.owner == 0 && e.kind == EntityKind::Building)
                .min_by_key(|e| (e.catalog_id.as_deref() != Some(yard.as_str()), dist2((e.x, e.z), run.spots[0])))
                .map(|e| (e.x, e.z));
            // The fast boats raid; the corvette stays to guard the yard.
            let raid: Vec<EntityId> = alive(g, &run.groups[FLOTILLA]).into_iter().filter(|id| g.entities[id].catalog_id.as_deref() == Some("r_raptor")).collect();
            if let (Some(t), false) = (target, raid.is_empty()) {
                g.command(1, Command::AttackMove { ids: raid, x: t.0, z: t.1 }).ok();
                run.say(Tone::Warn, "Their flotilla is raiding your shore.");
            }
        }
        let left = alive(g, &run.groups[FLOTILLA]).len();
        if left == 0 && secs < 480 {
            run.bonus_done(1);
        } else if secs >= 480 {
            run.bonus_fail(1);
        }
        if secs >= 15 * 60 {
            run.bonus_fail(2);
        }
        let fy = yard_id(g.players[1].faction);
        let yards = g.entities.values().filter(|e| e.owner == 1 && e.catalog_id.as_deref() == Some(fy.as_str())).count() as i64;
        let afloat = count_units(g, 1, warship) as i64;
        let name = bld_name(g.players[1].faction, "navalyard");
        if let Some(gl) = run.goals.get_mut(YARDS) {
            gl.text = format!("Destroy every enemy {name} ({yards} left)");
        }
        if let Some(gl) = run.goals.get_mut(SHIPS) {
            gl.text = format!("Leave no enemy warship afloat ({afloat} left)");
        }
        if yards == 0 && afloat == 0 {
            run.tick_off(YARDS);
            run.tick_off(SHIPS);
            run.win("The strait is open. The corps can cross.");
        }
    }
}

/* ---------- 6. Two Fronts: logistics strain ---------- */

mod strain {
    use super::*;

    const STRAIN: usize = 0;
    const FRONT: usize = 1;
    const BOTH: usize = 2;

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
        squad(g, 0, &[("c_abrams", 4), ("c_bradley", 4), ("c_paladin", 1), ("c_himars", 1), ("c_ranger", 8), ("c_javelin", 4)], at, centre);
        for p in 1..g.players.len() {
            // Russia plays medium; North Korea easy, but it builds fast and cheap.
            let level = if g.players[p].faction == Faction::Korea { 0 } else { 1 };
            run.enemy_bot(g, p, level, 1500);
            let s = g.starts[p];
            enemy_base(g, p, &["barracks", "factory"], 2, home);
            let list: &[(&str, usize)] = if g.players[p].faction == Faction::Korea {
                &[("k_rifle", 8), ("k_rpg", 3), ("k_chonma", 2), ("k_m2010", 1), ("k_koksan", 1)]
            } else {
                &[("r_motor", 8), ("r_kornet", 3), ("r_t72", 2), ("r_bmp3", 1), ("r_msta", 1)]
            };
            let guard = run.foe_squad(g, p, list, toward(s, home, 0.2), home);
            hold(g, p, &guard, 25_000);
        }
        let hub = bld_name(g.players[0].faction, "depot");
        run.goal(format!("Bring logistics strain down to I or less (build a {hub}, or spend the army)"));
        run.goal("Knock out one front: destroy either enemy's base");
        run.goal("Then knock out the other front");
        run.markers = (1..g.players.len())
            .map(|p| Marker { x: g.starts[p].0, z: g.starts[p].1, r: 20_000, label: format!("{} front", faction_name(g.players[p].faction)), hostile: true })
            .collect();
        run.groups = vec![Vec::new()];
        run.focus = Some(at);
        run.say(Tone::Warn, "Your army is past what the supply chain carries. Upkeep is draining your cash.");
        run.say(Tone::Tip, format!("The strain meter on the top bar shows upkeep per minute; from Strain II production slows too. Each {hub} carries ${},{:03} more army. Both enemy bases are building and will attack on their own.", crate::sim::STRAIN_DEPOT / 1000, crate::sim::STRAIN_DEPOT % 1000));
    }

    pub fn tick(g: &mut Game, run: &mut Run) {
        let band = g.players[0].strain.band;
        let t = g.tick / TPS;
        if band <= 1 && g.tick > 2 * TPS && run.tick_off(STRAIN) {
            run.say(Tone::Good, "Strain under control.");
        }
        if t >= 180 && band > 2 {
            run.bonus_fail(1);
        }
        let hq_low = g.entities.values().any(|e| e.owner == 0 && role_of(e) == "hq" && e.hp * 2 < e.spec.hp) || !g.entities.values().any(|e| e.owner == 0 && role_of(e) == "hq");
        if hq_low {
            run.bonus_fail(2);
        }
        if t >= 12 * 60 {
            run.bonus_fail(0);
        }
        // The front you are not attacking raids your base, every 200 s from 6:00.
        if t >= 360 && (t - 360) % 200 == 0 && g.tick % TPS == 0 {
            let army = fighters(g, 0);
            let (sx, sz, n) = army.iter().filter_map(|id| g.entities.get(id)).fold((0i64, 0i64, 0i64), |a, e| (a.0 + i64::from(e.x), a.1 + i64::from(e.z), a.2 + 1));
            let centroid = if n > 0 { ((sx / n) as i32, (sz / n) as i32) } else { g.starts[0] };
            let quiet = (1..g.players.len()).filter(|&p| !g.players[p].defeated).max_by_key(|&p| dist2(g.starts[p], centroid));
            if let Some(p) = quiet {
                let home = g.starts[0];
                let from = toward(g.starts[p], home, 0.45);
                let k = ((t - 360) / 200) as usize;
                let list: Vec<(&str, usize)> = if g.players[p].faction == Faction::Korea {
                    vec![("k_rifle", 5 + k), ("k_rpg", 2), ("k_m2010", 1), ("k_chonma", k.min(2))]
                } else {
                    vec![("r_motor", 5 + k), ("r_kornet", 2), ("r_btr", 1), ("r_t72", k.min(2))]
                };
                let ids = run.foe_squad(g, p, &list, from, home);
                attack_move(g, p, &ids, home);
                run.groups[0].extend(ids);
                run.say(Tone::Warn, format!("{} forces are hitting your base from the quiet front.", faction_name(g.players[p].faction)));
            }
        }
        if g.tick % (TPS * 8) == 0 {
            let raids = run.groups[0].clone();
            let home = g.starts[0];
            push_on(g, 1, &raids.iter().copied().filter(|id| g.entities.get(id).is_some_and(|e| e.owner == 1)).collect::<Vec<_>>(), home);
            push_on(g, 2, &raids.iter().copied().filter(|id| g.entities.get(id).is_some_and(|e| e.owner == 2)).collect::<Vec<_>>(), home);
        }
        let beaten = (1..g.players.len()).filter(|&p| g.players[p].defeated).count();
        if beaten > 0 && run.tick_off(FRONT) {
            if t < 12 * 60 {
                run.bonus_done(0);
            }
            run.say(Tone::Good, "One front knocked out. Every unit you lost there is upkeep you no longer pay.");
        }
        if beaten + 1 >= g.players.len() {
            run.tick_off(BOTH);
            run.win("Both fronts knocked out, with the army the supply chain could carry.");
        }
    }
}

/* ---------- autopilot (tests and probes) ---------- */

impl Run {
    /// Play the player's side the way the mission asks to be played, for
    /// tests and `examples/campaignprobe`. `wrong` plays it the way the
    /// mission punishes (off the hill, never dig, no scout, a timid base...).
    #[doc(hidden)]
    pub fn autopilot(&self, g: &mut Game, wrong: bool) {
        let me = self.me;
        match self.info().id {
            // Base-building missions: a computer player runs the side,
            // hard when playing it right, easy when not.
            // Two Fronts: all in on one front, then a computer player
            // runs the side against the other.
            "two_fronts" if !wrong && g.players.iter().skip(1).any(|p| p.defeated) => {
                g.ai_step(me, 2).ok();
                return;
            }
            "first_light" | "tidewater" => {
                g.ai_step(me, if wrong { 0 } else { 2 }).ok();
                if g.tick % TPS != 0 || wrong {
                    return;
                }
                if self.info().id == "first_light" && g.tick % (TPS * 10) == 0 {
                    // Guard the derrick nearest the enemy with whatever is idle.
                    let foe = g.starts[1];
                    let post = g.objectives.iter().filter(|o| o.kind == ObjectiveKind::Derrick && o.owner == Some(me)).min_by_key(|o| dist2((o.x, o.z), foe)).map(|o| (o.x, o.z));
                    // Raiders that are not busy go for the nearest oil that is not ours.
                    let raiders: Vec<EntityId> = g.entities.values().filter(|e| e.owner == me && e.catalog_id.as_deref() == Some("c_ranger") && !matches!(e.order, crate::sim::Order::Capture { .. } | crate::sim::Order::Attack { .. })).map(|e| e.id).collect();
                    let mut sent = Vec::new();
                    for r in raiders.iter().take(6) {
                        let at = (g.entities[r].x, g.entities[r].z);
                        let pick = g.objectives.iter().filter(|o| o.kind == ObjectiveKind::Derrick && o.owner != Some(me)).min_by_key(|o| dist2((o.x, o.z), at)).map(|o| o.id);
                        if let Some(o) = pick {
                            g.command(me, Command::Capture { ids: vec![*r], objective: o }).ok();
                            sent.push(*r);
                        }
                    }
                    if let Some(p) = post {
                        let idle: Vec<EntityId> = fighters(g, me).into_iter().filter(|&id| is_idle(g, id) && !sent.contains(&id) && !has_tag(&g.entities[&id], "air")).collect();
                        if !idle.is_empty() {
                            g.command(me, Command::Guard { ids: idle, x: p.0, z: p.1, radius: 16_000 }).ok();
                        }
                    }
                }
                if self.info().id == "tidewater" {
                    // Ships go for the enemy yard.
                    let ships: Vec<EntityId> = g.entities.values().filter(|e| e.owner == me && crate::sim::naval::is_naval(e) && e.spec.damage > 0 && matches!(e.order, crate::sim::Order::Idle)).map(|e| e.id).collect();
                    if ships.len() >= 3 || g.tick % (TPS * 30) == 0 {
                        let fy = format!("{}_navalyard", g.players[1].faction.key());
                        let target = g.entities.values().find(|e| e.owner == 1 && e.catalog_id.as_deref() == Some(fy.as_str())).map(|e| (e.x, e.z)).or_else(|| g.entities.values().find(|e| e.owner == 1 && crate::sim::naval::is_naval(e)).map(|e| (e.x, e.z)));
                        if let Some(t) = target {
                            g.command(me, Command::AttackMove { ids: ships, x: t.0, z: t.1 }).ok();
                        }
                    }
                }
                return;
            }
            _ => {}
        }
        if g.tick % TPS != 0 {
            return;
        }
        let army = fighters(g, me);
        let idle: Vec<EntityId> = army.iter().copied().filter(|id| matches!(g.entities[id].order, crate::sim::Order::Idle)).collect();
        let team = g.players[me].team;
        // Shoot the nearest seen enemy with these guns.
        let fire = |g: &mut Game, guns: &[EntityId], reach: i32| {
            let at = guns.first().map(|id| (g.entities[id].x, g.entities[id].z));
            let target = at.and_then(|at| {
                g.entities
                    .values()
                    .filter(|e| e.owner != me && g.players[e.owner].team != team && g.sees(team, e) && !has_tag(e, "air") && near(e, at, reach))
                    .min_by_key(|e| dist2((e.x, e.z), at))
                    .map(|e| e.id)
            });
            if let Some(t) = target {
                let free: Vec<EntityId> = guns.iter().copied().filter(|id| !matches!(g.entities[id].order, crate::sim::Order::Attack { .. })).collect();
                if !free.is_empty() {
                    g.command(me, Command::Attack { ids: free, target: t }).ok();
                }
                true
            } else {
                false
            }
        };
        // Spend: train `id` at the first finished building of `role`.
        let train = |g: &mut Game, role: &str, id: &str| {
            let b = g.entities.values().find(|e| e.owner == me && role_of(e) == role && e.construction.is_none() && e.production.is_empty()).map(|e| e.id);
            if let Some(b) = b {
                g.command(me, Command::Train { building: b, unit_id: id.into() }).ok();
            }
        };
        // AA: shoot at drones in reach.
        let aa = |g: &mut Game| {
            let mine: Vec<EntityId> = g.entities.values().filter(|e| e.owner == me && e.catalog_id.as_deref() == Some("c_avenger")).map(|e| e.id).collect();
            for a in mine {
                let at = (g.entities[&a].x, g.entities[&a].z);
                let t = g.entities.values().filter(|e| g.players[e.owner].team != team && has_tag(e, "air") && g.sees(team, e) && near(e, at, 32_000)).map(|e| e.id).next();
                if let Some(t) = t {
                    if !matches!(g.entities[&a].order, crate::sim::Order::Attack { .. }) {
                        g.command(me, Command::Attack { ids: vec![a], target: t }).ok();
                    }
                }
            }
        };
        match self.info().id {
            "the_crest" => {
                let top = self.spots[0];
                let p = if wrong { offset(top, self.spots[1], 0, 45_000) } else { top };
                let far: Vec<EntityId> = army.iter().copied().filter(|id| !near(&g.entities[id], p, 8_000)).collect();
                if !far.is_empty() && g.tick % (TPS * 6) == 0 {
                    let p = ground(g, p);
                    g.command(me, Command::Move { ids: far, x: p.0, z: p.1 }).ok();
                }
                if !wrong {
                    aa(g);
                    // Spend on Javelins and Raiders for the hill.
                    if g.tick % (TPS * 5) == 0 {
                        let b = g.entities.values().find(|e| e.owner == me && role_of(e) == "barracks" && e.construction.is_none()).map(|e| e.id);
                        if let Some(b) = b {
                            let id = if g.players[me].credits >= 300 && (g.tick / (TPS * 5)) % 2 == 0 { "c_javelin" } else { "c_ranger" };
                            g.command(me, Command::Train { building: b, unit_id: id.into() }).ok();
                        }
                    }
                }
            }
            "spade_and_wire" => {
                let (line, theirs) = (self.spots[0], self.spots[1]);
                if self.phase < 2 {
                    if !wrong {
                        // Everything the Barracks can afford goes to the line.
                        train(g, "barracks", "c_ranger");
                        if g.tick > 3 * TPS && g.tick % (TPS * 4) == 0 {
                            let p = ground(g, line);
                            let late: Vec<EntityId> = idle.iter().copied().filter(|id| !near(&g.entities[id], line, 14_000)).collect();
                            if !late.is_empty() {
                                g.command(me, Command::Move { ids: late, x: p.0, z: p.1 }).ok();
                            }
                        }
                    }
                    if wrong && g.tick % (TPS * 4) == 0 {
                        // Never stops: walks up and down in front of the line.
                        let k = if (g.tick / (TPS * 4)) % 2 == 0 { 9_000 } else { -9_000 };
                        let p = ground(g, (line.0 + k, line.1));
                        g.command(me, Command::Move { ids: army, x: p.0, z: p.1 }).ok();
                    } else if !wrong && g.tick < 3 * TPS {
                        let p = ground(g, line);
                        g.command(me, Command::Move { ids: army, x: p.0, z: p.1 }).ok();
                    }
                } else if self.phase >= 3 {
                    // Hold the captured trench: everyone but the gun stands in it.
                    let guns: Vec<EntityId> = army.iter().copied().filter(|id| g.entities[id].catalog_id.as_deref() == Some("c_paladin")).collect();
                    fire(g, &guns, 58_000);
                    if g.tick % (TPS * 4) == 0 && !wrong {
                        let p = ground(g, theirs);
                        let off: Vec<EntityId> = army.iter().copied().filter(|id| !guns.contains(id) && (!near(&g.entities[id], p, 10_000) || is_idle(g, *id))).collect();
                        if !off.is_empty() {
                            g.command(me, Command::Guard { ids: off, x: p.0, z: p.1, radius: 12_000 }).ok();
                        }
                        let q = ground(g, offset(theirs, line, 30_000, 0));
                        let far: Vec<EntityId> = guns.iter().copied().filter(|id| !near(&g.entities[id], q, 6_000) && !matches!(g.entities[id].order, crate::sim::Order::Attack { .. })).collect();
                        if !far.is_empty() {
                            g.command(me, Command::Move { ids: far, x: q.0, z: q.1 }).ok();
                        }
                    }
                    if g.tick % (TPS * 6) == 0 && !wrong {
                        train(g, "barracks", "c_ranger");
                    }
                } else {
                    let guns: Vec<EntityId> = army.iter().copied().filter(|id| g.entities[id].catalog_id.as_deref() == Some("c_paladin")).collect();
                    fire(g, &guns, 58_000);
                    let rest: Vec<EntityId> = idle.iter().copied().filter(|id| !guns.contains(id)).collect();
                    let post = alive(g, &self.groups[4]).first().copied();
                    let target = if self.done(2) { post.map_or(theirs, |id| (g.entities[&id].x, g.entities[&id].z)) } else { theirs };
                    if g.tick % (TPS * 4) == 0 {
                        // Whatever keeps the post standing (its repair crew) goes first.
                        let crew = self.done(2).then(|| g.entities.values().filter(|e| e.owner != me && g.players[e.owner].team != team && e.kind == crate::sim::EntityKind::Unit && near(e, target, 30_000)).map(|e| e.id).next()).flatten();
                        let busy: Vec<EntityId> = army.iter().copied().filter(|id| !guns.contains(id)).collect();
                        match (crew, post) {
                            (Some(c), _) => { g.command(me, Command::Attack { ids: busy, target: c }).ok(); }
                            (None, Some(p)) if self.done(2) => { g.command(me, Command::Attack { ids: busy, target: p }).ok(); }
                            _ => attack_move(g, me, &rest, target),
                        }
                        if let (true, Some(p)) = (self.done(2), post) {
                            let near_guns: Vec<EntityId> = guns.iter().copied().filter(|id| near(&g.entities[id], target, 45_000)).collect();
                            if !near_guns.is_empty() {
                                g.command(me, Command::Attack { ids: near_guns, target: p }).ok();
                            }
                        }
                        let p = ground(g, if self.done(2) { offset(target, line, 38_000, 0) } else { offset(theirs, line, 40_000, 0) });
                        let far: Vec<EntityId> = guns.iter().copied().filter(|id| !near(&g.entities[id], p, 6_000) && !matches!(g.entities[id].order, crate::sim::Order::Attack { .. })).collect();
                        if !far.is_empty() {
                            g.command(me, Command::Move { ids: far, x: p.0, z: p.1 }).ok();
                        }
                    }
                }
            }
            "eyes_forward" => {
                let (battery, ad) = (self.spots[0], self.spots[1]);
                // The nearest thing left of what this phase has to kill.
                let grp = match self.phase { 0 => &self.groups[0], 1 => &self.groups[1], _ => &self.groups[10] };
                // In the first phase that means the guns, wherever they have moved to.
                let key: Vec<EntityId> = alive(g, grp).into_iter().filter(|id| self.phase != 0 || g.entities[id].catalog_id.as_deref() == Some("r_msta")).collect();
                let target = key.iter().map(|id| (g.entities[id].x, g.entities[id].z)).min_by_key(|p| dist2(*p, self.spots[2])).unwrap_or(match self.phase { 0 => battery, 1 => ad, _ => self.spots.get(3).copied().unwrap_or(ad) });
                let scouts = alive(g, &self.groups[2]);
                let guns = alive(g, &self.groups[3]);
                let rest: Vec<EntityId> = army.iter().copied().filter(|id| !scouts.contains(id) && !guns.contains(id)).collect();
                if !wrong {
                    aa(g);
                    if let Some(&s) = scouts.first() {
                        let p = ground(g, offset(target, self.spots[2], 34_000, 0));
                        if !near(&g.entities[&s], p, 4_000) {
                            g.command(me, Command::Move { ids: vec![s], x: p.0, z: p.1 }).ok();
                        }
                        // The Avenger rides with the scout against drones.
                        let sp = (g.entities[&s].x, g.entities[&s].z);
                        let av: Vec<EntityId> = rest.iter().copied().filter(|id| g.entities[id].catalog_id.as_deref() == Some("c_avenger") && !near(&g.entities[id], sp, 6_000) && !matches!(g.entities[id].order, crate::sim::Order::Attack { .. })).collect();
                        if !av.is_empty() {
                            let q = ground(g, offset(sp, self.spots[2], -6_000, 0));
                            g.command(me, Command::Move { ids: av, x: q.0, z: q.1 }).ok();
                        }
                    }
                    // The screen stays in front of the guns.
                    if g.tick % (TPS * 6) == 0 {
                        if let Some(&gid) = guns.first() {
                            let gp = (g.entities[&gid].x, g.entities[&gid].z);
                            let p = offset(gp, target, 12_000, 0);
                            let idle_rest: Vec<EntityId> = rest.iter().copied().filter(|id| g.entities[id].catalog_id.as_deref() != Some("c_avenger") && (is_idle(g, *id) || !near(&g.entities[id], p, 20_000))).collect();
                            attack_move(g, me, &idle_rest, p);
                        }
                    }
                }
                let shooting = fire(g, &guns, 62_000);
                // While their armour is out the guns wait behind the screen.
                let gp = guns.first().map_or(self.spots[2], |id| (g.entities[id].x, g.entities[id].z));
                let armour_out = !wrong && alive(g, &self.groups[5]).iter().chain(alive(g, &self.groups[9]).iter()).any(|id| near(&g.entities[id], gp, 80_000));
                if armour_out {
                    let moving: Vec<EntityId> = guns.iter().copied().filter(|id| matches!(g.entities[id].order, crate::sim::Order::Move { .. })).collect();
                    if !moving.is_empty() {
                        g.command(me, Command::Stop { ids: moving }).ok();
                    }
                }
                let battery_seen = self.groups[0].iter().any(|id| g.entities.get(id).is_some_and(|e| g.sees(team, e)));
                if !shooting && !armour_out && self.phase == 0 && battery_seen && g.tick % (TPS * 5) == 0 {
                    // In reach of the marked guns, not of theirs.
                    let p = ground(g, offset(target, self.spots[2], 50_000, 0));
                    g.command(me, Command::Move { ids: guns.clone(), x: p.0, z: p.1 }).ok();
                } else if !wrong && self.phase >= 2 && g.tick % (TPS * 5) == 0 {
                    // The column: block the road at the crossing, guns at
                    // standoff range behind the block.
                    let block = ground(g, offset(self.spots[2], target, 25_000, 0));
                    let loose: Vec<EntityId> = rest.iter().copied().filter(|id| g.entities[id].catalog_id.as_deref() != Some("c_avenger") && !near(&g.entities[id], block, 12_000)).collect();
                    if !loose.is_empty() {
                        g.command(me, Command::Guard { ids: loose, x: block.0, z: block.1, radius: 14_000 }).ok();
                    }
                    if !shooting {
                        let p = ground(g, offset(self.spots[2], target, -10_000, 0));
                        let far: Vec<EntityId> = guns.iter().copied().filter(|id| !near(&g.entities[id], p, 8_000)).collect();
                        if !far.is_empty() {
                            g.command(me, Command::Move { ids: far, x: p.0, z: p.1 }).ok();
                        }
                    }
                } else if !shooting && !armour_out && (self.phase >= 1 || wrong || scouts.is_empty() || g.tick > 40 * TPS) && g.tick % (TPS * 5) == 0 {
                    // Nothing seen: walk the line forward to spot, guns behind.
                    attack_move(g, me, &rest, offset(target, self.spots[2], 22_000, 0));
                    let p = ground(g, offset(target, self.spots[2], 48_000, 0));
                    g.command(me, Command::Move { ids: guns, x: p.0, z: p.1 }).ok();
                }
            }
            _ => {
                if wrong {
                    // Split down the middle and attack both fronts.
                    let half = idle.len() / 2;
                    attack_move(g, me, &idle[..half], g.starts[1]);
                    attack_move(g, me, &idle[half..], g.starts[2]);
                } else {
                    // Keep the factories busy, everything at the Russian front.
                    if g.players[me].credits > 1500 {
                        train(g, "factory", "c_abrams");
                    }
                    if g.players[me].credits > 600 {
                        train(g, "barracks", "c_javelin");
                    }
                    attack_move(g, me, &idle, g.starts[1]);
                }
            }
        }
    }
}
