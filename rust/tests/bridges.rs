//! Bridges: heavy fire brings them down, builders put them back.
use faultline_core::sim::bridges::{REBUILD_COST, REBUILD_SECS};
use faultline_core::terrain::{BRIDGE, BROKEN};
use faultline_core::*;

fn game(map: &str) -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 5,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig {
                    faction: Faction::Coalition,
                    team: 0,
                    starting_credits: 6000,
                },
                PlayerConfig {
                    faction: Faction::Ashfall,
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

fn spawn(g: &mut Game, owner: usize, id: &str, x: i32, z: i32) -> EntityId {
    let credits = g.players[owner].credits;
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
    g.players[owner].credits = credits;
    *g.entities.keys().max().unwrap()
}

/// The bridge nearest the middle of the map.
fn middle(g: &Game) -> usize {
    (0..g.bridges.len())
        .min_by_key(|&i| {
            let (x, z) = g.bridges[i].at;
            i64::from(x).pow(2) + i64::from(z).pow(2)
        })
        .unwrap()
}

/// Open ground `back` metres off bridge `i`'s end on the side of `toward`.
fn bank(g: &Game, i: usize, toward: (i32, i32), back: i32) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let (bx, bz) = g.bridges[i].at;
    let (dx, dz) = (toward.0 - bx, toward.1 - bz);
    let len = ((i64::from(dx).pow(2) + i64::from(dz).pow(2)) as f64)
        .sqrt()
        .max(1.0);
    for k in 0.. {
        let s = f64::from(k * 1000);
        let (x, z) = (
            bx + (f64::from(dx) / len * s) as i32,
            bz + (f64::from(dz) / len * s) as i32,
        );
        let (cx, cz) = t.world_cell(x, z);
        if t.walkable_cell(cx, cz, false) && !t.bridge_cell(cx, cz) {
            let s = s + f64::from(back * 1000);
            return (
                bx + (f64::from(dx) / len * s) as i32,
                bz + (f64::from(dz) / len * s) as i32,
            );
        }
    }
    unreachable!()
}

fn deck_codes(g: &Game, i: usize) -> Vec<u8> {
    let t = g.terrain.as_ref().unwrap();
    g.bridges[i]
        .cells
        .iter()
        .map(|&c| t.blockers()[c as usize])
        .collect()
}

#[test]
fn maps_with_rivers_have_bridges() {
    for (map, n) in [
        ("frostline", 3),
        ("twinfronts", 4),
        ("atoll", 4),
        ("tidewater", 1),
        ("wake", 2),
    ] {
        let g = game(map);
        // Tidewater's crossing runs through the platform: one span each side.
        assert!(g.bridges.len() >= n, "{map}: {} bridges", g.bridges.len());
        for b in &g.bridges {
            assert!(!b.down && b.hp == b.max_hp && b.max_hp >= 3000);
        }
    }
    for map in ["crossroads", "dustdevil", "sixwinds"] {
        assert!(game(map).bridges.is_empty(), "{map}");
    }
}

#[test]
fn tanks_bring_a_bridge_down_and_whoever_is_on_it_goes_in() {
    let mut g = game("frostline");
    let i = middle(&g);
    let (bx, bz) = g.bridges[i].at;
    let side = bank(&g, i, (0, -100_000), 6);
    let tanks: Vec<EntityId> = (0..4)
        .map(|k| spawn(&mut g, 0, "c_abrams", side.0 + k * 3000 - 4500, side.1))
        .collect();
    // Rifles do nothing to a bridge: the order is refused for them.
    let rifle = spawn(&mut g, 0, "c_ranger", side.0, side.1 - 4000);
    assert!(g
        .command(
            0,
            Command::Bridge {
                ids: vec![rifle],
                bridge: i as u32,
                repair: false
            }
        )
        .is_err());
    // An enemy truck parked on the deck.
    let truck = spawn(&mut g, 1, "a_technical", bx, bz);
    g.command(
        0,
        Command::Bridge {
            ids: tanks.clone(),
            bridge: i as u32,
            repair: false,
        },
    )
    .unwrap();
    let mut fell = false;
    for _ in 0..(TICKS_PER_SECOND * 90) {
        g.step();
        if g.events
            .iter()
            .any(|e| matches!(e, GameEvent::BridgeDown { bridge, .. } if *bridge as usize == i))
        {
            fell = true;
        }
        g.events.clear();
        if fell && !g.entities.contains_key(&truck) {
            break;
        }
    }
    assert!(fell, "bridge at {}", g.bridges[i].hp);
    assert!(g.bridges[i].down);
    assert!(deck_codes(&g, i).iter().all(|&c| c == BROKEN));
    assert!(
        !g.entities.contains_key(&truck),
        "the truck on the deck went in"
    );
    // The tanks stop once it's down.
    g.step();
    for t in &tanks {
        assert!(
            !matches!(g.entities[t].order, Order::Bridge { .. }),
            "{:?}",
            g.entities[t].order
        );
    }
    // Nothing on the ground crosses broken cells.
    let t = g.terrain.as_ref().unwrap();
    let c = g.bridges[i].cells[g.bridges[i].cells.len() / 2] as usize;
    assert!(!t.walkable_cell((c % t.n) as i32, (c / t.n) as i32, true));
    assert!(
        t.navigable_cell((c % t.n) as i32, (c / t.n) as i32),
        "boats still pass"
    );
}

#[test]
fn a_dozer_rebuilds_a_fallen_bridge_and_pays_for_it() {
    let mut g = game("frostline");
    let i = middle(&g);
    let side = bank(&g, i, (0, -100_000), 3);
    let tanks: Vec<EntityId> = (0..6)
        .map(|k| spawn(&mut g, 1, "a_t55", side.0 + k * 3000 - 7500, side.1 - 3000))
        .collect();
    g.command(
        1,
        Command::Bridge {
            ids: tanks.clone(),
            bridge: i as u32,
            repair: false,
        },
    )
    .unwrap();
    for _ in 0..(TICKS_PER_SECOND * 150) {
        g.step();
        g.events.clear();
        if g.bridges[i].down {
            break;
        }
    }
    assert!(g.bridges[i].down);
    for t in &tanks {
        g.entities.remove(t);
    }
    let dozer = spawn(&mut g, 0, "c_dozer", side.0, side.1 - 6000);
    let before = g.players[0].credits;
    g.command(
        0,
        Command::Bridge {
            ids: vec![dozer],
            bridge: i as u32,
            repair: true,
        },
    )
    .unwrap();
    let mut rebuilt = None;
    for s in 0..(TICKS_PER_SECOND * (REBUILD_SECS as u32 + 40)) {
        g.step();
        if g.events.iter().any(|e| matches!(e, GameEvent::BridgeRebuilt { bridge, owner: Some(0), .. } if *bridge as usize == i)) {
            rebuilt = Some(s);
            break;
        }
        g.events.clear();
    }
    assert!(
        rebuilt.is_some(),
        "rebuild at {}/{}",
        g.bridges[i].hp,
        g.bridges[i].max_hp
    );
    assert!(!g.bridges[i].down && g.bridges[i].hp == g.bridges[i].max_hp);
    assert!(deck_codes(&g, i).iter().all(|&c| c == BRIDGE));
    let paid = before - g.players[0].credits;
    assert!(
        (REBUILD_COST - 40..=REBUILD_COST + 40).contains(&paid),
        "paid {paid}"
    );
    g.step();
    assert_eq!(g.entities[&dozer].order, Order::Idle);
}

#[test]
fn no_money_no_rebuild() {
    let mut g = game("frostline");
    let i = middle(&g);
    let side = bank(&g, i, (0, -100_000), 3);
    let max = g.bridges[i].max_hp;
    // Knock it about without dropping it.
    let tank = spawn(&mut g, 1, "a_t55", side.0, side.1 - 3000);
    g.command(
        1,
        Command::Bridge {
            ids: vec![tank],
            bridge: i as u32,
            repair: false,
        },
    )
    .unwrap();
    for _ in 0..(TICKS_PER_SECOND * 30) {
        g.step();
    }
    g.entities.remove(&tank);
    let hurt = g.bridges[i].hp;
    assert!(hurt < max && !g.bridges[i].down);
    let dozer = spawn(&mut g, 0, "c_dozer", side.0 + 3000, side.1);
    g.players[0].credits = 0;
    g.command(
        0,
        Command::Bridge {
            ids: vec![dozer],
            bridge: i as u32,
            repair: true,
        },
    )
    .unwrap();
    for _ in 0..(TICKS_PER_SECOND * 20) {
        g.step();
    }
    assert_eq!(g.bridges[i].hp, hurt, "broke: no work");
    g.players[0].credits = 1000;
    for _ in 0..(TICKS_PER_SECOND * 30) {
        g.step();
    }
    assert_eq!(g.bridges[i].hp, max, "patched up");
    assert!(g.players[0].credits < 1000);
}

#[test]
fn artillery_on_a_deck_wears_it_down() {
    let mut g = game("frostline");
    let i = middle(&g);
    let (bx, bz) = g.bridges[i].at;
    let side = bank(&g, i, (0, -100_000), 25);
    let gun = spawn(&mut g, 0, "c_paladin", side.0, side.1 - 15_000);
    let truck = spawn(&mut g, 1, "a_technical", bx, bz);
    g.command(
        0,
        Command::Attack {
            ids: vec![gun],
            target: truck,
        },
    )
    .unwrap();
    for _ in 0..(TICKS_PER_SECOND * 40) {
        g.step();
        if g.bridges[i].hp < g.bridges[i].max_hp {
            break;
        }
    }
    assert!(
        g.bridges[i].hp < g.bridges[i].max_hp,
        "shells bursting on the deck hurt it"
    );
}

#[test]
fn bridges_survive_a_snapshot() {
    let mut g = game("atoll");
    let n = g.bridges.len();
    g.bridges[0].hp -= 500;
    let s = serde_json::to_string(&g).unwrap();
    let back: Game = serde_json::from_str(&s).unwrap();
    assert_eq!(back.bridges.len(), n);
    assert_eq!(back.bridges[0].hp, g.bridges[0].hp);
    assert_eq!(back.fingerprint(), g.fingerprint());
}

#[test]
fn with_the_middle_bridge_down_traffic_goes_round_by_another() {
    let mut g = game("frostline");
    let i = middle(&g);
    let south = bank(&g, i, (0, -100_000), 8);
    let north = bank(&g, i, (0, 100_000), 8);
    let tanks: Vec<EntityId> = (0..6)
        .map(|k| {
            spawn(
                &mut g,
                1,
                "a_t55",
                south.0 + k * 3000 - 7500,
                south.1 - 3000,
            )
        })
        .collect();
    g.command(
        1,
        Command::Bridge {
            ids: tanks.clone(),
            bridge: i as u32,
            repair: false,
        },
    )
    .unwrap();
    for _ in 0..(TICKS_PER_SECOND * 150) {
        g.step();
        if g.bridges[i].down {
            break;
        }
    }
    for t in &tanks {
        g.entities.remove(t);
    }
    let jeep = spawn(&mut g, 0, "c_humvee", south.0, south.1);
    g.command(
        0,
        Command::Move {
            ids: vec![jeep],
            x: north.0,
            z: north.1,
        },
    )
    .unwrap();
    let t = g.terrain.as_ref().unwrap().clone();
    let mut arrived = false;
    for _ in 0..(TICKS_PER_SECOND * 240) {
        g.step();
        g.events.clear();
        let e = &g.entities[&jeep];
        let (cx, cz) = t.world_cell(e.x, e.z);
        assert!(
            !g.bridges[i].has((cz as usize * t.n + cx as usize) as u32),
            "drove over the gap"
        );
        if i64::from(e.x - north.0).pow(2) + i64::from(e.z - north.1).pow(2) < 8_000i64.pow(2) {
            arrived = true;
            break;
        }
    }
    assert!(arrived, "found the way round");
}

/// Every bridge joins two banks that are apart without it: vehicles can
/// drive on at both ends, and the land either side isn't joined nearby.
#[test]
fn every_bridge_joins_two_banks() {
    for map in ["frostline", "tidewater", "atoll", "twinfronts", "wake"] {
        let g = game(map);
        let t = g.terrain.as_ref().unwrap();
        let n = t.n as i32;
        for (bi, b) in g.bridges.iter().enumerate() {
            let (ccx, ccz) = t.world_cell(b.at.0, b.at.1);
            let inside = |x: i32, z: i32| {
                (x - ccx).abs() <= 40 && (z - ccz).abs() <= 40 && x >= 0 && z >= 0 && x < n && z < n
            };
            let land = |x: i32, z: i32| {
                inside(x, z) && t.walkable_cell(x, z, false) && !t.bridge_cell(x, z)
            };
            // Land cells touching the deck.
            let mut feet = Vec::new();
            for &c in &b.cells {
                let (x, z) = ((c as usize % t.n) as i32, (c as usize / t.n) as i32);
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    if land(x + dx, z + dz) {
                        feet.push((x + dx, z + dz));
                    }
                }
            }
            assert!(!feet.is_empty(), "{map} bridge {bi}: no way on");
            // Group them by the land alone.
            let mut comp = std::collections::HashMap::new();
            let mut groups = 0;
            for &f in &feet {
                if comp.contains_key(&f) {
                    continue;
                }
                groups += 1;
                let mut stack = vec![f];
                comp.insert(f, groups);
                while let Some((x, z)) = stack.pop() {
                    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let q = (x + dx, z + dz);
                        if land(q.0, q.1) && !comp.contains_key(&q) {
                            comp.insert(q, groups);
                            stack.push(q);
                        }
                    }
                }
            }
            assert!(
                groups >= 2,
                "{map} bridge {bi} at {:?}: both ends on the same bank",
                b.at
            );
        }
    }
}
