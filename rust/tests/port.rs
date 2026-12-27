//! Regression tests for the ported catalog, maps, economy, production,
//! combat, AI, lockstep and career code.
use faultline_core::*;

fn two_player(map: &str, seed: u32) -> Game {
    Game::new_on_map(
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
                    faction: Faction::Meridian,
                    team: 1,
                    starting_credits: 6000,
                },
            ],
        },
        map,
    )
    .expect("map loads")
}

fn find(game: &Game, owner: usize, catalog_id: &str) -> Option<EntityId> {
    game.entities
        .values()
        .find(|e| e.owner == owner && e.catalog_id.as_deref() == Some(catalog_id))
        .map(|e| e.id)
}

fn steps(game: &mut Game, n: u32) {
    for _ in 0..n {
        game.step();
    }
}

/// Build a Coalition barracks next to the start and return its id.
fn coalition_barracks(game: &mut Game) -> EntityId {
    let dozer = find(game, 0, "c_dozer").expect("dozer");
    game.command(
        0,
        Command::Construct {
            builders: vec![dozer],
            building_id: "coalition_barracks".into(),
            x: -80_000,
            z: -108_000,
            rot: 0,
        },
    )
    .expect("barracks placement");
    for _ in 0..1200 {
        game.step();
        if let Some(b) = game.entities.values().find(|e| {
            e.owner == 0
                && e.catalog_id.as_deref() == Some("coalition_barracks")
                && e.construction.is_none()
        }) {
            return b.id;
        }
    }
    panic!("barracks never finished");
}

#[test]
fn catalog_has_all_authored_content() {
    let c = GameCatalog::embedded().counts();
    // Six playable nations plus France, which only ever surrenders.
    assert_eq!(c.factions, 7);
    // The front page and the store copy give the number of maps a player can
    // pick (`node tools/map-count.mjs` writes it).
    let maps = GameCatalog::embedded().raw()["maps"].as_array().unwrap();
    let open: Vec<_> = maps.iter().filter(|m| m["old"] != true).collect();
    let small = "zero one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen";
    let small: Vec<&str> = small.split(' ').collect();
    let count = match open.len() {
        n @ 0..20 => small[n].to_owned(),
        n if n % 10 == 0 => ["twenty", "thirty", "forty"][n / 10 - 2].to_owned(),
        n => format!("{}-{}", ["twenty", "thirty", "forty"][n / 10 - 2], small[n % 10]),
    };
    let most = open.iter().filter_map(|m| m["players"].as_u64()).max().unwrap();
    for (file, text) in [("README.md", include_str!("../../README.md")), ("STORE.md", include_str!("../../STORE.md"))] {
        let text = text.to_lowercase();
        assert!(text.matches(" maps").count() > 0 && text.contains(&format!("{count} maps")), "{file} has another map count");
    }
    assert!(include_str!("../../STORE.md").contains(&format!("for 2 to {most} players")));
    assert!(c.units >= 60, "units: {}", c.units);
    assert!(c.buildings >= 60, "buildings: {}", c.buildings);
    for f in Faction::PLAYABLE.map(Faction::key) {
        let def = GameCatalog::embedded().faction(f).expect("faction");
        let builder = def["builder"].as_str().expect("builder id");
        assert!(
            UnitSpec::from_catalog(builder).is_some(),
            "{f} builder {builder}"
        );
        assert!(UnitSpec::from_building_catalog(&format!("{f}_hq")).is_some());
    }
}

#[test]
fn every_map_starts_for_its_authored_player_counts() {
    let catalog = GameCatalog::embedded();
    for map in catalog.raw()["maps"].as_array().unwrap() {
        let id = map["id"].as_str().unwrap();
        let layout = catalog.map_layout(id).unwrap();
        let terrain = TerrainMap::embedded(id).unwrap();
        assert!(terrain.n > 0);
        for players in [2, layout.starts.len().max(2)] {
            let factions = Faction::PLAYABLE;
            let cfg = Config {
                seed: 9,
                half_extent_milli: 1,
                players: (0..players)
                    .map(|i| PlayerConfig {
                        faction: factions[i % factions.len()],
                        team: (i % 2) as u8,
                        starting_credits: 5000,
                    })
                    .collect(),
            };
            let game = Game::new_on_map(cfg, id)
                .unwrap_or_else(|e| panic!("{id} with {players} players: {e:?}"));
            // Every player gets an HQ, a builder and the opening force of its general.
            for p in 0..players {
                let owned = game.entities.values().filter(|e| e.owner == p).count();
                let force = game.force(p)["opening"]["units"]
                    .as_array()
                    .map_or(0, |u| u.len());
                assert_eq!(owned, 2 + force, "{id}: player {p} starts with {owned} entities");
            }
            assert_eq!(
                game.objectives.len(),
                layout.derricks.len() + layout.refineries.len() + layout.ports.len() + layout.landmarks.len() + layout.depots.len()
                    + layout.airheads.len() + layout.batteries.len() + layout.radars.len() + layout.hospitals.len()
                    + layout.armsworks.len() + layout.bunkers.len() + layout.banks.len()
                    + layout.heavyguns.len() + layout.pads.len()
                    + layout.lockhouses.len() + layout.mines.len() + layout.fabs.len()
            );
            assert_eq!(game.piles.len(), layout.supply_piles.len());
        }
    }
}

#[test]
fn construction_then_training_spends_credits_and_produces_a_unit() {
    let mut g = two_player("dustdevil", 2030);
    let start = g.players[0].credits;
    let barracks = coalition_barracks(&mut g);
    let after_build = g.players[0].credits;
    assert!(after_build < start, "construction should cost credits");
    g.command(
        0,
        Command::Train {
            building: barracks,
            unit_id: "c_ranger".into(),
        },
    )
    .expect("barracks trains Raiders");
    assert!(
        g.players[0].credits < after_build,
        "training should cost credits"
    );
    steps(&mut g, 600);
    assert!(
        find(&g, 0, "c_ranger").is_some(),
        "a Raider should be trained"
    );
    assert!(g.drain_events().iter().any(|e| matches!(e,
        GameEvent::UnitProduced { owner: 0, unit_id, .. } if unit_id == "c_ranger")));
}

#[test]
fn production_rejects_other_factions_units_and_other_players() {
    let mut g = two_player("dustdevil", 7);
    let barracks = coalition_barracks(&mut g);
    let foreign = GameCatalog::embedded().faction("meridian").unwrap()["trains"]["barracks"]
        .as_array()
        .and_then(|a| a.first())
        .and_then(|v| v.as_str())
        .expect("meridian barracks roster")
        .to_owned();
    assert_eq!(
        g.command(
            0,
            Command::Train {
                building: barracks,
                unit_id: foreign
            }
        ),
        Err(GameError::InvalidUnit)
    );
    assert!(g
        .command(
            1,
            Command::Train {
                building: barracks,
                unit_id: "c_ranger".into()
            }
        )
        .is_err());
}

#[test]
fn bots_play_deterministically_and_build_armies() {
    fn run() -> (u64, usize, usize) {
        let mut g = two_player("dustdevil", 99);
        for _ in 0..30 * 60 * 4 {
            g.ai_step(0, 2).unwrap();
            g.ai_step(1, 2).unwrap();
            g.step();
        }
        let count = |o| g.entities.values().filter(|e| e.owner == o).count();
        (g.fingerprint(), count(0), count(1))
    }
    let a = run();
    assert_eq!(a, run(), "same seed and inputs must give the same game");
    assert!(a.1 > 2 && a.2 > 2, "both bots should expand: {a:?}");
}

#[test]
fn lockstep_applies_frames_in_player_and_sequence_order() {
    let mut a = two_player("dustdevil", 21);
    let mut b = a.clone();
    let d0 = find(&a, 0, "c_dozer").unwrap();
    let d1 = find(&a, 1, "m_dozer")
        .or_else(|| {
            a.entities
                .values()
                .find(|e| e.owner == 1 && e.kind == EntityKind::Unit)
                .map(|e| e.id)
        })
        .unwrap();
    let frames = vec![
        network::CommandFrame {
            tick: 2,
            player: 1,
            sequence: 0,
            command: Command::Move {
                ids: vec![d1],
                x: 0,
                z: 0,
            },
        },
        network::CommandFrame {
            tick: 2,
            player: 0,
            sequence: 0,
            command: Command::Move {
                ids: vec![d0],
                x: 0,
                z: 0,
            },
        },
    ];
    let mut la = network::Lockstep::default();
    let mut lb = network::Lockstep::default();
    for f in &frames {
        la.submit(0, f.clone()).unwrap();
    }
    for f in frames.iter().rev() {
        lb.submit(0, f.clone()).unwrap();
    }
    for _ in 0..200 {
        la.advance(&mut a).unwrap();
        lb.advance(&mut b).unwrap();
    }
    assert_eq!(a.fingerprint(), b.fingerprint());
    // Old ticks and replayed sequences are refused.
    assert!(la
        .submit(
            a.tick,
            network::CommandFrame {
                tick: 0,
                player: 0,
                sequence: 5,
                command: Command::Stop { ids: vec![d0] }
            }
        )
        .is_err());
    assert!(la
        .submit(
            a.tick,
            network::CommandFrame {
                tick: a.tick,
                player: 0,
                sequence: 0,
                command: Command::Stop { ids: vec![d0] }
            }
        )
        .is_err());
}

#[test]
fn debug_spawn_commands_are_flagged() {
    let spec = UnitSpec::infantry();
    assert!(Command::Spawn { x: 0, z: 0, spec }.is_debug());
    assert!(Command::SpawnCatalogUnit {
        unit_id: "c_ranger".into(),
        x: 0,
        z: 0
    }
    .is_debug());
    assert!(!Command::Stop { ids: vec![1] }.is_debug());
    assert!(!Command::Train {
        building: 1,
        unit_id: "c_ranger".into()
    }
    .is_debug());
}

#[test]
fn losing_every_rebuild_and_production_option_defeats_a_player() {
    let mut g = two_player("dustdevil", 31);
    // Remove Meridian's headquarters and builder, as if both were destroyed.
    let doomed: Vec<_> = g
        .entities
        .values()
        .filter(|e| e.owner == 1)
        .map(|e| e.id)
        .collect();
    for id in doomed {
        g.entities.get_mut(&id).unwrap().hp = 0;
    }
    steps(&mut g, 31);
    assert!(g.players[1].defeated);
    assert!(g.over);
    assert_eq!(g.win_team, Some(0));
    let events = g.drain_events();
    assert!(events.contains(&GameEvent::Defeated { owner: 1 }));
    assert!(events.contains(&GameEvent::MatchOver { team: Some(0) }));
    // The finished match no longer advances.
    let tick = g.tick;
    steps(&mut g, 10);
    assert_eq!(g.tick, tick);
}

#[test]
fn a_defeated_players_derricks_go_neutral_and_units_are_removed() {
    let mut g = Game::new_on_map(
        Config {
            seed: 4,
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
                PlayerConfig {
                    faction: Faction::Ashfall,
                    team: 1,
                    starting_credits: 6000,
                },
            ],
        },
        "tripoint",
    )
    .unwrap();
    g.objectives[0].owner = Some(2);
    g.command(
        2,
        Command::SpawnCatalogUnit {
            unit_id: "c_ranger".into(),
            x: 0,
            z: 0,
        },
    )
    .unwrap();
    let ids: Vec<_> = g
        .entities
        .values()
        .filter(|e| {
            e.owner == 2 && e.kind == EntityKind::Building
                || e.owner == 2 && e.catalog_id.as_deref() != Some("c_ranger")
        })
        .map(|e| e.id)
        .collect();
    for id in ids {
        g.entities.get_mut(&id).unwrap().hp = 0;
    }
    steps(&mut g, 31);
    assert!(g.players[2].defeated);
    assert!(
        g.entities.values().all(|e| e.owner != 2),
        "the leftover Raider is removed"
    );
    assert_eq!(g.objectives[0].owner, None);
    assert!(!g.over, "player 1 keeps team 1 in the match");
}

#[test]
fn bots_build_bases_and_fight() {
    let mut g = two_player("dustdevil", 99);
    let mut deaths = [0usize; 2];
    // What each bot had standing at its biggest: a fast rush can end the
    // match before minute 9, so the loser's base is gone by the end.
    let mut peak: [Vec<String>; 2] = [Vec::new(), Vec::new()];
    let mut ever: [std::collections::BTreeSet<String>; 2] = Default::default();
    while g.tick < 30 * 60 * 9 && !g.over {
        g.ai_step(0, 2).unwrap();
        g.ai_step(1, 2).unwrap();
        g.step();
        for e in g.drain_events() {
            if let GameEvent::EntityDestroyed { owner, .. } = e {
                deaths[owner] += 1;
            }
        }
        if g.tick % 30 == 0 {
            for (owner, best) in peak.iter_mut().enumerate() {
                let roles: Vec<String> = g
                    .entities
                    .values()
                    .filter(|e| e.owner == owner && e.kind == EntityKind::Building)
                    .filter_map(|e| e.catalog_id.clone())
                    .collect();
                ever[owner].extend(roles.iter().cloned());
                if roles.len() > best.len() {
                    *best = roles;
                }
            }
        }
    }
    for (owner, roles) in peak.iter().enumerate() {
        assert!(roles.len() >= 6, "player {owner} built only {roles:?}");
        for role in ["barracks", "factory", "depot"] {
            assert!(
                ever[owner].iter().any(|r| r.ends_with(role)),
                "player {owner} has no {role}: {roles:?}"
            );
        }
    }
    assert!(
        deaths[0] + deaths[1] > 10,
        "the bots should fight: {deaths:?}"
    );
}

#[test]
fn fog_hides_the_enemy_base_until_scouted() {
    let mut g = two_player("dustdevil", 41);
    let enemy_hq = find(&g, 1, "meridian_hq").unwrap();
    let own_hq = find(&g, 0, "coalition_hq").unwrap();
    let (ex, ez) = (g.entities[&enemy_hq].x, g.entities[&enemy_hq].z);
    assert!(g.sees(0, &g.entities[&own_hq]));
    assert!(!g.sees(0, &g.entities[&enemy_hq]), "enemy HQ starts hidden");
    assert!(!g.explored(0, ex, ez));
    // A scout placed next to the enemy HQ reveals it at the next refresh.
    g.command(
        0,
        Command::SpawnCatalogUnit {
            unit_id: "c_engineer".into(),
            x: ex + 10_000,
            z: ez,
        },
    )
    .unwrap();
    steps(&mut g, VISION_TICKS as u32);
    assert!(g.sees(0, &g.entities[&enemy_hq]));
    assert!(g.explored(0, ex, ez));
    // Once the scout is gone the base is hidden again but stays explored.
    let scout = g
        .entities
        .values()
        .filter(|e| e.owner == 0)
        .map(|e| e.id)
        .max()
        .unwrap();
    g.entities.get_mut(&scout).unwrap().hp = 0;
    steps(&mut g, VISION_TICKS as u32 + 1);
    assert!(!g.sees(0, &g.entities[&enemy_hq]));
    assert!(g.explored(0, ex, ez));
}
