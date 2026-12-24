//! Per-unit upgrades, their perks and the tech-tree prerequisites.
use faultline_core::*;

fn game(seed: u32) -> Game {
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
                    faction: Faction::Ashfall,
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

fn research(g: &mut Game, building: EntityId, id: &str) -> Result<(), GameError> {
    g.players[0].credits += 10_000;
    g.command(
        0,
        Command::Upgrade {
            building,
            upgrade_id: id.into(),
        },
    )
}

#[test]
fn unit_upgrades_change_how_a_unit_plays() {
    let c = GameCatalog::embedded();
    for f in ["coalition", "meridian", "ashfall", "uk", "russia", "korea"] {
        assert!(!c.unit_upgrades(f).is_empty(), "{f}");
        for u in c.unit_upgrades(f) {
            let id = u["id"].as_str().unwrap();
            assert!(c.upgrade(id).is_some(), "{id} indexed");
            // The crewless force has its own tech tree.
            if c.unit(u["unit"].as_str().unwrap()).unwrap()["gen"] == "c_auto" {
                continue;
            }
            assert!(
                ["aps", "era", "ammo", "det", "spy"].iter().any(|k| !u[*k].is_null()),
                "{id} is only a stat bump"
            );
            for role in [&u["bld"], &u["req"]].into_iter().filter_map(|r| r.as_str()) {
                assert!(c.building(&format!("{f}_{role}")).is_some(), "{id} needs a {role}");
            }
        }
    }
}

#[test]
fn unit_upgrade_touches_only_its_unit() {
    let mut g = game(11);
    let (x, z) = field(&g);
    let factory = spawn(&mut g, 0, "coalition_factory", x, z);
    let abrams = spawn(&mut g, 0, "c_abrams", x + 9000, z);
    let bradley = spawn(&mut g, 0, "c_bradley", x + 9000, z + 4000);
    research(&mut g, factory, "uu_c_bradley_1").unwrap();
    steps(&mut g, 30 * 60);
    assert!(g.players[0].upgrades.contains("uu_c_bradley_1"));
    assert!(g.entities[&bradley].perks.era);
    assert_eq!(g.entities[&abrams].perks, Perks::default());
    // Bradleys made later carry it too.
    let late = spawn(&mut g, 0, "c_bradley", x + 9000, z + 8000);
    assert!(g.entities[&late].perks.era);
}

#[test]
fn tier_two_needs_the_advanced_building() {
    let mut g = game(12);
    let (x, z) = field(&g);
    let factory = spawn(&mut g, 0, "coalition_factory", x, z);
    let abrams = spawn(&mut g, 0, "c_abrams", x + 9000, z);
    assert!(research(&mut g, factory, "uu_c_abrams_2").is_err());
    let u = GameCatalog::embedded().upgrade("uu_c_abrams_2").unwrap();
    assert!(g
        .upgrade_blocker(0, u)
        .unwrap()
        .contains("Joint Ops Center"));
    spawn(&mut g, 0, "coalition_tech", x + 16000, z + 16000);
    assert!(g.upgrade_blocker(0, u).is_none());
    research(&mut g, factory, "uu_c_abrams_2").unwrap();
    steps(&mut g, 30 * 70);
    assert!(g.entities[&abrams].perks.aps);
}

#[test]
fn signature_upgrades_belong_to_one_general() {
    let mut g = game(13);
    let (x, z) = field(&g);
    spawn(&mut g, 0, "coalition_tech", x, z);
    let u = GameCatalog::embedded().upgrade("uu_c_b21_2").unwrap();
    g.players[0].general = "c_armor".into();
    assert!(g.upgrade_blocker(0, u).unwrap().starts_with("Only under"));
    g.players[0].general = "c_air".into();
    assert!(g.upgrade_blocker(0, u).is_none());
}

#[test]
fn faction_upgrades_chain() {
    let mut g = game(13);
    let (x, z) = field(&g);
    let barracks = spawn(&mut g, 0, "coalition_barracks", x, z);
    assert!(
        research(&mut g, barracks, "u_c_optics").is_err(),
        "Thermal Optics needs Ceramic Plates"
    );
    research(&mut g, barracks, "u_c_plates").unwrap();
    steps(&mut g, 30 * 35);
    research(&mut g, barracks, "u_c_optics").unwrap();
}

#[test]
fn bots_buy_unit_upgrades() {
    // Over a few seeds, bots that field an army research unit upgrades.
    let mut bought = 0;
    for seed in [16, 17, 18] {
        let mut g = game(seed);
        while !g.over && g.tick < 30 * 60 * 20 {
            g.ai_step(0, 2).unwrap();
            g.ai_step(1, 2).unwrap();
            g.step();
        }
        bought += g
            .players
            .iter()
            .flat_map(|p| p.upgrades.iter())
            .filter(|u| u.starts_with("uu_"))
            .count();
    }
    assert!(bought > 0, "bots never bought a unit upgrade");
}
