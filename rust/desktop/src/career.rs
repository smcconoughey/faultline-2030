//! Career (`src/career.js`): command level, medals, contracts and records
//! kept between matches, plus the per-match tracker that turns kills,
//! captures and promotions into a score. Saved as JSON in the user's data
//! folder. Nothing here touches the simulation.

use crate::{cat, Match};
use faultline_core::career::{level_for_xp, title_for_level, xp_for_level};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Combat,
    Operations,
    Command,
}
impl Group {
    pub fn name(self) -> &'static str {
        match self {
            Group::Combat => "Combat",
            Group::Operations => "Operations",
            Group::Command => "Command",
        }
    }
}

/// The device on the face of a medal.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Emblem {
    Drop,
    Burst,
    Tank,
    Wing,
    Anchor,
    Wall,
    Crosshair,
    Star,
    Wave,
    Derrick,
    Flag,
    Crate,
    Coin,
    Crown,
    Scales,
    Bolt,
    Tower,
    Shield,
    Arrow,
    Flame,
    Sword,
}

pub const GRADES: [&str; 3] = ["Bronze", "Silver", "Gold"];
/// Kills within 4 seconds, and kills by one unit, that earn each grade.
const BURST: [u32; 3] = [6, 12, 20];
const ACE: [u32; 3] = [25, 50, 100];

pub struct Medal {
    pub id: &'static str,
    pub name: &'static str,
    /// What earns it, in general (service record and the in-match toast).
    pub desc: &'static str,
    pub ic: &'static str,
    pub group: Group,
    /// Bronze, silver and gold thresholds; one entry for a single-grade medal.
    pub tiers: &'static [u32],
    /// What a threshold counts.
    pub unit: &'static str,
    /// Ribbon: field colour, stripe colour, stripe layout (0 to 5).
    pub ribbon: (u32, u32, u8),
    pub emblem: Emblem,
}
const fn md(
    id: &'static str,
    name: &'static str,
    desc: &'static str,
    ic: &'static str,
    group: Group,
    tiers: &'static [u32],
    unit: &'static str,
    ribbon: (u32, u32, u8),
    emblem: Emblem,
) -> Medal {
    Medal { id, name, desc, ic, group, tiers, unit, ribbon, emblem }
}
use Emblem as E;
use Group::{Combat, Command, Operations};
pub const MEDALS: &[Medal] = &[
    md("firstblood", "First Blood", "Score the first kill of the match.", "✚", Combat, &[1], "", (0x8c1d1d, 0xe8e2d0, 0), E::Drop),
    md("multikill", "Multi Kill", "Destroy 6, 12 or 20 enemies within 4 seconds.", "✸", Combat, &BURST, "kills within 4 seconds", (0xb5471b, 0xf2c14e, 2), E::Burst),
    md("tankbuster", "Tank Buster", "Destroy 25, 75 or 150 enemy vehicles in one match.", "◎", Combat, &[25, 75, 150], "vehicles destroyed", (0x4b5a2a, 0xd9c98a, 1), E::Tank),
    md("skyguard", "Sky Guard", "Shoot down 10, 30 or 60 aircraft in one match.", "✈", Combat, &[10, 30, 60], "aircraft shot down", (0x2f6fb0, 0xf0f4f8, 3), E::Wing),
    md("seawolf", "Sea Wolf", "Sink 3, 8 or 15 ships in one match.", "⚓", Combat, &[3, 8, 15], "ships sunk", (0x14315c, 0x7fd0ff, 1), E::Anchor),
    md("wrecker", "Wrecking Crew", "Raze 15, 40 or 80 enemy buildings in one match.", "▙", Combat, &[15, 40, 80], "buildings razed", (0x6b4a2b, 0xe07b39, 5), E::Wall),
    md("ace", "Living Legend", "One unit scores 25, 50 or 100 kills.", "✪", Combat, &ACE, "kills by one unit", (0x5b2a86, 0xf2c14e, 0), E::Crosshair),
    md("hero", "Hero of the Line", "Raise 1, 3 or 6 units to Heroic.", "★", Combat, &[1, 3, 6], "units raised to Heroic", (0xa01c2c, 0xf2c14e, 1), E::Star),
    md("beachhead", "Beachhead", "Land 8, 24 or 48 troops from landing craft on another shore.", "≋", Operations, &[8, 24, 48], "troops landed from the sea", (0x1f6f78, 0xe6d3a3, 4), E::Wave),
    md("oilbaron", "Oil Baron", "Capture 4, 8 or 12 sites in one match.", "▲", Operations, &[4, 8, 12], "sites captured", (0x1c1c1c, 0xd9a521, 3), E::Derrick),
    md("prize", "Prize Crew", "Take over 1, 3 or 6 enemy units, ships or buildings.", "⚑", Operations, &[1, 3, 6], "enemy units, ships or buildings taken over", (0x7a1f3d, 0xf0f4f8, 2), E::Flag),
    md("scavenger", "Scavenger", "Open 3, 6 or 10 supply crates in one match.", "▣", Operations, &[3, 6, 10], "supply crates opened", (0x8a6a2f, 0x2b3a23, 1), E::Crate),
    md("tycoon", "Tycoon", "Earn $75,000, $200,000 or $400,000 in one match.", "$", Operations, &[75, 200, 400], "thousand dollars earned", (0x1f5a34, 0xf2c14e, 0), E::Coin),
    md("conqueror", "Conqueror", "Knock 1, 3 or 5 enemy commanders out of the match.", "♛", Operations, &[1, 3, 5], "enemy commanders knocked out", (0x3a2a6b, 0xd94f4f, 5), E::Crown),
    md("trade", "Economy of Force", "Destroy 2, 4 or 8 times the value you lose (at least $10,000 destroyed).", "⚖", Command, &[20, 40, 80], "", (0x2a4d69, 0xc9d1d9, 2), E::Scales),
    md("blitz", "Blitzkrieg", "Win in under 20, 15 or 10 minutes.", "⚡", Command, &[20, 15, 10], "", (0xd0a11e, 0x1c1c1c, 1), E::Bolt),
    md("fortress", "Fortress", "Win without losing a building.", "⛨", Command, &[1], "", (0x4a5560, 0xf0f4f8, 3), E::Tower),
    md("homeguard", "Home Guard", "Win without your headquarters taking a single hit.", "⌂", Command, &[1], "", (0x2e6b3a, 0xf0f4f8, 0), E::Shield),
    md("comeback", "Comeback", "Win after your army fell below 50%, 33% or 20% of the strongest enemy's.", "↑", Command, &[50, 33, 20], "", (0x16324f, 0xe07b39, 4), E::Arrow),
    md("survivor", "Iron Will", "Win after losing your headquarters.", "⚙", Command, &[1], "", (0x33383d, 0xd94f4f, 0), E::Flame),
    md("giantslayer", "Giant Slayer", "Win against a Brutal computer opponent.", "⚔", Command, &[1], "", (0x5a1414, 0xc9d1d9, 5), E::Sword),
];
pub fn medal(id: &str) -> Option<&'static Medal> {
    MEDALS.iter().find(|m| m.id == id)
}
impl Medal {
    pub fn graded(&self) -> bool {
        self.tiers.len() > 1
    }
    /// Thresholds that count down (minutes, percent).
    fn lower(&self) -> bool {
        self.graded() && self.tiers[0] > self.tiers[1]
    }
    /// Grade reached with `have`: 0 none, 1 bronze, 2 silver, 3 gold.
    /// A single-grade medal is 0 or 1.
    pub fn grade(&self, have: u32) -> u8 {
        let low = self.lower();
        self.tiers.iter().take_while(|t| if low { have < **t } else { have >= **t }).count() as u8
    }
    /// "75 vehicles destroyed": what one threshold asks for.
    pub fn goal(&self, v: u32) -> String {
        match self.id {
            "trade" => format!("{} : 1 value destroyed to value lost", v / 10),
            "blitz" => format!("a win in under {v} minutes"),
            "comeback" => format!("a win after falling below {v}% of the strongest enemy army"),
            "tycoon" => format!("${v},000 earned"),
            _ if !self.graded() => self.desc.trim_end_matches('.').to_owned(),
            _ => format!("{v} {}", self.unit),
        }
    }
    /// Colour index of the medal itself: 0 bronze, 1 silver, 2 gold.
    pub fn metal(&self, grade: u8) -> usize {
        if self.graded() {
            usize::from(grade.clamp(1, 3)) - 1
        } else {
            2
        }
    }
    pub fn grade_name(&self, grade: u8) -> &'static str {
        if self.graded() {
            GRADES[usize::from(grade.clamp(1, 3)) - 1]
        } else {
            ""
        }
    }
}

/// A medal as one match earned it.
#[derive(Clone)]
pub struct Earned {
    pub id: &'static str,
    /// 1 bronze, 2 silver, 3 gold; 1 for a single-grade medal.
    pub grade: u8,
    /// The number the grade was measured on.
    pub have: u32,
    /// Times earned in the match, when that can happen more than once.
    pub count: u32,
    /// What was done, with this match's numbers.
    pub cite: String,
    /// Matches this medal was awarded in, this one included.
    pub career: u32,
    /// Best grade before this match (0 never).
    pub best_before: u8,
}

#[derive(Clone, Serialize, Deserialize, Default, Debug)]
#[serde(default)]
pub struct Contract {
    pub id: String,
    pub goal: u32,
    pub arg: Option<String>,
    pub have: u32,
    pub done: bool,
}
struct ContractDef {
    id: &'static str,
    n: &'static [u32],
}
const CON: &[ContractDef] = &[
    ContractDef { id: "kills", n: &[60, 120, 200] },
    ContractDef { id: "veh", n: &[25, 50] },
    ContractDef { id: "inf", n: &[50, 100] },
    ContractDef { id: "air", n: &[8, 15] },
    ContractDef { id: "bld", n: &[12, 25] },
    ContractDef { id: "crates", n: &[3, 6, 10] },
    ContractDef { id: "promo", n: &[15, 30] },
    ContractDef { id: "heroic", n: &[1, 3] },
    ContractDef { id: "derrick", n: &[6, 12] },
    ContractDef { id: "win", n: &[1] },
    ContractDef { id: "wins", n: &[3, 5] },
    ContractDef { id: "winf", n: &[1] },
    ContractDef { id: "winmap", n: &[1] },
    ContractDef { id: "winhard", n: &[1] },
    ContractDef { id: "blitz", n: &[1] },
    ContractDef { id: "fortress", n: &[1] },
];
impl Contract {
    pub fn text(&self) -> String {
        let n = self.goal;
        let a = self.arg.clone().unwrap_or_default();
        match self.id.as_str() {
            "kills" => format!("Destroy {n} enemy units"),
            "veh" => format!("Destroy {n} enemy vehicles"),
            "inf" => format!("Take out {n} enemy infantry"),
            "air" => format!("Shoot down {n} aircraft"),
            "bld" => format!("Raze {n} enemy buildings"),
            "crates" => format!("Open {n} supply crates"),
            "promo" => format!("Promote {n} units in the field"),
            "heroic" if n > 1 => format!("Raise {n} units to Heroic"),
            "heroic" => "Raise a unit to Heroic".into(),
            "derrick" => format!("Capture {n} sites"),
            "win" => "Win a match".into(),
            "wins" => format!("Win {n} matches"),
            "winf" => {
                let name = cat::cat().faction(&a).map_or(a.as_str(), |f| cat::s(f, "name"));
                let the = if name.starts_with("United") || name.ends_with("Front") { "the " } else { "" };
                format!("Win a match as {the}{name}")
            }
            "winmap" => format!("Win on {}", cat::map(&a).map_or(a.as_str(), |m| cat::s(m, "name"))),
            "winhard" => "Beat a Hard or Brutal bot".into(),
            "blitz" => "Win in under 15 minutes".into(),
            "fortress" => "Win without losing a building".into(),
            other => other.into(),
        }
    }
    pub fn xp(&self) -> u64 {
        let n = u64::from(self.goal);
        match self.id.as_str() {
            "kills" => n * 8,
            "veh" => n * 24,
            "inf" => n * 10,
            "air" => n * 60,
            "bld" => n * 50,
            "crates" => n * 150,
            "promo" => n * 35,
            "heroic" => 500 + n * 300,
            "derrick" => n * 70,
            "win" => 600,
            "wins" => n * 400,
            "winf" | "winmap" => 900,
            "winhard" => 1200,
            "blitz" => 1000,
            "fortress" => 1400,
            _ => 0,
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Default, Debug)]
#[serde(default)]
pub struct WinLoss {
    pub w: u32,
    pub l: u32,
    pub fast: u32,
}
#[derive(Clone, Serialize, Deserialize, Default, Debug)]
#[serde(default)]
pub struct Data {
    pub xp: u64,
    pub played: u32,
    pub wins: u32,
    pub losses: u32,
    pub streak: u32,
    pub best_streak: u32,
    pub medals: BTreeMap<String, u32>,
    /// Best grade of each medal (1 bronze .. 3 gold).
    pub medal_best: BTreeMap<String, u8>,
    pub by_f: BTreeMap<String, WinLoss>,
    pub maps: BTreeMap<String, WinLoss>,
    pub totals: BTreeMap<String, u32>,
    pub best: BTreeMap<String, u32>,
    pub contracts: Vec<Contract>,
    /// Matches already counted, newest last, so that playing on from an old
    /// save does not count one twice.
    pub counted: Vec<u64>,
}

pub struct Lv {
    pub lv: u32,
    pub p: f32,
    pub into: u64,
    pub need: u64,
}
pub fn lv_pct(xp: u64) -> Lv {
    let lv = level_for_xp(xp);
    let (a, b) = (xp_for_level(lv), xp_for_level(lv + 1));
    Lv {
        lv,
        p: (xp - a) as f32 / (b - a).max(1) as f32,
        into: xp - a,
        need: b - a,
    }
}
pub fn title(lv: u32) -> &'static str {
    title_for_level(lv)
}
/// "Next: Sergeant at level 4": the next title up.
pub fn next_title(lv: u32) -> String {
    let mut k = lv + 1;
    while title(k) == title(lv) && k < lv + 12 {
        k += 1;
    }
    format!("Next: {} at level {k}", title(k))
}

fn rand(n: usize) -> usize {
    use std::time::{SystemTime, UNIX_EPOCH};
    let t = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
    let x = t.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    ((x >> 33) as usize) % n.max(1)
}

pub struct CareerFile {
    pub d: Data,
    path: Option<PathBuf>,
    /// The tracker of the match in progress.
    pub trk: Option<Tracker>,
    /// What the after-action report shows for the last finished match.
    pub last: Option<Res>,
}

pub fn data_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"));
    #[cfg(all(not(windows), not(target_os = "macos")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
    base.map(|b| b.join("Faultline2030"))
}

/// Write a file so that a crash or power cut leaves either the old or the
/// new contents, never half of one: write a temporary file, flush it to
/// disk, keep the previous version as `<name>.bak`, then rename over.
pub fn write_atomic(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    if path.exists() {
        let _ = std::fs::copy(path, path.with_extension("bak"));
    }
    std::fs::rename(&tmp, path)
}

/// Read a JSON settings file, falling back to its `.bak` copy. A file that
/// exists but can't be read is set aside (`<name>.broken`) instead of being
/// overwritten by the next save.
pub fn read_json<T: serde::de::DeserializeOwned>(path: &std::path::Path) -> Option<T> {
    let parse = |p: &std::path::Path| std::fs::read_to_string(p).ok().and_then(|s| serde_json::from_str::<T>(&s).ok());
    if let Some(v) = parse(path) {
        return Some(v);
    }
    if path.exists() {
        let _ = std::fs::copy(path, path.with_extension("broken"));
    }
    parse(&path.with_extension("bak"))
}

impl CareerFile {
    pub fn load() -> Self {
        let path = data_dir().map(|d| d.join("career.json"));
        let d = path.as_ref().and_then(|p| read_json(p)).unwrap_or_default();
        let mut c = Self {
            d,
            path,
            trk: None,
            last: None,
        };
        c.migrate();
        c.refill();
        c
    }
    pub fn save(&self) {
        if let Some(p) = &self.path {
            if let Ok(s) = serde_json::to_string_pretty(&self.d) {
                let _ = write_atomic(p, s.as_bytes());
            }
        }
    }
    fn refill(&mut self) {
        self.d.contracts.retain(|k| CON.iter().any(|c| c.id == k.id) && !k.done);
        while self.d.contracts.len() < 3 {
            let skip: Vec<String> = self.d.contracts.iter().map(|k| k.id.clone()).collect();
            let pool: Vec<&ContractDef> = CON.iter().filter(|c| !skip.iter().any(|s| s == c.id)).collect();
            let c = pool[rand(pool.len())];
            let goal = c.n[rand(c.n.len())];
            let arg = match c.id {
                "winf" => Some(cat::PLAYABLE[rand(cat::PLAYABLE.len())].key().to_owned()),
                "winmap" => {
                    let small: Vec<_> = cat::open_maps()
                        .into_iter()
                        .filter(|m| m["players"].as_u64().unwrap_or(9) <= 4)
                        .collect();
                    small.get(rand(small.len())).map(|m| cat::s(m, "id").to_owned())
                }
                _ => None,
            };
            self.d.contracts.push(Contract {
                id: c.id.into(),
                goal,
                arg,
                have: 0,
                done: false,
            });
        }
    }
    /// Medals that were renamed or merged keep their counts.
    fn migrate(&mut self) {
        if let Some(n) = self.d.medals.remove("rampage") {
            let e = self.d.medals.entry("multikill".into()).or_default();
            *e = (*e).max(n);
            let b = self.d.medal_best.entry("multikill".into()).or_default();
            *b = (*b).max(2);
        }
        self.d.medals.retain(|k, _| medal(k).is_some());
        self.d.medal_best.retain(|k, _| medal(k).is_some());
    }
    /// Close the match: medals, records, XP and contracts (`T.finish`).
    pub fn finish(&mut self, m: &Match, win: bool, quit: bool) -> Option<Res> {
        let mut trk = self.trk.take()?;
        let g = m.game();
        let me = m.me;
        let pl = &g.players[me];
        let before = self.d.xp;
        let secs = m.seconds();
        let mins = secs / 60.0;
        let foes: Vec<usize> = (0..g.players.len()).filter(|&i| g.players[i].team != pl.team).collect();
        let level = |i: usize| m.seats.get(i).and_then(|s| s.ai);
        let top = foes.iter().map(|&i| level(i).unwrap_or(3)).max().unwrap_or(0);
        let st = m.stats.get(me).cloned().unwrap_or_default();
        let earned = st.earned;
        if win {
            let fk = pl.faction.key().to_owned();
            let map = m.map_id.clone();
            self.bump(&mut trk, "win", 1, None);
            self.bump(&mut trk, "wins", 1, None);
            self.bump(&mut trk, "winf", 1, Some(&fk));
            self.bump(&mut trk, "winmap", 1, Some(&map));
            if top >= 2 {
                self.bump(&mut trk, "winhard", 1, None);
            }
            if mins < 15.0 {
                self.bump(&mut trk, "blitz", 1, None);
            }
            if trk.lost[4] == 0 {
                self.bump(&mut trk, "fortress", 1, None);
            }
        }
        // The weakest moment: my army against the strongest enemy's, after minute 3.
        let mut low: Option<(f64, i64, i64, usize)> = None;
        for j in 18..st.hist.len() {
            let Some((who, theirs)) = foes
                .iter()
                .filter_map(|&i| m.stats.get(i).and_then(|s| s.hist.get(j)).map(|v| (i, *v)))
                .max_by_key(|x| x.1)
            else {
                continue;
            };
            let mine = st.hist[j];
            if theirs >= 3000 && low.is_none_or(|l| mine * l.2 < l.1 * theirs) {
                low = Some(((j as f64 + 1.0) * 10.0, mine, theirs, who));
            }
        }
        let hqs: Vec<&faultline_core::Entity> =
            g.entities.values().filter(|e| e.owner == me && cat::role_of(e) == "hq").collect();
        let cx = Ctx {
            win,
            secs,
            earned,
            names: m.seats.iter().map(|s| s.name.clone()).collect(),
            brutal: foes.iter().filter(|&&i| level(i) == Some(3)).map(|&i| m.seats[i].name.clone()).collect(),
            foes: foes.len() as u32,
            hq_clean: !trk.hq_hit && !hqs.is_empty() && hqs.iter().all(|e| e.hit_at == 0),
            low,
            held: g.objectives.iter().filter(|o| o.owner == Some(me)).count() as u32,
        };
        let mut medals = trk.evaluate(&cx);
        trk.medals = medals.iter().map(|e| e.id.to_owned()).collect();
        let score = trk.score(earned);
        let mult = [0.6, 1.0, 1.4, 1.8][usize::from(top.min(3))];
        let win_xp = if win { (800.0 * mult) as u64 } else { 0 };
        let play_xp = if quit { 0 } else { 150 };
        let con_xp: u64 = self.d.contracts.iter().filter(|c| c.done).map(Contract::xp).sum();
        let med_xp: u64 = medals.iter().map(|e| 100 + 50 * (u64::from(e.grade) - 1)).sum();
        let score_xp = (score as f64 * 0.4).round() as u64;
        let gained = score_xp + win_xp + play_xp + con_xp + med_xp;
        self.d.xp += gained;
        self.d.played += 1;
        self.d.counted.push(m.id);
        let old = self.d.counted.len().saturating_sub(500);
        self.d.counted.drain(..old);
        if win {
            self.d.wins += 1;
            self.d.streak += 1;
            self.d.best_streak = self.d.best_streak.max(self.d.streak);
        } else {
            self.d.losses += 1;
            self.d.streak = 0;
        }
        let bf = self.d.by_f.entry(pl.faction.key().into()).or_default();
        if win {
            bf.w += 1
        } else {
            bf.l += 1
        }
        let mp = self.d.maps.entry(m.map_id.clone()).or_default();
        let mut recs = Vec::new();
        if win {
            mp.w += 1;
            if mp.fast == 0 || (secs as u32) < mp.fast {
                if mp.fast > 0 {
                    recs.push(format!(
                        "Fastest win on {} ({}, was {})",
                        cat::map(&m.map_id).map_or("", |d| cat::s(d, "name")),
                        crate::theme::clock(secs),
                        crate::theme::clock(f64::from(mp.fast))
                    ));
                }
                mp.fast = secs as u32;
            }
        } else {
            mp.l += 1;
        }
        let best_score = self.d.best.entry("score".into()).or_default();
        let new_best = score > *best_score && *best_score > 0;
        if score > *best_score {
            if *best_score > 0 {
                recs.push(format!("Highest score (was {})", crate::theme::thousands(i64::from(*best_score))));
            }
            *best_score = score;
        }
        let best_kills = self.d.best.entry("kills".into()).or_default();
        if trk.kills > *best_kills {
            if *best_kills > 0 {
                recs.push(format!("Most kills in a match (was {})", *best_kills));
            }
            *best_kills = trk.kills;
        }
        for (k, v) in [
            ("kills", trk.kills),
            ("veh", trk.veh),
            ("inf", trk.inf),
            ("air", trk.air),
            ("ship", trk.kc[3]),
            ("bld", trk.bld),
            ("crates", trk.crates),
            ("promo", trk.promo),
            ("heroic", trk.heroic),
            ("derrick", trk.derrick),
            ("landed", trk.landed),
        ] {
            *self.d.totals.entry(k.into()).or_default() += v;
        }
        for e in &mut medals {
            let n = self.d.medals.entry(e.id.into()).or_default();
            *n += 1;
            e.career = *n;
            let b = self.d.medal_best.entry(e.id.into()).or_default();
            e.best_before = *b;
            *b = (*b).max(e.grade);
        }
        let done_c: Vec<(String, u64)> = self
            .d
            .contracts
            .iter()
            .filter(|c| c.done)
            .map(|c| (c.text(), c.xp()))
            .collect();
        self.refill();
        self.save();
        let mut top_units: Vec<TopUnit> = trk
            .units
            .iter()
            .map(|(id, u)| TopUnit {
                id: *id,
                def: u.def.clone(),
                kills: u.kills,
                value: u.value,
                by: u.by,
                alive: g.entities.contains_key(id),
                vet: g.entities.get(id).map_or(0, |e| e.vet),
                lost: u.lost.clone(),
            })
            .collect();
        top_units.sort_by(|a, b| b.value.cmp(&a.value).then(b.kills.cmp(&a.kills)));
        top_units.truncate(4);
        let (dealt, lost) = (trk.kv.iter().sum::<i64>(), trk.lv.iter().sum::<i64>());
        let grade = faultline_core::career::finish_match(
            &mut faultline_core::Career::default(),
            win,
            quit,
            score,
            mins.max(0.0),
            dealt as u32,
            lost as u32,
            top,
            &[],
        )
        .grade;
        // The same three terms the grade is made of.
        let grade_pts = [
            if win { 40.0 } else { 0.0 },
            (f64::from(score) / mins.max(4.0) / 30.0).min(35.0) as f32,
            ((dealt + 1) as f64 / (lost + 1) as f64 * 10.0).min(25.0) as f32,
        ];
        let res = Res {
            win,
            grade,
            grade_pts,
            score,
            new_best,
            gained,
            before,
            after: self.d.xp,
            medals,
            done_c,
            recs,
            top: top_units,
            win_xp,
            play_xp,
            con_xp,
            med_xp,
            score_xp,
            streak: self.d.streak,
            income: earned,
            spent: st.spent,
            held: cx.held,
            sites: g.objectives.len() as u32,
            alive: g.entities.values().filter(|e| e.owner == me && e.kind == faultline_core::EntityKind::Unit).count() as u32,
            trk: trk.clone(),
        };
        self.last = Some(res.clone());
        Some(res)
    }
    fn bump(&mut self, t: &mut Tracker, id: &str, n: u32, arg: Option<&str>) -> Vec<String> {
        if t.base.is_none() {
            t.base = Some(self.d.contracts.clone());
        }
        let mut out = Vec::new();
        for c in &mut self.d.contracts {
            if !c.done && c.id == id && (c.arg.is_none() || c.arg.as_deref() == arg) {
                c.have = (c.have + n).min(c.goal);
                if c.have >= c.goal {
                    c.done = true;
                    out.push(c.text());
                }
            }
        }
        out
    }
    /// Whether match `id` is already in the record.
    pub fn counted(&self, id: u64) -> bool {
        self.d.counted.contains(&id)
    }
    /// What the match in progress has added to each contract, for a save.
    pub fn progress(&self) -> Vec<Contract> {
        let Some(base) = self.trk.as_ref().and_then(|t| t.base.as_ref()) else { return Vec::new() };
        self.d.contracts.iter().zip(base).filter(|(c, b)| c.have > b.have).map(|(c, b)| Contract { have: c.have - b.have, ..c.clone() }).collect()
    }
    /// Leave the match without counting it: it carries on from a save.
    pub fn suspend(&mut self) {
        if let Some(base) = self.trk.take().and_then(|t| t.base) {
            self.d.contracts = base;
        }
        self.last = None;
    }
    /// Carry on a saved match: its tracker, and what it had added to contracts.
    pub fn resume(&mut self, trk: Option<Tracker>, progress: &[Contract]) {
        self.suspend();
        let Some(mut trk) = trk else { return };
        trk.base = Some(self.d.contracts.clone());
        for p in progress {
            if let Some(c) = self.d.contracts.iter_mut().find(|c| c.id == p.id && c.arg == p.arg && c.goal == p.goal) {
                c.have = (c.have + p.have).min(c.goal);
                c.done = c.have >= c.goal;
            }
        }
        self.trk = Some(trk);
    }
    /// Feed one death to the tracker and contracts. Returns announcements.
    pub fn on_kill(&mut self, k: Kill) -> Vec<Announce> {
        let Some(mut trk) = self.trk.take() else {
            return Vec::new();
        };
        let now = k.t;
        let me = trk.me;
        let ci = class_index(k.class);
        let killed = k.by != usize::MAX && k.foe;
        if killed {
            trk.last_by.insert(k.victim, k.by);
            if trk.first_blood.is_none() {
                trk.first_blood = Some(k.by);
                if k.by == me {
                    trk.fb = Some((now, k.def.clone(), k.victim));
                    trk.moment(now, "fb", "First blood".into());
                }
            }
        }
        if k.victim == me && !k.wipe && !(k.by == me) {
            trk.lost[ci] += 1;
            trk.lv[ci] += i64::from(k.cost);
            if let Some(d) = &k.def {
                *trk.ld.entry(d.clone()).or_default() += 1;
            }
            if killed {
                let v = trk.vs.entry(k.by).or_default();
                v.lost += 1;
                v.lost_v += i64::from(k.cost);
            }
            if let Some(u) = trk.units.get_mut(&k.id) {
                u.lost = Some((now, k.shooter.as_ref().map(|s| s.1.clone()), k.by));
            }
        }
        let mut done = Vec::new();
        if k.by == me && killed {
            trk.kc[ci] += 1;
            trk.kv[ci] += i64::from(k.cost);
            if let Some(d) = &k.def {
                *trk.kd.entry(d.clone()).or_default() += 1;
            }
            let v = trk.vs.entry(k.victim).or_default();
            v.killed += 1;
            v.value += i64::from(k.cost);
            if k.building {
                trk.bld += 1;
                trk.hq_k += u32::from(k.hq);
                trk.value += i64::from(k.cost) * 3 / 2;
                done.extend(self.bump(&mut trk, "bld", 1, None));
            } else {
                trk.kills += 1;
                trk.value += i64::from(k.cost);
                done.extend(self.bump(&mut trk, "kills", 1, None));
                let foot = k.shooter.as_ref().is_some_and(|s| cat::cat().unit(&s.1).is_some_and(|d| cat::s(d, "armor") == "inf"));
                match k.class {
                    'v' => {
                        trk.veh += 1;
                        trk.veh_by_inf += u32::from(foot);
                        done.extend(self.bump(&mut trk, "veh", 1, None));
                    }
                    'i' => {
                        trk.inf += 1;
                        done.extend(self.bump(&mut trk, "inf", 1, None));
                    }
                    'a' => {
                        trk.air += 1;
                        done.extend(self.bump(&mut trk, "air", 1, None));
                    }
                    _ => {}
                }
            }
            if let Some((sid, sdef)) = k.shooter.clone() {
                let u = trk.units.entry(sid).or_insert(UnitRec { def: sdef, kills: 0, value: 0, by: [0; 5], lost: None });
                u.by[ci] += 1;
                u.value += i64::from(k.cost);
                if !k.building {
                    u.kills += 1;
                }
                trk.ace = trk.ace.max(u.kills);
            }
            if !k.building {
                trk.recent.push((now, k.shooter.as_ref().map(|s| s.0)));
                trk.recent.retain(|r| now - r.0 <= 4.0);
                let n = trk.recent.len() as u32;
                if n == BURST[0] {
                    trk.bursts += 1;
                }
                if n > trk.best {
                    trk.best = n;
                    trk.best_at = now;
                    // Whoever shot most of the burst.
                    let mut tally: BTreeMap<u32, u32> = BTreeMap::new();
                    for id in trk.recent.iter().filter_map(|r| r.1) {
                        *tally.entry(id).or_default() += 1;
                    }
                    trk.best_by = tally.into_iter().max_by_key(|x| x.1).map(|x| (x.0, x.1));
                }
                if BURST.contains(&n) {
                    let who = k.shooter.as_ref().map_or(String::new(), |s| format!(", {}", unit_label(s.0, &s.1)));
                    trk.moment(now, "multi", format!("{n} kills within 4 seconds{who}"));
                }
            }
        }
        if k.victim == me && k.hq && !k.wipe {
            trk.hq_hit = true;
            if k.last_hq {
                trk.lost_hq = true;
                trk.lost_hq_at = now;
            }
            trk.moment(now, "hq", "Headquarters lost".into());
        }
        let mut out = trk.check(now);
        if BURST.contains(&(trk.recent.len() as u32)) && k.by == me && killed && !k.building {
            out.push(Announce::Multi(trk.recent.len() as u32));
        }
        out.extend(done.into_iter().map(Announce::Contract));
        self.trk = Some(trk);
        out
    }
    /// One of my units reached rank `vet`.
    pub fn on_promo(&mut self, vet: u8, now: f64) -> Vec<Announce> {
        let Some(mut trk) = self.trk.take() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        trk.promo += 1;
        out.extend(self.bump(&mut trk, "promo", 1, None).into_iter().map(Announce::Contract));
        if vet == 3 {
            trk.heroic += 1;
            out.extend(self.bump(&mut trk, "heroic", 1, None).into_iter().map(Announce::Contract));
        }
        out.extend(trk.check(now));
        self.trk = Some(trk);
        out
    }
    /// I opened a supply crate.
    pub fn on_crate(&mut self, now: f64) -> Vec<Announce> {
        let Some(mut trk) = self.trk.take() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        trk.crates += 1;
        trk.moment(now, "crate", "Supply crate opened".into());
        out.extend(self.bump(&mut trk, "crates", 1, None).into_iter().map(Announce::Contract));
        out.extend(trk.check(now));
        self.trk = Some(trk);
        out
    }
    pub fn on_capture(&mut self, owner: usize, now: f64) -> Vec<Announce> {
        let Some(mut trk) = self.trk.take() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        if owner == trk.me {
            trk.derrick += 1;
            out.extend(self.bump(&mut trk, "derrick", 1, None).into_iter().map(Announce::Contract));
            out.extend(trk.check(now));
        }
        self.trk = Some(trk);
        out
    }
    /// Everything else the report counts.
    pub fn on_feed(&mut self, f: Feed) -> Vec<Announce> {
        let Some(trk) = self.trk.as_mut() else {
            return Vec::new();
        };
        let mut now = None;
        match f {
            Feed::Out { owner, name, foe, t } => {
                let by = trk.last_by.get(&owner).copied();
                if trk.out.insert(owner, (t, by)).is_none() && owner != trk.me {
                    if foe && by == Some(trk.me) {
                        trk.elims += 1;
                        trk.moment(t, "out", format!("{name} knocked out by you"));
                    } else {
                        trk.moment(t, "out", format!("{name} knocked out"));
                    }
                    now = Some(t);
                }
            }
            Feed::Aboard { id, x, z } => {
                trk.aboard.insert(id, (x, z));
            }
            Feed::Ashore { id, x, z, t } => {
                if let Some((ax, az)) = trk.aboard.remove(&id) {
                    if f64::from(x - ax).hypot(f64::from(z - az)) >= LANDING_MIN {
                        trk.landed += 1;
                        if trk.landings == 0 || t - trk.land_at > 20.0 {
                            trk.landings += 1;
                            if trk.landings == 1 {
                                trk.land_first = t;
                            }
                            trk.moment(t, "land", "Troops put ashore from landing craft".into());
                        }
                        trk.land_at = t;
                        now = Some(t);
                    }
                }
            }
            Feed::Taken { name, t } => {
                trk.moment(t, "take", format!("{name} taken over"));
                trk.taken.push(name);
                now = Some(t);
            }
            Feed::Heroic { id, def, t } => {
                trk.moment(t, "hero", format!("{} reached Heroic", unit_label(id, &def)));
                trk.heroes.push((id, def));
            }
            Feed::Built => trk.made_b += 1,
            Feed::Cash { oil, amount } => {
                if oil {
                    trk.cash_oil += i64::from(amount)
                } else {
                    trk.cash_other += i64::from(amount)
                }
            }
        }
        now.map_or_else(Vec::new, |t| trk.check(t))
    }
}

/// Boarding and landing points closer than this are a ferry trip along the
/// same shore, not a landing (milli-units).
const LANDING_MIN: f64 = 40_000.0;

/// Record what the after-action report counts from one simulation event.
pub fn observe(m: &mut Match, ev: &faultline_core::GameEvent) {
    use faultline_core::GameEvent as Ev;
    if m.quiet || m.spectate {
        return;
    }
    let me = m.me;
    let t = m.seconds();
    let g = m.src.game();
    let team = |p: usize| g.players.get(p).map(|x| x.team);
    let naval = |d: &serde_json::Value| !(d["naval"].is_null() || d["naval"] == false);
    let on_ship = |id: &u32, carrier: &u32| {
        g.entities.get(id).filter(|e| e.owner == me).and_then(|e| {
            g.entities.get(carrier).filter(|c| cat::def_of(c).is_some_and(naval)).map(|c| (e, c))
        })
    };
    match ev {
        Ev::EntityDestroyed { id, owner, building, catalog_id, by, .. } => {
            let def = catalog_id.as_deref().and_then(|c| if *building { cat::cat().building(c) } else { cat::cat().unit(c) });
            let kill = Kill {
                id: *id,
                victim: *owner,
                by: by.map_or(usize::MAX, |b| b.0),
                foe: by.is_some_and(|b| team(b.0) != team(*owner)),
                wipe: by.is_none() && g.players.get(*owner).is_some_and(|p| p.defeated),
                building: *building,
                hq: def.is_some_and(|d| cat::s(d, "role") == "hq"),
                last_hq: def.is_some_and(|d| cat::s(d, "role") == "hq") && g.headquarters(*owner).next().is_none(),
                cost: def.map_or(0, |d| cat::n(d, "cost") as i32),
                class: def.map_or('v', |d| {
                    if *building {
                        'b'
                    } else if cat::s(d, "armor") == "inf" {
                        'i'
                    } else if d["fly"].as_bool() == Some(true) || cat::s(d, "armor") == "air" {
                        'a'
                    } else if naval(d) {
                        's'
                    } else {
                        'v'
                    }
                }),
                def: catalog_id.clone().filter(|c| !c.starts_with("civ_")),
                shooter: by.and_then(|(_, sid)| g.entities.get(&sid).and_then(|e| e.catalog_id.clone()).map(|c| (sid, c))),
                t,
            };
            m.kills.push(kill);
        }
        Ev::Promoted { id, owner, vet: 3, catalog_id: Some(def), .. } if *owner == me => {
            m.feed.push(Feed::Heroic { id: *id, def: def.clone(), t });
        }
        Ev::Defeated { owner } => {
            let name = m.seats.get(*owner).map_or(String::new(), |s| s.name.clone());
            m.feed.push(Feed::Out { owner: *owner, name, foe: team(*owner) != team(me), t });
        }
        Ev::Entered { id, carrier } => {
            if let Some((_, c)) = on_ship(id, carrier) {
                m.feed.push(Feed::Aboard { id: *id, x: c.x, z: c.z });
            }
        }
        Ev::Exited { id, carrier } => {
            if let Some((e, _)) = on_ship(id, carrier) {
                m.feed.push(Feed::Ashore { id: *id, x: e.x, z: e.z, t });
            }
        }
        Ev::Defected { id, to, .. } | Ev::Boarded { id, to, .. } | Ev::BuildingTurned { id, to, .. } if *to == me => {
            let name = g.entities.get(id).and_then(cat::def_of).map_or("Unit", |d| cat::s(d, "name")).to_owned();
            m.feed.push(Feed::Taken { name, t });
        }
        Ev::Built { owner, .. } if *owner == me => m.feed.push(Feed::Built),
        Ev::Cash { owner, at, amount } if *owner == me => {
            let oil = g.objectives.iter().any(|o| (o.x, o.z) == *at);
            m.feed.push(Feed::Cash { oil, amount: *amount });
        }
        _ => {}
    }
}

/// One death, as the tracker sees it.
pub struct Kill {
    /// The entity that died.
    pub id: u32,
    pub victim: usize,
    pub by: usize,
    /// Killed by another team's fire.
    pub foe: bool,
    /// Removed with its defeated owner, not shot.
    pub wipe: bool,
    pub building: bool,
    pub hq: bool,
    /// A headquarters, and its owner has no other.
    pub last_hq: bool,
    pub cost: i32,
    /// 'i' infantry, 'v' vehicle, 'a' aircraft, 's' ship, 'b' building.
    pub class: char,
    pub def: Option<String>,
    pub shooter: Option<(u32, String)>,
    /// Match time in seconds.
    pub t: f64,
}
pub const CLASSES: [&str; 5] = ["Infantry", "Vehicles", "Aircraft", "Ships", "Buildings"];
pub fn class_index(c: char) -> usize {
    match c {
        'i' => 0,
        'a' => 2,
        's' => 3,
        'b' => 4,
        _ => 1,
    }
}
/// The class of a catalog id, as `CLASSES` orders them.
pub fn class_of(def: &str) -> usize {
    match cat::cat().unit(def) {
        None => 4,
        Some(d) if cat::s(d, "armor") == "inf" => 0,
        Some(d) if d["fly"].as_bool() == Some(true) || cat::s(d, "armor") == "air" => 2,
        Some(d) if !(d["naval"].is_null() || d["naval"] == false) => 3,
        Some(_) => 1,
    }
}
pub fn def_name(def: &str) -> &'static str {
    cat::cat().unit(def).or_else(|| cat::cat().building(def)).map_or("Unit", |d| cat::s(d, "name"))
}
/// Arleigh Burke “Rourke”
pub fn unit_label(id: u32, def: &str) -> String {
    if cat::cat().unit(def).is_some() {
        format!("{} “{}”", def_name(def), callsign(id))
    } else {
        def_name(def).to_owned()
    }
}
/// What the tracker is told besides deaths.
pub enum Feed {
    /// A commander was knocked out.
    Out { owner: usize, name: String, foe: bool, t: f64 },
    /// One of my units boarded a ship there.
    Aboard { id: u32, x: i32, z: i32 },
    /// One of my units left a ship there.
    Ashore { id: u32, x: i32, z: i32, t: f64 },
    /// An enemy unit, ship or building came over to me.
    Taken { name: String, t: f64 },
    Heroic { id: u32, def: String, t: f64 },
    /// I finished a building.
    Built,
    /// Money gathered: from a derrick, or hauled and earned elsewhere.
    Cash { oil: bool, amount: i32 },
}
pub enum Announce {
    /// Medal id and grade (1 to 3).
    Medal(String, u8),
    Contract(String),
    Multi(u32),
}

#[derive(Clone, Serialize, Deserialize)]
pub struct UnitRec {
    pub def: String,
    pub kills: u32,
    pub value: i64,
    /// Destroyed by class, as `CLASSES` orders them.
    pub by: [u32; 5],
    /// When it died, what killed it, and whose that was.
    pub lost: Option<(f64, Option<String>, usize)>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Moment {
    pub t: f64,
    pub k: Cow<'static, str>,
    pub text: String,
}
/// Me against one other commander.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Vs {
    /// Their units and buildings I destroyed, and what those cost.
    pub killed: u32,
    pub value: i64,
    /// Mine they destroyed.
    pub lost: u32,
    pub lost_v: i64,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Tracker {
    pub me: usize,
    /// Contracts as they stood before this match, to undo what it added when
    /// the match is left to be carried on later.
    #[serde(skip)]
    base: Option<Vec<Contract>>,
    pub kills: u32,
    pub veh: u32,
    pub inf: u32,
    pub air: u32,
    pub bld: u32,
    /// Score value of what I destroyed (buildings count half again).
    pub value: i64,
    pub crates: u32,
    pub promo: u32,
    pub heroic: u32,
    pub derrick: u32,
    /// Destroyed and lost by class (`CLASSES`): counts and catalog cost.
    pub kc: [u32; 5],
    pub kv: [i64; 5],
    pub lost: [u32; 5],
    pub lv: [i64; 5],
    /// The same by catalog id.
    pub kd: BTreeMap<String, u32>,
    pub ld: BTreeMap<String, u32>,
    pub vs: BTreeMap<usize, Vs>,
    /// Commanders knocked out: when, and whose fire last hit them.
    pub out: BTreeMap<usize, (f64, Option<usize>)>,
    last_by: BTreeMap<usize, usize>,
    pub elims: u32,
    pub recent: Vec<(f64, Option<u32>)>,
    /// Most kills within 4 seconds, when, and the unit that shot most of them.
    pub best: u32,
    pub best_at: f64,
    pub best_by: Option<(u32, u32)>,
    pub bursts: u32,
    pub units: BTreeMap<u32, UnitRec>,
    /// Most kills by one unit.
    pub ace: u32,
    pub heroes: Vec<(u32, String)>,
    pub veh_by_inf: u32,
    pub hq_k: u32,
    pub medals: Vec<String>,
    live: BTreeMap<String, u8>,
    /// One of the headquarters fell.
    hq_hit: bool,
    /// The last one fell.
    pub lost_hq: bool,
    pub lost_hq_at: f64,
    pub first_blood: Option<usize>,
    fb: Option<(f64, Option<String>, usize)>,
    /// Troops put ashore from landing craft, in how many landings.
    pub landed: u32,
    pub landings: u32,
    land_first: f64,
    land_at: f64,
    aboard: BTreeMap<u32, (i32, i32)>,
    pub taken: Vec<String>,
    pub made_b: u32,
    pub cash_oil: i64,
    pub cash_other: i64,
    pub moments: Vec<Moment>,
}
/// What `evaluate` needs to know about the finished match.
struct Ctx {
    win: bool,
    secs: f64,
    earned: i64,
    names: Vec<String>,
    brutal: Vec<String>,
    foes: u32,
    hq_clean: bool,
    /// Weakest moment: time, my army value, the strongest enemy's, who.
    low: Option<(f64, i64, i64, usize)>,
    held: u32,
}
fn dollars(v: i64) -> String {
    format!("${}", crate::theme::thousands(v))
}
pub fn plural(n: u32, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}
impl Tracker {
    pub fn new(me: usize) -> Self {
        Self {
            me,
            base: None,
            kills: 0,
            veh: 0,
            inf: 0,
            air: 0,
            bld: 0,
            value: 0,
            crates: 0,
            promo: 0,
            heroic: 0,
            derrick: 0,
            kc: [0; 5],
            kv: [0; 5],
            lost: [0; 5],
            lv: [0; 5],
            kd: BTreeMap::new(),
            ld: BTreeMap::new(),
            vs: BTreeMap::new(),
            out: BTreeMap::new(),
            last_by: BTreeMap::new(),
            elims: 0,
            recent: Vec::new(),
            best: 0,
            best_at: 0.0,
            best_by: None,
            bursts: 0,
            units: BTreeMap::new(),
            ace: 0,
            heroes: Vec::new(),
            veh_by_inf: 0,
            hq_k: 0,
            medals: Vec::new(),
            live: BTreeMap::new(),
            hq_hit: false,
            lost_hq: false,
            lost_hq_at: 0.0,
            first_blood: None,
            fb: None,
            landed: 0,
            landings: 0,
            land_first: 0.0,
            land_at: 0.0,
            aboard: BTreeMap::new(),
            taken: Vec::new(),
            made_b: 0,
            cash_oil: 0,
            cash_other: 0,
            moments: Vec::new(),
        }
    }
    fn moment(&mut self, t: f64, k: &'static str, text: String) {
        if self.moments.len() < 200 {
            self.moments.push(Moment { t, k: k.into(), text });
        }
    }
    /// What each medal that can be earned mid-match is measured on.
    fn counted(&self) -> [(&'static str, u32); 12] {
        [
            ("firstblood", u32::from(self.first_blood == Some(self.me))),
            ("multikill", self.best),
            ("tankbuster", self.kc[1]),
            ("skyguard", self.kc[2]),
            ("seawolf", self.kc[3]),
            ("wrecker", self.kc[4]),
            ("ace", self.ace),
            ("hero", self.heroic),
            ("beachhead", self.landed),
            ("oilbaron", self.derrick),
            ("prize", self.taken.len() as u32),
            ("scavenger", self.crates),
        ]
    }
    /// Medals and grades reached since the last look.
    fn check(&mut self, now: f64) -> Vec<Announce> {
        let mut out = Vec::new();
        for (id, have) in self.counted().into_iter().chain([("conqueror", self.elims)]) {
            let Some(md) = medal(id) else { continue };
            let g = md.grade(have);
            if g > self.live.get(md.id).copied().unwrap_or(0) {
                self.live.insert(md.id.to_owned(), g);
                out.push(Announce::Medal(md.id.into(), g));
                // The others have a marker of their own on the timeline.
                if matches!(id, "tankbuster" | "skyguard" | "seawolf" | "wrecker" | "ace" | "oilbaron") {
                    let grade = md.grade_name(g);
                    self.moment(now, "medal", format!("{}, {grade}: {}", md.name, md.goal(md.tiers[usize::from(g) - 1])));
                }
            }
        }
        out
    }
    /// The medals this match earned, each with what was done for it.
    fn evaluate(&self, c: &Ctx) -> Vec<Earned> {
        let clock = crate::theme::clock;
        let name = |p: usize| c.names.get(p).cloned().unwrap_or_else(|| format!("Player {}", p + 1));
        // The unit with the most kills of one class.
        let best_of = |ci: usize| self.units.iter().max_by_key(|(_, u)| u.by[ci]).filter(|(_, u)| u.by[ci] > 1);
        let top_kind = |ci: usize| {
            self.kd
                .iter()
                .filter(|(d, _)| class_of(d) == ci)
                .max_by_key(|x| *x.1)
                .map_or(String::new(), |(d, n)| format!(" Most often: {} ({n}).", def_name(d)))
        };
        let one_unit = |ci: usize| best_of(ci).map_or(String::new(), |(id, u)| format!("; {} by one {}", u.by[ci], unit_label(*id, &u.def)));
        let list = |v: Vec<String>| match v.len() {
            0..=3 => v.join(", "),
            n => format!("{} and {} more", v[..3].join(", "), n - 3),
        };
        let mut out = Vec::new();
        let mut give = |id: &'static str, have: u32, count: u32, cite: String| {
            let Some(md) = medal(id) else { return };
            let grade = md.grade(have);
            if grade > 0 {
                out.push(Earned { id: md.id, grade, have, count, cite, career: 0, best_before: 0 });
            }
        };
        let have: BTreeMap<&str, u32> = self.counted().into_iter().collect();
        if let Some((t, def, victim)) = &self.fb {
            let what = def.as_deref().map_or("a unit".to_owned(), |d| format!("a {}", def_name(d)));
            give("firstblood", 1, 1, format!("Scored the first kill of the match at {}: {what} of {}.", clock(*t), name(*victim)));
        }
        let by = self
            .best_by
            .and_then(|(id, n)| self.units.get(&id).map(|u| format!(", {n} of them by {}", unit_label(id, &u.def))))
            .unwrap_or_default();
        let more = if self.bursts > 1 { format!(" {} separate bursts of {} or more.", self.bursts, BURST[0]) } else { String::new() };
        give("multikill", self.best, self.bursts, format!("{} kills within 4 seconds at {}{by}.{more}", self.best, clock(self.best_at)));
        let foot = if self.veh_by_inf > 0 { format!(", {} of them with infantry", self.veh_by_inf) } else { String::new() };
        give("tankbuster", have["tankbuster"], 1, format!("Destroyed {} enemy vehicles{foot}.{}", self.kc[1], top_kind(1)));
        give("skyguard", have["skyguard"], 1, format!("Shot down {} aircraft{}.{}", self.kc[2], one_unit(2), top_kind(2)));
        give("seawolf", have["seawolf"], 1, format!("Sank {} ships{}.{}", self.kc[3], one_unit(3), top_kind(3)));
        let hqs = if self.hq_k > 0 { format!(", {} among them", plural(self.hq_k, "headquarters", "headquarters")) } else { String::new() };
        give("wrecker", have["wrecker"], 1, format!("Razed {} enemy buildings{hqs}.{}", self.kc[4], top_kind(4)));
        if let Some((id, u)) = self.units.iter().max_by_key(|(_, u)| u.kills) {
            let n = self.units.values().filter(|u| u.kills >= ACE[0]).count() as u32;
            let others = if n > 1 { format!(" {n} units passed {} kills.", ACE[0]) } else { String::new() };
            give("ace", u.kills, n, format!("{} scored {} kills.{others}", unit_label(*id, &u.def), u.kills));
        }
        let heroes = list(self.heroes.iter().map(|(id, d)| unit_label(*id, d)).collect());
        give("hero", self.heroic, 1, format!("{} reached Heroic, the highest rank: {heroes}.", plural(self.heroic, "unit", "units")));
        give(
            "beachhead",
            self.landed,
            1,
            format!(
                "Put {} ashore from landing craft in {}, the first at {}.",
                plural(self.landed, "unit", "units"),
                plural(self.landings, "landing", "landings"),
                clock(self.land_first)
            ),
        );
        give("oilbaron", self.derrick, 1, format!("Captured {}; {} held at the end.", plural(self.derrick, "site", "sites"), c.held));
        give("prize", self.taken.len() as u32, 1, format!("Took over {}: {}.", plural(self.taken.len() as u32, "enemy asset", "enemy assets"), list(self.taken.clone())));
        give("scavenger", self.crates, 1, format!("Opened {}.", plural(self.crates, "supply crate", "supply crates")));
        let oil = if self.cash_oil > 0 { format!(", {} of it from captured sites", dollars(self.cash_oil)) } else { String::new() };
        give("tycoon", (c.earned / 1000) as u32, 1, format!("Earned {} over the match{oil}.", dollars(c.earned)));
        let mut outs: Vec<(f64, usize)> = self.out.iter().filter(|(_, v)| v.1 == Some(self.me)).map(|(p, v)| (v.0, *p)).collect();
        outs.sort_by(|a, b| a.0.total_cmp(&b.0));
        give(
            "conqueror",
            self.elims,
            1,
            format!(
                "Knocked out {} of {}: {}.",
                self.elims,
                plural(c.foes, "opponent", "opponents"),
                list(outs.iter().filter(|o| o.1 != self.me).map(|(t, p)| format!("{} ({})", name(*p), clock(*t))).collect())
            ),
        );
        let (dealt, lost) = (self.kv.iter().sum::<i64>(), self.lv.iter().sum::<i64>());
        if dealt >= 10_000 {
            let ratio = dealt as f64 / lost.max(1) as f64;
            let cite = if lost == 0 {
                format!("Destroyed {} of enemy forces and lost nothing.", dollars(dealt))
            } else {
                format!("Destroyed {} of enemy forces for {} lost: {ratio:.1} to 1.", dollars(dealt), dollars(lost))
            };
            give("trade", (ratio * 10.0).min(9999.0) as u32, 1, cite);
        }
        if c.win {
            give("blitz", (c.secs / 60.0) as u32, 1, format!("Won in {}.", clock(c.secs)));
            if self.lost[4] == 0 {
                give("fortress", 1, 1, format!("Won without losing a single building; {} built.", self.made_b));
            }
            if c.hq_clean {
                give("homeguard", 1, 1, "Won without the headquarters taking a single hit.".into());
            }
            if let Some((t, mine, theirs, who)) = c.low {
                let pct = (mine * 100 / theirs.max(1)) as u32;
                give(
                    "comeback",
                    pct,
                    1,
                    format!("At {} your army was worth {} against {} for {}: {pct}%. You won.", clock(t), dollars(mine), dollars(theirs), name(who)),
                );
            }
            if self.lost_hq {
                give("survivor", 1, 1, format!("Lost the headquarters at {} and still won.", clock(self.lost_hq_at)));
            }
            let n = c.brutal.len() as u32;
            if n > 0 {
                give("giantslayer", 1, n, format!("Beat {}: {}.", plural(n, "Brutal computer opponent", "Brutal computer opponents"), list(c.brutal.clone())));
            }
        }
        out
    }
    /// Score, and the three things it is made of: destruction, economy, field.
    pub fn score_parts(&self, earned: i64) -> [f64; 3] {
        [
            self.value as f64 * 0.1,
            earned as f64 * 0.02,
            f64::from(self.crates) * 150.0 + f64::from(self.promo) * 40.0 + f64::from(self.heroic) * 250.0 + f64::from(self.derrick) * 60.0,
        ]
    }
    pub fn score(&self, earned: i64) -> u32 {
        self.score_parts(earned).iter().sum::<f64>().round() as u32
    }
}

#[derive(Clone)]
pub struct TopUnit {
    pub id: u32,
    pub def: String,
    pub kills: u32,
    pub value: i64,
    pub by: [u32; 5],
    pub alive: bool,
    /// Rank at the end (0 to 3), when it lived.
    pub vet: u8,
    pub lost: Option<(f64, Option<String>, usize)>,
}
#[derive(Clone)]
pub struct Res {
    pub win: bool,
    pub grade: char,
    /// Grade points: victory (40), score per minute (35), value traded (25).
    pub grade_pts: [f32; 3],
    pub score: u32,
    pub new_best: bool,
    pub gained: u64,
    pub before: u64,
    pub after: u64,
    pub medals: Vec<Earned>,
    pub done_c: Vec<(String, u64)>,
    pub recs: Vec<String>,
    pub top: Vec<TopUnit>,
    pub win_xp: u64,
    pub play_xp: u64,
    pub con_xp: u64,
    pub med_xp: u64,
    pub score_xp: u64,
    pub streak: u32,
    pub income: i64,
    pub spent: i64,
    /// Derricks held at the end, of how many on the map.
    pub held: u32,
    pub sites: u32,
    /// My units on the field at the end.
    pub alive: u32,
    pub trk: Tracker,
}

/// Callsigns for veterans: the same unit gets the same name everywhere.
pub fn callsign(id: u32) -> &'static str {
    const NAMES: [&str; 40] = [
        "Hale", "Okafor", "Reyes", "Kowalski", "Nakamura", "Brennan", "Volkov", "Ashby", "Duarte", "Lindqvist",
        "Mercer", "Haddad", "Quinn", "Sato", "Ferreira", "Kade", "Morrow", "Petrov", "Calloway", "Ibarra", "Wren",
        "Novak", "Achebe", "Strand", "Vance", "Takeda", "Rourke", "Mbeki", "Harlan", "Sorensen", "Castillo",
        "Draven", "Ito", "Kessler", "Abara", "Lowe", "Marek", "Santos", "Thorne", "Yilmaz",
    ];
    NAMES[(id.wrapping_mul(2_654_435_761) as usize) % NAMES.len()]
}
