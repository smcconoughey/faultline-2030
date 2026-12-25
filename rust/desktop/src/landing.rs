//! A vehicle coming in to a reinforcement pad: how the helicopter flies the
//! last stretch, the load on its sling, the dust it stirs up, and the lights
//! of the pad. The rules (`landpad.rs` in the simulation) say when it is where
//! over the ground; all this is only how it looks.
use crate::assets3d::Models;
use crate::fx::{Fx, Kind};
use crate::strikes::{aim, Body};
use crate::weather::Cover;
use crate::world::point;
use faultline_core::landpad::{Lift, Pad, LOWER, UNHOOK};
use faultline_core::{Entity, EntityId, Game, GameEvent, ObjectiveKind, TICKS_PER_SECOND};
use glam::{Mat4, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

const TPS: f32 = TICKS_PER_SECOND as f32;
const HOVER: f32 = LOWER as f32 / TPS;
const LEAVE: f32 = UNHOOK as f32 / TPS;
/// It flies with the load's wheels this high, and stops over the pad at that.
const CRUISE: f32 = 8.0;
const STOP: f32 = 2.4;
/// Seconds after the load is down until the sling comes loose.
const LOOSE: f32 = 0.9;
/// Seconds to stop from full speed (`BRAKE` in the simulation is 25 m).
const BRAKE: f32 = 50.0;

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The sling of one craft and its load, in metres on the map.
struct Rig {
    hook: Vec3,
    /// Where the four legs are made fast on the vehicle, from its own middle.
    rings: Vec<Vec3>,
    mid: Vec3,
    /// From the hook down to the rings.
    drop: f32,
}

struct Craft {
    id: EntityId,
    rig: Rig,
    /// How far the load hangs back (x, z, radians), and how fast that changes.
    swing: Vec2,
    rate: Vec2,
    tilt: Vec2,
    /// Where the load was last drawn, and its heading.
    load: Option<(Vec3, f32)>,
    way: Vec3,
    seen: f32,
}

#[derive(Default)]
pub struct Landing {
    craft: Vec<Craft>,
    now: f32,
    dt: f32,
}

/// How a helicopter lies in the air; `alt` over `floor`, which goes smoothly
/// over whatever it crosses.
pub struct Pose {
    pub x: f32,
    pub z: f32,
    pub alt: f32,
    pub floor: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
}

fn secs(t: u64) -> f32 {
    t as f32 / TPS
}

/// Dust squeezed out from under a load as its weight comes on the matting.
fn settle(fx: &mut Fx, p: Vec3) {
    let soil = fx.soil.unwrap_or([0.55, 0.47, 0.36]);
    for i in 0..14 {
        let a = (i as f32 + fx.rnd(0.0, 0.9)) / 14.0 * TAU;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let (v, l, s) = (out * fx.rnd(2.2, 4.2) + Vec3::Y * 0.25, fx.rnd(1.0, 1.7), fx.rnd(1.8, 2.8));
        fx.smoke(p + out * 2.0 + Vec3::Y * 0.3, v, l, 0.7, s, soil.map(|v| (v * 1.3).min(0.92)), 0.45, 0.0, 2.0);
    }
}

/// Speed towards the pad and how that changes, by the clock of the match.
fn run(l: &Lift, top: f32, now: f32) -> (f32, f32) {
    let (a, stop) = (top * top / BRAKE, secs(l.down) - HOVER);
    let coming = |t: f32| ((stop - t) * a).clamp(0.0, top);
    if let Some(t) = l.turned {
        let v = coming(secs(t)) - a * (now - secs(t));
        return if v > -top { (v, -a) } else { (-top, 0.0) };
    }
    if now < stop {
        let v = coming(now);
        return (v, if v < top { -a } else { 0.0 });
    }
    let v = a * (now - secs(l.leave)).max(0.0);
    if v > 0.0 && v < top { (-v, -a) } else { (-v.min(top), 0.0) }
}

/// The ground to fly over `s` metres along the line through the pad: up in good
/// time for what stands in the way, and gently down behind it.
fn floor(pad: Vec2, dir: Vec2, s: f32, ground: impl Fn(f32, f32) -> f32) -> f32 {
    const GRID: f32 = 2.0;
    const SLOPE: f32 = 0.42;
    let here = ground(pad.x, pad.y);
    let near = ease(5.0, 24.0, s.abs());
    if near == 0.0 {
        return here;
    }
    let side = Vec2::new(-dir.y, dir.x) * 4.5;
    let mid = (s / GRID).round() as i32;
    let tops: Vec<(f32, f32)> = (mid - 26..=mid + 26)
        .map(|i| {
            let (t, h) = (i as f32 * GRID, |p: Vec2| ground(p.x, p.y));
            let p = pad + dir * t;
            (t, h(p).max(h(p + side)).max(h(p - side)))
        })
        .collect();
    // The ground between two of them counts as well, or it would sag there.
    let over = |s: f32| {
        let between = tops.windows(2).find(|w| (w[0].0..=w[1].0).contains(&s)).map_or(here, |w| w[0].1 + (w[1].1 - w[0].1) * (s - w[0].0) / GRID);
        tops.iter().fold(between, |m, (t, h)| m.max(h - (t - s).abs() * SLOPE))
    };
    let (sum, n) = (-9..=9).fold((0.0, 0.0), |(sum, n), i: i32| {
        let w = (10 - i.abs()) as f32;
        (sum + over(s + i as f32 * 1.1) * w, n + w)
    });
    here + (sum / n - here) * near
}

/// Height of the load's wheels over the pad, or where they would be once it is
/// off the sling.
fn wheels(l: &Lift, now: f32) -> f32 {
    let down = secs(l.down);
    let t = now - down;
    if let Some(turned) = l.turned {
        let mut l = l.clone();
        l.turned = None;
        let was = wheels(&l, secs(turned));
        return was + (CRUISE + 1.0 - was) * ease(0.0, 5.0, now - secs(turned));
    }
    if t < -HOVER {
        return STOP + (CRUISE - STOP) * (1.0 - ease(-HOVER - 7.5, -HOVER + 0.2, t));
    }
    if t < 0.0 {
        // Down to a hand's breadth, steady, and set.
        return 0.35 + (STOP - 0.35) * (1.0 - ease(-HOVER + 0.3, -1.3, t)) - 0.35 * ease(-1.0, -0.05, t);
    }
    -0.18 * ease(0.1, LOOSE, t) + 2.6 * ease(LOOSE + 0.2, LEAVE + 1.0, t) + (CRUISE - 1.0) * ease(LEAVE, LEAVE + 7.0, t)
}

/// Which way it points: in along its run, then half a turn as it hovers, load
/// and all, so that both can leave the pad straight ahead.
fn heading(l: &Lift, now: f32) -> f32 {
    let yaw = (l.dir.0 as f32).atan2(l.dir.1 as f32);
    let way = if l.craft % 2 == 0 { PI } else { -PI };
    let round = |t: f32| ease(secs(l.down) - HOVER - 1.4, secs(l.down) - 1.2, t);
    let k = match l.turned.map(secs) {
        Some(t) if now > t => round(t) + (1.0 - round(t)) * ease(t + 0.3, t + 4.6, now),
        _ => round(now),
    };
    yaw + way * k
}

/// The heading a vehicle was set down with.
pub fn set_down(g: &Game, id: EntityId) -> Option<f32> {
    g.lifts.iter().find(|l| l.unit == Some(id)).map(|l| heading(l, secs(l.down)))
}

/// How deep one of these helicopters beats, against a lighter one.
pub fn beat(id: &str) -> Option<f32> {
    Some(match id {
        "r_halo" | "m_halo" => 0.62,
        "c_stallion" => 0.68,
        "b_chinook" => 0.65,
        "k_mi17" | "a_mi17" => 0.76,
        _ => return None,
    })
}

fn rig(models: &Models, craft: &str, load: &str, scale: f32) -> Rig {
    let hook = models.get(&format!("u:{craft}")).map_or(Vec3::Y, |i| point(&models.list[i].meta["hook"])) * scale;
    let k = crate::prefs::unit_scale();
    let mut rings: Vec<Vec3> = Vec::new();
    if let Some(m) = models.get(&format!("u:{load}")).map(|i| &models.list[i]) {
        rings = m.meta["lift"].as_array().into_iter().flatten().map(|p| point(p) * k).collect();
        if rings.len() < 3 {
            let [w, back, front] = m.foot;
            rings = [(w, back), (-w, back), (w, front), (-w, front)].map(|(x, z)| Vec3::new(x * 0.8, m.top * 0.55, z * 0.7) * k).to_vec();
        }
    }
    let mid = rings.iter().sum::<Vec3>() / rings.len().max(1) as f32;
    let reach = rings.iter().map(|p| (*p - mid).length()).fold(0.0, f32::max);
    Rig { hook, rings, mid, drop: (reach * 1.15).clamp(1.7, 3.0) }
}

impl Landing {
    /// Once a frame: the clock, and the loads of those shot down.
    pub fn frame(&mut self, g: &Game, now: f32, events: &[GameEvent], fx: &mut Fx, ground: impl Fn(f32, f32) -> f32, sees: impl Fn(f32, f32) -> bool) {
        self.dt = (now - self.now).clamp(0.0, 0.1);
        self.now = now;
        for ev in events {
            if let GameEvent::LiftLanded { at, .. } = ev {
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                if sees(x, z) {
                    settle(fx, Vec3::new(x, ground(x, z), z));
                }
            }
            let GameEvent::LiftLost { unit_id, at, .. } = ev else { continue };
            // The load that hung nearest to where the craft was lost.
            let gap = |c: &Craft| c.load.map_or(f32::MAX, |(p, _)| (p.x - at.0 as f32 / 1000.0).hypot(p.z - at.1 as f32 / 1000.0));
            let Some((p, yaw)) = self.craft.iter().filter(|c| gap(c) < 6.0).min_by(|a, b| gap(a).total_cmp(&gap(b))).and_then(|c| c.load) else { continue };
            let way = self.craft.iter().find(|c| c.load == Some((p, yaw))).map_or(Vec3::ZERO, |c| c.way);
            if sees(p.x, p.z) {
                fx.dropped(p, (p.y - ground(p.x, p.z)).max(0.0), way, yaw, format!("u:{unit_id}"));
            }
        }
        self.craft.retain(|c| g.lifts.iter().any(|l| l.craft == c.id));
    }

    /// The pose of `e` if it is flying to or from a pad.
    pub fn fly(&mut self, g: &Game, models: &Models, e: &Entity, scale: f32, ground: impl Fn(f32, f32) -> f32) -> Option<Pose> {
        let l = g.lifts.iter().find(|l| l.craft == e.id)?;
        let now = self.now;
        let top = (e.spec.speed_milli as f32 / 1000.0).max(1.0);
        let i = match self.craft.iter().position(|c| c.id == e.id) {
            Some(i) => i,
            None => {
                let rig = rig(models, e.catalog_id.as_deref()?, &l.load, scale);
                self.craft.push(Craft { id: e.id, rig, swing: Vec2::ZERO, rate: Vec2::ZERO, tilt: Vec2::ZERO, load: None, way: Vec3::ZERO, seen: now });
                self.craft.len() - 1
            }
        };
        let c = &mut self.craft[i];
        let dir = Vec2::new(l.dir.0 as f32, l.dir.1 as f32) / 1000.0;
        let (v, acc) = run(l, top, now);
        c.way = Vec3::new(dir.x * v, 0.0, dir.y * v);
        // On from the last tick by what is due of the next.
        let on = v * (now - secs(g.tick)).clamp(0.0, 1.0 / TPS);
        let dt = now - c.seen;
        c.seen = now;
        let yaw = heading(l, now);
        let (s, k) = yaw.sin_cos();
        // It tilts the way it is pushed: nose up to stop, down to go.
        let push = dir * (acc * 0.027 + v / top * 0.045);
        let want = Vec2::new(push.x * s + push.y * k, push.x * k - push.y * s);
        if (0.0..0.5).contains(&dt) {
            c.tilt += (want - c.tilt) * (1.0 - (-dt * 2.4).exp());
            // The load hangs back a little, and is quiet by the time it is lowered.
            let still = if l.turned.is_some() { 1.0 } else { 1.0 - ease(secs(l.down) - HOVER + 0.6, secs(l.down) - 1.6, now) };
            for _ in 0..4 {
                let h = dt / 4.0;
                c.rate += ((dir * -acc * 0.016 - c.swing) * 3.6 - c.rate * 1.9) * h;
                c.swing += c.rate * h;
            }
            c.swing *= still.max(0.001).powf(dt * 3.0);
        } else {
            (c.tilt, c.swing, c.rate) = (want, Vec2::ZERO, Vec2::ZERO);
        }
        let low = wheels(l, now);
        let bob = (now * 1.3 + e.id as f32).sin() * 0.12 * ease(1.0, 5.0, low);
        let hang = c.rig.mid.y + c.rig.drop - c.rig.hook.y;
        let at = Vec2::new(e.x as f32, e.z as f32) / 1000.0 + dir * on;
        let pad = g.objectives.get(l.pad as usize).map_or(at, |o| Vec2::new(o.x as f32, o.z as f32) / 1000.0);
        // The load is what has to be over the middle, not the helicopter.
        let off = Quat::from_rotation_y(yaw) * (c.rig.hook - c.rig.mid);
        Some(Pose { x: at.x - off.x, z: at.y - off.z, alt: low + hang + bob, floor: floor(pad, dir, (at - pad).dot(dir), ground), yaw, pitch: c.tilt.x, roll: -c.tilt.y })
    }

    /// The load under the helicopter drawn at `base`, and the legs of its sling.
    /// `eye` is the camera: far off they are drawn a little thicker, or they
    /// would flicker.
    pub fn sling(&mut self, g: &Game, id: EntityId, owner: usize, base: Mat4, eye: Vec3, ground: impl Fn(f32, f32) -> f32) -> Vec<Body> {
        let (Some(c), Some(l)) = (self.craft.iter_mut().find(|c| c.id == id), g.lifts.iter().find(|l| l.craft == id)) else { return Vec::new() };
        let now = self.now;
        let scale = base.x_axis.truncate().length().max(1e-3);
        let hook = base.transform_point3(c.rig.hook / scale);
        let mut out = Vec::new();
        let thick = ((hook - eye).length() * 0.0011).max(0.045);
        let mut leg = |a: Vec3, b: Vec3| {
            out.push(Body { model: "pw:strop".into(), base: aim((a + b) * 0.5, b - a) * Mat4::from_scale(Vec3::new(thick, thick, (b - a).length())), owner: usize::MAX, pose: 0.0 });
        };
        let on = l.unit.is_none() && (l.turned.is_some() || now < secs(l.down) + 0.1);
        if on || l.unit.is_some() && now < secs(l.down) + LOOSE {
            // It comes round a moment after the helicopter does.
            let yaw = heading(l, now - 0.3);
            let lean = Quat::from_euler(glam::EulerRot::XYZ, c.swing.y, 0.0, -c.swing.x);
            let turn = lean * Quat::from_rotation_y(yaw);
            let mut p = hook - lean * Vec3::Y * c.rig.drop - turn * c.rig.mid;
            if !on {
                (p.x, p.z) = g.objectives.get(l.pad as usize).map_or((p.x, p.z), |o| (o.x as f32 / 1000.0, o.z as f32 / 1000.0));
            }
            let floor = ground(p.x, p.z);
            p.y = if on { p.y.max(floor) } else { floor };
            for r in &c.rig.rings {
                leg(hook, p + turn * *r);
            }
            if on {
                c.load = Some((p, yaw));
                out.push(Body { model: format!("u:{}", l.load), base: Mat4::from_rotation_translation(turn, p) * Mat4::from_scale(Vec3::splat(crate::prefs::unit_scale())), owner, pose: 0.0 });
            } else {
                c.load = None;
            }
        } else {
            // Loose legs trail under it on the way home.
            c.load = None;
            let t = now - secs(l.down) - LOOSE;
            let fall = 1.0 - (-t * 3.0).exp();
            let back = c.way * -0.02;
            for (i, r) in c.rig.rings.iter().enumerate() {
                let a = i as f32 * TAU / 4.0 + 0.6;
                let long = (c.rig.drop.powi(2) + (*r - c.rig.mid).length_squared()).sqrt();
                let sway = 0.07 * (now * 1.7 + i as f32 * 1.3).sin();
                let spread = Vec3::new(a.cos(), 0.0, a.sin()) * (0.55 * (1.0 - fall) + 0.07) + Vec3::new(sway, 0.0, sway * 0.6);
                leg(hook, hook + (spread + back - Vec3::Y).normalize() * long);
            }
        }
        out
    }

    /// What it blows about close to the ground: dust off the edges of the
    /// matting, and straw where grass grows. `r` is its rotor.
    pub fn wash(&self, fx: &mut Fx, g: &Game, id: EntityId, at: Vec3, h: f32, r: f32) {
        let Some(l) = g.lifts.iter().find(|l| l.craft == id) else { return };
        let k = (1.0 - (h - 6.0) / 8.0).clamp(0.0, 1.0);
        let Some(pad) = g.objectives.get(l.pad as usize) else { return };
        let mid = Vec3::new(pad.x as f32 / 1000.0, at.y, pad.z as f32 / 1000.0);
        if k <= 0.0 || (mid - at).length() > 12.0 {
            return;
        }
        let soil = fx.soil.unwrap_or([0.55, 0.47, 0.36]);
        let grass = !matches!(fx.cover, Some((Cover::Snow | Cover::Sand | Cover::Ash, _)));
        let edge = r.clamp(6.4, 8.0);
        for _ in 0..fx.often(self.dt * if grass { 16.0 } else { 26.0 } * k) {
            let a = fx.rnd(0.0, TAU);
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let side = Vec3::new(-out.z, 0.0, out.x);
            let (v, l) = (out * fx.rnd(3.5, 8.0) + side * fx.rnd(0.5, 2.2) + Vec3::Y * fx.rnd(0.3, 0.9), fx.rnd(1.6, 2.8));
            // Paler than the ground, some less, so that it reads as a cloud.
            let tone = fx.rnd(0.95, 1.5);
            fx.smoke(at + out * (edge + fx.rnd(-0.6, 1.4)) + Vec3::Y * 0.4, v, l, 1.3, fx.rnd(3.8, 6.2), soil.map(|v| (v * tone).min(0.92)), if grass { 0.22 } else { 0.5 } * k, 0.0, 1.3);
        }
        if grass {
            for _ in 0..fx.often(self.dt * 9.0 * k) {
                let a = fx.rnd(0.0, TAU);
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                let (v, l, s) = (out * fx.rnd(4.0, 8.0) + Vec3::Y * fx.rnd(0.6, 2.6), fx.rnd(1.2, 2.2), fx.rnd(0.16, 0.3));
                let c = [[0.5, 0.42, 0.2], [0.42, 0.4, 0.2], [0.58, 0.5, 0.28]][fx.rnd(0.0, 2.99) as usize];
                fx.emit(Kind::Leaf, at + out * (edge + fx.rnd(0.0, 2.0)) + Vec3::Y * 0.2, v, l, s, s, c, 0.9, -3.0, 1.4);
            }
        }
    }

    /// The lights of pad `site`: which of its parts show.
    pub fn lights(&self, g: &Game, site: u32, held: bool, watched: bool) -> Lights {
        let near = g.lifts.iter().filter(|l| watched && l.pad == site && l.turned.is_none()).any(|l| (secs(l.down) - 14.0..secs(l.leave) + 1.5).contains(&self.now));
        Lights { held, near, now: self.now }
    }
}

/// Developer hook: with FL_PAD=<secs>[,<seat>] that side (0) holds every pad
/// from the start, and its first vehicle is due so soon.
pub fn dev(g: &mut Game) {
    let Ok(v) = std::env::var("FL_PAD") else { return };
    let mut n = v.split(',').filter_map(|s| s.trim().parse::<u32>().ok());
    let (wait, seat) = (n.next().unwrap_or(20) * TICKS_PER_SECOND, n.next().unwrap_or(0) as usize);
    for o in g.objectives.iter_mut().filter(|o| o.kind == ObjectiveKind::Pad) {
        o.owner = Some(seat);
        g.pads.insert(o.id, Pad { owner: Some(seat), wait, span: wait, ..Pad::default() });
    }
}

/// Dark while nobody holds the pad, steady once somebody does, and running
/// round its edge while a helicopter is close.
pub struct Lights {
    held: bool,
    near: bool,
    now: f32,
}

impl Lights {
    pub fn part(&self, name: &str) -> Option<Mat4> {
        let on = match name {
            "flag" | "side" | "flood" | "crew" => self.held,
            "beacon" => self.near && self.now.fract() < 0.55,
            _ => {
                let k: i32 = name.strip_prefix("run")?.parse().ok()?;
                self.held && (!self.near || (k - (self.now * 3.5) as i32).rem_euclid(4) < 2)
            }
        };
        (!on).then(|| Mat4::from_scale(Vec3::ZERO))
    }
}
