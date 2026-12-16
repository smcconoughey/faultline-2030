//! Civilian buildings: empty ones belong to nobody, the infantry inside hold them.
use faultline_core::*;

fn game(map: &str) -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 3,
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
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(x, z);
    let (cx, cz) = t.nearest_walkable(cx, cz, true, 20).unwrap();
    let (x, z) = t.cell_center(cx, cz);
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
    g.players[owner].credits -= 100_000;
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

#[test]
fn towns_are_placed_and_belong_to_nobody() {
    let g = game("dustdevil");
    assert!(g.civ.len() >= 5, "Dust Devil has a town: {}", g.civ.len());
    for s in &g.civ {
        assert!(
            !g.entities.contains_key(&s.id),
            "empty buildings are not anyone's"
        );
    }
    // The same map gives the same buildings every time.
    let h = game("dustdevil");
    assert_eq!(
        g.civ.iter().map(|s| (s.id, s.site)).collect::<Vec<_>>(),
        h.civ.iter().map(|s| (s.id, s.site)).collect::<Vec<_>>()
    );
}

#[test]
fn infantry_take_a_house_hold_it_and_leave_it_empty() {
    let mut g = game("dustdevil");
    let (id, x, z) = first_civ(&g, "civ_house");
    let a = spawn(&mut g, 0, "c_javelin", x + 9000, z);
    let b = spawn(&mut g, 0, "c_javelin", x + 9000, z + 2000);
    let dozer = g
        .entities
        .values()
        .find(|e| e.owner == 0 && e.catalog_id.as_deref() == Some("c_dozer"))
        .unwrap()
        .id;
    assert!(
        g.command(
            0,
            Command::Enter {
                ids: vec![dozer],
                target: id
            }
        )
        .is_err(),
        "no vehicles"
    );
    g.command(
        0,
        Command::Enter {
            ids: vec![a, b],
            target: id,
        },
    )
    .unwrap();
    run(&mut g, 12);
    assert_eq!(g.entities[&a].inside, Some(id));
    assert_eq!(g.entities[&b].inside, Some(id));
    let house = &g.entities[&id];
    assert_eq!(house.owner, 0);
    assert!(house.civ_sight > 0, "sees through its spotters");
    // The enemy can't walk in while it's held.
    let foe = spawn(&mut g, 1, "a_rpg", x - 9000, z);
    assert!(g
        .command(
            1,
            Command::Enter {
                ids: vec![foe],
                target: id
            }
        )
        .is_err());
    g.command(
        0,
        Command::Unload {
            carrier: id,
            one: None,
        },
    )
    .unwrap();
    run(&mut g, 1);
    assert!(!g.entities.contains_key(&id), "empty again");
    assert!(g.civ_vacant(id).is_some());
    // Now the other side can take it.
    g.command(
        1,
        Command::Enter {
            ids: vec![foe],
            target: id,
        },
    )
    .unwrap();
}

#[test]
fn a_destroyed_house_is_a_ruin_and_its_garrison_gets_out() {
    let mut g = game("dustdevil");
    let (id, x, z) = first_civ(&g, "civ_house");
    let a = spawn(&mut g, 0, "c_javelin", x + 9000, z);
    g.command(
        0,
        Command::Enter {
            ids: vec![a],
            target: id,
        },
    )
    .unwrap();
    run(&mut g, 12);
    assert_eq!(g.entities[&a].inside, Some(id));
    g.entities.get_mut(&id).unwrap().hp = 0;
    run(&mut g, 1);
    assert!(g.civ.iter().find(|s| s.id == id).unwrap().ruined);
    assert!(g.entities[&a].inside.is_none() && g.entities[&a].hp > 0);
    run(&mut g, 1);
    assert!(g.civ_vacant(id).is_none() && !g.entities.contains_key(&id));
}

#[test]
fn forts_count_two_strategic_points_for_their_holder() {
    let mut g = game("crossroads");
    g.set_strategic_points(true);
    let forts = g
        .civ
        .iter()
        .filter(|s| s.vacant.as_ref().unwrap().catalog_id.as_deref() == Some("civ_fort"))
        .count() as i64;
    assert!(forts > 0);
    run(&mut g, 1);
    let base = g.vp.total;
    let derricks = g
        .objectives
        .iter()
        .map(|o| {
            if o.kind == ObjectiveKind::Refinery {
                3
            } else {
                1
            }
        })
        .sum::<i64>();
    assert_eq!(base, derricks + 2 * forts);
    let (id, x, z) = first_civ(&g, "civ_fort");
    let a = spawn(&mut g, 0, "c_javelin", x + 10000, z);
    g.command(
        0,
        Command::Enter {
            ids: vec![a],
            target: id,
        },
    )
    .unwrap();
    run(&mut g, 14);
    assert_eq!(g.entities[&a].inside, Some(id));
    assert!(g.vp.held.get(&0).copied().unwrap_or(0) >= 2);
}
