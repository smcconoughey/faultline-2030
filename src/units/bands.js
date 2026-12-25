/* Broad bands of paint cut into the plates themselves, for a machine that has to be told from its nation's others from high up.
   fields: [[paint, f(x, y, z)], ...] in the model's own metres, later ones on top; f is above zero where the paint lies and
   roughly the distance to its edge. base is what is left over. */
import * as THREE from 'three';

const c = new THREE.Color(), rgb = h => { c.setHex(h); return [c.r, c.g, c.b]; };
const mix = (a, b, t) => a.map((q, i) => q + (b[i] - q) * t), far = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);

export function bands(b, base, fields, parts = [...b.parts.keys()], fine = .45) {
  const paint = [base, ...fields.map(q => q[0])].map(rgb), F = fields.map(q => q[1]);
  for (const name of parts) {
    const pv = b.info[name].pivot, list = b.parts.get(name);
    list.forEach((g, no) => {
      const A = g.attributes, m = A.aMat.array; if (m[1] < .9 || m[0] > 0 || A.uv.array[0] > -.5) return;
      /* corner: place, normal, colour, mask, roughness, surface */
      const at = i => [A.position, A.normal, A.color, A.aMat, A.aRough, A.uv].flatMap(q => Array.from(q.array.subarray(i * q.itemSize, (i + 1) * q.itemSize)));
      const val = (f, v) => f(v[0] + pv[0], v[1] + pv[1], v[2] + pv[2]), out = [];
      const put = (poly, k) => { for (let i = 1; i < poly.length - 1; i++) for (const v of [poly[0], poly[i], poly[i + 1]]) { const w = v.slice(); for (let j = 0; j < 3; j++) w[6 + j] = Math.min(1, w[6 + j] * paint[k][j]); w[10] = 0; out.push(w); } };
      const cut = (poly, k) => {
        if (k < 0) return put(poly, 0);
        const yes = [], no = [];
        poly.forEach((v, i) => { const w = poly[(i + 1) % poly.length], a = val(F[k], v), z = val(F[k], w); (a > 0 ? yes : no).push(v); if (a > 0 !== z > 0) { const q = mix(v, w, a / (a - z)); yes.push(q); no.push(q); } });
        if (yes.length > 2) put(yes, k + 1); if (no.length > 2) cut(no, k - 1);
      };
      const go = t => {
        const e = [far(t[0], t[1]), far(t[1], t[2]), far(t[2], t[0])], l = Math.max(...e), p = (e[0] + e[1] + e[2]) / 2, thin = 2 * Math.sqrt(Math.max(0, p * (p - e[0]) * (p - e[1]) * (p - e[2]))) / l;
        /* chamfers and other slivers are cut straight, plates along the curve */
        if (l > (thin < .09 ? 1.2 : fine) && F.some(f => { const q = t.map(v => val(f, v)); return Math.min(...q) < l * .25 && Math.max(...q) > -l * .25; })) { const i = e.indexOf(l), h = mix(t[i], t[(i + 1) % 3], .5); go([t[i], h, t[(i + 2) % 3]]); go([h, t[(i + 1) % 3], t[(i + 2) % 3]]); } else cut(t, F.length - 1);
      };
      g.computeBoundingBox(); const s = g.boundingBox.getSize(new THREE.Vector3()), n = A.position.count, u = g.userData;
      const z3 = [s.x, s.y, s.z].sort((a, b) => b - a);
      /* fittings get one colour, by where they sit */
      if (z3[0] < .7 && z3[1] < .45 || z3[1] < .1 && z3[0] < 1.3) { const q = g.boundingBox.getCenter(new THREE.Vector3()), k = F.reduce((r, f, i) => (val(f, [q.x, q.y, q.z]) > 0 ? i + 1 : r), 0); for (let i = 0; i < n; i += 3) put([at(i), at(i + 1), at(i + 2)], k); }
      else for (let i = 0; i < n; i += 3) go([at(i), at(i + 1), at(i + 2)]);
      const r = new THREE.BufferGeometry(); let o = 0;
      for (const [k, w] of [['position', 3], ['normal', 3], ['color', 3], ['aMat', 4], ['aRough', 1], ['uv', 2]]) { const a = new Float32Array(out.length * w); out.forEach((v, i) => { for (let j = 0; j < w; j++) a[i * w + j] = v[o + j]; }); r.setAttribute(k, new THREE.BufferAttribute(a, w)); o += w; }
      r.userData = u; list[no] = r;
    });
  }
}
