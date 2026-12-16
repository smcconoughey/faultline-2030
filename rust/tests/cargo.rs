//! Supply Drop Zone flights.
use faultline_core::*;

#[test]
fn drop_zone_brings_cash_by_air() {
    let mut g = Game::new_on_map(
        Config {
            seed: 21,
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
    .unwrap();
    let (sx, sz) = g.starts[0];
    g.players[0].credits = 1_000_000;
    // Power for the zone.
    for k in 0..3 {
        g.command(
            0,
            Command::SpawnCatalogUnit {
                unit_id: "coalition_power".into(),
                x: sx - 24_000 + k * 8000,
                z: sz - 24_000,
            },
        )
        .unwrap();
    }
    g.command(
        0,
        Command::SpawnCatalogUnit {
            unit_id: "coalition_dropzone".into(),
            x: sx + 24_000,
            z: sz,
        },
    )
    .unwrap();
    g.players[0].credits = 0;
    let (mut inbound, mut dropped, mut left) = (false, 0, false);
    for _ in 0..30 * 120 {
        g.step();
        for e in g.drain_events() {
            match e {
                GameEvent::CargoInbound { owner: 0, .. } => inbound = true,
                GameEvent::CargoDropped {
                    owner: 0, amount, ..
                } => dropped += amount,
                GameEvent::Departed { .. } => left = true,
                _ => {}
            }
        }
    }
    assert!(
        inbound && dropped > 0 && left,
        "inbound {inbound} dropped {dropped} left {left}"
    );
    assert!(g.players[0].credits >= dropped);
}
