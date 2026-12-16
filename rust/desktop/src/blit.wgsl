/* ---------- blit to the egui pass ---------- */

struct Blit { @builtin(position) p: vec4<f32>, @location(0) uv: vec2<f32> };
@group(0) @binding(0) var t_blit: texture_2d<f32>;
@group(0) @binding(1) var s_blit: sampler;
@vertex fn vs_blit(@builtin(vertex_index) k: u32) -> Blit {
  let uv = vec2(f32((k << 1u) & 2u), f32(k & 2u));
  var o: Blit;
  o.p = vec4(uv * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.0, 1.0);
  o.uv = uv;
  return o;
}
@fragment fn fs_blit(i: Blit) -> @location(0) vec4<f32> {
  return textureSample(t_blit, s_blit, i.uv);
}
