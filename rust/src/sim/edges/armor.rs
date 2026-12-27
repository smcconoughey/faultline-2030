//! The four tank generals: Brandt's Thunder Run, Zhao's Twin Line, Crane's
//! Back to the Regiment and Orlov's Steamroller.

use super::*;
use serde_json::Value;

const TPS: u64 = TICKS_PER_SECOND as u64;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct State {
    /// Crane's losses on their way back.
    #[serde(default)]
    pub back: Vec<Lost>,
}

/// A vehicle that comes back from the regiment.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Lost {
    pub id: EntityId,
    pub owner: usize,
    pub unit_id: String,
    pub vet: u8,
    pub xp: u32,
    pub kills: u32,
    pub at: (i32, i32),
    /// Who was fighting beside it, nearest first.
    pub with: Vec<EntityId>,
    pub due: u64,
}

fn tagged(e: &Entity, tags: &[&str]) -> bool {
    e.kind == EntityKind::Unit && abilities::unit_def(e).is_some_and(|d| tags.iter().any(|t| ai::tagged(d, t)))
}

impl Game {
    pub(super) fn edges_armor(&mut self) {
        self.regiment();
    }
}

/* ---- Thunder Run ---- */

/// `POW.thunder`, thousandths.
struct Run {
    speed: i64,
    rof: u64,
    take: i64,
    ticks: u64,
}

fn run() -> &'static Run {
    static RUN: std::sync::OnceLock<Run> = std::sync::OnceLock::new();
    RUN.get_or_init(|| {
        let p = crate::data::GameCatalog::embedded().power("thunder").unwrap_or(&Value::Null);
        let milli = |k: &str| (p[k].as_f64().unwrap_or(1.0) * 1000.0).round() as i64;
        Run { speed: milli("speed"), rof: milli("rof") as u64, take: milli("take"), ticks: milli("secs") as u64 * TPS / 1000 }
    })
}

fn charging(e: &Entity) -> bool {
    e.tac.edge.as_ref().is_some_and(|s| s.rush)
}

/// Each tick, before it moves and fires: loads faster, until the run is over.
pub(crate) fn charge(e: &mut Entity, tick: u64) {
    let Some(s) = e.tac.edge.as_mut().filter(|s| s.rush) else { return };
    if s.until <= tick {
        s.rush = false;
        return;
    }
    let more = run().rof.saturating_sub(1000);
    if e.cooldown > 0 && (tick + 1) * more / 1000 != tick * more / 1000 {
        e.cooldown -= 1;
    }
}

pub(crate) fn pace(e: &Entity, speed: i32) -> i32 {
    if charging(e) { (i64::from(speed) * run().speed / 1000) as i32 } else { speed }
}

pub(crate) fn shrug(e: &mut Entity, damage: i32) -> i32 {
    let damage = if charging(e) { (i64::from(damage) * run().take / 1000) as i32 } else { damage };
    national::spared(e, damage)
}

/// Fewer than this are no charge worth the wait for the next one.
const CHARGE: usize = 3;

impl Game {
    pub(crate) fn thunder_run(&mut self, owner: usize, x: i32, z: i32, r: i32) -> Result<(), GameError> {
        let until = self.tick + run().ticks;
        let mut any = false;
        for e in self.entities.values_mut().filter(|e| e.owner == owner && e.inside.is_none() && e.hp > 0) {
            if tagged(e, &["tank", "ifv"]) && distance_sq(e.x, e.z, x, z) <= i64::from(r).pow(2) {
                let s = share(e);
                (s.rush, s.until) = (true, until);
                any = true;
            }
        }
        if any { Ok(()) } else { Err(GameError::PowerUnavailable) }
    }

    /// Computer players: Brandt's researches it as soon as there are tanks to
    /// send, and calls it when enough of them stand before something worth it.
    pub(in crate::sim) fn bot_tanks(&mut self, owner: usize) {
        if self.edge_is(owner, "thunder").is_none() {
            return;
        }
        let Some(slot) = self.players[owner].powers.iter().find(|s| s.id == "thunder").cloned() else { return };
        let Some(p) = crate::data::GameCatalog::embedded().power("thunder") else { return };
        let tanks: Vec<(i32, i32)> = self
            .entities
            .values()
            .filter(|e| e.owner == owner && e.inside.is_none() && tagged(e, &["tank", "ifv"]))
            .map(|e| (e.x, e.z))
            .collect();
        if !self.players[owner].researched_powers.get("thunder").copied().unwrap_or(false) {
            let price = p["res"].as_f64().unwrap_or(0.0) as i32;
            if tanks.len() < 2 || self.researching(owner, "thunder") || self.players[owner].credits < price + 200 {
                return;
            }
            let works = self.entities.values().find(|b| {
                b.owner == owner
                    && b.kind == EntityKind::Building
                    && b.construction.is_none()
                    && b.research.is_none()
                    && abilities::unit_def(b).is_some_and(|d| d["role"] == p["bld"])
            });
            if let Some(building) = works.map(|b| b.id) {
                let _ = self.command(owner, Command::Research { building, power_id: "thunder".into() });
            }
            return;
        }
        if slot.left > 0 || tanks.len() < CHARGE {
            return;
        }
        let r = (p["r"].as_f64().unwrap_or(0.0) * 1000.0) as i64;
        let around = |at: (i32, i32), d: i64| tanks.iter().filter(|t| distance_sq(t.0, t.1, at.0, at.1) <= d * d).count();
        let Some((n, _, at)) = tanks.iter().enumerate().map(|(i, &at)| (around(at, r * 3 / 4), std::cmp::Reverse(i), at)).max() else { return };
        // Most of what he has, unless it is a lot already.
        if n < CHARGE || n < 8 && n * 2 < tanks.len() {
            return;
        }
        let team = self.players[owner].team;
        let foes: i32 = self
            .entities
            .values()
            .filter(|e| e.hp > 0 && e.inside.is_none() && self.players[e.owner].team != team && distance_sq(e.x, e.z, at.0, at.1) <= 45_000 * 45_000)
            .filter(|e| e.spec.damage > 0 || e.kind == EntityKind::Building)
            .filter(|e| if e.kind == EntityKind::Building { self.explored(team, e.x, e.z) } else { self.sees(team, e) })
            .map(|e| e.spec.cost)
            .sum();
        if foes >= 1200 {
            let _ = self.command(owner, Command::ActivatePower { power_id: "thunder".into(), x: at.0, z: at.1 });
        }
    }
}

/* ---- Back to the Regiment ---- */

impl Game {
    /// It has a life left with the regiment: no reason to save it.
    pub(crate) fn comes_back(&self, id: EntityId) -> bool {
        self.entities.get(&id).is_some_and(|e| self.regiment_of(e).is_some())
    }

    fn regiment_of(&self, e: &Entity) -> Option<&'static Value> {
        let cfg = self.edge_is(e.owner, "regiment")?;
        let ours = cfg["tags"].as_array()?.iter().filter_map(Value::as_str).any(|t| tagged(e, &[t]));
        // The workshop has room for so many at a time.
        let full = cfg["most"].as_u64().is_some_and(|most| self.edges.armor.back.iter().filter(|l| l.owner == e.owner).count() as u64 >= most);
        (ours && !full && e.tac.edge.as_ref().is_none_or(|s| s.n == 0)).then_some(cfg)
    }

    /// One of Crane's is destroyed.
    pub(crate) fn to_the_regiment(&mut self, e: &Entity) {
        let Some(cfg) = self.regiment_of(e) else { return };
        let mut with: Vec<(i64, EntityId)> = self
            .entities
            .values()
            .filter(|u| u.owner == e.owner && u.kind == EntityKind::Unit && u.hp > 0 && u.inside.is_none() && u.spec.damage > 0 && !airborne(u))
            .map(|u| (distance_sq(u.x, u.z, e.x, e.z), u.id))
            .filter(|u| u.0 < 30_000 * 30_000)
            .collect();
        with.sort_unstable();
        self.edges.armor.back.push(Lost {
            id: e.id,
            owner: e.owner,
            unit_id: e.catalog_id.clone().unwrap_or_default(),
            vet: e.vet,
            xp: e.xp,
            kills: e.kills,
            at: (e.x, e.z),
            with: with.into_iter().take(4).map(|u| u.1).collect(),
            due: self.tick + cfg["secs"].as_u64().unwrap_or(40) * TPS,
        });
    }

    fn regiment(&mut self) {
        let tick = self.tick;
        if self.edges.armor.back.iter().all(|l| l.due > tick) {
            return;
        }
        let (due, wait) = std::mem::take(&mut self.edges.armor.back).into_iter().partition(|l| l.due <= tick);
        self.edges.armor.back = wait;
        let due: Vec<Lost> = due;
        for l in due {
            self.comeback(l);
        }
    }

    fn comeback(&mut self, l: Lost) {
        let catalog = crate::data::GameCatalog::embedded();
        // The depot closest to the fight, else where they are built.
        let door = ["depot", "factory", "hq"].iter().find_map(|role| {
            self.entities
                .values()
                .filter(|b| b.owner == l.owner && b.kind == EntityKind::Building && b.construction.is_none() && b.hp > 0)
                .filter(|b| abilities::unit_def(b).is_some_and(|d| d["role"] == *role))
                .min_by_key(|b| (distance_sq(b.x, b.z, l.at.0, l.at.1), b.id))
        });
        let (Some(b), Some(spec)) = (door, UnitSpec::from_catalog(&l.unit_id)) else { return };
        let wide = b.catalog_id.as_deref().and_then(|id| catalog.building(id));
        let wide = wide.map_or(2000.0, |d| footprint::Footprint::at(d, b.x, b.z, b.facing).extent() as f64);
        let (fx, fz) = front_dir(b.x, b.z);
        let half = self.half_extent_milli;
        let out = |d: f64| ((b.x + (fx * d) as i32).clamp(-half, half), (b.z + (fz * d) as i32).clamp(-half, half));
        let (door, ahead, rally) = (out(wide + 2500.0), out(wide + 10_000.0), b.rally);
        let (x, z) = self.clear_spot(door.0, door.1, false);
        let mut spec = self.outfit(l.owner, &l.unit_id, spec);
        self.doctrine_outfit(l.owner, &l.unit_id, &mut spec);
        let Ok(id) = self.insert_entity(l.owner, EntityKind::Unit, x, z, spec, Some(l.unit_id.clone()), None) else { return };
        // Back to those it fought with, if any of them is still out there.
        // A computer player collects it himself.
        let mate = l.with.iter().filter_map(|i| self.entities.get(i)).find(|u| u.owner == l.owner && u.inside.is_none());
        let to = mate.filter(|_| !self.bots.contains_key(&l.owner)).map(|u| match u.order {
            Order::Move { x, z } | Order::AttackMove { x, z } => (x, z),
            _ => (u.x, u.z),
        });
        let mended = self.edge_is(l.owner, "regiment").and_then(|c| c["hp"].as_f64()).unwrap_or(1.0);
        let e = self.entities.get_mut(&id).expect("just made");
        (e.vet, e.xp, e.kills) = (l.vet.min(3), l.xp, l.kills);
        let (o, n) = (RANKS[0].3, RANKS[usize::from(e.vet)].3);
        e.spec.hp = ((i64::from(e.spec.hp) * n + o / 2) / o) as i32;
        // Patched up, not as new.
        e.hp = (f64::from(e.spec.hp) * mended).round() as i32;
        share(e).n = 1;
        e.order = match to.or(rally) {
            Some((x, z)) => Order::AttackMove { x, z },
            None => Order::Move { x: ahead.0, z: ahead.1 },
        };
        self.events.push(GameEvent::Returned { owner: l.owner, id, was: l.id, unit_id: l.unit_id, at: (x, z) });
    }
}

/* ---- Twin Line ---- */

/// How many of `def` anybody gets for one order.
pub(crate) fn lot(def: &Value) -> u32 {
    def["lot"].as_u64().unwrap_or(1) as u32
}

/// How many times that under this general.
pub(crate) fn batch(general: &str, def: &Value) -> u32 {
    let edge = crate::data::GameCatalog::embedded().general(general).map_or(&Value::Null, |g| &g["edge"]);
    let twin = edge["id"] == "twin" && edge["tag"].as_str().is_some_and(|t| ai::tagged(def, t));
    if twin { edge["n"].as_u64().unwrap_or(1) as u32 } else { 1 }
}

impl Game {
    /// How many `owner` gets for one order of `def`.
    pub fn twins(&self, owner: usize, def: &Value) -> u32 {
        let general = if self.lean(owner) { self.players[owner].general.as_str() } else { "" };
        batch(general, def) * lot(def)
    }

    /// `id` has just rolled out of `building`: the others of its order beside
    /// it, all the way to where it is sent.
    pub(crate) fn twin_line(&mut self, id: EntityId, building: EntityId) {
        let Some(first) = self.entities.get(&id).cloned() else { return };
        let Some(def) = abilities::unit_def(&first) else { return };
        let n = self.twins(first.owner, def) as i32;
        if n < 2 {
            return;
        }
        let gap = (def["r"].as_f64().unwrap_or(2.0) * 2000.0) as i64 + 700;
        // Sideways of the way they go.
        let to = match first.order {
            Order::Move { x, z } | Order::AttackMove { x, z } => Some((x, z)),
            _ => None,
        };
        let (dx, dz) = to.map_or((-first.x, -first.z), |t| (t.0 - first.x, t.1 - first.z));
        let (dx, dz) = (i64::from(dx), i64::from(dz));
        let len = powers::hypot(dx, dz).max(1);
        let half = self.half_extent_milli;
        let beside = |(x, z): (i32, i32), i: i32| {
            let k = gap * i64::from(2 * i - (n - 1)) / 2;
            ((x - (dz * k / len) as i32).clamp(-half, half), (z + (dx * k / len) as i32).clamp(-half, half))
        };
        for i in 0..n {
            let at = beside((first.x, first.z), i);
            let (x, z) = self.clear_spot(at.0, at.1, false);
            let order = to.map(|t| beside(t, i)).map(|(x, z)| match first.order {
                Order::AttackMove { .. } => Order::AttackMove { x, z },
                _ => Order::Move { x, z },
            });
            let tank = if i == 0 {
                id
            } else {
                let Ok(tank) = self.insert_entity(first.owner, EntityKind::Unit, x, z, first.spec.clone(), first.catalog_id.clone(), None) else { return };
                let unit_id = first.catalog_id.clone().unwrap_or_default();
                self.events.push(GameEvent::UnitProduced { owner: first.owner, building, unit_id });
                tank
            };
            let e = self.entities.get_mut(&tank).expect("just made");
            (e.x, e.z, e.vet) = (x, z, first.vet);
            e.order = order.unwrap_or_else(|| first.order.clone());
        }
    }
}

/* ---- Steamroller ---- */

/// Ticks between two looks at what is under the tracks.
const GRIND: u64 = 3;
/// This close to a wall, milli-units, they lean on it.
const TOUCH: i64 = 500;

/// What becomes of something one of Orlov's tanks drives into.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Under {
    Soldier,
    Vehicle,
    /// Walls, traps, sandbags, gun nests: flat at once.
    Work,
    /// Turrets, bunkers: rammed until they fall.
    Defense,
}

fn under(e: &Entity) -> Option<Under> {
    let def = abilities::unit_def(e)?;
    if e.kind == EntityKind::Building {
        if json_truthy(def.look("mine")) {
            return None;
        }
        return match def.look("role").as_str()? {
            "traps" | "sandbag" | "wire" | "mgnest" => Some(Under::Work),
            "turret" | "aa" | "bunker" | "pillbox" | "tower" | "hillgun" => Some(Under::Defense),
            r if r.starts_with("fb_") => Some(Under::Defense),
            _ => None,
        };
    }
    if airborne(e) || naval::is_naval(e) {
        return None;
    }
    match e.spec.class {
        UnitClass::Infantry => Some(Under::Soldier),
        UnitClass::LightVehicle if !abilities::fact(def, "tank or ifv", |_| tagged(e, &["tank", "ifv"])) => Some(Under::Vehicle),
        _ => None,
    }
}

/// The ground as Orlov's tanks see it, per player; None for everybody else.
pub(crate) type Rolled = Vec<Option<std::rc::Rc<BuildingGrid>>>;

impl Game {
    /// Whose tanks roll over things.
    pub(crate) fn rollers(&self) -> Vec<bool> {
        (0..self.players.len()).map(|p| self.edge_is(p, "roller").is_some()).collect()
    }

    /// Nothing the enemy put up against tanks is in their way.
    pub(crate) fn rolled_ground(&self, entities: &Entities) -> Rolled {
        let grid = |p: usize| {
            let team = self.players[p].team;
            let keep = |e: &&Entity| e.kind == EntityKind::Building && (self.players[e.owner].team == team || under(e).is_none());
            BuildingGrid::kept(1 + usize::from(team), self.terrain.as_ref(), entities.values().filter(keep))
        };
        self.rollers().into_iter().enumerate().map(|(p, rolls)| rolls.then(|| grid(p))).collect()
    }

    /// Whatever is under the tracks of Orlov's tanks.
    pub(crate) fn steamroller(&mut self, damage: &mut BTreeMap<EntityId, i32>, hit_by: &mut BTreeMap<EntityId, (usize, EntityId)>) {
        let tick = self.tick;
        if tick % GRIND != 0 {
            return;
        }
        let rolls = self.rollers();
        if !rolls.contains(&true) {
            return;
        }
        let tanks: Vec<EntityId> =
            self.entities.values().filter(|e| rolls[e.owner] && e.hp > 0 && e.inside.is_none() && e.emp_ticks == 0 && tagged(e, &["tank"])).map(|e| e.id).collect();
        if tanks.is_empty() {
            return;
        }
        const B: i32 = 8000;
        let mut near: BTreeMap<(i32, i32), Vec<(EntityId, Under)>> = BTreeMap::new();
        for e in self.entities.values().filter(|e| e.hp > 0 && e.inside.is_none()) {
            if let Some(what) = under(e) {
                near.entry((e.x.div_euclid(B), e.z.div_euclid(B))).or_default().push((e.id, what));
            }
        }
        let mut flat = BTreeSet::new();
        for id in tanks {
            let t = &self.entities[&id];
            let (owner, team, r) = (t.owner, self.players[t.owner].team, motion::radius(t));
            let cfg = self.edge(owner).expect("a roller");
            let of = |k: &str| cfg[k].as_i64().unwrap_or(0) as i32;
            let drives = t.still_since + 1 >= tick;
            // Pushed back by the wall it leans on, it stands still.
            let sent = drives || !matches!(t.order, Order::Idle | Order::Guard { .. });
            let mut ram = None;
            let mut gone = Vec::new();
            for (gx, gz) in (-1..=1).flat_map(|x| (-1..=1).map(move |z| (x, z))) {
                for &(v, what) in near.get(&(t.x.div_euclid(B) + gx, t.z.div_euclid(B) + gz)).into_iter().flatten() {
                    let Some(o) = self.entities.get(&v).filter(|o| self.players[o.owner].team != team && !flat.contains(&v)) else { continue };
                    let gap = if o.kind == EntityKind::Building {
                        let Some(def) = abilities::unit_def(o) else { continue };
                        footprint::Footprint::at(def, o.x, o.z, o.facing).gap(t.x, t.z) - r * 85 / 100
                    } else {
                        isqrt(distance_sq(t.x, t.z, o.x, o.z) as u64) as i64 - r - motion::radius(o) / 2
                    };
                    match what {
                        Under::Defense if gap < TOUCH => {
                            *damage.entry(v).or_default() += of("ram") * GRIND as i32 / TICKS_PER_SECOND as i32;
                            hit_by.insert(v, (owner, id));
                            ram = ram.or(Some(v));
                        }
                        Under::Work if gap < TOUCH && sent => {
                            flat.insert(v);
                            gone.push((v, 2));
                        }
                        Under::Soldier | Under::Vehicle if gap < 0 && drives => {
                            let dealt = damage.entry(v).or_default();
                            let alive = *dealt < o.hp;
                            *dealt += if what == Under::Soldier { o.spec.hp.max(1000) } else { of("crush") };
                            hit_by.insert(v, (owner, id));
                            if alive && *dealt >= o.hp {
                                gone.push((v, u8::from(what == Under::Vehicle)));
                            }
                        }
                        _ => {}
                    }
                }
            }
            for (v, what) in gone {
                let at = (self.entities[&v].x, self.entities[&v].z);
                self.events.push(GameEvent::Crushed { by: id, at, what });
                if what == 2 {
                    let w = self.entities.remove(&v).expect("just seen");
                    self.events.push(GameEvent::EntityDestroyed { id: v, owner: w.owner, building: true, catalog_id: w.catalog_id, by: Some((owner, id)), at });
                }
            }
            let t = self.entities.get_mut(&id).expect("just seen");
            if ram.is_some() {
                // Leaning on it is not being stuck.
                (t.stuck, t.stuck_tries) = (0, 0);
            }
            if ram.is_some() || t.tac.edge.as_ref().is_some_and(|s| s.target.is_some()) {
                share(t).target = ram;
            }
        }
    }
}

/// Shooting at something they can flatten, his tanks go on right at it.
pub(crate) fn rolls_on(e: &Entity, t: &Entity) -> bool {
    matches!(e.resume, None | Some(Order::AttackMove { .. })) && under(t).is_some() && tagged(e, &["tank"]) && !abilities::unit_def(e).is_some_and(|d| d["leash"].is_number())
}

/// The ground this one drives on.
pub(crate) fn ground<'a>(e: &Entity, rolled: &'a Rolled) -> Option<&'a std::rc::Rc<BuildingGrid>> {
    rolled[e.owner].as_ref().filter(|_| tagged(e, &["tank"]))
}

/// Soldiers and light vehicles: they don't get pushed aside, they get run over.
pub(crate) fn soft(e: &Entity) -> bool {
    matches!(under(e), Some(Under::Soldier | Under::Vehicle))
}

pub(crate) fn steers(e: &Entity) -> bool {
    tagged(e, &["tank"])
}

pub(crate) fn rams(e: &Entity, wall: &Entity) -> bool {
    tagged(e, &["tank"]) && under(wall).is_some()
}
