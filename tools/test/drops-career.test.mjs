// Supply drops (sim) and the career tracker (HUD side). Run with `npm test`.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGame } from '../../src/sim.js';
import { mapById } from '../../src/maps.js';
import { gensOf } from '../../src/data.js';
import { tracker, levelOf, xpFor, refill, contractText } from '../../src/career.js';

const FS = ['coalition', 'meridian', 'ashfall'];
function game(map, { seed = 1, ai = 'hard', human = -1, drops = true } = {}) {
  const def = mapById(map);
  const players = Array.from({ length: def.players }, (_, i) => { const f = FS[i % 3]; return { f, gen: gensOf(f)[i % 3], team: i, color: i, ai: i === human ? null : ai }; });
  return createGame({ map, players, seed, credits: 10000, drops });
}
const run = (G, secs, each) => { for (let i = 0; i < secs * 30 && !G.over; i++) { G.step(); if (each) each(G); } };

test('supply drops land on open ground and bots go and open them', () => {
  const G = game('dustdevil', { seed: 3 }), opened = [];
  run(G, 8 * 60, G => { for (const e of G.ev) if (e.k === 'crate') opened.push(e); G.ev.length = 0; for (const c of G.crates) { assert.ok(Math.abs(c.x) < G.M.HALF && Math.abs(c.z) < G.M.HALF); } });
  assert.ok(opened.length >= 3, 'crates opened: ' + opened.length);
  for (const e of opened) assert.ok(['cash', 'vet', 'repair', 'intel'].includes(e.kind));
});

test('drops are off unless the match asks for them', () => {
  const G = game('dustdevil', { drops: false }); run(G, 3 * 60);
  assert.equal(G.crates.length, 0);
});

test('with drops on, the same seed still replays identically', () => {
  const go = () => { const G = game('tripoint', { seed: 7 }), hs = []; for (let i = 0; i < 4 * 60 * 30 && !G.over; i++) { G.step(); if (i % 300 === 0) hs.push(G.hash()); } return hs; };
  assert.deepEqual(go(), go());
});

test('drops do not change the match before the first crate is opened', () => {
  const a = game('crossroads', { seed: 5, drops: false }), b = game('crossroads', { seed: 5, drops: true });
  for (let i = 0; i < 70 * 30; i++) { a.step(); b.step(); }
  assert.equal(a.hash(), b.hash());
});

test('a crate pays the first unit that reaches it', () => {
  const G = game('dustdevil', { human: 0, ai: 'easy' }); run(G, 2);
  const pl = G.players[0], e = G.addUnit('c_engineer', 0, 0, 0, 0);
  G.crates.push({ id: 99, x: e.x + .5, z: e.z, kind: 'cash', land: G.t, until: G.t + 60 }); const c0 = pl.credits; G.ev.length = 0;
  run(G, 1);
  assert.equal(G.crates.some(c => c.id === 99), false);
  const ev = G.ev.find(x => x.k === 'crate'); assert.ok(ev && ev.p === 0 && ev.kind === 'cash');
  assert.ok(pl.credits >= c0 + 800 - 200, `credits ${c0} -> ${pl.credits}`);
});

test('career levels, kills, medals and contracts add up', () => {
  assert.equal(levelOf(0), 1); assert.equal(levelOf(xpFor(2)), 2); assert.equal(levelOf(xpFor(10) - 1), 9);
  const G = game('dustdevil', { human: 0 }); run(G, 1);
  const career = { xp: 0, played: 0, wins: 0, losses: 0, streak: 0, bestStreak: 0, medals: {}, byF: {}, maps: {}, totals: {}, best: {}, contracts: [{ id: 'veh', goal: 2, have: 0 }] }; refill(career);
  const T = tracker(G, 0, career); const got = [];
  for (let i = 0; i < 6; i++) got.push(...T.event({ k: 'kill', p: 0, v: 1, sid: 5, sd: 'c_abrams', vk: 'veh', cost: 1000 }, 10 + i * .1));
  assert.equal(T.kills, 6); assert.equal(T.veh, 6);
  assert.ok(got.some(a => a.medal === 'firstblood')); assert.ok(got.some(a => a.multi === 6)); assert.ok(got.some(a => a.contract && a.contract.id === 'veh'));
  assert.ok(contractText(career.contracts[0]).length > 5);
  const r = T.finish(true, false);
  assert.ok(r.gained > 0 && career.xp === r.gained && career.wins === 1 && career.streak === 1);
  assert.equal(r.mvp.kills, 6); assert.equal(career.contracts.length, 3); assert.ok(career.contracts.every(c => !c.done));
  assert.equal(T.finish(false, true), r, 'a match is only counted once');
});
