//! What weather leaves lying, made ready for lying.wgsl: the hollows of the
//! ground as a picture and as sheets of water, how full they are, and the map
//! seen from straight above, which tells what rain and snow can reach.
use crate::cull::Run;
use crate::land::half_float;
use eframe::egui_wgpu::wgpu;
use faultline_core::basins::{Basins, NONE, RISE};
use glam::{Mat4, Vec3};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// The layer of the land's texture the hollows are in (view3d.rs).
pub const LAYER: u32 = 6;

/// How far open water stands above its level at rest just now, metres.
static RISEN: AtomicU32 = AtomicU32::new(0);
pub fn rise(full: f32) {
    RISEN.store((RISE * full).to_bits(), Relaxed);
}
pub fn risen() -> f32 {
    f32::from_bits(RISEN.load(Relaxed))
}

/// A lake, a river or the sea, or its shore; not a hollow, nor a canal with locks.
fn open(b: &Basins, i: usize) -> bool {
    b.bed[i] == 0.0 && b.rim[i] >= RISE
}

/// The four corners of a cell and what they agree on: beside dry ground the
/// water keeps its level.
fn corners(b: &Basins, x: usize, z: usize) -> [(usize, f32, f32); 4] {
    let v = b.n + 1;
    let i = [z * v + x, z * v + x + 1, (z + 1) * v + x, (z + 1) * v + x + 1];
    let most = |of: &[f32]| i.iter().map(|&i| of[i]).fold(NONE, f32::max);
    let (bed, rim) = (most(&b.bed), most(&b.rim));
    i.map(|i| if b.bed[i] == NONE { (i, bed, rim) } else { (i, b.bed[i], b.rim[i]) })
}

/// The level of the water in the hollow at a point, `full` 0 to 1.
pub fn level(b: &Basins, x: f32, z: f32, full: f32) -> Option<f32> {
    let at = |v: f32| ((v + b.n as f32) / 2.0).round().clamp(0.0, b.n as f32) as usize;
    let i = at(z) * (b.n + 1) + at(x);
    (full > 0.0 && b.bed[i] > NONE).then(|| b.surface(i, (full * 1000.0) as i64))
}

/// The hollows for a texture of `size` texels over `reach` metres to each side:
/// level when empty and when full, metres of snow, and 1 in a hollow.
pub fn layer(b: &Basins, size: usize, reach: f32) -> Vec<u16> {
    let half = b.n as f32;
    let v = b.n + 1;
    let at = |k: usize| (((k as f32 + 0.5) / size as f32 * 2.0 - 1.0) * reach + half).clamp(0.0, 2.0 * half - 0.01) / 2.0;
    let mut out = Vec::with_capacity(size * size * 4);
    for tz in 0..size {
        let z = at(tz);
        for tx in 0..size {
            let x = at(tx);
            let (ix, iz) = (x as usize, z as usize);
            let (fx, fz) = (x.fract(), z.fract());
            let w = [(1.0 - fx) * (1.0 - fz), fx * (1.0 - fz), (1.0 - fx) * fz, fx * fz];
            let c = corners(b, ix, iz);
            let sum = |f: &dyn Fn(usize) -> f32| (0..4).map(|k| w[k] * f(k)).sum::<f32>();
            let snow = sum(&|k| b.drift[c[k].0]);
            let near = c[usize::from(fx > 0.5) + 2 * usize::from(fz > 0.5)].0;
            let wet = c[0].1 > NONE;
            let (bed, rim) = if wet { (sum(&|k| c[k].1), sum(&|k| c[k].2)) } else { (-100.0, -100.0) };
            debug_assert!(near < v * v);
            out.extend([bed, rim, snow, if wet && !open(b, near) { 1.0 } else { 0.0 }].map(half_float));
        }
    }
    out
}

/// The water in the hollows: two triangles a cell, each corner x, level when
/// empty, z, level when full.
pub fn sheet(b: &Basins, ground: &[f32]) -> Vec<[f32; 4]> {
    let half = b.n as f32;
    let mut out = Vec::new();
    for z in 0..b.n {
        for x in 0..b.n {
            let c = corners(b, x, z);
            if c[0].1 == NONE || c.iter().all(|c| b.bed[c.0] == NONE || open(b, c.0) || b.bed[c.0] == b.rim[c.0]) {
                continue;
            }
            // Nowhere does the water come over the ground.
            if c.iter().all(|c| ground.get(c.0).is_none_or(|&h| h > c.2 + 0.12)) {
                continue;
            }
            let p = |k: usize| [(x + k % 2) as f32 * 2.0 - half, c[k].1, (z + k / 2) as f32 * 2.0 - half, c[k].2];
            out.extend([p(0), p(2), p(1), p(1), p(2), p(3)]);
        }
    }
    out
}

/// The map from straight above: a depth picture of all that stands, drawn anew
/// only when something was built or fell, and only while weather lies.
///
/// The next one is drawn a little at a time while the last is looked at.
pub struct Above {
    pub views: [wgpu::TextureView; 2],
    /// The one looked at.
    pub on: usize,
    pub uniform: wgpu::Buffer,
    pub group: wgpu::BindGroup,
    /// What stood when it was drawn, and when that was.
    pub was: Option<([u64; 3], std::time::Instant)>,
    pub next: Option<Next>,
}
/// What is left to draw of the next one: scenery, then what was built.
pub struct Next {
    pub scenery: Vec<Run>,
    pub built: Vec<Run>,
    pub houses: wgpu::Buffer,
    pub begun: bool,
}

/// Shells and builders change the ground all the time; it need not follow at once.
pub const ANEW: f32 = 4.0;
/// Triangles of it in one frame.
pub const SHARE: u32 = 200_000;

/// Takes as much off the end of `runs` as there is `room` for, and one thing at least.
pub fn some(runs: &mut Vec<Run>, room: &mut u32) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    while let Some(r) = runs.last_mut() {
        let each = (r.count / 3).max(1);
        let n = (*room / each).max(u32::from(out.is_empty())).min(r.n);
        if n == 0 && r.n > 0 {
            break;
        }
        r.n -= n;
        *room = room.saturating_sub(n * each);
        out.push(Run { start: r.start + r.n, n, ..*r });
        if r.n == 0 {
            runs.pop();
        }
    }
    out
}

const TOP: f32 = 150.0;
const DEEP: f32 = 200.0;
/// Its side on Low and otherwise.
pub fn side(low: bool) -> u32 {
    if low { 1024 } else { 2048 }
}

/// Metres it reaches to each side.
pub fn reach(half: f32) -> f32 {
    half + 8.0
}

pub fn matrix(half: f32) -> Mat4 {
    let r = reach(half);
    Mat4::orthographic_rh(-r, r, -r, r, 0.0, DEEP) * Mat4::look_at_rh(Vec3::new(0.0, TOP, 0.0), Vec3::ZERO, Vec3::NEG_Z)
}

/// Whether a thing with this mode (`tint[3]`) keeps off rain: what is built,
/// not what drives or flies past.
pub fn stands(mode: f32) -> bool {
    (2.5..4.4).contains(&mode)
}
