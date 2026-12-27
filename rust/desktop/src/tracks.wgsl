// Tracks from above, drawn by tracks.rs. r: how deep the ground is pressed,
// g: the lip thrown up beside it, b: the print of the tread, a: how much was
// driven here.

// Corner x and z, one over its size, metres to a texel.
@group(0) @binding(0) var<uniform> pane: vec4<f32>;

// How far beyond a band the ground is loosened.
const SIDE: f32 = 0.6;

struct V {
  @builtin(position) p: vec4<f32>,
  @location(0) at: vec2<f32>,
  // Metres across from the middle of the band and along it, strength, age;
  // for a patch the place in it, -1 to 1.
  @location(1) q: vec4<f32>,
  @location(2) @interpolate(flat) gear: vec4<f32>,
};

@vertex fn vs_press(
  @builtin(vertex_index) i: u32,
  @location(0) a: vec4<f32>,
  @location(1) b: vec4<f32>,
  @location(2) gear: vec4<f32>,
  @location(3) k: vec4<f32>,
) -> V {
  var o: V;
  var quad = array<u32, 6>(0u, 1u, 2u, 2u, 1u, 3u);
  let c = quad[i % 6u];
  let far = c > 1u;
  let s = select(a, b, far);
  let v = select(-1.0, 1.0, (c & 1u) == 1u) * (gear.y + SIDE);
  let to = select(-1.0, 1.0, i > 5u) * gear.x + v;
  o.at = s.xy + vec2(cos(s.z), -sin(s.z)) * to;
  o.q = vec4(v, s.w, select(k.xz, k.yw, far));
  if (gear.z > 1.5) {
    // One quad will do.
    let d = (vec2(f32(c & 1u), f32(c >> 1u)) * 2.0 - 1.0) * select(1.0, 0.0, i > 5u);
    o.at = a.xy + d * gear.y;
    o.q = vec4(d, k.xz);
  }
  let uv = (o.at - pane.xy) * pane.z;
  o.p = vec4(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
  o.gear = gear;
  return o;
}

fn dice(c: vec2<f32>) -> f32 {
  let p = fract(c * vec2(0.1031, 0.103));
  let q = p + dot(p, p.yx + 33.33);
  return fract((q.x + q.y) * q.x * 7.0);
}
fn lumps(p: vec2<f32>) -> f32 {
  let c = floor(p);
  let f = fract(p);
  let u = f * f * (3.0 - 2.0 * f);
  return mix(mix(dice(c), dice(c + vec2(1.0, 0.0)), u.x), mix(dice(c + vec2(0.0, 1.0)), dice(c + 1.0), u.x), u.y);
}

@fragment fn fs_press(i: V) -> @location(0) vec4<f32> {
  let wide = i.gear.y;
  let old = min(i.q.w * 2.5, 1.0);
  let n = lumps(i.at * 1.9 + 400.0);
  let m = lumps(i.at * 7.0 + 900.0);
  // The lines go first and what was churned last, or they would show again.
  let line = clamp(i.q.z * (0.8 + 0.4 * n), 0.0, 1.0) * (1.0 - smoothstep(0.05, 0.6, i.q.w));
  let much = i.q.z * (0.7 + 0.6 * n) * (1.0 - smoothstep(0.5, 1.0, i.q.w));
  if (i.gear.z > 1.5) {
    let patch_ = smoothstep(1.0, 0.25, length(i.q.xy) + (n - 0.5) * 0.4 + (m - 0.5) * 0.15);
    return vec4(0.4 * line, 0.0, 0.0, 0.3 * much) * patch_;
  }
  // Loose ground gives way unevenly, and slumps with time.
  let x = abs(i.q.x) + (n - 0.5) * 0.09 + (m - 0.5) * 0.06;
  let soft = max(pane.w, 0.04) + 0.09 * old;
  let deep = smoothstep(wide + soft, wide - soft, x);
  let lip = smoothstep(wide - soft * 0.5, wide + soft, x) * smoothstep(wide + 0.27, wide + 0.05, x) * (0.35 + 0.9 * n) * (1.0 - 0.6 * old);
  // Cleats lie across a belt, a tyre's run back from the middle.
  let belt = i.gear.z > 0.5;
  let pitch = select(0.17, 0.21, belt);
  let ph = fract(i.q.y / pitch + abs(i.q.x) * select(4.0, 0.8, belt));
  let bar = smoothstep(0.2, 0.6, abs(ph - 0.5) * 2.0);
  let see = smoothstep(pitch * 0.5, pitch * 0.22, pane.w) * (1.0 - smoothstep(0.05, 0.6, old));
  let loosened = smoothstep(wide + SIDE, wide * 0.5, x);
  return vec4(vec3(deep, lip, deep * bar * see) * line, 0.22 * loosened * much);
}
