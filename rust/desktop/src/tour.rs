//! Developer hooks for looking at the maps on a slow machine.
//! FL_VIEWS=<dir>[,<frames>];<x>,<z>[,<dist>[,<yaw>[,<hour>[,<front>[,<sky>]]]]];...: with FL_OBSERVE,
//! go round those cameras without the HUD, save one picture of each and quit.
//! An hour below zero is the light with the day standing still; <front>: seconds
//! since a front came, <sky>: 1 sand, 2 snow, 3 fog, 4 rain (or what FL_SKY names).
//! FL_ASSETS=<dir>: read shader.wgsl, models.bin.gz, leaf.rgba.gz,
//! <map>.world.gz, <music>.ogg and fx/<sound>.ogg from there when they exist,
//! instead of the built-in ones.
use crate::Match;
use eframe::egui;
use std::borrow::Cow;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::OnceLock;

struct Plan {
    dir: String,
    wait: u64,
    cams: Vec<Vec<f32>>,
}

fn plan() -> Option<&'static Plan> {
    static P: OnceLock<Option<Plan>> = OnceLock::new();
    P.get_or_init(|| {
        let v = std::env::var("FL_VIEWS").ok()?;
        let mut f = v.split(';');
        let (dir, wait) = f.next()?.split_once(',').map(|(d, n)| (d.to_owned(), n.parse().unwrap_or(9)))?;
        let cams = f.map(|c| c.split(',').filter_map(|s| s.trim().parse().ok()).collect()).collect();
        Some(Plan { dir, wait, cams })
    })
    .as_ref()
}

pub fn on() -> bool {
    plan().is_some()
}

pub fn frame(ctx: &egui::Context, m: &mut Match) {
    let Some(p) = plan() else { return };
    static N: AtomicU64 = AtomicU64::new(0);
    let n = N.fetch_add(1, Relaxed);
    ctx.request_repaint();
    let k = (n / p.wait) as usize;
    let Some(c) = p.cams.get(k) else {
        if n % p.wait > 2 {
            std::process::exit(0);
        }
        return;
    };
    // With FL_PERF: what each of them costs (meter.rs).
    if crate::meter::on() {
        match n % p.wait {
            3 => drop(crate::meter::report()),
            r if r == p.wait - 1 => eprintln!("cost of {c:?}\n{}", crate::meter::report()),
            _ => {}
        }
    }
    m.quiet = true;
    m.cam.x = c.first().copied().unwrap_or(0.0);
    m.cam.z = c.get(1).copied().unwrap_or(0.0);
    m.cam.dist = c.get(2).copied().unwrap_or(90.0);
    m.cam.yaw = c.get(3).copied().unwrap_or(0.0);
    if let Some(h) = c.get(4) {
        *crate::daylight::SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = Some(*h);
        // A jump, so that nothing of the last picture's light is left in this one.
        m.cam.x += if n % p.wait == 0 { 60.0 } else { 0.0 };
        *crate::storms::SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = c.get(5).map(|&s| (s, c.get(6).and_then(|&n| crate::storms::KINDS.get((n - 1.0) as usize).copied())));
    }
    if n % p.wait == p.wait - if c.len() > 4 { 3 } else { 1 } {
        let file = format!("{}/{k:02}.jpg", p.dir);
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |shot| {
            let rgb: Vec<u8> = shot.pixels().iter().flat_map(|p| [p.r(), p.g(), p.b()]).collect();
            if let Ok(mut f) = std::fs::File::create(&file) {
                let _ = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut f, 93).encode(&rgb, shot.width() as u32, shot.height() as u32, image::ExtendedColorType::Rgb8);
            }
        })));
    }
}

/// A built-in asset, or the copy of it in FL_ASSETS.
pub fn asset(name: &str, built_in: &'static [u8]) -> &'static [u8] {
    static DIR: OnceLock<Option<String>> = OnceLock::new();
    let Some(dir) = DIR.get_or_init(|| std::env::var("FL_ASSETS").ok()) else { return built_in };
    std::fs::read(format!("{dir}/{name}")).map_or(built_in, |b| Box::leak(b.into_boxed_slice()))
}

pub fn text(name: &str, built_in: &'static str) -> Cow<'static, str> {
    String::from_utf8_lossy(asset(name, built_in.as_bytes()))
}

trait Set {
    fn set(&mut self, v: &str);
}
impl Set for f32 {
    fn set(&mut self, v: &str) {
        *self = v.parse().unwrap_or(*self);
    }
}
impl Set for u32 {
    fn set(&mut self, v: &str) {
        *self = u32::from_str_radix(v, 16).unwrap_or(*self);
    }
}

/// Lines of `<hour> key=value ...` in FL_ASSETS/hours.txt override the light of
/// that hour (daylight.rs).
pub fn hours(mut keys: Vec<crate::daylight::Key>) -> Vec<crate::daylight::Key> {
    for line in text("hours.txt", "").lines() {
        let mut f = line.split_whitespace();
        let h: f32 = f.next().and_then(|h| h.parse().ok()).unwrap_or(-1.0);
        for l in keys.iter_mut().filter(|k| k.h == h || h == 20.0 && k.h.rem_euclid(24.0) < 4.5) {
            for (k, v) in f.clone().filter_map(|kv| kv.split_once('=')) {
                macro_rules! set {
                    ($($f:ident)*) => { match k { $(stringify!($f) => Set::set(&mut l.$f, v),)* _ => {} } };
                }
                set!(own sun sky gnd top hor fog haze shade light amb exp mist sat con night lamps level);
            }
        }
    }
    keys
}

/// Lines of `<map> key=value ...` in FL_ASSETS/looks.txt override a map's look
/// (colours as hex, `layers` as base,alt,rock,grass,road,pad by rgb, `lands` as three times rgb).
pub fn look(map: &str, mut l: crate::looks::Look) -> crate::looks::Look {
    let over = text("looks.txt", "");
    for kv in over.lines().filter_map(|s| s.strip_prefix(map)).flat_map(str::split_whitespace) {
        let Some((k, v)) = kv.split_once('=') else { continue };
        macro_rules! set {
            ($($f:ident)*) => { match k { $(stringify!($f) => Set::set(&mut l.$f, v),)* _ => {} } };
        }
        set!(sun_az sun_el sun sun_i hemi_sky hemi_gnd amb_i env_top env_hor fog fog_near fog_far exposure shade_tint light_tint sat contrast clouds cloud_dark cloud_size haze haze_k patch patch_k lands_k leaf_a leaf_b grass tufts pebbles shallow deep weather_k night);
        if k == "layers" {
            for (i, x) in v.split(',').filter_map(|x| x.parse().ok()).enumerate().take(18) {
                l.layers[i / 3][i % 3] = x;
            }
        }
        if k == "lands" {
            for (i, x) in v.split(',').filter_map(|x| x.parse().ok()).enumerate().take(9) {
                l.lands[i / 3][i % 3] = x;
            }
        }
    }
    l
}
