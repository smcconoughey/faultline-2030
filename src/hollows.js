/* Low ground that floods in the rain (basins.rs fills it). A map gives [x, z, reach, floor]: where it lies, the circle
   it stays in and how high its deepest spot is above the sea. The ground round it and the number of the copy make the
   rest: a few lobes along the road or the foot of the slope, a runnel leading in, an island, a flat side and a steep one.
   Every copy on a map has as much ground at each depth as the others, so all fill and close alike. */
import { CS } from './data.js';
import { lerp, sstep, vnoise, polyDist, rot2, mkRng, hyp } from './util.js';

/* metres under the brim, from the deepest part of the bed to the shore */
const BED = [[0, 1.7], [.15, 1.6], [.35, 1.38], [.5, .97], [.6, .66], [.8, .34], [1, .03]];
const under = t => { let i = 1; while (i < BED.length - 1 && t > BED[i][0]) i++; const [a, u] = BED[i - 1], [b, v] = BED[i]; return lerp(u, v, (t - a) / (b - a)); };
const smin = (a, b, k) => { const h = Math.max(k - Math.abs(a - b), 0) / k; return Math.min(a, b) - h * h * k * .25; };
const capsule = (u, v, [a, b, l, r]) => hyp(Math.max(Math.abs(u - a) - l, 0), v - b) - r;

/* `keep`: [x, z, metres that stay dry], `level`: open water near (x, z). Returns the wet vertices of each hollow. */
export function digHollows({ X, HT, rock, V, HALF, seed, keep, road, pad, level }) {
  const at = i => i * CS - HALF, wet = [], room = (x, z) => keep.reduce((m, k) => Math.min(m, hyp(x - k[0], z - k[1]) - k[2]), 99);
  /* corners of cells that are water at rest: they stay as they are */
  const sea = new Uint8Array(V * V);
  for (let iz = 0; iz < V - 1; iz++) for (let ix = 0; ix < V - 1; ix++) { const i = iz * V + ix; if (HT[i] + HT[i + 1] + HT[i + V] + HT[i + V + 1] < 4 * (level(at(ix) + 1, at(iz) + 1) + .42)) sea[i] = sea[i + 1] = sea[i + V] = sea[i + V + 1] = 1; }
  let brink = sea; for (let k = 0; k < 2; k++) { const b = brink.slice(); for (let i = V + 1; i < V * V - V - 1; i++) if (brink[i]) b[i - 1] = b[i + 1] = b[i - V] = b[i + V] = 1; brink = b; }
  shores({ X, HT, rock, V, HALF, seed, road, pad, level, room });
  /* sectors mirror each other: not in the lie of open flat ground, or their puddles would make a pattern */
  const F = HT.slice();
  for (let iz = 1; iz < V - 1; iz++) for (let ix = 1; ix < V - 1; ix++) {
    const i = iz * V + ix, x = at(ix), z = at(iz), up = F[i] - level(x, z); if (up < .55 || sea[i] || road[i] < 2 || pad[i] > .95) continue;
    const step = Math.max(Math.abs(F[i - 1] - F[i + 1]), Math.abs(F[i - V] - F[i + V]));
    const k = sstep(.55, .75, up) * sstep(2, 8, road[i]) * (1 - pad[i] ** 2) * (1 - sstep(.5, 1.1, step)) * (1 - rock[i]);
    if (k <= 0) continue;
    /* low spots only get humps: they must not turn into ponds */
    const roll = (vnoise(x * .027 + seed, z * .027 + 31) - .5) * .95 + (vnoise(x * .075 + 17, z * .075 + seed) - .5) * .5;
    HT[i] += lerp(Math.max(roll + .1, 0) * 1.8, roll, sstep(1.25, 1.8, up)) * k * sstep(0, 8, room(x, z));
  }
  const G = HT.slice(), hold = new Float32Array(V * V);
  const g = (x, z) => G[Math.min(Math.max(Math.round((z + HALF) / CS), 0), V - 1) * V + Math.min(Math.max(Math.round((x + HALF) / CS), 0), V - 1)];
  X.hollows.forEach(([cx, cz, reach, floor], copy) => {
    const q = reach / 1.9, rng = mkRng(seed * 7919 + copy * 104729 + 17), pick = (a, b) => a + (b - a) * rng(), side = () => (rng() < .5 ? -1 : 1);
    /* brim: just under the ground it lies in */
    const mid = []; for (let z = -q; z <= q; z += CS) for (let x = -q; x <= q; x += CS) if (hyp(x, z) < q) mid.push(g(cx + x, cz + z));
    mid.sort((a, b) => a - b); const brim = Math.max(mid[mid.length >> 1] - .12, level(cx, cz) + floor + 1.7);
    /* it runs along the foot of a slope, else along the road */
    let gx = 0, gz = 0; for (let k = 0; k < 16; k++) { const a = k * Math.PI / 8, h = g(cx + Math.cos(a) * 18, cz + Math.sin(a) * 18); gx += Math.cos(a) * h / 144; gz += Math.sin(a) * h / 144; }
    let turn = pick(0, Math.PI), near = 9;
    for (const r of X.roads) for (let i = 1; i < r.pts.length; i++) { const d = polyDist(cx, cz, [r.pts[i - 1], r.pts[i]]); if (d < near) { near = d; turn = Math.atan2(r.pts[i][1] - r.pts[i - 1][1], r.pts[i][0] - r.pts[i - 1][0]) + pick(-.45, .45); } }
    if (hyp(gx, gz) > .05) turn = Math.atan2(gx, -gz) + pick(-.3, .3);
    const way = side(), flat = side(), bend = side() * pick(.16, .42), curl = pick(-.2, .2), a0 = pick(0, 90), b0 = pick(0, 90);
    const lobes = [[0, 0, q * pick(.3, .55), q * pick(.4, .5)], [way * q * pick(1.0, 1.2), q * pick(-.45, .45), q * pick(.12, .3), q * pick(.32, .42)], [-way * q * pick(.95, 1.15), q * pick(-.5, .5), q * pick(.05, .2), q * pick(.2, .32)]];
    const run = [[-way * q * .3, q * pick(-.1, .1)], [way * q * .4, q * pick(-.2, .2)], [lobes[1][0], lobes[1][1]], [way * q * pick(1.4, 1.55), lobes[1][1] + q * pick(-.45, .45)], [way * q * pick(1.75, 1.95), q * pick(-.7, .7)]];
    /* a sill between the two deep parts, islands, the second hardly dry, and a bay bitten into either side */
    const isles = [[way * q * pick(.72, .86), lobes[1][1] * .7, .24, pick(.45, .7)], [way * q * pick(.4, .65), flat * q * pick(.28, .42), .2, .95], [-way * q * pick(.45, .7), -flat * q * pick(.1, .3), .17, .55], [way * q * pick(-.1, .3), -flat * q * pick(.62, .74), .26, .9], [-way * q * pick(.1, .5), flat * q * pick(.62, .78), .24, .8]];
    let ox = 0, oz = 0, cells = [];
    const n = Math.ceil((reach + 30) / CS), ix0 = Math.round((cx + HALF) / CS), iz0 = Math.round((cz + HALF) / CS), w = 2 * n + 1;
    const raw = (x, z) => {
      const dx = x - cx, dz = z - cz, far = hyp(dx, dz), h = g(x, z);
      const wx = dx - ox + (vnoise(x * .05 + a0, z * .05 + b0) - .5) * q * .9, wz = dz - oz + (vnoise(x * .05 + b0 + 40, z * .05 + a0) - .5) * q * .9;
      let [u, v] = rot2(wx, wz, -turn);
      v -= bend * (u * u / q - q * .3) + curl * q * Math.sin(u / q * 2.4);
      const c = polyDist(u, v, run); let d = lobes.reduce((m, l) => smin(m, capsule(u, v, l), q * .22), 99);
      d = smin(d, c - q * .1, q * .15);
      if (d < 0) d *= lerp(1.5, .55, sstep(-q * .4, q * .4, v * flat));
      d += (vnoise(x * .15 + b0, z * .15 + a0) - .5) * q * .5 - q * .3 * (1 - sstep(0, q * .22, c)) - q * .8 * Math.exp(-far * far / (q * .32) ** 2);
      for (const [a, b, r, up] of isles) d += q * up * Math.exp(-((u - a) ** 2 + (v - b) ** 2) / (q * r) ** 2);
      d += 5 * Math.max(h - brim - .45, 0) + 4 * Math.max(brim - Math.min(h, g(x - 6, z), g(x + 6, z), g(x, z - 6), g(x, z + 6)) - .6, 0) + 3 * Math.max(far - reach + 4, 0);
      if (brink[Math.round((z + HALF) / CS) * V + Math.round((x + HALF) / CS)]) d += 40;
      for (const k of keep) d += 3 * Math.max(k[2] + 3 - hyp(x - k[0], z - k[1]), 0);
      return d;
    };
    const area = Math.round(.885 * q * q), goal = Math.round(.45 * area); let down, s, best = [1e9];
    const grow = size => {
      /* the lowest ground that hangs together */
      let from = n * w + n; for (let b = -3; b <= 3; b++) for (let a = -3; a <= 3; a++) if (s[(n + b) * w + n + a] < s[from]) from = (n + b) * w + n + a;
      const seen = new Uint8Array(w * w), edge = [from]; seen[from] = 1; cells = [];
      while (cells.length < size && edge.length) {
        let m = 0; for (let k = 1; k < edge.length; k++) if (s[edge[k]] < s[edge[m]]) m = k;
        const i = edge.splice(m, 1)[0]; cells.push(i);
        for (const j of [i - 1, i + 1, i - w, i + w]) if (!seen[j]) { seen[j] = 1; edge.push(j); }
      }
      cells.sort((a, b) => s[a] - s[b] || a - b);
      down = new Float32Array(w * w); cells.forEach((i, k) => { down[i] = under(k / (cells.length - 1)); });
      /* no step in it too steep to walk */
      for (let k = 0; k < 6; k++) for (const i of cells) down[i] = Math.min(down[i], .75 + Math.min(down[i - 1], down[i + 1], down[i - w], down[i + w]));
    };
    for (let round = 0; round < 9; round++) {
      const f = new Float64Array(w * w); s = new Float64Array(w * w).fill(1e9);
      for (let b = 0; b < w; b++) for (let a = 0; a < w; a++) f[b * w + a] = raw(at(ix0 + a - n), at(iz0 + b - n));
      for (let b = 1; b < w - 1; b++) for (let a = 1; a < w - 1; a++) { const i = b * w + a; s[i] = f[i] * .5 + (f[i - 1] + f[i + 1] + f[i - w] + f[i + w]) * .125; }
      grow(area);
      const from = i => [(i % w - n) * CS, (Math.floor(i / w) - n) * CS], deep = cells.slice(0, area >> 1).map(from), mx = deep.reduce((m, p) => m + p[0], 0) / deep.length, mz = deep.reduce((m, p) => m + p[1], 0) / deep.length;
      /* its middle, and a deep spot of it, lie where the map wants it */
      const c = cells.slice(0, area * .3 | 0).map(from).reduce((m, p) => (hyp(...p) < hyp(...m) ? p : m)), off = hyp(mx, mz) + 3 * Math.max(hyp(...c) - 1, 0);
      if (off < best[0]) best = [off, s];
      const k = hyp(...c) > 1 ? .3 : .8; ox -= mx * k + (hyp(...c) > 1 ? c[0] * 1.2 : 0); oz -= mz * k + (hyp(...c) > 1 ? c[1] * 1.2 : 0);
    }
    /* as many cells closed as in every other copy */
    s = best[1];
    for (let k = 0, size = area; k < 9; k++) {
      grow(size); let shut = 0; for (let i = 0; i < w * w - w - 1; i++) if (down[i] + down[i + 1] + down[i + w] + down[i + w + 1] >= 3.6) shut++;
      if (shut === goal) break; size += Math.sign(goal - shut) * Math.max(1, Math.abs(goal - shut) >> 1);
    }
    const pts = cells.map(i => [at(ix0 + i % w - n), at(iz0 + Math.floor(i / w) - n)]); wet.push(pts);
    for (let b = 0; b < w; b++) for (let a = 0; a < w; a++) {
      const ix = ix0 + a - n, iz = iz0 + b - n; if (ix < 0 || iz < 0 || ix >= V || iz >= V) continue;
      const i = iz * V + ix, x = at(ix), z = at(iz); if (sea[i]) continue;
      if (down[b * w + a]) { HT[i] = brim - down[b * w + a]; rock[i] = 0; hold[i] = 2; continue; }
      let e = 1e9; for (const p of pts) e = Math.min(e, (p[0] - x) ** 2 + (p[1] - z) ** 2); e = Math.sqrt(e); if (e > 28) continue;
      const v = rot2(x - cx, z - cz, -turn)[1] * flat;
      const steep = lerp(1.7, .5, sstep(-q * .6, q * .6, v)) * lerp(.65, 1.4, sstep(.3, .7, vnoise(x * .06 + a0, z * .06 + 7)));
      /* the banks of two hollows can meet: the nearer one's holds */
      const own = e < 3 ? 1.5 : 1 - sstep(0, 9, (e - 1.5) * steep); if (own <= hold[i]) continue;
      const h = lerp(G[i], brim + .07, Math.min(1 - sstep(0, 9, (e - 1.5) * steep), 1));
      hold[i] = own; HT[i] = e < 3 ? Math.max(h, brim + .05) : h; rock[i] *= sstep(1, 6, e);
    }
    /* the bank without the marks of the spade */
    for (let k = 0; k < 2; k++) { const H = HT.slice(); for (let b = 1; b < w - 1; b++) for (let a = 1; a < w - 1; a++) {
      const ix = ix0 + a - n, iz = iz0 + b - n, i = iz * V + ix; if (ix < 1 || iz < 1 || ix >= V - 1 || iz >= V - 1 || sea[i] || hold[i] === 2 || Math.abs(H[i] - G[i]) < .02) continue;
      const beside = down[b * w + a - 1] || down[b * w + a + 1] || down[b * w + a - w] || down[b * w + a + w], m = H[i] * .5 + (H[i - 1] + H[i + 1] + H[i - V] + H[i + V]) * .125;
      if (Math.abs(m - H[i]) < .4) HT[i] = beside ? Math.max(m, brim + .05) : hold[i] === 1.5 ? Math.max(m, H[i]) : m;
    } }
  });
  return wet;
}

/* Low meadows here and there along lakes, rivers and beaches: dry until the water rises, then under it a long way in. */
function shores({ X, HT, rock, V, HALF, seed, road, pad, level, room }) {
  const R = 11, open = new Uint8Array(V * V), far = new Float32Array(V * V).fill(99), at = i => i * CS - HALF;
  for (let i = 0; i < V * V; i++) if (HT[i] < .42 && !level(at(i % V), at(Math.floor(i / V)))) open[i] = 1;
  for (let i = 0; i < V * V; i++) {
    const x = i % V, z = Math.floor(i / V); if (!open[i] || x && z && x < V - 1 && z < V - 1 && open[i - 1] && open[i + 1] && open[i - V] && open[i + V]) continue;
    for (let b = Math.max(z - R, 0); b <= Math.min(z + R, V - 1); b++) for (let a = Math.max(x - R, 0); a <= Math.min(x + R, V - 1); a++) far[b * V + a] = Math.min(far[b * V + a], hyp(a - x, b - z) * CS);
  }
  const H = HT.slice();
  for (let iz = 1; iz < V - 1; iz++) for (let ix = 1; ix < V - 1; ix++) {
    const i = iz * V + ix; if (far[i] > 21 || H[i] < .5 || H[i] > 2.7 || rock[i] > .05 || road[i] < 5 || pad[i] > .02) continue;
    const x = at(ix), z = at(iz); if (level(x, z)) continue;
    const reach = 20 * sstep(.52, .8, vnoise(x * .045 + seed * .7, z * .045 + 3) * .7 + vnoise(x * .13 + 5, z * .13 + seed) * .3);
    const k = (1 - sstep(reach * .55, reach, far[i])) * sstep(5, 11, road[i]) * sstep(2, 8, room(x, z)) * (X.bridges.some(b => polyDist(x, z, b.pts) < b.w / 2 + 16) ? 0 : 1);
    if (reach <= 4 || k <= 0) continue;
    let h = Math.min(H[i], lerp(H[i], .5 + far[i] * .018 + (vnoise(x * .2, z * .2 + seed) - .5) * .12, k));
    /* a cell that is land at rest stays land */
    for (const c of [i, i - 1, i - V, i - V - 1]) if (H[c] + H[c + 1] + H[c + V] + H[c + V + 1] >= 1.68) h = Math.max(h, 1.74 - (HT[c] + HT[c + 1] + HT[c + V] + HT[c + V + 1] - HT[i]));
    HT[i] = Math.min(H[i], h);
  }
}
