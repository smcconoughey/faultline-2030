//! Bot matches on a sea map with a running naval report:
//! `cargo run --release --example navalmatch [map] [level] [minutes]`.
use faultline_core::*;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let map = args.get(1).map(String::as_str).unwrap_or("tidewater");
    let level: u8 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(2);
    let minutes: u64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(30);
    let only: Option<usize> = args.get(4).and_then(|s| s.parse().ok());
    let fs = [Faction::Coalition, Faction::Meridian, Faction::Ashfall];
    let catalog = data::GameCatalog::embedded();
    let naval = |e: &Entity| {
        e.catalog_id
            .as_deref()
            .and_then(|id| catalog.unit(id))
            .is_some_and(|d| d["naval"] == true)
    };
    for (k, (a, b)) in [(0, 1), (1, 2), (2, 0), (1, 0), (2, 1), (0, 2)]
        .into_iter()
        .enumerate()
    {
        if only.is_some_and(|o| o != k) {
            continue;
        }
        for seed in [1u32, 2] {
            let mut g = Game::new_on_map(
                Config {
                    seed,
                    half_extent_milli: 1,
                    players: vec![
                        PlayerConfig {
                            faction: fs[a],
                            team: 0,
                            starting_credits: 6000,
                        },
                        PlayerConfig {
                            faction: fs[b],
                            team: 1,
                            starting_credits: 6000,
                        },
                    ],
                },
                map,
            )
            .unwrap();
            let (mut built, mut lost, mut boarded, mut shots) = ([0; 2], [0; 2], [0; 2], [0; 2]);
            let mut yard = [0.0f64; 2];
            let mut ids: std::collections::BTreeMap<EntityId, (usize, bool)> = Default::default();
            while !g.over && g.tick < 30 * 60 * minutes {
                g.ai_step(0, level).unwrap();
                g.ai_step(1, level).unwrap();
                g.step();
                for e in g.entities.values() {
                    ids.entry(e.id).or_insert((e.owner, naval(e)));
                    if e.owner < 2
                        && yard[e.owner] == 0.0
                        && e.construction.is_none()
                        && e.catalog_id
                            .as_deref()
                            .is_some_and(|c| c.ends_with("_navalyard"))
                    {
                        yard[e.owner] = g.tick as f64 / 1800.0;
                    }
                }
                for e in g.drain_events() {
                    match e {
                        GameEvent::UnitProduced { owner, unit_id, .. }
                            if catalog.unit(&unit_id).is_some_and(|d| d["naval"] == true) =>
                        {
                            built[owner] += 1
                        }
                        GameEvent::EntityDestroyed { id, .. } => {
                            if let Some((o, true)) = ids.get(&id) {
                                lost[*o] += 1
                            }
                        }
                        GameEvent::Boarded { to, .. } => boarded[to] += 1,
                        GameEvent::Fired { by, .. } => {
                            if let Some((o, true)) = ids.get(&by) {
                                shots[*o] += 1
                            }
                        }
                        _ => {}
                    }
                }
                if g.tick % (30 * 300) == 0 {
                    let afloat: Vec<usize> = (0..2)
                        .map(|p| {
                            g.entities
                                .values()
                                .filter(|e| e.owner == p && naval(e))
                                .count()
                        })
                        .collect();
                    println!("  {:>4.1} min afloat {:?} built {:?} lost {:?} boarded {:?} naval shots {:?} credits {:?}", g.tick as f64 / 1800.0, afloat, built, lost, boarded, shots, [g.players[0].credits, g.players[1].credits]);
                }
            }
            println!("{:?} vs {:?} seed {seed}: winner {:?} at {:.1} min; yards at {yard:.1?} min; ships built {:?} lost {:?} boarded {:?} naval shots {:?}", fs[a], fs[b], g.win_team.map(|t| fs[[a, b][t as usize]]), g.tick as f64 / 1800.0, built, lost, boarded, shots);
        }
    }
}
