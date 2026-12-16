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

/// Each unit's own slot from its move order.
fn slots(g: &Game, ids: &[EntityId]) -> Vec<(EntityId, i32, i32)> {
    ids.iter()
        .map(|id| match g.entities[id].order {
            Order::Move { x, z } => (*id, x, z),
            ref o => panic!("{o:?}"),
        })
        .collect()
}

fn dist(g: &Game, id: EntityId, x: i32, z: i32) -> f64 {
    let e = &g.entities[&id];
    (((e.x - x) as f64).powi(2) + ((e.z - z) as f64).powi(2)).sqrt()
}

#[test]
fn a_group_reaches_its_own_slots() {
    let mut g = game();
    let (x, z) = field(&g, 0, 40_000);
    let ids: Vec<EntityId> = (0..16)
        .map(|i| {
            spawn(
                &mut g,
                ["c_abrams", "c_javelin", "c_bradley", "c_humvee"][i as usize % 4],
                x + (i % 4) * 3500,
                z + (i / 4) * 3500,
            )
        })
        .collect();
    let (gx, gz) = field(&g, 0, 75_000);
    g.command(0, Command::Move { ids: ids.clone(), x: gx, z: gz }).unwrap();
    let want = slots(&g, &ids);
    for _ in 0..30 * 45 {
        g.step();
    }
    for (id, sx, sz) in want {
        let d = dist(&g, id, sx, sz);
        assert!(d < 4_500.0, "unit {id} stopped {d} from its slot");
    }
}

#[test]
fn units_drive_through_a_crowd_of_idle_friends() {
    let mut g = game();
    let (x, z) = field(&g, 0, 40_000);
    // A block of idle infantry right across the route.
    let (bx, bz) = field(&g, x, z + 16_000);
    for i in 0..20 {
        spawn(&mut g, "c_javelin", bx - 8000 + (i % 10) * 1800, bz + (i / 10) * 1800);
    }
    let tanks: Vec<EntityId> = (0..4).map(|i| spawn(&mut g, "c_abrams", x + i * 4000, z)).collect();
    for _ in 0..30 {
        g.step();
    }
    let (gx, gz) = field(&g, x + 6000, z + 34_000);
    g.command(0, Command::Move { ids: tanks.clone(), x: gx, z: gz }).unwrap();
    let want = slots(&g, &tanks);
    for _ in 0..30 * 40 {
        g.step();
    }
    for (id, sx, sz) in want {
        let d = dist(&g, id, sx, sz);
        assert!(d < 4_500.0, "tank {id} held up {d} short by the crowd");
    }
}

#[test]
fn two_groups_crossing_head_on_both_arrive() {
    let mut g = game();
    let (x, z) = field(&g, 0, 40_000);
    let (x2, z2) = field(&g, x, z + 36_000);
    let a: Vec<EntityId> = (0..6).map(|i| spawn(&mut g, "c_bradley", x + (i % 3) * 3500, z + (i / 3) * 3500)).collect();
    let b: Vec<EntityId> = (0..6).map(|i| spawn(&mut g, "c_bradley", x2 + (i % 3) * 3500, z2 + (i / 3) * 3500)).collect();
    g.command(0, Command::Move { ids: a.clone(), x: x2 + 3500, z: z2 }).unwrap();
    g.command(0, Command::Move { ids: b.clone(), x: x + 3500, z }).unwrap();
    let mut want = slots(&g, &a);
    want.extend(slots(&g, &b));
    for _ in 0..30 * 45 {
        g.step();
    }
    for (id, sx, sz) in want {
        let d = dist(&g, id, sx, sz);
        assert!(d < 4_500.0, "unit {id} stopped {d} from its slot");
    }
}

#[test]
fn move_slots_never_fall_inside_buildings() {
    let mut g = game();
    let hq = g
        .entities
        .values()
        .find(|e| e.owner == 0 && e.kind == EntityKind::Building)
        .map(|e| (e.x, e.z))
        .unwrap();
    let (x, z) = field(&g, hq.0, hq.1 + 26_000);
    let ids: Vec<EntityId> = (0..6).map(|i| spawn(&mut g, "c_humvee", x + i * 3000, z)).collect();
    g.command(0, Command::Move { ids: ids.clone(), x: hq.0, z: hq.1 }).unwrap();
    let t = g.terrain.as_ref().unwrap();
    for (_, sx, sz) in slots(&g, &ids) {
        let half = 6_000;
        assert!(
            (sx - hq.0).abs() >= half || (sz - hq.1).abs() >= half,
            "slot ({sx}, {sz}) is inside the headquarters at {hq:?}"
        );
        let (cx, cz) = t.world_cell(sx, sz);
        assert!(t.walkable_cell(cx, cz, false));
    }
}

/// Total distance the units move over `secs`, metres, and their mean swirl
/// (angular speed round the group centre, radians a second).
fn churn(g: &mut Game, ids: &[EntityId], secs: u32) -> (f64, f64) {
    let pos = |g: &Game| -> Vec<(f64, f64)> {
        ids.iter()
            .filter_map(|id| g.entities.get(id))
            .map(|e| (e.x as f64 / 1000.0, e.z as f64 / 1000.0))
            .collect()
    };
    let (mut total, mut swirl) = (0.0, 0.0);
    let mut a = pos(g);
    for _ in 0..secs * 30 {
        g.step();
        let b = pos(g);
        let n = b.len() as f64;
        let (cx, cz) = (b.iter().map(|p| p.0).sum::<f64>() / n, b.iter().map(|p| p.1).sum::<f64>() / n);
        for (p, q) in a.iter().zip(&b) {
            let (vx, vz) = (q.0 - p.0, q.1 - p.1);
            total += (vx * vx + vz * vz).sqrt();
            let (rx, rz) = (q.0 - cx, q.1 - cz);
            let r2 = (rx * rx + rz * rz).max(1.0);
            swirl += (rx * vz - rz * vx) / r2;
        }
        a = b;
    }
    (total, swirl / ids.len() as f64 / secs as f64)
}

#[test]
fn a_clumped_group_settles_instead_of_spinning() {
    for (seed, unit, n) in [(4, "c_javelin", 18), (5, "c_bradley", 10), (6, "m_conscript", 24)] {
        let mut g = game();
        g.players[0].credits += seed;
        let (x, z) = field(&g, 0, 40_000);
        // Packed tight, then all sent to the same spot one at a time (no
        // group formation): the worst case for a pile-up.
        let ids: Vec<EntityId> =
            (0..n).map(|i| spawn(&mut g, unit, x + (i % 5) * 900, z + (i / 5) * 900)).collect();
        let (gx, gz) = field(&g, x + 2000, z + 20_000);
        for id in &ids {
            g.command(0, Command::Move { ids: vec![*id], x: gx, z: gz }).unwrap();
        }
        for _ in 0..30 * 25 {
            g.step();
        }
        let (moved, swirl) = churn(&mut g, &ids, 8);
        let per_unit = moved / n as f64;
        let pile = worst_overlap(&g, &ids);
        assert!(pile < 0.3, "{unit}: piled up, overlap {pile:.2}");
        assert!(per_unit < 3.0, "{unit}: still milling about, {per_unit:.1} m each over 8 s");
        assert!(swirl.abs() < 0.02, "{unit}: group spinning at {swirl:.3} rad/s");
    }
}
