//! Civilians, recruiting, agents and disguises (`sim/covert.rs`).
use faultline_core::*;

fn game(a: Faction, b: Faction) -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 11,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig {
                    faction: a,
                    team: 0,
                    starting_credits: 6000,
                },
                PlayerConfig {
                    faction: b,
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
    g.players[owner].credits -= 100_000;
    *g.entities.keys().max().unwrap()
}

fn run(g: &mut Game, ticks: u32) -> Vec<GameEvent> {
    let mut out = Vec::new();
    for _ in 0..ticks {
        g.step();
        out.extend(g.events.drain(..));
    }
    out
}

/// Recruit the first civilian with a fresh `unit` of `owner`; the agent.
fn recruit(g: &mut Game, owner: usize, unit: &str) -> EntityId {
    let p = g.people[0].clone();
    let r = spawn(g, owner, unit, p.x + 2500, p.z);
    g.command(
        owner,
        Command::Convert {
            ids: vec![r],
            person: p.id,
        },
    )
    .unwrap();
    let ev = run(g, 30 * 12);
    let agent = ev
        .iter()
        .find_map(|e| match e {
            GameEvent::Converted { by, agent, .. } if *by == r => Some(*agent),
            _ => None,
        })
        .expect("recruited within 12 s");
    assert!(g.person(p.id).is_none(), "the civilian became the agent");
    agent
}

#[test]
fn civilians_live_by_town_buildings_and_walk_the_same_way_every_time() {
    let mut a = game(Faction::Coalition, Faction::Meridian);
    let mut b = game(Faction::Coalition, Faction::Meridian);
    assert!(
        a.people.len() >= 6,
        "dust devil has a town: {} people",
        a.people.len()
    );
    let start: Vec<(i32, i32)> = a.people.iter().map(|p| (p.x, p.z)).collect();
    run(&mut a, 30 * 20);
    run(&mut b, 30 * 20);
    let moved = a
        .people
        .iter()
        .zip(&start)
        .filter(|(p, s)| (p.x, p.z) != **s)
        .count();
    assert!(
        moved >= a.people.len() / 2,
        "{moved} of {} walked",
        a.people.len()
    );
    assert_eq!(a.people, b.people, "deterministic");
    // Nobody wandered off from home.
    for p in &a.people {
        let d = (i64::from(p.x - p.home.0).pow(2) + i64::from(p.z - p.home.1).pow(2)) as f64;
        assert!(
            d.sqrt() < 40_000.0,
            "person {} is {} m from home",
            p.id,
            d.sqrt() / 1000.0
        );
    }
}

#[test]
fn gunfire_sends_civilians_running() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let p = g.people[0].clone();
    let a = spawn(&mut g, 0, "c_ranger", p.x + 8000, p.z);
    let b = spawn(&mut g, 1, "m_conscript", p.x + 14_000, p.z);
    let _ = (a, b);
    run(&mut g, 30 * 2);
    let q = g.person(p.id).unwrap();
    assert!(q.run_until > g.tick, "running from the firefight");
}

#[test]
fn us_raiders_recruit_lookouts_nobody_can_detect() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let agent = recruit(&mut g, 0, "c_ranger");
    let e = &g.entities[&agent];
    assert_eq!(e.owner, 0);
    assert_eq!(e.tac.covert.agent, Some(Role::Lookout));
    assert_eq!(e.catalog_id.as_deref(), Some("agent_lookout"));
    // Enemy detectors right on top of it: radar mast, engineer, a scout.
    let (x, z) = (e.x, e.z);
    spawn(&mut g, 1, "bonus_radar", x + 9000, z);
    spawn(&mut g, 1, "m_truck", x + 6000, z);
    run(&mut g, 30);
    let e = &g.entities[&agent];
    assert!(g.hidden(1, e), "dormant agent is hidden from every sensor");
    assert!(!g.sees(1, e));
    assert!(g.poses_as_civilian(1, e), "the enemy sees a civilian");
    assert!(g.sees(0, e), "its owner sees it");
    // Spot: sees far, reveals and is exposed.
    g.command(0, Command::Spot { ids: vec![agent] }).unwrap();
    run(&mut g, 10);
    let e = &g.entities[&agent];
    assert!(!g.hidden(1, e) && g.sees(1, e), "exposed while spotting");
    assert!(
        g.command(0, Command::Spot { ids: vec![agent] }).is_err(),
        "cooldown"
    );
    // Coalition lookouts paint what they see.
    let tank = g
        .entities
        .values()
        .find(|e| e.catalog_id.as_deref() == Some("m_truck"))
        .unwrap();
    assert!(tank.tac.painted_by(0, g.tick), "spotted enemies are marked");
    // Dormant again after spotting and the exposed window.
    run(&mut g, 30 * 26);
    assert!(g.hidden(1, &g.entities[&agent]));
}

#[test]
fn agents_cannot_capture_and_recruiting_is_capped() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let agent = recruit(&mut g, 0, "c_ranger");
    let obj = 0;
    assert!(g
        .command(
            0,
            Command::Capture {
                ids: vec![agent],
                objective: obj
            }
        )
        .is_err());
    // Not every unit recruits, and not every nation disguises.
    let k = spawn(&mut g, 1, "m_kornet", 0, 0);
    let pid = g.people[0].id;
    assert!(g
        .command(
            1,
            Command::Convert {
                ids: vec![k],
                person: pid
            }
        )
        .is_err());
    let r = spawn(&mut g, 0, "c_ranger", 0, 0);
    assert!(g
        .command(
            0,
            Command::Disguise {
                ids: vec![r],
                on: true
            }
        )
        .is_err());
    assert!(g.agents_of(0) == 1 && covert::agent_cap() >= 2);
}

#[test]
fn middle_east_sleeper_cells_sabotage_buildings() {
    let mut g = game(Faction::Ashfall, Faction::Coalition);
    let agent = recruit(&mut g, 0, "a_militia");
    assert_eq!(g.entities[&agent].tac.covert.agent, Some(Role::Saboteur));
    let (x, z) = (g.entities[&agent].x, g.entities[&agent].z);
    let target = spawn(&mut g, 1, "coalition_barracks", x + 18_000, z);
    let hp = g.entities[&target].hp;
    g.command(
        0,
        Command::Sabotage {
            ids: vec![agent],
            target,
        },
    )
    .unwrap();
    // On the way it is still a civilian to the enemy.
    run(&mut g, 30);
    assert!(g.hidden(1, &g.entities[&agent]));
    let mut hit = false;
    for _ in 0..30 * 20 {
        if run(&mut g, 1)
            .iter()
            .any(|e| matches!(e, GameEvent::Sabotaged { target: t, .. } if *t == target))
        {
            hit = true;
            break;
        }
    }
    assert!(hit, "charge went off within 20 s");
    let t = &g.entities[&target];
    assert!(
        t.hp < hp && t.emp_ticks > 0,
        "damaged and offline: {} of {hp}",
        t.hp
    );
    assert!(
        !g.hidden(1, &g.entities[&agent]),
        "exposed just after the charge"
    );
    assert!(
        g.command(
            0,
            Command::Sabotage {
                ids: vec![agent],
                target
            }
        )
        .is_err(),
        "cooldown"
    );
    run(&mut g, 30 * 8);
    assert!(
        g.hidden(1, &g.entities[&agent]),
        "melts back into the crowd"
    );
}

#[test]
fn russian_spetsnaz_disguise_beats_sensors_but_not_soldiers_up_close() {
    let mut g = game(Faction::Russia, Faction::Coalition);
    let sp = spawn(&mut g, 0, "r_spetsnaz", 0, 40_000);
    run(&mut g, 2);
    g.command(
        0,
        Command::Disguise {
            ids: vec![sp],
            on: true,
        },
    )
    .unwrap();
    assert!(g.entities[&sp].tac.covert.disguised);
    spawn(&mut g, 1, "bonus_radar", 12_000, 40_000);
    run(&mut g, 30);
    let e = &g.entities[&sp];
    assert!(
        g.hidden(1, e) && g.poses_as_civilian(1, e),
        "radar can't tell it from a civilian"
    );
    assert_eq!(e.order, Order::Idle, "holds fire");
    // An enemy soldier walking up sees through it.
    spawn(&mut g, 1, "c_medic", 3000, 40_000);
    run(&mut g, 20);
    let e = &g.entities[&sp];
    assert!(!g.hidden(1, e), "unmasked by a soldier within 6 m");
    // Attacking drops the disguise.
    let foe = *g
        .entities
        .iter()
        .find(|(_, e)| e.catalog_id.as_deref() == Some("c_medic"))
        .unwrap()
        .0;
    g.command(
        0,
        Command::Attack {
            ids: vec![sp],
            target: foe,
        },
    )
    .unwrap();
    run(&mut g, 2);
    assert!(!g.entities[&sp].tac.covert.disguised);
    assert!(g
        .command(
            0,
            Command::Disguise {
                ids: vec![sp],
                on: true
            }
        )
        .is_ok());
    assert!(
        !g.entities[&sp].tac.covert.disguised,
        "has to wait after taking it off"
    );
}

#[test]
fn covert_state_survives_a_snapshot() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let agent = recruit(&mut g, 0, "c_ranger");
    let json = serde_json::to_string(&g).unwrap();
    let back: Game = serde_json::from_str(&json).unwrap();
    assert_eq!(back.people, g.people);
    assert_eq!(
        back.entities[&agent].tac.covert,
        g.entities[&agent].tac.covert
    );
}

#[test]
fn back_to_back_charges_cannot_flatten_a_building() {
    let mut g = game(Faction::Ashfall, Faction::Coalition);
    let a = recruit(&mut g, 0, "a_militia");
    let b = recruit(&mut g, 0, "a_militia");
    let (x, z) = (g.entities[&a].x, g.entities[&a].z);
    let target = spawn(&mut g, 1, "coalition_barracks", x + 18_000, z);
    let full = g.entities[&target].spec.hp;
    g.players[1].alert = None;
    g.command(0, Command::Sabotage { ids: vec![a, b], target }).unwrap();
    let mut charges = 0;
    for _ in 0..30 * 40 {
        charges += run(&mut g, 1)
            .iter()
            .filter(|e| matches!(e, GameEvent::Sabotaged { target: t, .. } if *t == target))
            .count();
        if charges >= 2 {
            break;
        }
    }
    assert_eq!(charges, 2, "both agents planted");
    let t = &g.entities[&target];
    let charge = (f64::from(full) * 0.35).round() as i32;
    assert_eq!(full - t.hp, charge, "only the first charge did damage");
    assert!(t.emp_ticks > 0, "still knocked offline");
    assert!(g.players[1].alert.is_some(), "the victim heard about it");
}
