import { SF_COAST } from './coasts/sf.js';

/* San Francisco, five players, at night. The coast is the real one (src/coasts/sf.js); the streets keep the real
   bearings, Market Street's diagonal and the main avenues, with far fewer and bigger blocks. */
const RAD = Math.PI / 180, rnd = v => Math.round(v * 10) / 10;
/* a street grid: (u along the streets, v across them) to map metres */
const grid = (ox, oz, deg) => { const c = Math.cos(deg * RAD), s = Math.sin(deg * RAD), f = (u, v) => [rnd(ox + u * c - v * s), rnd(oz + u * s + v * c)]; f.rot = deg * RAD; f.inv = (x, z) => [(x - ox) * c + (z - oz) * s, (z - oz) * c - (x - ox) * s]; return f; };
const NORTH = grid(18, 31, -8), SOMA = grid(120, 22, -44.4), MISSION = grid(0, 185, -4), AVENUES = grid(-298, 40, -3.5), SUNSET = grid(-304, 214, -3.5), BAYVIEW = grid(160, 385, 35);

const BRIDGES = [{ pts: [[-323, -272], [-311, -143]], w: 11 }, { pts: [[205, 8], [310, -107]], w: 11 }, { pts: [[378, -92], [384, -24]], w: 11 }];
const STARTS = [[-385, -345], [300, -275], [396, 42], [-365, 152], [262, 356]];
const PORTS = [[15, -145], [168, -99], [234, 118], [262, 260], [338, 60], [-298, -346], [277, -221]];
const LANDMARKS = [[-6, -288], [97, -102], [-4, 92], [-128, 296]];
const DEPOTS = [[-430, -300], [-340, -415], [262, -318], [338, -238], [240, 212], [366, 6], [-432, 160], [-326, 195], [222, 396], [300, 345], [340, -132], [-228, -62], [84, 154], [-74, 386], [-270, 98], [-356, -294]];

/* the harbour forts: one on the Presidio shore under the Golden Gate Bridge, one on a cleared square by the piers south of the Bay Bridge */
const BATTERIES = [[-279, -119], [190, 56]];

const MAIN = [
  /* Golden Gate Bridge, Doyle Drive, Lombard Street */
  { pts: [[-330, -300], [-324.4, -287], [-323, -272], [-311, -143], [-309.6, -128], [-294, -107], [-256, -92], [-214, -88], [-176, -94], NORTH(-140, -108), NORTH(0, -108), NORTH(116, -108)], w: 9 },
  { pts: [[-330, -300], [-352, -322], [-385, -345]], w: 7 },
  { pts: [[-352, -322], [-324, -342], [-306, -346]], w: 7 },
  /* Van Ness, Divisadero, Geary, Market */
  { pts: [NORTH(0, -146), NORTH(0, -108), NORTH(0, 80)], w: 9 },
  { pts: [NORTH(-116, -146), NORTH(-116, 108), MISSION(-62, 0)], w: 7 },
  { pts: [[-440, 84], AVENUES(0, 36), NORTH(-174, 0), NORTH(104, 0)], w: 8 },
  { pts: [SOMA(82, 0), SOMA(-128, 0), SOMA(-262, 0), [-112, 226], [-104, 252], [-118, 306], [-186, 344], [-212, 368], [-300, 400]], w: 9 },
  /* The Embarcadero and Third Street */
  { pts: [NORTH(0, -146), [64, -131], [100, -125], [134, -103], [160, -66], [186, -30], [205, -4], [209, 60], [200, 96], [210, 172], [217, 326], [190, 400], [176, 446]], w: 9 },
  /* the freeways: 80 from the Bay Bridge, 101 and 280 */
  { pts: [[205, 8], SOMA(20, 53), SOMA(-78, 53), [112, 160], [114, 200], [124, 270], [98, 372], [122, 446]], w: 10 },
  { pts: [[205, 78], [156, 126], [184, 184], [190, 276], [152, 344], [98, 404], [-60, 424], [-100, 446]], w: 8 },
  /* Park Presidio, Nineteenth Avenue, and the drives along the park */
  { pts: [[-256, -92], [-264, -14], AVENUES(16, 0), AVENUES(16, 72), [-292, 150], SUNSET(0, 0), SUNSET(0, 232)], w: 8 },
  { pts: [[-440, 118], [-292, 108], NORTH(-116, 108)], w: 7 },
  { pts: [[-440, 222], SUNSET(0, 0), [-196, 208], [-112, 226]], w: 7 },
  /* Sixteenth, Cesar Chavez, Mission, Potrero */
  { pts: [MISSION(-62, 0), MISSION(212, 0)], w: 7 },
  { pts: [[-118, 306], MISSION(0, 114), MISSION(216, 114)], w: 8 },
  { pts: [SOMA(-92, 26.5), MISSION(0, 0), MISSION(0, 152), [-4, 400], [-36, 446]], w: 7 },
  { pts: [[217, 326], [262, 356], [300, 384]], w: 7 },
  /* Treasure Island and the bridge across Yerba Buena; Alameda */
  { pts: [[310, -107], [336, -132], [358, -124], [376.6, -108], [378, -92], [384, -24], [390, 6], [396, 42]], w: 9 },
  { pts: [[336, -132], [318, -166], [302, -196], [300, -275]], w: 7 },
];

/* [grid, u from, u to, v from, v to, block u, block v, street width, share built on, buildings, test] */
const past = (g, v0, v1) => (x, z) => { const v = g.inv(x, z)[1]; return v > v0 && v < v1; };
const offPiers = (x, z) => PORTS.every(p => Math.hypot(p[0] - x, p[1] - z) > 25), north = past(SOMA, -400, -5), northOfMarket = (x, z) => north(x, z) && offPiers(x, z), southOfMarket = past(SOMA, 5, 97), west = x0 => x => x < x0;
const TERRACES = ['terrace', 'terrace', 'terrace', 'flats', 'shop', 'house2'], MIXED = ['terrace', 'flats', 'flats', 'shop', 'apt', 'warehouse'], TOWERS = ['high1', 'high2', 'high3', 'apt', 'high1', 'high2'], LOFTS = ['high1', 'apt', 'warehouse', 'flats', 'high3'], WORKS = ['warehouse', 'warehouse', 'containers', 'tank', 'flats'];
const DISTRICTS = [
  { g: NORTH, u: [58, 174], v: [-72, 36], bu: 58, bv: 36, fill: 1, mix: TOWERS, ok: northOfMarket },
  { g: NORTH, u: [0, 174], v: [-144, -72], bu: 58, bv: 36, fill: 1, mix: MIXED, ok: northOfMarket },
  { g: NORTH, u: [0, 58], v: [-72, 108], bu: 58, bv: 36, fill: .9, mix: ['apt', 'flats', 'high3', 'shop', 'terrace'], ok: northOfMarket },
  { g: NORTH, u: [-174, 0], v: [-144, 108], bu: 58, bv: 36, fill: .95, mix: TERRACES, ok: northOfMarket, homes: true },
  { g: SOMA, u: [-156, 78], v: [0, 53], bu: 52, bv: 26.5, fill: .95, mix: ['high2', 'high3', 'high1', 'high2', 'high3', 'apt', 'flats'], ok: southOfMarket },
  { g: SOMA, u: [-104, 52], v: [53, 93], bu: 52, bv: 40, fill: 1, mix: LOFTS, ok: southOfMarket },
  { g: MISSION, u: [-56, 112], v: [0, 152], bu: 56, bv: 38, fill: .95, mix: MIXED, homes: true },
  { g: MISSION, u: [112, 224], v: [-38, 152], bu: 56, bv: 38, fill: .85, mix: WORKS },
  { g: AVENUES, u: [-116, 116], v: [-36, 72], bu: 58, bv: 36, fill: .85, mix: TERRACES, homes: true },
  { g: SUNSET, u: [-116, 116], v: [0, 234], bu: 58, bv: 39, fill: .78, mix: TERRACES, homes: true },
  { g: BAYVIEW, u: [-60, 84], v: [-38, 76], bu: 48, bv: 38, fill: .6, mix: ['terrace', 'house2', 'warehouse', 'flats'], homes: true },
];
const SIZE = { high1: [14, 12], high2: [12, 12], high3: [16, 12], flats: [12, 11], terrace: [18, 10], apt: [10, 12], shop: [9, 8], house2: [8, 9], warehouse: [14, 12], containers: [12, 10], tank: [9, 9] };
const segD = (x, z, a, b) => { const dx = b[0] - a[0], dz = b[1] - a[1], l = dx * dx + dz * dz, t = l ? Math.max(0, Math.min(1, ((x - a[0]) * dx + (z - a[1]) * dz) / l)) : 0; return Math.hypot(x - a[0] - dx * t, z - a[1] - dz * t); };
const mainD = (x, z) => MAIN.reduce((m, r) => { for (let i = 1; i < r.pts.length; i++) m = Math.min(m, segD(x, z, r.pts[i - 1], r.pts[i]) - r.w / 2); return m; }, 1e9);
const inland = (x, z) => { let k = false; for (const r of SF_COAST.land) for (let i = 0, j = r.length - 1; i < r.length; j = i++) if ((r[i][1] > z) !== (r[j][1] > z) && x < (r[j][0] - r[i][0]) * (z - r[i][1]) / (r[j][1] - r[i][1]) + r[i][0]) k = !k; return k; };
const awayFrom = (l, x, z, d) => l.every(p => Math.hypot(p[0] - x, p[1] - z) > d);
/* the room each base has to grow in before the city starts */
const open = (x, z) => awayFrom(STARTS, x, z, 78) && awayFrom(BATTERIES, x, z, 36);

/* side streets along the block edges, broken off where a main street already runs or a base needs the ground */
const SIDE = [], LOTS = [];
let seed = 20301;
const rng = () => { seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff; return (seed >>> 8) / 0x7fffff; };
const ST = 6, corners = (g, u, v, w, d) => [-1, 0, 1].flatMap(a => [-1, 0, 1].map(b => g(u + a * w / 2, v + b * d / 2)));
for (const D of DISTRICTS) {
  const fine = (x, z) => (!D.ok || D.ok(x, z)) && open(x, z) && inland(x, z), run = (p, q) => {
    const n = Math.max(2, Math.round(Math.hypot(q[0] - p[0], q[1] - p[1]) / 3)); let a = null, b = null;
    const end = () => { if (a && Math.hypot(b[0] - a[0], b[1] - a[1]) > 22) SIDE.push({ pts: [a, b], w: ST }); a = null; };
    for (let i = 0; i <= n; i++) { const c = [rnd(p[0] + (q[0] - p[0]) * i / n), rnd(p[1] + (q[1] - p[1]) * i / n)];
      /* along a main street: leave it to that one; crossing one is fine */
      const d = 7 / Math.hypot(q[0] - p[0], q[1] - p[1]), ux = (q[0] - p[0]) * d, uz = (q[1] - p[1]) * d, along = mainD(c[0], c[1]) < 13 && mainD(c[0] + ux * 1.6, c[1] + uz * 1.6) < 13 && mainD(c[0] - ux * 1.6, c[1] - uz * 1.6) < 13;
      if (fine(c[0], c[1]) && inland(c[0] + ux, c[1] + uz) && inland(c[0] - ux, c[1] - uz) && !along) { a = a || c; b = c; } else end(); }
    end();
  };
  for (let v = D.v[0]; v <= D.v[1] + 1; v += D.bv) run(D.g(D.u[0], v), D.g(D.u[1], v));
  for (let u = D.u[0]; u <= D.u[1] + 1; u += D.bu) run(D.g(u, D.v[0]), D.g(u, D.v[1]));
  /* two rows of buildings to a block, backs together, fronts on the street */
  for (let v = D.v[0]; v < D.v[1] - 1; v += D.bv) for (let u = D.u[0]; u < D.u[1] - 1; u += D.bu) {
    const deep = D.bv - ST - 5, wide = D.bu - ST - 5, rows = deep > 21 ? 2 : 1;
    for (let r = 0; r < rows; r++) {
      let at = 0;
      while (at < wide - 7) {
        const type = D.mix[Math.floor(rng() * D.mix.length) % D.mix.length], [w, d] = SIZE[type], skip = rng() > D.fill;
        if (at + w > wide + 1) { at += 4; continue; }
        const lu = u + ST / 2 + 2.5 + at + w / 2, front = v + ST / 2 + 2.5, lv = rows === 1 ? front + deep / 2 : r ? front + deep - d / 2 : front + d / 2, [x, z] = D.g(lu, lv);
        /* a street cuts the block: try a little further along */
        if (!skip && corners(D.g, lu, lv, w, d).some(p => mainD(p[0], p[1]) < .9 || !inland(p[0], p[1]) || D.ok && !D.ok(p[0], p[1]))) { at += 2; continue; }
        at += w + (type === 'terrace' || type === 'flats' ? 1.2 : 2);
        if (skip || !fine(x, z)) continue;
        LOTS.push({ x, z, rot: D.g.rot + (r ? 0 : Math.PI), type, w, d });
      }
    }
  }
}
/* a street ends in the middle of the one it meets: drawn on if it stops short, cut back if it overshoots */
const roadD = (x, z, but) => { let m = mainD(x, z); for (const r of SIDE) if (r !== but) m = Math.min(m, segD(x, z, r.pts[0], r.pts[1]) - r.w / 2); return m; };
for (const r of SIDE) for (const e of [0, 1]) {
  const p = r.pts[e], q = r.pts[1 - e], l = Math.hypot(p[0] - q[0], p[1] - q[1]), ux = (p[0] - q[0]) / l, uz = (p[1] - q[1]) / l;
  const at = k => [p[0] + ux * k, p[1] + uz * k], d = k => roadD(...at(k), r);
  let best = null;
  for (let k = 0; k <= 32; k++) { const [x, z] = at(k); if (k > 1 && (!inland(x + ux * 6, z + uz * 6) || !open(x, z))) break; if (d(k) < -2 && d(k) <= d(k - 1) && d(k) <= d(k + 1)) { best = k; break; } }
  for (let k = 1; k <= Math.min(12, l / 2) && (best === null || k < best); k++) if (d(-k) < -2 && d(-k) <= d(-k - 1) && d(-k) <= d(-k + 1)) { best = -k; break; }
  if (best !== null) r.pts[e] = at(best).map(rnd);
}
/* and its round end stays inside that one, or the far kerb gets a dent */
const midD = (r, x, z) => r.pts.reduce((m, p, i) => i ? Math.min(m, segD(x, z, r.pts[i - 1], p)) : m, 1e9);
for (const r of [...MAIN, ...SIDE]) for (const e of [0, 1]) {
  const n = r.pts.length, k = e ? n - 1 : 0, p = r.pts[k], q = r.pts[e ? n - 2 : 1], l = Math.hypot(p[0] - q[0], p[1] - q[1]), u = [(p[0] - q[0]) / l, (p[1] - q[1]) / l];
  let b = null;
  for (const o of [...MAIN, ...SIDE]) if (o !== r) { const d = midD(o, ...p) - o.w / 2; if (d < 1 && (!b || d < b.d)) b = { d, o }; }
  if (!b || Math.max(Math.abs(p[0]), Math.abs(p[1])) > 430 || [b.o.pts[0], b.o.pts[b.o.pts.length - 1]].some(v => Math.hypot(v[0] - p[0], v[1] - p[1]) < b.o.w) || BRIDGES.some(g => g.pts.some(v => Math.hypot(v[0] - p[0], v[1] - p[1]) < 14))) continue;
  const m = midD(b.o, ...p), past = midD(b.o, p[0] + u[0], p[1] + u[1]) > m ? m : -m, back = r.w / 2 + past - b.o.w / 2 + 2;
  if (back > .2 && l > back + 6) r.pts[k] = [p[0] - u[0] * back, p[1] - u[1] * back].map(rnd);
}
/* then the corners and odd plots the rows left over, bar a few that stay squares; each faces its nearest street */
const inLot = (l, x, z, m) => { const c = Math.cos(l.rot), s = Math.sin(l.rot), dx = x - l.x, dz = z - l.z; return Math.abs(dx * c + dz * s) < l.w / 2 + m && Math.abs(dz * c - dx * s) < l.d / 2 + m; };
const spread = l => { const c = Math.cos(l.rot), s = Math.sin(l.rot); return [-1, 0, 1].flatMap(a => [-1, 0, 1].map(b => { const u = a * l.w / 2, v = b * l.d / 2; return [l.x + u * c - v * s, l.z + u * s + v * c]; })); };
const SQUARES = [];
for (const D of [...DISTRICTS.filter(D => D.fill >= .78), { g: SOMA, u: [-104, 90], v: [93, 200], mix: LOFTS }, { g: SOMA, u: [-240, -156], v: [-6, 60], mix: LOFTS }]) {
  for (let v = D.v[0] + 5; v < D.v[1]; v += 2) for (let u = D.u[0] + 5; u < D.u[1]; u += 2) {
    const [x, z] = D.g(u, v); if (D.ok && !D.ok(x, z) || !open(x, z) || !inland(x, z) || roadD(x, z) < 5) continue;
    const near = [...LOTS, ...SQUARES].filter(l => Math.hypot(l.x - x, l.z - z) < 22); if (near.some(l => inLot(l, x, z, 4.5))) continue;
    const streets = [0, 1, 2, 3].map(t => D.g.rot + t * Math.PI / 2).map(rot => [rot, roadD(x - Math.sin(rot) * 8, z + Math.cos(rot) * 8)]).sort((p, q) => p[1] - q[1]).map(p => p[0]);
    const me = [D.mix[Math.floor(rng() * D.mix.length) % D.mix.length], 'flats', 'house2', ...(rng() < .3 ? ['shop'] : [])].flatMap(type => streets.slice(0, 2).map(rot => ({ x, z, rot, type, w: SIZE[type][0], d: SIZE[type][1] })))
      .find(l => { const c = spread(l); return c.every(p => roadD(p[0], p[1]) >= 1.6 && inland(p[0], p[1]) && !near.some(o => inLot(o, p[0], p[1], .9))) && !near.some(o => spread(o).some(p => inLot(l, p[0], p[1], .9))); });
    if (me) (rng() < .12 ? SQUARES : LOTS).push(me);
  }
}
/* the ones everybody knows, set where they stand */
const FAMOUS = [
  { x: 128, z: -44, rot: NORTH.rot, type: 'pyramid', w: 17, d: 17 }, { x: 185, z: -57, rot: 54 * RAD, type: 'ferry', w: 26, d: 9 }, { x: -22, z: 86, rot: NORTH.rot + Math.PI / 2, type: 'cityhall', w: 20, d: 14 },
  { x: 103, z: -112, rot: 0, type: 'coit', w: 7, d: 7 }, { x: 14, z: -268, rot: 32 * RAD, type: 'cellhouse', w: 26, d: 11 }, { x: -146, z: 306, rot: 0, type: 'sutro', w: 10, d: 10 }, { x: -168, z: -112, rot: 0, type: 'palace', w: 14, d: 14 },
];

/* stacks waiting on the quays, clear of the water, the street and the drive that leads to it */
const YARDS = PORTS.flatMap(P => {
  let gate = null;
  for (const r of [...MAIN, ...SIDE]) for (let i = 1; i < r.pts.length; i++) { const [a, b] = [r.pts[i - 1], r.pts[i]], l2 = (b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2, t = Math.max(0, Math.min(1, ((P[0] - a[0]) * (b[0] - a[0]) + (P[1] - a[1]) * (b[1] - a[1])) / l2)), q = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], d = Math.hypot(q[0] - P[0], q[1] - P[1]); if (!gate || d < gate.d) gate = { q, d }; }
  const out = [];
  /* a tight quay gets a second look with less room to spare */
  for (let k = 0; k < 120 && (k < 48 || !out.length); k++) {
    const w = k < 48 ? 9 : 6.5, a = ((k < 48 ? k : k + 12) % 24) * 15 * RAD, m = k < 24 ? 18 : k < 48 ? 22 : 10 + Math.floor(k / 24) * 2, dx = Math.round(Math.sin(a) * m), dz = Math.round(Math.cos(a) * m);
    const x = P[0] + dx, z = P[1] + dz, dry = [[0, 0], [w, 0], [-w, 0], [0, w - 1], [0, 1 - w], [w - 2, w - 3], [2 - w, w - 3], [w - 2, 3 - w], [2 - w, 3 - w]].every(o => inland(x + o[0], z + o[1]));
    if (out.length > 1 || !dry || Math.abs(dx) < 15 && Math.abs(dz) < 13 || !awayFrom(STARTS, x, z, 44) || roadD(x, z) < w - 1 || segD(x, z, P, gate.q) < w + 1 || out.some(l => Math.hypot(l.x - x, l.z - z) < 18)) continue;
    out.push({ x, z, rot: 0, type: 'containers', w: 12, d: 9, quay: true });
  }
  return out;
});

const ringOf = D => [D.g(D.u[0], D.v[0]), D.g(D.u[1], D.v[0]), D.g(D.u[1], D.v[1]), D.g(D.u[0], D.v[1])];

export const SF = {
  id: 'sanfrancisco', name: 'San Francisco', players: 5, N: 448, biome: 'temperate', sym: 1, seed: 415, ocean: true, desktop: true, night: true,
  desc: 'The city by night, on its real shoreline: the Marin Headlands behind the Golden Gate Bridge, Treasure Island in the bay, the Alameda docks, Golden Gate Park and the Bayview shipyards. Dense streets lie between them. Ports pay well and repair ships, tech campuses pay a little, landmarks score points.',
  coast: { polys: SF_COAST.land, reef: [], scale: 1, origin: [0, 0], quays: [[-310, -368, -270, -330], [-16, -170, 40, -128], [52, -170, 260, 146], [222, 186, 300, 300], [312, -34, 368, 110], [286, 306, 340, 446], [252, -244, 292, -198]] },
  /* the ground under Sutro Tower */
  level: [[-146, 306, 9]],
  trees: [['oak', 4], ['pine', 4]], scatter: .0012,
  paved: [[[-78, 214], [118, 20], [204, 60], [206, 176], [130, 200], [-60, 186]], [[100, -125], [134, -103], [160, -66], [200, -14], [204, 60], [40, 110], [90, -20]], ...DISTRICTS.map(ringOf)],
  gardens: DISTRICTS.filter(D => D.homes).map(ringOf),
  lots: [...FAMOUS, ...YARDS, ...LOTS.filter(l => FAMOUS.every(f => Math.hypot(f.x - l.x, f.z - l.z) > (Math.max(f.w, f.d) + Math.max(l.w, l.d)) / 2 + 1) && awayFrom([...LANDMARKS, ...DEPOTS], l.x, l.z, 17) && awayFrom(BATTERIES, l.x, l.z, 36) && awayFrom(PORTS, l.x, l.z, 30))],
  sector: {
    starts: STARTS,
    bridges: BRIDGES,
    roads: [...MAIN, ...SIDE],
    hills: [[-420, -400, 34, 40, 6], [-440, -270, 26, 22, 5], [-150, 318, 44, 40, 7], [-96, 342, 30, 26, 4.5], [104, -106, 26, 20, 4], [-222, -30, 40, 26, 4], [146, 236, 26, 34, 3.5]],
    forests: [[-222, -40, 44, .42], [-236, 152, 40, .3], [-420, 130, 26, .22], [-306, 152, 20, .22], [-160, 262, 34, .32], [-160, 380, 40, .3], [-420, -386, 34, .3], [-300, -420, 26, .25], [344, -156, 26, .25], [268, -348, 18, .25]],
    piles: [[-368, -372], [-412, -358], [-398, -318], [-352, -372], [274, -258], [324, -294], [322, -250], [314, -323], [402, 72], [416, 22], [374, 62], [436, -4], [356, 30], [-392, 170], [-340, 172], [-390, 134], [-364, 191], [240, 376], [284, 372], [276, 334], [-60, 250], [150, 420], [-250, 60]],
    refineries: [[424, 83]],
    ports: PORTS, landmarks: LANDMARKS, depots: DEPOTS, heavyguns: BATTERIES,
  },
};
