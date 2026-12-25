/* Death Valley: eight bases on high spurs, two to a side, around a sunken basin. The Amargosa runs along the bottom
   from edge to edge and parts around an island in the middle; most of the oil lies on its banks. Three levels:
   spurs (15), desert between them (8), basin and river canyon (0). The sector is the north half. */
const BASE = 15, DESERT = 8;
const both = f => [f(-1), f(1)];

export const VALLEY = {
  id: 'deathvalley', name: 'Death Valley', players: 8, N: 352, biome: 'desert', sym: 2, seed: 173, table: DESERT, desktop: true, banks: 16, salt: true,
  desc: 'Eight bases on high ground around a deep basin. A river runs through the bottom and parts around an island with a heavy battery on it. Two short bridges lead there, two long ones past it, and most of the oil on the map lies within its reach.',
  sector: {
    starts: [[-118, -264], [118, -264], [-274, -104], [274, -104]],
    plateaus: [
      ...both(s => [s * 118, -266, 66, 74, BASE]), ...both(s => [s * 276, -106, 70, 62, BASE]),
    ],
    basins: [...both(s => [s * 122, -84, 64, 60, 0]), ...both(s => [s * 62, -84, 54, 44, 0])],
    ramps: [
      /* front ways, from each spur straight into the basin */
      ...both(s => ({ pts: [[s * 113, -200], [s * 106, -128]], w: 16, h: [BASE, 0] })),
      ...both(s => ({ pts: [[s * 216, -94], [s * 146, -80]], w: 16, h: [BASE, 0] })),
      /* side ways down to the desert */
      ...both(s => ({ pts: [[s * 176, -276], [s * 216, -276]], w: 13, h: [BASE, DESERT] })),
      ...both(s => ({ pts: [[s * 60, -272], [s * 22, -272]], w: 13, h: [BASE, DESERT] })),
      ...both(s => ({ pts: [[s * 280, -152], [s * 280, -190]], w: 13, h: [BASE, DESERT] })),
      /* steep path from the outer spurs into the canyon */
      ...both(s => ({ pts: [[s * 240, -56], [s * 196, -26]], w: 10, h: [BASE, 0] })),
      /* desert to basin: the corners and the middle of each long side */
      ...both(s => ({ pts: [[s * 204, -184], [s * 156, -124]], w: 15, h: [DESERT, 0] })),
      { pts: [[0, -176], [0, -108]], w: 15, h: [DESERT, 0] },
    ],
    mesas: [
      ...both(s => [s * 326, -322, 26, 28, 12]), ...both(s => [s * 338, -258, 14, 30, 10]), ...both(s => [s * 258, -340, 30, 12, 10]),
      [0, -342, 34, 10, 9],
    ],
    hills: [...both(s => [s * 236, -226, 16, 13, 2.2]), [30, -214, 13, 12, 2], ...both(s => [s * 92, -100, 13, 9, 1.6])],
    roads: [
      ...both(s => ({ pts: [[s * 118, -264], [s * 113, -200], [s * 106, -128], [s * 112, -92], [s * 134, -62]], w: 6 })),
      ...both(s => ({ pts: [[s * 274, -104], [s * 216, -94], [s * 146, -80], [s * 134, -62]], w: 6 })),
      ...both(s => ({ pts: [[s * 118, -264], [s * 176, -276], [s * 216, -276], [s * 262, -248], [s * 280, -190], [s * 280, -152], [s * 274, -104]], w: 5 })),
      { pts: [[-118, -264], [-60, -272], [-22, -272], [0, -262], [22, -272], [60, -272], [118, -264]], w: 5 },
      { pts: [[0, -262], [0, -176], [0, -108], [-8, -78], [-8, -8]], w: 5 },
      ...both(s => ({ pts: [[s * 134, -62], [s * 60, -74], [s * 8 - 8, -78]], w: 5 })),
    ],
    forests: [...both(s => [s * 238, -304, 14, .3]), ...both(s => [s * 312, -218, 13, .3]), [-26, -306, 14, .35], ...both(s => [s * 66, -340, 10, .3])],
    towns: [...both(s => [s * 214, -232, 11, 3])],
    piles: [
      ...both(s => [s * 96, -304]), ...both(s => [s * 144, -304]), ...both(s => [s * 312, -128]), ...both(s => [s * 312, -80]),
      ...both(s => [s * 92, -50]), ...both(s => [s * 162, -58]), ...both(s => [s * 34, -246]),
    ],
    derricks: [
      ...both(s => [s * 112, -44]), ...both(s => [s * 32, -58]), ...both(s => [s * 158, -108]), ...both(s => [s * 246, -290]), [18, -232],
    ],
    refineries: [...both(s => [s * 74, -60])],
    forts: [...both(s => [s * 30, -140])],
    marks: [[-38, -206, 0, 'headframe']],
    pads: [...both(s => [s * 128, -100])], // canyon floor, between the ramps of two neighbours
  },
  level: [[-38, -206, 18], [38, 206, 18]],
  center: {
    basins: [[0, 0, 190, 112, 0]],
    valleys: [
      { pts: [[-372, -14], [-300, -4], [-230, 8], [-160, 4]], w: 74, h: 0 },
      { pts: [[372, 14], [300, 4], [230, -8], [160, -4]], w: 74, h: 0 },
    ],
    rivers: [
      { pts: [[-372, -14], [-300, -4], [-230, 8], [-160, 4], [-104, 0], [-70, -12], [-34, -36], [0, -41], [34, -36], [70, -12], [104, 0]], w: 22 },
      { pts: [[372, 14], [300, 4], [230, -8], [160, -4], [104, 0], [70, 12], [34, 36], [0, 41], [-34, 36], [-70, 12], [-104, 0]], w: 22 },
    ],
    refineries: [[-32, 0], [32, 0]],
    /* a heavy battery on the island, as far from every base as it gets */
    heavyguns: [[0, 0]],
    /* the two long bridges */
    roads: [{ pts: [[-134, -62], [-132, 0], [-134, 62]], w: 6 }, { pts: [[134, -62], [132, 0], [134, 62]], w: 6 }],
  },
};
