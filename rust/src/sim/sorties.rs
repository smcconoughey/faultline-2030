//! How a computer player fights with special operations troops. Its Little
//! Birds and Black Hawks don't march with the army: they load up at home, fly to
//! a site or a lonely building that no known air defense covers, put the men
//! down, cover them, and bring them back. The ones without men fly over the
//! attack and over sites under attack. A site they took they keep. SEALs with the army set their charges on what they
//! come past, and the men of a night raid go for the headquarters next to them.
use super::*;

const TPS: u64 = TICKS_PER_SECOND as u64;
/// Two crafts at most out at once.
const OUT: usize = 2;
/// Nobody waits longer than this for a straggler.
const LOAD: u64 = 25 * TPS;
/// And nobody comes from farther away.
const WALK: i64 = 60_000;
/// This long on the ground, then home before the answer comes.
const FIGHT: u64 = 35 * TPS;
const REST: u64 = 35 * TPS;
/// They go from the bot's fifth minute on.
const FROM: u64 = 4 * 60 * TPS;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leg {
    Load,
    Fly,
    Fight,
    Lift,
    Home,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Sortie {
    pub craft: EntityId,
    pub men: Vec<EntityId>,
    pub target: Goal,
    /// Where they get off.
    pub drop: (i32, i32),
    pub leg: Leg,
    pub since: u64,
    /// How often they went somewhere else instead of home.
    #[serde(default)]
    pub turns: u8,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    Building(EntityId),
    Site(u32),
}

/// A headquarters or a site as a bot last saw it: the enemies round it in
/// dollars, and how many of them are air defense on wheels.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub hq: bool,
    pub id: u32,
    pub tick: u64,
    pub worth: f64,
    pub flak: usize,
}

/// A look counts for a minute.
const FRESH: u64 = 60 * TPS;
/// So much at a headquarters is too much for eight men, and somebody is likely
/// to be at a site nobody has looked at.
const HELD: f64 = 1500.0;
const UNSEEN: f64 = 1300.0;

type P = (i32, i32);

/// Something that shoots at helicopters: where, its reach, who, and how much
/// of it there is in dollars. Real air defense is always too much.
type Fire = (P, f64, EntityId, f64);
const TOO_MUCH: f64 = 1e6;

fn milli(p: (f64, f64)) -> P {
    ((p.0 * 1000.0).round() as i32, (p.1 * 1000.0).round() as i32)
}

fn near(e: &Entity, p: P, r: i64) -> bool {
    distance_sq(e.x, e.z, p.0, p.1) < r * r
}

/// A helicopter that men go down from by rope and that fights as well.
pub(super) fn is_ride(d: &serde_json::Value) -> bool {
    tactics::has(&d["ropes"]) && d["w"].is_object() && !tactics::has(&d["auto"])
}

fn is_craft(e: &Entity) -> bool {
    e.kind == EntityKind::Unit && airborne(e) && abilities::unit_def(e).is_some_and(is_ride)
}

fn operates(d: &serde_json::Value) -> bool {
    tactics::has(&d["storm"]) || d["c4"].is_object()
}

fn is_operator(e: &Entity) -> bool {
    abilities::unit_def(e).is_some_and(operates)
}

/// What wrecking or taking a building is worth to a small team.
fn prize(d: &serde_json::Value) -> f64 {
    match d["role"].as_str().unwrap_or("") {
        "power" => 5.0,
        "tech" | "relay" | "cyber" | "super" => 5.0,
        "depot" | "market" | "dropzone" => 4.0,
        "derrick" | "airfield" | "factory" => 3.0,
        "barracks" => 2.0,
        _ => 0.0,
    }
}

impl Game {
    /// Whether `owner` has as many of these helicopters, ordered ones too, as
    /// there are men for: one, then one more for every five, four at most.
    pub(super) fn enough_rides(&self, owner: usize) -> bool {
        let catalog = crate::data::GameCatalog::embedded();
        let mine = || self.entities.values().filter(|e| e.owner == owner);
        let ordered = |f: &dyn Fn(&serde_json::Value) -> bool| mine().flat_map(|b| &b.production).filter(|p| catalog.unit(&p.unit_id).is_some_and(f)).count();
        let rides = mine().filter(|e| is_craft(e)).count() + ordered(&is_ride);
        let men = mine().filter(|e| is_operator(e)).count() + ordered(&operates);
        rides >= (1 + men / 5).min(4)
    }

    pub(super) fn bot_commandos(&mut self, owner: usize) {
        if !self.entities.values().any(|e| e.owner == owner && (is_craft(e) || is_operator(e))) && !self.raiding(owner) {
            return;
        }
        let Some(home) = self.bot_home(owner).map(milli) else { return };
        let Some(memory) = self.bots.get_mut(&owner) else { return };
        let mut out = std::mem::take(&mut memory.sorties);
        let next = memory.sortie_at;
        let flak = self.fire_from_below(self.players[owner].team);
        out.retain_mut(|s| self.step_sortie(owner, s, home, &flak));
        // Whoever is on such a job is nobody else's to order about.
        let mut busy: BTreeSet<EntityId> = out.iter().flat_map(|s| s.men.iter().copied().chain([s.craft])).collect();
        for r in self.raids.iter().filter(|r| r.owner == owner) {
            busy.extend(r.team.iter().chain(&r.birds).chain(&r.chinook));
        }
        for u in self.entities.values_mut().filter(|u| u.owner == owner && u.kind == EntityKind::Unit) {
            u.tac.raid = busy.contains(&u.id) || is_craft(u);
        }
        if self.tick >= next.max(FROM) && out.len() < OUT {
            let more = self.plan_sorties(owner, home, &flak, &busy, OUT - out.len());
            let wait = if more.is_empty() { 8 * TPS } else { REST };
            out.extend(more);
            if let Some(m) = self.bots.get_mut(&owner) {
                m.sortie_at = self.tick + wait;
            }
        }
        self.crafts_at_home(owner, home, &out, &flak);
        self.look_round(owner);
        self.charges_on_the_way(owner, &busy);
        self.lead_raid(owner);
        if let Some(m) = self.bots.get_mut(&owner) {
            m.sorties = out;
        }
    }

    fn fire_from_below(&self, team: u8) -> Vec<Fire> {
        let mut all: Vec<Fire> = self.known_flak(team).into_iter().map(|f| (f.0, f.1, f.2, TOO_MUCH)).collect();
        let known: BTreeSet<EntityId> = all.iter().map(|f| f.2).collect();
        let up = |d: &serde_json::Value| ["w", "w2"].iter().any(|w| d[*w].is_object() && tactics::has(&d[*w]["aa"]));
        all.extend(
            self.entities
                .values()
                .filter(|e| self.players[e.owner].team != team && e.hp > 0 && e.inside.is_none() && e.construction.is_none() && !known.contains(&e.id))
                .filter(|e| abilities::unit_def(e).is_some_and(up))
                .filter(|e| if e.kind == EntityKind::Building { !self.fog || self.explored(team, e.x, e.z) } else { self.sees(team, e) })
                .map(|e| ((e.x, e.z), f64::from(e.spec.range_milli) / 1000.0, e.id, f64::from(e.spec.cost))),
        );
        all
    }

    /// Whether more shoots at `craft` on the way from `a` to `b` than it can
    /// take, flying as low as `owner`'s people do.
    fn covered(&self, owner: usize, craft: EntityId, flak: &[Fire], a: P, b: P) -> bool {
        let low = self.low_flight()[owner] as f64 / 1000.0;
        let fire: f64 = flak.iter().filter(|f| self.entities.contains_key(&f.2) && raid::off_way(f.0, a, b) < f.1 * low + 3.0).map(|f| f.3).sum();
        fire > self.entities.get(&craft).map_or(0.0, |c| f64::from(c.spec.cost) * 0.6)
    }

    /// What the enemy is known to have on the ground round `at`, in dollars.
    fn worth_around(&self, team: u8, at: P, r: i64) -> f64 {
        self.entities
            .values()
            .filter(|e| self.players[e.owner].team != team && e.spec.damage > 0 && !airborne(e) && near(e, at, r))
            .filter(|e| if e.kind == EntityKind::Building { !self.fog || self.explored(team, e.x, e.z) } else { self.sees(team, e) })
            .map(|e| f64::from(e.spec.cost) * f64::from(e.hp.max(0)) / f64::from(e.spec.hp.max(1)))
            .sum()
    }

    /// Fill what crafts are ready with men who have nothing to do, and pick
    /// somewhere to go for all of them.
    fn plan_sorties(&self, owner: usize, home: P, flak: &[Fire], busy: &BTreeSet<EntityId>, room: usize) -> Vec<Sortie> {
        let team = self.players[owner].team;
        // Who has nothing better to do: SEAL or not, where, who.
        let mut men: Vec<(bool, P, EntityId)> = self
            .entities
            .values()
            .filter(|e| e.owner == owner && e.inside.is_none() && !busy.contains(&e.id) && is_operator(e))
            .filter(|e| e.hp * 10 > e.spec.hp * 6 && matches!(e.order, Order::Idle | Order::AttackMove { .. } | Order::Guard { .. }))
            .map(|e| (abilities::unit_def(e).is_some_and(|d| d["c4"].is_object()), (e.x, e.z), e.id))
            .collect();
        let crafts: Vec<&Entity> = self
            .entities
            .values()
            .filter(|e| e.owner == owner && is_craft(e) && !busy.contains(&e.id) && e.hp * 10 > e.spec.hp * 7 && near(e, home, 55_000))
            .take(room)
            .collect();
        let mut loads: Vec<(EntityId, P, Vec<EntityId>)> = Vec::new();
        for c in crafts {
            // The nearest, one of the SEALs among them at most.
            let seats = (self.seats(c) - self.seats_used(c)).clamp(0, 6) as usize;
            men.sort_by_key(|m| (distance_sq(m.1.0, m.1.1, c.x, c.z), m.2));
            let (mut load, mut seal) = (Vec::new(), false);
            men.retain(|m| {
                let take = load.len() < seats && !(m.0 && seal) && distance_sq(m.1.0, m.1.1, c.x, c.z) < WALK * WALK;
                if take {
                    seal |= m.0;
                    load.push(m.2);
                }
                !take
            });
            if load.len() >= 3 {
                loads.push((c.id, (c.x, c.z), load));
            }
        }
        if loads.is_empty() {
            return Vec::new();
        }
        let men: Vec<EntityId> = loads.iter().flat_map(|l| l.2.iter().copied()).collect();
        let Some((target, drop)) = self.pick_goal(owner, loads[0].0, loads[0].1, &men, flak) else { return Vec::new() };
        loads.into_iter().map(|(craft, _, men)| Sortie { craft, men, target, drop, leg: Leg::Load, since: self.tick, turns: 0 }).collect()
    }

    /// The best site or building `men` can be flown to from `from`, and where
    /// they get off.
    fn pick_goal(&self, owner: usize, craft: EntityId, from: P, men: &[EntityId], flak: &[Fire]) -> Option<(Goal, P)> {
        let team = self.players[owner].team;
        let worth: f64 = men.iter().filter_map(|id| self.entities.get(id)).map(|e| f64::from(e.spec.cost)).sum();
        let mut best: Option<(f64, Goal, P)> = None;
        for o in self.objectives.iter().filter(|o| o.kind.flagged() && o.owner.is_none_or(|p| self.players[p].team != team)) {
            let Some(drop) = self.beside_spot((o.x, o.z), o.radius + 1000, from) else { continue };
            let score = 5.0 / (1.0 + raid::span(from, drop) / 120.0);
            if best.is_some_and(|b| b.0 >= score) || self.covered(owner, craft, flak, from, drop) || self.worth_around(team, (o.x, o.z), 24_000) > worth * 0.8 {
                continue;
            }
            best = Some((score, Goal::Site(o.id), drop));
        }
        // Rifles do nothing to a building, that takes someone with a charge.
        let charges = men.iter().filter_map(|id| self.entities.get(id)).any(|e| abilities::unit_def(e).is_some_and(|d| d["c4"].is_object()));
        for t in self.entities.values().filter(|t| charges && t.kind == EntityKind::Building && t.hp > 0 && self.players[t.owner].team != team) {
            let v = abilities::unit_def(t).map_or(0.0, prize);
            if v <= 0.0 || self.fog && !self.explored(team, t.x, t.z) {
                continue;
            }
            let Some(drop) = self.beside_it(t, from) else { continue };
            let score = v / (1.0 + raid::span(from, drop) / 120.0);
            if best.is_some_and(|b| b.0 >= score) || self.covered(owner, craft, flak, from, drop) || self.worth_around(team, (t.x, t.z), 22_000) > worth * 0.8 {
                continue;
            }
            best = Some((score, Goal::Building(t.id), drop));
        }
        best.map(|b| (b.1, b.2))
    }

    /// A few meters off `t`, on the side they come from.
    fn beside_it(&self, t: &Entity, from: P) -> Option<P> {
        self.beside_spot((t.x, t.z), powers::radius_of(t) + 7000, from)
    }

    fn beside_spot(&self, at: P, reach: i32, from: P) -> Option<P> {
        let (dx, dz) = (i64::from(from.0 - at.0), i64::from(from.1 - at.1));
        let len = (isqrt((dx * dx + dz * dz) as u64) as i64).max(1);
        let reach = i64::from(reach);
        let (x, z) = (at.0 + (dx * reach / len) as i32, at.1 + (dz * reach / len) as i32);
        let Some(map) = self.terrain.as_ref() else { return Some((x, z)) };
        let (cx, cz) = map.world_cell(x, z);
        map.nearest_walkable(cx, cz, crate::terrain::Foot::Boots, 6).map(|c| map.cell_center(c.0, c.1))
    }

    fn step_sortie(&mut self, owner: usize, s: &mut Sortie, home: P, flak: &[Fire]) -> bool {
        s.men.retain(|id| self.entities.get(id).is_some_and(|e| e.hp > 0 && e.owner == owner));
        let Some(c) = self.entities.get(&s.craft).filter(|e| e.hp > 0) else { return false };
        let (at, hurt, inside) = ((c.x, c.z), c.hp * 10 < c.spec.hp * 4, self.occupants(c));
        let since = self.tick - s.since;
        let team = self.players[owner].team;
        let gone = match s.target {
            Goal::Building(id) => self.entities.get(&id).is_none_or(|t| t.hp <= 0 || self.players[t.owner].team == team),
            Goal::Site(id) => self.objectives.get(id as usize).is_none_or(|o| o.owner.is_some_and(|p| self.players[p].team == team)),
        };
        let crew: f64 = s.men.iter().chain([&s.craft]).filter_map(|id| self.entities.get(id)).map(|e| f64::from(e.spec.cost)).sum();
        let mut next = s.leg;
        match s.leg {
            Leg::Load => {
                let out: Vec<EntityId> = s.men.iter().copied().filter(|id| !inside.contains(id)).collect();
                if out.is_empty() || since > LOAD {
                    // Off with those who made it, if they are enough.
                    s.men.retain(|id| inside.contains(id));
                    next = if s.men.len() >= 3 && !gone { Leg::Fly } else { Leg::Home };
                } else {
                    // It comes to meet them.
                    let far = out.iter().filter_map(|id| self.entities.get(id)).map(|e| (distance_sq(e.x, e.z, at.0, at.1), (e.x, e.z))).min();
                    if let Some((_, p)) = far.filter(|f| f.0 > 7000 * 7000) {
                        self.fly_to(owner, s.craft, p);
                    }
                    let ids = out.into_iter().filter(|id| !matches!(self.entities[id].order, Order::Enter { target } if target == s.craft)).collect::<Vec<_>>();
                    if !ids.is_empty() {
                        self.command(owner, Command::Enter { ids, target: s.craft }).ok();
                    }
                }
            }
            Leg::Fly => {
                if gone || hurt || self.covered(owner, s.craft, flak, at, s.drop) {
                    next = Leg::Home;
                } else if near(&self.entities[&s.craft], s.drop, 4000) {
                    self.command(owner, Command::Unload { carrier: s.craft, one: None }).ok();
                    next = Leg::Fight;
                } else {
                    self.fly_to(owner, s.craft, s.drop);
                }
            }
            Leg::Fight => {
                let ground: Vec<EntityId> = s.men.iter().copied().filter(|id| !inside.contains(id)).collect();
                self.assault(owner, &ground, s.target);
                if since > 3 * TPS {
                    // Cover from above.
                    self.fight_at(owner, s.craft, s.drop);
                }
                let hot = hurt || self.covered(owner, s.craft, flak, at, at);
                if let (true, Goal::Site(site)) = (gone, s.target) {
                    // Theirs now, and they stay to keep it.
                    self.guard_site(owner, site, &ground);
                    s.men.clear();
                    next = Leg::Home;
                } else if hot {
                    next = Leg::Home;
                } else if since > 4 * TPS && self.worth_around(team, s.drop, 26_000) > crew * 1.5 {
                    next = Leg::Lift;
                } else if gone && since > 4 * TPS || since > FIGHT || ground.is_empty() && since > 4 * TPS {
                    next = if ground.is_empty() { Leg::Home } else { Leg::Lift };
                }
            }
            Leg::Lift => {
                let ground: Vec<EntityId> = s.men.iter().copied().filter(|id| !inside.contains(id)).collect();
                if ground.is_empty() || since > LOAD || hurt {
                    next = Leg::Home;
                } else if near(&self.entities[&s.craft], s.drop, 4000) {
                    let ids = ground.into_iter().filter(|id| !matches!(self.entities[id].order, Order::Enter { .. })).collect::<Vec<_>>();
                    if !ids.is_empty() {
                        self.command(owner, Command::Enter { ids, target: s.craft }).ok();
                    }
                } else {
                    self.fly_to(owner, s.craft, s.drop);
                    self.command(owner, Command::Move { ids: ground, x: s.drop.0, z: s.drop.1 }).ok();
                }
            }
            Leg::Home => {
                if near(&self.entities[&s.craft], home, 16_000) {
                    if !inside.is_empty() {
                        self.command(owner, Command::Unload { carrier: s.craft, one: None }).ok();
                    }
                    return !inside.is_empty() && since < 60 * TPS;
                }
                // Out of the fire: somewhere else, before all of them are flown home.
                let goal = if s.turns < 3 && !hurt && inside.len() >= 3 && !self.covered(owner, s.craft, flak, at, at) { self.pick_goal(owner, s.craft, at, &inside, flak) } else { None };
                if let Some((target, drop)) = goal {
                    s.men = inside;
                    (s.target, s.drop, s.turns) = (target, drop, s.turns + 1);
                    next = Leg::Fly;
                } else {
                    self.fly_to(owner, s.craft, home);
                }
            }
        }
        if next != s.leg {
            s.leg = next;
            s.since = self.tick;
        }
        true
    }

    fn fly_to(&mut self, owner: usize, id: EntityId, to: P) {
        if !matches!(self.entities[&id].order, Order::Move { x, z } if (x, z) == to) {
            self.command(owner, Command::Move { ids: vec![id], x: to.0, z: to.1 }).ok();
        }
    }

    fn fight_at(&mut self, owner: usize, id: EntityId, to: P) {
        let e = &self.entities[&id];
        if matches!(e.order, Order::Move { .. }) || matches!(e.order, Order::Idle) && !near(e, to, 9000) {
            self.command(owner, Command::AttackMove { ids: vec![id], x: to.0, z: to.1 }).ok();
        }
    }

    /// SEALs with a charge go for `target`, the others too unless they are busy
    /// shooting back.
    fn assault(&mut self, owner: usize, men: &[EntityId], target: Goal) {
        let target = match target {
            Goal::Building(id) => id,
            Goal::Site(objective) => {
                let ids: Vec<EntityId> = men.iter().copied().filter(|id| !matches!(self.entities[id].order, Order::Capture { .. } | Order::Attack { .. })).collect();
                if !ids.is_empty() {
                    self.command(owner, Command::Capture { ids, objective }).ok();
                }
                return;
            }
        };
        if !self.entities.contains_key(&target) {
            return;
        }
        let tick = self.tick;
        let ids: Vec<EntityId> = men
            .iter()
            .copied()
            .filter(|id| {
                let e = &self.entities[id];
                let charge = tick >= e.tac.c4_ready && abilities::unit_def(e).is_some_and(|d| d["c4"].is_object());
                match e.order {
                    Order::Attack { target: t } => charge && t != target,
                    Order::Move { .. } => false,
                    _ => true,
                }
            })
            .collect();
        if !ids.is_empty() {
            self.command(owner, Command::Attack { ids, target }).ok();
        }
    }

    /// Where crafts without a job are of use: over men who have enemies at their
    /// site, or else over the attack.
    fn help_wanted(&self, owner: usize) -> Vec<P> {
        let team = self.players[owner].team;
        let men: Vec<P> = self.entities.values().filter(|e| e.owner == owner && e.kind == EntityKind::Unit && e.spec.class == UnitClass::Infantry && e.inside.is_none()).map(|e| (e.x, e.z)).collect();
        let mut all: Vec<P> = self
            .objectives
            .iter()
            .map(|o| (o.x, o.z))
            .filter(|&o| men.iter().filter(|m| raid::span(**m, o) < 25.0).count() >= 2 && self.worth_around(team, o, 32_000) > 0.0)
            .collect();
        let out: Vec<P> = self.bots.get(&owner).into_iter().flat_map(|m| &m.stance).filter(|s| *s.1 == super::ai::Stance::Attack).filter_map(|s| self.entities.get(s.0)).filter(|e| !airborne(e)).map(|e| (e.x, e.z)).collect();
        if out.len() >= 4 {
            // Over the one in the middle of them.
            let n = out.len() as i64;
            let mid = ((out.iter().map(|p| i64::from(p.0)).sum::<i64>() / n) as i32, (out.iter().map(|p| i64::from(p.1)).sum::<i64>() / n) as i32);
            all.extend(out.into_iter().min_by_key(|p| (distance_sq(p.0, p.1, mid.0, mid.1), *p)));
        }
        all
    }

    /// Crafts without a job meet whoever comes near home, help out where they
    /// can, and wait at home otherwise.
    fn crafts_at_home(&mut self, owner: usize, home: P, out: &[Sortie], flak: &[Fire]) {
        let alert = self.players[owner].alert.filter(|a| self.tick.saturating_sub(a.tick) < 6 * TPS).map(|a| (a.x, a.z));
        let flying: BTreeSet<EntityId> = self.raids.iter().flat_map(|r| r.birds.iter().copied()).chain(out.iter().map(|s| s.craft)).collect();
        let idle: Vec<EntityId> = self.entities.values().filter(|e| e.owner == owner && is_craft(e) && !flying.contains(&e.id)).map(|e| e.id).collect();
        let help = if idle.is_empty() { Vec::new() } else { self.help_wanted(owner) };
        for id in idle {
            let e = &self.entities[&id];
            let at = (e.x, e.z);
            let fit = e.hp * 2 > e.spec.hp && !self.covered(owner, id, flak, at, at);
            let clear = |p: &P| fit && !self.covered(owner, id, flak, at, *p);
            let call = alert.filter(|p| raid::span(*p, home) < 45.0 && clear(p));
            if let Some(p) = call.or_else(|| help.iter().copied().find(clear)) {
                self.fight_at(owner, id, p);
            } else if !near(e, home, if fit && matches!(e.order, Order::Attack { .. }) { 40_000 } else { 12_000 }) {
                // No chases, and nobody hangs about in the fire.
                self.fly_to(owner, id, home);
            }
        }
    }

    /// SEALs who come past something worth a charge.
    fn charges_on_the_way(&mut self, owner: usize, busy: &BTreeSet<EntityId>) {
        let (team, tick) = (self.players[owner].team, self.tick);
        let jobs: Vec<(EntityId, EntityId)> = self
            .entities
            .values()
            .filter(|e| e.owner == owner && e.inside.is_none() && !busy.contains(&e.id) && tick >= e.tac.c4_ready && !matches!(e.order, Order::Enter { .. }))
            .filter(|e| abilities::unit_def(e).is_some_and(|d| d["c4"].is_object()))
            .filter_map(|e| {
                self.entities
                    .values()
                    .filter(|t| t.kind == EntityKind::Building && t.hp > 0 && !civ::is_civ(t) && self.players[t.owner].team != team && near(t, (e.x, e.z), 24_000))
                    .filter(|t| !self.fog || self.explored(team, t.x, t.z))
                    // Guns first.
                    .min_by_key(|t| (t.spec.damage <= 0, distance_sq(e.x, e.z, t.x, t.z), t.id))
                    .map(|t| (e.id, t.id))
            })
            .collect();
        for (id, target) in jobs {
            if !matches!(self.entities[&id].order, Order::Attack { target: t } if t == target) || self.entities[&id].resume.is_some() {
                self.command(owner, Command::Attack { ids: vec![id], target }).ok();
            }
        }
    }

    /// The men of a night raid: to the headquarters if there is one close by,
    /// or else to the site, and back to the pickup in time.
    fn lead_raid(&mut self, owner: usize) {
        let Some(r) = self.raids.iter().find(|r| r.owner == owner).cloned() else { return };
        let team = self.players[owner].team;
        let men: Vec<EntityId> = r.team.iter().copied().filter(|id| self.entities.get(id).is_some_and(|e| e.inside.is_none())).collect();
        if men.is_empty() {
            return;
        }
        // A site they took they keep, the Chinook goes home without them.
        let took = self.objectives.iter().filter(|o| o.owner == Some(owner)).map(|o| (distance_sq(o.x, o.z, r.at.0, r.at.1), o.id, (o.x, o.z))).filter(|o| o.0 < 34_000 * 34_000).min();
        if let Some((_, site, to)) = took.filter(|_| r.prisoner.is_none() && r.held.is_none()) {
            let stay: Vec<EntityId> = men.iter().copied().filter(|id| near(&self.entities[id], to, 30_000)).collect();
            self.guard_site(owner, site, &stay);
            if let Some(r) = self.raids.iter_mut().find(|r| r.owner == owner) {
                r.team.retain(|id| !stay.contains(id));
            }
            return;
        }
        let back = matches!(r.stage, raid::Stage::Return | raid::Stage::Boarding) || r.stage == raid::Stage::Ground && (r.prisoner.is_some() || self.tick - r.since > 33 * TPS);
        if back {
            let ids: Vec<EntityId> = men.into_iter().filter(|id| !near(&self.entities[id], r.at, 4500) && !matches!(self.entities[id].order, Order::Move { x, z } if (x, z) == r.at)).collect();
            if !ids.is_empty() {
                self.command(owner, Command::Move { ids, x: r.at.0, z: r.at.1 }).ok();
            }
            return;
        }
        if r.stage != raid::Stage::Ground {
            return;
        }
        let goal = self
            .entities
            .values()
            .filter(|b| b.kind == EntityKind::Building && b.hp > 0 && self.players[b.owner].team != team && near(b, r.at, 34_000))
            .max_by_key(|b| (abilities::unit_def(b).is_some_and(|d| d["role"] == "hq"), std::cmp::Reverse(distance_sq(b.x, b.z, r.at.0, r.at.1))))
            .map(|b| (abilities::unit_def(b).is_some_and(|d| d["role"] == "hq"), b.id));
        let Some((_, target)) = goal.filter(|g| g.0) else {
            let site = self
                .objectives
                .iter()
                .filter(|o| o.kind.flagged() && o.owner.is_none_or(|p| self.players[p].team != team))
                .map(|o| (distance_sq(o.x, o.z, r.at.0, r.at.1), o.id))
                .filter(|o| o.0 < 34_000 * 34_000)
                .min();
            if let Some((_, id)) = site {
                self.assault(owner, &men, Goal::Site(id));
            }
            return;
        };
        // Straight to its walls, and there they stay.
        let Some((x, z)) = self.beside_it(&self.entities[&target], r.at) else { return };
        let (there, away): (Vec<EntityId>, Vec<EntityId>) = men.into_iter().partition(|id| footprint::beside(&self.entities[&target], self.entities[id].x, self.entities[id].z, 6000));
        let away: Vec<EntityId> = away.into_iter().filter(|id| !matches!(self.entities[id].order, Order::Move { .. })).collect();
        if !away.is_empty() {
            self.command(owner, Command::Move { ids: away, x, z }).ok();
        }
        for id in there {
            let e = &self.entities[&id];
            if !matches!((&e.order, &e.resume), (Order::Guard { .. }, _) | (_, Some(Order::Guard { .. }))) {
                let (x, z) = (e.x, e.z);
                self.command(owner, Command::Guard { ids: vec![id], x, z, radius: 4000 }).ok();
            }
        }
    }

    /// Remember what stands round every headquarters and site in sight.
    fn look_round(&mut self, owner: usize) {
        if !self.players[owner].powers.iter().any(|p| p.id == "nightraid") {
            return;
        }
        let (team, tick) = (self.players[owner].team, self.tick);
        let hqs = self.entities.values().filter(|t| t.kind == EntityKind::Building && t.hp > 0 && self.players[t.owner].team != team && abilities::unit_def(t).is_some_and(|d| d["role"] == "hq")).map(|t| (true, t.id, (t.x, t.z)));
        let sites = self.objectives.iter().map(|o| (false, o.id, (o.x, o.z)));
        let seen: Vec<Look> = hqs
            .chain(sites)
            .filter(|&(_, _, at)| self.sees_point(team, at.0, at.1))
            .map(|(hq, id, at)| Look { hq, id, tick, worth: self.worth_around(team, at, 24_000), flak: self.flak_on_wheels(team, at) })
            .collect();
        if let Some(m) = self.bots.get_mut(&owner) {
            m.looks.retain(|l| tick < l.tick + FRESH && !seen.iter().any(|s| (s.hq, s.id) == (l.hq, l.id)));
            m.looks.extend(seen);
        }
    }

    fn flak_on_wheels(&self, team: u8, at: P) -> usize {
        self.entities.values().filter(|e| e.kind == EntityKind::Unit && raid::span((e.x, e.z), at) < 40.0 && self.is_flak(team, e)).count()
    }

    /// Where a bot sends its night raid (map units): beside an enemy
    /// headquarters somebody has looked at within the last minute and found
    /// thinly held, a person's not before the bots may come for him at all, or
    /// else to a site the enemy holds.
    pub(super) fn raid_spot(&self, owner: usize, looks: &[Look]) -> Option<(f64, f64)> {
        if self.raiding(owner) {
            return None;
        }
        let team = self.players[owner].team;
        let level = self.players[owner].bot.unwrap_or(0);
        let home = self.bot_home(owner).map(milli)?;
        let look = |hq: bool, id: u32| looks.iter().find(|l| (l.hq, l.id) == (hq, id));
        let fair = |p: usize| self.players[p].bot.is_some() || (self.tick as f64) > threat::turns(level) * TPS as f64;
        let low = self.low_flight()[owner] as f64 / 1000.0;
        // What moves about counts as it was at the last look.
        let flak: Vec<_> = self.known_flak(team).into_iter().filter(|f| self.entities.get(&f.2).is_some_and(|e| e.kind == EntityKind::Building)).collect();
        let hqs = self
            .entities
            .values()
            .filter(|t| t.kind == EntityKind::Building && t.hp > 0 && self.players[t.owner].team != team && fair(t.owner) && abilities::unit_def(t).is_some_and(|d| d["role"] == "hq"))
            .filter_map(|t| Some((9.0, *look(true, t.id).filter(|l| l.worth < HELD)?, self.beside_it(t, home)?)));
        let sites = self.objectives.iter().filter(|o| o.kind.flagged() && o.owner.is_some_and(|p| self.players[p].team != team)).filter_map(|o| {
            let l = look(false, o.id).copied().unwrap_or(Look { hq: false, id: o.id, tick: 0, worth: UNSEEN, flak: 0 });
            Some((4.0 + holdings::worth(o), l, self.beside_spot((o.x, o.z), o.radius / 2, home)?))
        });
        let mut best: Option<(f64, P)> = None;
        for (v, l, drop) in hqs.chain(sites) {
            // The jets take three of them, the nearest; another one still up
            // over the drop is one too many.
            let mut over: Vec<f64> = flak.iter().map(|f| (raid::span(f.0, drop), f.1)).filter(|f| f.0 < f.1 * low + 4.0).map(|f| f.0).collect();
            over.sort_by(f64::total_cmp);
            if over.len() + l.flak > 3 || over.last().is_some_and(|&far| far > 21.0) || l.worth > 2600.0 {
                continue;
            }
            let score = v - l.worth / 900.0 - (over.len() + l.flak) as f64;
            if best.is_none_or(|b| score > b.0) {
                best = Some((score, drop));
            }
        }
        best.map(|(_, p)| (f64::from(p.0) / 1000.0, f64::from(p.1) / 1000.0))
    }
}
