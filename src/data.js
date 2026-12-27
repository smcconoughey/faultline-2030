export const CS = 2;

export const ARMOR = ['inf', 'light', 'heavy', 'air', 'bld'];
export const DMG = {
  bullet: { inf: 1, light: .35, heavy: .1, air: .55, bld: .08 },
  autocannon: { inf: .8, light: 1, heavy: .35, air: .9, bld: .3 },
  cannon: { inf: .35, light: 1, heavy: 1, air: 0, bld: .5 },
  missile: { inf: .25, light: 1.1, heavy: 1.2, air: .9, bld: .6 },
  sam: { inf: 0, light: 0, heavy: 0, air: 1.3, bld: 0 },
  arty: { inf: 1, light: .8, heavy: .6, air: 0, bld: 1.4 },
  rocket: { inf: 1, light: .9, heavy: .7, air: 0, bld: 1.2 },
  bomb: { inf: 1, light: 1, heavy: 1, air: 0, bld: 1.6 },
  kamikaze: { inf: 1, light: 1, heavy: 1, air: 1, bld: 1 },
  laser: { inf: .5, light: .45, heavy: .12, air: 1.5, bld: .05 },
  thermo: { inf: 1.5, light: 1, heavy: .55, air: 0, bld: 1.5 },
  emp: { inf: 0, light: 1, heavy: 1, air: 0, bld: 1 },
  charge: { inf: 0, light: 0, heavy: 0, air: 0, bld: 1 },
};

export const COLORS = [
  { name: 'Blue', hex: 0x2f7de1 }, { name: 'Red', hex: 0xd8352a }, { name: 'Gold', hex: 0xe8b21e }, { name: 'Green', hex: 0x35b24a },
  { name: 'Orange', hex: 0xf07a1c }, { name: 'Cyan', hex: 0x27c2c9 }, { name: 'Purple', hex: 0x9a4fd8 }, { name: 'Pink', hex: 0xe86aa6 },
  { name: 'Lime', hex: 0xa6d82a }, { name: 'Teal', hex: 0x16907e }, { name: 'Brown', hex: 0x94612f }, { name: 'Navy', hex: 0x2b3fa8 },
];

const W = (type, dmg, range, reload, o = {}) => ({ type, dmg, range, reload, ...o });

export const F = {
  coalition: {
    key: 'coalition', traits: ['kits', 'logi'], powers: ['tomahawk', 'ewjam', 'harm', 'airlift', 'mop'], name: 'United States', short: 'USA', force: 'Joint Task Force Lancer', answer: 'See first. Scouts and drones mark, and a marked target dies fast. You win by marking.', ui: '#6fa8dc', usesPower: true,
    paint: [0xc4a877, 0xb39668, 0x9c8259], pat: 0, dark: 0x34322c, accent: 0xd8dde2,
    blurb: 'US Army, Marines and Air Force. Networked precision: everything sees 10% farther, soldiers and vehicles shoot 5% farther, aircraft build 15% faster, scouts mark targets for artillery and aircraft, and every vehicle can take a field kit. The best supply chain in the world takes 8% off every unit, and they still cost the most, so every loss hurts.',
    names: { hq: 'Operations Base', power: 'Turbine Plant', depot: 'Logistics Hub', barracks: 'Barracks', factory: 'Motor Pool', airfield: 'Airfield', tech: 'Joint Ops Center', turret: 'Firebase', aa: 'Patriot Battery', dropzone: 'Supply Drop Zone', relay: 'Comms Relay', fb_cram: 'C-RAM Firebase', fb_tow: 'TOW Firebase', fb_radar: 'Radar Firebase', hillgun: 'Howitzer Firebase', super: 'Strategic Uplink', intel: 'Space Launch Complex', bunker: 'Bunker', tower: 'Guard Tower', traps: 'Tank Traps', mine: 'AT Mine', sandbag: 'Sandbag Line', wire: 'Concertina Wire', mgnest: 'MG Nest' },
    builder: 'c_dozer', hauler: 'c_chinook',
    mods: { sight: { all: 1.1 }, range: { inf: 1.05, veh: 1.05 }, time: { air: .85 }, cost: { inf: .92, veh: .92, air: .92 } },
    trains: { hq: ['c_dozer', 'c_chinook'], barracks: ['c_ranger', 'c_javelin', 'c_engineer', 'c_medic', 'c_sniper'], factory: ['c_humvee', 'c_avenger', 'c_guardian', 'c_bradley', 'c_abrams', 'c_paladin', 'c_himars', 'c_jammer', 'c_leonidas'], airfield: ['c_apache', 'c_valor', 'c_raptor', 'c_reaper', 'c_cca', 'c_gunship', 'c_f35'], tech: ['c_altius'] },
    builds: ['power', 'depot', 'barracks', 'factory', 'airfield', 'tech', 'turret', 'aa', 'dropzone', 'relay', 'super', 'intel', 'bunker', 'tower', 'traps'],
    eng: ['mine', 'sandbag', 'wire', 'mgnest'],
    armyW: { c_ranger: 2, c_javelin: 2, c_engineer: .5, c_medic: .6, c_sniper: .8, c_humvee: 1.5, c_avenger: 1, c_guardian: 1, c_bradley: 2.5, c_abrams: 5, c_paladin: 1.5, c_himars: 1, c_jammer: .5, c_leonidas: .4, c_apache: 2, c_raptor: 1.5, c_reaper: 1, c_gunship: .8, c_cca: 1, c_altius: 1, c_f35: .9 },
    bos: [
      ['power', 'depot', 'barracks', 'factory', 'airfield', 'power', 'depot', 'turret', 'tech', 'dropzone', 'aa', 'power', 'turret', 'relay', 'aa', 'factory'],
      ['power', 'depot', 'barracks', 'airfield', 'power', 'depot', 'factory', 'tech', 'dropzone', 'aa', 'turret', 'power', 'relay', 'turret', 'aa'],
      ['power', 'depot', 'factory', 'airfield', 'barracks', 'power', 'depot', 'tech', 'dropzone', 'turret', 'aa', 'power', 'turret', 'relay', 'factory'],
    ],
  },
  meridian: {
    key: 'meridian', traits: ['dark', 'grid'], heavyCost: .9, powers: ['dongfeng', 'levy', 'heist', 'hgv'], name: 'China', short: 'China', force: 'PLA Western Expeditionary Group', answer: 'Stay together. Formations, an air-defense umbrella that reaches and industry that outbuilds. You win by staying together.', ui: '#d9544a', usesPower: true,
    paint: [0xaab38c, 0x4f7048, 0xdad0a8], pat: 1, dark: 0x23281d, accent: 0xb9382c,
    blurb: 'People\'s Liberation Army. Industrial mass and systems warfare. Vehicles cost 12% less and infantry 10%, both train 15% faster, shipyards build 20% faster and air defense reaches 10% farther, but an army untested in war gains veterancy 25% slower. Command Tracks make the formations around them fight harder, the grid can be overcharged once a Design Bureau stands, and the economy snowballs if left alone.',
    names: { hq: 'War Ministry', power: 'Power Block', depot: 'Supply Yard', barracks: 'Garrison', factory: 'Tank Works', airfield: 'Air Base', tech: 'Design Bureau', turret: 'Bastion Gun', hillgun: 'Mountain Gun', aa: 'HQ-9 Battery', heavy: 'Heavy Industry Complex', cyber: 'Cyber Operations Hub', pillbox: 'Pillbox', wolfbay: 'Robotics Bay', super: 'Rocket Force Complex', intel: 'Satellite Launch Center', tower: 'Watchtower', traps: 'Dragon\'s Teeth' },
    builder: 'm_dozer', hauler: 'm_truck',
    mods: { time: { naval: .8, inf: .85, veh: .85 }, cost: { veh: .88, inf: .9 }, range: { aa: 1.1 }, xp: { all: .75 } },
    trains: { hq: ['m_dozer', 'm_truck'], barracks: ['m_conscript', 'm_kornet', 'm_hacker', 'm_medic', 'm_sniper'], factory: ['m_btr', 'm_command', 'm_tunguska', 'm_t90', 'm_brem', 'm_msta', 'm_phl', 'm_armata', 'm_smerch'], airfield: ['m_wingloong', 'm_hind', 'm_flanker', 'm_j20', 'm_hive'], wolfbay: ['m_wolf'] },
    builds: ['power', 'depot', 'barracks', 'factory', 'airfield', 'tech', 'turret', 'aa', 'pillbox', 'heavy', 'cyber', 'wolfbay', 'super', 'intel', 'tower', 'traps'],
    armyW: { m_conscript: 2, m_kornet: 2, m_hacker: .4, m_medic: .6, m_sniper: .8, m_btr: 2.5, m_command: .6, m_tunguska: 1, m_t90: 4.5, m_brem: .5, m_msta: 1.5, m_phl: 1.5, m_armata: 3, m_smerch: 1, m_wingloong: 2, m_hind: 2, m_flanker: 1, m_j20: .8, m_wolf: 3, m_hive: .6 },
    bos: [
      ['power', 'depot', 'barracks', 'factory', 'power', 'depot', 'turret', 'tech', 'SPLIT', 'aa', 'power', 'airfield', 'factory', 'turret', 'aa', 'wolfbay'],
      ['power', 'depot', 'factory', 'barracks', 'power', 'depot', 'turret', 'tech', 'SPLIT', 'aa', 'factory', 'power', 'airfield', 'turret', 'wolfbay'],
      ['power', 'depot', 'barracks', 'factory', 'power', 'depot', 'turret', 'tech', 'SPLIT', 'aa', 'power', 'airfield', 'aa', 'wolfbay'],
    ],
  },
  ashfall: {
    key: 'ashfall', traits: ['rubble', 'scrap', 'drones', 'droneshop'], ai: { first: .85, wave: .9 }, powers: ['mortars', 'scraprun', 'decoys', 'decoysalvo', 'shahedwave', 'terror'], name: 'Ashfall Front', short: 'Ashfall', force: 'Jabhat al-Ramad, the Sabkha Rift', answer: 'Be everywhere. No grid to bomb, tunnels under every town, cheap fighters and drones. You win by being everywhere.', ui: '#d8b04a', usesPower: false,
    paint: [0x9a7a4c, 0x7d4a30, 0x5d6b63], pat: 5, dark: 0x30261e, accent: 0x6f8f9f,
    blurb: 'Jabhat al-Ramad, the Ashfall Front: a militia, drone and missile network dug into the Sabkha Rift, the burned-out oil coast where the 2027 refinery fires never went out. Hidden and everywhere. Tunnels link the map, wrecks become upgrades, a building that falls is rebuilt on its own rubble at half price, and cheap tools trade against expensive hardware.',
    names: { hq: 'Safehouse', power: 'Generator', depot: 'Scrap Market', barracks: 'Hideout', factory: 'Chop Shop', airfield: 'Airstrip', tech: 'Drone Workshop', turret: 'Gun Nest', hillgun: 'Hidden Howitzer', aa: 'Flak Nest', tunnel: 'Tunnel Entrance', market: 'Black Market', ied: 'Roadside Charge', decoy: 'Decoy', super: 'Swarm Foundry', intel: 'Propaganda Tower', bunker: 'Dugout', tower: 'Lookout', traps: 'Hedgehogs' },
    builder: 'a_worker', hauler: 'a_pickup',
    trains: { hq: ['a_worker', 'a_pickup'], barracks: ['a_militia', 'a_rpg', 'a_mortar', 'a_saboteur', 'a_sapper', 'a_medic', 'a_sniper'], factory: ['a_quad', 'a_technical', 'a_flak', 'a_breacher', 'a_t55', 'a_grad', 'a_van', 'a_vbied', 'a_scud'], tech: ['a_fpv', 'a_shahed'] },
    builds: ['depot', 'barracks', 'factory', 'tech', 'turret', 'aa', 'tunnel', 'market', 'ied', 'decoy', 'super', 'intel', 'bunker', 'tower', 'traps'],
    armyW: { a_militia: 4, a_rpg: 3, a_mortar: 1.5, a_saboteur: .5, a_sapper: .5, a_medic: .7, a_sniper: .8, a_quad: .5, a_technical: 3, a_flak: 1.5, a_breacher: 1, a_t55: 4, a_grad: 2, a_van: .5, a_vbied: .7, a_scud: 1, a_fpv: 3, a_shahed: 1.5 },
    bos: [
      ['depot', 'barracks', 'depot', 'factory', 'turret', 'tech', 'aa', 'market', 'turret', 'factory', 'aa', 'turret', 'barracks'],
      ['depot', 'barracks', 'depot', 'tech', 'turret', 'factory', 'aa', 'market', 'turret', 'factory', 'aa'],
      ['depot', 'factory', 'depot', 'barracks', 'turret', 'factory', 'tech', 'aa', 'market', 'turret', 'aa'],
    ],
  },
  uk: {
    key: 'uk', traits: ['drones'], powers: ['stormshadow', 'chinook', 'ukjam', 'stormsalvo'], name: 'United Kingdom', short: 'UK', force: 'UK Strike Group Talisman', answer: 'Lose nothing. Few units, all veterans, precision from long range. Every loss is a decision.', ui: '#4fb8a8', usesPower: true, style: 'coalition',
    paint: [0x475a39, 0x1d1f1c, 0x475a39], pat: 2, dark: 0x272b20, accent: 0xc8102e,
    blurb: 'British Army, Royal Marines and RAF. A small professional force: every soldier, vehicle and aircraft arrives a Veteran with 5% more health, but there are never many of them. Heavy Challenger armor, SAS raids, long-reach precision fires and, once the Signals Hub fields 20-40-40, loitering munitions with every rocket salvo.',
    names: { uor: 'Equipment Support Park', hq: 'Joint Headquarters', power: 'Gas Turbine Plant', depot: 'Logistics Depot', barracks: 'Regimental Barracks', factory: 'Vehicle Depot', airfield: 'RAF Station', tech: 'Dstl Laboratory', turret: 'Firebase', hillgun: 'Commando Battery', aa: 'Sky Sabre Battery', relay: 'Signals Hub', super: 'Strategic Strike Cell', intel: 'Skynet Ground Station', bunker: 'Sangar', tower: 'Watchtower', traps: 'Anti-Tank Blocks', mine: 'Bar Mine', sandbag: 'HESCO Line', wire: 'Razor Wire', mgnest: 'GPMG Nest' },
    builder: 'b_terrier', hauler: 'b_man',
    trains: { hq: ['b_terrier', 'b_man'], barracks: ['b_rifle', 'b_nlaw', 'b_sapper', 'b_medic', 'b_sniper', 'b_sas'], factory: ['b_jackal', 'b_stormer', 'b_ajax', 'b_warrior', 'b_challenger', 'b_dragonfire', 'b_archer', 'b_mlrs'], airfield: ['b_wildcat', 'b_apache', 'b_typhoon', 'b_protector', 'b_f35b'] },
    builds: ['power', 'depot', 'barracks', 'factory', 'airfield', 'tech', 'turret', 'aa', 'relay', 'uor', 'super', 'intel', 'bunker', 'tower', 'traps'],
    eng: ['mine', 'sandbag', 'wire', 'mgnest'],
    mods: { vet: { inf: 1, veh: 1, air: 1, naval: 1 }, hp: { all: 1.05 } },
    armyW: { b_rifle: 2.5, b_nlaw: 2, b_sapper: .5, b_medic: .6, b_sniper: .7, b_sas: .8, b_jackal: 1.5, b_stormer: 1, b_ajax: 1.2, b_warrior: 2.5, b_challenger: 4, b_dragonfire: .5, b_archer: 2, b_mlrs: 1.3, b_wildcat: 1, b_apache: 2, b_typhoon: 1.5, b_protector: 1.4, b_f35b: .8 },
    bos: [
      ['power', 'depot', 'barracks', 'factory', 'uor', 'power', 'depot', 'turret', 'tech', 'factory', 'aa', 'power', 'airfield', 'turret', 'relay', 'aa'],
      ['power', 'depot', 'factory', 'barracks', 'uor', 'power', 'depot', 'tech', 'factory', 'turret', 'aa', 'power', 'airfield', 'turret', 'relay'],
      ['power', 'depot', 'barracks', 'factory', 'uor', 'depot', 'power', 'turret', 'tech', 'factory', 'airfield', 'aa', 'power', 'relay', 'turret', 'aa'],
    ],
  },
  russia: {
    key: 'russia', traits: ['drones', 'mass'], ai: { first: .85, wave: .9 }, powers: ['iskander', 'kalibr', 'shturmwave', 'oreshnik'], name: 'Russia', short: 'Russia', force: '9th Expeditionary Corps', answer: 'Fires. Drones find, massed guns and rockets strike, assault groups take what is left. You win by fires.', ui: '#9a86d8', usesPower: true, style: 'meridian',
    paint: [0x5a7d68, 0x2b302e, 0xa99f7c], pat: 3, dark: 0x1f2419, accent: 0xe2e2da,
    blurb: 'Reconnaissance-fires: drones find, massed artillery and glide bombs strike, small assault groups take the ground. Infantry costs 15% less, every gun, howitzer and launcher fires 15% faster, and a battle-hardened army gains veterancy 20% faster. The Defence Plant makes the armor cheaper still.',
    names: { gas: 'Gas Compressor Station', hq: 'Military District HQ', power: 'Thermal Power Plant', depot: 'Materiel Depot', barracks: 'Barracks', factory: 'Armour Works', airfield: 'Air Base', tech: 'Research Institute', turret: 'Gun Emplacement', hillgun: 'Giatsint Position', aa: 'S-400 Battery', heavy: 'Defence Plant', super: 'Strategic Missile Complex', intel: 'Plesetsk Cosmodrome', bunker: 'Blindage', tower: 'Watchtower', traps: 'Dragon\'s Teeth' },
    builder: 'r_imr', hauler: 'r_kamaz',
    trains: { hq: ['r_imr', 'r_kamaz'], barracks: ['r_motor', 'r_shturm', 'r_kornet', 'r_medic', 'r_sniper', 'r_spetsnaz'], factory: ['r_tigr', 'r_btr', 'r_bmp3', 'r_pantsir', 'r_t72', 'r_t90m', 'r_msta', 'r_krasukha', 'r_tos', 'r_tornado', 'r_t14'], airfield: ['r_orlan', 'r_lancet', 'r_geran', 'r_ka52', 'r_su34', 'r_su57'] },
    builds: ['power', 'depot', 'barracks', 'factory', 'airfield', 'tech', 'turret', 'aa', 'heavy', 'gas', 'super', 'intel', 'bunker', 'tower', 'traps'],
    mods: { cost: { inf: .85 }, rof: { arty: 1.15 }, xp: { all: 1.2 } },
    armyW: { r_motor: 2.5, r_shturm: 3, r_kornet: 2, r_medic: .6, r_sniper: .7, r_spetsnaz: 1, r_tigr: 1, r_btr: 2, r_bmp3: 2, r_pantsir: 1, r_t72: 3.5, r_t90m: 2.5, r_msta: 2.5, r_krasukha: .8, r_tos: 1, r_tornado: 1, r_t14: 1.5, r_orlan: 1.2, r_lancet: 2.5, r_geran: 1, r_ka52: 1.5, r_su34: 1, r_su57: .7 },
    bos: [
      ['power', 'depot', 'barracks', 'factory', 'gas', 'power', 'depot', 'turret', 'tech', 'factory', 'aa', 'power', 'heavy', 'airfield', 'turret', 'aa'],
      ['power', 'depot', 'factory', 'barracks', 'gas', 'power', 'depot', 'turret', 'tech', 'factory', 'heavy', 'aa', 'power', 'airfield', 'turret'],
      ['power', 'depot', 'barracks', 'factory', 'gas', 'power', 'depot', 'tech', 'factory', 'turret', 'aa', 'power', 'heavy', 'airfield', 'aa'],
    ],
  },
  korea: {
    key: 'korea', traits: ['drones', 'mass'], ai: { first: .85, wave: .9 }, powers: ['hwasong', 'masslevy', 'tunnelraid', 'hwasongsalvo'], name: 'North Korea', short: 'N. Korea', force: 'KPA Expeditionary Corps', answer: 'Weight of fire. Cheap everything, old vehicles, tunnels and the longest guns. You win by weight of fire.', ui: '#e8873a', usesPower: true, style: 'meridian',
    paint: [0x94764a, 0x67492c, 0x4d5a2c], pat: 4, dark: 0x272519, accent: 0xc8102e,
    blurb: 'Korean People\'s Army. Military-first: everything costs 20% less and infantry trains 20% faster, but dated aircraft have 10% less health. Submarines build 20% faster. Hardened artillery sites, the longest guns on the field, infiltration tunnels and missiles.',
    names: { pit: 'Coal Mine', hq: 'Supreme Command', power: 'Thermal Power Plant', depot: 'Supply Depot', barracks: 'KPA Barracks', factory: 'Tank Factory', airfield: 'Air Base', tech: 'Academy of Defence Science', turret: 'Hardened Artillery Site', aa: 'Pongae-5 Battery', tunnel: 'Infiltration Tunnel', pillbox: 'Fortified Bunker', super: 'Missile Base', intel: 'Sohae Launching Station', bunker: 'Dugout', tower: 'Lookout', traps: 'Concrete Barriers' },
    builder: 'k_worker', hauler: 'k_truck',
    trains: { hq: ['k_worker', 'k_truck'], barracks: ['k_rifle', 'k_rpg', 'k_mortar', 'k_medic', 'k_sniper', 'k_storm'], factory: ['k_m2010', 'k_spaag', 'k_pokpung', 'k_bulsae', 'k_koksan', 'k_chonma', 'k_kn25', 'k_hwasong'], airfield: ['k_kamikaze', 'k_saetbyol', 'k_an2', 'k_mig29'] },
    builds: ['power', 'depot', 'barracks', 'factory', 'airfield', 'tech', 'turret', 'aa', 'tunnel', 'pillbox', 'pit', 'super', 'intel', 'bunker', 'tower', 'traps'],
    mods: { cost: { all: .8 }, time: { inf: .8, sub: .8 }, hp: { air: .9 } },
    armyW: { k_rifle: 4, k_rpg: 3, k_mortar: 1.5, k_medic: .7, k_sniper: .7, k_storm: 1, k_m2010: 2, k_spaag: 1.2, k_pokpung: 4, k_bulsae: 1.2, k_koksan: 1.5, k_chonma: 2, k_kn25: 1, k_hwasong: .6, k_kamikaze: 2, k_saetbyol: 1.2, k_an2: .3, k_mig29: .8 },
    bos: [
      ['power', 'depot', 'barracks', 'pit', 'turret', 'factory', 'depot', 'power', 'turret', 'tech', 'aa', 'power', 'airfield', 'pillbox', 'aa'],
      ['power', 'depot', 'barracks', 'pit', 'turret', 'depot', 'barracks', 'factory', 'power', 'turret', 'tech', 'aa', 'power', 'airfield'],
      ['power', 'depot', 'barracks', 'pit', 'factory', 'turret', 'depot', 'power', 'turret', 'tech', 'aa', 'airfield', 'power', 'aa'],
    ],
  },
};

/* The first five minutes. Each nation opens a different way (rust/DOCTRINE.md, "Openings"):
   `units` start beside the builder (`kit` fits a vehicle kit), and for `secs` the opening `mods`
   apply on top of the standing ones. Opening mods match a unit tag, a building role or an exact
   unit id; `vet` raises everything trained to that rank ('all' counts). `armyW` multiplies the
   bot's army weights during the opening. `win` is the one line the player is told. */
export const OPENING = {
  coalition: {
    secs: 300, win: 'You win by marking.',
    plan: 'A Humvee with a recon drone is already in the field. For the first five minutes Humvees cost 30% less, drones 30% less, and the Airfield goes up 30% faster for 25% less, but tanks cost 20% more. See first, mark, then strike.',
    units: [{ id: 'c_humvee', kit: 'scout' }, { id: 'c_ranger' }],
    mods: { cost: { c_humvee: .7, drone: .7, airfield: .75, tank: 1.2 }, time: { airfield: .7 } },
    armyW: { c_humvee: 1.4, c_ranger: 1.3, c_bradley: 1.5, c_abrams: 1.2, c_apache: .8, c_reaper: 1 },
  },
  meridian: {
    secs: 300, win: 'You win by staying together.',
    plan: 'A Command Track rolls out with your builder. For the first five minutes infantry trains 30% faster for 10% less, and air defense, guns and HQ-9 sites alike, costs 20% less. Keep the mass around the Command Track and under the umbrella.',
    units: [{ id: 'm_command' }],
    mods: { cost: { inf: .9, aa: .8 }, time: { inf: .7 } },
    armyW: { m_conscript: 1.1, m_command: 1.3, m_tunguska: 1.1, m_btr: 1.4, m_t90: 1.5 },
  },
  ashfall: {
    secs: 300, win: 'You win by being everywhere.',
    plan: 'Three militia cells and an FPV drone start in the field, and there is no power grid to hit. For the first five minutes Tunnel Entrances cost half, drones 25% less, and infantry trains 25% faster. Spread out, dig tunnels, strike where they are not.',
    units: [{ id: 'a_militia' }, { id: 'a_militia' }, { id: 'a_militia' }, { id: 'a_fpv' }],
    mods: { cost: { tunnel: .5, drone: .75 }, time: { inf: .75 } },
    armyW: { a_militia: 1.5, a_technical: 1.5, a_quad: 2, a_fpv: 2, a_t55: .6 },
  },
  uk: {
    secs: 300, win: 'Every loss is a decision.',
    plan: 'A Jackal and a Rifle Section start with you, both Elite. For the first five minutes everything you train arrives Elite instead of Veteran, but takes 25% longer to train. Few units, every one worth bringing home.',
    units: [{ id: 'b_jackal' }, { id: 'b_rifle' }],
    mods: { time: { inf: 1.25, veh: 1.25, air: 1.25 }, vet: { all: 2 } },
    armyW: { b_jackal: 1.5, b_ajax: 1.5, b_rifle: .8 },
  },
  russia: {
    secs: 300, win: 'You win by fires.',
    plan: 'An Orlan-10 is already up with two motor riflemen under it. For the first five minutes Orlans cost 40% less, and artillery costs 15% less and builds 20% faster. Drones find, guns finish, the infantry walks in after.',
    units: [{ id: 'r_orlan' }, { id: 'r_motor' }, { id: 'r_motor' }],
    mods: { cost: { r_orlan: .6, arty: .85 }, time: { arty: .8 } },
    armyW: { r_orlan: 2, r_msta: 2, r_tornado: 1.3 },
  },
  korea: {
    secs: 300, win: 'You win by weight of fire.',
    plan: 'Three riflemen and a mortar team start with you. For the first five minutes Hardened Artillery Sites cost 25% less, Infiltration Tunnels 40% less and mortar teams 20% less. Dig the guns in, then bury the enemy in shells.',
    units: [{ id: 'k_rifle' }, { id: 'k_rifle' }, { id: 'k_rifle' }, { id: 'k_mortar' }],
    mods: { cost: { turret: .75, tunnel: .6, k_mortar: .8 } },
    armyW: { k_rifle: 1.4, k_mortar: 2.5, k_koksan: 1.6, k_pokpung: .6 },
  },
};
for (const k in OPENING) F[k].opening = OPENING[k];

/* Generals: each tweaks stats by unit tag and carries its own three powers. */
export const GENERALS = {
  c_air: { f: 'coalition', name: 'Gen. Mara Voss', title: 'Air Power', desc: 'Aircraft cost 22% less, are ready 20% faster and have 10% more health.', mods: { cost: { air: .78 }, time: { air: .8 }, hp: { air: 1.1 } }, powers: ['recon', 'tanker', 'carpet'] },
  c_armor: { f: 'coalition', name: 'Gen. Eli Brandt', title: 'Armored Cavalry', desc: 'Tanks and IFVs gain 5% armor. Tanks cost 5% more.', mods: { hp: { tank: 1.05, ifv: 1.05 }, cost: { tank: 1.05 } }, powers: ['recon', 'thunder', 'airdrop'] },
  c_ops: { f: 'coalition', name: 'Gen. Noor Halden', title: 'Special Operations', desc: 'Soldiers arrive as veterans. Helicopters fly so low that enemy air defense on the ground reaches them only from two thirds of its range. Artillery costs 5% more.', mods: { low: { heli: .67 }, vet: { inf: 1 }, cost: { arty: 1.05 } }, powers: ['recon', 'nightraid', 'dronestrike'] },
  m_tank: { f: 'meridian', name: 'Gen. Zhao Wenli', title: 'Tank Army', desc: 'A pair costs 83% more than one and takes a third longer. His Heavy Industry Complex sells tanks abroad: the more of them you have in the field, the more it earns.', mods: { cost: { line: 1.83 }, time: { line: 1.33 } }, exports: { from: 'heavy', income: 14, each: 1, most: 16, tag: 'tank', says: 'Sells tanks abroad: $14 every 2 seconds, and $1 more for each tank you have in the field, up to 16 of them.' }, powers: ['repair', 'barrage', 'reserve'] },
  m_arty: { f: 'meridian', name: 'Gen. Lin Qiaoyu', title: 'PLA Rocket Force', desc: 'Artillery costs 20% less, fires 10% farther and has 20% more health.', mods: { cost: { arty: .8 }, range: { arty: 1.1 }, hp: { arty: 1.2 }, cd: { dongfeng: .75, hgv: .75 } }, powers: ['recon', 'tot', 'firestorm'] },
  m_air: { f: 'meridian', name: 'Gen. Chen Hailan', title: 'Air Assault', desc: 'Helicopters cost 32% less and all aircraft gain 40% armor. Soldiers cost 25% less. Both are ready 25% faster.', mods: { cost: { heli: .68, inf: .75 }, time: { inf: .75, heli: .75 }, hp: { air: 1.4 } }, powers: ['repair', 'gunships', 'reserve'] },
  a_swarm: { f: 'ashfall', name: 'Kessa "Nomad" Rahl', title: 'Swarm Tactics', desc: 'Infantry and drones cost 24% less and train 25% faster.', mods: { cost: { inf: .76, drone: .76 }, time: { inf: .75, drone: .75 } }, powers: ['ambush', 'blackout', 'swarm'] },
  a_demo: { f: 'ashfall', name: 'Idris "The Engineer" Kahn', title: 'Demolitions', desc: 'Buildings cost 10% less, drones 35% more: those are not his trade.', mods: { cost: { bld: .9, drone: 1.35 } }, powers: ['blackout', 'convoy', 'scudstrike'] },
  a_ghost: { f: 'ashfall', name: 'Zara "Ghost" Mirza', title: 'Raiders', desc: 'Vehicles move 10% faster, and everything sees 5% farther.', mods: { speed: { veh: 1.1 }, sight: { all: 1.05 } }, powers: ['ambush', 'convoy', 'swarm'] },
  b_armour: { f: 'uk', name: 'Maj. Gen. Alistair Crane', title: '3rd (UK) Division', desc: 'Tanks and IFVs cost 13% more, because each one is built to be recovered.', mods: { cost: { tank: 1.13, ifv: 1.13 } }, powers: ['recon', 'barrage', 'ukcolumn'] },
  b_air: { f: 'uk', name: 'Air Marshal Priya Sandhu', title: 'Royal Air Force', desc: 'Aircraft cost 27% less, take 20% more hits and rearm in half the time.', mods: { cost: { air: .73 }, hp: { air: 1.2 }, rearm: { air: .5 } }, powers: ['recon', 'paveway', 'brimstone'] },
  b_sf: { f: 'uk', name: 'Brig. Fiona Hale', title: 'Special Forces', desc: 'Infantry costs 28% less, arrives Elite instead of Veteran and sees 15% farther.', mods: { cost: { inf: .72 }, vet: { inf: 2 }, sight: { inf: 1.15 } }, powers: ['recon', 'paradrop', 'brimstone'] },
  r_tank: { f: 'russia', name: 'Col. Gen. Pavel Orlov', title: 'Guards Tank Army', desc: 'Cope cages and reactive armor on everything: tanks gain 5% health and cost 8% more.', mods: { cost: { tank: 1.08 }, hp: { tank: 1.05 } }, powers: ['repair', 'gunships', 'rucolumn'] },
  r_arty: { f: 'russia', name: 'Gen. Irina Volkova', title: 'Rocket Troops and Artillery', desc: 'Artillery costs 25% less and deals 20% more damage. The BMP-3 and BTR that cover it cost 20% less and have 20% more health. Barrages and Iskander strikes recharge 30% faster.', mods: { cost: { arty: .75, ifv: .8 }, hp: { ifv: 1.2 }, dmg: { arty: 1.2 }, cd: { barrage: .7, iskander: .7 } }, powers: ['repair', 'barrage', 'firestorm'] },
  r_vdv: { f: 'russia', name: 'Col. Gen. Timur Bekov', title: 'Airborne Troops', desc: 'Infantry costs 25% less and gains 50% health. The BMD-4M, helicopters and drones cost 40% less.', mods: { hp: { inf: 1.5 }, cost: { inf: .75, ifv: .6, heli: .6, drone: .6 } }, powers: ['repair', 'vdvdrop', 'lancets'] },
  k_arty: { f: 'korea', name: 'Gen. Ri Song-gun', title: 'Artillery Corps', desc: 'Artillery has 10% more health and costs 10% more. Barrages recharge 30% faster.', mods: { cost: { arty: 1.1 }, hp: { arty: 1.1 }, cd: { barrage: .7 } }, powers: ['repair', 'barrage', 'kn25salvo'] },
  k_storm: { f: 'korea', name: 'Col. Gen. Kang Myong-ho', title: '11th Storm Corps', desc: 'Infantry is trained as veterans, costs 18% less, has 20% more health and moves 10% faster.', mods: { vet: { inf: 1 }, cost: { inf: .82 }, hp: { inf: 1.2 }, speed: { inf: 1.1 } }, powers: ['repair', 'an2drop', 'kamikazes'] },
  k_missile: { f: 'korea', name: 'Gen. Han Chol-su', title: 'Missile General Bureau', desc: 'Launchers reach 8% farther and cost 8% more. Missile strikes recharge 25% faster.', mods: { cost: { arty: 1.08 }, range: { arty: 1.08 }, cd: { hwasong: .75, rodong: .75 } }, powers: ['repair', 'blackout', 'rodong'] },
};
export const gensOf = f => Object.keys(GENERALS).filter(k => GENERALS[k].f === f);

export const U = {}, B = {};
const u = (id, f, name, cls, desc, o) => (U[id] = { id, f, name, cls, desc, kind: 'unit', armor: 'light', r: 1.4, sight: 28, turn: 4, tags: [], ...o });

/* ---- United States (internal key: coalition) ---- */
u('c_dozer', 'coalition', 'Dozer', 'Builder', 'Constructs and repairs buildings, and rebuilds bridges.', { hp: 320, speed: 7.5, cost: 600, time: 9, role: 'builder', mk: 'dozer', tags: ['veh'] });
u('c_chinook', 'coalition', 'Chinook', 'Supply helicopter', 'Twin-rotor lifter. Flies supplies straight over terrain.', { hp: 300, speed: 13, cost: 600, time: 9, role: 'hauler', cap: 110, fly: true, alt: 9, armor: 'air', r: 2.6, mk: 'heli', mo: { type: 'chinook2' }, tags: ['air', 'heli'] });
u('c_ranger', 'coalition', 'Raider', 'Raid infantry', 'Marine Raiders: small teams that hit behind the line. Can capture oil derricks. Infiltration: hidden from enemies more than 12 m away, moving or not, until 3 s after they fire. Direct action: +50% damage to haulers, builders, artillery and support units, and captures derricks twice as fast. Frag grenade: every 14 s, lobs a grenade at nearby enemy infantry or into an enemy-held building, flushing the garrison.', { infil: 12, raid: 1.5, nade: 1, paint: 1, hp: 150, speed: 5.5, cost: 200, time: 5, armor: 'inf', r: .6, turn: 12, capt: true, mk: 'inf', mo: { kit: 'ranger' }, tags: ['inf'], w: W('bullet', 12, 17, .32, { proj: 'tracer' }) });
u('c_javelin', 'coalition', 'Javelin Team', 'Anti-tank infantry', 'Top-attack missiles for armor. Stinger tube for aircraft. Top attack: +40% damage against heavy armor.', { hp: 130, speed: 5, cost: 300, time: 7, armor: 'inf', r: .6, turn: 12, mk: 'inf', mo: { kit: 'ranger', launcher: 1 }, tags: ['inf', 'at'], w: W('missile', 70, 23, 2.6, { top: 1.4, aa: true, proj: 'missile' }) });
u('c_humvee', 'coalition', 'Humvee', 'Scout vehicle', 'Fast 4x4 with a .50 cal. Spots for artillery. Four infantry can ride inside and fire out. Smoke launchers: when badly damaged it pops smoke, and direct fire at it and anything close by does half damage for 6 s (every 30 s).', { smoke: 1, ride: 4, paint: 1, det: 30, hp: 330, speed: 15, cost: 500, time: 8, sight: 36, mk: 'car', mo: { type: 'humvee2' }, tags: ['veh'], w: W('bullet', 16, 19, .18, { aa: true, proj: 'tracer' }) });
u('c_avenger', 'coalition', 'Avenger', 'Mobile air defense', 'Humvee with twin Stinger pods: two missiles a salvo. Cannot engage ground targets. Sentinel radar: tracks every aircraft within 36 m, stealth jets included, and shows them to your whole side. With Expeditionary C-RAM it also shoots down five rockets or one Scud before a 15 s reload.', { radar: 36, pdUp: { up: 'u_c_cram', range: 20, reload: .5, mag: 5, rearm: 15, scud: 1 }, hp: 300, speed: 13, cost: 700, time: 10, mk: 'car', mo: { type: 'avenger2' }, tags: ['veh', 'aa'], w: W('sam', 60, 30, 1.3, { aa: true, ag: false, proj: 'missile', burst: 2, burstGap: .25 }) });
u('c_bradley', 'coalition', 'Bradley', 'Infantry fighting vehicle', '25mm chain gun shreds infantry and light vehicles. TOW launcher: while halted, fires a wire-guided missile at the nearest enemy vehicle every 15 s, on top of the chain gun.', { tow: { dmg: 70, range: 25, cd: 15 }, hp: 520, speed: 11, cost: 750, time: 11, r: 1.6, mk: 'ifv', mo: { type: 'bradley2' }, tags: ['veh', 'ifv'], w: W('autocannon', 22, 20, .3, { aa: true, proj: 'tracer', heavy: 1 }) });
u('c_abrams', 'coalition', 'Abrams', 'Main battle tank', 'The toughest line tank on the field. Frontal armor: tank shells and missiles that hit it from the front do 20% less damage. Flank it. Trophy active protection: shoots down one missile or drone every 14 s.', { front: 1, aps: 14, hp: 950, speed: 9, cost: 1100, time: 14, armor: 'heavy', r: 1.9, mk: 'tank', mo: { type: 'abrams2' }, tags: ['veh', 'tank'], w: W('cannon', 105, 22, 2, { proj: 'shell' }) });
u('c_paladin', 'coalition', 'Paladin', 'Self-propelled howitzer', '155mm gun. Outranges base defenses, helpless up close. Excalibur: every third shell is GPS-guided and lands on its target even if it is moving. Needs a Joint Ops Center.', { excal: 3, link: 1, pdUp: { up: 'u_c_hvp', range: 22, reload: 4 }, req: 'tech', hp: 380, speed: 7.5, cost: 1200, time: 15, r: 1.8, mk: 'spg', mo: { type: 'paladin2' }, tags: ['veh', 'arty'], w: W('arty', 150, 50, 5.5, { splash: 5, minRange: 12, proj: 'arc' }) });
u('c_himars', 'coalition', 'HIMARS', 'Rocket artillery', 'Six guided rockets in a salvo, then a long reload. Guided salvo: the six rockets spread across every enemy near the target, one each in turn.', { split: 1, link: 1, swb: { up: 'u_c_replicator', id: 'c_switch', n: 2 }, hp: 300, speed: 11, cost: 1600, time: 18, r: 1.8, req: 'tech', mk: 'truck', mo: { type: 'himars2' }, tags: ['veh', 'arty'], w: W('rocket', 95, 58, 9, { splash: 5, minRange: 14, burst: 6, burstGap: .28, proj: 'rocket' }) });
u('c_apache', 'coalition', 'Apache', 'Attack helicopter', 'Hellfire missiles for tanks, fired from beyond the reach of most shoulder-fired missiles, and a 30 mm chain gun for infantry, for which it has to come closer.', { link: 1, hp: 500, speed: 15, cost: 1300, time: 16, fly: true, alt: 10, armor: 'air', r: 2.2, mk: 'heli', mo: { type: 'ah64d2' }, tags: ['air', 'heli'], w: W('missile', 96, 25, 1.8, { proj: 'missile' }), w2: W('autocannon', 14, 18, .25, { aa: true, soft: 'inf', proj: 'tracer' }) });
u('c_raptor', 'coalition', 'Raptor', 'Stealth fighter', 'Rules the sky and drops guided bombs on ground targets. Stealth: unseen until it fires, then shows for 4 s. Pops flares against missiles. Rearms at an airfield.', { req: 'tech', link: 1, stealth: 1, show: 4, hp: 380, speed: 38, cost: 1600, time: 18, fly: true, fw: true, jet: true, alt: 16, ammo: 4, armor: 'air', r: 2.4, turn: 1.5, sight: 40, mk: 'jet', mo: { type: 'raptor2' }, tags: ['air', 'jet'], w: W('sam', 180, 34, .35, { aa: true, ag: false, proj: 'missile' }), w2: W('bomb', 260, 27, .3, { proj: 'missile', splash: 5 }) });
u('c_reaper', 'coalition', 'Reaper', 'Hunter-killer drone', 'Loiters overhead and fires Hellfires. Sees a long way.', { paint: 1, det: 36, link: 1, hp: 220, speed: 16, cost: 1100, time: 14, fly: true, fw: true, alt: 14, armor: 'air', r: 1.8, turn: 1.6, sight: 44, req: 'tech', mk: 'drone', mo: { type: 'reaper2' }, tags: ['air', 'drone'], w: W('missile', 90, 24, 3.2, { proj: 'missile' }) });
u('c_engineer', 'coalition', 'Combat Engineer', 'Support infantry', 'Captures derricks, repairs nearby vehicles, rebuilds bridges and finds hidden charges. Dig in: while standing still, infantry within 6 m take 25% less damage and entrench in 2 s. Field works: lays anti-tank mines and builds sandbag lines, concertina wire and MG nests. Sweep: clears enemy mines, charges, wire and tank traps from an area.', { eng: 1, fort: 6, hp: 140, speed: 5.5, cost: 250, time: 6, armor: 'inf', r: .6, turn: 12, capt: true, det: 16, paint: 1, heal: { r: 7, rate: .02, tag: 'veh' }, mk: 'inf', mo: { kit: 'engineer' }, tags: ['inf'], w: W('bullet', 9, 15, .36, { proj: 'tracer' }) });
u('c_medic', 'coalition', 'Combat Medic', 'Support infantry', 'Unarmed. Heals infantry around them, twice as fast when they are badly hurt, and treats the squad sharing their building or vehicle. Field revive: once every 30 s, a soldier who falls nearby is only down, and the medic gets them back up.', { hp: 120, speed: 5.8, cost: 250, time: 6, armor: 'inf', r: .6, turn: 12, heal: { r: 8, rate: .04, tag: 'inf', triage: 1 }, revive: 12, mk: 'inf', mo: { kit: 'ranger', medic: 1 }, tags: ['inf'] });
u('c_sniper', 'coalition', 'Sniper Team', 'Marksman', 'Long-range rifle that drops infantry in one or two shots. Slow to reload and fragile. Hidden while standing still until it fires. First shot from hiding does double damage. Hits pin infantry (they cannot fire for a moment) and mark the target for datalinked fire.', { hp: 90, speed: 5, cost: 450, time: 9, armor: 'inf', r: .6, turn: 12, sight: 36, ghillie: 1, mk: 'inf', mo: { kit: 'ranger', sniper: 1 }, tags: ['inf'], w: W('bullet', 110, 32, 3.6, { proj: 'tracer' }) });
u('c_guardian', 'coalition', 'Guardian', 'Laser air defense', 'Stryker with a 50 kW laser. Burns down drones and shoots rockets out of the air. Thermal lock: each hit on the same target heats it up, +15% damage per hit up to +60%.', { ramp: 4, hp: 480, speed: 12, cost: 900, time: 12, r: 1.7, pd: { range: 22, reload: 1.1 }, mk: 'ifv', mo: { type: 'guardian2' }, tags: ['veh', 'aa'], w: W('laser', 26, 24, .35, { aa: true, proj: 'beam' }) });
u('c_jammer', 'coalition', 'TLS Jammer', 'Electronic warfare', 'Stryker that jams everything nearby: slower enemy reloads, blinded sensors, drones fall out of the sky. Missile spoofing: guided missiles fired at your vehicles and infantry within 22 m lose lock 30% of the time.', { ecm: 22, hp: 440, speed: 12, cost: 1000, time: 14, r: 1.7, req: 'tech', jam: 22, det: 24, sup: 1, mk: 'ifv', mo: { type: 'tls2' }, tags: ['veh'] });
u('c_leonidas', 'coalition', 'Leonidas', 'Counter-drone escort', 'Stryker with a high-power microwave array. Microwave pulse: every 4 seconds it sweeps a cone that burns out every FPV, Shahed and micro-drone in it. It does nothing to anything else, and each pulse shows the vehicle to the enemy for 9 seconds. Needs a Joint Ops Center.', { hpm: { range: 24, cone: 1.1, every: 4, reveal: 9 }, hp: 440, speed: 12, cost: 1100, time: 15, r: 1.7, req: 'tech', sup: 1, sight: 32, mk: 'ifv', mo: { type: 'leonidas2' }, tags: ['veh'] });
u('c_switch', 'coalition', 'Switchblade', 'Loitering munition', 'Launched with a HIMARS salvo once Replicator is fielded.', { hp: 30, speed: 24, cost: 80, time: 1, fly: true, fw: true, alt: 9, armor: 'air', r: .6, turn: 2.2, auto: 1, life: 45, mk: 'drone', mo: { type: 'switchblade' }, tags: ['air', 'drone'], w: W('kamikaze', 190, 2.4, 1, { splash: 3 }) });
u('c_valor', 'coalition', 'Valor', 'Tiltrotor transport', 'Carries six soldiers, or a Humvee and three soldiers, over any terrain. Fast, but it has no guns and nobody shoots out of it: set them down short of the fight.', { hp: 380, speed: 22, cost: 1000, time: 13, fly: true, alt: 10, armor: 'air', r: 2.5, carry: 6, paint: 1, mk: 'heli', mo: { type: 'valor' }, tags: ['air', 'heli'] });
u('c_gunship', 'coalition', 'Ghostrider', 'Heavy gunship', 'Orbits a target with a 105 mm gun, and turns a 30 mm cannon on light vehicles. Slow, and easy meat for air defense.', { hp: 950, speed: 12, cost: 2200, time: 24, fly: true, fw: true, alt: 15, armor: 'air', r: 3.4, turn: 1.1, sight: 40, req: 'tech', link: 1, mk: 'plane', mo: { type: 'ac130' }, tags: ['air'], w: W('arty', 120, 26, 2.4, { splash: 4, proj: 'shell' }), w2: W('autocannon', 20, 24, .22, { soft: 'light', proj: 'tracer', heavy: 1 }) });
u('c_cargo', 'coalition', 'Globemaster', 'Supply flight', 'Drops a pallet of cash on a Supply Drop Zone. Shoot it down and the money is lost.', { hp: 700, speed: 20, cost: 1200, time: 1, fly: true, fw: true, alt: 15, armor: 'air', r: 3.6, turn: 1, sight: 20, auto: 1, mk: 'plane', mo: { type: 'c17' }, tags: ['air'] });
u('c_mh47g', 'coalition', 'MH-47G Chinook', 'Night raid transport', 'Brings the men of a night raid in and gets them out, with a minigun on either side to cover them. Shoot it down and nobody is picked up.', { hp: 900, speed: 19, cost: 2000, time: 1, fly: true, alt: 7, armor: 'air', r: 3.2, carry: 14, ropes: 1, crew: { dmg: 6, range: 15, cover: 1 }, sight: 26, auto: 1, mk: 'heli', mo: { type: 'mh47g' }, tags: ['air', 'heli'] });
u('c_tanker', 'coalition', 'KC-46', 'Tanker', 'Comes in from the edge of the map and circles where you called it. Aircraft that need ammunition or repairs line up behind it, three at a time, and go back to work. Unarmed, big and slow.', { hp: 900, speed: 22, cost: 2000, time: 1, fly: true, fw: true, alt: 24, armor: 'air', r: 4.4, turn: .8, sight: 30, mk: 'plane', mo: { type: 'kc46' }, tags: ['air'] });
u('c_cca', 'coalition', 'Fury', 'Autonomous wingman', 'Uncrewed stealth jet that flies its own sorties. Covers your base until you paint a zone: Escort guards your army, Raid hunts haulers, power and artillery.', { hp: 360, speed: 36, cost: 1200, time: 15, fly: true, fw: true, jet: true, alt: 15, ammo: 4, armor: 'air', r: 2, turn: 1.6, sight: 36, req: 'tech', stealth: 1, auton: ['escort', 'raid', 'strike'], bw: 1, mk: 'jet', mo: { type: 'fury2' }, tags: ['air', 'jet', 'drone'], w: W('sam', 150, 32, .35, { aa: true, ag: false, proj: 'missile' }), w2: W('bomb', 220, 26, .3, { proj: 'missile', splash: 4.5 }) });
u('c_altius', 'coalition', 'Altius', 'Autonomous hunter', 'Tube-launched drone that orbits a zone on its own, marks high-value targets for datalink and dives on supply haulers.', { hp: 170, speed: 15, cost: 900, time: 12, fly: true, fw: true, alt: 12, armor: 'air', r: 1.2, turn: 1.8, sight: 42, paint: 1, det: 30, req: 'tech', auton: ['hunt', 'escort', 'strike'], bw: 1, mk: 'drone', mo: { type: 'altius2' }, tags: ['air', 'drone'], w: W('missile', 70, 20, 4.2, { proj: 'missile' }) });
u('c_f35', 'coalition', 'Lightning', 'Autonomous strike fighter', 'F-35A that hunts air defenses and gun positions by itself: it picks the site with the least cover, fires, flies home to rearm and goes out again, and scouts enemy bases when it knows of no target. Two AARGM-ER missiles a sortie from internal bays, never more. Stealth: cannot be seen or shot at until it fires, then shows for 4 s, unless a detector or radar is tracking it. Needs a Comms Relay.', { req: 'relay', hp: 420, speed: 36, cost: 2800, time: 28, fly: true, fw: true, jet: true, alt: 16, ammo: 2, bay: 1, armor: 'air', r: 2.4, turn: 1.5, sight: 44, stealth: 1, show: 4, sead: 1, auton: ['dead', 'sead'], bw: 2, mk: 'jet', mo: { type: 'f35a2' }, tags: ['air', 'jet'], w: W('bomb', 1000, 30, .5, { proj: 'missile', splash: 5 }) });

/* ---- China (internal key: meridian) ---- */
u('m_dozer', 'meridian', 'Dozer', 'Builder', 'Constructs and repairs buildings, and rebuilds bridges.', { hp: 360, speed: 7, cost: 500, time: 9, role: 'builder', mk: 'dozer', mo: { type: 'gcz112' }, tags: ['veh'] });
u('m_truck', 'meridian', 'Shaanxi SX2190', 'Supply truck', 'Six-wheel hauler. Big loads, slow turnaround.', { hp: 340, speed: 12, cost: 500, time: 8, role: 'hauler', cap: 120, r: 1.7, mk: 'truck', mo: { type: 'sx2190b' }, tags: ['veh'] });
u('m_conscript', 'meridian', 'Conscript', 'Rifle infantry', 'Cheap and plentiful. Can capture oil derricks and, slowly, rebuild bridges. Last stand: below 35% health, fires 40% faster and takes 20% less damage.', { span: .15, last: 1, hp: 112, speed: 5.5, cost: 130, time: 4, armor: 'inf', r: .6, turn: 12, capt: true, mk: 'inf', mo: { kit: 'conscript' }, tags: ['inf'], w: W('bullet', 10, 16, .38, { proj: 'tracer' }) });
u('m_kornet', 'meridian', 'HJ-12 Team', 'Anti-tank infantry', 'Fire-and-forget Red Arrow missiles. Also engages aircraft. Tandem warhead: ignores active protection, and the crew of any vehicle it hits is shocked and cannot fire for 1.5 s.', { hp: 110, speed: 5, cost: 240, time: 6, armor: 'inf', r: .6, turn: 12, mk: 'inf', mo: { kit: 'conscript', launcher: 1 }, tags: ['inf', 'at'], w: W('missile', 62, 22, 2.7, { tandem: 1, shock: 1.5, aa: true, proj: 'missile' }) });
u('m_btr', 'meridian', 'ZBL-08', 'Armored personnel carrier', 'Type 08 eight-wheeler and a heavy machine gun. Fast flanker that spots hidden units. Firing ports: four infantry can ride inside and fire out.', { ride: 4, det: 18, hp: 400, speed: 13.5, cost: 450, time: 8, r: 1.6, mk: 'ifv', mo: { type: 'zbl08a' }, tags: ['veh', 'ifv'], w: W('autocannon', 15, 19, .26, { aa: true, proj: 'tracer' }) });
u('m_tunguska', 'meridian', 'PGL-625', 'Air defense vehicle', 'Six-barrel 25 mm gun with short-range missiles. Also chews up infantry. Proximity fuze: shells burst near aircraft and also hit other aircraft within 6 m.', { hp: 420, speed: 10, cost: 800, time: 11, r: 1.6, mk: 'ifv', mo: { type: 'pgl625a' }, tags: ['veh', 'aa', 'line'], w: W('autocannon', 20, 26, .2, { aa: true, proj: 'tracer', heavy: 1, prox: 6 }) });
u('m_t90', 'meridian', 'Type 96B', 'Main battle tank', 'Solid and affordable. Best fielded in numbers. High-explosive shells cut down infantry, also inside a building. Reactive armor: FY-4 tiles stop 75% of the first missile or rocket every 12 s (top-attack and tandem warheads get through).', { era: 12, hp: 690, speed: 9.5, cost: 700, time: 11, armor: 'heavy', r: 1.8, mk: 'tank', mo: { type: 'ztz96b' }, tags: ['veh', 'tank', 'line'], w: W('cannon', 78, 21, 2.2, { proj: 'shell', splash: 1.8, vsInf: 2.2, flush: 1 }) });
u('m_msta', 'meridian', 'PLZ-05', 'Self-propelled howitzer', '155 mm gun with a 52-calibre barrel and an autoloader. Suppression: infantry caught in the blast is pinned and cannot fire for 2 s.', { link: 1, hp: 400, speed: 7, cost: 1100, time: 15, r: 1.8, mk: 'spg', mo: { type: 'plz05a' }, tags: ['veh', 'arty'], w: W('arty', 170, 48, 6, { splash: 5.5, minRange: 12, proj: 'arc', pin: 2 }) });
u('m_armata', 'meridian', 'Type 100', 'Heavy tank', 'Fourth-generation tank: crew in the hull, sensor fusion, a big gun. Slow and very hard to kill. Active protection: the built-in GL-6 system shoots down one missile or drone every 10 s.', { aps: 10, hp: 1500, speed: 6.5, cost: 1500, time: 24, armor: 'heavy', r: 2.2, req: 'tech', mk: 'tank', mo: { type: 'ztz100a' }, tags: ['veh', 'tank', 'line'], w: W('cannon', 170, 23, 2.6, { proj: 'shell', splash: 2 }) });
u('m_phl', 'meridian', 'PHL-16', 'Guided rocket launcher', 'Eight 370 mm guided rockets from two sealed pods, at the longest range of any launcher. Fire Dragon: inertial guidance ignores GPS spoofing, so a Jammer Van cannot scatter its rockets. Needs a Design Bureau.', { igps: 1, link: 1, hp: 340, speed: 10, cost: 1500, time: 18, r: 2.1, req: 'tech', mk: 'truck', mo: { type: 'phl16b' }, tags: ['veh', 'arty'], w: W('rocket', 105, 60, 11, { splash: 4.5, minRange: 14, burst: 8, burstGap: .3, spread: 2.5, proj: 'rocket' }) });
u('m_smerch', 'meridian', 'PCH-191', 'Heavy rocket launcher', 'Two pods of 300 mm rockets flatten an area. Saturation: too many rockets to stop, point defenses cannot shoot them down.', { link: 1, hp: 380, speed: 8, cost: 1900, time: 22, r: 2.1, req: 'tech', mk: 'truck', mo: { type: 'pch191b' }, tags: ['veh', 'arty'], w: W('rocket', 85, 56, 14, { splash: 6, minRange: 16, burst: 12, burstGap: .22, spread: 9, proj: 'rocket', nopd: 1 }) });
u('m_hind', 'meridian', 'Z-10', 'Attack helicopter', 'Armored attack helicopter. Rocket pods for everything on the ground and a 23 mm nose gun for helicopters and drones.', { hp: 620, speed: 13, cost: 1300, time: 16, fly: true, alt: 10, armor: 'air', r: 2.4, mk: 'heli', mo: { type: 'z10b' }, tags: ['air', 'heli'], w: W('rocket', 45, 20, .9, { proj: 'rocket', splash: 3 }), w2: W('autocannon', 12, 17, .22, { aa: true, proj: 'tracer' }) });
u('m_flanker', 'meridian', 'J-16', 'Multirole fighter', 'Heavy twin-engine Flanker derivative. Six bombs or missiles a sortie.', { hp: 460, speed: 34, cost: 1500, time: 18, fly: true, fw: true, jet: true, alt: 16, ammo: 6, armor: 'air', r: 2.6, turn: 1.3, sight: 38, mk: 'jet', mo: { type: 'j16b' }, tags: ['air', 'jet'], w: W('sam', 130, 30, .35, { aa: true, ag: false, proj: 'missile' }), w2: W('bomb', 210, 26, .28, { proj: 'missile', splash: 5.5 }) });
u('m_hacker', 'meridian', 'Cyber Specialist', 'Support infantry', 'Earns steady income while standing still. Shuts down a vehicle or building at range. Siphon: shutting down an enemy building also drains up to $200 from its owner. Takeover: it holds the link on a building it has shut down, and after 14 s in range the building changes sides; several specialists work faster. Headquarters, air bases and strategic buildings cannot be taken, and the link breaks if the specialist moves off, is stunned or dies. Subversion: now and then an enemy unit within 12 m defects to you, cheap ones sooner.', { hack: 14, subv: { r: 12, p: .005 }, show: 5, hp: 90, speed: 5, cost: 400, time: 8, armor: 'inf', r: .6, turn: 12, req: 'cyber', income: 14, sup: 1, mk: 'inf', mo: { kit: 'hacker' }, tags: ['inf', 'cyber'], w: W('emp', 0, 22, 26, { steal: 200, stun: 10, proj: 'pulse' }) });
u('m_medic', 'meridian', 'Field Medic', 'Support infantry', 'Unarmed. Heals infantry around them, twice as fast when they are badly hurt, and treats the squad sharing their building or vehicle. Field revive: once every 30 s, a soldier who falls nearby is only down, and the medic gets them back up.', { hp: 95, speed: 5.5, cost: 200, time: 5, armor: 'inf', r: .6, turn: 12, heal: { r: 8, rate: .035, tag: 'inf', triage: 1 }, revive: 12, mk: 'inf', mo: { kit: 'conscript', medic: 1 }, tags: ['inf'] });
u('m_sniper', 'meridian', 'Marksman', 'Marksman', 'Long-range rifle that picks off infantry. Slow to reload and fragile. Hidden while standing still until it fires. First shot from hiding does double damage. Hits pin infantry (they cannot fire for a moment) and mark the target for datalinked fire.', { hp: 85, speed: 5, cost: 380, time: 8, armor: 'inf', r: .6, turn: 12, sight: 35, ghillie: 1, mk: 'inf', mo: { kit: 'conscript', sniper: 1 }, tags: ['inf'], w: W('bullet', 100, 31, 3.8, { proj: 'tracer' }) });
u('m_command', 'meridian', 'Command Track', 'Command vehicle', 'ZBD-04A with a mast radar. Nearby units fire faster and take less damage. Detects hidden units. Fire direction: marks everything it sees, so PLZ-05 and PCH-191 fire hits it 20% harder from 20% farther.', { paint: 1, hp: 560, speed: 10.5, cost: 900, time: 12, r: 1.7, aura: 16, det: 24, mk: 'ifv', mo: { type: 'zbd04d' }, tags: ['veh', 'ifv'], w: W('autocannon', 16, 19, .3, { aa: true, proj: 'tracer', heavy: 1 }) });
u('m_brem', 'meridian', 'Type 654 ARV', 'Recovery vehicle', 'Repairs vehicles around it and hauls wrecks back for scrap value. Rebuilds bridges, though slower than a Dozer. Triage: badly damaged vehicles repair twice as fast.', { span: .65, hp: 620, speed: 9, cost: 700, time: 10, armor: 'heavy', r: 1.8, heal: { r: 9, rate: .025, tag: 'veh', triage: 1 }, salv: 1, sup: 1, mk: 'ifv', mo: { type: 'arv654' }, tags: ['veh'] });
u('m_wingloong', 'meridian', 'Wing Loong', 'Strike drone', 'Cheap armed drone built in numbers. Overwhelms air defense in packs.', { hp: 150, speed: 15, cost: 700, time: 9, fly: true, fw: true, alt: 13, armor: 'air', r: 1.7, turn: 1.6, sight: 36, mk: 'drone', mo: { type: 'wingloong2' }, tags: ['air', 'drone'], w: W('missile', 62, 22, 3.6, { proj: 'missile' }) });
u('m_j20', 'meridian', 'J-20', 'Stealth interceptor', 'Hunts aircraft. Invisible until it fires. Cannot attack ground targets.', { hp: 400, speed: 40, cost: 1700, time: 19, fly: true, fw: true, jet: true, alt: 16, ammo: 6, armor: 'air', r: 2.6, turn: 1.5, sight: 42, req: 'tech', stealth: 1, mk: 'jet', mo: { type: 'j20b' }, tags: ['air', 'jet'], w: W('sam', 190, 36, .35, { aa: true, ag: false, proj: 'missile' }) });
u('m_wolf', 'meridian', 'Robot Wolf', 'Autonomous ground robot', 'Armed quadruped that runs in packs. Paint a zone and the pack raids haulers or guards your column by itself.', { hp: 170, speed: 14, cost: 450, time: 6, r: .9, turn: 9, sight: 30, req: 'wolfbay', auton: ['raid', 'escort'], bw: 1, mk: 'car', mo: { type: 'wolf191' }, tags: ['veh', 'bot'], w: W('bullet', 11, 16, .22, { aa: true, proj: 'tracer' }) });
u('m_hive', 'meridian', 'Jiu Tian', 'Drone carrier', 'Flying mothership. Orbits a zone and keeps launching micro-drones at whatever it can see. Needs a Robotics Bay.', { hp: 900, speed: 11, cost: 3000, time: 30, fly: true, fw: true, alt: 17, armor: 'air', r: 3.6, turn: 1, sight: 44, req: 'wolfbay', auton: ['swarm', 'strike'], bw: 3, hive: { id: 'm_micro', every: 3.5, max: 8 }, mk: 'plane', mo: { type: 'jiutian2' }, tags: ['air'] });
u('m_micro', 'meridian', 'Micro Drone', 'Swarm munition', 'Launched by the Jiu Tian. Small warhead, but there is always another one.', { hp: 25, speed: 20, cost: 60, time: 1, fly: true, alt: 6, armor: 'air', r: .6, auto: 1, mk: 'drone', mo: { type: 'swarm4' }, tags: ['air', 'drone'], w: W('kamikaze', 100, 2.2, 1, { splash: 2.5, aa: true }) });

/* ---- Ashfall Front (internal key: ashfall) ---- */
u('a_worker', 'ashfall', 'Worker', 'Builder', 'Builds and repairs by hand, bridges too. Cheap, fragile.', { hp: 90, speed: 6, cost: 200, time: 5, role: 'builder', armor: 'inf', r: .6, turn: 12, mk: 'inf', mo: { kit: 'worker' }, tags: ['inf'] });
u('a_pickup', 'ashfall', 'Pickup', 'Supply hauler', 'Battered pickup that carries scrap to market.', { hp: 200, speed: 14, cost: 380, time: 6, role: 'hauler', cap: 72, mk: 'car', mo: { type: 'pickup2' }, tags: ['veh'] });
u('a_militia', 'ashfall', 'Militia', 'Rifle infantry', 'The cheapest gun in the game. Can capture oil derricks and, slowly, rebuild bridges. Scavenge: each enemy soldier killed adds 10% damage, up to three times.', { span: .15, scav: 1, hp: 95, speed: 6.2, cost: 110, time: 3.5, armor: 'inf', r: .6, turn: 12, capt: true, mk: 'inf', mo: { kit: 'militia' }, tags: ['inf'], w: W('bullet', 9, 15, .4, { proj: 'tracer' }) });
u('a_rpg', 'ashfall', 'RPG Team', 'Anti-tank infantry', 'Unguided rockets. Dangerous in a crowd. Incendiary: vehicles it hits burn for 4 s.', { hp: 95, speed: 5.8, cost: 210, time: 5, armor: 'inf', r: .6, turn: 12, mk: 'inf', mo: { kit: 'militia', launcher: 2 }, tags: ['inf', 'at'], w: W('missile', 60, 19, 2.3, { burn: 4, aa: true, proj: 'rocket' }) });
u('a_technical', 'ashfall', 'Technical', 'Gun truck', 'Pickup with a heavy machine gun bolted to the bed. Very fast. Gun bed: two fighters can ride in the back and fire out.', { ride: 2, salv: 1, hp: 260, speed: 17, cost: 340, time: 7, sight: 32, mk: 'car', mo: { type: 'technical2' }, tags: ['veh'], w: W('bullet', 14, 18, .2, { aa: true, proj: 'tracer' }) });
u('a_flak', 'ashfall', 'Flak Truck', 'Mobile air defense', 'ZU-23 twin autocannon on a flatbed. Hits air and ground. Ground mode: the ZU-23 does 30% more damage to infantry.', { salv: 1, hp: 260, speed: 13, cost: 600, time: 9, mk: 'car', mo: { type: 'flak2' }, tags: ['veh', 'aa'], w: W('autocannon', 17, 25, .18, { aa: true, proj: 'tracer', heavy: 1, vsInf: 1.3 }) });
u('a_t55', 'ashfall', 'T-55', 'Medium tank', 'Cold War relic, welded back together. Cheap armor. Hull down: after 3 s standing still, takes 20% less damage and shoots 10% farther.', { hull: 1, salv: 1, hp: 470, speed: 9.5, cost: 520, time: 9, armor: 'heavy', r: 1.7, mk: 'tank', mo: { type: 't55b' }, tags: ['veh', 'tank'], w: W('cannon', 60, 20, 2.3, { proj: 'shell' }) });
u('a_grad', 'ashfall', 'Grad', 'Rocket truck', 'Forty-tube launcher on a truck. Hit and run. Shoot and scoot: after a salvo it drives 40% faster for 8 s and counter-battery radar cannot track it.', { scoot: 8, salv: 1, hp: 240, speed: 12, cost: 900, time: 12, r: 1.8, mk: 'truck', mo: { type: 'grad2' }, tags: ['veh', 'arty'], w: W('rocket', 48, 44, 8, { splash: 4.5, minRange: 10, burst: 10, burstGap: .16, spread: 8, proj: 'rocket' }) });
u('a_scud', 'ashfall', 'Scud Launcher', 'Ballistic missile', 'One huge warhead at extreme range. Needs a Black Market. Fuel fire: the impact leaves a crater burning for 12 s.', { hp: 300, speed: 7.5, cost: 1500, time: 20, r: 2.1, req: 'market', salv: 1, mk: 'truck', mo: { type: 'scud2' }, tags: ['veh', 'arty'], w: W('arty', 520, 72, 16, { splash: 9, minRange: 20, proj: 'scud', burn: [7, 30, 12] }) });
u('a_fpv', 'ashfall', 'FPV Drone', 'Kamikaze drone', 'Flies into one target and explodes. One use.', { hp: 40, speed: 21, cost: 250, time: 6, fly: true, alt: 6, armor: 'air', r: .8, mk: 'drone', mo: { type: 'fpv2' }, tags: ['air', 'drone'], w: W('kamikaze', 230, 2.4, 1, { splash: 3.5, aa: true }) });
u('a_shahed', 'ashfall', 'Shahed', 'Loitering munition', 'Long-range flying bomb. Devastating against buildings.', { hp: 70, speed: 17, cost: 500, time: 9, fly: true, fw: true, alt: 11, armor: 'air', r: 1.2, turn: 1.8, mk: 'drone', mo: { type: 'shahed2' }, tags: ['air', 'drone'], w: W('kamikaze', 420, 2.6, 1, { splash: 6, bldBonus: 1.8 }) });
u('a_mortar', 'ashfall', 'Mortar Team', 'Light artillery', 'Lobs shells over walls. The cheapest answer to a static defense. Flare rounds: every shell lights up its landing spot for 8 s.', { hp: 80, speed: 5, cost: 180, time: 5, armor: 'inf', r: .8, turn: 12, mk: 'inf', mo: { kit: 'militia', mortar: 1 }, tags: ['inf', 'arty'], w: W('arty', 52, 34, 4.2, { flare: 10, splash: 3.5, minRange: 8, proj: 'arc' }) });
u('a_saboteur', 'ashfall', 'Saboteur', 'Infiltrator', 'Unseen until detected. Plants a charge that wrecks a building and knocks it offline. Dead man’s switch: if killed, its charge goes off where it falls.', { dms: { type: 'arty', dmg: 160, splash: 4.5 }, hp: 90, speed: 6.5, cost: 450, time: 9, armor: 'inf', r: .6, turn: 12, req: 'market', stealth: 1, mk: 'inf', mo: { kit: 'saboteur' }, tags: ['inf'], w: W('charge', 900, 5.5, 22, { stun: 20, proj: 'plant' }) });
u('a_sapper', 'ashfall', 'Sapper', 'Tunnel charge', 'Unseen until detected. Digs a charge in under a building from 30 m away: six seconds after it starts, the charge goes off beneath the foundations where no point defense can reach it. Half again as much damage to power plants. Kill the sapper before the dig is done and nothing happens. Needs a Black Market.', { hp: 90, speed: 6, cost: 600, time: 11, armor: 'inf', r: .6, turn: 12, req: 'market', stealth: 1, mk: 'inf', mo: { kit: 'saboteur', sapper: 1 }, tags: ['inf'], w: W('charge', 1300, 30, 26, { stun: 6, proj: 'tunnel', dig: 6 }) });
u('a_medic', 'ashfall', 'Medic', 'Support infantry', 'Unarmed. Heals fighters around them, twice as fast when they are badly hurt, and treats the ones sharing their building or truck. Field revive: once every 30 s, a fighter who falls nearby is only down, and the medic gets them back up.', { hp: 80, speed: 6.2, cost: 150, time: 4, armor: 'inf', r: .6, turn: 12, heal: { r: 7, rate: .035, tag: 'inf', triage: 1 }, revive: 12, mk: 'inf', mo: { kit: 'militia', medic: 1 }, tags: ['inf'] });
u('a_sniper', 'ashfall', 'Sharpshooter', 'Marksman', 'Old long rifle with a good scope. Picks off infantry from range, then melts back into cover. Hidden while standing still until it fires. First shot from hiding does double damage. Hits pin infantry (they cannot fire for a moment) and mark the target for datalinked fire.', { hp: 70, speed: 5.8, cost: 320, time: 7, armor: 'inf', r: .6, turn: 12, sight: 34, ghillie: 1, mk: 'inf', mo: { kit: 'militia', sniper: 1 }, tags: ['inf'], w: W('bullet', 95, 30, 3.4, { proj: 'tracer' }) });
u('a_quad', 'ashfall', 'Quad Bike', 'Scout', 'Very fast, very cheap. Picks up scrap and sees a long way. Full throttle: at speed, direct fire does 40% less damage to it.', { evade: 1, hp: 110, speed: 21, cost: 200, time: 4, r: 1, sight: 36, det: 24, salv: 1, mk: 'car', mo: { type: 'quad' }, tags: ['veh'], w: W('bullet', 8, 15, .3, { proj: 'tracer' }) });
u('a_breacher', 'ashfall', 'Breacher', 'Remote bomb truck', 'Radio-driven armored truck packed with explosives. One use. Shockwave: the blast knocks buildings offline for 8 s and stuns vehicles.', { hp: 320, speed: 13, cost: 550, time: 8, r: 1.7, mk: 'truck', mo: { type: 'breacher' }, tags: ['veh'], w: W('kamikaze', 650, 3, 1, { splash: 6.5, bldBonus: 1.5, stun: 8 }) });
u('a_vbied', 'ashfall', 'Car Bomb', 'Disguised bomb', 'A supply pickup with the bed full of explosives. One use. Disguise: enemy gunners take it for a hauler and hold fire until it is within 9 m, unless a spotter has marked it or you order them to shoot. Needs a Black Market.', { disg: 9, hp: 200, speed: 15, cost: 500, time: 8, req: 'market', mk: 'car', mo: { type: 'vbied2' }, tags: ['veh'], w: W('kamikaze', 560, 3, 1, { splash: 6, bldBonus: 1.4 }) });
u('a_van', 'ashfall', 'Jammer Van', 'Concealment', 'Hides friendly units around it from everything except detectors, and breaks the control link of enemy autonomous units nearby. GPS spoofing: enemy artillery aimed at your ground units within 12 m scatters wide, and they cannot be marked for datalinked fire.', { gps: 12, hp: 220, speed: 13, cost: 700, time: 10, r: 1.5, req: 'market', cloak: 12, spoof: 16, sup: 1, mk: 'car', mo: { type: 'van2' }, tags: ['veh'] });

u('a_wave', 'ashfall', 'Shahed', 'Swarm munition', 'Launched in a wave by the Swarm Foundry.', { hp: 60, speed: 18, cost: 150, time: 1, fly: true, fw: true, alt: 11, armor: 'air', r: 1.2, turn: 1.8, auto: 1, life: 100, mk: 'drone', mo: { type: 'shahed2' }, tags: ['air', 'drone'], w: W('kamikaze', 380, 2.6, 1, { splash: 5, bldBonus: 1.5, burn: [5, 26, 12] }) });

/* ---- United Kingdom (key: uk) ---- British Army, Royal Marines and RAF. A small professional force: every unit arrives a Veteran. */
u('b_terrier', 'uk', 'Terrier', 'Builder', 'Constructs and repairs buildings, and rebuilds bridges. Armoured engineer digger with a front bucket and an excavator arm.', { hp: 380, speed: 7.5, cost: 600, time: 9, role: 'builder', mk: 'dozer', mo: { type: 'terrier' }, tags: ['veh'] });
u('b_man', 'uk', 'MAN SV', 'Supply truck', 'Support Vehicle 6x6 cargo truck with a crane on the bed. Carries big loads.', { hp: 360, speed: 12.5, cost: 550, time: 8, role: 'hauler', cap: 110, r: 1.7, mk: 'truck', mo: { type: 'mansv' }, tags: ['veh'] });
u('b_rifle', 'uk', 'Rifle Section', 'Rifle infantry', 'Professional riflemen with L85A3 rifles and an underslung grenade launcher. Can capture oil derricks. Fire and manoeuvre: every 14 s, lobs a 40 mm grenade at nearby enemy infantry or into an enemy-held building, flushing the garrison.', { nade: 1, hp: 130, speed: 5.5, cost: 180, time: 5, armor: 'inf', r: .6, turn: 12, capt: true, mk: 'inf', mo: { kit: 'tommy' }, tags: ['inf'], w: W('bullet', 12, 17, .34, { proj: 'tracer' }) });
u('b_nlaw', 'uk', 'NLAW Team', 'Anti-tank infantry', 'Next-generation light anti-tank weapon. Predicted line of sight and an overfly-top-attack warhead: +40% damage against heavy armor. Short range, fast to reload.', { hp: 120, speed: 5.2, cost: 260, time: 6, armor: 'inf', r: .6, turn: 12, mk: 'inf', mo: { kit: 'tommy', launcher: 1 }, tags: ['inf', 'at'], w: W('missile', 66, 19, 2.2, { top: 1.4, proj: 'missile' }) });
u('b_sapper', 'uk', 'Royal Engineer', 'Support infantry', 'Captures derricks, repairs nearby vehicles, rebuilds bridges and finds hidden charges. Dig in: while standing still, infantry within 6 m take 25% less damage and entrench in 2 s. Field works: lays bar mines and builds HESCO lines, razor wire and GPMG nests. Sweep: clears enemy mines, charges, wire and tank traps from an area.', { eng: 1, fort: 6, hp: 140, speed: 5.5, cost: 250, time: 6, armor: 'inf', r: .6, turn: 12, capt: true, det: 16, heal: { r: 7, rate: .02, tag: 'veh' }, mk: 'inf', mo: { kit: 'tommy' }, tags: ['inf'], w: W('bullet', 9, 15, .36, { proj: 'tracer' }) });
u('b_medic', 'uk', 'Combat Medical Technician', 'Support infantry', 'Unarmed. Heals infantry around them, twice as fast when they are badly hurt, and treats the squad sharing their building or vehicle. Field revive: once every 30 s, a soldier who falls nearby is only down, and the medic gets them back up.', { hp: 120, speed: 5.8, cost: 250, time: 6, armor: 'inf', r: .6, turn: 12, heal: { r: 8, rate: .04, tag: 'inf', triage: 1 }, revive: 12, mk: 'inf', mo: { kit: 'tommy', medic: 1 }, tags: ['inf'] });
u('b_sniper', 'uk', 'Sniper Pair', 'Marksman', 'L115A3 long-range rifle: the longest reach of any sniper on the field. Hidden while standing still until it fires. First shot from hiding does double damage. Hits pin infantry (they cannot fire for a moment) and mark the target for datalinked fire.', { hp: 90, speed: 5, cost: 450, time: 9, armor: 'inf', r: .6, turn: 12, sight: 38, ghillie: 1, mk: 'inf', mo: { kit: 'tommy', sniper: 1 }, tags: ['inf'], w: W('bullet', 115, 34, 3.8, { proj: 'tracer' }) });
u('b_sas', 'uk', 'SAS Patrol', 'Special forces', 'Special Air Service four-man patrol. Can capture oil derricks. Infiltration: hidden from enemies more than 12 m away, moving or not, until 3 s after they fire. Unseen, they hold their fire until you order an attack. Direct action: +50% damage to haulers, builders, artillery and support units, and captures derricks twice as fast. Laser designator: marks what it shoots for datalinked fire.', { infil: 12, raid: 1.5, nade: 1, paint: 1, hp: 190, speed: 5.8, cost: 400, time: 8, sight: 32, armor: 'inf', r: .6, turn: 12, capt: true, mk: 'inf', mo: { kit: 'sas' }, tags: ['inf'], w: W('bullet', 18, 18, .3, { proj: 'tracer' }) });
u('b_jackal', 'uk', 'Jackal', 'Patrol vehicle', 'Open-topped MWMIK with a heavy machine gun and a GPMG. Very fast, sees a long way and spots for artillery. Long-range patrol: at speed, direct fire does 40% less damage to it.', { evade: 1, paint: 1, det: 28, hp: 290, speed: 17, cost: 450, time: 7, sight: 38, r: 1.5, mk: 'car', mo: { type: 'jackal2' }, tags: ['veh'], w: W('bullet', 15, 19, .18, { aa: true, proj: 'tracer' }) });
u('b_stormer', 'uk', 'Stormer HVM', 'Mobile air defense', 'Tracked launcher firing Starstreak in pairs: laser-guided darts at Mach 3 that flares cannot decoy. Hits aircraft hard. Cannot engage ground targets.', { hp: 320, speed: 12, cost: 750, time: 10, r: 1.5, mk: 'ifv', mo: { type: 'stormer2' }, tags: ['veh', 'aa'], w: W('sam', 68, 30, 1.1, { aa: true, ag: false, proj: 'missile', burst: 2, burstGap: .2, noflare: 1 }) });
u('b_ajax', 'uk', 'Ajax', 'Recon vehicle', 'Tracked reconnaissance vehicle with a 40 mm cased-telescoped cannon. Detects hidden units and marks everything it sees for datalinked fire.', { paint: 1, det: 26, hp: 540, speed: 11, cost: 850, time: 11, sight: 40, r: 1.7, mk: 'ifv', mo: { type: 'ajax2' }, tags: ['veh', 'ifv'], w: W('autocannon', 30, 21, .5, { aa: true, proj: 'tracer', heavy: 1 }) });
u('b_warrior', 'uk', 'Warrior', 'Infantry fighting vehicle', 'Tracked IFV with a 30 mm RARDEN cannon. Firing from the back: four infantry can ride inside and fire out.', { ride: 4, smoke: 1, hp: 560, speed: 10.5, cost: 750, time: 11, r: 1.7, mk: 'ifv', mo: { type: 'warrior2' }, tags: ['veh', 'ifv'], w: W('autocannon', 24, 20, .34, { aa: true, proj: 'tracer', heavy: 1 }) });
u('b_challenger', 'uk', 'Challenger 3', 'Main battle tank', 'Heavily armored, with a new 120 mm smoothbore. Dorchester armor: tank shells and missiles that hit it from the front do 20% less damage. Trophy active protection: shoots down one missile or drone every 12 s.', { front: 1, aps: 12, hp: 980, speed: 8.5, cost: 1100, time: 15, armor: 'heavy', r: 2, mk: 'tank', mo: { type: 'challenger3' }, tags: ['veh', 'tank'], w: W('cannon', 108, 23, 2.1, { proj: 'shell' }) });
u('b_archer', 'uk', 'Archer', 'Self-propelled howitzer', 'Wheeled 155 mm gun with a fully automatic loader. Fires a salvo and is gone before the reply lands. Shoot and scoot: after firing it drives 40% faster for 8 s and counter-battery radar cannot track it. Needs a Dstl Laboratory.', { scoot: 8, link: 1, req: 'tech', hp: 360, speed: 11, cost: 1250, time: 15, r: 1.9, mk: 'truck', mo: { type: 'archer2' }, tags: ['veh', 'arty'], w: W('arty', 95, 50, 7, { splash: 5, minRange: 12, burst: 3, burstGap: .7, proj: 'arc' }) });
u('b_mlrs', 'uk', 'M270 MLRS', 'Rocket artillery', 'Tracked launcher with eight GMLRS guided rockets. Guided salvo: the rockets spread across every enemy near the target, one each in turn. Needs a Dstl Laboratory.', { split: 1, link: 1, swb: { up: 'u_b_2040', id: 'c_switch', n: 2 }, req: 'tech', hp: 360, speed: 9.5, cost: 1800, time: 20, r: 1.9, mk: 'spg', mo: { type: 'mlrs2' }, tags: ['veh', 'arty'], w: W('rocket', 90, 58, 12, { splash: 5, minRange: 14, burst: 8, burstGap: .26, proj: 'rocket' }) });
u('b_dragonfire', 'uk', 'DragonFire', 'Laser air defense', 'Truck-mounted laser directed-energy weapon. Burns drones out of the sky and shoots down rockets, shells and mortar rounds. Costs pennies a shot. Thermal lock: each hit on the same target heats it up, +15% damage per hit up to +60%. Needs a Dstl Laboratory.', { ramp: 4, req: 'tech', hp: 420, speed: 11, cost: 1000, time: 13, r: 1.8, pd: { range: 24, reload: 1 }, pdUp: { up: 'u_b_beam', range: 31, reload: .5 }, mk: 'truck', mo: { type: 'dragonfire2' }, tags: ['veh', 'aa', 'laser'], w: W('laser', 28, 26, .35, { aa: true, proj: 'beam' }) });
u('b_wildcat', 'uk', 'Wildcat', 'Light attack helicopter', 'Fast scout helicopter carrying Martlet lightweight missiles that hit drones, helicopters and light vehicles. Sees far and detects hidden units.', { det: 26, paint: 1, hp: 320, speed: 18, cost: 900, time: 12, fly: true, alt: 10, armor: 'air', r: 1.9, sight: 40, mk: 'heli', mo: { type: 'wildcat2' }, tags: ['air', 'heli'], w: W('missile', 40, 22, 1.2, { aa: true, proj: 'missile' }) });
u('b_apache', 'uk', 'Apache AH-64E', 'Attack helicopter', 'Army Air Corps Apache with Longbow radar. Hellfire missiles for tanks and a 30 mm chain gun for infantry.', { link: 1, hp: 440, speed: 15, cost: 1450, time: 16, fly: true, alt: 10, armor: 'air', r: 2.2, mk: 'heli', mo: { type: 'ah64uk' }, tags: ['air', 'heli'], w: W('missile', 82, 23, 1.8, { proj: 'missile' }), w2: W('autocannon', 14, 18, .25, { aa: true, soft: 'inf', proj: 'tracer' }) });
u('b_typhoon', 'uk', 'Typhoon', 'Multirole fighter', 'Delta-wing RAF fighter. Meteor missiles for air combat, Brimstone missiles against vehicles. Rearms at an airfield.', { link: 1, hp: 420, speed: 38, cost: 1600, time: 18, fly: true, fw: true, jet: true, alt: 16, ammo: 6, armor: 'air', r: 2.4, turn: 1.6, sight: 40, mk: 'jet', mo: { type: 'typhoon2' }, tags: ['air', 'jet'], w: W('sam', 170, 36, .35, { aa: true, ag: false, proj: 'missile' }), w2: W('missile', 120, 26, .3, { proj: 'missile', splash: 2.5 }) });
u('b_f35b', 'uk', 'F-35B', 'Stealth strike fighter', 'Short-takeoff stealth jet flown by the RAF and Fleet Air Arm. Paveway IV guided bombs from internal bays. Stealth: cannot be seen or shot at until it fires, then shows for 4 s, unless a detector or radar is tracking it. Needs a Dstl Laboratory.', { req: 'tech', link: 1, stealth: 1, show: 4, bay: 1, hp: 400, speed: 35, cost: 1850, time: 20, fly: true, fw: true, jet: true, alt: 16, ammo: 4, armor: 'air', r: 2.4, turn: 1.5, sight: 42, mk: 'jet', mo: { type: 'f35b2' }, tags: ['air', 'jet'], w: W('sam', 150, 32, .35, { aa: true, ag: false, proj: 'missile' }), w2: W('bomb', 300, 27, .3, { proj: 'missile', splash: 5 }) });
u('b_protector', 'uk', 'Protector', 'Strike drone', 'MQ-9B Protector RG1. Loiters for hours, sees a long way, marks targets and fires Brimstones. Needs a Dstl Laboratory.', { paint: 1, det: 36, link: 1, req: 'tech', hp: 240, speed: 16, cost: 1150, time: 14, fly: true, fw: true, alt: 14, armor: 'air', r: 1.9, turn: 1.6, sight: 46, mk: 'drone', mo: { type: 'protector2' }, tags: ['air', 'drone'], w: W('missile', 85, 24, 3, { proj: 'missile' }) });

/* ---- Russia (key: russia) ---- Massed artillery, thick armor and drones. Infantry is cheap; guns fire faster. */
u('r_imr', 'russia', 'IMR-3M', 'Builder', 'Constructs buildings and rebuilds bridges. Its crew repairs vehicles and buildings around it without being told. Tracked engineer vehicle on a T-90 hull with a dozer blade and a crane arm.', { hp: 380, speed: 7, cost: 550, time: 9, role: 'builder', mk: 'dozer', mo: { type: 'imr3b' }, tags: ['veh'], heal: { r: 9, rate: 0.02, tag: 'veh' } });
u('r_kamaz', 'russia', 'KamAZ', 'Supply truck', 'Six-wheel cargo truck. Big loads, slow turnaround.', { hp: 340, speed: 12, cost: 500, time: 8, role: 'hauler', cap: 115, r: 1.7, mk: 'truck', mo: { type: 'kamaz5' }, tags: ['veh'] });
u('r_motor', 'russia', 'Motor Rifleman', 'Rifle infantry', 'Motor rifle infantry with AK-12s in Ratnik kit. Can capture oil derricks and, slowly, rebuild bridges.', { span: .15, hp: 110, speed: 5.5, cost: 150, time: 4, armor: 'inf', r: .6, turn: 12, capt: true, mk: 'inf', mo: { kit: 'ratnik' }, tags: ['inf'], w: W('bullet', 11, 16, .36, { proj: 'tracer' }) });
u('r_shturm', 'russia', 'Shturm Assault', 'Assault infantry', 'Storm detachment sent in small groups to take ground. Very cheap. Last stand: below 35% health, fires 40% faster and takes 20% less damage. Assault grenades: every 14 s, lobs a grenade at nearby enemy infantry or into an enemy-held building. Can rebuild bridges, slowly.', { span: .15, last: 1, nade: 1, hp: 95, speed: 6.2, cost: 120, time: 3.5, armor: 'inf', r: .6, turn: 12, capt: true, mk: 'inf', mo: { kit: 'ratnik' }, tags: ['inf'], w: W('bullet', 10, 14, .38, { proj: 'tracer' }) });
u('r_kornet', 'russia', 'Kornet Team', 'Anti-tank infantry', '9M133 Kornet on a tripod. Laser beam-riding missiles at long range. Tandem warhead: ignores active protection, and the crew of any vehicle it hits is shocked and cannot fire for 1.5 s.', { hp: 110, speed: 4.8, cost: 290, time: 6, armor: 'inf', r: .6, turn: 12, mk: 'inf', mo: { kit: 'ratnik', launcher: 1 }, tags: ['inf', 'at'], w: W('missile', 66, 25, 3, { tandem: 1, shock: 1.5, proj: 'missile' }) });
u('r_spetsnaz', 'russia', 'Spetsnaz', 'Special forces', 'GRU special purpose troops with suppressed rifles. Can capture oil derricks. Infiltration: hidden from enemies more than 12 m away, moving or not, until 3 s after they fire. Direct action: +50% damage to haulers, builders, artillery and support units. Needs a Research Institute.', { infil: 12, raid: 1.5, nade: 1, req: 'tech', hp: 150, speed: 5.8, cost: 380, time: 8, armor: 'inf', r: .6, turn: 12, capt: true, mk: 'inf', mo: { kit: 'spetsnaz' }, tags: ['inf'], w: W('bullet', 15, 17, .3, { proj: 'tracer' }) });
u('r_medic', 'russia', 'Field Medic', 'Support infantry', 'Unarmed. Heals infantry around them, twice as fast when they are badly hurt, and treats the squad sharing their building or vehicle. Field revive: once every 30 s, a soldier who falls nearby is only down, and the medic gets them back up.', { hp: 100, speed: 5.5, cost: 200, time: 5, armor: 'inf', r: .6, turn: 12, heal: { r: 8, rate: .035, tag: 'inf', triage: 1 }, revive: 12, mk: 'inf', mo: { kit: 'ratnik', medic: 1 }, tags: ['inf'] });
u('r_sniper', 'russia', 'Sniper Pair', 'Marksman', 'Orsis T-5000 long-range rifle. Hidden while standing still until it fires. First shot from hiding does double damage. Hits pin infantry (they cannot fire for a moment) and mark the target for datalinked fire.', { hp: 85, speed: 5, cost: 400, time: 8, armor: 'inf', r: .6, turn: 12, sight: 36, ghillie: 1, mk: 'inf', mo: { kit: 'ratnik', sniper: 1 }, tags: ['inf'], w: W('bullet', 105, 32, 3.8, { proj: 'tracer' }) });
u('r_tigr', 'russia', 'Tigr', 'Armored car', 'GAZ Tigr 4x4 with a Kord heavy machine gun. Fast, and spots for artillery. Four infantry can ride inside and fire out.', { ride: 4, paint: 1, det: 24, hp: 340, speed: 15, cost: 450, time: 7, sight: 36, mk: 'car', mo: { type: 'tigr3' }, tags: ['veh'], w: W('bullet', 16, 19, .2, { aa: true, proj: 'tracer' }) });
u('r_btr', 'russia', 'BTR-82A', 'Armored personnel carrier', 'Eight-wheeler with a 30 mm cannon. Fast flanker that spots hidden units. Firing ports: four infantry can ride inside and fire out.', { ride: 4, det: 18, hp: 420, speed: 13.5, cost: 480, time: 8, r: 1.6, mk: 'ifv', mo: { type: 'btr82a' }, tags: ['veh', 'ifv'], w: W('autocannon', 18, 20, .3, { aa: true, proj: 'tracer' }) });
u('r_bmp3', 'russia', 'BMP-3', 'Infantry fighting vehicle', 'Tracked IFV with a 100 mm gun-launcher and a coaxial 30 mm cannon. Bastion missile: while halted, fires a gun-launched missile at the nearest enemy vehicle every 15 s, on top of the cannon. Three infantry can ride inside.', { tow: { dmg: 70, range: 24, cd: 15 }, ride: 3, hp: 540, speed: 11, cost: 800, time: 11, r: 1.7, mk: 'ifv', mo: { type: 'bmp3a' }, tags: ['veh', 'ifv'], w: W('autocannon', 21, 20, .32, { aa: true, proj: 'tracer', heavy: 1 }) });
u('r_pantsir', 'russia', 'Pantsir-S1', 'Air defense vehicle', 'Truck with twin 30 mm cannons and twelve missiles. Proximity fuze: shells burst near aircraft and also hit other aircraft within 6 m. Missiles reach far beyond the guns.', { hp: 420, speed: 11, cost: 950, time: 12, r: 1.8, mk: 'truck', mo: { type: 'pantsir3' }, tags: ['veh', 'aa'], w: W('autocannon', 18, 24, .2, { aa: true, proj: 'tracer', heavy: 1, prox: 6 }), w2: W('sam', 75, 34, 2.4, { aa: true, ag: false, proj: 'missile' }) });
u('r_t72', 'russia', 'T-72B3', 'Main battle tank', 'Modernized Cold War tank. Cheap and everywhere. Kontakt-5: reactive armor stops 75% of the first missile or rocket every 12 s (top-attack and tandem warheads get through).', { era: 12, hp: 560, speed: 9.5, cost: 650, time: 10, armor: 'heavy', r: 1.8, mk: 'tank', mo: { type: 't72b3' }, tags: ['veh', 'tank'], w: W('cannon', 72, 20, 2.3, { proj: 'shell' }) });
u('r_t90m', 'russia', 'T-90M', 'Main battle tank', 'Proryv: the best tank in the Russian line. Relikt reactive armor stops 75% of the first missile or rocket every 12 s (top-attack and tandem warheads get through).', { era: 12, hp: 720, speed: 9.5, cost: 900, time: 12, armor: 'heavy', r: 1.8, mk: 'tank', mo: { type: 't90m' }, tags: ['veh', 'tank'], w: W('cannon', 88, 22, 2.2, { proj: 'shell' }) });
u('r_t14', 'russia', 'T-14 Armata', 'Heavy tank', 'Unmanned turret, enormous gun. Slow and very hard to kill. Afghanit: built-in active protection shoots down one missile or drone every 10 s. Needs a Research Institute.', { aps: 10, hp: 1450, speed: 7, cost: 1500, time: 22, armor: 'heavy', r: 2.2, req: 'tech', mk: 'tank', mo: { type: 't14' }, tags: ['veh', 'tank'], w: W('cannon', 165, 23, 2.6, { proj: 'shell', splash: 2 }) });
u('r_msta', 'russia', 'Msta-S', 'Self-propelled howitzer', '152 mm gun with the longest barrel in the army. Suppression: infantry caught in the blast is pinned and cannot fire for 2 s.', { link: 1, hp: 400, speed: 7, cost: 1100, time: 15, r: 1.8, mk: 'spg', mo: { type: 'msta19s' }, tags: ['veh', 'arty'], w: W('arty', 165, 48, 6, { splash: 5.5, minRange: 12, proj: 'arc', pin: 2 }) });
u('r_tos', 'russia', 'TOS-1A', 'Thermobaric launcher', 'Short-range fuel-air rockets on a tank hull. Burns out infantry, bunkers and anything garrisoned. Scorched earth: every rocket leaves the ground burning for 5 s. Needs a Research Institute.', { hp: 700, speed: 7.5, cost: 1500, time: 18, armor: 'heavy', r: 1.9, req: 'tech', mk: 'spg', mo: { type: 'tos1b' }, tags: ['veh', 'arty'], w: W('thermo', 60, 27, 11, { splash: 5.5, minRange: 7, burst: 8, burstGap: .2, spread: 5, proj: 'rocket', flush: 1, burn: [3, 12, 5] }) });
u('r_tornado', 'russia', 'Tornado-S', 'Heavy rocket launcher', 'Twelve 300 mm guided rockets flatten an area. Saturation: too many rockets to stop, point defenses cannot shoot them down. Needs a Research Institute.', { link: 1, hp: 380, speed: 8.5, cost: 1900, time: 22, r: 2.1, req: 'tech', mk: 'truck', mo: { type: 'tornado3' }, tags: ['veh', 'arty'], w: W('rocket', 88, 58, 14, { splash: 6, minRange: 16, burst: 12, burstGap: .22, spread: 8, proj: 'rocket', nopd: 1 }) });
u('r_krasukha', 'russia', 'Krasukha-4', 'Electronic warfare', 'Truck-mounted broadband jammer. Slower enemy reloads, blinded sensors, drones fall out of the sky. Missile spoofing: guided missiles fired at your vehicles and infantry within 22 m lose lock 30% of the time. Needs a Research Institute.', { ecm: 22, jam: 24, det: 24, sup: 1, req: 'tech', hp: 420, speed: 10, cost: 1050, time: 14, r: 1.9, mk: 'truck', mo: { type: 'krasukha5' }, tags: ['veh'] });
u('r_orlan', 'russia', 'Orlan-10', 'Recon drone', 'Small catapult-launched drone that finds targets for the guns. Unarmed. Sees far, detects hidden units and marks everything it sees for datalinked fire.', { paint: 1, det: 30, link: 1, hp: 90, speed: 15, cost: 400, time: 7, fly: true, fw: true, alt: 13, armor: 'air', r: 1.1, turn: 1.8, sight: 46, mk: 'drone', mo: { type: 'orlan10' }, tags: ['air', 'drone'] });
u('r_lancet', 'russia', 'Lancet', 'Loitering munition', 'X-wing loitering munition. Dives into one vehicle or gun from above. One use. Top attack: +40% damage against heavy armor.', { hp: 45, speed: 20, cost: 300, time: 6, fly: true, fw: true, alt: 9, armor: 'air', r: .8, turn: 2.2, mk: 'drone', mo: { type: 'lancet3' }, tags: ['air', 'drone'], w: W('kamikaze', 220, 2.4, 1, { splash: 2.5, top: 1.4 }) });
u('r_geran', 'russia', 'Geran-2', 'Long-range strike drone', 'Delta-wing flying bomb. Slow and noisy, but devastating against buildings.', { hp: 70, speed: 17, cost: 500, time: 9, fly: true, fw: true, alt: 11, armor: 'air', r: 1.2, turn: 1.8, mk: 'drone', mo: { type: 'geran3' }, tags: ['air', 'drone'], w: W('kamikaze', 400, 2.6, 1, { splash: 6, bldBonus: 1.8 }) });
u('r_ka52', 'russia', 'Ka-52', 'Attack helicopter', 'Alligator: coaxial rotors, side-by-side crew, Vikhr missiles for tanks and a 30 mm cannon for infantry.', { hp: 520, speed: 15, cost: 1400, time: 16, fly: true, alt: 10, armor: 'air', r: 2.3, mk: 'heli', mo: { type: 'ka52' }, tags: ['air', 'heli'], w: W('missile', 78, 24, 2, { proj: 'missile' }), w2: W('autocannon', 14, 18, .26, { aa: true, soft: 'inf', proj: 'tracer' }) });
u('r_su34', 'russia', 'Su-34', 'Fighter-bomber', 'Heavy strike jet. Lobs UMPK glide bombs from long range, six a sortie. Rearms at an airfield.', { hp: 500, speed: 33, cost: 1600, time: 18, fly: true, fw: true, jet: true, alt: 16, ammo: 6, armor: 'air', r: 2.7, turn: 1.3, sight: 38, mk: 'jet', mo: { type: 'fullback2' }, tags: ['air', 'jet'], w: W('sam', 110, 28, .4, { aa: true, ag: false, proj: 'missile' }), w2: W('bomb', 250, 32, .3, { proj: 'missile', splash: 6 }) });
u('r_su57', 'russia', 'Su-57', 'Stealth fighter', 'Fifth-generation fighter. Hunts aircraft and drops guided bombs. Stealth: cannot be seen or shot at until it fires, then shows for 4 s, unless a detector or radar is tracking it. Needs a Research Institute.', { req: 'tech', stealth: 1, show: 4, hp: 440, speed: 38, cost: 1900, time: 20, fly: true, fw: true, jet: true, alt: 16, ammo: 4, armor: 'air', r: 2.6, turn: 1.5, sight: 42, mk: 'jet', mo: { type: 'su57b' }, tags: ['air', 'jet'], w: W('sam', 180, 35, .35, { aa: true, ag: false, proj: 'missile' }), w2: W('bomb', 240, 27, .3, { proj: 'missile', splash: 5 }) });

/* ---- North Korea (key: korea) ---- Korean People's Army. Cheap masses of dated hardware, the heaviest artillery on the field, tunnels and missiles. */
u('k_worker', 'korea', 'Shock Brigade', 'Builder', 'Mobilized construction workers. Builds and repairs by hand, bridges too. Cheap, fragile.', { hp: 100, speed: 6, cost: 180, time: 5, role: 'builder', armor: 'inf', r: .6, turn: 12, mk: 'inf', mo: { kit: 'worker' }, tags: ['inf'] });
u('k_truck', 'korea', 'Sungri Truck', 'Supply truck', 'Locally built cargo truck. Slow, but there are always more.', { hp: 300, speed: 11, cost: 400, time: 7, role: 'hauler', cap: 95, r: 1.6, mk: 'truck', mo: { type: 'sungri' }, tags: ['veh'] });
u('k_rifle', 'korea', 'KPA Rifleman', 'Rifle infantry', 'Conscript infantry with Type 88 rifles. The cheapest regular soldier in the game, and drilled to hold. Can capture oil derricks and, slowly, rebuild bridges. Last stand: below 35% health, fires 40% faster and takes 20% less damage.', { span: .15, last: 1, hp: 95, speed: 5.5, cost: 110, time: 3.5, armor: 'inf', r: .6, turn: 12, capt: true, mk: 'inf', mo: { kit: 'kpa' }, tags: ['inf'], w: W('bullet', 9, 15, .38, { proj: 'tracer' }) });
u('k_rpg', 'korea', 'RPG Team', 'Anti-tank infantry', 'Type 69 rocket launchers. Cheap and fired in volleys. Also engages helicopters.', { hp: 95, speed: 5.6, cost: 200, time: 5, armor: 'inf', r: .6, turn: 12, mk: 'inf', mo: { kit: 'kpa', launcher: 2 }, tags: ['inf', 'at'], w: W('missile', 58, 19, 2.3, { aa: true, proj: 'rocket' }) });
u('k_mortar', 'korea', 'Mortar Team', 'Light artillery', 'Lobs shells over walls. The cheapest answer to a static defense. Flare rounds: every shell lights up its landing spot for 8 s.', { hp: 85, speed: 5, cost: 170, time: 5, armor: 'inf', r: .8, turn: 12, mk: 'inf', mo: { kit: 'kpa', mortar: 1 }, tags: ['inf', 'arty'], w: W('arty', 50, 34, 4.2, { flare: 10, splash: 3.5, minRange: 8, proj: 'arc' }) });
u('k_storm', 'korea', 'Storm Corps', 'Special forces', 'Light infantry from the 11th Corps, trained to infiltrate through tunnels and hills. Can capture oil derricks. Infiltration: hidden from enemies more than 12 m away, moving or not, until 3 s after they fire. Direct action: +50% damage to haulers, builders, artillery and support units.', { infil: 12, raid: 1.5, hp: 140, speed: 6.4, cost: 320, time: 7, armor: 'inf', r: .6, turn: 12, capt: true, mk: 'inf', mo: { kit: 'stormcorps' }, tags: ['inf'], w: W('bullet', 14, 16, .32, { proj: 'tracer' }) });
u('k_medic', 'korea', 'Medic', 'Support infantry', 'Unarmed. Heals infantry around them, twice as fast when they are badly hurt, and treats the squad sharing their building or vehicle. Field revive: once every 30 s, a soldier who falls nearby is only down, and the medic gets them back up.', { hp: 90, speed: 5.6, cost: 160, time: 4, armor: 'inf', r: .6, turn: 12, heal: { r: 8, rate: .035, tag: 'inf', triage: 1 }, revive: 12, mk: 'inf', mo: { kit: 'kpa', medic: 1 }, tags: ['inf'] });
u('k_sniper', 'korea', 'Sharpshooter', 'Marksman', 'Long rifle with a good scope. Hidden while standing still until it fires. First shot from hiding does double damage. Hits pin infantry (they cannot fire for a moment) and mark the target for datalinked fire.', { hp: 80, speed: 5.2, cost: 340, time: 7, armor: 'inf', r: .6, turn: 12, sight: 34, ghillie: 1, mk: 'inf', mo: { kit: 'kpa', sniper: 1 }, tags: ['inf'], w: W('bullet', 98, 30, 3.6, { proj: 'tracer' }) });
u('k_m2010', 'korea', 'M-2010', 'Armored personnel carrier', 'Six-wheel APC with a 14.5 mm gun. Firing ports: four infantry can ride inside and fire out.', { ride: 4, det: 16, hp: 360, speed: 13, cost: 400, time: 7, r: 1.6, mk: 'ifv', mo: { type: 'm2010six' }, tags: ['veh', 'ifv'], w: W('autocannon', 14, 19, .26, { aa: true, proj: 'tracer' }) });
u('k_spaag', 'korea', 'M-1992 SPAAG', 'Mobile air defense', 'Twin 30 mm anti-aircraft guns on a tracked chassis. Hits air and ground. Ground mode: does 30% more damage to infantry.', { hp: 340, speed: 11, cost: 650, time: 9, r: 1.6, mk: 'ifv', mo: { type: 'aa30' }, tags: ['veh', 'aa'], w: W('autocannon', 18, 25, .2, { aa: true, proj: 'tracer', heavy: 1, vsInf: 1.3 }) });
u('k_bulsae', 'korea', 'Bulsae-4', 'Missile carrier', 'Wheeled launcher for long-range anti-tank missiles guided by a camera in the nose. Outranges every tank gun. Fires slowly. Needs an Academy of Defence Science.', { req: 'tech', hp: 340, speed: 12, cost: 950, time: 12, r: 1.7, sight: 34, mk: 'truck', mo: { type: 'bulsae8' }, tags: ['veh', 'at'], w: W('missile', 120, 34, 5, { top: 1.3, proj: 'missile' }) });
u('k_pokpung', 'korea', 'Pokpung-ho', 'Main battle tank', 'Home-grown tank on a stretched hull with a 125 mm gun and a 14.5 mm machine gun on the roof. Cheap, and best fielded in numbers.', { hp: 540, speed: 9.5, cost: 620, time: 10, armor: 'heavy', r: 1.8, mk: 'tank', mo: { type: 'songun' }, tags: ['veh', 'tank'], w: W('cannon', 72, 20, 2.3, { proj: 'shell' }) });
u('k_chonma', 'korea', 'Chonma-20', 'Main battle tank', 'The newest Korean tank: angular armor, a 125 mm gun and an active protection system that shoots down one missile or drone every 12 s. Needs an Academy of Defence Science.', { aps: 12, req: 'tech', hp: 820, speed: 9, cost: 950, time: 14, armor: 'heavy', r: 1.9, mk: 'tank', mo: { type: 'chonma20' }, tags: ['veh', 'tank'], w: W('cannon', 96, 22, 2.2, { proj: 'shell' }) });
u('k_koksan', 'korea', 'Koksan', 'Self-propelled gun', '170 mm gun on an open tracked chassis: the longest-ranged gun on the field. Slow to reload and helpless up close.', { link: 1, hp: 360, speed: 6.5, cost: 1150, time: 15, r: 1.9, mk: 'spg', mo: { type: 'koksan89' }, tags: ['veh', 'arty'], w: W('arty', 175, 62, 8, { splash: 5.5, minRange: 16, proj: 'arc' }) });
u('k_kn25', 'korea', 'KN-25', 'Super-large rocket launcher', 'Four 600 mm guided rockets, each the size of a short-range missile. Hits buildings very hard. Needs an Academy of Defence Science.', { link: 1, req: 'tech', hp: 380, speed: 8, cost: 2000, time: 24, r: 2.1, mk: 'truck', mo: { type: 'kn25c' }, tags: ['veh', 'arty', 'guided'], w: W('rocket', 230, 64, 16, { splash: 7, minRange: 18, burst: 4, burstGap: .6, spread: 6, proj: 'rocket', bldBonus: 1.3 }) });
u('k_hwasong', 'korea', 'Hwasong-11', 'Ballistic missile', 'Quasi-ballistic missile on a wheeled launcher. One huge warhead at extreme range. Needs an Academy of Defence Science. Fuel fire: the impact leaves a crater burning for 12 s.', { req: 'tech', hp: 300, speed: 8, cost: 1600, time: 20, r: 2.1, mk: 'truck', mo: { type: 'hwasong11' }, tags: ['veh', 'arty', 'guided'], w: W('arty', 540, 74, 16, { splash: 9, minRange: 20, proj: 'scud', burn: [7, 30, 12] }) });
u('k_an2', 'korea', 'An-2 Colt', 'Infiltration transport', 'Fabric-covered biplane flying low and slow. Carries six infantry teams over any terrain.', { hp: 260, speed: 14, cost: 700, time: 10, fly: true, alt: 8, armor: 'air', r: 2.4, carry: 6, mk: 'heli', mo: { type: 'colt' }, tags: ['air', 'heli'] });
u('k_mig29', 'korea', 'MiG-29', 'Fighter', 'Fulcrum: a nimble Cold War interceptor. Missiles for aircraft and unguided bombs for the ground. Rearms at an airfield.', { hp: 400, speed: 36, cost: 1300, time: 16, fly: true, fw: true, jet: true, alt: 16, ammo: 4, armor: 'air', r: 2.3, turn: 1.6, sight: 36, mk: 'jet', mo: { type: 'fulcrum2' }, tags: ['air', 'jet'], w: W('sam', 140, 30, .35, { aa: true, ag: false, proj: 'missile' }), w2: W('bomb', 200, 24, .3, { proj: 'missile', splash: 5 }) });
u('k_saetbyol', 'korea', 'Saetbyol-9', 'Strike drone', 'Long-endurance armed drone. Cheap, and flown in pairs. Sees far.', { hp: 180, speed: 15, cost: 750, time: 10, fly: true, fw: true, alt: 13, armor: 'air', r: 1.8, turn: 1.6, sight: 40, mk: 'drone', mo: { type: 'saetbyol9' }, tags: ['air', 'drone'], w: W('missile', 66, 22, 3.6, { proj: 'missile' }) });
u('k_kamikaze', 'korea', 'Suicide Drone', 'Loitering munition', 'Cruciform kamikaze drone launched from a rail. Dives on one target. One use.', { hp: 50, speed: 18, cost: 280, time: 6, fly: true, fw: true, alt: 9, armor: 'air', r: .9, turn: 2, mk: 'drone', mo: { type: 'kamik2' }, tags: ['air', 'drone'], w: W('kamikaze', 230, 2.4, 1, { splash: 3 }) });

/* Signature units: real machines only one general of a nation gets. `gen` is that general, `at` the
   building that makes them, `aw` how much bots like them. */
const sig = (id, gen, at, aw, name, cls, desc, o) => {
  const f = GENERALS[gen].f; u(id, f, name, cls, desc, { gen, ...o });
  GENERALS[gen].sig = id; F[f].trains[at].push(id); F[f].armyW[id] = aw;
};
sig('c_b21', 'c_air', 'airfield', 1.1, 'B-21 Raider', 'Stealth bomber', 'Flies over the target and walks a stick of ten guided bombs across it. Stealth: cannot be seen or shot at until it bombs, then shows for 5 s, unless a detector or radar is tracking it. One pass a sortie; then it circles its airfield for 14 s while it reloads. No defense against fighters. Needs a Comms Relay.', { req: 'relay', stealth: 1, show: 5, hp: 760, speed: 27, cost: 4200, time: 36, fly: true, fw: true, jet: true, alt: 20, ammo: 1, bay: 1, aloft: 1, rearm: 14, armor: 'air', r: 4.2, turn: .9, sight: 44, mk: 'plane', mo: { type: 'b21' }, tags: ['air', 'bomber'], w: W('bomb', 300, 11, .5, { proj: 'stick', splash: 6, line: { n: 10, step: 3.2, gap: .09, fall: .75 } }) });
sig('c_abv', 'c_armor', 'factory', .8, 'Shredder', 'Assault breacher', 'M1150 Assault Breacher Vehicle: an Abrams hull with a full-width mine plow. Fires a rocket that drags a line of explosives across trenches, mines and buildings, then sets it off end to end. Heavily armored, blind to aircraft.', { front: 1, era: 12, hp: 1350, speed: 8, cost: 1400, time: 17, armor: 'heavy', r: 2.1, mk: 'tank', mo: { type: 'abv' }, tags: ['veh', 'tank'], w: W('bomb', 300, 23, 15, { proj: 'mclc', splash: 4, bldBonus: 1.2, line: { n: 10, step: 2.7, from: 4, gap: .03, fall: 1.7 } }) });
sig('c_dap', 'c_ops', 'airfield', 2, 'Black Hawk', 'Armed assault helicopter', 'Takes eight soldiers and fights at the same time: Hellfires against tanks and buildings, a 30 mm gun against the rest, and a minigun on either side for soldiers and light vehicles close by. Four of the men shoot from the doors, at whatever it attacks. Ropes all eight down in two seconds. Circles its target and throws flares against missiles. Badly hit, it flies to the nearest airfield by itself, is repaired and comes back. Marks targets for artillery and jets.', { hp: 800, flares: 6.5, nimble: .8, strafe: 13, limp: .35, speed: 18, cost: 1500, time: 16, fly: true, alt: 9, armor: 'air', r: 2.4, carry: 8, doors: 4, ropes: 1, crew: { dmg: 6, range: 15 }, paint: 1, link: 1, mk: 'heli', mo: { type: 'dap' }, tags: ['air', 'heli'], w: W('autocannon', 10, 18, .16, { aa: true, proj: 'tracer' }), w2: W('missile', 74, 18, 2.2, { proj: 'missile', hard: 1, bldBonus: 2.2 }) });
sig('m_99a', 'm_tank', 'factory', 3.5, 'Type 99A', 'Heavy tank', 'The armored spearhead of the PLA. Thick reactive armor and a 125 mm gun with high-explosive shells for infantry. Halted, it fires a missile through the barrel every 12 s that outranges a gun turret: at helicopters, defenses and vehicles. Laser dazzler: a vehicle it hits cannot fire for 1.4 s while its sights recover.', { front: 1, era: 14, hp: 1080, speed: 8.6, cost: 1150, time: 16, armor: 'heavy', r: 2, mk: 'tank', mo: { type: 'ztz99a' }, tow: { dmg: 120, range: 34, cd: 12, any: 1, bld: 3.5 }, tags: ['veh', 'tank', 'line'], w: W('cannon', 118, 22, 2.3, { proj: 'shell', splash: 1.8, vsInf: 2, flush: 1, shock: 1.4 }) });
sig('m_aft10', 'm_arty', 'factory', 2, 'Red Arrow-10', 'Heavy missile carrier', 'AFT-10: eight fiber-optic guided missiles on a tracked carrier. The gunner flies each one over hills and walls and into the thin roof of a tank or a gun. Never misses, but cannot hit aircraft and is helpless up close.', { hp: 400, speed: 10, cost: 1150, time: 15, r: 1.8, mk: 'spg', mo: { type: 'aft10' }, tags: ['veh', 'arty', 'at'], w: W('missile', 165, 42, 5.5, { proj: 'missile', top: 1.4, minRange: 12, burst: 2, burstGap: 1.2 }) });
sig('m_kj500', 'm_air', 'airfield', .7, 'KJ-500', 'Airborne command post', 'Radar aircraft with a fixed dish. Your aircraft within 30 of it fire faster and take less damage. Finds stealth and hidden units, and marks what it sees for artillery. Unarmed: keep fighters near it.', { hp: 900, speed: 13, cost: 2000, time: 22, fly: true, fw: true, alt: 18, armor: 'air', r: 3.4, turn: 1, sight: 52, aura: 30, auraAir: 1, det: 44, radar: 48, paint: 1, sup: 1, mk: 'plane', mo: { type: 'kj500' }, tags: ['air'] });
sig('a_hive', 'a_swarm', 'factory', 1.2, 'Hive Truck', 'Drone carrier', 'A freight container with a sliding roof on a civilian truck. Park it near the fight and it keeps launching small attack drones at whatever its side can see. Never shoots for itself.', { hp: 300, speed: 12, cost: 1200, time: 15, r: 2, salv: 1, auton: ['swarm', 'strike'], hive: { id: 'a_hornet', every: 4, max: 6 }, mk: 'truck', mo: { type: 'hivetruck' }, tags: ['veh'] });
u('a_hornet', 'ashfall', 'Hornet', 'Attack drone', 'Small quadcopter from a Hive Truck. Dives on one target.', { hp: 24, speed: 19, cost: 60, time: 1, gen: 'a_swarm', fly: true, alt: 6, armor: 'air', r: .6, auto: 1, mk: 'drone', mo: { type: 'fpv2' }, tags: ['air', 'drone'], w: W('kamikaze', 105, 2.2, 1, { splash: 2.5, aa: true }) });
sig('a_iram', 'a_demo', 'factory', 1.4, 'Lob Truck', 'Improvised rocket launcher', 'Flatbed with rails of rocket-lofted gas cylinders packed with explosives. Short range and no aim to speak of, but four of them flatten a building.', { hp: 280, speed: 11, cost: 950, time: 12, r: 1.9, salv: 1, mk: 'truck', mo: { type: 'iram' }, tags: ['veh', 'arty'], w: W('arty', 260, 25, 14, { proj: 'arc', splash: 6, minRange: 7, burst: 4, burstGap: .55, spread: 4.5, bldBonus: 1.7 }) });
sig('a_bike', 'a_ghost', 'factory', 2, 'Rocket Bike', 'Motorcycle raiders', 'Two riders and a rocket launcher on a dirt bike. Infiltration: hidden from enemies more than 11 m away, moving or not, until 3 s after they fire. +50% damage to haulers, builders, artillery and support units.', { evade: 1, infil: 11, raid: 1.5, hp: 120, speed: 19, cost: 660, time: 7, r: .9, sight: 32, salv: 1, mk: 'car', mo: { type: 'bike' }, tags: ['veh', 'at'], w: W('missile', 78, 18, 3, { proj: 'rocket', burn: 4 }) });
sig('b_rch', 'b_armour', 'factory', 2.4, 'RCH 155', 'Fires-on-the-move howitzer', 'Boxer with an uncrewed 155 mm turret. The only gun of its size that keeps firing while it drives, so it rolls along behind the tanks instead of stopping for them.', { link: 1, rolls: 1, hp: 540, speed: 12, cost: 1250, time: 15, r: 2, mk: 'spg', mo: { type: 'rch155' }, tags: ['veh', 'arty'], w: W('arty', 165, 50, 5.2, { proj: 'arc', splash: 5, minRange: 11 }) });
sig('b_shroud', 'b_air', 'airfield', .8, 'StormShroud', 'Jamming drone', 'RAF drone that flies ahead of the jets and blinds radars. 45% of missiles fired at your aircraft within 24 of it miss. Finds hidden units. Unarmed.', { hp: 190, speed: 17, cost: 850, time: 11, fly: true, fw: true, alt: 14, armor: 'air', r: 1.6, turn: 1.7, sight: 40, det: 26, airecm: 24, sup: 1, mk: 'drone', mo: { type: 'stormshroud' }, tags: ['air', 'drone'] });
sig('b_bush', 'b_sf', 'factory', 1.8, 'Bushmaster', 'Special forces carrier', 'V-hulled truck of UK Special Forces, draped in camouflage net. Four soldiers fire from the roof hatches. Infiltration: hidden from enemies more than 13 m away, moving or not, until 3 s after it fires. Marks everything it sees.', { infil: 13, ride: 4, paint: 1, smoke: 1, hp: 500, speed: 13, cost: 700, time: 9, r: 1.8, sight: 36, mk: 'car', mo: { type: 'bushmaster' }, tags: ['veh'], w: W('bullet', 19, 20, .2, { proj: 'tracer', aa: true }) });
sig('r_bmpt', 'r_tank', 'factory', 2.6, 'Terminator', 'Tank support vehicle', 'BMPT on a tank hull. Twin 30 mm cannon shred infantry and light vehicles, four Ataka missiles deal with tanks. Built to walk beside the armor through a city.', { era: 12, hp: 860, speed: 9, cost: 1250, time: 15, armor: 'heavy', r: 1.9, mk: 'tank', mo: { type: 'bmpt' }, tags: ['veh', 'tank'], w: W('autocannon', 25, 21, .26, { aa: true, proj: 'tracer', vsInf: 1.4 }), tow: { dmg: 120, range: 27, cd: 9 } });
sig('r_tyulpan', 'r_arty', 'factory', 1.3, 'Tyulpan', 'Heavy siege mortar', '2S4: a 240 mm mortar, the largest in service anywhere. One bomb at a time, dropped almost straight down. Breaks buildings and bunkers and cannot be shot down. Slow to move and to reload.', { link: 1, req: 'tech', hp: 420, speed: 6, cost: 1700, time: 20, r: 2, mk: 'spg', mo: { type: 'tyulpan' }, tags: ['veh', 'arty'], w: W('arty', 430, 44, 13, { proj: 'arc', splash: 7.5, minRange: 14, bldBonus: 1.6, nopd: 1 }) });
sig('r_bmd4', 'r_vdv', 'airfield', 2, 'BMD-4M', 'Airdropped fighting vehicle', 'Light tank of the Airborne Troops with a 100 mm gun and a 30 mm cannon. Leaves the airfield in an Il-76: parachutes straight onto the rally point if your side can see it. Carries three soldiers.', { para: 1, ride: 3, hp: 600, speed: 13, cost: 1000, time: 13, r: 1.6, mk: 'ifv', mo: { type: 'bmd4m' }, tags: ['veh', 'ifv'], w: W('autocannon', 22, 20, .32, { aa: true, proj: 'tracer', heavy: 1 }), tow: { dmg: 90, range: 22, cd: 8 } });
sig('k_m1991', 'k_arty', 'factory', 1.4, 'M-1991', 'Heavy rocket launcher', 'Twenty-two 240 mm rockets on a truck, the launcher that is aimed at Seoul. One salvo covers a whole base front. Scatters, reloads slowly.', { link: 1, hp: 340, speed: 8, cost: 1650, time: 19, r: 2.1, mk: 'truck', mo: { type: 'm1991' }, tags: ['veh', 'arty'], w: W('rocket', 92, 58, 24, { proj: 'rocket', splash: 5.5, minRange: 18, burst: 22, burstGap: .18, spread: 11 }) });
sig('k_md500', 'k_storm', 'airfield', 2, 'MD 500', 'Disguised raider helicopter', 'One of the American helicopters bought through a front company in the 1980s and painted like the enemy\'s. Disguise: enemies further than 10 m away hold their fire until it shoots, unless a detector has found it.', { disg: 10, hp: 260, speed: 19, cost: 900, time: 11, fly: true, alt: 8, armor: 'air', r: 1.8, mk: 'heli', mo: { type: 'md500' }, tags: ['air', 'heli'], w: W('missile', 88, 20, 2.8, { proj: 'missile' }), w2: W('bullet', 10, 16, .2, { soft: 'inf', proj: 'tracer' }) });
sig('k_hs17', 'k_missile', 'factory', .5, 'Hwasong-17', 'Strategic missile carrier', 'The eleven-axle launcher and its giant missile. One warhead every 80 s, from almost anywhere on the map, and nothing can shoot it down. You may own one. Needs an Academy of Defence Science.', { req: 'tech', one: 1, hp: 700, speed: 5, cost: 4500, time: 45, r: 3, mk: 'truck', mo: { type: 'hwasong17' }, tags: ['veh', 'arty'], w: W('arty', 1300, 130, 80, { proj: 'scud', splash: 13, minRange: 34, nopd: 1, burn: [9, 40, 14] }) });

/* Reinforcement pads: what a nation's own helicopter sets down there, free of charge. Nobody trains these; `pad` keeps
   them out of the supply chain (no strain, no refund). One job each. The helicopters fly themselves. */
const padded = (id, f, name, cls, desc, craft, o) => { u(id, f, name, cls, desc + ' Lands at a Reinforcement Pad.', { pad: 1, time: 1, ...o }); F[f].pad = { craft, load: id }; };
padded('c_lav', 'coalition', 'LAV-25', 'Reconnaissance vehicle', 'Marine Corps eight-wheeler with a 25 mm gun. The eyes of the force: sees farther than any other ground vehicle, finds hidden units and marks everything it sees. Four scouts ride inside and fire out. Smoke launchers when badly damaged.', 'c_stallion',
  { ride: 4, paint: 1, det: 28, smoke: 1, hp: 480, speed: 14.5, cost: 850, sight: 44, r: 1.6, mk: 'ifv', mo: { type: 'lav25' }, tags: ['veh', 'ifv'], w: W('autocannon', 19, 20, .3, { aa: true, proj: 'tracer', heavy: 1 }) });
padded('b_viking', 'uk', 'Viking', 'Mortar carrier', 'Two linked tracked cars of the Royal Marines. The 81 mm mortar in the rear car shells from behind walls and ridges what others have spotted, and hits marked targets harder and farther. The machine gun in front keeps infantry off it.', 'b_chinook',
  { link: 1, hp: 440, speed: 11.5, cost: 850, r: 1.9, mk: 'spg', mo: { type: 'viking' }, tags: ['veh', 'arty'], w: W('arty', 66, 38, 3.2, { splash: 4, minRange: 10, proj: 'arc' }), w2: W('bullet', 15, 18, .2, { aa: true, proj: 'tracer' }) });
padded('r_sprut', 'russia', 'Sprut-SD', 'Airborne tank hunter', 'A 125 mm tank gun on the light hull of the Airborne Troops. Outranges and outruns the tanks it hunts, but its armor only stops rifle fire: keep it at a distance.', 'r_halo',
  { hp: 460, speed: 12.5, cost: 950, r: 1.7, mk: 'tank', mo: { type: 'sprutsd' }, tags: ['veh', 'tank'], w: W('cannon', 98, 26, 2.2, { proj: 'shell' }) });
padded('m_zbd03', 'meridian', 'ZBD-03', 'Airborne raider', 'Fighting vehicle of the Airborne Corps: light, fast, with a 30 mm cannon. +50% damage to haulers, builders, artillery and support units. While halted it fires a missile at the nearest enemy vehicle every 12 s. Carries four soldiers.', 'm_halo',
  { ride: 4, raid: 1.5, tow: { dmg: 70, range: 24, cd: 12 }, hp: 430, speed: 14.5, cost: 850, r: 1.45, mk: 'ifv', mo: { type: 'zbd03' }, tags: ['veh', 'ifv'], w: W('autocannon', 19, 20, .3, { aa: true, proj: 'tracer', heavy: 1 }) });
padded('k_tractor', 'korea', 'Kumsong Tractor', 'Rocket trailer', 'A farm tractor of the Red Guards towing a 122 mm launcher, straight from the parade. Thirty rockets in one go, then a long reload. Slow and soft: keep it far behind the line.', 'k_mi17',
  { hp: 280, speed: 7.5, cost: 850, r: 1.9, mk: 'truck', mo: { type: 'tractor122' }, tags: ['veh', 'arty'], w: W('rocket', 30, 42, 17, { splash: 4, minRange: 12, burst: 30, burstGap: .12, spread: 9, proj: 'rocket' }) });
padded('a_safir', 'ashfall', 'Safir 106', 'Ambush gun', 'A jeep with a recoilless rifle as long as itself. Hidden while standing still until it fires, and the first shot from hiding does double damage. After that, drive: anything kills it.', 'a_mi17',
  { ghillie: 1, salv: 1, hp: 190, speed: 17, cost: 750, r: 1.3, mk: 'car', mo: { type: 'safir106' }, tags: ['veh', 'at'], w: W('cannon', 135, 25, 5, { proj: 'shell' }) });
for (const [id, f, name, r, load] of [['c_stallion', 'coalition', 'King Stallion', 3.6, 'LAV-25'], ['b_chinook', 'uk', 'Chinook', 3.2, 'Viking'], ['r_halo', 'russia', 'Mi-26', 4.6, 'Sprut-SD'],
  ['m_halo', 'meridian', 'Mi-26TS', 4.6, 'ZBD-03'], ['k_mi17', 'korea', 'Mi-17', 3.2, 'Kumsong Tractor'], ['a_mi17', 'ashfall', 'Mi-17', 3.2, 'Safir 106']])
  u(id, f, name, 'Transport helicopter', `Brings the ${load} to a Reinforcement Pad on a sling. Shoot it down on the way in and the vehicle is lost.`, { hp: 800, speed: 18, cost: 750, time: 1, fly: true, alt: 11, armor: 'air', r, sight: 20, turn: 2, auto: 1, mk: 'heli', mo: { type: id }, tags: ['air', 'heli'] });

/* Flying or announced for about 2030, a further unit of its own for a general; the signature unit stays what it was. */
const near = (id, gen, ...o) => { const s = GENERALS[gen].sig; sig(id, gen, ...o); GENERALS[gen].sig = s; };
near('c_f47', 'c_air', 'airfield', .8, 'F-47', 'Air dominance fighter', 'Leads the air battle: two Furies on Escort fly beside it and go for what it goes for, and every Fury within 40 of it shoots 25% farther and hits 25% harder. Alone, another jet\'s flares stop most of its missiles. Cannot attack ground targets. Stealth: shows for 4 s when it fires, or while a detector or radar tracks it. Needs a Comms Relay.', { req: 'relay', lead: { n: 2, r: 40 }, stealth: 1, show: 4, hp: 520, speed: 40, cost: 3600, time: 30, fly: true, fw: true, jet: true, alt: 17, ammo: 4, armor: 'air', r: 2.8, turn: 1.5, sight: 48, mk: 'jet', mo: { type: 'f47' }, tags: ['air', 'jet'], w: W('sam', 230, 42, .35, { aa: true, ag: false, proj: 'missile' }) });
near('c_m1e3', 'c_armor', 'factory', 2.4, 'M1E3', 'Ambush tank', 'The next Abrams: hybrid drive, uncrewed turret, crew of three in the hull. Leave it standing for 3 s and the enemy can\'t see it: its first shot then hits three times as hard. Standing, it also takes 20% less damage and reaches 10% farther. Firing shows it for 5 s, and an enemy on the ground within 14 finds it. Thinner than the Abrams: do not lead an attack with it. Active protection stops one missile or drone every 12 s.', { ambush: 14, show: 5, hull: 1, aps: 12, hp: 760, speed: 10.5, cost: 1400, time: 16, armor: 'heavy', r: 1.9, mk: 'tank', mo: { type: 'm1e3' }, tags: ['veh', 'tank'], w: W('cannon', 115, 24, 2.3, { proj: 'shell' }) });
near('c_delta', 'c_ops', 'barracks', 1.5, 'Delta Force', 'Assault team', 'Send them at a building the enemy holds: they go in by the door and throw everyone out, and close to it nobody inside can shoot back. Takes derricks and other sites twice as fast. Out in the open they are too few for a long fight. After it they patch themselves up. Can rebuild bridges, slowly.', { span: .15, storm: 1.5, raid: 1, mend: 36, paint: 1, hp: 190, speed: 6, cost: 350, time: 7, armor: 'inf', r: .6, turn: 12, capt: true, mk: 'inf', mo: { kit: 'delta' }, tags: ['inf'], w: W('bullet', 17, 17, .3, { proj: 'tracer' }) });
near('c_seal', 'c_ops', 'barracks', .7, 'Navy SEALs', 'Combat swimmers', 'Right-click a building or a parked jet: they set a charge in three seconds and get clear before it goes off. Three bring down a power plant, one a jet. One charge every 25 s. They swim. In the water the enemy sees them only from 5 m, on land from 12 m. Unseen, they hold their fire until you give them a target. After a fight they patch themselves up.', { swim: 1, c4: { dmg: 900, plant: 3, fuse: 5, cd: 25 }, infil: 12, quiet: 20, mend: 36, paint: 1, hp: 160, speed: 6, cost: 500, time: 10, armor: 'inf', r: .6, turn: 12, mk: 'inf', mo: { kit: 'seal' }, tags: ['inf'], w: W('bullet', 17, 17, .3, { proj: 'tracer' }) });
near('c_littlebird', 'c_ops', 'airfield', 1, 'Little Bird', 'Light assault helicopter', 'Takes four soldiers, who sit outside and shoot in flight, and ropes them down in a second. Empty, it fires its own miniguns, and rockets at tanks and buildings. Circles its target and throws flares against missiles. Badly hit, it flies to the nearest airfield by itself, is repaired and comes back. The fastest way in, but two air defenses together bring it down.', { hp: 440, flares: 4.5, nimble: .7, strafe: 13, limp: .35, speed: 23, cost: 700, time: 10, fly: true, alt: 6, armor: 'air', r: 1.6, carry: 4, doors: 4, ropes: 1, benches: 1, paint: 1, mk: 'heli', mo: { type: 'littlebird' }, tags: ['air', 'heli'], w: W('bullet', 9, 19, .09, { proj: 'tracer' }), w2: W('rocket', 45, 19, 2.4, { splash: 2.5, hard: 1, proj: 'rocket' }) });
near('r_robot', 'r_tank', 'factory', 1.6, 'Robot Tank', 'Crewless breacher', 'A T-72 hull with nobody inside: dozer blade, boxed armor and a short 125 mm gun that wrecks buildings and infantry up close and also hurts the men inside a building. Steered by radio: without one of your crewed tanks within 40, or while jammed, it stops and holds its fire.', { leash: 40, front: 1, era: 12, hp: 860, speed: 8, cost: 850, time: 11, armor: 'heavy', r: 1.9, mk: 'tank', mo: { type: 'robotank' }, tags: ['veh', 'tank'], w: W('cannon', 120, 15, 3.2, { proj: 'shell', splash: 2.5, vsInf: 2, bldBonus: 2.2, flush: 1 }) });
near('m_escort', 'm_tank', 'factory', 1.2, 'Escort Track', 'Tank escort', 'Type 100 support vehicle. Shoots down a missile or drone every 8 s, whether aimed at itself or at one of your vehicles within 12. Its 30 mm gun deals with infantry and drones. When it stands still a quadcopter goes up, and it sees 46 far. Finds hidden units.', { aps: 8, guard: 12, quad: 46, det: 18, escort: 5, hp: 780, speed: 9, cost: 1200, time: 15, armor: 'heavy', r: 1.9, mk: 'ifv', mo: { type: 'zcz100' }, tags: ['veh', 'ifv', 'line'], w: W('autocannon', 26, 21, .3, { aa: true, proj: 'tracer', vsInf: 1.7 }) });
near('k_k155', 'k_arty', 'factory', 2.2, '155 mm Howitzer', 'Shoot-and-move howitzer', 'The new tracked 155 mm gun with extended-range shells. After every shot it rolls to a new position by itself while it reloads, so the reply lands where it stood. Faster than the Koksan and quicker to reload, with less reach.', { link: 1, shift: 9, hp: 400, speed: 9.5, cost: 1350, time: 16, r: 1.9, mk: 'spg', mo: { type: 'juche155' }, tags: ['veh', 'arty'], w: W('arty', 150, 54, 5.5, { splash: 5, minRange: 13, proj: 'arc' }) });

/* What the second resource of a map buys, in the factories there and nowhere else (rust/src/sim/materials.rs):
   star metal in Starfall Basin, chips on Iron Circuit. `mat` is which, `ore` how much of it on top of the money.
   The Railgun and the Type-X are for whoever holds a site, the rest belongs to one nation or two, like its own
   upgrade further down (rust/src/sim/national.rs). */
const strange = (key, who, aw, name, cls, desc, o) => {
  for (const f of who) { const id = F[f].builder[0] + '_' + key; u(id, f, name, cls, desc, { ...o, ...(f === 'coalition' && o.usa), usa: undefined, mo: { type: key } }); F[f].trains.factory.push(id); F[f].armyW[id] = aw; }
};
const ALL = Object.keys(F), WEST = ['coalition', 'uk'];
strange('rail', ALL, 1.6, 'Railgun', 'Electromagnetic gun', 'Charges for a second, then its slug goes through everything in a line, however many stand there. Needs someone else\'s eyes at full range, and any tank that gets close kills it.', { mat: 'metal', ore: 15, hp: 360, speed: 8.5, cost: 1800, time: 21, r: 2.3, mk: 'spg', tags: ['veh', 'at'], w: W('cannon', 260, 46, 5.3, { proj: 'slug', pierce: 1, charge: 1.2, minRange: 8, bldBonus: 1.2 }), usa: { pdUp: { up: 'u_c_hvp', range: 22, reload: 4 } } });
strange('embt', WEST, 1.8, 'EMBT 140', 'Breakthrough tank', 'A 140 mm gun that outranges every other tank, behind star-metal armor. Active protection stops one missile or drone every 8 s. Lead with it.', { mat: 'metal', ore: 12, front: 1, aps: 8, hp: 1500, speed: 9, cost: 1700, time: 20, armor: 'heavy', r: 2.2, mk: 'tank', tags: ['veh', 'tank'], w: W('cannon', 200, 27, 2.8, { proj: 'shell', splash: 1.5 }) });
strange('t152', ['russia'], 1.8, 'T-14-152', 'Long-gun tank', 'The 152 mm gun drawn for the Armata, with a star-metal barrel. Its guided shells reach as far as your drones can see, so fly an Orlan ahead of it. Slow to reload: send others against infantry.', { mat: 'metal', ore: 14, aps: 10, hp: 1300, speed: 7, cost: 1800, time: 22, armor: 'heavy', r: 2.2, mk: 'tank', tags: ['veh', 'tank'], w: W('cannon', 250, 38, 4.8, { proj: 'shell', splash: 2.4, bldBonus: 1.2, vsInf: .6 }) });
strange('coil', ['meridian'], 1.6, 'Coil Launcher', 'Magnetic rocket launcher', 'Magnets throw the rocket out before its motor lights. No flame at the launcher, so no radar finds it. One heavy rocket after another at a very long range, but point defenses pick them off one by one.', { mat: 'metal', ore: 14, cold: 1, igps: 1, link: 1, hp: 340, speed: 9, cost: 1700, time: 20, r: 2.1, mk: 'truck', tags: ['veh', 'arty'], w: W('rocket', 190, 70, 3.6, { splash: 4.5, minRange: 16, spread: 2, proj: 'rocket', bldBonus: 1.2 }) });
strange('typex', ALL.filter(f => f !== 'coalition' && f !== 'russia'), 1.6, 'Type-X', 'Robot fighting vehicles', 'Three fast robots with autocannons for one price. Nobody inside, so they take nothing from your supply chain. Thin skin: keep them moving.', { mat: 'chips', ore: 12, lot: 3, nosup: 1, hp: 340, speed: 13, cost: 450, time: 18, r: 1.5, mk: 'ifv', tags: ['veh', 'ifv', 'bot'], w: W('autocannon', 17, 21, .3, { aa: true, proj: 'tracer', heavy: 1 }) });
strange('rcv', ['coalition'], 1.4, 'RCV Pathfinder', 'Robot scouts', 'Two crewless scouts for one price. Every enemy they see is marked for your artillery and aircraft, and standing still they send up a drone on a tether. Light gun: let them look, not fight.', { mat: 'chips', ore: 12, lot: 2, nosup: 1, paint: 1, quad: 44, det: 18, hp: 380, speed: 13, cost: 600, time: 16, r: 1.5, mk: 'ifv', tags: ['veh', 'ifv', 'bot'], w: W('autocannon', 15, 20, .34, { aa: true, proj: 'tracer', heavy: 1 }) });
strange('courier', ['russia'], 1.4, 'Courier', 'Robots with a charge', 'Four small tracked robots for one price, each with a stack of anti-tank mines on its back. They drive into a bunker, a gun or a tank and go off. One use. Shoot them before they arrive.', { mat: 'chips', ore: 10, lot: 4, nosup: 1, hp: 170, speed: 11, cost: 250, time: 16, r: 1, turn: 6, mk: 'car', tags: ['veh', 'bot'], w: W('kamikaze', 420, 2.6, 1, { splash: 4.5, bldBonus: 1.9 }) });
strange('otto', WEST, 1.6, 'Ottokar', 'Missile tank destroyer', 'Six Brimstones in one salvo, and each finds a target of its own. They never miss. Then a long reload, so shoot and pull back.', { mat: 'chips', ore: 12, split: 1, excal: 1, hp: 420, speed: 11, cost: 1500, time: 17, r: 1.9, mk: 'spg', tags: ['veh', 'at'], w: W('missile', 105, 36, 13, { proj: 'rocket', burst: 6, burstGap: .3, splash: 1.2, minRange: 8 }) });

/* Units that only their best-fitting general fields; the rest of the roster is shared. `only` lists all of a general's own units, the signature first. */
const OWN = {
  c_air: ['c_f47', 'c_f35', 'c_cca'], c_armor: ['c_m1e3', 'c_guardian'], c_ops: ['c_delta', 'c_seal', 'c_littlebird', 'c_gunship', 'c_valor'],
  m_tank: ['m_escort', 'm_armata'], m_arty: ['m_smerch'], m_air: ['m_j20', 'm_hive'],
  a_swarm: ['a_shahed'], a_demo: ['a_vbied', 'a_sapper'], a_ghost: ['a_van'],
  b_armour: ['b_ajax', 'b_mlrs'], b_air: ['b_f35b'], b_sf: ['b_sas'],
  r_tank: ['r_robot', 'r_t14'], r_arty: ['r_tos', 'r_geran'], r_vdv: ['r_spetsnaz', 'r_atlant'],
  k_arty: ['k_k155', 'k_kn25'], k_storm: ['k_storm', 'k_an2'], k_missile: ['k_hwasong'],
};
for (const g in OWN) { GENERALS[g].only = [GENERALS[g].sig, ...OWN[g]]; for (const id of OWN[g]) if (U[id]) U[id].gen = g; }

/* What each general does another way and so goes without: shared units, and buildings (by role) that would stand
   empty. Everything stays in the game; an empty list gives a general the nation's whole roster back. The campaign
   and armies without a general never lose anything. Everybody keeps a second income. `lacks` is what the lobby says about it. */
const WITHOUT = {
  c_air: ['c_abrams', 'c_reaper', 'c_medic', 'c_sniper', 'c_paladin', 'c_jammer', 'c_leonidas', 'c_altius'],
  c_armor: ['c_sniper', 'c_avenger', 'c_himars', 'c_leonidas', 'c_raptor', 'c_reaper', 'c_altius'],
  c_ops: ['c_ranger', 'c_medic', 'c_engineer', 'c_abrams', 'c_paladin', 'c_jammer', 'c_leonidas', 'c_apache', 'c_raptor', 'c_altius'],
  m_tank: ['m_hacker', 'm_medic', 'm_sniper', 'm_phl', 'm_wingloong', 'm_flanker', 'm_balloon', 'm_wolf', 'wolfbay', 'cyber'],
  m_arty: ['m_brem', 'm_phl', 'm_hind', 'm_flanker', 'm_balloon', 'm_wolf', 'wolfbay'],
  m_air: ['m_t90', 'm_hacker', 'm_sniper', 'm_brem', 'm_phl', 'm_wingloong'],
  a_swarm: ['a_technical', 'a_saboteur', 'a_breacher', 'a_scud', 'a_t55'],
  a_demo: ['a_mortar', 'a_saboteur', 'a_medic', 'a_sniper', 'tunnel'],
  a_ghost: ['a_medic', 'a_breacher', 'a_t55', 'a_fpv', 'a_scud', 'turret', 'bunker', 'tower'],
  b_armour: ['b_sniper', 'b_jackal', 'b_archer', 'b_typhoon', 'b_protector'],
  b_air: ['b_jackal', 'b_challenger', 'b_medic', 'b_sniper', 'b_dragonfire'],
  b_sf: ['b_warrior', 'b_challenger', 'b_dragonfire', 'b_typhoon'],
  r_tank: ['r_shturm', 'r_sniper', 'r_tigr', 'r_btr', 'r_krasukha', 'r_tornado', 'r_su34', 'r_su57', 'r_msta'],
  r_arty: ['r_motor', 'r_sniper', 'r_tigr', 'r_t90m', 'r_lancet', 'r_ka52', 'r_su57'],
  r_vdv: ['r_shturm', 'r_btr', 'r_bmp3', 'r_t90m', 'r_msta', 'r_krasukha', 'r_tornado', 'r_su34'],
  k_arty: ['k_sniper', 'k_bulsae', 'k_chonma', 'k_kamikaze', 'k_saetbyol'],
  k_storm: ['k_koksan', 'k_chonma', 'k_saetbyol'],
  k_missile: ['k_mortar', 'k_sniper', 'k_koksan'],
};
/* What nobody else in the game can do, and the one big thing given up for it. An ability on the power bar names its
   `power`; the rest is read by rust/src/sim/edges. Bots want `army` units that many times more. `lacks` finishes the sentence "Goes without ...". */
const EDGE = {
  c_air: { id: 'tanker', power: 'tanker', name: 'Tanker', desc: 'A KC-46 circles where you want it. Aircraft near it rearm and mend in the air and never have to go home.', army: { c_raptor: 2 }, lacks: 'tanks and howitzers' },
  c_armor: { id: 'thunder', power: 'thunder', name: 'Thunder Run', desc: 'Every tank and IFV around the spot charges: much faster, quicker on the trigger and harder to stop.', army: { c_abrams: 1.8, c_bradley: 1.5, c_m1e3: 1.5 }, lacks: 'rocket artillery, jets and drones' },
  c_ops: { id: 'raid', power: 'nightraid', name: 'Night Raid', desc: 'Delta drops into the enemy base at night, takes the commander and is flown out again.', army: { c_javelin: 3, c_delta: .4, c_humvee: 1.3, c_littlebird: 1.3, c_reaper: .4, c_gunship: .5 }, lacks: 'tanks, howitzers and fighters' },
  m_tank: { id: 'twin', name: 'Twin Line', desc: 'Every tank you order rolls out as two, and so do the escort and anti-aircraft tracks beside it.', n: 2, tag: 'line', army: { m_99a: 1.4, m_t90: 1.4 }, lacks: 'jets, drones and field medics' },
  m_arty: { id: 'tot', power: 'tot', name: 'Time on Target', desc: 'Every gun and launcher in reach fires at one spot, and all of it lands in the same second.', lacks: 'jets and helicopters' },
  m_air: { id: 'wing', name: 'Wing Swarm', desc: 'Z-10s in a fight drop pairs of attack drones that go for whatever they are fighting.', from: 'm_hind', unit: 'm_micro', n: 2, every: 5, army: { m_hind: 1.5, m_kornet: 2 }, lacks: 'tanks and rocket artillery' },
  a_swarm: { id: 'hive', name: 'Every House a Hive', desc: 'Every house your fighters hold sends out attack drones at whatever comes near.', unit: 'a_hornet', every: 10, r: 45, most: 2, lacks: 'tanks, Technicals and Scuds' },
  a_demo: { id: 'bomb', name: 'Everything Is a Bomb', desc: 'Your vehicles and buildings blow up when they are destroyed, or the moment you say so.', veh: [110, 5], bld: [260, 10], fuse: 2, order: 2, lacks: 'tunnels, medics and mortars' },
  a_ghost: { id: 'carjack', name: 'Carjack', desc: 'Your fighters climb into crippled enemy vehicles and drive them away. They are yours for good.', under: .2, r: 6, secs: 4, hp: .3, lacks: 'gun nests, bunkers and tanks of your own' },
  b_armour: { id: 'regiment', name: 'Back to the Regiment', desc: 'A lost tank or IFV comes back once, with its rank and half its health. The workshop takes two at a time.', tags: ['tank', 'ifv'], secs: 100, hp: .5, most: 2, army: { b_challenger: 2.5, b_warrior: 2 }, lacks: 'jets and drones' },
  b_air: { id: 'cabrank', name: 'Cab Rank', desc: 'Jets circle over your troops and hit whatever they are fighting, without being told.', r: 40, army: { b_typhoon: 2, b_wildcat: 1.5 }, lacks: 'tanks, rocket artillery and medics' },
  b_sf: { id: 'eyes', name: 'Eyes On', desc: 'Soldiers point a laser at a target, and a missile comes for it. Nobody sees who called.', r: 34, secs: 3, cd: 26, dmg: 500, bld: 800, army: { b_sas: .8, b_jackal: 2.5, b_bush: .3, b_wildcat: 2, b_archer: 2, b_nlaw: 1.5, b_stormer: .5, b_protector: .3 }, lacks: 'tanks, IFVs and jets' },
  r_tank: { id: 'roller', name: 'Steamroller', desc: 'Tanks drive straight over walls, soldiers and light vehicles, and ram through defenses.', tag: 'tank', crush: 250, ram: 450, army: { r_t72: 2, r_t90m: 1.6, r_bmpt: .6 }, lacks: 'artillery and jets' },
  r_arty: { id: 'scorch', name: 'Scorched Earth', desc: 'The ground burns where your shells land, and nobody can stay there.', secs: 10, dps: 20, army: { r_shturm: .2, r_kornet: 3, r_msta: 2.6, r_tos: 1, r_t72: 1.1, r_btr: 1.2, r_geran: .5 }, lacks: 'helicopters, stealth jets and heavy tanks' },
  r_vdv: { id: 'jump', name: 'Everything Jumps', desc: 'Everything you train comes down by parachute at the rally point, wherever you can see. Only the T-72B3 is too heavy and drives.', secs: 6, army: { r_bmd4: 1.5 }, lacks: 'artillery and modern tanks' },
  k_arty: { id: 'dugin', name: 'Into the Mountain', desc: 'Guns dig in: aircraft cannot find them, shells hardly hurt them, and they reach farther.', secs: 6, out: 4, take: .3, range: 1.2, near: 12, lacks: 'snipers, attack drones and modern tanks' },
  k_storm: { id: 'dig', name: 'Tunnel Anywhere', desc: 'Storm Corps digs a way out of the tunnels where it stands, even in the enemy base.', secs: 10, cost: 400, hp: 700, most: 3, army: { k_storm: 3 }, lacks: 'heavy guns, strike drones and modern tanks' },
  k_missile: { id: 'shells', name: 'Shell Game', desc: 'Nobody sees your launchers until they fire. Then they drive off and leave a dummy behind.', show: 6, near: 12, dummy: 20, lacks: 'howitzers, mortars and snipers' },
};
for (const g in EDGE) { const { lacks, ...edge } = EDGE[g]; Object.assign(GENERALS[g], { edge, lacks }); }
for (const g in WITHOUT) GENERALS[g].without = WITHOUT[g];
/* Where one of the powers does: the general's own card for it, with units of
   his list worth about the same. */
const RAID = { tunnelraid: { desc: 'Eight riflemen and four RPG teams come up out of a tunnel at the target.', units: [['k_rifle', 8], ['k_rpg', 4]] } };
const CALLS = {
  m_air: { reserve: { desc: 'Five ZBL-08s and a PGL-625 arrive at your headquarters and attack-move to the target.', units: [['m_btr', 5], ['m_tunguska', 1]] } },
  m_arty: { recon: { name: 'Yaogan Pass', desc: 'A radar satellite passes over: a large area is revealed for 25 seconds, and enemy buildings in it are marked for 30.' } },
  r_tank: { gunships: { name: 'Alligator Flight', desc: 'Three Ka-52s arrive at your headquarters and attack-move to the target.', units: [['r_ka52', 3]] }, shturmwave: { name: 'Motor Rifle Wave', desc: 'Eight motor riflemen and two Kornet teams muster at your headquarters and attack-move to the target.', units: [['r_motor', 8], ['r_kornet', 2]] } },
  r_vdv: { shturmwave: { name: 'Airborne Wave', desc: 'A BMD-4M and five motor riflemen muster at your headquarters and attack-move to the target.', units: [['r_bmd4', 1], ['r_motor', 5]] } },
  a_demo: { convoy: { name: 'Martyr Convoy', desc: 'Four Technicals and two Breachers arrive at your headquarters and attack-move to the target.', units: [['a_technical', 4], ['a_breacher', 2]] } },
  b_armour: { ukcolumn: { name: 'Regimental Battlegroup', desc: 'Two Challenger 3s, a Warrior and an RCH 155 arrive at your headquarters and attack-move to the target.', units: [['b_challenger', 2], ['b_warrior', 1], ['b_rch', 1]] } },
  b_sf: { paradrop: { name: 'Pathfinder Drop', desc: 'Two SAS Patrols, two rifle sections and two NLAW teams parachute onto the target.', units: [['b_sas', 2], ['b_rifle', 2], ['b_nlaw', 2]] } },
  k_arty: RAID, k_missile: RAID,
};
for (const g in CALLS) GENERALS[g].calls = CALLS[g];
/* Where the nation's opening hands out something a general goes without. */
GENERALS.a_swarm.opening = { units: [{ id: 'a_militia' }, { id: 'a_militia' }, { id: 'a_militia' }, { id: 'a_militia' }], plan: 'Four militia cells start in the field, and there is no power grid to hit. For the first five minutes Tunnel Entrances cost half, drones 25% less, and infantry trains 25% faster. Move into the houses along the way: each one you hold sends out drones.' };
GENERALS.a_demo.opening = { units: [{ id: 'a_technical' }, { id: 'a_militia' }, { id: 'a_militia' }], plan: 'A Technical and two militia cells start in the field, and there is no power grid to hit. For the first five minutes infantry trains 25% faster. Get cars out early and drive them into whatever holds.' };
GENERALS.a_ghost.opening = { units: [{ id: 'a_bike' }, { id: 'a_militia' }, { id: 'a_militia' }], plan: 'A Rocket Bike and two militia cells start in the field, and there is no power grid to hit. For the first five minutes Tunnel Entrances cost half and infantry trains 25% faster. Cripple their vehicles and stay close: your fighters bring them home.' };
GENERALS.c_ops.opening = { units: [{ id: 'c_humvee', kit: 'scout' }, { id: 'c_delta' }], plan: 'A Humvee with a recon drone and a Delta team start with you. For the first five minutes Humvees and drones cost 30% less, and the Airfield goes up 30% faster for 25% less. Get it early: helicopters carry your soldiers everywhere.' };
GENERALS.c_armor.opening = { win: 'You win at full speed.', units: [{ id: 'c_bradley' }, { id: 'c_ranger' }], mods: { cost: { c_bradley: .8 }, time: { factory: .7 } }, armyW: { c_ranger: 1.2, c_bradley: 1.6, c_abrams: 1.4 }, plan: 'A Bradley and a Raider team start with you. For the first five minutes Bradleys cost 20% less and the Motor Pool goes up 30% faster. Research Thunder Run there, keep your armor together and send it in at full speed.' };
GENERALS.b_armour.opening = { win: 'Your losses come back.', units: [{ id: 'b_warrior' }, { id: 'b_rifle' }], armyW: { b_warrior: 1.5, b_challenger: 1.3, b_rifle: .8 }, plan: OPENING.uk.plan.replace('A Jackal and a Rifle Section', 'A Warrior and a Rifle Section').replace('Few units, every one worth bringing home.', 'Attack early: a lost tank or IFV comes back once.') };
GENERALS.m_tank.opening = { mods: { cost: { factory: .75, aa: .8 }, time: { factory: .7 } }, armyW: { m_conscript: .8, m_btr: .7, m_t90: 2, m_99a: 1.5 }, plan: 'A Command Track rolls out with your builder. For the first five minutes the Tank Works goes up 30% faster for 25% less, and air defense costs 20% less. Tanks, Escort Tracks and anti-aircraft tracks come out in pairs: send them together, around the Command Track. A Heavy Industry Complex earns money for every tank you keep alive.' };
GENERALS.r_tank.opening = { win: 'You win by driving through.', units: [{ id: 'r_t72' }, { id: 'r_motor' }], mods: { cost: { r_t72: .9 }, time: { factory: .85 } }, armyW: { r_t72: 1.5, r_t90m: 1.3 }, plan: 'A T-72B3 and a motor rifle team start with you. For the first five minutes T-72B3s cost 10% less and the Armour Works goes up 15% faster. Drive over soldiers, wire and walls, and straight through gun positions.' };
GENERALS.b_air.opening = { units: [{ id: 'b_rifle' }, { id: 'b_nlaw' }, { id: 'b_sapper' }], mods: { ...OPENING.uk.mods, cost: { airfield: .7 }, time: { ...OPENING.uk.mods.time, airfield: .7 } }, plan: OPENING.uk.plan.replace('A Jackal and a Rifle Section start with you, both Elite.', 'A Rifle Section, an NLAW team and a Royal Engineer start with you, all Elite.').replace('Few units, every one worth bringing home.', 'The Airfield costs 30% less and goes up 30% faster: the sooner jets circle over your troops, the better.') };
GENERALS.b_sf.opening = { units: [{ id: 'b_sas' }, { id: 'b_sas' }], plan: OPENING.uk.plan.replace('A Jackal and a Rifle Section start with you, both Elite.', 'Two SAS Patrols start with you, both Elite. Stand them still in sight of something worth a missile.') };
GENERALS.r_arty.opening = { units: [{ id: 'r_msta' }, { id: 'r_shturm' }], plan: OPENING.russia.plan.replace('An Orlan-10 is already up with two motor riflemen under it.', 'A Msta howitzer and an assault team start with you.').replace('Drones find, guns finish, the infantry walks in after.', 'Whatever your shells hit keeps burning.') };
GENERALS.r_vdv.opening = { mods: { cost: { r_orlan: .6 }, time: { inf: .8 } }, plan: 'An Orlan-10 is already up with two motor riflemen under it. For the first five minutes Orlans cost 40% less and infantry trains 20% faster. Set the rally point where the Orlan or your men can see: everything you train but the T-72B3 comes down there by parachute.' };
GENERALS.m_arty.opening = { units: [{ id: 'm_msta' }], plan: OPENING.meridian.plan.replace('A Command Track rolls', 'A PLZ-05 howitzer rolls').replace('Keep the mass around the Command Track and under the umbrella.', 'Research Time on Target in the factory early, and add guns.') };
GENERALS.k_storm.opening = { units: [{ id: 'k_storm' }, { id: 'k_rifle' }, { id: 'k_rifle' }], plan: 'A Storm Corps team and two riflemen start with you. For the first five minutes Infiltration Tunnels cost 40% less. Put one up at home, sneak the team up to the enemy base and dig: soldiers you send into that hole go down at home and come up there.' };
GENERALS.m_air.opening = { units: [{ id: 'm_hind' }], plan: OPENING.meridian.plan.replace('A Command Track rolls out with your builder.', 'A Z-10 flies out with your builder.').replace('Keep the mass around the Command Track and under the umbrella.', 'Keep the Z-10 where the fighting is: it drops a new pair of attack drones every few seconds.') };
GENERALS.k_missile.opening = { units: [{ id: 'k_tractor' }, { id: 'k_rifle' }, { id: 'k_rifle' }], plan: OPENING.korea.plan.replace('Three riflemen and a mortar team start', 'A rocket trailer and two riflemen start').replace('cost 25% less, Infiltration Tunnels 40% less and mortar teams 20% less. Dig the guns in, then bury', 'cost 25% less and Infiltration Tunnels 40% less. Fire, drive off and let them shoot at the dummy, then bury') };

const BR = {
  /* one to start with and two more, at least 60 apart; the third costs 1000 on top */
  hq: { size: 6, hp: 12000, cost: 2500, time: 50, power: 5, sight: 40, max: 3, apart: 60, extra: 1000 },
  power: { size: 4, hp: 2500, cost: 700, time: 14, power: 6 },
  depot: { size: 5, hp: 4000, cost: 1200, time: 18, power: -1 },
  barracks: { size: 4, hp: 3500, cost: 500, time: 12, power: -1 },
  factory: { size: 6, hp: 5000, cost: 1600, time: 22, power: -2 },
  airfield: { size: 9, hp: 4500, cost: 1800, time: 26, power: -3, req: 'factory', slots: 4 },
  tech: { size: 4, hp: 3500, cost: 1800, time: 26, power: -3, req: ['factory', 'airfield'] },
  turret: { size: 2, hp: 3000, cost: 700, time: 10, power: -1, sight: 34, det: 12, req: ['barracks', 'factory'], w: W('cannon', 90, 30, 1, { proj: 'shell', vsInf: 2.2 }) },
  aa: { size: 2, hp: 2500, cost: 800, time: 10, power: -2, sight: 38, req: ['barracks', 'factory', 'airfield'], w: W('sam', 85, 36, 1.5, { aa: true, ag: false, proj: 'missile' }) },
  dropzone: { size: 4, hp: 2500, cost: 1500, time: 18, power: -1, req: 'tech' },
  relay: { size: 3, hp: 2200, cost: 1600, time: 20, power: -3, req: 'tech', sight: 44, det: 30 },
  fb_cram: { size: 2, hp: 3400, cost: 500, time: 9, power: -2, sight: 36, det: 12, up: 1, pd: { range: 26, reload: .55, mag: 8, rearm: 8 }, w: W('autocannon', 18, 28, .12, { aa: true, ag: false, proj: 'tracer', heavy: 1 }) },
  fb_tow: { size: 2, hp: 3400, cost: 500, time: 9, power: -1, sight: 38, det: 12, up: 1, w: W('missile', 150, 36, 2.4, { proj: 'missile' }) },
  fb_radar: { size: 2, hp: 3000, cost: 400, time: 9, power: -2, sight: 46, det: 34, up: 1, cbr: 95 },
  /* a howitzer dug in to command the ground below; each nation's own gun is set further down */
  hillgun: { size: 2, max: 4, hp: 3200, cost: 700, time: 12, power: 0, sight: 32, det: 10, up: 1, req: ['barracks', 'factory'], w: W('arty', 120, 40, 5.5, { splash: 5, minRange: 10, proj: 'arc', hill: 1 }) },
  heavy: { size: 6, hp: 5500, cost: 1800, time: 26, power: -4, req: 'factory', excl: 'cyber' },
  cyber: { size: 4, hp: 3000, cost: 1600, time: 22, power: -3, req: 'tech', excl: 'heavy', income: 40 },
  pillbox: { size: 2, hp: 3600, cost: 350, time: 8, power: 0, sight: 30, det: 10, req: 'barracks', gar: 4 },
  tunnel: { size: 2, hp: 1800, cost: 450, time: 9, power: 0, sight: 22, req: 'barracks', stealth: 1, net: 12 },
  market: { size: 4, hp: 3200, cost: 1500, time: 20, power: 0, req: 'tech', income: 26 },
  gas: { size: 5, hp: 3600, cost: 1500, time: 20, power: -2, req: 'factory', income: 16, site: 12 },
  pit: { size: 5, hp: 5000, cost: 1000, time: 16, power: 0, req: 'barracks', gar: 6, work: 1, worker: 6 },
  uor: { size: 5, hp: 3200, cost: 1400, time: 18, power: -2, req: 'factory', income: 14, refund: 200 },
  wolfbay: { size: 4, hp: 3800, cost: 2200, time: 28, power: -4, req: 'tech', bw: 6 },
  decoy: { size: 2, hp: 160, cost: 100, time: 4, power: 0, sight: 6, soft: 1, bait: 1 },
  super: { size: 6, hp: 6000, cost: 5000, time: 60, power: -8, req: 'tech', sight: 30, uniq: 1 },
  intel: { size: 5, hp: 4500, cost: 4200, time: 45, power: -6, req: 'tech', sight: 30, uniq: 1 },
  ied: { size: 1, hp: 60, cost: 120, time: 3, power: 0, sight: 8, stealth: 1, soft: 1, mine: { r: 2.6, dmg: 380, splash: 4.5 } },
  /* static defenses any builder can put up */
  bunker: { size: 2, hp: 3400, cost: 500, time: 10, power: 0, sight: 30, det: 10, req: 'barracks', gar: 4 },
  tower: { size: 2, hp: 1600, cost: 400, time: 8, power: 0, sight: 46, det: 18, req: 'barracks', gar: 2, tall: 1 },
  traps: { size: 2, hp: 1500, cost: 150, time: 4, power: 0, sight: 6, trap: 1, obst: 1 },
  /* field works an engineer lays by hand */
  mine: { size: 1, hp: 60, cost: 100, time: 2.5, power: 0, sight: 6, stealth: 1, soft: 1, field: 1, max: 12, mine: { r: 2.6, dmg: 340, splash: 4.5 } },
  sandbag: { size: 2, hp: 700, cost: 50, time: 3, power: 0, sight: 10, soft: 1, field: 1, obst: 1, bags: 4 },
  wire: { size: 2, hp: 400, cost: 75, time: 3, power: 0, sight: 6, soft: 1, field: 1, obst: 1, wire: 3 },
  mgnest: { size: 2, hp: 1500, cost: 300, time: 6, power: 0, sight: 30, field: 1, w: W('bullet', 13, 22, .14, { proj: 'tracer', vsInf: 1.3 }) },
};
const BINFO = {
  hq: ['Headquarters', 'Trains builders and haulers, takes in supplies. A second one keeps you in the match if the first falls.'], power: ['Power plant', 'Supplies power. Low power halves production and shuts down defenses.'],
  depot: ['Supply depot', 'Drop-off point for haulers. Comes with one free hauler.'], barracks: ['Infantry', 'Trains infantry.'],
  factory: ['Vehicles', 'Builds ground vehicles.'], airfield: ['Aircraft', 'Builds aircraft. Each airfield rearms four jets.'],
  tech: ['Technology', 'Unlocks advanced units.'], turret: ['Ground defense', 'Engages ground targets automatically.'], aa: ['Air defense', 'Engages aircraft automatically.'],
  dropzone: ['Late economy', 'A cargo flight delivers $1,200 every 90 seconds. The aircraft can be shot down on the way in.'],
  relay: ['Network', 'Every enemy your team can see counts as marked for datalink. Enemy artillery that fires from the fog anywhere on the map is shown and marked for 15 seconds. General powers recharge 20% faster.'],
  fb_cram: ['Point defense', 'Shoots down rockets, artillery, mortar rounds and drones. Eight intercepts, then 8 seconds to reload: a salvo bigger than its magazine gets through. Cannot stop guided missiles or hit ground targets.'], fb_tow: ['Anti-armor', 'Long-range guided missiles against vehicles.'],
  hillgun: ['Artillery position', ''],
  fb_radar: ['Counter-battery radar', 'Shows and marks enemy artillery for 15 seconds the moment it fires. Idle Paladins and HIMARS in range fire back on their own. Detects hidden units.'],
  heavy: ['Macro commitment', 'Vehicles and aircraft cost 10% less and the Tank Works builds 20% faster. Cannot be combined with a Cyber Operations Hub.'],
  cyber: ['Economy and tech', 'Steady income. Unlocks Cyber Specialists, their Deep Cover upgrade and EMP shells for artillery. Cannot be combined with a Heavy Industry Complex.'],
  pillbox: ['Garrison', 'Holds four infantry teams. They fire from inside with extra range and cannot be hit until the pillbox falls.'],
  tunnel: ['Transport network', 'Units that enter one tunnel can leave from any other. Hidden from the enemy until detected.'],
  market: ['Economy and tech', 'Steady income and one of three upgrades. Opens the way to the strongest weapons and the Decoy Salvo.'],
  gas: ['Economy', 'Gas exports. Pays $16 every 2 seconds, and $12 more for every oil derrick and refinery you hold anywhere on the map.'],
  pit: ['Economy', 'Labour brigades. Up to six infantry go down the mine and each earns $6 every 2 seconds. Nobody fights from it, and if it is destroyed everyone inside is buried.'],
  uor: ['Economy', 'Urgent operational requirements. Pays $14 every 2 seconds, and while it stands the Treasury refunds 20% of the cost of every unit and building the enemy destroys.'],
  wolfbay: ['Autonomy', 'Builds Robot Wolves, unlocks the Jiu Tian drone carrier and supplies 6 bandwidth for autonomous units.'],
  decoy: ['Bait', 'Inflatable tank with a radar reflector. Autonomous units and bots take it for the real thing.'],
  super: ['Superweapon', ''],
  intel: ['Strategic intelligence', ''],
  ied: ['Hidden charge', 'Invisible until detected. Detonates under the first enemy vehicle to pass.'],
  bunker: ['Garrison', 'Holds four infantry teams. They fire from inside with extra range and cannot be hit until it falls.'],
  tower: ['Lookout', 'Sees far and spots hidden units. Two infantry teams can climb in and fire from the top with extra range.'],
  traps: ['Obstacle', 'Steel and concrete that stops vehicles dead. Infantry walk through. Engineers can clear it.'],
  mine: ['Field works', 'Anti-tank mine. Invisible until detected; blows up under the first enemy vehicle to pass. Up to 12 at a time.'],
  sandbag: ['Field works', 'Infantry standing in the line entrench at once and take 25% less damage from direct fire. Does not block movement.'],
  wire: ['Field works', 'Enemy infantry crossing it slow to a crawl. Vehicles flatten it.'],
  mgnest: ['Field works', 'Sandbagged machine gun. Cuts down infantry, needs no power.'],
};
for (const fk in F) for (const r in BR) {
  if (!F[fk].names[r]) continue;
  if (r !== 'hq' && !F[fk].builds.includes(r) && !BR[r].up && !(F[fk].eng || []).includes(r)) continue;
  const a = fk === 'ashfall', d = BR[r];
  B[fk + '_' + r] = {
    ...d, id: fk + '_' + r, role: r, f: fk, name: F[fk].names[r], kind: 'bld', armor: 'bld', tags: ['bld'],
    cls: BINFO[r][0], desc: fk === 'ashfall' && r === 'tech' ? 'Builds drones and unlocks the Black Market.' : BINFO[r][1],
    r: d.size * CS / 2, sight: d.sight || 26, hp: Math.round(d.hp * (a ? .8 : 1)), cost: Math.round(d.cost * (a ? .8 : 1) / 50) * 50, power: a ? 0 : d.power,
  };
}
B.ashfall_turret.w = W('autocannon', 22, 26, .22, { aa: true, proj: 'tracer', heavy: 1 });
/* airfields: half width x half depth, and the stands [x, z, facing in 15 degree steps] by what each nation flies */
const FIELDS = {
  coalition: [9, 18, [[2.3, 14, 18], [2.3, 6.3, 18], [2.3, -1.4, 18], [2.3, -9.1, 18]]],
  uk: [12, 10, [[-6.4, -1.3, 18], [-6.4, 6.3, 18], [4.4, -1.3, 18], [4.4, 6.3, 18]]],
  meridian: [15, 11, [[-8.9, 6.9, 6], [-8.9, -1.2, 6], [8.9, 6.9, 18], [8.9, -1.2, 18]]],
  russia: [10, 20, [[2.9, 15.7, 18], [2.9, 7.2, 18], [2.9, -1.3, 18], [2.9, -9.8, 18]]],
  korea: [8, 17, [[1.9, 13.6, 18], [1.9, 6.8, 18], [1.9, 0, 18], [1.9, -6.8, 18]]],
};
for (const f in FIELDS) { const [size, deep, stands] = FIELDS[f]; Object.assign(B[f + '_airfield'], { size, deep, stands, r: (size + deep) / 2 }); }
B.coalition_airfield.req = 'power';
Object.assign(B.meridian_barracks, { cost: 450, time: 10, hp: 4200 }); Object.assign(B.meridian_factory, { cost: 1500, time: 20, hp: 6000 }); Object.assign(B.meridian_airfield, { cost: 2000, time: 30 }); Object.assign(B.meridian_depot, { cost: 1300, time: 20, hp: 4600 }); Object.assign(B.meridian_tech, { time: 30 }); B.coalition_tech.bw = 2; B.coalition_relay.bw = 4; B.meridian_cyber.bw = 3; B.meridian_tech.bw = 1;
B.coalition_tech.desc = 'Unlocks advanced units and doctrines. Supplies 2 bandwidth for autonomous units.'; B.coalition_relay.desc += ' Supplies 4 bandwidth.'; B.meridian_cyber.desc += ' Supplies 3 bandwidth.'; B.coalition_tech.cost = 1600; B.ashfall_tech.req = 'barracks';
Object.assign(B.coalition_turret, { cost: 450, time: 8, power: 0, desc: 'Sandbagged gun pit. Upgrade it into a C-RAM, TOW, radar or howitzer firebase.', ups: ['fb_cram', 'fb_tow', 'fb_radar', 'hillgun'], w: W('bullet', 20, 24, .16, { aa: true, proj: 'tracer' }) });
B.ashfall_turret.camo = B.ashfall_aa.camo = 1; U.a_scud.camo = U.a_mortar.camo = 1;
B.ashfall_aa.w = W('autocannon', 26, 34, .16, { aa: true, ag: false, proj: 'tracer', heavy: 1 });
/* every soldier from a barracks digs in when left in place; an engineer's dig-in or a sandbag line gets them there faster */
export const DIG = { t: 8, fast: 2, k: .8 };
for (const fk in F) for (const id of F[fk].trains.barracks) { U[id].dig = 1; U[id].desc += ' Entrenches after 8 s in place: 20% less damage until it moves.'; }

/* power: the Coalition fields cheap gas turbines that go up fast, Meridian builds big coal blocks. Each can research a reactor that replaces the plant in the build menu. */
Object.assign(B.coalition_power, { cost: 600, time: 10, power: 6, desc: 'Trailer-mounted gas turbines. Cheap and quick to set up. Low power halves production and shuts down defenses.' });
Object.assign(B.meridian_power, { cost: 950, time: 18, power: 9, hp: 3200, desc: 'A coal-fired block. Costs more and takes longer than a turbine set, but one block carries half again as much load.' });
B.coalition_power2 = { ...B.coalition_power, id: 'coalition_power2', mdl: 'power2', name: 'Microreactor Plant', cost: 700, time: 12, power: 8, hp: 2900, needUp: 'u_c_reactor', desc: 'Three containerised microreactors. A third more power than a Turbine Plant for a little more money.' };
B.meridian_power2 = { ...B.meridian_power, id: 'meridian_power2', mdl: 'power2', name: 'Pebble-Bed Reactor', cost: 1100, time: 20, power: 12, hp: 3700, needUp: 'u_m_reactor', desc: 'A high-temperature pebble-bed reactor. A third more power than a Power Block for a little more money.' };
/* the building a player gets for a role: a researched reactor takes the power plant's place */
export const bldFor = (pl, r) => { const d = B[pl.f + '_' + r], u = r === 'power' && B[pl.f + '_power2']; return u && pl.up && pl.up[u.needUp] ? u : d; };
B.ashfall_super.req = B.ashfall_intel.req = 'market';
/* reconnaissance satellites: a launch countdown once built, then a short look at every enemy headquarters on each pass */
B.meridian_intel.sat = { launch: 90, every: 60, dur: 3, r: 38 }; B.coalition_intel.sat = { ...B.meridian_intel.sat, mark: 30, wideUp: 'u_c_persist', wide: 70 };
B.coalition_intel.desc = 'Launches a reconnaissance constellation. The rocket goes up 90 seconds after the complex is finished; from then on every enemy headquarters is revealed for 3 seconds once a minute, and every building the pass shows is marked for 30 seconds: datalinked fire hits it harder and guided rockets and Tomahawks aimed at it cannot be shot down. Lost if the complex is destroyed.';
B.meridian_intel.desc = 'Launches Yaogan reconnaissance satellites. The rocket goes up 90 seconds after the center is finished; from then on every enemy headquarters is revealed for 3 seconds once a minute. Lost if the center is destroyed.';
B.ashfall_intel.cls = 'Subversion'; B.ashfall_intel.desc = 'Threats, rumours and men on the inside. Unlocks Panic Broadcast: pick an enemy building, its crew abandons it within 8 seconds and it changes sides.';
B.coalition_super.desc = 'Calls a B-21 Raider strike: three bunker-busters that wreck anything under them. Fires burn in the craters for 20 seconds. Charges for five minutes after it is built, and every commander is warned when it goes up.';
B.meridian_super.desc = 'Launches a salvo of eight hypersonic glide vehicles over a wide area and leaves it burning. Charges for five minutes after it is built, and every commander is warned when it goes up.';
B.ashfall_super.desc = 'Launches a wave of twenty-four Shahed drones at a target area. Air defense can thin the wave. Every drone that gets through starts a fire. Charges for four and a half minutes after it is built, and every commander is warned when it goes up.';

/* United Kingdom, Russia, North Korea: base tweaks */
B.uk_aa.w = W('sam', 90, 40, 1.6, { aa: true, ag: false, proj: 'missile' }); B.uk_aa.desc = 'CAMM missiles reach farther than any other land air defense.';
B.russia_aa.w = W('sam', 100, 40, 1.8, { aa: true, ag: false, proj: 'missile' }); B.russia_aa.desc = 'Long-range surface-to-air missiles. Hits aircraft hard and far.';
B.korea_turret.w = W('arty', 110, 46, 5, { splash: 5, minRange: 10, proj: 'arc' }); Object.assign(B.korea_turret, { cost: 800, time: 12, hp: 3600, cls: 'Long-range artillery', desc: 'A gun dug into a hillside, firing from a hardened bunker. Outranges every other base defense, but cannot hit anything closer than 10 m.' });
/* the guns that command the ground below: `hill` is how far the dead ground grows for each metre of height (rust/src/sim/hillguns.rs) */
const HILL1 = 'Needs high ground: whatever stands still below it takes double damage.', HILL = 'Every metre of height adds 2.5% reach, up to 30%, and it sees that far down. It cannot hit the ground close below the cliff.';
const hillgun = (f, w, o, desc) => Object.assign(B[f + '_hillgun'], { tags: ['bld', 'arty'], w: W('arty', w.dmg, w.range, w.reload, { proj: 'arc', hill: 1, ...w.o }), desc: HILL1 + '\n' + desc + ' ' + HILL }, o);
hillgun('coalition', { dmg: 130, range: 40, reload: 5.5, o: { splash: 5, minRange: 10 } }, { hp: 3400, cost: 700, link: 1, excal: 3, opening: 3 },
  'An M777 in a HESCO ring. Its first three shells land at the same moment. Every third one is an Excalibur: it does not scatter and follows a vehicle. Answers enemy guns that a Radar Firebase finds.');
hillgun('uk', { dmg: 50, range: 36, reload: 6.5, o: { burst: 3, burstGap: .6, splash: 3.5, minRange: 7, hill: .5 } }, { hp: 3000, cost: 350, time: 8, opening: 5 },
  'Two L118 light guns side by side, firing in turn. The first five shells land at the same moment, then three at a time. They can be laid steeper than the big guns, so less of the ground below is safe from them.');
hillgun('russia', { dmg: 165, range: 46, reload: 7.5, o: { splash: 5.5, minRange: 14 } }, { hp: 3800, cost: 550, power: -1, dugin: .67, opening: 2 },
  'A 2A36 Giatsint-B dug deep into the earth. The longest reach and the heaviest shell of any gun position, but it fires slowly. Its first two shells land together. Artillery, rockets and drones do it a third less damage.');
hillgun('meridian', { dmg: 115, range: 40, reload: 6, o: { splash: 5, minRange: 11 } }, { hp: 3200, cost: 350, power: -1, mates: 15, opening: 3 },
  'A PL-66 behind rock-faced concrete. Its first three shells land at the same moment. Guns within 30 m of each other pick the same target, and each one nearby makes it fire 15% faster, up to 45%.');
hillgun('ashfall', { dmg: 85, range: 38, reload: 5.5, o: { splash: 4.5, minRange: 8 } }, { hp: 1900, cost: 250, stealth: 1, show: 6, opening: 4 },
  'A captured D-30 in a pit of rocks and tyres, under a net. Hidden from the enemy until it fires, then in plain sight for 6 seconds. Its first four shells land at the same moment. A lighter shell and thinner walls than the others.');
/* the American gun is out; the other nations' gun turrets take theirs as an upgrade once they are listed here */
const HILL_GUNS_OUT = ['uk', 'russia', 'meridian', 'ashfall', 'korea'];
for (const f of HILL_GUNS_OUT) if (f === 'korea') { B.korea_turret.w.hill = 1; B.korea_turret.desc = HILL1.replace('Needs', 'Best on') + '\n' + B.korea_turret.desc + ' ' + HILL; } else { B[f + '_turret'].ups = ['hillgun']; B[f + '_turret'].desc += ` Can be upgraded into a ${F[f].names.hillgun} that commands the ground below a hill.`; }
B.korea_power.desc = 'An old coal-fired plant. Cheap and slow to build. Low power halves production and shuts down defenses.'; Object.assign(B.korea_power, { cost: 600, time: 14 });
B.russia_heavy.desc = 'Vehicles and aircraft cost 15% less and the Armour Works builds 20% faster.';
B.uk_relay.desc = 'Every enemy your team can see counts as marked for datalink. Enemy artillery that fires from the fog anywhere on the map is shown and marked for 15 seconds. General powers recharge 20% faster.';
for (const f of ['uk', 'russia', 'korea']) B[f + '_intel'].sat = { launch: 90, every: 60, dur: 3, r: 38 };
B.uk_intel.desc = 'Uplinks to the Skynet military satellites and allied imagery. 90 seconds after the station is finished, every enemy headquarters is revealed for 3 seconds once a minute. Lost if the station is destroyed.';
B.russia_intel.desc = 'Launches Bars-M reconnaissance satellites. The rocket goes up 90 seconds after the cosmodrome is finished; from then on every enemy headquarters is revealed for 3 seconds once a minute. Lost if the cosmodrome is destroyed.';
B.korea_intel.desc = 'Launches a Malligyong reconnaissance satellite. The rocket goes up 90 seconds after the station is finished; from then on every enemy headquarters is revealed for 3 seconds once a minute. Lost if the station is destroyed.';
B.uk_super.desc = 'Calls a Storm Shadow strike package: eight cruise missiles that wreck the buildings under them. Charges for five minutes after it is built, and every commander is warned when it goes up.';
B.russia_super.desc = 'Launches an Oreshnik missile whose six warheads hit a wide area too fast for point defense. Charges for five minutes after it is built, and every commander is warned when it goes up.';
B.korea_super.desc = 'Fires a salvo of six Hwasong missiles that leave the target area burning. Charges for five minutes after it is built, and every commander is warned when it goes up.';

/* neutral */
B.derrick = { id: 'derrick', role: 'derrick', f: null, name: 'Oil Derrick', cls: 'Capturable', desc: 'Send rifle infantry to capture it. Pays $25 every 2 seconds.', kind: 'bld', armor: 'bld', tags: ['bld'], size: 2, r: 2.2, hp: 1200, cost: 0, time: 0, power: 0, sight: 20, neutral: true };

B.refinery = { id: 'refinery', role: 'derrick', mdl: 'refinery', f: null, name: 'Oil Refinery', cls: 'Capturable', desc: 'Send rifle infantry to capture it. Takes twice as long as a derrick and pays $90 every 2 seconds.', kind: 'bld', armor: 'bld', tags: ['bld'], size: 6, r: 6.6, hp: 6000, cost: 0, time: 0, power: 0, sight: 28, neutral: true, pay: 90, capT: 10 };

/* the sites of San Francisco: money from ports and data centres, points from landmarks */
B.port = { id: 'port', role: 'derrick', mdl: 'port', f: null, name: 'Port Terminal', cls: 'Capturable', desc: 'Send rifle infantry to capture it. Pays $60 every 2 seconds and counts 2 strategic points. Ships of its owner are repaired close by.', kind: 'bld', armor: 'bld', tags: ['bld'], size: 6, r: 5, hp: 4000, cost: 0, time: 0, power: 0, sight: 28, neutral: true, pay: 60, capT: 8 };
B.landmark = { id: 'landmark', role: 'derrick', mdl: 'landmark', f: null, name: 'Landmark', cls: 'Capturable', desc: 'Send rifle infantry to raise your flag. Pays nothing, but counts 4 strategic points.', kind: 'bld', armor: 'bld', tags: ['bld'], size: 4, r: 3.5, hp: 3000, cost: 0, time: 0, power: 0, sight: 34, neutral: true, pay: 0, capT: 6 };
B.depot = { id: 'depot', role: 'derrick', mdl: 'depot', f: null, name: 'Tech Campus', cls: 'Capturable', desc: 'Send rifle infantry to capture it. Pays $25 every 2 seconds and counts 1 strategic point.', kind: 'bld', armor: 'bld', tags: ['bld'], size: 4, r: 3.5, hp: 1800, cost: 0, time: 0, power: 0, sight: 20, neutral: true, pay: 25, capT: 5 };

/* a heavy gun that guards the ground round it, and a pad where your own forces send in heavy equipment */
B.heavygun = { id: 'heavygun', role: 'derrick', mdl: 'heavygun', f: null, name: 'Heavy Battery', cls: 'Capturable', desc: 'Three heavy guns in one turret. Send rifle infantry to capture it, three or more to take it from an enemy: the guns shell enemy ground forces, ships and buildings your side can see up to 100 m away, but nothing within 30 m. The crew itself sees 70 m; beyond that your units have to spot for it. A squad of enemy infantry storming it silences the guns, so leave a guard. Point defense can stop the shells.', kind: 'bld', armor: 'bld', tags: ['bld'], size: 6, r: 6, hp: 6000, cost: 0, time: 0, power: 0, sight: 70, neutral: true, pay: 0, capT: 12 };
B.landpad = { id: 'landpad', role: 'derrick', mdl: 'landpad', f: null, name: 'Reinforcement Pad', cls: 'Capturable', desc: 'Send rifle infantry to capture it: one is enough while it is free, three or more to take it from an enemy. Every 90 seconds a helicopter of your nation sets down a vehicle you cannot build, free of charge and outside your supply limits. Enemies at the pad stop the clock, and the helicopter can be shot down.', kind: 'bld', armor: 'bld', tags: ['bld'], size: 6, r: 6, hp: 4000, cost: 0, time: 0, power: 0, sight: 28, neutral: true, pay: 0, capT: 8 };
/* the high plateau of Falkenjoch: each does something for its holder (rust/src/sim/strongholds.rs) */
const hold = (id, name, desc, size, r, hp, pay, capT, sight) => (B[id] = { id, role: 'derrick', mdl: id, f: null, name, cls: 'Capturable', desc: 'Send rifle infantry to capture it. ' + desc, kind: 'bld', armor: 'bld', tags: ['bld'], size, r, hp, cost: 0, time: 0, power: 0, sight, neutral: true, pay, capT });
hold('airhead', 'Mountain Airfield', 'Every 90 seconds a transport drops a squad here for its holder: infantry, and an armored vehicle on every third flight.', 8, 7, 6000, 0, 10, 30);
hold('battery', 'Fortress Gun', 'A heavy gun in an armored cupola that shells everything hostile within 70. It cannot hit anything closer than 16. Knock it out and it stays silent until someone captures it again.', 5, 4.5, 6000, 0, 8, 30);
B.fortgun = { ...B.battery, id: 'fortgun', mdl: 'fortgun', name: 'Fortress Gun', cls: 'Heavy gun', desc: 'Shells everything hostile within 70, but nothing closer than 16. The battery it stands on can be captured.', size: 3, r: 3, sight: 46, pay: 0, w: { type: 'arty', dmg: 190, range: 70, reload: 6, splash: 6, minRange: 16, proj: 'arc' } };
hold('radar', 'Summit Radar', 'Its holder sees everything within 110 and spots hidden units within 60.', 5, 4.5, 3000, 0, 6, 110);
hold('hospital', 'Alpine Hospital', 'Heals its holder\'s infantry within 45 by 2% a second and vehicles by 1%.', 5, 4.5, 3000, 0, 6, 24);
hold('armsworks', 'Tank Works', 'Rolls out a battle tank for its holder every two and a half minutes, free of charge.', 6, 6, 6000, 0, 10, 24);
hold('bunker', 'Command Bunker', 'The powers of its holder\'s general recharge half again as fast.', 5, 4.5, 6000, 0, 8, 24);
hold('bank', 'Gold Reserve', 'Pays $150 every 2 seconds, more than any other site.', 5, 4.5, 5000, 150, 10, 24);
/* star metal: a building for the plot beside a crash site (rust/src/sim/materials.rs), the same for every nation */
B.mine = { id: 'mine', role: 'starmine', mdl: 'metalmine', f: null, name: 'Star-Metal Mine', cls: 'Crash site', desc: 'Goes on the plot beside a crash site and nowhere else. Brings everyone on your side 10 star metal a minute, 20 at the great crater. It buys machines and upgrades only your nation makes of it, or sells for $30 each. Whoever has the mine has the site: guard it.', kind: 'bld', armor: 'bld', tags: ['bld'], plot: 1, mat: 'metal', size: 6.5, deep: 5.5, r: 6, hp: 3600, cost: 1200, time: 20, power: 0, sight: 26, pay: 0 };
hold('fab', 'Chip Plant', 'Brings everyone on its side 10 chips a minute, 20 from the great one in the city. They buy robots and upgrades only your nation makes of them. Or sell them for $30 each, here or at your headquarters.', 6, 6.2, 5000, 0, 10, 26);
B.fab.mdl = 'chipfab';
hold('lockhouse', 'Lock House', 'Collects the toll of one side of the locks. A team that holds the houses on both banks shuts the locks to enemy ships.', 5, 4.5, 5000, 75, 8, 46);

/* civilian buildings on the map: empty and untouchable until infantry move in, then they fire out and the building can be shot down.
   tall ones (two storeys or more) give their garrison extra sight and range */
const civ = (type, name, gar, hp, tall) => (B['civ_' + type] = { id: 'civ_' + type, role: 'civ', civ: 1, f: null, name, cls: tall ? 'Tall building · garrison' : 'Civilian building · garrison', desc: `Holds ${gar} infantry teams. They fire out and cannot be hit until it falls.` + (tall ? ' High floors give extra sight and range.' : ''), kind: 'bld', armor: 'bld', tags: ['bld'], size: 4, r: 3, hp, cost: 0, time: 0, power: 0, sight: 0, gar, tall: tall ? 1 : 0 });
civ('house', 'House', 3, 900); civ('house2', 'Two-storey House', 4, 1200, 1); civ('shop', 'Shop', 4, 1000); civ('apt', 'Apartment Block', 6, 1800, 1);
civ('warehouse', 'Warehouse', 6, 1600); civ('tower', 'Tower', 2, 700, 1); civ('station', 'Fuel Station', 3, 800);
Object.assign(civ('fort', 'Strongpoint', 4, 3600, 1), { mdl: 'fort', cls: 'Strongpoint · garrison', desc: 'A sandbagged blockhouse that takes three times the punishment of a house. Holds 4 infantry teams, who fire out with extra sight and range and cannot be hit until it falls.' });

civ('flats', 'Flats', 5, 1500, 1); civ('terrace', 'Painted Ladies', 6, 1400, 1); civ('high1', 'Office Tower', 8, 3000, 1); civ('high2', 'Office Tower', 8, 3000, 1); civ('high3', 'Office Block', 8, 2600, 1);
civ('pyramid', 'Pyramid Tower', 8, 4200, 1); civ('ferry', 'Ferry Building', 8, 3200, 1); civ('cityhall', 'City Hall', 10, 4200, 1); civ('coit', 'Hilltop Tower', 3, 2200, 1); civ('cellhouse', 'Alcatraz Cellhouse', 10, 4200, 1); civ('palace', 'Palace of Fine Arts', 5, 2400);
/* the towns and villages of Falkenjoch */
civ('church', 'Village Church', 5, 2600, 1); civ('chalet', 'Chalet', 4, 1200, 1); civ('timber', 'Half-timbered House', 4, 1300, 1); civ('gable', 'Merchant House', 5, 1500, 1); civ('barn', 'Barn', 5, 1100); civ('rathaus', 'Town Hall', 8, 3400, 1); civ('keep', 'Castle', 10, 6000, 1);
/* the corners of the Panama Canal: Panama City, Colon, Fort Sherman, Howard Field */
civ('twist', 'Twisted Tower', 8, 4200, 1); civ('sail', 'Bay Tower', 8, 4000, 1); civ('twins', 'Podium Towers', 10, 4400, 1); civ('condo', 'Apartment Tower', 6, 2600, 1); civ('pointtower', 'Apartment Tower', 6, 2600, 1); civ('banktower', 'Bank Tower', 8, 3200, 1); civ('office', 'Office Block', 6, 2200, 1); civ('midrise', 'Apartment House', 6, 1900, 1); civ('mall', 'Shopping Center', 8, 2400);
civ('arcade', 'Arcaded House', 5, 1400, 1); civ('cornerhouse', 'Corner House', 5, 1500, 1); civ('tenement', 'Tenement', 6, 1800, 1); civ('steeple', 'Stone Church', 5, 2800, 1); civ('oldhotel', 'Waterfront Hotel', 8, 3200, 1); civ('freezone', 'Free Zone Warehouse', 6, 2000);
civ('barracks', 'Canal Zone Barracks', 6, 1600, 1); civ('casemate', 'Old Coastal Battery', 8, 5200); civ('quonset', 'Quonset Hut', 4, 900); civ('lookout', 'Lookout Tower', 2, 700, 1);
civ('hangar', 'Hangar', 8, 3000); civ('ctower', 'Control Tower', 3, 1400, 1); civ('quarters', 'Base Quarters', 5, 1200, 1);

export const POW = {
  recon: { name: 'Satellite Scan', desc: 'Reveal a large area for 25 seconds. Enemy buildings in it are marked for 30 seconds: datalinked fire hits them harder.', cd: 80, init: 20, r: 44 },
  strike: { name: 'Raptor Strike', desc: 'A pair of Raptors drops guided bombs on the target.', cd: 170, init: 210, r: 11, dmg: true },
  carpet: { name: 'Carpet Bombing', desc: 'A B-52 lays a long line of bombs through the target.', cd: 260, init: 360, r: 16, dmg: true },
  airdrop: { name: 'Armor Airdrop', desc: 'A C-17 parachutes two Abrams and a Bradley onto the target.', cd: 260, init: 300, r: 9 },
  nightraid: { name: 'Night Raid', desc: 'Eight Delta rope down where you click. The lights go out there first, and jets hit up to three air defenses. 45 seconds later a Chinook picks them up at the same place: everyone who gets home gains a rank. The prize: hold an enemy headquarters for 8 seconds and they take its commander. Fly him out, and you get $1,500 and that enemy has no powers for 90 seconds.', cd: 260, init: 300, r: 16, warn: 1 },
  dronestrike: { name: 'Reaper Strike', desc: 'Three Hellfires from orbiting drones hit the largest targets in the area.', cd: 140, init: 200, r: 12, dmg: true },
  repair: { name: 'Field Repairs', desc: 'Restore half health to your units in the area.', cd: 120, init: 120, r: 20 },
  barrage: { name: 'Artillery Barrage', desc: 'Sixteen heavy shells land on the target over six seconds.', cd: 190, init: 220, r: 14, dmg: true },
  firestorm: { name: 'Thermobaric Strike', desc: 'A single fuel-air rocket burns out everything in a wide radius.', cd: 270, init: 380, r: 15, dmg: true },
  reserve: { name: 'Reserve Column', desc: 'Three Type 96Bs and two ZBL-08s arrive at your headquarters and attack-move to the target.', cd: 260, init: 300, r: 8 },
  gunships: { name: 'Gunship Wing', desc: 'Three Z-10s arrive at your headquarters and attack-move to the target.', cd: 260, init: 300, r: 8 },
  ambush: { name: 'Tunnel Ambush', desc: 'Six militia and three RPG teams emerge from tunnels at the target.', cd: 170, init: 200, r: 8 },
  blackout: { name: 'Grid Blackout', desc: 'A cyber attack shuts down enemy buildings in the area for 25 seconds.', cd: 180, init: 240, r: 20 },
  swarm: { name: 'Drone Swarm', desc: 'Eight FPV drones launch from your headquarters toward the target.', cd: 220, init: 300, r: 8 },
  scudstrike: { name: 'Missile Salvo', desc: 'Three ballistic missiles fall on the target.', cd: 260, init: 360, r: 14, dmg: true },
  convoy: { name: 'Raider Convoy', desc: 'Five technicals and a flak truck arrive at your headquarters and attack-move to the target.', cd: 220, init: 280, r: 8 },
  tomahawk: { name: 'Tomahawk Salvo', desc: 'Four cruise missiles from a ship offshore hit the target area. Aimed at a marked building they fly a GPS route that point defense cannot stop.', cd: 200, r: 12, dmg: true },
  ewjam: { name: 'Growler Jamming', desc: 'An electronic attack jet blinds enemy units in the area for 30 seconds: shorter sight, slower fire, autonomous units lose their link, and FPVs and Shaheds crash at once. Air defenses, gun positions, C-RAM and radars in the area go silent for 15 seconds, and Drone Workshops build at half speed for 30.', cd: 160, r: 22 },
  airlift: { name: 'Supply Airlift', desc: 'A cargo flight delivers $1,500 to your headquarters.', cd: 240, r: 6 },
  dongfeng: { name: 'Dongfeng Strike', desc: 'Two heavy ballistic missiles fall on the target.', cd: 240, r: 12, dmg: true },
  levy: { name: 'Conscription Drive', desc: 'Eight conscripts and two HJ-12 teams muster at your headquarters and attack-move to the target.', cd: 180, r: 8 },
  heist: { name: 'Cyber Heist', desc: 'Drain up to $600 from each enemy with a building in the area and shut those buildings down for 10 seconds.', cd: 200, r: 18 },
  mortars: { name: 'Mortar Rain', desc: 'Twenty light mortar rounds walk across the target over six seconds.', cd: 120, r: 14, dmg: true },
  scraprun: { name: 'Scrap Run', desc: 'Smugglers bring $1,200 to your safehouse.', cd: 240, r: 6 },
  decoys: { name: 'Decoy Field', desc: 'Four inflatable decoys pop up around the target. Enemy autonomous units and gunners go for them first.', cd: 150, r: 10 },
  mop: { name: 'Raider Strike', desc: 'A B-21 Raider drops three bunker-busters in a tight line. Wrecks any building under them and leaves the craters burning for 20 seconds.', cd: 300, r: 10, dmg: true, sw: 1 },
  hgv: { name: 'Hypersonic Salvo', desc: 'Eight DF-17 glide vehicles saturate a wide area. Too fast for point defense. The impact area burns for 16 seconds.', cd: 300, r: 22, dmg: true, sw: 1 },
  shahedwave: { name: 'Shahed Wave', desc: 'Twenty-four Shahed drones launch from the Swarm Foundry and dive on targets in the area. Air defense can thin the wave on the way in. Every hit starts a fire.', cd: 270, r: 18, dmg: true, sw: 1 },
};
/* United Kingdom, Russia and North Korea */
Object.assign(POW, {
  stormshadow: { name: 'Storm Shadow', desc: 'Three stealthy cruise missiles from Typhoons out of range. BROACH warheads: double damage to buildings. Aimed at a marked building they fly a terrain-hugging route that point defense cannot stop.', cd: 200, r: 10, dmg: true },
  stormsalvo: { name: 'Storm Shadow Salvo', desc: 'Eight Storm Shadows from a strike package fall across the target area and wreck the buildings under them. Point defense can stop some. Charges for five minutes after the Strategic Strike Cell is built, and every commander is warned when it goes up.', cd: 300, r: 18, dmg: true, sw: 1 },
  ukcolumn: { name: 'Armoured Battlegroup', desc: 'Two Challenger 3s and two Warriors arrive at your headquarters and attack-move to the target.', cd: 260, r: 8 },
  brimstone: { name: 'Brimstone Salvo', desc: 'Six Brimstone missiles from a Typhoon hit the largest vehicles in the area, one each.', cd: 150, r: 14, dmg: true },
  paradrop: { name: '16 Air Assault', desc: 'Paratroopers drop on the target: four rifle sections and two NLAW teams.', cd: 220, r: 8 },
  iskander: { name: 'Iskander Strike', desc: 'Two quasi-ballistic missiles fall on the target. They jink on the way in: point defense cannot stop them.', cd: 230, r: 12, dmg: true },
  kalibr: { name: 'Kalibr Salvo', desc: 'Four cruise missiles from a ship offshore hit the target area. Point defense can stop some of them.', cd: 200, r: 12, dmg: true },
  shturmwave: { name: 'Storm Wave', desc: 'Ten Shturm assault troops and two Kornet teams muster at your headquarters and attack-move to the target.', cd: 180, r: 8 },
  oreshnik: { name: 'Oreshnik Strike', desc: 'An intermediate-range missile releases six conventional warheads over the target area at hypersonic speed. Too fast for point defense. Charges for five minutes after the Strategic Missile Complex is built, and every commander is warned when it goes up.', cd: 300, r: 20, dmg: true, sw: 1 },
  rucolumn: { name: 'Tank Column', desc: 'Three T-72B3s and two BMP-3s arrive at your headquarters and attack-move to the target.', cd: 260, r: 8 },
  vdvdrop: { name: 'VDV Drop', desc: 'Airborne troops land on the target: six motor riflemen and two Kornet teams.', cd: 220, r: 8 },
  lancets: { name: 'Lancet Swarm', desc: 'Six Lancet loitering munitions launch from your headquarters toward the target.', cd: 200, r: 8 },
  hwasong: { name: 'Hwasong Strike', desc: 'Three short-range ballistic missiles fall around the target.', cd: 240, r: 14, dmg: true },
  masslevy: { name: 'Mass Mobilization', desc: 'Twelve riflemen and three RPG teams muster at your headquarters and attack-move to the target.', cd: 180, r: 8 },
  tunnelraid: { name: 'Tunnel Raid', desc: 'Storm Corps troops come up out of a tunnel at the target: four Storm Corps and four riflemen.', cd: 200, r: 8 },
  hwasongsalvo: { name: 'Missile Salvo', desc: 'Six Hwasong missiles fall across the target area and leave it burning. Point defense can stop some. Charges for five minutes after the Missile Base is built, and every commander is warned when it goes up.', cd: 300, r: 20, dmg: true, sw: 1 },
  kn25salvo: { name: 'KN-25 Barrage', desc: 'Eight 600 mm rockets walk across the target.', cd: 220, r: 16, dmg: true },
  an2drop: { name: 'Night Drop', desc: 'An-2 biplanes slip in low and drop six Storm Corps teams on the target.', cd: 220, r: 8 },
  kamikazes: { name: 'Drone Swarm', desc: 'Eight suicide drones launch from your headquarters toward the target.', cd: 220, r: 8 },
});
POW.harm = { name: 'HARM Strike', desc: 'Six anti-radiation missiles home on what is emitting in the area: powered air defenses and C-RAM first, then radars and Jammer Vans. Does nothing if there is nothing to home on.', cd: 150, r: 26, dmg: true };
POW.decoysalvo = { name: 'Decoy Salvo', desc: 'Sixteen dummy rockets fall on the target over six seconds. They do almost no damage; they are there to empty C-RAM magazines before the real salvo.', cd: 90, r: 14 };
/* Past minute 15 a power can be marked up twice for cash and rank. Marks recharge it 15% faster, widen jamming and blackouts by 20%, and make each hit take 5% of the maximum health of base defenses and power plants. */
export const MARK_COST = { after: 900, 1: 2500, 2: 4000 };
/* British versions of US powers: same effect, British hardware */
POW.paveway = { ...POW.strike, name: 'Paveway Strike', desc: 'A pair of Typhoons drops Paveway IV guided bombs on the target.' };
POW.ukjam = { ...POW.ewjam, name: 'EW Regiment Jamming', desc: POW.ewjam.desc.replace('An electronic attack jet blinds', 'Army electronic warfare teams blind') };
POW.chinook = { ...POW.airlift, name: 'Chinook Resupply', desc: 'An RAF Chinook delivers $1,500 to your headquarters.' };
for (const k of ['strike', 'carpet', 'dronestrike', 'barrage', 'firestorm', 'scudstrike', 'tomahawk', 'dongfeng', 'mortars', 'ewjam', 'ukjam', 'paveway', 'harm', 'blackout', 'heist', 'stormshadow', 'brimstone', 'iskander', 'kalibr', 'hwasong', 'kn25salvo']) POW[k].mark = 1;
/* On the bar from the first rank (`tier`): the ability a general is picked for */
POW.tanker = { name: 'Tanker', desc: 'A KC-46 circles over the spot for 75 seconds. Your aircraft within 45 m rearm and mend in the air. It is big and slow: keep it away from air defenses.', cd: 140, r: 45, tier: 0, secs: 75 };
POW.thunder = { name: 'Thunder Run', desc: 'For 15 seconds every tank and IFV of yours in the area drives 70% faster, fires 60% faster and takes half the damage.', cd: 110, r: 40, tier: 0, secs: 15, speed: 1.7, rof: 1.6, take: .5 };
POW.tot = { name: 'Time on Target', desc: 'Every gun and launcher that can reach the spot fires a full salvo, loaded or not, and all of it lands in the same second.', cd: 100, r: 9, shells: 4, tier: 0, dmg: true };
POW.rodong = { ...POW.scudstrike, name: 'Rodong Salvo', desc: 'Three ballistic missiles from launchers nobody has found fall on the target.' };
POW.terror = { name: 'Panic Broadcast', desc: 'Pick an enemy building. It shuts down in a panic, and 8 seconds later its crew is gone and it is yours. Headquarters, airfields, superweapons and tunnels cannot be turned. The owner can still sell it in time.', cd: 200, r: 6, gate: 'intel', bld: 'intel', pick: 1 };
for (const k in POW) { POW[k].id = k; if (POW[k].sw) POW[k].bld = POW[k].gate = 'super'; }
POW.repair.init = 90; POW.ambush.init = 90;
/* Every power is researched at a building before it can be used: [building role, cost, seconds]. */
const RES = {
  tanker: ['airfield', 800, 20], thunder: ['factory', 800, 20], tot: ['factory', 900, 20], rodong: ['tech', 2500, 45],
  recon: ['hq', 300, 15], strike: ['airfield', 1500, 30], carpet: ['tech', 2500, 45], airdrop: ['dropzone', 2000, 40], dronestrike: ['airfield', 1200, 30], nightraid: ['airfield', 2000, 40],
  tomahawk: ['tech', 2000, 40], ewjam: ['relay', 1200, 30], harm: ['relay', 1400, 30], decoysalvo: ['market', 700, 20], airlift: ['dropzone', 1000, 30],
  repair: ['depot', 600, 20], barrage: ['tech', 1600, 35], firestorm: ['tech', 2500, 45], reserve: ['depot', 2000, 40], gunships: ['airfield', 2000, 40],
  dongfeng: ['tech', 2200, 45], levy: ['barracks', 900, 25], heist: ['cyber', 1500, 35],
  ambush: ['tunnel', 800, 25], blackout: ['tech', 1500, 35], swarm: ['tech', 1800, 35], scudstrike: ['market', 2500, 45], convoy: ['factory', 1500, 30],
  mortars: ['barracks', 700, 20], scraprun: ['market', 800, 25], decoys: ['tech', 600, 20],
  paveway: ['airfield', 1500, 30], ukjam: ['relay', 1200, 30], chinook: ['airfield', 1000, 30],
  paradrop: ['airfield', 1800, 35], brimstone: ['airfield', 1300, 30], stormshadow: ['tech', 2000, 40], ukcolumn: ['depot', 2000, 40],
  iskander: ['tech', 2200, 45], kalibr: ['tech', 2000, 40], shturmwave: ['barracks', 900, 25], rucolumn: ['depot', 2000, 40], vdvdrop: ['airfield', 1800, 35], lancets: ['airfield', 1600, 35],
  hwasong: ['tech', 2200, 45], masslevy: ['barracks', 800, 25], tunnelraid: ['tunnel', 900, 25], kn25salvo: ['tech', 1800, 40], an2drop: ['airfield', 1600, 35], kamikazes: ['airfield', 1500, 35],
};
for (const k in RES) [POW[k].bld, POW[k].res, POW[k].rt] = RES[k];

/* One-of-N commitments. swap = seconds before it can be changed again, 0 = permanent. */
export const CHOICE = {
  coalition: { req: 'tech', swap: 60, title: 'Doctrine', opts: [
    { id: 'arms', bot: 1.5, name: 'Combined Arms', desc: 'Units take 13% less damage and ground units move 10% faster.' },
    { id: 'prec', bot: 3, name: 'Precision Strike', desc: 'All weapons reach 12% farther. Marked targets take 35% extra instead of 20%.' },
    { id: 'log', bot: 1, name: 'Expeditionary', desc: 'Units out of combat repair themselves. Chinooks carry 25% more and the Valor lifts two extra teams.' }] },
  meridian: { req: 'tech', swap: 8, title: 'Grid', opts: [
    { id: 'oc', name: 'Overcharge', desc: 'Switched at the Design Bureau. Production and base defenses run 20% faster. Power Blocks slowly burn down and blackouts last twice as long.' },
    { id: 'safe', name: 'Normal Load', desc: 'Run the grid within limits.' }] },
  ashfall: { req: 'market', swap: 0, title: 'Contraband', opts: [
    { id: 'ap', bot: 2, name: 'AP Rockets', desc: 'RPG teams, T-55s and Technicals deal 25% more damage to heavy armor.' },
    { id: 'camo', bot: 2, name: 'Camo Netting', desc: 'Gun Nests, Flak Nests, Mortar Teams and Scuds stay hidden until they fire.' },
    { id: 'emp', bot: 1, name: 'EMP Warheads', desc: 'Grad, Scud and Shahed hits knock out buildings for 6 seconds and vehicles for 3.' }] },
  uk: { req: 'tech', swap: 0, title: 'Regimental Focus', opts: [
    { id: 'rac', bot: 1.5, name: 'Royal Armoured Corps', desc: 'Tanks and IFVs gain 15% health and deal 10% more damage.', fx: [{ tags: ['tank', 'ifv'], hp: 1.15, dmg: 1.1 }] },
    { id: 'air_assault', bot: 1, name: 'Air Assault', desc: 'Infantry moves 15% faster and helicopters gain 20% health.', fx: [{ tags: ['inf'], speed: 1.15 }, { tags: ['heli'], hp: 1.2 }] },
    { id: 'raf', bot: 3, name: 'RAF Precision', desc: 'Aircraft and artillery deal 15% more damage and reach 10% farther.', fx: [{ tags: ['air', 'arty'], dmg: 1.15, range: 1.1 }] }] },
  russia: { req: 'tech', swap: 0, title: 'Doctrine', opts: [
    { id: 'fires', bot: 3, name: 'Fire Superiority', desc: 'Artillery reaches 15% farther and fires 10% faster.', fx: [{ tags: ['arty'], range: 1.15, rof: 1.1 }] },
    { id: 'echelon', bot: 0.7, name: 'Deep Battle', desc: 'Tanks and IFVs move 12% faster and gain 10% health.', fx: [{ tags: ['tank', 'ifv'], speed: 1.12, hp: 1.1 }] },
    { id: 'glide', bot: 2, name: 'Glide Bombs', desc: 'Jets and drones deal 25% more damage and reach 15% farther.', fx: [{ tags: ['jet', 'drone'], dmg: 1.25, range: 1.15 }] }] },
  korea: { req: 'tech', swap: 0, title: 'Songun Line', opts: [
    { id: 'human', bot: 1.5, name: 'Human Wave', desc: 'Infantry gains 20% health and fires 15% faster.', fx: [{ tags: ['inf'], hp: 1.2, rof: 1.15 }] },
    { id: 'barrage', bot: 3, name: 'Artillery Belt', desc: 'Artillery deals 20% more damage.', fx: [{ tags: ['arty'], dmg: 1.2 }] },
    { id: 'armor', bot: 0.7, name: 'Armored Fist', desc: 'Tanks and IFVs gain 15% health and move 10% faster.', fx: [{ tags: ['tank', 'ifv'], hp: 1.15, speed: 1.1 }] }] },
};
/* Unit upgrades, bought at a production building for money and time. Each applies to every unit carrying one of its tags, existing and future.
   `of` names the units it is for when the tags don't say: a general with none of them is not offered it. */
const up = (id, bld, name, cost, time, desc, tags, o) => ({ id, bld, name, cost, time, desc, tags, ...o });
export const UPG = {
  coalition: [
    up('u_c_plates', 'barracks', 'Ceramic Plates', 800, 30, 'Infantry gain 25% health.', ['inf'], { hp: 1.25 }),
    up('u_c_optics', 'barracks', 'Thermal Optics', 900, 30, 'Infantry see 25% farther and shoot 15% farther.', ['inf'], { range: 1.15, sight: 1.25 }),
    up('u_c_sabot', 'factory', 'Sabot Rounds', 1500, 40, 'Tanks and IFVs deal 20% more damage.', ['tank', 'ifv'], { dmg: 1.2 }),
    up('u_c_era', 'factory', 'Reactive Armor', 1500, 40, 'Ground vehicles gain 20% health.', ['veh'], { hp: 1.2 }),
    up('u_c_racks', 'airfield', 'Extended Racks', 1600, 40, 'Jets carry two more weapons per sortie. Helicopters and drones deal 20% more damage.', ['air'], { ammo: 2, dmg: 1.2, dmgNot: 'jet' }),
    up('u_c_ecm', 'airfield', 'Towed Decoys', 1400, 35, 'Aircraft gain 25% health and jets pop flares twice as often.', ['air'], { hp: 1.25, flare: 1 }),
    up('u_c_cram', 'factory', 'Expeditionary C-RAM', 1200, 35, 'Avengers shoot down incoming rockets, shells and drones within 20 m: five intercepts or one Scud, then a 15 s reload.', [], { of: ['c_avenger'] }),
    up('u_c_replicator', 'relay', 'Replicator', 1800, 45, 'Four more bandwidth for autonomous units, and every HIMARS salvo launches two Switchblade loitering munitions at its target.', [], { of: ['c_himars', 'c_cca', 'c_altius', 'c_f35'] }),
    up('u_c_persist', 'intel', 'Persistent Surveillance', 1500, 40, 'Satellite passes cover almost twice the ground around each enemy headquarters and last 6 seconds instead of 3.', [], {}),
    up('u_c_extract', 'depot', 'Enhanced Recovery', 1800, 40, 'Every site you hold pays 40% more: derricks, refineries, ports and campuses.', [], {}),
    up('u_c_reactor', 'tech', 'Microreactors', 1200, 40, 'The Turbine Plant in your build menu becomes a Microreactor Plant: 8 power instead of 6 for $700 instead of $600. Plants already built are not changed.', [], {}),
  ],
  meridian: [
    up('u_m_vests', 'barracks', 'Assault Vests', 700, 30, 'Infantry gain 25% health.', ['inf'], { hp: 1.25 }),
    up('u_m_tandem', 'barracks', 'Tandem Warheads', 900, 30, 'HJ-12 teams deal 25% more damage.', ['at'], { dmg: 1.25 }),
    up('u_m_era', 'factory', 'FY-5 Reactive Armor', 1400, 40, 'Tanks gain 20% health.', ['tank'], { hp: 1.2 }),
    up('u_m_loader', 'factory', 'Autoloader Drills', 1500, 40, 'Tanks and artillery reload 20% faster.', ['tank', 'arty'], { rof: 1.2 }),
    up('u_m_racks', 'airfield', 'Heavy Pylons', 1600, 40, 'Jets carry two more weapons per sortie. Helicopters and drones deal 20% more damage.', ['air'], { ammo: 2, dmg: 1.2, dmgNot: 'jet' }),
    up('u_m_tubs', 'airfield', 'Titanium Tubs', 1400, 35, 'Aircraft gain 25% health and jets pop flares twice as often.', ['air'], { hp: 1.25, flare: 1 }),
    up('u_m_spy', 'cyber', 'Deep Cover', 3000, 50, 'Cyber Specialists become spies. The enemy cannot see them until they start hacking a building or turn a unit, which shows them for 5 s, or until a detector finds them. Spies leave vehicles alone unless ordered.', ['cyber'], { spy: 1 }),
    up('u_m_extract', 'depot', 'Deep Drilling', 1800, 40, 'Every site you hold pays 40% more: derricks, refineries, ports and campuses.', [], {}),
    up('u_m_reactor', 'tech', 'Pebble-Bed Reactors', 1500, 45, 'The Power Block in your build menu becomes a Pebble-Bed Reactor: 12 power instead of 9 for $1,100 instead of $950. Plants already built are not changed.', [], {}),
  ],
  ashfall: [
    up('u_a_armor', 'barracks', 'Scavenged Armor', 600, 25, 'Infantry gain 25% health.', ['inf'], { hp: 1.25 }),
    up('u_a_stims', 'barracks', 'Combat Stimulants', 700, 25, 'Infantry move 15% faster and reload 15% faster.', ['inf'], { speed: 1.15, rof: 1.15 }),
    up('u_a_slat', 'factory', 'Slat Armor', 1100, 35, 'Vehicles gain 20% health.', ['veh'], { hp: 1.2 }),
    up('u_a_nitro', 'factory', 'Nitrous Kits', 900, 30, 'Vehicles move 15% faster.', ['veh'], { speed: 1.15 }),
    up('u_a_thermite', 'tech', 'Thermite Payloads', 1300, 35, 'Drones deal 30% more damage.', ['drone'], { dmg: 1.3 }),
    up('u_a_extract', 'depot', 'Pipeline Taps', 1500, 35, 'Every site you hold pays 40% more: derricks, refineries, ports and campuses.', [], {}),
    up('u_a_fiber', 'tech', 'Fiber-Optic Links', 1200, 35, 'Drones gain 60% health and fly 15% faster.', ['drone'], { hp: 1.6, speed: 1.15 }),
  ],
  uk: [
    up('u_b_virtus', 'barracks', 'Virtus Body Armour', 800, 30, 'Infantry gain 25% health.', ['inf'], { hp: 1.25 }),
    up('u_b_optics', 'barracks', 'Thermal Sights', 900, 30, 'Infantry see 25% farther and shoot 15% farther.', ['inf'], { range: 1.15, sight: 1.25 }),
    up('u_b_l55', 'factory', 'L55A1 Smoothbore', 1500, 40, 'Tanks and IFVs deal 20% more damage.', ['tank', 'ifv'], { dmg: 1.2 }),
    up('u_b_dorchester', 'factory', 'Dorchester Armour', 1500, 40, 'Ground vehicles gain 20% health.', ['veh'], { hp: 1.2 }),
    up('u_b_brimstone3', 'airfield', 'Brimstone 3', 1600, 40, 'Jets carry two more weapons per sortie. Helicopters and drones deal 20% more damage.', ['air'], { ammo: 2, dmg: 1.2, dmgNot: 'jet' }),
    up('u_b_praetorian', 'airfield', 'Praetorian DASS', 1400, 35, 'Aircraft gain 25% health and jets pop flares twice as often.', ['air'], { hp: 1.25, flare: 1 }),
    up('u_b_extract', 'depot', 'North Sea Expertise', 1800, 40, 'Every site you hold pays 40% more: derricks, refineries, ports and campuses.', [], {}),
    up('u_b_2040', 'relay', '20-40-40 Strike Drones', 1600, 45, 'Every M270 salvo launches two loitering munitions at its target, and drones see 25% farther.', ['drone'], { sight: 1.25, of: ['b_mlrs', 'b_protector', 'b_shroud'] }),
  ],
  russia: [
    up('u_r_ratnik', 'barracks', 'Ratnik Armour', 700, 30, 'Infantry gain 25% health.', ['inf'], { hp: 1.25 }),
    up('u_r_cope', 'factory', 'Cope Cages', 900, 30, 'Ground vehicles gain 15% health.', ['veh'], { hp: 1.15 }),
    up('u_r_relikt', 'factory', 'Relikt Armour', 1400, 40, 'Tanks gain 20% health.', ['tank'], { hp: 1.2 }),
    up('u_r_loader', 'factory', 'Autoloader Drills', 1500, 40, 'Tanks and artillery reload 20% faster.', ['tank', 'arty'], { rof: 1.2 }),
    up('u_r_umpk', 'airfield', 'UMPK Glide Kits', 1600, 40, 'Jets carry two more weapons per sortie. Helicopters and drones deal 20% more damage.', ['air'], { ammo: 2, dmg: 1.2, dmgNot: 'jet' }),
    up('u_r_vitebsk', 'airfield', 'Vitebsk Defensive Suite', 1400, 35, 'Aircraft gain 25% health and jets pop flares twice as often.', ['air'], { hp: 1.25, flare: 1 }),
    up('u_r_extract', 'depot', 'Siberian Drilling', 1800, 40, 'Every site you hold pays 40% more: derricks, refineries, ports and campuses.', [], {}),
  ],
  korea: [
    up('u_k_drill', 'barracks', 'Year-Round Drill', 600, 25, 'Infantry gain 25% health.', ['inf'], { hp: 1.25 }),
    up('u_k_shells', 'factory', 'Shell Production Drive', 1200, 35, 'Artillery and mortars reload 20% faster.', ['arty'], { rof: 1.2 }),
    up('u_k_armor', 'factory', 'Composite Armour', 1300, 40, 'Tanks gain 20% health.', ['tank'], { hp: 1.2 }),
    up('u_k_engines', 'factory', 'Diesel Overhaul', 900, 30, 'Vehicles move 15% faster.', ['veh'], { speed: 1.15 }),
    up('u_k_transfer', 'airfield', 'Foreign Avionics', 1500, 40, 'Aircraft gain 25% health and jets pop flares twice as often.', ['air'], { hp: 1.25, flare: 1 }),
    up('u_k_drones', 'airfield', 'Drone Program', 1300, 35, 'Drones deal 30% more damage and gain 30% health.', ['drone'], { dmg: 1.3, hp: 1.3 }),
    up('u_k_extract', 'depot', 'Chollima Drive', 1500, 35, 'Every site you hold pays 40% more: derricks, refineries, ports and campuses.', [], {}),
  ],
};

/* And what it improves: two or three for everybody, one of its own for each nation. */
for (const [key, who, name, mat, desc, tags, o] of [
  ['rods', ['meridian', 'uk', 'russia', 'korea', 'ashfall'], 'Star-Metal Rods', 'metal', 'Tanks deal 15% more damage.', ['tank'], { dmg: 1.15 }],
  ['starplate', ['coalition', 'meridian', 'russia'], 'Star-Metal Plates', 'metal', 'Tanks and IFVs gain 15% health.', ['tank', 'ifv'], { hp: 1.15 }],
  ['hvp', ['coalition'], 'Hypervelocity Rounds', 'metal', 'Paladins and Railguns shoot down rockets, shells and drones that come down within 22 m of them, one every 4 s.', [], { of: ['c_paladin', 'c_rail'] }],
  ['epsom', ['uk'], 'Epsom Armour', 'metal', 'Tanks live through the first hit that would have killed them, and get away in smoke. Repair one in full and it can do it again.', ['tank'], { spare: 1 }],
  ['slabs', ['korea'], 'Star-Metal Slabs', 'metal', 'Raw slabs bolted on: tanks gain 45% health, and drive 10% slower.', ['tank'], { hp: 1.45, speed: .9 }],
  ['darts', ['ashfall'], 'Star-Metal Charges', 'metal', 'Roadside Charges reach vehicles up to 9 m away and throw a dart through them that kills most tanks.', [], {}],
  ['smartfuze', ['coalition', 'russia'], 'Smart Fuzes', 'chips', 'Artillery fires 10% farther and hits 10% harder.', ['arty'], { range: 1.1, dmg: 1.1 }],
  ['aim', ALL, 'Fire Computers', 'chips', 'Ground vehicles see 15% farther and shoot 10% farther.', ['veh'], { range: 1.1, sight: 1.15 }],
  ['beam', ['uk'], 'Beam Director', 'chips', 'DragonFires reach 30% farther, burn half again as hard and stop shells and drones twice as fast.', ['laser'], { range: 1.3, dmg: 1.5 }],
  ['pack', ['meridian'], 'Pack Mind', 'chips', 'Robot Wolves and Type-X hit 8% harder for every other robot within 12 m, up to 40%.', ['bot'], { pack: 1 }],
  ['steer', ['korea'], 'Smuggled Guidance', 'chips', 'KN-25 rockets and Hwasong missiles land where you aim and swerve past every point defense.', ['guided'], { steer: 1 }],
  ['seeker', ['ashfall'], 'Seeker Chips', 'chips', 'Drones find their own way in: 40% more damage, and sent at one target each takes another one near it.', ['drone'], { hunt: 1, dmg: 1.4 }],
]) for (const f of who) UPG[f].push(up(`u_${F[f].builder[0]}_${key}`, 'factory', name, 1500, 40, desc, tags, { ...o, mat, ore: 25 }));
export const UPGS = {}; for (const f in UPG) for (const u of UPG[f]) { u.f = f; UPGS[u.id] = u; }

/* Field kits for Coalition vehicles. One per vehicle. */
export const KIT = { aps: { name: 'Trophy APS', cost: 250, desc: 'Shoots down one incoming missile or drone every 12 seconds.' }, scout: { name: 'Recon Drone', cost: 200, desc: 'Sees 35% farther, marks targets and detects hidden units.' }, fix: { name: 'Repair Drone', cost: 200, desc: 'Repairs the vehicle whenever it is out of combat.' } };
/* Standing orders for autonomous units. */
export const DOCS = {
  escort: { name: 'Escort', r: 16, desc: 'Stays with your nearest force around the point, engages whatever threatens it and pulls back to repair.' },
  raid: { name: 'Raid', r: 26, desc: 'Works the zone for haulers, builders, power and artillery. Keeps clear of defenses it has seen.' },
  hunt: { name: 'Hunt', r: 30, desc: 'Orbits the zone, ignores infantry, marks the most valuable target for datalink and dives on supply haulers.' },
  swarm: { name: 'Swarm', r: 30, desc: 'Orbits the zone and launches micro-drones at everything in sight.' },
  strike: { name: 'Strike', r: 32, desc: 'Goes for what keeps a base running inside the zone: power plants, air defenses and C-RAM, radars, Drone Workshops and marked artillery. Accepts defended targets.' },
  dead: { name: 'Free hunt', r: 0, all: 1, zone: 'sead', desc: 'Hunts air defenses, then gun positions and garrisons, anywhere on the map. Takes the least covered site first and scouts enemy bases when it knows of none.' },
  sead: { name: 'Suppress', r: 40, desc: 'Works the zone for air defenses first, then gun positions and garrisons, and searches it when it knows of none.' },
};
export const RANK_XP = [2000, 8000];
/* Logistics strain: army value (plus `head` per unit) past the free threshold is charged a share per minute, in three bands a `step` apart. */
export const STRAIN = { free: 16000, depot: 3000, logi: 5000, head: 150, step: 10000, r: [.04, .07, .1] };
/* Strategic points: what each held site is worth, when the meter starts, and seconds of a one-point lead per point on the map needed to win. */
export const VP = { derrick: 1, refinery: 3, fort: 2, start: 720, per: 400 };
/* whether this player's general has the unit, and may still have another */
export const mayField = (pl, d) => (!d.gen || pl.gen === d.gen) && (!d.one || (pl.units || []).filter(u => u.def.id === d.id).length + (pl.blds || []).reduce((n, b) => n + (b.q || []).filter(q => q.id === d.id).length, 0) < d.one);
export const hasReq = (pl, req) => !req || (Array.isArray(req) ? req.some(r => pl.has[r]) : !!pl.has[req]);
export const reqText = (f, req) => 'Requires ' + [].concat(req).map(r => F[f].names[r]).join(' or ');

/* worth: the most an army may be worth, [at the start, more per minute]; Hard and Brutal have no ceiling. */
export const DIFF = {
  easy: { name: 'Easy', prod: .6, inc: .7, wave: 6, armyCap: 14, worth: [2500, 300], haul: 3, pw: false, gap: 120, first: 540 },
  medium: { name: 'Medium', prod: .75, inc: .8, wave: 8, armyCap: 22, worth: [4500, 450], haul: 4, pw: true, gap: 110, first: 480 },
  hard: { name: 'Hard', prod: 1.1, inc: 1.15, wave: 12, armyCap: 36, haul: 5, pw: true, gap: 75, first: 300 },
  brutal: { name: 'Brutal', prod: 1.4, inc: 1.5, wave: 16, armyCap: 48, haul: 6, pw: true, gap: 55, first: 220 },
};

export const RANKS = [{ name: '', xp: 0, dmg: 1, hp: 1 }, { name: 'Veteran', xp: 1, dmg: 1.15, hp: 1.1 }, { name: 'Elite', xp: 3, dmg: 1.3, hp: 1.2 }, { name: 'Heroic', xp: 6, dmg: 1.5, hp: 1.35 }];

const modOf = (m, def, extra) => {
  if (!m) return 1;
  let v = m.all || 1;
  for (const t of def.tags) if (m[t]) v *= m[t];
  if (extra && m[extra]) v *= m[extra];
  return v;
};
/* a modifier from the general times the faction's own (F[f].mods, same shape) */
export function mod(p, kind, def, extra) {
  return modOf(p && p.gen && GENERALS[p.gen].mods[kind], def, extra) * modOf(p && F[p.f] && F[p.f].mods && F[p.f].mods[kind], def, extra);
}
const heavyK = (p, def, k) => (p && p.has && p.has.heavy && def.kind === 'unit' && (def.tags.includes('veh') || def.tags.includes('air')) ? k : 1);
export const costOf = (p, def) => Math.round(def.cost * mod(p, 'cost', def) * heavyK(p, def, (p && F[p.f] && F[p.f].heavyCost) || .85) / 10) * 10;
export const timeOf = (p, def) => def.time * mod(p, 'time', def) * (def.fly ? 1 : heavyK(p, def, .8));
