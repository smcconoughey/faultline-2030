// Pace report for one bot match in the browser sim; the twin of rust/examples/pace.rs.
// node tools/pace.mjs [map] [level] [minutes] [seed] [f0,f1]
import { createGame } from '../src/sim.js';
import { gensOf } from '../src/data.js';
const [map = 'dustdevil', level = 'hard', mins = 30, seed = 1, fs = 'c,m'] = process.argv.slice(2);
const F = fs.split(',').map(s => ({ c: 'coalition', m: 'meridian', a: 'ashfall' })[s[0]]);
const G = createGame({ map, players: F.map((f, i) => ({ f, gen: gensOf(f)[0], team: i, color: i, ai: level })), seed: +seed, credits: 5000 });
const P = G.players.map(pl => ({ f: pl.f, bo: [], b2: null, unit1: null, wave1: null, rank1: null, rank2: null, army: [], credits: [], units: [], earned: [], trip: [], e: 0, last: 5000, trips: 0, paid: 0, hs: 0 }));
const ms = []; let acc = 0, n = 0, worst = 0, slow = 0;
while (!G.over && G.tick < mins * 1800) {
  const t0 = performance.now(); G.step(); const dt = performance.now() - t0; acc += dt; n++; worst = Math.max(worst, dt); if (dt > 1000 / 30) slow++;
  for (const pl of G.players) { const r = P[pl.i]; r.e += Math.max(0, pl.credits - r.last); r.last = pl.credits; }
  for (const pl of G.players) for (const u of pl.units) if (u.def.role === 'hauler') { const r = P[pl.i]; if (u.wasC > 0 && !u.carry) { r.trips++; r.paid += u.wasC; } u.wasC = u.carry || 0; if (G.tick % 30 === 0) r.hs++; }
  for (const e of G.ev) if (e.k === 'rank') P[e.p]['rank' + e.rank] ??= Math.round(G.t);
  G.ev.length = 0;
  const secs = Math.round(G.t);
  if (G.tick % 60 === 0) for (const pl of G.players) {
    const r = P[pl.i];
    for (const b of pl.blds) if (!b.seenP && b.def.role && b.def.role !== 'hq' && b.def.role !== 'derrick') { b.seenP = 1; if (r.bo.length < 7) r.bo.push(b.def.role + '@' + secs); }
    if (pl.units.filter(u => u.def.role === 'builder').length > 1) r.b2 ??= secs;
    if (pl.units.some(u => !u.def.role && u.def.w)) r.unit1 ??= secs;
    if (pl.A && pl.A.lastWave > 0) r.wave1 ??= Math.round(pl.A.lastWave);
  }
  if (G.tick % 4500 === 0) { ms.push(+(acc / n).toFixed(2)); acc = n = 0; for (const pl of G.players) { const r = P[pl.i]; let v = 0; for (const u of pl.units) if (!u.def.role && u.def.w) v += u.def.cost; r.army.push(v); r.credits.push(Math.round(pl.credits)); r.units.push(pl.units.length); r.earned.push(Math.round(r.e)); r.trip.push([r.trips, r.paid, r.hs]); } }
}
for (const r of P) { delete r.e; delete r.last; delete r.trips; delete r.paid; delete r.hs; }
console.log(JSON.stringify({ map, seed: +seed, end: +(G.t / 60).toFixed(1), over: G.over, win: G.over && G.winTeam >= 0 ? G.players.find(p => p.team === G.winTeam).f : null, msPerTick: ms, worstMs: +worst.toFixed(1), slowTicks: slow, P }));
