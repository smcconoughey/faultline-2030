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
//!   What keeps driving is let go, unless three or more drive together: at a
//!   column it aims ahead, and one that turns while the shells are in the air
//!   gets away.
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
/// How close together a column drives, milli-units.
const COLUMN: i64 = 12_000;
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

fn drives(t: &Entity, tick: u64) -> bool {
    t.kind == EntityKind::Unit && t.still_since + 1 >= tick
}

/// Whether at least two others of its side drive along with `t`.
fn in_column(t: &Entity, all: &Entities, tick: u64) -> bool {
    let along = |o: &&Entity| o.id != t.id && o.owner == t.owner && o.hp > 0 && drives(o, tick) && distance_sq(o.x, o.z, t.x, t.z) <= COLUMN * COLUMN;
    all.values().filter(along).take(2).count() == 2
}

/// Where a shell aimed at `at` has to go to meet a column when it lands.
pub(super) fn ahead(gun: &Entity, t: &Entity, all: &Entities, at: (i32, i32), tick: u64, lands: u64) -> (i32, i32) {
    if !is_hill_gun(gun) || !drives(t, tick) || !in_column(t, all, tick) {
        return at;
    }
    // `rounds::aim` has led it by 0.6 s.
    let way = i64::from(t.spec.speed_milli) * (lands - tick) as i64 / i64::from(TICKS_PER_SECOND) - i64::from(t.spec.speed_milli) * 6 / 10;
    let on = |v: i32, f: i16| v + (i64::from(f) * way / 1000) as i32;
    (on(at.0, t.tac.face.0), on(at.1, t.tac.face.1))
}

/// How much longer this shell stays up, for the whole salvo to land at once.
pub(super) fn hang(gun: &Entity, tick: u64) -> u64 {
    opening(gun, tick).map_or(0, |(n, gap)| u64::from(n.saturating_sub(gun.tac.salvo + 1)) * u64::from(gap))
}

/// Ticks to reload: less for each gun of the same battery close by.
pub(super) fn reload(gun: &Entity, all: &Entities, ticks: u32) -> u32 {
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
    shape: u32,
    /// By gun, with the reach it was worked out for.
    cells: BTreeMap<EntityId, (i32, Vec<usize>)>,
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

    /// What each hill gun should fire at now, `None` to cease fire. Troops
    /// that capture or fight first, because they stand; then howitzers and
    /// launchers in position, anything else that stands, defenses, buildings,
    /// and columns last. A gun leaves a target it picked itself for a better one.
    pub(super) fn hill_targets(&self, snapshot: &Entities, spot: &tactics::Spot) -> Vec<(EntityId, Option<EntityId>)> {
        let terrain = self.terrain.as_ref();
        let tick = self.tick;
        let lately = |t: Option<u64>| t.is_some_and(|f| tick.saturating_sub(f) < STANDS * u64::from(TICKS_PER_SECOND));
        let rank = |t: &Entity| {
            if drives(t, tick) {
                return in_column(t, snapshot, tick).then_some(5);
            }
            Some(match t.kind {
                EntityKind::Unit if lately(t.fired_at) || matches!(t.order, Order::Capture { .. }) => 0,
                _ if t.spec.min_range_milli > 0 => 1,
                EntityKind::Unit => 2,
                _ if t.spec.damage > 0 => 3,
                _ => 4,
            })
        };
        let mut out = Vec::new();
        for e in snapshot.values().filter(|e| is_hill_gun(e) && e.construction.is_none() && e.emp_ticks == 0 && (tick + u64::from(e.id)) % 4 == 0) {
            let now = match e.order {
                Order::Idle => None,
                // An attack you ordered stands, and a salvo is fired to the end.
                Order::Attack { target } if e.resume == Some(Order::Idle) && e.tac.salvo == 0 => Some(target),
                _ => continue,
            };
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
            let near: Vec<(i32, i64, &Entity)> = snapshot
                .values()
                .filter(|t| distance_sq(e.x, e.z, t.x, t.z) as f64 <= (f64::from(e.spec.range_milli) * tactics::MOST_LINK * elevation::MOST_REACH).powi(2))
                .filter(|t| t.hp > 0 && t.inside.is_none() && self.players[t.owner].team != team && e.spec.can_hit(t))
                .filter(|t| !(t.kind == EntityKind::Building && abilities::unit_def(t).is_some_and(|d| json_truthy(&d["obst"]))))
                .filter_map(|t| {
                    let d2 = distance_sq(e.x, e.z, t.x, t.z);
                    let base = f64::from(e.spec.range_milli) * spot.link_range(e, t) as f64 / 1000.0;
                    let reach = elevation::range_vs(terrain, e, t, base) as i64;
                    if d2 > reach * reach || d2 < too_close(terrain, e, t).pow(2) || !self.sees(team, t) || self.disguised(team, e.x, e.z, t) {
                        return None;
                    }
                    let help = if mates.contains(&t.id) { 25_000 } else { 0 };
                    Some((rank(t)?, isqrt(d2 as u64) as i64 - help, t))
                })
                .collect();
            // The thick of a group rather than its edge.
            let blast = i64::from(e.spec.splash_milli).pow(2);
            let crowd = |t: &Entity| near.iter().filter(|(_, _, o)| o.id != t.id && distance_sq(o.x, o.z, t.x, t.z) <= blast).count().min(5) as i64;
            let best = near.iter().map(|(rank, d, t)| (*rank, d - crowd(t) * 4_000, t.id)).min();
            let kept = now.and_then(|id| near.iter().find(|n| n.2.id == id)).map(|n| n.0);
            if kept.is_some_and(|k| best.is_some_and(|b| k <= b.0)) || now.is_none() && best.is_none() {
                continue;
            }
            out.push((e.id, best.map(|b| b.2)));
        }
        out
    }

    /// Light up what the observers with each hill gun see from the rim, `left`
    /// hundredths of their reach by the hour and the weather.
    pub(super) fn watch_from_rims(&mut self, left: i64) {
        let Some(m) = self.terrain.as_ref() else { return };
        let rims = &mut self.vision.rims;
        if rims.shape != m.shape {
            rims.shape = m.shape;
            rims.cells.clear();
        }
        let guns: Vec<&Entity> = self.entities.values().filter(|e| is_hill_gun(e) && e.construction.is_none() && e.emp_ticks == 0).collect();
        rims.cells.retain(|id, _| self.entities.contains_key(id));
        let (size, half) = (self.vision.size as i32, self.vision.half_extent_milli);
        for e in guns {
            let team = self.players[e.owner].team;
            let seen = self.vision.rims.cells.entry(e.id).or_default();
            if seen.0 != e.spec.range_milli {
                *seen = (e.spec.range_milli, rim_view(m, e, size, half));
            }
            if let Some(v) = self.vision.teams.get_mut(&team) {
                for &k in &seen.1 {
                    if left < 100 {
                        let mid = |c: usize| c as i32 * vision::VISION_CELL * 1000 + vision::VISION_CELL * 500 - half;
                        let far = i64::from(e.spec.range_milli) * left / 100;
                        if distance_sq(e.x, e.z, mid(k % size as usize), mid(k / size as usize)) > far * far {
                            continue;
                        }
                    }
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

/// How many hill guns a bot wants, and from when on, seconds.
const BOT_GUNS: usize = 1;
const BOT_FROM: u64 = 240;
/// The share of its reach at which a gun should have what it commands.
const BAND: (f64, f64) = (0.4, 0.9);
/// Enemies a bot wants to see halted below its own base before it spends the
/// money: hardly anybody ever stops there. Out on the map it goes by the sites.
const BOT_FOES: usize = 3;
/// How near nobody may be when it digs in, milli-units.
const CLEAR: i64 = 30_000;

fn milli(p: P) -> (i32, i32) {
    ((p.0 * 1000.0) as i32, (p.1 * 1000.0) as i32)
}

impl Game {
    /// Where troops halt, capture and fight, and how often: sites and pads,
    /// the feet of the ramps, both ends of every bridge.
    fn hot_spots(&self) -> Vec<((i32, i32), i64)> {
        let mut out: Vec<_> = self.objectives.iter().map(|o| ((o.x, o.z), 3)).collect();
        out.extend(self.ramps().iter().map(|r| (milli(r.foot()), 2)));
        if let Some(m) = self.terrain.as_ref() {
            for b in &self.bridges {
                let deck = || b.cells.iter().map(|&c| m.cell_center((c as usize % m.n) as i32, (c as usize / m.n) as i32));
                let far = |p: (i32, i32)| deck().max_by_key(|q| (distance_sq(p.0, p.1, q.0, q.1), *q)).unwrap_or(b.at);
                let one = far(b.at);
                out.extend([(one, 2), (far(one), 2)]);
            }
        }
        out
    }

    /// Enemy ground units this player's side sees now, and whether they stand.
    fn foes_in_sight(&self, owner: usize) -> Vec<((i32, i32), bool)> {
        let team = self.players[owner].team;
        let foe = |e: &&Entity| e.kind == EntityKind::Unit && e.hp > 0 && e.inside.is_none() && !airborne(e) && self.players[e.owner].team != team;
        let stands = |e: &Entity| self.tick.saturating_sub(e.still_since) >= STANDS * u64::from(TICKS_PER_SECOND);
        self.entities.values().filter(foe).filter(|e| self.sees(team, e)).map(|e| ((e.x, e.z), stands(e))).collect()
    }

    /// What a gun at `at` would command from above, in the middle of its
    /// reach: the hot spots, more for those its observers see, and at home the
    /// enemies who halt there. `out`: the cliff edges the bot's squads hold
    /// out on the map. 0 for a place to leave alone.
    fn hill_worth(&self, spec: &UnitSpec, at: (i32, i32), base: P, out: &[P], hot: &[((i32, i32), i64)], foes: &[((i32, i32), bool)]) -> i64 {
        let Some(m) = self.terrain.as_ref() else { return 0 };
        let p = (f64::from(at.0) / 1000.0, f64::from(at.1) / 1000.0);
        let held = out.iter().any(|&q| (p.0 - q.0).abs().max((p.1 - q.1).abs()) < 20.0 && self.same_level(p, q));
        if !held && !self.same_level(p, base) || foes.iter().any(|f| distance_sq(at.0, at.1, f.0.0, f.0.1) < CLEAR * CLEAR) {
            return 0;
        }
        let up = elevation::ground(m, at.0, at.1);
        let base = f64::from(spec.range_milli);
        let commands = |to: (i32, i32)| {
            let d = (distance_sq(at.0, at.1, to.0, to.1) as f64).sqrt();
            let dh = up - elevation::ground(m, to.0, to.1);
            let k = d / (base * reach_mult(dh));
            dh >= 4.0 && k >= BAND.0 && k <= BAND.1 && d > dead_ground(spec, dh)
        };
        let below = foes.iter().filter(|f| f.1 && commands(f.0)).count();
        if !held && below < BOT_FOES {
            return 0;
        }
        let (mut worth, mut sees) = (below.min(8) as i64 * 4, false);
        for &(to, k) in hot.iter().filter(|h| commands(h.0)) {
            let open = open_line(m, at, up + EYES, to, elevation::ground(m, to.0, to.1) + 1.0);
            sees |= open;
            worth += if open { k * 3 } else { k };
        }
        if sees { worth } else { 0 }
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

    /// Whether the bot should turn this Firebase into a howitzer.
    pub(super) fn bot_hill_gun_here(&self, owner: usize, a: &BotMemory, fb: &Entity, base: P) -> bool {
        let worth = |s: &UnitSpec| self.hill_worth(s, (fb.x, fb.z), base, &held_edges(a), &self.hot_spots(), &self.foes_in_sight(owner));
        self.bot_hill_gun(owner).is_some_and(|(_, s)| worth(&s) > 0)
    }

    /// Puts a hill gun, or the Firebase that becomes one, behind a cliff edge
    /// the bot holds over a site, or on its own height over a siege. Nowhere,
    /// if there is neither.
    pub(super) fn bot_hill_guns(&mut self, owner: usize, a: &BotMemory, builder: EntityId, base: P, foe: P) {
        // Looked at every 12 seconds, no two bots at once.
        let turn = self.tick / u64::from(TICKS_PER_SECOND) % 12 == owner as u64 % 12;
        let (true, Some((id, spec))) = (turn && !self.ramps().is_empty(), self.bot_hill_gun(owner)) else { return };
        let catalog = crate::data::GameCatalog::embedded();
        let Some(gun) = catalog.building(&id) else { return };
        let up = json_truthy(&gun["up"]);
        let site_id = if up { format!("{}_turret", self.players[owner].faction.key()) } else { id };
        let Some(site) = catalog.building(&site_id) else { return };
        let cost = self.cost_for(owner, site) + if up { self.cost_for(owner, gun) } else { 0 };
        if self.players[owner].credits < cost + 600 + a.saving || !self.requirements_met(owner, site.get("req")) || (up && !self.requirements_met(owner, gun.get("req"))) {
            return;
        }
        let (hot, foes, out) = (self.hot_spots(), self.foes_in_sight(owner), held_edges(a));
        let siege = foes.iter().filter(|f| f.1).count() >= BOT_FOES;
        // A site begun will do, and so will a Firebase out there already.
        let will_do = |e: &Entity| e.construction.is_some() || up && self.hill_worth(&spec, (e.x, e.z), base, &out, &hot, &foes) > 0;
        if !siege && out.is_empty() || self.entities.values().any(|e| e.owner == owner && e.catalog_id.as_deref() == Some(site_id.as_str()) && will_do(e)) {
            return;
        }
        let r = site["r"].as_f64().unwrap_or(2.0);
        let home = milli(base);
        let grid = |c: P, n: i32| (-n..=n).flat_map(move |k| (-n..=n).map(move |i| (c.0 + f64::from(i) * 6.0, c.1 + f64::from(k) * 6.0)));
        let mut spots: Vec<(i64, i32, i32)> = Vec::new();
        for p in grid(base, if siege { 14 } else { -1 }).chain(out.iter().flat_map(|q| grid(*q, 3))) {
            let (x, z) = milli(p);
            let (x, z) = (snap_map_coord(x), snap_map_coord(z));
            let worth = if self.off_ramps(p, r) { self.hill_worth(&spec, (x, z), base, &out, &hot, &foes) } else { 0 };
            if worth > 0 {
                // What it commands first, then the nearer to home the better.
                spots.push((isqrt(distance_sq(x, z, home.0, home.1) as u64) as i64 / 100 - worth * 100, x, z));
            }
        }
        spots.sort_unstable();
        let (dx, dz) = (((foe.0 - base.0) * 1000.0) as i64, ((foe.1 - base.1) * 1000.0) as i64);
        let rot = footprint::facing_toward(dx, dz);
        let spot = spots.into_iter().find_map(|(_, x, z)| self.placement_facing(site, x, z, rot).map(|f| (x, z, f)));
        if let Some((x, z, rot)) = spot {
            let _ = self.command(owner, Command::Construct { builders: vec![builder], building_id: site_id, x, z, rot });
        }
    }
}

/// Cliff edges out on the map where the bot has a squad.
fn held_edges(a: &BotMemory) -> Vec<P> {
    let list = a.perches.iter().flatten().enumerate();
    list.filter(|(i, p)| !p.home && a.posts.values().any(|q| q.0 == *i)).map(|(_, p)| p.at).collect()
}
