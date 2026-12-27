/* An impact crater. Each army holds one piece of the rim, 11 m over the crater floor: a wide ramp leads down to the
   ruined oil city in the middle, a narrow back way into the breach on either side, with a derrick and water in it.
   Five breaches cut the rim, so a base is reached over its ramp or through a breach, and the way to a neighbour is short. Slumped terraces half way up
   the wall look down on the city. The sector is the northern base with the breach to its east. */
const RIM = 11;
const at = (r, deg) => { const a = (deg - 90) * Math.PI / 180; return [Math.round(r * Math.cos(a)), Math.round(r * Math.sin(a))]; };
/* the five of something but for those a crash took away */
const five = (r, deg, gone = []) => [0, 1, 2, 3, 4].filter(k => !gone.includes(k)).map(k => at(r, deg + 72 * k));
/* a ruin at x, z, pushed over by what struck at cx, cz */
const struck = (x, z, cx, cz, kind) => [x, z, Math.round(Math.atan2(cx - x, z - cz) * 100) / 100, kind];
/* a sand track round the crater floor from one main ramp to the next */
const ring = [0, 12, 24, 36, 48, 60, 72].map(d => at(80, d));

export const STARFALL = {
  id: 'starfall', name: 'Starfall Basin', players: 5, N: 240, biome: 'desert', sym: 5, seed: 59, table: RIM, rows: 12, joints: true,
  homes: { at: [[18, -209, 2.1]], kinds: ['ksar', 'dish', 'plane', 'watertower', 'furnace'] },
  desc: 'Five armies on the rim of an old crater, with a ruined oil city on its floor. Iron from the sky came down across it in four pieces, and beside each scar there is room for one mine to dig star metal.',
  sector: {
    starts: [[0, -178]],
    plateaus: [[...at(107, 18), 19, 13, 5.5]],
    valleys: [{ pts: [at(96, 36), at(140, 37), at(176, 38), at(214, 36), at(250, 36)], w: [34, 25, 44, 74, 90], h: 0 }],
    ramps: [
      { pts: [at(136, 0), at(94, 0)], w: 16, h: [RIM, 0] },
      { pts: [at(177, 17), at(172, 34)], w: 9, h: [RIM, 0] },
      { pts: [at(152, -17), at(156, -32)], w: 9, h: [RIM, 0] },
      { pts: [at(97, 22), at(82, 33)], w: 9, h: [5.5, 0] },
    ],
    /* a cliff beside the base and a ledge behind it */
    mesas: [[-52, -181, 8, 17, 9, .12], [-12, -230, 27, 8, 8, .06], [60, -222, 11, 7, 6], [...at(62, 18), 9, 7, 6], [...at(64, -20), 7, 6, 5]],
    lakes: [[...at(222, 33), 21, 13]],
    hills: [[...at(150, 24), 16, 15, 3]],
    roads: [
      { pts: [[0, -178], at(136, 0), at(80, 0), at(44, 0), [0, 0]], w: 7 },
      { pts: ring, w: 5 },
      { pts: [at(80, 36), at(140, 37), at(172, 35), at(177, 17), [0, -178]], w: 5 },
      { pts: [at(172, 35), at(200, 40), at(213, 37)], w: 4.5 },
      /* tracks to the piles, and out to where one can look down into the breach */
      { pts: [[0, -178], [-22, -190], [-31, -199], [-36, -212], [-62, -214], [-84, -196]], w: 3.6 },
      { pts: [[0, -178], [18, -192], [35, -201]], w: 3.6 },
      { pts: [[0, -178], [-22, -154], at(152, -17), at(156, -32), at(150, -35)], w: 4.5 },
      { pts: [[99, -169], [103, -165], [103, -157], [100, -143]], w: 3.6 },
      /* from the pad to the ring road, the pile, the terrace and the breach */
      { pts: [at(97, 47), at(80, 45)], w: 3.6 }, { pts: [[-41, -87], [-21, -89], [-1, -97]], w: 3.6 }, { pts: [at(97, 47), at(98, 36), at(90, 29), at(97, 22)], w: 3.6 }, { pts: [at(97, 47), at(110, 40), at(126, 37)], w: 3.6 },
      { pts: [[-21, -89], [-19, -79]], w: 3.6 }, { pts: [[-19, -53], [-1, -51]], w: 3.6 }, { pts: [[13, -69], [21, -73], [33, -69], [33, -57], [39, -47], [39, -39], [45, -33]], w: 3.6 },
    ],
    forests: [[...at(222, 33), 30, .55], [...at(214, -12), 16, .3], [...at(118, 38), 9, .3], [...at(168, -28), 12, .3], [...at(180, 24), 16, .7], [...at(224, -17), 12, .55]],
    towns: [[...at(200, 47), 16, 5], [...at(80, 47), 17, 4]],
    piles: [at(206, -9), at(206, 10), at(196, 30), at(92, -14)],
    derricks: [at(158, 37), [12, -69]],
    pads: [at(97, 47)],
  },
  /* A body of iron broke up in the north-east and came down in four pieces: into the side of a breach, through the
     quarter by the crossing, into a block of flats and over the edge of the town. */
  center: {
    basins: [[0, 0, 116, 116, 0]], towns: [[0, 0, 56, 60]], derricks: [[-22, 12], [22, 12]], refineries: [[0, 0]], hills: [[0, 0, 60, 60, -1.2]],
    piles: [...five(56, 52, [0]), [54, -41]], lost: [[50, -39], [19, 59]],
    roads: [{ pts: [[33, 45], [16, 49], [-3, 48], [-17, 46], [-30, 41]], w: 6, bare: 1 }],
    marks: [[12, 66, 0, 'flats'], struck(9, -52, 25, -32, 'husk'), struck(33, -64, 25, -32, 'husk2'), struck(62, -36, 25, -32, 'husk'), struck(29, 53, 11, 54, 'husk2'), struck(-41, 18, -62, 25, 'oiltank')],
    crashes: [[25, -32, 14, 40, 45, -28, 2], [141, -145, 8, 64, 126, -150, 1], [11, 54, 6, 30, -3, 48, 1], [-62, 25, 8, 52, -69, 11, 1]],
    scars: [{ len: 46, w: 7.5, rim: 4.2, dep: 1.2, lip: 1.1, small: 7 }, { len: 46, w: 5.5, rim: 2.6, dep: 1.1, lip: .7, small: 3, cut: 1, blow: 1 }, { len: 27, w: 3.6, rim: .9, dep: 1, lip: .3, small: 0, wide: 1.2 }, { len: 27, w: 4.6, rim: 2.4, dep: 1, lip: .6, small: 3 }],
  },
};
