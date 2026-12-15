// Entrenching infantry, engineer field works and builder defenses: node --test tools/test/field-works.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGame } from '../../src/sim.js';
import { mapById } from '../../src/maps.js';
import { U, B, F, DIG, gensOf } from '../../src/data.js';

const FS = ['coalition', 'meridian', 'ashfall'];
function game(map = 'crossroads', ai = null) {
  const def = mapById(map);
  const players = Array.from({ length: def.players }, (_, i) => { const f = FS[i % 3]; return { f, gen: gensOf(f)[0], team: def.teams ? def.teams[i] : i, color: i, ai }; });
  const G = createGame({ map, players, seed: 1, credits: 10000, fog: false });
  G.step(); return G;
}
const steps = (G, n) => { for (let i = 0; i < n && !G.over; i++) G.step(); };
const quiet = (...us) => us.forEach(u => { u.cd = 1e9; u.cd2 = 1e9; });
const BOOM = { type: 'arty', dmg: 1 }, SPLASH = { type: 'arty', splash: 2 };
/* a flat open spot near (x, z) where def fits */
function spot(G, def, x = 0, z = 0) {
  for (let r = 0; r < 60; r += 2) for (let a = 0; a < 16; a++) { const [sx, sz] = G.snapB(def, x + Math.cos(a / 16 * 6.283) * r, z + Math.sin(a / 16 * 6.283) * r); if (G.canPlace(def, sx, sz, null, 2)) return [sx, sz]; }
  throw new Error('no room for ' + def.id);
}
const hit = (G, u, w = BOOM) => { const a = u.hp; G.hurt(u, 50, w, null); return a - u.hp; };

test('every barracks unit entrenches after standing still, and loses it on moving', () => {
  for (const f of FS) for (const id of F[f].trains.barracks) assert.equal(U[id].dig, 1, id);
  assert.ok(!U.c_dozer.dig && !U.c_humvee.dig, 'vehicles and builders do not dig in');
  const G = game(), dug = G.addUnit('m_conscript', 1, 0, 0, 0), fresh = G.addUnit('m_conscript', 1, 0, 30, 0); quiet(dug, fresh);
  steps(G, Math.ceil(DIG.t * 30) + 5); const late = G.addUnit('m_conscript', 1, 30, 0, 0); quiet(late);
  assert.ok(G.dug(dug) && !G.dug(late), 'only the one that stood still is entrenched');
  assert.ok(Math.abs(hit(G, dug) - hit(G, late) * DIG.k) < 1e-6, 'entrenched takes 20% less');
  G.cmd(1, { k: 'move', ids: [dug.id], x: 20, z: 20 }); steps(G, 20);
  assert.ok(!G.dug(dug), 'moving gives it up');
});

test('next to a digging engineer or behind sandbags, infantry entrenches in 2 s', () => {
  const G = game(), eng = G.addUnit('c_engineer', 0, 0, 0, 0), near = G.addUnit('c_ranger', 0, 3, 0, 0), far = G.addUnit('c_ranger', 0, 40, 0, 0);
  quiet(eng, near, far); steps(G, Math.ceil(DIG.fast * 30) + 15);
  assert.ok(G.dug(near) && !G.dug(far));
  const [x, z] = spot(G, B.coalition_sandbag, -40, -40), b = G.addBld('coalition_sandbag', 0, x, z, true), r1 = G.addUnit('c_ranger', 0, x, z + 1, 0); quiet(r1);
  steps(G, Math.ceil(DIG.fast * 30) + 15); assert.ok(r1.bagT > G.t && G.dug(r1), 'sandbags');
  assert.ok(hit(G, r1, BOOM) < hit(G, r1, SPLASH) * .8, 'sandbags stop direct fire better than splash');
  assert.ok(G.blk[G.M.cellOf(b.x, b.z)] === 0, 'sandbags do not block movement');
});

test('an engineer lays an anti-tank mine that is hidden and blows up the first enemy vehicle', () => {
  const G = game(), pl = G.players[0], [x, z] = spot(G, B.coalition_mine, 10, 10), eng = G.addUnit('c_engineer', 0, x - 6, z, 0); quiet(eng);
  const c0 = pl.credits, id = G.cmd(0, { k: 'place', ids: [eng.id], bid: 'coalition_mine', x, z });
  assert.ok(id, 'placed'); assert.equal(pl.credits, c0 - B.coalition_mine.cost);
  const m = G.byId.get(id); steps(G, 200); assert.ok(m.done, 'engineer finished it'); assert.equal(eng.o.t, 'idle');
  assert.ok(!G.sees(1, m), 'enemy cannot see it');
  const tank = G.addUnit('m_t90', 1, x + 20, z, 0); quiet(tank); G.cmd(1, { k: 'move', ids: [tank.id], x: x - 20, z });
  for (let i = 0; i < 400 && m.alive; i++) G.step();
  assert.ok(!m.alive && tank.hp < tank.maxHp * .75, `tank hp ${tank.hp}`);
});

test('field works only come from engineers of the right side, mines are capped, and they cannot stack', () => {
  const G = game(), pl = G.players[0], eng = G.addUnit('c_engineer', 0, 20, 20, 0), dz = pl.units.find(u => u.def.role === 'builder'), rgr = G.addUnit('c_ranger', 0, 22, 20, 0);
  const [x, z] = spot(G, B.coalition_wire, 20, 30);
  assert.equal(G.cmd(0, { k: 'place', ids: [rgr.id], bid: 'coalition_wire', x, z }), false, 'a rifleman cannot');
  assert.equal(G.cmd(0, { k: 'build', ids: [dz.id], bid: 'coalition_mine', x, z }), false, 'a dozer does not lay mines');
  assert.equal(G.cmd(0, { k: 'place', ids: [eng.id], bid: 'coalition_bunker', x, z }), false, 'an engineer does not build bunkers');
  assert.equal(G.cmd(0, { k: 'place', ids: [eng.id], bid: 'meridian_pillbox', x, z }), false);
  assert.ok(G.cmd(0, { k: 'place', ids: [eng.id], bid: 'coalition_wire', x, z }));
  assert.equal(G.cmd(0, { k: 'place', ids: [eng.id], bid: 'coalition_wire', x, z }), false, 'not two in one spot');
  let n = 0; for (let i = 0; i < 20; i++) { const [mx, mz] = spot(G, B.coalition_mine, -30 + i * 4, -60); if (G.cmd(0, { k: 'place', ids: [eng.id], bid: 'coalition_mine', x: mx, z: mz })) n++; }
  assert.equal(n, B.coalition_mine.max, 'mine cap');
  assert.ok(!B.meridian_mine && !B.ashfall_mine, 'only the Coalition fields engineers');
});

test('wire slows enemy infantry and a vehicle driving over it flattens it', () => {
  const G = game(), [x, z] = spot(G, B.coalition_wire, -20, 20), w = G.addBld('coalition_wire', 0, x, z, true);
  const slow = G.addUnit('m_conscript', 1, x + 12, z, 0), free = G.addUnit('m_conscript', 1, x + 12, z + 30, 0); quiet(slow, free);
  G.cmd(1, { k: 'move', ids: [slow.id], x: x - 12, z }); G.cmd(1, { k: 'move', ids: [free.id], x: x - 12, z: z + 30 }); steps(G, 150);
  assert.ok(slow.x - (x - 12) > free.x - (x - 12) + 2, `wire held them back ${slow.x} vs ${free.x}`);
  const tk = G.addUnit('m_btr', 1, x + 12, z - 1, 0); quiet(tk); G.cmd(1, { k: 'move', ids: [tk.id], x: x - 14, z: z - 1 });
  for (let i = 0; i < 300 && w.alive; i++) G.step();
  assert.ok(!w.alive, 'crushed');
});

test('engineers sweep an area: enemy charges, wire and tank traps are found and cleared', () => {
  const G = game(), [x, z] = spot(G, B.ashfall_traps, 30, -30);
  const ied = G.addBld('ashfall_ied', 2, x + 7, z, true), wire = G.addBld('coalition_wire', 1, x, z + 7, true);
  const trap = G.addBld('ashfall_traps', 2, x, z, true), eng = G.addUnit('c_engineer', 0, x - 30, z, 0); quiet(eng);
  assert.equal(G.blk[G.M.cellOf(trap.x, trap.z)], 3, 'tank traps only stop vehicles');
  assert.ok(G.cmd(0, { k: 'sweep', ids: [eng.id], x, z }));
  steps(G, 30 * 40);
  assert.ok(!ied.alive && !wire.alive && !trap.alive, `left: ${[ied, wire, trap].filter(b => b.alive).map(b => b.def.id)}`);
  assert.equal(G.blk[G.M.cellOf(trap.x, trap.z)], 0, 'ground freed');
  assert.equal(eng.o.t, 'idle', 'done when the area is clear');
});

test('every builder can put up static defenses; towers and bunkers take a garrison', () => {
  for (const f of FS) { assert.ok(F[f].builds.includes('tower') && F[f].builds.includes('traps'), f); assert.ok(F[f].builds.includes('bunker') || F[f].builds.includes('pillbox'), f); }
  const G = game(), pl = G.players[0], dz = pl.units.find(u => u.def.role === 'builder');
  G.addBld('coalition_barracks', 0, ...spot(G, B.coalition_barracks, pl.sx, pl.sz + 30), true); steps(G, 1);
  const [x, z] = spot(G, B.coalition_tower, pl.sx + 20, pl.sz), id = G.cmd(0, { k: 'build', ids: [dz.id], bid: 'coalition_tower', x, z });
  assert.ok(id); const t = G.byId.get(id); for (let i = 0; i < 30 * 40 && !t.done; i++) G.step(); assert.ok(t.done, 'built');
  const sq = [0, 1, 2].map(i => G.addUnit('c_ranger', 0, t.x + 4 + i, t.z + 4, 0));
  G.cmd(0, { k: 'enter', ids: sq.map(u => u.id), tgt: t.id }); steps(G, 300);
  assert.equal(sq.filter(u => u.in === t.id).length, 2, 'two fit in a tower'); assert.equal(sq.find(u => u.in).garR, 1.35);
  const [bx, bz] = spot(G, B.coalition_bunker, pl.sx - 20, pl.sz), b = G.addBld('coalition_bunker', 0, bx, bz, true); steps(G, 1);
  assert.equal(G.capOf(b), 4);
});

test('an MG nest cuts down infantry and keeps firing on low power', () => {
  const G = game(), pl = G.players[0], [x, z] = spot(G, B.coalition_mgnest, -30, -10), mg = G.addBld('coalition_mgnest', 0, x, z, true);
  pl.use = 99; pl.lowPower = true; const foe = G.addUnit('m_conscript', 1, x + 14, z, 0); quiet(foe);
  for (let i = 0; i < 300 && foe.alive; i++) { G.step(); G.players[0].lowPower = true; }
  assert.ok(!foe.alive, 'killed');
});

test('Coalition bots use engineers and builders to fortify', () => {
  const G = createGame({ map: 'dustdevil', players: [0, 1].map(i => ({ f: 'coalition', gen: gensOf('coalition')[i], team: i, color: i, ai: 'hard' })), seed: 5, credits: 10000 });
  const seen = new Set(); for (let i = 0; i < 30 * 60 * 9 && !G.over; i++) { G.step(); if (i % 30 === 0) for (const b of G.ents) if (b.kind === 'bld' && b.p >= 0) seen.add(b.def.role); }
  for (const r of ['bunker', 'tower']) assert.ok(seen.has(r), r + ' built');
  assert.ok(['sandbag', 'wire', 'mgnest', 'mine'].some(r => seen.has(r)), 'engineers placed field works: ' + [...seen]);
});
