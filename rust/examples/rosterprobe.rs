//! Who fields what, and what does it do for them? Bot matches between generals, one JSON line per seat.
//! `cargo run --release --example rosterprobe -- <minutes> <map>/<seats>/<seed> ...`
//! Seats by start: `general[:level][@team]`, `-` for the nation's whole roster under no general at all
//! (`uk-:2`). e.g. `25 dustdevil2/b_sf:2,r_tank:2/1`.
use faultline_core::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default, Clone)]
struct Kind {
    built: u32,
    lost: u32,
    /// List price of what it destroyed: units, buildings.
    kills: i64,
    razed: i64,
}

fn def(e: &Entity) -> Option<&'static serde_json::Value> {
    let (c, id) = (GameCatalog::embedded(), e.catalog_id.as_deref()?);
    if e.kind == EntityKind::Building { c.building(id) } else { c.unit(id) }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mins: u64 = a[0].parse().expect("minutes");
    let c = GameCatalog::embedded();
    for spec in &a[1..] {
        let p: Vec<&str> = spec.split('/').collect();
        let (map, seed) = (p[0], p[2].parse::<u32>().expect("seed"));
        let mut seats: Vec<(Faction, String, u8, u8)> = Vec::new();
        for (i, s) in p[1].split(',').enumerate() {
            let (s, team) = s.split_once('@').map_or((s, 100 + i as u8), |(s, t)| (s, t.parse().unwrap()));
            let (gen, level) = s.split_once(':').map_or((s, 2), |(g, l)| (g, l.parse().unwrap()));
            let f = gen.strip_suffix('-').or_else(|| c.general(gen)?["f"].as_str()).expect("general");
            seats.push((Faction::from_key(f).expect("faction"), gen.trim_end_matches('-').to_owned(), level, team));
        }
        let n = seats.len();
        let players = seats.iter().map(|s| PlayerConfig { faction: s.0, team: s.3, starting_credits: 5000 }).collect();
        let mut g = Game::new_on_map_at(Config { seed, half_extent_milli: 1, players }, map, &(0..n).map(Some).collect::<Vec<_>>()).expect("map");
        for (i, s) in seats.iter().enumerate() {
            if c.general(&s.1).is_some() {
                g.set_general(i, &s.1).expect("general");
            }
        }
        g.set_drops(true, seed);
        g.set_strategic_points(true);
        let mut seen: BTreeMap<EntityId, (usize, String)> = BTreeMap::new();
        let mut kinds: Vec<BTreeMap<String, Kind>> = vec![BTreeMap::new(); n];
        let (mut now, mut income, mut spent) = (vec![5000i64; n], vec![0i64; n], vec![0i64; n]);
        // By minute: cash in hand, army and what came in.
        let mut rows: Vec<Vec<[i64; 3]>> = vec![Vec::new(); n];
        let mut last_in = vec![0i64; n];
        let mut poor: Vec<BTreeSet<String>> = vec![BTreeSet::new(); n];
        while !g.over && g.tick < mins * 1800 {
            for (i, s) in seats.iter().enumerate() {
                g.ai_step(i, s.2).ok();
            }
            g.step();
            for i in 0..n {
                let d = i64::from(g.players[i].credits) - now[i];
                if d > 0 { income[i] += d } else { spent[i] -= d }
                now[i] += d;
            }
            for e in g.entities.values().filter(|e| e.owner < n && e.kind == EntityKind::Unit) {
                if !seen.contains_key(&e.id) {
                    let id = e.catalog_id.clone().unwrap_or_default();
                    // Only what the general could not have trained is news.
                    if def(e).is_some_and(|d| !g.commands(e.owner, d)) {
                        poor[e.owner].insert(id.clone());
                    }
                    kinds[e.owner].entry(id.clone()).or_default().built += 1;
                    seen.insert(e.id, (e.owner, id));
                }
            }
            for e in g.drain_events() {
                let GameEvent::EntityDestroyed { owner, catalog_id, building, by, .. } = e else { continue };
                if owner >= n || g.players[owner].out_at == Some(g.tick) {
                    continue;
                }
                let id = catalog_id.unwrap_or_default();
                let v = if building { c.building(&id) } else { c.unit(&id) }.and_then(|d| d["cost"].as_i64()).unwrap_or(0);
                if !building {
                    kinds[owner].entry(id).or_default().lost += 1;
                }
                if let Some((q, k)) = by.filter(|b| b.0 < n && seats[b.0].3 != seats[owner].3) {
                    let who = seen.get(&k).map_or_else(|| "base".to_owned(), |s| s.1.clone());
                    let k = kinds[q].entry(who).or_default();
                    if building { k.razed += v } else { k.kills += v }
                }
            }
            if g.tick % 1800 == 0 {
                for i in 0..n {
                    let army: f64 = g.entities.values().filter(|e| e.owner == i && e.kind == EntityKind::Unit && e.spec.damage > 0).filter_map(|e| def(e)?["cost"].as_f64()).sum();
                    rows[i].push([now[i], army as i64, income[i] - last_in[i]]);
                    last_in[i] = income[i];
                }
            }
        }
        let worth: Vec<f64> = (0..n).map(|i| if g.players[i].defeated { 0.0 } else { g.entities.values().filter(|e| e.owner == i).filter_map(|e| def(e)?["cost"].as_f64()).sum() }).collect();
        let all: f64 = worth.iter().sum::<f64>().max(1.0);
        for i in 0..n {
            let mut share: f64 = (0..n).filter(|&q| seats[q].3 == seats[i].3).map(|q| worth[q]).sum::<f64>() / all;
            if let Some(t) = g.win_team.filter(|_| g.over) {
                share = if t == seats[i].3 { 1.0 } else { 0.0 };
            }
            let k: serde_json::Map<String, serde_json::Value> = kinds[i].iter().map(|(id, k)| (id.clone(), serde_json::json!([k.built, k.lost, k.kills, k.razed]))).collect();
            println!(
                "{}",
                serde_json::json!({
                    "map": map, "seed": seed, "seat": i, "gen": seats[i].1, "f": seats[i].0.key(), "level": seats[i].2,
                    "vs": (0..n).filter(|&q| seats[q].3 != seats[i].3).map(|q| seats[q].1.clone()).collect::<Vec<_>>(),
                    "mins": g.tick as f64 / 1800.0, "over": g.over, "share": share, "income": income[i], "spent": spent[i],
                    "rows": rows[i], "kinds": k, "gifts": poor[i],
                })
            );
        }
    }
}
