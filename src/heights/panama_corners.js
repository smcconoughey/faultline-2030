/* The four corners of the Panama Canal map: Colon, Fort Sherman, Panama City and Howard Field, each with its streets,
   houses, woods and paving. Every corner is laid out in the same frame: `a` metres from the middle of the map towards
   its own ocean, `c` metres from the canal, so the same numbers are the same ground for all four teams. */
const R2 = Math.SQRT1_2, rnd = v => Math.round(v * 10) / 10;
/* [width, depth] of every kind of building, front along the width (src/models_panama.js) */
export const SIZE = {
  twist: [15, 15], sail: [26, 16], twins: [28, 15], condo: [18, 11], pointtower: [13, 13], banktower: [14, 14], office: [16, 12], mall: [28, 18],
  arcade: [12, 11], cornerhouse: [12, 11], tenement: [24, 11], steeple: [12, 23], oldhotel: [26, 16], freezone: [22, 16], bandstand: [7, 7],
  barracks: [26, 12], casemate: [26, 16], quonset: [9, 14], lookout: [6, 6], tent: [6, 7],
  hangar: [36, 28], ctower: [10, 10], quarters: [14, 11], fuelfarm: [26, 16], radome: [10, 10],
};
const LOTS = [], ROADS = [], WOODS = [], PAVED = [], LEVEL = [];
const SEA = [1, 0], LAND = [-1, 0], CANAL = [0, -1], OUT = [0, 1];

function corner(p, q) {
  const at = (a, c) => [rnd((a * p + c * q) * R2), rnd((a * p - c * q) * R2)];
  const K = { at };
  /* one building, its middle at a, c and its front towards f */
  K.put = (type, a, c, f, o) => { const [x, z] = at(a, c), dx = (f[0] * p + f[1] * q) * R2, dz = (f[0] * p - f[1] * q) * R2, [w, d] = SIZE[type]; LOTS.push({ x, z, rot: Math.round(Math.atan2(-dx, dz) * 1e4) / 1e4, type, w, d, ...o }); };
  /* houses side by side with their fronts on the line from [a, c] to [a, c], the ground left over shared out between them; a number is a gap */
  K.row = (types, [a0, c0], [a1, c1], f) => {
    const L = Math.hypot(a1 - a0, c1 - c0), u = (a1 - a0) / L, v = (c1 - c0) / L, W = types.map(t => typeof t === 'number' ? t : SIZE[t][0]), gap = types.length > 1 ? (L - W.reduce((s, w) => s + w, 0)) / (types.length - 1) : 0;
    let s = types.length > 1 ? 0 : (L - W[0]) / 2;
    types.forEach((t, i) => { if (typeof t !== 'number') { const m = s + W[i] / 2, d = SIZE[t][1] / 2; K.put(t, a0 + u * m - f[0] * d, c0 + v * m - f[1] * d, f); } s += W[i] + gap; });
  };
  K.road = (w, ...pts) => ROADS.push({ pts: pts.map(([a, c]) => at(a, c)), w });
  K.wood = (...l) => { for (const [a, c, r, k] of l) WOODS.push([...at(a, c), r, k]); };
  K.pave = (...pts) => PAVED.push(pts.map(([a, c]) => at(a, c)));
  /* ground made level at h: circles along a line */
  K.level = (h, r, [a0, c0], [a1, c1]) => { const n = Math.max(1, Math.ceil(Math.hypot(a1 - a0, c1 - c0) / (r * .8))); for (let i = 0; i <= n; i++) LEVEL.push([...at(a0 + (a1 - a0) * i / n, c0 + (c1 - c0) * i / n), r, h]); };
  return K;
}

/* the road from the first base to the ocean bridge and the one to the lock house run the same way in every corner */
const SHORE = [[348, 246], [379, 192], [386, 172], [386, 100], [402, 80], [421, 64], [426, 46], [426, 33]];

/* ---------- Colon: the old port town, a strict grid with arcades down every street, the free zone behind it ---------- */
{
  const K = corner(-1, 1), W1 = 386, W2 = 334, W3 = 284, S = [62, 97, 132, 166];
  K.road(8, ...SHORE); K.road(7, [W1, 100], [W1, 62]); K.road(7, [348, 246], [338, 202], [W2, 180], [W2, 62], [327, 52]); K.road(7, [W3, 62], [W3, 206], [286, 214]);
  for (const c of S) K.road(7, [W1, c], [W3, c]);
  /* the two sides of a block that face the streets along `a` */
  const I = [379.5, 340.5], II = [327.5, 290.5], c = 'cornerhouse', h = 'arcade', t = 'tenement';
  const block = (l, i, lo, hi) => { K.row(lo, [l[0], S[i] + 6], [l[1], S[i] + 6], CANAL); K.row(hi, [l[0], S[i + 1] - 6], [l[1], S[i + 1] - 6], OUT); };
  block(I, 0, [c, h, c], [c, t]); block(I, 1, [c, h, c], [t, c]); block(I, 2, [c, h, c], [c, h, c]);
  block(II, 0, [t, c], [c, h, c]); block(II, 2, [c, h, c], [c, t]);
  /* the square with the church */
  K.put('steeple', 300, 114.5, SEA); K.put('bandstand', 320, 114.5, SEA);
  K.row([c, h, h, c], [278, 67], [278, 116], SEA); K.row([t, h], [278, 126], [278, 163], SEA);
  K.row([h, c], [327, 172], [302, 172], CANAL);
  K.put('oldhotel', 404, 143, SEA);
  /* the back street */
  K.road(6, [348, 246], [350, 306], [332, 342], [296, 352], [210, 354]);
  K.row([h, h], [361, 331], [344, 348], [-R2, -R2]); K.row([h, h, h], [324, 337], [287, 346], [.24, .97]); K.row([h, h], [320, 353], [292, 360], [-.24, -.97]);
  /* the free zone */
  const f = 'freezone', A = [205, 148, 91]; K.road(8, [210, 354], [209, 408], [205, 432], [54, 432]); K.road(7, [205, 432], [205, 482], [54, 482], [54, 432]); K.road(7, [148, 432], [148, 532], [91, 532], [91, 432]); K.road(5, [98, 398], [91, 432]);
  for (const [a, b] of [[199, 154], [142, 97]]) { K.row([f, f], [a, 438], [b, 438], CANAL); K.row([f, f], [a, 476], [b, 476], OUT); }
  K.row([f, f], [142, 488], [97, 488], CANAL); K.row([f, f], [142, 526], [97, 526], OUT); K.row([t], [85, 438], [60, 438], CANAL); K.row([t], [85, 476], [60, 476], OUT);
  K.pave([392, 60], [392, 172], [340, 172], [340, 190], [262, 190], [262, 60]); K.pave([211, 426], [211, 488], [154, 488], [154, 538], [85, 538], [85, 488], [48, 488], [48, 426]);
}

/* ---------- Panama City: towers along the bay avenue, a park in the middle of them, tall flats behind the bases ---------- */
{
  const K = corner(1, 1), W2 = 332, W3 = 274, S = [64, 104, 139.4, 170], b = 'banktower', o = 'office', n = 'condo', p = 'pointtower';
  K.road(9, ...SHORE); K.road(7, [386, 100], [386, 64]); K.road(8, [348, 246], [338, 202], [W2, 180], [W2, 64], [336, 54], [344, 46]); K.road(8, [W3, 64], [W3, 206], [286, 214]); K.road(7, [232, 64], [232, 210]);
  K.road(7, [386, 64], [232, 64]); for (const c of S.slice(1)) K.road(7, [386, c], [232, c]);
  const I = [379.5, 338.5], II = [325.5, 280.5], III = [267.5, 238], lo = (l, i, r) => K.row(r, [l[0], S[i] + 6], [l[1], S[i] + 6], CANAL), hi = (l, i, r) => K.row(r, [l[0], S[i + 1] - 6], [l[1], S[i + 1] - 6], OUT);
  lo(I, 0, ['twist', p]); hi(I, 0, [n, o]); lo(I, 1, [o, n]); hi(I, 1, [n, n]); lo(I, 2, ['twins']);
  lo(II, 0, [b, p, b]); hi(II, 0, [o, n]); lo(II, 2, ['mall', b]);
  lo(III, 0, [p, b]); hi(III, 0, [n]); lo(III, 1, [o]); hi(III, 1, [n]); lo(III, 2, [p]);
  K.row([n, o], [328, 176], [291, 176], CANAL); K.put('sail', 404, 143, SEA);
  K.road(6, [348, 246], [350, 306], [332, 342], [296, 352], [210, 354]);
  K.row([p, p], [361, 331], [343, 349], [-R2, -R2]); K.row([n, o], [324, 337], [287, 346], [.24, .97]); K.row([p, o], [321, 352], [290, 359], [-.24, -.97]);
  K.road(8, [210, 354], [209, 408], [205, 432], [54, 432]); K.road(7, [205, 432], [205, 482], [54, 482], [54, 432]); K.road(7, [148, 432], [148, 532], [91, 532], [91, 432]); K.road(5, [98, 398], [91, 432]);
  K.row([n, p], [199, 438], [154, 438], CANAL); K.row([p, o], [199, 476], [154, 476], OUT); K.row(['mall', b], [142, 438], [97, 438], CANAL); K.row([n, n], [142, 476], [97, 476], OUT);
  K.row([p, n], [142, 488], [97, 488], CANAL); K.row([o, p], [142, 526], [97, 526], OUT); K.row([n], [85, 438], [60, 438], CANAL); K.row([b], [85, 476], [60, 476], OUT);
  K.pave([392, 60], [392, 172], [340, 172], [340, 192], [226, 192], [226, 60]); K.pave([211, 426], [211, 488], [154, 488], [154, 538], [85, 538], [85, 488], [48, 488], [48, 426]);
  K.wood([194, 112, 27, .6], [252, 300, 14, .5], [316, 384, 18, .6], [52, 536, 24, .65], [180, 500, 16, .55], [240, 440, 14, .55]);
}

/* ---------- Fort Sherman: barracks round a parade ground, the old battery on the shore, and jungle over the rest ---------- */
{
  const K = corner(-1, -1), k = 'barracks', q = 'quonset', t = 'tent';
  K.road(7, ...SHORE); K.road(6, [348, 246], [338, 202], [334, 180], [334, 64], [327, 52]); K.road(6, [386, 97], [334, 97]); K.road(6, [334, 151], [386, 151]); K.road(6, [334, 131], [284, 131], [284, 206], [286, 214]);
  K.row([k, k], [324, 69], [324, 124], SEA); K.row([k], [324, 138], [324, 164], SEA); K.row([k, k], [298, 66], [298, 118], SEA); K.row([k, k], [274, 130], [274, 186], SEA); K.row([k], [376, 157], [342, 157], CANAL); K.row([k], [376, 91], [342, 91], OUT); K.row([k], [326, 175], [296, 175], CANAL);
  K.put('casemate', 404, 143, SEA);
  K.road(6, [348, 246], [350, 306], [332, 342], [296, 352], [210, 354]); K.row([q, q], [361, 331], [345, 347], [-R2, -R2]); K.row([q, q, q], [324, 337], [287, 346], [.24, .97]); K.row([t, t, q], [322, 353], [291, 360], [-.24, -.97]);
  K.road(6, [210, 354], [209, 408], [205, 432], [150, 446], [91, 440], [98, 398]); K.road(5, [150, 446], [149, 512], [112, 524]);
  K.row([q, q, q], [196, 440], [160, 450], CANAL); K.row([q, q, q], [140, 452], [104, 448], CANAL); K.put('casemate', 116, 505, OUT); K.put('lookout', 178, 482, CANAL); K.row([t, t, t, t], [142, 474], [110, 474], CANAL);
  /* jungle: it comes up to the backs of the barracks and has closed over the camp behind the airhead */
  K.wood([254, 68, 17, .6], [298, 158, 14, .55], [318, 196, 8, .4], [250, 174, 11, .5], [358, 68, 9, .5], [392, 214, 12, .4], [384, 322, 10, .5], [240, 440, 16, .55], [316, 384, 20, .6], [252, 300, 14, .5]);
  K.wood([190, 496, 26, .6], [134, 548, 30, .6], [66, 476, 26, .6], [84, 578, 32, .6], [40, 640, 22, .6], [30, 520, 18, .6], [172, 420, 10, .5], [124, 482, 10, .5]);
}

/* ---------- Howard Field: a runway along the edge of the map, hangars on its apron, quarters by the shore ---------- */
{
  const K = corner(1, -1), g = 'hangar', u = 'quarters', D = [R2, R2];
  K.road(7, ...SHORE); K.road(7, [348, 246], [338, 202], [334, 180], [334, 64], [336, 54], [344, 46]); K.road(7, [284, 64], [284, 206], [286, 214]); for (const c of [82, 124, 168]) K.road(7, [386, c], [284, c]);
  for (const c of [92, 114, 134, 157]) for (const [a, b] of [[378, 342], [326, 292]]) K.row([u, u], [a, c], [b, c], c === 92 || c === 134 ? CANAL : OUT);
  K.row([u, u, u, u], [276, 102], [276, 164], SEA); K.row([u, u], [326, 176], [294, 176], CANAL); K.put('fuelfarm', 404, 143, SEA);
  K.road(6, [348, 246], [350, 306], [332, 342], [296, 352], [210, 354]); K.row(['radome'], [362, 326], [345, 344], [-R2, -R2]); K.row([u, u], [324, 337], [287, 346], [.24, .97]); K.row([u, u], [322, 353], [291, 360], [-.24, -.97]);
  /* runway along the edge of the map, the apron beside it with the hangars and the tower, taxiways between */
  K.road(22, [236, 436], [48, 624]); K.road(30, [186, 432], [76, 542]); K.road(12, [188, 436], [212, 460]); K.road(12, [78, 546], [102, 570]); K.road(8, [210, 354], [209, 408], [190, 430]); K.road(5, [98, 398], [60, 452], [43, 512], [70, 538]);
  K.row([g, g, g], [157, 426], [75, 508], D); K.put('ctower', 61, 517, D); K.row(['quonset', 'quonset', 'quonset'], [70, 566], [46, 590], D);
  K.level(10.8, 22, [236, 436], [48, 624]); K.level(10.8, 26, [172, 424], [70, 526]);
  K.pave([196, 438], [80, 556], [34, 508], [138, 404], [168, 410]);
  K.wood([194, 112, 28, .65], [384, 322, 10, .5], [316, 384, 22, .65], [40, 462, 20, .6], [16, 560, 25, .7], [42, 668, 22, .65], [252, 300, 14, .5], [392, 214, 10, .4]);
}

export { LOTS as CORNER_LOTS, ROADS as CORNER_ROADS, WOODS as CORNER_WOODS, PAVED as CORNER_PAVED, LEVEL as CORNER_LEVEL };
