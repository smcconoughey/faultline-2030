export const TRI = {
    id: 'tripoint2', name: 'Tripoint', players: 3, N: 208, biome: 'temperate', sym: 3, seed: 37,
    desc: 'Three bases on a ring road around a crossroads village. Ridges screen each neighbour until the last stretch.',
    sector: {
      starts: [[0, -150]],
      mesas: [[96, -52, 13, 24, 9], [-42, -76, 11, 8, 7], [-64, -192, 24, 8, 8]],
      lakes: [[-86, -124, 13, 9]],
      roads: [{ pts: [[0, -150], [-18, -104], [-8, -50], [0, 0]], w: 7 }, { pts: [[0, -150], [60, -136], [124, -96], [152, -30], [150, 30], [130, 75]], w: 5 }],
      forests: [[-86, -124, 26, .5], [44, -100, 14, .45], [150, -150, 20, .5]],
      towns: [[40, -56, 13, 5]],
      piles: [[-30, -178], [30, -178], [-52, -112], [16, -74]],
      derricks: [[74, -156], [-24, -40]],
    },
    center: { towns: [[0, 0, 24, 10]], derricks: [[0, 0]] },
  };
