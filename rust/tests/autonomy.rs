//! Autonomous units: zones, doctrines and bandwidth.
use faultline_core::*;

fn game() -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 17,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig {
                    faction: Faction::Meridian,
                    team: 0,
                    starting_credits: 60_000,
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
fn wolves_raid_their_zone_on_their_own() {
    let mut g = game();
    let (x, z) = field(&g);
    let (sx, sz) = g.starts[0];
    spawn(&mut g, 0, "meridian_wolfbay", sx + 30_000, sz);
    let wolf = spawn(&mut g, 0, "m_wolf", sx + 30_000, sz + 12_000);
    let hauler = spawn(&mut g, 1, "a_pickup", x, z);
    assert!(
        g.command(
            0,
            Command::Mission {
                ids: vec![wolf],
                doc: "strike".into(),
                x,
                z
            }
        )
        .is_err(),
        "wolves can't strike"
    );
    g.command(
        0,
        Command::Mission {
            ids: vec![wolf],
            doc: "raid".into(),
            x,
            z,
        },
    )
    .unwrap();
    let mut went = false;
    for _ in 0..30 * 90 {
        g.step();
        went |= g
            .entities
            .get(&wolf)
            .is_some_and(|w| matches!(w.order, Order::Attack { target } if target == hauler));
        if !g.entities.contains_key(&hauler) {
            break;
        }
    }
    assert!(went, "the wolf should go for the hauler in its zone");
}

#[test]
fn bandwidth_limits_autonomous_units() {
    let mut g = game();
    let (sx, sz) = g.starts[0];
    let bay = spawn(&mut g, 0, "meridian_wolfbay", sx + 30_000, sz);
    let (cap, used) = g.bandwidth(0);
    assert_eq!((cap, used), (6, 0));
    for _ in 0..6 {
        g.command(
            0,
            Command::Train {
                building: bay,
                unit_id: "m_wolf".into(),
            },
        )
        .unwrap();
    }
    assert!(
        g.command(
            0,
            Command::Train {
                building: bay,
                unit_id: "m_wolf".into()
            }
        )
        .is_err(),
        "seventh wolf is over the cap"
    );
}
