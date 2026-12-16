//! Idle infantry groups dig in: trench, wattle, sandbags, wire, nets.
use faultline_core::*;

fn game() -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 21,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig {
                    faction: Faction::Meridian,
                    team: 0,
                    starting_credits: 6000,
                },
                PlayerConfig {
                    faction: Faction::Ashfall,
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

fn field(g: &Game, x: i32, z: i32) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(x, z);
    let (cx, cz) = t.nearest_walkable(cx, cz, false, 30).unwrap();
    t.cell_center(cx, cz)
}

fn spawn(g: &mut Game, owner: usize, id: &str, x: i32, z: i32) -> EntityId {
    g.players[owner].credits += 100_000;
    g.command(
        owner,
        Command::SpawnCatalogUnit {
            unit_id: id.into(),
            x,
            z,
        },
    )
    .unwrap();
    *g.entities.keys().max().unwrap()
}

fn secs(g: &mut Game, n: u32) {
    for _ in 0..n * TICKS_PER_SECOND {
        g.step();
    }
}

fn squad(g: &mut Game, n: i32, x: i32, z: i32) -> Vec<EntityId> {
    (0..n)
        .map(|i| spawn(g, 0, "m_conscript", x + (i % 4) * 2200, z + (i / 4) * 2200))
        .collect()
}

#[test]
fn six_idle_conscripts_dig_in_and_improve_their_position() {
    let mut g = game();
    let (x, z) = field(&g, 0, 30_000);
    let ids = squad(&mut g, 6, x, z);
    secs(&mut g, 14);
    for id in &ids {
        assert_eq!(g.entities[id].dig.stage(), DigStage::Trench, "unit {id}");
    }
    assert!(g
        .events
        .iter()
        .any(|e| matches!(e, GameEvent::DugIn { stage: 1, .. })));
    secs(&mut g, 100);
    for id in &ids {
        assert_eq!(g.entities[id].dig.stage(), DigStage::Concealed, "unit {id}");
    }
    // Camouflaged: the enemy can't see them from afar...
    let far = &g.entities[&ids[0]];
    assert!(g.hidden(1, far));
}

#[test]
fn five_do_not_dig_and_moving_starts_over() {
    let mut g = game();
    let (x, z) = field(&g, 0, 30_000);
    let five = squad(&mut g, 5, x, z);
    secs(&mut g, 20);
    assert!(five
        .iter()
        .all(|id| g.entities[id].dig.stage() == DigStage::None));
    // A sixth joins: now they dig.
    let six = spawn(&mut g, 0, "m_conscript", x + 2200, z + 4400);
    secs(&mut g, 30);
    assert!(g.entities[&six].dig.stage() >= DigStage::Wattle);
    // Ordered away, the trench is left behind.
    let (mx, mz) = field(&g, x + 30_000, z);
    g.command(
        0,
        Command::Move {
            ids: vec![six],
            x: mx,
            z: mz,
        },
    )
    .unwrap();
    secs(&mut g, 2);
    assert_eq!(g.entities[&six].dig, Dig::default());
}

#[test]
fn dug_in_infantry_take_less_damage_than_in_the_open() {
    let mut g = game();
    let (x, z) = field(&g, 0, 30_000);
    let dug = squad(&mut g, 6, x, z);
    let (ox, oz) = field(&g, x, z - 40_000);
    let open = spawn(&mut g, 0, "m_conscript", ox, oz);
    secs(&mut g, 50);
    assert!(g.entities[&dug[0]].dig.stage() >= DigStage::Sandbags);
    assert_eq!(g.entities[&open].dig.stage(), DigStage::None);
    // Same rifle fire at both.
    let a = spawn(&mut g, 1, "a_militia", x - 14_000, z);
    let b = spawn(&mut g, 1, "a_militia", ox - 14_000, oz);
    g.command(
        1,
        Command::Attack {
            ids: vec![a],
            target: dug[0],
        },
    )
    .unwrap();
    g.command(
        1,
        Command::Attack {
            ids: vec![b],
            target: open,
        },
    )
    .unwrap();
    let (h0, h1) = (g.entities[&dug[0]].hp, g.entities[&open].hp);
    secs(&mut g, 6);
    let lost_dug = h0 - g.entities.get(&dug[0]).map_or(0, |e| e.hp);
    let lost_open = h1 - g.entities.get(&open).map_or(0, |e| e.hp);
    assert!(lost_open > 0, "the open target was not hit");
    assert!(
        lost_dug * 10 < lost_open * 8,
        "dug {lost_dug} vs open {lost_open}"
    );
}

#[test]
fn wire_catches_enemy_infantry() {
    let mut g = game();
    let (x, z) = field(&g, 0, 30_000);
    let ids = squad(&mut g, 6, x, z);
    secs(&mut g, 72);
    assert!(g.entities[&ids[0]].dig.stage() >= DigStage::Wire);
    let foe = spawn(&mut g, 1, "a_worker", x + 3000, z - 4000);
    g.step();
    g.step();
    assert!(g.entities[&foe].wired);
}

#[test]
fn friends_walk_through_a_dug_in_group() {
    let mut g = game();
    let (x, z) = field(&g, 0, 30_000);
    let ids = squad(&mut g, 8, x, z);
    secs(&mut g, 12);
    let before: Vec<(i32, i32)> = ids
        .iter()
        .map(|id| (g.entities[id].x, g.entities[id].z))
        .collect();
    let (sx, sz) = field(&g, x + 3300, z - 16_000);
    let (tx, tz) = field(&g, x + 3300, z + 20_000);
    let runner = spawn(&mut g, 0, "m_conscript", sx, sz);
    g.command(
        0,
        Command::Move {
            ids: vec![runner],
            x: tx,
            z: tz,
        },
    )
    .unwrap();
    secs(&mut g, 20);
    let e = &g.entities[&runner];
    let d = (((e.x - tx) as f64).powi(2) + ((e.z - tz) as f64).powi(2)).sqrt();
    assert!(d < 3000.0, "runner held up {d}");
    for (id, (bx, bz)) in ids.iter().zip(before) {
        let e = &g.entities[id];
        assert!(
            (e.x - bx).abs() + (e.z - bz).abs() < 1500,
            "dug-in unit {id} was shoved"
        );
        assert!(e.dig.stage() >= DigStage::Trench);
    }
}
