//! Work-order rules ported from sim.js: jamming, HARM, decoy salvos against
//! C-RAM magazines, sapper charges, the tech gate, haulers and wall sliding.
use faultline_core::*;

fn game(second: Faction) -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 31,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig { faction: Faction::Coalition, team: 0, starting_credits: 6000 },
                PlayerConfig { faction: second, team: 1, starting_credits: 6000 },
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
    g.command(owner, Command::SpawnCatalogUnit { unit_id: id.into(), x, z }).unwrap();
    *g.entities.keys().max().unwrap()
}

fn field(g: &Game, dx: i32) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(dx, 40_000);
    let (cx, cz) = t.nearest_walkable(cx, cz, false, 30).unwrap();
    t.cell_center(cx, cz)
}

fn steps(g: &mut Game, n: u32) {
    for _ in 0..n {
        g.step();
        g.events.clear();
    }
}

#[test]
fn a_tank_driven_at_a_wall_goes_round_it() {
    let mut g = game(Faction::Meridian);
    let (x, z) = field(&g, 0);
    spawn(&mut g, 0, "coalition_power", x, z);
    let tank = spawn(&mut g, 0, "c_abrams", x - 14_000, z + 300);
    g.command(0, Command::Move { ids: vec![tank], x: x + 14_000, z: z + 300 }).unwrap();
    steps(&mut g, 30 * 25);
    let e = &g.entities[&tank];
    assert!((e.x - (x + 14_000)).abs() < 4000 && (e.z - z).abs() < 5000, "arrived, at ({}, {})", e.x - x, e.z - z);
}
