/* Combat effects. Everything here is render-only: it reads sim state and reacts to sim hooks, uses Math.random freely,
   and never writes back into the sim, so the deterministic 30 Hz lockstep is untouched.
   Layers (one draw call each): smoke (normal blend billboards), glow (additive billboards), flash (additive star sprites),
   streaks (additive velocity-stretched segments: sparks, muzzle cones, embers), tracers, ground glow (additive, lies flat),
   shock rings (flat dust rings), debris (instanced chunks that tumble and bounce), scorch decals and projectile bodies.
   A small pool of point lights is used for muzzle and blast flashes on high quality (ground glow stands in for it on medium and low). */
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
/* a muzzle-flash star: hot core plus uneven spikes */
const flashTex = () => canvasTex(128, (g, n) => {
  const c = n / 2; g.translate(c, c); g.globalCompositeOperation = 'lighter';
  for (let i = 0; i < 7; i++) {
    const a = i / 7 * TAU + Math.random() * .4, L = c * (.55 + Math.random() * .45), w = c * (.08 + Math.random() * .07);
    g.save(); g.rotate(a); const gr = g.createLinearGradient(0, 0, L, 0); gr.addColorStop(0, 'rgba(255,255,255,.9)'); gr.addColorStop(1, 'rgba(255,255,255,0)'); g.fillStyle = gr;
    g.beginPath(); g.moveTo(0, -w); g.lineTo(L, 0); g.lineTo(0, w); g.closePath(); g.fill(); g.restore();
  }
  const gr = g.createRadialGradient(0, 0, 0, 0, 0, c * .5); gr.addColorStop(0, 'rgba(255,255,255,1)'); gr.addColorStop(.4, 'rgba(255,255,255,.6)'); gr.addColorStop(1, 'rgba(255,255,255,0)'); g.fillStyle = gr; g.fillRect(-c, -c, n, n);
});
/* soft ring for ground shockwaves */
const ringTex = () => canvasTex(128, (g, n) => {
  const c = n / 2, gr = g.createRadialGradient(c, c, c * .55, c, c, c); gr.addColorStop(0, 'rgba(255,255,255,0)'); gr.addColorStop(.6, 'rgba(255,255,255,.75)'); gr.addColorStop(1, 'rgba(255,255,255,0)'); g.fillStyle = gr; g.fillRect(0, 0, n, n);
  for (let i = 0; i < 60; i++) { const a = Math.random() * TAU, r = c * (.7 + Math.random() * .25), x = c + Math.cos(a) * r, y = c + Math.sin(a) * r, s = c * (.06 + Math.random() * .1); const q = g.createRadialGradient(x, y, 0, x, y, s); q.addColorStop(0, 'rgba(255,255,255,.35)'); q.addColorStop(1, 'rgba(255,255,255,0)'); g.fillStyle = q; g.fillRect(0, 0, n, n); }
});
const scorchTex = () => canvasTex(128, (g, n) => {
  for (let i = 0; i < 40; i++) {
    const a = Math.random() * TAU, r = Math.random() * n * .22, x = n / 2 + Math.cos(a) * r, y = n / 2 + Math.sin(a) * r, s = n * (.1 + Math.random() * .16);
    const gr = g.createRadialGradient(x, y, 0, x, y, s); gr.addColorStop(0, 'rgba(12,10,8,.5)'); gr.addColorStop(1, 'rgba(12,10,8,0)'); g.fillStyle = gr; g.fillRect(0, 0, n, n);
  }
});

const FOW = 'float f=smoothstep(.2,.75,texture2D(fowTex,vFow).r);';
/* Every quad is clamped to at most uMaxK x its distance from the camera, so a puff that drifts up to the lens can never
   cover the screen (stacks of screen-sized smoke and fire quads are the worst case for GPU fill); faded-out quads are
   collapsed so they cost nothing. */
const MAXK = { value: .32 };
const PV = flat => `attribute vec3 iPos;attribute vec4 iCol;attribute vec2 iSR;uniform float uFowS,uMaxK;varying vec2 vUv;varying vec4 vCol;varying vec2 vFow;
void main(){vUv=uv;vCol=iCol;vFow=iPos.xz*uFowS+.5;if(iCol.a<.002||iSR.x<=0.){gl_Position=vec4(2.,2.,2.,1.);return;}
float c=cos(iSR.y),s=sin(iSR.y);vec2 p=vec2(position.x*c-position.y*s,position.x*s+position.y*c);
${flat ? 'vec4 mv=viewMatrix*vec4(iPos,1.);float sz=min(iSR.x,length(mv.xyz)*uMaxK*1.5);gl_Position=projectionMatrix*viewMatrix*vec4(iPos+vec3(p.x,0.,p.y)*sz,1.);' : 'vec4 mv=viewMatrix*vec4(iPos,1.);float d=max(-mv.z,.01),sz=min(iSR.x,d*uMaxK);mv.xyz+=normalize(-mv.xyz)*min(sz*.5,d*.3);sz=min(sz,max(-mv.z,.01)*uMaxK);mv.xy+=p*sz;gl_Position=projectionMatrix*mv;'}
}`;
const PF = (add, cover = 0) => `uniform sampler2D map;uniform sampler2D fowTex;varying vec2 vUv;varying vec4 vCol;varying vec2 vFow;
void main(){vec4 t=texture2D(map,vUv);${FOW}
${add ? 'float k=t.a*vCol.a*f;gl_FragColor=vec4(vCol.rgb*k,k*' + cover.toFixed(2) + ');' : 'gl_FragColor=vec4(vCol.rgb*(.35+.65*f),t.a*vCol.a*f);'}
#include <tonemapping_fragment>
#include <colorspace_fragment>
}`;
const quadGeo = () => { const g = new THREE.InstancedBufferGeometry(), q = new THREE.PlaneGeometry(1, 1); g.index = q.index; g.setAttribute('position', q.attributes.position); g.setAttribute('uv', q.attributes.uv); return g; };
const dyn = (n, k) => { const a = new THREE.InstancedBufferAttribute(new Float32Array(n * k), k); a.setUsage(THREE.DynamicDrawUsage); return a; };

const ST = 18;
class Particles {
  constructor(scene, max, tex, add, order, flat = false, cover = 0) {
    this.max = max; this.n = 0; this.thin = 1; this.d = new Float32Array(max * ST);
    const g = quadGeo(); if (flat) { g.attributes.position = g.attributes.position.clone(); }
    this.aPos = dyn(max, 3); this.aCol = dyn(max, 4); this.aSR = dyn(max, 2);
    g.setAttribute('iPos', this.aPos); g.setAttribute('iCol', this.aCol); g.setAttribute('iSR', this.aSR);
    const m = new THREE.ShaderMaterial({ uniforms: { map: { value: tex }, fowTex: fowU.fowTex, uFowS: fowU.uFowS, uMaxK: MAXK }, vertexShader: PV(flat), fragmentShader: PF(add, cover), transparent: true, depthWrite: false, ...(add ? { blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor, blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.OneFactor } : { blending: THREE.NormalBlending }), side: flat ? THREE.DoubleSide : THREE.FrontSide });
    this.mesh = new THREE.Mesh(g, m); this.mesh.frustumCulled = false; this.mesh.renderOrder = order; this.g = g; scene.add(this.mesh);
  }
  get busy() { return this.n > this.max * .85; }
  /* x y z vx vy vz life s0 s1 r g b a grav drag */
  emit(x, y, z, vx, vy, vz, life, s0, s1, r, g, b, a = 1, grav = 0, drag = 0) {
    if (this.thin < 1 && Math.random() > this.thin) return;
    if (this.n >= this.max || !Number.isFinite(x + y + z + vx + vy + vz + life + s0 + s1)) return; const d = this.d, o = this.n++ * ST;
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

/* segments drawn between iA (tail) and iB (head), widened in view space: used for tracers and streak particles */
const SV = `attribute vec3 iA;attribute vec3 iB;attribute vec4 iCol;attribute float iW;uniform float uFowS;varying vec4 vCol;varying vec2 vUv;varying vec2 vFow;
void main(){vec4 a=viewMatrix*vec4(iA,1.),b=viewMatrix*vec4(iB,1.);vec2 d=normalize(b.xy-a.xy+vec2(1e-5));vec4 p=mix(a,b,position.x+.5);p.xy+=vec2(-d.y,d.x)*position.y*iW;gl_Position=projectionMatrix*p;vCol=iCol;vUv=uv;vFow=iB.xz*uFowS+.5;}`;
const SF = `uniform sampler2D fowTex;varying vec4 vCol;varying vec2 vUv;varying vec2 vFow;
void main(){float w=1.-abs(vUv.y*2.-1.);float a=smoothstep(0.,.85,w)*smoothstep(0.,.35,vUv.x)*(.6+1.7*smoothstep(.72,1.,vUv.x))*smoothstep(1.,.9,vUv.x);${FOW}
gl_FragColor=vec4(vCol.rgb*a*vCol.a*2.2*f,1.);
#include <tonemapping_fragment>
#include <colorspace_fragment>
}`;
class Segs {
  constructor(scene, max, order) {
    this.max = max; this.g = quadGeo(); this.aA = dyn(max, 3); this.aB = dyn(max, 3); this.aC = dyn(max, 4); this.aW = dyn(max, 1);
    this.g.setAttribute('iA', this.aA); this.g.setAttribute('iB', this.aB); this.g.setAttribute('iCol', this.aC); this.g.setAttribute('iW', this.aW);
    const m = new THREE.Mesh(this.g, new THREE.ShaderMaterial({ uniforms: { fowTex: fowU.fowTex, uFowS: fowU.uFowS }, vertexShader: SV, fragmentShader: SF, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending }));
    m.frustumCulled = false; m.renderOrder = order; scene.add(m);
  }
  set(i, ax, ay, az, bx, by, bz, r, g, b, a, w) {
    const A = this.aA.array, B = this.aB.array, C = this.aC.array; A[i * 3] = ax; A[i * 3 + 1] = ay; A[i * 3 + 2] = az; B[i * 3] = bx; B[i * 3 + 1] = by; B[i * 3 + 2] = bz;
    C[i * 4] = r; C[i * 4 + 1] = g; C[i * 4 + 2] = b; C[i * 4 + 3] = a; this.aW.array[i] = w;
  }
  done(n) { this.g.instanceCount = n; this.aA.needsUpdate = this.aB.needsUpdate = this.aC.needsUpdate = this.aW.needsUpdate = true; }
}

/* streak particles: x y z vx vy vz age life w len stretch r g b a grav drag dx dy dz */
const SS = 20;
class Streaks extends Segs {
  constructor(scene, max, order) { super(scene, max, order); this.n = 0; this.d = new Float32Array(max * SS); }
  get busy() { return this.n > this.max * .85; }
  emit(x, y, z, vx, vy, vz, life, w, len, stretch, r, g, b, a = 1, grav = 0, drag = 0) {
    if (this.n >= this.max || !Number.isFinite(x + y + z + vx + vy + vz + life + len)) return; const d = this.d, o = this.n++ * SS, L = Math.hypot(vx, vy, vz) || 1;
    d[o] = x; d[o + 1] = y; d[o + 2] = z; d[o + 3] = vx; d[o + 4] = vy; d[o + 5] = vz; d[o + 6] = 0; d[o + 7] = life; d[o + 8] = w; d[o + 9] = len; d[o + 10] = stretch;
    d[o + 11] = r; d[o + 12] = g; d[o + 13] = b; d[o + 14] = a; d[o + 15] = grav; d[o + 16] = drag; d[o + 17] = vx / L; d[o + 18] = vy / L; d[o + 19] = vz / L;
  }
  update(dt) {
    const d = this.d; let n = this.n;
    for (let i = 0; i < n; i++) {
      const o = i * SS; d[o + 6] += dt;
      if (d[o + 6] >= d[o + 7]) { n--; if (i < n) d.copyWithin(o, n * SS, n * SS + SS); i--; continue; }
      const k = Math.max(0, 1 - d[o + 16] * dt); d[o + 3] *= k; d[o + 4] = d[o + 4] * k - d[o + 15] * dt; d[o + 5] *= k;
      d[o] += d[o + 3] * dt; d[o + 1] += d[o + 4] * dt; d[o + 2] += d[o + 5] * dt;
      const sp = Math.hypot(d[o + 3], d[o + 4], d[o + 5]); if (sp > .05) { d[o + 17] = d[o + 3] / sp; d[o + 18] = d[o + 4] / sp; d[o + 19] = d[o + 5] / sp; }
      const u = d[o + 6] / d[o + 7], L = d[o + 9] + sp * d[o + 10], fade = d[o + 14] * (1 - u) * (1 - u * .5);
      this.set(i, d[o] - d[o + 17] * L, d[o + 1] - d[o + 18] * L, d[o + 2] - d[o + 19] * L, d[o], d[o + 1], d[o + 2], d[o + 11], d[o + 12], d[o + 13] * (1 - u * .6), fade, d[o + 8]);
    }
    this.n = n; this.done(n);
  }
}

/* ---------- weapon classes ---------- */
/* tracer colour, width, length, speed; muzzle flash size and forward cone length */
const TR = {
  rifle: { c: [1, .85, .5], w: .14, len: 4.5, spd: 260, fl: .6, cone: 1.1 },
  mg: { c: [1, .5, .18], w: .2, len: 6.5, spd: 240, fl: .75, cone: 1.7 },
  sniper: { c: [.85, .92, 1], w: .1, len: 16, spd: 520, fl: .8, cone: 2.2 },
  auto: { c: [1, .58, .22], w: .3, len: 7, spd: 200, fl: .9, cone: 2.6 },
  laser: { c: [1, .3, .25], w: .3, len: 30, spd: 2000, fl: .6, cone: 0 },
};
const _cls = new WeakMap();
export function wclass(w) {
  if (!w) return 'rifle'; let c = _cls.get(w); if (c) return c;
  const p = w.proj, t = w.type;
  if (p === 'tracer') c = t === 'autocannon' ? 'auto' : t === 'bullet' && w.dmg >= 80 ? 'sniper' : t === 'bullet' && (w.reload <= .25 || w.aa) ? 'mg' : 'rifle';
  else if (p === 'shell') c = t === 'arty' ? 'howitzer' : 'tank';
  else if (p === 'arc') c = 'arty';
  else if (p === 'scud') c = 'scud';
  else if (p === 'rocket') c = t === 'thermo' ? 'thermo' : t === 'rocket' && !w.splash ? 'rpg' : t === 'rocket' ? 'mlrs' : 'rpg';
  else if (p === 'missile') c = t === 'sam' ? 'sam' : t === 'bomb' ? 'bomb' : 'atgm';
  else if (p === 'beam' || p === 'pulse' || p === 'plant') c = 'laser';
  else c = t === 'kamikaze' ? 'bomb' : 'rifle';
  if (c === 'rpg' && w.range > 26 && w.splash) c = 'mlrs';
  _cls.set(w, c); return c;
}

export function createFx(scene) {
  const smoke = new Particles(scene, 3200, puffTex(), false, 10), glow = new Particles(scene, 2200, glowTex(), true, 12, false, .55);
  const flashP = new Particles(scene, 500, flashTex(), true, 14, false, .25), gglow = new Particles(scene, 260, glowTex(), true, 3, true), shock = new Particles(scene, 160, ringTex(), false, 4, true);
  const streaks = new Streaks(scene, 1800, 13);
  /* fireballs: cloud texture, emissive colour (can exceed 1) over a mostly covered background so they read as solid fire */
  const fireP = new Particles(scene, 1100, puffTex(), true, 11, false, .85);
  const fireball = (x, y, z, vx, vy, vz, life, s0, s1, heat = 1, grav = -1.5, drag = 2.5) => { const h = heat * rnd(.8, 1.2); fireP.emit(x, y, z, vx, vy, vz, life, s0, s1, 1.7 * h, (.45 + Math.random() * .45) * h, .07 * h, 1, grav, drag); };
  const rnd = (a, b) => a + Math.random() * (b - a);
  let lod = 1, ground = () => 0;
  const N = n => Math.max(1, Math.round(n * lod));

  /* ---------- lights: a fixed pool so materials never recompile ---------- */
  const LN = 4, lights = [];
  for (let i = 0; i < LN; i++) { const l = new THREE.PointLight(0xffaa66, 0, 20, 2); l.visible = true; scene.add(l); lights.push({ l, t: 0, dur: 1, i0: 0 }); }
  let lightsOn = true;
  function light(x, y, z, r, g, b, inten, dist, dur) {
    if (!lightsOn) return; let best = lights[0], bv = 1e9;
    for (const L of lights) { const v = L.t >= L.dur ? -1 : L.i0 * (1 - L.t / L.dur); if (v < bv) { bv = v; best = L; } }
    if (bv > inten) return; best.l.position.set(x, y, z); best.l.color.setRGB(r, g, b); best.l.distance = dist; best.i0 = inten; best.t = 0; best.dur = dur; best.l.intensity = inten;
  }

  /* ---------- tracers ---------- */
  const TM = 400, tseg = new Segs(scene, TM, 13), tracers = [];
  function tracer(x0, y0, z0, x1, y1, z1, heavy, cls, hit) {
    if (tracers.length >= TM || !Number.isFinite(x0 + y0 + z0 + x1 + y1 + z1)) return; const L = Math.hypot(x1 - x0, y1 - y0, z1 - z0) || 1, P = TR[cls] || (heavy ? TR.auto : TR.rifle);
    tracers.push({ x0, y0, z0, x1, y1, z1, t: 0, dur: Math.max(.04, L / P.spd), w: P.w, len: Math.min(.8, P.len / L), c: P.c, hit, done: !hit });
  }

  /* ---------- decals + shock rings ---------- */
  const DM = 220, dmesh = new THREE.InstancedMesh(new THREE.PlaneGeometry(1, 1).rotateX(-Math.PI / 2), new THREE.MeshBasicMaterial({ map: scorchTex(), transparent: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -4, polygonOffsetUnits: -4, opacity: .62 }), DM);
  dmesh.frustumCulled = false; dmesh.count = 0; dmesh.renderOrder = 2; scene.add(dmesh); let dn = 0; const _m = new THREE.Matrix4(), _q = new THREE.Quaternion(), _v = new THREE.Vector3(), _s = new THREE.Vector3(), _e = new THREE.Euler();
  function scorch(x, y, z, size) { _e.set(0, Math.random() * TAU, 0); _q.setFromEuler(_e); _m.compose(_v.set(x, y + .08, z), _q, _s.set(size, 1, size)); dmesh.setMatrixAt(dn % DM, _m); dn++; dmesh.count = Math.min(dn, DM); dmesh.instanceMatrix.needsUpdate = true; }
  const rings = [], ringGeo = new THREE.RingGeometry(.82, 1, 40).rotateX(-Math.PI / 2);
  function ring(x, y, z, size, col = 0xffd9a0, dur = .5) {
    let r = rings.find(r => !r.on);
    if (!r) { if (rings.length > 14) return; r = { m: new THREE.Mesh(ringGeo, new THREE.MeshBasicMaterial({ transparent: true, depthWrite: false, blending: THREE.AdditiveBlending, side: THREE.DoubleSide })) }; r.m.renderOrder = 11; scene.add(r.m); rings.push(r); }
    r.on = true; r.t = 0; r.dur = dur; r.size = size; r.m.visible = true; r.m.position.set(x, y + .3, z); r.m.material.color.setHex(col);
  }
  /* flat dust shockwave and the light a blast throws on the ground: both lie on the terrain */
  const shockwave = (x, y, z, size, dur = .55, a = .55, r = .72, g = .64, b = .52) => shock.emit(x, y + .25, z, 0, 0, 0, dur, size * .3, size * 2, r, g, b, a);
  const groundGlow = (x, y, z, size, dur, r = 1, g = .5, b = .16, a = .6) => gglow.emit(x, y + .2, z, 0, 0, 0, dur, size * 2, size * 2.6, r, g, b, a);

  /* ---------- debris: tumbling chunks that bounce on the ground ---------- */
  const DB = 280, DS = 16, dd = new Float32Array(DB * DS); let dbn = 0;
  const dgeo = new THREE.DodecahedronGeometry(.5, 0).scale(1, .6, .8), dbm = new THREE.InstancedMesh(dgeo, new THREE.MeshStandardMaterial({ roughness: .95, metalness: .1, flatShading: true }), DB);
  dbm.instanceColor = new THREE.InstancedBufferAttribute(new Float32Array(DB * 3), 3); dbm.count = 0; dbm.frustumCulled = false; dbm.castShadow = false; scene.add(dbm);
  const _ax = new THREE.Vector3(), _c = new THREE.Color();
  /* x y z vx vy vz ax ay az spin ang life age size trail rest */
  function chunk(x, y, z, vx, vy, vz, size, life, col, trail = 0) {
    if (dbn >= DB) return; const o = dbn * DS; _ax.set(rnd(-1, 1), rnd(-1, 1), rnd(-1, 1)).normalize();
    dd[o] = x; dd[o + 1] = y; dd[o + 2] = z; dd[o + 3] = vx; dd[o + 4] = vy; dd[o + 5] = vz; dd[o + 6] = _ax.x; dd[o + 7] = _ax.y; dd[o + 8] = _ax.z; dd[o + 9] = rnd(6, 16); dd[o + 10] = 0; dd[o + 11] = life; dd[o + 12] = 0; dd[o + 13] = size; dd[o + 14] = trail; dd[o + 15] = 0;
    _c.setHex(col).multiplyScalar(rnd(.7, 1.1)); dbm.instanceColor.setXYZ(dbn, _c.r, _c.g, _c.b); dbn++;
  }
  function updDebris(dt) {
    let n = dbn;
    for (let i = 0; i < n; i++) {
      let o = i * DS; dd[o + 12] += dt;
      if (dd[o + 12] >= dd[o + 11]) { n--; if (i < n) { dd.copyWithin(o, n * DS, n * DS + DS); dbm.instanceColor.setXYZ(i, dbm.instanceColor.getX(n), dbm.instanceColor.getY(n), dbm.instanceColor.getZ(n)); } i--; continue; }
      if (!dd[o + 15]) {
        dd[o + 4] -= 24 * dt; dd[o] += dd[o + 3] * dt; dd[o + 1] += dd[o + 4] * dt; dd[o + 2] += dd[o + 5] * dt; dd[o + 10] += dd[o + 9] * dt;
        const gy = ground(dd[o], dd[o + 2]) + dd[o + 13] * .25;
        if (dd[o + 1] < gy) { dd[o + 1] = gy; if (dd[o + 4] < -3) { dd[o + 4] *= -.32; dd[o + 3] *= .55; dd[o + 5] *= .55; dd[o + 9] *= .6; } else dd[o + 15] = 1; }
        if (dd[o + 14] && Math.random() < dt * 30) { if (dd[o + 14] > 1) glow.emit(dd[o], dd[o + 1], dd[o + 2], 0, .5, 0, .25, dd[o + 13] * 1.4, dd[o + 13] * .5, 1, .55, .18, .9); smoke.emit(dd[o], dd[o + 1], dd[o + 2], rnd(-.2, .2), rnd(.2, .8), rnd(-.2, .2), rnd(.6, 1.3), dd[o + 13] * .8, dd[o + 13] * 2.6, .22, .21, .2, .45, -.2, .6); }
      }
      const u = dd[o + 12] / dd[o + 11], s = dd[o + 13] * (u > .8 ? (1 - u) * 5 : 1);
      _ax.set(dd[o + 6], dd[o + 7], dd[o + 8]); _q.setFromAxisAngle(_ax, dd[o + 10]); _m.compose(_v.set(dd[o], dd[o + 1], dd[o + 2]), _q, _s.set(s, s, s)); dbm.setMatrixAt(i, _m);
    }
    dbn = n; dbm.count = n; dbm.instanceMatrix.needsUpdate = true; if (dbm.instanceColor) dbm.instanceColor.needsUpdate = true;
  }
  const DIRT = 0x6e5a42, ROCK = 0x8a8072, METAL = 0x3a3a36, CONC = 0xa9a294;

  /* ---------- small building blocks ---------- */
  const puff = (x, y, z, s, r, g, b, a = .5, life = 1.6, vy = 1.5) => smoke.emit(x + rnd(-.3, .3) * s, y, z + rnd(-.3, .3) * s, rnd(-.4, .4), vy * rnd(.7, 1.3), rnd(-.4, .4), life * rnd(.8, 1.2), s * .5, s * 1.9, r, g, b, a, -.2, .3);
  const fire = (x, y, z, s) => fireball(x + rnd(-.4, .4) * s, y, z + rnd(-.4, .4) * s, rnd(-.3, .3), rnd(1.5, 3.5), rnd(-.3, .3), rnd(.35, .65), s * .9, s * .35, .85, -.5, .5);
  /* sparks are streaks now: fast, gravity-bent, they read as hot metal */
  const spark = (x, y, z, n = 4, sp = 6) => { for (let i = 0; i < n; i++) streaks.emit(x, y, z, rnd(-1, 1) * sp, rnd(.3, 1.2) * sp, rnd(-1, 1) * sp, rnd(.15, .45), .07, .05, .035, 1, rnd(.65, .9), .4, 1, 22, .8); };
  const flash = (x, y, z, s, r = 1, g = .8, b = .5, life = .12) => glow.emit(x, y, z, 0, 0, 0, life, s, s * 1.6, r, g, b, 1);
  const star = (x, y, z, s, life = .06, r = 1, g = .78, b = .45) => flashP.emit(x, y, z, 0, 0, 0, life, s, s * 1.25, r, g, b, .85);
  function burst(x, y, z, n, sp, life, w, col, grav = 18, up = .6) { for (let i = 0; i < n; i++) { const a = Math.random() * TAU, h = Math.random(), r = Math.sqrt(1 - h * h); streaks.emit(x, y, z, Math.cos(a) * r * sp * rnd(.4, 1), (h * up + (1 - up) * rnd(-.2, 1)) * sp, Math.sin(a) * r * sp * rnd(.4, 1), life * rnd(.5, 1.2), w, .1, .045, col[0], col[1], col[2], 1, grav, .9); } }
  function dirtSpurt(x, y, z, s) {
    for (let i = 0; i < N(3); i++) smoke.emit(x + rnd(-.2, .2) * s, y + .1, z + rnd(-.2, .2) * s, rnd(-.8, .8) * s, rnd(2, 5) * s, rnd(-.8, .8) * s, rnd(.5, 1), s * .4, s * 1.4, .56, .48, .38, .55, 6, 2);
    for (let i = 0; i < N(3); i++) streaks.emit(x, y + .1, z, rnd(-2, 2) * s, rnd(4, 8) * s, rnd(-2, 2) * s, rnd(.3, .5), .07 * s + .03, .1, .04, .42, .34, .24, .8, 24, .5);
  }

  /* ---------- muzzle effects per weapon class ---------- */
  function cone(x, y, z, dx, dy, dz, L, w, life, r = 1, g = .7, b = .35) { streaks.emit(x + dx * L, y + dy * L, z + dz * L, dx * .5, dy * .5, dz * .5, life, w, L, 0, r, g, b, .7, 0, 0); }
  function muzzleFx(cls, x, y, z, dx, dy, dz) {
    const gy = ground(x, z), P = TR[cls];
    if (P) {   /* small arms and autocannons */
      const s = P.fl * rnd(.85, 1.15);
      star(x + dx * s * .3, y + dy * s * .3, z + dz * s * .3, s * 1.6, cls === 'mg' ? .045 : .055);
      if (P.cone) cone(x, y, z, dx, dy, dz, P.cone * rnd(.7, 1.2), s * .55, .05);
      if (cls === 'auto' || cls === 'sniper') { light(x, y + .5, z, 1, .7, .4, cls === 'auto' ? 25 : 18, 10, .08); for (let i = 0; i < N(cls === 'sniper' ? 4 : 2); i++) smoke.emit(x + dx * rnd(.5, 1.5), y, z + dz * rnd(.5, 1.5), dx * rnd(1, 3) + rnd(-.4, .4), rnd(.2, .8), dz * rnd(1, 3) + rnd(-.4, .4), rnd(.8, 1.6), .4, rnd(1.4, 2.2), .82, .8, .76, .3, -.2, 1.4); }
      if (cls === 'sniper' && y - gy < 2.5) for (let i = 0; i < N(5); i++) { const a = Math.random() * TAU; smoke.emit(x, gy + .2, z, Math.cos(a) * rnd(1, 3) + dx * 2, rnd(.1, .5), Math.sin(a) * rnd(1, 3) + dz * 2, rnd(.8, 1.4), .5, 1.8, .66, .58, .46, .4, 0, 2); }
      if (cls === 'mg' && Math.random() < .35) smoke.emit(x, y, z, dx * 2, rnd(.2, .6), dz * 2, rnd(.6, 1), .2, .9, .85, .83, .8, .22, -.2, 1.5);
      if (cls === 'rifle' && Math.random() < .3) smoke.emit(x, y, z, dx * 1.5, .4, dz * 1.5, .7, .15, .7, .85, .83, .8, .2, -.2, 1.5);
      return;
    }
    if (cls === 'tank' || cls === 'howitzer' || cls === 'arty') {
      const big = cls === 'arty' ? 1.35 : cls === 'howitzer' ? 1.15 : 1, s = 1.9 * big;
      star(x + dx * s * .6, y + dy * s * .6, z + dz * s * .6, s * 1.8, .08, 1, .7, .35);
      for (let i = 0; i < N(4); i++) fireball(x + dx * s * rnd(.4, 1.4), y + dy * s, z + dz * s * rnd(.4, 1.4), dx * rnd(4, 9), dy * 6 + rnd(0, .5), dz * rnd(4, 9), rnd(.1, .18), s * .5, s * rnd(.9, 1.3), 1.2, 0, 4);
      cone(x, y, z, dx, dy, dz, 4.5 * big, s * .6, .09, 1, .6, .25); cone(x, y, z, dx, dy, dz, 2.6 * big, s * .3, .12, 1, .9, .7);
      /* muzzle-brake side jets */
      const px = -dz, pz = dx, pl = Math.hypot(px, pz) || 1;
      for (const sd of [-1, 1]) cone(x + dx * .3, y, z + dz * .3, px / pl * sd, 0, pz / pl * sd, 1.6 * big, s * .45, .08, 1, .7, .35);
      /* the smoke ring that rolls off the barrel, then hangs */
      for (let i = 0; i < N(14 * big); i++) { const a = Math.random() * TAU, r = rnd(.6, 1.2), ux = px / pl * Math.cos(a) * r, uy = Math.sin(a) * r; smoke.emit(x + dx * rnd(.5, 2.5), y, z + dz * rnd(.5, 2.5), dx * rnd(3, 9) + ux * 3, dy * rnd(3, 9) + uy * 2 + .4, dz * rnd(3, 9) + pz / pl * Math.cos(a) * r * 3, rnd(1.8, 3.4) * big, 1, rnd(3, 4.5) * big, .8, .78, .74, .5, -.15, 1.6); }
      /* the blast kicks the dust off the ground around the gun */
      if (y - gy < 4) { shockwave(x, gy, z, 3.2 * big, .5, .45); for (let i = 0; i < N(14 * big); i++) { const a = Math.random() * TAU, sp = rnd(4, 9); smoke.emit(x, gy + .3, z, Math.cos(a) * sp + dx * 4, rnd(.2, 1), Math.sin(a) * sp + dz * 4, rnd(.9, 1.8), 1, rnd(2.5, 4), .66, .58, .46, .45, 0, 2.4); } }
      for (let i = 0; i < N(8); i++) streaks.emit(x + dx * 2, y + dy * 2, z + dz * 2, dx * rnd(14, 26) + rnd(-3, 3), dy * rnd(14, 26) + rnd(0, 4), dz * rnd(14, 26) + rnd(-3, 3), rnd(.2, .5), .06, .05, .04, 1, .7, .3, 1, 16, .6);
      groundGlow(x + dx * 2, gy, z + dz * 2, 2.2 * big, .14, 1, .5, .18, .5); light(x + dx * 2, y + 1, z + dz * 2, 1, .62, .32, 50 * big, 18, .16);
      return;
    }
    /* rockets and missiles: dx,dy,dz points backwards along the exhaust */
    const heavy = cls === 'mlrs' || cls === 'thermo' || cls === 'scud', s = heavy ? 1.4 : 1;
    star(x, y, z, 1.8 * s, .07, 1, .7, .35); for (let i = 0; i < N(3); i++) fireball(x + dx * rnd(0, 1.5), y, z + dz * rnd(0, 1.5), dx * rnd(2, 5), rnd(.2, 1), dz * rnd(2, 5), rnd(.15, .28), .8 * s, rnd(1.8, 2.6) * s);
    cone(x, y, z, dx, dy, dz, 3 * s, .9 * s, .12, 1, .6, .25);
    for (let i = 0; i < N(heavy ? 9 : 6); i++) smoke.emit(x + dx * rnd(.5, 2), y, z + dz * rnd(.5, 2), dx * rnd(3, 9) + rnd(-1, 1), rnd(.2, 1.4), dz * rnd(3, 9) + rnd(-1, 1), rnd(1.6, 3) * s, .8, rnd(2.5, 4) * s, .84, .82, .78, .5, -.1, 1.4);
    if (y - gy < 4) { for (let i = 0; i < N(heavy ? 10 : 6); i++) { const a = Math.random() * TAU, sp = rnd(2, 6); smoke.emit(x + dx * 2, gy + .3, z + dz * 2, Math.cos(a) * sp + dx * 5, rnd(.2, .8), Math.sin(a) * sp + dz * 5, rnd(.9, 1.7), .8, rnd(2.2, 3.4), .66, .58, .46, .42, 0, 2.2); } }
    groundGlow(x, gy, z, 1.6 * s, .2, 1, .5, .18, .5); light(x, y + 1, z, 1, .6, .3, 35 * s, 16, .25);
  }

  /* ---------- small-arms hits, spawned when the tracer arrives ---------- */
  function bulletHit(cls, x, y, z, surf) {
    if (surf === 'ground') { dirtSpurt(x, y, z, cls === 'sniper' ? 1.1 : cls === 'auto' ? 1 : .6); return; }
    if (cls === 'auto') {
      star(x, y, z, 1.4, .06, 1, .7, .35); glow.emit(x, y, z, 0, .6, 0, .22, .8, 1.8, 1, .55, .2, 1); spark(x, y, z, N(6), 7);
      smoke.emit(x, y, z, rnd(-.3, .3), rnd(.5, 1.2), rnd(-.3, .3), rnd(.8, 1.4), .6, 2, .3, .29, .28, .45, -.2, .6);
      if (surf === 'bld') chunk(x, y, z, rnd(-3, 3), rnd(3, 7), rnd(-3, 3), rnd(.15, .3), rnd(1.5, 2.5), CONC);
      return;
    }
    if (surf === 'veh') { star(x, y, z, cls === 'sniper' ? 1 : .55, .04, 1, .85, .6); spark(x, y, z, N(cls === 'sniper' ? 7 : 3), cls === 'sniper' ? 8 : 6); return; }
    if (surf === 'bld') { smoke.emit(x, y, z, rnd(-.5, .5), rnd(.3, 1), rnd(-.5, .5), rnd(.6, 1.1), .3, 1.3, .7, .68, .63, .5, 2, 1.5); spark(x, y, z, N(1), 4); if (Math.random() < .25) chunk(x, y, z, rnd(-2, 2), rnd(2, 5), rnd(-2, 2), .12, 1.6, CONC); return; }
    if (surf === 'inf') { smoke.emit(x, y, z, rnd(-.3, .3), rnd(.2, .6), rnd(-.3, .3), .5, .2, .8, .5, .42, .34, .45, 1, 1.5); if (cls === 'sniper') { smoke.emit(x, y, z, rnd(-.3, .3), .4, rnd(-.3, .3), .6, .3, 1.1, .45, .12, .1, .5, 1, 1.5); } return; }
    if (surf === 'air') { spark(x, y, z, N(2), 5); }
  }

  /* ---------- explosions ---------- */
  /* a ground HE blast: flash, fireball, a dirt column, a surge of dust, debris, sparks, a shockwave, a scorch and a light */
  function heBlast(x, y, z, s, o = {}) {
    const gy = ground(x, z), onG = y - gy < 2.5, dirt = o.dirt !== false && onG, heavy = s > 4;
    star(x, y + .6, z, s * 1.8, .09, 1, .8, .5); glow.emit(x, y + .5, z, 0, 0, 0, .18, s * 1.2, s * 2.6, 1, .7, .4, .8);
    /* fireball: hot core rolling upward, cooling to orange */
    const nf = N(clamp(s * 2.6, 6, 30));
    for (let i = 0; i < nf; i++) { const a = Math.random() * TAU, sp = rnd(.3, 1) * s * .9; fireball(x + Math.cos(a) * s * .15, y + .4, z + Math.sin(a) * s * .15, Math.cos(a) * sp, rnd(.6, 1.8) * s * .55, Math.sin(a) * sp, rnd(.4, .85), s * .5, s * rnd(.9, 1.5), i < 3 ? 1.4 : 1); }
    /* dark smoke that billows up after the fireball */
    const ns = N(clamp(s * 1.8, 5, 22));
    for (let i = 0; i < ns; i++) { const a = Math.random() * TAU, sp = rnd(.2, .8) * s * .5; smoke.emit(x, y + .5 + rnd(0, s * .3), z, Math.cos(a) * sp, rnd(1, 2.6) + s * .25, Math.sin(a) * sp, rnd(1.8, 3.4) + (heavy ? 1.6 : 0), s * .5, s * rnd(1.1, 1.8), .2, .19, .18, .5, -.5, .9); }
    if (dirt) {
      /* a column of earth thrown straight up, then falling back */
      for (let i = 0; i < N(clamp(s * 2, 4, 20)); i++) smoke.emit(x + rnd(-.3, .3) * s, gy + .5, z + rnd(-.3, .3) * s, rnd(-1, 1) * s * .3, rnd(5, 11) * (.6 + s * .08), rnd(-1, 1) * s * .3, rnd(1.1, 2), s * .35, s * rnd(.9, 1.4), .36, .29, .21, .7, 7, 1.4);
      for (let i = 0; i < N(clamp(s * 2, 4, 18)); i++) { const a = Math.random() * TAU, sp = rnd(3, 6) + s * .9; smoke.emit(x, gy + .3, z, Math.cos(a) * sp, rnd(.3, 1.2), Math.sin(a) * sp, rnd(1, 2), s * .4, s * 1.4, .5, .43, .33, .5, 0, 2.2); }
      for (let i = 0; i < N(clamp(s * 2.2, 4, 18)); i++) { const a = Math.random() * TAU, sp = rnd(3, 9) * (.5 + s * .1); chunk(x + Math.cos(a) * .4, gy + .5, z + Math.sin(a) * .4, Math.cos(a) * sp, rnd(6, 14) * (.6 + s * .06), Math.sin(a) * sp, rnd(.14, .34) * (.7 + s * .08), rnd(2, 3.5), i & 1 ? DIRT : ROCK, i % 5 === 0 ? 1 : 0); }
      shockwave(x, gy, z, s * 1.6, .5 + s * .03); scorch(x, gy, z, s * 2.1); groundGlow(x, gy, z, s * 1.4, .35 + s * .02);
    }
    if (o.metal) for (let i = 0; i < N(o.metal); i++) { const a = Math.random() * TAU, sp = rnd(4, 10); chunk(x, y + .5, z, Math.cos(a) * sp, rnd(6, 13), Math.sin(a) * sp, rnd(.18, .4), rnd(2.5, 4), METAL, 2); }
    /* hot fragments */
    burst(x, y + .4, z, N(clamp(s * 3, 8, 34)), 12 + s * 1.5, .7, .07, [1, .75, .35], 20, .7);
    light(x, y + 3 + s * .4, z, 1, .58, .28, 25 + s * 10, 12 + s * 4, .32 + s * .03);
  }
  /* kinetic penetrator on armour: white-hot flash, a shower of sparks, a puff of black smoke */
  function apHit(x, y, z) {
    star(x, y, z, 2.6, .07, 1, .9, .7); for (let i = 0; i < N(4); i++) fireball(x, y, z, rnd(-1, 1), rnd(.5, 1.5), rnd(-1, 1), rnd(.25, .45), .8, rnd(1.6, 2.4), 1.2);
    burst(x, y, z, N(26), 16, .55, .06, [1, .82, .5], 22, .55);
    for (let i = 0; i < N(6); i++) smoke.emit(x, y, z, rnd(-1, 1), rnd(.6, 2), rnd(-1, 1), rnd(1.2, 2.4), .8, rnd(2.4, 3.4), .16, .15, .14, .55, -.3, .8);
    for (let i = 0; i < N(3); i++) chunk(x, y, z, rnd(-5, 5), rnd(4, 9), rnd(-5, 5), rnd(.12, .22), rnd(2, 3), METAL, 2);
    light(x, y + 1, z, 1, .75, .5, 50, 14, .18);
  }
  /* shaped-charge warhead: a bright jet and a fireball */
  function heatHit(x, y, z, s) {
    star(x, y, z, 2.6 * s, .08, 1, .78, .45);
    for (let i = 0; i < N(10); i++) { const a = Math.random() * TAU, sp = rnd(.5, 2.5) * s; fireball(x, y, z, Math.cos(a) * sp, rnd(.6, 2.6), Math.sin(a) * sp, rnd(.35, .65), 1.2 * s, rnd(2, 3) * s); }
    burst(x, y, z, N(22), 14, .6, .065, [1, .75, .4], 20, .6);
    for (let i = 0; i < N(8); i++) smoke.emit(x, y + .3, z, rnd(-1, 1), rnd(1, 2.5), rnd(-1, 1), rnd(1.6, 3), s, rnd(2.6, 3.8) * s, .22, .21, .2, .5, -.4, .8);
    const gy = ground(x, z); if (y - gy < 3) { groundGlow(x, gy, z, 2.5 * s, .3); shockwave(x, gy, z, 2.8 * s, .45, .35); }
    light(x, y + 1.5, z, 1, .6, .3, 55 * s, 16, .28);
  }
  /* airburst: flak or a missile meeting an aircraft */
  function flak(x, y, z, s) {
    star(x, y, z, s * 2.4, .08, 1, .85, .6); for (let i = 0; i < N(5); i++) fireball(x, y, z, rnd(-2, 2), rnd(-1, 2), rnd(-2, 2), rnd(.2, .4), s * .8, s * rnd(1.6, 2.4), 1.1, 0, 3);
    for (let i = 0; i < N(8); i++) smoke.emit(x + rnd(-.4, .4) * s, y + rnd(-.4, .4) * s, z + rnd(-.4, .4) * s, rnd(-1, 1), rnd(-.2, .6), rnd(-1, 1), rnd(2, 3.4), s * .7, s * rnd(1.8, 2.6), .14, .13, .13, .6, .2, .9);
    burst(x, y, z, N(18), 13, .9, .06, [1, .75, .35], 14, .1);
    light(x, y, z, 1, .6, .3, 40, 20, .25);
  }

  function boom(x, y, z, size, kind = 'he') {
    const s = size;
    if (kind === 'smoke') { for (let i = 0; i < 36; i++) { const ang = Math.random() * TAU, r = Math.sqrt(Math.random()) * s; smoke.emit(x + Math.cos(ang) * r * .4, y + .6, z + Math.sin(ang) * r * .4, Math.cos(ang) * rnd(1.5, 4), rnd(.4, 1.4), Math.sin(ang) * rnd(1.5, 4), rnd(5, 7), s * .4, s * 1.1, .78, .79, .8, .75, 0, 1.2); } return; }
    if (kind === 'dust') { for (let i = 0; i < 10; i++) { const a = Math.random() * TAU; smoke.emit(x, y + .3, z, Math.cos(a) * rnd(1, 4), rnd(.5, 2), Math.sin(a) * rnd(1, 4), rnd(.8, 1.6), s * .5, s * 1.6, .66, .6, .5, .5, 0, 1.5); } return; }
    if (kind === 'mega') {
      /* strategic strike: flash, fireball, a rising column with a cap, a ground surge and thrown debris */
      star(x, y + 3, z, s * 5, .18, 1, .95, .85);
      glow.emit(x, y + 2, z, 0, 0, 0, .3, s * 2, s * 6.5, 1, .96, .82, 1); glow.emit(x, y + 3, z, 0, 2, 0, 1.3, s * 1.1, s * 3, 1, .58, .2, .9); ring(x, y, z, s * 2.8, 0xfff0d0, .7); ring(x, y, z, s * 1.7, 0xff9040, 1.4);
      shockwave(x, y, z, s * 3, 1.1, .6); groundGlow(x, y, z, s * 2.2, 1.2);
      for (let i = 0; i < 70; i++) fireball(x + rnd(-.3, .3) * s, y + rnd(0, s * .5), z + rnd(-.3, .3) * s, rnd(-1.5, 1.5), rnd(4, 15), rnd(-1.5, 1.5), rnd(.8, 2.3), rnd(2, 4), rnd(4, 8), 1, -1, .9);
      for (let i = 0; i < 46; i++) smoke.emit(x + rnd(-.22, .22) * s, y + rnd(0, 3), z + rnd(-.22, .22) * s, rnd(-.8, .8), rnd(5, 12), rnd(-.8, .8), rnd(4, 7.5), rnd(3, 5), rnd(7, 12), .2, .19, .18, .6, -.5, .5);
      for (let i = 0; i < 18; i++) { const a = Math.random() * TAU; smoke.emit(x + Math.cos(a) * s * .3, y + s * 1.6 + rnd(0, 3), z + Math.sin(a) * s * .3, Math.cos(a) * rnd(2, 5), rnd(3, 6), Math.sin(a) * rnd(2, 5), rnd(5, 8), rnd(4, 6), rnd(9, 14), .24, .22, .2, .55, -.2, .7); }
      for (let i = 0; i < 40; i++) { const a = Math.random() * TAU, sp = rnd(8, 19); smoke.emit(x, y + .5, z, Math.cos(a) * sp, rnd(.5, 2), Math.sin(a) * sp, rnd(1.6, 3), s * .3, s * 1.2, .6, .54, .46, .5, 0, 2.4); }
      burst(x, y + 1, z, 70, 26, 1.4, .1, [1, .75, .35], 22, .8);
      for (let i = 0; i < 26; i++) { const a = Math.random() * TAU, sp = rnd(6, 18); chunk(x, y + 1, z, Math.cos(a) * sp, rnd(10, 24), Math.sin(a) * sp, rnd(.3, .7), rnd(3, 5), i & 1 ? DIRT : ROCK, i % 3 === 0 ? 2 : 0); }
      for (let i = 0; i < 8; i++) { const a = Math.random() * TAU, r = Math.random() * s * .7; scorch(x + Math.cos(a) * r, y, z + Math.sin(a) * r, rnd(6, 10)); }
      light(x, y + 8, z, 1, .7, .45, 500, 80, 1.2);
      return;
    }
    if (kind === 'thermo') {
      star(x, y + 2, z, s * 3, .14, 1, .85, .6);
      glow.emit(x, y + 2, z, 0, 0, 0, .5, s * 1.2, s * 3.4, 1, .8, .5, 1); ring(x, y, z, s * 1.3, 0xffb060, .9); shockwave(x, y, z, s * 1.6, .7, .5); groundGlow(x, y, z, s * 1.6, .9, 1, .5, .15);
      for (let i = 0; i < 90; i++) { const a = Math.random() * TAU, r = Math.sqrt(Math.random()) * s; fireball(x + Math.cos(a) * r, y + rnd(.3, 2), z + Math.sin(a) * r, rnd(-1, 1), rnd(2, 9), rnd(-1, 1), rnd(.8, 2.4), rnd(2, 5), rnd(4, 9), 1, -1, .8); }
      for (let i = 0; i < 60; i++) { const a = Math.random() * TAU, r = Math.sqrt(Math.random()) * s; smoke.emit(x + Math.cos(a) * r, y + rnd(1, 4), z + Math.sin(a) * r, rnd(-1, 1), rnd(2, 6), rnd(-1, 1), rnd(3, 6), rnd(3, 5), rnd(6, 10), .34, .32, .3, .5, -.4, .4); }
      for (let i = 0; i < 12; i++) { const a = Math.random() * TAU, r = Math.random() * s * .8; scorch(x + Math.cos(a) * r, y, z + Math.sin(a) * r, rnd(5, 9)); }
      light(x, y + 4, z, 1, .55, .2, 260, 50, .9);
      return;
    }
    if (kind === 'air') { flak(x, y, z, Math.max(1, s * .8)); return; }
    heBlast(x, y, z, s, { metal: kind === 'big' ? 3 : 0 });
  }
  /* thermobaric rocket: a fuel-air fireball that hangs, with a pressure ring */
  function thermoHit(x, y, z, s) {
    const gy = ground(x, z);
    star(x, y + 1, z, s * 2.6, .1, 1, .85, .6); glow.emit(x, y + 1, z, 0, 0, 0, .35, s * 1.2, s * 3, 1, .82, .55, 1);
    for (let i = 0; i < N(26); i++) { const a = Math.random() * TAU, r = Math.sqrt(Math.random()) * s * .8; fireball(x + Math.cos(a) * r, gy + rnd(.3, 2), z + Math.sin(a) * r, rnd(-1, 1), rnd(1.5, 5), rnd(-1, 1), rnd(.8, 1.7), rnd(1.5, 3), rnd(3, 6), 1.1, -1, .9); }
    for (let i = 0; i < N(14); i++) { const a = Math.random() * TAU, r = Math.sqrt(Math.random()) * s * .7; smoke.emit(x + Math.cos(a) * r, gy + rnd(1, 3), z + Math.sin(a) * r, rnd(-1, 1), rnd(1.5, 4), rnd(-1, 1), rnd(2.4, 4.4), rnd(2, 3), rnd(5, 8), .25, .23, .21, .55, -.4, .5); }
    shockwave(x, gy, z, s * 1.8, .55, .5); groundGlow(x, gy, z, s * 1.5, .7, 1, .5, .15); scorch(x, gy, z, s * 2.2);
    burst(x, y + .5, z, N(16), 12, .7, .07, [1, .7, .3], 18, .7);
    light(x, y + 3, z, 1, .55, .22, 130, 28, .6);
  }

  /* impact of a sim projectile, by weapon class and what it hit */
  function impact(cls, x, y, z, surf, size, air) {
    if (air) { flak(x, y, z, cls === 'sam' ? 1.6 : 1.2); return; }
    if (cls === 'tank') { if (surf === 'veh' || surf === 'bld') apHit(x, y, z); else heBlast(x, y, z, 1.6, { }); if (size > 1.8) heBlast(x, y, z, size); return; }
    if (cls === 'atgm' || cls === 'rpg') { if (size > 1.8 && surf !== 'veh') heBlast(x, y, z, size); else heatHit(x, y, z, cls === 'rpg' ? .85 : 1); return; }
    if (cls === 'thermo') { thermoHit(x, y, z, size); return; }
    if (cls === 'scud') { boom(x, y, z, size, 'mega'); return; }
    if (cls === 'sam') { flak(x, y, z, 1.4); return; }
    heBlast(x, y, z, size, { metal: surf === 'veh' ? 3 : 0 });
  }

  /* ---------- projectiles in flight ---------- */
  const pg = new THREE.CylinderGeometry(.11, .11, 1.3, 6).rotateX(Math.PI / 2), pmesh = new THREE.InstancedMesh(pg, new THREE.MeshStandardMaterial({ color: 0x8a8f94, roughness: .5, metalness: .6 }), 300);
  pmesh.frustumCulled = false; pmesh.count = 0; scene.add(pmesh);
  const PS = { shell: .5, missile: 1, rocket: 1.2, arc: .9, scud: 6, bomb: 2.6, shellfall: 1.2 }, _a = new THREE.Vector3(), Z = new THREE.Vector3(0, 0, 1);
  const trailAt = new WeakMap();   /* render-side trail state per sim projectile, never stored on the projectile itself */
  function projs(G, alpha, dt, vis) {
    let n = 0;
    for (const p of G.projs) {
      if (n >= 300) break; const x = lerp(p.px, p.x, alpha), y = lerp(p.py, p.y, alpha), z = lerp(p.pz, p.z, alpha);
      if (!vis(x, z)) { trailAt.delete(p); continue; }
      const k = p.vis || p.k, s = PS[k] || 1, cls = wclass(p.w); _a.set(p.x - p.px, p.y - p.py, p.z - p.pz); if (_a.lengthSq() < 1e-8) _a.set(0, -1, 0); _a.normalize(); _q.setFromUnitVectors(Z, _a);
      _m.compose(_v.set(x, y, z), _q, _s.set(s, s, k === 'shell' ? 1.6 : s)); pmesh.setMatrixAt(n++, _m);
      let tr = trailAt.get(p); if (!tr) { tr = { x, y, z, d: 0 }; trailAt.set(p, tr); }
      const sx = x - tr.x, sy = y - tr.y, sz = z - tr.z, seg = Math.hypot(sx, sy, sz);
      if (k === 'shell') {
        /* a glowing slug with a short hot streak behind it */
        glow.emit(x, y, z, 0, 0, 0, .05, 1, .5, 1, .75, .35, 1);
        if (seg > .01) streaks.emit(x, y, z, sx / seg * .1, sy / seg * .1, sz / seg * .1, .05, .22, Math.min(seg + 2, 6), 0, 1, .6, .25, .9);
      } else if (k === 'missile' || k === 'rocket' || k === 'scud') {
        const b = k === 'scud' ? 3 : cls === 'thermo' ? 1.4 : 1, sam = cls === 'sam', atgm = cls === 'atgm' || cls === 'rpg';
        const ex = x - _a.x * .8 * s, ey = y - _a.y * .8 * s, ez = z - _a.z * .8 * s;
        glow.emit(ex, ey, ez, 0, 0, 0, .06, rnd(1.3, 1.9) * b, .8 * b, 1, .7, .3, 1);
        streaks.emit(ex, ey, ez, -_a.x * .1, -_a.y * .1, -_a.z * .1, .05, .35 * b, 1.6 * b, 0, 1, .55, .2, 1);
        /* continuous smoke trail, laid by distance travelled so fast missiles do not leave gaps */
        const step = k === 'scud' ? 1.6 : .7, life = k === 'scud' ? 3 : sam ? 2.6 : atgm ? 1.5 : cls === 'thermo' ? 1.8 : 2.2, c = sam ? .9 : cls === 'thermo' ? .45 : .8, sa = k === 'scud' ? .7 : sam ? .5 : .45;
        tr.d += seg; let m = 0;
        while (tr.d > step && m < 16) { tr.d -= step; const u = 1 - tr.d / Math.max(seg, 1e-3); smoke.emit(lerp(tr.x, x, u) - _a.x * s, lerp(tr.y, y, u) - _a.y * s, lerp(tr.z, z, u) - _a.z * s, rnd(-.3, .3), rnd(0, .5), rnd(-.3, .3), life * rnd(.8, 1.2), .45 * b, rnd(1.6, 2.4) * b, c, c * .98, c * .95, sa, -.15, .5); m++; }
        if (tr.d > step) tr.d = 0;
        if (Math.random() < dt * 20) light(ex, ey, ez, 1, .6, .3, 12 * b, 8 * b, .1);
      } else if (k === 'arc' || k === 'shellfall') { glow.emit(x, y, z, 0, 0, 0, .05, .7, .4, 1, .7, .35, .7); if (Math.random() < dt * 30) smoke.emit(x, y, z, 0, 0, 0, .5, .3, .8, .7, .7, .7, .25); }
      tr.x = x; tr.y = y; tr.z = z;
    }
    pmesh.count = n; pmesh.instanceMatrix.needsUpdate = true;
  }

  /* old-style muzzle call kept for callers outside the weapon table (garrison walls, scripted effects) */
  function muzzle(x, y, z, dx, dy, dz, size, smokey) {
    star(x + dx * size * .4, y + dy * size * .4, z + dz * size * .4, size * 1.7, .06);
    cone(x, y, z, dx, dy, dz, size * 2, size * .6, .05);
    if (size > .8) glow.emit(x + dx * size, y + dy * size, z + dz * size, dx * 8, dy * 8, dz * 8, .09, size, size * .4, 1, .7, .3, .9);
    if (smokey) for (let i = 0; i < smokey; i++) smoke.emit(x, y, z, dx * rnd(1, 5) + rnd(-.8, .8), dy * rnd(1, 5) + rnd(0, 1), dz * rnd(1, 5) + rnd(-.8, .8), rnd(.7, 1.5), size * .5, size * rnd(1.4, 2.4), .78, .76, .72, .4, -.3, 1.5);
  }

  /* fill budget: estimate how many screens' worth of particle quads are on screen (after the size clamp) and, past the
     limit, thin out new puffs until the pile-up clears. Keeps a stack of strikes next to the camera from turning one
     frame into a multi-second GPU job. */
  const FILL = 22, _vp = new THREE.Vector3(); let fill = 0;
  function budget(cam) {
    const th = Math.tan(cam.fov * Math.PI / 360) * 2, k = MAXK.value, M = cam.matrixWorldInverse.elements; let a = 0;
    for (const P of [smoke, glow, fireP]) {
      const A = P.aPos.array, S = P.aSR.array;
      for (let i = 0; i < P.n; i++) { const x = A[i * 3], y = A[i * 3 + 1], z = A[i * 3 + 2], d = -(M[2] * x + M[6] * y + M[10] * z + M[14]); if (d < cam.near) continue; const h = Math.min(S[i * 2], d * k) / (d * th); a += h * h; }
    }
    fill = a / (cam.aspect || 1); const t = fill > FILL ? Math.max(.2, FILL / fill) : 1; smoke.thin = glow.thin = fireP.thin = t;
  }
  function update(dt, cam) {
    if (cam) budget(cam);
    smoke.update(dt); glow.update(dt); fireP.update(dt); flashP.update(dt); gglow.update(dt); shock.update(dt); streaks.update(dt); updDebris(dt);
    let n = 0;
    for (let i = 0; i < tracers.length; i++) {
      const t = tracers[i]; t.t += dt / t.dur;
      if (!t.done && t.t >= 1) { t.done = true; const h = t.hit; bulletHit(h.cls, t.x1, t.y1, t.z1, h.surf); }
      if (t.t >= 1 + t.len) continue; tracers[n] = t;
      const h = Math.min(1, t.t), q = Math.max(0, t.t - t.len);
      tseg.set(n, lerp(t.x0, t.x1, q), lerp(t.y0, t.y1, q), lerp(t.z0, t.z1, q), lerp(t.x0, t.x1, h), lerp(t.y0, t.y1, h), lerp(t.z0, t.z1, h), t.c[0], t.c[1], t.c[2], 1, t.w); n++;
    }
    tracers.length = n; tseg.done(n);
    for (const r of rings) if (r.on) { r.t += dt / r.dur; if (r.t >= 1) { r.on = false; r.m.visible = false; continue; } const s = r.size * (1 - (1 - r.t) * (1 - r.t)); r.m.scale.set(s, 1, s); r.m.material.opacity = (1 - r.t) * .7; }
    for (const L of lights) { if (L.t >= L.dur) { L.l.intensity = 0; continue; } L.t += dt; const u = Math.min(1, L.t / L.dur); L.l.intensity = L.i0 * (1 - u) * (1 - u) * (.85 + Math.random() * .3); }
  }

  /* ---------- weapon-level API used by the renderer's sim hooks ---------- */
  /* a shot leaves the muzzle: p = [x,y,z,dx,dy,dz] from the model's muzzle point */
  function shot(cls, p) {
    if (cls === 'atgm' || cls === 'rpg' || cls === 'mlrs' || cls === 'thermo' || cls === 'sam' || cls === 'scud' || cls === 'bomb') { if (cls !== 'bomb') muzzleFx(cls, p[0], p[1], p[2], -p[3], -p[4] * .2, -p[5]); return; }
    muzzleFx(cls, p[0], p[1], p[2], p[3], p[4], p[5]);
  }
  /* a hit-scan round: draw the tracer, and when it lands kick up the right kind of hit. Some small-arms rounds go into
     the dirt near the target instead (purely visual; the sim has already applied the damage) */
  function bullet(cls, x0, y0, z0, x1, y1, z1, surf, r = 1) {
    let s = surf;
    if ((cls === 'rifle' || cls === 'mg' || cls === 'auto') && s !== 'air' && Math.random() < (cls === 'auto' ? .25 : .35)) { const a = Math.random() * TAU, d = rnd(.6, 1.6) * r + .6; x1 += Math.cos(a) * d; z1 += Math.sin(a) * d; y1 = ground(x1, z1); s = 'ground'; }
    if (cls === 'sniper') for (let i = 0, L = Math.hypot(x1 - x0, z1 - z0), m = Math.min(24, L / 1.6); i < m; i++) { const u = (i + Math.random()) / m; smoke.emit(lerp(x0, x1, u), lerp(y0, y1, u), lerp(z0, z1, u), 0, .1, 0, rnd(.5, .9), .12, .5, .9, .92, .95, .16, 0, 1); }
    tracer(x0, y0, z0, x1, y1, z1, cls === 'auto', cls, { cls, surf: s });
  }

  return {
    smoke, glow, streaks, tracer, scorch, ring, projs, boom, muzzle, puff, fire, spark, flash, update,
    wclass, shot, bullet, impact, light, chunk,
    set ground(f) { ground = f; },
    get maxK() { return MAXK.value; },
    setQuality(q) { lod = q === 'low' ? .5 : 1; MAXK.value = q === 'low' ? .22 : q === 'medium' ? .27 : .32; lightsOn = q === 'high'; for (const L of lights) { L.l.visible = lightsOn; if (!lightsOn) L.l.intensity = 0; } },
    stats: () => ({ fill: +fill.toFixed(1), smoke: smoke.n, glow: glow.n, fire: fireP.n, flash: flashP.n, streaks: streaks.n, tracers: tracers.length, debris: dbn }),
  };
}
