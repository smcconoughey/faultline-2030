//! What each pass draws: instances out of a pass's sight are skipped, and
//! small ones use the simplified models made at export (`tools/lods.js`).
//! Every visible instance is uploaded once, grouped so that each pass can
//! draw it as a few runs.
use crate::assets3d::{Join, Models};
use crate::shore::Shore;
use crate::view3d::{Draw, Inst};
use glam::{Mat4, Vec3, Vec4};

pub const NEAR: usize = 0;
pub const FAR: usize = 1;
pub const REFL: usize = 2;
pub const MAIN: usize = 3;
/// Units out of sight behind something, for the line round them.
pub const VEIL: usize = 4;

/// One instanced draw: index range, base vertex, instances.
#[derive(Clone, Copy)]
pub struct Run {
    pub first: u32,
    pub count: u32,
    pub base: i32,
    pub start: u32,
    pub n: u32,
    /// The unit of models it is in.
    pub unit: u16,
}

/// One more run, or a longer last one.
pub fn join(runs: &mut Vec<Run>, r: Run) {
    match runs.last_mut() {
        Some(l) if l.unit == r.unit && l.first == r.first && l.count == r.count && l.start + l.n == r.start => l.n += r.n,
        _ => runs.push(r),
    }
}

/// The runs of each pass.
#[derive(Default)]
pub struct Runs(pub [Vec<Run>; 5]);

impl Runs {
    pub fn clear(&mut self) {
        self.0.iter_mut().for_each(Vec::clear);
    }
    fn add(&mut self, pass: usize, r: Run) {
        join(&mut self.0[pass], r);
    }
}

/// Bounds: a box of half size `h`, swollen by `r`.
#[derive(Clone, Copy)]
pub struct Bounds {
    pub c: Vec3,
    pub h: Vec3,
    pub r: f32,
}

type Planes = [Vec4; 6];

fn planes(m: &Mat4) -> Planes {
    let (x, y, z, w) = (m.row(0), m.row(1), m.row(2), m.row(3));
    [w + x, w - x, w + y, w - y, z, w - z].map(|p| p / p.truncate().length().max(1e-9))
}

fn inside(ps: &Planes, b: &Bounds) -> bool {
    ps.iter().all(|p| p.truncate().dot(b.c) + p.w + p.truncate().abs().dot(b.h) + b.r > 0.0)
}

/// The views of one frame.
pub struct Views<'a> {
    main: Planes,
    near: Option<Planes>,
    far: Option<Planes>,
    refl: Option<Planes>,
    shore: &'a Shore,
    sun: Vec3,
    floor: &'a Floor,
    eye: Vec3,
    /// Pixels per metre, one metre from the eye.
    px: f32,
    lines: f32,
    /// How far a simplified surface may be off on screen, pixels.
    tol: f32,
    texel: [f32; 2],
    /// Metres the camera is above where a player gets: plainer trees and
    /// ground, and nothing small.
    pub high: f32,
}

/// Lowest ground: shadows end there.
pub struct Floor {
    half: f32,
    /// Tiles along the map, and metres along a tile.
    per: usize,
    side: f32,
    /// On the whole map, and under each terrain tile.
    all: f32,
    low: Vec<f32>,
}

impl Floor {
    /// For the heights of `sn` x `sn` cells of `cell` metres.
    pub fn new(hts: &[f32], sn: usize, cell: f32) -> Self {
        let per = sn.div_ceil(TILE);
        let mut low = vec![0.0f32; per * per];
        for (t, low) in low.iter_mut().enumerate() {
            let (tx, tz) = (t % per * TILE, t / per * TILE);
            let rows = (tz..=(tz + TILE).min(sn)).flat_map(|z| &hts[z * (sn + 1) + tx..=z * (sn + 1) + (tx + TILE).min(sn)]);
            *low = rows.copied().fold(f32::MAX, f32::min) - 1.0;
        }
        let all = low.iter().copied().fold(0.0, f32::min);
        Self { half: sn as f32 * cell * 0.5, per, side: TILE as f32 * cell, all, low }
    }
    /// The lowest between two corners.
    fn under(&self, a: Vec3, b: Vec3) -> f32 {
        if a.x.min(a.z) < -self.half || b.x.max(b.z) > self.half {
            return self.all;
        }
        let at = |v: f32| (((v + self.half) / self.side) as usize).min(self.per - 1);
        (at(a.z)..=at(b.z)).flat_map(|z| &self.low[z * self.per + at(a.x)..=z * self.per + at(b.x)]).copied().fold(f32::MAX, f32::min)
    }
}

/// Higher than this above a player's camera the ground has half its points.
pub const ABOVE: f32 = 80.0;
/// Widest extent of what no rain falls past, metres.
pub const SHELTER: f32 = 1.6;
/// Shadows are kept from casters this far outside the view.
const SPILL: f32 = 3.0;

impl<'a> Views<'a> {
    /// `near` and `far`: each shadow map's matrix and texel size in metres.
    #[allow(clippy::too_many_arguments)]
    pub fn new(vp: &Mat4, eye: Vec3, height_px: f32, tol: f32, sun: Vec3, floor: &'a Floor, near: Option<(Mat4, f32)>, far: Option<(Mat4, f32)>, refl: Option<Mat4>, shore: &'a Shore) -> Self {
        Self {
            main: planes(vp),
            near: near.map(|n| planes(&n.0)),
            far: far.map(|f| planes(&f.0)),
            refl: refl.map(|m| planes(&m)),
            shore,
            sun,
            floor,
            eye,
            px: vp.row(1).truncate().length() * height_px * 0.5,
            lines: height_px,
            tol,
            texel: [near.map_or(0.0, |n| n.1), far.map_or(0.0, |f| f.1)],
            high: 0.0,
        }
    }
    pub fn seen(&self, b: &Bounds) -> bool {
        inside(&self.main, b)
    }
    pub fn no_reflection(&mut self) {
        self.refl = None;
    }
    /// Whether the shadow of `b`, down to the lowest ground under it, can fall in view.
    fn shades(&self, b: &Bounds) -> bool {
        let fall = |floor: f32| b.c - self.sun * ((b.c.y + b.h.y + b.r - floor).max(0.0) / self.sun.y.max(0.1));
        let (end, wide) = (fall(self.floor.all), b.h + b.r + SPILL);
        let down = fall(self.floor.under(b.c.min(end) - wide, b.c.max(end) + wide));
        let hits = |ps: &Planes| {
            ps.iter().all(|p| {
                let n = p.truncate();
                n.dot(b.c).max(n.dot(down)) + p.w + n.abs().dot(b.h) + b.r + SPILL > 0.0
            })
        };
        hits(&self.main) || self.refl.as_ref().is_some_and(hits) && self.shore.mirrors(b, self.eye, Some(self.sun))
    }
    /// Passes that draw `b`, a bit each. `size`: its widest extent, if small
    /// things may be left out of a shadow map too coarse to show them.
    pub fn passes(&self, b: &Bounds, size: f32) -> u8 {
        if crate::meter::full() {
            return 1 << MAIN | u8::from(self.refl.is_some()) << REFL | u8::from(self.near.is_some()) << NEAR | u8::from(self.far.is_some()) << FAR;
        }
        let mut m = 0;
        if inside(&self.main, b) {
            m |= 1 << MAIN;
        }
        if self.refl.as_ref().is_some_and(|p| inside(p, b)) && self.shore.mirrors(b, self.eye, None) {
            m |= 1 << REFL;
        }
        let n = self.near.as_ref().is_some_and(|p| inside(p, b));
        let f = self.far.as_ref().is_some_and(|p| inside(p, b)) && size > self.texel[1] * if self.high > ABOVE { 4.0 } else { 1.5 };
        if (n || f) && self.shades(b) {
            m |= u8::from(n) << NEAR | u8::from(f) << FAR;
        }
        m
    }
    /// How a patch of scenery is drawn from high up: not at all where it is
    /// hardly a dot, its trees as one of their crowns.
    fn crown(&self, p: &Patch) -> Option<Option<usize>> {
        if self.high <= 0.0 || crate::meter::full() {
            return Some(None);
        }
        // Points of a 1080 line picture.
        let px = p.size * self.px / self.lines * 1080.0 / (self.eye - p.b.c).length().max(1.0);
        let least = if p.leaf { 5.0 } else { 3.0 } * (self.high / 250.0).min(1.0);
        (px >= least).then(|| (p.leaf && px < 95.0).then(|| usize::from(px < 40.0) + usize::from(px < 10.0)))
    }
    /// Level of detail in the main view and in the near shadow map, from how
    /// far off (metres) each level is; `was` keeps it from flickering at a
    /// boundary.
    fn levels(&self, b: &Bounds, err: [f32; 2], was: Option<u8>) -> (u8, u8) {
        if crate::meter::full() {
            return (0, 0);
        }
        let d = ((self.eye - b.c).length() - b.h.length() - b.r).max(1.0);
        let ok = self.tol * d / self.px;
        let fits = |l: u8| match was {
            Some(w) if w >= l => err[l as usize - 1] <= ok * 1.12,
            _ => err[l as usize - 1] <= ok,
        };
        let main = if fits(2) { 2 } else { u8::from(fits(1)) };
        let ok = self.texel[0].max(if main > 0 { err[main as usize - 1] } else { 0.0 });
        let near = if err[1] <= ok { 2 } else { u8::from(err[0] <= ok) };
        (main, near)
    }
}

impl Views<'_> {
    /// How far, metres, a limb may be from its place in each pass unnoticed.
    fn stray(&self, b: &Bounds) -> [f32; 5] {
        let px = self.tol * (self.eye - b.c).length() / self.px;
        let mut ok = [0.0; 5];
        ok[MAIN] = px * 1.5;
        ok[VEIL] = ok[MAIN];
        ok[NEAR] = (px * 1.5).max(self.texel[0]);
        ok[FAR] = self.texel[1] * 0.7;
        ok[REFL] = px * 3.0;
        ok
    }
}

fn scale_of(m: &[[f32; 4]; 4]) -> f32 {
    let l = |c: [f32; 4]| c[0] * c[0] + c[1] * c[1] + c[2] * c[2];
    l(m[0]).max(l(m[1])).max(l(m[2])).sqrt()
}

fn centre(m: &[[f32; 4]; 4], p: Vec3) -> Vec3 {
    let k = |i: usize| m[0][i] * p.x + m[1][i] * p.y + m[2][i] * p.z + m[3][i];
    Vec3::new(k(0), k(1), k(2))
}

/// A ball round what is drawn.
pub fn bounds(models: &Models, d: &Draw) -> Bounds {
    let (ball, r) = models.balls[d.part as usize];
    Bounds { c: centre(&d.inst.m, ball), h: Vec3::ZERO, r: r * scale_of(&d.inst.m) }
}

/// Add an instance run of `part` to the passes in `mask`, at their levels.
fn add(runs: &mut Runs, models: &Models, part: u32, mask: u8, lv: (u8, u8), start: u32, n: u32) {
    let far = if crate::meter::full() { 0 } else { 2 };
    for (pass, level) in [(NEAR, lv.1), (FAR, far), (REFL, far), (MAIN, lv.0), (VEIL, lv.0)] {
        if mask & 1 << pass != 0 {
            let (first, mut count, base) = models.mesh(part, level);
            // Shadows are drawn from both sides as it is.
            if pass == NEAR || pass == FAR {
                count -= models.backs.get(&part).map_or(0, |b| b[level as usize]);
            }
            if count > 0 {
                runs.add(pass, Run { first, count, base, start, n, unit: models.home[part as usize] });
            }
        }
    }
}

/// Levels last frame of one draw list, for `Views::levels`: per part, each
/// instance's place and level. The n-th instance of a part is taken for the
/// same thing as long as it is still about where it was.
#[derive(Default)]
pub struct Memory {
    last: Vec<Vec<(Vec3, u8)>>,
    count: Vec<u32>,
    todo: Vec<Todo>,
    keys: Vec<u64>,
}

/// Where one draw is wanted.
#[derive(Clone, Copy)]
struct Todo {
    mask: u8,
    lv: (u8, u8),
    b: Bounds,
}

/// Furthest any point of a part is from where it would be if it had kept its
/// modelled place `off` from the part `root`.
fn strays(root: &[[f32; 4]; 4], m: &[[f32; 4]; 4], off: Vec3, (ball, r): (Vec3, f32)) -> f32 {
    let mut turn = 0.0;
    for c in 0..3 {
        for i in 0..3 {
            turn += (m[c][i] - root[c][i]).powi(2);
        }
    }
    (centre(m, ball) - centre(root, off + ball)).length() + turn.sqrt() * r
}

impl Memory {
    /// Sort out `draws` for the passes: visible instances go on the end of
    /// `insts`, the runs into `runs`.
    pub fn list(&mut self, models: &Models, draws: &[Draw], v: &Views, insts: &mut Vec<Inst>, runs: &mut Runs) {
        self.last.resize(models.flat.len(), Vec::new());
        self.count.clear();
        self.count.resize(models.flat.len(), 0);
        self.todo.clear();
        for d in draws {
            let p = d.part as usize;
            let nth = self.count[p] as usize;
            self.count[p] += 1;
            let s = scale_of(&d.inst.m);
            let b = bounds(models, d);
            // Scaled away: a part that is off for now.
            let mut mask = if s < 1e-5 { 0 } else { v.passes(&b, b.r * 2.0) };
            if d.veil() > 0.0 && mask & 1 << MAIN != 0 {
                mask |= 1 << VEIL;
            }
            if mask == 0 {
                self.todo.push(Todo { mask, lv: (0, 0), b });
                continue;
            }
            let e = models.errs[p];
            let last = &mut self.last[p];
            let was = last.get(nth).filter(|l| l.0.distance_squared(b.c) < 9.0).map(|l| l.1);
            let lv = v.levels(&b, [e[0] * s, e[1] * s], was);
            if last.len() <= nth {
                last.resize(nth + 1, (Vec3::MAX, 0));
            }
            last[nth] = (b.c, lv.0);
            self.todo.push(Todo { mask, lv, b });
        }
        self.keys.clear();
        let key = |part: u32, mask: u8, lv: (u8, u8), i: usize| u64::from(part) << 41 | u64::from(!mask & 31) << 36 | u64::from(lv.0) << 34 | u64::from(lv.1) << 32 | i as u64;
        for i in 0..draws.len() {
            if let Some(f) = models.figure_at[draws[i].part as usize].filter(|_| !crate::meter::full()) {
                let f = &models.figures[f as usize];
                for j in f.joins.iter().filter(|_| i + f.parts <= draws.len()) {
                    self.join(models, j, draws, i, v, &key);
                }
            }
            let t = self.todo[i];
            if t.mask != 0 {
                self.keys.push(key(draws[i].part, t.mask, t.lv, i));
            }
        }
        self.keys.sort_unstable();
        for g in self.keys.chunk_by(|a, b| a >> 32 == b >> 32) {
            let k = (g[0] >> 32) as u32;
            let start = insts.len() as u32;
            insts.extend(g.iter().map(|&k| draws[k as u32 as usize].inst));
            add(runs, models, k >> 9, !(k >> 4) as u8 & 31, ((k >> 2 & 3) as u8, (k & 3) as u8), start, g.len() as u32);
        }
    }

    /// Draw some parts of the figure at `at` as one, in the passes that
    /// can't tell the difference.
    fn join(&mut self, models: &Models, j: &Join, draws: &[Draw], at: usize, v: &Views, key: &impl Fn(u32, u8, (u8, u8), usize) -> u64) {
        let wanted = j.members.iter().fold(0, |a, m| a | self.todo[at + m.0].mask);
        if wanted == 0 {
            return;
        }
        let head = at + j.members[0].0;
        let mut off = 0.0f32;
        let (mut mid, mut near) = (2, 2);
        for &(k, to) in &j.members {
            let (d, t) = (&draws[at + k], &self.todo[at + k]);
            off = off.max(strays(&draws[head].inst.m, &d.inst.m, to, models.balls[d.part as usize]));
            if t.mask != 0 {
                (mid, near) = (mid.min(t.lv.0), near.min(t.lv.1));
            }
        }
        let ok = v.stray(&self.todo[head].b);
        let mut same = 0;
        for (pass, fits) in [(MAIN, mid == 2), (VEIL, mid == 2), (NEAR, near == 2), (FAR, true), (REFL, true)] {
            if fits && off <= ok[pass] {
                same |= 1 << pass;
            }
        }
        let mask = wanted & same;
        if mask == 0 {
            return;
        }
        for &(k, _) in &j.members {
            self.todo[at + k].mask &= !same;
        }
        self.keys.push(key(j.part, mask, (2, 2), head));
    }
}

/// A square of static scenery: neighbouring instances of one part.
pub struct Patch {
    part: u32,
    start: u32,
    n: u32,
    b: Bounds,
    /// Largest instance scale, and extent.
    scale: f32,
    size: f32,
    /// Trees and bushes.
    leaf: bool,
}

impl Patch {
    /// All of it as plain as can be, for the map from above: nothing there
    /// that keeps off no rain, and of trees their crowns.
    pub fn plainly(&self, models: &Models) -> Option<Run> {
        let (first, count, base) = models.crowns.get(&self.part).map_or_else(|| models.mesh(self.part, 2), |c| c[2]);
        // Grass and ferns: no taller than a man, middle at half that.
        let low = self.leaf && models.balls[self.part as usize].0.y * self.scale < 0.8;
        (self.size > SHELTER && !low).then(|| Run { first, count, base, start: self.start, n: self.n, unit: models.home[self.part as usize] })
    }
    pub fn part(&self) -> u32 {
        self.part
    }
}

/// Side of a patch, metres.
const PATCH: f32 = 32.0;
/// Room for scenery that moves: trees falling, ground graded under it.
const SLACK: f32 = 3.0;

fn spread(v: u32) -> u64 {
    (0..16).fold(0, |a, b| a | u64::from(v >> b & 1) << (2 * b))
}

/// Sort key of a scenery instance: by part, then patch, neighbours together.
pub fn patch_key(part: u32, m: &[[f32; 4]; 4]) -> u64 {
    let c = |v: f32| ((v + 1024.0) / PATCH).clamp(0.0, 255.0) as u32;
    u64::from(part) << 32 | spread(c(m[3][0])) | spread(c(m[3][2])) << 1
}

/// Patches of scenery sorted by `patch_key`.
pub fn patches(models: &Models, parts: &[u32], insts: &[Inst]) -> Vec<Patch> {
    let mut out: Vec<Patch> = Vec::new();
    let mut at = u64::MAX;
    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    for (i, (&part, inst)) in parts.iter().zip(insts).enumerate() {
        let (ball, r) = models.balls[part as usize];
        let s = scale_of(&inst.m);
        let c = centre(&inst.m, ball);
        // Room to fall over in.
        let r = Vec3::splat((r + ball.length()) * s + SLACK);
        let key = patch_key(part, &inst.m);
        if key != at {
            at = key;
            (lo, hi) = (Vec3::MAX, Vec3::MIN);
            out.push(Patch { part, start: i as u32, n: 0, b: Bounds { c, h: Vec3::ZERO, r: 0.0 }, scale: 0.0, size: 0.0, leaf: inst.tint[3] == 1.0 });
        }
        (lo, hi) = (lo.min(c - r), hi.max(c + r));
        let p = out.last_mut().expect("pushed above");
        p.n += 1;
        p.b = Bounds { c: (lo + hi) * 0.5, h: (hi - lo) * 0.5, r: 0.0 };
        p.scale = p.scale.max(s);
        p.size = p.size.max(models.balls[part as usize].1 * s * 2.0);
    }
    out
}

/// The runs of a map's scenery; `levels` remembers each patch's level.
pub fn list_patches(models: &Models, patches: &[Patch], levels: &mut Vec<u8>, v: &Views, runs: &mut Runs) {
    levels.resize(patches.len(), 0);
    for (p, was) in patches.iter().zip(levels) {
        let mask = v.passes(&p.b, p.size);
        let Some(crown) = v.crown(p).filter(|_| mask != 0) else { continue };
        if let Some((k, all)) = crown.and_then(|k| Some((k, models.crowns.get(&p.part)?))) {
            for pass in [NEAR, FAR, MAIN].into_iter().filter(|k| mask & 1 << k != 0) {
                let c = all[if pass == FAR && v.high > ABOVE { 2 } else { k }];
                runs.add(pass, Run { first: c.0, count: c.1, base: c.2, start: p.start, n: p.n, unit: models.home[p.part as usize] });
            }
            continue;
        }
        let e = models.errs[p.part as usize];
        let mut lv = v.levels(&p.b, [e[0] * p.scale, e[1] * p.scale], Some(*was));
        *was = lv.0;
        // A crown's shadow shows less than the crown.
        if p.leaf && lv.0 > 0 {
            lv.1 = 2;
        }
        add(runs, models, p.part, mask, lv, p.start, p.n);
    }
}

/// A square of terrain in the index buffer.
pub struct Tile {
    first: u32,
    count: u32,
    /// Its indices over every other point, for high up.
    plain: (u32, u32),
    b: Bounds,
}

/// Cells along a terrain tile.
const TILE: usize = 32;

/// Terrain indices for an `sn` x `sn` cell grid of `cell` metres, tile by tile.
pub fn tiles(sn: usize, cell: f32, half: f32, height: impl Fn(usize) -> f32) -> (Vec<u32>, Vec<Tile>) {
    let sv = sn + 1;
    let mut idx = Vec::with_capacity(sn * sn * 6);
    let mut out = Vec::new();
    for tz in (0..sn).step_by(TILE) {
        for tx in (0..sn).step_by(TILE) {
            let first = idx.len() as u32;
            let (ex, ez) = ((tx + TILE).min(sn), (tz + TILE).min(sn));
            for z in tz..ez {
                for x in tx..ex {
                    let a = (z * sv + x) as u32;
                    let (b, c) = (a + 1, a + sv as u32);
                    idx.extend_from_slice(&[a, c, b, b, c, c + 1]);
                }
            }
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            for z in tz..=ez {
                for x in tx..=ex {
                    let h = height(z * sv + x);
                    (lo, hi) = (lo.min(h), hi.max(h));
                }
            }
            let at = |k: usize| k as f32 * cell - half;
            let (a, b) = (Vec3::new(at(tx), lo - SLACK, at(tz)), Vec3::new(at(ex), hi + SLACK, at(ez)));
            out.push(Tile { first, count: idx.len() as u32 - first, plain: (0, 0), b: Bounds { c: (a + b) * 0.5, h: (b - a) * 0.5, r: 0.0 } });
        }
    }
    for (tile, t) in out.iter_mut().zip((0..sn).step_by(TILE).flat_map(|z| (0..sn).step_by(TILE).map(move |x| (x, z)))) {
        let first = idx.len() as u32;
        let (ex, ez) = ((t.0 + TILE).min(sn), (t.1 + TILE).min(sn));
        for z in (t.1..ez).step_by(2) {
            for x in (t.0..ex).step_by(2) {
                let at = |x: usize, z: usize| (z.min(ez) * sv + x.min(ex)) as u32;
                let (a, b, c, d) = (at(x, z), at(x + 2, z), at(x, z + 2), at(x + 2, z + 2));
                idx.extend_from_slice(&[a, c, b, b, c, d]);
            }
        }
        tile.plain = (first, idx.len() as u32 - first);
    }
    (idx, out)
}

/// Index ranges of terrain per pass.
pub fn list_tiles(tiles: &[Tile], v: &Views, out: &mut [Vec<(u32, u32)>; 4]) {
    for t in tiles {
        let mask = v.passes(&t.b, f32::MAX);
        let (first, count) = if v.high > ABOVE { t.plain } else { (t.first, t.count) };
        for (_, l) in out.iter_mut().enumerate().filter(|(p, _)| mask & 1 << p != 0) {
            match l.last_mut() {
                Some(r) if r.0 + r.1 == first => r.1 += count,
                _ => l.push((first, count)),
            }
        }
    }
}

/// Cells to a side of the map of which lights reach where.
pub const CELLS: usize = 16;

/// For each cell of a square over the lights, a bit for every one that reaches
/// into it, so a pixel goes through the few near it and not all. The first
/// four numbers: the square's corner, and cells to the metre.
pub fn light_cells(lights: &[[f32; 4]]) -> ([f32; 4], [[u32; 4]; CELLS * CELLS / 4]) {
    let mut cells = [[0; 4]; CELLS * CELLS / 4];
    if lights.is_empty() {
        return ([0.0; 4], cells);
    }
    let (mut x, mut z, mut far_x, mut far_z) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for l in lights {
        (x, z) = (x.min(l[0] - l[3]), z.min(l[2] - l[3]));
        (far_x, far_z) = (far_x.max(l[0] + l[3]), far_z.max(l[2] + l[3]));
    }
    let size = ((far_x - x).max(far_z - z) / CELLS as f32).max(0.1);
    for (n, l) in lights.iter().enumerate() {
        // A little over, so rounding never cuts a light short at a cell's edge.
        let r = l[3] + 0.05;
        let span = |v: f32| (((v - r) / size).max(0.0) as usize)..=(((v + r) / size).max(0.0) as usize).min(CELLS - 1);
        for j in span(l[2] - z) {
            for i in span(l[0] - x) {
                let off = |v: f32, k: usize| (k as f32 * size - v).max(v - (k + 1) as f32 * size).max(0.0);
                if off(l[0] - x, i).hypot(off(l[2] - z, j)) < r {
                    let k = j * CELLS + i;
                    cells[k / 4][k % 4] |= 1 << n;
                }
            }
        }
    }
    ([x, z, 1.0 / size, 0.0], cells)
}
