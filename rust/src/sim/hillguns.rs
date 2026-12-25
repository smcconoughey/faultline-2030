//! Guns dug in to command the ground below: the howitzer emplacements and
//! the Hardened Artillery Site (`w.hill` in data.js).
//!
//! - For every unit of height over its target such a gun reaches 2.5%
//!   further, up to +30%.
//! - It can't be laid on the ground close below. Its dead ground
//!   (`minRange`) grows with the height, by `w.hill` a unit, so whoever gets
//!   to the foot of the cliff is out of its fire.
//! - From a rim its observers see as far as it reaches, wherever the ground
//!   lies open to them. Not on their own level, and not under the cliff.
//! - They correct the fire: what has stood still below for three seconds
//!   takes more from every shell, and so does whatever stands beside it.
//!   Anything that keeps driving gets through.
//!
//! On level ground it is outranged by nearly every howitzer that drives.
//! What each nation's gun does besides is in the catalog: `excal` and `link`
//! (guided shells, answering enemy guns), `burst`, `dugin` (thick earth),
//! `mates` (a battery fires faster together), `stealth`, `opening` (after a
//! silence so many shells land at the same moment, the first ones fired
//! steepest: troops that get hit walk out of its reach at once).
use super::*;
use levels::P;

/// Extra reach per unit of height above the target (milli of range).
pub const REACH_PER_UNIT_MILLI: f64 = 25.0;
/// Height at which reach and dead ground stop growing.
pub const TOP: f64 = 12.0;
/// How far apart the guns of one battery may stand, milli-units.
pub const BATTERY: i64 = 30_000;
/// The observers' eyes over the ground, and how far below them the ground
/// has to lie before they see further than on the flat.
const EYES: f64 = 4.0;
const BELOW: f64 = 2.0;
/// Corrected fire: seconds a target has to stand, what that adds to the
/// damage (milli), and the height from which it counts in full.
const STANDS: u64 = 3;
const STANDING: i64 = 1000;
const FULL: f64 = 5.0;
/// Seconds without a shot before it opens with a salvo again.
const SILENCE: u64 = 15;

pub fn is_hill_gun(e: &Entity) -> bool {
    e.spec.hill_milli > 0
}

/// Range multiplier for firing down `dh` units.
pub fn reach_mult(dh: f64) -> f64 {
    1.0 + dh.clamp(0.0, TOP) * REACH_PER_UNIT_MILLI / 1000.0
}

/// Nearest ground a weapon can hit `dh` units below it, milli-units.
pub fn dead_ground(spec: &UnitSpec, dh: f64) -> f64 {
    f64::from(spec.min_range_milli) + dh.clamp(0.0, TOP) * f64::from(spec.hill_milli)
}

/// [`dead_ground`] toward this target.
pub(super) fn too_close(terrain: Option<&crate::terrain::TerrainMap>, gun: &Entity, t: &Entity) -> i64 {
    let dh = terrain.filter(|_| is_hill_gun(gun)).map_or(0.0, |m| elevation::height_edge(m, gun, t));
    dead_ground(&gun.spec, dh) as i64
}

/// Share (thousandths) of a shell, rocket or drone that gets through the
/// earth walls round a gun.
pub(super) fn through_earth(t: &Entity, kind: DamageKind) -> i64 {
    if !is_hill_gun(t) || !matches!(kind, DamageKind::Arty | DamageKind::Rocket | DamageKind::Kamikaze) {
        return 1000;
    }
    abilities::unit_def(t).and_then(|d| d["dugin"].as_f64()).map_or(1000, |k| (k * 1000.0).round() as i64)
}

/// What a shell of `gun` does to `t` (thousandths): more to something that
/// stands still well below the observers.
pub(super) fn corrected(terrain: Option<&crate::terrain::TerrainMap>, gun: Option<&Entity>, t: &Entity, tick: u64) -> i64 {
    let (Some(m), Some(gun)) = (terrain, gun.filter(|g| is_hill_gun(g))) else { return 1000 };
    let stands = tick.saturating_sub(t.still_since) >= STANDS * u64::from(TICKS_PER_SECOND);
    let k = ((elevation::height_edge(m, gun, t) - BELOW) / (FULL - BELOW)).clamp(0.0, 1.0);
    if stands { 1000 + (k * STANDING as f64) as i64 } else { 1000 }
}

fn in_battery(gun: &Entity, o: &Entity) -> bool {
    o.id != gun.id
        && o.owner == gun.owner
        && o.catalog_id == gun.catalog_id
        && o.hp > 0
        && o.construction.is_none()
        && distance_sq(gun.x, gun.z, o.x, o.z) <= BATTERY * BATTERY
}

/// Shells of the first salvo after a silence, and the ticks between them.
pub(super) fn opening(gun: &Entity, tick: u64) -> Option<(u16, u32)> {
    if !is_hill_gun(gun) {
        return None;
    }
    let n = abilities::unit_def(gun)?["opening"].as_u64()? as u16;
    let silent = gun.fired_at.is_none_or(|t| tick.saturating_sub(t) >= SILENCE * u64::from(TICKS_PER_SECOND));
    (silent || gun.tac.salvo > 0).then_some((n, TICKS_PER_SECOND * 4 / 5))
}

/// How much longer this shell stays up, for the whole salvo to land at once.
pub(super) fn hang(gun: &Entity, tick: u64) -> u64 {
    opening(gun, tick).map_or(0, |(n, gap)| u64::from(n.saturating_sub(gun.tac.salvo + 1)) * u64::from(gap))
}

/// Ticks to reload: less for each gun of the same battery close by.
pub(super) fn reload(gun: &Entity, all: &BTreeMap<EntityId, Entity>, ticks: u32) -> u32 {
    let mates = abilities::unit_def(gun).and_then(|d| d["mates"].as_u64()).unwrap_or(0);
    if mates == 0 || !is_hill_gun(gun) {
        return ticks;
    }
    let n = all.values().filter(|o| in_battery(gun, o)).count().min(3) as u64;
    (u64::from(ticks) * 100 / (100 + mates * n)) as u32
}

/// What the observers on each rim see, worked out once per gun. Follows from
/// the terrain, so it never tells two games apart.
#[derive(Clone, Debug, Default)]
pub struct Rims {
    revision: u32,
    cells: BTreeMap<EntityId, Vec<usize>>,
}

impl PartialEq for Rims {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for Rims {}

impl Game {
    /// How many of this building a player has, sites included (`max`).
    pub fn owned_count(&self, owner: usize, id: &str) -> u64 {
        self.entities.values().filter(|e| e.owner == owner && e.catalog_id.as_deref() == Some(id)).count() as u64
    }

    /// Targets for the hill guns with nothing to do. Enemy guns first, then
    /// whatever is near; something driving is hard to hit.
    pub(super) fn hill_targets(&self, snapshot: &BTreeMap<EntityId, Entity>, spot: &tactics::Spot) -> Vec<(EntityId, EntityId)> {
        let terrain = self.terrain.as_ref();
        let mut out = Vec::new();
        for e in snapshot.values().filter(|e| {
            is_hill_gun(e) && matches!(e.order, Order::Idle) && e.construction.is_none() && e.emp_ticks == 0 && (self.tick + u64::from(e.id)) % 4 == 0
        }) {
            let team = self.players[e.owner].team;
            let mates: Vec<EntityId> = if abilities::unit_def(e).is_some_and(|d| json_truthy(&d["mates"])) {
                let aim = |o: &Entity| match o.order {
                    Order::Attack { target } => Some(target),
                    _ => None,
                };
                snapshot.values().filter(|o| in_battery(e, o)).filter_map(aim).collect()
            } else {
                Vec::new()
            };
            let near: Vec<(i64, &Entity)> = snapshot
                .values()
                .filter(|t| t.hp > 0 && t.inside.is_none() && self.players[t.owner].team != team && e.spec.can_hit(t))
                .filter(|t| !(t.kind == EntityKind::Building && abilities::unit_def(t).is_some_and(|d| json_truthy(&d["obst"]))))
                .filter_map(|t| {
                    let d2 = distance_sq(e.x, e.z, t.x, t.z);
                    let base = f64::from(e.spec.range_milli) * spot.link_range(e, t) as f64 / 1000.0;
                    let reach = elevation::range_vs(terrain, e, t, base) as i64;
                    if d2 > reach * reach || d2 < too_close(terrain, e, t).pow(2) || !self.sees(team, t) || self.disguised(team, e.x, e.z, t) {
                        return None;
                    }
                    let mut score = isqrt(d2 as u64) as i64;
                    if t.spec.min_range_milli > 0 {
                        score -= 15_000;
                    } else if t.kind == EntityKind::Building && t.spec.damage <= 0 {
                        score += 15_000;
                    } else if t.spec.class != UnitClass::Infantry && t.kind == EntityKind::Unit && t.still_since + 1 >= self.tick {
                        score += 12_000;
                    }
                    if mates.contains(&t.id) {
                        score -= 25_000;
                    }
                    Some((score, t))
                })
                .collect();
            // The thick of a group rather than its edge.
            let blast = i64::from(e.spec.splash_milli).pow(2);
            let crowd = |t: &Entity| near.iter().filter(|(_, o)| o.id != t.id && distance_sq(o.x, o.z, t.x, t.z) <= blast).count().min(5) as i64;
            if let Some((_, t)) = near.iter().map(|(score, t)| (score - crowd(t) * 4_000, t.id)).min() {
                out.push((e.id, t));
            }
        }
        out
    }

    /// Light up what the observers with each hill gun see from the rim.
    pub(super) fn watch_from_rims(&mut self) {
        let Some(m) = self.terrain.as_ref() else { return };
        let rims = &mut self.vision.rims;
        if rims.revision != m.revision {
            rims.revision = m.revision;
            rims.cells.clear();
        }
        let guns: Vec<&Entity> = self.entities.values().filter(|e| is_hill_gun(e) && e.construction.is_none() && e.emp_ticks == 0).collect();
        rims.cells.retain(|id, _| self.entities.contains_key(id));
        let (size, half) = (self.vision.size as i32, self.vision.half_extent_milli);
        for e in guns {
            let team = self.players[e.owner].team;
            let cells = self.vision.rims.cells.entry(e.id).or_insert_with(|| rim_view(m, e, size, half));
            if let Some(v) = self.vision.teams.get_mut(&team) {
                for &k in cells.iter() {
                    v.now[k / 64] |= 1 << (k % 64);
                    v.seen[k / 64] |= 1 << (k % 64);
                }
            }
        }
    }
}

/// Vision cells below the gun and within its reach that its observers have a
/// clear line to.
fn rim_view(m: &crate::terrain::TerrainMap, gun: &Entity, size: i32, half: i32) -> Vec<usize> {
    let cell = vision::VISION_CELL * 1000;
    let base = f64::from(gun.spec.range_milli);
    let level = elevation::ground(m, gun.x, gun.z);
    let far = (base * reach_mult(TOP)) as i32 / cell + 1;
    let at = |v: i32| (v + half).div_euclid(cell);
    let (cx, cz) = (at(gun.x), at(gun.z));
    let mut out = Vec::new();
    for z in (cz - far).max(0)..=(cz + far).min(size - 1) {
        for x in (cx - far).max(0)..=(cx + far).min(size - 1) {
            let (wx, wz) = (x * cell + cell / 2 - half, z * cell + cell / 2 - half);
            let low = elevation::ground(m, wx, wz);
            let reach = base * reach_mult(level - low);
            let d2 = distance_sq(gun.x, gun.z, wx, wz) as f64;
            if level - low >= BELOW && d2 <= reach * reach && open_line(m, (gun.x, gun.z), level + EYES, (wx, wz), low + 1.0) {
                out.push((z * size + x) as usize);
            }
        }
    }
    out
}

fn open_line(m: &crate::terrain::TerrainMap, from: (i32, i32), eyes: f64, to: (i32, i32), foot: f64) -> bool {
    let (dx, dz) = (f64::from(to.0 - from.0), f64::from(to.1 - from.1));
    let n = (exact_hypot(dx, dz) / 2000.0).ceil().max(1.0) as i32;
    (1..n).all(|i| {
        let k = f64::from(i) / f64::from(n);
        let (x, z) = (f64::from(from.0) + dx * k, f64::from(from.1) + dz * k);
        elevation::ground(m, x as i32, z as i32) <= eyes + (foot - eyes) * k + 0.25
    })
}

/// How many hill guns a bot wants, and from when on, seconds. Enemies come up
/// one ramp only now and then: a second gun would stand idle.
const BOT_GUNS: usize = 1;
const BOT_FROM: u64 = 240;

fn milli(p: P) -> (i32, i32) {
    ((p.0 * 1000.0) as i32, (p.1 * 1000.0) as i32)
}

/// The way up a base's hill guns should command: the ramp whoever comes from
/// `foe` has to climb, and 30 units of ground before it.
fn approach(foe: P, gate: &levels::Ramp) -> Vec<P> {
    let (top, foot) = (gate.top(), gate.foot());
    let (dx, dz) = (foe.0 - foot.0, foe.1 - foot.1);
    let n = exact_hypot(dx, dz).max(1.0);
    let ramp = [0.75, 0.5, 0.25].map(|k| (foot.0 + (top.0 - foot.0) * k, foot.1 + (top.1 - foot.1) * k));
    let before = [0.0, 10.0, 20.0, 30.0].map(|k| (foot.0 + dx / n * k, foot.1 + dz / n * k));
    ramp.into_iter().chain(before).collect()
}

impl Game {
    /// How much of `ways` a gun at `at` would hit from above, more for what
    /// its observers see. 0 on level ground.
    fn hill_worth(&self, spec: &UnitSpec, at: (i32, i32), ways: &[P]) -> i64 {
        let Some(m) = self.terrain.as_ref() else { return 0 };
        let up = elevation::ground(m, at.0, at.1);
        let worth = |p: &P| {
            let to = milli(*p);
            let low = elevation::ground(m, to.0, to.1);
            let d = (distance_sq(at.0, at.1, to.0, to.1) as f64).sqrt();
            if up - low < 4.0 || d < dead_ground(spec, up - low) || d > f64::from(spec.range_milli) * reach_mult(up - low) {
                return 0;
            }
            if open_line(m, at, up + EYES, to, low + 1.0) { 3 } else { 1 }
        };
        ways.iter().map(worth).sum()
    }

    /// The hill gun this player would build, if there is room for another.
    fn bot_hill_gun(&self, owner: usize) -> Option<(String, UnitSpec)> {
        if self.tick < BOT_FROM * u64::from(TICKS_PER_SECOND) {
            return None;
        }
        let f = self.players[owner].faction.key();
        let catalog = crate::data::GameCatalog::embedded();
        let lists = |v: &serde_json::Value| v.as_array().is_some_and(|l| l.iter().any(|r| r == "hillgun"));
        if !lists(&catalog.building(&format!("{f}_turret"))?["ups"]) && !lists(&catalog.faction(f)?["builds"]) {
            return None;
        }
        let id = format!("{f}_hillgun");
        let spec = UnitSpec::from_building_catalog(&id)?;
        (self.owned_count(owner, &id) < BOT_GUNS as u64).then_some((id, spec))
    }

    /// Whether the bot should turn this Firebase into a howitzer: it stands
    /// where one commands the way up.
    pub(super) fn bot_hill_gun_here(&self, owner: usize, fb: &Entity, base: P, foe: P, gate: &levels::Ramp) -> bool {
        self.same_level((f64::from(fb.x) / 1000.0, f64::from(fb.z) / 1000.0), base)
            && self.bot_hill_gun(owner).is_some_and(|(_, s)| self.hill_worth(&s, (fb.x, fb.z), &approach(foe, gate)) >= 6)
    }

    /// Puts a hill gun, or the Firebase that becomes one, on the edge of the
    /// bot's own high ground, over the ramp the enemy has to take.
    pub(super) fn bot_hill_guns(&mut self, owner: usize, builder: EntityId, base: P, foe: P, gate: &levels::Ramp) {
        // Looked at every 12 seconds, no two bots at once.
        let turn = self.tick / u64::from(TICKS_PER_SECOND) % 12 == owner as u64 % 12;
        let (true, Some((id, spec))) = (turn, self.bot_hill_gun(owner)) else { return };
        let catalog = crate::data::GameCatalog::embedded();
        let Some(gun) = catalog.building(&id) else { return };
        let up = json_truthy(&gun["up"]);
        let site_id = if up { format!("{}_turret", self.players[owner].faction.key()) } else { id };
        let Some(site) = catalog.building(&site_id) else { return };
        let cost = self.cost_for(owner, site) + if up { self.cost_for(owner, gun) } else { 0 };
        if self.players[owner].credits < cost + 600 || !self.requirements_met(owner, site.get("req")) || (up && !self.requirements_met(owner, gun.get("req"))) {
            return;
        }
        let ways = approach(foe, gate);
        // A Firebase up there already, or a site begun, will do.
        let will_do = |e: &Entity| e.construction.is_some() || up && self.hill_worth(&spec, (e.x, e.z), &ways) >= 6;
        if self.entities.values().any(|e| e.owner == owner && e.catalog_id.as_deref() == Some(site_id.as_str()) && will_do(e)) {
            return;
        }
        let (top, foot) = (gate.top(), milli(gate.foot()));
        let r = site["r"].as_f64().unwrap_or(2.0);
        let mut spots: Vec<(i64, i32, i32)> = Vec::new();
        for (dx, dz) in (-9..=9).flat_map(|dz| (-9..=9).map(move |dx| (f64::from(dx) * 4.0, f64::from(dz) * 4.0))) {
            let p = (top.0 + dx, top.1 + dz);
            let (x, z) = milli(p);
            let (x, z) = (snap_map_coord(x), snap_map_coord(z));
            if !self.same_level(p, base) || !self.off_ramps(p, r) {
                continue;
            }
            let worth = self.hill_worth(&spec, (x, z), &ways);
            if worth >= 6 {
                // What it hits first, then the nearer the ramp the better.
                spots.push((isqrt(distance_sq(x, z, foot.0, foot.1) as u64) as i64 / 100 - worth * 100, x, z));
            }
        }
        spots.sort_unstable();
        let (dx, dz) = (((foe.0 - top.0) * 1000.0) as i64, ((foe.1 - top.1) * 1000.0) as i64);
        let rot = footprint::facing_toward(dx, dz);
        let spot = spots.into_iter().find_map(|(_, x, z)| self.placement_facing(site, x, z, rot).map(|f| (x, z, f)));
        if let Some((x, z, rot)) = spot {
            let _ = self.command(owner, Command::Construct { builders: vec![builder], building_id: site_id, x, z, rot });
        }
    }
}
