//! Falkenjoch: the high plateau, its choke points and the sites on it.
use faultline_core::*;

fn game(factions: &[Faction]) -> Game {
    let players = factions.iter().enumerate().map(|(i, f)| PlayerConfig { faction: *f, team: i as u8, starting_credits: 5000 }).collect();
    let mut g = Game::new_on_map(Config { seed: 7, half_extent_milli: 1, players }, "falkenjoch").expect("map loads");
    g.set_fog(false);
    g
}

fn site(g: &Game, k: ObjectiveKind) -> Objective {
    g.objectives.iter().find(|o| o.kind == k).unwrap_or_else(|| panic!("no {k:?}")).clone()
}

fn spawn(g: &mut Game, owner: usize, id: &str, x: i32, z: i32) -> EntityId {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(x, z);
    let (cx, cz) = t.nearest_walkable(cx, cz, false, 12).expect("room to stand");
    let (x, z) = t.cell_center(cx, cz);
    g.players[owner].credits += 100_000;
    g.command(owner, Command::SpawnCatalogUnit { unit_id: id.into(), x, z }).unwrap();
    *g.entities.keys().max().unwrap()
}

/// Rifles walk up and take it, as a player would order them to.
fn take(g: &mut Game, owner: usize, rifle: &str, k: ObjectiveKind) -> Vec<EntityId> {
    let o = site(g, k);
    let ids: Vec<EntityId> = (0..4).map(|i| spawn(g, owner, rifle, o.x - 6000 + i * 4000, o.z + 14_000)).collect();
    g.command(owner, Command::Capture { ids: ids.clone(), objective: o.id }).unwrap();
    for _ in 0..30 * 60 {
        g.step();
        if g.objectives.iter().any(|q| q.id == o.id && q.owner == Some(owner)) {
            return ids;
        }
    }
    panic!("{k:?} was not taken in a minute");
}

fn count(g: &Game, owner: usize) -> usize {
    g.entities.values().filter(|e| e.owner == owner && e.kind == EntityKind::Unit).count()
}

/// Cells that can be walked to from `from`, with the discs in `shut` closed.
/// Everything in the metres of the map.
fn flood(g: &Game, from: (i32, i32), shut: &[(i32, i32, i32)]) -> Vec<bool> {
    let t = g.terrain.as_ref().unwrap();
    let n = t.n as i32;
    let open = |x: i32, z: i32| {
        let (mx, mz) = (x * 2 - n, z * 2 - n);
        t.walkable_cell(x, z, true) && !shut.iter().any(|s| (mx - s.0).pow(2) + (mz - s.1).pow(2) < s.2 * s.2)
    };
    let mut seen = vec![false; (n * n) as usize];
    let mut todo = vec![((from.0 + n) / 2, (from.1 + n) / 2)];
    assert!(open(todo[0].0, todo[0].1), "{from:?} is shut");
    while let Some((x, z)) = todo.pop() {
        if !open(x, z) || std::mem::replace(&mut seen[(z * n + x) as usize], true) {
            continue;
        }
        todo.extend([(x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)]);
    }
    seen
}

/// Sketch pixels to metres, as in src/heights/falkenjoch.js.
fn px(x: i32, y: i32) -> (i32, i32) {
    ((x - 256) * 3 / 2, (y - 256) * 3 / 2)
}

const PLATEAU: (i32, i32) = (214, 224);

#[test]
fn the_plateau_has_four_ways_up_and_no_fifth() {
    let g = game(&[Faction::Coalition, Faction::Russia]);
    let n = g.terrain.as_ref().unwrap().n as i32;
    let up = px(PLATEAU.0, PLATEAU.1);
    let has = |seen: &[bool], p: (i32, i32)| seen[((p.1 + n) / 2 * n + (p.0 + n) / 2) as usize];
    let starts: Vec<(i32, i32)> = [(285, 78), (408, 232), (428, 428), (222, 424), (68, 290)].map(|(x, y)| px(x, y)).to_vec();
    let ramps = [(133, 120), (41, 155), (283, 230), (225, 298)].map(|(x, y)| (px(x, y).0, px(x, y).1, 24));
    for k in 0..ramps.len() {
        // Any one ramp will do.
        let shut: Vec<_> = ramps.iter().enumerate().filter(|(i, _)| *i != k).map(|(_, r)| *r).collect();
        let seen = flood(&g, up, &shut);
        assert!(starts.iter().all(|s| has(&seen, *s)), "ramp {k} does not lead down to every start");
    }
    let seen = flood(&g, up, &ramps);
    assert!(starts.iter().all(|s| !has(&seen, *s)), "there is a way up besides the ramps");
    // Round the massif from valley to valley, well clear of everybody else's base.
    for (i, a) in starts.iter().enumerate() {
        for (j, b) in starts.iter().enumerate().skip(i + 1) {
            let others = starts.iter().enumerate().filter(|(k, _)| *k != i && *k != j).map(|(_, s)| (s.0, s.1, 80));
            assert!(has(&flood(&g, *a, &ramps.iter().copied().chain(others).collect::<Vec<_>>()), *b), "no way from {i} to {j}");
        }
    }
}

#[test]
fn rivers_are_crossed_at_the_gaps_and_the_bridge_only() {
    let g = game(&[Faction::Coalition, Faction::Russia]);
    let n = g.terrain.as_ref().unwrap().n as i32;
    let has = |seen: &[bool], p: (i32, i32)| seen[((p.1 + n) / 2 * n + (p.0 + n) / 2) as usize];
    let [north, east, south_east, south, west] = [(285, 78), (408, 232), (428, 428), (222, 424), (68, 290)].map(|(x, y)| px(x, y));
    let gaps = [(172, 70), (332, 236), (476, 330), (334, 466), (234, 345), (36, 198), (345, 331)].map(|(x, y)| (px(x, y).0, px(x, y).1, 45));
    let seen = flood(&g, north, &gaps);
    assert!(has(&seen, east) && !has(&seen, south_east) && !has(&seen, south) && !has(&seen, west));
    let seen = flood(&g, south, &gaps);
    assert!(has(&seen, west) && !has(&seen, south_east));
    // And with them open everybody can reach everybody.
    let seen = flood(&g, north, &[]);
    assert!([east, south_east, south, west, px(PLATEAU.0, PLATEAU.1)].iter().all(|p| has(&seen, *p)));
}

#[test]
fn a_held_airfield_and_tank_works_deliver() {
    for (f, rifle) in [(Faction::Coalition, "c_ranger"), (Faction::Uk, "b_rifle"), (Faction::Ashfall, "a_militia")] {
        let mut g = game(&[f, Faction::Meridian]);
        take(&mut g, 0, rifle, ObjectiveKind::Airhead);
        take(&mut g, 0, rifle, ObjectiveKind::Armsworks);
        assert!(site(&g, ObjectiveKind::Airhead).delivery_in().is_some_and(|s| s <= 25));
        let before = count(&g, 0);
        let (mut flights, mut tanks) = (0, 0);
        for _ in 0..30 * 215 {
            g.step();
            for e in g.drain_events() {
                match e {
                    GameEvent::Airlanding { owner: 0, .. } => flights += 1,
                    GameEvent::RolledOut { owner: 0, .. } => tanks += 1,
                    _ => {}
                }
            }
        }
        assert_eq!((flights, tanks), (3, 2), "{f:?}");
        // Two flights of six, a third with a vehicle, two tanks.
        assert_eq!(count(&g, 0) - before, 6 + 6 + 7 + 2, "{f:?}");
        assert_eq!(count(&g, 1), count(&game(&[f, Faction::Meridian]), 1));
    }
}

#[test]
fn a_fortress_gun_serves_whoever_captured_it_last() {
    let mut g = game(&[Faction::Coalition, Faction::Russia]);
    assert!(site(&g, ObjectiveKind::Battery).gun.is_none());
    let first = take(&mut g, 0, "c_ranger", ObjectiveKind::Battery);
    g.step();
    let o = site(&g, ObjectiveKind::Battery);
    let gun = o.gun.expect("a gun once held");
    assert_eq!(g.entities[&gun].owner, 0);
    assert_eq!(g.battery_of(gun).map(|b| b.id), Some(o.id));
    // It opens up on an enemy fifty metres off.
    let foe = spawn(&mut g, 1, "r_t72", o.x + 45_000, o.z);
    let full = g.entities[&foe].hp;
    for _ in 0..30 * 40 {
        g.step();
    }
    assert!(g.entities.get(&foe).is_none_or(|e| e.hp < full), "the gun never hit anything");
    // The other side's rifles take it with the gun still on it.
    for id in first {
        g.entities.remove(&id);
    }
    take(&mut g, 1, "r_motor", ObjectiveKind::Battery);
    g.step();
    assert_eq!(site(&g, ObjectiveKind::Battery).gun, Some(gun));
    assert_eq!(g.entities[&gun].owner, 1);
    // Knocked out, it belongs to nobody, and can be manned again.
    g.entities.remove(&gun);
    g.step();
    let o = site(&g, ObjectiveKind::Battery);
    assert_eq!((o.owner, o.gun), (None, None));
    take(&mut g, 0, "c_ranger", ObjectiveKind::Battery);
}

#[test]
fn the_hospital_heals_only_its_holders_side() {
    let mut g = game(&[Faction::Coalition, Faction::Russia]);
    let mine = take(&mut g, 0, "c_ranger", ObjectiveKind::Hospital)[0];
    let o = site(&g, ObjectiveKind::Hospital);
    let far = spawn(&mut g, 0, "c_ranger", o.x + 80_000, o.z);
    for id in [mine, far] {
        g.entities.get_mut(&id).unwrap().hp = 10;
    }
    for _ in 0..30 * 20 {
        g.step();
    }
    assert!(g.entities[&mine].hp > 30, "{}", g.entities[&mine].hp);
    assert_eq!(g.entities[&far].hp, 10);
}

#[test]
fn the_bank_pays_and_the_state_survives_a_snapshot() {
    let mut g = game(&[Faction::Coalition, Faction::Russia]);
    take(&mut g, 0, "c_ranger", ObjectiveKind::Bank);
    let before = g.players[0].credits;
    for _ in 0..30 * 20 {
        g.step();
    }
    assert!(g.players[0].credits - before >= 1500, "{}", g.players[0].credits - before);
    take(&mut g, 0, "c_ranger", ObjectiveKind::Battery);
    take(&mut g, 0, "c_ranger", ObjectiveKind::Airhead);
    let mut back: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    for _ in 0..30 * 40 {
        g.step();
        back.step();
    }
    assert_eq!(g.fingerprint(), back.fingerprint());
}

/// A Fortress Gun and a house somebody holds are buildings like any other:
/// every nation's builder mends them.
#[test]
fn every_nations_builder_mends_a_held_gun_and_a_held_house() {
    let sides = [
        (Faction::Coalition, "c_dozer", "c_ranger"),
        (Faction::Meridian, "m_dozer", "m_conscript"),
        (Faction::Ashfall, "a_worker", "a_militia"),
        (Faction::Uk, "b_terrier", "b_rifle"),
        (Faction::Russia, "r_imr", "r_motor"),
        (Faction::Korea, "k_worker", "k_rifle"),
    ];
    for (f, builder, rifle) in sides {
        let mut g = game(&[f, if f == Faction::Russia { Faction::Uk } else { Faction::Russia }]);
        let o = site(&g, ObjectiveKind::Battery);
        g.objectives.iter_mut().find(|q| q.id == o.id).unwrap().owner = Some(0);
        g.step();
        let gun = site(&g, ObjectiveKind::Battery).gun.expect("the site has its gun");
        let (house, x, z) = g.civ.iter().filter_map(|s| s.vacant.as_ref()).map(|v| (v.id, v.x, v.z)).min_by_key(|v| (v.1 - g.starts[0].0).abs() + (v.2 - g.starts[0].1).abs()).expect("a house");
        let man = spawn(&mut g, 0, rifle, x + 9000, z);
        g.command(0, Command::Enter { ids: vec![man], target: house }).unwrap();
        for _ in 0..30 * 40 {
            g.step();
        }
        assert_eq!(g.entities.get(&house).map(|h| h.owner), Some(0), "{f:?} never got into the house");
        for b in [gun, house] {
            let e = g.entities.get_mut(&b).unwrap();
            e.hp = e.spec.hp / 2;
            let (x, z, full) = (e.x, e.z, e.spec.hp);
            let by = spawn(&mut g, 0, builder, x, z + 16_000);
            g.command(0, Command::Work { builders: vec![by], building: b }).unwrap();
            for _ in 0..30 * 90 {
                g.step();
            }
            assert_eq!(g.entities[&b].hp, full, "{builder} on {:?}", g.entities[&b].catalog_id);
        }
    }
}
