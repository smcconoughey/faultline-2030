//! Ground levelled for buildings. From the moment a site is staked out, a
//! building sits on a flat pad cut into the slope or built up from it, with
//! graded banks out to the natural ground and a skirt of trodden earth where
//! crews and trucks have been working. Yards get a quay level with the land.
//! Drawn only: the simulation keeps the map's heights for sight and high
//! ground, so every peer still agrees.
use crate::assets3d::World;
use std::collections::HashSet;
use std::sync::Arc;

/// The ground as drawn: heights on the map's vertex grid and the splat.
pub struct Relief {
    pub ver: u64,
    pub ht: Vec<f32>,
    pub splat: Vec<u8>,
    /// Footprints, grown a little, that trees, rocks and ground cover clear out of.
    pub clear: Vec<Pad>,
}

#[derive(Clone, Copy)]
pub struct Pad {
    pub x: f32,
    pub z: f32,
    s: f32,
    c: f32,
    hx: f32,
    hz: f32,
}

impl Pad {
    pub fn new(x: f32, z: f32, yaw: f32, hx: f32, hz: f32) -> Self {
        let (s, c) = yaw.sin_cos();
        Self { x, z, s, c, hx, hz }
    }
    /// Distance from a point to the footprint (0 inside).
    pub fn out(&self, px: f32, pz: f32) -> f32 {
        let (dx, dz) = (px - self.x, pz - self.z);
        let lx = dx * self.c - dz * self.s;
        let lz = dx * self.s + dz * self.c;
        (lx.abs() - self.hx).max(0.0).hypot((lz.abs() - self.hz).max(0.0))
    }
    fn reach(&self) -> f32 {
        self.hx.hypot(self.hz)
    }
    fn grow(&self, by: f32) -> Self {
        Self { hx: self.hx + by, hz: self.hz + by, ..*self }
    }
}

#[derive(Default)]
pub struct Pads {
    world: Option<Arc<World>>,
    ht: Vec<f32>,
    splat: Vec<u8>,
    clear: Vec<Pad>,
    seen: HashSet<u32>,
    dirty: bool,
    ver: u64,
    pub out: Option<Arc<Relief>>,
}

fn sstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Flat past the walls before the banks start, metres.
const LIP: f32 = 0.8;
/// Longest bank, metres.
const BANK_MAX: f32 = 12.0;

impl Pads {
    /// Start over on a map: its own ground, with the town's buildings set level.
    pub fn reset(&mut self, w: &Arc<World>) {
        if self.world.as_ref().is_some_and(|o| Arc::ptr_eq(o, w)) {
            return;
        }
        *self = Self { world: Some(w.clone()), ht: w.ht.clone(), splat: w.splat.clone(), ver: self.ver, ..Default::default() };
        for c in &w.civ {
            let h = c.w.max(c.d) / 2.0;
            self.cut(w, &Pad::new(c.x, c.z, -c.rot, h, h), false, Some(c.y));
        }
        self.dirty = true;
    }

    /// A building of ours or one we have seen: level it once.
    pub fn building(&mut self, id: u32, x: f32, z: f32, yaw: f32, half: f32, yard: bool) {
        let Some(w) = self.world.clone() else { return };
        if half < 1.0 || !self.seen.insert(id) {
            return;
        }
        let p = Pad::new(x, z, yaw, half, half);
        if self.cut(&w, &p, yard, None).is_some() {
            self.trodden(&w, &p);
            self.clear.push(p.grow(1.2));
            self.dirty = true;
        }
    }

    /// Hand the renderer and `ground` the new ground, if it changed.
    pub fn publish(&mut self) -> Option<Arc<Relief>> {
        if self.dirty {
            self.dirty = false;
            self.ver += 1;
            self.out = Some(Arc::new(Relief { ver: self.ver, ht: self.ht.clone(), splat: self.splat.clone(), clear: self.clear.clone() }));
        }
        self.out.clone()
    }

    /// Cut and fill to one level over the footprint, banks graded out to
    /// the natural ground. Water stays water; a yard only levels its land.
    fn cut(&mut self, w: &World, p: &Pad, yard: bool, level: Option<f32>) -> Option<f32> {
        let (v, half, cs) = (w.v, w.half, 2.0);
        let span = |c: f32, ext: f32| {
            let a = ((c - ext + half) / cs).floor().max(0.0) as usize;
            let b = (((c + ext + half) / cs).ceil().max(0.0) as usize).min(v - 1);
            a..=b
        };
        let pos = |ix: usize, iz: usize| (ix as f32 * cs - half, iz as f32 * cs - half);
        let land = |h: f32| if yard { h > 0.0 } else { h >= 0.0 };
        let r = p.reach() + LIP;
        let level = match level {
            Some(l) => l,
            None => {
                let (mut sum, mut n) = (0.0, 0);
                for iz in span(p.z, r) {
                    for ix in span(p.x, r) {
                        let (px, pz) = pos(ix, iz);
                        let h = self.ht[iz * v + ix];
                        if p.out(px, pz) <= LIP && land(h) {
                            sum += h;
                            n += 1;
                        }
                    }
                }
                if n == 0 {
                    return None;
                }
                (sum / n as f32).max(if yard { 0.3 } else { 0.05 })
            }
        };
        for iz in span(p.z, r + BANK_MAX) {
            for ix in span(p.x, r + BANK_MAX) {
                let i = iz * v + ix;
                let h = self.ht[i];
                if !land(h) {
                    continue;
                }
                let (px, pz) = pos(ix, iz);
                let d = p.out(px, pz) - LIP;
                let k = if d <= 0.0 { 1.0 } else { 1.0 - sstep(0.0, (2.5 + 1.6 * (h - level).abs()).min(BANK_MAX), d) };
                self.ht[i] = h + (level - h) * k;
            }
        }
        Some(level)
    }

    /// Worn earth round a building, ragged at the edge.
    fn trodden(&mut self, w: &World, p: &Pad) {
        let sp = w.splat_size as usize;
        let apron = (2.5 + p.reach() * 0.35).min(7.0);
        let px = |x: f32| (x + w.half) / (w.half * 2.0) * sp as f32;
        let ext = p.reach() + apron * 1.4;
        let (x0, x1) = (px(p.x - ext).floor().max(0.0) as usize, (px(p.x + ext).ceil().max(0.0) as usize).min(sp - 1));
        let (z0, z1) = (px(p.z - ext).floor().max(0.0) as usize, (px(p.z + ext).ceil().max(0.0) as usize).min(sp - 1));
        let to_world = |i: usize| (i as f32 + 0.5) / sp as f32 * w.half * 2.0 - w.half;
        for iz in z0..=z1 {
            for ix in x0..=x1 {
                let (x, z) = (to_world(ix), to_world(iz));
                let d = p.out(x, z) + (crate::dressing::vnoise(x * 0.3, z * 0.3, 11) - 0.5) * apron * 0.8;
                let a = 1.0 - sstep(apron * 0.3, apron, d);
                let c = &mut self.splat[(iz * sp + ix) * 4];
                *c = (*c).max((a * 235.0) as u8);
            }
        }
    }
}

/// How far the drawn ground at a point was raised (or cut down) from the map.
pub fn delta(w: &World, r: &Relief, x: f32, z: f32) -> f32 {
    if r.ht.len() != w.ht.len() {
        return 0.0;
    }
    let cs = 2.0;
    let fx = ((x + w.half) / cs).clamp(0.0, w.n as f32 - 0.001);
    let fz = ((z + w.half) / cs).clamp(0.0, w.n as f32 - 0.001);
    let (ix, iz) = (fx as usize, fz as usize);
    let (u, t) = (fx - ix as f32, fz - iz as f32);
    let i = iz * w.v + ix;
    let d = |k: usize| r.ht[k] - w.ht[k];
    let a = d(i) + (d(i + 1) - d(i)) * u;
    let b = d(i + w.v) + (d(i + w.v + 1) - d(i + w.v)) * u;
    a + (b - a) * t
}
