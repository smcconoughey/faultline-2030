// The land: ground, roads, rock, water and grass. Joined onto shader.wgsl when
// the game starts. t_land and t_splat are worked out at map load by land.rs.

@group(0) @binding(15) var t_land: texture_2d_array<f32>;

/* ---------- loose ground cover: leaf litter, drifting snow and sand, tracks ---------- */

const WIND: vec2<f32> = vec2<f32>(-0.872, -0.49);
const GUST_SPEED: f32 = 6.5;

fn leaf_sheet(p: vec2<f32>, cells: f32, seed: f32, amount: f32, px: f32) -> vec4<f32> {
  let ga = seed * 2.4;
  let bend = textureSampleLevel(t_noise, s_rep, p * 0.037 + seed * 0.21, 0.0).rg - 0.5;
  let q = vec2(p.x * cos(ga) - p.y * sin(ga), p.x * sin(ga) + p.y * cos(ga)) * cells + seed * 17.3 + bend * 2.2;
  let id = floor(q);
  let r3 = h31(vec3(id, seed + 8.1));
  let far = smoothstep(0.3, 0.75, px * cells);
  // Most places have no leaf.
  if (far <= 0.0 && r3 * 0.999 > amount) {
    return vec4(0.0);
  }
  let r1 = h31(vec3(id, seed));
  let r2 = h31(vec3(id, seed + 3.7));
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
  let flat_c = mix(g.leaf_a.rgb, g.leaf_b.rgb, 0.5) * 0.85;
  return vec4(mix(c, flat_c, far), mix(shape * here, amount * 0.5, far));
}

fn gust_at(p: vec2<f32>) -> f32 {
  let along = dot(p, WIND) - g.eye.w * GUST_SPEED;
  let across = dot(p, vec2(-WIND.y, WIND.x));
  let n = textureSampleLevel(t_noise, s_rep, vec2(along / 420.0, across / 700.0), 0.0).r;
  return smoothstep(0.4, 0.68, n);
}

// The veins only where a gust passes.
fn blown(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> f32 {
  let k = gust_at(p);
  if (k <= 0.0) {
    return 0.0;
  }
  return drift_veins(p, dx, dy) * k;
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

// What feet, wheels, oil and fire leave on the ground, painted by `Trail` in
// weather.rs: g wear, b soot, a old tracks.
fn wear_at(p: vec2<f32>) -> vec4<f32> {
  return textureSampleLevel(t_trail, s_clamp, clamp(p * g.misc.y + 0.5, vec2(0.0005), vec2(0.9995)) * 0.5, 1, 0.0);
}

// A track at a place: how deep it is pressed, the lip beside it, how busy the
// way is, and which way its sides lean.
struct Rut { deep: f32, lip: f32, busy: f32, lean: vec2<f32> };

// Where several went it is all one level, churned.
fn churned(a: f32) -> f32 {
  return smoothstep(0.3, 0.72, a);
}
// Metres above the ground round it. No lip stands across another track, and
// two prints on top of each other are none.
fn rut_h(t: vec4<f32>) -> f32 {
  let line = 0.05 * t.g * (1.0 - t.r) - 0.1 * t.r + 0.035 * t.b * (1.0 - smoothstep(0.26, 0.42, t.a));
  return mix(line, -0.05, churned(t.a));
}
fn rut_at(p: vec2<f32>, px: f32) -> Rut {
  var o = Rut(0.0, 0.0, 0.0, vec2(0.0));
  let uv = (p - g.ruts.xy) * g.ruts.z;
  let rim = min(min(uv.x, uv.y), 1.0 - max(uv.x, uv.y));
  if (g.ruts.z <= 0.0 || rim <= 0.0) {
    return o;
  }
  let t = textureSampleLevel(t_trail, s_clamp, uv, 0, 0.0);
  let busy = churned(t.a);
  if (t.r + t.g + busy < 0.004) {
    return o;
  }
  let e = max(g.ruts.w, px * 0.7);
  let h = rut_h(t);
  var hx = h;
  var hz = h;
  if (!LITE) {
    hx = rut_h(textureSampleLevel(t_trail, s_clamp, uv + vec2(e * g.ruts.z, 0.0), 0, 0.0));
    hz = rut_h(textureSampleLevel(t_trail, s_clamp, uv + vec2(0.0, e * g.ruts.z), 0, 0.0));
  }
  let k = smoothstep(0.0, 0.03, rim);
  o.busy = busy * k;
  o.deep = mix(t.r * (1.0 - 0.25 * t.b), 0.55, busy) * k;
  o.lip = t.g * (1.0 - t.r) * (1.0 - busy) * k;
  o.lean = clamp(vec2(h - hx, h - hz) / e, vec2(-1.4), vec2(1.4)) * k;
  return o;
}

// Turf torn open to the soil by a track.
fn furrow(col: vec3<f32>, r: Rut, loose: f32) -> vec3<f32> {
  let soil = earthy(tone(1)) * mix(lumi(tone(1)), lumi(col), 0.6) * mix(0.8, 0.7, r.busy);
  return mix(col, soil, (0.62 * r.deep + 0.4 * r.lip + 0.25 * r.busy) * loose);
}

// `hard` 1 on paving.
fn trodden(col: vec3<f32>, tr: vec4<f32>, hard: f32, n: f32) -> vec3<f32> {
  // Dirt has the hue of the map's earth and is darker than what it lies on.
  let e = tone(1);
  let path = earthy(e) * mix(0.42 * lumi(e) + 0.38 * lumi(col), 0.6 * lumi(col), hard);
  let worn = smoothstep(0.05, 0.75, tr.g * (0.6 + 0.8 * n));
  let web = smoothstep(0.02, 0.8, tr.a) * (0.5 + 0.9 * n);
  var c = mix(col, path, worn * 0.8);
  c = mix(c, path * 0.78, min(web, 1.0) * mix(0.6, 0.5, hard));
  return mix(c, vec3(0.022, 0.02, 0.018), smoothstep(0.0, 0.7, tr.b * (0.55 + 0.9 * n)) * 0.8);
}
// The hue of dirt here, at brightness 1; slush on snow is nearly grey.
fn earthy(e: vec3<f32>) -> vec3<f32> {
  if (g.cover.x > 0.5 && g.cover.x < 1.5) {
    return vec3(1.08, 1.0, 0.9);
  }
  return mix(e / max(lumi(e), 0.01), vec3(1.13, 1.0, 0.8), 0.35);
}

struct Ground {
  col: vec3<f32>,
  rough: f32,
  rut_bump: vec2<f32>,
};

// How deep the ground at hand is driven in.
var<private> p_rut: f32 = 0.0;

// Rings where drops fall: how the water leans.
fn rings(p: vec2<f32>) -> vec2<f32> {
  var s = vec2(0.0);
  for (var k = 0; k < 2; k++) {
    let q = p * (1.15 + 0.6 * f32(k)) + f32(k) * vec2(3.7, 1.3);
    let cell = floor(q);
    let t = g.eye.w * (1.1 + 0.3 * f32(k)) + 7.0 * h31(vec3(cell, 2.0 + f32(k)));
    let drop = floor(t) % 61.0;
    let life = t - floor(t);
    let to = fract(q) - 0.5 - 0.22 * (vec2(h31(vec3(cell, drop)), h31(vec3(cell.yx, drop + 0.5))) * 2.0 - 1.0);
    let r = length(to);
    let off = (r - 0.3 * life) * 26.0;
    s += to / max(r, 0.02) * (off * exp(-off * off) * (1.0 - life) * step(h31(vec3(cell, drop + 9.0)), g.air.y));
  }
  return s;
}

struct Laid { col: vec3<f32>, pert: vec3<f32>, rough: f32, pool: f32 };
// What the weather has left on the ground: sand blown over the roads, snow that
// has settled, and the wet with its puddles. `hard`: how far it is paved.
fn laid_down(col: vec3<f32>, pert: vec3<f32>, rough: f32, sand: vec3<f32>, wp: vec3<f32>, up: f32, hard: f32, na: vec4<f32>, nb: vec4<f32>, near: f32) -> Laid {
  var o = Laid(col, pert, rough, 0.0);
  let p = wp.xz;
  if (g.air.w > 0.0 && hard > 0.01) {
    // In long tongues down the wind, thinner where wheels have run.
    let at = vec2(dot(p, WIND) * 0.017, dot(p, vec2(-WIND.y, WIND.x)) * 0.075);
    let row = textureSampleLevel(t_noise, s_rep, at, 0.0).g + (nb.b - 0.5) * 0.16 - 0.12 * p_rut;
    let k = smoothstep(0.0, 0.13, row - mix(0.78, 0.44, g.air.w)) * hard * 0.9;
    o.col = mix(o.col, sand * (0.94 + 0.12 * nb.g), k);
    o.rough = mix(o.rough, 0.92, k);
    o.pert = mix(o.pert, vec3(0.0), k * 0.7);
  }
  // Where it is a hand lower or higher: two slow waves that never meet again.
  let lie = textureSampleLevel(t_noise, s_rep, p * 0.029, 2.0).a * 0.62 + textureSampleLevel(t_noise, s_rep, mat2x2<f32>(0.8, 0.6, -0.6, 0.8) * p * 0.0083, 2.0).g * 0.38;
  if (g.air.z > 0.0) {
    // It comes in patches, last of all where it is paved or driven on.
    let deep = g.air.z * 1.3 - 0.2 * hard - 0.35 * p_rut - lie * 0.86 - (nb.g - 0.5) * 0.16;
    let k = smoothstep(-0.03, 0.2, deep) * smoothstep(0.52, 0.8, up + (nb.r - 0.5) * 0.14) * mix(0.94, 0.84, hard);
    o.col = mix(o.col, vec3(0.64, 0.69, 0.765) * (0.95 + 0.1 * na.b), k);
    o.rough = mix(o.rough, 0.72, k);
    o.pert = mix(o.pert, o.pert * 0.35, k);
  }
  if (g.air.x > 0.0) {
    let w = g.air.x;
    o.col = mix(o.col, o.col * mix(vec3(0.62, 0.60, 0.57), vec3(0.50, 0.51, 0.53), hard), w);
    o.rough = mix(o.rough, mix(0.58, 0.3, hard), w);
    o.pert *= 1.0 - 0.35 * w;
    // Water stands where it is level: in hollows, in ruts, along the kerb.
    let dip = lie + (nb.r - 0.5) * 0.03 + 0.14 * p_rut;
    let edge = mix(0.74, 0.615, w);
    o.pool = smoothstep(edge, edge + 0.034, dip) * smoothstep(0.965, 0.992, up) * smoothstep(0.0, 0.3, w);
    if (o.pool > 0.0) {
      o.col *= 1.0 - 0.5 * o.pool;
      o.rough = mix(o.rough, 0.07, o.pool);
      var lean = vec2(0.0);
      if (near > 0.0 && g.air.y > 0.0) {
        lean = rings(p) * 0.5 * near;
      }
      o.pert = mix(o.pert, vec3(lean.x, 0.0, lean.y), o.pool);
    }
  }
  return o;
}

fn ground_cover(col0: vec3<f32>, rough0: f32, wp: vec3<f32>, sp: vec4<f32>, dx: vec2<f32>, dy: vec2<f32>, n_lo: f32, n_hi: f32) -> Ground {
  var o: Ground;
  o.col = col0;
  o.rough = rough0;
  o.rut_bump = vec2(0.0);
  let kind = g.cover.x;
  let p = wp.xz;
  let px = max(length(dx), length(dy));
  let trail = wear_at(p);
  let rut = rut_at(p, px);
  let worn = smoothstep(0.05, 0.7, trail.g) * (1.0 - max(sp.b, sp.a)) * smoothstep(0.05, 0.5, wp.y);
  let pressed = rut.deep;
  let lip = rut.lip;
  p_rut = pressed;
  let dry = smoothstep(0.05, 0.5, wp.y) * (1.0 - sp.g * 0.8);
  let paved = max(sp.b, sp.a);
  let amt = g.cover.y;
  var bank = 0.0;
  if (kind > 0.5 && kind < 3.5) {
    bank = textureSampleLevel(t_trail, s_clamp, clamp(p * g.misc.y + 0.5, vec2(0.0009765625), vec2(0.9990234375)) * 0.25 + vec2(0.5, 0.0), 1, 0.0).r;
  }
  let loose = (1.0 - paved) * dry;
  o.rut_bump = rut.lean * 0.4 * loose;
  if (kind < 0.5) {
    o.col = furrow(o.col, rut, loose);
  } else if (kind < 1.5) {
    // Snow: luminous powder drifts, and shallow tracks only a little darker.
    o.rut_bump *= 0.6;
    let g1 = gust_at(p);
    let veins = drift_veins(p, dx, dy) * (0.35 + 0.65 * g1) * amt * dry * (1.0 - paved * 0.6);
    let drifted = smoothstep(0.15, 0.6, bank * (0.6 + 0.8 * n_hi)) * dry * (1.0 - paved * 0.6);
    o.col = mix(o.col, vec3(0.75, 0.80, 0.87), drifted * 0.72 * (1.0 - pressed));
    o.col = mix(o.col, vec3(0.83, 0.87, 0.93), veins * 0.62 * (1.0 - pressed * 0.7));
    let rutted = pressed * (1.0 - paved * 0.55) * dry * (0.8 + 0.4 * n_hi);
    o.col = mix(o.col, o.col * vec3(0.74, 0.77, 0.83), rutted * 0.82);
    o.col = o.col + vec3(0.035, 0.036, 0.04) * lip * dry;
    o.rough = mix(o.rough, 0.4, rutted * 0.62);
  } else if (kind < 2.5) {
    let g1 = gust_at(p);
    let ragged = bank * (0.55 + 0.9 * n_hi) + (n_lo - 0.5) * 0.12;
    let heap = smoothstep(0.16, 0.5, ragged - g1 * 0.05) * dry;
    let along = dot(p, WIND);
    let across = dot(p, vec2(-WIND.y, WIND.x));
    let row = textureSampleLevel(t_noise, s_rep, vec2(along * 0.006, across * 0.055), 0.0).g;
    let strays = (0.03 + 0.3 * smoothstep(0.62, 0.8, row)) * dry * (1.0 - paved * 0.5) * amt;
    var amount = max(heap, strays) * (1.0 - pressed) * (1.0 - worn * 0.75);
    amount = clamp(amount + lip * 0.55 * dry * max(heap, 0.3), 0.0, 1.0);
    o.col = mix(o.col, mix(o.col, g.leaf_b.rgb, 0.35) * vec3(0.62, 0.5, 0.4), heap * (1.0 - pressed) * 0.6);
    o.col = o.col * (1.0 - 0.12 * pressed * (1.0 - paved));
    var acc = vec4(0.0);
    if (amount > 0.01) {
      for (var k = 0; k < select(4, 2, LITE); k++) {
        let cells = 1.25 + f32(k) * 0.5;
        let sh = leaf_sheet(p, cells, f32(k) + 1.0, amount, px);
        acc = vec4(mix(acc.rgb, sh.rgb, sh.a), max(acc.a, sh.a));
      }
    }
    let run = leaf_sheet(p - WIND * g.eye.w * 5.0, 1.1, 9.0, g1 * 0.2 * amt * dry, px);
    acc = vec4(mix(acc.rgb, run.rgb, run.a), max(acc.a, run.a));
    o.col = mix(o.col, acc.rgb, acc.a);
    o.rough = mix(o.rough, 0.85, acc.a);
  } else if (kind < 3.5) {
    let g1 = gust_at(p);
    let veins = drift_veins(p, dx, dy) * (0.25 + 0.75 * g1) * amt * dry * (1.0 - paved * 0.6);
    let drifted = smoothstep(0.15, 0.6, bank * (0.6 + 0.8 * n_hi)) * dry * (1.0 - pressed) * (1.0 - paved * 0.6);
    o.col = mix(o.col, o.col * 1.15 + vec3(0.06, 0.048, 0.03), drifted * 0.65);
    o.col = mix(o.col, o.col * 1.24 + vec3(0.08, 0.065, 0.045), veins * 0.55 * (1.0 - pressed * 0.6));
    o.col = mix(o.col, o.col * vec3(0.76, 0.72, 0.67), pressed * (1.0 - paved * 0.75) * dry * (0.75 + 0.5 * n_hi));
    o.col = o.col + o.col * 0.12 * lip * dry;
  } else if (kind < 4.5) {
    // Ash sifts down between the blades; roads and yards are swept.
    let fall = smoothstep(0.4, 0.72, n_lo * 0.55 + n_hi * 0.45) * 0.36 * amt * dry * (1.0 - pressed) * (1.0 - paved);
    o.col = mix(o.col, vec3(0.18, 0.18, 0.19), fall);
    let veins = blown(p, dx, dy) * amt * dry * (1.0 - paved * 0.8);
    o.col = mix(o.col, vec3(0.09, 0.09, 0.1), veins * 0.4);
    o.col = furrow(o.col, rut, loose);
  } else {
    let veins = blown(p, dx, dy) * amt * dry * (1.0 - paved);
    o.col = mix(o.col, o.col * 1.18 + vec3(0.04, 0.04, 0.015), veins * 0.5);
    o.col = furrow(o.col, rut, loose);
  }
  if (paved > 0.01) {
    // Paving takes on the dust of the land, in patches some metres wide.
    let dust = paved * (0.26 + 0.16 * smoothstep(0.35, 0.65, n_lo * 0.75 + n_hi * 0.25) + 0.25 * pressed);
    o.col = mix(o.col, earthy(tone(1)) * lumi(o.col) * 0.9, dust);
  }
  if (trail.g + trail.b + trail.a > 0.01) {
    o.col = trodden(o.col, trail, paved, n_hi);
    o.rough = mix(o.rough, 0.9, worn);
  }
  return o;
}

/* ---------- terrain ---------- */

// How far the drawn land goes on past the edge of the map (land.rs).
const MARGIN: f32 = 48.0;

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

// One ground material at a point: colour, how the surface leans, roughness.
struct Lay { a: vec3<f32>, n: vec2<f32>, r: f32 };

// Slabs on a grid: a thin joint round each and a tone of its own. Both are
// gone before they get finer than a pixel.
fn slabs(q: vec2<f32>, cell: vec2<f32>, px: f32, k: f32) -> f32 {
  let at = q / cell;
  let j = (0.5 - abs(fract(at) - 0.5)) * cell;
  let gap = smoothstep(0.03 + px, 0.012, min(j.x, j.y)) * smoothstep(0.32, 0.05, px);
  let tone = (h31(vec3(floor(at), 5.0)) - 0.5) * smoothstep(0.5, 0.15, px / min(cell.x, cell.y));
  return 1.0 + k * (0.17 * tone - 0.34 * gap);
}

// Paving beside a street in town, a shade lighter at the kerb.
fn sidewalk(e: f32, along: f32, aa: f32, tone: f32, soil: vec3<f32>, sand: bool, green: bool) -> vec3<f32> {
  var c = vec3(0.235, 0.226, 0.208) * (0.95 + 0.1 * tone);
  // Flags in rows along the street, then the kerb: long stones, and the
  // shade of the step down to the road.
  let kerb = smoothstep(-0.62 - aa * 0.5, -0.52 + aa * 0.5, e);
  c *= mix(slabs(vec2(e + 0.55, along), vec2(1.2, 1.5), aa, 1.0), 1.3 * slabs(vec2(0.5, along), vec2(9.0, 2.0), aa, 0.7), kerb);
  c *= 1.0 - 0.4 * smoothstep(0.12 + aa, 0.02, abs(e + 0.6)) * smoothstep(0.4, 0.08, aa);
  if (sand) {
    c = mix(c, soil * lumi(c) / max(lumi(soil), 0.01), 0.55);
  }
  if (!green) {
    c = mix(c, soil * 0.95, 0.3);
  }
  return c;
}

// The photo at two scales, turned against each other so it never tiles, and
// one normal map up close.
fn lay(l: i32, uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, near: f32) -> Lay {
  let sc = g.tints[l].w;
  let s2 = sc * 0.29;
  let m = mat2x2<f32>(0.8, 0.6, -0.6, 0.8);
  let wide = textureSampleGrad(t_la, s_rep, m * uv * s2 + vec2(0.37, 0.19), l, m * dx * s2, m * dy * s2).rgb;
  let fine = textureSampleGrad(t_la, s_rep, uv * sc, l, dx * sc, dy * sc).rgb;
  var o: Lay;
  o.a = mix(fine, wide, 0.38) * g.tints[l].rgb;
  o.n = vec2(0.0);
  o.r = 0.86;
  if (near > 0.0 && !LITE) {
    let n = textureSampleGrad(t_ln, s_rep, uv * sc, l, dx * sc, dy * sc).rgb;
    o.n = (n.xy - 0.5) * near;
    o.r = mix(0.86, n.z, near);
  }
  return o;
}
// The photo with its blotches evened out: at 1 only its mean tone is left.
fn even(a: vec3<f32>, l: i32, k: f32) -> vec3<f32> {
  return mix(a, textureSampleLevel(t_la, s_rep, vec2(0.5), l, 12.0).rgb * g.tints[l].rgb, k);
}
// Sand or turf come back over an edge: all of it at the rim, less further in,
// the last of it grain by grain. How far in wanders slowly along the edge, so
// it never bites holes. `d`: metres in, `wide`: how far it reaches at most.
fn drift(d: f32, wide: f32, p: vec2<f32>, grain: f32) -> f32 {
  let slow = 0.5 + 0.5 * sin(dot(p, vec2(0.37, 0.23)) + 1.9 * sin(dot(p, vec2(-0.17, 0.29))));
  let k = 1.0 - clamp(d / (wide * mix(0.35, 1.0, slow)), 0.0, 1.0);
  let s = k * k * (3.0 - 2.0 * k);
  return clamp(s + (grain - 0.5) * 7.0 * s * (1.0 - s), 0.0, 1.0);
}
// About every 64 m the wind has blown a shallow drift in over the edge it comes
// from: 6 to 15 m long there, thinner grain by grain towards the middle.
// `away`: from the middle of the road to this side of it.
fn blown_in(along: f32, d: f32, half: f32, away: vec2<f32>, p: vec2<f32>, grain: f32) -> f32 {
  let size = 0.5 + 0.5 * sin(dot(p, vec2(0.031, -0.023)) + 1.0);
  let off = abs(along - 32.0 - 9.0 * sin(dot(p, vec2(0.021, 0.017)))) / mix(3.0, 7.5, size);
  let heap = smoothstep(1.0, 0.15, off) * smoothstep(0.1, 0.4, -dot(away, WIND)) * smoothstep(0.05, 0.3, size);
  let k = min(1.7 * heap * pow(1.0 - clamp(d / (half * (0.45 + 0.85 * heap)), 0.0, 1.0), 1.4), 1.0);
  return clamp(k + (grain - 0.5) * 3.2 * k * (1.0 - k), 0.0, 1.0);
}
// Asphalt in the desert: bleached by the sun and filmed with dust, never
// blue-black.
fn sunned(c: vec3<f32>, sand: vec3<f32>) -> vec3<f32> {
  let l = lumi(c);
  return mix(vec3(l), sand * l / max(lumi(sand), 0.01), 0.55) * 2.1;
}
// Height blend: whichever stands higher at a border shows first.
fn hb(w: f32, h: f32) -> f32 {
  return smoothstep(0.25, 0.75, w + (h - 0.5) * 1.7 * w * (1.0 - w) * 2.0);
}
fn nz(uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, k: f32) -> vec4<f32> {
  return textureSampleGrad(t_noise, s_rep, uv * k, dx * k, dy * k);
}

// Height over the water about here: a canal has some that stands above the sea.
fn over(y: f32, r: f32) -> f32 {
  return select(y, r * 12.0 - 6.0, g.fine.w > 0.5);
}

// Height of the drawn ground.
fn relief_h(xz: vec2<f32>) -> f32 {
  let uv = clamp(xz * g.misc.y + 0.5, vec2(0.0), vec2(1.0));
  return textureSampleLevel(t_h, s_clamp, uv, 0.0).g * 40.0 - 6.0;
}

struct Rock { a: vec3<f32>, p: vec3<f32>, r: f32, shelf: f32 };

// Layered rock: beds of uneven thickness and tone, hard ones standing out as
// shelves with a dark undercut below, runnels down the face.
fn rock_at(wp: vec3<f32>, wn: vec3<f32>, gx: vec3<f32>, gy: vec3<f32>, v: vec3<f32>, na: vec4<f32>, near: f32) -> Rock {
  let y = wp.y + (na.g - 0.5) * 1.5 + sin(wp.x * 0.05 + wp.z * 0.04) * 0.8;
  let thick = 1.35;
  let k = y / thick + 0.3 * sin(y * 1.7);
  let id = floor(k);
  let f = k - id;
  let tone = h31(vec3(id, 3.0, 7.0));
  let hard = step(0.45, h31(vec3(id, 9.0, 2.0)));
  let px = (abs(gx.y) + abs(gy.y)) / thick;
  let fine = 1.0 - smoothstep(0.25, 0.8, px);
  // Beds come and go along the face.
  let run = smoothstep(0.36, 0.62, na.r * 0.6 + na.a * 0.4);
  let shelf = smoothstep(0.7, 0.92, f) * hard * fine * (0.35 + 0.65 * run);
  let under = smoothstep(0.3, 0.0, f) * fine * run;
  let face = 1.0 - smoothstep(0.55, 0.9, wn.y);
  // Hard beds stand forward: shift the photo with the view.
  let vt = v - wn * dot(v, wn);
  let q = wp - vt / max(abs(dot(v, wn)), 0.35) * (0.22 * (1.0 - f * hard)) * face;
  // The two sides it faces most; the ground photo only where nearly flat.
  let w3 = pow(abs(wn), vec3(4.0));
  let top = w3.y / (w3.x + w3.y + w3.z);
  let side = w3.x / max(w3.x + w3.z, 1e-4);
  var a = vec3(0.0);
  var p = vec3(0.0);
  var r = 0.0;
  if (top > 0.12) {
    let s = lay(2, q.xz, gx.xz, gy.xz, near);
    let w = smoothstep(0.12, 0.7, top);
    a += s.a * w;
    p += vec3(s.n.x, 0.0, s.n.y) * w;
    r += s.r * w;
  }
  let rest = 1.0 - smoothstep(0.12, 0.7, top);
  if (rest > 0.01) {
    let sx = smoothstep(0.35, 0.65, side);
    if (sx > 0.01) {
      let s = lay(2, q.zy, gx.zy, gy.zy, near);
      a += s.a * sx * rest;
      p += vec3(0.0, s.n.y, s.n.x) * sx * rest;
      r += s.r * sx * rest;
    }
    if (sx < 0.99) {
      let s = lay(2, q.xy, gx.xy, gy.xy, near);
      a += s.a * (1.0 - sx) * rest;
      p += vec3(s.n.x, s.n.y, 0.0) * (1.0 - sx) * rest;
      r += s.r * (1.0 - sx) * rest;
    }
  }
  var o: Rock;
  let bed = mix(vec3(0.7, 0.67, 0.66), vec3(1.24, 1.16, 1.06), tone);
  let runnel = 0.86 + 0.28 * na.b;
  o.a = a * mix(vec3(1.0), bed, 0.35 + 0.65 * face) * mix(1.0, runnel, face) * (1.0 - 0.36 * under * face) * (1.0 + 0.32 * shelf * face);
  o.p = p * 1.35 + vec3(0.0, (shelf * 0.9 - under * 0.55) * face, 0.0);
  o.r = r;
  o.shelf = shelf * face;
  return o;
}

// Where the ground past the border of a map by the sea takes its shape from:
// `past` in land.rs, sum for sum.
fn past(p: vec2<f32>) -> vec2<f32> {
  let h = g.misc.z;
  let o = max(max(abs(p.x), abs(p.y)) - h, 0.0);
  let a = min(o * o / (o + 16.0) * 0.7, 26.0);
  return clamp(p + a * sin(vec2(p.y * 0.052 + p.x * 0.013 + 1.3, p.x * 0.047 + p.y * 0.011 + 4.1)), vec2(-h), vec2(h));
}

// The mean tone of one ground material.
fn tone(l: i32) -> vec3<f32> {
  return textureSampleLevel(t_la, s_rep, vec2(0.5), l, 12.0).rgb * g.tints[l].rgb;
}
// The ground as the water mirrors it: the waves break up any detail, so only
// its colours and light, and nothing below the waterline.
fn mirrored(i: TV) -> vec4<f32> {
  let wp = i.w.xyz;
  let p = wp.xz;
  let under = wp.y < g.heat_n.w;
  var out = vec4(0.0);
  if (!under) {
    let out_m = max(abs(p.x), abs(p.y)) - g.misc.z;
    let inside = 1.0 - i.skirt;
    let suv = select(1.0 - abs(1.0 - abs(p * g.misc.y + 0.5)), past(p) * g.misc.y + 0.5, g.deep.w > 0.5);
    let luv = p / (2.0 * (g.misc.z + MARGIN)) + 0.5;
    let sp = textureSampleLevel(t_splat, s_clamp, suv, 0.0) * vec4(1.0, smoothstep(9.0, 0.0, out_m), inside, inside);
    let land = textureSampleLevel(t_land, s_clamp, luv, 0, 0.0);
    let rd = textureSampleLevel(t_land, s_clamp, luv, 1, 0.0);
    let yd = textureSampleLevel(t_land, s_clamp, luv, 3, 0.0);
    let mulch = textureSampleLevel(t_h, s_clamp, suv, 0.0);
    let wn = normalize(i.n);
    let v = normalize(g.eye.xyz - wp);
    let ground = tone(0);
    var col = mix(ground, tone(3), max(land.a, 0.0) * (1.0 - sp.r) * 0.9);
    col = mix(col, tone(1), sp.r) * land.rgb;
    let steep = smoothstep(0.86, 0.72, wn.y) * (1.0 - max(sp.b, sp.a));
    col = mix(col, tone(2), smoothstep(0.2, 0.8, max(sp.g, steep)));
    col = mix(col, tone(5), smoothstep(0.08, 0.85, max(sp.a, smoothstep(-0.8, 0.5, max(yd.x, yd.z)))));
    col = mix(col, tone(4) * vec3(1.36, 1.12, 0.86), smoothstep(-0.3, 0.25, rd.z) * step(0.0, rd.w));
    col *= mix(1.0, mix(0.44, 1.0, mulch.b), inside) * mix(1.0, 0.6, smoothstep(0.5, 0.12, over(wp.y, mulch.r)) * (1.0 - g.misc.w));
    let beyond = smoothstep(-1.0, 40.0, out_m);
    col = dusk(col);
    col = mix(col, vec3(lumi(col)), beyond * 0.45) * (1.0 - 0.45 * beyond);
    let lamps = point_lights(wp, wn, v, col, 0.86, 0.0);
    let sh = by_lamp(sunlit(wp, wn, i.p.xy), lamps, col);
    let c = shade(col, wn, v, 0.86, 0.0, 0.65, sh) + lamps;
    out = vec4(mix(finish(c, i.w.w, fow_at(p), wp), border_haze(), smoothstep(6.0, 74.0, out_m)), 1.0);
  }
  if (under) {
    discard;
  }
  return out;
}

// The light of dunes and ripples is painted into the ground, for the sun the
// map was made under (land.rs). Now that it stands elsewhere, the paint turns.
fn painted(s: vec2<f32>, sun: vec3<f32>) -> f32 {
  let y = max(sun.y, 0.36);
  let k = clamp((y - dot(s, sun.xz)) / (sqrt(1.0 + dot(s, s)) * y), 0.4, 1.75);
  return 1.0 + (k - 1.0) * g.sun0.w;
}
fn turned(land: vec4<f32>, luv: vec2<f32>) -> vec4<f32> {
  if (g.sun0.w <= 0.0) {
    return land;
  }
  let s = textureSampleLevel(t_land, s_clamp, luv, 5, 0.0).xy;
  // Neither a sun gone down nor a weak moon paints much.
  let now = mix(1.0, painted(s, g.sun.xyz), smoothstep(0.0, 0.8, lumi(g.sun_col.rgb)));
  return vec4(land.rgb * now / painted(s, g.sun0.xyz), land.a);
}

@fragment fn fs_terrain(i: TV) -> @location(0) vec4<f32> {
  if (g.heat_n.w > -1000.0) {
    return mirrored(i);
  }
  let wp = i.w.xyz;
  let p = wp.xz;
  let gx = dpdx(wp) * g.fine.x;
  let gy = dpdy(wp) * g.fine.x;
  let dist = i.w.w;
  let hm = g.misc.z;
  let out_m = max(abs(p.x), abs(p.y)) - hm;
  let inside = 1.0 - i.skirt;
  let edge = smoothstep(9.0, 0.0, out_m);
  // The land past the border mirrors the land inside it.
  // By the sea the shoreline runs on instead.
  let suv = select(1.0 - abs(1.0 - abs(p * g.misc.y + 0.5)), past(p) * g.misc.y + 0.5, g.deep.w > 0.5);
  let luv = p / (2.0 * (hm + MARGIN)) + 0.5;
  let sp = textureSampleLevel(t_splat, s_clamp, suv, 0.0) * vec4(1.0, edge, inside, inside);
  let land = turned(textureSampleLevel(t_land, s_clamp, luv, 0, 0.0), luv);
  let rd = textureSampleLevel(t_land, s_clamp, luv, 1, 0.0);
  // Bases lie in a layer of their own (bases.rs), so the two blend evenly
  // wherever they meet.
  let yd = textureSampleLevel(t_land, s_clamp, luv, 3, 0.0);
  let kinds = textureGather(3, t_land, s_clamp, luv, 1);
  let most = max(max(kinds.x, kinds.y), max(kinds.z, kinds.w));
  let least = min(min(kinds.x, kinds.y), min(kinds.z, kinds.w));
  // Which way the nearest road runs across, before any branching.
  let dlx = dpdx(rd.x) * g.fine.x;
  let dly = dpdy(rd.x) * g.fine.x;
  // Two looks at the noise serve everything: four patterns a few metres wide,
  // four a few hands wide.
  let na = nz(p + vec2(5.0), gx.xz, gy.xz, 0.06);
  let nb = nz(p, gx.xz, gy.xz, 0.37);
  let wn = normalize(i.n);
  let v = normalize(g.eye.xyz - wp);
  // Relief thins out with distance; cut off, it leaves a line across the view.
  let near = smoothstep(175.0, 115.0, dist);
  let is_snow = g.cover.x > 0.5 && g.cover.x < 1.5;
  let is_sand = g.cover.x > 2.5 && g.cover.x < 3.5;
  let green = !is_snow && !is_sand;

  // Soil and turf.
  var l0 = lay(0, p, gx.xz, gy.xz, near);
  // Every mark in the photo comes round again; on snow each one shows.
  l0.a = even(l0.a, 0, select(0.0, 0.5, is_snow));
  l0.n *= select(1.0, 0.25, is_snow);
  var col = l0.a;
  var pn = l0.n;
  var rg = l0.r;
  let turf = max(land.a, 0.0) * (1.0 - sp.r);
  if (turf > 0.01) {
    let q = lay(3, p, gx.xz, gy.xz, near);
    let high = clamp(lumi(q.a) / max(lumi(tone(3)), 0.01) - 1.0, -0.6, 0.6);
    let w = mix(smoothstep(0.05, 0.95, turf + (nb.g - 0.5) * 0.15), smoothstep(0.3, 0.7, turf + high * 0.5 + (nb.g - 0.5) * 0.35), 0.6);
    col = mix(col, q.a, w * 0.9);
    pn = mix(pn, q.n, w);
    rg = mix(rg, q.r, w);
  }
  var bare = 0.0;
  let mulch = textureSampleLevel(t_h, s_clamp, suv, 0.0);
  let bed = mulch.a * inside * 0.8 * f32(!is_snow);
  let earth = max(sp.r, bed);
  if (earth > 0.01) {
    let q = lay(1, p, gx.xz, gy.xz, near);
    // One ground runs out into the other over a few metres, grain by grain:
    // what lies high in either photo shows first.
    let high = clamp(lumi(l0.a) / max(lumi(tone(0)), 0.01) - lumi(q.a) / max(lumi(tone(1)), 0.01), -0.6, 0.6);
    let w = mix(smoothstep(0.06, 0.94, earth + (nb.b - 0.5) * 0.14), smoothstep(0.3, 0.7, earth + high * 0.55 + (nb.b - 0.5) * 0.3), 0.75 * f32(!is_snow));
    if (is_snow) {
      // Snow blown thin over frozen ground.
      let thin = mix(l0.a * vec3(0.84, 0.89, 0.97), q.a * vec3(0.72, 0.78, 0.9), 0.5);
      col = mix(col, thin, w * 0.75);
      pn = mix(pn, l0.n * 0.8 + q.n * 0.3, w);
      rg = mix(rg, 0.6, w);
    } else {
      // Grass thins and dries out before it gives way.
      col = mix(col, vec3(lumi(col)) * vec3(1.3, 1.15, 0.62), smoothstep(0.02, 0.4, sp.r) * 0.3 * f32(green));
      // Soil under temperate grass is olive-brown: greyer, and the sky turns
      // it mauve.
      let soil = mix(q.a, vec3(lumi(q.a)) * vec3(1.06, 1.0, 0.64), 0.6 * f32(green));
      col = mix(col, soil * mix(1.0, 0.82, bed), w);
      pn = mix(pn, q.n * 1.15, w);
      rg = mix(rg, q.r, w);
      bare = w;
    }
  }
  col = col * land.rgb;

  // Scorched black (scars.rs): the rock under it as well, and the asphalt half.
  let soot = f32(is_sand) * smoothstep(0.5, 0.24, lumi(land.rgb));

  // Rock, wherever it is steep too.
  let steep0 = smoothstep(select(0.86, 0.82, is_snow), select(0.72, 0.66, is_snow), wn.y + (na.r - 0.5) * 0.12) * (1.0 - max(sp.b, sp.a));
  // Pond banks are earth, not rock.
  let steep = steep0 * mix(smoothstep(2.1, 3.3, wp.y), 1.0, max(g.deep.w, f32(!green))) * max(smoothstep(0.02, 0.3, sp.g), smoothstep(0.68, 0.5, wn.y));
  let rocky = max(sp.g, steep);
  var pert = vec3(pn.x, 0.0, pn.y);
  if (rocky > 0.01) {
    let rk = rock_at(wp, wn, gx, gy, v, na, near);
    var rc = rk.a * (0.86 + 0.28 * na.a) * mix(vec3(1.0), land.rgb, max(0.45, soot));
    // What settles on the flats and shelves: snow, sand, or a little green.
    let flat_k = wn.y + (nb.r - 0.5) * 0.3 + rk.shelf * 0.22;
    var cap = smoothstep(0.8, 0.93, flat_k) * smoothstep(0.34, 0.6, na.g * 0.6 + nb.g * 0.4) * 0.65;
    if (is_snow) {
      rc = mix(rc, vec3(lumi(rc)) * vec3(0.86, 0.92, 1.04), 0.42) * 1.2;
      cap = smoothstep(0.6, 0.84, flat_k) * smoothstep(0.2, 0.5, na.g * 0.5 + nb.g * 0.5) * 0.95;
      // Whole on the tops: holes in it look like mould.
      cap = max(cap, smoothstep(0.84, 0.95, wn.y));
    } else if (is_sand) {
      // Tabletops lie under one sheet of sand, the rock bare at their rims.
      // (maps.js says where).
      cap = smoothstep(0.8, 0.98, wn.y + rk.shelf * 0.22) * (0.45 + 0.35 * smoothstep(0.1, 0.9, na.g)) * (1.0 - 0.85 * smoothstep(0.62, 0.86, sp.g));
    }
    let w = hb(rocky, nb.b * 0.6 + na.g * 0.4) * (1.0 - cap * smoothstep(1.4, 0.6, rocky + steep));
    col = mix(col, mix(rc, col, cap), w);
    pert = mix(pert, mix(rk.p, pert, cap), w);
    rg = mix(rg, mix(rk.r, rg, cap), w);
  }

  // Above the snow line (land.rs says where): closed snow, thinning out to wet
  // ground where it has thawed, gone from the cliffs and swept off squares.
  var white = 0.0;
  if (land.a < 0.0) {
    white = smoothstep(0.22, 0.74, (na.g - 0.5) * 0.36 + (nb.g - 0.5) * 0.12 - land.a) * smoothstep(0.5, 0.78, wn.y + (nb.r - 0.5) * 0.12) * (1.0 - 0.85 * sp.a);
    col *= 1.0 + 0.3 * max(land.a * 4.0, -1.0);
    col = mix(col, vec3(0.52, 0.57, 0.645) * (0.95 + 0.1 * na.b) * mix(1.0, lumi(land.rgb), 0.2), white);
    pert = mix(pert, pert * 0.3, white);
    rg = mix(rg, 0.62, white);
  }

  // Yards and squares: even concrete.
  let pave = sp.a;
  let wear = na.r * 0.5 + na.g * 0.3 + nb.g * 0.2;
  if (pave > 0.01) {
    let q = lay(5, p, gx.xz, gy.xz, near);
    var c = even(q.a, 5, 0.75) * (0.95 + 0.1 * na.b);
    c *= slabs(p, vec2(3.0, 3.0), max(length(gx.xz), length(gy.xz)), select(1.0, 0.35, is_snow || is_sand));
    var r = q.r;
    if (is_snow) {
      c = mix(c, l0.a * 0.94, 0.4);
      r = mix(r, l0.r, 0.35);
    } else if (is_sand) {
      // Dusted over, so it takes the colour of the sand.
      c = mix(c, l0.a * lumi(c) / max(lumi(l0.a), 0.01), 0.85) * 1.12;
      c = mix(c, l0.a * 0.96, 0.4);
    }
    // Chipped at the edge, with grit about it.
    let to = pave + (na.b - 0.5) * 0.14 + (nb.g - 0.5) * 0.16;
    let w = max(smoothstep(0.44, 0.54, to), smoothstep(0.12, 0.45, pave) * smoothstep(0.5, 0.75, nb.b * 0.7 + pave * 0.5) * 0.5);
    col = mix(col, c, w);
    pert = mix(pert, vec3(q.n.x * 0.35, 0.0, q.n.y * 0.35), w);
    rg = mix(rg, r, w);
  }

  // Roads.
  let e0 = rd.z;
  let built = wp.y > -0.15;
  var on_road = 0.0;
  // How firm the ground is, how far a base covers it and where its streets run.
  var firm = pave;
  var yard = 0.0;
  var drive = 0.0;
  // Unit step across the road, away from its middle line.
  let det = gx.x * gy.z - gx.z * gy.x;
  var ax = vec2(dlx * gy.z - dly * gx.z, dly * gx.x - dlx * gy.x) / select(det, 1e-9, abs(det) < 1e-9);
  let al = length(ax);
  ax = select(vec2(0.0), ax / al, al > 0.6 && al < 1.6) * sign(rd.x);
  let lat = abs(rd.x);
  let hw = e0 + lat;
  let px = max(abs(dlx) + abs(dly), 0.01);
  let aa = clamp(px, 0.02, 0.6);
  // What the road itself takes of the paving beside it counts too.
  let town = smoothstep(0.35, 0.6, pave / clamp(smoothstep(-0.3, 0.3, 0.5 - sp.b), 0.3, 1.0));
  // Where asphalt gives way to a base's dirt drive (bases.rs) both lie here.
  let worn = rd.w < 0.0 && rd.y < 0.0;
  if (built && e0 > -4.2 && rd.w < 0.0) {
    // Dirt track: two wheel lines trodden into the ground, deep in one place
    // and nearly grown over in the next, and little else.
    let k = clamp(-rd.w, 0.0, 1.0);
    let q = lay(1, p, gx.xz, gy.xz, near);
    let used = smoothstep(0.3, 0.62, na.g * 0.7 + nb.a * 0.3);
    let w = 0.2 + 0.2 * used + (nb.r - 0.5) * 0.3;
    let from_rut = abs(lat + (nb.g - 0.5) * 0.35 - 0.92) - w;
    let rut = smoothstep(0.1 + aa * 0.5, -0.06 - aa * 0.3, from_rut) * mix(0.55, 1.0, used);
    let side = select(e0, 1.9 - lat, worn) + (na.b - 0.5) * 1.6 + (nb.r - 0.5) * 0.9;
    let body = max(rut, smoothstep(0.1, 0.75, side) * (0.25 + 0.45 * used)) * k * smoothstep(-0.9, -0.2, side + 0.7);
    let crown = smoothstep(0.62, 0.3, lat + (nb.r - 0.5) * 0.5);
    // Trodden earth in green country is grey-brown, not ochre.
    let flat_a = even(q.a, 1, 0.35);
    let clay = select(flat_a, mix(flat_a, vec3(lumi(flat_a)) * vec3(1.13, 1.0, 0.85), 0.6), green);
    var c = clay * mix(land.rgb, vec3(lumi(land.rgb)), 0.5 * f32(green)) * mix(vec3(1.05, 1.03, 1.0), vec3(0.84, 0.82, 0.8), rut);
    let r = q.r;
    if (is_snow) {
      c = mix(l0.a * vec3(0.84, 0.88, 0.95), mix(q.a * 0.75, l0.a * vec3(0.66, 0.73, 0.83), 0.65), rut);
    } else {
      // Grass, or loose sand, stays between the wheels.
      c = mix(c, col, crown * select(0.6, 0.75, green));
    }
    col = mix(col, c, body);
    let lean = ax * (smoothstep(w + 0.22, w, abs(lat - 0.92)) * smoothstep(0.02, w, abs(lat - 0.92)) * sign(lat - 0.92) * -0.13);
    pert = mix(pert, vec3(q.n.x + lean.x, 0.0, q.n.y + lean.y), body);
    rg = mix(rg, r, body);
    on_road = body;
  }
  if (built && max(yd.x, yd.z) > -4.2) {
    // A base's yard (bases.rs): poured bays, precast slabs or rolled gravel,
    // and its streets. Kept plain, so what stands on it is easy to see.
    // What it is laid with and which way it faces are not to be mixed.
    let own = textureLoad(t_land, vec2<i32>(clamp(luv, vec2(0.0), vec2(0.9999)) * vec2<f32>(textureDimensions(t_land))), 3, 0);
    let old = f32(own.w > 3.5 && own.w < 4.5);
    let loose = f32(own.w > 4.5);
    let m = vec2(cos(own.y), sin(own.y));
    let px = max(max(length(gx.xz), length(gy.xz)), 0.01);
    let aa = clamp(px, 0.02, 0.6);
    let q2 = vec2(p.x * m.x - p.y * m.y, p.x * m.y + p.y * m.x);
    let cell = mix(vec2(6.0, 6.0), vec2(4.0, 6.0), old);
    let at = q2 / cell + vec2(0.0, 0.5 * old * floor(q2.x / cell.x));
    let j = abs(fract(at) - 0.5) * cell;
    let gap = max(smoothstep(cell.x * 0.5 - 0.04 - px, cell.x * 0.5 - 0.01, j.x), smoothstep(cell.y * 0.5 - 0.04 - px, cell.y * 0.5 - 0.01, j.y)) * (1.0 - loose);
    let bay = h31(vec3(floor(at), 7.0));
    // Poured against boards, so the edge is straight and only chipped; gravel
    // runs out stone by stone.
    let laid = select(5, 1, loose > 0.5);
    let q = lay(laid, p, gx.xz, gy.xz, near);
    let calm = textureSampleLevel(t_la, s_rep, vec2(0.5), laid, 12.0).rgb * g.tints[laid].rgb;
    let grit = lumi(q.a) / max(lumi(calm), 0.01);
    let chip = (nb.g - 0.5) * 0.3 + (na.b - 0.5) * 0.25;
    let ey = yd.z + mix(chip, (na.b - 0.5) * 1.7 + (nb.r - 0.5) * 1.5 + (clamp(grit, 0.4, 1.6) - 1.0) * 2.4, loose);
    let ew = yd.x + chip * mix(1.0, 0.25, smoothstep(0.2, 0.9, yd.z - yd.x));
    let soft = 0.04 + aa * 0.6 + 0.08 * loose;
    // A street that ends on a track wears away grain by grain.
    // Read between the texels where all four are laid with the same.
    let even_w = yd.w - floor(own.w + 0.002);
    let gone = clamp(select(fract(own.w + 0.002), even_w + 0.002, even_w > -0.001 && even_w < 0.41) * 2.6 - 0.02, 0.0, 1.0);
    let thin = smoothstep(0.1, 0.95, gone + (na.b - 0.5) * 1.6 * gone * (1.0 - gone));
    let kept = 1.0 - clamp(thin + (nb.r - 0.5) * 6.0 * thin * (1.0 - thin), 0.0, 1.0);
    let way = smoothstep(-soft, soft, ew) * kept;
    let all = max(smoothstep(-soft, soft, ey) * kept, way);
    // Around it the ground is trodden bare and strewn with grit.
    let near_by = max(ey, ew) - 3.0 * thin;
    let back = drift(near_by + 0.12, mix(select(1.5, 2.4, is_sand), 0.4, white), p, nb.b) * (1.0 - 0.5 * loose);
    let foot = smoothstep(-2.8, -0.1, near_by + (na.r - 0.5) * 2.2);
    let strewn = foot * smoothstep(0.75, 1.0, nb.b * 0.7 + nb.a * 0.5 + foot * 0.3);
    col = mix(col, mix(col, vec3(lumi(col)), 0.45) * vec3(0.9, 0.86, 0.79), foot * f32(!is_snow) * 0.55 * (1.0 - white));
    col = mix(col, calm * (0.6 + 0.4 * grit), strewn * f32(!is_snow) * 0.45 * (1.0 - white));
    // Slush beside it, where the snow is swept to.
    col = mix(col, col * vec3(0.6, 0.6, 0.6), white * 0.8 * smoothstep(-1.9, -0.1, near_by + (na.r - 0.5) * 0.9));
    // It stands a hand's breadth proud of the ground.
    if (is_sand) {
      col = mix(col, l0.a * land.rgb, 0.7 * smoothstep(-2.0, -0.1, near_by + (na.r - 0.5) * 1.2 + (nb.b - 0.5) * 2.6));
    }
    let ground = col;
    col = col * (1.0 - 0.42 * smoothstep(-0.3 - aa, 0.0, near_by) * (1.0 - loose) * (1.0 - back * select(0.5, 0.95, is_sand)));
    // No two bays were poured from the same mix; some have cracked.
    let mixed = mix(1.0, 0.9 + 0.17 * bay, 1.0 - loose);
    let across = (fract(at) - 0.5) * cell;
    let crack = smoothstep(0.03 + px * 0.6, 0.0, abs(across.x * (bay - 0.5) * 3.0 + across.y + (nb.r - 0.5) * 1.3 + (na.a - 0.5) * 1.6)) * step(0.74, bay) * smoothstep(0.35, 0.08, px);
    // Oil and rain, darker toward the joints.
    let stain = smoothstep(0.52, 0.78, na.a * 0.65 + nb.a * 0.35);
    let seams = max(smoothstep(cell.x * 0.5 - 0.5, cell.x * 0.5, j.x), smoothstep(cell.y * 0.5 - 0.5, cell.y * 0.5, j.y));
    var c = mix(q.a, calm, 0.45) * mix(vec3(1.04, 1.03, 1.0), vec3(0.94, 0.94, 0.91), old) * mixed;
    // Mixed from what lies there: grey on cinder, not the yellow of the fields.
    let hue = land.rgb / max(lumi(land.rgb), 0.01);
    c = c * mix(vec3(1.0), hue * 0.88, smoothstep(1.15, 1.4, hue.b / max(hue.r, 0.01)) * f32(!is_snow));
    c = c * (1.0 - (0.14 * stain + 0.08 * seams + 0.3 * crack) * (1.0 - loose));
    // The cast edge, scoured pale.
    c = c * (1.0 + 0.16 * smoothstep(0.34 + aa, 0.26, ey) * (1.0 - loose) * (1.0 - way));
    let gravel = mix(mix(lumi(tone(5)), lumi(calm), 0.4) * vec3(0.98, 0.9, 0.78), l0.a * 0.8, select(0.15, 0.6, is_sand)) * mix(1.0, clamp(grit, 0.3, 1.9), 0.8);
    // Rolled gravel: driven down to dark earth here, loose and pale there.
    c = mix(c, gravel * mix(vec3(1.05), vec3(0.84, 0.81, 0.77), smoothstep(0.4, 0.7, na.a * 0.5 + nb.g * 0.3 + (1.0 - grit) * 0.4 + 0.1)), loose);
    c = c * (1.0 - 0.38 * gap * smoothstep(0.4, 0.06, px));
    var r = q.r * mix(0.95, 1.1, loose);
    // Each nation's own ground (bases.rs, `Cover`), told apart from high up.
    let what = i32(floor(own.w + 0.05));
    let cl = lumi(c);
    switch (what) {
      case 1: {
        let b2 = q2 * vec2(2.5, 5.0);
        let bw = abs(fract(b2 + vec2(0.5 * floor(b2.y), 0.0)) - 0.5);
        let brick = h31(vec3(floor(b2 + vec2(0.5 * floor(b2.y), 0.0)), 3.0));
        let fine = smoothstep(0.09, 0.03, px);
        let course = max(smoothstep(0.44, 0.49, bw.x), smoothstep(0.4, 0.48, bw.y));
        c = cl * mix(vec3(1.34, 0.76, 0.56), vec3(1.12, 0.68, 0.53), bay) * mix(1.0, (0.82 + 0.36 * brick) * (1.0 - 0.35 * course), fine);
      }
      case 2: { c = cl * vec3(1.4, 1.42, 1.42); }
      case 3: { c = c * vec3(1.14, 1.04, 0.87); }
      case 4: { c = cl * vec3(0.84, 0.89, 0.94); }
      case 5: { c = c * vec3(1.12, 0.94, 0.76); }
      case 6: { c = cl * mix(vec3(0.42, 0.42, 0.44), vec3(0.58, 0.55, 0.53), nb.b); }
      default: {}
    }
    if (way > 0.0) {
      let qr = lay(4, p, gx.xz, gy.xz, near);
      let tar = textureSampleLevel(t_la, s_rep, vec2(0.5), 4, 12.0).rgb * g.tints[4].rgb;
      // The same asphalt as the map's own roads.
      var s = mix(qr.a, tar, 0.45) * (0.9 + 0.2 * na.g) * (1.0 - 0.12 * smoothstep(0.55, 0.15, abs(yd.x - 1.2 + (nb.g - 0.5) * 0.2))) * select(select(vec3(1.18, 1.08, 0.94), vec3(1.36, 1.12, 0.86), is_sand), vec3(1.1, 1.04, 0.96), is_snow);
      if (is_sand) {
        s = sunned(s, l0.a);
      }
      // A line along either side, worn through in places.
      let line = smoothstep(0.07 + aa * 0.5, 0.05, abs(yd.x - 0.28)) * smoothstep(0.32, 0.5, na.r * 0.5 + nb.b * 0.5) * smoothstep(0.6, 0.2, aa) * (1.0 - smoothstep(0.0, 0.5, gone));
      s = mix(s, vec3(0.62, 0.6, 0.53), line * 0.5);
      let on = clamp(way / max(all, 0.001), 0.0, 1.0);
      c = mix(c, s, on);
      r = mix(r, qr.r, on);
    }
    // Swept, but the snow, the sand or the grass comes back in from the sides.
    if (is_snow) {
      c = mix(c, l0.a * 0.94, 0.1 + 0.75 * back);
    } else {
      c = mix(c, l0.a * lumi(c) / max(lumi(l0.a), 0.01), select(0.06, 0.2, is_sand));
      // Sand, whatever lies beside it.
      c = mix(c, mix(ground, l0.a * land.rgb, select(0.0, 0.8, is_sand)), back * select(0.6, 0.95, is_sand));
    }
    col = mix(col, c, all);
    pert = mix(pert, vec3(q.n.x * 0.2, 0.0, q.n.y * 0.2), all);
    rg = mix(rg, r, all);
    on_road = max(on_road, all);
    firm = max(firm, all * (1.0 - loose));
    yard = all;
    drive = way;
  }
  var tar = rd.w >= 0.0;
  if (worn || (least < 0.0 && most >= 0.0)) {
    let y = textureGather(1, t_land, s_clamp, luv, 1);
    tar = (tar && !worn) || all(kinds >= vec4(0.0) | y < vec4(0.0));
  }
  if (built && e0 > -4.2 && tar) {
    // A trodden shoulder, and a shallow ditch where nothing is built.
    let q = lay(4, p, gx.xz, gy.xz, near);
    // Less than 1 where the road is running out: the ground closes over it
    // from the sides and grain by grain.
    let left = 1.0 - clamp(-rd.y, 0.0, 1.0);
    let thin = smoothstep(0.15, 1.0, 1.0 - left + (na.b - 0.5) * 1.6 * left * (1.0 - left));
    let there = 1.0 - clamp(thin + (nb.r - 0.5) * 7.0 * thin * (1.0 - thin), 0.0, 1.0);
    let open = (1.0 - town) * smoothstep(0.3, 0.8, wp.y) * left * (1.0 - yard);
    // Crumbled at the edge, but straight in town, where a kerb holds it.
    let e1 = e0 + ((nb.r - 0.5) * 0.4 + (na.b - 0.5) * 0.3) * (1.0 - town) * (1.0 - 0.6 * white);
    let fall = (smoothstep(-1.4, -2.1, e0) * smoothstep(-2.9, -2.3, e0) - smoothstep(-2.7, -3.2, e0) * smoothstep(-4.1, -3.5, e0)) * open * smoothstep(0.35, 0.65, na.g);
    pert += vec3(ax.x, 0.0, ax.y) * fall * select(0.15, 0.06, is_sand);
    let tar4 = textureSampleLevel(t_la, s_rep, vec2(0.5), 4, 12.0).rgb * g.tints[4].rgb;
    let grit = lumi(q.a) / max(lumi(tar4), 0.01);
    if (!is_snow) {
      // Gravel thrown off the edge, stone by stone further out.
      let reach = smoothstep(-1.7, -0.3, e1 + (na.r - 0.5) * 1.6);
      let stones = smoothstep(0.95 - reach * 0.75, 1.15 - reach * 0.6, grit * 0.55 + nb.b * 0.85);
      let bed = lumi(l0.a) * select(0.62, 0.8, is_sand);
      let shoulder = mix(vec3(lumi(land.rgb)) * bed, l0.a * land.rgb * 0.9, select(0.4, 0.75, is_sand)) * (0.55 + 0.45 * grit);
      col = mix(col, shoulder, reach * stones * (1.0 - town) * (1.0 - yard) * left * 0.75 * (1.0 - white));
      col = mix(col, col * vec3(0.6, 0.6, 0.6), white * 0.8 * left * (1.0 - yard) * smoothstep(-1.9, -0.1, e1 + (na.r - 0.5) * 0.9));
    }
    // Pavement and kerb through towns.
    if (town > 0.01) {
      let walk = smoothstep(-2.9 - aa, -2.3 + aa, e0) * town * (1.0 - drive) * select(1.0, there, worn);
      col = mix(col, sidewalk(e0, rd.y, aa, na.b, l0.a, is_sand, green), walk);
      pert = mix(pert, vec3(0.0), walk * 0.8);
      rg = mix(rg, 0.8, walk);
    }
    // The surface: aged asphalt with its grain, darker where wheels run, dark
    // where it was patched, cracked across every few metres.
    let top = smoothstep(-0.07 - aa * 0.6, 0.07 + aa * 0.6, e1) * there;
    let off = abs(lat - hw * 0.5);
    let wheel = smoothstep(0.6, 0.15, abs(off - 0.78) + (nb.g - 0.5) * 0.2);
    let sharp = smoothstep(0.3, 0.1, px);
    var c = mix(q.a, tar4, 0.45) * (0.9 + 0.2 * na.g) * (1.0 - 0.13 * wheel);
    let row = floor(rd.y / 6.4);
    let lane = select(3.0, 7.0, rd.x > 0.0);
    let pick = h31(vec3(row, lane, 11.0));
    let mid_l = (h31(vec3(row, lane, 5.0)) * 0.5 + 0.25) * 6.4;
    let half_l = 0.7 + 1.4 * h31(vec3(row, lane, 2.0));
    let from_patch = max(abs(fract(rd.y / 6.4) * 6.4 - mid_l) - half_l, abs(lat - hw * 0.52) - hw * (0.2 + 0.18 * pick));
    let patched = smoothstep(aa * 0.5 + 0.02, -aa * 0.5 - 0.02, from_patch) * step(0.72, pick) * step(1.2, hw);
    c *= 1.0 - 0.17 * patched;
    let cut = floor(rd.y / 8.0);
    let across = abs(fract(rd.y / 8.0) * 8.0 - 2.0 - 4.0 * h31(vec3(cut, 1.0, 17.0)) + (nb.b - 0.5) * 1.5 + (na.a - 0.5) * 1.2);
    let along = abs(lat - 0.45 - hw * 0.3 * na.b + (nb.a - 0.5) * 0.5) + step(na.g, 0.5) * 9.0;
    c *= 1.0 - 0.4 * smoothstep(0.05 + aa * 0.35, 0.01, min(across, along)) * sharp * (1.0 - patched);
    // Aged asphalt is a warm grey; the open sky would turn it navy.
    c = c * select(select(vec3(1.18, 1.08, 0.94), vec3(1.36, 1.12, 0.86), is_sand), vec3(1.1, 1.04, 0.96), is_snow);
    var r = mix(q.r, 0.66, 0.4) - 0.06 * wheel;
    let kind = rd.w;
    let slabs = smoothstep(1.62, 1.92, kind) * step(1.55, least);
    if (slabs > 0.0) {
      // Runway: slabs, rubber, wide paint.
      let j = fract(vec2(rd.y / 5.0, rd.x / 4.2));
      let line = max(smoothstep(0.012 + px * 0.2, 0.0, min(j.x, 1.0 - j.x)), smoothstep(0.014 + px * 0.24, 0.0, min(j.y, 1.0 - j.y)));
      c = c * mix(1.0, (1.32 + 0.06 * h31(vec3(floor(rd.y / 5.0), floor(rd.x / 4.2), 2.0))) * (1.0 - 0.18 * line) * (1.0 - 0.22 * smoothstep(2.8, 0.6, lat)), slabs);
    }
    // Paint, a little faded; none where one road turns into another.
    let wide = select(0.085, 0.22, kind > 1.6);
    let gap = select(step(fract(rd.y / 8.0), 0.42), step(fract(rd.y / 16.0), 0.6), kind > 1.6);
    let mid = smoothstep(wide + aa * 0.7, wide - aa * 0.4, lat) * gap;
    let side = smoothstep(wide * 0.85 + aa * 0.7, wide * 0.85 - aa * 0.4, abs(e0 - 0.42)) * smoothstep(0.7, 0.95, kind) * (1.0 - drive);
    let paint = max(mid, side) * smoothstep(0.1, 0.45, kind) * smoothstep(0.7, 0.25, aa) * max(slabs, step(most, 1.5))
      * (1.0 - step(1.2, most) * step(least, 0.6));
    // Bars to cross on, in towns (land.rs marks the place); not where an
    // avenue's kind only passes through that value on its way to nothing.
    let bars = step(most, 1.5) * smoothstep(1.12, 1.24, kind) * smoothstep(1.5, 1.38, kind) * smoothstep(0.3, 0.45, e0)
      * smoothstep(0.24 - aa * 0.5, 0.24 + aa * 0.5, abs(fract(rd.x / 1.05) - 0.5));
    let chipped = mix(1.0, 0.35 + 0.65 * smoothstep(0.3, 0.46, nb.g * 0.6 + na.r * 0.4), sharp);
    c = mix(c, vec3(0.62, 0.6, 0.53), max(paint * (1.0 - smoothstep(1.05, 1.2, kind) * step(kind, 1.5)), bars * 0.9) * 0.72 * chipped);
    // Snow and sand creep in from the side.
    if (is_snow) {
      c = mix(c, l0.a * vec3(0.78, 0.83, 0.9), 0.3 - 0.16 * wheel);
      c = mix(c, l0.a * 0.95, smoothstep(1.3, -0.1, e0) * 0.8);
      let bank = smoothstep(-2.4, -1.0, e0) * smoothstep(0.3, -0.7, e0) * open;
      col = mix(col, l0.a * 1.04, bank * 0.8);
      let tilt = smoothstep(-1.1, -1.7, e0) - smoothstep(-1.0, -0.4, e0);
      pert += vec3(ax.x, 0.0, ax.y) * tilt * bank * 0.22;
    } else if (is_sand) {
      c = sunned(c, l0.a);
      // Sand lies on it from either side, and thinly where no wheel sweeps
      // it off.
      let edge = max(drift(e1 + 0.12, min(hw * 0.45, 1.7) + (1.0 - left) * hw, p, nb.b) * 0.95, (0.1 + 0.14 * na.g) * (1.0 - 0.6 * wheel));
      let creep = max(edge, blown_in(rd.y, e1, hw, ax, p, nb.b) * (0.95 - 0.25 * wheel));
      c = mix(c, mix(l0.a * land.rgb, col, smoothstep(0.6, 0.0, e1)), creep);
      r = mix(r, 0.85, creep);
    } else {
      let creep = drift(e1 + 0.05, mix(0.9, 0.35, white) + (1.0 - left) * hw, p, nb.b) * (1.0 - town) * 0.85;
      c = mix(c, col, creep);
      r = mix(r, rg, creep);
    }
    col = mix(col, c * (1.0 - 0.5 * soot), top);
    // Cambered: each side leans to its own ditch.
    let lean = ax * 0.05 * smoothstep(0.0, 1.2, lat);
    pert = mix(pert, vec3(q.n.x * 0.25 + lean.x, 0.0, q.n.y * 0.25 + lean.y), top);
    rg = mix(rg, r, top);
    let hard = max(top, town * smoothstep(-2.6, -2.4, e0));
    on_road = max(on_road, hard);
    firm = max(firm, hard);
  }

  let gc = ground_cover(col, rg, wp, vec4(sp.r, max(sp.g, steep), on_road, sp.a), gx.xz, gy.xz, na.g, nb.a);
  col = gc.col;
  rg = gc.rough;
  let dg = dig_at(p);
  if (dg.w + dg.y > 0.02) {
    let d = dug(dg, Dug(col, pert, rg, 0.0, false), l0, land.rgb, firm, p, gx.xz, gy.xz, dist, na, nb);
    // The trench below (trenches.rs) shows through.
    if (d.open) {
      discard;
    }
    col = d.col;
    pert = d.pert;
    rg = d.rg;
    on_road = max(on_road, d.w);
  }
  var pool = 0.0;
  if (g.air.x + g.air.z + g.air.w > 0.0) {
    let ld = laid_down(col, pert, rg, select(tone(1) * 1.15, l0.a, is_sand) * land.rgb, wp, wn.y, max(on_road, pave) * f32(built), na, nb, smoothstep(120.0, 60.0, dist));
    col = ld.col;
    pert = ld.pert;
    rg = ld.rough;
    pool = ld.pool;
  }
  // Light kept off the ground by what stands on it.
  let ao = mix(1.0, mix(0.44, 1.0, mulch.b), inside);
  col = col * mix(vec3(0.88, 0.93, 1.04), vec3(1.0), ao) * ao * (1.0 + (nb.a - 0.5) * 0.16 * (1.0 - max(on_road, pave)));
  // Wet at the water's edge, with a line of drift where it last reached.
  let wy = over(wp.y, mulch.r);
  let tide = wy + (na.g - 0.5) * 0.22;
  let wet = smoothstep(0.5, 0.12, tide) * (1.0 - g.misc.w);
  col = col * mix(vec3(1.0), vec3(0.6, 0.6, 0.6), wet);
  let wrack = smoothstep(0.05, 0.0, abs(tide - 0.56)) * smoothstep(0.45, 0.6, nb.g) * f32(green);
  col = mix(col, vec3(0.09, 0.075, 0.05), wrack * 0.5);
  rg = mix(rg, 0.46, wet * 0.85);
  pert = mix(pert, vec3(0.0), wet * 0.6);
  if (wy < 0.04 && g.misc.w < 0.5 && dist < 230.0) {
    // Light dancing on the shallow bed.
    let t = g.eye.w;
    let ca = textureSampleLevel(t_noise, s_rep, p * 0.045 + vec2(t * 0.011, t * 0.007), 0.0).r;
    let cb = textureSampleLevel(t_noise, s_rep, p * 0.052 - vec2(t * 0.009, -t * 0.012), 0.0).g;
    col += col * pow(1.0 - abs(ca - cb), 10.0) * mix(0.45, 0.2, smoothstep(50.0, 130.0, dist)) * smoothstep(0.04, -0.5, wy) * smoothstep(-1.9, -0.7, wy);
  }
  // Wind ripples in snow and sand, close to.
  let open = (1.0 - rocky) * (1.0 - on_road) * (1.0 - pave) * smoothstep(0.3, 0.7, wy);
  let ripple = smoothstep(130.0, 45.0, dist) * open;
  if (ripple > 0.01 && !green) {
    let wd = vec2(0.872, 0.49);
    let along = dot(p, wd) + (na.g - 0.5) * 3.2 + (na.r - 0.5) * 2.0;
    let len = select(5.6, 2.9, is_snow);
    let s = sin(along * len) + 0.35 * sin(along * len * 2.0 + 0.8);
    pert += vec3(wd.x, 0.0, wd.y) * (s * 0.15 * smoothstep(0.42, 0.62, na.b) * ripple);
  }
  // Real slopes stand out; a dip of a hand's breadth is no dark streak.
  let lift = mix(0.45, 1.45, smoothstep(0.1, 0.42, length(wn.xz)));
  let wl = normalize(vec3(wn.x * lift, wn.y, wn.z * lift));
  let n = normalize(mix(wl, vec3(0.0, 1.0, 0.0), pool) + pert * 1.55 + vec3(gc.rut_bump.x, 0.0, gc.rut_bump.y) * (1.0 - pool));
  // Beyond the border the land goes grey and sinks into haze.
  let beyond = smoothstep(-1.0, 40.0, out_m);
  col = dusk(col);
  col = mix(col, vec3(lumi(col)), beyond * 0.45) * (1.0 - 0.45 * beyond);
  let lamps = point_lights(wp, n, v, col, clamp(rg, 0.08, 1.0), 0.0);
  let sh = by_lamp(sunlit(wp, wn, i.p.xy), lamps, col);
  var c = shade(col, n, v, clamp(rg, 0.08, 1.0), 0.0, 0.65, sh);
  // Sunlit ground throws its own light up onto the cliffs above it.
  c += col * tone(0) * g.sun_col.rgb * (SUN / PI * g.sun.y * 0.55 * smoothstep(0.05, 0.6, 1.0 - wn.y) * (1.0 - 0.6 * sh)) * ao;
  c += lamps;
  if (pool > 0.01) {
    // Puddles mirror the sky, and after dark the lamps beyond them.
    let fr = 0.02 + 0.98 * pow(1.0 - max(dot(n, v), 0.0), 5.0);
    var r = sky_at(reflect(-v, n), 0.1);
    // Grey as the day: clear blue water would pass for somebody's colours.
    r = mix(vec3(lumi(r)), r, 0.4) * (0.6 + 0.4 * sh);
    if (g.fine.z > 0.0) {
      let away = normalize(p - g.eye.xz);
      var lit = vec3(0.0);
      for (var k = 1; k < 4; k++) {
        lit += max(textureSampleLevel(t_drift, s_clamp, lamp_page(p + away * (f32(k) * 3.2) + n.xz * 5.0), 0.0).rgb, vec3(0.0));
      }
      r += lit / (1.0 + 0.4 * max(lit.r, max(lit.g, lit.b))) * 0.22 * max(g.fine.y, 0.75 * g.fine.z) * lamps_on(p);
    }
    c = mix(c, r, pool * clamp(0.15 + 1.6 * fr, 0.0, 0.8));
  }
  if (is_snow) {
    // Shade on snow is a pale grey-blue, or blue soldiers are lost in it.
    c = mix(c, vec3(lumi(c)) * vec3(0.93, 0.99, 1.12), 0.6 * (1.0 - sh));
  }
  if (is_snow && sh > 0.35 && open > 0.5 && dist < 140.0) {
    let cell = floor(p * 2.8);
    let glint = normalize(vec3(h31(vec3(cell, 1.1)) - 0.5, 1.6, h31(vec3(cell, 5.9)) - 0.5));
    let spark = pow(max(dot(glint, normalize(g.sun.xyz + v)), 0.0), 140.0) * step(0.84, h31(vec3(cell, 3.7)));
    c += g.sun_col.rgb * spark * 0.55 * sh * smoothstep(0.35, 0.65, lumi(col)) * smoothstep(140.0, 35.0, dist);
  }
  p_edge = stands_out(c);
  let lit = finish(c, dist, fow_at(p), wp);
  return vec4(mix(lit, border_haze(), smoothstep(6.0, 74.0, out_m + (na.r - 0.5) * 16.0)), 1.0);
}

// What the world fades to past the edge of the map.
fn border_haze() -> vec3<f32> {
  return srgb_to_hdr(g.fog.rgb * vec3(0.6, 0.62, 0.66));
}

/* ---------- water ---------- */

struct WV {
  @builtin(position) p: vec4<f32>,
  @location(0) w: vec4<f32>,
  // 1 in lakes and locks.
  @location(1) @interpolate(flat) still: f32,
};
@vertex fn vs_water(@location(0) pos: vec4<f32>) -> WV {
  var o: WV;
  o.p = g.vp * vec4(pos.xyz, 1.0);
  o.w = vec4(pos.xyz, o.p.w);
  o.still = pos.w;
  return o;
}
fn ns(uv: vec2<f32>) -> vec4<f32> {
  return textureSampleLevel(t_noise, s_rep, uv, 0.0);
}
// Long cracks in ice along `d`, one to every `gap` metres: nearly straight,
// each open for a stretch and closed again, with a pale bruise beside it.
fn fracture(p: vec2<f32>, d: vec2<f32>, gap: f32, bend: f32, wide: f32, px: f32) -> f32 {
  let t = dot(p, vec2(-d.y, d.x)) / gap + bend;
  let row = floor(t);
  let q = h31(vec3(row, gap, d.x));
  let off = abs(t - row - 0.2 - 0.6 * q) * gap;
  let run = smoothstep(0.47, 0.62, ns(vec2(dot(p, d) * 0.011 + q * 7.0, q)).g);
  let w = wide * (0.25 + 0.75 * run);
  let line = min(w / px, 1.0) * smoothstep(max(w, px) * 1.5, max(w, px) * 0.4, off);
  return run * (line + 0.2 * smoothstep(0.7, 0.0, off));
}
// Slope and height of one long wave running along `d`.
fn swell(p: vec2<f32>, d: vec2<f32>, len: f32, speed: f32, t: f32) -> vec3<f32> {
  let k = 6.2832 / len;
  let ph = dot(p, d) * k - t * speed * k;
  return vec3(d * cos(ph), sin(ph));
}
// Fires and flashes on open water. After dark they stand on the ripples in a
// broad broken glitter, and `k` is where the chop catches them.
fn sea_lights(wp: vec3<f32>, n: vec3<f32>, v: vec3<f32>, k: f32) -> vec3<f32> {
  let alb = vec3(0.04, 0.07, 0.09);
  var c = lamp_light(wp, n, v, alb, vec3(0.04), 0.14);
  let cnt = min(u32(g.light_n.x), 32u);
  let night = g.fine.y;
  let a2 = mix(0.0004, 0.022, night);
  let body = (alb + night * vec3(0.034, 0.036, 0.036) * smoothstep(0.34, 0.62, k)) / PI;
  let ndv = max(dot(n, v), 1e-3);
  var acc = vec3(0.0);
  for (var i = 0u; i < cnt; i++) {
    let to_l = g.lights[i].xyz - wp;
    let d2 = dot(to_l, to_l);
    let r2 = g.lights[i].w * g.lights[i].w;
    if (d2 >= r2) {
      continue;
    }
    let l = to_l / sqrt(max(d2, 1e-4));
    let ndl = max(dot(n, l), 0.0);
    let win = max(1.0 - d2 * d2 / (r2 * r2), 0.0);
    let h = normalize(l + v);
    let ndh = max(dot(n, h), 0.0);
    let dd = ndh * ndh * (a2 - 1.0) + 1.0;
    let fr = 0.04 + 0.96 * pow(1.0 - max(dot(v, h), 0.0), 5.0);
    let shine = fr * a2 / (PI * dd * dd) * (0.21 + 0.5 * night) / (ndl * ndv + 0.05);
    acc += g.light_col[i].rgb * (win * win / (d2 * 0.085 + 1.0) * ndl) * (body + shine);
  }
  // However many blasts there are, the water never burns out.
  let top = night * max(acc.r, max(acc.g, acc.b)) / 1.2;
  return c + acc / sqrt(1.0 + top * top);
}

@fragment fn fs_water(i: WV) -> @location(0) vec4<f32> {
  let wp = i.w.xyz;
  let p = wp.xz;
  let uv = past(p) * g.misc.y + 0.5;
  let out_m = max(abs(p.x), abs(p.y)) - g.misc.z;
  let bed = 6.0 - textureSampleLevel(t_h, s_clamp, uv, 0.0).r * 12.0;
  // The sea floor goes on falling past the border.
  let depth = bed + max(out_m, 0.0) * 0.12 * smoothstep(0.1, 2.6, bed);
  if (depth < -0.12) {
    discard;
  }
  let ice = g.misc.w;
  // Surf, swell and whitecaps belong to the open sea; lakes lie still.
  let sea = g.deep.w * (1.0 - i.still);
  let vd = normalize(g.eye.xyz - wp);
  let cl = clouds(wp);
  let fw = fow_at(p);
  let haze = smoothstep(6.0, 74.0, out_m);
  if (ice > 0.5) {
    // Frozen water: wind-polished ice, crisp fractures and drifted snow.
    let a = ns(p * 0.035).r;
    let b = ns(p * 0.09).g;
    let bend = (ns(p * 0.004 + vec2(0.31, 0.0)).b - 0.5) * 1.1;
    let jag = (b - 0.5) * 0.05;
    let px = max(length(dpdx(p)), length(dpdy(p)));
    let crack = min(fracture(p, vec2(0.94, 0.34), 17.0, bend + jag, 0.09, px)
      + fracture(p, vec2(-0.27, 0.963), 23.0, jag - bend * 0.8, 0.08, px)
      + fracture(p, vec2(0.62, -0.785), 11.0, bend * 0.7 + jag, 0.05, px) * 0.6, 1.0);
    // Wind-laid snow, thin and soft-edged, with ripples across the wind.
    let rag = ns(p * 0.31).g - 0.5;
    let drift = smoothstep(0.4, 0.86, ns(vec2(p.x * 0.018 + p.y * 0.04, p.y * 0.012 - p.x * 0.022)).r * 0.7 + a * 0.3 + rag * 0.08) * 0.8;
    let clear = mix(vec3(0.13, 0.23, 0.28), vec3(0.3, 0.42, 0.48), b * 0.7 + a * 0.3);
    let rip = ns(vec2(p.x * 0.11 + p.y * 0.05, p.y * 0.34 - p.x * 0.16));
    let bank = smoothstep(0.55, 0.0, depth);
    var ice_alb = mix(clear, vec3(0.68, 0.74, 0.79) * (0.93 + 0.12 * rip.r), drift);
    ice_alb = mix(ice_alb, vec3(0.78, 0.82, 0.87), bank);
    ice_alb = max(ice_alb + crack * vec3(0.34, 0.34, 0.33) * (1.0 - drift) * (1.0 - bank), vec3(0.05));
    let up = normalize(vec3((rip.r - 0.5) * 0.5 * drift, 1.0, (rip.g - 0.5) * 0.7 * drift));
    let sh = shadow(wp, up, i.p.xy) * cl;
    let ice_r = mix(0.16, 0.78, drift);
    let col = shade(ice_alb, up, vd, ice_r, 0.0, 0.75, sh) + point_lights(wp, up, vd, ice_alb, ice_r, 0.0);
    // The sheet thins out over the last of the bank, so that it leaves no edge on snow as high as itself.
    return vec4(mix(finish(col, i.w.w, fw, wp), border_haze(), haze), max(smoothstep(0.02, 0.3, depth), haze));
  }
  // Long low swell bent by slow noise, chop on top; both calmer inshore.
  let t = g.eye.w;
  let big = ns(p * 0.0085 + vec2(t * 0.0011, -t * 0.0008));
  let bend = (big.rg - 0.5) * 26.0;
  let deep_k = smoothstep(0.2, 2.6, depth);
  let s1 = swell(p + bend, vec2(0.872, 0.49), 13.0, 2.1, t);
  let s2 = swell(p + bend.yx * 0.8, vec2(0.35, 0.937), 8.3, 1.7, t);
  let s3 = swell(p - bend * 0.6, vec2(0.985, -0.17), 5.1, 1.4, t);
  let e = 0.012;
  let q1 = p * 0.085 + vec2(t * 0.014, t * 0.009);
  let q2 = p * 0.27 + vec2(-t * 0.03, t * 0.036);
  let c1 = ns(q1);
  let c2 = ns(q2);
  let d1 = vec2(c1.g - ns(q1 + vec2(e, 0.0)).g, c1.g - ns(q1 + vec2(0.0, e)).g);
  let d2 = vec2(c2.b - ns(q2 + vec2(e, 0.0)).b, c2.b - ns(q2 + vec2(0.0, e)).b);
  let gustk = 0.55 + 0.9 * smoothstep(0.4, 0.62, big.b);
  var slope = -(s1.xy * 0.045 + s2.xy * 0.035 + s3.xy * 0.028) * (0.25 + 0.75 * deep_k) * sea + (d1 * 2.2 + d2 * 1.5) * gustk * mix(0.55, 1.0, sea);
  if (g.air.y > 0.0 && i.w.w < 130.0) {
    slope += rings(p * 0.9) * 0.42 * smoothstep(130.0, 70.0, i.w.w);
  }
  let n = normalize(vec3(slope.x, 1.0, slope.y));
  let ndv = max(dot(n, vd), 0.0);
  let fr = 0.02 + 0.98 * pow(1.0 - ndv, 5.0);
  // Pale over the sand, the biome's own colour, then dark where it drops off.
  let sb = textureSampleLevel(t_land, s_clamp, p / (2.0 * (g.misc.z + MARGIN)) + 0.5, 1, 0.0);
  let off = smoothstep(0.45, 1.1, bed) * smoothstep(-36.0, -39.0, sb.z);
  let band = mix(depth, sb.x + max(out_m, 0.0) * 0.1, off) + (c1.r - 0.5) * 0.5;
  var col = mix(mix(g.shallow.rgb, vec3(lumi(g.shallow.rgb)) * vec3(1.05, 1.1, 0.95), 0.25) * mix(0.9, 1.35, sea), g.shallow.rgb, smoothstep(0.0, 0.9, band));
  col = mix(col, mix(g.shallow.rgb, g.deep.rgb, 0.62), smoothstep(0.7, 2.1, band));
  col = mix(col, g.deep.rgb * 0.82, smoothstep(1.7, 5.0, band));
  col = mix(col, mix(g.shallow.rgb * vec3(0.3, 0.42, 0.36), g.deep.rgb, 0.45), clamp(sb.y, 0.0, 1.0) * off * (0.42 + 0.16 * c2.g) * smoothstep(5.0, 2.6, band));
  // A pond is clear at the rim and dark with silt and weed in the middle.
  let murk = 1.0 - exp(-max(depth, 0.0) * 1.1);
  let pond = mix(g.shallow.rgb, g.deep.rgb, 0.35 + 0.5 * murk);
  col = mix(mix(pond, vec3(lumi(pond)) * vec3(1.0, 1.08, 0.72), 0.6) * mix(0.9, 0.5, murk) * (0.85 + 0.3 * c1.a), col, sea);
  // A lake above the sea is fresh: brown-green with silt, paler where it is churned.
  let fresh = (1.0 - sea) * g.deep.w;
  col = mix(col, mix(vec3(0.115, 0.15, 0.062), vec3(0.03, 0.062, 0.04), murk) * (0.8 + 0.45 * c1.a) * (0.85 + 0.35 * big.b), fresh * 0.8);
  // Brown water is the sludge of a works: black and thick, a dull skin on it
  // in patches, dried to a pale crust along the edge.
  let sludge = (1.0 - sea) * smoothstep(1.0, 1.5, g.shallow.r / max(g.shallow.g, 0.001));
  let skin = smoothstep(0.5, 0.62, c1.a * 0.6 + big.b * 0.4) * sludge;
  let crust = sludge * smoothstep(0.34, 0.1, depth + (c1.r - 0.5) * 0.5 + (c2.b - 0.5) * 0.25);
  col = mix(col, mix(g.deep.rgb * 0.35, g.deep.rgb * 0.8, skin), sludge);
  let crest = (s1.z + s2.z * 0.7 + s3.z * 0.5) / 2.2 * sea;
  col = col * (1.0 + 0.1 * crest * deep_k) * (0.93 + 0.14 * big.a) * mix(0.75, 1.0, cl);
  // Ripples show from straight above too: lit on the side facing the sun.
  col *= 1.0 + clamp(dot(slope, g.sun.xz) * mix(1.5, 1.0, sea), -0.22, 0.3);
  let r = reflect(-vd, n);
  var refl = sky_at(r, 0.12) * (0.6 + 0.4 * cl);
  var obj_refl = 0.0;
  if (g.heat_n.z > 0.5 && abs(wp.y + 1.0 - g.heat_n.z) < 0.3) {
    let base_uv = vec2(i.p.x / max(g.light_n.y, 1.0), i.p.y / max(g.light_n.z, 1.0));
    let distort = vec2(n.x * 0.05, n.z * 0.08) * smoothstep(0.0, 0.70, depth);
    let r_uv = clamp(base_uv + distort, vec2(0.003), vec2(0.997));
    let pr = textureSampleLevel(t_frame, s_clamp, r_uv, 0.0);
    // Opaque reflections replace the sky, smoke blends, fire glows on top.
    let pa = clamp(pr.a, 0.0, 1.0);
    // By day flames hardly show on the water.
    let hot = max(max(pr.r, max(pr.g, pr.b)), 1e-3);
    let pr_rgb = max(pr.rgb, vec3(0.0)) * min(mix(1.1, 8.0, g.fine.y) / hot, 1.0);
    let fire_p = clamp(hot * 0.5, 0.0, mix(0.2, 1.0, g.fine.y));
    obj_refl = max(pa, fire_p) * smoothstep(0.04, 0.52, depth);
    refl = refl * (1.0 - pa) + pr_rgb * 0.96;
  }
  // Still water is dark and clear from above; only the sea takes on the sky.
  // It mirrors more where a breath of wind has ruffled it, in long lanes.
  let lane = smoothstep(0.34, 0.7, ns(vec2(dot(p, vec2(0.872, 0.49)) * 0.012, dot(p, vec2(-0.49, 0.872)) * 0.045) + vec2(t * 0.002, 0.0)).g + (c1.r - 0.5) * 0.25);
  let sky_ref_k = clamp(fr * 1.4 + mix(0.035 + 0.06 * lane, 0.1, sea) + sludge * (0.2 - 0.14 * skin), 0.0, 0.72);
  col = mix(col, refl, mix(sky_ref_k, max(sky_ref_k, 0.6), smoothstep(0.06, 0.45, obj_refl)));
  col = mix(col, vec3(0.3, 0.26, 0.19) * (0.7 + 0.6 * c2.g) * mix(0.75, 1.0, cl), crust * 0.85);
  // Sun on the water: a broad sheen and scattered glints.
  let rs = max(dot(reflect(-g.sun.xyz, n), vd), 0.0);
  // Flecks along the wave crests, only where a small tilt of the water would
  // throw the sun at the camera, and gone before they shrink to dots.
  let hv = normalize(g.sun.xyz + vd);
  let path = exp(-dot(hv.xz, hv.xz) / (hv.y * hv.y) * 9.0);
  let fq = vec2(dot(p, vec2(-0.49, 0.872)) * 0.8, dot(p, vec2(0.872, 0.49)) * 4.2 + (c1.g - 0.5) * 6.0);
  let cell = floor(fq);
  let tw = fract(h31(vec3(cell, 4.0)) + t * 0.45);
  let fc = abs(fract(fq) - 0.5);
  let fleck = step(0.8, h31(vec3(cell, 8.0))) * smoothstep(0.5, 0.0, abs(tw - 0.5) * 2.0) * smoothstep(0.46, 0.2, fc.x) * smoothstep(0.34, 0.1, fc.y);
  let glint = fleck * path * smoothstep(0.2, 0.09, length(fwidth(p)));
  let spec = pow(rs, 60.0) * 1.1 + pow(rs, 500.0) * 6.0 + glint * smoothstep(0.5, 0.72, big.b) * 1.3 * mix(0.6, 1.0, sea) * deep_k * smoothstep(200.0, 90.0, i.w.w);
  col += g.sun_col.rgb * mix(0.42, 0.07, g.fine.y) * spec * cl;
  col += sea_lights(wp, n, vd, c1.g * 0.3 + c2.g * 0.7);
  if (max(g.fine.y, g.fine.z) > 0.0) {
    // City lights stand on the water in long soft streaks.
    let away = normalize(p - g.eye.xz);
    var city = vec3(0.0);
    for (var k = 1; k < 7; k++) {
      let s = f32(k) * f32(k) * 0.9;
      city += textureSampleLevel(t_drift, s_clamp, lamp_page(p + away * s + n.xz * (1.0 + s * 0.35)), 0.0).rgb * (1.0 - f32(k) * 0.12);
    }
    // Brighter on the side of a wave that leans toward them.
    let facing = smoothstep(-0.16, 0.2, -dot(slope, away));
    // A floodlit quay levels off instead of lying on the water like daylight.
    city = city / (1.0 + 0.4 * max(city.r, max(city.g, city.b)));
    col += city * (0.022 + 0.026 * facing) * max(g.fine.y, 0.75 * g.fine.z) * lamps_on(p + away * 6.0);
    // The moon is behind the viewer, so no path lies on the water: it only
    // picks the backs of the swell out of the dark.
    let back = dot(slope, normalize(g.sun.xz)) * 2.7 + crest * 0.24 * deep_k + (big.b - 0.5) * 0.8;
    col += vec3(0.0098, 0.0152, 0.0215) * clamp(0.75 + back, 0.15, 2.2) * (0.4 + 0.6 * cl) * g.fine.y;
  }
  // Foam: thin lines that follow the beach as they come in, then the wash.
  let lace = smoothstep(0.3, 0.68, c2.b * 0.6 + c1.g * 0.4);
  let ph = depth * 1.9 + t * 0.13 + (c1.r - 0.5) * 0.7 + (big.r - 0.5) * 2.0;
  let f = fract(ph);
  let line = smoothstep(0.0, 0.05, f) * smoothstep(0.34, 0.05, f);
  // Lines only run close in to a beach, not all over a shallow lagoon.
  var runs = line * (0.35 + 0.65 * lace) * smoothstep(1.55, 0.5, depth) * smoothstep(0.3, 0.5, big.g + 0.12) * sea;
  if (runs > 0.01) {
    let o = vec3(5.5 * g.misc.y, -5.5 * g.misc.y, 0.0);
    let up = max(
      max(textureSampleLevel(t_h, s_clamp, uv + o.xz, 0.0).r, textureSampleLevel(t_h, s_clamp, uv + o.yz, 0.0).r),
      max(textureSampleLevel(t_h, s_clamp, uv + o.zx, 0.0).r, textureSampleLevel(t_h, s_clamp, uv + o.zy, 0.0).r));
    runs *= smoothstep(0.3, -0.15, 6.0 - up * 12.0);
  }
  let swash = 0.16 + 0.1 * sin(t * 0.8 + big.r * 40.0);
  let edge = smoothstep(swash + 0.1, swash - 0.06, depth + (c2.b - 0.5) * 0.16);
  // The wash runs out thin on the sand, not up to a cut edge.
  let thin = smoothstep(-0.02, 0.16, depth);
  let foam = clamp(edge * (0.62 + 0.38 * lace) + runs * 0.3, 0.0, 1.0) * thin * (1.0 - haze) * sea;
  col = mix(col, vec3(0.84, 0.88, 0.90) * (0.6 + 0.4 * cl) * g.sun_col.rgb / max(lumi(g.sun_col.rgb), 0.01) * 0.8 * (1.0 - 0.78 * g.fine.y), foam * 0.8);
  // A pond's edge is a line, not a haze: a bright rim where the water ends.
  let brim = depth + (c2.b - 0.5) * 0.1;
  let rim = smoothstep(-0.02, 0.02, brim) * smoothstep(0.09, 0.03, brim) * (1.0 - sea) * (1.0 - haze);
  col += sky_at(vec3(0.0, 1.0, 0.0), 0.3) * rim * 0.3 * (0.5 + 0.5 * cl);
  let lake = smoothstep(-0.03, 0.01, brim) * (0.24 + 0.78 * (1.0 - exp(-max(depth, 0.0) * 1.9)));
  let al = max(mix(lake, mix(0.3, 0.96, smoothstep(0.0, 1.9, depth)) * smoothstep(-0.1, 0.1, depth), sea), foam);
  // Mist lies thin on the water, or it turns to milk.
  p_lift = 2.7;
  return vec4(mix(finish(col, i.w.w, fw, wp + vec3(0.0, 4.2, 0.0)), border_haze(), haze), max(al, haze));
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
  @location(3) tuft: u32,
) -> GrassV {
  var o: GrassV;
  let side_n = 116u;
  // Its cell, and how far an animal presses it down (lawn.rs).
  let iid = tuft & 0xffffu;
  let flat = f32(tuft >> 16u) / 255.0;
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
  let wy = h4.g * 40.0 - 6.0;
  let ao = h4.b;
  let dist_c = length(vec2(wx - g.grass_cfg.x, wz - g.grass_cfg.y));
  let ring_fade = 1.0 - smoothstep(42.0, 56.0, dist_c);
  // Keep 100% off map border, roads, cliffs, bare sand/dirt, heavy concrete, water, and building footprints (ao < 0.36)!
  let in_map = step(abs(wx), g.misc.z - 5.0) * step(abs(wz), g.misc.z - 5.0);
  let meadow = textureSampleLevel(t_noise, s_rep, vec2(wx, wz) * 0.025, 0.0).r;
  let land = textureSampleLevel(t_land, s_clamp, vec2(wx, wz) / (2.0 * (g.misc.z + MARGIN)) + 0.5, 0, 0.0);
  let base_e = textureSampleLevel(t_land, s_clamp, vec2(wx, wz) / (2.0 * (g.misc.z + MARGIN)) + 0.5, 3, 0.0);
  let road_e = max(textureSampleLevel(t_land, s_clamp, vec2(wx, wz) / (2.0 * (g.misc.z + MARGIN)) + 0.5, 1, 0.0).z, max(base_e.x, base_e.z));
  let dig = dig_at(vec2(wx, wz));
  let allow = g.grass_cfg.w
    * in_map
    * ring_fade
    * (1.0 - smoothstep(0.06, 0.20, sp.b))
    * (1.0 - smoothstep(0.18, 0.36, sp.g))
    * (1.0 - smoothstep(0.16, 0.42, sp.r))
    * (1.0 - smoothstep(0.3, 0.6, sp.a))
    * (1.0 - smoothstep(-0.8, 0.0, road_e + mix(1.3, 2.9, step(0.3, sp.a))))
    * (1.0 - smoothstep(0.1, 0.75, dig.w + dig.y * 5.0))
    * smoothstep(0.25, 0.65, over(wy, h4.r))
    * smoothstep(0.36, 0.52, ao)
    * (1.0 - 0.85 * rut_at(vec2(wx, wz), 0.0).deep)
    * smoothstep(0.12, 0.52, meadow + r3 * 0.34)
    * smoothstep(-0.4, -0.12, land.a);
  let h_scale = allow * (0.68 + r3 * 0.58) * (0.80 + 0.42 * meadow) * (1.0 - 0.8 * flat);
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
  // The turf's own colour, dark at the root, in soft patches of greener and
  // drier growth.
  let turf = textureSampleLevel(t_la, s_rep, vec2(wx, wz) * g.tints[0].w, 0, 3.0).rgb * g.tints[0].rgb;
  let dry = clamp(meadow * 1.5 - 0.45 + (r3 - 0.5) * 0.5, 0.0, 1.0);
  let hue = mix(vec3(0.94, 1.0, 0.88), vec3(1.14, 1.05, 0.9), dry);
  o.col = turf * land.rgb * hue * (0.82 + r2 * 0.36) * mix(0.5, 1.22, tip_t) * mix(0.45, 1.0, ao);
  o.tip = tip_t;
  return o;
}

@fragment fn fs_grass(i: GrassV) -> @location(0) vec4<f32> {
  if (g.heat_n.w > -1000.0 && i.w.y < g.heat_n.w) {
    discard;
  }
  let v = normalize(g.eye.xyz - i.w.xyz);
  let n = normalize(i.n);
  // Dark with rain, or its tips under snow.
  let snow = smoothstep(0.3, 0.95, g.air.z * (0.75 + 0.5 * i.tip));
  let turf = dusk(mix(i.col * (1.0 - 0.36 * g.air.x), vec3(0.62, 0.67, 0.745), snow * 0.9));
  let lamps = point_lights(i.w.xyz, n, v, turf, 0.62, 0.0);
  let sh = by_lamp(sunlit(i.w.xyz, vec3(0.0, 1.0, 0.0), i.p.xy), lamps, turf);
  var c = shade(turf, n, v, 0.62, 0.0, 0.58, sh);
  // Warm backlit subsurface translucency through sunlit grass tips!
  let back = pow(clamp(dot(v, -g.sun.xyz), 0.0, 1.0), 2.5) * 0.45 + 0.12;
  c += turf * g.sun_col.rgb * (back * i.tip * 0.6 * sh / PI);
  c += lamps;
  let fw = fow_at(i.w.xz);
  return vec4(finish(c, i.w.w, fw, i.w.xyz), 1.0);
}
