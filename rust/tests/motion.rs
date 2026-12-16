//! Units keep apart: group moves spread out, overlapping units push apart.
use faultline_core::*;

fn game() -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 4,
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

fn field(g: &Game, x: i32, z: i32) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(x, z);
    let (cx, cz) = t.nearest_walkable(cx, cz, false, 30).unwrap();
    t.cell_center(cx, cz)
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

fn radius(id: &str) -> i64 {
    (data::GameCatalog::embedded().unit(id).unwrap()["r"]
        .as_f64()
        .unwrap()
        * 1000.0) as i64
}

fn worst_overlap(g: &Game, ids: &[EntityId]) -> f64 {
    let mut worst = 0.0f64;
    for (i, a) in ids.iter().enumerate() {
        for b in &ids[i + 1..] {
            let (ea, eb) = (&g.entities[a], &g.entities[b]);
            let d = (((ea.x - eb.x) as f64).powi(2) + ((ea.z - eb.z) as f64).powi(2)).sqrt();
            let min = (radius(ea.catalog_id.as_deref().unwrap())
                + radius(eb.catalog_id.as_deref().unwrap())) as f64;
            worst = worst.max(1.0 - d / min);
        }
    }
    worst
}

#[test]
fn a_group_move_ends_in_a_formation_not_a_pile() {
    let mut g = game();
    let (x, z) = field(&g, 0, 40_000);
    let ids: Vec<EntityId> = (0..12)
        .map(|i| {
            spawn(
                &mut g,
                if i % 2 == 0 { "c_abrams" } else { "c_javelin" },
                x + (i % 4) * 4000,
                z + (i / 4) * 4000,
            )
        })
        .collect();
    let (gx, gz) = field(&g, 0, 70_000);
    g.command(
        0,
        Command::Move {
            ids: ids.clone(),
            x: gx,
            z: gz,
        },
    )
    .unwrap();
    let goals: std::collections::BTreeSet<(i32, i32)> = ids
        .iter()
        .map(|id| match g.entities[id].order {
            Order::Move { x, z } => (x, z),
            ref o => panic!("{o:?}"),
        })
        .collect();
    assert_eq!(goals.len(), ids.len(), "every unit gets its own slot");
    for _ in 0..30 * 40 {
        g.step();
    }
    assert!(
        worst_overlap(&g, &ids) < 0.2,
        "overlap {}",
        worst_overlap(&g, &ids)
    );
    for id in &ids {
        let e = &g.entities[id];
        let d = (((e.x - gx) as f64).powi(2) + ((e.z - gz) as f64).powi(2)).sqrt();
        assert!(d < 30_000.0, "unit {id} got there: {d}");
    }
}

#[test]
fn units_dropped_on_one_spot_spread_out() {
    let mut g = game();
    let (x, z) = field(&g, 0, 40_000);
    let ids: Vec<EntityId> = (0..8).map(|_| spawn(&mut g, "c_javelin", x, z)).collect();
    let tanks: Vec<EntityId> = (0..4)
        .map(|_| spawn(&mut g, "c_abrams", x + 15_000, z))
        .collect();
    for _ in 0..30 * 6 {
        g.step();
    }
    assert!(
        worst_overlap(&g, &ids) < 0.15,
        "infantry {}",
        worst_overlap(&g, &ids)
    );
    assert!(
        worst_overlap(&g, &tanks) < 0.15,
        "tanks {}",
        worst_overlap(&g, &tanks)
    );
}

#[test]
fn separation_is_deterministic() {
    let run = || {
        let mut g = game();
        let (x, z) = field(&g, 0, 40_000);
        let ids: Vec<EntityId> = (0..10).map(|_| spawn(&mut g, "c_javelin", x, z)).collect();
        g.command(
            0,
            Command::Move {
                ids,
                x: x + 20_000,
                z,
            },
        )
        .unwrap();
        for _ in 0..300 {
            g.step();
        }
        g.fingerprint()
    };
    assert_eq!(run(), run());
}
