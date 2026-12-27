//! What a weather front does to the light of a map, and the front told as it
//! comes and goes. What it does to the battle is in the core's `theater.rs`.
use crate::assets3d::World;
use crate::looks::{lin, Look, Weather};
use crate::{Match, MsgKind};
use faultline_core::theater::{Front, Sky, Theater};
use faultline_core::Game;

fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

fn blend(a: u32, b: u32, k: f32) -> u32 {
    let c = |s: u32| mix(((a >> s) & 255) as f32, ((b >> s) & 255) as f32, k).round() as u32;
    c(16) << 16 | c(8) << 8 | c(0)
}

/// The front overhead: what it is and how strong, 0 to 1. The flight over the
/// map sees through most of it.
pub fn now(m: &Match) -> Option<(Sky, f32)> {
    let g = m.game();
    let thin = m.intro.as_ref().map_or(1.0, |i| 1.0 - 0.7 * i.clear());
    g.theater.sky(g.tick).map(|(s, k)| (s, k as f32 / 100.0 * thin))
}

fn sstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Seconds its head runs ahead of what the front does to the battle, and its tail behind.
const AHEAD: f32 = 7.0;
/// Seconds the rules take to bring it to full strength, and give notice of it.
const EDGE: f32 = 25.0;
const NOTICE: f32 = 40.0;

/// The front the picture tour shows (tour.rs): seconds since it came, and which one if not the match's own.
pub static SHOWN: std::sync::Mutex<Option<(f32, Option<Sky>)>> = std::sync::Mutex::new(None);

/// One front on the clock, in seconds: since it came (below 0: until it does),
/// since it was over, and how long it lasts.
struct Spell {
    sky: Sky,
    since: f32,
    past: f32,
    long: f32,
}

impl Spell {
    /// What it leaves on the ground: that builds up over `up` seconds and is gone `down` after it.
    fn left(&self, up: f32, down: f32) -> f32 {
        let most = (self.since.min(self.long) / up).clamp(0.0, 1.0);
        (most - self.past.max(0.0) / down).max(0.0)
    }
}

/// All fronts that have been announced. Read off the match's own clock, so that
/// everybody sees the same, and so does whoever loads it.
fn spells(m: &Match) -> impl Iterator<Item = Spell> + '_ {
    let g = m.game();
    let tps = faultline_core::TICKS_PER_SECOND as f32;
    let secs = move |t: u64| (g.tick as f64 - t as f64) as f32 / tps;
    let shown = *SHOWN.lock().unwrap_or_else(|e| e.into_inner());
    let real = g.theater.fronts.iter().filter(move |_| shown.is_none()).map(move |f| Spell { sky: f.sky, since: secs(f.from), past: secs(f.until), long: (f.until - f.from) as f32 / tps });
    let toured = shown.and_then(|(s, sky)| Some(Spell { sky: sky.or(g.theater.fronts.first().map(|f| f.sky))?, since: s, past: s - 180.0, long: 180.0 }));
    toured.into_iter().chain(real).filter(|s| s.since > -NOTICE)
}

/// As they are numbered in the shader, from 1.
pub const KINDS: [Sky; 4] = [Sky::Sandstorm, Sky::Blizzard, Sky::Fog, Sky::Rain];

/// How far a front that is still on its way shows, or one that has just gone.
fn omen(s: &Spell) -> f32 {
    sstep(-NOTICE, 0.0, s.since) * sstep(35.0, 0.0, s.past)
}

/// Whether anything of a front is to be seen.
pub fn stirs(m: &Match) -> bool {
    spells(m).any(|s| s.past < DRY.max(MELT).max(SWEPT))
}

/// Seconds until the roads are swept, and until nothing is left to see of rain
/// (the mud its water left goes last) and of snow.
const SWEPT: f32 = 260.0;
const DRY: f32 = 440.0;
const MELT: f32 = 430.0;

/// What lies on the ground by the match's own account, 0 to 1: how wet it is,
/// how full its hollows are, how deep the snow.
fn lying(m: &Match) -> [f32; 3] {
    let g = m.game();
    let told = |t: &Theater, tick: u64| { let l = t.lying(tick); [l.soak, l.full, l.snow].map(|v| v as f32 / 1000.0) };
    let shown = *SHOWN.lock().unwrap_or_else(|e| e.into_inner());
    let Some((since, sky)) = shown else { return told(&g.theater, g.tick) };
    let Some(sky) = sky.or(g.theater.fronts.first().map(|f| f.sky)) else { return [0.0; 3] };
    let tps = f64::from(faultline_core::TICKS_PER_SECOND);
    let (from, long) = ((1000.0 * tps) as u64, (180.0 * tps) as u64);
    let mut t = Theater::default();
    t.fronts = vec![Front { sky, from, until: from + long }];
    told(&t, (from as f64 + f64::from(since) * tps).max(0.0) as u64)
}

/// How high mist and fog stand on this map: hollows fill, hills stand out.
fn levels(id: &str, w: &World) -> (f32, f32) {
    static KNOWN: std::sync::Mutex<Option<(String, (f32, f32))>> = std::sync::Mutex::new(None);
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, l)) = known.as_ref().filter(|k| k.0 == id) {
        return *l;
    }
    let mut h: Vec<f32> = (0..64 * 64).map(|i| w.height(((i % 64) as f32 / 31.5 - 1.0) * w.half, ((i / 64) as f32 / 31.5 - 1.0) * w.half).max(0.0)).collect();
    h.sort_by(f32::total_cmp);
    let (low, high) = (h[h.len() / 4], h[h.len() * 9 / 10]);
    let l = (low + 0.8 + (0.2 * (high - low)).min(1.2), low + 4.2 + (0.3 * (high - low)).min(3.0));
    *known = Some((id.to_owned(), l));
    l
}

/// A stroke of lightning, far off: seconds since, which side it stands on, and how near, 0 to 1.
#[derive(Clone, Copy)]
pub struct Bolt {
    pub n: u32,
    pub age: f32,
    pub side: f32,
    pub near: f32,
}

/// The last stroke of the rain overhead. Now and then, never in a hurry.
pub fn bolt(m: &Match) -> Option<Bolt> {
    const EVERY: f32 = 13.0;
    let s = spells(m).find(|s| s.sky == Sky::Rain && s.since > -20.0 && s.past < -8.0)?;
    let t = s.since + 26.0;
    let n = (t / EVERY) as u32;
    let r = |k: u32| crate::dressing::hash(n as f32, k as f32, 23);
    let age = t - (n as f32 + r(1) * 0.3) * EVERY;
    (age >= 0.0 && r(2) < 0.72).then(|| Bolt { n, age, side: if r(3) < 0.5 { 1.0 } else { -1.0 }, near: r(4) * sstep(-20.0, 20.0, s.since) })
}

/// How loud the storm wind and the rain are, 0 to 1.
pub fn heard(m: &Match) -> (f32, f32) {
    let (mut gale, mut rain) = (0.0f32, 0.0f32);
    for s in spells(m) {
        let (o, k) = (omen(&s), sstep(0.0, EDGE, s.since) * sstep(0.0, EDGE, -s.past));
        match s.sky {
            Sky::Sandstorm | Sky::Blizzard => gale = gale.max(0.3 * o + 0.7 * k),
            Sky::Rain => {
                gale = gale.max(0.12 * o + 0.18 * k);
                rain = rain.max(sstep(-7.0, 8.0, s.since) * sstep(5.0, -14.0, s.past));
            }
            Sky::Fog => {}
        }
    }
    (gale, rain)
}

/// How bright its light is by now: up at once, a second stroke, and gone.
fn flash(b: &Bolt) -> f32 {
    let one = |x: f32, k: f32| if x < 0.0 { 0.0 } else { (x / 0.07).min(1.0) * (-x * k).exp() };
    (one(b.age, 6.0) + 0.8 * one(b.age - 0.34, 3.4)) * (0.35 + 0.65 * b.near)
}

/// `look` with the fronts there are, and with what they have left behind.
pub fn over(m: &Match, look: &Look) -> Look {
    let mut l = *look;
    let Some((id, w)) = &m.world.map3d else { return l };
    let (dawn, fog) = levels(id, w);
    (l.mist[0], l.mist[1]) = (dawn, 3.2);
    l.own_k = l.weather_k;
    // Metres along the wind from the middle of the map until all of it is past.
    let reach = w.half * 1.362 + 60.0;
    let [soak, full, snow] = lying(m);
    // Fog leaves no more than dew.
    let dew = if spells(m).all(|s| s.sky == Sky::Fog) { 0.5 } else { 1.0 };
    (l.air[0], l.air[2], l.flood) = (soak * dew, snow, [full, full, 0.0]);
    // How much of the light there was the ground is left with.
    let mut keep = 1.0;
    for s in spells(m) {
        let o = omen(&s);
        let k = sstep(0.0, EDGE, s.since) * sstep(0.0, EDGE, -s.past);
        let pace = 2.0 * reach / (EDGE + AHEAD);
        let (head, tail) = (pace * (s.since + AHEAD) - reach, pace * (s.past + EDGE) - reach);
        // Its number in the shader, the colour of the air, how thick it is, how fast it drives, how soft its edge.
        let (code, air, thick, speed, soft) = match s.sky {
            Sky::Sandstorm => (1.0, 0xa08058, 0.62, 0.35, 22.0),
            Sky::Blizzard => (2.0, 0xbcc8d6, 0.46, 0.5, 70.0),
            Sky::Fog => (3.0, 0xd3d9de, 0.18, 0.1, 130.0),
            Sky::Rain => (4.0, 0x909ca8, 0.13, 0.35, 110.0),
        };
        if head > -reach && tail < reach {
            let c = lin(air);
            l.storm = [c[0], c[1], c[2], thick];
            l.front = [code, head, tail, soft];
            l.drive = speed;
        }
        l.lamps = l.lamps.max(lamps(s.sky, k));
        match s.sky {
            Sky::Sandstorm => {
                l.sun = blend(l.sun, 0xf0c890, 0.6 * k);
                l.hemi_sky = blend(l.hemi_sky, 0xd0b48c, 0.6 * k);
                l.sun_i *= 1.0 - 0.42 * k;
                // It takes the day away: everything goes dim and brown.
                keep *= 1.0 - 0.36 * k * (1.0 - l.night);
                // The sun breaks through in patches.
                l.clouds = mix(l.clouds, 0.55, o);
                l.cloud_dark = mix(l.cloud_dark, 0.45, o);
                l.sat *= 1.0 - 0.12 * k;
                l.weather = Weather::Dust;
                l.own_k = look.weather_k.max(0.2);
                l.weather_k = l.own_k + 1.5 * k.max(0.5 * sstep(-6.0, 0.0, s.since) * sstep(4.0, 0.0, s.past));
                l.air[3] = l.air[3].max(s.left(60.0, SWEPT));
            }
            Sky::Blizzard => {
                l.sun_i *= 1.0 - 0.18 * o - 0.36 * k;
                // White ground gives light enough of its own.
                keep *= 1.0 - 0.2 * k * (1.0 - l.night);
                l.sat *= 1.0 - 0.15 * k;
                l.clouds = mix(l.clouds, 0.8, o);
                l.own_k = if look.weather == Weather::Snow { look.weather_k } else { 0.0 };
                (l.weather, l.weather_k) = (Weather::Snow, l.own_k + 1.1 * k.max(0.5 * sstep(-6.0, 0.0, s.since) * sstep(4.0, 0.0, s.past)));
            }
            Sky::Fog => {
                l.sun_i *= 1.0 - 0.12 * o - 0.26 * k;
                l.sat *= 1.0 - 0.10 * k;
                l.mist = [mix(dawn, fog, k), 3.2 + 1.8 * k, l.mist[2].max(0.1 * k)];
            }
            Sky::Rain => {
                // Overcast: hardly a shadow, light from all of a pale sky. By
                // night the moon still finds its way through.
                l.sun_i *= 1.0 - (0.25 * o + 0.3 * k) * (1.0 - 0.6 * l.night);
                l.env_top = blend(l.env_top, 0x98a5b2, 0.7 * k * (1.0 - l.night));
                l.env_hor = blend(l.env_hor, 0xc0c8ce, 0.7 * k * (1.0 - l.night));
                l.hemi_sky = blend(l.hemi_sky, 0xc4ced8, (0.25 * o + 0.4 * k) * (1.0 - 0.7 * l.night));
                l.hemi_gnd = blend(l.hemi_gnd, 0x7c7e7c, 0.4 * k * (1.0 - l.night));
                l.clouds = mix(l.clouds, 0.8, o);
                l.cloud_dark = mix(l.cloud_dark, 0.3, o);
                l.sat *= 1.0 - 0.08 * k;
                l.own_k = 0.0;
                (l.weather, l.weather_k) = (Weather::Rain, k.max(0.5 * sstep(-6.0, 0.0, s.since) * sstep(4.0, 0.0, s.past)));
                l.air[1] = k;
                if s.past > 0.0 {
                    l.flood[1] = 1.0;
                    l.flood[2] = l.flood[2].max(sstep(0.0, 60.0, s.past) * sstep(DRY, 190.0, s.past));
                }
            }
        }
    }
    // Wet things are darker already: what the clouds take the sky gives back.
    keep *= mix(1.0, mix(1.06, 1.34, l.night), l.air[0]);
    let [sun, sky, rest] = crate::daylight::given(&l);
    let want = crate::daylight::given(look).iter().sum::<f32>() * keep;
    l.amb_i *= ((want - sun - rest) / sky.max(1e-3)).clamp(1.0, 4.0);
    if let Some((b, f)) = bolt(m).map(|b| (b, flash(&b))).filter(|b| b.1 > 0.01) {
        l.amb_i *= 1.0 + 0.55 * f * mix(1.0, 1.7, l.night);
        l.env_hor = blend(l.env_hor, 0xdfe8ff, 0.5 * f);
        l.glow = [l.glow[0] + 0.62 * f, l.glow[1] + 0.72 * f, l.glow[2] + 1.0 * f, b.side];
    }
    l
}

/// How far people have their lamps on under it.
pub fn lamps(sky: Sky, k: f32) -> f32 {
    k * if sky == Sky::Rain { 0.5 } else { 1.0 }
}

/// What it does here, in a few words: to the ground, and to whose sight.
pub fn means(g: &Game, sky: Sky) -> String {
    let id = g.map.as_ref().map_or("", |m| m.id.as_str());
    let floods = || g.terrain.as_ref().is_some_and(|t| t.lay.hollows.iter().any(|h| !h.ford));
    match crate::cat::map(id).and_then(|d| d["flood"].as_str()) {
        Some(what) if sky == Sky::Rain && floods() => {
            let (first, rest) = what.split_at(1);
            format!("{}{rest}; tracks and swimmers still pass. {}", first.to_uppercase(), sight(sky))
        }
        _ if sky == Sky::Blizzard => format!("Drifts slow wheels. {}", sight(sky)),
        _ => sight(sky).into(),
    }
}

fn sight(sky: Sky) -> &'static str {
    match sky {
        Sky::Sandstorm => "Eyes and drones lose almost half their reach. Radar sees through it.",
        Sky::Blizzard => "Eyes and drones lose reach. Thermal sights and radar hardly do.",
        Sky::Fog => "Eyes lose reach. Thermal sights and radar hardly do.",
        Sky::Rain => "Everything sees a little less, thermal sights most.",
    }
}

/// Flares on their parachutes, and the pools of searchlights going round.
pub fn lit(g: &Game, night: f32, y: impl Fn(f32, f32) -> f32, seen: &dyn Fn(i32, i32) -> bool, out: &mut Vec<([f32; 4], [f32; 4])>) {
    let mut add = |p: [f32; 4], c: [f32; 3], k: f32| out.insert(0, (p, [c[0] * k, c[1] * k, c[2] * k, k]));
    for l in g.craft.lights.iter().filter(|l| l.from <= g.tick) {
        let (x, z) = (l.x as f32 / 1000.0, l.z as f32 / 1000.0);
        let t: f32 = (g.tick - l.from) as f32 / (l.until - l.from).max(1) as f32;
        let k = f32::min(t * 12.0, 1.0) * f32::min((1.0 - t) * 8.0, 1.0);
        // As bright on the ground all the way down, though it hangs high.
        let up = 26.0 - 10.0 * t;
        add([x, y(x, z) + up, z, 42.0], [1.0, 0.86, 0.62], (0.7 + 1.9 * night) * (up * up * 0.085 + 1.0) * k);
    }
    if night < 0.2 {
        return;
    }
    for (id, gaze) in &g.theater.gaze {
        let Some(e) = g.entities.get(id).filter(|e| e.catalog_id.as_deref() == Some("korea_tower")) else { continue };
        let a = (g.tick as f32 / 16.0 + *id as f32 * 5.0) * std::f32::consts::PI / 16.0;
        let far = gaze.reach as f32 / 1000.0 * 0.5;
        let (x, z) = (e.x as f32 / 1000.0 + a.cos() * far, e.z as f32 / 1000.0 + a.sin() * far);
        if seen(e.x, e.z) {
            add([x, y(x, z) + 5.0, z, 15.0], [0.9, 0.95, 1.0], 5.0 * night);
        }
    }
}

/// Say so when a front is on its way, and when night falls.
pub fn tell(m: &mut Match, was: u64) {
    let g = m.game();
    let (tick, t) = (g.tick, &g.theater);
    if !t.on {
        return;
    }
    let span = 15 * u64::from(faultline_core::TICKS_PER_SECOND);
    let cut = g.craft.cut.iter().any(|c| c.0 == m.me && was + span < c.1 && c.1 <= tick + span);
    let due = t.fronts.iter().find(|f| {
        let at = f.from.saturating_sub(faultline_core::theater::NOTICE).max(1);
        was < at && at <= tick
    });
    let over = t.fronts.iter().find(|f| was < f.until && f.until <= tick).map(|f| f.sky);
    let (a, b) = (t.dark(was), t.dark(tick));
    let (due, falls, breaks) = (due.map(|f| f.sky), a < 50 && b >= 50, a >= 50 && b < 50);
    if let Some(s) = due {
        let secs = faultline_core::theater::NOTICE / u64::from(faultline_core::TICKS_PER_SECOND);
        let what = means(m.game(), s);
        m.msg(&format!("{} in {secs} s. {what}", s.name()), MsgKind::Warn, None);
    }
    if cut {
        m.msg("Data net cut: your radars and thermal sights are dark for 15 s.", MsgKind::Warn, None);
    }
    if let Some(s) = over {
        m.msg(&format!("{} has passed.", s.name()), MsgKind::Info, None);
    }
    if falls {
        m.msg("Night falls. Eyes lose reach; thermal sights and radar don't.", MsgKind::Info, None);
    }
    if breaks {
        m.msg("Day breaks.", MsgKind::Info, None);
    }
}
