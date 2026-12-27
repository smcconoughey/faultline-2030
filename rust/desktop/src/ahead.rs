//! The next tick of a match on this computer alone, run on a thread of its
//! own while the window draws the last one: a big battle's slow ticks cost
//! the window nothing. An order given meanwhile makes that tick worthless, and
//! it is run again. Online matches have `hosting.rs`.

use faultline_core::Game;
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::time::{Duration, Instant};

pub type Bots = Vec<(usize, u64, u8)>;

enum Job {
    Run(Box<Game>, Bots),
    /// Taking a game apart takes a while too.
    Drop(Box<Game>),
}

struct Line {
    to: Sender<Job>,
    from: Receiver<(Box<Game>, Duration)>,
}

pub struct Ahead {
    /// Off while tools change the match behind our back.
    on: bool,
    line: Option<Line>,
    under_way: bool,
    /// The game changed since the copy under way was made.
    stale: bool,
    next: Option<(Box<Game>, Duration)>,
    bots: Bots,
    /// Clicks since that copy; they only count, so they are added.
    clicks: u32,
    /// Ticks thrown away in a row for orders given meanwhile.
    wasted: u8,
}

impl Default for Ahead {
    fn default() -> Self {
        let tools = std::env::vars_os().any(|(k, _)| k.to_string_lossy().starts_with("FL_"));
        let on = !tools || std::env::var_os("FL_AHEAD").is_some();
        Self { on, line: None, under_way: false, stale: false, next: None, bots: Bots::new(), clicks: 0, wasted: 0 }
    }
}

fn run(g: &mut Game, bots: &Bots) -> Duration {
    let start = Instant::now();
    for &(i, _, level) in bots {
        g.ai_step(i, level).ok();
    }
    g.step();
    start.elapsed()
}

fn line() -> Option<Line> {
    let ((to, jobs), (done, from)) = (channel(), channel());
    let work = move || {
        for job in jobs {
            if let Job::Run(mut g, bots) = job {
                let busy = run(&mut g, &bots);
                if done.send((g, busy)).is_err() {
                    return;
                }
            }
        }
    };
    std::thread::Builder::new().name("match rules".into()).spawn(work).ok()?;
    Some(Line { to, from })
}

impl Ahead {
    /// Something other than a tick changed the match.
    pub fn touch(&mut self) {
        self.stale = true;
    }

    pub fn clicked(&mut self) {
        self.clicks += 1;
    }

    fn drop_off(&self, g: Box<Game>) {
        if let Some(l) = &self.line {
            l.to.send(Job::Drop(g)).ok();
        }
    }

    fn arrived(&mut self, done: Option<(Box<Game>, Duration)>) {
        self.under_way = false;
        match done {
            Some(d) if !self.stale => self.next = Some(d),
            Some(d) => {
                self.wasted = self.wasted.saturating_add(1);
                self.drop_off(d.0);
            }
            // The thread is gone: the window has to do.
            None => (self.on, self.line) = (false, None),
        }
    }

    fn look(&mut self) {
        if !self.under_way {
            return;
        }
        match self.line.as_ref().map_or(Err(TryRecvError::Disconnected), |l| l.from.try_recv()) {
            Ok(d) => self.arrived(Some(d)),
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => self.arrived(None),
        }
    }

    /// Have the tick after `g` worked on, unless it is.
    pub fn start(&mut self, g: &Game, bots: &Bots) {
        self.look();
        self.stale |= self.bots != *bots;
        if !self.on || self.under_way || (self.next.is_some() && !self.stale) {
            return;
        }
        if self.line.is_none() {
            self.line = line();
        }
        if let Some((old, _)) = self.next.take() {
            self.drop_off(old);
        }
        (self.stale, self.clicks) = (false, 0);
        self.bots.clone_from(bots);
        self.under_way = self.line.as_ref().is_some_and(|l| l.to.send(Job::Run(Box::new(g.clone()), bots.clone())).is_ok());
        self.on = self.under_way;
    }

    /// Turn `g` into the tick after it and tell what that took. None while it
    /// is being worked on, unless the window has to `wait`.
    pub fn step(&mut self, g: &mut Box<Game>, bots: &Bots, me: usize, wait: bool) -> Option<Duration> {
        loop {
            self.start(g, bots);
            if !self.on {
                return Some(run(g, bots));
            }
            if let Some((mut next, busy)) = self.next.take() {
                if let Some(p) = next.players.get_mut(me) {
                    p.inputs += self.clicks;
                }
                // The next one starts from here.
                (self.stale, self.wasted) = (true, 0);
                self.drop_off(std::mem::replace(g, next));
                return Some(busy);
            }
            // Orders without a pause must not keep the match from moving.
            if !wait && self.wasted < 3 {
                return None;
            }
            let done = self.line.as_ref().and_then(|l| l.from.recv().ok());
            self.arrived(done);
        }
    }
}
