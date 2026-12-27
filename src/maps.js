import { CS } from './data.js';
import { WAKE_COAST } from './coasts/wake.js';
import { SF } from './sanfrancisco.js';
import { DUST } from './heights/dustdevil.js';
import { TRI } from './heights/tripoint.js';
import { CROSS } from './heights/crossroads.js';
import { VALLEY } from './heights/deathvalley.js';
import { STARFALL } from './heights/starfall.js';
import { SIXWINDS } from './heights/sixwinds.js';
import { SLAGWORKS } from './heights/slagworks.js';
import { TWINFRONTS } from './heights/twinfronts.js';
import { ATOLL } from './heights/atoll.js';
import { BREAKWATER } from './heights/breakwater.js';
import { FALKENJOCH, inPlot } from './heights/falkenjoch.js';
import { PANAMA } from './heights/panama.js';
import { digHollows } from './hollows.js';
import { crashes, crashFree, crashLand } from './heights/crash.js';
import { TAU, lerp, clamp, sstep, fbm, vnoise, hash2, polyDist, segDist, rot2, mkRng, hyp } from './util.js';

export const BIOMES = {
  desert: {
    name: 'Desert', amp: 3.2, base: [201, 170, 120], alt: [176, 138, 92], rock: [142, 104, 76], road: [72, 70, 68], pad: [150, 140, 124],
    shallow: [70, 150, 150], deep: [22, 78, 100], sky: [0xbfd3e0, 0xe8d6b0], fog: 0xdccdb0, sun: 0xfff0d0, sunI: 3.1, hemi: [0xd9e6ff, 0x8a6a45], ambI: .95,
    trees: [['palm', 3], ['scrub', 5], ['dead', 1]], scatter: .0025, civ: 'adobe', grass: [150, 140, 84], tex: { base: 'dense_sand', alt: 'dry_ground_01', rock: 'cliff_side', grass: 'withered_grass' },
  },
  temperate: {
    name: 'Temperate', amp: 3.4, base: [96, 124, 62], alt: [122, 112, 74], rock: [112, 108, 100], road: [64, 64, 66], pad: [128, 124, 114],
    shallow: [58, 120, 128], deep: [20, 60, 84], sky: [0x9fc0e0, 0xd8e4ea], fog: 0xc4d3da, sun: 0xfff2dc, sunI: 2.9, hemi: [0xd4e6ff, 0x51452f], ambI: 1.0,
    trees: [['oak', 5], ['pine', 3], ['birch', 1]], scatter: .004, civ: 'town', grass: [86, 130, 58], tex: { base: 'leafy_grass', alt: 'dirt', rock: 'rock_face_03', grass: 'forrest_ground_01' },
  },
  winter: {
    name: 'Winter', amp: 3.0, base: [226, 232, 238], alt: [168, 174, 178], rock: [104, 108, 116], road: [78, 80, 84], pad: [176, 180, 184],
    shallow: [150, 190, 204], deep: [60, 104, 130], sky: [0xb8c8d8, 0xe6edf2], fog: 0xd6e0e8, sun: 0xfff4ea, sunI: 2.6, hemi: [0xe4f0ff, 0x6a7280], ambI: 1.15,
    trees: [['snowpine', 6], ['dead', 1]], scatter: .0035, civ: 'town', grass: [200, 208, 214], ice: true, tex: { base: 'snow_02', alt: 'dry_ground_01', rock: 'rock_face_03', grass: 'snow_02' },
  },
  tropical: {
    name: 'Tropical', amp: 2.6, base: [88, 138, 66], alt: [224, 204, 150], rock: [120, 112, 98], road: [74, 74, 76], pad: [160, 157, 148],
    shallow: [64, 196, 190], deep: [14, 92, 140], sky: [0x86c2ee, 0xdcefe8], fog: 0xbfe0e6, sun: 0xfff6dc, sunI: 3.2, hemi: [0xd0ecff, 0x5a6a3a], ambI: 1.0,
    trees: [['palm', 6], ['jungle', 4]], scatter: .006, civ: 'resort', grass: [80, 150, 70], tex: { base: 'leafy_grass', alt: 'dense_sand', rock: 'rock_face_03', grass: 'forrest_ground_01' },
  },
  steppe: {
    name: 'Steppe', amp: 2.8, base: [168, 158, 86], alt: [136, 122, 76], rock: [120, 110, 96], road: [70, 68, 66], pad: [146, 138, 118],
    shallow: [72, 126, 138], deep: [26, 66, 92], sky: [0xa8c4de, 0xf0dcb8], fog: 0xdcd2b4, sun: 0xffe8c4, sunI: 3.0, hemi: [0xdce8ff, 0x6b5a34], ambI: .95,
    trees: [['birch', 3], ['oak', 2], ['scrub', 3]], scatter: .002, civ: 'town', grass: [176, 170, 90], tex: { base: 'withered_grass', alt: 'dirt', rock: 'rock_face_03', grass: 'leafy_grass' },
  },
};

/* Feature lists are written for one sector and rotated `sym` times around the centre; `center` features are placed once. */
export const MAPS = [
  {
    id: 'dustdevil', name: 'Dust Devil', players: 2, N: 160, biome: 'desert', sym: 2, seed: 11,
    desc: 'Two bases at opposite ends of a canyon pass. Mesas split the middle into three lanes.',
    sector: {
      starts: [[-108, -108]],
      mesas: [[-34, 30, 24, 15, 9], [-126, 14, 12, 30, 8], [16, -128, 34, 11, 8], [-150, -150, 16, 16, 10], [-78, -22, 10, 8, 7]],
      lakes: [[-64, 88, 15, 10]],
      roads: [{ pts: [[-108, -108], [-70, -74], [-30, -30], [0, 0]], w: 7 }, { pts: [[-108, -108], [-128, -50], [-112, 40], [-64, 112], [20, 128], [108, 108]], w: 5 }],
      forests: [[-64, 88, 30, .5], [-20, -84, 18, .3]],
      towns: [[-104, 62, 20, 7]],
      piles: [[-136, -96], [-96, -136], [-120, 96], [-22, -52]],
      derricks: [[-86, 44], [-146, -12]],
    },
    center: { towns: [[0, 0, 24, 9]], derricks: [[0, 0]] },
  },
  {
    id: 'frostline', name: 'Frostline', players: 2, N: 176, biome: 'winter', sym: 2, seed: 23,
    desc: 'A frozen river cuts the map in half. Three bridges are the only way across.',
    sector: {
      starts: [[0, -128]],
      mesas: [[-56, -40, 16, 10, 7], [-150, -100, 16, 30, 9], [-158, 30, 12, 18, 8], [60, -62, 12, 9, 6]],
      roads: [{ pts: [[0, -128], [-56, -108], [-100, -64], [-104, 0], [-100, 64], [-56, 108], [0, 128]], w: 6 }, { pts: [[0, -128], [0, -60], [0, 0]], w: 7 }],
      forests: [[-128, -40, 26, .6], [44, -110, 22, .5], [-40, -74, 16, .45], [100, -30, 20, .5]],
      towns: [[-82, -26, 16, 6], [30, -36, 14, 5]],
      piles: [[-34, -148], [34, -148], [-128, -72], [18, -24]],
      derricks: [[-118, -22], [56, -24]],
    },
    center: { rivers: [{ pts: [[-190, -26], [-130, 4], [-70, -10], [0, 0], [70, 10], [130, -4], [190, 26]], w: 20 }] },
  },
  {
    id: 'crossroads', name: 'Crossroads', players: 4, N: 208, biome: 'temperate', sym: 4, seed: 31,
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
  },
  {
    id: 'tripoint', name: 'Tripoint', players: 3, N: 208, biome: 'temperate', sym: 3, seed: 37,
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
  },
  {
    id: 'whiteout', name: 'Whiteout Pass', players: 4, N: 208, biome: 'winter', sym: 2, seed: 43, teams: [1, 1, 2, 2],
    desc: 'Two allied bases a side and a mountain wall between them. Two passes and the long way round. Built for 2 v 2.',
    sector: {
      starts: [[-150, -70], [-150, 70]],
      mesas: [[-198, 0, 8, 28, 8], [-84, 0, 9, 15, 7], [-120, -184, 30, 8, 8]],
      lakes: [[-104, -140, 15, 9]],
      roads: [
        { pts: [[-150, -70], [-84, -56], [0, -50]], w: 7 }, { pts: [[-150, 70], [-84, 56], [0, 50]], w: 7 },
        { pts: [[-150, -70], [-162, 0], [-150, 70]], w: 5 }, { pts: [[-150, 70], [-110, 130], [-50, 170], [0, 178], [50, 170]], w: 5 },
      ],
      forests: [[-104, -140, 26, .5], [-60, 118, 18, .5], [-190, -140, 14, .5], [-30, 0, 12, .45]],
      towns: [[-44, -104, 12, 4]],
      piles: [[-182, -92], [-178, -44], [-182, 92], [-178, 44], [-112, -22], [-112, 22]],
      derricks: [[-128, 0], [-32, -26], [-32, 80]],
    },
    center: { mesas: [[0, -112, 12, 38, 10], [0, 112, 12, 38, 10], [0, 0, 10, 24, 9]], marks: [[1, 0, 0, 'radome']] },
  },
  {
    id: 'circuit', name: 'Iron Circuit', players: 8, N: 256, biome: 'temperate', sym: 8, seed: 71,
    flood: 'the road past the lake floods', desc: 'Eight bases on a ring road around a city that lives on microchips. The great plant in the middle makes twice as much as the three outside it, and nobody has one to himself. Chips buy robots and smart missiles found on no other map.',
    sector: {
      starts: [[0, -206]],
      mesas: [[78, -188, 9, 22, 9], [36, -104, 9, 12, 7]],
      lakes: [[62, -150, 10, 15]],
      hollows: [[47, -123, 23, .5]],
      roads: [{ pts: [[0, -206], [0, -160], [0, -134], [0, -60], [0, 0]], w: 7 }, { pts: [[0, -134], [51, -124], [95, -95]], w: 6 }],
      forests: [[-40, -170, 14, .55], [44, -226, 14, .5], [24, -80, 10, .5], [62, -150, 20, .4]],
      towns: [[20, -134, 10, 3]],
      piles: [[-26, -230], [26, -230], [-30, -150], [0, -84]],
      derricks: [[40, -164], [-18, -100]],
      marks: [[36, -104, 0, 'cooler']],
    },
    center: { towns: [[0, 0, 46, 26]], fabs: [[0, 0, 2], [28, -68], [34, 81], [-65, 27]] },
  },
  {
    id: 'serpent', name: 'Serpent Pass', players: 2, N: 192, biome: 'desert', sym: 2, seed: 103,
    desc: 'A highway snakes through a canyon under a plateau that out-ranges everything on the road. The other way round is a gorge one tank wide. Both refineries are a long drive from home.',
    sector: {
      starts: [[-140, -30]],
      mesas: [[-70, -14, 26, 11, 10], [-84, 64, 30, 12, 10], [-84, 110, 30, 14, 10], [-70, 152, 56, 30, 11], [-70, -152, 52, 28, 11]],
      hills: [[-62, -76, 44, 19, 7], [-30, 34, 17, 17, 5.5]],
      lakes: [[-162, -122, 10, 8]],
      roads: [{ pts: [[-140, -30], [-104, -52], [-60, -44], [-26, -6], [0, 0]], w: 8 }, { pts: [[-140, -30], [-138, 28], [-120, 72], [-86, 85], [-44, 85], [0, 106]], w: 4.5 }],
      forests: [[-162, -122, 18, .5], [-66, 26, 10, .3], [34, -92, 12, .3]],
      towns: [[-112, 14, 11, 4]],
      piles: [[-168, -52], [-166, -4], [-146, -104], [-6, 44]],
      derricks: [[-134, -134], [-70, 24]],
      refineries: [[24, -130]],
      forts: [[-62, -72], [-34, 68]],
    },
    center: { towns: [[0, 0, 22, 7]] },
  },
  {
    id: 'tidewater', name: 'Tidewater Strait', players: 2, N: 208, biome: 'desert', sym: 2, seed: 131, sea: 178, strait: { w: 30, wob: 30 },
    desc: 'Two large islands face each other across a deep strait. One causeway runs through the oil platform in the middle and is the only way across on foot; everything else goes by sea or air. Each base has a sheltered harbour, and the enemy fleet can reach it.',
    sector: {
      starts: [[-34, -128]],
      lakes: [[-104, -174, 34, 24], [108, -36, 16, 14]],
      mesas: [[52, -156, 14, 9, 8], [-178, -108, 10, 18, 8]],
      hills: [[44, -92, 22, 15, 5], [-102, -78, 18, 14, 4]],
      roads: [{ pts: [[-34, -128], [-20, -96], [-6, -70], [0, -40]], w: 8 }, { pts: [[-34, -128], [-84, -110], [-140, -84], [-164, -56]], w: 5 }, { pts: [[-34, -128], [20, -116], [84, -104], [140, -76]], w: 5 }],
      forests: [[-70, -136, 14, .45], [124, -112, 18, .5], [-150, -150, 14, .45], [8, -186, 12, .4]],
      towns: [[-60, -66, 16, 6, 'port'], [96, -126, 12, 4]],
      piles: [[-72, -156], [12, -160], [-96, -124], [40, -126]],
      derricks: [[-138, -92], [128, -70], [52, -60]],
      forts: [[18, -50]],
    },
    center: { roads: [{ pts: [[0, -44], [0, 44]], w: 9 }], refineries: [[0, 0]] },
  },
  {
    id: 'manifold', name: 'Polar Manifold', players: 5, N: 240, biome: 'winter', sym: 5, seed: 109,
    desc: 'Five camps around an arctic tank farm. A refinery sits between every pair of neighbours with a ridge that overlooks it, and pipeline berms keep the fights apart.',
    sector: {
      starts: [[-106, -146]],
      mesas: [[0, -80, 5, 22, 5], [-106, -214, 34, 9, 9], [-52, -178, 8, 18, 8]],
      hills: [[-34, -112, 24, 24, 6.5]],
      lakes: [[-96, -78, 16, 11], [42, -184, 16, 10]],
      roads: [{ pts: [[-106, -146], [-72, -98], [-40, -54], [0, 0]], w: 7 }, { pts: [[-106, -146], [-50, -152], [0, -148], [50, -152], [106, -146]], w: 5 }],
      forests: [[-152, -96, 18, .5], [62, -204, 16, .5], [-56, -30, 12, .45], [16, -200, 10, .4]],
      towns: [[-70, -128, 10, 3, 'industrial']],
      piles: [[-132, -160], [-100, -178], [-128, -104], [-18, -62]],
      derricks: [[0, -46], [-150, -150]],
      refineries: [[0, -126]],
      forts: [[-34, -112]],
    },
    center: { towns: [[0, 0, 42, 32, 'tankfarm']], forts: [[0, 0]] },
  },
];
/* Wake Atoll on its real shoreline (src/coasts/wake.js, traced from an ISS photograph), north up, one map metre
   to 8.3 real ones. Positions are pixels of that photograph (the 960-wide frame its tracing used, north at the
   bottom) and wk() turns them into map metres. The two channels are drawn about twice their real width so ships
   fit under the bridges; the real Wilkes channel is closed by a causeway. */
const WK_COAST = { polys: WAKE_COAST.land, reef: WAKE_COAST.reef, scale: 1 / 8.3, origin: [23, 27], grow: 3 };
const wk = (x, y) => { const f = WAKE_COAST.fromImage, c = WK_COAST; return [Math.round((f[0] * x + f[1] * y + f[2]) * c.scale + c.origin[0]), Math.round((f[3] * x + f[4] * y + f[5]) * c.scale + c.origin[1])]; }, wks = l => l.map(p => wk(p[0], p[1]));
/* [x, y, a point further along the arm] of each base: Wilkes, Heel Point, the airfield, Peale, Peacock Point, the harbour, the east arm, the terminal */
const WK_BASES = [[641, 333.5, 607, 319.5], [372, 470, 400, 468], [404, 281, 372, 283.7], [499, 449, 540, 465], [262, 275, 294, 272.3], [506, 291, 474, 293.7], [332, 392, 347, 420], [296, 335, 311, 364]];
const wkAt = (b, a, n) => { const p = wk(b[0], b[1]), q = wk(b[2], b[3]), l = hyp(q[0] - p[0], q[1] - p[1]), u = (q[0] - p[0]) / l, v = (q[1] - p[1]) / l; return [Math.round(p[0] + u * a - v * n), Math.round(p[1] + v * a + u * n)]; };
MAPS.push({
  id: 'wake', name: 'Wake Island', players: 8, N: 448, biome: 'tropical', sym: 1, seed: 149, ocean: true, desktop: true,
  desc: 'Wake Atoll as it lies in the Pacific: the V of Wake Island with the airfield on its south arm, Peale and Wilkes across their channels, and the reef that closes the lagoon. Eight bases share three thin islands. The only roads off Peale and Wilkes are two bridges, the only ways into the lagoon run under them, and the base across the water is a short boat ride and a very long drive.',
  coast: { ...WK_COAST, crest: { from: wk(652, 357), to: wk(603, 484), w: 13 } },
  trees: [['scrub', 7], ['palm', 2]], scatter: .004,
  sector: {
    starts: WK_BASES.map(b => wk(b[0], b[1])),
    bridges: [{ pts: wks([[527, 297], [539, 308.5]]), w: 9 }, { pts: wks([[439.4, 440], [455.2, 435]]), w: 9 }],
    roads: [
      { pts: wks([[273.7, 301], [480, 283.75]]), w: 11 },
      { pts: wks([[480, 283.75], [506, 289], [521.9, 292.2], [527, 297]]), w: 6 },
      { pts: wks([[539, 308.5], [544.1, 313.3], [565, 309], [600, 322], [641, 333.5], [650, 352]]), w: 6 },
      { pts: wks([[273.7, 301], [258, 282], [240, 263], [226, 252]]), w: 6 },
      { pts: wks([[273.7, 301], [284, 318], [296, 335], [306, 362], [332, 392], [348, 428], [362, 458], [372, 470], [395, 471], [418, 460], [432.7, 442.1], [439.4, 440]]), w: 6 },
      { pts: wks([[455.2, 435], [461.8, 432.9], [480, 440], [499, 449], [540, 465], [575, 478], [596, 484]]), w: 6 },
    ],
    forests: [[...wk(644, 344), 14, .3], [...wk(586, 318), 9, .25], [...wk(545, 462), 14, .3], [...wk(478, 446), 8, .25], [...wk(345, 442), 10, .3], [...wk(262, 262), 11, .25], [...wk(380, 270), 9, .25], [...wk(450, 276), 8, .25]],
    towns: [[...wk(335, 281), 13, 5, 'airfield'], [...wk(572, 317), 9, 3, 'port'], [...wk(425, 434), 9, 3], [...wk(318, 372), 10, 4]],
    piles: WK_BASES.flatMap(b => [wkAt(b, 17, 0), wkAt(b, -17, 0), wkAt(b, 10, 14)]),
    derricks: WK_BASES.map(b => wkAt(b, -11, -14)).concat(wks([[650, 356], [598, 484], [528, 418], [224, 251], [436, 426], [366, 476], [350, 285], [345, 378]])),
    refineries: wks([[452, 298], [404, 460.5]]),
    forts: wks([[528.2, 287.1], [549.5, 304.7], [436.1, 449.4], [463.3, 440.8]]),
    marks: [[194, 276, 3.76, 'wreck']],
  },
});
/* Frozen Isles: eight bases on snowbound islands, four a side, chained to each other and to a great ring island
   by bridges. The ring wraps a sheltered lake with a fortified islet and refinery in the middle, reached by one
   bridge from the north shore and one from the south. Sea stacks and skerries break up the channels; the two
   oil islands far to the north and south have no bridge at all. The sea is always open water. */
const FI_RING = Array.from({ length: 33 }, (_, i) => { const a = i / 32 * TAU; return [Math.round(Math.cos(a) * 140), Math.round(Math.sin(a) * 104)]; });
/* sea stacks: a skerry ([x, z, r]) with a rock pillar on it */
const FI_STACKS = [[-214, -96, 9], [-226, -44, 7], [-96, -196, 8], [-48, -168, 6], [-338, -248, 10], [-252, -282, 8], [-200, -330, 9], [-336, 66, 8], [-114, -300, 7], [-170, -128, 6], [56, -200, 7]];
MAPS.push({
  id: 'frozenisles', name: 'Frozen Isles', players: 8, N: 384, biome: 'winter', sym: 2, seed: 157, ocean: true, desktop: true, teams: [1, 1, 1, 1, 2, 2, 2, 2],
  desc: 'Eight bases on snowbound islands in a cold open sea, four a side, chained together by bridges. Two bridges a side lead onto the great ring island, where the oil, the high ground and the villages are. Inside the ring a fortified islet holds the richest refinery on the map, reached by one bridge from the north shore and one from the south. Sea stacks crowd the channels, and the oil islands far to the north and south have no bridge: take them by boat or by air.',
  trees: [['snowpine', 7], ['dead', 1]], scatter: .006,
  sector: {
    starts: [[-272, -150], [-168, -214], [-272, 150], [-168, 214]],
    isles: [
      /* north-west outer base: main lobe, a headland to the north-west and a point to the east */
      [-272, -150, 52, 60], [-306, -196, 30, 24], [-238, -110, 22, 18], [-318, -122, 18, 30], [-262, -208, 22, 16],
      /* north inner base */
      [-168, -214, 48, 40], [-136, -240, 26, 18], [-206, -246, 22, 18], [-148, -186, 18, 14],
      /* south-west outer and south inner, mirrored */
      [-272, 150, 52, 60], [-306, 196, 30, 24], [-238, 110, 22, 18], [-318, 122, 18, 30], [-262, 208, 22, 16],
      [-168, 214, 48, 40], [-136, 240, 26, 18], [-206, 246, 22, 18], [-148, 186, 18, 14],
      /* the fishing island between the outer bases */
      [-274, 0, 40, 46], [-298, -28, 20, 24], [-252, 26, 20, 16],
      /* the oil island: a crescent round a little bay */
      [0, -300, 62, 22], [-64, -288, 30, 20], [64, -284, 30, 18], [-96, -270, 16, 14],
      ...FI_STACKS.map(([x, z, r]) => [x, z, r, r * .8]),
    ],
    mesas: [
      /* sea cliffs on the outer coasts and a rock spine on each base island's back */
      [-328, -158, 7, 22, 8], [-200, -258, 18, 6, 7], [-328, 158, 7, 22, 8], [-200, 258, 18, 6, 7], [-306, 20, 6, 14, 6],
      [-150, -296, 10, 6, 6],
      ...FI_STACKS.map(([x, z, r]) => [x, z, r * .55, r * .45, 9]),
    ],
    hills: [
      /* high ground on the ring that looks down on the bridgeheads */
      [-150, 0, 22, 34, 6], [-84, -88, 20, 14, 4.5], [-84, 88, 20, 14, 4.5],
    ],
    bridges: [
      { pts: [[-232, -178], [-204, -192]], w: 9 }, { pts: [[-232, 178], [-204, 192]], w: 9 },
      { pts: [[-268, -92], [-270, -54]], w: 9 }, { pts: [[-268, 92], [-270, 54]], w: 9 },
      { pts: [[-138, -184], [-110, -124]], w: 9 }, { pts: [[-138, 184], [-110, 124]], w: 9 },
      /* ring to the citadel islet */
      { pts: [[0, -82], [0, -26]], w: 9 },
    ],
    roads: [
      { pts: [[-272, -150], [-250, -170], [-232, -178]], w: 6 }, { pts: [[-204, -192], [-184, -206], [-168, -214]], w: 6 },
      { pts: [[-168, -214], [-150, -200], [-138, -184]], w: 6 }, { pts: [[-272, -150], [-268, -120], [-268, -92]], w: 6 },
      { pts: [[-272, 150], [-250, 170], [-232, 178]], w: 6 }, { pts: [[-204, 192], [-184, 206], [-168, 214]], w: 6 },
      { pts: [[-168, 214], [-150, 200], [-138, 184]], w: 6 }, { pts: [[-272, 150], [-268, 120], [-268, 92]], w: 6 },
      { pts: [[-270, -54], [-276, -20], [-272, 0], [-276, 20], [-270, 54]], w: 6 },
      { pts: [[-110, -124], [-100, -96]], w: 5 }, { pts: [[-110, 124], [-100, 96]], w: 5 }, { pts: [[0, -82], [0, -100]], w: 6 },
    ],
    forests: [[-306, -196, 18, .55], [-238, -110, 14, .45], [-136, -240, 16, .5], [-306, 196, 18, .55], [-238, 110, 14, .45], [-136, 240, 16, .5],
      [-298, -28, 12, .5], [-64, -288, 16, .5], [64, -284, 14, .45], [-124, -52, 16, .5], [-56, -112, 14, .45], [-124, 52, 16, .5], [-56, 112, 14, .45],
      [-318, -122, 12, .5], [-318, 122, 12, .5]],
    towns: [[-260, 18, 11, 4, 'port'], [-40, -98, 12, 4]],
    piles: [[-292, -170], [-246, -134], [-296, -124], [-178, -192], [-150, -230], [-192, -226],
      [-292, 170], [-246, 134], [-296, 124], [-178, 192], [-150, 230], [-192, 226], [-120, -76], [-120, 76], [-34, -302]],
    derricks: [[-252, -196], [-130, -238], [-252, 196], [-130, 238], [-256, -26], [-286, 30], [-176, -30], [-176, 30], [-70, -106], [-70, 106], [-46, -292], [50, -286]],
    refineries: [[0, -300]],
    forts: [[-104, -64], [-104, 64], [-290, -8], [-150, 0]],
  },
  center: {
    /* coast guns on the ring's north and south shores, over the two bridges to the refinery */
    heavyguns: [[0, -116], [0, 116]],
    strips: [{ pts: FI_RING, w: 62 }],
    isles: [[0, -112, 46, 24], [0, 112, 46, 24], [0, 0, 34, 24], [-26, 8, 14, 12], [26, -8, 14, 12]],
    roads: [{ pts: FI_RING.map(([x, z]) => [Math.round(x * .97), Math.round(z * .97)]), w: 5 }],
    hills: [[0, -116, 62, 24, 1.8], [0, 116, 62, 24, 1.8], [0, 0, 22, 14, 2.5]],
    refineries: [[0, 0]],
    forts: [[-28, 10], [28, -10]],
  },
});
/* Walkable high ground (sector frame, [x, z, rx, rz, h]) placed beside the lanes between bases and the
   middle. Every hill is gentle enough to stay passable (no slope over the 1.55-per-cell cliff limit) and is
   rotated with the sector, so each side gets the same hills. Units on top fight with the elevation rules. */
export const HIGH_GROUND = {
  dustdevil: [[-40, -84, 18, 18, 5.6], [-48, -8, 20, 12, 3.8]],
  frostline: [[-28, -64, 16, 16, 5.0], [76, 120, 25, 15, 4.7]],
  serpent: [[160, -36, 16, 16, 5.0], [132, -88, 25, 15, 4.7]],
  tripoint: [[72, -92, 21, 21, 6.6], [-68, -156, 20, 12, 3.8]],
  crossroads: [[32, -120, 16, 16, 5.0], [80, -48, 20, 12, 3.8]],
  whiteout: [[-80, 108, 24, 24, 7.5], [-88, -100, 20, 12, 3.8]],
  manifold: [[24, -84, 16, 16, 5.0], [-136, 160, 25, 15, 4.7]],
  circuit: [[-32, -72, 16, 16, 5.0], [104, -200, 20, 12, 3.8]],
};
for (const m of MAPS) if (HIGH_GROUND[m.id]) m.sector.hills = [...(m.sector.hills || []), ...HIGH_GROUND[m.id]];
/* Reworked with real height. The campaign still plays on the first versions, which no picker lists. */
for (const m of [DUST, TRI, CROSS]) { mapOld(m.id.slice(0, -1)).old = true; MAPS.push(m); }
MAPS.push(VALLEY, FALKENJOCH, SLAGWORKS, STARFALL, SIXWINDS, TWINFRONTS, ATOLL, BREAKWATER);
MAPS.sort((a, b) => a.players - b.players);
function mapOld(id) { return MAPS.find(m => m.id === id); }
export const mapById = id => MAPS.find(m => m.id === id) || MAPS[0];

MAPS.push(SF, PANAMA);

/* places troops can take, besides oil and strongpoints */
/* `marks` ([x, z, way it faces, kind]): what a map is known by, drawn by marks.rs. How much of it stands on the ground:
   [along, across, forward of the middle], and how far trees and houses keep away. */
const MARKS = { turbine: [[[3, 3, 0]], 5], excavator: [[[15, 12, 0], [9, 3, 25]], 17], meteor: [[[7, 6, 0]], 14], ship: [[[50, 10, 0]], 5],
  dish: [[[6, 6, 0]], 10], headframe: [[[6, 6, 0], [8, 9, -16.5], [15, 11, 14]], 13], memorial: [[[9, 15, 0]], 10], wreck: [[[52, 12, 0]], 3], cooler: [[[12, 12, 0]], 9],
  radome: [[[8, 20, 0]], 12], flats: [[[22, 11, 0]], 13], husk: [[[8, 7, 0]], 6], husk2: [[[8, 7, 0]], 6], oiltank: [[[9, 6, 0]], 6], home: [[[13, 13, 0]], 10] };
const SITES = ['ports', 'landmarks', 'depots', 'airheads', 'batteries', 'radars', 'hospitals', 'armsworks', 'bunkers', 'banks', 'heavyguns', 'pads', 'lockhouses', 'crashes', 'fabs'];
function expand(def) {
  const o = { plateaus: [], basins: [], valleys: [], ramps: [], starts: [], lakes: [], rivers: [], mesas: [], hills: [], craters: [], hollows: [], roads: [], forests: [], towns: [], piles: [], derricks: [], refineries: [], yards: [], forts: [], isles: [], lagoons: [], docks: [], marks: [], strips: [], reefs: [], bridges: [], massifs: [], ranges: [], ...Object.fromEntries(SITES.map(k => [k, []])) };
  const s = def.sector || {}, c = def.center || {};
  for (let k = 0; k < def.sym; k++) {
    const a = k * TAU / def.sym, R = p => rot2(p[0], p[1], a);
    for (const p of s.starts || []) o.starts.push(R(p));
    for (const key of ['plateaus', 'basins', 'lakes', 'mesas', 'hills', 'craters', 'hollows', 'forests', 'towns', 'piles', 'derricks', 'refineries', 'yards', 'forts', 'isles', 'lagoons', 'docks', 'marks', ...SITES])
      for (const f of s[key] || []) { const [x, z] = R(f); o[key].push([x, z, ...f.slice(2), a, k]); }
    for (const key of ['roads', 'rivers', 'strips', 'reefs', 'bridges', 'valleys', 'ramps', 'massifs', 'ranges']) for (const r of s[key] || []) o[key].push({ ...r, pts: r.pts.map(R) });
  }
  for (const key of ['plateaus', 'basins', 'lakes', 'mesas', 'hills', 'craters', 'hollows', 'forests', 'towns', 'piles', 'derricks', 'refineries', 'yards', 'forts', 'isles', 'lagoons', 'docks', 'marks', ...SITES]) for (const f of c[key] || []) o[key].push([...f, 0, -1]);
  for (const key of ['roads', 'rivers', 'strips', 'reefs', 'bridges', 'valleys', 'ramps', 'massifs', 'ranges']) for (const r of c[key] || []) o[key].push(r);
  /* `lost`: rocks of the sectors that something took away */
  for (const [x, z] of c.lost || []) for (const f of o.mesas) if (hyp(f[0] - x, f[1] - z) < 3) f[2] = f[3] = f[4] = .01;
  /* `homes`: { at: [[x, z, turn]], kinds }, one landmark beside each start, every one another (homes.rs), all of them
     as big to whoever has to go round: the kinds in the order of the starts, sector by sector for each place. */
  for (const [x, z, turn] of def.homes?.at || []) for (let k = 0; k < def.sym; k++) { const a = k * TAU / def.sym; o.marks.push([...rot2(x, z, a), turn, 'home', a, k]); }
  return o;
}

/* Ellipse features are stored [x, z, rx, rz, h?, sectorAngle]; rx/rz are in the sector's own frame. */
function ellD(x, z, f, hasH) {
  const a = f[hasH ? 5 : 4] || 0, dx = x - f[0], dz = z - f[1];
  if (!a) return hyp(dx / f[2], dz / f[3]);
  const c = Math.cos(-a), s = Math.sin(-a);
  return hyp((dx * c - dz * s) / f[2], (dx * s + dz * c) / f[3]);
}

/* metres outside a box [x, z, half width, half depth, sectorAngle] */
function boxD(x, z, f) {
  const [u, v] = rot2(x - f[0], z - f[1], -(f[4] || 0)), a = Math.abs(u) - f[2], b = Math.abs(v) - f[3];
  return a > 0 && b > 0 ? hyp(a, b) : Math.max(a, b);
}

/* Mountains: `ranges` ({ pts, w, h }) are ridgelines w across and up to h high, too steep for anyone.
   Share of the way up at a point, 0 outside. */
const ridge = (x, z, r) => { const d = polyDist(x, z, r.pts) / (r.w / 2) + (vnoise(x * .045 + 31, z * .045 + 17) - .5) * .5 + (vnoise(x * .13, z * .13) - .5) * .22; return d < 1 ? 1 - Math.max(d, 0) : 0; };

/* Levels. `table` lifts the whole map, `plateaus` ([x, z, rx, rz, h]) stand above it and `basins` (the same) and
   `valleys` ({ pts, w, h }, w one width or one for each point) are cut into it; h is always the height over an
   ordinary plain. Their edges are cliffs. `ramps` ({ pts, w, h: [from, to] }) lead from one level to another,
   with `soft` metres of rounding at either end. */
const EDGE = 2.6;
function levels(def, X, kal) {
  if (!def.table && !['plateaus', 'massifs', 'basins', 'valleys', 'ramps'].some(k => X[k].length)) return null;
  const table = def.table || 0;
  /* metres outside the ellipse, along the ray from its centre */
  const oval = (x, z, f) => { const e = ellD(x, z, f, true), l = hyp(x - f[0], z - f[1]); return e < .05 ? -Math.min(f[2], f[3]) : l - l / e; };
  const curve = ({ pts, w, ...o }) => {
    const n = pts.length, W = i => w[i] ?? w, out = [], ws = [];
    for (let i = 0; i < n - 1; i++) {
      const a = pts[Math.max(i - 1, 0)], b = pts[i], c = pts[i + 1], d = pts[Math.min(i + 2, n - 1)];
      for (let j = 0; j < 6; j++) {
        const t = j / 6, q = k => .5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t * t * t);
        out.push([q(0), q(1)]); ws.push(lerp(W(i), W(i + 1), t));
      }
    }
    out.push(pts[n - 1]); ws.push(W(n - 1));
    const at = [0]; for (let i = 1; i < out.length; i++) at.push(at[i - 1] + hyp(out[i][0] - out[i - 1][0], out[i][1] - out[i - 1][1]));
    return { ...o, pts: out, ws, at };
  };
  /* [metres outside the strip, how far along it] */
  const strip = (x, z, c) => {
    let m = 1e9, u = 0;
    for (let i = 0; i < c.pts.length - 1; i++) {
      const p = c.pts[i], q = c.pts[i + 1], dx = q[0] - p[0], dz = q[1] - p[1], t = clamp(((x - p[0]) * dx + (z - p[1]) * dz) / (dx * dx + dz * dz || 1), 0, 1);
      const d = hyp(x - p[0] - dx * t, z - p[1] - dz * t) - lerp(c.ws[i], c.ws[i + 1], t) / 2;
      if (d < m) { m = d; u = lerp(c.at[i], c.at[i + 1], t) / c.at[c.at.length - 1]; }
    }
    return [m, u];
  };
  const valleys = X.valleys.map(curve), ramps = X.ramps.map(curve);
  const rise = (u, r) => { const e = (r.soft || 0) / r.at[r.at.length - 1]; return e ? (u < e ? u * u / e / 2 : u > 1 - e ? 1 - e - (1 - u) ** 2 / e / 2 : u - e / 2) / (1 - e) : u; };
  const shore = def.sea && def.sea - (def.beach ?? 14);
  /* `joints`: the rock breaks off in blocks, so here and there a corner of the high ground is gone. It only ever loses
     ground, nothing below comes closer to a wall. */
  const turn = TAU / def.sym, gone = (wx, wz) => {
    const r = hyp(wx, wz), t = ((Math.atan2(wz, wx) % turn) + turn) % turn, q = Math.min(t, turn - t), x = r * Math.cos(q), z = r * Math.sin(q);
    const u = x / 7.5 + kal(x, z, .09) * .9, v = z / 7.5 + kal(z, x, .09) * .9, a = Math.floor(u), b = Math.floor(v); let best = 9, id = 0;
    for (let i = -1; i <= 1; i++) for (let j = -1; j <= 1; j++) { const c = a + i + def.seed, e = b + j, d = hyp(a + i + .15 + .7 * hash2(c, e) - u, e + .15 + .7 * hash2(e, c) - v); if (d < best) { best = d; id = hash2(c + 57, e - 31); } }
    return Math.max(0, id - .38) * 12;
  };
  const at = (x, z, less) => {
    let wavy = (kal(x, z, .05) - .5) * 9 + (kal(x, z, .17) - .5) * 3, L = table;
    const over = wavy + less; wavy -= less;
    for (const f of X.plateaus) L = Math.max(L, lerp(f[4], table, sstep(-EDGE, EDGE, oval(x, z, f) + over)));
    /* massifs: a plateau of any outline, { pts, h }, with a broader, more broken face */
    for (const f of X.massifs) L = Math.max(L, lerp(table, f.h, sstep(-EDGE * 1.7, EDGE * 1.7, ringIn(x, z, f.pts) + over * .55)));
    for (const f of X.basins) L = Math.min(L, lerp(f[4], Math.max(L, f[4]), sstep(-EDGE, EDGE, oval(x, z, f) + wavy)));
    for (const v of valleys) L = Math.min(L, lerp(v.h || 0, Math.max(L, v.h || 0), sstep(-EDGE, EDGE, strip(x, z, v)[0] + wavy * .7)));
    for (const r of ramps) { const [d, u] = strip(x, z, r); if (d < 6) L = lerp(lerp(r.h[0], r.h[1], rise(u, r)), L, sstep(0, 6, d)); }
    /* down to the beach all along the open sea */
    if (shore) L *= 1 - sstep(shore - 5, shore, hyp(x, z) + (kal(x, z, .02) - .5) * 44);
    return L;
  };
  if (!def.joints) return (x, z) => at(x, z, 0);
  /* no bite out of a road or the ground of a site */
  const sites = ['starts', 'piles', 'derricks', 'refineries', 'yards', 'forts', 'pads', 'radars', 'armsworks', 'fabs'].flatMap(k => X[k] || []).concat((X.crashes || []).map(p => [p[4], p[5]]));
  const lift = (x, z) => {
    const less = gone(x, z), whole = at(x, z, 0); if (!less) return whole;
    const L = at(x, z, less); if (Math.abs(L - whole) < .05) return whole;
    let free = 99; for (const r of X.roads) free = Math.min(free, polyDist(x, z, r.pts) - r.w / 2); for (const p of sites) free = Math.min(free, hyp(p[0] - x, p[1] - z) - 7);
    return lerp(whole, L, sstep(2, 8, free));
  };
  lift.whole = (x, z) => at(x, z, 0);
  return lift;
}
/* A block that broke off well behind the brink would leave a hole in the plateau: such a one stays whole. Copies of
   it in the other sectors are judged together. */
function fillPits(LT, lift, V, HALF, sym) {
  const whole = new Float32Array(LT), bite = new Uint8Array(V * V), seen = new Uint8Array(V * V), pits = new Map(), at = i => [(i % V) * CS - HALF, Math.floor(i / V) * CS - HALF];
  for (let i = 0; i < V * V; i++) { whole[i] = lift.whole(...at(i)); bite[i] = whole[i] - LT[i] > .5 ? 1 : 0; }
  for (let s = 0; s < V * V; s++) if (bite[s] && !seen[s]) {
    const q = [s]; seen[s] = 1; let mouth = 0, x = 0, z = 0, low = 1e9;
    for (let h = 0; h < q.length; h++) low = Math.min(low, LT[q[h]]);
    for (let h = 0; h < q.length; h++) {
      const i = q[h], c = i % V, [wx, wz] = at(i); x += wx; z += wz; low = Math.min(low, LT[i]);
      for (const j of [c && i - 1, c < V - 1 && i + 1, i >= V && i - V, i < V * (V - 1) && i + V]) if (j && !seen[j] && bite[j]) { seen[j] = 1; q.push(j); }
    }
    for (const i of q) { const c = i % V; if (c && c < V - 1 && i >= V && i < V * (V - 1) && LT[i] < low + 1.6) for (const j of [i - 1, i + 1, i - V, i + V]) if (!bite[j] && LT[j] < low + 1.6) mouth++; }
    const r = hyp(x, z) / q.length, turn = TAU / sym, t = ((Math.atan2(z, x) % turn) + turn) % turn, a = Math.min(t, turn - t);
    let key = [...pits.keys()].find(k => hyp(k[0] - r * Math.cos(a), k[1] - r * Math.sin(a)) < 4); if (!key) pits.set(key = [r * Math.cos(a), r * Math.sin(a)], []);
    pits.get(key).push([mouth, q]);
  }
  for (const l of pits.values()) if (l.reduce((n, p) => n + p[0], 0) < l.length * 3) for (const [, q] of l) for (const i of q) LT[i] = whole[i];
}

/* Signed distance in metres (negative inside) from every terrain vertex to closed rings, exact out to `reach`.
   Rings are even-odd: a ring inside another is a hole. */
function ringField(rings, N, HALF, reach) {
  const V = N + 1, out = new Float32Array(V * V), B = 16, G = Math.ceil(N * CS / B) + 1, grid = Array.from({ length: G * G }, () => []), segs = [];
  for (const r of rings) for (let i = 0; i < r.length; i++) { const a = r[i], b = r[(i + 1) % r.length]; segs.push([a[0], a[1], b[0], b[1]]); }
  const gi = v => clamp(Math.floor((v + HALF) / B), 0, G - 1);
  for (const s of segs) for (let gz = gi(Math.min(s[1], s[3]) - reach); gz <= gi(Math.max(s[1], s[3]) + reach); gz++) for (let gx = gi(Math.min(s[0], s[2]) - reach); gx <= gi(Math.max(s[0], s[2]) + reach); gx++) grid[gz * G + gx].push(s);
  for (let iz = 0; iz < V; iz++) {
    const z = iz * CS - HALF, xs = [];
    for (const s of segs) if ((s[1] > z) !== (s[3] > z)) xs.push(s[0] + (z - s[1]) / (s[3] - s[1]) * (s[2] - s[0]));
    xs.sort((a, b) => a - b);
    for (let ix = 0, k = 0; ix < V; ix++) {
      const x = ix * CS - HALF; while (k < xs.length && xs[k] < x) k++;
      let d = reach; for (const s of grid[gi(z) * G + gi(x)]) d = Math.min(d, segDist(x, z, s[0], s[1], s[2], s[3]));
      out[iz * V + ix] = k & 1 ? -d : d;
    }
  }
  return out;
}

/* A traced coast (def.coast, rings from tools/trace-coast.py): the shoreline is the polygon itself, widened by
   `grow` metres all round, with a beach inside it, a reef flat out to the `reef` rings and the drop-off beyond.
   `crest` raises a coral crest along the reef edge between two points. */
function coastFields(def, X, N, HALF) {
  const C = def.coast, at = p => [p[0] * C.scale + C.origin[0], p[1] * C.scale + C.origin[1]];
  const land = C.polys.map(r => r.map(at)), reef = (C.reef || []).map(r => r.map(at));
  const shore = ringField(land, N, HALF, 44), shelf = reef.length ? ringField(reef, N, HALF, 24) : null;
  if (C.grow) for (let i = 0; i < shore.length; i++) shore[i] -= C.grow;
  if (C.crest && reef.length) {
    const r = reef[0], n = r.length, near = p => { let b = 0; for (let i = 1; i < n; i++) if (hyp(r[i][0] - p[0], r[i][1] - p[1]) < hyp(r[b][0] - p[0], r[b][1] - p[1])) b = i; return b; };
    const i = near(C.crest.from), j = near(C.crest.to), fwd = [], back = [], len = l => l.reduce((s, p, k) => s + (k ? hyp(p[0] - l[k - 1][0], p[1] - l[k - 1][1]) : 0), 0);
    for (let k = i; ; k = (k + 1) % n) { fwd.push(r[k]); if (k === j) break; }
    for (let k = i; ; k = (k + n - 1) % n) { back.push(r[k]); if (k === j) break; }
    X.reefs.push({ pts: [C.crest.from, ...(len(fwd) < len(back) ? fwd : back), C.crest.to], w: C.crest.w });
  }
  /* where the shore is a quay wall and not a beach (`quays`, boxes, along the diagonals with `slant`): 1 inside, 0 from 8 m out */
  const quay = (px, pz) => { const [x, z] = C.slant ? [(px + pz) * Math.SQRT1_2, (px - pz) * Math.SQRT1_2] : [px, pz]; return (C.quays || []).reduce((m, q) => Math.max(m, 1 - sstep(0, 8, Math.max(q[0] - x, x - q[2], q[1] - z, z - q[3]))), 0); };
  return { shore, shelf, quay };
}
/* metres inside a closed ring (negative outside) */
const ringIn = (x, z, r) => { let k = false, d = 1e9; for (let i = 0, j = r.length - 1; i < r.length; j = i++) { if ((r[i][1] > z) !== (r[j][1] > z) && x < (r[j][0] - r[i][0]) * (z - r[i][1]) / (r[j][1] - r[i][1]) + r[i][0]) k = !k; d = Math.min(d, segDist(x, z, r[j][0], r[j][1], r[i][0], r[i][1])); } return k ? d : -d; };
/* Where each road runs over water (heights `HS`, before roads), a straight bridge span from dry bank to dry bank:
   runs of at least 4 m of water, out over any low bank to dry ground and 3 m onto it, at most 100 m end to end.
   Roads that cut the corner of a pond or only skirt a shore, and water an explicit bridge already crosses, are
   left alone. */
function roadBridges(X, HS, V, HALF) {
  const at = (x, z) => {
    const fx = clamp((x + HALF) / CS, 0, V - 1.001), fz = clamp((z + HALF) / CS, 0, V - 1.001), ix = fx | 0, iz = fz | 0, u = fx - ix, v = fz - iz, i = iz * V + ix;
    return lerp(lerp(HS[i], HS[i + 1], u), lerp(HS[i + V], HS[i + V + 1], u), v);
  };
  const out = [], STEP = .5, near = (p, q) => hyp(p[0] - q[0], p[1] - q[1]) < 1;
  /* roads that meet end to end in the water (a road to the middle of a river from each side) are one crossing */
  const roads = X.roads.map(r => ({ pts: r.pts.slice(), w: r.w }));
  for (let k = 0; k < roads.length; k++) for (let m = k + 1; m < roads.length; m++) {
    const A = roads[k], B = roads[m]; if (!A || !B) continue;
    for (const [fa, fb] of [[1, 0], [0, 1], [1, 1], [0, 0]]) {
      const ea = fa ? A.pts[A.pts.length - 1] : A.pts[0], eb = fb ? B.pts[B.pts.length - 1] : B.pts[0];
      if (!near(ea, eb) || at(ea[0], ea[1]) >= .3) continue;
      const a = fa ? A.pts : A.pts.slice().reverse(), b = fb ? B.pts.slice().reverse() : B.pts;
      roads[k] = { pts: [...a, ...b.slice(1)], w: Math.max(A.w, B.w) }; roads[m] = null; m = k; break;
    }
  }
  for (const r of roads.filter(Boolean)) {
    /* the road as points every half metre */
    const pts = [];
    for (let k = 0; k < r.pts.length - 1; k++) {
      const [ax, az] = r.pts[k], [bx, bz] = r.pts[k + 1], l = hyp(bx - ax, bz - az), n = Math.max(1, Math.ceil(l / STEP));
      for (let j = 0; j < n; j++) pts.push([ax + (bx - ax) * j / n, az + (bz - az) * j / n]);
    }
    pts.push(r.pts[r.pts.length - 1]);
    const h = k => at(pts[k][0], pts[k][1]);
    let i = 0;
    while (i < pts.length) {
      if (h(i) >= .3) { i++; continue; }
      let j = i; while (j + 1 < pts.length && h(j + 1) < .3) j++;
      const next = j + 1;
      /* out across the low bank to dry ground (within 30 m), then 3 m onto it */
      let a = i, b = j;
      while (a > 0 && i - a < 60 && h(a) < .5) a--;
      while (b < pts.length - 1 && b - j < 60 && h(b) < .5) b++;
      const dry = h(a) >= .5 && h(b) >= .5;
      a = Math.max(0, a - 6); b = Math.min(pts.length - 1, b + 6);
      const len = (b - a) * STEP, wet = (j - i) * STEP;
      /* the run must cross the water rather than follow it */
      const straight = hyp(pts[b][0] - pts[a][0], pts[b][1] - pts[a][1]) > len * .9;
      const w = Math.max(r.w + 2, 8), mid = pts[(i + j) >> 1];
      /* a crossing, not a road over a pond: the water runs on at least 20 m to either side */
      const ux = (pts[b][0] - pts[a][0]) / (len || 1), uz = (pts[b][1] - pts[a][1]) / (len || 1);
      let across = true;
      for (let d = 2; d <= 20 && across; d += 2) for (const sgn of [-1, 1]) if (at(mid[0] - uz * d * sgn, mid[1] + ux * d * sgn) >= .42) across = false;
      const taken = X.bridges.concat(out).some(o => polyDist(mid[0], mid[1], o.pts) < o.w / 2 + 4);
      if (wet >= 4 && len <= 100 && dry && straight && across && !taken) out.push({ pts: [pts[a], pts[b]], w, road: 1 });
      i = Math.max(next, b);
    }
  }
  return out;
}

const beachH = d => { const t = Math.min(d / 12, 1); return .42 + 1.35 * t * (2 - t); };

/* opts.decks (the desktop exporters): where a road runs over water it crosses on a bridge deck that can be blown
   and rebuilt, instead of on an earth causeway. The browser game keeps the causeways. */
export function buildMap(def, opts = {}) {
  /* the open sea of an ocean map never freezes, whatever the biome */
  const N = def.N, HALF = N * CS / 2, V = N + 1, bio = def.ocean ? { ...BIOMES[def.biome], ice: false } : BIOMES[def.biome], X = expand(def), works = [...X.refineries, ...X.yards.filter(y => y[2])], wells = [...X.derricks, ...X.yards.filter(y => !y[2])], rng = mkRng(def.seed * 7919 + 13);
  const coast = def.coast ? coastFields(def, X, N, HALF) : null;
  const HT = new Float32Array(V * V), fRoad = new Float32Array(V * V), fRock = new Float32Array(V * V), fPad = new Float32Array(V * V), fSite = def.rows && new Float32Array(V * V);
  const blk = new Uint8Array(N * N), fReef = def.ocean ? new Float32Array(V * V) : null;
  const sec = TAU / def.sym, so = def.seed * 17.3;
  const kal = (x, z, f) => {
    const r = hyp(x, z); let a = Math.atan2(z, x); a = ((a % sec) + sec) % sec; if (a > sec / 2) a = sec - a;
    return fbm(r * Math.cos(a) * f + so, r * Math.sin(a) * f + so * .7, 4);
  };
  /* `relief` (x, z): a map's own lift, and `wet` its inland water: [metres from the edge, 1 for a wall] */
  const lift = def.relief || levels(def, X, kal), LT = lift && new Float32Array(V * V);
  if (lift) for (let i = 0; i < V * V; i++) LT[i] = lift((i % V) * CS - HALF, Math.floor(i / V) * CS - HALF);
  if (def.joints && lift) fillPits(LT, lift, V, HALF, def.sym);
  const roadSegs = [];
  for (const r of X.roads) for (let i = 0; i < r.pts.length - 1; i++) roadSegs.push([r.pts[i][0], r.pts[i][1], r.pts[i + 1][0], r.pts[i + 1][1], r.w / 2]);
  const roadDist = (x, z) => {
    let m = 1e9;
    for (const s of roadSegs) {
      const dx = s[2] - s[0], dz = s[3] - s[1], l2 = dx * dx + dz * dz, t = l2 ? clamp(((x - s[0]) * dx + (z - s[1]) * dz) / l2, 0, 1) : 0;
      const d = hyp(x - s[0] - dx * t, z - s[1] - dz * t) - s[4]; if (d < m) m = d;
    }
    return m;
  };
  /* `pools`: water that stands above the sea, boxes along the canal (panama.js) */
  const waterAt = (x, z) => { const a = (x + z) * Math.SQRT1_2, c = Math.abs(x - z) * Math.SQRT1_2; for (const [p, q, r, u, v] of def.pools || []) if (a >= p && a < q && c <= r) return u + (v - u) * (a - p) / (q - p); return 0; };
  /* each bridge end: [x, z, unit vector pointing off the span, half width]; bridgeRuns are the spans run on 20 m
     past both ends, kept clear of trees, rocks and buildings */
  let bridgeEnds = [], bridgeRuns = [];
  const setBridges = () => {
    bridgeEnds = [];
    bridgeRuns = X.bridges.map(b => {
      const n = b.pts.length, end = (p, q) => { const l = hyp(p[0] - q[0], p[1] - q[1]) || 1, e = [p[0], p[1], (p[0] - q[0]) / l, (p[1] - q[1]) / l, b.w / 2]; bridgeEnds.push(e); return [p[0] + e[2] * 20, p[1] + e[3] * 20]; };
      return { pts: [end(b.pts[0], b.pts[1]), ...b.pts, end(b.pts[n - 1], b.pts[n - 2])], w: b.w };
    });
  };
  setBridges();
  /* opts.decks: the height of every vertex before roads touch it, and the road bridges found from it */
  const HS = opts.decks ? new Float32Array(V * V) : null;
  let spans = [];
  const onBridgeLine = (x, z, r) => bridgeRuns.some(b => polyDist(x, z, b.pts) < b.w / 2 + 2 + r);
  const fortH = X.forts.map(f => { if (coast) return 2.4; let h = 2 + (kal(f[0], f[1], .011) - .5) * bio.amp * 2 + (kal(f[0], f[1], .045) - .5) * 1.1; for (const g of X.hills) { const d = ellD(f[0], f[1], g, true); if (d < 1) h += g[4] * (1 - d * d) * (1 - d * d); } return Math.max(h, 1.8); });

  /* sites taken by troops: [x, z, level ground, paved ground] */
  const riseAt = (x, z, i) => {
    const sd = coast.shore[i]; let r = 0;
    if (X.hills.length && sd < -8) { for (const f of X.hills) { const d = ellD(x, z, f, true); if (d < 1) r += f[4] * (1 - d * d) * (1 - d * d); } r *= sstep(8, 34, -sd); }
    return r;
  };
  /* level at the height of the hill they stand on */
  const siteRise = s => [...s, coast ? riseAt(s[0], s[1], Math.round((s[1] + HALF) / CS) * V + Math.round((s[0] + HALF) / CS)) : 0];
  const sites = [...X.ports.map(p => [p[0], p[1], 13, def.paved ? 30 : 11]), ...X.landmarks.map(p => [p[0], p[1], 10, 8]), ...X.depots.map(p => [p[0], p[1], 10, 8]), ...X.heavyguns.map(p => [p[0], p[1], 12, -9]), ...X.pads.map(p => [p[0], p[1], 13, 12]),
    ...X.airheads.map(p => [p[0], p[1], 17, 15]), ...X.armsworks.map(p => [p[0], p[1], 13, 11]), ...X.lockhouses.map(p => [p[0], p[1], 7, 6]), ...X.fabs.map(p => [p[0], p[1], 12, 10]), ...[...X.batteries, ...X.radars, ...X.hospitals, ...X.bunkers, ...X.banks].map(p => [p[0], p[1], 11, 9]), ...(def.level || []).map(p => [p[0], p[1], p[2], -9])].map(siteRise);
  const fell = crashes(def), crash = fell.length ? crashLand(fell) : null, offCrash = crashFree(fell);
  const banks = def.banks || 4;
  /* low ground that floods in the rain, and what it keeps away from */
  let pools = [];
  const dry = [...X.starts.map(p => [...p, 40]), ...X.piles.map(p => [p[0], p[1], 11]), ...wells.map(p => [p[0], p[1], 9]), ...works.map(p => [p[0], p[1], 16]), ...X.forts.map(p => [p[0], p[1], 8]), ...sites.map(p => [p[0], p[1], p[2] + 2]), ...X.marks.map(p => [p[0], p[1], MARKS[p[3]][1]])];
  const shape = () => { for (let iz = 0; iz < V; iz++) for (let ix = 0; ix < V; ix++) {
    const x = ix * CS - HALF, z = iz * CS - HALF, i = iz * V + ix;
    const n1 = kal(x, z, .011), n2 = kal(x, z, .045), wob = (vnoise(x * .07 + 9, z * .07 + 4) - .5);
    let h = 2 + (n1 - .5) * bio.amp * 2 + (n2 - .5) * 1.1, rock = 0;
    for (const f of X.hills) { const d = ellD(x, z, f, true); if (d < 1) h += f[4] * (1 - d * d) * (1 - d * d); }
    /* a crater: its floor, and the sand thrown up round it (marks.rs knows the same shape) */
    for (const f of X.craters) { const d = hyp(x - f[0], z - f[1]) / f[2]; if (d < 2) h += .9 * Math.exp(-(((d - 1.12) / .24) ** 2)) - 1.5 * Math.max(0, 1 - d * d) ** 2; }
    const base = Math.max(h, 1.15);
    for (const f of X.mesas) {
      const d = ellD(x, z, f, true) + wob * .34;
      if (d < 1.3) { const k = 1 - sstep(.78, 1.16, d); h = lerp(h, base + f[4] * (.86 + n2 * .3) + (vnoise(x * .3, z * .3) - .5) * 1.2, k); rock = Math.max(rock, sstep(1.3, 1.0, d)); }
    }
    if (def.dry) h = Math.max(h, def.dry);
    for (const f of X.ranges) {
      const k = ridge(x, z, f); if (k <= 0) continue;
      const sharp = 1 - Math.abs(vnoise(x * .052 + 5, z * .052 + 3) * 2 - 1), fine = 1 - Math.abs(vnoise(x * .12, z * .12 + 9) * 2 - 1);
      h = Math.max(h, base + f.h * k ** .85 * (.5 + .42 * sharp + .16 * fine)); rock = Math.max(rock, sstep(.02, .2, k));
    }
    for (const f of X.lakes) { const d = ellD(x, z, f, false) + wob * .3; if (d < 1.5) h = lerp(-3, h, sstep(.72, 1.4, d)); }
    for (const r of X.rivers) { const d = polyDist(x, z, r.pts) / (r.w / 2) + wob * .35; if (d < 1.9) h = lerp(-2.6, h, sstep(.7, 1.8, d)); }
    if (def.sea) { const r = hyp(x, z) + (kal(x, z, .02) - .5) * 44; if (r > def.sea) h = lerp(h, -4, sstep(def.sea, def.sea + 24, r)); }
    /* `docks` ([x, z, half width, half depth]): deep basins with a quay wall round them and paving behind it */
    let apron = 0, wet = 9;
    for (const f of X.docks) { const d = boxD(x, z, f); wet = Math.min(wet, d); if (d < 22) { h = lerp(2.2, h, sstep(14, 22, d)); rock *= sstep(10, 22, d); apron = Math.max(apron, 1 - sstep(11, 16, d)); } }
    /* Ocean maps: open sea everywhere except the listed islands (ellipses) and land strips, with gentle beaches
       a landing craft can run onto and a shallow shelf around them. Lagoons are shallows; reefs are coral that
       neither ships nor troops can cross. */
    let reef = 0, land = 1;
    let rise = 0, quay = 0;
    if (coast) {
      const sd = coast.shore[i];
      rise = riseAt(x, z, i);
      if (sd < 0) h = lerp(beachH(-sd), clamp(2.15 + (n1 - .5) * 1.4 + (n2 - .5) * .5, 1.6, 2.9), sstep(8, 22, -sd));
      else { const u = Math.min(sd / 8, 1); h = lerp(lerp(.42 - 1.02 * u * (2 - u), -1.2, sstep(8, 40, sd)), -5, Math.min(coast.shelf ? sstep(0, 16, coast.shelf[i]) : 1, sstep(8, 24, sd))); }
      if (coast.quay && Math.abs(sd) < 40 && (quay = coast.quay(x, z)) > 0) h = lerp(h, sd < 0 ? Math.min(2.2, 2.2 + (sd + .8) * -2.2 * (sd > -.8)) : Math.max(2.2 - (sd + .8) * 2.2, -4.2), quay);
      h += rise;
      for (const s of X.reefs) { const d = polyDist(x, z, s.pts) - s.w / 2; if (d < 5 && sd > 0) { const k = 1 - sstep(-1, 5, d); h = lerp(h, .8 + n2 * .5, k); reef = Math.max(reef, k); rock = Math.max(rock, k); } }
    } else if (def.ocean) {
      let m = 0, floor = -4, near = 1e9;
      for (const f of X.isles) { const d = (ellD(x, z, f, false) - 1) * Math.min(f[2], f[3]); near = Math.min(near, d); m = Math.max(m, 1 - sstep(-4, 10, d + wob * 6)); }
      for (const s of X.strips) { const d = polyDist(x, z, s.pts) - s.w / 2; near = Math.min(near, d); m = Math.max(m, 1 - sstep(-4, 10, d + wob * 5)); }
      for (const f of X.lagoons) floor = lerp(-1.2, floor, sstep(.8, 1.12, ellD(x, z, f, false) + wob * .1));
      floor = lerp(-1.2, floor, sstep(8, 36, near + wob * 8));
      h = lerp(floor, h, m); land = m;
      for (const s of X.reefs) { const d = polyDist(x, z, s.pts) - s.w / 2 + wob * 4; if (d < 5 && h < .9) { const k = 1 - sstep(-1, 5, d); h = lerp(h, .8 + n2 * .5, k); reef = Math.max(reef, k); rock = Math.max(rock, k); } }
    }
    if (def.strait) { const S = def.strait, d = Math.abs(z) + (kal(x, z, .016) - .5) * S.wob; h = lerp(-4, h, sstep(S.w, S.w + 18, d)); }
    if (def.wet) { const [d, wall] = def.wet(x, z); if (d < 0) h = Math.min(h, lerp(wall ? -1 : .3, -4, Math.min(-d / (wall ? 1.5 : 8), 1))); else if (d < 9 && !wall && h > .3) h = lerp(.3, h, sstep(0, 9, d)); }
    const rd = roadSegs.length ? roadDist(x, z) : 99, hSea = h;
    fRoad[i] = rd;
    if (HS) HS[i] = h;
    /* a road bridge leaves the water under it alone */
    const decked = spans.length && h < 1 && spans.some(b => polyDist(x, z, b.pts) < b.w / 2 + 5);
    if (rd < 9 && !decked) { const k = 1 - sstep(1.5, 8, rd); h = lerp(h, coast ? 2.1 + rise : Math.max(Math.min(base, 3.4), 1.25), k); rock *= 1 - k; }
    let pad = apron;
    for (const s of X.starts) { const d = hyp(x - s[0], z - s[1]); if (d < 46) { const k = (1 - sstep(30, 46, d)) * land; h = lerp(h, 2.2, k); rock *= 1 - k; pad = Math.max(pad, def.rows ? 1 - sstep(16, 22, d) : 1 - sstep(8, 30, d + wob * 8)); } }
    for (const s of X.piles) { const d = hyp(x - s[0], z - s[1]); if (d < 15) { const k = 1 - sstep(8, 15, d); h = lerp(h, Math.max(h, 1.6), k); if (h > 4) h = lerp(h, 2.4, k); rock *= 1 - k; pad = Math.max(pad, (1 - sstep(3, 9, d)) * .7); } }
    for (const s of wells) { const d = hyp(x - s[0], z - s[1]); if (d < 13) { const k = 1 - sstep(6, 13, d); h = lerp(h, 2.2, k); rock *= 1 - k; if (X.derricks.includes(s)) pad = Math.max(pad, (1 - sstep(2, 7, d)) * .8); } }
    if (def.paved && land) for (const r of def.paved) { const d = ringIn(x, z, r); if (d > -9) { const k = sstep(-9, -3, d); h = lerp(h, 2.15 + rise, k); pad = Math.max(pad, k * .8); } }
    for (const s of sites) { const d = hyp(x - s[0], z - s[1]); if (d < Math.max(s[2] + 8, s[3] + 5)) { h = lerp(h, 2.2 + s[4] * .9, 1 - sstep(s[2], s[2] + 8, d)); pad = Math.max(pad, 1 - sstep(s[3], s[3] + 5, d)); } }
    for (const s of works) { const d = hyp(x - s[0], z - s[1]); if (d < 24) { const k = 1 - sstep(12, 24, d); h = lerp(h, 2.3, k); rock *= 1 - k; if (X.refineries.includes(s)) pad = Math.max(pad, 1 - sstep(8, 17, d + (def.rows ? 0 : wob * 4))); } }
    for (const s of X.yards) { const d = hyp(x - s[0], z - s[1]), r = s[2] ? 15 : 11; if (d < r + 5) pad = Math.max(pad, .4 * (1 - sstep(r - 7, r, d + (vnoise(x * .15 + 9, z * .15) - .5) * 9))); }
    for (let j = 0; j < X.forts.length; j++) { const s = X.forts[j], d = hyp(x - s[0], z - s[1]); if (d < 10) { const k = 1 - sstep(4.5, 10, d); h = lerp(h, fortH[j], k); rock *= 1 - k; pad = Math.max(pad, (1 - sstep(3, 7, d)) * .7); } }
    for (const t of X.towns) { const d = hyp(x - t[0], z - t[1]); if (d < t[2] + 10) { const k = 1 - sstep(t[2] - 2, t[2] + 10, d); h = lerp(h, clamp(h, 1.6, 3), k); rock *= 1 - k; if (fSite) fSite[i] = Math.max(fSite[i], pad); pad = Math.max(pad, k * .45); } }
    if (wet < 1) { h = lerp(-4, h, sstep(-1, 1, wet)); if (wet < -2) pad = 0; }
    /* the ground a bridge lands on stays low and level for 12 m so the deck's ramp meets it, and rises to either side over `banks` metres */
    for (const e of bridgeEnds) { const a = (x - e[0]) * e[2] + (z - e[1]) * e[3], n = Math.abs((x - e[0]) * e[3] - (z - e[1]) * e[2]); if (a > -6 && a < 17 && n < e[4] + 1 + banks && h > .42) h = lerp(h, Math.min(h, 1.4), (1 - sstep(12, 17, a)) * (1 - sstep(e[4] + 1, e[4] + 1 + banks, n))); }
    /* nothing built on a traced coast moves its waterline or flattens its beach */
    if (coast) { const sd = coast.shore[i]; if (sd >= 0) { h = hSea; pad = 0; } else if (sd > -12) h = lerp(Math.min(h, beachH(-sd) - sd * .025), sd > -1.6 ? hSea : h, quay); }
    /* a bridge lands on a level bank, or the high side of a slope would cover its ramp */
    if (coast) for (const e of bridgeEnds) { const a = (x - e[0]) * e[2] + (z - e[1]) * e[3], n = Math.abs((x - e[0]) * e[3] - (z - e[1]) * e[2]); if (h < 1.4 && a > -4 && a < 24 && n < e[4] + 6) h = lerp(h, 1.4, sstep(-4, 1, a) * (1 - sstep(14, 24, a)) * (1 - sstep(e[4] + .5, e[4] + 6, n))); }
    /* a paved shore that runs on under a bridge stays below its deck */
    if (def.paved && h > 1.4) for (const b of X.bridges) { const d = polyDist(x, z, b.pts) - b.w / 2; if (d < 5) h = lerp(h, Math.min(h, 1.4), 1 - sstep(1, 5, d)); }
    /* everything above is laid out on an even plain; here it goes up or down to its level, and cliffs are bare rock */
    if (lift) {
      h += LT[i];
      const E = ix < N ? 1 : 0, S = iz < N ? V : 0, W = ix ? 1 : 0, T = iz ? V : 0;
      rock = Math.max(rock, sstep(.42, .8, hyp((LT[i + E] - LT[i - W]) / ((E + W) * CS), (LT[i + S] - LT[i - T]) / ((S + T) / V * CS))));
    }
    const hit = crash && crash(x, z);
    if (hit) { const L0 = lift ? LT[i] * (1 - hit.cut) : 0; if (lift) h -= LT[i] * hit.cut; h += hit.up * sstep(-1, 11, X.roads.reduce((m, r) => r.w < 7 ? m : Math.min(m, polyDist(x, z, r.pts) - r.w / 2), 12)); if (hit.level) h = lerp(h, hit.level[0] + L0, hit.level[1]); h = Math.max(h, .72 + L0); rock = Math.max(rock * (hit.level ? 1 - hit.level[1] : 1), hit.bare); pad = 0; }
    HT[i] = h; fRock[i] = rock; fPad[i] = pad; if (fReef) fReef[i] = h > .3 ? reef : 0;
    }
    if (X.hollows.length) pools = digHollows({ X, HT, rock: fRock, V, HALF, seed: def.seed, keep: dry, road: fRoad, pad: fPad, level: waterAt });
  };
  shape();

  /* the big empty plots of a paved city are lawns with a walk round them */
  const lawn = [];
  if (def.paved && def.lots) {
    const free = new Float32Array(V * V).fill(-9), keep = [...sites, ...X.starts.map(s => [s[0], s[1], 0, 40]), ...X.piles.map(s => [s[0], s[1], 0, 7]), ...X.refineries.map(s => [s[0], s[1], 0, 16])];
    for (let iz = 0; iz < V; iz++) for (let ix = 0; ix < V; ix++) {
      const i = iz * V + ix; if (fPad[i] < .05 || fRoad[i] < 3.5 || coast && coast.shore[i] > -18) continue;
      const x = ix * CS - HALF, z = iz * CS - HALF; let d = fRoad[i] - 3.5;
      for (const s of keep) d = Math.min(d, hyp(x - s[0], z - s[1]) - Math.max(s[3], 8) - 5);
      for (const l of def.lots) { const a = x - l.x, b = z - l.z; if (Math.abs(a) > 26 || Math.abs(b) > 26) continue; const c = Math.cos(l.rot), s = Math.sin(l.rot); d = Math.min(d, hyp(Math.max(Math.abs(a * c + b * s) - l.w / 2, 0), Math.max(Math.abs(b * c - a * s) - l.d / 2, 0)) - 3); }
      free[i] = d;
    }
    const R = 5, w = Math.ceil(R / CS);
    for (let iz = w; iz < V - w; iz++) for (let ix = w; ix < V - w; ix++) {
      const i = iz * V + ix; if (free[i] <= -1) continue;
      let m = 99; for (let b = -w; b <= w; b++) for (let a = -w; a <= w; a++) if (free[i + b * V + a] > R) m = Math.min(m, hyp(a, b) * CS);
      const k = 1 - sstep(R - 1.5, R + 1.5, m); if (k > 0) { fPad[i] *= 1 - k; if (k > .9) lawn.push([ix * CS - HALF, iz * CS - HALF]); }
    }
    /* where people live the pavement is the walk along the street, and behind the fronts are gardens */
    if (def.gardens) for (let iz = 0; iz < V; iz++) for (let ix = 0; ix < V; ix++) {
      const i = iz * V + ix, x = ix * CS - HALF, z = iz * CS - HALF; if (fPad[i] < .05 || fRoad[i] < 2.5) continue;
      let k = sstep(2.5, 5.5, fRoad[i]) * def.gardens.reduce((m, r) => Math.max(m, sstep(-4, 0, ringIn(x, z, r))), 0);
      for (const s of keep) if (k > 0) k *= sstep(0, 5, hyp(x - s[0], z - s[1]) - Math.max(s[3], 8));
      fPad[i] *= 1 - k; if (k > .9 && (ix * 7 + iz * 13) % 5 === 0) lawn.push([x, z]);
    }
  }

  const getH = (x, z) => {
    const fx = clamp((x + HALF) / CS, 0, N - .001), fz = clamp((z + HALF) / CS, 0, N - .001), ix = fx | 0, iz = fz | 0, u = fx - ix, v = fz - iz, i = iz * V + ix;
    return lerp(lerp(HT[i], HT[i + 1], u), lerp(HT[i + V], HT[i + V + 1], u), v);
  };
  const fieldAt = (F, x, z) => {
    const fx = clamp((x + HALF) / CS, 0, N - .001), fz = clamp((z + HALF) / CS, 0, N - .001), ix = fx | 0, iz = fz | 0, u = fx - ix, v = fz - iz, i = iz * V + ix;
    return lerp(lerp(F[i], F[i + 1], u), lerp(F[i + V], F[i + V + 1], u), v);
  };
  const cwx = c => (c + .5) * CS - HALF, cellC = v => clamp(Math.floor((v + HALF) / CS), 0, N - 1), cellOf = (x, z) => cellC(z) * N + cellC(x);

  const slope = new Float32Array(N * N);
  for (let cz = 0; cz < N; cz++) for (let cx = 0; cx < N; cx++) {
    const i = cz * N + cx, a = HT[cz * V + cx], b = HT[cz * V + cx + 1], c = HT[(cz + 1) * V + cx], d = HT[(cz + 1) * V + cx + 1];
    const mn = Math.min(a, b, c, d), mx = Math.max(a, b, c, d); slope[i] = mx - mn;
    if (cx < 3 || cz < 3 || cx > N - 4 || cz > N - 4) blk[i] = 2;
    else if ((a + b + c + d) / 4 < waterAt((cx + .5) * CS - HALF, (cz + .5) * CS - HALF) + .42) blk[i] = 1;
    else if (mx - mn > 1.55) blk[i] = 2;
    else if (crash && crash(cwx(cx), cwx(cz))?.shut) blk[i] = 2;
    else if (fReef && Math.max(fReef[cz * V + cx], fReef[cz * V + cx + 1], fReef[(cz + 1) * V + cx], fReef[(cz + 1) * V + cx + 1]) > .35) blk[i] = 2;
  }
  for (const f of X.mesas) {
    const R = Math.max(f[2], f[3]) + 4;
    for (let z = f[1] - R; z <= f[1] + R; z += CS) for (let x = f[0] - R; x <= f[0] + R; x += CS) {
      if (Math.abs(x) > HALF - 2 || Math.abs(z) > HALF - 2) continue;
      const i = cellOf(x, z); if (fieldAt(fRock, x, z) > .55 && fieldAt(fRoad, x, z) > 4) blk[i] = 2;
    }
  }

  if (X.ranges.length) for (let i = 0; i < N * N; i++) if (!blk[i]) { const x = (i % N + .5) * CS - HALF, z = (Math.floor(i / N) + .5) * CS - HALF; if (fieldAt(fRoad, x, z) > 4 && X.ranges.some(f => ridge(x, z, f) > .1)) blk[i] = 2; }

  /* bridge decks: troops cross on top, boats pass underneath (blocker 5) */
  for (const b of X.bridges) for (let cz = 0; cz < N; cz++) for (let cx = 0; cx < N; cx++) {
    const i = cz * N + cx; if ((blk[i] === 1 || blk[i] === 2 || b.top && getH(cwx(cx), cwx(cz)) < b.top - 1) && polyDist(cwx(cx), cwx(cz), b.pts) < b.w / 2) blk[i] = 5;
  }

  const M = { def, bio, N, HALF, V, FN: N >> 1, HT, blk, slope, getH, cwx, cellC, cellOf, waterAt, X, starts: X.starts.map(s => ({ x: s[0], z: s[1] })), fRoad, fRock, fPad, fieldAt, fShore: coast && coast.shore, offCrash };
  M.piles = X.piles.map(p => ({ x: p[0], z: p[1], amt: 16000 }));
  M.derricks = X.derricks.map(p => ({ x: p[0], z: p[1] }));
  M.refineries = X.refineries.map(p => ({ x: p[0], z: p[1] }));
  M.forts = X.forts.map(p => ({ x: p[0], z: p[1] }));
  M.bridges = X.bridges;

  const inFarm = M.inFarm = (x, z, r = 0) => (def.sector?.farms || []).some(f => inPlot(f, x, z) > -r);
  /* from each yard to the nearest road (farm_tracks in land.rs) */
  const drives = X.yards.map(y => {
    let to = null, near = 1e9;
    for (const r of X.roads) for (let i = 1; i < r.pts.length; i++) {
      const [a, b] = [r.pts[i - 1], r.pts[i]], dx = b[0] - a[0], dz = b[1] - a[1], t = clamp(((y[0] - a[0]) * dx + (y[1] - a[1]) * dz) / (dx * dx + dz * dz), 0, 1), p = [a[0] + dx * t, a[1] + dz * t], d = hyp(p[0] - y[0], p[1] - y[1]);
      if (d < near) { near = d; to = p; }
    }
    return [[y[0], y[1]], to];
  });
  const clearOf = (x, z, r) => {
    if (inFarm(x, z, r)) return false;
    for (const s of X.starts) if (hyp(x - s[0], z - s[1]) < r + 36) return false;
    for (const s of X.piles) if (hyp(x - s[0], z - s[1]) < r + 9) return false;
    for (let k = 0; k < pools.length; k++) if (hyp(x - X.hollows[k][0], z - X.hollows[k][1]) < r + X.hollows[k][2] + 2 && pools[k].some(p => hyp(x - p[0], z - p[1]) < r + 2)) return false;
    for (const s of drives) if (polyDist(x, z, s) < r + 1.5) return false;
    for (const s of wells) if (hyp(x - s[0], z - s[1]) < r + 7) return false;
    for (const s of works) if (hyp(x - s[0], z - s[1]) < r + 13) return false;
    for (const s of X.forts) if (hyp(x - s[0], z - s[1]) < r + 6) return false;
    for (const s of sites) if (hyp(x - s[0], z - s[1]) < r + s[3]) return false;
    for (const s of X.marks) if (hyp(x - s[0], z - s[1]) < r + MARKS[s[3]][1]) return false;
    for (const s of X.heavyguns) if (hyp(x - s[0], z - s[1]) < r + 11) return false;
    if (fell.length && offCrash(x, z) < r) return false;
    if (onBridgeLine(x, z, r)) return false;
    return Math.abs(x) < HALF - 8 && Math.abs(z) < HALF - 8;
  };
  const markRect = (x, z, w, d, rot, val, test) => {
    const R = hyp(w, d) / 2 + CS, c = Math.cos(-rot), s = Math.sin(-rot), cells = [];
    for (let pz = z - R; pz <= z + R; pz += CS) for (let px = x - R; px <= x + R; px += CS) {
      const cx = cellC(px), cz = cellC(pz), wx = cwx(cx) - x, wz = cwx(cz) - z, lx = wx * c - wz * s, lz = wx * s + wz * c;
      if (Math.abs(lx) <= w / 2 + .4 && Math.abs(lz) <= d / 2 + .4) cells.push(cz * N + cx);
    }
    if (test) return cells.every(i => !blk[i]);
    for (const i of cells) blk[i] = val;
    return true;
  };

  for (const [x, z, rot, kind, a] of X.marks) for (const [l, w, on] of MARKS[kind][0]) markRect(x + Math.cos(rot + a) * on, z + Math.sin(rot + a) * on, l, w, rot + a, 2);

  /* civilian buildings */
  M.civ = []; M.lots = [];
  const CIV = { house: [6, 6], house2: [6, 8], shop: [8, 6], apt: [8, 10], warehouse: [10, 14], tower: [4, 4], station: [10, 8], silo: [4, 4], ruin: [8, 8], containers: [8, 14], tank: [8, 8] };
  for (const f of X.forts) { markRect(f[0], f[1], 6, 6, 0, 4); M.civ.push({ x: f[0], z: f[1], rot: 0, type: 'fort', w: 6, d: 6, seed: 1, y: getH(f[0], f[1]) }); }
  const KIND = { airfield: ['warehouse', 'warehouse', 'warehouse', 'tank', 'station', 'tower', 'containers'], port: ['containers', 'containers', 'containers', 'containers', 'warehouse', 'warehouse', 'tank', 'station', 'tower'], industrial: ['warehouse', 'warehouse', 'warehouse', 'tank', 'tank', 'silo', 'apt', 'ruin', 'station', 'containers'], tankfarm: ['tank', 'tank', 'tank', 'tank', 'warehouse', 'station', 'silo'] };
  const townList = (def.sector && def.sector.towns || []).map(t => [t, true]).concat((def.center && def.center.towns || []).map(t => [t, false]));
  /* `rows` in a map: its towns stand along their streets. Blocks of three or four houses face the road, smaller ones
     behind them, and after every block a lane that tanks fit through. Laid out once and turned, the same for every side. */
  /* What stands on a lot differs from side to side, so that no town shows it was copied. The ground is the same, and
     where troops can move in so is their number, give or take one. `park` and `yard` are paved lots without a house. */
  const LOTS = { shop: ['shop', 'house', 'shop'], station: ['station', 'shop', 'house'], tower: ['silo', 'garden'], silo: ['silo', 'garden'], ruin: ['ruin', 'park', 'tank', 'garden'], tank: ['tank', 'yard', 'ruin', 'park'], containers: ['containers', 'yard', 'containers', 'park'] };
  const gardens = [], corners = [], rowTown = ([tx, tz, tr, count, kind], isSector) => {
    const own = mkRng(def.seed * 97 + Math.round(tx * 7 + tz * 13)), own2 = mkRng(def.seed * 61 + Math.round(tx * 5 + tz * 11)), looks = Array.from({ length: def.sym }, (_, k) => k % 4), span = TAU / def.sym, big = tr > 30, tall = { tower: 0, silo: 0, station: 0 };
    const mine = (x, z) => hyp(x - tx, z - tz) <= tr && (isSector || ((Math.atan2(z, x) + TAU / 4 + span / 2 + TAU * 2) % TAU) < span);
    const max = isSector ? count : Math.round(count / def.sym); let n = 0, last = 0;
    const put = (x, z, rot, type) => {
      const [w, d] = CIV[type], at = [];
      if (!mine(x, z)) return false;
      for (let k = 0; k < def.sym; k++) { const a = k * span, [px, pz] = rot2(x, z, a); if (!clearOf(px, pz, Math.min(w, d) / 2 + 1) || fieldAt(fRoad, px, pz) < Math.min(w, d) / 2 + 1 || getH(px, pz) < 1.2 || !markRect(px, pz, w + .6, d + .6, rot + a, 0, true)) continue; at.push([px, pz, rot + a, k]); }
      /* the odd site in the way takes a house from one side, not from all */
      if (at.length < def.sym * .6) return false;
      last = (last + 1 + Math.floor(own() * 3)) % 4;
      const seed = Math.floor(own() * 2400), from = own2.int(0, 11);
      /* another design for every side, and square ones turned another way */
      for (const [px, pz, r, k] of at) {
        const v = own2.int(0, 3), t = LOTS[type]?.[(k + from) % LOTS[type].length] || type; looks[k] = (looks[k] + 1 + v % 3) % 4; markRect(px, pz, w, d, r, 4);
        if (t === 'garden') { gardens.push([px, pz, w, d, r]); continue; }
        if (!CIV[t]) { markRect(px, pz, w, d, r, 0); M.lots.push({ x: px, z: pz, rot: r, w, d, type: t }); continue; }
        const [tw, td] = CIV[t]; M.civ.push({ x: px, z: pz, rot: r + (tw === td ? [0, 1, 0, -1][v] * TAU / 4 : 0), type: t, w: tw, d: td, seed: ((seed + k * 977) % 2400) * 4 + looks[k], y: getH(px, pz) });
      }
      n++; return true;
    };
    const pick = list => { for (;;) { const t = list[Math.floor(own() * list.length)]; if (t in tall && tall[t]++ >= (big ? 2 : 1)) continue; return t; } };
    /* tall by the crossing, low at the edge of town */
    const front = far => kind === 'industrial' ? ['warehouse', 'tank', 'warehouse', 'station', 'silo', 'warehouse', 'containers', 'ruin', 'apt'] : kind === 'port' ? ['containers', 'warehouse', 'containers', 'station', 'tank'] : !big ? ['house', 'house2', 'shop', 'house', 'house2', 'tower'] : far < .62 ? ['apt', 'apt', 'apt', 'shop', 'tower', 'station'] : ['shop', 'house2', 'apt', 'warehouse', 'house', 'ruin'];
    const streets = X.roads.filter(r => r.w > 4 && !r.bare && polyDist(tx, tz, r.pts) < tr + r.w).sort((a, b) => b.w - a.w);
    for (const row of [0, 1]) for (const r of streets) for (const side of [1, -1]) {
      let block = 0, depth = 0, skip = 0, end = null, want = null, tries = 0;
      for (let i = 0; i < r.pts.length - 1; i++) {
        const [ax, az] = r.pts[i], [bx, bz] = r.pts[i + 1], l = hyp(bx - ax, bz - az), ux = (bx - ax) / l, uz = (bz - az) / l, fx = uz * side, fz = -ux * side;
        for (let s = skip; s < l && n < max;) {
          const type = want || pick(row ? kind ? ['tank', 'containers', 'silo', 'ruin', 'tank'] : ['house', 'house2', 'house', 'shop', 'silo'] : front(hyp(ax + ux * s - tx, az + uz * s - tz) / tr)), [w, d] = CIV[type];
          const away = r.w / 2 + Math.max(2.6, (15 - r.w) / 2) + d / 2 + (row ? kind ? 17 : 13 : 0), c = s + w / 2;
          if (put(ax + ux * c - fx * away, az + uz * c - fz * away, Math.atan2(-fx, fz), type)) {
            want = null; tries = 0;
            s += w + own.range(1.2, 2.6); depth++; end = [ax + ux * s - fx * (r.w / 2 + 3.4), az + uz * s - fz * (r.w / 2 + 3.4)];
            if (depth >= 3 + (block + row) % 2) { corners.push(end); s += 14; depth = 0; block++; }
          } else { want = ++tries % 4 ? type : null; if (!want && type in tall) tall[type]--; s += 2; if (depth) { corners.push(end); depth = 0; s += 10; } }
          skip = Math.max(0, s - l);
        }
      }
    }
  };
  for (const [t, isSector] of townList) {
    if (def.rows && t[4] !== 'airfield' && X.roads.some(r => r.w > 4 && polyDist(t[0], t[1], r.pts) < t[2])) { rowTown(t, isSector); continue; }
    const [tx, tz, tr, count] = t, big = tr > 30, kind = KIND[t[4]], placed = [];
    const base = rng.int(0, 3) * TAU / 4 + (big || kind ? 0 : rng.range(-.3, .3));
    const fits = (x, z, w, d, r2) => clearOf(x, z, 6) && fieldAt(fRoad, x, z) >= Math.max(w, d) / 2 + 1.5 && getH(x, z) >= 1.2 && markRect(x, z, w + 2, d + 2, r2, 0, true);
    for (let tries = 0, n = 0; tries < count * 80 && n < count; tries++) {
      const type = kind ? rng.pick(kind) : big ? rng.pick(['apt', 'apt', 'shop', 'warehouse', 'house2', 'station', 'tower', 'ruin', 'apt']) : rng.pick(['house', 'house', 'house2', 'shop', 'silo', 'tower']);
      const [w, d] = CIV[type], g = big ? 12 : kind ? 10 : 9;
      const lx = Math.round(rng.range(-tr, tr) / g) * g, lz = Math.round(rng.range(-tr, tr) / g) * g;
      if (hyp(lx, lz) > tr) continue;
      const [ox, oz] = rot2(lx, lz, base), rot = base + rng.int(0, 3) * TAU / 4;
      if (placed.some(p => hyp(p[0] - ox, p[1] - oz) < (big ? 11 : 9)) || ((type === 'tower' || type === 'silo' || type === 'ruin') && placed.filter(p => p[3] === type).length >= (big ? 2 : 1)) || !fits(tx + ox, tz + oz, w, d, rot)) continue;
      placed.push([ox, oz, rot, type, w, d]); n++;
    }
    const reps = isSector ? def.sym : 1;
    for (let k = 0; k < reps; k++) {
      const a = k * TAU / def.sym, [cx0, cz0] = rot2(tx, tz, a);
      for (const [ox, oz, rot, type, w, d] of placed) {
        const [rx, rz] = rot2(ox, oz, a), x = cx0 + rx, z = cz0 + rz, r2 = rot + a;
        if (!clearOf(x, z, 6) || fieldAt(fRoad, x, z) < Math.max(w, d) / 2 + 1.5 || getH(x, z) < 1.2) continue;
        if (!markRect(x, z, w + 2, d + 2, r2, 0, true)) continue;
        markRect(x, z, w, d, r2, 4);
        M.civ.push({ x, z, rot: r2, type, w, d, seed: rng.int(0, 9999), y: getH(x, z) });
      }
    }
  }

  /* `yards` ([x, z, big]): a farmstead, or a cottage and a silo, open towards its road, on ground levelled as for a
     refinery or a derrick. It pays nobody and is the same cover for every side. */
  X.yards.forEach(([x, z, big], n) => {
    const [, q] = drives[n], rot = Math.atan2(q[1] - z, q[0] - x);
    for (const [type, lx, lz] of big ? [['house2', -8, 0], ['house', 1.5, -8.5], ['silo', 1.5, 8]] : [['house', -3.5, -1], ['silo', 0, 5.5]]) {
      const [ox, oz] = rot2(lx, lz, rot), [w, d] = CIV[type], px = x + ox, pz = z + oz;
      if (!markRect(px, pz, w, d, rot, 0, true)) continue;
      markRect(px, pz, w, d, rot, 4); M.civ.push({ x: px, z: pz, rot, type, w, d, seed: M.civ.length * 7 + 1, y: getH(px, pz), yard: 1 });
    }
  });

  /* goods stacked along the quays of a dock */
  if (def.rows) for (const f of X.docks) for (const [side, across] of [[1, 0], [-1, 0], [1, 1], [-1, 1]]) {
    const len = across ? f[2] : f[3], off = side * ((across ? f[3] : f[2]) + 7.5), a = f[4] || 0;
    for (let t = 8 - len; t <= len - 8; t += 18) {
      const [ox, oz] = rot2(across ? t : off, across ? off : t, a), x = f[0] + ox, z = f[1] + oz;
      if (getH(x, z) < 1.4 || Math.max(Math.abs(x), Math.abs(z)) > HALF - 10 || fieldAt(fRoad, x, z) < 6.5 || M.civ.some(c => hyp(c.x - x, c.z - z) < 13)) continue;
      M.lots.push({ x, z, rot: a + across * Math.PI / 2, w: 8, d: 13.5, type: 'yard' });
    }
  }

  /* buildings a map places one by one: [{ x, z, rot, type, w, d }], `quay` ones close to a port */
  for (const { quay, ...l } of def.lots || []) {
    if (!quay && !clearOf(l.x, l.z, 2) || getH(l.x, l.z) < 1.4 || !markRect(l.x, l.z, l.w - 1.4, l.d - 1.4, l.rot, 0, true)) continue;
    markRect(l.x, l.z, l.w, l.d, l.rot, 4);
    /* four designs of each kind (seed % 4): not the one next door has */
    const next = [0, 0, 0, 0]; for (const c of M.civ) { const d = hyp(c.x - l.x, c.z - l.z); if (c.type === l.type && d < 45) next[c.seed % 4] += 1 / (d + 1); }
    let seed = Math.abs(Math.imul(Math.round(l.x * 8), 73856093) ^ Math.imul(Math.round(l.z * 8), 19349663)) % 9997; for (let k = seed, i = 1; i < 4; i++) if (next[(k + i) % 4] < next[seed % 4]) seed = k + i;
    M.civ.push({ ...l, seed: l.seed ?? seed, y: getH(l.x, l.z) });
  }

  if (def.rows) pavings(M, fSite);
  /* trees: generated per sector then rotated so every start sees the same forest */
  M.trees = [];
  const treeTypes = def.trees || bio.trees, tw = treeTypes.reduce((s, t) => s + t[1], 0);
  const pickTree = nearWater => { if (nearWater && !def.trees && treeTypes.some(t => t[0] === 'palm') && rng() < .7) return 'palm'; let r = rng() * tw; for (const t of treeTypes) { r -= t[1]; if (r <= 0) return t[0]; } return treeTypes[0][0]; };
  const tryTree = (x, z, type, block) => {
    if (!clearOf(x, z, 2) || def.bare?.(x, z) || def.works?.some(w => hyp(x - w[0], z - w[1]) < w[2])) return;
    const i = cellOf(x, z); if (blk[i]) return;
    const h = getH(x, z); if (h < .9 || fieldAt(fRoad, x, z) < 2.5 || fieldAt(fPad, x, z) > .3 || slope[i] > 1.1) return;
    if (block) blk[i] = 3;
    M.trees.push({ x, z, y: h, type: type || pickTree(h < 1.7), s: rng.range(.8, 1.3), rot: rng() * TAU });
  };
  const forestList = (def.sector && def.sector.forests || []).map(f => [f, true]).concat((def.center && def.center.forests || []).map(f => [f, false]));
  for (const [f, isSector] of forestList) {
    const [fx, fz, fr, dens] = f, pts = [];
    for (let z = -fr; z <= fr; z += CS) for (let x = -fr; x <= fr; x += CS) {
      const d = hyp(x, z) / fr; if (d > 1) continue;
      if (rng() < dens * (1.1 - d * d * .8) && vnoise((fx + x) * .09, (fz + z) * .09) > .32) pts.push([fx + x + rng.range(-.6, .6), fz + z + rng.range(-.6, .6)]);
    }
    for (let k = 0; k < (isSector ? def.sym : 1); k++) { const a = k * TAU / def.sym; for (const p of pts) { const [x, z] = rot2(p[0], p[1], a); tryTree(x, z, null, true); } }
  }
  /* a tree at the corner of a block, and groves of three to five at the foot of the cliffs */
  if (def.rows) {
    const own = mkRng(def.seed * 53 + 11), turned = (x, z, type) => { for (let k = 0; k < def.sym; k++) { const [a, b] = rot2(x, z, k * TAU / def.sym); tryTree(a, b, type, true); } };
    const kinds = treeTypes.filter(t => t[1] > 1).map(t => t[0]), sort = h => def.biome === 'desert' || def.biome === 'tropical' ? (own() < .75 ? 'palm' : kinds[0]) : kinds[Math.floor(own() * kinds.length)];
    for (const c of corners) if (own() < .85) turned(c[0], c[1], sort());
    for (const [gx, gz, w, d, r] of gardens) {
      markRect(gx, gz, w, d, r, 0); const type = sort();
      for (let v = 1 - d / 2; v < d / 2; v += 2.3) for (let u = 1 - w / 2; u < w / 2; u += 2.3) if (own() < .75) { const [a, b] = rot2(u + own() * .8, v + own() * .8, r); tryTree(gx + a, gz + b, own() < .8 ? type : sort(), true); }
    }
    const spots = [], grove = (x, z) => {
      spots.push([x, z]); const type = sort();
      for (let k = 0, m = own.int(3, 5), a = own() * TAU; k < m; k++) { const q = a + k * TAU / m + own.range(-.4, .4), e = k ? own.range(2.4, 4.4) : 0; turned(x + Math.cos(q) * e, z + Math.sin(q) * e, type); }
    };
    const sector = () => { for (;;) { const x = own.range(-HALF, HALF), z = own.range(-HALF, HALF); if ((Math.atan2(z, x) + TAU) % TAU < TAU / def.sym) return [x, z]; } };
    const alone = (x, z, r) => spots.every(s => hyp(s[0] - x, s[1] - z) > r);
    for (let tries = 0; tries < 4000 && spots.length < def.rows; tries++) {
      const [x, z] = sector(); if (blk[cellOf(x, z)] !== 2) continue;
      const gx = getH(x - 3, z) - getH(x + 3, z), gz = getH(x, z - 3) - getH(x, z + 3), l = hyp(gx, gz); if (l < 2.5) continue;
      let d = 1; while (d < 9 && blk[cellOf(x + gx / l * d, z + gz / l * d)] === 2) d++;
      const px = x + gx / l * (d + 4.5), pz = z + gz / l * (d + 4.5);
      if (d < 9 && getH(px, pz) > 1 && slope[cellOf(px, pz)] < .9 && alone(px, pz, 20)) grove(px, pz);
    }
    /* and a few in the open, where nothing else grows */
    for (let tries = 0, n = 0; tries < 900 && n < def.rows * .7; tries++) {
      const [x, z] = sector();
      if (blk[cellOf(x, z)] || !clearOf(x, z, 5) || fieldAt(fRoad, x, z) < 7 || !alone(x, z, 30) || M.trees.filter(t => hyp(t.x - x, t.z - z) < 17).length > 2) continue;
      grove(x, z); n++;
    }
  }
  for (const [x, z] of lawn) if (rng() < .03) tryTree(x + rng.range(-1, 1), z + rng.range(-1, 1), null, true);
  const nScatter = Math.round(N * N * CS * CS * (def.scatter ?? bio.scatter) / def.sym);
  for (let i = 0; i < nScatter; i++) {
    const x0 = rng.range(-HALF + 10, HALF - 10), z0 = rng.range(-HALF + 10, HALF - 10);
    for (let k = 0; k < def.sym; k++) { const [x, z] = rot2(x0, z0, k * TAU / def.sym); if (Math.abs(x) < HALF - 10 && Math.abs(z) < HALF - 10) tryTree(x, z, null, true); }
  }

  /* boulders along mesa feet and a few strays */
  M.rocks = [];
  for (let i = 0; i < N * 3; i++) {
    const x = rng.range(-HALF + 8, HALF - 8), z = rng.range(-HALF + 8, HALF - 8), rk = fieldAt(fRock, x, z), c = cellOf(x, z);
    if (blk[c] === 1 || blk[c] === 4 || getH(x, z) < .6 || onBridgeLine(x, z, 2) || def.bare?.(x, z)) continue;
    if ((rk > .05 && rk < .6) || rng() < .04) { if (!blk[c] && (!clearOf(x, z, 2) || fieldAt(fRoad, x, z) < 3)) continue; M.rocks.push({ x, z, y: getH(x, z), s: rng.range(.5, 1.9) * (rk > .05 ? 1.2 : .7), rot: rng() * TAU, seed: rng() }); }
  }

  /* and what has come down from the cliffs of a map with levels, a few heaps at the foot of each (`swept`: none) */
  if ((def.table || X.massifs.length) && !def.swept) {
    const own = mkRng(def.seed * 31 + 7), sec = (def.sector.mesas || []).length;
    for (let j = 0; j < sec; j++) {
      const f = X.mesas[j], pts = [];
      for (let g = 0, n = Math.round((f[2] + f[3]) / 9); g < n; g++) {
        const a = own() * TAU;
        for (let i = 0, m = 2 + Math.floor(own() * 3); i < m; i++) pts.push([a + own.range(-.22, .22) * (12 / Math.max(f[2], f[3])), 1.18 + own() * .16, i ? own.range(.4, 1) : own.range(1.2, 2.1), own() * TAU, own()]);
      }
      for (let k = 0; k < def.sym; k++) {
        const g = X.mesas[k * sec + j]; if (!g) continue;
        for (const [a, d, s, rot, seed] of pts) {
          const [ox, oz] = rot2(Math.cos(a) * d * f[2], Math.sin(a) * d * f[3], g[5] || 0), x = g[0] + ox, z = g[1] + oz, c = cellOf(x, z);
          if (Math.max(Math.abs(x), Math.abs(z)) > HALF - 4 || blk[c] === 1 || blk[c] === 4 || !clearOf(x, z, 3) || fieldAt(fRoad, x, z) < 3 || getH(x, z) < .6) continue;
          M.rocks.push({ x, z, y: getH(x, z), s, rot: rot + (g[5] || 0), seed });
        }
      }
    }
    /* and along the walls of the high ground: rubble below, now and then a slab about to follow it */
    const put = (x, z, s, rot, seed) => {
      for (let k = 0; k < def.sym; k++) {
        const [a, b] = rot2(x, z, k * TAU / def.sym), c = cellOf(a, b);
        if (Math.max(Math.abs(a), Math.abs(b)) > HALF - 4 || blk[c] === 1 || blk[c] === 4 || !clearOf(a, b, 3) || fieldAt(fRoad, a, b) < 3 || getH(a, b) < .6 || X.mesas.some(f => ellD(a, b, f, true) < 1.4)) continue;
        M.rocks.push({ x: a, z: b, y: getH(a, b), s, rot: rot + k * TAU / def.sym, seed });
      }
    };
    for (let i = 0; i < N * N; i++) {
      if (blk[i] !== 2) continue;
      const x = cwx(i % N), z = cwx(Math.floor(i / N)), turn = (Math.atan2(z, x) + TAU) % TAU;
      if (turn >= TAU / def.sym || own() > .022) continue;
      const gx = getH(x - 3, z) - getH(x + 3, z), gz = getH(x, z - 3) - getH(x, z + 3), l = hyp(gx, gz);
      if (l < 3) continue;
      const out = way => { for (let d = 1; d < 9; d++) { const p = [x + gx / l * d * way, z + gz / l * d * way]; if (blk[cellOf(p[0], p[1])] !== 2) return [x + gx / l * (d + .6) * way, z + gz / l * (d + .6) * way]; } };
      const foot = out(1), brink = out(-1);
      if (foot) for (let j = 0, m = 1 + Math.floor(own() * 3); j < m; j++) put(foot[0] + own.range(-2, 2), foot[1] + own.range(-2, 2), j ? own.range(.4, .9) : own.range(.9, 1.8), own() * TAU, own());
      if (brink && own() < .6) put(brink[0], brink[1], own.range(.6, 1.3), own() * TAU, own());
    }
  }

  /* boulders strewn over the hills, laid out once per hill and copied to its rotated twins */
  const secHills = (def.sector && def.sector.hills || []).length;
  for (let j = 0; j < X.hills.length; j++) {
    const f = X.hills[j];
    if (f[4] < 2.5 || f[6] > 0) continue;
    const pts = [];
    for (let i = 0, n = Math.round(Math.max(f[2], f[3]) * .6); i < n; i++) {
      const a = rng() * TAU, d = .25 + Math.sqrt(rng()) * .65;
      pts.push([Math.cos(a) * d * f[2], Math.sin(a) * d * f[3], rng.range(.45, 1.5), rng() * TAU, rng()]);
    }
    for (let k = 0, reps = f[6] === 0 ? def.sym : 1; k < reps; k++) {
      const g = f[6] === 0 ? X.hills[k * secHills + j] : f, a = g[5] || 0;
      for (const [lx, lz, s, rot, seed] of pts) {
        const [ox, oz] = rot2(lx, lz, a), x = g[0] + ox, z = g[1] + oz;
        if (blk[cellOf(x, z)] || !clearOf(x, z, 2) || fieldAt(fRoad, x, z) < 3) continue;
        M.rocks.push({ x, z, y: getH(x, z), s, rot: rot + a, seed });
      }
    }
  }

  /* Road bridges go in last, once everything else is laid out exactly as on the causeway map: the water comes
     back under each span, cells whose ground moved are re-graded, scenery that ended up in the water goes, and
     the span's cells become deck. */
  if (HS) {
    spans = roadBridges(X, HS, V, HALF);
    if (spans.length) {
      const was = HT.slice();
      X.bridges.push(...spans); setBridges(); shape();
      const moved = new Uint8Array(N * N);
      for (let cz = 3; cz < N - 3; cz++) for (let cx = 3; cx < N - 3; cx++) {
        const v = [cz * V + cx, cz * V + cx + 1, (cz + 1) * V + cx, (cz + 1) * V + cx + 1];
        if (v.every(k => HT[k] === was[k])) continue;
        const i = cz * N + cx, h = v.map(k => HT[k]), mn = Math.min(...h), mx = Math.max(...h);
        moved[i] = 1; slope[i] = mx - mn;
        if ((h[0] + h[1] + h[2] + h[3]) / 4 < waterAt((cx + .5) * CS - HALF, (cz + .5) * CS - HALF) + .42) blk[i] = 1;
        else if (mx - mn > 1.55) blk[i] = 2;
        else if (blk[i] === 1 || blk[i] === 2) blk[i] = 0;
      }
      const wet = (x, z) => blk[cellOf(x, z)] === 1 || spans.some(b => polyDist(x, z, b.pts) < b.w / 2 + 1);
      M.trees = M.trees.filter(t => !wet(t.x, t.z));
      M.rocks = M.rocks.filter(r => !wet(r.x, r.z));
      for (const t of [...M.trees, ...M.rocks]) if (moved[cellOf(t.x, t.z)]) t.y = getH(t.x, t.z);
      for (const b of spans) for (let cz = 0; cz < N; cz++) for (let cx = 0; cx < N; cx++) {
        const i = cz * N + cx; if ((blk[i] === 1 || blk[i] === 2) && polyDist(cwx(cx), cwx(cz), b.pts) < b.w / 2) blk[i] = 5;
      }
    }
  }
  /* nothing grows through a wall or a bridge (last, so that no other tree moves) */
  const pinned = t => M.civ.some(c => { const dx = t.x - c.x, dz = t.z - c.z, s = Math.sin(-c.rot), q = Math.cos(-c.rot); return Math.max(Math.abs(dx * q - dz * s) - c.w / 2, Math.abs(dx * s + dz * q) - c.d / 2) < .6 + t.s * .5; }) || X.bridges.some(b => polyDist(t.x, t.z, b.pts) < b.w / 2 + 2.2 * t.s);
  M.trees = M.trees.filter(t => { if (!pinned(t)) return true; const i = cellOf(t.x, t.z); if (blk[i] === 3) blk[i] = 0; return false; });
  M.roads = X.roads;
  M.buildSplat = () => buildSplat(M);
  M.miniColors = () => miniColors(M);
  return M;
}

/* Cracked clay in a desert lies where rain gathers: in the hollows and in long pans drawn out by the wind. Sand keeps
   the slopes and heaps up behind the rocks. */
const WIND = [-.872, -.49];
function clayAt(M, x, z) {
  const { getH, fieldAt, fRock } = M, h = getH(x, z);
  const round = r => { let s = 0; for (let k = 0; k < 8; k++) s += getH(x + Math.cos(k * TAU / 8) * r, z + Math.sin(k * TAU / 8) * r); return s / 8 - h; };
  const steep = Math.hypot(getH(x + 3, z) - getH(x - 3, z), getH(x, z + 3) - getH(x, z - 3)) / 6;
  let lee = 0; for (const [r, k] of [[4, 1], [10, .8], [17, .5]]) lee = Math.max(lee, k * clamp(fieldAt(fRock, x - WIND[0] * r, z - WIND[1] * r), 0, 1));
  const a = x * WIND[0] + z * WIND[1], c = z * WIND[0] - x * WIND[1], bend = (vnoise(a * .021, c * .034) - .5) * 26;
  const pan = 1 - Math.abs(fbm(a * .0125 + 3, (c + bend) * .036 + 7, 3) - .5) * 7;
  return clamp(sstep(.1, .75, pan * .75 + clamp(round(9) * .9 + round(22) * .5, -.7, .8) + (vnoise(x * .11, z * .11) - .5) * .3) - sstep(.1, .26, steep) - lee, 0, 1);
}

/* Towns in rows: a paved lot under every house, out to the street in front of it, and a pavement along the street from
   the first house to the last. Between the blocks the ground stays open, and what stands off by itself has only trodden
   earth round it. Nothing is paved on the floor of a works or up on the rocks. */
function pavings(M, site) {
  const { V, HALF, fPad, fRoad, civ, X, def } = M, streets = X.roads.filter(r => r.w >= 5.6);
  const off = c => c.type !== 'containers' && streets.every(r => polyDist(c.x, c.z, r.pts) - r.w / 2 > Math.max(c.w, c.d) / 2 + 9);
  M.lots = M.lots.filter(l => l.type !== 'park' || !off(l));
  const homes = civ.filter(c => c.type !== 'fort' && !c.yard).concat(M.lots).map(c => ({ ...c, off: off(c) }));
  for (let i = 0; i < V * V; i++) {
    const x = (i % V) * CS - HALF, z = Math.floor(i / V) * CS - HALF, inTown = X.towns.some(t => hyp(x - t[0], z - t[1]) < t[2] + 10);
    if ([...def.works || [], ...def.crags || []].some(w => hyp(x - w[0], z - w[1]) < w[2])) { fPad[i] = 0; continue; }
    let k = sstep(.28, .6, inTown ? site[i] : fPad[i]);
    let kerb = null;
    if (k < 1) for (const c of homes) {
      const dx = x - c.x, dz = z - c.z, far = hyp(dx, dz); if (far > 24) continue;
      const s = Math.sin(-c.rot), q = Math.cos(-c.rot), u = dx * q - dz * s, v = dx * s + dz * q;
      const out = Math.max(Math.abs(u) - c.w / 2, Math.abs(v) - c.d / 2) - 2;
      if (c.off) { k = Math.max(k, .42 * (1 - sstep(-1, 3.5, out + (vnoise(x * .17 + 9, z * .17) - .5) * 6))); continue; }
      if (Math.abs(u) < c.w / 2 + 8 && far < 22) { kerb ??= streets.reduce((m, r) => Math.min(m, polyDist(x, z, r.pts) - r.w / 2), 9); k = Math.max(k, 1 - sstep(2, 3.6, kerb)); }
      k = Math.max(k, clamp(.5 - out / 3, 0, 1));
    }
    fPad[i] = k;
  }
}

/* RGBA weights: R alt ground, G rock, B road, A pad. Base layer is whatever is left. */
function buildSplat(M) {
  const { N, HALF, fRoad, fRock, fPad, fShore, fieldAt, getH, bio, def, X } = M, SP = N * 2, data = new Uint8Array(SP * SP * 4);
  for (let pz = 0; pz < SP; pz++) for (let px = 0; px < SP; px++) {
    const x = (px + .5) / SP * HALF * 2 - HALF, z = (pz + .5) / SP * HALF * 2 - HALF, i = (pz * SP + px) * 4;
    const h = getH(x, z), n = fbm(x * .035 + 3, z * .035 + 7, 3), nf = vnoise(x * .9, z * .9);
    const dh = Math.abs(getH(x + 1, z) - getH(x - 1, z)) + Math.abs(getH(x, z + 1) - getH(x, z - 1));
    let rock = clamp(Math.max(fieldAt(fRock, x, z) * 1.5 - .1, (dh - .9) * 1.4) + (nf - .5) * .25, 0, 1);
    /* the brink of a cliff is no clean line: bare rock shows a few metres back from it, here and there, and the rest of
       the top lies under sand or turf */
    if (def.table || X.massifs.length || def.biome === 'desert') {
      let near = 0, foot = false;
      for (const [r, w] of [[1.8, .5], [3.4, .3], [5.4, .2]]) {
        let m = 0; for (let k = 0; k < 8; k++) { const d = h - getH(x + Math.cos(k * TAU / 8) * r, z + Math.sin(k * TAU / 8) * r); m = Math.max(m, d); if (d < -1.4) foot = true; }
        near += w * sstep(1.4, 2.6, m);
      }
      if (near > 0) rock = Math.max(rock, sstep(.5, .68, near * .62 + vnoise(x * .17 + 5, z * .17) * .5 + (nf - .5) * .3));
      else if (!foot && dh < .6) rock *= .55;
    }
    const rd = Math.max(fieldAt(fRoad, x, z), 1 - M.offCrash(x, z) * 1.5) + (nf - .5) * .7;
    const rd0 = Math.max(fieldAt(fRoad, x, z), 1 - M.offCrash(x, z) * 1.5), road = 1 - sstep(-1.2, 1.2, rd0), roadT = clamp(.5 - rd0 / 4, 0, 1), shoulder = (1 - sstep(.5, 3.2, rd)) * .55;
    const pad = clamp(fieldAt(fPad, x, z) * 1.25 + (def.rows ? 0 : (nf - .5) * .3), 0, 1) * (1 - road);
    let alt = clamp(sstep(.48, .64, n) * .85 + shoulder + (1 - sstep(.5, 1.5 + nf * .5, h)), 0, 1);
    /* traced coasts: sand from the seabed up over the beach, scrub behind it with a few bare patches */
    if (fShore) alt = clamp(sstep(-15 - nf * 2, -9, fieldAt(fShore, x, z)) + sstep(.6, .72, n) * .5 + shoulder, 0, 1);
    else if (def.biome === 'desert') alt = clamp(clayAt(M, x, z) * .9 + shoulder * .6 + (1 - sstep(.5, 1.5 + nf * .5, h)), 0, 1);
    if (bio.ice && h < .5) alt = 0;
    rock *= (1 - road) * (1 - pad * .8); alt *= (1 - road) * (1 - rock) * (1 - pad);
    data[i] = alt * 255; data[i + 1] = rock * 255; data[i + 2] = roadT * 255; data[i + 3] = pad * 255;
  }
  return { data, SP };
}

function miniColors(M) {
  const { N, bio, getH, cwx, blk, fieldAt, fRoad, fRock, fPad, fShore, X, def } = M, out = new Uint8ClampedArray(N * N * 4);
  const mix = (a, b, t) => [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)];
  /* on a map with levels: high ground paler, a bright rim and a dark foot along every cliff, ramps in the colour of a track */
  const levels = def.table || [X.plateaus, X.massifs, X.basins, X.valleys, X.ramps].some(l => l.length), track = mix(bio.road, [214, 190, 150], .75);
  /* asphalt stands out, what is only driven in does not */
  const dirt = X.roads.filter(r => r.w < 5.6), streets = X.roads.filter(r => r.w >= 5.6), on = (l, x, z) => l.reduce((d, r) => Math.max(d, r.w / 2 - polyDist(x, z, r.pts)), -9);
  const within = (l, x, z) => (l || []).reduce((k, w) => Math.max(k, 1 - sstep(w[2] - 2, w[2] + 9, hyp(x - w[0], z - w[1]))), 0);
  for (let cz = 0; cz < N; cz++) for (let cx = 0; cx < N; cx++) {
    const x = cwx(cx), z = cwx(cz), h = getH(x, z) - M.waterAt(x, z), i = (cz * N + cx) * 4;
    let c = mix(bio.base, bio.alt, sstep(.45, .65, fbm(x * .035 + 3, z * .035 + 7, 3)));
    if (fShore) c = mix(bio.base, [238, 226, 190], clamp(sstep(-15, -9, fieldAt(fShore, x, z)) + sstep(.6, .72, fbm(x * .035 + 3, z * .035 + 7, 3)) * .4, 0, 1));
    for (const f of def.sector?.farms || []) if (inPlot(f, x, z) > 0) c = [[196, 166, 92], [92, 118, 58], [188, 168, 110], [104, 80, 58], [206, 186, 60], [84, 124, 48], [112, 134, 156]][f[5]];
    c = mix(c, bio.rock, clamp(fieldAt(fRock, x, z) * 1.5, 0, 1));
    c = mix(c, bio.pad, clamp(fieldAt(fPad, x, z), 0, 1));
    if (def.works) c = mix(c, [88, 80, 74], .9 * within(def.works, x, z) * (1 - sstep(def.table - 1.5, def.table - .3, h)));
    if (def.crags) c = mix(c, mix([148, 138, 118], bio.rock, sstep(.4, .6, vnoise(x * .09, z * .09))), .8 * within(def.crags, x, z) * sstep(8, 10, h));
    const near = fieldAt(fRoad, x, z) < 1.5, street = near ? sstep(-1, .5, on(streets, x, z)) : 0;
    if (near) c = mix(mix(c, track, .6 * sstep(-.8, .8, on(dirt, x, z))), bio.road, street);
    if (M.offCrash(x, z) < 2) c = mix(c, [64, 56, 50], .75 * sstep(2, -2.5, M.offCrash(x, z)));
    if (h < .4) c = fShore ? mix(mix([150, 226, 206], bio.shallow, sstep(.4, -.7, h)), bio.deep, sstep(-1.5, -4.2, h)) : mix(bio.shallow, bio.deep, sstep(.3, -2, h));
    if (bio.ice && h < .4) c = [196, 216, 228];
    let sh = clamp(1 + (getH(x - 2, z - 2) - getH(x + 2, z + 2)) * .09, .6, 1.35);
    if (levels && h > .4) {
      for (const r of X.ramps) c = mix(c, track, .7 * (1 - street) * (1 - sstep(-1, 1.5, polyDist(x, z, r.pts) - r.w / 2)));
      const by = h - (getH(x - 5, z) + getH(x + 5, z) + getH(x, z - 5) + getH(x, z + 5)) / 4;
      if (def.snowline && fieldAt(fRoad, x, z) > 1) c = mix(c, [226, 232, 242], .85 * sstep(def.snowline - 4, def.snowline + 6, h + (vnoise(x * .12, z * .12) - .5) * 8) * (1 - .7 * clamp(fieldAt(fPad, x, z), 0, 1)));
      sh = clamp(sh * lerp(.86, 1.16, sstep(2, 14, h)) + clamp(by * .07, -.3, .3), .42, 1.5);
    }
    if (blk[cz * N + cx] === 3) c = mix(c, [40, 70, 36], .6);
    if (blk[cz * N + cx] === 4) c = [150, 144, 132];
    if (blk[cz * N + cx] === 5) c = [168, 166, 160];
    out[i] = c[0] * sh; out[i + 1] = c[1] * sh; out[i + 2] = c[2] * sh; out[i + 3] = 255;
  }
  return out;
}
