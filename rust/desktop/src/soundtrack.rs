//! Which music is on.
//!
//! The menu has its own theme and lobbies the ambient bed. A match plays the
//! score of the player's faction, three layers in step: calm always, tension
//! over it when there is fighting about, battle over both when it is fierce
//! ([`Heat`]). A long quiet spell hands over to the early game theme for a
//! while. As the end gets close the losing or the winning theme takes over,
//! and after the stinger for the result it stays on through the report.
//!
//! How close the end is, each way:
//! - losing: the share of our side's buildings lost, by cost, against the
//!   most it has had standing;
//! - winning: the share of the enemy gone, buildings and units by cost,
//!   against the most they have had (this reads through the fog of war);
//! - either way: how full that side's strategic points meter is.
//!
//! That counts from [`NEAR`] (nothing) to [`DONE`] (all but over). An end
//! theme comes in at [`END_IN`] of the way and leaves again under
//! [`END_OUT`]; it is in another harmony than the faction scores, so the two
//! never play side by side for longer than the crossfade.

use crate::audio::{self, Mix, Scene, Track};
use crate::{cat, Match};
use faultline_core::{DamageKind, EntityKind, Faction, Game, GameEvent};
use std::sync::Mutex;
use std::time::Instant;

const NEAR: f32 = 0.5;
const DONE: f32 = 0.9;
const END_IN: f32 = 0.3;
const END_OUT: f32 = 0.1;
/// Seconds of calm before the early game theme, and how long it stays: a
/// little over one round of the calm layer, then once through the theme.
const QUIET: f32 = 98.0;
const INTERLUDE: f32 = 172.0;

/// Names of the faction scores in `audio/music/`.
pub const HOUSES: [&str; 6] = ["us", "china", "ashfall", "uk", "russia", "nkorea"];

fn house(f: Faction) -> &'static str {
    match f {
        Faction::Coalition | Faction::France => HOUSES[0],
        Faction::Meridian => HOUSES[1],
        Faction::Ashfall => HOUSES[2],
        Faction::Uk => HOUSES[3],
        Faction::Russia => HOUSES[4],
        Faction::Korea => HOUSES[5],
    }
}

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

/// How hard the fighting is where the player is concerned: everything that
/// is fired, lands or dies adds to it and it halves every four seconds.
/// Each step up has a threshold, and the way back a lower one that has to
/// last a while. What makes a battle rises with what there has been of late,
/// so a long war still has its lulls.
#[derive(Default)]
struct Heat {
    heat: f32,
    /// The heat of the last minute or two.
    usual: f32,
    /// 0 calm, 1 tension, 2 battle.
    level: usize,
    /// Game seconds it has been too cool for this level.
    cool: f32,
}

impl Heat {
    const HALF: f32 = 4.0;
    const UP: [f32; 2] = [3.0, 26.0];
    const KEEP: [f32; 2] = [1.5, 10.0];
    /// How long it must stay under `KEEP` to step down.
    const HOLD: [f32; 2] = [14.0, 13.0];

    fn add(&mut self, w: f32) {
        self.heat = (self.heat + w).min(120.0);
    }

    /// Let `dt` game seconds pass.
    fn tend(&mut self, dt: f32) {
        let up = [Self::UP[0], Self::UP[1] + 0.4 * self.usual];
        let keep = [Self::KEEP[0], Self::KEEP[1] + 0.25 * self.usual];
        while self.level < 2 && self.heat >= up[self.level] {
            self.level += 1;
            self.cool = 0.0;
        }
        if self.level > 0 {
            if self.heat >= keep[self.level - 1] {
                self.cool = 0.0;
            } else {
                self.cool += dt;
                if self.cool > Self::HOLD[self.level - 1] {
                    self.level -= 1;
                    self.cool = 0.0;
                }
            }
        }
        self.usual += (self.heat - self.usual) * (1.0 - 0.5f32.powf(dt / 60.0));
        self.heat *= 0.5f32.powf(dt / Self::HALF);
    }
}

/// One match's music.
struct Follow {
    since: Instant,
    house: &'static str,
    tick: u64,
    /// Game second the balance was last looked at.
    second: u64,
    peaks: Peaks,
    lean: f32,
    /// The end theme that is on.
    end: Option<Track>,
    heat: Heat,
    /// Seconds of music since the last fighting.
    quiet: f32,
    at: Instant,
    over: bool,
}

static FOLLOW: Mutex<Option<Follow>> = Mutex::new(None);

fn follow<R>(m: &Match, f: impl FnOnce(&mut Follow) -> R) -> R {
    let mut slot = FOLLOW.lock().unwrap_or_else(|e| e.into_inner());
    let now = match &mut *slot {
        Some(f) if f.since == m.started => f,
        slot => slot.insert(Follow {
            since: m.started,
            house: house(m.me_player().faction),
            tick: m.game().tick,
            second: 0,
            peaks: Peaks::default(),
            lean: 0.0,
            end: None,
            heat: Heat::default(),
            quiet: 0.0,
            at: Instant::now(),
            over: m.ended.is_some(),
        }),
    };
    f(now)
}

/// What an event adds to the heat before distance: about 1 for a tank shell.
fn weight(ev: &GameEvent) -> Option<(f32, (i32, i32))> {
    Some(match ev {
        GameEvent::Fired { kind, from, .. } => {
            let w = match kind {
                DamageKind::Bullet => 0.2,
                DamageKind::Autocannon | DamageKind::Laser => 0.35,
                DamageKind::None | DamageKind::Emp => 0.3,
                DamageKind::Cannon | DamageKind::Sam => 0.8,
                _ => 1.0,
            };
            (w, *from)
        }
        GameEvent::RoundLanded { at, .. } => (0.7, *at),
        GameEvent::MineBlast { at, .. } => (1.5, *at),
        GameEvent::Blast { at, .. } => (4.0, *at),
        GameEvent::EntityDestroyed { building, at, .. } => (if *building { 5.0 } else { 2.0 }, *at),
        _ => return None,
    })
}

/// Listen to the battle. Only what the player can see, or what happens to
/// their own forces, counts; the more so the nearer the camera is.
pub fn on_event(m: &Match, ev: &GameEvent) {
    if let GameEvent::PowerActivated { id, x, z, .. } = ev {
        let Some(p) = cat::power(id).filter(|p| p.get("dmg").is_some()) else {
            return;
        };
        // Everybody hears of a superweapon.
        let w = if p["bld"] == "super" { 45.0 } else { 8.0 * near(m, (*x, *z)).max(0.5) };
        return follow(m, |f| f.heat.add(w));
    }
    let Some((w, at)) = weight(ev) else { return };
    let g = m.game();
    let mine = |id| g.entities.get(id).is_some_and(|e| e.owner == m.me);
    let (ours, spot): (f32, _) = match ev {
        GameEvent::Fired { by, target, to, .. } => {
            if mine(target) {
                (1.0, *to)
            } else {
                (if mine(by) { 0.6 } else { 0.0 }, at)
            }
        }
        GameEvent::EntityDestroyed { owner, by, .. } => {
            let hit = by.is_some_and(|(p, _)| p == m.me);
            (if *owner == m.me { 1.5 } else if hit { 0.6 } else { 0.0 }, at)
        }
        _ => (0.0, at),
    };
    let ours = if m.spectate { 0.0 } else { ours };
    let seen = ours > 0.0 || m.sees_all() || !g.fog || g.vision.visible(m.team(), spot.0, spot.1);
    if seen {
        follow(m, |f| f.heat.add(w * ours.max(near(m, spot))));
    }
}

/// 1 where the camera is looking, down to 0 well off the screen.
fn near(m: &Match, at: (i32, i32)) -> f32 {
    let d = (at.0 as f32 / 1000.0 - m.cam.x).hypot(at.1 as f32 / 1000.0 - m.cam.z);
    let view = m.cam.dist * 0.9 + 25.0;
    (2.0 - d / view).clamp(0.0, 1.0)
}

fn scene(m: &Match) -> Scene {
    let g = m.game();
    let plain = |t| Scene {
        mix: Mix::only(t),
        since: Some(m.started),
        house: "",
        ready: Vec::new(),
    };
    // The multiplayer lobby, before the first tick, and after watching.
    if m.src.online() && g.tick == 0 || m.spectate && m.ended.is_some() {
        return plain(Track::Ambient);
    }
    follow(m, |f| {
        let now = Instant::now();
        let real = now.duration_since(f.at).as_secs_f32().min(0.25);
        f.at = now;
        // A replay can be wound back.
        let ticks = g.tick.saturating_sub(f.tick);
        f.tick = g.tick;
        f.heat.tend((ticks as f32 / faultline_core::TICKS_PER_SECOND as f32).min(2.0));

        let second = g.tick / u64::from(faultline_core::TICKS_PER_SECOND);
        if second != f.second && !m.spectate {
            f.second = second;
            f.lean = lean(g, m.team(), &mut f.peaks);
        }
        if let (Some(e), false) = (&m.ended, f.over) {
            audio::sting(e.win);
        }
        f.over = m.ended.is_some();
        let way = if f.lean < 0.0 { Track::Losing } else { Track::Winning };
        f.end = match &m.ended {
            Some(e) if e.win => Some(Track::Winning),
            Some(_) => Some(Track::Losing),
            None if f.lean.abs() >= END_IN => Some(way),
            None => f.end.filter(|t| *t == way && f.lean.abs() > END_OUT),
        };

        f.quiet = if f.heat.level > 0 || f.end.is_some() { 0.0 } else { f.quiet + real };
        if f.quiet > QUIET + INTERLUDE {
            f.quiet = 0.0;
        }
        let mix = match (f.end, f.heat.level) {
            (Some(t), _) => Mix::only(t),
            (None, 0) if f.quiet > QUIET => Mix::only(Track::EarlyGame),
            (None, 0) => Mix::only(Track::Calm),
            (None, 1) => Mix::of(&[(Track::Calm, 0.8), (Track::Tension, 1.0)]),
            (None, _) => Mix::of(&[(Track::Calm, 0.65), (Track::Tension, 1.0), (Track::Battle, 1.0)]),
        };
        // What could be next has to be decoded by then.
        let mut ready = vec![Track::Victory, Track::Defeat];
        if m.ended.is_none() {
            ready.extend([Track::Calm, Track::Tension, Track::Battle]);
        }
        if f.quiet > QUIET - 20.0 {
            ready.push(Track::EarlyGame);
        }
        if f.lean != 0.0 {
            ready.push(way);
        }
        Scene {
            mix,
            since: Some(m.started),
            house: f.house,
            ready,
        }
    })
}

/// Once a frame: put on the music for the match being played, or the menu's.
pub fn tend(m: Option<&Match>) {
    audio::set_music(match m {
        Some(m) => scene(m),
        None => Scene {
            mix: Mix::only(Track::Menu),
            since: None,
            house: "",
            ready: Vec::new(),
        },
    });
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
