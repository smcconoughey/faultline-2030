//! Patrols (`Command::Patrol`): units that roam the map by themselves. They go
//! from place to place, the longest unvisited first, take on what they can beat
//! and turn away from what they can't, going by what their side sees. Any other
//! order ends it for the units that get it.

use super::*;

const TPS: u64 = TICKS_PER_SECOND as u64;
/// How often a patrol takes stock.
const LOOK: u64 = 12;
/// Enemies this close to any of them matter.
const NEAR: i64 = 50_000;
/// Those this close to whoever is in front fight together.
const TOGETHER: i64 = 45_000;
/// It starts a fight at these odds, and stays in one down to those.
const START: f64 = 1.25;
const STAY: f64 = 0.8;
/// At their own headquarters they make a stand down to these.
const HOME: f64 = 0.4;

type At = (i32, i32);

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Land,
    Air,
    /// Planes: out from the airfield and back.
    Wing,
    Sea,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Patrol {
    id: u32,
    owner: usize,
    kind: Kind,
    goal: Option<At>,
    /// When it set out for `goal`.
    since: u64,
    /// Turning away since then.
    flee: Option<u64>,
    /// Nowhere left to go: fights on until then.
    bold: u64,
    /// Last saw an enemy, and has been after one since.
    met: u64,
    hunt: u64,
    /// Where it has been and when.
    seen: Vec<(i32, i32, u64)>,
    /// Where something too strong stood, and until when it keeps clear.
    fears: Vec<(i32, i32, u64)>,
}

struct Contact {
    at: At,
    odds: f64,
    /// Emplacements stay where they are.
    fixed: bool,
    chase: bool,
}

fn armed(e: &Entity) -> bool {
    e.spec.damage > 0 || e.spec.secondary_damage > 0
}

fn kind_of(e: &Entity) -> Kind {
    if naval::is_naval(e) {
        Kind::Sea
    } else if aircraft::is_fixed_wing(e) {
        Kind::Wing
    } else if e.spec.class == UnitClass::Aircraft {
        Kind::Air
    } else {
        Kind::Land
    }
}

/// Fights, or goes along with those who do; trucks and builders have work.
fn fit(e: &Entity) -> bool {
    let works = abilities::unit_def(e).is_some_and(|d| d["role"].as_str().is_some_and(|r| !r.is_empty()));
    e.kind == EntityKind::Unit && !e.tac.raid && e.sea.board_ticks == 0 && !works
}

fn far(a: At, b: At) -> i64 {
    isqrt(distance_sq(a.0, a.1, b.0, b.1) as u64) as i64
}

/// How near the straight way from `a` to `b` comes to `p`.
fn passes(a: At, b: At, p: At) -> i64 {
    let (dx, dz) = (i64::from(b.0) - i64::from(a.0), i64::from(b.1) - i64::from(a.1));
    let len = (dx * dx + dz * dz).max(1);
    let t = ((i64::from(p.0) - i64::from(a.0)) * dx + (i64::from(p.1) - i64::from(a.1)) * dz).clamp(0, len);
    let on = (a.0 + (dx as i128 * t as i128 / len as i128) as i32, a.1 + (dz as i128 * t as i128 / len as i128) as i32);
    far(on, p)
}

/// Damage a second `e` does to `t`, with the better of its weapons.
fn bite(e: &Entity, t: &Entity) -> f64 {
    if !naval::may_hit(e, t) {
        return 0.0;
    }
    let s = &e.spec;
    let mount = |hits: bool, damage: i32, kind: DamageKind, ticks: f64, splash: i32| {
        if !hits {
            return 0.0;
        }
        f64::from(damage) * f64::from(damage_multiplier_milli(kind, t.spec.class)) / 1000.0 * TPS as f64 / ticks.max(1.0) * if splash > 0 { 1.4 } else { 1.0 }
    };
    let burst = f64::from(s.burst.max(1));
    let cycle = (f64::from(s.reload_ticks) + (burst - 1.0) * f64::from(s.burst_gap_ticks)) / burst;
    let main = mount(s.main_hits(t), s.damage, s.damage_kind, cycle, s.splash_milli);
    main.max(mount(s.second_hits(t), s.secondary_damage, s.secondary_damage_kind, f64::from(s.secondary_reload_ticks), s.secondary_splash_milli))
}

/// What `us` do to `them` in a second, and what `us` can take.
fn weigh(us: &[&Entity], them: &[&Entity]) -> (f64, f64) {
    let mut sorts: Vec<((UnitClass, bool, bool), &Entity, f64)> = Vec::new();
    for t in them {
        let key = (t.spec.class, aircraft::airborne(t), naval::is_naval(t));
        match sorts.iter_mut().find(|s| s.0 == key) {
            Some(s) => s.2 += f64::from(t.hp),
            None => sorts.push((key, t, f64::from(t.hp))),
        }
    }
    let all: f64 = sorts.iter().map(|s| s.2).sum();
    let does = us.iter().map(|e| sorts.iter().map(|s| bite(e, s.1) * s.2).sum::<f64>()).sum::<f64>() / all.max(1.0);
    (does, us.iter().map(|e| f64::from(e.hp)).sum())
}

impl Game {
    pub(super) fn order_patrol(&mut self, owner: usize, ids: &[EntityId], on: bool) -> Result<(), GameError> {
        if ids.is_empty() || ids.len() > MAX_ORDER_IDS {
            return Err(GameError::InvalidCommand);
        }
        for id in ids {
            let e = self.entities.get(id).ok_or(GameError::EntityNotFound)?;
            if e.owner != owner {
                return Err(GameError::Unauthorized);
            }
        }
        if !on {
            return self.command_inner(owner, Command::Stop { ids: ids.to_vec() });
        }
        let fit: Vec<EntityId> = ids.iter().copied().filter(|id| fit(&self.entities[id])).collect();
        if !fit.iter().any(|id| armed(&self.entities[id])) {
            return Err(GameError::InvalidCommand);
        }
        for kind in [Kind::Land, Kind::Air, Kind::Wing, Kind::Sea] {
            let band: Vec<EntityId> = fit.iter().copied().filter(|id| kind_of(&self.entities[id]) == kind).collect();
            if !band.iter().any(|id| armed(&self.entities[id])) {
                continue;
            }
            let id = self.patrols.iter().map(|p| p.id).max().unwrap_or(0) + 1;
            for e in &band {
                let e = self.entities.get_mut(e).expect("checked");
                e.tac.patrol = id;
                e.tac.lock = false;
                e.mission = None;
            }
            self.patrols.push(Patrol { id, owner, kind, goal: None, since: 0, flee: None, bold: 0, met: 0, hunt: 0, seen: Vec::new(), fears: Vec::new() });
        }
        Ok(())
    }

    pub(super) fn end_patrol(&mut self, owner: usize, ids: &[EntityId]) {
        for id in ids {
            if let Some(e) = self.entities.get_mut(id).filter(|e| e.owner == owner) {
                e.tac.patrol = 0;
            }
        }
    }

    pub(super) fn update_patrols(&mut self) {
        if self.patrols.is_empty() {
            return;
        }
        let tick = self.tick;
        let mut patrols = std::mem::take(&mut self.patrols);
        let goals: Vec<(u32, usize, At)> = patrols.iter().filter_map(|p| Some((p.id, p.owner, p.goal?))).collect();
        patrols.retain_mut(|p| {
            if (tick + u64::from(p.id) * 5) % LOOK != 0 {
                return true;
            }
            let all: Vec<EntityId> = self.entities.values().filter(|e| e.tac.patrol == p.id && e.owner == p.owner && e.hp > 0).map(|e| e.id).collect();
            let others: Vec<At> = goals.iter().filter(|g| g.0 != p.id && g.1 == p.owner).map(|g| g.2).collect();
            self.walk(p, &all, &others);
            !all.is_empty()
        });
        self.patrols = patrols;
    }

    fn walk(&mut self, p: &mut Patrol, all: &[EntityId], others: &[At]) {
        let tick = self.tick;
        let home = |e: &Entity| aircraft::at_home(e) && e.ammo >= e.max_ammo;
        let band: Vec<EntityId> = all
            .iter()
            .copied()
            .filter(|id| {
                let e = &self.entities[id];
                e.inside.is_none() && !autoload::busy(e) && matches!(e.tac.limp, None | Some(limp::Limp::Told)) && (p.kind != Kind::Wing || home(e) || !aircraft::at_home(e))
            })
            .collect();
        if band.is_empty() {
            return;
        }
        let units: Vec<&Entity> = band.iter().map(|id| &self.entities[id]).collect();
        let n = units.len() as i64;
        let me: At = ((units.iter().map(|e| i64::from(e.x)).sum::<i64>() / n) as i32, (units.iter().map(|e| i64::from(e.z)).sum::<i64>() / n) as i32);
        p.fears.retain(|f| f.2 > tick);
        match p.seen.iter_mut().find(|s| far((s.0, s.1), me) < 18_000) {
            Some(s) => s.2 = tick,
            None => p.seen.push((me.0, me.1, tick)),
        }
        if p.seen.len() > 48 {
            p.seen.remove(0);
        }

        let contact = self.contact(p, &units);
        let fighting = units.iter().any(|e| e.fired_at.is_some_and(|t| t + 3 * TPS > tick));
        let hit = units.iter().any(|e| e.hit_at > 0 && e.hit_at + 2 * TPS > tick);
        let still = |e: &&&Entity| e.order == Order::Idle && e.resume.is_none();
        let idle = units.iter().filter(still).count();
        let there = units.iter().filter(|e| still(e) || p.goal.is_some_and(|g| far(g, (e.x, e.z)) < 14_000 && matches!(e.order, Order::AttackMove { .. }))).count();
        let ready = units.iter().filter(|e| home(e)).count();

        let (start, stay) = if p.kind != Kind::Wing && self.bases(p.owner).iter().any(|b| far(*b, me) < 40_000) { (HOME, HOME) } else { (START, STAY) };

        if let Some(c) = &contact {
            p.met = tick;
            if c.odds < start {
                let until = tick + if c.fixed { 240 } else { 75 } * TPS;
                p.fears.retain(|f| far((f.0, f.1), c.at) > 30_000);
                p.fears.push((c.at.0, c.at.1, until));
            }
        }
        if p.kind == Kind::Wing {
            if contact.is_some_and(|c| c.odds < if fighting { stay } else { start }) {
                let out: Vec<EntityId> = units.iter().filter(|e| !aircraft::at_home(e) && e.order != Order::Idle).map(|e| e.id).collect();
                self.send(p.owner, out, Order::Idle);
            } else if ready * 4 >= band.len() * 3 {
                let out = units.iter().filter(|e| home(e)).map(|e| e.id).collect();
                self.next_leg(p, me, out, others);
            }
            return;
        }

        if let Some(from) = p.flee {
            match contact {
                Some(c) if c.odds < start => {
                    let close = units.iter().any(|e| far((e.x, e.z), c.at) < 26_000);
                    let astray = p.goal.is_none_or(|g| passes(me, g, c.at) * 10 < far(me, c.at) * 6);
                    if close && tick > from + 25 * TPS {
                        p.flee = None;
                        p.bold = tick + 12 * TPS;
                        self.send(p.owner, band, Order::AttackMove { x: c.at.0, z: c.at.1 });
                    } else if idle * 2 > band.len() || astray && tick > p.since + 4 * TPS {
                        self.turn_back(p, me, c.at, band);
                    }
                }
                _ if tick > from + 5 * TPS => {
                    p.flee = None;
                    self.next_leg(p, me, band, others);
                }
                _ => {}
            }
            return;
        }
        if tick < p.bold {
            return;
        }
        match contact {
            Some(c) if c.odds < if fighting { stay } else { start } => {
                p.flee = Some(tick);
                self.turn_back(p, me, c.at, band);
            }
            // Shot at by something they can't see: not here.
            None if hit && tick > p.met + 3 * TPS && p.goal.is_some() => {
                let g = p.goal.unwrap_or(me);
                let d = far(me, g).max(1);
                let step = |a: i32, b: i32| a + ((i64::from(b) - i64::from(a)) * 30_000 / d) as i32;
                let at = (step(me.0, g.0), step(me.1, g.1));
                p.fears.push((at.0, at.1, tick + 45 * TPS));
                p.flee = Some(tick);
                self.turn_back(p, me, at, band);
            }
            Some(c) if c.chase && c.odds >= start && (p.hunt == 0 || tick < p.hunt + 25 * TPS) => {
                if p.goal.is_none_or(|g| far(g, c.at) > 25_000) && (p.hunt == 0 || tick > p.since + 4 * TPS) {
                    if p.hunt == 0 {
                        p.hunt = tick;
                    }
                    p.goal = Some(c.at);
                    p.since = tick;
                    let free = units.iter().filter(|e| !matches!(e.order, Order::Attack { .. })).map(|e| e.id).collect();
                    self.send(p.owner, free, Order::AttackMove { x: c.at.0, z: c.at.1 });
                }
            }
            _ if p.goal.is_none() || there * 4 >= band.len() * 3 => self.next_leg(p, me, band, others),
            _ if tick > p.since + 100 * TPS => {
                // Couldn't get there.
                if let Some(g) = p.goal {
                    p.seen.push((g.0, g.1, tick));
                }
                self.next_leg(p, me, band, others);
            }
            _ => {}
        }
    }

    /// The enemies in sight around `units`, and how a fight with them would go.
    fn contact(&self, p: &Patrol, units: &[&Entity]) -> Option<Contact> {
        let team = self.players[p.owner].team;
        let us: Vec<&Entity> = units.iter().copied().filter(|e| p.kind != Kind::Wing || aircraft::airborne(e) && !aircraft::at_home(e)).collect();
        let gap = |e: &Entity| us.iter().map(|u| distance_sq(u.x, u.z, e.x, e.z)).min().unwrap_or(i64::MAX);
        let counts = |e: &&Entity| {
            e.hp > 0
                && e.inside.is_none()
                && !e.parked
                && self.players[e.owner].team != team
                && (e.kind == EntityKind::Unit || armed(e) && e.construction.is_none())
        };
        let mut foes: Vec<&Entity> = self.entities.values().filter(counts).filter(|e| gap(e) < NEAR * NEAR && self.sees(team, e)).collect();
        let first = *foes.iter().min_by_key(|e| (!armed(e), gap(e), e.id))?;
        // Whoever stands right behind them joins in.
        let more: Vec<&Entity> = self
            .entities
            .values()
            .filter(counts)
            .filter(|e| armed(e) && gap(e) >= NEAR * NEAR && foes.iter().any(|f| distance_sq(f.x, f.z, e.x, e.z) < 28_000 * 28_000) && self.sees(team, e))
            .collect();
        foes.extend(more);
        let front = *us.iter().min_by_key(|u| (distance_sq(u.x, u.z, first.x, first.z), u.id))?;
        let mut ours: Vec<&Entity> = us.iter().copied().filter(|u| distance_sq(u.x, u.z, front.x, front.z) < TOGETHER * TOGETHER).collect();
        let patrol = |e: &Entity| e.owner == p.owner && e.tac.patrol == p.id;
        ours.extend(self.entities.values().filter(|e| {
            e.hp > 0
                && armed(e)
                && e.inside.is_none()
                && !e.parked
                && e.construction.is_none()
                && self.players[e.owner].team == team
                && !patrol(e)
                && distance_sq(e.x, e.z, front.x, front.z) < 32_000 * 32_000
        }));
        foes.retain(|e| armed(e) || e.id == first.id);
        let (a, b) = (weigh(&ours, &foes), weigh(&foes, &ours));
        if a.0 <= 0.0 && b.0 <= 0.0 {
            return None;
        }
        let fits = match p.kind {
            Kind::Land => !aircraft::airborne(first) && !naval::is_naval(first),
            Kind::Sea => naval::is_naval(first),
            _ => true,
        };
        Some(Contact {
            at: (first.x, first.z),
            odds: if b.0 <= 0.0 { f64::INFINITY } else { a.0 * a.1 / (b.0 * b.1).max(1.0) },
            fixed: foes.iter().any(|f| f.kind == EntityKind::Building),
            chase: fits && us.iter().any(|u| u.spec.can_hit(first)),
        })
    }

    fn send(&mut self, owner: usize, ids: Vec<EntityId>, order: Order) {
        if ids.is_empty() {
            return;
        }
        let h = self.half_extent_milli;
        // They set out together; away from trouble everyone runs as fast as he can.
        let slowest = ids.iter().filter_map(|id| self.entities.get(id)).map(|e| e.spec.speed_milli).min().unwrap_or(0);
        let pace = if matches!(order, Order::AttackMove { .. }) { slowest } else { 0 };
        for id in &ids {
            if let Some(e) = self.entities.get_mut(id) {
                e.tac.march = pace;
            }
        }
        let cmd = match order {
            Order::Move { x, z } => Command::Move { ids, x: x.clamp(-h, h), z: z.clamp(-h, h) },
            Order::AttackMove { x, z } => Command::AttackMove { ids, x: x.clamp(-h, h), z: z.clamp(-h, h) },
            _ => Command::Stop { ids },
        };
        let _ = self.command_inner(owner, cmd);
    }

    /// Whether they can get there, and where exactly.
    fn reach(&self, kind: Kind, grid: &BuildingGrid, foot: crate::terrain::Foot, me: At, to: At) -> Option<At> {
        let Some(t) = self.terrain.as_ref() else { return Some(to) };
        let (a, b) = (t.world_cell(me.0, me.1), t.world_cell(to.0, to.1));
        match kind {
            Kind::Air | Kind::Wing => Some(to),
            Kind::Land => ways::joined(t, grid, a, b, foot).then_some(to),
            Kind::Sea => {
                let body = t.water_body(a.0, a.1);
                let c = (body != 0).then(|| t.nearest_water(b.0, b.1, body, 9, 5)).flatten()?;
                Some(t.cell_center(c.0, c.1))
            }
        }
    }

    fn footing_of(&self, band: &[EntityId]) -> (std::rc::Rc<BuildingGrid>, crate::terrain::Foot) {
        let boots = band.iter().all(|id| self.entities[id].spec.class == UnitClass::Infantry);
        (BuildingGrid::new(self.terrain.as_ref(), &self.entities), crate::terrain::Foot::from(boots))
    }

    /// On to the next place.
    fn next_leg(&mut self, p: &mut Patrol, me: At, band: Vec<EntityId>, others: &[At]) {
        let tick = self.tick;
        let (grid, foot) = self.footing_of(&band);
        let h = self.half_extent_milli;
        let mut places: Vec<(At, f64)> = self.objectives.iter().map(|o| ((o.x, o.z), 0.25)).collect();
        places.extend((0..49).map(|i| (((i % 7 - 3) * (h / 100 * 29), (i / 7 - 3) * (h / 100 * 29)), 0.0)));
        let mut best: [Option<(f64, At)>; 2] = [None, None];
        for (at, worth) in places {
            let luck = self.random() * 0.2;
            let Some(at) = (far(me, at) > 22_000).then(|| self.reach(p.kind, &grid, foot, me, at)).flatten() else { continue };
            if far(me, at) < 16_000 {
                continue;
            }
            let age = p.seen.iter().filter(|s| far((s.0, s.1), at) < 26_000).map(|s| tick - s.2).min().map_or(1.0, |t| (t as f64 / (240 * TPS) as f64).min(1.0));
            let shared = if others.iter().any(|g| far(*g, at) < 40_000) { 0.5 } else { 0.0 };
            let score = worth + luck + age - shared - 0.7 * far(me, at) as f64 / f64::from(h);
            let scary = p.fears.iter().any(|f| {
                let f = (f.0, f.1);
                far(f, at) < NEAR + 8_000 || passes(me, at, f) < (NEAR + 4_000).min(far(me, f) * 9 / 10)
            });
            let slot = &mut best[usize::from(scary)];
            if slot.is_none_or(|b| score > b.0) {
                *slot = Some((score, at));
            }
        }
        (p.hunt, p.since) = (0, tick);
        // Nothing safe to reach: they wait where they are and look again.
        p.goal = best[0].map(|b| b.1).or_else(|| if p.fears.is_empty() { best[1].map(|b| b.1) } else { None });
        if let Some((x, z)) = p.goal {
            self.send(p.owner, band, Order::AttackMove { x, z });
        }
    }

    /// Its headquarters.
    fn bases(&self, owner: usize) -> Vec<At> {
        let hq = |b: &&Entity| b.owner == owner && b.kind == EntityKind::Building && b.hp > 0 && b.construction.is_none() && abilities::unit_def(b).is_some_and(|d| d["role"] == "hq");
        self.entities.values().filter(hq).map(|b| (b.x, b.z)).collect()
    }

    /// Away from `foe`: home, back the way they came, or just off.
    fn turn_back(&mut self, p: &mut Patrol, me: At, foe: At, band: Vec<EntityId>) {
        let (grid, foot) = self.footing_of(&band);
        let h = self.half_extent_milli / 100 * 94;
        let d = far(me, foe).max(1);
        let (dx, dz) = (i64::from(me.0) - i64::from(foe.0), i64::from(me.1) - i64::from(foe.1));
        let off = |side: i64| {
            let (x, z) = (dx * 10 - dz * side, dz * 10 + dx * side);
            let l = isqrt((x * x + z * z) as u64).max(1) as i64;
            ((i64::from(me.0) + x * 60_000 / l) as i32, (i64::from(me.1) + z * 60_000 / l) as i32)
        };
        let bases = self.bases(p.owner);
        // Rather towards home than deeper into the map.
        let homeward = |a: At| bases.iter().map(|b| far(*b, a)).min().unwrap_or(0) / 4;
        let mut ways: Vec<(At, i64)> = bases.iter().map(|b| (*b, 25_000)).collect();
        ways.extend(p.seen.iter().map(|s| ((s.0, s.1), 0)));
        ways.extend([0, 7, -7].map(|s| (off(s), 0)));
        let best = ways
            .into_iter()
            .map(|(a, plus)| ((a.0.clamp(-h, h), a.1.clamp(-h, h)), plus))
            .filter(|(a, _)| far(me, *a) > 15_000 && passes(me, *a, foe) * 10 >= d * 8)
            .filter_map(|(a, plus)| Some((self.reach(p.kind, &grid, foot, me, a)?, plus)))
            .max_by_key(|(a, plus)| (far(*a, foe).min(130_000) - far(me, *a) * 3 / 10 - homeward(*a) + plus, *a));
        let to = best.map_or_else(|| off(0), |b| b.0);
        (p.goal, p.since, p.hunt) = (Some(to), self.tick, 0);
        self.send(p.owner, band, Order::Move { x: to.0, z: to.1 });
    }
}
