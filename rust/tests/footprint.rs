//! Building footprints: units stay off them, buildings turn in 15 degree
//! steps (placement, LAN commands, bots), and naval yards fit the shore.
use faultline_core::sim::footprint::{self, Footprint};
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
    g.command(0, Command::SpawnCatalogUnit { unit_id: id.into(), x, z }).unwrap();
    g.players[0].credits -= 100_000;
    *g.entities.keys().max().unwrap()
}

fn hq(g: &Game) -> (i32, i32) {
    g.entities
        .values()
        .find(|e| e.owner == 0 && e.kind == EntityKind::Building)
        .map(|e| (e.x, e.z))
        .unwrap()
}

fn def(id: &str) -> &'static serde_json::Value {
    data::GameCatalog::embedded().building(id).unwrap()
}

/// A spot near the HQ where `id` fits turned to `rot`.
fn spot(g: &Game, id: &str, rot: u8) -> (i32, i32) {
    let (hx, hz) = hq(g);
    for r in (18..70).step_by(2) {
        for k in 0..32 {
            let a = k as f64 / 32.0 * std::f64::consts::TAU;
            let x = (hx as f64 + a.cos() * r as f64 * 1000.0) as i32 / 2000 * 2000;
            let z = (hz as f64 + a.sin() * r as f64 * 1000.0) as i32 / 2000 * 2000;
            if g.placement_facing(def(id), x, z, rot) == Some(rot) {
                return (x, z);
            }
        }
    }
    panic!("no spot for {id}");
}

fn run(g: &mut Game, ticks: u32) {
    for _ in 0..ticks {
        g.step();
        g.drain_events();
    }
}

#[test]
fn units_step_out_from_under_a_building_and_never_park_inside() {
    let mut g = game("dustdevil");
    let (x, z) = spot(&g, "coalition_barracks", 0);
    let b = spawn(&mut g, "coalition_barracks", x, z);
    let half = 4000;
    // A Humvee and a rifleman tucked in under the roof edge.
    let car = spawn(&mut g, "c_humvee", x + half - 500, z + 1000);
    let man = spawn(&mut g, "c_ranger", x - 1000, z - half + 300);
    // And a tank told to drive to the middle of it.
    let tank = spawn(&mut g, "c_abrams", x + 30_000, z);
    g.command(0, Command::Move { ids: vec![tank], x, z }).unwrap();
    run(&mut g, 30 * 25);
    let foot = Footprint::new(x, z, half, g.entities[&b].facing);
    for id in [car, man, tank] {
        let e = &g.entities[&id];
        assert!(!foot.contains(e.x, e.z, 400), "{:?} still under the roof at {} {}", e.catalog_id, e.x - x, e.z - z);
    }
    let t = &g.entities[&tank];
    let d = ((t.x - x) as f64).hypot((t.z - z) as f64);
    assert!(d < 12_000.0, "tank stops at the wall, not far off: {d}");
}

#[test]
fn buildings_turn_when_placed_and_footprints_turn_with_them() {
    let mut g = game("dustdevil");
    let (hx, hz) = hq(&g);
    let dozer = spawn(&mut g, "c_dozer", hx + 12_000, hz);
    let (x, z) = spot(&g, "coalition_power", 3);
    g.command(
        0,
        Command::Construct { builders: vec![dozer], building_id: "coalition_power".into(), x, z, rot: 3 },
    )
    .unwrap();
    let b = g.entities.values().find(|e| e.catalog_id.as_deref() == Some("coalition_power")).unwrap();
    assert_eq!(b.facing, 3);
    let (bx, bz) = (b.x, b.z);
    // Turned 45 degrees its corner reaches about 5.7 out along the axes:
    // an unturned barracks 9.2 away overlaps it, one 9.8 away does not.
    let bar = def("coalition_barracks");
    let near = g.placement_facing(bar, bx + 9_200, bz, 0);
    assert!(near.is_none() || !Footprint::new(bx + 9_200, bz, 4000, 0).overlaps(&Footprint::new(bx, bz, 4000, 3)));
    assert!(Footprint::new(bx + 9_200, bz, 4000, 0).overlaps(&Footprint::new(bx, bz, 4000, 3)));
    assert!(!Footprint::new(bx + 9_800, bz, 4000, 0).overlaps(&Footprint::new(bx, bz, 4000, 3)));
    if g.placement_facing(bar, bx + 9_200, bz, 0).is_some() {
        panic!("overlapping a turned building is refused");
    }
    // Out of range turns are refused.
    let (x2, z2) = spot(&g, "coalition_power", 0);
    assert!(g
        .command(0, Command::Construct { builders: vec![dozer], building_id: "coalition_power".into(), x: x2, z: z2, rot: 24 })
        .is_err());
    // Facings 0..24 all point somewhere different.
    let dirs: std::collections::BTreeSet<_> = (0..footprint::FACINGS).map(footprint::trig).collect();
    assert_eq!(dirs.len(), 24);
}

#[test]
fn bots_turn_their_buildings_toward_the_enemy() {
    let mut g = game("dustdevil");
    while g.tick < 30 * 60 * 5 && !g.over {
        g.ai_step(0, 2).unwrap();
        g.ai_step(1, 2).unwrap();
        g.step();
        g.drain_events();
    }
    let built: Vec<&Entity> = g
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Building && e.owner <= 1 && e.construction.is_none())
        .collect();
    assert!(built.len() > 6);
    assert!(built.iter().all(|e| e.facing < footprint::FACINGS));
    assert!(built.iter().any(|e| e.facing != 0), "some bot building faces the enemy");
}

#[test]
fn naval_yards_fit_most_of_the_shore_and_face_the_water() {
    for map in ["tidewater", "atoll", "breakwater"] {
        let g = game(map);
        let t = g.terrain.as_ref().unwrap();
        let yard = def("coalition_navalyard");
        let n = t.n as i32;
        let (mut coast, mut near) = (0, 0);
        for cz in 1..n - 1 {
            for cx in 1..n - 1 {
                // A bridge deck over the water is not shore.
                if !t.walkable_cell(cx, cz, false)
                    || t.bridge_cell(cx, cz)
                    || ![(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(a, b)| t.water_body(cx + a, cz + b) != 0)
                {
                    continue;
                }
                coast += 1;
                let ok = (-4..=4).any(|dz| {
                    (-4..=4).any(|dx| {
                        let (x, z) = t.cell_center(cx + dx, cz + dz);
                        g.placement_facing(yard, x, z, 0).is_some()
                    })
                });
                near += i32::from(ok);
            }
        }
        assert!(near * 10 >= coast * 8, "{map}: a yard fits within 8 m of {near} of {coast} shore cells");
    }
    // The pier side follows the requested turn when it can, and the dock
    // lies off that side.
    let mut g = game("tidewater");
    let yard = def("coalition_navalyard");
    let (hx, hz) = hq(&g);
    let mut found = None;
    'search: for r in (10..90).step_by(2) {
        for k in 0..64 {
            let a = k as f64 / 64.0 * std::f64::consts::TAU;
            let x = (hx as f64 + a.cos() * r as f64 * 1000.0) as i32 / 2000 * 2000 + 1000;
            let z = (hz as f64 + a.sin() * r as f64 * 1000.0) as i32 / 2000 * 2000 + 1000;
            if let Some(f) = g.placement_facing(yard, x, z, 0) {
                found = Some((x, z, f));
                break 'search;
            }
        }
    }
    let (x, z, f) = found.expect("a yard spot on Tidewater");
    assert_eq!(f % 6, 0, "yards turn in quarter turns");
    // Asking for the turn it already has keeps it.
    assert_eq!(g.placement_facing(yard, x, z, f), Some(f));
    let id = spawn(&mut g, "coalition_navalyard", x, z);
    g.entities.get_mut(&id).unwrap().facing = f;
    let (dx, dz) = g.dock_of(id).expect("dock");
    let (s, c) = footprint::trig(f);
    let along = (i64::from(dx - x) * s + i64::from(dz - z) * c) / 1000;
    assert!(along > 4000, "the dock lies off the pier side ({along})");
}
