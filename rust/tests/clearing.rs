//! Ground work: building pads graded flat, dozers clearing trees and rock,
//! blasts knocking trees down.
use faultline_core::terrain::FOREST;
use faultline_core::*;

fn game(map: &str) -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 9,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig {
                    faction: Faction::Coalition,
                    team: 0,
                    starting_credits: 50_000,
                },
                PlayerConfig {
                    faction: Faction::Meridian,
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

fn spawn(g: &mut Game, id: &str, x: i32, z: i32) -> EntityId {
    g.players[0].credits += 100_000;
    g.command(
        0,
        Command::SpawnCatalogUnit {
            unit_id: id.into(),
            x,
            z,
        },
    )
    .unwrap();
    g.players[0].credits -= 100_000;
    *g.entities.keys().max().unwrap()
}

fn run(g: &mut Game, ticks: u32) {
    for _ in 0..ticks {
        g.step();
        g.drain_events();
    }
}

fn hq(g: &Game, owner: usize) -> (i32, i32) {
    g.entities
        .values()
        .find(|e| e.owner == owner && e.kind == EntityKind::Building)
        .map(|e| (e.x, e.z))
        .unwrap()
}

/// Nearest forest cell to a point that a dozer can drive up to.
fn forest_near(g: &Game, x: i32, z: i32) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let mut best = None;
    for cz in 0..t.n as i32 {
        for cx in 0..t.n as i32 {
            if t.blocker(cx as usize, cz as usize) != Some(FOREST) {
                continue;
            }
            // Open ground a few cells to one side, for the dozer to start on.
            if !(1..=4).all(|k| t.walkable_cell(cx - k, cz, false)) {
                continue;
            }
            let (wx, wz) = t.cell_center(cx, cz);
            let d = i64::from(wx - x).pow(2) + i64::from(wz - z).pow(2);
            if best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, (cx, cz)));
            }
        }
    }
    best.expect("a forest on the map").1
}

#[test]
fn clearing_round_trips_through_lan_and_snapshots() {
    let mut g = game("crossroads");
    let (hx, hz) = hq(&g, 0);
    let (cx, cz) = forest_near(&g, hx, hz);
    let t = g.terrain.as_ref().unwrap();
    let (fx, fz) = t.cell_center(cx, cz);
    let (sx, sz) = t.cell_center(cx - 3, cz);
    let dozer = spawn(&mut g, "c_dozer", sx, sz);
    g.command(
        0,
        Command::Clear {
            ids: vec![dozer],
            x: fx,
            z: fz,
        },
    )
    .unwrap();
    run(&mut g, 20 * 30);
    let json = serde_json::to_string(&g).unwrap();
    let mut h: Game = serde_json::from_str(&json).unwrap();
    assert_eq!(g.fingerprint(), h.fingerprint());
    run(&mut g, 300);
    run(&mut h, 300);
    assert_eq!(g.fingerprint(), h.fingerprint());
    let (a, b) = (g.terrain.as_ref().unwrap(), h.terrain.as_ref().unwrap());
    assert_eq!(a.revision, b.revision);
    assert_eq!(a.blockers(), b.blockers());
    assert_eq!(a.fallen, b.fallen);
}
