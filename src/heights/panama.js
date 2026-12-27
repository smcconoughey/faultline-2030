/* The Panama Canal, twelve players, four teams of three: Colon and Fort Sherman on the Caribbean, Panama City and
   Howard Field on the Pacific, one team at each end of each bank.
   Everything is laid out along the canal: `a` metres towards the Pacific, `c` metres towards the east bank, and at()
   turns that into map metres. Both banks are mirror images, and so are both ends as far as bases, money and roads go.
   The water stands where the real canal has it: the sea at 0, three chambers up at Gatun to the lake at 9, level
   through the Culebra Cut, one chamber down at Pedro Miguel, Miraflores Lake at 6, two more down to the Pacific. */
import { lerp, clamp, sstep, fbm, vnoise, hyp } from '../util.js';

const R2 = Math.SQRT1_2, rnd = v => Math.round(v * 10) / 10;
const at = (a, c) => [rnd((a + c) * R2), rnd((a - c) * R2)], along = (x, z) => [(x + z) * R2, (x - z) * R2];
const both = l => l.flatMap(([a, c, ...o]) => [[...at(a, c), ...o], [...at(a, -c), ...o]]);
/* the same spot for all four teams, team by team */
const teams = l => [[-1, 1], [-1, -1], [1, 1], [1, -1]].flatMap(([p, q]) => l.map(([a, c, ...o]) => [...at(-a * p, c * q), ...o]));
const LAKE = 9;

/* [from, to, reach to either side, level at `from`, level at `to`]: where the water stands above the sea, and the chambers between */
const POOLS = [
  [-385, -346, 19, 0, 3], [-346, -307, 19, 3, 6], [-307, -268, 19, 6, 9], [-268, 246, 190, 9, 9],
  [246, 285, 19, 9, 6], [285, 325, 62, 6, 6], [325, 364, 19, 6, 3], [364, 403, 19, 3, 0],
];
const FLIGHTS = [[-385, -268], [246, 285], [325, 403]], LANE = 9.5, WIDE = 7;
/* [a, |c| of the two ends, height of the road above an ordinary plain at the water] */
const SPANS = [[-426, 0, 33, 6.4], [-150, 47, 104, 12.5], [0, 21, 56, 12.6], [140, 0, 37, 17.5], [441, 0, 33, 6.4]];
const BASES = [[-348, 246], [-210, 354], [-177, 206]];
const PORTS = [[-413, 108], [-413, 178], [-411, 250]];
const OIL = [[-392, 292], [-316, 316], [-296, 262], [-352, 184], [-262, 394], [-156, 404], [-262, 326], [-146, 330], [-234, 246], [-232, 184], [-118, 236], [-124, 184]];
const AIR = [[-98, 398]], REFINERIES = [[-150, 21], [150, 66]], GUNS = [[0, 238]], PADS = [[0, 128]], HOUSES = [[-327, 33], [344, 33]], FORTS = [[-34, 78], [34, 78], [-60, 300], [60, 300]], MIDOIL = [[0, 312], [0, 520]];

const oval = (a, c, x, y, rx, ry) => (hyp((a - x) / rx, (c - y) / ry) - 1) * Math.min(rx, ry);
/* metres from the water's edge, negative in the water; 1 where the edge is a wall. Not the open sea. */
function wet(x, z) {
  const [a, c0] = along(x, z), c = Math.abs(c0), w = (vnoise(a * .05 + 7, c0 * .05 + 3) - .5) * 14 + (vnoise(a * .16, c0 * .16 + 5) - .5) * 4;
  let d = 99, wall = 0;
  const add = (v, k = 0) => { if (v < d) { d = v; wall = k; } };
  for (const [p, q] of FLIGHTS) add(Math.max(Math.abs(c - LANE) - WIDE, p - a, a - q), 1);
  /* the pier between the lanes runs on past the gates */
  const pier = (p, q) => a > p && a < q ? 2.6 - c : -99;
  add(Math.max(c - lerp(17.5, 34, sstep(-392, -440, a)), a + 384, pier(-410, -380), -520 - a), a > -412 ? 1 : 0);
  add(Math.max(c - lerp(17.5, 34, sstep(410, 458, a)), 402 - a, pier(400, 428), a - 540), a < 430 ? 1 : 0);
  add(Math.max(c - 17.5, a + 246, -269 - a, pier(-270, -250)), 1);
  add(Math.max(oval(a, c, 305, 0, 34, 46) + w * .35, a - 324, 286 - a)); add(Math.max(c - 17.5, 284 - a, a - 326, pier(284, 292), pier(318, 327)), 1);
  /* Gatun Lake: the drowned valley, an arm to each side, and the islands left standing in it */
  let lake = Math.min(oval(a, c, -158, 0, 104, 112), oval(a, c, -92, 62, 58, 62), oval(a, c, -205, 82, 42, 58), oval(a, c, -232, 0, 34, 44), oval(a, c, -50, 0, 44, 48)) + w;
  lake = Math.max(lake, -266 - a, -oval(a, c, -150, 0, 47, 50) - w * .3);
  for (const [p, q, r] of [[-86, 66, 11], [-212, 52, 9], [-222, 88, 10], [-60, 34, 7], [-98, 24, 6]]) lake = Math.max(lake, -oval(a, c, p, q, r, r * .8) - w * .25);
  add(lake);
  /* round the island at Gamboa, then the cut */
  add(Math.max(oval(a, c, 0, 0, 66, 51), -oval(a, c, 0, 0, 38, 25) - w * .12));
  add(Math.max(c - 15 - w * .12, 30 - a, a - 247), a > 232 ? 1 : 0);
  return [d, wall];
}

/* ground beside the canal goes down with the locks, its walls always clear of the water */
const FALL = [[-405, 0], [-288, 9], [268, 9], [304, 6], [344, 6], [422, 0]];
const fall = a => { for (let i = 1; i < FALL.length; i++) if (a < FALL[i][0]) return a < FALL[i - 1][0] ? FALL[i - 1][1] : lerp(FALL[i - 1][1], FALL[i][1], (a - FALL[i - 1][0]) / (FALL[i][0] - FALL[i - 1][0])); return 0; };
const hump = (d, w) => Math.exp(-((d / w) ** 2));
function lay(a, c0) {
  const c = Math.abs(c0), s = Math.abs(a), away = sstep(40, 130, c);
  /* the rise from the coast winds about, the same on every bank */
  let L = fall(a + Math.sign(a) * away * (fbm(s * .012 + 3, c * .012 + 9, 3) - .5) * 90);
  L += away * (fbm(s * .017 + 21, c * .017 + 5, 3) - .5) * 6.5 * sstep(-.5, 2, L);
  /* the divide the cut goes through */
  L += 8.6 * hump(Math.max(0, Math.abs(a - 140) - 34), 38) * (1 - sstep(72, 165, c));
  /* a ridge between the two ends of each bank: the gun hill, and gaps either side of it */
  L += 7.5 * hump(a, 44) * sstep(150, 205, c) * (1 - .8 * hump(c - 312, 26)) * (1 - .75 * hump(c - 520, 34));
  return L;
}
const FLATS = [...teams(BASES).map(p => [...p, 52]), ...teams(PORTS).map(p => [...p, 17]), ...teams(OIL).map(p => [...p, 11]), ...teams(AIR).map(p => [...p, 24]),
  ...both(REFINERIES).map(p => [...p, 17]), ...both(GUNS).map(p => [...p, 16]), ...both(PADS).map(p => [...p, 17]), ...both(HOUSES).map(p => [...p, 8]), ...both(FORTS).map(p => [...p, 8]), ...both(MIDOIL).map(p => [...p, 11]), [0, 0, 24]]
  .map(([x, z, r]) => [x, z, r, lay(...along(x, z))]);
const poolAt = (a, c) => { for (const [p, q, r, u, v] of POOLS) if (a >= p && a < q && Math.abs(c) <= r) return [lerp(u, v, (a - p) / (q - p)), Math.min(u, v)]; return [0, 0]; };
/* how far everything is lifted, the water with it */
function relief(x, z) {
  const [a, c0] = along(x, z), c = Math.abs(c0), [d, wall] = wet(x, z), [, low] = poolAt(a, c0);
  if (d <= .4) return low;
  let L = lay(a, c0);
  for (const [fx, fz, r, l] of FLATS) { const e = hyp(x - fx, z - fz); if (e < r + 26) L = lerp(l, L, sstep(r, r + 26, e)); }
  /* roads climb to their bridges on banks of earth */
  for (const [p, c1, c2, h] of SPANS) {
    const u = c > (c1 + c2) / 2 ? Math.max(0, c - c2 - 9) : Math.max(0, c1 - 7 - c), k = (1 - sstep(6, 25, Math.abs(a - p))) * (1 - clamp(u / (c > c2 ? 62 : 14), 0, 1));
    if (k > 0 && (c1 || c > c2 - 8)) L = Math.max(L, lerp(Math.min(L, h), h, k));
  }
  const inPool = a > -268 && a < 325 && c < 190;
  if (inPool) L = Math.max(L, low);
  /* the sides of the cut stand in benches */
  if (a > 34 && a < 246 && c < 90 && L > LAKE + 1) { const t = clamp((d - 1.5) / 24, 0, 1) * 4, n = Math.floor(t); L = lerp(LAKE, L, clamp((n + sstep(.42, .78, t - n)) / 4, 0, 1)); }
  /* the dams that hold the two lakes, beside the locks at their lower ends */
  const dam = c > 17 && (a >= 325 && a < 352 ? 6 : a < -268 && a > -295 ? 9 : 0);
  if (dam && d < 12) return Math.max(L, lerp(dam + .5, L, sstep(4, 12, d)));
  return wall ? L : lerp(low, L, sstep(.4, inPool ? 7 : 10, d));
}

/* nothing grows on the concrete along the locks */
const bare = (x, z) => { const [a, c] = along(x, z); return Math.abs(c) < 28 && FLIGHTS.some(f => a > f[0] - 24 && a < f[1] + 24); };

const shoreline = l => [...l.map(([a, c]) => [a, c]), ...l.slice().reverse().filter(p => p[1]).map(([a, c]) => [a, -c])];
/* from the middle of the bay out to the edge of the map */
const COAST = [[-438, 0], [-440, 34], [-436, 62], [-431, 84], [-431, 130], [-438, 142], [-431, 156], [-431, 200], [-441, 214], [-431, 228], [-429, 274], [-418, 292], [-404, 330], [-404, 360]];
const north = [...COAST.slice().reverse().filter(p => p[1]).map(([a, c]) => [a, -c]), ...COAST], south = [...COAST.slice().reverse().map(([a, c]) => [-a, c]), ...COAST.filter(p => p[1]).map(([a, c]) => [-a, -c])];
/* the causeway from Balboa out to Flamenco, and a mole like it at Colon */
const MOLES = [1, -1].flatMap(p => [1, -1].map(q => [[p * 428, q * 60], [p * 470, q * 74], [p * 520, q * 70], [p * 534, q * 62], [p * 538, q * 74], [p * 526, q * 82], [p * 470, q * 86], [p * 428, q * 74]]));
const ring = l => l.map(([a, c]) => at(a, c));

const way = (w, ...pts) => [1, -1].map(q => ({ pts: pts.map(([a, c]) => at(a, c * q)), w }));
const twice = (w, ...pts) => [1, -1].flatMap(p => way(w, ...pts.map(([a, c]) => [a * p, c])));
const ROADS = [
  ...twice(7, [-348, 246], [-376, 176], [-400, 108], [-424, 66], [-426, 46], [-426, 33]),
  ...twice(7, [-348, 246], [-286, 214], [-232, 210], [-177, 206]), ...twice(6, [-210, 354], [-196, 280], [-177, 206]),
  ...twice(7, [-177, 206], [-120, 166], [-52, 112], [-12, 86], [0, 72], [0, 56]),
  ...twice(6, [-210, 354], [-130, 352], [-60, 326], [0, 312]), ...twice(5, [-60, 326], [-84, 368], [-98, 398]),
  ...twice(6, [-376, 176], [-352, 100], [-327, 52]), ...way(6, [0, 21], [0, -21]).slice(0, 1),
  ...way(6, [-177, 206], [-158, 150], [-150, 122], [-150, 104]), ...way(6, [-150, 47], [-150, 21], [-150, 0]),
  ...way(7, [177, 206], [160, 130], [142, 74], [140, 52], [140, 37]), ...way(5, [327, 52], [344, 46]),
];
const JUNGLE = [[-262, 150, 24, .5], [-60, 178, 26, .55], [-300, 128, 26, .5], [-250, 292, 20, .5], [-40, 262, 24, .5], [-46, 372, 26, .55], [-140, 446, 26, .55], [-52, 460, 30, .55], [-300, 380, 24, .5], [-392, 214, 14, .4], [-200, 288, 14, .4], [-82, 268, 16, .5], [-20, 566, 26, .5], [-90, 522, 24, .5]];

/* low-rise Colon, the barracks at Sherman and Howard, and the towers of Panama City behind their bases, on the same plots */
const PLOTS = [[-300, 356], [-322, 352], [-344, 334], [-366, 322], [-320, 374], [-344, 360], [-300, 336]];
const KINDS = [['flats', 12, 11], ['shop', 9, 8], ['terrace', 18, 10], ['flats', 12, 11], ['apt', 10, 12], ['terrace', 18, 10], ['shop', 9, 8]];
const CITY = [['high1', 14, 12], ['high2', 12, 12], ['high3', 16, 12], ['high2', 12, 12], ['high1', 14, 12], ['high3', 16, 12], ['apt', 10, 12]], CAMP = [['warehouse', 14, 12], ['apt', 10, 12], ['warehouse', 14, 12], ['tank', 9, 9], ['apt', 10, 12], ['warehouse', 14, 12], ['shop', 9, 8]];
const LOTS = [[-1, 1, KINDS], [-1, -1, CAMP], [1, 1, CITY], [1, -1, CAMP]].flatMap(([p, q, l]) => PLOTS.map(([a, c], i) => { const [x, z] = at(-a * p, c * q); return { x, z, rot: Math.PI / 4, type: l[i][0], w: l[i][1], d: l[i][2] }; }));

export const PANAMA = {
  id: 'panama', name: 'Panama Canal', players: 12, N: 512, biome: 'tropical', sym: 1, seed: 904, ocean: true, desktop: true, teams: [1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 4],
  desc: 'Twelve commanders in four teams of three, two on each ocean. Ships climb three locks from the Caribbean to Gatun Lake, sail through the Culebra Cut high above the sea and go down three more to the Pacific. Each player has a container port and four oil wells behind the lines. The biggest money lies along the canal: the bank on the island at Gamboa, the refineries in the lake and above the cut, and the lock houses, whose holder decides whose ships get through.',
  /* credits every two seconds, where a site here pays something else than elsewhere */
  pays: { port: 100, bank: 200 },
  pools: POOLS,
  /* each set of locks: [from, to] along the canal, and which lock houses open it */
  flights: [[-385, -268], [246, 403]],
  relief, wet, bare,
  coast: { polys: [ring([...north, [0, 900], ...south, [0, -900]]), ...MOLES.map(ring)], reef: [], scale: 1, origin: [0, 0], slant: true, quays: teams(PORTS).map(([x, z]) => { const [a, c] = along(x, z); return [a - 19, c - 19, a + 19, c + 19]; }) },
  trees: [['jungle', 9], ['palm', 2]], scatter: .0032,
  lots: LOTS,
  sector: {
    starts: teams(BASES),
    bridges: SPANS.flatMap(([a, c1, c2, h]) => c1 ? [1, -1].map(q => ({ pts: [at(a, c1 * q), at(a, c2 * q)], w: 10, top: rnd(h + 1.8) })) : [{ pts: [at(a, c2), at(a, -c2)], w: 11, top: rnd(h + 1.8) }]),
    roads: ROADS,
    mesas: both([[-10, 372, 13, 26, 8], [12, 440, 15, 24, 9], [-22, 196, 9, 12, 6], [24, 276, 9, 10, 6], [92, 118, 11, 9, 6]]),
    forests: teams(JUNGLE),
    towns: [],
    piles: teams(BASES.flatMap(([a, c]) => [[a - 27, c + 6], [a + 4, c + 28], [a + 24, c - 16]])).concat(both([[-70, 148], [70, 148], [0, 440]])),
    derricks: teams(OIL).concat(both(MIDOIL)),
    refineries: both(REFINERIES),
    banks: [[0, 0]], lockhouses: both(HOUSES),
    ports: teams(PORTS), airheads: teams(AIR), heavyguns: both(GUNS), pads: both(PADS),
    forts: both(FORTS),
  },
};
