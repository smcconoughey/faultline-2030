//! The models on the card. Only those a match needs lie there, in a few
//! buffers of moderate size: many cards take no more than 256 MB in one. What
//! turns up later is unpacked beside the game and is there a moment after.
use crate::assets3d::{models, Geo, Models, Packed};
use crate::cull::Run;
use eframe::egui_wgpu::wgpu;
use std::sync::{Arc, Mutex};

/// Vertices to a buffer, unless one unit has more: some 32 MB.
const PAGE: usize = 1_400_000;
/// Room in the buffers made for what comes later.
const LATER: (usize, usize) = (200_000, 800_000);

struct Page {
    v: wgpu::Buffer,
    i: wgpu::Buffer,
    wide: bool,
    /// Vertices and indices taken, and how many there are.
    used: (usize, usize),
    room: (usize, usize),
}

/// Where a unit lies: its page, first vertex and first index.
#[derive(Clone, Copy)]
struct Spot {
    page: u16,
    base: i32,
    first: u32,
}

#[derive(Default)]
pub struct Depot {
    pages: Vec<Page>,
    at: Vec<Option<Spot>>,
    asked: Vec<bool>,
    ready: Arc<Mutex<Vec<(u16, Arc<Geo>)>>>,
}

/// Units the next match will want, and who is getting them.
static NEXT: Mutex<Vec<u16>> = Mutex::new(Vec::new());
static JOB: Mutex<Option<std::thread::JoinHandle<()>>> = Mutex::new(None);

/// A match of these nations on this map is about to start: get their models ready.
pub fn expect(nations: &[&str], map: &str) {
    let nations: Vec<String> = nations.iter().map(|n| (*n).to_owned()).collect();
    let crashed = !crate::scars::of(map).is_empty();
    *JOB.lock().unwrap_or_else(|e| e.into_inner()) = Some(std::thread::spawn(move || unpack(&nations, crashed)));
}

fn unpack(nations: &[String], crashed: bool) {
    let m = models();
    let c = crate::cat::cat();
    let of = |id: &str| {
        let d = match id.split_once(':') {
            Some(("u", k)) => c.unit(k),
            Some(("b", k)) => c.building(k),
            _ => return false,
        };
        d.is_some_and(|d| d["f"].as_str().is_none_or(|f| nations.iter().any(|n| n == f)))
    };
    let mut need: Vec<u16> = m.by_id.iter().filter(|(id, _)| of(id)).map(|(_, &k)| m.unit(k)).collect();
    if crashed {
        need.extend(m.get("scar:iron0").map(|k| m.unit(k)));
    }
    need.sort_unstable();
    need.dedup();
    *NEXT.lock().unwrap_or_else(|e| e.into_inner()) = need.clone();
    crate::assets3d::side_by_side(need.len(), |k| drop(m.geo(need[k])));
}

/// Wait until the models that are expected are in memory.
pub fn unpacked() {
    let job = JOB.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(job) = job {
        let _ = job.join();
    }
}

impl Depot {
    fn page(&mut self, device: &wgpu::Device, room: (usize, usize), wide: bool) -> usize {
        let make = |label: &str, size: usize, usage: wgpu::BufferUsages| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: (size as u64).next_multiple_of(4).max(4), usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let v = make("models", room.0 * std::mem::size_of::<Packed>(), wgpu::BufferUsages::VERTEX);
        let i = make("models idx", room.1 * if wide { 4 } else { 2 }, wgpu::BufferUsages::INDEX);
        self.pages.push(Page { v, i, wide, used: (0, 0), room });
        self.pages.len() - 1
    }

    fn put(&mut self, queue: &wgpu::Queue, page: usize, unit: u16, geo: &Geo) {
        let p = &mut self.pages[page];
        let bytes = if p.wide { 4 } else { 2 };
        queue.write_buffer(&p.v, (p.used.0 * std::mem::size_of::<Packed>()) as u64, bytemuck::cast_slice(&geo.v));
        // Copies go by four bytes.
        let whole = geo.i.len() & !1;
        queue.write_buffer(&p.i, (p.used.1 * bytes) as u64, bytemuck::cast_slice(&geo.i[..whole]));
        if whole < geo.i.len() {
            queue.write_buffer(&p.i, (p.used.1 * bytes + whole * 2) as u64, bytemuck::cast_slice(&[geo.i[whole], 0]));
        }
        self.at[unit as usize] = Some(Spot { page: page as u16, base: p.used.0 as i32, first: p.used.1 as u32 });
        p.used = (p.used.0 + geo.v.len(), (p.used.1 + geo.indices()).next_multiple_of(2));
    }

    /// Start a match: only what it is known to need stays, `parts` and what
    /// was expected.
    pub fn fill(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, m: &Models, parts: impl Iterator<Item = u32>) {
        unpacked();
        let mut need = NEXT.lock().unwrap_or_else(|e| e.into_inner()).clone();
        need.extend(parts.map(|p| m.home[p as usize]));
        need.extend((0..m.units.len()).filter(|&k| m.units[k].made()).map(|k| k as u16));
        need.sort_unstable();
        need.dedup();
        m.keep(&need);
        self.pages.clear();
        self.at = vec![None; m.units.len()];
        self.asked = vec![false; m.units.len()];
        for wide in [false, true] {
            let mut left: &[u16] = &need.iter().copied().filter(|&u| m.units[u as usize].wide == wide).collect::<Vec<_>>();
            while !left.is_empty() {
                let mut room = (0, 0);
                let n = left.iter().take_while(|&&u| {
                    let s = m.units[u as usize].size;
                    let fits = room.0 == 0 || room.0 + s.0 <= PAGE;
                    if fits {
                        room = (room.0 + s.0, (room.1 + s.1).next_multiple_of(2));
                    }
                    fits
                }).count();
                let page = self.page(device, room, wide);
                for &u in &left[..n] {
                    self.put(queue, page, u, &m.geo(u));
                }
                left = &left[n..];
                // Hand it over before the next, or all of it is there twice.
                queue.submit([]);
            }
        }
        if crate::meter::on() {
            eprintln!("on the card: {} of {} units of models, {} vertices in {} buffers", need.len(), m.units.len(), self.pages.iter().map(|p| p.used.0).sum::<usize>(), self.pages.len());
        }
    }

    /// Take in what has been unpacked since, and have what else is drawn
    /// unpacked.
    pub fn follow<'a>(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, m: &'static Models, runs: impl Iterator<Item = &'a Run>) {
        let ready = std::mem::take(&mut *self.ready.lock().unwrap_or_else(|e| e.into_inner()));
        for (unit, geo) in ready {
            if self.at[unit as usize].is_some() {
                continue;
            }
            let need = (geo.v.len(), geo.indices() + 1);
            let fits = |p: &Page| p.wide == geo.wide && p.used.0 + need.0 <= p.room.0 && p.used.1 + need.1 <= p.room.1;
            let page = self.pages.iter().position(fits).unwrap_or_else(|| self.page(device, (need.0.max(LATER.0), need.1.max(LATER.1)), geo.wide));
            self.put(queue, page, unit, &geo);
        }
        let mut need = Vec::new();
        for r in runs {
            let u = r.unit as usize;
            if self.at[u].is_none() && !std::mem::replace(&mut self.asked[u], true) {
                need.push(r.unit);
            }
        }
        if !need.is_empty() {
            let ready = self.ready.clone();
            std::thread::spawn(move || {
                for u in need {
                    let geo = m.geo(u);
                    ready.lock().unwrap_or_else(|e| e.into_inner()).push((u, geo));
                }
            });
        }
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, runs: &[Run]) {
        let mut bound = usize::MAX;
        for r in runs {
            let Some(s) = self.at[r.unit as usize] else { continue };
            if s.page as usize != bound {
                bound = s.page as usize;
                let p = &self.pages[bound];
                pass.set_vertex_buffer(0, p.v.slice(..));
                pass.set_index_buffer(p.i.slice(..), if p.wide { wgpu::IndexFormat::Uint32 } else { wgpu::IndexFormat::Uint16 });
            }
            let first = s.first + r.first;
            pass.draw_indexed(first..first + r.count, s.base + r.base, r.start..r.start + r.n);
        }
    }
}
