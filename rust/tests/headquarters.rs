//! Up to three headquarters for one player.
use faultline_core::*;

fn game() -> Game {
    let players = [Faction::Coalition, Faction::Russia]
        .iter()
        .enumerate()
        .map(|(i, f)| PlayerConfig { faction: *f, team: i as u8, starting_credits: 100_000 })
        .collect();
    let mut g = Game::new_on_map(Config { seed: 7, half_extent_milli: 1, players }, "crossroads").expect("map loads");
    g.set_fog(false);
    g
}

/// Every square seat 0's headquarters fits on, nearest to its start first.
fn ground(g: &Game) -> Vec<(i32, i32)> {
    let def = data::GameCatalog::embedded().building("coalition_hq").unwrap();
    let (sx, sz) = g.starts[0];
    let far = |p: &(i32, i32)| i64::from(p.0 - sx).pow(2) + i64::from(p.1 - sz).pow(2);
    let half = g.half_extent_milli / 4000;
    let mut out: Vec<(i32, i32)> = (-half..half)
        .flat_map(|x| (-half..half).map(move |z| (x * 4000, z * 4000)))
        .filter(|p| g.placement_facing(def, p.0, p.1, 0).is_some())
        .collect();
    out.sort_by_key(far);
    out
}

fn place(g: &mut Game, (x, z): (i32, i32)) -> Result<(), GameError> {
    let builder = g.entities.values().find(|e| e.owner == 0 && e.catalog_id.as_deref() == Some("c_dozer")).unwrap().id;
    g.command(0, Command::Construct { builders: vec![builder], building_id: "coalition_hq".into(), x, z, rot: 0 })
}

fn near(g: &Game, (x, z): (i32, i32), m: i64) -> bool {
    g.headquarters(0).any(|e| i64::from(e.x - x).pow(2) + i64::from(e.z - z).pow(2) < (m * 1000).pow(2))
}

#[test]
fn three_and_no_more_and_never_side_by_side() {
    let mut g = game();
    let spots = ground(&g);
    let close = *spots.iter().find(|p| near(&g, **p, 55) && !near(&g, **p, 30)).unwrap();
    assert!(place(&mut g, close).is_err(), "too near the first one");
    for n in 2..=3 {
        let at = *spots.iter().find(|p| !near(&g, **p, 62)).unwrap();
        let before = g.players[0].credits;
        place(&mut g, at).unwrap();
        assert_eq!(g.headquarters(0).count(), n);
        assert!(g.players[0].credits < before);
    }
    let at = *spots.iter().find(|p| !near(&g, **p, 62)).unwrap();
    assert!(place(&mut g, at).is_err(), "a fourth one");
}

#[test]
fn out_only_with_the_last_one() {
    let mut g = game();
    let first = g.headquarters(0).next().unwrap().id;
    let at = *ground(&g).iter().find(|p| !near(&g, **p, 62)).unwrap();
    place(&mut g, at).unwrap();
    for e in g.entities.values_mut().filter(|e| e.owner == 0) {
        e.construction = None;
    }
    // Everything but the second headquarters goes.
    let second = g.headquarters(0).find(|e| e.id != first).unwrap().id;
    g.entities.retain(|id, e| e.owner != 0 || *id == second);
    for _ in 0..60 {
        g.step();
    }
    assert!(!g.players[0].defeated);
    assert_eq!(g.nearest_hq(0, 0, 0).map(|e| e.id), Some(second));
    g.entities.remove(&second);
    for _ in 0..60 {
        g.step();
    }
    assert!(g.players[0].defeated);
}
