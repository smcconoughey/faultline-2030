import { add, sub, unit, at, dirOf, aim, frame, skeleton, body, collar, hand, head, shell, rimAt, cord, pillow, carry, lin, rig, on as piece } from './figure.js';
import { GUN, LAUNCH, pistol, kornet, mortar, bomb, warhead } from './arms.js';
import { spot, belt, strap, bandolier, vest, mags, pouch, patch, radio, pack, armband, kneepad, holster, helmet, cap, scarf, turban, hood, glasses, headset, ghillie } from './gear.js';
import * as X from './soldier_kit.js';
import * as SP from './spec_men.js';
import * as SEAL from './ops_seal.js';
import { uvOf } from '../skins.js';
import { HP } from '../util.js';

/* Every infantry unit: who they are, what they wear and what they carry. The uniform cloth comes from the atlas in skins.js. */
const BK = 0x1b1c1e, RED = 0xc4201a, AID = 0x12803c, WHT = 0xe8e6de;
const TAN = 0x84704e, BRN = 0x54422e, BLK = 0x232220, OLV = 0x4a4f35;

/* ---------------- what each army wears ----------------
   nat: a regular army, with its flag on the shoulder and recognition tape and signal panel in the team colour; Ashfall wears it as a headcloth */
const SCRIM = [0x3a4526, 0x6b6a3c, 0x2a2f1c, 0x4f4428, 0x55632f], CLAY = 0xa08860;
const KIT = {
  ranger: { tex: 'ranger', nat: 'usa', boot: { hex: TAN, sole: 0x5c4c36, lace: 0x5a4a34 }, glove: 0x5f573f, belt: 0x6e6244, hel: ['high', { nvg: 2, rails: 1, box: 1, light: 1 }], eyes: 1, cups: 0x2b2c2a, vest: 1, knee: 1 },
  delta: { tex: 'ranger', tint: 0xb2b698, legs: 0xb2b698, tape: 1, body: SP.fatigues, boot: { hex: 0x84704e, cup: 0x625440, mid: 0x5a4f3c, sole: 0x241f19, lace: 0x4a3e2c }, glove: 0x51452f, lid: SP.lid, marks: SP.bands },
  seal: { tex: 'sas', cloth: ['stormcorps', 'cloth'], trou: ['stormcorps', 'cloth'], tint: 0x979fcc, legs: 0x979fcc, rough: .5, suit: 1, boot: { hex: 0x1a1c1e, sole: 0x0c0d0e, shaft: .135, top: .047, rough: .62 }, glove: 0x2a2d32 },
  tommy: { tex: 'tommy', nat: 'uk', boot: { hex: BRN, sole: 0x2a231c, lace: 0x3a2e20 }, glove: 0x2e2e26, belt: 0x3c402b, hel: ['mk7', { nvg: 1 }], net: SCRIM, vest: 1 },
  sas: { tex: 'sas', nat: 'uk', boot: { hex: 0x3a3226, sole: 0x1e1a16, lace: 0x2e2820 }, glove: 0x1f2022, belt: 0x25271f, beret: 0xb09764, ears: 0x23241f, vest: 1, knee: 1 },
  conscript: { tex: 'conscript', nat: 'china', boot: { hex: BLK, sole: 0x141312, lace: 0x111111 }, glove: 0x2e3029, belt: 0x5d6748, hel: ['qgf', {}], vest: 1 },
  hacker: { tex: 'hacker', nat: 'china', boot: { hex: BLK, sole: 0x141312, lace: 0x111111 }, belt: 0x343b30 },
  ratnik: { tex: 'ratnik', nat: 'russia', boot: { hex: BLK, sole: 0x141312, lace: 0x111111 }, glove: 0x2c2e27, belt: 0x343a2b, hel: ['b47', { nvg: 1, goggles: 1 }], vest: 1, knee: 1, heavy: 1 },
  spetsnaz: { tex: 'spetsnaz', nat: 'russia', boot: { hex: BLK, sole: 0x141312 }, glove: 0x1f201e, belt: 0x23251f, hel: ['high', { nvg: 2, rails: 1, box: 1, tile: 0, hex: 0x2c2f28 }], cups: 0x3a3c30, vest: 1, knee: 1 },
  kpa: { tex: 'kpa', nat: 'korea', boot: { hex: 0x26221c, sole: 0x14120f, shaft: .2 }, belt: 0x4e3a22, hel: ['steel', { star: 1, tile: 0, hex: 0x4a4d2c }], tabs: 1, tunic: 1, hem: .14, flare: 1.12 },
  stormcorps: { tex: 'stormcorps', nat: 'korea', boot: { hex: 0x201f1c, sole: 0x14120f }, belt: 0x33342b, hel: ['ach', { nvg: 2, rails: 1 }], glove: 0x1d1d1c, vest: 1, knee: 1 },
  militia: { tex: 'militia', wrap: {}, boot: { hex: 0x4c3a28, sole: 0x241c14, shaft: .05, top: .05 }, belt: 0x3c2c1c, tunic: 1, civ: 1, cloth: ['civ', 'weave'], trou: ['civ', 'weave'], hem: .38, flare: 1.3 },
  engineer: { tex: 'engineer', nat: 'usa', boot: { hex: TAN, sole: 0x5c4c36, lace: 0x5a4a34 }, glove: 0xa8843c, belt: 0x5a5a3e, hel: ['high', { nvg: 1, rails: 1, goggles: 0x9a7a34 }], cups: 0x2b2c2a, vest: 1, knee: 1 },
  worker: { tex: 'worker', boot: { hex: 0x5a4028, sole: 0x201a14, lace: 0x2c2018 }, glove: 0xb89048, belt: 0x3a2a1a },
  saboteur: { tex: 'saboteur', wrap: {}, boot: { hex: 0x211f1d, sole: 0x3a3835, shaft: .05, top: .046 }, glove: 0x18191b, belt: 0 },
};
const S = (kit, o = {}) => ({ kit, ...o });
const SAND = [0xa89468, 0xc2ad80, 0x84724c, 0xd2c19a, 0x6e6040], FERN = [0x3f4b2a, 0x5a6236, 0x2b331e, 0x7a7444, 0x4a3f28];
const UNIT = {
  c_ranger: S('ranger', { gun: 'raider', skin: 0xc08c68, face: 'm2', pack: { w: .3, h: .34, d: .16, side: 0, y: .22, whip: 1 }, radio: 1, holster: 1, head: 'paint' }),
  c_delta: S('delta', { gun: 'd10', skin: 0xc08c68, face: 'm1', load: SP.carrier, deep: .1 }),
  c_seal: S('seal', { gun: 'mk18s', skin: 0x66503f, face: 'paint', load: (b, J, on) => SEAL.slung(b, J, on) }),
  c_javelin: S('ranger', { launch: 'javelin', skin: 0x7a4e34, face: 'm1', pack: { w: .32, h: .4, d: .18, roll: -1 }, holster: 1 }),
  c_engineer: S('engineer', { gun: 'mk18', skin: 0xc69270, face: 'm1', deep: .24, load: (b, J, on) => X.digger(b, J, on, X.hardcase(b, J, on, { panel: 1, strap: 0x6e6244 })), nippers: 1 }),
  c_medic: S('ranger', { medic: 1, skin: 0xd6a884, face: 'f1', fem: 1, side: 0x9c8458 }),
  c_sniper: S('ranger', { gun: 'mk22', aim: 1, skin: 0xb98662, face: 'paint', hel: 0, cups: 0, cape: SAND, vest: 0, eyes: 0 }),
  m_conscript: S('conscript', { gun: 'qbz', skin: 0xd2a57e, face: 'young', pack: { w: .28, h: .3, d: .12, side: 0 } }),
  m_kornet: S('conscript', { launch: 'hj12', skin: 0xc8996f, face: 'm1', pack: { w: .28, h: .36, roll: -1 } }),
  m_hacker: S('hacker', { tablet: 1, skin: 0xd8b08c, face: 'm1', vest: 0, deep: .16 }),
  m_medic: S('conscript', { medic: 1, skin: 0xd6ac88, face: 'f2', fem: 1, side: 0x7c8763 }),
  m_sniper: S('conscript', { gun: 'cs5', aim: 1, skin: 0xcca078, face: 'paint', hel: 0, boonie: 1, cape: [0x5c6645, 0x8b8b68, 0x434d32, 0x6a4c38, 0x707a54], vest: 0 }),
  a_worker: S('worker', { work: 1, skin: 0xa8744c, face: 'm3', load: X.planks, deep: .12 }),
  a_militia: S('militia', { gun: 'akm', skin: 0xa8744c, face: 'beard', rig: 0x5c4228, tint: 0xb59f74, legs: 0x5a4a38, shawl: [0x9a3a34, 0xd8cdb8] }),
  a_rpg: S('militia', { launch: 'rpg', skin: 0x93623e, face: 'm3', rounds: 1, wrap: { long: 1 }, tint: 0x5f7c8c, legs: 0x4c4a44, shawl: 0 }),
  a_mortar: S('militia', { mortar: 1, skin: 0xb07c54, face: 'grey', tint: 0x9c5a34, legs: 0x6a5a40, waist: 0x3f5a58, hem: .24 }),
  a_saboteur: S('saboteur', { sab: 1, skin: 0xb98a64, face: 'm2', load: X.satchels, deep: .2, shawl: [0x6e2a28] }),
  a_sapper: S('saboteur', { sapper: 1, skin: 0x9c6a46, face: 'beard', deep: .2, shawl: [0x7a6846] }),
  a_medic: S('militia', { medic: 1, skin: 0xb98a64, face: 'beard', tint: 0xc9c0a8, legs: 0x6e6a5c, side: 0x7a5a38, shawl: [0x3f6a5c] }),
  a_sniper: S('militia', { gun: 'mosin', aim: 1, skin: 0xa06c48, face: 'beard', wrap: { long: 1 }, tint: 0x8c7650, legs: 0x5e5240, cape: [0x9a7f52, 0xb59a68, 0x7a5f3a, 0x8c4a2c, 0xc0aa7c], rig: 0x5a442c }),
  b_rifle: S('tommy', { gun: 'l85', skin: 0xd8ac8a, face: 'm2', pack: { w: .36, h: .5, d: .24, y: .2, big: 1 }, radio: 1 }),
  b_nlaw: S('tommy', { launch: 'nlaw', skin: 0x6e452e, face: 'm1', pack: { w: .32, h: .4, d: .18, roll: -1 } }),
  b_sapper: S('tommy', { gun: 'l85', skin: 0xcf9f7c, face: 'm3', deep: .24, hel: ['mk7', { goggles: 0x9a8a5c }], load: (b, J, on) => { X.digger(b, J, on, X.hardcase(b, J, on, { panel: 1, strap: 0x3c402b })); X.detector(b, J, on); } }),
  b_medic: S('tommy', { medic: 1, skin: 0xdab292, face: 'f2', fem: 1, side: 0x474c33 }),
  b_sniper: S('tommy', { gun: 'l115', aim: 1, skin: 0xd2a684, face: 'paint', hel: 0, net: 0, cape: FERN, vest: 0 }),
  b_sas: S('sas', { gun: 'c8', skin: 0xcf9f7c, face: 'beard', eyes: 1, holster: 1, radio: 1, shemN: 0xa8966a, pack: { w: .4, h: .58, d: .26, y: .24, big: 1, roll: -1 } }),
  r_motor: S('ratnik', { gun: 'ak12', skin: 0xdab08e, face: 'm1', pack: { w: .28, h: .34, d: .14 } }),
  r_shturm: S('ratnik', { gun: 'ak12gp', skin: 0xd2a684, face: 'bala', hel: ['ach', { tile: 0, hex: 0x4b5345 }], shield: 0x4b5345, pads: 1, grenades: 1, pack: { w: .24, h: .26, d: .12, side: 0 } }),
  r_kornet: S('ratnik', { kornet: 1, skin: 0xd8ac8a, face: 'm2', pack: { w: .24, h: .28, d: .12, side: 0 } }),
  r_spetsnaz: S('spetsnaz', { gun: 'as', skin: 0xd2a684, face: 'bala', holster: 1, radio: 1, gorka: 1, pack: { w: .26, h: .32, d: .13, side: 0 } }),
  r_medic: S('ratnik', { medic: 1, skin: 0xdcb494, face: 'f1', fem: 1, side: 0x474e3c }),
  r_sniper: S('ratnik', { gun: 't5000', aim: 1, skin: 0xd2a684, face: 'bala', hel: 0, cape: [0x5a6440, 0x454c2a, 0x8f9860, 0x2c3020, 0x6e6444], vest: 0, heavy: 0 }),
  k_worker: S('worker', { work: 2, tape: 1, skin: 0xd2a57e, face: 'm1', tint: 0xf4dca0, legs: 0xf0e4c0, load: X.aframe, deep: .3 }),
  k_rifle: S('kpa', { gun: 't88', skin: 0xd2a57e, face: 'young', rig: 0x5c5030, sash: 1 }),
  k_rpg: S('kpa', { launch: 'rpg', dark: 1, skin: 0xc8996f, face: 'm1', rounds: 1, sash: 1 }),
  k_mortar: S('kpa', { mortar: 1, skin: 0xc8996f, face: 'm3', sash: 1, hel: 0, ushanka: 1 }),
  k_storm: S('stormcorps', { gun: 't88h', skin: 0xc8996f, face: 'paint', holster: 1, radio: 1 }),
  k_medic: S('kpa', { medic: 1, skin: 0xd8b08c, face: 'f1', fem: 1, hel: 0, visor: 1, side: 0x4f4326 }),
  k_sniper: S('kpa', { gun: 't78', aim: 1, skin: 0xc8996f, face: 'paint', hel: 0, cape: [0x59603a, 0x727646, 0x3f4628, 0x7d6f45, 0x4c4228] }),
};
const FALL = { ranger: 'c_ranger', delta: 'c_delta', seal: 'c_seal', conscript: 'm_conscript', militia: 'a_militia', worker: 'a_worker', engineer: 'c_engineer', hacker: 'm_hacker', saboteur: 'a_saboteur', tommy: 'b_rifle', sas: 'b_sas', ratnik: 'r_motor', spetsnaz: 'r_spetsnaz', kpa: 'k_rifle', stormcorps: 'k_storm' };

const BARE = { gun: 0, launch: 0, mortar: 0, kornet: 0, sab: 0, sapper: 0, tablet: 0, medic: 0, work: 0, pack: 0, holster: 0, rounds: 0, tools: 0, ghil: 0, radio: 0, knee: 0, load: 0, cape: 0, pads: 0, shield: 0, deep: 0 };
/* ---------------- stances ---------------- */
const RAD = Math.PI / 180, F1 = (x, z, yaw) => ({ p: [x, .088, z], yaw });
const STAND = { hip: [0, .915, 0], yaw: -.32, lean: .06, twist: -.18, bend: .1, feet: { L: F1(.105, .16, .1), R: F1(-.115, -.15, -.6) }, look: { pitch: .06 } };
const KNEEL = { hip: [0, .53, -.05], yaw: -.15, lean: .1, twist: -.05, bend: .12, feet: { L: { p: [.15, .088, .27], yaw: .15 }, R: { p: [-.15, .155, -.42], yaw: -.1, pitch: 1.3, knee: [-.1, -.6, 1] } }, look: { pitch: .1 } };
const CROUCH = { hip: [0, .76, -.06], yaw: -.2, lean: .42, twist: -.1, bend: .22, feet: { L: { p: [.16, .105, .24], yaw: .2, pitch: .12 }, R: { p: [-.15, .135, -.2], yaw: -.45, pitch: .45 } }, look: { pitch: .08 } };

export function infantry(b, o) {
  const u0 = UNIT[o.id] || UNIT[FALL[o.kit]] || UNIT.c_ranger, u = o.crew ? { ...u0, ...BARE, ...o.wear } : u0, K = { ...KIT[u.kit], ...u }, tex = K.tex, T = r => [r === 'web' && K.web || tex, r], fem = K.fem, CL = K.cloth || T('cloth'), real = !o.crew && (K.nat || K.tape);
  /* weapons are drawn a shade over life size to stay visible from the height of the game camera */
  const big = (M, k) => M.scale({ x: k, y: k, z: k });
  /* ---------- pose: the weapon is placed first, then the hands go to it ---------- */
  let q, G = null, H = {}, post;
  const wrist = (p, f, n, back = .078, off = .024) => add(add(p, unit(f), -back), unit(n), -off);
  const hold = (side, M, p, f, n, curl) => { const P = at(M, ...p), Fw = dirOf(M, ...unit(f)), Nw = dirOf(M, ...unit(n)); H[side] = { w: wrist(P, Fw, Nw), f: Fw, n: Nw, curl }; };
  if (o.crew) q = { ...STAND, ...o.crew.q };
  else if (K.gun) {
    q = { ...STAND }; G = K.aim ? big(frame([-.088, 1.388, .25], 0, 0), 1.07) : big(frame([-.105, 1.258, .21], .03, .1), 1.06);
    if (K.aim) { q = { ...STAND, look: { pitch: .06, roll: -.16 }, bend: .06 }; }
    if (K.suit) { q = { ...STAND, ...SEAL.STANCE }; G = big(frame(...SEAL.HOLD), 1.06); }
  } else if (K.launch) { q = { ...STAND, look: { pitch: .02, roll: .1 }, lean: .04, twist: -.05, yaw: -.25 }; G = big(frame([-.195, 1.575, .02], .02, -.03), 1.07); }
  else if (K.mortar) { q = { ...KNEEL, look: { pitch: .0, yaw: -.35 }, yaw: -.35 }; }
  else if (K.kornet) { q = { ...KNEEL, look: { pitch: .16, yaw: -.12 }, bend: .22 }; }
  else if (K.sab || K.sapper) q = { ...CROUCH };
  else if (K.tablet) q = { hip: [0, .925, 0], yaw: 0, lean: .03, bend: .08, feet: { L: F1(.12, .06, .25), R: F1(-.12, -.05, -.3) }, look: { pitch: .42 } };
  else if (K.medic) q = { hip: [0, .912, 0], yaw: .1, lean: .05, twist: -.1, bend: .06, feet: { L: F1(.12, -.1, .4), R: F1(-.12, .14, -.1) }, look: { pitch: .04 } };
  else q = { hip: [0, .925, 0], yaw: .12, lean: .02, twist: -.08, bend: .04, feet: { L: F1(.13, .07, .35), R: F1(-.12, -.05, -.25) }, look: { pitch: .04 } };
  q.fem = fem;

  let gun = null; const parts = [];
  if (o.crew) { for (const n of ['L', 'R']) { const h = o.crew.hands[n], f = unit(h.f), nn = unit(h.n); H[n] = { f, n: nn, curl: h.curl ?? .92, elbow: h.elbow, w: h.w || wrist(h.p, f, nn) }; } }
  else if (K.gun) {
    /* builders report where the support hand goes, so measure on a scratch model first */
    gun = GUN[K.gun](scratch(b)); const s = gun.support; hold('R', G, ...(gun.grip || [[-.004, -.04, -.006], [.2, -.22, 1], [1, 0, -.12], .95])); hold('L', G, [.004, s[1], K.aim ? s[2] - .02 : s[2]], ...(gun.hand || [[-.72, -.1, .72], [-.35, .93, .05], .72]));
    H.R.elbow = K.aim ? [-.6, -.9, -.1] : [-.28, -1, -.35]; H.L.elbow = [.16, -1, .02];
    parts.push(() => { A('R')(); carry(b, G, () => GUN[K.gun](b)); }); b.meta.muzzle = at(G, 0, .05, gun.muzzle);
  } else if (K.launch) {
    const L = LAUNCH[K.launch], r = L(scratch(b), K); hold('R', G, r.hands[0], [.25, .5, .85], [1, 0, -.1], .95); hold('L', G, r.hands[1], [-.35, .55, .75], [-1, .1, .1], .9); H.R.elbow = [-.6, -1, .1]; H.L.elbow = [.5, -1, .2];
    parts.push(() => { A('R')(); carry(b, G, () => L(b, K)); }); b.meta.muzzle = at(G, 0, 0, r.muzzle);
  } else if (K.mortar) {
    const M = frame([-.3, 0, .1], -.06).scale({ x: 1.35, y: 1, z: 1.15 }), m = mortar(scratch(b)), top = m.at(1.2), P = at(M, ...top), ax = dirOf(M, 0, Math.sin(1.2), Math.cos(1.2)), B = aim(P, ax.map(v => -v), [0, 0, 1]);
    parts.push(() => { A('R')(); carry(b, B, () => bomb(b)); b.part('gear'); carry(b, M, () => mortar(b)); carry(b, frame([.36, .045, .08], .5), () => bomb(b)); carry(b, frame([.47, .045, .1], .32), () => bomb(b)); carry(b, frame([.42, .06, -.2], .2), () => { b.box(.24, .12, .42, 0, 0, 0, 0x4c5638, { bevel: .012 }); b.box(.245, .02, .03, 0, .03, .12, BK, { bevel: 0 }); b.box(.245, .02, .03, 0, .03, -.12, BK, { bevel: 0 }); }); });
    H.R = { f: unit([-.1, .55, .8]), n: unit([-1, .1, .1]), curl: .7, elbow: [-.8, -.6, 0] }; H.R.w = wrist(add(P, [.045, .02, -.02]), H.R.f, H.R.n, .07, .01); H.L = { f: unit([.05, -.45, .9]), n: unit([0, -1, -.4]), curl: .35, elbow: [.9, -.4, 0], w: [.14, .64, .2] }; b.meta.muzzle = at(M, ...m.muzzle);
  } else if (K.kornet) {
    const M = frame([-.08, 0, .52], 0), r = kornet(scratch(b)); parts.push(() => { b.part('gear'); carry(b, M, () => kornet(b)); }); for (const [n, s] of [['L', 1], ['R', -1]]) { const g = at(M, s * .055 + .04, .47, -.17), f = unit([-s * .3, .25, 1]), nn = unit([-s, 0, -.2]); H[n] = { w: wrist(g, f, nn), f, n: nn, curl: .9, elbow: [s, -.6, 0] }; } b.meta.muzzle = at(M, ...r.muzzle);
  } else if (K.sab) {
    const P = frame([-.1, 1.02, .52], .05, .05); H.R = { f: dirOf(P, .1, -.1, 1), n: dirOf(P, 1, 0, 0), curl: .92, elbow: [-.6, -1, .2] }; H.R.w = wrist(at(P, 0, -.035, 0), H.R.f, H.R.n); H.L = { f: unit([-.1, -1, .25]), n: unit([-1, 0, .1]), curl: .8, elbow: [.7, -.3, -.5], w: [.3, .74, .06] };
    parts.push(() => { A('R')(); carry(b, P, () => pistol(b)); A('L')(); satchel(b, [.31, .48, .09], 1); }); b.meta.muzzle = at(P, 0, .034, .28);
  } else if (K.sapper) {
    /* entrenching pick across the body, charge on the back */
    const P = aim([-.02, .74, .4], unit([.82, -.38, .3])), h = (t, s, f, n) => ({ f: unit(f), n: unit(n), curl: .95, w: wrist(at(P, 0, 0, t), f, n) }); H.R = { ...h(-.17, 0, [.1, -.5, .8], [.4, -.8, -.4]), elbow: [-.8, -.4, -.3] }; H.L = { ...h(.16, 0, [-.1, -.4, .9], [-.3, .8, .4]), elbow: [.9, -.5, -.2] };
    parts.push(() => { A('R')(); carry(b, P, () => { b.cyl(.0135, .86, 0, 0, .02, 0x8a6238, { rx: HP, seg: 8, rough: .7 }); b.ext([[-.02, 0], [.025, 0], [.02, .2], [.0, .3], [-.016, .2]], .03, 0, 0, .43, [0x4a4c4e, 0, 0, .7, 0, .4], { bevel: 0 }); b.ext([[-.02, 0], [.02, 0], [.014, -.18], [-.014, -.18]], .06, 0, 0, .43, [0x4a4c4e, 0, 0, .7, 0, .4], { bevel: 0 }); }); }); b.meta.muzzle = [.2, .5, .6];
  } else if (K.tablet) {
    const M = frame([0, 1.15, .33], 0, -.85 + HP); for (const [n, s] of [['L', 1], ['R', -1]]) { const g = at(M, s * .15, -.02, .012), f = unit([-s * .25, .35, .9]), nn = unit([-s * .55, .8, -.1]); H[n] = { w: wrist(g, f, nn, .06, .03), f, n: nn, curl: .55, elbow: [s * .7, -1, -.1] }; }
    parts.push(() => { A('R')(); tablet(b, frame([0, 1.15, .33], 0, .72)); }); b.meta.muzzle = [0, 1.24, .42];
  } else if (K.medic) {
    H.L = { f: unit([.05, -1, .08]), n: unit([-1, 0, .1]), curl: .95, elbow: [.6, -.2, -.8], w: [.29, .88, .02] }; const f = unit([.35, .75, .6]), n = unit([.6, .2, .8]); H.R = { f, n, curl: .18, elbow: [-.7, -1, 0], w: [-.27, 1.22, .3] };
    parts.push(() => { A('L')(); aidbag(b, [.3, .62, .03]); }); b.meta.muzzle = [-.24, 1.32, .38];
  } else {
    const f0 = unit([.02, -1, .12]); H.L = { f: f0, n: unit([-1, 0, .1]), curl: .95, elbow: [.6, -.2, -.8], w: [.29, .88, .04] };
    if (K.work === 2) { const P = aim([-.19, 1.5, -.02], unit([-.42, .62, -.62])); const g = at(P, 0, 0, -.3), f = unit([.2, .25, .95]), n = unit([.5, .5, -.4]); H.R = { f, n, curl: .95, elbow: [-.5, -1, -.2], w: wrist(g, f, n) }; parts.push(() => { A('R')(); carry(b, P, () => { b.cyl(.015, .95, 0, 0, 0, 0x8a6238, { rx: HP, seg: 8, rough: .7 }); b.ext([[-.03, -.27], [.0, -.2], [.022, -.03], [.022, .03], [.0, .2], [-.03, .27], [-.02, .17], [-.02, 0], [-.02, -.17]], .03, 0, 0, .45, [0x55585a, 0, 0, .7, 0, .4], { bevel: 0 }); }); A('L')(); toolbox(b, [.3, .66, .06], 0x5a6a4a); }); }
    else { const P = aim([-.31, .72, .19], [0, 1, -.03], [0, 0, 1]), f = unit([.25, .15, 1]), n = unit([.4, 0, -.2]); H.R = { f: unit([.5, .05, .9]), n: unit([.8, 0, -.5]), curl: .95, elbow: [-.7, -1, -.1] }; H.R.w = wrist([-.31, 1.16, .175], H.R.f, H.R.n); parts.push(() => { A('R')(); carry(b, P, () => shovel(b)); A('L')(); toolbox(b, [.3, .66, .06], 0xb03a2a); }); }
  }
  q.hands = { L: H.L, R: H.R };
  const J = skeleton(q), A = n => () => piece(b, J, 'arm' + n), wear = f => { piece(b, J, 'head'); f(); piece(b, J, 'body'); };
  /* two hands on a weapon move as one; anyone else swings each arm */
  if (!o.crew) rig(b, J, K.medic || K.work || K.sab || K.mortar || K.kornet ? 'pair' : 'both', { hold: K.aim ? 'scope' : K.gun ? 'gun' : K.launch ? 'tube' : 'tool', ...(K.pack || K.deep || K.medic ? { pack: +((K.pack ? K.pack.d : K.deep || .23) * 1.7).toFixed(2) } : {}), ...(K.mortar || K.kornet ? { kneel: 1, swing: [1, K.mortar ? .8 : 1] } : K.sab ? { swing: [.5, .15] } : K.medic ? { swing: [.45, .7] } : K.work ? { swing: [.4, K.work === 2 ? .1 : .3] } : {}) }); J.miss = Math.max(J.L.miss, J.R.miss);

  /* ---------- clothes ---------- */
  const baggy = K.civ || K.tunic, tint = K.tint || 0xffffff, cell = o.crew && o.crew.cell;   /* a crew drawn small needs no finer mesh */
  (!o.crew && K.body || body)(b, J, { h: cell, lite: !!cell, skin: K.skin, tile: CL, legTile: K.trou || T('legs'), top: tint, legs: K.legs || tint, seed: tex.length * 3 + (o.id ? o.id.length : 0), crease: K.gorka || K.sab ? .008 : K.suit ? .003 : .0055,
    jacket: { girth: K.heavy ? 1.07 : K.suit ? .94 : 1, loose: K.suit ? .003 : baggy || K.sab ? .013 : .009, cut: !!K.work, stub: K.suit ? 0 : 1, hem: K.suit ? null : K.hem ?? (K.work ? .07 : K.civ ? .24 : K.tunic || K.gorka || K.sab || K.sapper ? .1 : .04), flare: K.flare || 1.1, cuff: .037 },
    leg: { girth: K.suit ? .95 : 1, loose: K.suit ? .003 : K.civ ? .017 : .013, blouse: !K.suit && (K.boot.shaft ?? .17) > .1, cut: (K.boot.shaft ?? .17) > .1 ? .12 : .035, leg: K.civ ? .052 : .044, pocket: K.civ || K.tunic || K.work || K.suit ? 0 : 1 }, boot: cell ? { ...K.boot, h: cell } : K.boot, rough: K.rough });
  const F = J.F, sk = J.skin; let on = sk; if (K.suit) SEAL.soak(b);
  if (!K.sab && !K.sapper && !K.shawl && !K.suit) collar(b, J, tint, { tile: CL, open: .35 });
  /* hands */
  for (const n of ['L', 'R']) { piece(b, J, 'arm' + n); hand(b, n, J[n].wrist, H[n].f, H[n].n, H[n].curl, K.glove || K.skin, { glove: !!K.glove, cuff: K.glove ? K.glove : null }); }
  piece(b, J, 'body');

  /* ---------- load-bearing kit ---------- */
  if (K.belt) belt(b, J, sk, F.pelvis, .075, .042, .012, K.belt);
  if (K.vest) {
    on = vest(b, J, { h: cell, tile: T('web'), girth: K.heavy ? 1.12 : 1, y0: K.heavy ? -.03 : .01, thick: K.heavy ? .04 : .032 }); if (!K.medic) mags(b, J, on, T('web'), { n: K.heavy ? 4 : 3, y: .085, sp: K.heavy ? .3 : .33 });
    pouch(b, J, on, .27, -.36, .1, .07, .03, T('web')); for (const a of [1.35, -1.35, 2.5, -2.5]) pouch(b, J, on, .08, a, .085, .12, .045, T('web'));
  }
  if (K.suit) { SEAL.seams(b, J); SEAL.harness(b, J, sk); SEAL.breather(b, J); SEAL.limbs(b, J); if (!o.crew) SEAL.swimFins(b, J); }
  if (K.rig) { belt(b, J, sk, F.chest, .1, .11, .014, K.rig, { n: 22 }); on = sk; for (const s of [-1, 1]) strap(b, J, sk, s * .1, s * .06, .04, .012, K.rig, { a1: 3.9 }); mags(b, J, sk, null, { n: 4, y: .1, sp: .33, show: 0, h: .15, hex: K.rig }); }
  if (K.sash) { bandolier(b, J, sk, .035, .012, 0x4a3820, { s: -1 }); pouch(b, J, sk, .05, 1.9, .13, .13, .06, null, { hex: 0x5c5030, F: F.pelvis }); belt(b, J, sk, F.pelvis, .078, .045, .013, 0x4a3018); patch2(b, J, sk, F.pelvis, .078, 0, .05, .04, 0xb09848); }
  if (K.pack) { const q = K.pack, y = q.y ?? .2; pack(b, J, on, T('web'), { ...q, panel: 0, strap: K.belt || 0x4a4636 }); if (q.big) rucksides(b, J, on, q, T('web')); if (real) X.drape(b, J, X.backZ(J, on) + .012, (q.d || .17) * 1.05, y + q.h * .535, q.w * .96, Math.min(.2, q.h * .5)); }
  if (K.load) K.load(b, J, on, K);
  if (K.radio) radio(b, J, on);
  if (K.knee && !K.kornet) { kneepad(b, J, 'L', 0x3a3a34); kneepad(b, J, 'R', 0x3a3a34); }
  if (K.holster) holster(b, J, 'R', 0x33332d);
  if (K.grenades) for (const a of [-.75, .8]) carry(b, spot(J, on, F.chest, .2, a, .03), () => { b.sph(.026, 0, 0, 0, 0x4a5238, { seg: 8, sy: 1.15 }); b.cyl(.008, .03, 0, .035, 0, 0x8a8c8e, { seg: 6, metal: .7 }); b.box(.006, .05, .012, .012, .02, .008, 0x8a8c8e, { bevel: 0, rz: .2 }); });
  /* recognition marks */
  if (o.crew && !K.wrap) { armband(b, J, 'L'); armband(b, J, 'R'); }
  if (K.suit) SEAL.bands(b, J); else if (real && K.marks) K.marks(b, J); else if (real) { X.tapes(b, J, K.medic ? [.3, .5] : K.pads ? [.62, .88] : undefined); if (!K.pack && !K.load && !K.medic && !K.cape && !K.tablet && !K.rounds) X.signal(b, J, on); }
  if (K.nat && !K.pads) X.flagPatch(b, J, K.nat, K.nat === 'usa');
  if (K.tabs) for (const s of [-1, 1]) carry(b, spot(J, sk, F.chest, .37, s * .42, .014), () => b.box(.05, .026, .006, 0, 0, 0, 0xa8241c, { bevel: 0, rz: s * .3 }));

  /* ---------- head ---------- */
  const helm = K.hel, bare = !helm && !K.wrap && !K.ushanka && !K.boonie && !K.beret && !K.visor && !K.work && !K.tablet && !K.cape && !K.lid && !K.suit, band = o.crew || real ? 1 : 0;
  piece(b, J, 'head'); head(b, J, { skin: K.skin, lite: !!cell, face: K.head && u.kit !== 'ranger' ? K.head : K.face, fem, top: bare ? null : K.lid ? .056 : K.suit ? .03 : .085, noears: !!(K.ears || K.cups || K.lid || K.wrap || K.face === 'bala' || K.cape || K.suit) }); piece(b, J, 'head');
  if (K.face === 'bala') balaclava(b, J, K.bala || 0x2c2c2a);
  if (helm) { const H = helmet(b, J, helm[0], { tile: helm[1].tile === 0 ? null : T('cover'), hex: helm[1].hex, ...helm[1], band }); if (K.net) X.scrim(b, J, H, K.net); piece(b, J, 'head'); }
  if (fem) bun(b, J, 0x3a261a);
  if (K.lid) K.lid(b, J); if (K.suit) { SEAL.hood(b, J, K); SEAL.mask(b, J); }
  if (K.eyes) glasses(b, J); if (K.ears) headset(b, J, K.ears); if (K.cups) X.cups(b, J, K.cups);
  if (K.shield) X.visor(b, J, K.shield); if (K.beret) { X.beret(b, J, K.beret); wear(() => hairline(b, J, 0x2c2016)); } if (K.visor) X.visorCap(b, J, 0x665a35, 0x3e2a1a);
  if (K.wrap) X.wrapHead(b, J, K.wrap);
  piece(b, J, 'body'); if (K.shawl) scarf(b, J, K.shawl[0], { alt: K.shawl[1], bib: 1, k: 1.15, tail: 1 }); if (K.shemN) scarf(b, J, K.shemN, { alt: 0x7d6e48, k: 1.05, bib: 1 });
  if (K.ushanka) wear(() => { ushanka(b, J); if (!fem) hairline(b, J, 0x17120e); });
  if (K.tablet) { piece(b, J, 'head'); cap(b, J, { hex: 0xffffff, tile: T('cover'), flat: .134, peak: .058, band: 1 }); glasses(b, J, { hex: 0x2a3438, h: .016 }); headset(b, J, 0x25272a, { band: 1 }); hairline(b, J, 0x17120e); piece(b, J, 'body'); hackpack(b, J, T('web')); X.drape(b, J, -.14, .135, .372, .24, .1); X.aerial(b, J, sk); }
  if (K.work) { const g = () => TM; cap(b, J, K.work === 2 ? { hex: 0x5c5a3a, flat: .128, peak: .06 } : { hex: 0xffffff, mat: g, peakHex: 0x2c2d2e, hard: 1, peak: .045 }); hairline(b, J, 0x1c1510); hivis(b, J, K.work); }
  if (K.sab || K.sapper) wear(() => veil(b, J, K.shawl[0]));
  if (K.sab) { bandolier(b, J, sk, .04, .012, 0x7d6e4a, { s: -1 }); belt(b, J, sk, F.chest, .06, .05, .012, 0x2a2824); for (const a of [-.5, .1, 1.1]) pouch(b, J, sk, .06, a, .08, .08, .04, null, { hex: 0x3a3833 }); }
  if (K.sapper) charge(b, J, T('web'));
  if (K.boonie) wear(() => { cap(b, J, { hex: 0xffffff, tile: T('cover'), peak: 0, h: .125 }); brim(b, J, T('cover')); });
  if (K.cape) { if (!K.boonie && !K.wrap && !helm) wear(() => hood(b, J, K.cape[0])); X.cape(b, J, K.cape, { n: K.capeN, clear: real }); if (K.capeN == null) ghillie(b, J, K.cape, K.wrap ? 60 : 130); if (real) X.panel(b, J, [[-.14, .455], [-.215, .412], [-.285, .33], [-.312, .16]], .27); }
  if (K.rounds) { quiver(b, J, sk, K.dark); if (real) X.panel(b, J, [[-.262, .335], [-.282, .29], [-.284, .02]], .25); } if (K.waist) belt(b, J, sk, F.pelvis, .08, .12, .02, K.waist, { n: 22 });
  if (K.nippers) nippers(b, J, on); if (K.medic) medicKit(b, J, on, K, T('web'));
  if (K.gorka) hoodDown(b, J, T('cloth')); if (K.pads) X.pads(b, J, 0xffffff, T('web'));
  for (const p of parts) p();
  piece(b, J, 'body'); if (!o.crew && (K.mortar || K.kornet)) { b.part('slung', [0, 0, 0], 'body'); carry(b, aim(at(J.F.chest, 0, .2, K.kornet ? -.43 : -.27), dirOf(J.F.chest, .16, 1, -.02), dirOf(J.F.chest, 0, 0, -1)), () => (K.mortar ? mortarPack(b) : kornetPack(b))); b.part('body'); }
  b.meta.mh = K.mortar || K.kornet ? 1.5 : K.sab || K.sapper ? 1.7 : 2; b.meta.inf = true;
  if (J.miss > .012) b.meta.reach = +J.miss.toFixed(3);
}
/* same interface as the model builder, throws everything away */
const scratch = b => { const s = Object.create(Object.getPrototypeOf(b)); Object.assign(s, { parts: new Map([['body', []]]), info: { body: { pivot: [0, 0, 0] } }, cur: 'body', dark: 0, grime: 1, meta: {} }); return s; };

/* ---------------- odds and ends ---------------- */
const patch2 = (b, J, f, Fr, y, a, w, h, hex) => carry(b, spot(J, f, Fr, y, a, .016), () => b.box(w, h, .008, 0, 0, 0, hex, { bevel: 0, metal: .6, rough: .35 }));
const HC = [0, .012, -.008], TM = [1, 0, 0, 0];
import { put, blend, cone, wrap, mesh, noise, tubeMesh } from './figure.js';
function putIn(b, F, m, hex, mat, o = {}) { const c = lin(hex); put(b, { P: m.P.map(p => at(F, ...p)), N: m.N.map(v => dirOf(F, ...v)), I: m.I }, (p, n, i) => { const a = o.shade ? o.shade(m.P[i]) : 1; return c.map(v => v * a); }, { mat: mat ? () => mat : null, tile: o.tile ? () => o.tile : null, rough: o.rough ?? .92 }); }
/* cloth over the nose and mouth */
function veil(b, J, hex) { const m = blend([cone([-.062, -.05, .012], [0, -.045, .096], .026, .024), cone([.062, -.05, .012], [0, -.045, .096], .026, .024), cone([-.045, -.095, .0], [0, -.1, .064], .032, .03), cone([.045, -.095, .0], [0, -.1, .064], .032, .03)], .03), g = wrap(m, (x, y, z) => m(x, y, z) + .008 * (Math.abs(noise(x * 24, y * 50, z * 24) * 2 - 1) - .5)); putIn(b, J.F.head, mesh(g, .025), hex, null, { shade: p => .66 + .34 * noise(p[0] * 40, p[1] * 80, p[2] * 40) }); }
function balaclava(b, J, hex) { shell(b, J, { hex, c: [0, -.02, -.012], edge: th => { const c = Math.cos(th); return c > .5 ? rimAt([0, -.02, 0], .03, .1) : 2.6; }, off: () => .006, nl: 20, nr: 9, rough: .95 }); }
function hairline(b, J, hex) { shell(b, J, { hex, tile: ['civ', 'hair'], edge: th => { const c = Math.cos(th); return rimAt(HC, c > .1 ? .042 : -.05, .1); }, off: () => .008, nl: 24, nr: 8, vary: 1, rough: .7 }); }
function bun(b, J, hex) { shell(b, J, { hex, tile: ['civ', 'hair'], edge: th => rimAt(HC, Math.cos(th) > .05 ? .03 : -.062, .1), off: () => .009, nl: 22, nr: 8, vary: 1, rough: .65 }); carry(b, J.F.head, () => b.sph(.036, 0, -.062, -.112, hex, { seg: 10, sz: .8, rough: .7 })); }
function hoodDown(b, J, tile) { const c = J.F.chest, m = blend([cone([-.1, .37, -.03], [-.045, .31, -.13], .042, .046), cone([.1, .37, -.03], [.045, .31, -.13], .042, .046), cone([-.045, .31, -.13], [.045, .31, -.13], .046, .046), cone([0, .26, -.13], [0, .3, -.13], .038, .04)], .04), g = wrap(m, (x, y, z) => m(x, y, z) + .01 * (Math.abs(noise(x * 18, y * 34, z * 18) * 2 - 1) - .5)); putIn(b, c, mesh(g, .032), 0xffffff, null, { tile, shade: p => .7 + .3 * noise(p[0] * 20, p[1] * 40, p[2] * 20) }); }
/* padded winter cap with its flaps tied up and a red star */
function ushanka(b, J) {
  const F = J.F.head, hex = 0x6a5c40; cap(b, J, { hex: 0x6d6a42, peak: 0, h: .15, up: .04, flat: .134 }); const m = [], n = 22; for (let i = 0; i <= n; i++) { const a = i / n * Math.PI * 2; m.push([Math.sin(a) * .1, .052 + .006 * Math.cos(a), Math.cos(a) * .122 + HC[2]]); } putIn(b, F, tubeMesh(m, m.map(() => .03), 8, .62), hex, null, { shade: p => .7 + .5 * noise(p[0] * 90, p[1] * 90, p[2] * 90) });
  carry(b, F, () => { for (let r = 0; r < 5; r++) b.box(.008, .02, .006, -Math.sin(r * 1.2566) * .007, .062 + Math.cos(r * 1.2566) * .007, .138, RED, { bevel: 0, rz: r * 1.2566, rough: .4 }); for (const s of [-1, 1]) pillow(b, .03, .085, .1, s * .112, .062, -.018, hex, { e: 3 }); });
}
function brim(b, J, tile) { const n = 26, P = [], N = [], I = []; for (let i = 0; i <= n; i++) { const a = i / n * Math.PI * 2; for (const [r, y] of [[1, 0], [1.52, -.012 - .012 * Math.cos(a * 2)]]) { P.push([Math.sin(a) * .094 * r, .034 + y, Math.cos(a) * .12 * (1 + (r - 1) * .8) + HC[2]]); N.push([0, 1, 0]); } } for (let i = 0; i < n; i++) { const A = i * 2; I.push(A, A + 1, A + 3, A, A + 3, A + 2); } const m = P.length; for (let i = 0; i < m; i++) { P.push(add(P[i], [0, -.004, 0])); N.push([0, -1, 0]); } for (let i = 0; i < n; i++) { const A = m + i * 2; I.push(A, A + 3, A + 1, A, A + 2, A + 3); } putIn(b, J.F.head, { P, N, I }, 0xffffff, null, { tile, shade: p => .9 }); }
function hivis(b, J, k) {
  const f = J.skin, c = k === 2 ? 0x4a5a3a : 0xe2761a, ref = 0xe6e6da; if (k !== 2) { const v = vest(b, J, { tile: ['worker', 'web'], thick: .014, y0: -.02 }); for (const y of [.06, .2]) belt(b, J, v, J.F.chest, y, .045, .012, ref, { rough: .3 }); }
  else { belt(b, J, f, J.F.pelvis, .08, .04, .012, 0x4a3018); }
  belt(b, J, f, J.F.pelvis, .085, .045, .014, 0x4a321c); for (const a of [1.2, -1.1]) pouch(b, J, f, .05, a, .11, .13, .06, null, { hex: 0x6a4826, F: J.F.pelvis }); carry(b, spot(J, f, J.F.pelvis, .0, -1.65, .03), () => { b.cyl(.011, .24, 0, -.02, 0, 0x9a7440, { seg: 6 }); b.box(.03, .035, .1, 0, .1, 0, [0x4a4c4e, 0, 0, .7, 0, .4], { bevel: 0 }); });
}
function shovel(b) { b.cyl(.015, 1.05, 0, 0, .12, 0x9a7440, { rx: HP, seg: 8, rough: .7 }); b.box(.12, .02, .02, 0, 0, .655, 0x3a3a3a, { bevel: 0 }); b.loft([[-.7, .05, .004], [-.62, .15, .012], [-.46, .2, .014], [-.4, .19, .012], [-.38, .06, .02]].map(([z, w, h]) => ({ at: z, pts: [[-w / 2, 0], [-w / 4, -h], [0, -h * 1.3], [w / 4, -h], [w / 2, 0], [w / 4, -h + .006], [0, -h * 1.3 + .006], [-w / 4, -h + .006]].map(p => [p[0], p[1]]) })), 0, 0, 0, [0x5a5d60, 0, 0, .75, 0, .35], { crease: .6 }); }
function toolbox(b, p, hex) { carry(b, frame(p, .08), () => { b.box(.17, .15, .38, 0, 0, 0, hex, { bevel: .012, rough: .45 }); b.box(.172, .012, .382, 0, .03, 0, BK, { bevel: 0 }); for (const z of [-.1, .1]) b.box(.012, .035, .03, .088, .03, z, 0xb8babc, { bevel: 0, metal: .8 }); b.tube([[0, .075, -.1], [0, .135, -.08], [0, .135, .08], [0, .075, .1]], .009, 0x2a2b2d, { seg: 6, n: 10, tension: .2 }); }); }
function aidbag(b, p) {
  carry(b, frame(p, .06), () => { pillow(b, .17, .24, .38, 0, 0, 0, 0xd6d3c8, { e: 5, n: 16 }); for (const s of [-1, 1]) { b.box(.008, .15, .05, s * .089, 0, 0, AID, { bevel: 0 }); b.box(.008, .05, .15, s * .089, 0, 0, AID, { bevel: 0 }); } b.box(.1, .006, .032, 0, .123, 0, AID, { bevel: 0 }); b.box(.032, .006, .1, 0, .123, 0, AID, { bevel: 0 }); b.tube([[0, .11, -.13], [0, .19, -.09], [0, .19, .09], [0, .11, .13]], .009, BK, { seg: 5, n: 10, tension: .2 }); b.box(.174, .008, .385, 0, .07, 0, BK, { bevel: 0 }); });
}
function medicKit(b, J, on, K, tile) {
  for (const n of ['L', 'R']) { const S = J[n], d = unit(sub(S.elbow, S.sh)), o = unit([n === 'L' ? .9 : -.9, .25, .3]); armband(b, J, n, .5, .86, { hex: 0xd6d3c8 }); piece(b, J, 'arm' + n); X.aidCross(b, aim(add(add(S.sh, d, .194), o, .064), o, [0, 1, 0]), .066); piece(b, J, 'body'); }
  X.medpack(b, J, on, { hex: K.civ || K.tunic ? K.side : 0xffffff, tile: K.civ || K.tunic ? null : tile, strap: K.belt || 0x4a4636, panel: !!K.nat });
  if (K.vest) for (const a of [-.4, 0, .4]) pouch(b, J, on, .09, a, .095, .13, .05, tile); else for (const a of [-.5, .5]) pouch(b, J, on, .06, a, .1, .12, .05, null, { hex: K.belt || 0x5a4a30, F: J.F.pelvis });
}
const nippers = (b, J, on) => carry(b, spot(J, on, J.F.chest, .19, .85, .02), () => { const st = [0x3d4042, 0, 0, .6, 0, .4]; b.box(.012, .13, .01, -.008, 0, 0, 0xb83a28, { bevel: 0, rz: .06 }); b.box(.012, .13, .01, .008, 0, 0, 0xb83a28, { bevel: 0, rz: -.06 }); b.box(.02, .05, .01, 0, .08, 0, st, { bevel: 0 }); });
/* long side pouches of a bergen */
const rucksides = (b, J, f, q, tile) => { const F = J.F.chest, z = X.backZ(J, f) - q.d / 2, y = q.y ?? .2; carry(b, F, () => { for (const s of [-1, 1]) { pillow(b, .13, q.h * .72, q.d * .8, s * (q.w / 2 + .055), y - q.h * .1, z, 0xf0f0f0, { e: 4.5, n: 12 }); pillow(b, .135, .07, q.d * .84, s * (q.w / 2 + .055), y + q.h * .24, z, 0xd0d0d0, { e: 4.5, n: 12 }); } }, tile); };
/* spare rockets in a canvas pack */
function quiver(b, J, f, dark) {
  const c = J.F.chest; carry(b, c, () => { pillow(b, .27, .34, .13, 0, .15, -.2, dark ? 0x5c5030 : 0x7a6a48, { e: 4, n: 14 }); b.box(.272, .022, .134, 0, .24, -.2, 0x3a2c1c, { bevel: 0 }); }); for (const [x, t, l] of [[-.085, -.1, 0], [0, .03, .03], [.085, .12, -.01]]) carry(b, aim(at(c, x, .16 + l, -.2), dirOf(c, t, 1, -.05), dirOf(c, 0, 0, -1)), () => { warhead(b, -.02, dark ? [0x4e5a3a, 0, 0, .15, 0, .6] : undefined); });
  for (const s of [-1, 1]) strap(b, J, f, s * .1, s * .08, .036, .012, 0x4a3820, { a0: .0, a1: 2.8 }); 
}
function satchel(b, p, tag) { carry(b, frame(p, .12, .05), () => { pillow(b, .11, .24, .28, 0, 0, 0, 0x7d6e4a, { e: 5, n: 14 }); b.box(.118, .1, .285, .002, .062, 0, 0x6a5c3c, { bevel: .01, rough: .95 }); for (const z of [-.08, .08]) { b.box(.122, .15, .022, .003, .02, z, 0x43371f, { bevel: 0 }); b.box(.126, .02, .026, .004, -.03, z, 0xb8b0a0, { bevel: 0, metal: .6 }); } b.tube([[0, .11, -.08], [0, .19, -.04], [0, .19, .04], [0, .11, .08]], .008, 0x43371f, { seg: 5, n: 8, tension: .2 }); if (tag) { b.tube([[.04, .1, .12], [.07, .16, .1], [.03, .17, .05]], .005, 0xc83228, { seg: 4, n: 8 }); } }); }
/* crew weapons folded for the march, z up the wearer's back and y away from it */
function kornetPack(b) {
  const g = [0x4f5a3a, 0, 0, .15, 0, .65], st = [0x2c2e31, 0, 0, .5, 0, .42]; b.lathe([[.001, -.5], [.082, -.49], [.086, -.44], [.076, -.41], [.076, .54], [.088, .56], [.088, .64], [.07, .65], [.001, .64]], 0, .02, 0, g, { seg: 14, crease: .5 }); for (const z of [-.2, .28]) b.cyl(.081, .03, 0, .02, z, BK, { rx: HP, seg: 12 });
  for (const [x, y] of [[-.13, -.02], [.13, -.02], [-.12, .05]]) { b.cyl(.017, .6, x, y, -.12, st, { rx: HP, seg: 7 }); b.cyl(.04, .02, x, y, -.43, BK, { rx: HP, seg: 8 }); } b.box(.16, .2, .11, .16, .07, .22, g, { bevel: .008 }); b.box(.34, .02, .05, 0, -.03, .02, 0x3a3a30, { bevel: 0 });
}
function mortarPack(b) {
  const c = [0x3f4a34, 0, 0, .35, 0, .5], st = [0x4c4f53, 0, 0, .75, 0, .35]; b.lathe([[.03, -.5], [.05, -.46], [.047, -.4], [.047, .5], [.054, .51], [.054, .56], [.041, .56], [.041, .42], [.001, .42]], 0, .02, 0, c, { seg: 12, crease: .5 });
  b.cyl(.26, .022, 0, .085, -.12, [0x4a5040, 0, 0, .4, 0, .55], { seg: 14 }); for (const x of [-.09, .09]) { b.cyl(.014, .62, x, .03, .06, st, { rx: HP, seg: 6 }); b.cyl(.035, .015, x, .03, -.25, BK, { rx: HP, seg: 8 }); } for (const z of [-.02, .3]) b.box(.24, .012, .035, 0, .0, z, 0x3a3224, { bevel: 0 });
}
/* block charge on a carrying frame with a reel of firing cable */
function charge(b, J, tile) {
  const c = J.F.chest, f = J.skin; carry(b, c.clone().scale({ x: 1.25, y: 1.2, z: 1.15 }), () => { for (let i = 0; i < 6; i++) b.box(.125, .1, .09, (i % 2 - .5) * .135, .05 + (i / 2 | 0) * .108, -.2, 0xb3a75c, { bevel: .008, rough: .7 }); for (const y of [.03, .16, .27]) b.box(.285, .018, .104, 0, y, -.2, 0x2a2a28, { bevel: 0 }); b.box(.09, .06, .03, .04, .3, -.255, 0x2a2c2e, { bevel: 0 }); b.box(.012, .012, .006, .06, .31, -.272, [0xff3020, 0, 0, 0, 1, .4], { bevel: 0 }); b.tube([[.04, .27, -.27], [-.04, .22, -.275], [-.06, .1, -.27], [.02, .04, -.265]], .006, 0xc83228, { seg: 4, n: 12 }); });
  for (const s of [-1, 1]) strap(b, J, f, s * .1, s * .09, .036, .012, 0x43371f, { a0: 0, a1: 2.8 }); carry(b, spot(J, f, J.F.pelvis, .02, 1.7, .06), () => { b.cyl(.06, .05, 0, 0, 0, 0xc8862a, { rx: HP, seg: 14, rough: .6 }); for (const z of [-.03, .03]) b.cyl(.075, .008, 0, 0, z, 0x2c2d2e, { rx: HP, seg: 14 }); });
}
function tablet(b, M) {
  carry(b, M, () => { b.box(.3, .2, .02, 0, 0, 0, 0x26292a, { bevel: .004 }); for (const x of [-1, 1]) for (const y of [-1, 1]) b.box(.03, .03, .03, x * .142, y * .092, 0, 0x4a5540, { bevel: 0 }); b.cyl(.005, .12, .13, .15, 0, BK, { seg: 5 }); });
  /* the screen faces the operator */
  const P = [[-.132, -.085, -.0125], [.132, -.085, -.0125], [.132, .085, -.0125], [-.132, .085, -.0125]].map(p => at(M, ...p)), n = dirOf(M, 0, 0, -1), uv = new Map([[P[0], [1, 0]], [P[1], [0, 0]], [P[2], [0, 1]], [P[3], [1, 1]]]); put(b, { P, N: [n, n, n, n], I: [0, 2, 1, 0, 3, 2] }, () => [1, 1, 1], { rough: .3, mat: () => [0, 0, 0, .45], tile: () => ({ uv: p => uvOf('hacker', 'gun', ...uv.get(p)) }) });
}
function hackpack(b, J, tile) {
  const c = J.F.chest, f = J.skin; carry(b, c, () => { b.box(.3, .4, .13, 0, .17, -.205, 0x3e4838, { bevel: .012, rough: .7 }); b.box(.28, .07, .012, 0, .31, -.275, 0x1d211b, { bevel: 0 }); for (let i = 0; i < 6; i++) b.box(.25, .008, .008, 0, .08 + i * .024, -.273, 0x23281f, { bevel: 0 }); for (let i = 0; i < 3; i++) b.cyl(.014, .012, -.09 + i * .045, .312, -.285, BK, { rx: HP, seg: 8 }); b.box(.014, .01, .006, .06, .325, -.283, [0x58f078, 0, 0, 0, 1, .4], { bevel: 0 }); b.box(.014, .01, .006, .085, .325, -.283, [0xf0a030, 0, 0, 0, 1, .4], { bevel: 0 }); b.cyl(.009, 1.05, .135, .88, -.2, BK, { seg: 6, rt: .4 }); b.cyl(.014, .1, .135, .4, -.2, 0x2c2e30, { seg: 7 }); b.cyl(.011, .24, -.135, .47, -.2, BK, { seg: 6 }); });
  for (const s of [-1, 1]) strap(b, J, f, s * .1, s * .1, .045, .012, 0x343b30, { a0: -.5, a1: 2.7 }); for (const a of [-.35, .35]) pouch(b, J, f, .1, a, .09, .1, .035, tile); belt(b, J, f, J.F.chest, .06, .05, .01, 0x343b30); cord(b, [at(c, .11, .28, -.14), at(c, .2, .2, .05), at(c, .12, .06, .22), [.08, 1.1, .32]], .006, BK, 5);
}
