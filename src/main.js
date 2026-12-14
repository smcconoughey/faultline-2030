import { createRenderer } from './render.js';
import { createGame, DT } from './sim.js';
import { createUI } from './ui.js';
import { setMuted } from './audio.js';
import { MAPS } from './maps.js';
import { gensOf } from './data.js';

const qs = new URLSearchParams(location.search), host = document.getElementById('game');
let saved = null; try { saved = localStorage.getItem('fl_gfx'); } catch (e) { }
const R = createRenderer(host, qs.get('q') || saved || 'high');
let G = null, cfg = null, paused = false, speed = 1, acc = 0, last = performance.now();
let demo = null, demoCut = 0, demoFx = null, demoN = 0;
const noDemo = window.__noLoop || qs.has('nodemo');

/* bot match behind the menus */
function startDemo() {
  if (noDemo) return;
  const maps = MAPS.filter(m => m.players <= 4), def = maps[demoN++ % maps.length], fs = ['coalition', 'meridian', 'ashfall'];
  const players = Array.from({ length: def.players }, (_, i) => { const f = fs[(i + demoN) % 3]; return { f, gen: gensOf(f)[i % 3], team: 100 + i, color: i, ai: 'hard', start: i }; });
  demo = createGame({ map: def.id, players, credits: 14000, fog: false, seed: 11 + demoN, local: 0, spectate: true }, R.hooks);
  setMuted(true); R.setGame(demo, 0, true); demoCut = 0; demoFx = { x: demo.players[0].sx, z: demo.players[0].sz }; R.cam.x = demoFx.x; R.cam.z = demoFx.z; R.cam.dist = 92; acc = 0;
}
function stepDemo(dt) {
  if (demo.over || demo.t > 1500) { startDemo(); return; }
  acc += dt * (demo.t < 150 ? 5 : 1); let n = 0; while (acc >= DT && n < 6) { demo.step(); acc -= DT; n++; } if (n === 6) acc = 0;
  if ((demoCut -= dt) <= 0) {
    demoCut = 9; let best = null, bs = 0;
    for (const e of demo.ents) if (e.kind === 'unit' && demo.t - e.fireT < 2) { let c = 0; demo.near(e.x, e.z, 22, o => { if (demo.t - o.fireT < 2) c++; }); if (c > bs) { bs = c; best = e; } }
    if (best) demoFx = { x: best.x, z: best.z }; else { const p = demo.players[Math.floor(demo.t / 9) % demo.players.length]; demoFx = { x: p.sx, z: p.sz }; }
  }
  const k = 1 - Math.exp(-dt * .8); R.cam.x += (demoFx.x - R.cam.x) * k; R.cam.z += (demoFx.z - R.cam.z) * k; R.cam.yaw += dt * .025;
  R.frame(acc / DT, dt);
}


const app = {
  start(c, q) {
    if (q && q !== R.quality) { R.setQuality(q); try { localStorage.setItem('fl_gfx', q); } catch (e) { } }
    demo = null; setMuted(false); R.cam.yaw = 0; cfg = c; G = createGame(c, R.hooks); R.setGame(G, c.local || 0, !!c.spectate); ui.bind(G, c.local || 0, !!c.spectate); paused = false; acc = 0; last = performance.now();
  },
  restart() { if (cfg) app.start({ ...cfg, seed: cfg.seed + 1 }); },
  stop() { G = null; paused = false; ui.unbind(); startDemo(); },
  setPaused(p) { paused = p; }, setSpeed(v) { speed = v; },
};
const ui = createUI(R, app);

function frame(now) {
  const dt = Math.min(.1, (now - last) / 1000); last = now;
  if (G) {
    if (!paused) { acc += dt * speed; let n = 0; while (acc >= DT && n < 6) { G.step(); acc -= DT; n++; } if (n === 6) acc = 0; }
    R.frame(paused ? 1 : acc / DT, paused ? 0 : dt); ui.frame(dt, paused);
  } else if (demo) stepDemo(dt);
  if (!window.__noLoop) requestAnimationFrame(frame);
}
Object.assign(window, { __start: (c, q) => app.start(c, q), __G: () => G, __R: R, __ui: ui, __step: n => { for (let i = 0; i < n && G; i++) G.step(); }, __render: (dt = 1 / 30) => { R.frame(1, dt); ui.frame(dt, false); } });
if (!window.__noLoop) requestAnimationFrame(frame);
startDemo();
