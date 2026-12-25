/* The open steppe, 6 m up, round a sunken ring. In the middle stands the Crown, a table mountain with a radar on it
   that sees all of the low ground; six ramps lead up, one between every two bases. From the ring a wooded ravine runs
   out between each pair of neighbours, with a refinery in it that both can reach. The sector is the northern base and
   the ravine to its east. */
const STEPPE = 6, CROWN = 12;
const at = (r, deg) => { const a = (deg - 90) * Math.PI / 180; return [Math.round(r * Math.cos(a)), Math.round(r * Math.sin(a))]; };
const round = (r, n) => Array.from({ length: n + 1 }, (_, i) => at(r, i * 360 / n));

export const SIXWINDS = {
  id: 'sixwinds', name: 'Six Winds', players: 6, N: 240, biome: 'steppe', sym: 6, seed: 67, table: STEPPE, dry: 1.1, rows: 9, joints: true,
  homes: { at: [[31, -170, 2.4]], kinds: ['elevator', 'watertower', 'plane', 'cooler', 'memorial', 'dish'] },
  desc: 'Six camps on the open steppe round a sunken ring. The table mountain in the middle carries a radar that sees all of the low ground. In a wooded ravine between every two neighbours lies a refinery that both can reach.',
  sector: {
    starts: [[0, -188]],
    ramps: [
      { pts: [at(136, 0), at(106, 0)], w: 16, h: [STEPPE, 0] },
      { pts: [at(84, 30), at(46, 30)], w: 13, h: [0, CROWN] },
      { pts: [at(160, 15), at(156, 27)], w: 9, h: [STEPPE, 0] }, { pts: [at(160, 45), at(156, 33)], w: 9, h: [STEPPE, 0] },
    ],
    valleys: [{ pts: [at(96, 30), at(124, 31), at(148, 29), at(160, 30)], w: [30, 26, 46, 34], h: 0 }],
    /* a ledge behind each camp, between its two supply piles */
    mesas: [[0, -231, 25, 8, 8], [...at(226, 30), 20, 9, 9], [...at(99, 13), 8, 5, 5]],
    lakes: [[...at(98, -11), 12, 8]],
    hills: [[...at(206, 14), 18, 14, 3.4], [...at(206, -14), 18, 14, 3.4]],
    roads: [
      /* wheel tracks between the piles, the wells and the strongpoints */
      { pts: [[-31, -137], [-27, -141], [-1, -141]], w: 3.6 }, { pts: [[-71, -147], [-75, -127]], w: 3.6 }, { pts: [[35, -145], [1, -143]], w: 3.6 },
      { pts: [[23, -75], [23, -85]], w: 3.6 }, { pts: [[17, -53], [25, -47]], w: 3.6 }, { pts: [[35, -145], [39, -149], [53, -149], [71, -131], [73, -125]], w: 3.6 },
      { pts: [[-73, -127], [-59, -143], [-31, -137]], w: 3.6 },
      { pts: [[0, -188], at(136, 0), at(106, 0), at(90, 0)], w: 7 },
      { pts: [0, 10, 20, 30, 40, 50, 60].map(d => at(90, d)), w: 6 },
      { pts: [at(90, 30), at(46, 30), at(20, 30), [0, 0]], w: 6 },
      { pts: [[0, -188], at(190, 15), at(198, 30), at(190, 45), at(188, 60)], w: 5 },
      { pts: [at(90, 30), at(124, 31), at(148, 29)], w: 4.5 },
      { pts: [[0, -188], [16, -199], [28, -207], [38, -205], at(206, 14)], w: 3.6 }, { pts: [[0, -188], [-16, -199], [-28, -207], [-38, -205], at(206, -14)], w: 3.6 },
    ],
    forests: [[...at(160, 30), 18, .5], [...at(112, 31), 10, .4], [...at(98, -11), 17, .45], [...at(220, -22), 14, .45], [...at(224, 17), 14, .5]],
    towns: [[...at(168, -19), 10, 3], [...at(197, 30), 17, 5], [...at(92, 52), 15, 4]],
    piles: [at(212, -8), at(212, 8), at(142, -13), at(100, 45), at(164, 34)],
    derricks: [at(150, 13), at(79, 16)],
    refineries: [at(146, 30)],
    forts: [at(56, 18)],
    marks: [at(206, 14), at(206, -14), at(172, 13)].map(p => [...p, 0, 'turbine']),
  },
  center: {
    plateaus: [[0, 0, 80, 80, CROWN]],
    valleys: [{ pts: round(92, 48), w: 52, h: 0 }],
    towns: [[0, 0, 46, 36]],
    radars: [[0, 0]],
  },
};
