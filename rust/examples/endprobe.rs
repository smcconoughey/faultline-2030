//! How matches end: `cargo run --release --example endprobe [maps] [seeds] [size]`
//! Desktop rules (fog, strategic points). Prints the cause and each team's
//! strength (cost of what it has on the field) when the match is called.
use faultline_core::*;
use std::sync::{Arc, Mutex};

fn strength(g: &Game, team: u8) -> (i64, i64, usize) {
    let (mut army, mut base, mut n) = (0i64, 0i64, 0);
    for e in g.entities.values() {
        if g.players.get(e.owner).map(|p| p.team) != Some(team) {
            continue;
        }
        if e.kind == EntityKind::Unit {
            army += i64::from(e.spec.cost);
            n += 1;
        } else {
            base += i64::from(e.spec.cost);
        }
    }
    (army, base, n)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let maps: Vec<String> = a
        .get(1)
        .map_or("dustdevil,crossroads,tripoint,frostline".into(), |s| {
            s.clone()
        })
        .split(',')
        .map(String::from)
        .collect();
    let seeds: u32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(4);
    let size: usize = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(2);
    let jobs: Vec<(String, u32)> = maps
        .iter()
        .flat_map(|m| (1..=seeds).map(move |s| (m.clone(), s)))
        .collect();
    let jobs = Arc::new(Mutex::new(jobs));
    let n = std::thread::available_parallelism().map_or(4, |n| n.get());
    let hs: Vec<_> = (0..n).map(|_| { let jobs = jobs.clone(); std::thread::spawn(move || loop {
        let Some((map, seed)) = jobs.lock().unwrap().pop() else { break };
        let fs = Faction::PLAYABLE;
        let players: Vec<PlayerConfig> = (0..size).map(|i| PlayerConfig { faction: fs[(seed as usize * 7 + i * 5) % fs.len()], team: (i % 2) as u8 + 1, starting_credits: 6000 }).collect();
        let Ok(mut g) = Game::new_on_map(Config { seed, half_extent_milli: 1, players: players.clone() }, &map) else { println!("{map} {seed}: setup failed"); continue };
        g.set_fog(true); g.set_strategic_points(true); g.set_final_offensive(true);
        let mut log = Vec::new();
        while !g.over && g.tick < 30 * 60 * 45 {
            for i in 0..size { g.ai_step(i, 2).unwrap(); }
            g.step();
            for e in g.drain_events() {
                match e {
                    GameEvent::Defeated { owner } => log.push(format!("p{owner} out @{:.1}", g.tick as f64 / 1800.0)),
                    GameEvent::StrategicPoints { team, pct } => log.push(format!("t{team} vp{pct}% @{:.1}", g.tick as f64 / 1800.0)),
                    _ => {}
                }
            }
        }
        let vpwin = g.over && g.win_team.is_some_and(|t| g.vp.score.get(&t).copied().unwrap_or(0) >= g.vp.goal);
        let s1 = strength(&g, 1); let s2 = strength(&g, 2);
        println!("{map} seed {seed} {:?}: winner {:?} by {} at {:.1} min | t1 army {} base {} units {} | t2 army {} base {} units {} | held {:?} score {:?} goal {} | {}",
            players.iter().map(|p| p.faction).collect::<Vec<_>>(), g.win_team.filter(|_| g.over), if !g.over { "timeout" } else if vpwin { "VP" } else { "elimination" },
            g.tick as f64 / 1800.0, s1.0, s1.1, s1.2, s2.0, s2.1, s2.2, g.vp.held, g.vp.score, g.vp.goal, log.join(", "));
    })}).collect();
    for h in hs {
        h.join().unwrap();
    }
}
