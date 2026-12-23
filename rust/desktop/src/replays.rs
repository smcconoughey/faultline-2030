//! Saved replays: every skirmish and LAN match is recorded and saved here
//! when it ends or is left, as gzip-compressed JSON (`*.flreplay`).
use crate::{Match, MsgKind, Source};
use faultline_core::{Replay, ReplayInfo, ReplaySeat, TICKS_PER_SECOND};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub const EXT: &str = "flreplay";
/// Matches shorter than this are not worth keeping.
const MIN_SECONDS: u64 = 20;

/// The replays folder (`FL_REPLAY_DIR` overrides it).
pub fn dir() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("FL_REPLAY_DIR") {
        return Some(PathBuf::from(d));
    }
    crate::career::data_dir().map(|d| d.join("replays"))
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Calendar date and time (UTC) of a Unix time, as "2026-12-20 01:30".
pub fn date_text(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", rem / 3600, rem % 3600 / 60)
}

/// "3 min ago", "2 h ago", "4 days ago".
pub fn age_text(secs: u64) -> String {
    let age = now_secs().saturating_sub(secs);
    match age {
        0..=59 => "just now".into(),
        60..=3599 => format!("{} min ago", age / 60),
        3600..=86_399 => format!("{} h ago", age / 3600),
        _ => format!("{} days ago", age / 86_400),
    }
}

pub fn clock(ticks: u64) -> String {
    let s = ticks / TICKS_PER_SECOND as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

pub fn encode(r: &Replay) -> Result<Vec<u8>, String> {
    let json = r.to_json()?;
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    gz.write_all(&json).map_err(|e| e.to_string())?;
    gz.finish().map_err(|e| e.to_string())
}

fn unzip(bytes: &[u8]) -> Result<Vec<u8>, String> {
    if bytes.starts_with(&[0x1f, 0x8b]) {
        let mut out = Vec::new();
        flate2::read::GzDecoder::new(bytes).read_to_end(&mut out).map_err(|e| format!("damaged replay: {e}"))?;
        Ok(out)
    } else {
        Ok(bytes.to_vec())
    }
}

pub fn load(path: &Path) -> Result<Replay, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    Replay::from_json(&unzip(&bytes)?)
}

/// Write `r`; to `path` when given (the same match saved again), else to a
/// new file named after the date and map.
pub fn save(r: &Replay, path: Option<&Path>) -> Result<PathBuf, String> {
    let path = match path {
        Some(p) => p.to_path_buf(),
        None => {
            let d = dir().ok_or("no folder for replays")?;
            std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
            let stamp = date_text(r.info.saved).replace([' ', ':'], "-");
            let mut p = d.join(format!("{stamp}_{}.{EXT}", r.info.map));
            let mut n = 2;
            while p.exists() {
                p = d.join(format!("{stamp}_{}_{n}.{EXT}", r.info.map));
                n += 1;
            }
            p
        }
    };
    let bytes = encode(r)?;
    crate::career::write_atomic(&path, &bytes).map_err(|e| e.to_string())?;
    // write_atomic keeps the previous version; a replay does not need it.
    let _ = std::fs::remove_file(path.with_extension("bak"));
    Ok(path)
}

pub struct Entry {
    pub path: PathBuf,
    pub info: ReplayInfo,
    pub bytes: u64,
}

/// Saved replays, newest first.
pub fn list() -> Vec<Entry> {
    let Some(d) = dir() else {
        return Vec::new();
    };
    let Ok(rd) = std::fs::read_dir(&d) else {
        return Vec::new();
    };
    let mut out: Vec<Entry> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == EXT))
        .filter_map(|path| {
            let bytes = std::fs::read(&path).ok()?;
            let info = Replay::info_from_json(&unzip(&bytes).ok()?).ok()?;
            Some(Entry { path, info, bytes: bytes.len() as u64 })
        })
        .collect();
    out.sort_by_key(|e| std::cmp::Reverse(e.info.saved));
    out
}

/// One line about who played: "You (Russia) vs Hard AI 2 (China)".
pub fn matchup(info: &ReplayInfo) -> String {
    let mut teams: Vec<u8> = info.seats.iter().map(|s| s.team).collect();
    teams.sort();
    teams.dedup();
    teams
        .iter()
        .map(|t| {
            info.seats
                .iter()
                .filter(|s| s.team == *t)
                .map(|s| {
                    let f = faultline_core::Faction::from_key(&s.faction).map_or_else(|| s.faction.clone(), |f| crate::cat::faction_name(f).to_owned());
                    format!("{} ({f})", s.name)
                })
                .collect::<Vec<_>>()
                .join(" + ")
        })
        .collect::<Vec<_>>()
        .join("  vs  ")
}

impl Match {
    /// Save (or save again) this match's replay. Quiet: a failure only
    /// shows as a message.
    pub fn save_replay(&mut self) {
        // Campaign scripts act outside the orders, so a mission can't be replayed.
        if self.quiet || self.replay.is_some() || self.camp.is_some() {
            return;
        }
        let g = self.src.game();
        let seats: Vec<ReplaySeat> = g
            .players
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let s = self.seats.get(i);
                ReplaySeat {
                    name: s.map_or_else(|| format!("Player {}", i + 1), |s| if s.name.is_empty() { format!("Player {}", i + 1) } else { s.name.clone() }),
                    color: s.map_or(i, |s| s.color),
                    faction: p.faction.key().into(),
                    team: p.team,
                    general: p.general.clone(),
                    ai: s.and_then(|s| s.ai),
                }
            })
            .collect();
        let human = self.seats.get(self.me).is_some_and(|s| s.ai.is_none());
        let info = ReplayInfo {
            map: self.map_id.clone(),
            seats,
            saved: now_secs(),
            ticks: 0,
            win_team: g.win_team.filter(|_| g.over),
            recorded_by: human.then_some(self.me),
            kind: match &self.src {
                Source::Local(_) => "Skirmish",
                Source::Host(_) => "Multiplayer host",
                Source::Client(_) => "Multiplayer guest",
                Source::Replay(_) => "Replay",
            }
            .into(),
            build: crate::update::BUILD.into(),
        };
        let replay = match &self.src {
            Source::Local(g) => self.rec.as_ref().map(|r| r.snapshot(info, g)),
            Source::Host(h) => {
                let l = h.lock();
                l.host.recording().map(|r| r.snapshot(info, &l.host.game))
            }
            Source::Client(c) => c.recording().map(|r| r.snapshot(info, &c.game)),
            Source::Replay(_) => None,
        };
        let Some(replay) = replay.filter(|r| r.end_tick().saturating_sub(r.start_tick()) >= MIN_SECONDS * TICKS_PER_SECOND as u64) else {
            return;
        };
        match save(&replay, self.replay_file.as_deref()) {
            Ok(p) => self.replay_file = Some(p),
            Err(e) => self.msg(&format!("Could not save the replay: {e}"), MsgKind::Warn, Some("replay")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_read_as_calendar_dates() {
        assert_eq!(date_text(0), "1970-01-01 00:00");
        assert_eq!(date_text(1_797_730_200), "2026-12-20 01:30");
        assert_eq!(date_text(951_782_400), "2000-02-29 00:00");
    }
}
