// Battlefield shaders: physically-balanced linear HDR lighting (sun + hemisphere
// + energy-conserving sky IBL), 12-tap rotated Vogel PCF shadows with normal bias,
// two-scale anti-tiling terrain with alpine snow ledges & snow sparkle, real
// triplanar surface normal mapping on buildings/vehicles, alpha-to-coverage
// backlit foliage, and 3D-lit billowing volumetric smoke. Tone mapping, linear
// bilateral AO, physical HDR bloom and colour grading run once in blit.wgsl.

struct G {
  vp: mat4x4<f32>,
  inv_vp: mat4x4<f32>,
  prev_vp: mat4x4<f32>,
  svp: mat4x4<f32>,
  svp_far: mat4x4<f32>,
  eye: vec4<f32>,      // xyz, time
  sun: vec4<f32>,      // direction to the sun, exposure
  sun_col: vec4<f32>,  // colour * intensity, shadows on
  hemi_sky: vec4<f32>,     // w: how much brighter the lamps burn
  hemi_gnd: vec4<f32>,
  env_top: vec4<f32>,
  env_hor: vec4<f32>,
  env_gnd: vec4<f32>,
  fog: vec4<f32>,      // sRGB colour, near
  misc: vec4<f32>,     // far, 1 / map width, half width, ice
  shallow: vec4<f32>,
  deep: vec4<f32>,
  tri: vec4<f32>,      // 1 / mean colour of the building photo texture, scale
  tints: array<vec4<f32>, 6>, // terrain layer tint, w = uv scale
  grade_a: vec4<f32>,  // shadow tint (sRGB), saturation
  grade_b: vec4<f32>,  // highlight tint (sRGB), contrast
  cloud: vec4<f32>,    // coverage, darkness, 1 / size, wind speed
  haze: vec4<f32>,     // low mist colour (sRGB), strength
  patches: vec4<f32>,  // ground colour patches (linear), strength
  cover: vec4<f32>,    // loose ground cover: kind, amount
  leaf_a: vec4<f32>,   // fallen-leaf colours (linear); w of both: how much of t_frame is in use
  leaf_b: vec4<f32>,
  heat_n: vec4<f32>,   // y: frame, z: refl_enabled, w: clip_y
  lights: array<vec4<f32>, 32>,    // xyz = world pos, w = radius
  light_col: array<vec4<f32>, 32>, // rgb = linear hdr color * intensity
  light_n: vec4<f32>,  // x: light count, y: target_w, z: target_h, w: cam_dist
  grass_cfg: vec4<f32>, // x: origin_x, y: origin_z, z: step, w: enabled (0/1)
  fine: vec4<f32>,     // x: scene size / window size, to pick texture detail for the window
  bank: vec4<f32>,     // sea fog: middle x, z and half sizes (0 none)
  light_at: vec4<f32>, // which lights reach where: corner x, z, cells to the metre
  light_in: array<vec4<u32>, 64>,
  near: vec4<f32>,     // near light picture: corner x, z, texels a metre, texels across
  ruts: vec4<f32>,     // picture of the tracks: corner x, z, 1 / its size, metres to a texel (0 none)
  dark: array<vec4<f32>, 2>, // power cut for now: middle x, z, radius, how far gone (0 none)
  sensed: vec4<f32>,         // how many thermal cones and radar beams, how dark it is
  cones: array<vec4<f32>, 24>, // x, z, reach, strength
  ways: array<vec4<f32>, 24>,  // which way it looks
  beams: array<vec4<f32>, 6>,  // x, z, reach, strength
  turns: array<vec4<f32>, 6>,  // angle of the sweep
  sense_at: vec4<f32>,         // which of them reach where: corner x, z, cells to the metre
  sense_in: array<vec4<u32>, 64>,
  storm: vec4<f32>,    // what is in the air: colour, how thick; sensed.w how fast it drives
  sun0: vec4<f32>,     // the sun the ground was painted under, how much of it is in the paint (0: it stands there)
  glow: vec4<f32>,     // light from the horizon where the sun is just out of sight, w: from the right or the left
  air: vec4<f32>,      // how wet the ground is, how hard it rains, how deep snow lies, how far sand has crept
  front: vec4<f32>,    // 1 sand, 2 snow, 3 fog, 4 rain; its head and its tail, metres along the wind; how soft its edge is
  mist: vec4<f32>,     // mist in the hollows: height of its top, how far that rolls, how thick
  flood: vec4<f32>,    // how full the hollows are, how full they were at the most, how fresh the mark of that is, 1 once they are known
  sky: vec4<f32>,      // the map from straight above: 1 / its size in metres (0 none)
};

@group(0) @binding(0) var<uniform> g: G;
@group(0) @binding(1) var s_rep: sampler;
@group(0) @binding(2) var s_clamp: sampler;
@group(0) @binding(3) var s_cmp: sampler_comparison;
@group(0) @binding(4) var t_noise: texture_2d<f32>;
@group(0) @binding(5) var t_fow: texture_2d<f32>;
@group(0) @binding(6) var t_shadow: texture_depth_2d;
@group(0) @binding(7) var t_splat: texture_2d<f32>;
@group(0) @binding(8) var t_la: texture_2d_array<f32>;
@group(0) @binding(9) var t_ln: texture_2d_array<f32>;
@group(0) @binding(10) var t_h: texture_2d<f32>;
@group(0) @binding(11) var t_skin: texture_2d<f32>;
@group(0) @binding(12) var t_leaf: texture_2d<f32>;
@group(0) @binding(13) var t_sa: texture_2d_array<f32>;
@group(0) @binding(14) var t_sn: texture_2d_array<f32>;
@group(0) @binding(16) var t_trail: texture_2d_array<f32>; // 0 tracks (tracks.rs), 1 wear and soot (weather.rs)
@group(0) @binding(17) var t_drift: texture_2d<f32>;
@group(0) @binding(19) var t_shadow_far: texture_depth_2d;
// Last frame's ambient occlusion and the depth it was seen at; for water, the
// mirrored scene.
@group(1) @binding(0) var t_frame: texture_2d<f32>;

// True on the Low setting (view3d.rs): fewer looks at textures, one sample to
// a pixel. Shapes, shadows and all that tells friend from foe stay.
const LITE: bool = false;

var<private> SURF_S: array<f32, 12> = array<f32, 12>(0.26, 0.42, 0.2, 0.3, 0.36, 0.42, 0.2, 0.17, 0.33, 0.25, 0.5, 0.38);
const PI: f32 = 3.14159265;

/* ---------- shared ---------- */

fn h31(q: vec3<f32>) -> f32 {
  var p = fract(q * 0.3183099 + 0.1);
  p = p * 17.0;
  return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
}
// Eight corners of h31 at once.
fn vn3(x: vec3<f32>) -> f32 {
  let i = floor(x);
  var f = fract(x);
  f = f * f * (3.0 - 2.0 * f);
  let a = fract(i * 0.3183099 + 0.1) * 17.0;
  let b = fract((i + 1.0) * 0.3183099 + 0.1) * 17.0;
  let xs = vec4(a.x, b.x, a.x, b.x);
  let ys = vec4(a.y, a.y, b.y, b.y);
  let m = xs * ys;
  let s = xs + ys;
  let lo = fract(m * a.z * (s + a.z));
  let hi = fract(m * b.z * (s + b.z));
  let h = mix(lo, hi, f.z);
  let r = mix(h.xz, h.yw, f.x);
  return mix(r.x, r.y, f.y);
}
fn fb3(p: vec3<f32>) -> f32 {
  return vn3(p) * 0.6 + vn3(p * 2.1 + 3.0) * 0.28 + vn3(p * 4.3 + 7.0) * 0.12;
}

fn ign(px: vec2<f32>) -> f32 {
  return fract(52.9829189 * fract(dot(px, vec2(0.06711056, 0.00583715))));
}

fn srgb_dec(c: vec3<f32>) -> vec3<f32> {
  return select(pow((c + 0.055) / 1.055, vec3(2.4)), c / 12.92, c <= vec3(0.04045));
}

// Convert an sRGB target palette colour (fog / mist) to linear HDR radiance
// that the film curve in post.wgsl turns back into that colour.
fn srgb_to_hdr(s: vec3<f32>) -> vec3<f32> {
  return lin_to_hdr(min(srgb_dec(s), vec3(0.95)));
}
// The same for a linear colour.
fn lin_to_hdr(y: vec3<f32>) -> vec3<f32> {
  let u = select(y, 0.376 + (sqrt(0.624 / (1.0 - y)) - 1.0) * 1.248, y > vec3(0.376));
  return u / (1.25 * max(g.sun.w, 0.1));
}

// Fast 4-tap shadow lookup for vertex shaders (weather / smoke).
fn shadow_point(wp: vec3<f32>) -> f32 {
  if (g.sun_col.w < 0.5) {
    return 1.0;
  }
  let c = g.svp * vec4(wp, 1.0);
  let p = c.xyz / c.w;
  let uv = vec2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
  if (uv.x < 0.0 || uv.y < 0.0 || uv.x > 1.0 || uv.y > 1.0 || p.z > 1.0) {
    return 1.0;
  }
  let t = 1.0 / f32(textureDimensions(t_shadow).x);
  let z = p.z - 0.0008;
  return 0.25 * (
    textureSampleCompareLevel(t_shadow, s_cmp, uv + vec2(-t, -t), z) +
    textureSampleCompareLevel(t_shadow, s_cmp, uv + vec2(t, -t), z) +
    textureSampleCompareLevel(t_shadow, s_cmp, uv + vec2(-t, t), z) +
    textureSampleCompareLevel(t_shadow, s_cmp, uv + vec2(t, t), z)
  );
}

// Cosine and sine of the golden angle, and of eleven of them.
const GOLD: vec2<f32> = vec2<f32>(-0.7373689, 0.6754903);
const GOLD_11: vec2<f32> = vec2<f32>(0.2992842, 0.9541640);

// 2-Cascade CSM soft shadows: tight 4096x4096 near cascade (12-tap IGN Vogel PCF)
// seamlessly cross-fading into wide 2048x2048 far mountain/ridge cascade (4-tap PCF).
fn shadow_far(wp: vec3<f32>, n: vec3<f32>, frag_xy: vec2<f32>) -> f32 {
  if (LITE) {
    return 1.0;
  }
  let slope = 1.0 - clamp(dot(n, g.sun.xyz), 0.0, 1.0);
  let biased = wp + n * (0.14 + 0.28 * slope) + g.sun.xyz * 0.08;
  let c = g.svp_far * vec4(biased, 1.0);
  let p = c.xyz / c.w;
  let uv = vec2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
  if (uv.x < 0.0 || uv.y < 0.0 || uv.x > 1.0 || uv.y > 1.0 || p.z > 1.0) {
    return 1.0;
  }
  let texel = 1.0 / f32(textureDimensions(t_shadow_far).x);
  let rot = ign(frag_xy + g.heat_n.y * 5.588) * 6.2831853;
  var d = vec2(cos(rot), sin(rot)) * (1.75 * texel);
  let z = p.z - (0.00055 + 0.00075 * slope);
  var s = 0.0;
  for (var k = 0; k < 4; k++) {
    s += textureSampleCompareLevel(t_shadow_far, s_cmp, uv + d, z);
    d = vec2(-d.y, d.x);
  }
  let edge = smoothstep(0.0, 0.05, min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y)));
  return mix(1.0, s * 0.25, edge);
}

// How open the point is to the sky, for shade(): set by shadow().
var<private> p_open: f32 = 1.0;
fn openness(wp: vec3<f32>) -> f32 {
  if (LITE) {
    return 1.0;
  }
  let c = g.prev_vp * vec4(wp, 1.0);
  let uv = vec2(c.x / c.w * 0.5 + 0.5, 0.5 - c.y / c.w * 0.5);
  if (c.w < 1.0 || any(uv < vec2(0.0)) || any(uv > vec2(1.0))) {
    return 1.0;
  }
  // Only a part of it was drawn on.
  let part = vec2(g.leaf_a.w, g.leaf_b.w);
  let s = textureSampleLevel(t_frame, s_clamp, min(uv * part, part - 0.5 / vec2<f32>(textureDimensions(t_frame))), 0.0).rg;
  return mix(s.r, 1.0, smoothstep(0.012, 0.035, abs(s.g - c.w) / c.w));
}

fn shadow(wp: vec3<f32>, n: vec3<f32>, frag_xy: vec2<f32>) -> f32 {
  p_open = openness(wp);
  if (g.sun_col.w < 0.5) {
    return 1.0;
  }
  let slope = 1.0 - clamp(dot(n, g.sun.xyz), 0.0, 1.0);
  let biased = wp + n * (0.06 + 0.13 * slope) + g.sun.xyz * 0.035;
  let c = g.svp * vec4(biased, 1.0);
  let p = c.xyz / c.w;
  let uv = vec2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
  let m_near = min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y));
  if (m_near <= 0.0 || p.z > 1.0) {
    return shadow_far(wp, n, frag_xy);
  }
  let texel = 1.0 / f32(textureDimensions(t_shadow).x);
  let rot = ign(frag_xy + g.heat_n.y * 5.588) * 6.2831853;
  let radius = 1.95 * (1.0 + 0.7 * g.fine.y) * texel;
  let z = p.z - (0.00036 + 0.00050 * slope);
  var d = vec2(cos(rot), sin(rot));
  if (LITE) {
    var few = 0.0;
    d *= 1.1 * texel;
    for (var k = 0; k < 4; k++) {
      few += textureSampleCompareLevel(t_shadow, s_cmp, uv + d, z);
      d = vec2(-d.y, d.x);
    }
    return mix(1.0, few * 0.25, smoothstep(0.0, 0.05, m_near) * (1.0 - 0.12 * g.fine.y));
  }
  var s = textureSampleCompareLevel(t_shadow, s_cmp, uv + d * (radius * 0.2041241), z);
  // Then from the rim inwards, a golden angle at a time. Where the middle and
  // the rim all agree, so does what lies between.
  d = mat2x2<f32>(GOLD_11.x, GOLD_11.y, -GOLD_11.y, GOLD_11.x) * d;
  for (var k = 11; k > 0; k--) {
    s += textureSampleCompareLevel(t_shadow, s_cmp, uv + d * (sqrt((f32(k) + 0.5) / 12.0) * radius), z);
    d = mat2x2<f32>(GOLD.x, -GOLD.y, GOLD.y, GOLD.x) * d;
    if (k == 7 && (s < 0.001 || s > 5.999)) {
      s *= 2.0;
      break;
    }
  }
  var sh_near = s / 12.0;
  if (m_near < 0.14) {
    let sh_f = shadow_far(wp, n, frag_xy);
    sh_near = mix(sh_f, sh_near, smoothstep(0.0, 0.14, m_near));
  }
  return mix(sh_near, 1.0, 0.12 * g.fine.y);
}

// How much of the sun something overhead keeps from a unit. Looked up four
// metres nearer the sun, so the shade of its own hull doesn't count.
fn overhead(wp: vec3<f32>, frag_xy: vec2<f32>) -> f32 {
  if (g.sun_col.w < 0.5) {
    return 0.0;
  }
  let q = wp + g.sun.xyz * 4.0;
  let p = (g.svp * vec4(q, 1.0)).xyz;
  if (any(abs(p.xy) > vec2(0.97))) {
    return 1.0 - shadow_far(q, g.sun.xyz, frag_xy);
  }
  let rot = ign(frag_xy + g.heat_n.y * 5.588) * 6.2831853;
  var d = vec2(cos(rot), sin(rot)) * (0.25 * length(vec3(g.svp[0].x, g.svp[1].x, g.svp[2].x)));
  var s = 0.0;
  for (var k = 0; k < 4; k++) {
    s += textureSampleCompareLevel(t_shadow, s_cmp, vec2(p.x, -p.y) * 0.5 + 0.5 + d, p.z);
    d = vec2(-d.y, d.x);
  }
  return 1.0 - 0.25 * s;
}

// Real-time PBR dynamic point lights (explosions, muzzle flashes, tracers,
// burning wrecks, and warm town streetlamps).
// The eye loses colour after dark, green first of all.
fn dusk(c: vec3<f32>) -> vec3<f32> {
  return mix(c, vec3(lumi(c)) * vec3(0.95, 1.02, 0.92), 0.5 * g.fine.y);
}
// Light at night, painted by night.rs: above, for the whole map, how bright on
// the left half, on the right the way it comes from and the height of the ground.
fn lamp_page(xz: vec2<f32>) -> vec2<f32> {
  let n = 1.0 / g.misc.y;
  return clamp(xz + 0.5 * n, vec2(0.5), vec2(n - 0.5)) / vec2(2.0 * n, n + g.near.w);
}
// Below, round the camera, the light of what moves, painted by near.rs: how
// bright, and that times its hue and the way it comes from.
fn near_page(xz: vec2<f32>) -> vec2<f32> {
  let n = 1.0 / g.misc.y;
  return (clamp((xz - g.near.xy) * g.near.z, vec2(0.5), vec2(g.near.w - 0.5)) + vec2(0.0, n)) / vec2(2.0 * n, n + g.near.w);
}
// From a fire over a lamp to daylight.
fn near_hue(m: vec4<f32>) -> vec3<f32> {
  let t = clamp(2.0 * m.y / max(m.x, 1e-4), 0.0, 2.0);
  return mix(mix(vec3(1.0, 0.4, 0.1), vec3(1.0, 0.78, 0.5), min(t, 1.0)), vec3(0.85, 0.92, 1.0), max(t - 1.0, 0.0));
}
// What a surface gives back of light from l; `round` of it comes from all about.
fn lamp_on(l: vec3<f32>, round: f32, n: vec3<f32>, v: vec3<f32>, diff: vec3<f32>, f0: vec3<f32>, a2: f32) -> vec3<f32> {
  let ndh = max(dot(n, normalize(l + v)), 0.0);
  let dd = ndh * ndh * (a2 - 1.0) + 1.0;
  return diff / PI * mix(max(dot(n, l), 0.0), 1.0, round) + f0 * min(a2 / (PI * dd * dd), 6.0) * 0.16;
}
// 1 where a strike has put the street's lights out: less than nothing is
// painted there for how far up the light is thrown.
fn struck(xz: vec2<f32>) -> f32 {
  return max(smoothstep(0.35, 0.65, -textureSampleLevel(t_drift, s_clamp, lamp_page(xz), 0.0).w), blackout(xz));
}
// 0..1 where the power is cut for a while, with a torn, soft edge.
fn blackout(xz: vec2<f32>) -> f32 {
  var k = 0.0;
  for (var n = 0; n < 2; n++) {
    let d = g.dark[n];
    let far = distance(xz, d.xy) / max(d.z, 0.1);
    if (d.w > 0.0 && far < 1.5) {
      let torn = textureSampleLevel(t_noise, s_rep, xz * 0.011, 0.0).g - 0.5;
      k = max(k, d.w * smoothstep(1.2, 0.45, far + torn * 0.55));
    }
  }
  return k;
}
// What is left of a street lamp's light: each goes at its own moment.
fn lamps_left(xz: vec2<f32>) -> f32 {
  let k = blackout(xz);
  if (k <= 0.0) {
    return 1.0;
  }
  let own = smoothstep(0.25, 0.75, textureSampleLevel(t_noise, s_rep, xz * 0.023 + 0.37, 0.0).r) * 0.75;
  return 1.0 - smoothstep(own, own + 0.2, k);
}
// How much of the street lamps' light there is: at dusk they come on a few at
// a time, all over the map.
fn lamps_on(xz: vec2<f32>) -> f32 {
  if (g.fine.z > 0.999) {
    return lamps_left(xz);
  }
  let own = smoothstep(0.25, 0.75, textureSampleLevel(t_noise, s_rep, xz * 0.031 + 0.71, 0.0).g) * 0.8;
  return smoothstep(own, own + 0.18, g.fine.z) * lamps_left(xz);
}
// How much of the sun is kept off the place at hand: there a base's lamps show
// at any hour. Set before `point_lights`.
var<private> p_shade: f32 = 0.0;
fn lamp_light(wp: vec3<f32>, n: vec3<f32>, v: vec3<f32>, diff: vec3<f32>, f0: vec3<f32>, rough: f32) -> vec3<f32> {
  // They show before it is quite dark.
  let late = max(g.fine.y, 0.75 * g.fine.z) * (1.0 + g.hemi_sky.w);
  // To an eye used to the sun they are only a part of what it sees out there.
  let early = p_shade * 0.62 * lumi(g.sun_col.rgb) * SUN * max(g.sun.y, 0.3) * (1.0 - g.fine.y);
  if (max(late, early) < 0.01) {
    return vec3(0.0);
  }
  // A wall is lit by what falls on the pavement before it.
  let at = wp.xz + n.xz * 1.1;
  let q = lamp_page(at);
  let d = textureSampleLevel(t_drift, s_clamp, q + vec2(0.5, 0.0), 0.0);
  // By day there are only those of a base.
  if (late < 0.001 && d.y <= 0.0) {
    return vec3(0.0);
  }
  let night = late * lamps_on(at);
  let k = mix(night, max(night, early * lamps_left(at)), d.y);
  let lamp = max(textureSampleLevel(t_drift, s_clamp, q, 0.0), vec4(0.0)) * vec4(vec3(k), 1.0);
  let m = textureSampleLevel(t_drift, s_clamp, near_page(at), 0.0);
  if (max(max(lamp.r, max(lamp.g, lamp.b)), m.x) < 1e-4) {
    return vec3(0.0);
  }
  let tall = wp.y - d.w;
  let high = max(tall - 4.5, 0.0);
  let a = max(rough * rough, 0.08);
  // Below nothing it is the shadow of a vehicle, which lies on the ground.
  let open = clamp(1.0 + min(m.x, 0.0) * late / max(lumi(lamp.rgb), 1e-3) * smoothstep(1.7, 0.5, tall), 0.0, 1.0);
  // Floodlit landmarks are lit from below to the top.
  let side = dot(d.xz, d.xz);
  let way = vec3(d.x, mix(sqrt(max(0.94 - side, 0.03)), -0.35, lamp.w * smoothstep(0.0, 5.0, high)), d.z);
  let one = length(way);
  var c = lamp.rgb * (open * exp(-high * mix(0.32, 0.055, lamp.w))) * lamp_on(way / one, mix(0.5, 0.1, min(one, 1.0)), n, v, diff, f0, a * a);
  if (m.x > 0.0) {
    let f = m.zw / m.x;
    let l = normalize(vec3(f.x, sqrt(max(1.0 - dot(f, f), 0.02)), f.y));
    // The glow of a fire climbs the houses round it.
    c += near_hue(m) * (late * m.x * exp(-high * mix(0.1, 0.32, min(2.0 * m.y / m.x, 1.0)))) * lamp_on(l, 0.12, n, v, diff, f0, a * a);
  }
  // Beside a bright moonlit ground they have to be warmer to tell.
  return c * (1.0 + g.hemi_sky.w * vec3(1.5, 0.6, -1.0)) / (1.0 + g.hemi_sky.w);
}

// The lights that reach a place, a bit for each (cull.rs).
fn lights_at(p: vec2<f32>) -> u32 {
  let c = (p - g.light_at.xy) * g.light_at.z;
  if (min(c.x, c.y) < 0.0 || max(c.x, c.y) >= 16.0) {
    return 0u;
  }
  let k = u32(c.y) * 16u + u32(c.x);
  return g.light_in[k / 4u][k % 4u];
}

fn point_lights(wp: vec3<f32>, n: vec3<f32>, v: vec3<f32>, albedo: vec3<f32>, rough: f32, metal: f32) -> vec3<f32> {
  var left = lights_at(wp.xz);
  let lamps = lamp_light(wp, n, v, albedo * (1.0 - metal), mix(vec3(0.04), albedo, metal), rough);
  if (left == 0u) {
    return lamps;
  }
  let diff = albedo * (1.0 - metal);
  let f0 = mix(vec3(0.04), albedo, metal);
  let a = max(rough * rough, 0.02);
  let a2 = a * a;
  let ndv = max(dot(n, v), 1e-3);
  var acc = vec3(0.0);
  while (left != 0u) {
    let k = firstTrailingBit(left);
    left &= left - 1u;
    let lp = g.lights[k];
    let to_l = lp.xyz - wp;
    let d2 = dot(to_l, to_l);
    let r2 = lp.w * lp.w;
    if (d2 >= r2) {
      continue;
    }
    let d = sqrt(max(d2, 1e-4));
    let l = to_l / d;
    let ndl = max(dot(n, l), 0.0);
    if (ndl <= 0.001) {
      continue;
    }
    let ratio = d2 / r2;
    let win = max(1.0 - ratio * ratio, 0.0);
    let atten = (win * win) / (d2 * 0.085 + 1.0);
    let rad = g.light_col[k].rgb * atten;
    let h = normalize(l + v);
    let ndh = max(dot(n, h), 0.0);
    let vdh = max(dot(v, h), 0.0);
    let dd = ndh * ndh * (a2 - 1.0) + 1.0;
    let spec_d = a2 / (PI * dd * dd);
    let vis = 0.5 / (ndl * sqrt(ndv * ndv * (1.0 - a2) + a2) + ndv * sqrt(ndl * ndl * (1.0 - a2) + a2) + 1e-4);
    let fr = f0 + (1.0 - f0) * pow(1.0 - vdh, 5.0);
    acc += (diff / PI + fr * spec_d * vis * 0.85) * rad * ndl;
  }
  // Many fires close together level off instead of bleaching the street.
  return lamps + acc / (1.0 + 0.4 * g.fine.y * max(acc.r, max(acc.g, acc.b)));
}
// Where lamps burn the moon hardly counts, and its shadows go soft.
fn by_lamp(sh: f32, lamps: vec3<f32>, albedo: vec3<f32>) -> f32 {
  let e = lumi(lamps) / max(lumi(albedo), 0.02);
  let moon = lumi(g.sun_col.rgb) * SUN * g.sun.y / PI;
  return mix(sh, 0.5, 0.85 * g.fine.y * smoothstep(0.12, 0.6, e / (e + moon)));
}

// Omnidirectional scattering of nearby fire/explosion lights inside volumetric smoke clouds.
fn point_lights_smoke(wp: vec3<f32>, alb: vec3<f32>) -> vec3<f32> {
  let cnt = min(u32(g.light_n.x), 32u);
  var acc = vec3(0.0);
  for (var k = 0u; k < cnt; k++) {
    let lp = g.lights[k];
    let to_l = lp.xyz - wp;
    let d2 = dot(to_l, to_l);
    let r2 = lp.w * lp.w;
    if (d2 >= r2) {
      continue;
    }
    let ratio = d2 / r2;
    let win = max(1.0 - ratio * ratio, 0.0);
    let atten = (win * win) / (d2 * 0.16 + 1.2);
    acc += g.light_col[k].rgb * atten;
  }
  return (alb * 0.65 + vec3(0.08)) * min(acc, vec3(3.0)) * 0.52;
}

// What the ground throws back up: its own colour by day, street light by night.
// Set by `fs_model` to how the ground right below differs from the map's.
var<private> p_ground: vec3<f32> = vec3<f32>(1.0);
fn ground_glow() -> vec3<f32> {
  return p_ground * mix(g.env_gnd.rgb, lumi(g.env_gnd.rgb) * vec3(0.68, 0.58, 0.46), g.fine.y);
}

// The sky as a mirror sees it: gradient, drifting clouds and the sun's glow,
// blurred by roughness.
fn sky_at(r: vec3<f32>, rough: f32) -> vec3<f32> {
  // A wall seen from above mirrors nothing but the ground.
  let below = smoothstep(0.02 + rough * 0.3, -0.04 - rough * 0.5, r.y);
  if (below >= 1.0) {
    return ground_glow();
  }
  let up = max(r.y, 0.0);
  var c = mix(g.env_hor.rgb, g.env_top.rgb, pow(up, mix(0.55, 1.0, rough)));
  let q = r.xz / (up + 0.22) * 0.09 + vec2(0.8, 0.45) * g.eye.w * 0.0012;
  // On rough ground and walls the clouds blur into their mean.
  var n = 0.496;
  let even = smoothstep(0.6, 0.75, rough);
  if (even < 1.0 && up > 0.0) {
    let lod = rough * 7.0;
    n = mix(textureSampleLevel(t_noise, s_rep, q, lod).r * 0.62 + textureSampleLevel(t_noise, s_rep, q * 2.7 + 0.37, lod).g * 0.38, n, even);
  }
  let thick = smoothstep(0.62 - g.cloud.x * 0.3, 0.8 - g.cloud.x * 0.2, n) * smoothstep(0.0, 0.25, up);
  c = mix(c, mix(g.env_hor.rgb * 1.25, g.env_top.rgb * 0.8 + g.sun_col.rgb * 0.16, 0.6), thick * 0.75);
  c += g.sun_col.rgb * pow(max(dot(r, g.sun.xyz), 0.0), mix(90.0, 5.0, sqrt(rough))) * mix(0.5, 0.05, rough) * (1.0 - 0.7 * g.fine.y);
  return mix(c, ground_glow(), below);
}

// Physically balanced PBR lighting: Lambert + GGX sun, hemisphere fill,
// and energy-conserving diffuse/specular sky environment IBL.
// Outdoors the sun is some five times the light of the sky, and what the sky
// gives has bounced about enough to be less blue than it looks.
const SUN: f32 = 1.3;
fn shade_of(fill: vec3<f32>) -> vec3<f32> {
  return mix(fill, vec3(lumi(fill)), 0.4) * 0.6;
}
// The sky over the sun that is just out of sight. It throws no shadow.
fn afterglow(n: vec3<f32>) -> vec3<f32> {
  return g.glow.rgb * max(dot(n, vec3(0.894 * g.glow.w, 0.447, 0.0)), 0.0) * 0.6;
}
fn shade(albedo: vec3<f32>, n: vec3<f32>, v: vec3<f32>, rough: f32, metal: f32, env_int: f32, sh: f32) -> vec3<f32> {
  let l = g.sun.xyz;
  let ndl = max(dot(n, l), 0.0);
  let diff = albedo * (1.0 - metal);
  let f0 = mix(vec3(0.04), albedo, metal);
  let h = normalize(l + v);
  let ndh = max(dot(n, h), 0.0);
  let ndv = max(dot(n, v), 1e-3);
  let vdh = max(dot(v, h), 0.0);
  let a = max(rough * rough, 0.002);
  let a2 = a * a;
  let dd = ndh * ndh * (a2 - 1.0) + 1.0;
  let d = a2 / (PI * dd * dd);
  let vis = 0.5 / (ndl * sqrt(ndv * ndv * (1.0 - a2) + a2) + ndv * sqrt(ndl * ndl * (1.0 - a2) + a2) + 1e-5);
  let f = f0 + (1.0 - f0) * pow(1.0 - vdh, 5.0);
  let open = p_open;
  // Behind rain clouds the sun still lights, but nothing mirrors its disc.
  var col = (diff / PI + f * d * vis * (1.0 - 0.95 * clamp(g.air.y * 2.0, 0.0, 1.0))) * g.sun_col.rgb * SUN * ndl * sh * mix(0.7, 1.0, open);
  // Sky from above, sunlit ground from below, both cut by what is around;
  // light bouncing between bright surfaces fills some of that back in.
  let shut = max(vec3(open), ((open * (2.0404 * albedo - 0.3324) + (-4.7951 * albedo + 0.6417)) * open + (2.7552 * albedo + 0.6903)) * open);
  var fill = mix(g.hemi_gnd.rgb * p_ground, g.hemi_sky.rgb, n.y * 0.5 + 0.5);
  let up = mix(g.env_hor.rgb, g.env_top.rgb, clamp(n.y, 0.0, 1.0));
  fill += select(up, mix(g.env_hor.rgb, ground_glow(), clamp(-n.y * 3.0, 0.0, 1.0)), n.y < 0.0) * env_int;
  col += diff * (shade_of(fill) + afterglow(n)) * shut / PI;
  // Reflections (the split-sum fit of Karis).
  let c0 = vec4(-1.0, -0.0275, -0.572, 0.022) * rough + vec4(1.0, 0.0425, 1.04, -0.04);
  let a004 = min(c0.x * c0.x, exp2(-9.28 * ndv)) * c0.x + c0.y;
  let ab = vec2(-1.04, 1.04) * a004 + c0.zw;
  col += sky_at(reflect(-v, n), rough) * (f0 * ab.x + ab.y) * env_int * mix(open, 1.0, 0.25 * metal);
  return col;
}

// Sky as a finished surface mirrors it: haze over the horizon, a dark line of
// land under it, the glow round the sun, all blurred by roughness.
fn mirror_sky(r: vec3<f32>, rough: f32, sh: f32) -> vec3<f32> {
  let k = mix(0.03, 0.55, rough);
  let sky = mix(g.env_hor.rgb * 1.12, g.env_top.rgb, pow(clamp(r.y, 0.0, 1.0), 0.6));
  var c = mix(ground_glow() * 0.6, sky, smoothstep(-k, k, r.y));
  let a = (r.y - 0.13) / (0.09 + rough * 0.4);
  let b = (r.y + 0.05) / (0.05 + rough * 0.3);
  c = c * (1.0 - 0.5 * exp(-b * b)) + g.env_hor.rgb * 0.45 * exp(-a * a);
  let s = max(dot(r, g.sun.xyz), 0.0);
  return c + g.sun_col.rgb * pow(s, mix(120.0, 5.0, rough)) * mix(0.55, 0.1, rough) * (0.35 + 0.65 * sh);
}

// Satin metal, lacquer and glass: a base layer under an optional clear coat.
fn shade_fine(albedo: vec3<f32>, n: vec3<f32>, v: vec3<f32>, rough: f32, metal: f32, coat: f32, sh: f32) -> vec3<f32> {
  let l = g.sun.xyz;
  let h = normalize(l + v);
  let ndl = max(dot(n, l), 0.0);
  let ndh = max(dot(n, h), 0.0);
  let ndv = max(dot(n, v), 1e-3);
  let vdh = max(dot(v, h), 0.0);
  let diff = albedo * (1.0 - metal);
  let f0 = mix(vec3(0.04), albedo, metal);
  let a = max(rough * rough, 0.004);
  let a2 = a * a;
  let dd = ndh * ndh * (a2 - 1.0) + 1.0;
  let vis = 0.5 / (ndl * sqrt(ndv * ndv * (1.0 - a2) + a2) + ndv * sqrt(ndl * ndl * (1.0 - a2) + a2) + 1e-5);
  let f = f0 + (1.0 - f0) * pow(1.0 - vdh, 5.0);
  var col = (diff / PI + f * (a2 / (PI * dd * dd)) * vis) * g.sun_col.rgb * SUN * ndl * sh;
  var fill = mix(g.hemi_gnd.rgb * p_ground, g.hemi_sky.rgb, n.y * 0.5 + 0.5);
  let up = mix(g.env_hor.rgb, g.env_top.rgb, clamp(n.y, 0.0, 1.0));
  fill += select(up, mix(g.env_hor.rgb, ground_glow(), clamp(-n.y * 3.0, 0.0, 1.0)), n.y < 0.0) * 0.66;
  col += diff * (shade_of(fill) + afterglow(n)) * mix(0.45, 1.0, p_open) / PI;
  let r = reflect(-v, n);
  let fr = pow(1.0 - ndv, 5.0);
  col += (f0 + (max(vec3(1.0 - rough), f0) - f0) * fr) * mirror_sky(r, rough, sh) * (1.0 - rough * 0.35);
  if (coat > 0.0) {
    let fc = (0.04 + 0.96 * fr) * coat;
    let cd = ndh * ndh * (0.0004 - 1.0) + 1.0;
    let sun = min(0.0004 / (PI * cd * cd), 90.0) * 0.25 * (0.04 + 0.96 * pow(1.0 - vdh, 5.0)) * coat;
    col = col * (1.0 - fc) + mirror_sky(r, 0.04, sh) * fc + g.sun_col.rgb * ndl * sh * sun;
  }
  return col;
}

struct Finish {
  col: vec3<f32>,
  rough: f32,
  metal: f32,
  coat: f32,
  bump: vec3<f32>,
};
// Finishes worked out per pixel instead of painted (vertex kinds 15 and up, see
// FIN in src/units/finish.js). `p` in object space, `an` its projection weights,
// `px` metres per pixel: detail smaller than that fades to its average.
fn finish_of(kind: u32, c0: vec3<f32>, rough0: f32, metal0: f32, p: vec3<f32>, an: vec3<f32>, px: f32) -> Finish {
  var o = Finish(c0, rough0, metal0, 0.0, vec3(0.0));
  let sx = an.x > max(an.y, an.z);
  let sy = an.y >= max(an.x, an.z);
  // The face's own axes, near enough: along, and up.
  let q = select(select(p.xy, p.xz, sy), p.zy, sx);
  let near = clamp(1.0 - px / 0.0035, 0.0, 1.0);
  let mid = clamp(1.0 - px / 0.02, 0.0, 1.0);
  var blot = 0.0;
  if (kind != 17u && kind != 18u && kind != 20u && kind < 22u) {
    blot = fb3(p * 1.7 + 4.0) - 0.5;
  }
  switch (kind) {
    // Satin metallic paint: fine flake under a light coat.
    case 15u: {
      let fl = h31(floor(p * 640.0) + 0.5) - 0.5;
      o.col = c0 * (1.0 + fl * 0.22 * near + blot * 0.05);
      o.rough = rough0 + fl * 0.14 * near + blot * 0.05;
      o.coat = 0.3;
    }
    // Carbon composite: 2x2 twill, darker and shinier by turns.
    case 16u: {
      let w = floor(q * 190.0);
      let tw = step(1.5, (w.x + w.y) - 4.0 * floor((w.x + w.y) * 0.25)) - 0.5;
      o.col = c0 * (1.0 + tw * 0.5 * near + blot * 0.18);
      o.rough = clamp(rough0 - tw * 0.16 * near + blot * 0.1, 0.12, 1.0);
      o.coat = 0.35;
    }
    // Lacquer and dark glass.
    case 17u: {
      o.coat = 1.0;
    }
    // Solar cells under glass: gridlines and busbars.
    case 18u: {
      let c = abs(fract(q / 0.156) - 0.5) * 2.0;
      let edge = smoothstep(0.93, 0.965, max(c.x, c.y));
      let bus = smoothstep(0.9, 0.97, abs(fract(q.x / 0.052) - 0.5) * 2.0);
      let line = max(edge, bus * 0.45) * mid;
      let id = h31(vec3(floor(q / 0.156), 1.0));
      // Anti-reflective glass: the blue of the cells wins over the sky.
      o.col = mix(c0 * (1.0 + 0.4 * id), vec3(0.42, 0.45, 0.5), line * 0.45);
      o.rough = 0.95;
      o.metal = 0.0;
      o.coat = 0.3;
    }
    // Clean cladding: standing seams, a course joint, faint rain marks.
    case 19u: {
      let u = abs(fract(q.x / 0.9) - 0.5) * 2.0;
      let t = abs(fract(q.y / 1.8 + 0.5) - 0.5) * 2.0;
      let wall = 1.0 - an.y;
      let seam = max(smoothstep(0.965, 0.985, u), smoothstep(0.985, 0.993, t)) * clamp(1.0 - px / 0.04, 0.0, 1.0) * wall;
      let rain = smoothstep(0.55, 0.95, vn3(vec3(q.x * 11.0, q.y * 0.9, 3.0))) * wall;
      o.col = c0 * (1.0 - seam * 0.55) * (1.0 - rain * 0.09) * (1.0 + blot * 0.08);
      o.rough = rough0 + rain * 0.1;
      o.coat = 0.12;
    }
    // Louvres and grilles: slats along the face.
    case 20u: {
      let f = fract(q.y / 0.034);
      let k = clamp(1.0 - px / 0.012, 0.0, 1.0);
      let gap = smoothstep(0.52, 0.62, f) * (1.0 - smoothstep(0.93, 1.0, f));
      o.col = c0 * mix(0.6, mix(1.15, 0.12, gap), k);
      o.bump = vec3(0.0, (0.35 - f) * 0.9 * k * (1.0 - gap), 0.0);
    }
    // Soft black polymer and knitted joint covers.
    case 21u: {
      let k = fract((q + vec2(0.0, 0.5) * floor(q.x * 260.0)) * 260.0) - 0.5;
      o.col = c0 * (1.0 + (0.35 - length(k)) * 0.5 * near + blot * 0.12);
      o.rough = clamp(rough0 + blot * 0.1, 0.3, 1.0);
    }
    // Matt military coat: orange-peel, scuffs, a little sun fade.
    default: {
      var gr = 0.0;
      if (near > 0.0) {
        gr = vn3(p * 340.0) - 0.5;
      }
      let fade = smoothstep(0.35, 0.8, fb3(p * 0.9 + 9.0));
      var scuff = 0.0;
      if (mid > 0.0) {
        scuff = smoothstep(0.7, 0.86, vn3(p * vec3(21.0, 60.0, 21.0)));
        if (scuff > 0.0) {
          scuff = scuff * smoothstep(0.5, 0.75, vn3(p * 2.7 + 6.0)) * mid;
        }
      }
      o.col = mix(c0 * (0.9 + 0.22 * fade + gr * 0.1 * near), vec3(0.3, 0.3, 0.27), scuff * 0.22);
      o.rough = clamp(rough0 + gr * 0.12 * near + scuff * 0.1, 0.2, 1.0);
      o.bump = vec3(gr * 0.05 * near);
    }
  }
  return o;
}

// Drifting cloud shadows: 1 in sunlight, down to 1 - darkness under cloud.
fn clouds(wp: vec3<f32>) -> f32 {
  if (g.cloud.x < 0.01) {
    return 1.0;
  }
  let q = (wp.xz - g.sun.xz / max(g.sun.y, 0.2) * (60.0 - wp.y)) * g.cloud.z;
  let wind = vec2(0.8, 0.45) * g.eye.w * g.cloud.w * g.cloud.z;
  let a = textureSampleLevel(t_noise, s_rep, q * 0.11 + wind * 0.11, 0.0).r;
  let b = textureSampleLevel(t_noise, s_rep, q * 0.27 + wind * 0.2 + vec2(0.37, 0.71), 0.0).g;
  var c = 0.5;
  if (!LITE) {
    c = textureSampleLevel(t_noise, s_rep, q * 0.7 + wind * 0.3 + vec2(0.13, 0.29), 0.0).b;
  }
  let n = a * 0.6 + b * 0.3 + c * 0.1;
  let t = 1.0 - g.cloud.x;
  let k = smoothstep(t * 0.9 + 0.05 - 0.07, t * 0.9 + 0.05 + 0.09, n);
  return 1.0 - k * g.cloud.y;
}

// Sun that gets through to a point: nothing to look up in the sky from the shade.
fn sunlit(wp: vec3<f32>, n: vec3<f32>, frag_xy: vec2<f32>) -> f32 {
  let sh = shadow(wp, n, frag_xy);
  if (sh <= 0.0) {
    return 0.0;
  }
  return sh * clouds(wp);
}

fn lumi(c: vec3<f32>) -> f32 {
  return dot(c, vec3(0.2126, 0.7152, 0.0722));
}

// Linear HDR atmospheric haze, distance fog with sun in-scattering, and fog of war.
// Tone mapping, sRGB conversion and map colour grade run once in post.wgsl.
// A bank of sea fog lying on the water, coming in on the wind: tall things
// stand out of it, and it stays thin enough to see a ship through.
// How thick it may get: thinner over ships, whose colours must still show.
var<private> fog_most: f32 = 0.62;
// A low tongue of the bank, in under the bridge and a little way into the bay,
// farther at one time than at another. Always thin: ships pass through it.
fn fog_tongue(c: vec3<f32>, wp: vec3<f32>, view: vec3<f32>) -> vec3<f32> {
  // Its top stays below the road on the bridge.
  let under = 1.8 - wp.y;
  if (under <= 0.0) { return c; }
  let run = under / max(-view.y, 0.3);
  let p = (wp - view * run * 0.5).xz;
  let t = g.eye.w;
  let reach = 1.0 + 0.16 * sin(t * 0.021);
  let a = (p.x - g.bank.x - g.bank.z * 0.4) / (g.bank.z * 0.86 * reach);
  if (a < 0.0 || a > 1.0) { return c; }
  let puff = textureSampleLevel(t_noise, s_rep, p * vec2(0.008, 0.015) - vec2(t * 0.007, t * 0.0011), 0.0).g;
  let b = (p.y - g.bank.y - 16.0 - 9.0 * sin(p.x * 0.031 + t * 0.012)) / mix(38.0, 15.0, a);
  let thick = exp(-b * b * 1.6) * smoothstep(0.0, 0.3, a) * smoothstep(1.0, 0.45, a) * smoothstep(0.15, 0.7, puff);
  let k = min(1.0 - exp(-run * thick * 0.28), 1.0) * 0.2;
  if (k <= 0.0) { return c; }
  let col = srgb_to_hdr(vec3(0.36, 0.42, 0.54)) * mix(0.8, 1.1, puff) + lamp_light(vec3(p.x, 2.0, p.y), vec3(0.0, 1.0, 0.0), -view, vec3(0.4), vec3(0.0), 1.0);
  return mix(c, col, k);
}
fn sea_fog(c: vec3<f32>, wp: vec3<f32>, view: vec3<f32>) -> vec3<f32> {
  let top = 10.0;
  let under = top - wp.y;
  if (under <= 0.0) { return c; }
  let run = under / max(-view.y, 0.3);
  let p = (wp - view * run * 0.45).xz;
  let e = length((p - g.bank.xy) / g.bank.zw);
  if (e > 1.25) { return c; }
  let t = g.eye.w;
  let big = textureSampleLevel(t_noise, s_rep, p * 0.0055 - vec2(t * 0.0045, t * 0.0008), 0.0).g;
  let small = textureSampleLevel(t_noise, s_rep, p * vec2(0.014, 0.021) - vec2(t * 0.013, 0.0), 0.0).g;
  let puff = big * 0.65 + small * 0.4;
  let thick = smoothstep(1.2, 0.35, e + (0.5 - puff) * 0.9) * mix(0.45, 1.0, smoothstep(0.3, 0.75, puff));
  let k = 1.0 - exp(-run * (under / top) * thick * 0.13);
  // Moonlight on its folds.
  let col = srgb_to_hdr(vec3(0.36, 0.42, 0.54)) * mix(0.75, 1.15, puff);
  return mix(c, col, min(k, fog_most));
}

// 0 for what gives light itself.
var<private> p_dusk: f32 = 1.0;
// How much light the fog of war leaves here, for the air above it too.
var<private> p_seen: f32 = 1.0;
fn finish(c: vec3<f32>, depth: f32, fow_k: f32, wp: vec3<f32>) -> vec3<f32> {
  var o = max(c, vec3(0.0));
  let view_dir = normalize(wp - g.eye.xyz);
  let sun_scat = pow(max(dot(view_dir, g.sun.xyz), 0.0), 5.0);
  // Mist pools in the low ground and thickens with distance.
  if (g.haze.w > 0.0) {
    var low = smoothstep(5.5, -0.5, wp.y);
    if (low > 0.0) {
      // Two sheets sliding over each other, so banks form, drift and tear.
      let banks = textureSampleLevel(t_noise, s_rep, wp.xz * 0.006 + vec2(g.eye.w * 0.006, g.eye.w * 0.0015), 0.0).g;
      let wisps = textureSampleLevel(t_noise, s_rep, wp.xz * vec2(0.013, 0.021) - vec2(g.eye.w * 0.009, 0.0), 0.0).g;
      low *= smoothstep(0.12, 0.7, banks * 0.65 + wisps * 0.45);
    }
    let far = smoothstep(65.0, 420.0, depth);
    let hz_col = srgb_to_hdr(g.haze.rgb) + g.sun_col.rgb * 0.025 * sun_scat;
    o = mix(o, hz_col, clamp(g.haze.w * (low * mix(0.22, 0.5, smoothstep(45.0, 160.0, depth)) + far * 0.55), 0.0, 0.78));
  }
  if (g.bank.z > 0.0) {
    o = fog_tongue(sea_fog(o, wp, view_dir), wp, view_dir);
  }
  let fog_k = smoothstep(g.fog.w, g.misc.x, depth);
  if (fog_k > 0.001) {
    let fog_col = srgb_to_hdr(g.fog.rgb) + g.sun_col.rgb * 0.035 * sun_scat;
    o = mix(o, fog_col, fog_k);
  }
  // A power cut at night takes the shine off everything but fire and lamps.
  // By day the ground stays as it is: it would only look like a cloud.
  let dusk = blackout(wp.xz) * p_dusk * g.fine.y;
  if (dusk > 0.0) {
    let hot = smoothstep(1.6, 5.0, max(o.r, max(o.g, o.b)));
    o *= mix(vec3(1.0), vec3(0.55, 0.6, 0.71), dusk * (1.0 - hot));
  }
  // Fog of war darkens and remembers without blacking the map out: ground
  // never scouted reads as a dim, cold relief map; ground scouted before
  // keeps its shapes and buildings, greyed and dimmed (what you remember,
  // not what is there now); only what is in sight has full colour.
  // fow_k is the raw grid value: 0 never seen, ~0.41 seen before, 1 in sight.
  let k = clamp(fow_k, 0.0, 1.0);
  p_seen = 1.0;
  if (k < 0.995) {
    let mem = smoothstep(0.02, 0.4, k);
    let vis = smoothstep(0.43, 0.97, k);
    // At night there is far less to dim, and a city's lights carry anyway.
    let night = g.fine.y;
    let grey = mix(vec3(lumi(o)), o, mix(mix(0.25, 0.6, night), mix(0.5, 0.7, night), mem)) * vec3(0.86, 0.93, 1.07);
    let left = mix(mix(0.21, 0.46, night), mix(0.47, 0.66, night), mem);
    o = mix(grey * left, o, vis);
    p_seen = mix(left, 1.0, vis);
  }
  return sensors(o, wp);
}

// What stands out in a sight picture: edges, and stones and stubble still warm.
var<private> p_edge: f32 = 0.0;
// How much of the false colour it takes: units keep their own paint.
var<private> p_false: f32 = 1.0;
fn stands_out(c: vec3<f32>) -> f32 {
  let y = lumi(c);
  return smoothstep(0.16, 0.75, fwidth(y) / max(y, 1e-3));
}

// Those that reach a place, a bit for each.
fn sensed_at(p: vec2<f32>) -> u32 {
  let c = (p - g.sense_at.xy) * g.sense_at.z;
  if (g.sensed.x + g.sensed.y < 0.5 || min(c.x, c.y) < 0.0 || max(c.x, c.y) >= 16.0) {
    return 0u;
  }
  let k = u32(c.y) * 16u + u32(c.x);
  return g.sense_in[k / 4u][k % 4u];
}

// Thermal cones and the turning beams of radars (sense.rs).
fn sensors(c: vec3<f32>, wp: vec3<f32>) -> vec3<f32> {
  var o = c;
  var k = 0.0;
  var rim = 0.0;
  var marks = 0.0;
  let px = max(fwidth_at(wp), 0.02);
  let near_by = sensed_at(wp.xz);
  for (var left = near_by & 0xffffffu; left != 0u; left &= left - 1u) {
    let i = firstTrailingBit(left);
    let a = g.cones[i];
    let d = wp.xz - a.xy;
    let l = length(d);
    if (l > a.z + 1.5 || l < 0.8) { continue; }
    let side = dot(d, g.ways[i].xy) / l;
    if (side < 0.85) { continue; }
    let out = l / a.z;
    k = max(k, smoothstep(0.878, 0.925, side) * smoothstep(1.0, 0.55, out) * smoothstep(0.8, 5.0, l) * a.w);
    // Its two edges, a hair wide whatever the zoom.
    let off = abs(acos(clamp(side, -1.0, 1.0)) - 0.476) * l / px;
    rim = max(rim, (1.0 - smoothstep(0.6, 1.8, off)) * smoothstep(1.0, 0.35, out) * smoothstep(1.0, 6.0, l) * a.w);
    // A few strokes of a compass on the far rim of whoever is selected.
    let own = smoothstep(0.36, 0.5, a.w) * g.sensed.z;
    if (own > 0.0 && l > a.z - 1.2 && l < a.z && side > 0.889) {
      let b = atan2(d.x, -d.y) * 3.8197186;
      marks = max(marks, (1.0 - smoothstep(0.5, 1.5, abs(fract(b + 0.5) - 0.5) * 0.2617994 * l / px)) * own);
    }
  }
  o = storm(o, wp, k);
  if (k > 0.0 || rim > 0.0) {
    // Heat and gathered light in one picture: the cold in teal, what stands out
    // in amber. For the night; by day there is next to nothing of it.
    let y = lumi(o);
    let seen = mix(vec3(0.10, 1.10, 1.24), vec3(1.72, 1.02, 0.16), p_edge) * (y * mix(1.05, 1.75, g.sensed.z) + 0.008 * g.sensed.z);
    o = mix(o, seen, k * mix(0.08, 0.76, g.sensed.z) * p_false);
    o += vec3(0.30, 0.92, 1.0) * rim * mix(0.012, 0.035, g.sensed.z);
  }
  o += vec3(0.62, 0.92, 1.0) * marks * 0.06;
  for (var left = near_by >> 24u; left != 0u; left &= left - 1u) {
    let i = firstTrailingBit(left);
    let b = g.beams[i];
    let d = wp.xz - b.xy;
    let l = length(d);
    if (l > b.z + 0.5) { continue; }
    let behind = fract((g.turns[i].x - atan2(d.x, d.y)) / 6.2831853);
    let beam = exp(-behind * 16.0) * 0.55 + (1.0 - smoothstep(0.0, 0.004, behind)) * 0.5;
    let edge = 1.0 - smoothstep(0.6, 1.8, abs(l - b.z) / max(fwidth_at(wp), 0.02));
    o += vec3(0.10, 0.62, 0.66) * (beam * smoothstep(1.0, 0.7, l / b.z) * 0.10 + edge * 0.08) * b.w * mix(0.3, 0.45, g.sensed.z);
  }
  return o;
}

// 1 for units, less for buildings: they stay clear of what is in the air.
var<private> p_stand: f32 = 0.0;
var<private> p_lift: f32 = 0.0;
// How far behind the head of the front, and before its tail, a place lies.
fn in_front(along: f32, torn: f32) -> f32 {
  let e = g.front.w;
  return smoothstep(0.0, e, g.front.y - along + torn) * smoothstep(0.0, e * 1.6, along - g.front.z + torn);
}

// Mist and fog lie on the low ground with a rolling top the sun picks out;
// hills and roofs stand up out of them.
fn mist(c: vec3<f32>, wp: vec3<f32>, way: vec2<f32>, clear: f32) -> vec3<f32> {
  let t = g.eye.w;
  let big = textureSampleLevel(t_noise, s_rep, wp.xz * 0.0047 + vec2(t * 0.0021, t * 0.0008), 0.0).g;
  let under = g.mist.x + (big - 0.47) * g.mist.y - wp.y + p_lift;
  if (under <= 0.0) { return c; }
  // Where the view goes in at the top of it.
  let p = wp.xz + way * under;
  let q = p * 0.0125 + vec2(t * 0.006, t * 0.0016);
  let puff = textureSampleLevel(t_noise, s_rep, q, 0.0).g;
  let fold = clamp((puff - textureSampleLevel(t_noise, s_rep, q + normalize(g.sun.xz + 1e-4) * 0.055, 0.0).g) * 3.4, -1.0, 1.0);
  let bank = smoothstep(0.2, 0.78, big * 0.5 + puff * 0.55);
  let run = min(under * sqrt(1.0 + dot(way, way)), 40.0);
  var k = (1.0 - exp(-run * g.mist.z * mix(0.3, 1.0, bank))) * smoothstep(0.0, 2.8, under) * (1.0 - 0.72 * clear);
  if (g.front.x > 2.5 && g.front.x < 3.5) {
    k *= max(in_front(dot(p, vec2(-0.872, -0.49)), (puff - 0.5) * 90.0), 0.0);
  }
  var col = srgb_to_hdr(g.haze.rgb) * (1.0 + 0.24 * fold) + g.sun_col.rgb * (0.022 + 0.05 * max(fold, 0.0));
  if (g.fine.z > 0.0) {
    // Lamps glow in it.
    let lamp = max(textureSampleLevel(t_drift, s_clamp, lamp_page(p), 0.0).rgb, vec3(0.0));
    col += lamp * (0.05 * max(g.fine.y, 0.75 * g.fine.z) * lamps_on(p));
  }
  // Moonlit it is grey and not blue, or sides could not be told by it.
  col = mix(col, vec3(lumi(col)) * vec3(0.8, 0.85, 0.94), 0.5 * g.fine.y);
  // White it dazzles: it takes light away, it does not give any.
  col *= p_seen * mix(0.7, 1.0, g.fine.y);
  return mix(c, col, min(k, mix(0.42, 0.14, p_stand)));
}

// What drives on the wind: sand, snow, thin fog, curtains of rain. Three sheets
// one over the other: streaks close over the ground, clouds that roll some eight
// metres up with the light on one side, thin veils above them. They go nearly as
// one and not fast, or it turns the stomach. The ground shows through everywhere. The head of a sandstorm stands
// as a wall and throws its shade ahead. A thermal sight looks through.
fn storm(c: vec3<f32>, wp: vec3<f32>, clear: f32) -> vec3<f32> {
  if (g.storm.w <= 0.0 && g.mist.z <= 0.0) { return c; }
  let to = g.eye.xyz - wp;
  let way = to.xz / max(to.y, 1.0);
  var o = c;
  if (g.mist.z > 0.0) {
    o = mist(o, wp, way, clear);
  }
  if (g.storm.w <= 0.0) { return o; }
  let kind = i32(g.front.x);
  let e = g.front.w;
  let head = g.front.y;
  let tail = g.front.z;
  let t = g.eye.w * g.sensed.w;
  // Along the wind and across it.
  let turn = mat2x2<f32>(-0.872, 0.49, -0.49, -0.872);
  let here = turn * wp.xz;
  let lean = turn * way;
  let bed = max(relief_h(wp.xz), 0.0) - wp.y;
  let show = (1.0 - 0.72 * clear) * mix(1.0, 0.16, p_stand);
  let lit = g.sun_col.rgb * max(g.sun.y, 0.0) * 0.34 + g.hemi_sky.rgb * 0.42;
  // Sand and snow in the air are pale, but the night stays night.
  let col = g.storm.rgb * lit * select(1.0, mix(1.0, 0.4, g.fine.y), kind < 3) * p_seen;

  // The clouds in the middle.
  let up = bed + 8.0;
  let m = here + lean * max(up, 0.0);
  var size = vec2(0.0084, 0.0142);
  if (kind == 2) { size = vec2(0.0056, 0.0165); }
  if (kind == 3) { size = vec2(0.0080, 0.0095); }
  if (kind == 4) { size = vec2(0.0048, 0.0040); }
  let uv = (m - vec2(t * 15.0, 0.0)) * size;
  let sun = normalize(turn * g.sun.xz + vec2(1e-4, 0.0));
  let n1 = textureSampleLevel(t_noise, s_rep, uv, 0.0).g;
  let n2 = textureSampleLevel(t_noise, s_rep, uv * 3.1 - vec2(t * 0.02, 0.0), 0.0).r;
  let n = n1 * 0.64 + n2 * 0.36;
  let fold = clamp((n1 - textureSampleLevel(t_noise, s_rep, uv + sun * 0.05, 0.0).g) * 4.0 + (n2 - 0.5) * 1.0, -1.0, 1.0);
  let gap = mix(0.3, 1.0, smoothstep(0.3, 0.64, textureSampleLevel(t_noise, s_rep, (m - vec2(t * 13.0, 0.0)) * 0.0024 + 0.37, 0.0).a));
  let torn = (n - 0.5) * 46.0;
  let lead = head - m.x + torn;
  let inside = smoothstep(0.0, e, lead) * smoothstep(0.0, e * 2.6, m.x - tail + torn * 1.4);
  let wall = select(select(0.0, 0.4, kind == 2), 1.0, kind == 1) * smoothstep(0.0, 7.0, lead) * exp(-max(lead - 14.0, 0.0) / 26.0) * step(tail, m.x);
  let am = clamp(0.95 * g.storm.w * mix(select(0.3, 0.0, kind > 2), 1.0, smoothstep(select(0.34, 0.28, kind > 2), select(0.68, 0.74, kind > 2), n)) * gap * inside + 0.8 * wall * smoothstep(0.10, 0.36, n), 0.0, 0.8) * show * smoothstep(0.0, 3.0, up);
  let lm = (select(1.0, 1.16, kind == 1) + 0.3 * fold) * (1.0 - 0.34 * wall * smoothstep(16.0, 0.0, lead) + 0.10 * wall);

  // Streaks close over the ground.
  var al = 0.0;
  if (kind < 3 && p_stand < 0.9) {
    let l = here + lean * max(bed + 1.0, 0.0);
    let un = textureSampleLevel(t_noise, s_rep, (l - vec2(t * 17.0, 0.0)) * vec2(0.0042, 0.031) + 0.13, 0.0).g;
    al = smoothstep(0.0, e, head - 6.0 - l.x + torn) * smoothstep(0.0, e * 2.0, l.x - tail + torn) * g.storm.w * 0.4 * smoothstep(0.42, 0.76, un) * show * (1.0 - p_stand) * step(-1.0, bed);
  }
  // Thin veils high up.
  var ah = 0.0;
  if (kind < 4 && bed > -14.0) {
    let h = here + lean * (bed + 14.0);
    let hn = textureSampleLevel(t_noise, s_rep, (h - vec2(t * 17.0, 0.0)) * vec2(0.0046, 0.0088) + 0.71, 0.0).g;
    ah = smoothstep(0.0, e * 1.5, head - 14.0 - h.x + torn) * smoothstep(0.0, e * 3.0, h.x - tail) * g.storm.w * 0.24 * smoothstep(0.40, 0.78, hn) * show;
  }
  // Their shade, and that of the wall on what lies before it.
  let ahead = select(0.0, 1.0, kind == 1) * exp(-max(here.x - head, 0.0) / 13.0) * smoothstep(-40.0, 0.0, head - here.x) * (1.0 - inside);
  o *= 1.0 - (0.22 * am + 0.13 * ah + 0.32 * ahead) * (1.0 - p_stand) * select(1.0, 0.4, kind > 2);
  let low = select(vec3(0.9, 0.93, 1.0), vec3(0.80, 0.70, 0.60), kind == 1);
  o = mix(o, col * low, al);
  o = mix(o, col * lm * select(vec3(1.0), vec3(0.98, 0.95, 0.90), kind == 1), am);
  return mix(o, col, ah);
}

// Metres to a pixel here.
fn fwidth_at(wp: vec3<f32>) -> f32 {
  return distance(wp, g.eye.xyz) * 0.61 / max(g.light_n.z, 1.0);
}

fn fow_at(xz: vec2<f32>) -> f32 {
  let uv = clamp(xz * g.misc.y + 0.5, vec2(0.0), vec2(1.0));
  return textureSampleLevel(t_fow, s_clamp, uv, 0.0).r;
}

/* ---------- models ---------- */

struct VRaw {
  @location(0) pos: vec4<f32>,
  @location(1) col: vec4<f32>,
  @location(2) uv: vec2<f32>,
  @location(3) bits: vec2<u32>,
  @location(6) m0: vec4<f32>,
  @location(7) m1: vec4<f32>,
  @location(8) m2: vec4<f32>,
  @location(9) m3: vec4<f32>,
  @location(10) team: vec4<f32>,
  @location(11) pa: vec4<f32>,
  @location(12) pb: vec4<f32>,
  @location(13) pc: vec4<f32>,
  @location(14) tint: vec4<f32>,
  @location(15) dust: vec4<f32>,
};
struct VIn {
  pos: vec3<f32>,
  nrm: vec4<f32>,
  col: vec4<f32>,
  mat: vec4<f32>,
  uv: vec2<f32>,
  kind: vec4<u32>,
  m0: vec4<f32>,
  m1: vec4<f32>,
  m2: vec4<f32>,
  m3: vec4<f32>,
  team: vec4<f32>,
  pa: vec4<f32>,
  pb: vec4<f32>,
  pc: vec4<f32>,
  tint: vec4<f32>,
  dust: vec4<f32>,
};
// Undo `Packed` in assets3d.rs.
const CAMO: array<f32, 8> = array<f32, 8>(0.0, 0.2509804, 0.3764706, 0.5019608, 0.6980392, 0.8509804, 0.9254902, 1.0);
fn open(r: VRaw) -> VIn {
  var v: VIn;
  let a = r.bits.x;
  let b = r.bits.y;
  v.pos = r.pos.xyz * (r.pos.w * 512.0);
  let bones = living(r.tint.w);
  var e = vec2(f32(extractBits(i32(a), 0u, 10u)), f32(extractBits(i32(a), 10u, 10u))) / 511.0;
  e = select(e, vec2(f32(extractBits(i32(b), 0u, 8u)), f32(extractBits(i32(b), 8u, 8u))) / 127.0, bones);
  var n = vec3(e, 1.0 - abs(e.x) - abs(e.y));
  let t = max(-n.z, 0.0);
  n = vec3(n.xy - select(vec2(-t), vec2(t), n.xy >= vec2(0.0)), n.z);
  v.nrm = vec4(normalize(n), f32(extractBits(b, 21u, 6u)) / 127.0);
  v.col = r.col;
  var camo = CAMO;
  v.mat = vec4(f32(extractBits(a, 28u, 1u)), camo[a >> 29u], f32(b >> 27u) / 31.0, f32(extractBits(a, 20u, 8u)) / 255.0);
  v.uv = r.uv;
  v.kind = vec4(extractBits(b, 0u, 5u), extractBits(b, 5u, 1u), extractBits(b, 6u, 7u), extractBits(b, 13u, 8u));
  if (bones) {
    let k = extractBits(b, 16u, 9u);
    v.mat = unpack4x8unorm(a);
    v.kind = vec4(k % 5u, k / 40u, b >> 25u, (1u << (k / 5u % 8u)) >> 1u);
  }
  v.m0 = r.m0;
  v.m1 = r.m1;
  v.m2 = r.m2;
  v.m3 = r.m3;
  v.team = r.team;
  v.pa = r.pa;
  v.pb = r.pb;
  v.pc = r.pc;
  v.tint = r.tint;
  v.dust = r.dust;
  return v;
}
struct MV {
  @builtin(position) p: vec4<f32>,
  @location(0) w: vec4<f32>,
  @location(1) n: vec3<f32>,
  @location(2) obj: vec3<f32>,
  @location(3) col: vec4<f32>,
  @location(4) mat: vec4<f32>,
  @location(5) uv: vec2<f32>,
  @location(6) @interpolate(flat) kind: u32,
  @location(7) team: vec4<f32>,
  @location(8) pa: vec4<f32>,
  @location(9) pb: vec4<f32>,
  @location(10) pc: vec4<f32>,
  @location(11) tint: vec4<f32>,
  @location(12) dust: vec4<f32>,
  @location(13) on: vec3<f32>,
  @location(14) tx: vec3<f32>,
  @location(15) tz: vec4<f32>, // w: how far it moved since the last frame, 0..1
};

// Flags: shift along the cloth's front normal and the slope of the ripple there.
// Roughness carries the width, and which side of the cloth this is.
fn flutter(v: VIn, m: mat4x4<f32>) -> vec3<f32> {
  if (v.kind.x != 1u || v.uv.x < 0.5 || v.uv.y > select(0.08, 0.25, v.uv.x > 0.75) || v.mat.z > 0.05) {
    return vec3(0.0);
  }
  let back = v.col.a >= 0.745;
  let w = (v.col.a - select(0.5, 0.75, back)) * 9.0;
  let t = fract(v.uv.x * 8.0);
  let ph = m[3].x * 0.7 + m[3].z * 0.9;
  let a = 6.0 * t - g.eye.w * (3.6 + 1.6 / (w + 0.3)) + ph;
  let b = 10.0 * t - g.eye.w * 7.9 + ph * 1.7;
  let q = sin(a) + 0.35 * sin(b);
  return vec3(w * 0.07 * t * q, 0.07 * (q + t * (6.0 * cos(a) + 3.5 * cos(b))), select(1.0, -1.0, back));
}
// What was captured flies its new owner's flag: every national flag has its own
// cell of the sheet, and which one to show rides on the build cut height.
fn ensign(v: VIn) -> vec2<f32> {
  let n = floor(max(v.team.w - 1e4, 0.0) / 2000.0);
  if (n < 0.5 || v.kind.x != 1u || v.uv.x < 0.75 || v.uv.y > 0.25) {
    return v.uv;
  }
  let j = u32(n) - 1u;
  let own = vec2(step(0.875, v.uv.x), floor((0.25 - v.uv.y) * 16.0));
  return v.uv + (vec2(f32(j & 1u), f32(j >> 1u)) - own) * vec2(0.125, -0.0625);
}
fn swayed(v: VIn, m: mat4x4<f32>) -> vec3<f32> {
  var pos = v.pos;
  let fl = flutter(v, m);
  pos += v.nrm.xyz * (fl.x * fl.z);
  if (v.tint.w > 0.5 && v.tint.w < 1.5) {
    let sw = v.mat.w * (sin(g.eye.w * 1.7 + pos.x * 3.0 + m[3].x * 0.7) + sin(g.eye.w * 2.3 + m[3].z * 0.9) * 0.6);
    pos.x += sw * 0.12;
    pos.z += sw * 0.08;
  }
  return pos;
}

// A building going up (mode 3.25, scaffold.rs): how far this corner stands
// over the height reached so far. What is still to come lies flat on the
// deck there, so it is closed from every side without a cut to look into.
fn unbuilt(v: VIn, y: f32) -> f32 {
  return select(0.0, max(y - v.team.w, 0.0), going_up(v.tint.w));
}
fn going_up(mode: f32) -> bool {
  return mode > 3.1 && mode < 3.4;
}

// A building brought down (mode 3.42 and on, rubble.rs) is drawn once for each
// piece it breaks into. What belongs to the others lies flat in the crack, so
// every piece is closed; w: it does. team.w: how far down, 0..1 (below 0 it
// still stands), pc.w: the height of it.
// How badly a building is hurt, 0 to 1 in steps of a fifteenth, comes on top
// of its share of dust (`worn` in world.rs).
fn wounds(dusty: f32) -> f32 {
  return floor(dusty) / 15.0;
}
fn coming_down(mode: f32) -> bool {
  return mode > 3.41 && mode < 3.5;
}
fn torn(v: VIn, pos: vec3<f32>) -> vec4<f32> {
  if (!coming_down(v.tint.w)) {
    return vec4(pos, 0.0);
  }
  let k = i32(round((v.tint.w - 3.42) * 200.0));
  let h = v.pc.w;
  // Of one still going up only what was there.
  let was = vec3(pos.x, min(pos.y, h), pos.z);
  var q = was;
  if (k < 12) {
    if (k > 3) {
      let y = h * 0.42 + 0.9 * sin(q.x * 0.8 + h) + 0.6 * sin(q.z * 1.1);
      // What is wider up there lies inside the walls below, each floor a hair over the last.
      let over = max(q.y - y, 0.0);
      q = select(vec3(q.xz * (1.0 - 0.15 * min(over * 0.3, 1.0)), min(q.y, y + over * 0.004)).xzy, vec3(q.x, max(q.y, y), q.z), k > 7);
    }
    if (k < 8) {
      let z = 0.55 * sin(q.y * 1.2 + h) + 0.25 * sin(q.y * 3.1);
      q.z = select(min(q.z, z), max(q.z, z), (k & 2) != 0);
    }
    let x = 0.55 * sin(q.y * 1.05 + h * 1.7) + 0.25 * sin(q.y * 2.7 + q.z * 0.8);
    q.x = select(min(q.x, x), max(q.x, x), (k & 1) != 0);
  }
  return vec4(q, select(0.0, 1.0, distance(q, was) > 0.002));
}
// Walls and roof buckle as they go, and the floors close up.
fn buckled(v: VIn, q: vec3<f32>) -> vec3<f32> {
  if (!coming_down(v.tint.w)) {
    return q;
  }
  let k = 0.5 * max(v.team.w, 0.0);
  return vec3(q.x, q.y * (1.0 - 1.2 * k * k), q.z) + k * vec3(sin(q.y * 1.7 + q.z * 0.9), sin(q.x * 0.8 + q.z * 1.1 + 1.0), sin(q.y * 1.5 + q.x * 1.0 + 2.0));
}

@vertex fn vs_model(raw: VRaw) -> MV {
  let v = open(raw);
  if (living(v.tint.w)) {
    return vs_living(v);
  }
  let m = mat4x4<f32>(vec4(v.m0.xyz, 0.0), v.m1, v.m2, v.m3);
  let part = torn(v, swayed(v, m));
  var wp = m * vec4(buckled(v, part.xyz), 1.0);
  let over = unbuilt(v, wp.y);
  wp.y -= over;
  var o: MV;
  o.p = g.vp * wp;
  // Marks lie on their panel, never in it.
  o.p.z -= select(0.0, 0.000006 * o.p.w, v.kind.x == MARK);
  o.w = vec4(wp.xyz, o.p.w);
  let fl = flutter(v, m);
  let front = v.nrm.xyz * fl.z;
  let rn = select(v.nrm.xyz, (front - cross(vec3(0.0, 1.0, 0.0), front) * fl.y) * fl.z, fl.z != 0.0);
  o.n = normalize((m * vec4(rn, 0.0)).xyz);
  // Stretched along one side only (a wide bridge): its textures are not.
  let up = max(length(m[1].xyz), 1e-4);
  let shape = select(v.pos, part.xyz, coming_down(v.tint.w));
  o.obj = shape * vec3(length(m[0].xyz) / up, 1.0, length(m[2].xyz) / up) - vec3(0.0, over / up, 0.0);
  o.on = v.nrm.xyz;
  o.tx = normalize(m[0].xyz);
  o.tz = vec4(normalize(m[2].xyz), max(select(v.m0.w, 1.0, v.tint.w > 4.5), select(0.0, 0.6, fl.z != 0.0)));
  o.col = v.col;
  o.mat = v.mat;
  o.uv = ensign(v);
  // Its panel (wear.rs), then two random numbers of six bits: the thing's own,
  // from its place or its number, and this panel's.
  // What moves brings its own along in its mode: a unit (below zero one the
  // enemy cannot see, with how far that has gone behind the point), the traffic of a city
  // (2.6 to 2.9), a player's building (3.001 to 3.019), one coming down (rubble.rs).
  let piece = (v.tint.w - 3.42) * 200.0;
  var own = select(h31(vec3(floor(m[3].x * 2.0), 5.0, floor(m[3].z * 2.0))), select(v.tint.w * 2.5, floor(-1.0 - v.tint.w) / 62.0, v.tint.w < 0.0), v.tint.w < 0.5);
  own = select(own, (v.tint.w - 2.6) / 0.3, v.tint.w > 2.5 && v.tint.w < 2.95);
  own = select(own, (v.tint.w - 3.001) / 0.018, v.tint.w > 3.0005 && v.tint.w < 3.02);
  own = clamp(select(own, (piece - round(piece)) * 2.5, coming_down(v.tint.w)), 0.0, 1.0);
  let odd = fract(v.nrm.w * 1.984375 + own * 5.31);
  o.kind = v.kind.x | (v.kind.z << 5u) | (v.kind.w << 12u) | (u32(own * 63.9) << 20u) | (u32(odd * 63.9) << 26u);
  o.team = v.team;
  o.pa = v.pa;
  o.pb = v.pb;
  o.pc = vec4(v.pc.xyz, select(v.pc.w, part.w, coming_down(v.tint.w)));
  o.tint = v.tint;
  o.dust = v.dust;
  return o;
}

// The concrete photo is the last sheet of t_sa.
fn tri3(tp: vec3<f32>, bw: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>) -> vec3<f32> {
  let l = i32(textureNumLayers(t_sa)) - 1;
  var c = vec3(0.0);
  if (bw.x > LOST) {
    c += textureSampleGrad(t_sa, s_rep, tp.zy, l, dx.zy, dy.zy).rgb * bw.x;
  }
  if (bw.y > LOST) {
    c += textureSampleGrad(t_sa, s_rep, tp.xz, l, dx.xz, dy.xz).rgb * bw.y;
  }
  if (bw.z > LOST) {
    c += textureSampleGrad(t_sa, s_rep, tp.xy, l, dx.xy, dy.xy).rgb * bw.z;
  }
  return c;
}
// Most faces look along one axis: a photo laid on from another side with less
// weight than this is not read.
const LOST: f32 = 0.004;

// Each side's paint, by the tens of a.w: 0 plain sand, 1 digital, 2 black
// stripes, 3 big three-tone, 4 small blotches, 5 mismatched panels.
fn camo_at(o: vec3<f32>, a: vec4<f32>, b: vec3<f32>, c: vec3<f32>) -> vec3<f32> {
  let pat = floor(a.w / 10.0);
  let k = a.w - pat * 10.0;
  if (pat < 0.5) {
    return mix(a.rgb, mix(b, c, smoothstep(0.55, 0.7, fb3(o * k * 1.6 + 31.0))), 0.5 * smoothstep(0.42, 0.6, fb3(o * k + 11.0)));
  }
  if (pat < 1.5) {
    let q = floor(o * 13.0 + 0.013) / 13.0;
    let m = mix(a.rgb, b, step(0.505, fb3(q * k * 4.7 + 7.0)));
    return mix(m, c, step(0.575, fb3(q * k * 5.1 + 67.0)));
  }
  if (pat < 2.5) {
    let w = fb3(o * 0.5 + 5.0) * 3.2;
    return mix(a.rgb, b, smoothstep(0.12, 0.2, sin(o.z * 1.55 + o.x * 0.75 + o.y * 0.9 + w * 2.0)));
  }
  if (pat < 3.5) {
    let m = mix(a.rgb, c, smoothstep(0.55, 0.565, fb3(o * vec3(1.1, 1.4, 0.75) * k + 77.0)));
    return mix(m, b, smoothstep(0.56, 0.575, fb3(o * vec3(1.3, 1.5, 0.8) * k + 80.0)));
  }
  if (pat < 4.5) {
    let m = mix(a.rgb, b, smoothstep(0.47, 0.5, fb3(o * k * 1.3 + 11.0)));
    return mix(m, c, smoothstep(0.57, 0.6, fb3(o * k * 2.4 + 31.0)));
  }
  let h = h31(floor(o * vec3(1.1, 1.7, 0.8) + 0.31) + 3.0);
  let m = select(select(c, b, h < 0.72), a.rgb, h < 0.45);
  return mix(m, b, 0.75 * smoothstep(0.55, 0.72, fb3(o * 2.6 + 9.0)));
}

// Parade launchers, marked by a camouflage mask of one half: big flowing
// patches of green, charcoal and sand mixed from the side's own three paints.
fn flow_at(o: vec3<f32>, a: vec3<f32>, b: vec3<f32>, c: vec3<f32>) -> vec3<f32> {
  let sand = smoothstep(0.535, 0.545, fb3(o * vec3(1.5, 1.7, 1.3) + 21.0));
  let dark = smoothstep(0.55, 0.56, fb3(o * vec3(1.4, 1.6, 1.2) + 58.0));
  return mix(mix(a * vec3(1.05, 1.5, 1.2), c * vec3(1.8, 2.6, 3.0), sand), b * vec3(1.2, 0.8, 1.4), dark);
}

// The one tile of the leaf sheet in true colours: a bough laden with snow.
fn snow_tile(uv: vec2<f32>) -> bool {
  return uv.x > 0.75 && uv.y > 0.5 && uv.y < 0.75;
}

// Trees, bushes and stems. The models carry the shade inside their crowns in
// their vertex colours, and normals that swell with the crown, not the card.
fn foliage(i: MV) -> vec4<f32> {
  let suv = vec2(i.uv.x, 1.0 - i.uv.y);
  let duvx = dpdx(suv) * g.fine.x;
  let duvy = dpdy(suv) * g.fine.x;
  let card = (i.kind & 31u) == 2u;
  let snowy = card && snow_tile(suv);
  var albedo = srgb_dec(i.col.rgb);
  var alpha = 1.0;
  if (card) {
    let lf = textureSampleGrad(t_leaf, s_clamp, suv, duvx, duvy);
    let cov = clamp((lf.a - 0.38) / max(fwidth(lf.a), 0.001) + 0.5, 0.0, 1.0);
    if (cov < select(0.04, 0.35, g.heat_n.w > -1000.0)) {
      discard;
    }
    alpha = select(cov, 1.0, g.heat_n.w > -1000.0);
    albedo = albedo * lf.rgb * select(1.75, 1.0, snowy);
  }
  if ((i.obj.y > i.team.w) || (g.heat_n.w > -1000.0 && i.w.y < g.heat_n.w)) {
    discard;
  }
  let leafy = card || i.mat.w > 0.01;
  let tuft = i.dust.w > 2.5;
  if (leafy && !snowy) {
    if (i.dust.w > 1.5) {
      albedo = albedo * i.dust.rgb;
      // From high up a tuft is a stir in the grass, not an outline on it.
      albedo = mix(albedo, i.dust.rgb * vec3(0.15, 0.2, 0.034), select(0.0, 0.75 * smoothstep(45.0, 130.0, i.w.w), tuft));
    } else {
      albedo = mix(albedo, i.dust.rgb * (lumi(albedo) / max(lumi(i.dust.rgb), 0.01)), i.dust.w);
    }
  } else if (!leafy) {
    albedo = albedo * (0.7 + 0.55 * vn3(vec3(i.obj.x * 16.0, i.obj.y * 1.6, i.obj.z * 16.0)));
  }
  let l = g.sun.xyz;
  let n = select(normalize(i.n), vec3(0.0, 1.0, 0.0), tuft);
  albedo = albedo * i.tint.rgb;
  var rough = 0.82;
  if (g.air.x + g.air.z > 0.0) {
    // Only the outside of a crown gets rain and snow; leaves shine with the one
    // and disappear under the other.
    let sky = under_sky(i.w.xyz + vec3(0.0, select(0.5, 0.2, tuft), 0.0), 0.35);
    let w = still_wet(0.3) * mix(0.35, 1.0, sky);
    albedo *= 1.0 - select(0.42, 0.26, leafy) * w;
    rough = mix(rough, 0.36, w);
    let bough = clamp(0.35 + 0.9 * n.y, 0.0, 1.0) * mix(0.1, 1.0, sky) * select(0.6, 1.0, leafy);
    albedo = mix(albedo, snow_white() * 0.96, 0.92 * smoothstep(0.12, 0.5, g.air.z * bough));
  }
  albedo = dusk(albedo);
  let v = normalize(g.eye.xyz - i.w.xyz);
  // Its own blades don't shade it black.
  let open = sunlit(i.w.xyz + select(vec3(0.0), l * 1.3, tuft), n, i.p.xy);
  p_shade = 1.0 - open;
  let lamps = point_lights(i.w.xyz, n, v, albedo, rough, 0.0);
  let sh = by_lamp(open, lamps, albedo);
  // Leaves let light through, so a crown never closes up completely.
  p_open = mix(p_open, 1.0, 0.55);
  var c = shade(albedo, n, v, rough, 0.0, 0.66, sh);
  // Light through the leaves: yellower, and strongest looking into the sun.
  if (leafy) {
    let thru = 0.34 * max(0.35 - dot(n, l), 0.0) + 0.5 * pow(max(dot(v, -l), 0.0), 4.0);
    c += albedo * vec3(1.25, 1.12, 0.55) * g.sun_col.rgb * (thru * sh / PI);
  }
  c += lamps;
  return vec4(finish(min(c, vec3(24.0)), i.w.w, fow_at(i.w.xz), i.w.xyz), alpha);
}

// Which of the four samples a leaf edge covers, turned from pixel to pixel.
fn covered(a: f32, p: vec4<f32>) -> u32 {
  let n = u32(clamp(a, 0.0, 1.0) * 4.0 + 0.5);
  if (n > 3u) {
    return 15u;
  }
  let r = (u32(p.x) + 2u * u32(p.y)) & 3u;
  let b = (1u << n) - 1u;
  return ((b << r) | (b >> (4u - r))) & 15u;
}
struct ModelOut {
  @location(0) c: vec4<f32>, // a: 1 still .. 0 moving, for the upscaler
  @builtin(sample_mask) cover: u32,
};

// Sun down in a trench. The shadow map knows nothing of the slot cut in the
// ground, so the light is followed up to where it comes in.
fn pit_sun(wp: vec3<f32>, frag_xy: vec2<f32>) -> f32 {
  let up = wp.xz + g.sun.xz * (max(relief_h(wp.xz) - wp.y, 0.0) / max(g.sun.y, 0.3));
  let d = dig_at(up);
  let sh = shadow(vec3(up.x, relief_h(up) + 0.1, up.y), vec3(0.0, 1.0, 0.0), frag_xy);
  p_open = clamp(1.0 + 0.4 * (wp.y - relief_h(wp.xz)), 0.72, 1.0);
  return sh * smoothstep(-0.12, 0.16, d.z - d.x);
}

// Work still wet on a building going up: bare concrete that takes its paint
// a storey further down, a pale kerb along the edge, a boarded deck on top.
fn fresh(i: MV, deck: bool, wr: f32) -> vec4<f32> {
  let under = max(i.team.w - i.w.y, 0.0);
  let q = vec2(dot(i.w.xyz, normalize(i.tx)), dot(i.w.xyz, normalize(i.tz.xyz)));
  // Not begun, it is a bed of dug earth, not a bright slab in the grass.
  let raw = smoothstep(3.24, 3.14, i.tint.w);
  var c = mix(vec3(0.36, 0.345, 0.315), vec3(0.15, 0.118, 0.085), raw) * (0.86 + 0.28 * wr);
  if (deck) {
    // Panels, their joints fading out before they get finer than a pixel.
    let w = max(length(fwidth(q)), 1e-4);
    let d = (0.5 - abs(fract(q / 1.5) - 0.5)) * 1.5;
    let joint = 1.0 - smoothstep(0.02, 0.06 + w, min(d.x, d.y));
    c = mix(vec3(0.31, 0.293, 0.262), vec3(0.135, 0.105, 0.075), raw) * (0.86 + 0.28 * wr) * (1.0 - 0.4 * joint * smoothstep(0.5, 0.12, w) * (1.0 - raw));
    return vec4(c, 1.0);
  }
  let px = length(vec2(dpdx(i.w.y), dpdy(i.w.y)));
  // Each pour leaves its line.
  let pour = (0.5 - abs(fract(i.w.y / 0.6) - 0.5)) * 0.6;
  c *= 1.0 - 0.22 * (1.0 - smoothstep(0.02, 0.06 + px, pour)) * smoothstep(0.3, 0.08, px);
  // Along the walls only: a slab just poured lies all within a kerb's height.
  let kerb = (1.0 - smoothstep(0.1, 0.18 + px, under)) * (1.0 - smoothstep(0.4, 0.8, abs(normalize(i.n).y)));
  c = mix(c, vec3(0.66, 0.63, 0.57), kerb);
  return vec4(c, 1.0 - smoothstep(0.35, 1.2, under));
}

// Metres in from the edge of the slab a building is set on, its corners
// rounded; far inside where there is none.
fn rim_of(i: MV) -> f32 {
  if (i.pc.w < 0.5 || coming_down(i.tint.w)) {
    return 9.0;
  }
  let hx = floor(i.pc.w / 2048.0);
  let q = vec2(hx, floor(i.pc.w - hx * 2048.0)) / 32.0 - abs(i.obj.xz);
  return min(min(q.x, q.y), 2.0 - length(max(2.0 - q, vec2(0.0))));
}

/* ---------- wear ---------- */
const MARK: u32 = 23u;
// Boulders (boulders.rs), and old paint on steel (marks.rs).
const STONE: u32 = 24u;
const WORN: u32 = 25u;
// A panel's side from its seven bits (`length` in wear.rs), metres; 0 unknown.
fn side_of(k: u32) -> f32 {
  return select(0.1 * exp2((f32(k) - 1.0) / 16.0), 0.0, k == 0u);
}

// What is painted or set on a panel (wear.rs): 1 a number, 2 a fan going round,
// 3 a patch with the number left out of it, from 4 on stains.
fn mark(uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, what: u32, own: f32, c: vec3<f32>) -> vec4<f32> {
  if (what == 2u) {
    let q = uv * 2.0 - 1.0;
    let r = length(q);
    let a = atan2(q.y, q.x) + g.eye.w * (5.0 + 4.0 * own) + r * 0.5;
    let blade = smoothstep(0.25, 0.45, abs(fract(a * 0.7957747) - 0.5) * 2.0);
    let on = max(blade * (1.0 - smoothstep(0.8, 0.86, r)), 1.0 - smoothstep(0.2, 0.26, r));
    return vec4(mix(vec3(0.012), c, on), 1.0 - smoothstep(0.93, 0.98, r));
  }
  var at = clamp(uv, vec2(0.01), vec2(0.99));
  var k = vec2(0.25);
  var cell = 8u + what;
  let field = what == 3u;
  if (what < 4u) {
    let n = 11u + u32(own * 64.0);
    let q = select(uv, clamp((uv - vec2(0.275, 0.17)) / vec2(0.45, 0.66), vec2(0.0), vec2(1.0)), field);
    let two = min(q.x * 2.0, 1.9999);
    cell = select(n / 10u, n % 10u, two >= 1.0);
    at = vec2(0.14 + 0.72 * fract(two), q.y);
    k = vec2(0.36, 0.25) / select(vec2(1.0), vec2(0.45, 0.66), field);
  }
  let a = textureSampleGrad(t_sa, s_clamp, (vec2(f32(cell % 4u), f32(cell / 4u)) + at) * 0.25, i32(textureNumLayers(t_sa)) - 2, dx * k, dy * k).a;
  return vec4(c, select(a, 1.0 - a, field));
}

// Walls and roofs share the ground's palette: nothing white, nothing loud but
// the owner's trim, and here and there a sheet or slab that was replaced.
fn aged(c0: vec3<f32>, soil: vec3<f32>, side: f32, dirt: vec4<f32>, panel: vec2<f32>, at: vec2<f32>, px: f32, own: f32, odd: f32, level: bool) -> vec3<f32> {
  var c = c0;
  if (min(panel.x, panel.y) > 0.9 && side < 0.5) {
    let n = max(round(panel / vec2(1.5, 1.7)), vec2(1.0));
    let q = at / panel * n;
    let r = h31(vec3(floor(q), odd * 64.0 + own * 9.0));
    if (r > 0.86) {
      let e = (0.5 - abs(fract(q) - 0.5)) * panel / n;
      let edge = min(e.x, e.y);
      let hue = select(select(vec3(0.72, 0.74, 0.76), vec3(1.25, 1.22, 1.15), r > 0.92), vec3(1.1, 0.72, 0.52), r > 0.965);
      c = mix(c, c * hue, smoothstep(0.0, px + 0.01, edge));
      c *= 1.0 - 0.35 * (1.0 - smoothstep(0.02, 0.04 + px, edge)) * smoothstep(0.0, px + 0.01, edge);
    }
  }
  // Some have stood longer than others.
  c *= 1.0 - 0.18 * own * (1.0 - side);
  let l = lumi(c);
  let strong = max(max(c.r, max(c.g, c.b)) - min(c.r, min(c.g, c.b)), 0.0) / max(max(c.r, max(c.g, c.b)), 0.01);
  let free = 1.0 - side;
  c = mix(c, l * soil / max(lumi(soil), 0.01), free * (0.3 + 0.45 * smoothstep(0.35, 0.8, strong)));
  // Dust on what lies level, bleached patches where the sun gets to it.
  c = mix(c, soil * 0.75, free * f32(level) * 0.4 * smoothstep(0.45, 0.85, dirt.a));
  let top = select(0.15, 0.22, g.misc.w > 0.5);
  let lb = lumi(c);
  return c * min(1.0, (0.22 + top * (1.0 - exp(-max(lb - 0.22, 0.0) / top))) / max(lb, 0.22));
}

@fragment fn fs_model(v0: MV) -> ModelOut {
  var i = v0;
  i.kind = v0.kind & 31u;
  // How far it has shaken off its snow rides on top of how far it moved.
  let shed = floor((v0.tz.w + 0.01) * 0.5) / 15.0;
  i.tz.w = v0.tz.w - 30.0 * shed;
  let mode = i.tint.w;
  if (living(mode)) {
    return hide(i);
  }
  let fol = mode > 0.5 && mode < 1.5;
  if (fol) {
    let leaf = foliage(i);
    return ModelOut(vec4(leaf.rgb, 1.0), covered(leaf.a, i.p));
  }
  let is_snow = g.cover.x > 0.5 && g.cover.x < 1.5;
  // A little sharper than the pixels ask for: the upscaler settles it.
  let dox = dpdx(i.obj) * g.fine.x * 0.7;
  let doy = dpdy(i.obj) * g.fine.x * 0.7;
  let wdx = dpdx(i.w.xyz);
  let wdy = dpdy(i.w.xyz);
  let face = cross(wdx, wdy);
  let suv = vec2(i.uv.x, 1.0 - i.uv.y);
  let duvx = dpdx(suv) * g.fine.x;
  let duvy = dpdy(suv) * g.fine.x;
  let site = going_up(mode);
  let down = coming_down(mode);
  // Where on its panel this is (wear.rs), metres along it and down from its
  // top edge; a round wall knows only its height, small things neither.
  let own = f32((v0.kind >> 20u) & 63u) / 64.0;
  let odd = f32(v0.kind >> 26u) / 64.0;
  let panel = vec2(side_of((v0.kind >> 5u) & 127u), side_of((v0.kind >> 12u) & 127u)) * f32(i.kind != MARK);
  let onp = suv * panel;
  let px = length(vec2(length(dox), length(doy)));
  let unit = mode < 0.5;
  if (i.obj.y > i.team.w && !site && !down) {
    discard;
  }
  // The face of the crack. Only a tower fills it: what of a low building
  // lies there is mostly the outline of its other wings.
  let open = down && i.pc.w > 0.99;
  // Nor is a tower's upper half closed below, where its foot was wider.
  if (open && (mode < 3.4375 || mode > 3.4575 && abs(face.y) > 0.6 * length(face))) {
    discard;
  }
  let heap = mode > 3.02 && mode < 3.08;
  // A bank thrown up round a gun (edges.rs).
  let earth = mode > 3.082 && mode < 3.098;
  // The deck laid at the height reached.
  let deck = site && i.w.y > i.team.w - 0.02;
  var diff = srgb_dec(i.col.rgb);
  // Patterns made of noise are dear: worked out only where they are painted.
  var tn = vec3(1.0);
  if (abs(i.mat.y - 0.5) < 0.01) {
    tn = flow_at(i.obj, i.pa.rgb, i.pb.rgb, i.pc.rgb);
  } else if (i.mat.y > 0.0) {
    tn = mix(tn, camo_at(i.obj, i.pa, i.pb.rgb, i.pc.rgb), i.mat.y);
  }
  var an = abs(i.on);
  an = an / max(an.x + an.y + an.z, 1e-5);
  // One read of the stains (tools/grime.py) says where rain ran, water stood
  // and paint came off. Streaks hang from the top edge of their wall.
  var dirt = vec4(0.0, 0.0, 0.5, 0.5);
  if (i.kind != 1u && mode < 4.5) {
    let size = select(1.0 / 6.0, 1.0 / 3.2, unit);
    // From high up only what they come to on the whole is left, without a look.
    let far = smoothstep(125.0, 150.0, i.w.w);
    let up = max(1.0 - onp.y * size, 0.0);
    dirt = vec4(0.32 * up * up, 0.18, 0.5, 0.52);
    if (far < 1.0) {
      var at = onp;
      var dx = duvx * panel;
      var dy = duvy * panel;
      if (panel.x == 0.0) {
        at.x = i.obj.x * an.z + i.obj.z * an.x;
        dx.x = dox.x * an.z + dox.z * an.x;
        dy.x = doy.x * an.z + doy.z * an.x;
      }
      if (panel.y == 0.0) {
        at.y = i.obj.z * an.y - i.obj.y;
        dx.y = dox.z * an.y - dox.y;
        dy.y = doy.z * an.y - doy.y;
      }
      at.y += select(0.0, (own + odd) * 23.0, an.y > 0.75);
      dirt = mix(textureSampleGrad(t_sa, s_rep, at * size + vec2(odd * 7.0 + own * 3.0, 0.0), i32(textureNumLayers(t_sa)) - 3, dx * size, dy * size), dirt, far);
    }
    dirt.r *= f32(panel.y > 0.0) * (1.0 - smoothstep(0.75, 1.0, onp.y * size));
  }
  // Paint that says whose it is stays on the rim of anything big, and flakes.
  if (i.mat.x > 0.0) {
    var side = i.mat.x;
    // Warm colours wear thin into camouflage and canvas, gold above all: they stay fresher.
    let warm = smoothstep(0.05, 0.35, i.team.r - i.team.b);
    let t_base = mix(vec3(lumi(i.team.rgb)), i.team.rgb, mix(select(0.86, 0.94, mode > 2.5 && mode < 3.5), 1.0, warm));
    let least = select(min(panel.x, panel.y), panel.y, panel.x == 0.0);
    if (least > 0.9) {
      // From high up it has to be broader to show at all.
      let w = clamp(least * 0.15, 0.17, 0.45) + clamp((i.w.w - 90.0) * 0.004, 0.0, 0.5);
      let d = min(min(onp.y, panel.y - onp.y), select(min(onp.x, panel.x - onp.x), 1e3, panel.x == 0.0));
      side *= 1.0 - smoothstep(w, w + 0.02 + px, d);
    }
    side *= 1.0 - 0.85 * smoothstep(0.0, 0.05, dirt.b - mix(0.97, 0.86, own));
    let worn = dirt.a;
    // So little of it is left on a building that it must not be dull as well.
    let bold = select(1.0, mix(1.5, 1.1, warm), mode > 2.5 && mode < 3.5);
    let tpaint = mix(t_base * mix(0.62, 0.88, warm), mix(t_base, vec3(lumi(t_base) + 0.03), mix(0.3, 0.06, warm)) * mix(0.95, 1.12, warm), worn) * bold;
    // What shows without it: a hull's own paint, on a building an old faded coat.
    let old = select(mix(vec3(lumi(i.team.rgb)), i.team.rgb, 0.3) * 0.35 + i.dust.rgb * 0.3, i.pa.rgb, unit);
    tn = mix(mix(tn, old, i.mat.x), tpaint, side);
    i.mat.x = side;
  }
  var skc = vec3(1.0);
  if (i.kind == 1u) {
    let s4 = textureSampleGrad(t_skin, s_clamp, suv, duvx, duvy);
    if (s4.g - max(s4.r, s4.b) > 0.3) {
      discard;
    }
    let tk = clamp(min(s4.r, s4.b) - s4.g, 0.0, 1.0);
    skc = mix(max((s4.rgb - tk * vec3(1.0, 0.0, 1.0)) / max(1.0 - tk, 0.05), vec3(0.0)), i.team.rgb * 1.1, tk);
  }
  let card = i.kind == 2u;
  // Boughs under snow keep their own colours, whatever the season tints the rest.
  let is_snow_card = fol && card && snow_tile(suv);
  var out_alpha = 1.0;
  if (card) {
    let lf = textureSampleGrad(t_leaf, s_clamp, suv, duvx, duvy);
    // Sharpened alpha-to-coverage for silky 4x MSAA anti-aliased needles and twigs.
    let cov = clamp((lf.a - 0.38) / max(fwidth(lf.a), 0.001) + 0.5, 0.0, 1.0);
    if (cov < select(0.04, 0.35, g.heat_n.w > -1000.0)) {
      discard;
    }
    out_alpha = select(cov, 1.0, g.heat_n.w > -1000.0);
    var lc = lf.rgb;
    if (is_snow_card) {
      lc *= 0.571;
    } else if (fol && is_snow) {
      // Cool evergreen pine needles slightly toward natural Nordic alpine spruce.
      lc = mix(lc, lc * vec3(0.78, 0.92, 0.98), 0.38);
    }
    diff = diff * lc;
    tn = vec3(1.0);
  }
  // Scaffold netting: half of it is air. What wear.rs measured is no netting.
  if (mode > 1.5 && mode < 2.5 && i.uv.x > 0.5 && panel.x == 0.0) {
    out_alpha = 0.5;
  }
  // Seasonal foliage recolour (leaves only, never trunks or snow-covered boughs).
  if (fol && i.dust.w > 0.0 && !is_snow_card) {
    let leafy = select(smoothstep(0.004, 0.035, diff.g - max(diff.r, diff.b)), 1.0, card);
    let rc = i.dust.rgb * (lumi(diff) / max(lumi(i.dust.rgb), 0.01));
    diff = mix(diff, rc, leafy * i.dust.w);
  }
  if (i.kind == MARK) {
    let m = mark(suv, duvx, duvy, (v0.kind >> 5u) & 127u, own, diff);
    diff = m.rgb;
    if (((v0.kind >> 5u) & 127u) > 3u) {
      out_alpha = m.a * (0.45 + 0.6 * odd);
    } else {
      out_alpha = m.a * (1.0 - 0.8 * smoothstep(0.0, 0.06, dirt.b - mix(0.95, 0.75, own)));
    }
    if (out_alpha < 0.1) {
      discard;
    }
  }
  let wr = dirt.a;
  let soft = select(1.0 - max(i.mat.z, i.mat.w), 0.0, card);
  var base = diff * tn * skc * i.tint.rgb * (0.92 + 0.15 * wr);
  // Flags keep their true colours: no walls' dust, fading or grime on them.
  let flag = i.kind == 1u && i.uv.x >= 0.5 && i.uv.y <= select(0.08, 0.25, i.uv.x >= 0.75);
  let cloth = flag && i.mat.z < 0.05;
  let clean = cloth || flag && mode > 2.5 && mode < 3.5;
  if (clean) {
    base = skc * 0.8;
  }
  // The asphalt on a bridge is as light as the roads of the map.
  if (i.kind == 10u && mode > 1.5 && mode < 2.5) {
    base *= i.pa.rgb;
  }
  var g_sr = 0.5;
  var surf_n_world = vec3(0.0);
  // Photo concrete projected along the object axes (buildings).
  if (mode > 2.5 && mode < 3.5 && i.kind < 3u && !clean) {
    let tm = i.dust.w * (1.0 - i.mat.x) * (1.0 - i.mat.z) * step(i.mat.w, 0.01);
    if (tm > 0.0) {
      var bw = pow(an, vec3(4.0));
      bw = bw / max(bw.x + bw.y + bw.z, 1e-9);
      let s = g.tri.w;
      let tc = tri3(i.obj * s, bw, dox * s, doy * s);
      base = base * mix(vec3(1.0), tc * g.tri.rgb, tm);
    }
  }
  // Painted building & vehicle surfaces: triplanar albedo, roughness AND real normal maps.
  let fine = i.kind >= 15u && i.kind < MARK && !fol;
  if (i.kind >= 3u && i.kind < 15u && !fol) {
    let l = min(i32(i.kind) - 3, 11);
    var bw = pow(an, vec3(6.0));
    bw = bw / max(bw.x + bw.y + bw.z, 1e-9);
    let s = SURF_S[l];
    let tp = i.obj * s;
    let dx = dox * s;
    let dy = doy * s;
    let sx = an.x > an.z;
    let ty = select(tp.xz, tp.zx, sx);
    let tdx = select(dx.xz, dx.zx, sx);
    let tdy = select(dy.xz, dy.zx, sx);
    var sc = vec4(0.0);
    var sn1 = vec3(0.5);
    var sn2 = vec3(0.5);
    var sn3 = vec3(0.5);
    if (bw.x > LOST) {
      sc += textureSampleGrad(t_sa, s_rep, tp.zy, l, dx.zy, dy.zy) * bw.x;
      if (!LITE) {
        sn1 = textureSampleGrad(t_sn, s_rep, tp.zy, l, dx.zy, dy.zy).xyz;
      }
    }
    if (bw.y > LOST) {
      sc += textureSampleGrad(t_sa, s_rep, ty, l, tdx, tdy) * bw.y;
      if (!LITE) {
        sn2 = textureSampleGrad(t_sn, s_rep, ty, l, tdx, tdy).xyz;
      }
    }
    if (bw.z > LOST) {
      sc += textureSampleGrad(t_sa, s_rep, tp.xy, l, dx.xy, dy.xy) * bw.z;
      if (!LITE) {
        sn3 = textureSampleGrad(t_sn, s_rep, tp.xy, l, dx.xy, dy.xy).xyz;
      }
    }
    // Calibrate bright architectural surfaces so white panels never clip highlights.
    let mult = mix(2.05, 1.65, smoothstep(0.28, 0.78, lumi(base)));
    base = mix(sc.rgb * i.tint.rgb * (0.92 + 0.15 * wr), base * sc.rgb * mult, sc.a);
    // White paint rolls off before the sun burns it out (snowy maps keep more).
    let lb = lumi(base);
    let top = select(0.1, 0.24, g.misc.w > 0.5);
    base *= min(1.0, (0.22 + top * (1.0 - exp(-max(lb - 0.22, 0.0) / top))) / max(lb, 0.22));
    g_sr = sn1.z * bw.x + sn2.z * bw.y + sn3.z * bw.z;
    // Reconstruct object-space triplanar normal perturbation from t_sn.xy and rotate to world space.
    let p1 = vec3(0.0, sn1.y - 0.5, sn1.x - 0.5) * bw.x;
    let p2 = select(vec3(sn2.x - 0.5, 0.0, sn2.y - 0.5), vec3(sn2.y - 0.5, 0.0, sn2.x - 0.5), sx) * bw.y;
    let p3 = vec3(sn3.x - 0.5, sn3.y - 0.5, 0.0) * bw.z;
    let p_obj = (p1 + p2 + p3) * 1.7;
    let tx = normalize(i.tx);
    let tz = normalize(i.tz.xyz);
    let ty_w = normalize(cross(tz, tx));
    surf_n_world = tx * p_obj.x + ty_w * p_obj.y + tz * p_obj.z;
  }
  var fin: Finish;
  if (fine) {
    fin = finish_of(i.kind, diff * tn * i.tint.rgb, i.col.a, i.mat.z, i.obj, an, max(length(dox), length(doy)));
    base = fin.col;
    surf_n_world = normalize(i.tx) * fin.bump.x + vec3(0.0, fin.bump.y, 0.0) + normalize(i.tz.xyz) * fin.bump.z;
  }
  if (i.kind == STONE) {
    // The beds and the photo of the map's own cliffs, lying the way it fell.
    let tx = normalize(i.tx);
    let tz = normalize(i.tz.xyz);
    let ax = mat3x3<f32>(tx, cross(tz, tx), tz);
    let s = 1.9;
    let gx = wdx * ax * (s * g.fine.x);
    let gy = wdy * ax * (s * g.fine.x);
    let at = i.w.xyz * ax * s;
    let na = nz(at.xz + at.y * vec2(0.31, 0.47), gx.xz, gy.xz, 0.09);
    let rk = rock_at(at, normalize(i.on), gx, gy, normalize(g.eye.xyz - i.w.xyz) * ax, na, smoothstep(150.0, 90.0, i.w.w));
    // Iron is polished and has a colour of its own.
    let iron = step(i.col.a, 0.6);
    base = mix(rk.a, rk.a / max(tone(2), vec3(0.02)), iron) * diff * (1.3 + 0.3 * own);
    surf_n_world = ax * rk.p * mix(1.25, 0.8, iron);
    g_sr = rk.r;
  }
  if (i.kind == WORN) {
    // Sun-bleached here and there, rust breaking through and running down
    // from it, oil and soot where water stands.
    let broad = fb3(i.obj * 0.55 + own * 17.0);
    let bite = vn3(i.obj * vec3(5.2, 3.1, 5.2)) * 0.6 + vn3(i.obj * 13.0) * 0.4;
    let eaten = broad * 0.62 + bite * 0.38 + 0.16 * dirt.r + 0.36 * (i.col.a - 0.75);
    let rust = smoothstep(0.585, 0.635, eaten);
    let halo = smoothstep(0.5, 0.6, eaten) * (1.0 - rust);
    base = mix(base * 1.25, vec3(lumi(base)) * 1.3, 0.35 * smoothstep(0.35, 0.6, dirt.a));
    base = mix(base, base * vec3(0.62, 0.4, 0.26), halo * 0.8);
    base = mix(base, mix(vec3(0.052, 0.024, 0.013), vec3(0.2, 0.078, 0.03), bite), rust);
    base *= 1.0 - 0.32 * dirt.g * smoothstep(0.3, 0.8, an.y);
    g_sr = mix(0.5, 1.2, rust);
  }
  var wn = normalize(i.n + surf_n_world);
  if (deck) {
    wn = vec3(0.0, 1.0, 0.0);
  }
  if (open) {
    wn = normalize(face * sign(dot(face, g.eye.xyz - i.w.xyz)) + vec3(0.0, 1e-6, 0.0));
  }
  // Walls gather splashed soil; people keep the slab itself swept.
  let swept = select(1.0, 1.0 - 0.6 * smoothstep(0.7, 0.95, wn.y), mode > 2.5 && mode < 3.5);
  // Glass and lacquer get wiped or blown clean; sand clings to flat paint.
  var clings = array<f32, 8>(0.3, 0.4, 0.15, 0.06, 0.32, 0.3, 0.4, 0.3);
  let cling = select(1.0, clings[clamp(i.kind, 15u, 22u) - 15u], fine);
  var du = cling * swept * fract(i.pb.w) * soft * clamp(smoothstep(1.5, 0.1, i.obj.y) * 0.75 + max(wn.y, 0.0) * 0.35, 0.0, 1.0);
  du *= f32(!clean);
  if (du > 0.0) {
    if (LITE) {
      du *= 0.5;
    } else {
      du *= smoothstep(0.25, 0.75, fb3(i.obj * 2.3 + 5.0));
    }
  }
  if (fol && !card && i.mat.w < 0.001) {
    base = base * (0.7 + 0.55 * vn3(vec3(i.obj.x * 16.0, i.obj.y * 1.6, i.obj.z * 16.0)));
  }
  if (!fol && !fine && !clean) {
    let lm = dot(base, vec3(0.3, 0.59, 0.11));
    base = mix(vec3(lm), base, mix(0.84, 1.0, max(i.mat.x, step(0.01, i.mat.w))));
  }
  let building = mode > 2.5 && mode < 3.5;
  // A lump of iron (scars.rs) stays black: no sand on top of it, no lift from high up.
  let iron = i.kind == STONE && i.col.a < 0.6;
  if (building && i.mat.w < 0.01 && i.kind < STONE && !clean) {
    // Less of it where the soil share is below a wall's 0.5.
    base = aged(base, i.dust.rgb, max(i.mat.x, 1.0 - i.dust.w * 2.0), dirt, panel, onp, px, own, odd, an.y > 0.75);
  } else if (unit && i.mat.w < 0.01 && !clean) {
    base *= 1.0 - 0.16 * own * (1.0 - i.mat.x);
    if (i.kind != 1u && fract(odd * 3.7 + own * 2.3) < 0.055) {
      // One plate from another vehicle, or painted over in the field.
      base = mix(base, lumi(base) * select(vec3(1.05, 1.0, 0.8), vec3(1.55, 0.95, 0.7), own > 0.6) * 0.9, 0.65 * (1.0 - i.mat.x));
    }
  }
  var albedo = mix(base, i.dust.rgb * (0.8 + 0.3 * wr), du * 0.65 * (1.0 - 0.7 * i.mat.x));
  // Tan paint on sand: a deeper drab, so a hull stands out from the ground.
  // Whose it is keeps its colour, and so do the light Chinese squares.
  if (mode < 0.5 && g.cover.x > 2.5 && g.cover.x < 3.5) {
    let tan = smoothstep(1.15, 1.6, albedo.r / max(albedo.b, 0.01)) * smoothstep(0.05, 0.16, lumi(albedo)) * (1.0 - i.mat.x) * f32(floor(i.pa.w / 10.0) != 1.0);
    albedo = mix(albedo, vec3(lumi(albedo)) * vec3(0.78, 0.68, 0.47), 0.75 * tan);
  }
  // From high up a hull shows its paint, not the dark of its seams: whose
  // nation it is has to read at once. Dark coats gain most, tan hardly, and
  // rubber and glass stay black.
  if (mode < 0.5 && i.dust.w < 0.9) {
    let l = lumi(albedo);
    let coat = smoothstep(0.1, 0.6, i.mat.y);
    let away = smoothstep(35.0, 120.0, i.w.w) * (1.0 - i.mat.x) * max(coat, mix(0.3, 0.9, smoothstep(0.018, 0.045, l)));
    albedo = mix(albedo, max(mix(vec3(l), albedo, 1.2), vec3(0.0)) * mix(3.4, mix(1.2, 1.7, coat), smoothstep(0.02, 0.2, l)), away);
  } else if (mode > 2.5 && mode < 3.03 && i.mat.w < 0.01 && !iron) {
    let l = lumi(albedo);
    let away = 0.85 * smoothstep(50.0, 140.0, i.w.w) * (1.0 - i.mat.x) * smoothstep(0.006, 0.03, l);
    albedo = mix(albedo, max(mix(vec3(l), albedo, 1.2), vec3(0.0)) * mix(2.1, 1.0, smoothstep(0.02, 0.2, l)), away);
  }
  // Subtle frost dusting on upper tips of low winter dead-twig clutter (never green pine needles).
  if (fol && is_snow && !is_snow_card && card && i.obj.y < 1.5 && diff.g < diff.r * 1.15) {
    let frost = smoothstep(0.12, 0.85, i.obj.y) * (0.45 + 0.3 * wr);
    albedo = mix(albedo, vec3(0.56, 0.62, 0.69), frost * 0.58);
  }
  var rough = clamp(mix(i.col.a + (dirt.b - 0.5) * 0.18 + (g_sr - 0.5) * 0.5, 0.94, du * 0.8), 0.08, 1.0);
  rough = mix(rough, 0.72, i.mat.x * 0.7);
  if (fine) {
    rough = clamp(mix(fin.rough, 0.9, du * 0.7), 0.04, 1.0);
  }
  // A trench has its own earth, and a burnt-out hull stands in its own soot.
  let pit = mode < 0.5 && i.obj.y < -0.03 && dig_at(i.w.xz).z > 0.05;
  let burnt = mode < 0.5 && i.dust.w > 0.9;
  // The ground it stands on (soil.rs): its colour, and how far above it this
  // is. Soil climbs the lowest half metre, less where feet and rain sweep.
  // Nothing of it reaches the upper floors, or what flies.
  var bed = vec4(0.0);
  var over = 1e3;
  if (i.obj.y < 8.0 && mode < 4.5 && !(unit && i.dust.w < -2.5)) {
    bed = textureSampleLevel(t_land, s_clamp, i.w.xz / (2.0 * (g.misc.z + MARGIN)) + 0.5, 4, 0.0);
    over = i.w.y - bed.a;
    p_ground = mix(vec3(1.0), clamp(bed.rgb / max(g.env_gnd.rgb, vec3(0.02)), vec3(0.3), vec3(2.5)), smoothstep(7.0, 0.5, over));
  }
  var soil = 0.0;
  var slab = 0.0;
  if (over < select(0.8625, 1.15, building || site) && over > -0.7 && mode < 4.5 && !card && !heap && !earth && !pit && !burnt) {
    // Ragged with the ground where it stands, with the hull on what drives.
    let rq = select(i.w.xyz, i.obj + own * 37.0, unit || (mode > 2.5 && mode < 2.95));
    let rag = fb3(vec3(rq.x, rq.y * 0.5, rq.z) * 1.7);
    if (i.kind == STONE) {
      // Sand and earth have banked up against it.
      let foot = smoothstep(mix(0.12, 0.75, rag), 0.0, over);
      wn = normalize(mix(wn, vec3(0.0, 1.0, 0.0), 0.75 * foot));
    }
    soil = smoothstep(mix(0.25, 1.15, rag) * select(0.75, 1.0, building), 0.0, over) * smoothstep(-0.7, -0.2, over) * (1.0 - i.mat.w) * (1.0 - 0.5 * i.mat.x) * (1.0 - 0.6 * smoothstep(0.5, 0.9, wn.y) * f32(i.kind != STONE)) * select(1.0, 0.4, iron);
    let rim = rim_of(i);
    // The slab under a building is trodden into the ground round it and runs
    // out under the soil at its edge, unless it stands clear of a slope. Floors
    // laid on it keep their pattern, under the same dirt.
    let bottom = i.pc.w > -0.5 && i.obj.y < 0.106 && (i.on.y > 0.9 || rim < 0.15);
    let laid = building && i.pc.w > 0.5 && i.obj.y < 0.4 && i.on.y > 0.9;
    if ((building || site) && (bottom || laid) && i.mat.w < 0.01) {
      slab = select(1.0 - 0.8 * i.mat.x, 1.0, bottom);
      soil = 0.0;
      let kept = mix(albedo, bed.rgb * lumi(albedo) / max(lumi(bed.rgb), 0.01), 0.55 * slab);
      // A runway or a landing pad is painted to its very edge.
      let k = select(0.0, smoothstep(5.0, 0.3, rim + (rag - 0.5) * 1.6), bottom);
      albedo = mix(kept, bed.rgb * (0.8 + 0.4 * rag), max(k, select(0.0, 0.65, bottom)));
      let tr = wear_at(i.w.xz);
      albedo = trodden(albedo, tr, 0.7, rag);
      rough = 0.92;
      let stands = smoothstep(0.25, 0.5, over - i.obj.y + 0.1);
      let edge = select(smoothstep(0.0, 0.25, rim), smoothstep(0.1, 1.5, rim + (rag - 0.5) * 1.4) * step(0.03, rim), bottom);
      out_alpha = max(edge, stands);
    }
  }
  // Years of use: rain runs down walls, soot and oil settle in the corners,
  // flat tops bleach in the middle.
  var sh_in = -1.0;
  if (pit) {
    sh_in = pit_sun(i.w.xyz, i.p.xy);
  }
  if (cloth) {
    sh_in = shadow(i.w.xyz, wn * select(-1.0, 1.0, dot(wn, g.sun.xyz) > 0.0), i.p.xy);
  } else if (!fol && !card && !pit && !clean && i.mat.w < 0.01) {
    // Turned from the sun a wall gets none, whatever stands between. Glints on
    // glass and the outline of a unit still ask.
    if (mode > 0.5 && i.dust.w > -0.5 && !fine && i.mat.z < 0.65 && dot(wn, g.sun.xyz) <= 0.0) {
      p_open = openness(i.w.xyz);
      sh_in = 0.0;
    } else {
      sh_in = shadow(i.w.xyz, wn, i.p.xy);
    }
    let built = f32(mode > 2.5 && mode < 3.5);
    let wall = 1.0 - smoothstep(0.35, 0.75, abs(wn.y));
    let run = dirt.r * mix(0.55, 1.0, odd) * mix(0.5, 1.0, built);
    let low = smoothstep(1.4, 0.0, i.obj.y);
    let corner = smoothstep(0.95, 0.35, p_open);
    // What runs down it and lies on it is on the slab already, with the ground's own.
    let roof = (1.0 - wall) * dirt.g * mix(0.22, 0.62, built);
    let k = clamp((mix(select(0.6, 0.0, an.y > 0.96) * built, 1.0, wall) * run * 0.85 + roof) * (1.0 - slab) + low * wall * 0.35 * (1.0 - soil) + corner * 0.6 * (1.0 - 0.8 * slab), 0.0, 0.85) * (1.0 - 0.45 * i.mat.x);
    // Steel weeps rust, everything else soot and soil.
    let rust = f32(i.kind == 3u || i.kind == 6u) * step(0.45, odd) * run;
    let grime = mix(mix(albedo * vec3(0.4, 0.37, 0.33), vec3(0.045, 0.038, 0.03), 0.3), vec3(0.13, 0.055, 0.025), 0.75 * rust);
    albedo = mix(albedo, grime, k * mix(1.0, 0.55, f32(fine)));
    rough = mix(rough, 0.85, k * 0.6);
  }
  // Fire has blackened a building in patches, the higher up the more.
  let hurt = select(0.0, wounds(i.pb.w), building);
  if (hurt > 0.0 && i.mat.w < 0.01 && !flag) {
    let at = fb3(i.obj * vec3(0.55, 0.38, 0.55) + own * 31.0) + 0.02 * min(i.obj.y, 6.0);
    let soot = smoothstep(0.70 - 0.32 * hurt, 0.84 - 0.30 * hurt, at) * (1.0 - 0.45 * i.mat.x) * (1.0 - 0.7 * slab);
    albedo = mix(albedo, albedo * 0.16 + vec3(0.010, 0.009, 0.008), soot * 0.9);
    rough = mix(rough, 0.95, soot);
  }
  // A burnt-out hull: char where the paint was, ash on what lies flat, rust
  // coming through in patches as it cools, streaks of it down the sides, soot in
  // the corners and low down. Its edges have burnt to a dull rust-grey, which is
  // what one finds it by on dark ground.
  if (burnt) {
    let part = mix(0.42, 1.0, smoothstep(0.012, 0.11, lumi(albedo)));
    let q = i.obj + i.tx * 9.0;
    let cold = clamp((i.dust.w - 1.0) / 0.4, 0.0, 1.0);
    let run = fb3(vec3(q.x * 3.2, q.y * 0.5, q.z * 3.2) + 23.0);
    let rust = smoothstep(0.53, 0.40, mix(fb3(q * 0.9), run, 0.45 * (1.0 - abs(wn.y)))) * mix(0.25, 0.8, cold);
    var hull = mix(vec3(0.046, 0.046, 0.046), vec3(0.100, 0.055, 0.033), rust) * (0.6 + 0.7 * fb3(q * 2.3 + 11.0));
    let ash = smoothstep(0.50, 0.68, fb3(q * 1.35 + 47.0)) * smoothstep(0.35, 0.85, wn.y) * mix(1.0, 0.6, cold);
    hull = mix(hull, vec3(0.215, 0.205, 0.188) * (0.7 + 0.6 * fb3(q * 5.0)), ash * 0.75);
    let edge = smoothstep(0.6, 3.0, length(fwidth(normalize(i.n))) / max(length(fwidth(i.w.xyz)), 0.004));
    let soot = max(smoothstep(1.3, 0.15, i.obj.y) * 0.72, smoothstep(0.66, 0.80, fb3(q * 0.7 + 31.0)) * 0.8);
    hull = mix(hull, vec3(0.012, 0.011, 0.010), max(soot, smoothstep(0.9, 0.4, p_open) * 0.7));
    let scrape = smoothstep(0.84, 0.92, vn3(vec3(q.x * 4.5, q.y * 4.5, q.z * 0.8))) * (1.0 - edge);
    hull = mix(hull, vec3(0.19, 0.18, 0.17), scrape * 0.7) * part;
    albedo = mix(hull, vec3(0.148, 0.126, 0.106), edge * 0.8);
    rough = 0.88;
  }
  // Buildings wear the weather of their map (calibrated so snow-topped roofs preserve panel detail).
  // On the ground itself what lies there is in `bed` already.
  // Above a green map's snow line (cover.z) roofs are white too.
  let high = step(0.01, g.cover.z) * step(g.cover.z, i.w.y);
  if (building && !iron && slab < 0.5 && g.cover.x + high > 0.5 && i.mat.w < 0.01) {
    let kind = select(g.cover.x, 1.0, high > 0.5);
    let amt = select(g.cover.y, 0.55, high > 0.5);
    let flat_up = smoothstep(0.32, 0.82, wn.y);
    var lying = 0.5;
    if (flat_up > 0.0 && kind < 4.5) {
      lying = fb3(i.w.xyz * 0.55 + 3.0);
    }
    if (kind < 1.5) {
      // On a green map yards and flat roofs are cleared.
      let k = clamp(flat_up * smoothstep(0.36, 0.66, lying + 0.18 * amt), 0.0, 1.0) * (0.55 + 0.4 * amt) * (1.0 - high * smoothstep(0.93, 0.985, wn.y));
      let snow_col = vec3(0.66, 0.71, 0.79) * (0.92 + 0.14 * lying);
      albedo = mix(albedo, snow_col, k * 0.66 * (1.0 - 0.75 * i.mat.x));
      rough = mix(rough, 0.78, k);
    } else if (kind < 2.5) {
      let q = i.w.xyz * 3.1;
      let id = floor(q);
      let r1 = h31(id);
      let f = fract(q) - 0.5;
      let leaf = (1.0 - smoothstep(0.16, 0.3, length(f.xz * vec2(1.0 + r1, 2.0 - r1)))) * step(1.0 - (0.1 + 0.4 * smoothstep(0.45, 0.75, lying)) * amt, h31(id + 7.3));
      let c = mix(g.leaf_a.rgb, g.leaf_b.rgb, r1) * (0.65 + 0.6 * h31(id + 2.1));
      albedo = mix(albedo, c, leaf * flat_up);
    } else if (kind < 3.5) {
      let k = clamp(flat_up * (0.25 + 0.6 * lying), 0.0, 1.0) * (0.5 + 0.5 * amt);
      // Colours get swept: whose it is has to show.
      albedo = mix(albedo, g.env_gnd.rgb * 1.06, k * 0.42 * (1.0 - 0.8 * i.mat.x));
      rough = mix(rough, 0.92, k);
    } else if (kind < 4.5) {
      let k = clamp(flat_up * (0.3 + 0.6 * lying), 0.0, 1.0) * amt;
      albedo = mix(albedo, vec3(0.16, 0.16, 0.17), k * 0.55);
    }
  }
  if (soil > 0.0) {
    albedo = mix(albedo, bed.rgb * (0.72 + 0.3 * wr), soil * 0.88);
    rough = mix(rough, 0.92, soil);
  }
  var metal = select(i.mat.z, 0.0, fol || burnt) * (1.0 - max(soil, slab));
  // No light in it before it is finished, or once it falls or has burnt out.
  // Nor in a site nobody holds (view3d::IDLE): its panes and lamps are dark glass.
  let idle = i.team.w > 3.9e4 && i.team.w < 4.1e4;
  let emis = select(i.mat.w, 0.0, fol || site || burnt || idle || (down && i.team.w >= 0.0));
  if (idle && i.mat.w > 0.14) {
    albedo = vec3(0.035, 0.042, 0.05);
    rough = 0.25;
  }
  if (site) {
    let r = fresh(i, deck, wr);
    albedo = mix(albedo, r.rgb, r.a);
    rough = mix(rough, 0.86, r.a);
    metal *= 1.0 - r.a;
  }
  if (open) {
    // Floors broken off, and the dark of the rooms between them.
    let storey = abs(fract(i.obj.y / 3.0 + 0.04 * wr) - 0.5) * 3.0;
    albedo = mix(vec3(0.05, 0.047, 0.043), vec3(0.3, 0.285, 0.26) * (0.7 + 0.5 * wr), smoothstep(1.1, 1.28, storey + 0.5 * wr - 0.2));
    rough = 0.95;
    metal = 0.0;
  }
  if (heap) {
    // It thins out into the dirt at its foot instead of ending on a line.
    let up = i.obj.y - 0.12 * vn3(i.w.xyz * 2.6);
    albedo = mix(albedo, bed.rgb * (0.62 + 0.36 * wr), 0.65 * (1.0 - smoothstep(0.02, 0.36, up)));
    out_alpha = smoothstep(-0.06, 0.12, up);
  }
  if (earth) {
    // Clods and crumbs of the ground it was dug from, lost in it at the foot.
    let clod = fb3(i.w.xyz * 1.9);
    let crumb = vn3(i.w.xyz * 8.5);
    let near = smoothstep(130.0, 40.0, i.w.w);
    let lie = min(over, 2.0) + 0.5 * (clod - 0.5) + 0.16 * (crumb - 0.5);
    albedo = mix(albedo, bed.rgb * vec3(0.7, 0.64, 0.58), 0.7) * (0.55 + 0.62 * clod) * mix(1.0, 0.72 + 0.56 * crumb, near);
    albedo = mix(bed.rgb, albedo, smoothstep(0.02, 0.5, lie));
    rough = 0.95;
    let q = i.w.xyz * 3.7;
    let bump = vec3(vn3(q + vec3(0.35, 0.0, 0.0)) - vn3(q - vec3(0.35, 0.0, 0.0)), 0.0, vn3(q + vec3(0.0, 0.0, 0.35)) - vn3(q - vec3(0.0, 0.0, 0.35)));
    wn = normalize(wn - bump * 0.75 * near);
    out_alpha = smoothstep(0.02, 0.2, lie);
  }
  let v = normalize(g.eye.xyz - i.w.xyz);
  // Zoom-invariant world-space geometric curvature for metallic chipped-steel edge wear
  // on painted military armor bevels, turret ridges, ERA blocks & hatches.
  let geom_n = normalize(i.n);
  let world_curv = length(fwidth(geom_n)) / max(length(fwidth(i.w.xyz)), 0.004);
  if (g.air.x + g.air.z + g.air.w + g.flood.z > 0.0 && emis < 0.01 && !pit) {
    let soil_c = select(g.env_gnd.rgb * 0.7, bed.rgb, over < 900.0);
    let l = lain(i, Lain(albedo, rough, metal, wn), geom_n, world_curv, dirt, onp, panel, own, px, soil_c, over, shed);
    albedo = l.col;
    rough = l.rough;
    metal = l.metal;
    wn = l.n;
  } else if (pit && g.air.x + g.air.z > 0.0) {
    // Water stands on the floor of a trench, snow lies on it.
    let floor_k = smoothstep(0.7, 0.95, geom_n.y);
    let stands = floor_k * smoothstep(-0.4, -0.8, i.obj.y) * smoothstep(0.35, 0.9, g.air.x);
    albedo = mix(albedo * (1.0 - 0.42 * g.air.x), snow_white() * 0.94, floor_k * smoothstep(0.1, 0.6, g.air.z) * 0.9);
    rough = mix(rough, 0.07, stands);
    wn = normalize(mix(wn, vec3(0.0, 1.0, 0.0), stands * 0.9));
  }
  if (!fol && !site && !burnt && (i.mat.y > 0.25 || i.mat.x > 0.25) && emis < 0.01) {
    // The side's colour has to stay readable: an arm band is all tight curve.
    let chip = smoothstep(0.95, 4.4, world_curv) * smoothstep(0.3, 0.8, dirt.b) * (1.0 - du * 0.7) * (1.0 - 0.9 * saturate(i.mat.x));
    albedo = mix(albedo, vec3(0.46, 0.48, 0.52), chip * 0.52);
    metal = mix(metal, 0.80, chip * 0.65);
    rough = mix(rough, 0.22, chip * 0.65);
  }
  // Multi-coat armored optical glass & cockpit canopies (explicitly tagged low-roughness
  // metallic dark-teal viewports on helicopters, tanks & vehicles).
  let is_glass = !fol && !deck && !burnt && i.kind == 0u && i.col.a < 0.14 && i.mat.z > 0.75 && emis < 0.01 && lumi(diff) < 0.08;
  var n = wn;
  if (card) {
    n = select(wn, -wn, dot(wn, v) < -0.2);
  }
  if (fol && card) {
    // Soft spherical crown normal blend makes foliage clusters read as plump 3D canopies.
    let crown = normalize(vec3(i.obj.x, max(i.obj.y * 0.45, 0.25), i.obj.z) + vec3(0.0, 0.001, 0.0));
    let tx = normalize(i.tx);
    let tz = normalize(i.tz.xyz);
    let ty_w = normalize(cross(tz, tx));
    let crown_w = normalize(tx * crown.x + ty_w * crown.y + tz * crown.z);
    n = normalize(mix(n, crown_w, 0.36));
  }
  // After dark a mirror shows only black sky, and black paint nothing at all:
  // steel turns duller and the darkest paint to slate, or both look like holes.
  if ((mode < 0.5 || mode > 2.5 && mode < 3.5) && g.fine.y > 0.0 && emis < 0.01) {
    metal *= 1.0 - 0.6 * g.fine.y;
    // Hulls stay neutral: blue in a camouflage would read as the blue side.
    albedo += select(vec3(0.034, 0.042, 0.056), vec3(0.048, 0.042, 0.034), mode < 0.5) * g.fine.y * smoothstep(0.09, 0.0, lumi(albedo)) * select(1.0 - max(soil, slab), 0.0, burnt);
  }
  // Lamps and flames keep their colour.
  albedo = mix(dusk(albedo), albedo, max(0.75 * i.mat.x, step(0.01, emis)));
  // Through a skylight one looks down on the lamps of the hall below.
  let skylight = g.fine.z > 0.9 * h31(vec3(floor((i.w.xz - i.obj.xz) * 0.5), 5.0)) && mode > 2.5 && mode < 3.5 && i.kind == 0u && emis > 0.06 && emis < 0.1 && i.on.y > 0.5;
  if (skylight) {
    albedo = vec3(0.03, 0.036, 0.048);
    rough = 0.3;
  }
  var sh = sh_in;
  if (sh < 0.0) {
    sh = shadow(i.w.xyz, wn, i.p.xy);
  }
  if (sh > 0.0) {
    sh *= clouds(i.w.xyz);
  }
  p_shade = 1.0 - sh * smoothstep(0.0, 0.25, dot(n, g.sun.xyz));
  let lamps = point_lights(i.w.xyz, n, v, albedo, rough, metal);
  sh = by_lamp(sh, lamps, albedo);
  // Leaves let light through, so a crown never closes up completely.
  p_open = mix(p_open, 1.0, select(0.0, 0.55, fol));
  var c = vec3(0.0);
  if (fine) {
    c = shade_fine(albedo, n, v, rough, metal, fin.coat * (1.0 - du), sh);
  } else {
    c = shade(albedo, n, v, rough, metal, mix(0.66, 0.85, metal), sh);
  }
  if (p_wet > 0.01) {
    // Water on it mirrors the sky.
    let fr = 0.02 + 0.98 * pow(1.0 - max(dot(n, v), 0.0), 5.0);
    let r = sky_at(reflect(-v, n), 0.15);
    c = mix(c, mix(vec3(lumi(r)), r, 0.4) * (0.6 + 0.4 * sh), p_wet * clamp(0.12 + 1.5 * fr, 0.0, 0.7));
  }
  if (cloth) {
    // The sun shines through from behind.
    c += albedo * g.sun_col.rgb * (SUN / PI * 0.6 * max(-dot(n, g.sun.xyz), 0.0) * sh);
  }
  // Units a touch brighter than their surroundings, so they are found first.
  // After dark most of all where the moon doesn't reach.
  if (mode < 0.5 && !burnt && !pit) {
    c *= 1.1 + g.fine.y * mix(1.0, 0.12, sh);
    // In the shade of trees and walls the sunlit ground round about still
    // lights it from the side, its owner's paint most of all.
    let side = max(dot(n, normalize(vec3(g.sun.x, 0.5, g.sun.z))), 0.0);
    let back = overhead(i.w.xyz, i.p.xy) * p_open * (0.3 + 0.7 * side) * (1.0 + i.mat.x);
    c += albedo * (1.0 - 0.5 * metal) * g.sun_col.rgb * (SUN / PI * 0.26 * back);
  }
  fog_most = select(0.62, 0.28, mode < 0.5);
  p_stand = select(select(0.0, 0.5, building), 1.0, mode < 0.5);
  c += lamps;

  // Shader-based 3D Interior Parallax Windows on civilian buildings:
  // turns flat grey/yellow window squares into recessed 3D rooms with ceilings,
  // floors, curtains, warm interior lamps & crisp reflective glass!
  let is_civ_wall = mode > 2.5 && mode < 3.5 && !deck && !open && i.kind == 0u && abs(i.on.y) < 0.35;
  var lamp_hue = vec3(1.0);
  var is_civ_win_dark = is_civ_wall && i.col.a < 0.25 && i.mat.z > 0.65 && emis < 0.01;
  var is_civ_win_lit = is_civ_wall && emis > 0.12 && emis < 0.65 && i.col.r > 0.55 && i.col.g > 0.45;
  if (g.fine.z > 0.0 && !site && (is_civ_win_dark || is_civ_win_lit)) {
    // After dark each room has its light on or not, and its own lamp.
    let on_u = dot(i.obj, normalize(cross(vec3(0.0, 1.0, 0.0), i.on)));
    let home = floor((i.w.xz - i.obj.xz) * 0.5);
    let room = h31(vec3(floor(on_u / 1.55) + home.x, floor((i.obj.y - 0.35) / 2.65), home.y + round(i.on.x * 2.0)));
    // All of a room goes out at once; one about to come down goes dark a few
    // rooms at a time.
    let side = normalize(cross(vec3(0.0, 1.0, 0.0), n));
    // Lobbies and shop windows burn longer than the floors above.
    // At dusk every room has its own moment; until then it is as by day.
    let after = g.fine.z > 0.97 * fract(room * 71.0);
    is_civ_win_lit = select(is_civ_win_lit, room < select(0.46, 0.72, i.obj.y < 3.0) * (1.0 - struck(i.w.xz + n.xz * 0.6 + side.xz * ((floor(on_u / 1.55) + 0.5) * 1.55 - on_u))) && !(down && fract(room * 53.0) < i.team.w + 1.0), after);
    let hue = fract(room * 37.0);
    lamp_hue = select(select(vec3(1.0, 0.82, 0.62), vec3(1.0, 1.25, 1.75), hue > 0.7), vec3(0.55, 0.95, 2.4), hue > 0.93) * (0.22 + 0.6 * fract(room * 91.0));
    is_civ_win_dark = !is_civ_win_lit;
  }
  // Its windows are blown out one after another.
  let room_at = floor(vec2(dot(i.obj, normalize(cross(vec3(0.0, 1.0, 0.0), i.on + vec3(0.0, 1e-4, 1e-4)))) / 1.55, (i.obj.y - 0.35) / 2.65));
  let blown = hurt > 0.0 && (is_civ_win_dark || is_civ_win_lit) && h31(vec3(room_at, own * 64.0 + round(i.on.x * 2.0))) < hurt * 1.25;
  if (blown) {
    c = g.hemi_sky.rgb * 0.008;
  } else if (is_civ_win_dark || is_civ_win_lit) {
    let tx_w = normalize(i.tx);
    let tz_w = normalize(i.tz.xyz);
    let ty_w = normalize(cross(tz_w, tx_w));
    let on_n = normalize(i.on);
    let w_out = normalize(tx_w * on_n.x + ty_w * on_n.y + tz_w * on_n.z);
    let w_up = vec3(0.0, 1.0, 0.0);
    let w_right = normalize(cross(w_up, w_out));
    // View direction INTO the room in local window tangent coordinates.
    let ray_in = -v;
    let vu = dot(ray_in, w_right);
    let vv = dot(ray_in, w_up);
    let vd_in = max(dot(ray_in, -w_out), 0.12);
    // Project object coordinates into repeating 3D room cells (~1.5m wide x 2.65m floor height).
    let u_obj = dot(i.obj, normalize(cross(vec3(0.0, 1.0, 0.0), on_n)));
    let room_u = u_obj / 1.55;
    let room_v = (i.obj.y - 0.35) / 2.65;
    let cell = floor(vec2(room_u, room_v));
    let fuv = fract(vec2(room_u, room_v));
    let r_seed = h31(vec3(cell, floor(i.w.x * 0.1 + i.w.z * 0.1)));
    // Ray-box intersection against room depth (0..1.1), side walls (0..1), floor/ceiling (0..1).
    let depth_r = 1.15;
    let t_back = depth_r / vd_in;
    let t_side = select((1.0 - fuv.x) / max(vu, 1e-4), -fuv.x / min(vu, -1e-4), vu < 0.0);
    let t_vert = select((1.0 - fuv.y) / max(vv, 1e-4), -fuv.y / min(vv, -1e-4), vv < 0.0);
    let t_hit = min(t_back, min(t_side, t_vert));
    let hit_u = clamp(fuv.x + vu * t_hit, 0.0, 1.0);
    let hit_v = clamp(fuv.y + vv * t_hit, 0.0, 1.0);
    let hit_d = clamp(vd_in * t_hit / depth_r, 0.0, 1.0);
    // Room surface colours: warm plaster walls, sunlit timber/rug floor, ceiling lamp.
    var room_col = mix(vec3(0.56, 0.49, 0.40), vec3(0.42, 0.47, 0.52), r_seed);
    if (t_hit == t_vert && vv > 0.0) {
      let lamp_d = length(vec2(hit_u - 0.5, hit_d - 0.50));
      let lamp = exp(-lamp_d * lamp_d * 14.0);
      room_col = vec3(0.68, 0.64, 0.58) + select(vec3(0.0), vec3(3.4, 2.2, 0.95) * lamp, is_civ_win_lit);
    } else if (t_hit == t_vert && vv < 0.0) {
      // Warm hardwood floor with subtle sunlit rug / plank tone near window sill.
      let sill_sun = smoothstep(0.65, 0.04, hit_d) * 0.55;
      let rug = smoothstep(0.20, 0.28, hit_u) * smoothstep(0.80, 0.72, hit_u) * smoothstep(0.18, 0.30, hit_d);
      room_col = mix(vec3(0.32, 0.23, 0.15), vec3(0.48, 0.36, 0.26), rug * 0.55) * (0.85 + sill_sun);
    } else if (t_hit == t_back) {
      // Back wall with recessed doorway / cabinet / framed wall accent + warm lamp halo!
      let furn = smoothstep(0.48, 0.42, hit_v) * smoothstep(0.14, 0.20, hit_u) * smoothstep(0.86, 0.80, hit_u);
      let glow_d = length(vec2(hit_u - 0.5, hit_v - 0.68));
      let wall_lamp = exp(-glow_d * glow_d * 9.0);
      room_col = mix(room_col * 0.92, vec3(0.15, 0.12, 0.10), furn * 0.72);
      room_col += select(vec3(0.0), vec3(1.85, 1.15, 0.45) * wall_lamp, is_civ_win_lit);
    } else {
      // Side walls slightly shaded with sunlit gradient toward outer glass.
      room_col *= 0.62 + 0.36 * (1.0 - hit_d);
    }
    // Depth attenuation + recessed side drapes / upper Venetian blinds + subtle glass pane crossbar.
    let curtain_w = 0.16 + r_seed * 0.11;
    let curtain = (1.0 - smoothstep(curtain_w * 0.55, curtain_w, min(fuv.x, 1.0 - fuv.x))) * 0.72;
    let blind = smoothstep(0.74 + r_seed * 0.12, 0.80 + r_seed * 0.12, fuv.y) * 0.62;
    let depth_ao = mix(1.0, 0.38, hit_d);
    let room_lit = select(0.38 + 0.18 * r_seed, 1.55 + 0.55 * r_seed, is_civ_win_lit);
    let tint_in = select(vec3(0.88, 0.92, 0.98), vec3(1.0, 0.68, 0.28), is_civ_win_lit);
    var interior = room_col * tint_in * depth_ao * room_lit;
    let drape_col = select(vec3(0.42, 0.45, 0.48) * 0.55, vec3(1.0, 0.78, 0.44) * 1.15, is_civ_win_lit);
    interior = mix(interior, drape_col, max(curtain, blind));
    // Crisp glossy outer glass Fresnel reflection + subtle diagonal glass sheen!
    let ndv_w = max(dot(w_out, v), 0.0);
    let fr_w = 0.06 + 0.82 * pow(1.0 - ndv_w, 3.6);
    let ref_w = reflect(-v, w_out);
    let sky_w = mix(g.env_hor.rgb, g.env_top.rgb, clamp(ref_w.y * 1.4, 0.0, 1.0));
    let sun_w = pow(max(dot(ref_w, g.sun.xyz), 0.0), 120.0) * sh;
    let glass_k = select(fr_w * 0.62, fr_w * 0.32, is_civ_win_lit);
    interior *= mix(vec3(1.0), select(vec3(0.05), lamp_hue, is_civ_win_lit), g.fine.y);
    // At night hold them below white: a room stays a room, and its edge stays smooth.
    interior /= 1.0 + 0.75 * g.fine.y * lumi(interior);
    c = interior * (1.0 - glass_k * 0.58) + sky_w * glass_k + g.sun_col.rgb * sun_w * 1.85;
  } else if (is_glass) {
    let ndv_g = max(dot(n, v), 0.0);
    let fr_g = 0.06 + 0.94 * pow(1.0 - ndv_g, 4.0);
    let ref_g = reflect(-v, n);
    let sky_g = mix(g.env_hor.rgb, g.env_top.rgb, clamp(ref_g.y * 1.4, 0.0, 1.0));
    let sun_g = pow(max(dot(ref_g, g.sun.xyz), 0.0), 160.0) * sh;
    c += sky_g * vec3(0.68, 0.88, 1.08) * fr_g * 0.85 + g.sun_col.rgb * sun_g * 1.65;
  }
  // Subtle near-ground cavity grounding on vehicles and buildings.
  if (!fol && !pit) {
    let gnd_ao = mix(0.76, 1.0, smoothstep(0.0, 0.65, i.obj.y)) * mix(0.84, 1.0, smoothstep(-0.5, 0.3, wn.y));
    c *= mix(1.0, gnd_ao, (1.0 - emis) * (1.0 - slab));
  } else if (fol) {
    // Warm sunlit subsurface scatter filtering through leaves and pine needles.
    let back = pow(clamp(dot(v, -g.sun.xyz), 0.0, 1.0), 3.0) * 0.24 + max(dot(-n, g.sun.xyz), 0.0) * 0.14;
    let sss_k = select(1.0, 0.45, is_snow_card);
    c += albedo * g.sun_col.rgb * (back * 0.55 * sss_k * sh / PI);
  }
  // Jewel-crisp HDR headlights, taillights, aircraft nav strobes & muzzle flashes
  // (lit civilian windows already carry calibrated 3D interior radiance above).
  if (burnt && i.dust.w < 1.08) {
    // Embers in its cracks for the first dozen seconds.
    let hot = 1.0 - (i.dust.w - 1.0) / 0.08;
    c += burning(hot * 0.5 * smoothstep(0.52, 0.74, fb3((i.obj + i.tx * 9.0) * 2.1 + 5.0)) * smoothstep(1.8, 0.3, i.obj.y)) * 0.5;
  }
  let em_boost = select(4.5, 4.9, mode < 0.5);
  // The glow of a pane is its room's, on or off.
  var em_k = select(emis * em_boost, 0.0, is_civ_win_lit || is_civ_win_dark);
  if (em_k > 0.0 && g.fine.y > 0.0 && mode > 2.5 && mode < 3.5 && abs(i.dust.w - 0.5) > 0.05) {
    em_k *= min(1.0 - struck(i.w.xz), lamps_left(i.w.xz));
  }
  em_k *= 1.0 - smoothstep(0.5, 0.85, hurt);
  if (i.kind == STONE) {
    // Heat deep in a crack: hardly seen by day.
    em_k *= mix(0.14, 1.0, g.fine.y);
  }
  if (skylight) {
    let at = (i.w.xz - v.xz / max(v.y, 0.3) * 1.6) / 2.1;
    let off = fract(at) - 0.5;
    c += vec3(1.0, 0.62, 0.28) * em_k * mix(0.05, 0.75, exp(-9.0 * dot(off, off)) * step(0.3, h31(vec3(floor(at), 3.0))));
  } else {
    c += albedo * em_k;
  }
  // Tasteful sky rim light so silhouettes separate cleanly without washing out bright hulls.
  if (!fol) {
    let rim = pow(1.0 - max(dot(n, v), 0.0), 3.2) * smoothstep(-0.2, 0.65, n.y + 0.35);
    c += rim * g.env_top.rgb * 0.07 * (0.3 + 0.5 * albedo) * p_open;
  }
  // Units (dust.w < 0) carry their side's colour on their outline: a
  // team-coloured rim light that separates the hull from the ground and
  // says whose it is at any zoom, plus a white hit flash in dust.w < -1
  // (below -3 for aircraft).
  if (i.dust.w < -0.5) {
    let away = smoothstep(55.0, 125.0, distance(g.eye.xyz, i.w.xyz));
    let edge = pow(1.0 - max(dot(n, v), 0.0), mix(3.0, 2.3, away));
    let tc = i.team.rgb / max(max(i.team.r, max(i.team.g, i.team.b)), 0.05);
    // Faint up close, where it scribbles on open truck beds; full from afar.
    // Fainter after dark, where on a dim hull it glitters.
    // From high up it stands for a line round the whole unit.
    let high = smoothstep(120.0, 175.0, i.w.w);
    c += edge * tc * (mix(0.04, 0.3, away) + 0.34 * high) * (0.6 + 0.4 * sh) * (1.0 - 0.62 * g.fine.y);
    let flash = clamp(-i.dust.w - select(1.0, 3.0, i.dust.w < -2.5), 0.0, 1.0);
    c += vec3(1.0, 0.85, 0.65) * flash * (0.18 + 0.5 * edge) * (1.0 - 0.6 * g.fine.y);
  }
  if (g.heat_n.w > -1000.0 && i.w.y < g.heat_n.w) {
    discard;
  }
  c = min(c, vec3(24.0));
  let edge = max(stands_out(c), smoothstep(0.62, 0.95, 1.0 - abs(dot(n, v))));
  // Mode 5: a power's own aircraft and weapons, clear of the fog of war.
  let fw = select(fow_at(i.w.xz), 1.0, mode > 4.5);
  // Below zero: a unit of ours the enemy cannot see, half there at the most and
  // more of it from afar. A little paler, or it would be lost in its own shadow,
  // but not the paint that says whose it is.
  if (mode < 0.0) {
    let gone = fract(-mode) / 0.9 * (1.0 - 0.45 * smoothstep(55.0, 125.0, i.w.w));
    let turn = f32((u32(i.p.x) + 2u * (u32(i.p.y) & 1u)) & 3u) / 4.0 - 0.375;
    out_alpha *= 1.0 - 0.5 * gone + turn * 0.25;
    c = mix(c, lumi(c) * vec3(1.4, 1.62, 1.85), min(gone * 2.0, 1.0) * 0.55 * (1.0 - 0.8 * clamp(i.mat.x, 0.0, 1.0)));
  }
  p_edge = edge;
  if (i.dust.w < -0.5) { p_false = 0.32 * (1.0 - clamp(i.mat.x, 0.0, 1.0)); }
  return ModelOut(vec4(finish(c, i.w.w, fw, i.w.xyz), select(1.0 - i.tz.w, 1.0, g.heat_n.w > -1000.0)), covered(out_alpha, i.p));
}

// Placement ghost: the building's own light and dark in one tint, thin enough
// that the ground under it shows.
@fragment fn fs_ghost(i: MV) -> @location(0) vec4<f32> {
  let n = normalize(i.n);
  if (i.dust.w > 0.0) {
    let rim = pow(1.0 - abs(dot(n, normalize(g.eye.xyz - i.w.xyz))), 1.6);
    let bright = mix(1.0, 0.5, step(0.01, g.fine.y));
    if (i.dust.w > 2.0) {
      // A radar's shadow: a cold shape made of lines, gone before the next sweep.
      let k = i.dust.w - 2.0;
      let lines = 0.55 + 0.45 * step(0.45, fract(i.w.y * 3.0));
      return vec4(vec3(0.08, 0.58, 0.66) * (0.3 + rim * 1.1) * lines * bright, k * (0.42 + rim * 0.4));
    }
    let hot = clamp(0.35 + n.y * 0.3 + rim * 0.5, 0.0, 1.0);
    return vec4(mix(vec3(1.0, 0.38, 0.10), vec3(1.0, 0.86, 0.62), hot) * bright, i.dust.w * (0.22 + rim * 0.5));
  }
  let l = 0.22 + 0.42 * max(n.y, 0.0) + 0.36 * max(dot(n, g.sun.xyz), 0.0);
  let own = lumi(srgb_dec(i.col.rgb)) * 1.6 + 0.12;
  return vec4(srgb_dec(i.tint.rgb) * own * l * mix(1.6, 0.6, g.fine.y), 0.55);
}

// Units hidden behind a building or a tree, one flat shape each in the side's
// colour. How far the line round it has come up, 0 to 1, rides on the build
// cut height.
struct Hid { @builtin(position) p: vec4<f32>, @location(0) @interpolate(flat) c: vec4<f32> };
@vertex fn vs_hid(raw: VRaw) -> Hid {
  let v = open(raw);
  let m = mat4x4<f32>(vec4(v.m0.xyz, 0.0), v.m1, v.m2, v.m3);
  var o: Hid;
  o.p = g.vp * m * vec4(swayed(v, m), 1.0);
  let k = max(v.team.w - 1e4, 0.0);
  let c = v.team.rgb / max(max(v.team.r, max(v.team.g, v.team.b)), 0.05);
  // Past one it is an enemy a thermal sight has found: red, whoever he is.
  let up = (k - floor(k / 2000.0) * 2000.0) / 1000.0;
  let found = up > 1.001;
  o.c = vec4(select(sqrt(mix(vec3(lumi(c)), c, 0.8)), vec3(1.0, 0.26, 0.18), found), 1.0) * clamp(select(up, up - 1.0, found), 0.0, 1.0);
  return o;
}
@fragment fn fs_hid(i: Hid) -> @location(0) vec4<f32> {
  return i.c;
}

// The screen in 40 by 24 squares (veil::squares).
struct Square { @builtin(position) p: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_veil(@builtin(vertex_index) k: u32, @builtin(instance_index) n: u32) -> Square {
  let c = vec2(f32(k % 2u), f32((k + 1u) / 3u % 2u));
  var o: Square;
  o.uv = (vec2(f32(n % 40u), f32(n / 40u)) + c) / vec2(40.0, 24.0);
  o.p = vec4(o.uv * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.0, 1.0);
  return o;
}

// A thin line on the edge of the shape, a soft shade under it that keeps it
// clear of bright ground, and a breath of colour inside. As bright in the sun
// as in the shade and at night; smoke and fire are drawn over it.
@fragment fn fs_veil(i: Square) -> @location(0) vec4<f32> {
  let t = 1.0 / vec2<f32>(textureDimensions(t_frame));
  let own = textureSampleLevel(t_frame, s_clamp, i.uv, 0.0);
  var near = vec4(0.0);
  var wide = 0.0;
  var top = own.a;
  for (var k = 0u; k < 8u; k++) {
    let a = (f32(k) + 0.5) * 0.7853982;
    let d = vec2(cos(a), sin(a)) * t;
    let s = textureSampleLevel(t_frame, s_clamp, i.uv + d * 1.05, 0.0);
    near += s;
    top = max(top, s.a);
    wide += textureSampleLevel(t_frame, s_clamp, i.uv + d * 2.9, 0.0).a;
  }
  if (near.a + wide < 0.004) {
    discard;
  }
  let m = near.a / max(top * 8.0, 1e-3);
  let within = own.a / max(top, 1e-3);
  // Vehicles side by side share one outline: no lines in the gaps between them.
  let alone = 1.0 - smoothstep(0.62, 0.88, wide / max(top * 8.0, 1e-3));
  let line = max(smoothstep(0.35, 0.85, 4.0 * m * (1.0 - m)) * 0.9 * alone, 0.13 * within) * top;
  let shade = smoothstep(0.0, 3.2, wide) * 0.34 * (1.0 - within) * max(top, wide / 8.0);
  let c = (near.rgb + own.rgb) / max(near.a + own.a, 1e-3);
  return vec4(lin_to_hdr(c * c * 0.33 + 0.035) * line, max(line, shade));
}

/* ---------- sun shadow map ---------- */

struct SV {
  @builtin(position) p: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) @interpolate(flat) kind: u32,
  @location(2) at: vec2<f32>,
};
@vertex fn vs_terrain_shadow(@location(0) pos: vec4<f32>, @location(1) nrm: vec4<f32>) -> @builtin(position) vec4<f32> {
  return g.svp * vec4(pos.xyz, 1.0);
}
@vertex fn vs_shadow(raw: VRaw) -> SV {
  let v = open(raw);
  let m = mat4x4<f32>(vec4(v.m0.xyz, 0.0), v.m1, v.m2, v.m3);
  var o: SV;
  if (living(v.tint.w)) {
    let at = m * vec4(posed(v).p, 1.0);
    return SV(g.svp * at, vec2(0.0), 0u, at.xz);
  }
  var wp = m * vec4(buckled(v, torn(v, swayed(v, m)).xyz), 1.0);
  wp.y -= unbuilt(v, wp.y);
  // The slab under a building fades into the ground: it casts nothing there.
  wp.y -= select(0.0, 0.4, v.tint.w > 2.95 && v.tint.w < 3.5 && v.pos.y < 0.12 && v.pc.w > -0.5);
  o.p = g.svp * wp;
  if (v.kind.x == MARK) {
    o.p = vec4(0.0, 0.0, 2.0, 1.0);
  }
  o.uv = vec2(v.uv.x, 1.0 - v.uv.y);
  o.kind = v.kind.x + 32u * v.kind.y;
  // Where its shade falls on level ground.
  o.at = wp.xz - g.sun.xz * (wp.y / g.sun.y);
  return o;
}
@fragment fn fs_shadow(i: SV) {
  // Wire: thinner than a texel, so only now and then does one take it.
  if (i.kind > 31u && (u32(i.p.x) + 2u * u32(i.p.y)) % 5u != 0u) {
    discard;
  }
  if (i.kind == 2u) {
    if (textureSampleLevel(t_leaf, s_rep, i.uv, 0.0).a < 0.36) {
      discard;
    }
    // Sun finds its way through a crown in soft patches. They keep their place
    // on the ground, the same for every leaf above it.
    let w = i.at * 1.9;
    let gap = sin(w.x + 1.6 * sin(w.y * 0.7 + 0.4)) * sin(w.y * 1.1 + 1.7 * sin(w.x * 0.6 + 2.1));
    if (f32((u32(i.p.x) + 2u * u32(i.p.y)) % 5u) + 0.5 < 0.6 + 3.0 * smoothstep(0.1, 0.6, gap)) {
      discard;
    }
  }
}

/* ---------- effects: smoke, fire, tracers, trails, debris, decals, weather ---------- */

// Moving pictures of small gas and dust simulations (tools/fxbooks.c), eight
// frames to a row: r, g light from the right and from above, b heat or how
// much light gets in, a opacity.
@group(0) @binding(20) var t_book: texture_2d_array<f32>;

struct FxV {
  @builtin(position) p: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) col: vec4<f32>,
  @location(2) @interpolate(flat) kind: f32,
  @location(3) w: vec4<f32>,
  @location(4) @interpolate(flat) fxm: vec4<f32>, // rot, age_t, extra, seed
  @location(5) @interpolate(flat) sun_b: vec3<f32>, // sunward, in the picture's own axes
  @location(6) @interpolate(flat) lit_sh: f32,
  @location(7) @interpolate(flat) cells: vec4<f32>, // corners of this frame and the next
  @location(8) @interpolate(flat) book: vec4<f32>, // layer, blend, mip level, cell height
  @location(9) @interpolate(flat) fog_k: vec3<f32>,
  @location(10) @interpolate(flat) fog_c: vec3<f32>,
  @location(11) @interpolate(flat) glow: vec3<f32>, // fire nearby, lighting smoke
  @location(12) @interpolate(flat) glow_b: vec3<f32>, // which way it is
};
// Kinds: 0 smoke, 1 glow, 2 streak, 3 ring, 4-5 ground disc. Weather (scene-lit):
// 6 mote, 7 flat card, 8 wisp, 9 glint. 10 burning gas, 11 pressure front, 12 vapour
// shell, 13 ground burst, 14 thrown earth, 15 flames, 16 smoke column (or
// water thrown up), 17 jet of flame, 18 trail, 19 chunk, 20 dust skirt, 21 rotor disc,
// 22 shade under what stands on the ground, 23 a beam of light through the night air,
// 24 what a shot left on a wall.
struct Book {
  at: vec3<f32>,  // layer, first row, frames
  high: f32,      // cell height
};
fn book_of(kind: f32, pick: f32) -> Book {
  if (kind < 0.5) {
    return Book(vec3(1.0, floor(pick * 4.0) * 2.0, 16.0), 0.125);
  }
  if (kind < 13.5) {
    return Book(vec3(0.0, floor(pick * 2.0) * 4.0, 32.0), 0.125);
  }
  if (kind < 14.5) {
    return Book(vec3(2.0, floor(pick * 2.0) * 2.0, 16.0), 0.125);
  }
  if (kind < 15.5) {
    return Book(vec3(2.0, 4.0, 24.0), 0.125);
  }
  if (kind < 16.5) {
    return Book(vec3(3.0, 0.0, 32.0), 0.25);
  }
  return Book(vec3(2.0, 7.0, 8.0), 0.125);
}
fn cell_at(row: f32, high: f32, f: f32) -> vec2<f32> {
  let y = floor(f / 8.0);
  return vec2((f - y * 8.0) * 0.125, row * 0.125 + y * high);
}

@vertex fn vs_fx(@builtin(vertex_index) k: u32, @location(0) pos: vec4<f32>, @location(1) col: vec4<f32>, @location(2) axis: vec4<f32>, @location(3) side: vec4<f32>) -> FxV {
  var corners = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0));
  var c = corners[k];
  let kind = axis.w;
  var ctr = pos.xyz;
  var s = pos.w;
  if (kind > 2.5 && kind < 5.5 && axis.x > 1.0) {
    // One tile of a wide mark: `axis` has how many to a side, and which.
    c = (axis.yz + c * 0.5 + 0.5) / axis.x * 2.0 - 1.0;
  }
  var wp: vec3<f32>;
  let to_c = ctr - g.eye.xyz;
  let f = normalize(to_c);
  let r_ax = normalize(cross(f, vec3(0.0, 1.0, 0.0)));
  let u_ax = cross(r_ax, f);
  let weather = kind > 5.5 && kind < 9.5;
  let open = !weather && side.w >= 1.0;
  let seed = select(fract(side.w), side.w, weather);
  let front = (kind > 10.5 && kind < 11.5) || (kind > 19.5 && kind < 20.5);
  let rotor = kind > 20.5 && kind < 21.5;
  let shade_under = kind > 21.5 && kind < 22.5;
  let ray = kind > 22.5 && kind < 23.5;
  let scar = kind > 23.5;
  let card = weather && kind < 7.5 && kind > 6.5;
  let paged = kind < 0.5 || (kind > 9.5 && kind < 10.5) || (kind > 12.5 && kind < 17.5);
  let len = length(axis.xyz);
  let depth = max((g.vp * vec4(ctr, 1.0)).w, 0.1);
  // Metres to a pixel out there.
  let px = 2.0 * depth / (length(vec3(g.vp[0].y, g.vp[1].y, g.vp[2].y)) * max(g.light_n.z, 1.0));
  // The picture's right and up.
  var ex = r_ax;
  var ey = u_ax;
  var tint = col;
  let water = kind > 15.5 && kind < 16.5 && side.z > 0.5;
  if (g.heat_n.w > -1000.0 && (kind > 0.5 && kind < 1.5 && s < 1.0 || water || kind > 19.5 && kind < 20.5)) {
    // Small lights and white water break up into confetti on the waves: not mirrored.
    tint = vec4(0.0);
  }
  var pull = 0.0;
  var is_ground_decal = false;
  var over = 1.0;
  if (card) {
    wp = ctr + axis.xyz * 0.5 * c.y + side.xyz * 0.5 * c.x;
  } else if ((kind > 2.5 && kind < 5.5) || front) {
    // Rings and scorch marks lie on the ground, up and down hill, unless they
    // are on a deck or a roof.
    let gx = ctr.x + c.x * s * 0.5;
    let gz = ctr.z + c.y * s * 0.5;
    let floor_y = max(relief_h(vec2(gx, gz)), min(ctr.y, 0.0)) + 0.14;
    let gy = select(max(ctr.y, floor_y), floor_y, !front && abs(ctr.y - relief_h(ctr.xz)) < 0.8);
    wp = vec3(gx, gy, gz);
    is_ground_decal = true;
  } else if (shade_under) {
    let xz = ctr.xz + axis.xz * c.y + vec2(axis.z, -axis.x) / max(len, 1e-4) * s * c.x;
    wp = vec3(xz.x, max(relief_h(xz), 0.0) + 0.16, xz.y);
    is_ground_decal = true;
  } else if (scar) {
    // Flat on its wall and no further than that goes (walls.rs).
    let x = normalize(cross(select(vec3(0.0, 1.0, 0.0), vec3(0.0, 0.0, 1.0), abs(axis.y) > 0.7), axis.xyz));
    let y = cross(axis.xyz, x);
    ex = x * cos(side.x) + y * sin(side.x);
    ey = y * cos(side.x) - x * sin(side.x);
    c = clamp(c, -vec2(col.r, col.b), vec2(col.g, side.y));
    wp = ctr + (ex * c.x + ey * c.y) * s;
    pull = 0.12 + depth * 0.0015;
    ctr += axis.xyz * 0.3;
  } else if (rotor) {
    // Flat across its shaft, a little over for a soft edge.
    ex = normalize(cross(axis.xyz, select(vec3(1.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0), abs(axis.y) < 0.7)));
    ey = cross(axis.xyz, ex);
    wp = ctr + (ex * c.x + ey * c.y) * (s + px);
    tint.a = (s + px) / s;
  } else if (kind > 17.5 && kind < 18.5) {
    // A length of trail: each end has its own width and strength.
    // It runs on past its joints, where neighbours fade into each other.
    over = 1.0 + min(s * 0.6 / max(len, 1e-4), 0.9);
    let far_end = c.y * over * 0.5 + 0.5;
    ey = axis.xyz / max(len, 1e-4);
    ex = normalize(cross(ey, f) + vec3(1e-5, 0.0, 0.0));
    let wide = max(mix(s, side.x, far_end), px * 1.5);
    wp = ctr + axis.xyz * 0.5 * over * c.y + ex * wide * 0.5 * c.x;
    tint.a = col.a * max(mix(1.0, side.y, far_end), 0.0) * min(mix(s, side.x, far_end) / wide, 1.0);
  } else if (ray) {
    // Wider the further out it is; its own mirror image is left out.
    ex = normalize(cross(axis.xyz, f) + vec3(1e-5, 0.0, 0.0));
    let far_end = c.y * 0.5 + 0.5;
    wp = ctr + axis.xyz * far_end + ex * mix(s, side.x, far_end) * 0.5 * c.x;
    tint *= step(g.heat_n.w, -1000.0);
  } else if (kind > 16.5 && kind < 17.5) {
    // A jet leaves its muzzle at the left of the picture.
    ex = axis.xyz / max(len, 1e-4);
    ey = normalize(cross(ex, f) + vec3(1e-5, 0.0, 0.0)) * -1.0;
    wp = ctr + axis.xyz * (c.x * 0.5 + 0.47) + ey * s * 0.5 * c.y;
    pull = s * 0.3;
  } else if (kind > 15.5 && kind < 16.5) {
    // A column stands up from the ground and leans with the wind.
    ey = normalize(vec3(axis.x, 1.0, axis.z));
    // Water leans too, but its foot stays level.
    ex = select(normalize(cross(f, ey)), r_ax, water);
    wp = ctr + ex * s * 0.5 * c.x + vec3(axis.x, 1.0, axis.z) * axis.y * select(c.y * 0.5 + 0.47, c.y * 0.56 + 0.44, water);
    pull = s * 0.25;
  } else if ((kind > 1.5 && kind < 5.5) || (weather && len > 1e-4)) {
    let ax = select(axis.xyz, axis.xyz / max(len, 1e-4) * max(len, s), weather);
    var wide = s;
    if (!weather) {
      // Never thinner than a pixel: dimmer instead, so sparks don't flicker.
      wide = max(s, px * 1.6);
      tint = col * (0.25 + 0.75 * s / wide);
    }
    let across = normalize(cross(ax, f) + vec3(1e-5, 0.0, 0.0)) * wide * 0.5;
    wp = ctr + ax * 0.5 * c.y + across * c.x;
  } else {
    // Upright pictures are turned a little, smoke any way round.
    var turn = side.x;
    if (kind > 12.5 && kind < 15.5) {
      turn = (seed - 0.5) * 0.5;
      ctr += u_ax * s * select(0.2, 0.3, kind > 14.5);
    }
    let cr = cos(turn);
    let sr = sin(turn);
    ex = r_ax * cr + u_ax * sr;
    ey = u_ax * cr - r_ax * sr;
    wp = ctr + (ex * c.x + ey * c.y) * s * 0.5;
    if (paged) {
      // In front of whatever it wraps, so ground and hulls don't slice it.
      pull = min(s * select(0.32, 0.5, kind > 12.5), 6.0);
    }
  }
  var o: FxV;
  o.p = g.vp * vec4(wp, 1.0);
  if (is_ground_decal) {
    // Slight clip-space depth pull toward camera so ground decals never z-fight terrain.
    o.p.z = max(o.p.z - 0.00045 * o.p.w, 0.0);
  }
  if (front) {
    // A pressure front is wide: test it as if a few metres nearer, so
    // rolling ground doesn't bite pieces out of it.
    pull = 5.0;
  }
  if (ray) {
    // Out from between the rails of its own gallery.
    pull = 3.0;
  }
  if (pull > 0.0) {
    let q = g.vp * vec4(wp - normalize(wp - g.eye.xyz) * min(pull, depth * 0.5), 1.0);
    o.p.z = q.z / q.w * o.p.w;
  }
  o.uv = c;
  if (ray) {
    // In metres across: the strip is no rectangle.
    o.uv.x = c.x * mix(s, side.x, c.y * 0.5 + 0.5) * 0.5;
  }
  o.kind = kind;
  o.w = vec4(ctr, depth);
  if (kind > 17.5 && kind < 18.5) {
    o.w.x = (side.z + len * (c.y * over * 0.5 + 0.5)) * 0.09;
  }
  o.fxm = vec4(side.xyz, seed);
  if (rotor) {
    // Its size in pixels, how square on it is seen, and halfway between the
    // sun and the eye, where a blade glints.
    let h = normalize(g.sun.xyz - f);
    o.cells = vec4(axis.xyz, col.a);
    o.book = vec4(s / px, abs(dot(axis.xyz, f)), dot(h, ex), dot(h, ey));
  }
  if (over > 1.0) {
    o.fxm.x = over;
  }
  if (ray) {
    o.book.x = s;
  }
  if (is_ground_decal) {
    o.cells.x = s;
  }
  if (scar) {
    o.cells = vec4(axis.xyz, 0.0);
  }
  o.lit_sh = shadow_point(ctr) * clouds(ctr);
  // Mirror half of the pictures, light and all.
  let flip = select(1.0, -1.0, paged && fract(seed * 13.7) > 0.5 && !(kind > 16.5));
  o.uv.x *= flip;
  o.sun_b = vec3(dot(g.sun.xyz, ex) * flip, dot(g.sun.xyz, ey), dot(g.sun.xyz, -f));
  let fw = select(fow_at(ctr.xz), 1.0, open);
  if (weather) {
    let show = smoothstep(0.03, 0.45, fw) * smoothstep(5.0, 14.0, distance(ctr, g.eye.xyz));
    if (kind > 8.5) {
      // Diamond dust / windborne sparks: crisp HDR glints.
      o.col = vec4(col.rgb * 1.8 * show, 0.0);
    } else {
      var facing = 0.6;
      var up = 0.8;
      if (card) {
        let n = normalize(cross(axis.xyz, side.xyz));
        facing = abs(dot(n, g.sun.xyz)) * 0.8 + 0.2;
        up = abs(n.y) * 0.4 + 0.5;
      }
      let sh = o.lit_sh;
      let light = (g.sun_col.rgb * facing * sh + mix(g.hemi_gnd.rgb, g.hemi_sky.rgb, up)) / PI
        + mix(g.env_hor.rgb, g.env_top.rgb, 0.5) * (0.45 / PI);
      let a = col.a * show;
      o.col = vec4(finish(col.rgb * light, depth, fw, ctr) * a, a);
    }
    return o;
  }
  o.col = tint;
  p_dusk = select(1.0, 0.0, (kind > 0.5 && kind < 4.5) || (kind > 9.5 && kind < 10.5) || (kind > 12.5 && kind < 13.5) || (kind > 16.5 && kind < 17.5));
  // Haze and fog are straight mixes: work them out once for the sprite.
  o.fog_c = finish(vec3(0.0), depth, fw, ctr);
  o.fog_k = finish(vec3(1.0), depth, fw, ctr) - o.fog_c;
  // Fires nearby, as one light from where most of it comes from.
  var acc = vec3(0.0);
  var way = vec3(0.0);
  let cnt = min(u32(g.light_n.x), 32u);
  for (var n = 0u; n < cnt; n++) {
    let to_l = g.lights[n].xyz - ctr;
    let d2 = dot(to_l, to_l);
    let r2 = g.lights[n].w * g.lights[n].w;
    if (d2 < r2) {
      let win = 1.0 - d2 * d2 / (r2 * r2);
      let e = g.light_col[n].rgb * (win * win / (d2 * 0.16 + 1.2));
      acc += e;
      way += to_l / sqrt(d2 + 1.0) * (e.r + e.g);
    }
  }
  if (max(g.fine.y, g.fine.z) > 0.0) {
    // Lamps and fires light smoke too, up to about their own height.
    let q = lamp_page(ctr.xz);
    let d = textureSampleLevel(t_drift, s_clamp, q + vec2(0.5, 0.0), 0.0);
    let lamp = max(textureSampleLevel(t_drift, s_clamp, q, 0.0), vec4(0.0)) * lamps_on(ctr.xz);
    let m = textureSampleLevel(t_drift, s_clamp, near_page(ctr.xz), 0.0);
    let high = max(ctr.y - d.w - 4.5, 0.0);
    let e = lamp.rgb * (exp(-high * mix(0.32, 0.055, lamp.w)) * g.fine.y * 0.55);
    let f = near_hue(m) * (max(m.x, 0.0) * exp(-high * 0.16) * g.fine.y * 0.55);
    acc += e + f;
    way += normalize(vec3(d.x, sqrt(max(0.94 - dot(d.xz, d.xz), 0.03)), d.z)) * (e.r + e.g) + vec3(m.z, 0.5 * m.x, m.w) / max(m.x, 1e-3) * (f.r + f.g);
  }
  // Capped as a whole: cut channel by channel, orange light turns brown
  // smoke green. Pale dust takes less of it, or it seems to burn.
  let hued = kind < 0.5 || (kind > 13.5 && kind < 14.5) || (kind > 15.5 && kind < 16.5) || kind > 17.5;
  let pale = f32(hued) * clamp(max(col.r, col.g) / max(col.a, 1e-3), 0.0, 1.0);
  o.glow = acc * min(1.0, mix(mix(6.0, 1.6, pale), mix(3.0, 0.9, pale), g.fine.y) / max(max(acc.r, max(acc.g, acc.b)), 1e-3));
  let to = way / max(acc.r + acc.g, 1e-4);
  o.glow_b = vec3(dot(to, ex) * flip, dot(to, ey), dot(to, -f));
  if (paged) {
    let b = book_of(kind, fract(seed * 7.31));
    // Generic burning gas skips the first instants, which are tiny.
    let first = select(0.0, 9.0, kind > 9.5 && kind < 10.5);
    let last = b.at.z - 1.0;
    let looped = kind > 14.5 && kind < 16.5;
    let at = select(mix(first, last, clamp(side.y, 0.0, 1.0)), fract(side.y) * b.at.z, looped);
    let fa = min(floor(at), last);
    let fb = select(min(fa + 1.0, last), (fa + 1.0) % b.at.z, looped);
    o.cells = vec4(cell_at(b.at.y, b.high, fa), cell_at(b.at.y, b.high, fb));
    let texel = f32(textureDimensions(t_book).x) * 0.125 / max(s / px, 1.0);
    o.book = vec4(b.at.x, at - fa, clamp(log2(texel), 0.0, 4.0), b.high);
  }
  return o;
}

// This moment of the sprite's picture.
fn page(i: FxV) -> vec4<f32> {
  let edge = exp2(i.book.z) * 0.5 / f32(textureDimensions(t_book).x);
  let q = clamp(vec2(i.uv.x * 0.5 + 0.5, 0.5 - i.uv.y * 0.5) * vec2(0.125, i.book.w), vec2(edge), vec2(0.125, i.book.w) - edge);
  let l = i32(i.book.x);
  let a = textureSampleLevel(t_book, s_clamp, i.cells.xy + q, l, i.book.z);
  let b = textureSampleLevel(t_book, s_clamp, i.cells.zw + q, l, i.book.z);
  // Mixed by opacity, so clear texels lend no light.
  let al = mix(a.a, b.a, i.book.y);
  return vec4(mix(a.rgb * a.a, b.rgb * b.a, i.book.y) / max(al, 1e-3), al);
}

// Light through a cloud: `m` how much gets in on average, `d` which side is lit.
fn cloud_lit(i: FxV, alb: vec3<f32>, m: f32, d: vec2<f32>, a: f32) -> vec3<f32> {
  let sun = clamp(m * 1.05 + 1.25 * dot(d, i.sun_b.xy) + 0.30 * a * i.sun_b.z, 0.03, 1.5);
  let fire = clamp(m * 0.8 + 1.2 * dot(d, i.glow_b.xy) + 0.25 * a * i.glow_b.z, 0.0, 1.5);
  // Thin rims against the sun shine through.
  let rim = pow(max(-i.sun_b.z, 0.0), 2.0) * (1.0 - a) * 1.2;
  // After dark smoke is a dark shape, seen by the fires and lamps round it.
  return alb * (g.sun_col.rgb * ((sun + rim) * i.lit_sh * 1.15)
    + mix(g.hemi_gnd.rgb, g.hemi_sky.rgb, 0.62 + 0.38 * d.y) * (0.5 + 0.7 * m)
    + mix(g.env_hor.rgb, g.env_top.rgb, 0.5) * 0.35) * ((1.0 - g.fine.y * 0.5) / PI)
    + (alb * 0.75 + vec3(0.03)) * i.glow * (fire * 0.55);
}

// What burning gas looks like as it cools: white, yellow, orange, dull red, out.
fn burning(t: f32) -> vec3<f32> {
  var c = vec3(0.85, 0.12, 0.012) * smoothstep(0.08, 0.30, t);
  c = mix(c, vec3(4.2, 1.05, 0.09), smoothstep(0.24, 0.48, t));
  c = mix(c, vec3(8.5, 3.6, 0.65), smoothstep(0.42, 0.72, t));
  return mix(c, vec3(15.0, 11.0, 6.0), smoothstep(0.70, 1.0, t));
}

// The same for a big fireball, seen through its own soot: most of it is far
// from white, or the picture clips to one flat yellow.
fn rolling(t: f32) -> vec3<f32> {
  // Even where it is black, a little of the inside comes through.
  var c = vec3(0.035, 0.010, 0.003) * smoothstep(-0.12, 0.16, t) + vec3(0.47, 0.045, 0.003) * smoothstep(0.10, 0.32, t);
  c = mix(c, vec3(1.5, 0.25, 0.02), smoothstep(0.26, 0.50, t));
  c = mix(c, vec3(3.4, 0.9, 0.07), smoothstep(0.48, 0.74, t));
  // Eyes and cameras open up in the dark: less there is as dazzling.
  return mix(c, vec3(12.0, 8.5, 4.0) * (1.0 - 0.62 * g.fine.y), smoothstep(0.76, 1.12, t));
}

// Heat of one billow among the many of a fireball. `b` is its own, with dark
// creases; the hot and cold places are shared with its neighbours, so
// together they read as one body. col.g is how fine those are.
fn billow(i: FxV, b: f32, n: vec4<f32>) -> f32 {
  let fold = min(b / (0.785 * exp(-2.75 * i.fxm.y)), 1.3);
  let rx = vec3(g.vp[0].x, g.vp[1].x, g.vp[2].x);
  let ry = vec3(g.vp[0].y, g.vp[1].y, g.vp[2].y);
  let at = (i.p.xy / g.light_n.yz - 0.5) * vec2(2.0, -2.0) * i.w.w / vec2(length(rx), length(ry));
  let q = vec2(dot(normalize(rx), g.eye.xyz), dot(normalize(ry), g.eye.xyz)) + at;
  let u = (q - vec2(0.0, g.eye.w * 3.0)) * i.col.g + (n.rb - 0.5) * 0.14;
  let big = textureSampleLevel(t_noise, s_rep, u, 0.0).g - 0.47;
  let own = 0.55 - 0.35 * smoothstep(0.5, 1.0, i.col.r);
  return i.col.r * mix(1.0, fold, own) + big * (0.55 + 0.9 * i.col.r);
}

// Water thrown up by a hit. What is at some height now left the surface at the
// one speed that brings it there, so it shoots up, hangs, and falls back in
// strands, out of a low bank of mist.
fn plume(i: FxV) -> vec4<f32> {
  let x = i.uv.x;
  let y = i.uv.y * 0.56 + 0.44;
  let seed = i.fxm.w;
  let t = 0.96 * pow(max(i.fxm.y, 0.02), 0.8);
  // Up as thrown; what comes down is mist, thinner and wider all the time.
  let up = min(t, 0.5);
  let down = max(t - 0.5, 0.0) * 2.0;
  let v = max(y + 0.3 * down * down, 0.0) / (4.0 * up) + up;
  let mip = max(i.book.z - 0.5, 0.0);
  let m = textureSampleLevel(t_noise, s_rep, vec2(x * 0.30 + seed * 1.7, y * 0.42 + seed * 4.1 + down * 0.10), mip);
  let a = (x + (m.r - 0.5) * 0.3 * clamp(y * 2.0, 0.0, 1.0)) / ((0.26 + 0.50 * pow(up, 0.6)) * (0.74 + 0.62 * y) * (1.0 + 0.75 * down));
  let n = textureSampleLevel(t_noise, s_rep, vec2(a * 0.26 + seed * 5.7, v * 0.20 + seed * 2.9 + down * 0.12), mip);
  let w = textureSampleLevel(t_noise, s_rep, vec2(x * 0.85 + seed * 3.3, y * 0.80 + seed * 5.1 + down * 0.30 - up * 0.5), mip);
  let lump = n.g * 0.6 + w.r * 0.4;
  let high = 1.06 - 0.40 * pow(abs(a), 1.7) * (1.0 - 0.7 * down) + (m.g - 0.5) * 0.7 * min(abs(a) * 1.5, 1.0);
  let jet = smoothstep(-0.05, 0.62, high - v + (lump - 0.5) * 0.42) * smoothstep(1.25, 0.15, abs(a) + (lump - 0.5) * 0.5);
  let wear = 0.10 + 0.40 * down + 0.20 * clamp(y, 0.0, 1.0);
  var al = smoothstep(wear, wear + 0.75, jet * (0.45 + 1.1 * lump));
  // Light comes through the tips, and the foot is lost in the foam.
  al *= 1.0 - 0.5 * smoothstep(0.35, 1.0, y / (4.0 * up * (1.0 - up) + 0.05));
  al *= smoothstep(0.0, 0.26, y + (w.b - 0.5) * 0.16) * (1.0 - 0.72 * smoothstep(0.05, 0.7, down));
  // A low mound of spray round it.
  let q = vec2(x / (0.40 + 0.45 * sqrt(t)), (y - 0.07) / (0.10 + 0.13 * sqrt(t)));
  let c = textureSampleLevel(t_noise, s_rep, vec2(x * 0.62 + seed * 8.1, y * 1.1 + seed * 6.7 - t * 0.25), mip);
  let mound = clamp(1.15 - dot(q, q) - (c.g - 0.35) * 1.5, 0.0, 1.0) * (0.35 + 1.1 * c.r);
  al = 1.0 - (1.0 - al) * (1.0 - 0.75 * smoothstep(0.0, 1.0, mound) * (1.0 - 0.55 * t));
  al *= smoothstep(1.0, 0.6, i.fxm.y) * smoothstep(1.0, 0.84, abs(x)) * smoothstep(-0.12, -0.04, y);
  let k = min(i.col.a * al, 1.0);
  if (k < 0.004) {
    discard;
  }
  let alb = srgb_dec(clamp(i.col.rgb / max(i.col.a, 1e-4), vec3(0.0), vec3(1.0)));
  // The flash is under it: the foot is lit most.
  var j = i;
  j.glow *= 0.5 + 1.3 * exp(-max(y, 0.0) * 2.6);
  var lit = cloud_lit(j, alb, clamp(0.42 + (lump - 0.5) * 2.2 - 0.5 * clamp(0.35 - y, 0.0, 1.0), 0.0, 1.1), vec2(clamp(a, -1.1, 1.1) * 0.6, 0.15), al);
  // At night it is the palest thing out there, not a dark shape.
  lit += alb * (g.sun_col.rgb * 0.35 + g.hemi_sky.rgb * 0.6) * (g.fine.y * (0.6 + 0.8 * lump) / PI);
  return vec4((lit * i.fog_k + i.fog_c) * k, k);
}

// Blades too fast to see: how much of the time each spot is covered, a faint
// streak behind every blade, and a ring where the tips are painted.
fn rotor_disc(i: FxV) -> vec4<f32> {
  let r = length(i.uv) * i.col.a;
  let soft = 1.5 / max(i.book.x, 1.0);
  let rim = 1.0 - smoothstep(min(0.965, 1.0 - soft), 1.0 + soft * 0.4, r);
  if (rim <= 0.0) {
    discard;
  }
  let code = u32(i.fxm.y + 0.5);
  let n = f32(code & 15u);
  let paint = (code >> 4u) & 0xffffu;
  let wide = (code >> 20u & 1u) > 0u;
  let heli = code >> 21u > 0u && !wide;
  let chord = abs(i.fxm.z);
  // Seen flatter, the same blades cover more.
  let through = 1.0 / max(i.book.y, 0.22);
  var cover = max(max(n, 1.0) * chord, 0.28) / (6.2832 * max(r, 0.12)) * ROTOR_SHOWS;
  var streak = 1.0;
  var blade = 0.0;
  if (n > 0.5) {
    let ang = (atan2(i.uv.y, i.uv.x) * sign(i.fxm.z) - i.fxm.x) / 6.2832 * n;
    let behind = 1.0 - fract(ang);
    // Each a soft fan, sharper in front; they run together when small.
    let fine = smoothstep(9.0, 34.0, i.book.x * r * 6.2832 / n);
    // The same width of fan for any number of blades, clear air between.
    let turn = 6.2832 / n;
    let fan = exp(-behind * turn / FAN) + smoothstep(1.0 - 0.14 / turn, 1.0, behind);
    streak = mix(1.0, 0.3 + 0.7 * turn / (FAN + 0.07) * fan, fine);
    blade = mix(0.35, min(exp(-behind * turn / 0.17) + smoothstep(1.0 - 0.1 / turn, 1.0, behind), 1.0), fine);
  }
  cover *= streak * smoothstep(0.05, 0.12, r);
  var alb = srgb_dec(i.col.rgb);
  if (paint > 0u) {
    let t = paint - 1u;
    let c = vec3(f32((t >> 10u) & 31u), f32((t >> 5u) & 31u), f32(t & 31u)) / 31.0;
    let ring = smoothstep(0.935 - soft, 0.955 + soft, r);
    alb = mix(alb, srgb_dec(c), ring);
    // Bright paint shows more than dark blades do.
    cover *= 1.0 - 0.68 * ring;
  }
  // Air with blades in it, never a lid on what stands below.
  let night = g.fine.y;
  var a = mix(0.3, 0.22, night) * (1.0 - exp(-cover * through)) * rim * i.cells.w;
  if (wide) {
    // As big as a house: the sweep shows for itself over sand and snow, with
    // the blades darker in it and a line where their tips run.
    let edge = smoothstep(0.93 - soft, 0.96, r);
    a = max(0.17 + 0.42 * blade * smoothstep(1.1, 0.5, r), 0.3 * edge) * smoothstep(0.05, 0.16, r) * rim * i.cells.w * mix(1.0, 0.6, night);
    let own = srgb_dec(i.col.rgb);
    alb = mix(mix(vec3(0.16, 0.165, 0.17), own * 0.7, blade), mix(alb, vec3(lumi(alb)), 0.4), edge);
  }
  if (heli) {
    // Blades smeared dark over pale ground, and the line their tips run along.
    let edge = smoothstep(0.93 - soft, 0.965, r);
    let show = max(0.05 + 0.3 * blade * smoothstep(1.15, 0.5, r), 0.17 * edge);
    a = max(a, show * smoothstep(0.05, 0.16, r) * rim * i.cells.w * mix(1.0, 0.6, night));
    alb = mix(alb, vec3(0.12, 0.125, 0.13), 0.75 * blade * (1.0 - edge));
  }
  if (a < 0.003) {
    discard;
  }
  let ax = i.cells.xyz;
  let ndl = abs(dot(ax, g.sun.xyz));
  let sky = mix(g.env_hor.rgb, g.env_top.rgb, 0.5);
  // Moving blades mirror the sky more than they show their paint.
  if (!wide) {
    alb = alb * 0.4 + select(0.3, 0.3 - 0.22 * blade, heli);
  }
  let along = dot(i.uv / max(length(i.uv), 1e-3), i.book.zw);
  let glint = pow(max(1.0 - along * along, 0.0), 28.0) * smoothstep(0.08, 0.4, r);
  let lit = (alb * (g.sun_col.rgb * (0.35 + 0.65 * ndl) * i.lit_sh + g.hemi_sky.rgb) + vec3(lumi(sky)) * 0.25) / PI
    + g.sun_col.rgb * i.lit_sh * glint * select(0.3, 0.05, wide) + alb * i.glow * 0.5;
  // In the dark it only adds light: there is none to spare below it.
  return vec4((lit * i.fog_k + i.fog_c) * a, a * mix(1.0, 0.3, night));
}
// Eyes pick out a disc that a meter hardly would.
const ROTOR_SHOWS = 3.0;
// Radians a blade smears over.
const FAN = 0.3;

// Where a shot struck a building: a hole broken through, bare rubble round it,
// soot over that. Bullets only chip the face of it.
fn struck_wall(i: FxV) -> vec4<f32> {
  let q = i.uv;
  let r = length(q);
  let seed = i.fxm.w;
  let what = floor(i.fxm.z);
  let n = textureSampleLevel(t_noise, s_rep, q * 0.31 + vec2(seed * 7.1, seed * 3.3), 0.0);
  let bare = vec3(0.205, 0.188, 0.165) * (0.6 + 0.8 * n.a);
  var alb = vec3(0.026, 0.023, 0.020);
  var a = 0.0;
  var pit = 0.0;
  if (what < 0.5) {
    let at = q * 2.3 + (n.rg - 0.5) * 0.7;
    let k = floor(at);
    let h = h31(vec3(k, seed * 40.0));
    let d = length(fract(at) - 0.5 - 0.3 * (vec2(fract(h * 17.0), fract(h * 31.0)) - 0.5)) / (0.17 + 0.16 * fract(h * 53.0));
    // A smudge from where the single chips can't be told apart.
    let near = smoothstep(80.0, 45.0, i.w.w) * step(0.35, h);
    pit = (1.0 - smoothstep(0.35, 1.0, d)) * near;
    let chip = (1.0 - smoothstep(0.9, 1.9, d)) * near;
    alb = bare;
    a = max(max(pit * 0.9, chip * 0.55), 0.22) * smoothstep(1.0, 0.45, r + (n.b - 0.5) * 0.5);
  } else {
    let e = q / max(r, 1e-3);
    // Never round: it broke further one way than another.
    let lob = textureSampleLevel(t_noise, s_rep, e * 0.23 + vec2(seed * 2.3, seed * 8.7), 0.0).g;
    let rl = r * mix(0.62, 1.5, lob) + (n.g - 0.5) * 0.12;
    let big = 0.055 * (what - 1.0);
    pit = 1.0 - smoothstep(0.17 + big, 0.24 + big, rl);
    let broken = 1.0 - smoothstep(0.28 + big, 0.44 + big, rl + (n.b - 0.5) * 0.30);
    // Smoke drew the soot upwards, on a roof all about.
    let up = q * vec2(1.12, select(select(1.3, 0.92, q.y > 0.0), 1.0, abs(i.cells.y) > 0.7));
    let rays = textureSampleLevel(t_noise, s_rep, e * 0.6 + vec2(seed * 3.1, seed * 1.7), 0.0).g;
    let soot = smoothstep(1.0, 0.22, length(up) + (0.5 - rays) * 0.42 * smoothstep(0.2, 0.7, r) + (n.r - 0.5) * 0.2);
    // Light catches the lower lip of the break.
    alb = mix(alb, bare * mix(0.75, 1.35, smoothstep(0.15, -0.25, q.y)), broken * 0.75);
    a = max(soot * sqrt(soot) * 0.82, broken * 0.92);
  }
  a = max(a, pit) * i.col.a;
  // It goes out softly where the wall ends.
  let room = min(q + vec2(i.col.r, i.col.b), vec2(i.col.g, i.fxm.y) - q);
  a *= smoothstep(0.0, 0.09, min(room.x, room.y));
  if (a < 0.006) {
    discard;
  }
  let ndl = max(dot(i.cells.xyz, g.sun.xyz), 0.0);
  var lit = alb * (g.sun_col.rgb * ndl * i.lit_sh / PI + mix(g.hemi_gnd.rgb, g.hemi_sky.rgb, i.cells.y * 0.5 + 0.5) / PI + i.glow * 0.35) * mix(1.0, 0.12, pit);
  // The edge of the break glows for a moment, never the dark in it.
  let hot = fract(i.fxm.z);
  lit += burning(min(hot * hot * (n.b * n.g * 2.0 + 0.05), 0.32) * smoothstep(0.5, 0.25, r)) * 0.3 * (1.0 - 0.9 * pit);
  return vec4((lit * i.fog_k + i.fog_c) * a, a);
}

@fragment fn fs_fx(i: FxV) -> @location(0) vec4<f32> {
  if (i.kind > 21.5 && i.kind < 22.5) {
    // Shade under a hull or round a wall: a box with soft sides.
    let e = smoothstep(vec2(0.0), i.fxm.xy, 1.0 - abs(i.uv));
    return vec4(0.0, 0.0, 0.0, e.x * e.y * i.col.a);
  }
  let r = length(i.uv);
  let seed = i.fxm.w;
  let age = i.fxm.y;
  let rot = i.fxm.x;

  if (i.kind > 15.5 && i.kind < 16.5 && i.fxm.z > 0.5) {
    return plume(i);
  }
  if (i.kind < 0.5 || (i.kind > 13.5 && i.kind < 14.5) || (i.kind > 15.5 && i.kind < 16.5)) {
    // Smoke, thrown earth, a standing column.
    let t = page(i);
    if (t.a * i.col.a < 0.004) {
      discard;
    }
    // Break up the edges finer than the picture can.
    let n = textureSampleLevel(t_noise, s_rep, i.uv * 0.31 + vec2(seed * 7.31, seed * 3.17 + age * 0.12), 0.0);
    let wear = select(age * 0.42, 0.0, i.kind > 13.5);
    var al = smoothstep(wear, wear + 0.72, t.a + (n.g - 0.5) * 0.55 * (1.0 - t.a) * smoothstep(0.0, 0.3, t.a));
    if (i.kind > 15.5) {
      // It thins out towards the top.
      al *= smoothstep(1.0, 0.3, i.uv.y);
    }
    let a = min(i.col.a * al, 1.0);
    let base = i.col.rgb / max(i.col.a, 1e-4);
    let alb = srgb_dec(clamp(base, vec3(0.0), vec3(1.0))) * (0.8 + 0.4 * n.r);
    let d = t.rg * 2.0 - 1.0;
    var lit = cloud_lit(i, alb, t.b, d, t.a);
    // Fresh soot still glows deep in the folds.
    lit += burning(i.fxm.z * (1.0 - t.b) * 1.1 - age * 1.5) * step(0.01, i.fxm.z);
    return vec4((lit * i.fog_k + i.fog_c) * a, a);
  }

  if ((i.kind > 9.5 && i.kind < 10.5) || (i.kind > 12.5 && i.kind < 13.5) || (i.kind > 14.5 && i.kind < 15.5) || (i.kind > 16.5 && i.kind < 17.5)) {
    // Fire: a free ball, a ground burst, standing flames, a jet.
    let t = page(i);
    if (t.a < 0.012) {
      discard;
    }
    let n = textureSampleLevel(t_noise, s_rep, i.uv * 0.42 + vec2(seed * 6.13, seed * 3.71 - age * 0.2), 0.0);
    // Hard-edged while it burns, softer as it goes to smoke.
    let wear = 0.4 * smoothstep(0.45, 1.0, age) * f32(i.kind < 13.5);
    var al = smoothstep(wear * 0.5, 0.62 + wear, t.a + (n.g - 0.5) * 0.5 * (1.0 - t.a) * smoothstep(0.0, 0.3, t.a));
    if (i.kind > 16.5) {
      // Narrow where it leaves the muzzle.
      al *= smoothstep(0.0, 0.16, i.uv.x * 0.45 + 0.60 - abs(i.uv.y));
    }
    if (i.kind > 14.5 && i.kind < 15.5) {
      // Flames lick up out of what burns rather than stand on it.
      al *= smoothstep(-0.92, -0.35, i.uv.y + (n.r - 0.5) * 0.9);
    }
    let a = min(al * i.col.a * 1.15, 1.0);
    // Some parts burn out before others.
    let heat = t.b * i.col.r * (0.86 + 0.42 * (n.r - 0.42)) + (n.b - 0.5) * 0.14 - i.fxm.z;
    let soot = srgb_dec(vec3(0.42, 0.395, 0.37) * (0.8 + i.col.b));
    let d = t.rg * 2.0 - 1.0;
    let lit = cloud_lit(i, soot, 0.6 - 0.22 * t.a, d, t.a) * i.fog_k + i.fog_c;
    if (i.col.g > 0.0) {
      // Goes out by tearing open, so what is behind glows through.
      let gone = (1.0 - i.col.a) * 1.05 + 0.02;
      let w = smoothstep(gone, gone + 0.55, t.a * (0.55 + 0.9 * n.g));
      return vec4((lit + rolling(billow(i, t.b, n)) * i.fog_k) * w, w);
    }
    let hot = burning(heat) * (0.75 + 0.5 * clamp(0.5 + d.y, 0.0, 1.0));
    return vec4((lit + hot * i.fog_k) * a, a * mix(1.0, 0.8, smoothstep(0.5, 0.9, heat)));
  }

  if (i.kind < 1.5) {
    // Turbulent HDR fireball / muzzle glow / spark (triggers soft physical bloom).
    if (r >= 1.0) {
      discard;
    }
    let cr = cos(rot);
    let sr = sin(rot);
    let ruv = vec2(i.uv.x * cr - i.uv.y * sr, i.uv.x * sr + i.uv.y * cr);
    var rr = r;
    if (i.fxm.z > 0.0) {
      // A flash: tongues of light reaching out unevenly.
      let e = ruv / max(r, 1e-3);
      let k = textureSampleLevel(t_noise, s_rep, e * 0.24 + vec2(seed * 5.1, seed * 2.9), 0.0).g;
      rr = min(r / mix(1.0, 0.34 + 0.95 * smoothstep(0.3, 0.72, k), i.fxm.z), 1.0);
    }
    let q = 1.0 - rr;
    let hot = q * q * q * q * (1.0 - age * 0.6);
    let core = q * q * (1.0 - r * r);
    // Boost incandescent centre into linear HDR for cinematic bloom.
    let col_hdr = i.col.rgb * (1.65 + 3.2 * hot) + vec3(0.9, 0.7, 0.35) * hot * i.col.r * 0.9;
    return vec4(col_hdr * core * i.fog_k, i.col.a * core);
  }

  if (i.kind < 2.5) {
    // A tracer or a spark: brightest at the head, with a tail when it flies.
    let tail = mix(smoothstep(1.0, 0.35, abs(i.uv.y)), smoothstep(-1.0, 0.75, i.uv.y) * smoothstep(1.0, 0.88, i.uv.y), i.fxm.z);
    let x = 1.0 - abs(i.uv.x);
    let a = x * x * tail * tail;
    let core = smoothstep(0.55, 1.0, x) * tail;
    return vec4((i.col.rgb * (2.6 * a) + vec3(dot(i.col.rgb, vec3(0.6))) * core * a) * i.fog_k, i.col.a * a);
  }

  if (i.kind < 3.5) {
    // Crisp expanding blast shockwave ring with subtle turbulent wisp variation.
    let n = textureSampleLevel(t_noise, s_rep, i.uv * 0.65 + vec2(seed * 4.7, seed * 2.3), 0.0).r;
    let a = smoothstep(0.62, 0.85, r) * smoothstep(1.0, 0.89, r) * (0.65 + 0.55 * n);
    return vec4(i.col.rgb * (1.35 * a), i.col.a * a);
  }

  if (i.kind < 4.5) {
    // Additive ground blast flash with smooth cubic falloff (no hard disc border).
    let q = max(1.0 - r, 0.0);
    let a = q * q * q;
    return vec4(i.col.rgb * (2.2 * a), 0.0);
  }

  if (i.kind < 5.5) {
    // A crater: a dark bowl, a lip of thrown-up earth, soot streaked outwards.
    if (r >= 1.0) {
      discard;
    }
    let cr = cos(rot);
    let sr = sin(rot);
    let ruv = vec2(i.uv.x * cr - i.uv.y * sr, i.uv.x * sr + i.uv.y * cr);
    let e = ruv / max(r, 1e-3);
    // Streaks: noise read round a circle, so it has no seam.
    let rays = textureSampleLevel(t_noise, s_rep, e * (0.62 + r * 0.05) + vec2(seed * 3.1, seed * 1.7), 0.0).g;
    let n = textureSampleLevel(t_noise, s_rep, ruv * 0.55 + vec2(seed * 6.3, seed * 4.1), 0.0);
    let rr = r + (n.r - 0.5) * 0.30 + (0.5 - rays) * 0.55 * smoothstep(0.22, 0.75, r);
    // Where a fire went over it there is no crater, only ground burnt black in
    // the middle and grey with ash round that.
    let burnt = i.fxm.z;
    let soot = smoothstep(1.0, mix(0.20, 0.62, burnt), rr);
    // Never a true circle: thrown further one way than another.
    let lob = textureSampleLevel(t_noise, s_rep, e * 0.21 + vec2(seed * 2.3, seed * 8.7), 0.0).g;
    let rl = r * mix(0.66, 1.45, lob);
    let pit = (1.0 - burnt) * (1.0 - smoothstep(0.10, 0.30, rl + (n.g - 0.5) * 0.18));
    // The lip is thrown up in heaps, never a whole ring.
    let heaps = smoothstep(0.38, 0.62, textureSampleLevel(t_noise, s_rep, e * 0.33 + vec2(seed * 9.1, seed * 4.7), 0.0).r);
    let lip = heaps * (1.0 - burnt) * smoothstep(0.17, 0.28, rl + (n.g - 0.5) * 0.18) * smoothstep(0.52, 0.28, rl + (n.r - 0.5) * 0.3);
    let a = max(soot * sqrt(soot) * (0.72 + 0.5 * n.b), pit) * i.col.a * smoothstep(1.0, 0.8, r) * mix(1.0, 0.55 + 0.4 * n.g, burnt);
    if (a < 0.005) {
      discard;
    }
    // World-space concave bowl + raised outer rim normal (quad lies flat in XZ).
    let dir2 = i.uv / max(r, 1e-3);
    let slope = 1.3 * lip * smoothstep(0.40, 0.27, r) * -1.0 + 1.1 * lip * smoothstep(0.27, 0.40, r) - 0.9 * pit * smoothstep(0.04, 0.2, r);
    let cn = normalize(vec3(dir2.x * slope + (n.r - 0.5) * 0.9, 1.0, dir2.y * slope + (n.g - 0.5) * 0.9));
    let ndl = max(dot(cn, g.sun.xyz), 0.0);
    let dirt_c = g.env_gnd.rgb * 0.30 + vec3(0.075, 0.062, 0.048);
    let char_c = vec3(0.031, 0.026, 0.022);
    var alb = mix(char_c, dirt_c, lip * (0.15 + 0.6 * n.b));
    alb = mix(alb, char_c * 0.55, pit) * (0.7 + 0.6 * n.a);
    alb = mix(alb, vec3(0.19, 0.18, 0.158), burnt * smoothstep(0.18, 0.44, rr) * (0.5 + 0.5 * n.g));
    // The middle of burnt ground lies in the shade of what burnt there.
    var sh = i.lit_sh;
    if (burnt > 0.5) {
      let at = i.w.xz + i.uv * i.cells.x * 0.5;
      sh = shadow_point(vec3(at.x, relief_h(at) + 0.15, at.y)) * clouds(vec3(at.x, i.w.y, at.y));
    }
    // Fires and street lamps shine on it too, or by night it is a black hole.
    var lit = alb * (g.sun_col.rgb * ndl * sh / PI + mix(g.hemi_gnd.rgb, g.hemi_sky.rgb, cn.y * 0.5 + 0.5) / PI + i.glow * 0.45) * mix(1.0, 0.5, pit);
    // A few embers in the bowl, gone within seconds.
    let fresh = 1.0 - smoothstep(0.0, mix(0.018, 0.11, burnt), age);
    lit += burning(min(fresh * (n.b * n.g * 2.6 - 0.72), 0.42) * mix(smoothstep(0.34, 0.1, rl), smoothstep(0.85, 0.4, rr), burnt)) * 0.3;
    return vec4((lit * i.fog_k + i.fog_c) * a, a);
  }

  if (i.kind < 6.5) {
    let q = max(1.0 - r * r, 0.0);
    return i.col * (q * q);
  }
  if (i.kind < 7.5) {
    // A windblown leaf: pointed at both ends.
    let a = 1.0 - smoothstep(0.7, 1.0, abs(i.uv.x) + i.uv.y * i.uv.y);
    return i.col * a;
  }
  if (i.kind > 23.5) {
    return struck_wall(i);
  }
  if (i.kind > 22.5) {
    // Brightest at its lamp; thins out from there, and has no edge anywhere.
    let y = i.uv.y * 0.5 + 0.5;
    let e = i.uv.x * 2.0 / mix(i.book.x, i.fxm.x, y);
    let b = exp(-e * e * 3.2) * (1.0 - smoothstep(0.55, 1.0, abs(e))) * pow(1.0 - y, 1.5) * (1.0 + 2.6 * exp(-y * 13.0));
    return vec4(i.col.rgb * b * i.fog_k, 0.0);
  }
  if (i.kind > 20.5 && i.kind < 21.5) {
    return rotor_disc(i);
  }
  if (i.kind > 19.5) {
    // Dust racing out along the ground, or churned round under a rotor.
    if (r >= 1.0) {
      discard;
    }
    let e = i.uv / max(r, 1e-3);
    let sw = i.fxm.x * r;
    let q = vec2(e.x * cos(sw) - e.y * sin(sw), e.x * sin(sw) + e.y * cos(sw));
    let flow = i.fxm.z;
    // Streaks along the flow, read round a circle so they have no seam, broken by lumps.
    var n1 = textureSampleLevel(t_noise, s_rep, q * (0.30 + 0.05 * r) + vec2(seed * 4.7, seed * 2.3) - e * flow * 0.05, 0.0).g;
    var n2 = textureSampleLevel(t_noise, s_rep, q * (r * 0.5 - flow) * 0.55 + vec2(seed * 2.1, seed * 5.9), 0.0).r;
    // Foam (y below 0) thins out to the rim, so the patches of a wake run together.
    // Below -1 it is a ring running out.
    let foam = i.fxm.y < 0.0;
    let ring = i.fxm.y < -0.9;
    if (foam && !ring) {
      // It lies in lumps and strands with no middle to them.
      let m = textureSampleLevel(t_noise, s_rep, i.uv * 0.33 + vec2(seed * 4.7, seed * 2.3), 0.0);
      n1 = m.g;
      n2 = textureSampleLevel(t_noise, s_rep, i.uv * 0.85 + (m.rb - 0.5) * 0.12 + vec2(seed * 2.1, seed * 5.9), 0.0).r;
    }
    let n = n1 * 0.55 + n2 * 0.45;
    let edge = r + (0.5 - n1) * select(0.35, 0.8, foam && !ring);
    let gap = select(i.fxm.y, -1.0 - i.fxm.y, ring) * 0.62;
    let body = smoothstep(0.98, select(0.44, select(0.1, 0.5, ring), foam), edge) * smoothstep(gap, gap + select(0.3, 0.42, ring), r + 0.08);
    // A ring of foam stays whole, thicker here and thinner there.
    var a = clamp(body * mix(smoothstep(0.16, 0.62, n), 1.0, select(0.0, 0.45, ring)) * 1.15, 0.0, 1.0) * i.col.a;
    if (foam) {
      // Lace: it breaks up into strands as it thins.
      let lace = textureSampleLevel(t_noise, s_rep, i.uv * select(0.42, 1.05, ring) + vec2(seed * 3.3, seed * 7.7) + (n2 - 0.5) * 0.06, 0.0);
      a *= smoothstep(0.66 - 0.55 * body, 1.0 - 0.45 * body, lace.g * 0.6 + lace.b * 0.55) * smoothstep(1.0, 0.75, r);
    }
    let hump = (n - 0.5) * select(2.2, 1.0, foam);
    let lift = clamp(0.62 + dot(i.uv, g.sun.xz) * 0.35 * body + hump * 0.45, 0.1, 1.3);
    let alb = srgb_dec(i.col.rgb);
    let lit = alb * (g.sun_col.rgb * lift * i.lit_sh + g.hemi_sky.rgb * 0.9) / PI + alb * i.glow * 0.35 * mix(1.0, 0.4, r);
    return vec4((lit * i.fog_k + i.fog_c) * a, a);
  }
  if (i.kind > 18.5) {
    // A tumbling lump: a rough polygon with lit facets.
    let ang = atan2(i.uv.y, i.uv.x) + rot;
    let sides = 5.0 + floor(seed * 3.0);
    let w = ang / 6.2831853 * sides;
    let id = floor(w + 0.5);
    let bite = 0.62 + 0.34 * fract(sin((id - sides * floor(id / sides)) * 12.9 + seed * 78.2) * 43758.5);
    let edge = r * cos((w - id) * 6.2831853 / sides) / bite;
    let a = smoothstep(1.0, 0.86, edge) * i.col.a;
    if (a < 0.01) {
      discard;
    }
    let facet = fract(sin((id - sides * floor(id / sides)) * 7.7 + seed * 31.7 + floor(rot * 1.6)) * 9137.3);
    let alb = srgb_dec(i.col.rgb);
    let lit = alb * (g.sun_col.rgb * (0.15 + 0.95 * facet) * i.lit_sh + g.hemi_sky.rgb) / PI + alb * i.glow * 0.4;
    let hot = burning(i.fxm.z * (1.15 - 0.5 * edge) - age * 0.7);
    return vec4(((lit + hot) * i.fog_k + i.fog_c) * a, a);
  }
  if (i.kind > 17.5) {
    // A length of rocket trail: a rope of smoke, lit along its side.
    let x = i.uv.x;
    let n = textureSampleLevel(t_noise, s_rep, vec2(x * 0.16 + seed, i.w.x), 0.0);
    let m = textureSampleLevel(t_noise, s_rep, vec2(x * 0.07 + seed * 3.0, i.w.x * 0.37), 0.0);
    // The rope wavers inside its strip and is lumpy along its length.
    let y = x * 1.3 + (m.g - 0.5) * 1.1;
    let body = max(1.0 - y * y, 0.0) * smoothstep(1.0, 0.7, abs(x));
    let join = 1.0 - smoothstep(2.0 / i.fxm.x - 1.0, 1.0, abs(i.uv.y));
    let a = clamp(smoothstep(0.02, 0.95, body - (0.66 - n.g) * 1.35) * i.col.a * join, 0.0, 1.0);
    if (a < 0.004) {
      discard;
    }
    let nz = sqrt(max(body, 0.02));
    let ndl = clamp((x * i.sun_b.x + nz * i.sun_b.z) * 0.6 + 0.42 + (n.r - 0.5) * 0.9, 0.05, 1.2);
    let alb = srgb_dec(i.col.rgb);
    let lit = alb * (g.sun_col.rgb * ndl * i.lit_sh + mix(g.hemi_gnd.rgb, g.hemi_sky.rgb, 0.7)) / PI + alb * i.glow * 0.4;
    return vec4((lit * i.fog_k + i.fog_c) * a, a);
  }
  if (i.kind > 10.5) {
    if (r >= 1.0) {
      discard;
    }
    let n = textureSampleLevel(t_noise, s_rep, i.uv * 0.7 + vec2(seed * 4.7, seed * 2.3), 0.0).r;
    var a = 0.0;
    if (i.kind < 11.5) {
      // A bright lip with dust dragged along behind it, uneven all round and
      // never a drawn line.
      let q = r + (n - 0.5) * 0.10;
      let lip = smoothstep(0.72, 0.89, q) * smoothstep(0.99, 0.89, q) * smoothstep(1.0, 0.94, r);
      let wake = smoothstep(0.3, 0.88, r) * smoothstep(1.0, 0.86, r);
      a = lip * smoothstep(0.15, 0.7, n) + wake * wake * 0.5 * smoothstep(0.25, 0.75, n);
    } else {
      a = pow(smoothstep(0.45, 0.92, r), 3.0) * smoothstep(1.0, 0.89, r) * (0.6 + 0.6 * n);
      // It thins out before the ground cuts it off.
      a *= smoothstep(0.0, 0.45, i.uv.y);
    }
    a = clamp(a, 0.0, 1.0) * i.col.a;
    let lit = srgb_dec(i.col.rgb) * (g.sun_col.rgb * 0.85 * mix(0.35, 1.0, i.lit_sh) + g.hemi_sky.rgb) / PI;
    return vec4((lit * i.fog_k + i.fog_c) * a, a);
  }
  if (i.kind > 8.5) {
    // Glint (diamond dust / ember sparkle).
    let q = max(1.0 - r, 0.0);
    return i.col * (q * q);
  }
  // Wisp (windblown snow / dust ribbon).
  let n = textureSampleLevel(t_noise, s_rep, vec2(i.uv.x * 0.4 + seed * 0.37, i.uv.y * 0.07 + seed * 0.11), 0.0).r;
  let a = smoothstep(1.0, 0.1, r) * clamp(0.2 + 1.4 * n, 0.0, 1.0);
  return i.col * a;
}
