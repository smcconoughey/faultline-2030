//! Hard and Brutal computers play on a person's income and production speed,
//! unless the match gives them their bonus.
use faultline_core::*;

fn game(level: Option<u8>, bonus: bool) -> Game {
    let seat = |team| PlayerConfig { faction: Faction::Meridian, team, starting_credits: 20_000 };
    let mut g = Game::new_on_map(Config { seed: 5, half_extent_milli: 1, players: vec![seat(0), seat(1)] }, "dustdevil").expect("map loads");
    g.set_fog(false);
    g.set_ai_bonus(bonus);
    // The seat a computer of this level holds, without letting it play.
    g.players[0].bot = level;
    g
}

fn spawn(g: &mut Game, id: &str, x: i32, z: i32) -> EntityId {
    g.command(0, Command::SpawnCatalogUnit { unit_id: id.into(), x, z }).unwrap();
    *g.entities.keys().max().unwrap()
}

/// What the first seat's trucks bring in over two minutes, and how many ticks
/// its headquarters takes to turn out a truck.
fn economy(level: Option<u8>, bonus: bool) -> (i64, u64) {
    let mut g = game(level, bonus);
    let hauler = data::GameCatalog::embedded().raw()["factions"]["meridian"]["hauler"].as_str().unwrap().to_owned();
    let hq = g.entities.values().find(|e| e.owner == 0 && e.kind == EntityKind::Building).unwrap().clone();
    let truck = spawn(&mut g, &hauler, hq.x + 14_000, hq.z);
    g.command(0, Command::Haul { ids: vec![truck], pile: None }).unwrap();
    g.command(0, Command::Train { building: hq.id, unit_id: hauler.clone() }).unwrap();
    let (mut paid, mut built) = (0i64, 0);
    while g.tick < 30 * 120 {
        g.step();
        for e in g.drain_events() {
            if let GameEvent::Cash { owner: 0, amount, .. } = e {
                // The new truck joins in at another moment for every speed.
                paid = paid.max(i64::from(amount));
            }
        }
        if built == 0 && g.entities[&hq.id].production.is_empty() {
            built = g.tick;
        }
    }
    (paid, built)
}

#[test]
fn hard_and_brutal_earn_and_build_like_a_person() {
    let person = economy(None, false);
    assert!(person.0 > 0 && person.1 > 0, "{person:?}");
    for level in [2, 3] {
        assert_eq!(economy(Some(level), false), person, "level {level}");
        assert_eq!(handicap(level, false), (1000, 1000));
    }
    // A person gets nothing out of the option.
    assert_eq!(economy(None, true), person);
}

#[test]
fn the_bonus_is_an_option() {
    let person = economy(None, true);
    let (hard, brutal) = (economy(Some(2), true), economy(Some(3), true));
    assert!(hard.0 > person.0 && brutal.0 > hard.0, "{person:?} {hard:?} {brutal:?}");
    assert!(hard.1 < person.1 && brutal.1 < hard.1, "{person:?} {hard:?} {brutal:?}");
    // Easy and Medium stay below a person either way.
    for level in [0, 1] {
        assert_eq!(handicap(level, true), handicap(level, false));
        assert!(handicap(level, true).0 < 1000 && handicap(level, true).1 < 1000);
    }
}

#[test]
fn matches_with_and_without_the_bonus_do_not_mix() {
    assert_ne!(game(None, true).fingerprint(), game(None, false).fingerprint());
}

/// How many of five tanks in a firefight with four shoot at the busiest
/// target, on average, with a computer of this level in command.
fn focus(level: Option<u8>) -> f64 {
    let mut g = game(None, false);
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(0, 0);
    let (cx, cz) = t.nearest_walkable(cx, cz, false, 30).unwrap();
    let (x, z) = t.cell_center(cx, cz);
    let tank = |g: &mut Game, owner: usize, x: i32, z: i32| {
        g.command(owner, Command::SpawnCatalogUnit { unit_id: "m_t90".into(), x, z }).unwrap();
        *g.entities.keys().max().unwrap()
    };
    let ours: Vec<EntityId> = (0..5).map(|k| tank(&mut g, 0, x - 9_000, z + (k - 2) * 5_000)).collect();
    let _theirs: Vec<EntityId> = (0..4).map(|k| tank(&mut g, 1, x + 9_000, z + (k - 2) * 7_000)).collect();
    let (mut sum, mut n) = (0.0, 0.0);
    for _ in 0..30 * 6 {
        if let Some(level) = level {
            g.ai_step(0, level).unwrap();
        }
        g.step();
        let mut on = std::collections::BTreeMap::new();
        for e in ours.iter().filter_map(|id| g.entities.get(id)) {
            if let Order::Attack { target } = e.order {
                *on.entry(target).or_insert(0) += 1;
            }
        }
        if on.values().sum::<i32>() >= 4 {
            sum += f64::from(*on.values().max().unwrap());
            n += 1.0;
        }
    }
    assert!(n > 30.0, "they fought");
    sum / n
}

#[test]
fn hard_and_brutal_concentrate_their_fire() {
    let alone = focus(None);
    for level in [2, 3] {
        let led = focus(Some(level));
        assert!(led > alone + 0.5, "level {level}: {led:.2} on one target, {alone:.2} without orders");
    }
}
