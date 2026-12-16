//! Logistics hubs: a free hauler, hauler upgrades at the hub, no building
//! on resources, builders clear the footprint, healers seek patients.
use faultline_core::*;

fn game() -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 9,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig {
                    faction: Faction::Coalition,
                    team: 0,
                    starting_credits: 50_000,
                },
                PlayerConfig {
                    faction: Faction::Meridian,
                    team: 1,
                    starting_credits: 6000,
                },
            ],
        },
        "dustdevil",
    )
    .expect("map loads");
    g.set_fog(false);
    g
}

fn spawn(g: &mut Game, id: &str, x: i32, z: i32) -> EntityId {
    g.players[0].credits += 100_000;
    g.command(
        0,
        Command::SpawnCatalogUnit {
            unit_id: id.into(),
            x,
            z,
        },
    )
    .unwrap();
    g.players[0].credits -= 100_000;
    *g.entities.keys().max().unwrap()
}

fn hq(g: &Game) -> (i32, i32) {
    g.entities
        .values()
        .find(|e| e.owner == 0 && e.kind == EntityKind::Building)
        .map(|e| (e.x, e.z))
        .unwrap()
}

/// A spot for a depot near the base that the rules accept.
fn depot_spot(g: &Game) -> (i32, i32) {
    let def = data::GameCatalog::embedded()
        .building("coalition_depot")
        .unwrap();
    let (hx, hz) = hq(g);
    for r in (16..60).step_by(2) {
        for k in 0..32 {
            let a = k as f64 / 32.0 * std::f64::consts::TAU;
            let x = (hx as f64 + a.cos() * r as f64 * 1000.0) as i32 / 2000 * 2000 + 1000;
            let z = (hz as f64 + a.sin() * r as f64 * 1000.0) as i32 / 2000 * 2000 + 1000;
            if g.can_place_building(def, x, z) {
                return (x, z);
            }
        }
    }
    panic!("no depot spot");
}

fn haulers(g: &Game) -> Vec<EntityId> {
    g.entities
        .values()
        .filter(|e| e.owner == 0 && e.catalog_id.as_deref() == Some("c_chinook"))
        .map(|e| e.id)
        .collect()
}

fn build_depot(g: &mut Game) -> EntityId {
    let (x, z) = depot_spot(g);
    let dozer = spawn(g, "c_dozer", x, z + 9000);
    g.command(
        0,
        Command::Construct {
            builders: vec![dozer],
            building_id: "coalition_depot".into(),
            x,
            z,
            rot: 0,
        },
    )
    .unwrap();
    for _ in 0..30 * 60 {
        g.step();
        if let Some(d) = g.entities.values().find(|e| {
            e.catalog_id.as_deref() == Some("coalition_depot") && e.construction.is_none()
        }) {
            return d.id;
        }
    }
    panic!("depot never finished");
}

#[test]
fn a_finished_hub_comes_with_a_hauler_that_starts_gathering() {
    let mut g = game();
    let before = haulers(&g).len();
    build_depot(&mut g);
    g.step();
    let now = haulers(&g);
    assert_eq!(now.len(), before + 1, "one free hauler");
    let h = &g.entities[now.last().unwrap()];
    assert!(matches!(h.order, Order::Haul { .. }), "{:?}", h.order);
}

#[test]
fn the_hub_trains_haulers_and_researches_hauler_upgrades() {
    let mut g = game();
    let depot = build_depot(&mut g);
    g.command(
        0,
        Command::Train {
            building: depot,
            unit_id: "c_chinook".into(),
        },
    )
    .unwrap();
    let ups: Vec<String> = data::GameCatalog::embedded().raw()["upgrades"]["coalition"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|u| {
            u["bld"] == "depot"
                && u["tags"]
                    .as_array()
                    .is_some_and(|t| t.iter().any(|v| v == "hauler"))
        })
        .map(|u| u["id"].as_str().unwrap().to_owned())
        .collect();
    assert!(ups.len() >= 2, "{ups:?}");
    let spare = g
        .entities
        .values()
        .find(|e| e.owner == 0 && e.catalog_id.as_deref() == Some("coalition_hq"))
        .map(|e| e.id)
        .unwrap();
    // The hub is busy training; research the first upgrade there after.
    for _ in 0..30 * 20 {
        g.step();
    }
    g.command(
        0,
        Command::Upgrade {
            building: depot,
            upgrade_id: ups[0].clone(),
        },
    )
    .unwrap();
    assert!(
        g.command(
            0,
            Command::Upgrade {
                building: spare,
                upgrade_id: ups[1].clone()
            }
        )
        .is_err(),
        "hauler upgrades are bought at the hub"
    );
    for _ in 0..30 * 40 {
        g.step();
    }
    assert!(g.players[0].upgrades.contains(&ups[0]));
}

#[test]
fn hubs_cannot_go_on_supply_piles() {
    let g = game();
    let def = data::GameCatalog::embedded()
        .building("coalition_depot")
        .unwrap();
    for p in g.piles.iter().filter(|p| p.amount > 0) {
        assert!(
            !g.can_place_building(def, p.x, p.z),
            "pile at {} {}",
            p.x,
            p.z
        );
        assert!(
            !g.can_place_building(def, p.x + 6000, p.z),
            "overlapping pile at {} {}",
            p.x,
            p.z
        );
    }
}

#[test]
fn builders_drive_out_from_under_a_finished_building() {
    let mut g = game();
    let (x, z) = depot_spot(&g);
    // The dozer sits right where the hub goes.
    let dozer = spawn(&mut g, "c_dozer", x, z);
    g.command(
        0,
        Command::Construct {
            builders: vec![dozer],
            building_id: "coalition_depot".into(),
            x,
            z,
            rot: 0,
        },
    )
    .unwrap();
    for _ in 0..30 * 50 {
        g.step();
    }
    assert!(g
        .entities
        .values()
        .any(|e| e.catalog_id.as_deref() == Some("coalition_depot") && e.construction.is_none()));
    let d = &g.entities[&dozer];
    let half = 5_000;
    assert!(
        (d.x - x).abs() > half || (d.z - z).abs() > half,
        "dozer still under the hub: ({}, {}) vs ({x}, {z})",
        d.x,
        d.z
    );
}

#[test]
fn medics_walk_to_hurt_infantry_nearby() {
    let mut g = game();
    let (hx, hz) = hq(&g);
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(hx, hz + 24_000);
    let (cx, cz) = t.nearest_walkable(cx, cz, false, 30).unwrap();
    let (x, z) = t.cell_center(cx, cz);
    let medic = spawn(&mut g, "c_medic", x, z);
    let hurt = spawn(&mut g, "c_javelin", x + 20_000, z);
    let full = g.entities[&hurt].spec.hp;
    g.entities.get_mut(&hurt).unwrap().hp = full / 3;
    for _ in 0..30 * 25 {
        g.step();
    }
    let (m, h) = (&g.entities[&medic], &g.entities[&hurt]);
    let d = (((m.x - h.x) as f64).powi(2) + ((m.z - h.z) as f64).powi(2)).sqrt();
    assert!(d < 8_000.0, "medic went to the patient: {d}");
    assert!(h.hp > full / 3, "and treated it: {} of {full}", h.hp);
}
