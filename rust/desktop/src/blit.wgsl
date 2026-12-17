/* ---------- post-processing and blit to the egui pass ----------
   The browser game runs GTAO, bloom and ACES output passes; here one pass
   does the equivalent on the resolved battlefield image:
   - ambient occlusion from the depth buffer (pairs of samples around each
     pixel, so flat and sloped ground stay clean and only creases, contact
     points and the ground under units darken),
   - a soft bloom from the brightest pixels (fire, muzzle flashes, lights),
   - a light sharpen, contrast and saturation grade, and a vignette. */

struct Blit { @builtin(position) p: vec4<f32>, @location(0) uv: vec2<f32> };
// 1 = full post effects; 0 = the Low graphics setting (no AO, no bloom).
override full: f32 = 1.0;
@group(0) @binding(0) var t_blit: texture_2d<f32>;
@group(0) @binding(1) var s_blit: sampler;
@group(0) @binding(2) var t_depth: texture_depth_multisampled_2d;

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

fn ao(px: vec2<i32>, size: vec2<i32>) -> f32 {
  let d0 = textureLoad(t_depth, px, 0);
  if (d0 >= 0.99999) {
    return 1.0;
  }
  let z = lin(d0);
  // 1.6 m radius in pixels at this depth.
  let r = clamp(1.6 * FOCAL * f32(size.y) / z, 2.0, 48.0);
  var occ = 0.0;
  // Rotate the pattern per pixel to break up banding.
  let rot = fract(sin(dot(vec2<f32>(px), vec2(12.9898, 78.233))) * 43758.547) * 3.14159;
  for (var i = 0; i < 8; i++) {
    let a = rot + f32(i) * 0.392699;
    let k = select(0.45, 1.0, (i & 1) == 1);
    let o = vec2(cos(a), sin(a)) * r * k;
    let za = depth_at(px + vec2<i32>(o), size);
    let zb = depth_at(px - vec2<i32>(o), size);
    // How far the pair rises in front of this pixel, in metres.
    let rise = z - 0.5 * (za + zb);
    let range = 1.0 - smoothstep(1.5, 4.0, max(z - za, z - zb));
    occ += clamp(rise / 0.9, 0.0, 1.0) * range;
  }
  return 1.0 - 0.75 * clamp(occ / 8.0, 0.0, 1.0);
}

fn lum(c: vec3<f32>) -> f32 {
  return dot(c, vec3(0.2126, 0.7152, 0.0722));
}

@fragment fn fs_blit(i: Blit) -> @location(0) vec4<f32> {
  let sizeu = textureDimensions(t_blit);
  let size = vec2<i32>(sizeu);
  let px = vec2<i32>(i.uv * vec2<f32>(sizeu));
  let tx = 1.0 / vec2<f32>(sizeu);
  var c = textureSample(t_blit, s_blit, i.uv).rgb;
  // Sharpen.
  let n = textureSample(t_blit, s_blit, i.uv + vec2(tx.x, 0.0)).rgb + textureSample(t_blit, s_blit, i.uv - vec2(tx.x, 0.0)).rgb
    + textureSample(t_blit, s_blit, i.uv + vec2(0.0, tx.y)).rgb + textureSample(t_blit, s_blit, i.uv - vec2(0.0, tx.y)).rgb;
  c = max(c + (c - n * 0.25) * 0.35, vec3(0.0));
  // Ambient occlusion.
  if (full > 0.5) {
    c *= ao(px, size);
  }
  // Bloom from the brightest pixels.
  var bloom = vec3(0.0);
  let br = f32(sizeu.y) / 900.0;
  let taps = select(0, 12, full > 0.5);
  for (var k = 0; k < taps; k++) {
    let a = f32(k) * 0.5236 + 0.26;
    let rr = select(5.0, 13.0, (k & 1) == 1) * br;
    let s = textureSample(t_blit, s_blit, i.uv + vec2(cos(a), sin(a)) * rr * tx).rgb;
    // Only near-white highlights glow, never sunlit sand.
    let k2 = smoothstep(0.9, 1.0, max(s.r, max(s.g, s.b))) * smoothstep(0.93, 1.0, lum(s) + 0.05);
    bloom += s * k2 * select(1.0, 0.6, (k & 1) == 1);
  }
  c += bloom * 0.05;
  // Grade: a little more contrast and colour than the raw ACES output.
  let l = lum(c);
  c = mix(vec3(l), c, 1.12);
  c = (c - 0.5) * 1.07 + 0.5;
  // Vignette.
  let v = i.uv - 0.5;
  c *= 1.0 - 0.28 * smoothstep(0.25, 0.85, dot(v, v) * 2.2);
  return vec4(clamp(c, vec3(0.0), vec3(1.0)), 1.0);
}
