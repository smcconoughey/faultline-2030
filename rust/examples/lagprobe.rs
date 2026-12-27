//! What one multiplayer tick costs as a match grows: the simulation, the
//! computer seats, the checksum and a copy of the state, per two minutes.
//! `cargo run --release --example lagprobe [map] [minutes] [seats]`
use faultline_core::*;
use std::time::{Duration, Instant};

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let map = a.first().map_or("dustdevil", String::as_str);
    let minutes: u64 = a.get(1).and_then(|v| v.parse().ok()).unwrap_or(24);
    let seats: usize = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(3);
    let players = (0..seats)
        .map(|i| PlayerConfig { faction: Faction::PLAYABLE[i % Faction::PLAYABLE.len()], team: i as u8, starting_credits: 8000 })
        .collect();
    let mut g = Game::new_on_map(Config { seed: 5, half_extent_milli: 120_000, players }, map).unwrap();
    println!("min  units  step avg   p99    max | bots avg   max | checksum | copy");
    let bucket = 2 * 60 * u64::from(TICKS_PER_SECOND);
    let (mut steps, mut bots) = (Vec::new(), Vec::new());
    while g.tick < minutes * 60 * u64::from(TICKS_PER_SECOND) && !g.over {
        let t = Instant::now();
        for p in 0..seats {
            let _ = g.ai_step(p, 3);
        }
        bots.push(ms(t.elapsed()));
        let t = Instant::now();
        g.step();
        steps.push(ms(t.elapsed()));
        g.events.clear();
        if g.tick % bucket == 0 || g.over {
            let t = Instant::now();
            for _ in 0..50 {
                std::hint::black_box(g.fingerprint());
            }
            let sum = ms(t.elapsed()) / 50.0;
            let t = Instant::now();
            for _ in 0..20 {
                std::hint::black_box(g.clone());
            }
            let copy = ms(t.elapsed()) / 20.0;
            steps.sort_by(f64::total_cmp);
            let avg = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
            println!(
                "{:3}  {:5}  {:7.2} {:6.2} {:6.2} | {:6.2} {:6.2} | {:7.3} | {:.2}",
                g.tick / 1800,
                g.entities.len(),
                avg(&steps),
                steps[steps.len() * 99 / 100],
                steps[steps.len() - 1],
                avg(&bots),
                bots.iter().copied().fold(0.0, f64::max),
                sum,
                copy
            );
            steps.clear();
            bots.clear();
        }
    }
}
