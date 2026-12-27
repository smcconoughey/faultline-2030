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
    assert!(g.won_on_points(), "the end screen says it was on points");
    assert!(t >= 720 * 30, "not before minute twelve");
}
