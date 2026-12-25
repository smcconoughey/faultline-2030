//! What heavy batteries do in bot matches: who takes them, what they fire at
//! and what it costs, and whether the same seed ends the same way.
//! `cargo run --release --example batteryprobe -- <map> <level> <seeds> [minutes]`,
//! or `-- salvo` for what one salvo does to a group, standing and moving.
use faultline_core::*;
use std::collections::BTreeMap;

#[derive(Default, Clone)]
struct Tally {
    taken: Vec<(u64, usize)>,
    salvos: u32,
    shells: u32,
    landed: u32,
    struck: u32,
    stopped: u32,
    kills: BTreeMap<String, u32>,
    worth: i64,
}

fn play(map: &str, level: u8, seed: u32, mins: u64, talk: bool) -> (u64, u64) {
    let fs = Faction::PLAYABLE;
    let c = GameCatalog::embedded();
    let n = c.map_layout(map).expect("map").players;
    let teams: Vec<u8> = c.raw()["maps"].as_array().and_then(|l| l.iter().find(|m| m["id"] == map)).and_then(|m| m["teams"].as_array()).map(|t| t.iter().map(|v| v.as_u64().unwrap() as u8).collect()).unwrap_or_else(|| (0..n).map(|i| 100 + i as u8).collect());
    let cfg = Config { seed, half_extent_milli: 1, players: (0..n).map(|i| PlayerConfig { faction: fs[(i + seed as usize) % 6], team: teams[i], starting_credits: 5000 }).collect() };
    let mut g = Game::new_on_map_at(cfg, map, &(0..n).map(Some).collect::<Vec<_>>()).unwrap();
    for i in 0..n {
        let gens = Game::generals_of(g.players[i].faction);
        if !gens.is_empty() {
            g.set_general(i, &gens[(seed as usize + i) % gens.len()]).ok();
        }
    }
    g.set_strategic_points(true);
    let mut t: BTreeMap<u32, Tally> = g.objectives.iter().filter(|o| o.gun.is_some()).map(|o| (o.id, Tally::default())).collect();
    let mut shells: BTreeMap<u32, u32> = BTreeMap::new();
    let (mut lost, mut all) = (0i64, 0u32);
    let mut near_base = i64::MAX;
    let mut trail = 0u64;
    let mut quiet = [0u64; 6];
    while !g.over && g.tick < mins * 1800 {
        for i in 0..n {
            g.ai_step(i, level).ok();
        }
        g.step();
        let mut fell: Vec<u32> = Vec::new();
        for e in g.drain_events() {
            match e {
                GameEvent::ObjectiveCaptured { id, owner } if t.contains_key(&id) => t.get_mut(&id).unwrap().taken.push((g.tick, owner)),
                GameEvent::BatteryFired { site, barrel, to, round, .. } => {
                    let s = t.get_mut(&site).unwrap();
                    s.shells += 1;
                    s.salvos += u32::from(barrel == 0);
                    shells.insert(round, site);
                    for p in &g.starts {
                        near_base = near_base.min(f64::from(p.0 - to.0).hypot(f64::from(p.1 - to.1)) as i64);
                    }
                }
                GameEvent::RoundDown { round, .. } => {
                    if let Some(s) = shells.remove(&round) { t.get_mut(&s).unwrap().stopped += 1; }
                }
                GameEvent::RoundLanded { round, hit, .. } => {
                    if let Some(s) = shells.remove(&round) {
                        fell.push(s);
                        let s = t.get_mut(&s).unwrap();
                        s.landed += 1;
                        s.struck += u32::from(hit);
                    }
                }
                GameEvent::EntityDestroyed { catalog_id, building, by, .. } => {
                    let d = catalog_id.as_deref().and_then(|id| if building { c.building(id) } else { c.unit(id) });
                    let cost = d.and_then(|d| d["cost"].as_i64()).unwrap_or(0);
                    lost += cost;
                    all += 1;
                    if let (Some((_, 0)), Some(s)) = (by, fell.first()) {
                        let s = t.get_mut(s).unwrap();
                        s.worth += cost;
                        *s.kills.entry(d.map_or("?".into(), |d| d["name"].as_str().unwrap_or("?").to_owned())).or_default() += 1;
                    }
                }
                _ => {}
            }
        }
        if g.tick % 30 == 0 {
            for id in t.keys() {
                quiet[g.battery_state(*id).unwrap() as usize] += 1;
            }
        }
        if g.tick % 900 == 0 {
            trail = trail.wrapping_mul(0x100000001b3) ^ g.fingerprint();
        }
    }
    if talk {
        println!("{map} seed {seed}: {:.1} min, over {}, lost ${lost} in {all}, nearest shell to a start {} m; seconds neutral/quiet/laying/firing/contested/hushed {quiet:?}", g.tick as f64 / 1800.0, g.over, near_base / 1000);
        for (id, s) in &t {
            let o = &g.objectives[*id as usize];
            let taken: Vec<String> = s.taken.iter().map(|(t, p)| format!("{:.1}m:{p}", *t as f64 / 1800.0)).collect();
            println!("  battery ({}, {}) taken {} | {} salvos, {} shells, {} landed, {} on target, {} shot down | killed ${} {:?}", o.x / 1000, o.z / 1000, taken.join(" "), s.salvos, s.shells, s.landed, s.struck, s.stopped, s.worth, s.kills);
        }
    }
    (trail, g.fingerprint())
}

/// One salvo, then the whole way through the circle, against a group in a
/// column on open ground, `off` metres from the guns at the nearest.
fn salvo(name: &str, unit: &str, n: i32, gap: i32, off: i32, moving: bool) {
    const RUNS: u32 = 16;
    let (mut shells, mut dead, mut hurt, mut lost, mut through, mut salvos) = (0, 0, 0, 0i64, 0, 0);
    let mut full = 0i64;
    for seed in 1..=RUNS {
        let cfg = Config { seed, half_extent_milli: 1, players: (0..8).map(|i| PlayerConfig { faction: Faction::PLAYABLE[i % 6], team: i as u8 % 2, starting_credits: 500_000 }).collect() };
        let mut g = Game::new_on_map_at(cfg, "frozenisles", &(0..8).map(Some).collect::<Vec<_>>()).unwrap();
        g.terrain = None;
        g.set_fog(false);
        // The bases stay, or everybody would be out of the game.
        g.entities.retain(|_, e| e.kind == EntityKind::Building);
        let bases: Vec<EntityId> = g.entities.keys().copied().collect();
        let o = g.objectives.iter_mut().find(|o| o.gun.is_some()).unwrap();
        o.owner = Some(0);
        let (site, x, z) = (o.id, o.x, o.z);
        o.gun.as_mut().unwrap().face = (0, 1000);
        // Loaded and settled first, then the group turns up.
        for _ in 0..330 { g.step(); }
        g.drain_events();
        let from = if moving { -150_000 } else { n * gap * 500 };
        for i in 0..n {
            g.command(1, Command::SpawnCatalogUnit { unit_id: unit.into(), x: x + from - i * gap * 1000, z: z + off * 1000 }).unwrap();
        }
        let ids: Vec<EntityId> = g.entities.keys().copied().filter(|id| !bases.contains(id)).collect();
        full += ids.iter().map(|id| i64::from(g.entities[id].hp)).sum::<i64>();
        if moving {
            g.command(1, Command::Move { ids: ids.clone(), x: x + 190_000, z: z + off * 1000 }).unwrap();
        }
        let (mut fired, mut down, mut counted) = (0, 0, false);
        for _ in 0..if moving { 60 * 30 } else { 20 * 30 } {
            g.step();
            for e in g.drain_events() {
                match e {
                    GameEvent::BatteryFired { site: s, barrel, .. } if s == site => { fired += 1; salvos += u32::from(barrel == 0); }
                    GameEvent::RoundLanded { .. } => down += 1,
                    _ => {}
                }
            }
            if down == 3 && !counted {
                counted = true;
                shells += fired;
                for id in &ids {
                    let hp = g.entities.get(id).map_or(0, |e| e.hp.max(0));
                    let max = GameCatalog::embedded().unit(unit).unwrap()["hp"].as_i64().unwrap();
                    dead += u32::from(hp <= 0);
                    hurt += u32::from(hp > 0 && i64::from(hp) * 2 < max);
                    lost += max - i64::from(hp);
                }
                if !moving { break; }
            }
            if moving && ids.iter().filter_map(|id| g.entities.get(id)).all(|e| e.x > x + 100_000) { break; }
        }
        through += ids.iter().filter(|id| g.entities.get(id).is_some_and(|e| e.hp > 0)).count();
    }
    let per = |v: u32| f64::from(v) / f64::from(RUNS);
    println!("{name:<22} {} at {off} m: one salvo ({:.1} shells) wrecks {:.1} of {n}, {:.1} more under half, {:.0}% of all health{}", if moving { "moving  " } else { "standing" }, per(shells), per(dead), per(hurt), lost as f64 * 100.0 / full as f64, if moving { format!("; all the way through: {:.1} salvos, {:.1} of {n} arrive", per(salvos), through as f64 / f64::from(RUNS)) } else { String::new() });
}

/// An enemy headquarters in reach: how much two minutes of fire take off it.
fn siege() {
    let cfg = Config { seed: 1, half_extent_milli: 1, players: (0..8).map(|i| PlayerConfig { faction: Faction::PLAYABLE[i % 6], team: i as u8 % 2, starting_credits: 5000 }).collect() };
    let mut g = Game::new_on_map_at(cfg, "frozenisles", &(0..8).map(Some).collect::<Vec<_>>()).unwrap();
    g.set_fog(false);
    let (x, z) = g.objectives.iter_mut().find(|o| o.gun.is_some()).map(|o| { o.owner = Some(0); (o.x, o.z) }).unwrap();
    let hq = g.entities.values().find(|e| e.owner == 1 && e.kind == EntityKind::Building).map(|e| e.id).unwrap();
    g.entities.retain(|_, e| e.kind == EntityKind::Building);
    let e = g.entities.get_mut(&hq).unwrap();
    (e.x, e.z) = (x, z + 70_000);
    let (name, full) = (e.catalog_id.clone().unwrap_or_default(), e.hp);
    for s in 1..=360 {
        for _ in 0..30 { g.step(); }
        let hp = g.entities.get(&hq).map_or(0, |e| e.hp);
        if s % 60 == 0 || hp <= 0 { println!("{name} ({full} health) after {s} s: {hp}"); }
        if hp <= 0 { break; }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a[0] == "salvo" {
        for moving in [false, true] {
            for off in [45, 80] {
                salvo("6 Abrams", "c_abrams", 6, 6, off, moving);
                salvo("6 T-72", "r_t72", 6, 6, off, moving);
                salvo("6 Bradley", "c_bradley", 6, 6, off, moving);
                salvo("6 Humvee", "c_humvee", 6, 6, off, moving);
                salvo("8 Rangers", "c_ranger", 8, 2, off, moving);
            }
        }
        siege();
        return;
    }
    let (map, level, seeds) = (&a[0], a[1].parse::<u8>().unwrap(), a[2].parse::<u32>().unwrap());
    let mins: u64 = a.get(3).and_then(|m| m.parse().ok()).unwrap_or(15);
    for seed in 1..=seeds {
        let one = play(map, level, seed, mins, true);
        if seed == 1 {
            let two = play(map, level, seed, mins, false);
            println!("  same seed again: {}", if one == two { "identical" } else { "DIFFERENT" });
        }
    }
}
