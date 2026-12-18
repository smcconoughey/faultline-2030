//! Russian Atlant-B bombardment airship and the Chinese spy balloon.
use faultline_core::*;

fn game() -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 11,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig {
                    faction: Faction::Meridian,
                    team: 0,
                    starting_credits: 6000,
                },
                PlayerConfig {
                    faction: Faction::Russia,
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

fn uplinks(ev: &[GameEvent]) -> Vec<(u32, i32)> {
    ev.iter()
        .filter_map(|e| match e {
            GameEvent::Uplinked { stun, stolen, .. } => Some((*stun, *stolen)),
            _ => None,
        })
        .collect()
}

#[test]
fn airships_join_the_rosters_with_upgrades() {
    let c = GameCatalog::embedded();
    let trains = |f: &str| c.faction(f).unwrap()["trains"]["airfield"].clone();
    assert!(trains("russia")
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v == "r_atlant"));
    assert!(trains("meridian")
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v == "m_balloon"));
    assert!(c.faction("russia").unwrap()["armyW"]["r_atlant"]
        .as_f64()
        .is_some());
    for id in [
        "uu_m_balloon_1",
        "uu_m_balloon_2",
        "uu_r_atlant_1",
        "uu_r_atlant_2",
    ] {
        let u = c.upgrade(id).unwrap_or_else(|| panic!("{id} exists"));
        assert_eq!(u["bld"], "airfield");
    }
    assert_eq!(c.upgrade("uu_m_balloon_1").unwrap()["spy"], 1);
}

#[test]
fn spy_balloon_shuts_down_then_steals_with_upgrades() {
    let mut g = game();
    let (x, z) = field(&g, 0);
    let target = spawn(&mut g, 1, "russia_barracks", x, z);
    let balloon = spawn(&mut g, 0, "m_balloon", x + 30_000, z);
    // Out of reach: nothing happens.
    let ev = run(&mut g, 60);
    assert!(uplinks(&ev).is_empty(), "too far to hack");
    // Floated over the barracks: shut down, nothing stolen.
    let e = g.entities.get_mut(&balloon).unwrap();
    e.x = x + 6000;
    e.z = z;
    e.order = Order::Idle;
    let before = g.players[1].credits;
    let ev = run(&mut g, 3);
    assert_eq!(uplinks(&ev), vec![(8 * TICKS_PER_SECOND, 0)]);
    assert!(g.entities[&target].emp_ticks > 0, "barracks offline");
    assert_eq!(g.players[1].credits, before);
    // Payload recharges for 12 s.
    let ev = run(&mut g, 11 * TICKS_PER_SECOND);
    assert!(uplinks(&ev).is_empty());
    // Financial Intrusion: drains credits instead of shutting it down.
    g.entities.get_mut(&balloon).unwrap().perks.spy = 1;
    let (mine, theirs) = (g.players[0].credits, g.players[1].credits);
    let ev = run(&mut g, 2 * TICKS_PER_SECOND);
    assert_eq!(uplinks(&ev), vec![(0, 250)]);
    assert_eq!(g.players[1].credits, theirs - 250);
    assert_eq!(g.players[0].credits, mine + 250);
    // Full-Spectrum Payload: both, every 8 s.
    g.entities.get_mut(&balloon).unwrap().perks.spy = 2;
    let ev = run(&mut g, 21 * TICKS_PER_SECOND);
    let ups = uplinks(&ev);
    assert!(
        ups.iter().all(|u| *u == (8 * TICKS_PER_SECOND, 250)),
        "{ups:?}"
    );
    assert!(ups.len() >= 2, "every 8 s: {ups:?}");
}

#[test]
fn balloon_and_airship_blow_up_when_shot_down() {
    let mut g = game();
    let (x, z) = field(&g, 0);
    let tank = spawn(&mut g, 1, "r_t72", x, z);
    let balloon = spawn(&mut g, 0, "m_balloon", x + 1000, z);
    let hp = g.entities[&tank].hp;
    g.entities.get_mut(&balloon).unwrap().hp = 0;
    let ev = run(&mut g, 2);
    assert!(!g.entities.contains_key(&balloon));
    assert!(ev.iter().any(|e| matches!(e, GameEvent::Blast { .. })));
    assert!(
        g.entities[&tank].hp < hp,
        "the fireball hurts enemies below"
    );

    let blimp = spawn(&mut g, 1, "r_atlant", x - 2000, z);
    let inf = spawn(&mut g, 0, "m_conscript", x - 2000, z + 2000);
    g.entities.get_mut(&blimp).unwrap().hp = 0;
    run(&mut g, 2);
    assert!(
        !g.entities.contains_key(&inf),
        "a falling airship crushes infantry beneath"
    );
}

#[test]
fn armored_airship_shrugs_off_small_arms() {
    // Same rifle fire on an Atlant-B and on a Ka-52 hits the airship's
    // armour for 35%.
    let mut dmg = Vec::new();
    for target in ["r_atlant", "r_ka52"] {
        let mut g = game();
        let (x, z) = field(&g, 0);
        let gun = spawn(&mut g, 0, "m_tunguska", x, z);
        let t = spawn(&mut g, 1, target, x + 8000, z);
        let hp = g.entities[&t].hp;
        g.command(
            0,
            Command::Attack {
                ids: vec![gun],
                target: t,
            },
        )
        .unwrap();
        run(&mut g, 4 * TICKS_PER_SECOND);
        dmg.push(hp - g.entities.get(&t).map_or(0, |e| e.hp));
    }
    assert!(dmg[1] > 0, "{dmg:?}");
    assert!(dmg[0] * 100 < dmg[1] * 50, "plate: {dmg:?}");
}

#[test]
fn atlant_carpet_bombs_the_ground_below() {
    let mut g = game();
    let (x, z) = field(&g, 0);
    let blimp = spawn(&mut g, 1, "r_atlant", x, z);
    let tank = spawn(&mut g, 0, "m_t90", x + 3000, z);
    let hp = g.entities[&tank].hp;
    g.command(
        1,
        Command::Attack {
            ids: vec![blimp],
            target: tank,
        },
    )
    .unwrap();
    run(&mut g, 8 * TICKS_PER_SECOND);
    assert!(
        g.entities.get(&tank).map_or(0, |e| e.hp) < hp - 200,
        "a stick of bombs"
    );
}
