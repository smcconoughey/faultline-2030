// Headless checks for the simulation. Run with `npm test` (no browser needed).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGame } from '../../src/sim.js';
import { MAPS, mapById } from '../../src/maps.js';
import { gensOf } from '../../src/data.js';

const FS = ['coalition', 'meridian', 'ashfall'];
function game(map, { seed = 1, ai = 'hard', human = -1 } = {}) {
  const def = mapById(map);
  const players = Array.from({ length: def.players }, (_, i) => { const f = FS[i % 3]; return { f, gen: gensOf(f)[i % 3], team: def.teams ? def.teams[i] : i, color: i, ai: i === human ? null : ai }; });
  return createGame({ map, players, seed, credits: 10000 });
}
const steps = (G, n) => { for (let i = 0; i < n && !G.over; i++) G.step(); };

test('every map starts and runs a minute of bot play', () => {
  for (const m of MAPS) {
    const G = game(m.id); steps(G, 60 * 30);
    assert.ok(G.ents.length > 0, m.id);
    for (const p of G.players) assert.ok(Number.isFinite(p.credits), `${m.id}: credits ${p.credits}`);
  }
});

test('the same seed replays identically (multiplayer lockstep depends on this)', () => {
  const run = () => { const G = game('tripoint', { seed: 7 }), hs = []; for (let i = 0; i < 4 * 60 * 30 && !G.over; i++) { G.step(); if (i % 300 === 0) hs.push(G.hash()); } return hs; };
  assert.deepEqual(run(), run());
});

test('malformed commands are rejected without throwing or corrupting state', () => {
  const G = game('dustdevil', { human: 0 }); steps(G, 60);
  const pl = G.players[0], hq = pl.blds[0], u = pl.units[0];
  const bad = [
    null, 5, 'move', [], {}, { k: 5 }, { k: 'move' }, { k: 'move', ids: 'x', x: 0, z: 0 }, { k: 'move', ids: [u.id], x: 'abc', z: 1 },
    { k: 'move', ids: [u.id], x: NaN, z: 0 }, { k: 'move', ids: [u.id], x: Infinity, z: 0 }, { k: 'build', ids: [u.id], bid: 'constructor', x: 0, z: 0 },
    { k: 'cancel', b: hq.id, i: 'length' }, { k: 'cancel', b: hq.id, i: -1 }, { k: 'kit', ids: [u.id], id: 'constructor' }, { k: 'kit', ids: [u.id], id: '__proto__' },
    { k: 'train', b: hq.id, u: 'toString' }, { k: 'research', id: 'constructor', b: hq.id }, { k: 'power', id: 'hasOwnProperty', x: 0, z: 0 },
    { k: 'guard', ids: [u.id], x: 0, z: 0, r: Infinity }, { k: 'rally', b: hq.id }, { k: 'mission', ids: [u.id], doc: 'raid' }, { k: '__proto__' },
  ];
  for (const c of bad) assert.doesNotThrow(() => G.cmd(0, c), JSON.stringify(c));
  steps(G, 90);
  assert.ok(Number.isFinite(pl.credits), 'credits stay a number');
  for (const e of G.ents) assert.ok(Number.isFinite(e.x) && Number.isFinite(e.z), `entity ${e.id} position`);
});

test('random command fuzzing never throws or produces NaN', () => {
  const G = game('crossroads', { human: 0, seed: 3 }); steps(G, 60);
  let s = 12345; const r = () => (s = (Math.imul(s, 1103515245) + 12345) >>> 0) / 2 ** 32;
  const vals = () => [undefined, null, -1, 0, 1.5, 1e9, NaN, 'x', 'length', 'constructor', [], {}, true][Math.floor(r() * 13)];
  const ks = ['move', 'attack', 'guard', 'stop', 'rtb', 'haul', 'capture', 'work', 'build', 'train', 'cancel', 'rally', 'sell', 'power', 'research', 'mission', 'dark', 'buy', 'up', 'upgrade', 'choose', 'kit', 'enter', 'unload', 'place', 'sweep'];
  for (let n = 0; n < 3000; n++) {
    const ids = G.players[0].units.map(e => e.id), bids = G.players[0].blds.map(b => b.id), any = G.ents.map(e => e.id);
    const c = { k: ks[Math.floor(r() * ks.length)], ids: r() < .8 ? ids : vals(), x: r() < .8 ? (r() - .5) * 300 : vals(), z: r() < .8 ? (r() - .5) * 300 : vals(), b: r() < .7 ? bids[Math.floor(r() * bids.length)] : vals(), tgt: r() < .7 ? any[Math.floor(r() * any.length)] : vals(), i: r() < .7 ? Math.floor(r() * 3) : vals(), id: vals(), u: vals(), bid: vals(), to: vals(), doc: vals(), r: vals() };
    assert.doesNotThrow(() => G.cmd(0, c), JSON.stringify(c));
    if (n % 10 === 0) G.step();
  }
  for (const p of G.players) assert.ok(Number.isFinite(p.credits));
  for (const e of G.ents) assert.ok(Number.isFinite(e.x) && Number.isFinite(e.z) && Number.isFinite(e.hp), `entity ${e.id}`);
});
