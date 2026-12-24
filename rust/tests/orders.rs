//! Queued orders: Shift + right click waypoints (see sim/orders.rs).
use faultline_core::*;

fn game() -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 5,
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

fn spawn(g: &mut Game, owner: usize, id: &str, (x, z): (i32, i32)) -> EntityId {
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

/// Open ground near (x, z) metres from the map centre.
fn ground(g: &Game, x: i32, z: i32) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(x * 1000, z * 1000);
    let (cx, cz) = t.nearest_walkable(cx, cz, false, 30).unwrap();
    t.cell_center(cx, cz)
}

fn queue(cmd: Command) -> Command {
    Command::Queue { cmd: Box::new(cmd) }
}

#[test]
fn queues_only_take_unit_orders_and_never_nest() {
    let mut g = game();
    let tank = {
        let p = ground(&g, 0, 0);
        spawn(&mut g, 0, "c_abrams", p)
    };
    let enemy = {
        let p = ground(&g, 40, 0);
        spawn(&mut g, 1, "c_abrams", p)
    };
    let mv = Command::Move {
        ids: vec![tank],
        x: 0,
        z: 0,
    };
    assert!(g.command(0, queue(queue(mv.clone()))).is_err());
    assert!(g.command(0, queue(Command::BuyLogistics)).is_err());
    assert!(g.command(1, queue(mv)).is_err(), "not your unit");
    assert!(g
        .command(
            0,
            queue(Command::Move {
                ids: vec![enemy],
                x: 0,
                z: 0
            })
        )
        .is_err());
    for _ in 0..40 {
        g.command(
            0,
            Command::Attack {
                ids: vec![tank],
                target: enemy,
            },
        )
        .unwrap();
    }
    for _ in 0..40 {
        let _ = g.command(
            0,
            queue(Command::Move {
                ids: vec![tank],
                x: 0,
                z: 0,
            }),
        );
    }
    assert!(g.entities[&tank].tac.orders.len() <= orders::ORDER_QUEUE);
}
