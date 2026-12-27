/* Tripoint with a mountain in the middle: a terrace ring all round, a summit above it with the one refinery. The ways
   up to the terrace face the bases, the ways up to the summit lie between them. */
export const TRI = {
  id: 'tripoint2', name: 'Tripoint', players: 3, N: 208, biome: 'temperate', sym: 3, seed: 37,
  flood: 'the short cuts behind the outlooks flood', desc: 'Three valley bases around one mountain. The only refinery stands on its summit, the oil wells on the terrace below. Take the terrace for its wells, take the summit to hold the middle.',
  sector: {
    starts: [[0, -150]],
    plateaus: [[40, -23, 30, 30, 6], [30, -38, 26, 26, 6], [-58, -92, 18, 16, 6]],
    ramps: [
      { pts: [[0, -87], [0, -55]], w: 13, h: [0, 6] },
      { pts: [[41.6, -24], [16.5, -9.5]], w: 11, h: [6, 12] },
      { pts: [[-33, -117], [-51.5, -98.5]], w: 11, h: [0, 6] },
    ],
    mesas: [[-72, -165, 18, 8, 7]],
    /* the short cut behind the outlook floods */
    hollows: [[-51, -65, 13, .55]],
    hills: [[112, -150, 20, 16, 3.8], [-46, -76, 40, 34, 2], [-120, -192, 66, 48, 2.4], [-172, -132, 48, 44, 2.4], [-38, -204, 46, 36, 2.2]],
    lakes: [[-117, -139, 16, 10]],
    roads: [
      { pts: [[0, -150], [0, -87], [0, -55], [7, -47], [20, -43], [34, -39], [44, -33], [46, -27], [41.6, -24], [16.5, -9.5], [0, 0]], w: 6 },
      { pts: [[0, -150], [55, -135], [91, -101], [116, -67], [133, -28], [145, 20], [130, 75]], w: 5 },
    ],
    forests: [[-117, -139, 25, .5], [116, -116, 16, .5], [150, -150, 20, .5]],
    towns: [[145, -84, 14, 5]],
    piles: [[-30, -178], [30, -178], [56, -97], [29, -56]],
    derricks: [[-26, -43]],
    yards: [[92, -53, 1], [74, -156, 0]],
    forts: [[0, -17]],
  },
  center: { plateaus: [[0, 0, 62, 62, 6], [0, 0, 27, 27, 12]], refineries: [[0, 0]] },
};
