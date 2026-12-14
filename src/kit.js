import * as THREE from 'three';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js';
import { sstep, lerp, HP } from './util.js';

/* surface tokens: [hex, team, camo, metal, emissive, rough] */
const TOK = {
  p: [0xffffff, 0, 1, .15, 0, .62], d: null, t: [0xffffff, 1, 0, .2, 0, .5],
  m: [0x34383c, 0, 0, .85, 0, .42], s: [0x8a9097, 0, 0, .9, 0, .32], k: [0x141516, 0, 0, 0, 0, .95],
  g: [0x182a36, 0, 0, .9, 0, .08], c: [0x9c9a94, 0, 0, 0, 0, .92], w: [0xe4e6e8, 0, 0, .1, 0, .55],
};
const _c = new THREE.Color(), _m = new THREE.Matrix4(), _q = new THREE.Quaternion(), _e = new THREE.Euler(), _v = new THREE.Vector3(), _s = new THREE.Vector3();
const strip = g => { const n = g.index ? g.toNonIndexed() : g; n.deleteAttribute("uv"); return n; };
const G_BOX = strip(new THREE.BoxGeometry(1, 1, 1));
const cylCache = new Map(), sphCache = new Map(), rbCache = new Map();

export class MB {
  constructor(dark = 0x2e3236, grime = 1.1) { this.parts = new Map(); this.info = {}; this.dark = dark; this.grime = grime; this.meta = {}; this.part('body'); }
  part(name, pivot = [0, 0, 0], parent = null) { if (!this.parts.has(name)) { this.parts.set(name, []); this.info[name] = { pivot, parent }; } this.cur = name; return this; }
  _add(geo, col, x, y, z, sx, sy, sz, o = {}) {
    const g = geo.clone();
    _e.set(o.rx || 0, o.ry || 0, o.rz || 0, 'YXZ'); _q.setFromEuler(_e);
    _m.compose(_v.set(x, y, z), _q, _s.set(sx, sy, sz)); g.applyMatrix4(_m);
    let t = typeof col === 'string' ? (col === 'd' ? [this.dark, 0, 0, .2, 0, .7] : col === 'p' && this.pov ? [this.pov, 0, 0, .15, 0, .62] : TOK[col]) : Array.isArray(col) ? col : [col, 0, 0, o.metal ?? .05, o.emis ?? 0, o.rough ?? .78];
    if (o.rough != null || o.metal != null || o.emis != null) t = [t[0], t[1], t[2], o.metal ?? t[3], o.emis ?? t[4], o.rough ?? t[5]];
    const pos = g.attributes.position, n = pos.count, c = new Float32Array(n * 3), m = new Float32Array(n * 4), r = new Float32Array(n);
    _c.setHex(t[0]);
    for (let i = 0; i < n; i++) {
      const ao = t[4] ? 1 : lerp(.62, 1, sstep(-.1, this.grime, pos.getY(i)));
      c[i * 3] = _c.r * ao; c[i * 3 + 1] = _c.g * ao; c[i * 3 + 2] = _c.b * ao;
      m[i * 4] = t[1]; m[i * 4 + 1] = t[2]; m[i * 4 + 2] = t[3]; m[i * 4 + 3] = t[4]; r[i] = t[5];
    }
    const pv = this.info[this.cur].pivot; if (pv[0] || pv[1] || pv[2]) g.translate(-pv[0], -pv[1], -pv[2]);
    g.setAttribute('color', new THREE.BufferAttribute(c, 3)); g.setAttribute('aMat', new THREE.BufferAttribute(m, 4)); g.setAttribute('aRough', new THREE.BufferAttribute(r, 1));
    this.parts.get(this.cur).push(g); return this;
  }
  box(w, h, d, x, y, z, col, o) { return this._add(G_BOX, col, x, y, z, w, h, d, o); }
  rbox(w, h, d, x, y, z, col, o = {}) {
    const rad = o.r ?? Math.min(w, h, d) * .22, k = [w, h, d, rad].map(v => v.toFixed(2)).join();
    let g = rbCache.get(k); if (!g) { g = strip(new RoundedBoxGeometry(w, h, d, 2, rad)); rbCache.set(k, g); }
    return this._add(g, col, x, y, z, 1, 1, 1, o);
  }
  cyl(r, h, x, y, z, col, o = {}) {
    const rt = o.rt ?? 1, seg = o.seg || 12, k = rt + '_' + seg;
    let g = cylCache.get(k); if (!g) { g = strip(new THREE.CylinderGeometry(.5 * rt, .5, 1, seg)); cylCache.set(k, g); }
    return this._add(g, col, x, y, z, r * 2, h, r * 2, o);
  }
  sph(r, x, y, z, col, o = {}) {
    const k = (o.half ? 'h' : 'f') + (o.seg || 12);
    let g = sphCache.get(k); if (!g) { g = strip(new THREE.SphereGeometry(.5, o.seg || 12, o.half ? 5 : 8, 0, Math.PI * 2, 0, o.half ? HP : Math.PI)); sphCache.set(k, g); }
    return this._add(g, col, x, y, z, r * 2 * (o.sx || 1), r * 2 * (o.sy || 1), r * 2 * (o.sz || 1), o);
  }
  /* side profile [[z,y]...] extruded across the X axis */
  ext(profile, width, x, y, z, col, o = {}) {
    const b = o.bevel ?? Math.min(.08, width * .1), sh = new THREE.Shape();
    profile.forEach((p, i) => (i ? sh.lineTo(p[0], p[1]) : sh.moveTo(p[0], p[1])));
    const g = new THREE.ExtrudeGeometry(sh, { depth: Math.max(.01, width - 2 * b), bevelEnabled: b > 0, bevelThickness: b, bevelSize: b, bevelOffset: -b, bevelSegments: 1, curveSegments: 6 });
    g.rotateY(-HP); g.translate(width / 2 - b, 0, 0);
    return this._add(strip(g), col, x, y, z, 1, 1, 1, o);
  }
  /* plan outline [[x,z]...] extruded upward */
  extUp(outline, height, x, y, z, col, o = {}) {
    const b = o.bevel ?? Math.min(.08, height * .15), sh = new THREE.Shape();
    outline.forEach((p, i) => (i ? sh.lineTo(p[0], -p[1]) : sh.moveTo(p[0], -p[1])));
    const g = new THREE.ExtrudeGeometry(sh, { depth: Math.max(.01, height - 2 * b), bevelEnabled: b > 0, bevelThickness: b, bevelSize: b, bevelOffset: -b, bevelSegments: 1 });
    g.rotateX(-HP); g.translate(0, b, 0);
    return this._add(strip(g), col, x, y, z, 1, 1, 1, o);
  }
  torus(R, r, x, y, z, col, o = {}) { return this._add(strip(new THREE.TorusGeometry(R, r, 6, o.seg || 14)), col, x, y, z, 1, 1, 1, o); }
  /* mirrored pair across X */
  sym(fn) { fn(1); fn(-1); return this; }
  build() {
    const out = { parts: [], meta: this.meta };
    for (const [name, list] of this.parts) { if (!list.length) continue; const geo = mergeGeometries(list, false); geo.computeBoundingSphere(); out.parts.push({ name, geo, ...this.info[name] }); }
    return out;
  }
}

const NOISE = `
float h31(vec3 p){p=fract(p*.3183099+.1);p*=17.;return fract(p.x*p.y*p.z*(p.x+p.y+p.z));}
float vn3(vec3 x){vec3 i=floor(x),f=fract(x);f=f*f*(3.-2.*f);
 return mix(mix(mix(h31(i),h31(i+vec3(1,0,0)),f.x),mix(h31(i+vec3(0,1,0)),h31(i+vec3(1,1,0)),f.x),f.y),
            mix(mix(h31(i+vec3(0,0,1)),h31(i+vec3(1,0,1)),f.x),mix(h31(i+vec3(0,1,1)),h31(i+vec3(1,1,1)),f.x),f.y),f.z);}
float fb3(vec3 p){return vn3(p)*.6+vn3(p*2.1+3.)*.28+vn3(p*4.3+7.)*.12;}`;

export const fowU = { fowTex: { value: null }, uFowS: { value: 1 / 512 }, uTime: { value: 0 } };

/* One PBR material for every model: vertex colours carry albedo, aMat carries team / camo / metal / emissive masks. */
export function makeMat({ paint = [0x808080, 0x606060, 0x404040], team = 0xffffff, camoS = .55, tint = 0xffffff, wind = false, build = false, side = THREE.FrontSide } = {}) {
  const m = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: .7, metalness: .1, side });
  const u = m.userData.u = {
    uA: { value: new THREE.Color(paint[0]) }, uB: { value: new THREE.Color(paint[1]) }, uC: { value: new THREE.Color(paint[2]) }, uTeam: { value: new THREE.Color(team) },
    uCamoS: { value: camoS }, uTint: { value: new THREE.Color(tint) }, uBuild: { value: 1e4 }, uFlash: { value: 0 },
  };
  m.onBeforeCompile = s => {
    Object.assign(s.uniforms, u, fowU);
    s.vertexShader = s.vertexShader
      .replace('#include <common>', '#include <common>\nattribute vec4 aMat;attribute float aRough;varying vec4 vMat;varying float vRough;varying vec3 vObj;varying vec2 vFow;uniform float uFowS;uniform float uTime;')
      .replace('#include <begin_vertex>', `#include <begin_vertex>
vMat=aMat;vRough=aRough;vObj=position;
${wind ? 'float sw=aMat.w*(sin(uTime*1.7+position.x*3.+instanceMatrix[3].x*.7)+sin(uTime*2.3+instanceMatrix[3].z*.9)*.6);transformed.x+=sw*.12;transformed.z+=sw*.08;' : ''}
vec4 fwp=vec4(transformed,1.0);
#ifdef USE_INSTANCING
fwp=instanceMatrix*fwp;
#endif
fwp=modelMatrix*fwp;vFow=fwp.xz*uFowS+0.5;`);
    s.fragmentShader = s.fragmentShader
      .replace('#include <common>', '#include <common>\nuniform sampler2D fowTex;uniform vec3 uA,uB,uC,uTeam,uTint;uniform float uCamoS,uBuild,uFlash;varying vec4 vMat;varying float vRough;varying vec3 vObj;varying vec2 vFow;' + NOISE)
      .replace('#include <color_fragment>', `#include <color_fragment>
${build ? 'if(vObj.y>uBuild)discard;' : ''}
float cn=fb3(vObj*uCamoS+11.);
vec3 camo=mix(uA,uB,smoothstep(.44,.5,cn));camo=mix(camo,uC,smoothstep(.6,.66,fb3(vObj*uCamoS*1.6+31.)));
vec3 tn=mix(vec3(1.),camo,vMat.y);tn=mix(tn,uTeam,vMat.x);
float wr=vn3(vObj*7.)*.5+vn3(vObj*23.)*.5;
diffuseColor.rgb*=tn*uTint*(.86+.28*wr);`)
      .replace('#include <roughnessmap_fragment>', '#include <roughnessmap_fragment>\nroughnessFactor=clamp(vRough+(wr-.5)*.18,.04,1.);')
      .replace('#include <metalnessmap_fragment>', '#include <metalnessmap_fragment>\nmetalnessFactor=vMat.z;')
      .replace('#include <emissivemap_fragment>', `#include <emissivemap_fragment>\ntotalEmissiveRadiance+=diffuseColor.rgb*${wind ? '0.' : 'vMat.w'}*3.5+vec3(1.,.85,.6)*uFlash;`)
      .replace('#include <dithering_fragment>', '#include <dithering_fragment>\ngl_FragColor.rgb*=mix(.12,1.,texture2D(fowTex,vFow).r);');
  };
  m.customProgramCacheKey = () => 'fl' + (wind ? 'w' : '') + (build ? 'b' : '') + side;
  return m;
}

export function assemble(model, mat, shadows = true) {
  const root = new THREE.Group(), by = {};
  for (const p of model.parts) {
    const mesh = new THREE.Mesh(p.geo, mat); mesh.castShadow = shadows; mesh.receiveShadow = true; by[p.name] = mesh; mesh.userData.pivot = p.pivot;
  }
  for (const p of model.parts) {
    const mesh = by[p.name], par = p.parent && by[p.parent], pp = par ? par.userData.pivot : [0, 0, 0];
    mesh.position.set(p.pivot[0] - pp[0], p.pivot[1] - pp[1], p.pivot[2] - pp[2]); (par || root).add(mesh);
  }
  root.userData.parts = by; root.userData.meta = model.meta;
  return root;
}
