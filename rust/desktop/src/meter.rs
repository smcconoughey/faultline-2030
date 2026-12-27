//! What a frame costs: draws, instances and triangles per pass, and CPU
//! time per stage. Collected only when `FL_PERF` is set.
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

pub const PASSES: [&str; 5] = ["near", "far", "refl", "main", "xray"];
#[derive(Clone, Copy)]
pub enum Pass {
    Near,
    Far,
    Refl,
    Main,
    Xray,
}

const STAGES: [&str; 8] = ["sim", "scene", "push", "fx", "hud", "prepare", "pack", "light"];
#[derive(Clone, Copy)]
pub enum Stage {
    /// Simulation steps and bots.
    Sim,
    /// All of `world::draw`.
    Scene,
    /// The entity loop in it.
    Push,
    /// Effects and weather sprites in it.
    Fx,
    Hud,
    /// All of `Frame::prepare`.
    Prepare,
    /// Sorting and uploading instances in it.
    Pack,
    /// Painting the lights of a night map in it.
    Light,
}

#[derive(Default)]
struct Meter {
    frames: u32,
    /// Per pass: scenery then models, each (draws, instances, triangles).
    passes: [[[u64; 3]; 2]; 5],
    fixed: [u64; 5],
    secs: [f32; 8],
    /// The quickest frame's: the steadiest figure on a busy machine.
    best: [f32; 8],
    sprites: u64,
    /// Screens full of them drawn over each other.
    cover: f32,
    /// GPU time: the whole frame, then each pass.
    gpu: f32,
    gpu_n: u32,
    slots: Vec<(&'static str, f32)>,
}

static M: Mutex<Option<Meter>> = Mutex::new(None);

pub fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("FL_PERF").is_some())
}

fn with(f: impl FnOnce(&mut Meter)) {
    if on() {
        f(M.lock().unwrap().get_or_insert_with(Meter::default));
    }
}

pub fn drawn(pass: Pass, scenery: bool, draws: u64, insts: u64, tris: u64) {
    with(|m| {
        let r = &mut m.passes[pass as usize][usize::from(!scenery)];
        for (a, b) in r.iter_mut().zip([draws, insts, tris]) {
            *a += b;
        }
    });
}

pub fn gpu(ms: f32, each: impl Iterator<Item = (&'static str, f32)>) {
    with(|m| {
        m.gpu += ms;
        m.gpu_n += 1;
        for (k, (name, v)) in each.enumerate() {
            if k == m.slots.len() {
                m.slots.push((name, 0.0));
            }
            m.slots[k].1 += v;
        }
    });
}

/// Triangles of the ground, water and grass.
pub fn fixed(pass: Pass, tris: u64) {
    with(|m| m.fixed[pass as usize] += tris);
}

/// Smoke, fire and dust: `v` screens full this frame.
pub fn cover(v: f32) {
    with(|m| m.cover += v);
}

/// Counts a frame; which one it is since the start.
pub fn frame(sprites: usize) -> u32 {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    with(|m| {
        m.frames += 1;
        m.sprites += sprites as u64;
    });
    N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

pub fn since(stage: Stage, t: Instant) {
    let s = t.elapsed().as_secs_f32();
    with(|m| {
        m.secs[stage as usize] += s;
        let b = &mut m.best[stage as usize];
        *b = if *b == 0.0 { s } else { b.min(s) };
    });
}

/// Averages per frame since the last report.
pub fn report() -> String {
    let Some(m) = M.lock().unwrap().take() else { return String::new() };
    let n = u64::from(m.frames.max(1));
    let mut out = String::new();
    for (k, name) in PASSES.iter().enumerate() {
        let [s, o] = m.passes[k].map(|r| r.map(|v| v / n));
        out += &format!("  {name:5} scenery {:5} draws {:6} inst {:9} tris | models {:5} draws {:6} inst {:9} tris | ground {:8} tris\n", s[0], s[1], s[2], o[0], o[1], o[2], m.fixed[k] / n);
    }
    out += &format!("  {} sprites, {:.2} screens full; ms/frame (best):", m.sprites / n, m.cover / n as f32);
    for (k, name) in STAGES.iter().enumerate() {
        out += &format!(" {name} {:.2} ({:.2})", m.secs[k] * 1000.0 / n as f32, m.best[k] * 1000.0);
    }
    if m.gpu_n > 0 {
        let n = m.gpu_n as f32;
        out += &format!("\n  gpu {:.2} ms:", m.gpu / n);
        for (name, v) in &m.slots {
            out += &format!(" {name} {:.2}", v / n);
        }
    }
    out
}

/// What lies on the card, by name, the largest first (Vulkan and DX12 can
/// tell), and what the game takes in main memory (Linux can).
pub fn memory(device: &eframe::egui_wgpu::wgpu::Device) {
    if !on() {
        return;
    }
    let mut by: std::collections::BTreeMap<String, (u32, u64)> = Default::default();
    for a in device.generate_allocator_report().map(|r| r.allocations).unwrap_or_default() {
        let e = by.entry(a.name).or_default();
        *e = (e.0 + 1, e.1 + a.size);
    }
    let mut all: Vec<_> = by.into_iter().collect();
    all.sort_by_key(|a| std::cmp::Reverse(a.1 .1));
    let mb = |v: u64| v as f64 / 1048576.0;
    eprintln!("on the card: {:.0} MB", mb(all.iter().map(|a| a.1 .1).sum()));
    for (name, (n, size)) in all.iter().filter(|a| a.1 .1 > 1 << 19) {
        eprintln!("  {:8.1} MB {n:4} x {name}", mb(*size));
    }
    if let Ok(s) = std::fs::read_to_string("/proc/self/status") {
        s.lines().filter(|l| ["VmHWM", "VmRSS", "RssAnon"].iter().any(|k| l.starts_with(k))).for_each(|l| eprintln!("  {l}"));
    }
}

/// `FL_TOUR=<x>,<z>,<distance>[,full];...`: hold each view in turn for a few
/// frames, reporting its cost and printing `view <n>` once it has settled.
/// x and z are metres from the thickest crowd of `units` when it starts.
/// `full` draws every model in full in every pass, for comparison.
pub fn tour(units: impl Fn() -> Vec<(f32, f32)>) -> Option<[f32; 3]> {
    struct Tour {
        stops: Vec<([f32; 3], bool)>,
        frame: u32,
        settled: Option<Instant>,
        at: usize,
    }
    static T: Mutex<Option<Tour>> = Mutex::new(None);
    let mut t = T.lock().unwrap();
    if t.is_none() {
        let v = std::env::var("FL_TOUR").ok()?;
        let stop = |s: &str| {
            let f: Vec<f32> = s.split(',').filter_map(|x| x.parse().ok()).collect();
            Some(([*f.first()?, *f.get(1)?, *f.get(2)?], s.ends_with("full")))
        };
        let all = units();
        let near = |a: &(f32, f32)| all.iter().filter(|b| (a.0 - b.0).hypot(a.1 - b.1) < 30.0).count();
        let (cx, cz) = all.iter().copied().max_by_key(near).unwrap_or_default();
        let mut stops: Vec<([f32; 3], bool)> = v.split(';').filter_map(stop).collect();
        for (c, _) in &mut stops {
            (c[0], c[1]) = (c[0] + cx, c[1] + cz);
        }
        eprintln!("tour: {} units, crowd at {cx:.0},{cz:.0}", all.len());
        *t = Some(Tour { stops, frame: 0, settled: None, at: 0 });
    }
    let t = t.as_mut()?;
    t.frame += 1;
    if t.frame == 5 {
        eprintln!("view {}\n{}", t.at, report());
        t.settled = Some(Instant::now());
    }
    if t.settled.is_some_and(|s| s.elapsed().as_secs() >= 3) && t.at + 1 < t.stops.len() {
        t.at += 1;
        t.frame = 0;
        t.settled = None;
        report();
    }
    let (cam, full) = *t.stops.get(t.at)?;
    FULL.store(full, std::sync::atomic::Ordering::Relaxed);
    Some(cam)
}

static FULL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn full() -> bool {
    FULL.load(std::sync::atomic::Ordering::Relaxed)
}
