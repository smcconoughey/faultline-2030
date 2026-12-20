//! Which music is on. Menus and lobbies play the ambient bed. A match plays
//! the early game theme and, as its end gets closer, crossfades toward the
//! losing or the winning theme; the theme of the result then stays on
//! through the after-action report.
//!
//! How close the end is, each way:
//! - losing: the share of our side's buildings lost, by cost, against the
//!   most it has had standing;
//! - winning: the share of the enemy gone, buildings and units by cost,
//!   against the most they have had (this reads through the fog of war);
//! - either way: how full that side's strategic points meter is.
//!
//! Under [`NEAR`] nothing of an end theme is heard, from [`DONE`] all of it.

use crate::audio::{self, Mix, Track};
use crate::{cat, Match};
use faultline_core::{EntityKind, Game};
use std::sync::Mutex;
use std::time::Instant;

const NEAR: f32 = 0.5;
const DONE: f32 = 0.9;
/// Seconds an end theme takes to come all the way in, however fast the
/// match turns.
const SWELL: f32 = 20.0;

/// The most each side has had standing, by cost: our buildings, and
/// everything of the enemy's.
#[derive(Default)]
struct Peaks {
    ours: i64,
    theirs: i64,
}

/// From -1 (as good as lost) to 1 (as good as won) for `team`.
fn lean(g: &Game, team: u8, peaks: &mut Peaks) -> f32 {
    let (mut ours, mut theirs) = (0i64, 0i64);
    for e in g.entities.values() {
        let (Some(p), Some(d)) = (g.players.get(e.owner), cat::def_of(e)) else {
            continue;
        };
        // Mines and field works come and go in any fight.
        if !d["field"].is_null() || !d["mine"].is_null() {
            continue;
        }
        let cost = d["cost"].as_i64().unwrap_or(0);
        if p.team != team {
            theirs += cost;
        } else if e.kind == EntityKind::Building {
            ours += cost;
        }
    }
    peaks.ours = peaks.ours.max(ours);
    peaks.theirs = peaks.theirs.max(theirs);
    let gone = |now: i64, peak: i64| {
        if peak > 0 {
            1.0 - now as f32 / peak as f32
        } else {
            0.0
        }
    };
    let (mut losing, mut winning) = (gone(ours, peaks.ours), gone(theirs, peaks.theirs));
    if g.vp.on && g.vp.goal > 0 {
        let meter = |s: i64| (s as f32 / g.vp.goal as f32).min(1.0);
        let foe =
            g.vp.score
                .iter()
                .filter(|(t, _)| **t != team)
                .map(|(_, s)| *s)
                .max();
        winning = winning.max(meter(g.vp.score.get(&team).copied().unwrap_or(0)));
        losing = losing.max(meter(foe.unwrap_or(0)));
    }
    let near = |v: f32| ((v - NEAR) / (DONE - NEAR)).clamp(0.0, 1.0);
    near(winning) - near(losing)
}

/// One match's music: where it leans, and where the music has got to.
struct Follow {
    since: Instant,
    /// Game second last looked at.
    second: u64,
    peaks: Peaks,
    wanted: f32,
    lean: f32,
    at: Instant,
}

static FOLLOW: Mutex<Option<Follow>> = Mutex::new(None);

fn mix(m: &Match) -> Mix {
    let g = m.game();
    // The multiplayer lobby, before the first tick.
    if m.src.online() && g.tick == 0 {
        return Mix::only(Track::Ambient);
    }
    if m.spectate {
        return Mix::only(if m.ended.is_some() {
            Track::Ambient
        } else {
            Track::EarlyGame
        });
    }
    let mut follow = FOLLOW.lock().unwrap_or_else(|e| e.into_inner());
    let now = Instant::now();
    let f = match &mut *follow {
        Some(f) if f.since == m.started => f,
        slot => slot.insert(Follow {
            since: m.started,
            second: 0,
            peaks: Peaks::default(),
            wanted: 0.0,
            lean: 0.0,
            at: now,
        }),
    };
    let second = g.tick / u64::from(faultline_core::TICKS_PER_SECOND);
    if second != f.second {
        f.second = second;
        f.wanted = lean(g, m.team(), &mut f.peaks);
    }
    let wanted = match &m.ended {
        Some(e) if e.win => 1.0,
        Some(_) => -1.0,
        None => f.wanted,
    };
    let step = now.duration_since(f.at).as_secs_f32().min(0.25) / SWELL;
    f.at = now;
    f.lean += (wanted - f.lean).clamp(-step, step);
    // In steps too small to hear, so the mixer is not told every frame.
    let x = (f.lean * 200.0).round() / 200.0;
    if x < 0.0 {
        Mix::blend(Track::EarlyGame, Track::Losing, -x)
    } else {
        Mix::blend(Track::EarlyGame, Track::Winning, x)
    }
}

/// Once a frame: put on the music for the match being played, or the bed.
pub fn tend(m: Option<&Match>) {
    match m {
        Some(m) => audio::set_music(mix(m), Some(m.started)),
        None => audio::set_music(Mix::only(Track::Ambient), None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A map that started one side short would open on an end theme.
    #[test]
    fn a_fresh_match_leans_neither_way_on_every_map() {
        for map in cat::maps() {
            let id = map["id"].as_str().unwrap();
            let mut s = crate::menu::Setup::new(id);
            s.seed = 3;
            let m = crate::start_match(&s, true).expect(id);
            let g = m.game();
            for p in &g.players {
                assert_eq!(lean(g, p.team, &mut Peaks::default()), 0.0, "{id}");
            }
        }
    }
}
