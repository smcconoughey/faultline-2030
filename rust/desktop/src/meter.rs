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

const STAGES: [&str; 7] = ["sim", "scene", "push", "fx", "hud", "prepare", "pack"];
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
}

#[derive(Default)]
struct Meter {
    frames: u32,
    /// Per pass: scenery then models, each (draws, instances, triangles).
    passes: [[[u64; 3]; 2]; 5],
    fixed: [u64; 5],
    secs: [f32; 7],
    /// The quickest frame's: the steadiest figure on a busy machine.
    best: [f32; 7],
    sprites: u64,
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

/// Triangles of the ground, water and grass.
pub fn fixed(pass: Pass, tris: u64) {
    with(|m| m.fixed[pass as usize] += tris);
}

pub fn frame(sprites: usize) {
    with(|m| {
        m.frames += 1;
        m.sprites += sprites as u64;
    });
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
    out += &format!("  {} sprites; ms/frame (best):", m.sprites / n);
    for (k, name) in STAGES.iter().enumerate() {
        out += &format!(" {name} {:.2} ({:.2})", m.secs[k] * 1000.0 / n as f32, m.best[k] * 1000.0);
    }
    out
}
