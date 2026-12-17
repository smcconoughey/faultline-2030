import { MB } from './kit.js';
import { F } from './data.js';
import { TANK, IFV, SPG, dozer } from './units/armor.js';
import { CAR, TRUCK } from './units/wheeled.js';
import * as AIR from './units/air.js';
import { infantry } from './units/infantry.js';
import './units/nations.js';

const T = { tank: TANK, ifv: IFV, car: CAR, truck: TRUCK, spg: SPG, heli: AIR.HELI, jet: AIR.JET, drone: AIR.DRONE, plane: AIR.PLANE || {} };
const cache = new Map();
export function unitModel(def) {
  let m = cache.get(def.id); if (m) return m;
  const f = F[def.f], mk = () => new MB(f.dark, def.armor === 'inf' ? 1.6 : def.fly ? 0 : 1.2), o = { ...(def.mo || {}), role: def.role };
  let b = mk(); const fn = T[def.mk] && T[def.mk][o.type];
  if (def.mk === 'dozer') dozer(b, f.style || def.f);
  else if (fn) { if (o.type === 'apache') b.pov = 0x565c4e; fn(b, o); }
  else if (def.mk && def.mk !== 'inf') { const r = def.r || 1.4; b.box(r * 1.1, r * .7, r * 2, 0, r * .5, 0, 'p'); b.box(r * .7, r * .3, r * .8, 0, r, 0, 't'); }
  else { try { infantry(b, o); } catch (e) { b = mk(); infantry(b, { ...o, kit: { coalition: 'ranger', meridian: 'conscript', ashfall: 'militia', uk: 'tommy', russia: 'ratnik', korea: 'kpa' }[def.f], mortar: 0 }); } }
  m = b.build(); cache.set(def.id, m); return m;
}
