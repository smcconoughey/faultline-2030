//! Engineer field works: mines, wire, sandbags and sweeping.
use faultline_core::*;

fn game() -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 11,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig {
                    faction: Faction::Coalition,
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

fn field(g: &Game) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(0, 0);
    let (cx, cz) = t.nearest_walkable(cx, cz, false, 20).unwrap();
    t.cell_center(cx, cz)
}

#[test]
fn engineers_lay_mines_that_blow_up_vehicles() {
    let mut g = game();
    let (x, z) = field(&g);
    let eng = spawn(&mut g, 0, "c_engineer", x, z);
    // A dozer can't lay mines; an engineer can.
    let dozer = g
        .entities
        .values()
        .find(|e| e.owner == 0 && e.catalog_id.as_deref() == Some("c_dozer"))
        .unwrap()
        .id;
    assert!(g
        .command(
            0,
            Command::Construct {
                builders: vec![dozer],
                building_id: "coalition_mine".into(),
                x: x + 6000,
                z,
                rot: 0,
            }
        )
        .is_err());
    g.command(
        0,
        Command::Construct {
            builders: vec![eng],
            building_id: "coalition_mine".into(),
            x: x + 6000,
            z,
            rot: 0,
        },
    )
    .unwrap();
    for _ in 0..30 * 10 {
        g.step();
    }
    let mine = g
        .entities
        .values()
        .find(|e| e.catalog_id.as_deref() == Some("coalition_mine"))
        .expect("mine laid");
    assert!(mine.construction.is_none(), "mine finished");
    let (mx, mz) = (mine.x, mine.z);
    // Move the engineer away so it doesn't matter, then drive a technical over it.
    g.command(
        0,
        Command::Move {
            ids: vec![eng],
            x: x - 20_000,
            z,
        },
    )
    .unwrap();
    let car = spawn(&mut g, 1, "a_technical", mx + 12_000, mz);
    g.command(
        1,
        Command::Move {
            ids: vec![car],
            x: mx - 12_000,
            z: mz,
        },
    )
    .unwrap();
    let mut boom = false;
    for _ in 0..30 * 10 {
        g.step();
        boom |= g
            .events
            .iter()
            .any(|e| matches!(e, GameEvent::MineBlast { .. }));
        g.drain_events();
    }
    assert!(boom, "the mine should go off");
    assert!(g.entities.get(&car).is_none_or(|c| c.hp < c.spec.hp / 2));
}

#[test]
fn wire_slows_infantry_and_sweeping_clears_it() {
    let mut g = game();
    let (x, z) = field(&g);
    spawn(&mut g, 0, "coalition_wire", x, z);
    let wire = *g.entities.keys().max().unwrap();
    let inf = spawn(&mut g, 1, "a_militia", x + 1000, z);
    g.step();
    assert!(g.entities[&inf].wired, "infantry in enemy wire is slowed");
    let traps = spawn(&mut g, 1, "ashfall_traps", x + 20_000, z);
    let eng = spawn(&mut g, 0, "c_engineer", x + 30_000, z);
    g.command(
        0,
        Command::Sweep {
            ids: vec![eng],
            x: x + 20_000,
            z,
        },
    )
    .unwrap();
    for _ in 0..30 * 20 {
        g.step();
    }
    assert!(!g.entities.contains_key(&traps), "swept");
    assert!(g.entities.contains_key(&wire), "own wire stays");
}
