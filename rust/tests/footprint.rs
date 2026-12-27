//! Building footprints: units stay off them, buildings turn in 15 degree
//! steps (placement, LAN commands, bots), and naval yards fit the shore.
use faultline_core::sim::footprint::Footprint;
use faultline_core::*;

fn game(map: &str) -> Game {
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
        map,
    )
    .expect("map loads");
    g.set_fog(false);
    g
}

fn spawn(g: &mut Game, id: &str, x: i32, z: i32) -> EntityId {
    g.players[0].credits += 100_000;
    g.command(0, Command::SpawnCatalogUnit { unit_id: id.into(), x, z }).unwrap();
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

fn def(id: &str) -> &'static serde_json::Value {
    data::GameCatalog::embedded().building(id).unwrap()
}

/// A spot near the HQ where `id` fits turned to `rot`.
fn spot(g: &Game, id: &str, rot: u8) -> (i32, i32) {
    let (hx, hz) = hq(g);
    for r in (18..70).step_by(2) {
        for k in 0..32 {
            let a = k as f64 / 32.0 * std::f64::consts::TAU;
            let x = (hx as f64 + a.cos() * r as f64 * 1000.0) as i32 / 2000 * 2000;
            let z = (hz as f64 + a.sin() * r as f64 * 1000.0) as i32 / 2000 * 2000;
            if g.placement_facing(def(id), x, z, rot) == Some(rot) {
                return (x, z);
            }
        }
    }
    panic!("no spot for {id}");
}

fn run(g: &mut Game, ticks: u32) {
    for _ in 0..ticks {
        g.step();
        g.drain_events();
    }
}

#[test]
fn units_step_out_from_under_a_building_and_never_park_inside() {
    let mut g = game("dustdevil");
    let (x, z) = spot(&g, "coalition_barracks", 0);
    let b = spawn(&mut g, "coalition_barracks", x, z);
    let half = 4000;
    // A Humvee and a rifleman tucked in under the roof edge.
    let car = spawn(&mut g, "c_humvee", x + half - 500, z + 1000);
    let man = spawn(&mut g, "c_ranger", x - 1000, z - half + 300);
    // And a tank told to drive to the middle of it.
    let tank = spawn(&mut g, "c_abrams", x + 30_000, z);
    g.command(0, Command::Move { ids: vec![tank], x, z }).unwrap();
    run(&mut g, 30 * 25);
    let foot = Footprint::new(x, z, half, g.entities[&b].facing);
    for id in [car, man, tank] {
        let e = &g.entities[&id];
        assert!(!foot.contains(e.x, e.z, 400), "{:?} still under the roof at {} {}", e.catalog_id, e.x - x, e.z - z);
    }
    let t = &g.entities[&tank];
    let d = ((t.x - x) as f64).hypot((t.z - z) as f64);
    assert!(d < 12_000.0, "tank stops at the wall, not far off: {d}");
}
