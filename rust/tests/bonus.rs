//! Aimed formations, queued construction, easier supply crates and the
//! bonus buildings Outpost crates deploy.
use faultline_core::*;

fn game(seed: u32) -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig { faction: Faction::Coalition, team: 0, starting_credits: 6000 },
                PlayerConfig { faction: Faction::Ashfall, team: 1, starting_credits: 6000 },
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

fn field(g: &Game) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(0, 0);
    let (cx, cz) = t.nearest_walkable(cx, cz, false, 20).unwrap();
    t.cell_center(cx, cz)
}

#[test]
fn aim_rejects_bad_input() {
    let mut g = game(4);
    let (x, z) = field(&g);
    let u = spawn(&mut g, 0, "c_ranger", x, z);
    let e = spawn(&mut g, 1, "a_militia", x + 3000, z);
    let bad = |ids: Vec<EntityId>, fx, fz, width| Command::Aim { ids, x, z, fx, fz, width, attack: false };
    assert!(g.command(0, bad(vec![u], 0, 0, 0)).is_err());
    assert!(g.command(0, bad(vec![u], 5000, 0, 0)).is_err());
    assert!(g.command(0, bad(vec![u], 1000, 0, -1)).is_err());
    assert!(g.command(0, bad(vec![e], 1000, 0, 0)).is_err());
    assert!(g.command(0, bad(vec![], 1000, 0, 0)).is_err());
}

