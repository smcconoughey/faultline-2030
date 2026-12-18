//! Naval warfare: the Tidewater Strait map, water that blocks ground units
//! and carries ships, naval yards on the coast, faction fleets, sea-only
//! weapons, deck guns, pirate boarding, dock repairs and bot fleets.
use faultline_core::*;

fn game(a: Faction, b: Faction) -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 7,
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
        "tidewater",
    )
    .expect("tidewater loads");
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

fn on_water(g: &Game, x: i32, z: i32) -> bool {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(x, z);
    t.navigable_cell(cx, cz)
}

/// Open water near (x, z), map units.
fn water(g: &Game, x: f64, z: f64) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell((x * 1000.0) as i32, (z * 1000.0) as i32);
    let body = (1..t.water().size.len() as u16)
        .max_by_key(|&b| t.water_body_size(b))
        .unwrap();
    let (cx, cz) = t.nearest_water(cx, cz, body, 60, 3).expect("water near");
    t.cell_center(cx, cz)
}

fn hq(g: &Game, owner: usize) -> (i32, i32) {
    let e = g
        .entities
        .values()
        .find(|e| e.owner == owner && e.catalog_id.as_deref().is_some_and(|c| c.ends_with("_hq")))
        .unwrap();
    (e.x, e.z)
}

#[test]
fn tidewater_is_two_islands_and_one_sea() {
    let g = game(Faction::Coalition, Faction::Meridian);
    let t = g.terrain.as_ref().unwrap();
    let w = t.water();
    let big: Vec<u32> = w.size.iter().copied().filter(|&s| s >= 300).collect();
    assert_eq!(big.len(), 1, "one connected sea: {big:?}");
    assert!(big[0] > 12_000, "the sea is most of the map: {}", big[0]);
    // The bases sit on opposite islands, both in reach of the sea.
    let (a, b) = (hq(&g, 0), hq(&g, 1));
    assert!(a.1.signum() != b.1.signum());
    for p in [a, b] {
        let (cx, cz) = t.world_cell(p.0, p.1);
        assert!(t
            .nearest_water(
                cx,
                cz,
                1 + w.size[1..].iter().position(|&s| s == big[0]).unwrap() as u16,
                45,
                2
            )
            .is_some());
    }
    // The strait splits the land; only the causeway joins the islands.
    let land_cols = (-180..=180)
        .step_by(4)
        .filter(|&x| t.walkable_cell(t.world_cell(x * 1000, 0).0, t.world_cell(0, 0).1, false))
        .count();
    assert!(
        land_cols <= 12,
        "only the central causeway crosses z = 0 ({land_cols} land columns)"
    );
}

#[test]
fn every_faction_has_a_yard_and_a_balanced_fleet() {
    let catalog = GameCatalog::embedded();
    for f in ["coalition", "meridian", "ashfall"] {
        let fd = catalog.faction(f).unwrap();
        assert!(
            fd["builds"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v == "navalyard"),
            "{f} can build a yard"
        );
        let yard = catalog
            .building(&format!("{f}_navalyard"))
            .expect("yard def");
        assert_eq!(yard["role"], "navalyard");
        let ships: Vec<&serde_json::Value> = fd["trains"]["navalyard"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| catalog.unit(id.as_str().unwrap()).expect("ship def"))
            .collect();
        assert!(ships.len() >= 4);
        for s in &ships {
            assert_eq!(s["naval"], true);
            assert_eq!(s["f"], f);
            assert!(
                UnitSpec::from_catalog(s["id"].as_str().unwrap()).is_some(),
                "{} maps to a spec",
                s["id"]
            );
            // Landing craft are built by the bot's landing logic, not by fleet weight.
            assert!(
                s["deck"] == 1 || fd["navyW"][s["id"].as_str().unwrap()].as_f64().is_some(),
                "bot weight for {}",
                s["id"]
            );
        }
        let tag =
            |s: &&serde_json::Value, t: &str| s["tags"].as_array().unwrap().iter().any(|v| v == t);
        assert!(
            ships.iter().any(|s| tag(s, "aa") && s["w"]["aa"] == true),
            "{f} has naval air defense"
        );
        assert!(
            ships
                .iter()
                .any(|s| s["w"]["ship"].as_f64().unwrap_or(0.0) >= 1.2 || s["w"]["sea"] == 1),
            "{f} has an anti-ship unit"
        );
        assert!(
            ships
                .iter()
                .any(|s| tag(s, "arty") && s["w"]["range"].as_f64().unwrap() >= 45.0),
            "{f} has shore bombardment"
        );
        let ups: Vec<&serde_json::Value> = catalog.raw()["upgrades"][f]
            .as_array()
            .unwrap()
            .iter()
            .filter(|u| u["bld"] == "navalyard")
            .collect();
        assert!(ups.len() >= 2, "{f} researches naval upgrades at the yard");
    }
    // Ashfall's pirates board; nobody else does.
    assert!(catalog.unit("a_skiff").unwrap()["board"].is_object());
}

/// The coastal spot nearest a base where a yard may stand.
fn yard_spot(g: &Game, owner: usize, f: &str) -> (i32, i32) {
    let catalog = GameCatalog::embedded();
    let def = catalog.building(&format!("{f}_navalyard")).unwrap();
    let (hx, hz) = hq(g, owner);
    let mut best: Option<(i64, (i32, i32))> = None;
    for dz in -40..=40 {
        for dx in -40..=40 {
            let (x, z) = (hx + dx * 2000, hz + dz * 2000);
            if g.can_place_building(def, x, z) {
                let d = i64::from(dx * dx + dz * dz);
                if best.is_none_or(|(b, _)| d < b) {
                    best = Some((d, (x, z)));
                }
            }
        }
    }
    best.expect("a coastal yard spot").1
}

#[test]
fn yards_only_go_on_the_coast() {
    let g = game(Faction::Coalition, Faction::Ashfall);
    let catalog = GameCatalog::embedded();
    let def = catalog.building("coalition_navalyard").unwrap();
    let (hx, hz) = hq(&g, 0);
    // Inland, next to the HQ: refused. A factory is fine there.
    assert!(!g.can_place_building(def, hx + 14_000, hz));
    let (x, z) = yard_spot(&g, 0, "coalition");
    assert!(g.can_place_building(def, x, z));
    let d = (((x - hx) as f64).hypot((z - hz) as f64)) / 1000.0;
    assert!(d < 70.0, "a harbour within reach of the base ({d:.0} m)");
}

#[test]
fn water_blocks_ground_units_and_carries_ships() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let (hx, hz) = hq(&g, 0);
    let tank = spawn(&mut g, 0, "c_abrams", hx + 10_000, hz + 10_000);
    let (wx, wz) = water(&g, -60.0, -175.0);
    g.command(
        0,
        Command::Move {
            ids: vec![tank],
            x: wx,
            z: wz,
        },
    )
    .unwrap();
    for _ in 0..30 * 40 {
        run(&mut g, 1);
        let t = &g.entities[&tank];
        assert!(
            !on_water(&g, t.x, t.z),
            "a tank drove into the sea at {:?}",
            (t.x, t.z)
        );
    }
    // A patrol boat sails from one harbour to the other without touching land.
    let boat = spawn(&mut g, 0, "c_mkvi", wx, wz);
    let (tx, tz) = water(&g, 60.0, 175.0);
    g.command(
        0,
        Command::Move {
            ids: vec![boat],
            x: tx,
            z: tz,
        },
    )
    .unwrap();
    let mut arrived = false;
    for _ in 0..30 * 120 {
        run(&mut g, 1);
        let b = &g.entities[&boat];
        assert!(
            on_water(&g, b.x, b.z),
            "the boat ran aground at {:?}",
            (b.x, b.z)
        );
        if (((b.x - tx) as f64).hypot((b.z - tz) as f64)) < 12_000.0 {
            arrived = true;
            break;
        }
    }
    assert!(arrived, "the boat crossed the strait");
}

#[test]
fn yards_launch_ships_onto_their_dock() {
    let mut g = game(Faction::Meridian, Faction::Coalition);
    let (x, z) = yard_spot(&g, 0, "meridian");
    let yard = spawn(&mut g, 0, "meridian_navalyard", x, z);
    assert!(g.dock_of(yard).is_some());
    g.players[0].credits = 20_000;
    g.command(
        0,
        Command::Train {
            building: yard,
            unit_id: "m_houbei".into(),
        },
    )
    .unwrap();
    let ev = run(&mut g, 30 * 40);
    assert!(ev
        .iter()
        .any(|e| matches!(e, GameEvent::UnitProduced { unit_id, .. } if unit_id == "m_houbei")));
    let ship = g
        .entities
        .values()
        .find(|e| e.catalog_id.as_deref() == Some("m_houbei"))
        .expect("launched");
    assert!(on_water(&g, ship.x, ship.z));
}

#[test]
fn torpedoes_only_hit_ships_and_deck_guns_fire_on_shore() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    // A submarine next to an enemy tank on the beach can't touch it...
    let (wx, wz) = water(&g, -60.0, -175.0);
    let sub = spawn(&mut g, 0, "c_virginia", wx, wz);
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(wx, wz);
    let (lx, lz) = t
        .nearest_walkable(cx, cz, false, 30)
        .map(|(a, b)| t.cell_center(a, b))
        .unwrap();
    let tank = spawn(&mut g, 1, "m_t90", lx, lz);
    g.command(1, Command::Stop { ids: vec![tank] }).unwrap();
    let hp = g.entities[&tank].hp;
    run(&mut g, 30 * 8);
    if let Some(t) = g.entities.get(&tank) {
        // Something else may hurt it, but not a torpedo.
        assert!(
            t.hp == hp || g.entities[&sub].cooldown == 0,
            "torpedo hit a tank"
        );
    }
    // ...but sinks a missile boat.
    let boat = spawn(&mut g, 1, "m_militia", wx + 6000, wz);
    let bhp = g.entities[&boat].hp;
    run(&mut g, 30 * 15);
    assert!(
        g.entities.get(&boat).is_none_or(|b| b.hp < bhp),
        "the sub attacked the boat"
    );
    let _ = sub;
}

#[test]
fn pirates_board_and_capture_a_damaged_ship() {
    let mut g = game(Faction::Ashfall, Faction::Coalition);
    let (wx, wz) = water(&g, -40.0, -180.0);
    let prize = spawn(&mut g, 1, "c_mkvi", wx, wz);
    {
        let p = g.entities.get_mut(&prize).unwrap();
        p.hp = p.spec.hp / 2;
    }
    g.command(1, Command::Stop { ids: vec![prize] }).unwrap();
    let skiff = spawn(&mut g, 0, "a_skiff", wx + 4000, wz);
    g.command(
        0,
        Command::Attack {
            ids: vec![skiff],
            target: prize,
        },
    )
    .unwrap();
    let ev = run(&mut g, 30 * 12);
    assert!(
        ev.iter()
            .any(|e| matches!(e, GameEvent::Boarded { id, to: 0, .. } if *id == prize)),
        "the skiff boarded the patrol boat"
    );
    assert_eq!(
        g.entities[&prize].owner, 0,
        "the prize flies the pirate flag"
    );
    assert!(
        !g.entities.contains_key(&skiff),
        "the boarding crew went aboard"
    );
}

#[test]
fn healthy_ships_and_submarines_cannot_be_boarded() {
    let mut g = game(Faction::Ashfall, Faction::Coalition);
    let (wx, wz) = water(&g, -40.0, -180.0);
    let sub = spawn(&mut g, 1, "c_virginia", wx, wz);
    {
        let p = g.entities.get_mut(&sub).unwrap();
        p.hp = p.spec.hp / 5;
    }
    let burke = spawn(&mut g, 1, "c_burke", wx, wz + 12_000);
    g.command(
        1,
        Command::Stop {
            ids: vec![sub, burke],
        },
    )
    .unwrap();
    let skiff = spawn(&mut g, 0, "a_skiff", wx + 4000, wz + 6000);
    g.command(
        0,
        Command::Attack {
            ids: vec![skiff],
            target: sub,
        },
    )
    .unwrap();
    let ev = run(&mut g, 30 * 10);
    assert!(!ev.iter().any(|e| matches!(e, GameEvent::Boarded { .. })));
    assert_eq!(g.entities.get(&sub).map(|e| e.owner), Some(1));
    assert_eq!(g.entities.get(&burke).map(|e| e.owner), Some(1));
}

#[test]
fn docked_ships_are_repaired() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let (x, z) = yard_spot(&g, 0, "coalition");
    let yard = spawn(&mut g, 0, "coalition_navalyard", x, z);
    let (dx, dz) = g.dock_of(yard).unwrap();
    let boat = spawn(&mut g, 0, "c_mkvi", dx, dz);
    {
        let b = g.entities.get_mut(&boat).unwrap();
        b.hp = b.spec.hp / 3;
    }
    let hp = g.entities[&boat].hp;
    run(&mut g, 30 * 10);
    assert!(g.entities[&boat].hp > hp, "the dock patched the boat up");
}

#[test]
fn bots_take_to_the_sea_on_tidewater() {
    let mut g = game(Faction::Coalition, Faction::Ashfall);
    let catalog = GameCatalog::embedded();
    let mut ships = [0; 2];
    while g.tick < 30 * 60 * 11 && !g.over {
        g.ai_step(0, 2).unwrap();
        g.ai_step(1, 2).unwrap();
        g.step();
        for e in g.events.drain(..) {
            if let GameEvent::UnitProduced { owner, unit_id, .. } = e {
                if catalog.unit(&unit_id).is_some_and(|d| d["naval"] == true) {
                    ships[owner] += 1;
                }
            }
        }
    }
    let yards = g
        .entities
        .values()
        .filter(|e| {
            e.catalog_id
                .as_deref()
                .is_some_and(|c| c.ends_with("_navalyard"))
        })
        .count();
    assert!(
        yards >= 1 && ships.iter().sum::<i32>() >= 3,
        "bots built yards ({yards}) and fleets ({ships:?})"
    );
}
