//! Transports, garrisons and tunnels.
use faultline_core::*;

fn game(seed: u32) -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed,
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

fn steps(g: &mut Game, n: u32) {
    for _ in 0..n {
        g.step();
    }
}

fn enter(g: &mut Game, owner: usize, ids: Vec<EntityId>, target: EntityId) {
    g.command(owner, Command::Enter { ids, target }).unwrap();
}

#[test]
fn infantry_garrisons_a_bunker_and_unloads() {
    let mut g = game(61);
    let (x, z) = field(&g);
    let bunker = spawn(&mut g, 0, "coalition_bunker", x, z);
    let a = spawn(&mut g, 0, "c_ranger", x + 9000, z);
    let b = spawn(&mut g, 0, "c_engineer", x + 9000, z + 2000);
    enter(&mut g, 0, vec![a, b], bunker);
    steps(&mut g, 150);
    assert_eq!(g.entities[&a].inside, Some(bunker));
    assert_eq!(g.entities[&b].inside, Some(bunker));
    assert_eq!(g.seats_used(&g.entities[&bunker]), 2);
    // Units inside ignore move orders.
    g.command(
        0,
        Command::Move {
            ids: vec![a],
            x: x + 20_000,
            z,
        },
    )
    .unwrap();
    steps(&mut g, 10);
    assert_eq!(g.entities[&a].inside, Some(bunker));
    g.command(
        0,
        Command::Unload {
            carrier: bunker,
            one: Some(a),
        },
    )
    .unwrap();
    assert_eq!(g.entities[&a].inside, None);
    assert_eq!(g.entities[&b].inside, Some(bunker));
    g.command(
        0,
        Command::Unload {
            carrier: bunker,
            one: None,
        },
    )
    .unwrap();
    assert_eq!(g.entities[&b].inside, None);
}

#[test]
fn vehicles_cannot_garrison_and_seats_run_out() {
    let mut g = game(62);
    let (x, z) = field(&g);
    let tower = spawn(&mut g, 0, "coalition_tower", x, z);
    let humvee = spawn(&mut g, 0, "c_humvee", x + 9000, z);
    assert!(g
        .command(
            0,
            Command::Enter {
                ids: vec![humvee],
                target: tower
            }
        )
        .is_err());
    let r: Vec<_> = (0..3)
        .map(|i| spawn(&mut g, 0, "c_ranger", x + 8000, z + i * 1500))
        .collect();
    enter(&mut g, 0, r.clone(), tower);
    steps(&mut g, 150);
    let inside = r
        .iter()
        .filter(|id| g.entities[id].inside.is_some())
        .count();
    assert_eq!(inside, 2, "a tower holds two");
}

#[test]
fn garrisoned_infantry_is_hidden_and_shoots_further() {
    let mut g = game(63);
    let (x, z) = field(&g);
    let bunker = spawn(&mut g, 0, "coalition_bunker", x, z);
    let rifle = spawn(&mut g, 0, "c_engineer", x + 6000, z);
    enter(&mut g, 0, vec![rifle], bunker);
    steps(&mut g, 120);
    assert_eq!(g.entities[&rifle].inside, Some(bunker));
    assert!(!g.sees(1, &g.entities[&rifle]));
    // An enemy just past normal range but inside the garrison bonus.
    let range = g.entities[&rifle].spec.range_milli;
    let target = spawn(&mut g, 1, "a_militia", x + range * 115 / 100, z);
    g.entities.get_mut(&target).unwrap().spec.hp = 100_000;
    g.entities.get_mut(&target).unwrap().hp = 100_000;
    g.entities.get_mut(&target).unwrap().spec.damage = 0;
    steps(&mut g, 90);
    assert!(
        g.entities[&target].hp < 100_000,
        "garrison should outrange the target"
    );
}

#[test]
fn riders_get_out_when_their_vehicle_dies() {
    let mut g = game(64);
    let (x, z) = field(&g);
    let humvee = spawn(&mut g, 0, "c_humvee", x, z);
    let r = spawn(&mut g, 0, "c_ranger", x + 3000, z);
    enter(&mut g, 0, vec![r], humvee);
    steps(&mut g, 60);
    assert_eq!(g.entities[&r].inside, Some(humvee));
    let full = g.entities[&r].hp;
    g.entities.get_mut(&humvee).unwrap().hp = 0;
    steps(&mut g, 1);
    assert!(!g.entities.contains_key(&humvee));
    let rider = &g.entities[&r];
    assert_eq!(rider.inside, None);
    assert_eq!(rider.hp, full * 6 / 10);
}

#[test]
fn a_shot_down_transport_kills_everyone_inside() {
    let mut g = game(65);
    let (x, z) = field(&g);
    let valor = spawn(&mut g, 0, "c_valor", x, z);
    let humvee = spawn(&mut g, 0, "c_humvee", x + 4000, z);
    let r = spawn(&mut g, 0, "c_ranger", x + 4000, z + 2000);
    enter(&mut g, 0, vec![r], humvee);
    steps(&mut g, 60);
    assert_eq!(g.entities[&r].inside, Some(humvee));
    enter(&mut g, 0, vec![humvee], valor);
    steps(&mut g, 90);
    assert_eq!(g.entities[&humvee].inside, Some(valor));
    // Humvee (3) + its rider (1) = 4 of 6 seats.
    assert_eq!(g.seats_used(&g.entities[&valor]), 4);
    g.entities.get_mut(&valor).unwrap().hp = 0;
    steps(&mut g, 1);
    assert!(!g.entities.contains_key(&humvee));
    assert!(!g.entities.contains_key(&r));
}

#[test]
fn tunnels_share_one_network_and_heal() {
    let mut g = game(66);
    let (x, z) = field(&g);
    let t1 = spawn(&mut g, 1, "ashfall_tunnel", x, z);
    let t2 = spawn(&mut g, 1, "ashfall_tunnel", x + 30_000, z);
    let m = spawn(&mut g, 1, "a_militia", x + 6000, z);
    enter(&mut g, 1, vec![m], t1);
    steps(&mut g, 120);
    assert!(g.entities[&m].inside.is_some());
    assert_eq!(g.occupants(&g.entities[&t2]), vec![m]);
    let hp = g.entities[&m].spec.hp / 2;
    g.entities.get_mut(&m).unwrap().hp = hp;
    steps(&mut g, 60);
    assert!(g.entities[&m].hp > hp);
    // Out of the far tunnel.
    g.command(
        1,
        Command::Unload {
            carrier: t2,
            one: None,
        },
    )
    .unwrap();
    assert!(g.entities[&m].x > x + 25_000);
    // In again, then lose both tunnels: the unit is lost with them.
    enter(&mut g, 1, vec![m], t2);
    steps(&mut g, 60);
    assert!(g.entities[&m].inside.is_some());
    g.entities.get_mut(&t1).unwrap().hp = 0;
    steps(&mut g, 1);
    assert!(g.entities.contains_key(&m), "one tunnel still stands");
    g.entities.get_mut(&t2).unwrap().hp = 0;
    steps(&mut g, 1);
    assert!(!g.entities.contains_key(&m));
}
