//! Drives a dozer from every start to every other start and site and says
//! who never got there: `cargo run --release --example ways [map]`.
use faultline_core::*;
/// Milliseconds of processor time so far, whatever else the machine does.
fn cpu() -> f64 {
    let s = std::fs::read_to_string("/proc/self/schedstat").unwrap_or_default();
    s.split(' ').next().and_then(|n| n.parse::<f64>().ok()).unwrap_or(0.0) / 1e6
}

fn main() {
    let map = std::env::args().nth(1).unwrap_or("sanfrancisco".into());
    let n = data::GameCatalog::embedded().map(&map).map_or(8, |m| m["players"].as_u64().unwrap() as usize);
    let config = Config { seed: 1, half_extent_milli: 1, players: (0..n).map(|i| PlayerConfig { faction: Faction::PLAYABLE[0], team: i as u8, starting_credits: 6000 }).collect() };
    let g0 = Game::new_on_map(config, &map).unwrap();
    let mut goals: Vec<(String, i32, i32)> = g0.starts.iter().enumerate().map(|(i, s)| (format!("start{i}"), s.0, s.1)).collect();
    goals.extend(g0.objectives.iter().map(|o| (format!("{}{}", o.kind.id(), o.id), o.x, o.z)));
    let (mut lost, mut slowest) = (0, 0f64);
    for (name, x, z) in &goals {
        let mut g = g0.clone();
        let us: Vec<EntityId> = (0..n).map(|s| g.entities.values().find(|e| e.owner == s && e.kind == EntityKind::Unit).unwrap().id).collect();
        for (s, u) in us.iter().enumerate() {
            let _ = g.command(s, Command::Move { ids: vec![*u], x: *x, z: *z });
        }
        let gap = |g: &Game, u: &EntityId| g.entities.get(u).map_or(-1.0, |e| f64::hypot((e.x - x) as f64, (e.z - z) as f64) / 1000.0);
        let mut there = vec![0.0; n];
        while !g.over && g.tick < 30 * 420 && there.iter().any(|t| *t == 0.0) {
            let t = cpu();
            g.step();
            slowest = slowest.max(cpu() - t);
            for (i, u) in us.iter().enumerate() {
                if there[i] == 0.0 && gap(&g, u) < 30.0 {
                    there[i] = g.tick as f64 / 30.0;
                }
            }
        }
        let short: Vec<String> = (0..n).filter(|i| there[*i] == 0.0).map(|i| format!("{i}: {:.0} m short", gap(&g, &us[i]))).collect();
        lost += short.len();
        println!("{name:<12} seconds {:?} {}", there.iter().map(|t| t.round() as i32).collect::<Vec<_>>(), short.join(", "));
    }
    println!("{lost} never arrived, slowest step {slowest:.0} ms");
}
