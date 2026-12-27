/* Two bluffs over a river. Each side's four bases stand on its own bluff, 9 m over the bottom land, and four roads go
   down to four bridges. At the two inner crossings the river parts round an island with a refinery on it, as far from
   one side as from the other. Between the crossings the bluffs come close to the river: three strongpoints a side look
   down on the bridges. The sector is the western side. */
const BLUFF = 9;
const both = f => [f(-1), f(1)];

export const TWINFRONTS = {
  id: 'twinfronts', name: 'Twin Fronts', players: 8, N: 256, biome: 'steppe', sym: 2, seed: 83, teams: [1, 1, 1, 1, 2, 2, 2, 2], table: BLUFF, dry: 1.1, banks: 12, rows: 26, joints: true,
  homes: { at: [[-231, -180, 0], [-216, -98, .9], [-216, 98, -.9], [-231, 180, 0]], kinds: ['elevator', 'furnace', 'watertower', 'dish', 'plane', 'elevator', 'cooler', 'memorial'] },
  flood: 'the low road by the river floods', desc: 'Two bluffs face each other across a river, four bases on each. Four roads lead down to four crossings. The two in the middle run over an island each, and on the islands stand the only two refineries. Strongpoints on the bluffs look down on them. Built for 4 v 4.',
  sector: {
    starts: [[-196, -186], [-204, -64], [-204, 64], [-196, 186]],
    ramps: [
      ...both(s => ({ pts: [[-104, s * 182], [-62, s * 179]], w: 15, h: [BLUFF, 0] })),
      ...both(s => ({ pts: [[-112, s * 61], [-70, s * 60]], w: 15, h: [BLUFF, 0] })),
      /* footpaths beside the noses */
      ...both(s => ({ pts: [[-70, s * 128], [-52, s * 154]], w: 8, h: [BLUFF, 0] })), ...both(s => ({ pts: [[-78, s * 12], [-58, s * 30]], w: 8, h: [BLUFF, 0] })),
    ],
    mesas: [[-122, -124, 12, 18, 8], [-128, 0, 10, 20, 9], [-122, 124, 12, 18, 8], [-182, -236, 34, 9, 8], [-246, 0, 8, 30, 8], [-182, 236, 34, 9, 8], ...both(s => [-248, s * 62, 7, 16, 7])],
    /* the bottom land between two crossings floods */
    hollows: [...both(s => [-31, s * 119, 13, .55]), [-32, 0, 13, .55]],
    hills: [...both(s => [-162, s * 124, 18, 15, 3]), ...both(s => [-94, s * 104, 14, 12, 2.4]), ...both(s => [-60, s * 226, 20, 14, 2.6])],
    roads: [
      /* wheel tracks between the piles, the wells and the strongpoints */
      { pts: [[-133, -81], [-133, -63]], w: 3.6 }, { pts: [[-61, -199], [-61, -181]], w: 3.6 }, { pts: [[-73, -79], [-69, -75], [-69, -61]], w: 3.6 },
      { pts: [[135, -81], [135, -63]], w: 3.6 }, { pts: [[63, -199], [59, -195], [59, -181]], w: 3.6 }, { pts: [[75, -79], [99, -79], [103, -75], [103, -63]], w: 3.6 },
      { pts: [[-83, -121], [-87, -125], [-89, -143], [-97, -161], [-97, -179]], w: 3.6 },
      { pts: [[85, -121], [89, -143], [97, -161], [97, -179]], w: 3.6 }, { pts: [[-55, -117], [-35, -113]], w: 3.6 }, { pts: [[-57, 1], [-47, -7], [-37, -9]], w: 3.6 },
      { pts: [[57, -117], [49, -109], [42, -105]], w: 3.6 }, { pts: [[-91, 1], [-109, 19], [-109, 35], [-113, 39], [-115, 59]], w: 3.6 }, { pts: [[-83, -121], [-59, -121], [-55, -117]], w: 3.6 },
      { pts: [[85, -121], [61, -121], [57, -117]], w: 3.6 }, { pts: [[85, -121], [81, -101], [77, -97], [75, -79]], w: 3.6 }, { pts: [[-55, -117], [-53, -109], [-61, -95], [-61, -89], [-73, -79]], w: 3.6 },
      { pts: [[-57, 1], [-91, 1]], w: 3.6 },
      ...both(s => ({ pts: [[-196, s * 186], [-140, s * 185], [-104, s * 182], [-62, s * 179], [0, s * 176], [70, s * 180]], w: 6 })),
      ...both(s => ({ pts: [[-204, s * 64], [-150, s * 62], [-112, s * 61], [-70, s * 60], [0, s * 58], [80, s * 60]], w: 6 })),
      ...both(s => ({ pts: [[-196, s * 186], [-212, s * 198], [-225, s * 204]], w: 3.6 })), ...both(s => ({ pts: [[-196, s * 186], [-182, s * 200], [-167, s * 210]], w: 3.6 })),
      ...both(s => ({ pts: [[-204, s * 64], [-220, s * 74], [-231, s * 83]], w: 3.6 })), ...both(s => ({ pts: [[-204, s * 64], [-220, s * 52], [-231, s * 41]], w: 3.6 })),
      { pts: [[-150, -186], [-154, -124], [-152, -62], [-156, 0], [-152, 62], [-154, 124], [-150, 186]], w: 5 },
      { pts: [[-46, -178], [-34, -120], [-54, -84], [-56, -60], [-50, -30], [-34, 0], [-50, 30], [-56, 60], [-54, 84], [-34, 120], [-46, 178]], w: 5 },
    ],
    forests: [...both(s => [-100, s * 232, 16, .5]), ...both(s => [-176, s * 126, 13, .5]), [-150, 26, 12, .5], ...both(s => [-3, s * 82, 8, .4]), ...both(s => [-30, s * 214, 12, .45]), ...both(s => [42, s * 140, 11, .5])],
    towns: [...both(s => [-126, s * 176, 22, 7]), ...both(s => [-132, s * 60, 20, 6]), ...both(s => [-98, s * 30, 12, 4]), ...both(s => [-60, s * 86, 18, 6]), ...both(s => [-46, s * 172, 14, 4])],
    piles: [...both(s => [-226, s * 206]), ...both(s => [-166, s * 212]), ...both(s => [-232, s * 84]), ...both(s => [-232, s * 40]), ...both(s => [-134, s * 82]), ...both(s => [-62, s * 200]), ...both(s => [-74, s * 80])],
    derricks: [...both(s => [-24, s * 164]), ...both(s => [-84, s * 122])],
    forts: [...both(s => [-56, s * 118]), [-58, 0]],
    marks: [[-92, 0, 0, 'memorial']],
  },
  center: {
    valleys: [{ pts: [[8, -270], [-6, -180], [6, -120], [-4, -58], [0, 0], [4, 58], [-6, 120], [6, 180], [-8, 270]], w: [140, 140, 82, 156, 84, 156, 82, 140, 140], h: 0 }],
    /* two arms round each island */
    rivers: [{ pts: [[8, -270], [-6, -180], [6, -120], [2, -104]], w: 22 }, { pts: [[0, -4], [0, 4]], w: 22 }, { pts: [[-2, 104], [-6, 120], [6, 180], [-8, 270]], w: 22 },
      ...both(s => ({ pts: [[-2 * s, s * 104], [-22, s * 86], [-30, s * 66], [-30, s * 40], [-20, s * 20], [0, s * 4]], w: 15 })), ...both(s => ({ pts: [[-2 * s, s * 104], [22, s * 86], [30, s * 66], [30, s * 40], [20, s * 20], [0, s * 4]], w: 15 }))],
    refineries: [[0, -44], [0, 44]],
  },
};
