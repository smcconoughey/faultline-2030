//! Pace report for one bot match: when each side builds, expands, attacks and
//! ranks up, what its army is worth over time, and how long a tick takes.
//! `cargo run --release --example pace [map] [level] [minutes] [seed] [f0,f1]`
use faultline_core::*;
use std::collections::BTreeSet;
use std::time::Instant;

fn faction(s: &str) -> Faction {
    if let Some(f) = Faction::from_key(s) {
        return f;
    }
    match s.chars().next() {
        Some('u') => Faction::Uk,
        Some('r') => Faction::Russia,
        Some('k') => Faction::Korea,
        Some('m') => Faction::Meridian,
        Some('a') => Faction::Ashfall,
        _ => Faction::Coalition,
    }
}

#[derive(Default)]
struct Row {
    bo: Vec<String>,
    seen: BTreeSet<EntityId>,
    b2: Option<u64>,
    unit1: Option<u64>,
    wave1: Option<u64>,
    rank: [Option<u64>; 2],
    army: Vec<i64>,
    credits: Vec<i32>,
    units: Vec<usize>,
    earned: i64,
    last: i32,
    income: Vec<i64>,
    trips: u32,
    paid: i64,
    haul_secs: u32,
    cargo: std::collections::BTreeMap<EntityId, i32>,
    trip: Vec<(u32, i64, u32)>,
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let map = a.get(1).map(String::as_str).unwrap_or("dustdevil");
    let level: u8 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(2);
    let mins: u64 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(30);
    let seed: u32 = a.get(4).and_then(|s| s.parse().ok()).unwrap_or(1);
    let fs: Vec<Faction> = a.get(5).map(String::as_str).unwrap_or("c,m").split(',').map(faction).collect();
    let cat = GameCatalog::embedded();
    let players = fs.iter().enumerate().map(|(i, f)| PlayerConfig { faction: *f, team: i as u8, starting_credits: 5000 }).collect();
    let spots: Vec<Option<usize>> = if std::env::var("FL_SWAP").is_ok() { vec![Some(1), Some(0)] } else { vec![] };
    let mut g = Game::new_on_map_at(Config { seed, half_extent_milli: 1, players }, map, &spots).unwrap();
    let mut rows: Vec<Row> = fs.iter().map(|_| Row { last: 5000, ..Row::default() }).collect();
    let (mut ms, mut worst, mut slow) = (Vec::new(), 0f64, 0u32);
    let mut bucket = (0f64, 0u32);
    while !g.over && g.tick < mins * 1800 {
        let t0 = Instant::now();
        for i in 0..fs.len() {
            g.ai_step(i, level).ok();
        }
        g.step();
        let dt = t0.elapsed().as_secs_f64() * 1000.0;
        bucket = (bucket.0 + dt, bucket.1 + 1);
        worst = worst.max(dt);
        slow += u32::from(dt > 1000.0 / 30.0);
        let secs = g.tick / 30;
        for (i, r) in rows.iter_mut().enumerate() {
            let c = g.players[i].credits;
            r.earned += i64::from((c - r.last).max(0));
            r.last = c;
        }
        for e in g.entities.values().filter(|e| e.cargo_capacity > 0 && e.kind == EntityKind::Unit) {
            let r = &mut rows[e.owner];
            let was = r.cargo.insert(e.id, e.cargo).unwrap_or(0);
            if was > 0 && e.cargo == 0 {
                r.trips += 1;
                r.paid += i64::from(was);
            }
            r.haul_secs += u32::from(g.tick % 30 == 0);
        }
        if g.tick % 60 == 0 {
            for e in g.drain_events() {
                if let GameEvent::RankUp { owner, rank } = e {
                    rows[owner].rank[usize::from(rank.min(2)) - 1].get_or_insert(secs);
                }
            }
            for (i, r) in rows.iter_mut().enumerate() {
                let mut builders = 0;
                let mut fighters = 0;
                for e in g.entities.values().filter(|e| e.owner == i) {
                    let Some(id) = e.catalog_id.as_deref() else { continue };
                    if e.kind == EntityKind::Building {
                        let role = cat.building(id).and_then(|d| d["role"].as_str()).unwrap_or("");
                        if !matches!(role, "hq" | "derrick" | "") && r.seen.insert(e.id) && r.bo.len() < 7 {
                            r.bo.push(format!("{role}@{secs}"));
                        }
                    } else if let Some(d) = cat.unit(id) {
                        builders += usize::from(d["role"] == "builder");
                        fighters += usize::from(d["role"].is_null() && !d["w"].is_null());
                    }
                }
                if builders > 1 {
                    r.b2.get_or_insert(secs);
                }
                if fighters > 0 {
                    r.unit1.get_or_insert(secs);
                }
                if let Some(m) = g.bots.get(&i) {
                    if m.last_wave > 0.0 {
                        r.wave1.get_or_insert(m.last_wave as u64);
                    }
                }
            }
        }
        if g.tick % (150 * 30) == 0 {
            ms.push(bucket.0 / f64::from(bucket.1.max(1)));
            bucket = (0.0, 0);
            for (i, r) in rows.iter_mut().enumerate() {
                let mut v = 0i64;
                let mut n = 0;
                for e in g.entities.values().filter(|e| e.owner == i && e.kind == EntityKind::Unit) {
                    if let Some(d) = e.catalog_id.as_deref().and_then(|id| cat.unit(id)) {
                        n += 1;
                        if d["role"].is_null() && !d["w"].is_null() {
                            v += d["cost"].as_i64().unwrap_or(0);
                        }
                    }
                }
                r.army.push(v);
                r.credits.push(g.players[i].credits);
                r.units.push(n);
                r.income.push(r.earned);
                r.trip.push((r.trips, r.paid, r.haul_secs));
            }
        }
    }
    let o = |v: Option<u64>| v.map_or("null".to_string(), |x| x.to_string());
    let ps: Vec<String> = rows
        .iter()
        .enumerate()
        .map(|(i, r)| {
            format!(
                "{{\"f\":\"{:?}\",\"bo\":{:?},\"b2\":{},\"unit1\":{},\"wave1\":{},\"rank1\":{},\"rank2\":{},\"army\":{:?},\"credits\":{:?},\"units\":{:?},\"earned\":{:?},\"trip\":{:?}}}",
                fs[i], r.bo, o(r.b2), o(r.unit1), o(r.wave1), o(r.rank[0]), o(r.rank[1]), r.army, r.credits, r.units, r.income, r.trip.iter().map(|t| vec![i64::from(t.0), t.1, i64::from(t.2)]).collect::<Vec<_>>()
            )
        })
        .collect();
    println!(
        "{{\"map\":\"{map}\",\"seed\":{seed},\"end\":{:.1},\"over\":{},\"win\":{:?},\"msPerTick\":{:?},\"worstMs\":{:.1},\"slowTicks\":{},\"P\":[{}]}}",
        g.tick as f64 / 1800.0,
        g.over,
        g.win_team.map(|t| format!("{:?}", fs[t as usize])),
        ms.iter().map(|m| (m * 100.0).round() / 100.0).collect::<Vec<_>>(),
        worst,
        slow,
        ps.join(",")
    );
    // FL_GATE=1 (CI): every side gets its second builder, first unit and a
    // working economy in time.
    if std::env::var_os("FL_GATE").is_some() {
        let mut bad = Vec::new();
        for (i, r) in rows.iter().enumerate() {
            if r.b2.is_none_or(|t| t > 100) {
                bad.push(format!("{:?} second builder at {}", fs[i], o(r.b2)));
            }
            if r.unit1.is_none_or(|t| t > 120) {
                bad.push(format!("{:?} first unit at {}", fs[i], o(r.unit1)));
            }
            if r.income.get(1).is_some_and(|&e| e < 12_000) {
                bad.push(format!("{:?} earned only {} by 5 min", fs[i], r.income[1]));
            }
        }
        if !bad.is_empty() {
            eprintln!("FAIL: {}", bad.join("; "));
            std::process::exit(1);
        }
    }
}
