//! Replays rebuild a match exactly, and seeking works both ways.
use faultline_core::*;

fn game() -> Game {
    let mut g = Game::new_on_map_at(
        Config {
            seed: 5,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig { faction: Faction::Russia, team: 0, starting_credits: 5000 },
                PlayerConfig { faction: Faction::Uk, team: 1, starting_credits: 5000 },
            ],
        },
        "frostline",
        &[],
    )
    .unwrap();
    g.set_drops(true, 5);
    g.set_strategic_points(true);
    g
}

/// A skirmish: player 0 gives orders, player 1 is a bot; recorded the way
/// the desktop records (orders before the bots each tick).
fn record(minutes: u64) -> (Replay, Game, Vec<(u64, u64)>) {
    let mut g = game();
    let mut rec = Recorder::start(&g, false);
    let mut prints = Vec::new();
    let end = minutes * 60 * TICKS_PER_SECOND as u64;
    while g.tick < end && !g.over {
        if g.tick % 90 == 0 {
            let ids: Vec<EntityId> = g.entities.values().filter(|e| e.owner == 0 && e.kind == EntityKind::Unit).map(|e| e.id).collect();
            let x = ((g.tick / 90) % 7) as i32 * 9000 - 30000;
            let c = Command::Move { ids, x, z: 4000 };
            rec.order(g.tick, 0, &c);
            let _ = g.command(0, c);
        }
        rec.ai(g.tick, &[(1, 0, 2)]);
        g.ai_step(1, 2).unwrap();
        g.step();
        rec.stepped(&g);
        g.events.clear();
        prints.push((g.tick, g.fingerprint()));
    }
    let r = rec.snapshot(ReplayInfo { map: "frostline".into(), ..Default::default() }, &g);
    (Replay::from_json(&r.to_json().unwrap()).unwrap(), g, prints)
}

#[test]
fn a_replay_plays_the_match_back_exactly() {
    let (r, g, prints) = record(3);
    assert!(r.orders.len() > 10);
    let mut pb = Playback::new(r);
    let mut i = 0;
    while pb.step() {
        assert_eq!((pb.game.tick, pb.game.fingerprint()), prints[i], "differs at tick {}", pb.game.tick);
        i += 1;
    }
    assert_eq!(pb.desync, None);
    assert_eq!(pb.game.fingerprint(), g.fingerprint());
}

#[test]
fn seeking_back_and_forth_lands_on_the_recorded_state() {
    let (r, _, prints) = record(3);
    let at = |t: u64| prints.iter().find(|p| p.0 == t).unwrap().1;
    let mut pb = Playback::new(r);
    while !pb.seek(4000, 500) {}
    assert_eq!(pb.game.fingerprint(), at(4000));
    // Back past a kept state, then forward again.
    while !pb.seek(1000, 500) {}
    assert_eq!(pb.game.tick, 1000);
    assert_eq!(pb.game.fingerprint(), at(1000));
    while !pb.seek(5000, 10_000) {}
    assert_eq!(pb.game.fingerprint(), at(5000));
    assert_eq!(pb.desync, None);
}

#[test]
fn a_replay_from_another_build_is_flagged() {
    let (mut r, _, _) = record(1);
    // Pretend the recording build behaved differently from the second check on.
    r.checks[1].1 ^= 1;
    let bad = r.checks[1].0;
    let mut pb = Playback::new(r);
    while pb.step() {}
    assert_eq!(pb.desync, Some(bad));
}

#[test]
fn a_resync_jump_is_followed() {
    let mut g = game();
    let mut rec = Recorder::start(&g, true);
    for _ in 0..300 {
        rec.ai(g.tick, &[(0, 0, 2), (1, 0, 2)]);
        g.ai_step(0, 2).unwrap();
        g.ai_step(1, 2).unwrap();
        g.step();
        rec.stepped(&g);
    }
    // The guest's state is replaced by the host's (a different seed here).
    let mut host = Game::new_on_map_at(
        Config { seed: 9, half_extent_milli: 1, players: game().players.iter().map(|p| PlayerConfig { faction: p.faction, team: p.team, starting_credits: 5000 }).collect() },
        "frostline",
        &[],
    )
    .unwrap();
    while host.tick < 320 {
        host.ai_step(0, 2).unwrap();
        host.ai_step(1, 2).unwrap();
        host.step();
    }
    g = host;
    rec.jumped(&g);
    for _ in 0..200 {
        rec.ai(g.tick, &[(0, 0, 2), (1, 0, 2)]);
        g.ai_step(0, 2).unwrap();
        g.ai_step(1, 2).unwrap();
        g.step();
        rec.stepped(&g);
    }
    let mut pb = Playback::new(rec.snapshot(ReplayInfo::default(), &g));
    while pb.step() {}
    assert_eq!(pb.desync, None);
    assert_eq!(pb.game.fingerprint(), g.fingerprint());
}
