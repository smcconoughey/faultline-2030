//! The Hive Truck drives where it is sent and launches Hornets on the way and
//! when parked (see `Game::hive` in sim/autonomy.rs).
use faultline_core::*;

fn game() -> Game {
    let seat = |faction, team| PlayerConfig { faction, team, starting_credits: 6000 };
    let mut g = Game::new_on_map(
        Config { seed: 5, half_extent_milli: 1, players: vec![seat(Faction::Ashfall, 0), seat(Faction::Coalition, 1)] },
        "dustdevil",
    )
    .expect("map loads");
    g.set_fog(false);
    g
}

/// Open ground near (x, z) metres from the map centre.
fn ground(g: &Game, x: i32, z: i32) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(x * 1000, z * 1000);
    let (cx, cz) = t.nearest_walkable(cx, cz, false, 30).unwrap();
    t.cell_center(cx, cz)
}

fn spawn(g: &mut Game, owner: usize, id: &str, x: i32, z: i32) -> EntityId {
    let (x, z) = ground(g, x, z);
    g.players[owner].credits += 100_000;
    g.command(owner, Command::SpawnCatalogUnit { unit_id: id.into(), x, z }).unwrap();
    *g.entities.keys().max().unwrap()
}

fn run(g: &mut Game, secs: u32) {
    for _ in 0..secs * TICKS_PER_SECOND {
        g.step();
    }
}

/// Metres from a unit to a point.
fn gap(g: &Game, id: EntityId, (x, z): (i32, i32)) -> f64 {
    let e = &g.entities[&id];
    (f64::from(e.x - x) / 1000.0).hypot(f64::from(e.z - z) / 1000.0)
}

fn hornets(g: &Game) -> usize {
    g.entities.values().filter(|e| e.catalog_id.as_deref() == Some("a_hornet")).count()
}

/// Steps until a Hornet is up, or fails after `secs`.
fn launches(g: &mut Game, secs: u32) {
    for _ in 0..secs * TICKS_PER_SECOND {
        g.step();
        if hornets(g) > 0 {
            return;
        }
    }
    panic!("no Hornet launched in {secs} s");
}

#[test]
fn a_hive_truck_with_a_standing_order_drives_where_it_is_moved() {
    let mut g = game();
    let truck = spawn(&mut g, 0, "a_hive", -30, 0);
    let (x, z) = (g.entities[&truck].x, g.entities[&truck].z);
    g.command(0, Command::Mission { ids: vec![truck], doc: "strike".into(), x, z }).unwrap();
    run(&mut g, 2);
    let to = ground(&g, 20, 10);
    g.command(0, Command::Move { ids: vec![truck], x: to.0, z: to.1 }).unwrap();
    run(&mut g, 20);
    assert!(gap(&g, truck, to) < 4.0, "stopped {} m short", gap(&g, truck, to));
    // It stays there, with the same doctrine.
    run(&mut g, 20);
    assert!(gap(&g, truck, to) < 4.0);
    let ms = g.entities[&truck].mission.as_ref().expect("keeps its order");
    assert_eq!((ms.doc.as_str(), ms.x, ms.z), ("strike", to.0, to.1));
}

#[test]
fn a_hive_truck_drives_to_a_painted_zone() {
    let mut g = game();
    let truck = spawn(&mut g, 0, "a_hive", -30, 0);
    let to = ground(&g, 20, 10);
    g.command(0, Command::Mission { ids: vec![truck], doc: "swarm".into(), x: to.0, z: to.1 }).unwrap();
    run(&mut g, 20);
    assert!(gap(&g, truck, to) < 4.0, "stopped {} m short", gap(&g, truck, to));
}

#[test]
fn a_hive_truck_parks_in_reach_of_its_zone_and_launches() {
    let mut g = game();
    let truck = spawn(&mut g, 0, "a_hive", -70, 0);
    let foe = spawn(&mut g, 1, "c_abrams", 40, 0);
    let at = (g.entities[&foe].x, g.entities[&foe].z);
    g.command(0, Command::Mission { ids: vec![truck], doc: "swarm".into(), x: at.0, z: at.1 }).unwrap();
    launches(&mut g, 30);
    let d = gap(&g, truck, at);
    assert!((40.0..63.0).contains(&d), "launched from {d} m");
}

#[test]
fn a_hive_truck_can_be_driven_past_a_target_in_reach() {
    let mut g = game();
    let truck = spawn(&mut g, 0, "a_hive", -30, 0);
    spawn(&mut g, 1, "c_dozer", 25, 0);
    let to = ground(&g, 20, 30);
    g.command(0, Command::Move { ids: vec![truck], x: to.0, z: to.1 }).unwrap();
    launches(&mut g, 6);
    run(&mut g, 15);
    assert!(gap(&g, truck, to) < 4.0, "stopped {} m short", gap(&g, truck, to));
}

#[test]
fn a_stopped_hive_truck_stays_put_and_keeps_launching() {
    let mut g = game();
    let truck = spawn(&mut g, 0, "a_hive", -30, 0);
    let to = ground(&g, 40, 0);
    g.command(0, Command::Move { ids: vec![truck], x: to.0, z: to.1 }).unwrap();
    run(&mut g, 2);
    g.command(0, Command::Stop { ids: vec![truck] }).unwrap();
    let at = (g.entities[&truck].x, g.entities[&truck].z);
    assert!(gap(&g, truck, to) > 20.0);
    run(&mut g, 20);
    assert!(gap(&g, truck, at) < 3.0);
    spawn(&mut g, 1, "c_abrams", 20, 0);
    launches(&mut g, 6);
}

#[test]
fn a_hive_truck_sent_at_an_enemy_closes_until_its_drones_reach() {
    let mut g = game();
    let truck = spawn(&mut g, 0, "a_hive", -70, 0);
    let foe = spawn(&mut g, 1, "c_abrams", 40, 0);
    let at = (g.entities[&foe].x, g.entities[&foe].z);
    g.command(0, Command::Attack { ids: vec![truck], target: foe }).unwrap();
    launches(&mut g, 30);
    let d = gap(&g, truck, at);
    assert!((40.0..63.0).contains(&d), "launched from {d} m");
}
