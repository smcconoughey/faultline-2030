//! Naval warfare: the Tidewater Strait map, water that blocks ground units
//! and carries ships, naval yards on the coast, faction fleets, sea-only
//! weapons, deck guns, pirate boarding, dock repairs and bot fleets.
use faultline_core::*;

fn game(a: Faction, b: Faction) -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 7,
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
        "tidewater",
    )
    .expect("tidewater loads");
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

fn run(g: &mut Game, ticks: u32) -> Vec<GameEvent> {
    let mut out = Vec::new();
    for _ in 0..ticks {
        g.step();
        out.extend(g.events.drain(..));
    }
    out
}

fn on_water(g: &Game, x: i32, z: i32) -> bool {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(x, z);
    t.navigable_cell(cx, cz)
}

/// Open water near (x, z), map units.
fn water(g: &Game, x: f64, z: f64) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell((x * 1000.0) as i32, (z * 1000.0) as i32);
    let body = (1..t.water().size.len() as u16)
        .max_by_key(|&b| t.water_body_size(b))
        .unwrap();
    let (cx, cz) = t.nearest_water(cx, cz, body, 60, 3).expect("water near");
    t.cell_center(cx, cz)
}

fn hq(g: &Game, owner: usize) -> (i32, i32) {
    let e = g
        .entities
        .values()
        .find(|e| e.owner == owner && e.catalog_id.as_deref().is_some_and(|c| c.ends_with("_hq")))
        .unwrap();
    (e.x, e.z)
}

#[test]
fn water_blocks_ground_units_and_carries_ships() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let (hx, hz) = hq(&g, 0);
    let tank = spawn(&mut g, 0, "c_abrams", hx + 10_000, hz + 10_000);
    let (wx, wz) = water(&g, -60.0, -175.0);
    g.command(
        0,
        Command::Move {
            ids: vec![tank],
            x: wx,
            z: wz,
        },
    )
    .unwrap();
    for _ in 0..30 * 40 {
        run(&mut g, 1);
        let t = &g.entities[&tank];
        assert!(
            !on_water(&g, t.x, t.z),
            "a tank drove into the sea at {:?}",
            (t.x, t.z)
        );
    }
    // A patrol boat sails from one harbour to the other without touching land.
    let boat = spawn(&mut g, 0, "c_mkvi", wx, wz);
    let (tx, tz) = water(&g, 60.0, 175.0);
    g.command(
        0,
        Command::Move {
            ids: vec![boat],
            x: tx,
            z: tz,
        },
    )
    .unwrap();
    let mut arrived = false;
    for _ in 0..30 * 120 {
        run(&mut g, 1);
        let b = &g.entities[&boat];
        assert!(
            on_water(&g, b.x, b.z),
            "the boat ran aground at {:?}",
            (b.x, b.z)
        );
        if (((b.x - tx) as f64).hypot((b.z - tz) as f64)) < 12_000.0 {
            arrived = true;
            break;
        }
    }
    assert!(arrived, "the boat crossed the strait");
}

#[test]
fn bots_take_to_the_sea_on_tidewater() {
    let mut g = game(Faction::Coalition, Faction::Ashfall);
    let catalog = GameCatalog::embedded();
    let mut ships = [0; 2];
    while g.tick < 30 * 60 * 11 && !g.over {
        g.ai_step(0, 2).unwrap();
        g.ai_step(1, 2).unwrap();
        g.step();
        for e in g.events.drain(..) {
            if let GameEvent::UnitProduced { owner, unit_id, .. } = e {
                if catalog.unit(&unit_id).is_some_and(|d| d["naval"] == true) {
                    ships[owner] += 1;
                }
            }
        }
    }
    let yards = g
        .entities
        .values()
        .filter(|e| {
            e.catalog_id
                .as_deref()
                .is_some_and(|c| c.ends_with("_navalyard"))
        })
        .count();
    assert!(
        yards >= 1 && ships.iter().sum::<i32>() >= 3,
        "bots built yards ({yards}) and fleets ({ships:?})"
    );
}
