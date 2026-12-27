//! Which graphics setting suits this machine. The first start, and "Auto" on
//! the Options screen, draws a small picture off screen a few times, some
//! layers deep and full of looks at a texture like the ground is, and goes by
//! how long that takes, what kind of card it is and the machine's memory.

use eframe::egui_wgpu::{self, wgpu};
use std::time::{Duration, Instant};

const SIDE: u32 = 1024;
const LAYERS: u32 = 6;
/// Layers of the test picture that cost as much as one pixel of a finished
/// frame, and how many million pixels a frame has, by setting.
const COST: [(f32, f32); 4] = [(2.5, 1.3), (6.0, 2.1), (6.5, 3.7), (6.5, 8.4)];
const BUDGET_MS: f32 = 13.5;

const TEXT: &str = "
@group(0) @binding(0) var t: texture_2d<f32>;
@group(0) @binding(1) var s: sampler;
struct V { @builtin(position) p: vec4<f32>, @location(0) k: f32 };
@vertex fn vs(@builtin(vertex_index) k: u32, @builtin(instance_index) n: u32) -> V {
  let uv = vec2(f32((k << 1u) & 2u), f32(k & 2u));
  return V(vec4(uv * 2.0 - 1.0, 0.0, 1.0), f32(n));
}
@fragment fn fs(i: V) -> @location(0) vec4<f32> {
  var c = vec4(0.0);
  var at = i.p.xy / 700.0 + i.k * 0.37;
  for (var k = 0; k < 12; k++) {
    let a = textureSampleLevel(t, s, at, 0.0);
    at = at * 1.07 + a.xy * 0.02;
    c += pow(a + 0.1, vec4(1.7)) + sin(a.wzyx * 3.0) * 0.1;
  }
  return vec4(c.rgb / 12.0, 0.5);
}";

/// Nanoseconds the card takes for one pixel of one layer.
fn measure(device: &wgpu::Device, queue: &wgpu::Queue) -> Option<f32> {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("gauge"), source: wgpu::ShaderSource::Wgsl(TEXT.into()) });
    let format = wgpu::TextureFormat::Rgba16Float;
    let pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("gauge"),
        layout: None,
        vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        // Blended, or a card that sorts first would paint the top layer only.
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState::ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })],
        }),
        multiview_mask: None,
        cache: None,
    });
    let n = 256;
    let noise = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("gauge noise"),
        size: wgpu::Extent3d { width: n, height: n, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let mut r = 1u32;
    let px: Vec<u8> = std::iter::repeat_with(|| {
        r = r.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (r >> 24) as u8
    })
    .take((n * n * 4) as usize)
    .collect();
    queue.write_texture(noise.as_image_copy(), &px, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(n * 4), rows_per_image: Some(n) }, noise.size());
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor { address_mode_u: wgpu::AddressMode::Repeat, address_mode_v: wgpu::AddressMode::Repeat, mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("gauge"),
        layout: &pipe.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&noise.create_view(&Default::default())) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&sampler) },
        ],
    });
    let to = crate::post::view(device, "gauge", [SIDE, SIDE], format, 1, wgpu::TextureUsages::RENDER_ATTACHMENT);
    let round = |layers: u32| {
        let t = Instant::now();
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("gauge"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &to, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&pipe);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..layers);
        }
        queue.submit([encoder.finish()]);
        device.poll(wgpu::PollType::wait_indefinitely()).ok()?;
        Some(t.elapsed())
    };
    round(1)?;
    // A card wakes up from its rest within a few rounds.
    let (t0, mut best) = (Instant::now(), Duration::MAX);
    for _ in 0..16 {
        best = best.min(round(LAYERS)?);
        if t0.elapsed() > Duration::from_millis(90) {
            break;
        }
    }
    Some(best.as_secs_f32() * 1e9 / (SIDE * SIDE * LAYERS) as f32)
}

/// The machine's memory in GB, where it is easy to ask for.
fn memory() -> Option<f32> {
    #[cfg(target_os = "linux")]
    {
        let text = std::fs::read_to_string("/proc/meminfo").ok()?;
        return Some(text.lines().find(|l| l.starts_with("MemTotal"))?.split_whitespace().nth(1)?.parse::<f32>().ok()? / 1048576.0);
    }
    #[cfg(target_os = "macos")]
    {
        let out = std::process::Command::new("/usr/sbin/sysctl").args(["-n", "hw.memsize"]).output().ok()?;
        return Some(String::from_utf8(out.stdout).ok()?.trim().parse::<f32>().ok()? / 1073741824.0);
    }
    #[allow(unreachable_code)]
    None
}

/// Little memory for a game and the system: nothing is to be kept twice.
pub fn tight() -> bool {
    static GB: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    GB.get_or_init(memory).is_some_and(|gb| gb < 10.0)
}

fn pick(info: &wgpu::AdapterInfo, ns: Option<f32>, gb: Option<f32>) -> u8 {
    if info.device_type == wgpu::DeviceType::Cpu {
        return 0;
    }
    let own = info.device_type == wgpu::DeviceType::DiscreteGpu;
    let Some(ns) = ns else { return if own { 2 } else { 1 } };
    // The governor in post.rs may take up to half of the pixels off a scene
    // that is too much for a moment; the largest setting has to fit as it is.
    let fits = |k: usize, share: f32| ns * COST[k].0 * COST[k].1 * share <= BUDGET_MS;
    let level = if own && fits(3, 1.0) { 3 } else { (1..=2).rev().find(|&k| fits(k, 0.65)).unwrap_or(0) as u8 };
    // Pictures and battle share this memory.
    if !own && gb.is_some_and(|gb| gb < 6.0) { level.min(1) } else { level }
}

/// Settle the setting for this card, unless the player has chosen one or it
/// was done before. Costs nothing once settled.
pub fn settle(rs: &egui_wgpu::RenderState) {
    let mut p = crate::prefs::get();
    if p.own_graphics || p.card != 0 && p.card == CARD.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    let info = rs.adapter.get_info();
    let card = info.name.bytes().fold(2_166_136_261u32, |h, b| (h ^ u32::from(b)).wrapping_mul(16_777_619)).max(1);
    CARD.store(card, std::sync::atomic::Ordering::Relaxed);
    if p.card == card {
        return;
    }
    let (ns, gb) = (measure(&rs.device, &rs.queue), memory());
    p.graphics = pick(&info, ns, gb);
    p.card = card;
    eprintln!(
        "graphics: {} for {} ({:?}, {:?}): {:.2} ns to a pixel, {:.0} GB of memory",
        ["Low", "Medium", "High", "Ultra"][usize::from(p.graphics)], info.name, info.device_type, info.backend, ns.unwrap_or(0.0), gb.unwrap_or(0.0)
    );
    crate::prefs::set(p);
}
static CARD: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Back in the menu after a match the card could not keep up with even at the
/// smallest scene: a setting lower, if the choice was ours.
pub fn relent() {
    use std::sync::atomic::Ordering::Relaxed;
    if !crate::post::STRAINED.load(Relaxed) {
        return;
    }
    crate::post::STRAINED.store(false, Relaxed);
    let mut p = crate::prefs::get();
    if !p.own_graphics && p.graphics > 0 {
        p.graphics -= 1;
        eprintln!("graphics: too slow in the last match, one setting lower");
        crate::prefs::set(p);
    }
}
