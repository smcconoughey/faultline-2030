//! What a weather front does to the light of a map, and the front told as it
//! comes and goes. What it does to the battle is in the core's `theater.rs`.
use crate::looks::{lin, Look, Weather};
use crate::{Match, MsgKind};
use faultline_core::theater::Sky;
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

/// `look` under a front of strength `k`.
pub fn over(look: &Look, sky: Sky, k: f32) -> Look {
    let mut l = *look;
    let k = k * k * (3.0 - 2.0 * k);
    // Colour of the air, how thick it gets, how fast it drives.
    let (air, thick, speed) = match sky {
        Sky::Sandstorm => (0xd09a5c, 0.54, 1.0),
        Sky::Blizzard => (0xe4eaf2, 0.54, 1.1),
        Sky::Fog => (0xd3d9de, 0.62, 0.12),
        Sky::Rain => (0x93a0ae, 0.20, 0.7),
    };
    let c = lin(air);
    l.storm = [c[0], c[1], c[2], thick * k];
    l.drive = speed;
    l.lamps = l.lamps.max(lamps(sky, k));
    match sky {
        Sky::Sandstorm => {
            l.sun = blend(l.sun, 0xf0b070, 0.6 * k);
            l.hemi_sky = blend(l.hemi_sky, 0xe0b27c, 0.55 * k);
            l.sun_i *= 1.0 - 0.42 * k;
            l.amb_i *= 1.0 + 0.18 * k;
            l.contrast *= 1.0 - 0.08 * k;
            (l.weather, l.weather_k) = (Weather::Dust, look.weather_k.max(0.2) + 1.5 * k);
        }
        Sky::Blizzard => {
            l.sun_i *= 1.0 - 0.5 * k;
            l.amb_i *= 1.0 + 0.15 * k;
            l.sat *= 1.0 - 0.15 * k;
            (l.weather, l.weather_k) = (Weather::Snow, if look.weather == Weather::Snow { look.weather_k } else { 0.0 } + 1.1 * k);
        }
        Sky::Fog => {
            l.sun_i *= 1.0 - 0.4 * k;
            l.amb_i *= 1.0 + 0.12 * k;
            l.sat *= 1.0 - 0.10 * k;
        }
        Sky::Rain => {
            l.sun_i *= 1.0 - 0.5 * k;
            l.amb_i *= 1.0 + 0.10 * k;
            l.hemi_sky = blend(l.hemi_sky, 0xa8b6c6, 0.5 * k);
            l.clouds = mix(l.clouds, 0.8, k);
            l.sat *= 1.0 - 0.08 * k;
            (l.weather, l.weather_k) = (Weather::Rain, k);
        }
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
        add([x, y(x, z) + 24.0 - 14.0 * t, z, 40.0], [1.0, 0.9, 0.7], (4.0 + 10.0 * night) * k);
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
