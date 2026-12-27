//! How smooth a three-player match looks to its guests over a poor line.
//! Every guest plays through a small proxy that delays, jitters and now and
//! then stalls the stream (what a lost packet does to TCP), and draws at its
//! own frame rate, stepping like the desktop game does.
//! `cargo run --release --example laglab [seconds]`
//!
//! `cargo run --release --example laglab slow [seconds] [ms]`: one guest's computer
//! needs that long for every tick; how far does it fall behind, and what does it
//! cost the others?
//!
//! `frames` steps the host from its own frames (a busy window); `clock`
//! steps it from a thread at 30 Hz, as the desktop game hosts.
use faultline_core::*;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
struct Line {
    delay: u64,
    jitter: u64,
    /// Chance in a thousand that a piece is lost and sent again.
    loss: u64,
}

fn pump(mut from: TcpStream, mut to: TcpStream, line: Line, mut rng: u64) {
    let (tx, rx) = mpsc::channel::<(Instant, Vec<u8>)>();
    thread::spawn(move || {
        for (due, data) in rx {
            thread::sleep(due.saturating_duration_since(Instant::now()));
            if to.write_all(&data).is_err() {
                return;
            }
        }
    });
    let mut buf = [0u8; 16 * 1024];
    let mut last = Instant::now();
    while let Ok(n) = from.read(&mut buf) {
        if n == 0 {
            break;
        }
        let mut roll = |n: u64| {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            rng % n.max(1)
        };
        let again = if roll(1000) < line.loss { 200 + line.delay } else { 0 };
        let due = Instant::now() + Duration::from_millis(line.delay + roll(line.jitter + 1) + again);
        // In order: what comes after a late piece waits for it.
        last = last.max(due);
        if tx.send((last, buf[..n].to_vec())).is_err() {
            break;
        }
    }
}

fn proxy(host: SocketAddr, line: Line, seed: u64) -> SocketAddr {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    thread::spawn(move || {
        for s in l.incoming().flatten() {
            let h = TcpStream::connect(host).unwrap();
            for c in [&s, &h] {
                c.set_nodelay(true).unwrap();
            }
            let (s2, h2) = (s.try_clone().unwrap(), h.try_clone().unwrap());
            thread::spawn(move || pump(s, h, line, seed | 1));
            thread::spawn(move || pump(h2, s2, line, (seed * 7919) | 1));
        }
    });
    addr
}

struct Seen {
    freezes: usize,
    /// Pauses too short to call a freeze, but uneven to look at.
    hitches: usize,
    longest: f64,
    jumps: usize,
    behind: f64,
    same: bool,
}

/// One guest's window: `fps` frames a second for `secs` seconds.
fn guest(mut c: LanClient, fps: f64, secs: u64, clock: Arc<AtomicU64>, stop: Arc<AtomicBool>) -> Seen {
    let tick = 1.0 / f64::from(TICKS_PER_SECOND);
    let (mut acc, mut last) = (0.0, Instant::now());
    let mut frame = |c: &mut LanClient| {
        c.poll();
        acc += last.elapsed().as_secs_f64().min(0.1);
        last = Instant::now();
        while acc >= tick {
            acc -= tick;
            c.step();
        }
    };
    while !c.is_started() || c.game.tick < 60 {
        frame(&mut c);
        thread::sleep(Duration::from_millis(5));
    }
    let start = Instant::now();
    let (mut moved, mut seen, mut lag, mut frames) = (Instant::now(), Seen { freezes: 0, hitches: 0, longest: 0.0, jumps: 0, behind: 0.0, same: true }, 0.0, 0);
    let mut next = Instant::now();
    while start.elapsed().as_secs() < secs {
        let was = c.game.tick;
        frame(&mut c);
        if c.game.tick != was {
            let gap = moved.elapsed().as_secs_f64() * 1000.0;
            // Longer than the frames themselves explain.
            seen.freezes += usize::from(gap > 1000.0 / fps + 60.0);
            seen.hitches += usize::from(gap > 1000.0 / fps + 38.0);
            seen.longest = seen.longest.max(gap);
            seen.jumps += usize::from((c.game.tick - was) as f64 > 30.0 / fps + 2.5);
            moved = Instant::now();
        }
        frames += 1;
        lag += clock.load(Ordering::Relaxed).saturating_sub(c.game.tick) as f64 / 30.0 * 1000.0;
        next += Duration::from_secs_f64(1.0 / fps);
        thread::sleep(next.saturating_duration_since(Instant::now()));
    }
    seen.behind = lag / f64::from(frames);
    seen.same = !c.drain_events().iter().any(|e| matches!(e, LanEvent::Desync { .. }));
    stop.store(true, Ordering::Relaxed);
    seen
}

fn run(name: &str, line: Line, host_fps: Option<f64>, guest_fps: f64, secs: u64) -> String {
    let players = (0..3).map(|i| PlayerConfig { faction: Faction::PLAYABLE[i], team: i as u8, starting_credits: 6000 }).collect();
    let mut host = LanHost::bind("tripoint", 7, players, 0, 0).unwrap();
    let addr = SocketAddr::from(([127, 0, 0, 1], host.tcp_port));
    let code = host.join_code().to_owned();
    let clock = Arc::new(AtomicU64::new(0));
    let stop = Arc::new(AtomicBool::new(false));
    let guests: Vec<_> = (0..2)
        .map(|i| {
            let (code, clock, stop) = (code.clone(), clock.clone(), stop.clone());
            let via = proxy(addr, line, 41 + i);
            thread::spawn(move || {
                let c = LanClient::connect(via, &code, &format!("Guest {i}"), None, Duration::from_secs(5)).unwrap();
                guest(c, guest_fps, secs, clock, stop)
            })
        })
        .collect();
    let fps = host_fps.unwrap_or(f64::from(TICKS_PER_SECOND));
    let tick = 1.0 / f64::from(TICKS_PER_SECOND);
    let (mut acc, mut last, mut next) = (0.0, Instant::now(), Instant::now());
    while !guests.iter().all(|g| g.is_finished()) {
        acc += last.elapsed().as_secs_f64().min(0.1);
        last = Instant::now();
        // (Rounding must not turn an even clock into an uneven one.)
        while acc >= tick - 0.002 {
            acc -= tick;
            host.step();
        }
        host.poll();
        host.drain_events();
        clock.store(host.game.tick, Ordering::Relaxed);
        next += Duration::from_secs_f64(1.0 / fps);
        thread::sleep(next.saturating_duration_since(Instant::now()));
    }
    let mut out = String::new();
    for g in guests {
        let s = g.join().unwrap();
        out += &format!(
            "{name:34} freezes {:4}  hitches {:4}  longest {:4.0} ms  jumps {:4}  behind {:4.0} ms{}\n",
            s.freezes, s.hitches, s.longest, s.jumps, s.behind, if s.same { "" } else { "  DESYNC" }
        );
    }
    out
}

/// Host, a quick guest and a slow one, each stepped on its own clock.
fn slow(secs: u64, burden: u64) {
    let players = (0..3).map(|i| PlayerConfig { faction: Faction::PLAYABLE[i], team: i as u8, starting_credits: 6000 }).collect();
    let mut host = LanHost::bind("tripoint", 7, players, 0, 0).unwrap();
    host.eases = true;
    let addr = SocketAddr::from(([127, 0, 0, 1], host.tcp_port));
    let code = host.join_code().to_owned();
    let stop = Arc::new(AtomicBool::new(false));
    let at: Vec<Arc<AtomicU64>> = (0..2).map(|_| Arc::default()).collect();
    for i in 0..2 {
        let (code, stop, at) = (code.clone(), stop.clone(), at[i].clone());
        thread::spawn(move || {
            let mut c = LanClient::connect(addr, &code, &format!("Guest {i}"), None, Duration::from_secs(5)).unwrap();
            let mut clock = Instant::now();
            while !stop.load(Ordering::Relaxed) {
                c.poll();
                let length = c.tick_length();
                if clock.elapsed() < length {
                    thread::sleep((length - clock.elapsed()).min(Duration::from_millis(5)));
                    continue;
                }
                clock += length;
                if clock.elapsed() > Duration::from_secs(1) {
                    clock = Instant::now();
                }
                let was = c.game.tick;
                c.step();
                if i == 1 {
                    thread::sleep(Duration::from_millis(burden * (c.game.tick - was)));
                }
                at.store(c.game.tick, Ordering::Relaxed);
            }
        });
    }
    let (mut start, mut clock, mut said) = (Instant::now(), Instant::now(), 0);
    while start.elapsed().as_secs() < secs {
        host.poll();
        let length = host.tick_length();
        if clock.elapsed() < length {
            thread::sleep((length - clock.elapsed()).min(Duration::from_millis(5)));
            continue;
        }
        clock += length;
        host.step();
        if host.game.tick < 2 {
            (start, clock) = (Instant::now(), Instant::now());
        }
        if start.elapsed().as_secs() / 5 > said {
            said = start.elapsed().as_secs() / 5;
            let behind = |i: usize| host.game.tick.saturating_sub(at[i].load(Ordering::Relaxed));
            println!("{:3} s: tick {:5}, {:2} % slower, quick guest {:3} ticks behind, slow one {:3}", said * 5, host.game.tick, host.slowed(), behind(0), behind(1));
        }
    }
    stop.store(true, Ordering::Relaxed);
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("slow") {
        let n = |i, d| std::env::args().nth(i).and_then(|v| v.parse().ok()).unwrap_or(d);
        return slow(n(2, 60), n(3, 40));
    }
    let secs = std::env::args().nth(1).and_then(|v| v.parse().ok()).unwrap_or(40);
    let lan = Line { delay: 1, jitter: 1, loss: 0 };
    let good = Line { delay: 20, jitter: 15, loss: 3 };
    let poor = Line { delay: 45, jitter: 50, loss: 10 };
    let mut jobs = Vec::new();
    for (l, line) in [("lan", lan), ("internet", good), ("poor wifi", poor)] {
        for (h, fps) in [("host frames 18 fps", Some(18.0)), ("host clock", None)] {
            jobs.push(thread::spawn(move || run(&format!("{l}, {h}"), line, fps, 60.0, secs)));
        }
    }
    for j in jobs {
        print!("{}", j.join().unwrap());
    }
}
