//! Do bots cope with a map on several levels? Plays bot matches and prints, per
//! minute, what stands where: `cargo run --release --example heightprobe -- <map> <level> <seeds> [minutes]`
use faultline_core::*;
use std::collections::BTreeMap;
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (map, level, seeds) = (&a[0], a[1].parse::<u8>().unwrap(), a[2].parse::<u32>().unwrap());
    let mins: u64 = a.get(3).and_then(|m| m.parse().ok()).unwrap_or(25);
    let fs = [Faction::Uk, Faction::Russia, Faction::Coalition, Faction::Korea, Faction::Uk, Faction::Russia, Faction::Coalition, Faction::Korea];
    let n = GameCatalog::embedded().map_layout(map).expect("map").players;
    for seed in 1..=seeds {
        let cfg = Config { seed, half_extent_milli: 1, players: (0..n).map(|i| PlayerConfig { faction: fs[(i + seed as usize) % 8], team: 100 + i as u8, starting_credits: 5000 }).collect() };
        let mut g = Game::new_on_map_at(cfg, map, &(0..n).map(Some).collect::<Vec<_>>()).unwrap();
        g.set_strategic_points(true);
        let mut was: BTreeMap<EntityId, (i32, i32)> = BTreeMap::new();
        let (mut slow, mut lost, mut far) = (0f64, vec![0u32; n], vec![0u32; n]);
        let t0 = Instant::now();
        while !g.over && g.tick < mins * 1800 {
            let t = Instant::now();
            for i in 0..n {
                g.ai_step(i, level).ok();
            }
            g.step();
            slow = slow.max(t.elapsed().as_secs_f64() * 1000.0);
            for e in g.drain_events() {
                if let GameEvent::EntityDestroyed { owner, .. } = e {
                    if owner < n { lost[owner] += 1; }
                }
            }
            if g.tick % 600 == 0 {
                let h = |x: i32, z: i32| g.terrain_height_at(x, z).unwrap_or(0.0);
                let ground: Vec<&Entity> = g.entities.values().filter(|e| e.owner < n && e.kind == EntityKind::Unit && e.inside.is_none() && e.spec.class != UnitClass::Aircraft).collect();
                // Under way for 20 s without getting anywhere.
                let held: Vec<&&Entity> = ground.iter().filter(|e| matches!(e.order, Order::Move { .. } | Order::AttackMove { .. } | Order::Haul { phase: HaulPhase::ToPile | HaulPhase::ToDropoff, .. }) && was.get(&e.id).is_some_and(|w| (w.0 - e.x).abs().max((w.1 - e.z).abs()) < 1500)).collect();
                let crowd = held.iter().map(|e| held.iter().filter(|o| (o.x - e.x).abs().max((o.z - e.z).abs()) < 9000).count()).max().unwrap_or(0);
                for e in &ground {
                    for (q, s) in g.starts.iter().enumerate() {
                        if g.players[q].team != g.players[e.owner].team && e.spec.damage > 0 && f64::from(e.x - s.0).hypot(f64::from(e.z - s.1)) < 48_000.0 { far[e.owner] += 1; }
                    }
                }
                if g.tick % 3600 == 0 {
                    let per: Vec<String> = (0..n).map(|i| {
                        let b: Vec<&Entity> = g.entities.values().filter(|e| e.owner == i && e.kind == EntityKind::Building).collect();
                        let low = b.iter().filter(|e| h(e.x, e.z) < h(g.starts[i].0, g.starts[i].1) - 4.5).count();
                        let guns = b.iter().filter(|e| e.spec.damage > 0).count();
                        format!("{}b({low} low,{guns} guns) {}u ${}", b.len(), ground.iter().filter(|e| e.owner == i).count(), g.players[i].credits)
                    }).collect();
                    println!("  {:>2} min {} | held {} crowd {crowd}", g.tick / 1800, per.join(" | "), held.len());
                    if crowd >= 5 {
                        for e in held.iter().take(6) { println!("     {:?} ({},{}) h{:.0} {:?}", e.catalog_id.as_deref().unwrap_or(""), e.x / 1000, e.z / 1000, h(e.x, e.z), e.order); }
                    }
                }
                was = ground.iter().map(|e| (e.id, (e.x, e.z))).collect();
            }
        }
        // Same number, same match: to compare two builds on maps where nothing should change.
        let same = g.entities.values().fold(0xcbf29ce484222325u64, |k, e| [e.id as u64, e.x as u64, e.z as u64, e.hp as u64].iter().fold(k, |k, v| (k ^ v).wrapping_mul(0x100000001b3)));
        let wells: Vec<usize> = (0..n).map(|i| g.objectives.iter().filter(|o| o.owner == Some(i)).count()).collect();
        println!("  sites held {wells:?}, state {same:x}");
        println!("{map} seed {seed}: {:.1} min, winner {:?}, over {}, lost {lost:?}, seen in enemy base {far:?}, {:.2} ms a tick, worst {slow:.0}", g.tick as f64 / 1800.0, g.win_team, g.over, t0.elapsed().as_secs_f64() * 1000.0 / g.tick as f64);
    }
}
