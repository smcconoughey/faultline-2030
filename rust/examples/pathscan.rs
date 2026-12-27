//! Movement health report for a bot match: ground units that are told to go
//! somewhere and do not, stand in a building, stand on blocked ground or sit
//! on top of each other.
//! `cargo run --release --example pathscan [map] [minutes] [seed] [f0,f1,..]`
//! (`FL_MAX_STUCK=<percent>` makes it fail above that share of stuck time,
//! `FL_NO_WALLS=1` lets everybody drive through the sites, to compare)
use faultline_core::sim::footprint::{half_of, Footprint};
use faultline_core::*;
use std::collections::BTreeMap;

fn faction(s: &str) -> Faction {
    match s.chars().next() {
        Some('m') => Faction::Meridian,
        Some('a') => Faction::Ashfall,
        _ => Faction::Coalition,
    }
}

fn goal(o: &Order) -> Option<(&'static str, Option<(i32, i32)>)> {
    Some(match o {
        Order::Move { x, z } => ("move", Some((*x, *z))),
        Order::AttackMove { x, z, .. } => ("amove", Some((*x, *z))),
        Order::Haul { phase: HaulPhase::ToPile, .. } => ("haul>pile", None),
        Order::Haul { phase: HaulPhase::ToDropoff, .. } => ("haul>drop", None),
        _ => return None,
    })
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let map = a.get(1).map(String::as_str).unwrap_or("dustdevil");
    let mins: u64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(15);
    let seed: u32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    let fs: Vec<Faction> = a.get(4).map(String::as_str).unwrap_or("c,m").split(',').map(faction).collect();
    let cat = GameCatalog::embedded();
    let players = fs.iter().enumerate().map(|(i, f)| PlayerConfig { faction: *f, team: i as u8, starting_credits: 5000 }).collect();
    let mut g = Game::new_on_map(Config { seed, half_extent_milli: 1, players }, map).unwrap();
    let walls = g.terrain.as_ref().map_or(Vec::new(), |t| t.walls.clone());
    if let Some(t) = g.terrain.as_mut().filter(|_| std::env::var("FL_NO_WALLS").is_ok()) {
        t.walls.clear();
    }
    let (mut site_secs, mut busy) = (0u64, std::time::Duration::ZERO);
    // id -> (x, z, seconds without moving 1 m while on a movement order)
    let mut still: BTreeMap<EntityId, (i32, i32, u32)> = BTreeMap::new();
    let (mut unit_secs, mut stuck_secs, mut roof_secs, mut rock_secs, mut pile_secs) = (0u64, 0u64, 0u64, 0u64, 0u64);
    let mut worst: BTreeMap<EntityId, (u32, String)> = BTreeMap::new();
    let mut by_kind: BTreeMap<String, u64> = BTreeMap::new();
    while !g.over && g.tick < mins * 1800 {
        for i in 0..fs.len() {
            g.ai_step(i, 2).ok();
        }
        let t = std::time::Instant::now();
        g.step();
        busy += t.elapsed();
        if g.tick % 30 != 0 {
            continue;
        }
        g.drain_events();
        let t = g.terrain.clone();
        let roofs: Vec<Footprint> = g
            .entities
            .values()
            .filter(|e| e.kind == EntityKind::Building && e.construction.is_none())
            .filter_map(|e| {
                let d = cat.building(e.catalog_id.as_deref()?)?;
                let half = half_of(d);
                (half > 0 && d["soft"].is_null() && d["bait"].is_null()).then(|| Footprint::new(e.x, e.z, half, e.facing))
            })
            .collect();
        let ground: Vec<&Entity> = g
            .entities
            .values()
            .filter(|e| e.kind == EntityKind::Unit && e.hp > 0 && e.inside.is_none() && !e.parked && e.spec.class != UnitClass::Aircraft && !airborne(e) && !sim::naval::is_naval(e))
            .collect();
        for e in &ground {
            unit_secs += 1;
            let id = e.catalog_id.clone().unwrap_or_default();
            if roofs.iter().any(|f| f.contains(e.x, e.z, -300)) {
                roof_secs += 1;
                *by_kind.entry(format!("roof {id}")).or_default() += 1;
            }
            if walls.iter().any(|f| f.contains(e.x, e.z, -300)) {
                site_secs += 1;
                *by_kind.entry(format!("in a site {id}")).or_default() += 1;
            }
            if let Some(t) = &t {
                let (cx, cz) = t.world_cell(e.x, e.z);
                if !t.walkable_cell(cx, cz, e.spec.class == UnitClass::Infantry) {
                    rock_secs += 1;
                    *by_kind.entry(format!("rock {id}")).or_default() += 1;
                }
            }
            let Some((kind, to)) = goal(&e.order) else {
                still.remove(&e.id);
                continue;
            };
            let near = to.is_some_and(|(x, z)| (i64::from(x - e.x).pow(2) + i64::from(z - e.z).pow(2)) < 6000i64.pow(2));
            let s = still.entry(e.id).or_insert((e.x, e.z, 0));
            if (i64::from(s.0 - e.x).pow(2) + i64::from(s.1 - e.z).pow(2)) > 1000i64.pow(2) || near {
                *s = (e.x, e.z, 0);
            } else {
                s.2 += 1;
                if s.2 == 20 && std::env::var("FL_DUMP").is_ok() {
                    println!("t={} {id} #{} ({},{}) {:?} path {:?} idx {} stuck {}/{} retry {}", g.tick / 30, e.id, e.x, e.z, e.order, e.path.iter().take(4).collect::<Vec<_>>(), e.path_index, e.stuck, e.stuck_tries, e.path_retry);
                    for b in g.entities.values().filter(|b| b.id != e.id) {
                        let d = ((i64::from(b.x - e.x).pow(2) + i64::from(b.z - e.z).pow(2)) as f64).sqrt() / 1000.0;
                        if d < if b.kind == EntityKind::Building { 12.0 } else { 5.0 } {
                            println!("    {:?} {} #{} ({},{}) facing {} d {:.1} {:?}", b.kind, b.catalog_id.as_deref().unwrap_or(""), b.id, b.x, b.z, b.facing, d, if b.kind == EntityKind::Unit { Some(&b.order) } else { None });
                        }
                    }
                    if let Some(t) = &t {
                        let (cx, cz) = t.world_cell(e.x, e.z);
                        for dz in -4..=4 {
                            let row: String = (-4..=4).map(|dx| if t.walkable_cell(cx + dx, cz + dz, false) { '.' } else { '#' }).collect();
                            println!("    {row}");
                        }
                    }
                }
                if s.2 >= 4 {
                    stuck_secs += 1;
                    *by_kind.entry(format!("stuck {kind} {id}")).or_default() += 1;
                    let w = worst.entry(e.id).or_insert((0, String::new()));
                    if s.2 > w.0 {
                        *w = (s.2, format!("{id} {kind} at ({:.0},{:.0}) to {:?} t={}s", e.x as f64 / 1000.0, e.z as f64 / 1000.0, to.map(|(x, z)| (x / 1000, z / 1000)), g.tick / 30));
                    }
                }
            }
        }
        for (i, p) in ground.iter().enumerate() {
            for q in &ground[i + 1..] {
                if (i64::from(p.x - q.x).pow(2) + i64::from(p.z - q.z).pow(2)) < 400i64.pow(2) {
                    pile_secs += 1;
                }
            }
        }
    }
    let pct = |n: u64| n as f64 * 100.0 / unit_secs.max(1) as f64;
    println!(
        "{map} seed {seed} {:.1} min: unit-seconds {unit_secs}, stuck {:.2}%, under a roof {:.2}%, on blocked ground {:.2}%, stacked pairs {:.2}%, in a site {:.2}%, {:.2} ms a step, sites held {}",
        g.tick as f64 / 1800.0,
        pct(stuck_secs),
        pct(roof_secs),
        pct(rock_secs),
        pct(pile_secs),
        pct(site_secs),
        busy.as_secs_f64() * 1000.0 / g.tick.max(1) as f64,
        g.objectives.iter().filter(|o| o.owner.is_some()).count()
    );
    let mut k: Vec<_> = by_kind.into_iter().collect();
    k.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    for (name, n) in k.iter().take(14) {
        println!("  {n:>6}  {name}");
    }
    let mut w: Vec<_> = worst.into_values().collect();
    w.sort_by_key(|(n, _)| std::cmp::Reverse(*n));
    for (n, s) in w.iter().take(10) {
        println!("  stuck {n:>4}s  {s}");
    }
    // FL_MAX_STUCK=<percent>: fail (for CI) when units spend more time stuck.
    if let Some(max) = std::env::var("FL_MAX_STUCK").ok().and_then(|v| v.parse::<f64>().ok()) {
        if pct(stuck_secs) > max {
            eprintln!("FAIL: stuck {:.2}% is over {max}%", pct(stuck_secs));
            std::process::exit(1);
        }
    }
}
