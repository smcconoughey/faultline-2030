/* A steel town at the bottom of its own opencast mine. The bases stand on the rim, 8 m up; a haul ramp leads from each
   to the terrace half way down, and from there four wide ramps between the bases and four narrow ones go on to the
   floor. The road round the rim is the quick way to a neighbour, under a slag heap with a strongpoint on top. */
const RIM = 8, STEP = 4;
const at = (r, deg) => { const a = (deg - 90) * Math.PI / 180; return [Math.round(r * Math.cos(a)), Math.round(r * Math.sin(a))]; };
/* the way in to the middle from a bearing */
const facing = deg => (deg + 90) * Math.PI / 180;

export const SLAGWORKS = {
  id: 'slagworks', name: 'Slagworks', players: 4, N: 208, biome: 'steppe', sym: 4, seed: 97, table: RIM, dry: 1.1,
  desc: 'A steel town at the bottom of its own opencast mine. The bases stand on the rim. The haul ramps lead down over a terrace to four refineries and a tank works that turns out tanks for its holder. Slag heaps between neighbours overlook the rim road and the pit.',
  sector: {
    starts: [[0, -158]],
    ramps: [
      { pts: [at(116, 0), at(88, 0)], w: 16, h: [RIM, STEP] },
      { pts: [at(82, 45), at(56, 45)], w: 15, h: [STEP, 0] },
      { pts: [at(81, 14), at(60, 17)], w: 8, h: [STEP, 0] },
    ],
    hills: [[...at(136, 45), 32, 32, 7.5], [...at(190, 24), 20, 15, 3.6], [...at(186, -24), 16, 14, 3]],
    mesas: [[...at(214, 45), 30, 12, 8]],
    lakes: [[...at(62, -27), 15, 9]],
    roads: [
      { pts: [[0, -158], at(116, 0), at(86, 0)], w: 7 },
      { pts: [0, 15, 30, 45, 60, 75, 90].map(d => at(86, d)), w: 6 },
      { pts: [at(86, 45), at(56, 45), at(30, 45), [0, 0]], w: 7 },
      { pts: [[0, -158], at(160, 22), at(176, 45), at(160, 68), at(158, 90)], w: 5 },
    ],
    forests: [[...at(196, -20), 15, .45], [...at(202, 34), 13, .45]],
    towns: [[...at(140, -26), 11, 4, 'industrial']],
    piles: [at(184, -9), at(184, 9), at(186, 33), at(88, 27), at(56, 27)],
    derricks: [at(152, 28), at(86, -30), at(196, 52)],
    refineries: [at(52, 0)],
    forts: [at(136, 45)],
  },
  center: { basins: [[0, 0, 101, 101, STEP], [0, 0, 74, 74, 0]], towns: [[0, 0, 66, 60, 'industrial']], armsworks: [[0, 0]],
    marks: [[...at(123, 22), facing(22), 'excavator'], [...at(123, 202), facing(202), 'excavator']] },
};
