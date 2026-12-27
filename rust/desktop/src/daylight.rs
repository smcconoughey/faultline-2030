//! Day and night: the time of day of a match, and the light a map has at that
//! hour. It starts at an hour drawn from the match's seed and moves on with its
//! ticks, some eight hours in a match, so everybody who sees the match, live or
//! later, sees the same. Only looks: the rules never hear of it.
//!
//! Every hour is mixed from the map's own look (`looks.rs`), which is its full
//! day, and a palette for that hour that takes on the map's own tint.
use crate::looks::{lin, Look};
use crate::Match;
use std::sync::OnceLock;

/// Maps whose one light is part of them: a low mountain sun, and the polar day.
fn fixed(map: &str) -> bool {
    matches!(map, "falkenjoch" | "manifold")
}

/// Whether the light of this map moves at all.
pub fn moves(map: &str) -> bool {
    !fixed(map)
}

/* ---------- the clock ---------- */

/// Hours against minutes of play. Morning and evening take their time, the
/// middle of the night passes sooner.
const CLOCK: [(f32, f32); 6] = [(0.0, 0.0), (4.5, 9.0), (8.5, 25.0), (15.5, 44.0), (19.5, 61.0), (24.0, 70.0)];
const CYCLE: f32 = 70.0;

fn along(t: f32, from: impl Fn(&(f32, f32)) -> f32, to: impl Fn(&(f32, f32)) -> f32) -> f32 {
    let i = CLOCK.windows(2).position(|w| t < from(&w[1])).unwrap_or(CLOCK.len() - 2);
    let (a, b) = (&CLOCK[i], &CLOCK[i + 1]);
    to(a) + (t - from(a)) / (from(b) - from(a)) * (to(b) - to(a))
}

/// The hour `mins` minutes of play after `start`.
fn later(start: f32, mins: f32) -> f32 {
    let at = along(start.rem_euclid(24.0), |c| c.0, |c| c.1) + mins;
    along(at.rem_euclid(CYCLE), |c| c.1, |c| c.0)
}

/// When matches begin in a map that is a city by night: dusk, night, and night into dawn.
const DARK_STARTS: [(f32, f32, f32); 3] = [(18.5, 19.2, 35.0), (19.6, 23.5, 35.0), (1.0, 3.4, 30.0)];
/// It stays between these.
const DARK: (f32, f32) = (18.5, 5.5);

fn start(seed: u32, table: &[(f32, f32, f32)]) -> f32 {
    let mut x = u64::from(seed) ^ 0x5bd1_e995_7f4a_7c15;
    let mut roll = || {
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        x ^= x >> 31;
        (x >> 40) as f32 / (1u64 << 24) as f32
    };
    let (mut pick, at) = (roll() * 100.0, roll());
    for &(a, b, k) in table {
        if pick < k {
            return a + (b - a) * at;
        }
        pick -= k;
    }
    table[0].0
}

/// The seed a match was made with, read off its dice before the first throw.
pub fn seed(game: &faultline_core::Game) -> u32 {
    // Times 977 plus 5, undone.
    game.rng.state().wrapping_sub(5).wrapping_mul(0xd225_3531)
}

/// FL_HOUR=<0..24> pins the hour, FL_HOUR=<hour>:<speed> starts there and runs so many times faster,
/// FL_HOUR=off is the setting switched off.
fn pinned() -> Option<(f32, f32)> {
    static PIN: OnceLock<Option<(f32, f32)>> = OnceLock::new();
    *PIN.get_or_init(|| {
        let v = std::env::var("FL_HOUR").ok()?;
        let (h, k) = v.split_once(':').unwrap_or((&v, "0"));
        Some((h.trim().parse().ok()?, k.trim().parse().ok()?))
    })
}

/// The hour the picture tour asks for (tour.rs), below zero for the setting off.
pub static SHOWN: std::sync::Mutex<Option<f32>> = std::sync::Mutex::new(None);

/// The hour of a match, if the light moves: what everything that goes by the
/// time of day asks.
pub fn hour(m: &Match) -> Option<f32> {
    let h = plain_hour(m)?;
    Some(m.intro.as_ref().map_or(h, |i| i.hour(h)))
}

fn plain_hour(m: &Match) -> Option<f32> {
    static OFF: OnceLock<bool> = OnceLock::new();
    if fixed(&m.map_id) || *OFF.get_or_init(|| std::env::var("FL_HOUR").is_ok_and(|v| v == "off")) {
        return None;
    }
    if let Some(h) = *SHOWN.lock().unwrap_or_else(|e| e.into_inner()) {
        return (h >= 0.0).then_some(h);
    }
    match pinned() {
        Some((h, 0.0)) => Some(h),
        Some((h, k)) => Some(later(h, played(m) * k)),
        None => clock(m),
    }
}

/// Minutes of play so far.
fn played(m: &Match) -> f32 {
    m.game().tick as f32 / (60.0 * faultline_core::TICKS_PER_SECOND as f32)
}

/// Where the hour comes from: the rules, or in a city that is always lit the
/// match's seed and its ticks.
fn clock(m: &Match) -> Option<f32> {
    if !night_map(&m.map_id) {
        return m.game().theater.hour(m.game().tick).map(|h| h as f32 / 1000.0);
    }
    let from = start(m.setup.seed, &DARK_STARTS);
    // On to first light and no further.
    let left = (along(DARK.1, |c| c.0, |c| c.1) - along(from, |c| c.0, |c| c.1)).rem_euclid(CYCLE);
    Some(later(from, played(m).min(left)))
}

fn night_map(map: &str) -> bool {
    map == "sanfrancisco"
}

/// The light of a match now: `base` itself when it does not move.
pub fn of(m: &Match, base: &Look, biome: &str) -> Look {
    let light = hour(m).map_or(*base, |h| at(base, biome, h));
    crate::storms::over(m, &light)
}

/// How dark it is, from 0 by day to 1 by night: how far people have their
/// lights on. A map whose light stands still answers for its own.
pub fn dark(m: &Match) -> f32 {
    let still = || crate::cat::map(&m.map_id).map_or(0.0, |d| crate::looks::of(&m.map_id, d["biome"].as_str().unwrap_or("temperate")).night);
    let lamps = hour(m).map_or_else(still, |h| lit(h.rem_euclid(24.0), night_map(&m.map_id)));
    crate::storms::now(m).map_or(lamps, |(sky, k)| lamps.max(crate::storms::lamps(sky, k)))
}

/// How far the lamps are on at `h`. A city never quite goes to bed: its lights
/// are on from before sunset until the sun is up.
fn lit(h: f32, city: bool) -> f32 {
    if city {
        sstep(17.0, 18.2, h) + sstep(6.7, 5.7, h)
    } else {
        Key::at(h).lamps
    }
}

/// Whether something with this number has its lamps on: each comes on at its
/// own moment while `lamps` goes from 0 to 1.
pub fn on(lamps: f32, id: u32) -> bool {
    lamps > 0.05 + 0.85 * (id.wrapping_mul(0x9e37_79b9) >> 16) as f32 / 65536.0
}

/// Where the street lamps of the map at hand hang, for their bulbs.
pub static POSTS: std::sync::Mutex<Vec<[f32; 4]>> = std::sync::Mutex::new(Vec::new());

/// What the hour does to the colours of the small map.
pub fn map_tint(l: &Look) -> eframe::egui::Color32 {
    let (sun, low) = (rgb(l.sun), 0.5 * sstep(34.0, 14.0, l.sun_el) * (1.0 - l.night));
    let c = [0.5, 0.58, 0.82].iter().zip(sun).map(|(n, s)| mix(mix(1.0, s, low), *n, l.night)).collect::<Vec<_>>();
    let [r, g, b] = [c[0], c[1], c[2]].map(|v| (v * 255.0) as u8);
    eframe::egui::Color32::from_rgb(r, g, b)
}

/* ---------- the light ---------- */

/// The light of one hour over plain country, before a map tints it.
#[derive(Clone, Copy)]
pub struct Key {
    pub h: f32,
    /// How much of the map's own look there is in it.
    pub own: f32,
    pub sun: u32,
    pub sky: u32,
    pub gnd: u32,
    pub top: u32,
    pub hor: u32,
    pub fog: u32,
    pub haze: u32,
    pub shade: u32,
    pub light: u32,
    pub amb: f32,
    pub exp: f32,
    /// Mist on top of the map's own.
    pub mist: f32,
    pub sat: f32,
    pub con: f32,
    pub night: f32,
    pub lamps: f32,
    /// Light on open water and thrown back by the ground.
    pub level: f32,
}

const NIGHT: Key = Key { h: 20.0, own: 0.0, sun: 0x92b2ff, sky: 0x6f92ea, gnd: 0x343e58, top: 0x1a2c52, hor: 0x33446a, fog: 0x1c2a46, haze: 0x33456a, shade: 0x1c2c58, light: 0xe6ecfa, amb: 0.95, exp: 1.5, mist: 0.0, sat: 0.92, con: 1.05, night: 1.0, lamps: 1.0, level: 0.2 };

const KEYS: [Key; 14] = [
    Key { h: 4.3, mist: 0.06, ..NIGHT },
    // Blue hour, a rose rim over the hills, mist in the valleys.
    Key { h: 5.2, own: 0.0, sun: 0x92b2ff, sky: 0x6c8cf0, gnd: 0x4a4c60, top: 0x2c4a8a, hor: 0xc0948e, fog: 0x55688e, haze: 0x7488ae, shade: 0x28365e, light: 0xf0eaf0, amb: 3.6, exp: 1.36, mist: 0.22, sat: 1.0, con: 1.05, night: 0.62, lamps: 0.95, level: 0.3 },
    Key { h: 5.85, own: 0.0, sun: 0xffb08c, sky: 0x94b4e4, gnd: 0x5a5250, top: 0x587ac6, hor: 0xf4bc9e, fog: 0x9896b0, haze: 0xb0acbc, shade: 0x36426e, light: 0xffeae0, amb: 3.0, exp: 1.24, mist: 0.32, sat: 1.0, con: 1.0, night: 0.18, lamps: 0.45, level: 0.5 },
    // Sunrise.
    Key { h: 6.6, own: 0.08, sun: 0xffc68e, sky: 0xacc2ee, gnd: 0x6a5c4a, top: 0x7098da, hor: 0xf8cca0, fog: 0xd4c2b8, haze: 0xe0ccba, shade: 0x46506c, light: 0xfff0de, amb: 2.4, exp: 1.16, mist: 0.28, sat: 1.02, con: 1.02, night: 0.0, lamps: 0.0, level: 0.8 },
    Key { h: 8.2, own: 0.5, sun: 0xffdaaa, sky: 0xc0d2ff, gnd: 0x6a5e46, top: 0x82aee6, hor: 0xeedec6, fog: 0xccd0d4, haze: 0xd6d6d4, shade: 0x42506c, light: 0xfff4e2, amb: 1.45, exp: 1.05, mist: 0.08, sat: 1.0, con: 1.02, night: 0.0, lamps: 0.0, level: 1.0 },
    // Full day: the map's own look, under a whiter sun.
    Key { h: 10.4, own: 0.88, sun: 0xfff4e4, sky: 0xd2e4ff, gnd: 0x6a5e46, top: 0x8cbaec, hor: 0xdce6ec, fog: 0xc8d6dc, haze: 0xd0dade, shade: 0x404a5a, light: 0xfff6e8, amb: 1.0, exp: 1.0, mist: 0.0, sat: 1.0, con: 1.0, night: 0.0, lamps: 0.0, level: 1.0 },
    Key { h: 14.4, own: 0.92, sun: 0xfff2de, sky: 0xd2e4ff, gnd: 0x6a5e46, top: 0x8cbaec, hor: 0xdee6e8, fog: 0xc8d6dc, haze: 0xd0dade, shade: 0x404a5a, light: 0xfff6e6, amb: 1.0, exp: 1.0, mist: 0.0, sat: 1.0, con: 1.0, night: 0.0, lamps: 0.0, level: 1.0 },
    Key { h: 15.8, own: 0.55, sun: 0xffe0ae, sky: 0xc2d2fc, gnd: 0x6e5e42, top: 0x82aae2, hor: 0xf0dcb8, fog: 0xd2cec2, haze: 0xd8d0c0, shade: 0x424e6c, light: 0xfff2dc, amb: 1.35, exp: 1.05, mist: 0.02, sat: 1.0, con: 1.02, night: 0.0, lamps: 0.0, level: 0.97 },
    // Golden hour.
    Key { h: 16.9, own: 0.1, sun: 0xffcc8a, sky: 0xa8c0ee, gnd: 0x72593c, top: 0x7699da, hor: 0xf8cf98, fog: 0xd8c2a6, haze: 0xdec6a6, shade: 0x444c66, light: 0xfff0dc, amb: 2.1, exp: 1.14, mist: 0.08, sat: 1.03, con: 1.03, night: 0.0, lamps: 0.0, level: 0.86 },
    // Sunset.
    Key { h: 17.7, own: 0.0, sun: 0xffb67e, sky: 0x9cb8e8, gnd: 0x625648, top: 0x5a76be, hor: 0xf4ba8c, fog: 0xb69c98, haze: 0xc8ae9e, shade: 0x3a4462, light: 0xffeadc, amb: 2.8, exp: 1.28, mist: 0.1, sat: 1.0, con: 1.02, night: 0.06, lamps: 0.2, level: 0.62 },
    // Afterglow.
    Key { h: 18.35, own: 0.0, sun: 0xffa680, sky: 0x82a2ec, gnd: 0x4e4e58, top: 0x3a5eac, hor: 0xeaa282, fog: 0x6c7ca0, haze: 0x7c8cb0, shade: 0x22386c, light: 0xfaece2, amb: 3.0, exp: 1.32, mist: 0.14, sat: 0.96, con: 1.05, night: 0.32, lamps: 0.8, level: 0.42 },
    // Blue hour.
    Key { h: 19.0, own: 0.0, sun: 0x92b2ff, sky: 0x6c90f0, gnd: 0x444a5e, top: 0x26467e, hor: 0x8c80a0, fog: 0x3a4e76, haze: 0x4c648e, shade: 0x24325a, light: 0xf2ecee, amb: 2.7, exp: 1.42, mist: 0.08, sat: 1.0, con: 1.06, night: 0.72, lamps: 0.96, level: 0.28 },
    NIGHT,
    Key { h: 28.3, mist: 0.06, ..NIGHT },
];

/// Way of the main light by the hour: azimuth and elevation. The sun comes up
/// on the right, goes round behind the viewer and down on the left, never lower
/// than a shadow can bear; while it has no strength left the way swings over to
/// the moon, high on the right.
const PATH: [(f32, f32, f32); 17] = [
    (4.3, 124.0, 37.0),
    (5.45, 134.0, 33.0),
    (5.68, 2.0, 13.5),
    (6.3, 6.0, 13.5),
    (7.0, 13.0, 18.0),
    (8.5, 26.0, 31.0),
    (10.5, 42.0, 46.0),
    (12.3, 58.0, 54.0),
    (14.0, 98.0, 47.0),
    (15.2, 126.0, 36.0),
    (16.2, 141.0, 26.0),
    (17.0, 152.0, 18.0),
    (17.6, 160.0, 14.0),
    (18.34, 172.0, 13.5),
    (18.52, 28.0, 32.0),
    (20.0, 46.0, 40.0),
    (24.0, 66.0, 46.0),
];

fn sstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Where the light comes from at `h`, and its share of sun and of moon.
fn heaven(h: f32) -> (f32, f32, f32, f32) {
    let i = PATH.partition_point(|p| p.0 <= h);
    let (a, b) = match i {
        // The moon goes on past midnight.
        0 => (PATH[16], PATH[0]),
        i if i == PATH.len() => (PATH[16], PATH[16]),
        i => (PATH[i - 1], PATH[i]),
    };
    let from = if i == 0 { 0.0 } else { a.0 };
    let t = ((h - from) / (b.0 - from).max(1e-3)).clamp(0.0, 1.0);
    let sun = sstep(5.68, 6.4, h) * sstep(18.34, 17.6, h);
    let moon = if h > 12.0 { sstep(18.5, 19.15, h) } else { sstep(5.47, 4.85, h) };
    (a.1 + (b.1 - a.1) * t, a.2 + (b.2 - a.2) * t, sun, moon)
}

fn rgb(c: u32) -> [f32; 3] {
    [16, 8, 0].map(|s| ((c >> s) & 255) as f32 / 255.0)
}

fn hex(c: [f32; 3]) -> u32 {
    c.iter().fold(0, |a, v| a << 8 | (v.clamp(0.0, 1.0) * 255.0).round() as u32)
}

fn lum(c: [f32; 3]) -> f32 {
    c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722
}

fn blend(a: u32, b: u32, t: f32) -> u32 {
    let (a, b) = (rgb(a), rgb(b));
    hex([0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t))
}

/// `c` with some of what sets `own` apart from `plain`, no brighter or darker.
fn tinted(c: u32, own: u32, plain: u32, much: f32) -> u32 {
    let (c, a, b) = (rgb(c), rgb(own), rgb(plain));
    let t = [0, 1, 2].map(|i| c[i] * ((a[i] + 0.05) / (b[i] + 0.05)).powf(much));
    let k = lum(c) / lum(t).max(1e-3);
    hex(t.map(|v| v * k))
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

impl Key {
    fn at(h: f32) -> Key {
        static ALL: OnceLock<Vec<Key>> = OnceLock::new();
        let all = ALL.get_or_init(|| crate::tour::hours(KEYS.to_vec()));
        let h = if h < all[0].h { h + 24.0 } else { h };
        let i = all.partition_point(|k| k.h <= h).clamp(1, all.len() - 1);
        let (a, b) = (&all[i - 1], &all[i]);
        let t = ((h - a.h) / (b.h - a.h)).clamp(0.0, 1.0);
        let (c, f) = (|a, b| blend(a, b, t), |a, b| mix(a, b, t));
        Key {
            h,
            own: f(a.own, b.own),
            sun: c(a.sun, b.sun),
            sky: c(a.sky, b.sky),
            gnd: c(a.gnd, b.gnd),
            top: c(a.top, b.top),
            hor: c(a.hor, b.hor),
            fog: c(a.fog, b.fog),
            haze: c(a.haze, b.haze),
            shade: c(a.shade, b.shade),
            light: c(a.light, b.light),
            amb: f(a.amb, b.amb),
            exp: f(a.exp, b.exp),
            mist: f(a.mist, b.mist),
            sat: f(a.sat, b.sat),
            con: f(a.con, b.con),
            night: f(a.night, b.night),
            lamps: f(a.lamps, b.lamps),
            level: f(a.level, b.level),
        }
    }
}

/// What the light of a look makes of level open ground, before the eye: from
/// the sun, from the sky and from the horizon, as the shader adds them up.
fn ground(l: &Look) -> [f32; 3] {
    let y = |c: u32| lum(lin(c));
    let high = l.sun_el.to_radians().sin();
    [y(l.sun) * l.sun_i * 1.3 * high, 0.6 * y(l.hemi_sky) * l.amb_i, 0.6 * (0.65 * y(l.env_top) + 0.45 * lum([l.glow[0], l.glow[1], l.glow[2]]))]
}

/// The same under the clouds there are, as the eye has it.
pub fn given(l: &Look) -> [f32; 3] {
    let [sun, sky, rest] = ground(l);
    [sun * (1.0 - l.clouds.min(1.0) * l.cloud_dark), sky, rest].map(|v| v * l.exposure)
}

/// Least light on the ground at any hour, of what the map has at noon: under a
/// low sun, where long shadows take their share of the picture, and by night.
const FLOOR: (f32, f32) = (0.84, 0.61);
/// How much of it is the moon's, while that is up.
const MOONLIT: f32 = 0.46;

/// The look of a map at hour `h`.
pub fn at(base: &Look, biome: &str, h: f32) -> Look {
    let h = h.rem_euclid(24.0);
    let plain = Look::biome("temperate");
    // A map that is a city by night has its own look then, and its country's by day.
    let dark = base.night > 0.0;
    let day = if dark { Look::biome(biome) } else { *base };
    let own_night = if dark { sstep(18.5, 20.2, h) + sstep(5.5, 4.0, h) } else { 0.0 };
    let k = Key::at(h);
    let (az, el, sun, moon) = heaven(h);
    let c = |key: u32, own: fn(&Look) -> u32, much: f32| {
        let day = blend(tinted(key, own(&day), own(&plain), much), own(&day), k.own);
        blend(day, own(base), own_night)
    };
    let f = |v: f32, own: fn(&Look) -> f32| mix(v, own(base), own_night);

    let high = |el: f32| el.to_radians().sin();
    // As the sun sinks it lights the ground less, but the eye makes up for much of it.
    let sun_i = day.sun_i * (high(day.sun_el) / high(el)).powf(0.62).min(1.55);
    // Snow by moonlight is bright enough.
    let snow = biome == "winter";
    let moon_i = if dark { base.sun_i } else if snow { 2.1 } else { 3.3 };
    let amb = mix(k.amb * day.amb_i.powf(0.5) * if snow && k.night > 0.0 { 1.0 - 0.2 * k.night } else { 1.0 }, day.amb_i, k.own);
    let level = f(k.level, |_| 1.0);
    // Between sun and moon no shadow of a cloud may jump either.
    let swing = sstep(0.0, 0.25, sun.max(moon));
    let water = |own: fn(&Look) -> u32| {
        let w = lin(own(&day));
        // Under a dark sky it keeps its hue and loses its glow.
        let blue = [0.72, 0.95, 1.25].map(|t| 1.0 + (t - 1.0) * k.night);
        let srgb = |v: f32| if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
        blend(hex([0, 1, 2].map(|i| srgb(w[i] * k.level * blue[i]))), own(base), own_night)
    };
    // While the sun is just out of sight its side of the sky still lights things.
    let below = (1.0 - sun) * sstep(4.4, 5.6, h) * sstep(19.8, 18.4, h) + 0.35 * sun * sstep(30.0, 14.0, el);
    let rose = lin(c(k.hor, |l| l.env_hor, 0.4));
    let pale = lum(rose);
    let rose = rose.map(|v| mix(v, pale, 0.15) * 4.8 * below * (1.0 - own_night));
    let mut look = Look {
        sun_az: f(az, |l| l.sun_az),
        sun_el: f(el, |l| l.sun_el),
        sun: c(k.sun, |l| l.sun, if moon > 0.0 { 0.0 } else { 0.3 }),
        sun_i: sun_i * sun + moon_i * moon,
        hemi_sky: c(k.sky, |l| l.hemi_sky, 0.4),
        hemi_gnd: c(k.gnd, |l| l.hemi_gnd, 0.5),
        amb_i: f(amb, |l| l.amb_i),
        env_top: c(k.top, |l| l.env_top, 0.35),
        env_hor: c(k.hor, |l| l.env_hor, 0.4),
        fog: c(k.fog, |l| l.fog, 0.4),
        haze: c(k.haze, |l| l.haze, 0.4),
        haze_k: f((day.haze_k + 0.45 * k.mist).min(0.45), |l| l.haze_k),
        // The mist of the hour lies in the hollows (storms.rs says how high).
        mist: [0.0, 1.0, if k.mist > 0.015 { 0.55 * k.mist * (1.0 - 0.6 * k.night) * (1.0 - own_night) } else { 0.0 }],
        exposure: f(mix(k.exp * day.exposure.powf(0.5), day.exposure, k.own), |l| l.exposure),
        shade_tint: c(k.shade, |l| l.shade_tint, 0.3),
        light_tint: c(k.light, |l| l.light_tint, 0.3),
        sat: f(mix(k.sat * day.sat.powf(0.7), day.sat, k.own), |l| l.sat),
        contrast: f(mix(k.con * day.contrast.powf(0.5), day.contrast, k.own), |l| l.contrast),
        cloud_dark: base.cloud_dark * swing,
        shallow: water(|l| l.shallow),
        deep: water(|l| l.deep),
        night: f(k.night, |l| l.night),
        lamps: lit(h, dark),
        level,
        // The brighter the night, the brighter its lamps have to be.
        flare: 0.35 * k.lamps * (1.0 - own_night),
        glow: [rose[0], rose[1], rose[2], if h < 12.0 { 1.0 } else { -1.0 }],
        ..*base
    };
    // Noon is the brightest of them.
    look.exposure *= 1.0 + 0.09 * sstep(8.0, 10.5, h) * sstep(16.4, 14.0, h);
    // Whatever the hour, the picture stays bright enough to play in: what is
    // missing comes from the light, from the eye and most of all from the sky.
    let noon = ground(&day).iter().sum::<f32>() * day.exposure;
    let floor = noon * mix(FLOOR.0, if snow { 0.47 } else { FLOOR.1 }, k.night) * (1.0 - own_night);
    let need = floor / (ground(&look).iter().sum::<f32>() * look.exposure);
    if need > 1.0 {
        look.exposure *= need.powf(0.35).min(1.5);
        look.sun_i *= need.powf(0.3);
        let [sun, _, rest] = ground(&look);
        // A good part of the night's light comes from the moon, so that things keep their shape.
        let all = floor / look.exposure;
        look.sun_i *= ((MOONLIT * all - sun) / sun.max(1e-3)).max(0.0).mul_add(moon * (1.0 - own_night), 1.0);
        let [sun, sky, _] = ground(&look);
        look.amb_i *= ((all - sun - rest) / sky.max(1e-3)).max(1.0 - 0.45 * moon * (1.0 - own_night));
    } else {
        // And no night brighter than another.
        look.exposure *= need.max(0.4).powf(k.night * (1.0 - own_night));
    }
    look
}
