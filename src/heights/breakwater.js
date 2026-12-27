/* A container port under two headlands. Each base stands 8 m over the terminal; one road drops into the stacked yard in
   the middle, round the landing pad there, one runs out along the quay of its own harbour basin, one goes round behind the yard to the other side's
   harbour. The harbours, with their cranes, tanks and refineries, lie on the flanks. The sector is the north-western side. */
const HEAD = 8;

export const BREAKWATER = {
  id: 'breakwater', name: 'Breakwater Terminal', players: 2, N: 176, biome: 'tropical', sym: 2, seed: 91, sea: 190, beach: -6, rows: 14, joints: true,
  homes: { at: [[-88, -147, 1.6]], kinds: ['lighthouse', 'crane'] },
  flood: 'the back roads to the harbours flood', desc: 'A container port under two headlands. The stacked yard between them is a maze for infantry round a landing pad. Quay roads run past both harbours to the two refineries, each as far from one base as from the other.',
  sector: {
    starts: [[-94, -112]],
    massifs: [{ pts: [[-220, -220], [-34, -220], [-28, -132], [-44, -92], [-92, -62], [-132, -58], [-220, -70]], h: HEAD }],
    ramps: [
      { pts: [[-56, -92], [-30, -60]], w: 14, h: [HEAD, 0] },
      { pts: [[-112, -72], [-112, -34]], w: 13, h: [HEAD, 0] },
      { pts: [[-40, -140], [-4, -142]], w: 13, h: [HEAD, 0] },
    ],
    docks: [[-161, 37, 30, 41]],
    marks: [[-138.6, 38, Math.PI / 2, 'ship']],
    /* the back road to the other side's harbour floods, and one gate of the yard */
    hollows: [[-88, 112, 17, .55], [-35, -4, 14, .55]],
    hills: [[-150, -106, 14, 12, 3], [-66, -146, 18, 12, 2.6], [40, -88, 20, 14, 3]],
    roads: [
      /* wheel tracks between the piles, the wells and the strongpoints */
      { pts: [[-3, -77], [-27, -59]], w: 3.6 }, { pts: [[5, -121], [5, -139]], w: 3.6 }, { pts: [[85, -79], [109, -79]], w: 3.6 },
      { pts: [[129, -115], [109, -97]], w: 3.6 }, { pts: [[-61, -75], [-51, -83]], w: 3.6 }, { pts: [[-35, -33], [-23, -39]], w: 3.6 },
      { pts: [[5, -121], [-1, -107], [-3, -77]], w: 3.6 }, { pts: [[-61, -75], [-61, -69], [-43, -51], [-41, -39], [-35, -33]], w: 3.6 },
      { pts: [[-94, -112], [-108, -126], [-117, -135], [-128, -128], [-133, -110], [-133, -84]], w: 3.6 }, { pts: [[-94, -112], [-80, -124], [-70, -130], [-52, -128], [-40, -140]], w: 3.6 },
      { pts: [[-94, -112], [-56, -92], [-30, -60], [-16, -30], [-18, -6], [-7, 17], [16, 30]], w: 7 },
      { pts: [[-94, -112], [-112, -72], [-112, -34], [-112, 30], [-112, 92]], w: 8 },
      { pts: [[-112, 92], [-70, 130], [4, 142], [40, 140], [94, 112]], w: 6 },
    ],
    forests: [[-150, -104, 14, .5], [-62, -150, 14, .5], [40, -90, 16, .5], [66, -66, 10, .45], [-60, 60, 12, .45], [26, -158, 12, .5], [68, -150, 9, .45], [24, 30, 8, .4]],
    towns: [[-78, 10, 14, 5, 'port'], [34, -122, 14, 5], [-84, 62, 11, 4, 'port'], [58, -44, 10, 4, 'port']],
    piles: [[-118, -138], [-70, -132], [-134, -80], [-4, -78]],
    derricks: [[4, -122], [84, -80]],
    refineries: [[-128, 114]],
    forts: [[-62, -76], [-36, -34]],
  },
  center: { towns: [[0, 0, 44, 30, 'port']], pads: [[0, 0]] },
};
