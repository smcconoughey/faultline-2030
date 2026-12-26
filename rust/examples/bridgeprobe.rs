//! Brings down (or hurts) every bridge of every map and sends each kind of
//! builder at it from every bank and from every start, and says who never
//! got it done: `cargo run --release --example bridgeprobe [map] [unit,unit]`.
//! With `bots [map] [level]` two bots play, and after four minutes the bridge
//! next to each one's base falls: how long until it stands again.
use faultline_core::*;
use std::collections::BTreeMap;

const SECS: u64 = 240;

fn spawn(g: &mut Game, unit: &str, x: i32, z: i32) -> Option<EntityId> {
    g.players[0].credits = 50_000;
    g.command(0, Command::SpawnCatalogUnit { unit_id: unit.into(), x, z }).ok()?;
    g.entities.keys().max().copied()
}

/// One stretch of open ground beside the deck for each piece of land it touches.
fn banks(g: &Game, i: usize) -> Vec<(i32, i32)> {
    let t = g.terrain.as_ref().unwrap();
    let n = t.n as i32;
    let land = |x: i32, z: i32| x >= 0 && z >= 0 && x < n && z < n && t.walkable_cell(x, z, false) && !t.bridge_cell(x, z);
    let mut seen: BTreeMap<(i32, i32), usize> = BTreeMap::new();
    let mut out: Vec<Vec<(i32, i32)>> = Vec::new();
    for &c in &g.bridges[i].cells {
        let (x, z) = (c as i32 % n, c as i32 / n);
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let f = (x + dx, z + dz);
            if !land(f.0, f.1) || seen.contains_key(&f) {
                continue;
            }
            // Twelve cells of it: enough to stand back a little.
            let k = out.len();
            let mut ring = vec![f];
            seen.insert(f, k);
            let mut all = vec![f];
            for _ in 0..12 {
                let mut next = Vec::new();
                for (x, z) in ring {
                    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let q = (x + dx, z + dz);
                        if land(q.0, q.1) && !seen.contains_key(&q) {
                            seen.insert(q, k);
                            next.push(q);
                        }
                    }
                }
                all.extend(&next);
                ring = next;
            }
            out.push(all);
        }
    }
    out.iter().filter(|a| a.len() > 8).map(|a| *a.last().unwrap()).map(|(x, z)| t.cell_center(x, z)).collect()
}

fn bots(map: &str, level: u8) {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let sides: Vec<(String, Faction)> = Faction::PLAYABLE.into_iter().flat_map(|f| {
        let all = Game::generals_of(f);
        let auto = all.iter().find(|g| *g == "c_auto").cloned();
        all.into_iter().take(1).chain(auto).map(move |g| (g, f)).collect::<Vec<_>>()
    }).collect();
    std::thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let Some((name, f)) = sides.get(i) else { break };
                let foe = sides[(i + 2) % sides.len()].clone();
                let n = data::GameCatalog::embedded().map(map).map_or(2, |m| m["players"].as_u64().unwrap_or(2) as usize);
                let player = |p: usize| PlayerConfig { faction: if p == 0 { *f } else { foe.1 }, team: p as u8, starting_credits: 12_000 };
                let mut g = Game::new_on_map(Config { seed: 5 + i as u32, half_extent_milli: 1, players: (0..n.min(2)).map(player).collect() }, map).expect("map");
                g.set_general(0, name).unwrap();
                g.set_general(1, &foe.0).unwrap();
                let play = |g: &mut Game| {
                    (0..2).for_each(|p| _ = g.ai_step(p, level));
                    g.step();
                    g.drain_events();
                };
                while g.tick < 30 * 240 && !g.over {
                    play(&mut g);
                }
                let home = g.starts[0];
                let far = |p: (i32, i32)| f64::hypot((p.0 - home.0) as f64, (p.1 - home.1) as f64);
                let Some(b) = (0..g.bridges.len()).min_by_key(|&b| far(g.bridges[b].at) as i64) else { break };
                let share = far(g.bridges[b].at) / far(g.starts[1]);
                g.bridges[b].hp = 1;
                let at = g.bridges[b].at;
                let by = spawn(&mut g, "c_paladin", home.0 + 12_000, home.1).expect("gun");
                g.entities.get_mut(&by).unwrap().spec.range_milli = 2_000_000;
                let _ = g.command(0, Command::Bridge { ids: vec![by], bridge: b as u32, repair: false });
                while !g.bridges[b].down && g.tick < 30 * 260 {
                    play(&mut g);
                }
                g.entities.remove(&by);
                g.players[0].credits = 4000;
                let (t0, mut sent) = (g.tick, None);
                while g.bridges[b].down && g.tick < t0 + 30 * 420 && !g.over {
                    play(&mut g);
                    if sent.is_none() && g.entities.values().any(|e| e.owner == 0 && matches!(e.order, Order::Bridge { repair: true, .. })) {
                        sent = Some((g.tick - t0) / 30);
                    }
                }
                let builders = g.entities.values().filter(|e| e.owner == 0 && e.catalog_id.as_deref().and_then(|c| data::GameCatalog::embedded().unit(c)).is_some_and(|d| d["role"] == "builder")).count();
                println!("{name:9} level {level} {map} #{b} at {},{} ({share:.2} of the way): sent after {sent:?} s, {} after {} s; {builders} builders, ${}, over {}", at.0 / 1000, at.1 / 1000, if g.bridges[b].down { "STILL DOWN" } else { "up" }, (g.tick - t0) / 30, g.players[0].credits, g.over);
            });
        }
    });
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("bots") {
        let arg = |i| std::env::args().nth(i);
        return bots(&arg(2).unwrap_or("deathvalley".into()), arg(3).and_then(|l| l.parse().ok()).unwrap_or(3));
    }
    let only = std::env::args().nth(1).filter(|m| m != "all");
    let units = std::env::args().nth(2).unwrap_or("c_dozer,k_worker".into());
    let cat = data::GameCatalog::embedded();
    let maps: Vec<String> = cat.raw()["maps"].as_array().unwrap().iter().filter_map(|m| m["id"].as_str().map(String::from)).collect();
    let (mut tries, mut fails) = (0, 0);
    for map in maps.iter().filter(|m| only.as_ref().is_none_or(|o| o == *m)) {
        let n = cat.map(map).map_or(2, |m| m["players"].as_u64().unwrap_or(2) as usize);
        let config = Config { seed: 1, half_extent_milli: 1, players: (0..n).map(|i| PlayerConfig { faction: Faction::PLAYABLE[0], team: i as u8, starting_credits: 6000 }).collect() };
        let Ok(mut g0) = Game::new_on_map(config, map) else { continue };
        if g0.bridges.is_empty() {
            continue;
        }
        g0.set_fog(false);
        // Nobody shoots: this is about getting there.
        g0.entities.values_mut().filter(|e| e.owner != 0).for_each(|e| e.spec.damage = 0);
        println!("{map}: {} bridges, {} starts", g0.bridges.len(), g0.starts.len());
        for i in 0..g0.bridges.len() {
            let mut from: Vec<(String, (i32, i32))> = banks(&g0, i).into_iter().enumerate().map(|(k, p)| (format!("bank{k}"), p)).collect();
            from.extend(g0.starts.iter().enumerate().map(|(k, s)| (format!("start{k}"), (s.0 + 14_000, s.1 + 14_000))));
            for down in [true, false] {
                for unit in units.split(',') {
                    let mut line = String::new();
                    for (name, at) in &from {
                        let mut g = g0.clone();
                        let Some(id) = spawn(&mut g, unit, at.0, at.1) else {
                            line += &format!(" {name} NO SPAWN");
                            continue;
                        };
                        if down {
                            // As if shelled: through the rules, so that the deck really goes.
                            let by = spawn(&mut g, "c_paladin", at.0, at.1);
                            g.bridges[i].hp = 1;
                            g.bridges[i].paid = 1;
                            if let Some(by) = by {
                                g.entities.get_mut(&by).unwrap().spec.range_milli = 2_000_000;
                                let _ = g.command(0, Command::Bridge { ids: vec![by], bridge: i as u32, repair: false });
                                for _ in 0..90 {
                                    if g.bridges[i].down {
                                        break;
                                    }
                                    g.step();
                                }
                                g.entities.remove(&by);
                            }
                            if !g.bridges[i].down {
                                line += &format!(" {name} STANDS");
                                continue;
                            }
                        } else {
                            g.bridges[i].hp /= 2;
                            g.bridges[i].paid = g.bridges[i].hp;
                        }
                        tries += 1;
                        let t0 = g.tick;
                        let ok = g.command(0, Command::Bridge { ids: vec![id], bridge: i as u32, repair: true });
                        while ok.is_ok() && g.bridges[i].needs_work() && g.tick < t0 + SECS * 30 && g.entities.contains_key(&id) {
                            let t = g.tick;
                            g.step();
                            assert!(g.tick > t, "the match is over");
                        }
                        let secs = (g.tick - t0) / 30;
                        if g.bridges[i].needs_work() {
                            fails += 1;
                            let e = g.entities.get(&id);
                            let t = g.terrain.as_ref().unwrap();
                            let gap = |e: &Entity| {
                                g.bridges[i].cells.iter().map(|&c| t.cell_center((c as usize % t.n) as i32, (c as usize / t.n) as i32)).map(|p| f64::hypot((p.0 - e.x) as f64, (p.1 - e.z) as f64) / 1000.0).fold(1e9, f64::min)
                            };
                            line += &format!(" {name} FAILED({ok:?}, {} m off, went {:.0} m, hp {}%)", e.map_or(-1.0, |e| gap(e).round()), e.map_or(-1.0, |e| f64::hypot((e.x - at.0) as f64, (e.z - at.1) as f64) / 1000.0), g.bridges[i].hp * 100 / g.bridges[i].max_hp);
                        } else {
                            line += &format!(" {name} {secs}s");
                        }
                    }
                    println!("  #{i} at {},{} {} {unit}:{line}", g0.bridges[i].at.0 / 1000, g0.bridges[i].at.1 / 1000, if down { "down" } else { "hurt" });
                }
            }
        }
    }
    println!("{tries} tries, {fails} never done");
}
