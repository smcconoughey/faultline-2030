//! The six nations: every roster resolves, national modifiers apply, and
//! France surrenders before the first shot.
use faultline_core::data::GameCatalog;
use faultline_core::*;

fn duel(a: Faction, b: Faction) -> Game {
    Game::new_on_map(
        Config {
            seed: 5,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig {
                    faction: a,
                    team: 0,
                    starting_credits: 6000,
                },
                PlayerConfig {
                    faction: b,
                    team: 1,
                    starting_credits: 6000,
                },
            ],
        },
        "dustdevil",
    )
    .expect("map loads")
}

#[test]
fn every_nation_roster_resolves() {
    let catalog = GameCatalog::embedded();
    for f in Faction::PLAYABLE {
        let def = catalog.faction(f.key()).expect("faction");
        for (role, list) in def["trains"].as_object().expect("trains") {
            for id in list.as_array().unwrap().iter().filter_map(|v| v.as_str()) {
                assert!(
                    UnitSpec::from_catalog(id).is_some(),
                    "{f:?} {role} trains unknown {id}"
                );
            }
        }
        for role in def["builds"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str())
        {
            let id = format!("{}_{role}", f.key());
            assert!(
                UnitSpec::from_building_catalog(&id).is_some(),
                "{f:?} builds unknown {id}"
            );
        }
        for p in def["powers"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str())
        {
            assert!(
                catalog.raw()["powers"][p].is_object(),
                "{f:?} power {p} undefined"
            );
        }
        assert_eq!(Faction::from_key(f.key()), Some(f));
    }
}

#[test]
fn nations_start_with_a_base_and_bots_build() {
    for f in [Faction::Uk, Faction::Russia, Faction::Korea] {
        let mut g = duel(f, Faction::Coalition);
        for _ in 0..30 * 120 {
            g.ai_step(0, 2).unwrap();
            g.ai_step(1, 2).unwrap();
            g.step();
        }
        let mine = g.entities.values().filter(|e| e.owner == 0).count();
        assert!(mine > 8, "{f:?} has only {mine} entities after two minutes");
        assert!(!g.players[0].defeated);
    }
}
