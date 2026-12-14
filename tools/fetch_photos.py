import json,urllib.error,urllib.request,urllib.parse,re,os,sys,time
UA={'User-Agent':'FaultlinePrototype/0.2 (personal hobby project; contact via Wikimedia user talk)'}
S={
'c_builder':['armored bulldozer Army engineer D7','M9 Armored Combat Earthmover'],
'c_hauler':['cargo drone resupply Marine TRV-150','unmanned aerial resupply quadcopter Army'],
'c_rifle':['infantry squad patrol silhouette sunset Army','soldiers patrol dusk silhouette'],
'c_at':['FGM-148 Javelin launch','Javelin missile fired live fire'],
'c_scout':['Robotic Combat Vehicle Army','unmanned ground vehicle Ripsaw','Squad Multipurpose Equipment Transport robot'],
'c_tank':['M1A2 Abrams firing','M1 Abrams main gun fire'],
'c_arty':['HIMARS fires rocket','M142 HIMARS launch'],
'c_drone':['XQ-58A Valkyrie','collaborative combat aircraft YFQ-42','MQ-9 Reaper flight'],
'm_builder':['D9 bulldozer military','bulldozer Army engineers berm'],
'm_hauler':['HEMTT cargo truck convoy','military cargo truck convoy desert'],
'm_rifle':['soldiers formation march rifles parade','infantry platoon advance field exercise'],
'm_at':['TOW missile launch','Carl Gustaf recoilless rifle fire'],
'm_ifv':['M2 Bradley firing','BMP-2 infantry fighting vehicle'],
'm_tank':['T-72 tank exercise','T-72 main battle tank'],
'm_heavy':['M1A2 SEPv3 Abrams','T-90 tank'],
'm_arty':['M109 Paladin firing','M109A6 howitzer fire'],
'a_builder':['shovels sandbags filling','pickaxe shovel tools digging trench'],
'a_hauler':['Toyota Hilux pickup desert','pickup truck cargo desert road'],
'a_rifle':['AK-47 rifles captured weapons cache','AKM rifle display'],
'a_at':['RPG-7 launcher display','RPG-7 rocket propelled grenade launcher'],
'a_tech':['technical pickup machine gun','pickup truck mounted heavy machine gun DShK'],
'a_tank':['T-55 tank','T-54 tank desert'],
'a_rocket':['BM-21 Grad firing','Type 63 multiple rocket launcher'],
'a_fpv':['FPV drone','first-person view drone munition soldier'],
'b_hq':['tactical operations center Army command post','command post tent antennas'],
'b_power':['military generators power plant deployed','solar panels military base','tactical generator Army'],
'b_depot':['supply pallets cargo yard military','shipping containers forward operating base supply'],
'b_barracks':['barracks tents forward operating base','military barracks building exterior'],
'b_factory':['motor pool maintenance bay tank','vehicle maintenance facility Army depot'],
'b_tech':['radome radar station','satellite dish ground station Air Force'],
'b_turret':['Phalanx C-RAM firing','Centurion C-RAM'],
'b_turret_c':['autonomous surveillance tower CBP','sentry tower surveillance border'],
'p_recon':['reconnaissance satellite','KH-9 Hexagon satellite','satellite in orbit Earth NASA'],
'p_strike':['F-47 rendering','B-21 Raider','F-22 Raptor flight'],
'p_orbital':['Falcon 9 launch NASA','rocket booster landing','Starship launch NASA'],
'p_repair':['mechanics repair tank engine field','soldiers replace tank track'],
'p_barrage':['artillery night fire','howitzer night firing'],
'p_reserve':['tank column convoy','tanks line formation exercise'],
'p_ambush':['tunnel entrance soldiers','cave entrance Afghanistan soldiers'],
'p_blackout':['cyber operations center','power lines transmission towers night'],
'p_swarm':['drone swarm','small unmanned aircraft swarm launch'],
}
def api(q):
    u='https://commons.wikimedia.org/w/api.php?'+urllib.parse.urlencode({'action':'query','format':'json','generator':'search','gsrnamespace':6,'gsrlimit':30,'gsrsearch':q+' filetype:bitmap','prop':'imageinfo','iiprop':'size|extmetadata|mime|url','iiurlwidth':480,'iiextmetadatafilter':'LicenseShortName|License|Artist|Credit'})
    for a in range(4):
        try:return json.load(urllib.request.urlopen(urllib.request.Request(u,headers=UA),timeout=30))
        except urllib.error.HTTPError as e:
            if e.code!=429:raise
            time.sleep(25*(a+1))
    raise Exception('429')
strip=lambda s:re.sub(r'\s+',' ',re.sub(r'<[^>]+>','',s or '')).strip()
meta={}
M0=json.load(open('meta.json')) if os.path.exists('meta.json') else {}
only=sys.argv[1:] 
for slot,qs in S.items():
    if len([f for f in M0 if f.startswith(slot+'_')])>=2: continue
    got=[];seen=set()
    for q in qs:
        try:j=api(q)
        except Exception as e:print('ERR',slot,e);continue
        for p in sorted(j.get('query',{}).get('pages',{}).values(),key=lambda p:p['index']):
            i=p.get('imageinfo',[{}])[0];em=i.get('extmetadata',{})
            lic=em.get('LicenseShortName',{}).get('value','')
            if not re.search(r'public domain|^PD|CC0',lic,re.I):continue
            if i.get('mime')!='image/jpeg' or i.get('width',0)<900 or i['width']<i['height']:continue
            if p['title'] in seen:continue
            seen.add(p['title']);got.append((p['title'],lic,em.get('License',{}).get('value',''),strip(em.get('Credit',{}).get('value') or em.get('Artist',{}).get('value'))[:90],i['thumburl'],i['descriptionurl']))
            if len(got)>=4:break
        if len(got)>=4:break
        time.sleep(3)
    for n,g in enumerate(got):
        fn=f'{slot}_{n}.jpg'
        try:
            d=urllib.request.urlopen(urllib.request.Request(g[4],headers=UA),timeout=30).read();open('raw/'+fn,'wb').write(d)
            meta[fn]={'title':g[0],'lic':g[1],'tag':g[2],'credit':g[3],'page':g[5]}
        except Exception as e:print('DLERR',fn,e)
        time.sleep(1)
    print(slot,len(got),flush=True)
    M0.update(meta);json.dump(M0,open('meta.json','w'),indent=0)
