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
  let a = nz(p, dx, dy, 0.21).a;
  let b = nz(p + vec2(3.7, 1.9), dx, dy, 0.62);
  return vec2(a * 0.5 + b.g * 0.5, b.r);
}

// Broken slabs scattered on a grid, `often` of its places taken: whether one
// lies here, how light it is, and whether one's shadow falls here.
fn shard(p: vec2<f32>, per: f32, often: f32) -> vec3<f32> {
  let c = floor(p * per);
  let r = vec4(h31(vec3(c, 1.0)), h31(vec3(c, 2.0)), h31(vec3(c, 5.0)), h31(vec3(c, 9.0)));
  let q = fract(p * per) - 0.5 - (r.xy - 0.5) * 0.24;
  let m = vec2(cos(r.z * 6.3), sin(r.z * 6.3));
  let size = vec2(0.2 + 0.13 * r.w, 0.13 + 0.13 * r.x);
  let at = vec2(q.x * m.x - q.y * m.y, q.x * m.y + q.y * m.x);
  let s = q + g.sun.xz * 0.09;
  let st = vec2(s.x * m.x - s.y * m.y, s.x * m.y + s.y * m.x);
  // One corner knocked off.
  let d = max(max(abs(at.x) - size.x, abs(at.y) - size.y), (at.x + at.y) * 0.707 - size.y * 1.05);
  let ds = max(abs(st.x) - size.x, abs(st.y) - size.y);
  let on = step(r.y, often);
  return vec3(smoothstep(0.012, -0.012, d) * on, 0.62 + 0.55 * r.w - 0.25 * smoothstep(-0.05, 0.0, d), smoothstep(0.03, -0.03, ds) * on);
}

fn dug(dg: vec4<f32>, was: Dug, l0: Lay, land: vec3<f32>, hard: f32, p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, dist: f32, na: vec4<f32>, nb: vec4<f32>) -> Dug {
  var o = was;
  let is_snow = g.cover.x > 0.5 && g.cover.x < 1.5;
  let is_sand = g.cover.x > 2.5 && g.cover.x < 3.5;
  let k = clod(p, dx, dy);
  let lump = smoothstep(0.32, 0.7, k.x);
  // Paving breaks off in slabs, turf in ragged sods.
  let cell = floor(vec2(p.x * 0.8 - p.y * 0.6, p.x * 0.6 + p.y * 0.8) * 1.9);
  let gone = dg.z - dg.x + mix((nb.b - 0.5) * 0.34 + (k.y - 0.5) * 0.2, (h31(vec3(cell, 3.0)) - 0.5) * 0.34, hard);
  o.open = dg.z > 0.05 && gone > 0.0;

  let q = lay(1, p, dx, dy, dist < 175.0);
  let grey = vec3(lumi(q.a));
  var earth: vec3<f32>;
  var path: vec3<f32>;
  var rough = 0.95;
  if (is_snow) {
    earth = mix(q.a, grey, 0.5) * vec3(0.5, 0.48, 0.48);
    // Trodden snow, grey, the ground coming through where most have walked.
    path = mix(l0.a * vec3(0.66, 0.7, 0.77), earth * 1.4, 0.12 + 0.5 * smoothstep(0.45, 0.7, nb.g * 0.6 + na.a * 0.4) * smoothstep(0.55, 0.95, dg.w));
  } else if (is_sand) {
    earth = mix(l0.a, q.a, 0.35) * land * vec3(0.8, 0.74, 0.66);
    path = mix(l0.a * land, earth, 0.7) * 0.86;
  } else {
    let clay = mix(q.a, grey * vec3(1.16, 1.0, 0.83), 0.6) * mix(land, vec3(lumi(land)), 0.6);
    earth = clay * 0.72;
    path = clay * 0.98;
  }
  // Clods: pale and dry on top, dark and damp between.
  earth = earth * mix(0.74, 1.2, lump) * (0.74 + 0.5 * na.b);

  // The heap breaks up into lumps at its foot, out over the turf.
  let thrown = smoothstep(0.015, 0.075, dg.y + (k.x - 0.56) * 0.24 * smoothstep(0.0, 0.05, dg.y + dg.w * 0.03));
  // Worn round about, with tufts left standing.
  let worn = smoothstep(0.34, 0.6, dg.w + (nb.g - 0.5) * 0.55 + (na.r - 0.5) * 0.35) * (1.0 - hard * 0.75);
  let mud = mix(path * (0.8 + 0.36 * k.x), earth, 0.62 * smoothstep(0.72, 0.95, dg.w));
  o.col = mix(was.col, mud, worn);
  rough = 0.92;
  if (is_snow) {
    // Snow blows back over it, first into the hollows.
    let blown = smoothstep(0.44, 0.62, na.g * 0.5 + k.y * 0.5) * (1.0 - lump * 0.75);
    earth = mix(earth, l0.a * 0.93, blown * 0.8);
  }
  if (hard > 0.01) {
    // Rubble: broken slabs and bits of them among the dirt.
    let some = smoothstep(0.35, 0.8, hard) * smoothstep(0.015, 0.06, dg.y) * smoothstep(6.0, 4.0, dg.x);
    if (some > 0.01) {
      let big = shard(p, 1.25, 0.62);
      let bits = shard(p + vec2(7.3, 2.1), 3.1, 0.75);
      let stone = lay(5, p, dx, dy, false).a;
      let shade = max(big.z * (1.0 - big.x), bits.z * (1.0 - bits.x));
      earth = earth * (1.0 - 0.55 * shade * some);
      earth = mix(earth, stone * bits.y, bits.x * some);
      earth = mix(earth, stone * big.y, big.x * some);
    }
    o.col = mix(o.col, mix(o.col, earth, 0.5), hard * smoothstep(0.4, 0.95, dg.w) * smoothstep(0.35, 0.65, k.x + 0.1));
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
