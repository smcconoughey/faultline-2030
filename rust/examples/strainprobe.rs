//! Army value against the supply limit, minute by minute, in bot matches:
//! when logistics strain starts to bite for each nation.
//! `cargo run --release --example strainprobe [map] [level] [minutes] [seeds]`
use faultline_core::*;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let map = a.get(1).map(String::as_str).unwrap_or("dustdevil");
    let level: u8 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(2);
    let mins: u64 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(14);
    let seeds: u32 = a.get(4).and_then(|s| s.parse().ok()).unwrap_or(1);
    let pairs = [
        (Faction::Coalition, Faction::Meridian),
        (Faction::Ashfall, Faction::Uk),
        (Faction::Russia, Faction::Korea),
    ];
    for seed in 1..=seeds {
        for (f0, f1) in pairs {
            let players = [f0, f1]
                .iter()
                .enumerate()
                .map(|(i, f)| PlayerConfig { faction: *f, team: i as u8, starting_credits: 5000 })
                .collect();
            let mut g = Game::new_on_map(Config { seed, half_extent_milli: 1, players }, map).unwrap();
            let mut first = [None::<u64>; 2];
            let mut rows = [String::new(), String::new()];
            while !g.over && g.tick < mins * 1800 {
                for i in 0..2 {
                    g.ai_step(i, level).ok();
                }
                g.step();
                g.drain_events();
                for i in 0..2 {
                    let s = &g.players[i].strain;
                    if s.band > 0 && first[i].is_none() {
                        first[i] = Some(g.tick / 30);
                    }
                    if g.tick % 1800 == 0 {
                        rows[i] += &format!(" {:>3}/{:<3}{}", s.value / 1000, s.free / 1000, ["", "'", "\"", "!"][usize::from(s.band)]);
                    }
                }
            }
            for i in 0..2 {
                println!(
                    "seed {seed} {:<10} first strain {:>5}  upkeep {:>6} |{}",
                    format!("{:?}", g.players[i].faction),
                    first[i].map_or("-".into(), |t| format!("{}:{:02}", t / 60, t % 60)),
                    g.players[i].upkeep,
                    rows[i]
                );
            }
        }
    }
}
