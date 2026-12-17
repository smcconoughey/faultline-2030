//! Work-order rules ported from sim.js: jamming, HARM, decoy salvos against
//! C-RAM magazines, sapper charges, the tech gate, haulers and wall sliding.
use faultline_core::*;

fn game(second: Faction) -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 31,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig { faction: Faction::Coalition, team: 0, starting_credits: 6000 },
                PlayerConfig { faction: second, team: 1, starting_credits: 6000 },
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
    g.command(owner, Command::SpawnCatalogUnit { unit_id: id.into(), x, z }).unwrap();
    *g.entities.keys().max().unwrap()
}

fn field(g: &Game, dx: i32) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(dx, 40_000);
    let (cx, cz) = t.nearest_walkable(cx, cz, false, 30).unwrap();
    t.cell_center(cx, cz)
}

fn steps(g: &mut Game, n: u32) {
    for _ in 0..n {
        g.step();
        g.events.clear();
    }
}

fn grant(g: &mut Game, owner: usize, id: &str) {
    g.players[owner].rank = 2;
    g.players[owner].researched_powers.insert(id.into(), true);
    let role = if g.players[owner].faction == Faction::Ashfall { "ashfall_tech" } else { "coalition_tech" };
    spawn(g, owner, role, if owner == 0 { -80_000 } else { 80_000 }, -60_000);
    if !g.players[owner].powers.iter().any(|s| s.id == id) {
        let mut slot = g.players[owner].powers[0].clone();
        slot.id = id.into();
        slot.left = 0;
        g.players[owner].powers.push(slot);
    }
    for s in &mut g.players[owner].powers {
        s.left = 0;
    }
}

fn power(g: &mut Game, owner: usize, id: &str, x: i32, z: i32) -> Result<(), GameError> {
    g.command(owner, Command::ActivatePower { power_id: id.into(), x, z })
}

#[test]
fn jamming_crashes_drones_and_silences_defenses() {
    let mut g = game(Faction::Ashfall);
    let (x, z) = field(&g, 0);
    let fpv = spawn(&mut g, 1, "a_fpv", x + 3000, z);
    g.entities.get_mut(&fpv).unwrap().spec.speed_milli = 0;
    let turret = spawn(&mut g, 1, "ashfall_turret", x - 6000, z);
    let militia = spawn(&mut g, 1, "a_militia", x, z + 5000);
    grant(&mut g, 0, "ewjam");
    power(&mut g, 0, "ewjam", x, z).unwrap();
    steps(&mut g, 30 * 3);
    assert!(g.entities.get(&fpv).is_none(), "the drone crashed");
    assert!(g.entities[&turret].emp_ticks > 0, "the turret is silenced");
    assert!(g.entities[&militia].jam_until > g.tick, "units are jammed");
}

#[test]
fn harm_strike_hunts_air_defense_and_needs_an_emitter() {
    let mut g = game(Faction::Meridian);
    let (x, z) = field(&g, 0);
    grant(&mut g, 0, "harm");
    assert!(power(&mut g, 0, "harm", x, z).is_err(), "nothing to home on");
    let aa = spawn(&mut g, 1, "m_tunguska", x, z);
    g.entities.get_mut(&aa).unwrap().spec.damage = 0;
    let hp = g.entities[&aa].hp;
    power(&mut g, 0, "harm", x, z).unwrap();
    steps(&mut g, 30 * 6);
    assert!(g.entities.get(&aa).map_or(0, |e| e.hp) < hp, "the launcher was hit");
}

/// Damage a mortar barrage does to a turret beside a C-RAM firebase.
fn mortars_past_cram(decoy_first: bool) -> i32 {
    let mut g = game(Faction::Ashfall);
    let (x, z) = field(&g, 0);
    spawn(&mut g, 0, "coalition_fb_cram", x, z);
    spawn(&mut g, 0, "coalition_power", x + 30_000, z);
    spawn(&mut g, 0, "coalition_power", x - 30_000, z);
    let turret = spawn(&mut g, 0, "coalition_turret", x + 7000, z);
    let hp = g.entities[&turret].hp;
    grant(&mut g, 1, "mortars");
    grant(&mut g, 1, "decoysalvo");
    if decoy_first {
        power(&mut g, 1, "decoysalvo", x + 7000, z).unwrap();
        steps(&mut g, 30 * 6);
    }
    power(&mut g, 1, "mortars", x + 7000, z).unwrap();
    steps(&mut g, 30 * 12);
    hp - g.entities.get(&turret).map_or(0, |e| e.hp)
}

#[test]
fn a_decoy_salvo_empties_the_magazine_for_the_real_barrage() {
    let (plain, decoyed) = (mortars_past_cram(false), mortars_past_cram(true));
    assert!(decoyed > plain, "more gets through after decoys: {decoyed} vs {plain}");
}

#[test]
fn sapper_charge_needs_the_sapper_alive() {
    for kill in [false, true] {
        let mut g = game(Faction::Ashfall);
        let (x, z) = field(&g, 0);
        let plant = spawn(&mut g, 0, "coalition_power", x, z);
        let hp = g.entities[&plant].hp;
        let sapper = spawn(&mut g, 1, "a_sapper", x + 20_000, z);
        g.command(1, Command::Attack { ids: vec![sapper], target: plant }).unwrap();
        let mut dug = false;
        for _ in 0..30 * 20 {
            g.step();
            g.events.clear();
            if !dug && g.pending.iter().any(|p| matches!(p.effect, sim::Effect::Dig { .. })) {
                dug = true;
                assert_eq!(g.entities[&plant].hp, hp, "nothing happens while it digs");
                if kill {
                    g.entities.get_mut(&sapper).unwrap().hp = 0;
                }
            }
        }
        assert!(dug, "the sapper started a tunnel");
        let lost = hp - g.entities.get(&plant).map_or(0, |e| e.hp);
        assert_eq!(lost > 0, !kill, "kill {kill}: plant lost {lost}");
    }
}

#[test]
fn third_powers_need_the_tech_building() {
    let mut g = game(Faction::Meridian);
    g.players[0].rank = 2;
    let slot = g.players[0].powers.iter().find(|s| s.tier >= 2).cloned().expect("a tier-3 power");
    g.players[0].researched_powers.insert(slot.id.clone(), true);
    assert!(g.power_locked(0, &slot), "locked without a Joint Ops Center");
    spawn(&mut g, 0, "coalition_tech", -80_000, -60_000);
    assert!(!g.power_locked(0, &slot));
}

#[test]
fn trained_haulers_go_to_work() {
    let mut g = game(Faction::Meridian);
    let depot = spawn(&mut g, 0, "coalition_depot", -70_000, -60_000);
    steps(&mut g, 5);
    let before: Vec<EntityId> = g.entities.keys().copied().collect();
    g.command(0, Command::Train { building: depot, unit_id: "c_chinook".into() }).unwrap();
    steps(&mut g, 30 * 40);
    let new = g
        .entities
        .values()
        .find(|e| !before.contains(&e.id) && e.catalog_id.as_deref() == Some("c_chinook"))
        .expect("the hauler was trained");
    assert!(matches!(new.order, Order::Haul { .. }), "it hauls without being told: {:?}", new.order);
}

#[test]
fn a_tank_driven_at_a_wall_goes_round_it() {
    let mut g = game(Faction::Meridian);
    let (x, z) = field(&g, 0);
    spawn(&mut g, 0, "coalition_power", x, z);
    let tank = spawn(&mut g, 0, "c_abrams", x - 14_000, z + 300);
    g.command(0, Command::Move { ids: vec![tank], x: x + 14_000, z: z + 300 }).unwrap();
    steps(&mut g, 30 * 25);
    let e = &g.entities[&tank];
    assert!((e.x - (x + 14_000)).abs() < 4000 && (e.z - z).abs() < 5000, "arrived, at ({}, {})", e.x - x, e.z - z);
}
