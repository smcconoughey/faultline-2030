//! Career (`src/career.js`): command level, medals, contracts and records
//! kept between matches, plus the per-match tracker that turns kills,
//! captures and promotions into a score. Saved as JSON in the user's data
//! folder. Nothing here touches the simulation.

use crate::{cat, Match};
use faultline_core::career::{level_for_xp, title_for_level, xp_for_level};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

pub struct Medal {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub ic: &'static str,
}
pub const MEDALS: &[Medal] = &[
    Medal { id: "firstblood", name: "First Blood", desc: "Score the first kill of the match.", ic: "✚" },
    Medal { id: "multikill", name: "Multi Kill", desc: "Destroy 6 enemies within 4 seconds.", ic: "✸" },
    Medal { id: "rampage", name: "Rampage", desc: "Destroy 12 enemies within 4 seconds.", ic: "✹" },
    Medal { id: "tankbuster", name: "Tank Buster", desc: "Destroy 20 enemy vehicles in one match.", ic: "◎" },
    Medal { id: "skyguard", name: "Sky Guard", desc: "Shoot down 8 aircraft in one match.", ic: "✈" },
    Medal { id: "wrecker", name: "Wrecking Crew", desc: "Raze 12 enemy buildings in one match.", ic: "▙" },
    Medal { id: "hero", name: "Hero of the Line", desc: "Raise a unit to Heroic.", ic: "★" },
    Medal { id: "ace", name: "Living Legend", desc: "One unit scores 25 kills.", ic: "✪" },
    Medal { id: "scavenger", name: "Scavenger", desc: "Open 3 supply crates in one match.", ic: "▣" },
    Medal { id: "tycoon", name: "Tycoon", desc: "Earn $40,000 in one match.", ic: "$" },
    Medal { id: "fortress", name: "Fortress", desc: "Win without losing a building.", ic: "⛨" },
    Medal { id: "blitz", name: "Blitzkrieg", desc: "Win in under 12 minutes.", ic: "⚡" },
    Medal { id: "giantslayer", name: "Giant Slayer", desc: "Win against a Brutal bot.", ic: "⚔" },
    Medal { id: "survivor", name: "Iron Will", desc: "Win after losing your headquarters.", ic: "⚙" },
];
pub fn medal(id: &str) -> Option<&'static Medal> {
    MEDALS.iter().find(|m| m.id == id)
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
            "derrick" => format!("Capture {n} oil derricks"),
            "win" => "Win a match".into(),
            "wins" => format!("Win {n} matches"),
            "winf" => format!(
                "Win a match as the {}",
                cat::cat().faction(&a).map_or(a.as_str(), |f| cat::s(f, "name"))
            ),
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
    pub by_f: BTreeMap<String, WinLoss>,
    pub maps: BTreeMap<String, WinLoss>,
    pub totals: BTreeMap<String, u32>,
    pub best: BTreeMap<String, u32>,
    pub contracts: Vec<Contract>,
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
/// "Sergeant at level 4": the next title up.
pub fn next_title(lv: u32) -> String {
    let mut k = lv + 1;
    while title(k) == title(lv) && k < lv + 12 {
        k += 1;
    }
    format!("{} at level {k}", title(k))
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
                    let small: Vec<_> = cat::maps()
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
    /// Close the match: medals, records, XP and contracts (`T.finish`).
    pub fn finish(&mut self, m: &Match, win: bool, quit: bool) -> Option<Res> {
        let mut trk = self.trk.take()?;
        let g = m.game();
        let me = m.me;
        let pl = &g.players[me];
        let before = self.d.xp;
        let mins = m.seconds() / 60.0;
        let foes: Vec<usize> = (0..g.players.len()).filter(|&i| g.players[i].team != pl.team).collect();
        let top = foes.iter().map(|&i| m.seats.get(i).and_then(|s| s.ai).unwrap_or(3)).max().unwrap_or(0);
        let mut out = Vec::new();
        let earned = m.stats.get(me).map_or(0, |s| s.earned);
        if win {
            if trk.lost_b == 0 {
                trk.award("fortress", &mut out);
            }
            if mins < 12.0 {
                trk.award("blitz", &mut out);
            }
            if foes.iter().any(|&i| m.seats.get(i).and_then(|s| s.ai) == Some(3)) {
                trk.award("giantslayer", &mut out);
            }
            if trk.lost_hq {
                trk.award("survivor", &mut out);
            }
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
            if trk.lost_b == 0 {
                self.bump(&mut trk, "fortress", 1, None);
            }
        }
        if earned >= 40_000 {
            trk.award("tycoon", &mut out);
        }
        let score = trk.score(earned);
        let mult = [0.6, 1.0, 1.4, 1.8][usize::from(top.min(3))];
        let win_xp = if win { (800.0 * mult) as u64 } else { 0 };
        let play_xp = if quit { 0 } else { 150 };
        let con_xp: u64 = self.d.contracts.iter().filter(|c| c.done).map(Contract::xp).sum();
        let med_xp = trk.medals.len() as u64 * 100;
        let score_xp = (score as f64 * 0.4).round() as u64;
        let gained = score_xp + win_xp + play_xp + con_xp + med_xp;
        self.d.xp += gained;
        self.d.played += 1;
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
        let secs = m.seconds() as u32;
        let mp = self.d.maps.entry(m.map_id.clone()).or_default();
        let mut recs = Vec::new();
        if win {
            mp.w += 1;
            if mp.fast == 0 || secs < mp.fast {
                if mp.fast > 0 {
                    recs.push(format!(
                        "Fastest win on {}",
                        cat::map(&m.map_id).map_or("", |d| cat::s(d, "name"))
                    ));
                }
                mp.fast = secs;
            }
        } else {
            mp.l += 1;
        }
        let best_score = self.d.best.entry("score".into()).or_default();
        if score > *best_score {
            if *best_score > 0 {
                recs.push("Highest score".into());
            }
            *best_score = score;
        }
        let best_kills = self.d.best.entry("kills".into()).or_default();
        if trk.kills > *best_kills {
            if *best_kills > 0 {
                recs.push("Most kills in a match".into());
            }
            *best_kills = trk.kills;
        }
        for (k, v) in [
            ("kills", trk.kills),
            ("veh", trk.veh),
            ("inf", trk.inf),
            ("air", trk.air),
            ("bld", trk.bld),
            ("crates", trk.crates),
            ("promo", trk.promo),
            ("heroic", trk.heroic),
            ("derrick", trk.derrick),
        ] {
            *self.d.totals.entry(k.into()).or_default() += v;
        }
        for id in &trk.medals {
            *self.d.medals.entry(id.clone()).or_default() += 1;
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
                alive: g.entities.contains_key(id),
            })
            .collect();
        top_units.sort_by(|a, b| b.value.cmp(&a.value).then(b.kills.cmp(&a.kills)));
        top_units.truncate(3);
        let grade = faultline_core::career::finish_match(
            &mut faultline_core::Career::default(),
            win,
            quit,
            score,
            mins.max(0.0),
            trk.value as u32,
            trk.lost_v as u32,
            top,
            &[],
        )
        .grade;
        let res = Res {
            win,
            grade,
            score,
            gained,
            before,
            after: self.d.xp,
            medals: trk.medals.clone(),
            done_c,
            recs,
            top: top_units,
            win_xp,
            play_xp,
            con_xp,
            med_xp,
            score_xp,
            streak: self.d.streak,
            trk: trk.clone(),
        };
        self.last = Some(res.clone());
        Some(res)
    }
    fn bump(&mut self, _t: &mut Tracker, id: &str, n: u32, arg: Option<&str>) -> Vec<String> {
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
    /// Feed one kill to the tracker and contracts. Returns announcements.
    pub fn on_kill(&mut self, k: Kill, now: f64) -> Vec<Announce> {
        let Some(mut trk) = self.trk.take() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        if trk.first_blood.is_none() {
            trk.first_blood = Some(k.by);
            if k.by == trk.me {
                let mut a = Vec::new();
                trk.award("firstblood", &mut a);
                out.extend(a.into_iter().map(Announce::Medal));
                trk.moment(now, "fb", "First blood".into());
            }
        }
        if k.victim == trk.me && k.by != trk.me {
            if k.building {
                trk.lost_b += 1;
            } else {
                trk.lost_n += 1;
                trk.lost_v += i64::from(k.cost);
            }
        }
        if k.by == trk.me && k.victim != trk.me {
            let mut done = Vec::new();
            if k.building {
                trk.bld += 1;
                trk.value += i64::from(k.cost) * 3 / 2;
                done.extend(self.bump(&mut trk, "bld", 1, None));
                if trk.bld == 12 {
                    let mut a = Vec::new();
                    trk.award("wrecker", &mut a);
                    out.extend(a.into_iter().map(Announce::Medal));
                }
            } else {
                trk.kills += 1;
                trk.value += i64::from(k.cost);
                done.extend(self.bump(&mut trk, "kills", 1, None));
                match k.class {
                    'v' => {
                        trk.veh += 1;
                        done.extend(self.bump(&mut trk, "veh", 1, None));
                        if trk.veh == 20 {
                            let mut a = Vec::new();
                            trk.award("tankbuster", &mut a);
                            out.extend(a.into_iter().map(Announce::Medal));
                        }
                    }
                    'i' => {
                        trk.inf += 1;
                        done.extend(self.bump(&mut trk, "inf", 1, None));
                    }
                    'a' => {
                        trk.air += 1;
                        done.extend(self.bump(&mut trk, "air", 1, None));
                        if trk.air == 8 {
                            let mut a = Vec::new();
                            trk.award("skyguard", &mut a);
                            out.extend(a.into_iter().map(Announce::Medal));
                        }
                    }
                    _ => {}
                }
                if let Some((sid, sdef)) = k.shooter {
                    let u = trk.units.entry(sid).or_insert(UnitRec {
                        def: sdef,
                        kills: 0,
                        value: 0,
                    });
                    u.kills += 1;
                    u.value += i64::from(k.cost);
                    if u.kills == 25 {
                        let mut a = Vec::new();
                        trk.award("ace", &mut a);
                        out.extend(a.into_iter().map(Announce::Medal));
                    }
                }
                trk.recent.push(now);
                trk.recent.retain(|t| now - t <= 4.0);
                let n = trk.recent.len() as u32;
                trk.best = trk.best.max(n);
                let medal = match n {
                    6 => Some("multikill"),
                    12 => Some("rampage"),
                    _ => None,
                };
                if matches!(n, 6 | 12 | 20) {
                    out.push(Announce::Multi(n));
                    trk.moment(now, "multi", format!("{n}-kill burst"));
                }
                if let Some(id) = medal {
                    let mut a = Vec::new();
                    trk.award(id, &mut a);
                    out.extend(a.into_iter().map(Announce::Medal));
                }
            }
            out.extend(done.into_iter().map(Announce::Contract));
        }
        if k.victim == trk.me && k.hq {
            trk.lost_hq = true;
            trk.moment(now, "hq", "Headquarters lost".into());
        }
        for a in &out {
            if let Announce::Medal(id) = a {
                if !["firstblood", "multikill", "rampage", "hero", "scavenger"].contains(&id.as_str()) {
                    let name = medal(id).map_or("", |m| m.name);
                    trk.moment(now, "medal", name.to_owned());
                }
            }
        }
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
            trk.moment(now, "hero", "Heroic unit".into());
            out.extend(self.bump(&mut trk, "heroic", 1, None).into_iter().map(Announce::Contract));
            let mut a = Vec::new();
            trk.award("hero", &mut a);
            out.extend(a.into_iter().map(Announce::Medal));
        }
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
        trk.moment(now, "crate", "Supply crate".into());
        out.extend(self.bump(&mut trk, "crates", 1, None).into_iter().map(Announce::Contract));
        if trk.crates == 3 {
            let mut a = Vec::new();
            trk.award("scavenger", &mut a);
            out.extend(a.into_iter().map(Announce::Medal));
        }
        self.trk = Some(trk);
        out
    }
    pub fn on_capture(&mut self, owner: usize) -> Vec<Announce> {
        let Some(mut trk) = self.trk.take() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        if owner == trk.me {
            trk.derrick += 1;
            out.extend(self.bump(&mut trk, "derrick", 1, None).into_iter().map(Announce::Contract));
        }
        self.trk = Some(trk);
        out
    }
}

/// One death, as the tracker sees it.
pub struct Kill {
    pub victim: usize,
    pub by: usize,
    pub building: bool,
    pub hq: bool,
    pub cost: i32,
    /// 'i' infantry, 'v' vehicle, 'a' aircraft, 'b' building.
    pub class: char,
    pub shooter: Option<(u32, String)>,
}
pub enum Announce {
    Medal(String),
    Contract(String),
    Multi(u32),
}

#[derive(Clone)]
pub struct UnitRec {
    pub def: String,
    pub kills: u32,
    pub value: i64,
}
#[derive(Clone)]
pub struct Moment {
    pub t: f64,
    pub k: &'static str,
    pub text: String,
}
#[derive(Clone)]
pub struct Tracker {
    pub me: usize,
    pub kills: u32,
    pub veh: u32,
    pub inf: u32,
    pub air: u32,
    pub bld: u32,
    pub value: i64,
    pub crates: u32,
    pub promo: u32,
    pub heroic: u32,
    pub derrick: u32,
    pub recent: Vec<f64>,
    pub best: u32,
    pub units: BTreeMap<u32, UnitRec>,
    pub medals: Vec<String>,
    pub lost_hq: bool,
    pub first_blood: Option<usize>,
    pub lost_v: i64,
    pub lost_n: u32,
    pub lost_b: u32,
    pub moments: Vec<Moment>,
}
impl Tracker {
    pub fn new(me: usize) -> Self {
        Self {
            me,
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
            recent: Vec::new(),
            best: 0,
            units: BTreeMap::new(),
            medals: Vec::new(),
            lost_hq: false,
            first_blood: None,
            lost_v: 0,
            lost_n: 0,
            lost_b: 0,
            moments: Vec::new(),
        }
    }
    fn award(&mut self, id: &str, out: &mut Vec<String>) {
        if !self.medals.iter().any(|m| m == id) {
            self.medals.push(id.into());
            out.push(id.into());
        }
    }
    fn moment(&mut self, t: f64, k: &'static str, text: String) {
        if self.moments.len() < 60 {
            self.moments.push(Moment { t, k, text });
        }
    }
    pub fn score(&self, earned: i64) -> u32 {
        (self.value as f64 * 0.1
            + earned as f64 * 0.02
            + f64::from(self.crates) * 150.0
            + f64::from(self.promo) * 40.0
            + f64::from(self.heroic) * 250.0
            + f64::from(self.derrick) * 60.0)
            .round() as u32
    }
}

#[derive(Clone)]
pub struct TopUnit {
    pub id: u32,
    pub def: String,
    pub kills: u32,
    pub value: i64,
    pub alive: bool,
}
#[derive(Clone)]
pub struct Res {
    pub win: bool,
    pub grade: char,
    pub score: u32,
    pub gained: u64,
    pub before: u64,
    pub after: u64,
    pub medals: Vec<String>,
    pub done_c: Vec<(String, u64)>,
    pub recs: Vec<String>,
    pub top: Vec<TopUnit>,
    pub win_xp: u64,
    pub play_xp: u64,
    pub con_xp: u64,
    pub med_xp: u64,
    pub score_xp: u64,
    pub streak: u32,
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
