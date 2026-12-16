//! Logistics strain and strategic points.
use faultline_core::*;

fn game() -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 13,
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

#[test]
fn a_big_army_pays_upkeep() {
    let mut g = game();
    let (x, z) = g.starts[0];
    g.players[0].credits = 1_000_000;
    for k in 0..24 {
        g.command(
            0,
            Command::SpawnCatalogUnit {
                unit_id: "c_abrams".into(),
                x: x + (k % 6) * 4000 - 10_000,
                z: z + 20_000 + (k / 6) * 4000,
            },
        )
        .unwrap();
    }
    g.players[0].credits = 6000;
    let mut warned = false;
    for _ in 0..30 * 3 {
        g.step();
        warned |= g
            .events
            .iter()
            .any(|e| matches!(e, GameEvent::Strain { owner: 0, .. }));
        g.drain_events();
    }
    assert_eq!(
        g.players[0].strain.band, 2,
        "24 Abrams is $30k of army against $16k free: {:?}",
        g.players[0].strain
    );
    assert!(warned);
    assert!(g.players[0].upkeep > 0);
    assert_eq!(g.players[1].strain.band, 0);
}

#[test]
fn holding_more_oil_wins_on_points() {
    let mut g = game();
    g.set_strategic_points(true);
    for o in &mut g.objectives {
        o.owner = Some(0);
    }
    let mut over_at = None;
    for _ in 0..30 * 60 * 40 {
        // Keep the objectives ours while the match runs.
        for o in &mut g.objectives {
            o.owner = Some(0);
            o.capture_ticks = 0;
        }
        g.step();
        g.drain_events();
        if g.over {
            over_at = Some(g.tick);
            break;
        }
    }
    let t = over_at.expect("points victory");
    assert_eq!(g.win_team, Some(0));
    assert!(t >= 720 * 30, "not before minute twelve");
}
