//! The theater: day and night, weather, and what sees through them.
//!
//! The sun goes round once in 70 minutes, so a match lives through about a
//! third of a day, and every so often a sandstorm, blizzard, fog bank or rain
//! front crosses for some three minutes. Eyes lose reach in both. Thermal
//! sights look down a narrow cone and hardly mind the dark, radar minds
//! nothing but only sees what flies or drives, and leaves echoes: where
//! something was at the last sweep, not where it is.
//!
//! Who has which sensor stands in `data/sensors.json`. Whoever has few of
//! them lives off the dark: Ashfall's fighters and light trucks, and Korean
//! soldiers, go unseen under it until something is close or a thermal sight
//! finds them, and what they hit out of earshot of any guard raises the
//! alarm late. So do men with suppressed rifles, whoever sent them.
//!
//! With the hour and the weather switched on nobody shoots at what he does
//! not see: guns let go of it, and units sent after it look where it was last.
use super::*;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

const TPS: u64 = TICKS_PER_SECOND as u64;
const MIN: u64 = 60 * TPS;
/// Hours (thousandths) against minutes of play: morning and evening take
/// their time, the middle of the night passes sooner.
const CLOCK: [(u64, u64); 6] = [(0, 0), (4500, 9 * MIN), (8500, 25 * MIN), (15_500, 44 * MIN), (19_500, 61 * MIN), (24_000, 70 * MIN)];
const ROUND: u64 = 70 * MIN;
/// How long a front takes to build up and to clear.
const EDGE: u64 = 25 * TPS;
/// How long before it arrives it is announced.
pub const NOTICE: u64 = 30 * TPS;
/// One turn of a radar.
pub const SWEEP: u64 = 4 * TPS;
/// How long an echo takes to fade.
pub const FADE: u64 = 5 * TPS;
/// From here on it is dark enough to hide in.
const COVER: i64 = 50;
/// How far an attack nobody has reported reaches: one corner of a base.
const QUARTER: i64 = 45_000;
/// How long a chase goes on by ear after the last sight of its target.
const HEELS: u64 = 3 * TPS;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sky {
    Sandstorm,
    Blizzard,
    Fog,
    Rain,
}

impl Sky {
    pub fn name(self) -> &'static str {
        match self {
            Sky::Sandstorm => "Sandstorm",
            Sky::Blizzard => "Blizzard",
            Sky::Fog => "Fog",
            Sky::Rain => "Rain",
        }
    }
    /// What is left at its height, in hundredths, for eyes, cameras on
    /// drones, thermal sights and radar.
    fn left(self) -> [i64; 4] {
        match self {
            Sky::Sandstorm => [55, 40, 70, 100],
            Sky::Blizzard => [60, 50, 85, 100],
            Sky::Fog => [60, 50, 85, 100],
            Sky::Rain => [80, 75, 75, 90],
        }
    }
    /// Whether one can hide in it.
    fn hides(self) -> bool {
        self != Sky::Rain
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Front {
    pub sky: Sky,
    pub from: u64,
    pub until: u64,
}

/// Where a thermal sight looks: a direction of length 1024.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gaze {
    /// Straight ahead, as it last moved or aimed.
    ahead: (i32, i32),
    at: (i32, i32),
    /// The way it looks now: a sight that has nothing to do pans.
    pub look: (i32, i32),
    /// How far, milli-units.
    pub reach: i32,
}

/// Something a radar saw move at its last sweep.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Echo {
    pub team: u8,
    pub who: EntityId,
    pub what: String,
    pub x: i32,
    pub z: i32,
    /// The way it was going.
    pub dir: (i32, i32),
    pub tick: u64,
}

/// An attack nobody has reported yet.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
struct Hush {
    owner: usize,
    at: (i32, i32),
    until: u64,
    last: u64,
}

/// Where a team last saw something it was sent after.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
struct Trace {
    team: u8,
    who: EntityId,
    at: (i32, i32),
    tick: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Theater {
    /// Sensors at work (every skirmish; not the campaign).
    pub on: bool,
    /// Where in the round of the sun the match began; none where it stands still.
    pub dawn: Option<u64>,
    /// How dark it is where the sun stands still, in hundredths.
    pub dim: i64,
    pub fronts: Vec<Front>,
    pub gaze: BTreeMap<EntityId, Gaze>,
    pub echoes: Vec<Echo>,
    /// Enemies in the cone of a team's thermal sight.
    pub heat: Vec<(u8, EntityId)>,
    hush: Vec<Hush>,
    traces: Vec<Trace>,
}

fn along(t: u64, from: impl Fn(&(u64, u64)) -> u64, to: impl Fn(&(u64, u64)) -> u64) -> u64 {
    let i = CLOCK.windows(2).position(|w| t < from(&w[1])).unwrap_or(CLOCK.len() - 2);
    let (a, b) = (&CLOCK[i], &CLOCK[i + 1]);
    to(a) + (t - from(a)) * (to(b) - to(a)) / (from(b) - from(a))
}

/// 0 at `a`, 100 at `b`.
fn ramp(a: i64, b: i64, x: i64) -> i64 {
    ((x - a) * 100 / (b - a)).clamp(0, 100)
}

/// `left` hundredths at full strength, all of it at none.
fn worn(left: i64, strength: i64) -> i64 {
    100 - (100 - left) * strength / 100
}

pub(super) fn data() -> &'static serde_json::Value {
    static DATA: OnceLock<serde_json::Value> = OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(include_str!("../../data/sensors.json")).unwrap_or_default())
}

fn reach(kind: &str, id: &str) -> i64 {
    static ALL: OnceLock<crate::data::Quick<(&str, &str), i64>> = OnceLock::new();
    let of = |(kind, v): (&'static String, &'static serde_json::Value)| v.as_object().into_iter().flatten().map(move |(id, r)| ((kind.as_str(), id.as_str()), r.as_i64().unwrap_or(0) * 1000));
    ALL.get_or_init(|| data().as_object().into_iter().flatten().flat_map(of).collect()).get(&(kind, id)).copied().unwrap_or(0)
}

/// Reach of the thermal sight of a unit type, milli-units, 0 without one.
pub fn thermal(id: &str) -> i64 {
    reach("thermal", id)
}

/// Reach of the radar of a unit or building type against what drives and
/// against what flies, milli-units.
pub fn radar(id: &str) -> (i64, i64) {
    let sky = if id.ends_with("_aa") && id != "ashfall_aa" { data()["batteries"].as_i64().unwrap_or(0) * 1000 } else { 0 };
    (reach("ground", id), reach("air", id).max(sky))
}

/// How far around it a unit type blinds enemy radar, milli-units.
pub fn jams(id: &str) -> i64 {
    reach("jams", id)
}

/// How far round its burst a shell of this unit type lights up the night, milli-units.
pub fn lights(id: &str) -> i64 {
    reach("lights", id)
}

/// Unit types that go unseen in the dark: how near something has to be to
/// notice them, milli-units.
pub fn sneaks(id: &str) -> i64 {
    let Some(d) = abilities::unit_def_id(id) else { return 0 };
    let tag = |t: &str| d.look("tags").as_array().is_some_and(|a| a.iter().any(|v| v == t));
    match d.look("f").as_str() {
        Some("ashfall") if tag("inf") => 11_000,
        Some("ashfall") if matches!(id, "a_technical" | "a_quad" | "a_bike" | "a_pickup" | "a_vbied" | "a_breacher" | "a_van" | "a_safir" | "a_hive") => 15_000,
        Some("korea") if tag("inf") => 13_000,
        _ => 0,
    }
}

impl Theater {
    /// Whether hour and weather play a part in this match.
    pub fn live(&self) -> bool {
        self.on && (self.dawn.is_some() || self.dim > 0 || !self.fronts.is_empty())
    }

    /// Begin at this hour (thousandths).
    pub fn begin_at(&mut self, hour: u32) {
        self.dawn = Some(along(u64::from(hour) % 24_000, |c| c.0, |c| c.1));
    }

    /// The hour of day in thousandths, where the sun moves.
    pub fn hour(&self, tick: u64) -> Option<u32> {
        Some(along((self.dawn? + tick) % ROUND, |c| c.1, |c| c.0) as u32)
    }

    /// How dark it is, 0 by day to 100 by night.
    pub fn dark(&self, tick: u64) -> i64 {
        self.hour(tick).map_or(self.dim, |h| {
            let h = i64::from(h);
            ramp(17_800, 20_000, h).max(100 - ramp(4500, 6300, h))
        })
    }

    /// The front overhead and how strong it is, 1 to 100.
    pub fn sky(&self, tick: u64) -> Option<(Sky, i64)> {
        let f = self.fronts.iter().find(|f| (f.from..f.until).contains(&tick))?;
        let s = (tick - f.from + 1).min(f.until - tick).min(EDGE) * 100 / EDGE;
        Some((f.sky, (s as i64).max(1)))
    }

    /// The front about to arrive, and in how many ticks.
    pub fn coming(&self, tick: u64) -> Option<(Sky, u64)> {
        self.fronts.iter().find(|f| f.from > tick && f.from - tick <= NOTICE).map(|f| (f.sky, f.from - tick))
    }

    /// What is left of eyes, drone cameras, thermal sights and radar, in hundredths.
    pub fn left(&self, tick: u64) -> [i64; 4] {
        let night = self.dark(tick);
        let mut l = [worn(62, night), worn(70, night), 100, 100];
        if let Some((sky, s)) = self.sky(tick) {
            for (l, k) in l.iter_mut().zip(sky.left()) {
                *l = *l * worn(k, s) / 100;
            }
        }
        l[0] = l[0].max(45);
        l[1] = l[1].max(35);
        l
    }

    /// Whether one can hide in the dark or the weather now.
    pub fn cover(&self, tick: u64) -> bool {
        self.dark(tick) >= COVER || self.sky(tick).is_some_and(|(s, k)| s.hides() && k >= COVER)
    }

    /// Whether it will be soon, but is not yet: worth waiting for.
    pub(super) fn cover_soon(&self, tick: u64) -> bool {
        self.on && !self.cover(tick) && (1..=6).any(|k| self.cover(tick + k * 12 * TPS))
    }

    /// Whether it is so now, but not for much longer.
    pub(super) fn clears_soon(&self, tick: u64) -> bool {
        self.on && self.cover(tick) && (1..=6).any(|k| !self.cover(tick + k * 12 * TPS))
    }

    /// Ticks until it gets dark, where the sun moves and it is day.
    pub fn dusk_in(&self, tick: u64) -> Option<u64> {
        let now = (self.dawn? + tick) % ROUND;
        let dusk = along(18_900, |c| c.0, |c| c.1);
        (self.dark(tick) < COVER).then(|| (dusk + ROUND - now) % ROUND)
    }

    /// Whether `team` has the entity in a thermal sight.
    pub fn warm(&self, team: u8, id: EntityId) -> bool {
        self.heat.binary_search(&(team, id)).is_ok()
    }
}

/// `v` made 1024 long.
fn unit(v: (i64, i64)) -> Option<(i32, i32)> {
    let l = isqrt((v.0 * v.0 + v.1 * v.1) as u64) as i64;
    (l > 0).then(|| ((v.0 * 1024 / l) as i32, (v.1 * 1024 / l) as i32))
}

/// Whether (dx, dz) lies within the cone, about 27 degrees to either side.
pub(super) fn within(look: (i32, i32), reach: i64, dx: i64, dz: i64) -> bool {
    let d2 = dx * dx + dz * dz;
    let dot = (dx * i64::from(look.0) + dz * i64::from(look.1)) / 1024;
    d2 <= reach * reach && (d2 <= 9_000_000 || (dot > 0 && dot * dot / 100 >= d2 / 100 * 79 / 100))
}

/// Cosine and sine of 0, 7, 14 … 42 degrees, times 1024.
const PAN: [(i64, i64); 7] = [(1024, 0), (1016, 125), (994, 248), (956, 367), (905, 481), (839, 587), (761, 685)];

fn tagged_aa(e: &Entity) -> bool {
    abilities::unit_def(e).is_some_and(|d| d["tags"].as_array().is_some_and(|a| a.iter().any(|t| t == "aa")))
}

/// `v` turned as far as the sight has panned after `t` steps.
fn pan(v: (i32, i32), t: u64) -> (i32, i32) {
    // Out to the right, back, out to the left, back.
    let k = (t % 24) as i64;
    let k = if k < 6 { k } else if k < 18 { 12 - k } else { k - 24 };
    let (c, s) = PAN[k.unsigned_abs() as usize];
    let s = if k < 0 { -s } else { s };
    let (x, z) = (i64::from(v.0), i64::from(v.1));
    (((x * c - z * s) / 1024) as i32, ((x * s + z * c) / 1024) as i32)
}

/// Half a right angle in four, times 1024: a camera on a mast goes all the way round.
const ROUND_LOOK: [(i32, i32); 8] = [(1024, 0), (1004, 200), (946, 392), (851, 569), (724, 724), (569, 851), (392, 946), (200, 1004)];

fn turned(k: u64) -> (i32, i32) {
    let (x, z) = ROUND_LOOK[(k % 8) as usize];
    match k / 8 % 4 {
        0 => (x, z),
        1 => (-z, x),
        2 => (-x, -z),
        _ => (z, -x),
    }
}

impl Game {
    /// Put the sensors to work, and with `sky` day, night and weather too
    /// (before the first tick).
    pub fn set_theater(&mut self, sky: bool, seed: u32) {
        let map = self.map.as_ref().and_then(|m| crate::data::GameCatalog::embedded().map(&m.id).map(|d| (m.id.clone(), d)));
        let mut t = Theater { on: true, ..Theater::default() };
        let mut rng = Rng::new(seed.max(1).wrapping_mul(733).wrapping_add(41));
        let mut roll = |n: u64| u64::from(rng.next_u32()) % n.max(1);
        if let (true, Some((id, d))) = (sky, map) {
            let at = |h: u64| along(h, |c| c.0, |c| c.1);
            match id.as_str() {
                // A low mountain sun, and the polar day.
                "falkenjoch" | "manifold" => {}
                // A city that never goes dark.
                "sanfrancisco" => t.dim = 60,
                _ => {
                    // Half the matches play through a sunrise or a sunset.
                    let (a, b) = match roll(100) {
                        0..=23 => (4700, 6400),
                        24..=47 => (6400, 10_500),
                        48..=63 => (10_500, 14_000),
                        64..=83 => (14_000, 16_600),
                        84..=93 => (16_600, 18_200),
                        _ => (2000, 3600),
                    };
                    t.dawn = Some(at(a + roll(b - a)));
                }
            }
            if id != "manifold" {
                let kinds: &[Sky] = match d["biome"].as_str() {
                    Some("desert") => &[Sky::Sandstorm],
                    Some("winter") => &[Sky::Blizzard, Sky::Blizzard, Sky::Fog],
                    Some("tropical") => &[Sky::Rain],
                    _ if id == "sanfrancisco" => &[Sky::Fog],
                    _ => &[Sky::Rain, Sky::Rain, Sky::Fog],
                };
                let mut from = 4 * MIN + roll(4 * MIN);
                while from < 90 * MIN {
                    let until = from + 150 * TPS + roll(60 * TPS);
                    t.fronts.push(Front { sky: kinds[roll(kinds.len() as u64) as usize], from, until });
                    from = until + 6 * MIN + roll(5 * MIN);
                }
            }
        }
        self.theater = t;
        self.lay_waters();
    }

    /// Turn the sights, sweep the radars, forget old echoes. Runs right
    /// before the detection refresh.
    pub(super) fn update_theater(&mut self) {
        if !self.theater.on {
            return;
        }
        let mut t = self.theater.clone();
        let left = t.left(self.tick);
        self.turn_sights(&mut t, left[2]);
        self.sweep(&mut t, left[3]);
        t.hush.retain(|h| self.tick < h.last + 25 * TPS);
        self.theater = t;
    }

    fn turn_sights(&self, t: &mut Theater, left: i64) {
        t.heat.clear();
        let mut gaze = BTreeMap::new();
        for e in self.entities.values() {
            let Some(id) = e.catalog_id.as_deref() else { continue };
            let far = thermal(id).max(self.searchlight(e));
            if far == 0 || self.net_down(e.owner) || e.hp <= 0 || e.emp_ticks > 0 || e.jam_until > self.tick {
                continue;
            }
            // Men in a house look out of the window, men in a vehicle at each other.
            if e.inside.is_some_and(|c| self.entities.get(&c).is_none_or(|c| c.kind != EntityKind::Building)) {
                continue;
            }
            let reach = (far * left / 100) as i32;
            if e.kind == EntityKind::Building {
                if self.radiates(e) {
                    let look = turned(self.tick / (VISION_TICKS * 2) + u64::from(e.id) * 5);
                    gaze.insert(e.id, Gaze { ahead: look, at: (e.x, e.z), look, reach });
                }
                continue;
            }
            // Nor does an aircraft on its stand.
            if e.spec.class == UnitClass::Aircraft && !airborne(e) {
                continue;
            }
            let was = t.gaze.get(&e.id);
            let aim = match e.order {
                Order::Attack { target } => self.entities.get(&target).map(|t| (i64::from(t.x - e.x), i64::from(t.z - e.z))),
                // Calling a target it keeps its eye on it.
                _ => self.craft.called.iter().find(|c| c.2 == e.id).and_then(|c| self.entities.get(&c.1)).map(|t| (i64::from(t.x - e.x), i64::from(t.z - e.z))),
            };
            let gone = was.map_or((0, 0), |g| (i64::from(e.x - g.at.0), i64::from(e.z - g.at.1)));
            let moves = gone.0 * gone.0 + gone.1 * gone.1 > 150 * 150;
            let ahead = aim
                .or(moves.then_some(gone))
                .and_then(unit)
                .or(was.map(|g| g.ahead))
                // Nobody looks at his own base first.
                .or_else(|| unit((-i64::from(e.x), -i64::from(e.z))))
                .unwrap_or((1024, 0));
            let look = if aim.is_some() || moves {
                ahead
            } else if self.calls(e) {
                // Out to find something, it searches all round.
                turned(self.tick / VISION_TICKS + u64::from(e.id) * 5)
            } else {
                pan(ahead, self.tick / (VISION_TICKS * 2) + u64::from(e.id) * 5)
            };
            gaze.insert(e.id, Gaze { ahead, at: (e.x, e.z), look, reach });
        }
        for (id, g) in &gaze {
            let team = self.players[self.entities[id].owner].team;
            for o in self.entities.values() {
                if (o.kind == EntityKind::Unit || self.theater_dummy(o, t))
                    && o.inside.is_none()
                    && self.players[o.owner].team != team
                    && o.tac.smoke_until <= self.tick
                    && within(g.look, i64::from(g.reach), i64::from(o.x - g.at.0), i64::from(o.z - g.at.1))
                {
                    t.heat.push((team, o.id));
                }
            }
        }
        t.heat.sort_unstable();
        t.heat.dedup();
        t.gaze = gaze;
    }

    fn sweep(&self, t: &mut Theater, left: i64) {
        t.echoes.retain(|c| self.tick < c.tick + FADE);
        let jammers = self.jammers();
        for e in self.entities.values() {
            let Some(id) = e.catalog_id.as_deref() else { continue };
            // Once a turn, each at its own moment.
            if (self.tick / VISION_TICKS + u64::from(e.id)) % (SWEEP / VISION_TICKS) != 0 {
                continue;
            }
            let (ground, air) = radar(id);
            if ground.max(air) == 0 || !self.radiates(e) {
                continue;
            }
            let (ground, air) = (ground * left / 100, air * left / 100);
            let team = self.players[e.owner].team;
            for o in self.entities.values() {
                if o.inside.is_some() || self.players[o.owner].team == team {
                    continue;
                }
                let d = abilities::unit_def(o);
                // A dummy tank carries a reflector.
                let dummy = o.kind == EntityKind::Building && self.theater_dummy(o, t);
                if o.kind != EntityKind::Unit && !dummy {
                    continue;
                }
                let flies = airborne(o);
                let mut far = if flies { air } else { ground };
                // Too small to give an echo, or standing still among the clutter.
                if !flies && !dummy && (o.spec.class == UnitClass::Infantry || o.still_since + 1 < self.tick) {
                    continue;
                }
                // An old biplane of wood and cloth, or a jet shaped for it.
                if o.catalog_id.as_deref() == Some("k_an2") || d.is_some_and(|d| json_truthy(&d["stealth"])) {
                    far = far * 3 / 10;
                }
                if far == 0 || distance_sq(e.x, e.z, o.x, o.z) > far * far || self.sees(team, o) && !self.tracked(team, o.id) {
                    continue;
                }
                if jammers.iter().any(|j| j.0 != team && distance_sq(j.1, j.2, o.x, o.z) < j.3 * j.3) {
                    continue;
                }
                let to = o.path.get(o.path_index).map_or((0, 0), |p| (i64::from(p.0 - o.x), i64::from(p.1 - o.z)));
                t.echoes.retain(|c| c.team != team || c.who != o.id);
                t.echoes.push(Echo {
                    team,
                    who: o.id,
                    what: if dummy { "a_t55".into() } else { o.catalog_id.clone().unwrap_or_default() },
                    x: o.x,
                    z: o.z,
                    dir: unit(to).unwrap_or((0, 1024)),
                    tick: self.tick,
                });
            }
        }
    }

    /// Whether a building is a dummy that shows on radar and in thermal sights.
    fn theater_dummy(&self, e: &Entity, t: &Theater) -> bool {
        t.live() && e.construction.is_none() && abilities::unit_def(e).is_some_and(|d| json_truthy(&d["bait"]))
    }

    /// Everything that blinds radar: its team, place and reach.
    pub(super) fn jammers(&self) -> Vec<(u8, i32, i32, i64)> {
        self.entities
            .values()
            .filter(|e| e.kind == EntityKind::Unit && e.inside.is_none() && e.emp_ticks == 0 && (e.spec.class != UnitClass::Aircraft || airborne(e)))
            .map(|e| (self.players[e.owner].team, e.x, e.z, self.blinds(e)))
            .filter(|j| j.3 > 0)
            .collect()
    }

    /// Whether the entity follows aircraft all round, dark or not: by radar, or
    /// a gun on aircraft by the heat they give off against the sky.
    pub(super) fn follows(&self, e: &Entity) -> bool {
        e.catalog_id.as_deref().is_some_and(|id| radar(id).1 > 0 || thermal(id) > 0 && tagged_aa(e)) && self.radiates(e)
    }

    /// Whether the radar of a unit or building is running.
    pub fn radiates(&self, e: &Entity) -> bool {
        e.construction.is_none()
            && e.inside.is_none()
            && !self.net_down(e.owner)
            && (e.kind == EntityKind::Building || e.spec.class != UnitClass::Aircraft || airborne(e))
            && e.hp > 0
            && e.emp_ticks == 0
            && e.jam_until <= self.tick
            && !(e.kind == EntityKind::Building && self.players[e.owner].low_power)
    }

    /// What is left of the sight of an entity, in hundredths.
    pub(super) fn sight_left(&self, left: &[i64; 4], e: &Entity) -> i64 {
        if e.kind == EntityKind::Building {
            // Floodlights and a guard on the roof.
            return (100 + left[0]) / 2;
        }
        let drone = abilities::unit_def(e).is_some_and(|d| d["tags"].as_array().is_some_and(|a| a.iter().any(|t| t == "drone")));
        left[usize::from(drone)]
    }

    /// Whether the entity goes unseen under cover of the dark or the weather.
    pub(super) fn in_the_dark(&self, e: &Entity) -> bool {
        self.theater.on && e.kind == EntityKind::Unit && self.unseen_within(e) > 0 && self.theater.cover(self.tick)
    }

    /// Whether `team` has light on the entity: a scan, a flare, a fix on its gun.
    pub(super) fn lit(&self, team: u8, e: &Entity) -> bool {
        self.reveals.iter().any(|r| r.team == team && distance_sq(r.x, r.z, e.x, e.z) <= i64::from(r.r).pow(2))
    }

    /// What thermal sights find of what hides on the ground: at night much
    /// further out than on a hot day.
    pub(super) fn thermal_finds(&self, found: &mut Vec<(EntityId, u8)>) {
        let t = &self.theater;
        let share = 35 + 30 * t.dark(self.tick) / 100;
        for (id, g) in &t.gaze {
            let Some(e) = self.entities.get(id) else { continue };
            let (team, near) = (self.players[e.owner].team, i64::from(g.reach) * share / 100);
            found.extend(
                t.heat
                    .iter()
                    .filter(|h| h.0 == team)
                    .filter_map(|h| self.entities.get(&h.1))
                    .filter(|o| !airborne(o) && within(g.look, if self.blanketed(o) { near / 2 } else { near }, i64::from(o.x - e.x), i64::from(o.z - e.z)))
                    .map(|o| (o.id, team)),
            );
            // A base with its lights out is warm all the same.
            found.extend(self.unlit().filter(|(b, _)| self.players[b.owner].team != team && within(g.look, near, i64::from(b.x - e.x), i64::from(b.z - e.z))).map(|(b, _)| (b.id, team)));
        }
    }

    /// Whether a thermal sight of `team` has the entity in its cone.
    fn warm(&self, team: u8, o: &Entity) -> bool {
        let share = 35 + 30 * self.theater.dark(self.tick) / 100;
        self.theater.gaze.iter().any(|(id, g)| {
            let near = i64::from(g.reach) * share / if self.blanketed(o) { 200 } else { 100 };
            self.entities.get(id).is_some_and(|e| self.players[e.owner].team == team && within(g.look, near, i64::from(o.x - e.x), i64::from(o.z - e.z)))
        })
    }

    /// Whether a hit on `victim` by `by`'s `shooter` goes unreported for now:
    /// struck from the dark by those who live off it, or with a suppressed
    /// rifle, with no guard, gun or sensor near. A building that falls is noticed.
    pub(super) fn hush(&mut self, by: usize, shooter: EntityId, victim: EntityId, amount: i32) -> bool {
        let tick = self.tick;
        let (Some(v), Some(p)) = (self.entities.get(&victim), self.players.get(by)) else { return false };
        let quiet = || self.entities.get(&shooter).is_some_and(|e| craft::opening(e, tick) || abilities::unit_def(e).is_some_and(|d| json_truthy(&d["quiet"])));
        let secs = match p.faction {
            Faction::Ashfall => 15,
            Faction::Korea => 8,
            _ if quiet() => 9,
            _ => return false,
        };
        let (owner, at) = (v.owner, (v.x, v.z));
        if !self.theater.on || v.kind != EntityKind::Building || amount >= v.hp || self.players[owner].team == p.team || !self.theater.cover(tick) {
            return false;
        }
        let team = self.players[owner].team;
        // Whoever has them in a thermal sight or in the light tells at once.
        let found = self.entities.get(&shooter).is_some_and(|s| self.lit(team, s) || self.warm(team, s));
        if let Some(h) = self.theater.hush.iter_mut().find(|h| h.owner == owner && distance_sq(h.at.0, h.at.1, at.0, at.1) < QUARTER * QUARTER) {
            h.last = tick;
            if found {
                h.until = tick;
            }
            return tick < h.until;
        }
        let watched = found || self.entities.values().any(|g| {
            g.id != victim
                && g.construction.is_none()
                && self.players[g.owner].team == team
                && distance_sq(g.x, g.z, at.0, at.1) < 28_000 * 28_000
                && (g.spec.damage > 0 || g.catalog_id.as_deref().is_some_and(|id| thermal(id) > 0 || radar(id).0 > 0))
        });
        self.theater.hush.push(Hush { owner, at, until: if watched { 0 } else { tick + secs * TPS }, last: tick });
        !watched
    }

    /// Whether `owner` has not heard yet of an attack going on around the point.
    pub(super) fn unheard(&self, owner: usize, x: i32, z: i32) -> bool {
        self.theater.hush.iter().any(|h| h.owner == owner && self.tick < h.until && distance_sq(h.at.0, h.at.1, x, z) < QUARTER * QUARTER)
    }

    /// Whether nobody has reported the attack on this entity yet.
    pub fn hushed(&self, e: &Entity) -> bool {
        e.kind == EntityKind::Building
            && self.players[e.owner].alert.is_none_or(|a| a.tick + 2 < e.hit_at || distance_sq(a.x, a.z, e.x, e.z) > QUARTER * QUARTER)
            && self.unheard(e.owner, e.x, e.z)
    }

    /// What nobody of a team sees any more is not shot at: guns let go of it,
    /// those who went for it by themselves go on with what they did, and those
    /// sent after it look where it was last seen. Runs after the vision refresh.
    pub(super) fn lose_sight(&mut self) {
        if !self.theater.live() {
            return;
        }
        let tick = self.tick;
        let mut traces = std::mem::take(&mut self.theater.traces);
        let (mut drop, mut look) = (Vec::new(), Vec::new());
        for e in self.entities.values() {
            let Order::Attack { target } = e.order else { continue };
            let Some(t) = self.entities.get(&target).filter(|t| t.kind == EntityKind::Unit) else { continue };
            let team = self.players[e.owner].team;
            let at = (t.x, t.z);
            let seen = self.sees(team, t);
            if e.kind == EntityKind::Building || e.resume.is_some() || e.inside.is_some() {
                if !seen {
                    drop.push(e.id);
                }
                continue;
            }
            match traces.iter_mut().find(|k| k.team == team && k.who == target) {
                Some(k) if seen => (k.at, k.tick) = (at, tick),
                Some(k) if tick >= k.tick + HEELS => look.push((e.id, k.at)),
                Some(_) => {}
                None => traces.push(Trace { team, who: target, at, tick }),
            }
        }
        traces.retain(|k| tick < k.tick + 2 * HEELS);
        self.theater.traces = traces;
        for id in drop {
            if let Some(e) = self.entities.get_mut(&id) {
                let next = e.resume.take().unwrap_or(Order::Idle);
                autoload::halt(e, next, None);
            }
        }
        for (id, (x, z)) in look {
            if let Some(e) = self.entities.get_mut(&id) {
                // Big guns stay where they are.
                let next = if e.spec.min_range_milli > 0 || e.spec.damage <= 0 { Order::Idle } else { Order::AttackMove { x, z } };
                autoload::halt(e, next, None);
            }
        }
    }

    /// Who hides in the dark from which team right now: what guns that fire by
    /// themselves have to leave alone.
    pub(super) fn shadows(&self) -> BTreeSet<(u8, EntityId)> {
        let mut out = BTreeSet::new();
        if !self.theater.live() || !self.theater.cover(self.tick) {
            return out;
        }
        for e in self.entities.values().filter(|e| e.inside.is_none() && self.in_the_dark(e)) {
            let own = self.players[e.owner].team;
            out.extend(self.players.iter().map(|p| p.team).filter(|&t| t != own && self.hidden(t, e)).map(|t| (t, e.id)));
        }
        out
    }

    /// How much better `owner`'s army sees in the dark, or hides in it, than
    /// one of `foe`'s nation commonly does, in hundredths.
    pub(super) fn night_edge(&self, owner: usize, foe: usize) -> i64 {
        let (mut all, mut good) = (0, 0);
        for e in self.entities.values().filter(|e| e.owner == owner && e.kind == EntityKind::Unit && e.spec.damage > 0) {
            let Some(id) = e.catalog_id.as_deref() else { continue };
            let cost = i64::from(e.spec.cost);
            all += cost;
            if thermal(id) > 0 || radar(id).0 > 0 || sneaks(id) > 0 {
                good += cost;
            }
        }
        let theirs = match self.players[foe].faction {
            Faction::Coalition | Faction::Uk => 65,
            Faction::Russia | Faction::Meridian => 50,
            Faction::Ashfall => 45,
            Faction::Korea => 35,
            _ => 50,
        };
        if all == 0 { 0 } else { good * 100 / all - theirs }
    }
}
