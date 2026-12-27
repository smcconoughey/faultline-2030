/* Career: what carries over between matches. Command level and title, medals, contracts, win streak and records,
   kept in localStorage on this computer only. Nothing here touches the simulation, so multiplayer games stay in step. */
import { F, DIFF } from './data.js';
import { MAPS, mapById } from './maps.js';

const KEY = 'fl_career';

/* level n needs 600 * n * (n + 1) / 2 career XP in total: 600 for level 2, 1,800 for level 3, 3,600 for level 4 ... */
export const xpFor = lv => 300 * lv * (lv - 1);
export const levelOf = xp => { let lv = 1; while (xp >= xpFor(lv + 1)) lv++; return lv; };
const TITLES = [[1, 'Recruit'], [2, 'Private'], [3, 'Corporal'], [4, 'Sergeant'], [6, 'Staff Sergeant'], [8, 'Lieutenant'], [10, 'Captain'], [13, 'Major'], [16, 'Lieutenant Colonel'], [19, 'Colonel'], [23, 'Brigadier'], [27, 'Major General'], [32, 'General'], [40, 'General of the Army']];
export const titleOf = lv => { let t = TITLES[0][1]; for (const [l, n] of TITLES) if (lv >= l) t = n; return t; };
/* insignia: chevrons up to sergeant, bars for lieutenant and captain, leaves and eagles for field officers, stars for generals */
export function insignia(lv) {
  const g = (d, w = 24) => `<svg viewBox="0 0 ${w} 24" class="ins" aria-hidden="true">${d}</svg>`, ch = (y, c = 'currentColor') => `<path d="M3 ${y + 6}l9-6 9 6v3l-9-6-9 6z" fill="${c}"/>`;
  const star = (x, y, r = 4.6) => { let d = ''; for (let i = 0; i < 10; i++) { const a = -Math.PI / 2 + i * Math.PI / 5, rr = i % 2 ? r * .42 : r; d += (i ? 'L' : 'M') + (x + Math.cos(a) * rr).toFixed(2) + ' ' + (y + Math.sin(a) * rr).toFixed(2); } return `<path d="${d}z" fill="#ffd040"/>`; };
  if (lv < 2) return g('<circle cx="12" cy="12" r="3.5" fill="none" stroke="currentColor" stroke-width="2"/>');
  if (lv < 8) { const n = lv < 3 ? 1 : lv < 4 ? 2 : 3; let d = ''; for (let i = 0; i < n; i++) d += ch(3 + i * 6); if (lv >= 6) d += '<path d="M5 20q7 3 14 0" stroke="currentColor" stroke-width="2.4" fill="none"/>'; return g(d); }
  if (lv < 13) return g(lv < 10 ? '<rect x="9" y="3" width="6" height="18" rx="1" fill="#ffd040"/>' : '<rect x="4" y="3" width="6" height="18" rx="1" fill="#ffd040"/><rect x="14" y="3" width="6" height="18" rx="1" fill="#ffd040"/>');
  if (lv < 23) return g(`<path d="M12 2c4 4 8 5 8 10s-4 9-8 10c-4-1-8-5-8-10s4-6 8-10z" fill="${lv < 19 ? '#d8dee6' : '#ffd040'}"/><path d="M12 6v14" stroke="#0006" stroke-width="1.2"/>`);
  const n = lv < 27 ? 1 : lv < 32 ? 2 : lv < 40 ? 3 : 4, w = 12 * n; let d = ''; for (let i = 0; i < n; i++) d += star(6 + i * 12, 12, 5.2); return g(d, w);
}

/* medals: earned during a match (live) or at its end */
export const MEDALS = {
  firstblood: { name: 'First Blood', desc: 'Score the first kill of the match.', ic: '🩸' },
  multikill: { name: 'Multi Kill', desc: 'Destroy 6 enemies within 4 seconds.', ic: '💥' },
  rampage: { name: 'Rampage', desc: 'Destroy 12 enemies within 4 seconds.', ic: '🔥' },
  tankbuster: { name: 'Tank Buster', desc: 'Destroy 20 enemy vehicles in one match.', ic: '🎯' },
  skyguard: { name: 'Sky Guard', desc: 'Shoot down 8 aircraft in one match.', ic: '✈' },
  wrecker: { name: 'Wrecking Crew', desc: 'Raze 12 enemy buildings in one match.', ic: '🏚' },
  hero: { name: 'Hero of the Line', desc: 'Raise a unit to Heroic.', ic: '★' },
  ace: { name: 'Living Legend', desc: 'One unit scores 25 kills.', ic: '🎖' },
  scavenger: { name: 'Scavenger', desc: 'Open 3 supply crates in one match.', ic: '📦' },
  tycoon: { name: 'Tycoon', desc: 'Earn $40,000 in one match.', ic: '💰' },
  fortress: { name: 'Fortress', desc: 'Win without losing a building.', ic: '🛡' },
  blitz: { name: 'Blitzkrieg', desc: 'Win in under 12 minutes.', ic: '⚡' },
  giantslayer: { name: 'Giant Slayer', desc: 'Win against a Brutal bot.', ic: '🗡' },
  survivor: { name: 'Iron Will', desc: 'Win after losing your headquarters.', ic: '⚙' },
};

/* contracts: three standing orders that carry across matches and pay career XP when done */
const CON = [
  { id: 'kills', t: n => `Destroy ${n} enemy units`, n: [60, 120, 200], xp: n => n * 8 },
  { id: 'veh', t: n => `Destroy ${n} enemy vehicles`, n: [25, 50], xp: n => n * 24 },
  { id: 'inf', t: n => `Take out ${n} enemy infantry`, n: [50, 100], xp: n => n * 10 },
  { id: 'air', t: n => `Shoot down ${n} aircraft`, n: [8, 15], xp: n => n * 60 },
  { id: 'bld', t: n => `Raze ${n} enemy buildings`, n: [12, 25], xp: n => n * 50 },
  { id: 'crates', t: n => `Open ${n} supply crates`, n: [3, 6, 10], xp: n => n * 150 },
  { id: 'promo', t: n => `Promote ${n} units in the field`, n: [15, 30], xp: n => n * 35 },
  { id: 'heroic', t: n => (n > 1 ? `Raise ${n} units to Heroic` : 'Raise a unit to Heroic'), n: [1, 3], xp: n => 500 + n * 300 },
  { id: 'derrick', t: n => `Capture ${n} oil derricks`, n: [6, 12], xp: n => n * 70 },
  { id: 'win', t: () => 'Win a match', n: [1], xp: () => 600 },
  { id: 'wins', t: n => `Win ${n} matches`, n: [3, 5], xp: n => n * 400 },
  { id: 'winf', t: (n, a) => `Win a match as the ${F[a].name}`, n: [1], arg: () => pick(Object.keys(F)), xp: () => 900 },
  { id: 'winmap', t: (n, a) => `Win on ${mapById(a).name}`, n: [1], arg: () => pick(MAPS.filter(m => m.players <= 4 && !m.old)).id, xp: () => 900 },
  { id: 'winhard', t: () => 'Beat a Hard or Brutal bot', n: [1], xp: () => 1200 },
  { id: 'blitz', t: () => 'Win in under 15 minutes', n: [1], xp: () => 1000 },
  { id: 'fortress', t: () => 'Win without losing a building', n: [1], xp: () => 1400 },
];
const pick = a => a[Math.floor(Math.random() * a.length)];
function newContract(skip) {
  const pool = CON.filter(c => !skip.includes(c.id)), c = pick(pool), n = pick(c.n), arg = c.arg ? c.arg() : undefined;
  return { id: c.id, goal: n, arg, have: 0 };
}
export const contractText = c => { const d = CON.find(x => x.id === c.id); return d ? d.t(c.goal, c.arg) : c.id; };
export const contractXp = c => { const d = CON.find(x => x.id === c.id); return d ? d.xp(c.goal) : 0; };

export function load() {
  let c = null; try { c = JSON.parse(localStorage.getItem(KEY) || 'null'); } catch (e) { }
  c = Object.assign({ xp: 0, played: 0, wins: 0, losses: 0, streak: 0, bestStreak: 0, medals: {}, byF: {}, maps: {}, totals: {}, best: {}, contracts: [] }, c || {});
  refill(c); return c;
}
export function save(c) { try { localStorage.setItem(KEY, JSON.stringify(c)); } catch (e) { } }
export function refill(c) { c.contracts = c.contracts.filter(k => CON.some(d => d.id === k.id) && !k.done); while (c.contracts.length < 3) c.contracts.push(newContract(c.contracts.map(k => k.id))); }

/* per-match tracker: fed by sim events and a few samples, turned into a score, medals and career XP at the end */
/* letter grade from the result, how fast the score came and how well trades went */
export function gradeOf(win, score, mins, dealt, lost) {
  const pm = score / Math.max(4, mins), kd = (dealt + 1) / (lost + 1);
  let p = (win ? 40 : 0) + Math.min(35, pm / 30) + Math.min(25, kd * 10);
  return p >= 85 ? 'S' : p >= 70 ? 'A' : p >= 55 ? 'B' : p >= 40 ? 'C' : 'D';
}
export function tracker(G, me, career) {
  const pl = G.players[me], T = {
    kills: 0, veh: 0, inf: 0, air: 0, bld: 0, value: 0, crates: 0, promo: 0, heroic: 0, derrick: 0, recent: [], best: 0, units: new Map(),
    medals: [], hist: G.players.map(() => []), lostHq: false, firstBlood: -1, done: false, lostV: 0, lostN: 0, lostB: 0, moments: [],
  };
  const has = id => T.medals.includes(id);
  /* returns { medal } / { contract } announcements the HUD should show */
  T.award = id => { if (has(id)) return null; T.medals.push(id); return { medal: id }; };
  T.bump = (id, n, out, arg) => { for (const c of career.contracts) if (!c.done && c.id === id && (c.arg === undefined || c.arg === arg)) { c.have = Math.min(c.goal, c.have + n); if (c.have >= c.goal) { c.done = true; out.push({ contract: c }); } } };
  /* battle moments for the after-action timeline: first blood, kill bursts, medals, heroes, crates, a lost headquarters */
  const moment = (t, k, text) => { if (T.moments.length < 60) T.moments.push({ t, k, text }); };
  T.event = (ev, now) => {
    const out = T.event1(ev, now);
    for (const a of out) if (a.medal && !['firstblood', 'multikill', 'rampage', 'hero', 'scavenger'].includes(a.medal)) moment(now, 'medal', MEDALS[a.medal].name); else if (a.multi) moment(now, 'multi', a.multi + '-kill burst'); else if (a.contract) moment(now, 'con', 'Contract done');
    if (ev.k === 'kill' && T.firstBlood === ev.p && !T.fbT) { T.fbT = 1; moment(now, 'fb', ev.p === me ? 'First blood' : 'First blood to ' + G.players[ev.p].name); }
    else if (ev.k === 'promo' && ev.p === me && ev.vet === 3) moment(now, 'hero', 'Heroic: ' + ev.name);
    else if (ev.k === 'crate' && ev.p === me) moment(now, 'crate', 'Supply crate');
    else if (ev.k === 'lost' && ev.p === me && ev.role === 'hq') moment(now, 'hq', 'Headquarters lost');
    return out;
  };
  T.event1 = (ev, now) => {
    const out = [];
    if (ev.k === 'kill') {
      if (T.firstBlood < 0) { T.firstBlood = ev.p; if (ev.p === me) { const a = T.award('firstblood'); if (a) out.push(a); } }
      if (ev.v === me && ev.p !== me) { if (ev.vk === 'bld') T.lostB++; else { T.lostN++; T.lostV += ev.cost; } }
      if (ev.p !== me) return out;
      if (ev.vk === 'bld') { T.bld++; T.value += ev.cost * 1.5; T.bump('bld', 1, out); if (T.bld === 12) { const a = T.award('wrecker'); if (a) out.push(a); } return out; }
      T.kills++; T.value += ev.cost; T.bump('kills', 1, out);
      if (ev.vk === 'veh') { T.veh++; T.bump('veh', 1, out); if (T.veh === 20) { const a = T.award('tankbuster'); if (a) out.push(a); } }
      else if (ev.vk === 'inf') { T.inf++; T.bump('inf', 1, out); }
      else if (ev.vk === 'air') { T.air++; T.bump('air', 1, out); if (T.air === 8) { const a = T.award('skyguard'); if (a) out.push(a); } }
      if (ev.sid) { const u = T.units.get(ev.sid) || { kills: 0, value: 0, def: ev.sd }; u.kills++; u.value += ev.cost; T.units.set(ev.sid, u); if (u.kills === 25) { const a = T.award('ace'); if (a) out.push(a); } }
      T.recent.push(now); while (T.recent.length && now - T.recent[0] > 4) T.recent.shift();
      const n = T.recent.length; if (n > T.best) T.best = n;
      if (n === 6) { out.push({ multi: n }); const a = T.award('multikill'); if (a) out.push(a); }
      else if (n === 12) { out.push({ multi: n }); const a = T.award('rampage'); if (a) out.push(a); }
      else if (n === 20) out.push({ multi: n });
    } else if (ev.k === 'promo' && ev.p === me) {
      { const u = T.units.get(ev.id); if (u) u.vet = ev.vet; }
      T.promo++; T.bump('promo', 1, out);
      if (ev.vet === 3) { T.heroic++; T.bump('heroic', 1, out); const a = T.award('hero'); if (a) out.push(a); }
    } else if (ev.k === 'crate' && ev.p === me) {
      T.crates++; T.bump('crates', 1, out); if (T.crates === 3) { const a = T.award('scavenger'); if (a) out.push(a); }
    } else if (ev.k === 'captured' && ev.p === me) { T.derrick++; T.bump('derrick', 1, out); }
    else if (ev.k === 'lost' && ev.p === me && ev.role === 'hq') T.lostHq = true;
    return out;
  };
  T.sample = () => { G.players.forEach((p, i) => { let v = 0; for (const u of p.units) if (u.alive && u.def.cost && !u.def.role) v += u.def.cost; T.hist[i].push(v); }); };
  T.score = () => Math.round(T.value * .1 + pl.stats.earned * .02 + T.crates * 150 + T.promo * 40 + T.heroic * 250 + T.derrick * 60);
  /* closes the match: medals, records, career XP and contracts. Returns what the after-action report shows. */
  T.finish = (win, quit) => {
    if (T.done) return T.res; T.done = true;
    const out = [], before = career.xp, lvB = levelOf(before), mins = G.t / 60;
    const foes = G.players.filter(p => p.team !== pl.team), diffs = foes.map(p => (p.ai ? ['easy', 'medium', 'hard', 'brutal'].indexOf(p.ai) : 3)), top = Math.max(0, ...diffs);
    if (win) {
      if (!pl.stats.bldLost) { const a = T.award('fortress'); if (a) out.push(a); }
      if (mins < 12) { const a = T.award('blitz'); if (a) out.push(a); }
      if (foes.some(p => p.ai === 'brutal')) { const a = T.award('giantslayer'); if (a) out.push(a); }
      if (T.lostHq) { const a = T.award('survivor'); if (a) out.push(a); }
      T.bump('win', 1, out); T.bump('wins', 1, out); T.bump('winf', 1, out, pl.f); T.bump('winmap', 1, out, G.cfg.map);
      if (top >= 2) T.bump('winhard', 1, out); if (mins < 15) T.bump('blitz', 1, out); if (!pl.stats.bldLost) T.bump('fortress', 1, out);
    }
    if (pl.stats.earned >= 40000) { const a = T.award('tycoon'); if (a) out.push(a); }
    const score = T.score(), mult = [.6, 1, 1.4, 1.8][top], winXp = win ? Math.round(800 * mult) : 0, playXp = quit ? 0 : 150;
    const conXp = career.contracts.filter(c => c.done).reduce((s, c) => s + contractXp(c), 0), medXp = T.medals.length * 100;
    const gained = Math.round(score * .4) + winXp + playXp + conXp + medXp;
    career.xp += gained; career.played++; if (win) { career.wins++; career.streak++; career.bestStreak = Math.max(career.bestStreak, career.streak); } else { career.losses++; career.streak = 0; }
    const bf = career.byF[pl.f] || (career.byF[pl.f] = { w: 0, l: 0 }); win ? bf.w++ : bf.l++;
    const mp = career.maps[G.cfg.map] || (career.maps[G.cfg.map] = { w: 0, l: 0, fast: 0 }); win ? mp.w++ : mp.l++;
    const recs = [];
    if (win && (!mp.fast || G.t < mp.fast)) { if (mp.fast) recs.push('Fastest win on ' + mapById(G.cfg.map).name); mp.fast = Math.round(G.t); }
    if (score > (career.best.score || 0)) { if (career.best.score) recs.push('Highest score'); career.best.score = score; }
    if (T.kills > (career.best.kills || 0)) { if (career.best.kills) recs.push('Most kills in a match'); career.best.kills = T.kills; }
    for (const k of ['kills', 'veh', 'inf', 'air', 'bld', 'crates', 'promo', 'heroic', 'derrick']) career.totals[k] = (career.totals[k] || 0) + T[k];
    for (const id of T.medals) career.medals[id] = (career.medals[id] || 0) + 1;
    const doneC = career.contracts.filter(c => c.done).map(c => ({ text: contractText(c), xp: contractXp(c) }));
    refill(career); save(career);
    const tops = [...T.units].map(([id, u]) => { const e = G.byId.get(id); return { id, ...u, alive: !!(e && e.alive), vet: e ? e.vet : u.vet || 0 }; }).sort((a, b) => b.value - a.value || b.kills - a.kills).slice(0, 3), mvp = tops[0] || null;
    T.res = { win, top: tops, grade: gradeOf(win, score, mins, T.value, T.lostV), score, gained, before, after: career.xp, lvB, lvA: levelOf(career.xp), medals: T.medals.slice(), newMedals: out, doneC, recs, mvp, winXp, playXp, conXp, medXp, scoreXp: Math.round(score * .4), streak: career.streak };
    return T.res;
  };
  return T;
}

/* callsigns for veterans: the same unit always gets the same name, on every computer */
const NAMES = ['Hale', 'Okafor', 'Reyes', 'Kowalski', 'Nakamura', 'Brennan', 'Volkov', 'Ashby', 'Duarte', 'Lindqvist', 'Mercer', 'Haddad', 'Quinn', 'Sato', 'Ferreira', 'Kade', 'Morrow', 'Petrov', 'Calloway', 'Ibarra', 'Wren', 'Novak', 'Achebe', 'Strand', 'Vance', 'Takeda', 'Rourke', 'Mbeki', 'Harlan', 'Sorensen', 'Castillo', 'Draven', 'Ito', 'Kessler', 'Abara', 'Lowe', 'Marek', 'Santos', 'Thorne', 'Yilmaz'];
export const callsign = id => NAMES[(Math.imul(id, 2654435761) >>> 0) % NAMES.length];
export const VET_RANK = ['', 'Sgt.', 'Lt.', 'Capt.'];
