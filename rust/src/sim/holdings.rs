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
}

/// What a bot remembers of a site.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct Claim {
    pub ours: bool,
    pub lost_at: f64,
    /// Not again before then, and how often it went wrong lately.
    pub wait: f64,
    pub failed: u32,
}

/// One that was ours is wanted back for this long.
const SORE: f64 = 240.0;

/// How near enemies have to be to matter at a site.
const NEAR: f64 = 30.0;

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

fn worth(kind: ObjectiveKind) -> f64 {
    match kind {
        ObjectiveKind::Bank => 3.0,
        ObjectiveKind::Pad | ObjectiveKind::Armsworks | ObjectiveKind::Airhead => 2.4,
        ObjectiveKind::Refinery => 2.2,
        ObjectiveKind::HeavyGun => 2.0,
        ObjectiveKind::Port | ObjectiveKind::Battery => 1.6,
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
        for o in &self.objectives {
            let c = a.claims.entry(o.id).or_default();
            let ours = o.owner == Some(owner);
            if c.ours && !ours && o.owner.is_none_or(|q| self.players[q].team != team) {
                (c.lost_at, c.wait) = (t, t + 8.0);
            }
            if ours {
                c.failed = 0;
            }
            c.ours = ours;
        }
        if level < 2 {
            self.bot_flags(owner, a, army, base, t);
            return;
        }
        let by_id: BTreeMap<EntityId, &Seen> = army.iter().map(|e| (e.id, *e)).collect();
        // Sentries whose time is up, and those from before there were parties.
        a.sentries.retain(|id, _| by_id.contains_key(id));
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
        // Whoever is left over goes back to the army.
        let busy: BTreeSet<EntityId> = a.parties.iter().flat_map(|p| p.men.iter().chain(&p.escort)).chain(a.sentries.keys()).copied().collect();
        a.stance.retain(|id, s| *s != Stance::Ground || busy.contains(id));

        // New ones.
        let k = usize::from(level.min(3));
        let most = [1, 2, 3, 4][k];
        let open = self.objectives.iter().any(|o| o.owner != Some(owner) && a.on_foot.get(&o.id).is_none_or(|w| *w));
        let men = army.iter().filter(|e| e.flag("capt")).count();
        a.men_short = open && men < ([2, 4, 6, 8][k]).min(2 + (t / 60.0) as usize);
        if t < [90.0, 60.0, 35.0, 25.0][k] + owner as f64 * 2.0 || a.parties.len() >= most {
            return;
        }
        let all: f64 = army.iter().map(|e| strength(e)).sum();
        let out: f64 = busy.iter().filter_map(|id| by_id.get(id)).map(|e| strength(e)).sum();
        let room = all * if hot { 0.15 } else { 0.35 } - out;
        if let Some((site, relief)) = self.next_site(owner, level, a, base, t) {
            let mut p = Party { site, relief, since: t, ..Party::default() };
            if self.party_fill(owner, level, a, army, &mut p, base, room, t) {
                self.party_off(owner, a, &by_id, &mut p, gather, t);
                a.parties.push(p);
            } else {
                // Not enough people for it yet: something else next time round.
                a.claims.entry(site).or_default().wait = t + 12.0;
            }
        }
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
                    ObjectiveKind::Airhead | ObjectiveKind::Armsworks | ObjectiveKind::Bank => 0.6,
                    ObjectiveKind::Battery => 0.7,
                    ObjectiveKind::Radar | ObjectiveKind::Hospital | ObjectiveKind::Bunker => 0.85,
                    _ => 1.0,
                }
        };
        let best = self
            .objectives
            .iter()
            .filter(|o| a.on_foot.get(&o.id).is_none_or(|k| *k) && !busy.contains(&o.id) && !self.left_alone(owner, &format!("site {}", o.id)))
            .filter(|o| !o.held_by_squad() && !matches!(o.kind, ObjectiveKind::Refinery | ObjectiveKind::Pad | ObjectiveKind::HeavyGun))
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
    /// it, against the way there and who is watching.
    fn next_site(&mut self, owner: usize, level: u8, a: &BotMemory, from: P, t: f64) -> Option<(u32, bool)> {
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
        let guns: Vec<(u32, P)> = self.objectives.iter().filter(|o| o.guns.is_some() && o.owner.is_some_and(|q| self.players[q].team != team)).map(|o| (o.id, spot(o))).collect();
        let mut best: Option<(f64, u32, bool)> = None;
        for o in &self.objectives {
            let c = a.claims.get(&o.id).copied().unwrap_or_default();
            if t < c.wait || self.left_alone(owner, &format!("site {}", o.id)) || taken.contains(&o.id) || a.parties.iter().any(|p| p.site == o.id) || a.on_foot.get(&o.id) == Some(&false) {
                continue;
            }
            let p = spot(o);
            let danger = self.site_danger(team, p);
            let ally = o.owner.is_some_and(|q| q != owner && self.players[q].team == team);
            let ours = o.owner == Some(owner);
            if ally || ours && danger <= 0.0 || level == 0 && o.owner.is_some() && t < 300.0 {
                continue;
            }
            let mut v = worth(o.kind) + if self.vp.on { super::economy::site_points(o.kind) as f64 * 0.2 } else { 0.0 };
            if let Some(q) = o.owner {
                v *= 1.5;
                if q != owner && (!self.bots.contains_key(&q) || Some(q) == leader) {
                    v *= 1.4;
                }
            }
            if !ours && c.lost_at > 0.0 && t - c.lost_at < SORE {
                v *= 1.8;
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
        let least = if p.relief { 0 } else if o.held_by_squad() { SQUAD as usize } else if foe { 2 } else { 1 };
        let want = least + usize::from(level >= 2 && !p.relief && (foe && c.failed > 0 || o.held_by_squad() || !foe && worth(o.kind) > 1.5 && t > 150.0));
        let free = |e: &&&Seen| !a.stance.contains_key(&e.id) && !p.men.contains(&e.id) && !p.escort.contains(&e.id) && !e.targeting() && !matches!(e.order, Order::Enter { .. }) && !e.def["leash"].is_number();
        let order = |l: &mut Vec<&&Seen>| l.sort_by(|x, y| gap((x.x, x.z), near).total_cmp(&gap((y.x, y.z), near)).then(x.id.cmp(&y.id)));
        let mut men: Vec<&&Seen> = army.iter().filter(free).filter(|e| e.flag("capt") && e.hp * 2 > e.max_hp).collect();
        order(&mut men);
        men.truncate(want.saturating_sub(p.men.len()));
        if p.men.len() + men.len() < least {
            return false;
        }
        let men: Vec<EntityId> = men.iter().map(|e| e.id).collect();
        // Somebody is likely to be there at a site they hold.
        let guess = if foe { 300.0 + f64::from(c.failed.min(4)) * 700.0 } else { 0.0 };
        let need = (danger * 1.5).max(guess);
        let few = if foe || p.relief { 2 } else if level >= 2 && t > 120.0 { 1 } else { 0 };
        let cap = if c.failed > 1 { 6 } else { 4 };
        let mut cars: Vec<&&Seen> = army.iter().filter(free).filter(|e| escorts(e) && e.hp * 10 > e.max_hp * 6).collect();
        order(&mut cars);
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
        if danger > 0.0 && worth < danger * 0.8 || p.relief && p.escort.len() + escort.len() < 2 {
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
            p.meet = self.bot_stage(lead, to).filter(|s| s.1 > 30.0).map(|s| (s.0 .0, s.0 .1, t + 20.0 + s.1 / 4.0));
        }
        let (x, z) = milli(p.meet.map_or(to, |m| (m.0, m.1)));
        let _ = self.command(owner, Command::AttackMove { ids, x, z });
    }

    /// One party's next move. False when it is done or has given up.
    #[allow(clippy::too_many_arguments)]
    fn party_step(&mut self, owner: usize, level: u8, a: &mut BotMemory, by_id: &BTreeMap<EntityId, &Seen>, p: &mut Party, base: P, gather: P, t: f64) -> bool {
        let team = self.players[owner].team;
        let Some((to, kind, holder, squad)) = self.objectives.iter().find(|o| o.id == p.site).map(|o| (spot(o), o.kind, o.owner, o.held_by_squad())) else { return false };
        let group: Vec<&Seen> = p.men.iter().chain(&p.escort).filter_map(|id| by_id.get(id).copied()).collect();
        let site = p.site;
        let give_up = |a: &mut BotMemory, rest: f64| {
            let c = a.claims.entry(site).or_default();
            c.failed += 1;
            c.wait = t + rest;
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
            // Taken, or quiet again: a few stay at a good one, the rest goes on.
            if worth(kind) > 1.2 && holder == Some(owner) {
                let stay: Vec<EntityId> = p.men.iter().take(if p.men.len() > 1 { 1 } else { 0 }).chain(p.escort.iter().take(1)).copied().filter(|id| by_id.get(id).is_some_and(|e| gap((e.x, e.z), to) < 40.0)).collect();
                if !stay.is_empty() {
                    let until = t + if worth(kind) > 1.9 { 90.0 } else { 60.0 };
                    for id in &stay {
                        a.sentries.insert(*id, until);
                    }
                    p.men.retain(|id| !stay.contains(id));
                    p.escort.retain(|id| !stay.contains(id));
                    let (x, z) = milli(to);
                    let _ = self.command(owner, Command::Guard { ids: stay, x, z, radius: 14_000 });
                }
            }
            if p.men.is_empty() {
                return false;
            }
            let here = by_id.get(&p.men[0]).map_or(base, |e| (e.x, e.z));
            let Some((site, false)) = self.next_site(owner, level, a, here, t) else { return false };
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
        let least = if squad { SQUAD as usize } else { 1 };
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
        let ids: Vec<EntityId> = p.escort.iter().filter_map(|id| by_id.get(id)).filter(|e| !e.targeting() && !bound(e, to) && gap((e.x, e.z), to) > 12.0).map(|e| e.id).collect();
        if !ids.is_empty() {
            let _ = self.command(owner, Command::AttackMove { ids, x, z });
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
