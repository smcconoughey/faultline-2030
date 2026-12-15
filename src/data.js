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
];

const W = (type, dmg, range, reload, o = {}) => ({ type, dmg, range, reload, ...o });

export const F = {
  coalition: {
    key: 'coalition', powers: ['tomahawk', 'ewjam', 'harm', 'airlift', 'mop'], name: 'Atlantic Coalition', short: 'Coalition', ui: '#6fa8dc', usesPower: true,
    paint: [0xb09c74, 0x94825e, 0x766848], dark: 0x34322c, accent: 0xd8dde2,
    blurb: 'Networked precision. Scouts mark targets for artillery and aircraft, the airfield comes early, and every vehicle can take a field kit.',
    names: { hq: 'Operations Base', power: 'Turbine Plant', depot: 'Logistics Hub', barracks: 'Barracks', factory: 'Motor Pool', airfield: 'Airfield', tech: 'Joint Ops Center', turret: 'Firebase', aa: 'Patriot Battery', dropzone: 'Supply Drop Zone', relay: 'Comms Relay', fb_cram: 'C-RAM Firebase', fb_tow: 'TOW Firebase', fb_radar: 'Radar Firebase', super: 'Strategic Uplink', intel: 'Space Launch Complex', bunker: 'Bunker', tower: 'Guard Tower', traps: 'Tank Traps', mine: 'AT Mine', sandbag: 'Sandbag Line', wire: 'Concertina Wire', mgnest: 'MG Nest' },
    builder: 'c_dozer', hauler: 'c_chinook',
    trains: { hq: ['c_dozer', 'c_chinook'], barracks: ['c_ranger', 'c_javelin', 'c_engineer', 'c_medic', 'c_sniper'], factory: ['c_humvee', 'c_avenger', 'c_guardian', 'c_bradley', 'c_abrams', 'c_paladin', 'c_himars', 'c_jammer', 'c_leonidas'], airfield: ['c_apache', 'c_valor', 'c_raptor', 'c_reaper', 'c_cca', 'c_gunship', 'c_f35'], tech: ['c_altius'] },
    builds: ['power', 'depot', 'barracks', 'factory', 'airfield', 'tech', 'turret', 'aa', 'dropzone', 'relay', 'super', 'intel', 'bunker', 'tower', 'traps'],
    eng: ['mine', 'sandbag', 'wire', 'mgnest'],
    armyW: { c_ranger: 2, c_javelin: 2, c_engineer: .5, c_medic: .6, c_sniper: .8, c_humvee: 1.5, c_avenger: 1, c_guardian: 1, c_bradley: 2.5, c_abrams: 5, c_paladin: 1.5, c_himars: 1, c_jammer: .5, c_leonidas: .4, c_apache: 2, c_raptor: 1.5, c_reaper: 1, c_gunship: .8, c_cca: 1, c_altius: 1, c_f35: .9 },
    bos: [
      ['power', 'depot', 'barracks', 'factory', 'power', 'turret', 'airfield', 'tech', 'dropzone', 'aa', 'power', 'depot', 'turret', 'relay', 'aa', 'factory'],
      ['power', 'depot', 'airfield', 'barracks', 'power', 'tech', 'dropzone', 'factory', 'aa', 'turret', 'power', 'depot', 'relay', 'turret', 'aa'],
      ['power', 'depot', 'factory', 'barracks', 'power', 'tech', 'dropzone', 'turret', 'aa', 'airfield', 'power', 'depot', 'turret', 'relay', 'factory'],
    ],
  },
  meridian: {
    key: 'meridian', powers: ['dongfeng', 'levy', 'heist', 'hgv'], name: 'Iron Meridian', short: 'Meridian', ui: '#d9544a', usesPower: true,
    paint: [0x5c6a44, 0x3f4a30, 0x2a3122], dark: 0x23281d, accent: 0xb9382c,
    blurb: 'Industrial mass. Formations fight harder together, the grid can be overcharged, and the economy snowballs if left alone.',
    names: { hq: 'War Ministry', power: 'Power Block', depot: 'Supply Yard', barracks: 'Garrison', factory: 'Tank Works', airfield: 'Air Base', tech: 'Design Bureau', turret: 'Bastion Gun', aa: 'HQ-9 Battery', heavy: 'Heavy Industry Complex', cyber: 'Cyber Operations Hub', pillbox: 'Pillbox', wolfbay: 'Robotics Bay', super: 'Rocket Force Complex', intel: 'Satellite Launch Center', tower: 'Watchtower', traps: 'Dragon\'s Teeth' },
    builder: 'm_dozer', hauler: 'm_truck',
    trains: { hq: ['m_dozer', 'm_truck'], barracks: ['m_conscript', 'm_kornet', 'm_hacker', 'm_medic', 'm_sniper'], factory: ['m_btr', 'm_command', 'm_tunguska', 'm_t90', 'm_brem', 'm_msta', 'm_phl', 'm_tos', 'm_armata', 'm_smerch'], airfield: ['m_wingloong', 'm_hind', 'm_flanker', 'm_j20', 'm_hive'], wolfbay: ['m_wolf'] },
    builds: ['power', 'depot', 'barracks', 'factory', 'airfield', 'tech', 'turret', 'aa', 'pillbox', 'heavy', 'cyber', 'wolfbay', 'super', 'intel', 'tower', 'traps'],
    armyW: { m_conscript: 2, m_kornet: 2, m_hacker: .4, m_medic: .6, m_sniper: .8, m_btr: 2, m_command: .6, m_tunguska: 1, m_t90: 6, m_brem: .5, m_msta: 1.5, m_phl: 1, m_tos: 1.2, m_armata: 3, m_smerch: 1, m_wingloong: 2, m_hind: 2, m_flanker: 1, m_j20: .8, m_wolf: 3, m_hive: .6 },
    bos: [
      ['power', 'depot', 'barracks', 'factory', 'power', 'depot', 'turret', 'tech', 'SPLIT', 'aa', 'power', 'airfield', 'factory', 'turret', 'aa', 'wolfbay'],
      ['power', 'depot', 'factory', 'barracks', 'power', 'depot', 'turret', 'tech', 'SPLIT', 'aa', 'factory', 'power', 'airfield', 'turret', 'wolfbay'],
      ['power', 'depot', 'barracks', 'factory', 'power', 'depot', 'turret', 'tech', 'SPLIT', 'aa', 'power', 'airfield', 'aa', 'wolfbay'],
    ],
  },
  ashfall: {
    key: 'ashfall', powers: ['mortars', 'scraprun', 'decoys', 'decoysalvo', 'shahedwave', 'terror'], name: 'Ashfall Network', short: 'Ashfall', ui: '#d8b04a', usesPower: false,
    paint: [0x86704e, 0x5a5a3e, 0x3e3428], dark: 0x30261e, accent: 0x6f8f9f,
    blurb: 'Hidden and everywhere. Tunnels link the map, wrecks become upgrades, a building that falls is rebuilt on its own rubble at half price, and cheap tools trade against expensive hardware.',
    names: { hq: 'Safehouse', power: 'Generator', depot: 'Scrap Market', barracks: 'Hideout', factory: 'Chop Shop', airfield: 'Airstrip', tech: 'Drone Workshop', turret: 'Gun Nest', aa: 'Flak Nest', tunnel: 'Tunnel Entrance', market: 'Black Market', ied: 'Roadside Charge', decoy: 'Decoy', super: 'Swarm Foundry', intel: 'Propaganda Tower', bunker: 'Dugout', tower: 'Lookout', traps: 'Hedgehogs' },
    builder: 'a_worker', hauler: 'a_pickup',
    trains: { hq: ['a_worker', 'a_pickup'], barracks: ['a_militia', 'a_rpg', 'a_mortar', 'a_saboteur', 'a_sapper', 'a_medic', 'a_sniper'], factory: ['a_quad', 'a_technical', 'a_flak', 'a_breacher', 'a_t55', 'a_grad', 'a_van', 'a_vbied', 'a_scud'], tech: ['a_fpv', 'a_shahed'] },
    builds: ['depot', 'barracks', 'factory', 'tech', 'turret', 'aa', 'tunnel', 'market', 'ied', 'decoy', 'super', 'intel', 'bunker', 'tower', 'traps'],
    armyW: { a_militia: 4, a_rpg: 3, a_mortar: 1.5, a_saboteur: .5, a_sapper: .5, a_medic: .7, a_sniper: .8, a_quad: .5, a_technical: 3, a_flak: 1.5, a_breacher: 1, a_t55: 4, a_grad: 2, a_van: .5, a_vbied: .7, a_scud: 1, a_fpv: 3, a_shahed: 1.5 },
    bos: [
      ['depot', 'barracks', 'factory', 'turret', 'tech', 'aa', 'depot', 'market', 'turret', 'factory', 'aa', 'turret', 'barracks'],
      ['depot', 'barracks', 'tech', 'turret', 'factory', 'aa', 'market', 'depot', 'turret', 'factory', 'aa'],
      ['depot', 'factory', 'barracks', 'turret', 'factory', 'tech', 'aa', 'depot', 'market', 'turret', 'aa'],
    ],
  },
};

/* Generals: each tweaks stats by unit tag and carries its own three powers. */
export const GENERALS = {
  c_air: { f: 'coalition', name: 'Gen. Mara Voss', title: 'Air Power', desc: 'Aircraft cost 20% less and Raptors carry two extra missiles.', mods: { cost: { air: .8 }, ammo: { jet: 2 } }, powers: ['recon', 'strike', 'carpet'] },
  c_armor: { f: 'coalition', name: 'Gen. Eli Brandt', title: 'Armored Cavalry', desc: 'Tanks and IFVs gain 20% armor and build 15% faster.', mods: { hp: { tank: 1.2, ifv: 1.2 }, time: { tank: .85, ifv: .85 } }, powers: ['recon', 'strike', 'airdrop'] },
  c_ops: { f: 'coalition', name: 'Gen. Noor Halden', title: 'Special Operations', desc: 'Infantry is trained as veterans. Drones cost 25% less and see farther.', mods: { cost: { drone: .75 }, sight: { drone: 1.25 }, vet: { inf: 1 } }, powers: ['recon', 'dronestrike', 'airdrop'] },
  m_tank: { f: 'meridian', name: 'Marshal Oleg Drax', title: 'Tank Army', desc: 'Tanks cost 15% less and hit 10% harder.', mods: { cost: { tank: .85 }, dmg: { tank: 1.1 } }, powers: ['repair', 'barrage', 'reserve'] },
  m_arty: { f: 'meridian', name: 'Gen. Lin Qiaoyu', title: 'Rocket Force', desc: 'Artillery fires 20% farther and barrages recharge faster.', mods: { range: { arty: 1.2 }, cd: { barrage: .7 } }, powers: ['repair', 'barrage', 'firestorm'] },
  m_air: { f: 'meridian', name: 'Air Marshal Arjun Rathore', title: 'Air Assault', desc: 'Hinds cost 20% less and all aircraft gain 20% armor.', mods: { cost: { heli: .8 }, hp: { air: 1.2 } }, powers: ['repair', 'gunships', 'reserve'] },
  a_swarm: { f: 'ashfall', name: 'Kessa "Nomad" Rahl', title: 'Swarm Tactics', desc: 'Infantry and drones cost 20% less and train 25% faster.', mods: { cost: { inf: .8, drone: .8 }, time: { inf: .75, drone: .75 } }, powers: ['ambush', 'blackout', 'swarm'] },
  a_demo: { f: 'ashfall', name: 'Idris "The Engineer" Kahn', title: 'Demolitions', desc: 'Rockets and missiles deal 20% more damage. Buildings cost 15% less.', mods: { dmg: { arty: 1.2, at: 1.2 }, cost: { bld: .85 } }, powers: ['ambush', 'blackout', 'scudstrike'] },
  a_ghost: { f: 'ashfall', name: 'Zara "Ghost" Mirza', title: 'Raiders', desc: 'Vehicles move 15% faster and everything sees 15% farther.', mods: { speed: { veh: 1.15 }, sight: { all: 1.15 } }, powers: ['ambush', 'convoy', 'swarm'] },
};
export const gensOf = f => Object.keys(GENERALS).filter(k => GENERALS[k].f === f);

export const U = {}, B = {};
const u = (id, f, name, cls, desc, o) => (U[id] = { id, f, name, cls, desc, kind: 'unit', armor: 'light', r: 1.4, sight: 28, turn: 4, tags: [], ...o });

/* ---- Atlantic Coalition ---- */
u('c_dozer', 'coalition', 'Dozer', 'Builder', 'Constructs and repairs buildings.', { hp: 320, speed: 7.5, cost: 600, time: 9, role: 'builder', mk: 'dozer', tags: ['veh'] });
u('c_chinook', 'coalition', 'Chinook', 'Supply helicopter', 'Twin-rotor lifter. Flies supplies straight over terrain.', { hp: 300, speed: 13, cost: 600, time: 9, role: 'hauler', cap: 80, fly: true, alt: 9, armor: 'air', r: 2.6, mk: 'heli', mo: { type: 'chinook' }, tags: ['air', 'heli'] });
u('c_ranger', 'coalition', 'Raider', 'Raid infantry', 'Marine Raiders: small teams that hit behind the line. Can capture oil derricks. Infiltration: hidden from enemies more than 12 away, moving or not, until 3 s after they fire. Direct action: +50% damage to haulers, builders, artillery and support units, and captures derricks twice as fast. Frag grenade: every 14 s, lobs a grenade at nearby enemy infantry or into an enemy-held building, flushing the garrison.', { infil: 12, raid: 1.5, nade: 1, paint: 1, hp: 150, speed: 5.5, cost: 200, time: 5, armor: 'inf', r: .6, turn: 12, capt: true, mk: 'inf', mo: { kit: 'ranger' }, tags: ['inf'], w: W('bullet', 12, 17, .32, { proj: 'tracer' }) });
u('c_javelin', 'coalition', 'Javelin Team', 'Anti-tank infantry', 'Top-attack missiles for armor. Stinger tube for aircraft. Top attack: +40% damage against heavy armor.', { hp: 130, speed: 5, cost: 300, time: 7, armor: 'inf', r: .6, turn: 12, mk: 'inf', mo: { kit: 'ranger', launcher: 1 }, tags: ['inf', 'at'], w: W('missile', 70, 23, 2.6, { top: 1.4, aa: true, proj: 'missile' }) });
u('c_humvee', 'coalition', 'Humvee', 'Scout vehicle', 'Fast 4x4 with a .50 cal. Spots for artillery. Four infantry can ride inside and fire out. Smoke launchers: when badly damaged it pops smoke, and direct fire at it and anything close by does half damage for 6 s (every 30 s).', { smoke: 1, ride: 4, paint: 1, det: 30, hp: 330, speed: 15, cost: 500, time: 8, sight: 36, mk: 'car', mo: { type: 'humvee', gun: 'mg' }, tags: ['veh'], w: W('bullet', 16, 19, .18, { aa: true, proj: 'tracer' }) });
u('c_avenger', 'coalition', 'Avenger', 'Mobile air defense', 'Humvee with twin Stinger pods. Cannot engage ground targets. Sentinel radar: tracks every aircraft within 36, stealth jets included, and shows them to your whole side. With Expeditionary C-RAM it also shoots down five rockets or one Scud before a 15 s reload.', { radar: 36, pdUp: { up: 'u_c_cram', range: 20, reload: .5, mag: 5, rearm: 15, scud: 1 }, hp: 300, speed: 13, cost: 700, time: 10, mk: 'car', mo: { type: 'humvee', gun: 'sam' }, tags: ['veh', 'aa'], w: W('sam', 60, 30, 1.3, { aa: true, ag: false, proj: 'missile' }) });
u('c_bradley', 'coalition', 'Bradley', 'Infantry fighting vehicle', '25mm chain gun shreds infantry and light vehicles. TOW launcher: while halted, fires a wire-guided missile at the nearest enemy vehicle every 15 s, on top of the chain gun.', { tow: { dmg: 70, range: 25, cd: 15 }, hp: 520, speed: 11, cost: 750, time: 11, r: 1.6, mk: 'ifv', mo: { type: 'bradley' }, tags: ['veh', 'ifv'], w: W('autocannon', 22, 20, .3, { aa: true, proj: 'tracer', heavy: 1 }) });
u('c_abrams', 'coalition', 'Abrams', 'Main battle tank', 'The toughest line tank on the field. Frontal armor: tank shells and missiles that hit it from the front do 20% less damage. Flank it.', { front: 1, hp: 950, speed: 9, cost: 1100, time: 14, armor: 'heavy', r: 1.9, mk: 'tank', mo: { type: 'abrams' }, tags: ['veh', 'tank'], w: W('cannon', 105, 22, 2, { proj: 'shell' }) });
u('c_paladin', 'coalition', 'Paladin', 'Self-propelled howitzer', '155mm gun. Outranges base defenses, helpless up close. Excalibur: every third shell is GPS-guided and lands on its target even if it is moving. Needs a Joint Ops Center.', { excal: 3, link: 1, req: 'tech', hp: 380, speed: 7.5, cost: 1200, time: 15, r: 1.8, mk: 'spg', mo: { type: 'paladin' }, tags: ['veh', 'arty'], w: W('arty', 150, 50, 5.5, { splash: 5, minRange: 12, proj: 'arc' }) });
u('c_himars', 'coalition', 'HIMARS', 'Rocket artillery', 'Six guided rockets in a salvo, then a long reload. Guided salvo: the six rockets spread across every enemy near the target, one each in turn.', { split: 1, link: 1, swb: { up: 'u_c_replicator', id: 'c_switch', n: 2 }, hp: 300, speed: 11, cost: 1600, time: 18, r: 1.8, req: 'tech', mk: 'truck', mo: { type: 'himars' }, tags: ['veh', 'arty'], w: W('rocket', 95, 58, 9, { splash: 5, minRange: 14, burst: 6, burstGap: .28, proj: 'rocket' }) });
u('c_apache', 'coalition', 'Apache', 'Attack helicopter', 'Hellfire missiles and a 30mm chain gun. Hunts tanks.', { link: 1, hp: 420, speed: 15, cost: 1400, time: 16, fly: true, alt: 10, armor: 'air', r: 2.2, mk: 'heli', mo: { type: 'apache' }, tags: ['air', 'heli'], w: W('missile', 80, 22, 1.8, { proj: 'missile' }), w2: W('autocannon', 14, 18, .25, { aa: true, proj: 'tracer' }) });
u('c_raptor', 'coalition', 'Raptor', 'Stealth fighter', 'Rules the sky and drops guided bombs on ground targets. Pops flares against missiles. Rearms at an airfield.', { req: 'tech', link: 1, hp: 380, speed: 38, cost: 1600, time: 18, fly: true, fw: true, jet: true, alt: 16, ammo: 4, armor: 'air', r: 2.4, turn: 1.5, sight: 40, mk: 'jet', mo: { type: 'raptor' }, tags: ['air', 'jet'], w: W('sam', 180, 34, .35, { aa: true, ag: false, proj: 'missile' }), w2: W('bomb', 260, 27, .3, { proj: 'missile', splash: 5 }) });
u('c_reaper', 'coalition', 'Reaper', 'Hunter-killer drone', 'Loiters overhead and fires Hellfires. Sees a long way.', { paint: 1, det: 36, link: 1, hp: 220, speed: 16, cost: 1100, time: 14, fly: true, fw: true, alt: 14, armor: 'air', r: 1.8, turn: 1.6, sight: 44, req: 'tech', mk: 'drone', mo: { type: 'reaper' }, tags: ['air', 'drone'], w: W('missile', 90, 24, 3.2, { proj: 'missile' }) });
u('c_engineer', 'coalition', 'Combat Engineer', 'Support infantry', 'Captures derricks, repairs nearby vehicles and finds hidden charges. Dig in: while standing still, infantry within 6 take 25% less damage and entrench in 2 s. Field works: lays anti-tank mines and builds sandbag lines, concertina wire and MG nests. Sweep: clears enemy mines, charges, wire and tank traps from an area.', { eng: 1, fort: 6, hp: 140, speed: 5.5, cost: 250, time: 6, armor: 'inf', r: .6, turn: 12, capt: true, det: 16, paint: 1, heal: { r: 7, rate: .02, tag: 'veh' }, mk: 'inf', mo: { kit: 'engineer' }, tags: ['inf'], w: W('bullet', 9, 15, .36, { proj: 'tracer' }) });
u('c_medic', 'coalition', 'Combat Medic', 'Support infantry', 'Unarmed. Heals infantry around them, twice as fast when they are badly hurt, and treats the squad sharing their building or vehicle. Field revive: once every 30 s, a soldier who falls nearby is only down, and the medic gets them back up.', { hp: 120, speed: 5.8, cost: 250, time: 6, armor: 'inf', r: .6, turn: 12, heal: { r: 8, rate: .04, tag: 'inf', triage: 1 }, revive: 12, mk: 'inf', mo: { kit: 'ranger', medic: 1 }, tags: ['inf'] });
u('c_sniper', 'coalition', 'Sniper Team', 'Marksman', 'Long-range rifle that drops infantry in one or two shots. Slow to reload and fragile. Hidden while standing still until it fires. First shot from hiding does double damage. Hits pin infantry (they cannot fire for a moment) and mark the target for datalinked fire.', { hp: 90, speed: 5, cost: 450, time: 9, armor: 'inf', r: .6, turn: 12, sight: 36, ghillie: 1, mk: 'inf', mo: { kit: 'ranger', sniper: 1 }, tags: ['inf'], w: W('bullet', 110, 32, 3.6, { proj: 'tracer' }) });
u('c_guardian', 'coalition', 'Guardian', 'Laser air defense', 'Stryker with a 50 kW laser. Burns down drones and shoots rockets out of the air. Thermal lock: each hit on the same target heats it up, +15% damage per hit up to +60%.', { ramp: 4, hp: 480, speed: 12, cost: 900, time: 12, r: 1.7, pd: { range: 22, reload: 1.1 }, mk: 'ifv', mo: { type: 'guardian' }, tags: ['veh', 'aa'], w: W('laser', 26, 24, .35, { aa: true, proj: 'beam' }) });
u('c_jammer', 'coalition', 'TLS Jammer', 'Electronic warfare', 'Stryker that jams everything nearby: slower enemy reloads, blinded sensors, drones fall out of the sky. Missile spoofing: guided missiles fired at your vehicles and infantry within 22 lose lock 30% of the time.', { ecm: 22, hp: 440, speed: 12, cost: 1000, time: 14, r: 1.7, req: 'tech', jam: 22, det: 24, sup: 1, mk: 'ifv', mo: { type: 'tls' }, tags: ['veh'] });
u('c_leonidas', 'coalition', 'Leonidas', 'Counter-drone escort', 'Stryker with a high-power microwave array. Microwave pulse: every 4 seconds it sweeps a cone that burns out every FPV, Shahed and micro-drone in it. It does nothing to anything else, and each pulse shows the vehicle to the enemy for 9 seconds. Needs a Joint Ops Center.', { hpm: { range: 24, cone: 1.1, every: 4, reveal: 9 }, hp: 440, speed: 12, cost: 1100, time: 15, r: 1.7, req: 'tech', sup: 1, sight: 32, mk: 'ifv', mo: { type: 'leonidas' }, tags: ['veh'] });
u('c_switch', 'coalition', 'Switchblade', 'Loitering munition', 'Launched with a HIMARS salvo once Replicator is fielded.', { hp: 30, speed: 24, cost: 80, time: 1, fly: true, fw: true, alt: 9, armor: 'air', r: .6, turn: 2.2, auto: 1, life: 45, mk: 'drone', mo: { type: 'altius' }, tags: ['air', 'drone'], w: W('kamikaze', 190, 2.4, 1, { splash: 3 }) });
u('c_valor', 'coalition', 'Valor', 'Tiltrotor transport', 'Carries six infantry or a Humvee and two teams over any terrain.', { hp: 380, speed: 22, cost: 1000, time: 13, fly: true, alt: 10, armor: 'air', r: 2.5, carry: 6, paint: 1, mk: 'heli', mo: { type: 'valor' }, tags: ['air', 'heli'] });
u('c_gunship', 'coalition', 'Ghostrider', 'Heavy gunship', 'Orbits a target with a 105 mm gun and a 30 mm cannon. Slow, and easy meat for air defense.', { hp: 950, speed: 12, cost: 2200, time: 24, fly: true, fw: true, alt: 15, armor: 'air', r: 3.4, turn: 1.1, sight: 40, req: 'tech', link: 1, mk: 'plane', mo: { type: 'ac130' }, tags: ['air'], w: W('arty', 120, 26, 2.4, { splash: 4, proj: 'shell' }), w2: W('autocannon', 20, 24, .22, { proj: 'tracer', heavy: 1 }) });
u('c_cargo', 'coalition', 'Globemaster', 'Supply flight', 'Drops a pallet of cash on a Supply Drop Zone. Shoot it down and the money is lost.', { hp: 700, speed: 20, cost: 1200, time: 1, fly: true, fw: true, alt: 15, armor: 'air', r: 3.6, turn: 1, sight: 20, auto: 1, mk: 'plane', mo: { type: 'c17' }, tags: ['air'] });
u('c_cca', 'coalition', 'Fury', 'Autonomous wingman', 'Uncrewed stealth jet that flies its own sorties. Covers your base until you paint a zone: Escort guards your army, Raid hunts haulers, power and artillery.', { hp: 360, speed: 36, cost: 1200, time: 15, fly: true, fw: true, jet: true, alt: 15, ammo: 4, armor: 'air', r: 2, turn: 1.6, sight: 36, req: 'tech', stealth: 1, auton: ['escort', 'raid', 'strike'], bw: 1, mk: 'jet', mo: { type: 'fury' }, tags: ['air', 'jet', 'drone'], w: W('sam', 150, 32, .35, { aa: true, ag: false, proj: 'missile' }), w2: W('bomb', 220, 26, .3, { proj: 'missile', splash: 4.5 }) });
u('c_altius', 'coalition', 'Altius', 'Autonomous hunter', 'Tube-launched drone that orbits a zone on its own, marks high-value targets for datalink and dives on supply haulers.', { hp: 170, speed: 15, cost: 900, time: 12, fly: true, fw: true, alt: 12, armor: 'air', r: 1.2, turn: 1.8, sight: 42, paint: 1, det: 30, req: 'tech', auton: ['hunt', 'escort', 'strike'], bw: 1, mk: 'drone', mo: { type: 'altius' }, tags: ['air', 'drone'], w: W('missile', 70, 20, 4.2, { proj: 'missile' }) });
u('c_f35', 'coalition', 'Lightning', 'Autonomous strike fighter', 'F-35A that hunts air defenses and gun positions by itself: it picks the site with the least cover, fires, flies home to rearm and goes out again, and scouts enemy bases when it knows of no target. Two AARGM-ER missiles a sortie from internal bays, never more. Stealth: cannot be seen or shot at until it fires, then shows for 4 s, unless a detector or radar is tracking it. Needs a Comms Relay.', { req: 'relay', hp: 420, speed: 36, cost: 2800, time: 28, fly: true, fw: true, jet: true, alt: 16, ammo: 2, bay: 1, armor: 'air', r: 2.4, turn: 1.5, sight: 44, stealth: 1, show: 4, sead: 1, auton: ['dead', 'sead'], bw: 2, mk: 'jet', mo: { type: 'f35' }, tags: ['air', 'jet'], w: W('bomb', 1000, 30, .5, { proj: 'missile', splash: 5 }) });

/* ---- Iron Meridian ---- */
u('m_dozer', 'meridian', 'Dozer', 'Builder', 'Constructs and repairs buildings.', { hp: 360, speed: 7, cost: 500, time: 9, role: 'builder', mk: 'dozer', tags: ['veh'] });
u('m_truck', 'meridian', 'Ural', 'Supply truck', 'Six-wheel hauler. Big loads, slow turnaround.', { hp: 340, speed: 12, cost: 500, time: 8, role: 'hauler', cap: 120, r: 1.7, mk: 'truck', mo: { type: 'supply' }, tags: ['veh'] });
u('m_conscript', 'meridian', 'Conscript', 'Rifle infantry', 'Cheap and plentiful. Can capture oil derricks. Last stand: below 35% health, fires 40% faster and takes 20% less damage.', { last: 1, hp: 100, speed: 5.5, cost: 130, time: 4, armor: 'inf', r: .6, turn: 12, capt: true, mk: 'inf', mo: { kit: 'conscript' }, tags: ['inf'], w: W('bullet', 10, 16, .38, { proj: 'tracer' }) });
u('m_kornet', 'meridian', 'HJ-12 Team', 'Anti-tank infantry', 'Fire-and-forget Red Arrow missiles. Also engages aircraft. Tandem warhead: ignores active protection, and the crew of any vehicle it hits is shocked and cannot fire for 1.5 s.', { hp: 110, speed: 5, cost: 270, time: 6, armor: 'inf', r: .6, turn: 12, mk: 'inf', mo: { kit: 'conscript', launcher: 1 }, tags: ['inf', 'at'], w: W('missile', 62, 22, 2.7, { tandem: 1, shock: 1.5, aa: true, proj: 'missile' }) });
u('m_btr', 'meridian', 'BTR', 'Armored personnel carrier', 'Eight wheels and a heavy machine gun. Fast flanker that spots hidden units. Firing ports: four infantry can ride inside and fire out.', { ride: 4, det: 18, hp: 400, speed: 13.5, cost: 450, time: 8, r: 1.6, mk: 'ifv', mo: { type: 'btr' }, tags: ['veh', 'ifv'], w: W('autocannon', 15, 19, .26, { aa: true, proj: 'tracer' }) });
u('m_tunguska', 'meridian', 'Tunguska', 'Air defense vehicle', 'Twin 30mm cannons and missiles. Also chews up infantry. Proximity fuze: shells burst near aircraft and also hit other aircraft within 6.', { hp: 420, speed: 10, cost: 800, time: 11, r: 1.6, mk: 'ifv', mo: { type: 'tunguska' }, tags: ['veh', 'aa'], w: W('autocannon', 20, 26, .2, { aa: true, proj: 'tracer', heavy: 1, prox: 6 }) });
u('m_t90', 'meridian', 'T-90', 'Main battle tank', 'Solid and affordable. Best fielded in numbers. Kontakt-5: reactive armor stops 75% of the first missile or rocket every 12 s (top-attack and tandem warheads get through).', { era: 12, hp: 620, speed: 9.5, cost: 750, time: 11, armor: 'heavy', r: 1.8, mk: 'tank', mo: { type: 't90' }, tags: ['veh', 'tank'], w: W('cannon', 78, 21, 2.2, { proj: 'shell' }) });
u('m_msta', 'meridian', 'Msta', 'Self-propelled howitzer', '152mm gun with the longest barrel in the army. Suppression: infantry caught in the blast is pinned and cannot fire for 2 s.', { link: 1, hp: 400, speed: 7, cost: 1100, time: 15, r: 1.8, mk: 'spg', mo: { type: 'msta' }, tags: ['veh', 'arty'], w: W('arty', 170, 48, 6, { splash: 5.5, minRange: 12, proj: 'arc', pin: 2 }) });
u('m_armata', 'meridian', 'Armata', 'Heavy tank', 'Unmanned turret, enormous gun. Slow and very hard to kill. Afghanit: built-in active protection shoots down one missile or drone every 10 s.', { aps: 10, hp: 1500, speed: 6.5, cost: 1800, time: 24, armor: 'heavy', r: 2.2, req: 'tech', mk: 'tank', mo: { type: 'armata' }, tags: ['veh', 'tank'], w: W('cannon', 170, 23, 2.6, { proj: 'shell', splash: 2 }) });
u('m_phl', 'meridian', 'PHL-16', 'Guided rocket launcher', 'Eight 370 mm guided rockets from two sealed pods, at the longest range of any launcher. Fire Dragon: inertial guidance ignores GPS spoofing, so a Jammer Van neither scatters its rockets nor hides its targets from the salvo. Needs a Design Bureau.', { igps: 1, link: 1, hp: 340, speed: 10, cost: 1500, time: 18, r: 2.1, req: 'tech', mk: 'truck', mo: { type: 'phl' }, tags: ['veh', 'arty'], w: W('rocket', 105, 60, 11, { splash: 4.5, minRange: 14, burst: 8, burstGap: .3, spread: 2.5, proj: 'rocket' }) });
u('m_smerch', 'meridian', 'Smerch', 'Heavy rocket launcher', 'Twelve 300mm rockets flatten an area. Saturation: too many rockets to stop, point defenses cannot shoot them down.', { link: 1, hp: 380, speed: 8, cost: 1900, time: 22, r: 2.1, req: 'tech', mk: 'truck', mo: { type: 'smerch' }, tags: ['veh', 'arty'], w: W('rocket', 85, 56, 14, { splash: 6, minRange: 16, burst: 12, burstGap: .22, spread: 9, proj: 'rocket', nopd: 1 }) });
u('m_hind', 'meridian', 'Hind', 'Helicopter gunship', 'Flying tank. Rocket pods and a nose gun.', { hp: 620, speed: 13, cost: 1300, time: 16, fly: true, alt: 10, armor: 'air', r: 2.4, mk: 'heli', mo: { type: 'hind' }, tags: ['air', 'heli'], w: W('rocket', 45, 20, .9, { proj: 'rocket', splash: 3 }), w2: W('autocannon', 12, 17, .22, { aa: true, proj: 'tracer' }) });
u('m_flanker', 'meridian', 'J-16', 'Multirole fighter', 'Heavy twin-engine Flanker derivative. Six bombs or missiles a sortie.', { hp: 460, speed: 34, cost: 1500, time: 18, fly: true, fw: true, jet: true, alt: 16, ammo: 6, armor: 'air', r: 2.6, turn: 1.3, sight: 38, mk: 'jet', mo: { type: 'flanker' }, tags: ['air', 'jet'], w: W('sam', 130, 30, .35, { aa: true, ag: false, proj: 'missile' }), w2: W('bomb', 210, 26, .28, { proj: 'missile', splash: 5.5 }) });
u('m_hacker', 'meridian', 'Cyber Specialist', 'Support infantry', 'Earns steady income while standing still. Shuts down a vehicle or building at range. Siphon: shutting down an enemy building also drains up to $200 from its owner. Takeover: it holds the link on a building it has shut down, and after 14 s in range the building changes sides; several specialists work faster. Headquarters, air bases and strategic buildings cannot be taken, and the link breaks if the specialist moves off, is stunned or dies. Subversion: now and then an enemy unit within 12 defects to you, cheap ones sooner.', { hack: 14, subv: { r: 12, p: .005 }, show: 5, hp: 90, speed: 5, cost: 400, time: 8, armor: 'inf', r: .6, turn: 12, req: 'cyber', income: 14, sup: 1, mk: 'inf', mo: { kit: 'hacker' }, tags: ['inf', 'cyber'], w: W('emp', 0, 22, 26, { steal: 200, stun: 10, proj: 'pulse' }) });
u('m_medic', 'meridian', 'Field Medic', 'Support infantry', 'Unarmed. Heals infantry around them, twice as fast when they are badly hurt, and treats the squad sharing their building or vehicle. Field revive: once every 30 s, a soldier who falls nearby is only down, and the medic gets them back up.', { hp: 95, speed: 5.5, cost: 200, time: 5, armor: 'inf', r: .6, turn: 12, heal: { r: 8, rate: .035, tag: 'inf', triage: 1 }, revive: 12, mk: 'inf', mo: { kit: 'conscript', medic: 1 }, tags: ['inf'] });
u('m_sniper', 'meridian', 'Marksman', 'Marksman', 'Long-range rifle that picks off infantry. Slow to reload and fragile. Hidden while standing still until it fires. First shot from hiding does double damage. Hits pin infantry (they cannot fire for a moment) and mark the target for datalinked fire.', { hp: 85, speed: 5, cost: 380, time: 8, armor: 'inf', r: .6, turn: 12, sight: 35, ghillie: 1, mk: 'inf', mo: { kit: 'conscript', sniper: 1 }, tags: ['inf'], w: W('bullet', 100, 31, 3.8, { proj: 'tracer' }) });
u('m_command', 'meridian', 'Command Track', 'Command vehicle', 'ZBD-04A with a mast radar. Nearby units fire faster and take less damage. Detects hidden units. Fire direction: marks everything it sees, so Msta and Smerch fire hits it 20% harder from 20% farther.', { paint: 1, hp: 560, speed: 10.5, cost: 900, time: 12, r: 1.7, aura: 16, det: 24, mk: 'ifv', mo: { type: 'zbd' }, tags: ['veh', 'ifv'], w: W('autocannon', 16, 19, .3, { aa: true, proj: 'tracer', heavy: 1 }) });
u('m_brem', 'meridian', 'BREM', 'Recovery vehicle', 'Repairs vehicles around it and hauls wrecks back for scrap value. Triage: badly damaged vehicles repair twice as fast.', { hp: 620, speed: 9, cost: 700, time: 10, armor: 'heavy', r: 1.8, heal: { r: 9, rate: .025, tag: 'veh', triage: 1 }, salv: 1, sup: 1, mk: 'ifv', mo: { type: 'brem' }, tags: ['veh'] });
u('m_tos', 'meridian', 'TOS-1A', 'Thermobaric launcher', 'Short-range fuel-air rockets. Burns out infantry, bunkers and anything garrisoned. Scorched earth: every rocket leaves the ground burning for 5 s.', { hp: 700, speed: 7.5, cost: 1500, time: 18, armor: 'heavy', r: 1.9, req: 'tech', mk: 'spg', mo: { type: 'tos' }, tags: ['veh', 'arty'], w: W('thermo', 60, 27, 11, { splash: 5.5, minRange: 7, burst: 8, burstGap: .2, spread: 5, proj: 'rocket', flush: 1, burn: [3, 12, 5] }) });
u('m_wingloong', 'meridian', 'Wing Loong', 'Strike drone', 'Cheap armed drone built in numbers. Overwhelms air defense in packs.', { hp: 150, speed: 15, cost: 700, time: 9, fly: true, fw: true, alt: 13, armor: 'air', r: 1.7, turn: 1.6, sight: 36, mk: 'drone', mo: { type: 'wingloong' }, tags: ['air', 'drone'], w: W('missile', 62, 22, 3.6, { proj: 'missile' }) });
u('m_j20', 'meridian', 'J-20', 'Stealth interceptor', 'Hunts aircraft. Invisible until it fires. Cannot attack ground targets.', { hp: 400, speed: 40, cost: 1700, time: 19, fly: true, fw: true, jet: true, alt: 16, ammo: 6, armor: 'air', r: 2.6, turn: 1.5, sight: 42, req: 'tech', stealth: 1, mk: 'jet', mo: { type: 'j20' }, tags: ['air', 'jet'], w: W('sam', 190, 36, .35, { aa: true, ag: false, proj: 'missile' }) });
u('m_wolf', 'meridian', 'Robot Wolf', 'Autonomous ground robot', 'Armed quadruped that runs in packs. Paint a zone and the pack raids haulers or guards your column by itself.', { hp: 170, speed: 14, cost: 450, time: 6, r: .9, turn: 9, sight: 30, req: 'wolfbay', auton: ['raid', 'escort'], bw: 1, mk: 'car', mo: { type: 'wolf' }, tags: ['veh', 'bot'], w: W('bullet', 11, 16, .22, { aa: true, proj: 'tracer' }) });
u('m_hive', 'meridian', 'Jiu Tian', 'Drone carrier', 'Flying mothership. Orbits a zone and keeps launching micro-drones at whatever it can see. Needs a Robotics Bay.', { hp: 900, speed: 11, cost: 3000, time: 30, fly: true, fw: true, alt: 17, armor: 'air', r: 3.6, turn: 1, sight: 44, req: 'wolfbay', auton: ['swarm', 'strike'], bw: 3, hive: { id: 'm_micro', every: 3.5, max: 8 }, mk: 'plane', mo: { type: 'jiutian' }, tags: ['air'] });
u('m_micro', 'meridian', 'Micro Drone', 'Swarm munition', 'Launched by the Jiu Tian. Small warhead, but there is always another one.', { hp: 25, speed: 20, cost: 60, time: 1, fly: true, alt: 6, armor: 'air', r: .6, auto: 1, mk: 'drone', mo: { type: 'quad' }, tags: ['air', 'drone'], w: W('kamikaze', 100, 2.2, 1, { splash: 2.5, aa: true }) });

/* ---- Ashfall Network ---- */
u('a_worker', 'ashfall', 'Worker', 'Builder', 'Builds and repairs by hand. Cheap, fragile.', { hp: 90, speed: 6, cost: 200, time: 5, role: 'builder', armor: 'inf', r: .6, turn: 12, mk: 'inf', mo: { kit: 'worker' }, tags: ['inf'] });
u('a_pickup', 'ashfall', 'Pickup', 'Supply hauler', 'Battered pickup that carries scrap to market.', { hp: 200, speed: 14, cost: 380, time: 6, role: 'hauler', cap: 72, mk: 'car', mo: { type: 'pickup' }, tags: ['veh'] });
u('a_militia', 'ashfall', 'Militia', 'Rifle infantry', 'The cheapest gun in the game. Can capture oil derricks. Scavenge: each enemy soldier killed adds 10% damage, up to three times.', { scav: 1, hp: 85, speed: 6.2, cost: 110, time: 3.5, armor: 'inf', r: .6, turn: 12, capt: true, mk: 'inf', mo: { kit: 'militia' }, tags: ['inf'], w: W('bullet', 9, 15, .4, { proj: 'tracer' }) });
u('a_rpg', 'ashfall', 'RPG Team', 'Anti-tank infantry', 'Unguided rockets. Dangerous in a crowd. Incendiary: vehicles it hits burn for 4 s.', { hp: 95, speed: 5.8, cost: 210, time: 5, armor: 'inf', r: .6, turn: 12, mk: 'inf', mo: { kit: 'militia', launcher: 2 }, tags: ['inf', 'at'], w: W('missile', 60, 19, 2.3, { burn: 4, aa: true, proj: 'rocket' }) });
u('a_technical', 'ashfall', 'Technical', 'Gun truck', 'Pickup with a heavy machine gun bolted to the bed. Very fast. Gun bed: two fighters can ride in the back and fire out.', { ride: 2, salv: 1, hp: 240, speed: 17, cost: 380, time: 7, sight: 32, mk: 'car', mo: { type: 'pickup', gun: 'mg' }, tags: ['veh'], w: W('bullet', 14, 18, .2, { aa: true, proj: 'tracer' }) });
u('a_flak', 'ashfall', 'Flak Truck', 'Mobile air defense', 'ZU-23 twin autocannon on a flatbed. Hits air and ground. Ground mode: the ZU-23 does 30% more damage to infantry.', { salv: 1, hp: 260, speed: 13, cost: 600, time: 9, mk: 'car', mo: { type: 'pickup', gun: 'zu' }, tags: ['veh', 'aa'], w: W('autocannon', 17, 25, .18, { aa: true, proj: 'tracer', heavy: 1, vsInf: 1.3 }) });
u('a_t55', 'ashfall', 'T-55', 'Medium tank', 'Cold War relic, welded back together. Cheap armor. Hull down: after 3 s standing still, takes 20% less damage and shoots 10% farther.', { hull: 1, salv: 1, hp: 470, speed: 9.5, cost: 520, time: 9, armor: 'heavy', r: 1.7, mk: 'tank', mo: { type: 't55' }, tags: ['veh', 'tank'], w: W('cannon', 60, 20, 2.3, { proj: 'shell' }) });
u('a_grad', 'ashfall', 'Grad', 'Rocket truck', 'Forty-tube launcher on a truck. Hit and run. Shoot and scoot: after a salvo it drives 40% faster for 8 s and counter-battery radar cannot track it.', { scoot: 8, salv: 1, hp: 240, speed: 12, cost: 900, time: 12, r: 1.8, mk: 'truck', mo: { type: 'grad' }, tags: ['veh', 'arty'], w: W('rocket', 48, 44, 8, { splash: 4.5, minRange: 10, burst: 10, burstGap: .16, spread: 8, proj: 'rocket' }) });
u('a_scud', 'ashfall', 'Scud Launcher', 'Ballistic missile', 'One huge warhead at extreme range. Needs a Black Market. Fuel fire: the impact leaves a crater burning for 12 s.', { hp: 300, speed: 7.5, cost: 1500, time: 20, r: 2.1, req: 'market', salv: 1, mk: 'truck', mo: { type: 'scud' }, tags: ['veh', 'arty'], w: W('arty', 520, 72, 16, { splash: 9, minRange: 20, proj: 'scud', burn: [7, 30, 12] }) });
u('a_fpv', 'ashfall', 'FPV Drone', 'Kamikaze drone', 'Flies into one target and explodes. One use.', { hp: 40, speed: 21, cost: 250, time: 6, fly: true, alt: 6, armor: 'air', r: .8, mk: 'drone', mo: { type: 'quad' }, tags: ['air', 'drone'], w: W('kamikaze', 230, 2.4, 1, { splash: 3.5, aa: true }) });
u('a_shahed', 'ashfall', 'Shahed', 'Loitering munition', 'Long-range flying bomb. Devastating against buildings.', { hp: 70, speed: 17, cost: 500, time: 9, fly: true, fw: true, alt: 11, armor: 'air', r: 1.2, turn: 1.8, mk: 'drone', mo: { type: 'shahed' }, tags: ['air', 'drone'], w: W('kamikaze', 420, 2.6, 1, { splash: 6, bldBonus: 1.8 }) });
u('a_mortar', 'ashfall', 'Mortar Team', 'Light artillery', 'Lobs shells over walls. The cheapest answer to a static defense. Flare rounds: every shell lights up its landing spot for 8 s.', { hp: 80, speed: 5, cost: 180, time: 5, armor: 'inf', r: .8, turn: 12, mk: 'inf', mo: { kit: 'militia', mortar: 1 }, tags: ['inf', 'arty'], w: W('arty', 52, 34, 4.2, { flare: 10, splash: 3.5, minRange: 8, proj: 'arc' }) });
u('a_saboteur', 'ashfall', 'Saboteur', 'Infiltrator', 'Unseen until detected. Plants a charge that wrecks a building and knocks it offline. Dead man’s switch: if killed, its charge goes off where it falls.', { dms: { type: 'arty', dmg: 160, splash: 4.5 }, hp: 90, speed: 6.5, cost: 450, time: 9, armor: 'inf', r: .6, turn: 12, req: 'market', stealth: 1, mk: 'inf', mo: { kit: 'saboteur' }, tags: ['inf'], w: W('charge', 900, 5.5, 22, { stun: 20, proj: 'plant' }) });
u('a_sapper', 'ashfall', 'Sapper', 'Tunnel charge', 'Unseen until detected. Digs a charge in under a building from 30 away: six seconds after it starts, the charge goes off beneath the foundations where no point defense can reach it. Half again as much damage to power plants. Kill the sapper before the dig is done and nothing happens. Needs a Black Market.', { hp: 90, speed: 6, cost: 600, time: 11, armor: 'inf', r: .6, turn: 12, req: 'market', stealth: 1, mk: 'inf', mo: { kit: 'saboteur', sapper: 1 }, tags: ['inf'], w: W('charge', 1300, 30, 26, { stun: 6, proj: 'tunnel', dig: 6 }) });
u('a_medic', 'ashfall', 'Medic', 'Support infantry', 'Unarmed. Heals fighters around them, twice as fast when they are badly hurt, and treats the ones sharing their building or truck. Field revive: once every 30 s, a fighter who falls nearby is only down, and the medic gets them back up.', { hp: 80, speed: 6.2, cost: 150, time: 4, armor: 'inf', r: .6, turn: 12, heal: { r: 7, rate: .035, tag: 'inf', triage: 1 }, revive: 12, mk: 'inf', mo: { kit: 'militia', medic: 1 }, tags: ['inf'] });
u('a_sniper', 'ashfall', 'Sharpshooter', 'Marksman', 'Old long rifle with a good scope. Picks off infantry from range, then melts back into cover. Hidden while standing still until it fires. First shot from hiding does double damage. Hits pin infantry (they cannot fire for a moment) and mark the target for datalinked fire.', { hp: 70, speed: 5.8, cost: 320, time: 7, armor: 'inf', r: .6, turn: 12, sight: 34, ghillie: 1, mk: 'inf', mo: { kit: 'militia', sniper: 1 }, tags: ['inf'], w: W('bullet', 95, 30, 3.4, { proj: 'tracer' }) });
u('a_quad', 'ashfall', 'Quad Bike', 'Scout', 'Very fast, very cheap. Picks up scrap and sees a long way. Full throttle: at speed, direct fire does 40% less damage to it.', { evade: 1, hp: 110, speed: 21, cost: 200, time: 4, r: 1, sight: 36, det: 24, salv: 1, mk: 'car', mo: { type: 'quad' }, tags: ['veh'], w: W('bullet', 8, 15, .3, { proj: 'tracer' }) });
u('a_breacher', 'ashfall', 'Breacher', 'Remote bomb truck', 'Radio-driven armored truck packed with explosives. One use. Shockwave: the blast knocks buildings offline for 8 s and stuns vehicles.', { hp: 320, speed: 13, cost: 550, time: 8, r: 1.7, mk: 'truck', mo: { type: 'breacher' }, tags: ['veh'], w: W('kamikaze', 650, 3, 1, { splash: 6.5, bldBonus: 1.5, stun: 8 }) });
u('a_vbied', 'ashfall', 'Car Bomb', 'Disguised bomb', 'A supply pickup with the bed full of explosives. One use. Disguise: enemy gunners take it for a hauler and hold fire until it is within 9, unless a spotter has marked it or you order them to shoot. Needs a Black Market.', { disg: 9, hp: 200, speed: 15, cost: 500, time: 8, req: 'market', mk: 'car', mo: { type: 'pickup' }, tags: ['veh'], w: W('kamikaze', 560, 3, 1, { splash: 6, bldBonus: 1.4 }) });
u('a_van', 'ashfall', 'Jammer Van', 'Concealment', 'Hides friendly units around it from everything except detectors, and breaks the control link of enemy autonomous units nearby. GPS spoofing: enemy artillery aimed at your ground units within 12 scatters wide, and they cannot be marked for datalinked fire.', { gps: 12, hp: 220, speed: 13, cost: 700, time: 10, r: 1.5, req: 'market', cloak: 12, spoof: 16, sup: 1, mk: 'car', mo: { type: 'van' }, tags: ['veh'] });

u('a_wave', 'ashfall', 'Shahed', 'Swarm munition', 'Launched in a wave by the Swarm Foundry.', { hp: 60, speed: 18, cost: 150, time: 1, fly: true, fw: true, alt: 11, armor: 'air', r: 1.2, turn: 1.8, auto: 1, life: 100, mk: 'drone', mo: { type: 'shahed' }, tags: ['air', 'drone'], w: W('kamikaze', 380, 2.6, 1, { splash: 5, bldBonus: 1.5, burn: [5, 26, 12] }) });

const BR = {
  hq: { size: 6, hp: 12000, cost: 2500, time: 50, power: 5, sight: 40 },
  power: { size: 4, hp: 2500, cost: 700, time: 14, power: 6 },
  depot: { size: 5, hp: 4000, cost: 1200, time: 18, power: -1 },
  barracks: { size: 4, hp: 3500, cost: 500, time: 12, power: -1 },
  factory: { size: 6, hp: 5000, cost: 1600, time: 22, power: -2 },
  airfield: { size: 8, hp: 4500, cost: 1800, time: 26, power: -3, req: 'factory', slots: 4 },
  tech: { size: 4, hp: 3500, cost: 1800, time: 26, power: -3, req: ['factory', 'airfield'] },
  turret: { size: 2, hp: 3000, cost: 700, time: 10, power: -1, sight: 34, det: 12, req: ['barracks', 'factory'], w: W('cannon', 90, 30, 1, { proj: 'shell', vsInf: 2.2 }) },
  aa: { size: 2, hp: 2500, cost: 800, time: 10, power: -2, sight: 38, req: ['barracks', 'factory', 'airfield'], w: W('sam', 85, 36, 1.5, { aa: true, ag: false, proj: 'missile' }) },
  dropzone: { size: 4, hp: 2500, cost: 1500, time: 18, power: -1, req: 'tech' },
  relay: { size: 3, hp: 2200, cost: 1600, time: 20, power: -3, req: 'tech', sight: 44, det: 30 },
  fb_cram: { size: 2, hp: 3400, cost: 500, time: 9, power: -2, sight: 36, det: 12, up: 1, pd: { range: 26, reload: .55, mag: 8, rearm: 8 }, w: W('autocannon', 18, 28, .12, { aa: true, ag: false, proj: 'tracer', heavy: 1 }) },
  fb_tow: { size: 2, hp: 3400, cost: 500, time: 9, power: -1, sight: 38, det: 12, up: 1, w: W('missile', 150, 36, 2.4, { proj: 'missile' }) },
  fb_radar: { size: 2, hp: 3000, cost: 400, time: 9, power: -2, sight: 46, det: 34, up: 1, cbr: 95 },
  heavy: { size: 6, hp: 5500, cost: 1800, time: 26, power: -4, req: 'factory', excl: 'cyber' },
  cyber: { size: 4, hp: 3000, cost: 1600, time: 22, power: -3, req: 'tech', excl: 'heavy', income: 32 },
  pillbox: { size: 2, hp: 3600, cost: 350, time: 8, power: 0, sight: 30, det: 10, req: 'barracks', gar: 4 },
  tunnel: { size: 2, hp: 1800, cost: 450, time: 9, power: 0, sight: 22, req: 'barracks', stealth: 1, net: 12 },
  market: { size: 4, hp: 3200, cost: 1500, time: 20, power: 0, req: 'tech', income: 32 },
  wolfbay: { size: 4, hp: 3800, cost: 2200, time: 28, power: -4, req: 'tech', bw: 6 },
  decoy: { size: 2, hp: 160, cost: 100, time: 4, power: 0, sight: 6, bait: 1 },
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
  hq: ['Headquarters', 'Trains builders and haulers.'], power: ['Power plant', 'Supplies power. Low power halves production and shuts down defenses.'],
  depot: ['Supply depot', 'Drop-off point for haulers. Comes with one free hauler.'], barracks: ['Infantry', 'Trains infantry.'],
  factory: ['Vehicles', 'Builds ground vehicles.'], airfield: ['Aircraft', 'Builds aircraft. Each airfield rearms four jets.'],
  tech: ['Technology', 'Unlocks advanced units.'], turret: ['Ground defense', 'Engages ground targets automatically.'], aa: ['Air defense', 'Engages aircraft automatically.'],
  dropzone: ['Late economy', 'A cargo flight delivers $1,200 every 90 seconds. The aircraft can be shot down on the way in.'],
  relay: ['Network', 'Every enemy your team can see counts as marked for datalink. Enemy artillery that fires from the fog anywhere on the map is shown and marked for 15 seconds. General powers recharge 20% faster.'],
  fb_cram: ['Point defense', 'Shoots down rockets, artillery, mortar rounds and drones. Eight intercepts, then 8 seconds to reload: a salvo bigger than its magazine gets through. Cannot stop guided missiles or hit ground targets.'], fb_tow: ['Anti-armor', 'Long-range guided missiles against vehicles.'],
  fb_radar: ['Counter-battery radar', 'Shows and marks enemy artillery for 15 seconds the moment it fires. Idle Paladins and HIMARS in range fire back on their own. Detects hidden units.'],
  heavy: ['Macro commitment', 'Vehicles and aircraft cost 15% less and the Tank Works builds 20% faster. Cannot be combined with a Cyber Operations Hub.'],
  cyber: ['Economy and tech', 'Steady income. Unlocks Cyber Specialists, their Deep Cover upgrade and EMP shells for artillery. Cannot be combined with a Heavy Industry Complex.'],
  pillbox: ['Garrison', 'Holds four infantry teams. They fire from inside with extra range and cannot be hit until the pillbox falls.'],
  tunnel: ['Transport network', 'Units that enter one tunnel can leave from any other. Hidden from the enemy until detected.'],
  market: ['Economy and tech', 'Steady income. Unlocks the Scud, Car Bomb, Saboteur, Sapper and Jammer Van, the Decoy Salvo, and sells one of three upgrades.'],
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
B.coalition_airfield.req = 'power';
Object.assign(B.meridian_barracks, { cost: 450, time: 10, hp: 4200 }); Object.assign(B.meridian_factory, { cost: 1500, time: 20, hp: 6000 }); Object.assign(B.meridian_airfield, { cost: 2000, time: 30 }); Object.assign(B.meridian_depot, { cost: 1300, time: 20, hp: 4600 }); Object.assign(B.meridian_tech, { time: 30 }); B.coalition_tech.bw = 2; B.coalition_relay.bw = 4; B.meridian_cyber.bw = 3; B.meridian_tech.bw = 1;
B.coalition_tech.desc = 'Unlocks advanced units and doctrines. Supplies 2 bandwidth for autonomous units.'; B.coalition_relay.desc += ' Supplies 4 bandwidth.'; B.meridian_cyber.desc += ' Supplies 3 bandwidth.'; B.coalition_tech.cost = 1600; B.ashfall_tech.req = 'barracks';
Object.assign(B.coalition_turret, { cost: 450, time: 8, power: 0, desc: 'Sandbagged gun pit. Upgrade it into a C-RAM, TOW or radar firebase.', ups: ['fb_cram', 'fb_tow', 'fb_radar'], w: W('bullet', 20, 24, .16, { aa: true, proj: 'tracer' }) });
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

/* neutral */
B.derrick = { id: 'derrick', role: 'derrick', f: null, name: 'Oil Derrick', cls: 'Capturable', desc: 'Send rifle infantry to capture it. Pays $25 every 2 seconds.', kind: 'bld', armor: 'bld', tags: ['bld'], size: 2, r: 2.2, hp: 1200, cost: 0, time: 0, power: 0, sight: 20, neutral: true };

B.refinery = { id: 'refinery', role: 'derrick', mdl: 'refinery', f: null, name: 'Oil Refinery', cls: 'Capturable', desc: 'Send rifle infantry to capture it. Takes twice as long as a derrick and pays $90 every 2 seconds.', kind: 'bld', armor: 'bld', tags: ['bld'], size: 6, r: 6.6, hp: 6000, cost: 0, time: 0, power: 0, sight: 28, neutral: true, pay: 90, capT: 10 };

/* civilian buildings on the map: empty and untouchable until infantry move in, then they fire out and the building can be shot down.
   tall ones (two storeys or more) give their garrison extra sight and range */
const civ = (type, name, gar, hp, tall) => (B['civ_' + type] = { id: 'civ_' + type, role: 'civ', civ: 1, f: null, name, cls: tall ? 'Tall building · garrison' : 'Civilian building · garrison', desc: `Holds ${gar} infantry teams. They fire out and cannot be hit until it falls.` + (tall ? ' High floors give extra sight and range.' : ''), kind: 'bld', armor: 'bld', tags: ['bld'], size: 4, r: 3, hp, cost: 0, time: 0, power: 0, sight: 0, gar, tall: tall ? 1 : 0 });
civ('house', 'House', 3, 900); civ('house2', 'Two-storey House', 4, 1200, 1); civ('shop', 'Shop', 4, 1000); civ('apt', 'Apartment Block', 6, 1800, 1);
civ('warehouse', 'Warehouse', 6, 1600); civ('tower', 'Tower', 2, 700, 1); civ('station', 'Fuel Station', 3, 800);
Object.assign(civ('fort', 'Strongpoint', 4, 3600, 1), { mdl: 'fort', cls: 'Strongpoint · garrison', desc: 'A sandbagged blockhouse that takes three times the punishment of a house. Holds 4 infantry teams, who fire out with extra sight and range and cannot be hit until it falls.' });

export const POW = {
  recon: { name: 'Satellite Scan', desc: 'Reveal a large area for 25 seconds. Enemy buildings in it are marked for 30 seconds: datalinked fire hits them harder.', cd: 80, init: 20, r: 44 },
  strike: { name: 'Raptor Strike', desc: 'A pair of Raptors drops guided bombs on the target.', cd: 170, init: 210, r: 11, dmg: true },
  carpet: { name: 'Carpet Bombing', desc: 'A B-52 lays a long line of bombs through the target.', cd: 260, init: 360, r: 16, dmg: true },
  airdrop: { name: 'Armor Airdrop', desc: 'A C-17 parachutes two Abrams and a Bradley onto the target.', cd: 260, init: 300, r: 9 },
  dronestrike: { name: 'Reaper Strike', desc: 'Three Hellfires from orbiting drones hit the largest targets in the area.', cd: 140, init: 200, r: 12, dmg: true },
  repair: { name: 'Field Repairs', desc: 'Restore half health to your units in the area.', cd: 120, init: 120, r: 20 },
  barrage: { name: 'Artillery Barrage', desc: 'Sixteen heavy shells land on the target over six seconds.', cd: 190, init: 220, r: 14, dmg: true },
  firestorm: { name: 'Thermobaric Strike', desc: 'A single fuel-air rocket burns out everything in a wide radius.', cd: 270, init: 380, r: 15, dmg: true },
  reserve: { name: 'Reserve Column', desc: 'Three T-90s and two BTRs arrive at your headquarters and attack-move to the target.', cd: 260, init: 300, r: 8 },
  gunships: { name: 'Gunship Wing', desc: 'Three Hinds arrive at your headquarters and attack-move to the target.', cd: 260, init: 300, r: 8 },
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
POW.harm = { name: 'HARM Strike', desc: 'Six anti-radiation missiles home on what is emitting in the area: powered air defenses and C-RAM first, then radars and Jammer Vans. Does nothing if there is nothing to home on.', cd: 150, r: 26, dmg: true };
POW.decoysalvo = { name: 'Decoy Salvo', desc: 'Sixteen dummy rockets fall on the target over six seconds. They do almost no damage; they are there to empty C-RAM magazines before the real salvo.', cd: 90, r: 14 };
/* Past minute 15 a power can be marked up twice for cash and rank. Marks recharge it 15% faster, widen jamming and blackouts by 20%, and make each hit take 5% of the maximum health of base defenses and power plants. */
export const MARK_COST = { after: 900, 1: 2500, 2: 4000 };
for (const k of ['strike', 'carpet', 'dronestrike', 'barrage', 'firestorm', 'scudstrike', 'tomahawk', 'dongfeng', 'mortars', 'ewjam', 'harm', 'blackout', 'heist']) POW[k].mark = 1;
POW.terror = { name: 'Panic Broadcast', desc: 'Pick an enemy building. It shuts down in a panic, and 8 seconds later its crew is gone and it is yours. Headquarters, airfields, superweapons and tunnels cannot be turned. The owner can still sell it in time.', cd: 200, r: 6, gate: 'intel', bld: 'intel', pick: 1 };
for (const k in POW) { POW[k].id = k; if (POW[k].sw) POW[k].bld = POW[k].gate = 'super'; }
POW.repair.init = 90; POW.ambush.init = 90;
/* Every power is researched at a building before it can be used: [building role, cost, seconds]. */
const RES = {
  recon: ['hq', 300, 15], strike: ['airfield', 1500, 30], carpet: ['tech', 2500, 45], airdrop: ['dropzone', 2000, 40], dronestrike: ['airfield', 1200, 30],
  tomahawk: ['tech', 2000, 40], ewjam: ['relay', 1200, 30], harm: ['relay', 1400, 30], decoysalvo: ['market', 700, 20], airlift: ['dropzone', 1000, 30],
  repair: ['depot', 600, 20], barrage: ['tech', 1600, 35], firestorm: ['tech', 2500, 45], reserve: ['depot', 2000, 40], gunships: ['airfield', 2000, 40],
  dongfeng: ['tech', 2200, 45], levy: ['barracks', 900, 25], heist: ['cyber', 1500, 35],
  ambush: ['tunnel', 800, 25], blackout: ['tech', 1500, 35], swarm: ['tech', 1800, 35], scudstrike: ['market', 2500, 45], convoy: ['factory', 1500, 30],
  mortars: ['barracks', 700, 20], scraprun: ['market', 800, 25], decoys: ['tech', 600, 20],
};
for (const k in RES) [POW[k].bld, POW[k].res, POW[k].rt] = RES[k];

/* One-of-N commitments. swap = seconds before it can be changed again, 0 = permanent. */
export const CHOICE = {
  coalition: { req: 'tech', swap: 60, title: 'Doctrine', opts: [
    { id: 'arms', name: 'Combined Arms', desc: 'Units take 13% less damage and ground units move 10% faster.' },
    { id: 'prec', name: 'Precision Strike', desc: 'All weapons reach 12% farther. Marked targets take 35% extra instead of 20%.' },
    { id: 'log', name: 'Expeditionary', desc: 'Units out of combat repair themselves. Chinooks carry 25% more and the Valor lifts two extra teams.' }] },
  meridian: { req: 'power', swap: 8, title: 'Grid', opts: [
    { id: 'oc', name: 'Overcharge', desc: 'Production and base defenses run 25% faster. Power Blocks slowly burn down and blackouts last twice as long.' },
    { id: 'safe', name: 'Normal Load', desc: 'Run the grid within limits.' }] },
  ashfall: { req: 'market', swap: 0, title: 'Contraband', opts: [
    { id: 'ap', name: 'AP Rockets', desc: 'RPG teams, T-55s and Technicals deal 25% more damage to heavy armor.' },
    { id: 'camo', name: 'Camo Netting', desc: 'Gun Nests, Flak Nests, Mortar Teams and Scuds stay hidden until they fire.' },
    { id: 'emp', name: 'EMP Warheads', desc: 'Grad, Scud and Shahed hits knock out buildings for 6 seconds and vehicles for 3.' }] },
};
/* Unit upgrades, bought at a production building for money and time. Each applies to every unit carrying one of its tags, existing and future. */
const up = (id, bld, name, cost, time, desc, tags, o) => ({ id, bld, name, cost, time, desc, tags, ...o });
export const UPG = {
  coalition: [
    up('u_c_plates', 'barracks', 'Ceramic Plates', 800, 30, 'Infantry gain 25% health.', ['inf'], { hp: 1.25 }),
    up('u_c_optics', 'barracks', 'Thermal Optics', 900, 30, 'Infantry see 25% farther and shoot 15% farther.', ['inf'], { range: 1.15, sight: 1.25 }),
    up('u_c_sabot', 'factory', 'Sabot Rounds', 1500, 40, 'Tanks and IFVs deal 20% more damage.', ['tank', 'ifv'], { dmg: 1.2 }),
    up('u_c_era', 'factory', 'Reactive Armor', 1500, 40, 'Ground vehicles gain 20% health.', ['veh'], { hp: 1.2 }),
    up('u_c_racks', 'airfield', 'Extended Racks', 1600, 40, 'Jets carry two more weapons per sortie. Helicopters and drones deal 20% more damage.', ['air'], { ammo: 2, dmg: 1.2, dmgNot: 'jet' }),
    up('u_c_ecm', 'airfield', 'Towed Decoys', 1400, 35, 'Aircraft gain 25% health and jets pop flares twice as often.', ['air'], { hp: 1.25, flare: 1 }),
    up('u_c_cram', 'factory', 'Expeditionary C-RAM', 1200, 35, 'Avengers shoot down incoming rockets, shells and drones within 20: five intercepts or one Scud, then a 15 s reload.', [], {}),
    up('u_c_replicator', 'relay', 'Replicator', 1800, 45, 'Four more bandwidth for autonomous units, and every HIMARS salvo launches two Switchblade loitering munitions at its target.', [], {}),
    up('u_c_persist', 'intel', 'Persistent Surveillance', 1500, 40, 'Satellite passes cover almost twice the ground around each enemy headquarters and last 6 seconds instead of 3.', [], {}),
    up('u_c_extract', 'depot', 'Enhanced Recovery', 1800, 40, 'Derricks and refineries you hold pay 40% more.', [], {}),
    up('u_c_reactor', 'tech', 'Microreactors', 1200, 40, 'The Turbine Plant in your build menu becomes a Microreactor Plant: 8 power instead of 6 for $700 instead of $600. Plants already built are not changed.', [], {}),
  ],
  meridian: [
    up('u_m_vests', 'barracks', 'Assault Vests', 700, 30, 'Infantry gain 25% health.', ['inf'], { hp: 1.25 }),
    up('u_m_tandem', 'barracks', 'Tandem Warheads', 900, 30, 'HJ-12 teams deal 25% more damage.', ['at'], { dmg: 1.25 }),
    up('u_m_era', 'factory', 'Relikt Armor', 1400, 40, 'Tanks gain 20% health.', ['tank'], { hp: 1.2 }),
    up('u_m_loader', 'factory', 'Autoloader Drills', 1500, 40, 'Tanks and artillery reload 20% faster.', ['tank', 'arty'], { rof: 1.2 }),
    up('u_m_racks', 'airfield', 'Heavy Pylons', 1600, 40, 'Jets carry two more weapons per sortie. Helicopters and drones deal 20% more damage.', ['air'], { ammo: 2, dmg: 1.2, dmgNot: 'jet' }),
    up('u_m_tubs', 'airfield', 'Titanium Tubs', 1400, 35, 'Aircraft gain 25% health and jets pop flares twice as often.', ['air'], { hp: 1.25, flare: 1 }),
    up('u_m_spy', 'cyber', 'Deep Cover', 3000, 50, 'Cyber Specialists become spies. The enemy cannot see them until they start hacking a building or turn a unit, which shows them for 5 s, or until a detector finds them. Spies leave vehicles alone unless ordered.', ['cyber'], { spy: 1 }),
    up('u_m_extract', 'depot', 'Deep Drilling', 1800, 40, 'Derricks and refineries you hold pay 40% more.', [], {}),
    up('u_m_reactor', 'tech', 'Pebble-Bed Reactors', 1500, 45, 'The Power Block in your build menu becomes a Pebble-Bed Reactor: 12 power instead of 9 for $1,100 instead of $950. Plants already built are not changed.', [], {}),
  ],
  ashfall: [
    up('u_a_armor', 'barracks', 'Scavenged Armor', 600, 25, 'Infantry gain 25% health.', ['inf'], { hp: 1.25 }),
    up('u_a_stims', 'barracks', 'Combat Stimulants', 700, 25, 'Infantry move 15% faster and reload 15% faster.', ['inf'], { speed: 1.15, rof: 1.15 }),
    up('u_a_slat', 'factory', 'Slat Armor', 1100, 35, 'Vehicles gain 20% health.', ['veh'], { hp: 1.2 }),
    up('u_a_nitro', 'factory', 'Nitrous Kits', 900, 30, 'Vehicles move 15% faster.', ['veh'], { speed: 1.15 }),
    up('u_a_thermite', 'tech', 'Thermite Payloads', 1300, 35, 'Drones deal 30% more damage.', ['drone'], { dmg: 1.3 }),
    up('u_a_extract', 'depot', 'Pipeline Taps', 1500, 35, 'Derricks and refineries you hold pay 40% more.', [], {}),
    up('u_a_fiber', 'tech', 'Fiber-Optic Links', 1200, 35, 'Drones gain 60% health and fly 15% faster.', ['drone'], { hp: 1.6, speed: 1.15 }),
  ],
};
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
export const hasReq = (pl, req) => !req || (Array.isArray(req) ? req.some(r => pl.has[r]) : !!pl.has[req]);
export const reqText = (f, req) => 'Requires ' + [].concat(req).map(r => F[f].names[r]).join(' or ');

export const DIFF = {
  easy: { name: 'Easy', prod: .6, inc: .7, wave: 6, armyCap: 14, haul: 3, pw: false, gap: 120, first: 540 },
  medium: { name: 'Medium', prod: .85, inc: .9, wave: 9, armyCap: 24, haul: 4, pw: true, gap: 95, first: 400 },
  hard: { name: 'Hard', prod: 1.1, inc: 1.15, wave: 12, armyCap: 36, haul: 5, pw: true, gap: 75, first: 300 },
  brutal: { name: 'Brutal', prod: 1.4, inc: 1.5, wave: 16, armyCap: 48, haul: 6, pw: true, gap: 55, first: 220 },
};

export const RANKS = [{ name: '', xp: 0, dmg: 1, hp: 1 }, { name: 'Veteran', xp: 1, dmg: 1.15, hp: 1.1 }, { name: 'Elite', xp: 3, dmg: 1.3, hp: 1.2 }, { name: 'Heroic', xp: 6, dmg: 1.5, hp: 1.35 }];

export function mod(p, kind, def, extra) {
  const m = p && p.gen && GENERALS[p.gen].mods[kind];
  if (!m) return 1;
  let v = m.all || 1;
  for (const t of def.tags) if (m[t]) v *= m[t];
  if (extra && m[extra]) v *= m[extra];
  return v;
}
const heavyK = (p, def, k) => (p && p.has && p.has.heavy && def.kind === 'unit' && (def.tags.includes('veh') || def.tags.includes('air')) ? k : 1);
export const costOf = (p, def) => Math.round(def.cost * mod(p, 'cost', def) * heavyK(p, def, .85) / 10) * 10;
export const timeOf = (p, def) => def.time * mod(p, 'time', def) * (def.fly ? 1 : heavyK(p, def, .8));
