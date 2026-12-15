// Barracks medics and snipers: node --test tools/test/medic-sniper.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGame } from '../../src/sim.js';
import { mapById } from '../../src/maps.js';
import { F, U, gensOf } from '../../src/data.js';

const FS = ['coalition', 'meridian', 'ashfall'], PRE = { coalition: 'c', meridian: 'm', ashfall: 'a' };
function game(map = 'crossroads') {
  const def = mapById(map);
  const players = Array.from({ length: def.players }, (_, i) => { const f = FS[i % 3]; return { f, gen: gensOf(f)[0], team: def.teams ? def.teams[i] : i, color: i, ai: null }; });
  const G = createGame({ map, players, seed: 1, credits: 10000, fog: false });
  G.step(); return G;
}
const steps = (G, n) => { for (let i = 0; i < n && !G.over; i++) G.step(); };
/* a spot well away from any base, so base repair auras stay out of it */
const field = G => ({ x: 0, z: 0 });
const civ = (G, type) => G.ents.find(e => e.def.civ && e.def.id === 'civ_' + type);
const hurt = (G, u, k = .4) => { u.hp = u.maxHp * k; u.hitT = G.t; };

test('every faction trains a medic and a sniper at the barracks', () => {
  for (const f of FS) {
    const med = U[PRE[f] + '_medic'], snp = U[PRE[f] + '_sniper'], rifle = U[F[f].trains.barracks[0]];
    assert.ok(F[f].trains.barracks.includes(med.id) && F[f].trains.barracks.includes(snp.id), f);
    assert.ok(F[f].armyW[med.id] > 0 && F[f].armyW[snp.id] > 0, f + ' bots know them');
    assert.ok(!med.w && med.heal.tag === 'inf' && med.armor === 'inf', f + ' medic is unarmed and heals infantry');
    assert.ok(snp.w.range > rifle.w.range * 1.5 && snp.w.dmg > rifle.w.dmg * 5 && snp.w.reload > rifle.w.reload * 5, f + ' sniper: long, hard, slow');
    assert.ok(snp.sight >= snp.w.range && snp.hp < rifle.hp, f + ' sniper sees its own range and is fragile');
  }
});

test('a medic heals wounded infantry nearby, but not vehicles, enemies or itself', () => {
  const G = game(), { x, z } = field(G);
  const med = G.addUnit('c_medic', 0, x, z, 0), inf = G.addUnit('c_ranger', 0, x + 3, z, 0), far = G.addUnit('c_ranger', 0, x + 20, z, 0);
  const car = G.addUnit('c_humvee', 0, x - 4, z, 0), foe = G.addUnit('m_conscript', 1, x, z + 3, 0);
  for (const u of [med, inf, far, car, foe]) { hurt(G, u); u.cd = 1e9; }   /* nobody shoots */
  const foeHp = foe.hp;
  steps(G, 120);
  assert.ok(inf.hp > inf.maxHp * .5, `ranger healed to ${inf.hp}`);
  assert.equal(far.hp, far.maxHp * .4, 'out of reach');
  assert.equal(car.hp, car.maxHp * .4, 'vehicles are the engineer\'s job');
  assert.equal(med.hp, med.maxHp * .4, 'medics do not heal themselves');
  assert.ok(foe.hp <= foeHp, 'enemies get nothing');
});

test('a medic can garrison a building and treats the squad inside', () => {
  const G = game(), b = civ(G, 'apt') || civ(G, 'house'), x = b.x + b.r + 3, z = b.z + b.r + 3;
  const med = G.addUnit('m_medic', 1, x, z, 0), inf = G.addUnit('m_conscript', 1, x + 1, z, 0);
  assert.ok(G.cmd(1, { k: 'enter', ids: [med.id, inf.id], tgt: b.id }));
  steps(G, 300);
  assert.ok(med.in === b.id && inf.in === b.id, 'both inside');
  hurt(G, inf); steps(G, 90);
  assert.ok(inf.hp > inf.maxHp * .5, `garrison healed to ${inf.hp}`);
});

test('a medic riding in a Humvee treats the other riders', () => {
  const G = game('dustdevil'), hq = G.players[0].blds[0], x = hq.x, z = hq.z + hq.r + 14;
  const hv = G.addUnit('c_humvee', 0, x, z, 0), med = G.addUnit('c_medic', 0, x + 3, z + 2, 0), inf = G.addUnit('c_ranger', 0, x + 4, z + 2, 0);
  assert.ok(G.cmd(0, { k: 'enter', ids: [med.id, inf.id], tgt: hv.id })); steps(G, 150);
  assert.ok(med.in === hv.id && inf.in === hv.id);
  hurt(G, inf); hurt(G, hv); steps(G, 60);
  assert.ok(inf.hp > inf.maxHp * .45, `rider healed to ${inf.hp}`);
  assert.equal(hv.hp, hv.maxHp * .4, 'not the truck');
});

test('a sniper stays hidden while still, shows itself when it fires or moves, and outranges riflemen', () => {
  const G = game(), { x, z } = field(G);
  const snp = G.addUnit('a_sniper', 2, x, z, 0), foe = G.addUnit('c_engineer', 0, x + 26, z, 0), team0 = G.players[0].team;
  snp.fireT = -9; assert.ok(!G.sees(team0, snp), 'hidden when still');
  let fired = false; for (let i = 0; i < 300 && foe.alive; i++) { G.step(); if (snp.fireT > 0 && !fired) { fired = true; assert.ok(G.sees(team0, snp), 'seen right after firing'); } }
  assert.ok(fired, 'sniper fired'); assert.ok(!foe.alive || foe.hp < foe.maxHp * .5, 'and hit hard');
  assert.ok(snp.alive && snp.hp === snp.maxHp, 'rifleman never got in range');
  steps(G, 160); assert.ok(!G.sees(team0, snp), 'hidden again once it settles');
  G.cmd(2, { k: 'move', ids: [snp.id], x: x - 10, z }); steps(G, 15); assert.ok(G.sees(team0, snp), 'seen on the move');
});

test('a bot match with medics and snipers is deterministic', () => {
  const run = () => {
    const def = mapById('dustdevil'), players = Array.from({ length: def.players }, (_, i) => { const f = FS[i % 3]; return { f, gen: gensOf(f)[0], team: i, color: i, ai: 'hard' }; });
    const G = createGame({ map: 'dustdevil', players, seed: 7, credits: 10000, fog: true });
    for (const p of G.players) { const b = p.blds[0]; G.addUnit(PRE[p.f] + '_medic', p.i, b.x + b.r + 4, b.z, 0); G.addUnit(PRE[p.f] + '_sniper', p.i, b.x + b.r + 5, b.z, 0); }
    steps(G, 30 * 240);
    return G.ents.filter(e => e.alive).map(e => `${e.id}:${e.def.id}:${e.hp.toFixed(3)}:${e.x.toFixed(3)}`).join('|');
  };
  assert.equal(run(), run());
});

test('a medic revives infantry that falls nearby, keeping its rank, then needs time to recover', () => {
  const G = game(), { x, z } = field(G);
  const med = G.addUnit('c_medic', 0, x, z, 0), a = G.addUnit('c_ranger', 0, x + 4, z, 0), b = G.addUnit('c_ranger', 0, x + 5, z, 0);
  a.vet = 2; a.maxHp = Math.round(a.maxHp * 1.3); a.hp = a.maxHp; steps(G, 1);   /* unit lists refresh on the next tick */
  G.kill(a, null); assert.ok(!a.alive && G.downed.length === 1 && med.revT > G.t);
  G.kill(b, null); assert.equal(G.downed.length, 1, 'one revive per cooldown');
  steps(G, 30 * 5);
  const back = G.players[0].units.find(u => u.alive && u.def.id === 'c_ranger' && u.revived);
  assert.ok(back, 'back on their feet'); assert.equal(back.vet, 2, 'kept rank'); assert.ok(back.hp < back.maxHp * .5);
  assert.equal(G.downed.length, 0);
});

test('no revive without a medic in reach, or if the medic dies first', () => {
  const G = game(), { x, z } = field(G);
  const med = G.addUnit('m_medic', 1, x, z, 0), far = G.addUnit('m_conscript', 1, x + 30, z, 0), near = G.addUnit('m_conscript', 1, x + 3, z, 0); steps(G, 1);
  G.kill(far, null); assert.equal(G.downed.length, 0);
  G.kill(near, null); assert.equal(G.downed.length, 1); G.kill(med, null);
  steps(G, 30 * 5); assert.ok(!G.players[1].units.some(u => u.alive && u.revived));
});

test('medics treat the badly wounded twice as fast', () => {
  const G = game(), { x, z } = field(G);
  G.addUnit('a_medic', 2, x, z, 0); const bad = G.addUnit('a_militia', 2, x + 2, z, 0), ok = G.addUnit('a_militia', 2, x - 2, z, 0);
  for (const u of [bad, ok]) u.cd = 1e9; hurt(G, bad, .1); hurt(G, ok, .6);
  steps(G, 30);
  assert.ok(bad.hp - bad.maxHp * .1 > (ok.hp - ok.maxHp * .6) * 1.8, `${bad.hp} ${ok.hp}`);
});

test('a sniper\'s first shot from hiding hits double, pins infantry and marks the target', () => {
  const G = game(), { x, z } = field(G);
  const snp = G.addUnit('c_sniper', 0, x, z, 0), t1 = G.addUnit('m_kornet', 1, x + 25, z, 0), team0 = G.players[0].team;
  t1.maxHp = t1.hp = 1000; t1.cd = 0;
  for (let i = 0; i < 120 && snp.fireT <= 0; i++) G.step();
  const first = 1000 - t1.hp; assert.ok(first >= U.c_sniper.w.dmg * 1.9, `ambush hit ${first}`);
  assert.ok(t1.pinT > G.t && t1.cd > 2, 'pinned'); assert.ok(t1.pT[team0] > G.t + 9, 'marked');
  const hp1 = t1.hp; for (let i = 0; i < 200 && t1.hp === hp1; i++) G.step();
  assert.ok(hp1 - t1.hp < first * .6, 'follow-up shots are plain');
});
