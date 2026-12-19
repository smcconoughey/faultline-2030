//! 3D battlefield: the browser game's terrain, water and models drawn with
//! wgpu (shaders in shader.wgsl), lit by the biome's sun, sky and
//! hemisphere light, with a sun shadow map and fog of war.
//!
//! The scene renders into an offscreen 4x MSAA target during egui's prepare
//! step and is copied into egui's pass, so nothing here depends on how egui
//! sets up its own pass.
use crate::assets3d::{self, Models, World};
use eframe::egui::{self, Pos2, Rect};
use eframe::egui_wgpu::{self, wgpu, CallbackResources, CallbackTrait, ScreenDescriptor};
use glam::{Mat4, Vec3, Vec4};
use std::sync::Arc;
use wgpu::util::DeviceExt;

const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const MSAA: u32 = 4;
const SHADOW: u32 = 2048;

/// One model part drawn once: its transform and material.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Inst {
    pub m: [[f32; 4]; 4],
    /// Team colour (linear), build cut height.
    pub team: [f32; 4],
    /// Camo paint A (linear), camo scale.
    pub pa: [f32; 4],
    /// Camo paint B, dust amount.
    pub pb: [f32; 4],
    /// Camo paint C, muzzle flash.
    pub pc: [f32; 4],
    /// Tint, mode (0 model, 1 foliage, 3 building with photo concrete).
    pub tint: [f32; 4],
    /// Dust colour, photo concrete amount.
    pub dust: [f32; 4],
}

impl Inst {
    pub fn new(m: Mat4) -> Self {
        Self {
            m: m.to_cols_array_2d(),
            team: [1.0, 1.0, 1.0, 1e4],
            pa: [0.5, 0.5, 0.5, 0.55],
            pb: [0.4, 0.4, 0.4, 0.5],
            pc: [0.3, 0.3, 0.3, 0.0],
            tint: [1.0, 1.0, 1.0, 0.0],
            dust: [0.5, 0.45, 0.38, 0.0],
        }
    }
}

/// A part to draw: index into `Models::flat`.
#[derive(Clone, Copy)]
pub struct Draw {
    pub part: u32,
    pub inst: Inst,
}

/// A camera orbiting a ground point.
#[derive(Clone, Copy)]
pub struct Camera {
    pub view_proj: Mat4,
    inverse: Mat4,
    rect: Rect,
    eye: Vec3,
    pub target: Vec3,
    pub distance: f32,
}

impl Camera {
    /// The browser game's camera (`updCamera` in render.js): orbit `target`
    /// at `distance`, turned by `yaw`, tilted `pitch` radians above the
    /// horizon, with a vertical field of view of `fov` degrees.
    pub fn orbit(rect: Rect, target: Vec3, distance: f32, yaw: f32, pitch: f32, fov: f32) -> Self {
        let (cp, sp) = (pitch.cos(), pitch.sin());
        let eye = target + Vec3::new(yaw.sin() * cp, sp, yaw.cos() * cp) * distance;
        let view = Mat4::look_at_rh(eye, target, Vec3::Y);
        let aspect = (rect.width() / rect.height().max(1.0)).max(0.1);
        let proj = Mat4::perspective_rh(fov.to_radians(), aspect, 2.0, 1400.0);
        let view_proj = proj * view;
        Self { view_proj, inverse: view_proj.inverse(), rect, eye, target, distance }
    }

    pub fn eye(&self) -> Vec3 {
        self.eye
    }

    /// Where the four corners of the view meet the level `y`: (x, z) each,
    /// in order round the edge.
    pub fn footprint(&self, y: f32) -> [glam::Vec2; 4] {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(nx, ny)| {
            let at = |z: f32| {
                let p = self.inverse * Vec4::new(nx, ny, z, 1.0);
                p.truncate() / p.w
            };
            let (near, far) = (at(0.0), at(1.0));
            let dir = far - near;
            // A ray at or above the horizon never lands: stop it far out.
            let t = if dir.y < -1e-4 { ((y - near.y) / dir.y).clamp(0.0, 1.0) } else { 1.0 };
            let p = near + dir * t;
            glam::Vec2::new(p.x, p.z)
        })
    }

    /// Screen position of a world point, if it is in front of the camera.
    pub fn project(&self, p: Vec3) -> Option<Pos2> {
        let c = self.view_proj * p.extend(1.0);
        if c.w <= 0.0 {
            return None;
        }
        let n = c.truncate() / c.w;
        Some(Pos2::new(
            self.rect.left() + (n.x + 1.0) * 0.5 * self.rect.width(),
            self.rect.top() + (1.0 - n.y) * 0.5 * self.rect.height(),
        ))
    }

    /// Where the view ray through a screen point meets the ground.
    pub fn pick(&self, pos: Pos2, height: impl Fn(f32, f32) -> f32) -> Option<(f32, f32)> {
        let nx = (pos.x - self.rect.left()) / self.rect.width() * 2.0 - 1.0;
        let ny = 1.0 - (pos.y - self.rect.top()) / self.rect.height() * 2.0;
        let unproject = |z: f32| {
            let p = self.inverse * Vec4::new(nx, ny, z, 1.0);
            p.truncate() / p.w
        };
        let near = unproject(0.0);
        let far = unproject(1.0);
        let dir = (far - near).normalize();
        let mut t = 0.0;
        let mut last = near;
        for _ in 0..4000 {
            let p = near + dir * t;
            if p.y <= height(p.x, p.z) {
                let (mut a, mut b) = (last, p);
                for _ in 0..12 {
                    let m = (a + b) * 0.5;
                    if m.y <= height(m.x, m.z) {
                        b = m;
                    } else {
                        a = m;
                    }
                }
                return Some((b.x, b.z));
            }
            last = p;
            t += 0.5;
        }
        None
    }
}

/// Everything one frame needs.
pub struct Frame {
    pub camera: Camera,
    pub world: Arc<World>,
    pub map_id: String,
    /// Fog-of-war brightness grid (size x size), with a version to skip uploads.
    pub fow: (u64, Arc<Vec<u8>>, u32),
    /// Tracks pressed into the ground, the same way.
    pub trail: (u64, Arc<Vec<u8>>, u32),
    /// Where loose ground cover piles up.
    pub drift: (u64, Arc<Vec<u8>>, u32),
    pub draws: Vec<Draw>,
    /// Ground units: also drawn as an x-ray silhouette where a building or
    /// scenery hides them.
    pub units: Vec<Draw>,
    pub ghosts: Vec<Draw>,
    pub sprites: Vec<crate::fx::Sprite>,
    pub time: f32,
    pub shadows: bool,
    /// Ground levelled under buildings, when any is.
    pub relief: Option<Arc<crate::pads::Relief>>,
    /// The match's ground (fallen and cleared trees, broken rock), when
    /// there is a match.
    pub ground: Option<Arc<crate::ground::Ground>>,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Globals {
    vp: [[f32; 4]; 4],
    svp: [[f32; 4]; 4],
    eye: [f32; 4],
    sun: [f32; 4],
    sun_col: [f32; 4],
    hemi_sky: [f32; 4],
    hemi_gnd: [f32; 4],
    env_top: [f32; 4],
    env_hor: [f32; 4],
    env_gnd: [f32; 4],
    fog: [f32; 4],
    misc: [f32; 4],
    shallow: [f32; 4],
    deep: [f32; 4],
    tri: [f32; 4],
    tints: [[f32; 4]; 6],
    /// Colour grade: shadow tint (sRGB) + saturation, highlight tint + contrast.
    grade_a: [f32; 4],
    grade_b: [f32; 4],
    /// Cloud shadows: coverage, darkness, 1 / size, wind speed.
    cloud: [f32; 4],
    /// Low mist: sRGB colour, strength.
    haze: [f32; 4],
    /// Ground colour patches: linear colour, strength.
    patch: [f32; 4],
    /// Loose ground cover: kind (`weather::Cover`), amount.
    cover: [f32; 4],
    /// Fallen-leaf colours (linear).
    leaf_a: [f32; 4],
    leaf_b: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct TerrVertex {
    pos: [f32; 4],
    nrm: [f32; 4],
}

struct Target {
    size: [u32; 2],
    msaa: wgpu::TextureView,
    color: wgpu::TextureView,
    depth: wgpu::TextureView,
    blit: wgpu::BindGroup,
}

struct MapRes {
    id: String,
    world: Arc<World>,
    terrain: (wgpu::Buffer, wgpu::Buffer, u32),
    skirt: (wgpu::Buffer, u32),
    water: (wgpu::Buffer, u32),
    group: wgpu::BindGroup,
    /// Trees, rocks and clutter: one instance buffer, drawn by part ranges.
    scenery: Option<(wgpu::Buffer, Vec<(u32, u32, u32)>)>,
    /// Scenery as the map placed it, and which of it may be cleared or
    /// moved when the ground under it is levelled (not the town).
    scenery_src: Vec<(Inst, bool)>,
    /// Trees and rocks as the match has left them (see `ground.rs`).
    live: Live,
    heights: Tex,
    splat: Tex,
    relief: u64,
    base: Globals,
}

/// What each scenery instance is, trees as placed and how they now stand.
struct Live {
    meta: Vec<crate::ground::Meta>,
    trees: Vec<crate::ground::Tree>,
    poses: Vec<crate::ground::Pose>,
    /// The map's own blocker codes (rock a dozer broke up is hidden).
    orig: Vec<u8>,
    rev: Option<u32>,
    blk: Vec<u8>,
    fallen: std::collections::BTreeMap<u32, faultline_core::terrain::Fall>,
    /// Trees coming down: tree, from, to, start time.
    anims: Vec<(u32, crate::ground::Pose, crate::ground::Pose, f32)>,
}

struct Tex {
    tex: wgpu::Texture,
    view: wgpu::TextureView,
}

pub struct Resources {
    terrain_pipe: wgpu::RenderPipeline,
    water_pipe: wgpu::RenderPipeline,
    model_pipe: wgpu::RenderPipeline,
    ghost_pipe: wgpu::RenderPipeline,
    xray_pipe: wgpu::RenderPipeline,
    shadow_pipe: wgpu::RenderPipeline,
    fx_pipe: wgpu::RenderPipeline,
    sprites: Option<(wgpu::Buffer, u64)>,
    sprite_count: u32,
    blit_pipe: wgpu::RenderPipeline,
    blit_low: wgpu::RenderPipeline,
    main_layout: wgpu::BindGroupLayout,
    blit_layout: wgpu::BindGroupLayout,
    s_rep: wgpu::Sampler,
    s_clamp: wgpu::Sampler,
    s_cmp: wgpu::Sampler,
    uniform: wgpu::Buffer,
    shadow_group: wgpu::BindGroup,
    shadow_view: wgpu::TextureView,
    model_vb: wgpu::Buffer,
    model_ib: wgpu::Buffer,
    noise: Tex,
    skin: Tex,
    leaf: Tex,
    surf_a: Tex,
    surf_n: Tex,
    tri_a: Tex,
    tri_k: [f32; 3],
    fow: Option<(u32, u64, wgpu::Texture, wgpu::TextureView)>,
    trail: (u64, wgpu::Texture, wgpu::TextureView),
    drift: (u64, wgpu::Texture, wgpu::TextureView),
    map: Option<MapRes>,
    instances: Option<(wgpu::Buffer, u64)>,
    ranges: Vec<(u32, u32, u32)>,
    ghost_ranges: Vec<(u32, u32, u32)>,
    unit_ranges: Vec<(u32, u32, u32)>,
    target: Option<Target>,
}

/* ---------- textures ---------- */

/// Box-filtered mip chain of an RGBA8 image.
fn mip_chain(w: u32, h: u32, data: &[u8]) -> Vec<(u32, u32, Vec<u8>)> {
    let mut out = vec![(w, h, data.to_vec())];
    while out.last().is_some_and(|l| l.0 > 1 || l.1 > 1) {
        let (pw, ph, prev) = out.last().unwrap();
        let (nw, nh) = ((pw / 2).max(1), (ph / 2).max(1));
        let mut next = vec![0u8; (nw * nh * 4) as usize];
        for y in 0..nh {
            for x in 0..nw {
                for c in 0..4 {
                    let mut s = 0u32;
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let sx = (x * 2 + dx).min(pw - 1);
                        let sy = (y * 2 + dy).min(ph - 1);
                        s += prev[((sy * pw + sx) * 4 + c) as usize] as u32;
                    }
                    next[((y * nw + x) * 4 + c) as usize] = (s / 4) as u8;
                }
            }
        }
        out.push((nw, nh, next));
    }
    out
}

fn texture(device: &wgpu::Device, queue: &wgpu::Queue, label: &str, w: u32, h: u32, layers: u32, data: &[u8], format: wgpu::TextureFormat, mips: bool, array: bool) -> Tex {
    let chains: Vec<Vec<(u32, u32, Vec<u8>)>> = (0..layers as usize)
        .map(|l| {
            let layer = &data[l * (w * h * 4) as usize..(l + 1) * (w * h * 4) as usize];
            if mips {
                mip_chain(w, h, layer)
            } else {
                vec![(w, h, layer.to_vec())]
            }
        })
        .collect();
    let levels = chains[0].len() as u32;
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: layers },
        mip_level_count: levels,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (l, chain) in chains.iter().enumerate() {
        for (level, (lw, lh, px)) in chain.iter().enumerate() {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &tex,
                    mip_level: level as u32,
                    origin: wgpu::Origin3d { x: 0, y: 0, z: l as u32 },
                    aspect: wgpu::TextureAspect::All,
                },
                px,
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(lw * 4), rows_per_image: Some(*lh) },
                wgpu::Extent3d { width: *lw, height: *lh, depth_or_array_layers: 1 },
            );
        }
    }
    let view = tex.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(if array { wgpu::TextureViewDimension::D2Array } else { wgpu::TextureViewDimension::D2 }),
        ..Default::default()
    });
    Tex { tex, view }
}

/// The browser's `noiseTex()`: four channels of tiling value-noise fBm.
fn noise_rgba() -> Vec<u8> {
    let n = 256usize;
    let h = |x: f64, y: f64, s: f64| {
        let v = (x * 127.1 + y * 311.7 + s * 74.7).sin() * 43758.5453;
        v - v.floor()
    };
    let lerp = |a: f64, b: f64, t: f64| a + (b - a) * t;
    let vn = |x: f64, y: f64, per: f64, s: f64| {
        let (ix, iy) = (x.floor(), y.floor());
        let (fx, fy) = (x - ix, y - iy);
        let u = fx * fx * (3.0 - 2.0 * fx);
        let v = fy * fy * (3.0 - 2.0 * fy);
        let w = |a: f64, b: f64| h(((a % per) + per) % per, ((b % per) + per) % per, s);
        lerp(lerp(w(ix, iy), w(ix + 1.0, iy), u), lerp(w(ix, iy + 1.0), w(ix + 1.0, iy + 1.0), u), v)
    };
    let mut d = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            for c in 0..4 {
                let (mut s, mut a, mut per, mut t) = (0.0, 0.5, 8.0, 0.0);
                for o in 0..4 {
                    s += vn(x as f64 / n as f64 * per, y as f64 / n as f64 * per, per, (c * 13 + o) as f64) * a;
                    t += a;
                    a *= 0.5;
                    per *= 2.0;
                }
                d[(y * n + x) * 4 + c] = (s / t * 255.0) as u8;
            }
        }
    }
    d
}

/* ---------- pipelines ---------- */

pub fn install(render_state: &egui_wgpu::RenderState) {
    let device = &render_state.device;
    let queue = &render_state.queue;
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("battlefield"),
        source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
    });
    let blit_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("battlefield blit"),
        source: wgpu::ShaderSource::Wgsl(include_str!("blit.wgsl").into()),
    });
    let all = wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT;
    let tex_entry = |binding: u32, dim: wgpu::TextureViewDimension| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: all,
        ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: dim, multisampled: false },
        count: None,
    };
    let uni = wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility: all,
        ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
        count: None,
    };
    let samp = |binding: u32, ty| wgpu::BindGroupLayoutEntry { binding, visibility: all, ty: wgpu::BindingType::Sampler(ty), count: None };
    use wgpu::TextureViewDimension::{D2, D2Array};
    let main_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("battlefield"),
        entries: &[
            uni,
            samp(1, wgpu::SamplerBindingType::Filtering),
            samp(2, wgpu::SamplerBindingType::Filtering),
            samp(3, wgpu::SamplerBindingType::Comparison),
            tex_entry(4, D2),
            tex_entry(5, D2),
            wgpu::BindGroupLayoutEntry {
                binding: 6,
                visibility: all,
                ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: D2, multisampled: false },
                count: None,
            },
            tex_entry(7, D2),
            tex_entry(8, D2Array),
            tex_entry(9, D2Array),
            tex_entry(10, D2),
            tex_entry(11, D2),
            tex_entry(12, D2),
            tex_entry(13, D2Array),
            tex_entry(14, D2Array),
            tex_entry(15, D2),
            tex_entry(16, D2),
            tex_entry(17, D2),
        ],
    });
    let shadow_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("battlefield shadow"),
        entries: &[uni, samp(1, wgpu::SamplerBindingType::Filtering), tex_entry(12, D2)],
    });
    let blit_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("battlefield blit"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: D2, multisampled: false },
                count: None,
            },
            wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: D2, multisampled: true },
                count: None,
            },
        ],
    });
    let layout = |l: &wgpu::BindGroupLayout| {
        device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(l)], immediate_size: 0 })
    };
    let main_pl = layout(&main_layout);
    let shadow_pl = layout(&shadow_layout);
    let blit_pl = layout(&blit_layout);
    let depth = |write: bool| {
        Some(wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(write),
            depth_compare: Some(wgpu::CompareFunction::LessEqual),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        })
    };
    let ms = wgpu::MultisampleState { count: MSAA, mask: !0, alpha_to_coverage_enabled: false };
    let opaque = [Some(wgpu::ColorTargetState { format: COLOR, blend: None, write_mask: wgpu::ColorWrites::ALL })];
    let blended = [Some(wgpu::ColorTargetState { format: COLOR, blend: Some(wgpu::BlendState::ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })];
    let terr_attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4];
    let terr_buf = [Some(wgpu::VertexBufferLayout { array_stride: 32, step_mode: wgpu::VertexStepMode::Vertex, attributes: &terr_attrs })];
    let model_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Snorm8x4, 2 => Unorm8x4, 3 => Unorm8x4, 4 => Unorm16x2, 5 => Uint8x4];
    let inst_attrs = wgpu::vertex_attr_array![6 => Float32x4, 7 => Float32x4, 8 => Float32x4, 9 => Float32x4, 10 => Float32x4, 11 => Float32x4, 12 => Float32x4, 13 => Float32x4, 14 => Float32x4, 15 => Float32x4];
    let model_bufs = [
        Some(wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<assets3d::ModelVertex>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &model_attrs }),
        Some(wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<Inst>() as u64, step_mode: wgpu::VertexStepMode::Instance, attributes: &inst_attrs }),
    ];
    let cull = wgpu::PrimitiveState { cull_mode: Some(wgpu::Face::Back), ..Default::default() };
    let pipe = |label: &str, pl: &wgpu::PipelineLayout, vs: &str, fs: Option<&str>, bufs: &[Option<wgpu::VertexBufferLayout>], targets: &[Option<wgpu::ColorTargetState>], depth_write: bool, prim: wgpu::PrimitiveState, ms: wgpu::MultisampleState, bias: bool| {
        let mut ds = depth(depth_write);
        if bias {
            if let Some(d) = &mut ds {
                d.bias = wgpu::DepthBiasState { constant: 2, slope_scale: 2.5, clamp: 0.0 };
            }
        }
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(pl),
            vertex: wgpu::VertexState { module: &module, entry_point: Some(vs), compilation_options: Default::default(), buffers: bufs },
            primitive: prim,
            depth_stencil: ds,
            multisample: ms,
            fragment: fs.map(|fs| wgpu::FragmentState { module: &module, entry_point: Some(fs), compilation_options: Default::default(), targets }),
            multiview_mask: None,
            cache: None,
        })
    };
    let terrain_pipe = pipe("terrain", &main_pl, "vs_terrain", Some("fs_terrain"), &terr_buf, &opaque, true, wgpu::PrimitiveState::default(), ms, false);
    let water_attrs = wgpu::vertex_attr_array![0 => Float32x4];
    let water_buf = [Some(wgpu::VertexBufferLayout { array_stride: 16, step_mode: wgpu::VertexStepMode::Vertex, attributes: &water_attrs })];
    let water_pipe = pipe("water", &main_pl, "vs_water", Some("fs_water"), &water_buf, &blended, false, wgpu::PrimitiveState::default(), ms, false);
    let model_pipe = pipe("models", &main_pl, "vs_model", Some("fs_model"), &model_bufs, &opaque, true, cull, ms, false);
    let ghost_pipe = pipe("ghost", &main_pl, "vs_model", Some("fs_ghost"), &model_bufs, &blended, false, cull, ms, false);
    // X-ray: only where something already drawn (buildings, scenery) lies
    // in front of the unit.
    let xray_pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("xray"),
        layout: Some(&main_pl),
        vertex: wgpu::VertexState { module: &module, entry_point: Some("vs_model"), compilation_options: Default::default(), buffers: &model_bufs },
        primitive: cull,
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::Greater),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: ms,
        fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some("fs_xray"), compilation_options: Default::default(), targets: &blended }),
        multiview_mask: None,
        cache: None,
    });
    let shadow_pipe = pipe("shadow", &shadow_pl, "vs_shadow", Some("fs_shadow"), &model_bufs, &[], true, wgpu::PrimitiveState::default(), wgpu::MultisampleState::default(), true);
    let fx_attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4];
    let fx_buf = [Some(wgpu::VertexBufferLayout { array_stride: 64, step_mode: wgpu::VertexStepMode::Instance, attributes: &fx_attrs })];
    let premul = [Some(wgpu::ColorTargetState {
        format: COLOR,
        blend: Some(wgpu::BlendState {
            color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add },
            alpha: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add },
        }),
        write_mask: wgpu::ColorWrites::ALL,
    })];
    let fx_pipe = pipe("effects", &main_pl, "vs_fx", Some("fs_fx"), &fx_buf, &premul, false, wgpu::PrimitiveState::default(), ms, false);
    // Two versions of the post pass: full, and Low graphics (no AO/bloom).
    let blit_with = |full: f64, label: &'static str| {
        let constants = [("full", full)];
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&blit_pl),
            vertex: wgpu::VertexState { module: &blit_module, entry_point: Some("vs_blit"), compilation_options: Default::default(), buffers: &[] },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &blit_module,
                entry_point: Some("fs_blit"),
                compilation_options: wgpu::PipelineCompilationOptions { constants: &constants, ..Default::default() },
                targets: &[Some(wgpu::ColorTargetState { format: render_state.target_format, blend: None, write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        })
    };
    let blit_pipe = blit_with(1.0, "blit");
    let blit_low = blit_with(0.0, "blit low");

    let s_rep = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("repeat"),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        address_mode_w: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        anisotropy_clamp: 8,
        ..Default::default()
    });
    let s_clamp = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("clamp"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        ..Default::default()
    });
    let s_cmp = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("shadow"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        compare: Some(wgpu::CompareFunction::LessEqual),
        ..Default::default()
    });
    let uniform = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("battlefield globals"),
        size: std::mem::size_of::<Globals>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    let models: &Models = assets3d::models();
    let model_vb = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("models"), contents: bytemuck::cast_slice(&models.vertices), usage: wgpu::BufferUsages::VERTEX });
    let model_ib = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("models idx"), contents: bytemuck::cast_slice(&models.indices), usage: wgpu::BufferUsages::INDEX });
    let srgb = wgpu::TextureFormat::Rgba8UnormSrgb;
    let lin = wgpu::TextureFormat::Rgba8Unorm;
    let noise = texture(device, queue, "noise", 256, 256, 1, &noise_rgba(), lin, true, false);
    let t = assets3d::rgba(assets3d::SKIN_GZ);
    let skin = texture(device, queue, "skin", t.w, t.h, 1, &t.data, srgb, true, false);
    // Map-wide grids the game fills in: unit tracks, and drifts of loose cover.
    let grid = |label: &str, n: u32, format: wgpu::TextureFormat| {
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width: n, height: n, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = tex.create_view(&Default::default());
        (u64::MAX, tex, view)
    };
    let trail = grid("trails", crate::weather::Trail::SIZE as u32, wgpu::TextureFormat::Rg8Unorm);
    let drift = grid("drifts", crate::weather::Drifts::SIZE as u32, wgpu::TextureFormat::R8Unorm);
    let t = assets3d::rgba(assets3d::LEAF_GZ);
    let leaf = texture(device, queue, "leaf", t.w, t.h, 1, &t.data, srgb, true, false);
    let t = assets3d::rgba(assets3d::SURF_A_GZ);
    let surf_a = texture(device, queue, "surf a", t.w, t.h, t.layers, &t.data, srgb, true, true);
    let t = assets3d::rgba(assets3d::SURF_N_GZ);
    let surf_n = texture(device, queue, "surf n", t.w, t.h, t.layers, &t.data, lin, true, true);
    let concrete = assets3d::photo("concrete_floor_worn_001_a", 512).unwrap_or_else(|| vec![160; 512 * 512 * 4]);
    let tri_k = {
        let mut s = [0f64; 3];
        for px in concrete.chunks_exact(4) {
            for c in 0..3 {
                s[c] += assets3d::srgb_to_linear(px[c] as f32 / 255.0) as f64;
            }
        }
        let n = (concrete.len() / 4) as f64;
        [(n / s[0]).min(20.0) as f32, (n / s[1]).min(20.0) as f32, (n / s[2]).min(20.0) as f32]
    };
    let tri_a = texture(device, queue, "concrete", 512, 512, 1, &concrete, srgb, true, false);

    let shadow_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("sun shadow"),
        size: wgpu::Extent3d { width: SHADOW, height: SHADOW, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: DEPTH,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let shadow_view = shadow_tex.create_view(&Default::default());
    let shadow_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("shadow"),
        layout: &shadow_layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&s_rep) },
            wgpu::BindGroupEntry { binding: 12, resource: wgpu::BindingResource::TextureView(&leaf.view) },
        ],
    });

    render_state.renderer.write().callback_resources.insert(Resources {
        terrain_pipe,
        water_pipe,
        model_pipe,
        ghost_pipe,
        xray_pipe,
        shadow_pipe,
        fx_pipe,
        sprites: None,
        sprite_count: 0,
        blit_pipe,
        blit_low,
        main_layout,
        blit_layout,
        s_rep,
        s_clamp,
        s_cmp,
        uniform,
        shadow_group,
        shadow_view,
        model_vb,
        model_ib,
        noise,
        skin,
        leaf,
        surf_a,
        surf_n,
        tri_a,
        tri_k,
        fow: None,
        trail,
        drift,
        map: None,
        instances: None,
        ranges: Vec::new(),
        ghost_ranges: Vec::new(),
        unit_ranges: Vec::new(),
        target: None,
    });
}

/* ---------- per map ---------- */

fn sstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Height of the drawn terrain: the map grid, eased down to the rim at the edge.
pub fn edge_height(w: &World) -> f32 {
    if w.sea {
        -4.0
    } else {
        1.5
    }
}

/// Material for civilian buildings: concrete projected over the whole model,
/// like the browser's civMat.
pub fn civ_inst() -> Inst {
    let mut inst = Inst::new(Mat4::IDENTITY);
    inst.team = [0.63, 0.63, 0.63, 1e4];
    inst.tint = [1.0, 1.0, 1.0, 3.0];
    inst.dust[3] = 0.6;
    inst.pb[3] = 0.3;
    inst
}

/// Scenery instances (trees, rocks, clutter) for a map, as draws.
/// The map's scenery, and how many of the draws at the front are trees,
/// rocks and clutter (the rest, town and bridges, stay where they are).
pub fn scenery(w: &World, look: &crate::looks::Look) -> (Vec<Draw>, usize, Vec<crate::ground::Meta>, Vec<crate::ground::Tree>) {
    use crate::ground::Meta;
    let models = assets3d::models();
    let mut out = Vec::new();
    let mut meta: Vec<Meta> = Vec::new();
    let mut trees: Vec<crate::ground::Tree> = Vec::new();
    let cell_of = |x: f32, z: f32| -> u32 {
        let cx = ((x + w.half) / 2.0).floor().clamp(0.0, w.n as f32 - 1.0) as u32;
        let cz = ((z + w.half) / 2.0).floor().clamp(0.0, w.n as f32 - 1.0) as u32;
        cz * w.n as u32 + cx
    };
    let place = |out: &mut Vec<Draw>, id: &str, p: &assets3d::Place, sy: f32, dy: f32, tint: [f32; 4], dust: f32| {
        let Some(mi) = models.get(id) else { return };
        let model = &models.list[mi];
        let m = Mat4::from_scale_rotation_translation(Vec3::new(p.s, p.s * sy, p.s), glam::Quat::from_rotation_y(p.rot), Vec3::new(p.x, p.y + dy, p.z));
        for (k, _) in model.parts.iter().enumerate() {
            let mut inst = Inst::new(m);
            inst.tint = tint;
            inst.pb[3] = dust;
            out.push(Draw { part: model.first + k as u32, inst });
        }
    };
    // Nothing grows up through a bridge deck.
    let open = |p: &assets3d::Place| !w.decks.iter().any(|d| d.at(p.x, p.z).is_some());
    // Foliage takes one of the look's two leaf colours, or a blend of them,
    // per tree (white keeps the model's own green).
    let (la, lb) = (crate::looks::hue(look.leaf_a), crate::looks::hue(look.leaf_b));
    for (i, (t, p)) in w.trees.iter().enumerate().filter(|(_, (_, p))| open(p)) {
        let ty = w.tree_types.get(*t as usize).map_or("oak", String::as_str);
        let k = crate::dressing::hash(p.x, p.z, 7);
        let mut hue = if k < 0.45 { la } else { lb };
        if k > 0.8 {
            hue = [(la[0] + lb[0]) * 0.5, (la[1] + lb[1]) * 0.5, (la[2] + lb[2]) * 0.5, (la[3] + lb[3]) * 0.5];
        }
        let v = 0.88 + crate::dressing::hash(p.x, p.z, 8) * 0.24;
        let before = out.len();
        let sy = 0.9 + (i % 5) as f32 * 0.05;
        place(&mut out, &format!("tree:{ty}"), p, sy, -0.1, [v, v, v, 1.0], 0.0);
        for d in &mut out[before..] {
            d.inst.dust = hue;
        }
        meta.resize(out.len(), Meta::Tree(trees.len() as u32));
        trees.push(crate::ground::Tree { x: p.x, y: p.y, z: p.z, s: p.s, sy, rot: p.rot, cell: cell_of(p.x, p.z), insts: Vec::new() });
    }
    let rock = w.bio_rgb("rock");
    for (i, p) in w.rocks.iter().enumerate().filter(|(_, p)| open(p)) {
        place(&mut out, &format!("rock:{}", i % 3), p, 1.0, -0.2, [rock[0], rock[1], rock[2], 0.0], 0.0);
        meta.resize(out.len(), Meta::Rock(cell_of(p.x, p.z)));
    }
    for (kind, list) in &w.clutter {
        for p in list.iter().filter(|p| open(p)) {
            place(&mut out, &format!("clutter:{kind}"), p, 1.0, -0.04, [1.0, 1.0, 1.0, 1.0], 0.0);
        }
    }
    let loose = out.len();
    meta.resize(out.len(), Meta::Shift);
    // Civilian buildings nobody can enter (silos, tanks, container stacks,
    // ruins) are scenery; the garrisonable ones are drawn each frame.
    for c in &w.civ {
        if crate::assets3d::civ_enterable(&c.model) {
            continue;
        }
        let Some(mi) = models.get(&c.model) else { continue };
        let model = &models.list[mi];
        let m = Mat4::from_rotation_translation(glam::Quat::from_rotation_y(-c.rot), Vec3::new(c.x, c.y - 0.15, c.z));
        for (k, _) in model.parts.iter().enumerate() {
            let mut inst = civ_inst();
            inst.m = m.to_cols_array_2d();
            out.push(Draw { part: model.first + k as u32, inst });
        }
    }
    // Bridges: 6 m deck bays end to end with a pier under every second one,
    // and a ramp bay from each end down into the ground.
    if let Some(mi) = models.get("prop:bridge") {
        let model = &models.list[mi];
        let deck = faultline_core::terrain::DECK_HEIGHT as f32;
        for b in &w.decks {
            let bays = (b.len / 6.0).ceil().max(1.0) as usize;
            let (sx, sz) = (b.len / (bays as f32 * 6.0), b.half / 4.5);
            let yaw = glam::Quat::from_rotation_y(-b.dir.1.atan2(b.dir.0));
            let at = |s: f32, y: f32| Vec3::new(b.a.0 + b.dir.0 * s, y, b.a.1 + b.dir.1 * s);
            let mut bay = |m: Mat4, pier: bool| {
                for (k, part) in model.parts.iter().enumerate() {
                    if part.name == "pier" && !pier {
                        continue;
                    }
                    let mut inst = civ_inst();
                    inst.m = m.to_cols_array_2d();
                    out.push(Draw { part: model.first + k as u32, inst });
                }
            };
            for i in 0..bays {
                let s = (i as f32 + 0.5) * b.len / bays as f32;
                bay(Mat4::from_scale_rotation_translation(Vec3::new(sx, 1.0, sz), yaw, at(s, deck)), i % 2 == 0);
            }
            for (foot, s, rise) in [(b.feet[0], -assets3d::RAMP / 2.0, 1.0), (b.feet[1], b.len + assets3d::RAMP / 2.0, -1.0)] {
                let drop = deck - foot;
                if drop < 0.02 {
                    continue;
                }
                let pitch = glam::Quat::from_rotation_z((drop * rise).atan2(assets3d::RAMP));
                bay(Mat4::from_scale_rotation_translation(Vec3::new(assets3d::RAMP.hypot(drop) / 6.0, 1.0, sz), yaw * pitch, at(s, deck - drop / 2.0)), false);
            }
        }
    }
    meta.resize(out.len(), Meta::Fixed);
    (out, loose, meta, trees)
}

/// Terrain vertices for a height grid, eased down to the rim at the edge,
/// and the height texture: R water depth (-6..6), G land (-6..18) for relief shading.
fn terrain_mesh(w: &World, ht: &[f32]) -> (Vec<TerrVertex>, Vec<u8>) {
    let (n, v, half) = (w.n, w.v, w.half);
    let cs = 2.0f32;
    let edge = edge_height(w);
    let mut hts = vec![0f32; v * v];
    for iz in 0..v {
        for ix in 0..v {
            let e = ix.min(iz).min(n - ix).min(n - iz) as f32;
            let h = ht[iz * v + ix];
            hts[iz * v + ix] = edge + (h - edge) * sstep(0.0, 3.0, e);
        }
    }
    let mut verts = Vec::with_capacity(v * v);
    for iz in 0..v {
        for ix in 0..v {
            let h = |x: usize, z: usize| hts[z.min(v - 1) * v + x.min(v - 1)];
            let dx = h(ix + 1, iz) - h(ix.saturating_sub(1), iz);
            let dz = h(ix, iz + 1) - h(ix, iz.saturating_sub(1));
            let nrm = Vec3::new(-dx, 2.0 * cs, -dz).normalize();
            verts.push(TerrVertex { pos: [ix as f32 * cs - half, hts[iz * v + ix], iz as f32 * cs - half, 0.0], nrm: [nrm.x, nrm.y, nrm.z, 0.0] });
        }
    }
    let hd: Vec<u8> = hts.iter().flat_map(|h| {
        let c = (((h + 6.0) / 12.0).clamp(0.0, 1.0) * 255.0) as u8;
        let l = (((h + 6.0) / 24.0).clamp(0.0, 1.0) * 255.0).round() as u8;
        [c, l, c, 255]
    }).collect();
    (verts, hd)
}

/// Scenery where the ground was levelled: cleared off building sites,
/// moved up or down with the banks round them.
fn reseat(w: &World, r: &crate::pads::Relief, src: &[(Inst, bool)]) -> Vec<Inst> {
    src.iter()
        .map(|(inst, movable)| {
            let mut i = *inst;
            if !movable {
                return i;
            }
            let (x, z) = (i.m[3][0], i.m[3][2]);
            if r.clear.iter().any(|p| (p.x - x).abs() < 40.0 && (p.z - z).abs() < 40.0 && p.out(x, z) <= 0.0) {
                i.m = [[0.0; 4]; 4];
            } else {
                i.m[3][1] += crate::pads::delta(w, r, x, z);
            }
            i
        })
        .collect()
}

fn build_map(device: &wgpu::Device, queue: &wgpu::Queue, res: &Resources, id: &str, w: Arc<World>, fow: &wgpu::TextureView) -> MapRes {
    let (n, v, half) = (w.n, w.v, w.half);
    let edge = edge_height(&w);
    let (verts, hd) = terrain_mesh(&w, &w.ht);
    let mut idx = Vec::with_capacity(n * n * 6);
    for z in 0..n as u32 {
        for x in 0..n as u32 {
            let a = z * v as u32 + x;
            let (b, c) = (a + 1, a + v as u32);
            let d = c + 1;
            idx.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    let terrain = (
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("terrain"), contents: bytemuck::cast_slice(&verts), usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST }),
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("terrain idx"), contents: bytemuck::cast_slice(&idx), usage: wgpu::BufferUsages::INDEX }),
        idx.len() as u32,
    );
    // Skirt: flat ground around the map at the rim height.
    let (o, i) = (half * 4.0, half - 0.05);
    let mut sk = Vec::new();
    for [x0, z0, x1, z1] in [[-o, -o, o, -i], [-o, i, o, o], [-o, -i, -i, i], [i, -i, o, i]] {
        for (x, z) in [(x0, z0), (x0, z1), (x1, z0), (x1, z0), (x0, z1), (x1, z1)] {
            sk.push(TerrVertex { pos: [x, edge - 0.03, z, 1.0], nrm: [0.0, 1.0, 0.0, 0.0] });
        }
    }
    let skirt = (device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("skirt"), contents: bytemuck::cast_slice(&sk), usage: wgpu::BufferUsages::VERTEX }), sk.len() as u32);
    let ws = half * if w.sea { 8.0 } else { 2.0 } / 2.0;
    let wv: Vec<[f32; 4]> = [(-ws, -ws), (-ws, ws), (ws, -ws), (ws, -ws), (-ws, ws), (ws, ws)].iter().map(|(x, z)| [*x, 0.04, *z, 0.0]).collect();
    let water = (device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("water"), contents: bytemuck::cast_slice(&wv), usage: wgpu::BufferUsages::VERTEX }), 6);

    let lin = wgpu::TextureFormat::Rgba8Unorm;
    let srgb = wgpu::TextureFormat::Rgba8UnormSrgb;
    let sp = w.splat_size;
    let splat = texture(device, queue, "splat", sp, sp, 1, &w.splat, lin, false, false);
    let htex = texture(device, queue, "heights", v as u32, v as u32, 1, &hd, lin, false, false);
    let layers: Vec<String> = w.info["layers"].as_array().map(|a| a.iter().filter_map(|s| s.as_str().map(str::to_owned)).collect()).unwrap_or_default();
    let size = 1024u32;
    let means: Vec<[f32; 3]> = (0..6)
        .map(|k| {
            let m = &w.info["layerMeans"][k];
            let c = |i: usize| assets3d::srgb_to_linear(m[i].as_f64().unwrap_or(0.5) as f32);
            [c(0), c(1), c(2)]
        })
        .collect();
    let mut a = Vec::with_capacity((size * size * 4 * 6) as usize);
    let mut nn = Vec::with_capacity((size * size * 4 * 6) as usize);
    for (k, id) in layers.iter().enumerate().take(6) {
        let m = means[k];
        let mean = [(m[0].max(0.0).powf(1.0 / 2.2) * 255.0) as u8, (m[1].max(0.0).powf(1.0 / 2.2) * 255.0) as u8, (m[2].max(0.0).powf(1.0 / 2.2) * 255.0) as u8, 255];
        a.extend(assets3d::photo(&format!("{id}_a"), size).unwrap_or_else(|| mean.repeat((size * size) as usize)));
        nn.extend(assets3d::photo(&format!("{id}_n"), size).unwrap_or_else(|| [128u8, 128, 215, 255].repeat((size * size) as usize)));
    }
    let la = texture(device, queue, "layers a", size, size, 6, &a, srgb, true, true);
    let ln = texture(device, queue, "layers n", size, size, 6, &nn, lin, true, true);

    let colors: Vec<[f32; 3]> = (0..6)
        .map(|k| {
            let c = &w.info["layerColors"][k];
            let f = |i: usize| assets3d::srgb_to_linear(c[i].as_f64().unwrap_or(128.0) as f32 / 255.0);
            [f(0), f(1), f(2)]
        })
        .collect();
    let scales = [1.0 / 13.0, 1.0 / 12.0, 1.0 / 16.0, 1.0 / 11.0, 1.0 / 9.0, 1.0 / 10.0];
    let mut tints = [[0f32; 4]; 6];
    for k in 0..6 {
        for c in 0..3 {
            tints[k][c] = (colors[k][c] / means[k][c].max(1e-4)).clamp(0.25, 4.0);
        }
        tints[k][3] = scales[k];
    }
    let base_rgb = w.bio_rgb("base");
    let look = crate::looks::of(id, w.info["biome"].as_str().unwrap_or("temperate"));
    for k in 0..6 {
        for c in 0..3 {
            tints[k][c] *= look.layers[k][c];
        }
    }
    let lin4 = |h: u32, k: f32| {
        let c = crate::looks::lin(h);
        [c[0] * k, c[1] * k, c[2] * k, 0.0]
    };
    let srgb4 = |h: u32, w: f32| [((h >> 16) & 255) as f32 / 255.0, ((h >> 8) & 255) as f32 / 255.0, (h & 255) as f32 / 255.0, w];
    let base = Globals {
        vp: Mat4::IDENTITY.to_cols_array_2d(),
        svp: Mat4::IDENTITY.to_cols_array_2d(),
        eye: [0.0; 4],
        sun: { let s = look.sun_dir(); [s.x, s.y, s.z, look.exposure] },
        sun_col: lin4(look.sun, look.sun_i),
        hemi_sky: lin4(look.hemi_sky, look.amb_i),
        hemi_gnd: lin4(look.hemi_gnd, look.amb_i),
        env_top: lin4(look.env_top, 1.0),
        env_hor: lin4(look.env_hor, 1.0),
        env_gnd: [base_rgb[0], base_rgb[1], base_rgb[2], 0.0],
        fog: srgb4(look.fog, look.fog_near),
        misc: [look.fog_far, 1.0 / (half * 2.0), half, if w.ice { 1.0 } else { 0.0 }],
        shallow: lin4(look.shallow, 1.0),
        deep: lin4(look.deep, 1.0),
        tri: [res.tri_k[0], res.tri_k[1], res.tri_k[2], 0.22],
        tints,
        grade_a: srgb4(look.shade_tint, look.sat),
        grade_b: srgb4(look.light_tint, look.contrast),
        cloud: [look.clouds, look.cloud_dark, 1.0 / look.cloud_size.max(1.0), 1.6],
        haze: srgb4(look.haze, look.haze_k),
        patch: { let c = crate::looks::lin(look.patch); [c[0], c[1], c[2], look.patch_k] },
        cover: [crate::weather::Cover::of(&look).code(), if crate::weather::Cover::of(&look) == crate::weather::Cover::Bare { 0.0 } else { 0.5 + 0.5 * look.weather_k }, 0.0, 0.0],
        leaf_a: { let c = crate::weather::leaf_colours(&look); [c[0][0], c[0][1], c[0][2], 0.0] },
        leaf_b: { let c = crate::weather::leaf_colours(&look); [c[1][0], c[1][1], c[1][2], 0.0] },
    };
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("battlefield"),
        layout: &res.main_layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: res.uniform.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&res.s_rep) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&res.s_clamp) },
            wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(&res.s_cmp) },
            wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(&res.noise.view) },
            wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::TextureView(fow) },
            wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::TextureView(&res.shadow_view) },
            wgpu::BindGroupEntry { binding: 7, resource: wgpu::BindingResource::TextureView(&splat.view) },
            wgpu::BindGroupEntry { binding: 8, resource: wgpu::BindingResource::TextureView(&la.view) },
            wgpu::BindGroupEntry { binding: 9, resource: wgpu::BindingResource::TextureView(&ln.view) },
            wgpu::BindGroupEntry { binding: 10, resource: wgpu::BindingResource::TextureView(&htex.view) },
            wgpu::BindGroupEntry { binding: 11, resource: wgpu::BindingResource::TextureView(&res.skin.view) },
            wgpu::BindGroupEntry { binding: 12, resource: wgpu::BindingResource::TextureView(&res.leaf.view) },
            wgpu::BindGroupEntry { binding: 13, resource: wgpu::BindingResource::TextureView(&res.surf_a.view) },
            wgpu::BindGroupEntry { binding: 14, resource: wgpu::BindingResource::TextureView(&res.surf_n.view) },
            wgpu::BindGroupEntry { binding: 15, resource: wgpu::BindingResource::TextureView(&res.tri_a.view) },
            wgpu::BindGroupEntry { binding: 16, resource: wgpu::BindingResource::TextureView(&res.trail.2) },
            wgpu::BindGroupEntry { binding: 17, resource: wgpu::BindingResource::TextureView(&res.drift.2) },
        ],
    });
    let (mut sc, loose, mut meta, mut trees) = scenery(&w, &look);
    let fixed: std::collections::HashSet<u32> = sc[loose..].iter().map(|d| d.part).collect();
    sc.extend(crate::dressing::ground_cover(&w, &look));
    meta.resize(sc.len(), crate::ground::Meta::Shift);
    // Sorted by part (as `pack` sorts, stably), each instance's meta beside it.
    let mut paired: Vec<(Draw, crate::ground::Meta)> = sc.drain(..).zip(meta).collect();
    paired.sort_by_key(|(d, _)| d.part);
    let (s2, meta): (Vec<Draw>, Vec<crate::ground::Meta>) = paired.into_iter().unzip();
    sc = s2;
    for (k, m) in meta.iter().enumerate() {
        if let crate::ground::Meta::Tree(t) = m {
            trees[*t as usize].insts.push(k as u32);
        }
    }
    let live = Live {
        meta,
        poses: vec![crate::ground::Pose::Standing; trees.len()],
        trees,
        orig: faultline_core::terrain::TerrainMap::embedded(id).map(|t| t.blockers().to_vec()).unwrap_or_default(),
        rev: None,
        blk: Vec::new(),
        fallen: Default::default(),
        anims: Vec::new(),
    };
    if std::env::var_os("FL_COUNT").is_some() {
        eprintln!("FL_COUNT {id}: {} scenery draws", sc.len());
    }
    let scenery = (!sc.is_empty()).then(|| {
        let (insts, ranges) = pack(&mut sc);
        (device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("scenery"), contents: bytemuck::cast_slice(&insts), usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST }), ranges)
    });
    sc.sort_by_key(|d| d.part);
    let scenery_src = sc.iter().map(|d| (d.inst, !fixed.contains(&d.part))).collect();
    MapRes { id: id.to_owned(), world: w, terrain, skirt, water, group, scenery, scenery_src, live, heights: htex, splat, relief: 0, base }
}

/// The scenery buffer as it stands now: levelled ground (`reseat`), trees
/// in their poses, rock that was broken up gone.
fn compose(map: &MapRes, r: Option<&crate::pads::Relief>, time: f32) -> Vec<Inst> {
    let w = &map.world;
    let mut out = match r {
        Some(r) => reseat(w, r, &map.scenery_src),
        None => map.scenery_src.iter().map(|(i, _)| *i).collect(),
    };
    let live = &map.live;
    for i in 0..live.trees.len() {
        let pose = live.poses[i];
        let anim = live.anims.iter().find(|a| a.0 == i as u32);
        if pose == crate::ground::Pose::Standing && anim.is_none() {
            continue;
        }
        for (k, inst) in tree_insts(map, r, i, time) {
            out[k as usize] = inst;
        }
    }
    for (k, m) in live.meta.iter().enumerate() {
        if let crate::ground::Meta::Rock(c) = m {
            let c = *c as usize;
            if live.orig.get(c) == Some(&2) && live.blk.get(c) == Some(&0) {
                out[k].m = [[0.0; 4]; 4];
            }
        }
    }
    out
}

/// Tree `i`'s instances for its pose now (mid-fall if it is coming down).
fn tree_insts(map: &MapRes, r: Option<&crate::pads::Relief>, i: usize, time: f32) -> Vec<(u32, Inst)> {
    use crate::ground::Pose;
    let live = &map.live;
    let mut t = live.trees[i].clone();
    // Levelled away for a building: stays gone.
    if let Some(r) = r {
        if r.clear.iter().any(|p| (p.x - t.x).abs() < 40.0 && (p.z - t.z).abs() < 40.0 && p.out(t.x, t.z) <= 0.0) {
            return t.insts.iter().map(|&k| (k, Inst { m: [[0.0; 4]; 4], ..map.scenery_src[k as usize].0 })).collect();
        }
        t.y += crate::pads::delta(&map.world, r, t.x, t.z);
    }
    let fall = live.fallen.get(&t.cell);
    let (from, to, age) = match live.anims.iter().find(|a| a.0 == i as u32) {
        Some(&(_, from, to, start)) => (from, to, (time - start).max(0.0)),
        None => (live.poses[i], live.poses[i], 1e3),
    };
    let from = if from == to { Pose::Standing } else { from };
    let m = crate::ground::animate_fall(&t, from, to, fall, age).to_cols_array_2d();
    let down = matches!(to, Pose::Down { .. });
    t.insts
        .iter()
        .map(|&k| {
            let mut inst = map.scenery_src[k as usize].0;
            inst.m = m;
            if down {
                crate::ground::wilt(&mut inst, 0.35);
            }
            (k, inst)
        })
        .collect()
}

/// Start trees coming down as the match fells or clears them, break up
/// rock, and move falls in progress on a frame.
fn update_trees(map: &mut MapRes, queue: &wgpu::Queue, r: Option<&crate::pads::Relief>, g: Option<&crate::ground::Ground>, time: f32) {
    let mut rewrite = false;
    if let Some(g) = g.filter(|g| map.live.rev != Some(g.rev)) {
        let live = &mut map.live;
        let first = live.rev.is_none();
        live.fallen = g.fallen.clone();
        for i in 0..live.trees.len() {
            let now = crate::ground::pose(g, live.trees[i].cell);
            let was = live.poses[i];
            if now == was {
                continue;
            }
            live.poses[i] = now;
            let recent = !first && g.fallen.get(&live.trees[i].cell).is_some_and(|f| g.tick.saturating_sub(f.tick) < 90);
            if recent {
                live.anims.retain(|a| a.0 != i as u32);
                live.anims.push((i as u32, was, now, time));
            }
        }
        live.blk = g.blockers.clone();
        live.rev = Some(g.rev);
        rewrite = true;
    }
    let Some((buf, _)) = &map.scenery else { return };
    if rewrite {
        queue.write_buffer(buf, 0, bytemuck::cast_slice(&compose(map, r, time)));
    } else {
        let size = std::mem::size_of::<Inst>() as u64;
        for &(i, ..) in &map.live.anims {
            for (k, inst) in tree_insts(map, r, i as usize, time) {
                queue.write_buffer(buf, u64::from(k) * size, bytemuck::bytes_of(&inst));
            }
        }
    }
    map.live.anims.retain(|a| time - a.3 < 3.0);
}

/// Sort draws by part and return the instance array with (part, start, count) ranges.
fn pack(draws: &mut [Draw]) -> (Vec<Inst>, Vec<(u32, u32, u32)>) {
    draws.sort_by_key(|d| d.part);
    let mut insts = Vec::with_capacity(draws.len());
    let mut ranges: Vec<(u32, u32, u32)> = Vec::new();
    for d in draws.iter() {
        match ranges.last_mut() {
            Some(r) if r.0 == d.part => r.2 += 1,
            _ => ranges.push((d.part, insts.len() as u32, 1)),
        }
        insts.push(d.inst);
    }
    (insts, ranges)
}

fn draw_ranges(pass: &mut wgpu::RenderPass<'_>, ranges: &[(u32, u32, u32)]) {
    let flat = &assets3d::models().flat;
    for &(part, start, count) in ranges {
        if let Some(&(first, n, base)) = flat.get(part as usize) {
            pass.draw_indexed(first..first + n, base, start..start + count);
        }
    }
}

impl CallbackTrait for Frame {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        screen: &ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(res) = resources.get_mut::<Resources>() else {
            return Vec::new();
        };
        let ppp = screen.pixels_per_point;
        let size = [((self.camera.rect.width() * ppp).round() as u32).max(1), ((self.camera.rect.height() * ppp).round() as u32).max(1)];
        if res.target.as_ref().is_none_or(|t| t.size != size) {
            let make = |format, usage, samples, label| {
                device
                    .create_texture(&wgpu::TextureDescriptor {
                        label: Some(label),
                        size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
                        mip_level_count: 1,
                        sample_count: samples,
                        dimension: wgpu::TextureDimension::D2,
                        format,
                        usage,
                        view_formats: &[],
                    })
                    .create_view(&wgpu::TextureViewDescriptor::default())
            };
            let msaa = make(COLOR, wgpu::TextureUsages::RENDER_ATTACHMENT, MSAA, "battlefield msaa");
            let color = make(COLOR, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING, 1, "battlefield color");
            let depth = make(DEPTH, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING, MSAA, "battlefield depth");
            let blit = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("blit"),
                layout: &res.blit_layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&color) },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&res.s_clamp) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&depth) },
                ],
            });
            res.target = Some(Target { size, msaa, color, depth, blit });
        }
        // Fog-of-war texture.
        let (fv, fdata, fsize) = &self.fow;
        let mut fow_new = false;
        if res.fow.as_ref().is_none_or(|f| f.0 != *fsize) {
            let tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("fog of war"),
                size: wgpu::Extent3d { width: *fsize, height: *fsize, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::R8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            let view = tex.create_view(&Default::default());
            res.fow = Some((*fsize, u64::MAX, tex, view));
            fow_new = true;
        }
        if let Some(f) = &mut res.fow {
            if f.1 != *fv && fdata.len() as u32 == fsize * fsize {
                queue.write_texture(
                    wgpu::TexelCopyTextureInfo { texture: &f.2, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                    fdata,
                    wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(*fsize), rows_per_image: Some(*fsize) },
                    wgpu::Extent3d { width: *fsize, height: *fsize, depth_or_array_layers: 1 },
                );
                f.1 = *fv;
            }
        }
        for (grid, (ver, data, size), bytes) in [(&mut res.trail, &self.trail, 2), (&mut res.drift, &self.drift, 1)] {
            if grid.0 != *ver && data.len() as u32 == size * size * bytes && grid.1.width() == *size {
                queue.write_texture(
                    wgpu::TexelCopyTextureInfo { texture: &grid.1, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                    data,
                    wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(*size * bytes), rows_per_image: Some(*size) },
                    wgpu::Extent3d { width: *size, height: *size, depth_or_array_layers: 1 },
                );
                grid.0 = *ver;
            }
        }
        if fow_new || res.map.as_ref().is_none_or(|m| m.id != self.map_id || !Arc::ptr_eq(&m.world, &self.world)) {
            let fow = &res.fow.as_ref().expect("made above").3;
            let map = build_map(device, queue, res, &self.map_id, self.world.clone(), fow);
            res.map = Some(map);
        }
        if let (Some(map), Some(r)) = (res.map.as_mut(), &self.relief) {
            if r.ver != map.relief && r.ht.len() == map.world.ht.len() && r.splat.len() == map.world.splat.len() {
                map.relief = r.ver;
                let w = map.world.clone();
                let (verts, hd) = terrain_mesh(&w, &r.ht);
                queue.write_buffer(&map.terrain.0, 0, bytemuck::cast_slice(&verts));
                let put = |t: &Tex, size: u32, data: &[u8]| {
                    queue.write_texture(
                        wgpu::TexelCopyTextureInfo { texture: &t.tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                        data,
                        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(size * 4), rows_per_image: Some(size) },
                        wgpu::Extent3d { width: size, height: size, depth_or_array_layers: 1 },
                    );
                };
                put(&map.heights, w.v as u32, &hd);
                put(&map.splat, w.splat_size, &r.splat);
                if let Some((buf, _)) = &map.scenery {
                    queue.write_buffer(buf, 0, bytemuck::cast_slice(&compose(map, Some(r), self.time)));
                }
            }
        }
        if let Some(map) = res.map.as_mut() {
            update_trees(map, queue, self.relief.as_deref(), self.ground.as_deref(), self.time);
        }
        // Instances.
        let mut draws = self.draws.clone();
        let (mut insts, ranges) = pack(&mut draws);
        let mut units = self.units.clone();
        let (uinsts, mut uranges) = pack(&mut units);
        let off = insts.len() as u32;
        for r in &mut uranges {
            r.1 += off;
        }
        insts.extend(uinsts);
        res.unit_ranges = uranges;
        let mut ghosts = self.ghosts.clone();
        let (ginsts, mut granges) = pack(&mut ghosts);
        let off = insts.len() as u32;
        for r in &mut granges {
            r.1 += off;
        }
        insts.extend(ginsts);
        res.ranges = ranges;
        res.ghost_ranges = granges;
        if !insts.is_empty() {
            let bytes: &[u8] = bytemuck::cast_slice(&insts);
            if res.instances.as_ref().is_none_or(|i| i.1 < bytes.len() as u64) {
                let cap = (bytes.len() as u64).next_power_of_two();
                res.instances = Some((
                    device.create_buffer(&wgpu::BufferDescriptor { label: Some("instances"), size: cap, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }),
                    cap,
                ));
            }
            if let Some((b, _)) = &res.instances {
                queue.write_buffer(b, 0, bytes);
            }
        }
        res.sprite_count = self.sprites.len() as u32;
        if !self.sprites.is_empty() {
            let bytes: &[u8] = bytemuck::cast_slice(&self.sprites);
            if res.sprites.as_ref().is_none_or(|i| i.1 < bytes.len() as u64) {
                let cap = (bytes.len() as u64).next_power_of_two();
                res.sprites = Some((
                    device.create_buffer(&wgpu::BufferDescriptor { label: Some("sprites"), size: cap, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }),
                    cap,
                ));
            }
            if let Some((b, _)) = &res.sprites {
                queue.write_buffer(b, 0, bytes);
            }
        }
        // Globals.
        let map = res.map.as_ref().expect("built above");
        let mut gl = map.base;
        gl.vp = self.camera.view_proj.to_cols_array_2d();
        let eye = self.camera.eye();
        gl.eye = [eye.x, eye.y, eye.z, self.time];
        let sun = Vec3::new(gl.sun[0], gl.sun[1], gl.sun[2]);
        let c = self.camera.target;
        let r = self.camera.distance * 1.15 + 36.0;
        // Snap the shadow camera to its texels so shadows don't shimmer as the camera pans.
        let light_view = Mat4::look_at_rh(c + sun * 400.0, c, Vec3::Y);
        let texel = 2.0 * r / SHADOW as f32;
        let lc = light_view.transform_point3(c);
        let snapped = Vec3::new((lc.x / texel).round() * texel, (lc.y / texel).round() * texel, lc.z);
        let fix = Mat4::from_translation(Vec3::new(snapped.x - lc.x, snapped.y - lc.y, 0.0));
        let svp = Mat4::orthographic_rh(-r, r, -r, r, 1.0, 900.0) * fix * light_view;
        gl.svp = svp.to_cols_array_2d();
        gl.sun_col[3] = if self.shadows { 1.0 } else { 0.0 };
        queue.write_buffer(&res.uniform, 0, bytemuck::bytes_of(&gl));

        // Shadow pass.
        if self.shadows {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("sun shadow"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &res.shadow_view,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&res.shadow_pipe);
            pass.set_bind_group(0, &res.shadow_group, &[]);
            pass.set_vertex_buffer(0, res.model_vb.slice(..));
            pass.set_index_buffer(res.model_ib.slice(..), wgpu::IndexFormat::Uint32);
            if let Some((b, ranges)) = &map.scenery {
                pass.set_vertex_buffer(1, b.slice(..));
                draw_ranges(&mut pass, ranges);
            }
            if let Some((b, _)) = &res.instances {
                pass.set_vertex_buffer(1, b.slice(..));
                draw_ranges(&mut pass, &res.ranges);
                draw_ranges(&mut pass, &res.unit_ranges);
            }
        }

        let target = res.target.as_ref().expect("created above");
        let fog = map.base.fog;
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("battlefield"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target.msaa,
                depth_slice: None,
                resolve_target: Some(&target.color),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color { r: fog[0] as f64, g: fog[1] as f64, b: fog[2] as f64, a: 1.0 }),
                    store: wgpu::StoreOp::Discard,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &target.depth,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_bind_group(0, &map.group, &[]);
        // Buildings and scenery first, then the x-ray of the units they
        // hide, then the ground and the units themselves on top.
        pass.set_pipeline(&res.model_pipe);
        pass.set_vertex_buffer(0, res.model_vb.slice(..));
        pass.set_index_buffer(res.model_ib.slice(..), wgpu::IndexFormat::Uint32);
        if let Some((b, ranges)) = &map.scenery {
            pass.set_vertex_buffer(1, b.slice(..));
            draw_ranges(&mut pass, ranges);
        }
        if let Some((b, _)) = &res.instances {
            pass.set_vertex_buffer(1, b.slice(..));
            draw_ranges(&mut pass, &res.ranges);
            if !res.unit_ranges.is_empty() {
                pass.set_pipeline(&res.xray_pipe);
                draw_ranges(&mut pass, &res.unit_ranges);
            }
        }
        pass.set_pipeline(&res.terrain_pipe);
        pass.set_vertex_buffer(0, map.terrain.0.slice(..));
        pass.set_index_buffer(map.terrain.1.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..map.terrain.2, 0, 0..1);
        pass.set_vertex_buffer(0, map.skirt.0.slice(..));
        pass.draw(0..map.skirt.1, 0..1);
        if let (Some((b, _)), false) = (&res.instances, res.unit_ranges.is_empty()) {
            pass.set_pipeline(&res.model_pipe);
            pass.set_vertex_buffer(0, res.model_vb.slice(..));
            pass.set_index_buffer(res.model_ib.slice(..), wgpu::IndexFormat::Uint32);
            pass.set_vertex_buffer(1, b.slice(..));
            draw_ranges(&mut pass, &res.unit_ranges);
        }
        pass.set_pipeline(&res.water_pipe);
        pass.set_vertex_buffer(0, map.water.0.slice(..));
        pass.draw(0..map.water.1, 0..1);
        if let (Some((b, _)), true) = (&res.sprites, res.sprite_count > 0) {
            pass.set_pipeline(&res.fx_pipe);
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..6, 0..res.sprite_count);
        }
        if let (Some((b, _)), false) = (&res.instances, res.ghost_ranges.is_empty()) {
            pass.set_pipeline(&res.ghost_pipe);
            pass.set_vertex_buffer(0, res.model_vb.slice(..));
            pass.set_index_buffer(res.model_ib.slice(..), wgpu::IndexFormat::Uint32);
            pass.set_vertex_buffer(1, b.slice(..));
            draw_ranges(&mut pass, &res.ghost_ranges);
        }
        drop(pass);
        Vec::new()
    }

    fn paint(&self, _info: egui::PaintCallbackInfo, render_pass: &mut wgpu::RenderPass<'static>, resources: &CallbackResources) {
        let Some(res) = resources.get::<Resources>() else {
            return;
        };
        let Some(target) = &res.target else {
            return;
        };
        render_pass.set_pipeline(if crate::prefs::get().low_graphics { &res.blit_low } else { &res.blit_pipe });
        render_pass.set_bind_group(0, &target.blit, &[]);
        render_pass.draw(0..3, 0..1);
    }
}
