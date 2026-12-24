//! Bots under every general, each against every general of another nation:
//! how often it wins and which of its own units it fields. `genprobe [minutes] [seeds] [only,these,generals] [against,these]`
//! One seed pairs a general with the same five rivals each time, so compare generals with a shared last list.
use faultline_core::*;
use std::collections::BTreeMap;
use std::sync::Mutex;

#[derive(Default)]
struct Tally {
    games: u32,
    points: f64,
    own: BTreeMap<String, u32>,
    wrong: u32,
}

fn main() {
    let arg = |i: usize, d: u64| std::env::args().nth(i).and_then(|v| v.parse().ok()).unwrap_or(d);
    // TRACE=1 also prints both sides' money and forces every 40 s.
    let trace = std::env::var_os("TRACE").is_some();
    let (minutes, seeds) = (arg(1, 16), arg(2, 1));
    let cat = data::GameCatalog::embedded();
    let all = [Faction::Coalition, Faction::Meridian, Faction::Ashfall, Faction::Uk, Faction::Russia, Faction::Korea];
    let sides: Vec<Vec<(String, Faction)>> = all.into_iter().map(|f| Game::generals_of(f).into_iter().map(|g| (g, f)).collect()).collect();
    // Every general meets one general of each other nation per seed.
    let mut pairs = Vec::new();
    for s in 0..seeds as usize {
        for (n, side) in sides.iter().enumerate() {
            for (i, a) in side.iter().enumerate() {
                for b in n + 1..sides.len() {
                    pairs.push((a.clone(), sides[b][(i + b + s) % sides[b].len()].clone(), s as u32));
                }
            }
        }
    }
    // With a list, only the matches one of them plays in.
    if let Some(list) = std::env::args().nth(3) {
        pairs.retain(|(a, b, _)| list.split(',').any(|w| a.0.starts_with(w) || b.0.starts_with(w)));
    }
    if let (Some(only), Some(vs)) = (std::env::args().nth(3), std::env::args().nth(4)) {
        let pick = |list: &str| sides.iter().flatten().filter(|g| list.split(',').any(|w| w == g.0)).cloned().collect::<Vec<_>>();
        pairs = (0..seeds as u32).flat_map(|s| pick(&only).into_iter().flat_map(|a| pick(&vs).into_iter().map(move |b| (a.clone(), b, s))).collect::<Vec<_>>()).filter(|(a, b, _)| a.1 != b.1).collect();
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let tallies: Mutex<BTreeMap<String, Tally>> = Mutex::default();
    std::thread::scope(|s| {
        for _ in 0..3 {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let Some((a, b, seed)) = pairs.get(i) else { break };
                let player = |f: Faction, team| PlayerConfig { faction: f, team, starting_credits: 12000 };
                // Swap ends every other match.
                let (a, b) = if i % 2 == 0 { (a, b) } else { (b, a) };
                let config = Config { seed: 7 + i as u32 + seed * 1000, half_extent_milli: 1, players: vec![player(a.1, 0), player(b.1, 1)] };
                let mut g = Game::new_on_map(config, ["dustdevil", "crossroads"][i % 2]).expect("map loads");
                let names = [&a.0, &b.0];
                for (p, n) in names.iter().enumerate() {
                    g.set_general(p, n).expect("general");
                }
                let mut seen: [BTreeMap<u32, String>; 2] = Default::default();
                let mut wrong = [0; 2];
                while g.tick < 30 * 60 * minutes && !g.over {
                    for p in 0..2 {
                        g.ai_step(p, 3).unwrap();
                    }
                    g.step();
                    g.drain_events();
                    if trace && g.tick % 1200 == 0 {
                        for p in 0..2 {
                            let (mut army, mut n, mut bld) = (0.0, BTreeMap::<&str, u32>::new(), 0);
                            for e in g.entities.values().filter(|e| e.owner == p) {
                                let id = e.catalog_id.as_deref().unwrap_or("");
                                if e.kind == EntityKind::Building {
                                    bld += 1;
                                } else if let Some(d) = cat.unit(id) {
                                    *n.entry(id).or_default() += 1;
                                    army += if d["w"].is_object() { d["cost"].as_f64().unwrap_or(0.0) } else { 0.0 };
                                }
                            }
                            println!("T {i:2} {:4}s {:9} ${:6} army {army:6} bld {bld:2} {n:?}", g.tick / 30, names[p], g.players[p].credits);
                        }
                    }
                    if g.tick % 15 == 0 {
                        for e in g.entities.values().filter(|e| e.owner < 2 && e.kind == EntityKind::Unit) {
                            let id = e.catalog_id.as_deref().unwrap_or("");
                            match cat.unit(id).and_then(|d| d["gen"].as_str()) {
                                Some(own) if own == names[e.owner] => _ = seen[e.owner].insert(e.id, id.to_owned()),
                                Some(_) if !g.smart(e.owner) => wrong[e.owner] += 1,
                                _ => {}
                            }
                        }
                    }
                }
                let worth = |p: usize| -> f64 { g.entities.values().filter(|e| e.owner == p).filter_map(|e| cat.unit(e.catalog_id.as_deref()?).or_else(|| cat.building(e.catalog_id.as_deref()?))).filter_map(|d| d["cost"].as_f64()).sum() };
                let share = if g.players[0].defeated { 0.0 } else if g.players[1].defeated { 1.0 } else { worth(0) / (worth(0) + worth(1)).max(1.0) };
                println!("{:9} v {:9} {:4}s {:.2}", names[0], names[1], g.tick / 30, share);
                let mut t = tallies.lock().unwrap();
                for p in 0..2 {
                    let t = t.entry(names[p].clone()).or_default();
                    t.games += 1;
                    t.points += if p == 0 { share } else { 1.0 - share };
                    t.wrong += wrong[p];
                    for id in seen[p].values() {
                        *t.own.entry(id.clone()).or_default() += 1;
                    }
                }
            });
        }
    });
    for (n, t) in tallies.lock().unwrap().iter() {
        println!("GEN {n:10} {:2} games  score {:.2}  wrong {}  own {:?}", t.games, t.points / f64::from(t.games), t.wrong, t.own);
    }
}
