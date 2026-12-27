//! The ground a base makes for itself. Every finished building adds to one
//! shared yard, and gets a service road from its front to the rest of the
//! base and on to the map's own roads. Painted into the land texture's road
//! layer (land.rs) as the match goes; the simulation knows nothing of it.
use crate::assets3d::World;
use crate::land::{half_float, seg, MARGIN};
use glam::Mat4;
use std::collections::{BinaryHeap, HashSet};

/// What a side builds on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cover {
    /// Poured concrete in big square bays.
    Concrete,
    /// Precast airfield slabs, two metres by six, weeds in the joints.
    Slabs,
    /// Rolled earth, and tracks instead of roads.
    Earth,
    /// Bright new concrete, great even bays: China.
    Pale,
    /// Red-brown block paving: Britain.
    Brick,
    /// Clinker and coal dust rolled flat, with tracks: North Korea.
    Cinder,
}

impl Cover {
    pub fn loose(self) -> bool {
        matches!(self, Cover::Earth | Cover::Cinder)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Site {
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub hx: f32,
    pub hz: f32,
    pub owner: usize,
    pub cover: Cover,
    /// Its kit is desert tan rather than green.
    pub tan: bool,
    /// Stands in the shared yard, not out on its own like a gun or a trap.
    pub yard: bool,
    /// Goes in and out over the back: a naval yard's front is its pier.
    pub back: bool,
    /// Up and running; until then the ground is only churned.
    pub done: bool,
}

impl Site {
    /// Signed distance to the walls grown by `pad`, positive inside.
    pub fn inside(&self, x: f32, z: f32, pad: f32) -> f32 {
        let (s, c) = self.yaw.sin_cos();
        let (dx, dz) = (x - self.x, z - self.z);
        let (qx, qz) = ((dx * c - dz * s).abs() - self.hx - pad, (dx * s + dz * c).abs() - self.hz - pad);
        -(qx.max(qz).min(0.0) + qx.max(0.0).hypot(qz.max(0.0)))
    }
    fn door(&self, out: f32) -> (f32, f32) {
        let (s, c) = self.yaw.sin_cos();
        let d = (self.hz + out) * if self.back { -1.0 } else { 1.0 };
        (self.x + s * d, self.z + c * d)
    }
}

/// Owners from here on are the map's oil sites, not players.
pub const OIL: usize = 1000;

/// Room a building keeps round its walls, and the widest gap between two
/// that the yard closes over.
const APRON: f32 = 3.0;
const CLOSE: i32 = 6;
/// A patch of green shut in by paving is paved too, up to this many square metres.
const PATCH: usize = 260;
/// Rows of a bot's base are this far apart (`bot_lot` in ai.rs), with the
/// street between them this far out from the headquarters' front wall.
const ROW: f32 = 24.0;
const STREET: f32 = 6.0;
/// Half-width of a service road.
const HALF: f32 = 2.3;
/// Beyond this from the edge nothing of a yard or a road is drawn.
const FADE: f32 = 4.2;

#[derive(Clone)]
struct Base {
    owner: usize,
    cover: Cover,
    sites: Vec<Site>,
    /// Streets, and the way out to the map's own roads.
    roads: Vec<Vec<[f32; 2]>>,
    /// Whose front each street comes from.
    from: Vec<(f32, f32)>,
    trunk: Vec<[f32; 2]>,
    /// The map's other roads into the yard, brought up to the base's own.
    spurs: Vec<Vec<[f32; 2]>>,
    /// Where a drive runs out onto a track or open ground.
    ends: Vec<[f32; 2]>,
    /// How much wider than its own streets each way is, every four metres:
    /// along a road of the map it is as wide as that, and grows into it slowly.
    wider: Vec<Vec<f32>>,
    /// The yard in the frame of the first building: metres in from its edge,
    /// one cell a metre.
    at: (f32, f32),
    trig: (f32, f32),
    lo: (i32, i32),
    size: (usize, usize),
    field: Vec<f32>,
    /// What stands about in it: model, position and turn.
    kit: Vec<(&'static str, [f32; 3])>,
    /// An oil site off a track: its drive is dirt too.
    dirt: bool,
}

/// Which rows and columns of a texture changed.
#[derive(Clone, Copy)]
pub struct Rect {
    pub x0: usize,
    pub z0: usize,
    pub x1: usize,
    pub z1: usize,
}

/// Every base on the map as the viewer knows them.
#[derive(Clone, Default)]
pub struct Plan {
    roads: Vec<crate::land::Road>,
    bases: Vec<Base>,
    /// Buildings in the order they were seen, with what each changed (x and
    /// z from, x and z to), for the painter to catch up on.
    pub log: Vec<(Site, Option<[f32; 4]>)>,
}

/// The road layer of the land texture, as baked and as painted, and the layer
/// of the yards over it: metres in from the edge of their streets, which way
/// they face, metres in from their own edge, and what they are laid with.
pub struct Paint {
    /// The map's own roads, before any base's.
    pub old: Vec<[u16; 4]>,
    pub px: Vec<[u16; 4]>,
    pub yards: Vec<[u16; 4]>,
    pub size: usize,
    pub ld: f32,
    ts: f32,
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn unhalf(h: u16) -> f32 {
    let (s, e, m) = ((h as u32 & 0x8000) << 16, (h as u32 >> 10) & 31, h as u32 & 0x3ff);
    if e == 0 {
        return 0.0;
    }
    f32::from_bits(s | ((e + 112) << 23) | (m << 13))
}

/// No yard here.
const BARE: [f32; 4] = [-9.0, 0.0, -9.0, 0.0];

impl Paint {
    /// The yards' layer of an empty map.
    pub fn blank(size: usize) -> Vec<u16> {
        BARE.map(half_float).repeat(size * size)
    }

    /// `texels`: the land texture, whose second layer is the roads.
    pub fn new(texels: &[u16], size: usize, half: f32) -> Self {
        let old: Vec<[u16; 4]> = texels[size * size * 4..].chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
        let ld = half + MARGIN;
        Self { px: old.clone(), old, yards: vec![BARE.map(half_float); size * size], size, ld, ts: ld * 2.0 / size as f32 }
    }

    /// Redo a stretch of ground. Gives back the texels to upload.
    pub fn redo(&mut self, plan: &Plan, area: [f32; 4], w: &World) -> Rect {
        let cell = |v: f32| ((v + self.ld) / self.ts).clamp(0.0, self.size as f32 - 1.0) as usize;
        let r = Rect { x0: cell(area[0]), z0: cell(area[1]), x1: cell(area[2]) + 1, z1: cell(area[3]) + 1 };
        for iz in r.z0..r.z1 {
            let row = iz * self.size;
            self.px[row + r.x0..row + r.x1].copy_from_slice(&self.old[row + r.x0..row + r.x1]);
            self.yards[row + r.x0..row + r.x1].fill(BARE.map(half_float));
        }
        for b in &plan.bases {
            b.paint(&mut self.px, &mut self.yards, self.size, self.ld, self.ts, r, w);
        }
        r
    }
}

impl Plan {
    pub fn new(id: &str, w: Option<&World>) -> Self {
        Self { roads: w.map_or_else(|| crate::land::roads(id), |w| crate::land::joined(id, w)), ..Self::default() }
    }

    /// The quarter turn that faces the nearest road from (x, z), paved ones first.
    pub fn facing(&self, x: f32, z: f32) -> f32 {
        let near = self.roads.iter().filter(|r| r.kind < 1.5).flat_map(|r| r.pts.windows(2).map(move |s| (nearest([x, z], s[0], s[1]), r.kind)));
        let gap = |(p, kind): &([f32; 2], f32)| (p[0] - x).hypot(p[1] - z) + if *kind > 0.0 { 0.0 } else { 40.0 };
        let Some((p, _)) = near.min_by(|a, b| gap(a).total_cmp(&gap(b))) else { return 0.0 };
        let q = std::f32::consts::FRAC_PI_2;
        ((p[0] - x).atan2(p[1] - z) / q).round() * q
    }

    /// Take in a building, new or just finished.
    pub fn add(&mut self, s: Site, w: &World, blockers: &[u8]) {
        let area = if s.yard { self.grow(s, w, blockers) } else { None };
        self.log.push((s, area));
    }

    fn grow(&mut self, s: Site, w: &World, blockers: &[u8]) -> Option<[f32; 4]> {
        let k = match self.bases.iter().position(|b| b.owner == s.owner) {
            Some(k) => k,
            None => {
                let (sn, c) = s.yaw.sin_cos();
                self.bases.push(Base { owner: s.owner, cover: s.cover, sites: Vec::new(), roads: Vec::new(), from: Vec::new(), trunk: Vec::new(), spurs: Vec::new(), ends: Vec::new(), wider: Vec::new(), at: (s.x, s.z), trig: (sn, c), lo: (0, 0), size: (0, 0), field: Vec::new(), kit: Vec::new(), dirt: false });
                self.bases.len() - 1
            }
        };
        match self.bases[k].sites.iter_mut().find(|o| (o.x, o.z) == (s.x, s.z)) {
            Some(o) => *o = s,
            None => self.bases[k].sites.push(s),
        }
        if !s.done {
            return None;
        }
        self.bases[k].lay_yard(w);
        let before: Vec<[f32; 2]> = self.bases[k].ways().flatten().copied().collect();
        let first = self.bases[k].sites[0];
        if s.owner >= OIL {
            // A short drive to a paved road, or a dirt one to a track.
            // None where a road or a track runs right up to the slab.
            let there = self.roads.iter().filter(|r| r.kind < 1.5).any(|r| [r.pts.first(), r.pts.last()].into_iter().flatten().any(|p| first.inside(p[0], p[1], 0.0) > -2.0) || r.kind < 0.0 && r.edge(first.x, first.z) > 0.0);
            let paved = if there { Some(Vec::new()) } else { self.route(k, &first, w, blockers, Some((0.0, 30.0))) };
            // Nobody pours a road to a pump out in the sand or the snow.
            let id = w.info["id"].as_str().unwrap_or("");
            let wild = matches!(w.info["biome"].as_str(), Some("desert" | "winter")) || crate::land::works(id).at(w, first.x, first.z);
            self.bases[k].dirt = wild || paved.is_none();
            self.bases[k].trunk = paved.or_else(|| self.route(k, &first, w, blockers, Some((-2.0, 30.0)))).unwrap_or_default();
        } else if self.bases[k].trunk.is_empty() || self.bases[k].built_on(&self.bases[k].trunk, (first.x, first.z)) {
            // The way out stays put unless something is built across it.
            self.bases[k].trunk = self.route(k, &first, w, blockers, Some((-2.0, 46.0))).unwrap_or_default();
        }
        let mut again: Vec<Site> = Vec::new();
        for n in (0..self.bases[k].roads.len()).rev() {
            if self.cut_off(k, n) {
                let b = &mut self.bases[k];
                let (at, _) = (b.from.remove(n), b.roads.remove(n));
                again.extend(b.sites.iter().find(|o| (o.x, o.z) == at && at != (s.x, s.z)));
            }
        }
        if s != first {
            again.push(s);
        }
        for s in again {
            if let Some(road) = self.route(k, &s, w, blockers, None) {
                self.bases[k].roads.push(road);
                self.bases[k].from.push((s.x, s.z));
            }
        }
        self.bases[k].spurs.clear();
        if s.owner < OIL {
            self.bases[k].spurs = self.spurs(k, w);
            self.bases[k].dock();
        }
        let b = &self.bases[k];
        let meets = |n: usize, p: [f32; 2]| b.ways().enumerate().any(|(i, r)| i != n && r.windows(2).any(|s| seg(p[0], p[1], s[0], s[1]) < 2.5));
        let ends = b.ways().enumerate().filter_map(|(n, r)| r.last().map(|p| (n, *p))).filter(|&(n, p)| !meets(n, p) && !self.roads.iter().any(|r| r.kind > 0.0 && r.kind < 1.5 && r.edge(p[0], p[1]) > -1.5 && !w.starts.iter().any(|q| (q.0 - p[0]).hypot(q.1 - p[1]) < crate::land::YARD + 8.0))).map(|e| e.1).collect();
        let wider = b.ways().map(|r| self.wider(r)).collect();
        let b = &mut self.bases[k];
        (b.ends, b.wider) = (ends, wider);
        b.furnish(w);
        let mut a = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        let mut grow = |x: f32, z: f32, r: f32| a = [a[0].min(x - r), a[1].min(z - r), a[2].max(x + r), a[3].max(z + r)];
        for s in b.sites.iter().filter(|s| s.done) {
            grow(s.x, s.z, s.hx.hypot(s.hz) + APRON + CLOSE as f32 + FADE);
        }
        for p in b.ways().flatten().chain(&before) {
            grow(p[0], p[1], HALF + 1.5 + FADE);
        }
        Some(a)
    }

    fn wider(&self, way: &[[f32; 2]]) -> Vec<f32> {
        let mut out = Vec::new();
        let (mut run, mut next) = (0.0, 0.0);
        for s in way.windows(2) {
            let l = (s[1][0] - s[0][0]).hypot(s[1][1] - s[0][1]);
            while next <= run + l && l > 0.0 {
                let t = (next - run) / l;
                let (x, z) = (s[0][0] + (s[1][0] - s[0][0]) * t, s[0][1] + (s[1][1] - s[0][1]) * t);
                let on = self.roads.iter().filter(|r| r.kind > 0.0 && r.kind < 1.5 && r.edge(x, z) > r.half - 1.4).map(|r| r.half - HALF);
                out.push(on.fold(0.0, f32::max).min(1.5));
                next += 4.0;
            }
            run += l;
        }
        // No more than a hand's breadth a metre, from its own width where it begins.
        if let Some(o) = out.first_mut() {
            *o = 0.0;
        }
        for i in 1..out.len() {
            out[i] = out[i].min(out[i - 1] + 0.3);
        }
        for i in (1..out.len()).rev() {
            out[i - 1] = out[i - 1].min(out[i] + 0.3);
        }
        out
    }

    /// The map's asphalt thins out before a starting base (land.rs). Roads the way
    /// out does not take are followed in from there, on their old bed, to the
    /// first street of the base, or they would stop in the grass.
    fn spurs(&self, k: usize, w: &World) -> Vec<Vec<[f32; 2]>> {
        let b = &self.bases[k];
        let gap = |p: [f32; 2], q: (f32, f32)| (p[0] - q.0).hypot(p[1] - q.1);
        let cut = crate::land::YARD + 16.0;
        let Some(&home) = w.starts.iter().find(|q| gap([b.at.0, b.at.1], **q) < crate::land::YARD) else { return Vec::new() };
        let mut out: Vec<Vec<[f32; 2]>> = Vec::new();
        for r in self.roads.iter().filter(|r| r.kind > 0.0 && r.kind < 1.5) {
            let mut line: Vec<[f32; 2]> = Vec::new();
            for p in r.pts.windows(2) {
                let n = (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]).ceil().max(1.0);
                line.extend((0..n as i32).map(|i| i as f32 / n).map(|t| [p[0][0] + (p[1][0] - p[0][0]) * t, p[0][1] + (p[1][1] - p[0][1]) * t]));
            }
            line.extend(r.pts.last());
            for _ in 0..2 {
                line.reverse();
                for i in (1..line.len()).filter(|&i| gap(line[i - 1], home) >= cut && gap(line[i], home) < cut) {
                    let ways = || b.ways().chain(&out).flat_map(|r| r.windows(2));
                    let near = |p: [f32; 2]| ways().map(|s| nearest(p, s[0], s[1])).min_by(|a, c| gap(p, (a[0], a[1])).total_cmp(&gap(p, (c[0], c[1]))));
                    let inside = line[i - 1..].iter().take_while(|p| gap(**p, home) < cut + 1.5);
                    // As far as it comes closest to a street, and on to that; it
                    // turns off sooner where something stands on the old bed.
                    let mut turns: Vec<(usize, [f32; 2], f32)> = Vec::new();
                    for (n, &p) in inside.enumerate() {
                        let Some(q) = near(p) else { break };
                        let d = gap(p, (q[0], q[1]));
                        turns.push((n, q, d));
                        if d < 2.5 {
                            break;
                        }
                    }
                    turns.sort_by(|a, c| a.2.total_cmp(&c.2));
                    let way = turns.iter().filter(|t| t.2 < 28.0).map(|&(n, q, _)| {
                        let mut path: Vec<[f32; 2]> = line[(i - 1).saturating_sub(4)..i + n].iter().step_by(4).copied().collect();
                        path.push(q);
                        // Like every way it runs from the base outward.
                        path.reverse();
                        eased(&path)
                    });
                    if let Some(path) = way.into_iter().find(|p| !b.built_on(p, (f32::MAX, 0.0))) {
                        out.push(path);
                    }
                }
            }
        }
        out
    }

    /// Whether a street no longer leads anywhere, or has been built across.
    fn cut_off(&self, k: usize, n: usize) -> bool {
        let b = &self.bases[k];
        let Some(&[x, z]) = b.roads[n].last() else { return true };
        let meets = |r: &Vec<[f32; 2]>| r.windows(2).any(|s| seg(x, z, s[0], s[1]) < 2.0);
        let joined = b.ways().enumerate().any(|(i, r)| i != n && meets(r)) || self.roads.iter().any(|r| r.kind < 1.5 && r.edge(x, z) > -1.0);
        !joined || b.built_on(&b.roads[n], b.from[n])
    }

    /// Masts, gates and stores near (x, z), ready to draw.
    pub fn kit(&self, x: f32, z: f32, r: f32) -> impl Iterator<Item = (&'static str, Mat4)> + '_ {
        self.bases.iter().flat_map(|b| &b.kit).filter(move |(_, k)| (k[0] - x).abs() < r && (k[1] - z).abs() < r).map(|&(id, [x, z, yaw])| (id, Mat4::from_translation(glam::Vec3::new(x, 0.0, z)) * Mat4::from_rotation_y(yaw)))
    }

    /// Every player's base that has people in it: owner, buildings, and the ways
    /// from their doors outward.
    pub fn staffed(&self) -> impl Iterator<Item = (usize, &[Site], impl Iterator<Item = &Vec<[f32; 2]>>)> {
        self.bases.iter().filter(|b| b.owner < OIL).map(|b| (b.owner, &b.sites[..], b.roads.iter().chain(std::iter::once(&b.trunk))))
    }

    /// A site in the middle of town or on a quay stands on the paving there.
    pub fn in_town(&self, owner: usize, w: &World) -> bool {
        let Some(b) = self.bases.iter().find(|b| b.owner == owner && owner >= OIL) else { return false };
        let r = b.sites[0].hx * 1.7 + 12.0;
        let round = (0..8).map(|k| (b.at.0 + (k as f32 * 0.785).cos() * r, b.at.1 + (k as f32 * 0.785).sin() * r));
        let (mut dry, mut paved) = (0, 0);
        for (x, z) in round.filter(|p| w.above(p.0, p.1) > 0.6) {
            dry += 1;
            paved += usize::from(crate::dressing::splat(w, x, z)[3] > 0.6);
        }
        paved > 1 && paved * 2 >= dry
    }

    /// The lot the map came with round a side's first building: its middle and radius.
    pub fn lot(&self, owner: usize) -> (f32, f32, f32) {
        self.bases.iter().find(|b| b.owner == owner).map_or((1e4, 1e4, 1.0), |b| (b.at.0, b.at.1, if owner < OIL { 36.0 } else { b.sites[0].hx * 1.7 + 8.0 }))
    }

    /// Worn earth over the whole yard of a side that paves nothing, for the
    /// ground splat's first channel.
    pub fn earth(&self, owner: usize, x: f32, z: f32) -> Option<f32> {
        let b = self.bases.iter().find(|b| b.owner == owner)?;
        Some(b.edge(x, z))
    }

    /// Whether (x, z) is built over: nothing small and green stays there.
    pub fn covers(&self, x: f32, z: f32) -> bool {
        self.bases.iter().any(|b| b.edge(x, z) > -0.4 || b.ways().any(|r| r.windows(2).any(|s| seg(x, z, s[0], s[1]) < HALF + 0.5)))
    }

    /// The way from a new building's front to the nearest road, the base's
    /// own or the map's: two-metre cells along the base's lines, as few
    /// turns as it can, round walls, trees, water and slopes.
    fn route(&self, k: usize, s: &Site, w: &World, blockers: &[u8], out: Option<(f32, f32)>) -> Option<Vec<[f32; 2]>> {
        const C: f32 = 2.0;
        const R: i32 = 56;
        const N: usize = (R * 2 + 1) as usize;
        const DIRS: [(i32, i32); 8] = [(0, 1), (1, 1), (1, 0), (1, -1), (0, -1), (-1, -1), (-1, 0), (-1, 1)];
        let out_of = out.is_some();
        let (least, far) = out.unwrap_or((-2.0, 110.0));
        let b = &self.bases[k];
        let (sn, c) = b.trig;
        // Straight out of the front to begin with.
        let (fs, fc) = s.yaw.sin_cos();
        let (fs, fc) = if s.back { (-fs, -fc) } else { (fs, fc) };
        let out = (0..8u8).max_by(|&p, &q| {
            let d = |k: u8| {
                let (i, j) = DIRS[k as usize];
                let (x, z) = (i as f32 * c + j as f32 * sn, -(i as f32) * sn + j as f32 * c);
                (x * fs + z * fc) / x.hypot(z)
            };
            d(p).total_cmp(&d(q))
        })?;
        // Everyone's drive runs out to the same lines, so streets fall together.
        let door = {
            let d = s.door(HALF + 1.0);
            let (lx, lz) = b.local(d.0, d.1);
            let on = |v: f32, from: f32, way: i32| from + if way > 0 { ((v - from) / C).ceil() } else { ((v - from) / C).floor() } * C;
            let (lx, lz) = match DIRS[out as usize] {
                (0, w) => (lx, on(lz, b.sites[0].hz + STREET, w)),
                (w, 0) => (on(lx, 0.0, w), lz),
                _ => (lx, lz),
            };
            (b.at.0 + lx * c + lz * sn, b.at.1 - lx * sn + lz * c)
        };
        let world = |i: i32, j: i32| {
            let (lx, lz) = (i as f32 * C, j as f32 * C);
            (door.0 + lx * c + lz * sn, door.1 - lx * sn + lz * c)
        };
        let all: Vec<&Site> = self.bases.iter().flat_map(|b| &b.sites).collect();
        let n = w.n as i32;
        let blocked = |x: f32, z: f32| {
            let (cx, cz) = (((x + w.half) * 0.5).floor() as i32, ((z + w.half) * 0.5).floor() as i32);
            if cx < 1 || cz < 1 || cx >= n - 1 || cz >= n - 1 || blockers.get((cz * n + cx) as usize).is_some_and(|&b| b != 0) {
                return true;
            }
            let h = |dx: i32, dz: i32| w.ht[((cz + dz) * w.v as i32 + cx + dx) as usize];
            let (a, b, c, d) = (h(0, 0), h(1, 0), h(0, 1), h(1, 1));
            let (lo, hi) = (a.min(b).min(c).min(d), a.max(b).max(c).max(d));
            lo < 0.35 || hi - lo > 1.3 || w.civ.iter().any(|c| {
                let (dx, dz) = (x - c.x, z - c.z);
                let (s, co) = (-c.rot).sin_cos();
                let (u, v) = ((dx * co - dz * s).abs() - c.w * 0.5, (dx * s + dz * co).abs() - c.d * 0.5);
                u.max(v) < HALF + 0.8
            })
        };
        let bed = |x: f32, z: f32| out_of && self.roads.iter().any(|r| r.kind > 0.0 && r.kind < 1.5 && r.edge(x, z) > 1.0);
        // Cost of a cell; none where no road can go.
        let step = |x: f32, z: f32| -> Option<f32> {
            let near = all.iter().map(|o| o.inside(x, z, 0.0)).fold(f32::MIN, f32::max);
            if near > -HALF + 0.3 || blocked(x, z) {
                return None;
            }
            // Everyone uses the same streets: down the rows, up the middle.
            let (lx, lz) = b.local(x, z);
            let row = (lz - b.sites[0].hz - STREET).rem_euclid(ROW);
            let street = (row.min(ROW - row) < 1.2 || lx.abs() < 1.2 && lz > b.sites[0].hz) && b.edge(x, z) > -14.0;
            // Not side by side with a street that is already there.
            let beside = !out_of && b.ways().any(|r| r.windows(2).any(|s| seg(x, z, s[0], s[1]) < HALF * 2.0 + 1.5));
            Some(if near > -HALF - 1.2 { 1.9 } else { 1.0 } * if street { 0.45 } else if beside { 2.2 } else if bed(x, z) { 0.6 } else { 1.0 })
        };
        let own = |x: f32, z: f32| !out_of && b.ways().any(|r| r.windows(2).any(|s| seg(x, z, s[0], s[1]) < 2.4));
        // Tracks are paved over by the yard; streets of the map run through it.
        // Near a base the map's asphalt has thinned out (land.rs): run on to where it is whole.
        let gone = |x: f32, z: f32| w.starts.iter().any(|p| (p.0 - x).hypot(p.1 - z) < crate::land::YARD + 16.0);
        let map = |x: f32, z: f32| self.roads.iter().any(|r| r.kind < 1.5 && r.kind > least && r.edge(x, z) > 0.6 && if r.kind > 0.0 { !gone(x, z) } else { b.edge(x, z) < -2.0 });
        let b_edge = |x: f32, z: f32| b.edge(x, z) > 0.0;
        let id = |i: i32, j: i32| ((j + R) as usize) * N + (i + R) as usize;
        let mut best = vec![f32::MAX; N * N];
        let mut from: Vec<(u32, u8)> = vec![(u32::MAX, 0); N * N];
        #[derive(PartialEq)]
        struct Node(f32, i32, i32, u8);
        impl Eq for Node {}
        impl PartialOrd for Node {
            fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
                Some(self.cmp(o))
            }
        }
        impl Ord for Node {
            fn cmp(&self, o: &Self) -> std::cmp::Ordering {
                o.0.total_cmp(&self.0).then(o.1.cmp(&self.1)).then(o.2.cmp(&self.2))
            }
        }
        let mut heap = BinaryHeap::new();
        best[id(0, 0)] = 0.0;
        heap.push(Node(0.0, 0, 0, out));
        let mut end = None;
        let mut done = HashSet::new();
        while let Some(Node(cost, i, j, dir)) = heap.pop() {
            if !done.insert((i, j)) {
                continue;
            }
            let (x, z) = world(i, j);
            if own(x, z) || map(x, z) {
                end = Some((i, j));
                break;
            }
            if cost > far {
                break;
            }
            for (k, &(di, dj)) in DIRS.iter().enumerate() {
                let (a, b) = (i + di, j + dj);
                if a.abs() > R || b.abs() > R || done.contains(&(a, b)) {
                    continue;
                }
                let (x, z) = world(a, b);
                let Some(c) = step(x, z) else { continue };
                let turn = (k as i32 - i32::from(dir)).rem_euclid(8);
                let bend = [0.0, 1.6, 3.0, 9.0, 30.0, 9.0, 3.0, 1.6][turn as usize];
                let long = if k % 2 == 0 {
                    1.0
                } else if b_edge(x, z) {
                    3.0
                } else {
                    1.45
                };
                let v = cost + c * long + bend;
                if v < best[id(a, b)] {
                    best[id(a, b)] = v;
                    from[id(a, b)] = (id(i, j) as u32, k as u8);
                    heap.push(Node(v, a, b, k as u8));
                }
            }
        }
        let front = s.door(-0.5);
        let (i, j) = end?;
        let mut pts = Vec::new();
        let mut at = id(i, j);
        loop {
            let (x, z) = world((at % N) as i32 - R, (at / N) as i32 - R);
            pts.push([x, z]);
            if from[at].0 == u32::MAX {
                break;
            }
            at = from[at].0 as usize;
        }
        // Meet the middle of the road it joins.
        if let Some(p) = pts.first().copied() {
            let near = b.ways().filter(|_| !out_of).flat_map(|r| r.windows(2)).chain(self.roads.iter().filter(|r| r.kind < 1.5 && r.kind > least).flat_map(|r| r.pts.windows(2))).map(|s| nearest(p, s[0], s[1])).min_by(|a, b| (a[0] - p[0]).hypot(a[1] - p[1]).total_cmp(&(b[0] - p[0]).hypot(b[1] - p[1])));
            if let Some(q) = near.filter(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < 9.0) {
                pts.insert(0, q);
            }
        }
        pts.push([front.0, front.1]);
        pts.reverse();
        Some(eased(&pts))
    }
}

fn nearest(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / (dx * dx + dz * dz).max(1e-6)).clamp(0.0, 1.0);
    [a[0] + dx * t, a[1] + dz * t]
}

/// Straight runs with the corners taken round.
fn eased(pts: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut run: Vec<[f32; 2]> = Vec::new();
    for &p in pts {
        if let [.., a, b] = run[..] {
            let (u, v) = ([b[0] - a[0], b[1] - a[1]], [p[0] - b[0], p[1] - b[1]]);
            if (u[0] * v[1] - u[1] * v[0]).abs() < 0.02 * u[0].hypot(u[1]) * v[0].hypot(v[1]) + 1e-4 && u[0] * v[0] + u[1] * v[1] > 0.0 {
                run.pop();
            }
        }
        run.push(p);
    }
    let mut out = vec![run[0]];
    for k in 1..run.len().saturating_sub(1) {
        let (a, b, c) = (run[k - 1], run[k], run[k + 1]);
        let (la, lc) = ((a[0] - b[0]).hypot(a[1] - b[1]), (c[0] - b[0]).hypot(c[1] - b[1]));
        let r = (la.min(lc) * 0.5).min(5.0);
        let p = [b[0] + (a[0] - b[0]) / la.max(1e-3) * r, b[1] + (a[1] - b[1]) / la.max(1e-3) * r];
        let q = [b[0] + (c[0] - b[0]) / lc.max(1e-3) * r, b[1] + (c[1] - b[1]) / lc.max(1e-3) * r];
        for i in 0..=6 {
            let t = i as f32 / 6.0;
            let k = |u: f32, v: f32, w: f32| u * (1.0 - t) * (1.0 - t) + 2.0 * v * t * (1.0 - t) + w * t * t;
            out.push([k(p[0], b[0], q[0]), k(p[1], b[1], q[1])]);
        }
    }
    if run.len() > 1 {
        out.push(run[run.len() - 1]);
    }
    out
}

/// What a side leaves lying about: desert tan or field green.
fn stores(cover: Cover, tan: bool, h: f32) -> &'static str {
    let list: [&str; 6] = match (cover, tan) {
        (Cover::Concrete, true) => ["env:load_tan", "env:drums_tan", "env:genset_tan", "env:box_tan", "env:reel", "env:drums_tan"],
        (Cover::Earth | Cover::Cinder, true) => ["env:drums_tan", "env:crates", "env:drums_tan", "env:load_tan", "env:woodpile", "env:crates"],
        (Cover::Earth | Cover::Cinder, false) => ["env:drums", "env:crates", "env:load", "env:drums", "env:reel", "env:woodpile"],
        (Cover::Slabs, _) => ["env:load", "env:drums", "env:genset", "env:box", "env:reel", "env:slabs"],
        _ => ["env:load", "env:drums", "env:genset", "env:box", "env:reel", "env:load"],
    };
    list[((h * 6.0) as usize).min(5)]
}

impl Base {
    fn ways(&self) -> impl Iterator<Item = &Vec<[f32; 2]>> {
        self.roads.iter().chain(std::iter::once(&self.trunk)).chain(&self.spurs)
    }

    /// Where the map's asphalt comes in, the way out needs no stub of its own
    /// past the junction to some track.
    fn dock(&mut self) {
        let gap = |p: [f32; 2], q: [f32; 2]| (p[0] - q[0]).hypot(p[1] - q[1]);
        let cut = self.spurs.iter().filter_map(|s| s.first()).filter_map(|&q| {
            (1..self.trunk.len()).rev().find(|&i| gap(nearest(q, self.trunk[i - 1], self.trunk[i]), q) < 1.0).map(|i| (i, q))
        }).max_by_key(|c| c.0);
        let Some((i, q)) = cut else { return };
        let rest: Vec<[f32; 2]> = std::iter::once(q).chain(self.trunk[i..].iter().copied()).collect();
        let used = self.roads.iter().filter_map(|r| r.last()).any(|e| rest.windows(2).any(|s| gap(nearest(*e, s[0], s[1]), *e) < 2.0 && gap(*e, q) > 3.0));
        if !used && rest.windows(2).map(|s| gap(s[0], s[1])).sum::<f32>() < 30.0 {
            self.trunk.truncate(i);
            self.trunk.push(q);
        }
    }

    /// Whether anything but the building at `own` stands on a path.
    fn built_on(&self, path: &[[f32; 2]], own: (f32, f32)) -> bool {
        path.windows(2).any(|p| {
            let n = ((p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]) / 1.5).ceil().max(1.0);
            (0..=n as i32).any(|i| {
                let t = i as f32 / n;
                let (x, z) = (p[0][0] + (p[1][0] - p[0][0]) * t, p[0][1] + (p[1][1] - p[0][1]) * t);
                self.sites.iter().any(|s| (s.x, s.z) != own && s.inside(x, z, 0.8) > 0.0)
            })
        })
    }

    /// Stores along the back and side walls, floodlights down the service
    /// roads, a gatehouse where a road leaves the yard.
    fn furnish(&mut self, w: &World) {
        use crate::dressing::hash;
        let mut kit: Vec<(&'static str, [f32; 3])> = Vec::new();
        let sites: Vec<Site> = self.sites.iter().copied().collect();
        let road = |x: f32, z: f32| self.ways().flat_map(|r| r.windows(2)).map(|s| seg(x, z, s[0], s[1])).fold(99.0, f32::min);
        let walls = |x: f32, z: f32| sites.iter().map(|s| s.inside(x, z, 0.0)).fold(-99.0, f32::max);
        let tan = sites.first().is_some_and(|s| s.tan);
        // Nothing in the way on the sides of a landing pad.
        let clear = self.owner >= OIL && self.cover.loose();
        for s in sites.iter().filter(|s| s.done && !s.back && !clear) {
            let (sn, c) = s.yaw.sin_cos();
            for (side, (ux, uz, half, out)) in [(-1.0f32, 0.0f32, s.hz, s.hx), (1.0, 0.0, s.hz, s.hx), (0.0, -1.0, s.hx, s.hz)].into_iter().enumerate() {
                let n = (half * 2.0 / 3.6) as i32;
                for k in 0..n {
                    let t = (k as f32 + 0.5) / n as f32 * 2.0 * half - half;
                    let h = hash(s.x + t, s.z, 31 + side as u32);
                    if h > 0.4 {
                        continue;
                    }
                    let (lx, lz) = (ux * (out + 1.7) + uz.abs() * t, uz * (out + 1.7) + ux.abs() * t);
                    let (x, z) = (s.x + lx * c + lz * sn, s.z - lx * sn + lz * c);
                    if walls(x, z) > -1.2 || road(x, z) < HALF + 1.6 || self.edge(x, z) < 1.0 || w.above(x, z) < 0.5 {
                        continue;
                    }
                    let yaw = s.yaw + if ux != 0.0 { std::f32::consts::FRAC_PI_2 } else { 0.0 };
                    let id = stores(self.cover, tan, h / 0.4);
                    kit.push((if half < 3.0 && id.starts_with("env:box") { "env:drums" } else { id }, [x, z, yaw]));
                }
            }
        }
        // One gate: where the way out crosses the yard's edge for the last time.
        let mut gate = None;
        for (n, r) in self.ways().enumerate() {
            let mut run = 0.0;
            let mut next = 9.0;
            let mut was = f32::MAX;
            for p in r.windows(2) {
                let len = (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
                let (ux, uz) = ((p[1][0] - p[0][0]) / len.max(1e-3), (p[1][1] - p[0][1]) / len.max(1e-3));
                let steps = len.ceil() as i32;
                // Lamps line the straight stretches, square to the buildings.
                let along = (ux * self.trig.1 - uz * self.trig.0).abs();
                let square = len > 7.0 && (along < 0.12 || along > 0.993);
                for k in 0..steps {
                    let t = k as f32 / steps as f32 * len;
                    let (x, z) = (p[0][0] + ux * t, p[0][1] + uz * t);
                    let e = self.edge(x, z);
                    if self.owner < OIL && n == self.roads.len() && was != f32::MAX && was > -1.0 && e <= -1.0 && walls(x, z) < -4.5 {
                        gate = Some([x, z, ux.atan2(uz)]);
                    }
                    was = e;
                    if run + t >= next && square && t > 2.0 && t < len - 2.0 {
                        let side = if n % 2 == 0 { 1.0 } else { -1.0 };
                        let (mx, mz) = (x + uz * (HALF + 0.9) * side, z - ux * (HALF + 0.9) * side);
                        if e > 0.5 && walls(mx, mz) < -0.7 && road(mx, mz) > HALF + 0.5 && kit.iter().all(|k| (k.1[0] - mx).hypot(k.1[1] - mz) > 1.8) {
                            kit.push(("env:mast", [mx, mz, (-uz * side).atan2(ux * side)]));
                            next = run + t + 24.0;
                        }
                    }
                }
                run += len;
            }
        }
        if let Some(g) = gate {
            let clear = |k: &[f32; 3]| (k[0] - g[0]).hypot(k[1] - g[1]) > 5.5;
            kit.retain(|(_, k)| clear(k));
            // Blocks end to end from the gate along the edge of the yard.
            let (sn, c) = g[2].sin_cos();
            for side in [-1.0f32, 1.0] {
                for k in 0..3 {
                    let out = side * (6.9 + 2.5 * k as f32);
                    let (x, z) = (g[0] + c * out, g[1] - sn * out);
                    if self.edge(x, z).abs() > 4.0 || walls(x, z) > -1.6 || road(x, z) < HALF + 1.4 || w.above(x, z) < 0.5 || (w.above(x, z) - w.above(g[0], g[1])).abs() > 0.7 {
                        break;
                    }
                    kit.push(("env:barrier", [x, z, g[2]]));
                }
            }
            kit.push((if tan { "env:gate_tan" } else if matches!(self.cover, Cover::Concrete | Cover::Pale | Cover::Brick) { "env:gate" } else { "env:gate_east" }, g));
        }
        self.kit = kit;
    }

    fn local(&self, x: f32, z: f32) -> (f32, f32) {
        let (dx, dz) = (x - self.at.0, z - self.at.1);
        (dx * self.trig.1 - dz * self.trig.0, dx * self.trig.0 + dz * self.trig.1)
    }

    /// Metres in from the edge of the yard, negative outside.
    fn edge(&self, x: f32, z: f32) -> f32 {
        let (lx, lz) = self.local(x, z);
        let (u, v) = (lx - self.lo.0 as f32 - 0.5, lz - self.lo.1 as f32 - 0.5);
        let (iu, iv) = (u.floor(), v.floor());
        if iu < 0.0 || iv < 0.0 || iu as usize + 1 >= self.size.0 || iv as usize + 1 >= self.size.1 {
            return -99.0;
        }
        let (fu, fv) = (u - iu, v - iv);
        let i = iv as usize * self.size.0 + iu as usize;
        let f = &self.field;
        let top = f[i] + (f[i + 1] - f[i]) * fu;
        let low = f[i + self.size.0] + (f[i + self.size.0 + 1] - f[i + self.size.0]) * fu;
        top + (low - top) * fv
    }

    /// Every finished building's apron, the gaps between neighbours closed
    /// over, trees and water left out.
    fn lay_yard(&mut self, w: &World) {
        let pad = CLOSE + FADE as i32 + 3;
        let (mut lo, mut hi) = ((i32::MAX, i32::MAX), (i32::MIN, i32::MIN));
        let sites: Vec<Site> = self.sites.iter().filter(|s| s.done).copied().collect();
        for s in &sites {
            let (x, z) = self.local(s.x, s.z);
            let r = s.hx.max(s.hz) * std::f32::consts::SQRT_2 + APRON;
            lo = (lo.0.min((x - r) as i32 - pad), lo.1.min((z - r) as i32 - pad));
            hi = (hi.0.max((x + r) as i32 + pad), hi.1.max((z + r) as i32 + pad));
        }
        let (nx, nz) = ((hi.0 - lo.0) as usize, (hi.1 - lo.1) as usize);
        self.lo = lo;
        self.size = (nx, nz);
        let (sn, c) = self.trig;
        let world = |i: usize, j: usize| {
            let (lx, lz) = (lo.0 as f32 + i as f32 + 0.5, lo.1 as f32 + j as f32 + 0.5);
            (self.at.0 + lx * c + lz * sn, self.at.1 - lx * sn + lz * c)
        };
        let mut m = vec![false; nx * nz];
        for j in 0..nz {
            for i in 0..nx {
                let (x, z) = world(i, j);
                m[j * nx + i] = sites.iter().any(|s| s.inside(x, z, APRON) > 0.0);
            }
        }
        // Grown and shrunk again by the same box, which keeps the corners square.
        let sweep = |m: &[bool], want: bool| -> Vec<bool> {
            let pass = |m: &[bool], along: bool| -> Vec<bool> {
                let mut out = vec![!want; m.len()];
                for j in 0..nz as i32 {
                    for i in 0..nx as i32 {
                        let hit = (-CLOSE..=CLOSE).any(|k| {
                            let (a, b) = if along { (i + k, j) } else { (i, j + k) };
                            a >= 0 && b >= 0 && a < nx as i32 && b < nz as i32 && m[b as usize * nx + a as usize] == want
                        });
                        if hit {
                            out[j as usize * nx + i as usize] = want;
                        }
                    }
                }
                out
            };
            pass(&pass(m, true), false)
        };
        let grown = sweep(&m, true);
        let mut m = sweep(&grown, false);
        for j in 0..nz {
            for i in 0..nx {
                let (x, z) = world(i, j);
                if w.above(x, z) < 0.45 {
                    m[j * nx + i] = false;
                }
            }
        }
        // Green shut in by paving, unless it is big enough to be a lawn.
        let mut seen = m.clone();
        for from in 0..m.len() {
            if seen[from] {
                continue;
            }
            seen[from] = true;
            let (mut patch, mut k, mut open) = (vec![from], 0, false);
            while let Some(&c) = patch.get(k) {
                k += 1;
                let (i, j) = (c % nx, c / nx);
                open |= i == 0 || j == 0 || i + 1 == nx || j + 1 == nz;
                for n in [(i > 0).then(|| c - 1), (i + 1 < nx).then_some(c + 1), (j > 0).then(|| c - nx), (j + 1 < nz).then_some(c + nx)].into_iter().flatten() {
                    if !seen[n] {
                        seen[n] = true;
                        patch.push(n);
                    }
                }
            }
            let wet = || patch.iter().any(|&c| {
                let (x, z) = world(c % nx, c / nx);
                w.above(x, z) < 0.45
            });
            if !open && patch.len() < PATCH && !wet() {
                patch.iter().for_each(|&c| m[c] = true);
            }
        }
        // A tree well inside keeps a round bed.
        let paved = m.clone();
        for (_, t) in &w.trees {
            let (lx, lz) = self.local(t.x, t.z);
            let (i, j) = ((lx.floor() as i32) - lo.0, (lz.floor() as i32) - lo.1);
            if i < 4 || j < 4 || i >= nx as i32 - 4 || j >= nz as i32 - 4 || sites.iter().any(|s| s.inside(t.x, t.z, 1.0) > 0.0) {
                continue;
            }
            let near = |r: i32| (-r..=r).flat_map(move |a| (-r..=r).map(move |b| (j + b) as usize * nx + (i + a) as usize));
            if near(4).all(|c| paved[c]) {
                near(1).for_each(|c| m[c] = false);
            }
        }
        // Distance to the other side of the edge, from both sides.
        let far = |want: bool| -> Vec<f32> {
            let mut d: Vec<f32> = m.iter().map(|&v| if v == want { 0.0 } else { 99.0 }).collect();
            for (rows, sign) in [(false, -1i32), (true, 1i32)] {
                for a in 0..nz as i32 {
                    let j = if rows { nz as i32 - 1 - a } else { a };
                    for e in 0..nx as i32 {
                        let i = if rows { nx as i32 - 1 - e } else { e };
                        let mut v = d[(j as usize) * nx + i as usize];
                        for (di, dj, k) in [(sign, 0, 1.0), (0, sign, 1.0), (sign, sign, 1.414), (-sign, sign, 1.414)] {
                            let (p, q) = (i + di, j + dj);
                            if p >= 0 && q >= 0 && p < nx as i32 && q < nz as i32 {
                                v = v.min(d[q as usize * nx + p as usize] + k);
                            }
                        }
                        d[(j as usize) * nx + i as usize] = v;
                    }
                }
            }
            d
        };
        let (out, inn) = (far(true), far(false));
        let mut f: Vec<f32> = m.iter().zip(out.iter().zip(&inn)).map(|(&v, (o, i))| if v { i - 0.5 } else { 0.5 - o }).collect();
        // Eased, so an edge at a slant runs even and corners are round.
        for step in [1, nx, 1, nx] {
            let was = f.clone();
            for k in step..f.len() - step {
                f[k] = was[k] * 0.5 + (was[k - step] + was[k + step]) * 0.25;
            }
        }
        self.field = f;
    }

    /// Inside the yard a texel holds metres in from the nearest street's edge,
    /// the way the bays run, metres in from the yard's own edge, and what it
    /// is laid with; outside, a road like any other of the map's.
    fn paint(&self, px: &mut [[u16; 4]], yards: &mut [[u16; 4]], size: usize, ld: f32, ts: f32, r: Rect, w: &World) {
        let wide = r.x1 - r.x0;
        let cell = |v: f32| ((v + ld) / ts).clamp(0.0, size as f32 - 1.0) as usize;
        let at = |i: usize| (i as f32 + 0.5) * ts - ld;
        let dirt = self.dirt || self.cover.loose();
        // Out in the open a drive is painted as part of the yard, so the two run
        // into each other without a seam; a dirt one is a track like any other.
        let half = if dirt { 1.9 } else { HALF };
        // The map's own track at a texel: asphalt worn right down counts as one.
        let track = |t: [u16; 4]| {
            let [lat, gone, was, kind] = t.map(unhalf);
            if kind < 0.0 { was } else if gone < -0.85 { 1.9 - lat.abs() } else { -9.0 }
        };
        // A dirt one goes by itself only as far as the first road or track it
        // meets, and wears away if there is none. The rest is on that road.
        let mut own: Vec<Vec<[f32; 2]>> = Vec::new();
        let (mut on, mut loose): (Vec<[[f32; 2]; 2]>, Vec<[f32; 2]>) = (Vec::new(), Vec::new());
        for r in self.ways().filter(|r| dirt && r.len() > 1) {
            let mut met = false;
            let mut mine = vec![r[0]];
            for s in r.windows(2) {
                let n = (s[1][0] - s[0][0]).hypot(s[1][1] - s[0][1]).ceil().max(1.0);
                let mut from = s[0];
                for i in 1..=n as i32 {
                    let k = i as f32 / n;
                    let p = [s[0][0] + (s[1][0] - s[0][0]) * k, s[0][1] + (s[1][1] - s[0][1]) * k];
                    if !met {
                        mine.push(p);
                        let t = px[cell(p[1]) * size + cell(p[0])];
                        // A track worn away to nothing is no road to join.
                        let kind = unhalf(t[3]);
                        met = self.edge(p[0], p[1]) < 0.0 && !(-0.3..0.0).contains(&kind) && track(t).max(if kind < 0.0 { -9.0 } else { unhalf(t[2]) }) > 0.4;
                    } else {
                        on.push([from, p]);
                    }
                    from = p;
                }
            }
            if !met {
                loose.extend(r.last());
            }
            own.push(mine);
        }
        // Metres in from the edge of the nearest of these ways, and which side of it.
        let lay = |ways: &mut dyn Iterator<Item = &Vec<[f32; 2]>>, wider: &[Vec<f32>]| {
            let mut way = vec![[-9.0f32, 0.0]; wide * (r.z1 - r.z0)];
            let mut dirs = vec![[0.0f32; 4]; way.len()];
            for (n, pts) in ways.enumerate() {
                let mut one = vec![[-9.0f32, 0.0, 0.0, 0.0, 0.0, 0.0]; way.len()];
                let more = |run: f32| {
                    let Some(w) = wider.get(n).filter(|w| !w.is_empty()) else { return 0.0 };
                    let (i, t) = ((run / 4.0) as usize, (run / 4.0).fract());
                    let k = |i: usize| w[i.min(w.len() - 1)];
                    k(i) + (k(i + 1) - k(i)) * t
                };
                let mut run = 0.0;
                for s in pts.windows(2) {
                    let ([ax, az], [bx, bz]) = (s[0], s[1]);
                    let (dx, dz) = (bx - ax, bz - az);
                    let len = dx.hypot(dz);
                    if len < 1e-3 {
                        continue;
                    }
                    let pad = half + 1.5 + FADE;
                    for iz in cell(az.min(bz) - pad).max(r.z0)..=cell(az.max(bz) + pad).min(r.z1 - 1) {
                        for ix in cell(ax.min(bx) - pad).max(r.x0)..=cell(ax.max(bx) + pad).min(r.x1 - 1) {
                            let (x, z) = (at(ix), at(iz));
                            let t = (((x - ax) * dx + (z - az) * dz) / (len * len)).clamp(0.0, 1.0);
                            let (ox, oz) = (x - ax - dx * t, z - az - dz * t);
                            // Where it ends it narrows to the width of a track.
                            let out = if dirt { 0.0 } else { self.ends.iter().map(|p| 1.0 - (x - p[0]).hypot(z - p[1]) / 6.0).fold(0.0, f32::max) };
                            let off = ox.hypot(oz);
                            let e = half + more(run + t * len) - off - out * out * 1.2;
                            let k = &mut one[(iz - r.z0) * wide + ix - r.x0];
                            if e > k[0] {
                                *k = [e, if dx * oz - dz * ox < 0.0 { -1.0 } else { 1.0 }, dx / len, dz / len, ox / off.max(0.01), oz / off.max(0.01)];
                            }
                        }
                    }
                    run += len;
                }
                for ((k, d), o) in way.iter_mut().zip(&mut dirs).zip(one) {
                    // Streets that meet at an angle have their inner corner rounded.
                    let m = if wider.is_empty() { 0.0 } else { (2.6 - (k[0] - o[0]).abs()).max(0.0) / 2.6 };
                    let round = m * m * 1.1 * (1.0 - (d[0] * o[2] + d[1] * o[3]).abs()) * (1.0 - d[2] * o[4] - d[3] * o[5]).min(1.0);
                    if o[0] > k[0] {
                        (*k, *d) = ([o[0], o[1]], [o[2], o[3], o[4], o[5]]);
                    }
                    k[0] += round;
                }
            }
            way
        };
        // A drive that would only end on its own forecourt is left out: the slab runs up to the gate.
        let near = |p: &[f32; 2], r: &[[f32; 2]]| r.windows(2).any(|s| seg(p[0], p[1], s[0], s[1]) < 2.5);
        let (shown, wider): (Vec<_>, Vec<_>) = self.ways().cloned().zip(self.wider.iter().cloned()).enumerate().filter(|(n, (r, _))| {
            r.last().is_none_or(|p| !self.ends.contains(p))
                || r.iter().any(|p| self.edge(p[0], p[1]) < -4.5)
                || self.ways().enumerate().any(|(i, o)| i != *n && o.last().is_some_and(|p| near(p, r)))
        }).map(|(_, o)| o).unzip();
        let way = if dirt { lay(&mut own.iter(), &[]) } else { lay(&mut shown.iter(), &wider) };
        // What is paved between yards of earth runs the whole way.
        let paved = (dirt && !self.dirt).then(|| lay(&mut self.ways(), &self.wider));
        let laid = match self.cover {
            Cover::Concrete => 3.0,
            Cover::Slabs => 4.0,
            Cover::Earth => 5.0,
            Cover::Brick => 1.0,
            Cover::Pale => 2.0,
            Cover::Cinder => 6.0,
        };
        let turn = half_float(self.trig.0.atan2(self.trig.1));
        // A drive that would end right in front of its own yard stops on the forecourt.
        let (court, ends): (Vec<[f32; 2]>, Vec<[f32; 2]>) = self.ends.iter().partition(|p| self.edge(p[0], p[1]) > -4.5);
        for iz in r.z0..r.z1 {
            for ix in r.x0..r.x1 {
                let (x, z) = (at(ix), at(iz));
                if x.abs() > w.half || z.abs() > w.half {
                    continue;
                }
                let e = self.edge(x, z);
                let [mut street, side] = way[(iz - r.z0) * wide + ix - r.x0];
                if !dirt {
                    // Short of the slab's edge and with its corners taken off.
                    let near = court.iter().map(|p| ease(12.0, 9.0, (x - p[0]).hypot(z - p[1]))).fold(0.0, f32::max);
                    let (a, b) = (street, e - 0.9);
                    let m = (2.8 - (a - b).abs()).max(0.0) / 2.8;
                    street += (a.min(b) - m * m * 0.7 - a) * near;
                }
                // A good way past what shows, so that nothing it is mixed with does.
                let whole = if dirt { e } else { e.max(street) };
                let y = &mut yards[iz * size + ix];
                // Streets run on from one yard into the next; out of a yard of
                // earth they wear away and leave the ruts.
                let tar = paved.as_ref().map_or(street, |p| p[(iz - r.z0) * wide + ix - r.x0][0] - 1.2 * ease(0.0, -7.0, e) - 7.0 * ease(-5.5, -7.2, e));
                if !self.dirt && (whole > -FADE - 3.0 || paved.is_some()) && tar > unhalf(y[0]) {
                    y[0] = half_float(tar);
                }
                if whole > -FADE - 3.0 {
                    if whole > unhalf(y[2]) {
                        // The last metres of a street wear away: up to 0.4 more says how far.
                        let gone = if let Some(p) = &paved {
                            // First at the sides, so the end comes out round.
                            let s = p[(iz - r.z0) * wide + ix - r.x0][0];
                            ease(1.0, -6.0, e + (s - 1.2).clamp(-1.4, 1.4) * 0.8) * ease(-4.0, -0.5, s)
                        } else if dirt { 0.0 } else { ease(0.0, -1.2, e) * ends.iter().map(|p| ease(9.0, 0.5, (x - p[0]).hypot(z - p[1]))).fold(0.0, f32::max) };
                        (y[1], y[2], y[3]) = (turn, half_float(whole), half_float(laid + 0.4 * gone));
                    }
                }
                // A dirt drive is a track like the map's own, and stops short of
                // asphalt.
                if !dirt {
                    continue;
                }
                let t = &mut px[iz * size + ix];
                let [lat, gone, was, kind] = t.map(unhalf);
                let map = track(*t);
                // Asphalt on its way out keeps its own numbers and gets the
                // ruts on top, so the one runs out into the other.
                if kind >= 0.0 && gone < -0.35 && was > -FADE {
                    let far = on.iter().map(|s| seg(x, z, s[0], s[1])).fold(half - street, f32::min);
                    t[3] = half_float(-0.95 * ease(6.0, 4.0, far) * ease(-0.35, -0.85, gone));
                    if map >= street || gone > -0.7 {
                        continue;
                    }
                }
                let far = if map > street.max(-FADE) { on.iter().map(|s| seg(x, z, s[0], s[1])).fold(half - street, f32::min) } else { 99.0 };
                if far < 6.0 {
                    *t = [lat, -1.0, map, -(0.95 * ease(6.0, 4.0, far)).max(-kind).max(0.001)].map(half_float);
                } else if street > e && street > -FADE {
                    let left = loose.iter().map(|p| (x - p[0]).hypot(z - p[1])).fold(99.0, f32::min);
                    let shy = if kind < 0.0 { 1.0 } else { ease(-2.2, -3.8, was).max(ease(-0.7, -1.0, gone)) };
                    // Nothing off its edge, or the change of side past its end shows as a line.
                    let k = 0.95 * ease(0.0, 11.0, left) * shy * ease(-1.9, -0.8, street);
                    if k > 0.001 {
                        // Level with the asphalt where they meet, or a sliver of it shows between.
                        let level = if kind < 0.0 { street } else { was + (street - was) * shy };
                        *t = [(half - street) * side, -1.0, level, -k].map(half_float);
                    }
                }
            }
        }
    }
}
