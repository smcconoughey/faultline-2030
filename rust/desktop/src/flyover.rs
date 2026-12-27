//! The flight over the map before the first tick: its name, a few of its sites,
//! the line where the sides will meet, then down to the player's own base. The
//! match waits for it; any key or click ends it.
//! FL_INTRO=1 shows it in full whatever else is set up, FL_INTRO=short the short
//! one, FL_INTRO=0 never, FL_INTRO=<seconds> (with a point: 7.5) stops the full
//! one at that moment. FL_INTRO_SHOTS=<dir>[,<frames>];<map>@<moment>;... saves
//! pictures and quits; a moment is a time in seconds or title, stop1, stop2,
//! half, fault, base, land (just after it), s<seconds> for the short one.
use crate::assets3d::World;
use crate::front::{sstep, Front, Side};
use crate::intros::{At, Text};
use crate::theme::{self, font, hex, hexa, txt, W};
use crate::{audio, cat, sites, world, App, Cam, Match, Overlay};
use eframe::egui::{self, emath::TSTransform, pos2, Align2, Color32, Pos2, Rect, Shape, Stroke, Vec2};
use faultline_core::{Game, ObjectiveKind};
use glam::Vec3;
use std::f32::consts::{PI, TAU};
use std::sync::Mutex;
use std::time::Instant;

const LENS: f32 = 34.0;
/// The match camera's tilt, where the flight ends.
const TILT: f32 = 0.98;
/// The camera goes no farther off, or the ground leaves its range; to see more
/// than that it takes a wider lens instead.
const FARTHEST: f32 = 1000.0;
const WIDEST: f32 = 1650.0;
/// How long the HUD takes to slide in, and the sign over the base stays.
const RISE: f32 = 0.6;
const SIGN: f32 = 2.4;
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

struct Card {
    kind: Option<ObjectiveKind>,
    /// On the ground: the site, and any others of its kind close by.
    at: Vec<Vec3>,
    name: String,
    say: String,
    does: &'static str,
    chips: Vec<(String, Color32)>,
    dist: f32,
}

struct Plan {
    legs: Vec<Leg>,
    front: Option<Front>,
    /// Name, line, and where on the screen they hide least.
    fault: (String, String),
    /// When it starts to tear, and how long that takes.
    tear: (f32, f32),
    end: f32,
}

pub struct Intro {
    short: bool,
    t: f32,
    /// Frames drawn: the first ones after a load are slow.
    seen: u32,
    hold: Option<f32>,
    /// Seconds since it was cut short.
    cut: Option<f32>,
    name: String,
    line: String,
    win: String,
    cards: Vec<Card>,
    sides: Vec<(String, Side)>,
    text: Option<&'static Text>,
    /// The sides are as the map is made for, so its own words fit.
    own: bool,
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
    base: Option<Vec3>,
    dark: f32,
}

/* ---------- when it is shown ---------- */

fn asked() -> Option<String> {
    std::env::var("FL_INTRO").ok()
}

fn seen_file() -> Option<std::path::PathBuf> {
    crate::career::data_dir().map(|d| d.join("intros.json"))
}

/// Whether this map has been flown over before; it has from now on.
fn known(map: &str) -> bool {
    static SEEN: Mutex<Option<Vec<String>>> = Mutex::new(None);
    let mut s = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    let list = s.get_or_insert_with(|| seen_file().filter(|p| p.exists()).and_then(|p| crate::career::read_json(&p)).unwrap_or_default());
    if list.iter().any(|m| m == map) {
        return true;
    }
    list.push(map.to_owned());
    if let (Some(p), Ok(text)) = (seen_file(), serde_json::to_string(list)) {
        let _ = crate::career::write_atomic(&p, text.as_bytes());
    }
    false
}

/// A match began from the menu.
pub fn begin(m: &mut Match) {
    if asked().is_some() {
        return force(m);
    }
    let mode = crate::prefs::get().intros;
    if mode == 2 || m.src.online() || m.camp.is_some() || m.replay.is_some() || crate::tour::on() {
        return;
    }
    let short = known(&m.map_id) && mode == 1;
    m.intro = Intro::new(m, short, false);
}

/// FL_INTRO forces it on a match set up by another developer variable.
pub fn force(m: &mut Match) {
    let Some(v) = asked().filter(|v| v != "0") else { return };
    m.intro = Intro::new(m, v == "short", false);
    if let Some(i) = &mut m.intro {
        i.hold = v.parse().ok().filter(|_| v.contains('.'));
    }
}

/// From the pause menu or the lobby.
pub fn again(m: &mut Match) {
    m.intro = Intro::new(m, false, true);
}

/* ---------- what it says ---------- */

impl Intro {
    fn new(m: &Match, short: bool, again: bool) -> Option<Self> {
        let g = m.game();
        g.map.as_ref()?;
        let mut sides: Vec<(u8, String, Side)> = Vec::new();
        for (i, p) in g.players.iter().enumerate() {
            let Some(&(x, z)) = g.starts.get(i) else { continue };
            let mine = i == m.me && !m.spectate;
            let col = world::player_color(m, i);
            let start = (x as f32 / 1000.0, z as f32 / 1000.0);
            let name = if mine { "You".to_owned() } else { m.seats.get(i).map(|s| s.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("Player {}", i + 1)) };
            match sides.iter_mut().find(|s| s.0 == p.team) {
                Some(s) => {
                    s.2.starts.push(start);
                    if mine {
                        s.2.col = col;
                    }
                    s.1 = if p.team == m.team() && !m.spectate { "Your team".to_owned() } else { format!("Team {}", p.team) };
                }
                None => sides.push((p.team, name, Side { starts: vec![start], col })),
            }
        }
        // As the map is made: every start taken, its own teams or none.
        let info = cat::map(&m.map_id)?;
        let made: Vec<u64> = info["teams"].as_array().map(|a| a.iter().filter_map(|t| t.as_u64()).collect()).unwrap_or_default();
        let mut sizes: Vec<usize> = sides.iter().map(|s| s.2.starts.len()).collect();
        sizes.sort_unstable();
        let mut plan: Vec<usize> = if made.is_empty() { vec![1; g.starts.len()] } else { (0..9).map(|t| made.iter().filter(|m| **m == t).count()).filter(|n| *n > 0).collect() };
        plan.sort_unstable();
        let own = g.starts.len() as f64 == cat::n(info, "players") && sizes == plan;

        let text = crate::intros::of(&m.map_id);
        let home = g.starts.get(m.me).map_or((0.0, 0.0), |s| (s.0 as f32 / 1000.0, s.1 as f32 / 1000.0));
        let cards = if short { Vec::new() } else { cards(g, text, home) };
        let win = if g.vp.on { "Flatten every enemy base, or fill the points meter by holding sites." } else { "Flatten every enemy base. There is no other way." };
        let line = text.map_or_else(
            || {
                let n = sides.len();
                let first = cat::s(info, "desc").split_inclusive('.').next().unwrap_or("").trim().to_owned();
                if first.len() > 12 && first.split_whitespace().count() <= 14 { first } else { format!("{n} sides, one map.") }
            },
            |t| t.line.to_owned(),
        );
        Some(Self {
            short,
            t: 0.0,
            seen: 0,
            hold: None,
            cut: None,
            name: cat::s(info, "name").to_owned(),
            line,
            win: win.to_owned(),
            cards,
            sides: sides.into_iter().map(|s| (s.1, s.2)).collect(),
            text,
            own,
            home: m.cam,
            at_home: !again && !m.spectate,
            plan: None,
            heard: 0,
            lift: 0.0,
            pitch: TILT,
            lens: LENS,
        })
    }

    /// How far the fog of war is lifted from the ground, 0 to 1.
    pub fn clear(&self) -> f32 {
        let Some(p) = &self.plan else { return 1.0 };
        let Some(l) = p.legs.last() else { return 1.0 };
        1.0 - sstep(l.off + (l.on - l.off) * 0.35, l.on, self.t)
    }
}

/// The chips, the name and the words for the site `k`.
fn card(g: &Game, k: usize, name: Option<&str>, say: &str, dist: f32) -> Card {
    let o = &g.objectives[k];
    let at = |o: &faultline_core::Objective| Vec3::new(o.x as f32 / 1000.0, 0.0, o.z as f32 / 1000.0);
    let here = at(o);
    let alike: Vec<Vec3> = g.objectives.iter().filter(|q| q.kind == o.kind).map(at).collect();
    let mut close: Vec<Vec3> = alike.iter().copied().filter(|q| q.distance(here) < 85.0 && q.distance(here) > 0.1).collect();
    close.sort_by(|a, b| a.distance(here).total_cmp(&b.distance(here)));
    close.truncate(1);
    close.insert(0, here);
    let mut chips = Vec::new();
    let pay = i64::from(o.income) * 30;
    if pay > 0 {
        chips.push((format!("${} a minute", theme::thousands(pay)), hex(0x1f8f4e)));
    }
    let pts = sites::points(o.kind);
    if g.vp.on {
        chips.push((format!("{pts} point{}", if pts == 1 { "" } else { "s" }), hex(0x2b6cc4)));
    }
    if alike.len() > 1 {
        chips.push((format!("{} of them", alike.len()), hex(0x6b7682)));
    }
    Card { kind: Some(o.kind), at: close, name: name.unwrap_or(sites::name(o.kind)).to_owned(), say: say.to_owned(), does: sites::does(o.kind), chips, dist }
}

fn cards(g: &Game, text: Option<&Text>, home: (f32, f32)) -> Vec<Card> {
    let pos = |k: usize| (g.objectives[k].x as f32 / 1000.0, g.objectives[k].z as f32 / 1000.0);
    let gap = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
    let closest = |kind: ObjectiveKind, to: (f32, f32)| (0..g.objectives.len()).filter(|k| g.objectives[*k].kind == kind).min_by(|a, b| gap(pos(*a), to).total_cmp(&gap(pos(*b), to)));
    if let Some(t) = text {
        return t
            .stops
            .iter()
            .filter_map(|s| match s.at {
                At::Site(kind, x, z) => closest(kind, (x, z)).map(|k| card(g, k, Some(s.name), s.say, s.dist)),
                At::Own(kind) => closest(kind, home).map(|k| card(g, k, Some(s.name), s.say, s.dist)),
                At::Place(all) => all.iter().copied().min_by(|a, b| gap(*a, home).total_cmp(&gap(*b, home))).map(|(x, z)| Card {
                    kind: None,
                    at: vec![Vec3::new(x, 0.0, z)],
                    name: s.name.to_owned(),
                    say: s.say.to_owned(),
                    does: "",
                    chips: Vec::new(),
                    dist: s.dist,
                }),
            })
            .collect();
    }
    // One of each kind: what pays and scores best, far from everybody's base.
    let far = |k: usize| g.starts.iter().map(|s| gap(pos(k), (s.0 as f32 / 1000.0, s.1 as f32 / 1000.0))).fold(f32::MAX, f32::min);
    let mut out = Vec::new();
    let mut kinds: Vec<(f32, usize)> = sites::KINDS
        .iter()
        .filter_map(|kind| (0..g.objectives.len()).filter(|k| g.objectives[*k].kind == *kind).max_by(|a, b| far(*a).total_cmp(&far(*b))))
        .map(|k| (g.objectives[k].income as f32 / 25.0 + sites::points(g.objectives[k].kind) as f32 + far(k) / (g.half_extent_milli as f32 / 1000.0), k))
        .collect();
    kinds.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, k) in kinds.into_iter().take(3) {
        let o = &g.objectives[k];
        let alone = g.objectives.iter().filter(|q| q.kind == o.kind).count() == 1;
        let say = match o.kind {
            _ if alone => "There is only one, so expect a crowd.",
            ObjectiveKind::Derrick => "Small money, but it never stops.",
            ObjectiveKind::Refinery => "Real money, a long way from home.",
            _ => "Send somebody early.",
        };
        out.push(card(g, k, None, say, 85.0));
    }
    out.reverse();
    out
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
    fn lay(&self, g: &Game, w: Option<&World>, rect: Rect) -> Plan {
        let half = g.half_extent_milli as f32 / 1000.0;
        let yaw = self.text.map_or(0.0, |t| t.yaw);
        let sides = self.sides.iter().map(|s| Side { starts: s.1.starts.clone(), col: s.1.col }).collect();
        let front = Front::new(g, sides, yaw);
        let u = rect.height() / 900.0;
        let mut legs: Vec<Leg> = Vec::new();
        let mut t = 0.0;

        // The line, and everybody's place beside it.
        let starts = g.starts.iter().map(|s| Vec3::new(s.0 as f32 / 1000.0, 0.0, s.1 as f32 / 1000.0));
        let near = |p: &Vec3| p.x.hypot(p.z) < half * 0.8;
        let pts: Vec<Vec3> = front.iter().flat_map(|f| f.points()).filter(near).chain(starts).collect();
        let room = Rect::from_min_max(rect.min + Vec2::new(80.0, 60.0) * u, rect.max - Vec2::new(80.0, 110.0) * u);
        let high = over(g, &pts, yaw - 0.03, 1.12, rect, room, WIDEST);
        let mut tear = (0.0, 2.2);
        if self.short {
            legs.push(Leg { what: What::Title, off: 0.0, on: 0.0, pose: high, spin: 0.022, push: -0.012, });
            tear = (1.0, 1.9);
            t = 4.3;
        } else {
            let k = half * 0.62;
            let all: Vec<Vec3> = [(-k, -k), (k, -k), (k, k), (-k, k)].map(|(x, z)| Vec3::new(x, 0.0, z)).to_vec();
            let pose = over(g, &all, yaw - 0.2, 0.92, rect, rect.expand2(Vec2::new(0.0, 60.0 * u)), FARTHEST);
            legs.push(Leg { what: What::Title, off: 0.0, on: 0.0, pose, spin: 0.055, push: -0.035 });
            t += 3.7;
            for (i, c) in self.cards.iter().enumerate() {
                let mid = c.at.iter().sum::<Vec3>() / c.at.len() as f32;
                let spread = c.at.iter().map(|p| p.distance(mid)).fold(0.0, f32::max);
                let dist = c.dist.max(spread * 3.4 + 40.0);
                // Left of the middle: the card stands on the right.
                let look = |yaw: f32| {
                    let side = dist * 0.17;
                    let (x, z) = (mid.x + yaw.cos() * side, mid.z - yaw.sin() * side);
                    Pose { at: Vec3::new(x, world::level(g, mid.x, mid.z, dist, yaw, 0.84), z), dist, yaw, pitch: 0.84 }
                };
                let first = yaw * 0.5 + if i % 2 == 0 { 0.35 } else { -0.35 };
                let ground: Vec<Vec3> = c.at.iter().map(|p| Vec3::new(p.x, world::ground(g, p.x, p.z), p.z)).collect();
                let pose = [0.0, -0.4, 0.4, -0.8, 0.8, 1.3, -1.3, 1.9, -1.9, 2.6, -2.6]
                    .map(|a| look(first + a))
                    .into_iter()
                    .enumerate()
                    .max_by(|a, b| (open(g, w, &a.1, rect, &ground) - a.0 as f32 * 0.02).total_cmp(&(open(g, w, &b.1, rect, &ground) - b.0 as f32 * 0.02)))
                    .map_or(look(first), |p| p.1);
                legs.push(Leg { what: What::Stop(i), off: t, on: t + 1.45, pose, spin: if i % 2 == 0 { -0.045 } else { 0.045 }, push: -0.02 });
                t += 4.2;
            }
            legs.push(Leg { what: What::Fault, off: t, on: t + 1.5, pose: high, spin: 0.02, push: -0.01 });
            tear.0 = t + 0.95;
            t += 5.0;
        }
        let h = self.home;
        let down = if self.short { 1.5 } else { 1.7 };
        legs.push(Leg { what: What::Home, off: t, on: t + down, pose: Pose { at: Vec3::new(h.x, rest(g, h.x, h.z, h.dist, h.yaw), h.z), dist: h.dist, yaw: h.yaw, pitch: TILT }, spin: 0.0, push: 0.0 });

        let fault = match (self.text.filter(|_| self.own), &front) {
            (Some(t), _) => (t.fault.0.to_owned(), t.fault.1.to_owned()),
            (None, Some(f)) => {
                let by = self.cards.iter().map(|c| (f.near(c.at[0].x, c.at[0].z), c)).min_by(|a, b| a.0.total_cmp(&b.0)).filter(|c| c.0 < 45.0);
                let all = if self.sides.len() == 2 { "both sides" } else { "every side" };
                ("The fault line".to_owned(), match by {
                    Some((_, c)) => format!("Equally far for {all}, and it runs right past {}.", lower(&c.name)),
                    None => format!("Equally far for {all}. This is where you will meet."),
                })
            }
            _ => Default::default(),
        };
        Plan { legs, front, fault, tear, end: t + down }
    }

    /// The flight's next step: the camera for this frame.
    pub fn fly(&mut self, g: &Game, w: Option<&World>, cam: &mut Cam, rect: Rect, dt: f32, still: bool) {
        if self.plan.is_none() {
            let now = Instant::now();
            self.plan = Some(self.lay(g, w, rect));
            if std::env::var_os("FL_PERF").is_some() {
                eprintln!("intro laid out in {:.0?}", now.elapsed());
            }
        }
        self.seen += 1;
        let Some(plan) = &self.plan else { return };
        if self.seen > 4 && !still {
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
            "title" => Some(if self.short { 0.9 } else { 2.6 }),
            "half" => Some(p.tear.0 + p.tear.1 * 0.3),
            "fault" => Some(p.tear.0 + p.tear.1 + 1.2),
            "base" | "land" => Some(p.end - 0.02),
            _ => match name.strip_prefix("stop").and_then(|n| n.parse::<usize>().ok()) {
                Some(n) => leg(What::Stop(n - 1)).map(|t| t + 1.2),
                None => name.parse().ok(),
            },
        }
    }
}

fn lower(name: &str) -> String {
    match name.strip_prefix("The ") {
        Some(rest) => format!("the {rest}"),
        None => name.to_owned(),
    }
}

/* ---------- keys, and the way back into the match ---------- */

/// Before anything else in the frame: a key or a click cuts it short, and does
/// nothing else.
pub fn input(ctx: &egui::Context, m: &mut Match) {
    let online = m.src.online();
    let lobby = m.in_lobby();
    let Some(i) = &mut m.intro else { return };
    if m.overlay != Overlay::None {
        return;
    }
    // The match has begun, or the lobby went to another map.
    if online && !lobby || cat::map(&m.map_id).is_none_or(|d| cat::s(d, "name") != i.name) {
        land(m, true);
        return;
    }
    let mut go = false;
    ctx.input_mut(|s| {
        s.events.retain(|e| match e {
            egui::Event::Key { key, pressed, modifiers, .. } => {
                let perf = *key == egui::Key::F10;
                go |= *pressed && !perf && !modifiers.command && !modifiers.mac_cmd && !modifiers.alt;
                perf
            }
            egui::Event::PointerButton { pressed, .. } => {
                go |= *pressed;
                false
            }
            egui::Event::Text(_) => false,
            _ => true,
        });
    });
    if go && i.cut.is_none() && i.seen > 2 {
        i.cut = Some(0.0);
    }
}

/// After the scene, in place of the HUD.
pub fn draw(ui: &mut egui::Ui, m: &mut Match, dt: f32) {
    let screen = ui.ctx().content_rect();
    let cam = m.world.camera;
    let Some(i) = &mut m.intro else { return };
    let p = ui.painter().clone();
    if let (Some(cam), Some(plan)) = (cam, &i.plan) {
        let heard = i.show(&p, plan, &cam, screen, m.src.game());
        if heard > i.heard {
            i.heard = heard;
        }
    }
    let held = ui.input(|s| s.pointer.any_down());
    if let Some(c) = &mut i.cut {
        *c += dt;
        p.rect_filled(screen, 0.0, theme::alpha(hex(0x0a1016), sstep(0.0, 0.16, *c)));
    }
    let cut = i.cut.is_some_and(|c| c > 0.18 && (!held || c > 1.0));
    if cut || i.over() {
        land(m, cut);
    }
}

fn land(m: &mut Match, cut: bool) {
    let Some(i) = m.intro.take() else { return };
    let g = m.src.game();
    let h = i.home;
    m.cam = Cam { y: rest(g, h.x, h.z, h.dist, h.yaw), ..h };
    let base = i.at_home.then(|| Vec3::new(h.x, world::ground(g, h.x, h.z), h.z));
    m.landed = Some(Landed { at: Instant::now(), base, dark: if cut { 1.0 } else { 0.0 } });
}

/// The HUD, drawn from shape `from` on, slides in from its edges, and the sign
/// over the base goes.
pub fn rise(ui: &egui::Ui, m: &mut Match, from: egui::layers::ShapeIdx) {
    let Some(l) = &m.landed else { return };
    let screen = ui.ctx().content_rect();
    let p = ui.painter().clone();
    let t = l.at.elapsed().as_secs_f32();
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
    if l.dark > 0.0 {
        p.rect_filled(screen, 0.0, theme::alpha(hex(0x0a1016), l.dark * (1.0 - sstep(0.0, 0.35, t))));
    }
    if let (Some(b), Some(c)) = (l.base, m.world.camera) {
        sign(&p, &c, b, screen, t + 0.45, SIGN + 0.45);
    }
    if t > SIGN {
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

fn sign(p: &egui::Painter, cam: &crate::view3d::Camera, base: Vec3, screen: Rect, t: f32, off: f32) {
    let u = unit(screen);
    let Some(foot) = cam.project(base + Vec3::Y * 9.0) else { return };
    popped(p, foot, t, 0.0, off, |p| {
        let c = foot - Vec2::new(0.0, 74.0 * u);
        let r = Rect::from_center_size(c, Vec2::new(178.0, 48.0) * u);
        theme::shadow(p, r, 24.0 * u, 4.0 * u, 18.0 * u, hexa(0x00000080));
        p.add(Shape::convex_polygon(vec![c + Vec2::new(-11.0, 22.0) * u, c + Vec2::new(11.0, 22.0) * u, c + Vec2::new(0.0, 38.0) * u], PAPER, Stroke::NONE));
        p.rect_filled(r, 24.0 * u, PAPER);
        // A house.
        let h = pos2(r.left() + 29.0 * u, c.y);
        p.add(Shape::convex_polygon(vec![h + Vec2::new(-12.0, 0.0) * u, h + Vec2::new(0.0, -11.0) * u, h + Vec2::new(12.0, 0.0) * u], hex(0x1f8f4e), Stroke::NONE));
        p.rect_filled(Rect::from_min_max(h + Vec2::new(-8.0, 0.0) * u, h + Vec2::new(8.0, 10.0) * u), 0.0, hex(0x1f8f4e));
        p.rect_filled(Rect::from_min_max(h + Vec2::new(-2.6, 3.0) * u, h + Vec2::new(2.6, 10.0) * u), 0.0, PAPER);
        txt("Your base", font(W::Black, 20.0 * u), INK).paint(p, pos2(r.left() + 52.0 * u, c.y), Align2::LEFT_CENTER);
    });
}

impl Intro {
    /// Draws the moment; returns how many things have made themselves heard.
    fn show(&self, p: &egui::Painter, plan: &Plan, cam: &crate::view3d::Camera, screen: Rect, g: &Game) -> usize {
        let t = self.t.min(plan.end);
        let u = unit(screen);
        let mut heard = 0;
        let mut hear = |on: f32, s: audio::Sfx| {
            if t >= on {
                heard += 1;
                if heard > self.heard && self.hold.is_none() {
                    audio::play(s);
                }
            }
        };
        let home = plan.legs.last().map_or(plan.end, |l| l.off);
        for (n, l) in plan.legs.iter().enumerate() {
            let off = plan.legs.get(n + 1).map_or(plan.end + 9.0, |l| l.off);
            match l.what {
                What::Title => self.title(p, t, if self.short { 1.75 } else { off + 0.1 }, screen, u),
                What::Stop(k) => {
                    let on = l.on - 0.5;
                    hear(on, audio::Sfx::Key);
                    self.stop(p, &self.cards[k], cam, t, on, off + 0.12, screen, u, g);
                }
                What::Fault | What::Home => {}
            }
        }
        if let Some(f) = &plan.front {
            let (on, grow) = plan.tear;
            hear(on, audio::Sfx::Collapse);
            f.draw(p, cam, screen, t - on, grow, 1.0 - sstep(home + 0.05, home + 0.55, t));
            let text = if self.short { on + 0.75 } else { on + 0.25 };
            for (k, (name, s)) in self.sides.iter().enumerate() {
                let n = s.starts.len() as f32;
                let mid = s.starts.iter().fold((0.0, 0.0), |a, b| (a.0 + b.0 / n, a.1 + b.1 / n));
                let Some(at) = cam.project(Vec3::new(mid.0, world::ground(g, mid.0, mid.1), mid.1)) else { continue };
                let inner = screen.shrink2(Vec2::new(90.0, 40.0) * u);
                let at = at.clamp(inner.min, inner.max);
                popped(p, at, t, on + 0.7 + k as f32 * 0.08, home + 0.25, |p| {
                    tag(p, at, name, s.col, u);
                });
            }
            self.banner(p, plan, cam, t, text, home + 0.2, screen, u);
        }
        if self.at_home {
            sign(p, cam, Vec3::new(self.home.x, world::ground(g, self.home.x, self.home.z), self.home.z), screen, t - (plan.end - 0.45), 9.0);
        }
        // Which part of it this is, and how to be rid of it.
        let a = sstep(0.5, 1.0, t) * (1.0 - sstep(home, home + 0.4, t));
        let mut q = p.clone();
        q.multiply_opacity(a);
        let hint = txt("Any key to skip", font(W::Semi, 13.0), Color32::WHITE);
        let s = hint.size(p.ctx());
        let r = Rect::from_min_size(screen.max - s - Vec2::new(44.0, 32.0), s + Vec2::new(26.0, 13.0));
        q.rect_filled(r, r.height() / 2.0, hexa(0x0a1016a0));
        hint.paint(&q, r.center(), Align2::CENTER_CENTER);
        heard
    }

    fn title(&self, p: &egui::Painter, t: f32, off: f32, screen: Rect, u: f32) {
        if t >= off {
            return;
        }
        let ctx = p.ctx();
        let c = pos2(screen.center().x, screen.top() + screen.height() * if self.short { 0.3 } else { 0.4 });
        let fade = sstep(0.0, 0.35, t) * (1.0 - sstep(off - 0.3, off, t));
        // Shade behind the letters, none at the edges.
        let dark = theme::alpha(hex(0x0a1420), 0.52 * fade);
        let band = Rect::from_center_size(c + Vec2::new(0.0, 34.0 * u), Vec2::new(screen.width(), 420.0 * u));
        theme::vgrad(p, band, 0.0, &[(0.0, Color32::TRANSPARENT), (0.32, dark), (0.66, dark), (1.0, Color32::TRANSPARENT)]);
        // Every letter drops in for itself.
        let name = self.name.to_uppercase();
        let mut size = 118.0 * u;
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
            let on = 0.15 + 0.42 * k as f32 / n;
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
        let y = c.y + size * 0.62 + 30.0 * u;
        let on = 0.85;
        popped(p, pos2(c.x, y), t, on, off, |p| {
            let line = theme::fit_line(txt(&self.line, font(W::Heavy, 25.0 * u), INK), screen.width() * 0.8, ctx);
            let r = Rect::from_center_size(pos2(c.x, y), line.size(ctx) + Vec2::new(52.0, 22.0) * u);
            theme::shadow(p, r, r.height() / 2.0, 5.0 * u, 18.0 * u, hexa(0x00000070));
            p.rect_filled(r, r.height() / 2.0, theme::GOLD);
            line.paint(p, r.center(), Align2::CENTER_CENTER);
        });
        if self.short {
            return;
        }
        popped(p, pos2(c.x, y + 58.0 * u), t, 1.35, off, |p| {
            let win = theme::fit_line(txt(&self.win, font(W::Bold, 19.0 * u), Color32::WHITE), screen.width() * 0.8, ctx);
            let head = txt("How you win", font(W::Heavy, 14.0 * u), INK);
            let (hs, ws) = (head.size(ctx), win.size(ctx));
            let x = c.x - (hs.x + 26.0 * u + 14.0 * u + ws.x) / 2.0;
            let r = Rect::from_min_size(pos2(x, y + 44.0 * u), Vec2::new(hs.x + 26.0 * u, 28.0 * u));
            p.rect_filled(r, 14.0 * u, Color32::WHITE);
            head.paint(p, r.center(), Align2::CENTER_CENTER);
            theme::paint_shadowed(p, &win, pos2(r.right() + 14.0 * u, r.center().y), Align2::LEFT_CENTER);
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn stop(&self, p: &egui::Painter, c: &Card, cam: &crate::view3d::Camera, t: f32, on: f32, off: f32, screen: Rect, u: f32, g: &Game) {
        if t < on - 0.4 || t > off {
            return;
        }
        let ctx = p.ctx();
        let foot: Vec<Vec3> = c.at.iter().map(|p| Vec3::new(p.x, world::ground(g, p.x, p.z), p.z)).collect();
        let gone = sstep(off - 0.25, off, t);
        // A ring on the ground round it, drawn as the camera settles.
        let k = sstep(on - 0.35, on + 0.35, t);
        for (n, q) in foot.iter().enumerate() {
            let r = if c.kind.is_some() { 9.5 } else { 13.0 } * (1.0 + 0.03 * (t * 4.0 + n as f32).sin());
            let ring: Vec<Pos2> = (0..=(48.0 * k) as usize).filter_map(|i| {
                let a = i as f32 / 48.0 * TAU - 1.2;
                let (x, z) = (q.x + a.cos() * r, q.z + a.sin() * r);
                // Level round a bridge, not down to the river.
                let y = if c.kind.is_some() { world::ground(g, x, z).max(q.y - 2.0) } else { q.y };
                cam.project(Vec3::new(x, y + 0.3, z))
            }).collect();
            for (w, col) in [(9.0, hexa(0x0a142090)), (5.0, theme::GOLD)] {
                p.add(Shape::line(ring.clone(), Stroke::new(w * u, theme::alpha(col, 1.0 - gone))));
            }
        }
        // Of two, the one on the card's side.
        let Some(site) = foot.iter().filter_map(|f| cam.project(*f + Vec3::Y * 5.0)).max_by(|a, b| a.x.total_cmp(&b.x)) else { return };
        // The card, right of what it is about.
        let w = 392.0 * u;
        let pad = 24.0 * u;
        let name = theme::fit_line(txt(&c.name, font(W::Black, 27.0 * u), INK), w - pad * 2.0 - 60.0 * u, ctx);
        let say = txt(&c.say, font(W::Regular, 17.0 * u), hex(0x4a5866)).width(w - pad * 2.0).rows(3);
        let does = txt(c.does, font(W::Bold, 16.0 * u), INK).width(w - pad * 2.0).rows(2);
        let mut h = pad + 50.0 * u;
        if !c.chips.is_empty() {
            h += 44.0 * u;
        }
        if !c.does.is_empty() {
            h += does.size(ctx).y + 10.0 * u;
        }
        h += say.size(ctx).y + pad;
        // Clear of the rings too.
        let right = foot.iter().filter_map(|f| cam.project(*f)).map(|p| p.x).fold(site.x, f32::max);
        let ring = 14.0 * screen.height() / (0.6115 * cam.distance);
        let x = (right + (ring + 40.0 * u).max(130.0 * u)).clamp(screen.left() + 40.0, screen.right() - w - 48.0 * u);
        let y = (site.y - h * 0.62).clamp(screen.top() + 40.0 * u, screen.bottom() - h - 70.0 * u);
        let r = Rect::from_min_size(pos2(x, y), Vec2::new(w, h));
        let hook = pos2(r.left() + 4.0, r.top() + (h * 0.62).min(h - 30.0 * u));
        popped(p, hook, t, on, off, |p| {
            // The string it hangs by.
            for (w, col) in [(7.0, hexa(0x0a142080)), (3.5, Color32::WHITE)] {
                p.line_segment([site, hook], Stroke::new(w * u, col));
            }
            p.circle_filled(site, 8.0 * u, Color32::WHITE);
            p.circle_filled(site, 4.5 * u, hex(0xe8862a));
            paper(p, r, u);
            let badge = r.min + Vec2::new(pad + 22.0 * u, pad + 16.0 * u);
            p.circle_filled(badge, 27.0 * u, theme::GOLD);
            p.circle_stroke(badge, 27.0 * u, Stroke::new(3.0 * u, INK));
            match c.kind {
                Some(k) => sites::mark(p, k, badge, 13.0 * u, Color32::WHITE),
                None => {
                    // A flag on the map.
                    p.line_segment([badge + Vec2::new(-7.0, -13.0) * u, badge + Vec2::new(-7.0, 14.0) * u], Stroke::new(3.0 * u, INK));
                    p.add(Shape::convex_polygon(vec![badge + Vec2::new(-6.0, -13.0) * u, badge + Vec2::new(12.0, -6.0) * u, badge + Vec2::new(-6.0, 1.0) * u], INK, Stroke::NONE));
                }
            }
            name.paint(p, pos2(badge.x + 40.0 * u, badge.y), Align2::LEFT_CENTER);
            let mut y = r.top() + pad + 54.0 * u;
            if !c.chips.is_empty() {
                let mut x = r.left() + pad;
                for (text, col) in &c.chips {
                    let t = txt(text, font(W::Heavy, 15.0 * u), Color32::WHITE);
                    let b = Rect::from_min_size(pos2(x, y), Vec2::new(t.size(ctx).x + 22.0 * u, 30.0 * u));
                    p.rect_filled(b, 15.0 * u, *col);
                    t.paint(p, b.center(), Align2::CENTER_CENTER);
                    x = b.right() + 7.0 * u;
                }
                y += 42.0 * u;
            }
            if !c.does.is_empty() {
                y = does.paint(p, pos2(r.left() + pad, y), Align2::LEFT_TOP).bottom() + 8.0 * u;
            }
            say.paint(p, pos2(r.left() + pad, y), Align2::LEFT_TOP);
        });
    }

    /// The line's name, in the corner where it covers the least.
    #[allow(clippy::too_many_arguments)]
    fn banner(&self, p: &egui::Painter, plan: &Plan, cam: &crate::view3d::Camera, t: f32, on: f32, off: f32, screen: Rect, u: f32) {
        if t < on || t > off || plan.fault.0.is_empty() {
            return;
        }
        let ctx = p.ctx();
        let w = 470.0 * u;
        let pad = 24.0 * u;
        let name = theme::fit_line(txt(&plan.fault.0, font(W::Black, 36.0 * u), INK), w - pad * 2.0, ctx);
        let line = txt(&plan.fault.1, font(W::Semi, 18.0 * u), hex(0x3f4d5b)).width(w - pad * 2.0).rows(3);
        let size = Vec2::new(w, pad * 2.0 + 24.0 * u + name.size(ctx).y + 6.0 * u + line.size(ctx).y);
        let inner = screen.shrink2(Vec2::new(44.0, 40.0) * u);
        // By where the camera will stand, so that it does not hop about.
        let still = plan.legs.iter().rev().nth(1).map(|l| l.pose.camera(screen)).unwrap_or(*cam);
        let busy: Vec<Pos2> = plan.front.iter().flat_map(|f| f.points()).filter_map(|q| still.project(q)).collect();
        let tags: Vec<Pos2> = self.sides.iter().flat_map(|s| {
            let n = s.1.starts.len() as f32;
            let mid = s.1.starts.iter().fold((0.0, 0.0), |a, b| (a.0 + b.0 / n, a.1 + b.1 / n));
            still.project(Vec3::new(mid.0, 0.0, mid.1))
        }).collect();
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

/* ---------- pictures for the developer ---------- */

struct Shots {
    dir: String,
    wait: u32,
    todo: Vec<(String, String)>,
    at: usize,
    n: u32,
    on: String,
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
        Shots { dir: dir.to_owned(), wait, todo: f.filter_map(|x| x.split_once('@')).map(|(m, t)| (m.to_owned(), t.to_owned())).collect(), at: 0, n: 0, on: String::new() }
    });
    ctx.request_repaint();
    let Some((map, when)) = s.todo.get(s.at).cloned() else { std::process::exit(0) };
    let short = when.starts_with('s') && when[1..].parse::<f32>().is_ok();
    let key = format!("{map}{short}");
    if s.on != key {
        s.on = key;
        s.n = 0;
        if app.launch(crate::menu::Setup::new(&map)).is_err() {
            s.at += 1;
            return;
        }
        if let Some(m) = &mut app.m {
            m.quiet = true;
            m.intro = Intro::new(m, short, false);
        }
    }
    let Some(m) = &mut app.m else { return };
    if let Some(i) = &mut m.intro {
        let want = if short { when[1..].parse().ok() } else { i.moment(&when) };
        i.hold = Some(want.unwrap_or(0.0));
        if when == "land" && s.n == 3 {
            i.hold = None;
            i.t = 1e4;
        }
    }
    s.n += 1;
    // One picture late, or it shows the moment before.
    if s.n == s.wait {
        let file = format!("{}/{:02}_{map}_{when}.jpg", s.dir, s.at);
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
        if when == "land" {
            s.on.clear();
        }
    }
}
