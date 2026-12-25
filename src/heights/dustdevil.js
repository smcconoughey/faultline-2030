/* A canyon between two mesa shelves. The one refinery stands in the town at the crossing, as far from either base and
   under its guns; the outer lanes lead from one side's main ramp to the other side's back way, the middle one from
   main ramp to main ramp through the town. */
export const DUST = {
  id: 'dustdevil2', name: 'Dust Devil', players: 2, N: 176, biome: 'desert', sym: 2, seed: 11,
  desc: 'Both bases sit on high mesas, each with a wide ramp and a narrow back way. The only refinery lies between them in the canyon town, under four overlooks made for artillery and rockets.',
  sector: {
    starts: [[-112, -110]],
    plateaus: [
      [-116, -112, 74, 68, 9], [-150, -150, 60, 60, 9], [-92, -160, 50, 44, 9], [-160, -92, 44, 47, 9],
      [-48, 10, 19, 16, 8], [46, -100, 20, 16, 7.5],
    ],
    ramps: [
      { pts: [[-68, -81], [-26, -58]], w: 14, h: [9, 0] },
      { pts: [[-136, -58], [-140, -26]], w: 7, h: [9, 0] },
      { pts: [[-45, 2], [-38, -26]], w: 7, h: [8, 0] },
      { pts: [[36, -96], [9, -88]], w: 7, h: [7.5, 0] },
    ],
    mesas: [[74, -54, 24, 12, 9], [158, -158, 22, 20, 10], [168, -60, 12, 28, 8], [-160, -160, 15, 15, 8]],
    lakes: [[92, -96, 14, 10]],
    hills: [[150, -84, 42, 40, 2.4]],
    roads: [
      { pts: [[-112, -110], [-68, -81], [-32, -61], [-18, -47], [-8, -25], [0, 0]], w: 7 },
      { pts: [[-32, -61], [-14, -63], [2, -74], [12, -96], [20, -118], [38, -133], [64, -138], [92, -131], [113, -114], [124, -88], [131, -58], [138, -28], [140, 0], [140, 26], [136, 58], [127, 88], [112, 110]], w: 5 },
    ],
    forests: [[92, -96, 26, .5], [-156, 14, 16, .4]],
    towns: [[-116, 40, 16, 5]],
    piles: [[-142, -98], [-98, -142], [118, -138], [-88, 14]],
    derricks: [[-116, -6]],
    yards: [[-8, -112, 1]],
  },
  center: { towns: [[0, 0, 24, 9]], refineries: [[0, 0]] },
};
