//! Tech-tree timeline: bot matches for every faction pairing, recording when
//! each side first finishes every building, unit, upgrade, power and rank.
//! `cargo run --release --example techscan [map] [minutes] [seeds] [level]`
//! prints JSON: one record per seat per match. `techscan tree` prints the tree.
use faultline_core::*;
use std::collections::BTreeMap;

const FACTIONS: [(Faction, &str); 7] = [
    (Faction::Coalition, "coalition"),
    (Faction::Meridian, "meridian"),
    (Faction::Ashfall, "ashfall"),
    (Faction::Uk, "uk"),
    (Faction::Russia, "russia"),
    (Faction::Korea, "korea"),
    (Faction::France, "france"),
];

struct Seat {
    first: BTreeMap<String, u64>,
    general: String,
    out: Option<u64>,
}

fn play(map: &str, mins: u64, seed: u32, level: u8, a: usize, b: usize) -> String {
    let players = [a, b]
        .iter()
        .enumerate()
        .map(|(i, f)| PlayerConfig { faction: FACTIONS[*f].0, team: i as u8, starting_credits: 5000 })
        .collect();
    let mut g = Game::new_on_map(Config { seed, half_extent_milli: 1, players }, map).unwrap();
    let mut seats: Vec<Seat> = (0..2).map(|_| Seat { first: BTreeMap::new(), general: String::new(), out: None }).collect();
    let note = |seats: &mut Vec<Seat>, owner: usize, key: String, t: u64| {
        if let Some(s) = seats.get_mut(owner) {
            s.first.entry(key).or_insert(t);
        }
    };
    while !g.over && g.tick < mins * 1800 {
        for i in 0..2 {
            g.ai_step(i, level).ok();
        }
        g.step();
        let t = g.tick / 30;
        for e in g.drain_events() {
            match e {
                GameEvent::Built { owner, catalog_id, .. } => note(&mut seats, owner, format!("b:{catalog_id}"), t),
                GameEvent::UnitProduced { owner, unit_id, .. } => note(&mut seats, owner, format!("u:{unit_id}"), t),
                GameEvent::Researched { owner, id, upgrade } => {
                    note(&mut seats, owner, format!("{}:{id}", if upgrade { "r" } else { "p" }), t)
                }
                GameEvent::PowerActivated { owner, id, .. } => note(&mut seats, owner, format!("f:{id}"), t),
                GameEvent::RankUp { owner, rank } => note(&mut seats, owner, format!("k:{rank}"), t),
                GameEvent::Defeated { owner } => {
                    if let Some(s) = seats.get_mut(owner) {
                        s.out.get_or_insert(t);
                    }
                }
                _ => {}
            }
        }
    }
    for (i, s) in seats.iter_mut().enumerate() {
        s.general = g.players[i].general.clone();
    }
    let end = g.tick / 30;
    let rec = |i: usize, s: &Seat| {
        let first: Vec<String> = s.first.iter().map(|(k, v)| format!("\"{k}\":{v}")).collect();
        format!(
            "{{\"f\":\"{}\",\"vs\":\"{}\",\"seed\":{seed},\"general\":\"{}\",\"end\":{end},\"out\":{},\"won\":{},\"first\":{{{}}}}}",
            FACTIONS[[a, b][i]].1,
            FACTIONS[[a, b][1 - i]].1,
            s.general,
            s.out.map_or("null".into(), |v| v.to_string()),
            g.over && s.out.is_none(),
            first.join(",")
        )
    };
    format!("{},\n{}", rec(0, &seats[0]), rec(1, &seats[1]))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // `techscan tree`: the merged catalog's tree (buildings, units, upgrades, powers, generals).
    if args.get(1).map(String::as_str) == Some("tree") {
        let raw = GameCatalog::embedded().raw();
        let keep = ["factions", "generals", "units", "buildings", "powers", "upgradesById"];
        let out: serde_json::Map<String, serde_json::Value> =
            keep.iter().map(|k| (k.to_string(), raw[*k].clone())).collect();
        println!("{}", serde_json::Value::Object(out));
        return;
    }
    let map = args.get(1).cloned().unwrap_or_else(|| "dustdevil".into());
    let mins: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(25);
    let seeds: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(2);
    let level: u8 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(2);
    // FL_ONLY=<key> keeps only the pairings that include that faction.
    let only = std::env::var("FL_ONLY").ok();
    let mut jobs = Vec::new();
    for a in 0..FACTIONS.len() {
        for b in 0..FACTIONS.len() {
            if a < b && only.as_deref().map_or(true, |k| FACTIONS[a].1 == k || FACTIONS[b].1 == k) {
                for seed in 1..=seeds {
                    // Alternate who takes the first seat.
                    jobs.push(if seed % 2 == 0 { (seed, b, a) } else { (seed, a, b) });
                }
            }
        }
    }
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let jobs = std::sync::Arc::new(std::sync::Mutex::new(jobs));
    let out = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let workers: Vec<_> = (0..threads)
        .map(|_| {
            let (jobs, out, map) = (jobs.clone(), out.clone(), map.clone());
            std::thread::spawn(move || loop {
                let Some((seed, a, b)) = jobs.lock().unwrap().pop() else { break };
                let r = play(&map, mins, seed, level, a, b);
                eprintln!("done {} v {} seed {seed}", FACTIONS[a].1, FACTIONS[b].1);
                out.lock().unwrap().push(r);
            })
        })
        .collect();
    for w in workers {
        w.join().unwrap();
    }
    println!("[\n{}\n]", out.lock().unwrap().join(",\n"));
}
