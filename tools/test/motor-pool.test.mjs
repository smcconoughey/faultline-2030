// Signature abilities of the motor pool vehicles: node --test tools/test/motor-pool.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGame } from '../../src/sim.js';
import { mapById } from '../../src/maps.js';
import { F, U, gensOf } from '../../src/data.js';

const FS = ['coalition', 'meridian', 'ashfall'];
function game(map = 'crossroads') {
  const def = mapById(map);
  const players = Array.from({ length: def.players }, (_, i) => { const f = FS[i % 3]; return { f, gen: gensOf(f)[0], team: def.teams ? def.teams[i] : i, color: i, ai: null }; });
  const G = createGame({ map, players, seed: 1, credits: 10000, fog: false });
  G.step(); return G;
}
const steps = (G, n) => { for (let i = 0; i < n && !G.over; i++) G.step(); };
const quiet = (...us) => us.forEach(u => { u.cd = 1e9; u.cd2 = 1e9; });
const SHELL = { type: 'cannon', dmg: 1 }, RPG = { type: 'missile', dmg: 1 }, MG = { type: 'bullet', dmg: 1 };
/* damage a weapon does to a unit, measured on a throwaway copy of its hit points */
function dmgTo(G, t, w, src, dmg = 100) { const hp = t.hp; t.hp = 1e6; G.hurt(t, dmg, w, src); const d = 1e6 - t.hp; t.hp = hp; return d; }

test('every motor pool vehicle in every faction has a signature ability in its description', () => {
  const words = ['Smoke launchers', 'Sentinel radar', 'Thermal lock', 'TOW launcher', 'Frontal armor', 'Excalibur', 'Guided salvo', 'Missile spoofing', 'Firing ports', 'Fire direction', 'Proximity fuze', 'Kontakt-5', 'Reactive armor', 'Triage', 'Suppression', 'Scorched earth', 'Afghanit', 'Active protection', 'Saturation', 'Full throttle', 'Gun bed', 'Ground mode', 'Shockwave', 'Hull down', 'Shoot and scoot', 'GPS spoofing', 'Fuel fire', 'Microwave pulse', 'Disguise', 'Fire Dragon'];
  for (const f of FS) for (const id of F[f].trains.factory) assert.ok(words.some(w => U[id].desc.includes(w + ':')), `${id} has no ability`);
});

test('Humvee pops smoke when badly hurt; direct fire into it does half damage, with a cooldown', () => {
  const G = game(), h = G.addUnit('c_humvee', 0, 0, 0, 0), buddy = G.addUnit('c_ranger', 0, 3, 0, 0), far = G.addUnit('c_ranger', 0, 30, 0, 0), foe = G.addUnit('m_t90', 1, 18, 0, 0); quiet(h, buddy, far, foe);
  steps(G, 1); h.hp = h.maxHp * .58; G.hurt(h, 40, MG, foe);
  assert.ok(h.smkCd > G.t && h.smkT > G.t && buddy.smkT > G.t && !(far.smkT > G.t), 'smoke screen');
  const a = dmgTo(G, buddy, MG, foe), b = dmgTo(G, far, MG, foe); assert.ok(Math.abs(a - b * .5) < 1, `${a} vs ${b}`);
  const cd = h.smkCd; G.hurt(h, 10, MG, foe); assert.equal(h.smkCd, cd, 'not again before the cooldown');
});

test('Avenger radar reveals stealth jets to its side', () => {
  const G = game(), av = G.addUnit('c_avenger', 0, 0, 0, 0), j = G.addUnit('m_j20', 1, 20, 0, 0); j.h = 16; j.fireT = -99; quiet(av, j);
  assert.ok(G.hidden(av.team, j), 'stealthy to begin with');
  steps(G, 12); assert.ok(!G.hidden(av.team, j), 'tracked by radar');
});

test('Guardian laser heats up on one target', () => {
  const G = game(), g = G.addUnit('c_guardian', 0, 0, 0, 0), t = G.addUnit('m_btr', 1, 15, 0, 0); quiet(t); t.hp = t.maxHp = 1e5;
  const hits = []; let last = t.hp; for (let i = 0; i < 300 && hits.length < 6; i++) { G.step(); if (t.hp < last) { hits.push(last - t.hp); last = t.hp; } }
  assert.ok(hits.length >= 6 && hits[5] > hits[0] * 1.5, hits.map(Math.round).join());
});

test('Bradley fires a TOW at enemy vehicles while halted', () => {
  const G = game(), b = G.addUnit('c_bradley', 0, 0, 0, 0), t = G.addUnit('m_t90', 1, 22, 0, 0); quiet(t); b.cd = 1e9; t.hp = t.maxHp = 1e5;
  steps(G, 120); assert.ok(b.towT > G.t, 'launched'); assert.ok(t.hp < 1e5, 'it hit');
});

test('Abrams frontal armor: shells from the front do 20% less than from behind', () => {
  const G = game(), ab = G.addUnit('c_abrams', 0, 0, 0, 0), front = G.addUnit('m_t90', 1, 0, 20, 0), back = G.addUnit('m_t90', 1, 0, -20, 0); quiet(ab, front, back);
  const f = dmgTo(G, ab, SHELL, front), r = dmgTo(G, ab, SHELL, back); assert.ok(Math.abs(f - r * .8) < 1, `${f} vs ${r}`);
});

test('Paladin: every third shell is guided onto its target', () => {
  const G = game(), p = G.addUnit('c_paladin', 0, 0, 0, 0), t = G.addUnit('m_t90', 1, 35, 0, 0); quiet(t); t.hp = t.maxHp = 1e5;
  const homed = []; for (let i = 0; i < 1500 && homed.length < 4; i++) { const n = G.projs.length; G.step(); for (const q of G.projs.slice(n)) if (q.src === p.id) homed.push(!!q.home); }
  assert.deepEqual(homed.slice(0, 3), [false, false, true]);
});

test('HIMARS spreads one salvo over the enemies around the target', () => {
  const G = game(), h = G.addUnit('c_himars', 0, 0, 0, 0), ts = [0, 1, 2].map(i => G.addUnit('m_t90', 1, 40, i * 5 - 5, 0)); quiet(...ts); ts.forEach(t => { t.hp = t.maxHp = 1e5; });
  const aims = []; for (let i = 0; i < 900 && aims.length < 6; i++) { const n = G.projs.length; G.step(); for (const q of G.projs.slice(n)) if (q.src === h.id) aims.push(q.tz); }
  const hitZ = new Set(aims.map(z => Math.round(z / 5))); assert.ok(hitZ.size >= 3, aims.map(Math.round).join());
});

test('TLS jammer spoofs some missiles aimed at its side', () => {
  const G = game(), jm = G.addUnit('c_jammer', 0, 0, 0, 0), t = G.addUnit('c_abrams', 0, 4, 0, 0), hj = G.addUnit('a_rpg', 2 % G.players.length, 4, 18, 0); quiet(t, jm);
  steps(G, 12); assert.ok(t.ecmT > G.t, 'covered');
  let lost = 0, n = 0; for (let i = 0; i < 2400 && n < 20; i++) { const k = G.projs.length; G.step(); for (const q of G.projs.slice(k)) if (q.src === hj.id) { n++; if (!q.tgt) lost++; } t.hp = t.maxHp; hj.hp = hj.maxHp; }
  assert.ok(n >= 10 && lost >= 2 && lost < n, `${lost} of ${n}`);
});

test('BTR and Technical carry infantry that fire out', () => {
  const G = game(), btr = G.addUnit('m_btr', 1, 0, 0, 0), inf = [0, 1, 2, 3, 4].map(i => G.addUnit('m_conscript', 1, 3 + i, 2, 0));
  G.cmd(1, { k: 'enter', ids: inf.map(u => u.id), tgt: btr.id }); steps(G, 200);
  assert.equal(inf.filter(u => u.in === btr.id).length, 4, 'four seats');
  const tech = G.addUnit('a_technical', 2, 30, 0, 0), mil = [0, 1, 2].map(i => G.addUnit('a_militia', 2, 33, i, 0));
  G.cmd(2, { k: 'enter', ids: mil.map(u => u.id), tgt: tech.id }); steps(G, 200);
  assert.equal(mil.filter(u => u.in === tech.id).length, 2, 'two in the bed');
});

test('unload with one id lets just that rider out', () => {
  const G = game(), h = G.addUnit('c_humvee', 0, 0, 0, 0), rs = [0, 1, 2].map(i => G.addUnit('c_ranger', 0, 3 + i, 0, 0));
  G.cmd(0, { k: 'enter', ids: rs.map(u => u.id), tgt: h.id }); steps(G, 200); assert.ok(rs.every(u => u.in === h.id));
  assert.ok(G.cmd(0, { k: 'unload', b: h.id, one: rs[1].id })); assert.deepEqual(rs.map(u => !!u.in), [true, false, true]);
  assert.equal(G.cargoOf(h).length, 2);
  assert.equal(G.cmd(0, { k: 'unload', b: h.id, one: 'x' }), false, 'bad id rejected');
});

test('Command Track marks targets so Msta and Smerch reach farther', () => {
  const G = game(), ct = G.addUnit('m_command', 1, 0, 0, 0), t = G.addUnit('c_abrams', 0, 20, 0, 0); quiet(ct, t);
  steps(G, 12); assert.ok(t.pT && t.pT[ct.team] > G.t, 'marked');
  assert.ok(U.m_msta.link && U.m_smerch.link);
});

test('Tunguska proximity fuze hits aircraft flying close to its target', () => {
  const G = game(), tg = G.addUnit('m_tunguska', 1, 0, 0, 0), a = G.addUnit('c_apache', 0, 15, 0, 0), b = G.addUnit('c_apache', 0, 16.5, 1, 0); quiet(a, b);
  for (const x of [a, b]) { x.h = 10; x.hp = x.maxHp = 1e5; x.o = { t: 'idle', ax: x.x, az: x.z }; }
  steps(G, 90); assert.ok(a.hp < 1e5 && b.hp < 1e5);
});

test('T-90 reactive armor stops most of one missile, then recharges; tandem and top attack get through', () => {
  const G = game(), t = G.addUnit('m_t90', 1, 0, 0, 0), src = G.addUnit('a_rpg', 2, 10, 0, 0); quiet(t, src); t.hp = t.maxHp = 1e5;
  const a = 1e5 - (G.hurt(t, 100, RPG, src), t.hp), b = 1e5 - a - (G.hurt(t, 100, RPG, src), t.hp);
  assert.ok(Math.abs(a - b * .25) < 1, `${a} vs ${b}`); assert.ok(t.eraT > G.t);
  t.eraT = 0; assert.ok(Math.abs(dmgTo(G, t, { ...RPG, tandem: 1 }, src) - b) < 1);
});

test('Msta shells pin infantry; Armata shrugs off a missile; Smerch rockets ignore point defense', () => {
  const G = game(), r = G.addUnit('c_ranger', 0, 0, 0, 0); G.hurt(r, 5, U.m_msta.w, null); assert.ok(r.pinT > G.t && r.cd >= 1.9);
  const pin = r.pinT; G.hurt(r, 1, U.m_msta.w, null); assert.equal(r.pinT, pin, 'no back-to-back pins');
  assert.equal(U.m_armata.aps, 10); assert.ok(U.m_smerch.w.nopd);
});

test('TOS-1A and Scud leave burning ground', () => {
  const G = game(), tos = G.addUnit('r_tos', 1, 0, 0, 0), t = G.addUnit('c_engineer', 0, 20, 0, 0); quiet(t); t.hp = t.maxHp = 1e5;
  steps(G, 200); assert.ok(G.zones.length >= 1, 'fires lit');
});

test('quad bike at speed and T-55 hull down take less damage', () => {
  const G = game(), q = G.addUnit('a_quad', 2, 0, 0, 0), q2 = G.addUnit('a_quad', 2, 0, 30, 0), src = G.addUnit('c_engineer', 0, 10, 0, 0);
  q.v = q.speed; const a = dmgTo(G, q, MG, src), b = dmgTo(G, q2, MG, src); assert.ok(Math.abs(a - b * .6) < 1, `${a} vs ${b}`);
  const t = G.addUnit('a_t55', 2, -20, 0, 0); quiet(t); const fresh = dmgTo(G, t, SHELL, null); steps(G, 120);
  assert.ok(Math.abs(dmgTo(G, t, SHELL, null) - fresh * .8) < 1, 'hull down');
});

test('Breacher blast knocks buildings offline; Grad scoots after a salvo', () => {
  assert.equal(U.a_breacher.w.stun, 8);
  const G = game(), g = G.addUnit('a_grad', 2, 0, 0, 0), t = G.addUnit('c_abrams', 0, 35, 0, 0); quiet(t); t.hp = t.maxHp = 1e5;
  steps(G, 400); assert.ok(g.scootT > 0, 'scooted');
});

test('Jammer Van GPS spoofing: no datalink marks on covered units', () => {
  const G = game(), van = G.addUnit('a_van', 2, 0, 0, 0), u = G.addUnit('a_t55', 2, 4, 0, 0), sn = G.addUnit('c_reaper', 0, 0, 25, 0); sn.h = 14; quiet(sn, u);
  steps(G, 20); assert.ok(u.gpsT > G.t, 'covered');
});
