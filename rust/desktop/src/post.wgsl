/* Everything between the lit scene and the screen. The scene is drawn at
   `p.scene` pixels and lands on `p.out` pixels:
   ao -> ao_blur      ambient occlusion, half scene size; read back by next frame's lighting
   upscale            this frame plus history, resolved at the output size
   bloom_first/down/up   glow, down a chain of halved sizes and back up
   shafts             light in hazy air, quarter scene size
   final              sharpen, heat shimmer, glow, tone map, grade */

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

struct P {
  scene: vec4<f32>,  // w, h, 1/w, 1/h
  out: vec4<f32>,
  jit: vec4<f32>,    // this frame's offset in scene pixels, history usable, frame
  lens: vec4<f32>,   // tan of half the view across and up, sharpen, 0
  on: vec4<f32>,     // ao, bloom, shafts, heat
};

@group(0) @binding(0) var<uniform> g: G;
@group(0) @binding(1) var<uniform> p: P;
@group(0) @binding(2) var s_lin: sampler;
@group(0) @binding(3) var t_a: texture_2d<f32>;
@group(0) @binding(4) var t_b: texture_2d<f32>;
@group(0) @binding(5) var t_c: texture_2d<f32>;
@group(0) @binding(6) var t_depth: texture_depth_multisampled_2d;
@group(0) @binding(7) var t_shadow_far: texture_depth_2d;
@group(0) @binding(8) var s_cmp: sampler_comparison;

const NEAR: f32 = 2.0;
const FAR: f32 = 1400.0;

struct Q { @builtin(position) p: vec4<f32>, @location(0) uv: vec2<f32> };

@vertex fn vs(@builtin(vertex_index) k: u32) -> Q {
  let uv = vec2(f32((k << 1u) & 2u), f32(k & 2u));
  var o: Q;
  o.p = vec4(uv * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.0, 1.0);
  o.uv = uv;
  return o;
}

fn lin(d: f32) -> f32 {
  return NEAR * FAR / (FAR - d * (FAR - NEAR));
}

fn raw(q: vec2<i32>) -> f32 {
  return textureLoad(t_depth, clamp(q, vec2(0), vec2<i32>(p.scene.xy) - 1), 0);
}

fn ign(px: vec2<f32>) -> f32 {
  return fract(52.9829189 * fract(dot(px, vec2(0.06711056, 0.00583715))));
}

fn lum(c: vec3<f32>) -> f32 {
  return dot(c, vec3(0.2126, 0.7152, 0.0722));
}

fn world_at(uv: vec2<f32>, d: f32) -> vec3<f32> {
  let h = g.inv_vp * vec4(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, d, 1.0);
  return h.xyz / h.w;
}

/* ---------- ambient occlusion ---------- */

fn view_at(q: vec2<i32>) -> vec3<f32> {
  let z = lin(raw(q));
  let n = (vec2<f32>(q) + 0.5) * p.scene.zw * 2.0 - 1.0;
  return vec3(n.x * p.lens.x * z, -n.y * p.lens.y * z, -z);
}

const AO_REACH: f32 = 3.4;
@fragment fn fs_ao(i: Q) -> @location(0) vec4<f32> {
  let q = vec2<i32>(i.p.xy) * 2;
  let d0 = raw(q);
  if (d0 >= 0.99999) {
    return vec4(1.0, 2000.0, 0.0, 0.0);
  }
  let c = view_at(q);
  let r = view_at(q + vec2(1, 0)) - c;
  let l = c - view_at(q - vec2(1, 0));
  let u = view_at(q - vec2(0, 1)) - c;
  let d = c - view_at(q + vec2(0, 1));
  let dx = select(l, r, abs(r.z) < abs(l.z));
  let dy = select(d, u, abs(u.z) < abs(d.z));
  let n = normalize(cross(dx, dy));
  let want = AO_REACH / (p.lens.y * -c.z) * 0.5 * p.scene.y;
  let px = clamp(want, 6.0, 110.0);
  let reach = AO_REACH * px / want;
  let cell = vec2<u32>(i.p.xy) & vec2(3u);
  let turn = (f32(cell.x * 4u + cell.y) + 0.5) / 16.0;
  let jump = fract(f32(cell.y * 4u + cell.x) * 0.618034);
  var occ = 0.0;
  for (var k = 0; k < 16; k++) {
    let t = (f32(k) + jump) / 16.0;
    let a = (turn + f32(k) * 0.381966) * 6.2831853;
    let o = vec2(cos(a), sin(a)) * (1.5 + t * t * px);
    let v = view_at(q + vec2<i32>(o)) - c;
    let d2 = dot(v, v);
    let near = max(1.0 - d2 / (reach * reach), 0.0);
    occ += max(dot(v, n) / sqrt(d2 + 1e-4) - 0.12, 0.0) * near;
  }
  let ao = clamp(1.0 - occ * 2.7 / 16.0, 0.0, 1.0);
  return vec4(ao * ao, -c.z, 0.0, 0.0);
}

// The noise repeats every four pixels, so a 4x4 average clears it.
@fragment fn fs_ao_blur(i: Q) -> @location(0) vec4<f32> {
  let q = vec2<i32>(i.p.xy);
  let hi = vec2<i32>(textureDimensions(t_a)) - 1;
  let z = textureLoad(t_a, q, 0).g;
  var sum = 0.0;
  var wide = 0.0;
  for (var y = -2; y < 2; y++) {
    for (var x = -2; x < 2; x++) {
      let s = textureLoad(t_a, clamp(q + vec2(x, y), vec2(0), hi), 0).rg;
      let w = max(1.0 - abs(s.g - z) * 0.9, 0.0) + 0.001;
      sum += s.r * w;
      wide += w;
    }
  }
  return vec4(sum / wide, z, 0.0, 0.0);
}

/* ---------- temporal upscaling ---------- */

fn to_y(c: vec3<f32>) -> vec3<f32> {
  return vec3(0.25 * c.r + 0.5 * c.g + 0.25 * c.b, 0.5 * c.r - 0.5 * c.b, -0.25 * c.r + 0.5 * c.g - 0.25 * c.b);
}
fn from_y(y: vec3<f32>) -> vec3<f32> {
  return max(vec3(y.x + y.y - y.z, y.x + y.z, y.x - y.y - y.z), vec3(0.0));
}
// Bright pixels are averaged in a squeezed range so one spark cannot win.
fn squeeze(c: vec3<f32>) -> vec3<f32> {
  return c / (1.0 + max(c.r, max(c.g, c.b)));
}
fn unsqueeze(c: vec3<f32>) -> vec3<f32> {
  return c / max(1.0 - max(c.r, max(c.g, c.b)), 0.03);
}

// Catmull-Rom from five bilinear taps: keeps the history sharp.
fn history(uv: vec2<f32>) -> vec3<f32> {
  let at = uv * p.out.xy;
  let c = floor(at - 0.5) + 0.5;
  let f = at - c;
  let w0 = f * (-0.5 + f * (1.0 - 0.5 * f));
  let w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
  let w2 = f * (0.5 + f * (2.0 - 1.5 * f));
  let w3 = f * f * (-0.5 + 0.5 * f);
  let w12 = w1 + w2;
  let u0 = (c - 1.0) * p.out.zw;
  let u3 = (c + 2.0) * p.out.zw;
  let u12 = (c + w2 / w12) * p.out.zw;
  var s = vec4(0.0);
  s += vec4(textureSampleLevel(t_b, s_lin, vec2(u12.x, u0.y), 0.0).rgb, 1.0) * w12.x * w0.y;
  s += vec4(textureSampleLevel(t_b, s_lin, vec2(u0.x, u12.y), 0.0).rgb, 1.0) * w0.x * w12.y;
  s += vec4(textureSampleLevel(t_b, s_lin, vec2(u12.x, u12.y), 0.0).rgb, 1.0) * w12.x * w12.y;
  s += vec4(textureSampleLevel(t_b, s_lin, vec2(u3.x, u12.y), 0.0).rgb, 1.0) * w3.x * w12.y;
  s += vec4(textureSampleLevel(t_b, s_lin, vec2(u12.x, u3.y), 0.0).rgb, 1.0) * w12.x * w3.y;
  return max(s.rgb / s.w, vec3(0.0));
}

@fragment fn fs_upscale(i: Q) -> @location(0) vec4<f32> {
  // Where this output pixel sits among the scene's (shifted) samples.
  let at = i.uv * p.scene.xy + p.jit.xy;
  let mid = vec2<i32>(floor(at));
  let hi = vec2<i32>(p.scene.xy) - 1;
  let ratio = p.out.y / p.scene.y;
  var sum = vec3(0.0);
  var wide = 0.0;
  var m1 = vec3(0.0);
  var m2 = vec3(0.0);
  var best = 9.0;
  var lo = vec3(1e3);
  var top = vec3(-1e3);
  var near = 1.0;
  var still = 1.0;
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let q = clamp(mid + vec2(x, y), vec2(0), hi);
      let t = textureLoad(t_a, q, 0);
      let s = to_y(squeeze(max(t.rgb, vec3(0.0))));
      still = min(still, t.a);
      let o = vec2<f32>(mid + vec2(x, y)) + 0.5 - at;
      let d2 = dot(o, o);
      let w = exp(-2.3 * d2);
      sum += s * w;
      wide += w;
      best = min(best, d2);
      m1 += s;
      m2 += s * s;
      if (x == 0 || y == 0) {
        lo = min(lo, s);
        top = max(top, s);
        near = min(near, textureLoad(t_depth, q, 0));
      }
    }
  }
  let cur = sum / wide;
  let plain = vec4(unsqueeze(from_y(cur)), 1.0);
  if (p.jit.z < 0.5) {
    return plain;
  }
  let c = g.prev_vp * vec4(world_at(i.uv, near), 1.0);
  let was = vec2(c.x / c.w * 0.5 + 0.5, 0.5 - c.y / c.w * 0.5);
  if (c.w < 0.1 || any(was < vec2(0.0)) || any(was > vec2(1.0))) {
    return plain;
  }
  let moved = length((was - i.uv) * p.out.xy);
  let mu = m1 / 9.0;
  let sd = sqrt(max(m2 / 9.0 - mu * mu, vec3(0.0)));
  let slack = mix(1.35, 0.9, clamp(moved * 0.25, 0.0, 1.0));
  let box_lo = max(mu - sd * slack, lo - sd * 0.25);
  let box_hi = min(mu + sd * slack, top + sd * 0.25);
  let old = to_y(squeeze(history(was)));
  // Pull a stray history colour toward the box along the line to its middle.
  let half = max((box_hi - box_lo) * 0.5, vec3(1e-4));
  let centre = (box_hi + box_lo) * 0.5;
  let off = old - centre;
  let far = max(max(abs(off.x) / half.x, abs(off.y) / half.y), max(abs(off.z) / half.z, 1.0));
  let kept = centre + off / far;
  // A sample that lands right on this output pixel says more than one between.
  let hit = exp(-1.6 * best * ratio * ratio);
  var k = mix(0.045, 0.16, hit) + clamp(moved * 0.004, 0.0, 0.05);
  k = mix(k, 0.35, clamp((far - 1.6) * 0.35, 0.0, 1.0));
  // Small steady changes are texture, not motion: average them longer.
  let differ = abs(cur.x - kept.x) / max(max(cur.x, kept.x), 0.12);
  k = k * mix(0.7, 1.0, clamp(differ * 3.0, 0.0, 1.0));
  // Whatever moves by itself, and light that was not there a frame ago, would
  // be averaged away against the ground behind it.
  k = mix(k, 0.6, clamp(1.0 - still, 0.0, 1.0));
  k = max(k, 0.7 * smoothstep(0.1, 0.35, cur.x - kept.x) * smoothstep(0.5, 0.75, cur.x));
  return vec4(unsqueeze(from_y(mix(kept, cur, k))), 1.0);
}

/* ---------- bloom ---------- */

fn glow_of(c: vec3<f32>) -> vec3<f32> {
  let br = max(c.r, max(c.g, c.b));
  let soft = clamp(br - 0.95, 0.0, 1.1);
  let k = max(br - 1.5, soft * soft / 4.4) / max(br, 1e-4);
  return c * k;
}

fn down(uv: vec2<f32>, first: bool) -> vec3<f32> {
  let t = 1.0 / vec2<f32>(textureDimensions(t_a));
  var sum = vec3(0.0);
  var wide = 0.0;
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let o = vec2(f32(x), f32(y));
      var s = max(textureSampleLevel(t_a, s_lin, uv + o * t * 1.6, 0.0).rgb, vec3(0.0));
      var w = (2.0 - abs(o.x)) * (2.0 - abs(o.y));
      if (first) {
        s = glow_of(min(s, vec3(20.0)));
        w = w / (1.0 + lum(s));
      }
      sum += s * w;
      wide += w;
    }
  }
  return sum / wide;
}
@fragment fn fs_bloom_first(i: Q) -> @location(0) vec4<f32> {
  return vec4(down(i.uv, true), 1.0);
}
@fragment fn fs_bloom_down(i: Q) -> @location(0) vec4<f32> {
  return vec4(down(i.uv, false), 1.0);
}
@fragment fn fs_bloom_up(i: Q) -> @location(0) vec4<f32> {
  let t = 1.0 / vec2<f32>(textureDimensions(t_a));
  var sum = vec3(0.0);
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let o = vec2(f32(x), f32(y));
      sum += textureSampleLevel(t_a, s_lin, i.uv + o * t, 0.0).rgb * (2.0 - abs(o.x)) * (2.0 - abs(o.y));
    }
  }
  return vec4(sum / 16.0 * 0.85, 1.0);
}

/* ---------- light in hazy air ---------- */

@fragment fn fs_shafts(i: Q) -> @location(0) vec4<f32> {
  let q = vec2<i32>(i.uv * p.scene.xy);
  let ray = world_at(i.uv, min(raw(q), 0.9999)) - g.eye.xyz;
  let dist = length(ray);
  let rd = ray / max(dist, 1e-3);
  let go = min(dist, 230.0);
  let jitter = ign(i.p.xy);
  var lit = 0.0;
  var air = 0.0;
  for (var s = 0; s < 14; s++) {
    let at = g.eye.xyz + rd * ((f32(s) + jitter) / 14.0 * go);
    let dens = smoothstep(26.0, -1.0, at.y);
    let c = g.svp_far * vec4(at, 1.0);
    let uv = vec2(c.x * 0.5 + 0.5, 0.5 - c.y * 0.5);
    var open = 1.0;
    if (all(uv > vec2(0.0)) && all(uv < vec2(1.0)) && c.z <= 1.0) {
      open = textureSampleCompareLevel(t_shadow_far, s_cmp, uv, c.z - 0.0006);
    }
    lit += open * dens;
    air += dens;
  }
  let toward = dot(rd, g.sun.xyz);
  let phase = 0.35 + 0.65 * pow(clamp(toward * 0.5 + 0.5, 0.0, 1.0), 3.0);
  return vec4(lit / 14.0 * phase * smoothstep(20.0, 120.0, go), 0.0, 0.0, 1.0);
}

/* ---------- to the screen ---------- */

// Film response: straight through the middle so colours stay as lit, a soft
// toe that keeps shapes in the shade, a long shoulder for fire and glare.
// shader.wgsl's srgb_to_hdr undoes it.
fn film(c0: vec3<f32>) -> vec3<f32> {
  let x = max(c0, vec3(0.0)) * g.sun.w * 1.25;
  let toe = 0.2 * pow(x / 0.2, vec3(1.3));
  let over = 1.0 + (x - 0.376) / 1.248;
  let top = 1.0 - 0.624 / (over * over);
  let low = mix(toe, x, smoothstep(vec3(0.0), vec3(0.2), x));
  return clamp(select(low, top, x > vec3(0.376)), vec3(0.0), vec3(1.0));
}

fn to_srgb(c: vec3<f32>) -> vec3<f32> {
  return select(1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3(0.0031308));
}


@fragment fn fs_final(i: Q) -> @location(0) vec4<f32> {
  var uv = i.uv;
  let t = p.out.zw;
  // Air shimmering over fires and fresh wrecks.
  if (p.on.w > 0.5) {
    let time = g.eye.w;
    var push = vec2(0.0);
    for (var h = 0u; h < min(u32(g.heat_n.x), 16u); h++) {
      let hp = g.heat[h];
      let d = uv - hp.xy;
      let rx = d.x * p.out.x * p.out.w / hp.z;
      let ry = (d.y + hp.z * 0.45) / (hp.z * 1.45);
      let r2 = rx * rx + ry * ry;
      if (r2 < 1.0) {
        let mask = (1.0 - r2) * (1.0 - r2) * hp.w;
        let a = sin(uv.y * 125.0 + time * 16.0 + f32(h) * 2.1);
        let b = cos(uv.x * 95.0 - time * 11.5 + uv.y * 45.0 + f32(h) * 3.7);
        push += vec2(a + b * 0.5, b * 0.65) * 0.0022 * mask;
      }
    }
    uv = clamp(uv + push, t, 1.0 - t);
  }
  // Contrast-adaptive sharpening, in the squeezed range.
  let e = squeeze(max(textureSampleLevel(t_a, s_lin, uv, 0.0).rgb, vec3(0.0)));
  let n = squeeze(max(textureSampleLevel(t_a, s_lin, uv - vec2(0.0, t.y), 0.0).rgb, vec3(0.0)));
  let s = squeeze(max(textureSampleLevel(t_a, s_lin, uv + vec2(0.0, t.y), 0.0).rgb, vec3(0.0)));
  let w = squeeze(max(textureSampleLevel(t_a, s_lin, uv - vec2(t.x, 0.0), 0.0).rgb, vec3(0.0)));
  let o = squeeze(max(textureSampleLevel(t_a, s_lin, uv + vec2(t.x, 0.0), 0.0).rgb, vec3(0.0)));
  let mn = min(e, min(min(n, s), min(w, o)));
  let mx = max(e, max(max(n, s), max(w, o)));
  let room = sqrt(clamp(min(mn, 1.0 - mx) / max(mx, vec3(1e-3)), vec3(0.0), vec3(1.0)));
  let k = -room * p.lens.z;
  let crisp = clamp((e + (n + s + w + o) * k) / (1.0 + 4.0 * k), mn, mx);
  var hdr = unsqueeze(crisp);
  if (p.on.y > 0.5) {
    hdr += min(textureSampleLevel(t_b, s_lin, uv, 0.0).rgb * 0.16, vec3(2.0));
  }
  if (p.on.z > 0.0) {
    hdr += g.sun_col.rgb * textureSampleLevel(t_c, s_lin, uv, 0.0).r * p.on.z;
  }

  var c = to_srgb(film(hdr));

  // The map's own grade: shadow and highlight tint, saturation, contrast.
  let l = lum(c);
  let st = g.grade_a.rgb / max(lum(g.grade_a.rgb), 0.02);
  let ht = g.grade_b.rgb / max(lum(g.grade_b.rgb), 0.02);
  c = c * mix(vec3(1.0), st, (1.0 - l) * (1.0 - l) * 0.18);
  c = c * mix(vec3(1.0), ht, l * l * 0.16);
  let l2 = lum(c);
  c = mix(vec3(l2), c, g.grade_a.w * 1.04);
  c = (c - 0.46) * (g.grade_b.w * 1.02) + 0.46;
  // Printed deeper: true darks, an S through the middle, and more colour in
  // what has some already (snow stays white, desert rock is rich enough).
  c = clamp((c - 0.05) / 0.95, vec3(0.0), vec3(1.0));
  c = mix(c, c * c * (3.0 - 2.0 * c), 0.42);
  let hi = max(c.r, max(c.g, c.b));
  let chroma = (hi - min(c.r, min(c.g, c.b))) / (hi + 0.001);
  c = mix(vec3(lum(c)), c, 1.0 + 0.45 * smoothstep(0.08, 0.3, chroma) * (1.0 - smoothstep(0.3, 0.8, chroma)));

  let v = i.uv - 0.5;
  c *= 1.0 - 0.17 * smoothstep(0.28, 0.9, dot(v, v) * 2.1);
  // Half a step of noise hides banding in skies and smoke.
  c += (ign(i.p.xy + p.jit.w * 5.588) - 0.5) / 255.0;
  return vec4(clamp(c, vec3(0.0), vec3(1.0)), 1.0);
}
