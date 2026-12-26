//! Carriers that load idle soldiers, set them down under fire and fetch them
//! again by themselves (`Command::AutoTroops`).
use faultline_core::sim::autoload;
use faultline_core::*;

fn game() -> Game {
    let pc = |faction, team| PlayerConfig { faction, team, starting_credits: 0 };
    let players = vec![pc(Faction::Coalition, 0), pc(Faction::Meridian, 1)];
    Game::new_on_map(Config { seed: 3, half_extent_milli: 1, players }, "dustdevil").unwrap()
}

fn put(g: &mut Game, owner: usize, id: &str, x: i32, z: i32) -> EntityId {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(x, z);
    let (cx, cz) = t.nearest_walkable(cx, cz, false, 30).unwrap();
    let (x, z) = t.cell_center(cx, cz);
    g.players[owner].credits += 100_000;
    g.command(owner, Command::SpawnCatalogUnit { unit_id: id.into(), x, z }).unwrap();
    g.players[owner].credits -= 100_000;
    *g.entities.keys().max().unwrap()
}

/// A helicopter with the setting on and four idle soldiers beside it.
fn team(g: &mut Game) -> (EntityId, Vec<EntityId>) {
    let c = put(g, 0, "c_dap", -60_000, 40_000);
    let men = (0..4).map(|i| put(g, 0, "c_delta", -70_000 + i * 2000, 44_000)).collect();
    g.command(0, Command::AutoTroops { ids: vec![c], on: true }).unwrap();
    (c, men)
}

/// Steps until `f` or too long.
fn until(g: &mut Game, secs: u32, f: impl Fn(&Game) -> bool) -> bool {
    for _ in 0..secs * TICKS_PER_SECOND {
        if f(g) {
            return true;
        }
        g.step();
    }
    f(g)
}

fn aboard(g: &Game, c: EntityId) -> usize {
    g.occupants(&g.entities[&c]).len()
}

/// The carrier is hit hard by an enemy who then stands there.
fn hit(g: &mut Game, c: EntityId) -> EntityId {
    let (x, z) = (g.entities[&c].x, g.entities[&c].z);
    let foe = put(g, 1, "m_btr", x + 16_000, z);
    assert!(until(g, 20, |g| g.entities[&c].hp < g.entities[&c].spec.hp * 9 / 10));
    foe
}

#[test]
fn men_are_fetched_set_down_under_fire_and_fetched_again() {
    let mut g = game();
    let (c, men) = team(&mut g);
    assert!(until(&mut g, 20, |g| aboard(g, c) == 4));
    let foe = hit(&mut g, c);
    assert!(until(&mut g, 8, |g| aboard(g, c) == 0));
    assert!(men.iter().any(|m| g.entities[m].order == Order::Attack { target: foe }));
    // In the middle of it the match is saved and read back.
    let mut twin: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
    for id in [c, men[0], men[1], men[2], men[3]] {
        for g in [&mut g, &mut twin] {
            g.entities.get_mut(&id).unwrap().spec.damage = 200;
        }
    }
    let back = |g: &Game| g.entities.get(&c).is_none_or(|_| aboard(g, c) == men.iter().filter(|m| g.entities.contains_key(m)).count());
    assert!(until(&mut g, 60, back));
    assert!(until(&mut twin, 60, back));
    assert!(!g.entities.contains_key(&foe) && aboard(&g, c) > 0);
    assert_eq!(g.fingerprint(), twin.fingerprint());
}

#[test]
fn the_players_orders_stand() {
    let mut g = game();
    let (c, men) = team(&mut g);
    let (x, z) = (g.entities[&men[0]].x, g.entities[&men[0]].z);
    g.command(0, Command::Guard { ids: vec![men[0]], x, z, radius: 10_000 }).unwrap();
    g.command(0, Command::Stop { ids: vec![men[1]] }).unwrap();
    let clicks = g.players[0].orders;
    assert!(until(&mut g, 20, |g| aboard(g, c) == 2));
    until(&mut g, 20, |_| false);
    assert_eq!(aboard(&g, c), 2, "one holds a place, one was told to stop");
    assert_eq!(g.players[0].orders, clicks, "what it does by itself is nobody's click");
    // Put out by hand they stay out.
    g.command(0, Command::Unload { carrier: c, one: None }).unwrap();
    until(&mut g, 30, |_| false);
    assert_eq!(aboard(&g, c), 0);
    // Called off on the way.
    g.command(0, Command::Move { ids: men[1..].to_vec(), x, z }).unwrap();
    assert!(until(&mut g, 40, |g| men.iter().any(|m| g.entities[m].order == Order::Enter { target: c })));
    g.command(0, Command::Move { ids: vec![c], x: x + 60_000, z }).unwrap();
    g.step();
    assert!(men.iter().all(|m| g.entities[m].order != Order::Enter { target: c }));
    assert_eq!(g.entities[&c].order, Order::Move { x: x + 60_000, z });
}

#[test]
fn new_ones_take_the_setting_and_old_ones_keep_theirs() {
    let mut g = game();
    let old = put(&mut g, 0, "c_dap", -60_000, 60_000);
    let (c, _) = team(&mut g);
    let new = put(&mut g, 0, "c_dap", -60_000, 20_000);
    let other = put(&mut g, 0, "c_humvee", -50_000, 20_000);
    until(&mut g, 2, |_| false);
    let on = |g: &Game, id| autoload::is_on(&g.entities[&id]);
    assert_eq!([on(&g, old), on(&g, c), on(&g, new), on(&g, other)], [false, true, true, false]);
    let foot = put(&mut g, 0, "c_delta", -50_000, 24_000);
    assert!(g.command(0, Command::AutoTroops { ids: vec![foot], on: true }).is_err());
    assert!(g.command(1, Command::AutoTroops { ids: vec![c], on: false }).is_err());
}

#[test]
fn nobody_gets_out_into_the_water() {
    let pc = |faction, team| PlayerConfig { faction, team, starting_credits: 0 };
    let sea = |map: &str| {
        let g = Game::new_on_map(Config { seed: 3, half_extent_milli: 1, players: vec![pc(Faction::Russia, 0), pc(Faction::Meridian, 1)] }, map).ok()?;
        let t = g.terrain.as_ref()?;
        let n = t.n as i32;
        let far = (0..n * n).step_by(7).map(|i| (i % n, i / n)).find(|&(x, z)| t.water_cell(x, z) && t.nearest_walkable(x, z, true, 45).is_none())?;
        let near = t.nearest_walkable(far.0, far.1, true, n)?;
        let (at, land) = (t.cell_center(far.0, far.1), t.cell_center(near.0, near.1));
        Some((g, at, land))
    };
    let (mut g, at, land) = ["wake", "atoll", "frozenisles", "breakwater", "tidewater"].iter().find_map(|m| sea(m)).expect("a map with open sea");
    for (carrier, man) in [("c_dap", "c_delta"), ("r_btr", "r_motor")] {
        let c = put(&mut g, 0, carrier, land.0, land.1);
        let men: Vec<EntityId> = (0..3).map(|_| put(&mut g, 0, man, land.0, land.1)).collect();
        for m in &men {
            g.entities.get_mut(m).unwrap().inside = Some(c);
        }
        g.command(0, Command::AutoTroops { ids: vec![c], on: true }).unwrap();
        for (place, left) in [(at, 3), (land, 0)] {
            for _ in 0..3 * TICKS_PER_SECOND {
                let e = g.entities.get_mut(&c).unwrap();
                (e.x, e.z) = place;
                if g.tick % 10 == 0 {
                    e.hp -= e.spec.hp / 25;
                }
                g.step();
            }
            assert_eq!(aboard(&g, c), left, "{carrier}");
        }
    }
}
