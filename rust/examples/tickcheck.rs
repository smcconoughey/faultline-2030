//! Is the match still the same after a change that should only save time, and what does a tick cost?
//! `tickcheck play <map> <seats> <seed> <minutes> <out> [<minute>:<state file> ...]` plays bots against
//! each other as the menu sets them up and writes down the fingerprint after every tick, and the whole
//! state once a second.
//! `tickcheck same <a> <b>` compares two of those.
//! `tickcheck time <state file> <ticks> [times]` plays on from a kept state several times over and gives
//! the least time each tick took: average, the slow ones, and which ticks those were.
//! `tickcheck run <state file> <skip> <ticks>` is that once, for a profiler.
//! `tickcheck online <state file>` times what an online match needs besides: the checksum and the
//! copy for the window.
use faultline_core::*;
use std::time::Instant;

const LEVEL: u8 = 2;

struct Sum(u64);
impl std::io::Write for Sum {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        for c in b {
            self.0 = (self.0 ^ u64::from(*c)).wrapping_mul(0x100000001b3);
        }
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn whole(g: &Game) -> u64 {
    let mut s = Sum(0xcbf29ce484222325);
    serde_json::to_writer(&mut s, g).expect("state");
    s.0
}

fn setup(map: &str, seats: usize, seed: u32) -> Game {
    let f = Faction::PLAYABLE;
    let players = (0..seats).map(|i| PlayerConfig { faction: f[(i + seed as usize) % f.len()], team: 100 + i as u8, starting_credits: 5000 }).collect();
    let mut g = Game::new_on_map(Config { seed, half_extent_milli: 1, players }, map).expect("map");
    for i in 0..seats {
        let gens = Game::generals_of(f[(i + seed as usize) % f.len()]);
        if !gens.is_empty() {
            g.set_general(i, &gens[(seed as usize + i) % gens.len()]).ok();
        }
    }
    g.set_drops(true, seed);
    g.set_strategic_points(true);
    g.set_theater(true, seed);
    g
}

fn load(file: &str) -> Game {
    let g: Game = serde_json::from_slice(&std::fs::read(file).expect("file")).expect("state");
    g.chart();
    g
}

fn bots(g: &mut Game) {
    for p in 0..g.players.len() {
        g.ai_step(p, LEVEL).ok();
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let num = |i: usize, d: u64| a.get(i).and_then(|v| v.parse::<u64>().ok()).unwrap_or(d);
    match a[0].as_str() {
        "play" => {
            let mut g = setup(&a[1], num(2, 2) as usize, num(3, 1) as u32);
            let keep: Vec<(u64, &str)> = a[6..].iter().filter_map(|k| k.split_once(':')).map(|(m, f)| (m.parse::<u64>().expect("minute") * 1800, f)).collect();
            let (end, mut out) = (num(4, 10) * 1800, String::new());
            while g.tick < end && !g.over {
                bots(&mut g);
                g.step();
                g.events.clear();
                out += &format!("{} {:016x}", g.tick, g.fingerprint());
                if g.tick % 30 == 0 {
                    out += &format!(" {:016x}", whole(&g));
                }
                out.push('\n');
                if let Some((_, f)) = keep.iter().find(|k| k.0 == g.tick) {
                    std::fs::write(f, serde_json::to_vec(&g).expect("state")).expect("write");
                }
                if g.tick % 1800 == 0 {
                    eprintln!("{} minute {}: {} entities", a[1], g.tick / 1800, g.entities.len());
                    std::fs::write(&a[5], &out).expect("write");
                }
            }
            std::fs::write(&a[5], &out).expect("write");
        }
        "same" => {
            let (x, y) = (std::fs::read_to_string(&a[1]).expect("file"), std::fs::read_to_string(&a[2]).expect("file"));
            let n = x.lines().count().min(y.lines().count());
            match x.lines().zip(y.lines()).find(|(p, q)| p != q) {
                Some((p, q)) => {
                    println!("differs: {p} against {q}");
                    std::process::exit(1);
                }
                None => println!("the same for {n} ticks"),
            }
        }
        "time" => {
            let (first, n) = (load(&a[1]), num(2, 450) as usize);
            let mut least = vec![[f64::MAX; 2]; n];
            for _ in 0..num(3, 3) {
                let mut g = first.clone();
                for l in &mut least {
                    let t = Instant::now();
                    bots(&mut g);
                    let ai = t.elapsed().as_secs_f64() * 1e3;
                    let t = Instant::now();
                    g.step();
                    l[0] = l[0].min(ai);
                    l[1] = l[1].min(t.elapsed().as_secs_f64() * 1e3);
                    g.events.clear();
                }
            }
            let mut all: Vec<(f64, usize)> = least.iter().enumerate().map(|(i, l)| (l[0] + l[1], i)).collect();
            all.sort_by(|a, b| b.0.total_cmp(&a.0));
            let avg = |k: usize| least.iter().map(|l| l[k]).sum::<f64>() / n as f64;
            println!("{}: {} entities, bots {:.2} rules {:.2} average {:.2} ms, 1 in 100 {:.2}, worst {:.2}", a[1], first.entities.len(), avg(0), avg(1), avg(0) + avg(1), all[n / 100].0, all[0].0);
            for (_, i) in all.iter().take(8) {
                println!("  tick {i} (at {}): bots {:.2} rules {:.2}", first.tick + *i as u64, least[*i][0], least[*i][1]);
            }
        }
        "run" => {
            let mut g = load(&a[1]);
            for _ in 0..num(2, 0) {
                bots(&mut g);
                g.step();
                g.events.clear();
            }
            for _ in 0..num(3, 100) {
                measured(&mut g);
            }
            println!("tick {} {:016x}", g.tick, whole(&g));
        }
        "online" => {
            let g = load(&a[1]);
            let (mut sum, mut copy, n) = (f64::MAX, f64::MAX, num(2, 5));
            for _ in 0..n {
                let t = Instant::now();
                std::hint::black_box(checksum(&g));
                sum = sum.min(t.elapsed().as_secs_f64() * 1e3);
                let t = Instant::now();
                std::hint::black_box(copied(&g).tick);
                copy = copy.min(t.elapsed().as_secs_f64() * 1e3);
            }
            println!("checksum {sum:.2} ms, copy {copy:.2} ms");
        }
        _ => {}
    }
}

#[inline(never)]
fn checksum(g: &Game) -> u64 {
    g.fingerprint()
}

#[inline(never)]
fn copied(g: &Game) -> Game {
    g.clone()
}

/// What a profiler should count.
#[inline(never)]
fn measured(g: &mut Game) {
    bots(g);
    g.step();
    g.events.clear();
}
