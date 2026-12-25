/* An atoll lifted out of the sea. Each army holds one corner of the old reef, a limestone terrace 7 m over the beach
   with cliffs all round: two ramps lead down to the ring road and one to the lagoon. The low passes between the
   terraces hold the refineries; four bridges cross the lagoon to an islet with a tracking station that sees all round.
   The sector is the north-western terrace with the pass to its east. */
const REEF = 7;
const at = (r, deg) => { const a = (deg - 135) * Math.PI / 180; return [Math.round(r * Math.cos(a)), Math.round(r * Math.sin(a))]; };
const arc = (r, a, b, n) => Array.from({ length: n + 1 }, (_, i) => at(r, a + (b - a) * i / n));

export const ATOLL = {
  id: 'atoll', name: 'Kessler Atoll', players: 4, N: 208, biome: 'tropical', sym: 4, seed: 47, sea: 182, beach: 12, rows: 9, joints: true,
  homes: { at: [[-75, -121, 2.2]], kinds: ['lighthouse', 'plane', 'ksar', 'watertower'] },
  desc: 'An atoll lifted out of the sea. Every base stands on a terrace of old reef over the beach, a tracking dish beside it. The refineries lie in the low passes between them, and four bridges cross the lagoon to a tracking station in the middle.',
  sector: {
    starts: [at(136, 0)],
    massifs: [{ pts: [...arc(200, -30, 30, 6), ...arc(101, 27, -27, 5)], h: REEF }],
    ramps: [
      { pts: [at(126, 21), at(118, 37)], w: 13, h: [REEF, 0] }, { pts: [at(126, -21), at(118, -37)], w: 13, h: [REEF, 0] },
      { pts: [at(120, 0), at(86, 0)], w: 12, h: [REEF, 0] },
    ],
    lakes: [...[0, 30, 60].map(d => [...at(53, d), 20, 20]), [...at(202, 45), 36, 36]],
    mesas: [[...at(166, 36), 7, 6, 7], [...at(170, 57), 6, 7, 6], [...at(84, 24), 6, 5, 5]],
    hills: [[...at(152, 20), 14, 12, 2.4], [...at(152, -20), 14, 12, 2.4]],
    roads: [
      /* wheel tracks between the piles, the wells and the strongpoints */
      { pts: [[-45, -69], [-55, -57]], w: 3.6 }, { pts: [[27, -83], [31, -83], [57, -59]], w: 3.6 }, { pts: [[7, -133], [11, -117]], w: 3.6 },
      { pts: [[1, -23], [11, -13]], w: 3.6 }, { pts: [[1, -89], [1, -111]], w: 3.6 }, { pts: [[-37, -101], [-47, -103], [-53, -113]], w: 3.6 },
      { pts: [[65, -137], [63, -127], [55, -115]], w: 3.6 }, { pts: [[1, -89], [27, -83]], w: 3.6 }, { pts: [[65, -137], [75, -127], [93, -127]], w: 3.6 },
      { pts: [at(136, 0), at(108, 0), at(76, 0), at(40, 0), [0, 0]], w: 6 },
      { pts: [at(136, 0), at(150, 5), at(157, 8), at(163, 2), at(157, -8), at(150, -5), at(136, 0)], w: 3.6 }, { pts: [at(157, 8), at(158, 16), at(150, 25)], w: 3.6 },
      { pts: [at(136, 0), at(126, 21), at(118, 37), at(112, 45), at(118, 53), at(126, 69), at(136, 90)], w: 5 },
    ],
    forests: [[...at(152, 22), 16, .6], [...at(152, -22), 16, .6], [...at(112, 18), 9, .5], [...at(112, -18), 9, .5], [...at(92, 30), 10, .5], [...at(140, 52), 12, .5], [...at(164, 9), 11, .5], [...at(180, -10), 10, .5]],
    towns: [[...at(140, 38), 11, 4], [...at(117, 46), 22, 6]],
    piles: [at(158, 9), at(158, -9), at(82, 12), at(88, 62)],
    derricks: [at(134, 48), at(88, -14), at(24, 45)],
    refineries: [at(90, 45)],
    forts: [at(108, 25)],
    marks: [[...at(152, -20), 0, 'dish']],
  },
  center: { hills: [[0, 0, 34, 34, 1.5]], radars: [[0, 0]] },
};
