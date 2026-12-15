// Infantry garrisoning civilian buildings: node --test tools/test/garrison.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGame } from '../../src/sim.js';
import { mapById } from '../../src/maps.js';
import { gensOf, U } from '../../src/data.js';

const FS = ['coalition', 'meridian', 'ashfall'];
function game(fog = false) {
  const def = mapById('crossroads');
  const players = Array.from({ length: def.players }, (_, i) => { const f = FS[i % 3]; return { f, gen: gensOf(f)[0], team: def.teams ? def.teams[i] : i, color: i, ai: null }; });
  const G = createGame({ map: 'crossroads', players, seed: 1, credits: 10000, fog });
  G.step(); return G;
}
const steps = (G, n) => { for (let i = 0; i < n && !G.over; i++) G.step(); };
const civ = (G, type) => G.ents.find(e => e.def.civ && e.def.id === 'civ_' + type);
function squadAt(G, b, n, p = 0, kind = 'c_ranger') { const out = []; for (let i = 0; i < n; i++) out.push(G.addUnit(kind, p, b.x + b.r + 3 + i * .8, b.z + b.r + 3, 0)); return out; }
const board = (G, us, b) => { const ok = G.cmd(us[0].p, { k: 'enter', ids: us.map(u => u.id), tgt: b.id }); steps(G, 300); return ok; };

test('civilian buildings exist as empty, untouchable garrison points', () => {
  const G = game(), b = civ(G, 'house');
  assert.ok(b && b.occ === -1 && b.team === -1);
  const hp = b.hp; G.blast(b.x, b.z, 8, 500, U.m_t90.w, 0, null); assert.equal(b.hp, hp, 'empty buildings take no damage');
});

test('infantry move in up to capacity, hold the building, and fire out', () => {
  const G = game(), b = civ(G, 'house'), us = squadAt(G, b, 4);
  assert.ok(board(G, us, b));
  assert.equal(us.filter(u => u.in === b.id).length, 3, 'a house holds three');
  assert.equal(b.occ, 0); assert.equal(b.team, G.players[0].team);
  const foe = G.addUnit('m_conscript', 1, b.x + b.r + 6, b.z, 0), hp0 = foe.hp; steps(G, 90);
  assert.ok(us.some(u => u.in === b.id && u.fireT > 0), 'garrison fired');
  assert.ok(!foe.alive || foe.hp < hp0);
});

test('enemies cannot enter a held building, but can shoot it down; the garrison bails out', () => {
  const G = game(), b = civ(G, 'house'), us = squadAt(G, b, 2), them = squadAt(G, b, 1, 1, 'm_conscript');
  board(G, us, b);
  assert.equal(G.cmd(1, { k: 'enter', ids: them.map(u => u.id), tgt: b.id }), false);
  G.addUnit('c_ranger', 1, 0, 0, 0); // keep player 1 alive
  const hp = b.hp; G.blast(b.x, b.z, 8, 300, U.m_t90.w, G.players[1].team, null); assert.ok(b.hp < hp, 'held buildings take damage');
  G.kill(b, null);
  assert.ok(us.every(u => u.alive && !u.in && u.hp < u.maxHp));
});

test('emptying a building frees it for anyone', () => {
  const G = game(), b = civ(G, 'house'), us = squadAt(G, b, 1);
  board(G, us, b); assert.ok(G.cmd(0, { k: 'unload', b: b.id })); steps(G, 2);
  assert.equal(b.occ, -1); assert.equal(b.team, -1);
  const them = squadAt(G, b, 1, 1, 'm_conscript'); assert.ok(board(G, them, b)); assert.equal(b.occ, 1);
});

test('tall buildings give more sight and range than low ones', () => {
  const G = game(), lo = civ(G, 'house'), hi = civ(G, 'apt') || civ(G, 'tower') || civ(G, 'house2');
  assert.ok(hi.def.tall && !lo.def.tall);
  const a = squadAt(G, lo, 1), c = squadAt(G, hi, 1); board(G, a, lo); board(G, c, hi);
  assert.ok(a[0].in === lo.id && c[0].in === hi.id);
  assert.ok(hi.sight > lo.sight && lo.sight > a[0].sight * .99, `sight ${hi.sight} vs ${lo.sight}`);
  assert.ok(c[0].garR > a[0].garR && a[0].garR > 1);
});

test('a held building reveals fog for its holder', () => {
  const G = game(true), b = civ(G, 'apt') || civ(G, 'house2'), us = squadAt(G, b, 1);
  board(G, us, b); assert.equal(us[0].in, b.id);
  const far = G.addUnit('m_conscript', 1, b.x + us[0].sight * 1.3, b.z, 0); steps(G, 2);
  assert.ok(G.sees(G.players[0].team, far), 'spots beyond a rifleman\'s own sight');
});

test('same seed replays identically with garrisons', () => {
  const run = () => { const G = game(), b = civ(G, 'house'); board(G, squadAt(G, b, 3), b); G.addUnit('m_conscript', 1, b.x + 14, b.z, 0); const hs = []; for (let i = 0; i < 600; i++) { G.step(); if (i % 60 === 0) hs.push(G.hash()); } return hs; };
  assert.deepEqual(run(), run());
});
