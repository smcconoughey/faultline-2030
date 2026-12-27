//! Logistics strain (army upkeep past what the supply chain carries) and
//! strategic points (hold more oil than anyone else from minute twelve and
//! fill a meter to win). `updStrain`, `updVP`, `STRAIN` and `VP` in sim.js
//! and data.js; the Coalition Logistics AI purchase (`buy logi`).

use super::abilities::unit_def;
use super::ai::{BotMemory, Seen};
use super::{distance_sq, Command, EntityId, EntityKind, Game, GameError, GameEvent, HaulPhase, ObjectiveKind, Order, ResourcePile, TICKS_PER_SECOND};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// Strain is meant to bite early: one depot carries a first wave (about
// $9k of army), and every army past that pays for it in cash and in slower
// factories. More depots (or the Coalition Logistics AI) push it back, so
// an army that wants to grow has to grow its supply chain with it.
pub const STRAIN_FREE: i64 = 7_000;
pub const STRAIN_DEPOT: i64 = 2_000;
pub const STRAIN_LOGI: i64 = 4_000;
pub const STRAIN_HEAD: i64 = 150;
pub const STRAIN_STEP: i64 = 6_000;
/// Per-minute upkeep rate by band, in thousandths of the overage.
pub const STRAIN_RATE: [i64; 3] = [60, 100, 150];
/// Production slowdown by band, in percent (band I pays cash only).
pub const STRAIN_SLOW: [u32; 4] = [0, 0, 25, 50];
const LOGI_COST: i32 = 800;
/// This near a depot supplies count as being by it, in metres.
const BY_DEPOT: f64 = 40.0;

const VP_DERRICK: i64 = 1;
const VP_FORT: i64 = 2;
const VP_REFINERY: i64 = 3;
/// Radar, hospital, command bunker.
const VP_POST: i64 = 2;
const VP_PORT: i64 = 2;
const VP_LANDMARK: i64 = 4;
const VP_START: u64 = 720;
const VP_PER: i64 = 400;
/// How far past a site's capture circle an army has to stand to cut off its
/// points (milli-metres).
const VP_CONTEST: i32 = 10_000;
/// Meter levels that are announced.
const VP_MARKS: [i64; 4] = [25, 50, 80, 90];

/// One player's supply strain, refreshed every second.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Strain {
    /// Army value counted against the supply chain.
    pub value: i64,
    pub free: i64,
    pub over: i64,
    /// 0 (fine) to 3.
    pub band: u8,
    /// Upkeep per minute.
    pub per_min: i64,
    /// Thousandths of a credit owed but not yet paid.
    acc: i64,
    /// Highest band announced since the last time the army was within limits.
    top: u8,
}

/// Strategic points state (`G.vp`).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct StrategicPoints {
    pub on: bool,
    /// Points held right now, by team.
    pub held: BTreeMap<u8, i64>,
    /// Meter, by team.
    pub score: BTreeMap<u8, i64>,
    pub total: i64,
    pub goal: i64,
    pub lead: Option<u8>,
    /// Sites whose holder gets no points right now: enemy troops stand on
    /// them and none of the holder's do.
    #[serde(default)]
    pub contested: Vec<u32>,
}

fn at(p: &ResourcePile) -> (f64, f64) {
    (f64::from(p.x) / 1000.0, f64::from(p.z) / 1000.0)
}

/// Whether a production line skips this tick under strain `band`
/// (`STRAIN_SLOW` percent of ticks, spread evenly).
pub(crate) fn strain_skips(band: u8, tick: u64) -> bool {
    match STRAIN_SLOW[usize::from(band.min(3))] {
        0 => false,
        25 => tick % 4 == 3,
        _ => tick % 2 == 1,
    }
}

/// Strategic points a second for whoever holds a site.
pub(super) fn site_points(kind: ObjectiveKind) -> i64 {
    match kind {
        ObjectiveKind::Refinery => VP_REFINERY,
        ObjectiveKind::Port | ObjectiveKind::HeavyGun | ObjectiveKind::Pad | ObjectiveKind::Lockhouse | ObjectiveKind::Mine | ObjectiveKind::Fab => VP_PORT,
        ObjectiveKind::Landmark => VP_LANDMARK,
        ObjectiveKind::Derrick | ObjectiveKind::Depot | ObjectiveKind::Battery => VP_DERRICK,
        ObjectiveKind::Radar | ObjectiveKind::Hospital | ObjectiveKind::Bunker => VP_POST,
        ObjectiveKind::Airhead | ObjectiveKind::Armsworks | ObjectiveKind::Bank => VP_REFINERY,
    }
}

impl Game {
    /// Give Hard and Brutal computers their bonus income and production speed
    /// (before the first tick).
    pub fn set_ai_bonus(&mut self, on: bool) {
        self.ai_bonus = on;
    }

    /// Turn strategic points on or off (before the first tick).
    pub fn set_strategic_points(&mut self, on: bool) {
        self.vp = StrategicPoints {
            on,
            ..Default::default()
        };
    }

    /// Coalition Logistics AI: more supply capacity, needs a Joint Ops Center.
    pub(crate) fn buy_logistics(&mut self, owner: usize) -> Result<(), GameError> {
        let p = &self.players[owner];
        if !p.faction.has_trait("logi")
            || p.logi
            || p.credits < LOGI_COST
            || !self.has_completed_role(owner, "tech")
        {
            return Err(GameError::InvalidCommand);
        }
        let p = &mut self.players[owner];
        p.credits -= LOGI_COST;
        p.logi = true;
        self.events.push(GameEvent::DoctrineChosen {
            owner,
            id: "logi".into(),
            name: "Logistics AI".into(),
        });
        Ok(())
    }

    /// Once a second.
    pub(crate) fn update_economy(&mut self) {
        if self.tick % u64::from(TICKS_PER_SECOND) != 7 || self.map.is_none() {
            return;
        }
        for owner in 0..self.players.len() {
            if !self.players[owner].defeated {
                self.update_strain(owner);
            }
        }
        self.dig_material();
        if self.vp.on {
            self.update_vp();
        }
    }

    fn update_strain(&mut self, owner: usize) {
        let mut value = 0i64;
        let mut depots = 0i64;
        for e in self.entities.values().filter(|e| e.owner == owner) {
            let d = unit_def(e);
            if e.kind == EntityKind::Unit {
                if d.is_some_and(|d| !d["role"].is_null() || !d["auto"].is_null()) || super::landpad::free_of_supply(d) || super::edges::fires::is_dummy(e) {
                    continue;
                }
                value += d.and_then(|d| d["cost"].as_f64()).unwrap_or(0.0) as i64 + STRAIN_HEAD;
            } else if e.construction.is_none() && d.is_some_and(|d| d["role"] == "depot") {
                depots += 1;
            }
        }
        let p = &self.players[owner];
        let free = STRAIN_FREE + depots * STRAIN_DEPOT + if p.logi { STRAIN_LOGI } else { 0 };
        let over = (value - free).max(0);
        let band: u8 = if over <= 0 {
            0
        } else if over <= STRAIN_STEP {
            1
        } else if over <= STRAIN_STEP * 2 {
            2
        } else {
            3
        };
        let per_min = if band > 0 {
            (over * STRAIN_RATE[usize::from(band) - 1] + 500) / 1000
        } else {
            0
        };
        if band > p.strain.band && band > p.strain.top {
            self.players[owner].strain.top = band;
            self.events.push(GameEvent::Strain { owner, band });
        }
        let st = &mut self.players[owner].strain;
        if band == 0 {
            st.top = 0;
        }
        st.value = value;
        st.free = free;
        st.over = over;
        st.band = band;
        st.per_min = per_min;
        st.acc += per_min * 1000 / 60;
        let p = &mut self.players[owner];
        let pay = (p.strain.acc / 1000).min(i64::from(p.credits.max(0)));
        if pay > 0 {
            p.credits -= pay as i32;
            p.upkeep += pay;
        }
        p.strain.acc -= (p.strain.acc / 1000) * 1000;
    }

    /// Every depot brings a truck of its own. Those put up for the army's sake
    /// must not empty the map the sooner, for everybody on it: a bot works no
    /// more trucks than it would without them, and the others wait at the base
    /// until one is lost.
    pub(super) fn bot_spare_trucks(&mut self, owner: usize, a: &mut BotMemory, haulers: &[&Seen], extra: bool, want: usize, base: (f64, f64)) {
        a.benched.retain(|id| haulers.iter().any(|h| h.id == *id));
        let mut working: Vec<&Seen> = haulers.iter().copied().filter(|h| !a.benched.contains(&h.id)).collect();
        if !extra {
            a.trucks = working.len();
            return;
        }
        let most = a.trucks.min(working.len()).max(want);
        a.trucks = most;
        for _ in working.len()..most {
            a.benched.pop();
        }
        // The newest first, and nobody with a load on.
        working.sort_by_key(|h| std::cmp::Reverse(h.id));
        let empty = |h: &&&Seen| h.idle() || matches!(h.order, Order::Haul { phase: HaulPhase::ToPile, .. });
        let over = working.len().saturating_sub(most);
        a.benched.extend(working.iter().filter(empty).take(over).map(|h| h.id));
        let gap = |h: &Seen| super::exact_hypot(h.x - base.0, h.z - base.1);
        let ids: Vec<EntityId> = haulers.iter().filter(|h| a.benched.contains(&h.id) && (matches!(h.order, Order::Haul { .. }) || h.idle() && gap(h) > 32.0)).map(|h| h.id).collect();
        if !ids.is_empty() {
            let at = |v: f64| (v * 1000.0) as i32;
            let _ = self.command(owner, Command::Move { ids, x: at(base.0 - 14.0 * base.0.signum()), z: at(base.1 + 14.0 * base.1.signum()) });
        }
    }

    /// The supplies to go on with once those by our depots are nearly gone: on
    /// our side of the map, the further from everybody else the better.
    pub(super) fn next_pile(&self, owner: usize, base: (f64, f64), foes: &[(f64, f64)]) -> Option<(f64, f64)> {
        let depots = self.drop_points(owner, false);
        let near = |p: &ResourcePile| depots.iter().any(|d| super::exact_hypot(d.0 - at(p).0, d.1 - at(p).1) < BY_DEPOT);
        if self.piles.iter().filter(|p| near(p)).map(|p| p.amount).sum::<i32>() > 9000 {
            return None;
        }
        let team = self.players[owner].team;
        self.piles
            .iter()
            .filter(|p| p.amount > 4000 && !near(p))
            .filter_map(|p| {
                let ((x, z), gap) = (at(p), |q: (f64, f64)| super::exact_hypot(q.0 - at(p).0, q.1 - at(p).1));
                let theirs = foes.iter().map(|f| gap(*f)).fold(400.0, f64::min);
                let watched = self.entities.values().any(|e| e.spec.damage > 0 && self.players[e.owner].team != team && distance_sq(e.x, e.z, p.x, p.z) < 34_000_i64.pow(2) && self.sees(team, e));
                (gap(base) + 25.0 < theirs && !watched).then_some((gap(base) - theirs * 0.6, x, z))
            })
            .min_by(|p, q| p.0.total_cmp(&q.0))
            .map(|b| (b.1, b.2))
    }

    /// Where trucks can unload.
    fn drop_points(&self, owner: usize, done: bool) -> Vec<(f64, f64)> {
        self.entities
            .values()
            .filter(|e| e.owner == owner && e.kind == EntityKind::Building && !(done && e.construction.is_some()))
            .filter(|e| unit_def(e).is_some_and(|d| d["role"] == "depot" || d["role"] == "hq"))
            .map(|e| (f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0))
            .collect()
    }

    /// Trucks on a long way to a pile go to one that has a depot of ours by it.
    pub(super) fn bot_short_ways(&mut self, owner: usize, haulers: &[&Seen]) {
        let depots = self.drop_points(owner, true);
        let near = |p: &&ResourcePile| p.amount > 0 && depots.iter().any(|d| super::exact_hypot(d.0 - at(p).0, d.1 - at(p).1) < BY_DEPOT);
        let good: Vec<(u32, (f64, f64))> = self.piles.iter().filter(near).map(|p| (p.id, at(p))).collect();
        let mut go: BTreeMap<u32, Vec<EntityId>> = BTreeMap::new();
        for h in haulers {
            let Order::Haul { pile: Some(p), phase: HaulPhase::ToPile, .. } = h.order else { continue };
            if good.iter().any(|g| g.0 == p) {
                continue;
            }
            let way = |g: &(u32, (f64, f64))| super::exact_hypot(g.1 .0 - h.x, g.1 .1 - h.z);
            if let Some(g) = good.iter().min_by(|a, b| way(a).total_cmp(&way(b))) {
                go.entry(g.0).or_default().push(h.id);
            }
        }
        for (pile, ids) in go {
            let _ = self.command(owner, Command::Haul { ids, pile: Some(pile) });
        }
    }

    /// Whether a bot does well to put up another depot. An army far past what
    /// they carry costs it a third of its income and halves production, so one
    /// more pays for itself in minutes.
    pub(super) fn short_of_depots(&self, owner: usize, depots: usize) -> bool {
        let minutes = (self.tick / (60 * u64::from(TICKS_PER_SECOND))) as usize;
        self.players[owner].strain.over > 3_000 && depots < (1 + minutes * 5 / 8).min(7)
    }

    /// Whether the match was decided by the strategic points meter rather
    /// than by knocking every other team out.
    pub fn won_on_points(&self) -> bool {
        self.over
            && self.vp.on
            && self
                .win_team
                .is_some_and(|t| self.vp.score.get(&t).copied().unwrap_or(0) >= self.vp.goal)
    }

    /// Seconds until `team` wins on points at the current rate, if it is the
    /// team filling the meter now.
    pub fn points_eta(&self, team: u8) -> Option<i64> {
        let v = &self.vp;
        if !v.on || self.over || v.lead != Some(team) {
            return None;
        }
        let a = v.held.get(&team).copied().unwrap_or(0);
        let b = v
            .held
            .iter()
            .filter(|(t, _)| **t != team)
            .map(|(_, p)| *p)
            .max()
            .unwrap_or(0);
        let left = v.goal - v.score.get(&team).copied().unwrap_or(0);
        (a > b).then(|| (left.max(0) + (a - b) - 1) / (a - b))
    }

    /// Held derricks and refineries with enemy ground troops on them and
    /// none of the holder's: the holder's points stop until they clear them.
    /// Winning the fight around a site is enough to stop it counting.
    fn contested_sites(&self) -> Vec<u32> {
        let mut out = Vec::new();
        for o in &self.objectives {
            let Some(holder) = o.owner.filter(|p| !self.players[*p].defeated) else {
                continue;
            };
            let team = self.players[holder].team;
            let r = i64::from(o.radius + VP_CONTEST);
            let (mut foes, mut friends) = (false, false);
            for e in self.entities.values() {
                if e.kind != EntityKind::Unit
                    || e.hp <= 0
                    || e.inside.is_some()
                    || super::aircraft::airborne(e)
                    || self.players.get(e.owner).is_none_or(|p| p.defeated)
                {
                    continue;
                }
                let (dx, dz) = (i64::from(e.x - o.x), i64::from(e.z - o.z));
                if dx * dx + dz * dz > r * r {
                    continue;
                }
                if self.players[e.owner].team == team {
                    friends = true;
                    break;
                }
                foes |= e.spec.damage > 0;
            }
            if foes && !friends {
                out.push(o.id);
            }
        }
        out
    }

    fn update_vp(&mut self) {
        let teams: std::collections::BTreeSet<u8> = self.players.iter().map(|p| p.team).collect();
        let mut held: BTreeMap<u8, i64> = teams.iter().map(|t| (*t, 0)).collect();
        let mut total = 0;
        let contested = self.contested_sites();
        for o in &self.objectives {
            let w = site_points(o.kind);
            total += w;
            if contested.contains(&o.id) {
                continue;
            }
            if let Some(p) = o.owner.filter(|p| !self.players[*p].defeated) {
                *held.entry(self.players[p].team).or_default() += w;
            }
        }
        // Forts: two points for whoever holds one.
        for holder in self.fort_points() {
            total += VP_FORT;
            if let Some(p) = holder.filter(|p| !self.players[*p].defeated) {
                *held.entry(self.players[p].team).or_default() += VP_FORT;
            }
        }
        let v = &mut self.vp;
        // Only the lead over the second counts, and split more ways it is smaller.
        v.goal = (total * VP_PER * 2 / (teams.len() as i64).clamp(2, 5)).max(600);
        v.total = total;
        v.held = held.clone();
        v.contested = contested;
        if self.tick < VP_START * u64::from(TICKS_PER_SECOND) || self.over {
            return;
        }
        let (mut lead, mut a, mut b) = (None, 0, 0);
        for (t, pts) in &held {
            if *pts > a {
                b = a;
                a = *pts;
                lead = Some(*t);
            } else if *pts > b {
                b = *pts;
            }
        }
        v.lead = if a > b { lead } else { None };
        let Some(lead) = v.lead else { return };
        let goal = v.goal;
        let s = v.score.entry(lead).or_default();
        let was = *s * 100 / goal;
        *s += a - b;
        let now = *s * 100 / goal;
        for th in VP_MARKS {
            if was < th && now >= th {
                self.events.push(GameEvent::StrategicPoints {
                    team: lead,
                    pct: th as u8,
                });
            }
        }
        if now >= 100 {
            self.over = true;
            self.win_team = Some(lead);
            self.events.push(GameEvent::MatchOver { team: Some(lead) });
        }
    }
}
