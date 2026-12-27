use faultline_core::*;

fn config() -> Config {
    Config {
        seed: 7,
        half_extent_milli: 200_000,
        players: vec![
            PlayerConfig {
                faction: Faction::Coalition,
                team: 0,
                starting_credits: 10_000,
            },
            PlayerConfig {
                faction: Faction::Ashfall,
                team: 1,
                starting_credits: 10_000,
            },
        ],
    }
}

#[test]
fn deterministic_same_commands_same_state() {
    fn run() -> u64 {
        let mut g = Game::new(config()).unwrap();
        g.command(
            0,
            Command::Spawn {
                x: 0,
                z: 0,
                spec: UnitSpec::infantry(),
            },
        )
        .unwrap();
        g.command(
            1,
            Command::Spawn {
                x: 15_000,
                z: 0,
                spec: UnitSpec::infantry(),
            },
        )
        .unwrap();
        g.command(
            0,
            Command::Attack {
                ids: vec![1],
                target: 2,
            },
        )
        .unwrap();
        g.command(
            1,
            Command::Attack {
                ids: vec![2],
                target: 1,
            },
        )
        .unwrap();
        for _ in 0..1000 {
            g.step();
        }
        g.fingerprint()
    }
    assert_eq!(run(), run());
}

#[test]
fn unauthorized_commands_are_atomic() {
    let mut g = Game::new(config()).unwrap();
    g.command(
        0,
        Command::Spawn {
            x: 0,
            z: 0,
            spec: UnitSpec::tank(),
        },
    )
    .unwrap();
    g.command(
        1,
        Command::Spawn {
            x: 20_000,
            z: 0,
            spec: UnitSpec::tank(),
        },
    )
    .unwrap();
    let before = g.fingerprint();
    assert_eq!(
        g.command(
            0,
            Command::Move {
                ids: vec![1, 2],
                x: 10_000,
                z: 0
            }
        ),
        Err(GameError::Unauthorized)
    );
    assert_eq!(g.fingerprint(), before);
}

#[test]
fn combat_removes_destroyed_units() {
    let mut g = Game::new(config()).unwrap();
    let mut weapon = UnitSpec::tank();
    weapon.damage = 1000;
    g.command(
        0,
        Command::Spawn {
            x: 0,
            z: 0,
            spec: weapon,
        },
    )
    .unwrap();
    g.command(
        1,
        Command::Spawn {
            x: 1000,
            z: 0,
            spec: UnitSpec::infantry(),
        },
    )
    .unwrap();
    g.command(
        0,
        Command::Attack {
            ids: vec![1],
            target: 2,
        },
    )
    .unwrap();
    g.step();
    assert!(!g.entities.contains_key(&2));
}

#[test]
fn bad_commands_cannot_spend_or_spawn() {
    let mut g = Game::new(config()).unwrap();
    let before = g.fingerprint();
    assert_eq!(
        g.command(
            0,
            Command::Spawn {
                x: i32::MAX,
                z: 0,
                spec: UnitSpec::tank()
            }
        ),
        Err(GameError::InvalidCommand)
    );
    assert_eq!(g.fingerprint(), before);
}

#[test]
fn rng_matches_javascript_mulberry32_vectors() {
    let mut r = sim::Rng::new(1);
    let values: Vec<u32> = (0..3).map(|_| r.next_u32()).collect();
    assert_eq!(values, vec![2693262067, 11749833, 2265367787]);
}

/// Flat ground at 2 m with a 12 m high mountain over the middle strip.
fn mountain_game() -> Game {
    let cfg = Config {
        seed: 5,
        half_extent_milli: 1,
        players: [(Faction::Coalition, 0), (Faction::Meridian, 1)]
            .map(|(faction, team)| PlayerConfig { faction, team, starting_credits: 6000 })
            .to_vec(),
    };
    let mut g = Game::new_on_map(cfg, "dustdevil").expect("map loads");
    g.entities.retain(|_, e| e.kind == EntityKind::Building);
    let t = g.terrain.as_mut().unwrap();
    let n = t.n;
    for iz in 0..=n {
        for ix in 0..=n {
            let top = ix.abs_diff(n / 2) <= 12;
            t.set_vertex(ix, iz, if top { 14.0 } else { 2.0 });
        }
    }
    for cz in 3..n as i32 - 3 {
        for cx in 3..n as i32 - 3 {
            t.set_blocker(cx, cz, 0);
        }
    }
    g
}

fn put(g: &mut Game, owner: usize, id: &str, x: i32, z: i32) -> EntityId {
    g.players[owner].credits += 100_000;
    g.command(owner, Command::SpawnCatalogUnit { unit_id: id.into(), x, z }).unwrap();
    *g.entities.keys().max().unwrap()
}

#[test]
fn a_mountain_favours_long_weapons() {
    let mut g = mountain_game();
    let rifle = put(&mut g, 0, "c_ranger", 20_000, 0);
    let sniper = put(&mut g, 0, "c_sniper", 20_000, 4_000);
    let foe = put(&mut g, 1, "m_conscript", 50_000, 0);
    let gain = |id: EntityId| {
        let e = &g.entities[&id];
        let base = f64::from(e.spec.range_milli);
        sim::elevation::range_vs(g.terrain.as_ref(), e, &g.entities[&foe], base) / base
    };
    assert!(gain(sniper) > gain(rifle) && gain(rifle) >= 1.0);
}

#[test]
fn nobody_sees_up_a_cliff_until_shot_at() {
    let mut g = mountain_game();
    let top = put(&mut g, 0, "c_abrams", 21_000, 0);
    let below = put(&mut g, 1, "m_t90", 41_000, 0);
    g.entities.get_mut(&top).unwrap().spec.damage = 0;
    for _ in 0..VISION_TICKS + 1 {
        g.step();
    }
    assert!(g.sees(0, &g.entities[&below]) && !g.sees(1, &g.entities[&top]));
    g.entities.get_mut(&top).unwrap().fired_at = Some(g.tick);
    for _ in 0..VISION_TICKS + 1 {
        g.step();
    }
    assert!(g.sees(1, &g.entities[&top]));
}
