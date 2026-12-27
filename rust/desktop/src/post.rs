//! From the lit scene to the screen: the scene's own targets (often smaller
//! than the window), temporal upscaling, ambient occlusion, glow, shafts, the
//! final grade, and the clock that keeps the frame rate up by choosing how
//! many pixels the scene gets.
use crate::view3d::{samples, COLOR, DEPTH};
use eframe::egui_wgpu::wgpu;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;
use std::time::Instant;

const AO: wgpu::TextureFormat = wgpu::TextureFormat::Rg16Float;
const SHAFT: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;
const GLOW_LEVELS: u32 = 6;

/* ---------- quality ---------- */

/// What a graphics setting buys.
#[derive(Clone, Copy)]
pub struct Quality {
    /// Most pixels the scene is drawn at, in millions; the rest is upscaled.
    pixels: f32,
    /// And at most this share of the window's own, so that a step down is one
    /// in a small window too.
    share: f32,
    pub ao: bool,
    pub bloom: bool,
    pub shafts: bool,
}

impl Quality {
    pub fn of(level: u8) -> Self {
        match level {
            0 => Self { pixels: 1.3, share: 0.6, ao: false, bloom: false, shafts: false },
            1 => Self { pixels: 2.1, share: 0.85, ao: true, bloom: true, shafts: false },
            2 => Self { pixels: 3.7, share: 1.0, ao: true, bloom: true, shafts: true },
            _ => Self { pixels: 8.4, share: 1.0, ao: true, bloom: true, shafts: true },
        }
    }
}

/// Picks the scene's share of the window's pixels so the GPU finishes a frame
/// inside its budget. In steps too small to see: the targets stay as they are,
/// only the part of them that is drawn on grows and shrinks.
struct Governor {
    k: f32,
    ms: f32,
    /// Seconds and frames since the last step.
    wait: (f32, u32),
    /// Seconds at the smallest size, and still too slow.
    stuck: f32,
    last: Instant,
    /// The scale that last proved too much, and when.
    tried: Option<(f32, Instant)>,
    /// Frames to let pass while loading.
    skip: u32,
    /// Frames a GPU timer has kept us waiting for its first reading.
    mute: u32,
    /// Milliseconds and frames far over the budget, one after the other.
    heavy: f32,
    rush: u32,
    pinned: Option<f32>,
}

const BUDGET_MS: f32 = 13.5;

/// The smallest scene was too much for the card for a while (gauge.rs).
pub static STRAINED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The largest share of a window's width and height the scene is drawn at.
fn top_scale(out: [u32; 2], q: &Quality) -> f32 {
    let total = out[0] as f32 * out[1] as f32 / 1e6;
    (q.pixels / total).min(q.share).sqrt()
}

impl Governor {
    fn new() -> Self {
        let pinned = std::env::var("FL_SCALE").ok().and_then(|v| v.parse().ok());
        Self { k: 1.0, ms: 0.0, wait: (0.0, 0), stuck: 0.0, last: Instant::now(), tried: None, skip: 8, mute: 0, heavy: 0.0, rush: 0, pinned }
    }

    /// The scale for this frame, given what the GPU took lately. Without GPU
    /// timers the time between frames stands in for it.
    fn scale(&mut self, out: [u32; 2], q: &Quality, gpu_ms: Option<f32>, timer: bool) -> f32 {
        if let Some(k) = self.pinned {
            return k.clamp(0.25, 1.0);
        }
        let total = out[0] as f32 * out[1] as f32 / 1e6;
        let top = top_scale(out, q);
        let floor = (0.9 / total).sqrt().max(top * 0.5).min(top);
        let dt = self.last.elapsed().as_secs_f32().min(0.25);
        self.last = Instant::now();
        let timed = gpu_ms.is_some();
        self.mute = if timed { 0 } else { self.mute + 1 };
        self.k = self.k.clamp(floor, top);
        if self.skip > 0 || timer && !timed && self.mute < 200 {
            self.skip = self.skip.saturating_sub(1);
            return self.k;
        }
        let ms = gpu_ms.unwrap_or(dt * 1000.0);
        self.ms = if self.ms == 0.0 { ms } else { self.ms + (ms - self.ms) * 0.1 };
        self.wait = (self.wait.0 + dt, self.wait.1 + 1);
        // A fight breaks out: straight down to what the card can do, and slowly
        // back up afterwards. One slow frame alone is no fight.
        self.heavy = if timed && ms > BUDGET_MS * 1.2 { self.heavy + ms.min(80.0) } else { 0.0 };
        self.rush = if self.heavy > 0.0 { self.rush + 1 } else { 0 };
        if self.rush >= 5 && self.wait.1 >= 5 && self.k > floor {
            let ms = self.heavy / self.rush as f32;
            self.tried = Some((self.k, Instant::now()));
            self.k = (self.k * (BUDGET_MS * 0.95 / ms).sqrt().max(0.8)).max(floor);
            // Readings come some frames late: those of the old size don't count.
            (self.ms, self.heavy, self.rush, self.wait, self.skip) = (0.0, 0.0, 0, (0.0, 0), 5);
            return self.k;
        }
        // Long enough for the last step to show in the reading.
        if self.wait.0 < 0.2 || self.wait.1 < 14 {
            return self.k;
        }
        // Without timers a frame never reads shorter than the screen's refresh.
        let (most, least) = if timed { (BUDGET_MS, BUDGET_MS * 0.84) } else { (21.0, 17.6) };
        let was = self.k;
        if self.ms > most {
            let want = if timed { self.k * (BUDGET_MS * 0.92 / self.ms).sqrt() } else { self.k * 0.97 };
            self.tried = Some((self.k, Instant::now()));
            // Two steps in a hundred, more only when it is far too slow.
            self.k = want.max(self.k * if self.ms > most * 1.5 { 0.93 } else { 0.98 }).max(floor);
            self.stuck = if was <= floor { self.stuck + self.wait.0 } else { 0.0 };
            if self.stuck > 25.0 && self.ms > most * 1.8 {
                STRAINED.store(true, Ordering::Relaxed);
            }
        } else if self.ms < least {
            let next = (self.k * 1.01).min(top);
            let burnt = !timed && self.tried.is_some_and(|(k, at)| next >= k * 0.99 && at.elapsed().as_secs() < 45);
            if !burnt {
                self.k = next;
            }
            self.stuck = 0.0;
        }
        self.wait = (0.0, 0);
        self.k
    }
}

/* ---------- GPU clock ---------- */

/// The passes that are timed, in order.
#[derive(Clone, Copy)]
pub enum Slot {
    Near,
    Far,
    Refl,
    Main,
    Ao,
    Upscale,
    Glow,
    Shafts,
}
const SLOTS: usize = 8;
const SLOT_NAMES: [&str; SLOTS] = ["near", "far", "refl", "main", "ao", "upscale", "glow", "shafts"];

const FREE: u8 = 0;
const COPIED: u8 = 1;
const WAITING: u8 = 2;
const READY: u8 = 3;

struct Reading {
    buf: wgpu::Buffer,
    state: Arc<AtomicU8>,
    slots: u32,
}

struct Clock {
    set: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    readings: Vec<Reading>,
    period: f32,
    now: Option<usize>,
    used: u32,
    each: [f32; SLOTS],
    total: Option<f32>,
}

impl Clock {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Option<Self> {
        if !device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
            return None;
        }
        let size = SLOTS as u64 * 256;
        let buffer = |usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some("gpu clock"), size, usage, mapped_at_creation: false });
        Some(Self {
            set: device.create_query_set(&wgpu::QuerySetDescriptor { label: Some("gpu clock"), ty: wgpu::QueryType::Timestamp, count: SLOTS as u32 * 2 }),
            resolve: buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
            readings: (0..4)
                .map(|_| Reading { buf: buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ), state: Arc::new(AtomicU8::new(FREE)), slots: 0 })
                .collect(),
            period: queue.get_timestamp_period(),
            now: None,
            used: 0,
            each: [0.0; SLOTS],
            total: None,
        })
    }

    /// Collect finished readings and pick a buffer for this frame.
    fn begin(&mut self) {
        for r in &self.readings {
            match r.state.load(Ordering::Acquire) {
                COPIED => {
                    let s = r.state.clone();
                    s.store(WAITING, Ordering::Release);
                    r.buf.map_async(wgpu::MapMode::Read, .., move |ok| s.store(if ok.is_ok() { READY } else { FREE }, Ordering::Release));
                }
                READY => {
                    if let Ok(view) = r.buf.get_mapped_range(..) {
                        let (mut lo, mut hi) = (u64::MAX, 0);
                        self.each = [0.0; SLOTS];
                        for k in (0..SLOTS).filter(|k| r.slots & (1 << k) != 0) {
                            let at = |o: usize| u64::from_le_bytes(view[k * 256 + o..k * 256 + o + 8].try_into().unwrap_or_default());
                            let (a, b) = (at(0), at(8));
                            if a == 0 || b <= a {
                                continue;
                            }
                            self.each[k] = (b - a) as f32 * self.period / 1e6;
                            (lo, hi) = (lo.min(a), hi.max(b));
                        }
                        self.total = (hi > lo).then(|| (hi - lo) as f32 * self.period / 1e6).filter(|ms| *ms < 5000.0);
                    }
                    r.buf.unmap();
                    r.state.store(FREE, Ordering::Release);
                }
                _ => {}
            }
        }
        self.now = self.readings.iter().position(|r| r.state.load(Ordering::Acquire) == FREE);
        self.used = 0;
    }

    fn end(&mut self, encoder: &mut wgpu::CommandEncoder) {
        let Some(k) = self.now.filter(|_| self.used != 0) else { return };
        for s in (0..SLOTS as u32).filter(|s| self.used & (1 << s) != 0) {
            encoder.resolve_query_set(&self.set, s * 2..s * 2 + 2, &self.resolve, u64::from(s) * 256);
        }
        let r = &mut self.readings[k];
        encoder.copy_buffer_to_buffer(&self.resolve, 0, &r.buf, 0, SLOTS as u64 * 256);
        r.slots = self.used;
        r.state.store(COPIED, Ordering::Release);
    }
}

/* ---------- targets ---------- */

/// What the scene is drawn into: targets for the largest size it may have,
/// and the size it has now, from their top left corner.
pub struct Scene {
    pub full: [u32; 2],
    pub size: [u32; 2],
    pub msaa: Option<wgpu::TextureView>,
    pub color: wgpu::TextureView,
    pub depth: wgpu::TextureView,
    ao_raw: wgpu::TextureView,
    ao: wgpu::TextureView,
    shafts: wgpu::TextureView,
    glow: Vec<wgpu::TextureView>,
    ao_bind: wgpu::BindGroup,
    blur_bind: wgpu::BindGroup,
    shaft_bind: wgpu::BindGroup,
    /// By which history texture is being written.
    upscale_bind: [wgpu::BindGroup; 2],
    glow_first: [wgpu::BindGroup; 2],
    glow_down: Vec<wgpu::BindGroup>,
    glow_up: Vec<wgpu::BindGroup>,
    final_bind: [wgpu::BindGroup; 2],
}

/// The picture at the window's own size, kept from frame to frame.
struct Out {
    size: [u32; 2],
    history: [wgpu::TextureView; 2],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    scene: [f32; 4],
    out: [f32; 4],
    jit: [f32; 4],
    lens: [f32; 4],
    on: [f32; 4],
}

pub struct Post {
    params: wgpu::Buffer,
    globals: wgpu::Buffer,
    sampler: wgpu::Sampler,
    compare: wgpu::Sampler,
    shadow_far: wgpu::TextureView,
    ao: wgpu::RenderPipeline,
    ao_blur: wgpu::RenderPipeline,
    upscale: wgpu::RenderPipeline,
    glow_first: wgpu::RenderPipeline,
    glow_down: wgpu::RenderPipeline,
    glow_up: wgpu::RenderPipeline,
    shafts: wgpu::RenderPipeline,
    last: wgpu::RenderPipeline,
    out: Option<Out>,
    pub scene: Option<Scene>,
    governor: Governor,
    clock: Option<Clock>,
    frame: u32,
    /// Last frame left a picture and occlusion to build on.
    warm: bool,
    q: Quality,
    /// Handed to the lighting: last frame's occlusion, or plain white.
    feed_layout: wgpu::BindGroupLayout,
    white: wgpu::BindGroup,
    feed: Option<wgpu::BindGroup>,
    jitter: [f32; 2],
    /// Part of the occlusion the last frame drew on.
    part: [f32; 2],
}

pub fn view(device: &wgpu::Device, label: &str, size: [u32; 2], format: wgpu::TextureFormat, samples: u32, usage: wgpu::TextureUsages) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width: size[0].max(1), height: size[1].max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: samples,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

fn bind(device: &wgpu::Device, pipe: &wgpu::RenderPipeline, entries: &[(u32, wgpu::BindingResource<'_>)]) -> wgpu::BindGroup {
    let entries: Vec<_> = entries.iter().map(|(binding, r)| wgpu::BindGroupEntry { binding: *binding, resource: r.clone() }).collect();
    device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("post"), layout: &pipe.get_bind_group_layout(0), entries: &entries })
}

fn halton(mut i: u32, base: u32) -> f32 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 {
        f /= base as f32;
        r += f * (i % base) as f32;
        i /= base;
    }
    r
}

/// The lighting's second bind group: what the last frame hands on.
pub fn feed_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("frame feedback"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
            count: None,
        }],
    })
}

pub fn feed_group(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, tex: &wgpu::TextureView) -> wgpu::BindGroup {
    let entries = [wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(tex) }];
    device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("feedback"), layout, entries: &entries })
}

impl Post {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, screen: wgpu::TextureFormat, globals: &wgpu::Buffer, sampler: &wgpu::Sampler, compare: &wgpu::Sampler, shadow_far: &wgpu::TextureView, feed_layout: wgpu::BindGroupLayout) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("post"), source: wgpu::ShaderSource::Wgsl({
            let text = crate::tour::text("post.wgsl", include_str!("post.wgsl"));
            if samples() == 1 { text.replace("texture_depth_multisampled_2d", "texture_depth_2d").replace("const LITE: bool = false;", "const LITE: bool = true;").into() } else { text }
        }) });
        let pipe = |entry: &str, format: wgpu::TextureFormat, blend: Option<wgpu::BlendState>| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(entry),
                layout: None,
                vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let one = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
        // 1.0 and 0.0 as half floats: open, and a depth that never matches.
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("no occlusion"),
            size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: AO,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(tex.as_image_copy(), &[0x00, 0x3c, 0, 0], wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4), rows_per_image: Some(1) }, tex.size());
        let white = feed_group(device, &feed_layout, &tex.create_view(&Default::default()));
        Self {
            params: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("post"),
                size: std::mem::size_of::<Params>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            globals: globals.clone(),
            sampler: sampler.clone(),
            compare: compare.clone(),
            shadow_far: shadow_far.clone(),
            ao: pipe("fs_ao", AO, None),
            ao_blur: pipe("fs_ao_blur", AO, None),
            upscale: pipe("fs_upscale", COLOR, None),
            glow_first: pipe("fs_bloom_first", COLOR, None),
            glow_down: pipe("fs_bloom_down", COLOR, None),
            glow_up: pipe("fs_bloom_up", COLOR, Some(wgpu::BlendState { color: one, alpha: one })),
            shafts: pipe("fs_shafts", SHAFT, None),
            last: pipe("fs_final", screen, None),
            out: None,
            scene: None,
            governor: Governor::new(),
            clock: Clock::new(device, queue),
            frame: 0,
            warm: false,
            q: Quality::of(2),
            feed_layout,
            white,
            feed: None,
            jitter: [0.0; 2],
            part: [1.0; 2],
        }
    }

    /// Settle this frame's sizes for a window of `size` pixels.
    pub fn begin(&mut self, device: &wgpu::Device, size: [u32; 2], level: u8) {
        self.q = Quality::of(level);
        if let Some(c) = &mut self.clock {
            c.begin();
        }
        let gpu = self.clock.as_ref().and_then(|c| c.total);
        if crate::meter::on() {
            if let Some(c) = &self.clock {
                crate::meter::gpu(c.total.unwrap_or(0.0), SLOT_NAMES.iter().copied().zip(c.each));
            }
        }
        let k = self.governor.scale(size, &self.q, gpu, self.clock.is_some());
        self.frame = self.frame.wrapping_add(1);
        if self.out.as_ref().is_none_or(|o| o.size != size) {
            let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
            self.out = Some(Out { size, history: std::array::from_fn(|_| view(device, "history", size, COLOR, 1, usage)) });
            self.scene = None;
            self.warm = false;
        }
        let even = |k: f32| size.map(|v| (((v as f32 * k / 2.0).round() as u32) * 2).clamp(2, v.next_multiple_of(2)));
        let full = even(self.governor.pinned.unwrap_or(1.0).max(top_scale(size, &self.q)));
        if self.scene.as_ref().is_none_or(|s| s.full != full) {
            self.scene = Some(self.make_scene(device, full));
            self.feed = None;
        }
        if let Some(s) = &mut self.scene {
            self.part = [0, 1].map(|a| s.size[a].div_ceil(2) as f32 / full[a].div_ceil(2) as f32);
            s.size = [0, 1].map(|a| even(k)[a].min(full[a]));
        }
    }

    /// The part of last frame's occlusion that holds anything, and of the
    /// targets that this frame is drawn on.
    pub fn part(&self) -> [f32; 2] {
        self.part
    }

    fn make_scene(&self, device: &wgpu::Device, size: [u32; 2]) -> Scene {
        let out = self.out.as_ref().expect("made first");
        let (draw, read) = (wgpu::TextureUsages::RENDER_ATTACHMENT, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING);
        let part = |n: u32| size.map(|v| v.div_ceil(n));
        let color = view(device, "scene", size, COLOR, 1, read);
        let depth = view(device, "scene depth", size, DEPTH, samples(), read);
        let ao_raw = view(device, "occlusion raw", part(2), AO, 1, read);
        let ao = view(device, "occlusion", part(2), AO, 1, read);
        let shafts = view(device, "shafts", part(4), SHAFT, 1, read);
        let glow: Vec<_> = (0..GLOW_LEVELS).map(|n| view(device, "glow", part(2 << n), COLOR, 1, read)).collect();
        use wgpu::BindingResource::{Sampler, TextureView as Tex};
        let (g, p) = (self.globals.as_entire_binding(), self.params.as_entire_binding());
        let lin = Sampler(&self.sampler);
        let one = |pipe: &wgpu::RenderPipeline, t: &wgpu::TextureView| bind(device, pipe, &[(2, lin.clone()), (3, Tex(t))]);
        Scene {
            full: size,
            size,
            msaa: (samples() > 1).then(|| view(device, "scene msaa", size, COLOR, samples(), draw | wgpu::TextureUsages::TRANSIENT_ATTACHMENT)),
            ao_bind: bind(device, &self.ao, &[(1, p.clone()), (6, Tex(&depth))]),
            blur_bind: bind(device, &self.ao_blur, &[(1, p.clone()), (3, Tex(&ao_raw))]),
            shaft_bind: bind(device, &self.shafts, &[(0, g.clone()), (1, p.clone()), (6, Tex(&depth)), (7, Tex(&self.shadow_far)), (8, Sampler(&self.compare))]),
            upscale_bind: [0, 1].map(|k| bind(device, &self.upscale, &[(0, g.clone()), (1, p.clone()), (2, lin.clone()), (3, Tex(&color)), (4, Tex(&out.history[1 - k])), (6, Tex(&depth))])),
            glow_first: [0, 1].map(|k| one(&self.glow_first, &out.history[k])),
            glow_down: glow.windows(2).map(|w| one(&self.glow_down, &w[0])).collect(),
            glow_up: glow[1..].iter().map(|t| one(&self.glow_up, t)).collect(),
            final_bind: [0, 1].map(|k| bind(device, &self.last, &[(0, g.clone()), (1, p.clone()), (2, lin.clone()), (3, Tex(&out.history[k])), (4, Tex(&glow[0])), (5, Tex(&shafts))])),
            color,
            depth,
            ao_raw,
            ao,
            shafts,
            glow,
        }
    }

    /// A map was loaded: the next few frames say nothing about the card.
    pub fn loaded(&mut self) {
        self.governor.skip = self.governor.skip.max(8);
    }

    /// Counts frames, for noise that averages out over them.
    pub fn frame(&self) -> f32 {
        (self.frame % 64) as f32
    }

    pub fn size(&self) -> [u32; 2] {
        self.scene.as_ref().map_or([1, 1], |s| s.size)
    }
    pub fn full(&self) -> [u32; 2] {
        self.scene.as_ref().map_or([1, 1], |s| s.full)
    }

    /// This frame's shift of the scene, as clip-space offsets.
    pub fn jitter(&mut self) -> [f32; 2] {
        let s = self.size();
        let ratio = self.out.as_ref().map_or(1.0, |o| o.size[1] as f32 / s[1] as f32);
        let phases = if ratio < 1.1 { 8 } else if ratio < 1.6 { 16 } else { 32 };
        let k = self.frame % phases + 1;
        let j = [halton(k, 2) - 0.5, halton(k, 3) - 0.5];
        self.jitter = j;
        [j[0] * 2.0 / s[0] as f32, -j[1] * 2.0 / s[1] as f32]
    }

    /// Fill in the numbers the passes below share. `lens`: tangent of half the
    /// view across and up. `cut`: the camera jumped, so forget the last frame.
    pub fn params(&mut self, queue: &wgpu::Queue, lens: [f32; 2], cut: bool, haze: f32) {
        let (s, o) = (self.size(), self.out.as_ref().map_or([1, 1], |o| o.size));
        if cut {
            self.warm = false;
        }
        let dims = |v: [u32; 2]| [v[0] as f32, v[1] as f32, 1.0 / v[0] as f32, 1.0 / v[1] as f32];
        let flag = |b: bool| f32::from(u8::from(b));
        let ratio = o[1] as f32 / s[1] as f32;
        let p = Params {
            scene: dims(s),
            out: dims(o),
            jit: [self.jitter[0], self.jitter[1], flag(self.warm), self.frame()],
            lens: [lens[0], lens[1], (0.085 + (ratio - 1.0) * 0.08).min(0.14), 0.0],
            on: [flag(self.q.ao), flag(self.q.bloom), if self.q.shafts { haze * 0.12 } else { 0.0 }, 0.0],
        };
        queue.write_buffer(&self.params, 0, bytemuck::bytes_of(&p));
    }

    /// Last frame's occlusion for the lighting to read.
    pub fn feed(&self) -> &wgpu::BindGroup {
        self.feed.as_ref().filter(|_| self.warm).unwrap_or(&self.white)
    }
    pub fn no_feed(&self) -> &wgpu::BindGroup {
        &self.white
    }

    pub fn time(&mut self, slot: Slot) {
        if let Some(c) = &mut self.clock {
            c.used |= 1 << slot as u32;
        }
    }
    pub fn stamps(&self, slot: Slot) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        self.stamp(slot, true, true)
    }
    fn stamp(&self, slot: Slot, start: bool, end: bool) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        let c = self.clock.as_ref().filter(|c| c.now.is_some() && (start || end))?;
        let k = slot as u32 * 2;
        Some(wgpu::RenderPassTimestampWrites { query_set: &c.set, beginning_of_pass_write_index: start.then_some(k), end_of_pass_write_index: end.then_some(k + 1) })
    }

    fn pass(encoder: &mut wgpu::CommandEncoder, label: &str, to: &wgpu::TextureView, pipe: &wgpu::RenderPipeline, group: &wgpu::BindGroup, keep: bool, stamps: Option<wgpu::RenderPassTimestampWrites<'_>>, part: Option<[u32; 2]>) {
        let load = if keep { wgpu::LoadOp::Load } else { wgpu::LoadOp::Clear(wgpu::Color::BLACK) };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some(label),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: to, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } })],
            depth_stencil_attachment: None,
            timestamp_writes: stamps,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(pipe);
        pass.set_bind_group(0, group, &[]);
        if let Some([w, h]) = part {
            pass.set_viewport(0.0, 0.0, w as f32, h as f32, 0.0, 1.0);
        }
        pass.draw(0..3, 0..1);
    }

    /// Everything after the scene is drawn, up to the picture `paint` shows.
    pub fn run(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, haze: bool) {
        let w = (self.frame & 1) as usize;
        self.time(Slot::Upscale);
        if self.q.ao {
            self.time(Slot::Ao);
        }
        if self.q.bloom {
            self.time(Slot::Glow);
        }
        let shafts = self.q.shafts && haze;
        if shafts {
            self.time(Slot::Shafts);
        }
        let (Some(s), Some(o)) = (&self.scene, &self.out) else { return };
        let half = s.size.map(|v| v.div_ceil(2));
        if self.q.ao {
            Self::pass(encoder, "occlusion", &s.ao_raw, &self.ao, &s.ao_bind, false, self.stamp(Slot::Ao, true, false), Some(half));
            Self::pass(encoder, "occlusion blur", &s.ao, &self.ao_blur, &s.blur_bind, false, self.stamp(Slot::Ao, false, true), Some(half));
        }
        Self::pass(encoder, "upscale", &o.history[w], &self.upscale, &s.upscale_bind[w], false, self.stamps(Slot::Upscale), None);
        if self.q.bloom {
            Self::pass(encoder, "glow", &s.glow[0], &self.glow_first, &s.glow_first[w], false, self.stamp(Slot::Glow, true, false), None);
            for (k, group) in s.glow_down.iter().enumerate() {
                Self::pass(encoder, "glow down", &s.glow[k + 1], &self.glow_down, group, false, None, None);
            }
            for (k, group) in s.glow_up.iter().enumerate().rev() {
                Self::pass(encoder, "glow up", &s.glow[k], &self.glow_up, group, true, self.stamp(Slot::Glow, false, k == 0), None);
            }
        }
        if shafts {
            Self::pass(encoder, "shafts", &s.shafts, &self.shafts, &s.shaft_bind, false, self.stamps(Slot::Shafts), None);
        }
        if self.q.ao && self.feed.is_none() {
            self.feed = Some(feed_group(device, &self.feed_layout, &s.ao));
        } else if !self.q.ao {
            self.feed = None;
        }
        self.warm = true;
        if let Some(c) = &mut self.clock {
            c.end(encoder);
        }
    }

    pub fn paint(&self, pass: &mut wgpu::RenderPass<'static>) {
        let Some(s) = &self.scene else { return };
        pass.set_pipeline(&self.last);
        pass.set_bind_group(0, &s.final_bind[(self.frame & 1) as usize], &[]);
        pass.draw(0..3, 0..1);
    }
}
