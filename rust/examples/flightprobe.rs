//! Flight-path probe: `flightprobe [unit,unit..] [scenario]`.
//! Flies every aircraft (or the listed ones) through idle, move, attack and
//! attack-move scenarios and reports how they turn: the tightest turn
//! radius, the fastest yaw rate, ticks spent hovering, and how far the
//! nose (the way it moves) strays from the heading the sim keeps.
use faultline_core::*;

fn game() -> Game {
    let mut g = Game::new_on_map(
        Config {
            seed: 7,
            half_extent_milli: 1,
            players: vec![
                PlayerConfig { faction: Faction::Coalition, team: 0, starting_credits: 6000 },
                PlayerConfig { faction: Faction::Meridian, team: 1, starting_credits: 6000 },
            ],
        },
        "dustdevil",
    )
    .expect("map");
    g.set_fog(false);
    g
}

fn spawn(g: &mut Game, owner: usize, id: &str, x: i32, z: i32) -> EntityId {
    g.players[owner].credits += 100_000;
    g.command(owner, Command::SpawnCatalogUnit { unit_id: id.into(), x, z }).unwrap();
    *g.entities.keys().max().unwrap()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let cat = data::GameCatalog::embedded();
    let mut ids: Vec<String> = cat.raw()["units"]
        .as_object()
        .unwrap()
        .iter()
        .filter(|(_, d)| d["kind"] == "unit" && d["tags"].as_array().is_some_and(|t| t.iter().any(|v| v == "air")))
        .map(|(k, _)| k.clone())
        .collect();
    if let Some(list) = a.get(1).filter(|s| !s.is_empty() && *s != "all") {
        ids = list.split(',').map(String::from).collect();
    }
    let only = a.get(2).cloned();
    println!("{:<12} {:<6} {:<8} {:>7} {:>8} {:>6} {:>6} {:>7}", "unit", "mk", "scen", "minR m", "maxYaw", "hover", "flips", "spd m/s");
    for id in ids {
        let d = &cat.raw()["units"][&id];
        let mk = d["mk"].as_str().unwrap_or("").to_string();
        for scen in ["idle", "move", "attack", "amove"] {
            if only.as_deref().is_some_and(|o| o != scen) {
                continue;
            }
            let mut g = game();
            let t = g.terrain.as_ref().unwrap();
            let (cx, cz) = t.world_cell(0, 0);
            let (cx, cz) = t.nearest_walkable(cx, cz, false, 20).unwrap();
            let (x, z) = t.cell_center(cx, cz);
            let u = spawn(&mut g, 0, &id, x, z);
            g.step();
            let target = spawn(&mut g, 1, "m_t90", x + 90_000, z + 30_000);
            {
                let t = g.entities.get_mut(&target).unwrap();
                t.spec.hp = 10_000_000;
                t.hp = 10_000_000;
                t.spec.damage = 0;
            }
            match scen {
                "move" => g.command(0, Command::Move { ids: vec![u], x: x + 120_000, z: z - 40_000 }).unwrap(),
                "attack" => g.command(0, Command::Attack { ids: vec![u], target }).unwrap(),
                "amove" => g.command(0, Command::AttackMove { ids: vec![u], x: x + 100_000, z: z + 30_000 }).unwrap(),
                _ => {}
            }
            let mut pts: Vec<(f64, f64)> = Vec::new();
            let mut hover = 0;
            for _ in 0..30 * 40 {
                g.step();
                let Some(e) = g.entities.get(&u) else { break };
                if e.parked {
                    continue;
                }
                let p = (f64::from(e.x) / 1000.0, f64::from(e.z) / 1000.0);
                if std::env::var("TRACE").is_ok_and(|t| t == format!("{id}:{scen}")) {
                    println!("t{} ({:.1},{:.1}) w{:?} {:?} eg{:?} orb{:?} fired{:?} hp{}", g.tick, p.0 - f64::from(x) / 1000.0, p.1 - f64::from(z) / 1000.0, e.wing, e.order, e.egress, e.orbit, e.fired_at, e.hp);
                }
                if let Some(q) = pts.last() {
                    if (p.0 - q.0).abs() + (p.1 - q.1).abs() < 1e-9 {
                        hover += 1;
                    }
                }
                pts.push(p);
            }
            // Heading over 3-tick chords (what the renderer would see, smoothed).
            let k = 3;
            let mut heads: Vec<f64> = Vec::new();
            let mut spd = 0.0;
            for w in pts.windows(k + 1) {
                let (dx, dz) = (w[k].0 - w[0].0, w[k].1 - w[0].1);
                let l = (dx * dx + dz * dz).sqrt();
                spd += l;
                if l > 1e-3 {
                    heads.push(dx.atan2(dz));
                }
            }
            spd = spd / pts.len().max(1) as f64 / k as f64 * 30.0;
            let wrap = |a: f64| (a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            let mut max_yaw: f64 = 0.0;
            let mut min_r = f64::INFINITY;
            let mut flips = 0;
            for (i, w) in heads.windows(2).enumerate() {
                let dy = wrap(w[1] - w[0]).abs() * 30.0; // rad/s
                max_yaw = max_yaw.max(dy);
                if dy > 6.0 {
                    flips += 1;
                }
                let step = {
                    let (a, b) = (pts[i + 1], pts[i + 2]);
                    ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt() * 30.0
                };
                if dy > 0.05 && step > 0.5 {
                    min_r = min_r.min(step / dy);
                }
            }
            println!(
                "{:<12} {:<6} {:<8} {:>7.1} {:>7.0}° {:>6} {:>6} {:>7.1}",
                id, mk, scen, min_r, max_yaw.to_degrees(), hover, flips, spd
            );
        }
    }
}
