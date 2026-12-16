use faultline_core::{Command, Config, Faction, Game, GameCatalog, PlayerConfig, TerrainMap};

fn main() {
    let catalog = GameCatalog::embedded();
    let counts = catalog.counts();
    println!(
        "{} factions, {} generals, {} units, {} buildings, {} upgrades, {} maps",
        counts.factions,
        counts.generals,
        counts.units,
        counts.buildings,
        counts.upgrades,
        counts.maps
    );
    for map in catalog.raw()["maps"].as_array().into_iter().flatten() {
        let id = map["id"].as_str().expect("map id");
        let layout = catalog.map_layout(id).expect("valid map layout");
        let terrain = TerrainMap::embedded(id).expect("embedded terrain grid");
        println!(
            "{}: {} starts, {} supply piles, {} derricks, {} refineries, {} strongpoints; {}x{} terrain",
            layout.name,
            layout.starts.len(),
            layout.supply_piles.len(),
            layout.derricks.len(),
            layout.refineries.len(),
            layout.strongpoints.len(),
            terrain.n,
            terrain.n,
        );
    }

    let mut game = Game::new_on_map(
        Config {
            seed: 2030,
            players: vec![
                PlayerConfig {
                    faction: Faction::Coalition,
                    team: 0,
                    starting_credits: 5000,
                },
                PlayerConfig {
                    faction: Faction::Meridian,
                    team: 1,
                    starting_credits: 5000,
                },
            ],
            half_extent_milli: 1,
        },
        "dustdevil",
    )
    .expect("Dust Devil supports a two-player skirmish");
    println!(
        "Dust Devil skirmish: {} starting entities, {} neutral objectives",
        game.entities.len(),
        game.objectives.len()
    );

    let builder = game
        .entities
        .values()
        .find(|entity| entity.owner == 0 && entity.catalog_id.as_deref() == Some("c_dozer"))
        .expect("Coalition starts with a dozer")
        .id;
    game.command(
        0,
        Command::Construct {
            builders: vec![builder],
            building_id: "coalition_barracks".into(),
            x: -80_000,
            z: -108_000,
            rot: 0,
        },
    )
    .expect("Coalition can build barracks");
    for _ in 0..500 {
        game.step();
    }
    let barracks = game
        .entities
        .values()
        .find(|entity| {
            entity.owner == 0
                && entity.catalog_id.as_deref() == Some("coalition_barracks")
                && entity.construction.is_none()
        })
        .expect("construction finishes")
        .id;
    game.command(
        0,
        Command::Train {
            building: barracks,
            unit_id: "c_ranger".into(),
        },
    )
    .expect("barracks can train a Raider");
    for _ in 0..150 {
        game.step();
    }
    let raiders = game
        .entities
        .values()
        .filter(|entity| entity.owner == 0 && entity.catalog_id.as_deref() == Some("c_ranger"))
        .count();
    println!("Construction and production demo: {raiders} Raider trained");
}
