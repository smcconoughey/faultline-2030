//! Firebase upgrades, point defense, counter-battery radar and the Leonidas.
use faultline_core::*;

fn game() -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 9,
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

fn field(g: &Game, dx: i32) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(dx, 40_000);
    let (cx, cz) = t.nearest_walkable(cx, cz, false, 30).unwrap();
    t.cell_center(cx, cz)
}

fn run(g: &mut Game, ticks: u32) -> Vec<GameEvent> {
    let mut out = Vec::new();
    for _ in 0..ticks {
        g.step();
        out.extend(g.events.drain(..));
    }
    out
}

#[test]
fn firebases_upgrade_in_place() {
    let mut g = game();
    let (x, z) = field(&g, 0);
    let fb = spawn(&mut g, 0, "coalition_turret", x, z);
    g.players[0].credits = 400;
    assert_eq!(
        g.command(
            0,
            Command::Firebase {
                building: fb,
                to: "fb_tow".into()
            }
        ),
        Err(GameError::InsufficientCredits)
    );
    g.players[0].credits = 2000;
    assert!(g
        .command(
            0,
            Command::Firebase {
                building: fb,
                to: "fb_nonsense".into()
            }
        )
        .is_err());
    assert!(g
        .command(
            1,
            Command::Firebase {
                building: fb,
                to: "fb_tow".into()
            }
        )
        .is_err());
    g.command(
        0,
        Command::Firebase {
            building: fb,
            to: "fb_tow".into(),
        },
    )
    .unwrap();
    assert_eq!(g.players[0].credits, 1500);
    assert!(!g.entities.contains_key(&fb));
    let tow = g
        .entities
        .values()
        .find(|e| e.catalog_id.as_deref() == Some("coalition_fb_tow"))
        .unwrap();
    assert!(tow.construction.is_none() && tow.hp < tow.spec.hp && (tow.x, tow.z) == (x, z));
}

#[test]
fn c_ram_shoots_down_artillery_until_its_magazine_runs_dry() {
    let mut g = game();
    let (x, z) = field(&g, 0);
    let cram = spawn(&mut g, 0, "coalition_fb_cram", x, z);
    let _power = spawn(&mut g, 0, "coalition_power", x + 30_000, z);
    let _power2 = spawn(&mut g, 0, "coalition_power", x - 30_000, z);
    let victim = spawn(&mut g, 0, "c_javelin", x + 6000, z);
    let hp = g.entities[&victim].hp;
    // Howitzer rounds at the javelin from outside the C-RAM's gun range.
    let grad = spawn(&mut g, 1, "m_msta", x + 6000, z + 40_000);
    g.command(
        1,
        Command::Attack {
            ids: vec![grad],
            target: victim,
        },
    )
    .unwrap();
    let ev = run(&mut g, 30 * 20);
    let shots = ev
        .iter()
        .filter(|e| matches!(e, GameEvent::PointDefense { by, .. } if *by == cram))
        .count();
    assert!(shots > 0, "intercepted something");
    assert!(g.entities.get(&victim).is_none_or(|v| v.hp <= hp));
}

#[test]
fn radar_firebase_exposes_artillery_that_fires_in_its_reach() {
    let mut g = game();
    let (x, z) = field(&g, 0);
    let _radar = spawn(&mut g, 0, "coalition_fb_radar", x, z);
    spawn(&mut g, 0, "coalition_power", x + 30_000, z);
    spawn(&mut g, 0, "coalition_power", x - 30_000, z);
    let victim = spawn(&mut g, 0, "c_javelin", x + 4000, z);
    let grad = spawn(&mut g, 1, "m_msta", x + 4000, z + 40_000);
    g.command(
        1,
        Command::Attack {
            ids: vec![grad],
            target: victim,
        },
    )
    .unwrap();
    let ev = run(&mut g, 30 * 15);
    assert!(
        ev.iter()
            .any(|e| matches!(e, GameEvent::CounterBattery { team: 0, id, .. } if *id == grad)),
        "heard it"
    );
    if let Some(gr) = g.entities.get(&grad) {
        assert!(gr.detected.iter().any(|(t, _)| *t == 0));
    }
}

#[test]
fn leonidas_burns_out_kamikaze_drones_in_its_cone() {
    let mut g = game();
    let (x, z) = field(&g, 0);
    let leo = spawn(&mut g, 0, "c_leonidas", x, z);
    let drones: Vec<EntityId> = (0..3)
        .map(|i| spawn(&mut g, 1, "m_micro", x + 8000 + i * 1500, z + 6000))
        .collect();
    let behind = spawn(&mut g, 1, "m_micro", x - 10_000, z - 9000);
    let ev = run(&mut g, 12);
    let pulse = ev.iter().find_map(|e| match e {
        GameEvent::Microwave { by, burnt, .. } if *by == leo => Some(*burnt),
        _ => None,
    });
    assert_eq!(pulse, Some(3), "{ev:?}");
    for d in drones {
        assert!(!g.entities.contains_key(&d));
    }
    assert!(g.entities.contains_key(&behind), "outside the cone");
    assert!(
        g.entities[&leo].detected.iter().any(|(t, _)| *t == 1),
        "the pulse gives it away"
    );
}
