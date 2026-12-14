import { MB } from './kit.js';
import { F } from './data.js';
import { TANK, IFV, SPG, dozer } from './units/armor.js';
import { CAR, TRUCK } from './units/wheeled.js';
import { HELI, JET, DRONE } from './units/air.js';
import { infantry } from './units/infantry.js';

const cache = new Map();
export function unitModel(def) {
  let m = cache.get(def.id); if (m) return m;
  const f = F[def.f], b = new MB(f.dark, def.armor === 'inf' ? 1.6 : def.fly ? 0 : 1.2), o = { ...(def.mo || {}), role: def.role };
  switch (def.mk) {
    case 'tank': TANK[o.type](b); break; case 'ifv': IFV[o.type](b); break; case 'car': CAR[o.type](b, o); break;
    case 'truck': TRUCK[o.type](b); break; case 'spg': SPG[o.type](b); break; case 'heli': if (o.type === 'apache') b.pov = 0x565c4e; HELI[o.type](b); break;
    case 'jet': JET[o.type](b); break; case 'drone': DRONE[o.type](b); break; case 'dozer': dozer(b, def.f); break; default: infantry(b, o);
  }
  m = b.build(); cache.set(def.id, m); return m;
}
