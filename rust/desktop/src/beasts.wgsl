
/* ---------- animals (beasts.rs) ---------- */

// One mesh and one instance each. The bones are bent here: every corner says
// which chain of joints it hangs on, how far along that it sits, and where up
// to four joints of the chain are. The turns come with the instance, two
// numbers of twelve bits to a float.
fn living(mode: f32) -> bool {
  return mode > 3.9 && mode < 4.1;
}
struct Bent { p: vec3<f32>, n: vec3<f32> };

fn halves(a: f32) -> vec2<f32> {
  let b = floor(a / 4096.0);
  return vec2(a - b * 4096.0, b) / 2048.0 - 1.0;
}
fn turned2(a: vec2<f32>) -> vec4<f32> {
  return vec4(halves(a.x), halves(a.y)) * PI;
}
// Nodding, about a line across the body: `at` is its height and place along it.
fn nod(b: Bent, at: vec2<f32>, a: f32) -> Bent {
  let c = cos(a);
  let s = sin(a);
  let d = b.p.yz - at;
  return Bent(vec3(b.p.x, at + vec2(c * d.x - s * d.y, s * d.x + c * d.y)), vec3(b.n.x, c * b.n.y - s * b.n.z, s * b.n.y + c * b.n.z));
}
// Looking round, about an upright through the middle.
fn look(b: Bent, z: f32, a: f32) -> Bent {
  let c = cos(a);
  let s = sin(a);
  let d = b.p.z - z;
  return Bent(vec3(c * b.p.x + s * d, b.p.y, z - s * b.p.x + c * d), vec3(c * b.n.x + s * b.n.z, b.n.y, c * b.n.z - s * b.n.x));
}
// Tipping sideways, about a line along the body at `at` (across, up).
fn tip(b: Bent, at: vec2<f32>, a: f32) -> Bent {
  let c = cos(a);
  let s = sin(a);
  let d = b.p.xy - at;
  return Bent(vec3(at + vec2(c * d.x - s * d.y, s * d.x + c * d.y), b.p.z), vec3(c * b.n.x - s * b.n.y, s * b.n.x + c * b.n.y, b.n.z));
}

const JOINT: f32 = 0.0125;
fn posed(v: VIn) -> Bent {
  var b = Bent(v.pos, v.nrm.xyz);
  // Horns, udders and saddles that this one does not have.
  let worn = u32(floor(v.tint.z / 4096.0));
  if (v.kind.w != 0u && (worn & v.kind.w) == 0u) {
    b.p = vec3(0.0);
    return b;
  }
  let q = vec2<u32>(round(v.uv * 65535.0));
  let m = round(v.mat * 255.0);
  let at0 = vec2(f32(q.x & 255u), f32(q.x >> 8u) - 100.0) * JOINT;
  let at1 = vec2(f32(q.y & 255u), f32(q.y >> 8u) - 100.0) * JOINT;
  let at2 = vec2(m.x, m.y - 100.0) * JOINT;
  let at3 = vec2(m.z, m.w - 100.0) * JOINT;
  let chain = v.kind.y;
  let w = clamp(vec4(f32(v.kind.z) / 31.0) - vec4(0.0, 1.0, 2.0, 3.0), vec4(0.0), vec4(1.0));
  let back = turned2(v.team.yz);
  if (chain >= 1u && chain <= 4u) {
    // A leg: four joints one below the other, and how far it is put out.
    let hind = chain > 2u;
    let right = (chain & 1u) == 0u;
    let two = select(v.pa, v.pb, hind);
    let a = turned2(select(two.xy, two.zw, right)) * w;
    let sp = halves(select(v.pc.x, v.pc.y, hind));
    b = nod(b, at3, a.w);
    b = nod(b, at2, a.z);
    b = nod(b, at1, a.y);
    b = nod(b, at0, a.x);
    b.p.x += select(sp.x, sp.y, right) * w.x * (at0.x - b.p.y);
  } else if (chain >= 5u && chain <= 7u) {
    // Neck, head, and at the end of it the jaw or an ear.
    let a = turned2(v.dust.xy);
    let y = turned2(v.dust.zw);
    let ears = halves(v.pc.z) * PI;
    b = nod(b, at3, select(select(ears.x, ears.y, chain == 7u), a.w, chain == 5u) * w.w);
    b = tip(b, vec2(0.0, at2.x), y.w * w.z);
    b = look(b, at2.y, y.z * w.z);
    b = nod(b, at2, a.z * w.z);
    b = look(b, at1.y, y.y * w.y);
    b = nod(b, at1, a.y * w.y);
    b = look(b, at0.y, y.x * w.x);
    b = nod(b, at0, a.x * w.x);
  } else if (chain == 8u) {
    // A tail: up and down, and from side to side.
    let a = turned2(vec2(v.pc.w, v.team.x));
    b = nod(b, at2, a.y * w.z);
    b = tip(b, vec2(0.0, at1.x), a.w * w.y);
    b = nod(b, at1, a.y * w.y);
    b = tip(b, vec2(0.0, at0.x), a.z * w.x);
    b = nod(b, at0, a.x * w.x);
  } else if (chain >= 9u) {
    // A wing: joints across the body (up, out), beating and swept back.
    let k = select(1.0, -1.0, chain == 10u);
    let a = turned2(v.pa.xy) * k;
    let r1 = vec2(at1.y * k, at1.x);
    let r0 = vec2(at0.y * k, at0.x);
    b.p.x -= r1.x;
    b = look(b, at2.y, a.w * w.y);
    b.p.x += r1.x;
    b = tip(b, r1, a.y * w.y);
    b.p.x -= r0.x;
    b = look(b, at2.y, a.z * w.x);
    b.p.x += r0.x;
    b = tip(b, r0, a.x * w.x);
  }
  // Breathing, then the back arched and bent.
  b.p.x += b.n.x * (back.w / PI) * 0.12 * (1.0 - w.x) * f32(chain < 5u);
  let z = clamp(mix(v.pos.z, at0.y, select(w.x, 0.0, chain == 0u || chain > 8u)) * 1.7, -1.0, 1.0);
  b = nod(b, vec2(back.z / PI + 1.0, 0.0) * 1.6, back.x * z);
  return look(b, 0.0, back.y * z);
}

fn paint_of(a: f32) -> vec3<f32> {
  return srgb_dec(vec3(floor(a / 65536.0), floor(a / 256.0) % 256.0, a % 256.0) / 255.0);
}
fn vs_living(v: VIn) -> MV {
  let m = mat4x4<f32>(vec4(v.m0.xyz, 0.0), v.m1, v.m2, v.m3);
  let b = posed(v);
  let wp = m * vec4(b.p, 1.0);
  var o: MV;
  o.p = g.vp * wp;
  o.w = vec4(wp.xyz, o.p.w);
  o.n = normalize((m * vec4(b.n, 0.0)).xyz);
  o.obj = v.pos;
  o.on = v.nrm.xyz;
  o.tx = normalize(m[0].xyz);
  o.tz = vec4(normalize(m[2].xyz), v.m0.w);
  o.col = v.col;
  o.mat = vec4(0.0);
  o.uv = vec2(0.0);
  o.kind = v.kind.x;
  o.team = vec4(0.0, 0.0, 0.0, 1e4);
  // The two colours of its coat; which pattern they make, and its own number.
  o.pa = vec4(paint_of(v.tint.x), length(m[1].xyz));
  o.pb = vec4(paint_of(v.tint.y), 0.0);
  let own = v.tint.z % 4096.0;
  o.pc = vec4((own % 256.0) / 255.0, fract((own % 256.0) * 0.61803), floor(own / 256.0), 0.0);
  o.tint = vec4(1.0, 1.0, 1.0, 4.0);
  o.dust = vec4(0.0);
  return o;
}

const HAIR: u32 = 0u;
const WOOL: u32 = 1u;
const HORN: u32 = 2u;
const EYE: u32 = 3u;
const FEATHER: u32 = 4u;

// How much of the second colour of its coat is here: `p` where on the animal,
// as it stands, `s` its own numbers, `e` a pixel.
fn coat(what: i32, p: vec3<f32>, up: f32, s: vec2<f32>, e: f32) -> f32 {
  let q = p + vec3(s.x * 31.0, s.y * 17.0, s.x * 13.0 + s.y * 7.0);
  switch what {
    case 1: {
      // Great patches with a clean edge, as on dairy cattle.
      let f = vn3(q * vec3(1.7, 1.9, 1.75)) * 0.74 + vn3(q * 5.1) * 0.2 + vn3(q * 17.0) * 0.06;
      let low = 0.1 * smoothstep(0.75, 0.35, p.y) + 0.05 * smoothstep(0.9, 1.3, p.z);
      let cut = 0.42 + 0.16 * s.y + low;
      return smoothstep(cut - 0.012 - e, cut + 0.012 + e, f);
    }
    case 2: {
      // Small spots and splashes.
      let f = vn3(q * 6.2) * 0.6 + vn3(q * 3.0) * 0.32 + vn3(q * 21.0) * 0.08;
      let cut = 0.60 - 0.08 * s.y;
      return smoothstep(cut - 0.02 - e, cut + 0.02 + e, f);
    }
    case 3: {
      // Darker along the back, pale beneath.
      return smoothstep(-0.35, 0.75, up + 0.35 * (vn3(q * 3.0) - 0.5));
    }
    case 4: {
      // Fore part one colour, the rest another, with a ragged edge.
      let f = p.z + 0.16 * (vn3(q * vec3(4.0, 7.0, 4.0)) - 0.5) + 0.1 * (s.y - 0.5);
      return smoothstep(0.30 - e, 0.34 + e, f);
    }
    case 5: {
      // Dapples: small pale rings run together, soft, on flanks and croup.
      let c = q * 15.0 + 0.5 * vn3(q * 7.0);
      var d = 9.0;
      let i0 = floor(c);
      for (var k = 0; k < 8; k++) {
        let i = i0 + vec3(f32(k & 1), f32((k >> 1) & 1), f32(k >> 2));
        let at = i + 0.6 * vec3(h31(i), h31(i + 3.7), h31(i + 9.1));
        d = min(d, distance(c, at));
      }
      let spot = mix(smoothstep(0.85, 0.1, d), 0.4, smoothstep(0.012, 0.04, e));
      let where_ = smoothstep(0.55, 0.85, p.y) * smoothstep(0.45, 0.05, p.z);
      return (0.08 + 0.36 * vn3(q * 2.1)) * (1.0 - where_) + (0.08 + 0.56 * spot) * where_;
    }
    case 6: {
      // Dirt worked into a fleece, most of it low down and behind.
      let f = vn3(q * 2.3) * 0.55 + vn3(q * 7.0) * 0.45;
      return clamp(smoothstep(0.35, 0.95, f + 0.35 * smoothstep(0.75, 0.4, p.y) + 0.12 * smoothstep(-0.2, -0.6, p.z)), 0.0, 1.0);
    }
    case 7: {
      // A saddle of the second colour over the back.
      let f = up + 0.5 * (vn3(q * 2.6) - 0.5) + 0.25 * (vn3(q * 9.0) - 0.5) - 0.6 * smoothstep(0.25, 0.5, p.z);
      return smoothstep(0.05, 0.16 + e, f);
    }
    default: {
      return 0.0;
    }
  }
}

fn hide(i: MV) -> ModelOut {
  if (g.heat_n.w > -1000.0 && i.w.y < g.heat_n.w) {
    discard;
  }
  let size = i.pa.w;
  let p = i.obj;
  let v = normalize(g.eye.xyz - i.w.xyz);
  let px = fwidth_at(i.w.xyz) / size;
  let near = 1.0 - smoothstep(0.008, 0.03, px);
  let paint = srgb_dec(i.col.rgb);
  let two = coat(i32(round(i.pc.z)), p, i.on.y, i.pc.xy, px);
  // Hair lies along the body and down the legs: a fine grain that way.
  let wool = i.kind == WOOL;
  let grain = select(vn3(p * vec3(34.0, 15.0, 11.0)) * 0.6 + vn3(p * vec3(70.0, 34.0, 26.0)) * 0.4, vn3(p * 15.0) * 0.6 + vn3(p * 34.0) * 0.4, wool);
  var albedo = mix(paint, mix(i.pa.rgb, i.pb.rgb, two) * paint * 4.67, i.col.a);
  var n = normalize(i.n);
  var rough = 0.86;
  var env = 0.6;
  if (i.kind == HAIR || wool || i.kind == FEATHER) {
    let deep = select(0.22, 0.5, wool);
    albedo *= 1.0 + deep * (grain - 0.5) * mix(0.35, 1.0, near);
    if (near > 0.01 && !LITE) {
      let f = select(vec3(22.0, 9.0, 8.0), vec3(13.0), wool);
      let c = p * f;
      let h = vn3(c);
      let bump = vec3(vn3(c + vec3(0.3, 0.0, 0.0)), vn3(c + vec3(0.0, 0.3, 0.0)), vn3(c + vec3(0.0, 0.0, 0.3))) - h;
      n = normalize(n - (i.tx * bump.x + vec3(0.0, bump.y, 0.0) + i.tz.xyz * bump.z) * near * select(0.45, 1.6, wool));
    }
  } else if (i.kind == EYE) {
    rough = 0.12;
    env = 1.0;
  } else {
    rough = 0.5;
  }
  // Mud and dust of the ground it walks on, on the lower legs.
  let bed = textureSampleLevel(t_land, s_clamp, i.w.xz / (2.0 * (g.misc.z + MARGIN)) + 0.5, 4, 0.0);
  let over = i.w.y - bed.a;
  p_ground = mix(vec3(1.0), clamp(bed.rgb / max(g.env_gnd.rgb, vec3(0.02)), vec3(0.3), vec3(2.5)), smoothstep(4.0, 0.3, over));
  albedo = mix(albedo, bed.rgb * 0.8, 0.55 * smoothstep(0.34 * size, 0.0, over + 0.2 * size * (grain - 0.5)));
  albedo = dusk(albedo);
  let soft = saturate(dot(n, v));
  var sh = shadow(i.w.xyz, n, i.p.xy) * clouds(i.w.xyz);
  let lamps = point_lights(i.w.xyz, n, v, albedo, rough, 0.0);
  sh = by_lamp(sh, lamps, albedo);
  var c = shade(albedo, n, v, rough, 0.0, env, sh);
  // Light caught in the tips of the hair, all round the outline.
  if (i.kind != HORN && i.kind != EYE) {
    let fuzz = pow(1.0 - soft, 3.0) * select(0.5, 1.0, wool);
    c += fuzz * (0.25 + albedo) * (g.sun_col.rgb * (0.10 * sh * saturate(dot(n, g.sun.xyz) + 0.4)) + g.env_top.rgb * 0.10 * p_open);
  }
  c *= mix(0.8, 1.0, smoothstep(-0.75, 0.2, n.y));
  // By night a warm body is just made out.
  c *= 1.0 + 0.5 * g.fine.y * (1.0 - 0.8 * sh);
  c += lamps;
  p_edge = smoothstep(0.75, 0.3, soft);
  return ModelOut(vec4(finish(min(c, vec3(24.0)), i.w.w, fow_at(i.w.xz), i.w.xyz), select(1.0 - i.tz.w, 1.0, g.heat_n.w > -1000.0)), 15u);
}
