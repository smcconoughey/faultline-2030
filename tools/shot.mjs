import {chromium} from 'playwright-core';import fs from 'fs';import path from 'path';
const b=await chromium.launch({executablePath:'/usr/bin/google-chrome',args:['--no-sandbox','--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader','--ignore-gpu-blocklist']});
const pg=await b.newPage({viewport:{width:1280,height:760}});
await pg.route('**/*',r=>{const u=new URL(r.request().url());if(u.host==='cdn.jsdelivr.net')return r.fulfill({body:fs.readFileSync(path.join('node_modules/three',u.pathname.replace('/npm/three@0.160.0/',''))),contentType:'text/javascript'});if(u.host==='game.test')return r.fulfill({body:fs.readFileSync(new URL('../index.html',import.meta.url).pathname),contentType:'text/html'});r.abort()});
await pg.goto('http://game.test/');await pg.waitForTimeout(1200);
await pg.evaluate(()=>{window.__noLoop=true;__start('coalition','meridian','medium');const G=__G;G.players[0].money=9000;for(const r of['barracks','factory','tech']){const d=Object.values(G.ents).find(()=>0)}; for(let i=0;i<3;i++)__step(.05);G.sel.add(G.ents.find(e=>e.owner===0&&e.def.role==='builder'));__render()});
await pg.hover('#btns button:nth-child(6)');await pg.waitForTimeout(300);
await pg.screenshot({path:'photo_ui.jpg',type:'jpeg',quality:75,clip:{x:0,y:330,width:1280,height:430}});await b.close();
