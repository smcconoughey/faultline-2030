//! Dump one bot's progress every minute: `factionprobe <faction> [foe] [map] [secs]`.
use faultline_core::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let f = Faction::from_key(a.get(1).map_or("uk", |s| s)).unwrap();
    let foe = Faction::from_key(a.get(2).map_or("coalition", |s| s)).unwrap();
    let map = a.get(3).cloned().unwrap_or_else(|| "dustdevil".into());
    let secs: u64 = a.get(4).and_then(|s| s.parse().ok()).unwrap_or(600);
    let mut g = Game::new_on_map(
        Config {
            seed: 1,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig {
                    faction: f,
                    team: 0,
                    starting_credits: 6000,
                },
                PlayerConfig {
                    faction: foe,
                    team: 1,
                    starting_credits: 6000,
                },
            ],
        },
        &map,
    )
    .unwrap();
    while !g.over && g.tick < secs * 30 {
        g.ai_step(0, 2).unwrap();
        g.ai_step(1, 2).unwrap();
        g.step();
        if g.tick % 1800 == 0 {
            for p in 0..2 {
                let mut ids: std::collections::BTreeMap<String, u32> = Default::default();
                for e in g.entities.values().filter(|e| e.owner == p) {
                    *ids.entry(e.catalog_id.clone().unwrap_or_default())
                        .or_default() += 1;
                }
                println!(
                    "t={}m p{p} {:?} credits {} power {}/{} {:?}",
                    g.tick / 1800,
                    g.players[p].faction,
                    g.players[p].credits,
                    g.players[p].power,
                    g.players[p].power_use,
                    ids
                );
            }
        }
        for e in g.drain_events() {
            if let GameEvent::Defeated { owner } = e {
                println!("defeated {owner} at {}", g.tick / 30)
            }
        }
    }
}
