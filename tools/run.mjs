import {chromium} from 'playwright-core';import fs from 'fs';import path from 'path';
const [,, myF='coalition', enF='meridian', secs='600']=process.argv;
const b=await chromium.launch({executablePath:'/usr/bin/google-chrome',args:['--no-sandbox','--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader','--ignore-gpu-blocklist']});
const pg=await b.newPage({viewport:{width:1280,height:760}});
const errs=[];pg.on('console',m=>{if(m.type()==='error'||m.type()==='warning')errs.push(m.text().slice(0,300))});pg.on('pageerror',e=>errs.push('PAGEERR '+e.message+'\n'+(e.stack||'').slice(0,400)));
await pg.route('**/*',r=>{const u=new URL(r.request().url());
 if(u.host==='cdn.jsdelivr.net'){const f=path.join('node_modules/three',u.pathname.replace('/npm/three@0.160.0/',''));return r.fulfill({body:fs.readFileSync(f),contentType:'text/javascript'})}
 if(u.host==='game.test')return r.fulfill({body:fs.readFileSync(new URL('../index.html',import.meta.url).pathname),contentType:'text/html'});r.abort()});
await pg.goto('http://game.test/');await pg.waitForTimeout(1500);
await pg.screenshot({path:'menu.jpg',type:'jpeg',quality:70});
await pg.evaluate(([a,c])=>{window.__noLoop=true;window.__start(a,c,'medium',true);window.__render()},[myF,enF]);
await pg.screenshot({path:'s0.jpg',type:'jpeg',quality:70});
const total=+secs;let shot=1;
for(let t=0;t<total;t+=30){
 const r=await pg.evaluate(()=>{const t0=performance.now();for(let i=0;i<600&&!__G.over;i++)__step(.05);const G=__G;
  const s=G.players.map(p=>{const m=G.ents.filter(e=>e.owner===p.i);return `$${p.money|0} pw${p.pw} b${m.filter(e=>e.isB).length} army${m.filter(e=>!e.isB&&e.def.w).length} haul${m.filter(e=>e.def.role==='hauler').length}`});
  return {t:G.time|0,s,over:G.over,win:G.winner,ms:(performance.now()-t0)|0,nan:G.ents.filter(e=>!isFinite(e.x+e.z+e.hp)).length}});
 console.log(JSON.stringify(r));
 if(r.over)break;
 if([150,300,450].includes(t)){await pg.evaluate(()=>{const G=__G;const a=G.ents.filter(e=>!e.isB&&e.def.w);let c=a[0]||G.ents[0],best=0;for(const e of a){let n=0;for(const o of G.ents)if(o.owner!==e.owner&&Math.hypot(o.x-e.x,o.z-e.z)<25)n++;if(n>best){best=n;c=e}}__cam.x=c.x;__cam.z=c.z;__cam.dist=60;for(let i=0;i<3;i++)__step(.03);__render()});await pg.screenshot({path:`s${shot++}.jpg`,type:'jpeg',quality:72})}
}
await pg.evaluate(()=>{__cam.x=92;__cam.z=92;__cam.dist=85;__render()});await pg.screenshot({path:'base.jpg',type:'jpeg',quality:72});
console.log('ERRORS',errs.length,[...new Set(errs)].slice(0,12).join('\n'));await b.close();
