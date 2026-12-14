import {chromium} from 'playwright-core';import fs from 'fs';import path from 'path';
const b=await chromium.launch({executablePath:'/usr/bin/google-chrome',args:['--no-sandbox','--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader','--ignore-gpu-blocklist']});
const pg=await b.newPage({viewport:{width:1280,height:760}});const errs=[];pg.on('console',m=>{if(m.type()==='error')errs.push(m.text().slice(0,300))});pg.on('pageerror',e=>errs.push('PAGEERR '+e.message+(e.stack||'').slice(0,300)));
await pg.route('**/*',r=>{const u=new URL(r.request().url());if(u.host==='cdn.jsdelivr.net')return r.fulfill({body:fs.readFileSync(path.join('node_modules/three',u.pathname.replace('/npm/three@0.160.0/',''))),contentType:'text/javascript'});if(u.host==='game.test')return r.fulfill({body:fs.readFileSync(new URL('../index.html',import.meta.url).pathname),contentType:'text/html'});r.abort()});
await pg.goto('http://game.test/');await pg.waitForTimeout(1200);
await pg.click('[data-f=ashfall]');await pg.click('[data-e=coalition]');await pg.click('#go');await pg.waitForTimeout(2500);
// drag-select around base
await pg.mouse.move(400,150);await pg.mouse.down();await pg.mouse.move(1000,650,{steps:5});await pg.mouse.up();await pg.waitForTimeout(600);
console.log('sel',await pg.evaluate(()=>[...__G.sel].map(e=>e.def.name)));
const btn=await pg.$('#btns button[data-act="build:ashfall_depot"]');console.log('btn',!!btn);
await btn.dispatchEvent('pointerdown');await pg.mouse.move(820,300);await pg.waitForTimeout(500);await pg.screenshot({path:'ui1.jpg',type:'jpeg',quality:72});
await pg.mouse.click(820,300);await pg.waitForTimeout(500);
console.log('blds',await pg.evaluate(()=>__G.ents.filter(e=>e.isB&&e.owner===0).map(e=>e.def.name+':'+e.built)),'money',await pg.evaluate(()=>__G.players[0].money));
// right-click move, select HQ, train
await pg.mouse.click(640,370);await pg.waitForTimeout(400);console.log('sel2',await pg.evaluate(()=>[...__G.sel].map(e=>e.def.name)));
const tb=await pg.$('#btns button[data-act="train:a_hauler"]');if(tb)await tb.dispatchEvent('pointerdown');
await pg.evaluate(()=>{for(let i=0;i<500;i++)__step(.05)});await pg.waitForTimeout(800);
console.log('state',await pg.evaluate(()=>({t:__G.time|0,m:__G.players[0].money|0,blds:__G.ents.filter(e=>e.isB&&e.owner===0).map(e=>e.def.name+':'+e.built),units:__G.ents.filter(e=>!e.isB&&e.owner===0).map(e=>e.def.name)})));
await pg.screenshot({path:'ui2.jpg',type:'jpeg',quality:72});
// power targeting
await pg.evaluate(()=>{__G.players[0].cd.ambush=0});await pg.waitForTimeout(1500);await pg.dispatchEvent('#pw button[data-act="power:ambush"]','pointerdown');console.log('tg',await pg.evaluate(()=>__G.targeting));await pg.mouse.click(500,300);await pg.waitForTimeout(500);
console.log('dbg',await pg.evaluate(()=>({tg:__G.targeting,cd:__G.players[0].cd,msg:document.querySelector('#msg').textContent})));console.log('units after ambush',await pg.evaluate(()=>__G.ents.filter(e=>!e.isB&&e.owner===0).length));
console.log('ERRORS',errs.length,[...new Set(errs)].slice(0,8).join('\n'));await b.close();
