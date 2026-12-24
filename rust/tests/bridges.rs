//! Bridges: heavy fire brings them down, builders put them back.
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
