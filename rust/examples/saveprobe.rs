//! Does a saved game carry on exactly as the original? Runs a match with bots
//! (and one scripted player), saves it, loads it back and plays both on side by
//! side. Also times the two ways to load: reading the state, and playing the
//! recorded orders again from the start.
//! `cargo run --release --example saveprobe [map] [minutes] [more minutes] [level] [f0,f1,..]`
use faultline_core::*;
use std::time::Instant;

/// The scripted player: sends a few units somewhere new every few seconds.
fn orders(g: &Game) -> Option<Command> {
    if g.tick % 150 != 0 {
        return None;
    }
    let ids: Vec<EntityId> = g.entities.values().filter(|e| e.owner == 0 && e.kind == EntityKind::Unit && e.spec.damage > 0).map(|e| e.id).take(4).collect();
    let k = (g.tick / 150) as i32;
    (!ids.is_empty()).then_some(Command::AttackMove { ids, x: (k * 37 % 90 - 45) * 1000, z: (k * 53 % 90 - 45) * 1000 })
}

struct Side {
    g: Game,
    ai: Vec<(usize, u64, u8)>,
}

impl Side {
    fn tick(&mut self, rec: Option<&mut Recorder>) {
        let c = orders(&self.g);
        if let Some(r) = rec {
            if let Some(c) = &c {
                r.order(self.g.tick, 0, c);
            }
            r.ai(self.g.tick, &self.ai);
            self.step(c);
            r.stepped(&self.g);
        } else {
            self.step(c);
        }
    }
    fn step(&mut self, c: Option<Command>) {
        if let Some(c) = c {
            let _ = self.g.command(0, c);
        }
        for &(i, _, l) in &self.ai {
            self.g.ai_step(i, l).ok();
        }
        self.g.step();
        self.g.events.clear();
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let num = |i: usize, d: u64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let (mins, more) = (num(1, 10), num(2, 2));
    let fs: Vec<Faction> = a.get(4).map_or("coalition,russia", String::as_str).split(',').map(|f| Faction::from_key(f).expect("faction")).collect();
    let players = fs.iter().enumerate().map(|(i, f)| PlayerConfig { faction: *f, team: i as u8, starting_credits: 5000 }).collect();
    let mut g = Game::new_on_map_at(Config { seed: 11, half_extent_milli: 1, players }, a.first().map_or("dustdevil", String::as_str), &[]).unwrap();
    g.set_drops(true, 11);
    // Everyone is a bot, so the match is as busy as they come.
    let level = num(3, 2) as u8;
    let mut s = Side { ai: (0..g.players.len()).map(|i| (i, 0, level)).collect(), g };
    let mut rec = Recorder::start(&s.g, false);
    let t = Instant::now();
    while s.g.tick < mins * 60 * TICKS_PER_SECOND as u64 && !s.g.over {
        s.tick(Some(&mut rec));
    }
    println!("played to {} s in {:.1?}, {} entities, over {}", s.g.tick / 30, t.elapsed(), s.g.entities.len(), s.g.over);

    let t = Instant::now();
    let copy = s.g.clone();
    println!("copy state   {:.1?}", t.elapsed());
    let t = Instant::now();
    let json = serde_json::to_vec(&copy).unwrap();
    println!("write state  {:.1?}, {} KB", t.elapsed(), json.len() / 1024);
    let t = Instant::now();
    let g: Game = serde_json::from_slice(&json).unwrap();
    println!("read state   {:.1?}, same print {}", t.elapsed(), g.fingerprint() == s.g.fingerprint());
    let r = Replay::from_json(&rec.snapshot(ReplayInfo::default(), &s.g).to_json().unwrap()).unwrap();
    let t = Instant::now();
    let mut pb = Playback::new(r);
    while pb.step() {
        pb.game.events.clear();
    }
    println!("replay again {:.1?}, same print {}", t.elapsed(), pb.game.fingerprint() == s.g.fingerprint());

    let mut l = Side { g, ai: s.ai.clone() };
    let until = s.g.tick + more * 60 * TICKS_PER_SECOND as u64;
    while s.g.tick < until && !s.g.over {
        s.tick(None);
        l.tick(None);
        if s.g.fingerprint() != l.g.fingerprint() {
            println!("DIFFERS at tick {}", s.g.tick);
            std::process::exit(1);
        }
    }
    // The fingerprint leaves some fields out, so compare everything once.
    let whole = serde_json::to_vec(&s.g).unwrap() == serde_json::to_vec(&l.g).unwrap();
    println!("{} s later: print {:016x} on both, whole state equal {whole}", s.g.tick.saturating_sub(until - more * 1800) / 30, s.g.fingerprint());
    std::process::exit(i32::from(!whole));
}
