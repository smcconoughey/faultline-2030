/* Two bluffs over a river. Each side's four bases stand on its own bluff, 9 m over the bottom land, and four roads go
   down to four bridges. Between the crossings the bluffs come close to the river: three strongpoints a side look down
   on the bridges and the oil. The sector is the western side. */
const BLUFF = 9;
const both = f => [f(-1), f(1)];

export const TWINFRONTS = {
  id: 'twinfronts', name: 'Twin Fronts', players: 8, N: 256, biome: 'steppe', sym: 2, seed: 83, teams: [1, 1, 1, 1, 2, 2, 2, 2], table: BLUFF, dry: 1.1, banks: 12,
  desc: 'Two bluffs face each other across a river, four bases on each. Four roads lead down to four bridges, with the refineries and most of the oil on the low ground between them. Strongpoints on the bluffs command the crossings. Built for 4 v 4.',
  sector: {
    starts: [[-196, -186], [-204, -64], [-204, 64], [-196, 186]],
    ramps: [
      ...both(s => ({ pts: [[-104, s * 182], [-62, s * 179]], w: 15, h: [BLUFF, 0] })),
      ...both(s => ({ pts: [[-112, s * 61], [-70, s * 60]], w: 15, h: [BLUFF, 0] })),
      /* footpaths beside the noses */
      ...both(s => ({ pts: [[-70, s * 128], [-52, s * 154]], w: 8, h: [BLUFF, 0] })), ...both(s => ({ pts: [[-78, s * 12], [-58, s * 30]], w: 8, h: [BLUFF, 0] })),
    ],
    mesas: [[-122, -124, 12, 18, 8], [-128, 0, 10, 20, 9], [-122, 124, 12, 18, 8], [-150, -246, 40, 8, 8], [-246, 0, 8, 30, 8], [-150, 246, 40, 8, 8]],
    hills: [...both(s => [-162, s * 124, 18, 15, 3]), ...both(s => [-94, s * 104, 14, 12, 2.4]), ...both(s => [-60, s * 226, 20, 14, 2.6])],
    roads: [
      ...both(s => ({ pts: [[-196, s * 186], [-140, s * 185], [-104, s * 182], [-62, s * 179], [0, s * 176], [70, s * 180]], w: 6 })),
      ...both(s => ({ pts: [[-204, s * 64], [-150, s * 62], [-112, s * 61], [-70, s * 60], [0, s * 58], [80, s * 60]], w: 6 })),
      { pts: [[-150, -186], [-154, -124], [-152, -62], [-156, 0], [-152, 62], [-154, 124], [-150, 186]], w: 5 },
      { pts: [[-46, -178], [-32, -120], [-46, -60], [-34, 0], [-46, 60], [-32, 120], [-46, 178]], w: 5 },
    ],
    forests: [...both(s => [-100, s * 232, 16, .5]), ...both(s => [-176, s * 126, 13, .5]), [-150, 26, 12, .5], ...both(s => [-28, s * 30, 9, .4]), ...both(s => [-30, s * 214, 12, .45])],
    towns: [...both(s => [-126, s * 152, 12, 4]), ...both(s => [-98, s * 30, 12, 4]), ...both(s => [-50, s * 82, 9, 3])],
    piles: [...both(s => [-226, s * 206]), ...both(s => [-170, s * 216]), ...both(s => [-232, s * 84]), ...both(s => [-232, s * 40]), ...both(s => [-134, s * 82]), ...both(s => [-62, s * 200]), ...both(s => [-74, s * 80])],
    derricks: [...both(s => [-118, s * 200]), ...both(s => [-24, s * 164]), ...both(s => [-24, s * 72]), ...both(s => [-84, s * 122])],
    refineries: [...both(s => [-50, s * 40])],
    forts: [...both(s => [-56, s * 118]), [-58, 0]],
    marks: [[-92, 0, 0, 'memorial']],
  },
  center: {
    valleys: [{ pts: [[8, -270], [-6, -180], [6, -120], [-4, -58], [0, 0], [4, 58], [-6, 120], [6, 180], [-8, 270]], w: [140, 140, 82, 156, 84, 156, 82, 140, 140], h: 0 }],
    rivers: [{ pts: [[8, -270], [-6, -180], [6, -120], [-4, -58], [0, 0], [4, 58], [-6, 120], [6, 180], [-8, 270]], w: 22 }],
  },
};
