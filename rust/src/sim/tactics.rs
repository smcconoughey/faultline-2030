//! Spotting and per-unit tactics from sim.js:
//!
//! - painting (`pT`): painters (`paint`, the scout kit) mark every enemy they
//!   see, a sniper's hit marks its target for 10 s, recon scans and
//!   satellite passes mark buildings, and a team running a Comms Relay counts
//!   everything it sees as painted. A target its side marked itself takes
//!   15% more damage from every weapon (`MARKED_TAKEN`; relay sight alone
//!   does not count). Datalinked units (`link`) do 20% more on top against
//!   anything painted (35% with Precision Strike) and reach 20% further; a
//!   GPS-jammed unit cannot be painted;
//! - datalinked artillery aimed at a marked building flies under point
//!   defense;
//! - the Cyber Operations Hub: artillery hits stun vehicles 2 s and
//!   buildings 5 s;
//! - satellites (`sat` on the intel building): launch, then show and (for
//!   the Coalition) mark every enemy headquarters once a minute;
//! - TLS jammer ECM (`ecm`): missiles aimed at covered ground units miss 30%
//!   of the time;
//! - GPS jammers (`gps`): artillery spreads twice as wide around covered
//!   units;
//! - air search radar (`radar`): enemy aircraft in reach are detected;
//! - Humvee smoke (`smoke`): once badly hurt it screens itself and its
//!   neighbours, and direct fire into the cloud does half damage;
//! - Abrams frontal armour (`front`): cannon and missile hits from the front
//!   arc do 20% less;
//! - VBIED disguise (`disg`): not picked as a target beyond `disg` metres
//!   unless detected or painted;
//! - marked powers (`pmark`): a power can be bought up to Mark III; marked
//!   strikes breach defenses and power plants and scans reach further.

use serde::{Deserialize, Serialize};

use super::powers::{hypot, radius_of};
use super::*;

const TPS: u64 = TICKS_PER_SECOND as u64;
/// Auras refresh every this many ticks (JS runs them every 10 frames).
pub(super) const AURA_TICKS: u64 = 10;
/// Damage taken (thousandths) by a target its attacker's side has marked,
/// from any weapon; datalinked units add their own bonus on top.
pub const MARKED_TAKEN: i64 = 1150;
/// Seconds before a power can be marked, and the price of Mark II and III.
pub const MARK_AFTER_SECS: u64 = 900;
pub const MARK_COST: [i32; 2] = [2500, 4000];

/// Tactical state carried by every entity.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Tactics {
    /// Whom a railgun is charging for, and when it is ready.
    #[serde(default)]
    pub charge: (EntityId, u64),
    /// Its armour has taken the hit that would have killed it.
    #[serde(default)]
    pub spared: bool,
    /// Other robots of its pack close by.
    #[serde(default)]
    pub pack: u8,
    /// (team, until tick) for teams that painted or marked this entity.
    pub painted: Vec<(u8, u64)>,
    pub ecm_until: u64,
    pub gps_until: u64,
    pub smoke_until: u64,
    pub smoke_ready: u64,
    /// Shoot and scoot: moving 40% faster and unseen by counter-battery.
    pub scoot_until: u64,
    pub scooting: bool,
    /// Pinned by a sniper (infantry hits the dirt).
    pub pin_until: u64,
    /// Shells fired (every `excal`-th one is guided).
    pub shells: u16,
    /// Militia infantry kills that sharpened it (max 3).
    pub scav: u8,
    /// Wrecks an armed Ashfall salvager has stripped.
    pub scrap: u8,
    /// Shooting from a move order: keeps driving to the move point.
    #[serde(default)]
    pub on_move: bool,
    /// Jets: when the next flare is ready.
    #[serde(default)]
    pub flare_ready: u64,
    /// Helicopters: the flares in the air draw off this launcher's missiles
    /// until then.
    #[serde(default)]
    pub flare_until: u64,
    #[serde(default)]
    pub flare_for: EntityId,
    /// Shots of the current burst already fired.
    #[serde(default)]
    pub salvo: u16,
    /// Heading as a unit vector in thousandths; (0, 0) until it moves.
    pub face: (i16, i16),
    /// Satellite: 0 not started, 1 waiting to launch, 2 in orbit; ticks
    /// to the next step.
    pub sat: u8,
    pub sat_left: u32,
    /// Tick a short-lived unit (Switchblade) burns out; 0 for never.
    pub expires: u64,
    /// Tick the Bradley's TOW launcher is ready again.
    #[serde(default)]
    pub tow_ready: u64,
    /// Guardian laser heat: shots in a row on `ramp_id`.
    #[serde(default)]
    pub ramp_n: u8,
    #[serde(default)]
    pub ramp_id: u32,
    /// Raider grenade ready tick.
    #[serde(default)]
    pub nade_ready: u64,
    /// Engineer cover: infantry take 25% less damage.
    #[serde(default)]
    pub cover_until: u64,
    /// Command vehicle aura: 10% less damage, reloads 15% faster.
    #[serde(default)]
    pub cmd_until: u64,
    /// An F-47 leads this uncrewed jet: see `wingmen.rs`.
    #[serde(default)]
    pub lead_until: u64,
    /// The lead it flies beside, and on which side.
    #[serde(default)]
    pub seat: Option<(EntityId, i8)>,
    /// A lead easing off for its wingmen, percent of its speed (0: flat out).
    #[serde(default)]
    pub pace: u8,
    /// Rolling to this place after a shot, then back on that target: see
    /// `shift.rs`.
    #[serde(default)]
    pub shift: Option<(EntityId, i32, i32)>,
    #[serde(default)]
    pub shifts: u8,
    /// Where it fired from, and until when the reply still goes there.
    #[serde(default)]
    pub stood: (i32, i32, u64),
    /// Jammer van concealment.
    #[serde(default)]
    pub cloak_until: u64,
    /// Control link spoofed (autonomous units stop).
    #[serde(default)]
    pub spoof_until: u64,
    /// Firmware Push: jamming has no effect.
    #[serde(default)]
    pub proof_until: u64,
    /// Cyber specialist: building it holds the takeover link on.
    #[serde(default)]
    pub hk: u32,
    /// On a building: takeover progress in ticks, and the last tick held.
    #[serde(default)]
    pub hk_prog: u32,
    #[serde(default)]
    pub hk_at: u64,
    /// Aimed formation: the heading (unit vector in thousandths) the unit
    /// turns to once it arrives; (0, 0) when no facing was given.
    #[serde(default)]
    pub hold_face: (i16, i16),
    /// Builders: construction sites queued after the current one.
    #[serde(default)]
    pub queue: Vec<EntityId>,
    /// Queued orders (Shift + right click) after the current one.
    #[serde(default)]
    pub orders: Vec<super::orders::Waypoint>,
    /// Overdrive (supply crate, Ammo Dump): reloads a third faster.
    #[serde(default)]
    pub rush_until: u64,
    /// Agents, recruiters and disguises (see `covert.rs`).
    #[serde(default)]
    pub covert: super::covert::Covert,
    /// Spy balloon: tick its payload is ready to hack again.
    #[serde(default)]
    pub spy_ready: u64,
    /// Builders clearing ground: the cell centre being worked or walked to,
    /// where to walk (None while working), ticks of work on the cell, and
    /// ticks spent not closing in (with the closest distance yet, squared).
    #[serde(default)]
    pub clear_at: Option<(i32, i32)>,
    #[serde(default)]
    pub clear_go: Option<(i32, i32)>,
    #[serde(default)]
    pub clear_ticks: u32,
    #[serde(default)]
    pub clear_stall: u32,
    #[serde(default)]
    pub clear_best: i64,
    /// Aboard a helicopter, shooting from its door: 1 the left one, 2 the right one.
    #[serde(default)]
    pub door: u8,
    /// When it is this passenger's turn on the rope (0: stays aboard), and how
    /// long the helicopter hangs still for them.
    #[serde(default)]
    pub rope_at: u64,
    #[serde(default)]
    pub hover_until: u64,
    /// Told to let people out over open water: the shore it flies to first,
    /// and the one passenger meant, if not all.
    #[serde(default)]
    pub ashore: Option<(i32, i32, Option<EntityId>)>,
    /// Somebody sits on the benches outside, so its own guns are off.
    #[serde(default)]
    pub laden: bool,
    /// See `commandos.rs`: work done on this target, ticks, when the next
    /// charge is ready, and whether it is in the water.
    #[serde(default)]
    pub work_on: EntityId,
    #[serde(default)]
    pub work: u32,
    #[serde(default)]
    pub c4_ready: u64,
    #[serde(default)]
    pub swimming: bool,
    /// Standing water or deep snow under it: this many percent of its speed, 0 for all of it.
    #[serde(default)]
    pub mire: u8,
    /// See `autoload.rs`: the setting and what the carrier is doing about it;
    /// when the player last gave this unit an order, and whether it is to stay
    /// where that leaves it.
    #[serde(default)]
    pub auto: Option<Box<super::autoload::Auto>>,
    #[serde(default)]
    pub told: u64,
    #[serde(default)]
    pub stay: bool,
    /// Locked where it stands: see `lock.rs`.
    #[serde(default)]
    pub lock: bool,
    /// The patrol it is with, 0 for none: see `patrol.rs`.
    #[serde(default)]
    pub patrol: u32,
    /// No faster than this on its rounds, so that they stay together.
    #[serde(default)]
    pub march: i32,
    /// Badly hit and on its way to be repaired: see `limp.rs`.
    #[serde(default)]
    pub limp: Option<super::limp::Limp>,
    /// Its part in its general's ability: see `edges.rs`.
    #[serde(default)]
    pub edge: Option<Box<super::edges::Edge>>,
    /// Its part in what its nation makes of the night: see `craft.rs`.
    #[serde(default)]
    pub craft: Option<super::craft::Craft>,
    /// Flies for a night raid and takes no other orders.
    #[serde(default)]
    pub raid: bool,
}

impl Tactics {
    pub fn painted_by(&self, team: u8, tick: u64) -> bool {
        self.painted.iter().any(|&(t, u)| t == team && u > tick)
    }

    pub(super) fn paint(&mut self, team: u8, until: u64) {
        if let Some(slot) = self.painted.iter_mut().find(|(t, _)| *t == team) {
            slot.1 = slot.1.max(until);
        } else {
            self.painted.push((team, until));
        }
    }
}

/// JS truthiness for catalog fields that may be objects, numbers or flags.
pub(super) fn has(v: &serde_json::Value) -> bool {
    !(v.is_null()
        || v.as_bool() == Some(false)
        || v.as_f64() == Some(0.0)
        || v.as_str() == Some(""))
}

fn tagged(d: &serde_json::Value, tag: &str) -> bool {
    d["tags"]
        .as_array()
        .is_some_and(|t| t.iter().any(|v| v == tag))
}

/// Who sees what as painted this tick, worked out before the combat loop
/// so it can be read while entities are borrowed mutably.
pub(super) struct Spot {
    pub tick: u64,
    /// Teams (bit per team) for which each entity counts as painted.
    pub painted: BTreeMap<EntityId, u32>,
    /// Teams that marked each entity themselves (not just relay sight).
    pub marked: BTreeMap<EntityId, u32>,
    /// Teams a thermal sight called it out to (`craft.rs`).
    pub called: BTreeMap<EntityId, u32>,
    /// Owners with a finished Cyber Operations Hub.
    pub cyber: Vec<bool>,
    pub prec: Vec<bool>,
    pub teams: Vec<u8>,
    /// Reach of air defense against each player's low-flying helicopters.
    pub low: Vec<i64>,
}

fn bit(team: u8) -> u32 {
    1u32 << (team.min(31))
}

/// The most [`Spot::link_range`] can come to, and a little over.
pub(super) const MOST_LINK: f64 = 1.2 * 1.1 * 1.25 + 0.01;

impl Spot {
    pub fn painted(&self, id: EntityId, team: u8) -> bool {
        self.painted.get(&id).is_some_and(|m| m & bit(team) != 0)
    }

    pub fn marked(&self, id: EntityId, team: u8) -> bool {
        self.marked.get(&id).is_some_and(|m| m & bit(team) != 0)
    }

    pub fn called(&self, id: EntityId, team: u8) -> bool {
        self.called.get(&id).is_some_and(|m| m & bit(team) != 0)
    }

    /// Range multiplier (thousandths) for a datalinked shooter.
    pub fn link_range(&self, src: &Entity, t: &Entity) -> i64 {
        let team = self.teams[src.owner];
        let d = abilities::unit_def(src);
        let mut r = if d.is_some_and(|d| has(&d["link"])) && self.painted(t.id, team) || self.called(t.id, team) {
            1200
        } else {
            1000
        };
        if d.is_some_and(|d| has(&d["hull"])) && self.tick.saturating_sub(src.still_since) > 3 * TPS {
            r = r * 1100 / 1000;
        }
        if src.tac.lead_until > self.tick {
            r = r * wingmen::LED_RANGE / 1000;
        }
        r * self.low_reach(src, t) / 1000
    }

    /// What of its reach (thousandths) `src` keeps against `t` flying low.
    pub fn low_reach(&self, src: &Entity, t: &Entity) -> i64 {
        let low = self.low[t.owner];
        let hides = low < 1000
            && airborne(t)
            && src.spec.class != UnitClass::Aircraft
            && abilities::unit_def(t).is_some_and(|d| tagged(d, "heli"))
            && abilities::unit_def(src).is_some_and(|d| d["role"] == "aa" || tagged(d, "aa") || d["w"]["ag"] == false);
        if hides { low } else { 1000 }
    }

    /// Extra damage (thousandths) and stun ticks for one hit, on top of
    /// abilities, rank and doctrine.
    pub fn hit(&self, src: &Entity, t: &Entity, kind: DamageKind) -> (i64, u32) {
        let tick = self.tick;
        let sd = abilities::unit_def(src);
        let td = abilities::unit_def(t);
        let mut m = 1000i64;
        let direct = src.spec.splash_milli == 0;
        if t.kind == EntityKind::Unit {
            if direct && t.tac.smoke_until > tick {
                m = m * 500 / 1000;
            }
            if td.is_some_and(|d| has(&d["front"]))
                && matches!(kind, DamageKind::Cannon | DamageKind::Missile)
                && facing(t, src.x, src.z)
            {
                m = m * 800 / 1000;
            }
        }
        if src.tac.lead_until > tick {
            m = m * wingmen::LED_DAMAGE / 1000;
        }
        let team = self.teams[src.owner];
        // Anything your side marked itself (scouts, snipers, scans) is
        // easier for everyone to hit: they know where it is and what it is.
        if self.marked(t.id, team) {
            m = m * MARKED_TAKEN / 1000;
        }
        if sd.is_some_and(|d| has(&d["link"])) && self.painted(t.id, team) {
            m = m * if self.prec[src.owner] { 1350 } else { 1200 } / 1000;
        }
        if self.called(t.id, team) {
            m = m * 1150 / 1000;
        }
        let ground =
            t.kind == EntityKind::Building || (t.spec.class != UnitClass::Infantry && !airborne(t));
        let mut stun = 0;
        if ground
            && self.cyber.get(src.owner).copied().unwrap_or(false)
            && sd.is_some_and(|d| tagged(d, "arty"))
            && t.emp_ticks == 0
        {
            stun = if t.kind == EntityKind::Building { 5 } else { 2 } * TPS as u32;
        }
        (m, stun)
    }
}

/// Whether `t` faces the point within one radian (the JS `angDiff < 1`).
pub(super) fn facing(t: &Entity, x: i32, z: i32) -> bool {
    let (fx, fz) = (i64::from(t.tac.face.0), i64::from(t.tac.face.1));
    if fx == 0 && fz == 0 {
        return false;
    }
    let (dx, dz) = (i64::from(x - t.x), i64::from(z - t.z));
    let len = hypot(dx, dz);
    if len == 0 {
        return true;
    }
    // cos(1 rad) = 0.5403
    (fx * dx + fz * dz) * 10_000 > 5403 * 1000 * len
}

impl Game {
    /// Teams with a powered Comms Relay.
    fn relay_teams(&self) -> u32 {
        let catalog = crate::data::GameCatalog::embedded();
        let mut m = 0;
        for e in self.entities.values() {
            if e.kind != EntityKind::Building || e.construction.is_some() {
                continue;
            }
            let relay = e.catalog_id.as_deref().and_then(|id| catalog.building(id)).is_some_and(|b| b.look("role") == "relay");
            if let Some(p) = self.players.get(e.owner).filter(|p| relay && !p.defeated && !p.low_power) {
                m |= bit(p.team);
            }
        }
        m
    }

    pub(super) fn spot(&self) -> Spot {
        let tick = self.tick;
        let relay = self.relay_teams();
        let teams: Vec<u8> = self.players.iter().map(|p| p.team).collect();
        let mut painted = BTreeMap::new();
        let mut marked = BTreeMap::new();
        let mut cyber = vec![false; self.players.len()];
        let mut called: BTreeMap<EntityId, u32> = BTreeMap::new();
        for &(t, id, _) in &self.craft.called {
            *called.entry(id).or_default() |= bit(t);
        }
        let relays: Vec<u8> = (0..32).filter(|t| relay & bit(*t) != 0).collect();
        for e in self.entities.values() {
            if e.kind == EntityKind::Building && e.construction.is_none() {
                cyber[e.owner] |= abilities::unit_def(e).is_some_and(|d| abilities::fact(d, "cyber", |d| d["role"] == "cyber"));
            }
            let mut own = 0u32;
            if e.tac.gps_until > tick {
                continue;
            }
            for &(t, u) in &e.tac.painted {
                if u > tick {
                    own |= bit(t);
                }
            }
            let mut all = own;
            for &t in &relays {
                if all & bit(t) == 0 && self.sees(t, e) {
                    all |= bit(t);
                }
            }
            if own != 0 {
                marked.insert(e.id, own);
            }
            if all != 0 {
                painted.insert(e.id, all);
            }
        }
        Spot {
            tick,
            low: self.low_flight(),
            painted,
            marked,
            called,
            cyber,
            prec: self
                .players
                .iter()
                .map(|p| p.choice.as_deref() == Some("prec"))
                .collect(),
            teams,
        }
    }

    /// The teams whose Comms Relay reports long-range fire anywhere they
    /// cannot see.
    pub(super) fn relays_hearing(&self) -> Vec<u8> {
        let on = self.relay_teams();
        let mut t: Vec<u8> = self.players.iter().map(|p| p.team).filter(|&t| on & bit(t) != 0).collect();
        t.sort_unstable();
        t.dedup();
        t
    }

    /// A disguised VBIED is not picked as a target from further than its
    /// `disg` range unless the shooter's team detected or painted it.
    pub(super) fn disguised(&self, team: u8, sx: i32, sz: i32, t: &Entity) -> bool {
        let Some(r) = abilities::unit_def(t).and_then(|d| d["disg"].as_f64()) else {
            return false;
        };
        let tick = self.tick;
        if t.detected.iter().any(|&(tm, u)| tm == team && u > tick) || t.tac.painted_by(team, tick)
        {
            return false;
        }
        // Opening fire gives it away for a while.
        if t.fired_at.is_some_and(|f| tick.saturating_sub(f) < 5 * TPS) {
            return false;
        }
        distance_sq(sx, sz, t.x, t.z) > ((r * 1000.0) as i64).pow(2)
    }

    /// Mark enemy buildings around a point for `team` (JS `markArea`).
    pub(super) fn mark_area(&mut self, team: u8, x: i32, z: i32, r: i32, secs: u64) {
        let until = self.tick + secs * TPS;
        let teams: Vec<u8> = self.players.iter().map(|p| p.team).collect();
        for t in self.entities.values_mut() {
            if t.kind != EntityKind::Building || t.hp <= 0 || teams[t.owner] == team {
                continue;
            }
            let reach = i64::from(r) + i64::from(radius_of(t));
            if distance_sq(t.x, t.z, x, z) < reach * reach {
                t.tac.paint(team, until);
            }
        }
    }

    /// Auras that refresh every [`AURA_TICKS`]: painters, ECM, GPS jammers,
    /// air search radar, smoke, satellites and short-lived drones.
    pub(super) fn update_tactics(&mut self) {
        let tick = self.tick;
        if tick % AURA_TICKS != 0 {
            return;
        }
        let till = tick + AURA_TICKS + 4;
        let teams: Vec<u8> = self.players.iter().map(|p| p.team).collect();
        // (kind, team, x, z, r, source id)
        enum Aura {
            Paint,
            Ecm,
            AirEcm,
            Gps,
            Radar,
        }
        let mut auras: Vec<(Aura, u8, i32, i32, i64)> = Vec::new();
        let mut smokes: Vec<(EntityId, u8, i32, i32)> = Vec::new();
        let mut expired = Vec::new();
        for e in self.entities.values() {
            if e.inside.is_some() || e.emp_ticks > 0 || e.construction.is_some() {
                continue;
            }
            if e.tac.expires > 0 && e.tac.expires <= tick {
                expired.push(e.id);
            }
            let Some(d) = abilities::unit_def(e) else {
                continue;
            };
            let team = teams[e.owner];
            let dark = e.kind == EntityKind::Building
                && self.players[e.owner].low_power
                && d.look("power").as_f64().unwrap_or(0.0) < 0.0;
            if dark {
                continue;
            }
            if has(d.look("paint")) || Self::scout_kit(e) {
                let mut sight = d.look("sight").as_f64().unwrap_or(16.0);
                if Self::scout_kit(e) {
                    sight *= 1.35;
                }
                auras.push((Aura::Paint, team, e.x, e.z, (sight * 1000.0) as i64));
            }
            if let Some(r) = d.look("ecm").as_f64() {
                auras.push((Aura::Ecm, team, e.x, e.z, (r * 1000.0) as i64));
            }
            if let Some(r) = d.look("airecm").as_f64() {
                auras.push((Aura::AirEcm, team, e.x, e.z, (r * 1000.0) as i64));
            }
            if let Some(r) = d.look("gps").as_f64() {
                auras.push((Aura::Gps, team, e.x, e.z, (r * 1000.0) as i64));
            }
            if let Some(r) = d.look("radar").as_f64() {
                auras.push((Aura::Radar, team, e.x, e.z, (r * 1000.0) as i64));
            }
            if has(d.look("smoke"))
                && e.hp > 0
                && e.hp * 10 < e.spec.hp * 6
                && e.tac.smoke_ready <= tick
            {
                smokes.push((e.id, team, e.x, e.z));
            }
        }
        // Painting only marks what the painter's team actually sees.
        let mut paint_hits: Vec<(EntityId, u8)> = Vec::new();
        for (kind, team, x, z, r) in &auras {
            if !matches!(kind, Aura::Paint) {
                continue;
            }
            for t in self.entities.values() {
                if teams[t.owner] != *team
                    && t.inside.is_none()
                    && distance_sq(t.x, t.z, *x, *z) < r * r
                    && self.sees(*team, t)
                {
                    paint_hits.push((t.id, *team));
                }
            }
        }
        for (id, team) in paint_hits {
            if let Some(t) = self.entities.get_mut(&id) {
                t.tac.paint(team, till);
            }
        }
        let mut radar_seen: Vec<(u8, i32, i32)> = Vec::new();
        for t in self.entities.values_mut() {
            if t.inside.is_some() {
                continue;
            }
            let tt = teams[t.owner];
            for (kind, team, x, z, r) in &auras {
                let near = distance_sq(t.x, t.z, *x, *z) < r * r;
                if !near {
                    continue;
                }
                match kind {
                    Aura::Ecm if tt == *team && t.kind == EntityKind::Unit && !airborne(t) => {
                        t.tac.ecm_until = till
                    }
                    Aura::AirEcm if tt == *team && airborne(t) => t.tac.ecm_until = till,
                    Aura::Gps if tt == *team && t.kind == EntityKind::Unit && !airborne(t) => {
                        t.tac.gps_until = till
                    }
                    Aura::Radar if tt != *team && airborne(t) => {
                        if let Some(slot) = t.detected.iter_mut().find(|(tm, _)| tm == team) {
                            slot.1 = slot.1.max(till);
                        } else {
                            t.detected.push((*team, till));
                        }
                        radar_seen.push((*team, t.x, t.z));
                    }
                    _ => {}
                }
            }
            t.tac.painted.retain(|&(_, u)| u > tick);
        }
        for (team, x, z) in radar_seen {
            self.reveals.push(Reveal {
                team,
                x,
                z,
                r: 4000,
                until: till,
            });
        }
        for (id, team, x, z) in smokes {
            if let Some(e) = self.entities.get_mut(&id) {
                e.tac.smoke_ready = tick + 30 * TPS;
            }
            for t in self.entities.values_mut() {
                if teams[t.owner] == team
                    && t.kind == EntityKind::Unit
                    && !airborne(t)
                    && distance_sq(t.x, t.z, x, z) < 7000 * 7000
                {
                    t.tac.smoke_until = tick + 6 * TPS;
                }
            }
            self.events.push(GameEvent::Smoke { id, at: (x, z) });
        }
        for id in expired {
            if let Some(e) = self.entities.get_mut(&id) {
                e.hp = 0;
            }
        }
        self.update_satellites();
    }

    /// Satellite launch centres: a launch, then a pass over every enemy
    /// headquarters once a minute.
    fn update_satellites(&mut self) {
        let tick = self.tick;
        let step = AURA_TICKS as u32;
        let ids: Vec<EntityId> = self
            .entities
            .values()
            .filter(|e| {
                e.kind == EntityKind::Building
                    && e.construction.is_none()
                    && e.emp_ticks == 0
                    && !self.players[e.owner].low_power
                    && abilities::unit_def(e).is_some_and(|d| d["sat"].is_object())
            })
            .map(|e| e.id)
            .collect();
        for id in ids {
            let (owner, at, sat) = {
                let e = &self.entities[&id];
                (
                    e.owner,
                    (e.x, e.z),
                    &abilities::unit_def(e).expect("filtered")["sat"],
                )
            };
            let secs = |k: &str| (sat[k].as_f64().unwrap_or(0.0) * TPS as f64) as u32;
            let e = self.entities.get_mut(&id).expect("listed");
            if e.tac.sat == 0 {
                e.tac.sat = 1;
                e.tac.sat_left = secs("launch");
            }
            e.tac.sat_left = e.tac.sat_left.saturating_sub(step);
            if e.tac.sat_left > 0 {
                continue;
            }
            if e.tac.sat == 1 {
                e.tac.sat = 2;
                e.tac.sat_left = 15 * TPS as u32;
                self.events.push(GameEvent::SatLaunch { owner, at });
                continue;
            }
            e.tac.sat_left = secs("every").max(1);
            let team = self.players[owner].team;
            let wide = sat["wideUp"]
                .as_str()
                .is_some_and(|u| self.players[owner].upgrades.contains(u));
            let r = (sat[if wide { "wide" } else { "r" }]
                .as_f64()
                .unwrap_or(38.0)
                * 1000.0) as i32;
            let dur = sat["dur"].as_f64().unwrap_or(3.0) * if wide { 2.0 } else { 1.0 };
            let mark = sat["mark"].as_f64().unwrap_or(0.0) as u64;
            let hqs: Vec<(i32, i32)> = (0..self.players.len())
                .filter(|&i| !self.players[i].defeated && self.players[i].team != team)
                .flat_map(|i| self.headquarters(i).map(|b| (b.x, b.z)))
                .collect();
            for &(x, z) in &hqs {
                self.reveals.push(Reveal {
                    team,
                    x,
                    z,
                    r,
                    until: tick + (dur * TPS as f64) as u64,
                });
                if mark > 0 {
                    self.mark_area(team, x, z, r, mark);
                }
            }
            if !hqs.is_empty() {
                self.events.push(GameEvent::SatPass { owner, hqs });
            }
        }
    }

    /// Buy the next mark of a power (JS `pmark`).
    pub(super) fn mark_power(&mut self, owner: usize, id: &str) -> Result<(), GameError> {
        let k = self.players[owner]
            .powers
            .iter()
            .position(|s| s.id == id)
            .ok_or(GameError::PowerUnavailable)?;
        let def = crate::data::GameCatalog::embedded()
            .power(id)
            .ok_or(GameError::PowerUnavailable)?;
        let slot = self.players[owner].powers[k].clone();
        let mk = slot.mk.max(1);
        if !has(&def["mark"])
            || mk >= 3
            || self.tick < MARK_AFTER_SECS * TPS
            || self.players[owner].rank < mk
            || self.power_locked(owner, &slot)
        {
            return Err(GameError::PowerUnavailable);
        }
        let cost = MARK_COST[usize::from(mk - 1)];
        if self.players[owner].credits < cost {
            return Err(GameError::InsufficientCredits);
        }
        self.players[owner].credits -= cost;
        self.players[owner].powers[k].mk = mk + 1;
        self.events.push(GameEvent::PowerMarked {
            owner,
            power: id.to_owned(),
            mark: mk + 1,
        });
        Ok(())
    }

    /// Whether a power can be marked up now, and what it costs.
    pub fn mark_offer(&self, owner: usize, id: &str) -> Option<(u8, i32)> {
        let slot = self
            .players
            .get(owner)?
            .powers
            .iter()
            .find(|s| s.id == id)?;
        let def = crate::data::GameCatalog::embedded().power(id)?;
        let mk = slot.mk.max(1);
        (has(&def["mark"])
            && mk < 3
            && self.tick >= MARK_AFTER_SECS * TPS
            && self.players[owner].rank >= mk
            && !self.power_locked(owner, slot))
        .then(|| (mk + 1, MARK_COST[usize::from(mk - 1)]))
    }

    /// Marked strikes breach defenses and power plants: each mark past the
    /// first takes 5% of their health on every hit.
    pub(super) fn breach(&mut self, team: u8, x: i32, z: i32, r: i32, mk: u8) {
        if mk <= 1 {
            return;
        }
        let teams: Vec<u8> = self.players.iter().map(|p| p.team).collect();
        for t in self.entities.values_mut() {
            if t.kind != EntityKind::Building || teams[t.owner] == team || t.hp <= 0 {
                continue;
            }
            let Some(d) = abilities::unit_def(t) else {
                continue;
            };
            if !(has(&d["w"]) || has(&d["pd"]) || has(&d["cbr"]) || d["role"] == "power") {
                continue;
            }
            let reach = i64::from(r) + i64::from(radius_of(t)) * 6 / 10;
            if distance_sq(t.x, t.z, x, z) <= reach * reach {
                t.hp -= t.spec.hp * 5 * i32::from(mk - 1) / 100;
            }
        }
    }
}
