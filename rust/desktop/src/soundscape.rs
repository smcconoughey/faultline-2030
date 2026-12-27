//! What a battlefield sounds like between the shots: engines near the
//! camera, boots, wind, surf, a town, fires and building sites, and the
//! signature of each big strike.
//!
//! [`tick`] looks round the camera ten times a second and steers one loop a
//! kind of thing ([`crate::audio::Loop`]), so two hundred units cost no more
//! voices than ten. It only reads the match.

use crate::audio::{self, Loop, Sfx, Steer};
use crate::{cat, looks, Match};
use faultline_core::sim::raid::{Raid, Stage};
use faultline_core::{Entity, EntityId, EntityKind, UnitSpec, TICKS_PER_SECOND};
use std::sync::Mutex;
use std::time::Instant;

const EVERY: f32 = 0.1;
/// How much further a Chinook carries than other aircraft.
const FAR: f32 = 1.7;

struct State {
    at: Option<Instant>,
    /// When the foghorn sounds next.
    horn: Option<Instant>,
    rng: u32,
    /// Where each aircraft was last time, and how it moves (units a second).
    flown: Vec<(EntityId, [f32; 4])>,
    /// Charges ticking away: the tick they go off, where, and the next beep.
    charges: Vec<(u64, f32, f32, Option<Instant>)>,
    /// How used the ear is to miniguns: 0 not at all, 1 after a few seconds.
    worn: f32,
    /// The last stroke of lightning heard.
    struck: u32,
}

static STATE: Mutex<State> = Mutex::new(State { at: None, horn: None, rng: 0x9e37_79b9, flown: Vec::new(), charges: Vec::new(), worn: 0.0, struck: u32::MAX });

/// Miniguns firing: the last round of each, and from where.
static BURSTS: Mutex<Vec<(EntityId, Instant, f32, f32)>> = Mutex::new(Vec::new());
/// Seconds without a round after which the barrels run out.
const LULL: f32 = 0.38;

impl State {
    /// 0..1.
    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng as f32 / u32::MAX as f32
    }

    /// How fast an aircraft comes nearer to (cx, cz), -1 (leaving) to 1.
    fn nearing(&mut self, id: EntityId, x: f32, z: f32, cx: f32, cz: f32, dt: f32) -> f32 {
        let i = self.flown.iter().position(|f| f.0 == id).unwrap_or_else(|| {
            self.flown.push((id, [x, z, 0.0, 0.0]));
            self.flown.len() - 1
        });
        let f = &mut self.flown[i].1;
        let k = (dt / 0.4).min(1.0);
        let (vx, vz) = ((x - f[0]) / dt.max(0.01), (z - f[1]) / dt.max(0.01));
        *f = [x, z, f[2] + (vx.clamp(-40.0, 40.0) - f[2]) * k, f[3] + (vz.clamp(-40.0, 40.0) - f[3]) * k];
        let (dx, dz) = (cx - x, cz - z);
        ((f[2] * dx + f[3] * dz) / (dx.hypot(dz) + 8.0) / 20.0).clamp(-1.0, 1.0)
    }
}

/// A minigun has just fired from (x, z).
pub fn burst(by: EntityId, x: f32, z: f32) {
    let Ok(mut l) = BURSTS.lock() else { return };
    l.retain(|b| b.0 != by);
    l.push((by, Instant::now(), x, z));
}

/// A charge has been set at (x, z), milli-units, and goes off in `ticks`.
pub fn charge(tick: u64, ticks: u32, x: i32, z: i32) {
    let end = tick + u64::from(ticks);
    if let Ok(mut st) = STATE.lock() {
        st.charges.push((end, x as f32 / 1000.0, z as f32 / 1000.0, None));
    }
    expect(tick, Strike { x, z, r: 6_000, from: end.saturating_sub(8), until: end + 15, hit: Sfx::ChargeBlast });
}

/// Everything of one kind that can be heard, added up.
#[derive(Clone, Copy, Default)]
struct Sum {
    /// Of gain, of its square, and of pan, pitch and distance by that.
    g: f32,
    p: f32,
    pan: f32,
    pitch: f32,
    far: f32,
}

impl Sum {
    fn add(&mut self, gain: f32, pan: f32, far: f32, pitch: f32) {
        let p = gain * gain;
        self.g += gain;
        self.p += p;
        self.pan += pan * p;
        self.pitch += pitch * p;
        self.far += far * p;
    }
    fn steer(&self, level: f32) -> Steer {
        if self.p < 1e-6 {
            return Steer::default();
        }
        // Like-for-like voices: one is 1, twenty equal ones are 20.
        let many = self.g * self.g / self.p;
        Steer {
            gain: self.p.sqrt().min(1.6) * level,
            pan: self.pan / self.p,
            pitch: self.pitch / self.p,
            far: self.far / self.p,
            crowd: ((many - 1.0) / 6.0).clamp(0.0, 1.0),
        }
    }
}

/// The engine a unit runs, how fast it turns over at rest and on the move,
/// and how loud it idles.
fn engine(e: &Entity, d: &serde_json::Value) -> Option<(Loop, f32, f32, f32)> {
    let id = cat::s(d, "id");
    Some(match cat::s(d, "mk") {
        "tank" => (Loop::Tank, 0.82, 1.0, 0.4),
        "spg" | "dozer" => (Loop::Tank, 0.88, 1.08, 0.35),
        "ifv" if id.contains("btr") => (Loop::Wheeled, 0.75, 0.92, 0.35),
        "ifv" => (Loop::Tank, 0.95, 1.2, 0.35),
        "truck" => (Loop::Wheeled, 0.78, 0.96, 0.3),
        "car" => (Loop::Wheeled, 0.95, 1.22, 0.28),
        "heli" if !e.parked => match (d["mo"]["type"].as_str().unwrap_or(""), crate::landing::beat(id)) {
            ("littlebird", _) => (Loop::LittleBird, 0.97, 1.03, 0.95),
            ("md500", _) => (Loop::LittleBird, 0.86, 0.92, 0.95),
            ("dap", _) => (Loop::BlackHawk, 0.97, 1.02, 0.95),
            ("chinook2" | "mh47g" | "b_chinook", _) => (Loop::Chinook, 0.98, 1.02, 1.0),
            // The big ones beat slower and lower.
            (_, Some(k)) => (Loop::Heavy, k, k * 1.03, 1.0),
            _ => (Loop::Heli, 0.96, 1.04, 0.9),
        },
        "drone" if !e.parked && !d["fly"].is_null() => (Loop::Drone, 0.92, 1.06, 0.8),
        "jet" | "plane" if !e.parked => (Loop::Jet, 0.9, 1.0, 0.8),
        "ship" => (Loop::Ship, 0.85, 1.05, 0.5),
        _ => return None,
    })
}

/// Once a frame, for the match on screen.
pub fn tick(m: &Match) {
    if !audio::available() {
        return;
    }
    let Ok(mut st) = STATE.lock() else { return };
    let now = Instant::now();
    if st.at.is_some_and(|t| now.duration_since(t).as_secs_f32() < EVERY) {
        return;
    }
    let dt = st.at.map_or(EVERY, |t| now.duration_since(t).as_secs_f32()).min(1.0);
    st.at = Some(now);
    let (cx, cz, zoom) = (m.cam.x, m.cam.z, m.cam.dist);
    let reach = zoom * 2.0 + 50.0;
    // Small things are lost from high up; the wind is not.
    let low = 1.0 / (1.0 + (zoom / 85.0).powi(2));
    let g = m.src.game();
    let team = m.team();
    let mut sums = [Sum::default(); Loop::N];
    let mut marching: Vec<(f32, f32)> = Vec::new();
    let hear = |x: f32, z: f32, carry: f32| {
        let far = (x - cx).hypot(z - cz) / (reach * carry);
        (far < 1.0).then(|| {
            let (_, pan) = audio::bearing(x - cx, z - cz, zoom, m.cam.yaw);
            ((1.0 - far).powi(2), pan, far * 0.8)
        })
    };
    if !m.paused {
        for e in g.entities.values() {
            let (x, z) = (e.x as f32 / 1000.0, e.z as f32 / 1000.0);
            // Two big rotors are heard long before they are seen.
            let edge = if e.kind == EntityKind::Unit { reach * FAR } else { reach };
            if (x - cx).abs() > edge || (z - cz).abs() > edge || e.inside.is_some() || !(m.sees_all() || g.sees(team, e)) {
                continue;
            }
            if e.kind == EntityKind::Building {
                if e.construction.is_some() {
                    if let Some((v, pan, far)) = hear(x, z, 0.5) {
                        sums[Loop::Works as usize].add(v, pan, far, 1.0);
                    }
                } else if let Some((v, pan, far)) = hear(x, z, 0.45) {
                    sums[Loop::Base as usize].add(v * 0.5, pan, far, 1.0);
                    if e.hp * 5 < e.spec.hp * 2 {
                        sums[Loop::Fire as usize].add(v, pan, far, 1.0);
                    }
                }
                continue;
            }
            let Some(d) = cat::def_of(e) else { continue };
            let moving = e.still_since + 4 >= g.tick && g.tick > 0;
            if e.burn_ticks > 0 {
                if let Some((v, pan, far)) = hear(x, z, 0.45) {
                    sums[Loop::Fire as usize].add(v * 0.7, pan, far, 1.0);
                }
            }
            if cat::s(d, "mk") == "inf" {
                if moving && (x - cx).hypot(z - cz) < reach * 0.3 {
                    marching.push((x, z));
                }
                continue;
            }
            let Some((kind, rest, run, idle)) = engine(e, d) else { continue };
            let air = matches!(kind, Loop::Heli | Loop::LittleBird | Loop::BlackHawk | Loop::Chinook | Loop::Heavy | Loop::Jet);
            // Louder and a little higher on the way in than on the way out.
            let near = if air { st.nearing(e.id, x, z, cx, cz, dt) } else { 0.0 };
            let carry = match kind {
                Loop::Chinook => FAR,
                Loop::LittleBird => 0.9,
                _ if air => 1.0,
                _ => 0.6,
            };
            let Some((v, pan, far)) = hear(x, z, carry) else { continue };
            let v = v * (1.0 + 0.4 * near);
            // A little apart from its neighbours, always the same for one unit.
            let own = (1.0 + ((e.id * 37 % 11) as f32 - 5.0) * 0.008) * (1.0 + 0.06 * near);
            let (v, pitch) = if moving { (v, run) } else { (v * idle, rest) };
            sums[kind as usize].add(v, pan, far, pitch * own);
            // On a charge, or up against a wall: revved higher than any driver would for long.
            if kind == Loop::Tank && e.tac.edge.as_ref().is_some_and(|s| s.rush || s.target.is_some()) {
                sums[kind as usize].add(v * 0.9, pan, far, pitch * own * 1.22);
            }
            if kind == Loop::Tank && moving {
                sums[Loop::Tracks as usize].add(v, pan, far, pitch * own);
            }
        }
    }

    if !m.paused {
        // Where the ground itself burns.
        for z in g.zones.iter().filter(|z| z.scorch) {
            let (x, y) = (z.x as f32 / 1000.0, z.z as f32 / 1000.0);
            if !m.sees_all() && z.team != team && g.fog && !g.vision.visible(team, z.x, z.z) {
                continue;
            }
            if let Some((v, pan, far)) = hear(x, y, 0.5) {
                sums[Loop::Fire as usize].add(v * 0.8, pan, far, 1.0);
            }
        }
        for r in &g.raids {
            let ours = m.sees_all() || g.players[r.owner].team == team;
            for (kind, x, z, v) in still_out(r, g.tick) {
                // On the way in whoever sees the place hears them; the way back is ours to know.
                if ours || r.stage == Stage::Called && (!g.fog || g.vision.visible(team, r.at.0, r.at.1)) {
                    if let Some((near, pan, far)) = hear(x, z, if kind == Loop::Chinook { FAR } else { 0.9 }) {
                        sums[kind as usize].add(near * v, pan, far, 1.03);
                    }
                }
            }
        }
    }

    let mut firing = false;
    if !m.paused {
        if let Ok(mut l) = BURSTS.lock() {
            l.retain(|&(by, last, x, z)| {
                let on = now.duration_since(last).as_secs_f32() < LULL;
                if on {
                    firing = true;
                    if let Some((v, pan, far)) = hear(x, z, 1.0) {
                        // No two of them run at quite the same speed.
                        sums[Loop::Minigun as usize].add(v, pan, far, 0.94 + (by * 29 % 13) as f32 * 0.01);
                    }
                } else {
                    audio::play_at(Sfx::MinigunDown, x, z);
                }
                on
            });
        }
        beeps(&mut st.charges, g.tick, m.speed as f32, now);
        let (to, secs) = if firing { (1.0, 1.4) } else { (0.0, 5.0) };
        st.worn += (to - st.worn) * (dt / secs).min(1.0);
    }
    if st.flown.len() > 64 {
        st.flown.retain(|f| g.entities.contains_key(&f.0));
    }

    let mut want = [Steer::default(); Loop::N];
    for l in Loop::ALL {
        let i = l as usize;
        let level = match l {
            Loop::Heli | Loop::Jet => 0.35 + 0.65 * low,
            // The men in them have to be heard over them.
            Loop::LittleBird | Loop::BlackHawk => 0.3 + 0.5 * low,
            Loop::Chinook => 0.36 + 0.5 * low,
            Loop::Heavy => 0.45 + 0.75 * low,
            Loop::Minigun => (0.35 + 0.5 * low) * (1.0 - 0.55 * st.worn),
            _ => low * 1.5,
        };
        want[i] = sums[i].steer(level);
    }
    // Four miniguns are thicker than one, not louder.
    let burr = &mut want[Loop::Minigun as usize];
    burr.gain = burr.gain.min(0.75);
    ambience(m, reach, low, &mut want);
    audio::set_loops(&want);
    footsteps(m, &mut st, &marching, zoom);
    if let Some(b) = crate::storms::bolt(m).filter(|b| !m.paused && b.n != st.struck && b.age < 2.0) {
        st.struck = b.n;
        // Three seconds to a kilometre.
        let (s, c) = m.cam.yaw.sin_cos();
        let off = b.side * (30.0 + 50.0 * (1.0 - b.near));
        audio::play_at_later(Sfx::Thunder, m.cam.x + c * off, m.cam.z - s * off, 1.6 + 5.0 * (1.0 - b.near) - b.age);
    }
    if !m.paused && m.map_id == "sanfrancisco" {
        foghorn(m, &mut st, now, reach);
    }
}

/// Seconds between the call for a raid and its helicopters on the map, and
/// how long before the Chinook is back it can be heard.
const OUTBOUND: f32 = 3.0;
const INBOUND: f32 = 7.0;

/// A raid's helicopters that have yet to cross the edge of the map: the sound
/// of each, where it would be by now, and how much of it is there already.
fn still_out(r: &Raid, tick: u64) -> Vec<(Loop, f32, f32, f32)> {
    let (dx, dz) = ((r.edge.0 - r.at.0) as f32 / 1000.0, (r.edge.1 - r.at.1) as f32 / 1000.0);
    let way = dx.hypot(dz).max(1.0);
    let speed = UnitSpec::from_catalog("c_mh47g").map_or(19.0, |s| s.speed_milli as f32 / 1000.0);
    let secs = |t: u64| t as f32 / TICKS_PER_SECOND as f32;
    // Seconds until it is there, and since it was first heard.
    let (left, whole) = match (r.stage, r.pickup) {
        (Stage::Called, _) => (OUTBOUND - secs(tick - r.called), OUTBOUND),
        (Stage::Ground, Some(p)) if r.chinook.is_none() => (secs(p.saturating_sub(tick)) - way / speed, INBOUND),
        _ => return Vec::new(),
    };
    if !(0.0..whole).contains(&left) {
        return Vec::new();
    }
    let out = 1.0 + left * speed / way;
    let (x, z) = (r.at.0 as f32 / 1000.0 + dx * out, r.at.1 as f32 / 1000.0 + dz * out);
    let mut all = vec![(Loop::Chinook, x, z, 1.0 - left / whole)];
    if r.stage == Stage::Called {
        let (sx, sz) = (-dz / way * 7.0, dx / way * 7.0);
        all.extend([-1.0, 1.0].map(|k| (Loop::LittleBird, x + sx * k, z + sz * k, 1.0 - left / whole)));
    }
    all
}

/// A charge beeps slowly at first, then quicker and quicker.
fn beeps(charges: &mut Vec<(u64, f32, f32, Option<Instant>)>, tick: u64, speed: f32, now: Instant) {
    charges.retain_mut(|(end, x, z, next)| {
        // A new match starts counting again.
        if *end <= tick || *end > tick + 60 * u64::from(TICKS_PER_SECOND) {
            return false;
        }
        let left = (*end - tick) as f32 / TICKS_PER_SECOND as f32 / speed.max(0.25);
        let mut t = next.unwrap_or(now).max(now);
        while t.duration_since(now).as_secs_f32() < EVERY {
            audio::play_at_later(Sfx::ChargeBeep, *x, *z, t.duration_since(now).as_secs_f32());
            t += std::time::Duration::from_secs_f32((left * 0.2).clamp(0.07, 0.9));
        }
        *next = Some(t);
        true
    });
}

/// Wind and wildlife by country and weather, surf by how much of the view is
/// water, a town by its houses.
fn ambience(m: &Match, reach: f32, low: f32, want: &mut [Steer; Loop::N]) {
    let Some((_, w)) = &m.world.map3d else { return };
    let biome = w.info["biome"].as_str().unwrap_or("temperate");
    let look = m.world.light.unwrap_or_else(|| looks::of(&m.map_id, biome));
    let blow = match look.weather {
        looks::Weather::Clear => 0.0,
        looks::Weather::Leaves | looks::Weather::Seeds => 0.15,
        _ => 0.4 * look.weather_k.min(1.5),
    };
    let (cx, cz) = (m.cam.x, m.cam.z);
    let mut bed = |l: Loop, gain: f32, pan: f32| {
        want[l as usize] = Steer { gain, pan, ..Steer::default() };
    };
    // Higher up there is more wind and less birdsong.
    let life = 0.45 + 0.55 * low;
    let wind = 0.75 + 0.35 * (1.0 - low);
    match biome {
        "desert" => bed(Loop::Desert, wind + blow, 0.0),
        "winter" => bed(Loop::Winter, wind + blow, 0.0),
        "tropical" => bed(Loop::Tropic, life, 0.0),
        "steppe" => bed(Loop::Steppe, wind + blow, 0.0),
        _ => {
            let near = reach * 0.5;
            let trees = w.trees.iter().filter(|(_, p)| (p.x - cx).abs() < near && (p.z - cz).abs() < near).count();
            let wood = (trees as f32 / 60.0).min(1.0).sqrt();
            // The birds are asleep.
            let day = 1.0 - 0.85 * look.night;
            bed(Loop::Forest, life * (0.35 + 0.65 * wood) * day, 0.0);
            bed(Loop::Steppe, (0.35 + 0.3 * (1.0 - low)) * (1.0 - 0.5 * wood * day) + blow, 0.0);
        }
    }
    if w.sea && !w.ice {
        let (mut wet, mut side) = (0.0, 0.0);
        for ring in [0.12, 0.3, 0.5] {
            for k in 0..8 {
                let (s, c) = (k as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                let (dx, dz) = (c * ring * reach, s * ring * reach);
                if (cx + dx).abs() < w.half && (cz + dz).abs() < w.half && w.above(cx + dx, cz + dz) < 0.0 {
                    let v = 0.55 - ring;
                    wet += v;
                    side += v * audio::bearing(dx, dz, m.cam.dist, m.cam.yaw).1;
                }
            }
        }
        if wet > 0.0 {
            bed(Loop::Surf, (wet / 3.0).min(1.0).sqrt() * (0.4 + 0.6 * low), side / wet * 0.6);
        }
    }
    let (gale, rain) = crate::storms::heard(m);
    if gale > 0.0 {
        bed(Loop::Gale, gale * (0.8 + 0.3 * (1.0 - low)), 0.0);
    }
    if rain > 0.0 {
        bed(Loop::Rain, rain * (0.55 + 0.45 * low), 0.0);
        let near = reach * 0.35;
        let steel = m.game().entities.values().filter(|e| (e.kind != EntityKind::Unit || e.spec.class != faultline_core::UnitClass::Infantry) && (e.x as f32 / 1000.0 - cx).hypot(e.z as f32 / 1000.0 - cz) < near).count();
        bed(Loop::Hull, rain * low * (steel as f32 / 6.0).min(1.0).sqrt() * 0.9, 0.0);
    }
    let houses = w.civ.iter().filter(|c| (c.x - cx).hypot(c.z - cz) < reach * 0.4).count();
    if houses > 2 {
        // A city never quite goes quiet, even from high up.
        let hum = low.max(0.45 * look.night);
        bed(Loop::Town, (houses as f32 / 14.0).min(1.0).sqrt() * hum * 1.2, 0.0);
    }
}

/// The horns on the Golden Gate Bridge, heard from the water and the streets
/// near it.
fn foghorn(m: &Match, st: &mut State, now: Instant, reach: f32) {
    let next = *st.horn.get_or_insert(now + std::time::Duration::from_secs(6));
    if now < next {
        return;
    }
    let (x, z) = (-318.0, -215.0);
    st.horn = Some(now + std::time::Duration::from_secs_f32(90.0 + 110.0 * st.rand()));
    if (x - m.cam.x).hypot(z - m.cam.z) < reach * 1.8 {
        audio::play_at(Sfx::Foghorn, x, z);
    }
}

/// A few of the boots on the ground, at a marching pace.
fn footsteps(m: &Match, st: &mut State, marching: &[(f32, f32)], zoom: f32) {
    if marching.is_empty() || zoom > 120.0 {
        return;
    }
    let mut rand = || st.rand();
    let mut due = (marching.len() as f32 * 2.1).min(9.0) * EVERY;
    let map = m.world.map3d.as_ref().map(|(_, w)| w);
    while due > rand() {
        due -= 1.0;
        let (x, z) = marching[((rand() * marching.len() as f32) as usize).min(marching.len() - 1)];
        let paved = map.is_some_and(|w| w.civ.iter().any(|c| (c.x - x).abs() < 14.0 && (c.z - z).abs() < 14.0));
        let snow = map.is_some_and(|w| w.info["biome"].as_str() == Some("winter"));
        let s = if snow {
            Sfx::StepSnow
        } else if paved {
            Sfx::StepStone
        } else {
            Sfx::StepSoft
        };
        audio::play_at_later(s, x, z, 0.01 + rand() * EVERY);
    }
}

/* ---------- the big strikes ---------- */

/// What a strike sounds like: leaving, on its way in (and how many seconds
/// before the first hit that starts), and arriving. The seconds are when its
/// first and last hits come (`powers.rs`).
struct Signature {
    launch: Option<Sfx>,
    way_in: Option<(Sfx, f32)>,
    hit: Sfx,
    first: f32,
    last: f32,
}

fn signature(id: &str) -> Option<Signature> {
    let s = |launch, way_in, hit, first, last| Some(Signature { launch, way_in, hit, first, last });
    let ballistic = Some(Sfx::LaunchBallistic);
    let cruise = Some(Sfx::LaunchCruise);
    let pass = Some((Sfx::CruisePass, 1.9));
    let whistle = Some((Sfx::Incoming, 1.2));
    let bombs = Some((Sfx::BombFall, 2.55));
    match id {
        "strike" | "paveway" => s(Some(Sfx::Jet), bombs, Sfx::BigBoom, 3.7, 4.1),
        "carpet" => s(Some(Sfx::Jet), bombs, Sfx::BigBoom, 4.3, 6.2),
        "mop" => s(Some(Sfx::Jet), bombs, Sfx::ImpactBunker, 4.8, 5.5),
        "barrage" => s(None, whistle, Sfx::BigBoom, 3.1, 9.3),
        "mortars" => s(None, whistle, Sfx::Boom, 2.6, 8.7),
        "scudstrike" | "rodong" => s(ballistic, None, Sfx::ImpactBallistic, 5.0, 6.7),
        "dongfeng" | "iskander" | "hwasong" | "hwasongsalvo" => s(ballistic, None, Sfx::ImpactBallistic, 4.5, 7.6),
        "kn25salvo" => s(ballistic, whistle, Sfx::ImpactCruise, 3.5, 7.8),
        "hgv" => s(ballistic, None, Sfx::ImpactHyper, 3.5, 6.1),
        "oreshnik" => s(ballistic, None, Sfx::ImpactKinetic, 3.5, 5.4),
        "tomahawk" | "kalibr" => s(cruise, pass, Sfx::ImpactCruise, 3.2, 4.9),
        "barracuda" => s(cruise, pass, Sfx::ImpactCruise, 3.0, 5.6),
        "stormshadow" | "stormsalvo" => s(cruise, pass, Sfx::ImpactCruise, 3.4, 5.9),
        "firestorm" => s(Some(Sfx::Missile), whistle, Sfx::ImpactFire, 3.0, 7.2),
        "harm" => s(Some(Sfx::Jet), pass, Sfx::ImpactCruise, 1.8, 4.4),
        "dronestrike" => s(None, Some((Sfx::Sam, 1.0)), Sfx::BigBoom, 1.2, 2.2),
        "eyes" => s(None, Some((Sfx::Atgm, 0.9)), Sfx::BigBoom, 1.8, 1.8),
        "tanker" => s(Some(Sfx::Jet), None, Sfx::Boom, 0.0, 0.0),
        "tot" => s(None, Some((Sfx::Incoming, 1.2)), Sfx::BigBoom, 3.0, 3.6),
        "brimstone" => s(Some(Sfx::Jet), Some((Sfx::Atgm, 0.9)), Sfx::Boom, 1.2, 3.0),
        "shahedwave" | "lancets" | "kamikazes" | "swarm" => s(Some(Sfx::DroneWave), None, Sfx::Boom, 0.0, 0.0),
        "airdrop" | "paradrop" | "vdvdrop" | "an2drop" | "airlift" | "arsenal" => s(Some(Sfx::Jet), None, Sfx::Boom, 0.0, 0.0),
        _ => None,
    }
}

/// A night raid's bomb hits (x, z) in `ticks`. Its blast is not heard at once.
pub fn night_bomb(tick: u64, ticks: u32, x: i32, z: i32) {
    let at = tick + u64::from(ticks);
    expect(tick, Strike { x, z, r: 8_000, from: at.saturating_sub(3), until: at + 3, hit: Sfx::NightBomb });
}

/// A strike in progress: blasts near (x, z) in these ticks are its own.
struct Strike {
    x: i32,
    z: i32,
    r: i32,
    from: u64,
    until: u64,
    hit: Sfx,
}

static STRIKES: Mutex<Vec<Strike>> = Mutex::new(Vec::new());

/// A power was called on (x, z), milli-units. `speed` is how fast the match
/// runs.
pub fn strike(id: &str, tick: u64, x: i32, z: i32, speed: f32) {
    let Some(s) = signature(id) else { return };
    let (wx, wz) = (x as f32 / 1000.0, z as f32 / 1000.0);
    let speed = speed.max(0.25);
    if let Some(l) = s.launch {
        audio::play_at(l, wx, wz);
    }
    if let Some((w, lead)) = s.way_in {
        let runs = if w == Sfx::CruisePass { 3 } else { 1 };
        for k in 0..runs {
            // The sound itself plays at its own pace, so it is timed back
            // from the hit.
            let at = s.first / speed - lead + k as f32 * 0.45 / speed;
            audio::play_at_later(w, wx + k as f32 * 9.0, wz, at.max(0.0));
        }
    }
    if s.last > 0.0 {
        let t = |secs: f32| (secs * TICKS_PER_SECOND as f32) as u64;
        expect(tick, Strike { x, z, r: 45_000, from: tick + t((s.first - 0.6).max(0.0)), until: tick + t(s.last + 1.0), hit: s.hit });
    }
}

fn expect(tick: u64, s: Strike) {
    if let Ok(mut l) = STRIKES.lock() {
        // Ticks start over with every match.
        l.retain(|o| o.until >= tick && o.from <= tick + 60 * u64::from(TICKS_PER_SECOND));
        l.push(s);
    }
}

/// The sound of the strike a blast at (x, z) belongs to, if it does.
pub fn impact(tick: u64, x: i32, z: i32) -> Option<Sfx> {
    let l = STRIKES.lock().ok()?;
    let d = |s: &&Strike| i64::from(s.x - x).pow(2) + i64::from(s.z - z).pow(2);
    l.iter().filter(|s| (s.from..=s.until).contains(&tick) && d(s) < i64::from(s.r).pow(2)).min_by_key(|s| d(s)).map(|s| s.hit)
}

/* ---------- credits ---------- */

pub const CREDITS_NOTE: &str = "Cut, layered and mixed from these recordings, all changed from the originals. The appearance of U.S. Department of War (DoW) visual information does not imply or constitute DoW endorsement.";

/// [title, by, licence, page] of every recording the effects are made from,
/// from the tables in AUDIO_CREDITS.md.
pub fn credits() -> Vec<[&'static str; 4]> {
    include_str!("../../../AUDIO_CREDITS.md")
        .lines()
        .filter_map(|l| {
            let c: Vec<&str> = l.split('|').map(str::trim).collect();
            let page = c.get(4).filter(|p| p.starts_with("https"))?;
            // "[CC0 1.0](https://...)" reads as "CC0 1.0".
            let lic = c[3].trim_start_matches('[').split(']').next()?;
            Some([c[1], c[2], lic, *page])
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{menu, Source};
    use faultline_core::{Command, Faction};
    use std::collections::HashMap;

    /// A scene to listen to: runs a match without a picture, at its own pace,
    /// and writes down what the speakers would play.
    ///
    /// `FL_SOUND=scene.txt FL_MIX_OUT=scene.wav FL_SFX_LOG=1 FL_VOICE_LOG=1 cargo test --release sound_scene -- --ignored --nocapture`
    ///
    /// One order a line, seconds first: `0 spawn bird 0 c_littlebird -40 8`,
    /// `2 move bird 10 0`, `2 attack bird tank`, `3 enter men bird`, `4 out bird`,
    /// `5 cam 0 0 60`, `6 power 0 nightraid 0 0`, `7 sel men`, `30 end`.
    #[test]
    #[ignore]
    fn sound_scene() {
        let script = std::fs::read_to_string(std::env::var("FL_SOUND").expect("FL_SOUND=<script>")).unwrap();
        let mut orders: Vec<(f32, Vec<&str>)> = script.lines().filter_map(|l| l.split_once(' ')).filter_map(|(t, r)| Some((t.parse().ok()?, r.split_whitespace().collect()))).collect();
        orders.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut setup = menu::Setup::new("dustdevil");
        for (i, (sl, f)) in setup.slots.iter_mut().zip([Faction::Coalition, Faction::Russia]).enumerate() {
            sl.kind = if i == 0 { menu::SlotKind::You } else { menu::SlotKind::Ai(0) };
            sl.faction = Some(f);
        }
        setup.slots[0].general = Some("c_ops".into());
        setup.fog = false;
        let mut m = crate::start_match(&setup, false).unwrap();
        m.seats.iter_mut().for_each(|s| s.ai = None);
        let off = |k: &str| std::env::var_os(k).is_some();
        audio::init(audio::Levels { music: if off("FL_NO_MUSIC") { 0.0 } else { audio::Levels::default().music }, ..Default::default() });
        let mut named: HashMap<String, Vec<EntityId>> = HashMap::new();
        let bases: Vec<(usize, i32, i32)> = m.game().entities.values().filter(|e| e.catalog_id.as_deref().is_some_and(|c| c.ends_with("_hq"))).map(|e| (e.owner, e.x, e.z)).collect();
        eprintln!("headquarters {bases:?}");
        let start = Instant::now();
        let mut ticks = 0;
        loop {
            let t = start.elapsed().as_secs_f32();
            while orders.first().is_some_and(|o| o.0 <= t) {
                let (_, o) = orders.remove(0);
                let n = |k: usize| o[k].parse::<f32>().unwrap();
                // `hq1+12 -8` is that far from the second seat's headquarters.
                let near = |v: &str| {
                    let (seat, off) = v.strip_prefix("hq")?.split_once('+')?;
                    let (_, x, z) = bases.iter().find(|b| Some(b.0) == seat.parse().ok())?;
                    Some((x + (off.parse::<f32>().ok()? * 1000.0) as i32, *z))
                };
                let at = |k: usize| near(o[k]).map_or_else(|| ((n(k) * 1000.0) as i32, (n(k + 1) * 1000.0) as i32), |(x, z)| (x, z + (n(k + 1) * 1000.0) as i32));
                if let Some(r) = m.game().raids.last() {
                    named.insert("team".into(), r.team.clone());
                }
                eprintln!("{t:6.2} {}", o.join(" "));
                let (a, b) = (o.get(1).and_then(|k| named.get(*k)).cloned().unwrap_or_default(), o.get(2).and_then(|k| named.get(*k)).cloned().unwrap_or_default());
                let mut order = None;
                let Source::Local(g) = &mut m.src else { unreachable!() };
                match o[0] {
                    "spawn" => {
                        let seat = n(2) as usize;
                        g.players[seat].credits += 20_000;
                        let ((x, z), old) = (at(4), g.entities.keys().copied().max());
                        g.command(seat, Command::SpawnCatalogUnit { unit_id: o[3].into(), x, z }).unwrap();
                        named.entry(o[1].into()).or_default().extend(g.entities.keys().filter(|k| Some(**k) > old));
                    }
                    "move" => order = Some(Command::Move { ids: a.clone(), x: at(2).0, z: at(2).1 }),
                    "amove" => order = Some(Command::AttackMove { ids: a.clone(), x: at(2).0, z: at(2).1 }),
                    "attack" => order = Some(Command::Attack { ids: a.clone(), target: b[0] }),
                    "enter" => order = Some(Command::Enter { ids: a.clone(), target: b[0] }),
                    "out" => order = Some(Command::Unload { carrier: a[0], one: None }),
                    "sel" => m.sel = a.iter().copied().collect(),
                    "power" => {
                        let ((x, z), seat) = (at(3), n(1) as usize);
                        crate::strikes::dev::ready(g, seat, o[2]);
                        let c = Command::ActivatePower { power_id: o[2].into(), x, z };
                        if seat == 0 {
                            assert!(m.submit(c));
                        } else {
                            g.command(seat, c).unwrap();
                        }
                    }
                    "cam" => (m.cam.x, m.cam.z, m.cam.dist) = (at(1).0 as f32 / 1000.0, at(1).1 as f32 / 1000.0, n(3)),
                    "end" => return,
                    other => panic!("{other}?"),
                }
                // Your own orders go the way a click does, so they are answered.
                if let Some(c) = order {
                    let Source::Local(g) = &mut m.src else { unreachable!() };
                    match a.first().and_then(|i| g.entities.get(i)).map(|e| e.owner) {
                        Some(0) => drop(m.submit(c)),
                        Some(p) => drop(g.command(p, c)),
                        None => {}
                    }
                }
            }
            while (ticks as f32) < t * TICKS_PER_SECOND as f32 {
                m.fast_forward(1);
                ticks += 1;
            }
            audio::set_listener(m.cam.x, m.cam.z, m.cam.dist, m.cam.yaw);
            tick(&m);
            crate::soundtrack::tend(Some(&m));
            crate::voice::tend(Some(&m));
            std::thread::sleep(std::time::Duration::from_millis(12));
        }
    }
}
