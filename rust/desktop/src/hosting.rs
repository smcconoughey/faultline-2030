//! The LAN host's clock, kept running when the window is not.
//!
//! The match normally advances on the UI frame, one tick at a time, like a
//! local skirmish. But a minimized window gets no frames (eframe skips
//! `update` while minimized on Windows), and every guest would freeze with
//! it. So the host lives behind a mutex, and a small thread steps it on the
//! wall clock whenever the UI has not done so for a moment. The UI reads a
//! copy of the game ([`HostRun::view`]), refreshed after each tick.

use faultline_core::{Game, LanHost, TICKS_PER_SECOND};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// How long the UI may go without stepping before the thread takes over.
const UI_STALE: Duration = Duration::from_millis(250);
/// Game events kept for the UI while it is away (only effects and sounds).
const MAX_HELD_EVENTS: usize = 4096;

pub struct Hosted {
    pub host: LanHost,
    /// The wall-clock time up to which ticks have been run.
    clock: Instant,
    /// Last time the UI stepped the match.
    ui_at: Instant,
}

pub struct HostRun {
    shared: Arc<Mutex<Hosted>>,
    view: Game,
    generation: u64,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl HostRun {
    pub fn new(host: LanHost) -> Self {
        let view = host.game.clone();
        let generation = host.setup_generation;
        let now = Instant::now();
        let shared = Arc::new(Mutex::new(Hosted { host, clock: now, ui_at: now }));
        let stop = Arc::new(AtomicBool::new(false));
        let thread = {
            let shared = shared.clone();
            let stop = stop.clone();
            std::thread::Builder::new()
                .name("lan-host-clock".into())
                .spawn(move || keep_time(shared, stop))
                .ok()
        };
        Self { shared, view, generation, stop, thread }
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

    /// One tick from the UI frame. True when the game moved (or was set up
    /// again in the lobby), so the UI should look at its events.
    pub fn step(&mut self) -> bool {
        let shared = self.shared.clone();
        let mut h = shared.lock().unwrap_or_else(|e| e.into_inner());
        h.ui_at = Instant::now();
        h.clock = h.ui_at;
        h.host.step();
        self.refresh(&mut h)
    }

    /// Poll the network and pick up anything the clock thread ran.
    pub fn sync(&mut self) -> bool {
        let shared = self.shared.clone();
        let mut h = shared.lock().unwrap_or_else(|e| e.into_inner());
        h.host.poll();
        self.refresh(&mut h)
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
        std::thread::sleep(Duration::from_millis(10));
        let mut h = shared.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        if now.duration_since(h.ui_at) < UI_STALE {
            continue;
        }
        // The UI is away: keep the network answered and the clock going.
        h.host.poll();
        let mut n = 0;
        while now.duration_since(h.clock) >= tick && n < 8 {
            h.host.step();
            h.clock += tick;
            n += 1;
        }
        if now.duration_since(h.clock) > tick * 30 {
            // Far behind (a stall): don't try to make it all up.
            h.clock = now;
        }
        let events = &mut h.host.game.events;
        if events.len() > MAX_HELD_EVENTS {
            let extra = events.len() - MAX_HELD_EVENTS;
            events.drain(..extra);
        }
    }
}
