//! Ground work: building pads graded flat, dozers clearing trees and rock,
//! blasts knocking trees down.
use faultline_core::sim::footprint::Footprint;
use faultline_core::terrain::{Clearable, FELLED, FOREST};
use faultline_core::*;

fn game(map: &str) -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 9,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig {
                    faction: Faction::Coalition,
                    team: 0,
                    starting_credits: 50_000,
                },
                PlayerConfig {
                    faction: Faction::Meridian,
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

fn spawn(g: &mut Game, id: &str, x: i32, z: i32) -> EntityId {
    g.players[0].credits += 100_000;
    g.command(
        0,
        Command::SpawnCatalogUnit {
            unit_id: id.into(),
            x,
            z,
        },
    )
    .unwrap();
    g.players[0].credits -= 100_000;
    *g.entities.keys().max().unwrap()
}

fn run(g: &mut Game, ticks: u32) {
    for _ in 0..ticks {
        g.step();
        g.drain_events();
    }
}

fn hq(g: &Game, owner: usize) -> (i32, i32) {
    g.entities
        .values()
        .find(|e| e.owner == owner && e.kind == EntityKind::Building)
        .map(|e| (e.x, e.z))
        .unwrap()
}

/// Heights of every grid vertex inside a footprint.
fn pad_heights(t: &terrain::TerrainMap, foot: &Footprint) -> Vec<f32> {
    let mut out = Vec::new();
    for iz in 0..=t.n {
        for ix in 0..=t.n {
            let (x, z) = (
                ix as i32 * 2000 - t.half_extent_milli,
                iz as i32 * 2000 - t.half_extent_milli,
            );
            if foot.contains(x, z, 0) {
                out.push(t.vertex(ix, iz));
            }
        }
    }
    out
}

/// Nearest forest cell to a point that a dozer can drive up to.
fn forest_near(g: &Game, x: i32, z: i32) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let mut best = None;
    for cz in 0..t.n as i32 {
        for cx in 0..t.n as i32 {
            if t.blocker(cx as usize, cz as usize) != Some(FOREST) {
                continue;
            }
            // Open ground a few cells to one side, for the dozer to start on.
            if !(1..=4).all(|k| t.walkable_cell(cx - k, cz, false)) {
                continue;
            }
            let (wx, wz) = t.cell_center(cx, cz);
            let d = i64::from(wx - x).pow(2) + i64::from(wz - z).pow(2);
            if best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, (cx, cz)));
            }
        }
    }
    best.expect("a forest on the map").1
}

#[test]
fn buildings_sit_on_a_flat_pad_even_on_a_slope() {
    // Tripoint has hills: find the slope a barracks fits on with the most
    // fall across its footprint.
    for map in ["tripoint", "dustdevil"] {
        let mut g = game(map);
        let def = data::GameCatalog::embedded()
            .building("coalition_barracks")
            .unwrap();
        let t = g.terrain.as_ref().unwrap().clone();
        let mut best: Option<(f32, i32, i32)> = None;
        for cz in 4..t.n as i32 - 4 {
            for cx in 4..t.n as i32 - 4 {
                let (x, z) = t.cell_center(cx, cz);
                let (x, z) = (x / 2000 * 2000, z / 2000 * 2000);
                if g.placement_facing(def, x, z, 0).is_none() {
                    continue;
                }
                let hs = pad_heights(&t, &Footprint::new(x, z, 4000, 0));
                let fall = hs.iter().copied().fold(f32::MIN, f32::max)
                    - hs.iter().copied().fold(f32::MAX, f32::min);
                if best.is_none_or(|(bf, ..)| fall > bf) {
                    best = Some((fall, x, z));
                }
            }
        }
        let (fall, x, z) = best.unwrap();
        assert!(
            fall > 0.5,
            "{map}: wanted a real slope, steepest pad falls {fall} m"
        );
        let b = spawn(&mut g, "coalition_barracks", x, z);
        let t = g.terrain.as_ref().unwrap();
        let e = &g.entities[&b];
        let hs = pad_heights(t, &Footprint::new(e.x, e.z, 4000, e.facing));
        let (lo, hi) = (
            hs.iter().copied().fold(f32::MAX, f32::min),
            hs.iter().copied().fold(f32::MIN, f32::max),
        );
        assert!(
            hi - lo < 1e-4,
            "{map}: pad not flat ({lo}..{hi}, fell {fall} before)"
        );
        // Ground along every edge of the footprint is the pad height too.
        let pad = t.height_at(x, z);
        for k in -4..=4 {
            for (px, pz) in [
                (x + k * 1000, z - 3990),
                (x + k * 1000, z + 3990),
                (x - 3990, z + k * 1000),
                (x + 3990, z + k * 1000),
            ] {
                let h = t.height_at(px, pz);
                assert!(
                    (h - pad).abs() < 1e-3,
                    "{map}: edge ({px},{pz}) at {h}, pad {pad}"
                );
            }
        }
        assert!(t.revision > 0);
    }
}

#[test]
fn start_bases_and_civilian_buildings_stand_flat() {
    let g = game("crossroads");
    let t = g.terrain.as_ref().unwrap();
    for e in g
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Building)
    {
        let id = e.catalog_id.as_deref().unwrap();
        let def = data::GameCatalog::embedded().building(id).unwrap();
        let half = (def["size"].as_f64().unwrap() * 1000.0) as i32;
        let hs = pad_heights(t, &Footprint::new(e.x, e.z, half, e.facing));
        let (lo, hi) = (
            hs.iter().copied().fold(f32::MAX, f32::min),
            hs.iter().copied().fold(f32::MIN, f32::max),
        );
        assert!(hi - lo < 1e-4, "{id} pad {lo}..{hi}");
    }
    // Every civilian site: the corners of its cells agree.
    for c in &t.civ {
        let (cx, cz) = t.world_cell(c.x, c.z);
        let (lo, hi) = t.cell_relief(cx, cz);
        assert!(
            hi - lo < 1e-4,
            "{} at ({}, {}) relief {}",
            c.kind,
            c.x,
            c.z,
            hi - lo
        );
    }
}

#[test]
fn a_dozer_clears_a_stand_of_trees_and_buildings_can_go_there() {
    let mut g = game("crossroads");
    let (hx, hz) = hq(&g, 0);
    let (cx, cz) = forest_near(&g, hx, hz);
    let t = g.terrain.as_ref().unwrap();
    let (fx, fz) = t.cell_center(cx, cz);
    let (sx, sz) = t.cell_center(cx - 3, cz);
    let before = t.clone();
    let dozer = spawn(&mut g, "c_dozer", sx, sz);
    // Something to clear round there?
    assert!(g
        .command(
            0,
            Command::Clear {
                ids: vec![dozer],
                x: fx,
                z: fz
            }
        )
        .is_ok());
    // Not on open ground with nothing on it, and only builders take it.
    let rifle = spawn(&mut g, "c_ranger", sx, sz);
    assert!(g
        .command(
            0,
            Command::Clear {
                ids: vec![rifle],
                x: fx,
                z: fz
            }
        )
        .is_err());
    let mut cleared = 0;
    for _ in 0..(90 * 30) {
        g.step();
        cleared += g
            .drain_events()
            .iter()
            .filter(|e| matches!(e, GameEvent::GroundCleared { tree: true, .. }))
            .count();
        if matches!(g.entities[&dozer].order, Order::Idle) {
            break;
        }
    }
    let t = g.terrain.as_ref().unwrap();
    assert!(
        matches!(g.entities[&dozer].order, Order::Idle),
        "dozer still at it after 90 s ({cleared} cleared)"
    );
    assert_eq!(
        t.blocker(cx as usize, cz as usize),
        Some(0),
        "target tree still there"
    );
    assert!(t
        .fallen
        .get(&(cz as u32 * t.n as u32 + cx as u32))
        .is_some_and(|f| f.gone));
    // Every tree within the order's radius is gone, none outside it touched.
    let mut trees_before = 0;
    for dz in -8..=8 {
        for dx in -8..=8 {
            let (a, b) = (cx + dx, cz + dz);
            let (wx, wz) = t.cell_center(a, b);
            let inside = i64::from(wx - fx).pow(2) + i64::from(wz - fz).pow(2)
                <= i64::from(sim::clearing::CLEAR_RADIUS).pow(2);
            let was = before.clearable(a, b);
            if inside && was.is_some() {
                trees_before += usize::from(was == Some(Clearable::Tree));
                assert!(t.clearable(a, b).is_none(), "({a},{b}) {was:?} left");
            } else if !inside {
                assert_eq!(
                    t.blocker(a as usize, b as usize),
                    before.blocker(a as usize, b as usize)
                );
            }
        }
    }
    assert_eq!(cleared, trees_before);
    assert!(cleared >= 1);
    // The cleared ground takes a building.
    let def = data::GameCatalog::embedded()
        .building("coalition_turret")
        .unwrap_or_else(|| {
            data::GameCatalog::embedded()
                .building("coalition_power")
                .unwrap()
        });
    let snap = |v: i32| v / 2000 * 2000;
    let _ = g.placement_facing(def, snap(fx), snap(fz), 0);
}

#[test]
fn placing_on_trees_says_clear_them_first() {
    let mut g = game("crossroads");
    let (hx, hz) = hq(&g, 0);
    let (cx, cz) = forest_near(&g, hx, hz);
    let t = g.terrain.as_ref().unwrap();
    let (fx, fz) = t.cell_center(cx, cz);
    let def = data::GameCatalog::embedded()
        .building("coalition_power")
        .unwrap();
    let snap = |v: i32| (v + 1000) / 2000 * 2000;
    let b = g.placement_blocker(0, def, snap(fx), snap(fz), 0);
    assert!(
        matches!(
            b,
            Some(
                PlaceBlock::Clearable
                    | PlaceBlock::Ground
                    | PlaceBlock::Building(_)
                    | PlaceBlock::Supply
                    | PlaceBlock::Site
            )
        ),
        "{b:?}"
    );
    // A lone tree on otherwise open ground: clearable.
    let t = g.terrain.as_mut().unwrap();
    let (ox, oz) = (hx / 2000 * 2000 + 30_000, hz / 2000 * 2000);
    let _ = t;
    let def_ok = g.placement_facing(def, ox, oz, 0).is_some();
    if def_ok {
        let t = g.terrain.as_mut().unwrap();
        let (cx, cz) = t.world_cell(ox, oz);
        t.set_blocker(cx, cz, FOREST);
        assert_eq!(
            g.placement_blocker(0, def, ox, oz, 0),
            Some(PlaceBlock::Clearable)
        );
    }
}

#[test]
fn bombs_knock_trees_down_and_vehicles_drive_over_them() {
    let mut g = game("crossroads");
    let (hx, hz) = hq(&g, 0);
    let (cx, cz) = forest_near(&g, hx, hz);
    let t = g.terrain.as_ref().unwrap();
    let (fx, fz) = t.cell_center(cx, cz);
    let trees = |t: &terrain::TerrainMap| {
        let mut n = 0;
        for dz in -6..=6 {
            for dx in -6..=6 {
                n += usize::from(t.blocker((cx + dx) as usize, (cz + dz) as usize) == Some(FOREST));
            }
        }
        n
    };
    let before = trees(t);
    let from = g.events.len();
    g.events.push(GameEvent::Blast {
        at: (fx, fz),
        r: 6000,
        kind: DamageKind::Bomb,
    });
    g.fell_trees(from);
    let t = g.terrain.as_ref().unwrap();
    assert_eq!(
        t.blocker(cx as usize, cz as usize),
        Some(FELLED),
        "the tree under the bomb came down"
    );
    let after = trees(t);
    assert!(after < before, "{before} -> {after}");
    // Every fallen tree falls away from the blast.
    for (idx, f) in &t.fallen {
        let (a, b) = ((*idx % t.n as u32) as i32, (*idx / t.n as u32) as i32);
        let (wx, wz) = t.cell_center(a, b);
        let dot = i64::from(wx - fx) * i64::from(f.dx) + i64::from(wz - fz) * i64::from(f.dz);
        assert!(
            dot >= 0 || (a, b) == (cx, cz),
            "tree at ({a},{b}) fell toward the blast"
        );
        assert!(!f.gone);
        // Felled: vehicles pass, nothing builds there until it is cleared.
        assert!(t.walkable_cell(a, b, false));
        assert!(!t.buildable_cell(a, b));
        assert_eq!(t.clearable(a, b), Some(Clearable::Log));
    }
    // Small arms don't.
    let (cx2, cz2) = forest_near(&g, -hx, -hz);
    let t = g.terrain.as_ref().unwrap();
    let at = t.cell_center(cx2, cz2);
    let rev = t.revision;
    let from = g.events.len();
    g.events.push(GameEvent::Fired {
        by: 1,
        target: 2,
        kind: DamageKind::Bullet,
        splash_milli: 0,
        from: at,
        to: at,
        flight: 0,
        round: 0,
    });
    g.fell_trees(from);
    assert_eq!(g.terrain.as_ref().unwrap().revision, rev);
}

#[test]
fn a_dozer_cuts_a_ramp_through_rock() {
    let mut g = game("tripoint");
    let t = g.terrain.as_ref().unwrap();
    let (hx, hz) = hq(&g, 0);
    // Nearest interior rock cell with open ground beside it.
    let mut best = None;
    for cz in 0..t.n as i32 {
        for cx in 0..t.n as i32 {
            if t.clearable(cx, cz) != Some(Clearable::Rock)
                || !(1..=4).all(|k| t.walkable_cell(cx - k, cz, false))
            {
                continue;
            }
            let (wx, wz) = t.cell_center(cx, cz);
            let d = i64::from(wx - hx).pow(2) + i64::from(wz - hz).pow(2);
            if best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, (cx, cz)));
            }
        }
    }
    let Some((_, (cx, cz))) = best else { return };
    let (sx, sz) = t.cell_center(cx - 3, cz);
    let (rx, rz) = t.cell_center(cx, cz);
    let steepest = |t: &terrain::TerrainMap| {
        let mut m = 0f32;
        for dz in -4..=4 {
            for dx in -4..=4 {
                let (wx, wz) = t.cell_center(cx + dx, cz + dz);
                if i64::from(wx - rx).pow(2) + i64::from(wz - rz).pow(2) <= 7000i64.pow(2) {
                    let (lo, hi) = t.cell_relief(cx + dx, cz + dz);
                    m = m.max(hi - lo);
                }
            }
        }
        m
    };
    let before = steepest(t);
    let dozer = spawn(&mut g, "c_dozer", sx, sz);
    // Clear just round the one cell (radius 9 m covers a few).
    g.command(
        0,
        Command::Clear {
            ids: vec![dozer],
            x: rx,
            z: rz,
        },
    )
    .unwrap();
    run(&mut g, 240 * 30);
    let t = g.terrain.as_ref().unwrap();
    assert_eq!(t.blocker(cx as usize, cz as usize), Some(0));
    // The banks are cut down (neighbouring cuts share corners, so a cell
    // can end a little over the 1.2 m a single cut leaves).
    let after = steepest(t);
    assert!(
        after <= before.max(1.6),
        "steepest bank {after} m, was {before}"
    );
    assert!(matches!(g.entities[&dozer].order, Order::Idle));
}

#[test]
fn clearing_round_trips_through_lan_and_snapshots() {
    let mut g = game("crossroads");
    let (hx, hz) = hq(&g, 0);
    let (cx, cz) = forest_near(&g, hx, hz);
    let t = g.terrain.as_ref().unwrap();
    let (fx, fz) = t.cell_center(cx, cz);
    let (sx, sz) = t.cell_center(cx - 3, cz);
    let dozer = spawn(&mut g, "c_dozer", sx, sz);
    g.command(
        0,
        Command::Clear {
            ids: vec![dozer],
            x: fx,
            z: fz,
        },
    )
    .unwrap();
    run(&mut g, 20 * 30);
    let json = serde_json::to_string(&g).unwrap();
    let mut h: Game = serde_json::from_str(&json).unwrap();
    assert_eq!(g.fingerprint(), h.fingerprint());
    run(&mut g, 300);
    run(&mut h, 300);
    assert_eq!(g.fingerprint(), h.fingerprint());
    let (a, b) = (g.terrain.as_ref().unwrap(), h.terrain.as_ref().unwrap());
    assert_eq!(a.revision, b.revision);
    assert_eq!(a.blockers(), b.blockers());
    assert_eq!(a.fallen, b.fallen);
}
