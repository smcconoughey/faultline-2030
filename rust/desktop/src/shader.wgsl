// Battlefield shaders, ported from the browser game's three.js materials:
// terrMat and the water material in render.js, makeMat in kit.js.
// Lighting approximates MeshStandardMaterial (sun + hemisphere + sky
// environment), then ACES filmic tone mapping and sRGB output like the
// WebGL renderer, then distance fog and fog-of-war darkening.

struct G {
  vp: mat4x4<f32>,
  svp: mat4x4<f32>,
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

fn aces(c0: vec3<f32>) -> vec3<f32> {
  var c = c0 * g.sun.w / 0.6;
  let mi = mat3x3<f32>(vec3(0.59719, 0.07600, 0.02840), vec3(0.35458, 0.90834, 0.13383), vec3(0.04823, 0.01566, 0.83777));
  let mo = mat3x3<f32>(vec3(1.60475, -0.10208, -0.00327), vec3(-0.53108, 1.10813, -0.07276), vec3(-0.07367, -0.00605, 1.07602));
  c = mi * c;
  let a = c * (c + 0.0245786) - 0.000090537;
  let b = c * (0.983729 * c + 0.4329510) + 0.238081;
  return clamp(mo * (a / b), vec3(0.0), vec3(1.0));
}
fn to_srgb(c: vec3<f32>) -> vec3<f32> {
  return select(1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3(0.0031308));
}
fn srgb_dec(c: vec3<f32>) -> vec3<f32> {
  return select(pow((c + 0.055) / 1.055, vec3(2.4)), c / 12.92, c <= vec3(0.04045));
}

fn shadow(wp: vec3<f32>) -> f32 {
  if (g.sun_col.w < 0.5) {
    return 1.0;
  }
  let c = g.svp * vec4(wp, 1.0);
  let p = c.xyz / c.w;
  let uv = vec2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
  if (uv.x < 0.0 || uv.y < 0.0 || uv.x > 1.0 || uv.y > 1.0 || p.z > 1.0) {
    return 1.0;
  }
  let texel = 1.0 / f32(textureDimensions(t_shadow).x);
  var s = 0.0;
  for (var i = -1; i <= 1; i++) {
    for (var j = -1; j <= 1; j++) {
      s += textureSampleCompareLevel(t_shadow, s_cmp, uv + vec2(f32(i), f32(j)) * texel, p.z - 0.0012);
    }
  }
  return s / 9.0;
}

// MeshStandardMaterial-like: Lambert + GGX sun, hemisphere light, sky environment.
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
  col += diff * mix(g.hemi_gnd.rgb, g.hemi_sky.rgb, n.y * 0.5 + 0.5) / PI;
  let up = mix(g.env_hor.rgb, g.env_top.rgb, clamp(n.y, 0.0, 1.0));
  let env = select(up, mix(g.env_hor.rgb, g.env_gnd.rgb, clamp(-n.y * 3.0, 0.0, 1.0)), n.y < 0.0);
  col += diff * env * env_int;
  let r = reflect(-v, n);
  let envr = select(mix(g.env_hor.rgb, g.env_top.rgb, clamp(r.y, 0.0, 1.0)), g.env_gnd.rgb, r.y < 0.0);
  let fe = f0 + (max(vec3(1.0 - rough), f0) - f0) * pow(1.0 - ndv, 5.0);
  col += fe * envr * env_int * (1.0 - rough * 0.75);
  return col;
}

// Drifting cloud shadows: 1 in sunlight, down to 1 - darkness under cloud.
fn clouds(wp: vec3<f32>) -> f32 {
  if (g.cloud.x < 0.01) {
    return 1.0;
  }
  // Clouds sit high above, so their shadow lands along the sun's direction.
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

// tone map, sRGB, distance fog, low mist, colour grade, fog of war
fn finish(c: vec3<f32>, depth: f32, fow_k: f32, wp: vec3<f32>) -> vec3<f32> {
  var o = to_srgb(aces(c));
  // Mist pools in the low ground and thickens with distance.
  if (g.haze.w > 0.0) {
    let n = textureSampleLevel(t_noise, s_rep, wp.xz * 0.006 + vec2(g.eye.w * 0.002, 0.0), 0.0).g;
    let low = smoothstep(4.5, -0.5, wp.y) * (0.55 + 0.45 * n);
    let far = smoothstep(60.0, 420.0, depth);
    o = mix(o, g.haze.rgb, clamp(g.haze.w * (low * 0.55 + far * 0.6), 0.0, 0.8));
  }
  o = mix(o, g.fog.rgb, smoothstep(g.fog.w, g.misc.x, depth));
  // Grade: tint the shadows and highlights, then saturation and contrast.
  let l = lumi(o);
  let st = g.grade_a.rgb / max(lumi(g.grade_a.rgb), 0.02);
  let ht = g.grade_b.rgb / max(lumi(g.grade_b.rgb), 0.02);
  o = o * mix(vec3(1.0), st, (1.0 - l) * (1.0 - l) * 0.2);
  o = o * mix(vec3(1.0), ht, l * l * 0.2);
  let l2 = lumi(o);
  o = mix(vec3(l2), o, g.grade_a.w);
  o = (o - 0.45) * g.grade_b.w + 0.45;
  return clamp(o, vec3(0.0), vec3(1.0)) * fow_k;
}
fn fow_at(xz: vec2<f32>) -> f32 {
  let uv = clamp(xz * g.misc.y + 0.5, vec2(0.0), vec2(1.0));
  return textureSampleLevel(t_fow, s_clamp, uv, 0.0).r;
}

/* ---------- loose ground cover: leaf litter, drifting snow and sand, tracks ---------- */

// The way the wind blows (weather.rs WIND) and the speed of its gusts.
const WIND: vec2<f32> = vec2<f32>(-0.872, -0.49);
const GUST_SPEED: f32 = 6.5;

// One sheet of fallen leaves: a leaf to a cell, each turned its own way.
// Returns its colour and how much of the ground it hides.
fn leaf_sheet(p: vec2<f32>, cells: f32, seed: f32, amount: f32, px: f32) -> vec4<f32> {
  // Each sheet lies at its own angle and wanders, so no rows show.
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
  // Pointed at both ends, a dark rib down the middle.
  let d = abs(u.x) / 0.17 + (u.y / 0.34) * (u.y / 0.34);
  let shape = 1.0 - smoothstep(0.7, 1.0, d);
  let rib = 1.0 - 0.3 * (1.0 - smoothstep(0.0, 0.035, abs(u.x)));
  var c = mix(g.leaf_a.rgb, g.leaf_b.rgb, smoothstep(0.25, 0.75, r2));
  c = mix(c, (g.leaf_a.rgb + g.leaf_b.rgb) * 0.28 + vec3(0.05, 0.02, 0.0), step(0.72, r3));
  c = c * (0.6 + 0.7 * r1) * rib;
  let here = step(r3 * 0.999, amount);
  // Too far off to tell leaf from leaf: an even litter instead.
  let far = smoothstep(0.3, 0.75, px * cells);
  let flat_c = mix(g.leaf_a.rgb, g.leaf_b.rgb, 0.5) * 0.85;
  return vec4(mix(c, flat_c, far), mix(shape * here, amount * 0.5, far));
}

// Gusts crossing the map in bands, as weather.rs has them (roughly).
fn gust_at(p: vec2<f32>) -> f32 {
  let along = dot(p, WIND) - g.eye.w * GUST_SPEED;
  let across = dot(p, vec2(-WIND.y, WIND.x));
  let n = textureSampleLevel(t_noise, s_rep, vec2(along / 420.0, across / 700.0), 0.0).r;
  return smoothstep(0.4, 0.68, n);
}

// Loose grains streaming over the ground with the wind: thin veins that
// run downwind and never repeat. 0-1.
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
};

// Dress the ground at `wp`: `sp` is the splat (alt, rock, road, pad).
fn ground_cover(col0: vec3<f32>, rough0: f32, wp: vec3<f32>, sp: vec4<f32>, dx: vec2<f32>, dy: vec2<f32>, n_lo: f32, n_hi: f32) -> Ground {
  var o: Ground;
  o.col = col0;
  o.rough = rough0;
  let kind = g.cover.x;
  let p = wp.xz;
  let uv = clamp(p * g.misc.y + 0.5, vec2(0.0), vec2(1.0));
  let trail = textureSampleLevel(t_trail, s_clamp, uv, 0.0);
  let tr = trail.r;
  // Desire paths: ground that armies keep crossing wears thin. Read wide
  // and soft, so it shows as a beaten way and not as wheel marks.
  let e = 1.6 * g.misc.y;
  let wide = (trail.g * 2.0 + textureSampleLevel(t_trail, s_clamp, uv + vec2(e, 0.0), 0.0).g + textureSampleLevel(t_trail, s_clamp, uv - vec2(e, 0.0), 0.0).g
    + textureSampleLevel(t_trail, s_clamp, uv + vec2(0.0, e), 0.0).g + textureSampleLevel(t_trail, s_clamp, uv - vec2(0.0, e), 0.0).g) / 6.0;
  let worn = smoothstep(0.05, 0.7, wide) * (1.0 - max(sp.b, sp.a)) * smoothstep(0.05, 0.5, wp.y) * (0.75 + 0.5 * n_hi);
  // Where something has just passed, and the lip it pushed up either side.
  let pressed = smoothstep(0.06, 0.5, tr);
  let lip = smoothstep(0.01, 0.07, tr) * (1.0 - smoothstep(0.07, 0.22, tr));
  let dry = smoothstep(0.05, 0.5, wp.y) * (1.0 - sp.g * 0.8);
  let paved = max(sp.b, sp.a);
  let amt = g.cover.y;
  // Where the wind leaves things: against walls, rocks and rises, under trees.
  let bank = textureSampleLevel(t_drift, s_clamp, uv, 0.0).r;
  let px = max(length(dx), length(dy));
  if (kind < 0.5) {
    // Bare ground: a faint scuff.
    o.col = col0 * (1.0 - 0.14 * pressed * (1.0 - paved) * dry);
    o.col = mix(o.col, dot(o.col, vec3(0.33)) * vec3(1.02, 0.9, 0.74), worn * 0.4);
  } else if (kind < 1.5) {
    // Snow: powder streaming over the surface, tracks packed down to blue ice-shadow.
    let g1 = gust_at(p);
    let veins = drift_veins(p, dx, dy) * (0.35 + 0.65 * g1) * amt * dry;
    // Drifts banked up against whatever stands in the wind.
    let drifted = smoothstep(0.15, 0.6, bank * (0.6 + 0.8 * n_hi)) * dry;
    o.col = mix(o.col, vec3(0.97, 0.98, 1.0), drifted * 0.85 * (1.0 - pressed));
    o.col = mix(o.col, vec3(1.0, 1.0, 1.0), veins * 0.75 * (1.0 - pressed * 0.7));
    let rut = pressed * (1.0 - paved * 0.5) * dry * (0.8 + 0.4 * n_hi);
    o.col = mix(o.col, o.col * vec3(0.52, 0.6, 0.76), rut * 0.85);
    o.col = o.col + vec3(0.12) * lip * dry;
    o.rough = mix(o.rough, 0.28, rut * 0.6);
    // Trodden snow: grey, packed, a little of the ground showing.
    o.col = mix(o.col, mix(col0, vec3(0.6, 0.63, 0.7), 0.6) * 0.82, worn * 0.42);
  } else if (kind < 2.5) {
    // Fallen leaves. The wind sweeps open ground nearly clean and heaps
    // them wherever something stops them; a gust sends the loose ones
    // skittering on, and units plough lanes through the heaps.
    let g1 = gust_at(p);
    let ragged = bank * (0.55 + 0.9 * n_hi) + (n_lo - 0.5) * 0.12;
    // A heap's edge creeps and frays as gusts work on it.
    let heap = smoothstep(0.16, 0.5, ragged - g1 * 0.05) * dry;
    // Windrows: thin lines of leaves the last gust left behind.
    let along = dot(p, WIND);
    let across = dot(p, vec2(-WIND.y, WIND.x));
    let row = textureSampleLevel(t_noise, s_rep, vec2(along * 0.006, across * 0.055), 0.0).g;
    let strays = (0.03 + 0.3 * smoothstep(0.62, 0.8, row)) * dry * (1.0 - paved * 0.5) * amt;
    var amount = max(heap, strays) * (1.0 - pressed) * (1.0 - worn * 0.75);
    o.col = mix(o.col, dot(o.col, vec3(0.33)) * vec3(1.02, 0.9, 0.74), worn * 0.4);
    amount = clamp(amount + lip * 0.55 * dry * max(heap, 0.3), 0.0, 1.0);
    // Deep litter mats down dark and damp underneath.
    o.col = mix(o.col, mix(o.col, g.leaf_b.rgb, 0.35) * vec3(0.62, 0.5, 0.4), heap * (1.0 - pressed) * 0.6);
    o.col = o.col * (1.0 - 0.12 * pressed * (1.0 - paved));
    var acc = vec4(0.0);
    for (var k = 0; k < 4; k++) {
      let cells = 1.25 + f32(k) * 0.5;
      let sh = leaf_sheet(p, cells, f32(k) + 1.0, amount, px);
      acc = vec4(mix(acc.rgb, sh.rgb, sh.a), max(acc.a, sh.a));
    }
    // Loose leaves bowling along the ground with each gust.
    let run = leaf_sheet(p - WIND * g.eye.w * 5.0, 1.1, 9.0, g1 * 0.2 * amt * dry, px);
    acc = vec4(mix(acc.rgb, run.rgb, run.a), max(acc.a, run.a));
    o.col = mix(o.col, acc.rgb, acc.a);
    o.rough = mix(o.rough, 0.85, acc.a);
  } else if (kind < 3.5) {
    // Sand: grains streaming downwind, ruts where wheels and tracks ran.
    let g1 = gust_at(p);
    let veins = drift_veins(p, dx, dy) * (0.25 + 0.75 * g1) * amt * dry * (1.0 - paved * 0.3);
    let drifted = smoothstep(0.15, 0.6, bank * (0.6 + 0.8 * n_hi)) * dry * (1.0 - pressed);
    o.col = mix(o.col, o.col * 1.18 + vec3(0.08, 0.065, 0.04), drifted * 0.7);
    o.col = mix(o.col, o.col * 1.3 + vec3(0.1, 0.085, 0.06), veins * 0.6 * (1.0 - pressed * 0.6));
    let rut = pressed * (1.0 - paved * 0.75) * dry * (0.75 + 0.5 * n_hi);
    o.col = mix(o.col, o.col * vec3(0.66, 0.62, 0.58), rut * 0.8);
    o.col = o.col + o.col * 0.16 * lip * dry;
    o.col = mix(o.col, o.col * vec3(0.8, 0.77, 0.74), worn * 0.5);
  } else if (kind < 4.5) {
    // Ash: a grey dusting that wheels cut through, soot creeping downwind.
    let fall = smoothstep(0.35, 0.75, n_lo) * 0.5 * amt * dry * (1.0 - pressed);
    o.col = mix(o.col, vec3(0.2, 0.2, 0.21), fall);
    let veins = drift_veins(p, dx, dy) * gust_at(p) * amt * dry;
    o.col = mix(o.col, vec3(0.1, 0.1, 0.11), veins * 0.4);
    o.col = o.col * (1.0 - 0.2 * pressed * (1.0 - paved) * dry);
    o.col = mix(o.col, o.col * vec3(1.25, 1.18, 1.1) + vec3(0.03), worn * 0.4);
  } else {
    // Grassland: the wind runs over it in pale waves; wheels flatten it.
    let veins = drift_veins(p, dx, dy) * gust_at(p) * amt * dry * (1.0 - paved);
    o.col = mix(o.col, o.col * 1.22 + vec3(0.05, 0.05, 0.02), veins * 0.55);
    o.col = o.col * (1.0 - 0.22 * pressed * (1.0 - paved) * dry);
    o.col = mix(o.col, dot(o.col, vec3(0.33)) * vec3(1.02, 0.9, 0.74), worn * 0.45);
  }
  return o;
}

/* ---------- terrain (terrMat) ---------- */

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
fn lay(l: i32, uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> Lay {
  let sc = g.tints[l].w;
  var o: Lay;
  o.a = textureSampleGrad(t_la, s_rep, uv * sc, l, dx * sc, dy * sc).rgb * g.tints[l].rgb;
  o.n = textureSampleGrad(t_ln, s_rep, uv * sc, l, dx * sc, dy * sc).rgb;
  return o;
}
fn hb(w: f32, h: f32) -> f32 {
  return smoothstep(0.2, 0.8, w + (h - 0.5) * 1.4 * w * (1.0 - w));
}
fn nz(uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, k: f32) -> vec4<f32> {
  return textureSampleGrad(t_noise, s_rep, uv * k, dx * k, dy * k);
}

// Terrain height (map units) from the relief channel of the height texture.
fn relief_h(xz: vec2<f32>) -> f32 {
  let uv = clamp(xz * g.misc.y + 0.5, vec2(0.0), vec2(1.0));
  return textureSampleLevel(t_h, s_clamp, uv, 0.0).g * 24.0 - 6.0;
}
// How far a point stands above (+) or sits below (-) the ground around it:
// a ring at r and one at 2.6r, weighted toward the near one.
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
// Sedimentary banding on cliffs and steep rock.
fn strata(wp: vec3<f32>, n: f32) -> f32 {
  let y = wp.y + n * 1.4 + sin(wp.x * 0.05 + wp.z * 0.04) * 0.8;
  return 0.9 + 0.1 * sin(y * 3.3) + 0.06 * sin(y * 8.1 + 1.3);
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
    col = mix(col, q.a, w);
    pert = mix(pert, vec3(q.n.x - 0.5, 0.0, q.n.y - 0.5), w);
    rg = mix(rg, q.n.z, w);
  }
  if (sp.g > 0.004) {
    var bw = pow(abs(wn), vec3(5.0));
    bw = bw / (bw.x + bw.y + bw.z);
    let qx = lay(2, wp.zy, gx.zy, gy.zy);
    let qz = lay(2, wp.xy, gx.xy, gy.xy);
    let qy = lay(2, p, gx.xz, gy.xz);
    let a2 = qx.a * bw.x + qy.a * bw.y + qz.a * bw.z;
    let pr = vec3(0.0, qx.n.y - 0.5, qx.n.x - 0.5) * bw.x + vec3(qy.n.x - 0.5, 0.0, qy.n.y - 0.5) * bw.y + vec3(qz.n.x - 0.5, qz.n.y - 0.5, 0.0) * bw.z;
    let w = hb(sp.g, n3 * 0.5 + n2 * 0.5);
    col = mix(col, a2 * (0.82 + 0.36 * n2) * strata(wp, n2), w);
    pert = mix(pert, pr * 1.5, w);
    rg = mix(rg, qx.n.z * bw.x + qy.n.z * bw.y + qz.n.z * bw.z, w);
  }
  if (sp.a > 0.004) {
    let q = lay(5, p, gx.xz, gy.xz);
    let seam = min(1.0, step(0.975, fract(wp.x * 0.25)) + step(0.975, fract(wp.z * 0.25)));
    let a2 = q.a * (0.9 + 0.2 * n2) * (1.0 - 0.3 * seam);
    let w = smoothstep(0.3, 0.7, sp.a + (n3 - 0.5) * 0.3 * sp.a * (1.0 - sp.a) * 4.0);
    col = mix(col, a2, w);
    pert = mix(pert, vec3(q.n.x - 0.5, 0.0, q.n.y - 0.5) * 0.7, w);
    rg = mix(rg, q.n.z * 0.92, w);
  }
  let sb = sp.b + (n3 - 0.5) * 0.035;
  let rb = smoothstep(0.47, 0.53, sb);
  if (sb > 0.4) {
    let q = lay(4, p, gx.xz, gy.xz);
    var a2 = q.a * (0.86 + 0.2 * n2) * (0.92 + 0.16 * n1);
    a2 = mix(a2, vec3(0.74, 0.72, 0.64), smoothstep(0.53, 0.55, sb) * smoothstep(0.61, 0.59, sb) * 0.55 * step(0.22, n2));
    col = mix(col * mix(1.0, 0.82, smoothstep(0.4, 0.47, sb)), a2, rb);
    pert = mix(pert, vec3(q.n.x - 0.5, 0.0, q.n.y - 0.5) * 0.8, rb);
    rg = mix(rg, q.n.z * 0.9, rb);
  }
  // Slopes: worn earth on the flanks of hills, bare rock where it gets steep
  // (the splat only marks mesa cliffs), broken up by noise and kept off roads.
  let open = (1.0 - sp.a) * (1.0 - smoothstep(0.45, 0.55, sb)) * (1.0 - i.skirt);
  let flank = smoothstep(0.975, 0.9, wn.y) * open * smoothstep(0.25, 0.6, n2 * 0.6 + n3 * 0.4 + 0.1);
  if (flank > 0.004) {
    let q = lay(1, p, gx.xz, gy.xz);
    let w = hb(flank * 0.8, dot(q.a, vec3(0.5)) + (n3 - 0.5) * 0.5);
    col = mix(col, q.a * (0.88 + 0.2 * n2), w);
    pert = mix(pert, vec3(q.n.x - 0.5, 0.0, q.n.y - 0.5), w);
    rg = mix(rg, q.n.z, w);
  }
  let steep = smoothstep(0.9, 0.78, wn.y) * open * (1.0 - sp.g);
  if (steep > 0.004) {
    var bw = pow(abs(wn), vec3(5.0));
    bw = bw / (bw.x + bw.y + bw.z);
    let qx = lay(2, wp.zy, gx.zy, gy.zy);
    let qz = lay(2, wp.xy, gx.xy, gy.xy);
    let qy = lay(2, p, gx.xz, gy.xz);
    let a2 = qx.a * bw.x + qy.a * bw.y + qz.a * bw.z;
    let w = hb(steep, n3 * 0.5 + n2 * 0.5);
    col = mix(col, a2 * (0.82 + 0.36 * n2) * strata(wp, n2), w);
    pert = mix(pert, (vec3(0.0, qx.n.y - 0.5, qx.n.x - 0.5) * bw.x + vec3(qy.n.x - 0.5, 0.0, qy.n.y - 0.5) * bw.y + vec3(qz.n.x - 0.5, qz.n.y - 0.5, 0.0) * bw.z) * 1.5, w);
    rg = mix(rg, qx.n.z * bw.x + qy.n.z * bw.y + qz.n.z * bw.z, w);
  }
  // Big soft colour patches (meadow and bare earth, lichen, soot...) so the
  // ground never reads as one flat tile.
  if (g.patches.w > 0.0) {
    let pn = nz(p + vec2(71.0, 13.0), gx.xz, gy.xz, 0.0045).g * 0.6 + n1 * 0.4;
    let pk = g.patches.w * smoothstep(0.42, 0.7, pn) * open;
    let hue = mix(vec3(1.0), g.patches.rgb / max(lumi(g.patches.rgb), 0.01), 0.55);
    col = mix(col, lumi(col) * hue * 0.92, pk);
  }
  // Elevation: sun-bleached, drier ground up high, deeper colour in the lows.
  let hi = smoothstep(3.6, 9.0, wp.y) * (1.0 - i.skirt);
  col = mix(col, col * vec3(1.1, 1.06, 0.95) + vec3(0.012, 0.01, 0.006), hi * 0.7);
  let lo = smoothstep(1.9, 0.8, wp.y) * smoothstep(0.1, 0.5, wp.y);
  col = col * mix(1.0, 0.88, lo);
  let gc = ground_cover(col, rg, wp, sp, gx.xz, gy.xz, n2, n4);
  col = gc.col;
  rg = gc.rough;
  // Relief: crests catch light, hollows and the feet of slopes fall into
  // shade, so hills read at a glance from the RTS camera.
  let pr = prominence(wp.xz, wp.y, 4.0) * (1.0 - i.skirt);
  let ao = clamp(1.0 + pr * 0.075, 0.72, 1.15);
  col = col * ao;
  col = col * (0.9 + 0.2 * n4);
  let wet = smoothstep(0.55, 0.0, wp.y);
  col = mix(col, col * vec3(0.66, 0.68, 0.68), wet);
  rg = mix(rg, 0.25, wet * 0.8);
  // Caustics dance over the shallow bed.
  if (wp.y < 0.04 && g.misc.w < 0.5) {
    let t = g.eye.w;
    let ca = textureSampleLevel(t_noise, s_rep, p * 0.045 + vec2(t * 0.011, t * 0.007), 0.0).r;
    let cb = textureSampleLevel(t_noise, s_rep, p * 0.052 - vec2(t * 0.009, -t * 0.012), 0.0).g;
    let caus = pow(1.0 - abs(ca - cb), 10.0);
    col += col * caus * 1.4 * smoothstep(0.04, -0.6, wp.y) * smoothstep(-4.5, -1.2, wp.y);
  }
  // Light the ground as if its slopes were steeper than they are, so gentle
  // hills still show a lit and a shaded side from the high RTS camera.
  let wl = normalize(vec3(wn.x * 1.9, wn.y, wn.z * 1.9));
  let n = normalize(wl + pert * 1.7);
  let v = normalize(g.eye.xyz - wp);
  let c = shade(col, n, v, clamp(rg, 0.08, 1.0), 0.0, 0.35, shadow(wp) * clouds(wp));
  let fw = fow_at(wp.xz);
  return vec4(finish(c, i.w.w, mix(0.04, 1.0, fw * fw * 0.4 + fw * 0.6), wp), 1.0);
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
  // Two swells crossing, and a fine chop on top.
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
  // Water colour: turquoise over sand, deepening to the ocean colour.
  var col = mix(g.shallow.rgb * 1.12, g.shallow.rgb, smoothstep(0.0, 0.5, depth));
  col = mix(col, g.deep.rgb, smoothstep(0.25, 2.4, depth));
  col = col * (0.82 + 0.18 * a) * mix(1.0, 0.75, (1.0 - cl));
  // Light scattering up through the near side of each swell.
  col += g.shallow.rgb * 0.1 * smoothstep(0.55, 0.75, a + b * 0.3) * smoothstep(0.3, 2.5, depth);
  // Sky reflection.
  let r = reflect(-vd, n);
  let refl = mix(g.env_hor.rgb, g.env_top.rgb, clamp(r.y * 1.4, 0.0, 1.0)) * sky_l;
  col = mix(col, refl, clamp(fr * 1.3 + 0.05, 0.0, 0.6));
  // Sun glint and glitter on the chop.
  let rs = max(dot(reflect(-g.sun.xyz, n), vd), 0.0);
  let spec = pow(rs, 90.0) * 1.4 + pow(rs, 600.0) * 6.0 * smoothstep(0.55, 0.8, c0);
  col += g.sun_col.rgb * 0.38 * spec * cl;
  // Surf: a band where the water meets the shore and lines rolling in.
  let brk = smoothstep(0.35, 0.75, b + c0 * 0.5);
  let edge = smoothstep(0.3, 0.0, depth);
  let roll = smoothstep(0.75, 1.0, sin(depth * 7.0 - g.eye.w * 1.6 + a * 7.0)) * smoothstep(1.1, 0.15, depth) * brk;
  let foam = clamp(edge * (0.55 + 0.45 * brk) + roll * 0.8, 0.0, 1.0);
  col = mix(col, vec3(0.92, 0.95, 0.96) * (0.6 + 0.4 * cl) * g.sun_col.rgb / max(lumi(g.sun_col.rgb), 0.01) * 0.9, foam * 0.8);
  var al = max(mix(0.42, 0.95, smoothstep(0.0, 2.2, depth)), foam);
  if (ice > 0.5) {
    // Frozen water: wind-polished blue ice, cracks, and snow drifted across it.
    let crack = smoothstep(0.016, 0.0, abs(ns(p * 0.05).b - 0.5)) * 0.7 + smoothstep(0.01, 0.0, abs(ns(p * 0.13 + 0.3).r - 0.5)) * 0.4;
    let drift = smoothstep(0.4, 0.72, ns(vec2(p.x * 0.018 + p.y * 0.04, p.y * 0.012 - p.x * 0.022)).r * 0.7 + a * 0.3);
    let clear = mix(vec3(0.36, 0.56, 0.7), vec3(0.52, 0.7, 0.82), b);
    col = mix(clear, vec3(0.86, 0.91, 0.96), drift);
    col = mix(col, vec3(0.9, 0.93, 0.96), smoothstep(0.6, 0.0, depth));
    col -= crack * vec3(0.16, 0.12, 0.08) * (1.0 - drift);
    let gl = pow(max(dot(reflect(-g.sun.xyz, vec3(0.0, 1.0, 0.0)), vd), 0.0), 18.0);
    col += g.sun_col.rgb * 0.06 * gl * (1.0 - drift) * cl;
    col = col * mix(1.0, 0.8, 1.0 - cl);
    al = 1.0;
  }
  let fw = fow_at(wp.xz);
  return vec4(finish(col, i.w.w, mix(0.04, 1.0, fw * fw * 0.4 + fw * 0.6), wp), al);
}

/* ---------- models (makeMat) ---------- */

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
  // Team paint: a little deeper than the flat swatch, worn like the rest.
  let tpaint = i.team.rgb * (0.78 + 0.3 * vn3(i.obj * 5.0 + 3.0));
  tn = mix(tn, tpaint, i.mat.x);
  var skc = vec3(1.0);
  if (i.kind == 1u) {
    let s4 = textureSampleGrad(t_skin, s_clamp, suv, duvx, duvy);
    if (s4.g - max(s4.r, s4.b) > 0.3) {
      discard;
    }
    let tk = clamp(min(s4.r, s4.b) - s4.g, 0.0, 1.0);
    skc = mix(max((s4.rgb - tk * vec3(1.0, 0.0, 1.0)) / max(1.0 - tk, 0.05), vec3(0.0)), i.team.rgb * 1.15, tk);
  }
  if (i.kind == 2u) {
    let lf = textureSampleGrad(t_leaf, s_clamp, suv, duvx, duvy);
    if (lf.a < 0.3) {
      discard;
    }
    diff = diff * lf.rgb;
    tn = vec3(1.0);
  }
  // Foliage recoloured for the map's season (autumn woods, dry grass...),
  // keeping its light and dark: leaves only, never trunks.
  if (fol && i.dust.w > 0.0) {
    let leafy = select(smoothstep(0.004, 0.035, diff.g - max(diff.r, diff.b)), 1.0, i.kind == 2u);
    let rc = i.dust.rgb * (lumi(diff) / max(lumi(i.dust.rgb), 0.01));
    diff = mix(diff, rc, leafy * i.dust.w);
  }
  let wr = vn3(i.obj * 7.0) * 0.5 + vn3(i.obj * 23.0) * 0.5;
  let card = i.kind == 2u;
  let soft = select(1.0 - max(i.mat.z, i.mat.w), 0.0, card);
  let streak = vn3(vec3(i.obj.x * 9.0, i.obj.y * 1.3, i.obj.z * 9.0));
  var base = diff * tn * skc * i.tint.rgb * (0.84 + 0.3 * wr) * (1.0 - 0.22 * soft * smoothstep(0.55, 0.9, streak) * i.mat.y);
  var g_sr = 0.5;
  var an = abs(i.on);
  an = an / max(an.x + an.y + an.z, 1e-5);
  // photo concrete projected along the object axes (buildings)
  if (mode > 2.5 && mode < 3.5 && i.kind < 3u) {
    var bw = pow(an, vec3(4.0));
    bw = bw / max(bw.x + bw.y + bw.z, 1e-9);
    let s = g.tri.w;
    let tc = tri3(t_ta, i.obj * s, bw, dox * s, doy * s);
    let tm = i.dust.w * (1.0 - i.mat.x) * (1.0 - i.mat.z) * step(i.mat.w, 0.01);
    base = base * mix(vec3(1.0), tc * g.tri.rgb, tm);
  }
  // painted building surfaces (brick, tile, corrugated...)
  if (i.kind >= 3u && !fol) {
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
    let sc = textureSampleGrad(t_sa, s_rep, tp.zy, l, dx.zy, dy.zy) * bw.x + textureSampleGrad(t_sa, s_rep, ty, l, tdx, tdy) * bw.y + textureSampleGrad(t_sa, s_rep, tp.xy, l, dx.xy, dy.xy) * bw.z;
    let n1 = textureSampleGrad(t_sn, s_rep, tp.zy, l, dx.zy, dy.zy).z;
    let n2 = textureSampleGrad(t_sn, s_rep, ty, l, tdx, tdy).z;
    let n3 = textureSampleGrad(t_sn, s_rep, tp.xy, l, dx.xy, dy.xy).z;
    base = mix(sc.rgb * i.tint.rgb * (0.84 + 0.3 * wr), base * sc.rgb * 2.19, sc.a);
    g_sr = n1 * bw.x + n2 * bw.y + n3 * bw.z;
  }
  let wn = normalize(i.n);
  let du = i.pb.w * soft * clamp(smoothstep(1.5, 0.1, i.obj.y) * 0.75 + max(wn.y, 0.0) * 0.35, 0.0, 1.0) * smoothstep(0.25, 0.75, fb3(i.obj * 2.3 + 5.0));
  if (fol && !card && i.mat.w < 0.001) {
    base = base * (0.7 + 0.55 * vn3(vec3(i.obj.x * 16.0, i.obj.y * 1.6, i.obj.z * 16.0)));
  }
  if (!fol) {
    let lm = dot(base, vec3(0.3, 0.59, 0.11));
    base = mix(vec3(lm), base, mix(0.8, 1.0, max(i.mat.x, step(0.01, i.mat.w))));
  }
  var albedo = mix(base, i.dust.rgb * (0.8 + 0.3 * wr), du * 0.7);
  var rough = clamp(mix(i.col.a + (wr - 0.5) * 0.22 + (g_sr - 0.5) * 0.5, 0.95, du * 0.8), 0.08, 1.0);
  // Team paint is glossier than bare armour.
  rough = mix(rough, 0.32, i.mat.x * 0.7);
  // Buildings wear the weather of their map: snow lying on roofs and
  // ledges and banked against the walls, blown leaves caught on the flat
  // parts, sand and ash settled on everything that faces up.
  if (mode > 2.5 && mode < 3.5 && g.cover.x > 0.5 && i.mat.w < 0.01) {
    let kind = g.cover.x;
    let amt = g.cover.y;
    let flat_up = smoothstep(0.3, 0.8, wn.y);
    let lying = fb3(i.w.xyz * 0.55 + 3.0);
    let foot = smoothstep(1.3, 0.0, i.obj.y) * (0.5 + 0.8 * fb3(i.w.xyz * 0.9));
    if (kind < 1.5) {
      let k = clamp(flat_up * smoothstep(0.34, 0.62, lying + 0.2 * amt) + foot * 0.45, 0.0, 1.0) * (0.6 + 0.4 * amt);
      albedo = mix(albedo, vec3(0.93, 0.95, 1.0), k * 0.78);
      rough = mix(rough, 0.8, k);
    } else if (kind < 2.5) {
      // Single leaves, thicker where the roof is sheltered and at the foot of the walls.
      let q = i.w.xyz * 3.1;
      let id = floor(q);
      let r1 = h31(id);
      let f = fract(q) - 0.5;
      let leaf = (1.0 - smoothstep(0.16, 0.3, length(f.xz * vec2(1.0 + r1, 2.0 - r1)))) * step(1.0 - (0.1 + 0.4 * smoothstep(0.45, 0.75, lying)) * amt, h31(id + 7.3));
      let c = mix(g.leaf_a.rgb, g.leaf_b.rgb, r1) * (0.65 + 0.6 * h31(id + 2.1));
      albedo = mix(albedo, c, clamp(leaf * flat_up + foot * 0.25 * step(0.55, h31(floor(i.w.xyz * 4.0))), 0.0, 1.0));
    } else if (kind < 3.5) {
      let k = clamp(flat_up * (0.25 + 0.6 * lying) + foot * 0.75, 0.0, 1.0) * (0.5 + 0.5 * amt);
      albedo = mix(albedo, g.env_gnd.rgb * 1.08, k * 0.6);
      rough = mix(rough, 0.92, k);
    } else if (kind < 4.5) {
      let k = clamp(flat_up * (0.3 + 0.6 * lying) + foot * 0.4, 0.0, 1.0) * amt;
      albedo = mix(albedo, vec3(0.17, 0.17, 0.18), k * 0.55);
    } else {
      albedo = mix(albedo, g.env_gnd.rgb, foot * 0.35);
    }
  }
  let metal = select(i.mat.z, 0.0, fol);
  let emis = select(i.mat.w, 0.0, fol);
  let v = normalize(g.eye.xyz - i.w.xyz);
  var n = wn;
  if (card) {
    n = select(wn, -wn, dot(wn, v) < -0.2);
  }
  var c = shade(albedo, n, v, rough, metal, 1.0, shadow(i.w.xyz) * clouds(i.w.xyz));
  c += albedo * emis * 3.5 + vec3(1.0, 0.85, 0.6) * i.pc.w;
  // Rim light: silhouettes pick up the sky so units read against the ground.
  if (!fol) {
    let rim = pow(1.0 - max(dot(n, v), 0.0), 3.0) * smoothstep(-0.2, 0.6, n.y + 0.4);
    c += rim * (g.env_top.rgb * 0.9 + g.sun_col.rgb * 0.08) * (0.35 + 0.65 * albedo);
  }
  c = min(c, vec3(30.0));
  let fw = fow_at(i.w.xz);
  return vec4(finish(c, i.w.w, mix(0.12, 1.0, fw), i.w.xyz), 1.0);
}

// placement ghost: flat translucent tint
@fragment fn fs_ghost(i: MV) -> @location(0) vec4<f32> {
  let l = max(dot(normalize(i.n), g.sun.xyz), 0.0) * 0.45 + 0.55;
  return vec4(i.tint.rgb * l, 0.45);
}

// Hidden behind a building: a flat team-coloured silhouette with a
// brighter rim, so the unit's shape reads through the roof.
@fragment fn fs_xray(i: MV) -> @location(0) vec4<f32> {
  if (i.obj.y > i.team.w) {
    discard;
  }
  let v = normalize(g.eye.xyz - i.w.xyz);
  let rim = 1.0 - abs(dot(normalize(i.n), v));
  let c = mix(i.team.rgb * 1.15 + vec3(0.06), vec3(1.0), rim * rim * 0.6);
  return vec4(c, 0.5 + rim * 0.4);
}

/* ---------- sun shadow map ---------- */

struct SV {
  @builtin(position) p: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) @interpolate(flat) kind: u32,
};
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
    if (textureSampleLevel(t_leaf, s_rep, i.uv, 0.0).a < 0.3) {
      discard;
    }
  }
}


/* ---------- effects: smoke, fire, sparks, tracers, rings, scorch, weather ---------- */

struct FxV {
  @builtin(position) p: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) col: vec4<f32>,
  @location(2) @interpolate(flat) kind: f32,
  @location(3) w: vec3<f32>,
  @location(4) @interpolate(flat) seed: f32,
};
// Kinds: 0 smoke, 1 glow, 2 streak, 3 ring, 4-5 ground disc. Weather, which
// belongs to the scene (lit, shadowed, fogged, hidden by the fog of war and
// never drawn close to the lens): 6 mote, 7 flat card, 8 wisp, 9 glint.
@vertex fn vs_fx(@builtin(vertex_index) k: u32, @location(0) pos: vec4<f32>, @location(1) col: vec4<f32>, @location(2) axis: vec4<f32>, @location(3) side: vec4<f32>) -> FxV {
  var corners = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0));
  let c = corners[k];
  let kind = axis.w;
  let ctr = pos.xyz;
  let s = pos.w;
  var wp: vec3<f32>;
  let f = normalize(ctr - g.eye.xyz);
  let weather = kind > 5.5;
  let card = weather && kind < 7.5 && kind > 6.5;
  let len = length(axis.xyz);
  if (card) {
    wp = ctr + axis.xyz * 0.5 * c.y + side.xyz * 0.5 * c.x;
  } else if (kind > 2.5 && !weather) {
    wp = ctr + vec3(c.x * s * 0.5, 0.0, c.y * s * 0.5);
  } else if ((kind > 1.5 && !weather) || (weather && len > 1e-4)) {
    // Weather is never drawn shorter along its path than it is wide.
    let ax = select(axis.xyz, axis.xyz / max(len, 1e-4) * max(len, s), weather);
    let across = normalize(cross(ax, f) + vec3(1e-5, 0.0, 0.0)) * s * 0.5;
    wp = ctr + ax * 0.5 * c.y + across * c.x;
  } else {
    let r = normalize(cross(f, vec3(0.0, 1.0, 0.0)));
    let u = cross(r, f);
    wp = ctr + (r * c.x + u * c.y) * s * 0.5;
  }
  var o: FxV;
  o.p = g.vp * vec4(wp, 1.0);
  o.uv = c;
  o.col = col;
  o.kind = kind;
  o.w = ctr;
  o.seed = side.w;
  if (weather) {
    let fw = fow_at(ctr.xz);
    let show = smoothstep(0.03, 0.45, fw) * smoothstep(5.0, 14.0, distance(ctr, g.eye.xyz));
    if (kind > 8.5) {
      o.col = vec4(col.rgb * show, 0.0);
    } else {
      // Lit once, at its centre: sun (through building, tree and cloud
      // shadow) and sky, then the scene's own tone map, fog and grade.
      var facing = 0.6;
      var up = 0.8;
      if (card) {
        let n = normalize(cross(axis.xyz, side.xyz));
        facing = abs(dot(n, g.sun.xyz)) * 0.8 + 0.2;
        up = abs(n.y) * 0.4 + 0.5;
      }
      let sh = shadow(ctr) * clouds(ctr);
      let light = (g.sun_col.rgb * facing * sh + mix(g.hemi_gnd.rgb, g.hemi_sky.rgb, up)) / PI + mix(g.env_hor.rgb, g.env_top.rgb, 0.5) * 0.35;
      let depth = (g.vp * vec4(ctr, 1.0)).w;
      let a = col.a * show;
      o.col = vec4(finish(col.rgb * light, depth, mix(0.12, 1.0, fw), ctr) * a, a);
    }
  }
  return o;
}
@fragment fn fs_fx(i: FxV) -> @location(0) vec4<f32> {
  let r = length(i.uv);
  var a = 0.0;
  if (i.kind < 0.5) {
    let n = textureSampleLevel(t_noise, s_rep, i.uv * 0.22 + i.w.xz * 0.031, 0.0).r;
    a = clamp(smoothstep(1.0, 0.25, r) * (0.45 + 1.1 * n), 0.0, 1.0);
  } else if (i.kind < 1.5 || i.kind > 8.5) {
    let q = max(1.0 - r, 0.0);
    a = q * q;
  } else if (i.kind < 2.5) {
    a = (1.0 - abs(i.uv.x)) * smoothstep(1.0, 0.5, abs(i.uv.y));
  } else if (i.kind < 3.5) {
    a = smoothstep(0.62, 0.86, r) * smoothstep(1.0, 0.9, r);
  } else if (i.kind < 5.5) {
    let q = smoothstep(1.0, 0.0, r);
    a = q * q;
  } else if (i.kind < 6.5) {
    a = smoothstep(1.0, 0.4, r);
  } else if (i.kind < 7.5) {
    // A leaf: pointed at both ends.
    a = 1.0 - smoothstep(0.7, 1.0, abs(i.uv.x) + i.uv.y * i.uv.y);
  } else {
    // A ragged ribbon: strands running along its length.
    let n = textureSampleLevel(t_noise, s_rep, vec2(i.uv.x * 0.4 + i.seed * 0.37, i.uv.y * 0.07 + i.seed * 0.11), 0.0).r;
    a = smoothstep(1.0, 0.1, r) * clamp(0.2 + 1.4 * n, 0.0, 1.0);
  }
  return i.col * a;
}
