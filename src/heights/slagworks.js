/* A steel town at the bottom of its own opencast mine, round the one refinery everybody wants. The bases stand on the
   rim, 8 m up, and from each the main road runs straight down two ramps to its gate. A wide ramp between every two
   bases is the way round into the flank. The road along the rim is the quick way to a neighbour, under a slag heap with
   a strongpoint on top. */
const RIM = 8, STEP = 4;
const at = (r, deg) => { const a = (deg - 90) * Math.PI / 180; return [Math.round(r * Math.cos(a)), Math.round(r * Math.sin(a))]; };
/* the way in to the middle from a bearing */
const facing = deg => (deg + 90) * Math.PI / 180;

export const SLAGWORKS = {
  id: 'slagworks', name: 'Slagworks', players: 4, N: 208, biome: 'steppe', sym: 4, seed: 97, table: RIM, dry: 1.1, rows: 15, joints: true,
  homes: { at: [[25, -133, 2.4]], kinds: ['furnace', 'watertower', 'cooler', 'elevator'] },
  desc: 'A steel town at the bottom of its own opencast mine, and in the middle of it the only refinery. The road from every base runs straight down to it over two ramps; the ramps between neighbours lead into its flanks. Slag heaps overlook the rim road and the pit.',
  sector: {
    starts: [[0, -158]],
    ramps: [
      { pts: [at(116, 0), at(88, 0)], w: 16, h: [RIM, STEP] },
      { pts: [at(79, 0), at(50, 0)], w: 16, h: [STEP, 0] },
      { pts: [at(82, 45), at(56, 45)], w: 15, h: [STEP, 0] },
    ],
    hills: [[...at(136, 45), 32, 32, 7.5], [...at(190, 24), 20, 15, 3.6], [...at(186, -24), 16, 14, 3]],
    mesas: [[2, -201, 23, 7, 7], [...at(214, 45), 30, 12, 8]],
    lakes: [[...at(62, -24), 13, 8]],
    roads: [
      { pts: [[0, -158], [0, -13]], w: 7 },
      { pts: [0, 15, 30, 45, 60, 75, 90].map(d => at(86, d)), w: 6 },
      { pts: [0, 15, 30, 45, 60, 75, 90].map(d => at(33, d)), w: 6 },
      { pts: [at(86, 45), at(56, 45), at(33, 45)], w: 6 },
      { pts: [[0, -158], at(160, 22), at(176, 45), at(160, 68), at(158, 90)], w: 5 },
      /* wheel tracks to the piles, the wells and the strongpoints */
      { pts: [[0, -158], [14, -170], [28, -180]], w: 3.6 }, { pts: [[0, -158], [-14, -170], [-28, -180], [-50, -191], [-80, -192], [-108, -176], [-121, -154]], w: 3.6 },
      { pts: [[-121, -154], [-111, -141], [-109, -131]], w: 3.6 }, { pts: [[-97, -95], [-97, -125], [-101, -131]], w: 3.6 }, { pts: [[120, -146], [113, -131]], w: 3.6 },
      { pts: [[97, -95], [72, -102], [63, -122], [57, -147]], w: 3.6 }, { pts: [at(86, -30), at(86, -18)], w: 3.6 },
    ],
    forests: [[...at(196, -20), 15, .45], [...at(202, 34), 13, .45], [...at(220, 53), 16, .5]],
    towns: [[...at(140, -26), 11, 4, 'industrial'], [...at(160, 30), 22, 7], [...at(86, 62), 16, 4, 'industrial']],
    piles: [at(184, -9), at(184, 9), at(190, 39), at(88, 27)],
    derricks: [at(86, -30), at(196, 52)],
    forts: [at(136, 45)],
  },
  center: { basins: [[0, 0, 101, 101, STEP], [0, 0, 74, 74, 0]], towns: [[0, 0, 60, 60, 'industrial']], refineries: [[0, 0]],
    marks: [[...at(123, 22), facing(22), 'excavator'], [...at(123, 202), facing(202), 'excavator']] },
};
