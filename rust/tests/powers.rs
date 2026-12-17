//! Generals, ranks, research, upgrades and general powers.
use faultline_core::*;

fn game(seed: u32, second: Faction) -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig {
                    faction: Faction::Coalition,
                    team: 0,
                    starting_credits: 6000,
                },
                PlayerConfig {
                    faction: second,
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
    *g.entities.keys().max().unwrap()
}

fn find(g: &Game, owner: usize, id: &str) -> EntityId {
    g.entities
        .values()
        .find(|e| e.owner == owner && e.catalog_id.as_deref() == Some(id))
        .unwrap()
        .id
}

fn field(g: &Game) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(0, 0);
    let (cx, cz) = t.nearest_walkable(cx, cz, false, 20).unwrap();
    t.cell_center(cx, cz)
}

fn steps(g: &mut Game, n: u32) {
    for _ in 0..n {
        g.step();
    }
}

fn power(g: &mut Game, owner: usize, id: &str, x: i32, z: i32) -> Result<(), GameError> {
    g.command(
        owner,
        Command::ActivatePower {
            power_id: id.into(),
            x,
            z,
        },
    )
}

#[test]
fn players_get_generals_by_seat_with_locked_powers() {
    let g = game(71, Faction::Meridian);
    assert_eq!(
        g.players[0].general,
        Game::generals_of(Faction::Coalition)[0]
    );
    assert_eq!(
        g.players[1].general,
        Game::generals_of(Faction::Meridian)[1]
    );
    // Three general powers plus the faction's own.
    let own = faultline_core::GameCatalog::embedded().faction("coalition").unwrap()["powers"]
        .as_array()
        .unwrap()
        .len();
    assert_eq!(g.players[0].powers.len(), 3 + own);
    assert!(g.players[0].powers.iter().all(|s| g.power_locked(0, s)));
}

#[test]
fn recon_must_be_researched_then_reveals_and_recharges() {
    let mut g = game(72, Faction::Meridian);
    g.set_fog(true);
    let hq = find(&g, 0, "coalition_hq");
    assert_eq!(
        power(&mut g, 0, "recon", 0, 0),
        Err(GameError::PowerUnavailable)
    );
    let credits = g.players[0].credits;
    g.command(
        0,
        Command::Research {
            building: hq,
            power_id: "recon".into(),
        },
    )
    .unwrap();
    assert_eq!(g.players[0].credits, credits - 300);
    steps(&mut g, 15 * 30 + 2);
    assert_eq!(g.players[0].researched_powers.get("recon"), Some(&true));
    let enemy_hq = find(&g, 1, "meridian_hq");
    let (x, z) = (g.entities[&enemy_hq].x, g.entities[&enemy_hq].z);
    assert!(!g.sees(0, &g.entities[&enemy_hq]));
    power(&mut g, 0, "recon", x, z).unwrap();
    steps(&mut g, 9);
    assert!(g.sees(0, &g.entities[&enemy_hq]));
    // Spent: cannot fire again straight away.
    assert_eq!(
        power(&mut g, 0, "recon", x, z),
        Err(GameError::PowerUnavailable)
    );
}

#[test]
fn experience_raises_rank_and_unlocks_tiers() {
    let mut g = game(73, Faction::Meridian);
    g.players[0].xp = RANK_XP[0] - 10;
    steps(&mut g, 1);
    assert_eq!(g.players[0].rank, 1);
    assert!(g
        .drain_events()
        .iter()
        .any(|e| matches!(e, GameEvent::RankUp { owner: 0, rank: 1 })));
}

#[test]
fn upgrades_change_existing_and_new_units() {
    let mut g = game(74, Faction::Meridian);
    let (x, z) = field(&g);
    let barracks = spawn(&mut g, 0, "coalition_barracks", x, z);
    let old = spawn(&mut g, 0, "c_engineer", x + 8000, z);
    let base_hp = g.entities[&old].spec.hp;
    g.command(
        0,
        Command::Upgrade {
            building: barracks,
            upgrade_id: "u_c_plates".into(),
        },
    )
    .unwrap();
    steps(&mut g, 30 * 30 + 2);
    assert!(g.players[0].upgrades.contains("u_c_plates"));
    assert_eq!(
        g.entities[&old].spec.hp,
        (f64::from(base_hp) * 1.25).round() as i32
    );
    g.command(
        0,
        Command::Train {
            building: barracks,
            unit_id: "c_engineer".into(),
        },
    )
    .unwrap();
    steps(&mut g, 30 * 40);
    let fresh = g
        .entities
        .values()
        .filter(|e| e.owner == 0 && e.catalog_id.as_deref() == Some("c_engineer") && e.id != old)
        .last()
        .expect("trained");
    assert_eq!(fresh.spec.hp, g.entities[&old].spec.hp);
}

#[test]
fn bombing_strike_hurts_enemies_at_the_target() {
    let mut g = game(75, Faction::Meridian);
    let (x, z) = field(&g);
    let tank = spawn(&mut g, 1, "m_t90", x, z);
    g.entities.get_mut(&tank).unwrap().spec.damage = 0;
    g.players[0].rank = 1;
    g.players[0].researched_powers.insert("strike".into(), true);
    let hp = g.entities[&tank].hp;
    power(&mut g, 0, "strike", x, z).unwrap();
    steps(&mut g, 30 * 5);
    assert!(g.entities.get(&tank).map_or(0, |t| t.hp) < hp);
}

#[test]
fn reinforcement_powers_bring_units() {
    let mut g = game(76, Faction::Meridian);
    // Seat 1 Meridian general by seat order; give every power.
    let gen = g.players[1].general.clone();
    let has_reserve = g.players[1].powers.iter().any(|s| s.id == "reserve");
    let id = if has_reserve { "reserve" } else { "levy" };
    g.players[1].rank = 2;
    g.players[1].researched_powers.insert(id.into(), true);
    let before = g.entities.values().filter(|e| e.owner == 1).count();
    power(&mut g, 1, id, 0, 0).unwrap_or_else(|e| panic!("{gen} {id}: {e:?}"));
    let after = g.entities.values().filter(|e| e.owner == 1).count();
    assert!(after >= before + 5, "{before} -> {after}");
}

#[test]
fn powers_are_deterministic() {
    let run = || {
        let mut g = game(77, Faction::Ashfall);
        let (x, z) = field(&g);
        for _ in 0..4 {
            spawn(&mut g, 1, "a_militia", x, z);
        }
        g.players[0].rank = 2;
        g.players[0].researched_powers.insert("carpet".into(), true);
        g.players[0].general = "c_air".into();
        let _ = g.set_general(0, "c_air");
        g.players[0].researched_powers.insert("carpet".into(), true);
        // Third powers need the Joint Ops Center.
        spawn(&mut g, 0, "coalition_tech", x + 40_000, z);
        power(&mut g, 0, "carpet", x, z).unwrap();
        steps(&mut g, 30 * 8);
        g.fingerprint()
    };
    assert_eq!(run(), run());
}
