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
