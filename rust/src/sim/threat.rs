//! What each enemy could do to a bot: whom it goes for, whether an attack has a
//! chance, when to call one off, and how much of the army answers a raid. The
//! same rules for people and bots. A bot knows what its side has seen, and who
//! holds which site, which is on everybody's screen.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

use super::ai::{BotMemory, Seen, Stance};
use super::levels::P;
use super::*;

/// What a bot makes of one enemy.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct Rival {
    /// What the army is worth: as seen, and when nobody has looked for a while
    /// more and more like the bot's own.
    pub army: f64,
    /// The same two minutes behind: the difference is how it grows.
    pub was: f64,
    /// Armed buildings and a strategic weapon, as scouted.
    pub guns: f64,
    pub big: bool,
    /// What it has destroyed of ours lately, fading, and the count so far.
    pub grudge: f64,
    pub taken: i64,
    /// What we have destroyed of theirs so far.
    pub killed: i64,
    /// How far it is to their start, once looked up.
    pub way: f64,
    /// When we last sent an attack there, or it came home.
    pub hit_at: f64,
}

impl Rival {
    /// Until the finish a side that has just been attacked gets time to rebuild,
    /// more of it when it is down. `own` is what our army is worth.
    pub(super) fn spared(&self, level: u8, own: f64, t: f64) -> bool {
        let rest = [0.0, 110.0, 85.0, 70.0][usize::from(level.min(3))];
        t < late(level) && self.hit_at > 0.0 && t - self.hit_at < if self.army < own * 0.55 { rest * 1.4 } else { rest }
    }
}

/// Everything about an enemy that others have to fear.
fn weight(army: f64, big: bool, points: i64) -> f64 {
    army + points as f64 * 900.0 + if big { 7000.0 } else { 0.0 }
}

fn at(e: &Entity) -> P {
    (f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0)
}

fn gap(a: P, b: P) -> f64 {
    exact_hypot(a.0 - b.0, a.1 - b.1)
}

fn milli(p: P) -> (i32, i32) {
    ((p.0 * 1000.0) as i32, (p.1 * 1000.0) as i32)
}

/// What something is worth in a fight right now.
fn force(e: &Entity) -> f64 {
    f64::from(e.spec.cost) * f64::from(e.hp.max(0)) / f64::from(e.spec.hp.max(1))
}

pub(super) fn strength(e: &Seen) -> f64 {
    e.cost() * f64::from(e.hp) / f64::from(e.max_hp.max(1))
}

/// Until then allies share out the enemies between them.
const DUELS: f64 = 600.0;

/// Ahead of the average by this much more than a fifth: a leader.
const LED: f64 = 0.35;

/// Until then nobody gets a second side in the base on top of the first.
const ALONE: f64 = 480.0;

/// Defences count for more than they cost: they stand in cover, with repairs at
/// hand and the rest of the base behind them.
const DUG_IN: f64 = 1.6;

/// Enemies near home: where, how strong, and what they are at.
pub(super) struct Danger {
    pub(super) at: P,
    pub(super) force: f64,
    pub(super) from: P,
}

/// How an attack is meant: feel them out, break something at the edge of the
/// base and go home, a real fight, or the end of them.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub(super) enum Phase {
    Probe,
    Small,
    Real,
    Finish,
}

/// From here on attacks are meant to end the match.
pub(super) fn late(level: u8) -> f64 {
    [960.0, 780.0, 690.0, 660.0][usize::from(level.min(3))]
}

/// Until then people are visited by turns (`bot_call`), one bot at a time.
pub(super) fn turns(level: u8) -> f64 {
    if level >= 2 { 1200.0 } else { late(level).max(720.0) }
}

pub(super) fn phase(level: u8, t: f64) -> Phase {
    let slow = [60.0, 30.0, 0.0, 0.0][usize::from(level.min(3))];
    if t > late(level) {
        Phase::Finish
    } else if t > 600.0 + slow {
        Phase::Real
    } else if t > 360.0 + slow {
        Phase::Small
    } else {
        Phase::Probe
    }
}

pub(crate) fn truck(e: &Entity) -> bool {
    e.kind == EntityKind::Unit && e.spec.damage <= 0 && abilities::unit_def(e).is_some_and(|d| d["role"] == "hauler")
}

/// The first five minutes belong to building up; raids arrive after that.
pub(super) const OPENING: f64 = 305.0;

/// Until then raids keep to the edges, and nobody's last builder is shot at home.
pub(super) const GENTLE: f64 = 480.0;

/// When the first attack is to reach a person's base, and how long after one the
/// next.
const FIRST_CALL: f64 = 318.0;
const CALLS: f64 = 115.0;

/// Less of it before minute twelve, when nobody joins in with somebody else.
const EARLY_CALLS: f64 = 95.0;

/// Seconds without an enemy at the door after which somebody should go.
pub(super) const QUIET: f64 = 100.0;

/// On its way there already.
fn bound(e: &Seen, p: P) -> bool {
    matches!(e.order, Order::AttackMove { x, z } if gap((f64::from(x) / 1000.0, f64::from(z) / 1000.0), p) < 14.0)
}

impl Game {
    /// What a gun nest counts for, for each of what it cost. Less and less once
    /// the final offensive is on.
    fn dug_in(&self) -> f64 {
        DUG_IN / (1.0 + self.final_offensive() as f64 / 100.0)
    }

    /// Keep count of who is under attack and who is somebody's target: bots
    /// see to it that nobody, person or bot, is left alone for long, or has
    /// everybody on him.
    pub(crate) fn watch_pressure(&mut self) {
        if self.tick % 60 != 0 || self.bots.is_empty() {
            return;
        }
        let armed: Vec<(u8, P, i32)> = self
            .entities
            .values()
            .filter(|e| e.kind == EntityKind::Unit && e.spec.damage > 0 && e.inside.is_none())
            .map(|e| (self.players[e.owner].team, at(e), e.spec.cost))
            .collect();
        let mut held: BTreeMap<usize, Vec<P>> = BTreeMap::new();
        for e in self.entities.values().filter(|e| e.kind == EntityKind::Building && e.spec.cost >= 300 && !civ::is_civ(e) && e.catalog_id.as_deref() != Some(materials::MINE)) {
            held.entry(e.owner).or_default().push(at(e));
        }
        for (&q, spots) in &held {
            let team = self.players[q].team;
            let force: i32 = armed.iter().filter(|a| a.0 != team && spots.iter().any(|s| gap(*s, a.1) < 40.0)).map(|a| a.2).sum();
            if force >= 1000 {
                self.players[q].door_at = self.tick;
            }
        }
        for o in &self.objectives {
            if let Some(q) = o.owner {
                held.entry(q).or_default().push((f64::from(o.x) / 1000.0, f64::from(o.z) / 1000.0));
            }
        }
        for (q, spots) in held {
            let team = self.players[q].team;
            let force: i32 = armed.iter().filter(|a| a.0 != team && spots.iter().any(|s| gap(*s, a.1) < 40.0)).map(|a| a.2).sum();
            if force >= 700 {
                self.players[q].pressed_at = self.tick;
            }
        }
        let after: Vec<usize> = self.bots.values().filter_map(|b| b.foe).collect();
        for q in after {
            self.players[q].hunted += 1;
        }
    }

    /// Early on three trucks are a lesson, all of them the end of a match that
    /// goes on for another ten minutes: after the third, bots leave the rest of
    /// that side's trucks alone for two minutes. From minute ten on it takes
    /// more of them and buys less time, and by sixteen nobody is spared.
    pub(crate) fn count_truck(&mut self, killer: usize, e: &Entity) {
        let tick = self.tick;
        let minute = u64::from(TICKS_PER_SECOND) * 60;
        if tick > minute * 16 || !self.bots.contains_key(&killer) || !truck(e) {
            return;
        }
        let over = tick.saturating_sub(minute * 10);
        let p = &mut self.players[e.owner];
        p.trucks_shot = (if tick - p.trucks_shot.1 > minute * 2 { 1 } else { p.trucks_shot.0 + 1 }, tick);
        if u64::from(p.trucks_shot.0) >= 3 + over / minute {
            p.trucks_shot.0 = 0;
            p.trucks_safe = tick + minute * 2 - over / 6;
        }
    }

    /// Whether bots are to keep off this player's trucks for now.
    pub(super) fn trucks_safe(&self, q: usize) -> bool {
        self.tick < self.players[q].trucks_safe
    }

    /// Builders bots don't shoot at for now: somebody's only one, at home.
    pub(crate) fn last_builders(&self) -> BTreeSet<EntityId> {
        if self.bots.is_empty() || self.tick as f64 > GENTLE * f64::from(TICKS_PER_SECOND) {
            return BTreeSet::new();
        }
        let mut by: BTreeMap<usize, Vec<&Entity>> = BTreeMap::new();
        for e in self.entities.values().filter(|e| e.kind == EntityKind::Unit && abilities::unit_def(e).is_some_and(|d| d["role"] == "builder")) {
            by.entry(e.owner).or_default().push(e);
        }
        by.iter().filter(|(q, b)| b.len() == 1 && self.bot_home(**q).is_some_and(|h| gap(at(b[0]), h) < 55.0)).map(|(_, b)| b[0].id).collect()
    }

    /// Whose turn it is to visit a person's base, and how strong at most: until
    /// the finish somebody comes every two minutes or so, with less than what
    /// stands there to meet him, a little more each time. The nearest goes, the
    /// next one if he can't. Then how long it has been due, and what will do.
    pub(super) fn bot_call(&self, owner: usize, level: u8, a: &BotMemory, homes: &BTreeMap<usize, P>, start: P, able: f64, t: f64) -> Option<(usize, f64, f64, f64)> {
        if level < 2 || t > turns(level) {
            return None;
        }
        let sec = |tick: u64| tick as f64 / f64::from(TICKS_PER_SECOND);
        let mut best: Option<(usize, f64, f64, f64)> = None;
        for (&q, &home) in homes.iter().filter(|h| self.players[*h.0].bot.is_none()) {
            let p = &self.players[q];
            let others = || self.bots.iter().filter(|&(&o, _)| o != owner && self.players[o].team != p.team && !self.players[o].defeated && self.players[o].bot.is_some_and(|l| l >= 2));
            // One at a time: whoever is with him has him to himself.
            if others().any(|o| o.1.call == Some(q)) {
                continue;
            }
            let way = a.rivals.get(&q).map_or(0.0, |r| r.way).max(gap(start, home));
            let march = way / 5.5;
            let due = if p.calls == 0 {
                // Helicopters are there in half the time.
                FIRST_CALL + (q * 23 % 50) as f64 - march * 0.45
            } else {
                // Others passing by put a visit off, but not for long.
                let last = sec(p.called_at) + march;
                sec(p.door_at).min(last + 60.0).max(last) + if t < 720.0 { EARLY_CALLS } else { CALLS } - march
            };
            let nearer = others().filter(|(o, _)| self.bot_start(**o).is_some_and(|s| gap(s, home) < gap(start, home))).count();
            let over = t - due - nearer as f64 * 12.0;
            if over < if nearer == 0 { -35.0 } else { 0.0 } || best.is_some_and(|b| b.2 >= over) {
                continue;
            }
            let (mut whole, mut there, mut guns) = (0.0, 0.0, 0.0);
            for e in self.entities.values().filter(|e| e.owner == q && e.spec.damage > 0 && e.construction.is_none()) {
                if e.kind == EntityKind::Building {
                    guns += force(e);
                } else {
                    whole += force(e);
                    there += if gap(at(e), home) < 75.0 { force(e) } else { 0.0 };
                }
            }
            let share = (0.7 + 0.07 * f64::from(p.calls)).min(0.9);
            let fair = ((there + guns * 0.3).max(whole * 0.6) * share).max(if t < 720.0 { 1100.0 } else { 3000.0 });
            let most = self.visit_most(q, level, t).unwrap_or(fair);
            // Too weak for it, and not for want of a minute: somebody else, later.
            // Who is a match for everybody still gets a visit now and then.
            if over < 60.0 || able > fair * (0.6 - over / 600.0).clamp(0.15, 0.5) {
                best = Some((q, most, over, fair.min(most)));
            }
        }
        best
    }

    /// How much may go for a person at once from minute twelve on: a good deal
    /// more than what he has, and enough to hurt somebody with next to nothing.
    /// From minute twenty the limit runs out, by twenty-five there is none.
    pub(super) fn visit_most(&self, q: usize, level: u8, t: f64) -> Option<f64> {
        if self.players[q].bot.is_some() || level < 2 || !(720.0..1500.0).contains(&t) {
            return None;
        }
        let has: f64 = self.entities.values().filter(|e| e.owner == q && e.spec.damage > 0 && e.construction.is_none()).filter(|e| e.kind == EntityKind::Unit || abilities::unit_def(e).is_some_and(|d| d["w"]["ag"] != false)).map(force).sum();
        let (much, least) = if level >= 3 { (2.0, 4000.0) } else { (1.5, 3000.0) };
        // Not all of it from one second to the next.
        let much = 1.0 + (much - 1.0) * ((t - 720.0) / 180.0).min(1.0);
        Some((has * much).max(least + (t.min(1200.0) - 720.0) * 4.0) * (1.0 + (t - 1200.0).max(0.0) / 75.0))
    }

    /// Where a visit hurts and has a chance: the building with the fewest of
    /// theirs about, not too far round, and not the headquarters. With a small
    /// group a truck will do or a pump, and only where `most` is too much for
    /// whoever stands there.
    pub(super) fn soft_spot(&self, team: u8, foe: usize, from: P, most: Option<f64>) -> Option<EntityId> {
        let dug = self.dug_in();
        let armed: Vec<(P, f64)> = self.entities.values().filter(|e| e.owner == foe && e.spec.damage > 0 && e.construction.is_none()).map(|e| (at(e), force(e) * if e.kind == EntityKind::Building { dug } else { 1.0 })).collect();
        self.entities
            .values()
            .filter(|e| e.owner == foe && (e.kind == EntityKind::Building && e.spec.damage <= 0 && e.spec.cost >= 300 && !civ::is_civ(e) || most.is_some() && truck(e) && !self.trucks_safe(foe)))
            .filter(|e| !self.hidden(team, e))
            .filter(|e| abilities::unit_def(e).is_some_and(|d| d["role"] != "hq" && (most.is_some() || d["role"] != "derrick")))
            .map(|e| (e, armed.iter().filter(|a| gap(a.0, at(e)) < 32.0).map(|a| a.1).sum::<f64>()))
            .filter(|(_, there)| most.is_none_or(|m| *there < m * 0.8))
            .map(|(e, there)| (there / 100.0 + gap(from, at(e)) * 0.6 - if truck(e) { 25.0 } else { 0.0 }, e.id))
            .min_by(|p, q| p.0.total_cmp(&q.0).then(p.1.cmp(&q.1)))
            .map(|b| b.1)
    }

    /// Whether a raid may go to this player's now. All bots share one book for
    /// a person: nothing sets out for him that would arrive with something else
    /// or within a minute of it, and raids only fill a long gap between visits,
    /// one at a time, however late it is.
    pub(super) fn calm_at(&self, owner: usize, a: &BotMemory, q: usize, level: u8, t: f64) -> bool {
        if self.players[q].bot.is_some() || level < 2 {
            return true;
        }
        if self.bots.iter().any(|(&o, b)| o != owner && b.raid_foe == Some(q) && b.raid_until > t && b.stance.values().any(|s| *s == Stance::Raid)) {
            return false;
        }
        t > turns(level) || t - self.players[q].door_at.max(self.players[q].called_at) as f64 / f64::from(TICKS_PER_SECOND) > 150.0 && t > FIRST_CALL + 60.0 && a.call != Some(q) && !self.bots.iter().any(|(&o, b)| o != owner && b.call == Some(q))
    }

    /// The bot whose base takes the least to attack.
    pub(super) fn bot_weakest(&self, a: &BotMemory, team: u8, homes: &BTreeMap<usize, P>) -> Option<usize> {
        homes
            .iter()
            .filter(|h| self.players[*h.0].bot.is_some())
            .map(|(&q, &home)| (self.bot_need(team, q, self.bot_match(a, q), home), q))
            .min_by(|p, q| p.0.total_cmp(&q.0).then(p.1.cmp(&q.1)))
            .map(|b| b.1)
    }

    /// Without headquarters and works only its builders keep a side in the
    /// match, and the game shows them to everybody: the nearest in sight.
    pub(super) fn last_hope(&self, team: u8, foe: usize, from: P) -> Option<(f64, f64, EntityId)> {
        if !self.players[foe].exposed {
            return None;
        }
        self.entities
            .values()
            .filter(|e| e.owner == foe && e.kind == EntityKind::Unit && self.sees(team, e) && abilities::unit_def(e).is_some_and(|d| d["role"] == "builder"))
            .min_by(|p, q| gap(at(p), from).total_cmp(&gap(at(q), from)).then(p.id.cmp(&q.id)))
            .map(|e| (at(e).0, at(e).1, e.id))
    }

    /// Somebody who is as good as beaten: less than a quarter of the strongest
    /// army left and nothing that trains units away from home. The nearest
    /// strong bot goes and ends it, at a person's not before minute twenty.
    pub(super) fn bot_prey(&self, owner: usize, level: u8, homes: &BTreeMap<usize, P>, start: P, t: f64) -> Option<usize> {
        if level < 2 || t < late(level) {
            return None;
        }
        let mut army: BTreeMap<usize, f64> = BTreeMap::new();
        for e in self.entities.values().filter(|e| e.kind == EntityKind::Unit && e.spec.damage > 0 && !self.players[e.owner].defeated) {
            *army.entry(e.owner).or_default() += force(e);
        }
        let of = |q: usize| army.get(&q).copied().unwrap_or(0.0);
        let top = army.values().copied().fold(0.0, f64::max);
        if of(owner) < top * 0.5 {
            return None;
        }
        let works = |q: usize, home: P| self.entities.values().any(|e| e.owner == q && e.kind == EntityKind::Building && gap(at(e), home) > 90.0 && abilities::unit_def(e).is_some_and(|d| matches!(d["role"].as_str(), Some("barracks" | "factory" | "airfield"))));
        homes
            .iter()
            .filter(|&(&q, &home)| (self.players[q].bot.is_some() || t > turns(level)) && of(q) < top * 0.25 && !works(q, home))
            .filter(|&(&q, &home)| {
                let nearer = |o: usize| self.bot_start(o).is_some_and(|s| gap(s, home) < gap(start, home));
                !self.bots.keys().any(|&o| o != owner && o != q && self.players[o].team != self.players[q].team && !self.players[o].defeated && of(o) >= top * 0.5 && nearer(o))
            })
            .min_by(|p, q| gap(*p.1, start).total_cmp(&gap(*q.1, start)))
            .map(|h| *h.0)
    }

    /// How long nobody has been at this player's door, seconds.
    pub(super) fn quiet(&self, q: usize, t: f64) -> f64 {
        t - (self.players[q].pressed_at as f64 / f64::from(TICKS_PER_SECOND)).max(130.0)
    }

    /// Whether a raid from `base` is due at this player's: it should be there
    /// before two and a half minutes have gone by in peace.
    pub(super) fn lonely(&self, q: usize, base: P, home: P, t: f64) -> bool {
        let quiet = self.quiet(q, t);
        quiet > 45.0 && quiet + gap(base, home) * 1.3 / 6.0 > QUIET * 1.3
    }

    /// Bring the picture of every enemy up to date. `own` is what the bot's
    /// army is worth.
    pub(super) fn bot_scan(&self, owner: usize, a: &mut BotMemory, enemies: &[usize], own: f64, t: f64) {
        let dt = (t - a.scan_at).clamp(0.0, 10.0);
        a.scan_at = t;
        let team = self.players[owner].team;
        a.rivals.retain(|q, _| enemies.contains(q));
        // Army in sight, guns and a strategic weapon ever seen, and how many of
        // the buildings we know of are in sight.
        let mut now: BTreeMap<usize, (f64, f64, bool, [u32; 2])> = enemies.iter().map(|&q| (q, (0.0, 0.0, false, [0; 2]))).collect();
        for e in self.entities.values() {
            let Some(n) = now.get_mut(&e.owner) else { continue };
            if e.kind == EntityKind::Unit {
                if e.spec.damage > 0 && self.sees(team, e) {
                    n.0 += f64::from(e.spec.cost);
                }
            } else if e.construction.is_none() && self.explored(team, e.x, e.z) {
                if e.spec.damage > 0 {
                    n.1 += f64::from(e.spec.cost);
                }
                n.2 |= abilities::unit_def(e).is_some_and(|d| d["role"] == "super");
                n.3[0] += 1;
                n.3[1] += u32::from(self.sees(team, e));
            }
        }
        let mine = self.entities.values().filter(|e| e.owner == owner && e.kind == EntityKind::Building).count().max(4) as f64;
        let points = self.bot_points();
        let ground = |q: usize| points.get(&q).copied().unwrap_or(0) as f64 + 5.0;
        for (q, (seen, guns, big, [known, open])) in now {
            let taken = self.players[owner].hurt_by.get(&q).copied().unwrap_or(0);
            let r = a.rivals.entry(q).or_insert(Rival { army: own, was: own, taken, killed: self.players[q].hurt_by.get(&owner).copied().unwrap_or(0), ..Rival::default() });
            let killed = self.players[q].hurt_by.get(&owner).copied().unwrap_or(0);
            r.army -= (killed - r.killed) as f64 * 0.7;
            r.killed = killed;
            // With their base in sight it is what we see there. Otherwise they
            // are taken to build as we do, more of it with more ground and less
            // with what little we left standing.
            let found = self.starts.get(q).is_none_or(|p| self.explored(team, p.0, p.1));
            let size = if found { (f64::from(known + 3) / mine).clamp(0.1, 1.0) } else { 1.0 };
            let more = (ground(q) / ground(owner)).clamp(0.9, 1.7) * size;
            let (guess, soon) = if open >= 3 && open * 3 >= known { (seen * 1.15, 12.0) } else { (own * 0.9 * more, 150.0) };
            r.army = (r.army + (guess - r.army) * dt / soon).max(seen);
            r.was += (r.army - r.was) * dt / 120.0;
            r.guns = guns;
            r.big = big;
            r.grudge = r.grudge * (1.0 - dt / 100.0) + (taken - r.taken) as f64;
            r.taken = taken;
        }
    }

    /// Strategic points per player: the sites they hold.
    fn bot_points(&self) -> BTreeMap<usize, i64> {
        let mut out = BTreeMap::new();
        for o in &self.objectives {
            if let Some(q) = o.owner {
                *out.entry(q).or_default() += super::economy::site_points(o.kind);
            }
        }
        out
    }

    /// Whom to go for. The one who has grown past everybody else is everybody's
    /// problem; otherwise whoever is near, hurt us lately and is not already
    /// busy with somebody. The weakest is not automatically next.
    pub(super) fn bot_pick(&mut self, owner: usize, level: u8, a: &mut BotMemory, homes: &BTreeMap<usize, P>, start: P, strike: f64, t: f64) -> Option<usize> {
        if homes.len() < 2 {
            return homes.keys().next().copied();
        }
        // People have their turns (`bot_call`): in between, bots are at each other.
        let bots: BTreeMap<usize, P> = homes.iter().filter(|h| level >= 2 && t < turns(level) && self.players[*h.0].bot.is_some()).map(|(q, h)| (*q, *h)).collect();
        if bots.len() == 1 {
            return bots.keys().next().copied();
        }
        let homes = if bots.is_empty() { homes } else { &bots };
        let team = self.players[owner].team;
        // (their side is ours, whom they are after, whether they are there)
        let others: Vec<(bool, usize, bool)> = self
            .bots
            .iter()
            .filter(|&(&q, _)| q != owner && !self.players[q].defeated)
            .filter_map(|(&q, b)| Some((self.players[q].team == team, b.foe?, b.target.is_some())))
            .collect();
        let mut far: BTreeMap<usize, f64> = BTreeMap::new();
        for (&q, &p) in homes {
            let known = a.rivals.get(&q).map_or(0.0, |r| r.way);
            let way = if known > 0.0 { known } else { self.bot_march(start, p) };
            if let Some(r) = a.rivals.get_mut(&q) {
                r.way = way;
            }
            far.insert(q, way);
        }
        let near = far.values().copied().fold(f64::MAX, f64::min).max(1.0);
        // Early on each of a team has an opponent of its own.
        let own_war = t < DUELS;
        let hunted: f64 = homes.keys().map(|&q| f64::from(self.players[q].hunted)).sum::<f64>() / homes.len() as f64;
        let points = self.bot_points();
        let held = |q: usize| points.get(&q).copied().unwrap_or(0);
        let own = weight(strike, false, held(owner));
        let power: BTreeMap<usize, f64> = homes.keys().map(|&q| (q, a.rivals.get(&q).map_or(own, |r| weight(r.army.max(r.army * 2.0 - r.was), r.big, held(q))))).collect();
        let keen = [0.0, 0.6, 1.0, 1.0][usize::from(level.min(3))];
        let mut best: Option<(f64, usize)> = None;
        for (&q, away) in &far {
            let r = a.rivals.get(&q).copied().unwrap_or_default();
            // Against the average of the others, us included.
            let rest = (power.values().sum::<f64>() - power[&q] + own) / power.len() as f64;
            let lead = power[&q] / rest.max(1000.0);
            let ahead = if t < DUELS { 0.0 } else { (lead - 1.2).clamp(0.0, 1.2) };
            let mut score = -0.5 * (away / near - 1.0).min(3.0);
            score += keen * (ahead * 1.6 + (r.grudge / 4000.0).min(1.0) * 0.8);
            // The beaten ones go first when it is about finishing.
            let last = t > late(level);
            if last {
                score += keen * (1.0 - lead).clamp(0.0, 0.7) * 2.4;
            }
            if r.spared(level, strike / 0.75, t) {
                score -= 1.2;
            }
            // Nobody gets to build in peace for long, and nobody has to take
            // much more than his share, short of the leader.
            score += (self.quiet(q, t) / QUIET).clamp(0.0, 3.0) * 0.7;
            let share = (f64::from(self.players[q].hunted) / hunted.max(30.0) - 1.0).clamp(-0.6, 1.0);
            score -= share * if ahead > LED || last { 0.5 } else { 1.8 };
            // Nobody storms a fortress alone, and an open door invites.
            let odds = strike / (r.army * 0.7 + r.guns * self.dug_in()).max(1.0);
            score += keen * ((odds - 1.3).clamp(0.0, 0.8) * 0.5 - (0.9 - odds).clamp(0.0, 0.9));
            for &(ally, foe, there) in &others {
                if foe == q {
                    score += match (ally, level >= 2) {
                        (true, _) if own_war => -2.0,
                        (true, true) => 0.5,
                        (true, false) => -0.4,
                        // Everybody may join in against the leader.
                        (false, _) if ahead > LED => 0.4 * keen,
                        (false, _) if there && t < ALONE => -3.0,
                        (false, _) if last => -0.3,
                        (false, _) => -1.3,
                    };
                }
            }
            if a.foe == Some(q) && r.hit_at < a.foe_at {
                score += if t - a.foe_at < 150.0 || own_war && others.iter().any(|o| o.0) { 0.9 } else { 0.35 };
            }
            score += self.bot_random() * 0.35;
            if best.is_none_or(|b| score > b.0) {
                best = Some((score, q));
            }
        }
        best.map(|b| b.1)
    }

    /// What a limited attack on `foe` weighs itself against. Never more than
    /// they really have: a bot that is wrong about that must not run them over.
    pub(super) fn bot_match(&self, a: &BotMemory, foe: usize) -> f64 {
        let army: f64 = self.entities.values().filter(|e| e.owner == foe && e.kind == EntityKind::Unit).filter(|e| e.spec.damage > 0).map(force).sum();
        a.rivals.get(&foe).map_or(army, |r| r.army.min(army + 1500.0))
    }

    /// Whether another side's attack is on its way to `foe` early in a match.
    pub(super) fn bot_queue(&self, owner: usize, foe: usize, t: f64) -> bool {
        let team = self.players[owner].team;
        t < ALONE && self.bots.iter().any(|(&q, b)| self.players[q].team != team && !self.players[q].defeated && b.foe == Some(foe) && b.target.is_some())
    }

    /// What it takes to win at `target` against `foe` with an army worth this.
    pub(super) fn bot_need(&self, team: u8, foe: usize, army: f64, target: P) -> f64 {
        let guns: f64 = self
            .entities
            .values()
            .filter(|e| e.owner == foe && e.kind == EntityKind::Building && e.spec.damage > 0 && e.construction.is_none())
            .filter(|e| gap(at(e), target) < 34.0 && self.explored(team, e.x, e.z))
            .map(force)
            .sum();
        // Part of their army is somewhere else, and more so if they are at war,
        // most of all with an attack on right now.
        let busy: f64 = self.bots.values().filter(|b| b.foe == Some(foe)).map(|b| if b.target.is_some() { 0.2 } else { 0.1 }).sum();
        army * (0.8 - busy).max(0.35) + guns * self.dug_in()
    }

    /// What fights near these units, ours (the side's) and theirs, as far as it
    /// can be seen.
    pub(super) fn bot_odds(&self, team: u8, group: &[&Seen]) -> (f64, f64) {
        let step = group.len().div_ceil(8).max(1);
        let spots: Vec<P> = group.iter().step_by(step).map(|e| (e.x, e.z)).collect();
        let (mut ours, mut theirs) = (0.0, 0.0);
        let dug = self.dug_in();
        for e in self.entities.values() {
            if e.spec.damage <= 0 || e.inside.is_some() || e.construction.is_some() || civ::is_civ(e) || !spots.iter().any(|p| gap(*p, at(e)) < 34.0) {
                continue;
            }
            let k = if e.kind == EntityKind::Building { dug } else { 1.0 };
            if self.players[e.owner].team == team {
                ours += force(e) * k;
            } else if self.sees(team, e) {
                theirs += force(e) * k;
            }
        }
        (ours, theirs)
    }

    /// Enemies in sight near what the bot owns, the worst of them first: how
    /// strong they are where they stand thickest, and what they are at.
    pub(super) fn bot_danger(&self, owner: usize, base: P) -> Option<Danger> {
        let team = self.players[owner].team;
        let own: Vec<P> = self
            .entities
            .values()
            .filter(|e| e.owner == owner)
            .filter(|e| match abilities::unit_def(e).and_then(|d| d["role"].as_str()) {
                Some("hauler" | "builder") => true,
                Some("derrick") => false,
                _ => e.kind == EntityKind::Building && !civ::is_civ(e),
            })
            .map(at)
            .collect();
        let near = |p: P| own.iter().map(|o| gap(*o, p)).fold(f64::MAX, f64::min);
        let foes: Vec<(P, f64)> = self
            .entities
            .values()
            .filter(|e| e.kind == EntityKind::Unit && e.spec.damage > 0 && self.players[e.owner].team != team && self.sees(team, e))
            // Nobody has reported them yet.
            .filter(|e| !self.unheard(owner, e.x, e.z))
            .map(|e| (at(e), force(e), f64::from(e.spec.range_milli) / 1000.0))
            // Guns that reach us count from further off.
            .filter(|(p, _, reach)| near(*p) < reach.clamp(24.0, 60.0) + 12.0)
            .map(|(p, v, _)| (p, v))
            .collect();
        foes.iter()
            .map(|&(p, _)| (p, foes.iter().filter(|f| gap(f.0, p) < 28.0).map(|f| f.1).sum::<f64>()))
            .map(|(p, v)| (v / (1.0 + gap(p, base) / 80.0), p, v))
            .max_by(|x, y| x.0.total_cmp(&y.0))
            .map(|(_, p, v)| {
                let hit = own.iter().copied().min_by(|x, y| gap(*x, p).total_cmp(&gap(*y, p))).unwrap_or(base);
                Danger { at: p, force: v, from: hit }
            })
    }

    /// Meet a danger near home with as much as it takes: a patrol for a scout,
    /// everybody for an army, and behind the own guns when it is too strong.
    pub(super) fn bot_guard(&mut self, owner: usize, a: &BotMemory, home: &[&Seen], d: &Danger, base: P) {
        let ready = |e: &Seen| !matches!(a.stance.get(&e.id), Some(Stance::Attack | Stance::Landing | Stance::Raid | Stance::Hold | Stance::Capture | Stance::Ground));
        let mut us: Vec<&Seen> = home.iter().copied().filter(|e| ready(e)).collect();
        us.sort_by(|p, q| gap((p.x, p.z), d.at).total_cmp(&gap((q.x, q.z), d.at)).then(p.id.cmp(&q.id)));
        let all: f64 = us.iter().map(|e| strength(e)).sum();
        // Too many of them: fight where the turrets are.
        let spot = if d.force > all * 1.7 && gap(d.at, base) > 45.0 { ((d.from.0 + base.0) / 2.0, (d.from.1 + base.1) / 2.0) } else { d.at };
        let back = super::playbook::of(&self.players[owner].general).is_some_and(|b| b.guns_back());
        let mut sent = 0.0;
        let mut ids = Vec::new();
        for (k, e) in us.iter().enumerate() {
            if k >= 2 && sent > d.force * 1.8 {
                break;
            }
            sent += strength(e);
            let reach = e.def["w"]["range"].as_f64().unwrap_or(0.0) * 0.8;
            if back && e.def["w"]["minRange"].as_f64().unwrap_or(0.0) > 0.0 {
                // On the line between them and home, no nearer than it takes.
                let far = gap(d.at, base).max(1.0);
                let k = reach.min(far) / far;
                let p = (d.at.0 + (base.0 - d.at.0) * k, d.at.1 + (base.1 - d.at.1) * k);
                let now = gap((e.x, e.z), d.at);
                if !e.targeting() && (now > reach + 6.0 || now < reach * 0.5) && !bound(e, p) {
                    let (x, z) = milli(p);
                    let _ = self.command(owner, Command::AttackMove { ids: vec![e.id], x, z });
                }
                continue;
            }
            let there = gap((e.x, e.z), spot) < 10.0;
            let going = matches!(e.order, Order::AttackMove { x, z } if gap((f64::from(x) / 1000.0, f64::from(z) / 1000.0), spot) < 14.0);
            if !e.targeting() && !there && !going && !matches!(e.order, Order::Enter { .. }) {
                ids.push(e.id);
            }
        }
        if !ids.is_empty() {
            let (x, z) = milli(spot);
            let _ = self.command(owner, Command::AttackMove { ids, x, z });
        }
    }
}
