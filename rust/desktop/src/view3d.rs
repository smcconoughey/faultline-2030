//! 3D battlefield view: terrain from the embedded height grid, units and
//! buildings as shaded boxes, under fog of war.
//!
//! The scene is drawn into an offscreen colour and depth target during
//! egui's prepare step, then copied into egui's render pass. Keeping our own
//! depth buffer means nothing here depends on how egui sets up its pass.
//! There is no MSAA and the target is only as large as the map panel, so the
//! GPU load stays small.
use eframe::egui::{self, Pos2, Rect};
use eframe::egui_wgpu::{self, wgpu, CallbackResources, CallbackTrait, ScreenDescriptor};
use glam::{Mat4, Vec3, Vec4};
use std::sync::Arc;
use wgpu::util::DeviceExt;

const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct TerrainVertex {
    pub pos: [f32; 3],
    pub color: [f32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct BoxVertex {
    pos: [f32; 3],
    normal: [f32; 3],
}

/// One box: centre of its base, size, colour (alpha unused).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Instance {
    pub base: [f32; 3],
    pub size: [f32; 3],
    pub color: [f32; 4],
}

/// A camera orbiting a ground point, looking north and down.
#[derive(Clone, Copy)]
pub struct Camera {
    pub view_proj: Mat4,
    inverse: Mat4,
    rect: Rect,
    eye: Vec3,
}

impl Camera {
    /// `target` is the ground point in map units, `distance` how far the eye
    /// sits from it.
    pub fn new(rect: Rect, target: Vec3, distance: f32) -> Self {
        let pitch = 0.95_f32; // radians above the horizon
        let eye = target + Vec3::new(0.0, pitch.sin(), pitch.cos()) * distance;
        let view = Mat4::look_at_rh(eye, target, Vec3::Y);
        let aspect = (rect.width() / rect.height().max(1.0)).max(0.1);
        let proj = Mat4::perspective_rh(0.75, aspect, 1.0, distance * 6.0 + 400.0);
        let view_proj = proj * view;
        Self {
            view_proj,
            inverse: view_proj.inverse(),
            rect,
            eye,
        }
    }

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
        Self {
            view_proj,
            inverse: view_proj.inverse(),
            rect,
            eye,
        }
    }

    pub fn eye(&self) -> Vec3 {
        self.eye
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
                // Refine between the last point above ground and this one.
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

/// Everything one frame needs. Terrain vertices are shared and only
/// uploaded when `terrain_version` changes.
pub struct Frame {
    pub camera: Camera,
    pub terrain: Arc<Vec<TerrainVertex>>,
    pub terrain_side: u32,
    pub terrain_version: u64,
    pub instances: Vec<Instance>,
    pub sky: [f64; 3],
}

struct Target {
    size: [u32; 2],
    color: wgpu::TextureView,
    depth: wgpu::TextureView,
    blit: wgpu::BindGroup,
}

pub struct Resources {
    terrain_pipeline: wgpu::RenderPipeline,
    box_pipeline: wgpu::RenderPipeline,
    blit_pipeline: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    uniform_group: wgpu::BindGroup,
    blit_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    box_vertices: wgpu::Buffer,
    box_indices: wgpu::Buffer,
    terrain: Option<(u64, wgpu::Buffer, wgpu::Buffer, u32)>,
    instances: Option<(wgpu::Buffer, usize)>,
    instance_count: u32,
    target: Option<Target>,
}

const SHADER: &str = r#"
struct U { vp: mat4x4<f32> };
@group(0) @binding(0) var<uniform> u: U;

struct Out { @builtin(position) p: vec4<f32>, @location(0) c: vec3<f32> };

@vertex fn vs_terrain(@location(0) pos: vec3<f32>, @location(1) col: vec3<f32>) -> Out {
    var o: Out;
    o.p = u.vp * vec4<f32>(pos, 1.0);
    o.c = col;
    return o;
}

@vertex fn vs_box(
    @location(0) pos: vec3<f32>, @location(1) n: vec3<f32>,
    @location(2) base: vec3<f32>, @location(3) size: vec3<f32>, @location(4) col: vec4<f32>,
) -> Out {
    var o: Out;
    let w = base + pos * size;
    o.p = u.vp * vec4<f32>(w, 1.0);
    let light = normalize(vec3<f32>(0.45, 1.0, 0.35));
    o.c = col.rgb * (0.45 + 0.55 * max(dot(n, light), 0.0));
    return o;
}

@fragment fn fs_color(i: Out) -> @location(0) vec4<f32> {
    return vec4<f32>(i.c, 1.0);
}

@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var smp: sampler;
struct Blit { @builtin(position) p: vec4<f32>, @location(0) uv: vec2<f32> };

@vertex fn vs_blit(@builtin(vertex_index) i: u32) -> Blit {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    var o: Blit;
    o.p = vec4<f32>(uv * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0), 0.0, 1.0);
    o.uv = uv;
    return o;
}

@fragment fn fs_blit(i: Blit) -> @location(0) vec4<f32> {
    return textureSample(tex, smp, i.uv);
}
"#;

/// A unit cube with its base on y = 0, centred on x and z.
fn cube() -> (Vec<BoxVertex>, Vec<u16>) {
    let faces: [([f32; 3], [[f32; 3]; 4]); 5] = [
        (
            [0.0, 1.0, 0.0],
            [
                [-0.5, 1.0, -0.5],
                [0.5, 1.0, -0.5],
                [0.5, 1.0, 0.5],
                [-0.5, 1.0, 0.5],
            ],
        ),
        (
            [0.0, 0.0, 1.0],
            [
                [-0.5, 0.0, 0.5],
                [-0.5, 1.0, 0.5],
                [0.5, 1.0, 0.5],
                [0.5, 0.0, 0.5],
            ],
        ),
        (
            [0.0, 0.0, -1.0],
            [
                [0.5, 0.0, -0.5],
                [0.5, 1.0, -0.5],
                [-0.5, 1.0, -0.5],
                [-0.5, 0.0, -0.5],
            ],
        ),
        (
            [1.0, 0.0, 0.0],
            [
                [0.5, 0.0, 0.5],
                [0.5, 1.0, 0.5],
                [0.5, 1.0, -0.5],
                [0.5, 0.0, -0.5],
            ],
        ),
        (
            [-1.0, 0.0, 0.0],
            [
                [-0.5, 0.0, -0.5],
                [-0.5, 1.0, -0.5],
                [-0.5, 1.0, 0.5],
                [-0.5, 0.0, 0.5],
            ],
        ),
    ];
    let mut v = Vec::new();
    let mut i = Vec::new();
    for (n, quad) in faces {
        let b = v.len() as u16;
        for p in quad {
            v.push(BoxVertex { pos: p, normal: n });
        }
        i.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
    }
    (v, i)
}

/// Build the GPU resources once, when the app starts.
pub fn install(render_state: &egui_wgpu::RenderState) {
    let device = &render_state.device;
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("view3d"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let uniform_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("view3d uniforms"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    });
    let blit_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("view3d blit"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ],
    });
    let scene_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("view3d scene"),
        bind_group_layouts: &[Some(&uniform_layout)],
        immediate_size: 0,
    });
    let blit_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("view3d blit"),
        bind_group_layouts: &[Some(&blit_layout)],
        immediate_size: 0,
    });
    let depth = || {
        Some(wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        })
    };
    let color_target = [Some(wgpu::ColorTargetState {
        format: COLOR,
        blend: None,
        write_mask: wgpu::ColorWrites::ALL,
    })];
    let terrain_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3];
    let terrain_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("view3d terrain"),
        layout: Some(&scene_layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_terrain"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<TerrainVertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &terrain_attrs,
            })],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: depth(),
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_color"),
            compilation_options: Default::default(),
            targets: &color_target,
        }),
        multiview_mask: None,
        cache: None,
    });
    let box_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3];
    let instance_attrs = wgpu::vertex_attr_array![2 => Float32x3, 3 => Float32x3, 4 => Float32x4];
    let box_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("view3d boxes"),
        layout: Some(&scene_layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_box"),
            compilation_options: Default::default(),
            buffers: &[
                Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<BoxVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &box_attrs,
                }),
                Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Instance>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &instance_attrs,
                }),
            ],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: depth(),
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_color"),
            compilation_options: Default::default(),
            targets: &color_target,
        }),
        multiview_mask: None,
        cache: None,
    });
    let blit_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("view3d blit"),
        layout: Some(&blit_pipeline_layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_blit"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_blit"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: render_state.target_format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    });
    let uniform = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("view3d uniforms"),
        size: 64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let uniform_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("view3d uniforms"),
        layout: &uniform_layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: uniform.as_entire_binding(),
        }],
    });
    let (cube_v, cube_i) = cube();
    let box_vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("view3d cube"),
        contents: bytemuck::cast_slice(&cube_v),
        usage: wgpu::BufferUsages::VERTEX,
    });
    let box_indices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("view3d cube indices"),
        contents: bytemuck::cast_slice(&cube_i),
        usage: wgpu::BufferUsages::INDEX,
    });
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("view3d blit"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    render_state
        .renderer
        .write()
        .callback_resources
        .insert(Resources {
            terrain_pipeline,
            box_pipeline,
            blit_pipeline,
            uniform,
            uniform_group,
            blit_layout,
            sampler,
            box_vertices,
            box_indices,
            terrain: None,
            instances: None,
            instance_count: 0,
            target: None,
        });
}

/// Index buffer for a (side x side) vertex grid.
fn grid_indices(side: u32) -> Vec<u32> {
    let mut out = Vec::with_capacity(((side - 1) * (side - 1) * 6) as usize);
    for z in 0..side - 1 {
        for x in 0..side - 1 {
            let a = z * side + x;
            let b = a + 1;
            let c = a + side;
            let d = c + 1;
            out.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    out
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
        let size = [
            ((self.camera.rect.width() * ppp).round() as u32).max(1),
            ((self.camera.rect.height() * ppp).round() as u32).max(1),
        ];
        if res.target.as_ref().is_none_or(|t| t.size != size) {
            let make = |format, usage, label| {
                device
                    .create_texture(&wgpu::TextureDescriptor {
                        label: Some(label),
                        size: wgpu::Extent3d {
                            width: size[0],
                            height: size[1],
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format,
                        usage,
                        view_formats: &[],
                    })
                    .create_view(&wgpu::TextureViewDescriptor::default())
            };
            let color = make(
                COLOR,
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                "view3d color",
            );
            let depth = make(
                DEPTH,
                wgpu::TextureUsages::RENDER_ATTACHMENT,
                "view3d depth",
            );
            let blit = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("view3d blit"),
                layout: &res.blit_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&color),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&res.sampler),
                    },
                ],
            });
            res.target = Some(Target {
                size,
                color,
                depth,
                blit,
            });
        }
        if res
            .terrain
            .as_ref()
            .is_none_or(|t| t.0 != self.terrain_version)
            && self.terrain_side > 1
        {
            let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("view3d terrain"),
                contents: bytemuck::cast_slice(&self.terrain),
                usage: wgpu::BufferUsages::VERTEX,
            });
            let indices = grid_indices(self.terrain_side);
            let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("view3d terrain indices"),
                contents: bytemuck::cast_slice(&indices),
                usage: wgpu::BufferUsages::INDEX,
            });
            res.terrain = Some((
                self.terrain_version,
                vertices,
                index_buffer,
                indices.len() as u32,
            ));
        }
        if !self.instances.is_empty() {
            let bytes = bytemuck::cast_slice(&self.instances);
            if res.instances.as_ref().is_none_or(|i| i.1 < bytes.len()) {
                let capacity = bytes.len().next_power_of_two();
                res.instances = Some((
                    device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("view3d instances"),
                        size: capacity as u64,
                        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    }),
                    capacity,
                ));
            }
            if let Some((buffer, _)) = &res.instances {
                queue.write_buffer(buffer, 0, bytes);
            }
        }
        res.instance_count = self.instances.len() as u32;
        queue.write_buffer(
            &res.uniform,
            0,
            bytemuck::cast_slice(&self.camera.view_proj.to_cols_array()),
        );
        let target = res.target.as_ref().expect("created above");
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("view3d scene"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target.color,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: self.sky[0],
                        g: self.sky[1],
                        b: self.sky[2],
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &target.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_bind_group(0, &res.uniform_group, &[]);
        if let Some((_, vertices, indices, count)) = &res.terrain {
            pass.set_pipeline(&res.terrain_pipeline);
            pass.set_vertex_buffer(0, vertices.slice(..));
            pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..*count, 0, 0..1);
        }
        if let (Some((instances, _)), true) = (&res.instances, res.instance_count > 0) {
            pass.set_pipeline(&res.box_pipeline);
            pass.set_vertex_buffer(0, res.box_vertices.slice(..));
            pass.set_vertex_buffer(1, instances.slice(..));
            pass.set_index_buffer(res.box_indices.slice(..), wgpu::IndexFormat::Uint16);
            pass.draw_indexed(0..30, 0, 0..res.instance_count);
        }
        drop(pass);
        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        render_pass: &mut wgpu::RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        let Some(res) = resources.get::<Resources>() else {
            return;
        };
        let Some(target) = &res.target else {
            return;
        };
        render_pass.set_pipeline(&res.blit_pipeline);
        render_pass.set_bind_group(0, &target.blit, &[]);
        render_pass.draw(0..3, 0..1);
    }
}
