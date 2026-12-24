// Tracks from above, drawn by tracks.rs. r: how deep the ground is pressed,
// g: the lip thrown up beside it, b: the print of the tread, a: how much was
// driven here.

// Corner x and z, one over its size, metres to a texel.
@group(0) @binding(0) var<uniform> pane: vec4<f32>;

// How far beyond a band its lip reaches.
const LIP: f32 = 0.34;

struct V {
  @builtin(position) p: vec4<f32>,
  @location(0) at: vec2<f32>,
  // Metres across from the middle of the band and along it, strength, age.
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
  let v = select(-1.0, 1.0, (c & 1u) == 1u) * (gear.y + LIP);
  let to = select(-1.0, 1.0, i > 5u) * gear.x + v;
  o.at = s.xy + vec2(cos(s.z), -sin(s.z)) * to;
  let uv = (o.at - pane.xy) * pane.z;
  o.p = vec4(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
  o.q = vec4(v, s.w, select(k.xz, k.yw, far));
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
  let old = i.q.w;
  let n = lumps(i.at * 1.9 + 400.0);
  let m = lumps(i.at * 7.0 + 900.0);
  // Loose ground gives way unevenly, and slumps with time.
  let x = abs(i.q.x) + (n - 0.5) * 0.09 + (m - 0.5) * 0.06;
  let soft = max(pane.w, 0.03) + 0.09 * old;
  var deep = smoothstep(wide + soft, wide - soft, x);
  let lip = smoothstep(wide - soft * 0.5, wide + soft, x) * smoothstep(wide + 0.27, wide + 0.05, x) * (0.35 + 0.9 * n) * (1.0 - 0.6 * old);
  // Cleats lie across a belt, a tyre's run back from the middle.
  let belt = i.gear.z > 0.5;
  let pitch = select(0.17, 0.21, belt);
  let ph = fract(i.q.y / pitch + abs(i.q.x) * select(4.0, 0.8, belt));
  let bar = smoothstep(0.2, 0.6, abs(ph - 0.5) * 2.0);
  let see = smoothstep(pitch * 0.5, pitch * 0.22, pane.w) * (1.0 - smoothstep(0.05, 0.6, old)) * step(i.gear.z, 1.5);
  if (i.gear.z > 1.5) {
    deep *= 0.5 + 0.5 * m;
  }
  let k = clamp(i.q.z * (0.8 + 0.4 * n), 0.0, 1.0);
  return vec4(deep, lip, deep * bar * see, deep * 0.22) * k;
}
