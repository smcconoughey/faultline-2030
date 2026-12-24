// Ground dug over (digs.rs paints where, into the third layer of t_land):
// metres to the middle of a slot, how high earth is thrown up, half the
// slot's width, and how worn the ground is.
fn dig_at(p: vec2<f32>) -> vec4<f32> {
  return textureSampleLevel(t_land, s_clamp, p / (2.0 * (g.misc.z + MARGIN)) + 0.5, 2, 0.0);
}

struct Dug {
  col: vec3<f32>,
  pert: vec3<f32>,
  rg: f32,
  // How much of the ground here is turned over.
  w: f32,
  open: bool,
};

fn clod(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec2<f32> {
  let a = nz(p, dx, dy, 0.37).a;
  let b = nz(p + vec2(3.7, 1.9), dx, dy, 1.3);
  return vec2(a * 0.45 + b.g * 0.55, b.r);
}

fn dug(dg: vec4<f32>, was: Dug, l0: Lay, land: vec3<f32>, hard: f32, p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, dist: f32, na: vec4<f32>, nb: vec4<f32>) -> Dug {
  var o = was;
  let is_snow = g.cover.x > 0.5 && g.cover.x < 1.5;
  let is_sand = g.cover.x > 2.5 && g.cover.x < 3.5;
  let k = clod(p, dx, dy);
  let lump = smoothstep(0.32, 0.7, k.x);
  // Paving breaks off in slabs, turf in ragged sods.
  let cell = floor(vec2(p.x * 0.8 - p.y * 0.6, p.x * 0.6 + p.y * 0.8) * 1.9);
  let slab = h31(vec3(cell, 3.0));
  let gone = dg.z - dg.x + mix((nb.b - 0.5) * 0.34 + (k.y - 0.5) * 0.2, (slab - 0.5) * 0.34, hard);
  o.open = dg.z > 0.05 && gone > 0.0;

  let q = lay(1, p, dx, dy, dist < 175.0);
  let grey = vec3(lumi(q.a));
  var earth: vec3<f32>;
  var path: vec3<f32>;
  var rough = 0.95;
  if (is_snow) {
    earth = mix(q.a, grey, 0.5) * vec3(0.5, 0.48, 0.48);
    path = mix(l0.a * vec3(0.7, 0.75, 0.83), earth * 1.5, 0.25 + 0.4 * smoothstep(0.4, 0.65, nb.g));
  } else if (is_sand) {
    earth = mix(l0.a, q.a, 0.35) * vec3(0.82, 0.76, 0.68);
    path = mix(l0.a * land, earth, 0.45) * 0.95;
  } else {
    let clay = mix(q.a, grey * vec3(1.16, 1.0, 0.83), 0.6) * mix(land, vec3(lumi(land)), 0.6);
    earth = clay * 0.72;
    path = clay * 0.98;
  }
  // Clods: pale and dry on top, dark and damp between.
  earth = earth * mix(0.58, 1.3, lump) * (0.86 + 0.28 * na.b);

  // The heap breaks up into lumps at its foot, out over the turf.
  let thrown = smoothstep(0.015, 0.075, dg.y + (k.x - 0.56) * 0.24 * smoothstep(0.0, 0.05, dg.y + dg.w * 0.03));
  // Worn round about, with tufts left standing.
  let worn = smoothstep(0.34, 0.6, dg.w + (nb.g - 0.5) * 0.55 + (na.r - 0.5) * 0.35) * (1.0 - hard * 0.65);
  let mud = mix(path * (0.8 + 0.36 * k.x), earth, 0.62 * smoothstep(0.72, 0.95, dg.w));
  o.col = mix(was.col, mud, worn);
  rough = 0.92;
  if (is_snow) {
    // Snow blows back over it, first into the hollows.
    let blown = smoothstep(0.44, 0.62, na.g * 0.5 + k.y * 0.5) * (1.0 - lump * 0.75);
    earth = mix(earth, l0.a * 0.93, blown * 0.8);
  }
  if (hard > 0.01) {
    // Rubble: broken slabs among the dirt.
    let bit = step(0.5, slab) * smoothstep(0.02, 0.09, dg.y);
    let stone = lay(5, p, dx, dy, false).a * (0.62 + 0.6 * h31(vec3(cell, 8.0)));
    earth = mix(earth, stone, bit * hard * 0.85);
    o.col = mix(o.col, mix(o.col, earth, 0.55), hard * smoothstep(0.3, 0.9, dg.w));
  }
  o.col = mix(o.col, earth, thrown);
  // The lip crumbles, dark with fresh topsoil.
  let lip = step(0.05, dg.z) * smoothstep(0.42, 0.05, dg.x - dg.z);
  o.col = mix(o.col, earth * 0.6, lip * 0.75);

  o.w = max(max(thrown, worn), lip);
  // Lumps lit one by one, close enough to tell them apart.
  let see = smoothstep(130.0, 40.0, dist);
  let rise = max(thrown, worn * 0.4);
  if (see > 0.01 && rise > 0.01) {
    let e = max(0.09, 0.7 * max(length(dx), length(dy)));
    let hx = clod(p + vec2(e, 0.0), dx, dy).x;
    let hz = clod(p + vec2(0.0, e), dx, dy).x;
    let lean = clamp(vec2(k.x - hx, k.x - hz) / e * 0.16, vec2(-0.55), vec2(0.55));
    o.pert = mix(was.pert * (1.0 - 0.6 * o.w), vec3(q.n.x + lean.x, 0.0, q.n.y + lean.y), rise * see);
  }
  o.rg = mix(was.rg, rough, o.w);
  return o;
}
