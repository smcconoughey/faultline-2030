//! Network health probe: sim speed, clone/fingerprint cost, snapshot size and
//! that a serialized game restores and keeps stepping identically.
//! `cargo run --release --example netprobe`
use faultline_core::*;
use std::time::Instant;
fn main() {
    let players = vec![
        PlayerConfig {
            faction: Faction::Coalition,
            team: 0,
            starting_credits: 6000,
        },
        PlayerConfig {
            faction: Faction::Meridian,
            team: 1,
            starting_credits: 6000,
        },
        PlayerConfig {
            faction: Faction::Ashfall,
            team: 0,
            starting_credits: 6000,
        },
        PlayerConfig {
            faction: Faction::Coalition,
            team: 1,
            starting_credits: 6000,
        },
    ];
    let mut g = Game::new_on_map(
        Config {
            seed: 5,
            half_extent_milli: 120_000,
            players,
        },
        "dustdevil",
    )
    .unwrap();
    let t = Instant::now();
    for _ in 0..(30 * 60 * 8) {
        for p in 0..4 {
            let _ = g.ai_step(p, 2);
        }
        g.step();
        g.events.clear();
        if g.over {
            break;
        }
    }
    let el = t.elapsed();
    println!(
        "ticks {} in {:?} => {:.0} ticks/s, entities {}",
        g.tick,
        el,
        g.tick as f64 / el.as_secs_f64(),
        g.entities.len()
    );
    let t = Instant::now();
    for _ in 0..100 {
        std::hint::black_box(g.clone());
    }
    println!("clone {:?}", t.elapsed() / 100);
    let t = Instant::now();
    for _ in 0..100 {
        std::hint::black_box(g.fingerprint());
    }
    println!("fingerprint {:?}", t.elapsed() / 100);
    let t = Instant::now();
    let s = serde_json::to_vec(&g).unwrap();
    println!("serialize {} bytes in {:?}", s.len(), t.elapsed());
    let t = Instant::now();
    let mut h: Game = serde_json::from_slice(&s).unwrap();
    println!("deserialize {:?}", t.elapsed());
    println!("roundtrip fp equal {}", h.fingerprint() == g.fingerprint());
    for _ in 0..900 {
        for p in 0..4 {
            let _ = g.ai_step(p, 2);
            let _ = h.ai_step(p, 2);
        }
        g.step();
        h.step();
    }
    println!(
        "after 900 ticks fp equal {}",
        h.fingerprint() == g.fingerprint()
    );
    let gs = serde_json::to_string(&g).unwrap();
    let hs = serde_json::to_string(&h).unwrap();
    println!("after 900 ticks json equal {}", gs == hs);
}
