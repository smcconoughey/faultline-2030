//! The war for the ground between the bases: small parties that take derricks,
//! refineries, pads, guns and strongholds, look after the good ones for a while
//! and come back for those they have lost. Waves (`waves.rs`) are another matter.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::ai::{BotMemory, Seen, Stance};
use super::levels::P;
use super::threat::strength;
use super::*;

/// A few men and their escort, out for one site.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Party {
    pub site: u32,
    pub men: Vec<EntityId>,
    pub escort: Vec<EntityId>,
    /// Closing up here first, until that second at the latest.
    pub meet: Option<(f64, f64, f64)>,
    pub since: f64,
    /// Our own site, with enemies at it.
    pub relief: bool,
    /// Off to stand at a site of ours.
    #[serde(default)]
    pub hold: bool,
}

/// What a bot remembers of a site.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct Claim {
    pub ours: bool,
    pub lost_at: f64,
    /// Not again before then, and how often it went wrong lately.
    pub wait: f64,
    pub failed: u32,
    /// What enemies were last seen there, by class and all told, and how often
    /// we came back for it since it was lost.
    #[serde(default)]
    pub saw: [f64; 4],
    #[serde(default)]
    pub tries: u32,
    /// When enemies were last near it, or since when it is ours.
    #[serde(default)]
    pub near_at: f64,
}

/// One that was ours is wanted back for this long.
const SORE: f64 = 240.0;

/// Seconds until a lost one is answered, and the span over which that varies.
const ANSWER: (f64, f64) = (38.0, 27.0);

/// After two tries for a lost one it is left alone for this long.
const ENOUGH: f64 = 120.0;

/// Quiet for this long, most of a squad goes on to the next one of an enemy.
const CALM: f64 = 90.0;

/// How near enemies have to be to matter at a site.
const NEAR: f64 = 30.0;

/// A person's site no further from his headquarters than this is part of his
/// base.
const DOORSTEP: f64 = 80.0;

fn at(e: &Entity) -> P {
    (f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0)
}

fn spot(o: &Objective) -> P {
    (f64::from(o.x) / 1000.0, f64::from(o.z) / 1000.0)
}

fn gap(a: P, b: P) -> f64 {
    exact_hypot(a.0 - b.0, a.1 - b.1)
}

fn milli(p: P) -> (i32, i32) {
    ((p.0 * 1000.0) as i32, (p.1 * 1000.0) as i32)
}

pub(super) fn worth(o: &Objective) -> f64 {
    // The great mine and the great plant.
    let rich = if o.great() { 1.5 } else { 1.0 };
    rich * match o.kind {
        ObjectiveKind::Bank => 3.0,
        ObjectiveKind::Pad | ObjectiveKind::Armsworks | ObjectiveKind::Airhead | ObjectiveKind::Mine | ObjectiveKind::Fab => 2.4,
        ObjectiveKind::Refinery => 2.2,
        ObjectiveKind::HeavyGun => 2.0,
        ObjectiveKind::Port | ObjectiveKind::Battery | ObjectiveKind::Lockhouse => 1.6,
        ObjectiveKind::Derrick | ObjectiveKind::Depot | ObjectiveKind::Radar | ObjectiveKind::Hospital | ObjectiveKind::Bunker => 1.0,
        ObjectiveKind::Landmark => 0.6,
    }
}

/// Whether the unit is on its way to `p` already.
fn bound(e: &Seen, p: P) -> bool {
    // Orders to a site end at its walls.
    matches!(e.order, Order::AttackMove { x, z } | Order::Move { x, z } if gap((f64::from(x) / 1000.0, f64::from(z) / 1000.0), p) < 11.0)
}

/// Goes along with the soldiers: on wheels or tracks, and not a gun that has to
/// stand back.
fn escorts(e: &Seen) -> bool {
    e.def["armor"] != "inf" && !e.flag("fly") && !e.flag("auton") && !e.flag("jet") && e.def["w"]["ag"] != false && e.def["w"]["minRange"].as_f64().unwrap_or(0.0) <= 0.0
}

impl Game {
    /// What stands between us and a site: enemies in sight near it and guns we
    /// know of. Nobody in sight at one they hold still means somebody may be.
    fn site_danger(&self, team: u8, p: P) -> f64 {
        self.entities
            .values()
            .filter(|e| e.spec.damage > 0 && e.hp > 0 && e.inside.is_none() && e.construction.is_none() && self.players[e.owner].team != team && !civ::is_civ(e))
            .filter(|e| gap(at(e), p) < NEAR)
            .filter(|e| if e.kind == EntityKind::Building { self.explored(team, e.x, e.z) } else { self.sees(team, e) })
            .map(|e| f64::from(e.spec.cost) * f64::from(e.hp) / f64::from(e.spec.hp.max(1)))
            .sum()
    }

    /// The big one in the middle everybody wants: worth the most, and about as
    /// far from one start as from the next.
    pub fn prize(&self) -> Option<u32> {
        let starts: Vec<P> = (0..self.players.len()).filter_map(|q| self.bot_start(q)).collect();
        self.objectives
            .iter()
            .filter_map(|o| {
                let far = starts.iter().map(|s| gap(*s, spot(o)));
                let even = far.clone().fold(f64::MAX, f64::min) / far.fold(1.0, f64::max);
                (even > 0.5).then_some((worth(o) * even, o.id))
            })
            .max_by(|p, q| p.0.total_cmp(&q.0).then(q.1.cmp(&p.1)))
            .map(|b| b.1)
    }

    /// The sites a bot stands guard at: the prize, and those of its own between
    /// the bases that an enemy has been near a moment ago, or all of them with
    /// army to spare.
    fn site_posts(&self, owner: usize, level: u8, a: &BotMemory, base: P, t: f64) -> Vec<(u32, P)> {
        let most = [0, 0, 5, 6][usize::from(level.min(3))];
        if most == 0 || t < 100.0 {
            return Vec::new();
        }
        let team = self.players[owner].team;
        let prize = self.prize();
        let foes: Vec<P> = (0..self.players.len()).filter(|&q| self.players[q].team != team && !self.players[q].defeated).filter_map(|q| self.bot_start(q)).collect();
        let mut own: Vec<(f64, u32, P)> = self
            .objectives
            .iter()
            .filter(|o| o.owner == Some(owner))
            .filter(|o| Some(o.id) == prize || a.spare > 0.0 || a.claims.get(&o.id).is_some_and(|c| c.near_at > 0.0 && t - c.near_at < CALM))
            .map(|o| (o, spot(o), gap(spot(o), base)))
            .filter(|(_, p, far)| *far > 40.0 && foes.iter().any(|f| gap(*f, *p) < far * 2.0))
            .map(|(o, p, _)| (worth(o) + super::economy::site_points(o.kind) as f64 * 0.3 + if Some(o.id) == prize { 9.0 } else { 0.0 }, o.id, p))
            .collect();
        own.sort_by(|p, q| q.0.total_cmp(&p.0).then(p.1.cmp(&q.1)));
        let most = most + (a.spare / 8000.0).min(3.0) as usize;
        own.into_iter().take(most).map(|p| (p.1, p.2)).collect()
    }

    /// A person's site next to his base: whoever goes there is in his base, and
    /// that is for the waves (`bot_call`) as long as people have their turns.
    fn on_doorstep(&self, level: u8, o: &Objective, t: f64) -> bool {
        level >= 2 && t < super::threat::turns(level) && o.owner.is_some_and(|q| self.players[q].bot.is_none() && self.bot_home(q).is_some_and(|h| gap(h, spot(o)) < DOORSTEP))
    }

    /// Whoever is left of a wave in a person's base isn't sent on an errand from there.
    fn clear_of_people(&self, owner: usize) -> impl Fn(&Seen) -> bool {
        let team = self.players[owner].team;
        let drilled = self.players[owner].bot.is_some_and(|l| l >= 2);
        let homes: Vec<P> = self.players.iter().enumerate().filter(|(_, p)| drilled && p.team != team && p.bot.is_none() && !p.defeated).filter_map(|(q, _)| self.bot_home(q)).collect();
        move |e| homes.iter().all(|h| gap(*h, (e.x, e.z)) >= DOORSTEP)
    }

    /// Star metal: a dozer for the best free crash site, and somebody to look
    /// after it. Gives the dozer that went.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn bot_mines(&mut self, owner: usize, level: u8, a: &mut BotMemory, army: &[&Seen], idle: &[&Seen], base: P, gather: P, t: f64) -> Option<EntityId> {
        if self.material() != Some(materials::Material::Metal) {
            return None;
        }
        let team = self.players[owner].team;
        for (id, site) in std::mem::take(&mut a.digs) {
            let o = &self.objectives[site as usize];
            let (to, held) = (spot(o), o.owner == Some(owner));
            let e = self.entities.get(&id);
            let working = e.is_some_and(|e| matches!(e.order, Order::Build { target } if o.gun == Some(target)));
            let waits = e.is_some_and(|e| e.order == Order::Capture { objective: site });
            // Nobody with it and enemies there: back, and another time.
            let scared = waits && self.site_danger(team, to) > 0.0 && !army.iter().any(|s| gap((s.x, s.z), to) < 26.0);
            if working || waits && !scared {
                a.digs.insert(id, site);
                continue;
            }
            if scared {
                let (x, z) = milli(base);
                let _ = self.command(owner, Command::Move { ids: vec![id], x, z });
            }
            if !held {
                let c = a.claims.entry(site).or_default();
                c.failed += 1;
                c.wait = t + if self.entities.contains_key(&id) { 20.0 } else { 50.0 };
            }
        }
        let k = usize::from(level.min(3));
        if t < [240.0, 150.0, 70.0, 50.0][k] || !a.digs.is_empty() {
            return None;
        }
        let held = self.objectives.iter().filter(|o| o.kind == ObjectiveKind::Mine && o.owner == Some(owner)).count();
        if held >= [1, 1, 2, 3][k] {
            return None;
        }
        let taken = self.sites_spoken_for(owner);
        let ours = |p: P| army.iter().any(|s| gap((s.x, s.z), p) < 30.0);
        let best = self
            .objectives
            .iter()
            .filter(|o| self.plot_free(o) && !taken.contains(&o.id) && a.on_foot.get(&o.id) != Some(&false) && !self.left_alone(owner, &format!("site {}", o.id)))
            .filter(|o| a.claims.get(&o.id).is_none_or(|c| t >= c.wait))
            .filter_map(|o| {
                let danger = self.site_danger(team, spot(o));
                let v = f64::from(o.yields()) / (1.0 + gap(base, spot(o)) / 80.0) * if ours(spot(o)) { 2.0 } else { 1.0 };
                (danger < 500.0).then_some((v / (1.0 + danger / 300.0), o.id, spot(o)))
            })
            .max_by(|p, q| p.0.total_cmp(&q.0).then(q.1.cmp(&p.1)));
        let (_, site, to) = best?;
        let cost = crate::data::GameCatalog::embedded().building(materials::MINE).map_or(0, |d| self.cost_for(owner, d));
        if self.players[owner].credits < cost {
            a.save = cost;
            return None;
        }
        let dozer = idle.iter().min_by(|p, q| gap((p.x, p.z), to).total_cmp(&gap((q.x, q.z), to)).then(p.id.cmp(&q.id)))?.id;
        self.command(owner, Command::Capture { ids: vec![dozer], objective: site }).ok()?;
        a.digs.insert(dozer, site);
        if level >= 2 && !a.parties.iter().any(|p| p.site == site) {
            let by_id: BTreeMap<EntityId, &Seen> = army.iter().map(|e| (e.id, *e)).collect();
            let all: f64 = army.iter().map(|e| strength(e)).sum();
            let mut p = Party { site, since: t, ..Party::default() };
            if self.party_fill(owner, level, a, army, &mut p, base, all * 0.4, t) {
                self.party_off(owner, a, &by_id, &mut p, gather, t);
                a.parties.push(p);
            }
        }
        Some(dozer)
    }

    /// A mine of `owner`'s that stands there without a gun, and none too near.
    /// The great one gets two.
    pub(super) fn bare_mine(&self, owner: usize, credits: i32) -> Option<P> {
        let team = self.players[owner].team;
        self.objectives
            .iter()
            .filter(|o| o.kind == ObjectiveKind::Mine && o.owner == Some(owner))
            .find(|o| {
                let near = |e: &&Entity| gap(at(e), spot(o)) < 28.0;
                let guns = self.entities.values().filter(|e| e.owner == owner && e.kind == EntityKind::Building && e.spec.damage > 0).filter(near).count();
                let foes = self.entities.values().filter(|e| self.players[e.owner].team != team && e.kind == EntityKind::Unit && e.spec.damage > 0 && self.sees(team, e)).any(|e| gap(at(e), spot(o)) < 45.0);
                guns < if o.great() && credits > 2_600 { 2 } else { 1 } && !foes
            })
            .map(spot)
    }

    /// The enemy mine on a plot, finished or not.
    fn rival_mine(&self, team: u8, site: u32) -> Option<EntityId> {
        let o = self.objectives.iter().find(|o| o.id == site && o.kind == ObjectiveKind::Mine)?;
        o.gun.filter(|id| self.entities.get(id).is_some_and(|b| self.players[b.owner].team != team))
    }

    /// Sites somebody on our side is after already.
    fn sites_spoken_for(&self, owner: usize) -> BTreeSet<u32> {
        let team = self.players[owner].team;
        let mut out: BTreeSet<u32> = self.bots.iter().filter(|&(&q, _)| q != owner && self.players[q].team == team && !self.players[q].defeated).flat_map(|(_, b)| b.parties.iter().map(|p| p.site)).collect();
        out.extend(self.entities.values().filter(|e| e.owner != owner && self.players[e.owner].team == team).filter_map(|e| if let Order::Capture { objective } = e.order { Some(objective) } else { None }));
        out
    }

    /// Parties out for sites: look after those on their way and send new ones.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn bot_sites(&mut self, owner: usize, level: u8, a: &mut BotMemory, army: &[&Seen], base: P, gather: P, hot: bool, t: f64) {
        if self.tick % 75 >= 15 || self.objectives.is_empty() {
            return;
        }
        // Bridges come and go, and with them the way on foot.
        if t > a.walks_at {
            a.walks_at = t + 240.0;
            a.on_foot = self.bot_walks(milli(base));
        }
        let team = self.players[owner].team;
        let top = self.prize();
        for o in &self.objectives {
            let c = a.claims.entry(o.id).or_default();
            let ours = o.owner == Some(owner);
            if level >= 2 && (ours || c.lost_at > 0.0) {
                let saw = self.site_foes(team, spot(o));
                if saw.iter().sum::<f64>() > 0.0 {
                    c.saw = saw;
                    c.near_at = t;
                } else if ours && self.entities.values().any(|e| e.kind == EntityKind::Unit && e.spec.damage > 0 && self.players[e.owner].team != team && !civ::is_civ(e) && gap(at(e), spot(o)) < NEAR * 1.6 && self.sees(team, e)) {
                    c.near_at = t;
                } else if ours {
                    c.saw.iter_mut().for_each(|v| *v *= 0.8);
                }
            }
            if c.ours && !ours && o.owner.is_none_or(|q| self.players[q].team != team) {
                (c.lost_at, c.wait, c.tries) = (t, t + 8.0, 0);
                if level >= 2 {
                    // Not the same moment for every one of them.
                    c.wait = t + ANSWER.0 + f64::from((o.id * 7 + owner as u32 * 11 + (t / 10.0) as u32) % 10) / 10.0 * ANSWER.1;
                    if Some(o.id) == top {
                        c.wait = t + 12.0;
                    }
                }
            }
            if ours {
                (c.failed, c.tries) = (0, 0);
                // The first ones, before there is a war, look after themselves.
                if !c.ours && t > 150.0 {
                    c.near_at = t;
                }
            }
            c.ours = ours;
        }
        if level < 2 {
            self.bot_flags(owner, a, army, base, t);
            return;
        }
        // Shots fired somewhere are no reason to call everybody home.
        let hot = hot && t - a.danger_at < 12.0;
        let by_id: BTreeMap<EntityId, &Seen> = army.iter().map(|e| (e.id, *e)).collect();
        // Sentries whose time is up, and those from before there were parties.
        a.sentries.retain(|id, _| by_id.contains_key(id));
        let posts = self.site_posts(owner, level, a, base, t);
        if !hot {
            for (id, until) in a.sentries.iter_mut().filter(|s| t > *s.1) {
                if by_id.get(id).is_some_and(|e| e.hp * 3 > e.max_hp && posts.iter().any(|p| gap((e.x, e.z), p.1) < 40.0)) {
                    *until = t + 30.0;
                }
            }
        }
        let off: Vec<EntityId> = a.sentries.iter().filter(|s| t > *s.1).map(|s| *s.0).collect();
        for id in off {
            a.sentries.remove(&id);
            a.stance.remove(&id);
        }
        a.stance.retain(|_, s| *s != Stance::Capture);

        let mut parties = std::mem::take(&mut a.parties);
        let mut keep: Vec<Party> = Vec::new();
        for mut p in parties.drain(..) {
            let stance = &a.stance;
            let still = |id: &EntityId| by_id.contains_key(id) && stance.get(id) == Some(&Stance::Ground);
            p.men.retain(still);
            p.escort.retain(still);
            if self.party_step(owner, level, a, &by_id, &mut p, base, gather, t) {
                keep.push(p);
            }
        }
        a.parties = keep;
        if a.muster > 0.0 {
            // One big attack is being put together: whoever is out for a new site
            // comes along, guards stay where they are.
            a.parties.retain(|p| p.hold || Some(p.site) == top);
        }
        // Whoever is left over goes back to the army.
        let busy: BTreeSet<EntityId> = a.parties.iter().flat_map(|p| p.men.iter().chain(&p.escort)).chain(a.sentries.keys()).copied().collect();
        a.stance.retain(|id, s| *s != Stance::Ground || busy.contains(id));

        // New ones.
        let k = usize::from(level.min(3));
        // One more than that for what people hold away from home.
        let theirs = |id: u32| self.objectives.iter().any(|o| o.id == id && o.owner.is_some_and(|q| self.players[q].team != team && self.players[q].bot.is_none()) && !self.on_doorstep(level, o, t));
        let extra = self.objectives.iter().any(|o| theirs(o.id)) && !a.parties.iter().any(|p| theirs(p.site));
        let most = [1, 2, 3, 4][k] + usize::from(a.spare > 6000.0) + usize::from(extra);
        let open = self.objectives.iter().any(|o| o.owner != Some(owner) && a.on_foot.get(&o.id).is_none_or(|w| *w));
        let men = army.iter().filter(|e| e.flag("capt")).count();
        a.men_short = open && men < ([2, 4, 6, 8][k]).min(2 + (t / 60.0) as usize);
        if t < [90.0, 60.0, 35.0, 25.0][k] + owner as f64 * 2.0 {
            return;
        }
        let all: f64 = army.iter().map(|e| strength(e)).sum();
        let worth_of = |ids: &mut dyn Iterator<Item = &EntityId>| ids.filter_map(|id| by_id.get(id)).map(|e| strength(e)).sum::<f64>();
        let still = worth_of(&mut a.sentries.keys()) + worth_of(&mut a.parties.iter().filter(|p| p.hold).flat_map(|p| &p.escort));
        let out = worth_of(&mut busy.iter()) - worth_of(&mut a.sentries.keys());
        // Guards come out of what is left over: with less than two waves in the
        // army they are the first to shrink.
        let guards = (all - a.next_size * 2.0).clamp(all * 0.1, all * 0.25).max(a.spare * 0.5);
        // Somebody's turn is about to come: nobody new goes out for sites until then.
        let room = if hot { all * 0.15 } else if a.calling || a.muster > 0.0 { 0.0 } else if a.prey.is_some() && a.prey == a.foe { all * 0.1 } else { (all * 0.5 - still).min(all * 0.3) }.max(if hot { 0.0 } else { a.spare * 0.5 }) - out;
        let prize = top;
        let calm = |a: &BotMemory, site: u32| a.claims.get(&site).is_some_and(|c| t - c.near_at > CALM);
        // Nobody of ours at the prize: the nearest three go, whatever they are at.
        if let Some(&(site, to)) = posts.iter().find(|p| Some(p.0) == prize) {
            let there = army.iter().filter(|e| gap((e.x, e.z), to) < 25.0).count();
            if there < 2 && !a.parties.iter().any(|p| p.site == site) {
                let clear = self.clear_of_people(owner);
                let mut near: Vec<&Seen> = army.iter().copied().filter(|e| clear(e) && (!a.stance.contains_key(&e.id) || a.sentries.contains_key(&e.id)) && !matches!(e.order, Order::Enter { .. }) && !e.def["leash"].is_number() && e.def["w"].is_object() && e.hp * 2 > e.max_hp).collect();
                near.sort_by(|p, q| gap((p.x, p.z), to).total_cmp(&gap((q.x, q.z), to)).then(p.id.cmp(&q.id)));
                let squad: Vec<EntityId> = near.iter().take(3).map(|e| e.id).collect();
                if squad.len() >= 2 {
                    for id in &squad {
                        a.sentries.remove(id);
                    }
                    let mut p = Party { site, relief: true, hold: true, since: t, escort: squad, ..Party::default() };
                    self.party_off(owner, a, &by_id, &mut p, gather, t);
                    a.parties.push(p);
                }
            }
        }
        // Too many of them for the army there is: the least of the sites goes first.
        let mut over = still - guards * 1.15;
        for &(_, to) in posts.iter().rev().filter(|p| Some(p.0) != prize) {
            let there: Vec<EntityId> = a.sentries.keys().filter(|id| by_id.get(id).is_some_and(|e| gap((e.x, e.z), to) < 40.0)).copied().collect();
            for id in there.into_iter().skip(1) {
                if over > 0.0 {
                    over -= by_id.get(&id).map_or(0.0, |e| strength(e));
                    a.sentries.remove(&id);
                    a.stance.remove(&id);
                }
            }
        }
        // Whoever has stood at a quiet site for a while goes for the next one of
        // an enemy; only the prize keeps somebody.
        if !hot {
            let own: Vec<(u32, P)> = self.objectives.iter().filter(|o| o.owner == Some(owner)).map(|o| (o.id, spot(o))).collect();
            let clear = self.clear_of_people(owner);
            for &(site, to) in &own {
                if Some(site) != prize && posts.iter().any(|p| p.0 == site) || !calm(a, site) || a.parties.iter().any(|p| p.site == site) {
                    continue;
                }
                let mut there: Vec<&Seen> = a.sentries.keys().filter_map(|id| by_id.get(id)).copied().filter(|e| gap((e.x, e.z), to) < 40.0 && clear(e)).collect();
                let stay = if Some(site) == prize { 3 } else { 0 };
                if there.len() <= stay {
                    continue;
                }
                there.sort_by(|p, q| strength(p).total_cmp(&strength(q)).then(p.id.cmp(&q.id)));
                let go: Vec<&Seen> = there.split_off(stay);
                for e in &go {
                    a.sentries.remove(&e.id);
                    a.stance.remove(&e.id);
                }
                let Some((next, false)) = self.next_site(owner, level, a, to, t, true) else { continue };
                let (men, escort): (Vec<&Seen>, Vec<&Seen>) = go.into_iter().partition(|e| e.flag("capt"));
                let mut p = Party { site: next, men: men.iter().map(|e| e.id).collect(), escort: escort.iter().map(|e| e.id).collect(), since: t, ..Party::default() };
                if self.party_fill(owner, level, a, army, &mut p, to, room.max(all * 0.1), t) {
                    self.party_off(owner, a, &by_id, &mut p, to, t);
                    a.parties.push(p);
                }
                break;
            }
        }
        // A squad for the best of ours that hasn't got one.
        if !hot && a.parties.iter().filter(|p| p.hold).count() < 2 {
            for (rank, &(site, to)) in posts.iter().enumerate() {
                if a.parties.iter().any(|p| p.site == site) || a.claims.get(&site).is_some_and(|c| t < c.wait) {
                    continue;
                }
                let have: Vec<&Seen> = a.sentries.keys().filter_map(|id| by_id.get(id)).copied().filter(|e| gap((e.x, e.z), to) < 40.0).collect();
                // As many as it takes for whoever was about.
                let saw = a.claims.get(&site).map_or(0.0, |c| c.saw.iter().sum::<f64>());
                let most = (if level >= 3 { 5usize } else { 4 }).saturating_sub(rank).max(2);
                let want = if calm(a, site) { 2 + (a.spare / 5000.0).min(4.0) as usize } else { (1 + (saw / 700.0) as usize).clamp(2, most) } + usize::from(Some(site) == prize);
                if have.len() * 2 > want {
                    continue;
                }
                let squad = self.post_squad(owner, a, army, &have, want, to, guards - still, rank > 1 || calm(a, site));
                if squad.len() + have.len() < 2 {
                    continue;
                }
                let mut p = Party { site, relief: true, hold: true, since: t, escort: squad, ..Party::default() };
                self.party_off(owner, a, &by_id, &mut p, gather, t);
                a.parties.push(p);
                break;
            }
        }
        if a.parties.iter().filter(|p| !p.hold).count() >= most {
            return;
        }
        // One that was taken from us comes before a new one, and the prize
        // before all others, whoever has it.
        let due = self
            .objectives
            .iter()
            .filter(|o| o.owner.is_some_and(|q| self.players[q].team != team) && !self.on_doorstep(level, o, t) && a.on_foot.get(&o.id) != Some(&false) && !a.parties.iter().any(|p| p.site == o.id) && !self.left_alone(owner, &format!("site {}", o.id)))
            .filter_map(|o| {
                let top = Some(o.id) == prize && t > 120.0;
                let c = a.claims.get(&o.id).filter(|c| level >= 2 && t >= c.wait && (top || c.lost_at > 0.0 && t - c.lost_at < SORE))?;
                Some((worth(o) - c.saw.iter().sum::<f64>() / 4000.0 + if top { 9.0 } else { 0.0 }, o.id))
            })
            .max_by(|p, q| p.0.total_cmp(&q.0).then(q.1.cmp(&p.1)))
            .map(|d| (d.1, false));
        // Then it may cost more.
        let room = if due.is_some() { room.max(all * 0.3) } else { room };
        if let Some((site, relief)) = due.or_else(|| self.next_site(owner, level, a, base, t, false)) {
            let mut p = Party { site, relief, since: t, ..Party::default() };
            // Whoever is nearest to the prize goes for it.
            let near = self.objectives.iter().find(|o| Some(site) == prize && o.id == site).map_or(base, spot);
            if self.party_fill(owner, level, a, army, &mut p, near, room, t) {
                self.party_off(owner, a, &by_id, &mut p, gather, t);
                a.parties.push(p);
            } else {
                // Not enough people for it yet: something else next time round.
                a.claims.entry(site).or_default().wait = t + 12.0;
            }
        }
    }

    /// Enemies in sight round a place, by class: men, light and heavy
    /// vehicles, aircraft.
    fn site_foes(&self, team: u8, p: P) -> [f64; 4] {
        let mut out = [0.0; 4];
        for e in self.entities.values().filter(|e| e.spec.damage > 0 && e.hp > 0 && e.inside.is_none() && e.construction.is_none() && self.players[e.owner].team != team && !civ::is_civ(e) && gap(at(e), p) < NEAR && self.sees(team, e)) {
            let i = match e.spec.class {
                UnitClass::Infantry => 0,
                UnitClass::LightVehicle => 1,
                UnitClass::HeavyVehicle | UnitClass::Building => 2,
                UnitClass::Aircraft => 3,
            };
            out[i] += f64::from(e.spec.cost) * f64::from(e.hp) / f64::from(e.spec.hp.max(1));
        }
        out
    }

    /// Who goes to stand at a site: something against armour, something
    /// against aircraft, and more of what this general does best.
    #[allow(clippy::too_many_arguments)]
    fn post_squad(&self, owner: usize, a: &BotMemory, army: &[&Seen], have: &[&Seen], want: usize, to: P, mut room: f64, small: bool) -> Vec<EntityId> {
        let general = &self.players[owner].general;
        let gun = |e: &Seen| e.def["w"]["minRange"].as_f64().unwrap_or(0.0) > 0.0;
        let hits = |e: &Seen, class: usize| {
            let mut one = [0.0; 4];
            one[class] = 2000.0;
            super::waves::counters(e.def, &one) > 0.95
        };
        let clear = self.clear_of_people(owner);
        let mut pool: Vec<&Seen> = army
            .iter()
            .copied()
            .filter(|e| clear(e) && !a.stance.contains_key(&e.id) && !e.targeting() && !matches!(e.order, Order::Enter { .. }) && !e.flag("jet") && !e.flag("auton") && !e.def["leash"].is_number() && e.hp * 10 > e.max_hp * 6)
            // Guns and helicopters only of those who are good at them.
            .filter(|e| !(gun(e) || e.flag("fly")) || super::ai::general_edge(general, e.def) > 1.08)
            .collect();
        let mut squad: Vec<&Seen> = have.to_vec();
        let mut out = Vec::new();
        while squad.len() < want {
            let armour = squad.iter().filter(|e| hits(e, 2)).count();
            let flak = squad.iter().filter(|e| hits(e, 3)).count();
            let guns = squad.iter().filter(|e| gun(e)).count();
            let score = |e: &Seen| {
                let twins = squad.iter().filter(|s| s.def["id"] == e.def["id"]).count() as f64;
                super::ai::general_edge(general, e.def)
                    * super::waves::counters(e.def, &a.seen_army)
                    * if armour < 2 && hits(e, 2) { 2.0 } else { 1.0 }
                    * if flak < 1 && hits(e, 3) { 1.8 } else if e.def["w"]["ag"] == false { 0.2 } else { 1.0 }
                    / (1.0 + twins * 0.5)
                    / if small { 1.0 + strength(e) / 700.0 } else { 1.0 }
                    / (1.0 + gap((e.x, e.z), to) / 150.0)
            };
            let best = pool.iter().enumerate().filter(|(_, e)| strength(e) <= room && (guns < 1 + squad.len() / 3 || !gun(e))).max_by(|p, q| score(p.1).total_cmp(&score(q.1)).then(q.1.id.cmp(&p.1.id))).map(|b| b.0);
            let Some(i) = best else { break };
            let e = pool.swap_remove(i);
            room -= strength(e);
            squad.push(e);
            out.push(e.id);
        }
        out
    }

    /// Where the `k`th of them stands: beside the site towards the enemy, in
    /// a loose line, a gun well behind it.
    fn post_spot(&self, owner: usize, to: P, radius: f64, base: P, k: usize, gun: bool) -> P {
        let team = self.players[owner].team;
        let foe = (0..self.players.len())
            .filter(|&q| self.players[q].team != team && !self.players[q].defeated)
            .filter_map(|q| self.bot_start(q))
            .min_by(|p, q| gap(*p, to).total_cmp(&gap(*q, to)))
            .unwrap_or((to.0 * 2.0 - base.0, to.1 * 2.0 - base.1));
        let len = gap(foe, to).max(1.0);
        let out = ((foe.0 - to.0) / len, (foe.1 - to.1) / len);
        let side = 6.0 * k.div_ceil(2) as f64 * if k % 2 == 0 { 1.0 } else { -1.0 };
        let deep = if gun { -(radius + 10.0) } else { radius + 4.0 };
        let p = milli((to.0 + out.0 * deep - out.1 * side, to.1 + out.1 * deep + out.0 * side));
        let p = self.clear_spot(p.0, p.1, true);
        let p = (f64::from(p.0) / 1000.0, f64::from(p.1) / 1000.0);
        if self.same_level(p, to) && self.off_ramps(p, 1.0) { p } else { to }
    }

    /// Enemies at a site we hold or have just lost, for aircraft that have
    /// nothing better to do. Not into thick air defence.
    pub(super) fn site_prey(&self, owner: usize, a: &BotMemory, t: f64) -> Option<EntityId> {
        let team = self.players[owner].team;
        let sites: Vec<P> = self.objectives.iter().filter(|o| o.owner == Some(owner) || a.claims.get(&o.id).is_some_and(|c| c.lost_at > 0.0 && t - c.lost_at < 90.0)).map(spot).collect();
        let foes: Vec<&Entity> = self.entities.values().filter(|e| e.kind == EntityKind::Unit && e.hp > 0 && e.inside.is_none() && self.players[e.owner].team != team && !civ::is_civ(e) && sites.iter().any(|p| gap(at(e), *p) < NEAR) && self.sees(team, e)).collect();
        let flak = |p: P| foes.iter().filter(|e| gap(at(e), p) < 36.0 && abilities::unit_def(e).is_some_and(|d| d["w"]["aa"] == true)).count();
        foes.iter().filter(|e| e.spec.class != UnitClass::Aircraft && flak(at(e)) < 2).max_by_key(|e| (e.spec.cost, std::cmp::Reverse(e.id))).map(|e| e.id)
    }

    /// Easy and Medium send single men to the nearest sites, and leave alone
    /// what takes a squad or pays a refinery's money.
    fn bot_flags(&mut self, owner: usize, a: &mut BotMemory, army: &[&Seen], base: P, t: f64) {
        if t <= a.capture_at {
            return;
        }
        a.capture_at = t + 15.0;
        let team = self.players[owner].team;
        let men: Vec<&Seen> = army.iter().copied().filter(|e| e.flag("capt")).collect();
        let busy: Vec<u32> = men.iter().filter_map(|e| if let Order::Capture { objective } = e.order { Some(objective) } else { None }).collect();
        if busy.len() >= if self.vp.on { 3 } else { 2 } {
            return;
        }
        let far = |o: &Objective| {
            gap(spot(o), base)
                * match o.kind {
                    ObjectiveKind::Airhead | ObjectiveKind::Armsworks | ObjectiveKind::Bank | ObjectiveKind::Fab => 0.6,
                    ObjectiveKind::Battery => 0.7,
                    ObjectiveKind::Radar | ObjectiveKind::Hospital | ObjectiveKind::Bunker => 0.85,
                    _ => 1.0,
                }
        };
        let best = self
            .objectives
            .iter()
            .filter(|o| a.on_foot.get(&o.id).is_none_or(|k| *k) && !busy.contains(&o.id) && !self.left_alone(owner, &format!("site {}", o.id)))
            .filter(|o| o.kind.flagged() && !o.held_by_squad() && !matches!(o.kind, ObjectiveKind::Refinery | ObjectiveKind::Pad | ObjectiveKind::HeavyGun))
            .filter(|o| o.owner.is_none_or(|q| self.players[q].team != team))
            .min_by(|p, q| far(p).total_cmp(&far(q)))
            .map(|o| (o.id, spot(o)));
        let Some((objective, to)) = best else { return };
        let man = men
            .iter()
            .filter(|e| a.stance.get(&e.id) != Some(&Stance::Capture) || e.idle())
            .min_by(|p, q| gap((p.x, p.z), to).total_cmp(&gap((q.x, q.z), to)));
        if let Some(man) = man {
            a.stance.insert(man.id, Stance::Capture);
            let _ = self.command(owner, Command::Capture { ids: vec![man.id], objective });
        }
    }

    /// The site most worth going for from `from`: what it brings and who has
    /// it, against the way there and who is watching. `theirs`: only what
    /// enemies hold.
    fn next_site(&mut self, owner: usize, level: u8, a: &BotMemory, from: P, t: f64, theirs: bool) -> Option<(u32, bool)> {
        let team = self.players[owner].team;
        let taken = self.sites_spoken_for(owner);
        let mut held: BTreeMap<usize, i64> = BTreeMap::new();
        for o in &self.objectives {
            if let Some(q) = o.owner.filter(|q| self.players[*q].team != team) {
                *held.entry(q).or_default() += super::economy::site_points(o.kind);
            }
        }
        let top = held.values().copied().max().unwrap_or(0);
        let leader = held.iter().find(|h| *h.1 == top && top >= 4).map(|h| *h.0);
        // Whoever lives best off sites, person or bot, is everybody's business.
        let mut pays: BTreeMap<usize, i32> = BTreeMap::new();
        for o in &self.objectives {
            if let Some(q) = o.owner {
                *pays.entry(q).or_default() += o.income;
            }
        }
        let total: i32 = pays.values().sum();
        let rich = pays.iter().max_by_key(|p| (*p.1, std::cmp::Reverse(*p.0))).filter(|p| level >= 2 && t > 180.0 && *p.0 != owner && p.1 * 3 > total && total > 0).map(|p| *p.0);
        let guns: Vec<(u32, P)> = self.objectives.iter().filter(|o| o.guns.is_some() && o.owner.is_some_and(|q| self.players[q].team != team)).map(|o| (o.id, spot(o))).collect();
        let prize = self.prize().filter(|_| level >= 2);
        let mut best: Option<(f64, u32, bool)> = None;
        for o in &self.objectives {
            let c = a.claims.get(&o.id).copied().unwrap_or_default();
            if t < c.wait || self.left_alone(owner, &format!("site {}", o.id)) || taken.contains(&o.id) || a.parties.iter().any(|p| p.site == o.id) || a.on_foot.get(&o.id) == Some(&false) {
                continue;
            }
            // A free plot is for the dozers (`bot_mines`), one with an enemy's mine
            // on it for the army.
            if o.kind == ObjectiveKind::Mine && self.plot_free(o) {
                continue;
            }
            let p = spot(o);
            let danger = self.site_danger(team, p);
            let ally = o.owner.is_some_and(|q| q != owner && self.players[q].team == team);
            let ours = o.owner == Some(owner);
            if ally || theirs && (ours || o.owner.is_none()) || ours && danger <= 0.0 || level == 0 && o.owner.is_some() && t < 300.0 || self.on_doorstep(level, o, t) {
                continue;
            }
            let mut v = worth(o) + if self.vp.on { super::economy::site_points(o.kind) as f64 * 0.2 } else { 0.0 };
            if let Some(q) = o.owner {
                v *= 1.5;
                if level >= 2 && self.players[q].bot.is_none() {
                    // People feel it most, away from home where it ends nothing.
                    v *= 2.2;
                } else if q != owner && (!self.bots.contains_key(&q) || Some(q) == leader) {
                    v *= 1.4;
                }
            }
            if !ours && c.lost_at > 0.0 && t - c.lost_at < SORE {
                v *= 1.8;
            }
            if rich.is_some() && o.owner == rich && o.income > 0 {
                v *= 2.0;
            }
            if Some(o.id) == prize {
                v *= 2.5;
            }
            // Without a source of its own a side goes for somebody else's.
            if o.kind.material().is_some() && level >= 2 && t > 200.0 && self.sources(owner) == 0 {
                v *= 1.7;
            }
            let way = gap(from, p) * if self.same_level(from, p) { 1.0 } else { 1.4 };
            let shelled = guns.iter().any(|g| g.0 != o.id && gap(g.1, p) < f64::from(battery::REACH) / 1000.0);
            let v = v / (1.0 + way / 80.0) / (1.0 + danger / 2500.0) * if shelled { 0.6 } else { 1.0 };
            if best.is_none_or(|b| v > b.0) {
                best = Some((v, o.id, ours));
            }
        }
        best.map(|b| (b.1, b.2))
    }

    /// Men and escort for a party, topping up what is there. False when they
    /// are too few to go.
    #[allow(clippy::too_many_arguments)]
    fn party_fill(&self, owner: usize, level: u8, a: &BotMemory, army: &[&Seen], p: &mut Party, near: P, room: f64, t: f64) -> bool {
        let team = self.players[owner].team;
        let Some(o) = self.objectives.iter().find(|o| o.id == p.site) else { return false };
        let to = spot(o);
        let c = a.claims.get(&o.id).copied().unwrap_or_default();
        let foe = o.owner.is_some_and(|q| self.players[q].team != team);
        let danger = self.site_danger(team, to);
        let plot = o.kind == ObjectiveKind::Mine;
        let least = if p.relief || plot { 0 } else if o.held_by_squad() { SQUAD as usize } else if foe { 2 } else { 1 };
        let want = least + usize::from(level >= 2 && !p.relief && !plot && (foe && c.failed > 0 || o.held_by_squad() || !foe && worth(o) > 1.5 && t > 150.0));
        let clear = self.clear_of_people(owner);
        let free = |e: &&&Seen| clear(e) && !a.stance.contains_key(&e.id) && !p.men.contains(&e.id) && !p.escort.contains(&e.id) && !e.targeting() && !matches!(e.order, Order::Enter { .. }) && !e.def["leash"].is_number();
        let order = |l: &mut Vec<&&Seen>| l.sort_by(|x, y| gap((x.x, x.z), near).total_cmp(&gap((y.x, y.z), near)).then(x.id.cmp(&y.id)));
        let mut men: Vec<&&Seen> = army.iter().filter(free).filter(|e| e.flag("capt") && e.hp * 2 > e.max_hp).collect();
        order(&mut men);
        men.truncate(want.saturating_sub(p.men.len()));
        if p.men.len() + men.len() < least {
            return false;
        }
        let men: Vec<EntityId> = men.iter().map(|e| e.id).collect();
        // Somebody is likely to be there at a site they hold, a squad after the
        // first minutes.
        let first = if level >= 2 && t > 210.0 { 1300.0 } else { 300.0 };
        let guess = if foe { first + f64::from(c.failed.min(4)) * 700.0 } else { 0.0 };
        let back = c.lost_at > 0.0 && foe && !p.relief;
        let saw: f64 = c.saw.iter().sum();
        let need = (danger.max(if back { saw } else { 0.0 }) * 1.5).max(guess);
        let few = if foe || p.relief { 2 } else if level >= 2 && t > 120.0 { 1 } else { 0 };
        let cap = if c.failed > 1 || back || level >= 2 && foe { 6 } else { 4 };
        let on_foot = level >= 2 && super::playbook::of(&self.players[owner].general).is_some_and(|b| b.on_foot());
        let walks = |e: &Seen| on_foot && e.def["armor"] == "inf" && e.def["w"].is_object() && !men.contains(&e.id);
        let mut cars: Vec<&&Seen> = army.iter().filter(free).filter(|e| (escorts(e) || walks(e)) && e.hp * 10 > e.max_hp * 6).collect();
        order(&mut cars);
        if back && c.tries > 0 {
            // Something else than the first time: what is good against those there.
            let fit = |e: &Seen| super::waves::counters(e.def, &c.saw);
            cars.sort_by(|x, y| fit(y).total_cmp(&fit(x)).then(x.id.cmp(&y.id)));
        }
        let (mut worth, mut spent) = (0.0, 0.0);
        let mut escort: Vec<EntityId> = Vec::new();
        for e in cars {
            let n = p.escort.len() + escort.len();
            if n >= cap || n >= few && worth >= need || spent + strength(e) > room {
                break;
            }
            worth += strength(e);
            spent += strength(e);
            escort.push(e.id);
        }
        // Not into an army, and not a lone relief.
        if danger > 0.0 && worth < danger * 0.8 || p.relief && p.escort.len() + escort.len() < 2 || plot && p.escort.is_empty() && escort.is_empty() {
            return false;
        }
        p.men.extend(men);
        p.escort.extend(escort);
        true
    }

    /// On the way: straight to a free site, by a meeting point to a held one.
    fn party_off(&mut self, owner: usize, a: &mut BotMemory, by_id: &BTreeMap<EntityId, &Seen>, p: &mut Party, from: P, t: f64) {
        for id in p.men.iter().chain(&p.escort) {
            a.stance.insert(*id, Stance::Ground);
        }
        let Some(to) = self.objectives.iter().find(|o| o.id == p.site).map(|o| (spot(o), o.owner.is_some())) else { return };
        let (to, held) = to;
        let ids: Vec<EntityId> = p.men.iter().chain(&p.escort).copied().collect();
        let lead = p.men.first().or(p.escort.first()).and_then(|id| by_id.get(id)).map_or(from, |e| (e.x, e.z));
        p.meet = None;
        if held && !p.relief && ids.len() > 1 {
            p.meet = self.bot_stage(lead, to, super::waves::STAGE_BACK).filter(|s| s.1 > 30.0).map(|s| (s.0 .0, s.0 .1, t + 20.0 + s.1 / 4.0));
        }
        let (x, z) = milli(p.meet.map_or(to, |m| (m.0, m.1)));
        let _ = self.command(owner, Command::AttackMove { ids, x, z });
    }

    /// They take their places round a site and stay for a while.
    fn dig_in(&mut self, owner: usize, a: &mut BotMemory, squad: &[&Seen], site: u32, base: P, t: f64) {
        let Some((to, radius, long)) = self.objectives.iter().find(|o| o.id == site).map(|o| (spot(o), f64::from(o.radius) / 1000.0, worth(o) > 1.9)) else { return };
        for (k, e) in squad.iter().enumerate() {
            a.stance.insert(e.id, Stance::Ground);
            a.sentries.insert(e.id, t + if long { 90.0 } else { 60.0 });
            let gun = e.def["w"]["minRange"].as_f64().unwrap_or(0.0) > 0.0;
            let (x, z) = milli(self.post_spot(owner, to, radius, base, k, gun));
            let _ = self.command(owner, Command::Guard { ids: vec![e.id], x, z, radius: 5_000 });
        }
    }

    /// Men who came by helicopter and took `site` stand guard there like any others.
    pub(super) fn guard_site(&mut self, owner: usize, site: u32, men: &[EntityId]) {
        let Some(base) = self.bot_home(owner) else { return };
        let Some((to, radius)) = self.objectives.iter().find(|o| o.id == site).map(|o| (spot(o), f64::from(o.radius) / 1000.0)) else { return };
        let until = self.tick as f64 / f64::from(TICKS_PER_SECOND) + 90.0;
        for (k, &id) in men.iter().enumerate() {
            let Some(a) = self.bots.get_mut(&owner) else { return };
            a.stance.insert(id, Stance::Ground);
            a.sentries.insert(id, until);
            let (x, z) = milli(self.post_spot(owner, to, radius, base, k, false));
            let _ = self.command(owner, Command::Guard { ids: vec![id], x, z, radius: 5_000 });
        }
    }

    /// One party's next move. False when it is done or has given up.
    #[allow(clippy::too_many_arguments)]
    fn party_step(&mut self, owner: usize, level: u8, a: &mut BotMemory, by_id: &BTreeMap<EntityId, &Seen>, p: &mut Party, base: P, gather: P, t: f64) -> bool {
        let team = self.players[owner].team;
        let prize = level >= 2 && self.prize() == Some(p.site);
        let Some((to, kind, good, holder, squad)) = self.objectives.iter().find(|o| o.id == p.site).map(|o| (spot(o), o.kind, worth(o) > 1.2, o.owner, o.held_by_squad())) else { return false };
        let rival = self.rival_mine(team, p.site);
        let group: Vec<&Seen> = p.men.iter().chain(&p.escort).filter_map(|id| by_id.get(id).copied()).collect();
        let site = p.site;
        let give_up = |a: &mut BotMemory, rest: f64| {
            let c = a.claims.entry(site).or_default();
            c.failed += 1;
            c.wait = t + if prize { rest.min(25.0) } else { rest };
            if level >= 2 && c.lost_at > 0.0 && !c.ours {
                c.tries += 1;
                c.wait = t + 15.0;
                if c.tries >= 2 {
                    (c.lost_at, c.tries, c.wait) = (0.0, 0, t + if prize { ENOUGH / 2.0 } else { ENOUGH });
                }
            }
        };
        if group.is_empty() {
            give_up(a, 25.0);
            return false;
        }
        let mine = holder.is_some_and(|q| self.players[q].team == team);
        let danger = self.site_danger(team, to);
        let (ours, theirs) = self.bot_odds(team, &group);
        let back = |g: &mut Game| {
            let (x, z) = milli(gather);
            let _ = g.command(owner, Command::Move { ids: group.iter().map(|e| e.id).collect(), x, z });
        };
        if theirs > 500.0 && theirs > ours * 1.8 || t - p.since > 210.0 || self.left_alone(owner, &format!("site {site}")) {
            give_up(a, 45.0);
            back(self);
            return false;
        }
        if mine {
            if danger > 0.0 {
                // Theirs again if nobody stays.
                let ids: Vec<EntityId> = group.iter().filter(|e| !e.targeting() && !bound(e, to) && gap((e.x, e.z), to) > 11.0).map(|e| e.id).collect();
                if !ids.is_empty() {
                    let (x, z) = milli(to);
                    let _ = self.command(owner, Command::AttackMove { ids, x, z });
                }
                return true;
            }
            let post = holder == Some(owner) && self.site_posts(owner, level, a, base, t).iter().any(|q| q.0 == site);
            if p.hold {
                if !post {
                    return false;
                }
                // In place when most are there; the rest finds its way.
                let near = group.iter().filter(|e| gap((e.x, e.z), to) < 30.0).count();
                if near * 3 < group.len() * 2 {
                    let ids: Vec<EntityId> = group.iter().filter(|e| !e.targeting() && !bound(e, to)).map(|e| e.id).collect();
                    if !ids.is_empty() {
                        let (x, z) = milli(to);
                        let _ = self.command(owner, Command::AttackMove { ids, x, z });
                    }
                    return true;
                }
                self.dig_in(owner, a, &group, site, base, t);
                return false;
            }
            // Taken, or quiet again: a few stay at a good one, the rest goes on.
            if (post || good) && holder == Some(owner) {
                let (men, cars) = if prize { (9, 9) } else if post { (p.men.len().saturating_sub(1).min(2), 3) } else { (usize::from(p.men.len() > 1), 1) };
                let stay: Vec<EntityId> = p.men.iter().take(men).chain(p.escort.iter().take(cars)).copied().filter(|id| by_id.get(id).is_some_and(|e| gap((e.x, e.z), to) < 40.0)).collect();
                if !stay.is_empty() {
                    p.men.retain(|id| !stay.contains(id));
                    p.escort.retain(|id| !stay.contains(id));
                    let stay: Vec<&Seen> = stay.iter().filter_map(|id| by_id.get(id).copied()).collect();
                    self.dig_in(owner, a, &stay, site, base, t);
                }
            }
            if p.men.is_empty() {
                return false;
            }
            let here = by_id.get(&p.men[0]).map_or(base, |e| (e.x, e.z));
            let clear = self.clear_of_people(owner);
            if p.men.iter().chain(&p.escort).filter_map(|id| by_id.get(id)).any(|e| !clear(e)) {
                return false;
            }
            let Some((site, false)) = self.next_site(owner, level, a, here, t, false) else { return false };
            let army: Vec<&Seen> = by_id.values().copied().collect();
            let mut next = Party { site, men: std::mem::take(&mut p.men), escort: std::mem::take(&mut p.escort), since: t, ..Party::default() };
            if !self.party_fill(owner, level, a, &army, &mut next, here, 1200.0, t) {
                return false;
            }
            self.party_off(owner, a, by_id, &mut next, here, t);
            *p = next;
            return true;
        }
        if p.relief {
            // Lost while they were on their way: those who come for it bring men.
            return false;
        }
        // Too few left to raise a flag: somebody follows, or that was it.
        let plot = kind == ObjectiveKind::Mine;
        if plot && rival.is_none() && !a.digs.values().any(|s| *s == p.site) && t - p.since > 100.0 {
            // Cleared, and no dozer to be had.
            return false;
        }
        let least = if plot { 0 } else if squad { SQUAD as usize } else { 1 };
        if p.men.len() < least {
            let army: Vec<&Seen> = by_id.values().copied().collect();
            let had = p.men.len();
            let near = p.men.first().or(p.escort.first()).and_then(|id| by_id.get(id)).map_or(base, |e| (e.x, e.z));
            if t - p.since > 100.0 || !self.party_fill(owner, level, a, &army, p, near, 600.0, t) {
                give_up(a, 20.0);
                back(self);
                return false;
            }
            for id in p.men[had..].iter().chain(&p.escort) {
                a.stance.insert(*id, Stance::Ground);
            }
        }
        if let Some((x, z, until)) = p.meet {
            let near = |e: &Seen| gap((e.x, e.z), (x, z)) < 14.0;
            if t < until && group.iter().filter(|e| near(e)).count() * 5 < group.len() * 4 {
                let ids: Vec<EntityId> = group.iter().filter(|e| e.idle() && !near(e)).map(|e| e.id).collect();
                if !ids.is_empty() {
                    let (x, z) = milli((x, z));
                    let _ = self.command(owner, Command::AttackMove { ids, x, z });
                }
                return true;
            }
            p.meet = None;
        }
        // The escort clears the place, the men raise the flag once it is there
        // or nobody is about.
        let (x, z) = milli(to);
        let near = if rival.is_some() { 24.0 } else { 12.0 };
        let ids: Vec<EntityId> = p.escort.iter().filter_map(|id| by_id.get(id)).filter(|e| !e.targeting() && !bound(e, to) && gap((e.x, e.z), to) > near).map(|e| e.id).collect();
        if !ids.is_empty() {
            let _ = self.command(owner, Command::AttackMove { ids, x, z });
        }
        // An enemy's mine has to go before ours can stand there.
        if let Some(target) = rival {
            let ids: Vec<EntityId> = p.escort.iter().filter_map(|id| by_id.get(id)).filter(|e| !e.targeting() && gap((e.x, e.z), to) <= near).map(|e| e.id).collect();
            if !ids.is_empty() {
                let _ = self.command(owner, Command::Attack { ids, target });
            }
            return true;
        }
        let led = p.escort.is_empty() || p.escort.iter().filter_map(|id| by_id.get(id)).any(|e| gap((e.x, e.z), to) < 24.0);
        let clear = danger <= 0.0 && (holder.is_none() || self.sees_point(team, x, z));
        let men: Vec<&Seen> = p.men.iter().filter_map(|id| by_id.get(id).copied()).collect();
        if led || clear {
            let ids: Vec<EntityId> = men.iter().filter(|e| e.order != Order::Capture { objective: p.site }).map(|e| e.id).collect();
            if !ids.is_empty() {
                let _ = self.command(owner, Command::Capture { ids, objective: p.site });
            }
        } else {
            let ids: Vec<EntityId> = men.iter().filter(|e| !e.targeting() && !bound(e, to)).map(|e| e.id).collect();
            if !ids.is_empty() {
                let _ = self.command(owner, Command::AttackMove { ids, x, z });
            }
        }
        true
    }
}
