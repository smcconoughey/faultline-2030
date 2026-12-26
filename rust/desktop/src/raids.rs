//! A night raid (`raid.rs` in the core) as both sides see it: the lights go
//! out, flares, men running up the ramp, the pickup point and its clock, the
//! prisoner. All of it is read off the raid itself, so it is right after a
//! jump in a replay too.
use crate::fx::{Fx, Kind};
use crate::strikes::View;
use crate::{cat, gait, theme, view3d, Match, MsgKind};
use eframe::egui::{Align2, Color32, Painter, Pos2, Shape, Stroke, Vec2};
use faultline_core::sim::raid::{Beat, Raid, Stage, GROUND, HOLD, WAIT};
use faultline_core::{DamageKind, Entity, EntityId, GameEvent, TICKS_PER_SECOND};
use glam::{Mat4, Vec2 as Flat, Vec3};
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
    rot: Option<f32>,
    /// Top of his helmet when last drawn.
    head: Option<Vec3>,
    gait: gait::Gait,
}

/// From where a man stands to the ramp, round the outside of the hull.
fn way(from: Flat, ramp: Flat, mid: Flat) -> [Flat; 4] {
    let half = (ramp - mid).length().max(1.0);
    let aft = (ramp - mid) / half;
    let side = Flat::new(-aft.y, aft.x);
    let (along, off) = ((from - ramp).dot(aft), (from - ramp).dot(side));
    if along > 0.0 {
        return [from, from, from, ramp];
    }
    let clear = half * 0.6;
    let side = if off < 0.0 { -side } else { side };
    let out = if off.abs() < clear && along > -2.4 * half { ramp + aft * along + side * clear } else { from };
    [from, out, ramp + aft * half * 0.4 + side * clear * 0.7, ramp]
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
    /// By day a few of them smoke for as long as the power is gone.
    fumes: Vec<Vec3>,
    /// Where each man at the pickup point was last seen.
    was: HashMap<EntityId, Vec3>,
    runners: Vec<Runner>,
    /// Helicopters dropping flares: since when, and where they were a frame ago.
    flares: HashMap<EntityId, (f32, Vec3)>,
}

/// Helicopters that carry flares themselves.
pub fn throws(e: &Entity) -> bool {
    cat::def_of(e).is_some_and(|d| cat::n(d, "flares") > 0.0)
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
                self.fuses(fx, v, r, t);
            }
            if t < DARK && night <= 0.0 {
                self.smoulder(fx, dt);
            }
            self.pickup(fx, v, r, at, own, dt, night);
            if own && night > 0.0 && r.stage == Stage::Boarding {
                self.helmets(fx, v, r);
            }
        }
        if v.g.raids.is_empty() {
            self.blown.clear();
            self.fumes.clear();
            self.was.clear();
        }
        self.decoys(fx, v, events, dt, night);
        self.runners.retain(|r| now < r.t1 && now >= r.t0 - 1.0);
    }

    /// Fuses go: a short blue-white arc at one building after another.
    fn fuses(&mut self, fx: &mut Fx, v: &View, r: &Raid, t: f32) {
        for e in v.g.entities.values().filter(|e| e.emp_ticks > 0 && !self.blown.contains(&e.id)).collect::<Vec<_>>() {
            let (x, z) = (e.x as f32 / 1000.0, e.z as f32 / 1000.0);
            if (x - r.at.0 as f32 / 1000.0).hypot(z - r.at.1 as f32 / 1000.0) > 40.0 || turn(e.id) > t / FADE {
                continue;
            }
            self.blown.push(e.id);
            // Not even its own side learns of a building this way.
            if self.blown.len() > 7 || !(v.sees)(x, z) {
                continue;
            }
            let size = cat::def_of(e).map_or(2.0, |d| cat::n(d, "size")) as f32;
            let a = turn(e.id) * 91.0;
            let p = Vec3::new(x + a.sin() * size * 0.75, (v.ground)(x, z) + fx.rnd(1.0, 2.2), z + a.cos() * size * 0.75);
            if self.fumes.len() < 4 {
                self.fumes.push(p);
            }
            fx.star(p, 1.5, 0.09, [0.75, 0.95, 1.5]);
            fx.glow(p, Vec3::ZERO, 0.28, 1.4, 0.3, [0.5, 0.75, 1.7], 0.8);
            for _ in 0..9 {
                let j = Vec3::new(fx.rnd(-2.6, 2.6), fx.rnd(0.5, 3.6), fx.rnd(-2.6, 2.6));
                let l = fx.rnd(0.4, 0.9);
                fx.emit(Kind::Streak, p, j, l, 0.06, 0.04, [1.7, 1.4, 0.9], 0.9, -9.0, 0.4);
            }
            fx.smoke(p, Vec3::new(0.4, 0.9, 0.2), 2.4, 0.4, 2.0, [0.3, 0.3, 0.31], 0.4, 0.1, 0.8);
        }
    }

    /// Burnt-out transformers: in daylight nobody would notice the lamps alone.
    fn smoulder(&self, fx: &mut Fx, dt: f32) {
        for &p in &self.fumes {
            // High enough to clear the roof next to it.
            for _ in 0..fx.often(dt * 6.0) {
                let j = Vec3::new(fx.rnd(0.9, 1.9), fx.rnd(3.4, 4.8), fx.rnd(0.0, 0.7));
                let (l, s, c) = (fx.rnd(3.6, 5.6), fx.rnd(3.6, 5.6), fx.rnd(0.1, 0.17));
                fx.smoke(p + Vec3::Y * 0.8, j, l, 0.9, s, [c, c * 0.97, c * 0.95], 0.7, 0.25, 0.3);
            }
            for _ in 0..fx.often(dt * 1.3) {
                fx.star(p, 2.2, 0.08, [1.5, 1.9, 3.0]);
                for _ in 0..7 {
                    let j = Vec3::new(fx.rnd(-3.0, 3.0), fx.rnd(0.5, 4.0), fx.rnd(-3.0, 3.0));
                    let l = fx.rnd(0.4, 0.9);
                    fx.emit(Kind::Streak, p, j, l, 0.08, 0.05, [3.4, 2.8, 1.8], 1.0, -9.0, 0.4);
                }
            }
        }
    }

    /// The pickup point, and the men on their way aboard.
    fn pickup(&mut self, fx: &mut Fx, v: &View, r: &Raid, at: Vec3, own: bool, dt: f32, night: f32) {
        let now = v.now;
        if matches!(r.stage, Stage::Ground | Stage::Return | Stage::Boarding) && waiters(v.g, r) > 0 {
            // An infrared strobe, for those with goggles on: ours.
            let beat = (now * 0.9).fract();
            if own {
                // Between its blinks a chemlight marks the spot. Its glow lies on the
                // ground: a wide sprite this low would be cut off in a straight line.
                fx.dot(at + Vec3::Y * 0.4, [0.7, 1.7, 0.95], 0.34);
                if night > 0.0 {
                    fx.shine.push(([at.x, at.y + 1.0, at.z, 6.0], [0.6 * night, 1.5 * night, 0.85 * night, 1.1 * night]));
                }
            }
            if own && (beat < 0.07 || (0.16..0.23).contains(&beat)) {
                let p = at + Vec3::Y * 0.75;
                fx.dot(p, [1.5, 2.4, 1.7], 0.45);
                fx.dot(p, [0.5, 1.1, 0.65], 0.9);
                if night > 0.0 {
                    fx.shine.push(([p.x, p.y + 0.8, p.z, 9.0], [3.0 * night, 5.5 * night, 3.6 * night, 4.0 * night]));
                }
            }
            // By day a little smoke once it is on its way: everybody can see that.
            let coming = night <= 0.0 && r.pickup.is_some_and(|p| p as f32 / TPS - now < 8.0);
            if coming && (own || (v.sees)(at.x, at.z)) {
                fx.open = own;
                for _ in 0..fx.often(dt * 9.0) {
                    let j = Vec3::new(fx.rnd(0.9, 2.1), fx.rnd(0.8, 1.9), fx.rnd(-0.2, 0.7));
                    let (l, s) = (fx.rnd(3.0, 5.2), fx.rnd(1.4, 3.2));
                    let c = fx.rnd(0.0, 1.0);
                    fx.smoke(at + Vec3::Y * 0.15, j, l, 0.16, s, [0.42 + 0.14 * c, 0.58 + 0.06 * c, 0.44 + 0.13 * c], 0.3, 0.12, 0.45);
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
                    self.runners.push(Runner { id, owner: e.owner, craft, from, t0: now, t1: (now + (far + 3.0) / 5.5).max(ready).min(now + 1.6).max(now + 0.4), rot: None, head: None, gait: gait::Gait::default() });
                }
                Some(_) => {}
            }
        }
    }

    /// A tiny strobe on every helmet while they go aboard, or nobody would
    /// see dark men on dark ground.
    fn helmets(&self, fx: &mut Fx, v: &View, r: &Raid) {
        let tall = 1.85 * crate::prefs::unit_scale();
        let afoot = r.team.iter().filter(|id| v.g.entities.get(id).is_some_and(|e| e.hp > 0 && e.inside.is_none())).filter_map(|&id| Some((id, (v.drawn)(id)? + Vec3::Y * tall)));
        let running = self.runners.iter().filter(|q| r.team.contains(&q.id)).filter_map(|q| Some((q.id, q.head?)));
        for (id, p) in afoot.chain(running) {
            if (v.now * 1.7 + turn(id)).fract() < 0.25 {
                fx.dot(p, [1.2, 2.6, 1.4], 0.13);
                fx.dot(p, [0.2, 0.55, 0.28], 0.36);
            }
        }
    }

    /// Shot at, its helicopters throw flares out to both sides, and so do those
    /// with flares of their own when these draw off a missile.
    fn decoys(&mut self, fx: &mut Fx, v: &View, events: &[GameEvent], dt: f32, night: f32) {
        let now = v.now;
        for e in events {
            if let GameEvent::Intercepted { id, .. } = e {
                if let Some(p) = (v.drawn)(*id).filter(|_| v.g.entities.get(id).is_some_and(throws)) {
                    self.flares.insert(*id, (now, p));
                }
            }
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
                // A white-hot point in its own glare.
                fx.emit(Kind::Glow, p, j, l, 0.5, 0.3, [4.2, 3.6, 2.8], 1.0, -7.0, 0.8);
                fx.emit(Kind::Glow, p, j, l, 3.0, 1.6, [1.5, 1.0, 0.55], 0.5, -7.0, 0.8);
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
    pub fn running(&mut self, now: f32, time: f32, dt: f32, scale: f32, ramp: impl Fn(EntityId) -> Option<(Vec3, Flat)>, ground: impl Fn(f32, f32) -> f32, model: impl Fn(EntityId) -> Option<usize>) -> Vec<Running> {
        let mut out = Vec::new();
        for r in &mut self.runners {
            let (Some((to, mid)), Some(mi)) = (ramp(r.craft), model(r.id)) else { continue };
            let k = ((now - r.t0) / (r.t1 - r.t0).max(0.1)).clamp(0.0, 1.0);
            let way = way(Flat::new(r.from.x, r.from.z), Flat::new(to.x, to.z), mid);
            let mut gone = k * way.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>();
            let (mut at, mut ahead) = (way[3], way[3] - way[2]);
            for w in way.windows(2) {
                let leg = w[0].distance(w[1]);
                if gone < leg {
                    (at, ahead) = (w[0] + (w[1] - w[0]) * (gone / leg), w[1] - w[0]);
                    break;
                }
                gone -= leg;
            }
            // He leans into the corners instead of snapping round.
            let goal = ahead.x.atan2(ahead.y);
            let rot = r.rot.map_or(goal, |was| was + ((goal - was + PI).rem_euclid(TAU) - PI) * (1.0 - (-dt * 14.0).exp()));
            r.rot = Some(rot);
            let (x, z) = r.gait.glide(at.x, at.y, time);
            let floor = ground(x, z);
            // The last steps are up the ramp; `to` is the edge the ropes hang from, far above it.
            let y = floor + (to.y - floor).clamp(0.0, 0.3) * smooth(0.85, 1.0, k);
            let Some(rig) = gait::rig(mi) else { continue };
            let pose = r.gait.pose(rig, &gait::Doing::stroll(r.id as u32, rot, scale), time, dt);
            r.head = Some(Vec3::new(x, y + 1.85 * scale, z));
            out.push(Running { model: mi, owner: r.owner, base: crate::people::place(x, y, z, rot, scale), pose });
        }
        out
    }
}

/// Men of the raid still on their feet, aboard or not.
fn waiters(g: &faultline_core::Game, r: &Raid) -> usize {
    r.team.iter().filter(|id| g.entities.get(id).is_some_and(|e| e.hp > 0)).count()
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

/// Clocks at the pickup point and at a headquarters being held.
pub fn draw(m: &Match, p: &Painter, cam: &view3d::Camera, ground: impl Fn(f32, f32) -> f32) {
    let g = m.game();
    let team = m.team();
    let left = |until: u64| until.saturating_sub(g.tick).div_ceil(u64::from(TICKS_PER_SECOND));
    let place = |x: i32, z: i32, up: f32| {
        let (x, z) = (x as f32 / 1000.0, z as f32 / 1000.0);
        cam.project(Vec3::new(x, ground(x, z) + up, z)).filter(|q| p.clip_rect().contains(*q))
    };
    for r in &g.raids {
        let ours = m.spectate || g.players.get(r.owner).is_some_and(|q| q.team == team);
        let pad = Vec2::new(0.0, 34.0);
        let men = waiters(g, r);
        match r.stage {
            // Nobody left to fetch.
            _ if men == 0 => {}
            Stage::Ground | Stage::Return if ours => {
                if let (Some(at), Some(due)) = (place(r.at.0, r.at.1, 0.0), r.pickup) {
                    let gone = 1.0 - due.saturating_sub(g.tick) as f32 / GROUND as f32;
                    dial(p, at + pad, gone, &left(due).to_string(), "Pickup", OURS);
                }
            }
            Stage::Boarding if ours => {
                if let Some(at) = place(r.at.0, r.at.1, 0.0) {
                    let aboard = r.team.iter().filter_map(|id| g.entities.get(id)).filter(|e| e.inside.is_some() && e.inside == r.chinook).count();
                    let k = (g.tick - r.since) as f32 / (2 * WAIT) as f32;
                    dial(p, at + pad, k, &format!("{aboard}/{men}"), "Boarding", OURS);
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
    }
}
