//! Plays the menu's battles ahead and writes them as JSON:
//! `cargo run --release --example menuscenes -- <dir> [map]`, then
//! `gzip -9n <dir>/*.json` and move them to desktop/assets/menu.
use faultline_core::{Config, Faction::*, Game, PlayerConfig};

fn main() {
    let dir = std::env::args().nth(1).expect("where to write");
    let only = std::env::args().nth(2);
    let all = [
        ("crossroads", 7, 400, vec![Coalition, Russia, Uk, Korea]),
        ("starfall", 11, 380, vec![Coalition, Meridian, Ashfall, Russia, Uk]),
        ("whiteout", 5, 400, vec![Russia, Coalition, Korea, Uk]),
        ("atoll", 3, 380, vec![Meridian, Coalition, Russia, Korea]),
        ("slagworks", 9, 400, vec![Uk, Russia, Meridian, Coalition]),
        ("sanfrancisco", 4, 420, vec![Coalition, Russia, Uk, Meridian, Korea]),
    ];
    std::thread::scope(|s| {
        for (map, seed, secs, sides) in all.iter().filter(|a| only.as_deref().is_none_or(|o| o == a.0)) {
            let dir = &dir;
            s.spawn(move || {
                let players = sides.iter().enumerate().map(|(i, f)| PlayerConfig { faction: *f, team: 100 + i as u8, starting_credits: 5000 }).collect();
                let spots: Vec<Option<usize>> = (0..sides.len()).map(Some).collect();
                let mut g = Game::new_on_map_at(Config { seed: *seed, half_extent_milli: 1, players }, map, &spots).unwrap();
                for (i, f) in sides.iter().enumerate() {
                    let gens = Game::generals_of(*f);
                    g.set_general(i, &gens[(*seed as usize + i) % gens.len()]).ok();
                }
                g.set_fog(false);
                for _ in 0..30 * secs {
                    for i in 0..sides.len() {
                        g.ai_step(i, 2).ok();
                    }
                    g.step();
                }
                g.drain_events();
                let json = serde_json::to_vec(&g).unwrap();
                println!("{map}: {} things, {} KB, over {}", g.entities.len(), json.len() / 1024, g.over);
                std::fs::write(format!("{dir}/{map}.json"), json).unwrap();
            });
        }
    });
}
