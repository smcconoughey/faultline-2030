//! Bot-vs-bot balance check.
//!
//! `cargo run --release --example botmatch [map] [level] [pairings] [seeds]`
//!
//! `pairings` is a comma list like `uk-russia,korea-coalition` (default: every
//! pair of the six factions); `seeds` is how many seeds per pairing (default
//! 2, sides swapped on odd seeds). Pairings run on all cores. FL_SWAP=1 puts
//! player 0 on the map's second start, to tell a start-spot edge from a
//! player-order one; the summary also counts wins by side.
use faultline_core::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let map = args.get(1).cloned().unwrap_or_else(|| "dustdevil".into());
    let level: u8 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(2);
    let fs = Faction::PLAYABLE;
    let pairs: Vec<(Faction, Faction)> = match args.get(3).filter(|s| !s.is_empty() && *s != "all") {
        Some(list) => list
            .split(',')
            .filter_map(|p| {
                let (a, b) = p.split_once('-')?;
                Some((Faction::from_key(a)?, Faction::from_key(b)?))
            })
            .collect(),
        None => {
            let mut v = Vec::new();
            for i in 0..fs.len() {
                for j in i + 1..fs.len() {
                    v.push((fs[i], fs[j]));
                }
            }
            v
        }
    };
    let seeds: u32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(2);
    let jobs: Vec<(Faction, Faction, u32)> = pairs
        .iter()
        .flat_map(|&(a, b)| (1..=seeds).map(move |s| if s % 2 == 0 { (b, a, s) } else { (a, b, s) }))
        .collect();
    let jobs = Arc::new(Mutex::new(jobs));
    let tally: Arc<Mutex<BTreeMap<&'static str, (u32, u32, u32)>>> = Arc::default();
    let sides: Arc<Mutex<[u32; 2]>> = Arc::default();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let (jobs, tally, sides, map) = (jobs.clone(), tally.clone(), sides.clone(), map.clone());
            std::thread::spawn(move || loop {
                let Some((a, b, seed)) = jobs.lock().unwrap().pop() else { break };
                let swap = std::env::var("FL_SWAP").is_ok();
                let spots = if swap { vec![Some(1), Some(0)] } else { vec![] };
                let mut g = Game::new_on_map_at(
                    Config {
                        seed,
                        half_extent_milli: 1,
                        players: vec![
                            PlayerConfig { faction: a, team: 0, starting_credits: 6000 },
                            PlayerConfig { faction: b, team: 1, starting_credits: 6000 },
                        ],
                    },
                    &map,
                    &spots,
                )
                .unwrap();
                let (mut powers, mut research) = ([0; 2], [0; 2]);
                while !g.over && g.tick < 30 * 60 * 30 {
                    if std::env::var("FL_AIREV").is_ok() {
                        g.ai_step(1, level).unwrap();
                        g.ai_step(0, level).unwrap();
                    } else {
                        g.ai_step(0, level).unwrap();
                        g.ai_step(1, level).unwrap();
                    }
                    g.step();
                    if g.tick % 300 == 0 {
                        for e in g.drain_events() {
                            match e {
                                GameEvent::PowerActivated { owner, .. } => powers[owner] += 1,
                                GameEvent::Researched { owner, .. } => research[owner] += 1,
                                _ => {}
                            }
                        }
                    }
                }
                let win = g.win_team.filter(|_| g.over).map(|t| [a, b][t as usize]);
                println!(
                    "{:?} vs {:?} seed {seed}: winner {:?} at {:.1} min, powers used {:?}, researched {:?}, team {:?}",
                    a, b, win, g.tick as f64 / 1800.0, powers, research, g.win_team.filter(|_| g.over)
                );
                if let Some(t) = g.win_team.filter(|_| g.over) {
                    sides.lock().unwrap()[t as usize] += 1;
                }
                let mut t = tally.lock().unwrap();
                for f in [a, b] {
                    let e = t.entry(f.key()).or_default();
                    match win {
                        Some(w) if w == f => e.0 += 1,
                        Some(_) => e.1 += 1,
                        None => e.2 += 1,
                    }
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    println!("faction: won-lost-unfinished");
    for (f, (w, l, u)) in tally.lock().unwrap().iter() {
        println!("  {f}: {w}-{l}-{u}");
    }
    let s = sides.lock().unwrap();
    println!("wins by side: player 0 {}, player 1 {}", s[0], s[1]);
}
