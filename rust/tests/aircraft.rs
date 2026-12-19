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

/// Turning radius of the path through three points, metres (circumcircle).
fn turn_circle(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> f64 {
    let (ab, bc, ca) = (
        ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt(),
        ((b.0 - c.0).powi(2) + (b.1 - c.1).powi(2)).sqrt(),
        ((c.0 - a.0).powi(2) + (c.1 - a.1).powi(2)).sqrt(),
    );
    let area2 = ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)).abs();
    if area2 < 1e-6 {
        f64::INFINITY
    } else {
        ab * bc * ca / (2.0 * area2)
    }
}

/// Smallest turning circle flown over `secs`, sampled once a second.
fn tightest_turn(g: &mut Game, id: EntityId, secs: u32) -> f64 {
    let mut pts = Vec::new();
    for _ in 0..secs {
        steps(g, 30);
        let Some(e) = g.entities.get(&id) else { break };
        if e.parked {
            break;
        }
        pts.push((e.x as f64 / 1000.0, e.z as f64 / 1000.0));
    }
    pts.windows(3)
        .map(|w| turn_circle(w[0], w[1], w[2]))
        .fold(f64::INFINITY, f64::min)
}

#[test]
fn planes_fly_wide_circles_not_round_their_tail() {
    // An idle gunship, a Reaper drone and a jet with no airfield circling HQ.
    for (seed, unit, min_r) in [(91, "c_gunship", 12.0), (92, "c_reaper", 12.0), (93, "c_raptor", 26.0)] {
        let mut g = game(seed);
        let (x, z) = field(&g);
        let id = spawn(&mut g, 0, unit, x, z);
        let r = tightest_turn(&mut g, id, 30);
        assert!(r >= min_r, "{unit} turned on a {r:.1} m circle");
    }
}

#[test]
fn planes_never_turn_on_the_spot() {
    // A jet sent to a point right behind it has to bank round.
    let mut g = game(94);
    let (x, z) = field(&g);
    let jet = spawn(&mut g, 0, "c_raptor", x, z);
    g.command(0, Command::Move { ids: vec![jet], x, z: z + 60_000 }).unwrap();
    steps(&mut g, 45);
    g.command(0, Command::Move { ids: vec![jet], x, z: z - 20_000 }).unwrap();
    let mut prev = g.entities[&jet].tac.face;
    for _ in 0..90 {
        g.step();
        let f = g.entities[&jet].tac.face;
        let dot = (prev.0 as i64 * f.0 as i64 + prev.1 as i64 * f.1 as i64) as f64 / 1e6;
        // 38 m/s on a 30 m circle: about 2.4 degrees a tick.
        assert!(dot > 0.995, "jet snapped round {dot}");
        prev = f;
    }
}

/// Fly `unit` for `ticks` after `order` and check every tick that it moved
/// forward (no hovering) and that its track turned no faster than the
/// airframe can (no flicking round on the spot). Returns the positions.
fn fly_checked(unit: &str, seed: u32, order: &str, ticks: u32) -> Vec<(i32, i32)> {
    let mut g = game(seed);
    let (x, z) = field(&g);
    let id = spawn(&mut g, 0, unit, x, z);
    let target = spawn(&mut g, 1, "m_t90", x + 90_000, z + 30_000);
    {
        let t = g.entities.get_mut(&target).unwrap();
        t.spec.hp = 10_000_000;
        t.hp = 10_000_000;
        t.spec.damage = 0;
    }
    match order {
        "attack" => g.command(0, Command::Attack { ids: vec![id], target }).unwrap(),
        "move" => g.command(0, Command::Move { ids: vec![id], x: x + 120_000, z: z - 40_000 }).unwrap(),
        _ => {}
    }
    let speed = g.entities[&id].spec.speed_milli as f64 / 30.0;
    let mut pts = vec![(g.entities[&id].x, g.entities[&id].z)];
    for t in 0..ticks {
        g.step();
        let Some(e) = g.entities.get(&id) else { break };
        let p = (e.x, e.z);
        let q = *pts.last().unwrap();
        let step = (((p.0 - q.0) as f64).powi(2) + ((p.1 - q.1) as f64).powi(2)).sqrt();
        assert!(step > speed * 0.5, "{unit} {order}: stalled in the air at tick {t} ({step:.0} mm)");
        if pts.len() >= 2 {
            let o = pts[pts.len() - 2];
            let (ax, az) = ((q.0 - o.0) as f64, (q.1 - o.1) as f64);
            let (bx, bz) = ((p.0 - q.0) as f64, (p.1 - q.1) as f64);
            let cos = (ax * bx + az * bz) / ((ax * ax + az * az).sqrt() * (bx * bx + bz * bz).sqrt());
            // Turn rate: at most about 1/0.8 s at normal, 2.5x in a
            // kamikaze's terminal dive; allow rounding on short steps.
            assert!(cos > 0.97, "{unit} {order}: track snapped round at tick {t} (cos {cos:.3})");
        }
        pts.push(p);
    }
    pts
}

#[test]
fn fixed_wing_aircraft_always_fly_nose_first() {
    // The Orlan has no weapon, so its attack order flies it right over the
    // target; the Typhoon makes air-to-air passes against a tank it can't
    // hit; the Reaper circles to shoot; the cargo plane overflies.
    for (seed, unit) in [(95, "r_orlan"), (96, "b_typhoon"), (97, "c_reaper"), (98, "c_cargo"), (99, "m_wingloong")] {
        for order in ["idle", "move", "attack"] {
            fly_checked(unit, seed, order, 30 * 40);
        }
    }
}

#[test]
fn loitering_munitions_circle_while_they_wait() {
    // A Shahed or Lancet left idle loiters over the spot instead of
    // hanging still in the air.
    for (seed, unit) in [(101, "a_shahed"), (102, "r_lancet"), (103, "c_switch")] {
        let pts = fly_checked(unit, seed, "idle", 30 * 30);
        let (x0, z0) = pts[0];
        let far = pts
            .iter()
            .map(|p| (((p.0 - x0) as f64).powi(2) + ((p.1 - z0) as f64).powi(2)).sqrt() / 1000.0)
            .fold(0.0, f64::max);
        assert!(far > 10.0 && far < 70.0, "{unit} should circle near where it was left, went {far:.0} m");
    }
}

#[test]
fn neighbouring_drones_fly_apart() {
    // Three drones left side by side circle on different rings.
    let mut g = game(104);
    let (x, z) = field(&g);
    let ids: Vec<EntityId> = (0..3).map(|k| spawn(&mut g, 0, "c_reaper", x + k * 2000, z)).collect();
    steps(&mut g, 30 * 30);
    let mut close = 0;
    for _ in 0..30 * 20 {
        g.step();
        let p: Vec<(i32, i32)> = ids.iter().map(|id| (g.entities[id].x, g.entities[id].z)).collect();
        for i in 0..3 {
            for j in i + 1..3 {
                let d = (((p[i].0 - p[j].0) as f64).powi(2) + ((p[i].1 - p[j].1) as f64).powi(2)).sqrt();
                if d < 3000.0 {
                    close += 1;
                }
            }
        }
    }
    assert!(close < 30 * 3, "drones flew on top of each other for {close} ticks");
}
