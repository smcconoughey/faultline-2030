//! The clock an online match runs on.
//!
//! Guests can only run as evenly as the host's ticks leave it. Stepped from
//! the window's frames, a big battle that takes the host 60 ms to draw would
//! reach every guest as ticks in twos and threes, and a minimized window
//! (which gets no frames at all) would freeze them. A guest's window, the
//! other way round, stood still for every tick that took long. So either side
//! lives behind a mutex and a thread of its own steps it on the wall clock,
//! whatever the window is doing, and lays out a copy of the game after every
//! tick. The window takes the copies ([`Run::view`]) and never waits.

use faultline_core::{Game, LanClient, LanHost, TICKS_PER_SECOND};
use std::cell::Cell;
use std::collections::VecDeque;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// How often the thread looks at the network between ticks.
const POLL: Duration = Duration::from_millis(5);
/// Further behind than this (the computer slept), missed ticks are let go.
const GIVE_UP: u32 = 30;
/// Game events kept for the UI while it is away (only effects and sounds).
const MAX_HELD_EVENTS: usize = 4096;
/// Copies waiting for the window; it is away or slow if there are more.
const MAX_COPIES: usize = 3;

/// One end of an online match.
pub trait Side: Send + 'static {
    fn poll(&mut self);
    fn step(&mut self);
    fn game(&self) -> &Game;
    fn game_mut(&mut self) -> &mut Game;
    /// Goes up when the match is set up again.
    fn generation(&self) -> u64;
    /// The seat of whoever sits at this computer.
    fn seat(&self) -> Option<usize>;
    /// Time to the next tick: longer when a guest cannot keep up.
    fn tick_length(&self) -> Duration;
}

impl Side for LanHost {
    fn poll(&mut self) {
        LanHost::poll(self);
    }
    fn step(&mut self) {
        LanHost::step(self);
    }
    fn game(&self) -> &Game {
        &self.game
    }
    fn game_mut(&mut self) -> &mut Game {
        &mut self.game
    }
    fn generation(&self) -> u64 {
        self.setup_generation
    }
    fn seat(&self) -> Option<usize> {
        Some(0)
    }
    fn tick_length(&self) -> Duration {
        LanHost::tick_length(self)
    }
}

impl Side for LanClient {
    fn poll(&mut self) {
        LanClient::poll(self);
    }
    fn step(&mut self) {
        LanClient::poll(self);
        LanClient::step(self);
    }
    fn game(&self) -> &Game {
        &self.game
    }
    fn game_mut(&mut self) -> &mut Game {
        &mut self.game
    }
    fn generation(&self) -> u64 {
        self.setup_generation
    }
    fn seat(&self) -> Option<usize> {
        (!self.observer).then_some(self.player)
    }
    fn tick_length(&self) -> Duration {
        LanClient::tick_length(self)
    }
}

pub struct Clocked<S> {
    pub side: S,
    /// The wall-clock time up to which ticks have been run.
    clock: Instant,
    /// Time spent simulating since the last copy.
    busy: Duration,
    /// Tick, setup and clicks of the last copy.
    laid_out: Option<(u64, u64, u32)>,
}

impl<S> Deref for Clocked<S> {
    type Target = S;
    fn deref(&self) -> &S {
        &self.side
    }
}
impl<S> DerefMut for Clocked<S> {
    fn deref_mut(&mut self) -> &mut S {
        &mut self.side
    }
}

/// The game as it stood after a tick.
struct Copy {
    game: Game,
    clock: Instant,
    /// How long after the tick was due.
    late: Duration,
    busy: Duration,
    /// Time to the next one.
    length: Duration,
}

struct Shared<S> {
    side: Mutex<Clocked<S>>,
    copies: Mutex<VecDeque<Copy>>,
    clicks: AtomicU32,
    stop: AtomicBool,
}

pub struct Run<S: Side> {
    shared: Arc<Shared<S>>,
    view: Game,
    clock: Instant,
    /// What the window holds copies back, so that it shows them evenly.
    lag: Duration,
    length: Duration,
    busy: Duration,
    /// Frames in a row that found a tick being run.
    refused: Cell<u32>,
    thread: Option<JoinHandle<()>>,
}
pub type HostRun = Run<LanHost>;
pub type GuestRun = Run<LanClient>;

const TICK: Duration = Duration::from_nanos(1_000_000_000 / TICKS_PER_SECOND as u64);

fn held<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl<S: Side> Clocked<S> {
    /// Run the next tick if it is due. True when it was.
    fn tick(&mut self) -> bool {
        let start = Instant::now();
        let late = start.duration_since(self.clock);
        let length = self.side.tick_length();
        if late < length {
            return false;
        }
        if late > TICK * GIVE_UP {
            self.clock = start - length;
        }
        self.clock += length;
        self.side.step();
        self.busy += start.elapsed();
        true
    }

    /// A copy for the window, if there is anything new.
    fn copy(&mut self) -> Option<Copy> {
        let g = self.side.game();
        let clicks = if g.over { g.players.iter().map(|p| p.inputs).fold(0, u32::wrapping_add) } else { 0 };
        let now = Some((g.tick, self.side.generation(), clicks));
        if self.laid_out == now && g.events.is_empty() {
            return None;
        }
        self.laid_out = now;
        let events = std::mem::take(&mut self.side.game_mut().events);
        let mut game = self.side.game().clone();
        game.events = events;
        Some(Copy { game, clock: self.clock, late: self.clock.elapsed(), busy: std::mem::take(&mut self.busy), length: self.side.tick_length() })
    }
}

/// Events of `old` that nobody has seen stay with the copy that replaces it.
fn hand_on(old: &mut Game, new: &mut Game) {
    let mut events = std::mem::take(&mut old.events);
    events.append(&mut new.events);
    if events.len() > MAX_HELD_EVENTS {
        events.drain(..events.len() - MAX_HELD_EVENTS);
    }
    new.events = events;
}

impl<S: Side> Shared<S> {
    /// One look at the clock and the network, and when to look again.
    fn turn(&self) -> Instant {
        let (copy, next) = {
            let mut s = held(&self.side);
            let clicks = self.clicks.swap(0, Ordering::Relaxed);
            if let Some(p) = s.side.seat().filter(|_| clicks > 0) {
                if let Some(p) = s.side.game_mut().players.get_mut(p) {
                    p.inputs += clicks;
                }
            }
            if !s.tick() {
                s.side.poll();
            }
            (s.copy(), s.clock + s.side.tick_length())
        };
        if let Some(copy) = copy {
            let mut copies = held(&self.copies);
            copies.push_back(copy);
            while copies.len() > MAX_COPIES {
                if let (Some(mut old), Some(new)) = (copies.pop_front(), copies.front_mut()) {
                    hand_on(&mut old.game, &mut new.game);
                    new.busy += old.busy;
                }
            }
        }
        next
    }
}

impl<S: Side> Run<S> {
    pub fn new(side: S) -> Self {
        let clock = Instant::now();
        let view = side.game().clone();
        let laid_out = Some((view.tick, side.generation(), 0));
        let shared = Arc::new(Shared {
            side: Mutex::new(Clocked { side, clock, busy: Duration::ZERO, laid_out }),
            copies: Mutex::default(),
            clicks: AtomicU32::new(0),
            stop: AtomicBool::new(false),
        });
        let thread = {
            let shared = shared.clone();
            std::thread::Builder::new().name("match clock".into()).spawn(move || keep_time(&shared)).ok()
        };
        Self { shared, view, clock, lag: Duration::ZERO, length: TICK, busy: Duration::ZERO, refused: Cell::new(0), thread }
    }

    /// The match itself. Waits for a tick that is being run.
    pub fn lock(&self) -> MutexGuard<'_, Clocked<S>> {
        held(&self.shared.side)
    }

    /// The match itself, unless a tick is being run. After half a second of
    /// ticks it waits for one after all.
    pub fn free(&self) -> Option<MutexGuard<'_, Clocked<S>>> {
        let s = match self.shared.side.try_lock() {
            Ok(s) => s,
            Err(TryLockError::Poisoned(e)) => e.into_inner(),
            Err(TryLockError::WouldBlock) if self.refused.get() < 30 => {
                self.refused.set(self.refused.get() + 1);
                return None;
            }
            Err(TryLockError::WouldBlock) => self.lock(),
        };
        self.refused.set(0);
        Some(s)
    }

    pub fn view(&self) -> &Game {
        &self.view
    }
    pub fn view_mut(&mut self) -> &mut Game {
        &mut self.view
    }

    /// A click or key of whoever sits here.
    pub fn clicked(&self) {
        self.shared.clicks.fetch_add(1, Ordering::Relaxed);
    }

    /// Pick up what the clock ran since the last frame. True when the game
    /// moved (or was set up again in the lobby), so the UI should look at its
    /// events.
    pub fn sync(&mut self) -> bool {
        if self.thread.as_ref().is_none_or(|t| t.is_finished()) {
            // No thread to be had: the window has to do.
            self.shared.turn();
        }
        self.busy = Duration::ZERO;
        let mut moved = false;
        loop {
            let mut copy = {
                let mut copies = held(&self.shared.copies);
                match copies.front() {
                    // Early: it is shown when the one before it is played out.
                    Some(c) if copies.len() < MAX_COPIES && c.game.tick > 0 && c.clock.elapsed() < self.lag => break,
                    Some(_) => copies.pop_front().expect("looked"),
                    None => break,
                }
            };
            // Slow ticks push the picture back at once, quick ones let it
            // catch up little by little.
            self.lag = copy.late.min(TICK).max(self.lag.mul_f32(0.985));
            hand_on(&mut self.view, &mut copy.game);
            self.view = copy.game;
            self.clock = copy.clock;
            self.length = copy.length;
            self.busy += copy.busy;
            moved = true;
        }
        moved
    }

    /// Seconds since the tick on show, for drawing between ticks.
    pub fn phase(&self) -> f32 {
        self.clock.elapsed().saturating_sub(self.lag).as_secs_f32() * TICK.as_secs_f32() / self.length.as_secs_f32()
    }

    /// Time the ticks since the last frame took.
    pub fn busy(&self) -> Duration {
        self.busy
    }
}

impl<S: Side> Drop for Run<S> {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn keep_time<S: Side>(shared: &Shared<S>) {
    while !shared.stop.load(Ordering::Relaxed) {
        let next = shared.turn();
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
