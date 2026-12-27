//! What each nation makes of the night (`theater.rs`), as an order to give:
//! - United States, Call Targets: a thermal sight stops shooting and points a
//!   laser at the best target in its cone. Every gun of the team reaches it
//!   farther and hits it harder. Thermal sights see the laser, jammers cut it;
//! - United Kingdom, Silent Approach: men and patrol cars go slowly, unseen in
//!   the dark, mark what they see for the big guns, and open with a volley;
//! - China, Data Net: a standing Command Track keeps every radar echo round it
//!   in sight. Blind it or blow it up and all radars and sights go dark;
//! - Russia, Flares, which light a stretch of ground for both sides, and Full
//!   Power, with which a Krasukha blinds radar farther and gives itself away;
//! - Ashfall, Ambush: men lie still under blankets until the enemy is on them;
//! - Korea, Blackout: the lights of the base go out. Whoever does not see it
//!   from close by hits it half as hard, but the works are slower and the
//!   searchlights are off.
//!
//! All of it only where hour and weather play a part.

use super::*;
use super::theater::{jams, sneaks, thermal};

const TPS: u64 = TICKS_PER_SECOND as u64;
/// Milli-units: how near an enemy finds those on a silent approach and in ambush.
const QUIET: i64 = 12_000;
const LAIN: i64 = 6_000;
/// How near the enemy has to come for an ambush to open up, and who joins in.
const SPRING: i64 = 13_000;
const WITH: i64 = 30_000;
/// How long the first volley counts, and the wait for the next.
const VOLLEY: u64 = 3 * TPS;
const AGAIN: u64 = 15 * TPS;
/// A Command Track stands this long before its net is up; how far it goes, and
/// how long everything is dark once it is cut.
const RAISE: u64 = 3 * TPS;
pub const NET: i64 = 80_000;
const CUT: u64 = 15 * TPS;
/// A flare: how far it can be sent, its light, how long, and the next one.
const THROW: i64 = 60_000;
pub const LIGHT: i32 = 20_000;
const BURN: u64 = 25 * TPS;
const FLIGHT: u64 = 2 * TPS;
const RELOAD: u64 = 40 * TPS;
/// From how far a dark base is still seen.
const UNLIT: i64 = 22_000;
/// A searchlight's reach.
const BEAM: i64 = 38_000;

/// A unit's or headquarters' part in it.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Craft {
    pub on: bool,
    /// Since when it has been on.
    pub since: u64,
    /// When it opened up.
    pub opened: u64,
    /// Not again before this tick.
    pub ready: u64,
}

/// A burning flare.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Light {
    pub x: i32,
    pub z: i32,
    pub from: u64,
    pub until: u64,
}

/// The same for the whole match.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct State {
    pub lights: Vec<Light>,
    /// Who is called out to which team, and by whom.
    pub called: Vec<(u8, EntityId, EntityId)>,
    /// What a team's net follows, until when.
    pub tracked: Vec<(u8, EntityId, u64)>,
    /// Nets that are up: the track and its owner.
    pub nets: Vec<(EntityId, usize)>,
    /// Owners whose net was cut, until when.
    pub cut: Vec<(usize, u64)>,
    /// Owners with their lights out.
    pub unlit: Vec<usize>,
}

/// The orders there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Call,
    Quiet,
    Net,
    Flare,
    Power,
    Ambush,
    Blackout,
}

impl Kind {
    pub fn key(self) -> &'static str {
        match self {
            Kind::Call => "call",
            Kind::Quiet => "quiet",
            Kind::Net => "net",
            Kind::Flare => "flare",
            Kind::Power => "power",
            Kind::Ambush => "ambush",
            Kind::Blackout => "blackout",
        }
    }
}

/// Name and description, from `data/sensors.json`.
pub fn words(kind: Kind) -> (&'static str, &'static str) {
    let w = &theater::data()["orders"][kind.key()];
    (w["name"].as_str().unwrap_or(""), w["desc"].as_str().unwrap_or(""))
}

/// What a nation has going for it at night, in a line.
pub fn nation(key: &str) -> &'static str {
    theater::data()["nations"][key].as_str().unwrap_or("")
}

/// Which of them a unit or building of this type can be given.
pub fn kind_of(faction: Faction, id: &str) -> Option<Kind> {
    let catalog = crate::data::GameCatalog::embedded();
    let Some(d) = catalog.unit(id) else {
        return (faction == Faction::Korea && catalog.building(id)?["role"] == "hq").then_some(Kind::Blackout);
    };
    let armed = d["w"]["dmg"].as_f64().is_some_and(|v| v > 0.0) && d["w"]["ag"] != false;
    let near = armed && d["w"]["minRange"].as_f64().unwrap_or(0.0) == 0.0;
    let men = d["armor"] == "inf";
    match faction {
        Faction::Coalition => (thermal(id) > 0 && !json_truthy(&d["jet"]) && d["w"]["type"] != "kamikaze").then_some(Kind::Call),
        Faction::Uk => (near && men || matches!(id, "b_jackal" | "b_bush")).then_some(Kind::Quiet),
        Faction::Meridian => (id == "m_command").then_some(Kind::Net),
        Faction::Russia if jams(id) > 0 => Some(Kind::Power),
        Faction::Russia => matches!(id, "r_msta" | "r_ka52").then_some(Kind::Flare),
        Faction::Ashfall => (near && sneaks(id) > 0 && !matches!(d["w"]["type"].as_str(), Some("charge" | "kamikaze")) && !json_truthy(&d["fly"])).then_some(Kind::Ambush),
        _ => None,
    }
}

/// The button for a selection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Button {
    pub kind: Kind,
    pub ids: Vec<EntityId>,
    pub state: String,
    pub on: bool,
    /// Why not now; empty if it can be pressed.
    pub why: &'static str,
}

fn on(e: &Entity) -> bool {
    e.tac.craft.is_some_and(|c| c.on)
}

/// Opening up out of the dark: the first volley hits harder.
pub(super) fn opening(e: &Entity, tick: u64) -> bool {
    let holds = || e.catalog_id.as_deref().is_some_and(|id| id.starts_with("b_") || id.starts_with("a_"));
    e.tac.craft.is_some_and(|c| c.on && holds() || c.opened > 0 && tick < c.opened + VOLLEY)
}

/// Quiet feet are slow ones.
pub(super) fn pace(e: &Entity, speed: i32) -> i32 {
    if e.owner_quiet() { speed * 4 / 5 } else { speed }
}

impl Entity {
    /// On a silent approach (nobody else who has the switch on moves).
    fn owner_quiet(&self) -> bool {
        on(self) && self.catalog_id.as_deref().is_some_and(|id| id.starts_with("b_"))
    }
}

impl Game {
    fn craft_of(&self, e: &Entity) -> Option<Kind> {
        kind_of(self.players.get(e.owner)?.faction, e.catalog_id.as_deref()?)
    }

    /// The one it is doing right now.
    fn at_it(&self, e: &Entity) -> Option<Kind> {
        if !on(e) || !self.theater.live() { None } else { self.craft_of(e) }
    }

    /// How near an enemy without a thermal sight has to come to find the unit
    /// in the dark; 0 if it does not hide there.
    pub(super) fn unseen_within(&self, e: &Entity) -> i64 {
        if e.kind != EntityKind::Unit {
            return 0;
        }
        match self.at_it(e) {
            Some(Kind::Quiet) => QUIET,
            Some(Kind::Ambush) if e.still_since + 1 < self.tick => LAIN,
            _ => e.catalog_id.as_deref().map_or(0, sneaks),
        }
    }

    /// Lying still under a blanket: hard to make out for a thermal sight too.
    pub(super) fn blanketed(&self, e: &Entity) -> bool {
        self.at_it(e) == Some(Kind::Ambush) && e.still_since + 1 < self.tick
    }

    /// Whether it is out to call targets.
    pub(super) fn calls(&self, e: &Entity) -> bool {
        self.at_it(e) == Some(Kind::Call)
    }

    /// Whether it keeps from shooting unless told to.
    pub(super) fn holds_fire(&self, e: &Entity) -> bool {
        on(e) && matches!(self.at_it(e), Some(Kind::Call | Kind::Quiet | Kind::Ambush))
    }

    /// How far a unit blinds radar, milli-units.
    pub(super) fn blinds(&self, e: &Entity) -> i64 {
        let r = e.catalog_id.as_deref().map_or(0, jams);
        if r > 0 && self.at_it(e) == Some(Kind::Power) { r * 8 / 5 } else { r }
    }

    /// Whether `owner`'s radars and sights are dark because his net was cut.
    pub fn net_down(&self, owner: usize) -> bool {
        self.craft.cut.iter().any(|c| c.0 == owner && self.tick < c.1)
    }

    /// Whether a net already follows it, so that its radar keeps at it.
    pub(super) fn tracked(&self, team: u8, id: EntityId) -> bool {
        self.craft.tracked.iter().any(|t| t.0 == team && t.1 == id && self.tick < t.2)
    }

    /// A searchlight, where the base has its lights on.
    pub(super) fn searchlight(&self, e: &Entity) -> i64 {
        let lamp = e.kind == EntityKind::Building && e.catalog_id.as_deref() == Some("korea_tower");
        if lamp && self.theater.live() && self.theater.dark(self.tick) >= 50 && !self.craft.unlit.contains(&e.owner) { BEAM } else { 0 }
    }

    /// Whether the building lies in the dark for `team`: lights out, and nobody
    /// close enough or with a sight on it.
    pub fn blacked_out(&self, team: u8, e: &Entity) -> bool {
        e.kind == EntityKind::Building
            && self.craft.unlit.contains(&e.owner)
            && self.players[e.owner].team != team
            && self.theater.cover(self.tick)
            && !e.detected.iter().any(|&(t, until)| t == team && until > self.tick)
            && !self.lit(team, e)
    }

    /// The buildings that lie in the dark, and from how far they are found.
    pub(super) fn unlit(&self) -> impl Iterator<Item = (&Entity, i64)> {
        let any = !self.craft.unlit.is_empty() && self.theater.cover(self.tick);
        self.entities
            .values()
            .filter(move |e| any && e.kind == EntityKind::Building && self.craft.unlit.contains(&e.owner))
            .map(|e| (e, UNLIT))
    }

    /// The order a selection can be given, and how it stands.
    pub fn craft_button(&self, owner: usize, ids: &[EntityId]) -> Option<Button> {
        if !self.theater.live() || self.no_openings {
            return None;
        }
        let able = |id: &EntityId| self.entities.get(id).filter(|e| e.owner == owner && e.hp > 0 && e.construction.is_none()).and_then(|e| Some((e, self.craft_of(e)?)));
        let all: Vec<(&Entity, Kind)> = ids.iter().filter_map(able).collect();
        // Mixed groups: the one most of them have.
        let kind = [Kind::Power, Kind::Flare, Kind::Net, Kind::Call, Kind::Quiet, Kind::Ambush, Kind::Blackout].into_iter().max_by_key(|k| all.iter().filter(|a| a.1 == *k).count())?;
        let us: Vec<&Entity> = all.iter().filter(|a| a.1 == kind).map(|a| a.0).collect();
        if us.is_empty() {
            return None;
        }
        let ready = |e: &Entity| e.tac.craft.map_or(0, |c| c.ready.saturating_sub(self.tick));
        let mut b = Button { kind, ids: us.iter().map(|e| e.id).collect(), state: String::new(), on: us.iter().all(|e| on(e)), why: "" };
        let secs = |t: u64| format!("{} s", t.div_ceil(TPS));
        if kind == Kind::Flare {
            let wait = us.iter().map(|e| ready(e)).min().unwrap_or(0);
            b.on = false;
            b.state = if wait > 0 { secs(wait) } else { format!("{} ready", us.iter().filter(|e| ready(e) == 0).count()) };
            b.why = if wait > 0 { "Reloading." } else { "" };
            return Some(b);
        }
        let wait = us.iter().map(|e| ready(e)).min().unwrap_or(0);
        if !b.on && wait > 0 {
            b.state = secs(wait);
            b.why = "Not again yet.";
            return Some(b);
        }
        b.state = match kind {
            _ if !b.on => "Off".into(),
            Kind::Net if self.net_down(owner) => "Cut".into(),
            Kind::Net if !us.iter().any(|e| self.craft.nets.iter().any(|n| n.0 == e.id)) => "Must stand".into(),
            Kind::Net => format!("{} followed", self.craft.tracked.iter().filter(|t| t.0 == self.players[owner].team && self.tick < t.2).count()),
            Kind::Call => match self.craft.called.iter().filter(|c| us.iter().any(|e| e.id == c.2)).count() {
                0 if us.iter().any(|e| self.under_jammer(e)) => "Jammed".into(),
                0 => "Looking".into(),
                n => format!("{n} called"),
            },
            _ => "On".into(),
        };
        Some(b)
    }

    fn under_jammer(&self, e: &Entity) -> bool {
        let team = self.players[e.owner].team;
        self.jammers().iter().any(|j| j.0 != team && distance_sq(j.1, j.2, e.x, e.z) < j.3 * j.3)
    }

    /// `Command::Craft`: switched on and off, or a flare over a place.
    pub(super) fn order_craft(&mut self, owner: usize, ids: &[EntityId], at: Option<(i32, i32)>, go: bool) -> Result<(), GameError> {
        if ids.is_empty() || ids.len() > MAX_ORDER_IDS || at.is_some_and(|(x, z)| !self.in_bounds(x, z)) {
            return Err(GameError::InvalidCommand);
        }
        let b = self.craft_button(owner, ids).ok_or(GameError::InvalidCommand)?;
        if b.kind == Kind::Flare {
            let (x, z) = at.ok_or(GameError::InvalidCommand)?;
            let tick = self.tick;
            let near = b.ids.iter().filter_map(|id| self.entities.get(id)).filter(|e| e.tac.craft.is_none_or(|c| c.ready <= tick) && e.inside.is_none() && e.emp_ticks == 0);
            let (far, id) = near.map(|e| (distance_sq(e.x, e.z, x, z), e.id)).min().ok_or(GameError::PowerUnavailable)?;
            if far > THROW * THROW {
                return Err(GameError::OutOfReach);
            }
            self.entities.get_mut(&id).expect("picked").tac.craft.get_or_insert_default().ready = tick + RELOAD;
            self.craft.lights.push(Light { x, z, from: tick + FLIGHT, until: tick + FLIGHT + BURN });
            return Ok(());
        }
        let tick = self.tick;
        for id in &b.ids {
            let e = self.entities.get_mut(id).expect("picked");
            let c = e.tac.craft.get_or_insert_default();
            if c.on == go || go && c.ready > tick {
                continue;
            }
            // Told to open up: the volley.
            if !go && matches!(b.kind, Kind::Quiet | Kind::Ambush) && tick >= c.since + VOLLEY {
                (c.opened, c.ready) = (tick, tick + AGAIN);
            }
            (c.on, c.since) = (go, tick);
            // An ambush lies where it is, and nobody finishes his old fight first.
            if go && b.kind != Kind::Net && b.kind != Kind::Blackout {
                if b.kind == Kind::Ambush || matches!(e.order, Order::Attack { .. }) {
                    let next = e.resume.take().filter(|_| b.kind != Kind::Ambush).unwrap_or(Order::Idle);
                    autoload::halt(e, next, None);
                }
            }
        }
        Ok(())
    }

    /// Runs with the vision refresh, before anybody looks.
    pub(super) fn update_craft(&mut self) {
        if !self.theater.live() {
            return;
        }
        let tick = self.tick;
        let until = tick + VISION_TICKS + 1;
        let team = |e: &Entity| self.players[e.owner].team;
        let mut teams: Vec<u8> = self.players.iter().map(|p| p.team).collect();
        teams.sort_unstable();
        teams.dedup();
        let mut s = std::mem::take(&mut self.craft);
        let mut show: Vec<powers::Reveal> = Vec::new();
        let mut paint: Vec<(EntityId, u8)> = Vec::new();
        let mut set: Vec<(EntityId, Craft)> = Vec::new();
        s.lights.retain(|l| tick < l.until);
        s.tracked.retain(|t| tick < t.2 && self.entities.contains_key(&t.1));
        s.cut.retain(|c| tick < c.1);
        s.called.clear();
        s.unlit.clear();
        // Flares light the ground for everyone.
        for l in s.lights.iter().filter(|l| l.from <= tick) {
            show.extend(teams.iter().map(|&t| powers::Reveal { team: t, x: l.x, z: l.z, r: LIGHT, until }));
        }
        let jammers = self.jammers();
        let jammed = |e: &Entity| jammers.iter().any(|j| j.0 != team(e) && distance_sq(j.1, j.2, e.x, e.z) < j.3 * j.3);
        let (mut nets, mut sprung) = (Vec::new(), Vec::new());
        for e in self.entities.values().filter(|e| e.hp > 0) {
            // Searchlights show where they stand.
            if self.searchlight(e) > 0 && self.radiates(e) {
                show.extend(teams.iter().filter(|&&t| t != team(e)).map(|&t| powers::Reveal { team: t, x: e.x, z: e.z, r: 2000, until }));
            }
            let Some(c) = e.tac.craft.filter(|c| c.on) else { continue };
            let Some(kind) = self.craft_of(e) else { continue };
            match kind {
                Kind::Call => {
                    let Some(g) = self.theater.gaze.get(&e.id).filter(|_| !jammed(e)) else { continue };
                    let best = self
                        .entities
                        .values()
                        .filter(|o| o.hp > 0 && o.inside.is_none() && team(o) != team(e) && (o.kind == EntityKind::Unit || o.spec.damage > 0 || bait(o)))
                        .filter(|o| theater::within(g.look, i64::from(g.reach), i64::from(o.x - e.x), i64::from(o.z - e.z)) && self.sees(team(e), o))
                        // A warm dummy takes it in as well.
                        .max_by_key(|o| (bait(o), o.spec.damage > 0, o.spec.cost, std::cmp::Reverse(o.id)));
                    if let Some(o) = best {
                        s.called.push((team(e), o.id, e.id));
                        // Whoever has a thermal sight in reach sees where the beam comes from.
                        for &t in teams.iter().filter(|&&t| t != team(e)) {
                            let looks = |v: &Entity| team(v) == t && v.inside.is_none() && self.theater.gaze.contains_key(&v.id) && distance_sq(v.x, v.z, e.x, e.z) < 45_000 * 45_000;
                            if self.entities.values().any(looks) {
                                show.push(powers::Reveal { team: t, x: e.x, z: e.z, r: 2000, until });
                            }
                        }
                    }
                }
                Kind::Quiet => {
                    // The first shot, or being shot at, ends it.
                    if e.fired_at.is_some_and(|f| f > c.since) {
                        set.push((e.id, Craft { on: false, since: tick, opened: e.fired_at.unwrap_or(tick).max(1), ready: tick + AGAIN }));
                    } else if e.hit_at > c.since {
                        set.push((e.id, Craft { on: false, since: tick, opened: 0, ready: tick + AGAIN }));
                    } else if e.inside.is_none() {
                        let far = |o: &Entity| distance_sq(o.x, o.z, e.x, e.z) < 26_000 * 26_000;
                        paint.extend(self.entities.values().filter(|o| team(o) != team(e) && o.inside.is_none() && far(o) && self.sees(team(e), o)).map(|o| (o.id, team(e))));
                    }
                }
                Kind::Ambush => {
                    let near = |o: &Entity| o.kind == EntityKind::Unit && team(o) != team(e) && o.inside.is_none() && !airborne(o) && distance_sq(o.x, o.z, e.x, e.z) < SPRING * SPRING;
                    if !matches!(e.order, Order::Idle | Order::Attack { .. }) {
                        set.push((e.id, Craft { on: false, since: tick, opened: 0, ready: tick + 3 * TPS }));
                    } else if e.hit_at > c.since || e.fired_at.is_some_and(|f| f > c.since) || self.entities.values().any(|o| near(o) && self.sees(team(e), o)) {
                        sprung.push((e.owner, e.x, e.z));
                    }
                }
                Kind::Net => {
                    if e.emp_ticks > 0 || e.jam_until > tick || jammed(e) {
                        continue;
                    }
                    if e.inside.is_none() && e.construction.is_none() && tick >= e.still_since + RAISE {
                        nets.push((e.id, e.owner));
                    }
                }
                // At full power it stands out for miles.
                Kind::Power => show.extend(teams.iter().filter(|&&t| t != team(e)).map(|&t| powers::Reveal { team: t, x: e.x, z: e.z, r: 2500, until })),
                Kind::Blackout => {
                    if e.construction.is_none() && !s.unlit.contains(&e.owner) {
                        s.unlit.push(e.owner);
                    }
                }
                Kind::Flare => {}
            }
        }
        // One opens up, and all the others round him with him.
        for e in self.entities.values().filter(|e| on(e) && self.craft_of(e) == Some(Kind::Ambush)) {
            if sprung.iter().any(|p| p.0 == e.owner && distance_sq(p.1, p.2, e.x, e.z) < WITH * WITH) {
                set.push((e.id, Craft { on: false, since: tick, opened: tick, ready: tick + AGAIN }));
            }
        }
        // A net that went down with its track still standing was blinded; one
        // whose track is gone was shot. One that drove off was taken down.
        for &(id, owner) in &s.nets {
            let gone = self.entities.get(&id).is_none_or(|e| e.hp <= 0 || e.emp_ticks > 0 || e.jam_until > tick || jammed(e));
            if gone && !nets.iter().any(|n: &(EntityId, usize)| n.1 == owner) && !s.cut.iter().any(|c| c.0 == owner) {
                s.cut.push((owner, tick + CUT));
            }
        }
        for &(id, owner) in &nets {
            let (e, t) = (&self.entities[&id], self.players[owner].team);
            for c in self.theater.echoes.iter().filter(|c| c.team == t && tick <= c.tick + VISION_TICKS) {
                if distance_sq(c.x, c.z, e.x, e.z) < NET * NET && !s.cut.iter().any(|c| c.0 == owner) {
                    s.tracked.retain(|k| k.0 != t || k.1 != c.who);
                    s.tracked.push((t, c.who, c.tick + theater::SWEEP + 2 * VISION_TICKS));
                }
            }
        }
        s.nets = nets;
        for &(t, id, _) in &s.tracked {
            // An echo can outlast what made it.
            let Some(o) = self.entities.get(&id) else { continue };
            show.push(powers::Reveal { team: t, x: o.x, z: o.z, r: 2500, until });
            paint.push((id, t));
        }
        self.reveals.extend(show);
        self.craft = s;
        for (id, t) in paint {
            if let Some(e) = self.entities.get_mut(&id) {
                e.tac.paint(t, until + VISION_TICKS);
            }
        }
        for (id, c) in set {
            if let Some(e) = self.entities.get_mut(&id) {
                e.tac.craft = Some(c);
            }
        }
    }

    /// A bot's use of its nation's order. `front`: the group that is out and
    /// what it is after.
    pub(super) fn bot_craft(&mut self, owner: usize, front: Option<((i32, i32), (i32, i32))>) {
        if !self.theater.live() || self.no_openings {
            return;
        }
        let (tick, team) = (self.tick, self.players[owner].team);
        let cover = self.theater.cover(tick);
        let near = |a: (i32, i32), b: (i32, i32), r: i64| distance_sq(a.0, a.1, b.0, b.1) < r * r;
        let at = |e: &Entity| (e.x, e.z);
        let foes: Vec<(i32, i32)> = self
            .entities
            .values()
            .filter(|e| self.players[e.owner].team != team && e.spec.damage > 0 && e.inside.is_none() && !airborne(e) && self.sees(team, e))
            .map(at)
            .collect();
        let alert = self.players[owner].alert.filter(|a| tick < a.tick + 8 * TPS);
        let us: Vec<(&Entity, Kind)> = self.entities.values().filter(|e| e.owner == owner && e.hp > 0 && e.construction.is_none() && e.inside.is_none()).filter_map(|e| Some((e, self.craft_of(e)?))).collect();
        let (mut go, mut stop, mut flare) = (Vec::new(), Vec::new(), None);
        let mut callers: Vec<(i32, i32)> = Vec::new();
        for &(e, kind) in &us {
            let close = |r: i64| foes.iter().any(|f| near(*f, at(e), r));
            let want = match kind {
                // One in a group calls, the others shoot.
                Kind::Call => {
                    let guns = self.entities.values().filter(|o| o.owner == owner && o.id != e.id && o.spec.damage > 0 && o.kind == EntityKind::Unit && near(at(o), at(e), 45_000)).count();
                    let far = e.catalog_id.as_deref().map_or(0, thermal);
                    let want = guns >= 4 && far >= 30_000 && close(far + 8000) && !callers.iter().any(|c| near(*c, at(e), 35_000)) && !self.under_jammer(e);
                    if want {
                        callers.push(at(e));
                    }
                    want
                }
                // Up to the enemy in silence, then all at once.
                Kind::Quiet => cover && matches!(e.order, Order::Move { .. } | Order::AttackMove { .. }) && !close(i64::from(e.spec.range_milli) + 1000),
                Kind::Net => true,
                Kind::Power => e.hit_at + 6 * TPS < tick && front.is_some_and(|f| near(f.0, at(e), 45_000)),
                Kind::Ambush => cover && e.order == Order::Idle && !close(SPRING),
                Kind::Blackout => cover && alert.is_none_or(|a| !near((a.x, a.z), at(e), 45_000)),
                Kind::Flare => {
                    if cover && flare.is_none() && e.tac.craft.is_none_or(|c| c.ready <= tick) {
                        // Over whoever strikes out of the dark, or over what the army is about to hit.
                        let spot = alert.map(|a| (a.sx, a.sz)).filter(|s| !foes.iter().any(|f| near(*f, *s, 14_000)));
                        let spot = spot.or(front.filter(|f| near(f.0, f.1, 42_000)).map(|f| f.1));
                        flare = spot.filter(|s| near(*s, at(e), THROW) && !self.craft.lights.iter().any(|l| near((l.x, l.z), *s, 24_000))).map(|s| (e.id, s));
                    }
                    continue;
                }
            };
            if want && !on(e) && e.tac.craft.is_none_or(|c| c.ready <= tick) {
                go.push(e.id);
            } else if !want && on(e) {
                stop.push(e.id);
            }
        }
        for (ids, switch) in [(go, true), (stop, false)] {
            // A group of one kind at a time.
            let mut rest = ids;
            while let Some(b) = Some(&rest).filter(|r| !r.is_empty()).and_then(|r| self.craft_button(owner, r)) {
                let _ = self.command(owner, Command::Craft { ids: b.ids.clone(), at: None, on: switch });
                rest.retain(|id| !b.ids.contains(id));
            }
        }
        if let Some((id, s)) = flare {
            let _ = self.command(owner, Command::Craft { ids: vec![id], at: Some(s), on: true });
        }
    }
}

fn bait(e: &Entity) -> bool {
    e.kind == EntityKind::Building && abilities::unit_def(e).is_some_and(|d| json_truthy(&d["bait"]))
}
