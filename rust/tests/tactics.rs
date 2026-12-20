//! Wrecks and salvage, Ashfall and Coalition unit specials, spotting,
//! marked powers, satellites and rounds in flight.
use faultline_core::*;

fn game(a: Faction, b: Faction) -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 11,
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

fn field(g: &Game, dx: i32) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(dx, 40_000);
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

fn attack(g: &mut Game, owner: usize, ids: Vec<EntityId>, target: EntityId) {
    g.command(owner, Command::Attack { ids, target }).unwrap();
}

#[test]
fn vehicles_leave_wrecks_that_armed_ashfall_salvagers_strip() {
    let mut g = game(Faction::Coalition, Faction::Ashfall);
    let (x, z) = field(&g, 0);
    let tank = spawn(&mut g, 0, "c_abrams", x, z);
    let t55 = spawn(&mut g, 1, "a_t55", x + 12_000, z);
    g.entities.get_mut(&tank).unwrap().hp = 1;
    attack(&mut g, 1, vec![t55], tank);
    run(&mut g, 60);
    assert!(!g.entities.contains_key(&tank));
    assert_eq!(g.wrecks.len(), 1, "an Abrams leaves a wreck");
    assert_eq!(
        g.wrecks[0].amount, 280,
        "a quarter of $1,100, rounded to $10"
    );
    let (dmg, hp) = (g.entities[&t55].spec.damage, g.entities[&t55].spec.hp);
    let credits = g.players[1].credits;
    g.command(
        1,
        Command::Move {
            ids: vec![t55],
            x,
            z,
        },
    )
    .unwrap();
    let ev = run(&mut g, 30 * 6);
    assert!(ev
        .iter()
        .any(|e| matches!(e, GameEvent::Salvaged { by, amount: 280, .. } if *by == t55)));
    assert!(g.players[1].credits >= credits + 280);
    assert!(g.wrecks.is_empty());
    let u = &g.entities[&t55];
    assert_eq!(u.tac.scrap, 1);
    assert!(u.spec.damage > dmg && u.spec.hp > hp, "scrap bolted on");
}

#[test]
fn cheap_and_unforced_losses_leave_no_wreck() {
    let mut g = game(Faction::Coalition, Faction::Ashfall);
    let (x, z) = field(&g, 0);
    let rifle = spawn(&mut g, 0, "c_engineer", x, z);
    let quad = spawn(&mut g, 0, "c_humvee", x + 3000, z);
    g.entities.get_mut(&rifle).unwrap().hp = 0;
    g.entities.get_mut(&quad).unwrap().hp = 0;
    run(&mut g, 2);
    assert!(g.wrecks.is_empty(), "infantry, and a vehicle nobody killed");
}

#[test]
fn militia_gets_sharper_with_each_infantry_kill_up_to_three() {
    let mut g = game(Faction::Coalition, Faction::Ashfall);
    let (x, z) = field(&g, 0);
    let mil = spawn(&mut g, 1, "a_militia", x, z);
    let base = g.entities[&mil].spec.damage;
    for i in 0..4 {
        let v = spawn(&mut g, 0, "c_engineer", x + 6000, z + i * 1500);
        g.entities.get_mut(&v).unwrap().hp = 1;
        attack(&mut g, 1, vec![mil], v);
        run(&mut g, 40);
        assert!(!g.entities.contains_key(&v));
    }
    let m = &g.entities[&mil];
    assert_eq!(m.tac.scav, 3);
    assert_eq!(m.spec.damage, base * 11 / 10 * 11 / 10 * 11 / 10);
}

#[test]
fn saboteur_charge_goes_off_when_it_dies() {
    let mut g = game(Faction::Coalition, Faction::Ashfall);
    let (x, z) = field(&g, 0);
    let sab = spawn(&mut g, 1, "a_saboteur", x, z);
    let near = spawn(&mut g, 0, "c_abrams", x + 2000, z);
    let hp = g.entities[&near].hp;
    g.entities.get_mut(&sab).unwrap().hp = 0;
    let ev = run(&mut g, 1);
    assert!(ev.iter().any(|e| matches!(e, GameEvent::Blast { .. })));
    assert!(g.entities[&near].hp < hp, "dead man's switch");
}

#[test]
fn vbied_passes_for_a_pickup_until_it_is_close() {
    let mut g = game(Faction::Coalition, Faction::Ashfall);
    let (x, z) = field(&g, 0);
    let jav = spawn(&mut g, 0, "c_abrams", x, z);
    let car = spawn(&mut g, 1, "a_vbied", x + 16_000, z);
    g.entities.get_mut(&car).unwrap().spec.damage = 0;
    run(&mut g, 30);
    assert!(
        !matches!(g.entities[&jav].order, Order::Attack { target } if target == car),
        "not picked out at 16 m"
    );
    g.entities.get_mut(&car).unwrap().x = x + 8000;
    run(&mut g, 30);
    assert!(matches!(g.entities[&jav].order, Order::Attack { target } if target == car));
}

#[test]
fn artillery_rounds_fly_and_land_later() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let (x, z) = field(&g, 0);
    let victim = spawn(&mut g, 0, "c_abrams", x, z);
    let msta = spawn(&mut g, 1, "m_msta", x, z + 40_000);
    let hp = g.entities[&victim].hp;
    attack(&mut g, 1, vec![msta], victim);
    let mut fired = None;
    for _ in 0..60 {
        g.step();
        for e in g.events.drain(..) {
            if let GameEvent::Fired {
                by, flight, round, ..
            } = e
            {
                if by == msta {
                    fired = Some((flight, round));
                }
            }
        }
        if fired.is_some() {
            break;
        }
    }
    let (flight, round) = fired.expect("fired");
    assert!(
        flight >= 30 && round > 0,
        "a round in the air for a second or more"
    );
    assert_eq!(g.entities[&victim].hp, hp, "nothing hit yet");
    assert_eq!(g.rounds.len(), 1);
    let ev = run(&mut g, flight + 1);
    assert!(ev
        .iter()
        .any(|e| matches!(e, GameEvent::RoundLanded { round: r, .. } if *r == round)));
}

#[test]
fn every_third_paladin_shell_is_guided() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let (x, z) = field(&g, 0);
    let victim = spawn(&mut g, 1, "m_t90", x, z);
    g.entities.get_mut(&victim).unwrap().spec.speed_milli = 0;
    let pal = spawn(&mut g, 0, "c_paladin", x, z - 40_000);
    attack(&mut g, 0, vec![pal], victim);
    let mut guided = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..30 * 40 {
        g.step();
        g.events.clear();
        g.entities.get_mut(&victim).map(|v| v.hp = v.spec.hp);
        for r in &g.rounds {
            if seen.insert(r.id) {
                guided.push(r.home);
            }
        }
        if guided.len() >= 6 {
            break;
        }
    }
    assert!(guided.len() >= 6, "{guided:?}");
    assert_eq!(&guided[..6], &[false, false, true, false, false, true]);
}

#[test]
fn grad_scoots_only_after_its_salvo() {
    let mut g = game(Faction::Coalition, Faction::Ashfall);
    let (x, z) = field(&g, 0);
    spawn(&mut g, 0, "coalition_fb_radar", x, z);
    spawn(&mut g, 0, "coalition_power", x + 30_000, z);
    spawn(&mut g, 0, "coalition_power", x - 30_000, z);
    let victim = spawn(&mut g, 0, "c_abrams", x + 4000, z);
    let grad = spawn(&mut g, 1, "a_grad", x + 4000, z + 36_000);
    attack(&mut g, 1, vec![grad], victim);
    let ev = run(&mut g, 30 * 4);
    assert!(ev
        .iter()
        .any(|e| matches!(e, GameEvent::Fired { by, .. } if *by == grad)));
    assert!(g.entities[&grad].tac.scoot_until > g.tick);
    assert!(
        ev.iter()
            .any(|e| matches!(e, GameEvent::CounterBattery { id, .. } if *id == grad)),
        "the radar fixes it while the salvo is still going"
    );
}

#[test]
fn himars_with_replicator_launches_switchblades() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let (x, z) = field(&g, 0);
    let victim = spawn(&mut g, 1, "m_t90", x, z);
    for i in 1..3 {
        spawn(&mut g, 1, "m_t90", x + i * 3000, z);
    }
    let him = spawn(&mut g, 0, "c_himars", x, z - 40_000);
    g.players[0].upgrades.insert("u_c_replicator".into());
    attack(&mut g, 0, vec![him], victim);
    let mut hit = std::collections::BTreeSet::new();
    let mut most = 0;
    for _ in 0..30 * 6 {
        g.step();
        most = most.max(g.entities.values().filter(|e| e.catalog_id.as_deref() == Some("c_switch")).count());
        for e in g.events.drain(..) {
            if let GameEvent::Fired { by, target, .. } = e {
                if by == him {
                    hit.insert(target);
                }
            }
        }
    }
    assert_eq!(most, 2, "two per salvo");
    assert_eq!(hit.len(), 3, "the salvo splits across the group");
}

#[test]
fn jammer_spoofs_missiles_aimed_at_covered_units() {
    let mut g = game(Faction::Coalition, Faction::Ashfall);
    let (x, z) = field(&g, 0);
    spawn(&mut g, 0, "c_jammer", x - 3000, z);
    let tank = spawn(&mut g, 0, "c_abrams", x, z);
    g.entities.get_mut(&tank).unwrap().spec.damage = 0;
    let rpgs: Vec<EntityId> = (0..6)
        .map(|i| spawn(&mut g, 1, "a_rpg", x + 14_000, z - 6000 + i * 2000))
        .collect();
    attack(&mut g, 1, rpgs, tank);
    let mut spoofed = 0;
    for _ in 0..30 * 20 {
        g.step();
        spoofed += g
            .events
            .drain(..)
            .filter(|e| matches!(e, GameEvent::Spoofed { .. }))
            .count();
        if let Some(t) = g.entities.get_mut(&tank) {
            t.hp = t.spec.hp;
        }
    }
    assert!(g.entities[&tank].tac.ecm_until > 0);
    assert!(spoofed > 0, "some missiles miss");
}

#[test]
fn humvee_pops_smoke_when_badly_hurt() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let (x, z) = field(&g, 0);
    let hv = spawn(&mut g, 0, "c_humvee", x, z);
    let buddy = spawn(&mut g, 0, "c_abrams", x + 3000, z);
    let far = spawn(&mut g, 0, "c_abrams", x + 20_000, z);
    let h = g.entities.get_mut(&hv).unwrap();
    h.hp = h.spec.hp / 2;
    let ev = run(&mut g, 11);
    assert!(ev
        .iter()
        .any(|e| matches!(e, GameEvent::Smoke { id, .. } if *id == hv)));
    assert!(g.entities[&buddy].tac.smoke_until > g.tick);
    assert_eq!(g.entities[&far].tac.smoke_until, 0);
}

#[test]
fn abrams_front_armour_only_works_from_the_front() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let (x, z) = field(&g, 0);
    let a = spawn(&mut g, 0, "c_abrams", x, z);
    let b = spawn(&mut g, 0, "c_abrams", x + 30_000, z);
    let s1 = spawn(&mut g, 1, "m_t90", x, z + 15_000);
    let s2 = spawn(&mut g, 1, "m_t90", x + 30_000, z + 15_000);
    for (id, face) in [(a, (0, 1000)), (b, (0, -1000))] {
        let e = g.entities.get_mut(&id).unwrap();
        e.tac.face = face;
        e.spec.damage = 0;
    }
    attack(&mut g, 1, vec![s1], a);
    attack(&mut g, 1, vec![s2], b);
    run(&mut g, 3);
    let lost_a = g.entities[&a].spec.hp - g.entities[&a].hp;
    let lost_b = g.entities[&b].spec.hp - g.entities[&b].hp;
    assert!(lost_a > 0 && lost_b > 0);
    assert!(lost_a < lost_b, "front {lost_a} vs rear {lost_b}");
}

#[test]
fn tunguska_proximity_fuze_hits_nearby_aircraft() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let (x, z) = field(&g, 0);
    let tg = spawn(&mut g, 1, "m_tunguska", x, z);
    let h1 = spawn(&mut g, 0, "c_apache", x + 12_000, z);
    let h2 = spawn(&mut g, 0, "c_apache", x + 14_000, z);
    for id in [h1, h2] {
        g.entities.get_mut(&id).unwrap().spec.damage = 0;
    }
    attack(&mut g, 1, vec![tg], h1);
    run(&mut g, 20);
    let h2e = &g.entities[&h2];
    assert!(
        h2e.hp < h2e.spec.hp,
        "splinters reach the second helicopter"
    );
}

#[test]
fn painters_mark_what_they_see_and_snipers_pin() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let (x, z) = field(&g, 0);
    let _ranger = spawn(&mut g, 0, "c_humvee", x, z);
    let enemy = spawn(&mut g, 1, "m_t90", x + 10_000, z);
    run(&mut g, 11);
    assert!(g.entities[&enemy].tac.painted_by(0, g.tick));
    let sniper = spawn(&mut g, 0, "c_sniper", x - 20_000, z);
    let rifle = spawn(&mut g, 1, "m_sniper", x - 20_000, z + 25_000);
    g.entities.get_mut(&rifle).unwrap().spec.hp = 10_000;
    g.entities.get_mut(&rifle).unwrap().hp = 10_000;
    attack(&mut g, 0, vec![sniper], rifle);
    run(&mut g, 30 * 3);
    let r = &g.entities[&rifle];
    assert!(r.tac.painted_by(0, g.tick) && r.tac.pin_until > 0);
}

#[test]
fn powers_can_be_marked_after_minute_fifteen() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let id = g.players[0]
        .powers
        .iter()
        .find(|s| s.id == "strike" || s.id == "barrage" || s.id == "carpet")
        .map(|s| s.id.clone())
        .expect("a markable power");
    g.players[0].credits = 10_000;
    g.players[0].rank = 2;
    assert!(g
        .command(
            0,
            Command::MarkPower {
                power_id: id.clone()
            }
        )
        .is_err());
    g.tick = MARK_AFTER_SECS * u64::from(TICKS_PER_SECOND);
    let slot = g.players[0]
        .powers
        .iter()
        .find(|s| s.id == id)
        .unwrap()
        .clone();
    if g.power_locked(0, &slot) {
        g.players[0].researched_powers.insert(id.clone(), true);
    }
    g.command(
        0,
        Command::MarkPower {
            power_id: id.clone(),
        },
    )
    .unwrap();
    g.command(
        0,
        Command::MarkPower {
            power_id: id.clone(),
        },
    )
    .unwrap();
    assert!(
        g.command(
            0,
            Command::MarkPower {
                power_id: id.clone()
            }
        )
        .is_err(),
        "Mark III is the top"
    );
    assert_eq!(g.players[0].credits, 10_000 - 2500 - 4000);
    assert_eq!(
        g.players[0].powers.iter().find(|s| s.id == id).unwrap().mk,
        3
    );
}

#[test]
fn satellite_images_and_marks_enemy_headquarters() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let (x, z) = field(&g, 0);
    spawn(&mut g, 0, "coalition_intel", x, z);
    for i in 0..3 {
        spawn(&mut g, 0, "coalition_power", x + 20_000 + i * 9000, z);
    }
    let hq = spawn(&mut g, 1, "meridian_hq", x + 40_000, z + 30_000);
    let _ = hq;
    let ev = run(&mut g, 30 * 106);
    assert!(ev
        .iter()
        .any(|e| matches!(e, GameEvent::SatLaunch { owner: 0, .. })));
    let pass = ev
        .iter()
        .find_map(|e| match e {
            GameEvent::SatPass { owner: 0, hqs } => Some(hqs.clone()),
            _ => None,
        })
        .expect("a pass");
    let imaged = g
        .entities
        .values()
        .find(|e| pass.contains(&(e.x, e.z)) && e.catalog_id.as_deref() == Some("meridian_hq"))
        .unwrap();
    assert!(
        imaged.tac.painted_by(0, g.tick),
        "Coalition satellites mark"
    );
}

#[test]
fn cyber_hub_makes_artillery_stun_vehicles() {
    let mut g = game(Faction::Meridian, Faction::Coalition);
    let (x, z) = field(&g, 0);
    spawn(&mut g, 0, "meridian_cyber", x - 30_000, z - 30_000);
    let victim = spawn(&mut g, 1, "c_abrams", x, z);
    g.entities.get_mut(&victim).unwrap().spec.damage = 0;
    let msta = spawn(&mut g, 0, "m_msta", x, z + 40_000);
    attack(&mut g, 0, vec![msta], victim);
    let mut stunned = false;
    for _ in 0..30 * 15 {
        g.step();
        g.events.clear();
        if let Some(v) = g.entities.get_mut(&victim) {
            stunned |= v.emp_ticks > 0;
            v.hp = v.spec.hp;
        }
    }
    assert!(stunned);
}

#[test]
fn comms_relay_hears_artillery_it_cannot_see() {
    let mut g = game(Faction::Coalition, Faction::Ashfall);
    g.set_fog(true);
    let (x, z) = field(&g, 0);
    spawn(&mut g, 0, "coalition_relay", x - 60_000, z - 20_000);
    for i in 0..2 {
        spawn(
            &mut g,
            0,
            "coalition_power",
            x - 70_000 - i * 9000,
            z - 20_000,
        );
    }
    let victim = spawn(&mut g, 0, "c_engineer", x, z);
    // Well outside US sight (+10% for its sensor network), in Scud range.
    let msta = spawn(&mut g, 1, "a_scud", x, z + 50_000);
    g.reveals.push(Reveal {
        team: 1,
        x,
        z,
        r: 6000,
        until: 30 * 60,
    });
    attack(&mut g, 1, vec![msta], victim);
    let ev = run(&mut g, 30 * 6);
    assert!(ev
        .iter()
        .any(|e| matches!(e, GameEvent::CounterBattery { team: 0, id, .. } if *id == msta)));
}

#[test]
fn games_with_rounds_stay_deterministic() {
    let play = || {
        let mut g = game(Faction::Coalition, Faction::Ashfall);
        let (x, z) = field(&g, 0);
        let t = spawn(&mut g, 0, "c_abrams", x, z);
        let a = spawn(&mut g, 1, "a_grad", x, z + 36_000);
        let b = spawn(&mut g, 1, "a_mortar", x + 4000, z + 30_000);
        attack(&mut g, 1, vec![a, b], t);
        run(&mut g, 30 * 10);
        g.fingerprint()
    };
    assert_eq!(play(), play());
}

#[test]
fn halted_bradley_fires_tow_at_vehicles_on_top_of_its_gun() {
    let mut g = game(Faction::Coalition, Faction::Meridian);
    let (x, z) = field(&g, 0);
    let b = spawn(&mut g, 0, "c_bradley", x, z);
    let t = spawn(&mut g, 1, "m_t90", x + 18000, z);
    // Out of chain-gun reach (20 m) but inside TOW range (25 m).
    g.entities.get_mut(&t).unwrap().spec.damage = 0;
    let ev = run(&mut g, 3 * TICKS_PER_SECOND);
    let tow = ev.iter().filter(|e| matches!(e, GameEvent::Fired { by, kind: DamageKind::Missile, round, .. } if *by == b && *round > 0)).count();
    assert_eq!(tow, 1, "one TOW in the first 3 s");
    let hp = g.entities[&t].hp;
    assert!(hp < g.entities[&t].spec.hp, "the missile landed");
    let ev = run(&mut g, 5 * TICKS_PER_SECOND);
    assert!(!ev.iter().any(|e| matches!(e, GameEvent::Fired { by, kind: DamageKind::Missile, .. } if *by == b)), "15 s cooldown");
}

#[test]
fn a_marked_target_takes_more_damage_from_any_weapon() {
    // The same Abrams fires on the same T-90 twice, once marked and once
    // not. The Abrams is not datalinked, so the gap is the mark alone.
    let duel = |marked: bool| {
        let mut g = game(Faction::Coalition, Faction::Meridian);
        let (x, z) = field(&g, 0);
        let a = spawn(&mut g, 0, "c_abrams", x, z);
        let t = spawn(&mut g, 1, "m_t90", x, z + 15_000);
        let e = g.entities.get_mut(&t).unwrap();
        e.spec.damage = 0;
        e.spec.hp = 100_000;
        e.hp = 100_000;
        e.tac.face = (0, 1000);
        if marked {
            e.tac.painted.push((0, 30 * 600));
        }
        attack(&mut g, 0, vec![a], t);
        run(&mut g, 30 * 8);
        i64::from(100_000 - g.entities[&t].hp)
    };
    let (marked, plain) = (duel(true), duel(false));
    assert!(plain > 0);
    let k = marked * 1000 / plain;
    assert!(
        (sim::MARKED_TAKEN - 10..=sim::MARKED_TAKEN + 10).contains(&k),
        "marked {marked} vs plain {plain}"
    );
}
