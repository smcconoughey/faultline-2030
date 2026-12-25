//! Reinforcement pads: whoever holds one gets a vehicle of their nation every
//! 90 s (the first after 45), flown in on a sling and set down on the pad. It
//! costs nothing, needs no building and stays out of the supply chain
//! (`pad` in the catalog, see `update_strain`). `factions.<key>.pad` names the
//! helicopter and its load.
//!
//! The clock stops while enemies stand at the pad, and starts over when it
//! changes hands. The helicopter is flown by the tick, not by an order, so the
//! tick it sets the vehicle down is known from the start: in from the map edge
//! behind the holder's base, straight to the pad, and home the same way. Shot
//! down before that, the vehicle is gone with it. A pad lost on the way turns
//! it back.

use super::abilities::unit_def;
use super::ai::{BotMemory, Seen, Stance, DIRS};
use super::{exact_hypot, json_truthy, Command, EntityId, EntityKind, Game, GameError, GameEvent, Objective, ObjectiveKind, Order, UnitSpec, TICKS_PER_SECOND};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const TPS: u32 = TICKS_PER_SECOND;
/// To the first landing after a capture, and from one landing to the next.
pub const FIRST: u32 = 45 * TPS;
pub const EVERY: u32 = 90 * TPS;
/// The helicopter stands over the pad this long before the load is down and
/// this long after.
pub const LOWER: u64 = 5 * TPS as u64;
pub const UNHOOK: u64 = 3 * TPS as u64;
/// The vehicle drives off once the sling is loose.
const DRIVE_OFF: u64 = TPS as u64 * 3 / 2;
/// Metres it takes to slow down over the pad, or to get up to speed again.
const BRAKE: f64 = 25.0;
/// Enemy troops this far outside the capture circle still stop the clock.
const AT_PAD: i32 = 8_000;

/// The clock of one pad.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Pad {
    /// Who the clock runs for.
    pub owner: Option<usize>,
    /// Ticks to the next landing while no helicopter is on its way, out of
    /// how many.
    pub wait: u32,
    pub span: u32,
    /// Stopped: enemies at the pad.
    pub paused: bool,
    /// Where its vehicles drive to; beside the pad if not set.
    pub rally: Option<(i32, i32)>,
    /// Landings for this holder so far.
    pub sent: u32,
}

/// One flight to a pad.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Lift {
    /// Number of the site in `Game::objectives`.
    pub pad: u32,
    pub owner: usize,
    pub craft: EntityId,
    /// Catalog id of the vehicle.
    pub load: String,
    /// Ticks: it appears, the vehicle stands on the pad, it moves off.
    pub start: u64,
    pub down: u64,
    pub leave: u64,
    /// Where it comes from and goes home to.
    pub from: (i32, i32),
    /// Way it flies in, unit vector in thousandths.
    pub dir: (i32, i32),
    /// Turned back with its load at this tick: the pad was lost.
    pub turned: Option<u64>,
    /// The vehicle, once it is down.
    pub unit: Option<EntityId>,
    /// Where it was last seen in the air.
    pub at: (i32, i32),
    /// Distance from the pad and speed towards it (milli) as it turned back.
    turn: (i32, i32),
    /// Cruising speed, milli a second.
    speed: i32,
}

/// What the interface shows of a held pad.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PadStatus {
    pub owner: usize,
    /// Catalog ids of the vehicle and the helicopter.
    pub load: &'static str,
    pub craft: &'static str,
    /// Ticks until it stands on the pad, out of how many.
    pub left: u32,
    pub span: u32,
    pub paused: bool,
    /// The helicopter is on its way.
    pub inbound: bool,
}

/// Metres still to go with `secs` left until it stands over the pad.
fn inbound(v: f64, secs: f64) -> f64 {
    let slow = 2.0 * BRAKE / v;
    if secs <= 0.0 {
        0.0
    } else if secs < slow {
        v * v / (4.0 * BRAKE) * secs * secs
    } else {
        BRAKE + (secs - slow) * v
    }
}

/// Metres from the pad `secs` after it started home from `d`, when it was
/// still moving in at `u`.
fn homeward(v: f64, d: f64, u: f64, secs: f64) -> f64 {
    let a = v * v / (2.0 * BRAKE);
    let up = ((u + v) / a).min(secs);
    d - u * up + 0.5 * a * up * up + (secs - up).max(0.0) * v
}

impl Lift {
    /// Metres from the pad at `tick`, and whether it is on its way home.
    fn away(&self, tick: u64) -> (f64, bool) {
        let v = f64::from(self.speed) / 1000.0;
        let secs = |t: u64| t as f64 / f64::from(TPS);
        if let Some(t) = self.turned {
            let (d, u) = (f64::from(self.turn.0) / 1000.0, f64::from(self.turn.1) / 1000.0);
            (homeward(v, d, u, secs(tick.saturating_sub(t))), true)
        } else if tick >= self.leave {
            (homeward(v, 0.0, 0.0, secs(tick - self.leave)), true)
        } else {
            (inbound(v, secs((self.down - LOWER).saturating_sub(tick))), false)
        }
    }
    /// Still bringing its load.
    pub fn loaded(&self, tick: u64) -> bool {
        self.turned.is_none() && tick < self.down
    }
}

impl Game {
    /// Helicopter and vehicle `owner`'s pads get, by catalog id.
    pub fn pad_goods(&self, owner: usize) -> Option<(&'static str, &'static str)> {
        let p = &crate::data::GameCatalog::embedded().faction(self.players.get(owner)?.faction.key())?["pad"];
        Some((p["craft"].as_str()?, p["load"].as_str()?))
    }

    pub fn pad_status(&self, site: u32) -> Option<PadStatus> {
        let pad = self.pads.get(&site)?;
        let owner = pad.owner?;
        let (craft, load) = self.pad_goods(owner)?;
        let lift = self.lifts.iter().find(|l| l.pad == site && l.owner == owner && l.loaded(self.tick));
        let left = lift.map_or(pad.wait, |l| (l.down - self.tick) as u32);
        Some(PadStatus { owner, load, craft, left, span: pad.span.max(left), paused: pad.paused && lift.is_none(), inbound: lift.is_some() })
    }

    pub(crate) fn rally_pad(&mut self, owner: usize, site: u32, x: i32, z: i32) -> Result<(), GameError> {
        let o = self.objectives.get(site as usize).filter(|o| o.kind == ObjectiveKind::Pad).ok_or(GameError::InvalidObjective)?;
        if o.owner != Some(owner) {
            return Err(GameError::Unauthorized);
        }
        if !self.in_bounds(x, z) {
            return Err(GameError::InvalidCommand);
        }
        // A click on the pad itself: back to waiting beside it.
        let on_pad = super::distance_sq(x, z, o.x, o.z) < i64::from(o.radius).pow(2);
        // The clock may not have seen the new holder yet.
        self.pads.entry(site).or_insert_with(|| fresh(Some(owner))).rally = (!on_pad).then_some((x, z));
        Ok(())
    }

    /// Enemies its holder can see stand at the pad.
    fn pad_beset(&self, o: &Objective, team: u8) -> bool {
        let r = i64::from(o.radius + AT_PAD).pow(2);
        self.entities.values().any(|e| {
            e.kind == EntityKind::Unit
                && e.hp > 0
                && e.spec.damage > 0
                && e.inside.is_none()
                && super::distance_sq(e.x, e.z, o.x, o.z) <= r
                && !super::airborne(e)
                && self.players.get(e.owner).is_some_and(|p| p.team != team && !p.defeated)
                && !self.hidden(team, e)
        })
    }

    pub(crate) fn update_pads(&mut self) {
        let pads: Vec<Objective> = self.objectives.iter().filter(|o| o.kind == ObjectiveKind::Pad).cloned().collect();
        if pads.is_empty() {
            return;
        }
        self.fly_lifts(&pads);
        for o in &pads {
            let owner = o.owner.filter(|p| !self.players[*p].defeated && self.pad_goods(*p).is_some());
            let pad = self.pads.entry(o.id).or_default();
            if pad.owner != owner {
                *pad = fresh(owner);
            }
            let Some(owner) = owner else { continue };
            if self.lifts.iter().any(|l| l.pad == o.id && l.loaded(self.tick)) {
                continue;
            }
            if self.tick % 6 == 0 {
                let beset = self.pad_beset(o, self.players[owner].team);
                self.pads.get_mut(&o.id).expect("made above").paused = beset;
            }
            let pad = self.pads.get_mut(&o.id).expect("made above");
            if pad.paused {
                continue;
            }
            pad.wait = pad.wait.saturating_sub(1);
            let wait = u64::from(pad.wait);
            self.send_lift(o, owner, wait);
        }
    }

    /// Start the helicopter once what is left on the clock is its flight.
    fn send_lift(&mut self, o: &Objective, owner: usize, wait: u64) {
        let Some((craft, load)) = self.pad_goods(owner) else { return };
        let Some(spec) = UnitSpec::from_catalog(craft).filter(|s| s.speed_milli > 0) else { return };
        let from = self.lift_from(owner, o);
        let (dx, dz) = (f64::from(o.x - from.0), f64::from(o.z - from.1));
        let len = exact_hypot(dx, dz).max(1.0);
        let (m, v) = (len / 1000.0, f64::from(spec.speed_milli) / 1000.0);
        let secs = (m - BRAKE).max(0.0) / v + 2.0 * BRAKE / v;
        let flight = (secs * f64::from(TPS)).ceil() as u64 + LOWER;
        if wait > flight {
            return;
        }
        let speed = spec.speed_milli;
        let Ok(id) = self.insert_entity(owner, EntityKind::Unit, from.0, from.1, spec, Some(craft.into()), None) else { return };
        let down = self.tick + flight;
        self.lifts.push(Lift {
            pad: o.id,
            owner,
            craft: id,
            load: load.into(),
            start: self.tick,
            down,
            leave: down + UNHOOK,
            from,
            dir: ((dx / len * 1000.0).round() as i32, (dz / len * 1000.0).round() as i32),
            turned: None,
            unit: None,
            at: from,
            turn: (0, 0),
            speed,
        });
        self.events.push(GameEvent::LiftInbound { owner, pad: o.id });
    }

    /// The map edge behind the holder's base, seen from the pad.
    fn lift_from(&self, owner: usize, o: &Objective) -> (i32, i32) {
        let hq = self
            .entities
            .values()
            .find(|b| b.owner == owner && b.kind == EntityKind::Building && unit_def(b).is_some_and(|d| d["role"] == "hq"))
            .map(|b| (b.x, b.z));
        let (hx, hz) = hq.or_else(|| self.starts.get(owner).copied()).unwrap_or((o.x, o.z));
        let (mut dx, mut dz) = (f64::from(hx - o.x), f64::from(hz - o.z));
        if exact_hypot(dx, dz) < 20_000.0 {
            // No base to come from, or right on top of it: outwards.
            (dx, dz) = if o.x == 0 && o.z == 0 { DIRS[0] } else { (f64::from(o.x), f64::from(o.z)) };
        }
        let lim = f64::from(self.half_extent_milli - 8000);
        let reach = |p: i32, d: f64| if d.abs() < 1e-6 { f64::MAX } else { (lim * d.signum() - f64::from(p)) / d };
        let k = reach(o.x, dx).min(reach(o.z, dz)).max(0.0);
        ((f64::from(o.x) + dx * k).round() as i32, (f64::from(o.z) + dz * k).round() as i32)
    }

    fn fly_lifts(&mut self, pads: &[Objective]) {
        let tick = self.tick;
        for mut l in std::mem::take(&mut self.lifts) {
            let Some(o) = pads.iter().find(|o| o.id == l.pad) else { continue };
            let flying = self.entities.get(&l.craft).is_some_and(|e| e.owner == l.owner && e.hp > 0);
            if !flying {
                // The clock starts over; what it carried is lost.
                if tick <= l.down && l.turned.is_none() && l.unit.is_none() && !self.players[l.owner].defeated {
                    if let Some(p) = self.pads.get_mut(&l.pad).filter(|p| p.owner == Some(l.owner)) {
                        (p.wait, p.span) = (EVERY, EVERY);
                        self.events.push(GameEvent::LiftLost { owner: l.owner, pad: l.pad, unit_id: l.load.clone(), at: l.at });
                    }
                }
                if l.unit.is_none() {
                    continue;
                }
            }
            if l.loaded(tick) && o.owner != Some(l.owner) {
                let left = (l.down - LOWER).saturating_sub(tick) as f64 / f64::from(TPS);
                let v = f64::from(l.speed) / 1000.0;
                let u = v * (left / (2.0 * BRAKE / v)).min(1.0);
                l.turn = ((inbound(v, left) * 1000.0).round() as i32, (u * 1000.0).round() as i32);
                l.turned = Some(tick);
                self.events.push(GameEvent::LiftTurned { owner: l.owner, pad: l.pad });
            }
            if tick == l.down && l.turned.is_none() && flying {
                l.unit = self.set_down(&l, o);
            }
            if let Some(id) = l.unit.filter(|_| tick == l.down + DRIVE_OFF) {
                self.drive_off(id, o);
            }
            let (away, home) = l.away(tick);
            let len = exact_hypot(f64::from(l.from.0 - o.x), f64::from(l.from.1 - o.z)).max(1.0);
            let k = away * 1000.0 / len;
            if home && k >= 1.0 || !flying {
                if flying {
                    self.entities.remove(&l.craft);
                    self.events.push(GameEvent::Departed { id: l.craft });
                }
                // Shot down as it left: the vehicle still has to drive off.
                if tick >= l.down + DRIVE_OFF || l.unit.is_none() {
                    continue;
                }
            } else if let Some(e) = self.entities.get_mut(&l.craft) {
                let k = k.min(1.0);
                e.x = o.x + (f64::from(l.from.0 - o.x) * k).round() as i32;
                e.z = o.z + (f64::from(l.from.1 - o.z) * k).round() as i32;
                e.order = Order::Idle;
                e.path.clear();
                l.at = (e.x, e.z);
            }
            self.lifts.push(l);
        }
    }

    /// The load is on the ground: a unit of the holder's like any other.
    fn set_down(&mut self, l: &Lift, o: &Objective) -> Option<EntityId> {
        let mut spec = self.outfit(l.owner, &l.load, UnitSpec::from_catalog(&l.load)?);
        self.doctrine_outfit(l.owner, &l.load, &mut spec);
        let id = self.insert_entity(l.owner, EntityKind::Unit, o.x, o.z, spec, Some(l.load.clone()), None).ok()?;
        self.birth_rank(id);
        if let Some(p) = self.pads.get_mut(&l.pad) {
            (p.wait, p.span) = (EVERY, EVERY);
            p.sent += 1;
        }
        self.events.push(GameEvent::LiftLanded { owner: l.owner, pad: l.pad, id, unit_id: l.load.clone(), at: (o.x, o.z) });
        Some(id)
    }

    /// To the rally point, or to a free spot beside the pad: the next one
    /// needs the room.
    fn drive_off(&mut self, id: EntityId, o: &Objective) {
        let Some(e) = self.entities.get(&id).filter(|e| e.order == Order::Idle) else { return };
        let owner = e.owner;
        let to = self.pads.get(&o.id).filter(|p| p.owner == Some(owner)).and_then(|p| p.rally);
        let Some((x, z)) = to.or_else(|| self.beside_pad(owner, id, o)) else { return };
        if let Some(e) = self.entities.get_mut(&id) {
            e.order = Order::Move { x, z };
        }
    }

    /// The nearest free place round the pad, on the holder's side first.
    fn beside_pad(&self, owner: usize, id: EntityId, o: &Objective) -> Option<(i32, i32)> {
        let from = self.lift_from(owner, o);
        let (hx, hz) = (f64::from(from.0 - o.x), f64::from(from.1 - o.z));
        let mut ways: Vec<(f64, f64)> = DIRS.iter().step_by(2).copied().collect();
        ways.sort_by(|a, b| (b.0 * hx + b.1 * hz).total_cmp(&(a.0 * hx + a.1 * hz)));
        let free = |x: i32, z: i32| {
            self.in_bounds(x, z)
                && self.terrain.as_ref().is_none_or(|t| {
                    let (cx, cz) = t.world_cell(x, z);
                    (-1..=1).all(|a| (-1..=1).all(|b| t.walkable_cell(cx + a, cz + b, false)))
                })
                && self.entities.values().filter(|e| e.id != id && e.inside.is_none() && !super::airborne(e)).all(|e| {
                    // Where it stands, or where it is about to.
                    let (ex, ez) = match e.order {
                        Order::Move { x, z } if e.owner == owner => (x, z),
                        _ => (e.x, e.z),
                    };
                    if e.kind == EntityKind::Building {
                        !super::footprint::beside(e, x, z, 2500)
                    } else {
                        super::distance_sq(ex, ez, x, z) > 4_000i64.pow(2)
                    }
                })
        };
        [15.0, 21.0, 27.0, 33.0].iter().find_map(|r: &f64| {
            ways.iter().map(|w| (o.x + (w.0 * r * 1000.0) as i32, o.z + (w.1 * r * 1000.0) as i32)).find(|&(x, z)| free(x, z))
        })
    }

    /// Capture power `team` has at a site: soldiers told to take it, raiders
    /// counting twice.
    pub fn squad_at(&self, o: &Objective, team: u8) -> u32 {
        let r = i64::from(o.radius + 4500).pow(2);
        self.entities
            .values()
            .filter(|e| e.order == Order::Capture { objective: o.id } && self.players[e.owner].team == team && super::distance_sq(e.x, e.z, o.x, o.z) <= r)
            .map(|e| if unit_def(e).is_some_and(|d| json_truthy(&d["raid"])) { 2 } else { 1 })
            .sum()
    }

    /// Bots and pads. Two riflemen guard the pads they hold, a party of four
    /// goes for the nearest one an enemy holds, and a fight seen at either
    /// draws some of the army standing at home. Free pads are left to the
    /// search for sites in `ai.rs`.
    pub(super) fn bot_pads(&mut self, owner: usize, a: &mut BotMemory, army: &[&Seen], base: (f64, f64), hot: bool, t: f64) {
        if self.tick % 150 >= 15 || t < 60.0 {
            return;
        }
        let team = self.players[owner].team;
        let gap = |x: f64, z: f64, o: &(u32, f64, f64, Option<usize>)| exact_hypot(x - o.1, z - o.2);
        let mut pads: Vec<(u32, f64, f64, Option<usize>)> = self
            .objectives
            .iter()
            .filter(|o| o.kind == ObjectiveKind::Pad && a.on_foot.get(&o.id).is_none_or(|k| *k))
            .map(|o| (o.id, f64::from(o.x) / 1000.0, f64::from(o.z) / 1000.0, o.owner))
            .filter(|o| gap(base.0, base.1, o) < 260.0)
            .collect();
        pads.sort_by(|p, q| gap(base.0, base.1, p).total_cmp(&gap(base.0, base.1, q)).then(p.0.cmp(&q.0)));
        let (mut guarded, mut after) = (0, false);
        let mut sent: BTreeSet<EntityId> = BTreeSet::new();
        for o in &pads {
            let Some(holder) = o.3 else { continue };
            let ours = holder == owner;
            if !ours && (after || self.players[holder].team == team) || ours && guarded >= 2 {
                continue;
            }
            guarded += usize::from(ours);
            after |= !ours;
            let want = if ours { 2 } else { super::SQUAD as usize + 1 };
            let on_it = |e: &&&Seen| {
                a.stance.get(&e.id) == Some(&Stance::Capture)
                    && match e.order {
                        Order::Capture { objective } => objective == o.0,
                        Order::AttackMove { x, z } | Order::Guard { x, z, .. } => exact_hypot(f64::from(x) / 1000.0 - o.1, f64::from(z) / 1000.0 - o.2) < 4.0,
                        Order::Idle | Order::Attack { .. } => gap(e.x, e.z, o) < 26.0,
                        _ => false,
                    }
            };
            let there: Vec<&&Seen> = army.iter().filter(|e| e.flag("capt")).filter(on_it).collect();
            let (x, z) = ((o.1 * 1000.0) as i32, (o.2 * 1000.0) as i32);
            // Those who have arrived raise the flag, or stand guard.
            let ids: Vec<EntityId> = there
                .iter()
                .filter(|e| gap(e.x, e.z, o) < 16.0 && !e.targeting() && !matches!((&e.order, ours), (Order::Capture { .. }, false) | (Order::Guard { .. }, true)))
                .map(|e| e.id)
                .collect();
            if !ids.is_empty() {
                let _ = self.command(owner, if ours { Command::Guard { ids, x, z, radius: 14_000 } } else { Command::Capture { ids, objective: o.0 } });
            }
            if there.len() < want && !hot {
                let mut free: Vec<&&Seen> = army
                    .iter()
                    .filter(|e| e.flag("capt") && !a.stance.contains_key(&e.id) && !sent.contains(&e.id) && !matches!(e.order, Order::Capture { .. } | Order::Enter { .. }))
                    .collect();
                free.sort_by(|p, q| gap(p.x, p.z, o).total_cmp(&gap(q.x, q.z, o)).then(p.id.cmp(&q.id)));
                // A squad or nobody.
                if ours || there.len() + free.len() > want - 2 {
                    let ids: Vec<EntityId> = free.iter().take(want - there.len()).map(|e| e.id).collect();
                    for id in &ids {
                        a.stance.insert(*id, Stance::Capture);
                        sent.insert(*id);
                    }
                    if !ids.is_empty() {
                        let _ = self.command(owner, Command::AttackMove { ids, x, z });
                    }
                }
            }
            if hot || t < a.help_at || !self.sees_point(team, x, z) {
                continue;
            }
            let foes: f64 = self
                .entities
                .values()
                .filter(|e| e.kind == EntityKind::Unit && e.spec.damage > 0 && !super::airborne(e) && self.players[e.owner].team != team)
                .filter(|e| gap(f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0, o) < 26.0 && self.sees(team, e))
                .filter_map(|e| unit_def(e)?["cost"].as_f64())
                .sum();
            if foes <= 0.0 {
                continue;
            }
            let mut near: Vec<&&Seen> = army
                .iter()
                .filter(|e| !a.stance.contains_key(&e.id) && !e.targeting() && !e.flag("capt") && e.hp * 2 > e.max_hp)
                .collect();
            near.sort_by(|p, q| gap(p.x, p.z, o).total_cmp(&gap(q.x, q.z, o)).then(p.id.cmp(&q.id)));
            // Half of them stay home.
            let most = near.len().div_ceil(2);
            let (mut ids, mut worth) = (Vec::new(), 0.0);
            for e in near.into_iter().take(most) {
                if worth > foes * 1.4 && ids.len() >= 2 {
                    break;
                }
                worth += e.cost();
                ids.push(e.id);
            }
            if !ids.is_empty() && worth >= foes * 0.8 {
                a.help_at = t + 15.0;
                let _ = self.command(owner, Command::AttackMove { ids, x, z });
            }
        }
    }
}

fn fresh(owner: Option<usize>) -> Pad {
    Pad { owner, wait: FIRST, span: FIRST, ..Pad::default() }
}

/// Set down by a helicopter, not supplied: outside logistics and refunds.
pub(crate) fn free_of_supply(def: Option<&serde_json::Value>) -> bool {
    def.is_some_and(|d| json_truthy(&d["pad"]))
}
