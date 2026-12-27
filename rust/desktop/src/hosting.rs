//! The LAN host's clock.
//!
//! Guests can only run as evenly as the host's ticks leave it. Stepped from
//! the window's frames, a big battle that takes the host 60 ms to draw would
//! reach every guest as ticks in twos and threes, and a minimized window
//! (which gets no frames at all) would freeze them. So the host lives behind
//! a mutex and a thread of its own steps it on the wall clock, whatever the
//! window is doing. The UI reads a copy of the game ([`HostRun::view`]),
//! refreshed once a frame.

use faultline_core::{Game, LanHost, TICKS_PER_SECOND};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// How often the thread looks at the network between ticks.
const POLL: Duration = Duration::from_millis(5);
/// Further behind than this (the computer slept), missed ticks are let go.
const GIVE_UP: u32 = 30;
/// Game events kept for the UI while it is away (only effects and sounds).
const MAX_HELD_EVENTS: usize = 4096;

pub struct Hosted {
    pub host: LanHost,
    /// The wall-clock time up to which ticks have been run.
    clock: Instant,
    /// Time spent simulating since the UI last asked.
    busy: Duration,
}

pub struct HostRun {
    shared: Arc<Mutex<Hosted>>,
    view: Game,
    generation: u64,
    phase: f32,
    busy: Duration,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Hosted {
    /// Run the next tick if it is due. True when it was.
    fn tick(&mut self) -> bool {
        let tick = Duration::from_secs(1) / TICKS_PER_SECOND;
        let start = Instant::now();
        let late = start.duration_since(self.clock);
        if late < tick {
            return false;
        }
        if late > tick * GIVE_UP {
            self.clock = start - tick;
        }
        self.clock += tick;
        self.host.step();
        self.busy += start.elapsed();
        let events = &mut self.host.game.events;
        if events.len() > MAX_HELD_EVENTS {
            let extra = events.len() - MAX_HELD_EVENTS;
            events.drain(..extra);
        }
        true
    }
}

impl HostRun {
    pub fn new(host: LanHost) -> Self {
        let view = host.game.clone();
        let generation = host.setup_generation;
        let now = Instant::now();
        let shared = Arc::new(Mutex::new(Hosted { host, clock: now, busy: Duration::ZERO }));
        let stop = Arc::new(AtomicBool::new(false));
        let thread = {
            let shared = shared.clone();
            let stop = stop.clone();
            std::thread::Builder::new()
                .name("lan-host-clock".into())
                .spawn(move || keep_time(shared, stop))
                .ok()
        };
        Self { shared, view, generation, phase: 0.0, busy: Duration::ZERO, stop, thread }
    }

    pub fn lock(&self) -> MutexGuard<'_, Hosted> {
        self.shared.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn view(&self) -> &Game {
        &self.view
    }
    pub fn view_mut(&mut self) -> &mut Game {
        &mut self.view
    }

    /// Pick up what the clock ran since the last frame. True when the game
    /// moved (or was set up again in the lobby), so the UI should look at its
    /// events.
    pub fn sync(&mut self) -> bool {
        let shared = self.shared.clone();
        let mut h = shared.lock().unwrap_or_else(|e| e.into_inner());
        if self.thread.as_ref().is_none_or(|t| t.is_finished()) {
            // No thread to be had: the window has to do.
            h.host.poll();
            while h.tick() {}
        }
        self.phase = h.clock.elapsed().as_secs_f32();
        self.busy = std::mem::take(&mut h.busy);
        self.refresh(&mut h)
    }

    /// Seconds since the last tick was due, for drawing between ticks.
    pub fn phase(&self) -> f32 {
        self.phase
    }

    /// Time the ticks since the last frame took.
    pub fn busy(&self) -> Duration {
        self.busy
    }

    fn refresh(&mut self, h: &mut Hosted) -> bool {
        let moved = h.host.game.tick != self.view.tick || h.host.setup_generation != self.generation;
        // The guests' last clicks arrive after the match has stopped.
        for (v, p) in self.view.players.iter_mut().zip(&h.host.game.players) {
            v.inputs = p.inputs;
        }
        if moved || !h.host.game.events.is_empty() {
            let events = std::mem::take(&mut h.host.game.events);
            let mut view = h.host.game.clone();
            view.events = events;
            // Events the UI has not drained yet stay with it.
            let mut old = std::mem::take(&mut self.view.events);
            old.append(&mut view.events);
            view.events = old;
            self.view = view;
            self.generation = h.host.setup_generation;
        }
        moved
    }
}

impl Drop for HostRun {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn keep_time(shared: Arc<Mutex<Hosted>>, stop: Arc<AtomicBool>) {
    let tick = Duration::from_secs(1) / TICKS_PER_SECOND;
    while !stop.load(Ordering::Relaxed) {
        let next = {
            let mut h = shared.lock().unwrap_or_else(|e| e.into_inner());
            if !h.tick() {
                h.host.poll();
            }
            h.clock + tick
        };
        // The lock is let go between ticks, also when several are due, and
        // long enough for the window to get at it.
        let wait = next.saturating_duration_since(Instant::now());
        std::thread::sleep(wait.clamp(Duration::from_micros(500), POLL));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use faultline_core::{Faction, LanClient, PlayerConfig};

    /// A window that draws three frames a second still hosts an even match.
    #[test]
    fn the_clock_runs_evenly_whatever_the_window_does() {
        let players = (0..2).map(|i| PlayerConfig { faction: Faction::PLAYABLE[i], team: i as u8, starting_credits: 6000 }).collect();
        let host = LanHost::bind("dustdevil", 7, players, 0, 0).unwrap();
        let (addr, code) = (([127, 0, 0, 1], host.tcp_port).into(), host.join_code().to_owned());
        let mut run = HostRun::new(host);
        let mut guest = LanClient::connect(addr, &code, "Guest", None, Duration::from_secs(5)).unwrap();
        while guest.game.tick < 30 {
            guest.poll();
            guest.step();
            std::thread::sleep(Duration::from_millis(5));
        }
        let start = Instant::now();
        let (from, mut frame, mut moved, mut longest) = (guest.game.tick, start, start, Duration::ZERO);
        while start.elapsed() < Duration::from_secs(4) {
            if frame.elapsed() > Duration::from_millis(330) {
                frame = Instant::now();
                assert!(run.sync());
            }
            let was = guest.game.tick;
            guest.poll();
            guest.step();
            if guest.game.tick != was {
                longest = longest.max(moved.elapsed());
                moved = Instant::now();
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        let ran = guest.game.tick - from;
        assert!((110..=130).contains(&ran), "{ran} ticks in 4 s");
        assert!(longest < Duration::from_millis(150), "stood still for {longest:?}");
    }
}
