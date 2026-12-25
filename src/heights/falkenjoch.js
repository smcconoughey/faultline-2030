/* Falkenjoch: five armies in the valleys round one great alpine massif. Laid out from a 512 pixel sketch, 1.5 m to
   the pixel, north up: P() turns its pixels into map metres. A river system parts the valleys, and the only ways from
   one to the next are the gaps the sketch leaves in it. Behind them a narrow strip of low ground runs all round the
   foot of the massif, so the way from any valley to any other need not lead through a base. The massif stands 12 m
   over it and has four ramps, one behind each gap that leads to its foot. */
import { LOTS } from './falkenjoch_town.js';
import { segDist } from '../util.js';

const TOP = 12;
const P = (x, y) => [Math.round((x - 256) * 1.5), Math.round((y - 256) * 1.5)];
const L = (...l) => l.map(p => P(p[0], p[1])), at = (l, ...o) => l.map(p => [...P(p[0], p[1]), ...o, ...p.slice(2)]);

const near = (l, r) => Math.min(...r.pts.slice(1).map((b, i) => segDist(l.x, l.z, r.pts[i][0], r.pts[i][1], b[0], b[1]))) - r.w / 2;

/* farmland: a block of w by d metres round a point of the sketch, cut across into strips of about even width with a
   grass balk between them, each under a crop of its own (`Crop` in roadside.rs). Troops and buildings go straight over. */
const GRAIN = 0, GREENS = 1, BALES = 2, PLOUGH = 3, RAPE = 4, CORN = 5, FLAX = 6, BALK = 2.4;
const farm = (x, y, w, d, turn, ...crops) => {
  const [cx, cz] = P(x, y), a = turn * Math.PI / 180, share = crops.map((_, i) => 1 + .3 * Math.sin(x + i * 2.4)), all = share.reduce((p, q) => p + q);
  let u = -w / 2;
  return crops.map((c, i) => {
    const s = w * share[i] / all, m = u + s / 2, r2 = v => Math.round(v * 100) / 100; u += s;
    /* rows run the long way */
    const l = d / 2, b = (s - BALK) / 2, up = l > b;
    return [r2(cx + m * Math.cos(a)), r2(cz + m * Math.sin(a)), r2(Math.max(l, b)), r2(Math.min(l, b)), r2(a + (up ? Math.PI / 2 : 0)), c];
  });
};

export const FALKENJOCH = {
  id: 'falkenjoch', name: 'Falkenjoch', players: 5, N: 384, biome: 'temperate', sym: 1, seed: 197, desktop: true, swept: true, snowline: 12.5, dry: 1.3,
  desc: 'Five valleys in the Alps around one great massif. Rivers part the valleys from the narrow way round its foot, which joins them all, and the few gaps in between are easy to hold; only the south-eastern valley has a bridge. Four ramps lead up to a fortified town on the high plateau: an airfield that brings in fresh troops, a tank works, a gold reserve, a command bunker, a radar, a hospital and heavy fortress guns, all for whoever takes them.',
  trees: [['pine', 7], ['birch', 1], ['oak', 1]], scatter: .0045,
  lots: [],
  sector: {
    starts: L([285, 78], [408, 232], [428, 428], [222, 424], [68, 290]),
    /* the high plateau: the field in the north-west, the neck, and the town on the spur above the river junction */
    massifs: [{ h: TOP, pts: L([-20, -20], [139, -20], [139, 30], [134, 70], [133, 100], [142, 122], [160, 123], [176, 122], [206, 146], [236, 160], [262, 173], [288, 185], [298, 199], [297, 214], [289, 228], [298, 244], [301, 285], [299, 303], [290, 311], [262, 309], [240, 304], [222, 299], [206, 306], [186, 304], [174, 291], [162, 269], [151, 246], [140, 222], [122, 198], [105, 180], [84, 163], [42, 156], [-20, 166]) }],
    ramps: [
      { pts: L([113, 128], [153, 111]), w: 15, h: [TOP, 0] },
      { pts: L([42, 135], [40, 176]), w: 15, h: [TOP, 0] },
      { pts: L([263, 226], [304, 233]), w: 15, h: [TOP, 0] },
      { pts: L([222, 277], [228, 318]), w: 15, h: [TOP, 0] },
    ],
    /* mountains: nobody crosses them */
    ranges: [
      /* the two inland ranges of the sketch */
      { pts: L([412, 52], [446, 72], [424, 92], [452, 112], [404, 128], [364, 149]), w: 58, h: 17 },
      { pts: L([138, 384], [126, 398], [104, 412], [66, 432]), w: 48, h: 16 }, { pts: L([104, 412], [122, 442]), w: 40, h: 13 },
      /* the crest behind the plateau and the crags on it */
      { pts: L([-4, -4], [40, 0], [84, 6], [134, -4]), w: 52, h: 15 }, { pts: L([-4, -4], [2, 44], [-2, 96], [2, 128]), w: 46, h: 14 },
      { pts: L([90, 150], [108, 157]), w: 24, h: 7 }, { pts: L([190, 158], [212, 166]), w: 28, h: 7 },
      /* round the edge of the map */
      { pts: L([196, -4], [250, 2], [320, -2], [396, 2]), w: 34, h: 13 }, { pts: L([396, 2], [470, -4], [516, 0], [508, 60], [516, 140], [508, 210], [514, 280]), w: 42, h: 16 },
      { pts: L([-4, 372], [6, 420], [-2, 470], [6, 516]), w: 42, h: 15 }, { pts: L([6, 516], [90, 506], [170, 514], [240, 508], [306, 516]), w: 40, h: 14 },
    ],
    hills: at([[352, 96, 26, 22, 4.5], [352, 292, 22, 14, 3.5], [392, 396, 18, 14, 3], [462, 372, 20, 26, 4], [30, 330, 24, 22, 4.5],
      /* on the plateau */
      [92, 34, 26, 22, 4], [178, 206, 24, 20, 4], [250, 246, 20, 18, 3]]),
    rivers: [
      { pts: L([167, -20], [168, 22], [164, 48]), w: 22 },
      { pts: L([192, 87], [204, 105], [223, 119], [251, 131], [278, 146], [306, 158], [324, 172], [332, 189], [333, 206]), w: 18 },
      { pts: L([343, 262], [335, 278], [343, 300], [346, 330]), w: 18 },
      { pts: L([350, 328], [390, 316], [420, 324], [450, 338]), w: 38 },
      { pts: L([342, 330], [336, 360], [335, 400], [334, 440]), w: 36 },
      { pts: L([335, 340], [316, 354], [290, 362], [256, 355]), w: 18 },
      { pts: L([211, 343], [190, 342], [168, 331], [148, 310], [133, 284], [122, 259], [112, 238], [98, 221], [80, 210], [58, 204]), w: 18 },
      { pts: L([-20, 203], [12, 200]), w: 18 },
      /* the lake and the bay past the south-east valley */
      { pts: L([326, 492], [380, 516], [440, 512], [530, 512]), w: 40 }, { pts: L([530, 306], [500, 314]), w: 34 }, { pts: L([520, 310], [514, 400], [518, 530]), w: 30 },
    ],
    roads: [
      /* northern valley */
      { pts: L([153, 111], [156, 88], [172, 70], [200, 72], [240, 84], [285, 78]), w: 6 }, { pts: L([285, 78], [322, 96], [336, 130], [350, 166], [355, 200], [346, 224], [330, 236]), w: 6 },
      { pts: L([285, 78], [300, 40], [346, 26], [400, 24], [460, 26], [486, 60], [486, 130], [470, 160]), w: 5 }, { pts: L([200, 72], [214, 36], [252, 26], [300, 40]), w: 4.5 },
      /* eastern valley */
      { pts: L([470, 160], [430, 164], [374, 170], [355, 200]), w: 5 }, { pts: L([470, 160], [474, 220], [458, 236], [408, 232]), w: 6 }, { pts: L([408, 232], [372, 222], [330, 236]), w: 6 },
      { pts: L([458, 236], [470, 290], [474, 332], [466, 364], [428, 428]), w: 6 },
      /* round the massif at its foot, from gap to gap */
      { pts: L([153, 111], [164, 104], [181, 107], [212, 132], [245, 147], [272, 160], [298, 174], [311, 189], [314, 214], [318, 242]), w: 4 },
      { pts: L([234, 333], [204, 325], [181, 318], [163, 299], [149, 276], [137, 250], [126, 229], [110, 209], [92, 191], [66, 183], [40, 176]), w: 4 },
      { pts: L([330, 236], [318, 242], [304, 233]), w: 5 }, { pts: L([318, 242], [318, 290], [311, 317], [292, 331], [262, 330], [234, 333], [228, 318]), w: 4 },
      /* southern and south-eastern valleys */
      { pts: L([234, 333], [232, 346], [226, 372], [222, 424]), w: 6 }, { pts: L([222, 424], [262, 458], [300, 466], [336, 467], [372, 462], [428, 428]), w: 6 },
      { pts: L([226, 372], [272, 384], [300, 400], [292, 428], [262, 458]), w: 4.5 }, { pts: L([428, 428], [400, 380], [380, 362]), w: 6 },
      /* the bridge from there to the foot of the massif */
      { pts: L([380, 362], [315, 305]), w: 6 },
      /* western valley, and the way round its range */
      { pts: L([40, 176], [36, 198], [40, 236], [68, 290]), w: 6 }, { pts: L([68, 290], [106, 344], [146, 354], [184, 366], [226, 372]), w: 5 }, { pts: L([68, 290], [34, 356], [32, 430], [60, 470], [130, 474], [222, 424]), w: 4.5 },
      /* up on the plateau */
      { pts: L([113, 128], [92, 122], [70, 118], [42, 135]), w: 6 }, { pts: L([92, 122], [94, 84], [76, 66]), w: 7 }, { pts: L([113, 128], [136, 152], [162, 178], [196, 206], [214, 224]), w: 6 },
      { pts: L([214, 224], [240, 226], [263, 226]), w: 6 }, { pts: L([214, 224], [218, 250], [222, 277]), w: 6 }, { pts: L([240, 226], [262, 206], [276, 200]), w: 4.5 }, { pts: L([218, 250], [250, 272], [274, 281]), w: 4.5 }, { pts: L([218, 250], [190, 256], [176, 262]), w: 4.5 },
      { pts: L([70, 118], [40, 96], [28, 66]), w: 4.5 },
      { pts: L([162, 178], [190, 178], [238, 188], [262, 206]), w: 4 }, { pts: L([238, 188], [240, 226], [238, 252], [250, 272]), w: 4 }, { pts: L([196, 206], [184, 226], [190, 256]), w: 4 },
    ],
    forests: at([[222, 52, 24, .55], [340, 100, 14, .5], [360, 60, 24, .5], [226, 92, 11, .5], [440, 196, 22, .55], [372, 262, 20, .5], [488, 250, 16, .45], [486, 100, 14, .5], [440, 292, 16, .45],
      [388, 352, 18, .45], [462, 400, 18, .45], [388, 470, 16, .45], [470, 466, 18, .5], [178, 386, 13, .5], [260, 408, 18, .5], [150, 460, 14, .5], [296, 484, 18, .45], [280, 380, 16, .4], [110, 482, 14, .5],
      [24, 268, 22, .5], [96, 268, 12, .5], [80, 354, 26, .55], [122, 336, 8, .45], [22, 392, 11, .5], [84, 176, 8, .4],
      [116, 40, 18, .45], [60, 24, 18, .5], [20, 116, 16, .5], [120, 96, 14, .4], [150, 190, 16, .5], [172, 230, 14, .45], [262, 188, 12, .4], [270, 268, 14, .4], [196, 286, 12, .4]]),
    /* paved, but without houses of its own */
    towns: at([[215, 226, 34, 0], [242, 246, 22, 0], [84, 56, 22, 0]]),
    farms: [
      ...farm(388, 191, 58, 38, 3, PLOUGH, GRAIN, GREENS, PLOUGH), ...farm(434, 272, 58, 44, -6, RAPE, PLOUGH, CORN),
      ...farm(272, 412, 48, 44, 8, GREENS, GRAIN, FLAX), ...farm(167, 417, 58, 46, -12, CORN, BALES, RAPE, GREENS), ...farm(226, 480, 64, 26, 0, GRAIN, PLOUGH, FLAX),
      ...farm(368, 440, 38, 34, 4, FLAX, GRAIN), ...farm(478, 428, 38, 58, 0, GREENS, RAPE),
      ...farm(288, 122, 62, 28, 26, BALES, CORN, PLOUGH), ...farm(63, 240, 44, 36, 34, GRAIN, GREENS), ...farm(110, 314, 34, 40, -24, RAPE, BALES),
    ],
    piles: at([[262, 56], [308, 60], [270, 104], [316, 78], [348, 124], [204, 50], [424, 210], [424, 250], [386, 250], [412, 200], [488, 190], [356, 244], [404, 414], [452, 412], [410, 452], [452, 446], [482, 388], [376, 420], [398, 344],
      [198, 408], [246, 404], [200, 444], [238, 450], [288, 456], [150, 474], [90, 272], [44, 276], [54, 312], [92, 308], [22, 236], [112, 352],
      /* the riches of the plateau */
      [50, 60], [106, 66], [60, 96], [112, 112], [178, 186], [232, 188], [206, 258], [256, 254], [274, 238], [238, 284]]),
    /* most of the oil lies behind the two ranges */
    derricks: at([[384, 38], [438, 38], [470, 66], [472, 94], [474, 122], [420, 153], [394, 94],
      [48, 362], [86, 376], [48, 416], [58, 454], [90, 456], [40, 478], [146, 438],
      /* one near every base, two on the plateau */
      [330, 48], [464, 208], [440, 378], [460, 474], [252, 372], [22, 300], [56, 82], [252, 208]]),
    refineries: at([[374, 88], [452, 144], [472, 346], [268, 478], [60, 392], [66, 40], [188, 268]]),
    forts: at([[182, 58], [48, 192], [322, 222], [246, 340], [462, 322], [344, 456], [284, 246], [132, 170]]),
    airheads: at([[78, 52]]), batteries: at([[126, 78], [66, 146], [288, 204], [246, 293]]),
    radars: at([[28, 56]]), hospitals: at([[182, 244]]), armsworks: at([[246, 262]]), bunkers: at([[142, 176]]), banks: at([[216, 206]]),
  },
};
/* metres in from the edge of a plot, negative outside */
export const inPlot = ([x, z, l, d, a], px, pz) => { const c = Math.cos(a), s = Math.sin(a), u = px - x, v = pz - z; return Math.min(l - Math.abs(u * c + v * s), d - Math.abs(v * c - u * s)); };
/* no house on a road or in a field */
FALKENJOCH.lots = LOTS.filter(l => FALKENJOCH.sector.farms.every(f => inPlot(f, l.x, l.z) < -Math.max(l.w, l.d) / 2) && FALKENJOCH.sector.roads.every(r => near(l, r) > Math.min(l.w, l.d) / 2 + .6));
