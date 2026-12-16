//! Weapon side effects and auras: crew shock, suppression, grenades,
//! laser heat, cover, command aura, jamming, concealment and cyber takeover.
use faultline_core::*;

fn game(a: Faction, b: Faction) -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 9,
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
    g.players[owner].credits -= 100_000;
    *g.entities.keys().max().unwrap()
}

fn field(g: &Game) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(0, 40_000);
    let (cx, cz) = t.nearest_walkable(cx, cz, false, 30).unwrap();
    t.cell_center(cx, cz)
}

fn run(g: &mut Game, ticks: u32) -> Vec<GameEvent> {
    let mut out = Vec::new();
    for _ in 0..ticks {
        g.step();
        out.extend(g.events.drain(..));
    }
    out
}

fn harmless(g: &mut Game, id: EntityId) {
    g.entities.get_mut(&id).unwrap().spec.damage = 0;
}

#[test]
fn kornet_hit_shocks_the_crew() {
    let mut g = game(Faction::Meridian, Faction::Coalition);
    let (x, z) = field(&g);
    let k = spawn(&mut g, 0, "m_kornet", x, z);
    let t = spawn(&mut g, 1, "c_humvee", x + 15000, z);
    harmless(&mut g, t);
    g.command(
        0,
        Command::Attack {
            ids: vec![k],
            target: t,
        },
    )
    .unwrap();
    let ev = run(&mut g, 3 * TICKS_PER_SECOND);
    assert!(ev
        .iter()
        .any(|e| matches!(e, GameEvent::Suppressed { id } if *id == t)));
}

#[test]
fn guardian_laser_heats_up_on_one_target() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let (x, z) = field(&g);
    let gd = spawn(&mut g, 0, "c_guardian", x, z);
    let t = spawn(&mut g, 1, "m_armata", x + 15000, z);
    harmless(&mut g, t);
    g.entities.get_mut(&t).unwrap().hp = 1_000_000;
    g.entities.get_mut(&t).unwrap().spec.hp = 1_000_000;
    g.command(
        0,
        Command::Attack {
            ids: vec![gd],
            target: t,
        },
    )
    .unwrap();
    let mut hits = Vec::new();
    let mut last = 1_000_000;
    for _ in 0..4 * TICKS_PER_SECOND {
        g.step();
        g.events.clear();
        let hp = g.entities[&t].hp;
        if hp < last {
            hits.push(last - hp);
            last = hp;
        }
    }
    assert!(hits.len() >= 6, "{hits:?}");
    assert!(hits[5] > hits[0], "later shots hit harder: {hits:?}");
}

#[test]
fn raider_lobs_grenades_into_infantry() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let (x, z) = field(&g);
    let r = spawn(&mut g, 0, "c_ranger", x, z);
    let t = spawn(&mut g, 1, "m_conscript", x + 8000, z);
    harmless(&mut g, t);
    let ev = run(&mut g, 3 * TICKS_PER_SECOND);
    assert!(ev.iter().any(|e| matches!(e, GameEvent::Fired { by, kind: DamageKind::Arty, round, .. } if *by == r && *round > 0)));
    let ev = run(&mut g, 8 * TICKS_PER_SECOND);
    assert!(
        !ev.iter()
            .any(|e| matches!(e, GameEvent::Fired { by, kind: DamageKind::Arty, .. } if *by == r)),
        "14 s cooldown"
    );
}

#[test]
fn auras_cover_command_and_jam() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let (x, z) = field(&g);
    spawn(&mut g, 0, "c_engineer", x, z);
    let inf = spawn(&mut g, 0, "c_javelin", x + 3000, z);
    spawn(&mut g, 0, "c_jammer", x, z + 4000);
    let foe = spawn(&mut g, 1, "m_conscript", x + 6000, z + 9000);
    spawn(&mut g, 1, "m_command", x + 9000, z + 10000);
    let mate = spawn(&mut g, 1, "m_t90", x + 12000, z + 10000);
    for id in [foe, mate] {
        harmless(&mut g, id);
    }
    run(&mut g, TICKS_PER_SECOND);
    let tick = g.tick;
    assert!(
        g.entities[&inf].tac.cover_until > tick,
        "engineer covers infantry"
    );
    assert!(
        g.entities[&mate].tac.cmd_until > tick,
        "command vehicle aura"
    );
    assert!(
        g.entities[&foe].jam_until > tick,
        "jammer reaches the enemy"
    );
}

#[test]
fn jammer_van_hides_friends() {
    let mut g = game(Faction::Ashfall, Faction::Coalition);
    let (x, z) = field(&g);
    spawn(&mut g, 0, "a_van", x, z);
    let u = spawn(&mut g, 0, "a_technical", x + 4000, z);
    harmless(&mut g, u);
    run(&mut g, 2 * TICKS_PER_SECOND);
    let e = g.entities[&u].clone();
    assert!(g.hidden(1, &e));
}

#[test]
fn cyber_specialist_takes_over_a_building() {
    let mut g = game(Faction::Meridian, Faction::Coalition);
    let (x, z) = field(&g);
    let h = spawn(&mut g, 0, "m_hacker", x, z);
    let b = spawn(&mut g, 1, "coalition_barracks", x + 16000, z);
    let before = g.players[1].credits;
    g.command(
        0,
        Command::Attack {
            ids: vec![h],
            target: b,
        },
    )
    .unwrap();
    let ev = run(&mut g, 20 * TICKS_PER_SECOND);
    assert!(ev
        .iter()
        .any(|e| matches!(e, GameEvent::Siphoned { victim: 1, .. })));
    assert!(g.players[1].credits < before);
    assert_eq!(g.entities[&b].owner, 0, "barracks changed sides");
}

fn hurt_and_wait(g: &mut Game, id: EntityId, secs: u32) -> (i32, i32) {
    let max = g.entities[&id].spec.hp;
    g.entities.get_mut(&id).unwrap().hp = max / 2;
    run(g, secs * TICKS_PER_SECOND);
    (g.entities[&id].hp, max)
}

#[test]
fn medics_engineers_and_brem_heal() {
    for (f, healer, patient) in [
        (Faction::Coalition, "c_medic", "c_javelin"),
        (Faction::Coalition, "c_engineer", "c_bradley"),
        (Faction::Meridian, "m_brem", "m_t90"),
        (Faction::Ashfall, "a_medic", "a_militia"),
    ] {
        let mut g = game(f, Faction::Ashfall);
        let (x, z) = field(&g);
        spawn(&mut g, 0, healer, x, z);
        let p = spawn(&mut g, 0, patient, x + 4000, z);
        let (hp, max) = hurt_and_wait(&mut g, p, 4);
        assert!(hp > max / 2, "{healer} heals {patient}: {hp}/{max}");
    }
}

#[test]
fn bases_patch_up_units_and_builders_repair_buildings() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let (x, z) = field(&g);
    spawn(&mut g, 0, "coalition_factory", x, z);
    let u = spawn(&mut g, 0, "c_humvee", x + 12000, z);
    let (hp, max) = hurt_and_wait(&mut g, u, 12);
    assert!(hp > max / 2, "factory repairs units nearby: {hp}/{max}");
    let b = spawn(&mut g, 0, "coalition_barracks", x - 20000, z);
    spawn(&mut g, 0, "c_dozer", x - 30000, z);
    let (hp, max) = hurt_and_wait(&mut g, b, 15);
    assert!(hp > max / 2, "idle dozer repairs the barracks: {hp}/{max}");
}
