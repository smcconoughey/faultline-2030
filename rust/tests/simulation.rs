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
