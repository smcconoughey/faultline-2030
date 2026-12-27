//! Render assets exported from the browser game by
//! `tools/export-rust-assets.mjs`: every procedural model, the per-map
//! world (heights, terrain splat, scenery, biome) and the painted textures.
use flate2::read::GzDecoder;
use glam::Vec3;
use serde_json::Value;
use std::collections::HashMap;
use std::io::Read;
use std::sync::{Arc, Mutex, OnceLock};

use crate::art::embedded;

static MODELS_GZ: &[u8] = include_bytes!("../assets/models.bin.gz");
pub static SKIN_GZ: &[u8] = include_bytes!("../assets/tex/skin.rgba.gz");
pub static LEAF_GZ: &[u8] = include_bytes!("../assets/tex/leaf.rgba.gz");
pub static SURF_A_GZ: &[u8] = include_bytes!("../assets/tex/surf_a.rgba.gz");
pub static GRIME_GZ: &[u8] = include_bytes!("../assets/tex/grime.rgba.gz");
pub static SURF_N_GZ: &[u8] = include_bytes!("../assets/tex/surf_n.rgba.gz");

/// Per-surface triplanar scale (`SURF_SCALE` in surfaces.js).
pub const SURF_SCALE: [f32; 12] = [0.26, 0.42, 0.2, 0.3, 0.36, 0.42, 0.2, 0.17, 0.33, 0.25, 0.5, 0.38];

fn gunzip(b: &[u8]) -> Vec<u8> {
    // The stream ends with its unpacked size.
    let size = b.last_chunk().map_or(0, |n| u32::from_le_bytes(*n));
    let mut out = Vec::with_capacity(size as usize);
    GzDecoder::new(b).read_to_end(&mut out).expect("embedded asset is valid gzip");
    out
}

struct Rd<'a> {
    b: &'a [u8],
    at: usize,
}
impl<'a> Rd<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        let s = &self.b[self.at..self.at + n];
        self.at += n;
        s
    }
    fn u8(&mut self) -> u8 {
        self.take(1)[0]
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.take(2).try_into().unwrap())
    }
    fn i16(&mut self) -> i16 {
        i16::from_le_bytes(self.take(2).try_into().unwrap())
    }
    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.take(4).try_into().unwrap())
    }
    fn f32(&mut self) -> f32 {
        f32::from_le_bytes(self.take(4).try_into().unwrap())
    }
    fn varint(&mut self) -> u32 {
        let (mut v, mut k) = (0, 0);
        loop {
            let b = self.u8();
            v |= u32::from(b & 127) << k;
            if b < 128 {
                return v;
            }
            k += 7;
        }
    }
    /// Indices stored as the distance back from the next unseen vertex
    /// (`packIdx` in tools/lods.js).
    fn indices(&mut self, n: usize, out: &mut Vec<u32>, map: impl Fn(u32) -> u32) {
        let mut next = 0;
        out.extend((0..n).map(|_| {
            let d = self.varint();
            let i = next - d;
            next += u32::from(d == 0);
            map(i)
        }));
    }
    fn str(&mut self) -> String {
        let n = self.u32() as usize;
        String::from_utf8_lossy(self.take(n)).into_owned()
    }
}

/// Vertex of a model while it is put together; the card gets a [`Packed`].
#[derive(Clone, Copy)]
pub struct ModelVertex {
    pub pos: [f32; 3],
    /// snorm8 normal, w unused.
    pub nrm: [i8; 4],
    /// sRGB albedo, roughness.
    pub col: [u8; 4],
    /// team mask, camo mask, metalness, emissive (sway on foliage).
    pub mat: [u8; 4],
    pub uv: [u16; 2],
    /// 0 plain, 1 skin atlas, 2 leaf card, 3+s building surface s. The rest,
    /// `nrm`'s fourth and, on 0 and surfaces, `uv` say where on its panel this
    /// corner lies (see `wear`).
    pub kind: [u8; 4],
}

/// The same in 24 bytes: `open` in shader.wgsl and [`Packed::open`] undo it.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Packed {
    /// Position as a share of the fourth, which is a share of `REACH` metres.
    pos: [i16; 4],
    col: [u8; 4],
    uv: [u16; 2],
    /// Normal (10 + 10, folded out of an octahedron), emissive 8, team 1,
    /// camo 3; then kind 5 + 1 + 7 + 8, the normal's fourth 6, metalness 5.
    bits: [u32; 2],
}
const REACH: f32 = 512.0;
/// The camo masks there are.
const CAMO: [u8; 8] = [0, 64, 96, 128, 178, 217, 236, 255];

impl ModelVertex {
    fn pack(&self, share: i16) -> Packed {
        let k = f32::from(share) / 32767.0 * REACH;
        let q = |v: f32| (v / k * 32767.0).round().clamp(-32767.0, 32767.0) as i16;
        let n = Vec3::new(f32::from(self.nrm[0]), f32::from(self.nrm[1]), f32::from(self.nrm[2]));
        let n = n / (n.x.abs() + n.y.abs() + n.z.abs()).max(1.0);
        let one = |v: f32| if v < 0.0 { -1.0 } else { 1.0 };
        let (x, y) = if n.z < 0.0 { ((1.0 - n.y.abs()) * one(n.x), (1.0 - n.x.abs()) * one(n.y)) } else { (n.x, n.y) };
        let ten = |v: f32| ((v * 511.0).round() as i32 & 1023) as u32;
        let camo = (0..8).min_by_key(|&i| CAMO[i].abs_diff(self.mat[1])).unwrap_or(0) as u32;
        let [k0, k1, k2, k3] = self.kind.map(u32::from);
        // An animal's (beasts.rs): two joints; normal 8 + 8, then kind, chain
        // and what it needs to be there in 9, how far along the chain 7.
        if self.nrm[3] < 0 {
            let eight = |v: f32| ((v * 127.0).round() as i32 & 255) as u32;
            let only = 8 - self.kind[3].leading_zeros();
            return Packed { pos: [q(self.pos[0]), q(self.pos[1]), q(self.pos[2]), share], col: self.col, uv: self.uv, bits: [u32::from_le_bytes(self.mat), eight(x) | eight(y) << 8 | (k0 + 5 * (only + 8 * k1)) << 16 | k2.min(127) << 25] };
        }
        Packed {
            pos: [q(self.pos[0]), q(self.pos[1]), q(self.pos[2]), share],
            col: self.col,
            uv: self.uv,
            bits: [
                ten(x) | ten(y) << 10 | u32::from(self.mat[3]) << 20 | u32::from(self.mat[0] > 127) << 28 | camo << 29,
                k0.min(31) | k1.min(1) << 5 | k2.min(127) << 6 | k3 << 13 | (self.nrm[3].clamp(0, 63) as u32) << 21 | (u32::from(self.mat[2]) * 31 + 127) / 255 << 27,
            ],
        }
    }
}

/// What code that measures a model wants of a corner.
#[derive(Clone, Copy)]
pub struct Corner {
    pub pos: Vec3,
    pub col: [u8; 4],
    pub glow: u8,
    pub kind: u8,
}
impl Packed {
    fn open(&self) -> Corner {
        let k = f32::from(self.pos[3]) / 32767.0 * REACH / 32767.0;
        let [x, y, z, _] = self.pos.map(f32::from);
        Corner { pos: Vec3::new(x, y, z) * k, col: self.col, glow: (self.bits[0] >> 20) as u8, kind: (self.bits[1] & 31) as u8 }
    }
}

/// The triangles of a pack of models as the card takes them. An index is
/// counted from its part's first vertex, so two bytes nearly always do.
pub struct Geo {
    pub v: Vec<Packed>,
    /// Four bytes each if `wide`.
    pub i: Vec<u16>,
    pub wide: bool,
}
impl Geo {
    fn new(m: &Models) -> Self {
        let mut from: Vec<usize> = m.flat.iter().map(|f| f.2 as usize).collect();
        from.sort_unstable();
        from.dedup();
        from.push(m.vertices.len());
        let wide = m.indices.iter().any(|&i| i > 0xffff);
        let v = from.windows(2).flat_map(|w| {
            let part = &m.vertices[w[0]..w[1]];
            let far = part.iter().flat_map(|v| v.pos).fold(0.0f32, |a, b| a.max(b.abs()));
            let share = (far / REACH * 32767.0).ceil().clamp(1.0, 32767.0) as i16;
            part.iter().map(move |v| v.pack(share))
        });
        let i = if wide { bytemuck::cast_slice(&m.indices).to_vec() } else { m.indices.iter().map(|&i| i as u16).collect() };
        Self { v: v.collect(), i, wide }
    }
    pub fn indices(&self) -> usize {
        self.i.len() / if self.wide { 2 } else { 1 }
    }
    fn index(&self, k: usize) -> usize {
        if self.wide { usize::from(self.i[k * 2]) | usize::from(self.i[k * 2 + 1]) << 16 } else { usize::from(self.i[k]) }
    }
}

enum Src {
    Pack(&'static [u8], usize, usize),
    /// Made here when a map wants it.
    Later(fn() -> (Vec<ModelVertex>, Vec<u32>)),
    /// Made here at the start, and kept.
    Made,
}

/// A gzip stream of the pack, or everything made here: loaded as one.
pub struct Unit {
    src: Src,
    geo: Mutex<Option<Arc<Geo>>>,
    /// Vertices and indices, known without unpacking it.
    pub size: (usize, usize),
    pub wide: bool,
}
impl Unit {
    /// Made here rather than unpacked.
    pub fn made(&self) -> bool {
        matches!(self.src, Src::Made)
    }
}

pub struct Part {
    pub name: String,
    pub pivot: Vec3,
    pub parent: Option<usize>,
    pub first: u32,
    pub count: u32,
    pub base: i32,
}

pub struct Model {
    pub parts: Vec<Part>,
    /// Index of the first part in `Models::flat`.
    pub first: u32,
    pub meta: Value,
    /// Highest point, for health bars and picking.
    pub top: f32,
    /// Horizontal radius.
    pub radius: f32,
    /// Its body from above, without turret or gun: half width, back, front.
    pub foot: [f32; 3],
    /// Half sizes of the slab a building is set on, zero without one.
    pub slab: [f32; 2],
}
impl Model {
    pub fn part(&self, name: &str) -> Option<usize> {
        self.parts.iter().position(|p| p.name == name)
    }
}

pub struct Models {
    /// Only while they are being made: then they are in `units`.
    pub vertices: Vec<ModelVertex>,
    pub indices: Vec<u32>,
    pub units: Vec<Unit>,
    /// The unit each part of `flat` is in.
    pub home: Vec<u16>,
    pub list: Vec<Model>,
    pub by_id: HashMap<String, usize>,
    /// Every part of every model: (first index, index count, base vertex)
    /// in its unit.
    pub flat: Vec<(u32, u32, i32)>,
    /// Its two simplified levels: (first index, index count) into the same
    /// vertices.
    pub lods: Vec<[(u32, u32); 2]>,
    /// How far, metres, each level is off the full model.
    pub errs: Vec<[f32; 2]>,
    /// Trees as they are drawn from far above, near and far: (first index,
    /// index count, base vertex).
    pub crowns: HashMap<u32, [(u32, u32, i32); 3]>,
    /// A sphere round each part.
    pub balls: Vec<(Vec3, f32)>,
    /// Figures split at the joints, and which one starts at each part.
    pub figures: Vec<Figure>,
    pub figure_at: Vec<Option<u16>>,
    /// The parts that turn as rotors or propellers.
    pub rotors: HashMap<u32, crate::rotor::Rotor>,
    /// Of a tree's levels, how many indices at the end are backs of leaves.
    pub backs: HashMap<u32, [u32; 3]>,
}

/// A person in several parts, with stand-ins for some of them joined up in
/// the pose as modelled: for anyone small on screen who is close to it.
pub struct Figure {
    pub parts: usize,
    /// Widest join first.
    pub joins: Vec<Join>,
}
pub struct Join {
    /// Entry in `Models::flat`, drawn with the transform of the first member.
    pub part: u32,
    /// Its parts, counted from the figure's first, and where each sits from
    /// the first member.
    pub members: Vec<(usize, Vec3)>,
}
impl Models {
    /// Index range and base vertex of a part at a level of detail (0 full).
    pub fn mesh(&self, part: u32, level: u8) -> (u32, u32, i32) {
        let (first, count, base) = self.flat[part as usize];
        match level {
            0 => (first, count, base),
            l => {
                let (first, count) = self.lods[part as usize][l as usize - 1];
                (first, count, base)
            }
        }
    }
    /// The triangles of a unit, unpacked now if nobody has yet.
    pub fn geo(&self, unit: u16) -> Arc<Geo> {
        let u = &self.units[unit as usize];
        let mut g = u.geo.lock().unwrap_or_else(|e| e.into_inner());
        g.get_or_insert_with(|| {
            Arc::new(match u.src {
                Src::Pack(b, nv, ni) => Geo::new(&stream(b, nv, ni)),
                Src::Later(make) => {
                    let t0 = std::time::Instant::now();
                    let (vertices, indices) = make();
                    debug_assert_eq!((vertices.len(), indices.len()), u.size);
                    if crate::meter::on() {
                        eprintln!("made for this map: {} vertices of {}, {} indices of {}, {:.0} ms", vertices.len(), u.size.0, indices.len(), u.size.1, t0.elapsed().as_secs_f32() * 1000.0);
                    }
                    let flat = self.flat.iter().zip(&self.home).filter(|(_, &h)| h == unit).map(|(f, _)| *f).collect();
                    Geo::new(&Models { flat, vertices, indices, ..Models::sized(0, 0) })
                }
                Src::Made => unreachable!("made here, kept"),
            })
        })
        .clone()
    }
    /// Have these in memory, unpacked side by side, and let go of the rest.
    pub fn keep(&self, units: &[u16]) {
        for (k, u) in self.units.iter().enumerate().filter(|(_, u)| !u.made()) {
            if !units.contains(&(k as u16)) {
                *u.geo.lock().unwrap_or_else(|e| e.into_inner()) = None;
            }
        }
        side_by_side(units.len(), |k| drop(self.geo(units[k])));
    }
    /// Let go of what lies on the card now. Whoever measures a model later has
    /// it unpacked again.
    pub fn forget(&self) {
        for u in self.units.iter().filter(|u| !u.made()) {
            *u.geo.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
    }
    /// The unit a model is in.
    pub fn unit(&self, model: usize) -> u16 {
        self.home[self.list[model].first as usize]
    }
    /// Triangles of part `k` of a model, for measuring it.
    pub fn tris(&self, m: &Model, k: usize) -> Vec<[Corner; 3]> {
        let part = m.first as usize + k;
        let ((first, count, base), geo) = (self.flat[part], self.geo(self.home[part]));
        let at = |i: usize| geo.v[base as usize + geo.index(i)].open();
        (first as usize..(first + count) as usize).step_by(3).map(|i| [at(i), at(i + 1), at(i + 2)]).collect()
    }
    fn sized(vertices: usize, indices: usize) -> Self {
        Self {
            vertices: Vec::with_capacity(vertices),
            indices: Vec::with_capacity(indices),
            units: Vec::new(),
            home: Vec::new(),
            list: Vec::new(),
            by_id: HashMap::new(),
            flat: Vec::new(),
            lods: Vec::new(),
            errs: Vec::new(),
            crowns: HashMap::new(),
            balls: Vec::new(),
            figures: Vec::new(),
            figure_at: Vec::new(),
            rotors: HashMap::new(),
            backs: HashMap::new(),
        }
    }
    /// Every tree with fewer and bigger leaf cards on plainer wood, three
    /// times: a wood seen from far above has thousands of them, each a few
    /// points high. The last is for dots and for shadows on a coarse map.
    fn crowns(&mut self) {
        let mut trees: Vec<u32> = self.by_id.iter().filter(|(id, _)| id.starts_with("tree:")).flat_map(|(_, &k)| (0..self.list[k].parts.len() as u32).map(move |p| (k, p))).map(|(k, p)| self.list[k].first + p).collect();
        trees.sort_unstable();
        for part in trees {
            let (from, n, base) = self.mesh(part, 2);
            let at = |i: u32| (base + i as i32) as usize;
            let (mut cards, mut wood): (Vec<Vec<u32>>, Vec<[u32; 3]>) = Default::default();
            for t in self.indices[from as usize..][..n as usize].chunks_exact(3) {
                if self.vertices[at(t[0])].kind[0] != 2 {
                    wood.push([t[0], t[1], t[2]]);
                } else if let Some(c) = cards.iter_mut().rev().find(|c| t.iter().any(|i| c.contains(i))) {
                    // The backs of leaves come after all fronts (`leaves`).
                    c.extend(t);
                } else {
                    cards.push(t.to_vec());
                }
            }
            if cards.len() < 20 {
                continue;
            }
            let made = [(90.0, 0.5, 1.7), (15.0, 1.3, 3.0), (6.0, 4.0, 4.6)].map(|(keep, cell, most)| {
                let (from, base) = (self.indices.len() as u32, self.vertices.len() as i32);
                let every = (cards.len() as f32 / keep).max(1.0);
                let grow = (every.sqrt() * 0.86).clamp(1.0, most);
                let mut k = 0.0;
                while (k as usize) < cards.len() {
                    let c = &cards[k as usize];
                    let mut own = c.clone();
                    own.sort_unstable();
                    own.dedup();
                    let mid = own.iter().map(|&i| Vec3::from(self.vertices[at(i)].pos)).sum::<Vec3>() / own.len() as f32;
                    let first = self.vertices.len() as i32 - base;
                    for &i in &own {
                        let mut v = self.vertices[at(i)];
                        v.pos = (mid + (Vec3::from(v.pos) - mid) * grow).into();
                        self.vertices.push(v);
                    }
                    self.indices.extend(c.iter().map(|i| first as u32 + own.binary_search(i).unwrap_or(0) as u32));
                    k += every;
                }
                // The wood's points run together, one to a cell.
                let mut cells: HashMap<[i32; 3], u32> = HashMap::new();
                for t in &wood {
                    let t = t.map(|i| {
                        let v = self.vertices[at(i)];
                        *cells.entry(v.pos.map(|p| (p / cell).round() as i32)).or_insert_with(|| {
                            self.vertices.push(v);
                            (self.vertices.len() as i32 - 1 - base) as u32
                        })
                    });
                    if t[0] != t[1] && t[1] != t[2] && t[0] != t[2] {
                        self.indices.extend(t);
                    }
                }
                (from, self.indices.len() as u32 - from, base)
            });
            self.crowns.insert(part, made);
        }
    }
    /// Join up the parts of every figure, from their smallest versions.
    fn join_figures(&mut self) {
        self.figure_at.resize(self.flat.len(), None);
        for k in 0..self.list.len() {
            let m = &self.list[k];
            if m.meta.get("rig").is_none() {
                continue;
            }
            // What a crew carries comes and goes: never joined.
            let whole: Vec<&str> = m.parts.iter().map(|p| p.name.as_str()).filter(|n| !matches!(*n, "gear" | "slung" | "finL" | "finR")).collect();
            let upper: Vec<&str> = whole.iter().copied().filter(|n| !n.starts_with("leg") && !n.starts_with("shin")).collect();
            let sets: Vec<Vec<(usize, Vec3)>> = [whole, upper, vec!["legL", "shinL"], vec!["legR", "shinR"]]
                .iter()
                .filter_map(|names| {
                    let at: Vec<usize> = names.iter().filter_map(|n| m.part(n)).collect();
                    let root = m.parts[*at.first()?].pivot;
                    (at.len() > 1).then(|| at.iter().map(|&i| (i, m.parts[i].pivot - root)).collect())
                })
                .collect();
            let (first, parts) = (m.first, m.parts.len());
            let joins = sets
                .into_iter()
                .map(|members| {
                    let (from, base) = (self.indices.len() as u32, self.vertices.len() as i32);
                    let mut new: HashMap<i32, u32> = HashMap::new();
                    for &(i, off) in &members {
                        let (at, n, b) = self.mesh(first + i as u32, 2);
                        for j in at..at + n {
                            let v = b + self.indices[j as usize] as i32;
                            let to = *new.entry(v).or_insert_with(|| {
                                let mut c = self.vertices[v as usize];
                                c.pos = (Vec3::from(c.pos) + off).into();
                                self.vertices.push(c);
                                (self.vertices.len() as i32 - 1 - base) as u32
                            });
                            self.indices.push(to);
                        }
                    }
                    let n = self.indices.len() as u32 - from;
                    self.flat.push((from, n, base));
                    self.lods.push([(from, n); 2]);
                    self.errs.push(self.errs[first as usize]);
                    Join { part: self.flat.len() as u32 - 1, members }
                })
                .collect();
            self.figure_at[first as usize] = Some(self.figures.len() as u16);
            self.figures.push(Figure { parts, joins });
        }
        self.figure_at.resize(self.flat.len(), None);
    }
    /// Take over what is known of the models of a stream; its triangles stay behind.
    fn append(&mut self, m: Models, unit: Unit) {
        let (p, n, f) = (self.flat.len() as u32, self.list.len(), self.figures.len() as u16);
        self.flat.extend(m.flat);
        self.lods.extend(m.lods);
        self.errs.extend(m.errs);
        self.balls.extend(m.balls);
        self.home.resize(self.flat.len(), self.units.len() as u16);
        self.units.push(unit);
        self.figure_at.extend(m.figure_at.iter().map(|k| k.map(|k| k + f)));
        self.figures.extend(m.figures.into_iter().map(|mut g| {
            g.joins.iter_mut().for_each(|j| j.part += p);
            g
        }));
        self.crowns.extend(m.crowns.into_iter().map(|(k, c)| (k + p, c)));
        self.rotors.extend(m.rotors.into_iter().map(|(k, r)| (k + p, r.after(p))));
        self.backs.extend(m.backs.into_iter().map(|(k, b)| (k + p, b)));
        self.by_id.extend(m.by_id.into_iter().map(|(k, at)| (k, at + n)));
        self.list.extend(m.list.into_iter().map(|mut m| {
            m.first += p;
            m
        }));
    }
    /// A model of one part whose triangles come later: its levels, how far off
    /// they are, and how far it reaches from the middle.
    pub fn known(&mut self, id: &str, [near, mid, far]: [(u32, u32); 3], base: i32, errs: [f32; 2], reach: f32) {
        self.by_id.insert(id.to_owned(), self.list.len());
        let part = Part { name: "body".into(), pivot: Vec3::ZERO, parent: None, first: near.0, count: near.1, base };
        self.list.push(Model { parts: vec![part], first: self.flat.len() as u32, meta: Value::Null, top: reach, foot: [0.0; 3], slab: [0.0; 2], radius: reach });
        self.flat.push((near.0, near.1, base));
        self.lods.push([mid, far]);
        self.errs.push(errs);
        self.balls.push((Vec3::ZERO, reach));
        self.figure_at.push(None);
    }
    /// Spheres of the parts that have none yet, and full models standing in
    /// for the levels of those made here rather than at export.
    fn balls(&mut self) {
        for (k, &(first, count, base)) in self.flat.iter().enumerate().skip(self.balls.len()) {
            if k >= self.lods.len() {
                self.lods.push([(first, count); 2]);
                self.errs.push([0.0; 2]);
            }
            let used = &self.indices[first as usize..(first + count) as usize];
            let Some(&end) = used.iter().max() else {
                self.balls.push((Vec3::ZERO, 0.0));
                continue;
            };
            let vs = &self.vertices[base as usize..][..=end as usize];
            let (lo, hi) = vs.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), v| (a.min(v.pos.into()), b.max(v.pos.into())));
            let c = (lo + hi) * 0.5;
            let r = vs.iter().map(|v| c.distance_squared(v.pos.into())).fold(0.0, f32::max).sqrt();
            self.balls.push((c, r));
        }
    }
    pub fn get(&self, id: &str) -> Option<usize> {
        self.by_id.get(id).copied().or_else(|| {
            // A house that isn't packed yet: one of its sisters.
            let (kind, _) = id.strip_prefix("civ:")?.split_once(|c: char| c.is_ascii_digit())?;
            (0..4).find_map(|k| self.by_id.get(&format!("civ:{kind}{k}:0")).copied())
        })
    }
}

/// The wood of a tree far off: the round cores that fill its crown get eight
/// sides, and with leaves in front (`crown`) the branches in it go.
fn wood(verts: &mut Vec<ModelVertex>, base: usize, idx: &[u32], crown: bool) -> Vec<u32> {
    let mut to: Vec<u32> = (0..=idx.iter().copied().max().unwrap_or(0)).collect();
    fn root(to: &mut [u32], mut i: u32) -> u32 {
        while to[i as usize] != i {
            to[i as usize] = to[to[i as usize] as usize];
            i = to[i as usize];
        }
        i
    }
    for t in idx.chunks_exact(3) {
        for k in [1, 2] {
            let (a, b) = (root(&mut to, t[0]), root(&mut to, t[k]));
            to[a as usize] = b;
        }
    }
    let mut pieces: std::collections::BTreeMap<u32, Vec<u32>> = Default::default();
    for t in idx.chunks_exact(3) {
        pieces.entry(root(&mut to, t[0])).or_default().extend(t);
    }
    let mut out = Vec::with_capacity(idx.len());
    for tris in pieces.into_values() {
        let mut own = tris.clone();
        own.sort_unstable();
        own.dedup();
        let at = |verts: &[ModelVertex], i: u32| Vec3::from(verts[base + i as usize].pos);
        if tris.len() != 60 || own.len() != 12 {
            if !crown || own.iter().any(|&i| verts[base + i as usize].pos[1] < 0.5) {
                out.extend(tris);
            }
            continue;
        }
        let mid = own.iter().map(|&i| at(verts, i)).sum::<Vec3>() / 12.0;
        let turned = (at(verts, tris[1]) - at(verts, tris[0])).cross(at(verts, tris[2]) - at(verts, tris[0])).dot(at(verts, tris[0]) - mid) < 0.0;
        let tip: Vec<u32> = (0..6)
            .map(|k| {
                let side = |i: &u32| (at(verts, *i) - mid)[k / 2] * if k % 2 == 0 { 1.0 } else { -1.0 };
                let i = *own.iter().max_by(|a, b| side(a).total_cmp(&side(b))).expect("twelve");
                let mut v = verts[base + i as usize];
                v.pos = (mid + (at(verts, i) - mid) * 1.12).to_array();
                verts.push(v);
                (verts.len() - 1 - base) as u32
            })
            .collect();
        for k in 0..8 {
            let (a, b, c) = (tip[k & 1], tip[2 + (k >> 1 & 1)], tip[4 + (k >> 2)]);
            out.extend(if (k.count_ones() % 2 == 1) != turned { [a, c, b] } else { [a, b, c] });
        }
    }
    out
}

/// The leaves of a tree at a level of detail, after the wood. Far off a crown
/// needs only a half, then a quarter of its cards, but larger ones; a frond
/// is a row of cards, and two, then four in a row become one. Returns how many
/// indices at the end are backs of cards, which a shadow can do without.
fn leaves(verts: &mut Vec<ModelVertex>, base: usize, idx: &mut Vec<u32>, level: usize) -> u32 {
    let (mut out, mut cards): (Vec<u32>, Vec<([u32; 4], bool)>) = (Vec::with_capacity(idx.len()), Vec::new());
    let mut tris = idx.chunks_exact(3).peekable();
    while let Some(t) = tris.next() {
        let second = tris.peek().filter(|n| n[0] == t[0] && n[1] == t[2]);
        let Some(&n) = second.filter(|_| verts[base + t[0] as usize].kind[0] == 2) else {
            out.extend(t);
            continue;
        };
        tris.next();
        cards.push(([t[0], t[1], t[2], n[2]], false));
        // Seen from behind as well: the same two the other way round.
        for back in [[t[0], t[2], t[1]], [t[0], n[2], t[2]]] {
            if tris.peek().is_some_and(|b| **b == back) {
                tris.next();
                cards.last_mut().expect("just pushed").1 = true;
            }
        }
    }
    let frond = cards.iter().all(|c| c.1);
    if level > 0 {
        out = wood(verts, base, &out, level == 2 && !frond);
    }
    if level > 0 && frond {
        let near = |verts: &[ModelVertex], a: u32, b: u32| Vec3::from(verts[base + a as usize].pos).distance_squared(verts[base + b as usize].pos.into()) < 1e-4;
        let mut gone = vec![false; cards.len()];
        for k in 0..cards.len() {
            for _ in 1..if gone[k] { 1 } else { 2 << (level - 1) } {
                let q = cards[k].0;
                let Some(j) = (k + 1..cards.len().min(k + 9)).find(|&j| !gone[j] && near(verts, q[1], cards[j].0[0]) && near(verts, q[2], cards[j].0[3])) else { break };
                (cards[k].0[1], cards[k].0[2], gone[j]) = (cards[j].0[1], cards[j].0[2], true);
            }
        }
        let mut gone = gone.into_iter();
        cards.retain(|_| !gone.next().unwrap_or(false));
    } else if level > 0 {
        let (of, grow) = [(2, 1.32), (4, 1.7)][level - 1];
        let mut nth = 0;
        cards.retain(|_| {
            nth += 1;
            nth % of == 0
        });
        for (q, _) in &mut cards {
            let mid = q.iter().map(|&i| Vec3::from(verts[base + i as usize].pos)).sum::<Vec3>() / 4.0;
            *q = q.map(|i| {
                let mut v = verts[base + i as usize];
                v.pos = (mid + (Vec3::from(v.pos) - mid) * grow).to_array();
                verts.push(v);
                (verts.len() - 1 - base) as u32
            });
        }
    }
    out.extend(cards.iter().flat_map(|(q, _)| [q[0], q[1], q[2], q[0], q[2], q[3]]));
    let front = out.len();
    out.extend(cards.iter().filter(|c| c.1).flat_map(|(q, _)| [q[0], q[2], q[1], q[0], q[3], q[2]]));
    *idx = out;
    (idx.len() - front) as u32
}

/// How far off those levels will do goes by the size of the leaf cards.
fn leaf_errs(verts: &[ModelVertex], errs: [f32; 2]) -> [f32; 2] {
    let (mut n, mut len) = (0.0, 0.0);
    for q in verts.windows(2).filter(|q| q[0].kind[0] == 2 && q[1].kind[0] == 2) {
        n += 1.0;
        len += Vec3::from(q[0].pos).distance(Vec3::from(q[1].pos));
    }
    if n == 0.0 { errs } else { [errs[0].max(len / n * 0.055), errs[1].max(len / n * 0.3)] }
}

/// Read a run of models (`exportModels` in tools/rust-geo-entry.js).
fn unpack(raw: &[u8], nv: usize, ni: usize) -> Models {
    let mut r = Rd { b: raw, at: 0 };
    let mut out = Models::sized(nv, ni);
    while r.at < raw.len() {
        let id = r.str();
        let mut meta: Value = serde_json::from_str(&r.str()).unwrap_or(Value::Null);
        crate::wear::chimneys(&id, &mut meta);
        let np = r.u16() as usize;
        let errs = [r.f32(), r.f32()];
        let first_part = out.flat.len() as u32;
        let mut parts = Vec::with_capacity(np);
        let (mut top, mut radius) = (0.0f32, 0.0f32);
        let mut foot = [0.0f32; 3];
        let mut slab = [0.0f32; 2];
        for _ in 0..np {
            let name = r.str();
            let pivot = Vec3::new(r.f32(), r.f32(), r.f32());
            let parent = r.i16();
            let scale = r.f32();
            let nv = r.u32() as usize;
            let tree = id.starts_with("tree:");
            let base = out.vertices.len() as i32;
            // Vertices come by column, each byte as its change from the
            // vertex before.
            let cols: Vec<&[u8]> = (0..24).map(|_| r.take(nv)).collect();
            let mut v = [0u8; 24];
            // Parts hang off their parent's pivot: their world origin is
            // `pivot`, so the model-space point is local + pivot.
            out.vertices.extend((0..nv).map(|i| {
                for (b, c) in v.iter_mut().zip(&cols) {
                    *b = b.wrapping_add(c[i]);
                }
                let q = |o: usize| i16::from_le_bytes([v[o], v[o + 1]]) as f32 * scale;
                let pos = [q(0), q(2), q(4)];
                top = top.max(pos[1] + pivot.y);
                radius = radius.max((pos[0] + pivot.x).hypot(pos[2] + pivot.z));
                if name == "body" {
                    foot = [foot[0].max(pos[0].abs()), foot[1].min(pos[2]), foot[2].max(pos[2])];
                    // Only slabs reach this far into the ground.
                    if (-2.3..-1.9).contains(&pos[1]) {
                        slab = [slab[0].max(pos[0].abs()), slab[1].max(pos[2].abs())];
                    }
                }
                ModelVertex {
                    pos,
                    nrm: [v[6] as i8, v[7] as i8, v[8] as i8, 0],
                    col: [v[10], v[11], v[12], v[17]],
                    mat: [v[13], v[14], v[15], v[16]],
                    uv: [u16::from_le_bytes([v[18], v[19]]), u16::from_le_bytes([v[20], v[21]])],
                    kind: [v[9], 0, 0, 0],
                }
            }));
            let first = out.indices.len() as u32;
            let ni = r.u32() as usize;
            r.indices(ni, &mut out.indices, |i| i);
            let marks = crate::wear::part(&id, &name, &meta, &mut out.vertices[base as usize..], &out.indices[first as usize..]);
            let laid: Vec<u32> = (0..marks.len()).flat_map(|k| [0, 1, 2, 0, 2, 3].map(|c| (nv + k * 4 + c) as u32)).collect();
            out.vertices.extend(marks.iter().flatten());
            out.indices.extend(&laid);
            let ni = ni + laid.len();
            let mut backs = [0; 3];
            if tree {
                let mut all = out.indices.split_off(first as usize);
                backs[0] = leaves(&mut out.vertices, base as usize, &mut all, 0);
                out.indices.extend(all);
            }
            out.flat.push((first, ni as u32, base));
            // Simplified levels: which of the part's vertices they use,
            // then triangles on those.
            out.lods.push([0, 1].map(|l| {
                let n = r.u32();
                let mut last = 0u32;
                let used: Vec<u32> = (0..r.varint())
                    .map(|_| {
                        let d = r.varint();
                        last = last.wrapping_add(if d & 1 == 1 { (d / 2 + 1).wrapping_neg() } else { d / 2 });
                        last
                    })
                    .collect();
                let first = out.indices.len() as u32;
                r.indices(n as usize, &mut out.indices, |i| used[i as usize]);
                if l == 0 {
                    out.indices.extend(&laid);
                }
                if tree {
                    let mut all = out.indices.split_off(first as usize);
                    backs[l + 1] = leaves(&mut out.vertices, base as usize, &mut all, l + 1);
                    out.indices.extend(all);
                }
                (first, out.indices.len() as u32 - first)
            }));
            if backs != [0; 3] {
                out.backs.insert(out.flat.len() as u32 - 1, backs);
            }
            out.errs.push(if tree { leaf_errs(&out.vertices[base as usize..base as usize + nv], errs) } else { errs });
            parts.push(Part { name, pivot, parent: (parent >= 0).then_some(parent as usize), first, count: ni as u32, base });
        }
        let top = meta.get("mh").or(meta.get("h")).and_then(Value::as_f64).map_or(top, |h| h as f32);
        out.by_id.insert(id, out.list.len());
        out.list.push(Model { parts, first: first_part, meta, top, radius, foot, slab });
    }
    out.balls();
    out
}

/// The models of one gzip stream of the pack, finished.
fn stream(b: &[u8], nv: usize, ni: usize) -> Models {
    let mut out = unpack(&gunzip(b), nv, ni);
    plain_roofs(&mut out);
    crate::wear::stacks(&mut out);
    // The bare hubs, the joined figures and their spheres.
    crate::rotor::split(&mut out);
    out.join_figures();
    out.balls();
    out.crowns();
    out
}

/// Do `n` jobs on all cores.
pub fn side_by_side(n: usize, job: impl Fn(usize) + Sync) {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let cores = std::thread::available_parallelism().map_or(4, |c| c.get()).min(n).min(12);
    std::thread::scope(|s| {
        for _ in 0..cores {
            s.spawn(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if k >= n {
                    break;
                }
                job(k);
            });
        }
    });
}

static ALL: OnceLock<Models> = OnceLock::new();

/// Whether `models` answers at once. The first call takes a second or more.
pub fn ready() -> bool {
    ALL.get().is_some()
}

pub fn models() -> &'static Models {
    ALL.get_or_init(|| {
        let t0 = std::time::Instant::now();
        // Gzip streams of whole models. Each is gone through once for what has
        // to be known of it, and unpacked again when a match needs it.
        let mut r = Rd { b: crate::tour::asset("models.bin.gz", MODELS_GZ), at: 4 };
        let heads: Vec<[usize; 3]> = (0..r.u32()).map(|_| [0; 3].map(|_| r.u32() as usize)).collect();
        let packs: Vec<(&'static [u8], usize, usize)> = heads.iter().map(|&h| (r.take(h[0]), h[1], h[2])).collect();
        let done: Vec<OnceLock<(Models, Unit)>> = packs.iter().map(|_| OnceLock::new()).collect();
        side_by_side(packs.len(), |k| {
            let (b, nv, ni) = packs[k];
            let mut m = stream(b, nv, ni);
            let size = (m.vertices.len(), m.indices.len());
            let wide = m.indices.iter().any(|&i| i > 0xffff);
            (m.vertices, m.indices) = Default::default();
            let _ = done[k].set((m, Unit { src: Src::Pack(packs[k].0, packs[k].1, packs[k].2), geo: Mutex::new(None), size, wide }));
        });
        let mut out = Models::sized(0, 0);
        for m in done {
            let (m, unit) = m.into_inner().expect("embedded models are valid");
            out.append(m, unit);
        }
        let mut great = Models::sized(0, 0);
        let size = crate::scars::great_ones(&mut great);
        out.append(great, Unit { src: Src::Later(crate::scars::forge), geo: Mutex::new(None), size, wide: false });
        crate::trenches::add_models(&mut out);
        crate::edges::add_models(&mut out);
        crate::people::add_models(&mut out);
        crate::props::add_models(&mut out);
        crate::marks::add_models(&mut out);
        crate::scars::add_models(&mut out);
        crate::homes::add_models(&mut out);
        crate::boulders::add_models(&mut out);
        crate::city::add_models(&mut out);
        crate::scenes::add_models(&mut out);
        crate::sights::add_models(&mut out);
        crate::beasts::add_models(&mut out);
        crate::motors::add_models(&mut out);
        crate::crew::add_models(&mut out);
        crate::folk::add_models(&mut out);
        crate::scaffold::add_models(&mut out);
        out.balls();
        crate::rubble::add_models(&mut out);
        // Levels for the ones made here, and their spheres.
        out.balls();
        crate::beasts::plain(&mut out);
        out.figure_at.resize(out.flat.len(), None);
        out.home.resize(out.flat.len(), out.units.len() as u16);
        let made = Geo::new(&Models { flat: out.flat[out.home.iter().position(|&h| h as usize == out.units.len()).unwrap_or(0)..].to_vec(), vertices: std::mem::take(&mut out.vertices), indices: std::mem::take(&mut out.indices), ..Models::sized(0, 0) });
        out.units.push(Unit { src: Src::Made, size: (made.v.len(), made.indices()), wide: made.wide, geo: Mutex::new(Some(Arc::new(made))) });
        if crate::meter::on() {
            let all = |f: fn(&Unit) -> usize| out.units.iter().map(f).sum::<usize>();
            eprintln!("models: {} vertices, {} indices in {} units, {:.0} ms", all(|u| u.size.0), all(|u| u.size.1), out.units.len(), t0.elapsed().as_secs_f32() * 1000.0);
        }
        out
    })
}

/// The lit cyan strip round the plant on a round tower's roof looks like a
/// selection frame: it is a plain kerb.
fn plain_roofs(m: &mut Models) {
    let parts: Vec<(usize, usize, i32)> = m.by_id.iter().filter(|(id, _)| id.starts_with("civ:") && id.contains(":high2:")).flat_map(|(_, &k)| &m.list[k].parts).map(|p| (p.first as usize, p.count as usize, p.base)).collect();
    for (first, count, base) in parts {
        for i in first..first + count {
            let v = &mut m.vertices[(m.indices[i] as i32 + base) as usize];
            let [r, g, b, _] = v.col;
            if v.mat[3] > 90 && b > 150 && g > 140 && r < 140 {
                v.col = [0x6c, 0x73, 0x76, 200];
                v.mat[3] = 0;
            }
        }
    }
}

/// A decoded RGBA texture (one or more layers).
pub struct Rgba {
    pub w: u32,
    pub h: u32,
    pub layers: u32,
    pub data: Vec<u8>,
}
pub fn rgba(gz: &[u8]) -> Rgba {
    let raw = gunzip(gz);
    let w = u32::from_le_bytes(raw[0..4].try_into().unwrap());
    let h = u32::from_le_bytes(raw[4..8].try_into().unwrap());
    let layers = u32::from_le_bytes(raw[8..12].try_into().unwrap());
    Rgba { w, h, layers, data: raw[12..].to_vec() }
}

/// Photo texture `tex/<id>.jpg`, decoded and resized to `size`.
pub fn photo(id: &str, size: u32) -> Option<Vec<u8>> {
    let bytes = embedded::TEX.iter().find(|(n, _)| *n == id)?.1;
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg).ok()?;
    let img = if img.width() != size || img.height() != size {
        img.resize_exact(size, size, image::imageops::FilterType::Triangle)
    } else {
        img
    };
    Some(img.to_rgba8().into_raw())
}

/// Scenery placement: position, scale, yaw.
#[derive(Clone, Copy)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub s: f32,
    pub rot: f32,
}

pub struct World {
    pub info: Value,
    pub n: usize,
    pub v: usize,
    pub half: f32,
    pub sea: bool,
    pub ice: bool,
    /// Heights on the (N+1)^2 vertex grid, metres.
    pub ht: Vec<f32>,
    pub splat_size: u32,
    pub splat: Vec<u8>,
    pub tree_types: Vec<String>,
    pub trees: Vec<(u8, Place)>,
    pub rocks: Vec<Place>,
    pub clutter: Vec<(String, Vec<Place>)>,
    /// Civilian buildings: model id and placement.
    pub civ: Vec<Civ>,
    /// Bridge decks.
    pub decks: Vec<Deck>,
    /// Water standing above the sea (`canal.rs`).
    pub pools: Vec<crate::canal::Pool>,
    /// Start positions (x, z), where bases grow: ground cover keeps off them.
    pub starts: Vec<(f32, f32)>,
    /// Neutral map objectives & supply piles (x, z, clear_radius): props keep off them.
    pub keepouts: Vec<(f32, f32, f32)>,
}

/// Length of the ramp from each end of a bridge down to the ground, metres.
pub const RAMP: f32 = 8.0;

/// A bridge deck: the level span between its two ends and a ramp from each
/// end down to the ground beyond it.
#[derive(Clone, Copy)]
pub struct Deck {
    /// First end (x, z), the unit direction along the span and its length.
    pub a: (f32, f32),
    pub dir: (f32, f32),
    pub len: f32,
    /// Half the deck's width.
    pub half: f32,
    /// Height of the span.
    pub top: f32,
    /// Height at the foot of the ramp before the first end and after the last.
    pub feet: [f32; 2],
}

impl Deck {
    fn new(w: &World, b: &[f32; 5], top: f32) -> Self {
        let (dx, dz) = (b[2] - b[0], b[3] - b[1]);
        let len = dx.hypot(dz).max(1.0);
        let (dir, half) = ((dx / len, dz / len), b[4] / 2.0);
        // A ramp's foot sinks just into the lowest ground across it; ground
        // already above the deck needs no ramp.
        let foot = |s: f32| {
            let low = [-0.8, 0.0, 0.8]
                .iter()
                .map(|k| w.height(b[0] + dir.0 * s - dir.1 * k * half, b[1] + dir.1 * s + dir.0 * k * half))
                .fold(f32::MAX, f32::min);
            (low - 0.05).clamp(0.0, top)
        };
        Self { a: (b[0], b[1]), dir, len, half, top, feet: [foot(-RAMP), foot(len + RAMP)] }
    }
    /// Deck height `s` metres along from the first end (ramps lie outside the span).
    pub fn level(&self, s: f32) -> f32 {
        let (foot, k) = if s < 0.0 { (self.feet[0], -s / RAMP) } else { (self.feet[1], (s - self.len) / RAMP) };
        self.top + (foot - self.top) * k.clamp(0.0, 1.0)
    }
    /// Deck height over a point, if the span or one of its ramps is there.
    pub fn at(&self, x: f32, z: f32) -> Option<f32> {
        let (px, pz) = (x - self.a.0, z - self.a.1);
        let (s, off) = (px * self.dir.0 + pz * self.dir.1, pz * self.dir.0 - px * self.dir.1);
        (off.abs() <= self.half && s >= -RAMP && s <= self.len + RAMP).then(|| self.level(s))
    }
}

const DECK_TOP: f32 = faultline_core::terrain::DECK_HEIGHT as f32;

/// Whether a civilian model is one of the garrisonable buildings (the core
/// sim has a `civ_<type>` entity for it).
pub fn civ_enterable(model: &str) -> bool {
    model == "b:civ_fort" || model.split(':').nth(2).is_some_and(|t| crate::cat::cat().building(&format!("civ_{t}")).is_some())
}

/// The ruin that a civilian model leaves: same style, variant and snow; the
/// high ones all leave the one with columns and floors.
pub fn ruin_of(model: &str, w: &World) -> String {
    let p: Vec<&str> = model.split(':').collect();
    if p.len() == 5 {
        let v = if matches!(p[2], "high1" | "high2" | "high3" | "pyramid" | "twist" | "sail" | "twins" | "condo" | "pointtower" | "banktower" | "office" | "midrise") { "2" } else { p[3] };
        format!("civ:{}:ruin:{v}:{}", p[1], p[4])
    } else {
        format!("civ:{}:ruin:1:{}", w.info["bio"]["civ"].as_str().unwrap_or("town"), u8::from(w.ice))
    }
}

pub struct Civ {
    pub model: String,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rot: f32,
    pub w: f32,
    pub d: f32,
}

impl World {
    /// Biome colour `[r,g,b]` (0-255) as linear floats.
    pub fn bio_rgb(&self, key: &str) -> [f32; 3] {
        let a = &self.info["bio"][key];
        let c = |i: usize| srgb_to_linear(a[i].as_f64().unwrap_or(128.0) as f32 / 255.0);
        [c(0), c(1), c(2)]
    }
    /// Biome hex colour as linear floats.
    pub fn bio_hex(&self, v: &Value) -> [f32; 3] {
        let h = v.as_u64().unwrap_or(0x808080) as u32;
        hex_linear(h)
    }
    pub fn bio_f(&self, key: &str) -> f32 {
        self.info["bio"][key].as_f64().unwrap_or(1.0) as f32
    }
    /// Height of the bridge at a point, or of the nearest one.
    pub fn deck_top(&self, x: f32, z: f32) -> f32 {
        let off = |d: &Deck| {
            let (px, pz) = (x - d.a.0, z - d.a.1);
            let s = (px * d.dir.0 + pz * d.dir.1).clamp(0.0, d.len);
            (px - d.dir.0 * s).hypot(pz - d.dir.1 * s)
        };
        self.decks.iter().min_by(|a, b| off(a).total_cmp(&off(b))).map_or(DECK_TOP, |d| d.top)
    }
    /// Smooth ground height, like `M.getH`.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let cs = 2.0;
        let fx = ((x + self.half) / cs).clamp(0.0, self.n as f32 - 0.001);
        let fz = ((z + self.half) / cs).clamp(0.0, self.n as f32 - 0.001);
        let (ix, iz) = (fx as usize, fz as usize);
        let (u, w) = (fx - ix as f32, fz - iz as f32);
        let i = iz * self.v + ix;
        let h = &self.ht;
        let a = h[i] + (h[i + 1] - h[i]) * u;
        let b = h[i + self.v] + (h[i + self.v + 1] - h[i + self.v]) * u;
        a + (b - a) * w
    }
}

pub fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}
pub fn hex_linear(h: u32) -> [f32; 3] {
    [
        srgb_to_linear(((h >> 16) & 255) as f32 / 255.0),
        srgb_to_linear(((h >> 8) & 255) as f32 / 255.0),
        srgb_to_linear((h & 255) as f32 / 255.0),
    ]
}

fn world_gz(id: &str) -> Option<&'static [u8]> {
    macro_rules! maps {
        ($($id:literal),*) => {
            match id {
                $($id => Some(include_bytes!(concat!("../assets/maps/", $id, ".world.gz")).as_slice()),)*
                _ => None,
            }
        };
    }
    maps!(
        "dustdevil", "frostline", "breakwater", "serpent", "tripoint", "crossroads", "atoll", "whiteout",
        "slagworks", "starfall", "manifold", "sixwinds", "circuit", "twinfronts", "tidewater", "wake",
        "frozenisles", "falkenjoch", "sanfrancisco", "dustdevil2", "tripoint2", "crossroads2", "deathvalley", "panama"
    )
}

pub fn world(id: &str) -> Option<World> {
    let raw = gunzip(crate::tour::asset(&format!("{id}.world.gz"), world_gz(id)?));
    let mut r = Rd { b: &raw, at: 4 };
    let info: Value = serde_json::from_str(&r.str()).ok()?;
    let n = info["N"].as_u64()? as usize;
    let v = info["V"].as_u64()? as usize;
    let half = info["HALF"].as_f64()? as f32;
    let ht = (0..v * v).map(|_| r.i16() as f32 / 100.0).collect();
    let splat_size = r.u32();
    let mut splat = r.take((splat_size * splat_size * 4) as usize).to_vec();
    crate::land::bare_yards(id, &mut splat, splat_size as usize, half);
    let pools = crate::canal::pools(id);
    crate::canal::pave(&pools, &mut splat, splat_size as usize, half);
    let place = |r: &mut Rd| Place { x: r.f32(), y: r.f32(), z: r.f32(), s: r.f32(), rot: r.f32() };
    let nt = r.u32() as usize;
    let trees = (0..nt).map(|_| (r.u8(), place(&mut r))).collect();
    let nr = r.u32() as usize;
    let rocks = (0..nr).map(|_| place(&mut r)).collect();
    let kinds: Vec<String> = info["clutter"].as_array().map(|a| a.iter().filter_map(|s| s.as_str().map(str::to_owned)).collect()).unwrap_or_default();
    let nl = r.u32() as usize;
    let clutter = (0..nl)
        .map(|k| {
            let c = r.u32() as usize;
            (kinds.get(k).cloned().unwrap_or_default(), (0..c).map(|_| place(&mut r)).collect())
        })
        .collect();
    let civ = if r.at + 4 <= r.b.len() {
        let nc = r.u32() as usize;
        (0..nc).map(|_| Civ { model: r.str(), x: r.f32(), y: r.f32(), z: r.f32(), rot: r.f32(), w: r.f32(), d: r.f32() }).collect()
    } else {
        Vec::new()
    };
    // Bridge spans: both ends (x, z) and the deck width.
    let bridges: Vec<[f32; 5]> = if r.at + 4 <= r.b.len() {
        let nb = r.u32() as usize;
        (0..nb).map(|_| [r.f32(), r.f32(), r.f32(), r.f32(), r.f32()]).collect()
    } else {
        Vec::new()
    };
    let tree_types = info["trees"].as_array().map(|a| a.iter().filter_map(|s| s.as_str().map(str::to_owned)).collect()).unwrap_or_default();
    let sea = info["sea"].as_bool().unwrap_or(false);
    let ice = info["bio"]["ice"].as_bool().unwrap_or(false);
    let mut w = World { info, n, v, half, sea, ice, ht, splat_size, splat, tree_types, trees, rocks, clutter, civ, decks: Vec::new(), pools, starts: Vec::new(), keepouts: Vec::new() };
    crate::canal::deepen(&mut w);
    let tops = crate::cat::map(id).map(|m| m["sector"]["bridges"].as_array().cloned().unwrap_or_default()).unwrap_or_default();
    w.decks = bridges.iter().enumerate().map(|(i, b)| Deck::new(&w, b, tops.get(i).and_then(|t| t["top"].as_f64()).map_or(DECK_TOP, |t| t as f32))).collect();
    Some(w)
}
