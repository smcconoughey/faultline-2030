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

#[test]
fn mixed_groups_take_an_auto_formation_by_role() {
    let mut g = game();
    let (x, z) = field(&g, 0, 20_000);
    let mut ids = Vec::new();
    let mut by_role: Vec<(&str, EntityId)> = Vec::new();
    for (i, id) in [
        "c_abrams",
        "c_abrams",
        "c_abrams",
        "c_javelin",
        "c_javelin",
        "c_javelin",
        "c_javelin",
        "c_medic",
        "c_paladin",
        "c_paladin",
        "c_humvee",
    ]
    .iter()
    .enumerate()
    {
        let e = spawn(
            &mut g,
            id,
            x + (i as i32 % 4) * 3000,
            z + (i as i32 / 4) * 3000,
        );
        ids.push(e);
        by_role.push((id, e));
    }
    // Move straight north (+z), far enough that facing is clear.
    let (gx, gz) = field(&g, x, z + 60_000);
    g.command(
        0,
        Command::Move {
            ids: ids.clone(),
            x: gx,
            z: gz,
        },
    )
    .unwrap();
    let slot = |id: EntityId| match g.entities[&id].order {
        Order::Move { x, z } => (x, z),
        ref o => panic!("{o:?}"),
    };
    let fwd = |id: EntityId| i64::from(slot(id).1);
    let avg = |name: &str| {
        let v: Vec<i64> = by_role
            .iter()
            .filter(|(n, _)| *n == name)
            .map(|(_, e)| fwd(*e))
            .collect();
        v.iter().sum::<i64>() / v.len() as i64
    };
    let (scout, armor, inf, med, arty) = (
        avg("c_humvee"),
        avg("c_abrams"),
        avg("c_javelin"),
        avg("c_medic"),
        avg("c_paladin"),
    );
    assert!(scout > armor, "scouts screen ahead: {scout} {armor}");
    assert!(armor > inf, "armour leads the infantry: {armor} {inf}");
    assert!(inf > med, "support behind the fighting ranks: {inf} {med}");
    assert!(
        med - arty >= 12_000,
        "artillery stands off at the rear: {med} {arty}"
    );
    let p: Vec<(i32, i32)> = by_role
        .iter()
        .filter(|(n, _)| *n == "c_paladin")
        .map(|(_, e)| slot(*e))
        .collect();
    let d = (((p[0].0 - p[1].0) as f64).powi(2) + ((p[0].1 - p[1].1) as f64).powi(2)).sqrt();
    assert!(d >= 7000.0, "guns dispersed: {d}");
}
