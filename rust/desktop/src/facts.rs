//! What to tell on the flight before a match: two places that decide this map,
//! others than last time, and one thing about this player's own match: the
//! hour, his general, an ally, what there is to dig up near by. Never anything
//! about an enemy, nor may one sway what is told: no word, no choice and no
//! picture here asks who or where he is.
use crate::front::{gap, smooth, Front, Land, P2};
use crate::intros::{At, Text};
use crate::{cat, sites, theme, world, Match};
use eframe::egui::Color32;
use faultline_core::terrain::Foot;
use faultline_core::theater::Sky;
use faultline_core::{Faction, Game, Objective, ObjectiveKind};
use glam::Vec3;
use std::sync::Mutex;

pub enum Badge {
    Site(ObjectiveKind),
    /// The picture of a unit.
    Unit(String),
    /// A place without a site.
    Way,
}

/// A place that decides the map.
pub struct Stop {
    what: String,
    pub over: &'static str,
    pub head: String,
    pub line: String,
    /// What a site brings.
    pub chips: Vec<(String, Color32)>,
    pub badge: Badge,
    pub at: Vec3,
    pub dist: f32,
    /// Where the camera had best look from.
    pub yaw: Option<f32>,
    /// The way there from the player's base, drawn on the ground.
    pub way: Vec<P2>,
}

/// What stands over the player's own base.
pub struct Note {
    what: String,
    pub head: String,
    pub line: String,
    pub badge: Badge,
}

impl Note {
    pub fn over(&self) -> &'static str {
        match self.what.as_str() {
            "ally" => "Your ally",
            "source" => "Near your base",
            _ => "Your general",
        }
    }
}

#[derive(Default)]
pub struct Told {
    pub stops: Vec<Stop>,
    /// The hour and the weather, under the map's name.
    pub hour: String,
    /// About the line that parts the land.
    pub fault: String,
    pub note: Option<Note>,
}

/* ---------- memory ---------- */

/// What the last flights told, the latest last.
static TOLD: Mutex<Option<Vec<Vec<String>>>> = Mutex::new(None);
const KEPT: usize = 24;

fn file() -> Option<std::path::PathBuf> {
    crate::career::data_dir().map(|d| d.join("flights.json"))
}

fn told() -> Vec<Vec<String>> {
    let mut t = TOLD.lock().unwrap_or_else(|e| e.into_inner());
    t.get_or_insert_with(|| file().filter(|p| p.exists()).and_then(|p| crate::career::read_json(&p)).unwrap_or_default()).clone()
}

fn remember(told: Vec<String>) {
    let mut t = TOLD.lock().unwrap_or_else(|e| e.into_inner());
    let list = t.get_or_insert_with(Vec::new);
    list.push(told);
    let over = list.len().saturating_sub(KEPT);
    list.drain(..over);
    if let (Some(p), Ok(text)) = (file(), serde_json::to_string(list)) {
        let _ = crate::career::write_atomic(&p, text.as_bytes());
    }
}

/// How many flights ago it was told, 1 for the last; far more if never.
fn ago(told: &[Vec<String>], what: &str) -> usize {
    told.iter().rev().position(|f| f.iter().any(|w| w == what)).map_or(99, |k| k + 1)
}

/// The line not heard for longest, the first of them if several never were.
fn fresh(told: &[Vec<String>], say: Vec<String>) -> String {
    let k = (0..say.len()).max_by_key(|k| (ago(told, &say[*k]), usize::MAX - k));
    k.and_then(|k| say.into_iter().nth(k)).unwrap_or_default()
}

/* ---------- words ---------- */

fn compass(from: P2, to: P2) -> &'static str {
    let a = (to.0 - from.0).atan2(from.1 - to.1).to_degrees().rem_euclid(360.0);
    ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"][((a + 22.5) / 45.0) as usize % 8]
}

/// "Gen. Eli Brandt" without the rank.
pub fn plain(name: &str) -> &str {
    ["Maj. Gen. ", "Col. Gen. ", "Gen. ", "Brig. ", "Air Marshal "].iter().find_map(|r| name.strip_prefix(r)).unwrap_or(name)
}

fn minutes(n: usize) -> String {
    const W: [&str; 13] = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    match n {
        0 | 1 => "a minute".to_owned(),
        2..=12 => format!("{} minutes", W[n]),
        13..=17 => "a quarter of an hour".to_owned(),
        18..=24 => "twenty minutes".to_owned(),
        _ => "half an hour".to_owned(),
    }
}

/// The hour, the weather and what comes next, in one line.
fn hour(m: &Match) -> Vec<String> {
    let g = m.game();
    let t = &g.theater;
    let biome = cat::map(&m.map_id).map_or("", |d| cat::s(d, "biome"));
    if let Some((s, _)) = t.sky(g.tick) {
        return vec![format!("{} right now. Nobody sees far.", s.name())];
    }
    if let Some((s, _)) = t.coming(g.tick) {
        return vec![match s {
            Sky::Sandstorm => "A sandstorm is about to hit.",
            Sky::Blizzard => "A blizzard is about to hit.",
            Sky::Fog => "Fog is rolling in.",
            Sky::Rain => "Rain is on its way.",
        }
        .to_owned()];
    }
    // The match itself tells when a front is close; here only what is usual.
    let weather = (!t.fronts.is_empty()).then_some(match biome {
        _ if m.map_id == "sanfrancisco" => "Fog comes in off the ocean.",
        "desert" => "Sandstorms cross here.",
        "winter" => "Blizzards cross here.",
        "tropical" => "Rain comes in off the sea.",
        _ => "Rain and fog pass through.",
    });
    let mut out = Vec::new();
    let Some(h) = t.hour(g.tick) else {
        match m.map_id.as_str() {
            "sanfrancisco" => out.push("Night, and the city never goes dark.".to_owned()),
            "manifold" => out.extend(["The sun never sets here.", "Polar day. There is no dark to hide in."].map(str::to_owned)),
            "falkenjoch" => out.push("A low mountain sun, all day long.".to_owned()),
            _ => out.push("Clear skies, and they stay clear.".to_owned()),
        }
        out.extend(weather.map(|w| w.to_owned()));
        return out;
    };
    let now = match h {
        ..=3_800 => "Night.",
        ..=6_300 => "First light.",
        ..=10_500 => "Morning.",
        ..=14_000 => "Midday.",
        ..=16_800 => "Afternoon.",
        ..=17_800 => "Evening.",
        ..=19_600 => "Dusk.",
        _ => "Night.",
    };
    let night = t.dark(g.tick) >= 50;
    let minute = 60 * u64::from(faultline_core::TICKS_PER_SECOND);
    let turn = (0..70 * 4).find(|k| (t.dark(g.tick + k * minute / 4) >= 50) != night).map_or(70, |k| (k as usize + 2) / 4);
    let next = match (night, turn) {
        (true, _) => format!("{now} Daylight in {}.", minutes(turn)),
        (false, ..=35) => format!("{now} Night in {}.", minutes(turn)),
        _ => format!("{now} Night is a long way off."),
    };
    // The player's own people may live off the dark.
    let hides = !m.spectate && matches!(m.me_player().faction, Faction::Ashfall | Faction::Korea);
    let who = match (hides, night) {
        (true, true) => Some("It is dark, and your soldiers hide in it.".to_owned()),
        (true, false) if turn <= 20 => Some(format!("Dark in {}, and your soldiers hide in it.", minutes(turn))),
        _ => None,
    };
    let weather = weather.map(|w| format!("{now} {w}"));
    if turn <= 12 || night {
        out.push(next);
        out.extend(who);
        out.extend(weather);
    } else {
        out.extend(weather);
        out.push(next);
        out.extend(who);
    }
    out
}

/* ---------- the player's own general ---------- */

enum Likes {
    /// Room for tanks.
    Open,
    /// The long way round.
    Back,
    /// High ground by the line.
    High,
    Houses,
    /// Where everybody has to come through.
    Narrow,
    /// Being there first.
    First,
}

/// Where a general fights best, what to say there, and what to say anywhere.
fn style(id: &str) -> Option<(Likes, &'static str, &'static str)> {
    use Likes::*;
    Some(match id {
        "c_air" => (First, "Your aircraft can be there first.", "Call the Tanker, and your jets stay up."),
        "c_armor" => (Open, "Room for a Thunder Run.", "Call the Thunder Run, and every tank charges."),
        "c_auto" => (Open, "Good ground for robots.", "Your robots attack only where they can win."),
        "c_ops" => (Back, "Fly in low and unseen.", "Your soldiers start as veterans. Go at night."),
        "m_tank" => (Open, "Wide enough for tanks in pairs.", "Every tank you order comes as two."),
        "m_arty" => (High, "A good place for your guns.", "All your guns can hit one spot at once."),
        "m_air" => (First, "Your helicopters can be there first.", "Your Z-10s bring drones of their own."),
        "a_swarm" => (Houses, "Every house can be a hive.", "Every house you hold sends out drones."),
        "a_demo" => (Narrow, "Leave a bomb there.", "Your trucks blow up when you say so."),
        "a_ghost" => (Back, "Your cars are fast enough.", "Crippled enemy tanks can be yours."),
        "b_armour" => (Open, "Good ground for Challengers.", "Every lost tank comes back once."),
        "b_air" => (First, "Your jets can circle over it.", "Your jets circle over the troops."),
        "b_sf" => (Back, "Send a man with a laser.", "Your soldiers call missiles with a laser."),
        "r_tank" => (Open, "Nothing there stops a steamroller.", "Your tanks drive straight through walls."),
        "r_arty" => (High, "From there you set the line on fire.", "The ground burns where your shells land."),
        "r_vdv" => (First, "Jump in before the others drive in.", "Everything you train can jump."),
        "k_arty" => (High, "Dig your guns in there.", "Dug in, your guns are hard to find."),
        "k_storm" => (Back, "A tunnel is shorter.", "Your soldiers dig tunnels anywhere."),
        "k_missile" => (High, "Fire from there, then be gone.", "Your launchers hide until they fire."),
        _ => return None,
    })
}

/// What only this general has, as a picture.
fn face(id: &str) -> Badge {
    let sig = cat::general(id).map_or("", |d| cat::s(d, "sig"));
    let unit = if sig.is_empty() { cat::only(id).first().map_or("", |u| cat::s(u, "id")) } else { sig };
    if unit.is_empty() { Badge::Way } else { Badge::Unit(unit.to_owned()) }
}

/* ---------- places ---------- */

struct Scene<'a> {
    g: &'a Game,
    land: &'a Land,
    /// Open ground for anything on wheels.
    drive: Land,
    front: Option<&'a Front>,
    half: f32,
    me: P2,
    /// The way from the player's base to everywhere, and from every other
    /// start of the map, taken or not.
    mine: Vec<f32>,
    rest: Vec<f32>,
}

fn spot(o: &Objective) -> P2 {
    (o.x as f32 / 1000.0, o.z as f32 / 1000.0)
}

impl Scene<'_> {
    fn up(&self, p: P2) -> Vec3 {
        Vec3::new(p.0, world::ground(self.g, p.0, p.1), p.1)
    }
    fn near(&self, p: P2) -> f32 {
        self.front.map_or(f32::MAX, |f| f.near(p.0, p.1))
    }
    fn far(&self, p: P2) -> f32 {
        self.mine[self.land.cell(p)]
    }
    fn wet(&self, p: P2) -> bool {
        self.g.terrain.as_ref().is_some_and(|t| {
            let (x, z) = t.world_cell((p.0 * 1000.0) as i32, (p.1 * 1000.0) as i32);
            t.water_cell(x, z) && !t.bridge_cell(x, z)
        })
    }
    /// Places near the line on the player's side of it, away from the edge.
    fn band(&self, from: f32, to: f32) -> Vec<P2> {
        (0..self.land.cells())
            .filter(|&i| self.mine[i] < self.rest[i] * 1.12)
            .map(|i| self.land.at(i))
            .filter(|p| p.0.abs().max(p.1.abs()) < self.half * 0.86 && gap(*p, self.me) > 40.0)
            .filter(|p| (from..to).contains(&self.near(*p)))
            .collect()
    }
    /// The last piece of the way there from the base, and a little beyond.
    fn way(&self, p: P2) -> Vec<P2> {
        let mut w = self.land.way(&self.mine, p);
        let long = w.windows(2).map(|w| gap(w[0], w[1])).sum::<f32>();
        if w.len() < 6 || long < 40.0 {
            return Vec::new();
        }
        w = smooth(&w, 5.0);
        w.truncate(16);
        // No dry way: nobody drives there.
        if w.iter().filter(|q| self.wet(**q)).count() > 1 {
            return Vec::new();
        }
        w.reverse();
        let k = w.len();
        let (a, b) = (w[k - 3], w[k - 1]);
        let l = gap(a, b).max(1e-3);
        for s in 1..=3 {
            let q = (b.0 + (b.0 - a.0) / l * 5.0 * s as f32, b.1 + (b.1 - a.1) / l * 5.0 * s as f32);
            if self.wet(q) || self.drive.round(q, 3.0) > 2.2 {
                break;
            }
            w.push(q);
        }
        w
    }
}

/// How far a place is off a way.
fn off(way: &[P2], p: P2) -> f32 {
    way.iter().map(|q| gap(*q, p)).fold(f32::MAX, f32::min)
}

fn best(v: impl Iterator<Item = (P2, f32)>) -> Option<(P2, f32)> {
    v.max_by(|a, b| a.1.total_cmp(&b.1))
}

/// Two places that decide the map, the hour, the line, and a note on the
/// player's own match. `home` is where he starts, `rest` the map's other starts.
pub fn of(m: &Match, land: &Land, front: Option<&Front>, text: Option<&'static Text>, home: Option<P2>, rest: &[P2]) -> Told {
    let g = m.game();
    let told = told();
    let mut out = Told { hour: fresh(&told, hour(m)), ..Told::default() };
    if let Some(t) = text {
        out.fault = fresh(&told, t.fault.1.iter().map(|s| (*s).to_owned()).collect());
    }
    let Some(drive) = Land::new(g, Foot::Wheels) else { return out };
    let me = home.unwrap_or((0.0, 0.0));
    let s = Scene { g, land, drive, front, half: g.half_extent_milli as f32 / 1000.0, me, mine: land.ways(&[me], None), rest: land.ways(rest, None) };

    out.stops = match text {
        Some(t) => stops(&s, t, home.is_some(), &told),
        None => prizes(&s, home.is_some(), &told),
    };
    if home.is_some() {
        out.note = note(m, &s, &told);
    }
    let mut keep: Vec<String> = vec![out.hour.clone(), out.fault.clone()];
    keep.extend(out.stops.iter().flat_map(|f| [f.what.clone(), f.line.clone()]));
    keep.extend(out.note.iter().flat_map(|n| [n.what.clone(), n.line.clone()]));
    remember(keep);
    if std::env::var_os("FL_INTRO_SHOTS").is_some() {
        eprintln!("{} | {} | {}", m.map_id, out.hour, out.fault);
        for f in &out.stops {
            eprintln!("    {} | {} at {:.0} {:.0}", f.head, f.line, f.at.x, f.at.z);
        }
        if let Some(n) = &out.note {
            eprintln!("    {} | {}", n.head, n.line);
        }
    }
    out
}

/// What a site brings, for its card.
fn chips(g: &Game, o: &Objective) -> Vec<(String, Color32)> {
    let mut out = Vec::new();
    let pay = i64::from(o.income) * 30;
    if pay > 0 {
        out.push((format!("${} a minute", theme::thousands(pay)), theme::hex(0x1f8f4e)));
    }
    if g.vp.on {
        let pts = sites::points(o.kind);
        out.push((format!("{pts} point{}", if pts == 1 { "" } else { "s" }), theme::hex(0x2b6cc4)));
    }
    out
}

fn stops(s: &Scene, t: &'static Text, seated: bool, told: &[Vec<String>]) -> Vec<Stop> {
    let g = s.g;
    let by = |a: &P2, b: &P2| s.far(*a).total_cmp(&s.far(*b));
    let found: Vec<(usize, P2)> = t
        .points
        .iter()
        .enumerate()
        .filter_map(|(k, p)| {
            let at = match p.at {
                At::Near(l) => l.iter().copied().min_by(by),
                At::Own(kind) => g.objectives.iter().filter(|o| o.kind == kind).map(spot).min_by(by),
            };
            Some((k, at?))
        })
        .collect();
    let what = |k: usize| format!("{}:{}", t.map, t.points[k].name);
    // The one not told for longest leads, the prize comes round more often.
    let mut order: Vec<usize> = (0..found.len()).collect();
    order.sort_by_key(|&i| {
        let k = found[i].0;
        let a = ago(told, &what(k));
        (usize::MAX - a - usize::from(k == 0 && a > 1), k)
    });
    let mut two: Vec<usize> = Vec::new();
    for i in order {
        let apart = two.iter().all(|&j| gap(found[i].1, found[j].1) > 36.0);
        if two.len() < 2 && apart {
            two.push(i);
        }
    }
    // As he meets them, coming from his base.
    if seated {
        two.sort_by(|a, b| by(&found[*a].1, &found[*b].1));
    }
    two.into_iter()
        .map(|i| {
            let (k, at) = found[i];
            let p = &t.points[k];
            let site = g.objectives.iter().find(|o| gap(spot(o), at) < 14.0);
            let way = if seated && site.is_none() { s.way(at) } else { Vec::new() };
            Stop {
                what: what(k),
                over: match site {
                    Some(_) if k == 0 => "The prize",
                    Some(_) => "Worth taking",
                    None => "The way",
                },
                head: p.name.to_owned(),
                line: fresh(told, p.say.iter().map(|s| (*s).to_owned()).collect()),
                chips: site.map(|o| chips(g, o)).unwrap_or_default(),
                badge: site.map_or(Badge::Way, |o| Badge::Site(o.kind)),
                at: s.up(at),
                dist: p.dist,
                yaw: seated.then(|| (s.me.0 - at.0).atan2(s.me.1 - at.1).clamp(-1.15, 1.15)),
                way,
            }
        })
        .collect()
}

/// For a map without words of its own: the two best sites of different kinds.
fn prizes(s: &Scene, seated: bool, told: &[Vec<String>]) -> Vec<Stop> {
    let g = s.g;
    let worth = |o: &Objective| {
        let alone = g.objectives.iter().filter(|q| q.kind == o.kind).count() == 1;
        o.income as f32 / 90.0 + sites::points(o.kind) as f32 * 0.2 + if o.kind.material().is_some() { 0.8 } else { 0.0 } + if alone { 0.5 } else { 0.0 } - s.far(spot(o)) / (s.half * 8.0) - 0.7 / ago(told, o.kind.id()) as f32
    };
    let mut all: Vec<&Objective> = g.objectives.iter().collect();
    all.sort_by(|a, b| worth(b).total_cmp(&worth(a)));
    let mut two: Vec<&Objective> = Vec::new();
    for o in all {
        if two.len() < 2 && two.iter().all(|t| t.kind != o.kind) {
            two.push(o);
        }
    }
    two.sort_by(|a, b| s.far(spot(a)).total_cmp(&s.far(spot(b))));
    two.into_iter()
        .map(|o| {
            let does = sites::does(o.kind);
            Stop {
                what: o.kind.id().to_owned(),
                over: "A prize",
                head: format!("The {}", sites::name(o.kind).to_lowercase()),
                line: if does.is_empty() || does.len() > 60 { "Worth a fight.".to_owned() } else { format!("{does}.") },
                chips: chips(g, o),
                badge: Badge::Site(o.kind),
                at: s.up(spot(o)),
                dist: 105.0,
                yaw: seated.then(|| (s.me.0 - spot(o).0).atan2(s.me.1 - spot(o).1).clamp(-1.15, 1.15)),
                way: Vec::new(),
            }
        })
        .collect()
}

/// The player's general, an ally or a rare source: whichever he has not heard
/// about for longest.
fn note(m: &Match, s: &Scene, told: &[Vec<String>]) -> Option<Note> {
    let g = m.game();
    let mut all = Vec::new();
    let p = m.me_player();
    if let (Some(d), Some((likes, there, anywhere))) = (cat::general(&p.general), style(&p.general)) {
        let mut say = Vec::new();
        if let Some((what, at)) = suits(s, &likes) {
            say.push(format!("{what} to the {}.\n{there}", compass(s.me, at)));
        }
        say.push(anywhere.to_owned());
        all.push(Note { what: "general".to_owned(), head: cat::s(d, "name").to_owned(), line: fresh(told, say), badge: face(&p.general) });
    }
    let friends = g.players.iter().enumerate().filter(|(i, q)| *i != m.me && q.team == p.team).filter_map(|(i, q)| Some((i, q, g.starts.get(i)?)));
    if let Some((i, q, at)) = friends.map(|(i, q, a)| (i, q, (a.0 as f32 / 1000.0, a.1 as f32 / 1000.0))).min_by(|a, b| gap(a.2, s.me).total_cmp(&gap(b.2, s.me))) {
        let d = cat::general(&q.general);
        let to = compass(s.me, at);
        let nation = cat::s(cat::faction(q.faction), "short");
        let mut say = vec![format!("Your ally holds the {to}.\nKeep the road open.")];
        if let Some(d) = d {
            say.insert(0, format!("Your ally to the {to}:\n{}, {nation}.", cat::s(d, "title")));
        }
        let head = m.seats.get(i).filter(|s| s.ai.is_none() && !s.name.is_empty()).map(|s| s.name.clone()).or(d.map(|d| cat::s(d, "name").to_owned())).unwrap_or_else(|| cat::faction_name(q.faction).to_owned());
        all.push(Note { what: "ally".to_owned(), head, line: fresh(told, say), badge: face(&q.general) });
    }
    let source = g.objectives.iter().filter(|o| o.kind.material().is_some()).min_by(|a, b| s.far(spot(a)).total_cmp(&s.far(spot(b))));
    if let Some((o, mat)) = source.and_then(|o| Some((o, o.kind.material()?))) {
        let to = compass(s.me, spot(o));
        let place = if o.kind == ObjectiveKind::Mine { "crash site" } else { "chip plant" };
        all.push(Note { what: "source".to_owned(), head: mat.name().to_owned(), line: format!("Your nearest {place} lies to the {to}."), badge: Badge::Site(o.kind) });
    }
    let k = (0..all.len()).max_by_key(|k| (ago(told, &all[*k].what), usize::MAX - k))?;
    Some(all.swap_remove(k))
}

/// Where a general's way of fighting fits this map, seen from this base.
fn suits(s: &Scene, likes: &Likes) -> Option<(&'static str, P2)> {
    match likes {
        Likes::Open => {
            let main = s.land.way(&s.mine, (0.0, 0.0));
            let open = |p: P2| {
                let h: Vec<f32> = (0..8).map(|k| (k as f32 * std::f32::consts::FRAC_PI_4).sin_cos()).map(|(a, b)| s.up((p.0 + a * 34.0, p.1 + b * 34.0)).y).collect();
                let rough = h.iter().fold(f32::MIN, |a, b| a.max(*b)) - h.iter().fold(f32::MAX, |a, b| a.min(*b));
                (4.0 - s.drive.round(p, 44.0)) / 3.0 * 1.6 - rough / 40.0 + (off(&main, p) / 140.0).min(1.0) * 0.35
            };
            let (p, _) = best(s.band(0.0, 62.0).into_iter().step_by(3).filter(|p| s.drive.round(*p, 44.0) < 1.45).map(|p| (p, open(p))))?;
            Some((if off(&main, p) > 45.0 { "An open flank" } else { "Open ground" }, p))
        }
        Likes::Back => {
            // Round the straight way to the middle, as far as that is a way at all.
            let main = s.land.way(&s.mine, (0.0, 0.0));
            let (p, d) = best(s.band(0.0, 40.0).into_iter().step_by(3).filter(|p| s.drive.round(*p, 9.0) < 1.6 && s.far(*p) < s.half * 2.4).map(|p| (p, off(&main, p).min(150.0) - s.far(p) * 0.15)))?;
            (d > 35.0).then_some(("The quiet way round leads", p))
        }
        Likes::High => {
            let above = |p: P2| s.up(p).y - (0..12).map(|k| (k as f32 * std::f32::consts::FRAC_PI_6).sin_cos()).map(|(a, b)| s.up((p.0 + a * 46.0, p.1 + b * 46.0)).y).sum::<f32>() / 12.0;
            let (p, d) = best(s.band(18.0, 74.0).into_iter().filter(|p| s.land.round(*p, 9.0) < 1.5).map(|p| (p, above(p))))?;
            (d > 2.5).then_some(("High ground", p))
        }
        Likes::Houses => {
            let houses: Vec<P2> = s.g.entities.values().filter(|e| e.catalog_id.as_deref().is_some_and(|c| c.starts_with("civ_"))).map(|e| (e.x as f32 / 1000.0, e.z as f32 / 1000.0)).collect();
            let near = |p: P2| houses.iter().filter(|q| gap(p, **q) < 36.0).count() as f32;
            let (p, _) = best(houses.iter().filter(|p| s.far(**p) < s.rest[s.land.cell(**p)] * 1.15).map(|p| (*p, near(*p) - s.far(*p) / 60.0)))?;
            match near(p) {
                9.0.. => Some(("A town", p)),
                4.0.. => Some(("A village", p)),
                _ => None,
            }
        }
        Likes::Narrow => {
            let (p, hard) = best(s.band(0.0, 26.0).into_iter().filter(|p| s.drive.round(*p, 5.0) < 1.8).map(|p| (p, s.drive.round(p, 30.0) - s.far(p) / 400.0)))?;
            (hard > 1.3).then_some(("A narrow place", p))
        }
        Likes::First => {
            let pay = |o: &Objective| o.income as f32 / 90.0 + sites::points(o.kind) as f32 * 0.25 - s.far(spot(o)) / (s.half * 3.0);
            let o = s.g.objectives.iter().filter(|o| s.far(spot(o)) > 60.0).max_by(|a, b| pay(a).total_cmp(&pay(b)))?;
            Some((
                match o.kind {
                    ObjectiveKind::Refinery => "A refinery",
                    ObjectiveKind::Port => "A port",
                    ObjectiveKind::Bank => "The gold",
                    ObjectiveKind::Pad => "A landing pad",
                    ObjectiveKind::Landmark => "A landmark",
                    ObjectiveKind::Mine => "A crash site",
                    ObjectiveKind::Fab => "A chip plant",
                    ObjectiveKind::Derrick => "An oil well",
                    _ => "A prize",
                },
                spot(o),
            ))
        }
    }
}
