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
fn every_unit_has_two_upgrades_bought_where_it_is_made() {
    let c = GameCatalog::embedded();
    for f in ["coalition", "meridian", "ashfall"] {
        let roles: Vec<&str> = c.raw()["buildings"]
            .as_object()
            .unwrap()
            .values()
            .filter(|b| b["f"] == f)
            .filter_map(|b| b["role"].as_str())
            .collect();
        for (id, u) in c.raw()["units"].as_object().unwrap() {
            // Kit variants share the upgrades of the unit they are made from.
            if u["f"] != f || u["kind"] != "unit" || u["variant"].is_string() {
                continue;
            }
            let ups: Vec<_> = c
                .unit_upgrades(f)
                .iter()
                .filter(|x| x["unit"] == id.as_str())
                .collect();
            assert_eq!(ups.len(), 2, "{id}");
            for (i, x) in ups.iter().enumerate() {
                let uid = x["id"].as_str().unwrap();
                assert!(c.upgrade(uid).is_some(), "{uid} indexed");
                assert!(
                    roles.contains(&x["bld"].as_str().unwrap()),
                    "{uid} bought at a {f} building"
                );
                let cost = x["cost"].as_f64().unwrap();
                assert!((300.0..=2200.0).contains(&cost), "{uid} cost {cost}");
                assert!(
                    !x["name"].as_str().unwrap().is_empty()
                        && !x["desc"].as_str().unwrap().is_empty()
                );
                if i == 1 {
                    assert_eq!(x["needs"], format!("uu_{id}_1").as_str());
                    assert!(roles.contains(&x["req"].as_str().unwrap()));
                }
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
    let (a_dmg, b_dmg) = (
        g.entities[&abrams].spec.damage,
        g.entities[&bradley].spec.damage,
    );
    let heavy = g.entities[&abrams].spec.heavy_milli;
    research(&mut g, factory, "uu_c_abrams_1").unwrap();
    steps(&mut g, 30 * 60);
    assert!(g.players[0].upgrades.contains("uu_c_abrams_1"));
    assert_eq!(
        g.entities[&abrams].spec.damage,
        (f64::from(a_dmg) * 1.15).round() as i32
    );
    assert_eq!(
        g.entities[&abrams].spec.heavy_milli,
        (f64::from(heavy) * 1.15).round() as i32
    );
    assert_eq!(g.entities[&bradley].spec.damage, b_dmg);
    // New Abrams come out upgraded too.
    g.command(
        0,
        Command::Train {
            building: factory,
            unit_id: "c_abrams".into(),
        },
    )
    .unwrap();
    steps(&mut g, 30 * 30);
    let fresh = g
        .entities
        .values()
        .filter(|e| e.owner == 0 && e.catalog_id.as_deref() == Some("c_abrams") && e.id != abrams)
        .last()
        .expect("trained");
    assert_eq!(fresh.spec.damage, g.entities[&abrams].spec.damage);
}

#[test]
fn tier_two_needs_tier_one_and_the_advanced_building() {
    let mut g = game(12);
    let (x, z) = field(&g);
    let factory = spawn(&mut g, 0, "coalition_factory", x, z);
    assert!(
        research(&mut g, factory, "uu_c_abrams_2").is_err(),
        "needs tier I"
    );
    research(&mut g, factory, "uu_c_abrams_1").unwrap();
    steps(&mut g, 30 * 60);
    assert!(
        research(&mut g, factory, "uu_c_abrams_2").is_err(),
        "needs a Joint Ops Center"
    );
    let u = GameCatalog::embedded().upgrade("uu_c_abrams_2").unwrap();
    assert!(g
        .upgrade_blocker(0, u)
        .unwrap()
        .contains("Joint Ops Center"));
    spawn(&mut g, 0, "coalition_tech", x + 16000, z + 16000);
    assert!(g.upgrade_blocker(0, u).is_none());
    research(&mut g, factory, "uu_c_abrams_2").unwrap();
    steps(&mut g, 30 * 70);
    assert!(g.players[0].upgrades.contains("uu_c_abrams_2"));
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
fn perks_from_upgrades() {
    let mut g = game(14);
    let (x, z) = field(&g);
    let factory = spawn(&mut g, 0, "coalition_factory", x, z);
    let bradley = spawn(&mut g, 0, "c_bradley", x + 9000, z);
    let humvee = spawn(&mut g, 0, "c_humvee", x + 9000, z + 4000);
    assert_eq!(g.entities[&bradley].perks, Perks::default());
    research(&mut g, factory, "uu_c_bradley_1").unwrap();
    steps(&mut g, 30 * 60);
    research(&mut g, factory, "uu_c_humvee_1").unwrap();
    steps(&mut g, 30 * 60);
    assert!(g.entities[&bradley].perks.era);
    let p = g.entities[&humvee].perks;
    assert_eq!(p.taken(DamageKind::Bullet, false), 700);
    assert_eq!(p.taken(DamageKind::Cannon, false), 1000);
    // Units made later carry the perk too.
    let late = spawn(&mut g, 0, "c_bradley", x + 9000, z + 8000);
    assert!(g.entities[&late].perks.era);
}

#[test]
fn hauler_capacity_and_self_repair() {
    let mut g = game(15);
    let (x, z) = field(&g);
    let hq = g
        .entities
        .values()
        .find(|e| e.owner == 0 && e.catalog_id.as_deref() == Some("coalition_hq"))
        .map(|e| e.id)
        .expect("hq");
    let tech = spawn(&mut g, 0, "coalition_tech", x, z);
    let _ = tech;
    // Haulers are also trained at the Logistics Hub, which sells their upgrades.
    let depot = spawn(&mut g, 0, "coalition_depot", x - 14_000, z);
    let chinook = spawn(&mut g, 0, "c_chinook", x + 9000, z);
    let base = g.entities[&chinook].cargo_capacity;
    research(&mut g, depot, "uu_c_chinook_1").unwrap();
    steps(&mut g, 30 * 60);
    research(&mut g, depot, "uu_c_chinook_2").unwrap();
    steps(&mut g, 30 * 70);
    assert_eq!(g.entities[&chinook].cargo_capacity, base * 125 / 100);
    let dozer = spawn(&mut g, 0, "c_dozer", x + 9000, z + 5000);
    research(&mut g, hq, "uu_c_dozer_1").unwrap();
    steps(&mut g, 30 * 60);
    research(&mut g, hq, "uu_c_dozer_2").unwrap();
    steps(&mut g, 30 * 70);
    let d = g.entities.get_mut(&dozer).unwrap();
    assert!(d.perks.regen);
    d.hp = d.spec.hp / 2;
    let before = d.hp;
    steps(&mut g, 30 * 10);
    assert!(g.entities[&dozer].hp > before);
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
