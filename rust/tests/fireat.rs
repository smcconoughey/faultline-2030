//! Force attack: firing on the ground, a bridge or an empty building.
use faultline_core::terrain::BROKEN;
use faultline_core::*;

fn game(map: &str) -> Game {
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
        map,
    )
    .expect("map loads");
    g.set_fog(false);
    g
}

fn spawn(g: &mut Game, owner: usize, id: &str, x: i32, z: i32) -> EntityId {
    let credits = g.players[owner].credits;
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
    g.players[owner].credits = credits;
    *g.entities.keys().max().unwrap()
}

fn run(g: &mut Game, secs: u32) -> Vec<GameEvent> {
    let mut out = Vec::new();
    for _ in 0..secs * TICKS_PER_SECOND {
        g.step();
        out.extend(g.events.drain(..));
    }
    out
}

fn first_civ(g: &Game, kind: &str) -> (EntityId, i32, i32) {
    let s = g
        .civ
        .iter()
        .find(|s| s.vacant.as_ref().unwrap().catalog_id.as_deref() == Some(kind))
        .expect("map has one");
    let v = s.vacant.as_ref().unwrap();
    (s.id, v.x, v.z)
}

fn ground_shots(evs: &[GameEvent], by: EntityId) -> usize {
    evs.iter()
        .filter(|e| matches!(e, GameEvent::Fired { by: b, target, .. } if *b == by && *target == sim::fireat::GROUND_TARGET))
        .count()
}

#[test]
fn tanks_flatten_an_empty_house_and_then_stop() {
    let mut g = game("dustdevil");
    let (id, x, z) = first_civ(&g, "civ_house");
    let tanks: Vec<EntityId> = (0..3)
        .map(|k| spawn(&mut g, 0, "c_abrams", x + 30_000, z + k * 4000 - 4000))
        .collect();
    g.command(
        0,
        Command::FireAt {
            ids: tanks.clone(),
            x,
            z,
        },
    )
    .unwrap();
    let evs = run(&mut g, 90);
    let slot = g.civ.iter().find(|s| s.id == id).unwrap();
    assert!(
        slot.ruined,
        "house still standing: {:?}",
        slot.vacant.as_ref().map(|v| v.hp)
    );
    assert!(evs
        .iter()
        .any(|e| matches!(e, GameEvent::CivRuined { id: r, .. } if *r == id)));
    assert!(ground_shots(&evs, tanks[0]) > 0);
    for t in &tanks {
        assert!(
            matches!(g.entities[t].order, Order::Idle),
            "{:?}",
            g.entities[t].order
        );
    }
}

#[test]
fn rifles_cannot_knock_a_house_down() {
    let mut g = game("dustdevil");
    let (id, x, z) = first_civ(&g, "civ_house");
    let hp = g.civ_vacant(id).unwrap().hp;
    let rifles: Vec<EntityId> = (0..4)
        .map(|k| spawn(&mut g, 0, "c_ranger", x + 12_000, z + k * 1500))
        .collect();
    g.command(
        0,
        Command::FireAt {
            ids: rifles.clone(),
            x,
            z,
        },
    )
    .unwrap();
    let evs = run(&mut g, 30);
    assert!(ground_shots(&evs, rifles[0]) > 0, "they do fire");
    assert_eq!(g.civ_vacant(id).unwrap().hp, hp);
    // Fire on a standing building goes on until told otherwise.
    assert!(matches!(g.entities[&rifles[0]].order, Order::FireAt { .. }));
    g.command(
        0,
        Command::Stop {
            ids: rifles.clone(),
        },
    )
    .unwrap();
    g.step();
    assert!(!matches!(
        g.entities[&rifles[0]].order,
        Order::FireAt { .. }
    ));
}

#[test]
fn force_attack_drops_a_bridge() {
    let mut g = game("frostline");
    let i = (0..g.bridges.len())
        .min_by_key(|&i| {
            let (x, z) = g.bridges[i].at;
            i64::from(x).pow(2) + i64::from(z).pow(2)
        })
        .unwrap();
    let (bx, bz) = g.bridges[i].at;
    // Walk in from well off: the order brings them into range first.
    let t = g.terrain.as_ref().unwrap();
    let mut start = None;
    'find: for r in (30..60).step_by(5) {
        for (dx, dz) in [(0, -1), (0, 1), (1, 0), (-1, 0)] {
            let (x, z) = (bx + dx * r * 1000, bz + dz * r * 1000);
            let (cx, cz) = t.world_cell(x, z);
            if t.walkable_cell(cx, cz, false) {
                start = Some((x, z));
                break 'find;
            }
        }
    }
    let (sx, sz) = start.expect("open ground near the bridge");
    let tanks: Vec<EntityId> = (0..4)
        .map(|k| spawn(&mut g, 0, "c_abrams", sx + k * 2500, sz))
        .collect();
    g.command(
        0,
        Command::FireAt {
            ids: tanks.clone(),
            x: bx,
            z: bz,
        },
    )
    .unwrap();
    let evs = run(&mut g, 120);
    assert!(
        evs.iter()
            .any(|e| matches!(e, GameEvent::BridgeDown { bridge, .. } if *bridge as usize == i)),
        "bridge at {}",
        g.bridges[i].hp
    );
    let t = g.terrain.as_ref().unwrap();
    assert!(g.bridges[i]
        .cells
        .iter()
        .all(|&c| t.blockers()[c as usize] == BROKEN));
    for t in &tanks {
        assert!(matches!(g.entities[t].order, Order::Idle));
    }
}

#[test]
fn ground_fire_hurts_the_enemy_but_spares_friends() {
    let mut g = game("dustdevil");
    let (x, z) = (0, 0);
    let tank = spawn(&mut g, 0, "c_abrams", x + 20_000, z);
    let friend = spawn(&mut g, 0, "c_ranger", x, z + 500);
    let foe = spawn(&mut g, 1, "a_technical", x, z - 500);
    let (fh, eh) = (g.entities[&friend].hp, g.entities[&foe].hp);
    // The foe stays put: it is told to hold where it is.
    g.command(
        0,
        Command::FireAt {
            ids: vec![tank],
            x,
            z,
        },
    )
    .unwrap();
    for _ in 0..(TICKS_PER_SECOND * 20) {
        g.step();
        g.events.clear();
        if let Some(e) = g.entities.get_mut(&foe) {
            e.order = Order::Idle;
            e.cooldown = 1_000;
        }
        if let Some(e) = g.entities.get_mut(&friend) {
            e.order = Order::Idle;
        }
    }
    assert!(
        g.entities.get(&foe).is_none_or(|e| e.hp < eh),
        "the foe took hits"
    );
    assert_eq!(g.entities[&friend].hp, fh, "friends are spared");
}

#[test]
fn ground_fire_needs_a_ground_gun_and_a_spot_on_the_map() {
    let mut g = game("dustdevil");
    let tank = spawn(&mut g, 0, "c_abrams", 0, 0);
    assert!(
        g.command(
            1,
            Command::FireAt {
                ids: vec![tank],
                x: 0,
                z: 0
            }
        )
        .is_err(),
        "not theirs"
    );
    assert!(
        g.command(
            0,
            Command::FireAt {
                ids: vec![tank],
                x: i32::MAX / 2,
                z: 0
            }
        )
        .is_err(),
        "off the map"
    );
    g.command(
        0,
        Command::FireAt {
            ids: vec![tank],
            x: 5000,
            z: 0,
        },
    )
    .unwrap();
    assert!(matches!(
        g.entities[&tank].order,
        Order::FireAt { x: 5000, z: 0 }
    ));
}
