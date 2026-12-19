/* ---------- linear HDR post-processing and blit to the egui pass ----------
   Operates on the resolved Rgba16Float linear HDR battlefield buffer:
   - bilateral depth ambient occlusion in linear light (grounds tanks,
     buildings and terrain hollows without dark halos on foliage cards),
   - physical HDR bloom (only emissives, fire, tracers and water glints
     above linear 1.38 glow; sunlit snow and white buildings stay clean),
   - halo-free contrast-adaptive sharpen (enhances surface micro-texture
     without ringing high-contrast silhouettes),
   - single ACES filmic tone map, sRGB encoding, map colour grade and
     subtle vignette. */

struct G {
  vp: mat4x4<f32>,
  svp: mat4x4<f32>,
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
};

struct Blit { @builtin(position) p: vec4<f32>, @location(0) uv: vec2<f32> };
// 1 = full post effects; 0 = the Low graphics setting (no AO, no bloom).
override full: f32 = 1.0;
@group(0) @binding(0) var t_blit: texture_2d<f32>;
@group(0) @binding(1) var s_blit: sampler;
@group(0) @binding(2) var t_depth: texture_depth_multisampled_2d;
@group(0) @binding(3) var<uniform> g: G;

const NEAR: f32 = 2.0;
const FAR: f32 = 1400.0;
// Focal length in pixels per unit of screen height for the 34 degree camera.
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

// Bilateral contact ambient occlusion: darkens crevices and ground contact
// under vehicles/buildings while rejecting large foreground/background jumps
// (such as pine bough cards over snow) so silhouettes stay halo-free.
fn ao_occ(px: vec2<i32>, size: vec2<i32>) -> f32 {
  let d0 = textureLoad(t_depth, px, 0);
  if (d0 >= 0.99999) {
    return 0.0;
  }
  let z = lin(d0);
  // 1.05 m world-space radius in screen pixels.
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
    // Reject large discontinuities in either direction to prevent foliage halos.
    let range_fg = 1.0 - smoothstep(0.7, 1.9, max(da, db));
    let range_bg = 1.0 - smoothstep(0.9, 2.3, max(-da, -db));
    occ += clamp(rise / 0.85, 0.0, 1.0) * range_fg * range_bg;
  }
  return clamp(occ / 8.0, 0.0, 1.0);
}

fn lum(c: vec3<f32>) -> f32 {
  return dot(c, vec3(0.2126, 0.7152, 0.0722));
}

fn bloom_tap(s: vec3<f32>) -> vec3<f32> {
  let br = max(s.r, max(s.g, s.b));
  // Soft knee at 1.38 linear HDR: sunlit snow (~0.8-1.1) stays completely clean,
  // while fireballs, tracers, muzzle flashes, lights and water glints glow.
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
  let px = vec2<i32>(i.uv * vec2<f32>(sizeu));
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
      // Rising plume extends upward (-v in screen UV) above the fire source.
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

  // Halo-free contrast-adaptive sharpen on subtle textures (clamped inside
  // local neighbour min/max so silhouettes never ring).
  let cn = max(textureSample(t_blit, s_blit, uv + vec2(0.0, -tx.y)).rgb, vec3(0.0));
  let cs = max(textureSample(t_blit, s_blit, uv + vec2(0.0, tx.y)).rgb, vec3(0.0));
  let ce = max(textureSample(t_blit, s_blit, uv + vec2(tx.x, 0.0)).rgb, vec3(0.0));
  let cw = max(textureSample(t_blit, s_blit, uv + vec2(-tx.x, 0.0)).rgb, vec3(0.0));
  let mn = min(hdr, min(min(cn, cs), min(ce, cw)));
  let mx = max(hdr, max(max(cn, cs), max(ce, cw)));
  let avg4 = (cn + cs + ce + cw) * 0.25;
  let contrast_local = lum(mx - mn) / max(lum(mx) + 0.15, 0.15);
  // Damp sharpening automatically on high-contrast silhouette edges.
  let cas_w = (1.0 - smoothstep(0.18, 0.55, contrast_local)) * 0.22;
  hdr = clamp(hdr + (hdr - avg4) * cas_w, mn, mx);

  if (full > 0.5) {
    // Linear-space bilateral ambient occlusion (tinted softly toward cool sky
    // shadow rather than dead charcoal, and faded off bright emissives).
    let occ = ao_occ(px, size);
    let em_mask = 1.0 / (1.0 + lum(hdr) * 0.55);
    let sky_n = g.hemi_sky.rgb / max(lum(g.hemi_sky.rgb), 0.05);
    let ao_col = mix(vec3(1.0), clamp(sky_n * 0.62, vec3(0.42), vec3(0.66)), occ * 0.62 * em_mask);
    hdr *= ao_col;

    // 16-tap multi-ring physical HDR bloom.
    var bloom = vec3(0.0);
    let br = f32(sizeu.y) / 900.0;
    let rot = ign(vec2<f32>(px) + vec2(17.0, 31.0)) * 6.2831853;
    for (var k = 0; k < 16; k++) {
      let fk = f32(k);
      let a = rot + fk * 2.3999632; // golden angle
      let ring = select(select(3.0, 7.5, k >= 4), 15.5, k >= 10) * br;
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
