//! The final offensive: buildings give way late in a match.
use faultline_core::*;

const MINUTE: u64 = 1800;

fn game(n: u8) -> Game {
    let players = (0..n).map(|i| PlayerConfig { faction: Faction::PLAYABLE[usize::from(i)], team: i, starting_credits: 5000 }).collect();
    Game::new_on_map(Config { seed: 3, half_extent_milli: 1, players }, "crossroads").unwrap()
}

#[test]
fn it_is_off_unless_asked_for() {
    let mut g = game(2);
    g.tick = 40 * MINUTE;
    assert_eq!((g.final_offensive_at(), g.final_offensive()), (None, 0));
}

#[test]
fn it_begins_at_sixteen_minutes_and_grows() {
    let mut g = game(2);
    g.set_final_offensive(true);
    for (minute, pct) in [(15, 0), (16, 25), (17, 50), (19, 100), (22, 400), (90, 900)] {
        g.tick = minute * MINUTE;
        assert_eq!(g.final_offensive(), pct, "minute {minute}");
    }
    let mut four = game(4);
    four.set_final_offensive(true);
    assert_eq!(four.final_offensive_at(), Some(24 * MINUTE));
}

#[test]
fn it_is_announced_a_minute_ahead_and_when_it_begins() {
    let mut g = game(2);
    g.set_final_offensive(true);
    let mut heard = vec![];
    for minute in [15, 16, 17, 19, 20, 22, 23, 27, 28] {
        g.tick = minute * MINUTE - 1;
        for _ in 0..3 {
            g.step();
            heard.extend(g.drain_events().into_iter().filter_map(|e| if let GameEvent::FinalOffensive { pct } = e { Some((minute, pct)) } else { None }));
        }
    }
    assert_eq!(heard, [(15, 0), (16, 25), (19, 100), (22, 400), (27, 900)]);
}

fn hq(g: &Game, owner: usize) -> EntityId {
    let role = |e: &Entity| GameCatalog::embedded().building(e.catalog_id.as_deref()?)?["role"].as_str().map(str::to_owned);
    g.entities.values().find(|e| e.owner == owner && role(e).as_deref() == Some("hq")).unwrap().id
}

/// What a tank takes off the enemy headquarters in ten seconds.
fn damage_done(minute: u64) -> i32 {
    let mut g = game(2);
    g.set_fog(false);
    g.set_final_offensive(true);
    let target = hq(&g, 1);
    let (x, z) = (g.entities[&target].x, g.entities[&target].z);
    g.players[0].credits += 100_000;
    let toward = if z > 0 { -1 } else { 1 };
    g.command(0, Command::SpawnCatalogUnit { unit_id: "c_abrams".into(), x, z: z + toward * 18_000 }).unwrap();
    let tank = *g.entities.keys().max().unwrap();
    g.command(0, Command::Attack { ids: vec![tank], target }).unwrap();
    g.tick = minute * MINUTE;
    let before = g.entities[&target].hp;
    for _ in 0..300 {
        g.step();
    }
    before - g.entities[&target].hp
}

#[test]
fn buildings_take_more_from_the_enemy() {
    let (early, late) = (damage_done(10), damage_done(19));
    assert!(early > 0, "the tank never hit");
    let ratio = f64::from(late) / f64::from(early);
    assert!((1.8..2.2).contains(&ratio), "{early} before, {late} at +100%");
}

#[test]
fn base_defenses_reload_more_slowly() {
    let left = |minute: u64| {
        let mut g = game(2);
        g.set_final_offensive(true);
        let id = hq(&g, 0);
        g.entities.get_mut(&id).unwrap().cooldown = 300;
        g.tick = minute * MINUTE;
        for _ in 0..200 {
            g.step();
        }
        g.entities[&id].cooldown
    };
    assert_eq!(left(10), 100);
    assert!((195..=205).contains(&left(19)), "{}", left(19));
}
