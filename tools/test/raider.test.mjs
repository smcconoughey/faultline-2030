// Marine Raider abilities (unit id c_ranger, shown as "Raider"): node --test tools/test/raider.test.mjs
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
const quiet = (...us) => us.forEach(u => { u.cd = 1e9; u.cd2 = 1e9; });
const BULLET = { type: 'bullet', dmg: 10 };

test('the Ranger is now the Raider, same id', () => {
  assert.equal(U.c_ranger.name, 'Raider');
  assert.ok(U.c_ranger.infil && U.c_ranger.raid && U.c_ranger.nade && U.c_ranger.capt);
  assert.match(U.c_ranger.desc, /Infiltration/); assert.match(U.c_ranger.desc, /Direct action/); assert.match(U.c_ranger.desc, /Frag grenade/);
});

test('Infiltration: hidden from enemies until they get close or the Raider fires, moving or not', () => {
  const G = game(), r = G.addUnit('c_ranger', 0, 0, 0, 0), foe = G.addUnit('m_conscript', 1, 20, 0, 0); quiet(r, foe);
  steps(G, 20);
  assert.equal(G.sees(foe.team, r), false, 'hidden at 20');
  G.cmd(0, { k: 'move', ids: [r.id], x: 0, z: -30 }); steps(G, 15); quiet(r);
  assert.ok(r.v > .5, 'moving'); assert.equal(G.sees(foe.team, r), false, 'still hidden on the move');
  r.fireT = G.t; assert.equal(G.sees(foe.team, r), true, 'firing gives it away');
  steps(G, 100); assert.equal(G.sees(foe.team, r), false, 'gone again 3 s later');
  foe.x = r.x + 8; foe.z = r.z; steps(G, 12);
  assert.equal(G.sees(foe.team, r), true, 'seen close in');
  const plain = G.addUnit('c_engineer', 0, foe.x + 20, foe.z, 0); steps(G, 2);
  assert.equal(G.sees(foe.team, plain), true, 'other infantry is not hidden');
});

test('Direct action: +50% damage to haulers, builders, artillery and support, normal against the line', () => {
  const G = game(), r = G.addUnit('c_ranger', 0, 0, 0, 0), eng = G.addUnit('c_engineer', 0, 2, 0, 0); quiet(r, eng);
  const hit = (id, src) => { const t = G.addUnit(id, 1, 40, 40, 0); quiet(t); t.hp = t.maxHp = 5000; G.hurt(t, 10, BULLET, src); return 5000 - t.hp; };
  for (const id of ['m_truck', 'm_dozer', 'm_msta', 'm_medic', 'm_brem']) assert.ok(Math.abs(hit(id, r) - 1.5 * hit(id, eng)) < 1e-9, id);
  for (const id of ['m_conscript', 'm_t90', 'm_btr']) assert.ok(Math.abs(hit(id, r) - hit(id, eng)) < 1e-9, id);
});

test('Direct action: Raiders capture derricks twice as fast', () => {
  const ticks = kind => {
    const G = game(), b = G.ents.find(e => e.def.role === 'derrick' && e.team !== 0);
    const u = G.addUnit(kind, 0, b.x + b.r + 1.5, b.z, 0); quiet(u);
    G.cmd(0, { k: 'capture', ids: [u.id], tgt: b.id });
    let n = 0; while (b.team !== 0 && n < 2000) { G.step(); n++; } return n;
  };
  const raid = ticks('c_ranger'), eng = ticks('c_engineer');
  assert.ok(raid < 2000 && eng < 2000, `captured (${raid}, ${eng})`);
  assert.ok(raid < eng * .7, `raider ${raid} vs engineer ${eng}`);
});
