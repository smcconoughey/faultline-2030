//! Carriers that look after their men (`Command::AutoTroops`; off until the
//! player turns it on). With nothing to do and no enemy near they pick up idle
//! soldiers around them. Hit hard, they set everyone down where the men can
//! deal with whoever fired, and get on with what they were told. Once it has
//! been quiet for a while they fetch the same men again.
//!
//! The player's orders stand: a carrier or a soldier that gets one is left
//! alone, and somebody told to stop or put out by hand stays where he is until
//! he is told something else.

use super::abilities::unit_def;
use super::*;
use crate::terrain::Foot;

const TPS: u64 = TICKS_PER_SECOND as u64;
/// How far around it a carrier looks for men, and how far it goes for its own.
const REACH: i32 = 20_000;
const FETCH: i32 = 160_000;
/// It drives to meet men further off than this.
const MEET: i64 = 7000;
/// No loading with an armed enemy this close.
const NEAR: i64 = 35_000;
/// Nor does anybody get out this close to one.
const CLOSE: i64 = 12_000;
/// Percent of its health lost within `SPAN` that sends the men out.
const HURT: i64 = 8;
const SPAN: u64 = 3 * TPS;
/// So long without a shot or an enemy near, and the fight is over.
const QUIET: u64 = 10 * TPS;
/// Longest flight to a place to set them down.
const FLIGHT: i64 = 4 * TPS as i64;
/// Longest wait for men who don't get through.
const PATIENCE: u64 = 25 * TPS;
/// Ticks between two men getting out: on ropes, through a door, in a hurry.
const ROPE: u64 = 7;
const DOOR: u64 = 5;
const RUSH: u64 = 3;
/// How far beyond their range men go after whoever fired.
const CHASE: i32 = 40_000;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Auto {
    pub on: bool,
    #[serde(default)]
    pub stage: Stage,
    /// The men it called, or set down and will fetch again.
    #[serde(default)]
    pub men: Vec<EntityId>,
    /// When it did: an order given later is the player's.
    #[serde(default)]
    since: u64,
    /// Whoever hit it last, and where he stood.
    #[serde(default)]
    by: Option<(EntityId, i32, i32)>,
    /// What it lost lately, and its health a step ago.
    #[serde(default)]
    hits: Vec<(u64, i32)>,
    #[serde(default)]
    hp: i32,
    /// Leaves the men where they are until then.
    #[serde(default)]
    wait: u64,
    /// The side they get out on, away from the shooter; (0, 0) straight down.
    #[serde(default)]
    side: (i16, i16),
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub enum Stage {
    #[default]
    Rest,
    /// Its men are coming aboard, and it goes to meet them at `to`.
    Fetch { to: Option<(i32, i32)> },
    /// Taking them to a place to get out, then on with what it was doing.
    Carry { to: (i32, i32), order: Order, resume: Option<Order> },
    /// They are getting out.
    Out,
    /// They are fighting; when somebody last saw or heard anything of it.
    Fight { heard: u64 },
}

impl Auto {
    fn lost(&self) -> i64 {
        self.hits.iter().map(|h| i64::from(h.1)).sum()
    }

    /// Ticks until it is shot down if this goes on.
    fn left(&self, e: &Entity, tick: u64) -> i64 {
        let over = self.hits.first().map_or(SPAN, |h| tick - h.0).max(TPS / 2) as i64;
        if self.lost() > 0 { i64::from(e.hp) * over / self.lost() } else { FLIGHT * 4 }
    }
}

/// On its way to set its men down, or doing it: nobody else steers it then.
pub(super) fn busy(e: &Entity) -> bool {
    e.tac.auto.as_ref().is_some_and(|a| matches!(a.stage, Stage::Carry { .. } | Stage::Out))
}

/// Carriers with the setting: vehicles, aircraft and boats that take soldiers,
/// but none that flies or sails by a plan of its own.
pub fn has_auto(e: &Entity) -> bool {
    let seats = |d: &serde_json::Value| ["ride", "carry"].iter().any(|k| d[*k].as_f64().unwrap_or(0.0) > 0.0);
    e.kind == EntityKind::Unit && !e.tac.raid && unit_def(e).is_some_and(|d| seats(d) && !json_truthy(&d["auto"]) && !json_truthy(&d["auton"]))
}

pub fn is_on(e: &Entity) -> bool {
    e.tac.auto.as_ref().is_some_and(|a| a.on)
}

/// Where somebody getting out of `c` comes to stand.
pub(super) fn way_out(c: &Entity, id: EntityId) -> (i32, i32) {
    let Some(a) = c.tac.auto.as_ref().filter(|a| a.side != (0, 0)) else { return (c.x, c.z) };
    let (sx, sz) = (i32::from(a.side.0), i32::from(a.side.1));
    let (back, across) = (body(c) + 2200, (id % 3) as i32 * 1900 - 1900);
    (c.x + (sx * back - sz * across) / 1000, c.z + (sz * back + sx * across) / 1000)
}

fn body(e: &Entity) -> i32 {
    (unit_def(e).and_then(|d| d["r"].as_f64()).unwrap_or(1.5) * 1000.0) as i32
}

pub(super) fn halt(e: &mut Entity, order: Order, resume: Option<Order>) {
    e.order = order;
    e.resume = resume;
    e.path.clear();
    e.path_target = None;
}

/// Unit vector in thousandths.
fn toward(from: (i32, i32), to: (i32, i32)) -> Option<(i32, i32)> {
    let (dx, dz) = (i64::from(to.0) - i64::from(from.0), i64::from(to.1) - i64::from(from.1));
    let len = isqrt((dx * dx + dz * dz) as u64) as i64;
    (len > 0).then(|| ((dx * 1000 / len) as i32, (dz * 1000 / len) as i32))
}

impl Game {
    pub(super) fn auto_troops(&mut self, owner: usize, ids: &[EntityId], on: bool) -> Result<(), GameError> {
        if ids.is_empty() || ids.len() > MAX_ORDER_IDS {
            return Err(GameError::InvalidCommand);
        }
        let mut kinds = BTreeSet::new();
        for id in ids {
            let e = self.entities.get(id).ok_or(GameError::EntityNotFound)?;
            if e.owner != owner {
                return Err(GameError::Unauthorized);
            }
            kinds.extend(e.catalog_id.clone().filter(|_| has_auto(e)));
        }
        if kinds.is_empty() {
            return Err(GameError::InvalidCommand);
        }
        // Those already there keep theirs; whatever is built later goes by this.
        for e in self.entities.values_mut().filter(|e| e.owner == owner && has_auto(e)) {
            if e.catalog_id.as_ref().is_some_and(|c| kinds.contains(c)) {
                e.tac.auto.get_or_insert_default();
            }
        }
        for id in ids {
            let Some(e) = self.entities.get_mut(id).filter(|e| has_auto(e)) else { continue };
            if is_on(e) != on {
                self.let_go(*id);
                let e = self.entities.get_mut(id).expect("checked");
                e.tac.auto = Some(Box::new(Auto { on, ..Auto::default() }));
            }
        }
        for k in kinds {
            self.players[owner].auto_troops.insert(k, on);
        }
        Ok(())
    }

    /// The soldiers and carriers an order from the player is about, and whether
    /// the men are to stay where it leaves them.
    pub(super) fn meant_by(&self, cmd: &Command) -> Vec<(EntityId, bool)> {
        let aboard = |c: &EntityId| self.entities.get(c).map(|c| self.occupants(c)).unwrap_or_default().into_iter().map(|u| (u, true));
        match cmd {
            Command::Queue { cmd } => self.meant_by(cmd),
            Command::Unload { carrier, one: Some(one) } => vec![(*carrier, false), (*one, true)],
            Command::Unload { carrier, .. } => aboard(carrier).chain([(*carrier, false)]).collect(),
            Command::UnloadAt { ids, .. } => ids.iter().flat_map(aboard).chain(ids.iter().map(|&id| (id, false))).collect(),
            Command::Stop { ids } => ids.iter().map(|&id| (id, true)).collect(),
            Command::Lock { ids, on } => ids.iter().map(|&id| (id, *on)).collect(),
            _ => cmd.replaces_queue_of().iter().map(|&id| (id, false)).collect(),
        }
    }

    pub(super) fn note_orders(&mut self, owner: usize, meant: Vec<(EntityId, bool)>) {
        let tick = self.tick;
        for (id, stay) in meant {
            if let Some(e) = self.entities.get_mut(&id).filter(|e| e.owner == owner) {
                (e.tac.told, e.tac.stay) = (tick.max(1), stay);
            }
        }
    }

    pub(super) fn update_autoload(&mut self) {
        let tick = self.tick;
        if tick % 15 == 0 && self.players.iter().any(|p| !p.auto_troops.is_empty()) {
            let players = &self.players;
            for e in self.entities.values_mut().filter(|e| e.kind == EntityKind::Unit && e.tac.auto.is_none()) {
                let Some(&on) = e.catalog_id.as_ref().and_then(|c| players[e.owner].auto_troops.get(c)) else { continue };
                if has_auto(e) {
                    e.tac.auto = Some(Box::new(Auto { on, ..Auto::default() }));
                }
            }
        }
        let ids: Vec<EntityId> = self.entities.values().filter(|e| e.hp > 0 && is_on(e) && !e.tac.lock && !self.bots.contains_key(&e.owner)).map(|e| e.id).collect();
        for id in ids {
            let e = self.entities.get_mut(&id).expect("live");
            let Some(mut a) = e.tac.auto.take() else { continue };
            if a.hp > e.hp {
                a.hits.push((tick, a.hp - e.hp));
            }
            a.hp = e.hp;
            a.hits.retain(|h| h.0 + SPAN > tick);
            self.look_after(id, &mut a);
            if let Some(e) = self.entities.get_mut(&id) {
                e.tac.auto = Some(a);
            }
        }
    }

    /// Who fired on carriers with the setting on in this step.
    pub(super) fn note_shooters(&mut self, hits: &[(EntityId, EntityId)]) {
        for (id, by) in hits {
            if !self.entities.get(id).is_some_and(is_on) {
                continue;
            }
            // The house or vehicle he fires from, if he is inside one.
            let by = self.entities.get(by).map(|s| s.inside.and_then(|c| self.entities.get(&c)).unwrap_or(s)).map(|s| (s.id, s.x, s.z));
            if let Some(a) = self.entities.get_mut(id).and_then(|e| e.tac.auto.as_mut()) {
                a.by = by.or(a.by);
            }
        }
    }

    fn look_after(&mut self, id: EntityId, a: &mut Auto) {
        let tick = self.tick;
        let e = &self.entities[&id];
        if e.tac.told > a.since && a.stage != Stage::Rest {
            // The player has taken over. In the middle of a fight he gets to
            // keep his men aboard for a while.
            if !matches!(a.stage, Stage::Fetch { .. }) {
                a.wait = tick + QUIET;
            }
            self.call_back(id, a);
            a.stage = Stage::Rest;
        }
        let e = &self.entities[&id];
        let hurt = a.lost() * 100 >= i64::from(e.spec.hp) * HURT && tick >= a.wait;
        let turn = (tick + u64::from(id)) % 10 == 0;
        a.stage = match std::mem::take(&mut a.stage) {
            Stage::Rest | Stage::Fetch { .. } | Stage::Fight { .. } if hurt && self.may_get_out(id, a) => self.drop_men(id, a),
            Stage::Rest if turn && tick >= a.wait && self.at_leisure(id) => {
                let men = self.men_for(&self.entities[&id], REACH, |m| self.idle(m));
                self.call(id, a, men)
            }
            Stage::Rest => Stage::Rest,
            Stage::Fetch { to } => self.fetch(id, a, to),
            Stage::Carry { to, order, resume } => {
                let there = distance_sq(e.x, e.z, to.0, to.1) < 3000 * 3000 || e.order != (Order::Move { x: to.0, z: to.1 });
                // Shot to pieces: out here, if there is ground below.
                let last = tick >= a.since + FLIGHT as u64 || a.left(e, tick) < 45;
                if (there || last) && self.footing(e.x, e.z, 2).is_some() {
                    halt(self.entities.get_mut(&id).expect("live"), order, resume);
                    self.open_doors(id, a)
                } else if e.order == Order::Idle {
                    halt(self.entities.get_mut(&id).expect("live"), order, resume);
                    self.stay_aboard(a)
                } else {
                    Stage::Carry { to, order, resume }
                }
            }
            Stage::Out => {
                for i in 0..a.men.len() {
                    self.go_for(a.men[i], a.by);
                    if let Some(m) = self.entities.get_mut(&a.men[i]) {
                        // They won't be here long enough to dig in.
                        m.dig.out_until = tick + 45 * TPS;
                    }
                }
                if self.entities[&id].tac.hover_until > tick || self.occupants(&self.entities[&id]).iter().any(|u| self.entities[u].tac.rope_at > 0) {
                    Stage::Out
                } else {
                    self.stand_off(id, a.by);
                    Stage::Fight { heard: tick }
                }
            }
            Stage::Fight { heard } if turn => {
                let ours = |m: &Entity| m.hp > 0 && m.owner == e.owner && m.tac.told <= a.since && m.inside.is_none();
                a.men.retain(|m| self.entities.get(m).is_some_and(ours));
                let fresh = |e: &Entity| e.hit_at.max(e.fired_at.unwrap_or(0)) + 12 > tick;
                let loud = |e: &Entity| fresh(e) || self.foe_near(e.owner, (e.x, e.z), NEAR);
                if a.men.is_empty() {
                    Stage::Rest
                } else if loud(e) || a.men.iter().any(|m| loud(&self.entities[m])) {
                    Stage::Fight { heard: tick }
                } else if tick >= heard + QUIET && self.at_leisure(id) {
                    self.go_back(id, a)
                } else {
                    Stage::Fight { heard }
                }
            }
            s => s,
        };
    }

    fn near(&self, a: EntityId, b: EntityId, reach: i32) -> bool {
        let (a, b) = (&self.entities[&a], &self.entities[&b]);
        distance_sq(a.x, a.z, b.x, b.z) < i64::from(reach).pow(2)
    }

    /// An armed enemy its side can see within `reach`.
    fn foe_near(&self, owner: usize, at: (i32, i32), reach: i64) -> bool {
        let team = self.players[owner].team;
        self.entities.values().any(|t| {
            self.players[t.owner].team != team
                && t.hp > 0
                && t.spec.damage > 0
                && t.construction.is_none()
                && distance_sq(t.x, t.z, at.0, at.1) < reach * reach
                && self.sees(team, t)
        })
    }

    /// Nothing to do, nobody shooting, no enemy about.
    fn at_leisure(&self, id: EntityId) -> bool {
        let e = &self.entities[&id];
        e.order == Order::Idle
            && e.resume.is_none()
            && e.tac.orders.is_empty()
            && e.tac.ashore.is_none()
            && e.tac.hover_until <= self.tick
            && e.inside.is_none()
            && e.emp_ticks == 0
            && !e.parked
            && !e.fixing
            && !limp::away(e)
            && (e.hit_at == 0 || self.tick > e.hit_at + QUIET)
            && self.seats_used(e) < self.seats(e)
            && !self.foe_near(e.owner, (e.x, e.z), NEAR)
    }

    /// Soldiers with nothing to do: not dug in, not holding a place, not under
    /// cover, and left alone for a moment. Engineers have their own work.
    fn idle(&self, m: &Entity) -> bool {
        let (tick, t) = (self.tick, &m.tac);
        m.resume.is_none()
            && t.orders.is_empty()
            && t.queue.is_empty()
            && m.dig.trench.is_none()
            && m.sweep.is_none()
            && t.covert.agent.is_none()
            && t.covert.recruit.is_none()
            && !t.covert.disguised
            && !t.stay
            && !t.lock
            && (t.told == 0 || tick > t.told + 8 * TPS)
            && tick > m.still_since + 2 * TPS
            && (m.hit_at == 0 || tick > m.hit_at + QUIET)
            && !unit_def(m).is_some_and(|d| d["heal"]["tag"] == "veh")
    }

    /// Back to the men it set down, and all aboard.
    fn go_back(&mut self, id: EntityId, a: &mut Auto) -> Stage {
        let e = &self.entities[&id];
        let reach = if naval::is_naval(e) { REACH } else { FETCH };
        let men: Vec<EntityId> = a.men.iter().copied().filter(|m| self.near(id, *m, reach) && self.can_enter(&self.entities[m], e)).collect();
        if men.is_empty() {
            a.men.clear();
            return Stage::Rest;
        }
        let at = self.middle(&men);
        let far = isqrt(distance_sq(e.x, e.z, at.0, at.1) as u64);
        if far < REACH as u64 {
            return self.call(id, a, men);
        }
        // They stay where they are until it is there.
        let (x, z) = self.meeting(e, at);
        let time = far * TPS / e.spec.speed_milli.max(1) as u64 + TPS;
        halt(self.entities.get_mut(&id).expect("live"), Order::Move { x, z }, None);
        Stage::Fight { heard: self.tick + time - QUIET }
    }

    fn meeting(&self, e: &Entity, at: (i32, i32)) -> (i32, i32) {
        if airborne(e) { at } else { self.clear_spot(at.0, at.1, false) }
    }

    /// Call `men` aboard, as many as there is room for, and go to meet them.
    fn call(&mut self, id: EntityId, a: &mut Auto, mut men: Vec<EntityId>) -> Stage {
        let e = &self.entities[&id];
        let mut room = self.seats(e) - self.seats_used(e);
        men.retain(|m| {
            room -= garrison::seats_for(&self.entities[m], e);
            room >= 0
        });
        if men.is_empty() || self.order_enter(e.owner, &men, id).is_err() {
            a.men.clear();
            a.wait = self.tick + TPS;
            return Stage::Rest;
        }
        a.men = men;
        a.since = self.tick;
        let e = &self.entities[&id];
        let at = self.middle(&a.men);
        let to = (!naval::is_naval(e) && distance_sq(e.x, e.z, at.0, at.1) > MEET * MEET).then(|| self.meeting(e, at));
        if let Some((x, z)) = to {
            halt(self.entities.get_mut(&id).expect("live"), Order::Move { x, z }, None);
        }
        Stage::Fetch { to }
    }

    fn middle(&self, men: &[EntityId]) -> (i32, i32) {
        let n = men.len().max(1) as i64;
        let sum = men.iter().fold((0, 0), |s, m| {
            let m = &self.entities[m];
            (s.0 + i64::from(m.x), s.1 + i64::from(m.z))
        });
        ((sum.0 / n) as i32, (sum.1 / n) as i32)
    }

    fn fetch(&mut self, id: EntityId, a: &mut Auto, to: Option<(i32, i32)>) -> Stage {
        let tick = self.tick;
        let e = &self.entities[&id];
        let coming: Vec<EntityId> = a.men.iter().copied().filter(|m| self.coming(*m, id, a)).collect();
        let danger = e.hit_at + 12 > tick
            || coming.iter().any(|m| self.entities[m].hit_at + 12 > tick)
            || ((tick + u64::from(id)) % 10 == 0 && self.foe_near(e.owner, (e.x, e.z), NEAR));
        let late = tick > a.since + PATIENCE;
        if !danger && !late && !coming.is_empty() {
            // Close enough: it waits for them here.
            let at = self.middle(&coming);
            if let Some((x, z)) = to.filter(|_| distance_sq(e.x, e.z, at.0, at.1) < 4000 * 4000) {
                let e = self.entities.get_mut(&id).expect("live");
                if e.order == (Order::Move { x, z }) {
                    halt(e, Order::Idle, None);
                }
                return Stage::Fetch { to: None };
            }
            return Stage::Fetch { to };
        }
        self.call_back(id, a);
        if let Some(e) = self.entities.get_mut(&id).filter(|e| to.is_some_and(|(x, z)| e.order == Order::Move { x, z })) {
            halt(e, Order::Idle, None);
        }
        a.wait = tick + if late { 20 * TPS } else { TPS };
        if danger && !coming.is_empty() {
            a.men = coming;
            return Stage::Fight { heard: tick };
        }
        Stage::Rest
    }

    /// Called aboard and still on his way.
    fn coming(&self, m: EntityId, id: EntityId, a: &Auto) -> bool {
        self.entities.get(&m).is_some_and(|m| m.inside.is_none() && m.order == (Order::Enter { target: id }) && m.tac.told <= a.since)
    }

    /// Those still on their way stay where they are.
    fn call_back(&mut self, id: EntityId, a: &mut Auto) {
        for m in std::mem::take(&mut a.men) {
            if self.coming(m, id, a) {
                halt(self.entities.get_mut(&m).expect("coming"), Order::Idle, None);
            }
        }
    }

    /// Switched off: whatever it was doing for its men ends here.
    pub(super) fn let_go(&mut self, id: EntityId) {
        let Some(mut a) = self.entities.get_mut(&id).and_then(|e| e.tac.auto.take()) else { return };
        self.call_back(id, &mut a);
        let Some(e) = self.entities.get_mut(&id) else { return };
        match a.stage {
            Stage::Fetch { to: Some((x, z)) } if e.order == (Order::Move { x, z }) => halt(e, Order::Idle, None),
            Stage::Carry { to: (x, z), order, resume } if e.order == (Order::Move { x, z }) => halt(e, order, resume),
            _ => {}
        }
    }

    /// Somebody aboard, and somewhere to get out.
    fn may_get_out(&self, id: EntityId, a: &Auto) -> bool {
        let e = &self.entities[&id];
        if e.inside.is_some() || !self.entities.values().any(|u| u.inside == Some(id) && u.tac.rope_at == 0) {
            return false;
        }
        // Sent to let them down somewhere: that is as good as any other place,
        // if it gets there.
        if let Some((x, z, _)) = e.tac.ashore {
            return distance_sq(e.x, e.z, x, z) > self.range_left(e, a).pow(2);
        }
        if naval::is_naval(e) {
            return self.beach_near(e.x, e.z).is_some();
        }
        true
    }

    /// How far it safely gets with the men, going by what it has just lost.
    fn range_left(&self, e: &Entity, a: &Auto) -> i64 {
        let ropes = self.occupants(e).len() as i64 * ROPE as i64;
        (a.left(e, self.tick) / 2 - ropes).clamp(0, FLIGHT) * i64::from(e.spec.speed_milli) / TPS as i64
    }

    fn drop_men(&mut self, id: EntityId, a: &mut Auto) -> Stage {
        let tick = self.tick;
        self.call_back(id, a);
        let e = &self.entities[&id];
        a.men = self.occupants(e);
        a.since = tick;
        a.side = (0, 0);
        if naval::is_naval(e) {
            self.unload(e.owner, id, None).ok();
            return Stage::Out;
        }
        if !airborne(e) {
            // Swimming: nobody gets out before there is a bank.
            if self.footing(e.x, e.z, 4).is_none() {
                return self.stay_aboard(a);
            }
            a.side = self.lee_side(e, a);
            return self.open_doors(id, a);
        }
        let Some(to) = self.drop_place(e, a) else { return self.stay_aboard(a) };
        if distance_sq(e.x, e.z, to.0, to.1) < 3000 * 3000 {
            return self.open_doors(id, a);
        }
        let e = self.entities.get_mut(&id).expect("live");
        let (order, resume) = (e.order.clone(), e.resume.take());
        halt(e, Order::Move { x: to.0, z: to.1 }, None);
        Stage::Carry { to, order, resume }
    }

    /// Nothing but water about: they are better off where they are.
    fn stay_aboard(&self, a: &mut Auto) -> Stage {
        a.men.clear();
        a.wait = self.tick + TPS / 2;
        Stage::Rest
    }

    /// One after the other, while it holds still.
    fn open_doors(&mut self, id: EntityId, a: &Auto) -> Stage {
        let e = &self.entities[&id];
        let out = self.occupants(e);
        // Everybody has to be out before it is lost.
        let time = a.left(e, self.tick) / 3 / out.len().max(1) as i64;
        let gap = (time as u64).clamp(RUSH, if unit_def(e).is_some_and(|d| tactics::has(&d["ropes"])) { ROPE } else { DOOR });
        let first = e.tac.hover_until.max(self.tick + 1);
        let mut n = 0;
        for u in out {
            let u = self.entities.get_mut(&u).expect("aboard");
            if u.tac.rope_at == 0 {
                u.tac.rope_at = first + n * gap;
                n += 1;
            }
        }
        self.entities.get_mut(&id).expect("live").tac.hover_until = first + n * gap;
        Stage::Out
    }

    /// Open ground within `cells` of (x, z).
    fn footing(&self, x: i32, z: i32, cells: i32) -> Option<(i32, i32)> {
        let Some(t) = self.terrain.as_ref() else { return Some((x, z)) };
        let grid = BuildingGrid::new(Some(t), &self.entities);
        let (cx, cz) = t.world_cell(x, z);
        for r in 0..=cells {
            for oz in -r..=r {
                for ox in -r..=r {
                    if ox.abs().max(oz.abs()) == r && walkable_with_buildings(t, &grid, 500, cx + ox, cz + oz, Foot::Boots) {
                        return Some(if r == 0 { (x, z) } else { t.cell_center(cx + ox, cz + oz) });
                    }
                }
            }
        }
        None
    }

    /// Whether ground lies between the shooter and somebody standing at `at`.
    fn sheltered(&self, man: EntityId, by: EntityId, at: (i32, i32)) -> bool {
        let (Some(t), Some(m), Some(by)) = (self.terrain.as_ref(), self.entities.get(&man), self.entities.get(&by)) else { return false };
        let mut m = m.clone();
        (m.x, m.z) = at;
        !airborne(by) && !elevation::line_of_fire(t, by, &m)
    }

    /// The side of a vehicle the men get out on: with the hull between them
    /// and the shooter, unless a rise or sandbags beside it do better.
    fn lee_side(&self, e: &Entity, a: &Auto) -> (i16, i16) {
        let back = (-i32::from(e.tac.face.0), -i32::from(e.tac.face.1));
        let lee = a.by.and_then(|(_, x, z)| toward((x, z), (e.x, e.z))).unwrap_or(if back == (0, 0) { (0, 1000) } else { back });
        let bags: Vec<(i32, i32, i64)> = self
            .entities
            .values()
            .filter(|b| b.kind == EntityKind::Building && b.owner == e.owner && b.construction.is_none())
            .filter_map(|b| Some((b.x, b.z, (unit_def(b)?["bags"].as_f64()? * 1000.0) as i64)))
            .collect();
        let reach = body(e) + 2200;
        [lee].into_iter().chain(garrison::RING)
            .filter_map(|d| {
                let at = (e.x + d.0 * reach / 1000, e.z + d.1 * reach / 1000);
                self.footing(at.0, at.1, 0)?;
                let mut score = (d.0 * lee.0 + d.1 * lee.1) / 1000;
                if a.by.is_some_and(|by| a.men.first().is_some_and(|&m| self.sheltered(m, by.0, at))) || bags.iter().any(|b| distance_sq(b.0, b.1, at.0, at.1) < b.2 * b.2) {
                    score += 1200;
                }
                Some((score, d))
            })
            .max_by_key(|s| s.0)
            .map_or((lee.0 as i16, lee.1 as i16), |(_, d)| (d.0 as i16, d.1 as i16))
    }

    /// The nearest ground from which the men reach whoever fired, not beside
    /// him or anybody else. Here, if it wouldn't get there in one piece.
    fn drop_place(&self, e: &Entity, a: &Auto) -> Option<(i32, i32)> {
        let far = self.range_left(e, a);
        let here = (e.x, e.z);
        let shooter = a.by.and_then(|by| self.entities.get(&by.0)).filter(|s| s.hp > 0 && !airborne(s));
        // As far as most of those reach who can harm him.
        let mut ranges: Vec<i32> = a.men.iter().filter_map(|m| self.entities.get(m)).filter(|m| m.spec.damage > 0 && shooter.is_some_and(|s| m.spec.can_hit(s) && naval::may_hit(m, s))).map(|m| m.spec.range_milli).collect();
        ranges.sort_unstable();
        let range = ranges.get(ranges.len() / 2).map(|&r| i64::from(r).max(CLOSE + 2000));
        let mut spots = vec![here];
        for (dx, dz) in garrison::RING {
            spots.extend([8, 16, 24].map(|r| (e.x + dx * r, e.z + dz * r)));
            if let (Some(s), Some(r)) = (shooter, range) {
                spots.extend([r * 9 / 10, r * 7 / 10].map(|r| (s.x + (i64::from(dx) * r / 1000) as i32, s.z + (i64::from(dz) * r / 1000) as i32)));
            }
        }
        let h = self.half_extent_milli - 4000;
        let good = |p: (i32, i32), fight: bool| {
            let p = self.footing(p.0.clamp(-h, h), p.1.clamp(-h, h), 1)?;
            let d = distance_sq(here.0, here.1, p.0, p.1);
            let reaches = !fight || shooter.zip(range).is_none_or(|(s, r)| distance_sq(s.x, s.z, p.0, p.1) < r * r);
            (d <= far * far && reaches && !self.foe_near(e.owner, p, CLOSE)).then_some((d, p))
        };
        let best = |fight: bool| spots.iter().filter_map(|&p| good(p, fight)).min_by_key(|s| s.0).map(|s| s.1);
        let ground = || self.footing(here.0, here.1, 40);
        best(true).or_else(|| best(false)).or_else(|| self.footing(here.0, here.1, 2)).or_else(ground)
    }

    /// Send a man who has just got out after whoever fired.
    fn go_for(&mut self, id: EntityId, by: Option<(EntityId, i32, i32)>) {
        let Some((by, x, z)) = by else { return };
        let Some(e) = self.entities.get(&id).filter(|e| e.hp > 0 && e.inside.is_none() && e.order == Order::Idle && e.resume.is_none() && e.spec.damage > 0) else { return };
        let Some(t) = self.entities.get(&by).filter(|t| t.hp > 0 && e.spec.can_hit(t) && naval::may_hit(e, t)) else { return };
        let seen = self.sees(self.players[e.owner].team, t);
        let to = if seen { (t.x, t.z) } else { (x, z) };
        let reach = e.spec.range_milli + CHASE;
        if distance_sq(e.x, e.z, to.0, to.1) > i64::from(reach).pow(2) {
            return;
        }
        let here = (e.x, e.z);
        let e = self.entities.get_mut(&id).expect("live");
        if seen {
            halt(e, Order::Attack { target: by }, Some(Order::Move { x: here.0, z: here.1 }));
            e.leash = Some((here.0, here.1, reach));
        } else {
            halt(e, Order::AttackMove { x: to.0, z: to.1 }, None);
        }
    }

    /// Empty, with nothing to do and nothing to shoot back with: an aircraft
    /// gets out of the shooter's way.
    fn stand_off(&mut self, id: EntityId, by: Option<(EntityId, i32, i32)>) {
        let e = &self.entities[&id];
        let Some(s) = by.and_then(|by| self.entities.get(&by.0)).filter(|s| s.hp > 0) else { return };
        if !airborne(e) || e.order != Order::Idle || !e.tac.orders.is_empty() || (e.spec.damage > 0 && e.spec.can_hit(s)) {
            return;
        }
        let want = i64::from(s.spec.range_milli) + 8000 - isqrt(distance_sq(e.x, e.z, s.x, s.z) as u64) as i64;
        let Some((dx, dz)) = toward((s.x, s.z), (e.x, e.z)).filter(|_| want > 0) else { return };
        let (want, h) = (want.min(45_000), self.half_extent_milli - 4000);
        let to = |at: i32, d: i32| (at + (i64::from(d) * want / 1000) as i32).clamp(-h, h);
        let (x, z) = (to(e.x, dx), to(e.z, dz));
        halt(self.entities.get_mut(&id).expect("live"), Order::Move { x, z }, None);
    }
}
