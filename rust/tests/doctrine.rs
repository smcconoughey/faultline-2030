//! Doctrines and Coalition vehicle kits.
use faultline_core::*;

fn game() -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 9,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig {
                    faction: Faction::Coalition,
                    team: 0,
                    starting_credits: 6000,
                },
                PlayerConfig {
                    faction: Faction::Meridian,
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
fn doctrine_needs_its_building_and_changes_stats() {
    let mut g = game();
    let (x, z) = field(&g);
    let tank = spawn(&mut g, 0, "c_abrams", x, z);
    let (speed, range) = (
        g.entities[&tank].spec.speed_milli,
        g.entities[&tank].spec.range_milli,
    );
    assert!(
        g.command(0, Command::Choose { id: "arms".into() }).is_err(),
        "needs a Joint Ops Center"
    );
    spawn(&mut g, 0, "coalition_tech", x - 30_000, z);
    g.command(0, Command::Choose { id: "arms".into() }).unwrap();
    assert_eq!(g.choice(0), Some("arms"));
    assert!(g.entities[&tank].spec.speed_milli > speed);
    // Swapping waits out the cooldown.
    assert!(g.command(0, Command::Choose { id: "prec".into() }).is_err());
    for _ in 0..30 * 61 {
        g.step();
    }
    g.command(0, Command::Choose { id: "prec".into() }).unwrap();
    let t = &g.entities[&tank];
    assert!((t.spec.speed_milli - speed).abs() <= 1, "speed restored");
    assert!(t.spec.range_milli > range);
}

#[test]
fn kits_cost_money_and_repair() {
    let mut g = game();
    let (x, z) = field(&g);
    let tank = spawn(&mut g, 0, "c_abrams", x, z);
    let inf = spawn(&mut g, 0, "c_ranger", x + 4000, z);
    let before = g.players[0].credits;
    g.command(
        0,
        Command::Kit {
            ids: vec![tank, inf],
            id: "fix".into(),
        },
    )
    .unwrap();
    assert_eq!(
        g.players[0].credits,
        before - 200,
        "only the vehicle takes a kit"
    );
    assert!(g.entities[&inf].kit.is_none());
    assert!(
        g.command(
            0,
            Command::Kit {
                ids: vec![tank],
                id: "aps".into()
            }
        )
        .is_err(),
        "one kit each"
    );
    let max = g.entities[&tank].spec.hp;
    g.entities.get_mut(&tank).unwrap().hp = max / 2;
    for _ in 0..30 * 20 {
        g.step();
    }
    assert!(
        g.entities[&tank].hp > max / 2 + max / 20,
        "repair drone works out of combat"
    );
}

#[test]
fn aps_stops_the_first_missile() {
    let mut g = game();
    let (x, z) = field(&g);
    // The HJ-12 is tandem and goes through; the Javelin is not.
    let tank = spawn(&mut g, 1, "m_armata", x, z);
    spawn(&mut g, 0, "c_javelin", x + 18_000, z);
    let mut seen = false;
    for _ in 0..30 * 10 {
        g.step();
        seen |= g
            .events
            .iter()
            .any(|e| matches!(e, GameEvent::Intercepted { id, .. } if *id == tank));
        g.drain_events();
    }
    assert!(seen, "the Armata's Afghanit should stop a Javelin");
}
