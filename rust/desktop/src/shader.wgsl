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
  hemi_sky: vec4<f32>, // colour * intensity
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
  leaf_a: vec4<f32>,   // fallen-leaf colours (linear)
  leaf_b: vec4<f32>,
  heat: array<vec4<f32>, 16>,
  heat_n: vec4<f32>,   // x: heat count, y: taa_blend, z: refl_enabled, w: clip_y
  lights: array<vec4<f32>, 32>,    // xyz = world pos, w = radius
  light_col: array<vec4<f32>, 32>, // rgb = linear hdr color * intensity
  light_n: vec4<f32>,  // x: light count, y: target_w, z: target_h, w: cam_dist
  grass_cfg: vec4<f32>, // x: origin_x, y: origin_z, z: step, w: enabled (0/1)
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
@group(0) @binding(15) var t_ta: texture_2d<f32>;
@group(0) @binding(16) var t_trail: texture_2d<f32>;
@group(0) @binding(17) var t_drift: texture_2d<f32>;
@group(0) @binding(18) var t_refl: texture_2d<f32>;
@group(0) @binding(19) var t_shadow_far: texture_depth_2d;

var<private> SURF_S: array<f32, 11> = array<f32, 11>(0.26, 0.42, 0.2, 0.3, 0.36, 0.42, 0.2, 0.17, 0.33, 0.25, 0.5);
const PI: f32 = 3.14159265;

/* ---------- shared ---------- */

fn h31(q: vec3<f32>) -> f32 {
  var p = fract(q * 0.3183099 + 0.1);
  p = p * 17.0;
  return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
}
fn vn3(x: vec3<f32>) -> f32 {
  let i = floor(x);
  var f = fract(x);
  f = f * f * (3.0 - 2.0 * f);
  return mix(
    mix(mix(h31(i), h31(i + vec3(1.0, 0.0, 0.0)), f.x), mix(h31(i + vec3(0.0, 1.0, 0.0)), h31(i + vec3(1.0, 1.0, 0.0)), f.x), f.y),
    mix(mix(h31(i + vec3(0.0, 0.0, 1.0)), h31(i + vec3(1.0, 0.0, 1.0)), f.x), mix(h31(i + vec3(0.0, 1.0, 1.0)), h31(i + vec3(1.0, 1.0, 1.0)), f.x), f.y),
    f.z);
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
// whose ACES-tonemapped output matches that sRGB colour seamlessly.
fn srgb_to_hdr(s: vec3<f32>) -> vec3<f32> {
  let y = min(srgb_dec(s), vec3(0.95));
  let u = (0.433 * y + sqrt(max(0.1875 * y * y + 0.952 * y * (1.0 - 0.984 * y), vec3(0.0))))
    / max(2.0 * (1.0 - 0.984 * y), vec3(0.05));
  return u * 0.6 / max(g.sun.w, 0.1);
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

// 2-Cascade CSM soft shadows: tight 4096x4096 near cascade (12-tap IGN Vogel PCF)
// seamlessly cross-fading into wide 2048x2048 far mountain/ridge cascade (4-tap PCF).
fn shadow_far(wp: vec3<f32>, n: vec3<f32>, frag_xy: vec2<f32>) -> f32 {
  let slope = 1.0 - clamp(dot(n, g.sun.xyz), 0.0, 1.0);
  let biased = wp + n * (0.14 + 0.28 * slope) + g.sun.xyz * 0.08;
  let c = g.svp_far * vec4(biased, 1.0);
  let p = c.xyz / c.w;
  let uv = vec2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
  if (uv.x < 0.0 || uv.y < 0.0 || uv.x > 1.0 || uv.y > 1.0 || p.z > 1.0) {
    return 1.0;
  }
  let texel = 1.0 / f32(textureDimensions(t_shadow_far).x);
  let rot = ign(frag_xy) * 6.2831853;
  let rad = 1.75 * texel;
  let z = p.z - (0.00055 + 0.00075 * slope);
  var s = 0.0;
  for (var k = 0; k < 4; k++) {
    let a = rot + f32(k) * 1.5707963;
    s += textureSampleCompareLevel(t_shadow_far, s_cmp, uv + vec2(cos(a), sin(a)) * rad, z);
  }
  let edge = smoothstep(0.0, 0.05, min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y)));
  return mix(1.0, s * 0.25, edge);
}

fn shadow(wp: vec3<f32>, n: vec3<f32>, frag_xy: vec2<f32>) -> f32 {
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
  let rot = ign(frag_xy) * 6.2831853;
  let radius = 1.95 * texel;
  let z = p.z - (0.00036 + 0.00050 * slope);
  var s = 0.0;
  for (var k = 0; k < 12; k++) {
    let fk = f32(k);
    let r = sqrt((fk + 0.5) / 12.0) * radius;
    let th = fk * 2.3999632 + rot;
    s += textureSampleCompareLevel(t_shadow, s_cmp, uv + vec2(cos(th), sin(th)) * r, z);
  }
  let sh_near = s / 12.0;
  if (m_near < 0.14) {
    let sh_f = shadow_far(wp, n, frag_xy);
    return mix(sh_f, sh_near, smoothstep(0.0, 0.14, m_near));
  }
  return sh_near;
}

// Real-time PBR dynamic point lights (explosions, muzzle flashes, tracers,
// burning wrecks, and warm town streetlamps).
fn point_lights(wp: vec3<f32>, n: vec3<f32>, v: vec3<f32>, albedo: vec3<f32>, rough: f32, metal: f32) -> vec3<f32> {
  let cnt = min(u32(g.light_n.x), 32u);
  if (cnt == 0u) {
    return vec3(0.0);
  }
  let diff = albedo * (1.0 - metal);
  let f0 = mix(vec3(0.04), albedo, metal);
  let a = max(rough * rough, 0.02);
  let a2 = a * a;
  let ndv = max(dot(n, v), 1e-3);
  var acc = vec3(0.0);
  for (var k = 0u; k < cnt; k++) {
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
  return acc;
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

// Physically balanced PBR lighting: Lambert + GGX sun, hemisphere fill,
// and energy-conserving diffuse/specular sky environment IBL.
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
  var col = (diff / PI + f * d * vis) * g.sun_col.rgb * ndl * sh;
  // Hemisphere fill (cool sky above, warm/earthy bounce below).
  col += diff * mix(g.hemi_gnd.rgb, g.hemi_sky.rgb, n.y * 0.5 + 0.5) / PI;
  // Energy-conserving diffuse environment IBL (divided by PI so bright
  // snow & buildings keep tonal separation and rich directional shadows).
  let up = mix(g.env_hor.rgb, g.env_top.rgb, clamp(n.y, 0.0, 1.0));
  let env = select(up, mix(g.env_hor.rgb, g.env_gnd.rgb, clamp(-n.y * 3.0, 0.0, 1.0)), n.y < 0.0);
  col += diff * env * (env_int / PI);
  // Glossy specular environment reflection (strongest on steel/paint/ice/wet surfaces).
  let r = reflect(-v, n);
  let envr = select(mix(g.env_hor.rgb, g.env_top.rgb, clamp(r.y, 0.0, 1.0)), g.env_gnd.rgb, r.y < 0.0);
  let fe = f0 + (max(vec3(1.0 - rough), f0) - f0) * pow(1.0 - ndv, 5.0);
  col += fe * envr * env_int * (1.0 - rough * 0.72) * 0.85;
  return col;
}

// Sky as a finished surface mirrors it: haze over the horizon, a dark line of
// land under it, the glow round the sun, all blurred by roughness.
fn mirror_sky(r: vec3<f32>, rough: f32, sh: f32) -> vec3<f32> {
  let k = mix(0.03, 0.55, rough);
  let sky = mix(g.env_hor.rgb * 1.12, g.env_top.rgb, pow(clamp(r.y, 0.0, 1.0), 0.6));
  var c = mix(g.env_gnd.rgb * 0.6, sky, smoothstep(-k, k, r.y));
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
  var col = (diff / PI + f * (a2 / (PI * dd * dd)) * vis) * g.sun_col.rgb * ndl * sh;
  col += diff * mix(g.hemi_gnd.rgb, g.hemi_sky.rgb, n.y * 0.5 + 0.5) / PI;
  let up = mix(g.env_hor.rgb, g.env_top.rgb, clamp(n.y, 0.0, 1.0));
  col += diff * select(up, mix(g.env_hor.rgb, g.env_gnd.rgb, clamp(-n.y * 3.0, 0.0, 1.0)), n.y < 0.0) * (0.92 / PI);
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
// Finishes worked out per pixel instead of painted (vertex kinds 14 and up, see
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
  let blot = fb3(p * 1.7 + 4.0) - 0.5;
  switch (kind) {
    // Satin metallic paint: fine flake under a light coat.
    case 14u: {
      let fl = h31(floor(p * 640.0) + 0.5) - 0.5;
      o.col = c0 * (1.0 + fl * 0.22 * near + blot * 0.05);
      o.rough = rough0 + fl * 0.14 * near + blot * 0.05;
      o.coat = 0.3;
    }
    // Carbon composite: 2x2 twill, darker and shinier by turns.
    case 15u: {
      let w = floor(q * 190.0);
      let tw = step(1.5, (w.x + w.y) - 4.0 * floor((w.x + w.y) * 0.25)) - 0.5;
      o.col = c0 * (1.0 + tw * 0.5 * near + blot * 0.18);
      o.rough = clamp(rough0 - tw * 0.16 * near + blot * 0.1, 0.12, 1.0);
      o.coat = 0.35;
    }
    // Lacquer and dark glass.
    case 16u: {
      o.coat = 1.0;
    }
    // Solar cells under glass: gridlines and busbars.
    case 17u: {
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
    case 18u: {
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
    case 19u: {
      let f = fract(q.y / 0.034);
      let k = clamp(1.0 - px / 0.012, 0.0, 1.0);
      let gap = smoothstep(0.52, 0.62, f) * (1.0 - smoothstep(0.93, 1.0, f));
      o.col = c0 * mix(0.6, mix(1.15, 0.12, gap), k);
      o.bump = vec3(0.0, (0.35 - f) * 0.9 * k * (1.0 - gap), 0.0);
    }
    // Soft black polymer and knitted joint covers.
    case 20u: {
      let k = fract((q + vec2(0.0, 0.5) * floor(q.x * 260.0)) * 260.0) - 0.5;
      o.col = c0 * (1.0 + (0.35 - length(k)) * 0.5 * near + blot * 0.12);
      o.rough = clamp(rough0 + blot * 0.1, 0.3, 1.0);
    }
    // Matt military coat: orange-peel, scuffs, a little sun fade.
    default: {
      let gr = vn3(p * 340.0) - 0.5;
      let fade = smoothstep(0.35, 0.8, fb3(p * 0.9 + 9.0));
      let scuff = smoothstep(0.7, 0.86, vn3(p * vec3(21.0, 60.0, 21.0))) * smoothstep(0.5, 0.75, vn3(p * 2.7 + 6.0)) * mid;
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
  let c = textureSampleLevel(t_noise, s_rep, q * 0.7 + wind * 0.3 + vec2(0.13, 0.29), 0.0).b;
  let n = a * 0.6 + b * 0.3 + c * 0.1;
  let t = 1.0 - g.cloud.x;
  let k = smoothstep(t * 0.9 + 0.05 - 0.07, t * 0.9 + 0.05 + 0.09, n);
  return 1.0 - k * g.cloud.y;
}

fn lumi(c: vec3<f32>) -> f32 {
  return dot(c, vec3(0.2126, 0.7152, 0.0722));
}

// Linear HDR atmospheric haze, distance fog with sun in-scattering, and fog of war.
// Tone mapping, sRGB conversion and map colour grade run once in blit.wgsl.
fn finish(c: vec3<f32>, depth: f32, fow_k: f32, wp: vec3<f32>) -> vec3<f32> {
  var o = max(c, vec3(0.0));
  let view_dir = normalize(wp - g.eye.xyz);
  let sun_scat = pow(max(dot(view_dir, g.sun.xyz), 0.0), 5.0);
  // Mist pools in the low ground and thickens with distance.
  if (g.haze.w > 0.0) {
    let n = textureSampleLevel(t_noise, s_rep, wp.xz * 0.006 + vec2(g.eye.w * 0.002, 0.0), 0.0).g;
    let low = smoothstep(4.5, -0.5, wp.y) * (0.55 + 0.45 * n);
    let far = smoothstep(65.0, 420.0, depth);
    let hz_col = srgb_to_hdr(g.haze.rgb) + g.sun_col.rgb * 0.025 * sun_scat;
    o = mix(o, hz_col, clamp(g.haze.w * (low * 0.5 + far * 0.55), 0.0, 0.78));
  }
  let fog_k = smoothstep(g.fog.w, g.misc.x, depth);
  if (fog_k > 0.001) {
    let fog_col = srgb_to_hdr(g.fog.rgb) + g.sun_col.rgb * 0.035 * sun_scat;
    o = mix(o, fog_col, fog_k);
  }
  // Fog of war darkens and remembers without blacking the map out: ground
  // never scouted reads as a dim, cold relief map; ground scouted before
  // keeps its shapes and buildings, greyed and dimmed (what you remember,
  // not what is there now); only what is in sight has full colour.
  // fow_k is the raw grid value: 0 never seen, ~0.41 seen before, 1 in sight.
  let k = clamp(fow_k, 0.0, 1.0);
  if (k < 0.995) {
    let mem = smoothstep(0.02, 0.4, k);
    let vis = smoothstep(0.43, 0.97, k);
    let grey = mix(vec3(lumi(o)), o, mix(0.25, 0.5, mem)) * vec3(0.86, 0.93, 1.07);
    let dim = grey * mix(0.16, 0.42, mem);
    o = mix(dim, o, vis);
  }
  return o;
}

fn fow_at(xz: vec2<f32>) -> f32 {
  let uv = clamp(xz * g.misc.y + 0.5, vec2(0.0), vec2(1.0));
  return textureSampleLevel(t_fow, s_clamp, uv, 0.0).r;
}

/* ---------- loose ground cover: leaf litter, drifting snow and sand, tracks ---------- */

const WIND: vec2<f32> = vec2<f32>(-0.872, -0.49);
const GUST_SPEED: f32 = 6.5;

fn leaf_sheet(p: vec2<f32>, cells: f32, seed: f32, amount: f32, px: f32) -> vec4<f32> {
  let ga = seed * 2.4;
  let bend = textureSampleLevel(t_noise, s_rep, p * 0.037 + seed * 0.21, 0.0).rg - 0.5;
  let q = vec2(p.x * cos(ga) - p.y * sin(ga), p.x * sin(ga) + p.y * cos(ga)) * cells + seed * 17.3 + bend * 2.2;
  let id = floor(q);
  let r1 = h31(vec3(id, seed));
  let r2 = h31(vec3(id, seed + 3.7));
  let r3 = h31(vec3(id, seed + 8.1));
  let f = fract(q) - 0.5 - (vec2(r2, h31(vec3(id, seed + 5.3))) - 0.5) * 0.3;
  let a = r1 * 6.2832;
  let u = vec2(f.x * cos(a) - f.y * sin(a), f.x * sin(a) + f.y * cos(a));
  let d = abs(u.x) / 0.17 + (u.y / 0.34) * (u.y / 0.34);
  let shape = 1.0 - smoothstep(0.7, 1.0, d);
  let rib = 1.0 - 0.3 * (1.0 - smoothstep(0.0, 0.035, abs(u.x)));
  var c = mix(g.leaf_a.rgb, g.leaf_b.rgb, smoothstep(0.25, 0.75, r2));
  c = mix(c, (g.leaf_a.rgb + g.leaf_b.rgb) * 0.28 + vec3(0.05, 0.02, 0.0), step(0.72, r3));
  c = c * (0.6 + 0.7 * r1) * rib;
  let here = step(r3 * 0.999, amount);
  let far = smoothstep(0.3, 0.75, px * cells);
  let flat_c = mix(g.leaf_a.rgb, g.leaf_b.rgb, 0.5) * 0.85;
  return vec4(mix(c, flat_c, far), mix(shape * here, amount * 0.5, far));
}

fn gust_at(p: vec2<f32>) -> f32 {
  let along = dot(p, WIND) - g.eye.w * GUST_SPEED;
  let across = dot(p, vec2(-WIND.y, WIND.x));
  let n = textureSampleLevel(t_noise, s_rep, vec2(along / 420.0, across / 700.0), 0.0).r;
  return smoothstep(0.4, 0.68, n);
}

fn drift_veins(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> f32 {
  let t = g.eye.w;
  let along = dot(p, WIND);
  let across = dot(p, vec2(-WIND.y, WIND.x));
  let da = vec2(dot(dx, WIND), dot(dx, vec2(-WIND.y, WIND.x)));
  let db = vec2(dot(dy, WIND), dot(dy, vec2(-WIND.y, WIND.x)));
  let s1 = vec2(0.012, 0.085);
  let s2 = vec2(0.021, 0.16);
  let a = textureSampleGrad(t_noise, s_rep, vec2(along - t * 7.5, across) * s1, da * s1, db * s1).r;
  let b = textureSampleGrad(t_noise, s_rep, vec2(along - t * 11.0, across + 37.0) * s2, da * s2, db * s2).g;
  let c = textureSampleGrad(t_noise, s_rep, vec2(along - t * 4.0, across - 11.0) * 0.006, da * 0.006, db * 0.006).b;
  return smoothstep(0.5, 0.86, a * 0.6 + b * 0.4 + (c - 0.5) * 0.5);
}

struct Ground {
  col: vec3<f32>,
  rough: f32,
  rut_bump: vec2<f32>,
};

fn ground_cover(col0: vec3<f32>, rough0: f32, wp: vec3<f32>, sp: vec4<f32>, dx: vec2<f32>, dy: vec2<f32>, n_lo: f32, n_hi: f32, v: vec3<f32>) -> Ground {
  var o: Ground;
  o.col = col0;
  o.rough = rough0;
  o.rut_bump = vec2(0.0);
  let kind = g.cover.x;
  let p = wp.xz;
  let uv0 = clamp(p * g.misc.y + 0.5, vec2(0.0), vec2(1.0));
  // 3-step shallow parallax offset on vehicle tracks so deep tank ruts visibly sink
  // below the snow/sand surface as the camera orbits.
  let v_off = v.xz / max(v.y, 0.35) * g.misc.y * 0.24;
  var uv = uv0;
  var trail = textureSampleLevel(t_trail, s_clamp, uv, 0.0);
  if (trail.r > 0.02 && (kind < 1.5 || (kind >= 2.5 && kind < 3.5))) {
    for (var s = 0; s < 3; s++) {
      let depth_k = trail.r * 0.33;
      uv = clamp(uv0 - v_off * depth_k, vec2(0.0), vec2(1.0));
      trail = textureSampleLevel(t_trail, s_clamp, uv, 0.0);
    }
  }
  let tr = trail.r;
  let e = 1.6 * g.misc.y;
  let tr_x = textureSampleLevel(t_trail, s_clamp, uv + vec2(e * 0.55, 0.0), 0.0).r
    - textureSampleLevel(t_trail, s_clamp, uv - vec2(e * 0.55, 0.0), 0.0).r;
  let tr_z = textureSampleLevel(t_trail, s_clamp, uv + vec2(0.0, e * 0.55), 0.0).r
    - textureSampleLevel(t_trail, s_clamp, uv - vec2(0.0, e * 0.55), 0.0).r;
  let wide = (trail.g * 2.0 + textureSampleLevel(t_trail, s_clamp, uv + vec2(e, 0.0), 0.0).g + textureSampleLevel(t_trail, s_clamp, uv - vec2(e, 0.0), 0.0).g
    + textureSampleLevel(t_trail, s_clamp, uv + vec2(0.0, e), 0.0).g + textureSampleLevel(t_trail, s_clamp, uv - vec2(0.0, e), 0.0).g) / 6.0;
  let worn = smoothstep(0.05, 0.7, wide) * (1.0 - max(sp.b, sp.a)) * smoothstep(0.05, 0.5, wp.y) * (0.75 + 0.5 * n_hi);
  let pressed = smoothstep(0.06, 0.5, tr);
  let lip = smoothstep(0.01, 0.07, tr) * (1.0 - smoothstep(0.07, 0.22, tr));
  let dry = smoothstep(0.05, 0.5, wp.y) * (1.0 - sp.g * 0.8);
  let paved = max(sp.b, sp.a);
  let amt = g.cover.y;
  let bank = textureSampleLevel(t_drift, s_clamp, uv, 0.0).r;
  let px = max(length(dx), length(dy));
  if (kind < 0.5) {
    o.col = col0 * (1.0 - 0.14 * pressed * (1.0 - paved) * dry);
    o.col = mix(o.col, dot(o.col, vec3(0.33)) * vec3(1.02, 0.9, 0.74), worn * 0.4);
    o.rut_bump = vec2(tr_x, tr_z) * 0.35 * (1.0 - paved) * dry;
  } else if (kind < 1.5) {
    // Snow: calibrated luminous powder drifts, blue ice-shadow tracks with tactile rut walls.
    let g1 = gust_at(p);
    let veins = drift_veins(p, dx, dy) * (0.35 + 0.65 * g1) * amt * dry;
    let drifted = smoothstep(0.15, 0.6, bank * (0.6 + 0.8 * n_hi)) * dry;
    o.col = mix(o.col, vec3(0.75, 0.80, 0.87), drifted * 0.72 * (1.0 - pressed));
    o.col = mix(o.col, vec3(0.83, 0.87, 0.93), veins * 0.62 * (1.0 - pressed * 0.7));
    let rut = pressed * (1.0 - paved * 0.55) * dry * (0.8 + 0.4 * n_hi);
    o.col = mix(o.col, o.col * vec3(0.46, 0.56, 0.75), rut * 0.82);
    o.col = o.col + vec3(0.06, 0.065, 0.075) * lip * dry;
    o.rough = mix(o.rough, 0.26, rut * 0.62);
    o.col = mix(o.col, mix(col0, vec3(0.48, 0.53, 0.62), 0.62) * 0.82, worn * 0.44);
    o.rut_bump = vec2(tr_x, tr_z) * 0.75 * (1.0 - paved * 0.6) * dry;
  } else if (kind < 2.5) {
    let g1 = gust_at(p);
    let ragged = bank * (0.55 + 0.9 * n_hi) + (n_lo - 0.5) * 0.12;
    let heap = smoothstep(0.16, 0.5, ragged - g1 * 0.05) * dry;
    let along = dot(p, WIND);
    let across = dot(p, vec2(-WIND.y, WIND.x));
    let row = textureSampleLevel(t_noise, s_rep, vec2(along * 0.006, across * 0.055), 0.0).g;
    let strays = (0.03 + 0.3 * smoothstep(0.62, 0.8, row)) * dry * (1.0 - paved * 0.5) * amt;
    var amount = max(heap, strays) * (1.0 - pressed) * (1.0 - worn * 0.75);
    o.col = mix(o.col, dot(o.col, vec3(0.33)) * vec3(1.02, 0.9, 0.74), worn * 0.4);
    amount = clamp(amount + lip * 0.55 * dry * max(heap, 0.3), 0.0, 1.0);
    o.col = mix(o.col, mix(o.col, g.leaf_b.rgb, 0.35) * vec3(0.62, 0.5, 0.4), heap * (1.0 - pressed) * 0.6);
    o.col = o.col * (1.0 - 0.12 * pressed * (1.0 - paved));
    var acc = vec4(0.0);
    for (var k = 0; k < 4; k++) {
      let cells = 1.25 + f32(k) * 0.5;
      let sh = leaf_sheet(p, cells, f32(k) + 1.0, amount, px);
      acc = vec4(mix(acc.rgb, sh.rgb, sh.a), max(acc.a, sh.a));
    }
    let run = leaf_sheet(p - WIND * g.eye.w * 5.0, 1.1, 9.0, g1 * 0.2 * amt * dry, px);
    acc = vec4(mix(acc.rgb, run.rgb, run.a), max(acc.a, run.a));
    o.col = mix(o.col, acc.rgb, acc.a);
    o.rough = mix(o.rough, 0.85, acc.a);
  } else if (kind < 3.5) {
    let g1 = gust_at(p);
    let veins = drift_veins(p, dx, dy) * (0.25 + 0.75 * g1) * amt * dry * (1.0 - paved * 0.3);
    let drifted = smoothstep(0.15, 0.6, bank * (0.6 + 0.8 * n_hi)) * dry * (1.0 - pressed);
    o.col = mix(o.col, o.col * 1.15 + vec3(0.06, 0.048, 0.03), drifted * 0.65);
    o.col = mix(o.col, o.col * 1.24 + vec3(0.08, 0.065, 0.045), veins * 0.55 * (1.0 - pressed * 0.6));
    let rut = pressed * (1.0 - paved * 0.75) * dry * (0.75 + 0.5 * n_hi);
    o.col = mix(o.col, o.col * vec3(0.64, 0.60, 0.55), rut * 0.8);
    o.col = o.col + o.col * 0.12 * lip * dry;
    o.col = mix(o.col, o.col * vec3(0.8, 0.77, 0.74), worn * 0.5);
    o.rut_bump = vec2(tr_x, tr_z) * 0.65 * (1.0 - paved * 0.7) * dry;
  } else if (kind < 4.5) {
    let fall = smoothstep(0.35, 0.75, n_lo) * 0.5 * amt * dry * (1.0 - pressed);
    o.col = mix(o.col, vec3(0.18, 0.18, 0.19), fall);
    let veins = drift_veins(p, dx, dy) * gust_at(p) * amt * dry;
    o.col = mix(o.col, vec3(0.09, 0.09, 0.1), veins * 0.4);
    o.col = o.col * (1.0 - 0.2 * pressed * (1.0 - paved) * dry);
    o.col = mix(o.col, o.col * vec3(1.22, 1.16, 1.08) + vec3(0.025), worn * 0.4);
  } else {
    let veins = drift_veins(p, dx, dy) * gust_at(p) * amt * dry * (1.0 - paved);
    o.col = mix(o.col, o.col * 1.18 + vec3(0.04, 0.04, 0.015), veins * 0.5);
    o.col = o.col * (1.0 - 0.22 * pressed * (1.0 - paved) * dry);
    o.col = mix(o.col, dot(o.col, vec3(0.33)) * vec3(1.02, 0.9, 0.74), worn * 0.45);
  }
  return o;
}

/* ---------- terrain ---------- */

struct TV {
  @builtin(position) p: vec4<f32>,
  @location(0) w: vec4<f32>,
  @location(1) n: vec3<f32>,
  @location(2) skirt: f32,
};

@vertex fn vs_terrain(@location(0) pos: vec4<f32>, @location(1) nrm: vec4<f32>) -> TV {
  var o: TV;
  o.p = g.vp * vec4(pos.xyz, 1.0);
  o.w = vec4(pos.xyz, o.p.w);
  o.n = nrm.xyz;
  o.skirt = pos.w;
  return o;
}

struct Lay { a: vec3<f32>, n: vec3<f32> };
// Two-scale rotated anti-tiling sample: eliminates grid repetition across
// broad snow plains, deserts, meadows and cliff faces while keeping detail crisp.
fn lay(l: i32, uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> Lay {
  let sc = g.tints[l].w;
  let a1 = textureSampleGrad(t_la, s_rep, uv * sc, l, dx * sc, dy * sc).rgb;
  let n1 = textureSampleGrad(t_ln, s_rep, uv * sc, l, dx * sc, dy * sc).rgb;
  let sc2 = sc * 0.29;
  let uv2 = vec2(uv.x * 0.8 - uv.y * 0.6, uv.x * 0.6 + uv.y * 0.8) * sc2 + vec2(0.37, 0.19);
  let dx2 = vec2(dx.x * 0.8 - dx.y * 0.6, dx.x * 0.6 + dx.y * 0.8) * sc2;
  let dy2 = vec2(dy.x * 0.8 - dy.y * 0.6, dy.x * 0.6 + dy.y * 0.8) * sc2;
  let a2 = textureSampleGrad(t_la, s_rep, uv2, l, dx2, dy2).rgb;
  let n2 = textureSampleGrad(t_ln, s_rep, uv2, l, dx2, dy2).rgb;
  var o: Lay;
  o.a = mix(a1, a2, 0.34) * g.tints[l].rgb;
  o.n = mix(n1, n2, 0.26);
  return o;
}
fn hb(w: f32, h: f32) -> f32 {
  return smoothstep(0.2, 0.8, w + (h - 0.5) * 1.4 * w * (1.0 - w));
}
fn nz(uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, k: f32) -> vec4<f32> {
  return textureSampleGrad(t_noise, s_rep, uv * k, dx * k, dy * k);
}

fn relief_h(xz: vec2<f32>) -> f32 {
  let uv = clamp(xz * g.misc.y + 0.5, vec2(0.0), vec2(1.0));
  return textureSampleLevel(t_h, s_clamp, uv, 0.0).g * 24.0 - 6.0;
}
fn prominence(xz: vec2<f32>, h: f32, r: f32) -> f32 {
  var near = 0.0;
  var far = 0.0;
  for (var k = 0; k < 8; k++) {
    let a = f32(k) * 0.7853982 + 0.39;
    let d = vec2(cos(a), sin(a));
    near += relief_h(xz + d * r);
    far += relief_h(xz + d * r * 2.6);
  }
  return (h - near / 8.0) * 0.65 + (h - far / 8.0) * 0.35;
}
fn strata(wp: vec3<f32>, n: f32) -> f32 {
  let y = wp.y + n * 1.3 + sin(wp.x * 0.05 + wp.z * 0.04) * 0.8;
  return 0.88 + 0.11 * sin(y * 3.3) + 0.07 * sin(y * 8.1 + 1.3);
}

struct PomRock {
  a: vec3<f32>,
  p: vec3<f32>,
  r: f32,
  occ: f32,
};

// 5-step triplanar Parallax Occlusion Mapping + micro-crevice self-shadowing
// on steep rock faces & mesas, carving genuine craggy relief out of the 2 m grid.
fn tri_rock_pom(wp: vec3<f32>, wn: vec3<f32>, gx: vec3<f32>, gy: vec3<f32>, v: vec3<f32>, dist: f32, n2: f32) -> PomRock {
  let pom_k = (1.0 - smoothstep(55.0, 145.0, dist)) * smoothstep(0.95, 0.55, abs(wn.y));
  var wp_p = wp;
  var occ = 1.0;
  if (pom_k > 0.02) {
    // Tangent-projected view ray along the rock face for parallax stepping.
    let v_tan = v - wn * dot(v, wn);
    let step_dir = v_tan / max(abs(dot(v, wn)), 0.32) * 0.38 * pom_k;
    let sc = g.tints[2].w;
    var best_t = 0.0;
    var best_h = 0.0;
    var prev_h = 0.5;
    for (var s = 0; s < 5; s++) {
      let ft = (f32(s) + 0.5) / 5.0;
      let q = wp - step_dir * ft;
      let h_tex = select(
        textureSampleLevel(t_la, s_rep, q.xy * sc, 2, 0.0).g,
        textureSampleLevel(t_la, s_rep, q.zy * sc, 2, 0.0).g,
        abs(wn.x) > abs(wn.z)
      );
      let h = clamp(h_tex * 0.65 + (strata(q, n2) - 0.7) * 0.7, 0.0, 1.0);
      let layer_h = 1.0 - ft;
      if (h >= layer_h && best_t == 0.0) {
        let frac = (layer_h - prev_h) / max(h - prev_h + 0.2, 1e-3);
        best_t = max(ft - 0.2 * clamp(frac, 0.0, 1.0), 0.0);
        best_h = h;
      }
      prev_h = h;
    }
    if (best_t == 0.0) {
      best_t = 0.85;
      best_h = prev_h;
    }
    wp_p = wp - step_dir * best_t;
    // Sample height slightly toward the sun to self-shadow recessed rock crevices.
    let l_tan = g.sun.xyz - wn * dot(g.sun.xyz, wn);
    let ql = wp_p + l_tan * 0.45;
    let h_sun = select(
      textureSampleLevel(t_la, s_rep, ql.xy * sc, 2, 0.0).g,
      textureSampleLevel(t_la, s_rep, ql.zy * sc, 2, 0.0).g,
      abs(wn.x) > abs(wn.z)
    );
    let h_s = clamp(h_sun * 0.65 + (strata(ql, n2) - 0.7) * 0.7, 0.0, 1.0);
    occ = 1.0 - clamp((h_s - best_h) * 1.1, 0.0, 0.42) * pom_k;
  }
  var bw = pow(abs(wn), vec3(5.0));
  bw = bw / (bw.x + bw.y + bw.z);
  let qx = lay(2, wp_p.zy, gx.zy, gy.zy);
  let qz = lay(2, wp_p.xy, gx.xy, gy.xy);
  let qy = lay(2, wp_p.xz, gx.xz, gy.xz);
  var o: PomRock;
  o.a = qx.a * bw.x + qy.a * bw.y + qz.a * bw.z;
  o.p = vec3(0.0, qx.n.y - 0.5, qx.n.x - 0.5) * bw.x
    + vec3(qy.n.x - 0.5, 0.0, qy.n.y - 0.5) * bw.y
    + vec3(qz.n.x - 0.5, qz.n.y - 0.5, 0.0) * bw.z;
  o.r = qx.n.z * bw.x + qy.n.z * bw.y + qz.n.z * bw.z;
  o.occ = occ;
  return o;
}

@fragment fn fs_terrain(i: TV) -> @location(0) vec4<f32> {
  let wp = i.w.xyz;
  let suv = clamp(wp.xz * g.misc.y + 0.5, vec2(0.0), vec2(1.0));
  let sp = textureSampleLevel(t_splat, s_clamp, suv, 0.0) * (1.0 - i.skirt);
  let p = wp.xz;
  let gx = dpdx(wp);
  let gy = dpdy(wp);
  let n1 = nz(p, gx.xz, gy.xz, 0.011).r;
  let n2 = nz(p + vec2(0.3 / 0.06), gx.xz, gy.xz, 0.06).g;
  let n3 = nz(p, gx.xz, gy.xz, 0.31).b;
  let n4 = nz(p, gx.xz, gy.xz, 1.7).a;
  let wn = normalize(i.n);
  let v = normalize(g.eye.xyz - wp);
  let is_snow = g.cover.x > 0.5 && g.cover.x < 1.5;
  let is_sand = g.cover.x > 2.5 && g.cover.x < 3.5;
  let l0 = lay(0, p, gx.xz, gy.xz);
  var col = l0.a;
  var pert = vec3(l0.n.x - 0.5, 0.0, l0.n.y - 0.5);
  var rg = l0.n.z;
  let wg = smoothstep(0.44, 0.78, n1 * 0.45 + n2 * 0.4 + n3 * 0.15) * (1.0 - sp.r) * (1.0 - sp.g) * 0.85;
  if (wg > 0.004) {
    let q = lay(3, p, gx.xz, gy.xz);
    let w = hb(wg, dot(q.a, vec3(0.6)) + n3 * 0.45 - 0.05);
    col = mix(col, q.a, w);
    pert = mix(pert, vec3(q.n.x - 0.5, 0.0, q.n.y - 0.5), w);
    rg = mix(rg, q.n.z, w);
  }
  if (sp.r > 0.004) {
    let q = lay(1, p, gx.xz, gy.xz);
    let er = sp.r * (1.0 - sp.r) * 4.0;
    let w = hb(clamp(sp.r + ((n2 - 0.5) * 0.7 + (n1 - 0.5) * 0.35) * er, 0.0, 1.0), dot(q.a, vec3(0.5)) - dot(col, vec3(0.5)) + 0.5 + (n3 - 0.5) * 0.6);
    if (is_snow) {
      // On winter snowfields, avoid cracked dry-mud normal maps; render wind-scoured
      // crusted snow and frost-hardened tundra instead.
      let frost = mix(l0.a * vec3(0.84, 0.89, 0.97), vec3(lumi(q.a)) * vec3(0.76, 0.82, 0.92), 0.36);
      col = mix(col, frost, w * 0.68);
      pert = mix(pert, vec3(l0.n.x - 0.5, 0.0, l0.n.y - 0.5) * 0.85 + vec3(q.n.x - 0.5, 0.0, q.n.y - 0.5) * 0.18, w);
      rg = mix(rg, mix(l0.n.z, 0.42, 0.35), w);
    } else {
      col = mix(col, q.a, w);
      pert = mix(pert, vec3(q.n.x - 0.5, 0.0, q.n.y - 0.5), w);
      rg = mix(rg, q.n.z, w);
    }
  }
  if (sp.g > 0.004) {
    let rk = tri_rock_pom(wp, wn, gx, gy, v, i.w.w, n2);
    let w = hb(sp.g, n3 * 0.5 + n2 * 0.5);
    let st_v = strata(wp, n2);
    var rock_c = rk.a * (0.80 + 0.36 * n2) * st_v * rk.occ;
    var rock_p = rk.p * 1.5;
    var rock_r = rk.r;
    if (is_snow) {
      // Alpine winter mesa: luminous cool granite cliffs, horizontal strata snow shelves,
      // and drifted snow blanketing flat plateaus with dark rock rims poking through.
      rock_c = mix(rock_c, vec3(lumi(rock_c)) * vec3(0.86, 0.92, 1.04), 0.42) * 1.24;
      let strata_shelf = smoothstep(0.95, 1.04, st_v) * smoothstep(0.32, 0.72, wn.y) * smoothstep(0.35, 0.75, n3);
      let snow_cap = smoothstep(0.64, 0.88, wn.y + (n2 - 0.5) * 0.28 + (n3 - 0.5) * 0.1)
        * smoothstep(0.20, 0.60, n1 * 0.45 + n2 * 0.35 + n3 * 0.2);
      let snow_all = clamp(snow_cap * 0.92 + strata_shelf * 0.45, 0.0, 0.94);
      let cap_col = l0.a * (0.94 + 0.12 * n3);
      rock_c = mix(rock_c, cap_col, snow_all);
      rock_p = mix(rock_p, vec3(l0.n.x - 0.5, 0.0, l0.n.y - 0.5) * 0.55, snow_all * 0.85);
      rock_r = mix(rock_r, l0.n.z, snow_all * 0.85);
    } else {
      // Non-winter plateaus collect a natural dusting of top biome soil/grass.
      let top_cap = smoothstep(0.89, 0.97, wn.y + (n2 - 0.5) * 0.1) * smoothstep(0.35, 0.72, n1 * 0.5 + n2 * 0.5);
      rock_c = mix(rock_c, col * 0.92, top_cap * 0.45);
    }
    col = mix(col, rock_c, w);
    pert = mix(pert, rock_p, w);
    rg = mix(rg, rock_r, w);
  }
  // Organic weathered town/base paving & compacted stone-concrete courtyards
  // (zero artificial grid lines: photo-scanned worn concrete broken up organically
  // by biome earth, cracks, sand/snow drifts & damp patches).
  if (sp.a > 0.004) {
    let q = lay(5, p, gx.xz, gy.xz);
    let crack = smoothstep(0.022, 0.0, abs(n3 - 0.5 + (n2 - 0.5) * 0.45)) * smoothstep(0.32, 0.78, n2);
    // Broad organic wear patches so courtyards read as aged, irregular paving rather than a grid.
    let wear = n1 * 0.5 + n2 * 0.35 + n3 * 0.15;
    var a2 = q.a * (0.86 + 0.24 * n2) * (0.90 + 0.18 * n1) * (1.0 - 0.28 * crack);
    var pr_c = vec3(q.n.x - 0.5, 0.0, q.n.y - 0.5) * 0.85;
    var rg_c = q.n.z * (0.84 + 0.18 * n2);
    if (is_snow) {
      let drift_c = smoothstep(0.36, 0.74, wear) * (1.0 - smoothstep(0.75, 0.98, sp.a) * 0.55);
      a2 = mix(a2, l0.a * 0.94, drift_c * 0.78);
      rg_c = mix(rg_c, l0.n.z, drift_c * 0.7);
    } else if (is_sand) {
      // Windblown desert sand & dust sweeping across worn sandstone/concrete plazas.
      let sand_c = smoothstep(0.34, 0.72, wear);
      a2 = mix(a2, l0.a * 0.96, sand_c * 0.58);
      a2 = mix(a2, l0.a * 0.9, crack * 0.65);
    } else {
      // Weathered tarmac/concrete patches with earth, subtle lichen & occasional damp puddles.
      let grime = smoothstep(0.45, 0.82, n2 * 0.6 + n3 * 0.4);
      a2 = mix(a2, a2 * vec3(0.84, 0.86, 0.78), grime * 0.35);
      let puddle = smoothstep(0.68, 0.84, n1 * 0.55 + n2 * 0.45) * smoothstep(0.65, 0.95, sp.a) * smoothstep(0.4, 1.2, wp.y);
      a2 = mix(a2, a2 * 0.68, puddle * 0.62);
      rg_c = mix(rg_c, 0.10, puddle * 0.85);
      pr_c = mix(pr_c, vec3(0.0), puddle * 0.8);
    }
    // Crisp organic breakup: grass/sand/snow grows naturally between buildings instead of
    // turning the whole yard into semi-transparent grey concrete.
    let pad_k = smoothstep(0.38, 0.88, sp.a + (wear - 0.5) * 0.42);
    let w = hb(pad_k, n3 * 0.55 + n2 * 0.45);
    col = mix(col, a2, w);
    pert = mix(pert, pr_c, w);
    rg = mix(rg, rg_c, w);
  }
  // Natural weathered asphalt roads: 5-tap filtered splat eliminates diagonal stairsteps,
  // with gravel/earth verge transitions, dual tire-worn lanes, tar-seam cracks & faded lines.
  let stx = 1.35 / f32(textureDimensions(t_splat).x);
  let b_l = textureSampleLevel(t_splat, s_clamp, suv - vec2(stx, 0.0), 0.0).b * (1.0 - i.skirt);
  let b_r = textureSampleLevel(t_splat, s_clamp, suv + vec2(stx, 0.0), 0.0).b * (1.0 - i.skirt);
  let b_d = textureSampleLevel(t_splat, s_clamp, suv - vec2(0.0, stx), 0.0).b * (1.0 - i.skirt);
  let b_u = textureSampleLevel(t_splat, s_clamp, suv + vec2(0.0, stx), 0.0).b * (1.0 - i.skirt);
  let b_sm = (sp.b * 2.0 + b_l + b_r + b_d + b_u) / 6.0;
  let sb = b_sm + (n3 - 0.5) * 0.022;
  let rb = smoothstep(0.47, 0.54, sb);
  if (sb > 0.34) {
    let q = lay(4, p, gx.xz, gy.xz);
    let rgrad = vec2(b_r - b_l, b_u - b_d);
    let rlen = length(rgrad);
    let r_across = select(vec2(1.0, 0.0), rgrad / max(rlen, 1e-4), rlen > 1e-4);
    var a2 = q.a * (0.84 + 0.22 * n2) * (0.92 + 0.16 * n1);
    var pr_r = vec3(q.n.x - 0.5, 0.0, q.n.y - 0.5) * 0.72;
    var rg_r = q.n.z * 0.88;
    // Dual rubber-polished tire-wear wheel tracks along each lane.
    let wheel = smoothstep(0.58, 0.74, b_sm) * smoothstep(0.95, 0.78, b_sm);
    a2 = mix(a2, a2 * 0.82, wheel * 0.52);
    rg_r = mix(rg_r, 0.46, wheel * 0.5);
    // Glossy dark bitumen crack-filler seams ("tar snakes") across aged asphalt.
    let tar = smoothstep(0.017, 0.0, abs(n2 - 0.5 + (n3 - 0.5) * 0.28)) * smoothstep(0.56, 0.72, b_sm);
    a2 = mix(a2, a2 * 0.46, tar * 0.72);
    rg_r = mix(rg_r, 0.20, tar * 0.75);
    // Single thin weathered shoulder line (subtle, worn by traffic and weather).
    let edge_paint = smoothstep(0.555, 0.57, b_sm) * smoothstep(0.595, 0.58, b_sm) * smoothstep(0.25, 0.72, n2) * 0.34;
    a2 = mix(a2, vec3(0.68, 0.66, 0.58), edge_paint);
    // Natural dusty gravel / earth shoulder transition (no bright plastic double-curb).
    let gravel_edge = smoothstep(0.36, 0.48, sb) * smoothstep(0.58, 0.49, sb);
    let gravel_col = mix(col * 0.76, q.a * 1.15, 0.45) * (0.85 + 0.3 * n3);
    col = mix(col, gravel_col, gravel_edge * (0.65 + 0.35 * n2));
    // Subtle asphalt lip normal where tarmac meets shoulder gravel.
    let lip_k = smoothstep(0.46, 0.50, sb) * smoothstep(0.55, 0.505, sb);
    pr_r += vec3(r_across.x, 0.0, r_across.y) * lip_k * 0.22;
    // Snow or windblown sand softly encroaches over frayed road shoulders.
    let verge = smoothstep(0.68, 0.47, b_sm) * smoothstep(0.43, 0.54, b_sm);
    if (is_snow) {
      let edge_snow = verge * smoothstep(0.26, 0.68, n2 * 0.55 + n3 * 0.45);
      a2 = mix(a2, l0.a * 0.95, edge_snow * 0.80);
      rg_r = mix(rg_r, 0.74, edge_snow * 0.6);
    } else if (is_sand) {
      let edge_sand = verge * smoothstep(0.26, 0.68, n2 * 0.55 + n3 * 0.45);
      a2 = mix(a2, l0.a * 0.96, edge_sand * 0.68);
    }
    col = mix(col, a2, rb);
    pert = mix(pert, pr_r, rb);
    rg = mix(rg, rg_r, rb);
  }
  // Slopes: on winter maps, transition gracefully through frosted alpine scree into
  // striated granite (never beige-green mud!); on other biomes, eroded earth -> rock.
  let open = (1.0 - sp.a) * (1.0 - smoothstep(0.45, 0.55, sb)) * (1.0 - i.skirt);
  if (is_snow) {
    let scree = smoothstep(0.955, 0.83, wn.y) * open * (1.0 - sp.g * 0.7)
      * smoothstep(0.28, 0.68, n2 * 0.55 + n3 * 0.45 + 0.08);
    if (scree > 0.004) {
      let q = lay(2, p, gx.xz, gy.xz);
      let slate = mix(q.a, vec3(lumi(q.a)) * vec3(0.84, 0.91, 1.04), 0.45) * (0.9 + 0.2 * n2);
      let w = hb(scree * 0.68, n3 * 0.55 + n2 * 0.45);
      col = mix(col, slate, w * 0.72);
      pert = mix(pert, vec3(q.n.x - 0.5, 0.0, q.n.y - 0.5) * 1.1, w * 0.72);
      rg = mix(rg, q.n.z, w * 0.72);
    }
  } else {
    let flank = smoothstep(0.962, 0.885, wn.y) * open * smoothstep(0.26, 0.62, n2 * 0.6 + n3 * 0.4 + 0.1);
    if (flank > 0.004) {
      let q = lay(1, p, gx.xz, gy.xz);
      let w = hb(flank * 0.78, dot(q.a, vec3(0.5)) + (n3 - 0.5) * 0.5);
      col = mix(col, q.a * (0.88 + 0.2 * n2), w);
      pert = mix(pert, vec3(q.n.x - 0.5, 0.0, q.n.y - 0.5), w);
      rg = mix(rg, q.n.z, w);
    }
  }
  let steep = smoothstep(select(0.9, 0.87, is_snow), select(0.78, 0.71, is_snow), wn.y) * open * (1.0 - sp.g);
  if (steep > 0.004) {
    let rk = tri_rock_pom(wp, wn, gx, gy, v, i.w.w, n2);
    let w = hb(steep, n3 * 0.5 + n2 * 0.5);
    var rock_c = rk.a * (0.80 + 0.36 * n2) * strata(wp, n2) * rk.occ;
    if (is_snow) {
      rock_c = mix(rock_c, vec3(lumi(rock_c)) * vec3(0.86, 0.92, 1.04), 0.42) * 1.24;
      // Snow caught on narrow rocky ledges.
      let ledge = smoothstep(0.72, 0.86, wn.y + (n3 - 0.5) * 0.16) * smoothstep(0.42, 0.75, n2);
      rock_c = mix(rock_c, l0.a * 0.96, ledge * 0.68);
    }
    col = mix(col, rock_c, w);
    pert = mix(pert, rk.p * 1.5, w);
    rg = mix(rg, rk.r, w);
  }
  // Big soft biome colour variation patches so terrain reads organically.
  if (g.patches.w > 0.0) {
    let pn = nz(p + vec2(71.0, 13.0), gx.xz, gy.xz, 0.0045).g * 0.6 + n1 * 0.4;
    let pk = g.patches.w * smoothstep(0.42, 0.7, pn) * open;
    let hue = mix(vec3(1.0), g.patches.rgb / max(lumi(g.patches.rgb), 0.01), 0.55);
    col = mix(col, lumi(col) * hue * 0.93, pk);
  }
  // Elevation tinting (subtle sun-bleached ridges, richer cool/damp valleys).
  let hi = smoothstep(3.6, 9.0, wp.y) * (1.0 - i.skirt);
  if (is_snow) {
    col = mix(col, col * vec3(1.04, 1.05, 1.07), hi * 0.45);
  } else {
    col = mix(col, col * vec3(1.08, 1.05, 0.96) + vec3(0.008, 0.007, 0.004), hi * 0.6);
  }
  let lo = smoothstep(1.9, 0.8, wp.y) * smoothstep(0.1, 0.5, wp.y);
  col = col * mix(1.0, 0.89, lo);
  let gc = ground_cover(col, rg, wp, sp, gx.xz, gy.xz, n2, n4, v);
  col = gc.col;
  rg = gc.rough;
  // Baked 1 m world-contact AO (horizon sky visibility + building/tree/rock contact)
  // and organic foundation/forest-floor mulch bed packed into t_h.ba.
  let h_tex = textureSampleLevel(t_h, s_clamp, suv, 0.0);
  let baked_ao = mix(1.0, h_tex.b, 1.0 - i.skirt);
  let wear_bed = h_tex.a * (1.0 - i.skirt) * (1.0 - smoothstep(0.45, 0.55, sb)) * (1.0 - sp.g);
  if (wear_bed > 0.01 && !is_snow) {
    let qb = lay(1, p, gx.xz, gy.xz);
    let wb = hb(wear_bed * 0.72, n3 * 0.55 + n2 * 0.45);
    col = mix(col, qb.a * (0.76 + 0.16 * n2), wb * 0.75);
    pert = mix(pert, vec3(qb.n.x - 0.5, 0.0, qb.n.y - 0.5) * 0.9, wb * 0.65);
    rg = mix(rg, max(rg, qb.n.z), wb * 0.7);
  }
  // Relief prominence + baked horizon/contact AO: sunlit crests glow warm, cliff feet,
  // hollows, building foundations & woodland floors sit heavily in cool ground shade.
  let pr = prominence(wp.xz, wp.y, 4.0) * (1.0 - i.skirt);
  let ao = clamp(1.0 + pr * 0.072, 0.74, 1.13) * mix(0.44, 1.0, baked_ao);
  col = col * mix(vec3(0.88, 0.93, 1.04), vec3(1.02, 1.01, 0.99), smoothstep(-1.5, 1.5, pr) * baked_ao) * ao;
  col = col * (0.91 + 0.18 * n4);
  let wet = smoothstep(0.55, 0.0, wp.y);
  col = mix(col, col * vec3(0.66, 0.68, 0.68), wet);
  rg = mix(rg, 0.24, wet * 0.8);
  // Caustics dance over the shallow bed.
  if (wp.y < 0.04 && g.misc.w < 0.5) {
    let t = g.eye.w;
    let ca = textureSampleLevel(t_noise, s_rep, p * 0.045 + vec2(t * 0.011, t * 0.007), 0.0).r;
    let cb = textureSampleLevel(t_noise, s_rep, p * 0.052 - vec2(t * 0.009, -t * 0.012), 0.0).g;
    let caus = pow(1.0 - abs(ca - cb), 10.0);
    col += col * caus * 1.4 * smoothstep(0.04, -0.6, wp.y) * smoothstep(-4.5, -1.2, wp.y);
  }
  // Subtle tactile biome micro-relief so open flats catch grazing sunlight instead of reading flat.
  let micro_fade = smoothstep(185.0, 42.0, i.w.w) * open * (1.0 - sp.g) * smoothstep(0.05, 0.45, wp.y);
  if (micro_fade > 0.01) {
    if (is_snow) {
      // Wind-carved alpine snow sastrugi micro-drifts.
      let wd = vec2(0.82, 0.57);
      let sw1 = sin(dot(p, wd) * 1.15 + n2 * 4.8 + n3 * 2.1);
      let sw2 = sin(dot(p, vec2(-wd.y, wd.x)) * 0.65 + n1 * 5.0) * 0.5 + 0.5;
      pert += vec3(wd.x, 0.0, wd.y) * (sw1 * (0.55 + 0.45 * sw2) * 0.14 * micro_fade);
    } else if (is_sand) {
      // Fine parallel wind-rippled desert sand ridges.
      let sd = vec2(0.76, -0.65);
      let sr = sin(dot(p, sd) * 3.8 + n2 * 5.4 + n3 * 2.4);
      let patch_r = smoothstep(0.28, 0.72, n1 * 0.5 + n2 * 0.5);
      pert += vec3(sd.x, 0.0, sd.y) * (sr * 0.16 * patch_r * micro_fade);
    } else {
      // Fine meadow tussock & earth micro-grain for velvety close-up turf.
      let mg = nz(p, gx.xz, gy.xz, 0.42).rg - vec2(0.5);
      pert += vec3(mg.x, 0.0, mg.y) * (0.18 * micro_fade);
    }
  }
  let wl = normalize(vec3(wn.x * 1.45, wn.y, wn.z * 1.45));
  let n = normalize(wl + pert * 1.55 + vec3(gc.rut_bump.x, 0.0, gc.rut_bump.y));
  let sh = shadow(wp, wn, i.p.xy) * clouds(wp);
  var c = shade(col, n, v, clamp(rg, 0.08, 1.0), 0.0, 0.65, sh);
  c += point_lights(wp, n, v, col, clamp(rg, 0.08, 1.0), 0.0);
  // Subtle crystalline ice micro-sparkle glints on sunlit snow.
  if (is_snow && sh > 0.35 && open > 0.5 && wp.y > 0.15) {
    let cell = floor(wp.xz * 2.8);
    let rnd = h31(vec3(cell, 3.7));
    let glint_dir = normalize(vec3(h31(vec3(cell, 1.1)) - 0.5, 1.6, h31(vec3(cell, 5.9)) - 0.5));
    let hvec = normalize(g.sun.xyz + v);
    let spark = pow(max(dot(glint_dir, hvec), 0.0), 140.0) * step(0.84, rnd);
    let snow_k = smoothstep(0.35, 0.65, lumi(col)) * smoothstep(140.0, 35.0, i.w.w);
    c += g.sun_col.rgb * spark * 0.55 * sh * snow_k;
  }
  if (g.heat_n.w > -1000.0 && wp.y < g.heat_n.w) {
    discard;
  }
  let fw = fow_at(wp.xz);
  return vec4(finish(c, i.w.w, fw, wp), 1.0);
}

/* ---------- water ---------- */

struct WV {
  @builtin(position) p: vec4<f32>,
  @location(0) w: vec4<f32>,
};
@vertex fn vs_water(@location(0) pos: vec4<f32>) -> WV {
  var o: WV;
  o.p = g.vp * vec4(pos.xyz, 1.0);
  o.w = vec4(pos.xyz, o.p.w);
  return o;
}
fn ns(uv: vec2<f32>) -> vec4<f32> {
  return textureSampleLevel(t_noise, s_rep, uv, 0.0);
}
@fragment fn fs_water(i: WV) -> @location(0) vec4<f32> {
  let wp = i.w.xyz;
  let uv = clamp(wp.xz * g.misc.y + 0.5, vec2(0.0), vec2(1.0));
  let depth = 6.0 - textureSampleLevel(t_h, s_clamp, uv, 0.0).r * 12.0;
  if (depth < -0.12) {
    discard;
  }
  let ice = g.misc.w;
  let p = wp.xz;
  let t = g.eye.w * (1.0 - ice);
  let a = ns(p * 0.035 + t * 0.012).r;
  let b = ns(p * 0.09 - t * 0.017).g;
  let ax = ns(p * 0.035 + vec2(0.012, 0.0) + t * 0.012).r;
  let az = ns(p * 0.035 + vec2(0.0, 0.012) + t * 0.012).r;
  let bx = ns(p * 0.09 + vec2(0.012, 0.0) - t * 0.017).g;
  let bz = ns(p * 0.09 + vec2(0.0, 0.012) - t * 0.017).g;
  let c0 = ns(p * 0.31 + vec2(t * 0.04, -t * 0.03)).b;
  let cx = ns(p * 0.31 + vec2(0.012, 0.0) + vec2(t * 0.04, -t * 0.03)).b;
  let cz = ns(p * 0.31 + vec2(0.0, 0.012) + vec2(t * 0.04, -t * 0.03)).b;
  let n = normalize(vec3((a - ax) * 5.0 + (b - bx) * 3.0 + (c0 - cx) * 1.2, 1.0, (a - az) * 5.0 + (b - bz) * 3.0 + (c0 - cz) * 1.2));
  let vd = normalize(g.eye.xyz - wp);
  let ndv = max(dot(n, vd), 0.0);
  let fr = 0.02 + 0.98 * pow(1.0 - ndv, 5.0);
  let cl = clouds(wp);
  let sky_l = (0.55 + 0.45 * cl);
  var col = mix(g.shallow.rgb * 1.12, g.shallow.rgb, smoothstep(0.0, 0.5, depth));
  col = mix(col, g.deep.rgb, smoothstep(0.25, 2.4, depth));
  col = col * (0.82 + 0.18 * a) * mix(1.0, 0.75, (1.0 - cl));
  col += g.shallow.rgb * 0.1 * smoothstep(0.55, 0.75, a + b * 0.3) * smoothstep(0.3, 2.5, depth);
  let r = reflect(-vd, n);
  var refl = mix(g.env_hor.rgb, g.env_top.rgb, clamp(r.y * 1.4, 0.0, 1.0)) * sky_l;
  var obj_refl = 0.0;
  // Real-time planar water reflections (palms, cliffs, bridges, buildings, ships & blasts!).
  if (g.heat_n.z > 0.5 && ice < 0.5) {
    let base_uv = vec2(i.p.x / max(g.light_n.y, 1.0), i.p.y / max(g.light_n.z, 1.0));
    let distort = vec2(n.x * 0.016, n.z * 0.026) * smoothstep(0.0, 0.70, depth);
    let r_uv = clamp(base_uv + distort, vec2(0.003), vec2(0.997));
    let pr = textureSampleLevel(t_refl, s_clamp, r_uv, 0.0);
    // Premultiplied-over composite: opaque reflections (a=1) replace sky cleanly,
    // smoke (0<a<1) blends smoothly, and additive HDR fireballs (a=0, rgb>0) glow on top!
    let pa = clamp(pr.a, 0.0, 1.0);
    let pr_rgb = clamp(pr.rgb, vec3(0.0), vec3(8.0));
    let fire_p = clamp(max(pr_rgb.r, max(pr_rgb.g, pr_rgb.b)) * 0.5, 0.0, 1.0);
    obj_refl = max(pa, fire_p) * smoothstep(0.04, 0.52, depth);
    refl = refl * (1.0 - pa) + pr_rgb * 0.96;
  }
  // Keep open-sky lagoons translucent for seabed caustics, while letting reflected
  // cliffs, palms, bridges, buildings & explosions read clearly at RTS camera pitch.
  let sky_ref_k = clamp(fr * 1.40 + 0.14, 0.0, 0.72);
  let refl_k = mix(sky_ref_k, max(sky_ref_k, 0.64), smoothstep(0.06, 0.45, obj_refl));
  col = mix(col, refl, refl_k);
  let rs = max(dot(reflect(-g.sun.xyz, n), vd), 0.0);
  let spec = pow(rs, 95.0) * 1.4 + pow(rs, 600.0) * 6.5 * smoothstep(0.55, 0.8, c0);
  col += g.sun_col.rgb * 0.42 * spec * cl;
  col += point_lights(wp, n, vd, vec3(0.04, 0.07, 0.09), 0.14, 0.0);
  let brk = smoothstep(0.35, 0.75, b + c0 * 0.5);
  let edge = smoothstep(0.3, 0.0, depth);
  let roll = smoothstep(0.75, 1.0, sin(depth * 7.0 - g.eye.w * 1.6 + a * 7.0)) * smoothstep(1.1, 0.15, depth) * brk;
  let foam = clamp(edge * (0.55 + 0.45 * brk) + roll * 0.8, 0.0, 1.0);
  col = mix(col, vec3(0.84, 0.88, 0.90) * (0.6 + 0.4 * cl) * g.sun_col.rgb / max(lumi(g.sun_col.rgb), 0.01) * 0.85, foam * 0.78);
  var al = max(mix(0.42, 0.95, smoothstep(0.0, 2.2, depth)), foam);
  if (ice > 0.5) {
    // Frozen water: wind-polished glacial blue ice, crisp fractures and drifted snow.
    let crack = smoothstep(0.016, 0.0, abs(ns(p * 0.05).b - 0.5)) * 0.72
      + smoothstep(0.01, 0.0, abs(ns(p * 0.13 + 0.3).r - 0.5)) * 0.45;
    let drift = smoothstep(0.4, 0.74, ns(vec2(p.x * 0.018 + p.y * 0.04, p.y * 0.012 - p.x * 0.022)).r * 0.7 + a * 0.3);
    let clear = mix(vec3(0.28, 0.48, 0.65), vec3(0.44, 0.63, 0.78), b);
    var ice_alb = mix(clear, vec3(0.72, 0.77, 0.84), drift);
    ice_alb = mix(ice_alb, vec3(0.76, 0.81, 0.87), smoothstep(0.55, 0.0, depth));
    ice_alb -= crack * vec3(0.14, 0.10, 0.06) * (1.0 - drift);
    let sh = shadow(wp, vec3(0.0, 1.0, 0.0), i.p.xy) * cl;
    let ice_r = mix(0.18, 0.78, drift);
    col = shade(max(ice_alb, vec3(0.05)), vec3(0.0, 1.0, 0.0), vd, ice_r, 0.0, 0.75, sh);
    col += point_lights(wp, vec3(0.0, 1.0, 0.0), vd, max(ice_alb, vec3(0.05)), ice_r, 0.0);
    al = 1.0;
  }
  let fw = fow_at(wp.xz);
  return vec4(finish(col, i.w.w, fw, wp), al);
}

/* ---------- models ---------- */

struct VIn {
  @location(0) pos: vec3<f32>,
  @location(1) nrm: vec4<f32>,
  @location(2) col: vec4<f32>,
  @location(3) mat: vec4<f32>,
  @location(4) uv: vec2<f32>,
  @location(5) kind: vec4<u32>,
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
  @location(15) tz: vec3<f32>,
};

fn swayed(v: VIn, m: mat4x4<f32>) -> vec3<f32> {
  var pos = v.pos;
  if (v.tint.w > 0.5 && v.tint.w < 1.5) {
    let sw = v.mat.w * (sin(g.eye.w * 1.7 + pos.x * 3.0 + m[3].x * 0.7) + sin(g.eye.w * 2.3 + m[3].z * 0.9) * 0.6);
    pos.x += sw * 0.12;
    pos.z += sw * 0.08;
  }
  return pos;
}

@vertex fn vs_model(v: VIn) -> MV {
  let m = mat4x4<f32>(v.m0, v.m1, v.m2, v.m3);
  let wp = m * vec4(swayed(v, m), 1.0);
  var o: MV;
  o.p = g.vp * wp;
  o.w = vec4(wp.xyz, o.p.w);
  o.n = normalize((m * vec4(v.nrm.xyz, 0.0)).xyz);
  o.obj = v.pos;
  o.on = v.nrm.xyz;
  o.tx = normalize(m[0].xyz);
  o.tz = normalize(m[2].xyz);
  o.col = v.col;
  o.mat = v.mat;
  o.uv = v.uv;
  o.kind = v.kind.x;
  o.team = v.team;
  o.pa = v.pa;
  o.pb = v.pb;
  o.pc = v.pc;
  o.tint = v.tint;
  o.dust = v.dust;
  return o;
}

fn tri3(t: texture_2d<f32>, tp: vec3<f32>, bw: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>) -> vec3<f32> {
  return textureSampleGrad(t, s_rep, tp.zy, dx.zy, dy.zy).rgb * bw.x + textureSampleGrad(t, s_rep, tp.xz, dx.xz, dy.xz).rgb * bw.y + textureSampleGrad(t, s_rep, tp.xy, dx.xy, dy.xy).rgb * bw.z;
}

@fragment fn fs_model(i: MV) -> @location(0) vec4<f32> {
  let mode = i.tint.w;
  let fol = mode > 0.5 && mode < 1.5;
  let is_snow = g.cover.x > 0.5 && g.cover.x < 1.5;
  let dox = dpdx(i.obj);
  let doy = dpdy(i.obj);
  let suv = vec2(i.uv.x, 1.0 - i.uv.y);
  let duvx = dpdx(suv);
  let duvy = dpdy(suv);
  if (i.obj.y > i.team.w) {
    discard;
  }
  var diff = srgb_dec(i.col.rgb);
  let camo_s = i.pa.w;
  let cn = fb3(i.obj * camo_s + 11.0);
  var camo = mix(i.pa.rgb, i.pb.rgb, smoothstep(0.44, 0.5, cn));
  camo = mix(camo, i.pc.rgb, smoothstep(0.6, 0.66, fb3(i.obj * camo_s * 1.6 + 31.0)));
  var tn = mix(vec3(1.0), camo, i.mat.y);
  // Team paint: slightly weathered military stencil finish, clearly readable without neon glare.
  let t_base = mix(vec3(lumi(i.team.rgb)), i.team.rgb, 0.88);
  let tpaint = t_base * (0.72 + 0.28 * vn3(i.obj * 5.0 + 3.0));
  tn = mix(tn, tpaint, i.mat.x);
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
  // Detect white snow-laden bough cards on snowpines so they stay natural snow
  // rather than getting recoloured teal/green by seasonal leaf tints.
  let is_snow_card = fol && card && (min(i.col.r, min(i.col.g, i.col.b)) > 0.72);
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
      // Soften needle hue inside snow-covered pine cards and calibrate linear snow brightness.
      let ll = lumi(lc);
      lc = mix(lc, vec3(ll * 1.04, ll * 1.06, ll * 1.10), 0.72) * 0.84;
    } else if (fol && is_snow) {
      // Cool evergreen pine needles slightly toward natural Nordic alpine spruce.
      lc = mix(lc, lc * vec3(0.78, 0.92, 0.98), 0.38);
    }
    diff = diff * lc;
    tn = vec3(1.0);
  }
  // Seasonal foliage recolour (leaves only, never trunks or snow-covered boughs).
  if (fol && i.dust.w > 0.0 && !is_snow_card) {
    let leafy = select(smoothstep(0.004, 0.035, diff.g - max(diff.r, diff.b)), 1.0, card);
    let rc = i.dust.rgb * (lumi(diff) / max(lumi(i.dust.rgb), 0.01));
    diff = mix(diff, rc, leafy * i.dust.w);
  }
  let wr = vn3(i.obj * 7.0) * 0.5 + vn3(i.obj * 23.0) * 0.5;
  let soft = select(1.0 - max(i.mat.z, i.mat.w), 0.0, card);
  let streak = vn3(vec3(i.obj.x * 9.0, i.obj.y * 1.3, i.obj.z * 9.0));
  var base = diff * tn * skc * i.tint.rgb * (0.85 + 0.28 * wr) * (1.0 - 0.22 * soft * smoothstep(0.55, 0.9, streak) * i.mat.y);
  var g_sr = 0.5;
  var surf_n_world = vec3(0.0);
  var an = abs(i.on);
  an = an / max(an.x + an.y + an.z, 1e-5);
  // Photo concrete projected along the object axes (buildings).
  if (mode > 2.5 && mode < 3.5 && i.kind < 3u) {
    var bw = pow(an, vec3(4.0));
    bw = bw / max(bw.x + bw.y + bw.z, 1e-9);
    let s = g.tri.w;
    let tc = tri3(t_ta, i.obj * s, bw, dox * s, doy * s);
    let tm = i.dust.w * (1.0 - i.mat.x) * (1.0 - i.mat.z) * step(i.mat.w, 0.01);
    base = base * mix(vec3(1.0), tc * g.tri.rgb, tm);
  }
  // Painted building & vehicle surfaces: triplanar albedo, roughness AND real normal maps.
  let fine = i.kind >= 14u && !fol;
  if (i.kind >= 3u && !fine && !fol) {
    let l = min(i32(i.kind) - 3, 10);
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
    let sc = textureSampleGrad(t_sa, s_rep, tp.zy, l, dx.zy, dy.zy) * bw.x
      + textureSampleGrad(t_sa, s_rep, ty, l, tdx, tdy) * bw.y
      + textureSampleGrad(t_sa, s_rep, tp.xy, l, dx.xy, dy.xy) * bw.z;
    let sn1 = textureSampleGrad(t_sn, s_rep, tp.zy, l, dx.zy, dy.zy).xyz;
    let sn2 = textureSampleGrad(t_sn, s_rep, ty, l, tdx, tdy).xyz;
    let sn3 = textureSampleGrad(t_sn, s_rep, tp.xy, l, dx.xy, dy.xy).xyz;
    // Calibrate bright architectural surfaces so white panels never clip highlights.
    let mult = mix(2.05, 1.65, smoothstep(0.28, 0.78, lumi(base)));
    base = mix(sc.rgb * i.tint.rgb * (0.85 + 0.28 * wr), base * sc.rgb * mult, sc.a);
    g_sr = sn1.z * bw.x + sn2.z * bw.y + sn3.z * bw.z;
    // Reconstruct object-space triplanar normal perturbation from t_sn.xy and rotate to world space.
    let p1 = vec3(0.0, sn1.y - 0.5, sn1.x - 0.5) * bw.x;
    let p2 = select(vec3(sn2.x - 0.5, 0.0, sn2.y - 0.5), vec3(sn2.y - 0.5, 0.0, sn2.x - 0.5), sx) * bw.y;
    let p3 = vec3(sn3.x - 0.5, sn3.y - 0.5, 0.0) * bw.z;
    let p_obj = (p1 + p2 + p3) * 1.15;
    let tx = normalize(i.tx);
    let tz = normalize(i.tz);
    let ty_w = normalize(cross(tz, tx));
    surf_n_world = tx * p_obj.x + ty_w * p_obj.y + tz * p_obj.z;
  }
  var fin: Finish;
  if (fine) {
    fin = finish_of(i.kind, diff * tn * i.tint.rgb, i.col.a, i.mat.z, i.obj, an, max(length(dox), length(doy)));
    base = fin.col;
    surf_n_world = normalize(i.tx) * fin.bump.x + vec3(0.0, fin.bump.y, 0.0) + normalize(i.tz) * fin.bump.z;
  }
  let wn = normalize(i.n + surf_n_world);
  // Glass and lacquer get wiped or blown clean; sand clings to flat paint.
  var clings = array<f32, 8>(0.3, 0.4, 0.15, 0.06, 0.32, 0.3, 0.4, 0.3);
  let cling = select(1.0, clings[clamp(i.kind, 14u, 21u) - 14u], fine);
  let du = cling * i.pb.w * soft * clamp(smoothstep(1.5, 0.1, i.obj.y) * 0.75 + max(wn.y, 0.0) * 0.35, 0.0, 1.0) * smoothstep(0.25, 0.75, fb3(i.obj * 2.3 + 5.0));
  if (fol && !card && i.mat.w < 0.001) {
    base = base * (0.7 + 0.55 * vn3(vec3(i.obj.x * 16.0, i.obj.y * 1.6, i.obj.z * 16.0)));
  }
  if (!fol && !fine) {
    let lm = dot(base, vec3(0.3, 0.59, 0.11));
    base = mix(vec3(lm), base, mix(0.84, 1.0, max(i.mat.x, step(0.01, i.mat.w))));
  }
  var albedo = mix(base, i.dust.rgb * (0.8 + 0.3 * wr), du * 0.65);
  // Subtle frost dusting on upper tips of low winter dead-twig clutter (never green pine needles).
  if (fol && is_snow && !is_snow_card && card && i.obj.y < 1.5 && diff.g < diff.r * 1.15) {
    let frost = smoothstep(0.12, 0.85, i.obj.y) * (0.45 + 0.3 * wr);
    albedo = mix(albedo, vec3(0.56, 0.62, 0.69), frost * 0.58);
  }
  var rough = clamp(mix(i.col.a + (wr - 0.5) * 0.22 + (g_sr - 0.5) * 0.5, 0.94, du * 0.8), 0.08, 1.0);
  rough = mix(rough, 0.30, i.mat.x * 0.7);
  if (fine) {
    rough = clamp(mix(fin.rough, 0.9, du * 0.7), 0.04, 1.0);
  }
  // Buildings wear the weather of their map (calibrated so snow-topped roofs preserve panel detail).
  if (mode > 2.5 && mode < 3.5 && g.cover.x > 0.5 && i.mat.w < 0.01) {
    let kind = g.cover.x;
    let amt = g.cover.y;
    let flat_up = smoothstep(0.32, 0.82, wn.y);
    let lying = fb3(i.w.xyz * 0.55 + 3.0);
    let foot = smoothstep(1.2, 0.0, i.obj.y) * (0.5 + 0.75 * fb3(i.w.xyz * 0.9));
    if (kind < 1.5) {
      let k = clamp(flat_up * smoothstep(0.36, 0.66, lying + 0.18 * amt) + foot * 0.42, 0.0, 1.0) * (0.55 + 0.4 * amt);
      let snow_col = vec3(0.66, 0.71, 0.79) * (0.92 + 0.14 * lying);
      albedo = mix(albedo, snow_col, k * 0.66);
      rough = mix(rough, 0.78, k);
    } else if (kind < 2.5) {
      let q = i.w.xyz * 3.1;
      let id = floor(q);
      let r1 = h31(id);
      let f = fract(q) - 0.5;
      let leaf = (1.0 - smoothstep(0.16, 0.3, length(f.xz * vec2(1.0 + r1, 2.0 - r1)))) * step(1.0 - (0.1 + 0.4 * smoothstep(0.45, 0.75, lying)) * amt, h31(id + 7.3));
      let c = mix(g.leaf_a.rgb, g.leaf_b.rgb, r1) * (0.65 + 0.6 * h31(id + 2.1));
      albedo = mix(albedo, c, clamp(leaf * flat_up + foot * 0.25 * step(0.55, h31(floor(i.w.xyz * 4.0))), 0.0, 1.0));
    } else if (kind < 3.5) {
      let k = clamp(flat_up * (0.25 + 0.6 * lying) + foot * 0.75, 0.0, 1.0) * (0.5 + 0.5 * amt);
      albedo = mix(albedo, g.env_gnd.rgb * 1.06, k * 0.58);
      rough = mix(rough, 0.92, k);
    } else if (kind < 4.5) {
      let k = clamp(flat_up * (0.3 + 0.6 * lying) + foot * 0.4, 0.0, 1.0) * amt;
      albedo = mix(albedo, vec3(0.16, 0.16, 0.17), k * 0.55);
    } else {
      albedo = mix(albedo, g.env_gnd.rgb, foot * 0.35);
    }
  }
  var metal = select(i.mat.z, 0.0, fol);
  let emis = select(i.mat.w, 0.0, fol);
  let v = normalize(g.eye.xyz - i.w.xyz);
  // Zoom-invariant world-space geometric curvature for metallic chipped-steel edge wear
  // on painted military armor bevels, turret ridges, ERA blocks & hatches.
  let geom_n = normalize(i.n);
  let world_curv = length(fwidth(geom_n)) / max(length(fwidth(i.w.xyz)), 0.004);
  if (!fol && (i.mat.y > 0.25 || i.mat.x > 0.25) && emis < 0.01) {
    let chip = smoothstep(0.95, 4.4, world_curv) * smoothstep(0.30, 0.78, wr) * (1.0 - du * 0.7);
    albedo = mix(albedo, vec3(0.46, 0.48, 0.52), chip * 0.52);
    metal = mix(metal, 0.80, chip * 0.65);
    rough = mix(rough, 0.22, chip * 0.65);
  }
  // Multi-coat armored optical glass & cockpit canopies (explicitly tagged low-roughness
  // metallic dark-teal viewports on helicopters, tanks & vehicles).
  let is_glass = !fol && i.kind == 0u && i.col.a < 0.14 && i.mat.z > 0.75 && emis < 0.01 && lumi(diff) < 0.08;
  var n = wn;
  if (card) {
    n = select(wn, -wn, dot(wn, v) < -0.2);
  }
  if (fol && card) {
    // Soft spherical crown normal blend makes foliage clusters read as plump 3D canopies.
    let crown = normalize(vec3(i.obj.x, max(i.obj.y * 0.45, 0.25), i.obj.z) + vec3(0.0, 0.001, 0.0));
    let tx = normalize(i.tx);
    let tz = normalize(i.tz);
    let ty_w = normalize(cross(tz, tx));
    let crown_w = normalize(tx * crown.x + ty_w * crown.y + tz * crown.z);
    n = normalize(mix(n, crown_w, 0.36));
  }
  let sh = shadow(i.w.xyz, wn, i.p.xy) * clouds(i.w.xyz);
  var c = vec3(0.0);
  if (fine) {
    c = shade_fine(albedo, n, v, rough, metal, fin.coat * (1.0 - du), sh);
  } else {
    c = shade(albedo, n, v, rough, metal, select(0.92, 0.58, fol), sh);
  }
  c += point_lights(i.w.xyz, n, v, albedo, rough, metal);

  // Shader-based 3D Interior Parallax Windows on civilian buildings:
  // turns flat grey/yellow window squares into recessed 3D rooms with ceilings,
  // floors, curtains, warm interior lamps & crisp reflective glass!
  let is_civ_wall = mode > 2.5 && mode < 3.5 && i.kind == 0u && abs(i.on.y) < 0.35;
  let is_civ_win_dark = is_civ_wall && i.col.a < 0.25 && i.mat.z > 0.65 && emis < 0.01;
  let is_civ_win_lit = is_civ_wall && emis > 0.12 && emis < 0.65 && i.col.r > 0.55 && i.col.g > 0.45;
  if (is_civ_win_dark || is_civ_win_lit) {
    let tx_w = normalize(i.tx);
    let tz_w = normalize(i.tz);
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
  if (!fol) {
    let gnd_ao = mix(0.76, 1.0, smoothstep(0.0, 0.65, i.obj.y)) * mix(0.84, 1.0, smoothstep(-0.5, 0.3, wn.y));
    c *= mix(1.0, gnd_ao, 1.0 - emis);
  } else {
    // Warm sunlit subsurface scatter filtering through leaves and pine needles.
    let back = pow(clamp(dot(v, -g.sun.xyz), 0.0, 1.0), 3.0) * 0.24 + max(dot(-n, g.sun.xyz), 0.0) * 0.14;
    let sss_k = select(1.0, 0.45, is_snow_card);
    c += albedo * g.sun_col.rgb * (back * 0.55 * sss_k * sh / PI);
  }
  // Jewel-crisp HDR headlights, taillights, aircraft nav strobes & muzzle flashes
  // (lit civilian windows already carry calibrated 3D interior radiance above).
  let em_boost = select(4.5, 4.9, mode < 0.5);
  let em_k = select(emis * em_boost, 0.0, is_civ_win_lit);
  c += albedo * em_k + vec3(1.0, 0.80, 0.48) * i.pc.w * 2.5;
  // Tasteful sky rim light so silhouettes separate cleanly without washing out bright hulls.
  if (!fol) {
    let rim = pow(1.0 - max(dot(n, v), 0.0), 3.2) * smoothstep(-0.2, 0.65, n.y + 0.35);
    c += rim * (g.env_top.rgb * 0.38 + g.sun_col.rgb * 0.05) * (0.3 + 0.5 * albedo);
  }
  // Units (dust.w < 0) carry their side's colour on their outline: a
  // team-coloured rim light that separates the hull from the ground and
  // says whose it is at any zoom, plus a white hit flash in dust.w < -1.
  if (i.dust.w < -0.5) {
    let edge = pow(1.0 - max(dot(n, v), 0.0), 3.0);
    let tc = i.team.rgb / max(max(i.team.r, max(i.team.g, i.team.b)), 0.05);
    c += edge * tc * 0.32 * (0.6 + 0.4 * sh);
    let flash = clamp(-i.dust.w - 1.0, 0.0, 1.0);
    c += vec3(1.0, 0.85, 0.65) * flash * (0.18 + 0.5 * edge);
  }
  if (g.heat_n.w > -1000.0 && i.w.y < g.heat_n.w) {
    discard;
  }
  c = min(c, vec3(24.0));
  let fw = fow_at(i.w.xz);
  return vec4(finish(c, i.w.w, fw, i.w.xyz), out_alpha);
}

// Placement ghost: crisp translucent tint in linear HDR.
@fragment fn fs_ghost(i: MV) -> @location(0) vec4<f32> {
  let l = max(dot(normalize(i.n), g.sun.xyz), 0.0) * 0.45 + 0.55;
  return vec4(srgb_dec(i.tint.rgb) * l * 1.15, 0.45);
}

// Hidden behind a building: team-coloured silhouette with crisp rim.
@fragment fn fs_xray(i: MV) -> @location(0) vec4<f32> {
  if (i.obj.y > i.team.w) {
    discard;
  }
  let v = normalize(g.eye.xyz - i.w.xyz);
  let rim = 1.0 - abs(dot(normalize(i.n), v));
  let c = mix(i.team.rgb * 1.15 + vec3(0.04), vec3(1.15), rim * rim * 0.55);
  return vec4(c, 0.48 + rim * 0.38);
}

/* ---------- sun shadow map ---------- */

struct SV {
  @builtin(position) p: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) @interpolate(flat) kind: u32,
};
@vertex fn vs_terrain_shadow(@location(0) pos: vec4<f32>, @location(1) nrm: vec4<f32>) -> @builtin(position) vec4<f32> {
  return g.svp * vec4(pos.xyz, 1.0);
}
@vertex fn vs_shadow(v: VIn) -> SV {
  let m = mat4x4<f32>(v.m0, v.m1, v.m2, v.m3);
  var o: SV;
  o.p = g.svp * (m * vec4(swayed(v, m), 1.0));
  o.uv = vec2(v.uv.x, 1.0 - v.uv.y);
  o.kind = v.kind.x;
  return o;
}
@fragment fn fs_shadow(i: SV) {
  if (i.kind == 2u) {
    if (textureSampleLevel(t_leaf, s_rep, i.uv, 0.0).a < 0.36) {
      discard;
    }
  }
}

/* ---------- effects: 3D-lit volumetric smoke, HDR fire, tracers, rings, scorch, weather ---------- */

struct FxV {
  @builtin(position) p: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) col: vec4<f32>,
  @location(2) @interpolate(flat) kind: f32,
  @location(3) w: vec4<f32>,
  @location(4) @interpolate(flat) fxm: vec4<f32>, // rot, age_t, extra, seed
  @location(5) @interpolate(flat) sun_b: vec3<f32>,
  @location(6) @interpolate(flat) lit_sh: f32,
};
// Kinds: 0 smoke, 1 glow, 2 streak, 3 ring, 4-5 ground disc. Weather (scene-lit):
// 6 mote, 7 flat card, 8 wisp, 9 glint. 10 burning gas, 11 pressure front, 12 vapour shell.
@vertex fn vs_fx(@builtin(vertex_index) k: u32, @location(0) pos: vec4<f32>, @location(1) col: vec4<f32>, @location(2) axis: vec4<f32>, @location(3) side: vec4<f32>) -> FxV {
  var corners = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0));
  let c = corners[k];
  let kind = axis.w;
  let ctr = pos.xyz;
  let s = pos.w;
  var wp: vec3<f32>;
  let f = normalize(ctr - g.eye.xyz);
  let r_ax = normalize(cross(f, vec3(0.0, 1.0, 0.0)));
  let u_ax = cross(r_ax, f);
  let weather = kind > 5.5 && kind < 9.5;
  let front = kind > 10.5 && kind < 11.5;
  let card = weather && kind < 7.5 && kind > 6.5;
  let len = length(axis.xyz);
  var is_ground_decal = false;
  if (card) {
    wp = ctr + axis.xyz * 0.5 * c.y + side.xyz * 0.5 * c.x;
  } else if ((kind > 2.5 && kind < 5.5) || front) {
    // Ground rings & blast craters conform to terrain elevation at each corner so
    // sloped ground never hard-clips half a crater quad.
    let gx = ctr.x + c.x * s * 0.5;
    let gz = ctr.z + c.y * s * 0.5;
    let gy = max(ctr.y, relief_h(vec2(gx, gz)) + 0.14);
    wp = vec3(gx, gy, gz);
    is_ground_decal = true;
  } else if ((kind > 1.5 && kind < 5.5) || (weather && len > 1e-4)) {
    let ax = select(axis.xyz, axis.xyz / max(len, 1e-4) * max(len, s), weather);
    let across = normalize(cross(ax, f) + vec3(1e-5, 0.0, 0.0)) * s * 0.5;
    wp = ctr + ax * 0.5 * c.y + across * c.x;
  } else {
    wp = ctr + (r_ax * c.x + u_ax * c.y) * s * 0.5;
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
    let q = g.vp * vec4(wp - normalize(wp - g.eye.xyz) * 5.0, 1.0);
    o.p.z = q.z / q.w * o.p.w;
  }
  o.uv = c;
  o.col = col;
  o.kind = kind;
  let depth = (g.vp * vec4(ctr, 1.0)).w;
  o.w = vec4(ctr, depth);
  o.fxm = side;
  o.sun_b = vec3(dot(g.sun.xyz, r_ax), dot(g.sun.xyz, u_ax), dot(g.sun.xyz, -f));
  o.lit_sh = shadow_point(ctr) * clouds(ctr);
  if (weather) {
    let fw = fow_at(ctr.xz);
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
  }
  return o;
}

@fragment fn fs_fx(i: FxV) -> @location(0) vec4<f32> {
  let r = length(i.uv);
  let seed = i.fxm.w;
  let age = i.fxm.y;
  let rot = i.fxm.x;

  if (i.kind < 0.5) {
    // Billowing 3D-lit volumetric smoke puff with noise erosion and sunlit rim.
    if (r >= 1.0) {
      discard;
    }
    let cr = cos(rot);
    let sr = sin(rot);
    let ruv = vec2(i.uv.x * cr - i.uv.y * sr, i.uv.x * sr + i.uv.y * cr);
    let off = vec2(seed * 7.31, seed * 3.17);
    let s1 = ruv * 0.42 + off;
    let s2 = ruv * 0.95 - off * 1.3 + vec2(0.19, 0.47);
    let n1 = textureSampleLevel(t_noise, s_rep, s1, 0.0).r;
    let n2 = textureSampleLevel(t_noise, s_rep, s2, 0.0).g;
    let fbm = n1 * 0.65 + n2 * 0.35;
    // Domain-perturbed billowing cloud contour that erodes cleanly as it ages.
    let radial = 1.0 - smoothstep(0.18, 0.98, r + (0.5 - fbm) * 0.52);
    let erode = smoothstep(0.12 + age * 0.34, 0.62 + age * 0.28, fbm * 0.85 + (1.0 - r) * 0.55);
    let alpha_mask = clamp(radial * erode * 1.35, 0.0, 1.0);
    // Thick earth and soot come in above 1.
    let a = min(i.col.a * alpha_mask, 1.0);
    if (a < 0.004) {
      discard;
    }
    // Pseudo-3D billowing lobe normal via finite difference of cloud noise.
    let nx = textureSampleLevel(t_noise, s_rep, s1 + vec2(0.06, 0.0), 0.0).r - n1;
    let ny = textureSampleLevel(t_noise, s_rep, s1 + vec2(0.0, 0.06), 0.0).r - n1;
    let gx = nx * cr + ny * sr;
    let gy = -nx * sr + ny * cr;
    let nz_s = sqrt(max(1.0 - r * r, 0.08));
    let sn = normalize(vec3(i.uv.x * 0.72 + gx * 2.4, i.uv.y * 0.72 + gy * 2.4, nz_s));
    // Soft wrap sun lighting + sky/ground hemisphere scatter.
    let ndl = clamp(dot(sn, i.sun_b) * 0.55 + 0.45, 0.0, 1.0);
    let rim_s = pow(1.0 - nz_s, 1.8) * max(dot(normalize(vec3(i.uv, 0.2)), i.sun_b), 0.0);
    let base_srgb = i.col.rgb / max(i.col.a, 1e-4);
    let alb = srgb_dec(clamp(base_srgb, vec3(0.0), vec3(1.0)));
    let lit = alb * (
      (g.sun_col.rgb * (ndl * 0.92 + rim_s * 0.45) * i.lit_sh + mix(g.hemi_gnd.rgb, g.hemi_sky.rgb, sn.y * 0.5 + 0.5) * 0.95) / PI
      + mix(g.env_hor.rgb, g.env_top.rgb, 0.5) * (0.35 / PI)
    );
    // Subtle internal orange heat glow on fresh dark blast smoke + live dynamic firelight!
    let dark_smoke = 1.0 - smoothstep(0.18, 0.52, lumi(base_srgb));
    let heat = dark_smoke * (1.0 - smoothstep(0.0, 0.26, age)) * pow(max(1.0 - r, 0.0), 1.8) * (0.4 + 0.6 * n2);
    let smoked = lit + vec3(2.2, 0.65, 0.12) * heat * 0.55 + point_lights_smoke(i.w.xyz, alb);
    let fw = fow_at(i.w.xz);
    let out_c = finish(smoked, i.w.w, fw, i.w.xyz);
    return vec4(out_c * a, a);
  }

  if (i.kind < 1.5) {
    // Turbulent HDR fireball / muzzle glow / spark (triggers soft physical bloom).
    if (r >= 1.0) {
      discard;
    }
    let cr = cos(rot);
    let sr = sin(rot);
    let ruv = vec2(i.uv.x * cr - i.uv.y * sr, i.uv.x * sr + i.uv.y * cr);
    let n = textureSampleLevel(t_noise, s_rep, ruv * 0.55 + vec2(seed * 5.1, seed * 2.9), 0.0).r;
    let q = max(1.0 - r * (0.85 + 0.32 * n), 0.0);
    let core = q * q;
    let hot = pow(max(1.0 - r, 0.0), 4.0) * (1.0 - age * 0.6);
    // Boost incandescent centre into linear HDR for cinematic bloom.
    let col_hdr = i.col.rgb * (1.65 + 1.45 * hot) + vec3(0.9, 0.7, 0.35) * hot * i.col.r * 0.65;
    return vec4(col_hdr * core, i.col.a * core);
  }

  if (i.kind < 2.5) {
    // Crisp glowing HDR tracer / spark streak.
    let a = pow(max(1.0 - abs(i.uv.x), 0.0), 1.4) * smoothstep(1.0, 0.35, abs(i.uv.y));
    return vec4(i.col.rgb * (2.4 * a), i.col.a * a);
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
    // Persistent 3D normal-mapped blast crater decal: concave shadowed pit,
    // sunlit raised jagged ejecta rim, radial scorch streaks & glowing fresh embers.
    if (r >= 1.0) {
      discard;
    }
    let cr = cos(rot);
    let sr = sin(rot);
    let ruv = vec2(i.uv.x * cr - i.uv.y * sr, i.uv.x * sr + i.uv.y * cr);
    let ang = atan2(ruv.y, ruv.x);
    let rays = textureSampleLevel(t_noise, s_rep, vec2(ang * 0.6 + seed * 3.1, r * 0.35 + seed * 1.7), 0.0).r;
    let n = textureSampleLevel(t_noise, s_rep, ruv * 0.75 + vec2(seed * 6.3, seed * 4.1), 0.0).r;
    let rr = r + (n - 0.5) * 0.24 + (rays - 0.5) * 0.18 * smoothstep(0.35, 0.95, r);
    let mask = smoothstep(1.0, 0.18, rr);
    let a = mask * mask * i.col.a;
    if (a < 0.005) {
      discard;
    }
    // World-space concave bowl + raised outer rim normal (quad lies flat in XZ).
    let dir2 = i.uv / max(r, 1e-3);
    // Inside r < 0.55 slopes downward into pit (-dir2); 0.55..0.82 forms raised ejecta lip (+dir2).
    let bowl_slope = mix(-1.15 * smoothstep(0.08, 0.52, r), 0.85 * smoothstep(0.92, 0.64, r), smoothstep(0.46, 0.66, r));
    let cn = normalize(vec3(dir2.x * bowl_slope + (n - 0.5) * 0.4, 1.0, dir2.y * bowl_slope + (rays - 0.5) * 0.4));
    let ndl = max(dot(cn, g.sun.xyz), 0.0);
    // Deep charred core transitioning to upturned earth/ash ejecta rim.
    let pit = 1.0 - smoothstep(0.18, 0.58, rr);
    let rim_band = smoothstep(0.42, 0.62, rr) * smoothstep(0.92, 0.66, rr);
    let dirt_c = mix(g.env_gnd.rgb * 0.42, vec3(0.13, 0.11, 0.09), 0.55);
    let char_c = vec3(0.025, 0.023, 0.022);
    var alb = mix(dirt_c, char_c, clamp(pit * 0.92 + (1.0 - rim_band) * 0.45, 0.0, 1.0));
    alb *= (0.72 + 0.55 * n);
    let pit_ao = mix(1.0, 0.42, pit);
    var lit = alb * (g.sun_col.rgb * ndl * i.lit_sh / PI + mix(g.hemi_gnd.rgb, g.hemi_sky.rgb, cn.y * 0.5 + 0.5) / PI) * pit_ao;
    // Glowing hot cooling embers inside brand-new blast craters.
    let fresh = 1.0 - smoothstep(0.0, 0.055, age);
    let embers = fresh * pit * smoothstep(0.55, 0.88, n * 0.7 + rays * 0.3);
    lit += vec3(3.2, 0.85, 0.14) * embers;
    let fw = fow_at(i.w.xz);
    let out_c = finish(lit, i.w.w, fw, i.w.xyz);
    return vec4(out_c * a, a);
  }

  if (i.kind < 6.5) {
    return i.col * smoothstep(1.0, 0.4, r);
  }
  if (i.kind < 7.5) {
    // A windblown leaf: pointed at both ends.
    let a = 1.0 - smoothstep(0.7, 1.0, abs(i.uv.x) + i.uv.y * i.uv.y);
    return i.col * a;
  }
  if (i.kind > 9.5 && i.kind < 10.5) {
    // Burning gas: a ragged lit ball, white hot inside, cooling through
    // orange and dull red to soot as it ages, from the rim inward.
    if (r >= 1.0) {
      discard;
    }
    let cr = cos(rot);
    let sr = sin(rot);
    let ruv = vec2(i.uv.x * cr - i.uv.y * sr, i.uv.x * sr + i.uv.y * cr);
    let off = vec2(seed * 6.13, seed * 3.71 - age * 0.16);
    let n1 = textureSampleLevel(t_noise, s_rep, ruv * 0.36 + off, 0.0).r;
    let n2 = textureSampleLevel(t_noise, s_rep, ruv * 0.9 - off * 1.4, 0.0).g;
    let fbm = n1 * 0.62 + n2 * 0.38;
    let edge = 1.0 - smoothstep(0.32, 0.98, r + (0.5 - fbm) * 0.75);
    let a = clamp(edge * smoothstep(0.1 + age * 0.4, 0.5 + age * 0.35, fbm * 0.9 + (1.0 - r) * 0.5) * 1.5, 0.0, 1.0) * i.col.a;
    if (a < 0.004) {
      discard;
    }
    let temp = i.col.r * (0.52 + (1.0 - r) * 0.42 + (fbm - 0.5) * 1.5) - age * (0.55 + i.col.g * 0.75);
    let nz_s = sqrt(max(1.0 - r * r, 0.08));
    let ndl = clamp(dot(normalize(vec3(i.uv * 0.8, nz_s)), i.sun_b) * 0.55 + 0.45, 0.0, 1.0);
    let soot = vec3(0.045, 0.04, 0.036) * (0.7 + 0.9 * n2)
      * (g.sun_col.rgb * ndl * i.lit_sh + mix(g.hemi_gnd.rgb, g.hemi_sky.rgb, 0.6)) / PI;
    var c = mix(soot, vec3(0.75, 0.085, 0.012), smoothstep(0.02, 0.3, temp));
    c = mix(c, vec3(2.5, 0.62, 0.07), smoothstep(0.24, 0.55, temp));
    c = mix(c, vec3(5.2, 2.7, 0.75), smoothstep(0.55, 0.98, temp));
    let fw = fow_at(i.w.xz);
    return vec4(finish(c, i.w.w, fw, i.w.xyz) * a, a);
  }
  if (i.kind > 10.5) {
    if (r >= 1.0) {
      discard;
    }
    let n = textureSampleLevel(t_noise, s_rep, i.uv * 0.7 + vec2(seed * 4.7, seed * 2.3), 0.0).r;
    var a = 0.0;
    if (i.kind < 11.5) {
      // A hard bright lip with dust dragged along behind it.
      let lip = smoothstep(0.82, 0.945, r) * smoothstep(1.0, 0.955, r);
      let wake = smoothstep(0.3, 0.92, r) * smoothstep(1.0, 0.92, r);
      a = lip * smoothstep(0.15, 0.7, n) + wake * wake * 0.5 * smoothstep(0.25, 0.75, n);
    } else {
      a = pow(smoothstep(0.5, 0.97, r), 3.0) * smoothstep(1.0, 0.972, r) * (0.6 + 0.6 * n);
    }
    a = clamp(a, 0.0, 1.0) * i.col.a;
    let lit = srgb_dec(i.col.rgb) * (g.sun_col.rgb * 0.85 * mix(0.35, 1.0, i.lit_sh) + g.hemi_sky.rgb) / PI;
    let fw = fow_at(i.w.xz);
    return vec4(finish(lit, i.w.w, fw, i.w.xyz) * a, a);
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

/* ---------- GPU-instanced 3D curved wind-swaying grass blade carpet ---------- */

struct GrassV {
  @builtin(position) p: vec4<f32>,
  @location(0) w: vec4<f32>,
  @location(1) n: vec3<f32>,
  @location(2) col: vec3<f32>,
  @location(3) tip: f32,
};

@vertex fn vs_grass(
  @location(0) local_pos: vec3<f32>,
  @location(1) local_nrm: vec3<f32>,
  @location(2) tip_t: f32,
  @builtin(instance_index) iid: u32,
) -> GrassV {
  var o: GrassV;
  let side_n = 116u;
  let ix = i32(iid % side_n) - i32(side_n / 2u);
  let iz = i32(iid / side_n) - i32(side_n / 2u);
  let gstep = g.grass_cfg.z;
  // Snap cell indices to world-space grid so grass NEVER swims when panning!
  let cell_x = floor(g.grass_cfg.x / gstep) + f32(ix);
  let cell_z = floor(g.grass_cfg.y / gstep) + f32(iz);
  let r1 = h31(vec3(cell_x, cell_z, 1.3));
  let r2 = h31(vec3(cell_x, cell_z, 5.7));
  let r3 = h31(vec3(cell_x, cell_z, 9.1));
  let r4 = h31(vec3(cell_x, cell_z, 13.7));
  let wx = (cell_x + 0.12 + r1 * 0.76) * gstep;
  let wz = (cell_z + 0.12 + r2 * 0.76) * gstep;
  let suv = clamp(vec2(wx, wz) * g.misc.y + 0.5, vec2(0.0), vec2(1.0));
  let sp = textureSampleLevel(t_splat, s_clamp, suv, 0.0);
  let h4 = textureSampleLevel(t_h, s_clamp, suv, 0.0);
  let wy = h4.g * 24.0 - 6.0;
  let ao = h4.b;
  let dist_c = length(vec2(wx - g.grass_cfg.x, wz - g.grass_cfg.y));
  let ring_fade = 1.0 - smoothstep(42.0, 56.0, dist_c);
  // Keep 100% off map border, roads, cliffs, bare sand/dirt, heavy concrete, water, and building footprints (ao < 0.36)!
  let in_map = step(abs(wx), g.misc.z - 5.0) * step(abs(wz), g.misc.z - 5.0);
  let meadow = textureSampleLevel(t_noise, s_rep, vec2(wx, wz) * 0.025, 0.0).r;
  let allow = g.grass_cfg.w
    * in_map
    * ring_fade
    * (1.0 - smoothstep(0.06, 0.20, sp.b))
    * (1.0 - smoothstep(0.18, 0.36, sp.g))
    * (1.0 - smoothstep(0.16, 0.42, sp.r))
    * (1.0 - smoothstep(0.68, 0.98, sp.a) * 0.55)
    * smoothstep(0.25, 0.65, wy)
    * smoothstep(0.36, 0.52, ao)
    * smoothstep(0.12, 0.52, meadow + r3 * 0.34);
  let h_scale = allow * (0.68 + r3 * 0.58) * (0.80 + 0.42 * meadow);
  if (h_scale < 0.08) {
    o.p = vec4(2.0, 2.0, 2.0, 1.0);
    o.w = vec4(0.0);
    o.n = vec3(0.0, 1.0, 0.0);
    o.col = vec3(0.0);
    o.tip = 0.0;
    return o;
  }
  let ang = r4 * 6.2831853;
  let ca = cos(ang);
  let sa = sin(ang);
  let w_scale = 0.95 + r1 * 0.62;
  var lp = vec3(
    (local_pos.x * ca - local_pos.z * sa) * w_scale,
    local_pos.y * h_scale,
    (local_pos.x * sa + local_pos.z * ca) * w_scale
  );
  // Smooth traveling wind waves across the entire grass field!
  let wind_ph = g.eye.w * 2.1 + wx * 0.16 + wz * 0.11;
  let gust = sin(wind_ph) * 0.55 + sin(wind_ph * 1.9 + wx * 0.09 - wz * 0.13) * 0.30 + 0.22;
  let sway = tip_t * tip_t * gust * 0.30 * h_scale;
  lp.x += sway * 0.85;
  lp.z += sway * 0.52;
  lp.y -= abs(sway) * 0.20;
  let wp = vec3(wx, wy - 0.05, wz) + lp;
  o.p = g.vp * vec4(wp, 1.0);
  o.w = vec4(wp, o.p.w);
  let rn = vec3(local_nrm.x * ca - local_nrm.z * sa, local_nrm.y, local_nrm.x * sa + local_nrm.z * ca);
  o.n = normalize(mix(rn, vec3(0.0, 1.0, 0.0), 0.42));
  // Rich dark grounded roots transitioning to lush golden-emerald sunlit tips!
  let turf = textureSampleLevel(t_la, s_rep, vec2(wx, wz) * g.tints[0].w, 0, 2.0).rgb * g.tints[0].rgb;
  let shade_v = 0.78 + r2 * 0.46;
  let root_to_tip = mix(0.22, 1.48, tip_t);
  let warm_tip = mix(vec3(0.84, 0.98, 0.76), vec3(1.18, 1.14, 0.78), tip_t * (0.35 + 0.65 * r3));
  o.col = turf * shade_v * root_to_tip * warm_tip * mix(0.45, 1.0, ao);
  o.tip = tip_t;
  return o;
}

@fragment fn fs_grass(i: GrassV) -> @location(0) vec4<f32> {
  if (g.heat_n.w > -1000.0 && i.w.y < g.heat_n.w) {
    discard;
  }
  let v = normalize(g.eye.xyz - i.w.xyz);
  let n = normalize(i.n);
  let sh = shadow(i.w.xyz, vec3(0.0, 1.0, 0.0), i.p.xy) * clouds(i.w.xyz);
  var c = shade(i.col, n, v, 0.62, 0.0, 0.58, sh);
  // Warm backlit subsurface translucency through sunlit grass tips!
  let back = pow(clamp(dot(v, -g.sun.xyz), 0.0, 1.0), 2.5) * 0.45 + 0.22;
  c += i.col * g.sun_col.rgb * (back * i.tip * 0.72 * sh / PI);
  c += point_lights(i.w.xyz, n, v, i.col, 0.62, 0.0);
  let fw = fow_at(i.w.xz);
  return vec4(finish(c, i.w.w, fw, i.w.xyz), 1.0);
}
