//! The bot port of `src/ai.js`: base works, garrisons, alerts and rally
//! points that the earlier port left out.
use faultline_core::*;
use std::collections::BTreeSet;

fn match_of(a: Faction, b: Faction, seed: u32) -> Game {
    Game::new_on_map(
        Config {
            seed,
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

/// Everything each side ever built, and whether its infantry ever sat in
/// a garrison, over `minutes` of bot play.
fn watch(g: &mut Game, minutes: u64) -> ([BTreeSet<String>; 2], [bool; 2], [bool; 2]) {
    let mut built: [BTreeSet<String>; 2] = Default::default();
    let mut garrisoned = [false; 2];
    let mut alerted = [false; 2];
    while g.tick < 30 * 60 * minutes && !g.over {
        g.ai_step(0, 2).unwrap();
        g.ai_step(1, 2).unwrap();
        g.step();
        g.drain_events();
        if g.tick % 15 == 0 {
            for e in g.entities.values() {
                if e.owner > 1 {
                    continue;
                }
                if e.kind == EntityKind::Building {
                    if let Some(id) = &e.catalog_id {
                        built[e.owner].insert(id.clone());
                    }
                }
                if let Some(c) = e.inside.and_then(|c| g.entities.get(&c)) {
                    let id = c.catalog_id.as_deref().unwrap_or("");
                    if id.starts_with("civ_") || id.ends_with("bunker") || id.ends_with("pillbox") {
                        garrisoned[e.owner] = true;
                    }
                }
            }
            for (i, p) in g.players.iter().enumerate().take(2) {
                alerted[i] |= p.alert.is_some();
            }
        }
    }
    (built, garrisoned, alerted)
}

#[test]
fn bots_dig_in_garrison_and_raise_static_defenses() {
    // Bot matches are chaotic: whether a side ever has the spare credits
    // for a given build depends on the seed (Ashfall tunnels in about 8 of
    // 10 seeds), so watch two matches and check each behaviour shows up.
    let (mut built, mut garrisoned, mut alerted) = watch(&mut match_of(Faction::Ashfall, Faction::Meridian, 5), 14);
    for seed in [7, 11] {
        let (b2, g2, a2) = watch(&mut match_of(Faction::Ashfall, Faction::Meridian, seed), 14);
        for i in 0..2 {
            built[i].extend(b2[i].iter().cloned());
            garrisoned[i] |= g2[i];
            alerted[i] |= a2[i];
        }
    }
    let has = |i: usize, s: &str| built[i].iter().any(|b| b.ends_with(s));
    assert!(has(0, "_tunnel"), "Ashfall digs tunnels: {:?}", built[0]);
    assert!(
        has(0, "_decoy") || has(0, "_ied"),
        "Ashfall lays decoys and charges: {:?}",
        built[0]
    );
    assert!(
        has(1, "_pillbox"),
        "Meridian builds pillboxes: {:?}",
        built[1]
    );
    assert!(
        has(0, "_tower") || has(1, "_tower"),
        "someone builds a lookout tower: {built:?}"
    );
    assert!(garrisoned[0] || garrisoned[1], "nobody ever garrisoned");
    assert!(
        alerted[0] && alerted[1],
        "both sides were attacked: {alerted:?}"
    );
}

#[test]
fn bot_factories_get_rally_points_and_coalition_buys_kits() {
    let mut g = match_of(Faction::Coalition, Faction::Ashfall, 7);
    let mut kits = false;
    let mut rallied = false;
    while g.tick < 30 * 60 * 12 && !g.over {
        g.ai_step(0, 2).unwrap();
        g.ai_step(1, 2).unwrap();
        g.step();
        g.drain_events();
        if g.tick % 30 == 0 {
            kits |= g.entities.values().any(|e| e.owner == 0 && e.kit.is_some());
            rallied |= g.entities.values().any(|e| {
                e.owner == 0
                    && e.kind == EntityKind::Building
                    && e.rally.is_some()
                    && e.catalog_id
                        .as_deref()
                        .is_some_and(|id| !id.ends_with("_hq"))
            });
        }
    }
    assert!(rallied, "bot production buildings get rally points");
    assert!(kits, "the Coalition bot fits vehicle kits");
}
