//! Generals, ranks, research, upgrades and general powers.
use faultline_core::*;

fn game(seed: u32, second: Faction) -> Game {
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
                    faction: second,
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

fn power(g: &mut Game, owner: usize, id: &str, x: i32, z: i32) -> Result<(), GameError> {
    g.command(
        owner,
        Command::ActivatePower {
            power_id: id.into(),
            x,
            z,
        },
    )
}

#[test]
fn powers_are_deterministic() {
    let run = || {
        let mut g = game(77, Faction::Ashfall);
        let (x, z) = field(&g);
        for _ in 0..4 {
            spawn(&mut g, 1, "a_militia", x, z);
        }
        g.players[0].rank = 2;
        g.players[0].researched_powers.insert("carpet".into(), true);
        g.players[0].general = "c_air".into();
        let _ = g.set_general(0, "c_air");
        g.players[0].researched_powers.insert("carpet".into(), true);
        // Third powers need the Joint Ops Center.
        spawn(&mut g, 0, "coalition_tech", x + 40_000, z);
        power(&mut g, 0, "carpet", x, z).unwrap();
        steps(&mut g, 30 * 8);
        g.fingerprint()
    };
    assert_eq!(run(), run());
}
