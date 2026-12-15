//! Jets on airfield pads, fixed-wing orbits and kamikaze drones.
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
                    faction: Faction::Meridian,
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

fn steps(g: &mut Game, n: u32) {
    for _ in 0..n {
        g.step();
    }
}

fn field(g: &Game) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(0, 0);
    let (cx, cz) = t.nearest_walkable(cx, cz, false, 20).unwrap();
    t.cell_center(cx, cz)
}

/// An airfield with power and tech, ready to build jets.
fn airbase(g: &mut Game) -> EntityId {
    let (x, z) = field(g);
    for (i, b) in ["coalition_power", "coalition_power", "coalition_tech"]
        .iter()
        .enumerate()
    {
        spawn(g, 0, b, x - 30_000 + i as i32 * 12_000, z + 30_000);
    }
    spawn(g, 0, "coalition_airfield", x - 20_000, z)
}

fn train(g: &mut Game, building: EntityId, unit: &str) -> Result<(), GameError> {
    g.command(
        0,
        Command::Train {
            building,
            unit_id: unit.into(),
        },
    )
}

fn jets(g: &Game) -> Vec<EntityId> {
    g.entities
        .values()
        .filter(|e| e.owner == 0 && e.catalog_id.as_deref() == Some("c_raptor"))
        .map(|e| e.id)
        .collect()
}

#[test]
fn jets_park_on_four_pads() {
    let mut g = game(81);
    let field = airbase(&mut g);
    steps(&mut g, 2);
    for _ in 0..4 {
        train(&mut g, field, "c_raptor").unwrap();
    }
    assert!(train(&mut g, field, "c_raptor").is_err(), "only four pads");
    steps(&mut g, 30 * 80);
    let js = jets(&g);
    assert_eq!(js.len(), 4);
    let mut pads: Vec<u8> = js.iter().map(|id| g.entities[id].home.unwrap().1).collect();
    pads.sort();
    assert_eq!(pads, vec![0, 1, 2, 3]);
    for id in &js {
        let j = &g.entities[id];
        assert!(j.parked);
        assert!(j.ammo > 0 && j.ammo == j.max_ammo);
    }
}

#[test]
fn jets_scramble_spend_ammo_and_come_home_to_rearm() {
    let mut g = game(82);
    let field = airbase(&mut g);
    steps(&mut g, 2);
    train(&mut g, field, "c_raptor").unwrap();
    steps(&mut g, 30 * 20);
    let jet = jets(&g)[0];
    let full = g.entities[&jet].max_ammo;
    let (x, z) = (g.entities[&field].x, g.entities[&field].z);
    let heli = spawn(&mut g, 1, "m_hind", x + 40_000, z);
    {
        let h = g.entities.get_mut(&heli).unwrap();
        h.spec.hp = 1_000_000;
        h.hp = 1_000_000;
        h.spec.damage = 0;
    }
    let mut left_pad = false;
    let mut low = full;
    for _ in 0..30 * 90 {
        g.step();
        let j = &g.entities[&jet];
        left_pad |= !j.parked;
        low = low.min(j.ammo);
    }
    assert!(left_pad, "the jet should scramble");
    assert!(low < full, "shots cost ammunition");
    assert!(g.entities[&heli].hp < 1_000_000);
    // Remove the threat; the jet lands and rearms.
    g.entities.remove(&heli);
    steps(&mut g, 30 * 60);
    let j = &g.entities[&jet];
    assert!(j.parked);
    assert_eq!(j.ammo, full);
}

#[test]
fn parked_jets_can_be_hit_from_the_ground() {
    let mut g = game(83);
    let field = airbase(&mut g);
    steps(&mut g, 2);
    train(&mut g, field, "c_raptor").unwrap();
    steps(&mut g, 30 * 20);
    let jet = jets(&g)[0];
    assert!(!airborne(&g.entities[&jet]));
    let (x, z) = (g.entities[&jet].x, g.entities[&jet].z);
    let rifle = spawn(&mut g, 1, "m_conscript", x + 8000, z);
    g.command(
        1,
        Command::Attack {
            ids: vec![rifle],
            target: jet,
        },
    )
    .unwrap();
    let hp = g.entities[&jet].hp;
    let mut low = hp;
    for _ in 0..60 {
        g.step();
        low = low.min(g.entities.get(&jet).map_or(0, |j| j.hp));
    }
    assert!(low < hp, "a rifle reaches a jet on the ground");
}

#[test]
fn kamikaze_drones_are_spent() {
    let mut g = game(84);
    let (x, z) = field(&g);
    let target = spawn(&mut g, 1, "m_t90", x, z);
    g.entities.get_mut(&target).unwrap().spec.damage = 0;
    let fpv = spawn(&mut g, 0, "a_fpv", x + 15_000, z);
    g.command(
        0,
        Command::Attack {
            ids: vec![fpv],
            target,
        },
    )
    .unwrap();
    let hp = g.entities[&target].hp;
    steps(&mut g, 30 * 8);
    assert!(!g.entities.contains_key(&fpv));
    assert!(g.entities[&target].hp < hp);
}

#[test]
fn gunships_circle_instead_of_hovering() {
    let mut g = game(85);
    let (x, z) = field(&g);
    let gunship = spawn(&mut g, 0, "c_gunship", x, z);
    let mut spots = std::collections::BTreeSet::new();
    for _ in 0..90 {
        g.step();
        let e = &g.entities[&gunship];
        spots.insert((e.x / 1000, e.z / 1000));
    }
    assert!(spots.len() > 5, "idle gunship should orbit: {spots:?}");
}

#[test]
fn a_jet_without_an_airfield_is_lost() {
    let mut g = game(86);
    let (x, z) = field(&g);
    let jet = spawn(&mut g, 0, "c_raptor", x, z);
    steps(&mut g, 30 * 45);
    assert!(!g.entities.contains_key(&jet));
}
