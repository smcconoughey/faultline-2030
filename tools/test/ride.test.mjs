// Infantry riding in Humvees: node --test tools/test/ride.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGame } from '../../src/sim.js';
import { mapById } from '../../src/maps.js';
import { gensOf } from '../../src/data.js';

const FS = ['coalition', 'meridian', 'ashfall'];
function game() {
  const def = mapById('dustdevil');
  const players = Array.from({ length: def.players }, (_, i) => { const f = FS[i % 3]; return { f, gen: gensOf(f)[0], team: def.teams ? def.teams[i] : i, color: i, ai: null }; });
  const G = createGame({ map: 'dustdevil', players, seed: 1, credits: 10000, fog: false });
  G.step(); return G;
}
const steps = (G, n) => { for (let i = 0; i < n && !G.over; i++) G.step(); };
function squad(G, n = 4, kind = 'c_ranger') {
  const hq = G.players[0].blds[0], x = hq.x, z = hq.z + hq.r + 14;
  const hv = G.addUnit('c_humvee', 0, x, z, 0), inf = [];
  for (let i = 0; i < n; i++) inf.push(G.addUnit(kind, 0, x + 3 + i, z + 2, 0));
  return { hv, inf, x, z };
}

test('four infantry board a Humvee; a fifth is turned away; vehicles cannot board', () => {
  const G = game(), { hv, inf, x, z } = squad(G, 5);
  const tank = G.addUnit('c_abrams', 0, x - 4, z, 0);
  assert.ok(G.cmd(0, { k: 'enter', ids: inf.slice(0, 4).map(u => u.id), tgt: hv.id }));
  steps(G, 150);
  assert.deepEqual(inf.slice(0, 4).map(u => u.in), [hv.id, hv.id, hv.id, hv.id]);
  assert.equal(G.usedIn(hv), 4); assert.equal(G.capOf(hv), 4);
  assert.equal(G.cmd(0, { k: 'enter', ids: [inf[4].id], tgt: hv.id }), false);
  assert.equal(G.cmd(0, { k: 'enter', ids: [tank.id], tgt: hv.id }), false);
});

test('riders follow the Humvee and fire out at enemies', () => {
  const G = game(), { hv, inf, x, z } = squad(G, 2);
  G.cmd(0, { k: 'enter', ids: inf.map(u => u.id), tgt: hv.id }); steps(G, 150);
  assert.ok(inf.every(u => u.in === hv.id));
  G.cmd(0, { k: 'move', ids: [hv.id], x: x + 10, z: z + 6 }); steps(G, 90);
  assert.ok(inf.every(u => Math.hypot(u.x - hv.x, u.z - hv.z) < 1.5), 'riders ride along');
  const foe = G.addUnit('m_conscript', 1, hv.x + 8, hv.z, 0), hp0 = foe.hp;
  steps(G, 60);
  assert.ok(inf.some(u => u.fireT > 0), 'a rider fired');
  assert.ok(!foe.alive || foe.hp < hp0);
});

test('riders bail out alive when the Humvee is destroyed, and unload on command', () => {
  const G = game(), { hv, inf } = squad(G, 4);
  G.cmd(0, { k: 'enter', ids: inf.map(u => u.id), tgt: hv.id }); steps(G, 150);
  assert.ok(G.cmd(0, { k: 'unload', b: hv.id }));
  assert.ok(inf.every(u => u.alive && !u.in));
  G.cmd(0, { k: 'enter', ids: inf.map(u => u.id), tgt: hv.id }); steps(G, 150);
  assert.ok(inf.every(u => u.in === hv.id));
  G.kill(hv, null);
  assert.ok(inf.every(u => u.alive && !u.in && u.hp > 0 && u.hp < u.maxHp));
});

test('a loaded Humvee takes its riders\' seats in a Valor, and riders hold fire while airlifted', () => {
  const G = game(), { hv, inf, x, z } = squad(G, 4);
  G.cmd(0, { k: 'enter', ids: inf.slice(0, 3).map(u => u.id), tgt: hv.id }); steps(G, 150);
  const valor = G.addUnit('c_valor', 0, x + 6, z - 4, 0);
  assert.ok(G.cmd(0, { k: 'enter', ids: [hv.id], tgt: valor.id })); steps(G, 200);
  assert.equal(hv.in, valor.id); assert.equal(G.usedIn(valor), 6);
  assert.equal(G.cmd(0, { k: 'enter', ids: [inf[3].id], tgt: valor.id }), false, 'Valor is full');
  assert.equal(G.cmd(0, { k: 'enter', ids: [inf[3].id], tgt: hv.id }), false, 'cannot board a Humvee inside a Valor');
  assert.equal(G.cmd(0, { k: 'unload', b: hv.id }), false, 'cannot unload a Humvee inside a Valor');
  assert.ok(G.cmd(0, { k: 'unload', b: valor.id })); steps(G, 5);
  assert.ok(!hv.in && inf.slice(0, 3).every(u => u.in === hv.id), 'riders stay aboard the unloaded Humvee');
});

test('the same seed replays identically with riders aboard', () => {
  const run = () => { const G = game(), { hv, inf, x, z } = squad(G, 4); G.cmd(0, { k: 'enter', ids: inf.map(u => u.id), tgt: hv.id }); steps(G, 120); G.addUnit('m_conscript', 1, x + 12, z, 0); G.addUnit('m_conscript', 1, x + 14, z + 2, 0); const hs = []; for (let i = 0; i < 600; i++) { G.step(); if (i % 60 === 0) hs.push(G.hash()); } return hs; };
  assert.deepEqual(run(), run());
});
