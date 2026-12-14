// headless bot-vs-bot run: node tools/simrun.mjs <map> <minutes> [difficulty]
import { createGame } from '../src/sim.js';
import { MAPS, mapById } from '../src/maps.js';
import { gensOf } from '../src/data.js';
const [id = 'dustdevil', mins = '10', diff = 'hard'] = process.argv.slice(2), def = mapById(id), fs = ['coalition', 'meridian', 'ashfall'];
const players = Array.from({ length: def.players }, (_, i) => ({ f: fs[i % 3], gen: gensOf(fs[i % 3])[i % 3], team: def.teams ? def.teams[i] : i, color: i, ai: diff }));
const t0 = Date.now(), G = createGame({ map: id, players, seed: 3, credits: 10000 });
let worst = 0;
for (let i = 0; i < +mins * 60 * 30 && !G.over; i++) {
  const a = performance.now(); G.step(); worst = Math.max(worst, performance.now() - a);
  if (i % (60 * 30) === 0) { console.log(`t=${(G.t / 60).toFixed(0)}m ents=${G.ents.length} worst=${worst.toFixed(1)}ms`, G.players.map(p => `${p.f.slice(0, 3)}${p.alive ? '' : 'X'} $${p.credits} u${p.units.length} b${p.blds.length} k${p.stats.kills} e${p.stats.earned} h${p.units.filter(u => u.def.role === 'hauler').length}`).join(' | ')); worst = 0; }
}
console.log('over', G.over, 'winTeam', G.winTeam, 'simT', (G.t / 60).toFixed(1), 'wall', ((Date.now() - t0) / 1000).toFixed(1) + 's');
