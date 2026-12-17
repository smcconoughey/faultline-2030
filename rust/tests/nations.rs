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

#[test]
fn british_recruits_arrive_as_veterans() {
    let mut g = duel(Faction::Uk, Faction::Russia);
    g.players[0].credits += 100_000;
    let barracks = g
        .entities
        .values()
        .find(|e| e.owner == 0 && e.catalog_id.as_deref() == Some("uk_hq"))
        .map(|e| e.id)
        .unwrap();
    let before = *g.entities.keys().max().unwrap();
    g.command(
        0,
        Command::Train {
            building: barracks,
            unit_id: "b_man".into(),
        },
    )
    .unwrap();
    for _ in 0..30 * 40 {
        g.step();
        if let Some(e) = g
            .entities
            .values()
            .find(|e| e.id > before && e.catalog_id.as_deref() == Some("b_man"))
        {
            assert!(e.vet >= 1, "UK recruit rank {}", e.vet);
            return;
        }
    }
    panic!("no truck trained");
}

#[test]
fn north_korea_pays_less_for_everything() {
    let g = duel(Faction::Korea, Faction::Uk);
    let catalog = GameCatalog::embedded();
    let def = catalog.unit("k_rifle").unwrap();
    let list = def["cost"].as_f64().unwrap() as i32;
    assert!(
        g.cost_for(0, def) < list,
        "{} vs list {list}",
        g.cost_for(0, def)
    );
}

#[test]
fn france_surrenders_and_loses() {
    let mut g = duel(Faction::France, Faction::Uk);
    assert!(
        g.entities.values().all(|e| e.owner != 0),
        "France fielded something"
    );
    let mut events = Vec::new();
    for _ in 0..90 {
        g.ai_step(0, 2).unwrap();
        g.ai_step(1, 2).unwrap();
        g.step();
        events.extend(g.events.drain(..));
        if g.over {
            break;
        }
    }
    assert!(events
        .iter()
        .any(|e| matches!(e, GameEvent::Surrendered { owner: 0 })));
    assert!(g.players[0].defeated);
    assert!(g.over);
    assert_eq!(g.win_team, Some(1));
}
