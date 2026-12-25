//! The capturable heavy battery: three big guns in one turret.
//!
//! Silent until rifle infantry take it, then it fires by itself at enemy
//! ground units, ships and buildings its holder's team can see, out to
//! [`REACH`] and never closer than [`DEAD`]. The turret is slow: it turns
//! [`TURN_DEGREES`] a second and fires one salvo, a shell from each barrel
//! in turn, every [`RELOAD`] ticks. The shells are ordinary
//! [`Round`](super::Round)s with nobody behind them (`by` is 0): point
//! defence can stop them, and whoever keeps moving can walk out from under
//! them.
//!
//! It holds its fire where its own side stands in the blast, while an enemy
//! squad storms it, and while a commander power has blinded or shut it down. It cannot be destroyed, only taken.
use super::ai::{BotMemory, Seen, Stance, DIRS};
use super::*;
use std::collections::BTreeSet;

/// Barrels, and so shells in a salvo.
pub const BARRELS: u8 = 3;
/// How far it reaches over level ground, milli-units.
pub const REACH: i32 = 100_000;
/// Nothing closer than this can be hit, milli-units.
pub const DEAD: i32 = 30_000;
/// Ticks from the last shell of a salvo until all barrels are loaded.
pub const RELOAD: u16 = 22 * TICKS_PER_SECOND as u16;
/// Ticks between two barrels of a salvo.
pub const GAP: u16 = 36;
/// A new crew needs this long before its first salvo.
pub const SETTLE: u16 = 10 * TICKS_PER_SECOND as u16;
pub const DAMAGE: i32 = 620;
/// Blast radius, milli-units.
pub const SPLASH: i32 = 8_000;
pub const TURN_DEGREES: u32 = 14;
/// Sine and cosine of one tick's turn: exact numbers, the same everywhere.
const TURN: (f64, f64) = (0.008_144_78, 0.999_966_83);
/// Close enough to fire: within a degree and a half.
const LAID: f64 = 0.999_657;
/// Metres a second over the ground.
const SHELL_SPEED: i64 = 34;
/// Salvos at a spot of ground the holder picked before it looks for itself.
const GROUND_SALVOS: u8 = 3;
/// How far in front of the turret's middle the shells start, and how far
/// apart the barrels are.
const MUZZLE: i64 = 8_500;
const SPACING: i64 = 1_760;

fn tune(k: &str, v: f64) -> f64 {
    std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(v)
}

/// Target picked by the holder.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fire {
    pub target: Option<EntityId>,
    pub at: (i32, i32),
    /// Salvos left, for a spot of ground.
    pub salvos: u8,
}

/// State of the guns.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Gun {
    /// Where the turret points: thousandths, x east and z south.
    pub face: (i16, i16),
    /// The ground it is laying on, `None` at rest.
    pub aim: Option<(i32, i32)>,
    pub target: Option<EntityId>,
    /// Ticks until the next shell can go: the rest of the salvo while
    /// `salvo` is not 0, else the next salvo (0: loaded).
    pub ready: u16,
    /// Shells of this salvo already fired; barrel `i` fires shell `i`.
    pub salvo: u8,
    pub fired_at: Option<u64>,
    /// Blinded or shut down until this tick.
    pub hush_until: u64,
    /// Whose men serve it.
    pub crew: Option<usize>,
    /// What the holder told it to fire at.
    pub order: Option<Fire>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatteryState {
    /// Nobody holds it.
    Neutral,
    /// Nothing to shoot at.
    Quiet,
    /// Has a target: turning or loading.
    Laying,
    Firing,
    /// An enemy squad is storming it.
    Contested,
    /// Blinded or shut down by a commander power.
    Hushed,
}

impl Gun {
    fn new(face: (i16, i16)) -> Self {
        Self { face, aim: None, target: None, ready: 0, salvo: 0, fired_at: None, hush_until: 0, crew: None, order: None }
    }

    /// Lay off. A salvo cut short only has the empty barrels to load.
    fn cease(&mut self) {
        if self.salvo > 0 {
            self.ready = RELOAD / u16::from(BARRELS) * u16::from(self.salvo);
            self.salvo = 0;
        }
        self.aim = None;
        self.target = None;
    }

    /// Turn one tick towards (dx, dz). True once it points there.
    fn turn(&mut self, dx: i32, dz: i32) -> bool {
        let (tx, tz) = (f64::from(dx), f64::from(dz));
        let len = exact_hypot(tx, tz);
        if len < 1.0 {
            return false;
        }
        let (tx, tz) = (tx / len, tz / len);
        let (x, z) = (f64::from(self.face.0) / 1000.0, f64::from(self.face.1) / 1000.0);
        let (dot, cross) = (x * tx + z * tz, x * tz - z * tx);
        let (nx, nz) = if dot >= TURN.1 {
            (tx, tz)
        } else {
            let s = if cross < 0.0 { -TURN.0 } else { TURN.0 };
            (x * TURN.1 - z * s, x * s + z * TURN.1)
        };
        let len = exact_hypot(nx, nz).max(0.001);
        self.face = ((nx / len * 1000.0).round() as i16, (nz / len * 1000.0).round() as i16);
        dot >= LAID
    }
}

/// The guns as a weapon, for the height rules.
fn spec() -> UnitSpec {
    UnitSpec { damage: DAMAGE, damage_kind: DamageKind::Arty, class: UnitClass::Building, range_milli: REACH, min_range_milli: DEAD, splash_milli: SPLASH, ..UnitSpec::tank() }
}

/// Share of a shell's damage a target takes, in thousandths. Buildings stand
/// up to it: it wears down an outpost, but no base falls to it in a minute.
/// Men on foot, who have to walk in to take the guns, die of two or three
/// shells close by, not of one.
pub(super) fn bite(target: UnitClass) -> i32 {
    match target {
        UnitClass::Building => 500,
        UnitClass::Infantry => 200,
        _ => damage_multiplier_milli(DamageKind::Arty, target),
    }
}

/// How much a shell on it is worth.
fn worth(t: &Entity) -> f64 {
    let d = abilities::unit_def(t);
    let has = |k: &str| d.is_some_and(|d| json_truthy(&d[k]));
    // Mines, wire and sandbags are left to the engineers. Decoys work.
    if has("obst") || has("mine") {
        return 0.0;
    }
    if has("bait") {
        return 5.0;
    }
    let v = d.and_then(|d| d["cost"].as_f64()).unwrap_or(0.0) / 300.0;
    if t.kind == EntityKind::Building {
        v.clamp(1.5, 5.0) * if t.spec.damage > 0 { 1.4 } else { 1.0 }
    } else {
        v.clamp(0.4, 7.0)
    }
}

impl Game {
    /// The guns of a new battery point at the most open water, on a map
    /// without any at the middle.
    pub(super) fn new_gun(&self, x: i32, z: i32) -> Gun {
        let wet = |d: (f64, f64)| {
            (2..=16)
                .filter(|k| {
                    let r = f64::from(k * 6000);
                    self.terrain_height_at(x + (d.0 * r) as i32, z + (d.1 * r) as i32).is_some_and(|h| h < -0.5)
                })
                .count()
        };
        let mut best = (0, front_dir(x, z));
        for d in DIRS {
            let n = wet(d);
            if n > best.0 {
                best = (n, d);
            }
        }
        Gun::new(((best.1 .0 * 1000.0).round() as i16, (best.1 .1 * 1000.0).round() as i16))
    }

    /// Reach of a battery at (x, z) towards a point: further down from a
    /// mountain, like every gun that lobs its shells.
    pub fn battery_reach(&self, x: i32, z: i32, tx: i32, tz: i32) -> i64 {
        let h = |x, z| self.terrain_height_at(x, z).unwrap_or(0.0).max(0.0);
        let far = tune("FL_BAT_REACH", f64::from(REACH));
        let k = elevation::reach_mult(&spec(), far, h(x, z) - h(tx, tz));
        (far * k) as i64
    }

    fn gun_covers(&self, o: &Objective, tx: i32, tz: i32) -> bool {
        let d = distance_sq(o.x, o.z, tx, tz);
        d >= i64::from(DEAD).pow(2) && d <= self.battery_reach(o.x, o.z, tx, tz).pow(2)
    }

    /// Whether the guns of site `site` reach the point: close enough, and
    /// outside the dead ground.
    pub fn battery_covers(&self, site: u32, x: i32, z: i32) -> bool {
        self.objectives.get(site as usize).is_some_and(|o| o.guns.is_some() && self.gun_covers(o, x, z))
    }

    /// An enemy squad is storming it: enough men told to take it, and more
    /// than the holder has standing there. One or two don't stop the crew.
    fn battery_contested(&self, o: &Objective, team: u8) -> bool {
        let reach = i64::from(o.radius + 4500).pow(2);
        let near = |e: &&Entity| e.spec.class == UnitClass::Infantry && e.hp > 0 && e.inside.is_none() && distance_sq(e.x, e.z, o.x, o.z) <= reach;
        let (mut own, mut foes) = (0, BTreeSet::new());
        for e in self.entities.values().filter(near) {
            let t = self.players[e.owner].team;
            if t == team {
                own += 1;
            } else if (e.order == Order::Capture { objective: o.id }) {
                foes.insert(t);
            }
        }
        foes.into_iter().any(|t| self.squad_at(o, t) >= SQUAD.max(own + 1))
    }

    /// Whether `team` has anything of its own in the blast at (x, z).
    fn battery_spares(&self, team: u8, x: i32, z: i32) -> bool {
        self.entities.values().any(|e| {
            self.players[e.owner].team == team
                && e.hp > 0
                && e.inside.is_none()
                && !airborne(e)
                && powers::hypot(i64::from(e.x - x), i64::from(e.z - z)) <= i64::from(SPLASH + 1500 + powers::radius_of(e))
        })
    }

    /// Something the guns of `o` can fire at for `team` right now.
    fn battery_sees(&self, o: &Objective, team: u8, t: &Entity) -> bool {
        self.players[t.owner].team != team
            && t.hp > 0
            && t.inside.is_none()
            && !airborne(t)
            && self.gun_covers(o, t.x, t.z)
            && self.sees(team, t)
            && !self.disguised(team, o.x, o.z, t)
    }

    /// What the guns are up to, for the screen.
    pub fn battery_state(&self, site: u32) -> Option<BatteryState> {
        let o = self.objectives.get(site as usize)?;
        let gun = o.guns.as_ref()?;
        let Some(owner) = o.owner else { return Some(BatteryState::Neutral) };
        Some(if self.tick < gun.hush_until {
            BatteryState::Hushed
        } else if self.battery_contested(o, self.players[owner].team) {
            BatteryState::Contested
        } else if gun.salvo > 0 {
            BatteryState::Firing
        } else if gun.aim.is_some() {
            BatteryState::Laying
        } else {
            BatteryState::Quiet
        })
    }

    /// The best thing to shell: tight groups and costly vehicles before a
    /// lone rifleman, what stands still before what moves, and what the
    /// turret already points at before what lies behind it.
    fn battery_pick(&self, o: &Objective, gun: &Gun, team: u8) -> Option<EntityId> {
        let foes: Vec<(&Entity, f64)> = self
            .entities
            .values()
            .filter(|t| self.battery_sees(o, team, t))
            .map(|t| (t, worth(t)))
            .filter(|(_, w)| *w > 0.0)
            .collect();
        let near = i64::from(SPLASH).pow(2);
        let mut best: Option<(f64, EntityId)> = None;
        for (t, w) in &foes {
            let others: f64 = foes.iter().filter(|(e, _)| e.id != t.id && distance_sq(e.x, e.z, t.x, t.z) <= near).map(|(_, w)| w * 0.5).sum();
            let (dx, dz) = (f64::from(t.x - o.x), f64::from(t.z - o.z));
            let ahead = (dx * f64::from(gun.face.0) + dz * f64::from(gun.face.1)) / (exact_hypot(dx, dz).max(1.0) * 1000.0);
            let mut score = (w + others) * (0.85 + 0.15 * ahead);
            if t.kind == EntityKind::Unit && t.still_since + 1 >= self.tick {
                score *= 0.7;
            }
            // Stay on the target it has unless another is clearly better.
            if gun.target == Some(t.id) {
                score *= 1.3;
            }
            if best.is_none_or(|(s, _)| score > s) && !self.battery_spares(team, t.x, t.z) {
                best = Some((score, t.id));
            }
        }
        best.map(|b| b.1)
    }

    /// Serve every battery for one tick.
    pub(super) fn update_batteries(&mut self) {
        for i in 0..self.objectives.len() {
            if let Some(mut gun) = self.objectives[i].guns.take() {
                self.serve_battery(i, &mut gun);
                self.objectives[i].guns = Some(gun);
            }
        }
    }

    fn serve_battery(&mut self, site: usize, gun: &mut Gun) {
        let o = &self.objectives[site];
        if gun.crew != o.owner {
            gun.cease();
            gun.order = None;
            gun.crew = o.owner;
            gun.ready = gun.ready.max(SETTLE);
        }
        let Some(owner) = o.owner else { return };
        let team = self.players[owner].team;
        gun.ready = gun.ready.saturating_sub(1);
        if self.tick < gun.hush_until || self.battery_contested(o, team) {
            gun.cease();
            return;
        }
        // The holder's own target stands until it is gone or out of reach.
        if let Some(f) = gun.order {
            let stands = match f.target {
                Some(id) => self.entities.get(&id).is_some_and(|t| t.hp > 0 && self.players[t.owner].team != team && self.gun_covers(o, t.x, t.z)),
                None => f.salvos > 0,
            };
            if !stands {
                gun.order = None;
            }
        }
        let told = gun.order.filter(|f| f.target.is_none_or(|id| self.entities.get(&id).is_some_and(|t| self.battery_sees(o, team, t))));
        if let Some(f) = told.filter(|_| gun.salvo == 0) {
            gun.target = f.target;
            gun.aim = Some(f.at);
        } else if gun.salvo == 0 && (self.tick + site as u64 * 7) % 15 == 0 {
            gun.target = self.battery_pick(o, gun, team);
            if gun.target.is_none() {
                gun.aim = None;
            }
        }
        // Follow it, laying ahead of one that moves. A salvo is laid once:
        // all its shells go to the same spot, so whoever drives on leaves
        // the later ones behind.
        if gun.salvo == 0 && gun.target.is_some() {
            gun.aim = gun.target.and_then(|id| self.entities.get(&id)).filter(|t| self.battery_sees(o, team, t)).map(|t| self.battery_lead(o, t));
            if gun.aim.is_none() {
                gun.target = None;
            }
        }
        let Some(aim) = gun.aim else { return };
        let laid = gun.turn(aim.0 - o.x, aim.1 - o.z);
        if laid && gun.ready == 0 {
            self.fire_battery(site, gun, owner, team, aim);
        }
    }

    /// Where to lay for a target: ahead of it while it moves, by about as
    /// far as it gets in the time of flight.
    fn battery_lead(&self, o: &Objective, t: &Entity) -> (i32, i32) {
        if t.kind != EntityKind::Unit || t.still_since + 1 < self.tick {
            return (t.x, t.z);
        }
        let far = powers::hypot(i64::from(t.x - o.x), i64::from(t.z - o.z));
        let lead = i64::from(t.spec.speed_milli) * far / (SHELL_SPEED * 1000);
        (t.x + (i64::from(t.tac.face.0) * lead / 1000) as i32, t.z + (i64::from(t.tac.face.1) * lead / 1000) as i32)
    }

    /// One shell from the next barrel.
    fn fire_battery(&mut self, site: usize, gun: &mut Gun, owner: usize, team: u8, aim: (i32, i32)) {
        let (x, z) = (self.objectives[site].x, self.objectives[site].z);
        let far = powers::hypot(i64::from(aim.0 - x), i64::from(aim.1 - z));
        let (r1, r2) = (self.rng.next_u32(), self.rng.next_u32());
        // A metre and a half, and 2% of the way.
        let mut spread = 1500.0 + far as f64 * 0.02;
        if let Some(t) = gun.target.and_then(|id| self.entities.get(&id)) {
            if t.kind == EntityKind::Unit && t.still_since + 1 >= self.tick {
                spread += 3000.0;
            }
            if t.tac.gps_until > self.tick {
                spread = spread * 2.0 + 3000.0;
            }
        }
        let (dx, dz) = DIRS[(r1 % 32) as usize];
        let off = (f64::from(r2 % 1_000_000) / 1_000_000.0).sqrt() * spread;
        let edge = f64::from(self.half_extent_milli);
        let to = ((f64::from(aim.0) + dx * off).clamp(-edge, edge) as i32, (f64::from(aim.1) + dz * off).clamp(-edge, edge) as i32);
        if self.battery_spares(team, to.0, to.1) {
            // Friends in the way: look for something else.
            gun.cease();
            return;
        }
        let (fx, fz) = (i64::from(gun.face.0), i64::from(gun.face.1));
        let side = SPACING * (i64::from(gun.salvo) - i64::from(BARRELS / 2));
        let from = (x + ((fx * MUZZLE - fz * side) / 1000) as i32, z + ((fz * MUZZLE + fx * side) / 1000) as i32);
        let flight = (powers::hypot(i64::from(to.0 - from.0), i64::from(to.1 - from.1)) * i64::from(TICKS_PER_SECOND) / (SHELL_SPEED * 1000)).max(i64::from(TICKS_PER_SECOND));
        let kind = DamageKind::Arty;
        let damage = gun.target.and_then(|id| self.entities.get(&id)).map_or(DAMAGE, |t| {
            let mut d = i64::from(DAMAGE) * i64::from(bite(t.spec.class)) / 1000 * t.perks.taken(kind, true) / 1000;
            if t.spec.class == UnitClass::Infantry && t.dig.stage() > DigStage::None {
                d = d * t.dig.taken() / 1000;
            }
            d as i32
        });
        self.round_seq = self.round_seq.wrapping_add(1);
        let round = self.round_seq;
        self.rounds.push(Round {
            id: round,
            owner,
            team,
            by: 0,
            target: gun.target.unwrap_or(fireat::GROUND_TARGET),
            home: false,
            from,
            to,
            launched: self.tick,
            lands: self.tick + flight as u64,
            damage,
            base: DAMAGE,
            kind,
            splash: SPLASH,
            nopd: false,
            scud: false,
            hits: 0,
            emp: 0,
            stun: 0,
            burn: (0, 0),
            fire: (0, 0, 0),
        });
        self.events.push(GameEvent::BatteryFired { site: site as u32, owner, barrel: gun.salvo, from, to, flight: flight as u32, round });
        gun.fired_at = Some(self.tick);
        gun.salvo += 1;
        gun.ready = GAP;
        if gun.salvo >= BARRELS {
            gun.salvo = 0;
            gun.ready = RELOAD;
            if let Some(f) = gun.order.as_mut().filter(|f| f.target.is_none()) {
                f.salvos = f.salvos.saturating_sub(1);
            }
        }
    }

    /// The holder picks the target: an enemy, a spot of ground, or neither
    /// to let the crew choose again.
    pub(super) fn order_battery(&mut self, owner: usize, site: u32, target: Option<EntityId>, at: Option<(i32, i32)>) -> Result<(), GameError> {
        let o = self.objectives.get(site as usize).filter(|o| o.guns.is_some()).ok_or(GameError::InvalidObjective)?;
        if o.owner != Some(owner) {
            return Err(GameError::Unauthorized);
        }
        let team = self.players[owner].team;
        let order = match (target, at) {
            (Some(id), _) => {
                let t = self.entities.get(&id).ok_or(GameError::EntityNotFound)?;
                if !self.battery_sees(o, team, t) {
                    return Err(GameError::InvalidCommand);
                }
                Some(Fire { target, at: (t.x, t.z), salvos: 0 })
            }
            (None, Some((x, z))) => {
                if !self.in_bounds(x, z) || !self.gun_covers(o, x, z) || !self.explored(team, x, z) {
                    return Err(GameError::InvalidCommand);
                }
                Some(Fire { target: None, at: (x, z), salvos: GROUND_SALVOS })
            }
            (None, None) => None,
        };
        if let Some(gun) = self.objectives[site as usize].guns.as_mut() {
            gun.order = order;
            if gun.salvo == 0 {
                gun.target = None;
                gun.aim = None;
            }
        }
        Ok(())
    }

    /// A power that blinds or shuts down buildings round (x, z) keeps the
    /// guns there quiet for `secs`.
    pub(super) fn hush_batteries(&mut self, team: u8, x: i32, z: i32, r: i32, secs: u32) {
        let until = self.tick + u64::from(secs * TICKS_PER_SECOND);
        for o in &mut self.objectives {
            let near = powers::hypot(i64::from(o.x - x), i64::from(o.z - z)) < i64::from(r + o.radius);
            if near && o.owner.is_some_and(|p| self.players[p].team != team) {
                if let Some(gun) = &mut o.guns {
                    gun.hush_until = gun.hush_until.max(until);
                }
            }
        }
    }

    /// The crew's own eyes: (team, x, z, sight, height it sees up to) of
    /// every held battery and reinforcement pad.
    pub(super) fn site_sight(&self) -> Vec<(u8, i32, i32, f64, f32)> {
        let sight = |o: &Objective| crate::data::GameCatalog::embedded().building(o.kind.id()).and_then(|d| d["sight"].as_f64()).map_or(0.0, |s| if o.guns.is_some() { tune("FL_BAT_SIGHT", s) } else { s }) * 1000.0;
        let cap = |o: &Objective| (self.terrain.as_ref().map_or(0.0, |t| elevation::ground(t, o.x, o.z)) + vision::BLIND_UP) as f32;
        let manned = |o: &&Objective| matches!(o.kind, ObjectiveKind::HeavyGun | ObjectiveKind::Pad);
        self.objectives.iter().filter(manned).filter_map(|o| Some((self.players[o.owner?].team, o.x, o.z, sight(o), cap(o)))).collect()
    }

    /// A bot and the batteries: a few riflemen go and take one, more if it
    /// is held, two or three stay to guard it, and nobody waits about in the
    /// reach of an enemy's.
    pub(super) fn bot_battery(&mut self, owner: usize, level: u8, a: &mut BotMemory, army: &[&Seen], base: (f64, f64), gather: (f64, f64), t: f64) {
        if self.tick % 150 >= 15 || t < 60.0 || !self.objectives.iter().any(|o| o.guns.is_some()) {
            return;
        }
        let team = self.players[owner].team;
        let gap = |x: f64, z: f64, o: &(u32, f64, f64, Option<usize>)| exact_hypot(x - o.1, z - o.2);
        let mut guns: Vec<(u32, f64, f64, Option<usize>)> = self
            .objectives
            .iter()
            .filter(|o| o.guns.is_some() && a.on_foot.get(&o.id).is_none_or(|k| *k))
            .map(|o| (o.id, f64::from(o.x) / 1000.0, f64::from(o.z) / 1000.0, o.owner))
            .collect();
        guns.sort_by(|p, q| gap(base.0, base.1, p).total_cmp(&gap(base.0, base.1, q)).then(p.0.cmp(&q.0)));
        let mut taken: BTreeSet<EntityId> = BTreeSet::new();
        for (n, o) in guns.iter().enumerate() {
            let ours = o.3.is_some_and(|p| self.players[p].team == team);
            // An ally looks after his own, and one battery at a time is enough
            // to go after.
            if ours && o.3 != Some(owner) || !ours && n > 0 && guns[..n].iter().any(|g| g.3.is_none_or(|p| self.players[p].team != team)) {
                continue;
            }
            let held = !ours && o.3.is_some();
            if held && level == 0 {
                continue;
            }
            let want = if held { 4 } else if level >= 2 { 3 } else { 2 };
            let on_it = |e: &&&Seen| a.stance.get(&e.id) == Some(&Stance::Capture) && match e.order {
                Order::Capture { objective } => objective == o.0,
                Order::AttackMove { x, z } | Order::Guard { x, z, .. } | Order::Move { x, z } => exact_hypot(f64::from(x) / 1000.0 - o.1, f64::from(z) / 1000.0 - o.2) < 4.0,
                Order::Idle | Order::Attack { .. } => gap(e.x, e.z, o) < 26.0,
                _ => false,
            };
            let there: Vec<&&Seen> = army.iter().filter(|e| e.flag("capt")).filter(on_it).collect();
            let (x, z) = ((o.1 * 1000.0) as i32, (o.2 * 1000.0) as i32);
            // Those who have arrived raise the flag, or stand guard under it.
            let ids: Vec<EntityId> = there
                .iter()
                .filter(|e| gap(e.x, e.z, o) < 16.0 && !e.targeting() && !matches!((&e.order, ours), (Order::Capture { .. }, false) | (Order::Guard { .. }, true)))
                .map(|e| e.id)
                .collect();
            if !ids.is_empty() {
                let _ = self.command(owner, if ours { Command::Guard { ids, x, z, radius: 14_000 } } else { Command::Capture { ids, objective: o.0 } });
            }
            if there.len() >= want {
                continue;
            }
            let mut free: Vec<&&Seen> = army
                .iter()
                .filter(|e| e.flag("capt") && !a.stance.contains_key(&e.id) && !taken.contains(&e.id) && !matches!(e.order, Order::Capture { .. } | Order::Enter { .. }))
                .collect();
            free.sort_by(|p, q| gap(p.x, p.z, o).total_cmp(&gap(q.x, q.z, o)).then(p.id.cmp(&q.id)));
            // An occupied one takes the whole party or nobody.
            if held && there.is_empty() && free.len() < want {
                continue;
            }
            let ids: Vec<EntityId> = free.iter().take(want - there.len()).map(|e| e.id).collect();
            if !ids.is_empty() {
                for id in &ids {
                    a.stance.insert(*id, Stance::Capture);
                    taken.insert(*id);
                }
                let _ = self.command(owner, Command::AttackMove { ids, x, z });
            }
        }
        // Out of an enemy battery's circle unless there is business there.
        let foes: Vec<_> = guns.iter().filter(|o| o.3.is_some_and(|p| self.players[p].team != team)).copied().collect();
        let under = |x: f64, z: f64| foes.iter().any(|o| gap(x, z, o) < f64::from(REACH) / 1000.0 + 4.0);
        if a.stage.is_some_and(|s| under(s.0, s.1)) {
            a.stage = None;
        }
        if !under(gather.0, gather.1) {
            let ids: Vec<EntityId> = army.iter().filter(|e| e.idle() && !a.stance.contains_key(&e.id) && !taken.contains(&e.id) && under(e.x, e.z)).map(|e| e.id).collect();
            if !ids.is_empty() {
                let _ = self.command(owner, Command::AttackMove { ids, x: (gather.0 * 1000.0) as i32, z: (gather.1 * 1000.0) as i32 });
            }
        }
    }
}
