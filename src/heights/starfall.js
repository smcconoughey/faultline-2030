/* An impact crater. Each army holds one piece of the rim, 11 m over the crater floor: a wide ramp leads down to the
   ruined oil city in the middle, a narrow back way into the breach beside it, where that side's own oil and water lie.
   Five breaches cut the rim, so a base is reached over its ramp or through its breach. Slumped terraces half way up
   the wall look down on the city. The sector is the northern base with the breach to its east. */
const RIM = 11;
const at = (r, deg) => { const a = (deg - 90) * Math.PI / 180; return [Math.round(r * Math.cos(a)), Math.round(r * Math.sin(a))]; };
/* round the crater floor from one main ramp to the next */
const ring = [0, 12, 24, 36, 48, 60, 72].map(d => at(80, d));

export const STARFALL = {
  id: 'starfall', name: 'Starfall Basin', players: 5, N: 240, biome: 'desert', sym: 5, seed: 59, table: RIM,
  desc: 'Five armies on the rim of an impact crater, with a ruined oil city on its floor. Every base has a wide ramp down to the city and a narrow way into the breach beside it, where its own oil lies. Terraces half way down the wall are made for artillery.',
  sector: {
    starts: [[0, -178]],
    plateaus: [[...at(107, 18), 19, 13, 5.5]],
    valleys: [{ pts: [at(96, 36), at(140, 37), at(176, 38), at(214, 36), at(250, 36)], w: [34, 25, 44, 74, 90], h: 0 }],
    ramps: [
      { pts: [at(136, 0), at(94, 0)], w: 16, h: [RIM, 0] },
      { pts: [at(186, 18), at(180, 36)], w: 9, h: [RIM, 0] },
      { pts: [at(97, 22), at(82, 33)], w: 9, h: [5.5, 0] },
    ],
    mesas: [[...at(228, -14), 24, 9, 8], [...at(62, 18), 9, 7, 6], [...at(64, -20), 7, 6, 5]],
    lakes: [[...at(222, 33), 21, 13]],
    hills: [[...at(150, 24), 16, 15, 3], [...at(150, -24), 18, 14, 2.6]],
    roads: [
      { pts: [[0, -178], at(136, 0), at(80, 0), at(44, 0), [0, 0]], w: 7 },
      { pts: ring, w: 6 },
      { pts: [at(80, 36), at(140, 37), at(180, 37), at(186, 18), [0, -178]], w: 5 },
      { pts: [at(180, 37), at(200, 42), at(236, 42)], w: 4.5 },
    ],
    forests: [[...at(222, 33), 30, .55], [...at(214, -12), 16, .3], [...at(118, 38), 9, .3], [...at(168, -28), 12, .3]],
    towns: [[...at(200, 47), 10, 3], [...at(64, 40), 11, 4]],
    piles: [at(206, -9), at(206, 10), at(196, 30), at(92, -14), at(56, 52)],
    derricks: [at(158, 37), at(208, 24), at(66, 0).map((v, i) => v + (i ? 0 : 14))],
    pads: [at(97, 47)],
  },
  center: { basins: [[0, 0, 116, 116, 0]], towns: [[0, 0, 42, 22]], derricks: [[-22, 12], [22, 12]], refineries: [[0, 0]], hills: [[0, 0, 60, 60, -1.2]], marks: [[0, 31, .6, 'meteor']] },
};
