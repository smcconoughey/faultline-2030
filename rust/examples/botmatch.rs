use faultline_core::*;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let map = args.get(1).map(String::as_str).unwrap_or("dustdevil");
    let level: u8 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(2);
    let fs = [Faction::Coalition, Faction::Meridian, Faction::Ashfall];
    for (a, b) in [(0, 1), (1, 2), (2, 0), (1, 0), (2, 1), (0, 2)] {
        for seed in [1u32, 2] {
            let mut g = Game::new_on_map(Config { seed, half_extent_milli: 1, players: vec![
                PlayerConfig { faction: fs[a], team: 0, starting_credits: 6000 },
                PlayerConfig { faction: fs[b], team: 1, starting_credits: 6000 }] }, map).unwrap();
            while !g.over && g.tick < 30 * 60 * 30 {
                g.ai_step(0, level).unwrap(); g.ai_step(1, level).unwrap(); g.step();
                if g.tick % 3000 == 0 { g.drain_events(); }
            }
            println!("{:?} vs {:?} seed {seed}: winner {:?} at {:.1} min", fs[a], fs[b], g.win_team.map(|t| fs[[a, b][t as usize]]), g.tick as f64 / 1800.0);
        }
    }
}
