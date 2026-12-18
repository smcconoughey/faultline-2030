import json,urllib.error,urllib.request,urllib.parse,re,os,sys,time
UA={'User-Agent':'photo-fetch-script/1.0'}
os.makedirs('raw',exist_ok=True)
S={
'c_dozer':['M9 Armored Combat Earthmover','D7 bulldozer Army engineers'],
'c_chinook':['CH-47 Chinook sling load','CH-47F Chinook flight'],
'c_ranger':['75th Ranger Regiment soldiers','Army Rangers patrol rifle'],
'c_javelin':['FGM-148 Javelin launch','Javelin missile fired soldier'],
'c_humvee':['HMMWV M2 machine gun gunner','Humvee convoy desert'],
'c_avenger':['AN/TWQ-1 Avenger','Avenger air defense system Stinger'],
'c_bradley':['M2 Bradley firing','M2A3 Bradley fighting vehicle'],
'c_abrams':['M1A2 Abrams firing','M1 Abrams tank desert'],
'c_paladin':['M109A6 Paladin firing','M109 Paladin howitzer'],
'c_himars':['M142 HIMARS launch','HIMARS fires rocket'],
'c_apache':['AH-64 Apache flight','AH-64D Apache Longbow'],
'c_raptor':['F-22 Raptor flight','F-22 Raptor banking'],
'c_reaper':['MQ-9 Reaper flight','MQ-9 Reaper Hellfire'],
'm_dozer':['IMR-2 combat engineering vehicle','BAT-2 engineering vehicle','military bulldozer armored D9'],
'm_truck':['Ural-4320 truck','Ural-4320 military'],
'm_conscript':['Russian soldiers exercise rifles','Russian motor rifle troops','Russian paratroopers'],
'm_kornet':['9M133 Kornet','Kornet anti-tank missile launcher'],
'm_btr':['BTR-80 armored personnel carrier','BTR-82A'],
'm_tunguska':['2K22 Tunguska','Tunguska anti-aircraft'],
'm_t90':['T-90 tank','T-90A main battle tank'],
'm_msta':['2S19 Msta','Msta-S self-propelled howitzer'],
'm_armata':['T-14 Armata','Armata tank parade'],
'm_smerch':['BM-30 Smerch','Smerch multiple rocket launcher'],
'm_hind':['Mi-24 Hind flight','Mi-24 helicopter gunship'],
'm_flanker':['Su-27 Flanker flight','Su-30 fighter flight','Sukhoi Su-27'],
'a_worker':['laborers digging shovels Afghanistan','workers build wall mud brick'],
'a_pickup':['Toyota Hilux pickup desert','pickup truck cargo desert road'],
'a_militia':['militia fighters AK-47','Afghan Local Police AK-47','fighters rifles pickup'],
'a_rpg':['RPG-7 fire','RPG-7 rocket propelled grenade launcher soldier'],
'a_technical':['technical pickup machine gun','pickup truck mounted DShK'],
'a_flak':['ZU-23-2 truck','ZU-23-2 anti-aircraft gun'],
'a_t55':['T-55 tank','T-54 tank desert'],
'a_grad':['BM-21 Grad firing','BM-21 Grad launcher'],
'a_scud':['Scud missile launcher','MAZ-543 Scud','R-17 Elbrus'],
'a_fpv':['FPV drone munition','first-person view drone soldier'],
'a_shahed':['Shahed 136','Shahed-136 drone','Geran-2 drone'],
'b_hq':['tactical operations center command post','command post antennas forward operating base','military headquarters building'],
'b_power':['military generators power plant deployed','power plant cooling towers','tactical generator Army'],
'b_depot':['supply pallets cargo yard military','shipping containers forward operating base supply'],
'b_barracks':['barracks forward operating base','military barracks building exterior'],
'b_factory':['tank maintenance facility depot','Anniston Army Depot tank','vehicle maintenance bay Abrams'],
'b_airfield':['hardened aircraft shelter','air base flight line fighters','airfield control tower military'],
'b_tech':['radome radar station','satellite dish ground station Air Force'],
'b_turret':['Phalanx C-RAM firing','Centurion C-RAM','bunker pillbox gun'],
'b_aa':['MIM-104 Patriot launcher','Patriot missile launch','S-400 launcher'],
'b_derrick':['oil pumpjack desert','oil derrick'],
'p_recon':['reconnaissance satellite orbit','KH-9 Hexagon satellite'],
'p_strike':['F-22 Raptor JDAM release','F-22 dropping bomb','F-22 Raptor formation'],
'p_carpet':['B-52 dropping bombs','B-52 Stratofortress bombs release'],
'p_airdrop':['C-17 airdrop heavy equipment','C-17 Globemaster airdrop'],
'p_dronestrike':['MQ-9 Reaper armed','Hellfire missile launch'],
'p_repair':['mechanics repair tank engine field','soldiers replace tank track'],
'p_barrage':['artillery night fire','howitzer night firing'],
'p_firestorm':['TOS-1 Buratino','thermobaric explosion','fuel air explosive test'],
'p_reserve':['tank column convoy','T-72 tanks column'],
'p_gunships':['Mi-24 helicopters formation','Mi-24 Hind pair'],
'p_ambush':['tunnel entrance soldiers','cave entrance Afghanistan soldiers'],
'p_blackout':['cyber operations center','power lines transmission towers night'],
'p_swarm':['drone swarm','small unmanned aircraft swarm launch'],
'p_scudstrike':['Scud missile launch','ballistic missile launch night'],
'p_convoy':['technicals convoy pickup trucks fighters','pickup trucks convoy desert armed'],
'c_ranger2':['US Army infantry soldier M4 carbine patrol','soldiers M4 rifle live fire exercise','infantry squad patrol Afghanistan'],
'c_dozer2':['D7 bulldozer Army','Caterpillar D9 armored bulldozer','Army bulldozer engineers construction'],
'm_truck2':['Ural-4320','KamAZ military truck','Ural truck army'],
'a_pickup2':['Toyota Land Cruiser pickup','Toyota Hilux','pickup truck loaded cargo'],
'a_worker2':['Afghan workers construction','laborers shovel road construction','bricklayer wall Afghanistan'],
'b_depot2':['shipping containers stacked yard','military supply depot pallets forklift','container yard port stacks'],
'b_barracks2':['Army barracks building','military camp tents rows','forward operating base tents aerial'],
'p_reserve2':['T-72 tanks column exercise','tank column road march','armored column tanks exercise field'],
'p_convoy2':['technical vehicles convoy','pickup trucks convoy fighters','armed pickup trucks column'],
'a_shahed2':['Shahed-136','HESA Shahed 136','Geran-2','loitering munition delta wing'],
'a_pickup3':['Afghan National Police pickup truck','Toyota pickup Afghanistan road','pickup truck supplies Iraq','Ford Ranger Afghan police'],
'a_worker3':['Afghan laborers work road','local workers build school Afghanistan','Iraqi workers construction site','workers pour concrete Afghanistan'],
'b_depot3':['supply yard containers Bagram','containers Camp Leatherneck','container yard Army logistics','pallets supplies warehouse Army depot'],
'b_barracks3':['barracks Fort Bragg','tents Camp Bastion','barracks building soldiers Army post','tent city air base'],
'p_reserve3':['T-72 tanks exercise','tanks column training Russian Army','T-80 tanks road'],
'a_shahed3':['Shahed 136 display','Iranian UAV display Defense Intelligence Agency','Shahed-131','one-way attack drone display'],
'p_convoy3':['technical pickup machine gun fighters','pickup trucks fighters Libya','Toyota technical DShK','pickup trucks rebels column'],
'a_shahed4':['cat:Shahed 136','cat:HESA Shahed 136','cat:Geran-2','cat:Shahed 131'],
'p_convoy4':['cat:Technicals','cat:Technicals (vehicles)','cat:Technicals in Libya','cat:Technicals in Syria','cat:Technicals in Somalia'],
'p_reserve4':['cat:T-72B3','cat:T-90A','cat:T-72 tanks in Russian service','cat:T-90 tanks in Russian service','cat:T-72 in Russian service'],
'b_depot4':['cat:Shipping containers','cat:Intermodal containers','cat:Container terminals','cat:Military logistics of the United States'],
'b_barracks4':['cat:Military tents','cat:Barracks in the United States','cat:Tents of the United States Army','cat:Quonset huts','cat:Camp Bastion'],
'c_engineer':['combat engineers mine detector','Army engineers breach obstacle','sappers route clearance mine detector'],
'c_guardian':['DE M-SHORAD Stryker','Directed Energy Maneuver Short-Range Air Defense','M-SHORAD Stryker'],
'c_jammer':['Tactical Electronic Warfare System Stryker','Terrestrial Layer System Stryker','electronic warfare Stryker antenna mast'],
'c_valor':['Bell V-280 Valor flight','V-280 Valor'],
'c_gunship':['AC-130J Ghostrider flight','AC-130 gunship firing','AC-130J Ghostrider'],
'c_cargo':['C-17 Globemaster III airdrop','C-17 container delivery system airdrop','C-17 Globemaster III flight'],
'm_hacker':['cyber operators computers exercise','cyber protection team soldiers computers','cyber warfare operators keyboard'],
'm_command':['ZBD-04 infantry fighting vehicle','ZBD-04A','cat:ZBD-04'],
'm_brem':['BREM-1 armoured recovery vehicle','BREM-1','cat:BREM-1'],
'm_tos':['TOS-1A Solntsepyok','TOS-1A firing','cat:TOS-1A'],
'm_wingloong':['Wing Loong II','Wing Loong II UAV','cat:CAIG Wing Loong II'],
'm_j20':['Chengdu J-20 flight','Chengdu J-20','cat:Chengdu J-20'],
'm_flanker_j16':['Shenyang J-16','J-16 fighter flight','cat:Shenyang J-16','Shenyang J-11 flight'],
'a_mortar':['82 mm mortar crew fire','mortar team fighters firing','Afghan National Army 82mm mortar'],
'a_saboteur':['satchel charge','demolition charge C4 blocks','masked fighter silhouette'],
'a_quad':['cat:Polaris MRZR', 'cat:All-terrain vehicles of the United States Army', 'cat:Military all-terrain vehicles', 'military all-terrain vehicle quad bike', 'soldiers ATV quad patrol', 'special forces quad bike'],
'a_breacher':['cat:Improvised armoured fighting vehicles', 'cat:Improvised fighting vehicles', 'improvised armoured truck', 'improvised armored vehicle truck steel plates'],
'a_van':['cat:Electronic warfare vehicles', 'cat:Signals intelligence vehicles', 'electronic jamming van', 'van roof antennas', 'radio monitoring van antennas'],
'b_dropzone':['cat:Container Delivery System', 'cat:Airdrops by the United States Air Force', 'container delivery system bundles drop zone', 'airdrop bundles parachutes land drop zone', 'CDS bundles parachutes'],
'b_relay':['cat:Satellite Transportable Terminal', 'cat:Military satellite communications', 'tactical satellite dish soldiers', 'military communications tower antenna', 'Satellite Transportable Terminal'],
'b_fb_cram':['cat:Centurion C-RAM', 'cat:Counter Rocket, Artillery, and Mortar', 'Centurion C-RAM', 'C-RAM land-based Phalanx'],
'b_fb_tow':['cat:BGM-71 TOW launches', 'cat:BGM-71 TOW', 'TOW missile launcher tripod position', 'BGM-71 TOW tripod fire', 'TOW missile fired tripod'],
'b_fb_radar':['cat:AN/TPQ-53', 'cat:AN/TPQ-36 Firefinder radar', 'cat:AN/TPQ-37 Firefinder radar', 'AN/TPQ-53 radar', 'AN/TPQ-36 Firefinder radar'],
'b_heavy':['cat:Uralvagonzavod', 'cat:Lima Army Tank Plant', 'cat:Joint Systems Manufacturing Center', 'tank factory assembly hall', 'Lima Army Tank Plant', 'Uralvagonzavod assembly'],
'b_cyber':['cat:Data centers', 'cat:Server rooms', 'data center server hall', 'server room racks aisle', 'operations center screens wall'],
'b_pillbox':['cat:Pillboxes', 'cat:Pillboxes in Russia', 'concrete pillbox', 'pillbox bunker'],
'b_tunnel':['cat:Cu Chi tunnels', 'cat:Smuggling tunnels', 'tunnel entrance military', 'Cu Chi tunnel entrance', 'smuggling tunnel entrance'],
'b_market':['cat:Ammunition crates', 'cat:Ammunition boxes', 'ammunition crates stacked', 'weapons market stall rifles', 'bazaar stalls Afghanistan'],
'c_cca':['cat:Kratos XQ-58 Valkyrie', 'cat:General Atomics YFQ-42', 'cat:Anduril YFQ-44 Fury', 'XQ-58A Valkyrie flight', 'XQ-58A Valkyrie', 'YFQ-42A'],
'c_fury':['cat:Anduril YFQ-44', 'cat:Anduril YFQ-44A', 'cat:Anduril Fury', 'cat:YFQ-44', 'cat:Collaborative Combat Aircraft', 'cat:General Atomics YFQ-42A'],
'p_mop':['cat:Northrop Grumman B-21 Raider', 'cat:B-21 Raider', 'cat:Northrop Grumman B-21'],
'p_hgv':['cat:DF-17', 'cat:Dongfeng-17', 'cat:DF-ZF', 'cat:DF-17 (missile)'],
'c_altius':['cat:Anduril Altius', 'cat:Altius-600', 'cat:Air Launched Effects', 'Altius-600', 'Altius 600 launch unmanned', 'Altius-700', 'air-launched effects drone launch'],
'm_wolf':['cat:Ghost Robotics Vision 60', 'cat:Quadruped robots', 'Vision 60 quadruped unmanned ground vehicle', 'robot dog Tyndall Air Force Base', 'quadruped robot security patrol', 'semi-autonomous robot dog'],
'm_hive':['cat:Gremlins (UAV)', 'cat:LOCUST (UAV)', 'cat:Drone swarms', 'drone swarm launch', 'unmanned aircraft launch tube swarm', 'Gremlins drone recovery', 'LOCUST drone swarm launch'],
'm_micro':['cat:Black Hornet Nano', 'cat:PD-100 Black Hornet', 'Black Hornet nano unmanned aircraft', 'PD-100 Black Hornet', 'Black Hornet personal reconnaissance system', 'nano drone soldier'],
'b_wolfbay':['cat:Robotics laboratories', 'cat:Robot laboratories', 'robotics laboratory engineers robot', 'Army robotics workshop', 'unmanned ground vehicle workshop', 'robot assembly laboratory'],
'b_decoy':['cat:Inflatable decoys', 'cat:Military decoys', 'inflatable decoy tank', 'inflatable tank decoy', 'decoy vehicle exercise'],
'p_tomahawk':['cat:Tomahawk launches', 'cat:BGM-109 Tomahawk launches', 'cat:Launches of BGM-109 Tomahawk', 'Tomahawk land attack missile launch destroyer', 'BGM-109 Tomahawk launch'],
'p_ewjam':['cat:Boeing EA-18G Growler in flight', 'cat:Boeing EA-18G Growler', 'EA-18G Growler flight', 'EA-18G Growler jamming pod'],
'p_airlift':['cat:Lockheed C-130 Hercules unloading', 'cat:Cargo pallets', 'cat:Military air cargo', 'C-130 Hercules landing dirt airstrip', 'C-17 offload pallets cargo', 'C-130J cargo pallets unload'],
'p_dongfeng':['cat:DF-21', 'cat:DF-26', 'cat:DF-17', 'DF-21 missile parade', 'Dongfeng missile parade Beijing', 'DF-26 missile'],
'p_levy':['cat:Conscription in Russia', 'cat:Military recruits', 'cat:Basic training', 'conscripts training rifles Russia', 'recruits marching training ground', 'new recruits training rifles'],
'p_heist':['cat:Cyber warfare', 'cat:Cybersecurity exercises', 'cyber operations center screens analysts', 'computer code screen hacking', 'cyber exercise operators screens'],
'p_mortars':['cat:M120 mortar', 'cat:M252 mortar', 'cat:Mortar fire', '120mm mortar fire', '81mm mortar firing night', 'mortar round leaves tube'],
'p_scraprun':['cat:Scrapyards', 'cat:Scrap metal', 'scrap metal yard', 'scrap metal truck loaded', 'metal scrapyard pile'],
'p_decoys':['cat:Inflatable decoys', 'cat:Inflatable tanks', 'inflatable decoy tank', 'inflatable rubber tank decoy'],
'c_valor2':['cat:Bell V-280 Valor', 'Bell V-280 tiltrotor flight', 'V-280 Valor tiltrotor'],
'm_wingloong2':['cat:CAIG Wing Loong', 'cat:CAIG Wing Loong II', 'Wing Loong UAV airshow', 'Wing Loong I drone'],
'b_ied':['cat:Counter-IED training', 'cat:Improvised explosive devices', 'improvised explosive device training aid', 'counter-IED training roadside', 'IED training lane simulated'],
'c_f35':['cat:Lockheed Martin F-35A Lightning II in flight', 'cat:Lockheed Martin F-35 Lightning II in flight', 'F-35A Lightning II flight', 'F-35A Lightning II banking'],
'r_t90m':['cat:T-90M'],
'r_t72':['T-72B3 firing'],
'r_su34':['cat:Sukhoi Su-34 in flight'],
'r_ka52':['file'],
'r_su57':['file'],
'r_pantsir':['file'],
'r_tos':['file'],
'r_msta':['file'],
'r_t14':['file'],
'r_bmp3':['file'],
'r_btr':['file'],
'r_kamaz':['file'],
'b_challenger':['Challenger 2 tank firing exercise'],
'b_warrior':['cat:FV510 Warrior'],
'b_man':['cat:MAN trucks in British service'],
'b_jackal':['cat:MWMIK Jackal'],
'b_stormer':['file'],
'b_wildcat':['file'],
'b_apache':['file'],
'b_mlrs':['file'],
'b_type45':['file'],
'b_type26':['file'],
'b_f35b':['file'],
'b_astute':['file'],
'k_pokpung':['cat:Pokpung-ho'],
'k_koksan':['cat:Military parades in North Korea'],
'k_rifle':['file'],
'k_hwasong':['file'],
'k_saetbyol':['file'],
'k_an2':['file'],
'k_mig29':['file'],
'k_rpg':['file'],
'k_mortar':['file'],
'k_sniper':['file'],
}
def api(q):
    g={'generator':'categorymembers','gcmtitle':'Category:'+q[4:],'gcmtype':'file','gcmlimit':60} if q.startswith('cat:') else {'generator':'search','gsrnamespace':6,'gsrlimit':30,'gsrsearch':q+' filetype:bitmap'}
    u='https://commons.wikimedia.org/w/api.php?'+urllib.parse.urlencode({'action':'query','format':'json',**g,'prop':'imageinfo','iiprop':'size|extmetadata|mime|url','iiurlwidth':480,'iiextmetadatafilter':'LicenseShortName|License|Artist|Credit'})
    for a in range(14):
        try:
            j=json.load(urllib.request.urlopen(urllib.request.Request(u,headers=UA),timeout=30))
            if 'error' not in j:return j
            print('APIERR',j['error'].get('code'),flush=True);time.sleep(30+10*a)
        except urllib.error.HTTPError as e:
            if e.code!=429:raise
            time.sleep(int(e.headers.get('retry-after') or 20)+8+4*a)
    raise Exception('429')
strip=lambda s:re.sub(r'\s+',' ',re.sub(r'<[^>]+>','',s or '')).strip()
meta={}
M0=json.load(open('meta.json')) if os.path.exists('meta.json') else {}
only=sys.argv[1:] 
for slot,qs in S.items():
    if only and slot not in only: continue
    if len([f for f in M0 if f.startswith(slot+'_')])>=2: continue
    got=[];seen=set()
    for q in [q for q in qs if q.startswith('cat:')] if os.environ.get('CATONLY') else qs:
        try:j=api(q)
        except Exception as e:print('ERR',slot,e);continue
        for p in sorted(j.get('query',{}).get('pages',{}).values(),key=lambda p:p.get('index',0)):
            i=p.get('imageinfo',[{}])[0];em=i.get('extmetadata',{})
            lic=em.get('LicenseShortName',{}).get('value','')
            if not re.search(r'public domain|^PD|CC0|^CC BY [0-9.]+$',lic,re.I):continue
            pd=bool(re.search(r'public domain|^PD|CC0',lic,re.I))
            if i.get('mime')!='image/jpeg' or i.get('width',0)<900 or i['width']<i['height']:continue
            if p['title'] in seen:continue
            seen.add(p['title']);got.append((p['title'],lic,em.get('License',{}).get('value',''),strip(em.get('Credit',{}).get('value') or em.get('Artist',{}).get('value'))[:90],i['thumburl'],i['descriptionurl']))
            if len(got)>=3:break
        if len(got)>=3:break
        time.sleep(10)
    for n,g in enumerate(got):
        fn=f'{slot}_{n}.jpg'
        try:
            d=urllib.request.urlopen(urllib.request.Request(g[4],headers=UA),timeout=30).read();open('raw/'+fn,'wb').write(d)
            meta[fn]={'title':g[0],'lic':g[1],'tag':g[2],'credit':g[3],'page':g[5]}
        except Exception as e:print('DLERR',fn,e)
        time.sleep(1)
    print(slot,len(got),flush=True)
    M0.update(meta);json.dump(M0,open('meta.json','w'),indent=0)
