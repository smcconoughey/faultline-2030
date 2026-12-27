// No console window behind the game in Windows release builds.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

//! Faultline 2030 desktop client. The screens and HUD follow the browser
//! game (`src/index.tpl.html`, `src/ui.js`): the same menu, skirmish setup,
//! top bar, bottom command bar, minimap, power tiles and after-action report.

use eframe::egui::{self, Color32, Pos2, Vec2};
use faultline_core::{
    Command, Config, EntityId, Faction, Game, LanAdvertisement, LanClient, LanEvent,
    PlayerConfig,
};
use std::time::{Duration, Instant};

mod ahead;
mod art;
mod audio;
mod books;
mod boulders;
mod assets3d;
mod campaign;
mod canal;
mod callsigns;
mod career;
mod cat;
mod chat;
mod city;
mod crew;
mod crewguns;
mod cull;
mod daylight;
mod debrief;
mod bases;
mod beasts;
mod breeds;
mod digs;
mod director;
mod depot;
mod dressing;
mod edges;
mod flora;
mod flyover;
mod front;
mod launch;
mod liftoff;
mod land;
mod landing;
mod lawn;
mod life;
mod lying;
mod hands;
mod herds;
mod roadside;
mod scenes;
mod sights;
mod folk;
mod firewall;
mod flights;
mod fx;
mod glyph;
mod guns;
mod gait;
mod hillring;
mod homes;
mod hosting;
mod hover;
mod hud;
mod hudshots;
mod icons;
mod facts;
mod intros;
mod keys;
mod looks;
mod marks;
mod menu;
mod meter;
mod moorings;
mod motors;
mod near;
mod night;
mod navlights;
mod sites;
mod soil;
mod skin;
mod observe;
mod ops;
mod paces;
mod repairs;
mod raids;
mod replays;
mod riders;
mod rotor;
mod rubble;
mod scars;
mod scaffold;
mod shore;
mod pads;
mod post;
mod prefs;
mod props;
mod saves;
mod soundscape;
mod soundtrack;
mod spread;
mod strikes;
mod theme;
mod tour;
mod tracks;
mod people;
mod trenches;
mod update;
mod veil;
mod view3d;
mod gauge;
mod ground;
mod sense;
mod storms;
mod voice;
mod wear;
mod weather;
mod works;
mod world;

fn main() -> eframe::Result {
    prefs::report_crashes();
    let mut wgpu_options = eframe::WgpuConfiguration::default();
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut wgpu_options.wgpu_setup {
        setup.power_preference = eframe::egui_wgpu::wgpu::PowerPreference::HighPerformance;
        // GPU timers, where there are any, steer the resolution (post.rs).
        let base = setup.device_descriptor.clone();
        setup.device_descriptor = std::sync::Arc::new(move |adapter| {
            let mut d = base(adapter);
            d.required_features |= adapter.features() & eframe::egui_wgpu::wgpu::Features::TIMESTAMP_QUERY;
            // One picture more than the 16 of the default: the map from above (lying.rs).
            d.required_limits.max_sampled_textures_per_shader_stage = d.required_limits.max_sampled_textures_per_shader_stage.max(17);
            // An older card gets by with what it has.
            let have = adapter.limits();
            if !d.required_limits.check_limits(&have) {
                eprintln!("graphics: this card offers less than usual, going on with what it has");
                d.required_limits = d.required_limits.or_worse_values_from(&have);
            }
            d
        });
        #[cfg(target_os = "windows")]
        {
            // GL last, for machines whose driver has neither DX12 nor Vulkan.
            setup.instance_descriptor.backends = eframe::egui_wgpu::wgpu::Backends::DX12
                | eframe::egui_wgpu::wgpu::Backends::VULKAN
                | eframe::egui_wgpu::wgpu::Backends::GL;
        }
        #[cfg(target_os = "macos")]
        {
            setup.instance_descriptor.backends = eframe::egui_wgpu::wgpu::Backends::METAL;
        }
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Faultline 2030")
            .with_inner_size([1600.0, 900.0])
            .with_min_inner_size([1100.0, 680.0]),
        wgpu_options,
        // The standard menu closes the game on Cmd+Q before it hears of it.
        #[cfg(target_os = "macos")]
        event_loop_builder: Some(Box::new(|b| {
            winit::platform::macos::EventLoopBuilderExtMacOS::with_default_menu(b, false);
        })),
        ..Default::default()
    };
    audio::init(prefs::get().levels());
    let note = prefs::crash_guard();
    let result = eframe::run_native(
        "Faultline 2030",
        options,
        Box::new(move |cc| {
            let mut app = App::new(cc);
            app.note = note.map(|n| ("Graphics set to Low", n));
            update::start();
            Ok(Box::new(app))
        }),
    );
    let _ = saves::flush();
    prefs::clean_exit();
    result
}

/// Where the match runs: on this machine, hosted for LAN guests, or joined.
pub enum Source {
    Local(Box<Game>),
    Host(Box<hosting::HostRun>),
    Client(Box<hosting::GuestRun>),
    /// A saved match played back.
    Replay(Box<faultline_core::Playback>),
}
impl Source {
    pub fn game(&self) -> &Game {
        match self {
            Source::Local(g) => g,
            Source::Host(h) => h.view(),
            Source::Client(c) => c.view(),
            Source::Replay(r) => &r.game,
        }
    }
    pub fn game_mut(&mut self) -> &mut Game {
        match self {
            Source::Local(g) => g,
            Source::Host(h) => h.view_mut(),
            Source::Client(c) => c.view_mut(),
            Source::Replay(r) => &mut r.game,
        }
    }
    pub fn online(&self) -> bool {
        matches!(self, Source::Host(_) | Source::Client(_))
    }
}

/// One seat as the setup screen made it.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Seat {
    pub name: String,
    pub color: usize,
    /// Bot level 0 easy .. 3 brutal, or None for a person.
    pub ai: Option<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Placing {
    Building,
}

/// Click modes (`setMode` in ui.js).
#[derive(Clone, PartialEq, Debug)]
pub enum Mode {
    Place { def: String, builders: Vec<EntityId> },
    AttackMove,
    /// Force attack: fire on a spot of ground, a bridge or an empty building.
    FireAt,
    /// A nation's order for the night that wants a place (`sim/craft.rs`).
    Craft,
    Guard,
    Sweep,
    /// Helicopters with ropes: pick where the men go down.
    RopeDown,
    /// The general's own ability, where it wants an enemy or a place.
    Edge,
    Mission(String),
    Power(String),
    /// Recruiters: pick a civilian to win over.
    Recruit,
    /// Saboteur agents: pick an enemy building or vehicle.
    Sabotage,
    /// Builders: pick trees, fallen trees or rock to clear.
    Clear,
    /// Builders and engineers: pick a bridge or a building to repair.
    Repair,
}

pub struct Msg {
    pub text: String,
    pub kind: MsgKind,
    pub at: Instant,
    /// What it counts, and since when (see [`Match::tally`]).
    pub tally: Vec<(String, u32)>,
    pub since: Instant,
    /// A click on it goes there.
    pub go: Option<(i32, i32)>,
}
/// An attack on us that goes on: where the last hit was and its tick, and
/// whether it has reached the base.
pub struct Raid {
    x: i32,
    z: i32,
    hit: u64,
    base: bool,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MsgKind {
    Info,
    Good,
    Warn,
}
pub struct Ping {
    pub x: f32,
    pub z: f32,
    pub at: Instant,
    pub color: Color32,
    /// Alerts also pulse on the minimap; order pings stay in the world.
    pub alert: bool,
    /// Who marked the place, when a player did (see `chat::mark`).
    pub by: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Overlay {
    None,
    Pause,
    Help,
    /// Options from the pause menu.
    Options,
    Controls,
    Save,
    Load,
    /// Leaving with progress that is not saved.
    Leave,
}

/// Per-player match statistics for the after-action report.
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Stats {
    pub kills: u32,
    pub lost: u32,
    pub razed: u32,
    pub earned: i64,
    pub spent: i64,
    /// Army value on the field, sampled every 10 seconds.
    pub hist: Vec<i64>,
    /// Actions so far, sampled with it.
    #[serde(default)]
    pub acts: Vec<u32>,
}

pub struct Ended {
    pub win: bool,
    pub can_watch: bool,
    pub at: Instant,
}

/// Camera like `R.cam` in render.js.
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Cam {
    pub x: f32,
    pub z: f32,
    pub dist: f32,
    pub yaw: f32,
    pub y: f32,
}

pub struct Match {
    pub src: Source,
    pub seats: Vec<Seat>,
    pub me: usize,
    pub spectate: bool,
    pub map_id: String,
    pub setup: menu::Setup,
    pub cam: Cam,
    pub sel: Vec<EntityId>,
    /// Shift held for this order: [`Match::submit`] queues unit orders
    /// behind the current ones instead of replacing them.
    pub queue_next: bool,
    pub groups: [Vec<EntityId>; 10],
    pub mode: Option<Mode>,
    pub msgs: Vec<Msg>,
    pub msg_keys: Vec<(String, Instant)>,
    pub pings: Vec<Ping>,
    pub alert_at: Option<(f32, f32)>,
    /// Tick of the last "under attack" warning.
    pub warned: Option<u64>,
    pub raids: Vec<Raid>,
    /// The building last sold: its end is no loss.
    pub sold: Option<EntityId>,
    /// Our construction sites last frame.
    pub building: Vec<EntityId>,
    /// The menu's background battle: no sounds.
    pub quiet: bool,
    pub paused: bool,
    pub speed: f32,
    pub acc: f32,
    /// Seconds a tick was not ready in time, made up for little by little.
    behind: f32,
    ahead: ahead::Ahead,
    pub last: Instant,
    /// In the middle of `step`: an error now leaves the match half moved.
    pub stepping: bool,
    pub overlay: Overlay,
    pub ended: Option<Ended>,
    pub stats: Vec<Stats>,
    pub world: world::WorldCache,
    pub hud: hud::HudState,
    pub status: String,
    pub chat: chat::Chat,
    /// The last lobby change that was refused, and when.
    pub lobby_note: Option<(String, Instant)>,
    /// When the lobby's map last changed: its 3D scene loads once the host
    /// stops flipping through maps.
    lobby_map_at: Option<Instant>,
    pub started: Instant,
    /// Frame rate and how fast the simulation runs against the clock (F10).
    pub perf: Perf,
    /// Credits a moment ago, to count income.
    pub prev_credits: Vec<i32>,
    /// Kills this frame for the career tracker.
    pub kills: Vec<career::Kill>,
    /// Objectives captured by me this frame.
    pub captures: Vec<usize>,
    /// My promotions (new rank) and crates since the career tracker last looked.
    pub promos: Vec<u8>,
    pub crates: Vec<usize>,
    /// The rest of what the after-action report counts.
    pub feed: Vec<career::Feed>,
    /// The opening briefing card (your nation's answer to `cat::PITCH`)
    /// and when it was first drawn; `hud::briefing` clears it.
    pub brief: Option<(faultline_core::Faction, Option<Instant>)>,
    /// Campaign mission script, its current hint, and whether a win was saved.
    pub camp: Option<faultline_core::campaign::Run>,
    pub camp_tip: Option<(String, Instant)>,
    pub camp_saved: bool,
    /// The skirmish recorded for a replay (LAN games record in the core).
    pub rec: Option<faultline_core::Recorder>,
    /// Where this match's replay was saved, to save over it later.
    pub replay_file: Option<std::path::PathBuf>,
    /// Observers: show everything (true) or what [`Match::me`] sees.
    pub see_all: bool,
    /// Replay playback controls, when watching a replay.
    pub replay: Option<observe::ReplayCtl>,
    /// This match in its saves and in the career, so it is counted once.
    pub id: u64,
    /// Ticks of the last autosave and of the last save the player made.
    pub auto_at: u64,
    pub saved_at: Option<u64>,
    /// Quick save or load asked for by key.
    pub ask: Option<keys::Action>,
    /// The Save box: the name typed, and whether it just opened.
    pub save_name: String,
    pub save_new: bool,
    /// Save on the way out: `true` closes the game too.
    pub leaving: Option<bool>,
    /// The flight over the map; an offline match waits for it.
    pub intro: Option<flyover::Intro>,
    pub landed: Option<flyover::Landed>,
    /// When the first tick of a hosted match comes, once its host starts it,
    /// and whether the flight until then has begun.
    pub opening: Option<Instant>,
    pub opened: bool,
}

/// Frame rate and simulation pace over the last two seconds. `FL_PERF=<file>`
/// also appends each reading to a file.
pub struct Perf {
    since: Instant,
    frames: u32,
    ticks: u32,
    worst: f32,
    sim: f32,
    pub show: bool,
    pub line: String,
    log: Option<std::path::PathBuf>,
    started: Instant,
}

impl Perf {
    fn new() -> Self {
        let log = std::env::var_os("FL_PERF").map(std::path::PathBuf::from);
        Self { since: Instant::now(), frames: 0, ticks: 0, worst: 0.0, sim: 0.0, show: log.is_some(), line: String::new(), log, started: Instant::now() }
    }
    fn frame(&mut self, dt: f32) {
        self.frames += 1;
        self.worst = self.worst.max(dt);
    }
    fn ticks(&mut self, n: u32, secs: f32, speed: f32, entities: usize) {
        self.ticks += n;
        self.sim += secs;
        let span = self.since.elapsed().as_secs_f32();
        if span < 2.0 {
            return;
        }
        let rate = self.ticks as f32 / (span * faultline_core::TICKS_PER_SECOND as f32 * speed.max(0.01));
        self.line = format!(
            "{:.0} fps  game clock {:.0}%  slowest frame {:.0} ms  sim {:.1} ms/frame  {} things",
            self.frames as f32 / span,
            rate * 100.0,
            self.worst * 1000.0,
            self.sim * 1000.0 / self.frames.max(1) as f32,
            entities
        );
        if let Some(path) = &self.log {
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
                let _ = writeln!(f, "{:.0}s  {}", self.started.elapsed().as_secs_f32(), self.line);
                let _ = writeln!(f, "{}", meter::report());
            }
        }
        *self = Self { since: Instant::now(), frames: 0, ticks: 0, worst: 0.0, sim: 0.0, show: self.show, line: std::mem::take(&mut self.line), log: self.log.take(), started: self.started };
    }
}

impl Match {
    pub fn game(&self) -> &Game {
        self.src.game()
    }
    pub fn me_player(&self) -> &faultline_core::Player {
        let g = self.game();
        &g.players[self.me.min(g.players.len() - 1)]
    }
    pub fn team(&self) -> u8 {
        self.me_player().team
    }
    /// Observing with the whole map revealed (not through one side's eyes).
    pub fn sees_all(&self) -> bool {
        self.spectate && self.see_all
    }
    pub fn seconds(&self) -> f64 {
        self.game().tick as f64 / faultline_core::TICKS_PER_SECOND as f64
    }
    /// One click or hotkey of mine, for the actions per minute in the report.
    pub fn acted(&mut self) {
        // Nothing counts in the lobby, where the game stands at tick 0.
        if self.spectate || self.quiet || self.ended.is_some() || self.game().tick == 0 {
            return;
        }
        let me = self.me;
        match &mut self.src {
            Source::Local(g) => {
                g.players[me].inputs += 1;
                self.ahead.clicked();
            }
            Source::Client(c) => c.clicked(),
            Source::Host(h) => h.clicked(),
            Source::Replay(_) => {}
        }
    }
    /// Player `i`'s actions so far every ten seconds, and now.
    pub fn actions(&self, i: usize) -> Vec<u32> {
        let now = self.game().players.get(i).map(|p| p.actions());
        self.stats.get(i).map_or(&[][..], |s| &s.acts).iter().copied().chain(now).collect()
    }
    pub fn submit(&mut self, c: Command) -> bool {
        if self.spectate {
            return false;
        }
        let me = self.me;
        let c = if self.queue_next
            && matches!(
                c,
                Command::Move { .. }
                    | Command::AttackMove { .. }
                    | Command::Attack { .. }
                    | Command::Guard { .. }
                    | Command::Capture { .. }
                    | Command::Enter { .. }
                    | Command::Work { .. }
                    | Command::Haul { .. }
                    | Command::Aim { .. }
            ) {
            Command::Queue { cmd: Box::new(c) }
        } else {
            c
        };
        let placing = matches!(c, Command::Construct { .. } | Command::QueueBuild { .. });
        let queueing = matches!(c, Command::QueueBuild { .. });
        let site = match &c {
            Command::Construct { building_id, x, z, rot, .. } | Command::QueueBuild { building_id, x, z, rot, .. } => {
                Some((building_id.clone(), *x, *z, *rot))
            }
            _ => None,
        };
        // A loaded landing craft can only refuse to unload for want of a beach.
        let afloat = matches!(&c, Command::Unload { carrier, .. } if self.game().entities.get(carrier).is_some_and(|e| {
            faultline_core::sim::naval::is_naval(e) && !self.game().occupants(e).is_empty()
        }));
        let asked = voice::ask(&c);
        let r = match &mut self.src {
            Source::Local(g) => {
                let rec = self.rec.get_or_insert_with(|| faultline_core::Recorder::start(g, false));
                rec.order(g.tick, me, &c);
                self.ahead.touch();
                g.command(me, c)
            }
            Source::Host(h) => h.lock().submit_local(c).map(|_| ()),
            Source::Client(cl) => cl.lock().submit(c).map(|_| ()),
            Source::Replay(_) => Err(faultline_core::GameError::InvalidCommand),
        };
        match r {
            Ok(()) => {
                if placing {
                    audio::play(audio::Sfx::Place);
                }
                voice::ordered(self, asked);
                true
            }
            Err(e) => {
                audio::play(audio::Sfx::Deny);
                let why = site.as_ref().and_then(|(id, x, z, rot)| {
                    let g = self.game();
                    let d = cat::cat().building(id)?;
                    let at = |v: i32| if d["plot"] == 1 { v } else { ((f64::from(v) / 2000.0).round() * 2000.0) as i32 };
                    let block = g.placement_blocker(me, d, at(*x), at(*z), *rot);
                    block.map(|b| world::block_text(g, self.team(), b)).or_else(|| {
                        let up = d["needUp"].as_str()?;
                        (!g.players[me].upgrades.contains(up)).then(|| {
                            format!("Research {} first.", cat::upgrade(up).map_or(up, |u| cat::s(u, "name")))
                        })
                    })
                });
                let text = match e {
                    _ if why.is_some() => why.unwrap_or_default(),
                    faultline_core::GameError::InsufficientCredits => "Not enough cash.".to_owned(),
                    faultline_core::GameError::InsufficientMaterial => format!("Not enough {}.", self.game().material().map_or("material", |m| m.word())),
                    faultline_core::GameError::PowerUnavailable => "That power is not ready.".to_owned(),
                    faultline_core::GameError::OutOfReach => "None of your guns reaches that spot.".to_owned(),
                    faultline_core::GameError::InvalidBuilding => "You can't build there.".to_owned(),
                    faultline_core::GameError::InvalidCommand if afloat => "No beach close enough to land on.".to_owned(),
                    faultline_core::GameError::InvalidCommand if queueing => {
                        format!("You can't build there, or the builder already has {} sites waiting.", faultline_core::BUILD_QUEUE)
                    }
                    other => {
                        eprintln!("order refused: {other:?}");
                        "That order can't be carried out.".to_owned()
                    }
                };
                self.msg(&text, MsgKind::Warn, Some("deny"));
                if matches!(e, faultline_core::GameError::InsufficientCredits) {
                    voice::refused(self, true);
                } else if site.is_some() && !text.starts_with("Research") {
                    voice::refused(self, false);
                }
                false
            }
        }
    }
    /// `msg()` in ui.js: keyed messages repeat at most every 4 seconds.
    pub fn msg(&mut self, text: &str, kind: MsgKind, key: Option<&str>) {
        if key.is_none_or(|k| self.due(k, 4)) {
            let now = Instant::now();
            self.msgs.push(Msg { text: text.to_owned(), kind, at: now, tally: Vec::new(), since: now, go: None });
            while self.msgs.len() > 6 {
                self.msgs.remove(0);
            }
        }
    }
    /// News from a place: a click on it goes there.
    pub fn msg_from(&mut self, at: (i32, i32), text: &str, kind: MsgKind) {
        self.msg(text, kind, None);
        if let Some(x) = self.msgs.last_mut() {
            x.go = Some(at);
        }
    }
    /// The same for news that comes again and again: at most every `secs`
    /// seconds. True if it went up.
    pub fn msg_every(&mut self, secs: u64, text: &str, kind: MsgKind, key: &str) -> bool {
        let due = self.due(key, secs);
        if due {
            self.msg(text, kind, None);
        }
        due
    }
    fn due(&mut self, key: &str, secs: u64) -> bool {
        let now = Instant::now();
        match self.msg_keys.iter_mut().find(|(k, _)| k == key) {
            Some(slot) if now.duration_since(slot.1) < Duration::from_secs(secs) => return false,
            Some(slot) => slot.1 = now,
            None => self.msg_keys.push((key.to_owned(), now)),
        }
        true
    }
    /// "Ready: Raider ×3, Abrams." and "Lost: ...": one message that counts
    /// along for a while. `lost` or trained, `n` more or fewer of `name`.
    pub fn tally(&mut self, lost: bool, name: &str, n: i32) {
        const HOLD: Duration = Duration::from_secs(12);
        let kind = if lost { MsgKind::Warn } else { MsgKind::Info };
        let now = Instant::now();
        let open = |x: &Msg| !x.tally.is_empty() && x.kind == kind && now.duration_since(x.since) < HOLD;
        let i = match self.msgs.iter().rposition(open) {
            Some(i) => i,
            None if n < 0 => return,
            None => {
                self.msg("", kind, None);
                self.msgs.len() - 1
            }
        };
        let x = &mut self.msgs[i];
        match x.tally.iter_mut().find(|t| t.0 == name) {
            Some(t) => t.1 = t.1.saturating_add_signed(n),
            None if n > 0 => x.tally.push((name.to_owned(), n as u32)),
            None => {}
        }
        x.tally.retain(|t| t.1 > 0);
        if x.tally.is_empty() {
            self.msgs.remove(i);
            return;
        }
        let list: Vec<String> = x.tally.iter().map(|(name, n)| if *n > 1 { format!("{name} ×{n}") } else { name.clone() }).collect();
        x.text = format!("{}: {}.", if lost { "Lost" } else { "Ready" }, list.join(", "));
        x.at = now;
    }
    /// Whether the player is looking at this place, near enough to see what
    /// goes on there.
    pub fn watching(&self, (x, z): (i32, i32)) -> bool {
        (x as f32 / 1000.0 - self.cam.x).hypot(z as f32 / 1000.0 - self.cam.z) < self.cam.dist.min(110.0) * 0.7
    }
    pub fn ping(&mut self, x: i32, z: i32, color: Color32) {
        self.pings.push(Ping { x: x as f32 / 1000.0, z: z as f32 / 1000.0, at: Instant::now(), color, alert: false, by: None });
    }

    /// A ping that also pulses on the minimap.
    pub fn alert_ping(&mut self, x: i32, z: i32, color: Color32) {
        self.pings.push(Ping { x: x as f32 / 1000.0, z: z as f32 / 1000.0, at: Instant::now(), color, alert: true, by: None });
    }

    /// Advance the simulation by real time, running bots for computer seats.
    pub fn step(&mut self) {
        self.stepping = true;
        self.advance();
        self.stepping = false;
    }

    fn advance(&mut self) {
        let now = Instant::now();
        let raw = now.duration_since(self.last).as_secs_f32();
        let dt = strikes::dev::dt(raw.min(0.1));
        self.last = now;
        self.perf.frame(raw);
        let mut notes: Vec<(String, MsgKind)> = Vec::new();
        let mut to_ai: Vec<usize> = Vec::new();
        let mut said: Vec<LanEvent> = Vec::new();
        let before = self.src.game().tick;
        let mut moved = false;
        let seat_name = |seats: &[Seat], p: usize| seats.get(p).map_or_else(|| format!("Player {}", p + 1), |s| s.name.clone());
        match &mut self.src {
            Source::Host(run) => {
                if run.sync() {
                    moved = true;
                }
                // While a tick is being run the news waits for the next frame.
                if let Some(mut guard) = run.free() {
                    let h = &mut guard.side;
                    self.opening = h.opening();
                    for (s, &c) in self.seats.iter_mut().zip(h.colors()) {
                        s.color = usize::from(c);
                    }
                    for (p, name) in h.names() {
                        if let Some(s) = self.seats.get_mut(p) {
                            if s.ai.is_none() {
                                s.name = name;
                            }
                        }
                    }
                    for ev in h.drain_events() {
                        match ev {
                            LanEvent::PeerJoined { player, name } => {
                                if let Some(s) = self.seats.get_mut(player) {
                                    s.name = name.clone();
                                }
                                notes.push((format!("{name} joined."), MsgKind::Good));
                            }
                            LanEvent::PeerLeft { player, resumable: true } if h.has_started() => notes.push((
                                format!("{} lost connection. Holding their seat.", seat_name(&self.seats, player)),
                                MsgKind::Warn,
                            )),
                            LanEvent::SeatToAi { player } => to_ai.push(player),
                            LanEvent::Resumed => notes.push(("Match resumed.".into(), MsgKind::Info)),
                            LanEvent::ObserverJoined { name } => notes.push((format!("{name} is watching."), MsgKind::Info)),
                            LanEvent::ObserverLeft { name } => notes.push((format!("{name} stopped watching."), MsgKind::Info)),
                            ev @ (LanEvent::Chat { .. } | LanEvent::MapPing { .. }) => said.push(ev),
                            _ => {}
                        }
                    }
                    self.status = if h.is_started() {
                        slowed(h.slowed())
                    } else if h.has_started() {
                        let waiting = h.waiting_for();
                        match waiting.first() {
                            Some((p, left)) if !left.is_zero() => format!(
                                "Paused: waiting for {} to reconnect ({} s, then the AI takes over).",
                                seat_name(&self.seats, *p),
                                left.as_secs()
                            ),
                            Some((p, _)) => format!("Paused: bringing {} back in sync.", seat_name(&self.seats, *p)),
                            None => "Paused.".into(),
                        }
                    } else {
                        let internet = if h.match_service().is_none() {
                            String::new()
                        } else if h.public_address().is_none() {
                            " Registering with the match service…".into()
                        } else {
                            let router = h.router_port().map(|r| format!(" ({})", r.describe())).unwrap_or_default();
                            format!(" Internet room {}{router}.", h.room())
                        };
                        format!(
                            "Game open: send the invite to your friends.{internet} Players {}/{}.",
                            h.connected_players(),
                            h.player_capacity()
                        )
                    };
                }
            }
            Source::Client(run) => {
                if run.sync() {
                    moved = true;
                }
                if let Some(mut guard) = run.free() {
                    let c = &mut guard.side;
                    self.opening = c.opening();
                    for (s, &col) in self.seats.iter_mut().zip(c.colors()) {
                        s.color = usize::from(col);
                    }
                    for (&p, name) in c.names() {
                        if let Some(s) = self.seats.get_mut(p) {
                            if s.ai.is_none() {
                                s.name = name.clone();
                            }
                        }
                    }
                    for ev in c.drain_events() {
                        match ev {
                            LanEvent::Reconnected => notes.push(("Reconnected to the host.".into(), MsgKind::Good)),
                            LanEvent::HostLeft => notes.push(("The host closed the match.".into(), MsgKind::Warn)),
                            LanEvent::SeatToAi { player } => to_ai.push(player),
                            LanEvent::PeerLeft { player, resumable: true } => notes.push((
                                format!("{} lost connection.", seat_name(&self.seats, player)),
                                MsgKind::Warn,
                            )),
                            ev @ (LanEvent::Chat { .. } | LanEvent::MapPing { .. }) => said.push(ev),
                            LanEvent::CommandRejected(why) if why == "unknown-message" => {
                                self.chat.refuse("The host's version of the game has no chat or map pings.".into());
                            }
                            LanEvent::CommandRejected(why) if c.game.tick == 0 => {
                                let mut why = if why == "rate-limited" { "too many changes at once, try again".to_owned() } else { why };
                                if let Some(first) = why.get_mut(..1) {
                                    first.make_ascii_uppercase();
                                }
                                self.lobby_note = Some((format!("{why}."), Instant::now()));
                            }
                            LanEvent::CommandRejected(why) if why == "rate-limited" => {
                                notes.push(("Too many orders at once; some were dropped.".into(), MsgKind::Warn))
                            }
                            LanEvent::Resumed => notes.push(("Match resumed.".into(), MsgKind::Info)),
                            _ => {}
                        }
                    }
                    self.status = if c.is_disconnected() {
                        "Disconnected from the host.".into()
                    } else if c.is_reconnecting() {
                        "Connection lost. Reconnecting…".into()
                    } else if c.is_started() {
                        match c.rtt_ms() {
                            Some(ms) if ms > 250 => format!("High latency to the host: {ms} ms."),
                            _ if c.lag_ticks() > faultline_core::TICKS_PER_SECOND as u64 => "Catching up with the host…".into(),
                            _ => slowed(c.slowed()),
                        }
                    } else if c.game.tick == 0 {
                        format!("Connected. Waiting for the host to start ({}/{} players).", c.connected_players(), c.player_capacity())
                    } else {
                        "Paused by the host. Waiting for every player to be in sync…".into()
                    };
                }
            }
            Source::Local(_) | Source::Replay(_) => {}
        }
        self.follow_lobby();
        for ev in said {
            chat::on_event(self, ev);
        }
        for p in to_ai {
            let name = seat_name(&self.seats, p);
            notes.push((format!("{name} left. The AI takes over their forces."), MsgKind::Warn));
            if let Some(s) = self.seats.get_mut(p) {
                s.ai = Some(faultline_core::TAKEOVER_LEVEL);
                if !s.name.ends_with(" (AI)") {
                    s.name.push_str(" (AI)");
                }
            }
        }
        for (text, kind) in notes {
            self.msg(&text, kind, None);
        }
        if moved {
            self.after_tick();
        }
        let frozen = (self.paused || self.intro.is_some() || self.overlay != Overlay::None || self.ended.as_ref().is_some_and(|e| !e.can_watch))
            && !self.src.online();
        if frozen {
            self.acc = 0.0;
            self.perf.ticks(0, 0.0, self.speed, self.src.game().entities.len());
            return;
        }
        if observe::seeking(self) {
            self.acc = 0.0;
            return;
        }
        let tick = 1.0 / faultline_core::TICKS_PER_SECOND as f32;
        let more = self.behind.min(dt * 0.08);
        self.behind -= more;
        self.acc += dt * self.speed + more;
        let mut n = 0;
        let sim_start = Instant::now();
        // An online match runs on a clock of its own (see hosting.rs).
        let mut hosted = Duration::ZERO;
        if let Some((phase, at, busy)) = match &self.src {
            Source::Host(h) => Some((h.phase(), h.view().tick, h.busy())),
            Source::Client(c) => Some((c.phase(), c.view().tick, c.busy())),
            _ => None,
        } {
            self.acc = phase.min(tick * 0.999);
            n = at.saturating_sub(before) as u32;
            hosted = busy;
        }
        let ai: ahead::Bots = self.seats.iter().enumerate().filter_map(|(i, s)| s.ai.map(|l| (i, 0, l))).collect();
        while self.acc >= tick && n < 8 {
            self.acc -= tick;
            n += 1;
            match &mut self.src {
                Source::Local(g) => {
                    if !self.quiet && self.camp.is_none() {
                        self.rec.get_or_insert_with(|| faultline_core::Recorder::start(g, false)).ai(g.tick, &ai);
                    }
                    let Some(busy) = self.ahead.step(g, &ai, self.me, n > 1 || self.acc > tick) else {
                        // Draw on; it is shown as soon as it is there.
                        self.behind = (self.behind + self.acc + tick * 0.001).min(tick * 2.0);
                        self.acc = tick * 0.999;
                        n -= 1;
                        break;
                    };
                    hosted += busy;
                    if let Some(rec) = &mut self.rec {
                        rec.stepped(g);
                    }
                    if let Some(c) = &mut self.camp {
                        c.tick(g);
                    }
                }
                Source::Host(_) | Source::Client(_) => {}
                Source::Replay(r) => {
                    if !r.step() {
                        self.paused = true;
                    }
                }
            }
            self.after_tick();
        }
        if n > 0 && self.camp.is_some() {
            campaign::sync(self);
        }
        if let Source::Local(g) = &self.src {
            self.ahead.start(g, &ai);
        }
        let units = self.src.game().entities.len();
        meter::since(meter::Stage::Sim, sim_start);
        self.perf.ticks(n, (sim_start.elapsed() + hosted).as_secs_f32(), self.speed, units);
    }
    /// An online match that has not started yet.
    pub fn in_lobby(&self) -> bool {
        self.src.online() && self.src.game().tick == 0 && self.opening.is_none()
    }
    /// The host has started it, but its first tick is still to come.
    pub fn waiting(&self) -> bool {
        self.opening.is_some() && self.src.game().tick == 0
    }
    /// The lobby's map stopped changing, so its scene is worth loading.
    pub fn lobby_settled(&self) -> bool {
        self.lobby_map_at.is_none_or(|t| t.elapsed() > Duration::from_millis(1200))
    }
    /// The map, the seats and which seat is ours can all change in the
    /// lobby: keep everything here that was set from them in step.
    fn follow_lobby(&mut self) {
        if !self.in_lobby() {
            return;
        }
        let (map, me, ais, colors, names) = match &self.src {
            Source::Host(run) => {
                let h = run.lock();
                let ais: Vec<Option<u8>> = h.seat_setups().iter().map(|s| s.ai).collect();
                (h.map_id.clone(), 0, ais, h.colors().to_vec(), h.names())
            }
            Source::Client(run) => {
                let c = run.lock();
                let ais = (0..c.game.players.len()).map(|i| c.ai_level(i)).collect();
                (c.map_id.clone(), c.player, ais, c.colors().to_vec(), c.names().clone())
            }
            Source::Local(_) | Source::Replay(_) => return,
        };
        let g = self.src.game();
        // The host may have changed since our copy was taken; next frame then.
        if ais.len() != g.players.len() {
            return;
        }
        self.seats = ais
            .iter()
            .enumerate()
            .map(|(i, &ai)| Seat {
                name: match (ai, names.get(&i)) {
                    (Some(l), _) => format!("{} AI {}", cat::difficulty_names()[usize::from(l.min(3))].1, start_of(g, i).unwrap_or(i) + 1),
                    (None, Some(name)) => name.clone(),
                    (None, None) => "Open seat".into(),
                },
                color: colors.get(i).map_or(i, |&c| usize::from(c)),
                ai,
            })
            .collect();
        if !self.spectate {
            self.me = me;
        }
        self.stats.resize_with(g.players.len(), Stats::default);
        self.prev_credits = g.players.iter().map(|p| p.credits).collect();
        if !self.spectate {
            let f = self.me_player().faction;
            if self.brief.as_ref().is_none_or(|b| b.0 != f) {
                self.brief = (!cat::answer(f).is_empty()).then_some((f, None));
            }
        }
        if self.map_id != map {
            self.setup.map.clone_from(&map);
            self.map_id = map;
            self.world = world::WorldCache::default();
            self.lobby_map_at = Some(Instant::now());
        }
    }
    /// Run `ticks` simulation steps at once (developer hook).
    pub fn fast_forward(&mut self, ticks: u32) {
        self.ahead.touch();
        for _ in 0..ticks {
            if let Source::Local(g) = &mut self.src {
                let ai: Vec<(usize, u64, u8)> = self.seats.iter().enumerate().filter_map(|(i, s)| s.ai.map(|l| (i, 0, l))).collect();
                if !self.quiet && self.camp.is_none() {
                    self.rec.get_or_insert_with(|| faultline_core::Recorder::start(g, false)).ai(g.tick, &ai);
                }
                for &(i, _, level) in &ai {
                    g.ai_step(i, level).ok();
                }
                g.step();
                if let Some(rec) = &mut self.rec {
                    rec.stepped(g);
                }
                if let Some(c) = &mut self.camp {
                    c.tick(g);
                }
            }
            self.after_tick();
            self.world.fx_events.clear();
        }
        self.auto_at = self.game().tick;
        if self.camp.is_some() {
            campaign::sync(self);
        }
    }
    fn after_tick(&mut self) {
        let events = self.src.game_mut().drain_events();
        let g = self.src.game();
        // Income: credits gained between ticks (spending shows as a drop).
        let creds: Vec<i32> = g.players.iter().map(|p| p.credits).collect();
        // Every 10 s of game time (also when several ticks arrive at once).
        let samples = self.stats.first().map_or(0, |s| s.hist.len() as u64);
        let values: Option<Vec<i64>> = (g.tick / (faultline_core::TICKS_PER_SECOND as u64 * 10) > samples).then(|| {
            (0..g.players.len())
                .map(|p| {
                    g.entities
                        .values()
                        .filter(|e| e.owner == p && e.kind == faultline_core::EntityKind::Unit)
                        .map(|e| i64::from(e.spec.cost))
                        .sum()
                })
                .collect()
        });
        for (i, c) in creds.iter().enumerate() {
            if let (Some(prev), Some(st)) = (self.prev_credits.get(i), self.stats.get_mut(i)) {
                if c > prev {
                    st.earned += i64::from(c - prev);
                } else {
                    st.spent += i64::from(prev - c);
                }
            }
        }
        self.prev_credits = creds;
        let owed = (g.tick / (faultline_core::TICKS_PER_SECOND as u64 * 10)).saturating_sub(samples).max(1) as u32;
        for (i, v) in values.into_iter().flatten().enumerate() {
            if let Some(st) = self.stats.get_mut(i) {
                st.hist.push(v);
                // After a gap the actions are spread over it.
                let was = st.acts.last().copied().unwrap_or(0);
                st.acts.push(was + g.players[i].actions().saturating_sub(was) / owed);
            }
        }
        // A medic's patient keeps the rank they had: no promotion.
        let back: Vec<EntityId> = events.iter().filter_map(|e| if let faultline_core::GameEvent::Revived { id, .. } = e { Some(*id) } else { None }).collect();
        for ev in events {
            if matches!(&ev, faultline_core::GameEvent::Promoted { id, .. } if back.contains(id)) {
                continue;
            }
            if matches!(ev, faultline_core::GameEvent::Fired { .. }
                    | faultline_core::GameEvent::BatteryFired { .. }
                    | faultline_core::GameEvent::EntityDestroyed { .. }
                    | faultline_core::GameEvent::Exited { .. }
                    | faultline_core::GameEvent::ChargeSet { .. }
                    | faultline_core::GameEvent::Raid { .. }
                    | faultline_core::GameEvent::Promoted { .. }
                    | faultline_core::GameEvent::Sold { .. }
                    | faultline_core::GameEvent::CrateOpened { .. }
                    | faultline_core::GameEvent::Intercepted { .. }
                    | faultline_core::GameEvent::MineBlast { .. }
                    | faultline_core::GameEvent::Cleared { .. }
                    | faultline_core::GameEvent::CargoDropped { .. }
                    | faultline_core::GameEvent::Revived { .. }
                    | faultline_core::GameEvent::PointDefense { .. }
                    | faultline_core::GameEvent::Microwave { .. }
                    | faultline_core::GameEvent::RoundDown { .. }
                    | faultline_core::GameEvent::RoundLanded { .. }
                    | faultline_core::GameEvent::Blast { .. }
                    | faultline_core::GameEvent::PowerActivated { .. }
                    | faultline_core::GameEvent::Airlanding { .. }
                    | faultline_core::GameEvent::Dropping { .. }
                    | faultline_core::GameEvent::Bombed { .. }
                    | faultline_core::GameEvent::Crushed { .. }
                    | faultline_core::GameEvent::HiveLaunch { .. }
                    | faultline_core::GameEvent::Departed { .. }
                    | faultline_core::GameEvent::Smoke { .. }
                    | faultline_core::GameEvent::Spoofed { .. }
                    | faultline_core::GameEvent::Salvaged { .. }
                    | faultline_core::GameEvent::Cash { .. }
                    | faultline_core::GameEvent::Boosted { .. }
                    | faultline_core::GameEvent::BridgeDown { .. }
                    | faultline_core::GameEvent::BridgeRebuilt { .. }
                    | faultline_core::GameEvent::CivRuined { .. }) {
                self.world.fx_events.push(ev.clone());
            }
            if !self.quiet {
                audio::on_event(self, &ev);
                soundtrack::on_event(self, &ev);
                voice::on_event(self, &ev);
            }
            hud::on_event(self, ev);
        }
        if !self.quiet {
            self.under_attack();
            storms::tell(self, self.src.game().tick.saturating_sub(1));
            self.watch_builds();
            voice::watch(self);
        }
    }

    /// The "built" chime when one of our construction sites finishes.
    fn watch_builds(&mut self) {
        let me = self.me;
        let g = self.src.game();
        let now: Vec<EntityId> = g
            .entities
            .values()
            .filter(|e| e.owner == me && e.construction.is_some())
            .map(|e| e.id)
            .collect();
        let done: Vec<&serde_json::Value> = self
            .building
            .iter()
            .filter_map(|id| g.entities.get(id).filter(|e| !now.contains(id) && e.owner == me && e.construction.is_none()))
            .filter_map(cat::def_of)
            .filter(|d| !cat::earthwork(d))
            .collect();
        self.building = now;
        if done.is_empty() || self.spectate {
            return;
        }
        audio::play(audio::Sfx::Built);
        // A superweapon and a satellite site have a message of their own.
        let names: Vec<&str> = done.iter().filter(|d| d["role"] != "super" && d["sat"].is_null()).map(|d| cat::s(d, "name")).collect();
        if !names.is_empty() {
            self.msg(&format!("Construction complete: {}.", names.join(", ")), MsgKind::Good, None);
        }
    }

    /// "Under attack" when one of our buildings or support units is hit: once
    /// for each attack, however long it goes on, again if it gets to the base,
    /// and at once for one somewhere else. In plain view it takes no alarm.
    fn under_attack(&mut self) {
        const OVER: u64 = 30 * faultline_core::TICKS_PER_SECOND as u64;
        const NEAR: f64 = 60_000.0;
        if self.spectate {
            return;
        }
        let tick = self.src.game().tick;
        let me = self.me;
        self.raids.retain(|r| tick < r.hit + OVER);
        let g = self.src.game();
        let own = |e: &&faultline_core::Entity| e.owner == me && e.kind == faultline_core::EntityKind::Building;
        let far = |e: &faultline_core::Entity, x: i32, z: i32| f64::from(e.x - x).hypot(f64::from(e.z - z));
        let mut fresh: Option<(i32, i32, &str, bool)> = None;
        // The clock has moved on since the hit, by a few ticks if several came at once.
        for e in g.entities.values().filter(|e| e.owner == me && e.hit_at > 0 && tick <= e.hit_at + 5 && !g.hushed(e)) {
            let Some(d) = cat::def_of(e) else { continue };
            let building = own(&e);
            if (building && cat::earthwork(d)) || (!building && d["role"].is_null()) {
                continue;
            }
            // A lone gun out in the field is not the base, nor is a house with our men in it.
            let homely = |o: &faultline_core::Entity| far(o, e.x, e.z) < 45_000.0 && cat::def_of(o).is_some_and(|d| !cat::guard(d) && !cat::earthwork(d) && d["role"] != "civ");
            let base = |known: bool| known || (building && d["role"] != "civ" && (!cat::guard(d) || g.entities.values().filter(own).any(homely)));
            let (news, base) = match self.raids.iter_mut().find(|r| far(e, r.x, r.z) < NEAR) {
                Some(r) => {
                    let was = r.base;
                    *r = Raid { x: e.x, z: e.z, hit: tick, base: base(was) };
                    (r.base && !was, r.base)
                }
                None => {
                    let base = base(false);
                    self.raids.push(Raid { x: e.x, z: e.z, hit: tick, base });
                    (true, base)
                }
            };
            // The base goes before a truck hit in the same tick.
            if news && fresh.is_none_or(|f| base && !f.3) {
                fresh = Some((e.x, e.z, cat::s(d, "name"), base));
            }
        }
        let Some((x, z, name, base)) = fresh else { return };
        self.warned = Some(tick);
        self.alert_at = Some((x as f32 / 1000.0, z as f32 / 1000.0));
        self.alert_ping(x, z, theme::alarm());
        if self.watching((x, z)) {
            self.msg(&format!("{name} under attack."), MsgKind::Warn, None);
            return;
        }
        let look = keys::cap(keys::Action::LastAlert).map_or(String::new(), |k| format!(" Press {k} to look."));
        self.msg(&format!("{name} under attack.{look}"), MsgKind::Warn, None);
        audio::play(audio::Sfx::Alert);
        if base {
            voice::base_attack(self);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Menu,
    Setup,
    Help,
    Credits,
    Record,
    Multi,
    Options,
    Campaign,
    Replays,
    Saves,
    Controls,
    Match,
}

pub struct App {
    pub art: art::Art,
    pub screen: Screen,
    pub setup: menu::Setup,
    pub career: career::CareerFile,
    pub m: Option<Match>,
    /// Bots playing on the menu backdrop.
    pub demo: Option<Match>,
    demo_job: Option<std::thread::JoinHandle<Option<Match>>>,
    pub lan: menu::LanForm,
    pub discovered: Vec<LanAdvertisement>,
    pub gpu_3d: bool,
    pub loading: Option<(menu::Setup, u8)>,
    /// Shown once on the menu, with its title: what went wrong last time.
    pub note: Option<(&'static str, String)>,
    /// Frames in a row that ended in an error.
    falls: u32,
    /// Campaign progress, the mission picked on its screen, and a launch error.
    pub camp_save: campaign::Save,
    pub camp_pick: usize,
    pub camp_error: Option<String>,
    /// Saved replays, read when the Replays screen opens.
    pub replay_list: Option<Vec<replays::Entry>>,
    /// Shown on the Replays screen (a replay that would not open).
    pub replay_note: Option<String>,
    /// The same for saved games.
    pub save_list: Option<Vec<saves::Entry>>,
    pub save_note: Option<String>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let gpu_3d = cc.wgpu_render_state.as_ref().is_some_and(|rs| {
            // The default for both is to end the game.
            rs.device.on_uncaptured_error(std::sync::Arc::new(|e: eframe::egui_wgpu::wgpu::Error| prefs::report("graphics error", &e.to_string())));
            rs.device.set_device_lost_callback(|why, text| prefs::report("graphics device lost", &format!("{why:?}: {text}")));
            gauge::settle(rs);
            view3d::install(rs);
            true
        });
        theme::install_fonts(&cc.egui_ctx);
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        cc.egui_ctx.style_mut_of(egui::Theme::Dark, |style| {
            theme::install_text_styles(style);
            let v = &mut style.visuals;
            v.panel_fill = theme::BG;
            v.window_fill = theme::PAN;
            v.override_text_color = Some(theme::TX);
            v.extreme_bg_color = theme::hex(0x05080b);
            v.selection.bg_fill = theme::alpha(theme::ACC, 0.45);
            for w in [
                &mut v.widgets.inactive,
                &mut v.widgets.hovered,
                &mut v.widgets.active,
                &mut v.widgets.open,
                &mut v.widgets.noninteractive,
            ] {
                w.corner_radius = egui::CornerRadius::ZERO;
            }
            v.widgets.inactive.weak_bg_fill = theme::PAN2;
            v.widgets.inactive.bg_fill = theme::PAN2;
            v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, theme::LINE);
            v.widgets.hovered.weak_bg_fill = theme::PAN2;
            v.widgets.hovered.bg_fill = theme::PAN2;
            v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, theme::ACC);
            v.widgets.active.weak_bg_fill = theme::hex(0x22303d);
            v.widgets.open.weak_bg_fill = theme::PAN2;
            v.widgets.open.bg_stroke = egui::Stroke::new(1.0, theme::ACC);
            v.window_stroke = egui::Stroke::new(1.0, theme::LINE);
            v.popup_shadow = egui::epaint::Shadow::NONE;
            v.menu_corner_radius = egui::CornerRadius::ZERO;
            style.spacing.button_padding = Vec2::new(6.0, 5.0);
            style.spacing.interact_size.y = 28.0;
        });
        let mut app = Self {
            art: art::Art::default(),
            screen: Screen::Menu,
            setup: menu::Setup::last().unwrap_or_else(|| menu::Setup::new("starfall")),
            career: career::CareerFile::load(),
            m: None,
            demo: None,
            demo_job: None,
            lan: menu::LanForm::default(),
            discovered: Vec::new(),
            gpu_3d,
            loading: None,
            replay_list: None,
            replay_note: None,
            save_list: None,
            save_note: None,
            note: None,
            falls: 0,
            camp_save: campaign::Save::load(),
            camp_pick: 0,
            camp_error: None,
        };
        app.camp_pick = app.camp_save.next();
        // FL_CAMPAIGN=<n>: open the campaign screen on mission n (1-6);
        // FL_MISSION=<n> starts that mission (FL_SKIP fast-forwards it).
        if let Some(n) = std::env::var("FL_CAMPAIGN").ok().and_then(|v| v.parse::<usize>().ok()) {
            app.camp_pick = n.saturating_sub(1).min(faultline_core::campaign::MISSIONS.len() - 1);
            app.screen = Screen::Campaign;
        }
        if let Some(n) = std::env::var("FL_MISSION").ok().and_then(|v| v.parse::<usize>().ok()) {
            campaign::launch(&mut app, n.saturating_sub(1));
            let secs: u32 = std::env::var("FL_SKIP").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
            if let Some(m) = &mut app.m {
                m.fast_forward(secs * faultline_core::TICKS_PER_SECOND);
                // FL_MISSION_END=win|lose: call the mission there (end screen shots).
                if let (Ok(how), Some(run)) = (std::env::var("FL_MISSION_END"), m.camp.as_mut()) {
                    let win = how != "lose";
                    let why = if win { "Objectives complete." } else { "The position was lost." };
                    run.outcome = Some(faultline_core::campaign::Outcome { win, why: why.into() });
                }
                campaign::sync(m);
            }
        }
        // FL_OPTIONS=1 opens the Options screen (screenshots).
        if std::env::var_os("FL_OPTIONS").is_some() {
            app.screen = Screen::Options;
        }
        // FL_SCREEN=help|credits|record|campaign opens that menu screen (screenshots).
        if let Ok(s) = std::env::var("FL_SCREEN") {
            match s.as_str() {
                "help" => app.screen = Screen::Help,
                "credits" => app.screen = Screen::Credits,
                "record" => app.screen = Screen::Record,
                "campaign" => app.screen = Screen::Campaign,
                "saves" => app.screen = Screen::Saves,
                "controls" => app.screen = Screen::Controls,
                _ => {}
            }
        }
        // FL_MULTI=1 opens the Multiplayer screen (screenshots).
        // FL_JOIN=<invite> joins that game from it.
        let invite = std::env::var("FL_JOIN").ok();
        if std::env::var_os("FL_MULTI").is_some() || invite.is_some() {
            app.lan.join_now = invite.is_some();
            app.lan.address = invite.unwrap_or_default();
            app.screen = Screen::Multi;
        }
        // FL_REPLAYS=1 opens the Replays screen; FL_REPLAY=<file> plays one
        // (FL_SEEK=<seconds> jumps into it, FL_VIEW=<seat> sees as that seat).
        if std::env::var_os("FL_REPLAYS").is_some() {
            app.screen = Screen::Replays;
        }
        if let Some(path) = std::env::var_os("FL_REPLAY") {
            if let Err(e) = app.watch_replay(std::path::Path::new(&path)) {
                eprintln!("replay: {e}");
            } else if let Some(m) = &mut app.m {
                if let Some(secs) = std::env::var("FL_SEEK").ok().and_then(|v| v.parse::<u64>().ok()) {
                    if let Some(c) = &mut m.replay {
                        c.seek = Some(secs * faultline_core::TICKS_PER_SECOND as u64);
                    }
                }
                if let Some(seat) = std::env::var("FL_VIEW").ok().and_then(|v| v.parse::<usize>().ok()) {
                    observe::view_as(m, Some(seat));
                }
            }
        }
        // FL_LOAD=<file.flsave> opens a saved game (FL_SKIP runs it on).
        if let Some(path) = std::env::var_os("FL_LOAD") {
            let t = Instant::now();
            match app.load_save(std::path::Path::new(&path)) {
                Err(e) => eprintln!("load: {e}"),
                Ok(()) => {
                    eprintln!("loaded in {:.0?}", t.elapsed());
                    let secs: u32 = std::env::var("FL_SKIP").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
                    if let Some(m) = &mut app.m {
                        m.fast_forward(secs * faultline_core::TICKS_PER_SECOND);
                    }
                }
            }
        }
        // FL_SETUP=<map> opens the skirmish setup on that map (screenshots).
        if let Ok(map) = std::env::var("FL_SETUP") {
            app.setup = menu::Setup::new(&map);
            // With FL_FACTIONS=ashfall,...: the slots' factions.
            if let Ok(v) = std::env::var("FL_FACTIONS") {
                for (sl, f) in app.setup.slots.iter_mut().zip(v.split(',')) {
                    sl.faction = Faction::from_key(f);
                }
            }
            app.setup.slots[0].general = std::env::var("FL_GEN").ok();
            app.screen = Screen::Setup;
        }
        // Developer hook: FL_LAN_HOST=<map> opens a LAN game (you, one LAN
        // player seat, one medium AI) straight into the lobby.
        // FL_LAN_YOU=<n> puts you on map start n instead of 1.
        // FL_LAN_TEAMS=1,1,2 sets the teams, in the order of the starts.
        if let Ok(map) = std::env::var("FL_LAN_HOST") {
            let mut s = menu::Setup::new(&map);
            if let Some(sl) = s.slots.get_mut(1) {
                sl.kind = menu::SlotKind::Guest;
            }
            let you = std::env::var("FL_LAN_YOU").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(1).saturating_sub(1);
            if you > 0 && you < s.slots.len() {
                s.slots.swap(0, you);
            }
            if let Ok(v) = std::env::var("FL_LAN_TEAMS") {
                for (sl, t) in s.slots.iter_mut().zip(v.split(',')) {
                    sl.team = t.parse().unwrap_or(0);
                }
            }
            app.lan.load_saved();
            match menu::open_lan(&mut app, s) {
                Err(e) => eprintln!("FL_LAN_HOST: {e}"),
                // For a scripted guest (screenshots of the lobby).
                Ok(()) => {
                    if let Some(Source::Host(run)) = app.m.as_ref().map(|m| &m.src) {
                        let h = run.lock();
                        eprintln!("FL_LAN_HOST: port {} code {}", h.tcp_port, h.join_code());
                    }
                }
            }
        }
        // Developer hook: FL_OBSERVE=<map> starts a bots-only match to watch,
        // FL_SKIP=<seconds> fast-forwards it, FL_FOLLOW keeps the camera on the fighting.
        // FL_PLAY=<map> does the same with seat 0 played by you.
        // FL_POWER=<id>@<x>,<z> calls a commander power there (see strikes::dev, with FL_STEP and FL_FILM).
        let play = std::env::var("FL_PLAY").ok();
        if let Some(map) = std::env::var("FL_OBSERVE").ok().or(play.clone()) {
            let mut s = menu::Setup::new(if map.is_empty() { "dustdevil2" } else { &map });
            // FL_UPG=<faction>: play seat 0 yourself as that faction, with
            // a factory and tech building, its unit-upgrade page open.
            let upg = std::env::var("FL_UPG").ok();
            // FL_GEN=<general>: seat 0's general.
            s.slots[0].general = std::env::var("FL_GEN").ok();
            for (i, sl) in s.slots.iter_mut().enumerate() {
                if i == 0 && upg.is_some() {
                    sl.kind = menu::SlotKind::You;
                    sl.faction = Some(upg.as_deref().and_then(Faction::from_key).unwrap_or(Faction::Coalition));
                } else if play.is_none() || i > 0 {
                    sl.kind = menu::SlotKind::Ai(2);
                }
            }
            // FL_FACTIONS=coalition:c_auto,ashfall: pick the sides, and their generals (screenshots).
            if let Ok(v) = std::env::var("FL_FACTIONS") {
                for (sl, f) in s.slots.iter_mut().zip(v.split(',')) {
                    let (f, general) = f.split_once(':').map_or((f, None), |(f, g)| (f, Some(g.to_owned())));
                    sl.faction = Faction::from_key(f);
                    sl.general = general;
                }
            }
            // FL_NOFOG: watch with fog of war off.
            if std::env::var("FL_NOFOG").is_ok() {
                s.fog = false;
            }
            let mut secs: u32 = std::env::var("FL_SKIP").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
            let mut stage = saves::stage(&s, play.is_some(), secs).filter(|_| std::env::var_os("FL_DEBRIEF").is_none());
            if stage.as_ref().is_some_and(|p| app.open_stage(p)) {
                (secs, stage) = (0, None);
            }
            if app.m.is_some() || app.launch(s).is_ok() {
                if let Some(m) = &mut app.m {
                    // FL_DEBRIEF=win|lose: the match is called after FL_SKIP seconds and the
                    // after-action report opens; with FL_PLAY a bot plays your seat until then.
                    // FL_DEBRIEF_TIP=<key> pins one of its hover cards open.
                    if let Ok(how) = std::env::var("FL_DEBRIEF") {
                        if !m.spectate {
                            m.seats[m.me].ai = Some(2);
                        }
                        for _ in 0..secs {
                            if m.ended.is_some() {
                                break;
                            }
                            m.fast_forward(faultline_core::TICKS_PER_SECOND);
                            menu::feed_tracker(m, &mut app.career);
                        }
                        m.msgs.clear();
                        m.hud.anns.clear();
                        if m.ended.is_none() {
                            m.ended = Some(Ended { win: how != "lose", can_watch: false, at: Instant::now() });
                        }
                        eprintln!("FL_DEBRIEF: report at {}", theme::clock(m.seconds()));
                    } else {
                        let staged = hudshots::skip(m, secs);
                        if !staged {
                            m.fast_forward(secs * faultline_core::TICKS_PER_SECOND);
                        }
                        if let Some(p) = stage.filter(|_| saves::can_save(m)) {
                            saves::keep_stage(m, &app.career, &p);
                        }
                        if staged {
                            hudshots::show(m, 0);
                        }
                    }
                    // FL_CRATE: look at the first supply crate.
                    if std::env::var("FL_CRATE").is_ok() {
                        if let Some(c) = m.game().drops.crates.first().cloned() {
                            m.cam.x = c.x as f32 / 1000.0;
                            m.cam.z = c.z as f32 / 1000.0;
                            m.cam.dist = 50.0;
                        }
                    }
                    // FL_CIV=<n>: look at the n-th civilian building.
                    if let Some(n) = std::env::var("FL_CIV").ok().and_then(|v| v.parse::<usize>().ok()) {
                        if let Some(w) = crate::assets3d::world(&m.map_id) {
                            if let Some(c) = w.civ.get(n) {
                                m.cam.x = c.x;
                                m.cam.z = c.z;
                                m.cam.dist = 45.0;
                            }
                        }
                    }
                    // FL_GARRISON: two riflemen move into the FL_CIV building, the next one is a ruin.
                    if let (Ok(_), Some(n)) = (std::env::var("FL_GARRISON"), std::env::var("FL_CIV").ok().and_then(|v| v.parse::<usize>().ok())) {
                        if let Source::Local(g) = &mut m.src {
                            let slot = g.civ.iter().position(|s| s.site as usize >= n).unwrap_or(0);
                            if let Some((id, x, z)) = g.civ.get(slot).and_then(|s| s.vacant.as_ref().map(|v| (s.id, v.x, v.z))) {
                                g.players[0].credits += 10_000;
                                let mut ids = Vec::new();
                                for k in 0..2 {
                                    if g.command(0, Command::SpawnCatalogUnit { unit_id: "c_javelin".into(), x: x + 7000, z: z + k * 2000 }).is_ok() {
                                        ids.push(*g.entities.keys().max().unwrap());
                                    }
                                }
                                g.command(0, Command::Enter { ids, target: id }).ok();
                                // The nearest other building is a ruin.
                                let near = g
                                    .civ
                                    .iter()
                                    .enumerate()
                                    .filter(|(i, s)| *i != slot && s.vacant.is_some())
                                    .min_by_key(|(_, s)| {
                                        let v = s.vacant.as_ref().unwrap();
                                        (i64::from(v.x - x)).pow(2) + (i64::from(v.z - z)).pow(2)
                                    })
                                    .map(|(i, _)| i);
                                if let Some(s) = near.and_then(|i| g.civ.get_mut(i)) {
                                    s.ruined = true;
                                    s.vacant = None;
                                }
                            }
                        }
                        m.fast_forward(150);
                        if let Source::Local(g) = &mut m.src {
                            let held: Vec<_> = g.civ.iter().filter(|s| s.vacant.is_none() && !s.ruined).map(|s| s.id).collect();
                            eprintln!("FL_GARRISON held: {held:?}");
                            for id in held {
                                if let Some(e) = g.entities.get_mut(&id) {
                                    e.hp = e.spec.hp / 2;
                                }
                            }
                        }
                    }
                    if upg.is_some() {
                        let me = m.me;
                        if let Source::Local(g) = &mut m.src {
                            let fk = g.players[me].faction.key().to_owned();
                            let hq = g.entities.values().find(|e| e.owner == me && e.catalog_id.as_deref().is_some_and(|c| c.ends_with("_hq"))).map(|e| (e.x, e.z));
                            if let Some((x, z)) = hq {
                                g.players[me].credits += 50_000;
                                let adv = if fk == "ashfall" { "market" } else { "tech" };
                                let put = |g: &mut faultline_core::Game, id: String, dx: i32, dz: i32| {
                                    g.command(me, Command::SpawnCatalogUnit { unit_id: id, x: x + dx, z: z + dz }).ok().map(|_| *g.entities.keys().max().unwrap())
                                };
                                let fac = put(g, format!("{fk}_factory"), 14000, 0);
                                put(g, format!("{fk}_{adv}"), 0, 14000);
                                if let Some(fac) = fac {
                                    let first = faultline_core::GameCatalog::embedded()
                                        .unit_upgrades(&fk)
                                        .iter()
                                        .find(|u| u["bld"] == "factory" && u["tier"] == 1)
                                        .and_then(|u| u["id"].as_str())
                                        .map(String::from);
                                    if let Some(id) = first {
                                        g.command(me, Command::Upgrade { building: fac, upgrade_id: id }).ok();
                                    }
                                    m.sel = vec![fac];
                                    if let Some((ex, ez)) = g.entities.get(&fac).map(|e| (e.x, e.z)) {
                                        m.cam.x = ex as f32 / 1000.0;
                                        m.cam.z = ez as f32 / 1000.0;
                                        m.cam.dist = 55.0;
                                    }
                                }
                            }
                        }
                    }
                    if let Source::Local(g) = &mut m.src {
                        landing::dev(g);
                    }
                    // FL_DUEL=<side 0 ids>;<side 1 ids>: drop those units near the map centre
                    // (or near FL_DUEL_AT=<x>,<z>), FL_DUEL_GAP metres either side of it.
                    let at: Vec<i32> = std::env::var("FL_DUEL_AT").ok().map(|v| v.split(',').filter_map(|s| s.trim().parse::<f32>().ok()).map(|f| (f * 1000.0) as i32).collect()).unwrap_or_default();
                    let (ox, oz) = (at.first().copied().unwrap_or(0), at.get(1).copied().unwrap_or(0));
                    // FL_DUEL_GAP=<m>: how far each side starts from the centre line (12).
                    let gap = std::env::var("FL_DUEL_GAP").ok().and_then(|v| v.parse::<f32>().ok()).map_or(12000, |m| (m * 1000.0) as i32);
                    // FL_DUEL_ROW=<n>,<m>: so many to a row, so far apart (4 at 3 m).
                    let row: Vec<i32> = std::env::var("FL_DUEL_ROW").ok().map(|v| v.split(',').filter_map(|s| s.trim().parse().ok()).collect()).unwrap_or_default();
                    let (wide, step) = (row.first().copied().unwrap_or(4).max(1), row.get(1).map_or(3000, |m| m * 1000));
                    if let Ok(list) = std::env::var("FL_DUEL") {
                        if let Source::Local(g) = &mut m.src {
                            // FL_DUEL_UPS=<side 0 upgrades>;<side 1 upgrades>: they have these from the start.
                            for (side, ids) in std::env::var("FL_DUEL_UPS").unwrap_or_default().split(';').take(2).enumerate() {
                                g.players[side].upgrades.extend(ids.split(',').filter(|s| !s.is_empty()).map(String::from));
                            }
                            for (side, ids) in list.split(';').take(2).enumerate() {
                                // FL_DUEL_CASH=1: enough money for a long list.
                                if std::env::var_os("FL_DUEL_CASH").is_some() {
                                    g.players[side].credits += 200_000;
                                }
                                for (k, id) in ids.split(',').filter(|s| !s.is_empty()).enumerate() {
                                    let x = (k as i32 % wide - wide / 2) * step;
                                    let dir = if side == 0 { -1 } else { 1 };
                                    let z = dir * (gap + (k as i32 / wide) * step);
                                    g.command(side, Command::SpawnCatalogUnit { unit_id: id.to_string(), x: x + ox, z: z + oz }).ok();
                                }
                            }
                        }
                        // FL_DUEL_RIDE=1: side 0's infantry starts aboard its first transport.
                        if std::env::var_os("FL_DUEL_RIDE").is_some() {
                            if let Source::Local(g) = &mut m.src {
                                let own: Vec<_> = g.entities.values().filter(|e| e.owner == 0 && e.kind == faultline_core::EntityKind::Unit).cloned().collect();
                                if let Some(c) = own.iter().rfind(|e| faultline_core::airborne(e) && g.seats(e) > 0) {
                                    let ids: Vec<_> = own.iter().rev().filter(|e| e.spec.class == faultline_core::UnitClass::Infantry).take(g.seats(c) as usize).map(|e| e.id).collect();
                                    for id in &ids {
                                        if let Some(e) = g.entities.get_mut(id) {
                                            (e.x, e.z) = (c.x, c.z);
                                        }
                                    }
                                    g.command(0, Command::Enter { ids, target: c.id }).ok();
                                    g.step();
                                }
                            }
                        }
                        // FL_DUEL_ATTACK=1: side 0 goes straight for side 1's first unit.
                        if std::env::var("FL_DUEL_ATTACK").is_ok() {
                            if let Source::Local(g) = &mut m.src {
                                let duel: Vec<&str> = list.split([';', ',']).collect();
                                let ids = |o: usize| g.entities.values().filter(|e| e.owner == o && e.catalog_id.as_deref().is_some_and(|c| duel.contains(&c))).map(|e| e.id).collect::<Vec<_>>();
                                let (mine, theirs) = (ids(0), ids(1));
                                if let Some(&target) = theirs.last() {
                                    g.command(0, Command::Attack { ids: mine, target }).ok();
                                }
                            }
                        }
                        m.cam.x = ox as f32 / 1000.0;
                        m.cam.z = oz as f32 / 1000.0;
                        m.cam.dist = std::env::var("FL_ZOOM").ok().and_then(|v| v.parse().ok()).unwrap_or(60.0);
                        // FL_COMBAT=1: select your duel units and turn the
                        // combat camera on (screenshots of the fight readout).
                        if std::env::var("FL_COMBAT").is_ok() {
                            let duel: Vec<&str> = list.split([';', ',']).collect();
                            let g = m.game();
                            let me = m.me;
                            let sel: Vec<_> = g.entities.values().filter(|e| e.owner == me && e.kind == faultline_core::EntityKind::Unit && e.catalog_id.as_deref().is_some_and(|c| duel.contains(&c))).map(|e| e.id).collect();
                            m.sel = sel;
                            m.world.combat = true;
                        }
                        // FL_RINGS=1: select every duel unit, both sides, so the
                        // friendly and enemy highlight rings show side by side.
                        if std::env::var("FL_RINGS").is_ok() {
                            let g = m.game();
                            let reach = (gap + 12000) as i64;
                            m.sel = g
                                .entities
                                .values()
                                .filter(|e| e.kind == faultline_core::EntityKind::Unit)
                                .filter(|e| {
                                    let (dx, dz) = ((e.x - ox) as i64, (e.z - oz) as i64);
                                    dx * dx + dz * dz < reach * reach
                                })
                                .map(|e| e.id)
                                .collect();
                        }
                    }
                    // FL_PICK=1: select only side 0's first duel unit (its HUD
                    // card, high-ground chip and range ring in screenshots).
                    if std::env::var("FL_PICK").is_ok() && std::env::var("FL_DUEL").is_ok() {
                        let g = m.game();
                        m.sel = g.entities.values().filter(|e| e.owner == 0 && e.kind == faultline_core::EntityKind::Unit && e.spec.damage > 0).map(|e| e.id).max().into_iter().collect();
                    }
                    // FL_SHOW=<ids>: a parade of those units (player 0) on open
                    // ground in front of its base, camera on them (screenshots).
                    if let Ok(list) = std::env::var("FL_SHOW") {
                        if let Source::Local(g) = &mut m.src {
                            let (sx, sz) = g.starts.first().copied().unwrap_or((0, 0));
                            let (cx, cz) = (sx - sx / 4, sz - sz / 4);
                            let mut placed = Vec::new();
                            // FL_GAP=<metres>,<a row>: how far apart they stand.
                            let gap = std::env::var("FL_GAP").unwrap_or_default();
                            let (gap, row) = gap.split_once(',').and_then(|(a, b)| Some((a.parse::<i32>().ok()? * 1000, b.parse::<i32>().ok()?.max(1)))).unwrap_or((6000, 5));
                            for (k, id) in list.split(',').filter(|s| !s.is_empty()).enumerate() {
                                let (mut x, mut z) = (cx + (k as i32 % row - row / 2) * gap, cz + (k as i32 / row) * gap * 7 / 6);
                                let naval = cat::cat().unit(id).is_some_and(|d| d["naval"].as_bool() == Some(true));
                                if let Some(t) = g.terrain.as_ref() {
                                    let (a, b) = t.world_cell(x, z);
                                    if naval {
                                        // Ships: the nearest open water, in a row along it.
                                        let (sa, sb) = t.world_cell(cx, cz);
                                        let found = (0..90).find_map(|r: i32| {
                                            (-r..=r).flat_map(|i| [(sa + i, sb - r), (sa + i, sb + r), (sa - r, sb + i), (sa + r, sb + i)])
                                                .find(|&(i, j)| t.water_body(i, j) != 0 && t.shore_distance(i, j) >= 3)
                                        });
                                        if let Some((i, j)) = found {
                                            let body = t.water_body(i, j);
                                            let (wx, wz) = t.cell_center(i, j);
                                            let (p, q) = t.world_cell(wx + (k as i32 % row - row / 2) * gap.max(9000), wz + (k as i32 / row) * gap.max(9000));
                                            if let Some((p, q)) = t.nearest_water(p, q, body, 30, 2) {
                                                (x, z) = t.cell_center(p, q);
                                            }
                                        }
                                    } else if id.ends_with("_navalyard") {
                                        // Yards: the coastal spot nearest the base.
                                        if let Some(def) = cat::cat().building(id) {
                                            let spot = (0..60).find_map(|r: i32| {
                                                (-r..=r).flat_map(|i| [(i, -r), (i, r), (-r, i), (r, i)])
                                                    .map(|(i, j)| (sx + i * 2000, sz + j * 2000))
                                                    .find(|&(px, pz)| g.can_place_building(def, px, pz))
                                            });
                                            if let Some(p) = spot {
                                                (x, z) = p;
                                            }
                                        }
                                    } else if let Some((a, b)) = t.nearest_walkable(a, b, false, 20) {
                                        (x, z) = t.cell_center(a, b);
                                    }
                                }
                                g.players[0].credits += 100_000;
                                if g.command(0, Command::SpawnCatalogUnit { unit_id: id.to_string(), x, z }).is_ok() {
                                    placed.push((x, z));
                                }
                            }
                            if !placed.is_empty() {
                                m.cam.x = placed.iter().map(|p| p.0 as f32).sum::<f32>() / placed.len() as f32 / 1000.0;
                                m.cam.z = placed.iter().map(|p| p.1 as f32).sum::<f32>() / placed.len() as f32 / 1000.0;
                                m.cam.dist = std::env::var("FL_ZOOM").ok().and_then(|v| v.parse().ok()).unwrap_or(42.0);
                            }
                        }
                        // FL_AIM=<dx>,<dz>,<fx>,<fz>: select the parade's units and show a
                        // right-drag aim preview at (camera + dx, dz) facing (fx, fz).
                        if let Ok(v) = std::env::var("FL_AIM") {
                            let f: Vec<f32> = v.split(',').filter_map(|s| s.trim().parse().ok()).collect();
                            if f.len() == 4 {
                                let g = m.game();
                                m.sel = g.entities.values().filter(|e| e.owner == 0 && e.kind == faultline_core::EntityKind::Unit && e.spec.speed_milli > 0 && cat::def_of(e).is_some_and(|d| d["role"].is_null())).map(|e| e.id).collect();
                                m.world.aim = Some(((m.cam.x + f[0], m.cam.z + f[1]), Some((f[2], f[3]))));
                            }
                        }
                    }
                    // FL_XRAY=<building>,<unit>: that building in front of the base with
                    // the unit parked all round it, close in (the x-ray silhouettes).
                    if let Ok(v) = std::env::var("FL_XRAY") {
                        let mut it = v.split(',');
                        let (b, u) = (it.next().unwrap_or("coalition_factory").to_owned(), it.next().unwrap_or("c_abrams").to_owned());
                        if let Source::Local(g) = &mut m.src {
                            let (sx, sz) = g.starts.first().copied().unwrap_or((0, 0));
                            let (cx, cz) = ((sx - sx / 3) / 2000 * 2000, (sz - sz / 3) / 2000 * 2000);
                            g.players[0].credits += 100_000;
                            g.command(0, Command::SpawnCatalogUnit { unit_id: b.clone(), x: cx, z: cz }).ok();
                            let half = cat::cat().building(&b).map_or(4.0, |d| cat::n(d, "size")) as i32 * 1000;
                            for k in 0..8 {
                                let (dx, dz) = [(0, 1), (1, 1), (1, 0), (1, -1), (0, -1), (-1, -1), (-1, 0), (-1, 1)][k];
                                let r = half + 2600;
                                g.command(0, Command::SpawnCatalogUnit { unit_id: u.clone(), x: cx + dx * r, z: cz + dz * r }).ok();
                            }
                            m.cam.x = cx as f32 / 1000.0;
                            m.cam.z = cz as f32 / 1000.0;
                            m.cam.dist = std::env::var("FL_ZOOM").ok().and_then(|v| v.parse().ok()).unwrap_or(40.0);
                        }
                    }
                    // FL_PLACE=<building>[:<rot>]: placing that building, the ghost pinned at
                    // 16, 14 off the camera centre and turned <rot> 15 degree steps.
                    if let Ok(v) = std::env::var("FL_PLACE") {
                        let mut it = v.split(':');
                        let def = it.next().unwrap_or("coalition_barracks").to_owned();
                        let rot: u8 = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                        let builders: Vec<faultline_core::EntityId> = m.game().entities.values().filter(|e| e.owner == 0 && cat::def_of(e).is_some_and(|d| d["role"] == "builder")).map(|e| e.id).collect();
                        let s = cat::cat().building(&def).map_or(2.0, |d| cat::n(d, "size")) as f32;
                        m.world.place_rot = rot;
                        m.world.place_pin = Some(world::PlacePin { at: world::snap(s, m.cam.x + 16.0, m.cam.z + 14.0), released: Some(egui::Pos2::new(f32::NAN, f32::NAN)) });
                        m.mode = Some(Mode::Place { def, builders });
                    }
                    // FL_DIG=<unit>:<count>[:<secs>]: that many infantry (player 0) packed
                    // in front of its base, left idle to dig in for <secs> (default 110).
                    if let Ok(v) = std::env::var("FL_DIG") {
                        let parts: Vec<&str> = v.split(':').collect();
                        let id = parts.first().copied().unwrap_or("m_conscript").to_owned();
                        let n: i32 = parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(10);
                        let secs: u32 = parts.get(2).and_then(|s| s.parse().ok()).unwrap_or(110);
                        if let Source::Local(g) = &mut m.src {
                            let (sx, sz) = g.starts.first().copied().unwrap_or((0, 0));
                            let (cx, cz) = (sx - sx / 4, sz - sz / 4);
                            g.players[0].credits += 100_000;
                            for k in 0..n {
                                let (x, z) = (cx + (k % 5 - 2) * 3000 + (k / 5 % 2) * 1500, cz + (k / 5) * 3200);
                                g.command(0, Command::SpawnCatalogUnit { unit_id: id.clone(), x, z }).ok();
                            }
                            eprintln!("digging in at {},{}", cx / 1000, cz / 1000);
                            m.cam.x = cx as f32 / 1000.0;
                            m.cam.z = cz as f32 / 1000.0 + 3.0;
                            m.cam.dist = std::env::var("FL_ZOOM").ok().and_then(|v| v.parse().ok()).unwrap_or(30.0);
                        }
                        m.fast_forward(secs * faultline_core::TICKS_PER_SECOND);
                    }
                    // FL_GROUND=slope,clear,bomb: a barracks on the steepest ground near
                    // seat 0's base, a dozer sent into the nearest wood, a bomb on the next
                    // one along; camera on the last (screenshots, see ground.rs).
                    if let Ok(v) = std::env::var("FL_GROUND") {
                        let me = m.me;
                        let mut at = None;
                        if let Source::Local(g) = &mut m.src {
                            at = ground::dev_hook(g, me, &v);
                        }
                        if let Some((x, z)) = at {
                            m.cam.x = x;
                            m.cam.z = z;
                            m.cam.dist = std::env::var("FL_ZOOM").ok().and_then(|v| v.parse().ok()).unwrap_or(34.0);
                        }
                        if v.contains("ghost") {
                            let def = format!("{}_barracks", m.game().players[me].faction.key());
                            let size = cat::cat().building(&def).map_or(2.0, |d| cat::n(d, "size")) as f32;
                            m.world.place_pin = Some(world::PlacePin { at: world::snap(size, m.cam.x, m.cam.z), released: Some(egui::Pos2::new(f32::NAN, f32::NAN)) });
                            let builders = m.game().entities.values().filter(|e| e.owner == me && cat::role_of(e) == "builder").map(|e| e.id).collect();
                            m.mode = Some(Mode::Place { def, builders });
                        }
                        // The dozer sent in is selected.
                        if v.contains("clear") {
                            let (cx, cz) = ((m.cam.x * 1000.0) as i64, (m.cam.z * 1000.0) as i64);
                            m.sel = m.game().entities.values().filter(|e| e.owner == me && cat::role_of(e) == "builder" && (i64::from(e.x) - cx).pow(2) + (i64::from(e.z) - cz).pow(2) < 20_000i64.pow(2)).map(|e| e.id).collect();
                        }
                        // FL_GROUND_SECS=<n>: then let the match run that long.
                        if let Some(secs) = std::env::var("FL_GROUND_SECS").ok().and_then(|v| v.parse::<u32>().ok()) {
                            m.fast_forward(secs * faultline_core::TICKS_PER_SECOND);
                        }
                    }
                    // FL_BRIDGE=<i>[,down][,rebuild] (with FL_PLAY): camera on bridge i; `down`
                    // has your tanks shell it until it falls, `rebuild` then sends a builder
                    // to put it back, FL_BRIDGE_SECS (default 8) into the work (screenshots).
                    if let Ok(v) = std::env::var("FL_BRIDGE") {
                        let me = m.me;
                        let parts: Vec<&str> = v.split(',').collect();
                        let i: usize = parts[0].parse().unwrap_or(0);
                        let mut plan = None;
                        if let Source::Local(g) = &mut m.src {
                            if let (Some(b), Some(t)) = (g.bridges.get(i).cloned(), g.terrain.clone()) {
                                let (cx, cz) = t.world_cell(b.at.0, b.at.1);
                                // Open ground off the deck, beside the bridge.
                                let bank = (1..40).flat_map(|r| (-r..=r).flat_map(move |a| [(cx + a, cz - r), (cx + a, cz + r), (cx - r, cz + a), (cx + r, cz + a)]))
                                    .find(|&(x, z)| t.walkable_cell(x, z, false) && !t.bridge_cell(x, z))
                                    .map(|(x, z)| t.cell_center(x, z));
                                g.players[me].credits += 100_000;
                                plan = bank.map(|bk| (b.at, bk));
                            }
                        }
                        if let Some((at, bank)) = plan {
                            let fk = m.game().players[me].faction.key().to_owned();
                            let cat = faultline_core::data::GameCatalog::embedded();
                            if parts.contains(&"down") {
                                let tank = cat.faction(&fk).and_then(|f| f["trains"]["factory"].as_array().and_then(|a| a.iter().filter_map(|v| v.as_str()).find(|u| cat.unit(u).is_some_and(|d| d["w"]["type"] == "cannon")))).unwrap_or("c_abrams").to_owned();
                                let mut ids = Vec::new();
                                if let Source::Local(g) = &mut m.src {
                                    for k in 0..6 {
                                        if g.command(me, Command::SpawnCatalogUnit { unit_id: tank.clone(), x: bank.0 + (k % 3 - 1) * 3500, z: bank.1 + (k / 3) * 3500 }).is_ok() {
                                            ids.push(*g.entities.keys().max().unwrap());
                                        }
                                    }
                                    g.command(me, Command::Bridge { ids, bridge: i as u32, repair: false }).ok();
                                }
                                for _ in 0..240 {
                                    if m.game().bridges[i].down {
                                        break;
                                    }
                                    m.fast_forward(faultline_core::TICKS_PER_SECOND / 2);
                                }
                            }
                            if parts.contains(&"rebuild") {
                                let bid = cat.faction(&fk).and_then(|f| f["builder"].as_str()).unwrap_or("c_dozer").to_owned();
                                if let Source::Local(g) = &mut m.src {
                                    if g.command(me, Command::SpawnCatalogUnit { unit_id: bid, x: bank.0, z: bank.1 }).is_ok() {
                                        let id = *g.entities.keys().max().unwrap();
                                        g.command(me, Command::Bridge { ids: vec![id], bridge: i as u32, repair: true }).ok();
                                    }
                                }
                                let secs = std::env::var("FL_BRIDGE_SECS").ok().and_then(|v| v.parse::<u32>().ok()).unwrap_or(8);
                                m.fast_forward(secs * faultline_core::TICKS_PER_SECOND);
                            }
                            m.cam.x = at.0 as f32 / 1000.0;
                            m.cam.z = at.1 as f32 / 1000.0;
                            m.cam.dist = std::env::var("FL_ZOOM").ok().and_then(|v| v.parse().ok()).unwrap_or(60.0);
                        }
                    }
                    // FL_SENSE=<x>,<z>[,<radar unit>] (with FL_PLAY): a patrol of yours looks out
                    // from there at an enemy column, some of it too far to see.
                    if let Ok(v) = std::env::var("FL_SENSE") {
                        let mut it = v.split(',');
                        let mut num = || it.next().and_then(|n| n.trim().parse::<f32>().ok()).unwrap_or(0.0) as i32 * 1000;
                        let (x, z) = (num(), num());
                        let radar = it.next().map(str::to_owned);
                        let me = m.me;
                        if let Source::Local(g) = &mut m.src {
                            let foe = (0..g.players.len()).find(|p| g.players[*p].team != g.players[me].team).unwrap_or(me);
                            let mut put = |g: &mut faultline_core::Game, who: usize, id: &str, dx: i32, dz: i32| {
                                g.command(who, Command::SpawnCatalogUnit { unit_id: id.into(), x: x + dx * 1000, z: z + dz * 1000 }).ok().map(|_| *g.entities.keys().max().unwrap())
                            };
                            let ids: &[&str] = match g.players[me].faction.key() {
                                "uk" => &["b_challenger", "b_ajax", "b_rifle", "b_rifle"],
                                "russia" => &["r_t90m", "r_bmp3", "r_spetsnaz", "r_spetsnaz"],
                                "meridian" => &["m_99a", "m_btr", "m_sniper", "m_sniper"],
                                _ => &["c_abrams", "c_bradley", "c_ranger", "c_ranger"],
                            };
                            let mut sel: Vec<EntityId> = ids.iter().enumerate().filter_map(|(k, id)| put(g, me, id, k as i32 * 5 - 8, k as i32 % 2 * 3)).collect();
                            sel.extend(radar.and_then(|r| put(g, me, &r, 0, 9)));
                            let theirs: &[&str] = match g.players[foe].faction.key() {
                                "ashfall" => &["a_technical", "a_t55", "a_militia", "a_militia", "a_rpg", "a_technical", "a_grad", "a_t55"],
                                _ => &["r_btr", "r_t72", "r_motor", "r_motor", "r_kornet", "r_msta", "r_t72", "r_btr"],
                            };
                            for (k, id) in theirs.iter().enumerate() {
                                let far = if k < 5 { -24 } else { -52 };
                                if let Some(e) = put(g, foe, id, k as i32 % 5 * 6 - 12, far - k as i32 % 2 * 4) {
                                    g.command(foe, Command::Move { ids: vec![e], x: x + 40_000, z: z + (far - 6) * 1000 }).ok();
                                }
                            }
                            m.sel = sel;
                            (m.cam.x, m.cam.z) = (x as f32 / 1000.0, z as f32 / 1000.0 - 18.0);
                            m.cam.dist = std::env::var("FL_ZOOM").ok().and_then(|v| v.parse().ok()).unwrap_or(75.0);
                        }
                    }
                    // FL_COVERT=1 (with FL_PLAY): your recruiter wins over the civilian
                    // nearest your base, more recruiters and disguised soldiers stand by,
                    // all selected, camera on them (screenshots).
                    if std::env::var("FL_COVERT").is_ok() {
                        let me = m.me;
                        let mut spot = None;
                        if let Source::Local(g) = &mut m.src {
                            let fk = g.players[me].faction.key().to_owned();
                            let n = faultline_core::covert::nation(&fk).cloned().unwrap_or_default();
                            let (sx, sz) = g.starts.get(me).copied().unwrap_or((0, 0));
                            let p = g.people.iter().min_by_key(|p| (i64::from(p.x - sx)).pow(2) + (i64::from(p.z - sz)).pow(2)).cloned();
                            if let Some(p) = p {
                                g.players[me].credits += 100_000;
                                let mut put = |g: &mut faultline_core::Game, id: &str, dx: i32, dz: i32| {
                                    g.command(me, Command::SpawnCatalogUnit { unit_id: id.into(), x: p.x + dx, z: p.z + dz }).ok().map(|_| *g.entities.keys().max().unwrap())
                                };
                                let rec = n["recruiters"][0].as_str().unwrap_or("").to_owned();
                                let mut sel = Vec::new();
                                if let Some(r) = put(g, &rec, 2500, 0) {
                                    g.command(me, Command::Convert { ids: vec![r], person: p.id }).ok();
                                    sel.push(r);
                                }
                                if let Some(d) = n["disguise"][0].as_str() {
                                    // On open ground: where the recruit stands, a step to each side.
                                    let ds: Vec<EntityId> = (0..3).filter_map(|k| put(g, d, -1500 - k * 1600, 1200 * (k - 1))).collect();
                                    g.command(me, Command::Disguise { ids: ds.clone(), on: true }).ok();
                                    sel.extend(ds);
                                }
                                spot = Some((p.x, p.z, sel));
                            }
                        }
                        if let Some((x, z, mut sel)) = spot {
                            m.fast_forward(8 * faultline_core::TICKS_PER_SECOND);
                            if let Source::Local(g) = &m.src {
                                sel.extend(g.entities.values().filter(|e| e.owner == me && e.tac.covert.agent.is_some()).map(|e| e.id));
                                sel.retain(|id| g.entities.contains_key(id));
                            }
                            m.sel = sel;
                            m.cam.x = x as f32 / 1000.0;
                            m.cam.z = z as f32 / 1000.0;
                            m.cam.dist = std::env::var("FL_ZOOM").ok().and_then(|v| v.parse().ok()).unwrap_or(30.0);
                        }
                    }
                    // FL_FIREAT=<secs> with FL_CIV=<n>: three tanks force-attack
                    // that empty building, selected, after <secs> seconds.
                    if let (Some(secs), Some(n)) = (
                        std::env::var("FL_FIREAT").ok().and_then(|v| v.parse::<u32>().ok()),
                        std::env::var("FL_CIV").ok().and_then(|v| v.parse::<usize>().ok()),
                    ) {
                        let me = m.me;
                        let mut sel = Vec::new();
                        if let Source::Local(g) = &mut m.src {
                            let slot = g.civ.iter().position(|s| s.site as usize >= n).unwrap_or(0);
                            if let Some((x, z)) = g.civ.get(slot).and_then(|s| s.vacant.as_ref().map(|v| (v.x, v.z))) {
                                g.players[me].credits += 100_000;
                                for k in 0..3 {
                                    if g.command(me, Command::SpawnCatalogUnit { unit_id: "c_abrams".into(), x: x + 26_000, z: z + k * 4000 - 4000 }).is_ok() {
                                        sel.push(*g.entities.keys().max().unwrap());
                                    }
                                }
                                g.command(me, Command::FireAt { ids: sel.clone(), x, z }).ok();
                                m.cam.x = (x as f32 + 13_000.0) / 1000.0;
                                m.cam.z = z as f32 / 1000.0;
                            }
                        }
                        m.fast_forward(secs * faultline_core::TICKS_PER_SECOND);
                        m.sel = sel;
                    }
                    // FL_PAUSE: start paused (with FL_SKIP, the same scene every run).
                    m.paused |= std::env::var_os("FL_PAUSE").is_some();
                    // FL_CAM=<x>,<z>[,<distance>[,<yaw>]][;...]: put the camera there; with
                    // FL_FILM, each frame saved is from the next place in the list.
                    strikes::dev::look_from(m, 0);
                }
            }
        }
        // FL_SAVE=<name>[:<secs>] saves the match just set up, then runs it on
        // for <secs>; with FL_LOAD's run it shows that a save carries on the same.
        if let (Ok(v), Some(m)) = (std::env::var("FL_SAVE"), app.m.as_mut()) {
            let (name, secs) = v.split_once(':').unwrap_or((&v, "0"));
            menu::feed_tracker(m, &mut app.career);
            if let Err(e) = saves::save(m, &app.career, saves::Kind::Named, name) {
                eprintln!("save: {e}");
            }
            if let Some((_, _, Err(e))) = saves::flush() {
                eprintln!("save: {e}");
            }
            m.fast_forward(secs.parse::<u32>().unwrap_or(0) * faultline_core::TICKS_PER_SECOND);
        }
        if let (true, Some(m)) = (std::env::var_os("FL_PRINT").is_some(), app.m.as_mut()) {
            menu::feed_tracker(m, &mut app.career);
            let st = &m.stats[m.me];
            let trk = app.career.trk.as_ref().map(|t| (t.kills, t.value, t.lost, t.moments.len(), t.units.len()));
            eprintln!(
                "tick {} print {:016x} replay {:?} stats {} {} {} {} {:?} tracker {trk:?} progress {:?}",
                m.game().tick, m.game().fingerprint(), m.rec.as_ref().map(|r| (r.start_tick(), r.ticks())),
                st.kills, st.lost, st.earned, st.spent, st.hist.last(), app.career.progress()
            );
        }
        if let Some(m) = &mut app.m {
            flyover::force(m);
        }
        app
    }

    /// Start a skirmish from the setup screen. Returns an error to show.
    pub fn launch(&mut self, setup: menu::Setup) -> Result<(), String> {
        let m = start_match(&setup, false)?;
        self.career.trk = if m.spectate { None } else { Some(career::Tracker::new(m.me)) };
        self.demo = None;
        self.m = Some(m);
        self.screen = Screen::Match;
        Ok(())
    }
    /// Watch a saved replay.
    pub fn watch_replay(&mut self, path: &std::path::Path) -> Result<(), String> {
        let m = observe::open(path)?;
        self.career.trk = None;
        self.demo = None;
        self.m = Some(m);
        self.screen = Screen::Match;
        Ok(())
    }
    pub fn quit_match(&mut self) {
        // A match left early counts as a loss, unless it was just saved.
        self.leave();
        let mut back = Screen::Menu;
        if let Some(m) = &self.m {
            if m.camp.is_some() {
                back = Screen::Campaign;
            }
        }
        self.m = None;
        self.screen = back;
    }
}

/// What the status line says while the match runs `by` percent slower.
fn slowed(by: u32) -> String {
    if by < 10 {
        return String::new();
    }
    "Running a little slower so that every computer keeps up.".into()
}

/// The numbered map start (0-based) player `i` begins at.
pub fn start_of(g: &Game, i: usize) -> Option<usize> {
    let (x, z) = *g.starts.get(i)?;
    let far = |s: &faultline_core::MapPoint| {
        let (dx, dz) = ((s.x * 1000.0) as i64 - i64::from(x), (s.z * 1000.0) as i64 - i64::from(z));
        dx * dx + dz * dz
    };
    g.map.as_ref()?.starts.iter().enumerate().min_by_key(|(_, s)| far(s)).map(|(k, _)| k)
}

/// Build a match from the setup screen: the active seats in order, random
/// factions and generals rolled, bots for computer seats.
pub fn start_match(setup: &menu::Setup, demo: bool) -> Result<Match, String> {
    let active: Vec<&menu::Slot> = setup.slots.iter().filter(|s| s.kind != menu::SlotKind::Closed).collect();
    if active.len() < 2 {
        return Err("You need at least two players on different teams.".into());
    }
    let mut seed = setup.seed;
    let mut roll = |n: usize| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        (seed >> 8) as usize % n.max(1)
    };
    let teams: Vec<u8> = active
        .iter()
        .enumerate()
        .map(|(i, s)| if s.team == 0 { 100 + i as u8 } else { s.team })
        .collect();
    let mut distinct = teams.clone();
    distinct.sort();
    distinct.dedup();
    if distinct.len() < 2 {
        return Err("You need at least two players on different teams.".into());
    }
    let factions: Vec<Faction> = active
        .iter()
        .map(|s| s.faction.unwrap_or_else(|| cat::PLAYABLE[roll(cat::PLAYABLE.len())]))
        .collect();
    let generals: Vec<String> = active
        .iter()
        .zip(&factions)
        .map(|(s, f)| {
            let gens = Game::generals_of(*f);
            s.general
                .clone()
                .filter(|g| gens.contains(g))
                // France has no generals: it never gets that far.
                .unwrap_or_else(|| if gens.is_empty() { String::new() } else { gens[roll(gens.len())].clone() })
        })
        .collect();
    let cfg = Config {
        seed: setup.seed,
        half_extent_milli: 1,
        players: factions
            .iter()
            .zip(&teams)
            .map(|(f, t)| PlayerConfig {
                faction: *f,
                team: *t,
                starting_credits: setup.credits,
            })
            .collect(),
    };
    // Row i of the setup table is start i on the map preview: closed rows
    // leave their start empty instead of shifting everyone after them.
    let spots: Vec<Option<usize>> = setup
        .slots
        .iter()
        .enumerate()
        .filter(|(_, s)| s.kind != menu::SlotKind::Closed)
        .map(|(i, _)| Some(i))
        .collect();
    let mut game = Game::new_on_map_at(cfg, &setup.map, &spots).map_err(|e| format!("This map could not be loaded ({e:?}). Try another map."))?;
    for (i, g) in generals.iter().enumerate() {
        game.set_general(i, g).ok();
    }
    game.set_fog(setup.fog && !demo);
    game.set_drops(setup.drops && !demo, setup.seed);
    game.set_strategic_points(setup.vp && !demo);
    game.set_theater(setup.sky && !demo, setup.seed);
    // FL_HOUR=<0..24> begins there, FL_SKY=sandstorm|blizzard|fog|rain[:<minutes>] brings one up at once.
    if let Some(h) = std::env::var("FL_HOUR").ok().and_then(|v| v.split(':').next().and_then(|h| h.parse::<f32>().ok())) {
        game.theater.begin_at((h * 1000.0) as u32);
    }
    if let Ok(v) = std::env::var("FL_SKY") {
        use faultline_core::theater::{Front, Sky};
        let (k, mins) = v.split_once(':').unwrap_or((&v, "60"));
        let sky = match k {
            "sandstorm" => Some(Sky::Sandstorm),
            "blizzard" => Some(Sky::Blizzard),
            "fog" => Some(Sky::Fog),
            "rain" => Some(Sky::Rain),
            _ => None,
        };
        game.theater.fronts = sky.map(|sky| Front { sky, from: 1, until: mins.parse::<u64>().unwrap_or(60) * 60 * u64::from(faultline_core::TICKS_PER_SECOND) }).into_iter().collect();
    }
    let me = active.iter().position(|s| s.kind == menu::SlotKind::You);
    let seats: Vec<Seat> = active
        .iter()
        .enumerate()
        .map(|(i, s)| Seat {
            name: match s.kind {
                menu::SlotKind::You => "You".into(),
                menu::SlotKind::Ai(l) => format!("{} AI {}", cat::difficulty_names()[l as usize].1, i + 1),
                menu::SlotKind::Guest | menu::SlotKind::Closed => String::new(),
            },
            color: s.color,
            ai: match s.kind {
                menu::SlotKind::Ai(l) => Some(l),
                // A LAN seat left over from the LAN setup plays as a bot here.
                menu::SlotKind::Guest => Some(1),
                _ => None,
            },
        })
        .collect();
    let mut m = Match::new(Source::Local(Box::new(game)), seats, me, setup.clone());
    m.quiet = demo;
    Ok(m)
}

impl Match {
    pub fn new(src: Source, seats: Vec<Seat>, me: Option<usize>, setup: menu::Setup) -> Self {
        let g = src.game();
        let spectate = me.is_none();
        let me = me.unwrap_or(0);
        let n = g.players.len();
        let (sx, sz) = g
            .entities
            .values()
            .find(|e| e.owner == me && e.kind == faultline_core::EntityKind::Building)
            .map_or((0.0, 0.0), |e| (e.x as f32 / 1000.0, e.z as f32 / 1000.0));
        let map_id = setup.map.clone();
        depot::expect(&g.players.iter().map(|p| p.faction.key()).collect::<Vec<_>>(), &map_id);
        let prev_credits = g.players.iter().map(|p| p.credits).collect();
        let mut m = Self {
            src,
            seats,
            me,
            spectate,
            map_id,
            setup,
            cam: Cam {
                x: sx,
                z: sz,
                dist: 105.0,
                yaw: 0.0,
                y: 0.0,
            },
            sel: Vec::new(),
            groups: Default::default(),
            queue_next: false,
            mode: None,
            msgs: Vec::new(),
            msg_keys: Vec::new(),
            pings: Vec::new(),
            alert_at: None,
            warned: None,
            raids: Vec::new(),
            sold: None,
            building: Vec::new(),
            quiet: false,
            paused: false,
            speed: 1.0,
            acc: 0.0,
            behind: 0.0,
            ahead: Default::default(),
            last: Instant::now(),
            stepping: false,
            overlay: Overlay::None,
            ended: None,
            stats: vec![Stats::default(); n],
            world: world::WorldCache::default(),
            hud: hud::HudState::default(),
            status: String::new(),
            chat: chat::Chat::default(),
            lobby_note: None,
            lobby_map_at: None,
            started: Instant::now(),
            perf: Perf::new(),
            prev_credits,
            kills: Vec::new(),
            captures: Vec::new(),
            promos: Vec::new(),
            crates: Vec::new(),
            feed: Vec::new(),
            brief: None,
            camp: None,
            camp_tip: None,
            camp_saved: false,
            rec: None,
            replay_file: None,
            see_all: true,
            replay: None,
            id: u64::from(menu::seed_now()) << 32 | replays::now_secs() & 0xffff_ffff,
            auto_at: 0,
            saved_at: None,
            ask: None,
            save_name: String::new(),
            save_new: false,
            leaving: None,
            intro: None,
            opening: None,
            opened: false,
            landed: None,
        };
        m.auto_at = m.game().tick;
        if !m.spectate {
            let gen = m.me_player().general.clone();
            let name = cat::general(&gen).map_or("Your general", |g| cat::s(g, "name")).to_owned();
            // The briefing card: the game's one sentence, then this nation's answer to it.
            let f = m.me_player().faction;
            if cat::answer(f).is_empty() {
                m.msg(&format!("{name} reporting. Build a base and destroy the enemy."), MsgKind::Good, None);
            } else {
                m.brief = Some((f, None));
            }
        }
        m
    }
}

/// The mission's objectives, moved beside the powers of the console where
/// they would cover them. Tooltips come after it and lie on top.
fn mission_box(ui: &mut egui::Ui, m: &Match) {
    let (ctx, layer) = (ui.ctx().clone(), ui.layer_id());
    let next = || ctx.graphics_mut(|g| g.entry(layer).next_idx().0);
    let from = next();
    campaign::panel(ui, m);
    let to = next();
    let screen = ctx.content_rect();
    let skin = m.hud.skin.as_ref().filter(|_| !m.spectate && prefs::get().console);
    let Some(rack) = skin.map(|s| s.lay(screen, m.hud.low, m.me_player().powers.len()).rack) else { return };
    ctx.graphics_mut(|g| {
        let list = g.entry(layer);
        // Everything of it in the right half; the clock stands in the middle.
        let part: Vec<(usize, egui::Rect)> = list.all_entries().enumerate().take(to).skip(from).map(|(i, c)| (i, c.shape.visual_bounding_rect())).filter(|(_, r)| r.is_positive() && r.left() > screen.center().x).collect();
        let whole = part.iter().fold(egui::Rect::NOTHING, |a, (_, r)| a.union(*r));
        // With room for a hint, so it does not jump whenever one comes or goes.
        if whole.is_positive() && whole.right() > rack.x && whole.bottom().max(whole.top() + 310.0) > rack.y {
            for (i, _) in part {
                list.mutate_shape(egui::layers::ShapeIdx(i), |c| c.shape.translate(Vec2::new(rack.x - 8.0 - whole.right(), 0.0)));
            }
        }
    });
}

/// The loading screen.
fn deploying(ui: &egui::Ui, screen: egui::Rect) {
    let p = ui.painter();
    p.rect_filled(screen, 0.0, theme::hex(0x06090d));
    theme::txt("Deploying…", theme::font(theme::W::Regular, 16.0), theme::DIM)
        .spaced(0.3)
        .upper()
        .paint(p, screen.center(), egui::Align2::CENTER_CENTER);
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        hudshots::mouse(raw);
    }
    /// On macOS a quit from the Dock ends the program right after this.
    fn on_exit(&mut self) {
        let _ = saves::flush();
        prefs::clean_exit();
    }
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        if let Some(rs) = frame.wgpu_render_state() {
            if self.m.is_none() {
                gauge::relent();
            }
            gauge::settle(rs);
            view3d::refit(rs);
        }
        // A match without a picture is no use to anybody either.
        let blank = view3d::BLANK.load(std::sync::atomic::Ordering::Relaxed) > 30;
        if blank {
            view3d::BLANK.store(0, std::sync::atomic::Ordering::Relaxed);
            self.falls = 4;
            self.stumble();
        }
        if prefs::guarded(|| self.frame(ui)).is_some() {
            self.falls = 0;
        } else {
            self.stumble();
            ui.ctx().request_repaint();
        }
    }
}

impl App {
    /// A frame ended in an error. One is let pass, unless it hit the match in
    /// the middle of a step; a match that keeps failing is saved and closed.
    fn stumble(&mut self) {
        self.falls += 1;
        let torn = self.m.as_ref().is_some_and(|m| m.stepping);
        if !torn && self.falls < 4 {
            return;
        }
        self.falls = 0;
        self.demo = None;
        self.loading = None;
        self.screen = Screen::Menu;
        let Some(mut m) = self.m.take() else { return };
        let kept = !torn && m.ended.is_none() && prefs::guarded(|| saves::save(&mut m, &self.career, saves::Kind::Auto, "Autosave").is_ok()).unwrap_or(false);
        let _ = prefs::guarded(move || drop(m));
        let go_on = if kept { "It was saved" } else { "It is saved every three minutes" };
        self.note = Some(("The match was closed by an error", format!("{go_on}: open Load game to go on. The details are in crash.txt, beside your saved games.")));
    }

    /// Cmd+Q or the close button in the middle of a match asks first.
    fn ask_to_close(&mut self, ctx: &egui::Context) {
        let key = cfg!(target_os = "macos") && ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Q));
        let close = ctx.input(|i| i.viewport().close_requested());
        if !key && !close {
            return;
        }
        let live = self.screen == Screen::Match && !tour::on() && !update::closing();
        match self.m.as_mut().filter(|m| live && m.ended.is_none() && m.replay.is_none()) {
            Some(m) => {
                if close {
                    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                }
                if m.overlay != Overlay::Leave {
                    m.hud.closing = m.overlay == Overlay::None;
                    m.leaving = Some(true);
                    m.overlay = Overlay::Leave;
                }
            }
            None if key => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            None => {}
        }
    }

    fn frame(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        prefs::apply(&ctx);
        audio::set_focused(ctx.input(|i| i.viewport().focused.unwrap_or(true)));
        soundtrack::tend(self.m.as_ref().filter(|_| self.screen == Screen::Match));
        voice::tend(self.m.as_ref().filter(|_| self.screen == Screen::Match));
        let screen = ctx.content_rect();
        self.ask_to_close(&ctx);
        update::overlay(&ctx, self.screen == Screen::Match && self.m.as_ref().is_some_and(|m| m.ended.is_none()));
        // Loading screen for one frame, like `#load`.
        if let Some((setup, frames)) = self.loading.take() {
            deploying(ui, screen);
            if frames < 2 {
                self.loading = Some((setup, frames + 1));
            } else if let Err(e) = self.launch(setup) {
                self.setup.error = Some(e);
                self.screen = Screen::Setup;
            } else if let Some(m) = &mut self.m {
                flyover::begin(m);
            }
            ctx.request_repaint();
            return;
        }
        flyover::shots(&ctx, self);
        if self.screen == Screen::Match {
            if let Some(m) = &mut self.m {
                flyover::input(&ctx, m);
                strikes::dev::frame(&ctx, m);
                tour::frame(&ctx, m);
                // A game of my own waits until there is something to see.
                let waiting = view3d::waiting();
                let loading = waiting || view3d::LOADING.load(std::sync::atomic::Ordering::Relaxed);
                if !loading || !matches!(m.src, Source::Local(_) | Source::Replay(_)) {
                    m.step();
                }
                flyover::heed(m);
                saves::tend(m, &self.career);
                let t = Instant::now();
                // The lobby covers the scene, which loads behind it.
                let lobby = m.in_lobby();
                if waiting || lobby && !m.lobby_settled() {
                    ui.painter().rect_filled(screen, 0.0, theme::BG);
                } else {
                    world::draw(ui, m, self.gpu_3d, &mut self.art, false);
                }
                meter::since(meter::Stage::Scene, t);
                if loading && !lobby {
                    deploying(ui, screen);
                    ctx.request_repaint();
                    return;
                }
                let t = Instant::now();
                let flying = m.intro.is_some() || m.waiting();
                if m.intro.is_some() {
                    flyover::draw(ui, m, &mut self.art, ctx.input(|i| i.stable_dt).min(0.05));
                } else if flying {
                    flyover::wait(ui, m, &mut self.art);
                } else {
                    let from = ctx.graphics_mut(|g| g.entry(ui.layer_id()).next_idx());
                    mission_box(ui, m);
                    if !tour::on() && !lobby {
                        hud::draw(ui, m, &mut self.art);
                    }
                    flyover::rise(ui, m, &mut self.art, from);
                }
                meter::since(meter::Stage::Hud, t);
                // A mission won is saved at once.
                if let Some(run) = &m.camp {
                    if !m.camp_saved && run.outcome.as_ref().is_some_and(|o| o.win) {
                        m.camp_saved = true;
                        self.camp_save.mark(run.info().id);
                    }
                }
                if self.career.trk.as_ref().is_some_and(|t| lobby && t.me != m.me) {
                    self.career.trk = Some(career::Tracker::new(m.me));
                }
                if !flying && menu::lobby(ui, m, &mut self.lan, &mut self.art) {
                    self.quit_match();
                    ctx.request_repaint();
                    return;
                }
                if keys::hit(&ctx, keys::Action::Perf) && !keys::capturing(&ctx) {
                    m.perf.show = !m.perf.show;
                }
                if m.perf.show {
                    let at = screen.left_bottom() + egui::vec2(12.0, -10.0);
                    let font = egui::FontId::monospace(12.0);
                    ui.painter().text(at + egui::vec2(1.0, 1.0), egui::Align2::LEFT_BOTTOM, &m.perf.line, font.clone(), egui::Color32::BLACK);
                    ui.painter().text(at, egui::Align2::LEFT_BOTTOM, &m.perf.line, font, egui::Color32::from_rgb(230, 230, 200));
                }
                if !lobby && !flying {
                    observe::draw(ui, m);
                }
                if m.ended.is_some() && m.replay_file.is_none() {
                    m.save_replay();
                }
                let act = menu::match_overlays(ui, m, &mut self.art, &mut self.career, &mut self.save_list, &mut self.save_note);
                match m.ask.take() {
                    Some(keys::Action::QuickSave) => {
                        self.quick_save();
                        ctx.request_repaint();
                        return;
                    }
                    Some(_) => {
                        self.quick_load();
                        ctx.request_repaint();
                        return;
                    }
                    None => {}
                }
                match act {
                    menu::MatchAct::None => {}
                    menu::MatchAct::Quit => self.quit_match(),
                    menu::MatchAct::Exit => {
                        self.quit_match();
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    menu::MatchAct::Save => {
                        let name = m.save_name.clone();
                        let leaving = m.leaving.take();
                        m.overlay = if leaving.is_some() { Overlay::Pause } else { Overlay::None };
                        let r = saves::save(m, &self.career, saves::Kind::Named, &name);
                        // On the way out, wait to see that it is safely written.
                        let r = r.and_then(|_| if leaving.is_some() { saves::flush().map_or(Ok(()), |d| d.2) } else { Ok(()) });
                        match (r, leaving) {
                            (Err(e), _) => {
                                m.saved_at = None;
                                m.overlay = Overlay::None;
                                m.msg(&format!("The game could not be saved: {e}"), MsgKind::Warn, None);
                            }
                            (Ok(()), Some(exit)) => {
                                self.quit_match();
                                if exit {
                                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                                }
                            }
                            _ => {}
                        }
                    }
                    menu::MatchAct::Load(path) => {
                        if let Err(e) = self.load_save(&path) {
                            self.save_note = Some(e);
                        }
                    }
                    menu::MatchAct::Mission(i) => {
                        self.m = None;
                        campaign::launch(self, i);
                    }
                    menu::MatchAct::Restart if m.camp.is_some() => {
                        let i = m.camp.as_ref().map_or(0, |c| c.mission);
                        self.m = None;
                        campaign::launch(self, i);
                    }
                    menu::MatchAct::Restart => {
                        let mut s = m.setup.clone();
                        self.leave();
                        s.seed = s.seed.wrapping_add(7919);
                        self.m = None;
                        self.loading = Some((s, 0));
                    }
                }
            } else {
                self.screen = Screen::Menu;
            }
            ctx.request_repaint();
            return;
        }
        // Menu screens over a bot battle.
        if self.demo.as_ref().is_none_or(|d| d.game().over || d.seconds() > 900.0) && self.gpu_3d {
            // Played ahead off to the side, so the menu is up at once.
            let job = self.demo_job.get_or_insert_with(|| std::thread::spawn(menu::demo_match));
            if job.is_finished() {
                self.demo = self.demo_job.take().and_then(|j| j.join().ok().flatten());
            }
        }
        if let Some(d) = self.demo.as_mut().filter(|_| !view3d::waiting()) {
            d.step();
            world::draw(ui, d, self.gpu_3d, &mut self.art, true);
            if view3d::LOADING.load(std::sync::atomic::Ordering::Relaxed) {
                ui.painter().rect_filled(screen, 0.0, theme::BG);
            }
        } else {
            ui.painter().rect_filled(screen, 0.0, theme::BG);
        }
        menu::screens(ui, self);
        if let Some((title, note)) = self.note.clone() {
            egui::Window::new(title)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 16.0))
                .show(&ctx, |ui| {
                    ui.label(note);
                    if ui.button("OK").clicked() {
                        self.note = None;
                    }
                });
        }
        ctx.request_repaint_after(Duration::from_millis(16));
    }
}

/// Window position of a world point used by several modules.
pub fn screen_pos(p: Option<Pos2>) -> Pos2 {
    p.unwrap_or(Pos2::new(-1000.0, -1000.0))
}
