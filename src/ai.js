import { F, U, B, POW, DIFF, CHOICE, KIT, UPG, MARK_COST, hasReq, mayField, costOf, bldFor } from './data.js';
import { TAU, hyp } from './util.js';

const d2 = (a, b) => hyp(a.x - b.x, a.z - b.z);
const DMGPOW = { strike: 1, carpet: 1, dronestrike: 1, barrage: 1, firestorm: 1, scudstrike: 1, tomahawk: 1, dongfeng: 1, mortars: 1, heist: 1, mop: 1, hgv: 1, shahedwave: 1 };

export function aiInit(G, pl) {
  const D = DIFF[pl.ai];
  const f = F[pl.f], rng = G.rng, split = rng() < .5 ? 'heavy' : 'cyber', opts = CHOICE[pl.f].opts.filter(o => o.id !== 'safe');
  pl.A = { wave: D.wave, lastWave: 0, tgt: null, capT: 20 + pl.i * 3, pwT: 0, gather: null, extra: 0, misc: 30, bo: f.bos[Math.floor(rng() * f.bos.length)].map(r => (r === 'SPLIT' ? split : r)), pick: opts[Math.floor(rng() * opts.length)].id, first: D.first * (.5 + rng() * .5) };
}

/* Bases are laid out loose: a lane a tank can drive between any two buildings, and enough room between the important ones that one strike cannot take two. */
const KEY = ['hq', 'power', 'depot', 'factory', 'airfield', 'tech', 'super', 'intel', 'heavy', 'cyber', 'market', 'wolfbay', 'dropzone', 'relay', 'barracks'], GUN = ['turret', 'aa', 'pillbox', 'fb_cram', 'fb_tow', 'fb_radar', 'bunker', 'tower', 'traps'];
function findSpot(G, pl, def, cx, cz, r0, r1, margin = 1, loose = 1) {
  const rng = G.rng, key = KEY.includes(def.role), gun = GUN.includes(def.role);
  const gap = b => (margin === 0 ? 1 : (key && KEY.includes(b.def.role) ? 11 : gun || GUN.includes(b.def.role) ? 5 : 7) * loose);
  for (let r = r0; r <= r1; r += 3) {
    const n = Math.max(8, Math.floor(r * 1.2)), a0 = rng() * TAU;
    for (let k = 0; k < n; k++) {
      const a = a0 + k / n * TAU, [x, z] = G.snapB(def, cx + Math.cos(a) * r, cz + Math.sin(a) * r);
      if (!G.canPlace(def, x, z, null, margin)) continue;
      let bad = false;
      for (const b of pl.blds) if ((Math.abs(x - b.x) < b.r + def.r + 1 && z > b.z && z - b.z < b.r + def.r + 9) || hyp(x - b.x, z - b.z) < b.r + def.r + gap(b)) { bad = true; break; }
      if (!bad) return [x, z];
    }
  }
  return null;
}

function nearestEnemyBld(G, pl, x, z, only) {
  let best = null, bd = 1e9;
  for (const q of G.players) if (q.alive && q.team !== pl.team && (!only || q === only)) for (const b of q.blds) { if (b.def.role === 'derrick') continue; const d = hyp(b.x - x, b.z - z); if (d < bd) { bd = d; best = b; } }
  return best;
}

export function aiStep(G, pl) {
  const A = pl.A, D = DIFF[pl.ai], f = F[pl.f], rng = G.rng, hq = pl.hq && pl.hq.alive ? pl.hq : null, base = hq || { x: pl.sx, z: pl.sz, r: 6 };
  const cmd = c => G.cmd(pl.i, c);
  const enemies = G.players.filter(q => q.alive && q.team !== pl.team); if (!enemies.length) return;
  if (!A.foe || !A.foe.alive) { A.foe = enemies.slice().sort((a, b) => hyp(a.sx - pl.sx, a.sz - pl.sz) - hyp(b.sx - pl.sx, b.sz - pl.sz))[rng() < .7 ? 0 : Math.floor(rng() * enemies.length)]; }
  const foe = A.foe, fdir = Math.atan2(foe.sz - pl.sz, foe.sx - pl.sx);
  if (!A.gather) { A.gather = { x: base.x + Math.cos(fdir) * 22, z: base.z + Math.sin(fdir) * 22 }; }

  const have = {}, sites = []; for (const b of pl.blds) { const r = b.def.role.startsWith('fb_') ? 'turret' : b.def.role; have[r] = (have[r] || 0) + 1; if (!b.done) sites.push(b); }
  const builders = [], haulers = [], army = [], jets = [];
  const sup = [], home = [], autos = []; let nh = 0;
  for (const e of pl.units) { const d = e.def; if (e.in || d.auto) continue; if (d.role === 'builder') builders.push(e); else if (d.role === 'hauler') haulers.push(e); else if (d.auton) autos.push(e); else if (d.jet) jets.push(e); else if (d.income) (d.subv && ++nh > 3 ? sup : home).push(e); else if (d.sup || d.carry || (d.heal && !d.w)) sup.push(e); else if (d.w) army.push(e); }

  /* supply drops: send the nearest ground fighter to any crate that is down (or about to be) near our forces */
  if (G.crates && G.crates.length && !(A.crT > G.t)) {
    A.crT = G.t + 3; const reach = pl.ai === 'easy' ? 30 : pl.ai === 'medium' ? 45 : 60;
    for (const cr of G.crates) {
      if (cr.taken !== undefined || cr.land - G.t > 4) continue;
      let best = null, bd = reach; for (const e of army) { if (e.def.fly || e.def.auton) continue; const d = hyp(e.x - cr.x, e.z - cr.z); if (d < bd) { bd = d; best = e; } }
      if (best && !(best.o.t === 'move' && hyp(best.o.x - cr.x, best.o.z - cr.z) < 2)) cmd({ k: 'move', ids: [best.id], x: cr.x, z: cr.z });
    }
  }

  /* construction */
  /* Mending under fire can go on forever: a builder at it is free for better. */
  const mending = e => { const b = e.o.t === 'repair' && G.byId.get(e.o.tgt); return b && b.hitT > 0 && G.t - b.hitT < 5; };
  for (const s of sites) if (!builders.some(e => e.o.tgt === s.id)) { const e = builders.find(e => e.o.t === 'idle' || e.o.t === 'move' || mending(e)); if (e) cmd({ k: 'work', ids: [e.id], tgt: s.id }); }
  const idle = builders.filter(e => e.o.t === 'idle' || mending(e)); A.save = 0;
  if (idle.length && sites.length < (D.prod > 1 ? 2 : 1)) {
    let want = null; const need = {};
    if (!have.hq) want = 'hq';
    else if (f.usesPower && pl.use + 1 >= pl.power && !sites.some(s => s.def.role === 'power')) want = 'power';
    if (!want) for (const r of A.bo) { need[r] = (need[r] || 0) + 1; if ((have[r] || 0) < need[r]) { want = r; break; } }
    /* strategic buildings are saved for once the army can hold the line */
    if (!want && D.pw && !have.intel && G.t > 450 && army.length >= 8 && hasReq(pl, B[pl.f + '_intel'].req)) want = 'intel';
    if (!want && D.pw && !have.super && have.intel && G.t > 690 && army.length >= 12 && hasReq(pl, B[pl.f + '_super'].req)) want = 'super';
    if (!want && pl.credits > 2500 && A.extra < 10) { const late = f.builds.filter(r => !have[r] && !['ied', 'decoy', 'turret', 'aa', 'super', 'intel', 'bunker', 'tower', 'traps'].includes(r) && !(B[pl.f + '_' + r].excl && have[B[pl.f + '_' + r].excl])); const opts = late.length ? late : ['factory', 'turret', 'aa', 'barracks', f.usesPower ? 'airfield' : 'tech'].filter(r => (have[r] || 0) < (r === 'turret' || r === 'aa' ? 6 : 3)); if (opts.length) want = opts[Math.floor(rng() * opts.length)]; }
    if (!want && D.pw && !have.super && G.t > 600 && pl.credits > 6500 && army.length >= 10 && hasReq(pl, B[pl.f + '_super'].req)) want = 'super';
    if (want && B[pl.f + '_' + want].excl && have[B[pl.f + '_' + want].excl]) want = null;
    if (want) {
      const def = B[pl.f + '_' + want];
      for (let i = 0; i < 3; i++) { const q = B[pl.f + '_' + want].req; if (!q || [].concat(q).some(r => have[r])) break; want = [].concat(q)[0]; }
      const dd = bldFor(pl, want);
      if (dd && pl.credits < costOf(pl, dd) && hasReq(pl, dd.req)) A.save = costOf(pl, dd);
      if (dd && pl.credits >= costOf(pl, dd) && hasReq(pl, dd.req)) {
        let spot = null;
        if (want === 'depot') {
          const depots = pl.blds.filter(b => b.def.role === 'depot'); let bp = null, bs = 1e9;
          for (const p of G.piles) if (p.amt > 1500) { let s = hyp(p.x - base.x, p.z - base.z); if (depots.some(b => hyp(b.x - p.x, b.z - p.z) < 26)) s += 400; for (const q of enemies) if (hyp(p.x - q.sx, p.z - q.sz) < 60) s += 300; if (s < bs) { bs = s; bp = p; } }
          if (bp) spot = findSpot(G, pl, dd, bp.x, bp.z, 10, 26);
        } else if (want === 'turret') spot = findSpot(G, pl, dd, base.x + Math.cos(fdir + (rng() - .5) * 1.6) * 26, base.z + Math.sin(fdir + (rng() - .5) * 1.6) * 26, 0, 16);
        else if (want === 'aa') spot = findSpot(G, pl, dd, base.x, base.z, 12, 30);
        if (!spot) spot = findSpot(G, pl, dd, base.x, base.z, 16, 92, 2) || findSpot(G, pl, dd, base.x, base.z, 12, 70, 1, .45);
        if (spot && cmd({ k: 'build', ids: [idle[0].id], bid: dd.id, x: spot[0], z: spot[1] }) && !A.bo.includes(want)) A.extra++;
      }
    }
  } else { const e = idle.find(e => e.o.t === 'idle'), b = e && pl.blds.find(b => b.done && b.hp < b.maxHp * .6 && !builders.some(e => e.o.tgt === b.id)); if (b) cmd({ k: 'work', ids: [e.id], tgt: b.id }); }

  /* economy units */
  if (hq && hq.q.length < 2) {
    const qb = hq.q.filter(i => i.id === f.builder).length, qh = hq.q.filter(i => i.id === f.hauler).length;
    const depots = (have.depot || 0), wantH = Math.min(D.haul * Math.max(1, depots), 14), pilesLeft = G.piles.some(p => p.amt > 0);
    if (builders.length + qb < (D.prod > .7 && G.t > (D.prod >= 1 ? 55 + pl.i * 6 : 170) ? 2 : 1)) cmd({ k: 'train', b: hq.id, u: f.builder });
    else if (pilesLeft && haulers.length + qh < wantH && (depots || haulers.length < 2)) cmd({ k: 'train', b: hq.id, u: f.hauler });
  }
  if (!builders.length && hq && hq.done && !hq.q.length && pl.credits < costOf(pl, U[f.builder])) { const spare = pl.blds.find(b => b.done && ['aa', 'turret', 'relay', 'tech', 'airfield', 'power'].includes(b.def.role)); if (spare) cmd({ k: 'sell', b: spare.id }); }
  if (!haulers.length && hq && !hq.q.length && pl.credits < U[f.hauler].cost && G.piles.some(p => p.amt > 0)) {
    const spare = pl.blds.find(b => b.done && ['relay', 'tech', 'airfield', 'aa', 'turret'].includes(b.def.role)); if (spare) cmd({ k: 'sell', b: spare.id });
  }
  for (const e of haulers) if (e.o.t === 'idle' && G.piles.some(p => p.amt > 0)) cmd({ k: 'haul', ids: [e.id] });

  /* army production */
  const cap = D.armyCap + Math.floor(G.t / 150) * 2 + Math.min(16, Math.floor(Math.max(0, pl.credits - 4000) / 2500) * 2), enemyDrones = enemies.some(q => q.f === 'ashfall' || q.has.wolfbay), enemyAir = enemies.some(q => q.units.some(e => e.def.fly && e.def.w)), hot = pl.alert && G.t - pl.alert.t < 12, want$ = Math.max(A.save || 0, A.rsave || 0), reserve = want$ && (!hot || army.length >= 14) && army.length >= (pl.f === 'ashfall' ? Math.min(30, 12 + Math.floor(G.t / 40)) : Math.min(14, 4 + Math.floor(G.t / 100))) ? want$ : sites.length ? 0 : 200;
  if (army.length + jets.length < cap) for (const b of pl.blds) {
    if (!b.done || b.q.length >= (D.prod > 1 ? 2 : 1) || b.def.role === 'hq') continue;
    const list = f.trains[b.def.role]; if (!list) continue;
    let best = null, bs = 0, top = null, ts = 0;
    for (const id of list) {
      const def = U[id], w = f.armyW[id]; if (!w || !mayField(pl, def) || !hasReq(pl, def.req)) continue;
      if ((def.sup || def.income) && (pl.cnt[id] || 0) >= (def.income ? 3 + (def.subv && G.t > 420 ? 2 : 0) : 1 + (G.t > 480))) continue;   /* three specialists earn at home, later ones go out with the army */
      if (((def.heal && !def.w) || def.ghillie) && (pl.cnt[id] || 0) >= 1 + Math.floor(army.length / (def.ghillie ? 10 : 8))) continue;   /* medics and snipers support an army, they are not one */
      if (def.hpm && (!enemyDrones || G.t < 300)) continue;
      if (def.w && def.w.proj === 'tunnel' && (pl.cnt[id] || 0) >= 3) continue;
      if (def.bw && pl.bwUse + def.bw + pl.blds.reduce((n, x) => n + x.q.reduce((m, it) => m + (U[it.id].bw || 0), 0), 0) > pl.bwCap) continue;
      if (def.jet && jets.filter(j => j.home === b.id).length + autos.filter(j => j.home === b.id).length + b.q.length >= 4) continue;
      let s = w * (def.hpm ? 3 : 1) * (def.tags.includes('aa') && enemyAir ? 2.2 : 1) / ((pl.cnt[id] || 0) + 1) * (.7 + rng() * .6);
      s *= (def.req ? 1 + Math.min(2.5, G.t / 240) : 1) * (def.cost < 400 && !def.capt ? Math.max(.3, 1 - G.t / 800) : 1);
      if (def.cost < 250 && !def.capt && (pl.cnt[id] || 0) >= 4) continue;
      if (def.armor === 'inf' && def.cost < 350 && (pl.cnt[id] || 0) >= 6 + Math.floor(G.t / 100)) continue;
      if (s > ts) { ts = s; top = def; }
      if (pl.credits < costOf(pl, def) + reserve) s *= .01;
      if (s > bs) { bs = s; best = def; }
    }
    if (best && top && best !== top && costOf(pl, best) < costOf(pl, top) * .6 && army.length >= 6 && rng() < .75) best = null;
    if (best && pl.credits >= costOf(pl, best) + reserve) cmd({ k: 'train', b: b.id, u: best.id });
    if (!b.rally || (G.tick % 300 < 15)) b.rally = { x: A.gather.x + (rng() - .5) * 10, z: A.gather.z + (rng() - .5) * 10 };
  }

  /* commitments, upgrades, support units */
  if (G.t > A.misc) {
    A.misc = G.t + 6;
    const C = CHOICE[pl.f];
    if (hasReq(pl, C.req) && pl.chT <= G.t) {
      if (pl.f === 'meridian') { const want = pl.power - pl.use >= 3 && !pl.blds.some(b => b.def.role === 'power' && b.hp < b.maxHp * .5) ? 'oc' : 'safe'; if ((pl.ch || 'safe') !== want) cmd({ k: 'choose', id: want }); }
      else if (!pl.ch) cmd({ k: 'choose', id: A.pick });
    }
    const fb = pl.blds.find(b => b.done && b.def.ups && G.t - b.born > 20);
    if (fb && pl.credits > 700) { const n = k => pl.blds.filter(b => b.def.role === k).length, to = n('fb_tow') <= n('fb_cram') ? 'fb_tow' : n('fb_radar') < 1 ? 'fb_radar' : 'fb_cram'; cmd({ k: 'up', b: fb.id, to }); }
    if (pl.f === 'coalition' && pl.credits > 900) { const e = army.find(e => !e.kit && e.def.tags.includes('tank')) || army.find(e => !e.kit && e.def.paint && e.def.tags.includes('veh')); if (e) cmd({ k: 'kit', ids: [e.id], id: e.def.paint ? 'scout' : rng() < .7 ? 'aps' : 'fix' }); }
    const lead = army.filter(e => e.aiS === 'atk' && !e.def.fly), grp = lead.length >= 3 ? lead : army.filter(e => !e.def.fly);
    if (sup.length && grp.length) { let cx = 0, cz = 0; for (const e of grp) { cx += e.x; cz += e.z; } cx /= grp.length; cz /= grp.length; const ids = sup.filter(e => !e.hk && hyp(e.x - cx, e.z - cz) > 9).map(e => e.id); if (ids.length) cmd({ k: 'move', ids, x: cx - Math.cos(fdir) * 5, z: cz - Math.sin(fdir) * 5 }); }
    for (const e of autos) if (!e.ms || G.t > (e.msT || 0)) {
      e.msT = G.t + 50 + rng() * 30; const dep = foe.blds.find(b => b.def.role === 'depot') || foe.hq, tx = dep && dep.alive ? dep.x : foe.sx, tz = dep && dep.alive ? dep.z : foe.sz, a = e.def.auton, pw = a.includes('strike') && G.t > 420 && rng() < .55 ? foe.blds.find(b => b.def.role === 'power' && G.seenAt(pl.team, b.x, b.z)) || foe.hq : null, doc = a.includes('escort') && a.length > 1 && grp.length > 6 && rng() < .35 ? 'escort' : a[0];
      if (pw && pw.alive) { cmd({ k: 'mission', ids: [e.id], doc: 'strike', x: pw.x, z: pw.z }); continue; }
      if (doc === 'swarm') cmd({ k: 'mission', ids: [e.id], doc, x: foe.sx - Math.cos(fdir) * 34, z: foe.sz - Math.sin(fdir) * 34 });
      else if (doc === 'escort' && a[0] !== 'escort' || (a[0] === 'escort' && rng() < .5)) cmd({ k: 'mission', ids: [e.id], doc: 'escort', x: A.gather.x, z: A.gather.z });
      else cmd({ k: 'mission', ids: [e.id], doc: a.includes('raid') ? 'raid' : a[0], x: tx + (rng() - .5) * 14, z: tz + (rng() - .5) * 14 });
    }
    if (pl.f === 'coalition' && !pl.logi && pl.credits > 2600) cmd({ k: 'buy', id: 'logi' });
    if (D.pw && G.t >= MARK_COST.after) { const s = pl.pw.find(s => POW[s.id].mark && !pl.locked(s) && (s.mk || 1) < 3 && pl.rank >= (s.mk || 1) && pl.credits > MARK_COST[s.mk || 1] + 3000); if (s) cmd({ k: 'pmark', id: s.id }); }
    if (D.pw && army.length >= 10) { const opts = UPG[pl.f].filter(u => !pl.up[u.id] && !pl.researching(u.id) && pl.credits > u.cost + 1800 && pl.blds.some(b => b.done && !b.rs && b.def.role === u.bld)); if (opts.length) { const u = opts[Math.floor(rng() * opts.length)], b = pl.blds.find(b => b.done && !b.rs && b.def.role === u.bld); cmd({ k: 'upgrade', id: u.id, b: b.id }); } }
    if (D.pw) { let rb = null, rc = 1e9; for (const s of pl.pw) { const P = POW[s.id]; if (pl.res[s.id] || s.tier > pl.rank || pl.researching(s.id) || P.res >= rc) continue; const b = pl.blds.find(b => b.done && !b.rs && b.def.role === P.bld); if (b) { rb = { s, b }; rc = P.res; } }
      A.rsave = rb && army.length >= 8 ? rc + 300 : 0;
      if (rb && pl.credits >= rc + (army.length >= 8 ? 300 : 900)) { cmd({ k: 'research', id: rb.s.id, b: rb.b.id }); A.rsave = 0; } }
    if (pl.f === 'ashfall' && pl.credits > 700 && idle.length && sites.length === 0) { const n = r => pl.blds.filter(b => b.def.role === r).length, r = n('decoy') < 2 ? 'decoy' : n('ied') < 5 ? 'ied' : null; if (r) { const dd = B['ashfall_' + r], k = r === 'ied' ? 16 + rng() * 18 : 4, sp = findSpot(G, pl, dd, A.gather.x + Math.cos(fdir + (rng() - .5) * 1.4) * k, A.gather.z + Math.sin(fdir + (rng() - .5) * 1.4) * k, 0, 12, 0); if (sp) cmd({ k: 'build', ids: [idle[0].id], bid: dd.id, x: sp[0], z: sp[1] }); } }
    if (pl.f === 'ashfall' && G.rubble.length && idle.length && sites.length === 0) { const r = G.rubble.find(r => r.p === pl.i && F.ashfall.builds.includes(B[r.id].role) && pl.credits >= costOf(pl, B[r.id]) * .5 + 200 && hyp(r.x - base.x, r.z - base.z) < 90); if (r) cmd({ k: 'build', ids: [idle[0].id], bid: r.id, x: r.x, z: r.z }); }
    const near2 = (r, k) => findSpot(G, pl, B[pl.f + '_' + r], base.x + Math.cos(fdir + (rng() - .5) * .9) * k, base.z + Math.sin(fdir + (rng() - .5) * .9) * k, 0, 12, 0);
    const cnt = r => pl.blds.filter(b => b.def.role === r).length, canB = G.t > 200 && pl.credits > 900 && idle.length && sites.length === 0;
    if (pl.f === 'meridian') {
      if (canB && pl.has.tech && cnt('pillbox') < 2) { const sp = near2('pillbox', 26 + rng() * 8); if (sp) cmd({ k: 'build', ids: [idle[0].id], bid: 'meridian_pillbox', x: sp[0], z: sp[1] }); }
    }
    if (pl.f === 'ashfall') {
      const ts = pl.blds.filter(b => b.def.net).sort((p, q) => hyp(p.x - base.x, p.z - base.z) - hyp(q.x - base.x, q.z - base.z));
      if (canB && ts.length < 2) { const sp = near2('tunnel', ts.length ? hyp(foe.sx - pl.sx, foe.sz - pl.sz) * .42 : 12); if (sp) cmd({ k: 'build', ids: [idle[0].id], bid: 'ashfall_tunnel', x: sp[0], z: sp[1] }); }
      if (ts.length > 1 && ts[0].done && ts[1].done) {
        const t0 = ts[0], t1 = ts[ts.length - 1];
        if (G.usedIn(t1) > 0) cmd({ k: 'unload', b: t1.id });
        const ids = army.filter(e => e.aiS === 'atk' && e.def.armor === 'inf' && e.o.t !== 'enter' && hyp(e.x - t0.x, e.z - t0.z) < 28 && hyp(e.x - t1.x, e.z - t1.z) > 40).map(e => e.id);
        if (ids.length) cmd({ k: 'enter', ids, tgt: t0.id });
      }
    }
    /* static defenses on the approach: a bunker (Meridian has its pillbox), a lookout tower, then tank traps across the road in */
    if (canB && pl.has.barracks && idle[0].o.t === 'idle') {
      const r = f.builds.includes('bunker') && cnt('bunker') < 2 ? 'bunker' : cnt('tower') < 1 ? 'tower' : G.t > 300 && cnt('traps') < 3 ? 'traps' : null;
      if (r) { const sp = near2(r, r === 'traps' ? 32 + rng() * 6 : r === 'tower' ? 18 + rng() * 6 : 24 + rng() * 8); if (sp) cmd({ k: 'build', ids: [idle[0].id], bid: pl.f + '_' + r, x: sp[0], z: sp[1] }); }
    }
    /* engineers: clear any enemy mines and obstacles found near them, otherwise dig in the rally point and mine the ground in front of it */
    if (f.eng) {
      const engs = army.filter(e => e.def.eng && e.aiS !== 'cap' && e.o.t !== 'build' && e.o.t !== 'sweep' && e.o.t !== 'capture');
      for (const e of engs) {
        let T = null, bd = 40 * 40; G.near(e.x, e.z, 40, t => { if (t.alive && t.kind === 'bld' && t.p >= 0 && t.team !== pl.team && (t.def.mine || t.def.obst) && G.sees(pl.team, t)) { const d = (t.x - e.x) ** 2 + (t.z - e.z) ** 2; if (d < bd) { bd = d; T = t; } } });
        if (T) cmd({ k: 'sweep', ids: [e.id], x: T.x, z: T.z, r: 8 });
      }
      const home = engs.find(e => e.aiS !== 'atk' && e.o.t === 'idle' && hyp(e.x - A.gather.x, e.z - A.gather.z) < 30);
      if (home && G.t > 120 && army.length >= 4 && pl.credits > 450) {
        const near = r => pl.blds.filter(b => b.def.role === r && hyp(b.x - A.gather.x, b.z - A.gather.z) < 34).length;
        const ns = near('sandbag'), nm = pl.blds.filter(b => b.def.role === 'mine').length, r = ns < 1 ? 'sandbag' : near('mgnest') < 1 ? 'mgnest' : near('wire') < 1 ? 'wire' : nm < 4 ? 'mine' : ns < 2 ? 'sandbag' : near('wire') < 2 ? 'wire' : nm < 6 ? 'mine' : null;
        if (r) {
          const dd = B[pl.f + '_' + r], k = r === 'mine' ? 16 + rng() * 12 : r === 'wire' ? 11 : 6, a = fdir + (rng() - .5) * (r === 'mine' ? 1.2 : .8);
          const sp = findSpot(G, pl, dd, A.gather.x + Math.cos(a) * k, A.gather.z + Math.sin(a) * k, 0, 15, 0);
          if (sp && pl.credits >= costOf(pl, dd) + 350) cmd({ k: 'place', ids: [home.id], bid: dd.id, x: sp[0], z: sp[1] });
        }
      }
    }
    /* garrisons: own pillboxes first, then one strongpoint or building at a time around the base and the rally point, up to 40% of the infantry */
    {
      const capFree = army.filter(e => e.def.capt).length, inf = army.filter(e => e.aiS !== 'atk' && e.aiS !== 'cap' && e.def.armor === 'inf' && e.def.w && e.o.t !== 'enter' && e.o.t !== 'capture' && !(e.def.capt && capFree <= 2));
      let held = 0; for (const e of pl.units) { const c = e.in > 0 ? G.byId.get(e.in) : e.o.t === 'enter' ? G.byId.get(e.o.tgt) : null; if (c && c.def.civ) held++; }
      const send = (b, n) => { const us = inf.filter(e => !e.gz && d2(e, b) < 75).sort((p, q) => d2(p, b) - d2(q, b)).slice(0, n); for (const e of us) e.gz = 1; if (us.length) cmd({ k: 'enter', ids: us.map(e => e.id), tgt: b.id }); };
      for (const b of pl.blds) if (b.done && b.def.gar && G.usedIn(b) < G.capOf(b)) send(b, G.capOf(b) - G.usedIn(b));
      const quota = Math.min(D.pw ? 10 : 4, Math.floor((inf.length + held) * .4)) - held;
      if (quota > 0 && G.t > 90) {
        let best = null, bs = -1e9;
        for (const c of G.ents) {
          if (!c.def.civ || !c.alive || !(c.occ < 0 || c.occ === pl.i) || G.capOf(c) - G.usedIn(c) <= 0) continue;
          const db = hyp(c.x - base.x, c.z - base.z), dg = hyp(c.x - A.gather.x, c.z - A.gather.z); if (Math.min(db, dg) > 75) continue;
          const s = (c.def.id === 'civ_fort' ? 60 : c.def.tall ? 25 : 0) + ((c.x - base.x) * Math.cos(fdir) + (c.z - base.z) * Math.sin(fdir)) / (db + 1) * 30 - dg * .6 + (c.occ === pl.i ? 20 : 0) + G.gy(c.x, c.z) * 3;
          if (s > bs) { bs = s; best = c; }
        }
        if (best) send(best, Math.min(quota, G.capOf(best) - G.usedIn(best), 3));
      }
      for (const e of inf) e.gz = 0;
    }
    const stray = home.filter(e => hyp(e.x - base.x, e.z - base.z) > 30 && e.o.t === 'idle').map(e => e.id); if (stray.length) cmd({ k: 'move', ids: stray, x: base.x - Math.cos(fdir) * 12, z: base.z - Math.sin(fdir) * 12 });
  }

  /* defence */
  const al = pl.alert && G.t - pl.alert.t < 5 ? pl.alert : null;
  if (al && hyp(al.x - base.x, al.z - base.z) < 80) {
    const ids = army.filter(e => e.aiS !== 'atk' && !e.tgt && (e.o.t === 'idle' || (e.o.t === 'move' && e.aiS !== 'cap')) && hyp(e.x - al.x, e.z - al.z) > 10).map(e => e.id);
    if (ids.length) cmd({ k: 'move', ids, x: al.sx != null ? (al.x + al.sx) / 2 : al.x, z: al.sz != null ? (al.z + al.sz) / 2 : al.z, amove: true });
    const rj = jets.filter(j => j.st === 'park' && j.ammo === j.maxAmmo).map(j => j.id);
    if (rj.length) cmd({ k: 'move', ids: rj, x: al.sx != null ? al.sx : al.x, z: al.sz != null ? al.sz : al.z, amove: true });
  }

  /* a wave that is away while the base itself is being overrun comes home */
  if (al && G.t - (A.recT || -99) > 60 && hyp(al.x - base.x, al.z - base.z) < 45) {
    const away = army.filter(e => e.aiS === 'atk' && !e.def.fly && hyp(e.x - base.x, e.z - base.z) > 70); let homeV = 0, foeV = 0;
    for (const e of army) if (e.aiS !== 'atk' && hyp(e.x - base.x, e.z - base.z) < 60) homeV += e.def.cost;
    G.near(al.x, al.z, 40, t => { if (t.alive && t.kind === 'unit' && t.team !== pl.team && t.p >= 0 && t.def.w && G.sees(pl.team, t)) foeV += t.def.cost; });
    if (away.length >= 3 && foeV > homeV * 1.5 && foeV > 2500) { A.recT = G.t; A.lastWave = G.t; for (const e of away) e.aiS = null; cmd({ k: 'move', ids: away.map(e => e.id), x: al.x, z: al.z, amove: true }); }
  }
  /* attack waves */
  const defs = army.filter(e => e.aiS !== 'atk' && e.aiS !== 'cap' && e.aiS !== 'fix'), atk = army.filter(e => e.aiS === 'atk');
  const foeArmy = A.foe ? A.foe.units.reduce((n, u) => n + (u.def.w ? 1 : 0), 0) : 99;
  let defV = 0, defT = 0; for (const e of defs) { defV += e.def.cost; if (e.def.req) defT += e.def.cost; }
  if (A.waveV == null) A.waveV = 2600 * D.wave / 12;
  const strained = pl.strain.band >= 1, ready = defV + defT * .6 >= A.waveV || army.length + jets.length >= cap - 1 || strained;
  if (G.t > A.first && ((defs.length >= (strained ? Math.min(A.wave, 10) : A.wave) && ready && G.t - A.lastWave > D.gap * (strained ? .6 : 1)) || (foeArmy < 4 && defs.length >= 5))) {
    A.lastWave = G.t; A.wave = Math.min(cap, 20, A.wave + 2); A.waveV = Math.min(A.waveV + 1500 * D.wave / 12, 16000);
    const go = defs.filter(e => e.hp > e.maxHp * .6 || e.def.cost < 400); for (const e of go) { e.aiS = 'atk'; atk.push(e); }
    A.launchV = atk.reduce((n, e) => n + e.def.cost, 0); A.launchN = atk.length;
    if (rng() < .35 && enemies.length > 1) A.foe = enemies[Math.floor(rng() * enemies.length)];
  }
  if (atk.length && G.tick % 60 === 0) {
    /* survival: a beaten wave falls back to regroup, and hurt expensive units leave the fight to repair at base */
    const curV = atk.reduce((n, e) => n + e.def.cost * e.hp / e.maxHp, 0), home = { x: base.x + Math.cos(fdir) * 10, z: base.z + Math.sin(fdir) * 10 };
    const back = curV < (A.launchV || 0) * .35 && !hot ? atk : atk.filter(e => e.def.cost >= 500 && e.hp < e.maxHp * .3);
    if (back.length) { for (const e of back) e.aiS = 'fix'; cmd({ k: 'move', ids: back.map(e => e.id), x: home.x, z: home.z }); if (back === atk) { A.lastWave = G.t; A.retreats = (A.retreats || 0) + 1; } }
    for (const e of army) if (e.aiS === 'fix' && e.hp > e.maxHp * .85) e.aiS = null;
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
  if (G.tick % 90 < 15) { const far = defs.filter(e => e.o.t === 'idle' && !e.tgt && hyp(e.x - A.gather.x, e.z - A.gather.z) > 30).map(e => e.id); if (far.length) cmd({ k: 'move', ids: far, x: A.gather.x, z: A.gather.z, amove: true }); }

  /* derricks */
  if (G.t > A.capT) {
    A.capT = G.t + 15;
    const caps = army.filter(e => e.def.capt), busy = new Set(caps.filter(e => e.o.t === 'capture').map(e => e.o.tgt));
    let best = null, bd = 1e9;
    for (const b of G.ents) if (b.def.role === 'derrick' && b.team !== pl.team && !busy.has(b.id)) { const d = hyp(b.x - base.x, b.z - base.z); if (d < bd) { bd = d; best = b; } }
    const e = best && caps.filter(e => e.aiS !== 'cap' || e.o.t === 'idle').sort((a, b) => d2(a, best) - d2(b, best))[0];
    if (e && busy.size < (G.vp ? 3 : 2)) { e.aiS = 'cap'; cmd({ k: 'capture', ids: [e.id], tgt: best.id }); }
  }

  /* generals powers */
  if (D.pw && G.t > A.pwT) {
    A.pwT = G.t + 4 + rng() * 6;
    for (const s of pl.pw) {
      if (s.cd > 0 || pl.locked(s)) continue; const P = POW[s.id]; let x = null, z = null;
      if (s.id === 'harm' || s.id === 'decoysalvo') {
        /* HARM goes where the most air defense and C-RAM is; the decoy salvo goes onto C-RAM just before something that C-RAM would stop */
        if (s.id === 'decoysalvo' && !pl.pw.some(q => (q.id === 'mortars' || q.id === 'scudstrike') && q.cd <= 6 && !pl.locked(q)) && !army.some(e => e.aiS === 'atk' && e.def.tags.includes('arty'))) continue;
        let bs = s.id === 'harm' ? 1.5 : .5;
        for (const q of enemies) for (const b of q.blds) {
          if (!b.done || !G.seenAt(pl.team, b.x, b.z)) continue; const bd = b.def, own = s.id === 'harm' ? (bd.pd || (bd.w && bd.w.aa && bd.w.ag === false) ? 1 : bd.cbr ? .5 : 0) : bd.pd ? 1 : 0; if (!own) continue;
          let v = 0; G.near(b.x, b.z, P.r, t => { if (t.alive && t.kind === 'bld' && t.team !== pl.team && t.p >= 0 && t.done && hyp(t.x - b.x, t.z - b.z) < P.r) { const td = t.def; v += td.pd ? 1 : s.id === 'harm' && td.w && td.w.aa && td.w.ag === false ? 1 : s.id === 'harm' && td.cbr ? .5 : 0; } });
          if (v > bs) { bs = v; x = b.x; z = b.z; }
        }
        if (x != null && s.id === 'decoysalvo') { A.chain = { x, z, until: G.t + 10 }; A.pwT = G.t + 2.5; }
      }
      else if (s.id === 'heist') { const b = foe.blds.find(b => (b.def.role === 'depot' || b.def.role === 'hq') && G.seenAt(pl.team, b.x, b.z)); if (b) { x = b.x; z = b.z; } }
      else if (s.id === 'terror') { let bs = 0; for (const q of enemies) for (const b of q.blds) { if (!G.canTurn(b, pl.team)) continue; const v = b.def.cost * (b.def.w ? 1.3 : 1) * b.hp / b.maxHp; if (v > bs) { bs = v; x = b.x; z = b.z; } } }
      else if ((s.id === 'mortars' || s.id === 'scudstrike') && A.chain && A.chain.until > G.t) { x = A.chain.x; z = A.chain.z; A.chain = null; }
      else if (DMGPOW[s.id]) {
        let bs = 800;
        for (const q of enemies) for (const b of q.blds) {
          if (b.def.role === 'derrick' || !G.seenAt(pl.team, b.x, b.z) || rng() < .4) continue; let v = 0;
          G.near(b.x, b.z, P.r, t => { if (t.alive && t.team !== pl.team && t.p >= 0 && hyp(t.x - b.x, t.z - b.z) < P.r) v += t.def.cost * (t.def.w && t.kind === 'bld' ? 1.6 : 1); });
          if (v > bs) { bs = v; x = b.x; z = b.z; }
        }
      } else if (s.id === 'recon') { x = foe.sx; z = foe.sz; }
      else if (s.id === 'repair') { for (const e of army) { if (e.hp > e.maxHp * .6) continue; let n = 0; G.near(e.x, e.z, P.r, t => { if (t.alive && t.p === pl.i && t.kind === 'unit' && t.hp < t.maxHp * .65) n++; }); if (n >= 3) { x = e.x; z = e.z; break; } } }
      else if (s.id === 'airdrop') { if (al) { x = al.x; z = al.z; } else if (A.tgt) { x = A.gather.x; z = A.gather.z; } }
      else if (s.id === 'blackout') { if (A.tgt && atk.length > 3) { x = A.tgt.x; z = A.tgt.z; } }
      else if (s.id === 'airlift' || s.id === 'scraprun') { x = base.x; z = base.z; }
      else if (s.id === 'ewjam') { if (al) { x = al.sx != null ? al.sx : al.x; z = al.sz != null ? al.sz : al.z; } else if (A.tgt && atk.length > 3) { x = A.tgt.x; z = A.tgt.z; } }
      else if (s.id === 'decoys') { x = A.gather.x + Math.cos(fdir) * 14; z = A.gather.z + Math.sin(fdir) * 14; }
      else if (s.id === 'ambush') { const b = foe.blds.find(b => b.def.role === 'depot') || foe.hq; if (b && b.alive && G.t > A.first * .6) { x = b.x + (rng() - .5) * 16; z = b.z + 12 + rng() * 8; } }
      else if (G.t > A.first * .6) { const T = A.tgt || nearestEnemyBld(G, pl, base.x, base.z, foe); if (T) { x = T.x; z = T.z; } }
      if (x == null) continue;
      const before = G.nid;
      if (cmd({ k: 'power', id: s.id, x, z })) { for (const e of pl.units) if (e.id >= before && e.def.w) e.aiS = s.id === 'airdrop' ? undefined : 'atk'; break; }
      else if (s.id === 'decoysalvo') A.chain = null;
    }
  }
}
