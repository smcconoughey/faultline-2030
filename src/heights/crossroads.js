export const CROSS = {
    id: 'crossroads2', name: 'Crossroads', players: 4, N: 208, biome: 'temperate', sym: 4, seed: 31,
    desc: 'Four corners, one town. Every road leads through the market square in the middle.',
    sector: {
      starts: [[-150, -150]],
      mesas: [[-82, -84, 15, 15, 8], [-188, -40, 12, 22, 8]],
      lakes: [[0, -156, 22, 30], [-52, -26, 12, 9]],
      roads: [{ pts: [[-150, -150], [-118, -100], [-62, -62], [-24, -24], [0, 0]], w: 7 }, { pts: [[-150, -150], [-100, -150], [-46, -124], [-40, -96], [0, -92], [40, -96]], w: 5 }],
      forests: [[-116, -28, 26, .6], [-28, -128, 16, .55], [-170, -92, 16, .5], [-60, -150, 14, .5]],
      towns: [[-104, -124, 13, 4]],
      piles: [[-180, -136], [-136, -180], [-146, -72], [-26, -58]],
      derricks: [[-78, -132], [0, -116]],
      forts: [[-30, -57]],
    },
    center: { towns: [[0, 0, 34, 16]], derricks: [[0, 0]] },
  };
