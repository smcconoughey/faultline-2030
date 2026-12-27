//! Bot balance lab for the public 1v1 map pool.
//!
//! `cargo run --release --example poolcheck [maps] [level] [seeds]`
//!
//! Plays every pairing of the six nations on each pool map (or the comma
//! list `maps`, as `id` or `id:a-b` with the two starts) from both starts,
//! with the desktop's default rules (fog, drops, strategic victory), and
//! prints a Markdown report: wins by start, by nation and match length.
//! Every match is recorded and played back from its replay as it goes; a
//! replay that does not end in the same state is reported (it would mean
//! the simulation is not deterministic). FL_REPLAYS=<dir> also saves them.
use faultline_core::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

struct Row {
    map: String,
    a: Faction,
    b: Faction,
    winner: Option<usize>,
    minutes: f64,
    replay_ok: bool,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let maps: Vec<(String, [usize; 2])> = match args.get(1).filter(|s| !s.is_empty() && *s != "pool") {
        Some(list) => list
            .split(',')
            .map(str::to_owned)
            .map(|m| match m.split_once(':') {
                Some((id, st)) => {
                    let v: Vec<usize> = st.split('-').filter_map(|s| s.parse().ok()).collect();
                    (id.to_owned(), [v[0], v[1]])
                }
                None => (m.clone(), pool::pool_map(&m).map_or([0, 1], |p| p.starts)),
            })
            .collect(),
        None => MAP_POOL_1V1.iter().map(|m| (m.id.to_owned(), m.starts)).collect(),
    };
    let level: u8 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(2);
    let seeds: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    let fs = Faction::PLAYABLE;
    let mut jobs = Vec::new();
    for (map, starts) in &maps {
        for i in 0..fs.len() {
            for j in i + 1..fs.len() {
                for s in 0..seeds {
                    // Both ways round: each nation plays each start.
                    jobs.push((map.clone(), *starts, fs[i], fs[j], 11 + s * 2));
                    jobs.push((map.clone(), *starts, fs[j], fs[i], 12 + s * 2));
                }
            }
        }
    }
    let total = jobs.len();
    let jobs = Arc::new(Mutex::new(jobs));
    let rows: Arc<Mutex<Vec<Row>>> = Arc::default();
    let save = std::env::var_os("FL_REPLAYS").map(std::path::PathBuf::from);
    if let Some(d) = &save {
        std::fs::create_dir_all(d).ok();
    }
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let (jobs, rows, save) = (jobs.clone(), rows.clone(), save.clone());
            std::thread::spawn(move || loop {
                let Some((map, starts, a, b, seed)) = jobs.lock().unwrap().pop() else { break };
                let mut g = Game::new_on_map_at(
                    Config {
                        seed,
                        half_extent_milli: 1,
                        players: vec![
                            PlayerConfig { faction: a, team: 0, starting_credits: 5000 },
                            PlayerConfig { faction: b, team: 1, starting_credits: 5000 },
                        ],
                    },
                    &map,
                    &[Some(starts[0]), Some(starts[1])],
                )
                .unwrap();
                g.set_drops(true, seed);
                g.set_strategic_points(true); g.set_final_offensive(true);
                let mut rec = Recorder::start(&g, false);
                rec.ai(0, &[(0, 0, level), (1, 0, level)]);
                while !g.over && g.tick < 30 * 60 * 40 {
                    g.ai_step(0, level).unwrap();
                    g.ai_step(1, level).unwrap();
                    g.step();
                    rec.stepped(&g);
                    g.events.clear();
                }
                let info = ReplayInfo {
                    map: map.clone(),
                    seats: [a, b]
                        .iter()
                        .enumerate()
                        .map(|(i, f)| ReplaySeat {
                            name: format!("{} bot", f.key()),
                            color: i,
                            faction: f.key().into(),
                            team: i as u8,
                            general: g.players[i].general.clone(),
                            ai: Some(level),
                        })
                        .collect(),
                    kind: "Balance lab".into(),
                    ..Default::default()
                };
                let replay = rec.snapshot(info, &g);
                let bytes = replay.to_json().unwrap();
                let mut pb = Playback::new(Replay::from_json(&bytes).unwrap());
                while pb.step() {
                    pb.game.events.clear();
                }
                let replay_ok = pb.desync.is_none() && pb.game.fingerprint() == g.fingerprint();
                if let Some(d) = &save {
                    std::fs::write(d.join(format!("{map}-{}-{}-{seed}.json", a.key(), b.key())), &bytes).ok();
                }
                let winner = g.win_team.filter(|_| g.over).map(usize::from);
                eprintln!("{map} {} vs {}: {:?} at {:.1} min, replay {}", a.key(), b.key(), winner, g.tick as f64 / 1800.0, if replay_ok { "ok" } else { "DIFFERS" });
                rows.lock().unwrap().push(Row { map, a, b, winner, minutes: g.tick as f64 / 1800.0, replay_ok });
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let rows = rows.lock().unwrap();
    println!("# 1v1 map pool: bot balance lab\n");
    println!("{total} matches, bot level {level}, every pairing of the six nations from both starts, desktop default rules.\n");
    println!("| Map | Start A wins | Start B wins | Unfinished | Median length | Replays identical |");
    println!("|---|---|---|---|---|---|");
    for (map, _) in &maps {
        let r: Vec<&Row> = rows.iter().filter(|r| &r.map == map).collect();
        let a = r.iter().filter(|r| r.winner == Some(0)).count();
        let b = r.iter().filter(|r| r.winner == Some(1)).count();
        let u = r.len() - a - b;
        let mut m: Vec<f64> = r.iter().map(|r| r.minutes).collect();
        m.sort_by(|x, y| x.total_cmp(y));
        let med = m.get(m.len() / 2).copied().unwrap_or(0.0);
        let ok = r.iter().filter(|r| r.replay_ok).count();
        println!("| {map} | {a} | {b} | {u} | {med:.1} min | {ok}/{} |", r.len());
    }
    println!("\n| Nation | Won | Lost | Unfinished |");
    println!("|---|---|---|---|");
    let mut t: BTreeMap<&str, (u32, u32, u32)> = BTreeMap::new();
    for r in rows.iter() {
        for (i, f) in [r.a, r.b].iter().enumerate() {
            let e = t.entry(f.key()).or_default();
            match r.winner {
                Some(w) if w == i => e.0 += 1,
                Some(_) => e.1 += 1,
                None => e.2 += 1,
            }
        }
    }
    for (f, (w, l, u)) in t {
        println!("| {f} | {w} | {l} | {u} |");
    }
}
