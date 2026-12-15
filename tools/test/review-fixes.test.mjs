// Fixes from the Dec 2026 logic and performance review: node --test tools/test/review-fixes.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGame } from '../../src/sim.js';
import { mapById } from '../../src/maps.js';
import { gensOf } from '../../src/data.js';
import { hyp, hyp3 } from '../../src/util.js';

const FS = ['coalition', 'meridian', 'ashfall'];
function game() {
  const def = mapById('dustdevil');
  const players = Array.from({ length: def.players }, (_, i) => { const f = FS[i % 3]; return { f, gen: gensOf(f)[0], team: i, color: i, ai: null }; });
  const G = createGame({ map: 'dustdevil', players, seed: 1, credits: 10000 });
  G.step(); return G;
}

test('hyp and hyp3 give exactly what V8 Math.hypot gives', () => {
  let s = 7; const R = () => ((s = (s * 16807) % 2147483647) / 2147483647);
  const gen = () => { const k = R(); return k < .4 ? (R() - .5) * 600 : k < .6 ? (R() - .5) * 2 : k < .7 ? (R() - .5) * 1e-4 : k < .8 ? Math.round((R() - .5) * 400) / 4 : k < .9 ? 0 : (R() - .5) * 1e7; };
  for (let i = 0; i < 200000; i++) { const a = gen(), b = gen(), c = gen(); assert.ok(Object.is(hyp(a, b), Math.hypot(a, b)), `${a},${b}`); assert.ok(Object.is(hyp3(a, b, c), Math.hypot(a, b, c)), `${a},${b},${c}`); }
  for (const v of [[0, -0, 0], [NaN, Infinity, 1], [Infinity, NaN, 1], [NaN, 1, 1], [1e-320, 1e-320, 1e-320], [1e308, 1e308, 1e308]]) { assert.ok(Object.is(hyp(v[0], v[1]), Math.hypot(v[0], v[1]))); assert.ok(Object.is(hyp3(...v), Math.hypot(...v))); }
});

test('a unit walled into a pocket gives up an attack-move instead of searching the map every tick', () => {
  const G = game(), N = G.N, open = (cx, cz) => { for (let dz = -4; dz <= 4; dz++) for (let dx = -4; dx <= 4; dx++) if (G.blk[(cz + dz) * N + cx + dx]) return false; return true; };
  let cx = N >> 1, cz = N >> 1; while (!open(cx, cz)) cx++;
  const u = G.addUnit('c_ranger', 0, G.M.cwx(cx), G.M.cwx(cz), 0); G.step();
  for (let dz = -3; dz <= 3; dz++) for (let dx = -3; dx <= 3; dx++) if (dx || dz) G.blk[(cz + dz) * N + cx + dx] = 2;
  assert.ok(G.cmd(0, { k: 'move', ids: [u.id], x: G.players[1].sx, z: G.players[1].sz, amove: true }));
  let searches = 0; for (let i = 0; i < 300; i++) { if (u.pr) searches++; G.step(); }
  assert.equal(u.o.t, 'idle', 'the order ends');
  assert.ok(searches < 5, `asked for a path ${searches} times`);
});

test('cancel aimed at a unit is refused rather than throwing', () => {
  const G = game(), u = G.players[0].units[0], c0 = G.players[0].credits;
  assert.equal(G.cmd(0, { k: 'cancel', b: u.id, i: 0 }), false);
  assert.equal(G.players[0].credits, c0);
});
