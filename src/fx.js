import * as THREE from 'three';
import { fowU } from './kit.js';
import { TAU, lerp, clamp } from './util.js';

function canvasTex(n, draw) {
  const c = document.createElement('canvas'); c.width = c.height = n; draw(c.getContext('2d'), n);
  const t = new THREE.CanvasTexture(c); t.colorSpace = THREE.SRGBColorSpace; return t;
}
const puffTex = () => canvasTex(128, (g, n) => {
  for (let i = 0; i < 26; i++) {
    const a = Math.random() * TAU, r = Math.random() * n * .2, x = n / 2 + Math.cos(a) * r, y = n / 2 + Math.sin(a) * r, s = n * (.16 + Math.random() * .16);
    const gr = g.createRadialGradient(x, y, 0, x, y, s); gr.addColorStop(0, 'rgba(255,255,255,.2)'); gr.addColorStop(1, 'rgba(255,255,255,0)'); g.fillStyle = gr; g.fillRect(0, 0, n, n);
  }
});
const glowTex = () => canvasTex(64, (g, n) => { const gr = g.createRadialGradient(n / 2, n / 2, 0, n / 2, n / 2, n / 2); gr.addColorStop(0, 'rgba(255,255,255,1)'); gr.addColorStop(.25, 'rgba(255,255,255,.55)'); gr.addColorStop(1, 'rgba(255,255,255,0)'); g.fillStyle = gr; g.fillRect(0, 0, n, n); });
const scorchTex = () => canvasTex(128, (g, n) => {
  for (let i = 0; i < 40; i++) {
    const a = Math.random() * TAU, r = Math.random() * n * .22, x = n / 2 + Math.cos(a) * r, y = n / 2 + Math.sin(a) * r, s = n * (.1 + Math.random() * .16);
    const gr = g.createRadialGradient(x, y, 0, x, y, s); gr.addColorStop(0, 'rgba(12,10,8,.5)'); gr.addColorStop(1, 'rgba(12,10,8,0)'); g.fillStyle = gr; g.fillRect(0, 0, n, n);
  }
});

const PV = `attribute vec3 iPos;attribute vec4 iCol;attribute vec2 iSR;uniform float uFowS;varying vec2 vUv;varying vec4 vCol;varying vec2 vFow;
void main(){vec4 mv=viewMatrix*vec4(iPos,1.);float c=cos(iSR.y),s=sin(iSR.y);vec2 p=position.xy;mv.xy+=vec2(p.x*c-p.y*s,p.x*s+p.y*c)*iSR.x;gl_Position=projectionMatrix*mv;vUv=uv;vCol=iCol;vFow=iPos.xz*uFowS+.5;}`;
const PF = add => `uniform sampler2D map;uniform sampler2D fowTex;varying vec2 vUv;varying vec4 vCol;varying vec2 vFow;
void main(){vec4 t=texture2D(map,vUv);float f=smoothstep(.2,.75,texture2D(fowTex,vFow).r);
${add ? 'gl_FragColor=vec4(vCol.rgb*t.a*vCol.a*f,1.);' : 'gl_FragColor=vec4(vCol.rgb*(.35+.65*f),t.a*vCol.a*f);'}
#include <tonemapping_fragment>
#include <colorspace_fragment>
}`;
const ST = 18;
class Particles {
  constructor(scene, max, tex, add) {
    this.max = max; this.n = 0; this.d = new Float32Array(max * ST);
    const g = new THREE.InstancedBufferGeometry(), q = new THREE.PlaneGeometry(1, 1); g.index = q.index; g.setAttribute('position', q.attributes.position); g.setAttribute('uv', q.attributes.uv);
    this.aPos = new THREE.InstancedBufferAttribute(new Float32Array(max * 3), 3); this.aCol = new THREE.InstancedBufferAttribute(new Float32Array(max * 4), 4); this.aSR = new THREE.InstancedBufferAttribute(new Float32Array(max * 2), 2);
    for (const a of [this.aPos, this.aCol, this.aSR]) a.setUsage(THREE.DynamicDrawUsage);
    g.setAttribute('iPos', this.aPos); g.setAttribute('iCol', this.aCol); g.setAttribute('iSR', this.aSR);
    const m = new THREE.ShaderMaterial({ uniforms: { map: { value: tex }, fowTex: fowU.fowTex, uFowS: fowU.uFowS }, vertexShader: PV, fragmentShader: PF(add), transparent: true, depthWrite: false, blending: add ? THREE.AdditiveBlending : THREE.NormalBlending });
    this.mesh = new THREE.Mesh(g, m); this.mesh.frustumCulled = false; this.mesh.renderOrder = add ? 12 : 10; this.g = g; scene.add(this.mesh);
  }
  /* x y z vx vy vz life s0 s1 r g b a grav drag */
  emit(x, y, z, vx, vy, vz, life, s0, s1, r, g, b, a = 1, grav = 0, drag = 0) {
    if (this.n >= this.max) return; const d = this.d, o = this.n++ * ST;
    d[o] = x; d[o + 1] = y; d[o + 2] = z; d[o + 3] = vx; d[o + 4] = vy; d[o + 5] = vz; d[o + 6] = 0; d[o + 7] = life; d[o + 8] = s0; d[o + 9] = s1;
    d[o + 10] = r; d[o + 11] = g; d[o + 12] = b; d[o + 13] = a; d[o + 14] = grav; d[o + 15] = drag; d[o + 16] = Math.random() * TAU; d[o + 17] = (Math.random() - .5) * 1.2;
  }
  update(dt) {
    const d = this.d, P = this.aPos.array, C = this.aCol.array, S = this.aSR.array; let n = this.n;
    for (let i = 0; i < n; i++) {
      let o = i * ST; d[o + 6] += dt;
      if (d[o + 6] >= d[o + 7]) { n--; if (i < n) d.copyWithin(o, n * ST, n * ST + ST); i--; continue; }
      const k = Math.max(0, 1 - d[o + 15] * dt); d[o + 3] *= k; d[o + 4] = d[o + 4] * k - d[o + 14] * dt; d[o + 5] *= k;
      d[o] += d[o + 3] * dt; d[o + 1] += d[o + 4] * dt; d[o + 2] += d[o + 5] * dt; d[o + 16] += d[o + 17] * dt;
      const u = d[o + 6] / d[o + 7];
      P[i * 3] = d[o]; P[i * 3 + 1] = d[o + 1]; P[i * 3 + 2] = d[o + 2];
      C[i * 4] = d[o + 10]; C[i * 4 + 1] = d[o + 11]; C[i * 4 + 2] = d[o + 12]; C[i * 4 + 3] = d[o + 13] * Math.min(1, u * 8) * (1 - u) * (1 - u * u * .5);
      S[i * 2] = d[o + 8] + (d[o + 9] - d[o + 8]) * (1 - (1 - u) * (1 - u)); S[i * 2 + 1] = d[o + 16];
    }
    this.n = n; this.g.instanceCount = n;
    this.aPos.needsUpdate = this.aCol.needsUpdate = this.aSR.needsUpdate = true;
  }
}

const TV = `attribute vec3 iA;attribute vec3 iB;attribute vec4 iCol;uniform float uFowS;varying vec4 vCol;varying vec2 vUv;varying vec2 vFow;
void main(){vec4 a=viewMatrix*vec4(iA,1.),b=viewMatrix*vec4(iB,1.);vec2 d=normalize(b.xy-a.xy+vec2(1e-5));vec4 p=mix(a,b,position.x+.5);p.xy+=vec2(-d.y,d.x)*position.y*iCol.a;gl_Position=projectionMatrix*p;vCol=iCol;vUv=uv;vFow=mix(iA,iB,.5).xz*uFowS+.5;}`;
const TF = `uniform sampler2D fowTex;varying vec4 vCol;varying vec2 vUv;varying vec2 vFow;
void main(){float a=smoothstep(0.,.5,vUv.y)*smoothstep(1.,.5,vUv.y)*smoothstep(0.,.3,vUv.x);gl_FragColor=vec4(vCol.rgb*a*2.2*smoothstep(.2,.75,texture2D(fowTex,vFow).r),1.);
#include <tonemapping_fragment>
#include <colorspace_fragment>
}`;

export function createFx(scene) {
  const smoke = new Particles(scene, 5000, puffTex(), false), glow = new Particles(scene, 3500, glowTex(), true);
  const rnd = (a, b) => a + Math.random() * (b - a);

  /* tracers */
  const TM = 300, tg = new THREE.InstancedBufferGeometry(), tq = new THREE.PlaneGeometry(1, 1); tg.index = tq.index; tg.setAttribute('position', tq.attributes.position); tg.setAttribute('uv', tq.attributes.uv);
  const tA = new THREE.InstancedBufferAttribute(new Float32Array(TM * 3), 3), tB = new THREE.InstancedBufferAttribute(new Float32Array(TM * 3), 3), tC = new THREE.InstancedBufferAttribute(new Float32Array(TM * 4), 4);
  tg.setAttribute('iA', tA); tg.setAttribute('iB', tB); tg.setAttribute('iCol', tC);
  const tmesh = new THREE.Mesh(tg, new THREE.ShaderMaterial({ uniforms: { fowTex: fowU.fowTex, uFowS: fowU.uFowS }, vertexShader: TV, fragmentShader: TF, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending }));
  tmesh.frustumCulled = false; tmesh.renderOrder = 13; scene.add(tmesh);
  const tracers = [];
  function tracer(x0, y0, z0, x1, y1, z1, heavy) {
    if (tracers.length >= TM) return; const L = Math.hypot(x1 - x0, y1 - y0, z1 - z0);
    tracers.push({ x0, y0, z0, x1, y1, z1, t: 0, dur: Math.max(.05, L / (heavy ? 190 : 230)), w: heavy ? .34 : .2, len: Math.min(.8, (heavy ? 7 : 5) / L), c: heavy ? [1, .6, .25] : [1, .85, .45] });
  }

  /* decals + shock rings */
  const DM = 220, dmesh = new THREE.InstancedMesh(new THREE.PlaneGeometry(1, 1).rotateX(-Math.PI / 2), new THREE.MeshBasicMaterial({ map: scorchTex(), transparent: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -4, polygonOffsetUnits: -4, opacity: .62 }), DM);
  dmesh.frustumCulled = false; dmesh.count = 0; dmesh.renderOrder = 2; scene.add(dmesh); let dn = 0; const _m = new THREE.Matrix4(), _q = new THREE.Quaternion(), _v = new THREE.Vector3(), _s = new THREE.Vector3(), _e = new THREE.Euler();
  function scorch(x, y, z, size) { _e.set(0, Math.random() * TAU, 0); _q.setFromEuler(_e); _m.compose(_v.set(x, y + .08, z), _q, _s.set(size, 1, size)); dmesh.setMatrixAt(dn % DM, _m); dn++; dmesh.count = Math.min(dn, DM); dmesh.instanceMatrix.needsUpdate = true; }
  const rings = [], ringGeo = new THREE.RingGeometry(.82, 1, 40).rotateX(-Math.PI / 2);
  function ring(x, y, z, size, col = 0xffd9a0, dur = .5) {
    let r = rings.find(r => !r.on);
    if (!r) { if (rings.length > 14) return; r = { m: new THREE.Mesh(ringGeo, new THREE.MeshBasicMaterial({ transparent: true, depthWrite: false, blending: THREE.AdditiveBlending, side: THREE.DoubleSide })) }; r.m.renderOrder = 11; scene.add(r.m); rings.push(r); }
    r.on = true; r.t = 0; r.dur = dur; r.size = size; r.m.visible = true; r.m.position.set(x, y + .3, z); r.m.material.color.setHex(col);
  }

  /* projectile bodies */
  const pg = new THREE.CylinderGeometry(.11, .11, 1.3, 6).rotateX(Math.PI / 2), pmesh = new THREE.InstancedMesh(pg, new THREE.MeshStandardMaterial({ color: 0x8a8f94, roughness: .5, metalness: .6 }), 300);
  pmesh.frustumCulled = false; pmesh.count = 0; scene.add(pmesh);
  const PS = { shell: .5, missile: 1, rocket: 1.2, arc: .9, scud: 6, bomb: 2.6, shellfall: 1.2 }, _a = new THREE.Vector3(), _b = new THREE.Vector3(), Z = new THREE.Vector3(0, 0, 1);
  function projs(G, alpha, dt, vis) {
    let n = 0;
    for (const p of G.projs) {
      if (n >= 300) break; const x = lerp(p.px, p.x, alpha), y = lerp(p.py, p.y, alpha), z = lerp(p.pz, p.z, alpha);
      if (!vis(x, z)) continue;
      const k = p.vis || p.k, s = PS[k] || 1; _a.set(p.x - p.px, p.y - p.py, p.z - p.pz); if (_a.lengthSq() < 1e-8) _a.set(0, -1, 0); _a.normalize(); _q.setFromUnitVectors(Z, _a);
      _m.compose(_v.set(x, y, z), _q, _s.set(s, s, k === 'shell' ? 1.6 : s)); pmesh.setMatrixAt(n++, _m);
      if (k === 'shell') glow.emit(x, y, z, 0, 0, 0, .05, .9, .5, 1, .75, .35, 1);
      else if (k === 'missile' || k === 'rocket' || k === 'scud') {
        const b = k === 'scud' ? 3 : 1;
        glow.emit(x - _a.x * .8 * s, y - _a.y * .8 * s, z - _a.z * .8 * s, 0, 0, 0, .06, 1.6 * b, .8 * b, 1, .7, .3, 1);
        if (Math.random() < dt * 70) smoke.emit(x - _a.x * s, y - _a.y * s, z - _a.z * s, rnd(-.3, .3), rnd(0, .5), rnd(-.3, .3), k === 'scud' ? 2.4 : 1.1, .5 * b, 1.8 * b, .82, .82, .8, k === 'scud' ? .7 : .5);
      } else if (k === 'arc' || k === 'shellfall') { if (Math.random() < dt * 30) smoke.emit(x, y, z, 0, 0, 0, .5, .3, .8, .7, .7, .7, .25); }
    }
    pmesh.count = n; pmesh.instanceMatrix.needsUpdate = true;
  }

  function boom(x, y, z, size, kind = 'he') {
    const s = size;
    if (kind === 'smoke') { for (let i = 0; i < 36; i++) { const ang = Math.random() * TAU, r = Math.sqrt(Math.random()) * s; smoke.emit(x + Math.cos(ang) * r * .4, y + .6, z + Math.sin(ang) * r * .4, Math.cos(ang) * rnd(1.5, 4), rnd(.4, 1.4), Math.sin(ang) * rnd(1.5, 4), rnd(5, 7), s * .4, s * 1.1, .78, .79, .8, .75, 0, 1.2); } return; }
    if (kind === 'dust') { for (let i = 0; i < 10; i++) { const a = Math.random() * TAU; smoke.emit(x, y + .3, z, Math.cos(a) * rnd(1, 4), rnd(.5, 2), Math.sin(a) * rnd(1, 4), rnd(.8, 1.6), s * .5, s * 1.6, .66, .6, .5, .5, 0, 1.5); } return; }
    if (kind === 'mega') {
      /* strategic strike: flash, fireball, a rising column with a cap, a ground surge and thrown debris */
      glow.emit(x, y + 2, z, 0, 0, 0, .3, s * 2, s * 6.5, 1, .96, .82, 1); glow.emit(x, y + 3, z, 0, 2, 0, 1.3, s * 1.1, s * 3, 1, .58, .2, .9); ring(x, y, z, s * 2.8, 0xfff0d0, .7); ring(x, y, z, s * 1.7, 0xff9040, 1.4);
      for (let i = 0; i < 70; i++) glow.emit(x + rnd(-.3, .3) * s, y + rnd(0, s * .5), z + rnd(-.3, .3) * s, rnd(-1.5, 1.5), rnd(4, 15), rnd(-1.5, 1.5), rnd(.8, 2.3), rnd(2, 4), rnd(4, 8), 1, rnd(.35, .6), .1, .85, -1, .9);
      for (let i = 0; i < 46; i++) smoke.emit(x + rnd(-.22, .22) * s, y + rnd(0, 3), z + rnd(-.22, .22) * s, rnd(-.8, .8), rnd(5, 12), rnd(-.8, .8), rnd(4, 7.5), rnd(3, 5), rnd(7, 12), .2, .19, .18, .6, -.5, .5);
      for (let i = 0; i < 18; i++) { const a = Math.random() * TAU; smoke.emit(x + Math.cos(a) * s * .3, y + s * 1.6 + rnd(0, 3), z + Math.sin(a) * s * .3, Math.cos(a) * rnd(2, 5), rnd(3, 6), Math.sin(a) * rnd(2, 5), rnd(5, 8), rnd(4, 6), rnd(9, 14), .24, .22, .2, .55, -.2, .7); }
      for (let i = 0; i < 40; i++) { const a = Math.random() * TAU, sp = rnd(8, 19); smoke.emit(x, y + .5, z, Math.cos(a) * sp, rnd(.5, 2), Math.sin(a) * sp, rnd(1.6, 3), s * .3, s * 1.2, .6, .54, .46, .5, 0, 2.4); }
      for (let i = 0; i < 50; i++) { const a = Math.random() * TAU, sp = rnd(6, 22); glow.emit(x, y + 1, z, Math.cos(a) * sp, rnd(8, 24), Math.sin(a) * sp, rnd(.6, 1.4), .3, .1, 1, .8, .4, 1, 24, .4); }
      for (let i = 0; i < 8; i++) { const a = Math.random() * TAU, r = Math.random() * s * .7; scorch(x + Math.cos(a) * r, y, z + Math.sin(a) * r, rnd(6, 10)); }
      return;
    }
    if (kind === 'thermo') {
      glow.emit(x, y + 2, z, 0, 0, 0, .5, s * 1.2, s * 3.4, 1, .8, .5, 1); ring(x, y, z, s * 1.3, 0xffb060, .9);
      for (let i = 0; i < 90; i++) { const a = Math.random() * TAU, r = Math.sqrt(Math.random()) * s; glow.emit(x + Math.cos(a) * r, y + rnd(.3, 2), z + Math.sin(a) * r, rnd(-1, 1), rnd(2, 9), rnd(-1, 1), rnd(.8, 2.4), rnd(2, 5), rnd(4, 9), 1, rnd(.35, .6), .1, .8, -1, .8); }
      for (let i = 0; i < 60; i++) { const a = Math.random() * TAU, r = Math.sqrt(Math.random()) * s; smoke.emit(x + Math.cos(a) * r, y + rnd(1, 4), z + Math.sin(a) * r, rnd(-1, 1), rnd(2, 6), rnd(-1, 1), rnd(3, 6), rnd(3, 5), rnd(6, 10), .34, .32, .3, .5, -.4, .4); }
      for (let i = 0; i < 12; i++) { const a = Math.random() * TAU, r = Math.random() * s * .8; scorch(x + Math.cos(a) * r, y, z + Math.sin(a) * r, rnd(5, 9)); }
      return;
    }
    const big = kind === 'big' || s > 6, air = kind === 'air';
    glow.emit(x, y + .5, z, 0, 0, 0, .16, s * 1.5, s * 3.2, 1, .9, .7, 1);
    const nf = Math.round(clamp(s * 2.2, 5, 26));
    for (let i = 0; i < nf; i++) { const a = Math.random() * TAU, sp = rnd(.3, 1) * s * .9; glow.emit(x, y + .4, z, Math.cos(a) * sp, rnd(.5, 1.6) * s * .5, Math.sin(a) * sp, rnd(.3, .65), s * .5, s * rnd(.9, 1.5), 1, rnd(.42, .7), .12, .95, -1.5, 2.5); }
    const ns = Math.round(clamp(s * 1.6, 4, 18));
    for (let i = 0; i < ns; i++) { const a = Math.random() * TAU, sp = rnd(.2, .8) * s * .5; smoke.emit(x, y + .5, z, Math.cos(a) * sp, rnd(1, 2.6) + s * .2, Math.sin(a) * sp, rnd(1.4, 3) + (big ? 1.2 : 0), s * .45, s * rnd(1, 1.6), .44, .42, .4, .42, -.5, .9); }
    for (let i = 0; i < nf; i++) { const a = Math.random() * TAU, sp = rnd(3, 11) + s; glow.emit(x, y + .4, z, Math.cos(a) * sp, rnd(4, 12), Math.sin(a) * sp, rnd(.4, .9), .22, .1, 1, .8, .4, 1, 22, .6); }
    if (!air) {
      for (let i = 0; i < ns; i++) { const a = Math.random() * TAU, sp = rnd(2, 5) + s * .5; smoke.emit(x, y + .2, z, Math.cos(a) * sp, rnd(.3, 1.2), Math.sin(a) * sp, rnd(.9, 1.7), s * .4, s * 1.3, .56, .5, .42, .45, 0, 2.2); }
      scorch(x, y, z, s * 2.1); ring(x, y, z, s * 1.5, 0xffe0b0, .35);
    }
  }
  function muzzle(x, y, z, dx, dy, dz, size, smokey) {
    glow.emit(x + dx * size * .4, y + dy * size * .4, z + dz * size * .4, dx * 3, dy * 3, dz * 3, .07, size * 1.6, size * .8, 1, .8, .45, 1);
    if (size > .8) glow.emit(x + dx * size, y + dy * size, z + dz * size, dx * 8, dy * 8, dz * 8, .09, size, size * .4, 1, .7, .3, .9);
    if (smokey) for (let i = 0; i < smokey; i++) smoke.emit(x, y, z, dx * rnd(1, 5) + rnd(-.8, .8), dy * rnd(1, 5) + rnd(0, 1), dz * rnd(1, 5) + rnd(-.8, .8), rnd(.7, 1.5), size * .5, size * rnd(1.4, 2.4), .78, .76, .72, .4, -.3, 1.5);
  }
  const puff = (x, y, z, s, r, g, b, a = .5, life = 1.6, vy = 1.5) => smoke.emit(x + rnd(-.3, .3) * s, y, z + rnd(-.3, .3) * s, rnd(-.4, .4), vy * rnd(.7, 1.3), rnd(-.4, .4), life * rnd(.8, 1.2), s * .5, s * 1.9, r, g, b, a, -.2, .3);
  const fire = (x, y, z, s) => glow.emit(x + rnd(-.4, .4) * s, y, z + rnd(-.4, .4) * s, rnd(-.3, .3), rnd(1.5, 3.5), rnd(-.3, .3), rnd(.3, .6), s, s * .3, 1, rnd(.4, .65), .12, .8);
  const spark = (x, y, z, n = 4) => { for (let i = 0; i < n; i++) glow.emit(x, y, z, rnd(-4, 4), rnd(1, 6), rnd(-4, 4), rnd(.2, .5), .16, .05, 1, .85, .5, 1, 18, .5); };
  const flash = (x, y, z, s, r = 1, g = .8, b = .5, life = .12) => glow.emit(x, y, z, 0, 0, 0, life, s, s * 1.6, r, g, b, 1);

  function update(dt) {
    smoke.update(dt); glow.update(dt);
    let n = 0;
    for (let i = 0; i < tracers.length; i++) {
      const t = tracers[i]; t.t += dt / t.dur; if (t.t >= 1 + t.len) continue; tracers[n] = t;
      const h = Math.min(1, t.t), q = Math.max(0, t.t - t.len);
      tA.array[n * 3] = lerp(t.x0, t.x1, q); tA.array[n * 3 + 1] = lerp(t.y0, t.y1, q); tA.array[n * 3 + 2] = lerp(t.z0, t.z1, q);
      tB.array[n * 3] = lerp(t.x0, t.x1, h); tB.array[n * 3 + 1] = lerp(t.y0, t.y1, h); tB.array[n * 3 + 2] = lerp(t.z0, t.z1, h);
      tC.array[n * 4] = t.c[0]; tC.array[n * 4 + 1] = t.c[1]; tC.array[n * 4 + 2] = t.c[2]; tC.array[n * 4 + 3] = t.w; n++;
    }
    tracers.length = n; tg.instanceCount = n; tA.needsUpdate = tB.needsUpdate = tC.needsUpdate = true;
    for (const r of rings) if (r.on) { r.t += dt / r.dur; if (r.t >= 1) { r.on = false; r.m.visible = false; continue; } const s = r.size * (1 - (1 - r.t) * (1 - r.t)); r.m.scale.set(s, 1, s); r.m.material.opacity = (1 - r.t) * .7; }
  }
  return { smoke, glow, tracer, scorch, ring, projs, boom, muzzle, puff, fire, spark, flash, update };
}
