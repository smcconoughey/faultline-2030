import { HP, TAU } from './util.js';
import { surf } from './kit.js';
import { crew, held, mast as flagmast } from './units/flags.js';
import { kit, ring, cut, ngon, shade, sides, row, beam, spin, disc, archPane, pole, mast } from './models_city.js';

/* ---------- the Alps: the town and villages of Falkenjoch, and the places on its plateau that can be taken ----------
   Front on +z, y up, as in models_city.js. */
const LIME = 0xd6cfbf, CREAM = 0xd8c9a2, ROSE = 0xc79f86, SAGE = 0xa9b394, SKYB = 0xa3b3ba, OCHRE = 0xc9a468, WALLS = [LIME, CREAM, ROSE, SAGE, OCHRE, SKYB];
const TILE = [0x8a4030, 0x7a3a2c, 0x96503a, 0x6e4034], SLATE = 0x4b525a, SHINGLE = 0x5f5144, OAK = 0x4a3426, LARCH = 0x6f4a2c, LARCH2 = 0x81593a, RUBBLE = 0x86827a, TRIM = 0xe0dacb, COPPER = 0x5f8f80, IRON = 0x34383a, GILT = [0xc79a3a, 0, 0, .8, 0, .35];
const ASHLAR = 0xa39d8f, ASHLAR2 = 0x8c877b, BETON = 0x8b8c86, BETON2 = 0x74766f, PAVE = 0x87837a, PAVE2 = 0x706d65, STEELW = 0x8d959a;
surf(WALLS, 'plaster'); surf(TILE, 'tile'); surf([SLATE, SHINGLE], 'tile'); surf([OAK, LARCH, LARCH2], 'wood'); surf([RUBBLE, ASHLAR, ASHLAR2, BETON, BETON2, PAVE, PAVE2], 'concrete');
const LIT = [0xffdc98, 0, 0, 0, .42, .4], FLOOD = [0xfff0d0, 0, 0, 0, .95, .4], RED = [0xff3a20, 0, 0, 0, .9, .4], CROSS = [0xc4261c, 0, 0, 0, .12, .5], PAINT = ['t', { surf: false }], FLOWER = [0xb8322c, 0xd06a86, 0xd8a23a];

/* pitched roof with its ridge along n, eaves at y, h high, over a w x d house; o.n moves it, front and back are the overhangs at the gables */
function pitched(F, w, d, y, h, ov, col, o = {}) {
  const n = o.n || 0, s = h / (w / 2), x = w / 2 + ov, e = y - ov * s, f = n + d / 2 + (o.front ?? ov), b = n - d / 2 - (o.back ?? ov), t = o.t ?? .2, r = y + h, edge = o.edge ?? shade(col, .62);
  F.polys([[[-x, e, f], [0, r, f], [0, r, b], [-x, e, b]], [[x, e, f], [0, r, f], [0, r, b], [x, e, b]].reverse()], col, o.o);
  F.polys([[[-x, e - t, f], [0, r - t, f], [0, r - t, b], [-x, e - t, b]].reverse(), [[x, e - t, f], [0, r - t, f], [0, r - t, b], [x, e - t, b]]], edge);
  for (const g of [-1, 1]) {
    const q = [[g * x, e - t, f], [0, r - t, f], [0, r, f], [g * x, e, f]], k = q.map(p => [p[0], p[1], b]);
    F.poly(g > 0 ? [...q].reverse() : q, edge); F.poly(g > 0 ? k : [...k].reverse(), edge);
    const v = [[g * x, e - t, f], [g * x, e - t, b], [g * x, e, b], [g * x, e, f]]; F.poly(g > 0 ? v : [...v].reverse(), edge);
  }
  F.block(.24, .14, f - b, 0, r - .05, (f + b) / 2, shade(col, .8));
}
/* the wall under a gable, facing out of frame F */
const gableWall = (F, w, y, h, col, n = 0) => F.poly([[-w / 2, y, n], [w / 2, y, n], [0, y + h, n]], col);
const both = (G, d, fn) => { fn(G.sub(0, 0, d / 2)); fn(G.sub(0, 0, -d / 2, Math.PI)); };
function shutters(K, F, u, y, w, h, col, lit) { K.win(F, u, y, w, h, TRIM, { lit, sill: 1 }); for (const e of [-1, 1]) F.trim(w * .46, h, .05, u + e * (w * .73 + .1), y, col, { n: .03 }); }
const box = (F, u, y, w, k) => { F.trim(w, .2, .26, u, y, LARCH, { n: .04 }); F.trim(w - .06, .16, .22, u, y + .2, FLOWER[k % 3], { n: .06 }); F.trim(w, .07, .3, u, y + .16, 0x4f6a35, { n: .04 }); };

/* chalet: stone ground floor, timber above, a broad low roof and a balcony with flowers under it */
function chalet(K, v) {
  const { G, R } = K, w = 7.4, d = 7.8, A = 2.6, B = 5.0, H = 2.0, wood = v & 1 ? LARCH2 : LARCH, wall = v === 2 ? CREAM : LIME, sh = [0x4d6a48, 0x7a3228, 0x4a5a6a, 0x4d6a48][v];
  G.prism(ring(w, d), -1.2, A, wall, { top: null }); G.prism(ring(w + .16, d + .16), -1.2, .55, RUBBLE, { top: null }); G.prism(ring(w + .1, d + .1), A, B, wood, { top: null });
  for (let y = A + .4; y < B; y += .4) G.prism(ring(w + .16, d + .16), y, y + .05, shade(wood, .72), { top: null });
  both(G, d + .1, F => { gableWall(F, w + .1, B, H * 1.01, wood); });
  pitched(G, w + .1, d, B, H, 1.15, v === 3 ? SLATE : SHINGLE, { front: 1.5, back: .9 });
  if (v & 1) for (const g of [-1, 1]) for (let i = 0; i < 6; i++) G.block(.34, .2, .3, g * (1.4 + R() * 2.6), B + H * (1 - (1.4 + 1.3) / (w / 2 + 1)) + .1, -3.6 + i * 1.5, 0x8d8a82);
  sides(G, ring(w, d)).forEach(({ F, L }, i) => {
    if (i === 0) {
      F.trim(1.24, 2.1, .1, -1.9, .1, OAK); F.pane(-1.9, .2, 1.0, 1.9, .12, 0x59402c); F.pane(-1.9, 1.5, .6, .4, .14, LIT); F.block(1.7, .18, .8, -1.9, -.06, .4, RUBBLE);
      for (const u of [.4, 2.3]) shutters(K, F, u, .85, .8, 1.1, sh, .5);
      /* balcony */
      F.trim(w + 1.2, .14, 1.15, 0, A + .02, wood, { n: .05 }); F.trim(w + 1.2, .08, .08, 0, A + 1.0, OAK, { n: 1.1 }); for (const u of row(17, .5)) F.pane(u, A + .14, .3, .82, 1.14, u % 1 ? wood : shade(wood, 1.12)); for (const u of [-w / 2 - .5, 0, w / 2 + .5]) F.block(.14, B - A + .2, .14, u, A, 1.08, OAK);
      box(F.sub(0, 0, 1.12), -2.1, A + .72, 2.6, v); box(F.sub(0, 0, 1.12), 2.1, A + .72, 2.6, v + 1);
      for (const u of [-2.4, 0, 2.4]) shutters(K, F, u, A + .75, .85, 1.15, sh, .5); K.win(F, 0, B + .35, .7, .8, TRIM); 
    } else for (const u of row(i === 2 ? 3 : 3, 2.4)) { shutters(K, F, u, .9, .75, 1.05, sh); K.win(F, u, A + .85, .8, 1.05, TRIM); }
  });
  K.chimney(G, 1.7, B + .5, -1.9, 1.9, RUBBLE);
  /* firewood along the side */
  const W = G.sub(-w / 2, 0, -1, -HP); for (let y = 0; y < 4; y++) for (let u = 0; u < 9; u++) W.pane(-1.7 + u * .4 + (y & 1) * .1, .08 + y * .3, .34, .26, .42, u * 7 + y * 3 & 1 ? 0xa27a4e : 0x8a6238); W.block(3.7, 1.3, .4, 0, 0, .2, OAK); W.trim(4.2, .1, .8, 0, 1.6, SHINGLE);
}
/* braced oak frame over a plastered wall: posts, rails, crosses */
function frame(F, L, y, h, n, lit, K, shut) {
  const p = L / n; for (let i = 0; i <= n; i++) F.trim(.2, h, .06, -L / 2 + i * p + (i === 0 ? .1 : i === n ? -.1 : 0), y, OAK, { n: .02 });
  F.trim(L, .22, .08, 0, y, OAK, { n: .02 }); F.trim(L, .2, .08, 0, y + h - .2, OAK, { n: .02 }); F.trim(L, .12, .05, 0, y + .78, OAK, { n: .02 });
  for (let i = 0; i < n; i++) {
    const u = -L / 2 + (i + .5) * p; if (n < 3 || i % 2 === (n & 1 ? 0 : i < n / 2 ? 0 : 1)) K.win(F, u, y + .95, Math.min(1.0, p - .5), 1.15, TRIM, { lit, mid: 1, sill: shut });
    else for (const g of [-1, 1]) F.poly(g > 0 ? [[u - p / 2 + .1, y + .9, .05], [u - p / 2 + .3, y + .9, .05], [u + p / 2 - .1, y + h - .2, .05], [u + p / 2 - .3, y + h - .2, .05]] : [[u + p / 2 - .3, y + .9, .055], [u + p / 2 - .1, y + .9, .055], [u - p / 2 + .3, y + h - .2, .055], [u - p / 2 + .1, y + h - .2, .055]], OAK);
    F.poly([[u - p / 2 + .1, y + .2, .045], [u - p / 2 + .28, y + .2, .045], [u + p / 2 - .1, y + .78, .045], [u + p / 2 - .28, y + .78, .045]], OAK);
  }
}
/* half-timbered town house, each floor out over the one below */
function timber(K, v) {
  const { G } = K, w = 6.6, d = 8.4, wall = [CREAM, LIME, OCHRE, ROSE][v], tile = TILE[v], fl = v === 1 ? 3 : 2, F0 = 2.75; let y = F0;
  G.prism(ring(w, d), -1.2, F0, v & 1 ? wall : RUBBLE, { top: null }); G.prism(ring(w + .14, d + .14), -1.2, .5, ASHLAR2, { top: null });
  for (let k = 0; k < fl; k++) { const o = .3 + k * .22, r = ring(w + o * 2 * .7, d + o); G.prism(r, y, y + 2.55, wall, { top: null }); sides(G, r).forEach(({ F, L }, i) => { frame(F, L, y, 2.55, i & 1 ? 5 : 4, .42, K, i === 0); if (i === 0) for (const u of row(5, 1.45)) F.trim(.18, .3, .34, u, y - .28, OAK, { n: -.2 }); }); y += 2.55; }
  const W = w + 1.4 * (.3 + (fl - 1) * .22), D = d + .3 + (fl - 1) * .22, H = 4.0; both(G, D, F => { gableWall(F, W, y, H, wall); F.trim(W * .55, .16, .06, 0, y + 1.7, OAK, { n: .02 }); F.trim(.2, 3.3, .06, 0, y, OAK, { n: .01 }); for (const g of [-1, 1]) { F.trim(.18, 1.7, .06, g * 1.3, y, OAK, { n: .02 }); K.win(F, g * .68, y + .45, .75, .95, TRIM, { lit: .4 }); } K.win(F, 0, y + 2.05, .5, .6, TRIM, { n: .05 }); });
  pitched(G, W, D, y, H, .5, tile, { front: .55, back: .45 });
  const F = G.sub(0, 0, d / 2); F.trim(1.3, 2.25, .1, -1.8, .08, ASHLAR); archPane(F, -1.8, .1, 1.0, 2.1, .13, 0x5a3b28); F.pane(1.1, .7, 2.6, 1.55, .04, TRIM); F.pane(1.1, .78, 2.4, 1.38, .07, LIT); for (const u of [.3, 1.1, 1.9]) F.pane(u, .78, .07, 1.38, .09, OAK); F.trim(2.9, .1, .9, 1.1, 2.4, [0x8f3a30, 0x3f6048, 0x46627a, 0x9a7a34][v]);
  /* hanging sign */
  F.rod([-.6, 2.9, 0], [-.6, 2.9, 1.1], .03, IRON); F.block(.06, .55, .5, -.6, 2.25, .85, v & 1 ? GILT : 0x3f6048); sides(G, ring(w, d)).forEach(({ F: S }, i) => { if (i) for (const u of row(2, 2.8)) K.win(S, u, .85, .8, 1.05, TRIM); });
  K.chimney(G, 1.5, y + 1.0, -2.0, 3.0, 0x8a4a3a); for (const g of [-1, 1]) { const T = G.sub(g * (W / 2 - 1.05), y + .75, .6, g * HP); T.prism(ring(1.1, 1.5, 0, -.4), 0, 1.0, wall, { top: null }); K.win(T, 0, .18, .66, .7, TRIM, { n: .35 }); T.polys([[[-.75, .85, .55], [.75, .85, .55], [.75, 1.45, -1.1], [-.75, 1.45, -1.1]]], tile); }
}
/* merchant house: plastered, four floors, a stepped or curved gable to the street */
function gable(K, v) {
  const { G } = K, w = 6.8, d = 7.6, wall = [ROSE, SKYB, SAGE, OCHRE][v], fl = 3, y = .3 + 2.9 + fl * 2.65 - 2.65, H = 3.6, tr = TRIM;
  G.prism(ring(w, d), -1.2, y, wall, { top: null }); G.prism(ring(w + .12, d + .12), -1.2, .6, ASHLAR2, { top: null });
  pitched(G, w, d - .3, y, H, .22, TILE[(v + 1) % 4], { front: -.1, back: .3, n: -.15 }); { const B = G.sub(0, 0, -d / 2, Math.PI); gableWall(B, w, y, H, wall); }
  const F = G.sub(0, 0, d / 2);
  if (v & 1) { const st = 5; for (let i = 0; i < st; i++) { const W = w * (1 - i / st) + .1, h = H / st + .16; F.block(W, h, .5, 0, y + i * (H / st), -.24, wall); F.block(W + .14, .12, .64, 0, y + (i + 1) * (H / st) + .04, -.24, tr); } F.block(.5, .7, .4, 0, y + H + .2, -.24, tr); }
  else { const q = [[-w / 2, y], [w / 2, y], [w / 2, y + .7], [w / 2 - .9, y + 1.0], [w / 2 - 1.2, y + 2.2], [1.2, y + 2.7], [1.0, y + 3.5], [0, y + 4.3], [-1.0, y + 3.5], [-1.2, y + 2.7], [-w / 2 + 1.2, y + 2.2], [-w / 2 + .9, y + 1.0], [-w / 2, y + .7]]; for (let i = 1; i < q.length - 1; i++) { F.poly([[0, y, .02], [q[i][0], q[i][1], .02], [q[i + 1][0], q[i + 1][1], .02]], wall); F.poly([[0, y, -.4], [q[i + 1][0], q[i + 1][1], -.4], [q[i][0], q[i][1], -.4]], wall); } for (let i = 2; i < q.length - 1; i++) beam(F, [q[i][0], q[i][1], -.18], [q[i + 1][0], q[i + 1][1], -.18], [.5, .16], tr); spin(F, [[.16, y + 4.3], [.24, y + 4.5], [.1, y + 4.75], [.02, y + 5.0]], 0, -.18, 6, GILT); }
  F.trim(w, .2, .16, 0, y - .1, tr); F.trim(w, .16, .14, 0, 3.0, tr); for (const g of [-1, 1]) F.trim(.34, y, .1, g * (w / 2 - .17), 0, tr);
  for (let k = 0; k < fl - 1; k++) for (const u of row(3, 1.95)) { K.win(F, u, 3.55 + k * 2.65, 1.0, 1.55, tr, { mid: 1, sill: 1, lit: .5 }); F.trim(1.3, .16, .2, u, 5.25 + k * 2.65, tr); if (k === 0) box(F, u, 3.3, 1.2, v + 1); }
  for (const u of [-.85, .85]) K.win(F, u, y + .5, .8, 1.1, tr, { lit: .4, n: .05 }); disc(F, 0, y + 2.35, .34, .08, LIT, 10);
  for (const u of [-1.7, 1.7]) { archPane(F, u, .25, 1.9, 2.5, .05, tr); archPane(F, u, .3, 1.6, 2.3, .08, u < 0 ? LIT : 0x3d2c22); F.pane(u, .3, .07, 2.2, .1, OAK); } F.trim(w - .4, .1, 1.0, 0, 2.86, [0x7a2f2a, 0x35506a, 0x3f5f45, 0x8a6a2c][v]);
  sides(G, ring(w, d)).forEach(({ F: S }, i) => { if (i) for (let k = 0; k < fl; k++) for (const u of row(3, 2.1)) K.win(S, u, .95 + k * 2.65, .8, 1.2, tr); }); K.chimney(G, -1.8, y + .8, -1.6, 2.6, 0x8a4a3a);
}
/* barn: boarded, a stone footing, tall doors and a hay loft */
function barn(K, v) {
  const { G } = K, w = 7.6, d = 11.4, H = 3.6, h = 3.4, wood = v & 1 ? LARCH2 : LARCH; G.prism(ring(w, d), -1.2, 1.1, RUBBLE, { top: null }); G.prism(ring(w - .1, d - .1), 1.1, H, wood, { top: null }); sides(G, ring(w - .1, d - .1)).forEach(({ F, L }) => { for (const u of row(Math.floor(L / .62), .62)) F.pane(u, 1.1, .05, H - 1.1, .015, shade(wood, .6)); });
  both(G, d - .1, F => { gableWall(F, w - .1, H, h, wood); for (const u of row(9, .62)) F.pane(u, H, .05, Math.max(.1, h * (1 - Math.abs(u) / (w / 2)) - .1), .015, shade(wood, .6)); F.pane(0, .05, 3.5, 3.3, .05, shade(wood, 1.15)); F.pane(0, .05, .08, 3.3, .07, OAK); for (const g of [-1, 1]) F.poly([[g * .15, .3, .07], [g * .15 + .2 * g, .3, .07], [g * 1.65, 3.2, .07], [g * 1.45, 3.2, .07]], OAK); F.pane(0, H + .5, 1.2, 1.2, .04, 0x2b221b); F.trim(1.6, .14, .1, 0, H + 1.75, OAK); });
  pitched(G, w, d, H, h, .75, v < 2 ? SHINGLE : TILE[v], {}); for (const [u, z] of [[-4.2, 3.4], [-4.2, 1.9]]) G.cyl(.7, 1.1, u + .1, .55, z, 0xbfa35c, { seg: 10, rx: HP });
}
/* village church: whitewashed nave, a tower with an onion dome or a needle spire */
function church(K, v) {
  const { G } = K, w = 7.4, d = 11.2, zn = -2.2, H = 5.4, wall = v === 2 ? CREAM : LIME, roof = v & 1 ? SLATE : TILE[v], N = G.sub(0, 0, zn);
  N.prism(ring(w, d), -1.4, H, wall, { top: null }); N.prism(ring(w + .2, d + .2), -1.4, .6, ASHLAR2, { top: null }); both(N, d, F => gableWall(F, w, H, 4.4, wall)); pitched(N, w, d, H, 4.4, .4, roof, { front: .1 });
  /* apse */
  const A = N.sub(0, 0, -d / 2 - .1); A.prism(ngon(2.5, 10), -1.4, 4.4, wall, { top: null }); A.prism(ngon(2.8, 10), 4.4, 6.4, roof, { to: ngon(.05, 10), top: null });
  sides(N, ring(w, d)).forEach(({ F }, i) => { if (i & 1) for (const u of row(4, 2.6)) { archPane(F, u, 1.5, 1.15, 3.2, .03, TRIM); archPane(F, u, 1.62, .85, 2.9, .06, u > 0 ? LIT : [0x4d6a88, 0, 0, .2, .1, .3]); F.trim(.5, 3.9, .5, u + 1.3, -.2, wall); F.trim(.6, .2, .6, u + 1.3, 3.7, roof); } });
  /* tower */
  const T = G.sub(0, 0, 5.2), t = 3.9, th = 12.4; T.prism(ring(t, t), -1.4, th, wall, { top: null }); T.prism(ring(t + .3, t + .3), -1.4, .8, ASHLAR2, { top: null }); for (const y of [5.4, 9.2, th - .1]) T.prism(ring(t + .3, t + .3), y, y + .26, TRIM); for (const x of [-1, 1]) for (const z of [-1, 1]) T.block(.4, th, .4, x * (t / 2 - .12), 0, z * (t / 2 - .12), TRIM);
  sides(T, ring(t, t)).forEach(({ F }, i) => { archPane(F, 0, 9.7, 1.3, 2.0, .06, 0x2a2622); for (let y = 9.9; y < 11.2; y += .3) F.trim(1.1, .08, .1, 0, y, OAK, { n: .04 }); disc(F, 0, 8.2, .86, .05, TRIM, 16); disc(F, 0, 8.2, .74, .08, 0x23303c, 16); F.pane(0, 8.18, .07, .56, .1, GILT); F.pane(.18, 8.16, .4, .07, .1, GILT); if (i !== 0) archPane(F, 0, 3.2, .6, 1.5, .04, 0x3c4850); });
  const F = T.sub(0, 0, t / 2); archPane(F, 0, .05, 2.0, 3.2, .06, ASHLAR); archPane(F, 0, .05, 1.5, 2.8, .1, 0x5a3b28); F.pane(0, .05, .07, 2.6, .12, OAK); F.block(2.6, .2, 1.1, 0, -.08, .5, ASHLAR); disc(F, 0, 4.4, .6, .06, LIT, 12);
  if (v & 1) { T.prism(ring(t + .5, t + .5), th + .16, th + 1.5, SLATE, { to: ngon(1.75, 4, 0, 0, .5), top: null }); T.prism(ngon(1.8, 8), th + 1.3, th + 9.5, SLATE, { to: ngon(.05, 8), top: null }); T.rod([0, th + 9.3, 0], [0, th + 11, 0], .05, GILT); T.block(.7, .1, .1, 0, th + 10.3, 0, GILT); }
  else { const c = v ? COPPER : COPPER; T.prism(ring(t + .4, t + .4), th + .16, th + .9, c, { to: ngon(1.7, 8), top: null }); spin(T, [[1.5, th + .8], [1.5, th + 1.9], [1.7, th + 2.0], [2.15, th + 2.7], [2.2, th + 3.4], [1.75, th + 4.3], [.9, th + 5.1], [.42, th + 5.9], [.2, th + 7.0]], 0, 0, 12, c, { metal: .3 }); T.rod([0, th + 6.9, 0], [0, th + 8.6, 0], .05, GILT); T.block(.7, .1, .1, 0, th + 8.0, 0, GILT); spin(T, [[.05, th + 6.9], [.24, th + 7.1], [.05, th + 7.35]], 0, 0, 8, GILT); }
}
/* town hall: arcade, painted front, steep hipped roof with dormers and a clock turret */
function rathaus(K) {
  const { G } = K, w = 14.6, d = 9.6, wall = OCHRE, y0 = 3.6, y = 9.4, H = 5.2; G.prism(ring(w, d), -1.2, y, wall, { top: null }); G.prism(ring(w + .2, d + .2), -1.2, .7, ASHLAR2, { top: null });
  G.prism(ring(w + 1.1, d + 1.1), y - .02, y + H, TILE[0], { to: ring(w - 5.2, .5), top: shade(TILE[0], .7) }); G.prism(ring(w + .7, d + .7), y - .36, y, TRIM);
  sides(G, ring(w, d)).forEach(({ F, L }, i) => {
    const n = i & 1 ? 4 : 6, p = (L - 1) / n; F.trim(L, .26, .18, 0, y0 - .1, TRIM); F.trim(L, .16, .14, 0, 6.4, TRIM); for (const g of [-1, 1]) for (let k = 0; k < 12; k++) F.trim(k & 1 ? .44 : .62, .72, .08, g * (L / 2 - (k & 1 ? .22 : .31)), k * .78, TRIM);
    for (const u of row(n, p)) { if (i === 0) { archPane(F, u, .2, p - .5, 3.1, .05, ASHLAR); archPane(F, u, .2, p - .9, 2.8, .08, Math.abs(u) < p ? LIT : 0x2e2620); } else K.win(F, u, 1.0, 1.0, 1.5, TRIM); K.win(F, u, 4.1, 1.15, 1.7, TRIM, { mid: 1, sill: 1, lit: .6 }); K.win(F, u, 6.95, 1.05, 1.6, TRIM, { mid: 1, lit: .4 }); F.poly([[u - .8, 5.95, .1], [u + .8, 5.95, .1], [u, 6.35, .1]], TRIM); }
    if (i === 0) { F.trim(6.0, .2, 1.2, 0, 3.72, ASHLAR); F.trim(6.0, .1, .1, 0, 4.6, IRON, { n: 1.1 }); for (const u of row(21, .29)) F.rod([u, 3.9, 1.15], [u, 4.6, 1.15], .02, IRON, { seg: 3 }); for (const u of [-3.6, 3.6]) { F.rod([u, 6.6, .1], [u, 7.2, 1.6], .05, IRON); F.pane(u, 4.6, .9, 2.2, .3, 0xa8322a); } }
    if (!(i & 1)) for (const u of row(4, 2.9)) { const T = F.sub(u, y + .55, -.55); T.prism(ring(1.1, 1.6, 0, -.6), 0, 1.35, wall, { top: null }); K.win(T, 0, .25, .7, .85, TRIM, { n: .2, lit: .5 }); pitched(T, 1.1, 2.0, 1.3, .8, .16, TILE[0], { n: -.7 }); }
  });
  const T = G.sub(0, y + H - .3, 0); T.prism(ring(2.4, 2.4), 0, 3.6, wall, { top: null }); sides(T, ring(2.4, 2.4)).forEach(({ F }) => { disc(F, 0, 1.4, .8, .04, 0x23303c, 16); disc(F, 0, 1.4, .1, .07, GILT, 6); F.pane(0, 1.4, .08, .6, .06, GILT); F.pane(.2, 1.36, .45, .08, .06, GILT); archPane(F, 0, 2.4, .9, 1.0, .04, 0x2a2622); }); T.prism(ring(2.8, 2.8), 3.6, 3.8, TRIM); spin(T, [[1.75, 3.8], [1.3, 4.6], [1.45, 5.3], [.9, 6.1], [.3, 6.8], [.08, 8.4]], 0, 0, 8, COPPER, { metal: .3 }); T.rod([0, 8.2, 0], [0, 9.6, 0], .05, GILT); T.block(.7, .4, .05, .35, 9.0, 0, GILT);
}
/* castle: four round towers joined by walls, a square keep and a gatehouse */
function battlement(F, L, y, col, t = .5) { F.block(L, .5, t, 0, y, -t / 2, col); for (const u of row(Math.max(2, Math.round(L / 1.2)), L / Math.max(2, Math.round(L / 1.2)))) F.block(.62, .75, t, u, y + .5, -t / 2, col); }
function keep(K) {
  const { G, R } = K, S = 6.3, C = ASHLAR, D = ASHLAR2; G.prism(ring(14.4, 14.4), -2.4, .15, RUBBLE, { top: PAVE });
  sides(G, ring(12.6, 12.6)).forEach(({ F, L }, i) => { F.block(L, 5.2, 1.1, 0, 0, -.5, C, { top: PAVE2 }); battlement(F, L - 3, 5.2, C); F.trim(L - 3, .22, .18, 0, 4.9, D); for (const u of row(4, 2.6)) if (i || Math.abs(u) > 2) F.pane(u, 2.4, .22, 1.3, .06, 0x1f1c19); });
  for (const x of [-1, 1]) for (const z of [-1, 1]) { const T = G.sub(x * S, 0, z * S), h = x * z > 0 ? 9.2 : 7.8; T.prism(ngon(2.25, 14), -2.4, 1.2, D, { to: ngon(1.95, 14), top: null }); T.prism(ngon(1.95, 14), 1.2, h, C, { top: null }); T.prism(ngon(1.95, 14), h - .7, h, D, { to: ngon(2.3, 14), top: null }); T.prism(ngon(2.3, 14), h, h + 1.2, C, { top: null }); T.prism(ngon(2.65, 14), h + 1.1, h + 5.4, x > 0 ? SLATE : TILE[1], { to: ngon(.04, 14), top: null }); T.rod([0, h + 5.2, 0], [0, h + 6.6, 0], .05, GILT); for (let k = 0; k < 5; k++) { const F = T.sub(0, 0, 0, k * TAU / 5 + .4); F.pane(0, 3 + (k % 3) * 1.7, .24, 1.2, 1.93, 0x1f1c19); F.pane(0, h + .35, .5, .6, 2.29, R() < .5 ? LIT : 0x2a2622); } }
  const M = G.sub(-1.2, 0, -1.6), k = 6.4, h = 13.6; M.prism(ring(k, k), 0, h, C, { top: PAVE2 }); M.prism(ring(k + .4, k + .4), 0, 1.6, D, { to: ring(k, k), top: null }); M.prism(ring(k, k), h - .7, h, D, { to: ring(k + .8, k + .8), top: PAVE2 }); for (const x of [-1, 1]) for (const z of [-1, 1]) M.block(.8, h, .8, x * (k / 2 - .2), 0, z * (k / 2 - .2), D);
  sides(M, ring(k + .8, k + .8)).forEach(({ F, L }) => battlement(F, L, h, C)); sides(M, ring(k, k)).forEach(({ F }) => { for (const y of [4.2, 7.2, 10.2]) for (const u of [-1.4, 1.4]) { archPane(F, u, y, .95, 1.7, .04, TRIM); archPane(F, u, y + .1, .7, 1.45, .07, R() < .45 ? LIT : 0x33302c); } });
  M.prism(ring(k - 1.4, k - 1.4), h, h + 4.6, SLATE, { to: ring(2.2, .2), top: SLATE }); 
  /* hall beside the keep and the gatehouse in front */
  const Q = G.sub(3.4, 0, -1.6); Q.prism(ring(3.4, 7.6), 0, 6.4, LIME, { top: null }); both(Q, 7.6, F => gableWall(F, 3.4, 6.4, 2.6, LIME)); pitched(Q, 3.4, 7.6, 6.4, 2.6, .3, TILE[0]); { const F = Q.sub(1.7, 0, 0, HP); for (const u of row(4, 1.7)) K.win(F, u, 4.0, .7, 1.4, TRIM, { lit: .6 }); }
  const B = G.sub(0, 0, 6.6); B.prism(ring(5, 2.8), 0, 7.0, C, { top: PAVE2 }); const F = B.sub(0, 0, 1.4); battlement(F, 5, 7.0, C); battlement(B.sub(0, 0, -1.4, Math.PI), 5, 7.0, C); archPane(F, 0, .1, 2.9, 4.0, .05, D); archPane(F, 0, .1, 2.3, 3.6, .08, 0x2a211a); for (const u of row(5, .46)) F.pane(u, .1, .08, 3.0, .1, OAK); for (const u of [-1.9, 1.9]) { F.pane(u, 4.6, .22, 1.2, .05, 0x1f1c19); F.pane(u, 1.5, .8, 2.4, .06, 0x7d2a26); } F.trim(1.0, 1.1, .1, 0, 4.9, GILT); F.block(2.6, .18, 2, 0, -.02, .9, OAK);
}
export const ALPINE = { chalet: [9, 10, chalet], timber: [8, 10, timber], gable: [8, 9, gable], barn: [9, 13, barn], church: [10, 19, church], rathaus: [16, 12, rathaus], keep: [17, 17, keep] };
/* footprints; a function, because the helpers come from a module that imports this one */
export const alpineFoot = type => ({ chalet: ring(7.4, 7.8), timber: ring(6.6, 8.4), gable: ring(6.8, 7.6), barn: ring(7.6, 11.4), church: ring(7.4, 14.6, 0, 0), rathaus: ring(14.6, 9.6), keep: ring(14.4, 14.4) })[type];

/* ---------- places troops can take: 't' is painted in the holder's colour ---------- */
const yard = (G, r, c = .8, col = PAVE) => { G.prism(cut(r * 2, r * 2, c), -1.4, .22, PAVE2, { top: col }); held(G.b, 'side', () => { const o = cut(r * 2 - .16, r * 2 - .16, c), i = cut(r * 2 - .6, r * 2 - .6, c); G.polys(o.map((p, k) => { const m = (k + 1) % o.length; return [[p[0], .235, p[1]], [o[m][0], .235, o[m][1]], [i[m][0], .235, i[m][1]], [i[k][0], .235, i[k][1]]]; }), 't', { surf: false }); }); };
const standard = (b, x, z, h = 6.4, w = 1.8) => flagmast(b, x, .22, z, h * 1.25, w * 1.75);
/* mountain airfield: drop zone, hangar cut into the slope behind it, control tower, windsock */
function airhead(b) {
  const K = kit(b, 0, 91), { G } = K, T = .22, r = 7.9; yard(G, r, 1.6, 0x5c5e60); const L = G.sub(1.2, 0, 2.0);
  L.lid(ngon(4.7, 28), T + .015, 0xc9c6ba, { surf: false }); L.lid(ngon(4.3, 28), T + .025, 0x54575a, { surf: false }); held(b, 'side', () => L.lid(ngon(3.0, 24), T + .035, 't', { surf: false })); L.lid(ngon(2.6, 24), T + .045, 0x54575a, { surf: false });
  /* arrow: which way they come in */
  L.poly([[-1.5, T + .06, .2], [1.5, T + .06, .2], [0, T + .06, -1.9]], 0xd8d4c4, { surf: false }); L.poly([[-.55, T + .06, 1.9], [.55, T + .06, 1.9], [.55, T + .06, .2], [-.55, T + .06, .2]], 0xd8d4c4, { surf: false }); for (let i = 0; i < 12; i++) { const a = i / 12 * TAU; L.block(.2, .14, .2, Math.cos(a) * 4.95, T, Math.sin(a) * 4.95, i % 3 ? FLOOD : RED); }
  /* hangar: a round roof between two walls */
  const H = G.sub(2.0, 0, -5.1), n = 12, R = 4.6, arc = Array.from({ length: n + 1 }, (_, i) => { const a = Math.PI * i / n; return [Math.cos(a) * R, .9 + Math.sin(a) * 3.7]; }), z0 = 2.3, z1 = -2.4;
  for (let i = 0; i < n; i++) { const p = arc[i], q = arc[i + 1]; H.poly([[p[0], p[1], z0], [p[0], p[1], z1], [q[0], q[1], z1], [q[0], q[1], z0]], 0x6f7a72, { surf: 'corrugated', metal: .3 }); if (i === 5 || i === 6) held(b, 'side', () => { for (const [z, y] of [[z0, z0 - .7], [z1 + .7, z1]]) H.poly([[p[0], p[1] + .03, z], [p[0], p[1] + .03, y], [q[0], q[1] + .03, y], [q[0], q[1] + .03, z]], 't', { surf: false }); }); H.poly([[0, .9, z1], [q[0], q[1], z1], [p[0], p[1], z1]], 0x5d665f); H.poly([[0, .9, z0 - .5], [p[0], p[1], z0 - .5], [q[0], q[1], z0 - .5]], 0x23282a); beam(H, [p[0], p[1], z0], [q[0], q[1], z0], [.24, .3], BETON); }
  for (const g of [-1, 1]) { H.block(.5, 1.0, z0 - z1, g * R, T, (z0 + z1) / 2, BETON); } H.block(9.2, .7, .3, 0, T, z0 - .5, 0x23282a); for (const u of [-2.6, 0, 2.6]) H.pane(u, 3.0, 1.0, .16, z0 - .44, FLOOD); for (const u of [-3.1, 3.1]) H.pane(u, T, 1.6, 2.5, z0 - .4, 0x7f8a82);
  /* tower */
  const C = G.sub(-5.4, T, -4.6); C.prism(cut(2.5, 2.5, .5), 0, 6.4, BETON, { to: cut(2.1, 2.1, .4), top: null }); for (const y of [2, 4]) sides(C, ring(2.3, 2.3)).forEach(({ F }) => F.pane(0, y, .8, .5, .03, 'g')); C.prism(ngon(1.4, 8), 6.3, 6.9, BETON2, { to: ngon(2.1, 8), top: null }); C.prism(ngon(2.0, 8), 6.9, 8.3, 'g', { to: ngon(2.25, 8), top: null }); for (let i = 0; i < 8; i++) { const a = i / 8 * TAU; C.rod([Math.sin(a) * 2.03, 6.9, Math.cos(a) * 2.03], [Math.sin(a) * 2.28, 8.3, Math.cos(a) * 2.28], .05, 0xd4d6d2); } C.prism(ngon(2.5, 8), 8.3, 8.6, BETON2); held(b, 'side', () => C.prism(ngon(2.53, 8), 8.34, 8.62, 't', { surf: false, top: null })); K.beacon(C, 0, 8.6, 0, 1.8); C.rod([.8, 8.6, .4], [.8, 10.6, .4], .03, IRON);
  /* pallets waiting under nets, a tug, lamps, windsock */
  for (const [x, z, h] of [[-6.4, .4, 1.1], [-6.3, 2.1, .8], [-4.8, 1.1, 1.0]]) { G.block(1.3, .16, 1.3, x, T, z, 0x7a5c3a); G.block(1.15, h, 1.15, x, T + .16, z, 0x5d6b3b); G.block(1.2, .1, .14, x, T + .5, z, 0x2a2a22); } mast(G, -7.0, T, 5.6, 6.6); mast(G, 7.0, T, -1.6, 6.6);
  G.rod([6.9, T, 6.6], [6.9, 4.6, 6.6], .06, 0xd4d6d2); for (let i = 0; i < 4; i++) { const S = G.sub(6.9, 4.4, 6.6, .9); S.prism(ring(.52 - i * .08, .52 - i * .08, .4 + i * .5, 0), -.26 + i * .03, .26 - i * .05, i & 1 ? 0xe4e2da : [0xe0561c, 0, 0, 0, .1, .6]); }
  standard(b, -7.0, 7.0, 7.4, 2.1); b.meta.h = 6;
}
/* battery: a concrete ring dug into the rock, shell hoist and shelters round it; the gun stands on it as fortgun */
function battery(b) {
  const K = kit(b, 0, 92), { G } = K; G.prism(ngon(4.95, 12), -1.6, .5, BETON2, { to: ngon(4.5, 12), top: BETON }); held(b, 'side', () => G.prism(ngon(4.6, 12), .28, .46, 't', { surf: false, top: null })); G.prism(ngon(3.1, 20), .4, .95, BETON, { to: ngon(2.8, 20), top: 0x4c5052 }); for (let i = 0; i < 12; i++) { const a = i / 12 * TAU; G.lid(ngon(.14, 6, Math.sin(a) * 2.45, Math.cos(a) * 2.45), .97, IRON); }
  for (const a of [2.3, 3.14, 3.98]) { const F = G.sub(0, 0, 0, a).sub(0, .5, 3.9); F.block(1.7, 1.1, 1.0, 0, 0, 0, BETON, { top: 0x64705a }); F.pane(0, .05, .7, .9, .52, 0x3c4442); held(b, 'side', () => F.block(1.74, .1, .34, 0, 1.06, .38, ...PAINT)); }
  for (const a of [-.9, .9]) { const F = G.sub(0, 0, 0, a).sub(0, .5, 3.95); for (let i = 0; i < 5; i++) F.cyl(.13, .9, -.6 + i * .3, .02, 0, i & 1 ? 0x8a7a3c : 0x6d6a4a, { seg: 6 }); F.block(1.7, .1, .4, 0, 0, 0, 0x7a5c3a); }
  standard(b, -3.9, -3.4, 5.6, 1.6); b.meta.h = 3;
}
/* the gun: an armored cupola with two long barrels */
function fortgun(b) {
  const ARM = 0x5c6660, ARM2 = 0x4a534e, M = { metal: .45, rough: .5 }; b.cyl(2.5, .5, 0, 1.0, 0, ARM2, { seg: 20, ...M });
  b.part('turret', [0, 1.2, 0]); b.lathe([[.001, 1.62], [.9, 1.56], [1.7, 1.24], [2.15, .8], [2.3, .3], [2.3, 0], [.001, 0]].reverse(), 0, 1.2, 0, ARM, { axis: 'y', seg: 20, ...M }); b.box(2.3, 1.15, 1.5, 0, 1.95, 1.5, ARM, { rx: -.18, ...M }); b.box(2.36, .16, 1.0, 0, 2.62, 1.1, 't', { rx: -.18 }); b.cyl(2.34, .14, 0, 1.42, 0, 't', { seg: 20 });
  b.cyl(.42, .3, -.8, 2.85, -.3, ARM2, { seg: 10, ...M }); b.box(.5, .16, .08, -.8, 2.9, .12, 'g'); b.box(.9, .5, .7, .7, 2.65, -.9, ARM2, M); b.cyl(.03, 2.2, 1.2, 3.4, -1.1, 'm', { seg: 4 }); for (let i = 0; i < 9; i++) { const a = i / 9 * TAU + .3; b.sph(.07, Math.cos(a) * 2.2, 1.95 - .1, Math.sin(a) * 2.2, ARM2, { seg: 5 }); }
  b.part('barrel', [0, 2.05, 1.4], 'turret'); for (const s of [-1, 1]) { b.lathe([[.001, 0], [.3, 0], [.3, 1.2], [.2, 1.35], [.17, 3.4], [.15, 5.4], [.24, 5.45], [.24, 6.1], [.15, 6.15], [.1, 6.15]], s * .58, 2.05, 1.7, ARM2, { seg: 12, ...M }); b.cyl(.09, .02, s * .58, 2.05, 7.86, 'k', { rx: HP, seg: 10 }); }
  b.meta.muzzle = [0, 2.05, 7.8]; b.meta.elev = .32; b.meta.h = 4;
}
/* summit radar: turning antenna on a blockhouse, a white radome beside it */
function radar(b) {
  const K = kit(b, 0, 93), { G } = K, T = .22; yard(G, 4.9, .9); G.block(5.2, 2.6, 3.4, -1.2, T, -2.2, BETON, { top: PAVE2 }); held(b, 'side', () => { G.trim(5.3, .4, .06, -1.2, 2.3, 't', { n: -.5, surf: false }); G.block(5.2, .04, .4, -1.2, T + 2.6, -.72, 't', { surf: false }); G.block(5.2, .04, .4, -1.2, T + 2.6, -3.68, 't', { surf: false }); }); const F = G.sub(-1.2, T, -.5); for (const u of [-1.6, 1.6]) F.pane(u, 1.0, .9, .6, .04, LIT); F.pane(0, 0, .9, 1.9, .04, 0x4b5450);
  G.prism(ngon(1.9, 12, 2.6, 1.8), T, 1.5, BETON2, { top: null }); spin(G, [[2.0, 1.4], [2.35, 2.2], [2.4, 3.0], [2.1, 4.0], [1.4, 4.75], [.5, 5.1], [.02, 5.15]], 2.6, 1.8, 14, 0xd9dcd8, { rough: .5 }); for (let i = 0; i < 7; i++) { const a = i / 7 * TAU; G.rod([2.6 + Math.cos(a) * 2.42, 2.9, 1.8 + Math.sin(a) * 2.42], [2.6 + Math.cos(a + .3) * 1.42, 4.8, 1.8 + Math.sin(a + .3) * 1.42], .035, 0x9aa09c, { seg: 3 }); }
  /* lattice mast */
  const m = [-1.6, -2.2], h = 7.4; for (const x of [-1, 1]) for (const z of [-1, 1]) G.rod([m[0] + x * .9, 2.7, m[1] + z * .9], [m[0] + x * .45, h, m[1] + z * .45], .07, STEELW); for (let k = 0; k < 4; k++) { const y = 2.9 + k * 1.15, a = .9 - k * .11, c = a - .11; for (const g of [-1, 1]) { G.rod([m[0] - a, y, m[1] + g * a], [m[0] + c, y + 1.15, m[1] + g * c], .035, STEELW, { seg: 3 }); G.rod([m[0] + g * a, y, m[1] - a], [m[0] + g * c, y + 1.15, m[1] + c], .035, STEELW, { seg: 3 }); } } G.block(1.4, .2, 1.4, m[0], h, m[1], IRON);
  G.cyl(.14, 2.4, 3.6, T, -3.4, IRON, { seg: 6 }); G.block(1.4, 1.0, .9, -3.6, T, 3.2, 0x66705f); K.hvac(G, .5, 2.8, -2.9, .7); standard(b, -4.0, 1.2, 5.4, 1.6);
  b.part('spin', [m[0], h + .3, m[1]]); const S = K.G; S.cyl(.22, .7, m[0], h + .2, m[1], IRON, { seg: 8 }); const N = S.sub(m[0], h + .5, m[1]); for (let i = 0; i < 8; i++) { const u0 = -2.8 + i * .7, z = u => .3 + .06 * u * u; N.polys([[[u0, .2, z(u0)], [u0 + .7, .2, z(u0 + .7)], [u0 + .7, 1.9, z(u0 + .7) + .25], [u0, 1.9, z(u0) + .25]], [[u0 + .7, .2, z(u0 + .7) - .1], [u0, .2, z(u0) - .1], [u0, 1.9, z(u0) + .15], [u0 + .7, 1.9, z(u0 + .7) + .15]]], i === 0 || i === 7 ? 0xe4e2da : 0xc9672c, { surf: false }); } N.rod([0, .3, .3], [0, .9, 1.9], .06, IRON); N.block(.5, .3, .3, 0, .8, 1.9, IRON); for (const y of [.5, 1.1, 1.7]) N.rod([-2.8, y, .6], [2.8, y, .6], .04, IRON); b.part('body'); b.meta.h = 6;
}
/* alpine hospital: a sanatorium with sun balconies and a red cross on its roof */
function hospital(b) {
  const K = kit(b, 0, 94), { G } = K, T = .22, w = 8.4, d = 4.6, y = T + 7.95, W = 0xdcd8cc; surf(W, 'plaster'); yard(G, 4.95, .7); const B = G.sub(0, 0, -1.8); B.prism(ring(w, d), T, y, W, { top: null }); B.prism(ring(w + .1, d + .1), T, T + .6, ASHLAR2, { top: null });
  B.prism(ring(w + 1, d + 1), y, y + 2.5, SLATE, { to: ring(w - 3, .6), top: SLATE }); B.prism(ring(w + .6, d + .6), y - .3, y, TRIM); const F = B.sub(0, T, d / 2);
  for (let k = 0; k < 3; k++) { for (const u of row(5, 1.62)) if (k || u) { F.pane(u, .5 + k * 2.65, 1.05, 1.8, .04, k + Math.round(u) & 1 ? LIT : 'g'); F.pane(u, .5 + k * 2.65, .07, 1.8, .06, TRIM); } if (k) { F.trim(w - .2, .14, 1.2, 0, .1 + k * 2.65, TRIM); F.trim(w - .2, .1, .08, 0, 1.0 + k * 2.65, LARCH, { n: 1.12 }); for (const u of row(13, .67)) F.rod([u, .2 + k * 2.65, 1.14], [u, 1.05 + k * 2.65, 1.14], .025, LARCH, { seg: 3 }); } }
  F.pane(0, 0, 1.7, 2.2, .05, LIT); F.trim(2.4, .16, 1.5, 0, 2.3, TRIM); held(b, 'side', () => F.trim(2.46, .2, .3, 0, 2.3, 't', { n: 1.26, surf: false })); for (const e of [-1, 1]) F.block(.14, 2.3, .14, e * 1.05, 0, 1.4, TRIM);
  sides(B, ring(w, d)).forEach(({ F: S }, i) => { if (i) for (let k = 0; k < 3; k++) for (const u of row(i === 2 ? 5 : 2, 1.6)) K.win(S, u, T + .8 + k * 2.65, .85, 1.3, TRIM); });
  /* cross panel standing on the ridge: seen from the front and from above */
  const C = B.sub(0, y + 1.35, 1.75); for (const [P, n] of [[C, 0]]) { P.poly([[-1.5, -.5, .75], [1.5, -.5, .75], [1.5, 1.55, -.95], [-1.5, 1.55, -.95]], 0xf0eee8, { surf: false }); P.poly([[-.3, -.35, .72], [.3, -.35, .72], [.3, 1.42, -.75], [-.3, 1.42, -.75]].map(q => [q[0], q[1] + .06, q[2] + .06]), CROSS); P.poly([[-1.05, .3, .18], [1.05, .3, .18], [1.05, .78, -.22], [-1.05, .78, -.22]].map(q => [q[0], q[1] + .07, q[2] + .07]), CROSS); }
  /* ambulance, a landing cross in the yard, firs in tubs */
  G.lid(ngon(1.7, 20, 2.2, 3.0), T + .015, 0xf0eee8, { surf: false }); for (const [a, c] of [[.42, 1.2], [1.2, .42]]) G.poly([[2.2 - c, T + .03, 3.0 + a], [2.2 + c, T + .03, 3.0 + a], [2.2 + c, T + .03, 3.0 - a], [2.2 - c, T + .03, 3.0 - a]], CROSS); const A = G.sub(-2.4, T, 3.0, HP); A.block(1.2, 1.15, 2.4, 0, .3, 0, 0xe4e2da, { surf: false }); A.block(1.15, .7, .7, 0, .3, 1.5, 0xe4e2da, { surf: false }); A.block(1.22, .2, 2.42, 0, .8, 0, CROSS); for (const x of [-.55, .55]) for (const z of [-.8, 1.2]) A.cyl(.28, .16, x, .2, z, 0x1d1e1f, { seg: 9, rz: HP }); A.block(.7, .12, .2, 0, 1.45, .9, [0x4aa0ff, 0, 0, 0, .8, .4]);
  standard(b, -4.2, 4.2, 5.8, 1.7); b.meta.h = 6;
}
/* tank works: north-light roof, tall doors, a hull on the apron, chimney */
function armsworks(b) {
  const K = kit(b, 0, 95), { G } = K, T = .22, BR = 0x86503c, w = 10.4, d = 7.0, H = 5.0; surf(BR, 'brick'); yard(G, 5.95, .7, 0x67686a); const B = G.sub(0, 0, -2.1); B.prism(ring(w, d), T, H, BR, { top: 0x5a5c5c }); B.prism(ring(w + .16, d + .16), T, .9, BETON, { top: null }); B.prism(ring(w + .14, d + .14), H - .3, H, TRIM, { top: null });
  const n = 4, p = w / n; for (let i = 0; i < n; i++) { const a = -w / 2 + i * p, c = a + p, z = d / 2, k = 1.7; B.poly([[a, H, z], [c, H, z], [a, H + k, z]], BR); B.poly([[c, H, -z], [a, H, -z], [a, H + k, -z]], BR); B.poly([[a, H + k, z], [c, H, z], [c, H, -z], [a, H + k, -z]], SLATE); held(b, 'side', () => { for (const [v, s] of [[z, z - .5], [-z + .5, -z]]) B.poly([[a, H + k + .03, v], [c, H + .03, v], [c, H + .03, s], [a, H + k + .03, s]], 't', { surf: false }); }); B.poly([[a, H, -z], [a, H, z], [a, H + k, z], [a, H + k, -z]], [0xbfd0d4, 0, 0, .2, .22, .2]); for (let q = -2; q <= 2; q++) B.poly([[a - .03, H, q * 1.35 - .05], [a - .03, H, q * 1.35 + .05], [a - .03, H + k, q * 1.35 + .05], [a - .03, H + k, q * 1.35 - .05]], IRON); }
  const F = B.sub(0, T, d / 2); for (const u of [-2.7, 2.7]) { F.trim(4.4, 4.0, .14, u, 0, BETON); if (u < 0) { F.pane(u, 0, 3.8, 3.7, .16, 0x1d2022); F.pane(u, 3.0, 3.6, .3, .18, LIT); } else { F.pane(u, 0, 3.8, 3.7, .16, 0x59646a, { surf: 'corrugated' }); held(b, 'side', () => F.pane(u, 1.6, 3.8, .4, .19, 't', { surf: false })); } for (const g of [-1, 1]) F.pane(u + g * 2.05, 0, .2, 1.3, .17, 0xc79a28); } held(b, 'side', () => F.trim(w, .34, .12, 0, 4.12, 't', { surf: false }));
  sides(B, ring(w, d)).forEach(({ F: S, L }, i) => { if (i) for (const u of row(Math.round(L / 1.9), 1.9)) { archPane(S, u, 1.6, 1.25, 2.4, .05, TRIM); archPane(S, u, 1.68, 1.05, 2.2, .08, i + Math.round(u) & 1 ? LIT : 0x3c4850); } });
  /* chimney */
  G.prism(ngon(.75, 10, -4.6, -5.1), T, 11.6, BR, { to: ngon(.5, 10, -4.6, -5.1), top: 0x1d1c1b }); G.prism(ngon(.62, 10, -4.6, -5.1), 9.6, 9.9, TRIM); held(b, 'side', () => G.prism(ngon(.6, 10, -4.6, -5.1), 10.7, 11.1, 't', { surf: false }));
  /* a hull half way through the open door, tracks and tooling */
  const V = G.sub(-2.7, T, 1.9); for (const g of [-1, 1]) { V.block(.5, .75, 4.0, g * .95, 0, 0, 0x26282a); for (const z of row(5, .78)) V.cyl(.3, .54, g * .95, .1, z, 0x3c4144, { seg: 8, rz: HP }); } V.block(1.5, .6, 4.1, 0, .45, 0, 0x5f6a4c); V.block(2.3, .16, 3.4, 0, .95, -.1, 0x5f6a4c); V.prism(ngon(.85, 14), 1.1, 1.22, 0x26282a);
  G.block(1.7, .7, 1.0, 1.6, T, 3.0, 0x5f6a4c); G.cyl(.12, 3.2, 3.8, T + .25, 2.4, 0x5f6a4c, { seg: 8, rx: HP }); for (const z of [1.4, 3.4]) G.block(.9, .3, .2, 3.8, T, z, 0x7a5c3a); mast(G, 5.4, T, 4.9, 5.4, 3); standard(b, -5.3, 5.2, 6.2, 1.8); b.meta.h = 6;
}
/* command bunker: a turfed concrete dome over steel doors, aerials on top */
function bunker(b) {
  const K = kit(b, 0, 96), { G } = K, T = .22, TURF = 0x5f7048; yard(G, 4.95, .8); spin(G, [[4.5, T], [4.3, 1.4]], 0, -.7, 14, BETON2); spin(G, [[4.3, 1.4], [3.6, 2.5], [2.5, 3.2], [1.2, 3.5]], 0, -.7, 14, TURF); G.lid(ngon(1.2, 14, 0, -.7), 3.5, TURF); held(b, 'side', () => G.prism(ngon(4.42, 14, 0, -.7), 1.02, 1.32, 't', { surf: false }));
  const F = G.sub(0, T, 3.62); F.block(4.6, 2.9, 2.6, 0, 0, -1.0, BETON, { top: BETON2 }); F.block(5.0, .5, 3.0, 0, 2.6, -.9, BETON2); for (const g of [-1, 1]) { F.block(.7, 2.0, 1.0, g * 2.5, 0, .7, BETON); F.pane(g * .82, .05, 1.55, 2.2, .33, 0x59625e); F.pane(g * .82, .5, 1.3, .1, .35, IRON); F.pane(g * .82, 1.6, 1.3, .1, .35, IRON); } F.pane(0, .05, .08, 2.2, .35, IRON); held(b, 'side', () => { F.pane(0, 2.65, 3.4, .38, .63, 't', { surf: false }); F.block(5.0, .04, .34, 0, 3.1, .42, 't', { surf: false }); }); for (const u of [-1.9, 1.9]) F.pane(u, 2.0, .3, .2, .34, FLOOD);
  for (const a of [-1.2, 1.2]) { const S = G.sub(0, 0, -.7, a).sub(0, 1.5, 3.9); S.block(1.6, .8, .9, 0, 0, -.3, BETON); S.pane(0, .3, 1.2, .22, .17, 0x15181a); }
  G.rod([-1.0, 3.3, -1.6], [-1.0, 8.2, -1.6], .07, STEELW); for (const y of [5.4, 6.4, 7.4]) for (const g of [0, 1]) G.sub(-1.0, y, -1.6, g * HP).rod([-.8, 0, 0], [.8, 0, 0], .03, STEELW, { seg: 3 }); G.block(.24, .26, .24, -1.0, 8.2, -1.6, RED); G.cyl(.5, .6, 1.3, 3.1, -1.7, 0xd4d6d2, { seg: 10 }); { const D = G.sub(1.3, 4.0, -1.7, .6); spin(D.sub(0, 0, 0), [[.2, 0], [.9, .35], [1.15, .75]], 0, 0, 14, 0xd4d6d2); spin(D, [[1.12, .74], [.85, .4], [.05, .1]], 0, 0, 14, 0xb9bdb8); D.rod([0, .1, 0], [0, 1.2, 0], .04, IRON); D.block(.2, .2, .2, 0, 1.1, 0, IRON); }
  for (let i = 0; i < 9; i++) G.block(.8, .4, .45, -4.2 + (i % 3) * .85, T + Math.floor(i / 3) * .38, 4.1, 0x9b8a66); standard(b, 4.1, 4.2, 6.4, 1.9); b.meta.h = 5;
}
/* gold reserve: a columned bank with a gilded dome and a guarded forecourt */
function bank(b) {
  const K = kit(b, 0, 97), { G } = K, T = .22, C = 0xb9b2a0, C2 = 0x9b9484; surf([C, C2], 'concrete'); yard(G, 4.95, .7, 0x918b7d); const B = G.sub(0, 0, -1.2); for (let i = 0; i < 3; i++) B.block(8.6 - i * .4, .24, 7.0 - i * .5, 0, T + i * .24, .1, C2); const y = T + .72, H = y + 5.0;
  B.prism(ring(7.4, 4.6, 0, -.7), y, H, C, { top: C2 }); sides(B.sub(0, 0, -.7), ring(7.4, 4.6)).forEach(({ F, L }, i) => { if (i) for (const u of row(i === 2 ? 4 : 3, 1.65)) { archPane(F, u, y + .9, 1.0, 2.8, .04, TRIM); archPane(F, u, y + 1.0, .76, 2.5, .07, i & 1 ? LIT : 0x3c4850); } });
  B.block(8.2, .9, 6.6, 0, H, -.1, C); B.prism(ring(8.5, 6.9, 0, -.1), H + .8, H + 1.0, TRIM); const F = B.sub(0, 0, 3.2); held(b, 'side', () => { F.pane(0, H + .22, 6.6, .4, .02, 't', { surf: false }); for (const g of [-1, 1]) { const q = [[g * 3.9, H + 1.17, 3.32], [g * 3.4, H + 1.37, 3.32], [g * 3.4, H + 1.37, 1.2], [g * 3.9, H + 1.17, 1.2]]; B.poly(g > 0 ? q.reverse() : q, 't', { surf: false }); } });
  for (const u of row(6, 1.36)) { B.cyl(.4, .24, u, y, 2.75, TRIM, { seg: 10 }); pole(B, .32, 4.6, u, y + .2, 2.75, TRIM, 10, .27); B.block(.8, .24, .8, u, H - .24, 2.75, TRIM); }
  /* pediment and dome */
  F.poly([[-4.1, H + 1.0, .1], [4.1, H + 1.0, .1], [0, H + 2.6, .1]], C); disc(F, 0, H + 1.6, .5, .14, GILT, 16); for (const g of [-1, 1]) beam(F, [g * 4.2, H + 1.05, 0], [0, H + 2.7, 0], [.4, .22], TRIM); B.polys([[[-4.2, H + 1.0, 3.3], [0, H + 2.65, 3.3], [0, H + 2.65, 1.2], [-4.2, H + 1.0, 1.2]], [[4.2, H + 1.0, 3.3], [0, H + 2.65, 3.3], [0, H + 2.65, 1.2], [4.2, H + 1.0, 1.2]].reverse()], SLATE);
  const D = B.sub(0, 0, -1.1); D.prism(ngon(1.95, 16), H + 1.0, H + 2.3, C, { top: null }); for (let i = 0; i < 8; i++) D.sub(0, 0, 0, i * TAU / 8).pane(0, H + 1.25, .5, .8, 1.94, LIT); D.prism(ngon(2.15, 16), H + 2.3, H + 2.5, TRIM); spin(D, [[2.0, H + 2.5], [1.9, H + 3.2], [1.5, H + 3.9], [.8, H + 4.4], [.25, H + 4.55]], 0, 0, 16, GILT, { metal: .8 }); D.prism(ngon(.3, 8), H + 4.5, H + 5.1, TRIM, { top: null }); D.prism(ngon(.36, 8), H + 5.1, H + 5.7, GILT, { to: ngon(.03, 8), top: null });
  B.pane(0, y, 1.6, 3.0, 1.64, 0x4d3a22); B.pane(0, y, .08, 3.0, 1.66, GILT); disc(B, 0, y + 1.7, .5, 1.68, GILT, 14); for (const u of [-2.4, 2.4]) { archPane(B, u, y + .7, 1.1, 2.6, 1.64, TRIM); archPane(B, u, y + .8, .85, 2.35, 1.67, LIT); }
  /* a pallet of bars and an armored van in the forecourt */
  for (let k = 0; k < 3; k++) for (let i = 0; i < 4 - k; i++) G.block(.34, .18, .8, 2.6 + i * .4 + k * .2, T + .16 + k * .19, 3.9, GILT); G.block(1.9, .16, 1.0, 3.2, T, 3.9, 0x7a5c3a); const A = G.sub(-2.6, T, 4.0, HP); A.block(1.25, 1.2, 2.5, 0, .3, 0, 0x3d4a52, { surf: false }); A.block(1.2, .7, .7, 0, .3, 1.5, 0x3d4a52, { surf: false }); A.block(1.27, .18, 2.52, 0, .9, 0, 0xb8bcb8, { surf: false }); for (const x of [-.55, .55]) for (const z of [-.8, 1.2]) A.cyl(.28, .16, x, .2, z, 0x1d1e1f, { seg: 9, rz: HP });
  standard(b, 4.3, .4, 7.2, 2.0); crew(b, T, [1.5, 3.7, 2.4], [-1.0, 3.3, .3]); b.meta.h = 7;
}
export const STRONGHOLDS = { airhead, battery, fortgun, radar, hospital, armsworks, bunker, bank };
