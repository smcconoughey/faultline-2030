//! Night Raid, Gen. Halden's third power. The lights go out at the target and
//! unseen jets take its air defense; a Chinook and two Little Birds come in low
//! from the edge of the map, and eight Delta go down on ropes. 45 seconds later
//! the Chinook is back at the same place for whoever stands there. Raiders who
//! held an enemy headquarters in the meantime bring its commander home with them.
use super::*;

const TPS: u64 = TICKS_PER_SECOND as u64;
const CHINOOK: &str = "c_mh47g";
const BIRD: &str = "c_littlebird";
/// The jets need this long, the helicopters follow a second behind.
const JETS: f64 = 2.0;
const HELIS: u64 = 3 * TPS;
/// The lights are out for so many seconds.
pub const DARK: u32 = 15;
/// On the ground until the Chinook is back.
pub const GROUND: u64 = 45 * TPS;
/// It waits this long for stragglers.
pub const WAIT: u64 = 7 * TPS;
/// Men without an order head back this long before it lands, this close.
const GATHER: u64 = 10 * TPS;
const CLOSE: i64 = 6000;
/// One man every so many ticks up the ladder, from this far round it.
const CLIMB: u64 = 6;
pub const REACH: i64 = 9000;
/// The last one aboard is up the ramp after this.
const RAMP: u64 = 45;
/// A headquarters counts as held after this, with raiders this close to its
/// walls and no more of the enemy's than of them.
pub const HOLD: u32 = 8 * TICKS_PER_SECOND;
const WALLS: i64 = 7000;
const PRIZE: i32 = 1500;
pub const CAPTIVE: u64 = 90 * TPS;
/// How far from the target the Little Birds circle.
const CIRCLE: f64 = 13_000.0;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The helicopters are not on the map yet.
    Called,
    Inbound,
    Roping,
    /// The men are on their own.
    Ground,
    Return,
    Boarding,
    Out,
    /// The Chinook is home or lost; the Little Birds fly off.
    Over,
}

/// What a raid tells the screen, one by one. Times are in ticks from now.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum Beat {
    /// The lights go out this far round the target; then they are back.
    Dark { r: i32, ticks: u32 },
    Light,
    /// A jet's bomb is on its way to `target`; it hit.
    Jet { target: EntityId, ticks: u32 },
    Struck { target: EntityId },
    /// The helicopters cross the edge here and reach the target in `ticks`.
    Helicopters { chinook: EntityId, birds: Vec<EntityId>, to: (i32, i32), ticks: u32 },
    /// The Chinook hovers and lets its men down.
    Ropes { chinook: EntityId, men: u32 },
    /// All down. The Chinook is back in `ticks`.
    Ground { men: u32, ticks: u32 },
    /// It is back over the edge, and there in `ticks`.
    Return { chinook: EntityId, ticks: u32 },
    /// It waits at the pickup point, at most this long.
    Boarding { chinook: EntityId, ticks: u32 },
    Aboard { chinook: EntityId, man: EntityId, count: u32 },
    /// It leaves with so many; it is home; it was shot down.
    Leaving { chinook: EntityId, men: u32, prisoner: Option<usize> },
    Home { men: u32 },
    Lost { prisoner: Option<usize> },
    /// Raiders are at an enemy headquarters and have its commander in `ticks`;
    /// they were driven off; they have him.
    Holding { victim: usize, ticks: u32 },
    Broken { victim: usize },
    Prisoner { victim: usize },
    /// He is off the map: `victim` has no powers until that tick.
    Captive { victim: usize, until: u64 },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Raid {
    pub owner: usize,
    /// Where the men go down and are picked up again.
    pub at: (i32, i32),
    /// Where the helicopters cross the edge of the map.
    pub edge: (i32, i32),
    pub stage: Stage,
    /// When this stage began, and the raid itself.
    pub since: u64,
    pub called: u64,
    /// When the Chinook is due back.
    pub pickup: Option<u64>,
    /// Air defense the jets go for: when, and where it was last.
    pub jets: Vec<(EntityId, u64, (i32, i32))>,
    pub chinook: Option<EntityId>,
    pub birds: Vec<EntityId>,
    /// The men it brought.
    pub team: Vec<EntityId>,
    /// Men called back to the pickup point, and whether the player has given
    /// them another order since.
    #[serde(default)]
    pub sent: Vec<(EntityId, bool)>,
    /// When the last man got aboard.
    pub climbed: u64,
    /// The Chinook's health while it is off the map.
    pub hp: i32,
    /// The enemy headquarters they hold, and for how many ticks.
    pub held: Option<(EntityId, u32)>,
    /// Where the Chinook was last.
    pub last: (i32, i32),
    /// Whose commander they have.
    pub prisoner: Option<usize>,
}

fn sq(a: (i32, i32), b: (i32, i32)) -> i64 {
    distance_sq(a.0, a.1, b.0, b.1)
}

/// Map units between two points.
pub(super) fn span(a: (i32, i32), b: (i32, i32)) -> f64 {
    (sq(a, b) as f64).sqrt() / 1000.0
}

/// How far (map units) `p` is from the way between `a` and `b`.
pub(super) fn off_way(p: (i32, i32), a: (i32, i32), b: (i32, i32)) -> f64 {
    let (dx, dz) = (f64::from(b.0 - a.0), f64::from(b.1 - a.1));
    let (px, pz) = (f64::from(p.0 - a.0), f64::from(p.1 - a.1));
    let k = ((px * dx + pz * dz) / (dx * dx + dz * dz).max(1.0)).clamp(0.0, 1.0);
    let (ex, ez) = (px - dx * k, pz - dz * k);
    (ex * ex + ez * ez).sqrt() / 1000.0
}

/// Ticks the Chinook needs between the edge and the target.
fn flight(r: &Raid) -> u64 {
    let speed = UnitSpec::from_catalog(CHINOOK).map_or(1, |s| s.speed_milli.max(1) as u64);
    isqrt(sq(r.at, r.edge) as u64) as u64 * TPS / speed
}

/// A gun or missile that shoots at aircraft first of all.
fn air_defense(d: &'static serde_json::Value) -> bool {
    abilities::fact(d, "air defense", |d| {
        d["w"].is_object() && json_truthy(&d["w"]["aa"]) && (d["w"]["ag"] == false || d["tags"].as_array().is_some_and(|t| t.iter().any(|t| t == "aa")))
    })
}

impl Game {
    /// Known air defense of `team`'s enemies: where it stands, its reach and id.
    pub(super) fn known_flak(&self, team: u8) -> Vec<((i32, i32), f64, EntityId)> {
        self.entities.values().filter(|t| self.is_flak(team, t)).map(|t| ((t.x, t.z), f64::from(t.spec.range_milli) / 1000.0, t.id)).collect()
    }

    pub(super) fn is_flak(&self, team: u8, t: &Entity) -> bool {
        self.players[t.owner].team != team
            && t.hp > 0
            && t.inside.is_none()
            && t.construction.is_none()
            && abilities::unit_def(t).is_some_and(air_defense)
            && if t.kind == EntityKind::Building { !self.fog || self.explored(team, t.x, t.z) } else { self.sees(team, t) }
    }

    /// Where along the edge to come from: a short way with little known air
    /// defense beside it.
    pub(super) fn raid_edge(&self, owner: usize, at: (i32, i32), struck: &[EntityId]) -> (i32, i32) {
        let flak = self.known_flak(self.players[owner].team);
        let reach = self.low_flight()[owner] as f64 / 1000.0;
        let lim = f64::from(self.half_extent_milli - 5000);
        let (x, z) = (f64::from(at.0), f64::from(at.1));
        let mut best = (f64::MAX, at);
        for (dx, dz) in ai::DIRS {
            let to = |v: f64, d: f64| if d.abs() < 1e-6 { f64::MAX } else { (lim * d.signum() - v) / d };
            let k = to(x, dx).min(to(z, dz)).max(0.0);
            let edge = ((x + dx * k) as i32, (z + dz * k) as i32);
            let risk = flak.iter().filter(|(p, r, id)| !struck.contains(id) && off_way(*p, at, edge) < r * reach + 2.0).count();
            let cost = k / 1000.0 + 45.0 * risk as f64;
            if cost < best.0 {
                best = (cost, edge);
            }
        }
        best.1
    }

    /// Whether the rank for it is there and the research isn't.
    pub(super) fn raid_to_come(&self, owner: usize) -> bool {
        let p = &self.players[owner];
        p.powers.iter().any(|s| s.id == "nightraid" && s.tier <= p.rank) && !p.researched_powers.get("nightraid").copied().unwrap_or(false)
    }

    pub(super) fn raiding(&self, owner: usize) -> bool {
        self.raids.iter().any(|r| r.owner == owner)
    }

    pub(super) fn start_raid(&mut self, owner: usize, at: (i32, i32), r: i32, mk: u8) -> Result<(), GameError> {
        if self.raiding(owner) {
            return Err(GameError::PowerUnavailable);
        }
        let team = self.players[owner].team;
        let mut flak: Vec<(i64, EntityId)> = self
            .entities
            .values()
            .filter(|t| self.players[t.owner].team != team && t.hp > 0 && t.inside.is_none() && t.construction.is_none())
            .filter(|t| abilities::unit_def(t).is_some_and(air_defense))
            .map(|t| (sq((t.x, t.z), at), t.id))
            .filter(|&(d, _)| d < i64::from(r + 6000).pow(2))
            .collect();
        flak.sort_unstable();
        flak.truncate(3);
        let struck: Vec<EntityId> = flak.iter().map(|f| f.1).collect();
        let edge = self.raid_edge(owner, at, &struck);
        self.lights_out(team, at.0, at.1, r, DARK, true);
        self.beat(owner, at, Beat::Dark { r, ticks: DARK * TICKS_PER_SECOND });
        let mut jets = Vec::new();
        for (i, &target) in struck.iter().enumerate() {
            let ticks = ((JETS + i as f64 * 0.3) * TPS as f64) as u32;
            let spot = self.entities.get(&target).map_or(at, |t| (t.x, t.z));
            jets.push((target, self.tick + u64::from(ticks), spot));
            self.beat(owner, spot, Beat::Jet { target, ticks });
            self.later(
                JETS + i as f64 * 0.3,
                powers::Effect::Homing { target, r: 2500, dmg: 900, kind: DamageKind::Missile, team, mk },
            );
        }
        let hp = UnitSpec::from_catalog(CHINOOK).map_or(0, |s| s.hp);
        self.raids.push(Raid {
            owner,
            at,
            edge,
            stage: Stage::Called,
            since: self.tick,
            called: self.tick,
            pickup: None,
            jets,
            chinook: None,
            birds: Vec::new(),
            team: Vec::new(),
            sent: Vec::new(),
            climbed: 0,
            hp,
            held: None,
            last: edge,
            prisoner: None,
        });
        Ok(())
    }

    pub(super) fn update_raids(&mut self) {
        let mut raids = std::mem::take(&mut self.raids);
        raids.retain_mut(|r| self.step_raid(r));
        self.raids = raids;
    }

    pub(super) fn raider(&mut self, owner: usize, unit: &str, at: (i32, i32)) -> Option<EntityId> {
        let spec = self.outfit(owner, unit, UnitSpec::from_catalog(unit)?);
        let id = self.insert_entity(owner, EntityKind::Unit, at.0, at.1, spec, Some(unit.into()), None).ok()?;
        self.birth_rank(id);
        Some(id)
    }

    /// Keep `id` on its way to `to`; true once it is there.
    fn flown(&mut self, id: EntityId, to: (i32, i32)) -> bool {
        let Some(e) = self.entities.get_mut(&id) else { return false };
        if sq((e.x, e.z), to) < 2500 * 2500 {
            return true;
        }
        let order = Order::Move { x: to.0, z: to.1 };
        if e.order != order {
            e.order = order;
            e.resume = None;
        }
        false
    }

    pub(super) fn off_map(&mut self, id: EntityId) {
        if self.entities.remove(&id).is_some() {
            self.events.push(GameEvent::Departed { id });
        }
    }

    /// One tick of a raid; false when it is done.
    fn step_raid(&mut self, r: &mut Raid) -> bool {
        let tick = self.tick;
        let here = |g: &Game, id: EntityId| g.entities.get(&id).is_some_and(|e| e.hp > 0);
        r.birds.retain(|&b| here(self, b));
        for jet in &mut r.jets {
            jet.2 = self.entities.get(&jet.0).map_or(jet.2, |t| (t.x, t.z));
        }
        while r.jets.first().is_some_and(|j| tick >= j.1) {
            let (target, _, at) = r.jets.remove(0);
            self.beat(r.owner, at, Beat::Struck { target });
        }
        if tick == r.called + u64::from(DARK) * TPS {
            self.beat(r.owner, r.at, Beat::Light);
        }
        if let Some(e) = r.chinook.and_then(|c| self.entities.get(&c)) {
            r.last = (e.x, e.z);
        }
        self.hold_headquarters(r);
        self.gather(r);
        if r.stage != Stage::Over && r.chinook.is_some_and(|c| !here(self, c)) {
            // Shot down. Whoever is on the ground stays there.
            self.next_stage(r, Stage::Over);
            self.beat(r.owner, r.last, Beat::Lost { prisoner: r.prisoner.take() });
        }
        let since = tick - r.since;
        match (r.stage, r.chinook) {
            (Stage::Called, _) if since >= HELIS => {
                r.chinook = self.raider(r.owner, CHINOOK, r.edge);
                let Some(c) = r.chinook else { return false };
                for _ in 0..8 {
                    if let Some(id) = self.raider(r.owner, "c_delta", r.edge) {
                        let e = self.entities.get_mut(&id).expect("just made");
                        e.inside = Some(c);
                        r.team.push(id);
                    }
                }
                for k in [-1, 1] {
                    // Abreast of it, one on either side.
                    let (dx, dz) = (i64::from(r.at.0 - r.edge.0), i64::from(r.at.1 - r.edge.1));
                    let len = (isqrt((dx * dx + dz * dz) as u64) as i64).max(1);
                    let h = self.half_extent_milli - 2000;
                    let x = (r.edge.0 - (dz * 7000 * k / len) as i32).clamp(-h, h);
                    let z = (r.edge.1 + (dx * 7000 * k / len) as i32).clamp(-h, h);
                    r.birds.extend(self.raider(r.owner, BIRD, (x, z)));
                }
                for id in r.birds.iter().chain(&r.chinook) {
                    self.entities.get_mut(id).expect("just made").tac.raid = true;
                }
                self.next_stage(r, Stage::Inbound);
                self.beat(r.owner, r.edge, Beat::Helicopters { chinook: c, birds: r.birds.clone(), to: r.at, ticks: flight(r) as u32 });
            }
            (Stage::Inbound, Some(c)) => {
                if self.flown(c, r.at) {
                    self.unload(r.owner, c, None).ok();
                    self.next_stage(r, Stage::Roping);
                    self.beat(r.owner, r.at, Beat::Ropes { chinook: c, men: r.team.len() as u32 });
                }
            }
            (Stage::Roping, Some(c)) => {
                let empty = self.entities.get(&c).is_some_and(|e| self.occupants(e).is_empty());
                if empty || since > 6 * TPS {
                    self.next_stage(r, Stage::Ground);
                    r.pickup = Some(tick + GROUND);
                    self.beat(r.owner, r.at, Beat::Ground { men: r.team.len() as u32, ticks: GROUND as u32 });
                }
            }
            (Stage::Ground, Some(c)) => {
                if self.flown(c, r.edge) {
                    r.hp = self.entities[&c].hp;
                    r.chinook = None;
                    self.off_map(c);
                }
            }
            (Stage::Ground, None) => {
                if since + flight(r) >= GROUND {
                    r.chinook = self.raider(r.owner, CHINOOK, r.edge);
                    if let Some(e) = r.chinook.and_then(|c| self.entities.get_mut(&c)) {
                        e.hp = r.hp.clamp(1, e.spec.hp);
                        e.tac.raid = true;
                    }
                    self.next_stage(r, Stage::Return);
                    if let Some(c) = r.chinook {
                        self.beat(r.owner, r.at, Beat::Return { chinook: c, ticks: flight(r) as u32 });
                    }
                }
            }
            (Stage::Return, Some(c)) => {
                if self.flown(c, r.at) {
                    self.next_stage(r, Stage::Boarding);
                    self.beat(r.owner, r.at, Beat::Boarding { chinook: c, ticks: 2 * WAIT as u32 });
                }
            }
            (Stage::Boarding, Some(c)) => {
                self.entities.get_mut(&c).expect("here").tac.hover_until = tick + 2;
                if since > 2 * WAIT {
                    self.next_stage(r, Stage::Out);
                } else if since % CLIMB == 0 && since + RAMP <= 2 * WAIT {
                    let man = self
                        .entities
                        .values()
                        .filter(|u| u.owner == r.owner && u.kind == EntityKind::Unit && u.spec.class == UnitClass::Infantry && u.inside.is_none())
                        // A bot's other men have work to do there.
                        .filter(|u| r.team.contains(&u.id) || !self.bots.contains_key(&r.owner))
                        .map(|u| (!r.team.contains(&u.id), sq((u.x, u.z), r.at), u.id))
                        .filter(|m| m.1 < REACH * REACH)
                        .min();
                    let c_now = &self.entities[&c];
                    let full = self.seats_used(c_now) >= self.seats(c_now);
                    if let Some((_, _, id)) = man.filter(|_| !full) {
                        self.board(vec![(id, c)]);
                        r.climbed = tick;
                        let count = self.entities.get(&c).map_or(0, |e| self.occupants(e).len() as u32);
                        self.beat(r.owner, r.at, Beat::Aboard { chinook: c, man: id, count });
                    } else if tick >= r.climbed + RAMP && (full || since > WAIT || r.team.iter().all(|&m| self.entities.get(&m).is_none_or(|e| e.inside == Some(c)))) {
                        self.next_stage(r, Stage::Out);
                    }
                }
            }
            (Stage::Out, Some(c)) => {
                if self.flown(c, r.edge) {
                    self.raid_home(r, c);
                    self.next_stage(r, Stage::Over);
                    r.chinook = None;
                }
            }
            (Stage::Called | Stage::Over, _) => {}
            // No helicopter to do it with.
            (_, None) => self.next_stage(r, Stage::Over),
        }
        if let (Stage::Out, Some(c), true) = (r.stage, r.chinook, r.since == tick) {
            let men = self.occupants(&self.entities[&c]);
            // He only comes along with one of those who took him.
            r.prisoner = r.prisoner.filter(|_| men.iter().any(|m| r.team.contains(m)));
            self.beat(r.owner, r.at, Beat::Leaving { chinook: c, men: men.len() as u32, prisoner: r.prisoner });
        }
        let leaving = matches!(r.stage, Stage::Out | Stage::Over);
        for (k, b) in r.birds.clone().into_iter().enumerate() {
            if leaving {
                if self.flown(b, r.edge) {
                    self.off_map(b);
                }
            } else {
                self.circle(b, r.at, k * 16 + (tick / 45) as usize);
            }
        }
        r.stage != Stage::Over || !r.birds.is_empty() || tick < r.called + u64::from(DARK) * TPS
    }

    fn beat(&mut self, owner: usize, at: (i32, i32), beat: Beat) {
        self.events.push(GameEvent::Raid { owner, at, beat });
    }

    fn next_stage(&mut self, r: &mut Raid, stage: Stage) {
        r.stage = stage;
        r.since = self.tick;
    }

    /// A Little Bird goes round the target and takes on what it finds there.
    fn circle(&mut self, id: EntityId, at: (i32, i32), k: usize) {
        let Some(e) = self.entities.get_mut(&id) else { return };
        if matches!(e.order, Order::Attack { .. }) && sq((e.x, e.z), at) < 24_000 * 24_000 {
            return;
        }
        let (dx, dz) = ai::DIRS[k % 32];
        let h = self.half_extent_milli;
        let order = Order::AttackMove {
            x: (at.0 + (dx * CIRCLE) as i32).clamp(-h, h),
            z: (at.1 + (dz * CIRCLE) as i32).clamp(-h, h),
        };
        if e.order != order {
            e.order = order;
            e.resume = None;
        }
    }

    /// Shortly before the Chinook is back, everyone without an order goes to
    /// the pickup point and stays there. Those holding a headquarters finish.
    fn gather(&mut self, r: &mut Raid) {
        if !matches!(r.stage, Stage::Ground | Stage::Return | Stage::Boarding) || self.tick % 8 != 0 || r.pickup.is_none_or(|p| self.tick + GATHER < p) {
            return;
        }
        let (at, held) = (r.at, r.held.and_then(|h| self.entities.get(&h.0)));
        let mut back = Vec::new();
        for e in r.team.iter().filter_map(|id| self.entities.get(id)).filter(|e| e.inside.is_none()) {
            // Where he is walking, firing on the way or not.
            let to = match (&e.order, &e.resume) {
                (Order::Move { x, z }, _) | (Order::Attack { .. }, Some(Order::Move { x, z })) => sq((*x, *z), at),
                _ => i64::MAX,
            };
            let coming = to < CLOSE * CLOSE;
            // A few steps aside are no order, and a target he found himself has something to go back to.
            let free = to < 20_000 * 20_000 || e.order == Order::Idle || matches!((&e.resume, e.leash), (Some(Order::Idle), _) | (Some(Order::Move { .. }), Some(_)));
            match r.sent.iter().position(|s| s.0 == e.id) {
                Some(i) => r.sent[i].1 |= !free,
                None if free && held.is_none_or(|b| !footprint::beside(b, e.x, e.z, WALLS)) => r.sent.push((e.id, false)),
                None => {}
            }
            if !coming && sq((e.x, e.z), at) > CLOSE * CLOSE && r.sent.contains(&(e.id, false)) {
                back.push(e.id);
            }
        }
        // One by one: a group would line up over more ground than the ladder
        // reaches. Through `command` it would count as the player's doing.
        for id in back {
            self.take_order(r.owner, Command::Move { ids: vec![id], x: at.0, z: at.1 }).ok();
        }
    }

    /// Raiders at an enemy headquarters: after eight seconds without a break
    /// they have its commander.
    fn hold_headquarters(&mut self, r: &mut Raid) {
        r.team.retain(|id| self.entities.get(id).is_some_and(|e| e.hp > 0));
        if r.team.is_empty() {
            r.prisoner = None;
        }
        if r.prisoner.is_some() || !matches!(r.stage, Stage::Roping | Stage::Ground | Stage::Return | Stage::Boarding) {
            return;
        }
        let side = self.players[r.owner].team;
        let held = self
            .entities
            .values()
            .filter(|b| b.kind == EntityKind::Building && b.construction.is_none() && self.players[b.owner].team != side)
            .filter(|b| abilities::unit_def(b).is_some_and(|d| d["role"] == "hq"))
            .find(|b| {
                let by = |e: &Entity| e.inside.is_none() && !airborne(e) && footprint::beside(b, e.x, e.z, WALLS);
                let ours = r.team.iter().filter(|id| by(&self.entities[id])).count();
                ours > 0
                    && ours
                        >= self
                            .entities
                            .values()
                            .filter(|e| e.kind == EntityKind::Unit && e.spec.damage > 0 && self.players[e.owner].team == self.players[b.owner].team && by(e))
                            .count()
            })
            .map(|b| (b.id, b.owner, (b.x, b.z)));
        let Some((hq, victim, at)) = held else {
            if let Some(b) = r.held.take().and_then(|h| self.entities.get(&h.0)) {
                let (victim, at) = (b.owner, (b.x, b.z));
                self.beat(r.owner, at, Beat::Broken { victim });
            }
            return;
        };
        let n = r.held.filter(|h| h.0 == hq).map_or(0, |h| h.1) + 1;
        r.held = Some((hq, n));
        if n == 1 {
            self.beat(r.owner, at, Beat::Holding { victim, ticks: HOLD });
        } else if n >= HOLD {
            r.held = None;
            r.prisoner = Some(victim);
            self.beat(r.owner, at, Beat::Prisoner { victim });
        }
    }

    /// Out over the edge: everyone aboard gets off at headquarters, one rank up.
    fn raid_home(&mut self, r: &Raid, chinook: EntityId) {
        let owner = r.owner;
        let home = self
            .entities
            .values()
            .filter(|b| b.owner == owner && b.kind == EntityKind::Building && b.construction.is_none() && !civ::is_civ(b))
            .max_by_key(|b| (abilities::unit_def(b).is_some_and(|d| d["role"] == "hq"), b.spec.hp, std::cmp::Reverse(b.id)))
            .map(|b| (b.x, b.z, powers::radius_of(b)));
        let (x, z, ring) = home.or_else(|| self.starts.get(owner).map(|s| (s.0, s.1, 4000))).unwrap_or((r.edge.0, r.edge.1, 0));
        let men = self.entities.get(&chinook).map_or(Vec::new(), |c| self.occupants(c));
        for (i, &id) in men.iter().enumerate() {
            let (dx, dz) = ai::DIRS[i * 32 / men.len() % 32];
            let reach = f64::from(ring + 4000);
            self.turn_out(vec![id], x + (dx * reach) as i32, z + (dz * reach) as i32, -1500);
            let vet = self.entities[&id].vet;
            if vet < 3 {
                self.promote(id, vet + 1);
            }
        }
        self.off_map(chinook);
        if !men.is_empty() {
            self.beat(owner, (x, z), Beat::Home { men: men.len() as u32 });
        }
        if let Some(victim) = r.prisoner {
            let until = self.tick + CAPTIVE;
            self.players[victim].captive_until = self.players[victim].captive_until.max(until);
            self.players[owner].credits = self.players[owner].credits.saturating_add(PRIZE);
            self.events.push(GameEvent::Cash { owner, at: (x, z), amount: PRIZE });
            self.beat(owner, (x, z), Beat::Captive { victim, until });
        }
    }
}
