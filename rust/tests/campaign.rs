//! The campaign missions start, script their enemies and decide outcomes.
//! `examples/campaignprobe` plays every mission start to finish.
use faultline_core::campaign::{self, GoalState, MISSIONS};
use faultline_core::*;

fn play(index: usize, wrong: bool, secs: u64) -> (Game, campaign::Run) {
    let (mut g, mut run) = campaign::start(index, 77).expect("mission starts");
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
fn every_mission_starts_with_goals_and_forces() {
    for (i, info) in MISSIONS.iter().enumerate() {
        let (g, run) = campaign::start(i, 5).expect(info.id);
        assert!(!run.goals.is_empty(), "{} has objectives", info.id);
        assert!(run.goals.iter().all(|x| x.state == GoalState::Open), "{} starts open", info.id);
        assert_eq!(g.players.len(), 1 + info.foes.len());
        assert_eq!(g.players[0].faction, info.you);
        // Everything spawned stands on the map.
        let t = g.terrain.as_ref().unwrap();
        for e in g.entities.values().filter(|e| e.kind == EntityKind::Unit) {
            let (cx, cz) = t.world_cell(e.x, e.z);
            let naval = faultline_core::sim::naval::is_naval(e);
            assert!(naval || t.walkable_cell(cx, cz, false) || t.walkable_cell(cx, cz, true), "{} unit {:?} off the ground", info.id, e.catalog_id);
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
fn leaving_the_crest_to_the_enemy_loses_the_pass() {
    let (_, run) = play(1, true, 240);
    let o = run.outcome.expect("decided");
    assert!(!o.win, "{}", o.why);
    assert!(o.why.contains("crest"));
}

#[test]
fn infantry_that_never_dig_in_are_overrun() {
    let (_, run) = play(2, true, 240);
    let o = run.outcome.expect("decided");
    assert!(!o.win, "{}", o.why);
}

#[test]
fn a_dug_line_holds_and_the_enemy_line_breaks() {
    let (g, run) = play(2, false, 300);
    assert!(g.trenches.iter().any(|t| t.owner == 0), "we dug a line");
    let o = run.outcome.expect("decided");
    assert!(o.win, "{}", o.why);
}

#[test]
fn losing_the_scouts_is_scripted_after_the_battery() {
    let (g, run) = play(3, false, 240);
    let o = run.outcome.expect("decided");
    assert!(o.win, "{}", o.why);
    // Both original Humvees went down when the battery fell.
    let humvees = g.entities.values().filter(|e| e.owner == 0 && e.catalog_id.as_deref() == Some("c_humvee")).count();
    assert!(humvees <= 1, "only the replacement scout is left");
}

#[test]
fn a_company_on_the_crest_holds_until_relieved() {
    let (_, run) = play(1, false, 400);
    let o = run.outcome.expect("decided");
    assert!(o.win, "{}", o.why);
}
