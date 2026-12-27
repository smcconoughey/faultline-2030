//! The flight over the map before the first tick, ten seconds long: its name and
//! the hour, two places that decide the map (`intros.rs`, `facts.rs`), the line
//! that parts the land, then down to the player's own base and a word about his
//! own match. Nothing in it knows of any enemy. A match on this machine waits for
//! it, a hosted one waits the same time for everybody. Any key or click ends it:
//! the host's for everybody, a guest's only for himself.
//! FL_INTRO=1 shows it whatever else is set up, FL_INTRO=0 never, FL_INTRO=<seconds>
//! (with a point: 7.5) stops it at that moment.
//! FL_INTRO_SHOTS=<dir>[,<frames>];<map>[:<seats>]@<moment>;... saves pictures and
//! quits. A moment is a time in seconds, title, stop1, stop2, half, fault, base,
//! land (just after it), land+<seconds>, or a strip <from>..<to>/<step>. Seats are
//! generals by start, "*" before the player's, "-" for a random one, "/<team>"
//! behind: frostline:c_armor,*m_tank.
use crate::art::Art;
use crate::assets3d::World;
use crate::facts::{self, Badge, Note, Stop};
use crate::front::{sstep, Front, Land, Side, P2};
use crate::intros::Text;
use crate::theme::{self, font, hex, hexa, txt, W};
use crate::{audio, cat, sites, world, App, Cam, Match, MsgKind, Overlay, Source};
use eframe::egui::{self, emath::TSTransform, pos2, Align2, Color32, Pos2, Rect, Shape, Stroke, Vec2};
use faultline_core::terrain::Foot;
use faultline_core::Game;
use glam::Vec3;
use std::f32::consts::{PI, TAU};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const LENS: f32 = 34.0;
/// The match camera's tilt, where the flight ends.
const TILT: f32 = 0.98;
/// The camera goes no farther off, or the ground leaves its range; to see more
/// than that it takes a wider lens instead.
const FARTHEST: f32 = 1000.0;
const WIDEST: f32 = 1650.0;
/// The flight's parts in seconds: the title, each stop, the line, the way down.
const TITLE: f32 = 2.15;
const STOP: f32 = 2.3;
const LINE: f32 = 2.35;
const DOWN: f32 = 1.35;
const LONG: f32 = TITLE + 2.0 * STOP + LINE + DOWN;
/// What a hosted match waits for it.
pub const WAIT: Duration = Duration::from_millis((LONG * 1000.0) as u64 + 100);
/// The click on Start, or the end of what was being typed, is no wish to skip.
const DEAF: Duration = Duration::from_millis(600);
/// How long the HUD takes to slide in, and the sign over the base stays.
const RISE: f32 = 0.6;
const SIGN: f32 = 3.0;
const INK: Color32 = hex(0x15202c);
const PAPER: Color32 = hex(0xfdfbf4);

#[derive(Clone, Copy)]
struct Pose {
    at: Vec3,
    dist: f32,
    yaw: f32,
    pitch: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum What {
    Title,
    Stop(usize),
    Fault,
    Home,
}

/// One place the camera flies to, arrives at `on` and drifts at until the next.
struct Leg {
    what: What,
    off: f32,
    on: f32,
    pose: Pose,
    spin: f32,
    push: f32,
}

struct Plan {
    legs: Vec<Leg>,
    cards: Vec<Stop>,
    note: Option<Note>,
    /// Under the name.
    line: String,
    front: Option<Front>,
    /// Name and a word about it.
    fault: (String, String),
    /// When it starts to tear, and how long that takes.
    tear: (f32, f32),
    end: f32,
}

/// Muted colours for the parts of the land that are nobody's yet, as far as the
/// player knows.
const EARTH: [Color32; 6] = [hex(0xd8b06a), hex(0x8ea9bb), hex(0xa3b67e), hex(0xc99a7c), hex(0xb4a3bd), hex(0xc4bfae)];

pub struct Intro {
    t: f32,
    born: Instant,
    /// When everybody's flight is over, in a hosted match.
    until: Option<Instant>,
    /// Ours is the key that ends it for all.
    host: bool,
    /// Looked at from the lobby.
    lobby: bool,
    /// Frames drawn: the first ones after a load are slow.
    seen: u32,
    hold: Option<f32>,
    /// Seconds since it was cut short.
    cut: Option<f32>,
    name: String,
    /// The land as the map divides it, whoever plays.
    lands: Vec<Side>,
    /// The player's start and the map's others.
    me: Option<P2>,
    rest: Vec<P2>,
    /// You and your allies.
    tags: Vec<(String, Color32, Vec3)>,
    text: Option<&'static Text>,
    home: Cam,
    at_home: bool,
    plan: Option<Plan>,
    /// Cards and such heard so far.
    heard: usize,
    /// What the eye is raised by to clear the hills.
    lift: f32,
    pub pitch: f32,
    pub lens: f32,
}

/// The flight is over: the HUD comes in, and a sign stands over the base.
pub struct Landed {
    at: Instant,
    /// When the HUD began to come in: with the first tick.
    hud: Option<Instant>,
    base: Option<Vec3>,
    note: Option<Note>,
    dark: f32,
}

/* ---------- when it is shown ---------- */

fn asked() -> Option<String> {
    std::env::var("FL_INTRO").ok()
}

pub fn on() -> bool {
    asked().map_or(crate::prefs::get().intros != 2, |v| v != "0")
}

/// A match began from the menu.
pub fn begin(m: &mut Match) {
    if asked().is_some() {
        return force(m);
    }
    if on() && !m.src.online() && m.camp.is_none() && m.replay.is_none() && !crate::tour::on() {
        m.intro = Intro::new(m);
    }
}

/// FL_INTRO forces it on a match set up by another developer variable.
pub fn force(m: &mut Match) {
    let Some(v) = asked().filter(|v| v != "0") else { return };
    if m.src.online() {
        return;
    }
    m.intro = Intro::new(m);
    if let Some(i) = &mut m.intro {
        i.hold = v.parse().ok().filter(|_| v.contains('.'));
    }
}

/// From the pause menu or the lobby.
pub fn again(m: &mut Match) {
    m.intro = Intro::new(m);
    let lobby = m.in_lobby();
    if let Some(i) = &mut m.intro {
        i.at_home = false;
        i.lobby = lobby;
    }
}

/// The host gave the order to start: everybody flies until the same moment.
fn together(m: &mut Match, until: Instant) {
    m.intro = if on() { Intro::new(m) } else { None };
    match &mut m.intro {
        Some(i) => (i.until, i.host) = (Some(until), matches!(m.src, Source::Host(_))),
        None => m.landed = Some(Landed::new(m, None, false)),
    }
}

impl Intro {
    fn new(m: &Match) -> Option<Self> {
        let g = m.game();
        let map = g.map.as_ref()?;
        let info = cat::map(&m.map_id)?;
        // Every start of the map, taken or not: the flight must not tell.
        let made = info["teams"].as_array();
        let mut lands: Vec<(u64, Side)> = Vec::new();
        for (k, s) in map.starts.iter().enumerate() {
            let team = made.and_then(|a| a.get(k)?.as_u64()).unwrap_or(100 + k as u64);
            let at = (s.x as f32, s.z as f32);
            match lands.iter_mut().find(|l| l.0 == team) {
                Some(l) => l.1.starts.push(at),
                None => lands.push((team, Side { starts: vec![at], col: EARTH[lands.len() % EARTH.len()] })),
            }
        }
        let mut lands: Vec<Side> = lands.into_iter().map(|l| l.1).collect();
        let mut tags = Vec::new();
        let mut me = None;
        let friends = |i: usize| !m.spectate && g.players.get(i).is_some_and(|p| p.team == m.team());
        for i in (0..g.players.len()).filter(|i| friends(*i)) {
            let Some(&(x, z)) = g.starts.get(i) else { continue };
            let at = (x as f32 / 1000.0, z as f32 / 1000.0);
            let mine = i == m.me;
            let col = world::player_color(m, i);
            let p = &g.players[i];
            let name = || m.seats.get(i).filter(|s| s.ai.is_none() && !s.name.is_empty()).map(|s| s.name.clone()).or_else(|| cat::general(&p.general).map(|d| facts::plain(cat::s(d, "name")).to_owned())).unwrap_or_else(|| "Your ally".to_owned());
            tags.push((if mine { "You".to_owned() } else { name() }, col, Vec3::new(at.0, 0.0, at.1)));
            if mine {
                me = Some(at);
            }
            if let Some(l) = lands.iter_mut().find(|l| l.starts.iter().any(|s| crate::front::gap(*s, at) < 30.0)).filter(|l| mine || EARTH.contains(&l.col)) {
                l.col = col;
            }
        }
        let rest = map.starts.iter().map(|s| (s.x as f32, s.z as f32)).filter(|s| me.is_none_or(|m| crate::front::gap(m, *s) > 30.0)).collect();
        Some(Self {
            t: 0.0,
            born: Instant::now(),
            until: None,
            host: false,
            lobby: false,
            seen: 0,
            hold: None,
            cut: None,
            name: cat::s(info, "name").to_owned(),
            lands,
            me,
            rest,
            tags,
            text: crate::intros::of(&m.map_id),
            home: m.cam,
            at_home: !m.spectate,
            plan: None,
            heard: 0,
            lift: 0.0,
            pitch: TILT,
            lens: LENS,
        })
    }

    /// Where the way down is, 0 before it to 1 at the end.
    fn down(&self) -> f32 {
        let Some(l) = self.plan.as_ref().and_then(|p| p.legs.last()) else { return 0.0 };
        ((self.t - l.off) / (l.on - l.off)).clamp(0.0, 1.0)
    }
    /// How far the fog of war is lifted from the ground, 0 to 1.
    pub fn clear(&self) -> f32 {
        1.0 - sstep(0.35, 1.0, self.down())
    }
    /// The hour it shows. At night it flies in the last of the evening, before
    /// sunrise in the first light, and only comes down in the real dark.
    pub fn hour(&self, h: f32) -> f32 {
        let k = sstep(0.1, 0.95, self.down());
        if (4.2..5.75).contains(&h) {
            return 5.75 + (h - 5.75) * k;
        }
        if (5.75..18.4).contains(&h) {
            return h;
        }
        let real = if h < 12.0 { h + 24.0 } else { h };
        let shown = (18.3 + self.t * 0.03).min(real);
        (shown + (real - shown) * k).rem_euclid(24.0)
    }

    /// Everything about it that needs the match: once, on its first frame.
    pub fn plan(&mut self, m: &Match, rect: Rect) {
        if self.plan.is_none() {
            let now = Instant::now();
            self.plan = Some(self.lay(m, m.world.map3d.as_ref().map(|w| &*w.1), rect));
            if std::env::var_os("FL_PERF").is_some() {
                eprintln!("intro laid out in {:.0?}", now.elapsed());
            }
        }
    }
}

/* ---------- where it flies ---------- */

impl Pose {
    fn lens(&self) -> f32 {
        ((LENS / 2.0).to_radians().tan() * (self.dist / FARTHEST).max(1.0)).atan().to_degrees() * 2.0
    }
    fn camera(&self, rect: Rect) -> crate::view3d::Camera {
        crate::view3d::Camera::orbit(rect, self.at, self.dist.min(FARTHEST), self.yaw, self.pitch, self.lens())
    }
    fn mix(a: &Self, b: &Self, k: f32) -> Self {
        let l = |a: f32, b: f32| a + (b - a) * k;
        let turn = (b.yaw - a.yaw + PI).rem_euclid(TAU) - PI;
        Self { at: a.at.lerp(b.at, k), dist: l(a.dist.ln(), b.dist.ln()).exp(), yaw: a.yaw + turn * k, pitch: l(a.pitch, b.pitch) }
    }
}

/// From high up: as close as shows all of `pts` inside `room`.
fn over(g: &Game, pts: &[Vec3], yaw: f32, pitch: f32, rect: Rect, room: Rect, most: f32) -> Pose {
    let mid = pts.iter().sum::<Vec3>() / pts.len().max(1) as f32;
    let mut pose = Pose { at: Vec3::new(mid.x, world::ground(g, mid.x, mid.z), mid.z), dist: 120.0, yaw, pitch };
    while pose.dist < most {
        for _ in 0..5 {
            let c = pose.camera(rect);
            let all = pts.iter().filter_map(|p| c.project(*p)).fold(Rect::NOTHING, |r, p| r.union(Rect::from_min_max(p, p)));
            let off = all.center() - room.center();
            if room.expand(1.0).contains_rect(all) {
                return pose;
            }
            let metre = 0.6115 * pose.dist / rect.height();
            let (x, z) = (off.x * metre, off.y * metre / pitch.sin());
            pose.at += Vec3::new(yaw.cos() * x + yaw.sin() * z, 0.0, -yaw.sin() * x + yaw.cos() * z);
        }
        pose.dist *= 1.05;
    }
    pose.dist = most;
    pose
}

/// Whether nothing stands between the camera and any of the places.
fn open(g: &Game, w: Option<&World>, pose: &Pose, rect: Rect, at: &[Vec3]) -> f32 {
    let models = crate::assets3d::models();
    let eye = pose.camera(rect).eye();
    let mut worst = f32::MAX;
    for p in at {
        let p = *p + Vec3::Y * 4.0;
        for k in 1..=24 {
            let q = p.lerp(eye, k as f32 / 24.0);
            worst = worst.min(q.y - world::ground(g, q.x, q.z) - 2.0);
        }
        for c in w.iter().flat_map(|w| &w.civ).filter(|c| (c.x - p.x).hypot(c.z - p.z) < 60.0) {
            let top = models.get(&c.model).map_or(6.0, |i| models.list[i].top) + c.y;
            let r = c.w.max(c.d) * 0.55;
            for k in 1..=24 {
                let q = p.lerp(eye, k as f32 / 48.0);
                if (q.x - c.x).hypot(q.z - c.z) < r && q.y < top {
                    worst = worst.min(q.y - top);
                }
            }
        }
    }
    worst.min(0.5)
}

/// How high the match camera's target stands at a place (`world::draw`).
fn rest(g: &Game, x: f32, z: f32, dist: f32, yaw: f32) -> f32 {
    world::level(g, x, z, dist, yaw, TILT)
}

impl Intro {
    fn lay(&self, m: &Match, w: Option<&World>, rect: Rect) -> Plan {
        let g = m.game();
        let half = g.half_extent_milli as f32 / 1000.0;
        let yaw = self.text.map_or(0.0, |t| t.yaw);
        let land = Land::new(g, Foot::Boots);
        let sides = self.lands.iter().map(|l| Side { starts: l.starts.clone(), col: l.col }).collect();
        let front = land.as_ref().and_then(|l| Front::new(g, l, sides, yaw));
        let told = land.as_ref().map(|l| facts::of(m, l, front.as_ref(), self.text, self.me, &self.rest)).unwrap_or_default();
        let cards = told.stops;
        let u = rect.height() / 900.0;
        // As long with fewer stops: a hosted match counts on it.
        let spare = STOP * 2usize.saturating_sub(cards.len()) as f32;
        let mut legs: Vec<Leg> = Vec::new();

        let k = half * 0.62;
        let all: Vec<Vec3> = [(-k, -k), (k, -k), (k, k), (-k, k)].map(|(x, z)| Vec3::new(x, 0.0, z)).to_vec();
        let pose = over(g, &all, yaw - 0.2, 0.92, rect, rect.expand2(Vec2::new(0.0, 60.0 * u)), FARTHEST);
        legs.push(Leg { what: What::Title, off: 0.0, on: 0.0, pose, spin: 0.05, push: -0.035 });
        let mut t = TITLE + spare * 0.4;
        for (i, c) in cards.iter().enumerate() {
            let at = c.at;
            let dist = c.dist;
            // Left of the middle: the card stands on the right.
            let look = |yaw: f32| {
                let side = dist * 0.15;
                let (x, z) = (at.x + yaw.cos() * side, at.z - yaw.sin() * side);
                Pose { at: Vec3::new(x, world::level(g, at.x, at.z, dist, yaw, 0.84), z), dist, yaw, pitch: 0.84 }
            };
            let first = c.yaw.unwrap_or(yaw * 0.5 + if i % 2 == 0 { 0.3 } else { -0.3 });
            let ground: Vec<Vec3> = c.way.iter().step_by(3).map(|p| Vec3::new(p.0, world::ground(g, p.0, p.1), p.1)).chain([at]).collect();
            let turns: &[f32] = if c.yaw.is_some() { &[0.0, -0.25, 0.25, -0.5, 0.5, -0.8, 0.8] } else { &[0.0, -0.4, 0.4, -0.8, 0.8, 1.3, -1.3, 1.9, -1.9, 2.6, -2.6] };
            let pose = turns
                .iter()
                .map(|a| look(first + a))
                .enumerate()
                .max_by(|a, b| (open(g, w, &a.1, rect, &ground) - a.0 as f32 * 0.02).total_cmp(&(open(g, w, &b.1, rect, &ground) - b.0 as f32 * 0.02)))
                .map_or(look(first), |p| p.1);
            legs.push(Leg { what: What::Stop(i), off: t, on: t + 1.05, pose, spin: if i % 2 == 0 { -0.05 } else { 0.05 }, push: -0.03 });
            t += STOP;
        }

        // The line, and everybody's place beside it.
        let starts = self.lands.iter().flat_map(|l| &l.starts).map(|s| Vec3::new(s.0, 0.0, s.1));
        let near = |p: &Vec3| p.x.hypot(p.z) < half * 0.8;
        let pts: Vec<Vec3> = front.iter().flat_map(|f| f.points()).filter(near).chain(starts).collect();
        let room = Rect::from_min_max(rect.min + Vec2::new(80.0, 60.0) * u, rect.max - Vec2::new(80.0, 110.0) * u);
        let high = over(g, &pts, yaw - 0.03, 1.12, rect, room, WIDEST);
        legs.push(Leg { what: What::Fault, off: t, on: t + 1.0, pose: high, spin: 0.02, push: -0.012 });
        let tear = (t + 0.42, 1.05);
        t += LINE + spare * 0.6;
        let h = self.home;
        legs.push(Leg { what: What::Home, off: t, on: t + DOWN, pose: Pose { at: Vec3::new(h.x, rest(g, h.x, h.z, h.dist, h.yaw), h.z), dist: h.dist, yaw: h.yaw, pitch: TILT }, spin: 0.0, push: 0.0 });
        let name = self.text.map_or("The divide", |t| t.fault.0);
        Plan { legs, cards, note: told.note, line: told.hour, front, fault: (name.to_owned(), told.fault), tear, end: t + DOWN }
    }

    /// The flight's next step: the camera for this frame.
    pub fn fly(&mut self, g: &Game, cam: &mut Cam, rect: Rect, dt: f32, still: bool) {
        self.seen += 1;
        let Some(plan) = &self.plan else { return };
        if let Some(until) = self.until {
            // By the clock on the wall, a late start and all.
            let left = until.saturating_duration_since(Instant::now()).as_secs_f32();
            self.t = if left > 0.0 { (plan.end - left).max(self.t) } else { self.t + dt };
        } else if self.seen > 4 && !still {
            self.t += dt.min(0.05);
        }
        if let Some(h) = self.hold {
            self.t = h;
        }
        let t = self.t.min(plan.end);
        let i = plan.legs.iter().rposition(|l| t >= l.off).unwrap_or(0);
        let l = &plan.legs[i];
        // Every stop drifts on while the camera is still coming or already going,
        // so nothing starts or ends with a jerk.
        let drift = |l: &Leg| Pose { yaw: l.pose.yaw + l.spin * (t - l.on), dist: l.pose.dist * (1.0 + l.push * (t - l.on)), ..l.pose };
        let mut pose = drift(l);
        if t < l.on && i > 0 {
            let from = drift(&plan.legs[i - 1]);
            let k = (t - l.off) / (l.on - l.off);
            let e = sstep(0.0, 1.0, k.powf(0.8));
            let way = from.at.distance(pose.at);
            let up = (PI * k.powf(0.85)).sin().powi(2);
            let mid = (from.dist * pose.dist).sqrt();
            let rise = (way / mid * 0.45).clamp(0.0, 1.8) * if l.what == What::Home { 0.0 } else { 1.0 };
            let deep = pose.pitch.max(from.pitch);
            pose = Pose::mix(&from, &pose, e);
            pose.dist = (pose.dist * (1.0 + rise * up)).min(WIDEST);
            pose.pitch += ((deep + 0.1).min(1.15) - pose.pitch).max(0.0) * up * (rise / 0.6).min(1.0);
        }
        // Over the hills on the way.
        let eye = pose.camera(rect).eye();
        let need = (0..=6)
            .map(|k| {
                let q = eye.lerp(pose.at, k as f32 / 12.0);
                world::ground(g, q.x, q.z) + 9.0 - 6.0 * k as f32 / 6.0 - q.y
            })
            .fold(0.0, f32::max);
        self.lift = if self.hold.is_some() || self.seen < 5 { need } else { self.lift + (need - self.lift) * (1.0 - (-dt * 6.0).exp()) };
        if l.what == What::Home {
            self.lift *= 1.0 - sstep(0.6, 1.0, (t - l.off) / (l.on - l.off));
        }
        *cam = Cam { x: pose.at.x, z: pose.at.z, dist: pose.dist.min(FARTHEST), yaw: pose.yaw, y: pose.at.y + self.lift };
        self.pitch = pose.pitch;
        self.lens = pose.lens();
    }

    fn over(&self) -> bool {
        self.hold.is_none() && self.plan.as_ref().is_some_and(|p| self.t >= p.end)
    }
    /// A moment by its name, for pictures.
    fn moment(&self, name: &str) -> Option<f32> {
        let p = self.plan.as_ref()?;
        let leg = |w: What| p.legs.iter().find(|l| l.what == w).map(|l| l.on);
        match name {
            "title" => Some(1.7),
            "half" => Some(p.tear.0 + p.tear.1 * 0.3),
            "fault" => Some(p.legs.last()?.off - 0.05),
            "base" => Some(p.end - 0.02),
            _ => match name.strip_prefix("stop").and_then(|n| n.parse::<usize>().ok()) {
                Some(n) => leg(What::Stop(n - 1)).map(|t| t + 0.8),
                None => name.parse().ok(),
            },
        }
    }
}

/* ---------- keys, and the way back into the match ---------- */

/// Right after the news of the frame: the host's order to start, or its end.
pub fn heed(m: &mut Match) {
    let begun = m.src.game().tick > 0;
    match m.opening.filter(|_| !begun) {
        Some(at) if !m.opened => {
            m.opened = true;
            together(m, at);
        }
        // Called off: somebody left at the last moment.
        None if m.opened && !begun => {
            m.opened = false;
            m.intro = None;
            m.landed = None;
        }
        _ => {}
    }
}

/// Before anything else in the frame: a key or a click cuts it short, and does
/// nothing else.
pub fn input(ctx: &egui::Context, m: &mut Match) {
    let begun = m.src.game().tick > 0;
    let waiting = m.waiting();
    let Some(i) = &mut m.intro else {
        if waiting {
            // Looking round is all there is to do, and for the host to start.
            let looks = |k: egui::Key| matches!(k, egui::Key::ArrowLeft | egui::Key::ArrowRight | egui::Key::ArrowUp | egui::Key::ArrowDown);
            let mut go = false;
            ctx.input_mut(|s| {
                s.events.retain(|e| match e {
                    egui::Event::Key { key, pressed, modifiers, .. } => {
                        go |= *pressed && !looks(*key) && !modifiers.command && !modifiers.mac_cmd && !modifiers.alt;
                        looks(*key)
                    }
                    egui::Event::PointerButton { pressed, .. } => {
                        go |= *pressed;
                        !pressed
                    }
                    egui::Event::Text(_) => false,
                    _ => true,
                });
            });
            m.hurry |= go && m.landed.as_ref().is_none_or(|l| l.at.elapsed() > DEAF);
        }
        return;
    };
    if m.overlay != Overlay::None {
        return;
    }
    // The match has begun, or the lobby went to another map.
    let late = m.src.online() && begun && i.cut.is_none() && i.plan.as_ref().is_none_or(|p| p.end - i.t > 1.0);
    if late && i.until.is_some_and(|at| at > Instant::now() + Duration::from_secs(1)) {
        m.msg("The host skipped the intro.", MsgKind::Info, None);
        land(m, true);
        return;
    }
    if late || cat::map(&m.map_id).is_none_or(|d| cat::s(d, "name") != i.name) {
        land(m, true);
        return;
    }
    let (mut key, mut click) = (false, false);
    ctx.input_mut(|s| {
        s.events.retain(|e| match e {
            egui::Event::Key { key: k, pressed, modifiers, .. } => {
                let perf = *k == egui::Key::F10;
                key |= *pressed && !perf && !modifiers.command && !modifiers.mac_cmd && !modifiers.alt;
                perf
            }
            egui::Event::PointerButton { pressed, .. } => {
                click |= *pressed;
                false
            }
            egui::Event::Text(_) => false,
            _ => true,
        });
    });
    // On one's own a key counts while the map still loads.
    let go = if i.until.is_some() { (key || click) && i.born.elapsed() > DEAF } else { key || click && i.seen > 2 };
    if go && i.cut.is_none() {
        i.cut = Some(0.0);
        m.hurry |= i.host;
    }
}

/// After the scene, in place of the HUD.
pub fn draw(ui: &mut egui::Ui, m: &mut Match, art: &mut Art, dt: f32) {
    let screen = ui.ctx().content_rect();
    let cam = m.world.camera;
    let Some(i) = &mut m.intro else { return };
    let p = ui.painter().clone();
    if let (Some(cam), Some(plan)) = (cam, &i.plan) {
        let heard = i.show(&p, plan, &cam, screen, m.src.game(), art);
        if heard > i.heard {
            i.heard = heard;
        }
    }
    let (held, real) = ui.input(|s| (s.pointer.any_down(), s.unstable_dt.min(0.2)));
    if let Some(c) = &mut i.cut {
        // By the clock: a slow machine is out as fast.
        *c += real.max(dt);
        p.rect_filled(screen, 0.0, theme::alpha(hex(0x0a1016), sstep(0.0, 0.16, *c)));
    }
    let cut = i.cut.is_some_and(|c| c > 0.18 && (!held || c > 1.0));
    if cut || i.over() {
        land(m, cut);
    }
}

impl Landed {
    fn new(m: &Match, note: Option<Note>, cut: bool) -> Self {
        let c = m.cam;
        let base = (!m.spectate).then(|| Vec3::new(c.x, world::ground(m.src.game(), c.x, c.z), c.z));
        Self { at: Instant::now(), hud: None, base, note, dark: if cut { 1.0 } else { 0.0 } }
    }
}

fn land(m: &mut Match, cut: bool) {
    let Some(i) = m.intro.take() else { return };
    let h = i.home;
    m.cam = Cam { y: rest(m.src.game(), h.x, h.z, h.dist, h.yaw), ..h };
    // Back in the lobby there is nothing to land on.
    if !i.lobby {
        let mut l = Landed::new(m, i.plan.and_then(|p| p.note), cut);
        l.base = l.base.filter(|_| i.at_home);
        m.landed = Some(l);
    }
}

/// A hosted match before its first tick, for whoever is not flying: his base,
/// and how long it still takes.
pub fn wait(ui: &egui::Ui, m: &mut Match, art: &mut Art) {
    let screen = ui.ctx().content_rect();
    let p = ui.painter().clone();
    let left = m.opening.map_or(0.0, |at| at.saturating_duration_since(Instant::now()).as_secs_f32());
    landing(&p, m, screen, art);
    ui.ctx().request_repaint();
    if left > 0.2 {
        let u = unit(screen);
        let n = left.ceil() as u32;
        let c = pos2(screen.center().x, screen.top() + 74.0 * u);
        let how = if matches!(m.src, Source::Host(_)) { "Any key starts it now." } else { "The host can start it sooner." };
        let t = txt(&format!("The match starts in {n}. {how}"), font(W::Heavy, 21.0 * u), INK);
        let r = Rect::from_center_size(c, t.size(p.ctx()) + Vec2::new(48.0, 22.0) * u);
        theme::shadow(&p, r, r.height() / 2.0, 4.0 * u, 16.0 * u, hexa(0x00000080));
        p.rect_filled(r, r.height() / 2.0, theme::GOLD);
        t.paint(&p, c, Align2::CENTER_CENTER);
    }
}

/// Out of the dark after a cut, and the sign over the base.
fn landing(p: &egui::Painter, m: &Match, screen: Rect, art: &mut Art) {
    let Some(l) = &m.landed else { return };
    let t = l.at.elapsed().as_secs_f32();
    if l.dark > 0.0 {
        p.rect_filled(screen, 0.0, theme::alpha(hex(0x0a1016), l.dark * (1.0 - sstep(0.0, 0.35, t))));
    }
    if let (Some(b), Some(c)) = (l.base, m.world.camera) {
        sign(p, &c, b, l.note.as_ref(), screen, t + 0.45, SIGN + 0.45, art);
    }
}

/// The HUD, drawn from shape `from` on, slides in from its edges.
pub fn rise(ui: &egui::Ui, m: &mut Match, art: &mut Art, from: egui::layers::ShapeIdx) {
    let Some(l) = &mut m.landed else { return };
    let screen = ui.ctx().content_rect();
    let t = l.hud.get_or_insert_with(Instant::now).elapsed().as_secs_f32();
    let done = t > RISE && l.at.elapsed().as_secs_f32() > SIGN;
    if t < RISE {
        let k = (1.0 - t / RISE).powi(3);
        let layer = ui.layer_id();
        ui.ctx().graphics_mut(|g| {
            let list = g.entry(layer);
            let to = list.next_idx();
            let ys: Vec<f32> = list.all_entries().skip(from.0).map(|s| s.shape.visual_bounding_rect().center().y).collect();
            for (n, y) in ys.into_iter().enumerate().take(to.0 - from.0) {
                let by = if y < screen.center().y { -170.0 } else { 330.0 } * k;
                list.mutate_shape(egui::layers::ShapeIdx(from.0 + n), |s| s.transform(TSTransform::from_translation(Vec2::new(0.0, by))));
            }
        });
    }
    landing(&ui.painter().clone(), m, screen, art);
    if done {
        m.landed = None;
    }
}

/* ---------- cards ---------- */

/// A little past its size and back.
fn bounce(t: f32) -> f32 {
    let x = (t / 0.42).clamp(0.0, 1.0) - 1.0;
    1.0 + 2.9 * x * x * x + 1.9 * x * x
}

/// Something that pops in at `on` and goes at `off`, about the point `at`.
fn popped(p: &egui::Painter, at: Pos2, t: f32, on: f32, off: f32, f: impl FnOnce(&egui::Painter)) {
    if t <= on || t >= off {
        return;
    }
    let gone = sstep(off - 0.2, off, t);
    let k = (0.25 + 0.75 * bounce(t - on)) * (1.0 - 0.14 * gone);
    let mut q = p.clone();
    q.multiply_opacity(sstep(0.0, 0.13, t - on) * (1.0 - gone));
    let (ctx, layer) = (p.ctx(), p.layer_id());
    let from = ctx.graphics_mut(|g| g.entry(layer).next_idx());
    f(&q);
    if (k - 1.0).abs() > 0.002 {
        ctx.graphics_mut(|g| {
            let list = g.entry(layer);
            let to = list.next_idx();
            list.transform_range(from, to, TSTransform::new(at.to_vec2() * (1.0 - k), k));
        });
    }
}

fn unit(screen: Rect) -> f32 {
    (screen.height() / 900.0).min(screen.width() / 1500.0).clamp(0.78, 1.5)
}

fn paper(p: &egui::Painter, r: Rect, u: f32) {
    theme::shadow(p, r, 18.0 * u, 8.0 * u, 26.0 * u, hexa(0x00000070));
    p.rect_filled(r, 18.0 * u, PAPER);
}

/// A pill with a coloured dot, for a side or a base.
fn tag(p: &egui::Painter, at: Pos2, text: &str, col: Color32, u: f32) -> Rect {
    let t = txt(text, font(W::Heavy, 15.0 * u), INK);
    let s = t.size(p.ctx());
    let r = Rect::from_center_size(at, Vec2::new(s.x + 46.0 * u, 32.0 * u));
    theme::shadow(p, r, r.height() / 2.0, 3.0 * u, 12.0 * u, hexa(0x00000080));
    p.rect_filled(r, r.height() / 2.0, PAPER);
    p.circle_filled(pos2(r.left() + 17.0 * u, r.center().y), 7.5 * u, col);
    t.paint(p, pos2(r.left() + 31.0 * u, r.center().y), Align2::LEFT_CENTER);
    r
}

/// The picture on a card.
fn badge(p: &egui::Painter, what: &Badge, b: Rect, art: Option<&mut Art>, u: f32) {
    let k = b.width() / 92.0;
    match what {
        Badge::Site(kind) => {
            p.rect_filled(b, 14.0 * u, theme::GOLD);
            sites::mark(p, *kind, b.center(), 25.0 * k, Color32::WHITE);
        }
        Badge::Unit(id) => {
            p.rect_filled(b, 14.0 * u, hex(0x33404d));
            if let Some(tex) = art.and_then(|a| a.any(p.ctx(), id)) {
                theme::cover(p, b.shrink(3.0 * u), 12.0 * u, &tex, Color32::WHITE);
            }
        }
        Badge::Way => {
            // A road sign: this way.
            p.rect_filled(b, 14.0 * u, hex(0x2b6cc4));
            let q = |x: f32, y: f32| b.center() + Vec2::new(x, y) * k;
            p.add(Shape::line(vec![q(-16.0, 28.0), q(-16.0, 2.0), q(-13.0, -6.0), q(-5.0, -10.0), q(8.0, -10.0)], Stroke::new(10.0 * k, Color32::WHITE)));
            p.add(Shape::convex_polygon(vec![q(6.0, -28.0), q(28.0, -10.0), q(6.0, 8.0)], Color32::WHITE, Stroke::NONE));
        }
    }
}

/// Two lines of about the same length where one is too short: no last word
/// alone.
fn even(s: &str, size: f32, most: f32, ctx: &egui::Context) -> theme::Txt {
    let t = || txt(s, font(W::Bold, size), hex(0x334150));
    let wide = t().size(ctx).x;
    let w = if wide > most && !s.contains('\n') { (wide * 0.5 + size * 2.4).min(most) } else { most };
    t().width(w).rows(2)
}

/// Over the player's base: whose it is, and a word about his own match.
#[allow(clippy::too_many_arguments)]
fn sign(p: &egui::Painter, cam: &crate::view3d::Camera, base: Vec3, note: Option<&Note>, screen: Rect, t: f32, off: f32, art: &mut Art) {
    let u = unit(screen);
    let Some(foot) = cam.project(base + Vec3::Y * 9.0) else { return };
    popped(p, foot, t, 0.0, off, |p| {
        let ctx = p.ctx();
        let Some(n) = note else {
            let c = foot - Vec2::new(0.0, 74.0 * u);
            let t = txt("Your base", font(W::Black, 22.0 * u), INK);
            let r = Rect::from_center_size(c, t.size(ctx) + Vec2::new(48.0, 24.0) * u);
            theme::shadow(p, r, 24.0 * u, 4.0 * u, 18.0 * u, hexa(0x00000080));
            p.add(Shape::convex_polygon(vec![c + Vec2::new(-11.0, 22.0) * u, c + Vec2::new(11.0, 22.0) * u, c + Vec2::new(0.0, 38.0) * u], PAPER, Stroke::NONE));
            p.rect_filled(r, r.height() / 2.0, PAPER);
            t.paint(p, c, Align2::CENTER_CENTER);
            return;
        };
        let most = 440.0 * u;
        let over = txt(n.over(), font(W::Heavy, 15.0 * u), hex(0x1f8f4e));
        let head = theme::fit_line(txt(&n.head, font(W::Black, 28.0 * u), INK), most, ctx);
        let line = even(&n.line, 20.0 * u, most, ctx);
        let (pad, pic) = (16.0 * u, 88.0 * u);
        let text = over.size(ctx).y + head.size(ctx).y + line.size(ctx).y + 5.0 * u;
        let size = Vec2::new(over.size(ctx).x.max(head.size(ctx).x).max(line.size(ctx).x) + pic + pad * 3.0, text.max(pic) + pad * 2.0);
        let r = Rect::from_min_size(pos2(foot.x - size.x / 2.0, foot.y - 36.0 * u - size.y), size);
        paper(p, r, u);
        let c = pos2(foot.x, r.bottom());
        p.add(Shape::convex_polygon(vec![c + Vec2::new(-15.0, -2.0) * u, c + Vec2::new(15.0, -2.0) * u, c + Vec2::new(0.0, 18.0) * u], PAPER, Stroke::NONE));
        badge(p, &n.badge, Rect::from_min_size(pos2(r.left() + pad, r.center().y - pic / 2.0), Vec2::splat(pic)), Some(art), u);
        let x = r.left() + pad * 2.0 + pic;
        let mut y = r.center().y - text / 2.0;
        y = over.paint(p, pos2(x, y), Align2::LEFT_TOP).bottom();
        y = head.paint(p, pos2(x, y), Align2::LEFT_TOP).bottom() + 5.0 * u;
        line.paint(p, pos2(x, y), Align2::LEFT_TOP);
    });
}

impl Intro {
    /// Draws the moment; returns how many things have made themselves heard.
    fn show(&self, p: &egui::Painter, plan: &Plan, cam: &crate::view3d::Camera, screen: Rect, g: &Game, art: &mut Art) -> usize {
        let t = self.t.min(plan.end);
        let u = unit(screen);
        let mut heard = 0;
        let mut hear = |on: f32, s: audio::Sfx| {
            if t >= on {
                heard += 1;
                // Nothing late: a flight joined half way starts quietly.
                if heard > self.heard && self.hold.is_none() && t < on + 0.4 {
                    audio::play(s);
                }
            }
        };
        hear(0.02, audio::Sfx::IntroSwell);
        let home = plan.legs.last().map_or(plan.end, |l| l.off);
        for (n, l) in plan.legs.iter().enumerate() {
            let off = plan.legs.get(n + 1).map_or(plan.end + 9.0, |l| l.off);
            match l.what {
                What::Title => self.title(p, &plan.line, t, off + 0.12, screen, u),
                What::Stop(k) => {
                    // Up a moment before the camera is there.
                    let on = l.on - 0.42;
                    hear(on, if k == 0 { audio::Sfx::IntroCard1 } else { audio::Sfx::IntroCard2 });
                    stop(p, &plan.cards[k], self.tags.iter().find(|t| t.0 == "You").map_or(theme::GOLD, |t| t.1), &l.pose, cam, t, on, off + 0.16, screen, u, g);
                }
                What::Fault | What::Home => {}
            }
        }
        if let Some(f) = &plan.front {
            let (on, grow) = plan.tear;
            hear(on, audio::Sfx::IntroCrack);
            f.draw(p, cam, screen, t - on, grow, 1.0 - sstep(home + 0.05, home + 0.5, t));
            // Only you and your friends: the rest of the land is still a question.
            for (k, (name, col, at)) in self.tags.iter().enumerate() {
                let Some(at) = cam.project(Vec3::new(at.x, world::ground(g, at.x, at.z), at.z)) else { continue };
                let inner = screen.shrink2(Vec2::new(90.0, 40.0) * u);
                let at = at.clamp(inner.min, inner.max);
                popped(p, at, t, on + 0.55 + k as f32 * 0.06, home + 0.2, |p| {
                    tag(p, at, name, *col, u);
                });
            }
            hear(on + 0.5, audio::Sfx::IntroCard3);
            self.banner(p, plan, cam, t, on + 0.3, home + 0.16, screen, u);
        }
        if self.at_home {
            hear(plan.end - 0.45, audio::Sfx::IntroCard4);
            sign(p, cam, Vec3::new(self.home.x, world::ground(g, self.home.x, self.home.z), self.home.z), plan.note.as_ref(), screen, t - (plan.end - 0.45), 99.0, art);
        }
        // How to be rid of it.
        let a = sstep(0.5, 1.0, t) * (1.0 - sstep(home, home + 0.4, t));
        let mut q = p.clone();
        q.multiply_opacity(a);
        let hint = txt(if self.host { "Any key to skip, for everybody" } else { "Any key to skip" }, font(W::Semi, 13.0), Color32::WHITE);
        let s = hint.size(p.ctx());
        let r = Rect::from_min_size(screen.max - s - Vec2::new(44.0, 32.0), s + Vec2::new(26.0, 13.0));
        q.rect_filled(r, r.height() / 2.0, hexa(0x0a1016a0));
        hint.paint(&q, r.center(), Align2::CENTER_CENTER);
        heard
    }

    fn title(&self, p: &egui::Painter, line: &str, t: f32, off: f32, screen: Rect, u: f32) {
        if t >= off {
            return;
        }
        let ctx = p.ctx();
        let c = pos2(screen.center().x, screen.top() + screen.height() * 0.42);
        let fade = sstep(0.0, 0.25, t) * (1.0 - sstep(off - 0.3, off, t));
        // Shade behind the letters, none at the edges.
        let dark = theme::alpha(hex(0x0a1420), 0.5 * fade);
        let band = Rect::from_center_size(c + Vec2::new(0.0, 34.0 * u), Vec2::new(screen.width(), 400.0 * u));
        theme::vgrad(p, band, 0.0, &[(0.0, Color32::TRANSPARENT), (0.32, dark), (0.66, dark), (1.0, Color32::TRANSPARENT)]);
        // Every letter drops in for itself.
        let name = self.name.to_uppercase();
        let mut size = 128.0 * u;
        let glyph = |ch: char, size: f32, col: Color32| theme::Txt { spacing: 0.0, ..txt(&ch.to_string(), egui::FontId::new(size, font(W::Black, 20.0).family), col) };
        let wide = |size: f32| name.chars().map(|ch| if ch == ' ' { size * 0.3 } else { glyph(ch, size, INK).size(ctx).x + size * 0.015 }).sum::<f32>();
        size = (size * (screen.width() * 0.86 / wide(size)).min(1.0)).round();
        let mut x = c.x - wide(size) / 2.0;
        let n = name.chars().count().max(1) as f32;
        for (k, ch) in name.chars().enumerate() {
            if ch == ' ' {
                x += size * 0.3;
                continue;
            }
            let on = 0.08 + 0.34 * k as f32 / n;
            let w = glyph(ch, size, INK).size(ctx).x;
            let at = pos2(x + w / 2.0, c.y);
            popped(p, at + Vec2::new(0.0, size * 0.4), t, on, off, |p| {
                let y = -(1.0 - bounce(t - on)) * 46.0 * u;
                for (o, col) in [(Vec2::new(0.0, 7.0 * u), hexa(0x0a1420c0)), (Vec2::ZERO, Color32::WHITE)] {
                    glyph(ch, size, col).paint(p, at + o + Vec2::new(0.0, y), Align2::CENTER_CENTER);
                }
            });
            x += w + size * 0.015;
        }
        let y = c.y + size * 0.62 + 34.0 * u;
        popped(p, pos2(c.x, y), t, 0.62, off, |p| {
            let line = theme::fit_line(txt(line, font(W::Heavy, 30.0 * u), INK), screen.width() * 0.8, ctx);
            let r = Rect::from_center_size(pos2(c.x, y), line.size(ctx) + Vec2::new(60.0, 26.0) * u);
            theme::shadow(p, r, r.height() / 2.0, 5.0 * u, 18.0 * u, hexa(0x00000070));
            p.rect_filled(r, r.height() / 2.0, theme::GOLD);
            line.paint(p, r.center(), Align2::CENTER_CENTER);
        });
    }

    /// The line's name, in the corner where it covers the least.
    #[allow(clippy::too_many_arguments)]
    fn banner(&self, p: &egui::Painter, plan: &Plan, cam: &crate::view3d::Camera, t: f32, on: f32, off: f32, screen: Rect, u: f32) {
        if t < on || t > off || plan.fault.0.is_empty() {
            return;
        }
        let ctx = p.ctx();
        let w = 480.0 * u;
        let pad = 24.0 * u;
        let name = theme::fit_line(txt(&plan.fault.0, font(W::Black, 40.0 * u), INK), w - pad * 2.0, ctx);
        let line = txt(&plan.fault.1, font(W::Bold, 21.0 * u), hex(0x3f4d5b)).width(w - pad * 2.0).rows(2);
        let size = Vec2::new(w, pad * 2.0 + 24.0 * u + name.size(ctx).y + 6.0 * u + line.size(ctx).y);
        let inner = screen.shrink2(Vec2::new(44.0, 40.0) * u);
        // By where the camera will stand, so that it does not hop about.
        let still = plan.legs.iter().rev().nth(1).map(|l| l.pose.camera(screen)).unwrap_or(*cam);
        let busy: Vec<Pos2> = plan.front.iter().flat_map(|f| f.points()).filter_map(|q| still.project(q)).collect();
        let tags: Vec<Pos2> = self.tags.iter().filter_map(|s| still.project(s.2)).collect();
        let spots = [(0.0, 1.0), (0.0, 0.0), (1.0, 0.0), (1.0, 0.86), (0.0, 0.5), (1.0, 0.5), (0.0, 0.75), (1.0, 0.7), (0.5, 1.0), (0.5, 0.0)];
        let r = spots
            .iter()
            .map(|(a, b)| Rect::from_min_size(inner.min + (inner.size() - size) * Vec2::new(*a, *b), size))
            .min_by_key(|r| busy.iter().filter(|q| r.expand(20.0 * u).contains(**q)).count() * 2 + tags.iter().filter(|q| r.expand2(Vec2::new(100.0, 44.0) * u).contains(**q)).count() * 60)
            .unwrap_or(Rect::NOTHING);
        popped(p, r.center(), t, on, off, |p| {
            paper(p, r, u);
            let fire = hex(0xd9601a);
            // A small crack for a mark.
            let mut at = r.min + Vec2::new(pad, pad + 8.0 * u);
            let jag = [(9.0, -7.0), (6.0, 9.0), (8.0, -8.0), (7.0, 6.0)];
            let mut crack = vec![at];
            for (x, y) in jag {
                at += Vec2::new(x, y) * u;
                crack.push(at);
            }
            p.add(Shape::line(crack, Stroke::new(4.0 * u, fire)));
            txt("Fault line", font(W::Heavy, 14.0 * u), fire).spaced(0.08).upper().paint(p, pos2(r.left() + pad + 40.0 * u, r.top() + pad + 7.0 * u), Align2::LEFT_CENTER);
            let y = name.paint(p, pos2(r.left() + pad, r.top() + pad + 22.0 * u), Align2::LEFT_TOP).bottom();
            line.paint(p, pos2(r.left() + pad, y + 6.0 * u), Align2::LEFT_TOP);
        });
    }
}

/// Somebody's way over the ground, growing from its far end.
fn way(p: &egui::Painter, cam: &crate::view3d::Camera, g: &Game, pts: &[P2], col: Color32, t: f32, fade: f32) {
    if t <= 0.0 || fade <= 0.0 || pts.len() < 3 {
        return;
    }
    let pts = crate::front::smooth(pts, 2.5);
    let n = pts.len();
    let k = sstep(0.0, 1.0, t / 0.95);
    let shown = 2.0 + (n as f32 - 3.0) * k;
    let at = |s: f32| {
        let i = (s as usize).min(n - 2);
        let f = s - i as f32;
        let (a, b) = (pts[i], pts[i + 1]);
        let l = crate::front::gap(a, b).max(1e-3);
        ((a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f), (-(b.1 - a.1) / l, (b.0 - a.0) / l))
    };
    let lay = |q: (f32, f32)| cam.project(Vec3::new(q.0, world::ground(g, q.0, q.1) + 0.7, q.1));
    let head = 5.0;
    let strip = |half: f32, back: f32, col: &dyn Fn(f32) -> Color32| {
        let mut m = egui::Mesh::default();
        let steps = ((shown - head * 0.45 + back) * 1.0).max(1.0) as usize;
        for i in 0..=steps {
            let s = (shown - head * 0.45 + back) * i as f32 / steps as f32;
            let (q, side) = at(s.max(0.0));
            let (Some(a), Some(b)) = (lay((q.0 + side.0 * half, q.1 + side.1 * half)), lay((q.0 - side.0 * half, q.1 - side.1 * half))) else { return };
            // Out of nowhere at its far end.
            let c = theme::alpha(col(s), sstep(0.0, 9.0, s) * fade);
            m.colored_vertex(a, c);
            m.colored_vertex(b, c);
            if i > 0 {
                let j = m.vertices.len() as u32;
                m.add_triangle(j - 4, j - 3, j - 2);
                m.add_triangle(j - 3, j - 1, j - 2);
            }
        }
        p.add(Shape::mesh(m));
    };
    let tip = |half: f32, on: f32, back: f32, c: Color32| {
        let (q, side) = at(shown);
        let ahead = (side.1, -side.0);
        let (a, z) = (((q.0 + ahead.0 * on), (q.1 + ahead.1 * on)), ((q.0 - ahead.0 * back), (q.1 - ahead.1 * back)));
        let l = [a, (z.0 + side.0 * half, z.1 + side.1 * half), (z.0 - side.0 * half, z.1 - side.1 * half)].map(lay);
        if let [Some(a), Some(b), Some(d)] = l {
            p.add(Shape::convex_polygon(vec![a, b, d], theme::alpha(c, fade), Stroke::NONE));
        }
    };
    let ink = hexa(0x0a1420b0);
    strip(2.7, 0.0, &|_| ink);
    tip(7.0, 6.6, 5.4, ink);
    let flow = |s: f32| theme::mix(col, Color32::WHITE, 0.16 + 0.34 * (0.5 + 0.5 * (s * 0.62 - t * 7.0).sin()).powi(4));
    strip(1.9, 0.0, &flow);
    tip(5.3, 4.8, 4.5, theme::mix(col, Color32::WHITE, 0.2));
}

/// The place and its card: what it is, and one line why.
#[allow(clippy::too_many_arguments)]
fn stop(p: &egui::Painter, c: &Stop, me: Color32, pose: &Pose, cam: &crate::view3d::Camera, t: f32, on: f32, off: f32, screen: Rect, u: f32, g: &Game) {
    if t < on - 0.5 || t > off {
        return;
    }
    let ctx = p.ctx();
    let gone = sstep(off - 0.25, off, t);
    way(p, cam, g, &c.way, me, t - (on - 0.3), 1.0 - gone);
    let foot = c.at;
    if c.way.is_empty() {
        // A ring on the ground round it, drawn as the camera settles.
        let k = sstep(on - 0.35, on + 0.3, t);
        let site = matches!(c.badge, Badge::Site(_));
        let r = if site { 9.5 } else { c.dist * 0.11 } * (1.0 + 0.03 * (t * 4.0).sin());
        let ring: Vec<Pos2> = (0..=(56.0 * k) as usize)
            .filter_map(|i| {
                let a = i as f32 / 56.0 * TAU - 1.2;
                let (x, z) = (foot.x + a.cos() * r, foot.z + a.sin() * r);
                cam.project(Vec3::new(x, world::ground(g, x, z).max(foot.y - 3.0) + 0.3, z))
            })
            .collect();
        for (w, col) in [(9.0, hexa(0x0a142090)), (5.0, theme::GOLD)] {
            p.add(Shape::line(ring.clone(), Stroke::new(w * u, theme::alpha(col, 1.0 - gone))));
        }
    }
    let Some(site) = cam.project(foot + Vec3::Y * 4.0) else { return };
    let pad = 20.0 * u;
    let pic = 92.0 * u;
    let most = 400.0 * u;
    let over = theme::fit_line(txt(c.over, font(W::Heavy, 15.0 * u), hex(0x5b6976)), most, ctx);
    let head = theme::fit_line(txt(&c.head, font(W::Black, 33.0 * u), INK), most, ctx);
    let line = even(&c.line, 21.0 * u, most, ctx);
    let chips: Vec<(theme::Txt, Color32)> = c.chips.iter().map(|(t, col)| (txt(t, font(W::Heavy, 15.0 * u), Color32::WHITE), *col)).collect();
    let row = chips.iter().map(|c| c.0.size(ctx).x + 28.0 * u).sum::<f32>();
    let w = over.size(ctx).x.max(head.size(ctx).x).max(line.size(ctx).x).max(row) + pic + pad * 3.0;
    let mut h = over.size(ctx).y + head.size(ctx).y + line.size(ctx).y + 10.0 * u;
    if !chips.is_empty() {
        h += 40.0 * u;
    }
    let h = h.max(pic) + pad * 2.0;
    let ring = c.dist * 0.12 * screen.height() / (0.6115 * cam.distance);
    let x = (site.x + (ring + 34.0 * u).max(120.0 * u)).clamp(screen.left() + 40.0, screen.right() - w - 48.0 * u);
    // Off the way it is about, by where the camera will stand: it must not hop.
    let still = pose.camera(screen);
    let road: Vec<Pos2> = c.way.iter().filter_map(|q| still.project(Vec3::new(q.0, world::ground(g, q.0, q.1), q.1))).collect();
    let there = still.project(foot + Vec3::Y * 4.0).unwrap_or(site);
    let hid = |k: f32| road.iter().filter(|q| Rect::from_min_size(pos2(there.x + x - site.x, there.y - h * k), Vec2::new(w, h)).expand(26.0 * u).contains(**q)).count();
    let up = [0.66, 1.45, -0.45, 1.9, -0.9].into_iter().min_by_key(|k| hid(*k)).unwrap_or(0.66);
    let y = (site.y - h * up).clamp(screen.top() + 40.0 * u, screen.bottom() - h - 70.0 * u);
    let r = Rect::from_min_size(pos2(x, y), Vec2::new(w, h));
    let hook = pos2(r.left() + 4.0, (r.top() + h * up).clamp(r.top() + 24.0 * u, r.bottom() - 24.0 * u));
    popped(p, hook, t, on, off, |p| {
        // The string it hangs by.
        for (w, col) in [(7.0, hexa(0x0a142080)), (3.5, Color32::WHITE)] {
            p.line_segment([site, hook], Stroke::new(w * u, col));
        }
        p.circle_filled(site, 8.0 * u, Color32::WHITE);
        p.circle_filled(site, 4.5 * u, hex(0xe8862a));
        paper(p, r, u);
        let b = Rect::from_min_size(pos2(r.left() + pad, r.center().y - pic / 2.0), Vec2::splat(pic));
        badge(p, &c.badge, b, None, u);
        let x = b.right() + pad;
        let mut y = r.top() + pad - 2.0 * u;
        y = over.paint(p, pos2(x, y), Align2::LEFT_TOP).bottom() + 1.0 * u;
        y = head.paint(p, pos2(x, y), Align2::LEFT_TOP).bottom() + 5.0 * u;
        y = line.paint(p, pos2(x, y), Align2::LEFT_TOP).bottom() + 10.0 * u;
        let mut x = x;
        for (t, col) in &chips {
            let b = Rect::from_min_size(pos2(x, y), Vec2::new(t.size(ctx).x + 22.0 * u, 29.0 * u));
            p.rect_filled(b, b.height() / 2.0, *col);
            t.paint(p, b.center(), Align2::CENTER_CENTER);
            x = b.right() + 6.0 * u;
        }
    });
}

/* ---------- pictures for the developer ---------- */

struct Shots {
    dir: String,
    wait: u32,
    todo: Vec<(String, String)>,
    at: usize,
    n: u32,
    on: String,
}

/// "0..10/0.25" as every moment of it.
fn strip(when: &str) -> Vec<String> {
    let parts = when.split_once("..").and_then(|(a, r)| r.split_once('/').map(|(b, s)| (a, b, s)));
    let Some((a, b, s)) = parts else { return vec![when.to_owned()] };
    let v = |s: &str| s.parse::<f32>().unwrap_or(1.0);
    let step = v(s).max(0.02);
    (0..=((v(b) - v(a)) / step + 0.01) as usize).map(|k| format!("{:05.2}", v(a) + k as f32 * step)).collect()
}

/// "map" or "map:general,*general,-": the setup it stands for.
fn table(what: &str) -> crate::menu::Setup {
    let (map, seats) = what.split_once(':').unwrap_or((what, ""));
    let mut s = crate::menu::Setup::new(map);
    s.seed = 77;
    if seats.contains('*') {
        for sl in &mut s.slots {
            sl.kind = crate::menu::SlotKind::Ai(1);
        }
    }
    for (sl, who) in s.slots.iter_mut().zip(seats.split(',').filter(|w| !w.is_empty())) {
        let (who, team) = who.split_once('/').unwrap_or((who, ""));
        if let Some(g) = who.strip_prefix('*').map(|w| (w, true)).or(Some((who, false))) {
            if g.1 {
                sl.kind = crate::menu::SlotKind::You;
            }
            if let Some(d) = cat::general(g.0) {
                sl.faction = cat::PLAYABLE.into_iter().find(|f| f.key() == cat::s(d, "f"));
                sl.general = Some(g.0.to_owned());
            }
        }
        sl.team = team.parse().unwrap_or(sl.team);
    }
    s
}

/// FL_INTRO_SHOTS, once a frame.
pub fn shots(ctx: &egui::Context, app: &mut App) {
    static S: Mutex<Option<Shots>> = Mutex::new(None);
    let Ok(v) = std::env::var("FL_INTRO_SHOTS") else { return };
    let mut s = S.lock().unwrap_or_else(|e| e.into_inner());
    let s = s.get_or_insert_with(|| {
        let mut f = v.split(';');
        let head = f.next().unwrap_or(".");
        let (dir, wait) = head.split_once(',').map_or((head, 8), |(d, n)| (d, n.parse().unwrap_or(8)));
        let todo = f.filter_map(|x| x.split_once('@')).flat_map(|(m, t)| strip(t).into_iter().map(move |t| (m.to_owned(), t))).collect();
        Shots { dir: dir.to_owned(), wait, todo, at: 0, n: 0, on: String::new() }
    });
    ctx.request_repaint();
    let Some((map, when)) = s.todo.get(s.at).cloned() else { std::process::exit(0) };
    if s.on != map {
        s.on = map.clone();
        s.n = 0;
        if app.launch(table(&map)).is_err() {
            s.at += 1;
            return;
        }
        if let Some(m) = &mut app.m {
            m.quiet = true;
            m.intro = Intro::new(m);
        }
    }
    let Some(m) = &mut app.m else { return };
    let after = when.strip_prefix("land").map(|a| a.trim_start_matches('+').parse::<f32>().unwrap_or(0.0));
    if let Some(i) = &mut m.intro {
        i.hold = Some(i.moment(if after.is_some() { "base" } else { &when }).unwrap_or(0.0));
        if after.is_some() && s.n == 3 {
            i.hold = None;
            i.t = 1e4;
        }
    }
    if let (Some(a), Some(l)) = (after, &mut m.landed) {
        let then = Instant::now().checked_sub(Duration::from_secs_f32(a)).unwrap_or_else(Instant::now);
        l.at = then;
        l.hud = Some(then);
    }
    s.n += 1;
    // One picture late, or it shows the moment before.
    if s.n == s.wait {
        let file = format!("{}/{:02}_{}_{when}.jpg", s.dir, s.at, map.replace([':', ',', '*', '/'], "-"));
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |shot| {
            let rgb: Vec<u8> = shot.pixels().iter().flat_map(|p| [p.r(), p.g(), p.b()]).collect();
            if let Ok(mut f) = std::fs::File::create(&file) {
                let _ = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut f, 93).encode(&rgb, shot.width() as u32, shot.height() as u32, image::ExtendedColorType::Rgb8);
            }
        })));
    }
    if s.n >= s.wait + 3 {
        s.n = 0;
        s.at += 1;
        // Landed: the next flight starts afresh, unless it is a later moment.
        if after.is_some() && !s.todo.get(s.at).is_some_and(|n| n.0 == map && n.1.starts_with("land")) {
            s.on.clear();
        }
    }
}
