//! A full table of bots on an island map (Wake by default) with a landing report:
//! `cargo run --release --example wakeprobe [level] [minutes] [seed] [map] [faction for every seat]`.
use faultline_core::*;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let level: u8 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(2);
    let minutes: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(20);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    let map = args.get(4).map(String::as_str).unwrap_or("wake");
    let same = args.get(5).cloned();
    let fs: Vec<Faction> = Faction::PLAYABLE.into_iter().filter(|f| same.as_deref().is_none_or(|s| f.key() == s)).collect();
    let catalog = data::GameCatalog::embedded();
    let n = catalog.map(map).map_or(8, |m| m["players"].as_u64().unwrap_or(8) as usize);
    let mut g = Game::new_on_map(
        Config {
            seed,
            half_extent_milli: 1,
            players: (0..n).map(|i| PlayerConfig { faction: fs[i % fs.len()], team: i as u8, starting_credits: 6000 }).collect(),
        },
        map,
    )
    .unwrap();
    g.set_strategic_points(true);
    let start = std::time::Instant::now();
    let (mut craft, mut loaded, mut landed) = ([0; 8], [0; 8], [0; 8]);
    let mut ships: std::collections::BTreeSet<EntityId> = Default::default();
    while !g.over && g.tick < 30 * 60 * minutes {
        for p in 0..n {
            g.ai_step(p, level).unwrap();
        }
        g.step();
        for e in g.drain_events() {
            match e {
                GameEvent::UnitProduced { owner, unit_id, .. } if catalog.unit(&unit_id).is_some_and(|d| d["deck"] == 1) => craft[owner] += 1,
                GameEvent::Exited { id, carrier } if ships.contains(&carrier) => {
                    if let Some(u) = g.entities.get(&id) {
                        landed[u.owner] += 1
                    }
                }
                _ => {}
            }
        }
        if g.tick % 30 == 0 {
            for e in g.entities.values() {
                if e.catalog_id.as_deref().and_then(|id| catalog.unit(id)).is_some_and(|d| d["deck"] == 1) {
                    ships.insert(e.id);
                }
            }
            for e in g.entities.values() {
                if e.inside.is_some_and(|c| ships.contains(&c)) {
                    loaded[e.owner] = loaded[e.owner].max(g.entities.values().filter(|u| u.inside == e.inside).count());
                }
            }
        }
        if std::env::var("FL_SEAT").is_ok() && g.tick % (30 * 30) == 0 {
            let p: usize = std::env::var("FL_SEAT").unwrap().parse().unwrap();
            let mut names: std::collections::BTreeMap<String, usize> = Default::default();
            for e in g.entities.values().filter(|e| e.owner == p) {
                *names.entry(e.catalog_id.clone().unwrap_or_default()).or_default() += 1;
            }
            println!("{:.1} credits {} {:?}", g.tick as f64 / 1800.0, g.players[p].credits, names);
            let q: Vec<_> = g.entities.values().filter(|e| e.owner == p && !e.production.is_empty()).map(|e| (e.catalog_id.clone().unwrap_or_default(), e.production.len())).collect();
            println!("     power {}/{} making {:?}", g.players[p].power_use, g.players[p].power, q);
        }
        if g.tick % (30 * 300) == 0 {
            let count = |f: &dyn Fn(&Entity) -> bool| (0..n).map(|p| g.entities.values().filter(|e| e.owner == p && f(e)).count()).collect::<Vec<_>>();
            println!(
                "{:>4.1} min ({:.0} s real) units {:?} bld {:?} ships {:?} craft built {:?} most aboard {:?} landed {:?}",
                g.tick as f64 / 1800.0,
                start.elapsed().as_secs_f64(),
                count(&|e| e.kind == EntityKind::Unit),
                count(&|e| e.kind == EntityKind::Building),
                count(&|e| e.catalog_id.as_deref().and_then(|id| catalog.unit(id)).is_some_and(|d| d["naval"] == true)),
                craft,
                loaded,
                landed
            );
            let held = |p: usize| g.objectives.iter().filter(|o| o.owner == Some(p)).map(|o| o.kind.id()).collect::<Vec<_>>();
            println!("     held {:?} points {:?}", (0..n).map(held).collect::<Vec<_>>(), g.vp);
        }
    }
    println!("winner {:?} at {:.1} min, {:.0} s real", g.win_team, g.tick as f64 / 1800.0, start.elapsed().as_secs_f64());
}
