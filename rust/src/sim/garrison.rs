//! Transports, garrisons and tunnels from `src/sim.js`
//! ("transports, garrisons, tunnels"):
//!
//! - riders (`ride`): infantry hop into a Humvee, BTR or Technical and fire
//!   from it;
//! - garrisons (`gar`): armed infantry and medics man bunkers, pillboxes and
//!   towers, with 25% more range (35% from a tower);
//! - transports (`carry`): the Valor lifts infantry and small vehicles (a
//!   vehicle takes its riders' seats too); nobody fires from inside, except
//!   that the first `doors` riflemen aboard sit at the open doors, half on
//!   either side, and shoot in flight;
//! - ropes (`ropes`): passengers slide down one after the other while the
//!   helicopter hangs still;
//! - workings (`gar` with `work`): any infantry go down the Korean mine
//!   and earn there; nobody fires from it, and if it falls they are buried;
//! - tunnels (`net`): every Ashfall tunnel opens onto one shared network per
//!   player; units inside heal 3% a second and die if the last tunnel falls.
//!
//! When a building or a rider vehicle is destroyed the people inside get out
//! with 60% of their health; inside an aircraft (or a vehicle carried by
//! one) they die with it.
//!
//! Civilian buildings (`civ_*`, see `civ.rs`) can be entered while empty
//! or held by the same player.
use super::*;
use crate::terrain::Foot;

/// `inside` value for units in their owner's tunnel network. Entity ids
/// start at 1, so 0 never names a real carrier.
pub const TUNNEL_NETWORK: EntityId = 0;

fn def(e: &Entity) -> Option<&'static serde_json::Value> {
    abilities::unit_def(e)
}

fn num(d: Option<&'static serde_json::Value>, key: &'static str) -> i32 {
    d.and_then(|d| d.look(key).as_f64()).unwrap_or(0.0) as i32
}

fn is_inf(d: &serde_json::Value) -> bool {
    d["armor"] == "inf"
}

fn tagged(d: &serde_json::Value, tag: &str) -> bool {
    d["tags"]
        .as_array()
        .is_some_and(|a| a.iter().any(|v| v == tag))
}

/// Seats a unit takes in a transport (JS `slotsOf`).
fn slots(d: &serde_json::Value) -> i32 {
    if is_inf(d) {
        1
    } else if !json_truthy(&d["fly"])
        && tagged(d, "veh")
        && d["armor"] != "heavy"
        && d["r"].as_f64().unwrap_or(9.0) <= 1.5
    {
        3
    } else {
        0
    }
}

/// Seats a unit takes on a landing craft's deck: any ground vehicle fits.
fn deck_slots(d: &'static serde_json::Value) -> i32 {
    let n = slots(d);
    if n > 0 {
        n
    } else if !json_truthy(&d["fly"]) && !naval::def_is_naval(d) && tagged(d, "veh") {
        6
    } else {
        0
    }
}

fn seat_cost(carrier: Option<&serde_json::Value>, d: &'static serde_json::Value) -> i32 {
    if carrier.is_some_and(|c| json_truthy(&c["deck"])) {
        deck_slots(d)
    } else {
        slots(d)
    }
}

/// Seats `u` takes in `c`, with whoever rides in it.
pub(super) fn seats_for(u: &Entity, c: &Entity) -> i32 {
    def(u).map_or(0, |d| seat_cost(def(c), d))
}

/// Whether the entity can hold units at all.
pub(crate) fn is_carrier(e: &Entity) -> bool {
    let d = def(e);
    num(d, "net") > 0 || num(d, "gar") > 0 || num(d, "ride") > 0 || num(d, "carry") > 0
}

fn capacity(c: &Entity) -> i32 {
    let d = def(c);
    let net = num(d, "net");
    if net > 0 {
        return net;
    }
    let gar = num(d, "gar");
    if gar > 0 {
        return gar;
    }
    let ride = num(d, "ride");
    if ride > 0 {
        ride
    } else {
        num(d, "carry")
    }
}

/// The `inside` value of units in this carrier.
pub(crate) fn key(c: &Entity) -> EntityId {
    if num(def(c), "net") > 0 {
        TUNNEL_NETWORK
    } else {
        c.id
    }
}

impl Game {
    /// Units inside `carrier`, in id order.
    pub fn occupants(&self, carrier: &Entity) -> Vec<EntityId> {
        let k = key(carrier);
        self.entities
            .values()
            .filter(|u| u.inside == Some(k) && u.owner == carrier.owner)
            .map(|u| u.id)
            .collect()
    }

    /// Seats taken in a carrier (JS `usedIn`).
    pub fn seats_used(&self, carrier: &Entity) -> i32 {
        let net = num(def(carrier), "net") > 0;
        let ride = num(def(carrier), "ride") > 0;
        let k = key(carrier);
        let mut n = 0;
        for u in self.entities.values() {
            if u.inside != Some(k) || u.owner != carrier.owner {
                continue;
            }
            let Some(d) = def(u) else { continue };
            n += if net && !is_inf(d) { 2 } else { seat_cost(def(carrier), d) };
            if num(Some(d), "ride") > 0 && !ride {
                n += self.seats_used(u);
            }
        }
        n
    }

    /// Seats a carrier has in all.
    pub fn seats(&self, carrier: &Entity) -> i32 {
        capacity(carrier)
    }

    /// Whether unit `e` may get into `c` now (JS `canEnter`).
    pub fn can_enter(&self, e: &Entity, c: &Entity) -> bool {
        if c.inside.is_some()
            || c.owner != e.owner
            || c.id == e.id
            || e.kind != EntityKind::Unit
            || e.inside.is_some()
            || (c.kind == EntityKind::Building && c.construction.is_some())
            // A night raid's Little Birds leave the map without anybody.
            || self.raids.iter().any(|r| r.birds.contains(&c.id))
        {
            return false;
        }
        let (Some(d), cd) = (def(e), def(c)) else {
            return false;
        };
        if json_truthy(&d["fly"]) || naval::def_is_naval(d) {
            return false;
        }
        let need = if num(cd, "net") > 0 {
            if is_inf(d) {
                1
            } else if d["armor"] != "heavy"
                && d["r"].as_f64().unwrap_or(9.0) <= 1.8
                && d.get("role").is_none_or(|r| r.is_null())
            {
                2
            } else {
                0
            }
        } else if num(cd, "gar") > 0 {
            i32::from(is_inf(d) && (num(cd, "work") > 0 || d["w"].is_object() || d["heal"].is_object()))
        } else if num(cd, "ride") > 0 || num(cd, "ropes") > 0 {
            // No vehicle goes down a rope.
            i32::from(is_inf(d))
        } else if num(cd, "carry") > 0 {
            seat_cost(cd, d)
                + if num(Some(d), "ride") > 0 {
                    self.seats_used(e)
                } else {
                    0
                }
        } else {
            0
        };
        need > 0 && self.seats_used(c) + need <= capacity(c)
    }

    /// Who gets into `c` when nobody is named: soldiers with nothing to do
    /// within `reach`, those who can shoot from its doors first, then the
    /// nearest. Seats of people already on their way in stay theirs, and only
    /// those that are `ok` count.
    pub fn men_for(&self, c: &Entity, reach: i32, ok: impl Fn(&Entity) -> bool) -> Vec<EntityId> {
        let coming = self.entities.values().filter(|u| u.owner == c.owner && u.order == (Order::Enter { target: c.id })).count() as i32;
        let free = (capacity(c) - self.seats_used(c) - coming).max(0) as usize;
        let mut men: Vec<(bool, i64, EntityId)> = self
            .entities
            .values()
            .filter(|u| u.owner == c.owner && u.kind == EntityKind::Unit && u.hp > 0 && u.order == Order::Idle && u.mission.is_none() && !u.tac.raid)
            .filter(|u| distance_sq(u.x, u.z, c.x, c.z) <= i64::from(reach) * i64::from(reach) && ok(u))
            .filter(|u| def(u).is_some_and(|d| is_inf(d) && d["role"] != "builder") && self.can_enter(u, c))
            .map(|u| (u.spec.damage_kind != DamageKind::Bullet || u.spec.damage <= 0, distance_sq(u.x, u.z, c.x, c.z), u.id))
            .collect();
        men.sort_unstable();
        men.into_iter().take(free).map(|m| m.2).collect()
    }

    pub(crate) fn order_enter(
        &mut self,
        owner: usize,
        ids: &[EntityId],
        target: EntityId,
    ) -> Result<(), GameError> {
        if ids.is_empty() || ids.len() > MAX_ORDER_IDS {
            return Err(GameError::InvalidCommand);
        }
        let vacant = self.civ_vacant(target).map(|v| {
            let mut v = v.clone();
            v.owner = owner;
            v
        });
        let c = match vacant.as_ref() {
            Some(v) => v,
            None => self.entities.get(&target).ok_or(GameError::EntityNotFound)?,
        };
        if c.owner != owner {
            return Err(GameError::Unauthorized);
        }
        if !is_carrier(c) || (c.kind == EntityKind::Building && c.construction.is_some()) {
            return Err(GameError::InvalidCommand);
        }
        let mut any = Vec::new();
        for id in ids {
            let e = self.entities.get(id).ok_or(GameError::EntityNotFound)?;
            if e.owner != owner {
                return Err(GameError::Unauthorized);
            }
            if self.can_enter(e, c) {
                any.push(*id);
            }
        }
        if any.is_empty() {
            return Err(GameError::InvalidCommand);
        }
        for id in any {
            let target = self.way_in(id, target);
            let e = self.entities.get_mut(&id).expect("validated");
            e.order = Order::Enter { target };
            e.resume = None;
            e.leash = None;
            e.path.clear();
            e.path_index = 0;
            e.path_target = None;
            e.path_retry = 0;
        }
        Ok(())
    }

    pub(crate) fn unload(
        &mut self,
        owner: usize,
        carrier: EntityId,
        one: Option<EntityId>,
    ) -> Result<(), GameError> {
        let c = self
            .entities
            .get(&carrier)
            .ok_or(GameError::EntityNotFound)?;
        if c.owner != owner {
            return Err(GameError::Unauthorized);
        }
        if !is_carrier(c) || c.inside.is_some() {
            return Err(GameError::InvalidCommand);
        }
        let (mut cx, mut cz) = (c.x, c.z);
        let mut r = (def(c).and_then(|d| d["r"].as_f64()).unwrap_or(2.0) * 1000.0) as i32;
        let landing = naval::is_naval(c);
        if landing {
            // A landing craft lowers its ramp onto the beach beside it.
            let Some(beach) = self.beach_near(cx, cz) else {
                return Err(GameError::InvalidCommand);
            };
            (cx, cz) = beach;
            r = -1000;
        }
        let out: Vec<EntityId> = self
            .occupants(c)
            .into_iter()
            .filter(|id| one.is_none_or(|o| o == *id))
            .collect();
        if out.is_empty() {
            return Err(GameError::InvalidCommand);
        }
        // Over open water only swimmers get off, the others at the nearest shore.
        let out = match self.shore_for(c, &out) {
            Some((x, z)) => {
                let c = self.entities.get_mut(&carrier).expect("checked");
                c.tac.ashore = Some((x, z, one));
                c.order = Order::Move { x, z };
                c.resume = None;
                out.into_iter().filter(|id| commandos::foot_of(&self.entities[id]) == Foot::Fins).collect()
            }
            None => out,
        };
        let c = &self.entities[&carrier];
        if airborne(c) && num(def(c), "ropes") > 0 {
            let first = c.tac.hover_until.max(self.tick + 1);
            let mut n = 0;
            for id in out {
                let u = self.entities.get_mut(&id).expect("aboard");
                if u.tac.rope_at == 0 {
                    u.tac.rope_at = first + n * ROPE_GAP;
                    n += 1;
                }
            }
            if n > 0 {
                self.entities.get_mut(&carrier).expect("checked").tac.hover_until = first + n * ROPE_GAP;
            }
            return Ok(());
        }
        for (i, id) in out.into_iter().enumerate() {
            let (dx, dz) = RING[i % RING.len()];
            let reach = r + 2000 + (i / RING.len()) as i32 * 1000;
            self.place_out(id, cx + dx * reach / 1000, cz + dz * reach / 1000, false);
            if landing && self.smart(owner) {
                // Robots get to work on the beach they were put on.
                let doc = self.entities[&id].catalog_id.as_deref().and_then(|u| self.first_doc(owner, u));
                if let Some(e) = self.entities.get_mut(&id).filter(|e| e.mission.is_none()) {
                    e.mission = doc.and_then(|d| autonomy::mission(if d == "fleet" { "hold" } else { d }, (e.x, e.z)));
                }
            }
            self.events.push(GameEvent::Exited { id, carrier });
        }
        Ok(())
    }

    /// Dry ground within a ramp's reach of a boat at (x, z).
    pub(crate) fn beach_near(&self, x: i32, z: i32) -> Option<(i32, i32)> {
        let t = self.terrain.as_ref()?;
        let (cx, cz) = t.world_cell(x, z);
        let (bx, bz) = t.nearest_walkable(cx, cz, false, naval::RAMP_CELLS)?;
        (!t.bridge_cell(bx, bz)).then(|| t.cell_center(bx, bz))
    }

    /// The nearest ground for `out` to stand on when their helicopter hangs over
    /// open water; `None` when they can get off where it is.
    fn shore_for(&self, c: &Entity, out: &[EntityId]) -> Option<(i32, i32)> {
        let t = self.terrain.as_ref().filter(|_| airborne(c))?;
        let foot = out.iter().filter_map(|id| self.entities.get(id)).map(commandos::foot_of).filter(|&f| f != Foot::Fins).min_by_key(|&f| f == Foot::Boots)?;
        let (cx, cz) = t.world_cell(c.x, c.z);
        if !t.water_cell(cx, cz) || t.nearest_walkable(cx, cz, foot, 2).is_some() {
            return None;
        }
        t.nearest_walkable(cx, cz, foot, t.n as i32).map(|(x, z)| t.cell_center(x, z))
    }

    /// Send loaded helicopters with ropes to (x, z), to let everyone down there.
    pub(crate) fn unload_at(&mut self, owner: usize, ids: &[EntityId], x: i32, z: i32) -> Result<(), GameError> {
        let h = self.half_extent_milli;
        let (x, z) = (x.clamp(-h, h), z.clamp(-h, h));
        let going: Vec<EntityId> = ids
            .iter()
            .copied()
            .filter(|id| self.entities.get(id).is_some_and(|c| c.owner == owner && airborne(c) && num(def(c), "ropes") > 0 && !self.occupants(c).is_empty()))
            .filter(|&id| !self.raids.iter().any(|r| r.chinook == Some(id)))
            .collect();
        if going.is_empty() {
            return Err(GameError::InvalidCommand);
        }
        for id in going {
            let c = self.entities.get_mut(&id).expect("listed");
            c.tac.ashore = Some((x, z, None));
            c.order = Order::Move { x, z };
            c.resume = None;
        }
        Ok(())
    }

    /// Helicopters on their way to a place or a shore with people to let out there. Any
    /// other order calls it off.
    pub(crate) fn land_ashore(&mut self) {
        let due: Vec<(EntityId, usize, bool, Option<EntityId>)> = self
            .entities
            .values()
            .filter_map(|e| {
                let (x, z, one) = e.tac.ashore?;
                let there = distance_sq(e.x, e.z, x, z) < 2500 * 2500;
                let coming = matches!(e.order, Order::Move { x: mx, z: mz } if (mx, mz) == (x, z));
                (there || !coming).then_some((e.id, e.owner, there, one))
            })
            .collect();
        for (id, owner, there, one) in due {
            let e = self.entities.get_mut(&id).expect("listed");
            e.tac.ashore = None;
            if there {
                e.order = Order::Idle;
                self.unload(owner, id, one).ok();
            }
        }
    }

    /// Put a unit back on the map at the nearest free cell to (x, z) (JS
    /// `placeOut`); `hurt` costs it 40% of its health.
    pub(super) fn place_out(&mut self, id: EntityId, x: i32, z: i32, hurt: bool) {
        let foot = self.entities.get(&id).map_or(Foot::Wheels, commandos::foot_of);
        let h = self.half_extent_milli;
        let (mut x, mut z) = (x.clamp(-h, h), z.clamp(-h, h));
        if let Some(t) = self.terrain.as_ref() {
            let grid = BuildingGrid::new(Some(t), &self.entities);
            let need = self.entities.get(&id).map_or(500, super::path_clearance);
            let (cx, cz) = t.world_cell(x, z);
            let mut best: Option<(i64, i32, i32)> = None;
            for rr in 0..=12_i32 {
                for oz in -rr..=rr {
                    for ox in -rr..=rr {
                        if ox.abs().max(oz.abs()) != rr {
                            continue;
                        }
                        let (gx, gz) = (cx + ox, cz + oz);
                        if gx < 0 || gz < 0 || gx >= t.n as i32 || gz >= t.n as i32 {
                            continue;
                        }
                        if !walkable_with_buildings(t, &grid, need, gx, gz, foot) {
                            continue;
                        }
                        let (wx, wz) = t.cell_center(gx, gz);
                        let d = distance_sq(wx, wz, x, z);
                        if best.is_none_or(|(bd, _, _)| d < bd) {
                            best = Some((d, wx, wz));
                        }
                    }
                }
                if best.is_some() {
                    break;
                }
            }
            if let Some((_, wx, wz)) = best {
                x = wx;
                z = wz;
            }
        }
        if let Some(u) = self.entities.get_mut(&id) {
            u.x = x;
            u.z = z;
            u.inside = None;
            u.fire_from = 0;
            u.tac.door = 0;
            u.tac.rope_at = 0;
            u.tac.swimming = false;
            u.order = Order::Idle;
            u.resume = None;
            u.leash = None;
            u.path.clear();
            u.path_index = 0;
            u.path_target = None;
            u.still_since = self.tick;
            if hurt {
                u.hp = (u.hp * 6 / 10).max(1);
            }
        }
    }

    /// Units whose enter order brought them to their carrier this tick.
    pub(crate) fn board(&mut self, arrivals: Vec<(EntityId, EntityId)>) {
        for (id, target) in arrivals {
            // First in claims an empty civilian building.
            if let (Some(e), Some(v)) = (self.entities.get(&id), self.civ_vacant(target)) {
                let mut v = v.clone();
                v.owner = e.owner;
                if self.can_enter(e, &v) {
                    let owner = e.owner;
                    self.occupy_civ(target, owner);
                }
            }
            let (Some(e), Some(c)) = (self.entities.get(&id), self.entities.get(&target)) else {
                if let Some(e) = self.entities.get_mut(&id) {
                    e.order = Order::Idle;
                }
                continue;
            };
            if !self.can_enter(e, c) {
                if let Some(e) = self.entities.get_mut(&id) {
                    e.order = Order::Idle;
                }
                continue;
            }
            let cd = def(c);
            let fire_from = if super::civ::is_civ(c) {
                if num(cd, "tall") > 0 {
                    1300
                } else {
                    1100
                }
            } else if num(cd, "work") > 0 {
                0
            } else if num(cd, "gar") > 0 {
                if num(cd, "tall") > 0 {
                    1350
                } else {
                    1250
                }
            } else if num(cd, "ride") > 0 {
                1000
            } else {
                0
            };
            let (k, x, z) = (key(c), c.x, c.z);
            let e = self.entities.get_mut(&id).expect("checked");
            e.inside = Some(k);
            e.fire_from = fire_from;
            e.x = x;
            e.z = z;
            e.order = Order::Idle;
            e.resume = None;
            e.leash = None;
            e.path.clear();
            e.path_target = None;
            self.events.push(GameEvent::Entered {
                id,
                carrier: target,
            });
        }
    }

    /// Keep everyone inside at their carrier's position, some of them at its
    /// doors, and mend units in tunnels.
    pub(crate) fn update_occupants(&mut self) {
        let heal = self.tick % u64::from(TICKS_PER_SECOND) == 0;
        let mut taken: BTreeMap<EntityId, i32> = BTreeMap::new();
        let mut laden: BTreeSet<EntityId> = BTreeSet::new();
        let mut roping = Vec::new();
        let positions: Vec<(EntityId, i32, i32, Option<u8>)> = self
            .entities
            .values()
            .filter_map(|u| {
                let c = u.inside?;
                if c == TUNNEL_NETWORK {
                    return None;
                }
                let c = self.entities.get(&c)?;
                if u.tac.rope_at > 0 && self.tick >= u.tac.rope_at {
                    let (x, z) = autoload::way_out(c, u.id);
                    roping.push((u.id, c.id, x, z));
                }
                if num(def(c), "benches") > 0 {
                    laden.insert(c.id);
                }
                let doors = num(def(c), "doors");
                let door = (doors > 0).then(|| {
                    // Rocket teams stay in: the backblast would fill the cabin.
                    let n = taken.entry(c.id).or_default();
                    if *n >= doors || u.spec.damage_kind != DamageKind::Bullet || u.spec.damage <= 0 || !airborne(c) {
                        return 0;
                    }
                    *n += 1;
                    1 + (*n % 2) as u8
                });
                Some((u.id, c.x, c.z, door))
            })
            .collect();
        for u in self.entities.values_mut().filter(|u| u.tac.laden || laden.contains(&u.id)) {
            u.tac.laden = laden.contains(&u.id);
        }
        for (id, x, z, door) in positions {
            let u = self.entities.get_mut(&id).expect("listed");
            u.x = x;
            u.z = z;
            if let Some(door) = door {
                u.tac.door = door;
                u.fire_from = if door > 0 { 1000 } else { 0 };
            }
        }
        for (i, (id, carrier, x, z)) in roping.into_iter().enumerate() {
            let (dx, dz) = RING[(id as usize + i) % RING.len()];
            self.place_out(id, x + dx, z + dz, false);
            self.events.push(GameEvent::Exited { id, carrier });
        }
        if heal {
            // Nobody stays inside a carrier that is gone or changed hands.
            let stranded: Vec<(EntityId, i32, i32)> = self
                .entities
                .values()
                .filter(|u| {
                    let Some(c) = u.inside else { return false };
                    if c == TUNNEL_NETWORK {
                        !self.entities.values().any(|t| {
                            t.owner == u.owner && t.construction.is_none() && t.kind == EntityKind::Building && key(t) == TUNNEL_NETWORK
                        })
                    } else {
                        self.entities.get(&c).is_none_or(|c| c.owner != u.owner)
                    }
                })
                .map(|u| (u.id, u.x, u.z))
                .collect();
            for (id, x, z) in stranded {
                self.place_out(id, x, z, false);
            }
            for u in self.entities.values_mut() {
                if u.inside == Some(TUNNEL_NETWORK) && u.hp < u.spec.hp {
                    u.hp = (u.hp + (u.spec.hp * 3 / 100).max(1)).min(u.spec.hp);
                }
            }
        }
    }

    /// Whom the helicopter `e` sits in is shooting at, if he has a shot at them
    /// from his door that is worth taking.
    pub(super) fn called(&self, e: &Entity, snapshot: &Entities) -> Option<EntityId> {
        let c = snapshot.get(&e.inside?).filter(|c| e.tac.door > 0 && num(def(c), "strafe") > 0)?;
        let Order::Attack { target } = c.order else { return None };
        let t = snapshot.get(&target).filter(|t| t.hp > 0 && t.inside.is_none())?;
        let dd = (distance_sq(e.x, e.z, t.x, t.z) as f64).sqrt();
        (e.spec.main_hits(t)
            && damage_multiplier_milli(e.spec.damage_kind, t.spec.class) >= 300
            && door_bears(e, c, t)
            && dd <= elevation::range_vs(self.terrain.as_ref(), e, t, f64::from(e.spec.range_milli))
            && elevation::clear_shot(self.terrain.as_ref(), e, t))
        .then_some(target)
    }

    /// What happens to the people inside a carrier that was just destroyed:
    /// the ids to put out and the ids that die with it.
    pub(crate) fn fallout(&self, dead: &Entity) -> (Vec<EntityId>, Vec<EntityId>) {
        let mut out = Vec::new();
        let mut die = Vec::new();
        let d = def(dead);
        if num(d, "net") > 0 {
            let other_tunnel = self.entities.values().any(|b| {
                b.id != dead.id
                    && b.owner == dead.owner
                    && b.hp > 0
                    && b.construction.is_none()
                    && num(def(b), "net") > 0
            });
            if !other_tunnel {
                die.extend(
                    self.entities
                        .values()
                        .filter(|u| u.owner == dead.owner && u.inside == Some(TUNNEL_NETWORK))
                        .map(|u| u.id),
                );
            }
            return (out, die);
        }
        if !is_carrier(dead) {
            return (out, die);
        }
        let ejects = (dead.kind == EntityKind::Building && num(d, "work") == 0)
            || (num(d, "ride") > 0 && dead.inside.is_none());
        for u in self.entities.values() {
            if u.inside == Some(dead.id) && u.owner == dead.owner {
                if ejects {
                    out.push(u.id);
                } else {
                    die.push(u.id);
                }
            }
        }
        (out, die)
    }

    /// Put out survivors of a destroyed carrier at (x, z) with radius `r`.
    pub(crate) fn bail_out(&mut self, ids: Vec<EntityId>, x: i32, z: i32, r: i32) {
        for id in ids {
            self.place_out(id, x, z + r + 1500, true);
        }
    }

    /// Put out unhurt: the building changed hands or was sold.
    pub(crate) fn turn_out(&mut self, ids: Vec<EntityId>, x: i32, z: i32, r: i32) {
        for id in ids {
            self.place_out(id, x, z + r + 1500, false);
        }
    }
}

/// Whether someone at `carrier`'s door can swing round to `target`: anything
/// on that side, and a little across the nose and the tail.
pub(crate) fn door_bears(rider: &Entity, carrier: &Entity, target: &Entity) -> bool {
    let (fx, fz) = (i64::from(carrier.tac.face.0), i64::from(carrier.tac.face.1));
    let (dx, dz) = (i64::from(target.x - carrier.x), i64::from(target.z - carrier.z));
    let across = dz * fx - dx * fz;
    let across = if rider.tac.door == 1 { -across } else { across };
    across >= -300 * isqrt((dx * dx + dz * dz) as u64) as i64
}

/// Ticks between two people on the rope: eight are down in two seconds.
const ROPE_GAP: u64 = 7;

/// Eight unit directions (thousandths), used to spread unloaded units.
pub(super) const RING: [(i32, i32); 8] = [
    (1000, 0),
    (707, 707),
    (0, 1000),
    (-707, 707),
    (-1000, 0),
    (-707, -707),
    (0, -1000),
    (707, -707),
];
