/* Death Valley: eight camps on a high desert plain round a sunken salt flat, a moustache of a trench between
   every two. Points are written as [metres from the centre, metres across] on the line at `deg`. */
const at = (deg, r, t = 0) => { const a = deg * Math.PI / 180, c = Math.cos(a), s = Math.sin(a); return [Math.round((r * c - t * s) * 10) / 10, Math.round((r * s + t * c) * 10) / 10]; };
const line = (deg, ...pts) => pts.map(p => at(deg, ...p));
const PLAIN = 9, HIGH = 15, A = 22.5, B = 67.5;

/* one trench: a refinery under the nose, two thick halves, both tips curled towards the same neighbour */
const HALF = [[34, -10, 35], [62, -5, 27], [79, 12, 17], [83, 30, 12]];
const trench = (deg, r) => ({ pts: [...[...HALF].reverse().map(p => at(deg, r - p[0], p[1])), at(deg, r, 4), ...HALF.map(p => at(deg, r + p[0], p[1]))], w: [12, 17, 27, 35, 26, 35, 27, 17, 12], h: 0 });
const ways = (deg, r) => [
  { pts: line(deg, [r - 83, 26], [r - 70, 64]), w: 10, h: [0, PLAIN] },
  { pts: line(deg, [r + 83, 26], [r + 80, 66]), w: 10, h: [0, PLAIN] },
  { pts: line(deg, [r + 2, 15], [r + 8, 54]), w: 13, h: [0, PLAIN] },
  { pts: line(deg, [r + 2, -10], [r + 8, -50]), w: 13, h: [0, PLAIN] },
];
const SIDE = 232, CORNER = 262;
const each = f => [f(A), f(B)];

export const VALLEY = {
  id: 'deathvalley', name: 'Death Valley', players: 8, N: 352, biome: 'desert', sym: 4, seed: 173, table: PLAIN, desktop: true,
  desc: 'Eight camps on a high plain round a sunken salt flat full of oil. Between neighbours lies a curved trench with a refinery at its heart: go through it, hold its rim, or take the long way round.',
  sector: {
    starts: each(d => at(d, 285)),
    valleys: [trench(0, SIDE), trench(45, CORNER)],
    basins: [[...at(0, SIDE + 1, 3), 21, 21, 0], [...at(45, CORNER + 1, 3), 21, 21, 0]],
    plateaus: [[...at(45, 121), 17, 17, HIGH], [...at(45, 412), 32, 32, HIGH]],
    ramps: [
      ...ways(0, SIDE), ...ways(45, CORNER),
      ...each(d => ({ pts: line(d, [140], [84]), w: 17, h: [PLAIN, 0] })),
      { pts: line(45, [152, 36], [127, 10]), w: 8, h: [PLAIN, HIGH] }, { pts: line(45, [152, -36], [127, -10]), w: 8, h: [PLAIN, HIGH] },
      { pts: line(45, [366], [394]), w: 12, h: [PLAIN, HIGH] },
    ],
    mesas: [[335, 112, 8, 28, 10], [112, 335, 28, 8, 10], [...at(45, 462), 28, 28, 14], [...at(45, 454, 36), 18, 18, 12], [...at(45, 454, -36), 18, 18, 12], [...at(45, 428, 50), 17, 17, 11], [...at(45, 428, -50), 17, 17, 11]],
    hills: [[...at(0, 176, -44), 18, 11, 2.2], [...at(90, 176, 44), 11, 18, 2.2], [...at(0, 190, 74), 14, 11, 2.3], [...at(45, 212, 40), 14, 14, 2], [...at(45, 212, -40), 14, 14, 2]],
    roads: [
      ...each(d => ({ pts: line(d, [285], [215], [140], [84], [27]), w: 7 })),
      { pts: [at(A, 285), ...line(0, [SIDE + 8, 54], [SIDE + 2, 15], [SIDE + 2, -10], [SIDE + 8, -50]), at(-A, 285)], w: 5 },
      { pts: [at(A, 285), ...line(45, [CORNER + 8, -50], [CORNER + 2, -10], [CORNER + 2, 15], [CORNER + 8, 54]), at(B, 285)], w: 5 },
      { pts: [at(-A, 150), at(-11, 128), at(0, 121), at(11, 128), at(A, 150), at(34, 157), at(45, 159), at(56, 157), at(B, 150)], w: 6 },
      { pts: [at(-A, 27), at(0, 27), at(A, 27), at(45, 27), at(B, 27)], w: 5 },
    ],
    forests: [[...at(0, 324, 0), 9, .3], [...at(45, 360, 40), 12, .35], [...at(45, 360, -40), 12, .35]],
    towns: [[...at(0, 206, -50), 10, 2], [...at(45, 206, -50), 10, 2]],
    piles: [
      ...each(d => at(d, 314, 21)), ...each(d => at(d, 314, -21)), at(A, 254, 27), at(B, 254, -27),
      at(0, SIDE - 40, -9), at(45, CORNER - 40, -9), at(45, 358, 62), at(45, 358, -62),
    ],
    derricks: [at(0, SIDE + 42, -9), at(45, CORNER + 42, -9), at(45, 66), at(45, 420, -16), at(0, 76)],
    refineries: [at(0, SIDE + 1, 3), at(45, CORNER + 1, 3), at(0, 49), at(45, 414, 6)],
    forts: [at(45, 113)],
  },
  center: { basins: [[0, 0, 95, 95, 0]], towns: [[0, 0, 17, 5, 'industrial']] },
};
