//! Who fields what, and what does it do for them? Bot matches between generals, one JSON line per seat.
//! `cargo run --release --example rosterprobe -- <minutes> <map>/<seats>/<seed> ...`
//! Seats by start: `general[:level][@team]`, `-` for the nation's whole roster under no general at all
//! (`uk-:2`). e.g. `25 dustdevil2/b_sf:2,r_tank:2/1`.
//! `<map>~` gives the last seat the first start and so on.
//! `general+air` gets $5000 of aircraft a minute from minute 8 on, and the other seats the same in cash:
//! a player who flies, which bots hardly do. On the maps with star metal or chips `general+shun` never digs and
//! gives back every plant it takes, `general+dry` holds them for the points alone and `general+sell` turns all of it into cash.
//! `ore` in the output: dug, and earned by selling it on purpose.
//! `FL_REC=<file>` also writes the match down as a replay; `rosterprobe replay <file>` plays one back.
//! `rosterprobe list` prints what every general trains, builds and can buy.
use faultline_core::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default, Clone)]
struct Kind {
    built: u32,
    lost: u32,
    /// List price of what it destroyed: units, buildings.
    kills: i64,
    razed: i64,
    /// Built after minute six.
    later: u32,
}

fn def(e: &Entity) -> Option<&'static serde_json::Value> {
    let (c, id) = (GameCatalog::embedded(), e.catalog_id.as_deref()?);
    if e.kind == EntityKind::Building { c.building(id) } else { c.unit(id) }
}

/// What each general gets, building by building.
fn list() {
    let c = GameCatalog::embedded();
    let ids = |v: &serde_json::Value| v.as_array().into_iter().flatten().filter_map(|v| Some(v.as_str()?.to_owned())).collect::<Vec<_>>();
    for (id, gen) in c.raw()["generals"].as_object().expect("generals") {
        let f = Faction::from_key(gen["f"].as_str().unwrap_or("")).expect("faction");
        let players = [f, f].iter().enumerate().map(|(i, f)| PlayerConfig { faction: *f, team: i as u8, starting_credits: 5000 }).collect();
        let mut g = Game::new_on_map_at(Config { seed: 1, half_extent_milli: 1, players }, "dustdevil2", &[Some(0), Some(1)]).expect("map");
        g.set_general(0, id).expect("general");
        let fd = g.force(0);
        let powers: Vec<&str> = g.players[0].powers.iter().map(|p| p.id.as_str()).collect();
        println!("== {id}  start {:?}", g.entities.values().filter(|e| e.owner == 0).filter_map(|e| e.catalog_id.as_deref()).collect::<Vec<_>>());
        for role in ["hq".to_owned()].into_iter().chain(ids(&fd["builds"])) {
            let ups: Vec<&str> = c.raw()["upgradesById"].as_object().into_iter().flat_map(|u| u.values()).filter(|u| u["f"] == f.key() && u["bld"] == role.as_str() && g.upgrade_open(0, u)).filter_map(|u| u["name"].as_str()).collect();
            let pw: Vec<&&str> = powers.iter().filter(|p| c.power(p).is_some_and(|d| d["bld"] == role.as_str())).collect();
            println!("  {role}: {:?} ups {ups:?} powers {pw:?}", ids(&fd["trains"][&role]));
        }
        let ch: Vec<&str> = c.raw()["choices"][f.key()]["opts"].as_array().into_iter().flatten().filter(|o| g.choice_open(0, o)).filter_map(|o| o["name"].as_str()).collect();
        println!("  doctrines {ch:?}");
    }
}

/// Places for an airfield within 92 of each start of a map: by quarter turns, and turned any way.
fn room(map: &str) {
    let c = GameCatalog::embedded();
    for f in ["coalition", "meridian", "uk", "russia", "korea"] {
        let faction = Faction::from_key(f).expect("faction");
        for n in (2..=8).rev() {
            let players = (0..n).map(|i| PlayerConfig { faction, team: i as u8, starting_credits: 5000 }).collect();
            let Ok(g) = Game::new_on_map_at(Config { seed: 1, half_extent_milli: 1, players }, map, &(0..n).map(Some).collect::<Vec<_>>()) else { continue };
            for i in 0..n {
                let Some(hq) = g.entities.values().find(|e| e.owner == i && e.kind == EntityKind::Building) else { continue };
                let d = c.building(&format!("{f}_airfield")).expect("airfield");
                let mut fits = [0; 4];
                for x in (-92..=92).step_by(2) {
                    for z in (-92i32..=92).step_by(2) {
                        if x * x + z * z > 92 * 92 {
                            continue;
                        }
                        let at = (hq.x + x * 1000, hq.z + z * 1000);
                        let ok = |q: u8| g.placement_facing(d, at.0, at.1, q).is_some();
                        let near = usize::from(x * x + z * z < 60 * 60);
                        fits[near] += u32::from(ok(0) || ok(6));
                        fits[2 + near] += u32::from((0..12).any(ok));
                    }
                }
                println!("{map} {f} start {i}: quarter turns {} within 60, {} beyond; any turn {} and {}", fits[1], fits[0], fits[3], fits[2]);
            }
            break;
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a[0] == "room" {
        return a[1..].iter().for_each(|m| room(m));
    }
    if a[0] == "list" {
        return list();
    }
    if a[0] == "replay" {
        let mut p = Playback::new(Replay::from_json(&std::fs::read(&a[1]).expect("file")).expect("replay"));
        while p.step() {
            p.game.events.clear();
        }
        println!("played to {} of {}, differs from {:?}", p.tick(), p.end_tick(), p.desync);
        return;
    }
    let mins: u64 = a[0].parse().expect("minutes");
    let c = GameCatalog::embedded();
    for spec in &a[1..] {
        let p: Vec<&str> = spec.split('/').collect();
        let (map, seed) = (p[0].trim_end_matches('~'), p[2].parse::<u32>().expect("seed"));
        let mut seats: Vec<(Faction, String, u8, u8)> = Vec::new();
        let mut flies: Vec<bool> = Vec::new();
        let mut ways: Vec<String> = Vec::new();
        for (i, s) in p[1].split(',').enumerate() {
            let (s, team) = s.split_once('@').map_or((s, 100 + i as u8), |(s, t)| (s, t.parse().unwrap()));
            let (s, air) = s.split_once("+air").map_or((s.to_owned(), false), |(a, b)| (format!("{a}{b}"), true));
            flies.push(air);
            let (s, way) = s.split_once('+').map_or((s.clone(), ""), |(a, w)| (format!("{a}{}", w.find(':').map_or("", |i| &w[i..])), &w[..w.find(':').unwrap_or(w.len())]));
            ways.push(way.to_owned());
            let (gen, level) = s.split_once(':').map_or((s.as_str(), 2), |(g, l)| (g, l.parse().unwrap()));
            let f = gen.strip_suffix('-').or_else(|| c.general(gen)?["f"].as_str()).expect("general");
            let f = Faction::from_key(f).expect("faction");
            seats.push((f, gen.trim_end_matches('-').to_owned(), level, team));
        }
        let n = seats.len();
        let players = seats.iter().map(|s| PlayerConfig { faction: s.0, team: s.3, starting_credits: 5000 }).collect();
        // `<map>~`: the last seat gets the first start.
        let at: Vec<Option<usize>> = (0..n).map(|i| Some(if p[0].ends_with('~') { n - 1 - i } else { i })).collect();
        let mut g = Game::new_on_map_at(Config { seed, half_extent_milli: 1, players }, map, &at).expect("map");
        if std::env::var_os("FL_SKY").is_some() {
            g.set_theater(true, seed);
        }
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
        let mut srcs: Vec<Vec<[i32; 2]>> = vec![Vec::new(); n];
        let mut rows: Vec<Vec<[i64; 3]>> = vec![Vec::new(); n];
        let mut last_in = vec![0i64; n];
        let mut ore = vec![[0i64; 2]; n];
        // Every half minute from 12:30: points held, points on the map, per mille of a win.
        let mut points: Vec<Vec<[i64; 3]>> = vec![Vec::new(); n];
        // Every four minutes: buildings by job, and what the bot has no room for or misses.
        let mut works: Vec<Vec<serde_json::Value>> = vec![Vec::new(); n];
        let mut poor: Vec<BTreeSet<String>> = vec![BTreeSet::new(); n];
        // Aircraft shot down, by what did it.
        let mut downed: Vec<BTreeMap<String, i64>> = vec![BTreeMap::new(); n];
        let mut rec = std::env::var_os("FL_REC").map(|f| (f, Recorder::start(&g, true)));
        while !g.over && g.tick < mins * 1800 {
            if let Some((_, r)) = &mut rec {
                r.ai(g.tick, &seats.iter().enumerate().map(|(i, s)| (i, 0, s.2)).collect::<Vec<_>>());
            }
            for (i, s) in seats.iter().enumerate() {
                g.ai_step(i, s.2).ok();
            }
            g.step();
            for i in 0..n {
                if g.tick % 30 == 0 {
                    ore[i][0] += i64::from(g.material_income(i));
                }
                match ways[i].as_str() {
                    "shun" => {
                        let plots: BTreeSet<u32> = g.objectives.iter().filter(|o| o.kind == ObjectiveKind::Mine).map(|o| o.id).collect();
                        g.entities.values_mut().filter(|e| e.owner == i && matches!(e.order, Order::Capture { objective } if plots.contains(&objective))).for_each(|e| e.order = Order::Idle);
                        g.objectives.iter_mut().filter(|o| o.kind.material().is_some() && o.owner == Some(i)).for_each(|o| o.owner = None);
                    }
                    "dry" => g.players[i].stock = 0,
                    "sell" if g.players[i].stock >= 10 => {
                        let had = g.players[i].credits;
                        g.command(i, Command::SellMaterial { n: 80 }).ok();
                        ore[i][1] += i64::from(g.players[i].credits - had);
                    }
                    _ => {}
                }
            }
            if let Some((_, r)) = &mut rec {
                r.stepped(&g);
            }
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
                    let k = kinds[e.owner].entry(id.clone()).or_default();
                    k.built += 1;
                    k.later += u32::from(g.tick > 6 * 1800);
                    seen.insert(e.id, (e.owner, id));
                }
            }
            for e in g.drain_events() {
                let GameEvent::EntityDestroyed { owner, catalog_id, building, by, .. } = e else { continue };
                if owner >= n || g.players[owner].out_at == Some(g.tick) {
                    continue;
                }
                let id = catalog_id.unwrap_or_default();
                let flew = !building && c.unit(&id).is_some_and(|d| d["fly"] == true);
                let v = if building { c.building(&id) } else { c.unit(&id) }.and_then(|d| d["cost"].as_i64()).unwrap_or(0);
                if !building {
                    kinds[owner].entry(id).or_default().lost += 1;
                }
                if let Some((q, k)) = by.filter(|b| b.0 < n && seats[b.0].3 != seats[owner].3) {
                    let who = seen.get(&k).map_or_else(|| "base".to_owned(), |s| s.1.clone());
                    if flew {
                        *downed[q].entry(who.clone()).or_default() += v;
                    }
                    let k = kinds[q].entry(who).or_default();
                    if building { k.razed += v } else { k.kills += v }
                }
            }
            if g.tick % 1800 == 0 && g.tick >= 8 * 1800 {
                for i in (0..n).filter(|&i| flies[i]) {
                    let fields: Vec<(i32, i32)> = g.entities.values().filter(|e| e.owner == i && e.construction.is_none() && def(e).is_some_and(|d| d["role"] == "airfield")).map(|e| (e.x, e.z)).collect();
                    let Some(&(x, z)) = fields.first() else { continue };
                    let list: Vec<&serde_json::Value> = g.force(i)["trains"]["airfield"].as_array().into_iter().flatten().filter_map(|u| c.unit(u.as_str()?)).filter(|d| d["w"].is_object() && d["limit"].is_null()).collect();
                    let (mut purse, mut k) = (5000i64, g.tick as usize / 1800);
                    for _ in 0..12 {
                        let d = list[k % list.len()];
                        k += 1;
                        let jets = g.entities.values().filter(|e| e.owner == i && def(e).is_some_and(|d| d["jet"] == true)).count();
                        let price = d["cost"].as_i64().unwrap_or(0);
                        if price > purse || d["jet"] == true && jets >= fields.len() * 4 {
                            continue;
                        }
                        let id = d["id"].as_str().unwrap_or("").to_owned();
                        if g.command(i, Command::SpawnCatalogUnit { unit_id: id, x: x + 6000, z: z + 6000 }).is_ok() {
                            purse -= price;
                        }
                    }
                    for q in (0..n).filter(|&q| seats[q].3 != seats[i].3) {
                        g.players[q].credits += (5000 - purse) as i32;
                        now[q] += 5000 - purse;
                    }
                }
            }
            if g.tick % 7200 == 0 {
                for i in 0..n {
                    let mut roles: BTreeMap<&str, u32> = BTreeMap::new();
                    for e in g.entities.values().filter(|e| e.owner == i && e.kind == EntityKind::Building) {
                        *roles.entry(def(e).and_then(|d| d["role"].as_str()).unwrap_or("?")).or_default() += 1;
                    }
                    let b = g.bots.get(&i);
                    works[i].push(serde_json::json!([roles, b.map(|b| b.no_room.keys().cloned().collect::<Vec<_>>()), b.and_then(|b| b.lack.clone())]));
                }
            }
            if g.tick % 900 == 0 && g.tick > 720 * 30 {
                for i in 0..n {
                    let team = g.players[i].team;
                    let v = &g.vp;
                    points[i].push([v.held.get(&team).copied().unwrap_or(0), v.total, v.score.get(&team).copied().unwrap_or(0) * 1000 / v.goal.max(1)]);
                }
            }
            if g.tick % 1800 == 0 {
                for i in 0..n {
                    srcs[i].push([g.sources(i), g.players[i].stock]);
                    let army: f64 = g.entities.values().filter(|e| e.owner == i && e.kind == EntityKind::Unit && e.spec.damage > 0).filter_map(|e| def(e)?["cost"].as_f64()).sum();
                    rows[i].push([now[i], army as i64, income[i] - last_in[i]]);
                    last_in[i] = income[i];
                }
            }
        }
        if let Some((f, r)) = rec {
            std::fs::write(f, r.snapshot(ReplayInfo::default(), &g).to_json().expect("json")).expect("write");
        }
        let worth: Vec<f64> = (0..n).map(|i| if g.players[i].defeated { 0.0 } else { g.entities.values().filter(|e| e.owner == i).filter_map(|e| def(e)?["cost"].as_f64()).sum() }).collect();
        let all: f64 = worth.iter().sum::<f64>().max(1.0);
        for i in 0..n {
            let mut share: f64 = (0..n).filter(|&q| seats[q].3 == seats[i].3).map(|q| worth[q]).sum::<f64>() / all;
            if let Some(t) = g.win_team.filter(|_| g.over) {
                share = if t == seats[i].3 { 1.0 } else { 0.0 };
            }
            let k: serde_json::Map<String, serde_json::Value> = kinds[i].iter().map(|(id, k)| (id.clone(), serde_json::json!([k.built, k.lost, k.kills, k.razed, k.later]))).collect();
            println!(
                "{}",
                serde_json::json!({
                    "map": p[0], "seed": seed, "seat": i, "gen": seats[i].1, "way": ways[i], "ore": [ore[i][0] / 60, ore[i][1]], "f": seats[i].0.key(), "level": seats[i].2,
                    "vs": (0..n).filter(|&q| seats[q].3 != seats[i].3).map(|q| seats[q].1.clone()).collect::<Vec<_>>(),
                    "mins": g.tick as f64 / 1800.0, "over": g.over, "share": share, "income": income[i], "spent": spent[i],
                    "rows": rows[i], "points": points[i], "works": works[i], "kinds": k, "gifts": poor[i], "downed": downed[i], "stock": g.players[i].stock, "ups": g.players[i].upgrades.iter().cloned().collect::<Vec<_>>(), "src": srcs[i],
                })
            );
        }
    }
}
