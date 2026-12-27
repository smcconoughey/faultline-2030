//! 3D battlefield: the browser game's terrain, water and models drawn with
//! wgpu (shaders in shader.wgsl), lit by the biome's sun, sky and
//! hemisphere light, with a sun shadow map and fog of war.
//!
//! The scene renders into an offscreen 4x MSAA target during egui's prepare
//! step; post.rs upscales and grades it into egui's pass.
use crate::assets3d::{self, Models, World};
use crate::cull;
use crate::meter;
use crate::post::{self, Post, Slot};
use eframe::egui::{self, Pos2, Rect};
use eframe::egui_wgpu::{self, wgpu, CallbackResources, CallbackTrait, ScreenDescriptor};
use glam::{Mat4, Vec3, Vec4};
use std::sync::Arc;
use wgpu::util::DeviceExt;

pub const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
pub const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// The setting the pipelines and textures were made for: 0 Low, 1 Medium, 2 more.
static KIT: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(2);
fn kit() -> u8 {
    KIT.load(std::sync::atomic::Ordering::Relaxed)
}
/// Samples to a pixel: on Low the upscaler alone smooths the edges.
pub fn samples() -> u32 {
    if kit() == 0 { 1 } else { 4 }
}
const SHAPE: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// Sixteen bits tell heights 1.5 cm apart, well inside the shaders' slack.
const SUN: wgpu::TextureFormat = wgpu::TextureFormat::Depth16Unorm;
const REFL_W: u32 = 1280;
const REFL_H: u32 = 720;
pub const WATER_Y: f32 = 0.04;
/// A simplified model stands in once it is off by less than this on screen.
const LOD_PX: f32 = 0.8;

/// One model part drawn once: its transform and material.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Inst {
    /// `m[0][3]`, always 0 in a placement, carries how far the part moved
    /// since the last frame (0..1), for the upscaler.
    pub m: [[f32; 4]; 4],
    /// Team colour (linear), build cut height.
    pub team: [f32; 4],
    /// Camo paint A (linear), camo scale.
    pub pa: [f32; 4],
    /// Camo paint B, dust amount.
    pub pb: [f32; 4],
    /// Camo paint C, height of the ground a unit stands on.
    pub pc: [f32; 4],
    /// Tint, mode (0 model, 1 foliage, 3 building with photo concrete).
    pub tint: [f32; 4],
    /// Dust colour, photo concrete amount.
    pub dust: [f32; 4],
}

/// `team[3]` of a site nobody holds: whatever shines in it is out.
pub const IDLE: f32 = 4e4;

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

impl Draw {
    /// How far the line round it has come up, if something hides it.
    pub fn veil(&self) -> f32 {
        (self.inst.team[3] - 1e4).max(0.0) % 2000.0 / 1000.0
    }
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
    /// Tangent of half the view, across and up.
    pub lens: [f32; 2],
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
        let up = (fov.to_radians() * 0.5).tan();
        Self { view_proj, inverse: view_proj.inverse(), rect, eye, target, distance, lens: [up * aspect, up] }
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

    /// Whether any of a ball may be on the screen.
    pub fn sees(&self, p: Vec3, r: f32) -> bool {
        let c = self.view_proj * p.extend(1.0);
        let far = |k: usize| r * self.view_proj.row(k).truncate().length();
        c.w > -far(3) && c.x.abs() < c.w + far(0) + far(3) && c.y.abs() < c.w + far(1) + far(3)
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
    /// Wear and soot on the ground, the same way.
    pub trail: (u64, Arc<Vec<u8>>, u32),
    /// Tracks in view, with a version to draw them anew by.
    pub tracks: (u64, Arc<Vec<crate::tracks::Mark>>),
    /// Where loose ground cover piles up.
    pub drift: (u64, Arc<Vec<u8>>, u32),
    pub draws: Vec<Draw>,
    /// Ground units: with a line round those a building or scenery hides
    /// (see veil.rs).
    pub units: Vec<Draw>,
    pub ghosts: Vec<Draw>,
    pub sprites: Vec<crate::fx::Sprite>,
    /// Active real-time PBR dynamic point lights: `([x, y, z, radius], [r, g, b, intensity])`.
    pub lights: Vec<([f32; 4], [f32; 4])>,
    /// Extra exposure from a big explosion, as a fraction.
    pub flash: f32,
    /// Where the power is cut for a while: middle (x, z), radius, how far gone.
    pub dark: [[f32; 4]; 2],
    /// Thermal cones and radar beams.
    pub sensed: crate::sense::Sensed,
    pub time: f32,
    pub shadows: bool,
    /// The match's ground (graded pads, cleared and fallen trees), when
    /// there is a match.
    pub ground: Option<Arc<crate::ground::Ground>>,
    /// Buildings seen so far, once when begun and once when finished, for the
    /// trodden earth round them.
    pub plan: Arc<crate::bases::Plan>,
    /// Trenches and other digging seen so far.
    pub digs: Arc<crate::digs::Digs>,
    /// Where water and snow gather, while there is weather.
    pub basins: Option<Arc<faultline_core::basins::Basins>>,
    /// What gives light on a night map.
    pub night: crate::near::Scene,
    /// Animals in the grass: x, z, how far round them it is pressed down.
    pub trod: Vec<[f32; 3]>,
    /// The light at this hour, and whether it moves on this map (daylight.rs).
    pub look: crate::looks::Look,
    pub moves: bool,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Globals {
    vp: [[f32; 4]; 4],
    inv_vp: [[f32; 4]; 4],
    prev_vp: [[f32; 4]; 4],
    svp: [[f32; 4]; 4],
    svp_far: [[f32; 4]; 4],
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
    /// Loose ground cover: kind (`weather::Cover`), amount; z: height the
    /// snow starts at (0 = none).
    cover: [f32; 4],
    /// Fallen-leaf colours (linear).
    leaf_a: [f32; 4],
    leaf_b: [f32; 4],
    /// x: free, y: frame number (0..64), z: planar reflection enabled, w: clip_y.
    heat_n: [f32; 4],
    /// Active dynamic PBR point lights: xyz = world pos, w = radius.
    lights: [[f32; 4]; 32],
    /// Linear HDR point light colour * intensity.
    light_col: [[f32; 4]; 32],
    /// x: light count, y: target width, z: target height, w: camera distance.
    light_n: [f32; 4],
    /// GPU-instanced 3D grass carpet: x: origin_x, y: origin_z, z: cell step, w: enabled.
    grass_cfg: [f32; 4],
    /// x: scene size over window size.
    fine: [f32; 4],
    /// Sea fog: middle (x, z) and half sizes.
    bank: [f32; 4],
    /// Which lights reach where (`cull::light_cells`).
    light_at: [f32; 4],
    light_in: [[u32; 4]; cull::CELLS * cull::CELLS / 4],
    /// The near light picture: corner (x, z), texels a metre, texels across.
    near: [f32; 4],
    /// Where the picture of the tracks lies (`tracks::Press::draw`).
    ruts: [f32; 4],
    /// Power cuts: middle (x, z), radius, how far gone.
    dark: [[f32; 4]; 2],
    sensed: crate::sense::Sensed,
    storm: [f32; 4],
    /// Way of the sun the ground was painted under, how much of its light is in
    /// the paint (0: the sun stands there still).
    sun0: [f32; 4],
    glow: [f32; 4],
    /// What the fronts bring and leave (`looks::Look`).
    air: [f32; 4],
    front: [f32; 4],
    mist: [f32; 4],
    flood: [f32; 4],
    sky: [f32; 4],
}

impl Globals {
    /// All that goes with the hour. `ground`: the map's own colour, linear.
    fn light(&mut self, look: &crate::looks::Look, ground: [f32; 3]) {
        let lin4 = |h: u32, k: f32| {
            let c = crate::looks::lin(h);
            [c[0] * k, c[1] * k, c[2] * k, 0.0]
        };
        let srgb4 = |h: u32, w: f32| [((h >> 16) & 255) as f32 / 255.0, ((h >> 8) & 255) as f32 / 255.0, (h & 255) as f32 / 255.0, w];
        self.sun = { let s = look.sun_dir(); [s.x, s.y, s.z, look.exposure] };
        // The eye takes some of the colour out of the light by itself.
        self.sun_col = { let (c, k) = (crate::looks::lin(look.sun), look.sun_i); let l = c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722; let f = |v: f32| (v + (l - v) * 0.35) * k; [f(c[0]), f(c[1]), f(c[2]), 0.0] };
        self.hemi_sky = lin4(look.hemi_sky, look.amb_i);
        self.hemi_gnd = lin4(look.hemi_gnd, look.amb_i);
        self.env_top = lin4(look.env_top, 1.0);
        self.env_hor = lin4(look.env_hor, 1.0);
        self.env_gnd = [ground[0] * look.level, ground[1] * look.level, ground[2] * look.level, 0.0];
        self.fog = srgb4(look.fog, look.fog_near);
        self.shallow = lin4(look.shallow, 1.0);
        // w: open sea, with surf.
        self.deep = { let c = lin4(look.deep, 1.0); [c[0], c[1], c[2], self.deep[3]] };
        self.grade_a = srgb4(look.shade_tint, look.sat);
        self.grade_b = srgb4(look.light_tint, look.contrast);
        self.cloud = [look.clouds, look.cloud_dark, 1.0 / look.cloud_size.max(1.0), 1.6];
        self.haze = srgb4(look.haze, look.haze_k);
        self.fine[1] = look.night;
        self.fine[2] = look.lamps;
        self.glow = look.glow;
        self.storm = look.storm;
        self.air = look.air;
        self.front = look.front;
        self.mist = [look.mist[0], look.mist[1], look.mist[2], 0.0];
        self.flood = [look.flood[0], look.flood[1], look.flood[2], 0.0];
        self.sensed.n[3] = look.drive;
        self.hemi_sky[3] = look.flare;
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct TerrVertex {
    pos: [f32; 4],
    nrm: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct GrassVertex {
    pos: [f32; 3],
    nrm: [f32; 3],
    tip: f32,
}

/// The land past the border: each side's stretch of the buffer and bounds,
/// then the flat ground beyond.
struct Skirt {
    buf: wgpu::Buffer,
    sides: Vec<(std::ops::Range<u32>, cull::Bounds)>,
    flat: std::ops::Range<u32>,
}

struct MapRes {
    id: String,
    world: Arc<World>,
    terrain: (wgpu::Buffer, wgpu::Buffer),
    skirt: Skirt,
    /// Its corners, how many, and how many of them the open sea has.
    water: (wgpu::Buffer, u32, u32),
    /// With either picture from above.
    group: [wgpu::BindGroup; 2],
    refl_group: [wgpu::BindGroup; 2],
    /// Water in its hollows, and whose they are.
    pools: Option<(Arc<faultline_core::basins::Basins>, wgpu::Buffer, u32)>,
    /// The same being worked out: the layer of the land's texture and the sheet.
    pooling: Option<(Arc<faultline_core::basins::Basins>, std::thread::JoinHandle<(Vec<u16>, Vec<[f32; 5]>)>)>,
    fx_group: wgpu::BindGroup,
    refl_fx_group: wgpu::BindGroup,
    /// The terrain's squares in its index buffer.
    tiles: Vec<cull::Tile>,
    shore: crate::shore::Shore,
    /// `Shore::sheet`, once it is needed.
    mirror: std::sync::OnceLock<(wgpu::Buffer, u32)>,
    lawn: crate::lawn::Lawn,
    /// Trees, rocks and clutter: one instance buffer, drawn by patches.
    scenery: Option<(wgpu::Buffer, Vec<cull::Patch>)>,
    floor: cull::Floor,
    /// Static warm streetlamp luminaire positions `(x, y, z, radius)` from world dressing.
    lamps: Vec<[f32; 4]>,
    /// Painted street light, on maps set at night.
    night: Option<crate::night::Lights>,
    has_water: bool,
    has_grass: bool,
    base: Globals,
    /// What the match has done to the ground, mirrored here.
    live: Live,
    /// How the ground looks to the models standing on it.
    soil: crate::soil::Soil,
}

/// The ground as drawn, kept in step with the sim's (see `ground.rs`).
struct Live {
    htex: Tex,
    /// Ground layer weights (RGBA: earth, rock, road, paving), painted with
    /// churned earth where dozers and blasts have been.
    splat: Tex,
    splat_px: Vec<u8>,
    /// How much of `Frame::plan` is painted in.
    sites: usize,
    /// Yards and service roads, and the texture they are painted into.
    paint: crate::bases::Paint,
    /// Trenches and the like, in the same texture.
    dug: crate::digs::Paint,
    land: wgpu::TextureView,
    /// Which scenery instances are small growth, cleared from built ground.
    growth: Vec<usize>,
    /// Heights as drawn (eased to the rim at the edge), v x v.
    hts: Vec<f32>,
    /// The same on the terrain mesh's own grid, before digging.
    fine: Vec<f32>,
    rev: Option<u32>,
    /// Ground being worked out anew, and the revision it was last looked at for.
    job: Option<std::thread::JoinHandle<Relief>>,
    seen: Option<u32>,
    blk: Vec<u8>,
    fallen: std::collections::BTreeMap<u32, faultline_core::terrain::Fall>,
    /// The scenery buffer's instances and what each is.
    insts: Vec<Inst>,
    meta: Vec<crate::ground::Meta>,
    trees: Vec<crate::ground::Tree>,
    poses: Vec<crate::ground::Pose>,
    /// Foliage hue of each tree as placed.
    hue: Vec<[f32; 4]>,
    /// Trees coming down: tree, from, to, start time.
    anims: Vec<(u32, crate::ground::Pose, crate::ground::Pose, f32)>,
    /// Terrain visual subdivision factor (2 in Full -> 1.0 m sculpted mesh, 1 in Low -> 2.0 m).
    sub: usize,
    /// Bridge span bays: instance, deck cell and its matrix standing.
    bays: Vec<(u32, u32, [[f32; 4]; 4])>,
}

/// The ground after a building was set on it: heights as `Live` has them, the
/// texels made of them and the shade in those.
struct Relief {
    hts: Vec<f32>,
    fine: Vec<f32>,
    texels: Vec<u16>,
    shade: Vec<[u8; 2]>,
}

/// What each pass draws this frame.
#[derive(Default)]
struct Lists {
    scenery: cull::Runs,
    draws: cull::Runs,
    units: cull::Runs,
    ghosts: Vec<cull::Run>,
    terrain: [Vec<(u32, u32)>; 4],
    /// Levels of detail last frame.
    draws_was: cull::Memory,
    units_was: cull::Memory,
    patches_was: Vec<u8>,
}

struct Tex {
    view: wgpu::TextureView,
    tex: wgpu::Texture,
}

pub struct Resources {
    terrain_pipe: wgpu::RenderPipeline,
    grass_pipe: wgpu::RenderPipeline,
    water_pipe: wgpu::RenderPipeline,
    flood_pipe: wgpu::RenderPipeline,
    above: crate::lying::Above,
    model_pipe: wgpu::RenderPipeline,
    ghost_pipe: wgpu::RenderPipeline,
    ghost_depth: wgpu::RenderPipeline,
    hid_pipe: wgpu::RenderPipeline,
    veil_pipe: wgpu::RenderPipeline,
    /// The shapes of hidden units, for the scene's size, made when first needed.
    hidden: Option<([u32; 2], wgpu::TextureView, wgpu::BindGroup)>,
    feed_layout: wgpu::BindGroupLayout,
    shadow_pipe: wgpu::RenderPipeline,
    terrain_shadow_pipe: wgpu::RenderPipeline,
    fx_pipe: wgpu::RenderPipeline,
    refl_terrain_pipe: wgpu::RenderPipeline,
    refl_model_pipe: wgpu::RenderPipeline,
    mirror_pipe: wgpu::RenderPipeline,
    refl_fx_pipe: wgpu::RenderPipeline,
    sprites: Option<(wgpu::Buffer, u64)>,
    sprite_count: u32,
    post: Post,
    prev_vp: Mat4,
    prev_eye: Vec3,
    /// The wide shadow map: the matrix it was last drawn with, whether it
    /// holds anything, and whether the last frame went without a redraw.
    far_vp: Mat4,
    far_drawn: bool,
    far_kept: bool,
    main_layout: wgpu::BindGroupLayout,
    fx_layout: wgpu::BindGroupLayout,
    fx_books: Tex,
    s_rep: wgpu::Sampler,
    s_clamp: wgpu::Sampler,
    s_cmp: wgpu::Sampler,
    uniform: wgpu::Buffer,
    shadow_far_uniform: wgpu::Buffer,
    refl_uniform: wgpu::Buffer,
    shadow_group: wgpu::BindGroup,
    shadow_far_group: wgpu::BindGroup,
    /// Texels along the near shadow map and the one for the hills.
    shadow_px: u32,
    far_px: u32,
    shadow_view: wgpu::TextureView,
    shadow_far_view: wgpu::TextureView,
    refl_view: wgpu::TextureView,
    refl_depth: wgpu::TextureView,
    /// The reflection, in the slot where other surfaces find the occlusion.
    refl_feed: wgpu::BindGroup,
    grass_vb: wgpu::Buffer,
    grass_ib: wgpu::Buffer,
    tufts: crate::lawn::Tufts,
    grass_idx_count: u32,
    depot: crate::depot::Depot,
    noise: Tex,
    skin: Tex,
    leaf: Tex,
    surf_a: Tex,
    surf_n: Tex,
    tri_k: [f32; 3],
    fow: Option<(u32, u64, wgpu::Texture, wgpu::TextureView)>,
    trail: (u64, wgpu::Texture, wgpu::TextureView),
    press: crate::tracks::Press,
    /// The drifts of loose cover shown, in a free corner of the same picture.
    drift: u64,
    map: Option<MapRes>,
    /// A map's ground in the making, off the frame.
    laying: Option<(String, Arc<World>, std::thread::JoinHandle<Laid>)>,
    instances: Option<(wgpu::Buffer, u64)>,
    lists: Lists,
}

/* ---------- textures ---------- */

fn linear_to_srgb(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// Fill transparent (alpha == 0) RGB pixels from neighbouring opaque leaf pixels
/// via a bounded BFS frontier so bilinear filtering and mipmaps never bleed
/// black fringes onto foliage.
fn dilate_alpha(w: u32, h: u32, data: &[u8]) -> Vec<u8> {
    let (wi, hi) = (w as usize, h as usize);
    let mut out = data.to_vec();
    let mut dist = vec![u8::MAX; wi * hi];
    let mut frontier = Vec::new();
    for y in 0..hi {
        for x in 0..wi {
            let idx = y * wi + x;
            if out[idx * 4 + 3] > 2 {
                dist[idx] = 0;
            }
        }
    }
    for y in 0..hi {
        for x in 0..wi {
            let idx = y * wi + x;
            if dist[idx] != u8::MAX {
                continue;
            }
            let (mut r, mut g, mut b, mut cnt) = (0u32, 0u32, 0u32, 0u32);
            for ny in y.saturating_sub(1)..=(y + 1).min(hi - 1) {
                for nx in x.saturating_sub(1)..=(x + 1).min(wi - 1) {
                    let ni = ny * wi + nx;
                    if dist[ni] == 0 {
                        r += out[ni * 4] as u32;
                        g += out[ni * 4 + 1] as u32;
                        b += out[ni * 4 + 2] as u32;
                        cnt += 1;
                    }
                }
            }
            if cnt > 0 {
                out[idx * 4] = (r / cnt) as u8;
                out[idx * 4 + 1] = (g / cnt) as u8;
                out[idx * 4 + 2] = (b / cnt) as u8;
                dist[idx] = 1;
                frontier.push((x, y));
            }
        }
    }
    for step in 1u8..12 {
        if frontier.is_empty() {
            break;
        }
        let mut next = Vec::new();
        for &(cx, cy) in &frontier {
            let cidx = cy * wi + cx;
            let (cr, cg, cb) = (out[cidx * 4], out[cidx * 4 + 1], out[cidx * 4 + 2]);
            for ny in cy.saturating_sub(1)..=(cy + 1).min(hi - 1) {
                for nx in cx.saturating_sub(1)..=(cx + 1).min(wi - 1) {
                    let ni = ny * wi + nx;
                    if dist[ni] == u8::MAX {
                        out[ni * 4] = cr;
                        out[ni * 4 + 1] = cg;
                        out[ni * 4 + 2] = cb;
                        dist[ni] = step + 1;
                        next.push((nx, ny));
                    }
                }
            }
        }
        frontier = next;
    }
    out
}

/// Alpha-weighted linear-RGB mip chain for cutout foliage cards: eliminates
/// black edge halos and preserves fine needle/twig coverage across distances.
fn mip_chain_alpha(w: u32, h: u32, data: &[u8]) -> Vec<(u32, u32, Vec<u8>)> {
    let base = dilate_alpha(w, h, data);
    let mut out = vec![(w, h, base)];
    while out.last().is_some_and(|l| l.0 > 1 || l.1 > 1) {
        let (pw, ph, prev) = out.last().unwrap();
        let (nw, nh) = ((pw / 2).max(1), (ph / 2).max(1));
        let mut next = vec![0u8; (nw * nh * 4) as usize];
        for y in 0..nh {
            for x in 0..nw {
                let (mut wr, mut wg, mut wb, mut wa) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
                let (mut fr, mut fg, mut fb) = (0.0f32, 0.0f32, 0.0f32);
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let sx = (x * 2 + dx).min(pw - 1);
                    let sy = (y * 2 + dy).min(ph - 1);
                    let o = ((sy * pw + sx) * 4) as usize;
                    let r = assets3d::srgb_to_linear(prev[o] as f32 / 255.0);
                    let g = assets3d::srgb_to_linear(prev[o + 1] as f32 / 255.0);
                    let b = assets3d::srgb_to_linear(prev[o + 2] as f32 / 255.0);
                    let a = prev[o + 3] as f32 / 255.0;
                    wr += r * a;
                    wg += g * a;
                    wb += b * a;
                    wa += a;
                    fr += r;
                    fg += g;
                    fb += b;
                }
                let (r, g, b) = if wa > 1e-4 { (wr / wa, wg / wa, wb / wa) } else { (fr * 0.25, fg * 0.25, fb * 0.25) };
                let avg_a = wa * 0.25;
                let a = if avg_a > 0.015 { (avg_a * 1.12).min(1.0) } else { avg_a };
                let dst = ((y * nw + x) * 4) as usize;
                next[dst] = (linear_to_srgb(r) * 255.0).round() as u8;
                next[dst + 1] = (linear_to_srgb(g) * 255.0).round() as u8;
                next[dst + 2] = (linear_to_srgb(b) * 255.0).round() as u8;
                next[dst + 3] = (a * 255.0).round() as u8;
            }
        }
        out.push((nw, nh, next));
    }
    out
}

fn texture_alpha(device: &wgpu::Device, queue: &wgpu::Queue, label: &str, w: u32, h: u32, data: &[u8], format: wgpu::TextureFormat) -> Tex {
    let chain = mip_chain_alpha(w, h, data);
    let levels = chain.len() as u32;
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: levels,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (level, (lw, lh, px)) in chain.iter().enumerate() {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: level as u32,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            px,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(lw * 4), rows_per_image: Some(*lh) },
            wgpu::Extent3d { width: *lw, height: *lh, depth_or_array_layers: 1 },
        );
    }
    let view = tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2), ..Default::default() });
    Tex { tex, view }
}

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
    let chain = |l: usize| {
        let layer = &data[l * (w * h * 4) as usize..(l + 1) * (w * h * 4) as usize];
        if mips {
            mip_chain(w, h, layer)
        } else {
            vec![(w, h, layer.to_vec())]
        }
    };
    let chains: Vec<Vec<(u32, u32, Vec<u8>)>> = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..layers as usize).map(|l| s.spawn(move || chain(l))).collect();
        jobs.into_iter().map(|j| j.join().expect("making mip levels")).collect()
    });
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
    Tex { view, tex }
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

/// Build a lush 5-blade curved, tapered 3D grass tuft mesh (35 vertices, 75 indices)
/// instanced 116x116 times around the camera as a living wind-swaying meadow carpet.
fn build_grass_mesh() -> (Vec<GrassVertex>, Vec<u16>) {
    let mut verts = Vec::with_capacity(35);
    let mut idx = Vec::with_capacity(75);
    let blades: [(f32, f32, f32, f32, f32); 5] = [
        // (angle_rad, base_offset, height, width, arch_lean)
        (0.12, 0.10, 0.86, 0.128, 0.38),
        (1.38, 0.16, 0.72, 0.118, 0.32),
        (2.62, 0.13, 0.94, 0.132, 0.44),
        (3.88, 0.18, 0.66, 0.112, 0.29),
        (5.12, 0.11, 0.82, 0.124, 0.36),
    ];
    for (ang, off, h, w0, lean) in blades {
        let base = verts.len() as u16;
        let (sa, ca) = ang.sin_cos();
        let dir = Vec3::new(ca, 0.0, sa);
        let side = Vec3::new(-sa, 0.0, ca);
        let root = dir * off;
        let rings: [(f32, f32); 3] = [(0.0, 1.0), (0.45, 0.72), (0.80, 0.36)];
        for &(t, wf) in &rings {
            let arch = t * t * lean;
            let ctr = root + dir * arch + Vec3::Y * (t * h);
            let hw = w0 * 0.5 * wf;
            let n_mid = (dir * (0.38 + t * 0.32) + Vec3::Y * 0.88).normalize();
            let nl = (n_mid - side * 0.28).normalize();
            let nr = (n_mid + side * 0.28).normalize();
            verts.push(GrassVertex { pos: (ctr - side * hw).to_array(), nrm: nl.to_array(), tip: t });
            verts.push(GrassVertex { pos: (ctr + side * hw).to_array(), nrm: nr.to_array(), tip: t });
        }
        let tip_p = root + dir * lean + Vec3::Y * h;
        let tip_n = (dir * 0.65 + Vec3::Y * 0.76).normalize();
        verts.push(GrassVertex { pos: tip_p.to_array(), nrm: tip_n.to_array(), tip: 1.0 });
        // 2 quads + 1 pointed tip triangle = 5 triangles.
        idx.extend_from_slice(&[
            base, base + 1, base + 2,
            base + 1, base + 3, base + 2,
            base + 2, base + 3, base + 4,
            base + 3, base + 5, base + 4,
            base + 4, base + 5, base + 6,
        ]);
    }
    (verts, idx)
}

/* ---------- pipelines ---------- */

pub fn install(render_state: &egui_wgpu::RenderState) {
    KIT.store(crate::prefs::get().graphics.min(2), std::sync::atomic::Ordering::Relaxed);
    let device = &render_state.device;
    let queue = &render_state.queue;
    let t0 = std::time::Instant::now();
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("battlefield"),
        source: wgpu::ShaderSource::Wgsl({
            let text = [("shader.wgsl", include_str!("shader.wgsl")), ("land.wgsl", include_str!("land.wgsl")), ("digs.wgsl", include_str!("digs.wgsl")), ("beasts.wgsl", include_str!("beasts.wgsl")), ("lying.wgsl", include_str!("lying.wgsl"))].map(|(name, own)| crate::tour::text(name, own)).concat();
            if kit() == 0 { text.replace("const LITE: bool = false;", "const LITE: bool = true;") } else { text }.into()
        }),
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
            tex_entry(15, D2Array),
            tex_entry(16, D2Array),
            tex_entry(17, D2),
            wgpu::BindGroupLayoutEntry {
                binding: 18,
                visibility: all,
                ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: D2, multisampled: false },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 19,
                visibility: all,
                ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: D2, multisampled: false },
                count: None,
            },
        ],
    });
    let shadow_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("battlefield shadow"),
        entries: &[uni, samp(1, wgpu::SamplerBindingType::Filtering), tex_entry(12, D2)],
    });
    let feed_layout = post::feed_layout(device);
    let layout = |l: &[Option<&wgpu::BindGroupLayout>]| {
        device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: l, immediate_size: 0 })
    };
    let main_pl = layout(&[Some(&main_layout), Some(&feed_layout)]);
    let shadow_pl = layout(&[Some(&shadow_layout)]);
    let fx_layout = crate::books::layout(device);
    let fx_pl = layout(&[Some(&fx_layout)]);
    let depth = |write: bool| {
        Some(wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(write),
            depth_compare: Some(wgpu::CompareFunction::LessEqual),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        })
    };
    let ms = wgpu::MultisampleState { count: samples(), mask: !0, alpha_to_coverage_enabled: false };
    let opaque = [Some(wgpu::ColorTargetState { format: COLOR, blend: None, write_mask: wgpu::ColorWrites::ALL })];
    let blended = [Some(wgpu::ColorTargetState { format: COLOR, blend: Some(wgpu::BlendState::ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })];
    let terr_attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4];
    let terr_buf = [Some(wgpu::VertexBufferLayout { array_stride: 32, step_mode: wgpu::VertexStepMode::Vertex, attributes: &terr_attrs })];
    let model_attrs = wgpu::vertex_attr_array![0 => Snorm16x4, 1 => Unorm8x4, 2 => Unorm16x2, 3 => Uint32x2];
    let inst_attrs = wgpu::vertex_attr_array![6 => Float32x4, 7 => Float32x4, 8 => Float32x4, 9 => Float32x4, 10 => Float32x4, 11 => Float32x4, 12 => Float32x4, 13 => Float32x4, 14 => Float32x4, 15 => Float32x4];
    let model_bufs = [
        Some(wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<assets3d::Packed>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &model_attrs }),
        Some(wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<Inst>() as u64, step_mode: wgpu::VertexStepMode::Instance, attributes: &inst_attrs }),
    ];
    let cull = wgpu::PrimitiveState { cull_mode: Some(wgpu::Face::Back), ..Default::default() };
    let pipe = |label: &str, pl: &wgpu::PipelineLayout, vs: &str, fs: Option<&str>, bufs: &[Option<wgpu::VertexBufferLayout>], targets: &[Option<wgpu::ColorTargetState>], depth_write: bool, prim: wgpu::PrimitiveState, ms: wgpu::MultisampleState, bias: bool| {
        let mut ds = depth(depth_write);
        if bias {
            if let Some(d) = &mut ds {
                d.format = SUN;
                d.bias = wgpu::DepthBiasState { constant: 1, slope_scale: 1.8, clamp: 0.0 };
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
    let grass_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32];
    let grass_buf = [Some(wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<GrassVertex>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &grass_attrs,
    }), Some(wgpu::VertexBufferLayout { array_stride: 4, step_mode: wgpu::VertexStepMode::Instance, attributes: &wgpu::vertex_attr_array![3 => Uint32] })];
    let grass_pipe = pipe("grass", &main_pl, "vs_grass", Some("fs_grass"), &grass_buf, &opaque, true, wgpu::PrimitiveState::default(), ms, false);
    let water_attrs = wgpu::vertex_attr_array![0 => Float32x4];
    let water_buf = [Some(wgpu::VertexBufferLayout { array_stride: 16, step_mode: wgpu::VertexStepMode::Vertex, attributes: &water_attrs })];
    let water_pipe = pipe("water", &main_pl, "vs_water", Some("fs_water"), &water_buf, &blended, false, wgpu::PrimitiveState::default(), ms, false);
    let flood_attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32];
    let flood_buf = [Some(wgpu::VertexBufferLayout { array_stride: 20, step_mode: wgpu::VertexStepMode::Vertex, attributes: &flood_attrs })];
    let flood_pipe = pipe("flood", &main_pl, "vs_flood", Some("fs_flood"), &flood_buf, &blended, false, wgpu::PrimitiveState::default(), ms, false);
    let model_pipe = pipe("models", &main_pl, "vs_model", Some("fs_model"), &model_bufs, &opaque, true, cull, ms, false);
    let ghost_pipe = pipe("ghost", &main_pl, "vs_model", Some("fs_ghost"), &model_bufs, &blended, false, cull, ms, false);
    // Depth first, so its many parts lie one layer deep and stay glass.
    let unseen = [Some(wgpu::ColorTargetState { format: COLOR, blend: None, write_mask: wgpu::ColorWrites::empty() })];
    let ghost_depth = pipe("ghost depth", &main_pl, "vs_model", Some("fs_ghost"), &model_bufs, &unseen, true, cull, ms, false);
    // Single-sample planar water reflection pipelines (flipped winding on models
    // because mirroring across y = WATER_Y inverts triangle handedness).
    let no_ms = wgpu::MultisampleState::default();
    let refl_cull = wgpu::PrimitiveState { cull_mode: Some(wgpu::Face::Front), ..Default::default() };
    let refl_terrain_pipe = pipe("refl terrain", &main_pl, "vs_terrain", Some("fs_terrain"), &terr_buf, &opaque, true, wgpu::PrimitiveState::default(), no_ms, false);
    // Where there is water, and a little round it for the waves: the mirror
    // picture is drawn nowhere else.
    let mirror_pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("where water is"),
        layout: Some(&main_pl),
        vertex: wgpu::VertexState { module: &module, entry_point: Some("vs_mirror"), compilation_options: Default::default(), buffers: &[Some(wgpu::VertexBufferLayout { array_stride: 8, step_mode: wgpu::VertexStepMode::Vertex, attributes: &wgpu::vertex_attr_array![0 => Float32x2] })] },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: depth(true).map(|d| wgpu::DepthStencilState { depth_compare: Some(wgpu::CompareFunction::Always), ..d }),
        multisample: no_ms,
        fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some("fs_mirror"), compilation_options: Default::default(), targets: &unseen }),
        multiview_mask: None,
        cache: None,
    });
    let refl_model_pipe = pipe("refl models", &main_pl, "vs_model", Some("fs_model"), &model_bufs, &opaque, true, refl_cull, no_ms, false);
    // Hidden units: their shapes, and the line round them laid on the scene.
    let shape = [Some(wgpu::ColorTargetState { format: SHAPE, blend: None, write_mask: wgpu::ColorWrites::ALL })];
    let hid_pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("hidden units"),
        layout: Some(&main_pl),
        vertex: wgpu::VertexState { module: &module, entry_point: Some("vs_hid"), compilation_options: Default::default(), buffers: &model_bufs },
        primitive: cull,
        depth_stencil: None,
        multisample: no_ms,
        fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some("fs_hid"), compilation_options: Default::default(), targets: &shape }),
        multiview_mask: None,
        cache: None,
    });
    // Alpha is left alone: it says how still the scene is.
    let over = [Some(wgpu::ColorTargetState { format: COLOR, blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: wgpu::ColorWrites::COLOR })];
    let veil_pipe = pipe("line round hidden units", &main_pl, "vs_veil", Some("fs_veil"), &[], &over, false, wgpu::PrimitiveState::default(), ms, false);
    let shadow_pipe = pipe("shadow", &shadow_pl, "vs_shadow", Some("fs_shadow"), &model_bufs, &[], true, wgpu::PrimitiveState::default(), wgpu::MultisampleState::default(), true);
    let terrain_shadow_pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("terrain shadow"),
        layout: Some(&shadow_pl),
        vertex: wgpu::VertexState { module: &module, entry_point: Some("vs_terrain_shadow"), compilation_options: Default::default(), buffers: &terr_buf },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: SUN,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::LessEqual),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState { constant: 3, slope_scale: 2.6, clamp: 0.0 },
        }),
        multisample: wgpu::MultisampleState::default(),
        fragment: None,
        multiview_mask: None,
        cache: None,
    });
    let fx_attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4];
    let fx_buf = [Some(wgpu::VertexBufferLayout { array_stride: 64, step_mode: wgpu::VertexStepMode::Instance, attributes: &fx_attrs })];
    let premul = [Some(wgpu::ColorTargetState {
        format: COLOR,
        blend: Some(wgpu::BlendState {
            color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add },
            // Alpha says how still the scene is (see fs_model): smoke and fire are not.
            alpha: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::Zero, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add },
        }),
        write_mask: wgpu::ColorWrites::ALL,
    })];
    let fx_pipe = pipe("effects", &fx_pl, "vs_fx", Some("fs_fx"), &fx_buf, &premul, false, wgpu::PrimitiveState::default(), ms, false);
    let refl_fx_pipe = pipe("refl effects", &fx_pl, "vs_fx", Some("fs_fx"), &fx_buf, &premul, false, wgpu::PrimitiveState::default(), no_ms, false);
    let s_rep = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("repeat"),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        address_mode_w: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        anisotropy_clamp: [2, 4, 8][usize::from(kit())],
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
    let shadow_far_uniform = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("battlefield shadow far globals"),
        size: std::mem::size_of::<Globals>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let refl_uniform = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("battlefield refl globals"),
        size: std::mem::size_of::<Globals>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let (grass_verts, grass_indices) = build_grass_mesh();
    let grass_idx_count = grass_indices.len() as u32;
    let grass_vb = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("grass tuft vb"),
        contents: bytemuck::cast_slice(&grass_verts),
        usage: wgpu::BufferUsages::VERTEX,
    });
    let tufts = crate::lawn::Tufts {
        buf: device.create_buffer(&wgpu::BufferDescriptor { label: Some("grass tufts"), size: u64::from(crate::lawn::SIDE * crate::lawn::SIDE) * 4, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }),
        ids: Vec::new(),
        thick: Vec::new(),
    };
    let grass_ib = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("grass tuft ib"),
        contents: bytemuck::cast_slice(&grass_indices),
        usage: wgpu::BufferUsages::INDEX,
    });

    let srgb = wgpu::TextureFormat::Rgba8UnormSrgb;
    let lin = wgpu::TextureFormat::Rgba8Unorm;
    let (n, px) = crate::books::sheets(crate::prefs::get().low());
    let fx_books = texture(device, queue, "effects", n, n, 4, &px, lin, true, true);
    let noise = texture(device, queue, "noise", 256, 256, 1, &noise_rgba(), lin, true, false);
    let t = assets3d::rgba(assets3d::SKIN_GZ);
    let skin = texture(device, queue, "skin", t.w, t.h, 1, &t.data, srgb, true, false);
    // Two layers, for there is no room for another texture: the tracks, and
    // the map's grids of wear and of drifted cover in corners of the second.
    let trail = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("trails"),
        size: wgpu::Extent3d { width: crate::tracks::N, height: crate::tracks::N, depth_or_array_layers: 2 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let press = crate::tracks::Press::new(device, &trail);
    let view = trail.create_view(&Default::default());
    let trail = (u64::MAX, trail, view);
    let t = assets3d::rgba(crate::tour::asset("leaf.rgba.gz", assets3d::LEAF_GZ));
    let leaf = texture_alpha(device, queue, "leaf", t.w, t.h, &t.data, srgb);
    // Low does without the bumps.
    let surf_n = if kit() == 0 {
        texture(device, queue, "surf n", 1, 1, 1, &[128, 128, 255, 255], lin, false, true)
    } else {
        let t = assets3d::rgba(assets3d::SURF_N_GZ);
        texture(device, queue, "surf n", t.w, t.h, t.layers, &t.data, lin, true, true)
    };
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
    // After the surfaces come stains, painted marks and last the concrete photo.
    let t = assets3d::rgba(assets3d::SURF_A_GZ);
    let mut sheets = t.data.clone();
    sheets.extend_from_slice(&assets3d::rgba(crate::tour::asset("tex/grime.rgba.gz", assets3d::GRIME_GZ)).data);
    sheets.extend_from_slice(&concrete);
    let surf_a = texture(device, queue, "surf a", t.w, t.h, t.layers + 3, &sheets, srgb, true, true);

    // Low has one map for all it shows, and none for the hills far off.
    let [shadow_px, far_px] = [[2048, 16], [3072, 2048], [4096, 2048]][usize::from(kit())];
    let shadow_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("sun shadow"),
        size: wgpu::Extent3d { width: shadow_px, height: shadow_px, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: SUN,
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
    let shadow_far_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("sun shadow far"),
        size: wgpu::Extent3d { width: far_px, height: far_px, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: SUN,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let shadow_far_view = shadow_far_tex.create_view(&Default::default());
    let shadow_far_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("shadow far"),
        layout: &shadow_layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: shadow_far_uniform.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&s_rep) },
            wgpu::BindGroupEntry { binding: 12, resource: wgpu::BindingResource::TextureView(&leaf.view) },
        ],
    });
    let above = {
        let side = crate::lying::side(crate::prefs::get().low());
        let views = [0, 1].map(|_| device.create_texture(&wgpu::TextureDescriptor {
            label: Some("the map from above"),
            size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: SUN,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        }).create_view(&Default::default()));
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("the map from above, globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("the map from above"),
            layout: &shadow_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&s_rep) },
                wgpu::BindGroupEntry { binding: 12, resource: wgpu::BindingResource::TextureView(&leaf.view) },
            ],
        });
        crate::lying::Above { views, on: 0, uniform, group, was: None, next: None }
    };
    let refl_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("water reflection"),
        size: wgpu::Extent3d { width: REFL_W, height: REFL_H, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: COLOR,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let refl_view = refl_tex.create_view(&Default::default());
    let refl_depth_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("water reflection depth"),
        size: wgpu::Extent3d { width: REFL_W, height: REFL_H, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: DEPTH,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let refl_depth = refl_depth_tex.create_view(&Default::default());
    let refl_feed = post::feed_group(device, &feed_layout, &refl_view);

    let post = Post::new(device, queue, render_state.target_format, &uniform, &s_clamp, &s_cmp, &shadow_far_view, feed_layout.clone());
    render_state.renderer.write().callback_resources.insert(Resources {
        terrain_pipe,
        grass_pipe,
        water_pipe,
        flood_pipe,
        above,
        model_pipe,
        ghost_pipe,
        ghost_depth,
        hid_pipe,
        veil_pipe,
        hidden: None,
        feed_layout,
        shadow_pipe,
        terrain_shadow_pipe,
        fx_pipe,
        refl_terrain_pipe,
        refl_model_pipe,
        mirror_pipe,
        refl_fx_pipe,
        sprites: None,
        sprite_count: 0,
        prev_vp: Mat4::IDENTITY,
        prev_eye: Vec3::ZERO,
        far_vp: Mat4::IDENTITY,
        far_drawn: false,
        far_kept: false,
        main_layout,
        fx_layout,
        fx_books,
        s_rep,
        s_clamp,
        s_cmp,
        uniform,
        shadow_far_uniform,
        refl_uniform,
        shadow_group,
        shadow_far_group,
        shadow_px,
        far_px,
        shadow_view,
        shadow_far_view,
        refl_view,
        refl_depth,
        refl_feed,
        grass_vb,
        grass_ib,
        tufts,
        grass_idx_count,
        depot: Default::default(),
        noise,
        skin,
        leaf,
        surf_a,
        surf_n,
        tri_k,
        fow: None,
        trail,
        press,
        drift: u64::MAX,
        map: None,
        laying: None,
        instances: None,
        lists: Lists::default(),
        post,
    });
    eprintln!("graphics: {} set up in {:.0} ms", ["Low", "Medium", "High"][usize::from(kit())], t0.elapsed().as_secs_f32() * 1000.0);
}

/// Made anew when the player picked a setting that needs other textures and
/// pipelines; the map follows with the next frame.
pub fn refit(render_state: &egui_wgpu::RenderState) {
    if crate::prefs::get().graphics.min(2) != kit() {
        install(render_state);
    }
}

/* ---------- per map ---------- */

fn sstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Whether a map has levels: plateaus, sunken valleys, ramps between them.
fn levelled(w: &World) -> bool {
    let Some(m) = w.info["id"].as_str().and_then(crate::cat::map) else { return false };
    m["table"].as_f64().is_some_and(|t| t > 0.0) || ["sector", "center"].iter().any(|s| ["plateaus", "massifs", "basins", "valleys", "ramps"].iter().any(|k| m[*s][*k].is_array()))
}

/// Height the snow starts at on a map of green country, metres; 0 for none.
pub fn snowline(w: &World) -> f32 {
    w.info["id"].as_str().and_then(crate::cat::map).and_then(|m| m["snowline"].as_f64()).unwrap_or(0.0) as f32
}

/// Height of the flat ground far past the border.
pub fn far_height(w: &World) -> f32 {
    if w.sea { -4.0 } else { 1.5 }
}

/// Height the drawn ground meets the border of a land map at, nearest to
/// (x, z): the map's own, in even runs between posts eight metres apart, as
/// the ground past it (land.rs) is laid out.
pub fn edge_height(w: &World, x: f32, z: f32) -> f32 {
    let half = w.half;
    let across = x.abs() > z.abs();
    let (side, along) = if across { (x, z) } else { (z, x) };
    let side = half.copysign(side);
    let u = (along.clamp(-half, half) + half) / 8.0;
    let most = if levelled(w) { 60.0 } else { 4.5 };
    let post = |k: f32| {
        let t = (k * 8.0 - half).min(half);
        let h = if across { w.height(side, t) } else { w.height(t, side) };
        h.clamp(0.6, most)
    };
    post(u.floor()) + (post(u.floor() + 1.0) - post(u.floor())) * u.fract()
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

/// San Francisco's bridges: tower model, height of its saddle, where along the deck.
const SPANS: [(&str, f32, [f32; 2]); 3] = [("gg", 29.6, [0.24, 0.76]), ("bay", 25.6, [0.22, 0.78]), ("bay", 25.6, [0.5, 0.5])];

/// Where a map's bridge towers stand.
pub fn bridge_towers(w: &World) -> Vec<(f32, f32)> {
    if w.info["id"].as_str() != Some("sanfrancisco") {
        return Vec::new();
    }
    w.decks.iter().zip(SPANS).flat_map(|(b, (_, _, t))| t.map(|k| (b.a.0 + b.dir.0 * k * b.len, b.a.1 + b.dir.1 * k * b.len))).collect()
}

/// Towers and cables over a deck; each length of cable goes down with the
/// bay it carries.
fn suspension(b: &assets3d::Deck, kind: &str, top: f32, towers: [f32; 2], out: &mut Vec<Draw>, meta: &mut Vec<crate::ground::Meta>, cell_of: &dyn Fn(f32, f32) -> u32) {
    use crate::ground::Meta;
    let models = assets3d::models();
    let deck = b.top;
    // The deck runs through a tower along its x.
    let yaw = glam::Quat::from_rotation_y(-b.dir.1.atan2(b.dir.0));
    let at = |s: f32, y: f32, side: f32| Vec3::new(b.a.0 + b.dir.0 * s - b.dir.1 * side, y, b.a.1 + b.dir.1 * s + b.dir.0 * side);
    let mut put = |name: &str, m: Mat4, what: Meta| {
        let Some(mi) = models.get(name) else { return };
        let model = &models.list[mi];
        for k in 0..model.parts.len() {
            let mut inst = civ_inst();
            inst.m = m.to_cols_array_2d();
            (inst.dust[3], inst.pb[3]) = (0.1, 0.05);
            inst.tint = [1.0, 1.0, 1.0, 2.0];
            out.push(Draw { part: model.first + k as u32, inst });
            meta.push(what);
        }
    };
    let (t0, t1) = (towers[0] * b.len, towers[1] * b.len);
    for (i, s) in [t0, t1].into_iter().enumerate() {
        if i == 0 || t1 - t0 > 1.0 {
            put(&format!("prop:{kind}_tower"), Mat4::from_rotation_translation(yaw, at(s, 0.0, 0.0)), Meta::Fixed);
        }
    }
    let low = deck + 2.6;
    let height = |s: f32| {
        if s > t0 && s < t1 {
            let q = (s - t0) / (t1 - t0) * 2.0 - 1.0;
            low + (top - low) * q * q
        } else {
            let q = if s <= t0 { s / t0.max(0.1) } else { (b.len - s) / (b.len - t1).max(0.1) };
            deck + 0.8 + (top - deck - 0.8) * (q * 0.62 + q * q * 0.38)
        }
    };
    // Bays of cable between the towers' own lines, so none misses a saddle.
    let mut stops = vec![0.0f32];
    for (from, to) in [(0.0, t0), (t0, t1), (t1, b.len)] {
        let n = ((to - from) / 5.0).round().max(0.0) as usize;
        stops.extend((1..=n).map(|i| from + (to - from) * i as f32 / n as f32));
    }
    for side in [-1.0f32, 1.0] {
        let off = side * if kind == "gg" { 6.9 } else { 6.5 };
        for (i, w) in stops.windows(2).enumerate() {
            let (p, q) = (at(w[0], height(w[0]), off), at(w[1], height(w[1]), off));
            let mid = (p + q) * 0.5;
            let bay = Meta::Bay(cell_of(mid.x, mid.z));
            let turn = |d: Vec3| glam::Quat::from_rotation_arc(Vec3::Z, d.normalize_or(Vec3::Z));
            put(&format!("env:cable_{kind}"), Mat4::from_scale_rotation_translation(Vec3::new(0.42, 0.42, (q - p).length() + 0.15), turn(q - p), p), bay);
            let foot = at(w[1], deck, off);
            if q.y - deck > 1.6 && (w[1] - t0).abs() > 1.0 && (w[1] - t1).abs() > 1.0 {
                put(&format!("env:cable_{kind}"), Mat4::from_scale_rotation_translation(Vec3::new(0.13, 0.13, q.y - deck), turn(Vec3::Y), foot), bay);
            }
            if kind == "bay" || i % 2 == 0 {
                put("env:bulb", Mat4::from_translation(q + Vec3::Y * 0.4), bay);
            }
        }
    }
}

/// Scenery instances (trees, rocks, clutter) for a map, as draws, with
/// what each is (parallel to the draws) and the trees as placed.
/// Woods and boulders past the edge of the map.
fn beyond(id: &str, w: &World, look: &crate::looks::Look, out: &mut Vec<Draw>) {
    let models = assets3d::models();
    let rock = w.bio_rgb("rock");
    for (k, (tree, x, y, z, s, rot)) in crate::land::beyond(id, w).into_iter().enumerate() {
        let ty = if w.tree_types.is_empty() { "oak" } else { &w.tree_types[k % w.tree_types.len()] };
        let sp = crate::flora::species(w, ty, x, z);
        let id = if tree { format!("tree:{sp}") } else { crate::boulders::id(x, z).to_owned() };
        let Some(mi) = models.get(&id) else { continue };
        let mut inst = Inst::new(Mat4::from_scale_rotation_translation(Vec3::splat(s), glam::Quat::from_rotation_y(rot), Vec3::new(x, y - 0.2, z)));
        if tree {
            inst.tint = [1.0; 4];
            inst.dust = crate::flora::leaf(look, sp, x, z);
        } else {
            inst.tint = [rock[0], rock[1], rock[2], 3.0];
        }
        let model = &models.list[mi];
        out.extend((0..model.parts.len()).map(|k| Draw { part: model.first + k as u32, inst }));
    }
}

pub fn scenery(w: &World, look: &crate::looks::Look, land: &crate::land::Land) -> (Vec<Draw>, Vec<crate::ground::Meta>, Vec<crate::ground::Tree>) {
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
    for (_i, (t, p)) in w.trees.iter().enumerate().filter(|(_, (_, p))| open(p)) {
        let ty = crate::flora::species(w, w.tree_types.get(*t as usize).map_or("oak", String::as_str), p.x, p.z);
        let lean_x = (crate::dressing::hash(p.x, p.z, 9) - 0.5) * 0.14;
        let lean_z = (crate::dressing::hash(p.x, p.z, 10) - 0.5) * 0.14;
        let sx = p.s * (0.88 + crate::dressing::hash(p.x, p.z, 28) * 0.26);
        let sz = p.s * (0.88 + crate::dressing::hash(p.x, p.z, 29) * 0.26);
        let sy_mul = 0.84 + crate::dressing::hash(p.x, p.z, 30) * 0.38;
        let Some(mi) = models.get(&format!("tree:{ty}")) else { continue };
        let model = &models.list[mi];
        let rot = glam::Quat::from_rotation_y(p.rot) * glam::Quat::from_rotation_x(lean_x) * glam::Quat::from_rotation_z(lean_z);
        let m = Mat4::from_scale_rotation_translation(Vec3::new(sx, p.s * sy_mul, sz), rot, Vec3::new(p.x, p.y - 0.14, p.z));
        for k in 0..model.parts.len() {
            let mut inst = Inst::new(m);
            inst.tint = [1.0; 4];
            inst.dust = crate::flora::leaf(look, ty, p.x, p.z);
            out.push(Draw { part: model.first + k as u32, inst });
        }
        meta.resize(out.len(), Meta::Tree(trees.len() as u32));
        trees.push(crate::ground::Tree { x: p.x, y: p.y, z: p.z, s: p.s, sy: sy_mul, rot: p.rot, cell: cell_of(p.x, p.z), insts: Vec::new() });
    }
    let rock = w.bio_rgb("rock");
    for (i, p) in w.rocks.iter().enumerate().filter(|(_, p)| open(p)) {
        let v = 0.85 + crate::dressing::hash(p.x, p.z, 31) * 0.3;
        let tilt_x = (crate::dressing::hash(p.x, p.z, 32) - 0.5) * 0.26;
        let tilt_z = (crate::dressing::hash(p.x, p.z, 33) - 0.5) * 0.26;
        let Some(mi) = models.get(crate::boulders::id(p.x, p.z)) else { continue };
        let model = &models.list[mi];
        let rot = glam::Quat::from_rotation_y(p.rot) * glam::Quat::from_rotation_x(tilt_x) * glam::Quat::from_rotation_z(tilt_z);
        // On a cliff face it would hang in the air: it has rolled to the foot.
        let mut at = Vec3::new(p.x, p.y, p.z);
        for _ in 0..12 {
            let (dx, dz) = ((w.height(at.x + 1.0, at.z) - w.height(at.x - 1.0, at.z)) * 0.5, (w.height(at.x, at.z + 1.0) - w.height(at.x, at.z - 1.0)) * 0.5);
            let l = dx.hypot(dz);
            let (x, z) = (at.x - dx / l.max(0.01) * 0.8, at.z - dz / l.max(0.01) * 0.8);
            if l < 0.55 || w.above(x, z) < 0.7 {
                break;
            }
            at = Vec3::new(x, w.height(x, z), z);
        }
        let m = Mat4::from_scale_rotation_translation(Vec3::new(p.s, p.s * (0.85 + (i % 4) as f32 * 0.1), p.s), rot, at - Vec3::Y * 0.25);
        for k in 0..model.parts.len() {
            let mut inst = Inst::new(m);
            // mode 3.0 + dust.w = 0.0 -> map boulders gather winter snow / desert sand seamlessly.
            inst.tint = [rock[0] * v, rock[1] * v, rock[2] * v, 3.0];
            out.push(Draw { part: model.first + k as u32, inst });
        }
        meta.resize(out.len(), Meta::Rock(cell_of(p.x, p.z)));
    }
    // Dry tufts only: green meadows get their grass from `dressing`.
    let winter = w.info["biome"].as_str() == Some("winter");
    let sandy = w.info["biome"].as_str() == Some("desert");
    for (_, list) in w.clutter.iter().filter(|(k, _)| k.starts_with("dry")) {
        for p in list.iter().filter(|p| open(p) && land.snow(w, p.x, p.z) < 0.12) {
            let at = out.len();
            if winter {
                // Grass lies under the snow; a few seedling firs look out.
                if crate::dressing::hash(p.x, p.z, 836) < 0.5 {
                    let q = assets3d::Place { s: p.s * 0.24, ..*p };
                    place(&mut out, "tree:snowpine3", &q, 1.1, -0.04, [1.0, 1.0, 1.0, 1.0], 0.0);
                }
                continue;
            }
            // Low tufts on open sand, not man-high fronds.
            let q = assets3d::Place { s: p.s * if sandy { 0.5 } else { 1.0 }, ..*p };
            place(&mut out, "env:grass_patch", &q, 0.8, -0.04, [1.0, 1.0, 1.0, 1.0], 0.0);
            out[at..].iter_mut().for_each(|d| d.inst.dust = crate::flora::tuft(look, land.ground(w, p.x, p.z), p.x, p.z));
        }
    }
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
    meta.resize(out.len(), Meta::Shift);
    // Bridges: 6 m deck bays end to end with a pier under every second one,
    // and a ramp from each end down into the ground.
    if let (Some(span), Some(ramp)) = (models.get("prop:bridge"), models.get("mark:ramp")) {
        for b in &w.decks {
            let deck = b.top;
            let bays = (b.len / 6.0).ceil().max(1.0) as usize;
            let (sx, sz) = (b.len / (bays as f32 * 6.0), b.half / 4.5);
            let yaw = glam::Quat::from_rotation_y(-b.dir.1.atan2(b.dir.0));
            let at = |s: f32, y: f32| Vec3::new(b.a.0 + b.dir.0 * s, y, b.a.1 + b.dir.1 * s);
            // `cell`: the deck cell under a span bay, whose parts (all but
            // the pier) come down when the sim drops the bridge.
            // Its asphalt is that of the roads it joins.
            let foot = at(-assets3d::RAMP - 9.0, 0.0);
            let tar = crate::land::asphalt(w, look, land.ground(w, foot.x, foot.z));
            let tar = [tar[0] / 0.054, tar[1] / 0.05, tar[2] / 0.047];
            // Nothing stands in the channel under an arch or a pylon's cables.
            let hung = crate::canal::great_bridge(w, b).is_some();
            let mut bay = |model: usize, m: Mat4, pier: bool, lamp: bool, cell: Option<u32>| {
                let model = &models.list[model];
                for (k, part) in model.parts.iter().enumerate() {
                    if part.name == "pier" && !pier || part.name == "lamp" && !lamp {
                        continue;
                    }
                    let mut inst = civ_inst();
                    inst.m = m.to_cols_array_2d();
                    if part.name == "pier" {
                        // Long enough for a high deck.
                        let at = m.w_axis;
                        let k = ((at.y - w.height(at.x, at.z).max(w.still(at.x, at.z) - 3.0) + 0.6) / 6.7).max(1.0);
                        inst.m = (m * Mat4::from_scale(Vec3::new(1.0, k, 1.0))).to_cols_array_2d();
                    }
                    // As even and as warm as the road that leads onto it.
                    (inst.dust[3], inst.pb[3]) = (0.15, 0.06);
                    // Not 3.0: that wears snow and sand in patches.
                    inst.tint = if w.info["biome"].as_str() == Some("winter") { [1.65, 1.62, 1.62, 2.0] } else { [1.1, 1.0, 0.88, 2.0] };
                    inst.pa[..3].copy_from_slice(&tar);
                    out.push(Draw { part: model.first + k as u32, inst });
                    meta.push(match cell {
                        Some(c) if part.name != "pier" => Meta::Bay(c),
                        _ => Meta::Fixed,
                    });
                }
            };
            for i in 0..bays {
                let s = (i as f32 + 0.5) * b.len / bays as f32;
                let p = at(s, deck);
                // Where the road crosses an island the ground carries it.
                if [-2.9, 0.0, 2.9].iter().all(|o| { let q = at(s + o, 0.0); w.height(q.x, q.z) > deck - 0.2 }) {
                    continue;
                }
                // Turned about in pairs, so the lamps stand on alternate sides.
                let turn = glam::Quat::from_rotation_y(if i / 2 % 2 == 1 { std::f32::consts::PI } else { 0.0 });
                bay(span, Mat4::from_scale_rotation_translation(Vec3::new(sx, 1.0, sz), yaw * turn, p), i % 2 == 0 && !(hung && i > 0 && i + 1 < bays), i % 2 == 0 && bays > 2, Some(cell_of(p.x, p.z)));
            }
            for (foot, s, round) in [(b.feet[0], 0.0, std::f32::consts::PI), (b.feet[1], b.len, 0.0)] {
                let drop = deck - foot;
                if drop < 0.02 {
                    continue;
                }
                // Sheared, not turned, so the walls stay upright; the foot goes just under the ground.
                let mut m = Mat4::from_rotation_translation(yaw * glam::Quat::from_rotation_y(round), at(s, deck)) * Mat4::from_scale(Vec3::new(1.0, 1.0, sz));
                m.x_axis.y -= (drop + 0.12) / assets3d::RAMP;
                bay(ramp, m, false, false, None);
            }
        }
    }
    if w.info["id"].as_str() == Some("sanfrancisco") {
        for (b, (kind, top, towers)) in w.decks.iter().zip(SPANS) {
            suspension(b, kind, top, towers, &mut out, &mut meta, &cell_of);
        }
    }
    for b in &w.decks {
        for (name, m, s) in crate::canal::great_bridge(w, b).unwrap_or_default() {
            let Some(mi) = models.get(name) else { continue };
            let model = &models.list[mi];
            for (k, p) in model.parts.iter().enumerate() {
                let mut inst = civ_inst();
                inst.m = (m * Mat4::from_translation(p.pivot)).to_cols_array_2d();
                (inst.dust[3], inst.pb[3]) = (0.12, 0.05);
                inst.tint = [1.0, 1.0, 1.0, 2.0];
                out.push(Draw { part: model.first + k as u32, inst });
                meta.push(Meta::Bay(cell_of(b.a.0 + b.dir.0 * s, b.a.1 + b.dir.1 * s)));
            }
        }
    }
    for (name, m) in crate::canal::dressing(w) {
        let Some(mi) = models.get(name) else { continue };
        let model = &models.list[mi];
        for (k, p) in model.parts.iter().enumerate() {
            let mut inst = civ_inst();
            inst.m = (m * Mat4::from_translation(p.pivot)).to_cols_array_2d();
            (inst.dust[3], inst.pb[3]) = (0.2, 0.08);
            inst.tint = [1.0, 1.0, 1.0, 2.0];
            out.push(Draw { part: model.first + k as u32, inst });
        }
    }
    meta.resize(out.len(), Meta::Fixed);
    (out, meta, trees)
}

/// Heights as drawn: the grid `src` (v x v), eased into the height of the
/// border over the outermost cells.
fn eased_heights(w: &World, src: &[f32]) -> Vec<f32> {
    let (n, v) = (w.n, w.v);
    // By the sea the land past the border takes its height from here (land.rs).
    if w.sea {
        return src.to_vec();
    }
    let mut hts = src.to_vec();
    for iz in 0..v {
        for ix in 0..v {
            let e = ix.min(iz).min(n - ix).min(n - iz);
            if e < 3 {
                let edge = edge_height(w, ix as f32 * 2.0 - w.half, iz as f32 * 2.0 - w.half);
                let h = &mut hts[iz * v + ix];
                *h = edge + (*h - edge) * sstep(0.0, 3.0, e as f32);
            }
        }
    }
    hts
}

fn catmull(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((2.0 * p1)
        + (-p0 + p2) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

fn bicubic_h(hts: &[f32], v: usize, fx: f32, fz: f32) -> f32 {
    let ix = (fx.floor() as isize).clamp(0, (v - 1) as isize);
    let iz = (fz.floor() as isize).clamp(0, (v - 1) as isize);
    let tx = (fx - ix as f32).clamp(0.0, 1.0);
    let tz = (fz - iz as f32).clamp(0.0, 1.0);
    let at = |x: isize, z: isize| -> f32 {
        let cx = x.clamp(0, (v - 1) as isize) as usize;
        let cz = z.clamp(0, (v - 1) as isize) as usize;
        hts[cz * v + cx]
    };
    let mut row = [0.0f32; 4];
    for rz in 0..4 {
        let zz = iz + rz as isize - 1;
        row[rz] = catmull(at(ix - 1, zz), at(ix, zz), at(ix + 1, zz), at(ix + 2, zz), tx);
    }
    catmull(row[0], row[1], row[2], row[3], tz)
}

/// Upsample the 2 m sim heightfield by `sub` (2 -> 1.0 m visual mesh) using
/// Catmull-Rom smooth interpolation and sculpt genuine geological cliff
/// buttresses, horizontal strata ledges, rim fractures & subtle open-plain
/// wind-drift contours directly into the terrain mesh (zero error on flat
/// walkable ground, roads, pads & bases).
fn sculpt_heights(w: &World, hts: &[f32], sub: usize, blockers: &[u8]) -> Vec<f32> {
    let (n, v, half) = (w.n, w.v, w.half);
    let sn = n * sub;
    let sv = sn + 1;
    let scs = 2.0 / sub as f32;
    let mut base = vec![0.0f32; sv * sv];
    for iz in 0..sv {
        let fz = iz as f32 / sub as f32;
        for ix in 0..sv {
            let fx = ix as f32 / sub as f32;
            base[iz * sv + ix] = if sub == 1 {
                hts[iz * v + ix]
            } else {
                bicubic_h(hts, v, fx, fz)
            };
        }
    }
    if sub == 1 {
        crate::canal::dredge(w, &mut base, sv, scs);
        return base;
    }
    // Where people can walk up to a cliff the drawn ground is the real one:
    // only the rock itself is carved.
    let firm: Vec<bool> = if blockers.len() == n * n && levelled(w) {
        (0..sv * sv)
            .map(|i| {
                let near = |k: usize| [(k.max(1) - 1) / sub, (k / sub).min(n - 1)];
                near(i / sv).into_iter().any(|z| near(i % sv).into_iter().any(|x| !matches!(blockers[z * n + x], 1 | 2)))
            })
            .collect()
    } else {
        Vec::new()
    };
    if !firm.is_empty() {
        // The curve through the heights must not swing up over a rim.
        for (i, h) in base.iter_mut().enumerate() {
            let (a, b) = ((i % sv / sub).min(n - 1), (i / sv / sub).min(n - 1));
            let c = [hts[b * v + a], hts[b * v + a + 1], hts[(b + 1) * v + a], hts[(b + 1) * v + a + 1]];
            *h = h.clamp(c.into_iter().fold(f32::MAX, f32::min), c.into_iter().fold(f32::MIN, f32::max));
        }
    }
    // Carving sets in along a rounded line: at full strength right beside firm
    // ground the brink, and its shadow, would step from cell to cell.
    let bite: Vec<f32> = if firm.is_empty() {
        Vec::new()
    } else {
        let mut near: Vec<f32> = firm.iter().map(|&f| f32::from(f)).collect();
        for along in [1, sv] {
            let was = near.clone();
            for (i, out) in near.iter_mut().enumerate() {
                let k = if along == 1 { i % sv } else { i / sv } as isize;
                *out = [(-2, 1.0), (-1, 2.0), (0, 3.0), (1, 2.0), (2, 1.0)].iter().map(|&(d, m): &(isize, f32)| m * was[(i as isize + ((k + d).clamp(0, sn as isize) - k) * along as isize) as usize]).sum::<f32>() / 9.0;
            }
        }
        near.iter().zip(&firm).map(|(&a, &f)| if f { 0.0 } else { sstep(0.42, 0.1, a) }).collect()
    };
    let reach_back = if bite.is_empty() { f32::MAX } else { 2.6 };
    let bite = |i: usize| bite.get(i).copied().unwrap_or(1.0);
    // Highest and lowest ground within 4 m: how far a point is below the brink,
    // and how far the land falls away from it.
    let reach = |i: usize, most: bool| {
        let (ix, iz) = ((i % v) as isize, (i / v) as isize);
        let mut best = hts[i];
        for (dx, dz) in (-2..=2isize).flat_map(|a| (-2..=2isize).map(move |b| (a, b))).filter(|(a, b)| a * a + b * b < 6) {
            let h = hts[((iz + dz).clamp(0, v as isize - 1) * v as isize + (ix + dx).clamp(0, v as isize - 1)) as usize];
            best = if most { best.max(h) } else { best.min(h) };
        }
        best
    };
    let (high, low): (Vec<f32>, Vec<f32>) = (0..v * v).map(|i| (reach(i, true), reach(i, false))).unzip();
    let between = |g: &[f32], ix: usize, iz: usize| {
        let (fx, fz) = (ix as f32 / sub as f32, iz as f32 / sub as f32);
        let (a, b) = ((fx as usize).min(n - 1), (fz as usize).min(n - 1));
        let (tx, tz) = (fx - a as f32, fz - b as f32);
        let row = |k: usize| g[k * v + a] + (g[k * v + a + 1] - g[k * v + a]) * tx;
        row(b) + (row(b + 1) - row(b)) * tz
    };
    let sp_sz = w.splat_size as f32;
    let sp_at = |x: f32, z: f32| -> [f32; 4] {
        let px = (((x + half) / (half * 2.0)) * sp_sz).clamp(0.0, sp_sz - 1.0) as usize;
        let pz = (((z + half) / (half * 2.0)) * sp_sz).clamp(0.0, sp_sz - 1.0) as usize;
        let i = (pz * w.splat_size as usize + px) * 4;
        let s = &w.splat[i..i + 4];
        [s[0] as f32 / 255.0, s[1] as f32 / 255.0, s[2] as f32 / 255.0, s[3] as f32 / 255.0]
    };
    // Gullies: a steep face is moved back along its own fall, more in some
    // places than others, which breaks the smooth outline of a mesa or hill.
    let soft: Vec<f32> = (0..v * v)
        .map(|i| {
            let (ix, iz) = ((i % v) as isize, (i / v) as isize);
            let at = |a: isize, b: isize| hts[(b.clamp(0, v as isize - 1) * v as isize + a.clamp(0, v as isize - 1)) as usize];
            (-2..=2).flat_map(|a| (-2..=2).map(move |b| (a, b))).map(|(a, b)| at(ix + a, iz + b)).sum::<f32>() / 25.0
        })
        .collect();
    let at = |g: &[f32], x: f32, z: f32| {
        let c = |a: f32| ((a + half) / scs).clamp(0.0, sn as f32 - 0.001);
        let (fx, fz) = (c(x), c(z));
        let (a, b) = (fx as usize, fz as usize);
        let row = |k: usize| g[k * sv + a] + (g[k * sv + a + 1] - g[k * sv + a]) * (fx - a as f32);
        row(b) + (row(b + 1) - row(b)) * (fz - b as f32)
    };
    let water = |x: f32, z: f32| w.still(x, z);
    let mut cut = base.clone();
    for iz in 0..sv {
        for ix in 0..sv {
            let step = sub as usize;
            let g = |ax: usize, az: usize, bx: usize, bz: usize| (between(&soft, bx, bz) - between(&soft, ax, az)) / 4.0;
            let (dx, dz) = (g(ix.saturating_sub(step), iz, (ix + step).min(sn), iz), g(ix, iz.saturating_sub(step), ix, (iz + step).min(sn)));
            let (fall, h0) = (dx.hypot(dz), base[iz * sv + ix]);
            let (x, z) = (ix as f32 * scs - half, iz as f32 * scs - half);
            let wl = water(x, z);
            let k = sstep(0.14, 0.5, fall) * sstep(1.3, 2.4, h0 - wl) * sstep(0.0, 4.0 * sub as f32, ix.min(iz).min(sn - ix).min(sn - iz) as f32);
            if k < 0.01 || bite(iz * sv + ix) < 0.01 {
                continue;
            }
            let sp = sp_at(x, z);
            if sp[2] > 0.04 || sp[3] > 0.22 || w.decks.iter().any(|d| d.at(x, z).is_some()) {
                continue;
            }
            let n = |l: f32, s: u32| crate::dressing::vnoise(x / l, z / l, s);
            let gully = sstep(0.5, 0.74, n(9.5, 707) * 0.72 + n(4.3, 708) * 0.28);
            let back = ((gully * 7.5 + n(3.9, 709) * 1.6) * k).min(reach_back) * bite(iz * sv + ix);
            // Never below the bank in front of it: that would open a pool.
            cut[iz * sv + ix] = h0.min(at(&base, x - dx / fall * back, z - dz / fall * back).max(wl + 1.25));
        }
    }
    let base = cut;
    let worn = |x: f32, z: f32| {
        let (a, b) = (crate::dressing::vnoise(x * 0.11, z * 0.11, 705), crate::dressing::vnoise(x * 0.31, z * 0.31, 706));
        0.2 + 1.5 * sstep(0.42, 0.74, a * 0.7 + b * 0.3) + 0.35 * b
    };
    let mut out = base.clone();
    for iz in 0..sv {
        let wz = iz as f32 * scs - half;
        for ix in 0..sv {
            let wx = ix as f32 * scs - half;
            let e = ix.min(iz).min(sn - ix).min(sn - iz) as f32;
            let edge_fade = sstep(0.0, 4.0 * sub as f32, e);
            if edge_fade < 0.001 {
                continue;
            }
            let h0 = base[iz * sv + ix];
            let wl = water(wx, wz);
            let hx0 = base[iz * sv + ix.saturating_sub(1)];
            let hx1 = base[iz * sv + (ix + 1).min(sv - 1)];
            let hz0 = base[iz.saturating_sub(1) * sv + ix];
            let hz1 = base[(iz + 1).min(sv - 1) * sv + ix];
            let sl = ((hx1 - hx0) / (2.0 * scs)).hypot((hz1 - hz0) / (2.0 * scs));
            let sp = sp_at(wx, wz);
            let road_clear = (1.0 - sstep(0.04, 0.24, sp[2])) * (1.0 - sstep(0.22, 0.60, sp[3]));
            let road_clear = road_clear * bite(iz * sv + ix);
            if road_clear < 0.01 {
                continue;
            }
            // Sculpt jagged rock strata ledges, buttresses & rim crags into steep cliffs/mesas.
            // Low banks by the water stay smooth.
            let cliff_m = sstep(0.36, 0.85, sl) * road_clear * edge_fade * sstep(1.2, 2.6, h0 - wl);
            // The brink is broken and leans back: worn down in notches, and
            // nothing on the face stands up above it.
            let (top, foot) = (between(&high, ix, iz), between(&low, ix, iz));
            let brink = sstep(2.0, 4.2, h0 - foot) * sstep(1.5, 0.4, top - h0) * road_clear * edge_fade;
            if cliff_m > 0.002 && !w.decks.iter().any(|d| d.at(wx, wz).is_some()) {
                let n1 = crate::dressing::vnoise(wx * 0.085, wz * 0.085, 701);
                let n2 = crate::dressing::vnoise(wx * 0.19 + n1 * 1.35, wz * 0.19 - n1 * 1.15, 702);
                let n3 = crate::dressing::vnoise(wx * 0.42, wz * 0.42, 703);
                let r1 = 1.0 - (n1 * 2.0 - 1.0).abs();
                let r2 = 1.0 - (n2 * 2.0 - 1.0).abs();
                let buttress = (r1 * r1 * 0.65 + r2 * r2 * 0.35 - 0.42) * 1.35;
                let hw = h0 + (n1 - 0.5) * 1.8 + (n2 - 0.5) * 0.65;
                let terrace = ((hw * 2.15).sin() * 0.26 + (hw * 4.6).sin() * 0.08) * sstep(0.35, 0.75, n2);
                let rim_m = sstep(0.28, 0.70, sl) * (1.0 - sstep(0.95, 1.6, sl));
                let rim_crag = ((n1 - 0.5) * 1.15 + (n2 - 0.5) * 0.65 + (n3 - 0.5) * 0.25) * rim_m;
                // Gullies and spurs down banks too steep to climb, so no hill
                // keeps the round outline it was drawn with.
                let spur = crate::dressing::vnoise(wx * 0.135 + n1 * 2.2, wz * 0.135 - n2 * 1.4, 704);
                let spur = ((spur * 2.0 - 1.0).abs() - 0.38) * 2.5 * sstep(0.62, 1.0, sl);
                let out_by = (buttress * 0.82 + terrace + rim_crag * 0.62 + spur) * cliff_m;
                let mut h = h0 + if out_by > 0.0 { out_by * sstep(0.2, 2.2, top - h0) } else { out_by } - worn(wx, wz) * brink;
                if h0 > wl + 0.35 {
                    h = h.max(h0.min(wl + 1.1)).max(wl + 0.25);
                }
                out[iz * sv + ix] = h;
            } else if brink > 0.01 && !w.decks.iter().any(|d| d.at(wx, wz).is_some()) {
                out[iz * sv + ix] = (h0 - worn(wx, wz) * brink).max(h0.min(wl + 1.1));
            } else if sl < 0.28 && sp[2] < 0.02 && sp[3] < 0.05 && h0 > wl + 0.75 {
                // Ultra-subtle natural wind-drift / meadow micro-undulation (±0.08 m)
                // on untouched open plains so raking sun sculpts gentle ground contours.
                let near_start = w.starts.iter().any(|&(sx, sz)| (wx - sx).hypot(wz - sz) < 52.0);
                let near_civ = w.civ.iter().any(|c| (wx - c.x).hypot(wz - c.z) < c.w.max(c.d) * 0.9 + 4.0);
                if !near_start && !near_civ && !w.decks.iter().any(|d| d.at(wx, wz).is_some()) {
                    let d1 = crate::dressing::vnoise(wx * 0.055, wz * 0.055, 711) - 0.5;
                    let d2 = crate::dressing::vnoise(wx * 0.14, wz * 0.14, 712) - 0.5;
                    out[iz * sv + ix] = h0 + (d1 * 0.16 + d2 * 0.05) * edge_fade;
                }
            }
        }
    }
    // The ground lies flat under a bridge's ramps and a little beyond, so that
    // they run out into it in a straight line.
    for d in &w.decks {
        let r = assets3d::RAMP;
        for iz in 0..sv {
            for ix in 0..sv {
                let (px, pz) = (ix as f32 * scs - half - d.a.0, iz as f32 * scs - half - d.a.1);
                let (s, off) = (px * d.dir.0 + pz * d.dir.1, (pz * d.dir.0 - px * d.dir.1).abs());
                let (past, foot) = if s < 0.0 { (-s, d.feet[0]) } else { (s - d.len, d.feet[1]) };
                if past < 0.5 || past > r + 6.0 || off > d.half + 3.0 || foot < 0.3 {
                    continue;
                }
                let wl = water(ix as f32 * scs - half, iz as f32 * scs - half);
                let h = &mut out[iz * sv + ix];
                let k = sstep(d.half + 3.0, d.half + 0.6, off) * sstep(r + 6.0, r + 1.5, past) * sstep(0.2, 0.6, *h - wl);
                *h += ((d.level(s) - 0.15).min(foot + 0.05) - *h) * k;
            }
        }
    }
    crate::canal::dredge(w, &mut out, sv, scs);
    out
}

fn terrain_verts_grid(hts: &[f32], rows: std::ops::Range<usize>, sv: usize, half: f32, scs: f32) -> Vec<TerrVertex> {
    let mut verts = Vec::with_capacity(rows.len() * sv);
    for iz in rows {
        for ix in 0..sv {
            let h = |x: usize, z: usize| hts[z.min(sv - 1) * sv + x.min(sv - 1)];
            let dx = h(ix + 1, iz) - h(ix.saturating_sub(1), iz);
            let dz = h(ix, iz + 1) - h(ix, iz.saturating_sub(1));
            let nrm = Vec3::new(-dx, 2.0 * scs, -dz).normalize();
            verts.push(TerrVertex { pos: [ix as f32 * scs - half, hts[iz * sv + ix], iz as f32 * scs - half, 0.0], nrm: [nrm.x, nrm.y, nrm.z, 0.0] });
        }
    }
    verts
}

/// Heights with thrown earth on top, for some rows of the terrain mesh.
fn lifted(dug: &crate::digs::Paint, fine: &[f32], rows: std::ops::Range<usize>, sv: usize, half: f32) -> Vec<f32> {
    let mut out = fine.to_vec();
    // Too coarse a mesh to heap anything on.
    let scs = half * 2.0 / (sv - 1) as f32;
    if dug.untouched() || scs > 1.5 {
        return out;
    }
    for iz in rows {
        for ix in 0..sv {
            out[iz * sv + ix] += dug.lift(ix as f32 * scs - half, iz as f32 * scs - half);
        }
    }
    out
}

/// R: water depth (-6..6), G: sculpted land height (-6..34),
/// B: baked multi-scale horizon sky-AO + building/tree/rock ground contact AO,
/// A: organic building foundation collar & woodland floor mulch mask.
fn height_ao_texels(w: &World, hts: &[f32], sv: usize, scs: f32) -> Vec<u16> {
    let half = w.half;
    let mut ao = vec![1.0f32; sv * sv];
    let mut wear = vec![0.0f32; sv * sv];

    // 1. Multi-radius terrain horizon sky-visibility AO (cliff feet, canyons, gullies).
    let dirs: [(isize, isize, f32); 8] = [
        (1, 0, 1.0), (-1, 0, 1.0), (0, 1, 1.0), (0, -1, 1.0),
        (1, 1, 1.414), (-1, 1, 1.414), (1, -1, 1.414), (-1, -1, 1.414),
    ];
    let radii: [isize; 3] = [
        (2.0 / scs).round().max(1.0) as isize,
        (5.5 / scs).round().max(2.0) as isize,
        (12.0 / scs).round().max(4.0) as isize,
    ];
    for iz in 0..sv {
        for ix in 0..sv {
            let h0 = hts[iz * sv + ix];
            let mut occ = 0.0f32;
            for &r in &radii {
                for &(dx, dz, len) in &dirs {
                    let sx = (ix as isize + dx * r).clamp(0, (sv - 1) as isize) as usize;
                    let sz = (iz as isize + dz * r).clamp(0, (sv - 1) as isize) as usize;
                    let dh = hts[sz * sv + sx] - h0;
                    if dh > 0.0 {
                        occ += (dh / (r as f32 * len * scs)).clamp(0.0, 1.25);
                    }
                }
            }
            ao[iz * sv + ix] = (1.0 - (occ / 24.0) * 1.45).clamp(0.42, 1.0);
        }
    }

    let span = |center: f32, rad: f32| -> std::ops::RangeInclusive<usize> {
        let lo = (((center - rad + half) / scs).floor().max(0.0) as usize).min(sv - 1);
        let hi = (((center + rad + half) / scs).ceil().max(0.0) as usize).min(sv - 1);
        lo..=hi
    };

    // 2. Civilian building rotated-OBB ground contact shadow & foundation apron.
    for c in &w.civ {
        let q = glam::Quat::from_rotation_y(-c.rot);
        let ux = q * Vec3::X;
        let uz = q * Vec3::Z;
        let (hw, hd) = (c.w * 0.5, c.d * 0.5);
        let bound = hw.hypot(hd) + 4.0;
        for iz in span(c.z, bound) {
            let wz = iz as f32 * scs - half;
            for ix in span(c.x, bound) {
                let wx = ix as f32 * scs - half;
                let d = Vec3::new(wx - c.x, 0.0, wz - c.z);
                let ox = d.dot(ux).abs() - hw;
                let oz = d.dot(uz).abs() - hd;
                let sd = ox.max(0.0).hypot(oz.max(0.0)) + ox.max(oz).min(0.0);
                if sd < 3.4 {
                    let k = sstep(-0.35, 3.2, sd);
                    ao[iz * sv + ix] *= 0.44 + 0.56 * k;
                    if sd < -0.15 {
                        // Keep GPU-instanced 3D grass carpet strictly outside building footprints.
                        ao[iz * sv + ix] = ao[iz * sv + ix].min(0.25);
                    }
                    let w_k = 1.0 - sstep(0.15, 2.7, sd);
                    wear[iz * sv + ix] = wear[iz * sv + ix].max(w_k * 0.92);
                }
            }
        }
    }

    // 3. Tree canopy/root contact shade & forest-floor mulch/needle bed.
    for (_, p) in &w.trees {
        let r_max = (2.8 * p.s.max(0.65)).min(5.2);
        for iz in span(p.z, r_max) {
            let wz = iz as f32 * scs - half;
            for ix in span(p.x, r_max) {
                let wx = ix as f32 * scs - half;
                let d = (wx - p.x).hypot(wz - p.z) / r_max;
                if d < 1.0 {
                    let k = sstep(0.12, 1.0, d);
                    ao[iz * sv + ix] *= 0.56 + 0.44 * k;
                    wear[iz * sv + ix] = wear[iz * sv + ix].max((1.0 - k) * 0.72);
                }
            }
        }
    }

    // 4. Map boulder ground contact shade.
    for p in &w.rocks {
        let r_max = (1.9 * p.s.max(0.5)).min(3.8);
        for iz in span(p.z, r_max) {
            let wz = iz as f32 * scs - half;
            for ix in span(p.x, r_max) {
                let wx = ix as f32 * scs - half;
                let d = (wx - p.x).hypot(wz - p.z) / r_max;
                if d < 1.0 {
                    ao[iz * sv + ix] *= 0.50 + 0.50 * sstep(0.15, 1.0, d);
                }
            }
        }
    }

    let mut px = Vec::with_capacity(sv * sv * 4);
    for i in 0..(sv * sv) {
        let h = hts[i];
        let over = h - w.still((i % sv) as f32 * scs - half, (i / sv) as f32 * scs - half);
        // In bytes a gentle beach came out as steps, and the foam with it.
        px.extend([(over + 6.0) / 12.0, (h + 6.0) / 40.0, ao[i], wear[i]].map(|v| crate::land::half_float(v.clamp(0.0, 1.0))));
    }
    px
}

/// Colours and roads of the land (`land.rs`) for the ground shader, and what
/// it all comes to (`soil.rs`) for what stands on it.
fn land_texture(device: &wgpu::Device, queue: &wgpu::Queue, land: &crate::land::Land) -> wgpu::TextureView {
    let size = wgpu::Extent3d { width: land.size, height: land.size, depth_or_array_layers: 7 };
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("land"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let texels = [&land.texels[..], &crate::digs::Paint::blank(land.size as usize), &crate::bases::Paint::blank(land.size as usize), &vec![0; land.size.pow(2) as usize * 4], &land.slopes, &vec![0; land.size.pow(2) as usize * 4]].concat();
    queue.write_texture(tex.as_image_copy(), bytemuck::cast_slice(&texels), wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(land.size * 8), rows_per_image: Some(land.size) }, size);
    tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() })
}

/// The slow part of a map's scene, worked out before anything goes to the card.
struct Laid {
    land: crate::land::Land,
    /// Colours and bumps of each ground layer, `size` and `bumps` texels across.
    photos: Vec<[Option<Vec<u8>>; 2]>,
    size: u32,
    bumps: u32,
    hts: Vec<f32>,
    sculpted: Vec<f32>,
    hd: Vec<u16>,
    ms: f32,
}

fn lay_out(id: &str, w: &World, ground: Option<&crate::ground::Ground>) -> Laid {
    let t0 = std::time::Instant::now();
    let sub: usize = if kit() == 0 { 1 } else { 2 };
    // The match's own heights when there is one (graded pads), else the map's.
    let src: &[f32] = match ground {
        Some(g) if g.heights.len() == w.v * w.v => &g.heights,
        _ => &w.ht,
    };
    let hts = eased_heights(w, src);
    let rocks = faultline_core::terrain::TerrainMap::embedded(id).ok();
    let look = crate::looks::of(id, w.info["biome"].as_str().unwrap_or("temperate"));
    let layers: Vec<String> = w.info["layers"].as_array().map(|a| a.iter().filter_map(|s| s.as_str().map(str::to_owned)).collect()).unwrap_or_default();
    // Low does without the bumps (`LITE` in shader.wgsl).
    let (size, bumps) = if kit() == 0 { (512u32, 1) } else { (1024u32, 1024) };
    let (land, photos, sculpted, hd) = std::thread::scope(|s| {
        let land = s.spawn(|| crate::land::bake(id, w, &look));
        let get = |id: String, size: u32| s.spawn(move || if size > 1 { assets3d::photo(&id, size) } else { None });
        let photos: Vec<_> = layers.iter().take(6).map(|id| [get(format!("{id}_a"), size), get(format!("{id}_n"), bumps)]).collect();
        let sculpted = sculpt_heights(w, &hts, sub, rocks.as_ref().map_or(&[], |t| t.blockers()));
        let hd = height_ao_texels(w, &sculpted, w.n * sub + 1, 2.0 / sub as f32);
        let photos: Vec<[Option<Vec<u8>>; 2]> = photos.into_iter().map(|j| j.map(|j| j.join().unwrap_or_default())).collect();
        (land.join().expect("laying out the land"), photos, sculpted, hd)
    });
    Laid { land, photos, size, bumps, hts, sculpted, hd, ms: t0.elapsed().as_secs_f32() * 1000.0 }
}

/// The map's scene is being made ready: there is nothing to see yet.
pub static LOADING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The models are still on their way: nothing can be drawn at all.
pub fn waiting() -> bool {
    !at_once() && !assets3d::ready()
}
/// Pictures and tests want the first frame whole; a player wants a window that
/// answers meanwhile.
fn at_once() -> bool {
    static K: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *K.get_or_init(|| std::env::var_os("FL_ASYNC").is_none() && std::env::vars_os().any(|(k, _)| k.to_string_lossy().starts_with("FL_")))
}

#[allow(clippy::too_many_arguments)]
fn build_map(device: &wgpu::Device, queue: &wgpu::Queue, res: &Resources, id: &str, w: Arc<World>, fow: &wgpu::TextureView, ground: Option<&crate::ground::Ground>, laid: Laid) -> MapRes {
    let (n, v, half) = (w.n, w.v, w.half);
    let sub: usize = if kit() == 0 { 1 } else { 2 };
    let sn = n * sub;
    let sv = sn + 1;
    let scs = 2.0 / sub as f32;
    let look = crate::looks::of(id, w.info["biome"].as_str().unwrap_or("temperate"));
    let Laid { land, mut photos, size, bumps, hts, sculpted, hd, ms } = laid;
    let t1 = std::time::Instant::now();
    let verts = terrain_verts_grid(&sculpted, 0..sv, sv, half, scs);
    let (idx, tiles) = cull::tiles(sn, scs, half, |i| verts[i].pos[1]);
    let shore = crate::shore::Shore::new(&sculpted, &w, sub);
    let terrain = (
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("terrain"), contents: bytemuck::cast_slice(&verts), usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST }),
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("terrain idx"), contents: bytemuck::cast_slice(&idx), usage: wgpu::BufferUsages::INDEX }),
    );
    // The land going on past the edge of the map.
    let (cells, flat) = land.rim.split_at(land.rim.len() - 24);
    let side = |t: &[([f32; 4], [f32; 4])]| {
        let mid = |k: usize| t.iter().map(|v| v.0[k]).sum::<f32>() / 3.0;
        [mid(0) > half, mid(0) < -half, mid(2) > half].iter().position(|&s| s).unwrap_or(3)
    };
    let (mut sk, mut sides): (Vec<TerrVertex>, Vec<_>) = Default::default();
    for s in 0..4 {
        let from = sk.len();
        sk.extend(cells.chunks_exact(3).filter(|t| side(t) == s).flatten().map(|&(pos, nrm)| TerrVertex { pos, nrm }));
        let at = |v: &TerrVertex| Vec3::new(v.pos[0], v.pos[1], v.pos[2]);
        let (lo, hi) = sk[from..].iter().fold((Vec3::MAX, Vec3::MIN), |a, v| (a.0.min(at(v)), a.1.max(at(v))));
        if from < sk.len() {
            sides.push((from as u32..sk.len() as u32, cull::Bounds { c: (lo + hi) * 0.5, h: (hi - lo) * 0.5, r: 1.0 }));
        }
    }
    let end = sk.len() as u32;
    sk.extend(flat.iter().map(|&(pos, nrm)| TerrVertex { pos, nrm }));
    let skirt = Skirt { buf: device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("skirt"), contents: bytemuck::cast_slice(&sk), usage: wgpu::BufferUsages::VERTEX }), sides, flat: end..sk.len() as u32 };
    let ws = half * if w.sea { 8.0 } else { 2.0 } / 2.0;
    // The sea first, then what stands above it.
    let sheet = w.sea_sheet(ws);
    let sea_end = sheet.len() as u32;
    let wv = [sheet, w.raised()].concat();
    let water = (device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("water"), contents: bytemuck::cast_slice(&wv), usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST }), wv.len() as u32, sea_end);

    let lin = wgpu::TextureFormat::Rgba8Unorm;
    let srgb = wgpu::TextureFormat::Rgba8UnormSrgb;
    let sp = w.splat_size;
    let splat = texture(device, queue, "splat", sp, sp, 1, &land.splat, lin, false, false);
    let land_t = land_texture(device, queue, &land);
    let hsize = wgpu::Extent3d { width: sv as u32, height: sv as u32, depth_or_array_layers: 1 };
    let htex = {
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("heights"),
            size: hsize,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(tex.as_image_copy(), bytemuck::cast_slice(&hd), wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(sv as u32 * 8), rows_per_image: Some(sv as u32) }, hsize);
        Tex { view: tex.create_view(&Default::default()), tex }
    };
    let means: Vec<[f32; 3]> = (0..6)
        .map(|k| {
            let m = &w.info["layerMeans"][k];
            let c = |i: usize| assets3d::srgb_to_linear(m[i].as_f64().unwrap_or(0.5) as f32);
            [c(0), c(1), c(2)]
        })
        .collect();
    let mut a = Vec::with_capacity((size * size * 4 * 6) as usize);
    let mut nn = Vec::with_capacity((bumps * bumps * 4 * 6) as usize);
    for (k, photo) in photos.iter_mut().enumerate() {
        let m = means[k];
        let mean = [(m[0].max(0.0).powf(1.0 / 2.2) * 255.0) as u8, (m[1].max(0.0).powf(1.0 / 2.2) * 255.0) as u8, (m[2].max(0.0).powf(1.0 / 2.2) * 255.0) as u8, 255];
        a.extend(photo[0].take().unwrap_or_else(|| mean.repeat((size * size) as usize)));
        nn.extend(photo[1].take().unwrap_or_else(|| [128u8, 128, 215, 255].repeat((bumps * bumps) as usize)));
    }
    let la = texture(device, queue, "layers a", size, size, 6, &a, srgb, true, true);
    let ln = texture(device, queue, "layers n", bumps, bumps, 6, &nn, lin, true, true);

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
    for k in 0..6 {
        for c in 0..3 {
            tints[k][c] *= look.layers[k][c];
        }
    }
    let mut base = Globals {
        vp: Mat4::IDENTITY.to_cols_array_2d(),
        inv_vp: Mat4::IDENTITY.to_cols_array_2d(),
        prev_vp: Mat4::IDENTITY.to_cols_array_2d(),
        svp: Mat4::IDENTITY.to_cols_array_2d(),
        svp_far: Mat4::IDENTITY.to_cols_array_2d(),
        eye: [0.0; 4],
        sun: [0.0; 4],
        sun_col: [0.0; 4],
        hemi_sky: [0.0; 4],
        hemi_gnd: [0.0; 4],
        env_top: [0.0; 4],
        env_hor: [0.0; 4],
        env_gnd: [0.0; 4],
        fog: [0.0; 4],
        misc: [look.fog_far, 1.0 / (half * 2.0), half, if w.ice { 1.0 } else { 0.0 }],
        shallow: [0.0; 4],
        deep: [0.0, 0.0, 0.0, if w.sea { 1.0 } else { 0.0 }],
        tri: [res.tri_k[0], res.tri_k[1], res.tri_k[2], 0.22],
        tints,
        grade_a: [0.0; 4],
        grade_b: [0.0; 4],
        cloud: [0.0; 4],
        haze: [0.0; 4],
        patch: { let c = crate::looks::lin(look.patch); [c[0], c[1], c[2], look.patch_k] },
        cover: [crate::weather::Cover::of(&look).code(), if crate::weather::Cover::of(&look) == crate::weather::Cover::Bare { 0.0 } else { 0.5 + 0.5 * look.weather_k }, snowline(&w), 0.0],
        leaf_a: { let c = crate::weather::leaf_colours(&look); [c[0][0], c[0][1], c[0][2], 0.0] },
        leaf_b: { let c = crate::weather::leaf_colours(&look); [c[1][0], c[1][1], c[1][2], 0.0] },
        heat_n: [0.0, 0.0, 0.0, -1e5],
        lights: [[0.0; 4]; 32],
        light_col: [[0.0; 4]; 32],
        light_n: [0.0; 4],
        grass_cfg: [0.0, 0.0, 0.85, 0.0],
        fine: [1.0, 0.0, 0.0, if w.pools.is_empty() { 0.0 } else { 1.0 }],
        bank: look.bank,
        light_at: [0.0; 4],
        light_in: [[0; 4]; cull::CELLS * cull::CELLS / 4],
        near: [0.0; 4],
        ruts: [0.0; 4],
        dark: [[0.0; 4]; 2],
        sensed: Default::default(),
        storm: [0.0; 4],
        sun0: [0.0; 4],
        glow: [0.0; 4],
        air: [0.0; 4],
        front: [0.0; 4],
        mist: [0.0; 4],
        flood: [0.0; 4],
        sky: [0.0; 4],
    };
    base.light(&look, base_rgb);
    let paint = crate::bases::Paint::new(&land.texels, land.size as usize, half);
    let soil = crate::soil::Soil::new(&w, &look, &land.texels, land.size as usize, &hd);
    let lawn = crate::lawn::Lawn::new(half, &hd, sv, &paint);
    let cover = crate::dressing::ground_cover(id, &w, &look, &land);
    // A map that has evenings needs the picture of its lamps too.
    // The bases' lamps reach into the shade at any hour, on every map.
    let night = Some(()).map(|()| {
        let lamps: Vec<[f32; 4]> = cover.lamps.iter().map(|l| [l[0], l[1], l[2], if look.night > 0.0 { l[3] } else { 1.0 }]).collect();
        *crate::daylight::POSTS.lock().unwrap_or_else(|e| e.into_inner()) = if look.night > 0.0 { Vec::new() } else { lamps.clone() };
        crate::night::Lights::new(device, queue, &w, &lamps)
    });
    let night_view = night.as_ref().map(|l| l.tex.create_view(&Default::default()));
    let make_group = |label: &str, uni_buf: &wgpu::Buffer, above: &wgpu::TextureView| {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: &res.main_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: uni_buf.as_entire_binding() },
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
                wgpu::BindGroupEntry { binding: 15, resource: wgpu::BindingResource::TextureView(&land_t) },
                wgpu::BindGroupEntry { binding: 16, resource: wgpu::BindingResource::TextureView(&res.trail.2) },
                wgpu::BindGroupEntry { binding: 17, resource: wgpu::BindingResource::TextureView(night_view.as_ref().unwrap_or(&res.noise.view)) },
                wgpu::BindGroupEntry { binding: 18, resource: wgpu::BindingResource::TextureView(above) },
                wgpu::BindGroupEntry { binding: 19, resource: wgpu::BindingResource::TextureView(&res.shadow_far_view) },
            ],
        })
    };
    let group = res.above.views.each_ref().map(|v| make_group("battlefield", &res.uniform, v));
    let refl_group = res.above.views.each_ref().map(|v| make_group("battlefield refl", &res.refl_uniform, v));
    let fx = |uni: &wgpu::Buffer| crate::books::group(device, &res.fx_layout, uni, [&res.s_rep, &res.s_clamp, &res.s_cmp], [&res.noise.view, fow, &res.shadow_view, &htex.view, night_view.as_ref().unwrap_or(&res.noise.view), &res.fx_books.view]);
    let (fx_group, refl_fx_group) = (fx(&res.uniform), fx(&res.refl_uniform));
    let (mut sc, mut meta, mut trees) = scenery(&w, &look, &land);
    beyond(id, &w, &look, &mut sc);
    // On a night map the lamps are in the light picture already.
    let lamps = if look.night > 0.0 { Vec::new() } else { cover.lamps.into_iter().filter(|l| l[3] > 0.02).collect() };
    let growth = sc.len()..sc.len() + cover.draws.len();
    meta.resize(growth.end, crate::ground::Meta::Shift);
    sc.extend(cover.draws);
    let biome = w.info["biome"].as_str().unwrap_or("temperate");
    let has_water = !w.ice && (w.sea || !w.pools.is_empty() || w.ht.iter().any(|&h| h < 0.0));
    let has_grass = !matches!(biome, "winter" | "desert");
    if std::env::var_os("FL_COUNT").is_some() {
        eprintln!("FL_COUNT {id}: {} scenery draws", sc.len());
    }
    // Sort by part and place, keeping each instance's meta beside it.
    let mut order: Vec<usize> = (0..sc.len()).collect();
    order.sort_by_key(|&i| cull::patch_key(sc[i].part, &sc[i].inst.m));
    let tuft = assets3d::models().get("env:grass_patch").map(|m| assets3d::models().list[m].first);
    let growth: Vec<usize> = (0..order.len()).filter(|&k| growth.contains(&order[k]) || Some(sc[order[k]].part) == tuft).collect();
    let parts: Vec<u32> = order.iter().map(|&i| sc[i].part).collect();
    let mut insts: Vec<Inst> = order.iter().map(|&i| sc[i].inst).collect();
    let metas: Vec<crate::ground::Meta> = order.iter().map(|&i| meta[i]).collect();
    drop(sc);
    // Onto the match's ground: everything rides from the map's heights to
    // the drawn ones (graded civilian pads at the start).
    let base_hts = eased_heights(&w, &w.ht);
    for (k, m) in metas.iter().enumerate() {
        if let crate::ground::Meta::Tree(t) = m {
            trees[*t as usize].insts.push(k as u32);
        }
    }
    for t in &mut trees {
        t.y += crate::ground::sample(&hts, v, half, t.x, t.z) - crate::ground::sample(&base_hts, v, half, t.x, t.z);
    }
    for (inst, m) in insts.iter_mut().zip(&metas) {
        if matches!(m, crate::ground::Meta::Shift | crate::ground::Meta::Rock(_)) {
            let (x, z) = (inst.m[3][0], inst.m[3][2]);
            inst.m[3][1] += crate::ground::sample(&hts, v, half, x, z) - crate::ground::sample(&base_hts, v, half, x, z);
        }
    }
    let patches = cull::patches(assets3d::models(), &parts, &insts);
    let hue: Vec<[f32; 4]> = trees.iter().map(|t| t.insts.first().map_or([1.0; 4], |&k| insts[k as usize].dust)).collect();
    let mut live = Live {
        htex,
        splat,
        splat_px: land.splat,
        hts,
        rev: None,
        job: None,
        seen: None,
        blk: Vec::new(),
        fallen: Default::default(),
        insts,
        meta: metas,
        poses: vec![crate::ground::Pose::Standing; trees.len()],
        trees,
        hue,
        anims: Vec::new(),
        sites: 0,
        paint,
        dug: crate::digs::Paint::new(land.size as usize, half),
        fine: sculpted,
        land: land_t,
        growth,
        sub,
        bays: Vec::new(),
    };
    live.bays = live.meta.iter().enumerate().filter_map(|(k, m)| match m {
        crate::ground::Meta::Bay(c) => Some((k as u32, *c, live.insts[k].m)),
        _ => None,
    }).collect();
    // Trees already down when the map is built lie where they fell.
    if let Some(g) = ground {
        for i in 0..live.trees.len() {
            let p = crate::ground::pose(g, live.trees[i].cell);
            if p != crate::ground::Pose::Standing {
                live.poses[i] = p;
                let f = g.fallen.get(&live.trees[i].cell).copied();
                pose_tree(&mut live, i, crate::ground::Pose::Standing, p, f.as_ref(), 1e3);
            }
        }
        let orig = faultline_core::terrain::TerrainMap::embedded(id).ok();
        if let Some(o) = &orig {
            let mut any = false;
            for (c, (&was, &now)) in o.blockers().iter().zip(&g.blockers).enumerate() {
                let k = churn_of(was, now);
                if k > 0.0 {
                    churn(&mut live.splat_px, w.splat_size, n, c as u32, k);
                    any = true;
                }
            }
            if any {
                upload_splat(queue, &live, w.splat_size);
            }
        }
        for (i, m) in live.meta.iter().enumerate() {
            if let crate::ground::Meta::Rock(c) = m {
                let was = orig.as_ref().and_then(|t| t.blockers().get(*c as usize).copied());
                if was == Some(2) && g.blockers.get(*c as usize) == Some(&0) {
                    live.insts[i].m = [[0.0; 4]; 4];
                }
            }
        }
        pose_bays(&mut live, &g.blockers);
        live.rev = Some(g.rev);
        live.blk = g.blockers.clone();
        live.fallen = g.fallen.clone();
    }
    eprintln!("map {id}: ground {ms:.0} ms, the rest {:.0} ms", t1.elapsed().as_secs_f32() * 1000.0);
    let scenery = (!live.insts.is_empty()).then(|| {
        (device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("scenery"), contents: bytemuck::cast_slice(&live.insts), usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST }), patches)
    });
    let floor = cull::Floor::new(&live.fine, sn, scs);
    resoil(queue, &soil, &live, w.splat_size, [f32::MIN, f32::MIN, f32::MAX, f32::MAX]);
    MapRes { id: id.to_owned(), world: w, tiles, shore, mirror: Default::default(), lawn, floor, terrain, skirt, water, pools: None, pooling: None, group, refl_group, fx_group, refl_fx_group, scenery, lamps, night, has_water, has_grass, base, live, soil }
}

/// Bridge bays standing or fallen as the sim's deck cells say: a fallen
/// span's bays lie broken in the water between their piers, some gone
/// altogether. Returns the instances changed.
fn pose_bays(live: &mut Live, blockers: &[u8]) -> Vec<u32> {
    let mut changed = Vec::new();
    for &(k, cell, whole) in &live.bays {
        let down = blockers.get(cell as usize) == Some(&faultline_core::terrain::BROKEN);
        let m = if down {
            let h = crate::dressing::hash(cell as f32, 0.0, 41);
            if h < 0.3 {
                [[0.0; 4]; 4]
            } else {
                // Down to the waterline, tipped so one end pokes out.
                let drop = Mat4::from_translation(Vec3::new(0.0, -(faultline_core::terrain::DECK_HEIGHT as f32 - 0.1 + h * 0.5), 0.0));
                let sag = Mat4::from_rotation_z((h - 0.65) * 0.5) * Mat4::from_rotation_x((h - 0.5) * 0.3);
                (drop * Mat4::from_cols_array_2d(&whole) * sag).to_cols_array_2d()
            }
        } else {
            whole
        };
        if live.insts[k as usize].m != m {
            live.insts[k as usize].m = m;
            changed.push(k);
        }
    }
    changed
}

/// Set tree `i`'s instances to its pose `age` seconds into going from
/// `from` to `to` (CPU copy only).
fn pose_tree(live: &mut Live, i: usize, from: crate::ground::Pose, to: crate::ground::Pose, fall: Option<&faultline_core::terrain::Fall>, age: f32) {
    let t = &live.trees[i];
    let m = crate::ground::animate_fall(t, from, to, fall, age);
    let down = matches!(to, crate::ground::Pose::Down { .. });
    for &k in &t.insts {
        let inst = &mut live.insts[k as usize];
        inst.m = m.to_cols_array_2d();
        inst.dust = live.hue[i];
        if down {
            crate::ground::wilt(inst, 0.35);
        }
    }
}

/// Paint churned earth over map cell `cell` (n x n grid) into the splat:
/// `k` of the way to bare earth, rock scraped off with it.
fn churn(px: &mut [u8], size: u32, n: usize, cell: u32, k: f32) {
    let (cx, cz) = ((cell as usize % n) as f32, (cell as usize / n) as f32);
    let per = size as f32 / n as f32;
    let (x0, z0) = ((cx + 0.5) * per, (cz + 0.5) * per);
    let r = per * 1.25;
    let (lo_x, hi_x) = ((x0 - r).floor().max(0.0) as u32, ((x0 + r).ceil() as u32).min(size - 1));
    let (lo_z, hi_z) = ((z0 - r).floor().max(0.0) as u32, ((z0 + r).ceil() as u32).min(size - 1));
    for tz in lo_z..=hi_z {
        for tx in lo_x..=hi_x {
            let (dx, dz) = (tx as f32 + 0.5 - x0, tz as f32 + 0.5 - z0);
            let d = (dx * dx + dz * dz).sqrt() / r;
            if d >= 1.0 {
                continue;
            }
            // Ragged edge: a little hash noise on the falloff.
            let h = ((tx.wrapping_mul(73_856_093) ^ tz.wrapping_mul(19_349_663)) % 1000) as f32 / 1000.0;
            let w = (k * (1.0 - d * d) * (0.8 + 0.4 * h)).clamp(0.0, 1.0);
            let i = ((tz * size + tx) * 4) as usize;
            px[i] = (f32::from(px[i]) + (255.0 - f32::from(px[i])) * w) as u8;
            px[i + 1] = (f32::from(px[i + 1]) * (1.0 - w)) as u8;
        }
    }
}

/// Bring what models see of the ground up to date over an area.
fn resoil(queue: &wgpu::Queue, soil: &crate::soil::Soil, live: &Live, splat_size: u32, area: [f32; 4]) {
    let g = crate::soil::Ground { splat: &live.splat_px, splat_size: splat_size as usize, roads: &live.paint.px, yards: &live.paint.yards, dug: &live.dug, fine: &live.fine };
    let p = soil.paint(&g, area);
    let [x, y, width, height] = p.at;
    queue.write_texture(
        wgpu::TexelCopyTextureInfo { texture: live.land.texture(), mip_level: 0, origin: wgpu::Origin3d { x, y, z: crate::soil::LAYER }, aspect: wgpu::TextureAspect::All },
        bytemuck::cast_slice(&p.texels),
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(width * 8), rows_per_image: Some(height) },
        wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
    );
}

/// Trodden earth round a building site, ragged at the edge: where crews,
/// trucks and the ones who come after have worn the ground bare.
fn trodden(px: &mut [u8], w: &World, s: &crate::bases::Site) {
    let (x, z, hx, hz) = (s.x, s.z, s.hx, s.hz);
    let sp = w.splat_size as usize;
    let (s, c) = s.yaw.sin_cos();
    let reach = hx.hypot(hz);
    let apron = (2.5 + hx.min(hz) * 0.5).min(7.0);
    let to_px = |v: f32| (v + w.half) / (w.half * 2.0) * sp as f32;
    let ext = reach + apron * 1.4;
    let span = |v: f32| (to_px(v - ext).floor().max(0.0) as usize)..=((to_px(v + ext).ceil().max(0.0) as usize).min(sp - 1));
    let to_world = |i: usize| (i as f32 + 0.5) / sp as f32 * w.half * 2.0 - w.half;
    for iz in span(z) {
        for ix in span(x) {
            let (wx, wz) = (to_world(ix), to_world(iz));
            let (dx, dz) = (wx - x, wz - z);
            let (lx, lz) = (dx * c - dz * s, dx * s + dz * c);
            let d = (lx.abs() - hx).max(0.0).hypot((lz.abs() - hz).max(0.0)) + (crate::dressing::vnoise(wx * 0.3, wz * 0.3, 11) - 0.5) * apron * 0.8;
            let a = 1.0 - sstep(apron * 0.3, apron, d);
            let i = (iz * sp + ix) * 4;
            px[i] = px[i].max((a * 235.0) as u8);
        }
    }
}

/// New buildings: worn ground round each, then the yard and the service
/// road of the finished ones, with whatever grew there taken off.
fn build_up(map: &mut MapRes, queue: &wgpu::Queue, plan: &crate::bases::Plan) {
    use crate::bases::Cover;
    let (w, live) = (&map.world, &mut map.live);
    let sp = w.splat_size as usize;
    let to_world = |i: usize| (i as f32 + 0.5) / sp as f32 * w.half * 2.0 - w.half;
    let to_px = |v: f32| ((v + w.half) / (w.half * 2.0) * sp as f32).clamp(0.0, sp as f32 - 1.0) as usize;
    let mut dirty: Option<[f32; 4]> = None;
    let mut last = std::collections::BTreeMap::new();
    for (s, area) in &plan.log[live.sites..] {
        trodden(&mut live.splat_px, w, s);
        let Some(a) = area else { continue };
        last.insert(s.owner, (*s, *a));
        dirty = Some(dirty.map_or(*a, |d| [d[0].min(a[0]), d[1].min(a[1]), d[2].max(a[2]), d[3].max(a[3])]));
    }
    for (s, a) in last.values() {
        if plan.in_town(s.owner, w) {
            continue;
        }
        for iz in to_px(a[1])..=to_px(a[3]) {
            for ix in to_px(a[0])..=to_px(a[2]) {
                let (x, z) = (to_world(ix), to_world(iz));
                let Some(e) = plan.earth(s.owner, x, z).filter(|e| *e > -3.0) else { continue };
                let i = (iz * sp + ix) * 4;
                let k = sstep(-3.0, 0.5, e + (crate::dressing::vnoise(x * 0.3, z * 0.3, 11) - 0.5) * 3.0);
                if s.cover.loose() {
                    live.splat_px[i] = live.splat_px[i].max((k * 200.0) as u8);
                }
                live.splat_px[i + 3] = (f32::from(live.splat_px[i + 3]) * (1.0 - k)) as u8;
            }
        }
        // The old lot the map came with goes with the first yard.
        let (cx, cz, cr) = plan.lot(s.owner);
        for iz in to_px(cz - cr)..=to_px(cz + cr) {
            for ix in to_px(cx - cr)..=to_px(cx + cr) {
                let i = (iz * sp + ix) * 4 + 3;
                let k = sstep(cr, cr - 5.0, (to_world(ix) - cx).hypot(to_world(iz) - cz));
                live.splat_px[i] = (f32::from(live.splat_px[i]) * (1.0 - k)) as u8;
            }
        }
    }
    // Nothing green comes up through a floor, from the day it is laid out, and
    // no boulder is left standing on it.
    let new = &plan.log[live.sites..];
    let mut gone = Vec::new();
    let rocks = live.meta.iter().enumerate().filter(|(_, m)| matches!(m, crate::ground::Meta::Rock(_)));
    for (k, rock) in live.growth.iter().map(|&k| (k, false)).chain(rocks.map(|(k, _)| (k, true))) {
        let m = &mut live.insts[k].m;
        let (x, z) = (m[3][0], m[3][2]);
        let poured = !rock && dirty.is_some_and(|a| x > a[0] && x < a[2] && z > a[1] && z < a[3]) && plan.covers(x, z);
        if m[3][3] != 0.0 && (poured || new.iter().any(|(s, _)| s.inside(x, z, 0.8) > 0.0)) {
            *m = [[0.0; 4]; 4];
            gone.push(k as u32);
        }
    }
    if let (false, Some((buf, _))) = (gone.is_empty(), &map.scenery) {
        upload_insts(queue, buf, &live.insts, &mut gone);
    }
    let worn = new.iter().map(|(s, _)| (s, s.hx.hypot(s.hz) + 10.0)).map(|(s, r)| [s.x - r, s.z - r, s.x + r, s.z + r]);
    let lots = last.values().map(|(s, _)| plan.lot(s.owner)).map(|(x, z, r)| [x - r, z - r, x + r, z + r]);
    let changed = crate::soil::areas(new.iter().filter_map(|(_, a)| *a).chain(lots).chain(worn));
    let Some(area) = dirty else {
        for a in changed {
            resoil(queue, &map.soil, live, w.splat_size, a);
        }
        return;
    };
    let r = live.paint.redo(plan, area, w);
    live.dug.pave(area);
    let size = live.paint.size;
    for (z, px) in [(1, &live.paint.px), (3, &live.paint.yards)] {
        let mut rows = Vec::with_capacity((r.x1 - r.x0) * (r.z1 - r.z0));
        for iz in r.z0..r.z1 {
            rows.extend_from_slice(&px[iz * size + r.x0..iz * size + r.x1]);
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: live.land.texture(), mip_level: 0, origin: wgpu::Origin3d { x: r.x0 as u32, y: r.z0 as u32, z }, aspect: wgpu::TextureAspect::All },
            bytemuck::cast_slice(&rows),
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some((r.x1 - r.x0) as u32 * 8), rows_per_image: Some((r.z1 - r.z0) as u32) },
            wgpu::Extent3d { width: (r.x1 - r.x0) as u32, height: (r.z1 - r.z0) as u32, depth_or_array_layers: 1 },
        );
    }
    for a in changed {
        resoil(queue, &map.soil, live, w.splat_size, a);
    }
}

/// Paint what has been dug since last time, and heap up its earth.
fn dig_up(map: &mut MapRes, queue: &wgpu::Queue, digs: &crate::digs::Digs) {
    let (w, live) = (&map.world, &mut map.live);
    let (roads, yards) = (&live.paint.px, &live.paint.yards);
    let patches = live.dug.catch_up(digs, w, |i| crate::digs::road_edge(roads[i], yards[i]));
    let sv = w.n * live.sub + 1;
    let scs = 2.0 / live.sub as f32;
    let row = |v: f32| ((v + w.half) / scs).clamp(0.0, sv as f32 - 1.0) as usize;
    let mut gone = Vec::new();
    for p in patches {
        let [x, y, width, height] = p.at;
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: live.land.texture(), mip_level: 0, origin: wgpu::Origin3d { x, y, z: 2 }, aspect: wgpu::TextureAspect::All },
            bytemuck::cast_slice(&p.texels),
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(width * 8), rows_per_image: Some(height) },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
        let a = p.area;
        resoil(queue, &map.soil, live, w.splat_size, a);
        let rows = row(a[1]).saturating_sub(1)..(row(a[3]) + 3).min(sv);
        let hts = lifted(&live.dug, &live.fine, rows.start.saturating_sub(1)..(rows.end + 1).min(sv), sv, w.half);
        let at = (rows.start * sv * std::mem::size_of::<TerrVertex>()) as u64;
        queue.write_buffer(&map.terrain.0, at, bytemuck::cast_slice(&terrain_verts_grid(&hts, rows, sv, w.half, scs)));
        for &k in &live.growth {
            let m = &mut live.insts[k].m;
            let (x, z) = (m[3][0], m[3][2]);
            if m[3][3] != 0.0 && x > a[0] && x < a[2] && z > a[1] && z < a[3] && live.dug.bare(x, z) {
                *m = [[0.0; 4]; 4];
                gone.push(k as u32);
            }
        }
    }
    if let (false, Some((buf, _))) = (gone.is_empty(), &map.scenery) {
        upload_insts(queue, buf, &live.insts, &mut gone);
    }
}

fn upload_splat(queue: &wgpu::Queue, live: &Live, size: u32) {
    queue.write_texture(
        wgpu::TexelCopyTextureInfo { texture: &live.splat.tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        &live.splat_px,
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(size * 4), rows_per_image: Some(size) },
        wgpu::Extent3d { width: size, height: size, depth_or_array_layers: 1 },
    );
}

/// How much churned earth a change of a cell's blocker code leaves: a
/// dozer's work scrapes it bare, a tree blown down tears up a little.
fn churn_of(was: u8, now: u8) -> f32 {
    use faultline_core::terrain::{FELLED, FOREST};
    match (was, now) {
        (FOREST | FELLED | 2, 0) => 0.9,
        (FOREST, FELLED) => 0.45,
        _ => 0.0,
    }
}

/// Upload scenery instances `idx` (sorted) to the GPU in contiguous runs.
fn upload_insts(queue: &wgpu::Queue, buf: &wgpu::Buffer, insts: &[Inst], idx: &mut Vec<u32>) {
    idx.sort_unstable();
    idx.dedup();
    let size = std::mem::size_of::<Inst>() as u64;
    let mut i = 0;
    while i < idx.len() {
        let start = idx[i];
        let mut end = start;
        while i + 1 < idx.len() && idx[i + 1] == end + 1 {
            i += 1;
            end = idx[i];
        }
        queue.write_buffer(buf, u64::from(start) * size, bytemuck::cast_slice(&insts[start as usize..=end as usize]));
        i += 1;
    }
}

/// Bring the drawn ground in step with the match's: reshape the terrain
/// where pads were graded or banks cut, move scenery with it, start trees
/// falling or being dragged off, break up rock. Then advance the falls.
fn refresh_ground(map: &mut MapRes, queue: &wgpu::Queue, g: Option<&crate::ground::Ground>, time: f32) -> bool {
    use crate::ground::{Meta, Pose};
    let (v, half) = (map.world.v, map.world.half);
    let live = &mut map.live;
    let mut dirty: Vec<u32> = Vec::new();
    let mut new = false;
    // A building levels its plot, and the whole map is carved again round it.
    // That takes many frames' time, so it is done beside them.
    if let Some(g) = g.filter(|g| live.job.is_none() && live.seen != Some(g.rev) && g.heights.len() == v * v) {
        live.seen = Some(g.rev);
        let hts = eased_heights(&map.world, &g.heights);
        if hts != live.hts {
            let (w, sub, blockers) = (map.world.clone(), live.sub, g.blockers.clone());
            live.job = Some(std::thread::spawn(move || {
                let fine = sculpt_heights(&w, &hts, sub, &blockers);
                let texels = height_ao_texels(&w, &fine, w.n * sub + 1, 2.0 / sub as f32);
                let shade = crate::soil::Soil::shade_of(&texels);
                Relief { hts, fine, texels, shade }
            }));
        }
    }
    if let Some(Ok(Relief { hts, fine, texels, shade })) = live.job.take_if(|j| j.is_finished()).map(|j| j.join()) {
        let sv = map.world.n * live.sub + 1;
        let scs = 2.0 / live.sub as f32;
        // What changed, and as far round it as it shades the ground.
        let (mut flooded, mut moved) = (false, Vec::new());
        for (i, (now, old)) in fine.iter().zip(&live.fine).enumerate().filter(|(_, (a, b))| a != b) {
            let (x, z) = ((i % sv) as f32 * scs - half, (i / sv) as f32 * scs - half);
            moved.push((x, z));
            let damp = map.world.still(x, z) + crate::shore::DAMP;
            flooded |= *now < damp && *old >= damp;
        }
        let areas = crate::soil::areas_round(moved, 14.0);
        let at = |v: f32| ((v + half) / scs).clamp(0.0, sv as f32 - 1.0) as usize;
        let drawn = lifted(&live.dug, &fine, 0..sv, sv, half);
        map.floor = cull::Floor::new(&drawn, sv - 1, scs);
        for a in &areas {
            let rows = at(a[1])..at(a[3]) + 1;
            let first = (rows.start * sv * std::mem::size_of::<TerrVertex>()) as u64;
            queue.write_buffer(&map.terrain.0, first, bytemuck::cast_slice(&terrain_verts_grid(&drawn, rows.clone(), sv, half, scs)));
            queue.write_texture(
                wgpu::TexelCopyTextureInfo { texture: &live.htex.tex, mip_level: 0, origin: wgpu::Origin3d { x: 0, y: rows.start as u32, z: 0 }, aspect: wgpu::TextureAspect::All },
                bytemuck::cast_slice(&texels[rows.start * sv * 4..rows.end * sv * 4]),
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(sv as u32 * 8), rows_per_image: Some(rows.len() as u32) },
                wgpu::Extent3d { width: sv as u32, height: rows.len() as u32, depth_or_array_layers: 1 },
            );
        }
        for (k, (inst, m)) in live.insts.iter_mut().zip(&live.meta).enumerate() {
            if matches!(m, Meta::Shift | Meta::Rock(_)) && inst.m[3][3] != 0.0 {
                let (x, z) = (inst.m[3][0], inst.m[3][2]);
                let d = crate::ground::sample(&hts, v, half, x, z) - crate::ground::sample(&live.hts, v, half, x, z);
                if d.abs() > 1e-4 {
                    inst.m[3][1] += d;
                    dirty.push(k as u32);
                }
            }
        }
        for i in 0..live.trees.len() {
            let t = &live.trees[i];
            let d = crate::ground::sample(&hts, v, half, t.x, t.z) - crate::ground::sample(&live.hts, v, half, t.x, t.z);
            if d.abs() > 1e-4 {
                live.trees[i].y += d;
                let p = live.poses[i];
                let f = g.and_then(|g| g.fallen.get(&live.trees[i].cell)).copied();
                pose_tree(live, i, p, p, f.as_ref(), 1e3);
                dirty.extend(live.trees[i].insts.iter().copied());
            }
        }
        for a in &areas {
            map.lawn.redo(*a, &texels, sv, &live.paint);
        }
        if flooded {
            map.shore = crate::shore::Shore::new(&fine, &map.world, live.sub);
            map.mirror = Default::default();
        }
        (live.hts, live.fine) = (hts, fine);
        map.soil.shaded(shade);
        for a in areas {
            resoil(queue, &map.soil, live, map.world.splat_size, a);
        }
        new = true;
    }
    if let Some(g) = g.filter(|g| live.rev != Some(g.rev) && g.heights.len() == v * v) {
        new = true;
        // Trees whose cell changed: start them coming down (a fall long
        // ago, after a rejoin, is shown where it ended).
        for i in 0..live.trees.len() {
            let cell = live.trees[i].cell;
            let now = crate::ground::pose(g, cell);
            let was = live.poses[i];
            if now == was {
                continue;
            }
            let recent = g.fallen.get(&cell).is_some_and(|f| g.tick.saturating_sub(f.tick) < 90);
            live.poses[i] = now;
            if recent {
                live.anims.retain(|a| a.0 != i as u32);
                live.anims.push((i as u32, was, now, time));
            } else {
                pose_tree(live, i, was, now, g.fallen.get(&cell), 1e3);
                dirty.extend(live.trees[i].insts.iter().copied());
            }
        }
        // Churned earth where trees came down or dozers worked.
        let n = map.world.n;
        let mut torn = Vec::new();
        for (c, (&was, &now)) in live.blk.iter().zip(&g.blockers).enumerate() {
            let k = churn_of(was, now);
            if k > 0.0 {
                churn(&mut live.splat_px, map.world.splat_size, n, c as u32, k);
                torn.push(((c % n) as f32 * 2.0 + 1.0 - half, (c / n) as f32 * 2.0 + 1.0 - half));
            }
        }
        if !torn.is_empty() {
            upload_splat(queue, live, map.world.splat_size);
            for a in crate::soil::areas_round(torn, 4.0) {
                resoil(queue, &map.soil, live, map.world.splat_size, a);
            }
        }
        // Rock a dozer broke up.
        for (k, m) in live.meta.iter().enumerate() {
            if let Meta::Rock(c) = m {
                let c = *c as usize;
                if live.blk.get(c) == Some(&2) && g.blockers.get(c) == Some(&0) {
                    live.insts[k].m = [[0.0; 4]; 4];
                    dirty.push(k as u32);
                }
            }
        }
        dirty.extend(pose_bays(live, &g.blockers));
        live.rev = Some(g.rev);
        live.blk = g.blockers.clone();
        live.fallen = g.fallen.clone();
    }
    // Falls in progress.
    let mut done = Vec::new();
    for (n, (i, from, to, start)) in live.anims.clone().into_iter().enumerate() {
        let age = (time - start).max(0.0);
        let fall = live.fallen.get(&live.trees[i as usize].cell).copied();
        pose_tree(live, i as usize, from, to, fall.as_ref(), age);
        dirty.extend(live.trees[i as usize].insts.iter().copied());
        if age > 3.0 || matches!((from, to), (Pose::Down { .. }, Pose::Down { .. })) {
            done.push(n);
        }
    }
    for n in done.into_iter().rev() {
        live.anims.swap_remove(n);
    }
    if let (false, Some((buf, _))) = (dirty.is_empty(), &map.scenery) {
        upload_insts(queue, buf, &live.insts, &mut dirty);
    }
    new
}

fn draw_runs(pass: &mut wgpu::RenderPass<'_>, depot: &crate::depot::Depot, runs: &[cull::Run], id: meter::Pass, scenery: bool) {
    if meter::on() {
        let (n, tris) = runs.iter().fold((0, 0), |a, r| (a.0 + u64::from(r.n), a.1 + u64::from(r.count / 3) * u64::from(r.n)));
        meter::drawn(id, scenery, runs.len() as u64, n, tris);
    }
    depot.draw(pass, runs);
}

fn draw_terrain(pass: &mut wgpu::RenderPass<'_>, map: &MapRes, runs: &[(u32, u32)], id: meter::Pass) {
    pass.set_vertex_buffer(0, map.terrain.0.slice(..));
    pass.set_index_buffer(map.terrain.1.slice(..), wgpu::IndexFormat::Uint32);
    for &(first, n) in runs {
        pass.draw_indexed(first..first + n, 0, 0..1);
        meter::fixed(id, u64::from(n / 3));
    }
}

/// The sides of the skirt that `masks` puts in pass `k`.
fn draw_skirt(pass: &mut wgpu::RenderPass<'_>, skirt: &Skirt, masks: &[u8], k: usize, id: meter::Pass) {
    pass.set_vertex_buffer(0, skirt.buf.slice(..));
    let seen = skirt.sides.iter().zip(masks).filter(|(_, m)| *m & 1 << k != 0).map(|(s, _)| &s.0);
    for r in seen.chain([&skirt.flat]) {
        pass.draw(r.clone(), 0..1);
        meter::fixed(id, r.len() as u64 / 3);
    }
}

/// Frames in a row whose picture failed.
pub static BLANK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
use std::sync::atomic::Ordering::Relaxed;

impl CallbackTrait for Frame {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        screen: &ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let done = crate::prefs::guarded(|| self.render(device, queue, screen, encoder, resources));
        BLANK.store(if done.is_some() { 0 } else { BLANK.load(Relaxed) + 1 }, Relaxed);
        done.unwrap_or_default()
    }

    fn paint(&self, _info: egui::PaintCallbackInfo, render_pass: &mut wgpu::RenderPass<'static>, resources: &CallbackResources) {
        if let Some(res) = resources.get::<Resources>() {
            let _ = crate::prefs::guarded(|| res.post.paint(render_pass));
        }
    }
}

impl Frame {
    fn render(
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
        let t0 = std::time::Instant::now();
        let level = crate::prefs::get().graphics;
        let low = kit() == 0;
        let ppp = screen.pixels_per_point;
        let window = [((self.camera.rect.width() * ppp).round() as u32).max(1), ((self.camera.rect.height() * ppp).round() as u32).max(1)];
        res.post.begin(device, window, level);
        let size = res.post.size();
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
        let put = |data: &[u8], size: u32, x: u32| {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo { texture: &res.trail.1, mip_level: 0, origin: wgpu::Origin3d { x, y: 0, z: 1 }, aspect: wgpu::TextureAspect::All },
                data,
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(size * 4), rows_per_image: Some(size) },
                wgpu::Extent3d { width: size, height: size, depth_or_array_layers: 1 },
            );
        };
        let (ver, data, n) = &self.trail;
        if res.trail.0 != *ver && data.len() as u32 == n * n * 4 && res.trail.1.width() >= *n {
            put(data, *n, 0);
            res.trail.0 = *ver;
        }
        let (ver, data, n) = &self.drift;
        if res.drift != *ver && data.len() as u32 == n * n {
            put(&data.iter().flat_map(|&v| [v, 0, 0, 0]).collect::<Vec<_>>(), *n, res.trail.1.width() / 2);
            res.drift = *ver;
        }
        if fow_new || res.laying.is_some() || res.map.as_ref().is_none_or(|m| m.id != self.map_id || !Arc::ptr_eq(&m.world, &self.world)) {
            let laid = if at_once() {
                lay_out(&self.map_id, &self.world, self.ground.as_deref())
            } else {
                if res.laying.as_ref().is_none_or(|l| l.0 != self.map_id || !Arc::ptr_eq(&l.1, &self.world)) {
                    let (id, w, g) = (self.map_id.clone(), self.world.clone(), self.ground.clone());
                    res.laying = Some((id.clone(), w.clone(), std::thread::spawn(move || {
                        let laid = lay_out(&id, &w, g.as_deref());
                        crate::depot::unpacked();
                        laid
                    })));
                }
                let Some((.., job)) = res.laying.take_if(|l| l.2.is_finished()) else {
                    // The picture before stays out of sight (main.rs).
                    LOADING.store(true, Relaxed);
                    res.post.loaded();
                    return Vec::new();
                };
                LOADING.store(false, Relaxed);
                job.join().unwrap_or_else(|_| lay_out(&self.map_id, &self.world, self.ground.as_deref()))
            };
            let fow = &res.fow.as_ref().expect("made above").3;
            let map = build_map(device, queue, res, &self.map_id, self.world.clone(), fow, self.ground.as_deref(), laid);
            let parts = map.scenery.iter().flat_map(|s| s.1.iter().map(cull::Patch::part));
            // The town, and what is left of it.
            let m = assets3d::models();
            let town = self.world.civ.iter().flat_map(|c| [m.get(&c.model), m.get(&assets3d::ruin_of(&c.model, &self.world))]).flatten().map(|k| m.list[k].first);
            res.depot.fill(device, queue, m, parts.chain(self.draws.iter().chain(&self.units).map(|d| d.part)).chain(town));
            if kit() < 2 || crate::gauge::tight() {
                m.forget();
            }
            res.map = Some(map);
            res.post.loaded();
            res.far_drawn = false;
            (res.above.was, res.above.next) = (None, None);
            res.lists.patches_was.clear();
            res.tufts.thick.clear();
        }
        if let Some(map) = res.map.as_mut() {
            if refresh_ground(map, queue, self.ground.as_deref(), self.time) || self.plan.log.len() > map.live.sites {
                res.tufts.thick.clear();
            }
            if self.plan.log.len() > map.live.sites {
                build_up(map, queue, &self.plan);
                map.live.sites = self.plan.log.len();
                upload_splat(queue, &map.live, map.world.splat_size);
            }
            map.shore.plane = map.world.mirror(self.camera.target.x, self.camera.target.z);
            if map.world.pools.is_empty() && !map.world.ice && self.basins.is_some() {
                map.shore.plane += crate::lying::risen();
            }
            let mut pooled = None;
            if let Some(b) = self.basins.as_ref().filter(|b| map.pools.as_ref().is_none_or(|p| !Arc::ptr_eq(&p.0, b))) {
                let n = map.live.land.texture().width();
                let job = map.pooling.take().filter(|j| Arc::ptr_eq(&j.0, b)).unwrap_or_else(|| {
                    let (of, hts, reach) = (b.clone(), map.live.hts.clone(), map.world.half + crate::land::MARGIN);
                    (b.clone(), std::thread::spawn(move || (crate::lying::layer(&of, &hts, n as usize, reach), crate::lying::sheet(&of, &hts))))
                });
                if at_once() || job.1.is_finished() {
                    pooled = job.1.join().ok().map(|(layer, sheet)| (b.clone(), n, layer, sheet));
                } else {
                    map.pooling = Some(job);
                }
            }
            if let Some((b, n, layer, sheet)) = pooled {
                queue.write_texture(
                    wgpu::TexelCopyTextureInfo { texture: map.live.land.texture(), mip_level: 0, origin: wgpu::Origin3d { x: 0, y: 0, z: crate::lying::LAYER }, aspect: wgpu::TextureAspect::All },
                    bytemuck::cast_slice(&layer),
                    wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(n * 8), rows_per_image: Some(n) },
                    wgpu::Extent3d { width: n, height: n, depth_or_array_layers: 1 },
                );
                let buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("flood"), contents: bytemuck::cast_slice(if sheet.is_empty() { &[[0.0f32; 5]] } else { &sheet[..] }), usage: wgpu::BufferUsages::VERTEX });
                if std::env::var_os("FL_COUNT").is_some() {
                    let mut deep: Vec<_> = sheet.chunks(6).filter_map(|c| { let i = b.rim.len().min((((c[0][2] + b.n as f32) / 2.0) as usize) * (b.n + 1) + ((c[0][0] + b.n as f32) / 2.0) as usize); Some((c[0][3] - map.live.hts.get(i)?, c[0][0], c[0][2])) }).collect();
                    deep.sort_by(|a, b| b.0.total_cmp(&a.0));
                    let mut far: Vec<(f32, f32, f32)> = Vec::new();
                    for d in deep {
                        if far.iter().all(|f| (f.1 - d.1).hypot(f.2 - d.2) > 14.0) {
                            far.push(d);
                        }
                    }
                    eprintln!("FL_COUNT {}: {} cells of water, deepest {:?}", map.id, sheet.len() / 6, &far[..far.len().min(14)]);
                }
                map.pools = Some((b, buf, sheet.len() as u32));
            }
            if map.live.dug.behind(&self.digs) {
                dig_up(map, queue, &self.digs);
            }
        }
        res.sprite_count = self.sprites.len() as u32;
        if meter::on() {
            let k = 1.0 / self.camera.lens[1].max(1e-3);
            let area = |s: &crate::fx::Sprite| {
                let c = self.camera.view_proj * Vec3::from_slice(&s.pos).extend(1.0);
                if c.w < 1.0 || c.x.abs().max(c.y.abs()) > c.w * 1.1 {
                    return 0.0;
                }
                // Shares of the screen's height.
                let (wide, long) = (s.pos[3], s.pos[3].max(Vec3::from_slice(&s.axis).length()));
                // Wide marks come in tiles.
                let tiles = if (2.5..5.5).contains(&s.axis[3]) { s.axis[0].max(1.0) } else { 1.0 };
                (wide * long * (k * 0.5 / c.w).powi(2) * self.camera.rect.height() / self.camera.rect.width()).min(1.0) / (tiles * tiles)
            };
            meter::cover(self.sprites.iter().map(area).sum());
        }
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
        // Globals: Halton 8-sample TAA jitter, 2-Cascade CSM, 32 dynamic PBR lights,
        // planar water reflections, and GPU-instanced 3D grass carpet configuration.
        let vp_unjit = self.camera.view_proj;
        let inv_vp_unjit = vp_unjit.inverse();
        let eye = self.camera.eye();
        let prev_vp = std::mem::replace(&mut res.prev_vp, vp_unjit);
        let cut = (eye - std::mem::replace(&mut res.prev_eye, eye)).length() > 25.0;
        let [jx, jy] = res.post.jitter();
        let vp_main = Mat4::from_translation(Vec3::new(jx, jy, 0.0)) * vp_unjit;

        let near = res.map.as_mut().and_then(|m| m.night.as_mut()).map(|l| {
            let t = std::time::Instant::now();
            let c = self.camera.footprint(0.0);
            let view = [0, 1].map(|k| c.iter().map(|p| p[k]).fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v))));
            let at = l.frame(queue, &self.night, &self.plan, self.camera.target, [view[0].0, view[1].0, view[0].1, view[1].1], self.time);
            meter::since(meter::Stage::Light, t);
            at
        });
        let ruts = res.press.draw(device, queue, encoder, &self.tracks, &self.camera);
        let map = res.map.as_ref().expect("built above");
        // Seen from higher than a player gets: no grass or mirrored scenery,
        // plainer models, and the air stays clear.
        let high = (self.camera.distance - 190.0).max(0.0);
        let mut grass_on = !low && map.has_grass && high < 60.0;
        let mut gl = map.base;
        if self.moves {
            gl.light(&self.look, map.world.bio_rgb("base"));
            let s = Vec3::from_slice(&map.base.sun[..3]);
            gl.sun0 = [s.x, s.y, s.z, if map.world.info["biome"] == "desert" { 0.55 } else { 1.0 }];
        }
        gl.fog[3] += high * 1.6;
        gl.misc[0] += high * 2.0;
        gl.haze[3] *= 1.0 - 0.8 * (high / 250.0).min(1.0);
        gl.near = near.unwrap_or_default();
        gl.ruts = ruts;
        gl.dark = self.dark;
        gl.sensed = self.sensed;
        gl.sensed.n[3] = self.look.drive;
        gl.flood[3] = f32::from(u8::from(map.pools.is_some()));
        // What the sky reaches, for as long as there is something to reach it.
        let lies = gl.air[0] + gl.air[2] + gl.air[3] > 0.0;
        if lies {
            gl.sky = [0.5 / crate::lying::reach(map.world.half), 0.0, 0.0, 0.0];
        }
        gl.vp = vp_main.to_cols_array_2d();
        gl.inv_vp = inv_vp_unjit.to_cols_array_2d();
        gl.prev_vp = prev_vp.to_cols_array_2d();
        gl.eye = [eye.x, eye.y, eye.z, self.time];
        let sun = Vec3::new(gl.sun[0], gl.sun[1], gl.sun[2]);
        let c = self.camera.target;
        let shadow_vp = |rad: f32, res_px: u32| -> Mat4 {
            let off = rad.max(420.0);
            let light_view = Mat4::look_at_rh(c + sun * off, c, Vec3::Y);
            let texel = 2.0 * rad / res_px as f32;
            let lc = light_view.transform_point3(c);
            let snapped = Vec3::new((lc.x / texel).round() * texel, (lc.y / texel).round() * texel, lc.z);
            let fix = Mat4::from_translation(Vec3::new(snapped.x - lc.x, snapped.y - lc.y, 0.0));
            Mat4::orthographic_rh(-rad, rad, -rad, rad, 1.0, off * 2.0 + 120.0) * fix * light_view
        };
        let r_near = if low {
            self.camera.distance * 1.15 + 36.0
        } else {
            (self.camera.distance * 0.65 + 16.0).clamp(24.0, 76.0)
        };
        let r_far = (self.camera.distance * 2.1 + 130.0).clamp(160.0, 420.0 + (high - cull::ABOVE).clamp(0.0, 330.0));
        // From high up the wide map does for the whole view: the near one is
        // moved out of reach.
        let above = high > cull::ABOVE && !low;
        let svp_near = if above { Mat4::from_translation(Vec3::new(9.0, 9.0, 0.0)) * Mat4::from_scale(Vec3::ZERO) } else { shadow_vp(r_near, res.shadow_px) };
        // The wide map is redrawn every other frame; in between, both it and
        // the matrix it was drawn with are kept.
        let far_due = self.shadows && !low && (cut || res.far_kept);
        if far_due || !res.far_drawn {
            res.far_vp = shadow_vp(r_far, res.far_px);
        }
        let far_due = far_due || (self.shadows && !low && !res.far_drawn);
        res.far_drawn = !low && (res.far_drawn || far_due);
        res.far_kept = !far_due;
        let svp_far = res.far_vp;
        let plane = map.shore.plane;
        if !map.world.pools.is_empty() {
            queue.write_buffer(&map.water.0, u64::from(map.water.2) * 16, bytemuck::cast_slice(&map.world.raised()));
        }
        let m_refl = Mat4::from_translation(Vec3::new(0.0, 2.0 * plane, 0.0)) * Mat4::from_scale(Vec3::new(1.0, -1.0, 1.0));
        // Sort out what each pass draws, and upload the instances any does.
        let t1 = std::time::Instant::now();
        let mut views = cull::Views::new(
            &vp_unjit,
            eye,
            size[1] as f32,
            LOD_PX * (size[1] as f32 / 1080.0).max(1.0).sqrt() * if low { 1.6 } else { 1.0 } * (1.0 + (high / 100.0).min(3.0)),
            sun,
            &map.floor,
            (self.shadows && !above).then_some((svp_near, 2.0 * r_near / res.shadow_px as f32)),
            far_due.then_some((svp_far, 2.0 * r_far / res.far_px as f32)),
            (!low && map.has_water).then_some(vp_unjit * m_refl),
            &map.shore,
        );
        views.high = high;
        // No water in view, nothing to reflect.
        let water_on = map.shore.seen(|b| views.seen(b));
        let refl_on = !low && map.has_water && water_on && high < 60.0;
        if !refl_on {
            views.no_reflection();
        }
        let rim: Vec<u8> = map.skirt.sides.iter().map(|s| views.passes(&s.1, 0.0)).collect();
        if grass_on {
            map.lawn.list(self.camera.target.x, self.camera.target.z, &self.trod, &map.live.splat_px, map.world.splat_size as usize, &views, &mut res.tufts);
            queue.write_buffer(&res.tufts.buf, 0, bytemuck::cast_slice(&res.tufts.ids));
            grass_on = !res.tufts.ids.is_empty();
        }
        let models = assets3d::models();
        let lists = &mut res.lists;
        lists.terrain.iter_mut().for_each(Vec::clear);
        cull::list_tiles(&map.tiles, &views, &mut lists.terrain);
        for l in [&mut lists.scenery, &mut lists.draws, &mut lists.units] {
            l.clear();
        }
        if let Some((_, patches)) = &map.scenery {
            cull::list_patches(models, patches, &mut lists.patches_was, &views, &mut lists.scenery);
        }
        let mut insts: Vec<Inst> = Vec::with_capacity(self.draws.len() + self.units.len() + self.ghosts.len());
        lists.draws_was.list(models, &self.draws, &views, &mut insts, &mut lists.draws);
        lists.units_was.list(models, &self.units, &views, &mut insts, &mut lists.units);
        lists.ghosts.clear();
        for d in &self.ghosts {
            let (first, count, base) = models.mesh(d.part, 0);
            lists.ghosts.push(cull::Run { first, count, base, start: insts.len() as u32, n: 1, unit: models.home[d.part as usize] });
            insts.push(d.inst);
        }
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
        let lists = &res.lists;
        let all = [&lists.scenery, &lists.draws, &lists.units].into_iter().flat_map(|r| r.0.iter().flatten());
        res.depot.follow(device, queue, models, all.chain(&lists.ghosts));
        meter::since(meter::Stage::Pack, t1);
        gl.svp = svp_near.to_cols_array_2d();
        gl.svp_far = svp_far.to_cols_array_2d();
        gl.sun[3] *= 1.0 + self.flash;
        gl.sun_col[3] = if self.shadows { 1.0 } else { 0.0 };
        gl.heat_n = [0.0, res.post.frame(), if refl_on { 1.0 + plane } else { 0.0 }, -1e5];
        // Pack up to 32 real-time PBR dynamic point lights: live combat lights first,
        // then the nearest warm town streetlamp luminaires around the camera target.
        let mut ln = 0usize;
        for &(lp, lc) in &self.lights {
            if ln >= 32 {
                break;
            }
            gl.lights[ln] = lp;
            gl.light_col[ln] = lc;
            ln += 1;
        }
        if ln < 32 && !map.lamps.is_empty() && !self.moves {
            let max_d2 = (self.camera.distance + 65.0).powi(2);
            let mut near_lamps: Vec<(f32, [f32; 4])> = map
                .lamps
                .iter()
                .filter_map(|&lp| {
                    let d2 = (lp[0] - c.x).powi(2) + (lp[2] - c.z).powi(2);
                    let cut = self.dark.iter().any(|d| d[3] > (lp[0] * 0.37 + lp[2] * 0.61).fract().abs() && (lp[0] - d[0]).hypot(lp[2] - d[1]) < d[2]);
                    (d2 < max_d2 && !cut).then_some((d2, lp))
                })
                .collect();
            near_lamps.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, lp) in near_lamps {
                if ln >= 32 {
                    break;
                }
                gl.lights[ln] = [lp[0], lp[1], lp[2], 19.0];
                gl.light_col[ln] = [13.5, 8.2, 2.8, 13.5].map(|v| v * lp[3]);
                ln += 1;
            }
        }
        (gl.light_at, gl.light_in) = cull::light_cells(&gl.lights[..ln]);
        gl.light_n = [ln as f32, size[0] as f32, size[1] as f32, self.camera.distance];
        gl.grass_cfg = [c.x, c.z, 1.00, if grass_on { 1.0 } else { 0.0 }];
        // Textures are picked for the window's sharpness, which the upscaler restores.
        let part = res.post.part();
        (gl.leaf_a[3], gl.leaf_b[3]) = (part[0], part[1]);
        gl.fine[0] = (size[0] as f32 / window[0].max(1) as f32).clamp(0.6, 1.0);
        queue.write_buffer(&res.uniform, 0, bytemuck::bytes_of(&gl));
        let haze = gl.haze[3];
        res.post.params(queue, self.camera.lens, cut, haze);
        if !above {
            res.post.time(Slot::Near);
        }
        res.post.time(Slot::Main);
        if far_due {
            res.post.time(Slot::Far);
        }
        if refl_on {
            res.post.time(Slot::Refl);
        }

        if far_due {
            let mut gl_far = gl;
            gl_far.svp = svp_far.to_cols_array_2d();
            queue.write_buffer(&res.shadow_far_uniform, 0, bytemuck::bytes_of(&gl_far));
        }
        if refl_on {
            let mut gl_refl = gl;
            gl_refl.vp = (vp_unjit * m_refl).to_cols_array_2d();
            gl_refl.eye = [eye.x, 2.0 * plane - eye.y, eye.z, self.time];
            gl_refl.heat_n[2] = 0.0;
            gl_refl.heat_n[3] = plane - 0.02;
            gl_refl.grass_cfg[3] = 0.0;
            queue.write_buffer(&res.refl_uniform, 0, bytemuck::bytes_of(&gl_refl));
        }

        let stands = [self.drift.0, u64::from(map.live.rev.unwrap_or(0)), (self.time / 20.0) as u64];
        if lies && res.above.next.is_none() && res.above.was.is_none_or(|(was, at)| was != stands && at.elapsed().as_secs_f32() > crate::lying::ANEW) {
            res.above.was = Some((stands, std::time::Instant::now()));
            let mut top = gl;
            top.svp = crate::lying::matrix(map.world.half).to_cols_array_2d();
            queue.write_buffer(&res.above.uniform, 0, bytemuck::bytes_of(&top));
            let mut built: Vec<&Draw> = self.draws.iter().filter(|d| crate::lying::stands(d.inst.tint[3]) && cull::bounds(models, d).r * 2.0 > cull::SHELTER).collect();
            built.sort_by_key(|d| d.part);
            let bytes: Vec<Inst> = built.iter().map(|d| d.inst).chain([Inst::new(Mat4::ZERO)]).collect();
            let houses = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("houses from above"), contents: bytemuck::cast_slice(&bytes), usage: wgpu::BufferUsages::VERTEX });
            let mut next = crate::lying::Next { scenery: Vec::new(), built: Vec::new(), houses, begun: false };
            for r in map.scenery.iter().flat_map(|s| &s.1).filter_map(|p| p.plainly(models)) {
                cull::join(&mut next.scenery, r);
            }
            for (start, d) in (0..).zip(&built) {
                let (first, count, base) = models.mesh(d.part, 2);
                cull::join(&mut next.built, cull::Run { first, count, base, start, n: 1, unit: models.home[d.part as usize] });
            }
            if meter::on() {
                let all = || next.scenery.iter().chain(&next.built);
                eprintln!("the map from above: {} draws, {} tris", all().count(), all().map(|r| u64::from(r.n) * u64::from(r.count / 3)).sum::<u64>());
            }
            res.above.next = Some(next);
        }
        if let (true, Some(next)) = (lies, &mut res.above.next) {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("the map from above"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &res.above.views[1 - res.above.on],
                    depth_ops: Some(wgpu::Operations { load: if next.begun { wgpu::LoadOp::Load } else { wgpu::LoadOp::Clear(1.0) }, store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            next.begun = true;
            pass.set_pipeline(&res.shadow_pipe);
            pass.set_bind_group(0, &res.above.group, &[]);
            // Scripted pictures don't wait as long.
            let mut room = crate::lying::SHARE * if at_once() { 4 } else { 1 };
            if let Some((b, _)) = &map.scenery {
                pass.set_vertex_buffer(1, b.slice(..));
                res.depot.draw(&mut pass, &crate::lying::some(&mut next.scenery, &mut room));
            }
            pass.set_vertex_buffer(1, next.houses.slice(..));
            res.depot.draw(&mut pass, &crate::lying::some(&mut next.built, &mut room));
            if next.scenery.is_empty() && next.built.is_empty() {
                drop(pass);
                res.above.on = 1 - res.above.on;
                res.above.next = None;
            }
        }

        // Pass 1 & Pass 2: 2-Cascade Shadow Maps (4096x4096 tight near + 2048x2048 wide far).
        if self.shadows {
            let mut render_shadow = |label: &str, view: &wgpu::TextureView, group: &wgpu::BindGroup, draw_all: bool, id: meter::Pass, k: usize, slot: Slot| {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some(label),
                    color_attachments: &[],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view,
                        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: if draw_all { res.post.stamps(slot) } else { None },
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                if !draw_all {
                    return;
                }
                pass.set_pipeline(&res.terrain_shadow_pipe);
                pass.set_bind_group(0, group, &[]);
                draw_terrain(&mut pass, map, &lists.terrain[k], id);

                pass.set_pipeline(&res.shadow_pipe);
                pass.set_bind_group(0, group, &[]);
                if let Some((b, _)) = &map.scenery {
                    pass.set_vertex_buffer(1, b.slice(..));
                    draw_runs(&mut pass, &res.depot, &lists.scenery.0[k], id, true);
                }
                if let Some((b, _)) = &res.instances {
                    pass.set_vertex_buffer(1, b.slice(..));
                    draw_runs(&mut pass, &res.depot, &lists.draws.0[k], id, false);
                    draw_runs(&mut pass, &res.depot, &lists.units.0[k], id, false);
                }
            };
            render_shadow("sun shadow near", &res.shadow_view, &res.shadow_group, !above, meter::Pass::Near, cull::NEAR, Slot::Near);
            if far_due || low {
                render_shadow("sun shadow far", &res.shadow_far_view, &res.shadow_far_group, far_due, meter::Pass::Far, cull::FAR, Slot::Far);
            }
        }

        // Pass 3: Real-time Planar Water Reflection (1280x720 mirrored across y = WATER_Y).
        if refl_on {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("water reflection"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &res.refl_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.0, g: 0.0, b: 0.0, a: 0.0 }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &res.refl_depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Discard }),
                    stencil_ops: None,
                }),
                timestamp_writes: res.post.stamps(Slot::Refl),
                occlusion_query_set: None,
                multiview_mask: None,
            });
            rpass.set_bind_group(0, &map.refl_group[res.above.on], &[]);
            rpass.set_bind_group(1, res.post.no_feed(), &[]);
            let (b, n) = map.mirror.get_or_init(|| {
                let sheet = map.shore.sheet();
                (device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("where water is"), contents: bytemuck::cast_slice(&sheet), usage: wgpu::BufferUsages::VERTEX }), sheet.len() as u32)
            });
            rpass.set_pipeline(&res.mirror_pipe);
            rpass.set_vertex_buffer(0, b.slice(..));
            rpass.draw(0..*n, 0..9);
            rpass.set_pipeline(&res.refl_model_pipe);
            if let Some((b, _)) = &map.scenery {
                rpass.set_vertex_buffer(1, b.slice(..));
                draw_runs(&mut rpass, &res.depot, &lists.scenery.0[cull::REFL], meter::Pass::Refl, true);
            }
            if let Some((b, _)) = &res.instances {
                rpass.set_vertex_buffer(1, b.slice(..));
                draw_runs(&mut rpass, &res.depot, &lists.draws.0[cull::REFL], meter::Pass::Refl, false);
                draw_runs(&mut rpass, &res.depot, &lists.units.0[cull::REFL], meter::Pass::Refl, false);
            }
            rpass.set_pipeline(&res.refl_terrain_pipe);
            draw_terrain(&mut rpass, map, &lists.terrain[cull::REFL], meter::Pass::Refl);
            draw_skirt(&mut rpass, &map.skirt, &rim, cull::REFL, meter::Pass::Refl);
            if let (Some((b, _)), true) = (&res.sprites, res.sprite_count > 0) {
                rpass.set_pipeline(&res.refl_fx_pipe);
                rpass.set_bind_group(0, &map.refl_fx_group, &[]);
                rpass.set_vertex_buffer(0, b.slice(..));
                rpass.draw(0..6, 0..res.sprite_count);
            }
        }

        // The shapes of units out of sight, some 1080 lines high whatever the
        // scene's size, so the line round them is as thick on any screen.
        let veiled = &lists.units.0[cull::VEIL];
        let squares = if veiled.is_empty() { Vec::new() } else { crate::veil::squares(self.units.iter().filter(|d| d.veil() > 0.0).map(|d| cull::bounds(models, d)).map(|b| (vp_unjit * b.c.extend(1.0), b.r)), self.camera.lens) };
        if let (Some((b, _)), false) = (&res.instances, squares.is_empty()) {
            let size = res.post.full();
            if res.hidden.as_ref().is_none_or(|h| h.0 != size) {
                let n = ((size[1] as f32 / 1080.0).round() as u32).max(1);
                let shapes = post::view(device, "hidden units", size.map(|v| v.div_ceil(n)), SHAPE, 1, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING);
                let group = post::feed_group(device, &res.feed_layout, &shapes);
                res.hidden = Some((size, shapes, group));
            }
            let shapes = &res.hidden.as_ref().expect("just made").1;
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("hidden units"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: shapes,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&res.hid_pipe);
            pass.set_bind_group(0, &map.group[res.above.on], &[]);
            pass.set_bind_group(1, res.post.no_feed(), &[]);
            pass.set_vertex_buffer(1, b.slice(..));
            draw_runs(&mut pass, &res.depot, veiled, meter::Pass::Xray, false);
        }

        let target = res.post.scene.as_ref().expect("made in begin");
        let fog = gl.fog;
        let exp = (gl.sun[3] / (1.0 + self.flash)).max(0.1);
        let fog_hdr = |s: f32| -> f64 {
            let y = assets3d::srgb_to_linear(s).min(0.95);
            let u = (0.433 * y + (0.1875 * y * y + 0.952 * y * (1.0 - 0.984 * y)).max(0.0).sqrt()) / (2.0 * (1.0 - 0.984 * y)).max(0.05);
            (u * 0.6 / exp) as f64
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("battlefield"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target.msaa.as_ref().unwrap_or(&target.color),
                depth_slice: None,
                resolve_target: target.msaa.as_ref().map(|_| &target.color),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color { r: fog_hdr(fog[0]), g: fog_hdr(fog[1]), b: fog_hdr(fog[2]), a: 1.0 }),
                    store: if target.msaa.is_some() { wgpu::StoreOp::Discard } else { wgpu::StoreOp::Store },
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &target.depth,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            timestamp_writes: res.post.stamps(Slot::Main),
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_viewport(0.0, 0.0, size[0] as f32, size[1] as f32, 0.0, 1.0);
        pass.set_bind_group(0, &map.group[res.above.on], &[]);
        pass.set_bind_group(1, res.post.feed(), &[]);
        let units = &lists.units.0[cull::MAIN];
        // What stands comes first, so the ground under it is not painted.
        pass.set_pipeline(&res.model_pipe);
        if let Some((b, _)) = &map.scenery {
            pass.set_vertex_buffer(1, b.slice(..));
            draw_runs(&mut pass, &res.depot, &lists.scenery.0[cull::MAIN], meter::Pass::Main, true);
        }
        if let Some((b, _)) = &res.instances {
            pass.set_vertex_buffer(1, b.slice(..));
            draw_runs(&mut pass, &res.depot, &lists.draws.0[cull::MAIN], meter::Pass::Main, false);
        }
        if let (Some((b, _)), false) = (&res.instances, units.is_empty()) {
            pass.set_vertex_buffer(1, b.slice(..));
            draw_runs(&mut pass, &res.depot, units, meter::Pass::Main, false);
        }
        pass.set_pipeline(&res.terrain_pipe);
        draw_terrain(&mut pass, map, &lists.terrain[cull::MAIN], meter::Pass::Main);
        draw_skirt(&mut pass, &map.skirt, &rim, cull::MAIN, meter::Pass::Main);
        if grass_on {
            pass.set_pipeline(&res.grass_pipe);
            pass.set_vertex_buffer(0, res.grass_vb.slice(..));
            pass.set_index_buffer(res.grass_ib.slice(..), wgpu::IndexFormat::Uint16);
            let n = res.tufts.ids.len() as u32;
            pass.set_vertex_buffer(1, res.tufts.buf.slice(..));
            pass.draw_indexed(0..res.grass_idx_count, 0, 0..n);
            meter::fixed(meter::Pass::Main, u64::from(res.grass_idx_count / 3 * n));
        }
        pass.set_pipeline(&res.water_pipe);
        pass.set_bind_group(1, if refl_on { &res.refl_feed } else { res.post.no_feed() }, &[]);
        pass.set_vertex_buffer(0, map.water.0.slice(..));
        if water_on {
            pass.draw(0..map.water.1, 0..1);
        }
        if let Some((_, b, n)) = map.pools.as_ref().filter(|p| p.2 > 0 && gl.flood[0] > 0.0) {
            pass.set_pipeline(&res.flood_pipe);
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..*n, 0..1);
        }
        if let (Some((.., shapes)), false) = (&res.hidden, squares.is_empty()) {
            pass.set_pipeline(&res.veil_pipe);
            pass.set_bind_group(1, shapes, &[]);
            for run in squares {
                pass.draw(0..6, run);
            }
            pass.set_bind_group(1, res.post.no_feed(), &[]);
        }
        if let (Some((b, _)), true) = (&res.sprites, res.sprite_count > 0) {
            pass.set_pipeline(&res.fx_pipe);
            pass.set_bind_group(0, &map.fx_group, &[]);
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..6, 0..res.sprite_count);
            pass.set_bind_group(0, &map.group[res.above.on], &[]);
        }
        if let (Some((b, _)), false) = (&res.instances, lists.ghosts.is_empty()) {
            pass.set_vertex_buffer(1, b.slice(..));
            for p in [&res.ghost_depth, &res.ghost_pipe] {
                pass.set_pipeline(p);
                draw_runs(&mut pass, &res.depot, &lists.ghosts, meter::Pass::Main, false);
            }
        }
        drop(pass);

        res.post.run(device, encoder, haze > 0.02);
        if meter::frame(self.sprites.len()) == 30 {
            meter::memory(device);
        }
        meter::since(meter::Stage::Prepare, t0);
        Vec::new()
    }
}
