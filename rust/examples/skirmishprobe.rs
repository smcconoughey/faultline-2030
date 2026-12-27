//! How good is a skirmish? Bot matches with the menu's own settings, as CSV.
//! `cargo run --release --example skirmishprobe -- <map> <factions> <levels> <seeds> [minutes]`
//! e.g. `dustdevil uk,russia 2,2 1-4`. Factions and levels go by start; levels are 0-3.
use faultline_core::*;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let map = &a[0];
    let fs: Vec<Faction> = a[1].split(',').map(|f| Faction::from_key(f).expect("faction")).collect();
    let lv: Vec<u8> = a[2].split(',').map(|l| l.parse().unwrap()).collect();
    let (lo, hi) = a[3].split_once('-').map_or_else(|| (1, a[3].parse().unwrap()), |(x, y)| (x.parse().unwrap(), y.parse::<u32>().unwrap()));
    let mins: u64 = a.get(4).and_then(|m| m.parse().ok()).unwrap_or(40);
    for seed in lo..=hi {
        let n = fs.len();
        let cfg = Config {
            seed,
            half_extent_milli: 1,
            players: (0..n).map(|i| PlayerConfig { faction: fs[i], team: 100 + i as u8, starting_credits: 5000 }).collect(),
        };
        let spots: Vec<Option<usize>> = (0..n).map(Some).collect();
        let mut g = Game::new_on_map_at(cfg, map, &spots).unwrap();
        for i in 0..n {
            let gens = Game::generals_of(fs[i]);
            if !gens.is_empty() {
                let k = (seed as usize + i) % gens.len();
                g.set_general(i, &gens[k]).ok();
            }
        }
        g.set_drops(true, seed);
        g.set_strategic_points(true);
        let (mut lost, mut idle, mut peak, mut powers) = (vec![0i64; n], vec![0u32; n], vec![0usize; n], vec![0; n]);
        let (mut first, mut last_loss, mut quiet, mut leads, mut lead) = (0u64, 0u64, 0u64, 0, None);
        while !g.over && g.tick < mins * 1800 {
            for i in 0..n {
                g.ai_step(i, lv[i]).ok();
            }
            g.step();
            for e in g.drain_events() {
                match e {
                    GameEvent::EntityDestroyed { owner, catalog_id, building, .. } if owner < n => {
                        let c = GameCatalog::embedded();
                        let d = catalog_id.as_deref().and_then(|id| if building { c.building(id) } else { c.unit(id) });
                        lost[owner] += d.and_then(|d| d["cost"].as_i64()).unwrap_or(0);
                        if first == 0 {
                            first = g.tick;
                        }
                        if g.tick > 5400 {
                            quiet = quiet.max(g.tick - last_loss.max(5400));
                        }
                        last_loss = g.tick;
                    }
                    GameEvent::PowerActivated { owner, .. } => powers[owner] += 1,
                    _ => {}
                }
            }
            if g.tick % 900 == 0 {
                let mut worth = vec![0i64; n];
                let mut army = vec![0usize; n];
                for e in g.entities.values().filter(|e| e.owner < n) {
                    let c = GameCatalog::embedded();
                    if let Some(d) = e.catalog_id.as_deref().and_then(|id| c.unit(id).or_else(|| c.building(id))) {
                        worth[e.owner] += d["cost"].as_i64().unwrap_or(0);
                    }
                    army[e.owner] += usize::from(e.kind == EntityKind::Unit && e.spec.damage > 0);
                }
                for i in 0..n {
                    peak[i] = peak[i].max(army[i]);
                    idle[i] += u32::from(g.players[i].credits > 6000 && !g.players[i].defeated);
                }
                let top = (0..n).max_by_key(|&i| worth[i]);
                if g.tick > 5400 && top != lead {
                    leads += u32::from(lead.is_some());
                    lead = top;
                }
            }
        }
        let win = g.win_team.filter(|_| g.over).map(|t| t as usize - 100);
        let standing = (0..n).filter(|&i| !g.players[i].defeated).count();
        println!(
            "{map},{seed},{},{},{},{:.1},{},{:.1},{:.1},{leads},{},{},{},{},{}",
            a[1].replace(',', "/"),
            a[2].replace(',', "/"),
            win.map_or("-".into(), |w| format!("{}:{}", w, fs[w].key())),
            g.tick as f64 / 1800.0,
            if !g.over { "timeout" } else if standing > 1 { "points" } else { "knockout" },
            first as f64 / 1800.0,
            quiet as f64 / 1800.0,
            join(&lost),
            join(&idle),
            join(&peak),
            join(&powers),
            standing
        );
    }
}

fn join<T: std::fmt::Display>(v: &[T]) -> String {
    v.iter().map(T::to_string).collect::<Vec<_>>().join("/")
}
