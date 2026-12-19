/* ---------- linear HDR TAA, volumetric sun shafts & post-processing ----------
   Stage A (`fs_taa`, Rgba16Float):
   - Reprojects world depth via `inv_vp` -> `prev_vp` with 3x3 YCoCg variance
     clamping to eliminate foliage, grass, wire and specular shimmer without
     ghosting on fast-moving tanks or projectiles.
   Stage B (`fs_blit`, target sRGB):
   - 8-step IGN-jittered volumetric sun shafts (god-rays) raymarched against
     Cascade 1 far shadow map with Henyey-Greenstein Mie forward scatter,
   - bilateral linear depth SSAO, convective thermal heat shimmer,
   - halo-free CAS sharpen, physical HDR bloom (> 1.38 linear),
   - single ACES filmic tone map, sRGB encode, map colour grade and vignette. */

struct G {
  vp: mat4x4<f32>,
  inv_vp: mat4x4<f32>,
  prev_vp: mat4x4<f32>,
  svp: mat4x4<f32>,
  svp_far: mat4x4<f32>,
  eye: vec4<f32>,
  sun: vec4<f32>,
  sun_col: vec4<f32>,
  hemi_sky: vec4<f32>,
  hemi_gnd: vec4<f32>,
  env_top: vec4<f32>,
  env_hor: vec4<f32>,
  env_gnd: vec4<f32>,
  fog: vec4<f32>,
  misc: vec4<f32>,
  shallow: vec4<f32>,
  deep: vec4<f32>,
  tri: vec4<f32>,
  tints: array<vec4<f32>, 6>,
  grade_a: vec4<f32>,
  grade_b: vec4<f32>,
  cloud: vec4<f32>,
  haze: vec4<f32>,
  patches: vec4<f32>,
  cover: vec4<f32>,
  leaf_a: vec4<f32>,
  leaf_b: vec4<f32>,
  heat: array<vec4<f32>, 16>,
  heat_n: vec4<f32>,
  lights: array<vec4<f32>, 32>,
  light_col: array<vec4<f32>, 32>,
  light_n: vec4<f32>,
  grass_cfg: vec4<f32>,
};

struct Blit { @builtin(position) p: vec4<f32>, @location(0) uv: vec2<f32> };
// 1 = full post effects; 0 = the Low graphics setting (no TAA, shafts, AO, bloom).
override full: f32 = 1.0;

@group(0) @binding(0) var t_blit: texture_2d<f32>;
@group(0) @binding(1) var s_blit: sampler;
@group(0) @binding(2) var t_depth: texture_depth_multisampled_2d;
@group(0) @binding(3) var<uniform> g: G;
@group(0) @binding(4) var t_hist: texture_2d<f32>;
@group(0) @binding(5) var t_shadow_far: texture_depth_2d;
@group(0) @binding(6) var s_cmp: sampler_comparison;

const NEAR: f32 = 2.0;
const FAR: f32 = 1400.0;
const FOCAL: f32 = 1.635;

@vertex fn vs_blit(@builtin(vertex_index) k: u32) -> Blit {
  let uv = vec2(f32((k << 1u) & 2u), f32(k & 2u));
  var o: Blit;
  o.p = vec4(uv * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.0, 1.0);
  o.uv = uv;
  return o;
}

fn lin(d: f32) -> f32 {
  return NEAR * FAR / (FAR - d * (FAR - NEAR));
}

fn depth_at(p: vec2<i32>, size: vec2<i32>) -> f32 {
  let q = clamp(p, vec2(0), size - vec2(1));
  return lin(textureLoad(t_depth, q, 0));
}

fn ign(px: vec2<f32>) -> f32 {
  return fract(52.9829189 * fract(dot(px, vec2(0.06711056, 0.00583715))));
}

fn lum(c: vec3<f32>) -> f32 {
  return dot(c, vec3(0.2126, 0.7152, 0.0722));
}

fn reconstruct_wp(uv: vec2<f32>, raw_d: f32) -> vec3<f32> {
  let ndc = vec4(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, raw_d, 1.0);
  let h = g.inv_vp * ndc;
  return h.xyz / max(abs(h.w), 1e-5) * sign(h.w);
}

/* ---------- Stage A: Linear HDR Temporal Anti-Aliasing ---------- */

fn rgb_to_ycocg(c: vec3<f32>) -> vec3<f32> {
  return vec3(
    0.25 * c.r + 0.5 * c.g + 0.25 * c.b,
    0.5 * c.r - 0.5 * c.b,
    -0.25 * c.r + 0.5 * c.g - 0.25 * c.b
  );
}

fn ycocg_to_rgb(y: vec3<f32>) -> vec3<f32> {
  return max(vec3(y.x + y.y - y.z, y.x + y.z, y.x - y.y - y.z), vec3(0.0));
}

// Karis tone-weight compresses bright HDR fire/sparkles during TAA blend so
// temporal filtering never creates dark rings or blows out specular glints.
fn taa_compress(c: vec3<f32>) -> vec3<f32> {
  return c / (1.0 + max(c.r, max(c.g, c.b)));
}

fn taa_expand(c: vec3<f32>) -> vec3<f32> {
  return c / max(1.0 - max(c.r, max(c.g, c.b)), 0.04);
}

@fragment fn fs_taa(i: Blit) -> @location(0) vec4<f32> {
  let sizeu = textureDimensions(t_blit);
  let size = vec2<i32>(sizeu);
  let px = clamp(vec2<i32>(i.uv * vec2<f32>(sizeu)), vec2(0), size - vec2(1));
  let curr = max(textureLoad(t_blit, px, 0).rgb, vec3(0.0));
  let taa_k = g.heat_n.y;
  if (taa_k < 0.01) {
    return vec4(curr, 1.0);
  }
  // Pick closest depth in 3x3 neighborhood so moving unit silhouettes reproject cleanly.
  var best_d = textureLoad(t_depth, px, 0);
  for (var dy = -1; dy <= 1; dy++) {
    for (var dx = -1; dx <= 1; dx++) {
      let q = clamp(px + vec2(dx, dy), vec2(0), size - vec2(1));
      best_d = min(best_d, textureLoad(t_depth, q, 0));
    }
  }
  if (best_d >= 0.99999) {
    return vec4(curr, 1.0);
  }
  let wp = reconstruct_wp(i.uv, best_d);
  let prev_clip = g.prev_vp * vec4(wp, 1.0);
  if (prev_clip.w <= 0.1) {
    return vec4(curr, 1.0);
  }
  let prev_ndc = prev_clip.xyz / prev_clip.w;
  let prev_uv = vec2(prev_ndc.x * 0.5 + 0.5, 0.5 - prev_ndc.y * 0.5);
  if (prev_uv.x <= 0.001 || prev_uv.x >= 0.999 || prev_uv.y <= 0.001 || prev_uv.y >= 0.999) {
    return vec4(curr, 1.0);
  }
  // 3x3 YCoCg variance clamping in compressed HDR space (prevents ghosting!).
  var m1 = vec3(0.0);
  var m2 = vec3(0.0);
  for (var dy = -1; dy <= 1; dy++) {
    for (var dx = -1; dx <= 1; dx++) {
      let q = clamp(px + vec2(dx, dy), vec2(0), size - vec2(1));
      let s = rgb_to_ycocg(taa_compress(max(textureLoad(t_blit, q, 0).rgb, vec3(0.0))));
      m1 += s;
      m2 += s * s;
    }
  }
  let mu = m1 / 9.0;
  let sigma = sqrt(max(m2 / 9.0 - mu * mu, vec3(0.0)));
  let box_min = mu - sigma * 0.85;
  let box_max = mu + sigma * 0.85;
  let hist_raw = max(textureSampleLevel(t_hist, s_blit, prev_uv, 0.0).rgb, vec3(0.0));
  let hist_raw_y = rgb_to_ycocg(taa_compress(hist_raw));
  let hist_y = clamp(hist_raw_y, box_min, box_max);
  let curr_y = rgb_to_ycocg(taa_compress(curr));
  // Instantly reject temporal history on fast non-depth-writing tracers, muzzle flashes,
  // fireballs & snowflakes so moving projectiles NEVER leave dotted ghost trails!
  let lum_delta = abs(curr_y.x - hist_raw_y.x);
  let hdr_peak = max(max(curr.r, max(curr.g, curr.b)), max(hist_raw.r, max(hist_raw.g, hist_raw.b)));
  let dyn_k = taa_k
    * (1.0 - smoothstep(0.05, 0.20, lum_delta))
    * (1.0 - smoothstep(1.15, 2.1, hdr_peak));
  let blended = taa_expand(ycocg_to_rgb(mix(curr_y, hist_y, dyn_k)));
  return vec4(max(blended, vec3(0.0)), 1.0);
}

/* ---------- Stage B: Volumetric Sun Shafts, SSAO, Bloom, ACES & Grade ---------- */

fn volumetric_shafts(uv: vec2<f32>, px: vec2<i32>, raw_d: f32) -> vec3<f32> {
  if (g.sun_col.w < 0.5 || raw_d >= 0.99998) {
    return vec3(0.0);
  }
  let wp = reconstruct_wp(uv, raw_d);
  let ray = wp - g.eye.xyz;
  let dist = length(ray);
  if (dist < 4.0) {
    return vec3(0.0);
  }
  let rd = ray / dist;
  // Henyey-Greenstein Mie forward scatter + soft atmospheric base so shafts read nicely
  // at both sun-facing and cross-lit RTS camera angles.
  let cos_th = dot(rd, g.sun.xyz);
  let ga = 0.48;
  let hg = (1.0 - ga * ga) / pow(max(1.0 + ga * ga - 2.0 * ga * cos_th, 0.08), 1.5);
  let march_len = min(dist, 175.0);
  let jitter = ign(vec2<f32>(px) + vec2(fract(g.eye.w * 7.13) * 31.0));
  var lit_sum = 0.0;
  var weight_sum = 0.0;
  for (var s = 0; s < 12; s++) {
    let t = (f32(s) + jitter) / 12.0;
    let p = g.eye.xyz + rd * (t * march_len);
    // Atmospheric mist/dust pools strongest in canyons, valleys & lower air columns.
    let dens = smoothstep(32.0, -1.0, p.y) * (0.35 + 0.65 * t);
    let sc = g.svp_far * vec4(p, 1.0);
    let sp = sc.xyz / sc.w;
    let suv = vec2(sp.x * 0.5 + 0.5, 0.5 - sp.y * 0.5);
    var vis = 1.0;
    if (suv.x > 0.0 && suv.y > 0.0 && suv.x < 1.0 && suv.y < 1.0 && sp.z <= 1.0) {
      vis = textureSampleCompareLevel(t_shadow_far, s_cmp, suv, sp.z - 0.0006);
    }
    lit_sum += vis * dens;
    weight_sum += dens;
  }
  let shaft = lit_sum / max(weight_sum, 0.001);
  // Filmic volumetric god-ray modulation: golden sunlit air streaming past shadowed
  // mesa/mountain rims while keeping shadowed canyon air cool and crisp!
  let atm = (0.065 + g.haze.w * 0.20) * smoothstep(18.0, 115.0, march_len);
  let phase = clamp(0.36 + hg * 0.28, 0.30, 1.55);
  return g.sun_col.rgb * (shaft * atm * phase * 0.22);
}

// Bilateral contact ambient occlusion: darkens crevices and ground contact
// under vehicles/buildings while rejecting large foreground/background jumps.
fn ao_occ(px: vec2<i32>, size: vec2<i32>) -> f32 {
  let d0 = textureLoad(t_depth, px, 0);
  if (d0 >= 0.99999) {
    return 0.0;
  }
  let z = lin(d0);
  let r = clamp(1.05 * FOCAL * f32(size.y) / z, 2.0, 26.0);
  var occ = 0.0;
  let rot = ign(vec2<f32>(px)) * 3.14159265;
  for (var i = 0; i < 8; i++) {
    let a = rot + f32(i) * 0.39269908;
    let k = select(0.42, 1.0, (i & 1) == 1);
    let o = vec2(cos(a), sin(a)) * r * k;
    let za = depth_at(px + vec2<i32>(o), size);
    let zb = depth_at(px - vec2<i32>(o), size);
    let da = z - za;
    let db = z - zb;
    let rise = 0.5 * (da + db) - 0.05;
    let range_fg = 1.0 - smoothstep(0.7, 1.9, max(da, db));
    let range_bg = 1.0 - smoothstep(0.9, 2.3, max(-da, -db));
    occ += clamp(rise / 0.85, 0.0, 1.0) * range_fg * range_bg;
  }
  return clamp(occ / 8.0, 0.0, 1.0);
}

fn bloom_tap(s: vec3<f32>) -> vec3<f32> {
  let br = max(s.r, max(s.g, s.b));
  let thresh = 1.38;
  let knee = 0.55;
  let soft = clamp(br - thresh + knee, 0.0, 2.0 * knee);
  let contrib = max(br - thresh, (soft * soft) / (4.0 * knee));
  return s * (contrib / max(br, 1e-4));
}

fn aces(c0: vec3<f32>) -> vec3<f32> {
  var c = max(c0, vec3(0.0)) * g.sun.w / 0.6;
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

@fragment fn fs_blit(i: Blit) -> @location(0) vec4<f32> {
  let sizeu = textureDimensions(t_blit);
  let size = vec2<i32>(sizeu);
  let px = clamp(vec2<i32>(i.uv * vec2<f32>(sizeu)), vec2(0), size - vec2(1));
  let tx = 1.0 / vec2<f32>(sizeu);
  let aspect = f32(sizeu.x) / max(f32(sizeu.y), 1.0);
  var uv = i.uv;
  // Convective rising thermal heat-haze distortion above burning wrecks & blasts.
  if (full > 0.5 && g.heat_n.x > 0.5) {
    let t = g.eye.w;
    let cnt = min(u32(g.heat_n.x), 16u);
    var disp = vec2(0.0);
    for (var h = 0u; h < cnt; h++) {
      let hp = g.heat[h];
      let d = uv - hp.xy;
      let rx = d.x * aspect / hp.z;
      let ry = (d.y + hp.z * 0.45) / (hp.z * 1.45);
      let r2 = rx * rx + ry * ry;
      if (r2 < 1.0) {
        let mask = (1.0 - r2) * (1.0 - r2) * hp.w;
        let w1 = sin(uv.y * 125.0 + t * 16.0 + f32(h) * 2.1);
        let w2 = cos(uv.x * 95.0 - t * 11.5 + uv.y * 45.0 + f32(h) * 3.7);
        disp += vec2(w1 + w2 * 0.5, w2 * 0.65) * 0.0022 * mask;
      }
    }
    uv = clamp(uv + disp, tx, vec2(1.0) - tx);
  }
  var hdr = max(textureSample(t_blit, s_blit, uv).rgb, vec3(0.0));

  if (full > 0.5) {
    let raw_d = textureLoad(t_depth, px, 0);
    // 1. Bilateral contact SSAO in linear light.
    let occ = ao_occ(px, size);
    hdr *= mix(1.0, 0.78, occ);

    // 2. Halo-free Contrast-Adaptive Sharpen (CAS) in perceptual domain.
    let n_c = max(textureSample(t_blit, s_blit, uv + vec2(0.0, -tx.y)).rgb, vec3(0.0));
    let s_c = max(textureSample(t_blit, s_blit, uv + vec2(0.0,  tx.y)).rgb, vec3(0.0));
    let w_c = max(textureSample(t_blit, s_blit, uv + vec2(-tx.x, 0.0)).rgb, vec3(0.0));
    let e_c = max(textureSample(t_blit, s_blit, uv + vec2( tx.x, 0.0)).rgb, vec3(0.0));
    let mn = min(hdr, min(min(n_c, s_c), min(w_c, e_c)));
    let mx = max(hdr, max(max(n_c, s_c), max(w_c, e_c)));
    let contrast = lum(mx - mn) / max(lum(mx), 0.04);
    let sharp_w = 0.14 * (1.0 - smoothstep(0.25, 0.85, contrast));
    hdr = clamp(hdr + (hdr - (n_c + s_c + w_c + e_c) * 0.25) * sharp_w, mn * 0.92, mx * 1.08);

    // 3. World-space volumetric sun shafts (god-rays) over ridges & canyons.
    hdr += volumetric_shafts(uv, px, raw_d);

    // 4. Physical 3-ring rotated HDR bloom (fireballs, tracers, lights & water glints).
    var bloom = vec3(0.0);
    let brot = ign(vec2<f32>(px)) * 6.2831853;
    for (var k = 0; k < 16; k++) {
      let fk = f32(k);
      let ring = select(select(2.5, 6.5, k >= 4), 14.0, k >= 10);
      let a = brot + fk * 2.3999632;
      let w = select(select(1.0, 0.65, k >= 4), 0.35, k >= 10);
      let s = textureSample(t_blit, s_blit, uv + vec2(cos(a), sin(a)) * ring * tx).rgb;
      bloom += bloom_tap(max(s, vec3(0.0))) * w;
    }
    hdr += min(bloom * 0.048, vec3(1.4));
  }

  // Single ACES filmic tone map + sRGB output.
  var c = to_srgb(aces(hdr));

  // Single unified per-map colour grade (shadow/highlight tint, sat, contrast).
  let l = lum(c);
  let st = g.grade_a.rgb / max(lum(g.grade_a.rgb), 0.02);
  let ht = g.grade_b.rgb / max(lum(g.grade_b.rgb), 0.02);
  c = c * mix(vec3(1.0), st, (1.0 - l) * (1.0 - l) * 0.18);
  c = c * mix(vec3(1.0), ht, l * l * 0.16);
  let l2 = lum(c);
  c = mix(vec3(l2), c, g.grade_a.w * 1.04);
  c = (c - 0.46) * (g.grade_b.w * 1.02) + 0.46;

  // Subtle natural vignette.
  let v = i.uv - 0.5;
  c *= 1.0 - 0.19 * smoothstep(0.28, 0.9, dot(v, v) * 2.1);
  return vec4(clamp(c, vec3(0.0), vec3(1.0)), 1.0);
}
