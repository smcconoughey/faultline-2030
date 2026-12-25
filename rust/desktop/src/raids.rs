//! A night raid (`raid.rs` in the core) as both sides see it: the lights go
//! out, flares, men running up the ramp, the pickup point and its clock, the
//! prisoner. All of it is read off the raid itself, so it is right after a
//! jump in a replay too.
use crate::fx::{Fx, Kind};
use crate::strikes::View;
use crate::{cat, gait, theme, view3d, Match, MsgKind};
use eframe::egui::{self, pos2, Align2, Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};
use faultline_core::sim::raid::{Beat, Raid, Stage, GROUND, HOLD, WAIT};
use faultline_core::{DamageKind, Entity, EntityId, GameEvent, TICKS_PER_SECOND};
use glam::{Mat4, Vec3};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

const TPS: f32 = TICKS_PER_SECOND as f32;
/// Seconds without lights, and how long they take to go and to come back.
const DARK: f32 = 15.0;
const FADE: f32 = 1.1;
/// The Chinook is down with its ramp out this long after it arrived.
const DOWN: f32 = 1.3;

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Each building's own moment while the power goes, 0..1.
fn turn(id: EntityId) -> f32 {
    ((id as u32).wrapping_mul(0x9E37_79B1) >> 16) as f32 / 65536.0
}

/// One of the men on the way up the ramp: the rules have him aboard already.
struct Runner {
    id: EntityId,
    owner: usize,
    craft: EntityId,
    from: Vec3,
    t0: f32,
    t1: f32,
    rot: f32,
    gait: gait::Gait,
}

/// A runner to draw: model, owner, where, pose.
pub struct Running {
    pub model: usize,
    pub owner: usize,
    pub base: Mat4,
    pub pose: gait::Pose,
}

#[derive(Default)]
pub struct Staging {
    /// Places without power: x, z, radius, how far gone.
    nights: Vec<[f32; 4]>,
    /// Buildings whose fuses have gone, until the raid is over.
    blown: Vec<EntityId>,
    /// Where each man at the pickup point was last seen.
    was: HashMap<EntityId, Vec3>,
    runners: Vec<Runner>,
    /// Helicopters dropping flares: since when, and where they were a frame ago.
    flares: HashMap<EntityId, (f32, Vec3)>,
}

impl Staging {
    pub fn frame(&mut self, fx: &mut Fx, v: &View, events: &[GameEvent], dt: f32, night: f32) {
        self.nights.clear();
        let now = v.now;
        for r in &v.g.raids {
            let (x, z) = (r.at.0 as f32 / 1000.0, r.at.1 as f32 / 1000.0);
            let at = Vec3::new(x, (v.ground)(x, z), z);
            let own = v.team == u8::MAX || v.g.players.get(r.owner).is_some_and(|p| p.team == v.team);
            let t = now - r.called as f32 / TPS;
            if t < DARK && (own || (v.sees)(x, z)) {
                let reach = cat::power("nightraid").map_or(16.0, |d| cat::n(d, "r")) as f32;
                // It runs out from the middle, street by street.
                self.nights.push([x, z, reach * 1.55 * (0.45 + 0.55 * smooth(0.0, FADE, t)), smooth(0.0, FADE, t) * (1.0 - smooth(DARK - 0.8, DARK, t))]);
            }
            if t < FADE + 0.4 {
                self.fuses(fx, v, r, t, own);
            }
            self.pickup(fx, v, r, at, own, dt, night);
        }
        if v.g.raids.is_empty() {
            self.blown.clear();
            self.was.clear();
        }
        self.decoys(fx, v, events, dt, night);
        self.runners.retain(|r| now < r.t1 && now >= r.t0 - 1.0);
    }

    /// Fuses go: a short blue-white arc at one building after another.
    fn fuses(&mut self, fx: &mut Fx, v: &View, r: &Raid, t: f32, own: bool) {
        for e in v.g.entities.values().filter(|e| e.emp_ticks > 0 && !self.blown.contains(&e.id)).collect::<Vec<_>>() {
            let (x, z) = (e.x as f32 / 1000.0, e.z as f32 / 1000.0);
            if (x - r.at.0 as f32 / 1000.0).hypot(z - r.at.1 as f32 / 1000.0) > 40.0 || turn(e.id) > t / FADE {
                continue;
            }
            self.blown.push(e.id);
            if self.blown.len() > 7 || !(own || (v.sees)(x, z)) {
                continue;
            }
            fx.open = own;
            let size = cat::def_of(e).map_or(2.0, |d| cat::n(d, "size")) as f32;
            let a = turn(e.id) * 91.0;
            let p = Vec3::new(x + a.sin() * size * 0.75, (v.ground)(x, z) + fx.rnd(1.0, 2.2), z + a.cos() * size * 0.75);
            fx.star(p, 1.5, 0.09, [0.75, 0.95, 1.5]);
            fx.glow(p, Vec3::ZERO, 0.28, 1.4, 0.3, [0.5, 0.75, 1.7], 0.8);
            for _ in 0..9 {
                let j = Vec3::new(fx.rnd(-2.6, 2.6), fx.rnd(0.5, 3.6), fx.rnd(-2.6, 2.6));
                let l = fx.rnd(0.4, 0.9);
                fx.emit(Kind::Streak, p, j, l, 0.06, 0.04, [1.7, 1.4, 0.9], 0.9, -9.0, 0.4);
            }
            fx.smoke(p, Vec3::new(0.4, 0.9, 0.2), 2.4, 0.4, 2.0, [0.3, 0.3, 0.31], 0.4, 0.1, 0.8);
            fx.open = false;
        }
    }

    /// The pickup point, and the men on their way aboard.
    fn pickup(&mut self, fx: &mut Fx, v: &View, r: &Raid, at: Vec3, own: bool, dt: f32, night: f32) {
        let now = v.now;
        if matches!(r.stage, Stage::Ground | Stage::Return | Stage::Boarding) {
            // An infrared strobe, for those with goggles on: ours.
            let beat = (now * 0.9).fract();
            if own && (beat < 0.07 || (0.16..0.23).contains(&beat)) {
                let p = at + Vec3::Y * 0.35;
                fx.dot(p, [1.5, 2.4, 1.7], 0.85);
                fx.dot(p, [0.35, 0.8, 0.45], 2.6);
                if night > 0.0 {
                    fx.shine.push(([p.x, p.y + 1.2, p.z, 9.0], [3.0 * night, 5.5 * night, 3.6 * night, 4.0 * night]));
                }
            }
            // Smoke only once it is on its way: everybody can see that.
            let coming = r.pickup.is_some_and(|p| p as f32 / TPS - now < 8.0);
            if coming && (own || (v.sees)(at.x, at.z)) {
                fx.open = own;
                for _ in 0..fx.often(dt * 9.0) {
                    let j = Vec3::new(fx.rnd(0.5, 1.3), fx.rnd(0.9, 1.7), fx.rnd(-0.1, 0.5));
                    let (l, s) = (fx.rnd(2.6, 4.2), fx.rnd(1.8, 3.0));
                    fx.smoke(at + Vec3::Y * 0.2, j, l, 0.25, s, [0.36, 0.62, 0.42], 0.5, 0.15, 0.5);
                }
                fx.open = false;
            }
        }
        let Some(craft) = r.chinook.filter(|_| matches!(r.stage, Stage::Return | Stage::Boarding | Stage::Out)) else { return };
        for &id in &r.team {
            let Some(e) = v.g.entities.get(&id) else { continue };
            match e.inside {
                None => {
                    if let Some(p) = (v.drawn)(id) {
                        self.was.insert(id, p);
                    }
                }
                Some(c) if c == craft => {
                    let Some(from) = self.was.remove(&id).filter(|_| own || (v.sees)(at.x, at.z)) else { continue };
                    let ready = r.since as f32 / TPS + DOWN;
                    let far = (from.x - at.x).hypot(from.z - at.z);
                    self.runners.push(Runner { id, owner: e.owner, craft, from, t0: now, t1: (now + far / 5.2).max(ready).min(now + 1.6).max(now + 0.4), rot: 0.0, gait: gait::Gait::default() });
                }
                Some(_) => {}
            }
        }
    }

    /// Shot at, its helicopters throw flares out to both sides.
    fn decoys(&mut self, fx: &mut Fx, v: &View, events: &[GameEvent], dt: f32, night: f32) {
        let now = v.now;
        for e in events {
            let GameEvent::Fired { target, kind, .. } = e else { continue };
            if !v.g.raids.iter().any(|r| r.chinook == Some(*target) || r.birds.contains(target)) {
                continue;
            }
            let rest = if *kind == DamageKind::Missile { 1.6 } else { 4.0 };
            if self.flares.get(target).is_none_or(|f| now - f.0 > rest) {
                if let Some(p) = (v.drawn)(*target) {
                    self.flares.insert(*target, (now, p));
                }
            }
        }
        self.flares.retain(|_, f| (0.0..4.5).contains(&(now - f.0)));
        for (&id, f) in &mut self.flares {
            let Some(p) = (v.drawn)(id).filter(|_| now - f.0 < 0.8) else { continue };
            let went = if dt > 0.0 { (p - f.1) / dt } else { Vec3::ZERO };
            f.1 = p;
            if !(v.sees)(p.x, p.z) {
                continue;
            }
            let way = went.clamp_length_max(25.0);
            let side = Vec3::new(way.z, 0.0, -way.x).normalize_or(Vec3::X);
            for k in 0..fx.often(dt * 20.0) {
                let out = if (k + (now * 11.0) as usize) % 2 == 0 { side } else { -side };
                let j = way * 0.5 + out * fx.rnd(6.0, 13.0) + Vec3::Y * fx.rnd(-1.0, 3.5);
                let l = fx.rnd(1.0, 1.7);
                fx.emit(Kind::Glow, p, j, l, 1.0, 0.45, [2.4, 1.9, 1.3], 1.0, -7.0, 0.8);
                fx.smoke(p, j * 0.85, l * 1.7, 0.3, 1.7, [0.9, 0.9, 0.9], 0.42, -4.5, 1.0);
            }
            if night > 0.0 {
                fx.shine.push(([p.x, p.y - 1.0, p.z, 34.0], [30.0 * night, 24.0 * night, 15.0 * night, 24.0 * night]));
            }
        }
    }

    /// Where the power is cut, for the lights in the picture.
    pub fn dark(&self) -> [[f32; 4]; 2] {
        std::array::from_fn(|i| self.nights.get(i).copied().unwrap_or([0.0, 0.0, 1.0, 0.0]))
    }

    /// A building of the raided side with its own lights out.
    pub fn unlit(&self, e: &Entity) -> bool {
        e.emp_ticks > 0 && self.nights.iter().any(|n| (e.x as f32 / 1000.0 - n[0]).hypot(e.z as f32 / 1000.0 - n[1]) < 42.0 && turn(e.id) * 0.95 < n[3])
    }

    /// The men running for the ramp now.
    pub fn running(&mut self, now: f32, time: f32, dt: f32, scale: f32, ramp: impl Fn(EntityId) -> Option<Vec3>, ground: impl Fn(f32, f32) -> f32, model: impl Fn(EntityId) -> Option<usize>) -> Vec<Running> {
        let mut out = Vec::new();
        for r in &mut self.runners {
            let (Some(to), Some(mi)) = (ramp(r.craft), model(r.id)) else { continue };
            let k = ((now - r.t0) / (r.t1 - r.t0).max(0.1)).clamp(0.0, 1.0);
            let (x, z) = (r.from.x + (to.x - r.from.x) * k, r.from.z + (to.z - r.from.z) * k);
            r.rot = (to.x - r.from.x).atan2(to.z - r.from.z);
            let (x, z) = r.gait.glide(x, z, time);
            let floor = ground(x, z);
            // The last steps are up the ramp.
            let y = floor + (to.y - floor).clamp(0.0, 1.2) * smooth(0.8, 1.0, k);
            let Some(rig) = gait::rig(mi) else { continue };
            let pose = r.gait.pose(rig, &gait::Doing::stroll(r.id as u32, r.rot, scale), time, dt);
            out.push(Running { model: mi, owner: r.owner, base: crate::people::place(x, y, z, r.rot, scale), pose });
        }
        out
    }
}

/// How high its Chinook is now that it waits for the men, if it does: down
/// on its wheels, or hovering with the ramp out where a building is in the way.
pub fn waiting(g: &faultline_core::Game, e: &Entity) -> Option<f32> {
    if !e.tac.raid || !g.raids.iter().any(|r| r.stage == Stage::Boarding && r.chinook == Some(e.id)) {
        return None;
    }
    let tight = g.entities.values().any(|b| b.kind == faultline_core::EntityKind::Building && ((b.x - e.x) as f32).hypot((b.z - e.z) as f32) < 5500.0 + cat::def_of(b).map_or(2.0, |d| cat::n(d, "size")) as f32 * 700.0);
    Some(if tight { 3.4 } else { 0.05 })
}

/// Seconds until our own commander is free again.
pub fn captive_secs(m: &Match) -> u64 {
    m.me_player().captive_until.saturating_sub(m.game().tick).div_ceil(u64::from(TICKS_PER_SECOND))
}

pub fn on_event(m: &mut Match, ev: &GameEvent) {
    let GameEvent::Raid { owner, at, beat } = ev else { return };
    let ours = |m: &Match, o: usize| o == m.me && !m.spectate;
    let mine = ours(m, *owner);
    match *beat {
        Beat::Return { .. } if mine => {
            m.msg("The Chinook is on its way back. Get your men to the pickup point.", MsgKind::Info, None);
            m.alert_ping(at.0, at.1, theme::sig(0x66ff99));
        }
        Beat::Lost { .. } if mine => m.msg("The Chinook was shot down. Nobody is coming for the men on the ground.", MsgKind::Warn, None),
        Beat::Holding { victim, .. } => {
            if mine {
                m.msg_every(10, "Your raiders are at the headquarters. Hold it for 8 seconds.", MsgKind::Info, "raidhold");
            } else if ours(m, victim) {
                m.msg_every(10, "Raiders at your headquarters! Drive them off within 8 seconds.", MsgKind::Warn, "raidhold");
                m.alert_ping(at.0, at.1, theme::sig(0xff4030));
            }
        }
        Beat::Prisoner { victim } => {
            if mine {
                m.msg("Your raiders have the enemy commander. Get them on the Chinook.", MsgKind::Good, None);
            } else if ours(m, victim) {
                m.msg("Your commander was taken. Shoot down the Chinook before it leaves the map.", MsgKind::Warn, None);
                m.alert_ping(at.0, at.1, theme::sig(0xff4030));
            }
        }
        Beat::Captive { victim, .. } => {
            if mine {
                m.msg("Prisoner out: $1,500, and that enemy has no powers for 90 seconds.", MsgKind::Good, None);
            } else if ours(m, victim) {
                m.msg("Your commander is a prisoner. You have no powers for 90 seconds.", MsgKind::Warn, None);
            }
        }
        Beat::Home { men } if mine => m.msg(&format!("The raid is home. Soldiers brought back: {men}, each one rank up."), MsgKind::Good, None),
        _ => {}
    }
}

/* ---------- on the screen ---------- */

const OURS: Color32 = theme::hex(0x7fe0a0);
const THEIRS: Color32 = theme::hex(0xff6a50);

/// The clock of the reinforcement pads: a ring filling up, seconds or `text`
/// inside, and what it is for below.
fn dial(p: &Painter, c: Pos2, k: f32, text: &str, label: &str, col: Color32) {
    let r = 14.0;
    p.circle_filled(c, r + 3.0, theme::hexa(0x080c11d8));
    p.circle_stroke(c, r, Stroke::new(3.0, theme::hexa(0xffffff26)));
    let k = k.clamp(0.0, 1.0);
    let n = (k * 40.0).ceil() as usize;
    if n > 0 {
        let arc = (0..=n).map(|i| {
            let a = (i as f32 / 40.0).min(k) * TAU - PI / 2.0;
            c + Vec2::new(a.cos(), a.sin()) * r
        });
        p.add(Shape::line(arc.collect(), Stroke::new(3.0, col)));
    }
    theme::txt(text, theme::font(theme::W::Bold, 11.0), col).paint(p, c, Align2::CENTER_CENTER);
    theme::paint_shadowed(p, &theme::txt(label, theme::font(theme::W::Bold, 11.0), col).spaced(0.08).upper(), c + Vec2::new(0.0, r + 6.0), Align2::CENTER_TOP);
}

/// A closed padlock.
fn lock(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let bow = (0..=12).map(|i| {
        let a = PI + i as f32 / 12.0 * PI;
        c + Vec2::new(a.cos() * s * 0.3, a.sin() * s * 0.34 - s * 0.12)
    });
    p.add(Shape::line(bow.collect(), Stroke::new(s * 0.14, col)));
    p.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, s * 0.2), Vec2::new(s * 0.9, s * 0.62)), s * 0.1, col);
    p.circle_filled(c + Vec2::new(0.0, s * 0.2), s * 0.1, theme::hexa(0x080c11ff));
}

/// Clocks and signs of the raids both sides may know of.
pub fn draw(m: &Match, p: &Painter, cam: &view3d::Camera, ground: impl Fn(f32, f32) -> f32) {
    let g = m.game();
    let team = m.team();
    let left = |until: u64| until.saturating_sub(g.tick).div_ceil(u64::from(TICKS_PER_SECOND));
    let place = |x: i32, z: i32, up: f32| {
        let (x, z) = (x as f32 / 1000.0, z as f32 / 1000.0);
        cam.project(Vec3::new(x, ground(x, z) + up, z)).filter(|q| p.clip_rect().contains(*q))
    };
    let mut lines: Vec<(Color32, String, String)> = Vec::new();
    for r in &g.raids {
        let ours = m.spectate || g.players.get(r.owner).is_some_and(|q| q.team == team);
        let pad = Vec2::new(0.0, 34.0);
        match r.stage {
            Stage::Ground | Stage::Return if ours => {
                if let (Some(at), Some(due)) = (place(r.at.0, r.at.1, 0.0), r.pickup) {
                    let gone = 1.0 - due.saturating_sub(g.tick) as f32 / GROUND as f32;
                    dial(p, at + pad, gone, &left(due).to_string(), "Pickup", OURS);
                }
            }
            Stage::Boarding if ours => {
                if let Some(at) = place(r.at.0, r.at.1, 0.0) {
                    let alive: Vec<_> = r.team.iter().filter_map(|id| g.entities.get(id)).filter(|e| e.hp > 0).collect();
                    let aboard = alive.iter().filter(|e| e.inside.is_some() && e.inside == r.chinook).count();
                    let k = (g.tick - r.since) as f32 / (2 * WAIT) as f32;
                    dial(p, at + pad, k, &format!("{aboard}/{}", alive.len()), "Boarding", OURS);
                }
            }
            _ => {}
        }
        if let Some((hq, n)) = r.held {
            if let Some(b) = g.entities.get(&hq) {
                let robbed = g.players.get(b.owner).is_some_and(|q| q.team == team) && !m.spectate;
                if ours || robbed {
                    let (col, what) = if robbed { (THEIRS, "Drive them off") } else { (OURS, "Hold it") };
                    if let Some(at) = place(b.x, b.z, 6.0) {
                        dial(p, at, n as f32 / HOLD as f32, &(HOLD.saturating_sub(n)).div_ceil(TICKS_PER_SECOND).to_string(), what, col);
                    }
                }
            }
        }
        if let Some(victim) = r.prisoner {
            let robbed = !m.spectate && g.players.get(victim).is_some_and(|q| q.team == team);
            if !(ours || robbed) {
                continue;
            }
            let col = if robbed { THEIRS } else { OURS };
            // Over the Chinook once one of them is in it, before that over the men.
            let man = r.team.iter().filter_map(|id| g.entities.get(id)).find(|e| e.hp > 0 && (e.inside.is_none() || e.inside == r.chinook));
            let holder = man.and_then(|e| e.inside.and_then(|c| g.entities.get(&c)).or(Some(e)));
            if let Some(e) = holder.filter(|e| ours || g.sees(team, e)) {
                let up = if faultline_core::airborne(e) { 13.0 } else { 3.6 };
                if let Some(at) = place(e.x, e.z, up) {
                    p.circle_filled(at, 13.0, theme::hexa(0x080c11d8));
                    p.circle_stroke(at, 12.0, Stroke::new(2.0, col));
                    lock(p, at - Vec2::new(0.0, 1.0), 13.0, col);
                }
            }
            let what = if robbed { "Your commander is taken" } else { "Enemy commander taken" };
            let more = match (robbed, r.stage) {
                (true, _) => "Stop the Chinook".to_owned(),
                (false, Stage::Ground | Stage::Return) => format!("Chinook in {}", theme::clock(left(r.pickup.unwrap_or(g.tick)) as f64)),
                (false, Stage::Boarding) => "Boarding".to_owned(),
                _ => "On the way out".to_owned(),
            };
            lines.push((col, what.to_owned(), more));
        }
    }
    for (i, q) in g.players.iter().enumerate().filter(|(_, q)| q.captive_until > g.tick) {
        let robbed = !m.spectate && q.team == team;
        let name = m.seats.get(i).map_or("", |s| s.name.as_str());
        let mine = i == m.me && !m.spectate;
        let what = if mine { "Your commander is a prisoner".to_owned() } else { format!("Commander of {name} captured") };
        lines.push((if robbed { THEIRS } else { OURS }, what, format!("Powers locked {}", theme::clock(left(q.captive_until) as f64))));
    }
    let mut y = p.clip_rect().top() + 100.0;
    for (col, what, more) in lines {
        let ctx = p.ctx();
        let a = theme::txt(&what, theme::font(theme::W::Bold, 14.0), theme::TX).spaced(0.06);
        let b = theme::txt(&more, theme::font(theme::W::Bold, 14.0), col).spaced(0.06);
        let (sa, sb) = (a.size(ctx), b.size(ctx));
        let r = Rect::from_min_size(pos2(p.clip_rect().center().x - (sa.x + sb.x + 74.0) / 2.0, y), Vec2::new(sa.x + sb.x + 74.0, 32.0));
        p.rect_filled(r, 0.0, theme::hexa(0x0b1016e0));
        p.rect_filled(Rect::from_min_size(r.min, Vec2::new(3.0, r.height())), 0.0, col);
        p.rect_stroke(r, 0.0, Stroke::new(1.0, theme::alpha(col, 0.35)), StrokeKind::Inside);
        lock(p, pos2(r.left() + 22.0, r.center().y), 15.0, col);
        a.paint(p, pos2(r.left() + 40.0, r.center().y), Align2::LEFT_CENTER);
        b.paint(p, pos2(r.right() - 14.0, r.center().y), Align2::RIGHT_CENTER);
        y = r.bottom() + 6.0;
    }
}
