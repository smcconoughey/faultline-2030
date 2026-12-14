import * as THREE from 'three';

/* Reflection environment: gradient sky dome, ground bounce, a bright sun and a few cloud banks, prefiltered for PBR. */
export function skyEnv(renderer, { top = 0x4f7fb8, horizon = 0xc8d8e4, ground = 0x8a7a60, sun = new THREE.Vector3(.5, .78, .38), sunCol = 0xfff2dc, sunI = 26 } = {}) {
  const es = new THREE.Scene(), g = new THREE.SphereGeometry(50, 32, 16), p = g.attributes.position, col = new Float32Array(p.count * 3);
  const T = new THREE.Color(top), H = new THREE.Color(horizon), G = new THREE.Color(ground), c = new THREE.Color(), trash = [g];
  for (let i = 0; i < p.count; i++) { const y = p.getY(i) / 50; if (y >= 0) c.copy(H).lerp(T, Math.pow(y, .55)); else c.copy(H).lerp(G, Math.min(1, -y * 7)); col[i * 3] = c.r; col[i * 3 + 1] = c.g; col[i * 3 + 2] = c.b; }
  g.setAttribute('color', new THREE.BufferAttribute(col, 3)); es.add(new THREE.Mesh(g, new THREE.MeshBasicMaterial({ vertexColors: true, side: THREE.BackSide })));
  const add = (geo, color, x, y, z, sy = 1) => { const m = new THREE.Mesh(geo, new THREE.MeshBasicMaterial({ color })); m.position.set(x, y, z); m.scale.y = sy; es.add(m); trash.push(geo); };
  const s = sun.clone().normalize().multiplyScalar(44); add(new THREE.SphereGeometry(3, 12, 8), new THREE.Color(sunCol).multiplyScalar(sunI), s.x, s.y, s.z);
  const cl = new THREE.Color(horizon).lerp(new THREE.Color(0xffffff), .6).multiplyScalar(1.5);
  for (let i = 0; i < 9; i++) { const az = i * 2.4 + .5, el = .16 + (i % 3) * .13, r = 40; add(new THREE.SphereGeometry(5 + (i % 4) * 2, 10, 6), cl, Math.cos(az) * Math.cos(el) * r, Math.sin(el) * r, Math.sin(az) * Math.cos(el) * r, .3); }
  const pm = new THREE.PMREMGenerator(renderer), t = pm.fromScene(es, .015).texture; pm.dispose(); es.traverse(o => { if (o.material) o.material.dispose(); }); trash.forEach(q => q.dispose()); return t;
}
