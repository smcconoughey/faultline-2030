import { F, U, B, POW, DIFF, costOf } from './data.js';
import { TAU } from './util.js';

const d2 = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);
const DMGPOW = { strike: 1, carpet: 1, dronestrike: 1, barrage: 1, firestorm: 1, scudstrike: 1 };

export function aiInit(G, pl) {
  const D = DIFF[pl.ai];
  pl.A = { wave: D.wave, lastWave: 0, tgt: null, capT: 20 + pl.i * 3, pwT: 0, gather: null, extra: 0 };
}

function findSpot(G, pl, def, cx, cz, r0, r1, margin = 1) {
  const rng = G.rng;
  for (let r = r0; r <= r1; r += 3) {
    const n = Math.max(8, Math.floor(r * 1.2)), a0 = rng() * TAU;
    for (let k = 0; k < n; k++) {
      const a = a0 + k / n * TAU, [x, z] = G.snapB(def, cx + Math.cos(a) * r, cz + Math.sin(a) * r);
      if (!G.canPlace(def, x, z, null, margin)) continue;
      let bad = false;
      for (const b of pl.blds) if (Math.abs(x - b.x) < b.r + def.r + 1 && z > b.z && z - b.z < b.r + def.r + 9) { bad = true; break; }
      if (!bad) return [x, z];
    }
  }
  return null;
}

function nearestEnemyBld(G, pl, x, z, only) {
  let best = null, bd = 1e9;
  for (const q of G.players) if (q.alive && q.team !== pl.team && (!only || q === only)) for (const b of q.blds) { if (b.def.role === 'derrick') continue; const d = Math.hypot(b.x - x, b.z - z); if (d < bd) { bd = d; best = b; } }
  return best;
}

export function aiStep(G, pl) {
  const A = pl.A, D = DIFF[pl.ai], f = F[pl.f], rng = G.rng, hq = pl.hq && pl.hq.alive ? pl.hq : null, base = hq || { x: pl.sx, z: pl.sz, r: 6 };
  const cmd = c => G.cmd(pl.i, c);
  const enemies = G.players.filter(q => q.alive && q.team !== pl.team); if (!enemies.length) return;
  if (!A.foe || !A.foe.alive) { A.foe = enemies.slice().sort((a, b) => Math.hypot(a.sx - pl.sx, a.sz - pl.sz) - Math.hypot(b.sx - pl.sx, b.sz - pl.sz))[rng() < .7 ? 0 : Math.floor(rng() * enemies.length)]; }
  const foe = A.foe, fdir = Math.atan2(foe.sz - pl.sz, foe.sx - pl.sx);
  if (!A.gather) { A.gather = { x: base.x + Math.cos(fdir) * 22, z: base.z + Math.sin(fdir) * 22 }; }

  const have = {}, sites = []; for (const b of pl.blds) { have[b.def.role] = (have[b.def.role] || 0) + 1; if (!b.done) sites.push(b); }
  const builders = [], haulers = [], army = [], jets = [];
  for (const e of pl.units) { const d = e.def; if (d.role === 'builder') builders.push(e); else if (d.role === 'hauler') haulers.push(e); else if (d.jet) jets.push(e); else if (d.w) army.push(e); }

  /* construction */
  for (const s of sites) if (!builders.some(e => e.o.tgt === s.id)) { const e = builders.find(e => e.o.t === 'idle' || e.o.t === 'move'); if (e) cmd({ k: 'work', ids: [e.id], tgt: s.id }); }
  const idle = builders.filter(e => e.o.t === 'idle');
  if (idle.length && sites.length < (D.prod > 1 ? 2 : 1)) {
    let want = null; const need = {};
    if (f.usesPower && pl.use + 1 >= pl.power && !sites.some(s => s.def.role === 'power')) want = 'power';
    if (!want) for (const r of f.bo) { need[r] = (need[r] || 0) + 1; if ((have[r] || 0) < need[r]) { want = r; break; } }
    if (!want && pl.credits > 3500 && A.extra < 8) { const opts = ['factory', 'turret', 'aa', 'barracks', f.usesPower ? 'airfield' : 'tech'].filter(r => (have[r] || 0) < (r === 'turret' || r === 'aa' ? 6 : 3)); if (opts.length) want = opts[Math.floor(rng() * opts.length)]; }
    if (want) {
      const def = B[pl.f + '_' + want];
      if (def.req && !have[def.req]) want = def.req;
      const dd = B[pl.f + '_' + want];
      if (dd && pl.credits >= costOf(pl, dd) && (!dd.req || pl.has[dd.req])) {
        let spot = null;
        if (want === 'depot') {
          const depots = pl.blds.filter(b => b.def.role === 'depot'); let bp = null, bs = 1e9;
          for (const p of G.piles) if (p.amt > 1500) { let s = Math.hypot(p.x - base.x, p.z - base.z); if (depots.some(b => Math.hypot(b.x - p.x, b.z - p.z) < 26)) s += 400; for (const q of enemies) if (Math.hypot(p.x - q.sx, p.z - q.sz) < 60) s += 300; if (s < bs) { bs = s; bp = p; } }
          if (bp) spot = findSpot(G, pl, dd, bp.x, bp.z, 10, 26);
        } else if (want === 'turret') spot = findSpot(G, pl, dd, base.x + Math.cos(fdir + (rng() - .5) * 1.6) * 26, base.z + Math.sin(fdir + (rng() - .5) * 1.6) * 26, 0, 16);
        else if (want === 'aa') spot = findSpot(G, pl, dd, base.x, base.z, 12, 30);
        if (!spot) spot = findSpot(G, pl, dd, base.x, base.z, 14, 60, want === 'airfield' ? 2 : 1);
        if (spot && cmd({ k: 'build', ids: [idle[0].id], bid: dd.id, x: spot[0], z: spot[1] }) && !f.bo.includes(want)) A.extra++;
      }
    }
  } else if (idle.length) { const b = pl.blds.find(b => b.done && b.hp < b.maxHp * .6 && !builders.some(e => e.o.tgt === b.id)); if (b) cmd({ k: 'work', ids: [idle[0].id], tgt: b.id }); }

  /* economy units */
  if (hq && hq.q.length < 2) {
    const qb = hq.q.filter(i => i.id === f.builder).length, qh = hq.q.filter(i => i.id === f.hauler).length;
    const depots = (have.depot || 0), wantH = Math.min(D.haul * Math.max(1, depots), 14), pilesLeft = G.piles.some(p => p.amt > 0);
    if (builders.length + qb < (G.t > 240 && D.prod >= 1 ? 2 : 1)) cmd({ k: 'train', b: hq.id, u: f.builder });
    else if (pilesLeft && haulers.length + qh < wantH && (depots || haulers.length < 2)) cmd({ k: 'train', b: hq.id, u: f.hauler });
  }
  if (!haulers.length && hq && !hq.q.length && pl.credits < U[f.hauler].cost && G.piles.some(p => p.amt > 0)) {
    const spare = pl.blds.find(b => b.done && ['tech', 'airfield', 'aa', 'turret'].includes(b.def.role)); if (spare) cmd({ k: 'sell', b: spare.id });
  }
  for (const e of haulers) if (e.o.t === 'idle' && G.piles.some(p => p.amt > 0)) cmd({ k: 'haul', ids: [e.id] });

  /* army production */
  const cap = D.armyCap + Math.floor(G.t / 150) * 2, enemyAir = enemies.some(q => q.units.some(e => e.def.fly && e.def.w)), reserve = sites.length ? 0 : 200;
  if (army.length + jets.length < cap) for (const b of pl.blds) {
    if (!b.done || b.q.length >= (D.prod > 1 ? 2 : 1) || b.def.role === 'hq') continue;
    const list = f.trains[b.def.role]; if (!list) continue;
    let best = null, bs = 0;
    for (const id of list) {
      const def = U[id], w = f.armyW[id]; if (!w || (def.req && !pl.has[def.req])) continue;
      if (def.jet && jets.filter(j => j.home === b.id).length + b.q.length >= 4) continue;
      let s = w * (def.tags.includes('aa') && enemyAir ? 2.2 : 1) / ((pl.cnt[id] || 0) + 1) * (.7 + rng() * .6);
      if (pl.credits < costOf(pl, def) + reserve) s *= .01;
      if (s > bs) { bs = s; best = def; }
    }
    if (best && pl.credits >= costOf(pl, best) + reserve) cmd({ k: 'train', b: b.id, u: best.id });
    if (!b.rally || (G.tick % 300 < 15)) b.rally = { x: A.gather.x + (rng() - .5) * 10, z: A.gather.z + (rng() - .5) * 10 };
  }

  /* defence */
  const al = pl.alert && G.t - pl.alert.t < 5 ? pl.alert : null;
  if (al && Math.hypot(al.x - base.x, al.z - base.z) < 80) {
    const ids = army.filter(e => e.aiS !== 'atk' && !e.tgt && (e.o.t === 'idle' || (e.o.t === 'move' && e.aiS !== 'cap')) && Math.hypot(e.x - al.x, e.z - al.z) > 10).map(e => e.id);
    if (ids.length) cmd({ k: 'move', ids, x: al.sx != null ? (al.x + al.sx) / 2 : al.x, z: al.sz != null ? (al.z + al.sz) / 2 : al.z, amove: true });
    const rj = jets.filter(j => j.st === 'park' && j.ammo === j.maxAmmo).map(j => j.id);
    if (rj.length) cmd({ k: 'move', ids: rj, x: al.sx != null ? al.sx : al.x, z: al.sz != null ? al.sz : al.z, amove: true });
  }

  /* attack waves */
  const defs = army.filter(e => e.aiS !== 'atk' && e.aiS !== 'cap'), atk = army.filter(e => e.aiS === 'atk');
  const foeArmy = A.foe ? A.foe.units.reduce((n, u) => n + (u.def.w ? 1 : 0), 0) : 99;
  if (G.t > D.first && ((defs.length >= A.wave && G.t - A.lastWave > D.gap) || (foeArmy < 4 && defs.length >= 5))) {
    A.lastWave = G.t; A.wave = Math.min(cap, A.wave + 2);
    for (const e of defs) { e.aiS = 'atk'; atk.push(e); }
    if (rng() < .35 && enemies.length > 1) A.foe = enemies[Math.floor(rng() * enemies.length)];
  }
  if (atk.length && (G.tick % 60 < 15)) {
    let cx = 0, cz = 0; for (const e of atk) { cx += e.x; cz += e.z; } cx /= atk.length; cz /= atk.length;
    const T = nearestEnemyBld(G, pl, cx, cz, A.foe) || nearestEnemyBld(G, pl, cx, cz);
    if (T) {
      A.tgt = { x: T.x, z: T.z, id: T.id };
      const lag = atk.filter(e => e.o.t === 'idle' && !e.tgt).map(e => e.id);
      if (lag.length) cmd({ k: 'move', ids: lag, x: T.x, z: T.z, amove: true });
      const rj = jets.filter(j => j.st === 'park' && j.ammo === j.maxAmmo);
      if (rj.length >= Math.min(2, jets.length)) cmd({ k: 'attack', ids: rj.map(j => j.id), tgt: T.id });
    }
  } else if (!atk.length) A.tgt = null;
  if (G.tick % 90 < 15) { const far = defs.filter(e => e.o.t === 'idle' && !e.tgt && Math.hypot(e.x - A.gather.x, e.z - A.gather.z) > 30).map(e => e.id); if (far.length) cmd({ k: 'move', ids: far, x: A.gather.x, z: A.gather.z, amove: true }); }

  /* derricks */
  if (G.t > A.capT) {
    A.capT = G.t + 15;
    const caps = army.filter(e => e.def.capt), busy = new Set(caps.filter(e => e.o.t === 'capture').map(e => e.o.tgt));
    let best = null, bd = 1e9;
    for (const b of G.ents) if (b.def.role === 'derrick' && b.team !== pl.team && !busy.has(b.id)) { const d = Math.hypot(b.x - base.x, b.z - base.z); if (d < bd) { bd = d; best = b; } }
    const e = best && caps.filter(e => e.aiS !== 'cap' || e.o.t === 'idle').sort((a, b) => d2(a, best) - d2(b, best))[0];
    if (e && busy.size < 2) { e.aiS = 'cap'; cmd({ k: 'capture', ids: [e.id], tgt: best.id }); }
  }

  /* generals powers */
  if (D.pw && G.t > A.pwT) {
    A.pwT = G.t + 4 + rng() * 6;
    for (const s of pl.pw) {
      if (s.cd > 0) continue; const P = POW[s.id]; let x = null, z = null;
      if (DMGPOW[s.id]) {
        let bs = 800;
        for (const q of enemies) for (const b of q.blds) {
          if (b.def.role === 'derrick' || !G.seenAt(pl.team, b.x, b.z) || rng() < .4) continue; let v = 0;
          G.near(b.x, b.z, P.r, t => { if (t.alive && t.team !== pl.team && t.p >= 0 && Math.hypot(t.x - b.x, t.z - b.z) < P.r) v += t.def.cost * (t.def.w && t.kind === 'bld' ? 1.6 : 1); });
          if (v > bs) { bs = v; x = b.x; z = b.z; }
        }
      } else if (s.id === 'recon') { x = foe.sx; z = foe.sz; }
      else if (s.id === 'repair') { for (const e of army) { if (e.hp > e.maxHp * .6) continue; let n = 0; G.near(e.x, e.z, P.r, t => { if (t.alive && t.p === pl.i && t.kind === 'unit' && t.hp < t.maxHp * .65) n++; }); if (n >= 4) { x = e.x; z = e.z; break; } } }
      else if (s.id === 'airdrop') { if (al) { x = al.x; z = al.z; } else if (A.tgt) { x = A.gather.x; z = A.gather.z; } }
      else if (s.id === 'blackout') { if (A.tgt && atk.length > 3) { x = A.tgt.x; z = A.tgt.z; } }
      else if (s.id === 'ambush') { const b = foe.blds.find(b => b.def.role === 'depot') || foe.hq; if (b && b.alive && G.t > D.first) { x = b.x + (rng() - .5) * 16; z = b.z + 12 + rng() * 8; } }
      else if (G.t > D.first) { const T = A.tgt || nearestEnemyBld(G, pl, base.x, base.z, foe); if (T) { x = T.x; z = T.z; } }
      if (x == null) continue;
      const before = G.nid;
      if (cmd({ k: 'power', id: s.id, x, z })) { for (const e of pl.units) if (e.id >= before && e.def.w) e.aiS = s.id === 'airdrop' ? undefined : 'atk'; break; }
    }
  }
}
