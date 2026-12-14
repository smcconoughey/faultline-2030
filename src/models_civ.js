import { MB, S } from './kit.js';
import { HP, TAU, mkRng } from './util.js';

const cache = new Map();
/* ---------- civilian buildings ---------- */
const STY = {
  town: { wall: [0xd8d0c0, 0xc9b99a, 0xb9c2c9, 0xcfc6a8], roof: [0x8a3b2e, 0x5a5f66, 0x70543a], trim: 0xf0ece4, flat: 0x77787a },
  adobe: { wall: [0xcbb08a, 0xd9c29c, 0xb99a70, 0xc4a57c], roof: [0xb89a72, 0xa88a62, 0xc4a880], trim: 0xe8d8b8, flat: 0xb89a72 },
  resort: { wall: [0xf2efe6, 0xf6e6c8, 0xdff0ee, 0xffe2cc], roof: [0xc8603a, 0x2f8f8a, 0xb88a4a], trim: 0xffffff, flat: 0xd8d4c8 },
};
const win = (b, w, d, y, n, m, z, lit) => { for (let i = 0; i < n; i++) for (let j = 0; j < m; j++) { const x = (i - (n - 1) / 2) * (w / n); b.box(w / n * .5, .7, .08, x, y + j * 1.5, z, lit && ((i * 7 + j * 3) % 5 === 0) ? [0xffe9a8, 0, 0, 0, .5, .4] : 'g'); } };
function gable(b, w, d, y, h, col, over = .35) { b.ext([[-d / 2 - over, 0], [0, h], [d / 2 + over, 0]], w + over * 2, 0, y, 0, col, { bevel: .04 }); }
function civ(b, style, type, w, d, v, snow) {
  const S = STY[style] || STY.town, W = S.wall[v % S.wall.length], R = snow ? 0xe6ecf0 : S.roof[v % S.roof.length], flat = style === 'adobe', hw = w / 2 - .5, hd = d / 2 - .5;
  const roof = (bw, bd, y, h, x = 0, z = 0) => { if (flat) { b.box(bw + .2, .3, bd + .2, x, y + .15, z, snow ? 0xe6ecf0 : S.flat); b.box(bw + .3, .5, .2, x, y + .25, z + bd / 2, W); b.box(bw + .3, .5, .2, x, y + .25, z - bd / 2, W); b.box(.2, .5, bd + .3, x + bw / 2, y + .25, z, W); b.box(.2, .5, bd + .3, x - bw / 2, y + .25, z, W); } else { b.part('body'); b.ext([[-bd / 2 - .35, 0], [0, h], [bd / 2 + .35, 0]], bw + .7, x, y, z, R, { bevel: .04 }); } };
  switch (type) {
    case 'house': case 'house2': {
      const two = type === 'house2', H = two ? 5 : 3;
      b.box(w - 1, H, d - 1, 0, H / 2, 0, W); roof(w - 1, d - 1, H, 1.8);
      b.box(.9, 1.7, .1, -w * .15, .85, hd + .02, 0x5a4030); win(b, w - 2, d, 1.3, 2, two ? 2 : 1, hd + .02, true); win(b, w - 2, d, 1.3, 3, two ? 2 : 1, -hd - .02);
      if (!flat) b.box(.5, 1.6, .5, hw * .5, H + 1.2, -hd * .3, 0x8a6a5a); else if (v & 1) b.sph(1.2, hw * .3, H + .3, 0, snow ? 0xe6ecf0 : S.trim, { half: 1, seg: 8 });
      b.box(w - .4, .12, .9, 0, .06, hd + .5, 0x8a8478);
      break;
    }
    case 'shop': {
      b.box(w - 1, 3.2, d - 1, 0, 1.6, 0, W); b.box(w - .7, .4, d - .7, 0, 3.4, 0, snow ? 0xe6ecf0 : S.flat);
      b.box(w - 1.4, 1.6, .1, 0, 1.2, hd + .02, 'g'); b.box(w - 1, .12, 1.3, 0, 2.4, hd + .6, [0xc8452e, 0x2f6f9f, 0x3f8f4f][v % 3], { rx: .18 }); b.box(w * .5, .6, .12, 0, 3.3, hd + .05, S.trim);
      b.box(1, .8, .8, hw * .5, 4, -hd * .4, 0x8c9399, { metal: .5 });
      break;
    }
    case 'apt': {
      const fl = 4 + (v % 2), H = fl * 1.5 + .6;
      b.box(w - 1, H, d - 1, 0, H / 2, 0, W); b.box(w - .7, .35, d - .7, 0, H + .15, 0, snow ? 0xe6ecf0 : S.flat);
      win(b, w - 1.6, d, 1.2, 4, fl, hd + .02, true); win(b, w - 1.6, d, 1.2, 4, fl, -hd - .02, true);
      for (let j = 0; j < fl; j++) for (const s of [-1, 1]) for (let i = 0; i < 4; i++) b.box(.08, .7, .9, s * (hw + .02), 1.2 + j * 1.5, (i - 1.5) * (d - 2) / 4, 'g');
      for (let j = 1; j < fl; j++) b.box(w - 1.4, .1, .5, 0, j * 1.5 + .45, hd + .25, S.trim);
      b.box(1.2, 1.9, .12, 0, .95, hd + .03, 0x3a3a3a); b.cyl(.6, 1.2, hw * .5, H + .9, -hd * .5, 0x8c9399, { seg: 8, metal: .5 }); b.box(1.6, .8, 1.2, -hw * .4, H + .7, hd * .3, 0x9aa0a0, { metal: .4 });
      break;
    }
    case 'warehouse': {
      b.box(w - 1, 4, d - 1, 0, 2, 0, flat ? W : 0xa8adb0, { metal: flat ? 0 : .5, rough: .55 });
      b.part('body'); b.ext([[-(w - 1) / 2 - .2, 0], [-(w - 1) / 4, 1.1], [0, 1.5], [(w - 1) / 4, 1.1], [(w - 1) / 2 + .2, 0]], d - .6, 0, 4, 0, snow ? 0xe6ecf0 : flat ? S.flat : R, { ry: HP, bevel: .04, metal: .4, rough: .5 });
      for (const s of [-1, 1]) b.box(2.6, 3, .12, s * (w / 4 - .3), 1.5, hd + .03, 0x4a5258, { metal: .6 });
      for (let i = 0; i < 4; i++) b.box(.1, 4, .2, hw + .02, 2, (i - 1.5) * (d - 2) / 4, 0x7a8086, { metal: .6 });
      b.box(1.3, 1.3, 1.3, -hw + .2, .65, hd + 1, 0x8f7038); b.box(1.1, 1.1, 1.1, -hw + 1.6, .55, hd + 1.1, 0x6a7a4a);
      break;
    }
    case 'tower': {
      if (style === 'adobe') { b.cyl(1.1, 9, 0, 4.5, 0, W, { rt: .8, seg: 8 }); b.cyl(1.3, .3, 0, 7.6, 0, S.trim, { seg: 8 }); b.sph(.9, 0, 9, 0, 0x4f8f8a, { half: 1, seg: 8, metal: .5 }); b.cyl(.04, 1.2, 0, 10.2, 0, 'm', { seg: 4 }); }
      else if (style === 'resort') { b.cyl(1.2, 8, 0, 4, 0, 0xf2efe6, { rt: .7, seg: 10 }); b.cyl(1.25, 1.2, 0, 2.4, 0, 0xc8452e, { rt: .93, seg: 10 }); b.cyl(1.1, .25, 0, 8.1, 0, 0x3a3a3a, { seg: 10 }); b.cyl(.7, 1.1, 0, 8.8, 0, [0xfff2c0, 0, 0, 0, .8, .3], { seg: 8 }); b.cyl(.9, .6, 0, 9.6, 0, 0xc8452e, { rt: .1, seg: 8 }); }
      else { for (const [x, z] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) b.cyl(.1, 6.5, x, 3.25, z, 0x6a7076, { seg: 5, metal: .6 }); b.cyl(1.7, 2.4, 0, 7.4, 0, snow ? 0xc8d0d6 : 0x9aa7ae, { seg: 12, metal: .5, rough: .5 }); b.cyl(1.75, .7, 0, 8.9, 0, snow ? 0xe6ecf0 : 0x8a979e, { rt: .2, seg: 12, metal: .5 }); b.cyl(.12, 6, 0, 3, 0, 0x6a7076, { seg: 5 }); b.box(2.2, .08, .08, 0, 3.4, 1, 0x6a7076); b.box(2.2, .08, .08, 0, 3.4, -1, 0x6a7076); }
      break;
    }
    case 'station': {
      b.box(w * .45, 3, d - 2, -w * .22, 1.5, 0, W); b.box(w * .47, .4, d - 1.7, -w * .22, 3.2, 0, snow ? 0xe6ecf0 : S.flat); b.box(.1, 1.6, d - 3.4, -w * .22 + w * .225 + .03, 1.3, 0, 'g');
      b.box(w * .42, .4, d - 1.4, w * .24, 4, 0, snow ? 0xe6ecf0 : [0xc8452e, 0x2f6f9f, 0xe8b21e][v % 3]); b.box(w * .42, .12, d - 1.4, w * .24, 3.76, 0, 0xf0f0f0);
      for (const s of [-1, 1]) { b.cyl(.14, 3.8, w * .24, 1.9, s * (d / 2 - 2), 0xdadada, { seg: 6 }); b.box(.5, 1.3, .8, w * .24, .65, s * 1.4, 0xd9d9d9); b.box(.52, .4, .5, w * .24, 1.0, s * 1.4, 0x2a2a2a); }
      b.box(w * .46, .1, d - 1, w * .24, .05, 0, 0x8a8a88);
      break;
    }
    case 'silo': {
      if (style === 'adobe') { b.box(3, 2.4, 3, 0, 1.2, 0, W); b.sph(1.6, 0, 2.3, 0, snow ? 0xe6ecf0 : S.trim, { half: 1, seg: 9 }); b.box(.8, 1.5, .1, 0, .75, 1.52, 0x5a4030); }
      else if (style === 'resort') { for (const [x, z] of [[-1.2, -1.2], [1.2, -1.2], [-1.2, 1.2], [1.2, 1.2]]) b.cyl(.09, 2.4, x, 1.2, z, 0x7a5a3a, { seg: 5 }); b.cyl(2.5, 1.6, 0, 3.1, 0, 0xb89a5a, { rt: .08, seg: 9 }); b.box(2.2, .16, 2.2, 0, .5, 0, 0x8a6a40); }
      else { for (const s of [-1, 1]) { b.cyl(.95, 5.2, s * .95, 2.6, 0, 0xb4bcc2, { seg: 10, metal: .6, rough: .45 }); b.cyl(.97, .7, s * .95, 5.5, 0, snow ? 0xe6ecf0 : 0x9aa4aa, { rt: .12, seg: 10, metal: .6 }); } b.box(.3, 6, .3, 0, 3, .9, 0x6a7076); b.box(2.2, .1, .5, 0, 6, .5, 0x6a7076); }
      break;
    }
    default: {
      const r = mkRng(v * 91 + 3), col = 0x8a8478;
      b.box(w - 1, .3, d - 1, 0, .15, 0, 0x6a655c);
      for (let i = 0; i < 6; i++) { const side = i % 4, L = side < 2 ? w - 1.4 : d - 1.4, h = r.range(1, 4.2), len = r.range(.3, .7) * L, off = r.range(-.5, .5) * (L - len); if (side < 2) b.box(len, h, .4, off, h / 2, (side ? 1 : -1) * hd, col); else b.box(.4, h, len, (side === 2 ? 1 : -1) * hw, h / 2, off, col); }
      for (let i = 0; i < 7; i++) b.box(r.range(.5, 1.4), r.range(.3, .8), r.range(.5, 1.4), r.range(-hw, hw), .4, r.range(-hd, hd), i & 1 ? 0x7a756a : 0x5f5a52, { ry: r() * 3 });
      b.box(.12, 2.6, .12, hw * .3, 1.3, hd * .2, 0x3a3a3a, { rz: .5, metal: .6 });
    }
  }
}
export function civModel(style, type, w, d, seed, snow) {
  const v = seed % 4, k = [style, type, v, snow].join(); let m = cache.get(k); if (m) return m;
  const b = new MB(0x3a3a3a, 2.2); civ(b, style, type, w, d, v, snow); m = b.build(); m.meta.h = 5; cache.set(k, m); return m;
}

/* supply pile: four stages that disappear as it is hauled away */
export function pileModel() {
  let m = cache.get('pile'); if (m) return m;
  const b = new MB(0x3a3a3a, 1.6), r = mkRng(5), C = [0x8f7038, 0x6a7a4a, 0xa0803e, 0x59663e];
  const cont = (x, y, z, col, ry) => { b.box(1.3, 1.3, 3, x, y + .65, z, col, { ry, metal: .5, rough: .5 }); for (let i = 0; i < 5; i++) b.box(1.34, 1.2, .05, x + Math.sin(ry) * (i - 2) * .6, y + .65, z + Math.cos(ry) * (i - 2) * .6, 'd', { ry }); };
  for (let s = 0; s < 4; s++) {
    b.part('s' + s);
    if (s === 0) { b.box(6.4, .12, 6.4, 0, .06, 0, 0x6f6a5c, { rough: 1 }); for (let i = 0; i < 4; i++) b.box(1.2, .14, 1.2, -2 + i * 1.3, .2, 2.2, 0x9a7a48); cont(-1.6, .1, -1.2, 0x2f5f8a, 0); }
    if (s === 1) { cont(.2, .1, -1.4, 0x8a3a2a, 0); for (let i = 0; i < 4; i++) b.box(1, 1, 1, -2 + i * 1.3, .76, 2.2, C[i % 4]); }
    if (s === 2) { cont(2, .1, -1, 0x4d5a44, 0); cont(-.7, 1.42, -1.3, 0xc8a23a, 0); for (let i = 0; i < 3; i++) b.box(.9, .9, .9, -1.6 + i * 1.3 + r.range(-.1, .1), 1.72, 2.2, C[(i + 1) % 4], { ry: r.range(-.2, .2) }); }
    if (s === 3) { for (let i = 0; i < 5; i++) b.cyl(.34, 1, 2.2 - (i % 3) * .72, .6 + (i > 2 ? 1 : 0), 1 + Math.floor(i / 3) * .1 + (i % 2) * .7, i & 1 ? 0x2f5f8a : 0x8a3a2a, { seg: 8, metal: .5 }); b.box(1.6, 1.2, 1.2, -2.2, .7, .6, 0x7c8a5a); b.box(1.7, .1, 1.3, -2.2, 1.34, .6, 0x4a5340); }
  }
  m = b.build(); cache.set('pile', m); return m;
}
