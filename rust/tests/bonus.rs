//! Aimed formations, queued construction, easier supply crates and the
//! bonus buildings Outpost crates deploy.
use faultline_core::*;

fn game(seed: u32) -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig { faction: Faction::Coalition, team: 0, starting_credits: 6000 },
                PlayerConfig { faction: Faction::Ashfall, team: 1, starting_credits: 6000 },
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

fn field(g: &Game) -> (i32, i32) {
    let t = g.terrain.as_ref().unwrap();
    let (cx, cz) = t.world_cell(0, 0);
    let (cx, cz) = t.nearest_walkable(cx, cz, false, 20).unwrap();
    t.cell_center(cx, cz)
}

fn drop_crate(g: &mut Game, kind: CrateKind, x: i32, z: i32) {
    let tick = g.tick;
    let id = g.drops.next_id;
    g.drops.next_id += 1;
    g.drops.crates.push(Crate { id, x, z, kind, land: tick, until: tick + 30 * 120 });
}

fn opened(g: &mut Game, secs: u32) -> Option<(usize, u32)> {
    g.events.clear();
    for _ in 0..30 * secs {
        g.step();
        for e in &g.events {
            if let GameEvent::CrateOpened { owner, n, .. } = e {
                return Some((*owner, *n));
            }
        }
    }
    None
}

#[test]
fn aimed_group_lines_up_across_the_facing_and_turns_to_it() {
    let mut g = game(4);
    let (x, z) = field(&g);
    let ids: Vec<EntityId> = (0..5).map(|k| spawn(&mut g, 0, "c_ranger", x + k * 2000, z)).collect();
    // Goal 20 m north of the group, but aimed east (+x).
    let (gx, gz) = (x + 4000, z + 20_000);
    let slots = g.aim_slots(&ids, gx, gz, 1000, 0, 0);
    assert_eq!(slots.len(), 5);
    // Facing +x, the line runs along z: z spread far exceeds x spread.
    let span = |f: fn(&(i32, i32)) -> i32| {
        let v: Vec<i32> = slots.iter().map(|(_, p)| f(p)).collect();
        v.iter().max().unwrap() - v.iter().min().unwrap()
    };
    assert!(span(|p| p.1) > span(|p| p.0) * 2, "slots {slots:?}");
    g.command(0, Command::Aim { ids: ids.clone(), x: gx, z: gz, fx: 1000, fz: 0, width: 0, attack: false }).unwrap();
    for _ in 0..30 * 25 {
        g.step();
    }
    for id in &ids {
        let e = &g.entities[id];
        assert_eq!(e.order, Order::Idle, "{id} still {:?}", e.order);
        assert_eq!(e.tac.hold_face, (1000, 0));
        assert_eq!(e.tac.face, (1000, 0), "{id} faces the aimed way");
    }
    // A plain move forgets the aim.
    g.command(0, Command::Move { ids: ids.clone(), x, z }).unwrap();
    assert!(ids.iter().all(|id| g.entities[id].tac.hold_face == (0, 0)));
}

#[test]
fn aim_rejects_bad_input() {
    let mut g = game(4);
    let (x, z) = field(&g);
    let u = spawn(&mut g, 0, "c_ranger", x, z);
    let e = spawn(&mut g, 1, "a_militia", x + 3000, z);
    let bad = |ids: Vec<EntityId>, fx, fz, width| Command::Aim { ids, x, z, fx, fz, width, attack: false };
    assert!(g.command(0, bad(vec![u], 0, 0, 0)).is_err());
    assert!(g.command(0, bad(vec![u], 5000, 0, 0)).is_err());
    assert!(g.command(0, bad(vec![u], 1000, 0, -1)).is_err());
    assert!(g.command(0, bad(vec![e], 1000, 0, 0)).is_err());
    assert!(g.command(0, bad(vec![], 1000, 0, 0)).is_err());
}

#[test]
fn shift_queued_sites_are_built_in_turn() {
    let mut g = game(5);
    let (x, z) = field(&g);
    let dozer = spawn(&mut g, 0, "c_dozer", x, z);
    g.players[0].credits = 50_000;
    let mut placed = Vec::new();
    'outer: for dx in [12_000, -14_000, 24_000, -26_000, 36_000] {
        for dz in [-12_000, 0, 12_000] {
            let cmd = if placed.is_empty() {
                Command::Construct { builders: vec![dozer], building_id: "coalition_power".into(), x: x + dx, z: z + dz, rot: 0 }
            } else {
                Command::QueueBuild { builders: vec![dozer], building_id: "coalition_power".into(), x: x + dx, z: z + dz, rot: 0 }
            };
            if g.command(0, cmd).is_ok() {
                placed.push(*g.entities.keys().max().unwrap());
                if placed.len() == 3 {
                    break 'outer;
                }
            }
        }
    }
    assert_eq!(placed.len(), 3, "three sites placed");
    assert_eq!(g.entities[&dozer].order, Order::Build { target: placed[0] });
    assert_eq!(g.entities[&dozer].tac.queue, vec![placed[1], placed[2]]);
    let mut finished = Vec::new();
    for _ in 0..30 * 120 {
        g.step();
        for id in &placed {
            if g.entities.get(id).is_some_and(|b| b.construction.is_none()) && !finished.contains(id) {
                finished.push(*id);
            }
        }
        if finished.len() == 3 {
            break;
        }
    }
    assert_eq!(finished, placed, "built in the order queued");
    // The queue holds BUILD_QUEUE sites at most.
    let mut ok = 0;
    for k in 0..12 {
        if g
            .command(0, Command::QueueBuild { builders: vec![dozer], building_id: "coalition_power".into(), x: x - 40_000 + k * 9000, z: z + 30_000, rot: 0 })
            .is_ok()
        {
            ok += 1;
        }
    }
    assert!(ok <= BUILD_QUEUE + 1, "{ok} accepted");
    assert!(g.entities[&dozer].tac.queue.len() <= BUILD_QUEUE);
}

#[test]
fn units_claim_crates_from_a_few_metres_and_idle_ones_fetch_them() {
    let mut g = game(6);
    g.set_drops(true, 6);
    let (x, z) = field(&g);
    // Stopped 4 m away: close enough.
    spawn(&mut g, 0, "c_ranger", x + 4000, z);
    drop_crate(&mut g, CrateKind::Cash, x, z);
    assert_eq!(opened(&mut g, 2).map(|o| o.0), Some(0));
    // 20 m away and idle: walks over and takes it.
    drop_crate(&mut g, CrateKind::Cash, x, z + 20_000);
    assert_eq!(opened(&mut g, 20).map(|o| o.0), Some(0));
}

#[test]
fn outpost_crates_deploy_working_bonus_buildings() {
    let mut g = game(7);
    g.set_drops(true, 7);
    let (x, z) = field(&g);
    let medic_target = spawn(&mut g, 0, "c_ranger", x, z);
    // Field hospital heals.
    drop_crate(&mut g, CrateKind::Hospital, x, z);
    assert_eq!(opened(&mut g, 2), Some((0, 1)));
    let hosp = g.entities.values().find(|e| e.catalog_id.as_deref() == Some("bonus_hospital")).expect("hospital stands");
    assert_eq!(hosp.owner, 0);
    let u = g.entities.get_mut(&medic_target).unwrap();
    u.hp = u.spec.hp / 3;
    let hp0 = u.hp;
    for _ in 0..30 * 5 {
        g.step();
    }
    assert!(g.entities[&medic_target].hp > hp0, "healed");
    // Supply cache pays out.
    let c0 = g.players[0].credits;
    drop_crate(&mut g, CrateKind::Cache, x, z);
    opened(&mut g, 2).expect("cache crate opened");
    for _ in 0..30 * 10 {
        g.step();
    }
    assert!(g.players[0].credits >= c0 + 200, "cache paid {}", g.players[0].credits - c0);
    // Ammo dump and overdrive speed reloads up.
    drop_crate(&mut g, CrateKind::Armory, x, z);
    opened(&mut g, 2).expect("armory crate opened");
    for _ in 0..40 {
        g.step();
    }
    let t = g.tick;
    assert!(g.entities[&medic_target].tac.rush_until > t, "ammo dump aura");
    // Reinforcements arrive.
    let n0 = g.entities.values().filter(|e| e.owner == 0 && e.kind == EntityKind::Unit).count();
    drop_crate(&mut g, CrateKind::Reinforce, x, z);
    let (_, n) = opened(&mut g, 2).expect("reinforcement crate");
    assert_eq!(n, 3);
    assert_eq!(g.entities.values().filter(|e| e.owner == 0 && e.kind == EntityKind::Unit).count(), n0 + 3);
    for kind in [CrateKind::Radar, CrateKind::Uplink] {
        drop_crate(&mut g, kind, x, z);
        assert_eq!(opened(&mut g, 2), Some((0, 1)), "{kind:?}");
    }
    for id in ["bonus_radar", "bonus_uplink", "bonus_armory", "bonus_cache"] {
        assert!(g.entities.values().any(|e| e.catalog_id.as_deref() == Some(id)), "{id}");
    }
}

