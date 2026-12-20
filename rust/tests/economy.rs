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
        g.players[0].strain.band, 3,
        "24 Abrams is $30k of army against $7k free: {:?}",
        g.players[0].strain
    );
    assert!(warned);
    assert!(g.players[0].upkeep > 0);
    assert_eq!(g.players[1].strain.band, 0);
}

#[test]
fn strain_bites_a_first_wave_and_slows_factories_past_band_one() {
    let mut g = game();
    let (x, z) = g.starts[0];
    g.players[0].credits = 1_000_000;
    // About $12k of army: a typical first wave. One depot does not carry it.
    for k in 0..12 {
        g.command(
            0,
            Command::SpawnCatalogUnit {
                unit_id: "c_bradley".into(),
                x: x + (k % 6) * 4000 - 10_000,
                z: z + 20_000 + (k / 6) * 4000,
            },
        )
        .unwrap();
    }
    for _ in 0..40 {
        g.step();
    }
    assert!(
        g.players[0].strain.band >= 1,
        "a first wave already strains one depot: {:?}",
        g.players[0].strain
    );
    // Production: the same item takes longer under strain III than under none.
    let time_it = |band: u8| {
        let mut g = game();
        let hq = g
            .entities
            .values()
            .find(|e| e.owner == 0 && e.kind == EntityKind::Building && e.construction.is_none())
            .map(|e| e.id)
            .unwrap();
        g.players[0].credits = 100_000;
        g.command(
            0,
            Command::Train {
                building: hq,
                unit_id: "c_dozer".into(),
            },
        )
        .unwrap();
        let mut t = 0;
        while !g.entities[&hq].production.is_empty() && t < 2000 {
            g.players[0].strain.band = band;
            g.step();
            t += 1;
        }
        t
    };
    let (free, slow) = (time_it(0), time_it(3));
    assert!(
        slow > free * 18 / 10,
        "strain III {slow} ticks vs none {free}"
    );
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

fn spawn(g: &mut Game, owner: usize, id: &str, x: i32, z: i32) -> EntityId {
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
    *g.entities.keys().max().unwrap()
}

/// The reported bug: a side that had won the fight still lost, because the
/// other side's early derrick captures kept filling its meter. Troops
/// standing on a site now cut its holder's points off.
#[test]
fn an_army_on_their_oil_stops_their_points() {
    let mut g = game();
    g.set_strategic_points(true);
    for o in &mut g.objectives {
        o.owner = Some(1);
    }
    let sites: Vec<(i32, i32)> = g.objectives.iter().map(|o| (o.x, o.z)).collect();
    for &(x, z) in &sites {
        spawn(&mut g, 0, "c_abrams", x, z);
    }
    let mut warned = false;
    for _ in 0..30 * 60 * 16 {
        g.step();
        for e in g.drain_events() {
            warned |= matches!(e, GameEvent::StrategicPoints { team: 1, .. });
        }
        assert!(!g.over, "no points win for a side whose oil is occupied");
    }
    assert_eq!(g.vp.contested.len(), sites.len());
    assert_eq!(g.vp.held.get(&1).copied().unwrap_or(0), 0);
    assert_eq!(g.vp.score.get(&1).copied().unwrap_or(0), 0);
    assert!(!warned);
    assert_eq!(g.points_eta(1), None);
}

#[test]
fn defenders_on_the_site_keep_it_counting() {
    let mut g = game();
    g.set_strategic_points(true);
    for o in &mut g.objectives {
        o.owner = Some(1);
    }
    let (x, z) = (g.objectives[0].x, g.objectives[0].z);
    // An enemy builder alone does not cut anything off: it cannot fight.
    spawn(&mut g, 0, "c_dozer", x, z);
    for _ in 0..40 {
        g.step();
    }
    assert!(g.vp.contested.is_empty(), "{:?}", g.vp.contested);
    let total = g.vp.total;
    assert_eq!(g.vp.held.get(&1).copied(), Some(total));
    // A tank does, until the holder has troops there too.
    spawn(&mut g, 0, "c_abrams", x, z);
    for _ in 0..40 {
        g.step();
    }
    assert_eq!(g.vp.contested, vec![g.objectives[0].id]);
    assert!(g.vp.held.get(&1).copied().unwrap_or(0) < total);
    spawn(&mut g, 1, "m_conscript", x + 3000, z);
    for _ in 0..31 {
        g.step();
    }
    assert!(g.vp.contested.is_empty());
}

#[test]
fn the_points_clock_counts_down_for_the_leader() {
    let mut g = game();
    g.set_strategic_points(true);
    for o in &mut g.objectives {
        o.owner = Some(1);
    }
    while g.tick < 30 * 60 * 13 {
        for o in &mut g.objectives {
            o.owner = Some(1);
        }
        g.step();
    }
    let eta = g.points_eta(1).expect("team 1 is filling the meter");
    let (a, goal, score) = (g.vp.held[&1], g.vp.goal, g.vp.score[&1]);
    assert_eq!(eta, (goal - score + a - 1) / a);
    assert_eq!(g.points_eta(0), None);
    assert!(!g.won_on_points());
}
