import { MB } from './kit.js';
import { F } from './data.js';
import { TANK, IFV, SPG, dozer } from './units/armor.js';
import { CAR, TRUCK } from './units/wheeled.js';
import * as AIR from './units/air.js';
import { infantry } from './units/infantry.js';
import './units/nations.js';
import { DOZER as WDOZER } from './units/west.js';
import { DOZER as EDOZER } from './units/east_ground.js';
import './units/east_air.js';
import './units/real_air.js';
import './units/real_ground.js';
import { livery } from './units/livery.js';
import { POWERS } from './units/powers_models.js';

const T = { tank: TANK, ifv: IFV, car: CAR, truck: TRUCK, spg: SPG, heli: AIR.HELI, jet: AIR.JET, drone: AIR.DRONE, plane: AIR.PLANE || {} };
/* until each signature machine has its own model */
const STANDIN = { abv: 'abrams2', dap: 'valor', ztz99a: 'ztz100a', aft10: 'plz05a', kj500: 'jiutian', hivetruck: 'grad2', iram: 'grad2', bike: 'quad', rch155: ['truck', 'archer2'], stormshroud: ['plane', ''], bushmaster: 'jackal2', bmpt: 't90m', tyulpan: 'msta19s', bmd4m: 'bmp3a', m1991: 'kn25c', md500: ['heli', 'ah64d2'], hwasong17: 'hwasong11' };
/* drawn in metres, brought to game scale whole */
const WHOLE = {
  b21: def => { const k = .215, b = new MB(0x2e3236, .15); b.fac = def.f; POWERS.b21[1](b); livery(b, def); const m = b.build(); for (const p of m.parts) { p.geo.scale(k, k, k); p.geo.computeBoundingSphere(); p.pivot = p.pivot.map(v => v * k); } m.meta.exhaust = m.meta.exhaust?.map(q => q.map(v => v * k)); return m; },
};
const cache = new Map();
export function unitModel(def) {
  let m = cache.get(def.id); if (m) return m;
  if (WHOLE[def.mo?.type]) { m = WHOLE[def.mo.type](def); cache.set(def.id, m); return m; }
  const f = F[def.f], mk = () => new MB(f.dark, def.armor === 'inf' ? 1.6 : def.fly ? 0 : 1.2), o = { ...(def.mo || {}), role: def.role, id: def.id };
  let b = mk(); const st = STANDIN[o.type], fn = T[def.mk]?.[o.type] || (Array.isArray(st) ? T[st[0]]?.[st[1]] : T[def.mk]?.[st]);
  if (def.mk === 'dozer') WDOZER[o.type] ? WDOZER[o.type](b, o) : (EDOZER[o.type] || dozer)(b, f.style || def.f);
  else if (fn) { if (o.type === 'apache') b.pov = 0x565c4e; fn(b, o); }
  else if (def.mk && def.mk !== 'inf') { const r = def.r || 1.4; b.box(r * 1.1, r * .7, r * 2, 0, r * .5, 0, 'p'); b.box(r * .7, r * .3, r * .8, 0, r, 0, 't'); }
  else infantry(b, o);
  b.fac = def.f; livery(b, def); m = b.build(); cache.set(def.id, m); return m;
}
