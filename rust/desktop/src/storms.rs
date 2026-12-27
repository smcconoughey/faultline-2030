//! What a weather front does to the light of a map, and the front told as it
//! comes and goes. What it does to the battle is in the core's `theater.rs`.
use crate::looks::{lin, Look, Weather};
use crate::{Match, MsgKind};
use faultline_core::theater::Sky;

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

/// What it takes from whom, in a few words.
pub fn means(sky: Sky) -> &'static str {
    match sky {
        Sky::Sandstorm => "Eyes and drones lose half their reach. Radar sees through it.",
        Sky::Blizzard => "Eyes and drones lose reach. Thermal sights and radar hardly do.",
        Sky::Fog => "Eyes lose reach. Thermal sights and radar hardly do.",
        Sky::Rain => "Everything sees a little less, thermal sights most.",
    }
}

/// Say so when a front is on its way, and when night falls.
pub fn tell(m: &mut Match, was: u64) {
    let g = m.game();
    let (tick, t) = (g.tick, &g.theater);
    if !t.on {
        return;
    }
    let due = t.fronts.iter().find(|f| {
        let at = f.from.saturating_sub(faultline_core::theater::NOTICE).max(1);
        was < at && at <= tick
    });
    let over = t.fronts.iter().find(|f| was < f.until && f.until <= tick).map(|f| f.sky);
    let (a, b) = (t.dark(was), t.dark(tick));
    let (due, falls, breaks) = (due.map(|f| f.sky), a < 50 && b >= 50, a >= 50 && b < 50);
    if let Some(s) = due {
        m.msg(&format!("{} coming in. {}", s.name(), means(s)), MsgKind::Warn, None);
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
