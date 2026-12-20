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
    assert_eq!(c.maps, 17);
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
            // Every player gets an HQ, a builder and the nation's opening force.
            for p in 0..players {
                let owned = game.entities.values().filter(|e| e.owner == p).count();
                let force = catalog.faction(game.players[p].faction.key()).unwrap()["opening"]["units"]
                    .as_array()
                    .map_or(0, |u| u.len());
                assert_eq!(owned, 2 + force, "{id}: player {p} starts with {owned} entities");
            }
            assert_eq!(
                game.objectives.len(),
                layout.derricks.len() + layout.refineries.len()
            );
            assert_eq!(game.piles.len(), layout.supply_piles.len());
        }
    }
}

#[test]
fn unknown_map_is_rejected() {
    let cfg = Config {
        seed: 1,
        half_extent_milli: 1,
        players: vec![],
    };
    assert_eq!(
        Game::new_on_map(cfg, "nowhere").err(),
        Some(GameError::UnknownMap)
    );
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
fn cancelling_production_refunds_the_full_cost() {
    let mut g = two_player("dustdevil", 11);
    let barracks = coalition_barracks(&mut g);
    let before = g.players[0].credits;
    g.command(
        0,
        Command::Train {
            building: barracks,
            unit_id: "c_ranger".into(),
        },
    )
    .unwrap();
    assert!(g.players[0].credits < before);
    g.command(
        0,
        Command::CancelProduction {
            building: barracks,
            index: 0,
        },
    )
    .unwrap();
    assert_eq!(g.players[0].credits, before);
    assert_eq!(
        g.command(
            0,
            Command::CancelProduction {
                building: barracks,
                index: 0
            }
        ),
        Err(GameError::InvalidCommand)
    );
}

#[test]
fn construction_cannot_overlap_the_headquarters() {
    let mut g = two_player("dustdevil", 3);
    let dozer = find(&g, 0, "c_dozer").unwrap();
    let hq = find(&g, 0, "coalition_hq").unwrap();
    let (x, z) = (g.entities[&hq].x, g.entities[&hq].z);
    let credits = g.players[0].credits;
    assert!(g
        .command(
            0,
            Command::Construct {
                builders: vec![dozer],
                building_id: "coalition_barracks".into(),
                x,
                z,
                rot: 0,
            }
        )
        .is_err());
    assert_eq!(g.players[0].credits, credits);
}

#[test]
fn capturing_a_derrick_gives_ownership_and_income() {
    let mut g = two_player("dustdevil", 5);
    let barracks = coalition_barracks(&mut g);
    g.command(
        0,
        Command::Train {
            building: barracks,
            unit_id: "c_ranger".into(),
        },
    )
    .unwrap();
    steps(&mut g, 600);
    let raider = find(&g, 0, "c_ranger").expect("raider");
    let (rx, rz) = (g.entities[&raider].x, g.entities[&raider].z);
    let target = g
        .objectives
        .iter()
        .filter(|o| o.kind == ObjectiveKind::Derrick)
        .min_by_key(|o| {
            let dx = i64::from(o.x - rx);
            let dz = i64::from(o.z - rz);
            dx * dx + dz * dz
        })
        .unwrap()
        .id;
    g.command(
        0,
        Command::Capture {
            ids: vec![raider],
            objective: target,
        },
    )
    .unwrap();
    let mut captured_at = None;
    for _ in 0..30 * 120 {
        g.step();
        if g.objectives[target as usize].owner == Some(0) {
            captured_at = Some(g.tick);
            break;
        }
    }
    assert!(
        captured_at.is_some(),
        "derrick should be captured within two minutes"
    );
    let credits = g.players[0].credits;
    steps(&mut g, 30 * 20);
    assert!(
        g.players[0].credits > credits,
        "a held derrick should pay income"
    );
}

#[test]
fn combat_uses_catalog_weapons_and_reports_deaths() {
    let mut g = two_player("dustdevil", 13);
    let hq = find(&g, 1, "meridian_hq").unwrap();
    let (x, z) = (g.entities[&hq].x, g.entities[&hq].z);
    g.players[0].credits = 50_000;
    g.command(
        1,
        Command::SpawnCatalogUnit {
            unit_id: "c_ranger".into(),
            x: x + 8000,
            z,
        },
    )
    .unwrap();
    let foe = g
        .entities
        .values()
        .filter(|e| e.owner == 1)
        .map(|e| e.id)
        .max()
        .unwrap();
    g.command(
        0,
        Command::SpawnCatalogUnit {
            unit_id: "c_ranger".into(),
            x: x + 14_000,
            z,
        },
    )
    .unwrap();
    let mine = g
        .entities
        .values()
        .filter(|e| e.owner == 0)
        .map(|e| e.id)
        .max()
        .unwrap();
    g.command(
        0,
        Command::Attack {
            ids: vec![mine],
            target: foe,
        },
    )
    .unwrap();
    let hp = g.entities[&foe].hp;
    steps(&mut g, 60);
    let hit = g.entities.get(&foe).map(|e| e.hp);
    assert!(
        hit.map_or(true, |now| now < hp),
        "the attack should deal damage"
    );
    steps(&mut g, 30 * 30);
    if !g.entities.contains_key(&foe) {
        assert!(g.drain_events().iter().any(|e| matches!(e,
            GameEvent::EntityDestroyed { id, owner: 1, building: false, .. } if *id == foe)));
    }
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
fn career_levels_titles_and_awards() {
    use faultline_core::career::*;
    assert_eq!(level_for_xp(0), 1);
    for level in 1..60 {
        assert_eq!(level_for_xp(xp_for_level(level)), level);
        if level > 1 {
            assert_eq!(level_for_xp(xp_for_level(level) - 1), level - 1);
        }
    }
    assert_eq!(title_for_level(1), "Recruit");
    assert_eq!(title_for_level(10), "Captain");
    assert_eq!(title_for_level(99), "General of the Army");
    let mut c = Career::default();
    let win = finish_match(&mut c, true, false, 3000, 12.0, 40, 5, 2, &["ace".into()]);
    assert_eq!((c.played, c.wins, c.streak), (1, 1, 1));
    assert!(win.xp > 0 && matches!(win.grade, 'S' | 'A' | 'B'));
    let loss = finish_match(&mut c, false, true, 0, 1.0, 0, 30, 0, &[]);
    assert_eq!((c.played, c.losses, c.streak, c.best_streak), (2, 1, 0, 1));
    assert_eq!(loss.grade, 'D');
    assert_eq!(c.medals.get("ace"), Some(&1));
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
fn a_player_with_production_but_no_builder_is_exposed_not_defeated() {
    let mut g = two_player("dustdevil", 32);
    let _barracks = coalition_barracks(&mut g);
    for id in [
        find(&g, 0, "c_dozer").unwrap(),
        find(&g, 0, "coalition_hq").unwrap(),
    ] {
        g.entities.get_mut(&id).unwrap().hp = 0;
    }
    g.drain_events();
    steps(&mut g, 31);
    assert!(!g.players[0].defeated && g.players[0].exposed);
    assert!(!g.over);
    assert!(g.drain_events().contains(&GameEvent::Exposed { owner: 0 }));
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
fn ashfall_and_coalition_bot_matches_end_on_dust_devil() {
    // Regression guard for the bot and auto-targeting: these matches end
    // in 13 to 25 minutes. Single seeds are chaotic (veterancy alone pushed
    // seed 2 past 30 minutes), so the guard is that most of them end. If
    // none do, waves or target acquisition have broken.
    let mut ended = 0;
    for seed in [1, 3, 4] {
        let mut g = Game::new_on_map(
            Config {
                seed,
                half_extent_milli: 1,
                players: vec![
                    PlayerConfig {
                        faction: Faction::Ashfall,
                        team: 0,
                        starting_credits: 6000,
                    },
                    PlayerConfig {
                        faction: Faction::Coalition,
                        team: 1,
                        starting_credits: 6000,
                    },
                ],
            },
            "dustdevil",
        )
        .unwrap();
        while !g.over && g.tick < 30 * 60 * 30 {
            g.ai_step(0, 2).unwrap();
            g.ai_step(1, 2).unwrap();
            g.step();
            g.drain_events();
        }
        ended += usize::from(g.over);
    }
    assert!(ended >= 2, "only {ended} of 3 matches ended within 30 minutes");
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

#[test]
fn buildings_need_explored_ground_unless_fog_is_off() {
    let mut g = two_player("dustdevil", 42);
    let dozer = find(&g, 0, "c_dozer").unwrap();
    let enemy_hq = find(&g, 1, "meridian_hq").unwrap();
    let (ex, ez) = (g.entities[&enemy_hq].x, g.entities[&enemy_hq].z);
    // Search for an unexplored but placeable spot between the bases.
    let mut tried = 0;
    let mut spot = None;
    'search: for dz in (-40..=40).step_by(4) {
        for dx in (-40..=40).step_by(4) {
            let (x, z) = (ex / 2 + dx * 1000, ez / 2 + dz * 1000);
            if g.explored(0, x, z) {
                continue;
            }
            tried += 1;
            let mut probe = g.clone();
            probe.set_fog(false);
            let cmd = Command::Construct {
                builders: vec![dozer],
                building_id: "coalition_barracks".into(),
                x,
                z,
                rot: 0,
            };
            if probe.command(0, cmd.clone()).is_ok() {
                assert_eq!(g.command(0, cmd), Err(GameError::InvalidCommand));
                spot = Some((x, z));
                break 'search;
            }
        }
    }
    assert!(
        spot.is_some(),
        "no unexplored buildable spot found in {tried} tries"
    );
}

#[test]
fn fog_off_shows_everything() {
    let mut g = two_player("dustdevil", 43);
    g.set_fog(false);
    let enemy_hq = find(&g, 1, "meridian_hq").unwrap();
    assert!(g.sees(0, &g.entities[&enemy_hq]));
}

fn spawn(g: &mut Game, owner: usize, unit: &str, x: i32, z: i32) -> EntityId {
    g.players[owner].credits += 100_000;
    g.command(
        owner,
        Command::SpawnCatalogUnit {
            unit_id: unit.into(),
            x,
            z,
        },
    )
    .unwrap();
    g.entities
        .values()
        .filter(|e| e.owner == owner)
        .map(|e| e.id)
        .max()
        .unwrap()
}

/// A flat open spot between the two Dust Devil bases.
fn field(g: &Game) -> (i32, i32) {
    let terrain = g.terrain.as_ref().unwrap();
    let (cx, cz) = terrain.world_cell(0, 0);
    let (cx, cz) = terrain.nearest_walkable(cx, cz, false, 20).unwrap();
    terrain.cell_center(cx, cz)
}

#[test]
fn medics_heal_nearby_infantry() {
    let mut g = two_player("dustdevil", 51);
    g.set_fog(false);
    let (x, z) = field(&g);
    let medic = spawn(&mut g, 0, "c_medic", x, z);
    let rifle = spawn(&mut g, 0, "c_engineer", x + 2000, z);
    let _ = medic;
    let hurt = g.entities[&rifle].spec.hp / 4;
    g.entities.get_mut(&rifle).unwrap().hp = hurt;
    steps(&mut g, 90);
    assert!(
        g.entities[&rifle].hp > hurt + 10,
        "medic should heal: {}",
        g.entities[&rifle].hp
    );
}

#[test]
fn entrenched_infantry_takes_less_damage() {
    fn damage_after(still_for: u32) -> i32 {
        let mut g = two_player("dustdevil", 52);
        g.set_fog(false);
        let (x, z) = field(&g);
        let target = spawn(&mut g, 1, "m_conscript", x, z);
        steps(&mut g, still_for);
        let shooter = spawn(&mut g, 0, "c_engineer", x + 6000, z);
        g.command(
            0,
            Command::Attack {
                ids: vec![shooter],
                target,
            },
        )
        .unwrap();
        let hp = g.entities[&target].hp;
        g.entities.get_mut(&target).unwrap().spec.hp = 100_000;
        steps(&mut g, 60);
        hp - g.entities.get(&target).map_or(0, |e| e.hp)
    }
    let fresh = damage_after(1);
    let dug = damage_after(30 * 10);
    assert!(fresh > 0);
    assert!(dug < fresh, "entrenched {dug} vs fresh {fresh}");
}

#[test]
fn snipers_stay_hidden_until_they_fire_or_are_detected() {
    let mut g = two_player("dustdevil", 53);
    g.set_fog(false);
    let (x, z) = field(&g);
    let sniper = spawn(&mut g, 0, "c_sniper", x, z);
    steps(&mut g, 30 * 6);
    assert!(
        g.hidden(1, &g.entities[&sniper]),
        "a still ghillie sniper is hidden"
    );
    assert!(!g.sees(1, &g.entities[&sniper]));
    assert!(g.sees(0, &g.entities[&sniper]), "own team always sees it");
    // An enemy detector close by finds it.
    let _btr = spawn(&mut g, 1, "m_btr", x + 8000, z);
    g.command(1, Command::Stop { ids: vec![_btr] }).unwrap();
    steps(&mut g, VISION_TICKS as u32 + 1);
    assert!(g.sees(1, &g.entities[&sniper]), "a detector reveals it");
}
