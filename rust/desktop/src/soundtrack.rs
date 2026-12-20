//! Which music is on: the ambient bed in menus and lobbies, and in a match
//! the early game theme from its first second, the losing or winning theme
//! once the match tips, and that theme on through the after-action report.
//!
//! A match has tipped when one side has lost its last headquarters and the
//! other has not, or when one side's strategic points meter is three
//! quarters full and ahead. Both are things every player is shown anyway,
//! so the music gives nothing away through the fog of war.

use crate::audio::{self, Track};
use crate::Match;
use faultline_core::Game;
use std::collections::BTreeSet;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// How a match is going for one team.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Standing {
    Even,
    Losing,
    Winning,
}

/// A standing has to last this long before the music follows a change, so
/// a headquarters lost and rebuilt does not flip it back and forth.
const HOLD: Duration = Duration::from_secs(20);

pub fn standing(g: &Game, team: u8) -> Standing {
    let alive: BTreeSet<u8> = g
        .players
        .iter()
        .filter(|p| !p.defeated)
        .map(|p| p.team)
        .collect();
    let housed: BTreeSet<u8> = g
        .entities
        .values()
        .filter(|e| crate::cat::role_of(e) == "hq")
        .filter_map(|e| g.players.get(e.owner))
        .filter(|p| !p.defeated)
        .map(|p| p.team)
        .collect();
    let mut foes = alive.iter().filter(|t| **t != team).peekable();
    let we_fell = alive.contains(&team) && !housed.contains(&team);
    let they_fell = foes.peek().is_some() && foes.all(|t| !housed.contains(t));
    let (mut ahead, mut behind) = (false, false);
    if g.vp.on && g.vp.goal > 0 {
        let ours = g.vp.score.get(&team).copied().unwrap_or(0);
        let theirs =
            g.vp.score
                .iter()
                .filter(|(t, _)| **t != team)
                .map(|(_, s)| *s)
                .max()
                .unwrap_or(0);
        let near = |s: i64| s * 4 >= g.vp.goal * 3;
        ahead = near(ours) && ours > theirs;
        behind = near(theirs) && theirs > ours;
    }
    match (we_fell || behind, they_fell || ahead) {
        (true, false) => Standing::Losing,
        (false, true) => Standing::Winning,
        _ => Standing::Even,
    }
}

/// The standing the music is following, and what the match has shown since.
struct Follow {
    since: Instant,
    /// Game second last looked at.
    second: u64,
    held: Standing,
    seen: Standing,
    seen_at: Instant,
}

impl Follow {
    fn new(since: Instant) -> Self {
        Self {
            since,
            second: 0,
            held: Standing::Even,
            seen: Standing::Even,
            seen_at: since,
        }
    }
    fn update(&mut self, now: Standing, at: Instant) {
        if now != self.seen {
            self.seen = now;
            self.seen_at = at;
        }
        // Tipping is followed at once; going back, or over to the other
        // side, has to last.
        if self.seen != self.held
            && (self.held == Standing::Even || at.duration_since(self.seen_at) >= HOLD)
        {
            self.held = self.seen;
        }
    }
}

static FOLLOW: Mutex<Option<Follow>> = Mutex::new(None);

fn track(m: &Match) -> Track {
    let g = m.game();
    // The multiplayer lobby, before the first tick.
    if m.src.online() && g.tick == 0 {
        return Track::Ambient;
    }
    if m.spectate {
        return if m.ended.is_some() {
            Track::Ambient
        } else {
            Track::EarlyGame
        };
    }
    if let Some(e) = &m.ended {
        return if e.win { Track::Winning } else { Track::Losing };
    }
    let mut follow = FOLLOW.lock().unwrap_or_else(|e| e.into_inner());
    let f = follow.get_or_insert_with(|| Follow::new(m.started));
    if f.since != m.started {
        *f = Follow::new(m.started);
    }
    let second = g.tick / u64::from(faultline_core::TICKS_PER_SECOND);
    if second != f.second {
        f.second = second;
        f.update(standing(g, m.team()), Instant::now());
    }
    match f.held {
        Standing::Even => Track::EarlyGame,
        Standing::Losing => Track::Losing,
        Standing::Winning => Track::Winning,
    }
}

/// Once a frame: put on the music for the match being played, or the bed.
pub fn tend(m: Option<&Match>) {
    match m {
        Some(m) => audio::set_music(track(m), Some(m.started)),
        None => audio::set_music(Track::Ambient, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A map that started a seat without a headquarters would open on the
    /// losing theme.
    #[test]
    fn a_fresh_match_is_even_on_every_map() {
        for map in crate::cat::maps() {
            let id = map["id"].as_str().unwrap();
            let mut s = crate::menu::Setup::new(id);
            s.seed = 3;
            let m = crate::start_match(&s, true).expect(id);
            let g = m.game();
            for p in &g.players {
                assert_eq!(standing(g, p.team), Standing::Even, "{id}");
            }
        }
    }
}
