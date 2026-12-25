//! What vehicles leave on the ground. The way of each is kept as stretches
//! between two stands of its hull, and those in view are drawn from above
//! (tracks.wgsl) into the first layer of `t_trail`, which covers just what the
//! camera sees: how deep the ground is pressed, the lip beside it, the print of
//! the tread and how much was driven there. The simulation knows nothing of it.
use crate::assets3d::Models;
use eframe::egui_wgpu::wgpu;
use glam::{Vec2, Vec3};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Arc;

/// Texels to a side of the picture.
pub const N: u32 = 2048;
/// Stretches kept, all vehicles together; the oldest go first.
const KEEP: usize = 1 << 15;
/// Seconds until a track is gone.
const LAST: f32 = 300.0;
/// A straight stretch grows no longer than this many metres.
const LONG: f32 = 7.0;
/// Turned by this much, a stretch ends.
const BEND: f32 = 0.22;
/// Metres over which a track begins and runs out.
const ENDS: f32 = 2.4;

/// Where a model touches the ground, metres.
#[derive(Clone, Copy)]
struct Gear {
    /// From the middle of the hull to the middle of a track or a wheel.
    half: f32,
    /// Half the width of one.
    wide: f32,
    /// How far ahead and behind.
    reach: f32,
    belt: bool,
}

#[derive(Clone, Copy, PartialEq)]
struct Stand {
    x: f32,
    z: f32,
    turn: f32,
    /// Metres gone, for the print of the tread.
    run: f32,
    time: f32,
    k: f32,
}

#[derive(Clone, Copy)]
struct Stretch {
    a: Stand,
    b: Stand,
    half: f32,
    wide: f32,
    /// 0 wheels, 1 tracks, 2 a round patch churned by turning on the spot.
    kind: f32,
    /// Number of the one before it on the same way.
    prev: Option<u64>,
}

struct Live {
    at: Stand,
    /// Number of its latest stretch.
    last: Option<u64>,
    /// How far it had gone when this track began.
    begun: f32,
    /// Where it last turned on the spot, how far since the last patch there,
    /// and how many it has left.
    round: (f32, f32),
    spun: f32,
    churned: u32,
    frame: u32,
}

/// One stretch as the graphics card gets it: two bands.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Mark {
    a: [f32; 4],
    b: [f32; 4],
    gear: [f32; 4],
    /// How strong at either end, and how old, 0 to 1.
    k: [f32; 4],
}

#[derive(Default)]
pub struct Tracks {
    ring: Vec<Stretch>,
    /// How many there have been in all.
    count: u64,
    live: HashMap<u32, Live>,
    gears: HashMap<usize, Option<Gear>>,
    frame: u32,
    dirty: bool,
    last: f32,
    seen: [f32; 4],
    ver: u64,
    out: Arc<Vec<Mark>>,
}

static VER: AtomicU64 = AtomicU64::new(0);

fn wrap(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

impl Gear {
    /// Belts touch the ground along one unbroken length, wheels here and there.
    fn of(models: &Models, mi: usize) -> Option<Self> {
        const X: f32 = 0.03;
        const Z: f32 = 0.08;
        let model = &models.list[mi];
        if model.parts.iter().any(|p| p.name.starts_with("leg")) {
            return None;
        }
        let corners = || {
            model.parts.iter().flat_map(|p| {
                let part = &models.indices[p.first as usize..(p.first + p.count) as usize];
                part.chunks_exact(3).map(move |t| [t[0], t[1], t[2]].map(|i| Vec3::from(models.vertices[(p.base + i as i32) as usize].pos) + p.pivot))
            })
        };
        let low = corners().flatten().map(|v| v.y).fold(f32::MAX, f32::min);
        let mut on = vec![[false; 160]; 90];
        for t in corners().filter(|t| t.iter().all(|v| v.y < low + 0.14) && t.iter().map(|v| v.x).sum::<f32>() >= 0.0) {
            let span = |f: &dyn Fn(&Vec3) -> f32| t.iter().map(f).fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v)));
            let ((x0, x1), (z0, z1)) = (span(&|v| v.x.max(0.0) / X), span(&|v| v.z / Z + 80.0));
            for col in on.iter_mut().take(x1.ceil() as usize).skip(x0 as usize) {
                col.iter_mut().take(z1.ceil().max(0.0) as usize).skip(z0.max(0.0) as usize).for_each(|c| *c = true);
            }
        }
        // The blade of a dozer is wide but touches next to nothing.
        let much: Vec<usize> = on.iter().map(|c| c.iter().filter(|c| **c).count()).collect();
        let peak = (0..much.len()).max_by_key(|&i| much[i])?;
        let wheel = |i: &usize| much[*i] * 2 >= much[peak];
        let from = peak - (0..peak).rev().take_while(wheel).count();
        let to = peak + 1 + (peak + 1..much.len()).take_while(wheel).count();
        let col = &on[peak];
        let (first, last) = (col.iter().position(|c| *c)?, col.iter().rposition(|c| *c)?);
        let unbroken = col.split(|c| !*c).map(<[bool]>::len).max().unwrap_or(0) as f32 * Z;
        let gear = Self { half: (from + to) as f32 * 0.5 * X, wide: ((to - from) as f32 * 0.5 * X).max(0.07), reach: (last - first) as f32 * 0.5 * Z, belt: unbroken > 1.9 };
        // Nothing that looks like either: two plain wheel lines.
        let foot = model.foot;
        let odd = gear.half + gear.wide < foot[0] * 0.45 && foot[0] > 0.7 || gear.wide > 0.5;
        Some(if odd { Self { half: foot[0] * 0.74, wide: 0.15, reach: (foot[2] - foot[1]) * 0.35, belt: false } } else { gear })
    }
}

impl Tracks {
    pub fn clear(&mut self) {
        self.ring.clear();
        self.live.clear();
        self.count = 0;
        self.dirty = true;
    }

    /// A vehicle on open ground in sight: call it every frame, moving or not.
    pub fn roll(&mut self, models: &Models, mi: usize, id: u32, (x, z, turn): (f32, f32, f32), scale: f32, time: f32) {
        let Some(gear) = *self.gears.entry(mi).or_insert_with(|| Gear::of(models, mi)) else { return };
        let (half, wide, reach) = (gear.half * scale, gear.wide * scale, gear.reach * scale);
        let frame = self.frame;
        let new = || Live { at: Stand { x, z, turn, run: 0.0, time, k: 0.0 }, last: None, begun: 0.0, round: (x, z), spun: 0.0, churned: 0, frame };
        let v = self.live.entry(id).or_insert_with(new);
        v.frame = frame;
        let from = v.at;
        let (gone, turned) = ((x - from.x).hypot(z - from.z), wrap(turn - from.turn));
        if gone > 8.0 {
            // Flown in or carried here.
            self.dirty |= run_out(&mut self.ring, self.count, v);
            *v = new();
            return;
        }
        // Its latest stretch ends under the hull, so the steps are not seen.
        let swing = turned.abs() * reach;
        if from.run == 0.0 && swing >= 0.4 {
            // Just come into sight, the hull still swings round to its way.
            *v = new();
            return;
        }
        if gone < (reach * 0.5).min(1.2) && swing < 0.4 {
            return;
        }
        let run = from.run + gone;
        if swing > gone {
            // Turning on the spot: the track runs out here, and the ground
            // under the hull is churned, a few times at most.
            self.dirty |= run_out(&mut self.ring, self.count, v);
            (v.at, v.last, v.begun) = (Stand { x, z, turn, run, time, k: 0.0 }, None, run);
            if (x - v.round.0).hypot(z - v.round.1) > 1.5 {
                (v.round, v.spun, v.churned) = ((x, z), 0.0, 0);
            }
            v.spun += turned.abs();
            if v.spun > 0.7 && v.churned < 3 {
                (v.spun, v.churned) = (0.0, v.churned + 1);
                let at = Stand { k: if gear.belt { 1.0 } else { 0.6 }, ..v.at };
                self.lay(Stretch { a: at, b: at, half: 0.0, wide: half.hypot(reach) + 0.4, kind: 2.0, prev: None });
            }
            return;
        }
        let kind = f32::from(u8::from(gear.belt));
        let (mut last, mut at, begun) = (v.last, from, v.begun);
        let steps = (turned.abs() / BEND).ceil().max(1.0);
        for i in 1..=steps as u32 {
            let t = i as f32 / steps;
            let run = from.run + gone * t;
            let to = Stand { x: from.x + (x - from.x) * t, z: from.z + (z - from.z) * t, turn: from.turn + turned * t, run, time, k: ((run - begun) / ENDS).min(1.0) };
            last = Some(self.go_on(last, Stretch { a: at, b: to, half, wide, kind, prev: last }));
            at = to;
        }
        if let Some(v) = self.live.get_mut(&id) {
            (v.at, v.last) = (at, last);
        }
    }

    /// Lengthen the vehicle's latest stretch if the way runs straight on, or
    /// lay another.
    fn go_on(&mut self, last: Option<u64>, s: Stretch) -> u64 {
        if let Some(n) = last.filter(|n| self.count - n <= KEEP as u64) {
            let o = &mut self.ring[n as usize % KEEP];
            let (dx, dz) = (s.b.x - o.a.x, s.b.z - o.a.z);
            let long = dx.hypot(dz);
            let off = (dx * (o.b.z - o.a.z) - dz * (o.b.x - o.a.x)).abs() / long.max(0.01);
            let bent = wrap(s.b.turn - o.a.turn).abs().max(wrap(o.b.turn - o.a.turn).abs());
            if o.a.k == 1.0 && s.b.k == 1.0 && o.b == s.a && long < LONG && off < 0.05 && bent < 0.045 {
                o.b = s.b;
                self.dirty = true;
                return n;
            }
        }
        self.lay(s)
    }

    fn lay(&mut self, s: Stretch) -> u64 {
        let n = self.count;
        match self.ring.get_mut(n as usize % KEEP) {
            Some(o) => *o = s,
            None => self.ring.push(s),
        }
        self.count += 1;
        self.dirty = true;
        n
    }

    /// The stretches in view, with a number that changes whenever they do.
    pub fn frame(&mut self, camera: &crate::view3d::Camera, time: f32) -> (u64, Arc<Vec<Mark>>) {
        let (frame, ring, count, dirty) = (self.frame, &mut self.ring, self.count, &mut self.dirty);
        self.frame += 1;
        self.live.retain(|_, v| {
            // Gone from sight: its track runs out rather than breaks off.
            *dirty |= v.frame != frame && run_out(ring, count, v);
            v.frame == frame
        });
        let seen = seen(camera);
        // What is new lies under a hull yet, so with the camera at rest it can wait.
        if seen == self.seen && (time - self.last).abs() < if self.dirty { 0.06 } else { 1.0 } {
            return (self.ver, self.out.clone());
        }
        (self.dirty, self.seen, self.last) = (false, seen, time);
        let end = |s: &Stand, room: f32| {
            let age = (time - s.time).max(0.0) / LAST;
            (if age < 1.0 { s.k * room } else { 0.0 }, age)
        };
        let mut out = Vec::new();
        for (i, s) in self.ring.iter().enumerate() {
            let r = s.half + s.wide + 0.6;
            if s.a.x.max(s.b.x) + r < seen[0] || s.a.z.max(s.b.z) + r < seen[1] || s.a.x.min(s.b.x) - r > seen[2] || s.a.z.min(s.b.z) - r > seen[3] {
                continue;
            }
            // The next to be written over are nearly gone by then.
            let nth = (i as u64 + KEEP as u64 - self.count % KEEP as u64) % KEEP as u64;
            let room = (nth as f32 / (KEEP / 8) as f32).min(1.0);
            let ((ka, oa), (kb, ob)) = (end(&s.a, room), end(&s.b, room));
            if ka.max(kb) > 0.01 {
                out.push(Mark { a: [s.a.x, s.a.z, s.a.turn, s.a.run], b: [s.b.x, s.b.z, s.b.turn, s.b.run], gear: [s.half, s.wide, s.kind, 0.0], k: [ka, kb, oa, ob] });
            }
        }
        if !out.is_empty() || !self.out.is_empty() {
            self.ver = VER.fetch_add(1, Relaxed) + 1;
            self.out = Arc::new(out);
        }
        (self.ver, self.out.clone())
    }
}

/// The track that ends here fades over its last metres. Says if there was one.
fn run_out(ring: &mut [Stretch], count: u64, v: &Live) -> bool {
    let (end, mut next) = (v.at.run, v.last);
    while let Some(n) = next.filter(|n| count - n <= KEEP as u64) {
        let s = &mut ring[n as usize % KEEP];
        for at in [&mut s.a, &mut s.b] {
            at.k = at.k.min((end - at.run) / ENDS);
        }
        next = s.prev.filter(|_| end - s.a.run < ENDS);
    }
    v.last.is_some()
}

/// What the camera sees of the ground, x and z from, x and z to.
fn seen(camera: &crate::view3d::Camera) -> [f32; 4] {
    let y = camera.target.y;
    // Down to the valleys and up to the plateaus round it.
    let c = [y.min(3.0) - 3.0, y + 12.0].map(|y| camera.footprint(y));
    let far = Vec2::splat(300.0);
    let mid = Vec2::new(camera.target.x, camera.target.z);
    let lo = c.iter().flatten().fold(Vec2::MAX, |a, p| a.min(*p)).max(mid - far);
    let hi = c.iter().flatten().fold(Vec2::MIN, |a, p| a.max(*p)).min(mid + far);
    [lo.x, lo.y, hi.x, hi.y]
}

/// Draws them, only when something has changed.
pub struct Press {
    pipe: wgpu::RenderPipeline,
    group: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    marks: (wgpu::Buffer, u64),
    view: wgpu::TextureView,
    drawn: (u64, [f32; 4]),
}

impl Press {
    /// `tex`: the picture is its first layer.
    pub fn new(device: &wgpu::Device, tex: &wgpu::Texture) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("tracks"),
            source: wgpu::ShaderSource::Wgsl(crate::tour::text("tracks.wgsl", include_str!("tracks.wgsl"))),
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor { label: Some("tracks"), size: 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4];
        // The deepest counts where tracks cross; how much was driven adds up.
        let most = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Max };
        let pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("tracks"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_press"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout { array_stride: size_of::<Mark>() as u64, step_mode: wgpu::VertexStepMode::Instance, attributes: &attrs })],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_press"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format: tex.format(), blend: Some(wgpu::BlendState { color: most, alpha: wgpu::BlendComponent::OVER }), write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("tracks"),
            layout: &pipe.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() }],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2), array_layer_count: Some(1), ..Default::default() });
        Self { pipe, group, uniform, marks: (Self::room(device, 1 << 16), 1 << 16), view, drawn: (u64::MAX, [0.0; 4]) }
    }

    fn room(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor { label: Some("tracks"), size, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
    }

    /// Gives back where the picture lies, for the ground: its corner x and z,
    /// one over its size and metres to a texel; nothing without tracks.
    pub fn draw(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, (ver, marks): &(u64, Arc<Vec<Mark>>), camera: &crate::view3d::Camera) -> [f32; 4] {
        if marks.is_empty() {
            return [0.0; 4];
        }
        let c = seen(camera);
        // In steps, and on its own texels, or the tracks would swim.
        let texel = 2f32.powf(((((c[2] - c[0]).max(c[3] - c[1]) + 1.0) / (N - 2) as f32).max(0.015).log2() * 4.0).ceil() / 4.0);
        let size = texel * N as f32;
        let corner = |a: f32, b: f32| (((a + b - size) * 0.5) / texel).round() * texel;
        let at = [corner(c[0], c[2]), corner(c[1], c[3]), 1.0 / size, texel];
        if self.drawn == (*ver, at) {
            return at;
        }
        self.drawn = (*ver, at);
        let bytes: &[u8] = bytemuck::cast_slice(marks);
        if self.marks.1 < bytes.len() as u64 {
            let cap = (bytes.len() as u64).next_power_of_two();
            self.marks = (Self::room(device, cap), cap);
        }
        queue.write_buffer(&self.marks.0, 0, bytes);
        queue.write_buffer(&self.uniform, 0, bytemuck::cast_slice(&at));
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("tracks"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipe);
        pass.set_bind_group(0, &self.group, &[]);
        pass.set_vertex_buffer(0, self.marks.0.slice(..));
        pass.draw(0..12, 0..marks.len() as u32);
        at
    }
}
