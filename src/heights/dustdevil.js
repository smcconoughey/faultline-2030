export const DUST = {
    id: 'dustdevil2', name: 'Dust Devil', players: 2, N: 160, biome: 'desert', sym: 2, seed: 11,
    desc: 'Two bases at opposite ends of a canyon pass. Mesas split the middle into three lanes.',
    sector: {
      starts: [[-108, -108]],
      plateaus: [[-108, -108, 60, 60, 9]],
      ramps: [{ pts: [[-72, -72], [-38, -38]], w: 14, h: [9, 0] }],
      mesas: [[-34, 30, 24, 15, 9], [-126, 14, 12, 30, 8], [16, -128, 34, 11, 8], [-150, -150, 16, 16, 10], [-78, -22, 10, 8, 7]],
      lakes: [[-64, 88, 15, 10]],
      roads: [{ pts: [[-108, -108], [-70, -74], [-30, -30], [0, 0]], w: 7 }, { pts: [[-108, -108], [-128, -50], [-112, 40], [-64, 112], [20, 128], [108, 108]], w: 5 }],
      forests: [[-64, 88, 30, .5], [-20, -84, 18, .3]],
      towns: [[-104, 62, 20, 7]],
      piles: [[-136, -96], [-96, -136], [-120, 96], [-22, -52]],
      derricks: [[-86, 44], [-146, -12]],
    },
    center: { towns: [[0, 0, 24, 9]], derricks: [[0, 0]] },
  };
