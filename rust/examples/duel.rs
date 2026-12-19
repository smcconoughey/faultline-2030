//! Even-money skirmish: `duel <factionA> <unitA> <factionB> <unitB> [budget]`.
//! Spawns as many of each as the budget buys, face to face, and fights to the end.
//! The two spots are not equal ground (the east side wins mirror fights), so
//! run both orders, or set FL_FLIP=1 to swap the spots.
use faultline_core::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let fa = Faction::from_key(&a[1]).unwrap();
    let fb = Faction::from_key(&a[3]).unwrap();
    let budget: f64 = a.get(5).and_then(|s| s.parse().ok()).unwrap_or(4000.0);
    let cat = data::GameCatalog::embedded();
    let mut g = Game::new_on_map(
        Config {
            seed: 3,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig {
                    faction: fa,
                    team: 0,
                    starting_credits: 0,
                },
                PlayerConfig {
                    faction: fb,
                    team: 1,
                    starting_credits: 0,
                },
            ],
        },
        "dustdevil",
    )
    .unwrap();
    g.set_fog(false);
    let t = g.terrain.clone().unwrap();
    let spot = |dx: i32, i: i32| {
        let (cx, cz) = t.world_cell(dx, 40_000 + (i % 6) * 2500);
        let (cx, cz) = t.nearest_walkable(cx, cz, false, 30).unwrap();
        t.cell_center(cx, cz)
    };
    let mut ids = [vec![], vec![]];
    let flip = if std::env::var("FL_FLIP").is_ok() { -1 } else { 1 };
    for (p, unit, dx) in [(0usize, &a[2], -25_000 * flip), (1, &a[4], 25_000 * flip)] {
        let def = cat.unit(unit).expect("unit");
        let cost = g.cost_for(p, def) as f64;
        let n = (budget / cost).round().max(1.0) as i32;
        for i in 0..n {
            let (x, z) = spot(dx + (i / 6) * if p == 0 { -2500 * flip } else { 2500 * flip }, i);
            g.players[p].credits += 100_000;
            g.command(
                p,
                Command::SpawnCatalogUnit {
                    unit_id: unit.clone(),
                    x,
                    z,
                },
            )
            .unwrap();
            g.players[p].credits -= 100_000;
            ids[p].push(*g.entities.keys().max().unwrap());
        }
    }
    let worth = |g: &Game, p: usize| -> (usize, f64) {
        let alive: Vec<_> = ids[p].iter().filter_map(|i| g.entities.get(i)).collect();
        (
            alive.len(),
            alive
                .iter()
                .map(|e| e.hp as f64 / e.spec.hp.max(1) as f64)
                .sum(),
        )
    };
    for tick in 0..30 * 120 {
        if tick % 90 == 0 {
            for p in 0..2 {
                let foe = 1 - p;
                let alive: Vec<EntityId> = ids[p]
                    .iter()
                    .copied()
                    .filter(|i| g.entities.contains_key(i))
                    .collect();
                if let Some(&tg) = ids[foe].iter().find(|i| g.entities.contains_key(i)) {
                    let (x, z) = (g.entities[&tg].x, g.entities[&tg].z);
                    let _ = g.command(p, Command::AttackMove { ids: alive, x, z });
                }
            }
        }
        g.step();
        g.events.clear();
        if worth(&g, 0).0 == 0 || worth(&g, 1).0 == 0 {
            break;
        }
    }
    println!(
        "{} x{} vs {} x{} -> left {:?} vs {:?} (units, hp-units)",
        a[2],
        ids[0].len(),
        a[4],
        ids[1].len(),
        worth(&g, 0),
        worth(&g, 1)
    );
}
