import { TAU, lerp, clamp, sstep, vnoise, hash2, hyp } from '../util.js';

/* Where something came down at a slant. `crashes` in a map's `center`: [x, z, radius, degrees it came from, x and z of
   the plot beside it, rich]; `scars` tells for each how far it ploughed on its way in ({ len, w }), how high it threw up
   its rim and how deep it dug (`rim`, `dep`), how high the plot lies over the ground around (`lip`) and whether it tore
   through a cliff (`cut`); `blow`: it laid flat what grew ahead of it. */
const PLOT = [6.5, 5.5];
export function crashes(def) {
  return (def.center?.crashes || []).map(([x, z, r, deg, px, pz, rich], i) => {
    const a = (deg - 90) * Math.PI / 180, s = def.center.scars[i], l = hyp(px - x, pz - z);
    return { x, z, r, t: [-Math.cos(a), -Math.sin(a)], px, pz, out: [(px - x) / l, (pz - z) / l], rich, ...s, i };
  });
}
/* metres along its way (0 in the middle of the crater) and to the right of it */
const along = (c, x, z) => { const dx = x - c.x, dz = z - c.z; return [dx * c.t[0] + dz * c.t[1], dz * c.t[0] - dx * c.t[1]]; };
/* metres outside the plot */
const plotD = (c, x, z) => { const dx = x - c.px, dz = z - c.pz, n = Math.abs(dx * c.out[0] + dz * c.out[1]) - PLOT[1], s = Math.abs(dz * c.out[0] - dx * c.out[1]) - PLOT[0]; return n > 0 && s > 0 ? hyp(n, s) : Math.max(n, s); };
/* the pits of what was flung out: ahead and to both sides, hardly any behind */
const small = c => Array.from({ length: c.small || 0 }, (_, k) => {
  const h = j => hash2(c.x + k * 3.7 + j, c.z - j * 5.1), a = (h(1) - .5) * 3.6, d = c.r * (1.9 + 1.5 * h(2)), r = 1.7 + 1.7 * h(3) * h(3);
  return [c.x + (c.t[0] * Math.cos(a) - c.t[1] * Math.sin(a)) * d, c.z + (c.t[1] * Math.cos(a) + c.t[0] * Math.sin(a)) * d, r];
});

/* Height to add at a point, how bare the rock is, and whether nobody gets down there. */
export function crashLand(list) {
  const L = list.map(c => ({ ...c, small: small(c).filter(s => plotD(c, s[0], s[1]) > s[2] * 1.5) }));
  return (x, z) => {
    let up = 0, bare = 0, shut = false, level = null, cut = 0;
    for (const c of L) {
      const [u, v] = along(c, x, z), far = c.r * 3.6; if (hyp(u, v) > far && !(u < 0 && u > -c.len - 14 && Math.abs(v) < c.w * 4)) continue;
      const a = Math.atan2(v, u), n = vnoise(x * .23 + 7, z * .23) - .5, m = vnoise(x * .09, z * .09 + 5) - .5;
      /* longer than broad, its edge torn */
      const e = hyp(u / 1.16, v) / (c.r * (1 + .2 * (vnoise(Math.cos(a) * 1.7 + c.x, Math.sin(a) * 1.7 + c.z) - .5) + .1 * n)), ahead = Math.cos(a);
      /* the rim: highest at the far end, open where it came in */
      const rim = c.rim * (.72 + .5 * ahead + .5 * m) * sstep(-.97, -.72, ahead);
      let h = e < 1 ? lerp(-c.dep, rim, sstep(.42, 1, e) ** 1.15) : rim * (.6 * Math.exp(-(((e - 1) / .34) ** 2)) + .4 * Math.exp(-(e - 1) / .5)) * (1 + .5 * n);
      bare = Math.max(bare, sstep(1.16, .98, e) * sstep(.2, .55, e));
      /* the furrow, and the earth it turned up on either side */
      if (u < 0 && u > -c.len - 3) {
        const k = sstep(-c.len, -c.len * .35, u), w = c.w * (.45 + .55 * k) * (1 + .5 * m), q = Math.abs(v + m * 2.2) / w, inn = sstep(-c.r * .55, -c.r * 1.05, u);
        const dug = -c.dep * .92 * k * Math.max(0, 1 - q * q) * (1 + .5 * n), bank = c.rim * .42 * k * Math.exp(-(((q - 1.38) / .42) ** 2)) * (1 + 1.1 * n);
        h = lerp(h, dug + bank, inn * sstep(2.6, 1.2, q)); bare = Math.max(bare, .9 * k * sstep(1.15, .7, q));
        /* deeper into the cliff the nearer it came, and full of what fell in behind it */
        if (c.cut) { const s = sstep(1.55, 1, q); cut = Math.max(cut, clamp((u + c.len) / (c.len - c.r * 1.7), 0, 1) ** .8 * s); shut ||= u < -c.r * 1.7 && u > -c.len + 1 && q < 1.5; }
      }
      for (const [sx, sz, r] of c.small) { const d = hyp(x - sx, z - sz) / r; if (d < 2) h += .32 * Math.exp(-(((d - 1.1) / .3) ** 2)) - .75 * Math.max(0, 1 - d * d); }
      shut ||= e < 1.08 && u > -c.r * .8;
      const d = plotD(c, x, z);
      if (d < 7) { const k = 1 - sstep(.8, 6.5, d); level = [2 + c.lip, k]; bare *= 1 - k; if (d < 1.6) shut = false; }
      up += h;
    }
    return up || level || bare || cut ? { up, bare, shut, level, cut } : null;
  };
}
/* metres to the nearest thing one of them broke: nothing stands or grows there */
export const crashFree = list => (x, z) => list.reduce((m, c) => {
  const [u, v] = along(c, x, z);
  return Math.min(m, plotD(c, x, z) - 2.5, hyp(u / 1.16, v) - c.r * (c.wide || 1.5), c.blow ? hyp((u - c.r * 1.7) / 1.5, v) - c.r * 1.5 : 99, u < 0 ? hyp(Math.max(0, -u - c.len), Math.max(0, Math.abs(v) - c.w * 1.7)) : 99);
}, 99);
