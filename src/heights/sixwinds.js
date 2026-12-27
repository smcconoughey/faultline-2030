/* The open steppe, 6 m up, round a sunken ring. In the middle stands the Crown, a table mountain with the
   only refinery on it; the main road from every base runs straight down into the ring and up the other side. From the
   ring a wooded ravine runs out between each pair of neighbours, with a derrick in it that both can reach. The sector is the northern base and
   the ravine to its east. */
const STEPPE = 6, CROWN = 12;
const at = (r, deg) => { const a = (deg - 90) * Math.PI / 180; return [Math.round(r * Math.cos(a)), Math.round(r * Math.sin(a))]; };
const round = (r, n) => Array.from({ length: n + 1 }, (_, i) => at(r, i * 360 / n));

/* Two houses together on every second main road, at the edge of the Crown's flat top; the rest of it is open rock. */
const SIZE = { house: [6, 6], house2: [6, 8], shop: [8, 6] };
const lots = [['house2', 'shop'], ['shop', 'house'], ['house', 'house2']].flatMap((row, k) => row.map((type, n) => {
  const a = k * 120 * Math.PI / 180, [w, d] = SIZE[type], x = 7.5 + d / 2, z = -30 - n * 9.5;
  return { type, x: x * Math.cos(a) - z * Math.sin(a), z: x * Math.sin(a) + z * Math.cos(a), rot: a + Math.PI / 2, w, d };
}));

export const SIXWINDS = {
  id: 'sixwinds', name: 'Six Winds', players: 6, N: 240, biome: 'steppe', sym: 6, seed: 67, table: STEPPE, dry: 1.1, rows: 9, joints: true,
  crags: [[0, 0, 78]], lots,
  homes: { at: [[31, -170, 2.4]], kinds: ['elevator', 'watertower', 'plane', 'cooler', 'memorial', 'dish'] },
  flood: 'the ravine necks flood', desc: 'Six camps on the open steppe round a sunken ring. On the table mountain in the middle stands the only refinery, and the main road from every base runs straight up to it. In a wooded ravine between every two neighbours lies an oil derrick that both can reach.',
  sector: {
    starts: [[0, -188]],
    ramps: [
      /* as steep as a straight 30 and 38 m, the ends rounded so that the road runs over them without a kink */
      { pts: [at(144, 0), at(98, 0)], w: 16, h: [STEPPE, 0], soft: 16 },
      { pts: [at(92, 0), at(38, 0)], w: 15, h: [0, CROWN], soft: 16 },
      { pts: [at(160, 15), at(156, 27)], w: 9, h: [STEPPE, 0] }, { pts: [at(160, 45), at(156, 33)], w: 9, h: [STEPPE, 0] },
    ],
    valleys: [{ pts: [at(96, 30), at(124, 31), at(148, 29), at(160, 30)], w: [30, 26, 46, 34], h: 0 }],
    /* a ledge behind each camp, between its two supply piles */
    mesas: [[0, -231, 25, 8, 8], [...at(226, 30), 20, 9, 9], [...at(99, 13), 8, 5, 5]],
    /* the ravine floods between the ring and the derrick */
    hollows: [[63, -104, 16, .55]],
    lakes: [[...at(98, -15), 12, 8]],
    hills: [[...at(206, 14), 18, 14, 3.4], [...at(206, -14), 18, 14, 3.4]],
    roads: [
      /* wheel tracks between the piles, the wells and the strongpoints */
      { pts: [[-31, -137], [-27, -141], [-1, -141]], w: 3.6 }, { pts: [[-71, -147], [-75, -127]], w: 3.6 }, { pts: [[35, -145], [1, -143]], w: 3.6 },
      { pts: [[35, -145], [39, -149], [53, -149], [71, -131], [73, -125]], w: 3.6 },
      { pts: [[-73, -127], [-59, -143], [-31, -137]], w: 3.6 },
      { pts: [[0, -188], [0, 0]], w: 7 },
      { pts: [0, 10, 20, 30, 40, 50, 60].map(d => at(90, d)), w: 5 },
      { pts: [[0, -188], at(190, 15), at(198, 30), at(190, 45), at(188, 60)], w: 5 },
      { pts: [at(90, 30), at(124, 31), at(148, 29)], w: 4.5 },
      { pts: [[0, -188], [16, -199], [28, -207], [38, -205], at(206, 14)], w: 3.6 }, { pts: [[0, -188], [-16, -199], [-28, -207], [-38, -205], at(206, -14)], w: 3.6 },
    ],
    forests: [[...at(160, 30), 18, .5], [...at(112, 31), 10, .4], [...at(98, -15), 17, .45], [...at(220, -22), 14, .45], [...at(224, 17), 14, .5]],
    towns: [[...at(168, -19), 10, 3], [...at(197, 30), 17, 5], [...at(92, 52), 15, 4]],
    piles: [at(212, -8), at(212, 8), at(142, -13), at(100, 45)],
    derricks: [at(146, 30)],
    forts: [at(62, 30)],
    marks: [at(206, 14), at(206, -14), at(172, 13)].map(p => [...p, 0, 'turbine']),
  },
  center: {
    plateaus: [[0, 0, 80, 80, CROWN]],
    valleys: [{ pts: round(92, 48), w: 52, h: 0 }],
    towns: [[0, 0, 46, 0]],
    refineries: [[0, 0]],
  },
};
