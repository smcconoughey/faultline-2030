//! The campaign missions start, run live enemy computer players, script
//! their own forces and decide outcomes. `examples/campaignprobe` plays
//! every mission start to finish.
use faultline_core::campaign::{self, GoalState, MISSIONS};
use faultline_core::*;

fn play(index: usize, wrong: bool, secs: u64, seed: u32) -> (Game, campaign::Run) {
    let (mut g, mut run) = campaign::start(index, seed).expect("mission starts");
    while g.tick < secs * 30 && run.outcome.is_none() {
        run.autopilot(&mut g, wrong);
        for (p, lvl) in run.bots.clone() {
            g.ai_step(p, lvl).ok();
        }
        g.step();
        g.drain_events();
        run.tick(&mut g);
    }
    (g, run)
}

#[test]
fn every_mission_starts_with_goals_bonuses_and_forces() {
    for (i, info) in MISSIONS.iter().enumerate() {
        let (g, run) = campaign::start(i, 5).expect(info.id);
        assert!(run.goals.iter().any(|x| !x.bonus), "{} has objectives", info.id);
        assert_eq!(run.goals.iter().filter(|x| x.bonus).count(), info.bonus.len(), "{} lists its bonuses", info.id);
        assert_eq!(info.bonus.len(), 3, "{} has three bonus objectives", info.id);
        assert!(run.goals.iter().all(|x| x.state == GoalState::Open), "{} starts open", info.id);
        assert_eq!(g.players.len(), 1 + info.foes.len());
        assert_eq!(g.players[0].faction, info.you);
        // Everything spawned stands on the map.
        let t = g.terrain.as_ref().unwrap();
        for e in g.entities.values().filter(|e| e.kind == EntityKind::Unit) {
            let (cx, cz) = t.world_cell(e.x, e.z);
            let naval = faultline_core::sim::naval::is_naval(e);
            let air = e.catalog_id.as_deref().is_some_and(|id| id == "r_orlan" || id == "c_chinook");
            assert!(naval || air || t.walkable_cell(cx, cz, false) || t.walkable_cell(cx, cz, true), "{} unit {:?} off the ground", info.id, e.catalog_id);
        }
        assert!(g.entities.values().any(|e| e.owner == 1), "{} has an enemy", info.id);
    }
}

#[test]
fn missions_run_a_minute_without_input() {
    for i in 0..MISSIONS.len() {
        let (mut g, mut run) = campaign::start(i, 9).unwrap();
        for _ in 0..60 * 30 {
            for (p, lvl) in run.bots.clone() {
                g.ai_step(p, lvl).ok();
            }
            g.step();
            g.drain_events();
            run.tick(&mut g);
        }
        assert!(!g.players[0].defeated, "{} knocked out in a minute", MISSIONS[i].id);
        let _ = run.take_notes();
    }
}

#[test]
fn enemy_bases_are_played_by_a_computer() {
    // Base-building missions have a live opponent: it builds on its own.
    for id in ["first_light", "tidewater", "two_fronts"] {
        let i = MISSIONS.iter().position(|m| m.id == id).unwrap();
        let (g0, run) = campaign::start(i, 3).unwrap();
        assert!(!run.bots.is_empty(), "{id} has a computer opponent");
        let last = g0.entities.keys().next_back().copied().unwrap_or_default();
        let (mut g, run) = campaign::start(i, 3).unwrap();
        let mut made = std::collections::BTreeSet::new();
        while g.tick < 150 * 30 {
            for (p, lvl) in run.bots.clone() {
                g.ai_step(p, lvl).ok();
            }
            g.step();
            g.drain_events();
            made.extend(g.entities.values().filter(|e| e.owner == 1 && e.id > last).map(|e| e.id));
        }
        assert!(made.len() > 3, "{id}: the enemy made only {} things on its own", made.len());
    }
}

#[test]
fn the_computer_leaves_scripted_squads_alone() {
    // First Light: the forward post holds the centre derrick while the
    // enemy base plays on.
    let (g0, _) = campaign::start(0, 4).unwrap();
    let post: Vec<EntityId> = g0.entities.values().filter(|e| e.owner == 1 && matches!(e.order, sim::Order::Guard { .. })).map(|e| e.id).collect();
    assert!(!post.is_empty());
    let (g, _) = play(0, true, 60, 4);
    for id in post {
        if let Some(e) = g.entities.get(&id) {
            assert!(matches!(e.order, sim::Order::Guard { .. } | sim::Order::Attack { .. }), "post unit {id} was given {:?}", e.order);
        }
    }
}

#[test]
fn leaving_the_crest_to_the_enemy_loses_the_pass() {
    let (_, run) = play(1, true, 240, 77);
    let o = run.outcome.expect("decided");
    assert!(!o.win, "{}", o.why);
    assert!(o.why.contains("crest"));
}

#[test]
fn a_company_on_the_crest_holds_until_relieved() {
    let (_, run) = play(1, false, 420, 1234);
    let o = run.outcome.expect("decided");
    assert!(o.win, "{}", o.why);
}

#[test]
fn infantry_that_never_dig_in_are_overrun() {
    let (_, run) = play(2, true, 240, 77);
    let o = run.outcome.expect("decided");
    assert!(!o.win, "{}", o.why);
}

#[test]
fn a_dug_line_holds_and_the_enemy_line_breaks() {
    let (g, run) = play(2, false, 600, 1234);
    assert!(g.trenches.iter().any(|t| t.owner == 0), "we dug a line");
    let o = run.outcome.expect("decided");
    assert!(o.win, "{}", o.why);
    assert!(g.tick >= 6 * 60 * 30, "won too fast: {} s", g.tick / 30);
}

#[test]
fn guns_that_never_get_a_scout_miss_the_assault() {
    let (_, run) = play(3, true, 12 * 60 + 5, 1234);
    let o = run.outcome.expect("decided");
    assert!(!o.win, "{}", o.why);
}

#[test]
fn marked_guns_with_a_screen_take_both_sites_and_the_column() {
    let (g, run) = play(3, false, 12 * 60, 1234);
    let o = run.outcome.expect("decided");
    assert!(o.win, "{}", o.why);
    assert!(g.tick >= 4 * 60 * 30, "won too fast: {} s", g.tick / 30);
}

#[test]
fn bonus_objectives_settle_with_the_outcome() {
    let (_, run) = play(2, false, 600, 1234);
    let o = run.outcome.clone().expect("decided");
    assert!(run.goals.iter().all(|x| x.state != GoalState::Open), "nothing left open after the end");
    let (done, of) = run.bonus_count();
    assert_eq!(o.bonus, (done, of));
    assert_eq!(of, 3);
}
