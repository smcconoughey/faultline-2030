//! Bots under every general: when each first fields its signature unit, how
//! many it builds, and what they do. `genprobe [minutes]`
use faultline_core::*;
use std::collections::BTreeSet;

fn main() {
    let minutes: u64 = std::env::args().nth(1).and_then(|v| v.parse().ok()).unwrap_or(14);
    let cat = data::GameCatalog::embedded();
    let gens: Vec<(String, Faction)> = [Faction::Coalition, Faction::Meridian, Faction::Ashfall, Faction::Uk, Faction::Russia, Faction::Korea]
        .into_iter()
        .flat_map(|f| Game::generals_of(f).into_iter().map(move |g| (g, f)))
        .collect();
    let pairs: Vec<_> = (0..gens.len() / 2).map(|i| (gens[i].clone(), gens[i + gens.len() / 2].clone())).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..3 {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let Some((a, b)) = pairs.get(i) else { break };
                let player = |f: Faction, team| PlayerConfig { faction: f, team, starting_credits: 12000 };
                let config = Config { seed: 7 + i as u32, half_extent_milli: 1, players: vec![player(a.1, 0), player(b.1, 1)] };
                let mut g = Game::new_on_map(config, "dustdevil").expect("map loads");
                let names = [&a.0, &b.0];
                for (p, n) in names.iter().enumerate() {
                    g.set_general(p, n).expect("general");
                }
                let sig = names.map(|n| cat.general(n).unwrap()["sig"].as_str().unwrap().to_owned());
                let mut seen: [BTreeSet<u32>; 2] = Default::default();
                let (mut first, mut shots, mut wrong) = ([0u64; 2], [0u32; 2], 0);
                while g.tick < 30 * 60 * minutes && !g.over {
                    for p in 0..2 {
                        g.ai_step(p, 3).unwrap();
                    }
                    g.step();
                    for ev in g.drain_events() {
                        if let GameEvent::Fired { by, .. } = ev {
                            for p in 0..2 {
                                shots[p] += u32::from(seen[p].contains(&by));
                            }
                        }
                    }
                    if g.tick % 15 == 0 {
                        for e in g.entities.values().filter(|e| e.owner < 2 && e.kind == EntityKind::Unit) {
                            let id = e.catalog_id.as_deref().unwrap_or("");
                            if id == sig[e.owner] {
                                if seen[e.owner].is_empty() {
                                    first[e.owner] = g.tick / 30;
                                }
                                seen[e.owner].insert(e.id);
                            } else if cat.unit(id).is_some_and(|d| d["gen"].is_string()) {
                                wrong += 1;
                            }
                        }
                    }
                }
                for p in 0..2 {
                    println!("{:10} {:10} built {:3} first {:4}s shots {:5} end {}s over {} wrong {}", names[p], sig[p], seen[p].len(), first[p], shots[p], g.tick / 30, g.over, wrong);
                }
            });
        }
    });
}
