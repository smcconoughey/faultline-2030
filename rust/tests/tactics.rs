//! Wrecks and salvage, Ashfall and Coalition unit specials, spotting,
//! marked powers, satellites and rounds in flight.
use faultline_core::*;

fn game(a: Faction, b: Faction) -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 11,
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

fn field(g: &Game, dx: i32) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(dx, 40_000);
    let (cx, cz) = t.nearest_walkable(cx, cz, false, 30).unwrap();
    t.cell_center(cx, cz)
}

fn run(g: &mut Game, ticks: u32) -> Vec<GameEvent> {
    let mut out = Vec::new();
    for _ in 0..ticks {
        g.step();
        out.extend(g.events.drain(..));
    }
    out
}

fn attack(g: &mut Game, owner: usize, ids: Vec<EntityId>, target: EntityId) {
    g.command(owner, Command::Attack { ids, target }).unwrap();
}

#[test]
fn games_with_rounds_stay_deterministic() {
    let play = || {
        let mut g = game(Faction::Coalition, Faction::Ashfall);
        let (x, z) = field(&g, 0);
        let t = spawn(&mut g, 0, "c_abrams", x, z);
        let a = spawn(&mut g, 1, "a_grad", x, z + 36_000);
        let b = spawn(&mut g, 1, "a_mortar", x + 4000, z + 30_000);
        attack(&mut g, 1, vec![a, b], t);
        run(&mut g, 30 * 10);
        g.fingerprint()
    };
    assert_eq!(play(), play());
}
