// What weather leaves lying: the wet and its puddles, water standing in the
// hollows, snow. Where it gets to is worked out, not scattered: by what the sky
// reaches, how steep a face is, what it is made of and how low it lies.

// The map seen from straight above (roofs.rs): how high the highest thing stands.
@group(0) @binding(18) var t_sky: texture_depth_2d;
const SKY_TOP: f32 = 150.0;
const SKY_DEEP: f32 = 200.0;

// 1 where nothing stands over `p`, seen `soft` metres to every side.
fn under_sky(p: vec3<f32>, soft: f32) -> f32 {
  if (g.sky.x <= 0.0) {
    return 1.0;
  }
  let uv = p.xz * g.sky.x + 0.5;
  let at = (SKY_TOP - p.y) / SKY_DEEP;
  if (LITE) {
    return textureSampleCompareLevel(t_sky, s_cmp, uv, at);
  }
  let e = soft * g.sky.x;
  return 0.25 * (textureSampleCompareLevel(t_sky, s_cmp, uv + vec2(e, 0.4 * e), at)
    + textureSampleCompareLevel(t_sky, s_cmp, uv + vec2(-0.4 * e, e), at)
    + textureSampleCompareLevel(t_sky, s_cmp, uv + vec2(-e, -0.4 * e), at)
    + textureSampleCompareLevel(t_sky, s_cmp, uv + vec2(0.4 * e, -e), at));
}
// Which way a roof falls off beside `p`: snow is round at such an edge.
fn brink(p: vec3<f32>, out: f32) -> vec2<f32> {
  if (g.sky.x <= 0.0) {
    return vec2(0.0);
  }
  let uv = p.xz * g.sky.x + 0.5;
  let at = (SKY_TOP - p.y + 0.35) / SKY_DEEP;
  let e = out * g.sky.x;
  return vec2(
    textureSampleCompareLevel(t_sky, s_cmp, uv + vec2(e, 0.0), at) - textureSampleCompareLevel(t_sky, s_cmp, uv - vec2(e, 0.0), at),
    textureSampleCompareLevel(t_sky, s_cmp, uv + vec2(0.0, e), at) - textureSampleCompareLevel(t_sky, s_cmp, uv - vec2(0.0, e), at));
}

// The hollows (basins.rs in the rules): level of the water there when they are
// empty and when they are full, how deep snow lies after a whole blizzard, and
// how far inside the water's reach this is, below zero for open water.
fn hollow_at(p: vec2<f32>) -> vec4<f32> {
  if (g.flood.w < 0.5) {
    return vec4(-100.0, -100.0, 0.22, 0.0);
  }
  return textureSampleLevel(t_land, s_clamp, p / (2.0 * (g.misc.z + MARGIN)) + 0.5, 6, 0.0);
}

// Clods, stones and tufts the ground's own heights leave out: they draw the shore.
fn clods(p: vec2<f32>) -> f32 {
  return (textureSampleLevel(t_noise, s_rep, p * 0.071 + 0.4, 0.0).g - 0.5) * 0.13 + (textureSampleLevel(t_noise, s_rep, p * 0.19, 0.0).r - 0.5) * 0.1;
}

// How far open water stands above its level at rest (`RISE` in basins.rs); `k` 0 in locks.
fn risen(k: f32) -> f32 {
  return 0.9 * g.flood.x * g.flood.w * k * (1.0 - g.misc.w);
}

// Rings where drops fall: how the water leans.
fn rings(p: vec2<f32>) -> vec2<f32> {
  var s = vec2(0.0);
  if (LITE) {
    return s;
  }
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
// Fresh snow; under the moon it glows, but the night stays night.
fn snow_white() -> vec3<f32> {
  return mix(vec3(0.66, 0.71, 0.785), vec3(0.4, 0.42, 0.44), g.fine.y);
}

// How wet a place still is: under rain all of it alike, afterwards what is high,
// sunny and paved dries first (`first` 0 to 0.7).
fn still_wet(first: f32) -> f32 {
  return mix(smoothstep(first, first + 0.3, g.air.x), g.air.x, clamp(g.air.y * 2.5, 0.0, 1.0));
}

/* ---------- on the ground ---------- */

// Small water away from the hollows: where the ground dips, drawn out down the
// slope, of any size, and drying up from the smallest.
fn puddle(p: vec2<f32>, wn: vec3<f32>) -> f32 {
  let full = smoothstep(0.2, 0.95, g.air.x);
  if (full <= 0.0) {
    return 0.0;
  }
  let down = normalize(wn.xz + vec2(0.0087, 0.0049)) * 1.1;
  // Blurred: water finds its own level, its shore has no crumbs.
  var v = textureSampleLevel(t_noise, s_rep, p * 0.043, 3.0).r;
  var dip = 0.0;
  if (!LITE) {
    v = (v + textureSampleLevel(t_noise, s_rep, (p + down) * 0.043, 3.0).r + textureSampleLevel(t_noise, s_rep, (p - down) * 0.043, 3.0).r) / 3.0;
    dip = 0.25 * (relief_h(p + vec2(3.0, 0.0)) + relief_h(p - vec2(3.0, 0.0)) + relief_h(p + vec2(0.0, 3.0)) + relief_h(p - vec2(0.0, 3.0))) - relief_h(p);
  }
  v += (textureSampleLevel(t_noise, s_rep, p * 0.0083 + 0.21, 0.0).g - 0.5) * 0.35 + clamp(dip, -0.2, 0.2) * 0.8 - max(length(wn.xz) - 0.05, 0.0) * 0.6;
  return smoothstep(0.0, 0.1, v - 0.93 + 0.24 * full);
}

struct Laid { col: vec3<f32>, pert: vec3<f32>, rough: f32, pool: f32 };
// How far water runs along the kerb or the ditch here (0 to 1), and the wheel
// lines of a road. Set by fs_terrain.
var<private> p_gutter: f32 = 0.0;
var<private> p_drive: f32 = 0.0;
// Rain standing on a road, in strips along it.
var<private> p_film: f32 = 0.0;
// A dirt track, and the rain in its wheel lines.
var<private> p_dirt: f32 = 0.0;
var<private> p_cart: f32 = 0.0;
// Where a plough leaves its bank beside the road.
var<private> p_bank: f32 = 0.0;
// `paved`: how far it is that or a road, `road` how far a road; `heap`: what the wind has piled at walls.
fn laid_down(col: vec3<f32>, pert: vec3<f32>, rough: f32, sand: vec3<f32>, wp: vec3<f32>, wn: vec3<f32>, paved: f32, road: f32, heap: f32, na: vec4<f32>, nb: vec4<f32>, near: f32) -> Laid {
  var o = Laid(col, pert, rough, 0.0);
  let hard = paved * (1.0 - p_dirt);
  let p = wp.xz;
  if (g.air.w > 0.0 && hard > 0.01) {
    // Sand in long tongues down the wind, thinner where wheels have run.
    let at = vec2(dot(p, WIND) * 0.017, dot(p, vec2(-WIND.y, WIND.x)) * 0.075);
    let row = textureSampleLevel(t_noise, s_rep, at, 0.0).g + (nb.b - 0.5) * 0.16 - 0.12 * p_rut;
    let k = smoothstep(0.0, 0.13, row - mix(0.78, 0.44, g.air.w)) * hard * 0.9;
    o.col = mix(o.col, sand * (0.94 + 0.12 * nb.g), k);
    o.rough = mix(o.rough, 0.92, k);
    o.pert = mix(o.pert, vec3(0.0), k * 0.7);
  }
  if (g.air.x + g.air.z <= 0.0) {
    return o;
  }
  let sky = under_sky(wp + vec3(0.0, 0.5, 0.0), 0.7);
  let low = hollow_at(p);
  if (g.air.z > 0.0) {
    // Metres of snow: less on a slope, more behind a rise and against a wall,
    // little under a roof, pressed down by tracks and swept off roads.
    let holds = smoothstep(0.5, 0.86, wn.y + 0.12 * g.air.z);
    var deep = g.air.z * low.z * holds * mix(0.12, 1.0, sky);
    // The wind lays it in long tongues, takes it off between them and drops it
    // behind whatever stands in its way.
    let tongue = textureSampleLevel(t_noise, s_rep, vec2(dot(p, WIND) * 0.011, dot(p, vec2(-WIND.y, WIND.x)) * 0.043), 0.0).g;
    var lee = 0.0;
    if (g.sky.x > 0.0) {
      let up = wp - vec3(WIND.x, 0.0, WIND.y) * 2.3 + vec3(0.0, 1.3, 0.0);
      lee = 1.0 - textureSampleCompareLevel(t_sky, s_cmp, up.xz * g.sky.x + 0.5, (SKY_TOP - up.y) / SKY_DEEP);
    }
    deep *= smoothstep(0.22, 0.72, tongue) * 1.25 + 0.3 + 1.1 * lee * sky + 1.6 * heap;
    // Roads are driven on: packed and thin, bare in the wheel lines, a bank
    // where the plough has thrown it. Crews clear half of a yard.
    let yard = max(hard - road, 0.0);
    deep *= 1.0 - 0.74 * road - 0.72 * yard * smoothstep(0.46, 0.56, nb.g * 0.25 + tongue * 0.3 + na.r * 0.45);
    deep += g.air.z * 0.12 * p_bank * (0.6 + 0.8 * nb.g);
    deep -= 0.11 * p_rut + 0.075 * p_drive + 0.018 * hard;
    // Grass and stones stand out of it until it is deep enough.
    let stubble = mix(0.01 + 0.1 * nb.g + 0.05 * na.g, 0.01 + 0.03 * nb.g, hard);
    let k = smoothstep(0.0, 0.045, deep - stubble);
    let crust = snow_white() * (0.97 + 0.06 * na.b);
    // Thin snow lets the ground through and is trodden to slush.
    o.col = mix(o.col, mix(crust * mix(vec3(0.72, 0.74, 0.78), vec3(1.0), smoothstep(0.02, 0.1, deep)), o.col, 0.35 * p_rut), k * 0.96);
    o.rough = mix(o.rough, 0.7, k);
    // It smooths what it covers, and lies in low waves across the wind.
    let along = dot(p, WIND) + (na.g - 0.5) * 6.0;
    let wave = (sin(along * 1.9) + 0.4 * sin(along * 4.3 + 1.0)) * 0.035 * near;
    o.pert = mix(o.pert, o.pert * 0.2 + vec3(WIND.x, 0.0, WIND.y) * wave, k);
    p_gutter *= 1.0 - k;
  }
  if (g.air.x > 0.0) {
    let sunny = max(dot(wn, g.sun.xyz), 0.0) * smoothstep(0.0, 0.5, lumi(g.sun_col.rgb));
    let level = mix(low.x, low.y, g.flood.x);
    let within = smoothstep(0.05, 0.5, abs(low.w));
    // A step of ground beside the water is dark with it, and all below.
    var brim = 0.0;
    var under = 0.0;
    if (level > -50.0 && wp.y - level < 0.5) {
      let up = wp.y + clods(p) - level;
      brim = smoothstep(0.45, 0.2, up / max(length(wn.xz) / max(wn.y, 0.2), 0.08)) * within;
      under = smoothstep(0.01, -0.01, up) * within;
    }
    var w = max(still_wet(0.12 + 0.28 * hard + 0.22 * sunny) * mix(0.2, 1.0, sky), brim);
    // Turned to mud where the water has been.
    let left = g.flood.z * smoothstep(0.03, -0.08, wp.y - mix(low.x, low.y, g.flood.y)) * step(-50.0, low.x) * within;
    // Paving goes dark and glossy, earth and sand dark and dull.
    o.col *= mix(vec3(1.0), mix(vec3(0.7, 0.675, 0.64), vec3(0.58, 0.59, 0.61), hard), w);
    o.rough = mix(o.rough, mix(0.5, 0.26, hard), w);
    let mud = earthy(tone(1)) * lumi(tone(1)) * 0.5 * (0.85 + 0.3 * nb.g);
    // Silt and twigs lie in a line where it stood highest.
    let high = wp.y - mix(low.x, low.y, g.flood.y) + (nb.g - 0.5) * 0.1;
    // On level ground there is no line, only a whole yard as high as the water.
    let rim = g.flood.z * within * step(-50.0, low.x) * (1.0 - hard) * smoothstep(0.03, 0.09, length(wn.xz)) * smoothstep(0.06, 0.015, abs(high)) * smoothstep(0.35, 0.6, na.r * 0.5 + nb.b * 0.5);
    let twig = step(0.8, h31(vec3(floor(vec2(p.x * 0.8 - p.y * 0.6, (p.x * 0.6 + p.y * 0.8) * 3.0) * 2.2), 4.0)));
    o.col = mix(o.col, mud, max(left, 0.8 * brim * (1.0 - hard)) * 0.8);
    o.rough = mix(o.rough, 0.42, left);
    o.col = mix(o.col, mud * select(2.6, 0.45, twig > 0.5), rim * 0.75);
    o.pert *= 1.0 - 0.3 * w;
    // Water stands in tracks and along the kerb, and as a film on paving.
    // A track in soft ground is mud, with water only here and there in it.
    let print = smoothstep(0.1, 0.6, p_rut) * (1.0 - hard);
    o.col = mix(o.col, min(mud * 0.9, o.col * 0.8), 0.6 * print * w);
    let rut = max(0.7 * print * (1.0 - p_busy) * smoothstep(0.54, 0.68, na.r * 0.75 + nb.g * 0.25), p_cart) * smoothstep(0.35, 0.8, g.air.x);
    let film = smoothstep(0.35, 0.9, g.air.x) * (0.2 * hard + 0.3 * p_film) + p_gutter * smoothstep(0.25, 0.7, g.air.x) * 0.8;
    let lies = max(puddle(p, wn) * (1.0 - 0.45 * road), 0.0) * (1.0 - max(hard - road, 0.0));
    // None of its own below the water.
    o.pool = (1.0 - max(under, brim * (1.0 - hard))) * max(max(rut, lies), film * clamp(g.air.y * 1.5 + 0.35, 0.0, 1.0)) * smoothstep(0.93, 0.985, wn.y) * sky * w;
    // Its rim is mud, and one looks down on a dark bed.
    o.col = mix(o.col, min(mud, o.col), 0.75 * smoothstep(0.0, 0.5, max(lies, rut)) * (1.0 - hard));
    // On a slope it runs: thin threads down the fall line.
    let fall = length(wn.xz);
    if (hard > 0.3 && g.air.y > 0.1 && fall > 0.02 && near > 0.0) {
      let d = wn.xz / fall;
      let q = vec2(dot(p, vec2(-d.y, d.x)) * 0.9, dot(p, d) * 0.07 - g.eye.w * (0.12 + fall * 0.5));
      let run = smoothstep(0.52, 0.7, textureSampleLevel(t_noise, s_rep, q, 0.0).g) * g.air.y * hard * near * smoothstep(0.05, 0.12, fall);
      o.pool = max(o.pool, run * 0.25 * w);
      o.pert += vec3(-d.y, 0.0, d.x) * (run * 0.05);
    }
    if (o.pool > 0.004) {
      o.col *= 1.0 - 0.45 * smoothstep(0.25, 0.9, o.pool);
      o.rough = mix(o.rough, 0.08, o.pool);
      var lean = vec2(0.0);
      if (near > 0.0 && g.air.y > 0.0) {
        lean = rings(p) * 0.5 * near;
      }
      o.pert = mix(o.pert, vec3(lean.x, 0.0, lean.y), min(o.pool * 1.6, 1.0));
    }
  }
  return o;
}

/* ---------- on whatever stands there ---------- */

// How much water a surface drinks, by its number: plain, cloth, leaves; steel,
// brick, concrete, corrugated iron, tiles, wood, plaster, tarmac, canvas, adobe,
// sandbags, thatch; satin paint, carbon, lacquer, solar cells, cladding,
// louvres, rubber, matt paint; marks, stone, rusted sheet.
var<private> THIRST: array<f32, 26> = array<f32, 26>(0.3, 0.95, 0.3, 0.08, 0.9, 0.78, 0.1, 0.6, 0.85, 0.75, 0.8, 1.0, 0.95, 1.0, 0.95,
  0.04, 0.04, 0.0, 0.0, 0.08, 0.1, 0.35, 0.2, 0.2, 0.7, 0.5);

// How much of a surface has water standing or running on it.
var<private> p_wet: f32 = 0.0;
struct Lain { col: vec3<f32>, rough: f32, metal: f32, n: vec3<f32> };
// `geo`: the face itself without its bumps; `curve` how tightly it is bent, 1/m;
// `shed`: how far driving, rotors or people have cleared it of snow.
fn lain(i: MV, was: Lain, geo: vec3<f32>, curve: f32, dirt: vec4<f32>, onp: vec2<f32>, panel: vec2<f32>, own: f32, px: f32, soil: vec3<f32>, over: f32, shed: f32) -> Lain {
  var o = was;
  let p = i.w.xyz;
  let unit = i.tint.w < 0.5;
  let team = clamp(i.mat.x, 0.0, 1.0);
  let wall = 1.0 - smoothstep(0.3, 0.65, abs(geo.y));
  let below = smoothstep(-0.45, -0.1, geo.y);
  let side = normalize(cross(vec3(0.0, 1.0, 0.0), i.on) + vec3(1e-4, 0.0, 0.0));
  // Along the face and up it.
  let q = vec2(dot(i.obj, side), i.obj.y);
  // From its top edge down, if it is known.
  let down = select(select(1.4, 0.45, unit), onp.y, panel.y > 0.0);
  var sky = 1.0;
  if (below > 0.0) {
    // Rain comes in at a slant: a wall is dry only well under a roof.
    sky = under_sky(p + geo * mix(0.3, 1.3, wall) + vec3(0.0, 0.35, 0.0), mix(0.25, 0.5, wall)) * below;
  } else {
    sky = 0.0;
  }
  if (g.air.w > 0.0) {
    let dusted = smoothstep(0.55, 0.9, geo.y) * g.air.w * sky * (0.3 + 0.35 * dirt.g) * select(0.8, 0.3, unit) * (1.0 - 0.9 * team);
    o.col = mix(o.col, g.env_gnd.rgb * 1.08, dusted);
    o.rough = mix(o.rough, 0.92, dusted);
  }
  if (g.air.x > 0.0) {
    var thirst = THIRST[min(i.kind, 25u)];
    if (i.kind == 0u) {
      thirst = 0.6 * smoothstep(0.3, 0.9, o.rough) * (1.0 - o.metal);
    }
    let sunny = max(dot(geo, g.sun.xyz), 0.0) * smoothstep(0.0, 0.5, lumi(g.sun_col.rgb));
    var w = still_wet(clamp(0.05 + 0.25 * sunny + 0.2 * smoothstep(1.0, 9.0, min(over, 9.0)) + 0.2 * (1.0 - thirst), 0.0, 0.7));
    var threads = 0.5;
    if (!LITE && wall > 0.0) {
      threads = vn3(vec3(q.x * 2.6, q.y * 0.2, own * 40.0)) * 0.6 + vn3(vec3(q.x * 9.0, q.y * 0.45, 7.0)) * 0.4;
    }
    if (wall > 0.0) {
      // It runs down from the top edge in streaks, first on the side the rain
      // comes from, and splashes up from the ground.
      let gets = 10.0 * g.air.x * g.air.x * (0.75 + 0.55 * dot(geo.xz, -WIND));
      let run = smoothstep(-0.3, 0.5, gets * (0.25 + 1.5 * threads) - down + 0.8 * dirt.r);
      let splash = smoothstep(0.7, 0.1, over + 0.5 * (threads - 0.5));
      w *= mix(1.0, max(max(run, splash), 0.7 * smoothstep(0.7, 1.0, g.air.x)), wall);
    }
    w *= sky;
    let drinks = thirst * (1.0 - 0.75 * team);
    o.col *= mix(vec3(1.0), mix(vec3(0.96), vec3(0.6, 0.585, 0.565), drinks), w);
    o.col = max(mix(vec3(lumi(o.col)), o.col, 1.0 + 0.18 * w), vec3(0.0));
    o.rough = mix(o.rough, min(o.rough, mix(0.17, 0.6, thirst)), w * 0.92);
    // On what is level it stands where the stains say it always does.
    let film = w * smoothstep(0.93, 0.99, geo.y) * step(thirst, 0.93) * smoothstep(0.35, 0.8, g.air.x) * mix(0.22, 0.7, smoothstep(0.15, 0.85, dirt.g));
    if (film > 0.0) {
      o.rough = mix(o.rough, 0.07, film);
      var lean = vec2(0.0);
      if (g.air.y > 0.0 && px < 0.09) {
        lean = rings(p.xz * 1.5) * 0.3 * smoothstep(0.09, 0.04, px);
      }
      o.n = normalize(mix(o.n, vec3(lean.x, 1.0, lean.y), film * 0.9));
      o.col *= 1.0 - 0.18 * film;
      o.metal *= 1.0 - 0.5 * film;
    }
    p_wet = max(film, 0.55 * w * (1.0 - 0.7 * thirst)) * (1.0 - 0.5 * team);
    if (wall > 0.2 && thirst < 0.9 && px < 0.035 && w > 0.05) {
      // Threads of water on their way down.
      let r = vn3(vec3(q.x * 13.0, q.y * 0.9 + g.eye.w * 1.7 * step(0.05, g.air.y), own * 9.0 + 3.0)) - 0.62;
      let k = smoothstep(0.0, 0.14, r) * w * wall * smoothstep(0.035, 0.015, px) * clamp(g.air.y + 0.3, 0.0, 1.0);
      o.rough = mix(o.rough, 0.06, k);
      o.n = normalize(o.n + (normalize(i.tx) * side.x + normalize(i.tz.xyz) * side.z) * ((r - 0.12) * 2.4 * k));
    }
    if (thirst < 0.3 && px < 0.011) {
      // Beads on paint and glass.
      let f = select(vec2(q.x, q.y), i.obj.xz, abs(i.on.y) > 0.6) * 38.0;
      let cell = floor(f);
      let r1 = h31(vec3(cell, 3.0));
      let to = fract(f) - 0.5 - (vec2(r1, h31(vec3(cell, 8.0))) - 0.5) * 0.4;
      let big = 0.16 + 0.2 * fract(r1 * 7.0);
      let k = smoothstep(big, big * 0.6, length(to)) * step(0.35, fract(r1 * 13.0)) * w * (1.0 - film) * smoothstep(0.011, 0.005, px);
      o.rough = mix(o.rough, 0.05, k);
      o.n = normalize(o.n + (normalize(i.tx) * to.x + vec3(0.0, to.y, 0.0)) * (1.6 * k));
    }
    if (unit && i.obj.y < 1.5 && over < 2.0 && !LITE) {
      // Mud thrown up over wheels, tracks and flanks.
      let rag = fb3(vec3(i.obj.x * 2.2, i.obj.y * 1.3, i.obj.z * 2.2) + own * 31.0);
      let splash = smoothstep(1.25, 0.2, i.obj.y + (rag - 0.5) * 1.5) * (1.0 - smoothstep(0.55, 0.9, geo.y)) * smoothstep(0.2, 0.7, g.air.x) * (1.0 - 0.7 * team);
      o.col = mix(o.col, soil * 0.42, splash * 0.72);
      o.rough = mix(o.rough, 0.5, splash);
      o.metal *= 1.0 - splash;
    }
  }
  if (g.air.z > 0.0 && i.kind != 20u) {
    // Tight curves (barrels, rails, cables) hold none of it, nor does anything
    // warm. The deeper it gets, the steeper it holds.
    let steep = 0.2 * g.air.z;
    let holds = smoothstep(0.6 - steep, 0.84 - steep, geo.y) * smoothstep(9.0, 3.0, curve);
    var deep = g.air.z * sky * holds * (1.0 - 0.9 * shed) * select(1.0, 0.85, unit) * (1.0 - 0.55 * team);
    if (!unit) {
      // Blown thin in places, and melting where there is a stove under it.
      deep *= (0.45 + 1.1 * vn3(vec3(p.x * 0.34, 3.0, p.z * 0.34))) * select(1.0, 0.6, fract(own * 7.3) < 0.35);
    }
    var n = vec3(0.0, 1.0, 0.0);
    if (!unit && holds > 0.0) {
      // Rounded where the roof ends.
      let to = brink(p, 0.28);
      n = normalize(vec3(to.x * 0.7, 1.0, to.y * 0.7));
    }
    // It gathers first where water would.
    let k = smoothstep(0.05, 0.3, deep - 0.12 * (1.0 - smoothstep(0.1, 0.5, dirt.g)));
    // On top of a wall one sees how thick it lies.
    var lip = 0.0;
    if (!unit && wall > 0.5 && panel.y > 0.0 && onp.y < 0.34) {
      let thick = g.air.z * (0.12 + 0.13 * vn3(vec3(q.x * 1.3, 4.0, own * 20.0))) - max(px - 0.03, 0.0);
      lip = smoothstep(thick, thick - 0.03 - px, onp.y) * under_sky(p - geo * 0.3 + vec3(0.0, onp.y + 0.25, 0.0), 0.1);
      lip *= smoothstep(0.02, 0.06, thick);
    }
    let lies = max(k, lip);
    o.col = mix(o.col, snow_white(), lies * select(0.97, 0.88, unit));
    o.rough = mix(o.rough, 0.72, lies);
    o.metal *= 1.0 - lies;
    o.n = normalize(mix(o.n, mix(normalize(geo + n * 0.8), normalize(geo + vec3(0.0, 0.8, 0.0)), lip), lies * 0.92));
  }
  if (g.flood.z > 0.0 && !unit && over < 3.0) {
    // The line the water left on a wall.
    let low = hollow_at(p.xz + geo.xz * 0.6);
    let top = mix(low.x, low.y, g.flood.y) + 0.05 * (vn3(vec3(q.x * 2.0, 1.0, own * 9.0)) - 0.5);
    let k = smoothstep(0.02, -0.03, p.y - top) * step(-50.0, low.x) * g.flood.z * (1.0 - 0.6 * team);
    o.col = mix(o.col, soil * 0.55, k * (0.55 + 0.35 * smoothstep(-0.18, 0.0, p.y - top)));
    o.rough = mix(o.rough, 0.6, k);
  }
  return o;
}

/* ---------- water in the hollows ---------- */

struct FV { @builtin(position) p: vec4<f32>, @location(0) w: vec4<f32>, @location(1) inner: f32 };
// Corners of the sheet: x, level when empty, z, level when full; and how far
// inside the water's reach it is, 0 at the end of that.
@vertex fn vs_flood(@location(0) at: vec4<f32>, @location(1) inner: f32) -> FV {
  var o: FV;
  let wp = vec3(at.x, mix(at.y, at.w, g.flood.x), at.z);
  // A hand higher than it is, so that the shore is drawn by the ground's own
  // heights below and not cut along its triangles.
  o.p = g.vp * vec4(wp + vec3(0.0, 0.1, 0.0), 1.0);
  o.w = vec4(wp, o.p.w);
  o.inner = inner;
  return o;
}
@fragment fn fs_flood(i: FV) -> @location(0) vec4<f32> {
  let wp = i.w.xyz;
  let p = wp.xz;
  // Stones and tufts stand out of the last of it, wheel ruts fill first and
  // lead away from it.
  let s1 = textureSampleLevel(t_noise, s_rep, p * 0.19, 0.0);
  let s2 = textureSampleLevel(t_noise, s_rep, p * 0.071 + 0.4, 0.0);
  let px = max(length(dpdx(p)), length(dpdy(p)));
  // A base's yard has drains.
  let yd = textureSampleLevel(t_land, s_clamp, p / (2.0 * (g.misc.z + MARGIN)) + 0.5, 3, 0.0);
  let base = smoothstep(-0.6, 0.6, max(yd.x, yd.z));
  let depth = wp.y - relief_h(p) - clods(p) + 0.12 * rut_at(p, px).deep * (1.0 - base) - 0.1 * base;
  // How steep the shore is. On level ground there is none to draw.
  let bank = smoothstep(0.02, 0.07, length(vec2(dpdx(depth), dpdy(depth))) / max(px, 1e-4));
  // Metres from the shore.
  let off = depth / max(length(vec2(dpdx(depth), dpdy(depth))) / max(px, 1e-4), 0.03);
  if (depth < 0.0 || i.inner <= 0.0) {
    discard;
  }
  let v = normalize(g.eye.xyz - wp);
  let t = g.eye.w;
  // Rain makes it shiver and no more; from high up it lies smooth.
  let blow = 0.5 + 0.5 * g.air.y;
  let close = smoothstep(0.07, 0.015, px);
  let q1 = p * 0.31 - WIND * t * 0.03;
  let q2 = p * 0.97 - WIND * t * 0.07 + vec2(0.3, 0.7);
  let c1 = ns(q1);
  let c2 = ns(q2);
  let e = 0.014;
  let d1 = vec2(c1.g - ns(q1 + vec2(e, 0.0)).g, c1.g - ns(q1 + vec2(0.0, e)).g);
  let d2 = vec2(c2.b - ns(q2 + vec2(e, 0.0)).b, c2.b - ns(q2 + vec2(0.0, e)).b);
  var slope = (d1 * 0.3 * smoothstep(0.16, 0.03, px) + d2 * 0.35 * close) * blow;
  var ring = vec2(0.0);
  if (g.air.y > 0.0) {
    ring = rings(p) * smoothstep(0.1, 0.03, px);
    slope += ring * 0.22;
  }
  let n = normalize(vec3(slope.x, 1.0, slope.y));
  let cl = sunlit(wp, vec3(0.0, 1.0, 0.0), i.p.xy);
  // Muddy, and dark where it is too deep to cross.
  let soil = earthy(tone(1)) * lumi(tone(1));
  var silt = mix(soil * vec3(0.32, 0.335, 0.27), soil * vec3(0.108, 0.125, 0.1), smoothstep(0.1, 0.85, depth)) * (0.86 + 0.28 * s2.a);
  // A broken thread of froth and chaff along the shore and round what stands in it.
  var line = smoothstep(0.0, 0.03, off) * smoothstep(0.2 + px, 0.08 + px * 0.5, off) * smoothstep(0.42, 0.55, s2.a * 0.6 + s1.b * 0.4);
  if (g.sky.x > 0.0) {
    let round = 1.0 - under_sky(wp + vec3(0.0, 0.3, 0.0), 0.2);
    line = max(line, smoothstep(0.1, 0.4, round) * smoothstep(0.7, 0.4, round) * smoothstep(0.4, 0.6, c2.g) * 0.6);
  }
  let bit = h31(vec3(floor(p * 5.0), 6.0));
  let chaff = step(0.93, bit) * smoothstep(0.42, 0.2, length(fract(p * 5.0) - 0.5)) * smoothstep(0.7, 0.2, off) * close;
  line *= bank;
  silt = mix(silt, soil * 1.2 + 0.04, line * 0.75);
  silt = mix(silt, soil * select(0.3, 1.2, fract(bit * 57.0) > 0.5), chaff * 0.7);
  let froth = max(line * 0.6, chaff);
  let sun = max(dot(n, g.sun.xyz), 0.0) * cl;
  var c = dusk(silt) * (g.sun_col.rgb * (sun * 0.9) + mix(g.hemi_gnd.rgb, g.hemi_sky.rgb, 0.8)) / PI;
  c += point_lights(wp, n, v, silt, 0.3, 0.0);
  // The sky in it, grey, or it would pass for a side's blue.
  let fr = 0.02 + 0.98 * pow(1.0 - max(dot(n, v), 0.0), 5.0);
  let back = reflect(-v, n);
  var r = sky_at(back, 0.08);
  r = (mix(vec3(lumi(r)), r, mix(0.35, 0.75, max(g.fine.y, g.air.y))) + g.hemi_sky.rgb * 0.05 * g.fine.y) * (0.7 + 0.3 * cl);
  // Waves lean to and from the light.
  let lean = clamp(dot(slope, normalize(g.sun.xz + 1e-4)) * 2.0, -0.22, 0.3);
  r *= 1.0 + lean;
  let rs = max(dot(reflect(-g.sun.xyz, n), v), 0.0);
  // The sky lies in it in patches drawn out by the wind; between them one looks
  // down into the dark, more so where it is deep.
  let sheen = textureSampleLevel(t_noise, s_rep, vec2(dot(p, WIND) * 0.012 - t * 0.0006, dot(p, vec2(-WIND.y, WIND.x)) * 0.027), 0.0).g * 0.72
    + textureSampleLevel(t_noise, s_rep, vec2(dot(p, WIND) * 0.05 - t * 0.001, dot(p, vec2(-WIND.y, WIND.x)) * 0.1), 0.0).r * 0.28;
  let lane = smoothstep(-0.03, 0.06, sheen - mix(0.4, 0.53, smoothstep(0.3, 1.0, depth)));
  let mirror = clamp(mix(0.1, 0.24, lane) + 1.2 * fr, 0.0, 0.85) * smoothstep(0.0, 0.02, depth) * (1.0 - froth);
  let thick = max(0.22 + 0.78 * (1.0 - exp(-depth * 4.5)), froth * 0.7);
  c = mix(c, r, mirror / max(1.0 - (1.0 - mirror) * (1.0 - thick), 0.05));
  // Rings where drops fall, a bright side and a dark one.
  c += r * clamp(dot(ring, vec2(0.6, 0.8)), -0.25, 0.5) * 0.16 * thick;
  // A weak lane under the moon.
  c += g.sun_col.rgb * (0.012 * pow(rs, 9.0) * (0.6 + 0.8 * lane)) * g.fine.y * (1.0 + 1.6 * lean);
  if (g.fine.z > 0.0) {
    // Lamps and lit windows stand in it in long streaks.
    let away = normalize(p - g.eye.xz);
    var lit = vec3(0.0);
    for (var k = 1; k < select(6, 3, LITE); k++) {
      let s = f32(k) * f32(k) * 0.8;
      lit += max(textureSampleLevel(t_drift, s_clamp, lamp_page(p + away * s + n.xz * (2.0 + s)), 0.0).rgb, vec3(0.0)) * (1.0 - f32(k) * 0.12);
    }
    c += lit / (1.0 + 0.4 * max(lit.r, max(lit.g, lit.b))) * 0.09 * (1.0 + lean) * (1.0 - froth) * max(g.fine.y, 0.75 * g.fine.z) * lamps_on(p);
  }
  // The sun glints in it once the rain is over.
  c += g.sun_col.rgb * (1.0 - g.air.y) * mix(0.12, 0.05, g.fine.y) * (pow(rs, 80.0) + pow(rs, 500.0) * 2.0) * cl;
  // Clear and thin at the edge, no bottom to be seen where it is deep.
  let al = smoothstep(0.0, mix(0.11, 0.012, bank) + px * 0.05, depth) * (1.0 - (1.0 - thick) * (1.0 - mirror)) * smoothstep(0.0, 0.45, i.inner + (s1.g - 0.5) * 0.3);
  p_lift = 1.0;
  return vec4(finish(min(c, vec3(24.0)), i.w.w, fow_at(p), wp), al);
}
