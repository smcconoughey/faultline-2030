//! Unit abilities from `src/sim.js` that change combat and visibility:
//!
//! - entrenching (`dig`): barracks infantry left in place for 8 s takes 20%
//!   less damage until it moves;
//! - last stand (`last`): Conscripts below 35% health take 20% less damage;
//! - hull down (`hull`): a T-55 still for 3 s takes 20% less damage;
//! - evasion (`evade`): a quad bike on the move takes 40% less direct fire;
//! - reactive armour (`era`): a T-90 shrugs off 75% of one missile or rocket
//!   hit (not tandem or top attack), then needs `era` seconds to re-arm;
//! - raids (`raid`): Raiders deal extra damage to builders, haulers, support,
//!   medics and artillery;
//! - healing (`heal`): medics, the Coalition engineer and the BREM mend
//!   nearby friendly units with the right tag, twice as fast below 40%
//!   health when they have triage;
//! - concealment (`stealth`, `infil`, `ghillie`, `camo` and the Ashfall camo
//!   doctrine not yet): hidden from enemies until shortly after firing, unless
//!   a detector (`det`, anti-air sites) is close or, for infiltrators, an
//!   enemy is within `infil` range.
//!
//! The JS `hurt()` also has smoke, frontal armour by facing, painting and
//! doctrine bonuses; those need state the Rust sim does not track yet.
use super::*;

const TPS: u64 = TICKS_PER_SECOND as u64;

pub(crate) fn unit_def_id(id: &str) -> Option<&'static serde_json::Value> {
    crate::data::GameCatalog::embedded().unit(id)
}

pub(crate) fn unit_def(e: &Entity) -> Option<&'static serde_json::Value> {
    let catalog = crate::data::GameCatalog::embedded();
    let id = e.catalog_id.as_deref()?;
    if e.kind == EntityKind::Building {
        catalog.building(id)
    } else {
        catalog.unit(id)
    }
}

type Seen = [std::cell::Cell<(usize, usize, bool)>; 4096];
thread_local! {
    static SEEN: Box<Seen> = Box::new(std::array::from_fn(|_| std::cell::Cell::new((0, 0, false))));
}

/// Whether a catalog entry has `key` set.
fn has(def: Option<&'static serde_json::Value>, key: &'static str) -> bool {
    def.is_some_and(|d| fact(d, key, |d| json_truthy(&d[key])))
}

/// Something about a catalog entry that never changes, worked out once. Asked
/// tens of thousands of times a tick; entry and name live for ever, so their
/// addresses do for a look-up.
pub(super) fn fact(d: &'static serde_json::Value, key: &'static str, holds: impl FnOnce(&'static serde_json::Value) -> bool) -> bool {
    let at = (std::ptr::from_ref(d) as usize, (key.as_ptr() as usize) << 8 | key.len() & 255);
    let slot = ((at.0 >> 4) ^ (at.1 >> 8).wrapping_mul(31)) & 4095;
    SEEN.with(|s| {
        let (a, b, yes) = s[slot].get();
        if (a, b) == at {
            return yes;
        }
        let yes = holds(d);
        s[slot].set((at.0, at.1, yes));
        yes
    })
}

fn number(def: Option<&serde_json::Value>, key: &str) -> f64 {
    def.and_then(|d| d[key].as_f64()).unwrap_or(0.0)
}

/// Seconds a unit has stood still, as of `tick`.
fn still_secs(e: &Entity, tick: u64) -> f64 {
    tick.saturating_sub(e.still_since) as f64 / TPS as f64
}

/// Whether a target is a soft "behind the line" unit for Raiders.
fn raidable(def: &serde_json::Value) -> bool {
    def.get("role").is_some()
        || json_truthy(&def["sup"])
        || def.get("heal").is_some()
        || def["tags"]
            .as_array()
            .is_some_and(|t| t.iter().any(|v| v == "arty"))
}

/// Damage multiplier (thousandths) from abilities of the shooter and the
/// target, and whether the target's reactive armour fired.
pub(crate) fn damage_multiplier(
    source: &Entity,
    target: &Entity,
    weapon_kind: DamageKind,
    tick: u64,
) -> (i64, bool) {
    let sd = unit_def(source);
    let td = unit_def(target);
    let mut m = 1000_i64;
    let mut era = false;
    if target.kind == EntityKind::Unit {
        let infantry = target.spec.class == UnitClass::Infantry;
        if infantry && target.dig.stage() > super::DigStage::None {
            // Dug in with the group: trenches, walls, sandbags.
            m = m * target.dig.taken() / 1000;
        } else if infantry
            && has(td, "dig")
            && still_secs(target, tick) >= if target.tac.cover_until > tick { 2.0 } else { 8.0 }
        {
            m = m * 800 / 1000;
        }
        if infantry && has(td, "last") && target.hp * 100 < target.spec.hp * 35 {
            m = m * 800 / 1000;
        }
        if infantry && target.tac.cover_until > tick {
            m = m * 750 / 1000;
        }
        if target.tac.cmd_until > tick {
            m = m * 900 / 1000;
        }
        if has(td, "hull") && still_secs(target, tick) > 3.0 {
            m = m * 800 / 1000;
        }
        let direct = source.spec.splash_milli == 0;
        if has(td, "evade") && direct && target.still_since + 1 >= tick {
            m = m * 600 / 1000;
        }
        m = m * target.perks.taken(weapon_kind, source.spec.splash_milli > 0) / 1000;
        m = m * super::airships::plate(target, weapon_kind) / 1000;
        if (has(td, "era") || target.perks.era)
            && matches!(weapon_kind, DamageKind::Missile | DamageKind::Rocket)
            && tick >= target.era_ready
        {
            let w = sd.map(|d| &d["w"]);
            let tandem = w.is_some_and(|w| json_truthy(&w["tandem"]) || json_truthy(&w["top"]));
            if !tandem {
                m = m * 250 / 1000;
                era = true;
            }
        }
        if let (Some(raid), Some(td)) = (sd.and_then(|d| d["raid"].as_f64()), td) {
            if raidable(td) {
                m = m * (raid * 1000.0).round() as i64 / 1000;
            }
        }
    }
    m = m * hillguns::through_earth(target, weapon_kind) / 1000;
    (m, era)
}

/// Seconds a tank with `ambush` stands before it is out of sight (and, with
/// `hull`, hull down).
pub const AMBUSH_STILL: f64 = 3.0;

/// A tank in ambush that nobody has found: its next shot is the surprise.
pub(super) fn in_ambush(e: &Entity, tick: u64) -> bool {
    let d = unit_def(e);
    let quiet = (number(d, "show") * TPS as f64) as u64;
    has(d, "ambush")
        && still_secs(e, tick) >= AMBUSH_STILL
        && e.fired_at.is_none_or(|t| tick.saturating_sub(t) > quiet)
        && e.detected.iter().all(|&(_, until)| until <= tick)
}

/// How far up the scout quadcopter of a standing vehicle is, 0 to 1.
pub fn quad_up(e: &Entity, tick: u64) -> f32 {
    if e.emp_ticks > 0 || e.inside.is_some() { 0.0 } else { ((still_secs(e, tick) as f32 - 2.0) / 2.0).clamp(0.0, 1.0) }
}

impl Game {
    /// Whether `e` is concealed from `team` right now (JS `hidden`).
    pub fn hidden(&self, team: u8, e: &Entity) -> bool {
        if let Some(h) = self.covert_hidden(team, e) {
            return h;
        }
        if let Some(h) = self.fires_hide(team, e) {
            return h;
        }
        let def = unit_def(e);
        let still = e.still_since + 1 < self.tick;
        let camo = has(def, "camo") && self.choice(e.owner) == Some("camo");
        let camo_still = (has(def, "ghillie") || camo) && still;
        let cloaked = e.tac.cloak_until > self.tick && e.kind == EntityKind::Unit;
        let netted = e.dig.stage() == super::DigStage::Concealed;
        let ambush = has(def, "ambush") && still_secs(e, self.tick) >= AMBUSH_STILL;
        let dark = self.in_the_dark(e) && !self.lit(team, e);
        if !(has(def, "stealth") || has(def, "infil") || camo_still || cloaked || netted || ambush || dark) {
            return false;
        }
        let quiet = if let Some(s) = def.and_then(|d| d["show"].as_f64()) {
            (s * TPS as f64) as u64
        } else if has(def, "ghillie") {
            5 * TPS
        } else if has(def, "infil") {
            3 * TPS
        } else {
            5 * TPS / 2
        };
        let since_fired = e.fired_at.map_or(u64::MAX, |t| self.tick.saturating_sub(t));
        let detected = e
            .detected
            .iter()
            .any(|&(t, until)| t == team && until > self.tick);
        // A suppressed rifle gives nobody away; whoever is near enough hears it.
        (since_fired > quiet || has(def, "quiet")) && !detected
    }

    /// Mark concealed units that detectors or close enemies can find. Runs
    /// with the vision refresh; a detection lasts until the next one.
    pub(crate) fn update_detection(&mut self) {
        let until = self.tick + VISION_TICKS + 1;
        let mut found: Vec<(EntityId, u8)> = Vec::new();
        let teams: Vec<u8> = self.players.iter().map(|p| p.team).collect();
        let cover = self.theater.live() && self.theater.cover(self.tick);
        let netted: Vec<(EntityId, u8, i32, i32, i64, i64)> = self
            .entities
            .values()
            .filter_map(|t| {
                let net = if t.dig.stage() == super::DigStage::Concealed { super::fieldworks::CONCEAL_SPOT } else { 0 };
                let dark = if self.in_the_dark(t) { self.unseen_within(t) } else { 0 };
                let r = net.max((number(unit_def(t), "ambush") * 1000.0) as i64).max(self.found_within(t)).max(dark);
                (r > 0).then_some((t.id, teams[t.owner], t.x, t.z, r, dark))
            })
            .chain(self.unlit().map(|(t, r)| (t.id, teams[t.owner], t.x, t.z, r, 0)))
            .collect();
        for e in self.entities.values() {
            let def = unit_def(e);
            let team = teams[e.owner];
            let mut det = (number(def, "det") * 1000.0).max(f64::from(e.perks.det) * 1000.0);
            if Game::scout_kit(e) {
                det = det.max(number(def, "sight") * 1350.0 * 0.8);
            }
            if e.kind == EntityKind::Building
                && def.is_some_and(|d| d["role"] == "aa")
                && e.construction.is_none()
            {
                det = det.max(26_000.0);
            }
            if det > 0.0 && e.emp_ticks == 0 {
                for t in self.entities.values() {
                    if teams[t.owner] != team
                        && (distance_sq(e.x, e.z, t.x, t.z) as f64) < det * det
                    {
                        found.push((t.id, team));
                    }
                }
            }
            // Enemies coming close to a camouflaged trench line or a tank in
            // ambush find it.
            if e.kind == EntityKind::Unit && !airborne(e) && e.inside.is_none() {
                for &(id, tt, x, z, r, _) in &netted {
                    if tt != team && distance_sq(e.x, e.z, x, z) < r * r {
                        found.push((id, team));
                    }
                }
            }
            // In the dark so do the men in a house and the crew of a gun, a
            // little further out from up there.
            let post = match e.inside {
                Some(c) => self.entities.get(&c).is_some_and(|c| c.kind == EntityKind::Building),
                None => e.kind == EntityKind::Building && e.spec.damage > 0 && e.construction.is_none(),
            };
            if cover && post {
                for &(id, tt, x, z, _, dark) in &netted {
                    if tt != team && distance_sq(e.x, e.z, x, z) < (dark * 13 / 10).pow(2) {
                        found.push((id, team));
                    }
                }
            }
            let mut infil = number(def, "infil") * 1000.0;
            if infil > 0.0 {
                if has(def, "quiet") && e.fired_at.is_some_and(|t| self.tick.saturating_sub(t) < 3 * TPS) {
                    infil = number(def, "quiet") * 1000.0;
                } else if e.tac.swimming {
                    infil = f64::min(infil, 5000.0);
                }
                for t in self.entities.values() {
                    if teams[t.owner] != team
                        && t.kind == EntityKind::Unit
                        && (distance_sq(e.x, e.z, t.x, t.z) as f64) < infil * infil
                    {
                        found.push((e.id, teams[t.owner]));
                    }
                }
            }
        }
        for (p, x, z) in self.radars() {
            let far = super::strongholds::RADAR_DET;
            found.extend(self.entities.values().filter(|t| teams[t.owner] != teams[p] && (distance_sq(x, z, t.x, t.z) as f64) < far * far).map(|t| (t.id, teams[p])));
        }
        self.covert_detection(&mut found);
        self.thermal_finds(&mut found);
        for e in self.entities.values_mut() {
            e.detected.retain(|&(_, t)| t > self.tick);
        }
        for (id, team) in found {
            if let Some(e) = self.entities.get_mut(&id) {
                if let Some(slot) = e.detected.iter_mut().find(|(t, _)| *t == team) {
                    slot.1 = until;
                } else {
                    e.detected.push((team, until));
                }
            }
        }
    }

    /// Medics and repair vehicles mend nearby friendly units once a second,
    /// staggered by id.
    pub(crate) fn apply_healing(&mut self) {
        let mut heals: Vec<(EntityId, i32)> = Vec::new();
        for e in self.entities.values() {
            if e.kind != EntityKind::Unit
                || e.emp_ticks > 0
                || (self.tick + u64::from(e.id)) % TPS != 0
            {
                continue;
            }
            let Some(heal) = unit_def(e).map(|d| &d["heal"]).filter(|h| h.is_object()) else {
                continue;
            };
            let r = heal["r"].as_f64().unwrap_or(0.0) * 1000.0;
            let rate = heal["rate"].as_f64().unwrap_or(0.0);
            let tag = heal["tag"].as_str().unwrap_or("");
            let triage = json_truthy(&heal["triage"]);
            let team = self.players[e.owner].team;
            for t in self.entities.values() {
                // A medic inside a carrier treats the others in it (JS
                // `medInside`); outside, only units that are outside too.
                // Repair crews (vehicle healers) also mend finished buildings,
                // measured to the building's edge.
                let building = t.kind == EntityKind::Building;
                let edge = if building { f64::from(super::powers::radius_of(t)) } else { 0.0 };
                let reach = if e.inside.is_some() {
                    !building && t.inside == e.inside && t.owner == e.owner
                } else {
                    t.inside.is_none() && (distance_sq(e.x, e.z, t.x, t.z) as f64) < (r + edge) * (r + edge)
                };
                if t.id == e.id
                    || !(t.kind == EntityKind::Unit || (building && tag == "veh"))
                    || t.construction.is_some()
                    || t.hp <= 0
                    || t.hp >= t.spec.hp
                    || t.owner >= self.players.len()
                    || self.players[t.owner].team != team
                    || !reach
                {
                    continue;
                }
                if !building && !heals_tag(t, tag) {
                    continue;
                }
                let boost = if triage && t.hp * 10 < t.spec.hp * 4 {
                    2.0
                } else {
                    1.0
                };
                // Buildings are big: a crew mends them at half the rate, and
                // far slower while they are being shot at.
                let k = match building {
                    true if under_fire(t, self.tick) => 0.5 / UNDER_FIRE_REPAIR as f64,
                    true => 0.5,
                    false => 1.0,
                };
                let amount = (f64::from(t.spec.hp) * rate * boost * k * e.perks.heal_mult()).round().max(1.0) as i32;
                heals.push((t.id, amount));
            }
        }
        for (id, amount) in heals {
            if let Some(t) = self.entities.get_mut(&id) {
                t.hp = (t.hp + amount).min(t.spec.hp);
                self.events.push(GameEvent::Healed { id });
            }
        }
    }

    /// Every half second: idle medics and repair crews with nobody to treat
    /// in reach walk to the nearest damaged friendly unit (or, for repair
    /// crews, building) within 22 m of their reach, so they heal what is
    /// around them without being ordered to.
    pub(crate) fn seek_patients(&mut self) {
        if self.tick % 15 != 3 {
            return;
        }
        let mut moves: Vec<(EntityId, i32, i32)> = Vec::new();
        for e in self.entities.values() {
            if e.kind != EntityKind::Unit
                || e.inside.is_some()
                || e.tac.lock
                || e.parked
                || e.emp_ticks > 0
                || e.hp <= 0
                || !matches!(e.order, Order::Idle)
            {
                continue;
            }
            let Some(heal) = unit_def(e).map(|d| &d["heal"]).filter(|h| h.is_object()) else {
                continue;
            };
            let r = (heal["r"].as_f64().unwrap_or(0.0) * 1000.0) as i64;
            if r <= 0 {
                continue;
            }
            let tag = heal["tag"].as_str().unwrap_or("");
            let team = self.players[e.owner].team;
            let seek = r + 22_000;
            let mut best: Option<(i64, &Entity, i64)> = None;
            let mut busy = false;
            for t in self.entities.values() {
                let building = t.kind == EntityKind::Building;
                if t.id == e.id
                    || t.inside.is_some()
                    || t.hp <= 0
                    || t.hp >= t.spec.hp
                    || t.construction.is_some()
                    || t.owner >= self.players.len()
                    || self.players[t.owner].team != team
                    || airborne(t)
                {
                    continue;
                }
                if building {
                    if tag != "veh" {
                        continue;
                    }
                } else if t.kind != EntityKind::Unit || !heals_tag(t, tag) {
                    continue;
                }
                let edge = if building { i64::from(super::powers::radius_of(t)) } else { 0 };
                let d = isqrt(distance_sq(e.x, e.z, t.x, t.z) as u64) as i64 - edge;
                if d < r {
                    busy = true;
                    break;
                }
                if d < seek && best.is_none_or(|(bd, b, _)| (d, t.id) < (bd, b.id)) {
                    best = Some((d, t, edge));
                }
            }
            if busy {
                continue;
            }
            if let Some((_, t, edge)) = best {
                // Stop half the reach short of the patient (or its wall).
                let (dx, dz) = (i64::from(e.x - t.x), i64::from(e.z - t.z));
                let l = isqrt((dx * dx + dz * dz) as u64).max(1) as i64;
                let stand = edge + r / 2;
                moves.push((
                    e.id,
                    (i64::from(t.x) + dx * stand / l) as i32,
                    (i64::from(t.z) + dz * stand / l) as i32,
                ));
            }
        }
        for (id, x, z) in moves {
            if let Some(e) = self.entities.get_mut(&id) {
                e.order = Order::Move { x, z };
                e.path.clear();
                e.path_index = 0;
                e.path_target = None;
                e.stuck = 0;
                e.stuck_tries = 0;
            }
        }
    }

    /// Every 10 ticks: headquarters, factories and depots patch up their
    /// owner's units nearby that have not been hit for 8 s (2% a second),
    /// and idle builders go to repair the nearest own building under 90%
    /// within 60 m (`updAuras` in sim.js).
    pub(crate) fn update_repairs(&mut self) {
        let tick = self.tick;
        if tick % 10 != 0 {
            return;
        }
        let mut mend: Vec<EntityId> = Vec::new();
        let mut jobs: Vec<(EntityId, EntityId)> = Vec::new();
        for b in self.entities.values() {
            if b.kind != EntityKind::Building || b.construction.is_some() || b.emp_ticks > 0 {
                continue;
            }
            let role = unit_def(b).and_then(|d| d["role"].as_str()).unwrap_or("");
            if !matches!(role, "hq" | "factory" | "depot") || self.players[b.owner].low_power {
                continue;
            }
            let r = i64::from(super::powers::radius_of(b)) + 16_000;
            for t in self.entities.values() {
                if t.owner == b.owner
                    && t.kind == EntityKind::Unit
                    && t.inside.is_none()
                    && t.hp < t.spec.hp
                    && tick.saturating_sub(t.hit_at) > 8 * TPS
                    && !unit_def(t).is_some_and(|d| json_truthy(&d["auto"]))
                    && distance_sq(b.x, b.z, t.x, t.z) < r * r
                {
                    mend.push(t.id);
                }
            }
        }
        for e in self.entities.values() {
            if e.kind != EntityKind::Unit
                || !matches!(e.order, Order::Idle)
                || unit_def(e).and_then(|d| d["role"].as_str()) != Some("builder")
            {
                continue;
            }
            let near = self
                .entities
                .values()
                .filter(|b| {
                    b.owner == e.owner
                        && b.kind == EntityKind::Building
                        && b.construction.is_none()
                        && b.hp * 10 < b.spec.hp * 9
                        && distance_sq(b.x, b.z, e.x, e.z) < 60_000_i64 * 60_000
                })
                .min_by_key(|b| (distance_sq(b.x, b.z, e.x, e.z), b.id));
            if let Some(b) = near {
                jobs.push((e.id, b.id));
            }
        }
        self.mend_at_airfields();
        for id in mend {
            if let Some(t) = self.entities.get_mut(&id) {
                // 2%/s, applied every third of a second.
                let step = (t.spec.hp * 2 / 300).max(1);
                t.hp = (t.hp + step).min(t.spec.hp);
                if tick % 30 == 0 {
                    self.events.push(GameEvent::Healed { id });
                }
            }
        }
        for (id, target) in jobs {
            if let Some(e) = self.entities.get_mut(&id) {
                e.order = Order::Build { target };
                e.path.clear();
                e.path_index = 0;
                e.path_target = None;
            }
        }
    }
}

/// Repairs on a building under fire go this many times slower.
pub(crate) const UNDER_FIRE_REPAIR: u64 = 5;

/// Whether `e` was hit in the last 5 s.
pub(crate) fn under_fire(e: &Entity, tick: u64) -> bool {
    e.hit_at > 0 && tick.saturating_sub(e.hit_at) < 5 * TPS
}

/// Whether a healer whose `heal.tag` is `tag` treats unit `t`.
fn heals_tag(t: &Entity, tag: &str) -> bool {
    unit_def(t).is_some_and(|d| {
        d["tags"]
            .as_array()
            .is_some_and(|a| a.iter().any(|v| v == tag))
    })
}
