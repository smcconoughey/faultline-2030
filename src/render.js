import * as THREE from 'three';
import { EffectComposer } from 'three/addons/postprocessing/EffectComposer.js';
import { layerStack, meanOf, pbrMaps, dropAfterUpload } from './textures.js';
import { RenderPass } from 'three/addons/postprocessing/RenderPass.js';
import { UnrealBloomPass } from 'three/addons/postprocessing/UnrealBloomPass.js';
import { OutputPass } from 'three/addons/postprocessing/OutputPass.js';
import { GTAOPass } from 'three/addons/postprocessing/GTAOPass.js';
import { CS, F, B, COLORS, DOCS } from './data.js';
import { makeMat, assemble, fowU, leafDepthMat } from './kit.js';
import { skyEnv } from './sky.js';
import { unitModel } from './models_units.js';
import { bldModel } from './models_bld.js';
import { treeGeo, rockGeo, clutterGeo, civModel, pileModel, chuteModel, planeModel } from './models_world.js';
import * as WORLD from './models_world.js';
import { createFx } from './fx.js';
import { TAU, HP, lerp, clamp, sstep, angDiff, mkRng } from './util.js';
import { sfx } from './audio.js';

const rgb = a => new THREE.Color(a[0] / 255, a[1] / 255, a[2] / 255).convertSRGBToLinear();
const lerpAng = (a, b, t) => a + angDiff(b, a) * t;
const NEUTRAL = { paint: [0x8a8a80, 0x6a6a62, 0x4a4a44], dark: 0x2e3236 };

function noiseTex() {
  const n = 256, d = new Uint8Array(n * n * 4), h = (x, y, s) => { const v = Math.sin(x * 127.1 + y * 311.7 + s * 74.7) * 43758.5453; return v - Math.floor(v); };
  const vn = (x, y, per, s) => { const ix = Math.floor(x), iy = Math.floor(y), fx = x - ix, fy = y - iy, u = fx * fx * (3 - 2 * fx), v = fy * fy * (3 - 2 * fy), w = (a, b) => h(((a % per) + per) % per, ((b % per) + per) % per, s); return lerp(lerp(w(ix, iy), w(ix + 1, iy), u), lerp(w(ix, iy + 1), w(ix + 1, iy + 1), u), v); };
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) for (let c = 0; c < 4; c++) { let s = 0, a = .5, per = 8, t = 0; for (let o = 0; o < 4; o++) { s += vn(x / n * per, y / n * per, per, c * 13 + o) * a; t += a; a *= .5; per *= 2; } d[(y * n + x) * 4 + c] = s / t * 255; }
  const t = new THREE.DataTexture(d, n, n); t.wrapS = t.wrapT = THREE.RepeatWrapping; t.magFilter = THREE.LinearFilter; t.minFilter = THREE.LinearMipmapLinearFilter; t.generateMipmaps = true; t.needsUpdate = true; return t;
}
const FOWV = ['#include <common>', '#include <common>\nvarying vec3 vTW;'], FOWV2 = ['#include <begin_vertex>', '#include <begin_vertex>\nvTW=(modelMatrix*vec4(transformed,1.)).xyz;'];

export function createRenderer(host, quality = 'high', safe = false) {
  const renderer = new THREE.WebGLRenderer({ antialias: !safe, preserveDrawingBuffer: !!window.__noLoop });
  renderer.shadowMap.type = THREE.PCFSoftShadowMap; renderer.toneMapping = THREE.ACESFilmicToneMapping; renderer.toneMappingExposure = 1.02; host.appendChild(renderer.domElement);
  const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(34, 1, 2, 1400);
  const NOISE = noiseTex(), fx = createFx(scene);
  const hemi = new THREE.HemisphereLight(0xffffff, 0x444444, 1), sun = new THREE.DirectionalLight(0xffffff, 3); scene.add(hemi, sun, sun.target);
  sun.shadow.bias = -.0005; sun.shadow.normalBias = .05;
  const SUN = new THREE.Vector3(.5, .78, .38).normalize();
  let composer = null;
  function setQuality(q) {
    if (safe) q = 'low';
    quality = q; renderer.shadowMap.enabled = q !== 'low'; sun.castShadow = q !== 'low';
    const ms = q === 'high' ? 4096 : 2048; if (sun.shadow.mapSize.x !== ms) { sun.shadow.mapSize.set(ms, ms); if (sun.shadow.map) { sun.shadow.map.dispose(); sun.shadow.map = null; } }
    if (q === 'high' && !composer) {
      composer = new EffectComposer(renderer, new THREE.WebGLRenderTarget(4, 4, { type: THREE.HalfFloatType, samples: 4 }));
      composer.addPass(new RenderPass(scene, camera));
      const ao = new GTAOPass(scene, camera, 4, 4); ao.blendIntensity = .9;
      ao.updateGtaoMaterial({ radius: 2.4, distanceExponent: 1.3, thickness: 1.2, scale: 1.25, samples: 10 }); ao.updatePdMaterial({ lumaPhi: 10, depthPhi: 2, normalPhi: 3, radius: 6, rings: 2, samples: 8 });
      ao.overrideVisibility = function () { const c = this._visibilityCache; scene.traverse(o => { c.set(o, o.visible); const m = o.material; if (o.isPoints || o.isLine || o.isSprite || o.userData.noAO || (m && (m.transparent || m.depthWrite === false))) o.visible = false; }); };
      composer.addPass(ao); composer.addPass(new UnrealBloomPass(new THREE.Vector2(256, 256), .3, .5, .95)); composer.addPass(new OutputPass());
    }
    fx.setQuality(q); scene.traverse(o => { if (o.material) o.material.needsUpdate = true; }); if (R) { R.quality = q; resize(); }
  }
  let R = null;
  R = { safe, renderer, scene, camera, fx, cam: { x: 0, z: 0, dist: 105, yaw: 0, pitch: .98, y: 2 }, sel: new Set(), hover: 0, quality, floats: [], time: 0 };
  let G = null, M = null, me = 0, myTeam = 0, world = null, fowData = null, fowA = null, fowB = null, fowTex = null, fowT = 0, shakeA = 0;
  const rockets = [], fears = [], rocketMat = new THREE.MeshStandardMaterial({ color: 0xe9e9e4, roughness: .5, metalness: .3 });
  const mapTex = [], views = new Map(), corpses = [], planes = [], mats = new Map(), pileViews = [], wreckViews = new Map(), crateViews = new Map();
  /* supply crate: olive box with straps, a parachute while it falls and a light column with flare smoke once it is down */
  const crateMats = { box: new THREE.MeshStandardMaterial({ color: 0x5d6b3b, roughness: .85 }), strap: new THREE.MeshStandardMaterial({ color: 0x2a2a22, roughness: .9 }), mark: new THREE.MeshStandardMaterial({ color: 0xffd040, emissive: 0x4a3600, roughness: .6 }), chute: new THREE.MeshStandardMaterial({ color: 0xe9e2cf, roughness: .9, side: THREE.DoubleSide }), line: new THREE.LineBasicMaterial({ color: 0x222222 }) };
  function crateModel() {
    const g = new THREE.Group(), M = crateMats, box = new THREE.Mesh(new THREE.BoxGeometry(1.5, 1.1, 1.5), M.box); box.position.y = .55; box.castShadow = true; g.add(box);
    for (const a of [0, Math.PI / 2]) { const s = new THREE.Mesh(new THREE.BoxGeometry(1.56, 1.16, .16), M.strap); s.position.y = .55; s.rotation.y = a; g.add(s); }
    const top = new THREE.Mesh(new THREE.BoxGeometry(.7, .04, .7), M.mark); top.position.y = 1.13; g.add(top);
    const chute = new THREE.Group(), dome = new THREE.Mesh(new THREE.SphereGeometry(3, 14, 6, 0, TAU, 0, Math.PI / 2.6), M.chute); dome.position.y = 4.2; chute.add(dome);
    const pts = []; for (let i = 0; i < 6; i++) { const a = i / 6 * TAU; pts.push(0, 1.1, 0, Math.cos(a) * 2.4, 5.6, Math.sin(a) * 2.4); }
    const lg = new THREE.BufferGeometry(); lg.setAttribute('position', new THREE.Float32BufferAttribute(pts, 3)); chute.add(new THREE.LineSegments(lg, M.line)); g.add(chute);
    const beam = new THREE.Mesh(new THREE.CylinderGeometry(.35, .6, 16, 10, 1, true), new THREE.MeshBasicMaterial({ color: 0xffd040, transparent: true, opacity: .3, blending: THREE.AdditiveBlending, depthWrite: false, side: THREE.DoubleSide })); beam.position.y = 8; g.add(beam);
    g.userData = { chute, beam }; return g;
  }
  const wreckMat = makeMat({ paint: [0x5a4a3c, 0x3e352e, 0x2c2622], team: 0x2a2624, tint: 0x9a8e84 });
  const charMat = makeMat({ paint: [0x2f2924, 0x1f1b18, 0x4c3324], team: 0x1d1a17, tint: 0x857a70, dusty: .25 });
  const rnd = (a, b) => a + Math.random() * (b - a);
  /* buckle a dead model: every part gets its own copy of the geometry, dented by a smooth field and crushed from the top */
  function crumple(g, amp, crush) {
    const s0 = Math.random() * 50;
    g.traverse(o => {
      if (!o.isMesh || o.material === foundMat) return;
      const geo = o.userData.ownGeo ? o.geometry : o.geometry.clone(), P = geo.attributes.position; geo.computeBoundingBox(); const b = geo.boundingBox, hy = Math.max(.01, b.max.y - b.min.y);
      for (let i = 0; i < P.count; i++) {
        const x = P.getX(i), y = P.getY(i), z = P.getZ(i), n = (a, c, d) => Math.sin(x * a + y * c + z * d + s0), up = (y - b.min.y) / hy;
        P.setXYZ(i, x + n(1.7, 2.3, 1.1) * amp, y + n(2.1, 1.3, 2.9) * amp - up * up * crush * (.6 + .4 * n(.9, .4, 1.2)), z + n(1.3, 2.7, 1.9) * amp);
      }
      geo.computeVertexNormals(); o.geometry = geo; o.userData.ownGeo = true;
    });
  }
  const dropCorpse = v => { for (const g of v.toss ? [v.g, v.toss.o] : [v.g]) { scene.remove(g); g.traverse(o => { if (o.userData.ownGeo) o.geometry.dispose(); }); } };

  /* drawing-buffer pixel budget per quality: a 4K or high-DPI screen renders below native and is scaled up, so the AO,
     bloom and MSAA passes on 'high' never run on 8-16 million pixels a frame */
  const PIXELS = { high: 2560 * 1440 * 1.15, medium: 2560 * 1440 * 1.6, low: 1920 * 1080 * 1.2 };
  function resize() {
    const w = host.clientWidth || innerWidth, h = host.clientHeight || innerHeight;
    const pr = Math.max(.5, Math.min(quality === 'low' ? 1 : Math.min(devicePixelRatio || 1, 2), Math.sqrt((PIXELS[quality] || PIXELS.medium) / Math.max(1, w * h))));
    if (Math.abs(renderer.getPixelRatio() - pr) > 1e-3) renderer.setPixelRatio(pr); renderer.setSize(w, h); camera.aspect = w / h; camera.updateProjectionMatrix();
    if (composer) { composer.setPixelRatio(renderer.getPixelRatio()); composer.setSize(w, h); }
    R.w = w; R.h = h;
  }
  addEventListener('resize', resize); R.resize = resize; R.setQuality = setQuality; setQuality(quality);
  /* the GPU driver can reset under us (a Windows TDR, a sleeping laptop, another tab hogging memory): stop drawing instead of
     throwing on every frame, and let main.js tell the player */
  R.lost = false;
  renderer.domElement.addEventListener('webglcontextlost', e => { e.preventDefault(); R.lost = true; if (R.onLost) R.onLost(); });
  renderer.domElement.addEventListener('webglcontextrestored', () => { R.lost = false; if (R.onRestored) R.onRestored(); });

  const gy = (x, z) => Math.max(M.getH(x, z), 0);
  const vis = (x, z) => !G || R.spectate || G.seesAt(myTeam, x, z);
  fx.ground = gy;
  const matFor = (p, f, bld) => { const k = p + '_' + f + (bld ? 'b' : ''); let m = mats.get(k); if (!m) { const fa = F[f] || NEUTRAL, pl = G.players[p]; m = makeMat({ paint: fa.paint, pat: fa.pat, team: pl ? COLORS[pl.color].hex : 0xa0a0a0, dust: R.dust, dusty: R.dusty, tri: bld ? { ...pbrMaps(renderer, 'concrete_floor_worn_001'), scale: .22, amt: .5 } : null }); mats.set(k, m); } return m; };

  /* ---------- world ---------- */
  function buildWorld() {
    if (world) { scene.remove(world); world.traverse(o => { if (o.isInstancedMesh) o.dispose(); else if (o.isMesh && o.userData.own) { o.geometry.dispose(); } }); }
    for (const t of mapTex) t.dispose(); mapTex.length = 0;   /* the last map's splat and ground stacks, or the GPU keeps every map played this session */
    world = new THREE.Group(); scene.add(world);
    const bio = M.bio, N = M.N, V = M.V, HALF = M.HALF, sea = !!M.def.sea, edgeH = sea ? -4 : 1.5;
    R.dust = meanOf(bio.tex.base).multiplyScalar(1.15).getHex(); R.dusty = bio.ice ? .35 : .5; mats.clear();
    scene.background = new THREE.Color(bio.fog); scene.fog = new THREE.Fog(bio.fog, 160, 620);
    hemi.color.setHex(bio.hemi[0]); hemi.groundColor.setHex(bio.hemi[1]); hemi.intensity = bio.ambI; sun.color.setHex(bio.sun); sun.intensity = bio.sunI;
    if (scene.environment) scene.environment.dispose();
    scene.environment = skyEnv(renderer, { top: bio.sky[0], horizon: bio.sky[1], ground: new THREE.Color().setRGB(bio.base[0] / 255, bio.base[1] / 255, bio.base[2] / 255, THREE.SRGBColorSpace).getHex(), sun: SUN, sunCol: bio.sun });
    fowU.uFowS.value = 1 / (HALF * 2);

    /* terrain */
    const pos = new Float32Array(V * V * 3), idx = new Uint32Array(N * N * 6), hd = new Uint8Array(V * V * 4);
    for (let iz = 0; iz < V; iz++) for (let ix = 0; ix < V; ix++) {
      const i = iz * V + ix, e = Math.min(ix, iz, N - ix, N - iz), h = lerp(edgeH, M.HT[i], sstep(0, 3, e));
      pos[i * 3] = ix * CS - HALF; pos[i * 3 + 1] = h; pos[i * 3 + 2] = iz * CS - HALF; hd[i * 4] = hd[i * 4 + 1] = hd[i * 4 + 2] = clamp((h + 6) / 12, 0, 1) * 255; hd[i * 4 + 3] = 255;
    }
    for (let z = 0, k = 0; z < N; z++) for (let x = 0; x < N; x++) { const a = z * V + x, b = a + 1, c = a + V, d = c + 1; idx[k++] = a; idx[k++] = c; idx[k++] = b; idx[k++] = b; idx[k++] = c; idx[k++] = d; }
    const tg = new THREE.BufferGeometry(); tg.setAttribute('position', new THREE.BufferAttribute(pos, 3)); tg.setIndex(new THREE.BufferAttribute(idx, 1)); tg.computeVertexNormals();
    const sp = M.buildSplat(), splat = dropAfterUpload(new THREE.DataTexture(sp.data, sp.SP, sp.SP)); splat.magFilter = splat.minFilter = THREE.LinearFilter; splat.needsUpdate = true;
    const tx = bio.tex, lids = [tx.base, tx.alt, tx.rock, tx.grass, 'asphalt_02', 'concrete_floor_worn_001'], lcol = [bio.base, bio.alt, bio.rock, bio.grass, bio.road, bio.pad];
    const stack = layerStack(renderer, lids, R.quality === 'low' ? 512 : 1024); mapTex.push(splat, stack);
    const tints = lids.map((id, k) => { const m = meanOf(id), c = rgb(lcol[k]); return new THREE.Vector3(clamp(c.r / m.r, .25, 4), clamp(c.g / m.g, .25, 4), clamp(c.b / m.b, .25, 4)); });
    const tu = { tSplat: { value: splat }, tNoise: { value: NOISE }, tA: { value: stack.a }, tN: { value: stack.n }, uTint: { value: tints }, uSc: { value: [1 / 13, 1 / 12, 1 / 16, 1 / 11, 1 / 9, 1 / 10] } };
    R.texReady = false; stack.ready.then(() => { tu.tA.value = stack.a; tu.tN.value = stack.n; R.texReady = true; }, () => { R.texReady = true; });
    const terrMat = sk => {
      const m = new THREE.MeshStandardMaterial({ roughness: 1, metalness: 0, envMapIntensity: .35 });
      if (R.quality === 'high') m.defines = { TERR_HQ: 1 };
      m.onBeforeCompile = s => {
        Object.assign(s.uniforms, tu, fowU, { uSkirt: { value: sk } });
        s.vertexShader = s.vertexShader.replace(...FOWV).replace(...FOWV2);
        s.fragmentShader = s.fragmentShader.replace('#include <common>', `#include <common>
varying vec3 vTW;uniform sampler2D tSplat,tNoise,fowTex;uniform highp sampler2DArray tA,tN;uniform vec3 uTint[6];uniform float uSc[6];uniform float uFowS,uSkirt;
vec3 tNrm;float tRgh;vec3 gPx,gPy;
void lay(int l,vec2 uv,vec2 dx,vec2 dy,float mac,out vec3 a,out vec3 n){
 float sc=uSc[l],fl=float(l);a=textureGrad(tA,vec3(uv*sc,fl),dx*sc,dy*sc).rgb;n=textureGrad(tN,vec3(uv*sc,fl),dx*sc,dy*sc).rgb;
#ifdef TERR_HQ
 float s2=sc*.23;a=mix(a,textureGrad(tA,vec3(uv*s2+.37,fl),dx*s2,dy*s2).rgb,mac);n=mix(n,textureGrad(tN,vec3(uv*s2+.37,fl),dx*s2,dy*s2).rgb,mac);
#endif
 a*=uTint[l];}
float hb(float w,float h){return smoothstep(.2,.8,w+(h-.5)*1.4*w*(1.-w));}`)
          .replace('#include <color_fragment>', `vec2 su0=vTW.xz*uFowS+.5;vec2 suv=clamp(su0,0.,1.);vec4 sp=texture2D(tSplat,suv)*(1.-uSkirt);
float n1=texture2D(tNoise,vTW.xz*.011).r,n2=texture2D(tNoise,vTW.xz*.06+.3).g,n3=texture2D(tNoise,vTW.xz*.31).b,n4=texture2D(tNoise,vTW.xz*1.7).a;
gPx=dFdx(vTW);gPy=dFdy(vTW);vec2 p=vTW.xz;float mac=smoothstep(.3,.7,n1)*.55;
vec3 wn=normalize((vec4(normalize(vNormal),0.)*viewMatrix).xyz);
vec3 col,nr,a2,r2;lay(0,p,gPx.xz,gPy.xz,mac,col,nr);vec3 pert=vec3(nr.x-.5,0.,nr.y-.5);float rg=nr.z;
float wg=smoothstep(.44,.78,n1*.45+n2*.4+n3*.15)*(1.-sp.r)*(1.-sp.g)*.85;
if(wg>.004){lay(3,p,gPx.xz,gPy.xz,mac,a2,r2);float w=hb(wg,dot(a2,vec3(.6))+n3*.45-.05);col=mix(col,a2,w);pert=mix(pert,vec3(r2.x-.5,0.,r2.y-.5),w);rg=mix(rg,r2.z,w);}
if(sp.r>.004){lay(1,p,gPx.xz,gPy.xz,mac,a2,r2);float er=sp.r*(1.-sp.r)*4.;float w=hb(clamp(sp.r+((n2-.5)*.7+(n1-.5)*.35)*er,0.,1.),dot(a2,vec3(.5))-dot(col,vec3(.5))+.5+(n3-.5)*.6);col=mix(col,a2,w);pert=mix(pert,vec3(r2.x-.5,0.,r2.y-.5),w);rg=mix(rg,r2.z,w);}
if(sp.g>.004){vec3 bw=pow(abs(wn),vec3(5.));bw/=bw.x+bw.y+bw.z;vec3 ax,nx,az,nz,ay,ny;
 lay(2,vTW.zy,gPx.zy,gPy.zy,mac,ax,nx);lay(2,vTW.xy,gPx.xy,gPy.xy,mac,az,nz);lay(2,p,gPx.xz,gPy.xz,mac,ay,ny);
 a2=ax*bw.x+ay*bw.y+az*bw.z;vec3 pr=vec3(0.,nx.y-.5,nx.x-.5)*bw.x+vec3(ny.x-.5,0.,ny.y-.5)*bw.y+vec3(nz.x-.5,nz.y-.5,0.)*bw.z;
 float w=hb(sp.g,n3*.5+n2*.5);col=mix(col,a2*(.82+.36*n2),w);pert=mix(pert,pr*1.5,w);rg=mix(rg,nx.z*bw.x+ny.z*bw.y+nz.z*bw.z,w);}
if(sp.a>.004){lay(5,p,gPx.xz,gPy.xz,0.,a2,r2);float seam=min(1.,step(.975,fract(vTW.x*.25))+step(.975,fract(vTW.z*.25)));a2*=(.9+.2*n2)*(1.-.3*seam);
 float w=smoothstep(.3,.7,sp.a+(n3-.5)*.3*sp.a*(1.-sp.a)*4.);col=mix(col,a2,w);pert=mix(pert,vec3(r2.x-.5,0.,r2.y-.5)*.7,w);rg=mix(rg,r2.z*.92,w);}
float sb=sp.b+(n3-.5)*.035,rb=smoothstep(.47,.53,sb);
if(sb>.4){lay(4,p,gPx.xz,gPy.xz,0.,a2,r2);a2*=(.86+.2*n2)*(.92+.16*n1);
 a2=mix(a2,vec3(.74,.72,.64),smoothstep(.53,.55,sb)*smoothstep(.61,.59,sb)*.55*step(.22,n2));
 col=mix(col*mix(1.,.82,smoothstep(.4,.47,sb)),a2,rb);pert=mix(pert,vec3(r2.x-.5,0.,r2.y-.5)*.8,rb);rg=mix(rg,r2.z*.9,rb);}
col*=.9+.2*n4;float wet=smoothstep(.7,.05,vTW.y);col=mix(col,col*vec3(.55,.56,.56),wet);rg=mix(rg,.25,wet*.8);
tNrm=normalize(wn+pert*1.7);tRgh=clamp(rg,.08,1.);
diffuseColor.rgb=col;`)
          .replace('#include <roughnessmap_fragment>', '#include <roughnessmap_fragment>\nroughnessFactor=tRgh;')
          .replace('#include <normal_fragment_maps>', '#include <normal_fragment_maps>\nnormal=normalize((viewMatrix*vec4(tNrm,0.)).xyz);')
          .replace('#include <dithering_fragment>', '#include <dithering_fragment>\nfloat fw=texture2D(fowTex,suv).r;gl_FragColor.rgb*=mix(.04,1.,fw*fw*.4+fw*.6);');
      };
      m.customProgramCacheKey = () => 'terr3' + sk + R.quality; return m;
    };
    const terr = new THREE.Mesh(tg, terrMat(0)); terr.receiveShadow = true; terr.userData.own = true; world.add(terr); R.terrain = terr;
    const sg = [], O = HALF * 4, I = HALF - .05;
    for (const [x0, z0, x1, z1] of [[-O, -O, O, -I], [-O, I, O, O], [-O, -I, -I, I], [I, -I, O, I]]) sg.push(x0, 0, z0, x0, 0, z1, x1, 0, z0, x1, 0, z0, x0, 0, z1, x1, 0, z1);
    const skg = new THREE.BufferGeometry(); skg.setAttribute('position', new THREE.Float32BufferAttribute(sg, 3)); skg.computeVertexNormals();
    const skirt = new THREE.Mesh(skg, terrMat(1)); skirt.position.y = edgeH - .03; skirt.userData.own = true; world.add(skirt);

    /* water */
    const ht = new THREE.DataTexture(hd, V, V); ht.magFilter = ht.minFilter = THREE.LinearFilter; ht.needsUpdate = true; mapTex.push(ht);
    const wm = new THREE.ShaderMaterial({
      transparent: true, depthWrite: false,
      uniforms: { tH: { value: ht }, tNoise: { value: NOISE }, uShallow: { value: rgb(bio.shallow) }, uDeep: { value: rgb(bio.deep) }, uSky: { value: new THREE.Color(bio.sky[0]) }, uSun: { value: SUN }, uIce: { value: bio.ice ? 1 : 0 }, fowTex: fowU.fowTex, uFowS: fowU.uFowS, uTime: fowU.uTime },
      vertexShader: 'varying vec3 vW;void main(){vec4 w=modelMatrix*vec4(position,1.);vW=w.xyz;gl_Position=projectionMatrix*viewMatrix*w;}',
      fragmentShader: `uniform sampler2D tH,tNoise,fowTex;uniform vec3 uShallow,uDeep,uSky,uSun;uniform float uIce,uFowS,uTime;varying vec3 vW;
void main(){vec2 uv=clamp(vW.xz*uFowS+.5,0.,1.);float depth=6.-texture2D(tH,uv).r*12.;if(depth<-.12)discard;
vec2 p=vW.xz;float t=uTime*(1.-uIce);
float a=texture2D(tNoise,p*.035+t*.012).r,b=texture2D(tNoise,p*.09-t*.017).g;
float ax=texture2D(tNoise,p*.035+vec2(.012,0.)+t*.012).r,az=texture2D(tNoise,p*.035+vec2(0.,.012)+t*.012).r,bx=texture2D(tNoise,p*.09+vec2(.012,0.)-t*.017).g,bz=texture2D(tNoise,p*.09+vec2(0.,.012)-t*.017).g;
vec3 n=normalize(vec3((a-ax)*5.+(b-bx)*3.,1.,(a-az)*5.+(b-bz)*3.));
vec3 Vd=normalize(cameraPosition-vW);float fr=pow(1.-max(dot(n,Vd),0.),3.);
vec3 col=mix(uShallow,uDeep,smoothstep(0.,2.8,depth));col=mix(col,uSky,fr*.55+.06);
float sp=pow(max(dot(reflect(-uSun,n),Vd),0.),90.);col+=vec3(1.,.95,.85)*sp*1.6;
float foam=smoothstep(.42,.02,depth)*(.45+.55*smoothstep(.35,.7,b+sin(uTime*1.3+a*8.)*.12));col=mix(col,vec3(.95),foam*.75);
float al=max(mix(.5,.93,smoothstep(0.,1.6,depth)),foam);
if(uIce>.5){float cr=smoothstep(.012,0.,abs(texture2D(tNoise,p*.05).b-.5))*.5;col=mix(vec3(.80,.88,.93),vec3(.62,.76,.86),a)+sp*.3-cr*.22;col=mix(col,vec3(.93),smoothstep(.5,.0,depth));al=1.;}
float fw=texture2D(fowTex,uv).r;gl_FragColor=vec4(col*mix(.04,1.,fw*fw*.4+fw*.6),al);
#include <tonemapping_fragment>
#include <colorspace_fragment>
}`,
    });
    const water = new THREE.Mesh(new THREE.PlaneGeometry(HALF * (sea ? 8 : 2), HALF * (sea ? 8 : 2)).rotateX(-HP), wm); water.position.y = .04; water.renderOrder = 1; water.userData.own = true; world.add(water);

    /* trees, rocks */
    const m4 = new THREE.Matrix4(), q = new THREE.Quaternion(), e = new THREE.Euler(), v3 = new THREE.Vector3(), s3 = new THREE.Vector3();
    const treeMat = makeMat({ wind: true }), leafDepth = leafDepthMat(), by = {};
    for (const t of M.trees) (by[t.type] = by[t.type] || []).push(t);
    /* one instanced mesh per map tile rather than per map: a mesh's bounds then cover a tile, so the camera and the sun's shadow pass skip what is off screen */
    const TILE = 64, tiled = (n, xz, geo, mat, set, cfg) => {
      const tiles = new Map();
      for (let i = 0; i < n; i++) { const [x, z] = xz(i), k = Math.floor((x + HALF) / TILE) * 1000 + Math.floor((z + HALF) / TILE); let l = tiles.get(k); if (!l) tiles.set(k, l = []); l.push(i); }
      for (const l of tiles.values()) { const im = new THREE.InstancedMesh(geo, mat, l.length); cfg(im); l.forEach((i, j) => { set(i); im.setMatrixAt(j, m4); }); im.computeBoundingSphere(); world.add(im); }
    };
    for (const type in by) {
      const list = by[type];
      tiled(list.length, i => [list[i].x, list[i].z], treeGeo(type), treeMat, i => { const t = list[i]; e.set(0, t.rot, 0); q.setFromEuler(e); m4.compose(v3.set(t.x, t.y - .1, t.z), q, s3.set(t.s, t.s * (.9 + (i % 5) * .05), t.s)); },
        im => { im.castShadow = true; im.receiveShadow = true; im.customDepthMaterial = leafDepth; im.userData.noAO = true; });
    }
    /* ground clutter in clumps, kept off roads, pads, rock and water */
    if (R.quality !== 'low') {
      const CL = { desert: [['dry', 0xa89a68, .3]], temperate: [['grass', 0x7aa84a, .65], ['weed', 0x86b050, .35]], winter: [['dry', 0x9a9a8a, .25]], tropical: [['grass', 0x5aa844, .55], ['fern', 0x4a9a40, .45]], steppe: [['grass', 0xb4aa60, .6], ['dry', 0xa09060, .4]] }[M.def.biome] || [['grass', 0x7aa84a, 1]];
      const cr = mkRng((M.def.seed || 1) * 7 + 3), SP = sp.SP, dens = CL.reduce((a, c) => a + c[2], 0), lists = CL.map(() => []);
      const at = (x, z) => { const px = clamp(Math.floor((x + HALF) / (HALF * 2) * SP), 0, SP - 1), pz = clamp(Math.floor((z + HALF) / (HALF * 2) * SP), 0, SP - 1), i = (pz * SP + px) * 4; return sp.data[i] < 150 && sp.data[i + 1] < 50 && sp.data[i + 2] < 60 && sp.data[i + 3] < 40; };
      for (let c = 0, nc = Math.round(HALF * HALF * .05 * dens * (R.quality === 'high' ? 1.5 : 1)); c < nc; c++) {
        const cx = cr.range(-HALF + 6, HALF - 6), cz = cr.range(-HALF + 6, HALF - 6); if (!at(cx, cz)) continue;
        let k = 0, pick = cr() * dens; while (k < CL.length - 1 && (pick -= CL[k][2]) > 0) k++;
        for (let j = 0, nj = 4 + Math.floor(cr() * 7); j < nj; j++) { const x = cx + cr.range(-3.2, 3.2), z = cz + cr.range(-3.2, 3.2), y = M.getH(x, z); if (y > .45 && at(x, z)) lists[k].push(x, y, z, cr.range(.9, 1.9), cr() * TAU); }
      }
      CL.forEach((c, k) => {
        const L = lists[k], n = L.length / 5; if (!n) return;
        tiled(n, i => [L[i * 5], L[i * 5 + 2]], clutterGeo(c[0], c[1]), treeMat, i => { e.set(0, L[i * 5 + 4], 0); q.setFromEuler(e); const sc = L[i * 5 + 3]; m4.compose(v3.set(L[i * 5], L[i * 5 + 1] - .04, L[i * 5 + 2]), q, s3.set(sc, sc, sc)); },
          im => { im.receiveShadow = true; im.userData.noAO = true; });
      });
    }
    const rockMat = makeMat({ tint: new THREE.Color(bio.rock[0] / 255, bio.rock[1] / 255, bio.rock[2] / 255).getHex(), dusty: 0, tri: { ...pbrMaps(renderer, bio.tex.rock), scale: .42, amt: 1 } });
    for (let v = 0; v < 3; v++) {
      const list = M.rocks.filter((r, i) => i % 3 === v); if (!list.length) continue;
      tiled(list.length, i => [list[i].x, list[i].z], rockGeo(v), rockMat, i => { const r = list[i]; e.set(0, r.rot, 0); q.setFromEuler(e); m4.compose(v3.set(r.x, r.y - .2, r.z), q, s3.set(r.s, r.s, r.s)); },
        im => { im.castShadow = true; im.receiveShadow = true; });
    }
    /* towns */
    const civMat = makeMat({ tri: { ...pbrMaps(renderer, 'concrete_floor_worn_001'), scale: .3, amt: .6 } }); R.civMat = civMat;
    const civG = R.civG = [];
    const civMesh = (c, type) => { const g = assemble(type === 'fort' ? bldModel(B.civ_fort) : civModel(bio.civ, type, c.w, c.d, c.seed, !!bio.ice), civMat); g.position.set(c.x, c.y - .15, c.z); g.rotation.y = -c.rot; world.add(g); const f = new THREE.Mesh(foundGeo, foundMat); f.scale.set(c.w - .6, 3, c.d - .6); f.position.y = -1.4; g.add(f); return g; };
    M.civ.forEach((c, i) => { civG[i] = civMesh(c, c.type); });
    /* a garrisoned building that is shot down collapses into a ruin */
    R.civRuin = i => { const g = civG[i]; if (g) world.remove(g); civG[i] = civMesh(M.civ[i], 'ruin'); };
    /* supply piles */
    pileViews.length = 0;
    for (const p of G.piles) { const g = assemble(pileModel(), civMat); g.position.set(p.x, gy(p.x, p.z) + .02, p.z); g.rotation.y = (p.i * 1.7) % TAU; world.add(g); pileViews.push({ p, g }); }
    /* fog of war */
    fowData = new Uint8Array(G.FN * G.FN); fowTex = new THREE.DataTexture(fowData, G.FN, G.FN, THREE.RedFormat); fowTex.magFilter = fowTex.minFilter = THREE.LinearFilter; mapTex.push(fowTex); fowU.fowTex.value = fowTex; fowT = 0; updFow(1);
  }
  const foundGeo = new THREE.BoxGeometry(1, 1, 1), foundMat = new THREE.MeshStandardMaterial({ color: 0x77736a, roughness: 1 });
  foundMat.onBeforeCompile = s => { Object.assign(s.uniforms, fowU); s.vertexShader = s.vertexShader.replace(...FOWV).replace(...FOWV2); s.fragmentShader = s.fragmentShader.replace('#include <common>', '#include <common>\nvarying vec3 vTW;uniform sampler2D fowTex;uniform float uFowS;').replace('#include <dithering_fragment>', '#include <dithering_fragment>\ngl_FragColor.rgb*=mix(.12,1.,texture2D(fowTex,vTW.xz*uFowS+.5).r);'); };
  function updFow(k) {
    if (R.spectate || G.cfg.fog === false) { fowData.fill(255); fowTex.needsUpdate = true; return; }
    const v = G.vis[myTeam], n = fowData.length, W = G.FN;
    if (!fowA || fowA.length !== n) { fowA = new Float32Array(n); fowB = new Float32Array(n); }
    for (let i = 0; i < n; i++) fowA[i] = v.now[i] ? 255 : v.seen[i] ? 105 : 0;
    for (let z = 0; z < W; z++) for (let x = 0, i = z * W; x < W; x++, i++) fowB[i] = (fowA[i - (x > 0)] + fowA[i] * 2 + fowA[i + (x < W - 1)]) * .25;
    for (let z = 0; z < W; z++) for (let x = 0, i = z * W; x < W; x++, i++) { const t = (fowB[z > 0 ? i - W : i] + fowB[i] * 2 + fowB[z < W - 1 ? i + W : i]) * .25, c = fowData[i]; fowData[i] = c + (t - c) * k; }
    fowTex.needsUpdate = true;
  }

  /* ---------- entity views ---------- */
  const setMat = (g, m) => g.traverse(o => { if (o.isMesh && o.material !== foundMat) o.material = m; });
  function makeView(e) {
    if (e.def.civ) { const g = R.civG[e.civ], mh = new THREE.Box3().setFromObject(g).max.y - e.gh; const v = { e, g, parts: {}, meta: {}, bld: true, civ: true, pitch: 0, roll: 0, fireT: -9, mz: 0, el: 0, anim: 0, p: e.p, done: true, gy: e.gh, disc: true, sx: -1e4, sy: 0, sr: 0, inf: false, mh: Math.max(2, mh) }; views.set(e.id, v); return v; }
    const def = e.def, bld = e.kind === 'bld', g = assemble(bld ? bldModel(def) : unitModel(def), matFor(e.p, def.f, bld));
    const v = { e, g, parts: g.userData.parts, meta: g.userData.meta || {}, bld, pitch: 0, roll: 0, fireT: -9, mz: 0, el: 0, anim: Math.random() * 10, p: e.p, done: bld ? e.done : true, gy: gy(e.x, e.z), disc: false, sx: -1e4, sy: 0, sr: 0 };
    if (bld) {
      if (!def.net && !def.mine && !def.bait && !def.field && !def.trap) { const s = def.size * CS, d = (def.deep || def.size) * CS, f = new THREE.Mesh(foundGeo, foundMat); f.scale.set(s - .2, 4, d - .2); f.position.y = -1.95; f.receiveShadow = true; g.add(f); }
      g.position.set(e.x, e.gh, e.z);
      if (!e.done) { v.bm = makeMat({ paint: (F[def.f] || NEUTRAL).paint, pat: (F[def.f] || NEUTRAL).pat, team: COLORS[G.players[e.p].color].hex, build: true }); setMat(g, v.bm); }
    }
    v.inf = !!v.meta.inf; v.mh = v.meta.mh || v.meta.h || 2;
    if (def.mk === 'heli') g.scale.setScalar(def.role ? .68 : .8); else if (def.mk === 'jet') g.scale.setScalar(.85);
    scene.add(g); views.set(e.id, v); return v;
  }
  const _v = new THREE.Vector3(), _v2 = new THREE.Vector3(), _q = new THREE.Quaternion();
  function muzzleWorld(v, wi) {
    const m = v.meta, part = v.parts.barrel || v.parts.turret || v.parts.body; let p = m.muzzle;
    if (wi && m.muzzleB) p = m.muzzleB; else if (m.muzzle2 && (v.mz++ & 1)) p = m.muzzle2;
    if (!p) p = [0, v.mh * .6, v.e.r];
    const pv = part.userData.pivot || [0, 0, 0]; _v.set(p[0] - pv[0], p[1] - pv[1], p[2] - pv[2]); part.updateWorldMatrix(true, false); part.localToWorld(_v);
    part.getWorldQuaternion(_q); _v2.set(0, 0, 1).applyQuaternion(_q); return [_v.x, _v.y, _v.z, _v2.x, _v2.y, _v2.z];
  }
  /* garrisons: who holds a building and how full it is. Your team always knows; anyone else learns it only
     while the building is in sight and keeps the last thing they saw (v.gk) once it drops back into fog */
  const flagPole = new THREE.CylinderGeometry(.05, .06, 2.4, 6).translate(0, 1.2, 0), flagCloth = new THREE.PlaneGeometry(1.15, .72, 4, 1).translate(.6, 2.0, 0);
  const poleMat = new THREE.MeshStandardMaterial({ color: 0x3a3d40, roughness: .6, metalness: .5 }), flagMats = new Map(), _fw = new THREE.Vector3();
  const flagMat = p => { let m = flagMats.get(p); if (!m) { m = new THREE.MeshStandardMaterial({ color: COLORS[G.players[p].color].hex, roughness: .8, side: THREE.DoubleSide, emissive: COLORS[G.players[p].color].hex, emissiveIntensity: .25 }); flagMats.set(p, m); } return m; };
  function garSync(v, e, dt) {
    if ((v.gT = (v.gT || 0) - dt) > 0) { if (v.flag) v.flag.children[1].rotation.y = Math.sin(R.time * 3.2 + e.id) * .28; return; }
    v.gT = .25;
    const p = e.def.civ ? e.occ : e.p, n = p >= 0 ? G.usedIn(e) : 0, ours = p >= 0 && G.players[p].team === myTeam;
    if (R.spectate || ours || vis(e.x, e.z)) v.gk = n > 0 ? { p, n, cap: G.capOf(e) } : null;
    const fp = e.def.civ && v.gk ? v.gk.p : -1;
    if (fp < 0) { if (v.flag) v.flag.visible = false; return; }
    if (!v.flag) {
      if (!v.box) v.box = new THREE.Box3().setFromObject(v.g);
      const f = v.flag = new THREE.Group(); f.add(new THREE.Mesh(flagPole, poleMat), new THREE.Mesh(flagCloth, poleMat)); f.children[1].castShadow = true;
      v.box.getCenter(_fw); _fw.y = v.box.max.y - .15; v.g.worldToLocal(f.position.copy(_fw)); v.g.add(f);
    }
    v.flag.visible = true; if (v.flagP !== fp) { v.flagP = fp; v.flag.children[1].material = flagMat(fp); }
  }
  /* entrenched infantry sits in a shallow scrape with the spoil heaped round it */
  let digG = null, digMat = null;
  const digMesh = () => { if (!digG) { digG = new THREE.TorusGeometry(.72, .2, 5, 16).rotateX(-HP).scale(1, .5, 1); digMat = new THREE.MeshStandardMaterial({ color: 0x75603f, roughness: 1 }); } const m = new THREE.Mesh(digG, digMat); m.position.y = .04; m.receiveShadow = true; return m; };
  function sync(v, e, a, dt) {
    const g = v.g, P = v.parts, m = v.meta, t = R.time;
    if (v.bld) {
      if (!v.done) { if (e.done) { v.done = true; setMat(g, matFor(e.p, e.def.f, true)); if (v.bm) { v.bm.dispose(); v.bm = null; } } else v.bm.userData.u.uBuild.value = (e.bp * 1.05) * v.mh + .25; }
      if (v.p !== e.p) { v.p = e.p; setMat(g, matFor(e.p, e.def.f, e.kind === 'bld')); }
      const see = v.civ || R.spectate || e.team === myTeam || G.sees(myTeam, e); if (see) v.disc = true; g.visible = v.disc;
      if (!g.visible) return;
      if (e.def.gar) garSync(v, e, dt);
      if (P.turret) { P.turret.rotation.y = lerpAng(e.ptrot, e.trot, a); if (P.barrel) { const rc = Math.max(0, 1 - (G.t - e.fireT) * 5) * (m.recoil || 0); P.barrel.position.z = (P.barrel.userData.pivot[2] - P.turret.userData.pivot[2]) - rc; v.el = lerp(v.el, e.tgt ? (m.elev || .08) : (m.elev ? m.elev * .5 : 0), dt * 4); P.barrel.rotation.x = -v.el; } }
      if (P.radar) P.radar.rotation.y = t * 1.4;
      if (P.rocket) P.rocket.visible = !e.orbit;
      if (P.beam && e.p >= 0) P.beam.rotation.x = Math.sin(t * 1.6 + e.id) * .32;
      if (see && e.done) {
        const pl = G.players[e.p], hpk = e.hp / e.maxHp;
        if (m.smoke && pl && !pl.lowPower && Math.random() < dt * 3) { const s = m.smoke[Math.floor(Math.random() * m.smoke.length)]; fx.puff(e.x + s[0], e.gh + s[1], e.z + s[2], 1.1, .8, .8, .8, .3, 2.4, 2.2); }
        if (hpk < .55 && Math.random() < dt * (hpk < .3 ? 9 : 4)) { const s = e.def.size * CS * .3, ox = (Math.sin(e.id * 7 + Math.floor(t * .2)) * s), oz = (Math.cos(e.id * 3 + Math.floor(t * .2)) * s); fx.puff(e.x + ox, e.gh + v.mh * .6, e.z + oz, 1.5, .4, .39, .38, .32, 2.6, 2.6); if (hpk < .3) fx.fire(e.x + ox, e.gh + v.mh * .5, e.z + oz, 1.5); }
      } else if (see && e.bp > 0 && Math.random() < dt * 5) { const s = e.def.size * CS * .5; fx.spark(e.x + (Math.random() - .5) * s * 1.6, e.gh + e.bp * v.mh, e.z + (Math.random() - .5) * s * 1.6, 2); }
      return;
    }
    if (v.p !== e.p) { v.p = e.p; setMat(g, matFor(e.p, e.def.f)); }
    const see = !e.in && (R.spectate || e.team === myTeam || G.sees(myTeam, e)); g.visible = see; if (!see) return;
    const x = lerp(e.px, e.x, a), z = lerp(e.pz, e.z, a), rot = lerpAng(e.prot, e.rot, a), h = lerp(e.ph, e.h, a), d = e.def, ground = gy(x, z);
    if (d.fly) {
      v.gy = lerp(v.gy, ground, Math.min(1, dt * 2.5)); const y = (h < .2 ? ground : Math.max(v.gy, ground - 2)) + h + (h > 1 && !d.fw ? Math.sin(t * 1.3 + v.anim) * .15 : 0);
      g.position.set(x, y + (d.jet ? .55 : d.fw ? 0 : .1), z);
      const sp = e.v / (e.speed || 1), bank = d.fw ? clamp((e.bank || 0) * 1.4, -1, 1) : 0;
      v.pitch = lerp(v.pitch, d.fw ? (e.ph - e.h) * .5 : sp * .22 * (h > 1 ? 1 : 0), dt * 4); v.roll = lerp(v.roll, -bank * .85, dt * 5);
      g.rotation.set(v.pitch, rot, v.roll, 'YXZ');
      if (P.rotor) P.rotor.rotation.y = t * 31; if (P.rotor2) P.rotor2.rotation.y = -t * 31; if (P.tailrotor) P.tailrotor.rotation.x = t * 40; if (P.prop) P.prop.rotation.z = t * 42; if (P.prop2) { P.prop2.rotation.z = t * 42; if (P.prop3) P.prop3.rotation.z = t * 42; if (P.prop4) P.prop4.rotation.z = t * 42; }
      for (let i = 0; i < 4; i++) if (P['rot' + i]) P['rot' + i].rotation.y = t * 60 * (i & 1 ? 1 : -1);
      if (m.exhaust && h > 1) for (const ex of m.exhaust) { _v.set(ex[0], ex[1], ex[2]); g.updateWorldMatrix(false, false); g.localToWorld(_v); fx.glow.emit(_v.x, _v.y, _v.z, 0, 0, 0, .05, 1.1, .5, 1, .6, .25, .8); }
      if (e.drop) { if (!v.chute) { v.chute = assemble(chuteModel(), matFor(e.p, d.f)); g.add(v.chute); } } else if (v.chute) { g.remove(v.chute); v.chute = null; }
    } else {
      const r = Math.max(.8, e.r), s = Math.sin(rot), c = Math.cos(rot), hx = gy(x + r, z) - gy(x - r, z), hz = gy(x, z + r) - gy(x, z - r);
      if (!v.inf) { v.pitch = lerp(v.pitch, -Math.atan2(hx * s + hz * c, 2 * r), Math.min(1, dt * 8)); v.roll = lerp(v.roll, Math.atan2(hx * c - hz * s, 2 * r), Math.min(1, dt * 8)); }
      g.position.set(x, ground + h, z); g.rotation.set(v.pitch, rot, v.roll, 'YXZ');
      if (e.drop) { if (!v.chute) { v.chute = assemble(chuteModel(), matFor(e.p, d.f)); g.add(v.chute); } } else if (v.chute) { g.remove(v.chute); v.chute = null; }
      if (v.inf) { const go = e.v > .5 ? 1 : 0, ph = t * 11 + v.anim, w = Math.sin(ph) * .6 * go, bend = Math.cos(ph) * .9 * go; P.legL.rotation.x = w; P.legR.rotation.x = -w; if (P.shinL) { P.shinL.rotation.x = Math.max(0, -bend); P.shinR.rotation.x = Math.max(0, bend); } if (P.armL) { P.armL.rotation.x = -w * .7 * m.rig.swing[0]; P.armR.rotation.x = w * .7 * m.rig.swing[1]; } const dg = G.dug(e); if (dg && !v.dig) g.add(v.dig = digMesh()); else if (!dg && v.dig) { g.remove(v.dig); v.dig = null; } }
      else if (e.v > 5 && Math.random() < dt * 5 && M.fieldAt(M.fRoad, x, z) > 1) { const b = M.bio.base; fx.puff(x - s * r, ground + .3, z - c * r, 1.2, b[0] / 255, b[1] / 255, b[2] / 255, .22, 1.1, .5); }
      if (e.work && Math.random() < dt * 4) fx.spark(x + s * (r + .6), ground + .8, z + c * (r + .6), 2);
    }
    if (P.turret) { P.turret.rotation.y = e.tur ? lerpAng(e.ptrot, e.trot, a) - rot : 0; }
    if (P.barrel) { const rc = Math.max(0, 1 - (t - v.fireT) * 5) * (m.recoil || 0), pv = P.barrel.userData.pivot, pp = P.turret ? P.turret.userData.pivot : [0, 0, 0]; P.barrel.position.z = pv[2] - pp[2] - rc; if (m.elev) { v.el = lerp(v.el, e.tgt ? m.elev : 0, dt * (m.elevSpeed || 2.5)); P.barrel.rotation.x = -v.el; } }
    if (P.radar) P.radar.rotation.y = t * 2.2;
    if (P.cargo) P.cargo.visible = e.carry > 0;
    const hpk = e.hp / e.maxHp;
    if (!v.inf && hpk < .4 && Math.random() < dt * 5) { fx.puff(g.position.x, g.position.y + v.mh * .5, g.position.z, 1, .4, .39, .38, .3, 1.6, 2); if (hpk < .2) fx.fire(g.position.x, g.position.y + v.mh * .4, g.position.z, .8); }
  }

  /* ---------- sim hooks ---------- */
  /* a garrisoned soldier's shot flashes from the wall facing its target, somewhere up the building */
  function windowFlash(e, w) {
    const c = G.byId.get(e.in), cv = c && views.get(c.id); if (!c || c.kind !== 'bld' || !cv || !cv.g.visible || !vis(c.x, c.z)) return;
    if (!cv.box) cv.box = new THREE.Box3().setFromObject(cv.g);
    const T = G.byId.get(e.tgt), b = cv.box; let dx = T ? T.x - c.x : Math.random() - .5, dz = T ? T.z - c.z : Math.random() - .5; const l = Math.hypot(dx, dz) || 1; dx /= l; dz /= l;
    const hx = (b.max.x - b.min.x) / 2, hz = (b.max.z - b.min.z) / 2, k = Math.min(hx / Math.max(1e-3, Math.abs(dx)), hz / Math.max(1e-3, Math.abs(dz))) * .92, sd = (Math.random() - .5) * Math.min(hx, hz);
    const top = c.def.civ ? b.max.y - .8 : c.gh + 1.2, y = c.gh + 1.3 + Math.random() * Math.max(0, (top - c.gh - 1.3) * .8);
    fx.muzzle((b.min.x + b.max.x) / 2 + dx * k - dz * sd, y, (b.min.z + b.max.z) / 2 + dz * k + dx * sd, dx, 0, dz, (SZ[w.type] || 1) * 1.2, 0); sfx('gun', c.x, c.z);
  }
  const SZ = { bullet: .45, autocannon: .8, cannon: 1.9, missile: 1, sam: 1, arty: 2.6, rocket: 1.1 };
  const surfOf = T => T.kind === 'bld' ? 'bld' : T.def.fly && T.h > 1 ? 'air' : T.def.armor === 'inf' ? 'inf' : 'veh';
  const hooks = R.hooks = {
    muzzle(e, wi, w) {
      const v = views.get(e.id); if (e.in && (!v || !v.g.visible)) { windowFlash(e, w); return; } if (!v || !v.g.visible) return; v.fireT = R.time;
      const p = v.lastMz = muzzleWorld(v, wi), cls = fx.wclass(w);
      fx.shot(cls, p);
      if (w.proj === 'missile' || w.proj === 'rocket' || w.proj === 'scud') sfx('missile', e.x, e.z);
      else if (w.type === 'cannon' || w.type === 'arty') { sfx(w.type === 'arty' ? 'arty' : 'cannon', e.x, e.z); shake(e.x, e.z, w.type === 'arty' ? .3 : .18); }
      else sfx(w.type === 'autocannon' ? 'auto' : 'gun', e.x, e.z);
    },
    tracer(e, T, w, mx, my, mz) {
      if (!vis(e.x, e.z) && !vis(T.x, T.z)) return; const v = views.get(e.id), p = v && v.lastMz ? v.lastMz : [mx, my, mz], tv = views.get(T.id), th = tv ? tv.mh * .5 : 1;
      const tx = T.x + (Math.random() - .5) * T.r, tz = T.z + (Math.random() - .5) * T.r, ty = (T.kind === 'bld' ? T.gh : gy(T.x, T.z)) + T.h + th * (.5 + Math.random());
      fx.bullet(fx.wclass(w), p[0], p[1], p[2], tx, ty, tz, surfOf(T), T.r);
    },
    proj() { },
    impact(p, hit) {
      if (!vis(p.x, p.z)) return; const k = p.vis || p.k, s = p.w.splash || (k === 'shell' ? 1.7 : 2.3), cls = fx.wclass(p.w), T = hit && p.tgt ? G.byId.get(p.tgt) : null;
      fx.impact(k === 'bomb' ? 'bomb' : cls, p.x, p.y, p.z, T ? surfOf(T) : 'ground', s * (k === 'scud' ? 1.3 : 1), !!p.air); sfx(s > 6 ? 'bigboom' : 'boom', p.x, p.z); shake(p.x, p.z, s * .12 + (cls === 'tank' ? .12 : 0));
    },
    boom(x, y, z, s, kind) { if (!vis(x, z)) return; fx.boom(x, y, z, s, kind); if (kind !== 'dust' && kind !== 'smoke') { sfx(s > 6 ? 'bigboom' : 'boom', x, z); shake(x, z, s * .1); } },
    die(e) {
      const v = views.get(e.id); if (!v) return; views.delete(e.id);
      if (v.civ) { R.civRuin(e.civ); if (!vis(e.x, e.z)) return; const s = e.r * 2; for (let i = 0; i < 4; i++) fx.boom(e.x + (Math.random() - .5) * s * .7, e.gh + 1 + Math.random() * v.mh * .5, e.z + (Math.random() - .5) * s * .7, s * .3, 'he'); fx.boom(e.x, e.gh, e.z, s, 'dust'); sfx('bigboom', e.x, e.z); shake(e.x, e.z, 1.2); return; }
      if (!v.g.visible || e.gone) { scene.remove(v.g); return; }
      const g = v.g, y = g.position.y; v.t = 0;
      if (e.sold) { fx.boom(e.x, e.gh, e.z, e.def.size, 'dust'); scene.remove(g); sfx('cash', e.x, e.z); return; }
      if (v.bld) { const s = e.def.size * CS; for (let i = 0; i < 4; i++) fx.boom(e.x + (Math.random() - .5) * s * .7, e.gh + 1 + Math.random() * v.mh * .5, e.z + (Math.random() - .5) * s * .7, s * .34, 'he'); fx.scorch(e.x, e.gh, e.z, s * 1.5); sfx('bigboom', e.x, e.z); shake(e.x, e.z, 1.2); v.kind = 'bld'; setMat(g, charMat); crumple(g, s * .025, v.mh * .25); }
      else if (v.inf) { v.kind = 'inf'; fx.puff(e.x, y + 1, e.z, .8, .5, .1, .08, .5, .5, .5); }
      else if (e.def.fly && e.h > 2) { v.kind = 'air'; v.vy = 0; v.vx = (e.vx || 0) * .7; v.vz = (e.vz || 0) * .7; fx.boom(e.x, y, e.z, 2.2, 'air'); sfx('boom', e.x, e.z); setMat(g, charMat); crumple(g, e.r * .05, e.r * .15); }
      else {
        v.kind = 'veh'; fx.boom(e.x, y + 1, e.z, e.r * 1.5, 'he'); sfx('boom', e.x, e.z); setMat(g, charMat); crumple(g, e.r * .05, e.r * .22); fx.scorch(e.x, gy(e.x, e.z), e.z, e.r * 3.2);
        g.rotation.x += rnd(-.07, .07); g.rotation.z += rnd(-.09, .09); g.position.y -= e.r * .07;
        const t = v.parts.turret;
        if (t && e.def.tags.includes('tank') && Math.random() < .5) { scene.attach(t); v.toss = { o: t, vx: rnd(-3, 3), vy: rnd(8, 12), vz: rnd(-3, 3), rx: rnd(-5, 5), rz: rnd(-5, 5), done: false }; fx.boom(e.x, y + 2, e.z, e.r * 1.2, 'he'); }
        else if (t) { t.rotation.y += rnd(-.75, .75); t.rotation.z = rnd(-.15, .15); }
      }
      corpses.push(v);
    },
    spawn() { }, placed(b) { sfx('place', b.x, b.z); }, built(b) { if (b.p === me) sfx('built'); if (vis(b.x, b.z)) fx.ring(b.x, b.gh, b.z, b.r * 1.6, 0x9fe8ff, .7); },
    cash(e, amt) { if (e.p === me) R.floats.push({ x: e.x, y: gy(e.x, e.z) + (e.h || 0) + 3, z: e.z, text: '+$' + amt, t: 0, c: '#ffe066' }); },
    crate(cr) { if (G && !R.spectate) sfx('jet', cr.x, cr.z); },
    crateOpen(cr, e) { const y = gy(cr.x, cr.z); fx.ring(cr.x, y, cr.z, 5, 0xffd040, .9); fx.ring(cr.x, y, cr.z, 9, 0xffffff, .5); if (e.p === me) { sfx('rank'); R.floats.push({ x: cr.x, y: y + 4, z: cr.z, text: { cash: 'SUPPLY: CASH', vet: 'SUPPLY: FIELD PROMOTION', repair: 'SUPPLY: REPAIR KIT', intel: 'SUPPLY: INTEL' }[cr.kind], t: 0, c: '#ffd040' }); } },
    promote(e) { if (vis(e.x, e.z)) fx.ring(e.x, gy(e.x, e.z), e.z, 3, 0xffe066, .8); if (e.p === me) sfx('rank'); },
    capture(b) { if (vis(b.x, b.z)) fx.ring(b.x, b.gh, b.z, 6, 0xffffff, .9); if (b.p === me) sfx('built'); },
    turned(u) { if (vis(u.x, u.z)) { const y = gy(u.x, u.z) + (u.h || 0); fx.ring(u.x, y, u.z, u.r * 2 + 1.5, 0x7fd0ff, .9); fx.ring(u.x, y, u.z, u.r + 1, 0xffffff, .7); } if (u.p === me) sfx('rank'); },
    ignite(zn) { if (vis(zn.x, zn.z)) fx.scorch(zn.x, zn.y, zn.z, zn.r * 2.3); },
    launch(e) { const v = views.get(e.id), pd = (v && v.g.userData.meta && v.g.userData.meta.pad) || [0, 1, 0]; rockets.push({ x: e.x + pd[0], y: e.gh + pd[1], z: e.z + pd[2], v: 0, t: 0, g: null }); sfx('jet', e.x, e.z); shake(e.x, e.z, .8); },
    fear(b, dur) { fears.push({ b, until: G.t + dur, n: 0 }); },
    takeoff(e) { sfx('jet', e.x, e.z); }, landed() { }, pileOut() { },
    heal(t) { if (vis(t.x, t.z)) { fx.ring(t.x, gy(t.x, t.z), t.z, t.r * 1.8, 0x66ff99, .8); } },
    sold() { },
    beam(e, T, w, mx, my, mz) {
      if (!vis(e.x, e.z) && !vis(T.x, T.z)) return; const v = views.get(e.id), p = v && v.lastMz ? v.lastMz : [mx, my, mz], ty = (T.kind === 'bld' ? T.gh + 1.5 : gy(T.x, T.z) + T.h + 1);
      if (w.proj === 'beam') { for (let i = 0; i < 3; i++) fx.tracer(p[0], p[1], p[2], T.x, ty, T.z, true); fx.spark(T.x, ty, T.z, 4); }
      else fx.ring(T.x, T.kind === 'bld' ? T.gh : gy(T.x, T.z), T.z, T.r * 1.6, w.proj === 'pulse' ? 0x66d9ff : 0xff5540, .9);
    },
    pd(e, p) { if (!vis(e.x, e.z)) return; const y = (e.kind === 'bld' ? e.gh : gy(e.x, e.z)) + 2.4; for (let i = 0; i < 3; i++) fx.tracer(e.x, y, e.z, p.x + (Math.random() - .5), p.y + (Math.random() - .5), p.z + (Math.random() - .5), true); sfx('auto', e.x, e.z); },
    flare(e) { if (vis(e.x, e.z)) { const y = gy(e.x, e.z) + e.h - .6; for (let i = 0; i < 4; i++) fx.spark(e.x + (Math.random() - .5) * 4, y - Math.random() * 1.5, e.z + (Math.random() - .5) * 4, 3); } },
    intercept(x, y, z) { if (vis(x, z)) { fx.boom(x, y, z, 1.3, 'air'); sfx('boom', x, z); } },
    stun(t) { if (vis(t.x, t.z)) fx.ring(t.x, t.kind === 'bld' ? t.gh : gy(t.x, t.z), t.z, t.r * 1.4, 0x66d9ff, .7); },
    hpm(e, a, H) { if (!vis(e.x, e.z)) return; const y = gy(e.x, e.z) + 3; for (let i = -3; i <= 3; i++) { const b = a + i * H.cone / 6; fx.tracer(e.x, y, e.z, e.x + Math.sin(b) * H.range, y + 5, e.z + Math.cos(b) * H.range, true); } fx.ring(e.x, gy(e.x, e.z), e.z, 4, 0xffb050, .5); sfx('auto', e.x, e.z); },
    dig(e, T) { if (vis(T.x, T.z) || T.team === myTeam) fx.ring(T.x, T.gh, T.z, T.r * 1.5, 0xffa030, 1.6); if (vis(e.x, e.z)) fx.boom(e.x, gy(e.x, e.z), e.z, 1.6, 'dust'); },
    paradrop(b) { if (vis(b.x, b.z)) fx.ring(b.x, b.gh, b.z, b.r * 1.5, 0xffe066, .9); },
    salvage(w) { if (vis(w.x, w.z)) fx.ring(w.x, gy(w.x, w.z), w.z, 2.4, 0xffe066, .7); },
    power(id, pl, x, z, hq) {
      const a = Math.atan2(z - hq.z, x - hq.x), ca = Math.cos(a), sa = Math.sin(a), y = gy(x, z);
      const fly = (model, f, off, alt, lead, dur, sc = 1) => { const g = assemble(model, matFor(pl.i, f)); g.scale.setScalar(sc); scene.add(g); planes.push({ g, x0: x - ca * 260 - sa * off, z0: z - sa * 260 + ca * off, x1: x + ca * 260 - sa * off, z1: z + sa * 260 + ca * off, y: y + alt, t: -lead, dur, rot: Math.atan2(ca, sa) }); };
      if (id === 'strike') { fly(unitModel({ id: 'c_raptor', f: 'coalition', mk: 'jet', mo: { type: 'raptor' }, fly: true, armor: 'air' }), 'coalition', -5, 22, 0, 5.2); fly(unitModel({ id: 'c_raptor', f: 'coalition', mk: 'jet', mo: { type: 'raptor' }, fly: true, armor: 'air' }), 'coalition', 6, 23, .25, 5.2); sfx('jet', x, z); }
      else if (id === 'carpet') { fly(planeModel('bomber'), 'coalition', 0, 34, 0, 7.6); sfx('jet', x, z); }
      else if (id === 'mop') { fly(planeModel('bomber'), 'coalition', 0, 40, .4, 8); sfx('jet', x, z); }
      else if (id === 'airdrop') { fly(planeModel('cargo'), 'coalition', 0, 30, 0, 7.4); sfx('jet', x, z); }
      if (pl.team === myTeam || vis(x, z)) { fx.ring(x, y, z, 6, id === 'repair' ? 0x66ff99 : id === 'recon' ? 0x7fd0ff : 0xff5540, 1.4); }
      if (id === 'blackout' && vis(x, z)) for (let i = 0; i < 20; i++) fx.spark(x + (Math.random() - .5) * 30, y + 3 + Math.random() * 4, z + (Math.random() - .5) * 30, 3);
      if (id === 'scudstrike' || id === 'firestorm' || id === 'hgv' || id === 'shahedwave') sfx('missile', hq.x, hq.z);
    },
  };
  function shake(x, z, a) { const d = Math.hypot(x - R.cam.x, z - R.cam.z); shakeA = Math.min(1.6, shakeA + a * clamp(1 - d / (R.cam.dist * 1.6), 0, 1)); }
  R.shake = shake;

  /* ---------- selection rings, ghost, reticle ---------- */
  const ringGeo = new THREE.RingGeometry(.86, 1, 28).rotateX(-HP), ringMesh = new THREE.InstancedMesh(ringGeo, new THREE.MeshBasicMaterial({ transparent: true, opacity: .9, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -6, polygonOffsetUnits: -6 }), 500);
  ringMesh.frustumCulled = false; ringMesh.renderOrder = 4; ringMesh.count = 0; scene.add(ringMesh);
  /* contact shadows: a soft dark patch under every ground unit, so vehicles and squads sit on the terrain instead of floating over it */
  const aoTex = (() => { const c = document.createElement('canvas'); c.width = c.height = 64; const x = c.getContext('2d'), g = x.createRadialGradient(32, 32, 3, 32, 32, 32); g.addColorStop(0, 'rgba(0,0,0,.6)'); g.addColorStop(.5, 'rgba(0,0,0,.34)'); g.addColorStop(1, 'rgba(0,0,0,0)'); x.fillStyle = g; x.fillRect(0, 0, 64, 64); return new THREE.CanvasTexture(c); })();
  const aoMesh = new THREE.InstancedMesh(new THREE.PlaneGeometry(2, 2).rotateX(-HP), new THREE.MeshBasicMaterial({ map: aoTex, transparent: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -4, polygonOffsetUnits: -4 }), 700);
  aoMesh.frustumCulled = false; aoMesh.renderOrder = 1; aoMesh.count = 0; scene.add(aoMesh);
  const _m = new THREE.Matrix4(), _s = new THREE.Vector3(), _c = new THREE.Color(), QI = new THREE.Quaternion();
  let ghost = null, ghostDef = null; const ghostMat = new THREE.MeshBasicMaterial({ color: 0x66ff99, transparent: true, opacity: .42, depthWrite: false });
  const gfoot = new THREE.Mesh(new THREE.PlaneGeometry(1, 1).rotateX(-HP), new THREE.MeshBasicMaterial({ color: 0x66ff99, transparent: true, opacity: .3, depthWrite: false })); gfoot.visible = false; gfoot.renderOrder = 5; scene.add(gfoot);
  R.setGhost = def => { if (ghost) { scene.remove(ghost); ghost = null; } ghostDef = def; gfoot.visible = false; if (def) { ghost = assemble(bldModel(def), ghostMat, false); ghost.visible = false; scene.add(ghost); } };
  R.ghostAt = (x, z, ok) => { if (!ghost) return; const [sx, sz] = G.snapB(ghostDef, x, z), s = ghostDef.size * CS, y = gy(sx, sz); ghost.visible = gfoot.visible = true; ghost.position.set(sx, y + .1, sz); gfoot.position.set(sx, y + .25, sz); gfoot.scale.set(s, 1, (ghostDef.deep || ghostDef.size) * CS); ghostMat.color.setHex(ok ? 0x66ff99 : 0xff5544); gfoot.material.color.setHex(ok ? 0x66ff99 : 0xff5544); };
  const reticle = new THREE.Mesh(new THREE.RingGeometry(.94, 1, 64).rotateX(-HP), new THREE.MeshBasicMaterial({ color: 0xff5540, transparent: true, opacity: .85, depthTest: false, depthWrite: false })); reticle.visible = false; reticle.renderOrder = 20; scene.add(reticle);
  R.setReticle = (r, x, z, col = 0xff5540) => { reticle.visible = r > 0; if (r > 0) { reticle.scale.set(r, 1, r); reticle.position.set(x, gy(x, z) + .6, z); reticle.material.color.setHex(col); } };
  const rallyM = new THREE.Group(); { const pole = new THREE.Mesh(new THREE.CylinderGeometry(.06, .06, 3.4, 5), new THREE.MeshBasicMaterial({ color: 0xdddddd })); pole.position.y = 1.7; const fl = new THREE.Mesh(new THREE.PlaneGeometry(1.4, .8), new THREE.MeshBasicMaterial({ color: 0xffd040, side: THREE.DoubleSide })); fl.position.set(.7, 3, 0); rallyM.add(pole, fl); rallyM.visible = false; scene.add(rallyM); }
  R.ping = (x, z, col = 0x66ff99) => fx.ring(x, gy(x, z), z, 2.4, col, .45);

  /* ---------- camera / picking ---------- */
  /* Edge limit: at most half of the playfield (the screen above the HUD bar) may show ground past the map edge.
     Ground offsets of a grid of screen points from the look-at point depend only on zoom/tilt/yaw/aspect, so they are
     computed once per frame. Along an edge the playfield centre stops on the edge line (written back to R.cam); in a corner the
     view is pulled toward the map centre until no more than half of the grid is off the map. That pull is returned rather
     than written back, so scrolling out of a corner slides along the edge instead of starting from the pulled-in spot. */
  const VG = [], VGX = 16, VGY = 10, _vt = [0, 0];
  function clampView(c, cp, sp, H) {
    const sy = Math.sin(c.yaw), cy = Math.cos(c.yaw), tf = Math.tan(camera.fov * Math.PI / 360), ta = tf * camera.aspect, vb = R.h ? -1 + 2 * clamp((R.barH || 0) / R.h, 0, .9) : -1;
    const px = sy * cp * c.dist, py = sp * c.dist, pz = cy * cp * c.dist, off = (u, v, k) => {
      const dx = -sy * cp + u * ta * cy - v * tf * sy * sp, dy = -sp + v * tf * cp, dz = -cy * cp - u * ta * sy - v * tf * cy * sp, t = py / Math.max(-dy, .05);
      VG[k] = px + t * dx; VG[k + 1] = pz + t * dz;
    };
    let n = 0; for (let j = 0; j < VGY; j++) for (let i = 0; i < VGX; i++, n += 2) off((i + .5) / VGX * 2 - 1, vb + (j + .5) / VGY * (1 - vb), n);
    off(0, (1 + vb) / 2, n); const ox = VG[n], oz = VG[n + 1];
    c.x = clamp(c.x + ox, -H, H) - ox; c.z = clamp(c.z + oz, -H, H) - oz;
    const bad = (x, z) => { let k = 0; for (let m = 0; m < n; m += 2) if (Math.abs(x + VG[m]) > H || Math.abs(z + VG[m + 1]) > H) k++; return k * 4 > n; };
    if (!bad(c.x, c.z)) { _vt[0] = c.x; _vt[1] = c.z; return _vt; }
    let lo = 0, hi = 1; for (let it = 0; it < 12; it++) { const m = (lo + hi) / 2; if (bad(c.x * m, c.z * m)) hi = m; else lo = m; }
    _vt[0] = c.x * lo; _vt[1] = c.z * lo; return _vt;
  }
  function updCamera(dt) {
    const c = R.cam; c.dist = clamp(c.dist, 30, 190);
    const cp = Math.cos(c.pitch), sp = Math.sin(c.pitch);
    const [vx, vz] = clampView(c, cp, sp, M.HALF);
    c.y = lerp(c.y, gy(vx, vz), Math.min(1, dt * 4));
    shakeA *= Math.max(0, 1 - dt * 5);
    camera.position.set(vx + Math.sin(c.yaw) * cp * c.dist + (Math.random() - .5) * shakeA, c.y + sp * c.dist + (Math.random() - .5) * shakeA, vz + Math.cos(c.yaw) * cp * c.dist);
    camera.lookAt(vx, c.y, vz); camera.updateMatrixWorld();
    scene.fog.near = c.dist * 1.6; scene.fog.far = c.dist * 5 + 260;
    const sh = clamp(c.dist * 1.15, 60, 190), sc = sun.shadow.camera;
    sun.target.position.set(vx, c.y, vz - c.dist * .12 * Math.cos(c.yaw)); sun.position.copy(sun.target.position).addScaledVector(SUN, 260);
    if (sc.right !== sh) { sc.left = -sh; sc.right = sh; sc.top = sh; sc.bottom = -sh; sc.near = 20; sc.far = 520; sc.updateProjectionMatrix(); }
  }
  const ray = new THREE.Raycaster(), ndc = new THREE.Vector2();
  R.pick = (mx, my) => {
    ndc.set(mx / R.w * 2 - 1, -(my / R.h) * 2 + 1); ray.setFromCamera(ndc, camera); const o = ray.ray.origin, d = ray.ray.direction; if (d.y > -.02) return null;
    let t0 = 0, t1 = 0, step = 3;
    for (let t = 0; t < 900; t += step) { const x = o.x + d.x * t, y = o.y + d.y * t, z = o.z + d.z * t; if (y <= gy(x, z)) { t1 = t; break; } t0 = t; t1 = -1; }
    if (t1 < 0) { const t = -o.y / d.y; return { x: o.x + d.x * t, z: o.z + d.z * t }; }
    for (let i = 0; i < 8; i++) { const t = (t0 + t1) / 2, x = o.x + d.x * t, z = o.z + d.z * t; if (o.y + d.y * t <= gy(x, z)) t1 = t; else t0 = t; }
    return { x: o.x + d.x * t1, z: o.z + d.z * t1 };
  };
  const proj = (x, y, z) => { _v.set(x, y, z).project(camera); return [(_v.x + 1) / 2 * R.w, (1 - _v.y) / 2 * R.h, _v.z]; };
  R.project = proj;
  R.entAt = (mx, my, filter) => { let best = null, bd = 1e9; for (const v of views.values()) { if (!v.g.visible || v.sx < -1e3 || (filter && !filter(v.e))) continue; const d = Math.hypot(v.sx - mx, v.sy - my) / Math.max(10, v.sr); if (d < 1 && d < bd) { bd = d; best = v.e; } } return best; };
  /* forgiving pick for garrison / boarding targets: a hit anywhere on the building or vehicle (tight box first,
     then a box padded by a couple of metres), else the nearest candidate whose screen disc the cursor is close to */
  const _gb = new THREE.Box3(), _gh = new THREE.Vector3();
  R.grabAt = (mx, my, filter) => {
    ndc.set(mx / R.w * 2 - 1, -(my / R.h) * 2 + 1); ray.setFromCamera(ndc, camera); const r = ray.ray;
    let best = null, bs = 1e18;
    for (const v of views.values()) {
      if (!v.g.visible || !filter(v.e)) continue; const e = v.e, gp = v.g.position;
      if (v.civ) { if (!v.box) v.box = new THREE.Box3().setFromObject(v.g); _gb.copy(v.box); }
      else { const h = v.bld ? e.def.size * CS * .5 : Math.max(e.r, 1); _gb.min.set(gp.x - h, gp.y - .3, gp.z - h); _gb.max.set(gp.x + h, gp.y + v.mh, gp.z + h); }
      let s = 1e18;
      if (r.intersectBox(_gb, _gh)) s = _gh.distanceTo(r.origin);
      else if (r.intersectBox(_gb.expandByScalar(v.bld ? 2.5 : 2.2), _gh)) s = 1e6 + _gh.distanceTo(r.origin);
      else if (v.sx > -1e3) { const d = Math.hypot(v.sx - mx, v.sy - my) - v.sr; if (d < 34) s = 1e9 + d; }
      if (s < bs) { bs = s; best = e; }
    }
    return best;
  };
  R.inBox = (x0, y0, x1, y1, filter) => { const out = []; for (const v of views.values()) if (v.g.visible && !v.bld && v.sx >= x0 && v.sx <= x1 && v.sy >= y0 && v.sy <= y1 && (!filter || filter(v.e))) out.push(v.e); return out; };
  R.onScreen = filter => { const out = []; for (const v of views.values()) if (v.g.visible && v.sx >= 0 && v.sx <= R.w && v.sy >= 0 && v.sy <= R.h && filter(v.e)) out.push(v.e); return out; };

  /* ---------- per frame ---------- */
  R.setGame = (g, local, spectate) => {
    for (const v of views.values()) scene.remove(v.g); views.clear(); for (const v of corpses) dropCorpse(v); corpses.length = 0; for (const p of planes) scene.remove(p.g); planes.length = 0; for (const r of rockets) if (r.g) scene.remove(r.g); rockets.length = 0; fears.length = 0; crateViews.clear(); mats.clear(); flagMats.clear(); R.sel.clear(); R.floats.length = 0;
    G = g; M = g.M; me = local; myTeam = g.players[local] ? g.players[local].team : -1; R.spectate = !!spectate; R.G = g;
    buildWorld();
    const pl = g.players[local] || g.players[0]; R.cam.x = pl.sx; R.cam.z = pl.sz; R.cam.dist = 105; R.cam.yaw = 0; R.cam.y = gy(pl.sx, pl.sz);
  };
  let sweepT = 0;
  R.frame = (alpha, dt) => {
    if (!G || R.lost) return; R.time += dt; fowU.uTime.value = R.time; const t = R.time;
    fowT += dt; if (fowT > .08) { updFow(Math.min(1, fowT * 5)); fowT = 0; }
    if ((sweepT += dt) > 1) { sweepT = 0; for (const [id, v] of views) if (!v.e.alive) { scene.remove(v.g); views.delete(id); } }
    updCamera(dt);
    let rn = 0, an = 0; const aoOn = R.quality !== 'low', pxPerU = R.h / (2 * Math.tan(camera.fov * Math.PI / 360));
    for (const e of G.ents) {
      if (!e.alive) continue; /* killed this tick: die() already took its view, a new one would freeze in place */
      const v = views.get(e.id) || makeView(e); sync(v, e, alpha, dt);
      if (!v.g.visible) { v.sx = -1e4; continue; }
      const gp = v.g.position; _v.set(gp.x, gp.y + v.mh * .45, gp.z); const dist = _v.distanceTo(camera.position); _v.project(camera);
      if (_v.z > 1 || Math.abs(_v.x) > 1.2 || Math.abs(_v.y) > 1.2) { v.sx = -1e4; } else { v.sx = (_v.x + 1) / 2 * R.w; v.sy = (1 - _v.y) / 2 * R.h; v.sr = Math.max(e.r, v.inf ? 1 : e.r) * pxPerU / dist * 1.15; }
      if (aoOn && v.sx > -1e3 && e.kind === 'unit' && !e.def.fly && !e.in && an < 700) { const k = e.r * (v.inf ? 1.5 : 1.2); _m.compose(_v2.set(gp.x, gp.y + .07, gp.z), v.g.quaternion, _s.set(v.inf ? k : k * .82, 1, v.inf ? k : k * 1.3)); aoMesh.setMatrixAt(an++, _m); }
      if ((R.sel.has(e.id) || R.hover === e.id) && rn < 500) {
        const r = v.civ ? e.r * 1.25 : v.bld ? e.def.size * CS * .62 : e.r * 1.25 + .3; _m.compose(_v2.set(gp.x, v.bld ? e.gh + .3 : e.def.fly ? gp.y - .4 : gp.y + .25, gp.z), QI, _s.set(r, 1, r)); ringMesh.setMatrixAt(rn, _m);
        ringMesh.setColorAt(rn, _c.setHex(e.p === me || (v.civ && e.occ === me) ? 0x55ff88 : e.team === myTeam ? 0x66bbff : e.team < 0 ? 0xffe066 : 0xff5544)); rn++;
      }
    }
    aoMesh.count = an; aoMesh.instanceMatrix.needsUpdate = true;
    ringMesh.count = rn; ringMesh.instanceMatrix.needsUpdate = true; if (ringMesh.instanceColor) ringMesh.instanceColor.needsUpdate = true;
    /* corpses */
    for (let i = corpses.length - 1; i >= 0; i--) {
      const v = corpses[i], g = v.g; v.t += dt; let done = false;
      if (v.kind === 'inf') { g.rotation.x = -Math.min(HP, v.t * 5); g.position.y -= v.t > 4 ? dt * .5 : 0; done = v.t > 7; }
      else if (v.kind === 'bld') { if (v.t < 2.4) { g.position.y -= dt * v.mh * .2; g.rotation.z = Math.sin(v.t * 30) * .006; if (Math.random() < dt * 14) { const s = v.e.def.size; fx.puff(v.e.x + (Math.random() - .5) * s * 2, v.e.gh + .6, v.e.z + (Math.random() - .5) * s * 2, 2.4, .5, .47, .42, .55, 2.2, 1.4); } } else if (Math.random() < dt * 2) fx.puff(v.e.x, v.e.gh + .5, v.e.z, 2, .15, .14, .13, .5, 3, 2.4); if (v.t > 2.4 && v.t < 14 && Math.random() < dt * 5) fx.fire(v.e.x + (Math.random() - .5) * v.e.def.size * 2, v.e.gh + .8, v.e.z + (Math.random() - .5) * v.e.def.size * 2, 1.2); done = v.t > 40; if (v.t > 36) g.position.y -= dt * 2; }
      else if (v.kind === 'air') { v.vy -= 22 * dt; g.position.x += v.vx * dt; g.position.z += v.vz * dt; g.position.y += v.vy * dt; g.rotation.z += dt * 2.6; g.rotation.x += dt * .9; fx.puff(g.position.x, g.position.y, g.position.z, 1.2, .32, .31, .3, .42, 1.4, .6); fx.fire(g.position.x, g.position.y, g.position.z, .9); if (g.position.y <= gy(g.position.x, g.position.z) + .4) { const gx = g.position.x, gz = g.position.z, h0 = gy(gx, gz); fx.boom(gx, g.position.y, gz, 3.2, 'he'); sfx('boom', gx, gz); fx.scorch(gx, h0, gz, v.e.r * 4); crumple(g, v.e.r * .06, v.e.r * .3); g.position.y = h0 + .2; g.rotation.x = rnd(-.15, .15); g.rotation.z = rnd(-.5, .5); v.kind = 'veh'; v.t = 0; } }
      else {
        const gx = g.position.x, gz = g.position.z, r = v.e.r || 1.5, burn = Math.max(0, 1 - v.t / 11);
        if (Math.random() < dt * (2 + 6 * burn)) fx.puff(gx, g.position.y + r * .8, gz, 1 + r * .5, .16, .15, .14, .45 * (.4 + burn), 3.2, 2.8);
        if (Math.random() < dt * 14 * burn) fx.fire(gx + rnd(-.4, .4) * r, g.position.y + r * .55, gz + rnd(-.4, .4) * r, .5 + r * .5 * burn);
        const T = v.toss;
        if (T && !T.done) { const o = T.o; T.vy -= 22 * dt; o.position.x += T.vx * dt; o.position.y += T.vy * dt; o.position.z += T.vz * dt; o.rotation.x += T.rx * dt; o.rotation.z += T.rz * dt; if (Math.random() < dt * 20) fx.puff(o.position.x, o.position.y, o.position.z, .9, .2, .19, .18, .4, 1.2, .5); const h = gy(o.position.x, o.position.z) + .25; if (T.vy < 0 && o.position.y <= h) { o.position.y = h; T.done = true; o.rotation.x = Math.round(o.rotation.x / Math.PI) * Math.PI + rnd(-.3, .3); o.rotation.z = rnd(-.3, .3); fx.boom(o.position.x, h, o.position.z, 1.2, 'dust'); } }
        if (v.t > 30) { g.position.y -= dt * .5; if (T) T.o.position.y -= dt * .5; } done = v.t > 36;
      }
      if (done) { dropCorpse(v); corpses.splice(i, 1); }
    }
    /* ground left burning by a superweapon */
    for (const zn of G.zones || []) {
      if (!vis(zn.x, zn.z)) continue; const k = Math.min(1, (zn.until - G.t) / 4); let n = zn.r * zn.r * dt * k * 1.1; n = (n | 0) + (Math.random() < n % 1 ? 1 : 0);
      for (let i = 0; i < n; i++) {
        const a = Math.random() * TAU, r = Math.sqrt(Math.random()) * zn.r * .92, px = zn.x + Math.cos(a) * r, pz = zn.z + Math.sin(a) * r, py = gy(px, pz);
        fx.glow.emit(px, py + .5, pz, rnd(-.4, .4), rnd(2, 5.5), rnd(-.4, .4), rnd(.5, 1.1), rnd(1.6, 2.8), .5, 1, rnd(.38, .6), .1, .85);
        if (Math.random() < .28) fx.smoke.emit(px, py + 2, pz, rnd(.6, 1.8), rnd(2.5, 5), rnd(-.5, .5), rnd(3, 5), 2, rnd(5, 8), .13, .12, .11, .5, -.3, .35);
        if (Math.random() < .1) fx.spark(px, py + .8, pz, 2);
      }
      if (Math.random() < dt * 4) fx.flash(zn.x + rnd(-.3, .3) * zn.r, zn.y + 1.2, zn.z + rnd(-.3, .3) * zn.r, zn.r * 1.5, .55, .22, .05, .45);
    }
    for (let i = rockets.length - 1; i >= 0; i--) {
      const r = rockets[i]; if (!r.g) { r.g = new THREE.Group(); const b = new THREE.Mesh(new THREE.CylinderGeometry(.56, .56, 6.6, 12), rocketMat), nc = new THREE.Mesh(new THREE.ConeGeometry(.56, 1.7, 12), rocketMat); b.position.y = 3.3; nc.position.y = 7.45; r.g.add(b, nc); scene.add(r.g); }
      r.t += dt; r.v += (r.t < 1.2 ? 1.5 : 15) * dt; r.y += r.v * dt; if (r.t > 4) r.x += dt * (r.t - 4) * 3; r.g.position.set(r.x, r.y, r.z); r.g.rotation.z = r.t > 4 ? -Math.min(.5, (r.t - 4) * .08) : 0;
      for (let k = 0; k < 3; k++) fx.glow.emit(r.x + rnd(-.2, .2), r.y - .5 - k * .8, r.z + rnd(-.2, .2), rnd(-.5, .5), -rnd(2, 6), rnd(-.5, .5), rnd(.25, .5), 2.4, .8, 1, rnd(.6, .8), .3, 1);
      if (Math.random() < dt * 40) { const sp = r.t < 2.5 ? 3 : 1; fx.smoke.emit(r.x, r.y - 1.5, r.z, rnd(-1.5, 1.5) * sp, rnd(-2, 1), rnd(-1.5, 1.5) * sp, rnd(3, 6), 2, rnd(6, 10), .86, .85, .83, .55, -.1, .6); }
      if (r.y > 260) { scene.remove(r.g); rockets.splice(i, 1); }
    }
    for (let i = fears.length - 1; i >= 0; i--) {
      const f = fears[i], b = f.b; if (G.t >= f.until || !b.alive) { fears.splice(i, 1); continue; } if (!(R.spectate || b.team === myTeam || G.seenAt(myTeam, b.x, b.z))) continue;
      f.n -= dt; if (f.n <= 0) { f.n = .7; fx.ring(b.x, b.gh, b.z, b.r * 2.2, 0xff2a20, .7); } if (Math.random() < dt * 6) fx.puff(b.x + rnd(-1, 1) * b.r, b.gh + 1, b.z + rnd(-1, 1) * b.r, 1.6, .25, .05, .05, .4, 1.8, 2.4);
    }
    for (let i = planes.length - 1; i >= 0; i--) { const p = planes[i]; p.t += dt; const u = p.t / p.dur; p.g.visible = u >= 0; p.g.position.set(lerp(p.x0, p.x1, u), p.y, lerp(p.z0, p.z1, u)); p.g.rotation.y = p.rot; if (u > 1) { scene.remove(p.g); planes.splice(i, 1); } }
    if (G.wrecks) {
      for (const w of G.wrecks) if (w.amt > 0 && !wreckViews.has(w.id)) { let g; if (WORLD.scrapPile) g = assemble(WORLD.scrapPile(), R.civMat); else { g = new THREE.Mesh(new THREE.BoxGeometry(2.2, .5, 1.6), wreckMat); } g.position.set(w.x, gy(w.x, w.z) + .03, w.z); g.rotation.y = (w.id * 2.3) % TAU; world.add(g); wreckViews.set(w.id, { w, g }); }
      for (const [id, wv] of wreckViews) { if (wv.w.amt <= 0 || wv.w.until <= G.t) { world.remove(wv.g); wreckViews.delete(id); } else wv.g.visible = R.spectate || G.seenAt(myTeam, wv.w.x, wv.w.z); }
    }
    if (G.crates) {
      const live = new Set(); for (const cr of G.crates) { live.add(cr.id); if (!crateViews.has(cr.id)) { const g = crateModel(); world.add(g); crateViews.set(cr.id, { cr, g }); } }
      for (const [id, cv] of crateViews) {
        const cr = cv.cr, g = cv.g; if (!live.has(id)) { world.remove(g); crateViews.delete(id); continue; }
        const gh = gy(cr.x, cr.z), fall = Math.max(0, cr.land - G.t), U = g.userData;
        g.position.set(cr.x, gh + fall * 7.5, cr.z); g.rotation.y = (cr.id * 1.7) % TAU + fall * .25; U.chute.visible = fall > 0; U.beam.visible = fall <= 0;
        U.beam.material.opacity = .22 + .14 * Math.sin(G.t * 4); U.beam.scale.y = 1 + .06 * Math.sin(G.t * 2.3);
        if (fall <= 0 && Math.random() < dt * 9) fx.smoke.emit(cr.x + .9, gh + .9, cr.z + .9, rnd(-.2, .2), rnd(1.6, 2.6), rnd(-.2, .2), rnd(2, 3), .5, 3, .95, .74, .22, .55, -.1, .4);
      }
    }
    for (const pv of pileViews) { const k = pv.p.amt / pv.p.max, P = pv.g.userData.parts; pv.g.visible = k > 0 && (R.spectate || G.seenAt(myTeam, pv.p.x, pv.p.z)); P.s3.visible = k > .75; P.s2.visible = k > .5; P.s1.visible = k > .25; }
    /* rally flag */
    rallyM.visible = false; if (R.sel.size === 1) { const e = G.byId.get([...R.sel][0]); if (e && e.kind === 'bld' && e.p === me && e.rally) { rallyM.visible = true; rallyM.position.set(e.rally.x, gy(e.rally.x, e.rally.z), e.rally.z); rallyM.children[1].rotation.y = Math.sin(t * 3) * .3; } }
    fx.projs(G, alpha, dt, vis); fx.update(dt, camera);
    if (composer && quality === 'high') composer.render(dt); else renderer.render(scene, camera);
  };

  /* 2D overlay: health bars, ranks, floating text */
  R.overlay = (c, dt) => {
    c.clearRect(0, 0, R.w, R.h); if (!G) return;
    for (const v of views.values()) {
      if (v.sx < -1e3) continue; const e = v.e, sel = R.sel.has(e.id), hov = R.hover === e.id, k = e.hp / e.maxHp;
      const w = clamp(v.sr * 1.7, 22, 110), x = v.sx - w / 2, y = v.sy - Math.max(14, v.sr * (v.bld ? .9 : 1.25)) - 8;
      if (sel || hov || (k < 1 && !e.def.neutral)) {
        c.fillStyle = 'rgba(0,0,0,.65)'; c.fillRect(x - 1, y - 1, w + 2, 6); c.fillStyle = k > .6 ? '#4ade80' : k > .3 ? '#facc15' : '#f05545'; c.fillRect(x, y, w * Math.max(0, k), 4);
        if (v.bld && !e.done) { c.fillStyle = 'rgba(0,0,0,.65)'; c.fillRect(x - 1, y + 6, w + 2, 5); c.fillStyle = '#6fc3ff'; c.fillRect(x, y + 7, w * e.bp, 3); }
        if (sel && e.p === me) {
          if (v.bld && e.q.length) { const it = e.q[0]; c.fillStyle = 'rgba(0,0,0,.65)'; c.fillRect(x - 1, y + 6, w + 2, 5); c.fillStyle = '#ffd040'; c.fillRect(x, y + 7, w * (1 - it.t / it.total), 3); }
          if (e.maxAmmo) for (let i = 0; i < e.maxAmmo; i++) { c.fillStyle = i < e.ammo ? '#ffd040' : 'rgba(0,0,0,.6)'; c.fillRect(x + i * 6, y + 7, 4, 4); }
          if (e.def.cap && e.carry > 0) { c.fillStyle = '#ffe066'; c.fillRect(x, y + 7, w * e.carry / e.def.cap, 3); }
        }
      }
      if (v.gk && e.def.gar) { const g = v.gk, col = '#' + COLORS[G.players[g.p].color].hex.toString(16).padStart(6, '0'), pw = 10, gx = v.sx - (g.cap * pw) / 2, gy0 = y - 13; c.fillStyle = 'rgba(0,0,0,.72)'; c.fillRect(gx - 2, gy0 - 2, g.cap * pw + 2, 10); for (let i = 0; i < g.cap; i++) { c.fillStyle = i < g.n ? col : 'rgba(255,255,255,.16)'; c.fillRect(gx + i * pw, gy0, pw - 2, 6); } }
      if (e.fearT > G.t) { c.font = 'bold 11px system-ui'; c.textAlign = 'center'; c.fillStyle = '#ff4030'; c.strokeStyle = 'rgba(0,0,0,.85)'; c.lineWidth = 3; const t = 'PANIC ' + Math.ceil(e.fearT - G.t); c.strokeText(t, v.sx, y - 4); c.fillText(t, v.sx, y - 4); }
      if (e.def.auton && e.p === me && (e.stall || e.spT > G.t)) { c.font = 'bold 10px system-ui'; c.textAlign = 'center'; c.fillStyle = e.stall ? '#f05545' : '#ffd040'; c.strokeStyle = 'rgba(0,0,0,.85)'; c.lineWidth = 3; const t = e.stall ? 'NO LINK' : 'SPOOFED'; c.strokeText(t, v.sx, y - 4); c.fillText(t, v.sx, y - 4); }
      if (e.vet) { c.fillStyle = '#ffd040'; c.strokeStyle = 'rgba(0,0,0,.8)'; c.lineWidth = 1; for (let i = 0; i < e.vet; i++) { const cx = v.sx - (e.vet - 1) * 4 + i * 8, cy = y - 9 - 0; c.beginPath(); c.moveTo(cx - 4, cy + 3); c.lineTo(cx, cy - 2); c.lineTo(cx + 4, cy + 3); c.lineTo(cx + 4, cy + 6); c.lineTo(cx, cy + 1); c.lineTo(cx - 4, cy + 6); c.closePath(); c.fill(); c.stroke(); } }
      if (v.bld && e.capP > 0 && e.team !== G.players[e.capBy]?.team) { c.fillStyle = 'rgba(0,0,0,.65)'; c.fillRect(x - 1, y - 8, w + 2, 6); c.fillStyle = '#fff'; c.fillRect(x, y - 7, w * Math.min(1, e.capP), 4); e.capP = Math.max(0, e.capP - dt * .4); }
      if (v.bld && e.p === me && e.done && (e.off > G.t || (G.players[me].lowPower && e.def.power < 0 && F[e.def.f].usesPower)) && Math.sin(R.time * 6) > -.3) { c.font = 'bold 18px system-ui'; c.textAlign = 'center'; c.fillStyle = '#ffd040'; c.strokeStyle = '#000'; c.lineWidth = 3; c.strokeText('⚡', v.sx, v.sy); c.fillText('⚡', v.sx, v.sy); }
    }
    const zones = new Map();
    for (const id of R.sel) { const e = G.byId.get(id); if (e && e.alive && e.p === me && e.ms && e.ms.r > 0) zones.set(e.ms.doc + Math.round(e.ms.x) + ',' + Math.round(e.ms.z), e.ms); }
    for (const ms of zones.values()) {
      c.beginPath(); let on = false;
      for (let i = 0; i <= 48; i++) { const a = i / 48 * TAU, x = ms.x + Math.cos(a) * ms.r, z = ms.z + Math.sin(a) * ms.r, q = proj(x, gy(x, z) + .3, z); if (q[2] > 1) { on = false; continue; } if (on) c.lineTo(q[0], q[1]); else c.moveTo(q[0], q[1]); on = true; }
      c.setLineDash([10, 7]); c.lineDashOffset = -R.time * 14; c.strokeStyle = 'rgba(127,208,255,.85)'; c.lineWidth = 2; c.stroke(); c.setLineDash([]);
      const q = proj(ms.x, gy(ms.x, ms.z) + .5, ms.z); if (q[2] < 1) { c.font = 'bold 11px system-ui'; c.textAlign = 'center'; c.fillStyle = 'rgba(127,208,255,.95)'; c.strokeStyle = 'rgba(0,0,0,.8)'; c.lineWidth = 3; const t = (DOCS[ms.doc] ? DOCS[ms.doc].name : ms.doc).toUpperCase() + ' ZONE'; c.strokeText(t, q[0], q[1]); c.fillText(t, q[0], q[1]); }
    }
    c.font = 'bold 13px system-ui'; c.textAlign = 'center';
    for (let i = R.floats.length - 1; i >= 0; i--) { const f = R.floats[i]; f.t += dt; if (f.t > 1.4) { R.floats.splice(i, 1); continue; } const p = proj(f.x, f.y + f.t * 2.5, f.z); if (p[2] > 1) continue; c.globalAlpha = Math.min(1, (1.4 - f.t) * 2); c.strokeStyle = 'rgba(0,0,0,.8)'; c.lineWidth = 3; c.strokeText(f.text, p[0], p[1]); c.fillStyle = f.c; c.fillText(f.text, p[0], p[1]); c.globalAlpha = 1; }
  };

  /* rendered portrait used when no photo exists for a slot */
  let cr = null; const cameos = new Map();
  R.cameo = def => {
    let u = cameos.get(def.id); if (u) return u;
    if (R.lost || R.safe) return '';
    /* drawn by the main renderer into an off-screen target (a second WebGL context used to do this: two contexts sharing
       the GPU is a needless driver risk, and textures already freed from JS after their first upload broke there) */
    if (!cr) { cr = { rt: new THREE.WebGLRenderTarget(240, 180, { type: THREE.HalfFloatType, samples: 4 }), out: new THREE.WebGLRenderTarget(240, 180), pass: new OutputPass(), px: new Uint8Array(240 * 180 * 4), cv: document.createElement('canvas'), s: new THREE.Scene(), c: new THREE.PerspectiveCamera(30, 4 / 3, .5, 400) }; cr.cv.width = 240; cr.cv.height = 180; cr.s.add(new THREE.HemisphereLight(0xdfeaff, 0x55483a, 1.5)); const d = new THREE.DirectionalLight(0xfff0d8, 3); d.position.set(4, 8, 6); cr.s.add(d); const fl = new THREE.Mesh(new THREE.CircleGeometry(60, 24).rotateX(-HP), new THREE.MeshStandardMaterial({ color: 0x4a5058, roughness: 1 })); cr.s.add(fl); cr.s.background = new THREE.Color(0x2a323c); }
    const white = fowU.fowTex.value, wt = new THREE.DataTexture(new Uint8Array([255, 255, 255, 255]), 1, 1); wt.needsUpdate = true; fowU.fowTex.value = wt;
    const bld = def.kind === 'bld', fa = F[def.f] || NEUTRAL, mat = makeMat({ paint: fa.paint, pat: fa.pat, team: COLORS[G && G.players[me] ? G.players[me].color : 0].hex, tri: bld ? null : null }), g = assemble(bld ? bldModel(def) : unitModel(def), mat, false);
    g.rotation.y = bld ? -.6 : -.75; if (g.userData.parts.cargo) g.userData.parts.cargo.visible = false; cr.s.add(g);
    const box = new THREE.Box3().setFromObject(g), c = box.getCenter(new THREE.Vector3()), sz = box.getSize(new THREE.Vector3()), rad = Math.max(sz.x, sz.y * 1.3, sz.z) * .5 + .3, D = rad / Math.tan(15 * Math.PI / 180) * .82;
    if (def.fly) g.position.y += rad * .2; cr.c.position.set(c.x + D * .5, c.y + D * .42 + (def.fly ? rad * .2 : 0), c.z + D * .78); cr.c.lookAt(c.x, c.y + (def.fly ? rad * .2 : 0), c.z);
    const prev = renderer.getRenderTarget(), sh = renderer.shadowMap.autoUpdate; renderer.shadowMap.autoUpdate = false;
    renderer.setRenderTarget(cr.rt); renderer.clear(); renderer.render(cr.s, cr.c); cr.pass.render(renderer, cr.out, cr.rt);
    renderer.readRenderTargetPixels(cr.out, 0, 0, 240, 180, cr.px); renderer.setRenderTarget(prev); renderer.shadowMap.autoUpdate = sh;
    const g2 = cr.cv.getContext('2d'), im = g2.createImageData(240, 180); for (let y = 0; y < 180; y++) im.data.set(cr.px.subarray((179 - y) * 960, (180 - y) * 960), y * 960);
    g2.putImageData(im, 0, 0); u = cr.cv.toDataURL('image/jpeg', .85); cr.s.remove(g); mat.dispose(); fowU.fowTex.value = white; cameos.set(def.id, u); return u;
  };
  R.views = views;
  return R;
}
