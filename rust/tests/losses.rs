//! Field revive, fallen heroes, Ashfall rubble and Meridian dark factories.
use faultline_core::*;

fn game(a: Faction, b: Faction) -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 5,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig {
                    faction: a,
                    team: 0,
                    starting_credits: 6000,
                },
                PlayerConfig {
                    faction: b,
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
    g.players[owner].credits -= 100_000;
    *g.entities.keys().max().unwrap()
}

fn field(g: &Game) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(0, 0);
    let (cx, cz) = t.nearest_walkable(cx, cz, false, 20).unwrap();
    t.cell_center(cx, cz)
}

fn run(g: &mut Game, secs: u32) -> Vec<GameEvent> {
    let mut out = Vec::new();
    for _ in 0..secs * TICKS_PER_SECOND {
        g.step();
        out.extend(g.events.drain(..));
    }
    out
}

#[test]
fn medics_revive_fallen_infantry_once_per_cooldown() {
    let mut g = game(Faction::Coalition, Faction::Ashfall);
    let (x, z) = field(&g);
    let medic = spawn(&mut g, 0, "c_medic", x, z);
    let a = spawn(&mut g, 0, "c_javelin", x + 3000, z);
    let b = spawn(&mut g, 0, "c_javelin", x - 3000, z);
    g.entities.get_mut(&a).unwrap().vet = 1;
    g.entities.get_mut(&a).unwrap().hp = 0;
    let ev = run(&mut g, 1);
    assert!(ev
        .iter()
        .any(|e| matches!(e, GameEvent::Downed { medic: m, .. } if *m == medic)));
    let ev = run(&mut g, 5);
    let back = ev
        .iter()
        .find_map(|e| match e {
            GameEvent::Revived { id, .. } => Some(*id),
            _ => None,
        })
        .expect("revived");
    let u = &g.entities[&back];
    assert_eq!(u.catalog_id.as_deref(), Some("c_javelin"));
    assert_eq!(u.vet, 1, "keeps rank");
    assert!(u.hp < u.spec.hp / 2, "comes back wounded");
    // The medic is on cooldown: the next one stays dead.
    g.entities.get_mut(&b).unwrap().hp = 0;
    let ev = run(&mut g, 6);
    assert!(!ev
        .iter()
        .any(|e| matches!(e, GameEvent::Downed { .. } | GameEvent::Revived { .. })));
}

#[test]
fn veterans_report_when_they_fall() {
    let mut g = game(Faction::Coalition, Faction::Ashfall);
    let (x, z) = field(&g);
    let u = spawn(&mut g, 0, "c_javelin", x, z);
    g.entities.get_mut(&u).unwrap().vet = 2;
    g.entities.get_mut(&u).unwrap().kills = 7;
    g.entities.get_mut(&u).unwrap().hp = 0;
    let ev = run(&mut g, 1);
    assert!(ev
        .iter()
        .any(|e| matches!(e, GameEvent::Fallen { id, vet: 2, kills: 7, .. } if *id == u)));
}

#[test]
fn ashfall_rebuilds_on_rubble_at_half_price() {
    let mut g = game(Faction::Coalition, Faction::Ashfall);
    let (sx, sz) = g.starts[1];
    let worker = g
        .entities
        .values()
        .find(|e| e.owner == 1 && e.catalog_id.as_deref() == Some("a_worker"))
        .unwrap()
        .id;
    let mut done = false;
    'outer: for r in [24_000, 30_000, 36_000] {
        for k in 0..8 {
            let (dx, dz) = [
                (1, 0),
                (0, 1),
                (-1, 0),
                (0, -1),
                (1, 1),
                (-1, 1),
                (1, -1),
                (-1, -1),
            ][k];
            let (x, z) = (sx + dx * r, sz + dz * r);
            let b = spawn(&mut g, 1, "ashfall_barracks", x, z);
            let (bx, bz) = (g.entities[&b].x, g.entities[&b].z);
            g.entities.get_mut(&b).unwrap().hp = 0;
            run(&mut g, 1);
            assert_eq!(g.rubble.len(), 1);
            let before = g.players[1].credits;
            if g.command(
                1,
                Command::Construct {
                    builders: vec![worker],
                    building_id: "ashfall_barracks".into(),
                    x: bx,
                    z: bz,
                    rot: 0,
                },
            )
            .is_ok()
            {
                assert_eq!(before - g.players[1].credits, 200);
                assert!(g.rubble.is_empty());
                done = true;
                break 'outer;
            }
            g.rubble.clear();
        }
    }
    assert!(done, "found a spot to rebuild");
}

#[test]
fn dark_factories_queue_their_own_army() {
    let mut g = game(Faction::Meridian, Faction::Ashfall);
    let (x, z) = field(&g);
    let bar = spawn(&mut g, 0, "meridian_barracks", x, z);
    assert!(
        g.command(0, Command::Dark { building: bar }).is_err(),
        "needs a tech center"
    );
    spawn(&mut g, 0, "meridian_tech", x + 20_000, z);
    spawn(&mut g, 0, "meridian_power", x - 20_000, z);
    g.command(0, Command::Dark { building: bar }).unwrap();
    g.players[0].credits = 5000;
    run(&mut g, 2);
    assert!(!g.entities[&bar].production.is_empty(), "queued a unit");
    // Coalition can't.
    let mut c = game(Faction::Coalition, Faction::Ashfall);
    let b = spawn(&mut c, 0, "coalition_barracks", x, z);
    spawn(&mut c, 0, "coalition_tech", x + 20_000, z);
    assert!(c.command(0, Command::Dark { building: b }).is_err());
}
