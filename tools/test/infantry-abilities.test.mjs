// Signature abilities of the barracks infantry: node --test tools/test/infantry-abilities.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGame } from '../../src/sim.js';
import { mapById } from '../../src/maps.js';
import { U, gensOf } from '../../src/data.js';

const FS = ['coalition', 'meridian', 'ashfall'];
function game(map = 'crossroads') {
  const def = mapById(map);
  const players = Array.from({ length: def.players }, (_, i) => { const f = FS[i % 3]; return { f, gen: gensOf(f)[0], team: def.teams ? def.teams[i] : i, color: i, ai: null }; });
  const G = createGame({ map, players, seed: 1, credits: 10000, fog: false });
  G.step(); return G;
}
const steps = (G, n) => { for (let i = 0; i < n && !G.over; i++) G.step(); };
const civ = (G, type) => G.ents.find(e => e.def.civ && e.def.id === 'civ_' + type);
const quiet = (...us) => us.forEach(u => { u.cd = 1e9; u.cd2 = 1e9; });
const BOOM = { type: 'arty', dmg: 1 };

test('Rangers throw frag grenades at nearby infantry, on a cooldown', () => {
  const G = game(), r = G.addUnit('c_ranger', 0, 0, 0, 0), foes = [0, 1, 2].map(i => G.addUnit('m_conscript', 1, 7, i * .8, 0));
  quiet(r, ...foes); steps(G, 60);
  assert.ok(r.nadeT > G.t, 'threw one'); assert.ok(foes.filter(f => !f.alive || f.hp < f.maxHp).length >= 2, 'splash hit the bunch');
  const t = r.nadeT; steps(G, 60); assert.equal(r.nadeT, t, 'no second grenade before the cooldown');
});

test('a grenade into an enemy-held building hurts the garrison', () => {
  const G = game(), b = civ(G, 'house'), them = [0, 1].map(i => G.addUnit('m_conscript', 1, b.x + b.r + 2 + i, b.z + b.r + 2, 0));
  G.cmd(1, { k: 'enter', ids: them.map(u => u.id), tgt: b.id }); steps(G, 300); assert.ok(them.every(u => u.in === b.id));
  const r = G.addUnit('c_ranger', 0, b.x + b.r + 5, b.z, 0); quiet(r, ...them); steps(G, 90);
  assert.ok(r.nadeT > 0 && them.some(u => !u.alive || u.hp < u.maxHp), 'garrison flushed');
});

test('Javelin top attack hits tanks harder; HJ-12 tandem warheads beat APS and shock the crew', () => {
  const G = game(), tank = G.addUnit('m_t90', 1, 0, 0, 0), jav = G.addUnit('c_javelin', 0, 18, 0, 0); quiet(tank);
  tank.hp = tank.maxHp = 5000; for (let i = 0; i < 150 && tank.hp === 5000; i++) G.step();
  assert.ok(5000 - tank.hp > U.c_javelin.w.dmg * 1.2 * 1.3, `top attack ${5000 - tank.hp}`);
  const G2 = game(), ab = G2.addUnit('c_abrams', 0, 0, 0, 0), hj = G2.addUnit('m_kornet', 1, 18, 0, 0); quiet(ab); ab.kit = 'aps';
  const hp = ab.hp; for (let i = 0; i < 150 && ab.hp === hp; i++) G2.step();
  assert.ok(ab.hp < hp, 'APS did not stop it'); assert.ok(ab.shockT > G2.t && ab.cd > 0, 'crew shocked');
});

test('an engineer standing still digs in the infantry around it', () => {
  const G = game(), eng = G.addUnit('c_engineer', 0, 0, 0, 0), near = G.addUnit('c_ranger', 0, 3, 0, 0), far = G.addUnit('c_ranger', 0, 40, 0, 0);
  quiet(eng, near, far); steps(G, 20);
  assert.ok(near.covT > G.t && !(far.covT > G.t));
  const a = near.hp, b = far.hp; G.blast(near.x, near.z, 1, 60, BOOM, 9, null); G.blast(far.x, far.z, 1, 60, BOOM, 9, null);
  assert.ok((a - near.hp) < (b - far.hp) * .8, `${a - near.hp} vs ${b - far.hp}`);
});

test('conscripts make a last stand when badly hurt', () => {
  const G = game(), ok = G.addUnit('m_conscript', 1, 0, 0, 0), low = G.addUnit('m_conscript', 1, 20, 0, 0); quiet(ok, low);
  steps(G, 1); ok.hp = ok.maxHp; low.hp = low.maxHp * .3; const a = ok.hp, b = low.hp;
  G.blast(ok.x, ok.z, 1, 20, BOOM, 9, null); G.blast(low.x, low.z, 1, 20, BOOM, 9, null);
  assert.ok((b - low.hp) < (a - ok.hp) * .85);
});

test('a Cyber Specialist that shuts down a building siphons its owner\'s credits', () => {
  const G = game(), hq = G.players[0].blds[0], hk = G.addUnit('m_hacker', 1, hq.x + hq.r + 15, hq.z, 0);
  const c0 = G.players[0].credits, c1 = G.players[1].credits;
  G.cmd(1, { k: 'attack', ids: [hk.id], tgt: hq.id }); for (let i = 0; i < 300 && !(hk.fireT > 0); i++) G.step(); steps(G, 2);
  assert.ok(hq.off > G.t, 'shut down'); assert.equal(c0 - G.players[0].credits, 200); assert.ok(G.players[1].credits - c1 >= 200);
});

test('militia scavenge from the soldiers they kill, up to three times', () => {
  const G = game(), m = G.addUnit('a_militia', 2, 0, 0, 0), d0 = m.dmgM;
  for (let i = 0; i < 5; i++) G.kill(G.addUnit('c_ranger', 0, 30 + i, 30, 0), m);
  assert.equal(m.scav, 3); assert.ok(Math.abs(m.dmgM - d0 * 1.331) < 1e-9);
});

test('RPG hits set vehicles burning', () => {
  const G = game(), car = G.addUnit('c_humvee', 0, 0, 0, 0), rpg = G.addUnit('a_rpg', 2, 15, 0, 0); quiet(car); car.hp = car.maxHp = 5000;
  for (let i = 0; i < 150 && car.hp === 5000; i++) G.step();
  assert.ok(car.burnT > G.t); quiet(rpg); const h = car.hp; steps(G, 60); assert.ok(car.hp < h - 5000 * .03, 'still burning');
});

test('mortar shells light up where they land', () => {
  const G = game(), mo = G.addUnit('a_mortar', 2, 0, 0, 0), foe = G.addUnit('c_abrams', 0, 25, 0, 0); quiet(foe); foe.hp = foe.maxHp = 1e5;
  const team = G.players[2].team; for (let i = 0; i < 300 && !G.reveal.some(r => r.team === team); i++) G.step();
  assert.ok(G.reveal.some(r => r.team === team && Math.hypot(r.x - 25, r.z) < 6));
});

test('a saboteur\'s dead man\'s switch goes off when it dies, sparing friends', () => {
  const G = game(), sab = G.addUnit('a_saboteur', 2, 0, 0, 0), foe = G.addUnit('c_ranger', 0, 1.5, 0, 0), pal = G.addUnit('a_militia', 2, -1.5, 0, 0); quiet(foe, pal);
  G.kill(sab, foe); steps(G, 10);
  assert.ok(!foe.alive || foe.hp < foe.maxHp * .5, 'enemy caught in it'); assert.equal(pal.hp, pal.maxHp, 'friend unhurt');
});
