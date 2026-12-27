//! Play each campaign mission with the autopilot and report how it went.
//! `cargo run --release --example campaignprobe [mission index|all] [wrong] [minutes] [seed=N]`
use faultline_core::campaign;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let which: Vec<usize> = match args.first().map(String::as_str) {
        Some("all") | None => (0..campaign::MISSIONS.len()).collect(),
        Some(n) => vec![n.parse().expect("mission index")],
    };
    let wrong = args.iter().any(|a| a == "wrong");
    let seed: u32 = args.iter().find_map(|a| a.strip_prefix("seed=")?.parse().ok()).unwrap_or(1234);
    let mins: u64 = args.iter().filter_map(|a| a.parse::<u64>().ok()).nth(if args.first().is_some_and(|a| a != "all") { 1 } else { 0 }).unwrap_or(25);
    for i in which {
        let (mut g, mut run) = campaign::start(i, seed).expect("mission starts");
        let info = run.info();
        println!("== {} ({}) on {}: {} goals, {} markers", info.title, info.system, info.map, run.goals.len(), run.markers.len());
        let units = |g: &faultline_core::Game, p: usize| g.entities.values().filter(|e| e.owner == p).count();
        println!("   start: you {} things, foes {:?}", units(&g, 0), (1..g.players.len()).map(|p| units(&g, p)).collect::<Vec<_>>());
        for (t, n) in run.take_notes() {
            println!("   [{t:?}] {n}");
        }
        let mut last_goals = String::new();
        while g.tick < mins * 60 * 30 && run.outcome.is_none() {
            run.autopilot(&mut g, wrong);
            for (p, lvl) in run.bots.clone() {
                g.ai_step(p, lvl).ok();
            }
            g.step();
            g.drain_events();
            run.tick(&mut g);
            for (t, n) in run.take_notes() {
                println!("   {:>5} [{t:?}] {n}", g.tick / 30);
            }
            let goals: String = run
                .goals
                .iter()
                .map(|x| format!("{}{}", match x.state { campaign::GoalState::Done => "✓", campaign::GoalState::Failed => "✗", _ => "○" }, x.progress.map_or(String::new(), |(a, b)| format!("{a}/{b}"))))
                .collect::<Vec<_>>()
                .join(" ");
            if (goals != last_goals || g.tick % 1800 == 0) && g.tick % 300 == 0 {
                let foes: Vec<usize> = (1..g.players.len()).map(|p| units(&g, p)).collect();
                println!("   {:>5} goals {goals}  you {} things ${}, foes {foes:?}, strain {}", g.tick / 30, units(&g, 0), g.players[0].credits, g.players[0].strain.band);
                last_goals = goals;
                if std::env::var_os("FL_PROBE_VERBOSE").is_some() && g.tick % 1800 == 0 {
                    for p in 0..g.players.len() {
                        let mut kinds: std::collections::BTreeMap<String, usize> = Default::default();
                        for e in g.entities.values().filter(|e| e.owner == p) {
                            *kinds.entry(e.catalog_id.clone().unwrap_or_default()).or_default() += 1;
                        }
                        println!("         p{p} ${}: {kinds:?}", g.players[p].credits);
                    }
                }
            }
        }
        match &run.outcome {
            Some(o) => println!("   => {} at {}:{:02}: {} (bonus {}/{})", if o.win { "WIN" } else { "LOSS" }, g.tick / 1800, g.tick / 30 % 60, o.why, o.bonus.0, o.bonus.1),
            None => println!("   => unfinished after {mins} min"),
        }
    }
}
