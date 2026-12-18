//! What the bots do with airships: `airprobe [map] [secs] [seeds] [pairs]`.
//! `pairs` is a comma list like `russia-ashfall,meridian-uk`; by default
//! Russia and China against each other and against the USA, counting
//! Atlant-B and spy balloons built, balloon hacks, credits stolen and
//! airships lost.
use faultline_core::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let map = a.get(1).cloned().unwrap_or_else(|| "dustdevil".into());
    let secs: u64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(1500);
    let seeds: u32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    let pairs: Vec<(Faction, Faction)> = match a.get(4).filter(|s| !s.is_empty()) {
        Some(list) => list
            .split(',')
            .filter_map(|p| {
                let (x, y) = p.split_once('-')?;
                Some((Faction::from_key(x)?, Faction::from_key(y)?))
            })
            .collect(),
        None => vec![
            (Faction::Russia, Faction::Meridian),
            (Faction::Russia, Faction::Coalition),
            (Faction::Meridian, Faction::Coalition),
        ],
    };
    for (fa, fb) in pairs {
        for seed in 1..=seeds {
            let mut g = Game::new_on_map(
                Config {
                    seed,
                    half_extent_milli: 1,
                    players: vec![
                        PlayerConfig {
                            faction: fa,
                            team: 0,
                            starting_credits: 6000,
                        },
                        PlayerConfig {
                            faction: fb,
                            team: 1,
                            starting_credits: 6000,
                        },
                    ],
                },
                &map,
            )
            .unwrap();
            let mut made: std::collections::BTreeMap<String, u32> = Default::default();
            let (mut built, mut lost, mut hacks, mut stolen) = ([0; 2], [0; 2], [0; 2], [0; 2]);
            let air = |c: &Option<String>| {
                c.as_deref()
                    .is_some_and(|c| c == "r_atlant" || c == "m_balloon")
            };
            while !g.over && g.tick < secs * 30 {
                g.ai_step(0, 2).unwrap();
                g.ai_step(1, 2).unwrap();
                g.step();
                for e in g.drain_events() {
                    match e {
                        GameEvent::UnitProduced { owner, unit_id, .. } => {
                            if air(&Some(unit_id.clone())) {
                                built[owner.min(1)] += 1;
                            }
                            let air_unit = GameCatalog::embedded()
                                .unit(&unit_id)
                                .is_some_and(|d| d["fly"].as_bool() == Some(true));
                            if air_unit {
                                *made.entry(format!("{owner}:{unit_id}")).or_default() += 1;
                            }
                        }
                        GameEvent::EntityDestroyed {
                            owner, catalog_id, ..
                        } if air(&catalog_id) => lost[owner.min(1)] += 1,
                        GameEvent::Uplinked {
                            owner, stolen: s, ..
                        } => {
                            hacks[owner.min(1)] += 1;
                            stolen[owner.min(1)] += s;
                        }
                        _ => {}
                    }
                }
            }
            println!(
                "{fa:?} vs {fb:?} seed {seed}: airships built {built:?} lost {lost:?}, balloon hacks {hacks:?} stole {stolen:?}, over {} winner {:?} at {} s",
                g.over, g.win_team, g.tick / 30
            );
            println!("  air units made: {made:?}");
        }
    }
}
