//! Count what the bots do with civilians: `covertprobe [map] [secs] [seeds]`.
//! Every pairing of a nation with a covert doctrine against the others.
use faultline_core::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let map = a.get(1).cloned().unwrap_or_else(|| "dustdevil".into());
    let secs: u64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(900);
    let seeds: u32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    let all = [
        Faction::Coalition,
        Faction::Meridian,
        Faction::Ashfall,
        Faction::Uk,
        Faction::Russia,
        Faction::Korea,
    ];
    for (i, f) in all.iter().enumerate() {
        let foe = all[(i + 1) % all.len()];
        for seed in 1..=seeds {
            let mut g = Game::new_on_map(
                Config {
                    seed,
                    half_extent_milli: 1,
                    players: vec![
                        PlayerConfig {
                            faction: *f,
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
            let people = g.people.len();
            let (mut conv, mut sabo, mut spot) = ([0; 2], [0; 2], [0; 2]);
            while !g.over && g.tick < secs * 30 {
                g.ai_step(0, 2).unwrap();
                g.ai_step(1, 2).unwrap();
                g.step();
                for e in g.drain_events() {
                    let owner = |id: EntityId, g: &Game| g.entities.get(&id).map_or(9, |e| e.owner);
                    match e {
                        GameEvent::Converted { agent, .. } => conv[owner(agent, &g).min(1)] += 1,
                        GameEvent::Sabotaged { by, .. } => sabo[owner(by, &g).min(1)] += 1,
                        GameEvent::Spotting { id, .. } => spot[owner(id, &g).min(1)] += 1,
                        _ => {}
                    }
                }
            }
            println!(
                "{:?} vs {:?} seed {seed}: {people} civilians, recruited {conv:?}, sabotage {sabo:?}, spotting {spot:?}, left {}, over {} winner {:?} at {} s",
                f, foe, g.people.len(), g.over, g.win_team, g.tick / 30
            );
        }
    }
}
