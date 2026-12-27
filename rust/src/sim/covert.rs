//! Civilians and covert assets (Rust only; tuning in `data/covert.json`,
//! kept in the catalog as `covert`).
//!
//! - **Civilians** ([`Person`]) live outside [`Game::entities`]: they belong
//!   to nobody, can't be shot, wander near the map's civilian buildings and
//!   run from gunfire. Maps without civilian buildings have none.
//! - **Recruiting**: a nation's `recruiters` (select infantry) walk up to a
//!   civilian and talk for `recruit.secs`; the civilian then becomes an
//!   agent owned by that player, its role set by the nation's doctrine:
//!   a lookout or a saboteur. Each player can run `recruit.cap` agents.
//! - **Dormant agents** cannot be found by anything: not detectors, radar,
//!   scouts, infiltration ranges nor vision. Enemies see a civilian.
//! - **Activated agents** are exposed (an ordinary visible soldier) while
//!   they act and for `exposed` seconds after. A lookout's Spot sees out to
//!   `spot_r`, detects concealed enemies there and, for the nations with
//!   `paint`, marks them for precision fires. A saboteur's Sabotage walks up
//!   to an enemy building or ground vehicle, plants a charge for
//!   `plant_secs` and takes `charge` of its health, knocking it offline.
//!   A target takes no more charge damage for `sabotage_guard` seconds
//!   after one goes off; charges credit kills and alert the victim.
//! - **Disguise**: infantry on a nation's `disguise` list can pass as
//!   civilians: they hold fire, walk at `disguise.speed` and no sensor can
//!   find them. An enemy ground unit within `disguise.unmask_r` sees through
//!   it; firing or an attack order drops it.
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::*;

const TPS: u64 = TICKS_PER_SECOND as u64;

/// A civilian on the map.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub id: u32,
    pub x: i32,
    pub z: i32,
    /// The building they live by.
    pub home: (i32, i32),
    pub goal: Option<(i32, i32)>,
    /// Ticks left standing before picking a new goal.
    pub wait: u32,
    /// Clothing variant, for drawing.
    pub look: u8,
    /// Running from gunfire until this tick.
    pub run_until: u64,
    /// Being talked to by a recruiter: stands still until this tick.
    pub held_until: u64,
    pub remainder: u32,
}

/// What a converted civilian does for its side.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Lookout,
    Saboteur,
}

impl Role {
    pub fn unit_id(self) -> &'static str {
        match self {
            Role::Lookout => "agent_lookout",
            Role::Saboteur => "agent_saboteur",
        }
    }
}

/// Covert state of an entity (carried in [`Tactics`]).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Covert {
    /// A converted civilian, and its role.
    pub agent: Option<Role>,
    /// Clothing variant it had as a civilian.
    pub look: u8,
    /// Visible like any soldier until this tick (acting, or just acted).
    pub exposed_until: u64,
    /// Lookout: spotting until this tick.
    pub spot_until: u64,
    /// Agent: next Spot or Sabotage allowed from this tick.
    pub ready_at: u64,
    /// Recruiter: the civilian it is going for, and ticks talked so far.
    pub recruit: Option<u32>,
    pub progress: u32,
    /// The move point this module ordered (a different move cancels).
    pub goal: Option<(i32, i32)>,
    /// Saboteur: the building or vehicle it is going for.
    pub sabotage: Option<EntityId>,
    /// Recruiter: may recruit again from this tick.
    pub recruit_ready: u64,
    /// Passing as a civilian.
    pub disguised: bool,
    /// May put the disguise back on from this tick.
    pub disguise_ready: u64,
    /// (team, until tick) for teams whose soldiers see through the disguise.
    pub unmasked: Vec<(u8, u64)>,
    /// Target of a charge: shrugs off further charges until this tick (so a
    /// few agents can't flatten a building in one go).
    #[serde(default)]
    pub charged_until: u64,
}

impl Covert {
    /// A dormant agent or an intact disguise: shown to `team` as a civilian.
    pub fn poses_for(&self, team: u8, tick: u64) -> bool {
        (self.agent.is_some() && tick >= self.exposed_until)
            || (self.disguised && !self.unmasked.iter().any(|&(t, u)| t == team && u > tick))
    }
}

fn cfg() -> &'static Value {
    &crate::data::GameCatalog::embedded().raw()["covert"]
}

fn num(v: &Value, default: f64) -> f64 {
    v.as_f64().unwrap_or(default)
}

fn milli(v: &Value, default: f64) -> i64 {
    (num(v, default) * 1000.0).round() as i64
}

fn secs(v: &Value, default: f64) -> u64 {
    (num(v, default) * TPS as f64).round() as u64
}

/// A nation's covert doctrine, if it has one.
pub fn nation(faction: &str) -> Option<&'static Value> {
    cfg()["nations"].get(faction).filter(|n| n.is_object())
}

fn listed(list: &Value, unit: &str) -> bool {
    list.as_array().is_some_and(|l| l.iter().any(|v| v == unit))
}

/// Whether `unit` can recruit civilians for `faction`.
pub fn recruits(faction: &str, unit: &str) -> bool {
    nation(faction).is_some_and(|n| listed(&n["recruiters"], unit))
}

/// Whether `unit` can pass as a civilian for `faction`.
pub fn disguises(faction: &str, unit: &str) -> bool {
    nation(faction).is_some_and(|n| listed(&n["disguise"], unit))
}

/// The agent role a faction's recruits take.
pub fn role_of(faction: &str) -> Option<Role> {
    match nation(faction)?["role"].as_str()? {
        "lookout" => Some(Role::Lookout),
        "saboteur" => Some(Role::Saboteur),
        _ => None,
    }
}

/// Most agents one player can run at once.
pub fn agent_cap() -> usize {
    num(&cfg()["recruit"]["cap"], 4.0) as usize
}

/// Top speed (milli-units a second) of a unit in disguise.
pub(crate) fn disguise_speed() -> i32 {
    milli(&cfg()["disguise"]["speed"], 3.2) as i32
}

/// SplitMix64: a deterministic hash for civilian wandering (the game's
/// own random stream is left alone so civilians change no other outcome).
fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// A direction from a hash, scaled to `len` milli-units (integer only).
fn heading(h: u64, len: i64) -> (i64, i64) {
    let dx = (h % 2001) as i64 - 1000;
    let dz = ((h >> 20) % 2001) as i64 - 1000;
    let l = super::isqrt((dx * dx + dz * dz) as u64).max(1) as i64;
    (dx * len / l, dz * len / l)
}

fn dist_sq(a: (i32, i32), b: (i32, i32)) -> i64 {
    super::distance_sq(a.0, a.1, b.0, b.1)
}

impl Game {
    /// Civilians that live by the map's civilian buildings.
    pub(super) fn init_people(&mut self) {
        let p = &cfg()["people"];
        let per = num(&p["per_site"], 1.0) as usize;
        let extra = num(&p["extra_every"], 2.0) as usize;
        let max = num(&p["max"], 40.0) as usize;
        let homes: Vec<(i32, i32, i32)> = self
            .civ
            .iter()
            .filter_map(|s| s.vacant.as_deref().map(|e| (e.x, e.z, s.r)))
            .collect();
        for (i, &(hx, hz, r)) in homes.iter().enumerate() {
            let n = per + usize::from(extra > 0 && i % extra == 0);
            for k in 0..n {
                if self.people.len() >= max {
                    return;
                }
                let id = self.people_seq;
                let h = mix(u64::from(id) * 7919 + i as u64 * 31 + k as u64);
                let spot = (0..8).find_map(|j| {
                    let (dx, dz) = heading(mix(h + j), i64::from(r) + 2500);
                    let at = ((i64::from(hx) + dx) as i32, (i64::from(hz) + dz) as i32);
                    self.open_ground(at).then_some(at)
                });
                let Some((x, z)) = spot else { continue };
                self.people_seq += 1;
                self.people.push(Person {
                    id,
                    x,
                    z,
                    home: (hx, hz),
                    goal: None,
                    wait: (h % (4 * TPS)) as u32,
                    look: (h >> 40) as u8 % 12,
                    run_until: 0,
                    held_until: 0,
                    remainder: 0,
                });
            }
        }
    }

    /// Ground a civilian can stand on: walkable, on the map, clear of
    /// civilian buildings and anyone's buildings.
    fn open_ground(&self, (x, z): (i32, i32)) -> bool {
        let edge = self.half_extent_milli - 3000;
        if x.abs() > edge || z.abs() > edge {
            return false;
        }
        if let Some(t) = self.terrain.as_ref() {
            let (cx, cz) = t.world_cell(x, z);
            if !t.walkable_cell(cx, cz, true) {
                return false;
            }
        }
        let catalog = crate::data::GameCatalog::embedded();
        let civ_clear = self.civ.iter().all(|s| {
            let (sx, sz) = match s.vacant.as_deref() {
                Some(e) => (e.x, e.z),
                None => match self.entities.get(&s.id) {
                    Some(e) => (e.x, e.z),
                    None => return true,
                },
            };
            dist_sq((x, z), (sx, sz)) > (i64::from(s.r) + 1000).pow(2)
        });
        civ_clear
            && self.entities.values().all(|e| {
                if e.kind != EntityKind::Building || civ::is_civ(e) {
                    return true;
                }
                let half = e
                    .catalog_id
                    .as_deref()
                    .and_then(|id| catalog.building(id))
                    .map_or(2000, |d| footprint::halves(d).0.max(footprint::halves(d).1));
                let reach = i64::from(half) * 145 / 100 + 800;
                dist_sq((x, z), (e.x, e.z)) > reach * reach
            })
    }

    /// The civilian with this id.
    pub fn person(&self, id: u32) -> Option<&Person> {
        self.people.iter().find(|p| p.id == id)
    }

    /// Agents `owner` runs now.
    pub fn agents_of(&self, owner: usize) -> usize {
        self.entities
            .values()
            .filter(|e| e.owner == owner && e.tac.covert.agent.is_some())
            .count()
    }

    /// Whether `team` sees `e` as a harmless civilian: a dormant agent or
    /// a soldier in an intact disguise, standing where `team` can see.
    pub fn poses_as_civilian(&self, team: u8, e: &Entity) -> bool {
        self.players.get(e.owner).is_some_and(|p| p.team != team)
            && e.inside.is_none()
            && e.tac.covert.poses_for(team, self.tick)
            && self.sees_point(team, e.x, e.z)
    }

    /// Concealment from covert state: `Some(true)` hides `e` from `team`
    /// whatever sensors say, `Some(false)` shows an exposed agent, `None`
    /// leaves it to the usual rules.
    pub(super) fn covert_hidden(&self, team: u8, e: &Entity) -> Option<bool> {
        let c = &e.tac.covert;
        if c.agent.is_some() {
            return Some(self.tick >= c.exposed_until);
        }
        (c.disguised && c.poses_for(team, self.tick)).then_some(true)
    }

    /// Sight of a spotting lookout, milli-units.
    pub(super) fn covert_sight(&self, e: &Entity) -> Option<f64> {
        let c = &e.tac.covert;
        if c.agent != Some(Role::Lookout) || c.spot_until <= self.tick {
            return None;
        }
        let f = self.players[e.owner].faction.key();
        Some(num(&nation(f)?["spot_r"], 36.0) * 1000.0)
    }

    /// Concealed enemies found by spotting lookouts, and enemy soldiers
    /// close enough to see through a disguise. Runs with detection.
    pub(super) fn covert_detection(&mut self, found: &mut Vec<(EntityId, u8)>) {
        let tick = self.tick;
        let teams: Vec<u8> = self.players.iter().map(|p| p.team).collect();
        let unmask = milli(&cfg()["disguise"]["unmask_r"], 6.0);
        let mut seen: Vec<(EntityId, u8)> = Vec::new();
        for e in self.entities.values() {
            if e.tac.covert.disguised {
                for t in self.entities.values() {
                    if t.kind == EntityKind::Unit
                        && teams[t.owner] != teams[e.owner]
                        && t.inside.is_none()
                        && t.tac.covert.agent.is_none()
                        && !airborne(t)
                        && distance_sq(e.x, e.z, t.x, t.z) < unmask * unmask
                    {
                        seen.push((e.id, teams[t.owner]));
                    }
                }
            }
            if let Some(r) = self.covert_sight(e) {
                let r = r as i64;
                let team = teams[e.owner];
                for t in self.entities.values() {
                    if teams[t.owner] != team && distance_sq(e.x, e.z, t.x, t.z) < r * r {
                        found.push((t.id, team));
                    }
                }
            }
        }
        let until = tick + VISION_TICKS * 2;
        for e in self.entities.values_mut() {
            e.tac.covert.unmasked.retain(|&(_, u)| u > tick);
        }
        for (id, team) in seen {
            if let Some(e) = self.entities.get_mut(&id) {
                let u = &mut e.tac.covert.unmasked;
                match u.iter_mut().find(|(t, _)| *t == team) {
                    Some(slot) => slot.1 = until,
                    None => u.push((team, until)),
                }
            }
        }
    }

    /// Civilians walk, recruiters talk, saboteurs plant, disguises slip.
    /// Returns the charges that went off this tick as (target, owner of
    /// the agent, agent), so the caller credits kills and alerts the victim.
    pub(crate) fn update_covert(&mut self) -> Vec<(EntityId, usize, EntityId)> {
        self.step_people();
        self.step_recruiting();
        let charges = self.step_sabotage();
        self.step_spotting();
        self.step_disguises();
        charges
    }

    fn step_people(&mut self) {
        if self.people.is_empty() {
            return;
        }
        let tick = self.tick;
        let p = &cfg()["people"];
        let walk = milli(&p["walk"], 2.2) as u64;
        let run = milli(&p["run"], 5.0) as u64;
        let wander = milli(&p["wander"], 16.0);
        let flee = milli(&p["flee_r"], 22.0);
        // Shots fired this tick or the last two, and blasts, scatter people.
        let shots: Vec<(i32, i32)> = self
            .entities
            .values()
            .filter(|e| e.fired_at.is_some_and(|t| t + 2 >= tick))
            .map(|e| (e.x, e.z))
            .chain(self.events.iter().filter_map(|ev| match ev {
                GameEvent::Blast { at, .. } => Some(*at),
                _ => None,
            }))
            .collect();
        let mut people = std::mem::take(&mut self.people);
        for person in &mut people {
            if person.held_until > tick {
                continue;
            }
            let at = (person.x, person.z);
            if let Some(&s) = shots.iter().find(|&&s| dist_sq(at, s) < flee * flee) {
                if person.run_until <= tick + TPS {
                    // Run directly away, toward home if that is away too.
                    let (dx, dz) = (i64::from(at.0 - s.0), i64::from(at.1 - s.1));
                    let l = super::isqrt((dx * dx + dz * dz) as u64).max(1) as i64;
                    let goal = (
                        (i64::from(at.0) + dx * 18_000 / l) as i32,
                        (i64::from(at.1) + dz * 18_000 / l) as i32,
                    );
                    person.goal = self
                        .open_ground(goal)
                        .then_some(goal)
                        .or(Some(person.home_door()));
                    person.run_until = tick + 6 * TPS;
                    person.wait = 0;
                }
            }
            let Some(goal) = person.goal else {
                if person.wait > 0 {
                    person.wait -= 1;
                    continue;
                }
                let h = mix(u64::from(person.id) << 32 ^ tick);
                let reach = wander / 3 + (h >> 8) as i64 % (wander * 2 / 3).max(1);
                let (dx, dz) = heading(h, reach);
                let goal = (
                    (i64::from(person.home.0) + dx) as i32,
                    (i64::from(person.home.1) + dz) as i32,
                );
                let mid = ((at.0 / 2 + goal.0 / 2), (at.1 / 2 + goal.1 / 2));
                if self.open_ground(goal) && self.open_ground(mid) {
                    person.goal = Some(goal);
                } else {
                    person.wait = TPS as u32;
                }
                continue;
            };
            let speed = if person.run_until > tick { run } else { walk };
            let num = speed + u64::from(person.remainder);
            let step = (num / TPS) as i64;
            person.remainder = (num % TPS) as u32;
            let (dx, dz) = (i64::from(goal.0 - at.0), i64::from(goal.1 - at.1));
            let l = super::isqrt((dx * dx + dz * dz) as u64) as i64;
            let next = if l <= step {
                goal
            } else {
                (
                    (i64::from(at.0) + dx * step / l) as i32,
                    (i64::from(at.1) + dz * step / l) as i32,
                )
            };
            let walkable = self.terrain.as_ref().is_none_or(|t| {
                let (cx, cz) = t.world_cell(next.0, next.1);
                t.walkable_cell(cx, cz, true)
            });
            if !walkable {
                person.goal = None;
                person.wait = TPS as u32;
                continue;
            }
            (person.x, person.z) = next;
            if next == goal {
                person.goal = None;
                let h = mix(u64::from(person.id) ^ tick << 8);
                person.wait = (2 * TPS + h % (6 * TPS)) as u32;
            }
        }
        self.people = people;
    }

    /// Whether this module's move order still stands for `e` (a player
    /// order since then cancels the job).
    fn still_ours(e: &Entity) -> bool {
        let goal = e.tac.covert.goal;
        // Movement may shift the move point to a free spot nearby, so any
        // move counts; a player's own order clears the job (see
        // `cancel_covert_jobs`).
        let _ = goal;
        let ours = match &e.order {
            Order::Idle | Order::Move { .. } => true,
            Order::Attack { .. } => matches!(e.resume, Some(Order::Move { .. })),
            _ => false,
        };
        ours && e.inside.is_none()
    }

    /// A new order for these units ends their recruiting or sabotage run.
    pub(super) fn cancel_covert_jobs(&mut self, ids: &[EntityId]) {
        for id in ids {
            if let Some(e) = self.entities.get_mut(id) {
                let c = &mut e.tac.covert;
                c.recruit = None;
                c.sabotage = None;
                c.progress = 0;
                c.goal = None;
            }
        }
    }

    fn head_to(e: &mut Entity, at: (i32, i32)) {
        let stale = e
            .tac
            .covert
            .goal
            .is_none_or(|g| dist_sq(g, at) > 2000 * 2000)
            || matches!(e.order, Order::Idle);
        if stale {
            e.tac.covert.goal = Some(at);
            e.order = Order::Move { x: at.0, z: at.1 };
            e.path.clear();
            e.path_index = 0;
            e.path_target = None;
            e.path_retry = 0;
        }
    }

    fn halt(e: &mut Entity) {
        e.order = Order::Idle;
        e.path.clear();
        e.path_index = 0;
        e.path_target = None;
        e.tac.covert.goal = None;
    }

    fn step_recruiting(&mut self) {
        let tick = self.tick;
        let r = &cfg()["recruit"];
        let range = milli(&r["range"], 3.0);
        let need = secs(&r["secs"], 5.0) as u32;
        let cooldown = secs(&r["cooldown"], 30.0);
        let jobs: Vec<(EntityId, u32)> = self
            .entities
            .values()
            .filter_map(|e| Some((e.id, e.tac.covert.recruit?)))
            .collect();
        for (id, pid) in jobs {
            let owner = self.entities[&id].owner;
            let pos = self.people.iter().position(|p| p.id == pid);
            let ok = pos.is_some()
                && Self::still_ours(&self.entities[&id])
                && self.agents_of(owner) < agent_cap();
            let e = self.entities.get_mut(&id).expect("listed above");
            let Some(pos) = pos.filter(|_| ok) else {
                e.tac.covert.recruit = None;
                e.tac.covert.progress = 0;
                e.tac.covert.goal = None;
                continue;
            };
            let at = (self.people[pos].x, self.people[pos].z);
            if dist_sq((e.x, e.z), at) > range * range {
                e.tac.covert.progress = 0;
                Self::head_to(e, at);
                continue;
            }
            Self::halt(e);
            e.tac.covert.progress += 1;
            self.people[pos].held_until = tick + 2;
            self.people[pos].goal = None;
            if e.tac.covert.progress < need {
                continue;
            }
            e.tac.covert.recruit = None;
            e.tac.covert.progress = 0;
            e.tac.covert.recruit_ready = tick + cooldown;
            let faction = self.players[owner].faction.key();
            let Some(role) = role_of(faction) else {
                continue;
            };
            let Some(spec) = UnitSpec::from_catalog(role.unit_id()) else {
                continue;
            };
            let person = self.people.remove(pos);
            if let Ok(agent) = self.insert_entity(
                owner,
                EntityKind::Unit,
                at.0,
                at.1,
                spec,
                Some(role.unit_id().into()),
                None,
            ) {
                if let Some(a) = self.entities.get_mut(&agent) {
                    a.tac.covert.agent = Some(role);
                    a.tac.covert.look = person.look;
                }
                self.events.push(GameEvent::Converted {
                    by: id,
                    agent,
                    at,
                    role,
                });
            }
        }
    }

    fn step_sabotage(&mut self) -> Vec<(EntityId, usize, EntityId)> {
        let tick = self.tick;
        let mut charges = Vec::new();
        let jobs: Vec<(EntityId, EntityId)> = self
            .entities
            .values()
            .filter_map(|e| Some((e.id, e.tac.covert.sabotage?)))
            .collect();
        for (id, target) in jobs {
            let owner = self.entities[&id].owner;
            let faction = self.players[owner].faction.key();
            let n = nation(faction);
            let reach = self.entities.get(&target).map(|t| {
                let r = abilities::unit_def(t)
                    .and_then(|d| {
                        d[if t.kind == EntityKind::Building {
                            "size"
                        } else {
                            "r"
                        }]
                        .as_f64()
                    })
                    .unwrap_or(1.5);
                (r * 1000.0
                    * if t.kind == EntityKind::Building {
                        1.45
                    } else {
                        1.0
                    }) as i64
                    + 2500
            });
            let valid = reach.is_some()
                && n.is_some()
                && Self::still_ours(&self.entities[&id])
                && self.entities.get(&target).is_some_and(|t| {
                    self.players[t.owner].team != self.players[owner].team
                        && !airborne(t)
                        && t.inside.is_none()
                });
            let e = self.entities.get_mut(&id).expect("listed above");
            let (Some(reach), Some(n), true) = (reach, n, valid) else {
                e.tac.covert.sabotage = None;
                e.tac.covert.progress = 0;
                e.tac.covert.goal = None;
                continue;
            };
            let at = (self.entities[&target].x, self.entities[&target].z);
            let here = (self.entities[&id].x, self.entities[&id].z);
            let beside = self.entities[&target].kind == EntityKind::Building
                && footprint::beside(&self.entities[&target], here.0, here.1, 2500);
            let e = self.entities.get_mut(&id).expect("listed above");
            if !beside && dist_sq(here, at) > reach * reach {
                e.tac.covert.progress = 0;
                Self::head_to(e, at);
                continue;
            }
            // Planting: the agent is active, and exposed.
            Self::halt(e);
            e.tac.covert.progress += 1;
            let exposed = secs(&n["exposed"], 6.0);
            e.tac.covert.exposed_until = e.tac.covert.exposed_until.max(tick + exposed);
            if u64::from(e.tac.covert.progress) < secs(&n["plant_secs"], 3.0) {
                continue;
            }
            e.tac.covert.sabotage = None;
            e.tac.covert.progress = 0;
            e.tac.covert.ready_at = tick + secs(&n["cooldown"], 45.0);
            let charge = num(&n["charge"], 0.3);
            let offline = secs(&n["offline"], 20.0) as u32;
            let guard = secs(&cfg()["sabotage_guard"], 30.0);
            if let Some(t) = self.entities.get_mut(&target) {
                // A target still shaken by a recent charge only goes offline
                // again; it takes no more damage until the guard runs out.
                if t.tac.covert.charged_until <= tick {
                    let dmg = ((f64::from(t.spec.hp) * charge).round() as i32).max(1);
                    t.hp = t.hp.saturating_sub(dmg);
                    t.tac.covert.charged_until = tick + guard;
                }
                t.emp_ticks = t.emp_ticks.max(offline);
                t.hit_at = tick;
            }
            charges.push((target, owner, id));
            self.events.push(GameEvent::Blast {
                at,
                r: 3000,
                kind: DamageKind::Charge,
            });
            self.events
                .push(GameEvent::Sabotaged { by: id, target, at });
        }
        charges
    }

    fn step_spotting(&mut self) {
        let tick = self.tick;
        if tick % VISION_TICKS != 1 {
            return;
        }
        let mut marks: Vec<(EntityId, u8)> = Vec::new();
        for e in self.entities.values() {
            let Some(r) = self.covert_sight(e) else {
                continue;
            };
            let f = self.players[e.owner].faction.key();
            if !nation(f).is_some_and(|n| json_truthy(&n["paint"])) {
                continue;
            }
            let r = r as i64;
            let team = self.players[e.owner].team;
            for t in self.entities.values() {
                if self.players[t.owner].team != team
                    && t.tac.gps_until <= tick
                    && distance_sq(e.x, e.z, t.x, t.z) < r * r
                {
                    marks.push((t.id, team));
                }
            }
        }
        for (id, team) in marks {
            if let Some(t) = self.entities.get_mut(&id) {
                t.tac.paint(team, tick + VISION_TICKS * 2);
            }
        }
    }

    fn step_disguises(&mut self) {
        let tick = self.tick;
        let rearm = secs(&cfg()["disguise"]["rearm"], 3.0);
        for e in self.entities.values_mut() {
            let c = &mut e.tac.covert;
            if !c.disguised {
                continue;
            }
            let fired = e.fired_at.is_some_and(|t| t + 1 >= tick);
            if fired || matches!(e.order, Order::Attack { .. }) {
                c.disguised = false;
                c.disguise_ready = tick + rearm;
            }
        }
    }

    /// Send the nearest ready recruiter among `ids` to win over civilian
    /// `person`.
    pub(super) fn order_convert(
        &mut self,
        owner: usize,
        ids: &[EntityId],
        person: u32,
    ) -> Result<(), GameError> {
        if ids.is_empty() || ids.len() > MAX_ORDER_IDS {
            return Err(GameError::InvalidCommand);
        }
        let at = self
            .person(person)
            .map(|p| (p.x, p.z))
            .ok_or(GameError::EntityNotFound)?;
        if self.agents_of(owner) >= agent_cap() {
            return Err(GameError::InvalidCommand);
        }
        let faction = self.players[owner].faction.key();
        let mut best: Option<(i64, EntityId)> = None;
        for id in ids {
            let e = self.entities.get(id).ok_or(GameError::EntityNotFound)?;
            if e.owner != owner {
                return Err(GameError::Unauthorized);
            }
            let ok = e.kind == EntityKind::Unit
                && e.catalog_id
                    .as_deref()
                    .is_some_and(|u| recruits(faction, u))
                && e.tac.covert.recruit_ready <= self.tick
                && e.inside.is_none();
            if ok {
                let d = dist_sq((e.x, e.z), at);
                if best.is_none_or(|b| d < b.0) {
                    best = Some((d, *id));
                }
            }
        }
        let (_, id) = best.ok_or(GameError::InvalidCommand)?;
        let e = self.entities.get_mut(&id).expect("validated");
        e.tac.covert.sabotage = None;
        e.tac.covert.recruit = Some(person);
        e.tac.covert.progress = 0;
        e.tac.covert.goal = None;
        Self::head_to(e, at);
        Ok(())
    }

    /// Put on (or take off) civilian clothes.
    pub(super) fn order_disguise(
        &mut self,
        owner: usize,
        ids: &[EntityId],
        on: bool,
    ) -> Result<(), GameError> {
        if ids.is_empty() || ids.len() > MAX_ORDER_IDS {
            return Err(GameError::InvalidCommand);
        }
        let faction = self.players[owner].faction.key();
        let mut any = false;
        let tick = self.tick;
        let rearm = secs(&cfg()["disguise"]["rearm"], 3.0);
        for id in ids {
            let e = self.entities.get(id).ok_or(GameError::EntityNotFound)?;
            if e.owner != owner {
                return Err(GameError::Unauthorized);
            }
        }
        for id in ids {
            let e = self.entities.get_mut(id).expect("validated");
            if !e
                .catalog_id
                .as_deref()
                .is_some_and(|u| disguises(faction, u))
            {
                continue;
            }
            any = true;
            if !on {
                if e.tac.covert.disguised {
                    e.tac.covert.disguised = false;
                    e.tac.covert.disguise_ready = tick + rearm;
                }
                continue;
            }
            let quiet = e.fired_at.is_none_or(|t| t + rearm <= tick);
            if e.tac.covert.disguise_ready <= tick && quiet {
                e.tac.covert.disguised = true;
                e.tac.covert.unmasked.clear();
                if matches!(e.order, Order::Attack { .. }) {
                    e.order = e.resume.take().unwrap_or(Order::Idle);
                }
            }
        }
        if any {
            Ok(())
        } else {
            Err(GameError::InvalidCommand)
        }
    }

    /// Lookouts start spotting.
    pub(super) fn order_spot(&mut self, owner: usize, ids: &[EntityId]) -> Result<(), GameError> {
        if ids.is_empty() || ids.len() > MAX_ORDER_IDS {
            return Err(GameError::InvalidCommand);
        }
        let n = nation(self.players[owner].faction.key()).ok_or(GameError::InvalidCommand)?;
        let tick = self.tick;
        let mut any = false;
        for id in ids {
            let e = self.entities.get(id).ok_or(GameError::EntityNotFound)?;
            if e.owner != owner {
                return Err(GameError::Unauthorized);
            }
        }
        for id in ids {
            let e = self.entities.get_mut(id).expect("validated");
            let c = &mut e.tac.covert;
            if c.agent != Some(Role::Lookout) || c.ready_at > tick || e.inside.is_some() {
                continue;
            }
            any = true;
            c.spot_until = tick + secs(&n["spot_secs"], 20.0);
            c.exposed_until = c.spot_until + secs(&n["exposed"], 4.0);
            c.ready_at = tick + secs(&n["cooldown"], 40.0);
            self.events.push(GameEvent::Spotting {
                id: *id,
                at: (e.x, e.z),
            });
        }
        if any {
            Ok(())
        } else {
            Err(GameError::InvalidCommand)
        }
    }

    /// Saboteurs go for an enemy building or ground vehicle.
    pub(super) fn order_sabotage(
        &mut self,
        owner: usize,
        ids: &[EntityId],
        target: EntityId,
    ) -> Result<(), GameError> {
        if ids.is_empty() || ids.len() > MAX_ORDER_IDS {
            return Err(GameError::InvalidCommand);
        }
        let team = self.players[owner].team;
        let t = self
            .entities
            .get(&target)
            .ok_or(GameError::EntityNotFound)?;
        let building = t.kind == EntityKind::Building;
        let vehicle = t.kind == EntityKind::Unit
            && matches!(
                t.spec.class,
                UnitClass::LightVehicle | UnitClass::HeavyVehicle
            )
            && !airborne(t);
        let known = self.sees(team, t) || (building && self.explored(team, t.x, t.z));
        if self.players[t.owner].team == team || !(building || vehicle) || !known {
            return Err(GameError::InvalidCommand);
        }
        let tick = self.tick;
        let mut any = false;
        for id in ids {
            let e = self.entities.get(id).ok_or(GameError::EntityNotFound)?;
            if e.owner != owner {
                return Err(GameError::Unauthorized);
            }
        }
        for id in ids {
            let e = self.entities.get_mut(id).expect("validated");
            if e.tac.covert.agent != Some(Role::Saboteur)
                || e.tac.covert.ready_at > tick
                || e.inside.is_some()
            {
                continue;
            }
            any = true;
            e.tac.covert.sabotage = Some(target);
            e.tac.covert.progress = 0;
            e.tac.covert.goal = None;
        }
        if any {
            Ok(())
        } else {
            Err(GameError::InvalidCommand)
        }
    }

    /// The bot's covert chores, every five seconds: recruit the civilian
    /// nearest an idle recruiter, push agents toward the enemy, spot when
    /// enemies come near and sabotage the nearest known enemy building.
    pub(super) fn bot_covert(&mut self, owner: usize) {
        // ai_step runs every 15 ticks per seat; this is every tenth of those.
        if (self.tick / 15 + owner as u64) % 10 != 0 {
            return;
        }
        let faction = self.players[owner].faction.key();
        let Some(n) = nation(faction) else { return };
        let team = self.players[owner].team;
        let tick = self.tick;
        let foe = (0..self.players.len())
            .find(|&q| self.players[q].team != team && !self.players[q].defeated)
            .and_then(|q| self.starts.get(q).copied());
        if self.agents_of(owner) < agent_cap() && !self.people.is_empty() {
            let reach: i64 = 60_000;
            let pick = self
                .entities
                .values()
                .filter(|e| {
                    e.owner == owner
                        && matches!(e.order, Order::Idle)
                        && e.inside.is_none()
                        && e.tac.covert.recruit.is_none()
                        && e.tac.covert.recruit_ready <= tick
                        && e.catalog_id
                            .as_deref()
                            .is_some_and(|u| recruits(faction, u))
                })
                .find_map(|e| {
                    self.people
                        .iter()
                        .map(|p| (dist_sq((e.x, e.z), (p.x, p.z)), p.id))
                        .filter(|&(d, _)| d < reach * reach)
                        .min()
                        .map(|(_, p)| (e.id, p))
                });
            if let Some((id, p)) = pick {
                let _ = self.order_convert(owner, &[id], p);
            }
        }
        let spot_r = milli(&n["spot_r"], 36.0) * 4 / 5;
        let agents: Vec<(EntityId, Role, i32, i32, bool)> = self
            .entities
            .values()
            .filter(|e| {
                e.owner == owner && e.tac.covert.ready_at <= tick && e.tac.covert.sabotage.is_none()
            })
            .filter_map(|e| {
                Some((
                    e.id,
                    e.tac.covert.agent?,
                    e.x,
                    e.z,
                    matches!(e.order, Order::Idle),
                ))
            })
            .collect();
        for (id, role, x, z, idle) in agents {
            match role {
                Role::Lookout => {
                    let near = self.entities.values().any(|t| {
                        self.players[t.owner].team != team
                            && t.kind == EntityKind::Unit
                            && self.sees(team, t)
                            && distance_sq(x, z, t.x, t.z) < spot_r * spot_r
                    });
                    if near {
                        let _ = self.order_spot(owner, &[id]);
                        continue;
                    }
                }
                Role::Saboteur => {
                    let target = self
                        .entities
                        .values()
                        .filter(|t| {
                            t.kind == EntityKind::Building
                                && !civ::is_civ(t)
                                && self.players[t.owner].team != team
                                && self.explored(team, t.x, t.z)
                        })
                        .map(|t| (distance_sq(x, z, t.x, t.z), t.id))
                        .filter(|&(d, _)| d < 120_000i64 * 120_000)
                        .min();
                    if let Some((_, t)) = target {
                        let _ = self.order_sabotage(owner, &[id], t);
                        continue;
                    }
                }
            }
            // Drift toward the enemy in 20 m hops, stopping 80 m short.
            if let (true, Some(f)) = (idle, foe) {
                let d = dist_sq((x, z), f);
                if d > 80_000i64 * 80_000 {
                    let l = super::isqrt(d as u64).max(1) as i64;
                    let to = (
                        (i64::from(x) + i64::from(f.0 - x) * 20_000 / l) as i32,
                        (i64::from(z) + i64::from(f.1 - z) * 20_000 / l) as i32,
                    );
                    // Open ground near that point, or stay put this round.
                    let open = (0..9u64).find_map(|k| {
                        let (dx, dz) = if k == 0 {
                            (0, 0)
                        } else {
                            heading(mix(u64::from(id) ^ k ^ tick), 6000)
                        };
                        let at = ((i64::from(to.0) + dx) as i32, (i64::from(to.1) + dz) as i32);
                        self.open_ground(at).then_some(at)
                    });
                    if let Some(to) = open {
                        let _ = self.command(
                            owner,
                            Command::Move {
                                ids: vec![id],
                                x: to.0,
                                z: to.1,
                            },
                        );
                    }
                }
            }
        }
    }
}

impl Person {
    /// Where they head when shooting starts and there's no clear way out.
    fn home_door(&self) -> (i32, i32) {
        (self.x / 2 + self.home.0 / 2, self.z / 2 + self.home.1 / 2)
    }
}
