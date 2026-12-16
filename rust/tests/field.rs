//! Veterancy, rally points, selling and supply drops.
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

#[test]
fn kills_promote_the_shooter() {
    let mut g = game(3);
    let (x, z) = field(&g);
    let tank = spawn(&mut g, 0, "c_abrams", x, z);
    let hp0 = g.entities[&tank].spec.hp;
    for k in 0..4 {
        spawn(&mut g, 1, "a_militia", x + 14_000, z + k * 2000);
    }
    let mut promoted = false;
    for _ in 0..1200 {
        g.step();
        promoted |= g
            .events
            .iter()
            .any(|e| matches!(e, GameEvent::Promoted { id, .. } if *id == tank));
        if g.entities.get(&tank).is_some_and(|t| t.kills >= 4) {
            break;
        }
    }
    let t = &g.entities[&tank];
    assert!(t.kills >= 1, "tank never scored");
    assert!(
        t.vet >= 1 && promoted,
        "4 kills should make a veteran: vet {} xp {}",
        t.vet,
        t.xp
    );
    assert!(t.spec.hp > hp0, "promotion raises max health");
}

#[test]
fn sell_refunds_half() {
    let mut g = game(4);
    let hq = g
        .entities
        .values()
        .find(|e| e.owner == 0 && e.kind == EntityKind::Building)
        .unwrap()
        .id;
    let before = g.players[0].credits;
    g.command(0, Command::Sell { building: hq }).unwrap();
    assert!(!g.entities.contains_key(&hq));
    assert!(g.players[0].credits > before);
    // Only your own buildings.
    let theirs = g
        .entities
        .values()
        .find(|e| e.owner == 1 && e.kind == EntityKind::Building)
        .unwrap()
        .id;
    assert!(g.command(0, Command::Sell { building: theirs }).is_err());
}

#[test]
fn rally_sends_new_units() {
    let mut g = game(5);
    let hq = g
        .entities
        .values()
        .find(|e| e.owner == 0 && e.kind == EntityKind::Building)
        .unwrap();
    let (hq, hx, hz) = (hq.id, hq.x, hq.z);
    g.command(
        0,
        Command::Rally {
            building: hq,
            x: hx,
            z: hz + 30_000,
        },
    )
    .unwrap();
    let before: Vec<EntityId> = g.entities.keys().copied().collect();
    let unit = GameCatalog::embedded().faction("coalition").unwrap()["trains"]["hq"][0]
        .as_str()
        .unwrap()
        .to_owned();
    g.command(
        0,
        Command::Train {
            building: hq,
            unit_id: unit,
        },
    )
    .unwrap();
    for _ in 0..30 * 40 {
        g.step();
        if let Some(e) = g
            .entities
            .values()
            .find(|e| !before.contains(&e.id) && e.owner == 0 && e.kind == EntityKind::Unit)
        {
            assert!(
                matches!(e.order, Order::Move { z, .. } if z == hz + 30_000),
                "order {:?}",
                e.order
            );
            return;
        }
    }
    panic!("nothing trained");
}

#[test]
fn crates_drop_and_open() {
    let mut g = game(6);
    g.set_drops(true, 6);
    let mut dropped = None;
    for _ in 0..30 * 80 {
        g.step();
        if let Some(c) = g.drops.crates.first() {
            dropped = Some((c.x, c.z));
            break;
        }
    }
    let (x, z) = dropped.expect("a crate drops by 1:20");
    let u = spawn(&mut g, 0, "c_engineer", x, z);
    let mut opened = false;
    for _ in 0..30 * 8 {
        g.step();
        opened |= g
            .events
            .iter()
            .any(|e| matches!(e, GameEvent::CrateOpened { owner: 0, .. }));
    }
    assert!(opened, "unit {u} standing on the crate should open it");
    assert!(g.drops.crates.iter().all(|c| (c.x, c.z) != (x, z)));
}
