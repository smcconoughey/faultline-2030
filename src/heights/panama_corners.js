/* The four corners of the Panama Canal map: Colon, Fort Sherman, Panama City and Howard Field, each with its streets,
   houses, woods and paving. Every corner is laid out in the same frame: `a` metres from the middle of the map towards
   its own ocean, `c` metres from the canal, so the same numbers are the same ground for all four teams. */
const R2 = Math.SQRT1_2, rnd = v => Math.round(v * 10) / 10;
/* [width, depth] of every kind of building, front along the width (src/models_panama.js) */
export const SIZE = {
  twist: [15, 15], sail: [26, 16], twins: [28, 15], condo: [18, 11], pointtower: [13, 13], banktower: [14, 14], office: [16, 12], mall: [28, 18], midrise: [13, 12], plaza: [18, 26],
  arcade: [12, 11], cornerhouse: [12, 11], tenement: [24, 11], steeple: [12, 23], oldhotel: [26, 16], freezone: [22, 16], bandstand: [7, 7],
  barracks: [26, 12], casemate: [26, 16], quonset: [9, 14], lookout: [6, 6], tent: [6, 7],
  hangar: [36, 28], transport: [32, 25], ctower: [10, 10], quarters: [14, 11], fuelfarm: [26, 16], radome: [10, 10],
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
  /* a block between two streets, two rows of houses back to back: one looks to the canal, one inland. l: its ends along `a`, c0 and c1: the two fronts */
  K.block = (l, c0, near, c1, far) => { if (near) K.row(near, [l[0], c0], [l[1], c0], CANAL); if (far) K.row(far, [l[0], c1], [l[1], c1], OUT); };
  /* jungle over everything between [a0, c0] and [a1, c1] that is not a site, a way or a house: small overlapping groves of radius r */
  K.jungle = ([a0, c0], [a1, c1], r, k) => {
    const M = LOTS.slice(K.n0).map(l => { const a = (l.x + l.z) * R2 * p, c = (l.x - l.z) * R2 * q; return [a, c, Math.hypot(l.w, l.d) * .42]; }), W = [...WAYS.map(w => [w, 7]), ...ROADS.slice(K.r0).map(o => [o.pts.map(([x, z]) => [(x + z) * R2 * p, (x - z) * R2 * q]), o.w / 2 + 1.5])];
    for (let c = c0, i = 0; c <= c1; c += r * 1.3, i++) for (let a = a0 + (i % 2) * r * .75; a <= a1; a += r * 1.5) if (a + c < 706 && !CLEAR.some(([u, v, m]) => Math.hypot(a - u, c - v) < m + r * .9) && !M.some(([u, v, m]) => Math.hypot(a - u, c - v) < m + r * .8) && !W.some(([w, m]) => away(a, c, w) < m + r * .9)) K.wood([a, c, r, k]);
  };
  K.n0 = LOTS.length; K.r0 = ROADS.length; return K;
}
const away = (a, c, w) => { let m = 1e9; for (let i = 1; i < w.length; i++) { const [u, v] = w[i - 1], x = w[i][0] - u, y = w[i][1] - v, t = Math.max(0, Math.min(1, ((a - u) * x + (c - v) * y) / (x * x + y * y))); m = Math.min(m, Math.hypot(a - u - x * t, c - v - y * t)); } return m; };
/* what no wood may close: the sites of a corner as [a, c, radius], and the ways between them */
const CLEAR = [[348, 246, 60], [210, 354, 60], [177, 206, 60], [413, 108, 24], [413, 178, 24], [411, 250, 24], [98, 398, 30], [0, 238, 24], [0, 128, 24], [0, 312, 18], [0, 520, 18], [150, 66, 26], [327, 33, 18], [344, 33, 18], [34, 78, 14], [60, 300, 14],
  ...[[392, 292], [316, 316], [296, 262], [352, 184], [262, 394], [156, 404], [262, 326], [146, 330], [234, 246], [232, 184], [118, 236], [124, 184]].map(w => [...w, 15])];
const B1 = [348, 246], B2 = [210, 354], B3 = [177, 206];
const WAYS = [[B1, [286, 214], [232, 210], B3], [B2, [196, 280], B3], [B3, [120, 166], [52, 112], [0, 64]], [B2, [130, 352], [60, 326], [0, 312]], [[60, 326], [98, 398]], [B2, [156, 404], [98, 398]], [B2, [262, 394]], [B2, [270, 336], B1], [B1, [392, 292]], [B1, [411, 250]], [B1, [316, 316]],
  [B3, [130, 214], [0, 214]], [B2, [146, 330]], [B3, [118, 236]], [B3, [124, 184]], [B3, [160, 130], [142, 74]], [[98, 398], [60, 460], [0, 520]], [[60, 326], [0, 238]], [B3, [232, 184], [330, 60]]];

/* the road from the first base to the ocean bridge and the one to the lock house run the same way in every corner */
const SHORE = [[348, 246], [379, 192], [386, 172], [386, 100], [402, 80], [421, 64], [426, 46], [426, 33]];

/* the ways every corner has: from the first base to the back of the town, on to the second base, and inland to the airhead */
const BACK = [[348, 246], [350, 306], [350, 344], [268, 344], [210, 354]], INLAND = [[210, 354], [209, 408], [205, 432]];

/* ---------- Colon: the old port town, narrow blocks with arcades down every street, the free zone at the first port ---------- */
{
  const K = corner(-1, 1), c = 'cornerhouse', h = 'arcade', t = 'tenement', f = 'freezone', W = 9.6;
  K.road(W, ...SHORE); K.road(W, [386, 100], [386, 61]); K.road(W, [386, 119], [287, 119]); K.road(W, [287, 61], [287, 204], [264, 212], [264, 306], [244, 322], [210, 354]); K.road(W, [348, 246], [286, 214], [232, 210], [177, 206]);
  K.road(7, [348, 246], [338, 202], [336.5, 180], [336.5, 61], [327, 52]); for (const s of [61, 154]) K.road(7, [386, s], [287, s]); K.road(7, [336.5, 187.4], [287, 187.4]);
  const I = [378.7, 342.2], II = [330.8, 294.3];
  /* free zone */
  K.row([f, f], [I[0], 66.7], [I[0], 111.7], SEA); K.row([f, f], [I[1], 66.7], [I[1], 111.7], LAND);
  /* the old town between the bay and the lake, its square with the church */
  K.block(II, 66.7, [c, h, c], 89.1, [t, c]); K.road(7, [336.5, 94.8], [287, 94.8]); K.block(II, 0, null, 111.7, [c, h, c]);
  K.block(I, 126.3, [c, h, c], 148.5, [c, t]); K.block(I, 159.7, [h, c, h]); K.block(II, 159.7, [t, c], 182.3, [c, h, c]); K.row([h], [307, 193.1], [294.3, 193.1], CANAL);
  K.put('steeple', 306.5, 137, SEA); K.put('bandstand', 324.5, 137, SEA); K.put('oldhotel', 404, 143, SEA);
  K.row([c, h, h, t, c], [279.7, 66.7], [279.7, 139.5], SEA); K.row([c, h, h, c], [279.7, 146], [279.7, 195], SEA);
  K.road(7, [287, 142.8], [250.5, 142.8], [250.5, 207]); K.row([c, h, c, h], [256.2, 147], [256.2, 195.5], LAND);
  /* the street between the bases */
  K.row([c, h, t, h, h, c], [256.7, 219.8], [256.7, 305], SEA); K.row([c, h, h, c, t, c], [271.3, 219.8], [271.3, 305], LAND);
  /* the quarter behind the first base */
  K.road(W, ...BACK); K.road(7, [314, 344], [314, 379.2], [268, 379.2], [264, 372], [264, 344]);
  K.row([c, h, c], [357.3, 305.5], [357.3, 342], LAND); K.row([h, c], [342.7, 312], [342.7, 336.7], SEA); K.row([h, h], [303, 336.7], [278, 336.7], OUT);
  K.block([344, 319.7], 351.3, [c, h]); K.block([308.3, 272], 351.3, [c, h, c], 373.5, [c, t]); K.row([h], [333, 373.5], [320, 373.5], OUT); K.row([c, h, h], [309, 384.9], [272.7, 384.9], CANAL);
  /* the quarter behind the second */
  K.road(W, ...INLAND); K.road(W, [237.5, 432], [85, 432]); K.road(W, [188, 432], [188, 500.8]); K.road(7, [237.5, 432], [237.5, 467.2], [90.6, 467.2]); K.road(7, [138.5, 432], [138.5, 534.4], [90.6, 534.4], [90.6, 432]); K.road(7, [188, 500.8], [90.6, 500.8]); K.road(5, [98, 398], [90.6, 432]);
  const III = [231.8, 195.3], IV = [180.7, 144.2], V = [132.8, 96.3];
  K.row([h], [232, 424.7], [219, 424.7], OUT); K.row([h, h], [199, 424.7], [174, 424.7], OUT);
  K.block(III, 439.3, [c, h, c], 461.5, [t, c]); K.block(IV, 439.3, [c, h, c], 461.5, [c, t]); K.block(V, 439.3, [h, h, c], 461.5, [c, h, h]);
  K.block(IV, 472.9, [t, c], 495.1, [c, h, c]); K.block(V, 472.9, [c, h, c], 495.1, [h, t]); K.block(V, 506.5, [c, t], 528.7, [c, h, c]);
  K.pave([392, 56], [392, 172], [340, 174], [334, 201], [244, 201], [244, 137], [262, 137], [262, 56]); K.pave([241, 216], [287, 216], [287, 308], [241, 308]); K.pave([373, 302], [373, 326], [306, 395], [304, 398], [270, 398], [270, 322], [334, 330], [334, 302]);
  K.pave([240, 412], [240, 471], [194, 506], [144, 506], [144, 540], [85, 540], [85, 426], [170, 426], [170, 412]);
  /* palms fill the strip between the last houses and the lake: no way round the town there */
  K.wood([258, 84, 11, .8], [258, 104, 11, .8], [258, 124, 10, .8]);
  K.wood([252, 300, 14, .4], [384, 318, 10, .4], [66, 470, 18, .4], [170, 530, 14, .4], [62, 540, 20, .4], [110, 562, 18, .4], [56, 600, 22, .4]);
}

/* ---------- Panama City: towers wall to wall along the bay and its avenues, a palm square among them, lower and older towards the edge ---------- */
{
  const K = corner(1, 1), b = 'banktower', o = 'office', n = 'condo', p = 'pointtower', m = 'midrise', M = 'mall', W = 9.6;
  K.road(W, ...SHORE); K.road(W, [386, 100], [386, 64]); K.road(W, [386, 105], [150, 105]); K.road(W, [270, 64], [270, 206], [264, 212], [264, 306], [244, 322], [210, 354]); K.road(W, [348, 246], [286, 214], [232, 210], [177, 206]);
  K.road(7, [386, 64], [168, 64], [150, 105]); K.road(7, [348, 246], [338, 202], [328, 183.4], [328, 64], [336, 54], [344, 46]); K.road(7, [212, 64], [212, 207]); K.road(7, [386, 146], [212, 146]); K.road(7, [328, 183.4], [270, 183.4]);
  const I = [378.7, 333.7], II = [322.3, 277.3], III = [262.7, 217.7], IV = [206.3, 172];
  K.block(I, 69.7, ['twist', p, p], 97.7, [p, b, p]); K.block(I, 112.3, [b, p, b], 140.3, [p, b, p]); K.block(I, 151.7, ['twins', p]); K.put('sail', 404, 143, SEA);
  K.block(II, 69.7, [b, p, b], 97.7, [o, b, m]); K.block(II, 112.3, [p, 18, p], 140.3, [p, 18, p]); K.put('plaza', 299.8, 126.3, CANAL); K.block(II, 151.7, [n, m, p], 177.7, [o, m, m]); K.row([n, n], [321, 189.1], [279, 189.1], CANAL);
  K.block(III, 69.7, [b, m, p], 97.7, [m, b, m]); K.block(III, 112.3, [m, o, p], 140.3, [m, m, o]); K.block(III, 151.7, [M, b]);
  K.block(IV, 69.7, [o, o], 97.7, [m, n]);
  /* the street between the bases */
  K.row([n, m, o, n, m], [256.7, 219.8], [256.7, 305], SEA); K.row([m, n, n, m, o], [271.3, 219.8], [271.3, 305], LAND);
  /* the quarter behind the first base */
  K.road(W, ...BACK); K.road(7, [312, 344], [312, 383], [268, 383], [264, 375], [264, 344]);
  K.row([p, p], [357.3, 305.5], [357.3, 336], LAND); K.row([m, m], [342.7, 307], [342.7, 336], SEA); K.row([m, m], [303, 336.7], [275, 336.7], OUT);
  K.row([n], [342, 351.3], [319, 351.3], CANAL); K.block([306.3, 272], 351.3, [p, o], 377.3, [o, m]); K.row([m], [332, 377.3], [318, 377.3], OUT); K.row([m, m], [304, 388.7], [274, 388.7], CANAL);
  /* the quarter behind the second */
  K.road(W, ...INLAND); K.road(W, [236, 432], [62, 432]); K.road(W, [178, 432], [178, 514.4]); K.road(7, [236, 432], [236, 477], [62, 477]); K.road(7, [120, 432], [120, 514.4]); K.road(7, [178, 514.4], [120, 514.4]); K.road(7, [62, 477], [62, 432]); K.road(5, [98, 398], [91, 432]);
  const V = [230.3, 185.3], VI = [170.7, 125.7], VII = [114.3, 67.7];
  K.row([m], [230, 424.7], [216, 424.7], OUT); K.row([n], [201, 424.7], [183, 424.7], OUT);
  K.block(V, 439.3, [m, p, o], 471.3, [m, o, m]); K.block(VI, 439.3, [M, b], 471.3, [m, p, m]); K.block(VII, 439.3, [m, o, m], 471.3, [o, m, m]);
  K.block(VI, 482.7, [m, o, m], 508.7, [m, m, m]);
  K.pave([392, 58], [392, 172], [332, 174], [332, 205], [264, 205], [264, 174], [214, 174], [206, 148], [166, 148], [166, 58]); K.pave([241, 216], [287, 216], [287, 308], [241, 308]); K.pave([373, 302], [373, 326], [306, 395], [304, 405], [270, 405], [270, 322], [330, 330], [330, 302]);
  K.pave([242, 412], [242, 462], [184, 521], [113, 521], [113, 484], [55, 484], [55, 426], [180, 426], [180, 412]);
  K.wood([252, 306, 12, .4], [384, 318, 10, .4], [170, 536, 12, .4], [90, 504, 16, .4], [84, 550, 20, .4], [50, 590, 24, .4], [28, 500, 16, .4], [120, 556, 16, .4]);
}

/* ---------- Fort Sherman: barracks round a parade ground, the old batteries, camps on the tracks, and jungle over the rest ---------- */
{
  const K = corner(-1, -1), k = 'barracks', q = 'quonset', t = 'tent';
  K.road(7, ...SHORE); K.road(7, [348, 246], [338, 202], [334, 180], [334, 64], [327, 52]); K.road(6, [386, 97], [334, 97]); K.road(6, [334, 151], [386, 151]); K.road(7, [334, 131], [284, 131], [284, 206], [286, 214]); K.road(6, [264, 212], [264, 306], [244, 322], [210, 354]);
  K.row([k, k], [324, 69], [324, 124], SEA); K.row([k], [324, 138], [324, 164], SEA); K.row([k, k], [298, 66], [298, 118], SEA); K.row([k, k], [274, 130], [274, 186], SEA); K.row([k], [376, 157], [342, 157], CANAL); K.row([k], [376, 91], [342, 91], OUT); K.row([k], [326, 175], [296, 175], CANAL);
  K.put('casemate', 404, 143, SEA);
  K.road(6, ...BACK); K.row([q, q, q], [357, 306], [357, 342], LAND); K.row([k], [306, 351], [276, 351], CANAL); K.row([t, t], [343, 338], [343, 322], SEA); K.row([q, q], [303, 337], [280, 337], OUT); K.row([t, t], [336, 351], [320, 351], CANAL);
  K.road(6, [210, 354], [209, 408], [205, 432], [150, 446], [91, 440], [98, 398]); K.road(5, [150, 446], [149, 512], [112, 524], [60, 560]); K.road(5, [205, 432], [212, 470]);
  K.row([q, q, q], [196, 440], [160, 450], CANAL); K.row([q, q, q], [140, 452], [104, 448], CANAL); K.put('casemate', 116, 505, OUT); K.put('lookout', 178, 482, CANAL); K.row([t, t, t, t], [142, 474], [110, 474], CANAL);
  K.jungle([26, 66], [420, 650], 14, .36); K.jungle([26, 66], [420, 650], 8, .26);
}

/* ---------- Howard Field: a runway along the edge of the map, the flight line beside it, quarters by the shore ---------- */
{
  const K = corner(1, -1), g = 'hangar', u = 'quarters', k = 'barracks', D = [R2, R2], B = [-R2, -R2];
  K.road(7, ...SHORE); K.road(7, [348, 246], [338, 202], [334, 180], [334, 64], [336, 54], [344, 46]); K.road(7, [284, 64], [284, 206], [286, 214]); for (const c of [82, 124, 168]) K.road(7, [386, c], [284, c]); K.road(6, [264, 212], [264, 306], [244, 322], [210, 354]);
  for (const c of [92, 114, 134, 157]) for (const [a, b] of [[378, 342], [326, 292]]) K.row([u, u], [a, c], [b, c], c === 92 || c === 134 ? CANAL : OUT);
  K.row([u, u, u, u], [276, 102], [276, 164], SEA); K.row([u, u], [326, 176], [294, 176], CANAL); K.put('fuelfarm', 404, 143, SEA);
  K.road(6, ...BACK); K.put('radome', 332, 361, CANAL); K.row([k], [357, 304], [357, 332], LAND); K.row([u], [342, 337], [342, 322], SEA); K.row([k], [306, 351], [276, 351], CANAL); K.row([u, u], [304, 337], [274, 337], OUT);
  /* runway and taxiways, the apron with the hangars in a row, transports on their stands, the tower at the far end */
  K.road(22, [236, 436], [12, 660]); K.road(14, [180, 420], [12, 588]); K.road(24, [186, 441], [26, 601]); K.road(12, [180, 420], [218, 454]); K.road(12, [106, 512], [140, 532]); K.road(12, [12, 588], [48, 624]); K.road(8, [210, 354], [209, 408], [186, 424]); K.road(5, [98, 398], [70, 434], [30, 474]);
  K.row([g, g, g, g], [157, 426], [36, 547], D); K.put('ctower', 24, 552, D); K.row(['quonset', 'quonset', 'quonset', 'quonset'], [78, 440], [42, 476], B);
  for (const s of [146, 103, 60]) K.put('transport', s - 2, 629 - s, D);
  K.level(10.8, 22, [236, 436], [12, 660]); K.level(10.8, 28, [176, 428], [20, 584]);
  K.pave([200, 446], [32, 614], [2, 584], [2, 576], [138, 404], [176, 410]);
  K.jungle([26, 66], [262, 470], 13, .36); K.jungle([26, 66], [262, 300], 8, .22);
}

export { LOTS as CORNER_LOTS, ROADS as CORNER_ROADS, WOODS as CORNER_WOODS, PAVED as CORNER_PAVED, LEVEL as CORNER_LEVEL };
