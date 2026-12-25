//! What a battlefield sounds like between the shots: engines near the
//! camera, boots, wind, surf, a town, fires and building sites, and the
//! signature of each big strike.
//!
//! [`tick`] looks round the camera ten times a second and steers one loop a
//! kind of thing ([`crate::audio::Loop`]), so two hundred units cost no more
//! voices than ten. It only reads the match.

use crate::audio::{self, Loop, Sfx, Steer};
use crate::{cat, looks, Match};
use faultline_core::{Entity, EntityKind};
use std::sync::Mutex;
use std::time::Instant;

const EVERY: f32 = 0.1;

struct State {
    at: Option<Instant>,
    /// When the foghorn sounds next.
    horn: Option<Instant>,
    rng: u32,
}

static STATE: Mutex<State> = Mutex::new(State { at: None, horn: None, rng: 0x9e37_79b9 });

impl State {
    /// 0..1.
    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng as f32 / u32::MAX as f32
    }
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
        "heli" if !e.parked => match crate::landing::beat(id) {
            // The big ones beat slower and lower.
            Some(k) => (Loop::Heavy, k, k * 1.03, 1.0),
            None => (Loop::Heli, 0.96, 1.04, 0.9),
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
            if (x - cx).abs() > reach || (z - cz).abs() > reach || e.inside.is_some() || !(m.sees_all() || g.sees(team, e)) {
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
            let air = matches!(kind, Loop::Heli | Loop::Heavy | Loop::Jet);
            let Some((v, pan, far)) = hear(x, z, if air { 1.0 } else { 0.6 }) else { continue };
            // A little apart from its neighbours, always the same for one unit.
            let own = 1.0 + ((e.id * 37 % 11) as f32 - 5.0) * 0.008;
            let (v, pitch) = if moving { (v, run) } else { (v * idle, rest) };
            sums[kind as usize].add(v, pan, far, pitch * own);
            if kind == Loop::Tank && moving {
                sums[Loop::Tracks as usize].add(v, pan, far, pitch * own);
            }
        }
    }

    let mut want = [Steer::default(); Loop::N];
    for l in Loop::ALL {
        let i = l as usize;
        let level = match l {
            Loop::Heli | Loop::Jet => 0.35 + 0.65 * low,
            Loop::Heavy => 0.45 + 0.75 * low,
            _ => low * 1.5,
        };
        want[i] = sums[i].steer(level);
    }
    ambience(m, reach, low, &mut want);
    audio::set_loops(&want);
    footsteps(m, &mut st, &marching, zoom);
    if !m.paused && m.map_id == "sanfrancisco" {
        foghorn(m, &mut st, now, reach);
    }
}

/// Wind and wildlife by country and weather, surf by how much of the view is
/// water, a town by its houses.
fn ambience(m: &Match, reach: f32, low: f32, want: &mut [Steer; Loop::N]) {
    let Some((_, w)) = &m.world.map3d else { return };
    let biome = w.info["biome"].as_str().unwrap_or("temperate");
    let look = looks::of(&m.map_id, biome);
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
                if (cx + dx).abs() < w.half && (cz + dz).abs() < w.half && w.height(cx + dx, cz + dz) < 0.0 {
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
    let houses = w.civ.iter().filter(|c| (c.x - cx).hypot(c.z - cz) < reach * 0.4).count();
    if houses > 2 {
        // A city never quite goes quiet, even from high up.
        let hum = if look.night > 0.0 { low.max(0.45) } else { low };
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
        "scudstrike" => s(ballistic, None, Sfx::ImpactBallistic, 5.0, 6.7),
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
        "brimstone" => s(Some(Sfx::Jet), Some((Sfx::Atgm, 0.9)), Sfx::Boom, 1.2, 3.0),
        "shahedwave" | "lancets" | "kamikazes" | "swarm" => s(Some(Sfx::DroneWave), None, Sfx::Boom, 0.0, 0.0),
        "airdrop" | "paradrop" | "vdvdrop" | "an2drop" | "airlift" | "arsenal" | "nightraid" => s(Some(Sfx::Jet), None, Sfx::Boom, 0.0, 0.0),
        _ => None,
    }
}

/// A strike in progress: blasts near (x, z) in these ticks are its own.
struct Strike {
    x: i32,
    z: i32,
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
        let t = |secs: f32| (secs * faultline_core::TICKS_PER_SECOND as f32) as u64;
        if let Ok(mut l) = STRIKES.lock() {
            // Ticks start over with every match.
            l.retain(|o| o.until >= tick && o.from <= tick + 60);
            l.push(Strike { x, z, from: tick + t((s.first - 0.6).max(0.0)), until: tick + t(s.last + 1.0), hit: s.hit });
        }
    }
}

/// The sound of the strike a blast at (x, z) belongs to, if it does.
pub fn impact(tick: u64, x: i32, z: i32) -> Option<Sfx> {
    let l = STRIKES.lock().ok()?;
    let d = |s: &&Strike| i64::from(s.x - x).pow(2) + i64::from(s.z - z).pow(2);
    l.iter().filter(|s| (s.from..=s.until).contains(&tick)).min_by_key(|s| d(s)).filter(|s| d(s) < 45_000i64.pow(2)).map(|s| s.hit)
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
