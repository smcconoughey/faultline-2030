import { surf } from '../kit.js';
import { HP, PI } from '../util.js';
import { S2, bx, rod } from '../units/east_kit.js';
import { glyph } from './jiuquan.js';

/* Real cranes in metres, standing on their rails at y = 0.
   yardCrane: automated rail gantry of Yangshan phase IV, rails along z, 31 m between them, stacks one over six.
   goliath: the 1,600 t shipbuilding gantry of Hudong-Zhonghua at Changxing, 172 m between rails, 86 m lift, rails along z.
   kirovets: 16/20/32 t portal slewing crane from the maker's own side view and table (30 m reach, 10.5 m track), boom along +z */
const RED = [0xcf2b22, 0, 0, .12, 0, .45], WHT = [0xe9e8e2, 0, 0, .05, 0, .5], YEL = [0xe2a51e, 0, 0, .15, 0, .5], DRUM = [0x202326, 0, 0, .3, 0, .6], WHL = [0x2a2d30, 0, 0, .3, 0, .7], INK = [0x1c2434, 0, 0, 0, 0, .6], CAGE = [0x9aa0a4, 0, 0, .5, 0, .4], SHEET = [0xd9dbd8, 0, 0, .1, 0, .55];
export const BOXC = [0x7a2f2b, 0x7a2f2b, 0xb08a3c, 0x7a2f2b, 0xc04a8c, 0xd8d8d2, 0x8c3a30, 0x2e5f97, 0xb08a3c, 0xc8642a, 0x7a2f2b, 0x3f8a58]; surf(BOXC, 'corrugated');
const box = (b, w, h, d, x, y, z, c, o) => b.box(w, h, d, x, y, z, c, { bevel: 0, ...o });
const DIG = { 0: 'abcdef', 1: 'bc', 2: 'abged', 4: 'fgbc', 6: 'afgedc', 7: 'abc', t: 'fegd' }, SEG = { a: [0, 0, 1, 0], b: [1, 0, 1, .5], c: [1, .5, 1, 1], d: [0, 1, 1, 1], e: [0, .5, 0, 1], f: [0, 0, 0, .5], g: [0, .5, 1, .5] };
const digits = (b, str, h, x, y, z, c) => [...str].forEach((ch, i) => glyph(b, [...DIG[ch]].map(s => SEG[s].map((v, k) => k % 2 ? v : .22 + v * .56)), h, x + (i - (str.length - 1) / 2) * h * .82, y, z, c, .16));

/* 40 ft box lying along z, its floor at y */
export function box40(b, x, y, z, c, doors = 1) {
  box(b, 2.44, 2.68, 12.19, x, y + 1.36, z, c); if (doors) S2(s => box(b, .12, 2.3, .1, x + s * .42, y + 1.36, z + 6.12, WHT));
}
export function yardCrane(b, tx = 3, hook = 9) {
  const X = 15.5, H = 21.8, top = .42;
  S2(s => {
    /* side frame: tapered legs leaning in a little, white above, sill beam on four bogies */
    S2(q => { const at = t => q * (8.5 - .8 * t), leg = (t0, t1, c) => b.loft([t0, t1].map(t => { const w = .75 + .6 * t, d = .9; return { at: 2 + (H - 2) * t, pts: [[s * X - w, at(t) - d], [s * X + w, at(t) - d], [s * X + w, at(t) + d], [s * X - w, at(t) + d]] }; }), 0, 0, 0, c, { axis: 'y', crease: .3 });
      leg(0, 1 - top, RED); leg(1 - top, 1, WHT); for (const k of [-1.6, 1.6]) { bx(b, 1, .8, 2.7, s * X, .95, q * 8.2 + k, RED, .12); for (const w of [-.75, .75]) b.cyl(.36, .5, s * X, .36, q * 8.2 + k + w, WHL, { rz: HP, seg: 10 }); } });
    bx(b, 1.4, 1.5, 17.6, s * X, 2.2, 0, RED, .08); box(b, 1.1, 1.3, 14.4, s * 16.4, H + 1.2, 0, RED);
  });
  /* electrical houses and cable reel on the left sill */
  S2(q => { box(b, 2.5, 2.6, 5.4, -X - .1, 4.35, q * 2.95 - .6, WHT); box(b, .08, 1.9, .9, -X - 1.38, 4.1, q * 2.95 - 1.6, CAGE); }); b.cyl(2.1, .5, -X - 1.7, 4.3, 7.9, YEL, { rz: HP, seg: 18 }); b.cyl(1.5, .62, -X - 1.7, 4.3, 7.9, DRUM, { rz: HP, seg: 14 }); box(b, .9, .5, .5, -X - 1, 4.3, 7.9, RED);
  /* twin girders, walkways with yellow rails, name boards */
  S2(q => { bx(b, 34, 2, 1.3, 0, H + 1, q * 7.7, RED, .08); box(b, 34, .1, 1, 0, H + 2, q * 8.8, CAGE); for (const y of [2.6, 3.1]) rod(b, [-17, H + y, q * 9.3], [17, H + y, q * 9.3], .09, .09, YEL); for (let i = 0; i <= 12; i++) rod(b, [-17 + i * 34 / 12, H + 2, q * 9.3], [-17 + i * 34 / 12, H + 3.1, q * 9.3], .09, .09, YEL); box(b, 33, .16, .2, 0, H + 2.06, q * 7.5, WHL);
    b.at(0, H + 1, q * 8.38, q > 0 ? 0 : PI, () => { box(b, 6.4, 1.3, .06, -10, 0, 0, WHT); b.cyl(.5, .08, -12.1, 0, .02, [0x1f4f8f, 0, 0, 0, 0, .5], { rx: HP, seg: 12, sx: 1.7 }); for (let i = 0; i < 4; i++) box(b, .62, .7, .09, -10.2 + i * 1, 0, .02, INK); box(b, 2.8, 1.2, .06, -.8, 0, 0, WHT); digits(b, '742', .8, -.8, 0, .03, INK); box(b, 2.4, 1.2, .06, 6.2, 0, 0, WHT); digits(b, '40t', .8, 6.2, 0, .03, INK); box(b, 2, 1, .06, 12.4, 0, 0, WHT); }); });
  /* trolley across both girders: drum, motors, cabinet, rails round it */
  b.at(tx, H + 2.1, 0, 0, () => {
    S2(q => { bx(b, 7.4, .8, 1.4, 0, .75, q * 7.5, RED, .1); for (const k of [-2.7, 2.7]) b.cyl(.38, .5, k, .38, q * 7.5, WHL, { rx: HP, seg: 10 }); }); S2(s => bx(b, 1, .8, 15, s * 2.9, .85, 0, RED, .1)); box(b, 6.4, .16, 9, 0, 1.3, 0, CAGE);
    b.cyl(1.15, 6.4, -.3, 2.5, 0, DRUM, { rx: HP, seg: 16 }); S2(q => b.cyl(1.35, .3, -.3, 2.5, q * 3.2, YEL, { rx: HP, seg: 16 })); bx(b, 2, 1.8, 2.4, 2, 2.3, -2.6, RED, .15); bx(b, 1.8, 1.5, 2, 2, 2.1, 1.6, RED, .15); box(b, 2.2, 2.7, 1.8, -1.6, 2.7, -5.6, WHT);
    for (const y of [2, 2.6]) { S2(s => rod(b, [s * 3.5, y, -7.6], [s * 3.5, y, 7.6], .09, .09, YEL)); S2(q => rod(b, [-3.5, y, q * 7.6], [3.5, y, q * 7.6], .09, .09, YEL)); } S2(s => { for (const z of [-7.6, -3.8, 0, 3.8, 7.6]) rod(b, [s * 3.5, 1.2, z], [s * 3.5, 2.6, z], .09, .09, YEL); });
  });
  /* headblock and spreader on eight ropes with a box locked on */
  b.at(tx, hook, 0, 0, () => { bx(b, 2, .8, 4.4, 0, 4.3, 0, YEL, .1); bx(b, 1.5, .5, 11.9, 0, 3.2, 0, YEL, .08); S2(q => bx(b, 2.44, .5, .5, 0, 3, q * 5.85, YEL, .06)); box(b, 1, .7, 1.8, 0, 3.7, 0, WHL); for (const x of [-.9, .9]) for (const z of [-1.9, 1.9]) rod(b, [x, 4.7, z], [x * 1.8, H + 2.6 - hook, z * 1.5], .1, .1, 'k'); box40(b, 0, 0, 0, BOXC[2]); });
}

const HU = [[.08, .12, .2, .24], [.04, .4, .16, .5], [.06, .9, .24, .6], [.6, .05, .66, .18], [.42, .25, .92, .25], [.42, .5, .92, .5], [.92, .25, .92, .5], [.42, .25, .34, .95]], DONG = [[.15, .2, .85, .2], [.45, .05, .25, .5], [.25, .5, .85, .5], [.55, .35, .55, .92], [.55, .92, .42, .86], [.32, .64, .15, .85], [.72, .64, .9, .82]];
const HUA = [[.3, .05, .08, .35], [.2, .25, .2, .5], [.85, .1, .5, .32], [.5, .05, .5, .42], [.5, .42, .9, .42], [.9, .42, .9, .32], [.05, .66, .95, .66], [.5, .5, .5, .97]], SRED = [0xd8322b, 0, 0, .1, 0, .5], SRED2 = [0xa92620, 0, 0, .1, 0, .55];
export function goliath(b, hooks = [-50, 6, 58]) {
  const X = 86, H = 89, D = 13.6, Z = 22, hang = (x, y, z, L) => { for (const k of [-1.4, 1.4]) rod(b, [x + k, y, z], [x + k, y - L, z], .5, .5, 'k'); bx(b, 4.4, 3.4, 1.8, x, y - L - 1.2, z, YEL, .3); b.torus(1.4, .5, x, y - L - 4.2, z, WHL, { seg: 8 }); };
  /* one deep box girder, wider at the top, with the lower trolley's ledge along each side */
  b.loft([-92, 92].map(at => ({ at, pts: [[4.6, 0], [5.8, D], [-5.8, D], [-4.6, 0]] })), 0, H, 0, SRED, { axis: 'x', crease: .2 }); S2(s => { box(b, 180, .9, 1.4, 0, H + 3.6, s * 5.2, SRED2); box(b, 180, .4, .3, 0, H + D + 1.4, s * 5.5, SRED2); box(b, 178, .5, .9, 0, H + D + .2, s * 3.8, WHL); for (let i = 0; i < 10; i++) box(b, .35, 1.4, .3, -90 + i * 20, H + D + .7, s * 5.5, SRED2); });
  S2(s => b.at(0, H + 7.6, s * 5.35, s > 0 ? 0 : PI, () => { [HU, DONG, 'zhong', HUA].forEach((g, i) => glyph(b, g, 7.4, -8 + i * 14, 0, .22, WHT, .15)); digits(b, '1600t', 6.2, -36 + 5, 0, .22, WHT); }));
  /* rigid leg: two broad tapered boxes; hinged leg: two tubes from one head; sills, bogies */
  S2(q => { const leg = (x0, w0, w1, d0, d1) => b.loft([[4, w0, d0, q * Z], [H + .5, w1, d1, q * 3.4]].map(([at, w, d, z]) => ({ at, pts: [[x0 - w, z - d], [x0 + w, z - d], [x0 + w, z + d], [x0 - w, z + d]] })), 0, 0, 0, SRED, { axis: 'y', crease: .3 });
    leg(-X + 1, 3.9, 6.6, 2.4, 2.8); { const dy = H - 7, dz = -(Z - 2.2), L = Math.hypot(dy, dz); b.cyl(2.3, L, X, 4 + dy / 2, q * (Z + 2.2) / 2, SRED, { seg: 12, rx: q * Math.atan2(dz, dy) }); }
    for (const s of [-1, 1]) { bx(b, 6, 4.4, 15, s * X, 4.4, q * Z, SRED, .5); for (let i = 0; i < 5; i++) b.cyl(1.2, 3.4, s * X, 1.2, q * Z - 6 + i * 3, WHL, { rz: HP, seg: 8 }); } });
  b.lathe([[4.6, H - 4], [5.4, H - 1.6], [5.4, H], [.01, H]], X, 0, 0, SRED, { axis: 'y', seg: 14, crease: .4 }); box(b, 11, 6, 9.6, -X + 1, H - 3, 0, SRED); for (const s of [-1, 1]) box(b, 2.8, 3.2, Z * 2 - 12, s * X, 6.4, 0, SRED);
  /* two upper trolleys, their hooks either side of the girder, and the lower one hung under it */
  for (const x of [hooks[0], hooks[2]]) b.at(x, H + D, 0, 0, () => { S2(s => box(b, 9, 2, 1.6, 0, 1.4, s * 3.8, SRED2)); b.loft([[2.4, 6, 6.2], [4.4, 8.6, 8], [9.4, 8.6, 8]].map(([at, w, d]) => ({ at, pts: [[-w, -d], [w, -d], [w, d], [-w, d]] })), 0, 0, 0, SRED, { axis: 'y', crease: .25 }); box(b, 13, 1.2, 11, 0, 9.9, 0, SRED2); S2(s => hang(s * 2.6, 0, s * 7.2, 40)); });
  b.at(hooks[1], H, 0, 0, () => { bx(b, 14, 5, 10, 0, -3.4, 0, SRED, .5); S2(s => box(b, 11, 6.4, .9, 0, .6, s * 5.7, SRED2)); hang(0, -5, 0, 34); });
  /* service cranes on the ends */
  S2(s => b.at(s * 84, H + D, 0, s > 0 ? PI + .15 : .1, () => { b.cyl(1.3, 11, 0, 5.5, 0, SRED, { seg: 10 }); bx(b, 5.4, 4.4, 3.4, -2.6, 12.6, 0, SRED, .4); b.loft([{ at: 0, pts: [[-1, -1.1], [1, -1.1], [1, 1.1], [-1, 1.1]] }, { at: 23, pts: [[-.6, .2], [.6, .2], [.6, 1.1], [-.6, 1.1]] }], 0, 12.4, 0, SRED, { axis: 'x', crease: .2 }); }));
}

/* c: portal, u: turning part and boom. The boom stands as in the maker's drawing, 18 m out */
export function kirovets(b, { c = YEL, u = YEL, wall = SHEET, slew = 0, stripe = 1, drop = 17 } = {}) {
  /* portal: ring on four cranked box legs, 10.5 m track, ties and bogies */
  b.lathe([[2.75, 7.1], [2.75, 8.1], [2.3, 8.1], [2.3, 7.1]], 0, 0, 0, c, { axis: 'y', seg: 20, crease: .3 });
  for (const sx of [-1, 1]) for (const sz of [-1, 1]) {
    const L = (y, r, w, h) => ({ y, r, w, h }), d = Math.SQRT1_2, K = [L(7.7, 1.9, 1.5, 1.5), L(5, 6.7, 1.15, 1.7)], p = (r, y) => [sx * d * r, y, sz * d * r];
    rod(b, p(1.7, 7.5), p(7.1, 4.8), 1.15, 1.45, c); rod(b, p(6.95, 5.4), p(7.3, 1.2), 1.05, 1.05, c); b.at(sx * 5.2, 0, sz * 5.2, 0, () => { bx(b, 1, .8, 3.4, 0, 1.15, 0, c, .12); for (const k of [-1.1, 0, 1.1]) b.cyl(.42, .4, 0, .42, k, WHL, { rz: HP, seg: 8 }); });
  }
  for (let k = 0; k < 4; k++) b.at(0, 0, 0, k * HP, () => { rod(b, [-4.8, 4.7, 4.8], [4.8, 4.7, 4.8], .3, .34, c); if (k % 2) rod(b, [-5, 1.7, 5.15], [5, 1.7, 5.15], .5, .6, c); });
  rod(b, [2.8, 7.9, 3.2], [4.9, 1.8, 3.6], .7, .16, WHL); b.lathe([[2.7, 8.1], [4, 8.1], [4, 8.22], [2.7, 8.22]], 0, 0, 0, WHL, { axis: 'y', seg: 20, crease: .3 }); b.torus(3.95, .06, 0, 9.2, 0, CAGE, { seg: 16, rx: HP }); for (let i = 0; i < 8; i++) b.at(0, 0, 0, i * PI / 4, () => box(b, .1, 1, .1, 0, 8.7, 3.95, CAGE));
  b.at(0, 0, 0, slew, () => {
    b.cyl(2.55, 1.9, 0, 9.1, 0, u, { seg: 22 });
    /* machine house: straight front between the frame posts, wide angular back, counterweight box under the tail */
    b.loft([[10, 1], [14.5, 1]].map(([y, k]) => ({ at: y, pts: [[-2.1, 2.6], [2.1, 2.6], [2.2, .6], [3.2, -1], [3.2, -4.6], [1.9, -6.3], [-1.9, -6.3], [-3.2, -4.6], [-3.2, -1], [-2.2, .6]].map(p => [p[0] * k, p[1] * k]) })), 0, 0, 0, wall, { axis: 'y', crease: .3 });
    for (const [y, h] of [[10.2, .7], [14.4, .5]]) b.loft([y - h / 2, y + h / 2].map(at => ({ at, pts: [[-2.2, 2.7], [2.2, 2.7], [2.3, .6], [3.3, -1], [3.3, -4.65], [1.95, -6.4], [-1.95, -6.4], [-3.3, -4.65], [-3.3, -1], [-2.3, .6]] })), 0, 0, 0, u, { axis: 'y', crease: .3 }); bx(b, 3.6, 1.7, 1.6, 0, 9.4, -5.4, u, .2); S2(s => { box(b, .3, 3.8, .5, s * 2.15, 12.3, 1.9, u); box(b, .1, 1.1, 1.5, s * 3.24, 12.9, -2.8, 'g'); });
    for (const y of [15.1, 15.55]) { S2(s => rod(b, [s * 3.2, y, -4.6], [s * 3.2, y, -1], .08, .08, CAGE)); rod(b, [-1.9, y, -6.3], [1.9, y, -6.3], .08, .08, CAGE); S2(s => rod(b, [s * 3.2, y, -4.6], [s * 1.9, y, -6.3], .08, .08, CAGE)); }
    /* cab under the boom foot */
    bx(b, 2.1, 2.5, 2, 0, 11.7, 3.6, WHT, .25); box(b, 1.8, 1.3, .1, 0, 11.9, 4.6, 'g'); S2(s => box(b, .1, 1.3, 1.5, s * 1.06, 11.9, 3.7, 'g'));
    /* A-frame, luffing rack and the balance arm with its weight */
    S2(s => { rod(b, [s * 1.9, 14.5, 2.4], [s * 1.5, 17, -.6], .7, .7, u); rod(b, [s * 1.5, 16.8, -.3], [s * 1.3, 18.5, -2.3], .7, .7, u); rod(b, [s * 1.9, 14.5, -2], [s * 1.3, 18.5, -2.3], .65, .65, u); rod(b, [s * .9, 21.2, -1.4], [s * 1, 18.4, -2.7], .55, .8, u); rod(b, [s * 1, 18.6, -2.4], [s * 1, 17.4, -4.8], .5, .8, u); rod(b, [s * .8, 21.1, -1.4], [s * .8, 20.1, 5.2], .28, .28, WHL); }); rod(b, [-1.6, 18.5, -2.3], [1.6, 18.5, -2.3], .5, .5, u); rod(b, [0, 18.7, -1], [0, 19.4, 5.6], .5, .5, WHL); box(b, 2.6, .2, 2.2, 0, 17, -.8, WHL);
    b.at(0, 17.3, -5.4, [-.5, 0, 0], () => { bx(b, 3.4, 2, 2.1, 0, 0, 0, u, .15); if (stripe) for (let i = 0; i < 4; i++) box(b, .4, 2.02, 2.12, -1.25 + i * .84, 0, 0, WHL); });
    /* boom: forked foot, deepest a third of the way up */
    const O = [14.5, 2.6], T = [34.8, 15.9], ln = Math.hypot(T[0] - O[0], T[1] - O[1]), ang = Math.atan2(T[0] - O[0], T[1] - O[1]);
    b.at(0, O[0], O[1], [HP - ang, 0, 0], () => { const sec = (at, w, z0, z1) => ({ at, pts: [[-w, z0], [w, z0], [w, z1], [-w, z1]] });
      S2(s => rod(b, [s * 1.75, 0, 0], [s * .62, 7.2, .1], .75, 1.15, u)); b.cyl(.45, 4.2, 0, 0, 0, WHL, { rz: HP, seg: 10 }); b.loft([sec(5.6, .95, -.95, 1), sec(8, .85, -1.1, 1.05), sec(15, .72, -.8, .85), sec(ln, .55, -.45, .5)], 0, 0, 0, u, { axis: 'y', crease: .3 });
      for (const y of [1.6, 2.05]) S2(s => rod(b, [s * .8, 8, -y * .5 - .75], [s * .55, ln - 1, -y * .5 - .25], .07, .07, CAGE)); for (const t of [11, 17.5]) b.at(0, t, 1, [ang - HP, 0, 0], () => { box(b, 3, .12, 1.8, 0, 0, .5, WHL); for (const s of [-1, 1]) rod(b, [s * 1.45, 1, -.4], [s * 1.45, 1, 1.4], .07, .07, CAGE); rod(b, [-1.45, 1, 1.4], [1.45, 1, 1.4], .07, .07, CAGE); for (const s of [-1, 1]) rod(b, [s * 1.45, 0, 1.4], [s * 1.45, 1, 1.4], .07, .07, CAGE); }); });
    /* rocking jib and its back stay */
    const J = [[37.2, 14.9, .5, .45], [36.1, 16.5, .55, .85], [33.6, 17.1, .5, .7], [28.7, 18.4, .4, .3]]; for (let i = 0; i < 3; i++) { const [y0, z0, w0, h0] = J[i], [y1, z1, w1, h1] = J[i + 1], L = Math.hypot(y1 - y0, z1 - z0), a = Math.atan2(y0 - y1, z1 - z0); b.at(0, y0, z0, [a, 0, 0], () => { b.loft([{ at: -.15, pts: [[-w0, -h0], [w0, -h0], [w0, h0], [-w0, h0]] }, { at: L + .15, pts: [[-w1, -h1], [w1, -h1], [w1, h1], [-w1, h1]] }], 0, 0, 0, u, { crease: .3 }); if (stripe && i) for (let k = 0; k < (i + 1); k++) { const t = (k + .5) / (i + 1), w = w0 + (w1 - w0) * t, h = h0 + (h1 - h0) * t; box(b, w * 2 + .06, h * 2 + .08, .55, 0, 0, L * t, WHL); } }); }
    b.cyl(.6, 1.2, 0, T[0], T[1], WHL, { rz: HP, seg: 12 }); b.cyl(.7, .8, 0, 28.5, 18.4, WHL, { rz: HP, seg: 12 }); S2(s => rod(b, [s * .35, 37.2, 14.9], [s * .9, 18.6, -2.2], .16, .16, WHL));
    S2(s => rod(b, [s * .3, 28.2, 18.7], [s * .3, 28.2 - drop, 18.7], .1, .1, 'k')); bx(b, .9, 1.3, .6, 0, 27.7 - drop, 18.7, YEL, .12); b.torus(.42, .12, 0, 26.7 - drop, 18.7, WHL, { seg: 8 });
  });
}

/* the landside end of a container block: stacks, crane over the truck lanes, gate office. 48 m square, open at +z */
const CONC = [0xa9a79c, 0, 0, 0, 0, .9], BED = [0x56544e, 0, 0, 0, 0, .95], PAINT = [0xe6e4da, 0, 0, 0, 0, .7], NAVY = [0x23426e, 0, 0, .1, 0, .45], FENCE = [0x3f7f62, 0, 0, .1, 0, .6], PV = [0x18335e, 0, 0, .7, 0, .2], CABR = [0xb3281f, 0, 0, .15, 0, .4]; surf([CONC, BED], 'concrete');
function wheels(b, x, zs, w = 1.05) { for (const z of zs) S2(s => b.cyl(.5, .5, x + s * w, .52, z, WHL, { rz: HP, seg: 10 })); }
function lorry(b, x, z, load) {
  b.at(x, .1, z, 0, () => { bx(b, 2.4, 2.5, 2.3, 0, 2, 7.2, CABR, .2); box(b, 2.1, .95, .1, 0, 2.5, 8.36, 'g'); S2(s => { box(b, .1, .8, 1.2, s * 1.2, 2.5, 7.5, 'g'); box(b, .4, .25, .1, s * .8, 1.1, 8.38, [0xfff3d0, 0, 0, 0, .6, .3]); rod(b, [s * .5, 1.15, -6.2], [s * .5, 1.15, 6], .22, .3, NAVY); }); for (const q of [-5.6, 0, 4.6]) box(b, 2.4, .2, .4, 0, 1.25, q, NAVY); wheels(b, 0, [7.4, 4.4, 3.2, -3.2, -4.5, -5.8]); if (load) box40(b, 0, 1.4, -.3, load); });
}
function agv(b, x, z, load) {
  b.at(x, .1, z, 0, () => { bx(b, 2.9, .9, 14.8, 0, 1, 0, NAVY, .12); box(b, 2.96, .16, 14.86, 0, .75, 0, YEL); for (const q of [-6.6, -.3, .3, 6.6]) S2(s => box(b, .3, .6, .5, s * 1.35, 1.7, q, YEL)); wheels(b, 0, [-5.2, -3.8, 3.8, 5.2]); if (load) box40(b, 0, 1.55, 0, load); });
}
export function yangshan(b) {
  box(b, 48, .4, 48, 0, -.1, 0, CONC); const cx = -5, F = .14;
  for (const s of [-1, 1]) { const x = cx + s * 15.5; box(b, 2.6, .1, 48, x, .12, 0, BED); box(b, .2, .16, 48, x, .2, 0, WHL); } box(b, 28, .1, 26, cx, .12, -11, BED);
  /* stacks: ten rows two bays deep, stepping down to the lanes */
  const T = [[5, 4, 5, 5, 3, 5, 4, 5, 5, 4], [4, 5, 3, 4, 4, 2, 3, 4, 2, 3]]; T.forEach((hs, j) => hs.forEach((h, i) => { for (let k = 0; k < h; k++) box40(b, cx + (i - 4.5) * 2.8, F + k * 2.72, -17.3 + j * 12.6, j === 0 && k === h - 1 && i > 2 && i < 8 && h > 3 ? 't' : BOXC[(i * 5 + k * 7 + j * 3) % 12], j && 1); }));
  /* lanes between kerbs, bay numbers and keep-clear hatching at the exit */
  for (let i = 0; i <= 5; i++) { const x = cx - 13 + i * 5.2; box(b, .5, .3, 15, x, .2, 10.2, PAINT); bx(b, .4, 1.1, .4, x, .6, 18.2, YEL, .06); } for (let i = 0; i < 5; i++) for (let k = 0; k < 4; k++) box(b, 3.6, .05, .35, cx - 10.4 + i * 5.2, .13, 19.6 + k * 1.1, PAINT, { ry: .5 });
  lorry(b, cx - 10.4, 11.5, BOXC[0]); lorry(b, cx + 5.2, 11.5); agv(b, cx - 5.2, 10.5, BOXC[4]); lorry(b, cx + 10.4, 12.5, BOXC[7]);
  b.at(cx, .22, 10.4, 0, () => yardCrane(b, 5.2, 6.5));
  /* gate office with solar roof, lattice light mast, green fence down both sides */
  const ox = 18.4; bx(b, 8.6, 8, 21, ox, 4.1, -11.5, WHT, .12); box(b, 9, .5, 21.4, ox, 8.3, -11.5, [0xc4c5c0, 0, 0, 0, 0, .7]); box(b, 7.8, .16, 9.6, ox, 8.62, -6.6, 't'); for (let i = 0; i < 4; i++) box(b, 7.4, .12, 1.9, ox, 9.0, -20.2 + i * 2.35, PV, { rx: .2 });
  for (const y of [2.4, 5.8]) { for (let i = 0; i < 7; i++) S2(s => box(b, .1, 1.7, 1.9, ox + s * 4.3, y, -20 + i * 2.8, i % 3 === 1 ? [0xffe2a4, 0, 0, 0, .35, .4] : 'g')); for (let i = -1; i < 2; i++) S2(s => box(b, 1.7, 1.7, .1, ox + i * 2.6, y, -11.5 + s * 10.52, 'g')); } box(b, 2.2, 2.6, .16, ox, 1.5, -.95, WHL); box(b, 3.4, .2, 2, ox, 3.1, .1, RED);
  bx(b, 2.6, 2.9, 3.4, 17, 1.6, 13, WHT, .15); box(b, 2.7, 1.1, 2.4, 17, 2.1, 13.2, 'g'); box(b, 3.2, .3, 4, 17, 3.2, 13, RED); rod(b, [15.6, 1.4, 15.4], [11.9, 1.4, 15.4], .2, .2, WHT); box(b, .5, 1.5, .5, 15.7, .8, 15.4, YEL);
  { const x = 20.6, z = 6, h = 24; for (let k = 0; k < 4; k++) b.at(x, 0, z, k * HP, () => { rod(b, [1, .2, 1], [.45, h, .45], .22, .22, CAGE); for (let i = 0; i < 8; i++) { const w = q => 1 - .55 * q / h, y0 = i * 3, y1 = y0 + 3, f = i % 2 ? 1 : -1; rod(b, [f * w(y0), y0 + .2, w(y0)], [-f * w(y1), y1, w(y1)], .12, .12, CAGE); } }); b.lathe([[.6, h], [1.9, h], [1.9, h + .3], [.6, h + .3]], x, 0, z, CAGE, { axis: 'y', seg: 10 }); for (let i = 0; i < 6; i++) b.at(x, h - .3, z, i * PI / 3, () => box(b, .9, .5, .5, 0, 0, 1.8, [0xf4f8ff, 0, 0, 0, .8, .3])); }
  S2(s => { for (const y of [.6, 1.9]) rod(b, [s * 23.6, y, -23.6], [s * 23.6, y, 23.6], .1, .1, FENCE); for (let i = 0; i <= 12; i++) box(b, .16, 2, .16, s * 23.6, 1.1, -23.6 + i * 47.2 / 12, FENCE); }); for (const y of [.6, 1.9]) rod(b, [-23.6, y, -23.6], [23.6, y, -23.6], .1, .1, FENCE);
}
