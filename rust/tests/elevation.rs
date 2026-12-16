//! High ground: damage, range, crests and slopes.
use faultline_core::sim::elevation;
use faultline_core::*;

fn game() -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 11,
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

fn spawn(g: &mut Game, owner: usize, id: &str, (x, z): (i32, i32)) -> EntityId {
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

fn h(g: &Game, (x, z): (i32, i32)) -> f64 {
    g.terrain_height_at(x, z).unwrap()
}

fn walkable(g: &Game, (x, z): (i32, i32)) -> bool {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(x, z);
    t.walkable_cell(cx, cz, false)
}

/// The summit of Dust Devil's south-west hill (`HIGH_GROUND` in maps.js).
fn summit(g: &Game) -> (i32, i32) {
    let mut best = (-40_000, -84_000);
    for dz in -10..=10 {
        for dx in -10..=10 {
            let p = (-40_000 + dx * 1000, -84_000 + dz * 1000);
            if walkable(g, p) && h(g, p) > h(g, best) {
                best = p;
            }
        }
    }
    best
}

/// The lowest walkable point `dist` units from `from`, with a clear line
/// of fire back to it.
fn below(g: &Game, from: (i32, i32), dist: f64) -> (i32, i32) {
    let mut best = None;
    for k in 0..72 {
        let a = f64::from(k) * std::f64::consts::TAU / 72.0;
        let p = (
            from.0 + (a.cos() * dist * 1000.0) as i32,
            from.1 + (a.sin() * dist * 1000.0) as i32,
        );
        if walkable(g, p) && best.is_none_or(|b| h(g, p) < h(g, b)) {
            best = Some(p);
        }
    }
    best.unwrap()
}

/// Order `shooter` onto `target` and run until the target first loses hp.
/// Returns (damage of that hit, whether the shooter had to move first).
fn first_hit(g: &mut Game, shooter: EntityId, target: EntityId) -> (i32, bool) {
    let start = (g.entities[&shooter].x, g.entities[&shooter].z);
    let hp = g.entities[&target].hp;
    g.command(
        0,
        Command::Attack {
            ids: vec![shooter],
            target,
        },
    )
    .unwrap();
    for _ in 0..30 * 40 {
        g.step();
        let now = g.entities[&target].hp;
        if now < hp {
            let s = &g.entities[&shooter];
            return (hp - now, (s.x, s.z) != start);
        }
    }
    panic!("no hit landed");
}

#[test]
fn helpers_are_symmetric_and_capped() {
    assert_eq!(elevation::damage_milli(DamageKind::Cannon, 0.0), 1000);
    assert_eq!(elevation::damage_milli(DamageKind::Cannon, 6.0), 1150);
    assert_eq!(elevation::damage_milli(DamageKind::Cannon, -6.0), 850);
    assert_eq!(elevation::damage_milli(DamageKind::Cannon, 40.0), 1150);
    assert_eq!(elevation::damage_milli(DamageKind::Missile, 6.0), 1075);
    assert!((elevation::range_mult(6.0) - 1.12).abs() < 1e-9);
    assert!((elevation::range_mult(-6.0) - 1.0).abs() < 1e-9);
    assert_eq!(elevation::speed_milli(0), 1000);
    assert_eq!(elevation::speed_milli(600), 700);
    assert_eq!(elevation::speed_milli(-500), 1100);
    assert!((elevation::sight_mult(2.0) - 1.0).abs() < 1e-9);
    assert!((elevation::sight_mult(20.0) - 1.3).abs() < 1e-9);
    for k in [
        DamageKind::Arty,
        DamageKind::Rocket,
        DamageKind::Bomb,
        DamageKind::Sam,
        DamageKind::Kamikaze,
    ] {
        assert!(!elevation::direct_fire(k));
    }
}

#[test]
fn the_maps_have_walkable_high_ground() {
    let g = game();
    let top = summit(&g);
    let foot = below(&g, top, 16.0);
    assert!(
        h(&g, top) - h(&g, foot) > 3.5,
        "summit {} foot {}",
        h(&g, top),
        h(&g, foot)
    );
    // The rotated copy of the hill on the other side is the same height.
    let mirror = (-top.0, -top.1);
    assert!((h(&g, mirror) - h(&g, top)).abs() < 0.01);
    assert!(walkable(&g, mirror));
}

#[test]
fn firing_down_hits_harder_than_firing_up() {
    let mut g = game();
    let top = summit(&g);
    let foot = below(&g, top, 14.0);
    let a = spawn(&mut g, 0, "c_abrams", top);
    let b = spawn(&mut g, 1, "m_t90", foot);
    let (down, _) = first_hit(&mut g, a, b);

    let mut g = game();
    let a = spawn(&mut g, 0, "c_abrams", foot);
    let b = spawn(&mut g, 1, "m_t90", top);
    let (up, _) = first_hit(&mut g, a, b);

    eprintln!("downhill {down} uphill {up}");
    assert!(down > up, "downhill {down} uphill {up}");
    // About +-12-15% each way: the high side does roughly a third more.
    assert!(
        f64::from(down) / f64::from(up) > 1.2,
        "downhill {down} uphill {up}"
    );
    assert!(
        f64::from(down) / f64::from(up) < 1.4,
        "downhill {down} uphill {up}"
    );
}

#[test]
fn high_ground_outranges_the_plain() {
    let mut g = game();
    let top = summit(&g);
    // Just past the Abrams' 22-unit range, inside its range from the hill.
    let foot = below(&g, top, 23.0);
    let a = spawn(&mut g, 0, "c_abrams", top);
    let b = spawn(&mut g, 1, "m_t90", foot);
    let dh = h(&g, top) - h(&g, foot);
    assert!(23.0 < 22.0 * elevation::range_mult(dh), "dh {dh}");
    let (_, moved) = first_hit(&mut g, a, b);
    assert!(!moved, "the hill top should reach the plain without moving");

    let mut g = game();
    let a = spawn(&mut g, 0, "c_abrams", foot);
    let b = spawn(&mut g, 1, "m_t90", top);
    let (_, moved) = first_hit(&mut g, a, b);
    assert!(moved, "from below it has to close in");
}

#[test]
fn a_hill_between_blocks_direct_fire_but_not_artillery() {
    let mut g = game();
    let top = summit(&g);
    // Two feet of the hill on opposite sides, in tank range of each other.
    let mut pair = None;
    for k in 0..36 {
        let a = f64::from(k) * std::f64::consts::TAU / 36.0;
        let p = |r: f64| {
            (
                top.0 + (a.cos() * r * 1000.0) as i32,
                top.1 + (a.sin() * r * 1000.0) as i32,
            )
        };
        let (p1, p2) = (p(10.5), p(-10.5));
        let drop = h(&g, top) - h(&g, p1).max(h(&g, p2));
        if walkable(&g, p1) && walkable(&g, p2) && pair.is_none_or(|(_, _, d)| drop > d) {
            pair = Some((p1, p2, drop));
        }
    }
    let (p1, p2, drop) = pair.expect("two points across the hill");
    assert!(drop > 2.5, "drop {drop}");
    let a = spawn(&mut g, 0, "c_abrams", p1);
    let b = spawn(&mut g, 1, "m_t90", p2);
    let arty = spawn(&mut g, 0, "c_paladin", p1);
    let t = g.terrain.as_ref();
    assert!(!elevation::clear_shot(t, &g.entities[&a], &g.entities[&b]));
    assert!(elevation::clear_shot(
        t,
        &g.entities[&arty],
        &g.entities[&b]
    ));
    // Ordered to attack, the tank works round the crest before it fires.
    let (_, moved) = first_hit(&mut g, a, b);
    assert!(moved);
}

#[test]
fn climbing_is_slower_than_driving_on_the_flat() {
    let run = |from: (i32, i32), to: (i32, i32)| {
        let mut g = game();
        let a = spawn(&mut g, 0, "c_abrams", from);
        g.command(
            0,
            Command::Move {
                ids: vec![a],
                x: to.0,
                z: to.1,
            },
        )
        .unwrap();
        // One second: short of the foot either way, so neither run arrives.
        for _ in 0..30 {
            g.step();
        }
        let e = &g.entities[&a];
        (((e.x - from.0) as f64).powi(2) + ((e.z - from.1) as f64).powi(2)).sqrt()
    };
    let g = game();
    let top = summit(&g);
    let foot = below(&g, top, 16.0);
    let up = run(foot, top);
    let down = run(top, foot);
    assert!(up < down * 0.9, "up {up} down {down}");
}
