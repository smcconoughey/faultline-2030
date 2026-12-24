//! Each nation's first five minutes (`factions.<f>.opening`).
use faultline_core::*;

fn game(a: Faction, b: Faction) -> Game {
    Game::new_on_map(
        Config {
            seed: 7,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig { faction: a, team: 0, starting_credits: 6000 },
                PlayerConfig { faction: b, team: 1, starting_credits: 6000 },
            ],
        },
        "dustdevil",
    )
    .expect("map loads")
}

fn units_of(g: &Game, owner: usize) -> Vec<String> {
    let mut v: Vec<String> = g
        .entities
        .values()
        .filter(|e| e.owner == owner && e.kind == EntityKind::Unit)
        .filter_map(|e| e.catalog_id.clone())
        .collect();
    v.sort();
    v
}

fn cost(g: &Game, owner: usize, id: &str) -> i32 {
    let c = data::GameCatalog::embedded();
    let def = c.unit(id).or_else(|| c.building(id)).expect("known id");
    g.cost_for(owner, def)
}

#[test]
fn every_nation_starts_with_its_own_force() {
    let mut seen = Vec::new();
    for f in Faction::PLAYABLE {
        let g = game(f, Faction::Coalition);
        let units = units_of(&g, 0);
        assert!(units.len() >= 2, "{f:?} opening force: {units:?}");
        // Everything but the builder is the opening force, and no two
        // nations open with the same one.
        let builder = data::GameCatalog::embedded().faction(f.key()).unwrap()["builder"].as_str().unwrap().to_owned();
        let force: Vec<String> = units.into_iter().filter(|u| *u != builder).collect();
        assert!(!seen.contains(&force), "{f:?} opens like another nation: {force:?}");
        seen.push(force);
        assert!(g.opening_left(0).is_some_and(|s| s > 290), "{f:?} has an opening window");
    }
}

#[test]
fn usa_opens_with_a_marking_humvee_and_cheap_scouts() {
    let g = game(Faction::Coalition, Faction::Meridian);
    let humvee = g
        .entities
        .values()
        .find(|e| e.owner == 0 && e.catalog_id.as_deref() == Some("c_humvee"))
        .expect("starting Humvee");
    assert_eq!(humvee.kit.as_deref(), Some("scout"));
    assert_eq!(cost(&g, 0, "c_humvee"), 320);
    assert!(cost(&g, 0, "c_abrams") > 1100, "tanks cost more in the opening");
    assert!(cost(&g, 0, "coalition_airfield") < 1800);
}

#[test]
fn opening_prices_end_after_five_minutes() {
    let mut g = game(Faction::Russia, Faction::Korea);
    let orlan = cost(&g, 0, "r_orlan");
    let mortar = cost(&g, 1, "k_mortar");
    for _ in 0..(301 * TICKS_PER_SECOND) {
        g.step();
    }
    assert!(g.opening_left(0).is_none());
    assert!(cost(&g, 0, "r_orlan") > orlan);
    assert!(cost(&g, 1, "k_mortar") > mortar);
}

#[test]
fn uk_opening_units_are_elite() {
    let mut g = game(Faction::Uk, Faction::Russia);
    let elite = g.entities.values().filter(|e| e.owner == 0 && e.kind == EntityKind::Unit && e.vet == 2).count();
    assert!(elite >= 2, "Jackal and Rifle Section start Elite");
    let rifle = data::GameCatalog::embedded().unit("b_rifle").unwrap();
    let slow = g.time_for(0, rifle);
    for _ in 0..(331 * TICKS_PER_SECOND) {
        g.step();
    }
    assert!(g.time_for(0, rifle) < slow, "few units: training is slower in the opening");
}

#[test]
fn campaign_missions_have_no_openings() {
    let (g, _) = campaign::start(0, 1).expect("mission starts");
    assert!(g.opening_left(0).is_none());
}
