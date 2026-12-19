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

fn dist(e: &Entity, (x, z): (i32, i32)) -> i64 {
    let (dx, dz) = (i64::from(e.x - x), i64::from(e.z - z));
    ((dx * dx + dz * dz) as f64).sqrt() as i64
}

fn queue(cmd: Command) -> Command {
    Command::Queue { cmd: Box::new(cmd) }
}

#[test]
fn waypoints_are_visited_in_order() {
    let mut g = game();
    let start = ground(&g, 0, 0);
    let tank = spawn(&mut g, 0, "c_abrams", start);
    let pts = [ground(&g, 25, 0), ground(&g, 25, 25), ground(&g, 0, 25)];
    g.command(
        0,
        Command::Move {
            ids: vec![tank],
            x: pts[0].0,
            z: pts[0].1,
        },
    )
    .unwrap();
    for p in &pts[1..] {
        g.command(
            0,
            queue(Command::Move {
                ids: vec![tank],
                x: p.0,
                z: p.1,
            }),
        )
        .unwrap();
    }
    assert_eq!(
        g.entities[&tank].tac.orders.len(),
        2,
        "two waypoints wait behind the first move"
    );
    let mut reached = Vec::new();
    for _ in 0..30 * 90 {
        g.step();
        let e = &g.entities[&tank];
        for (k, p) in pts.iter().enumerate() {
            if dist(e, *p) < 4000 && !reached.contains(&k) {
                reached.push(k);
            }
        }
        if reached.len() == 3 && e.order == Order::Idle {
            break;
        }
    }
    assert_eq!(reached, vec![0, 1, 2], "visits each waypoint in turn");
    assert!(g.entities[&tank].tac.orders.is_empty());
}

#[test]
fn an_idle_unit_starts_a_queued_order_at_once_and_a_plain_order_clears_the_queue() {
    let mut g = game();
    let tank = {
        let p = ground(&g, 0, 0);
        spawn(&mut g, 0, "c_abrams", p)
    };
    let a = ground(&g, 30, 0);
    let b = ground(&g, 30, 30);
    g.command(
        0,
        queue(Command::Move {
            ids: vec![tank],
            x: a.0,
            z: a.1,
        }),
    )
    .unwrap();
    assert_eq!(g.entities[&tank].order, Order::Move { x: a.0, z: a.1 });
    assert!(g.entities[&tank].tac.orders.is_empty());
    g.command(
        0,
        queue(Command::Move {
            ids: vec![tank],
            x: b.0,
            z: b.1,
        }),
    )
    .unwrap();
    assert_eq!(g.entities[&tank].tac.orders.len(), 1);
    // Without Shift: the new order replaces everything.
    g.command(0, Command::Stop { ids: vec![tank] }).unwrap();
    assert!(g.entities[&tank].tac.orders.is_empty());
    assert_eq!(g.entities[&tank].order, Order::Idle);
}

#[test]
fn a_group_keeps_its_formation_at_each_waypoint() {
    let mut g = game();
    let ids: Vec<EntityId> = (0..4)
        .map(|k| {
            let p = ground(&g, k * 4, 0);
            spawn(&mut g, 0, "c_abrams", p)
        })
        .collect();
    let a = ground(&g, 10, 30);
    let b = ground(&g, 40, 30);
    g.command(
        0,
        Command::Move {
            ids: ids.clone(),
            x: a.0,
            z: a.1,
        },
    )
    .unwrap();
    g.command(
        0,
        queue(Command::Move {
            ids: ids.clone(),
            x: b.0,
            z: b.1,
        }),
    )
    .unwrap();
    let slots: Vec<(i32, i32)> = ids
        .iter()
        .map(|id| match g.entities[id].tac.orders[0] {
            orders::Waypoint::Move { x, z } => (x, z),
            ref w => panic!("unexpected {w:?}"),
        })
        .collect();
    for (i, p) in slots.iter().enumerate() {
        for q in &slots[i + 1..] {
            assert!(p != q, "each unit has its own slot");
        }
    }
}

#[test]
fn a_queued_attack_then_move_moves_on_after_the_kill() {
    let mut g = game();
    let tank = {
        let p = ground(&g, 0, 0);
        spawn(&mut g, 0, "c_abrams", p)
    };
    let foe = {
        let p = ground(&g, 20, 0);
        spawn(&mut g, 1, "a_militia", p)
    };
    let home = ground(&g, -20, 20);
    g.command(
        0,
        Command::Attack {
            ids: vec![tank],
            target: foe,
        },
    )
    .unwrap();
    g.command(
        0,
        queue(Command::Move {
            ids: vec![tank],
            x: home.0,
            z: home.1,
        }),
    )
    .unwrap();
    let mut done = false;
    for _ in 0..30 * 90 {
        g.step();
        if !g.entities.contains_key(&foe) && dist(&g.entities[&tank], home) < 4000 {
            done = true;
            break;
        }
    }
    assert!(done, "killed the target, then drove to the queued point");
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
