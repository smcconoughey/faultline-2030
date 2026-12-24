//! The six nations: every roster resolves, national modifiers apply, and
//! France surrenders before the first shot.
use faultline_core::data::GameCatalog;
use faultline_core::*;

fn duel(a: Faction, b: Faction) -> Game {
    Game::new_on_map(
        Config {
            seed: 5,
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
        "dustdevil",
    )
    .expect("map loads")
}

#[test]
fn every_nation_roster_resolves() {
    let catalog = GameCatalog::embedded();
    for f in Faction::PLAYABLE {
        let def = catalog.faction(f.key()).expect("faction");
        for (role, list) in def["trains"].as_object().expect("trains") {
            for id in list.as_array().unwrap().iter().filter_map(|v| v.as_str()) {
                assert!(
                    UnitSpec::from_catalog(id).is_some(),
                    "{f:?} {role} trains unknown {id}"
                );
            }
        }
        for role in def["builds"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str())
        {
            let id = format!("{}_{role}", f.key());
            assert!(
                UnitSpec::from_building_catalog(&id).is_some(),
                "{f:?} builds unknown {id}"
            );
        }
        for p in def["powers"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str())
        {
            assert!(
                catalog.raw()["powers"][p].is_object(),
                "{f:?} power {p} undefined"
            );
        }
        assert_eq!(Faction::from_key(f.key()), Some(f));
    }
}

#[test]
fn nations_start_with_a_base_and_bots_build() {
    for f in [Faction::Uk, Faction::Russia, Faction::Korea] {
        let mut g = duel(f, Faction::Coalition);
        for _ in 0..30 * 120 {
            g.ai_step(0, 2).unwrap();
            g.ai_step(1, 2).unwrap();
            g.step();
        }
        let mine = g.entities.values().filter(|e| e.owner == 0).count();
        assert!(mine > 8, "{f:?} has only {mine} entities after two minutes");
        assert!(!g.players[0].defeated);
    }
}

#[test]
fn british_recruits_arrive_as_veterans() {
    let mut g = duel(Faction::Uk, Faction::Russia);
    g.players[0].credits += 100_000;
    let barracks = g
        .entities
        .values()
        .find(|e| e.owner == 0 && e.catalog_id.as_deref() == Some("uk_hq"))
        .map(|e| e.id)
        .unwrap();
    let before = *g.entities.keys().max().unwrap();
    g.command(
        0,
        Command::Train {
            building: barracks,
            unit_id: "b_man".into(),
        },
    )
    .unwrap();
    for _ in 0..30 * 40 {
        g.step();
        if let Some(e) = g
            .entities
            .values()
            .find(|e| e.id > before && e.catalog_id.as_deref() == Some("b_man"))
        {
            assert!(e.vet >= 1, "UK recruit rank {}", e.vet);
            return;
        }
    }
    panic!("no truck trained");
}

#[test]
fn north_korea_pays_less_for_everything() {
    let g = duel(Faction::Korea, Faction::Uk);
    let catalog = GameCatalog::embedded();
    let def = catalog.unit("k_rifle").unwrap();
    let list = def["cost"].as_f64().unwrap() as i32;
    assert!(
        g.cost_for(0, def) < list,
        "{} vs list {list}",
        g.cost_for(0, def)
    );
}

#[test]
fn france_surrenders_and_loses() {
    let mut g = duel(Faction::France, Faction::Uk);
    assert!(
        g.entities.values().all(|e| e.owner != 0),
        "France fielded something"
    );
    let mut events = Vec::new();
    for _ in 0..90 {
        g.ai_step(0, 2).unwrap();
        g.ai_step(1, 2).unwrap();
        g.step();
        events.extend(g.events.drain(..));
        if g.over {
            break;
        }
    }
    assert!(events
        .iter()
        .any(|e| matches!(e, GameEvent::Surrendered { owner: 0 })));
    assert!(g.players[0].defeated);
    assert!(g.over);
    assert_eq!(g.win_team, Some(1));
}

/// Each nation's real-world doctrine shows up in its data the same way on
/// land, in the air, at sea and in how its bot plays (see the PR notes).
#[test]
fn doctrine_shows_up_across_domains() {
    let catalog = GameCatalog::embedded();
    let unit = |id: &str| catalog.unit(id).unwrap_or_else(|| panic!("{id}"));
    // USA: stealth air superiority and Trophy-equipped armor.
    assert!(
        unit("c_raptor")["stealth"].as_f64().is_some(),
        "F-22 is stealthy"
    );
    assert!(
        unit("c_abrams")["aps"].as_f64().is_some(),
        "Abrams carries Trophy"
    );
    // UK 20-40-40: the M270 launches loitering munitions once a UK upgrade is in.
    let up = unit("b_mlrs")["swb"]["up"]
        .as_str()
        .expect("M270 drone launch");
    assert!(
        catalog.raw()["upgrades"]["uk"]
            .as_array()
            .unwrap()
            .iter()
            .any(|u| u["id"] == up),
        "{up} is a UK upgrade"
    );
    // Bots lean on their nation's doctrine: every non-safe choice has a weight,
    // and the favourite is the one the doctrine notes name.
    for (f, fav) in [
        ("coalition", "prec"),
        ("uk", "raf"),
        ("russia", "fires"),
        ("korea", "barrage"),
    ] {
        let opts = catalog.raw()["choices"][f]["opts"].as_array().unwrap();
        let best = opts
            .iter()
            .filter(|o| o["gen"].is_null()) // one general's own
            .max_by(|a, b| a["bot"].as_f64().partial_cmp(&b["bot"].as_f64()).unwrap())
            .unwrap();
        assert_eq!(best["id"], fav, "{f} bot doctrine");
    }
}

#[test]
fn china_out_builds_at_sea_and_north_korea_under_it() {
    let catalog = GameCatalog::embedded();
    let g = duel(Faction::Meridian, Faction::Coalition);
    let (cn, us) = (
        catalog.unit("m_renhai").unwrap(),
        catalog.unit("c_burke").unwrap(),
    );
    let list = |d: &serde_json::Value| d["time"].as_f64().unwrap();
    assert!(g.time_for(0, cn) / list(cn) < g.time_for(1, us) / list(us));
    let g = duel(Faction::Korea, Faction::Coalition);
    let (sango, nongo) = (
        catalog.unit("k_sango").unwrap(),
        catalog.unit("k_nongo").unwrap(),
    );
    assert!(g.time_for(0, sango) / list(sango) < g.time_for(0, nongo) / list(nongo));
}

#[test]
fn veterancy_comes_faster_to_veterans_of_war() {
    let catalog = GameCatalog::embedded();
    let xp = |f: &str| {
        catalog.faction(f).unwrap()["mods"]["xp"]["all"]
            .as_f64()
            .unwrap_or(1.0)
    };
    assert!(xp("russia") > 1.0, "Russia is battle-hardened");
    assert!(xp("meridian") < 1.0, "the PLA has not fought since 1979");
}

#[test]
fn russian_engineer_vehicle_repairs_vehicles_around_it() {
    let mut g = duel(Faction::Russia, Faction::Coalition);
    g.set_fog(false);
    let (hx, hz) = g
        .entities
        .values()
        .find(|e| e.owner == 0 && e.kind == EntityKind::Building)
        .map(|e| (e.x, e.z))
        .unwrap();
    let mut spawn = |g: &mut Game, id: &str, x: i32, z: i32| {
        g.players[0].credits += 100_000;
        g.command(0, Command::SpawnCatalogUnit { unit_id: id.into(), x, z }).unwrap();
        *g.entities.keys().max().unwrap()
    };
    // Well clear of the base, whose buildings patch up units on their own.
    let (x, z) = (hx - hx.signum() * 45_000, hz - hz.signum() * 45_000);
    spawn(&mut g, "r_imr", x, z);
    let tank = spawn(&mut g, "r_t72", x + 4_000, z + 3_000);
    for _ in 0..30 {
        g.step();
    }
    let hp = g.entities[&tank].spec.hp / 2;
    g.entities.get_mut(&tank).unwrap().hp = hp;
    for _ in 0..30 * 15 {
        g.step();
        g.drain_events();
    }
    assert!(g.entities[&tank].hp > hp + hp / 4, "the IMR-3M crew mends the tank beside it unasked: {} of {}", g.entities[&tank].hp, hp * 2);
}
