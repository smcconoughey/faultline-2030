//! Idle barracks units dig trench lines: trench, wattle, sandbags, wire,
//! nets; other barracks units man free positions.
use faultline_core::*;

fn game() -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 21,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig {
                    faction: Faction::Meridian,
                    team: 0,
                    starting_credits: 6000,
                },
                PlayerConfig {
                    faction: Faction::Ashfall,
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

fn field(g: &Game, x: i32, z: i32) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(x, z);
    let (cx, cz) = t.nearest_walkable(cx, cz, false, 30).unwrap();
    t.cell_center(cx, cz)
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

fn secs(g: &mut Game, n: u32) {
    for _ in 0..n * TICKS_PER_SECOND {
        g.step();
    }
}

fn squad(g: &mut Game, n: usize, x: i32, z: i32) -> Vec<EntityId> {
    (0..n as i32)
        .map(|i| spawn(g, 0, "m_conscript", x + (i % 4) * 2200, z + (i / 4) * 2200))
        .collect()
}

#[test]
fn six_idle_conscripts_dig_in_and_improve_their_position() {
    let mut g = game();
    let (x, z) = field(&g, 0, 30_000);
    let ids = squad(&mut g, 6, x, z);
    secs(&mut g, 22);
    for id in &ids {
        assert_eq!(g.entities[id].dig.stage(), DigStage::Trench, "unit {id}");
    }
    assert!(g
        .events
        .iter()
        .any(|e| matches!(e, GameEvent::DugIn { stage: 1, .. })));
    secs(&mut g, 100);
    for id in &ids {
        assert_eq!(g.entities[id].dig.stage(), DigStage::Concealed, "unit {id}");
    }
    // Camouflaged: the enemy can't see them from afar...
    let far = &g.entities[&ids[0]];
    assert!(g.hidden(1, far));
}

#[test]
fn five_do_not_dig_and_moving_starts_over() {
    let mut g = game();
    let (x, z) = field(&g, 0, 30_000);
    let five = squad(&mut g, 5, x, z);
    secs(&mut g, 20);
    assert!(five
        .iter()
        .all(|id| g.entities[id].dig.stage() == DigStage::None));
    // A sixth joins: now they dig.
    let six = spawn(&mut g, 0, "m_conscript", x + 2200, z + 4400);
    secs(&mut g, 40);
    assert!(g.entities[&six].dig.stage() >= DigStage::Wattle);
    // Ordered away, the trench is left behind.
    let (mx, mz) = field(&g, x + 30_000, z);
    g.command(
        0,
        Command::Move {
            ids: vec![six],
            x: mx,
            z: mz,
        },
    )
    .unwrap();
    secs(&mut g, 2);
    let d = g.entities[&six].dig;
    assert_eq!((d.secs, d.trench), (0, None));
    assert!(
        d.out_until > g.tick,
        "left by order: not pulled straight back"
    );
}

#[test]
fn dug_in_infantry_take_less_damage_than_in_the_open() {
    let mut g = game();
    let (x, z) = field(&g, 0, 30_000);
    let dug = squad(&mut g, 6, x, z);
    let (ox, oz) = field(&g, x, z - 40_000);
    let open = spawn(&mut g, 0, "m_conscript", ox, oz);
    secs(&mut g, 62);
    assert!(g.entities[&dug[0]].dig.stage() >= DigStage::Sandbags);
    assert_eq!(g.entities[&open].dig.stage(), DigStage::None);
    // Same rifle fire at both.
    let (dx, dz) = (g.entities[&dug[0]].x, g.entities[&dug[0]].z);
    let a = spawn(&mut g, 1, "a_militia", dx - 14_000, dz);
    let b = spawn(&mut g, 1, "a_militia", ox - 14_000, oz);
    g.command(
        1,
        Command::Attack {
            ids: vec![a],
            target: dug[0],
        },
    )
    .unwrap();
    g.command(
        1,
        Command::Attack {
            ids: vec![b],
            target: open,
        },
    )
    .unwrap();
    let (h0, h1) = (g.entities[&dug[0]].hp, g.entities[&open].hp);
    secs(&mut g, 6);
    let lost_dug = h0 - g.entities.get(&dug[0]).map_or(0, |e| e.hp);
    let lost_open = h1 - g.entities.get(&open).map_or(0, |e| e.hp);
    assert!(lost_open > 0, "the open target was not hit");
    assert!(
        lost_dug * 10 < lost_open * 8,
        "dug {lost_dug} vs open {lost_open}"
    );
}

#[test]
fn a_wire_belt_out_in_front_holds_up_enemy_barracks_units() {
    let mut g = game();
    let (x, z) = field(&g, 0, 30_000);
    let ids = squad(&mut g, 6, x, z);
    secs(&mut g, 82);
    assert!(g.entities[&ids[0]].dig.stage() >= DigStage::Wire);
    let belt = g.trenches[0].wire_belt();
    assert_eq!(belt.len(), 4);
    // The belt runs a good way out in front of the line.
    let t = &g.trenches[0];
    let (cx, cz) = t.centre();
    let mid = ((belt[1].0 + belt[2].0) / 2, (belt[1].1 + belt[2].1) / 2);
    let out =
        ((mid.0 - cx) as i64 * t.front.0 as i64 + (mid.1 - cz) as i64 * t.front.1 as i64) / 1000;
    assert!(out > 9000, "belt only {out} out");
    let caught = spawn(&mut g, 1, "a_militia", mid.0, mid.1);
    let clear = spawn(&mut g, 1, "a_militia", (mid.0 + cx) / 2, (mid.1 + cz) / 2);
    let truck = spawn(&mut g, 1, "a_technical", mid.0 + 1000, mid.1);
    g.step();
    g.step();
    assert!(g.entities[&caught].wired, "in the wire");
    assert!(!g.entities[&clear].wired, "between the wire and the trench");
    assert!(!g.entities[&truck].wired, "vehicles drive over it");
}

#[test]
fn friends_walk_through_a_dug_in_group() {
    let mut g = game();
    let (x, z) = field(&g, 0, 30_000);
    let ids = squad(&mut g, 8, x, z);
    secs(&mut g, 20);
    let slots: Vec<(i32, i32)> = ids
        .iter()
        .map(|id| g.entities[id].dig.at.expect("in a trench"))
        .collect();
    let (cx, cz) = g.trenches[0].centre();
    let (sx, sz) = field(&g, cx, cz - 16_000);
    let (tx, tz) = field(&g, cx, cz + 20_000);
    let runner = spawn(&mut g, 0, "m_conscript", sx, sz);
    g.command(
        0,
        Command::Move {
            ids: vec![runner],
            x: tx,
            z: tz,
        },
    )
    .unwrap();
    secs(&mut g, 20);
    let e = &g.entities[&runner];
    let d = (((e.x - tx) as f64).powi(2) + ((e.z - tz) as f64).powi(2)).sqrt();
    assert!(d < 3000.0, "runner held up {d}");
    assert!(
        e.dig.trench.is_none(),
        "sent past on purpose: not pulled into the trench"
    );
    for (id, (bx, bz)) in ids.iter().zip(slots) {
        let e = &g.entities[id];
        let off = (((e.x - bx) as f64).powi(2) + ((e.z - bz) as f64).powi(2)).sqrt();
        assert!(
            off < 1500.0,
            "dug-in unit {id} was shoved {off} off its position"
        );
        assert!(e.dig.stage() >= DigStage::Trench);
    }
}

#[test]
fn the_trench_is_one_zigzag_line_across_the_front() {
    let mut g = game();
    let (x, z) = field(&g, 0, 30_000);
    squad(&mut g, 8, x, z);
    secs(&mut g, 10);
    assert_eq!(g.trenches.len(), 1);
    let t = &g.trenches[0];
    assert!(
        t.slots.len() >= 10,
        "room for more than the diggers: {}",
        t.slots.len()
    );
    // Consecutive positions step along the line and alternate forward/back.
    let (fx, fz) = (t.front.0 as i64, t.front.1 as i64);
    let (cx, cz) = t.centre();
    let fwd: Vec<i64> = t
        .slots
        .iter()
        .map(|s| ((s.0 - cx) as i64 * fx + (s.1 - cz) as i64 * fz) / 1000)
        .collect();
    let flips = fwd.windows(2).filter(|w| (w[0] > 0) != (w[1] > 0)).count();
    assert!(flips + 2 >= fwd.len(), "zigzag: {fwd:?}");
    assert!(
        fwd.iter().all(|f| f.abs() < 2000),
        "a line, not a blob: {fwd:?}"
    );
}

#[test]
fn other_barracks_units_man_free_positions() {
    let mut g = game();
    let (x, z) = field(&g, 0, 30_000);
    squad(&mut g, 6, x, z);
    secs(&mut g, 20);
    let (cx, cz) = g.trenches[0].centre();
    let (mx, mz) = field(&g, cx + 16_000, cz + 6000);
    let medic = spawn(&mut g, 0, "m_medic", mx, mz);
    let sniper = spawn(&mut g, 0, "m_sniper", mx + 2000, mz);
    let tank = spawn(&mut g, 0, "m_t90", mx - 3000, mz - 3000);
    secs(&mut g, 15);
    for id in [medic, sniper] {
        assert!(
            g.entities[&id].dig.trench.is_some(),
            "unit {id} did not man the trench"
        );
        assert!(g.entities[&id].dig.stage() >= DigStage::Trench);
    }
    assert!(g.entities[&tank].dig.trench.is_none());
    // Still one trench: they used the one there was.
    assert_eq!(g.trenches.len(), 1);
}

#[test]
fn an_empty_trench_stays_for_the_next_group() {
    let mut g = game();
    let (x, z) = field(&g, 0, 30_000);
    let first = squad(&mut g, 6, x, z);
    secs(&mut g, 40);
    let stage = g.trenches[0].stage();
    assert!(stage >= DigStage::Wattle);
    let (fx, fz) = field(&g, x + 70_000, z);
    g.command(
        0,
        Command::Move {
            ids: first.clone(),
            x: fx,
            z: fz,
        },
    )
    .unwrap();
    secs(&mut g, 30);
    // (They may dig a line of their own where they were sent.)
    let old = g.trenches[0].id;
    assert!(first
        .iter()
        .all(|id| g.entities[id].dig.trench != Some(old)));
    assert_eq!(g.trenches[0].stage(), stage, "the works are still there");
    // A fresh squad close by moves straight into it.
    let fresh = squad(&mut g, 4, x - 8000, z + 8000);
    secs(&mut g, 12);
    for id in &fresh {
        assert!(g.entities[id].dig.stage() >= DigStage::Wattle, "unit {id}");
    }
}

fn game_on(map: &str) -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 21,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig {
                    faction: Faction::Meridian,
                    team: 0,
                    starting_credits: 6000,
                },
                PlayerConfig {
                    faction: Faction::Ashfall,
                    team: 1,
                    starting_credits: 6000,
                },
            ],
        },
        map,
    )
    .expect("map loads");
    g.set_fog(false);
    g
}

/// A mixed squad of `n` trained near home, ordered (Move or, with
/// `attack`, AttackMove) to a spot `f` thousandths of the way to the
/// enemy. Returns the squad and how many seconds until all were idle.
fn march(g: &mut Game, n: i32, f: i32, side: i32, attack: bool) -> (Vec<EntityId>, u32) {
    let units = ["m_conscript", "m_kornet", "m_medic", "m_sniper", "m_hacker"];
    let (st, foe) = (g.starts[0], g.starts[1]);
    let (tx, tz) = field(
        g,
        st.0 + (foe.0 - st.0) * f / 1000 + side * 4000,
        st.1 + (foe.1 - st.1) * f / 1000,
    );
    let (sx, sz) = field(g, st.0 + (foe.0 - st.0) / 8, st.1 + (foe.1 - st.1) / 8);
    let ids: Vec<_> = (0..n)
        .map(|i| {
            spawn(
                g,
                0,
                units[i as usize % units.len()],
                sx + (i % 4) * 2200,
                sz + (i / 4) * 2200,
            )
        })
        .collect();
    let cmd = if attack {
        Command::AttackMove {
            ids: ids.clone(),
            x: tx,
            z: tz,
        }
    } else {
        Command::Move {
            ids: ids.clone(),
            x: tx,
            z: tz,
        }
    };
    g.command(0, cmd).unwrap();
    for s in 1..=120 {
        secs(g, 1);
        if ids.iter().all(|id| {
            g.entities
                .get(id)
                .is_none_or(|e| matches!(e.order, Order::Idle))
        }) {
            return (ids, s);
        }
    }
    panic!("squad never arrived");
}

fn dug(g: &Game, ids: &[EntityId]) -> usize {
    ids.iter()
        .filter(|id| {
            g.entities
                .get(id)
                .is_none_or(|e| e.dig.stage() >= DigStage::Trench)
        })
        .count()
}

#[test]
fn a_squad_marched_somewhere_digs_in_soon_after_it_arrives() {
    // Used to wait out the 45 s "ordered away from a trench" timer first.
    let mut g = game_on("dustdevil");
    let (ids, _) = march(&mut g, 8, 400, 0, false);
    secs(&mut g, 16);
    assert_eq!(dug(&g, &ids), ids.len(), "every one dug in");
}

#[test]
fn whole_squads_dig_in_on_broken_ground() {
    // Big squads arrive spread out and a bit at a time, on maps where the
    // straight line through their middle runs into rock, water or
    // buildings: before, a part of the squad was left standing about.
    for (map, n, f, side, attack) in [
        ("circuit", 12, 600, 0, true),
        ("tripoint", 12, 600, 0, true),
        // Tidewater: past the north bridge (nobody digs in on a deck).
        ("tidewater", 12, 700, 0, true),
        ("starfall", 10, 500, -1, false),
        ("sixwinds", 12, 600, 0, true),
        ("atoll", 12, 600, 0, true),
        ("frostline", 10, 500, -1, false),
    ] {
        let mut g = game_on(map);
        let (ids, _) = march(&mut g, n, f, side, attack);
        secs(&mut g, 25);
        assert_eq!(dug(&g, &ids), ids.len(), "{map}: every one dug in");
        // No line is drawn across ground infantry can't cross.
        let t = g.terrain.as_ref().unwrap();
        for tr in &g.trenches {
            for w in tr.slots.windows(2) {
                assert!(
                    t.line_clear(w[0].0, w[0].1, w[1].0, w[1].1, true),
                    "{map}: trench {} broken between {:?} and {:?}",
                    tr.id,
                    w[0],
                    w[1]
                );
            }
        }
    }
}

#[test]
fn latecomers_fill_and_then_lengthen_a_full_line() {
    let mut g = game();
    let (x, z) = field(&g, 0, 30_000);
    squad(&mut g, 6, x, z);
    secs(&mut g, 20);
    assert_eq!(g.trenches.len(), 1);
    let room = g.trenches[0].slots.len();
    // More than the spare positions: the line grows to take them all.
    let late = squad(&mut g, room - 6 + 3, x - 6000, z - 9000);
    secs(&mut g, 25);
    assert_eq!(g.trenches.len(), 1, "they joined the line already there");
    assert!(g.trenches[0].slots.len() >= room + 3);
    for id in &late {
        assert!(g.entities[id].dig.trench.is_some(), "unit {id} left out");
    }
}
