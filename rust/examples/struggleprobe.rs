//! What do bots do to each other, and to somebody who plays like a person?
//! `cargo run --release --example struggleprobe -- <map> <seats> <seed> [minutes]`
//! Seats by start: `faction[.general]:who[@team]`, who is a bot level 0-3, `b` for a
//! stand-in that builds and defends and attacks late, or `m` for one that also
//! attacks from minute 7, `s` for that one with squads out for sites, `k` for
//! one that stays at home behind a proper army, on extra money. e.g. `crossroads2 uk:b,russia:3,korea:3,coalition:3 1 30`.
//! The stand-ins know nothing the bots know: they are scripted here, on purpose,
//! so that two builds of the bots can be compared against the same opponent.
use faultline_core::*;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

type P = (f64, f64);

fn at(e: &Entity) -> P {
    (f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0)
}
fn gap(a: P, b: P) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
fn milli(p: P) -> (i32, i32) {
    ((p.0 * 1000.0) as i32, (p.1 * 1000.0) as i32)
}
fn def(e: &Entity) -> Option<&'static serde_json::Value> {
    let (c, id) = (GameCatalog::embedded(), e.catalog_id.as_deref()?);
    if e.kind == EntityKind::Building { c.building(id) } else { c.unit(id) }
}
fn role(e: &Entity) -> &'static str {
    def(e).and_then(|d| d["role"].as_str()).unwrap_or("")
}
fn cost(e: &Entity) -> i64 {
    def(e).and_then(|d| d["cost"].as_f64()).unwrap_or(0.0) as i64
}
fn fights(e: &Entity) -> bool {
    e.kind == EntityKind::Unit && e.spec.damage > 0
}
fn on(v: &serde_json::Value) -> bool {
    v.as_bool() == Some(true) || v.as_f64().is_some_and(|n| n != 0.0)
}

struct Human {
    first: f64,
    every: f64,
    least: usize,
    next: f64,
    out: BTreeSet<EntityId>,
    launch: i64,
    rng: u32,
    step: usize,
    capture: f64,
    /// Sends squads for sites, one and from minute eight two: site, who, since.
    squads: bool,
    parties: Vec<(u32, BTreeSet<EntityId>, f64)>,
}

impl Human {
    fn new(late: bool, squads: bool, seed: u32) -> Self {
        let first = if late { 840.0 } else { 420.0 };
        Self { first, every: 180.0, least: if late { 18 } else { 12 }, next: first, out: BTreeSet::new(), launch: 0, rng: seed * 77 + 5, step: 0, capture: 40.0, squads, parties: Vec::new() }
    }
    /// Out with the attack or with a squad.
    fn away(&self, id: EntityId) -> bool {
        self.out.contains(&id) || self.parties.iter().any(|p| p.1.contains(&id))
    }
    fn roll(&mut self) -> f64 {
        self.rng = self.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(self.rng >> 8) / f64::from(1u32 << 24)
    }

    fn place(&mut self, g: &Game, me: usize, d: &serde_json::Value, c: P, r0: f64, r1: f64, clear: f64) -> Option<(i32, i32)> {
        let own: Vec<(P, f64)> = g.entities.values().filter(|e| e.owner == me && e.kind == EntityKind::Building).map(|e| (at(e), def(e).and_then(|d| d["r"].as_f64()).unwrap_or(3.0))).collect();
        let size = d["r"].as_f64().unwrap_or(3.0);
        let mut r = r0;
        while r <= r1 {
            let turn = self.roll() * 6.28;
            for k in 0..16 {
                let a = turn + f64::from(k) * 0.3927;
                let p = (c.0 + a.cos() * r, c.1 + a.sin() * r);
                let (x, z) = milli(p);
                let (x, z) = (x / 2000 * 2000, z / 2000 * 2000);
                if g.placement_facing(d, x, z, 0).is_some() && own.iter().all(|(q, s)| gap(p, *q) > s + size + clear) {
                    return Some((x, z));
                }
            }
            r += 4.0;
        }
        None
    }

    fn play(&mut self, g: &mut Game, me: usize) {
        if g.players[me].defeated || g.tick % 15 != 3 {
            return;
        }
        let t = g.tick as f64 / 30.0;
        let c = GameCatalog::embedded();
        let f = c.force(g.players[me].faction.key(), &g.players[me].general).expect("force");
        let team = g.players[me].team;
        let start = (f64::from(g.starts[me].0) / 1000.0, f64::from(g.starts[me].1) / 1000.0);
        let mine: Vec<Entity> = g.entities.values().filter(|e| e.owner == me).cloned().collect();
        let blds: Vec<&Entity> = mine.iter().filter(|e| e.kind == EntityKind::Building).collect();
        let base = blds.iter().find(|b| role(b) == "hq").map_or(start, |b| at(b));
        let len = gap(base, (0.0, 0.0)).max(1.0);
        let front = (-base.0 / len, -base.1 / len);
        let rally = (base.0 + front.0 * 24.0, base.1 + front.1 * 24.0);
        let units = |r: &str| mine.iter().filter(|e| e.kind == EntityKind::Unit && role(e) == r).collect::<Vec<_>>();
        let (builders, haulers) = (units("builder"), units("hauler"));
        let army: Vec<&Entity> = mine.iter().filter(|e| fights(e) && e.inside.is_none() && role(e) == "").collect();
        let has = |r: &str| blds.iter().filter(|b| role(b) == r || r == "turret" && role(b).starts_with("fb_")).count();
        let builds = |r: &str| f["builds"].as_array().is_some_and(|b| b.iter().any(|v| v == r));

        // Economy.
        if let Some(hq) = blds.iter().find(|b| role(b) == "hq" && b.construction.is_none() && b.production.len() < 2) {
            let queued = |id: &str| hq.production.iter().filter(|p| p.unit_id == id).count();
            let (b, h) = (f["builder"].as_str().unwrap_or(""), f["hauler"].as_str().unwrap_or(""));
            let want = if builders.len() + queued(b) < if t > 60.0 { 2 } else { 1 } {
                Some(b)
            } else if haulers.len() + queued(h) < (5 * has("depot")).min(13) && army.len() >= 2 || haulers.len() + queued(h) < 4 {
                Some(h)
            } else {
                None
            };
            if let Some(id) = want {
                g.command(me, Command::Train { building: hq.id, unit_id: id.into() }).ok();
            }
        }
        let idle: Vec<EntityId> = haulers.iter().filter(|h| h.order == Order::Idle).map(|h| h.id).collect();
        if !idle.is_empty() {
            g.command(me, Command::Haul { ids: idle, pile: None }).ok();
        }
        // Building: unfinished sites, then repairs, then the next thing on the list.
        const LIST: [&str; 27] = [
            "power", "depot", "barracks", "factory", "income", "depot", "turret", "tech", "turret", "factory", "aa", "turret", "turret", "depot", "aa", "factory", "turret", "airfield", "turret", "aa", "barracks",
            "turret", "turret", "aa", "factory", "turret", "turret",
        ];
        let earner = ["market", "dropzone", "datacenter", "cyber", "gas", "pit", "uor"].into_iter().find(|r| builds(r));
        let mut save = if (haulers.len() < 5 && army.len() >= 4 || haulers.len() < 3 && t > 90.0) && has("depot") > 0 { f["hauler"].as_str().and_then(|h| c.unit(h)).map_or(0, |d| g.cost_for(me, d)) } else { 0 };
        for b in builders.iter().filter(|b| b.order == Order::Idle) {
            let taken = |id: EntityId| builders.iter().any(|o| o.order == (Order::Build { target: id }));
            let job = blds.iter().find(|s| s.construction.is_some() && !taken(s.id)).or_else(|| blds.iter().find(|s| s.construction.is_none() && s.hp * 10 < s.spec.hp * 7 && !taken(s.id)));
            if let Some(s) = job {
                g.command(me, Command::Work { builders: vec![b.id], building: s.id }).ok();
                continue;
            }
            let p = &g.players[me];
            let mut need: BTreeMap<&str, usize> = BTreeMap::new();
            let mut want = LIST.iter().map(|r| if *r == "income" { earner.unwrap_or("depot") } else { r }).filter(|r| builds(r)).find(|r| {
                let n = need.entry(r).or_default();
                *n += 1;
                // What it can't build yet waits, the rest of the list doesn't.
                has(r) < *n && c.force_building(f, r).is_some_and(|d| g.requirements_met(me, d.get("req")))
            });
            if on(&f["usesPower"]) && p.power_use + 2 > p.power {
                want = Some("power");
            }
            if has("hq") == 0 {
                want = Some("hq");
            }
            let Some(d) = want.and_then(|r| c.force_building(f, r)) else { continue };
            if p.credits < g.cost_for(me, d) || !g.requirements_met(me, d.get("req")) {
                // Puts money by for it once there is something to defend with.
                save = save.max(if army.len() as f64 >= (t / 45.0).min(12.0) { g.cost_for(me, d) } else { 0 });
                continue;
            }
            let spot = match want.unwrap_or("") {
                "depot" => {
                    let depots: Vec<P> = blds.iter().filter(|b| role(b) == "depot").map(|b| at(b)).collect();
                    let pile = g
                        .piles
                        .iter()
                        .filter(|p| p.amount > 1500)
                        .map(|p| (f64::from(p.x) / 1000.0, f64::from(p.z) / 1000.0))
                        .filter(|p| depots.iter().all(|d| gap(*d, *p) > 26.0))
                        .min_by(|p, q| gap(*p, base).total_cmp(&gap(*q, base)));
                    pile.and_then(|p| self.place(g, me, d, p, 10.0, 26.0, 1.0))
                }
                "turret" => {
                    let side = (self.roll() - 0.5) * 44.0;
                    self.place(g, me, d, (base.0 + front.0 * 27.0 - front.1 * side, base.1 + front.1 * 27.0 + front.0 * side), 0.0, 14.0, 2.0)
                }
                _ => None,
            };
            let spot = spot.or_else(|| self.place(g, me, d, base, 15.0, 80.0, 5.0));
            if let Some((x, z)) = spot {
                g.command(me, Command::Construct { builders: vec![b.id], building_id: d["id"].as_str().unwrap_or("").into(), x, z, rot: 0 }).ok();
                break;
            }
        }
        // Units.
        for b in blds.iter().filter(|b| b.construction.is_none() && b.production.len() < 2 && matches!(role(b), "barracks" | "factory")) {
            if b.rally.is_none() {
                let (x, z) = milli(rally);
                g.command(me, Command::Rally { building: b.id, x, z }).ok();
            }
            let mut best: Option<(f64, &str)> = None;
            for id in f["trains"][role(b)].as_array().into_iter().flatten().filter_map(|v| v.as_str()) {
                let (Some(d), Some(w)) = (c.unit(id), f["armyW"][id].as_f64()) else { continue };
                if !d["w"].is_object() || !g.may_field(me, d) || !g.requirements_met(me, d.get("req")) || g.players[me].credits < g.cost_for(me, d) + 150 + save {
                    continue;
                }
                let n = army.iter().filter(|e| e.catalog_id.as_deref() == Some(id)).count();
                let s = w * (0.6 + self.roll()) / (n as f64 + 1.0);
                if best.is_none_or(|b| s > b.0) {
                    best = Some((s, id));
                }
            }
            if let Some((_, id)) = best.filter(|_| army.len() < if self.next == f64::MAX { 60 } else { 34 }) {
                g.command(me, Command::Train { building: b.id, unit_id: id.into() }).ok();
            }
        }
        // Defence: everybody at home meets whoever comes near a building.
        let foe = |e: &Entity| e.owner < g.players.len() && g.players[e.owner].team != team;
        let danger = g
            .entities
            .values()
            .filter(|e| fights(e) && foe(e) && g.sees(team, e))
            .filter(|e| blds.iter().any(|b| role(b) != "derrick" && gap(at(b), at(e)) < 42.0))
            .min_by(|a, b| gap(at(a), base).total_cmp(&gap(at(b), base)))
            .map(at);
        self.out.retain(|id| g.entities.contains_key(id));
        let free = |e: &&&Entity| matches!(e.order, Order::Idle | Order::Move { .. } | Order::AttackMove { .. });
        if let Some(p) = danger {
            let ids: Vec<EntityId> = army.iter().filter(free).filter(|e| !self.away(e.id) && gap(at(e), p) > 12.0 && gap(at(e), base) < 140.0).map(|e| e.id).collect();
            if !ids.is_empty() && self.step % 4 == 0 {
                let (x, z) = milli(p);
                g.command(me, Command::AttackMove { ids, x, z }).ok();
            }
        } else if self.step % 10 == 0 {
            let ids: Vec<EntityId> = army.iter().filter(|e| e.order == Order::Idle && !self.away(e.id) && gap(at(e), rally) > 24.0).map(|e| e.id).collect();
            if !ids.is_empty() {
                let (x, z) = milli(rally);
                g.command(me, Command::AttackMove { ids, x, z }).ok();
            }
        }
        self.step += 1;
        // Sites nearby.
        if t > self.capture {
            self.capture = t + 15.0;
            let busy: Vec<u32> = army.iter().filter_map(|e| if let Order::Capture { objective } = e.order { Some(objective) } else { None }).collect();
            let near = (0..g.players.len()).filter(|&q| g.players[q].team != team).map(|q| gap(start, (f64::from(g.starts[q].0) / 1000.0, f64::from(g.starts[q].1) / 1000.0))).fold(f64::MAX, f64::min);
            let site = g
                .objectives
                .iter()
                .filter(|o| !busy.contains(&o.id) && o.owner.is_none_or(|p| g.players[p].team != team))
                .map(|o| (gap(base, (f64::from(o.x) / 1000.0, f64::from(o.z) / 1000.0)), o.id))
                .filter(|o| o.0 < near * 0.5)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let who = army.iter().find(|e| e.order == Order::Idle && !self.away(e.id) && def(e).is_some_and(|d| on(&d["capt"])));
            if let (Some((_, objective)), Some(e), true) = (site, who, busy.len() < 2) {
                g.command(me, Command::Capture { ids: vec![e.id], objective }).ok();
            }
        }
        if self.squads && self.step % 6 == 0 && t > 100.0 {
            let spot = |o: &Objective| (f64::from(o.x) / 1000.0, f64::from(o.z) / 1000.0);
            let ours = |o: &Objective| o.owner.is_some_and(|p| g.players[p].team == team);
            for p in &mut self.parties {
                p.1.retain(|id| g.entities.contains_key(id));
            }
            self.parties.retain(|p| p.1.len() >= 2 && t - p.2 < 150.0 && g.objectives.iter().any(|o| o.id == p.0 && !ours(o)));
            if self.parties.len() < if t > 480.0 { 2 } else { 1 } && danger.is_none() {
                let near = foe_starts(g, team).map(|p| gap(start, p)).fold(f64::MAX, f64::min);
                let site = g
                    .objectives
                    .iter()
                    .filter(|o| !ours(o) && !self.parties.iter().any(|p| p.0 == o.id))
                    .map(|o| (gap(base, spot(o)) - if o.owner.is_some() { 30.0 } else { 0.0 }, o.id, spot(o)))
                    .filter(|o| gap(base, o.2) < near * 0.8)
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                let mut idle: Vec<&&Entity> = army.iter().filter(|e| e.order == Order::Idle && !self.away(e.id)).collect();
                idle.sort_by_key(|e| (!def(e).is_some_and(|d| on(&d["capt"])), e.id));
                if let (Some(site), true) = (site, idle.len() >= 5 && idle.first().is_some_and(|e| def(e).is_some_and(|d| on(&d["capt"])))) {
                    // Two men for the site and three to look after them.
                    let ids: BTreeSet<EntityId> = idle.iter().take(2).chain(idle.iter().rev().take(3)).map(|e| e.id).collect();
                    self.parties.push((site.1, ids, t));
                }
            }
            let mut orders = Vec::new();
            for p in &self.parties {
                let Some(to) = g.objectives.iter().find(|o| o.id == p.0).map(spot) else { continue };
                for e in army.iter().filter(|e| p.1.contains(&e.id)) {
                    let man = def(e).is_some_and(|d| on(&d["capt"]));
                    let there = gap(at(e), to) < 22.0;
                    if man && there && !matches!(e.order, Order::Capture { .. }) {
                        orders.push(Command::Capture { ids: vec![e.id], objective: p.0 });
                    } else if !there && e.order == Order::Idle {
                        let (x, z) = milli(to);
                        orders.push(Command::AttackMove { ids: vec![e.id], x, z });
                    }
                }
            }
            for o in orders {
                g.command(me, o).ok();
            }
        }
        // Attacks: at the nearest enemy still playing, home again when it goes badly.
        let foes: Vec<usize> = (0..g.players.len()).filter(|&q| g.players[q].team != team && !g.players[q].defeated).collect();
        if t > self.next && army.len() >= self.least && danger.is_none() && self.out.is_empty() {
            self.out = army.iter().filter(free).filter(|e| !self.away(e.id)).skip(4).map(|e| e.id).collect();
            self.launch = army.iter().filter(|e| self.out.contains(&e.id)).map(|e| cost(e)).sum();
            self.next = t + self.every;
        }
        let wave: Vec<&&Entity> = army.iter().filter(|e| self.out.contains(&e.id)).collect();
        if !wave.is_empty() && self.step % 6 == 0 {
            let left: i64 = wave.iter().map(|e| cost(e) * i64::from(e.hp) / i64::from(e.spec.hp.max(1))).sum();
            let n = wave.len() as f64;
            let mid = wave.iter().fold((0.0, 0.0), |s, e| (s.0 + at(e).0 / n, s.1 + at(e).1 / n));
            if left * 100 < self.launch * 40 {
                let (x, z) = milli(rally);
                g.command(me, Command::Move { ids: wave.iter().map(|e| e.id).collect(), x, z }).ok();
                self.out.clear();
                self.next = self.next.max(t + 90.0);
            } else {
                let to = g.entities.values().filter(|e| e.kind == EntityKind::Building && foes.contains(&e.owner) && role(e) != "derrick").min_by(|a, b| gap(at(a), mid).total_cmp(&gap(at(b), mid))).map(at);
                let ids: Vec<EntityId> = wave.iter().filter(|e| e.order == Order::Idle).map(|e| e.id).collect();
                if let Some((x, z)) = to.map(milli).filter(|_| !ids.is_empty()) {
                    g.command(me, Command::AttackMove { ids, x, z }).ok();
                }
            }
        }
    }
}

fn foe_starts(g: &Game, team: u8) -> impl Iterator<Item = P> + '_ {
    (0..g.players.len()).filter(move |&q| g.players[q].team != team).map(|q| (f64::from(g.starts[q].0) / 1000.0, f64::from(g.starts[q].1) / 1000.0))
}

/// An enemy army at somebody's base.
#[derive(Default, Clone)]
struct Assault {
    from: u64,
    last: u64,
    peak: i64,
    by: BTreeMap<usize, i64>,
    lost_blds: u32,
    lost_army: i64,
}

/// Enemies at the buildings of a base, sites not counted: how strong at most,
/// and what stood there to meet them.
#[derive(Clone, Copy)]
struct Visit {
    from: u64,
    last: u64,
    peak: i64,
    met: i64,
    lost: i64,
}

/// A wave or a raid on its way: how near it came to a building of whom it is after.
/// Something of one side's at another's base, however it got there.
struct Blow {
    from: u64,
    last: u64,
    foe: usize,
    what: &'static str,
    peak: i64,
}

/// Somebody's guns shelling a base from afar, and what came of it.
struct Shelling {
    who: usize,
    by: usize,
    at: P,
    from: u64,
    last: u64,
    shots: u32,
    guns: BTreeSet<EntityId>,
    /// Already on the way there when it began.
    before: BTreeSet<EntityId>,
    /// By kind of unit: first tick, and who.
    sent: BTreeMap<&'static str, (u64, BTreeSet<EntityId>)>,
    shot: BTreeMap<&'static str, (u64, BTreeSet<EntityId>)>,
    fell: Option<u64>,
}

/// Whether it is on its way to that spot, or to shoot at somebody there.
fn heads(e: &Entity, spot: P, g: &Game) -> bool {
    match e.order {
        Order::Move { x, z } | Order::AttackMove { x, z } => gap((f64::from(x) / 1000.0, f64::from(z) / 1000.0), spot) < 30.0,
        Order::Attack { target } => g.entities.get(&target).is_some_and(|o| gap(at(o), spot) < 30.0),
        _ => false,
    }
}

fn gun(e: &Entity) -> bool {
    def(e).is_some_and(|d| d["w"]["minRange"].as_f64().is_some_and(|r| r > 0.0))
}

fn arm(e: &Entity) -> &'static str {
    let d = def(e);
    let has = |k: &str| d.is_some_and(|d| on(&d[k]));
    if e.kind == EntityKind::Building { "buildings" } else if has("jet") { "jets" } else if has("fly") { "helicopters" } else if gun(e) { "guns" } else if d.is_some_and(|d| d["armor"] == "inf") { "infantry" } else { "vehicles" }
}

struct Trip {
    at: u64,
    by: usize,
    foe: usize,
    what: &'static str,
    ids: Vec<EntityId>,
    value: i64,
    near: (f64, u64),
    here: i64,
    cost: i64,
    /// What its own people destroyed there: value, buildings, trucks.
    did: (i64, u32, u32),
    back: Option<(u64, i64)>,
}

/// Processor time of this thread, ms: a busy machine doesn't count.
fn cpu() -> f64 {
    extern "C" {
        fn clock_gettime(clock: i32, out: *mut [i64; 2]) -> i32;
    }
    let mut t = [0i64; 2];
    // 3 is CLOCK_THREAD_CPUTIME_ID on Linux.
    unsafe { clock_gettime(3, &mut t) };
    t[0] as f64 * 1000.0 + t[1] as f64 / 1e6
}

/// `struggleprobe room [map]`: how many lots for a barracks and a factory each
/// start has within 45 and 92 m, on every map.
fn room(only: Option<&String>) {
    let c = GameCatalog::embedded();
    let maps = c.raw()["maps"].as_array().expect("maps");
    for (id, d) in maps.iter().filter_map(|d| Some((d["id"].as_str()?, d))).filter(|(id, _)| only.is_none_or(|o| o == id)) {
        let n = d["players"].as_u64().unwrap_or(2) as usize;
        let players = (0..n).map(|i| PlayerConfig { faction: Faction::Meridian, team: i as u8, starting_credits: 5000 }).collect();
        let Ok(g) = Game::new_on_map_at(Config { seed: 1, half_extent_milli: 1, players }, id, &(0..n).map(Some).collect::<Vec<_>>()) else {
            println!("{id}: does not start");
            continue;
        };
        for (i, at) in g.starts.iter().take(n).enumerate() {
            let lots = |b: &str, far: i32| {
                let d = c.building(b).expect("building");
                let spots = (-far / 4..=far / 4).flat_map(|z| (-far / 4..=far / 4).map(move |x| (x * 4, z * 4)));
                spots.filter(|p| p.0 * p.0 + p.1 * p.1 <= far * far && g.placement_facing(d, (at.0 / 1000 + p.0) * 1000, (at.1 / 1000 + p.1) * 1000, 0).is_some()).count()
            };
            let n = [lots("meridian_barracks", 45), lots("meridian_barracks", 92), lots("meridian_factory", 45), lots("meridian_factory", 92)];
            println!("{id} start {i}: barracks {} and {}, factory {} and {}{}", n[0], n[1], n[2], n[3], if n[2] < 25 { "  <- tight" } else { "" });
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a[0] == "room" {
        return room(a.get(1));
    }
    // WATCH=<seat>: what its builders are up to, every 20 s.
    let watch: Option<usize> = std::env::var("WATCH").ok().and_then(|v| v.parse().ok());
    let (map, seed) = (&a[0], a[2].parse::<u32>().unwrap());
    let mins: u64 = a.get(3).and_then(|m| m.parse().ok()).unwrap_or(30);
    // RAIDS=1 names what each raider died of.
    let by_raids = std::env::var("RAIDS").is_ok();
    let trace: Option<usize> = std::env::var("TRACE").ok().and_then(|v| v.parse().ok());
    let verbose = std::env::var("ROWS").is_ok();
    let mut seats: Vec<(Faction, String, String, u8)> = Vec::new();
    for (i, s) in a[1].split(',').enumerate() {
        let (s, team) = s.split_once('@').map_or((s, 100 + i as u8), |(s, t)| (s, t.parse().unwrap()));
        let (f, who) = s.split_once(':').expect("faction:who");
        let (f, gen) = f.split_once('.').unwrap_or((f, ""));
        seats.push((Faction::from_key(f).expect("faction"), gen.into(), who.into(), team));
    }
    let n = seats.len();
    let players = seats.iter().map(|s| PlayerConfig { faction: s.0, team: s.3, starting_credits: 5000 }).collect();
    let mut g = Game::new_on_map_at(Config { seed, half_extent_milli: 1, players }, map, &(0..n).map(Some).collect::<Vec<_>>()).unwrap();
    for (i, s) in seats.iter().enumerate() {
        let gens = Game::generals_of(s.0);
        let gen = if s.1.is_empty() && !gens.is_empty() { gens[(seed as usize + i) % gens.len()].clone() } else { s.1.clone() };
        g.set_general(i, &gen).ok();
    }
    g.set_drops(true, seed);
    g.set_strategic_points(true);
    // LOAD=<file> goes on from a match that SAVE=<minutes, by comma>:<file> put away.
    if let Ok(f) = std::env::var("LOAD") {
        g = serde_json::from_slice(&std::fs::read(f).unwrap()).unwrap();
    }
    let save = std::env::var("SAVE").ok().and_then(|v| v.split_once(':').map(|(m, f)| (m.split(',').filter_map(|m| m.parse::<u64>().ok()).collect::<Vec<_>>(), f.to_owned())));
    let mut humans: BTreeMap<usize, Human> = seats.iter().enumerate().filter(|(_, s)| matches!(s.2.as_str(), "b" | "m" | "s" | "k")).map(|(i, s)| (i, Human::new(s.2 == "b", s.2 == "s", seed + i as u32))).collect();
    // These stay at home, and money keeps their army up.
    for (i, h) in humans.iter_mut().filter(|h| seats[*h.0].2 == "k") {
        println!("  seat {i} keeps an army");
        h.next = f64::MAX;
    }
    let teams: Vec<u8> = seats.iter().map(|s| s.3).collect();

    let mut lost = vec![0i64; n];
    let mut hurt = vec![vec![0i64; n]; n]; // [victim][by] value destroyed
    let mut first_bld = vec![0u64; n];
    let mut bank = vec![0i32; n];
    let mut now = vec![5000i32; n];
    let (mut income, mut spent, mut lowest) = (vec![0i64; n], vec![0i64; n], vec![100i32; n]);
    let mut army = vec![0i64; n];
    let mut peak = vec![(0i64, 0u64); n];
    let mut raids: Vec<Vec<Assault>> = vec![Vec::new(); n];
    let mut flag: Vec<Option<usize>> = g.objectives.iter().map(|o| o.owner).collect();
    let (mut took, mut gone, mut held) = (vec![0u32; n], vec![0u32; n], vec![0u32; n]); // sites taken, lost to others, seconds held
    // A site is one between the bases unless it is much nearer to its taker than to any enemy.
    let site_gap = |o: &Objective, i: usize| f64::from(o.x - g.starts[i].0).hypot(f64::from(o.z - g.starts[i].1));
    let between: Vec<Vec<bool>> = (0..n).map(|i| g.objectives.iter().map(|o| (0..n).any(|q| teams[q] != teams[i] && site_gap(o, q) < site_gap(o, i) * 2.0)).collect()).collect();
    let mut first_site: Vec<[Option<(u64, String)>; 2]> = vec![[None, None]; n];
    let mut holds: Vec<Vec<String>> = vec![Vec::new(); n];
    // Between 4:00 and 12:00: [site-samples held between the bases, with two or more standing by], taken from others.
    let mut watched = vec![[0u32; 2]; n];
    let mut swaps = 0u32;
    // The prize in the middle: [half-minutes nobody of its holder's was there in a row, the most of them, changes of hand].
    let prize = g.prize();
    let (mut bare, mut barest, mut prized) = (0u32, 0u32, 0u32);
    let posts = std::env::var("POSTS").is_ok();
    let mut on_whom = vec![0u32; n]; // seconds bots spent with each player as their target
    // [seconds under pressure, last tick of it, longest quiet stretch, site-seconds, by whom]
    let mut press = vec![(0u64, 7200u64, 0u64, 0u64); n];
    let mut rows: Vec<String> = Vec::new();
    let t0 = Instant::now();
    let (mut worst, mut worst_at) = (0f64, 0u64);
    let mut first_hit: Vec<Option<u64>> = vec![None; n];
    let mut whole: BTreeMap<EntityId, i32> = BTreeMap::new();
    let mut slow: Vec<(f64, u64, f64, usize, f64)> = Vec::new();
    let sent = std::env::var("SENT").is_ok();
    // What people hold away from home at 8:00: when it was lost, when it was
    // first fought for, both by 15:00. And how near to their headquarters bots'
    // parties for sites came.
    let mut outer: BTreeMap<(usize, u32), (P, Option<f64>, Option<f64>)> = BTreeMap::new();
    let mut strayed: BTreeMap<EntityId, (f64, f64, usize, usize)> = BTreeMap::new();
    let mut dispatched: BTreeMap<EntityId, (usize, u32, u64)> = BTreeMap::new();
    let mut given: (usize, Vec<(f64, f64)>) = Default::default();
    // Whose turn it is with whom, every ten seconds from minute five.
    let turns = std::env::var("TURNS").is_ok();
    if turns {
        for o in &g.objectives {
            let p = (f64::from(o.x) / 1000.0, f64::from(o.z) / 1000.0);
            let far: Vec<String> = g.starts.iter().map(|s| format!("{:.0}", gap(p, (f64::from(s.0) / 1000.0, f64::from(s.1) / 1000.0)))).collect();
            println!("  site {} {:?} from the bases: {} m", o.id, o.kind, far.join(" "));
        }
    }
    let mut errands: BTreeMap<usize, (f64, f64)> = BTreeMap::new();
    let mut visits: Vec<Vec<Visit>> = vec![Vec::new(); n];
    let mut trips: Vec<Trip> = Vec::new();
    let mut blows: Vec<Vec<Blow>> = (0..n).map(|_| Vec::new()).collect();
    // Units that did not come out of a building of their own: parachutes, tunnels, columns from the edge of the map.
    let mut dropped: BTreeMap<EntityId, bool> = BTreeMap::new();
    let mut shelled: Vec<Shelling> = Vec::new();
    // What waves die of from minute 12: whose, what shot them, how much.
    let mut felled: Vec<BTreeMap<String, i64>> = vec![BTreeMap::new(); n];
    // TRAIL=<seat>: every ten seconds where that bot's wave is, and what for.
    let trail: Option<usize> = std::env::var("TRAIL").ok().and_then(|v| v.parse().ok());
    let mut charge: Vec<BTreeMap<String, u32>> = vec![BTreeMap::new(); n];
    // Money a minute: sites, trucks, income buildings and specialists, and all that came in.
    let mut purse = vec![[0i64; 4]; n];
    let mut purses: Vec<Vec<String>> = vec![Vec::new(); n];
    // Ships under way: where to, how near they got. Orders by owner: given, arrived, sunk first.
    let mut sailing: BTreeMap<EntityId, (usize, P, f64)> = BTreeMap::new();
    let mut fleet = vec![[0u32; 3]; n];
    while !g.over && g.tick < mins * 1800 {
        let t1 = cpu();
        let mut think = (0f64, 0usize);
        for i in 0..n {
            if let Ok(level) = seats[i].2.parse::<u8>() {
                let t2 = cpu();
                g.ai_step(i, level).ok();
                let ms = cpu() - t2;
                if ms > think.0 { think = (ms, i); }
            }
        }
        if !humans.is_empty() {
            for (i, h) in &mut humans {
                h.play(&mut g, *i);
                if h.next == f64::MAX && g.tick > 7200 && g.tick % 30 == 0 {
                    g.players[*i].credits += 120;
                }
            }
        }
        // Whoever has just been put on an errand, and whether he stood at a person's headquarters.
        let afield: BTreeMap<EntityId, (usize, u32, u64)> = g.bots.iter().flat_map(|(&b, m)| m.parties.iter().flat_map(move |p| p.men.iter().chain(&p.escort).map(move |&id| (id, (b, p.site, (p.since * 30.0) as u64))))).collect();
        if afield != dispatched {
            for (id, e) in afield.iter().filter(|(id, e)| dispatched.get(id) != Some(e)) {
                given.0 += 1;
                let Some(u) = g.entities.get(id) else { continue };
                let hq = |q: &usize| g.entities.values().find(|h| h.owner == *q && role(h) == "hq").map(at);
                if let Some(d) = humans.keys().filter(|&&q| !g.players[q].defeated && g.players[q].team != g.players[e.0].team).filter_map(hq).map(|h| gap(at(u), h)).min_by(f64::total_cmp).filter(|d| *d < 80.0) {
                    given.1.push((d, g.tick as f64 / 1800.0));
                }
            }
            dispatched = afield;
        }
        if turns && g.tick > 9000 && g.tick % 300 == 45 {
            let ago = |tick: u64| (g.tick - tick.min(g.tick)) / 30;
            let people: Vec<String> = humans.keys().map(|&q| format!("{q}: door {} called {} pressed {}", ago(g.players[q].door_at), ago(g.players[q].called_at), ago(g.players[q].pressed_at))).collect();
            let bots: Vec<String> = g.bots.iter().filter(|b| !g.players[*b.0].defeated).map(|(q, b)| format!("{q} {} foe {:?} call {:?} out {} danger {:.0}s wait {:.0}s plenty {:.1}", if b.calling { "calling" } else { "" }, b.foe, b.call, b.stance.values().filter(|s| **s == Stance::Attack).count(), g.tick as f64 / 30.0 - b.danger_at, g.tick as f64 / 30.0 - b.sent_at, b.plenty)).collect();
            println!("  turn {:.1} {} | {}", g.tick as f64 / 1800.0, people.join(", "), bots.join(" | "));
        }
        let t3 = cpu();
        g.step();
        if g.tick % 30 == 0 && !humans.is_empty() {
            let now = g.tick as f64 / 1800.0;
            let home: BTreeMap<usize, P> = humans.keys().filter(|&&q| !g.players[q].defeated).filter_map(|&q| Some((q, g.entities.values().find(|e| e.owner == q && role(e) == "hq").map(at)?))).collect();
            if g.tick == 14400 {
                for o in &g.objectives {
                    let p = (f64::from(o.x) / 1000.0, f64::from(o.z) / 1000.0);
                    if let Some(q) = o.owner.filter(|q| home.get(q).is_some_and(|h| gap(*h, p) > 80.0)) {
                        outer.insert((q, o.id), (p, None, None));
                    }
                }
            }
            if now <= 15.0 {
                for ((q, id), h) in outer.iter_mut().filter(|h| h.1 .1.is_none()) {
                    let there: i64 = g.entities.values().filter(|e| fights(e) && e.owner < g.players.len() && g.players[e.owner].team != g.players[*q].team && gap(at(e), h.0) < 35.0).map(cost).sum();
                    if h.2.is_none() && there >= 500 {
                        h.2 = Some(now);
                    }
                    if g.objectives.iter().find(|o| o.id == *id).is_some_and(|o| o.owner != Some(*q)) {
                        h.1 = Some(now);
                    }
                }
            }
            if (5.0..20.0).contains(&now) {
                for (&b, m) in &g.bots {
                    for (id, _) in m.stance.iter().filter(|s| *s.1 == Stance::Ground) {
                        let Some(e) = g.entities.get(id) else { continue };
                        for (&q, &h) in home.iter().filter(|h| g.players[*h.0].team != g.players[b].team) {
                            let d = gap(at(e), h);
                            let s = strayed.entry(*id).or_insert((f64::MAX, now, b, q));
                            if d < s.0 {
                                *s = (d, now, b, q);
                            }
                        }
                    }
                }
            }
        }
        if let Some((_, f)) = save.as_ref().filter(|s| g.tick % 1800 == 0 && s.0.contains(&(g.tick / 1800))) {
            std::fs::write(format!("{f}.{}", g.tick / 1800), serde_json::to_vec(&g).unwrap()).unwrap();
        }
        let ms = cpu() - t1;
        slow.push((ms, g.tick, think.0, think.1, cpu() - t3));
        if slow.len() > 400 {
            slow.sort_by(|a, b| b.0.total_cmp(&a.0));
            slow.truncate(8);
        }
        if ms > worst { (worst, worst_at) = (ms, g.tick); }
        if sent {
            if g.tick % 30 == 0 {
                let value = |ids: &[EntityId]| ids.iter().filter_map(|id| g.entities.get(id)).map(|e| cost(e) * i64::from(e.hp) / i64::from(e.spec.hp.max(1))).sum::<i64>();
                for r in trips.iter_mut().filter(|r| r.back.is_none()) {
                    let b = &g.bots[&r.by];
                    let out: Vec<&Entity> = r.ids.iter().filter(|id| matches!(b.stance.get(id), Some(Stance::Attack | Stance::Raid))).filter_map(|id| g.entities.get(id)).collect();
                    let doors: Vec<P> = g.entities.values().filter(|e| e.owner == r.foe && e.kind == EntityKind::Building && cost(e) >= 300 && role(e) != "derrick").map(at).collect();
                    let near = |o: &Entity| doors.iter().map(|d| gap(at(o), *d)).fold(f64::MAX, f64::min);
                    let d = out.iter().map(|o| near(o)).fold(f64::MAX, f64::min);
                    if d < r.near.0 { r.near = (d, g.tick); }
                    r.here = r.here.max(out.iter().filter(|o| near(o) < 60.0).map(|o| cost(o)).sum());
                    if out.is_empty() {
                        r.back = Some((g.tick, value(&r.ids)));
                        r.cost += lost[r.foe];
                    }
                }
            }
            for (&q, b) in &g.bots {
                let was = errands.get(&q).copied().unwrap_or_default();
                for (new, what, stance, foe) in [(was.0 != b.sent_at, "wave", Stance::Attack, b.foe), (was.1 != b.raid_until, "raid", Stance::Raid, b.raid_foe)] {
                    let ids: Vec<EntityId> = b.stance.iter().filter(|s| *s.1 == stance).map(|s| *s.0).collect();
                    // A raid that goes on to its next target is still the same one.
                    let new = new && !(what == "raid" && trips.iter().any(|r| r.by == q && r.what == what && r.back.is_none()));
                    if let (true, Some(foe), false) = (new, foe, ids.is_empty()) {
                        let value = ids.iter().filter_map(|id| g.entities.get(id)).map(cost).sum();
                        trips.push(Trip { at: g.tick, by: q, foe, what, ids, value, near: (f64::MAX, 0), here: 0, cost: -lost[foe], did: (0, 0, 0), back: None });
                    }
                }
                let (wave, raid) = errands.insert(q, (b.sent_at, b.raid_until)).unwrap_or_default();
                let who = format!("  {:.1} {}", g.tick as f64 / 1800.0, seats[q].0.key());
                if wave != b.sent_at {
                    println!("{who}: wave of {:.1}k at {:?}", b.launch_value / 1000.0, b.foe);
                }
                if raid != b.raid_until {
                    println!("{who}: raid at {:?}, second front {:.1}k", b.raid_foe, b.front.unwrap_or(0.0) / 1000.0);
                }
            }
        }
        for i in 0..n {
            let d = g.players[i].credits - now[i];
            purse[i][3] += i64::from(d.max(0));
            if d > 0 { income[i] += i64::from(d) } else { spent[i] -= i64::from(d) }
            now[i] = g.players[i].credits;
            if !g.players[i].defeated {
                bank[i] = now[i];
            }
        }
        for e in g.drain_events() {
            if let GameEvent::Cash { owner, at: spot, amount } = &e {
                let depot = |e: &Entity| e.owner == *owner && matches!(role(e), "depot" | "hq" | "hauler") && f64::from(e.x - spot.0).hypot(f64::from(e.z - spot.1)) < 14_000.0;
                let k = if g.objectives.iter().any(|o| (o.x, o.z) == *spot) {
                    0
                } else if g.entities.values().any(|e| e.owner == *owner && (e.x, e.z) == *spot && !matches!(role(e), "depot" | "hq" | "hauler")) {
                    2
                } else if g.entities.values().any(depot) {
                    1
                } else {
                    3
                };
                if k < 3 && *owner < n { purse[*owner][k] += i64::from(*amount); }
            }
            if let GameEvent::Fired { by, target, from, to, .. } = &e {
                let point = |p: &(i32, i32)| (f64::from(p.0) / 1000.0, f64::from(p.1) / 1000.0);
                let (from, to) = (point(from), point(to));
                if let Some(o) = g.entities.get(by).filter(|o| o.owner < n) {
                    for s in shelled.iter_mut().filter(|s| s.who == o.owner && s.fell.is_none() && g.tick < s.last + 3600 && gap(s.at, to) < 30.0) {
                        s.shot.entry(arm(o)).or_insert((g.tick, BTreeSet::new())).1.insert(o.id);
                    }
                    let hit = g.entities.get(target).map(|v| v.owner).filter(|v| *v < n && teams[*v] != teams[o.owner]);
                    if let Some(who) = hit.filter(|_| gun(o) && gap(from, to) > 40.0) {
                        let door = |p: P, r: f64| g.entities.values().any(|b| b.owner == who && b.kind == EntityKind::Building && role(b) != "derrick" && gap(at(b), p) < r);
                        if let Some(s) = shelled.iter_mut().find(|s| s.who == who && s.by == o.owner && gap(s.at, from) < 40.0 && g.tick < s.last + 1200) {
                            (s.last, s.shots) = (g.tick, s.shots + 1);
                            s.guns.insert(o.id);
                        } else if door(to, 45.0) && !door(from, 40.0) {
                            let before = g.entities.values().filter(|e| e.owner == who && heads(e, from, &g)).map(|e| e.id).collect();
                            shelled.push(Shelling { who, by: o.owner, at: from, from: g.tick, last: g.tick, shots: 1, guns: BTreeSet::from([o.id]), before, sent: BTreeMap::new(), shot: BTreeMap::new(), fell: None });
                        }
                    }
                }
            }
            if let GameEvent::EntityDestroyed { id, owner, catalog_id, building, by, at: spot } = e {
                if owner >= n || g.players[owner].out_at == Some(g.tick) { continue; }
                let c = GameCatalog::embedded();
                let d = catalog_id.as_deref().and_then(|id| if building { c.building(id) } else { c.unit(id) });
                let v = d.and_then(|d| d["cost"].as_i64()).unwrap_or(0);
                lost[owner] += v;
                let place = (f64::from(spot.0) / 1000.0, f64::from(spot.1) / 1000.0);
                let there = |r: &Trip| r.ids.iter().filter_map(|id| g.entities.get(id)).any(|e| gap(at(e), place) < 70.0);
                if let Some(r) = trips.iter_mut().rev().find(|r| r.back.is_none() && r.foe == owner && by.is_some_and(|b| b.0 == r.by) && there(r)) {
                    let truck = !building && d.is_some_and(|d| d["role"] == "hauler" || d["role"] == "builder");
                    r.did = (r.did.0 + v, r.did.1 + u32::from(building && v >= 300), r.did.2 + u32::from(truck));
                }
                if let Some((q, _)) = by.filter(|b| b.0 < n) { hurt[owner][q] += v; }
                if g.tick > 21600 && g.bots.get(&owner).is_some_and(|b| b.stance.get(&id) == Some(&Stance::Attack)) {
                    let what = by.map_or("nobody".into(), |b| g.entities.get(&b.1).and_then(|e| e.catalog_id.clone()).unwrap_or("somebody dead".into()));
                    *felled[owner].entry(what).or_default() += v;
                }
                let raider = by_raids && g.bots.get(&owner).is_some_and(|b| matches!(b.stance.get(&id), Some(Stance::Raid | Stance::Fall)));
                if trace == Some(owner) || raider {
                    let home = (f64::from(g.starts[owner].0) / 1000.0, f64::from(g.starts[owner].1) / 1000.0);
                    // On what errand the bot had sent the killer out.
                    let errand = by.and_then(|(q, id)| g.bots.get(&q)?.stance.get(&id).map(|s| format!("{s:?}")));
                    let own = g.bots.get(&owner).and_then(|b| b.stance.get(&id)).map(|s| format!("{s:?}"));
                    let what = by.and_then(|(_, id)| g.entities.get(&id)?.catalog_id.clone());
                    println!("  {:.2} {} ({}) by {} {:?} {} at {:.0} m", g.tick as f64 / 1800.0, catalog_id.as_deref().unwrap_or("?"), own.as_deref().unwrap_or("home"), what.as_deref().unwrap_or("?"), by, errand.as_deref().unwrap_or("home"), gap(home, (f64::from(spot.0) / 1000.0, f64::from(spot.1) / 1000.0)));
                }
                let real = building && d.is_some_and(|d| d["mine"].is_null() && d["obst"].is_null() && v >= 300);
                if real && first_bld[owner] == 0 { first_bld[owner] = g.tick; }
                if let Some(r) = raids[owner].last_mut().filter(|r| g.tick - r.last < 300) {
                    r.lost_blds += u32::from(real);
                    if !building { r.lost_army += v; }
                }
            }
        }
        for (k, (o, was)) in g.objectives.iter().zip(&mut flag).enumerate() {
            if o.owner != *was {
                if let Some(q) = o.owner {
                    prized += u32::from(Some(o.id) == prize);
                    first_site[q][0].get_or_insert((g.tick, format!("{:?}", o.kind)));
                    if between[q][k] { first_site[q][1].get_or_insert((g.tick, format!("{:?}", o.kind))); }
                    took[q] += 1;
                    if let Some(p) = *was {
                        gone[p] += 1;
                        swaps += u32::from(between[q][k] && between[p][k] && (7200..21600).contains(&g.tick));
                    }
                }
                *was = o.owner;
            }
        }
        if g.tick % 1800 == 0 {
            for i in 0..n {
                let [site, haul, works, all] = std::mem::take(&mut purse[i]);
                if [5, 8, 12].contains(&(g.tick / 1800)) {
                    purses[i].push(format!("{}:00 sites {site}, trucks {haul}, buildings {works}, other {}", g.tick / 1800, (all - site - haul - works).max(0)));
                }
            }
        }
        if g.tick % 10 == 0 {
            sailing.retain(|id, s| {
                let alive = g.entities.contains_key(id);
                if !alive { fleet[s.0][2] += u32::from(s.2 > 30.0); }
                alive
            });
            for e in g.entities.values().filter(|e| e.owner < n && e.kind == EntityKind::Unit && def(e).is_some_and(|d| on(&d["naval"]))) {
                if let Order::Move { x, z } | Order::AttackMove { x, z } = e.order {
                    let to = (f64::from(x) / 1000.0, f64::from(z) / 1000.0);
                    if sailing.get(&e.id).is_none_or(|s| gap(s.1, to) > 5.0) {
                        sailing.insert(e.id, (e.owner, to, f64::MAX));
                        fleet[e.owner][0] += 1;
                    }
                }
                if let Some(s) = sailing.get_mut(&e.id).filter(|s| s.2 > 30.0) {
                    s.2 = gap(at(e), s.1);
                    fleet[s.0][1] += u32::from(s.2 <= 30.0);
                }
            }
        }
        for i in 0..n {
            // Strikes from the air and by missile: a power that does damage starts to recharge.
            for s in &g.players[i].powers {
                let was = charge[i].insert(s.id.clone(), s.left).unwrap_or(s.left);
                if s.left > was && on(&GameCatalog::embedded().raw()["powers"][&s.id]["dmg"]) {
                    let foe = g.bots.get(&i).and_then(|b| b.foe).unwrap_or(i);
                    blows[i].push(Blow { from: g.tick, last: g.tick, foe, what: "strike", peak: 0 });
                }
            }
        }
        if g.tick % 10 == 0 {
            for s in shelled.iter_mut().filter(|s| s.fell.is_none() && g.tick < s.last + 1800) {
                for e in g.entities.values().filter(|e| e.owner == s.who && fights(e) && !s.before.contains(&e.id) && heads(e, s.at, &g)) {
                    s.sent.entry(arm(e)).or_insert((g.tick, BTreeSet::new())).1.insert(e.id);
                }
                if s.guns.iter().all(|id| !g.entities.contains_key(id)) { s.fell = Some(g.tick); }
            }
        }
        if let Some(b) = trail.and_then(|q| g.bots.get(&q)).filter(|_| g.tick % 300 == 0) {
            for what in [Stance::Attack, Stance::Raid, Stance::Fall] {
                let out: Vec<&Entity> = b.stance.iter().filter(|s| *s.1 == what).filter_map(|s| g.entities.get(s.0)).collect();
                if out.is_empty() { continue; }
                if let Some(to) = b.target.filter(|_| what == Stance::Attack) {
                    // How far each of them still has to go, and what he is doing.
                    let mut l: Vec<(i64, String)> = out.iter().map(|e| (gap(at(e), to) as i64, format!("{} {} {:?}", e.catalog_id.as_deref().unwrap_or("?"), e.hp * 100 / e.spec.hp.max(1), e.order).chars().take(70).collect())).collect();
                    l.sort();
                    println!("  {:.2} to go {:?} | {}", g.tick as f64 / 1800.0, l.iter().map(|x| x.0).collect::<Vec<_>>(), l.iter().step_by(l.len().div_ceil(5)).map(|x| x.1.clone()).collect::<Vec<_>>().join(" | "));
                }
                let k = out.len() as f64;
                let c = (out.iter().map(|e| at(e).0).sum::<f64>() / k, out.iter().map(|e| at(e).1).sum::<f64>() / k);
                let door = (0..n).filter(|&q| teams[q] != teams[trail.unwrap()]).flat_map(|q| g.entities.values().filter(move |e| e.owner == q && e.kind == EntityKind::Building).map(move |e| (gap(at(e), c), q))).min_by(|p, q| p.0.total_cmp(&q.0));
                println!("  {:.2} trail {what:?} {} units {:.1}k at ({:.0}, {:.0}), nearest door {:.0?}, foe {:?} call {:?} goal of {:?} target {:.0?} stage {:.0?}", g.tick as f64 / 1800.0, out.len(), out.iter().map(|e| cost(e)).sum::<i64>() as f64 / 1e3, c.0, c.1, door, b.foe, b.call, b.goal.and_then(|id| g.entities.get(&id)).map(|e| e.owner), b.target, b.stage);
            }
        }
        if g.tick % 30 == 0 {
            dropped.retain(|id, _| g.entities.contains_key(id));
            for e in g.entities.values().filter(|e| e.owner < n && fights(e)) {
                dropped.entry(e.id).or_insert_with(|| !g.entities.values().any(|b| b.owner == e.owner && b.kind == EntityKind::Building && gap(at(b), at(e)) < 45.0));
            }
            for foe in (0..n).filter(|&q| !g.players[q].defeated) {
                let doors: Vec<P> = g.entities.values().filter(|e| e.owner == foe && e.kind == EntityKind::Building && cost(e) >= 300 && role(e) != "derrick").map(at).collect();
                let mut there: BTreeMap<(usize, &'static str), i64> = BTreeMap::new();
                for e in g.entities.values().filter(|e| e.owner < n && teams[e.owner] != teams[foe] && fights(e) && doors.iter().any(|d| gap(*d, at(e)) < 60.0)) {
                    let d = def(e);
                    let what = if d.is_some_and(|d| on(&d["jet"])) { "jets" } else if d.is_some_and(|d| on(&d["naval"])) { "ships" } else if dropped.get(&e.id) == Some(&true) { "drop" } else { "ground" };
                    *there.entry((e.owner, what)).or_default() += cost(e);
                }
                for ((by, what), v) in there {
                    if v < if what == "ground" { 1000 } else { 500 } { continue; }
                    match blows[by].iter_mut().rev().find(|b| b.foe == foe && b.what == what && g.tick - b.last <= 600) {
                        Some(b) => (b.last, b.peak) = (g.tick, b.peak.max(v)),
                        None => blows[by].push(Blow { from: g.tick, last: g.tick, foe, what, peak: v }),
                    }
                }
            }
        }
        if let Some(w) = watch.filter(|_| g.tick % 600 == 0) {
            let own = || g.entities.values().filter(move |e| e.owner == w);
            println!("  {:.1} ${} hq {:?}", g.tick as f64 / 1800.0, g.players[w].credits, g.starts[w]);
            for e in own().filter(|e| role(e) == "builder" || e.kind == EntityKind::Building) {
                println!("      {} at ({:.0}, {:.0}) {:?}{}", e.catalog_id.as_deref().unwrap_or("?"), at(e).0, at(e).1, e.order, if e.construction.is_some() { ", unfinished" } else { "" });
            }
            if let Some(b) = g.bots.get(&w) {
                println!("      no room for {:?}, order {:?}", b.no_room, b.build_order);
            }
        }
        if g.tick < 30 * 600 && g.tick % 6 == 0 {
            // What gets hurt in the first ten minutes at home, and when a builder dies.
            for e in g.entities.values().filter(|e| e.owner < n) {
                let was = whole.insert(e.id, e.hp).unwrap_or(e.hp);
                if e.hp < was && first_hit[e.owner].is_none() && e.kind == EntityKind::Building || e.hp < was && matches!(role(e), "builder" | "hauler") && sent {
                    first_hit[e.owner] = first_hit[e.owner].or(Some(g.tick));
                    println!("  {:.2} seat {}: {} hit, {} of {} left", g.tick as f64 / 1800.0, e.owner, e.catalog_id.as_deref().unwrap_or("?"), e.hp, e.spec.hp);
                }
            }
        }
        if [5, 8, 12].contains(&(g.tick / 1800)) && g.tick % 1800 == 0 {
            // Sites held, those of them between the bases, and armed units standing at each of these.
            for i in 0..n {
                let own: Vec<(usize, &Objective)> = g.objectives.iter().enumerate().filter(|(_, o)| o.owner == Some(i)).collect();
                let mid: Vec<String> = own.iter().filter(|(k, _)| between[i][*k]).map(|(_, o)| g.entities.values().filter(|e| e.owner == i && fights(e) && f64::from(e.x - o.x).hypot(f64::from(e.z - o.z)) < 25_000.0).count().to_string()).collect();
                holds[i].push(format!("{}:{}/{} [{}]", g.tick / 1800, own.len(), mid.len(), mid.join(" ")));
            }
        }
        if g.tick % 300 == 0 && (7200..21600).contains(&g.tick) {
            for (k, o) in g.objectives.iter().enumerate() {
                if let Some(i) = o.owner.filter(|i| between[*i][k]) {
                    watched[i][0] += 1;
                    watched[i][1] += u32::from(g.entities.values().filter(|e| e.owner == i && fights(e) && f64::from(e.x - o.x).hypot(f64::from(e.z - o.z)) < 25_000.0).count() >= 2);
                }
            }
        }
        if g.tick % 300 == 0 && g.tick > 3600 {
            if let Some(o) = g.objectives.iter().find(|o| Some(o.id) == prize) {
                let there = o.owner.is_some_and(|q| g.entities.values().any(|e| e.owner == q && fights(e) && f64::from(e.x - o.x).hypot(f64::from(e.z - o.z)) < 25_000.0));
                bare = if there { 0 } else { bare + 10 };
                barest = barest.max(bare);
            }
        }
        if posts && g.tick % 1800 == 0 {
            for (q, b) in &g.bots {
                let there = |ids: &mut dyn Iterator<Item = &EntityId>| ids.filter_map(|id| g.entities.get(id)).map(|e| e.catalog_id.clone().unwrap_or_default()).collect::<Vec<_>>().join(" ");
                println!("  {} seat {q}: army {:.1}k, free {}, at posts [{}], out {:?}", g.tick / 1800, army[*q] as f64 / 1e3, g.entities.values().filter(|e| e.owner == *q && fights(e) && !b.stance.contains_key(&e.id)).count(), there(&mut b.sentries.keys()), b.parties.iter().map(|p| (p.site, p.hold, p.men.len(), p.escort.len())).collect::<Vec<_>>());
                // The same army by what it is doing.
                let mut of: BTreeMap<String, (i64, u32)> = BTreeMap::new();
                for e in g.entities.values().filter(|e| e.owner == *q && fights(e)) {
                    let d = def(e);
                    let has = |k: &str| d.is_some_and(|d| on(&d[k]));
                    let what = if has("jet") { "jets".into() } else if d.is_some_and(|d| d["auton"].is_array()) { "robots".into() } else if has("naval") { "ships".into() } else if has("sup") || has("carry") || has("income") { "support".into() } else {
                        match b.stance.get(&e.id) {
                            Some(s) => format!("{s:?}"),
                            None if i64::from(e.hp) * 10 <= i64::from(e.spec.hp) * 6 && cost(e) >= 400 => "free but hurt".into(),
                            None => "free".into(),
                        }
                    };
                    let k = of.entry(what).or_default();
                    *k = (k.0 + cost(e), k.1 + 1);
                }
                let guns: Vec<i64> = g.entities.values().filter(|e| e.owner == *q && e.kind == EntityKind::Building && e.spec.damage > 0 && e.construction.is_none()).map(cost).collect();
                println!("  {} seat {q} has {} guns, {:.1}k, and is: {}", g.tick / 1800, guns.len(), guns.iter().sum::<i64>() as f64 / 1e3, of.iter().map(|(k, v)| format!("{k} {:.1}k ({})", v.0 as f64 / 1e3, v.1)).collect::<Vec<_>>().join(", "));
            }
        }
        if g.tick % 60 == 0 {
            for q in flag.iter().flatten() { held[*q] += 2; }
            army.iter_mut().for_each(|v| *v = 0);
            for e in g.entities.values().filter(|e| e.owner < n && fights(e)) { army[e.owner] += cost(e); }
            for i in 0..n {
                if army[i] > peak[i].0 { peak[i] = (army[i], g.tick); }
                if g.players[i].defeated { continue; }
                let mut spots: Vec<P> = g.entities.values().filter(|e| e.owner == i && e.kind == EntityKind::Building && cost(e) >= 300).map(at).collect();
                let sites: Vec<P> = g.objectives.iter().filter(|o| o.owner == Some(i)).map(|o| (f64::from(o.x) / 1000.0, f64::from(o.z) / 1000.0)).collect();
                press[i].3 += 2 * sites.len() as u64;
                spots.extend(sites);
                let near: i64 = g.entities.values().filter(|e| e.owner < n && teams[e.owner] != teams[i] && fights(e) && spots.iter().any(|s| gap(*s, at(e)) < 40.0)).map(cost).sum();
                if near >= 700 {
                    if sent && g.tick > press[i].1 + 3600 {
                        println!("  {:.1} seat {i} had it quiet since {:.1}", g.tick as f64 / 1800.0, press[i].1 as f64 / 1800.0);
                    }
                    press[i].0 += 2;
                    press[i].1 = press[i].1.max(g.tick);
                } else if g.tick > 7200 {
                    press[i].2 = press[i].2.max(g.tick - press[i].1);
                }
                let doors: Vec<P> = g.entities.values().filter(|e| e.owner == i && e.kind == EntityKind::Building && cost(e) >= 300 && role(e) != "derrick").map(at).collect();
                let there = |e: &Entity, r: f64| doors.iter().any(|d| gap(*d, at(e)) < r);
                let v: i64 = g.entities.values().filter(|e| e.owner < n && teams[e.owner] != teams[i] && fights(e) && there(e, 40.0)).map(cost).sum();
                if v >= 1000 {
                    if visits[i].last().is_none_or(|r| g.tick - r.last > 600) {
                        let met = g.entities.values().filter(|e| e.owner == i && fights(e) && there(e, 45.0)).map(cost).sum();
                        visits[i].push(Visit { from: g.tick, last: g.tick, peak: 0, met, lost: lost[i] });
                    }
                    let r = visits[i].last_mut().unwrap();
                    (r.last, r.peak) = (g.tick, r.peak.max(v));
                }
                if let Some(q) = g.bots.get(&i).and_then(|b| b.foe) { on_whom[q] += 2; }
                let hq = g.entities.values().find(|e| e.owner == i && role(e) == "hq" && e.construction.is_none());
                lowest[i] = lowest[i].min(hq.map_or(0, |e| e.hp * 100 / e.spec.hp.max(1)));
                let home = hq.map_or((f64::from(g.starts[i].0) / 1000.0, f64::from(g.starts[i].1) / 1000.0), at);
                let mut by: BTreeMap<usize, i64> = BTreeMap::new();
                for e in g.entities.values().filter(|e| e.owner < n && teams[e.owner] != teams[i] && fights(e) && gap(at(e), home) < 60.0) { *by.entry(e.owner).or_default() += cost(e); }
                let v: i64 = by.values().sum();
                if v >= 1500 {
                    if raids[i].last().is_none_or(|r| g.tick - r.last > 900) {
                        raids[i].push(Assault { from: g.tick, ..Default::default() });
                    }
                    let r = raids[i].last_mut().unwrap();
                    r.last = g.tick;
                    r.peak = r.peak.max(v);
                    for (q, v) in by { let k = r.by.entry(q).or_default(); *k = (*k).max(v); }
                }
            }
        }
        if g.tick % 1800 == 0 {
            let row: Vec<String> = (0..n)
                .map(|i| if g.players[i].defeated { "out".into() } else {
                    let b = g.entities.values().filter(|e| e.owner == i && e.kind == EntityKind::Building).count();
                    let s = g.objectives.iter().filter(|o| o.owner == Some(i)).count();
                    let foe = g.bots.get(&i).and_then(|b| b.foe).map_or(String::new(), |q| format!(" >{q}"));
                    format!("a{:.1}k {b}b {s}s ${:.1}k in{:.1}k out{:.1}k{foe}", army[i] as f64 / 1e3, now[i] as f64 / 1e3, income[i] as f64 / 1e3, spent[i] as f64 / 1e3)
                })
                .collect();
            rows.push(format!("  {:>2} | {}", g.tick / 1800, row.join(" | ")));
            income.iter_mut().chain(&mut spent).for_each(|v| *v = 0);
        }
    }
    let m = |t: u64| t as f64 / 1800.0;
    let alive = (0..n).filter(|&i| !g.players[i].defeated).map(|i| teams[i]).collect::<BTreeSet<_>>().len();
    let how = if !g.over { "time" } else if alive > 1 { "points" } else { "knockout" };
    println!("{map} seed {seed} {} | {:.1} min {how}, winner {} | {:.2} ms a tick, worst {worst:.0} at tick {worst_at}", a[1], m(g.tick), g.win_team.map_or("-".into(), |t| teams.iter().position(|x| *x == t).map_or("-".into(), |i| i.to_string())), t0.elapsed().as_secs_f64() * 1000.0 / g.tick as f64);
    println!("  sites between the bases changed hands {swaps} times from 4 to 12 min");
    for ((q, id), (_, gone, fought)) in &outer {
        let when = |t: &Option<f64>| t.map_or("-".into(), |t| format!("{t:.1}"));
        println!("  outlying site {id} of {q} at 8:00: lost {}, enemies there {}", when(gone), when(fought));
    }
    let mut near: Vec<_> = strayed.values().filter(|s| s.0 < 80.0).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!("  errands given within 80 m of a person's headquarters: {} of {}{}", given.1.len(), given.0, given.1.iter().take(6).map(|s| format!(", {:.0} m at {:.1}", s.0, s.1)).collect::<String>());
    println!("  parties for sites near people's headquarters: {} under 45 m, {} under 80 m of {}{}", near.iter().filter(|s| s.0 < 45.0).count(), near.len(), strayed.len(), near.iter().take(6).map(|s| format!(", {:.0} m from {}'s at {:.1}", s.0, s.3, s.1)).collect::<String>());
    for (i, f) in felled.iter().enumerate().filter(|f| !f.1.is_empty()) {
        let mut l: Vec<_> = f.iter().collect();
        l.sort_by_key(|k| -k.1);
        println!("  waves of seat {i} fell from minute 12 to: {}", l.iter().take(9).map(|(k, v)| format!("{k} {:.1}k", **v as f64 / 1e3)).collect::<Vec<_>>().join(", "));
    }
    println!("  prize {:?} taken {prized} times, {barest} s at most without anybody of its holder's", g.objectives.iter().find(|o| Some(o.id) == prize).map(|o| format!("{:?} at {}, {}", o.kind, o.x / 1000, o.z / 1000)));
    slow.sort_by(|a, b| b.0.total_cmp(&a.0));
    for w in slow.iter().take(8) {
        println!("  slow tick {} ({:.1} min): {:.0} ms, of it {:.0} seat {} thinking, {:.0} the game", w.1, m(w.1), w.0, w.2, w.3, w.4);
    }
    for i in 0..n {
        let p = &g.players[i];
        let by = (0..n).max_by_key(|&q| hurt[i][q]).unwrap_or(0);
        println!(
            "  {i} {:<9} {} {:<8} out {:<5} first bld lost {:<5} hq low {:>3}% | lost {:>4.0}k (most to {by}) | army peak {:.0}k at {:.0}, now {:.0}k | cash {:.0}k | targeted {:.1} bot-min | pressed {:.1} min, longest quiet {:.1}, sites {:.1}",
            seats[i].0.key(), seats[i].2, p.general, p.out_at.map_or("-".into(), |t| format!("{:.1}", m(t))), if first_bld[i] > 0 { format!("{:.1}", m(first_bld[i])) } else { "-".into() }, lowest[i],
            lost[i] as f64 / 1e3, peak[i].0 as f64 / 1e3, m(peak[i].1), army[i] as f64 / 1e3, f64::from(bank[i]) / 1e3, f64::from(on_whom[i]) / 60.0,
            press[i].0 as f64 / 60.0, m(press[i].2), press[i].3 as f64 * 30.0 / p.out_at.unwrap_or(g.tick) as f64
        );
        let secs = p.out_at.unwrap_or(g.tick) as f64 / 30.0;
        let first = |k: usize| first_site[i][k].as_ref().map_or("never".into(), |(t, what)| format!("{:.2} {what}", m(*t)));
        println!("      guarded {} of {} | attacks 5 to 12 min: {}, biggest {:.1}k", watched[i][1], watched[i][0], raids[i].iter().filter(|r| (9000..21600).contains(&r.from)).count(), raids[i].iter().filter(|r| (9000..21600).contains(&r.from)).map(|r| r.peak).max().unwrap_or(0) as f64 / 1e3);
        let at_door: Vec<&Visit> = visits[i].iter().filter(|r| (9000..21600).contains(&r.from)).collect();
        let rest = at_door.windows(2).map(|w| w[1].from - w[0].last).min().unwrap_or(0) / 30;
        println!("      visits 5 to 12 min: {}, least rest {rest} s: {}", at_door.len(), at_door.iter().map(|r| format!("{:.1}-{:.1} {:.1}k on {:.1}k", m(r.from), m(r.last), r.peak as f64 / 1e3, r.met as f64 / 1e3)).collect::<Vec<_>>().join(", "));
        println!("      money a minute: {}", purses[i].join(" | "));
        if g.bots.contains_key(&i) {
            // From 5:00 to its end: how often, by what, and the longest it went without.
            let end = p.out_at.unwrap_or(g.tick);
            let (mut free, mut longest, mut list) = (9000u64, (0u64, 0u64), Vec::new());
            for b in blows[i].iter().filter(|b| b.last >= 9000) {
                if b.from > free && b.from - free > longest.0 { longest = (b.from - free, free); }
                free = free.max(b.last);
                list.push(format!("{:.1} {}>{} {:.1}k", m(b.from), b.what, b.foe, b.peak as f64 / 1e3));
            }
            if end > free && end - free > longest.0 { longest = (end - free, free); }
            let of = |what: &str| blows[i].iter().filter(|b| b.what == what && b.last >= 9000).count();
            println!("      at others' bases from 5:00: ground {}, drops {}, ships {}, jets {}, strikes {} | longest without {:.1} min from {:.1}", of("ground"), of("drop"), of("ships"), of("jets"), of("strike"), m(longest.0), m(longest.1));
            if sent { println!("        {}", list.join(", ")); }
        }
        if fleet[i][0] > 0 {
            println!("      ships: {} orders, {} got within 30 m, {} sunk before", fleet[i][0], fleet[i][1], fleet[i][2]);
        }
        println!("      first site {} | between the bases {} | held {}", first(0), first(1), holds[i].join(" | "));
        if let Some(r) = g.refused.get(&i).filter(|r| !r.is_empty()) {
            println!("      refused in a row: {}", r.iter().map(|(what, r)| format!("{what} {}", r.0)).collect::<Vec<_>>().join(", "));
        }
        println!("      sites: took {}, lost {} to others, held {:.1} on average, {} at the end", took[i], gone[i], f64::from(held[i]) / secs, flag.iter().filter(|f| **f == Some(i)).count());
        if humans.contains_key(&i) || verbose {
            for r in &raids[i] {
                println!("      attack {:.1}-{:.1} min: {:.1}k at the base from {:?}, took {} buildings and {:.1}k of army", m(r.from), m(r.last), r.peak as f64 / 1e3, r.by.iter().map(|(q, v)| format!("{q}:{:.1}k", *v as f64 / 1e3)).collect::<Vec<_>>(), r.lost_blds, r.lost_army as f64 / 1e3);
            }
        } else {
            let l: Vec<String> = raids[i].iter().map(|r| format!("{:.1}m {:.0}k -{}b", m(r.from), r.peak as f64 / 1e3, r.lost_blds)).collect();
            println!("      attacks: {}", l.join(", "));
        }
    }
    for s in &shelled {
        let say = |of: &BTreeMap<&'static str, (u64, BTreeSet<EntityId>)>| if of.is_empty() { "nothing".into() } else { of.iter().map(|(k, v)| format!("{} {k} after {:.0} s", v.1.len(), (v.0 - s.from) as f64 / 30.0)).collect::<Vec<_>>().join(", ") };
        println!("  shelled {:.1} {} by {} ({} guns, {} shots in {:.0} s): sent {} | shot at it {} | {}", m(s.from), seats[s.who].0.key(), seats[s.by].0.key(), s.guns.len(), s.shots, (s.last - s.from) as f64 / 30.0, say(&s.sent), say(&s.shot), s.fell.map_or("guns lived".into(), |t| format!("guns dead after {:.0} s", (t - s.from) as f64 / 30.0)));
    }
    for r in &trips {
        let end = r.back.map_or("still out".into(), |(t, v)| format!("back {:.1} with {:.1}k", m(t), v as f64 / 1e3));
        println!("  trip {:.1} {} {} of {:.1}k ({}) at {}: {:.0} m from a building at {:.1}, {:.1}k within 60 m at once, cost them {:.1}k, did {:.1}k {}b {}t, {end}", m(r.at), seats[r.by].0.key(), r.what, r.value as f64 / 1e3, r.ids.len(), r.foe, r.near.0, m(r.near.1), r.here as f64 / 1e3, if r.back.is_some() { r.cost } else { r.cost + lost[r.foe] } as f64 / 1e3, r.did.0 as f64 / 1e3, r.did.1, r.did.2);
    }
    if verbose {
        println!("{}", rows.join("\n"));
    }
}
