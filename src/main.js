import { createRenderer } from './render.js';
import { createGame, DT } from './sim.js';
import { createUI } from './ui.js';
import { setMuted } from './audio.js';
import { MAPS } from './maps.js';
import { gensOf } from './data.js';
import { createNet } from './net.js';

const qs = new URLSearchParams(location.search), host = document.getElementById('game');
let saved = null; try { saved = localStorage.getItem('fl_gfx'); } catch (e) { }
/* graphics crash recovery. fl_live is set while the game is open and cleared when the page closes normally, so if it is
   still set on load the last session died with the page (a GPU driver reset or a hard crash): come back one quality step
   lower. A lost WebGL context does the same immediately (see onLost below). */
const LOWER = { high: 'medium', medium: 'low', low: 'low' };
let crashed = null, safe = false;
try {
  if (qs.has('safe')) { if (qs.get('safe') === '0') localStorage.removeItem('fl_safe'); else localStorage.setItem('fl_safe', '1'); }
  if (localStorage.getItem('fl_live') && !qs.get('q')) { const was = saved || 'high'; if (was !== 'low') { saved = LOWER[was]; localStorage.setItem('fl_gfx', saved); crashed = was; } else if (!localStorage.getItem('fl_safe')) { localStorage.setItem('fl_safe', '1'); crashed = 'safe'; } }
  safe = !!localStorage.getItem('fl_safe');
  localStorage.setItem('fl_live', '1');
} catch (e) { }
const live = on => { try { if (on) localStorage.setItem('fl_live', '1'); else localStorage.removeItem('fl_live'); } catch (e) { } };
addEventListener('pagehide', () => live(false)); addEventListener('pageshow', () => live(true));
let R;
/* safe mode (?safe=1, or automatically after a crash while already on Low): Low quality, no MSAA, no rendered portraits,
   no bot battle behind the menus, 30 fps, no blurred or endlessly animated HUD effects. ?safe=0 turns it off. */
if (safe) { const st = document.createElement('style'); st.textContent = '*{backdrop-filter:none!important;-webkit-backdrop-filter:none!important;animation-iteration-count:1!important}'; document.head.appendChild(st); }
try { R = createRenderer(host, safe ? 'low' : qs.get('q') || saved || 'high', safe); }
catch (e) { const l = document.getElementById('load'); l.textContent = 'Faultline needs WebGL, which this browser or device has switched off.'; l.style.display = 'flex'; throw e; }
let G = null, cfg = null, paused = false, speed = 1, acc = 0, last = performance.now();
let demo = null, demoCut = 0, demoFx = null, demoN = 0;
const noDemo = window.__noLoop || qs.has('nodemo') || safe;

/* bot match behind the menus */
function startDemo() {
  if (noDemo) return;
  const maps = MAPS.filter(m => m.players <= 4 && !m.old), def = maps[demoN++ % maps.length], fs = ['coalition', 'meridian', 'ashfall'];
  const players = Array.from({ length: def.players }, (_, i) => { const f = fs[(i + demoN) % 3]; return { f, gen: gensOf(f)[i % 3], team: 100 + i, color: i, ai: 'hard', start: i }; });
  demo = createGame({ map: def.id, players, credits: 14000, fog: false, drops: true, seed: 11 + demoN, local: 0, spectate: true }, R.hooks);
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


/* lockstep multiplayer: commands are scheduled DELAY turns ahead and a turn runs only when every human's input for it has arrived */
const TURN = 3, DELAY = 2;
let mp = null;
function mpBegin(c) {
  const humans = new Set(); c.players.forEach((p, i) => { if (!p.ai) humans.add(i); });
  mp = { humans, me: c.spectate ? -1 : c.local, piOf: new Map(), inp: new Map(), out: [], drops: new Map(), hashes: new Map(), pend: new Map(), last: new Map(), sent: -1, done: -1, wait: 0, bad: false };
  if (net.role === 'host') c.players.forEach((p, i) => { if (p.net) mp.piOf.set(p.net, i); });
}
function mpHash(T, h) {
  const mine = mp.hashes.get(T);
  if (mine === undefined) { if (!mp.pend.has(T)) mp.pend.set(T, []); mp.pend.get(T).push(h); }
  else if (mine !== h && !mp.bad) { mp.bad = true; ui.note('Out of sync with another player. The match may no longer agree between computers.', 'warn'); }
}
function mpStore(m) {
  if (!mp || !Number.isInteger(m.t) || !Array.isArray(m.c) || m.c.length > 80) return;
  let row = mp.inp.get(m.t); if (!row) mp.inp.set(m.t, row = new Map());
  row.set(m.p, m.c); mp.last.set(m.p, m.t); if (Array.isArray(m.h)) mpHash(m.h[0], m.h[1]);
}
function mpEnd(text) {
  for (const T of [...mp.inp.keys()].sort((a, b) => a - b)) { const c = mp.inp.get(T).get(mp.me); if (c) for (const x of c) G.cmd(mp.me, x); }
  for (const x of mp.out) G.cmd(mp.me, x);
  for (const pi of mp.humans) if (pi !== mp.me) G.setAI(pi, 'medium');
  mp = null; net.leave(); if (text) ui.note(text, 'warn');
}
function mpTurn() {
  const T = G.tick / TURN;
  if (mp.sent !== T) {
    mp.sent = T;
    if (T % 20 === 0) { const h = G.hash(); mp.hashes.set(T, h); mp.hashes.delete(T - 200); for (const o of mp.pend.get(T) || []) mpHash(T, o); mp.pend.delete(T); }
    if (mp.me >= 0 && mp.humans.has(mp.me)) {
      const m = { k: 'in', t: T + DELAY, p: mp.me, c: mp.out }; if (T % 20 === 0) m.h = [T, mp.hashes.get(T)];
      mp.out = []; mpStore(m); if (net.role === 'host') net.all(m); else net.send(0, m);
    }
  }
  const dr = mp.drops.get(T);
  if (dr) { for (const pi of dr) if (mp.humans.delete(pi)) { G.setAI(pi, 'medium'); ui.note(G.players[pi].name + ' disconnected. A bot has taken over.', 'warn'); } mp.drops.delete(T); }
  if (net.role === 'host' && !net.peers.size) { mpEnd(); return true; }
  if (T < DELAY) return true;
  const row = mp.inp.get(T);
  for (const pi of mp.humans) if (!row || !row.has(pi)) return false;
  for (const pi of [...mp.humans].sort((a, b) => a - b)) for (const c of row.get(pi)) G.cmd(pi, c);
  mp.inp.delete(T); return true;
}
const net = createNet({
  open: id => ui.netEvent('open', id),
  close: id => {
    if (mp && G) {
      if (id === 0) mpEnd('Lost the connection to the host. Bots have taken over the other players.');
      else { const pi = mp.piOf.get(id); if (pi !== undefined && mp.humans.has(pi)) { const m = { k: 'drop', p: pi, t: Math.max((mp.last.get(pi) ?? DELAY - 1) + 1, DELAY) }; mp.drops.set(m.t, [...(mp.drops.get(m.t) || []), pi]); net.all(m); } }
    }
    ui.netEvent('close', id);
  },
  msg: (id, m) => {
    if (m.k === 'in') { if (!mp) return; if (net.role === 'host') { const pi = mp.piOf.get(id); if (pi === undefined) return; m.p = pi; mpStore(m); net.all(m, id); } else if (id === 0) mpStore(m); }
    else if (m.k === 'drop') { if (mp && id === 0 && Number.isInteger(m.t)) mp.drops.set(m.t, [...(mp.drops.get(m.t) || []), m.p]); }
    else if (m.k === 'start') { if (id === 0 && net.role === 'guest') ui.netStart(m.cfg); }
    else ui.netMsg(id, m);
  },
});

const app = {
  net, mp: () => !!mp,
  queue(c) { if (mp.out.length < 80) mp.out.push(c); return true; },
  startNet(c) { app.start(c, null, true); },
  start(c, q, online) {
    if (q && !safe && q !== R.quality) { R.setQuality(q); try { localStorage.setItem('fl_gfx', q); } catch (e) { } }
    demo = null; setMuted(false); R.cam.yaw = 0; cfg = c; mp = null; if (online) mpBegin(c); else net.leave(); speed = online ? 1 : speed; G = createGame(c, R.hooks); R.setGame(G, c.local || 0, !!c.spectate); ui.bind(G, c.local || 0, !!c.spectate); paused = false; acc = 0; last = performance.now();
  },
  restart() { if (cfg && !mp) app.start({ ...cfg, seed: cfg.seed + 1 }); },
  stop() { G = null; paused = false; mp = null; net.leave(); ui.unbind(); startDemo(); },
  setPaused(p) { paused = p && !mp; }, setSpeed(v) { if (!mp) speed = v; },
};
const ui = createUI(R, app);
if (crashed) {
  const d = document.createElement('div'); d.id = 'gfxnote';
  d.style.cssText = 'position:fixed;top:14px;left:50%;transform:translateX(-50%);z-index:60;max-width:620px;padding:10px 16px;background:rgba(10,14,20,.94);border:1px solid #ffd040;color:#e8e4d8;font:13px/1.45 system-ui;cursor:pointer';
  d.textContent = crashed === 'safe' ? 'The last session ended unexpectedly on Low, so Faultline is now in safe mode (no anti-aliasing, 30 fps, no menu battle). Add ?safe=0 to the address to turn it off. Click to dismiss.' : `The last session ended unexpectedly, so graphics are now on ${saved.toUpperCase()} (was ${crashed.toUpperCase()}). You can change this in the skirmish options. Click to dismiss.`;
  d.onclick = () => d.remove(); document.body.appendChild(d); setTimeout(() => d.remove(), 20000);
}
R.onLost = () => {
  const q = LOWER[R.quality] || 'low'; try { localStorage.setItem('fl_gfx', q); } catch (e) { } live(false);
  if (G && !mp) paused = true;
  const l = document.getElementById('load'); l.style.display = 'flex'; l.style.flexDirection = 'column'; l.style.gap = '18px'; l.style.textAlign = 'center'; l.style.padding = '0 10%';
  l.innerHTML = `<div>The graphics driver stopped responding</div><div style="letter-spacing:.05em;text-transform:none;font-size:14px;max-width:560px;line-height:1.5">Faultline stopped drawing so your computer can recover. Graphics quality has been lowered to <b>${q}</b> for next time.${mp ? ' The online match keeps running until you reload.' : ''}</div><button style="font:inherit;letter-spacing:.2em;padding:10px 26px;cursor:pointer">Reload</button>`;
  l.querySelector('button').onclick = () => location.reload();
};

/* frame cap: 60 fps in a match, 30 behind the menus. On a 144-240 Hz screen an uncapped loop keeps the GPU pinned at
   full load for no visible gain, and sustained full load is what tips a shaky graphics driver over */
function frame(now) {
  if (!window.__noLoop && now - last < (G && !safe ? 1000 / 60 : 1000 / 30) - 2) { requestAnimationFrame(frame); return; }
  const dt = Math.min(.1, (now - last) / 1000); last = now;
  if (G) {
    if (!paused) {
      acc += dt * speed; let n = 0, held = false;
      while (acc >= DT && n < 6) {
        if (mp && G.tick % TURN === 0 && mp.done !== G.tick) { if (!mpTurn()) { held = true; break; } if (mp) mp.done = G.tick; }
        G.step(); acc -= DT; n++;
      }
      if (n === 6 && !mp) acc = 0; if (held) acc = Math.min(acc, DT);
      if (mp) { mp.wait = held ? mp.wait + dt : 0; ui.netWait(mp.wait > 1.5 ? [...mp.humans].filter(pi => !(mp.inp.get(G.tick / TURN) || new Map()).has(pi)).map(pi => G.players[pi].name) : null); }
    }
    R.frame(paused ? 1 : acc / DT, paused ? 0 : dt); ui.frame(dt, paused);
  } else if (demo && !R.lost) stepDemo(dt);
  if (!window.__noLoop) requestAnimationFrame(frame);
}
Object.assign(window, { __start: (c, q) => app.start(c, q), __mp: () => mp, __q: c => (mp ? app.queue(c) : false), __G: () => G, __R: R, __ui: ui, __step: n => { for (let i = 0; i < n && G; i++) G.step(); }, __render: (dt = 1 / 30) => { R.frame(1, dt); ui.frame(dt, false); } });
if (!window.__noLoop) requestAnimationFrame(frame);
addEventListener('pagehide', () => net.leave());
startDemo();
